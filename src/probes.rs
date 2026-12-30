//! The light that comes back off what the lantern hits, and how much sky reaches a place: a block of
//! probes on a world grid round the camera. Each remembers what its rays hit, so that a frame only
//! relights those points; new rays are cast only for the rows that walking brings in. A second, coarse block
//! (`Probes::deep`) serves halls and caves, and does a bounded part of its work each frame.
use super::glow::{Glow, SETTLE, Tiles};
use super::lamps::{LampGrid, Lit};
use super::trace::{Bvh, LANTERN_FAR, bands, map_light, reaching};
use glam::{IVec2, Vec2, Vec3, Vec4, ivec2, vec2, vec3};
use std::borrow::Borrow;

/// Probes along each side of the block, and layers of them.
pub const SIDE: usize = 48;
pub const LAYERS: usize = 6;
/// Ground units between probes, and height between layers.
pub const STEP: f32 = 0.5;
pub const RISE: f32 = 0.6;
/// The coarse block: probes along each side, layers, and the ground units and height between them.
pub const DEEP_SIDE: usize = 32;
pub const DEEP_LAYERS: usize = 18;
pub const DEEP_STEP: f32 = 2.0;
pub const DEEP_RISE: f32 = 2.0;
/// Layers side by side in its image; the rest lie below.
pub const DEEP_ACROSS: usize = 9;
/// Rays from each probe: the first half upward, the second the same downward.
pub(super) const RAYS: usize = 16;
/// Texels that tell the GPU of what one ray hit.
pub(super) const HIT: usize = 3;

/// The size and pace of a block.
struct Shape {
    side: usize,
    layers: usize,
    across: usize,
    step: f32,
    rise: f32,
    /// How far its rays go.
    reach: f32,
    /// How far from a change a column is traced anew, and how far past a lamp's light it is relit.
    near: f32,
    /// Columns new to the block and stale ones traced in a frame, in each row.
    fresh: usize,
    again: usize,
    /// A column is relit every this many frames; and by all but the lantern, every this many.
    turns: usize,
    other_turns: usize,
    /// Columns a side of a tile that lists what glows within reach of it.
    tile: i32,
    /// What glows is followed by a column every this many traces.
    shines: usize,
}

const FINE: Shape = Shape {
    side: SIDE,
    layers: LAYERS,
    across: LAYERS,
    step: STEP,
    rise: RISE,
    reach: 4.0,
    near: 4.0,
    fresh: SIDE,
    again: 6,
    turns: 1,
    other_turns: 4,
    tile: 8,
    shines: 2,
};

const DEEP: Shape = Shape {
    side: DEEP_SIDE,
    layers: DEEP_LAYERS,
    across: DEEP_ACROSS,
    step: DEEP_STEP,
    rise: DEEP_RISE,
    // To the roof of the highest hall, or the sky would be seen through it.
    reach: 100.0,
    // shortcut: less than the reach, so a column farther than this from a chunk that comes or goes keeps the hits it
    // had until it leaves the block; raise it if far light is seen to lag behind the world.
    near: 16.0,
    fresh: 2,
    again: 1,
    turns: 8,
    other_turns: 8,
    tile: 4,
    shines: 4,
};

/// What reaches a point that faces `normal` from all but the lantern.
pub(super) type Others<'a> = &'a (dyn Fn(Vec3, Vec3) -> Vec3 + Sync);
/// What the ground gives back.
const SOIL: Vec3 = vec3(0.24, 0.19, 0.13);

#[derive(Clone, Copy)]
struct Hit {
    pos: Vec3,
    normal: Vec3,
    albedo: Vec3,
}

#[derive(Clone, Copy, Default)]
struct Probe {
    /// The bounce of all but the lantern, kept between the frames that ask it.
    other: Vec3,
    hits: [Option<Hit>; RAYS],
    open: f32,
    /// Shut in a trunk or a wall: it takes its neighbours' light instead.
    buried: bool,
    /// Bounced light and open sky, eased.
    light: Vec4,
    /// What glows gives it, and that eased.
    aim: Vec3,
    shine: Vec3,
}

#[derive(Clone, Default)]
struct Column {
    /// The world cell these probes stand in.
    cell: Option<IVec2>,
    /// A chunk has come or gone near it.
    stale: bool,
    probes: Vec<Probe>,
    /// The frame its cell was new in, and whether the GPU has yet to hear what its rays hit.
    born: usize,
    unsent: bool,
}

/// Columns lie by world cell modulo the side, so that one keeps its place while the block moves.
pub struct Probes {
    shape: &'static Shape,
    columns: Vec<Column>,
    time: f32,
    frame: usize,
    pub(super) texels: Vec<u8>,
    /// The height of the lowest layer: 0, or with `Look::heights` near what is looked at.
    pub(super) floor: f32,
    /// What the last update went by, for the GPU.
    first: IVec2,
    ease: f32,
    /// What glows within reach, a tile of columns at a time.
    pub(super) tiles: Tiles,
}

impl Default for Probes {
    /// The fine block.
    fn default() -> Self {
        let (first, ease) = (IVec2::ZERO, 1.0);
        let (columns, texels, tiles) = Default::default();
        Self { shape: &FINE, columns, time: 0.0, frame: 0, texels, floor: 0.0, first, ease, tiles }
    }
}

/// An update's number as a float holds it exactly.
fn stamp(frame: usize) -> f32 {
    (frame % (1 << 20)) as f32
}

fn ray(i: usize) -> Vec3 {
    let k = i % (RAYS / 2);
    let z = (k as f32 + 0.5) / (RAYS / 2) as f32;
    let turn = k as f32 * 2.399963 + if i < RAYS / 2 { 0.0 } else { 1.2 };
    let level = (1.0 - z * z).sqrt();
    vec3(turn.cos() * level, turn.sin() * level, if i < RAYS / 2 { z } else { -z })
}

/// The ground is the plane at height 0, or with `land` its triangles.
fn trace(trees: &[&Bvh], land: Option<&[&Bvh]>, from: Vec3, reach: f32) -> Probe {
    let mut probe = Probe { open: 1.0, ..Default::default() };
    let (mut close, mut under) = (0, 0);
    for i in 0..RAYS {
        let dir = ray(i);
        let ground = if land.is_none() && dir.z < 0.0 { from.z / -dir.z } else { f32::INFINITY };
        let mut far = reach.min(ground);
        let mut met = None;
        for t in trees {
            met = t.hit(from, dir, 0.0, &mut far).or(met);
        }
        let mut soil = None;
        for t in land.into_iter().flatten() {
            soil = t.hit(from, dir, 0.0, &mut far).or(soil);
        }
        let surface = match (soil, met) {
            (Some(t), _) => {
                let n = t.normal();
                // Ground seen from below: the probe is in a hill.
                under += (i < RAYS / 2 && n.z * dir.z > 0.0) as usize;
                Some((if n.dot(dir) > 0.0 { -n } else { n }, SOIL))
            }
            (None, Some(t)) => {
                let n = t.normal();
                Some((if n.dot(dir) > 0.0 { -n } else { n }, t.color() * 1.5))
            }
            (None, None) => (ground < reach).then_some((Vec3::Z, SOIL)),
        };
        probe.hits[i] = surface.map(|(normal, albedo)| {
            close += (met.is_some() && soil.is_none() && far < 0.6) as usize;
            if i < RAYS / 2 {
                probe.open -= 2.0 / RAYS as f32;
            }
            Hit { pos: from + dir * far + normal * 0.02, normal, albedo }
        });
    }
    probe.buried = close >= RAYS * 3 / 4 || under >= RAYS / 2 * 3 / 4;
    probe
}

/// What the lamps give a point that faces `normal`.
pub(super) fn from_lamps(lamps: &[Lit], grid: &LampGrid, at: Vec3, normal: Vec3) -> Vec3 {
    let mut sum = Vec3::ZERO;
    for lamp in grid.at(at.truncate()).iter().map(|&i| &lamps[i as usize]) {
        let to = lamp.at - at;
        let square = normal.dot(to);
        let d2 = to.length_squared();
        if square <= 0.0 || d2 >= lamp.radius * lamp.radius {
            continue;
        }
        let d = d2.sqrt();
        let seen = map_light(lamp.map, -to / d, d, lamp.reach);
        sum += lamp.color * ((1.0 - d / lamp.radius).powf(1.7) * square / d.max(0.001)) * seen;
    }
    sum
}

/// The mean light the lantern gets back to a probe off what its rays hit.
fn bounce(probe: &Probe, map: &[u8], (from, radius, color): (Vec3, f32, Vec3)) -> Vec3 {
    let mut sum = Vec3::ZERO;
    for hit in probe.hits.iter().flatten() {
        let to = from - hit.pos;
        let square = hit.normal.dot(to);
        let d2 = to.length_squared();
        if square <= 0.0 || d2 >= radius * radius {
            continue;
        }
        let d = d2.sqrt();
        let seen = map_light(map, -to / d, d, LANTERN_FAR);
        sum += hit.albedo * ((1.0 - d / radius).powf(1.7) * square / d) * seen;
    }
    sum * color / RAYS as f32
}

impl Probes {
    /// The coarse block.
    pub(super) fn deep() -> Self {
        Self { shape: &DEEP, ..Default::default() }
    }

    /// The next `update` keeps nothing of the light so far.
    pub fn forget(&mut self) {
        self.time = f32::NEG_INFINITY;
    }

    /// Has the columns whose rays can reach a square of ground traced anew, a few each frame.
    pub fn stale(&mut self, lo: Vec2, hi: Vec2) {
        let Shape { step, near, .. } = *self.shape;
        for column in &mut self.columns {
            let Some(cell) = column.cell else { continue };
            let at = (cell.as_vec2() + 0.5) * step;
            column.stale |= at.cmpge(lo - near).all() && at.cmple(hi + near).all();
        }
    }

    /// Traces the columns that are new round `centre`, relights them, and gives the image of them,
    /// `side * across` wide: RGB the square root of the bounce, A the open sky.
    pub fn update<T: Borrow<Bvh> + Sync>(
        &mut self,
        trees: &[T],
        map: &[u8],
        centre: Vec2,
        lamp: (Vec3, f32, Vec3),
        time: f32,
    ) -> &[u8] {
        self.update_with(trees, map, centre, lamp, Default::default(), (None, time));
        self.paint(&[], None);
        &self.texels
    }

    /// `update` without `paint`, with what reaches the probes' hits from all but the lantern, and what glows.
    pub(super) fn update_with<T: Borrow<Bvh> + Sync>(
        &mut self,
        trees: &[T],
        map: &[u8],
        centre: Vec2,
        lamp: (Vec3, f32, Vec3),
        (others, glow): (Option<Others>, Glow),
        // With `Look::heights`: the height of what is looked at, and the ground's trees.
        (land, time): (Option<(f32, &[&Bvh])>, f32),
    ) {
        let shape = self.shape;
        let Shape { side, layers, .. } = *shape;
        // Eases a fifth of the way each sixtieth of a second, whatever the frame rate. After `forget`, all of it.
        let since = time - self.time;
        let ease =
            if since.is_finite() { 1.0 - 0.8f32.powf(since.clamp(0.0, 0.25) * 60.0 * shape.turns as f32) } else { 1.0 };
        self.time = time;
        self.frame += 1;
        // The GPU relights every probe each time, so it eases by one frame's worth.
        self.ease = if since.is_finite() { 1.0 - 0.8f32.powf(since.clamp(0.0, 0.25) * 60.0) } else { 1.0 };
        let frame = self.frame;
        self.columns.resize(side * side, Column::default());
        let floor = land.map_or(0.0, |(height, _)| super::shade::floor_over(self.floor, height));
        if floor != self.floor {
            self.floor = floor;
            self.columns.iter_mut().for_each(|c| c.cell = None);
        }
        // With nothing held yet, or after `forget`, all is done in one go.
        let whole = !since.is_finite() || self.columns.iter().all(|c| c.cell.is_none());
        let first = (centre / shape.step).floor().as_ivec2() - side as i32 / 2;
        self.first = first;
        let all: Vec<&Bvh> = trees.iter().map(Borrow::borrow).collect();
        bands(&mut self.columns, side, |row, columns| {
            let (mut new, mut again) = (0, 0);
            for (x, column) in columns.iter_mut().enumerate() {
                let slot = ivec2(x as i32, row as i32);
                let cell = first + (slot - first).rem_euclid(IVec2::splat(side as i32));
                let at = (cell.as_vec2() + 0.5) * shape.step;
                let fresh = column.cell != Some(cell) && (whole || new < shape.fresh);
                if fresh || (column.stale && again < shape.again) {
                    new += fresh as usize;
                    again += !fresh as usize;
                    let near = reaching(&all, at - shape.reach, at + shape.reach);
                    let land = land.map(|(_, ground)| reaching(ground, at - shape.reach, at + shape.reach));
                    let mut probes: Vec<Probe> = (0..layers)
                        .map(|k| {
                            let from = at.extend(floor + (k as f32 + 0.5) * shape.rise);
                            trace(&near, land.as_deref(), from, shape.reach)
                        })
                        .collect();
                    // What was lit eases on to what the new rays find.
                    if !fresh {
                        for (new, old) in probes.iter_mut().zip(&column.probes) {
                            (new.light, new.other, new.aim, new.shine) = (old.light, old.other, old.aim, old.shine);
                        }
                    }
                    if fresh {
                        column.born = frame;
                    }
                    (column.cell, column.probes, column.stale, column.unsent) = (Some(cell), probes, false, true);
                }
                if !fresh && !whole && !(x + row + frame).is_multiple_of(shape.turns) {
                    continue;
                }
                let lamp_near = lamp.1 > 0.0 && at.distance(vec2(lamp.0.x, lamp.0.y)) < lamp.1 + shape.near;
                let due =
                    fresh || whole || (x + row + frame / shape.turns).is_multiple_of(shape.other_turns / shape.turns);
                for probe in &mut column.probes {
                    let back = if lamp_near { bounce(probe, map, lamp) } else { Vec3::ZERO };
                    match others {
                        None => probe.other = Vec3::ZERO,
                        Some(others) if due => {
                            let hits = probe.hits.iter().flatten();
                            probe.other = hits.map(|h| h.albedo * others(h.pos, h.normal)).sum::<Vec3>() / RAYS as f32;
                        }
                        Some(_) => {}
                    }
                    let now = (back + probe.other).extend(probe.open);
                    probe.light = if fresh { now } else { probe.light.lerp(now, ease) };
                }
            }
        });
        self.tiles.update(glow, first, (side, shape.step, shape.rise), shape.tile);
        self.tiles.every = shape.shines;
        self.tiles.ease = 1.0 - (1.0 - self.ease).powi(shape.shines as i32);
    }

    /// What `update_with` has left to the GPU where there is one: the shine of what glows, and `texels`.
    pub(super) fn paint(&mut self, dark: &[&Bvh], figures: Option<&Bvh>) {
        let Shape { side, layers, across, .. } = *self.shape;
        let width = side * across;
        self.texels.resize(width * side * layers.div_ceil(across) * 4, 0);
        self.shine(dark, figures);
        for y in 0..side {
            for x in 0..side {
                for k in 0..layers {
                    let at = |x: usize, y: usize| self.columns[y % side * side + x % side].probes.get(k);
                    // A column that has yet to be traced reads as it was.
                    let Some(probe) = at(x, y) else { continue };
                    let lit = |p: &Probe| p.light + p.shine.extend(0.0);
                    let mut light = lit(probe);
                    if probe.buried {
                        let by = [at(x + 1, y), at(x + side - 1, y), at(x, y + 1), at(x, y + side - 1)];
                        let clear: Vec<Vec4> = by.iter().flatten().filter(|p| !p.buried).map(|p| lit(p)).collect();
                        if !clear.is_empty() {
                            light = clear.iter().sum::<Vec4>() / clear.len() as f32;
                        }
                    }
                    let [r, g, b] = light.truncate().to_array().map(|c| c.min(1.0).sqrt());
                    let texel = [r, g, b, light.w].map(|c| (c * 255.0 + 0.5) as u8);
                    let place = (k / across * side + y) * width + k % across * side + x;
                    self.texels[place * 4..][..4].copy_from_slice(&texel);
                }
            }
        }
    }

    /// What glows gives the probes past `dark`: worked out where the column is new or its tile's list is, then eased
    /// while the tile is restless.
    fn shine(&mut self, dark: &[&Bvh], figures: Option<&Bvh>) {
        let Self { shape, ref tiles, ref mut columns, frame, floor, .. } = *self;
        let Tiles { every, ease, .. } = *tiles;
        bands(columns, shape.side, |row, columns| {
            for (x, column) in columns.iter_mut().enumerate() {
                let Some(cell) = column.cell else { continue };
                let Some(tile) = tiles.of(cell) else { continue };
                let new = column.born == frame || ease >= 1.0;
                if !new && tile.restless > 0 && !(x + row + frame).is_multiple_of(every) {
                    continue;
                }
                // Every column has had a turn since the change before this ends.
                let stale = new || tile.restless as usize + every > SETTLE as usize;
                let at = (cell.as_vec2() + 0.5) * shape.step;
                let far = tile.list.iter().fold(0.0f32, |far, e| far.max(e.reach));
                let near = if stale { reaching(dark, at - far, at + far) } else { Vec::new() };
                for (k, probe) in column.probes.iter_mut().enumerate() {
                    if stale {
                        let p = at.extend(floor + (k as f32 + 0.5) * shape.rise);
                        probe.aim = tile.list.iter().map(|e| e.given(p, &near, figures)).sum();
                    }
                    let eases = !new && tile.restless > 0;
                    probe.shine = if eases { probe.shine.lerp(probe.aim, ease) } else { probe.aim };
                }
            }
        });
    }

    /// For `trace.frag`: the block's first cell, side, layers, layers across its image, step and reach past a lamp,
    /// how far the light eases, and the number of this update.
    pub(super) fn pass(&self) -> [[f32; 4]; 3] {
        let Shape { side, layers, across, step, near, .. } = *self.shape;
        [
            [self.first.x as f32, self.first.y as f32, self.ease, stamp(self.frame)],
            [side as f32, layers as f32, across as f32, step],
            [near, 0.0, 0.0, 0.0],
        ]
    }

    /// The rows of the block whose rays have hit something new since last asked, each with what the GPU is to know of
    /// them: `layers` rows of texels, `side` columns of `RAYS` threes. A three is where (w -1 if nothing is hit), the
    /// face's normal, and its colour; in the w of the normals, of the first ray the open sky, of the second whether the
    /// probe is buried, of the third when its column was new.
    pub(super) fn unsent(&mut self) -> Vec<(usize, Vec<[f32; 4]>)> {
        let Shape { side, layers, .. } = *self.shape;
        let mut out = Vec::new();
        for (row, columns) in self.columns.chunks_mut(side).enumerate() {
            if !columns.iter().any(|c| c.unsent) {
                continue;
            }
            let wide = side * RAYS * HIT;
            let mut texels = vec![[0.0; 4]; wide * layers];
            for (x, column) in columns.iter_mut().enumerate() {
                column.unsent = false;
                for k in 0..layers {
                    let into = &mut texels[k * wide + x * RAYS * HIT..][..RAYS * HIT];
                    into.iter_mut().step_by(HIT).for_each(|t| t[3] = -1.0);
                    let Some(probe) = column.probes.get(k) else { continue };
                    for (three, hit) in into.as_chunks_mut::<HIT>().0.iter_mut().zip(probe.hits) {
                        let Some(hit) = hit else { continue };
                        *three = [hit.pos, hit.normal, hit.albedo].map(|v| v.extend(0.0).into());
                    }
                    [into[1][3], into[HIT + 1][3], into[2 * HIT + 1][3]] =
                        [probe.open, probe.buried as u8 as f32, stamp(column.born)];
                }
            }
            out.push((row, texels));
        }
        out
    }

    /// The open sky over the ground at `p`, by the nearest probe of the lowest layer. All where none is.
    pub(super) fn open_over(&self, p: Vec2) -> f32 {
        let side = self.shape.side as i32;
        let cell = (p / self.shape.step).floor().as_ivec2();
        let slot = cell.rem_euclid(IVec2::splat(side));
        let column = self.columns.get((slot.y * side + slot.x) as usize).filter(|c| c.cell == Some(cell));
        column.and_then(|c| c.probes.first()).map_or(1.0, |p| p.light.w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Batch, Material};
    use crate::trace::{LANTERN_SIZE, solids};

    fn block(centre: Vec3, half: Vec3, color: Vec3) -> Bvh {
        let mut b = Batch::default();
        b.block(centre, half, 0.0, color, Material::Stone);
        Bvh::new(solids(&b))
    }

    /// The column standing over a point of the ground.
    fn over(probes: &Probes, p: Vec2) -> &Column {
        let slot = (p / STEP).floor().as_ivec2().rem_euclid(IVec2::splat(SIDE as i32));
        &probes.columns[slot.y as usize * SIDE + slot.x as usize]
    }

    #[test]
    fn a_probe_keeps_its_slot_as_the_block_moves() {
        let mut probes = Probes::default();
        let off = (Vec3::ZERO, 0.0, Vec3::ONE);
        probes.update::<Bvh>(&[], &[], Vec2::ZERO, off, 0.0);
        let p = vec2(3.2, -1.1);
        let cell = over(&probes, p).cell;
        probes.update::<Bvh>(&[], &[], vec2(2.0, 1.0), off, 0.1);
        assert_eq!(over(&probes, p).cell, cell);
        assert_eq!(cell, Some(ivec2(6, -3)));
    }

    #[test]
    fn a_lit_wall_colours_what_faces_it_only() {
        // A red wall across the light's way; probes before and behind it.
        let wall = [block(vec3(3.0, 0.0, 1.0), vec3(0.1, 4.0, 2.0), vec3(1.0, 0.0, 0.0))];
        let map = vec![255; (LANTERN_SIZE.element_product() * 4) as usize];
        let mut probes = Probes::default();
        let lamp = (vec3(0.0, 0.0, 1.0), 10.0, Vec3::ONE);
        probes.update(&wall, &map, Vec2::ZERO, lamp, 0.0);
        let before = over(&probes, vec2(2.2, 0.2)).probes[1].light;
        assert!(before.x > before.y + 0.03, "{before}");
        // Behind it, a map that stops at the wall leaves its back dark.
        let mut light = crate::trace::Light::default();
        light.lantern = map;
        light.trace_lantern(lamp.0, lamp.1, &wall[0]);
        probes.update(&wall, &light.lantern, Vec2::ZERO, lamp, 9.0);
        let behind = over(&probes, vec2(3.8, 0.2)).probes[1].light;
        assert!(behind.x < 0.005, "{behind}");
    }

    #[test]
    fn probes_near_a_new_roof_learn_of_it_and_the_others_keep_what_they_have() {
        let roof = [block(vec3(0.0, 0.0, 2.0), vec3(2.0, 2.0, 0.1), Vec3::ONE)];
        let off = (Vec3::ZERO, 0.0, Vec3::ONE);
        let mut probes = Probes::default();
        probes.update::<Bvh>(&[], &[], Vec2::ZERO, off, 0.0);
        probes.update(&roof, &[], Vec2::ZERO, off, 0.1);
        assert_eq!(over(&probes, vec2(0.2, 0.2)).probes[1].open, 1.0);
        probes.stale(vec2(-2.0, -2.0), vec2(2.0, 2.0));
        // A few columns of a row each frame.
        for frame in 2..40 {
            probes.update(&roof, &[], Vec2::ZERO, off, frame as f32 * 0.1);
        }
        assert!(over(&probes, vec2(0.2, 0.2)).probes[1].open <= 0.5);
        assert!(probes.columns.iter().all(|c| !c.stale));
    }

    #[test]
    fn open_sky_is_whole_in_the_open_and_less_under_a_roof() {
        let roof = [block(vec3(0.0, 0.0, 2.0), vec3(2.0, 2.0, 0.1), Vec3::ONE)];
        let mut probes = Probes::default();
        probes.update(&roof, &[], Vec2::ZERO, (Vec3::ZERO, 0.0, Vec3::ONE), 0.0);
        assert!(over(&probes, vec2(0.2, 0.2)).probes[1].open <= 0.5);
        assert_eq!(over(&probes, vec2(8.0, 8.0)).probes[1].open, 1.0);
    }

    #[test]
    fn coarse_probes_are_dark_in_a_closed_box_and_lit_near_an_opening() {
        // A hall 20 wide and 20 high, then the same with a doorway in one wall and a lamp outside it.
        let wall = |centre: Vec3, half: Vec3| block(centre, half, Vec3::splat(0.5));
        let mut walls = vec![
            wall(vec3(-10.0, 0.0, 10.0), vec3(0.5, 10.5, 10.0)),
            wall(vec3(0.0, -10.0, 10.0), vec3(10.5, 0.5, 10.0)),
            wall(vec3(0.0, 10.0, 10.0), vec3(10.5, 0.5, 10.0)),
            wall(vec3(0.0, 0.0, 20.0), vec3(10.5, 10.5, 0.5)),
        ];
        let sun = |at: Vec3, _: Vec3| if at.x > 4.0 && at.y.abs() < 3.0 { Vec3::ONE } else { Vec3::ZERO };
        let off = (Vec3::ZERO, 0.0, Vec3::ONE);
        let lit = |walls: &[Bvh], others: Option<Others>| {
            let mut probes = Probes::deep();
            probes.update_with(walls, &[], Vec2::ZERO, off, (others, Default::default()), (None, 0.0));
            let at = |p: Vec2| {
                let slot = (p / DEEP_STEP).floor().as_ivec2().rem_euclid(IVec2::splat(DEEP_SIDE as i32));
                probes.columns[slot.y as usize * DEEP_SIDE + slot.x as usize].probes[1].light
            };
            (at(vec2(-6.0, 0.0)), at(vec2(7.0, 0.0)))
        };
        walls.push(wall(vec3(10.0, 0.0, 10.0), vec3(0.5, 10.5, 10.0)));
        let (far, near) = lit(&walls, None);
        assert!(far.w == 0.0 && near.w == 0.0 && near.x == 0.0, "{far} {near}");
        walls.truncate(4);
        walls.push(wall(vec3(10.0, 0.0, 12.0), vec3(0.5, 10.5, 8.0)));
        let (far, near) = lit(&walls, Some(&sun));
        assert!(near.w > 0.0 && near.x > far.x + 0.02, "{far} {near}");
    }
}
