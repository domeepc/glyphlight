//! What `Look::shadows` adds to the traced light: a map of the great light of the figures' own, finer than the world's;
//! what smoke takes of each light; and how shut in each place round the camera is, for the light that comes from all
//! round. `common.glsl` reads all of it from below the lantern's and the lamps' maps.
use super::pool::{bands, gathered};
use super::rays::{Bvh, SHARE, first};
use super::trace::{Plane, STAGE, height, lantern_ray_of, reaching, sixteen};
use glam::{IVec2, IVec3, UVec2, Vec2, Vec3, ivec2, ivec3, uvec2, vec2};
use std::time::Instant;

/// The figures' map: texels along a side, and to a ground unit. A window of the world, each texel at its own place
/// modulo the side.
pub const CAST_SIDE: usize = 512;
pub const CAST_TEXEL: f32 = 0.0625;
/// Texels along a side of the squares of it that are traced, sent and cleared.
const TILE: usize = 16;
pub const TILES: usize = CAST_SIDE / TILE;
/// What smoke takes of a lamp's light, by direction as in the lamps' maps.
pub const VEIL: UVec2 = uvec2(64, 32);
/// Cells of the block of air: along a side, layers, their size, and layers of four side by side in its image.
pub const AIR_SIDE: usize = 96;
pub const AIR_LAYERS: usize = 24;
pub const AIR_STEP: f32 = 0.25;
pub const AIR_ACROSS: usize = 3;
/// How far off something still shuts a place in, and rays that look for it.
const REACH: f32 = 1.6;
const RAYS: usize = 24;
/// How much more of the sky a figure hides than its surface would: it stands in for the painted shadow at its feet.
const HEAVY: f32 = 3.5;
/// Longest edge of a figure's triangle that is taken as one point.
const POINT: f32 = 0.3;

/// A ball of smoke: where, how large, and how much of the light through its middle it takes, 0 to 1.
pub type Puff = (Vec3, f32, f32);

/// How little something `d` away counts.
fn far_off(d: f32) -> f32 {
    (1.0 - (d / REACH).powi(2)).max(0.0)
}

fn ray(i: usize) -> Vec3 {
    let z = 1.0 - (2 * i + 1) as f32 / RAYS as f32;
    let level = (1.0 - z * z).sqrt();
    (Vec2::from_angle(i as f32 * 2.399963) * level).extend(z)
}

/// How open it is `AIR_STEP` off an endless plane, which is as open as a surface gets.
#[cfg(any(test, not(target_os = "macos")))]
pub fn flat() -> f32 {
    open_at(&[], true, Vec3::Z * AIR_STEP)
}

/// The height of the lowest layer of what is kept round the camera, air or probes, when it was at `floor` and what is
/// looked at is at `height`: by steps of 2, so that stairs do not have it all traced anew at every one.
pub(super) fn floor_over(floor: f32, height: f32) -> f32 {
    if height < floor - 0.1 || height > floor + 3.0 { (height / 2.0).floor() * 2.0 } else { floor }
}

/// 0..1: how much of what is round `from` is free of things near by. With `flat` the ground is the plane at height 0; else it is among the trees.
fn open_at(trees: &[&Bvh], flat: bool, from: Vec3) -> f32 {
    let mut open = 1.0;
    for dir in (0..RAYS).map(ray) {
        let mut far = if flat && dir.z < 0.0 && from.z > 0.0 { REACH.min(from.z / -dir.z) } else { REACH };
        first(trees.iter().copied(), from, dir, &mut far);
        open -= far_off(far) / RAYS as f32;
    }
    open
}

/// The image of the air.
pub const fn air_size() -> UVec2 {
    uvec2((AIR_SIDE * AIR_ACROSS) as u32, (AIR_SIDE * AIR_LAYERS / 4 / AIR_ACROSS) as u32)
}

#[derive(Clone, Copy, Default)]
struct Column {
    /// The world cell it stands over, once traced.
    cell: Option<IVec2>,
    stale: bool,
}

#[derive(Default)]
pub struct Shade {
    /// The ground is among the trees, not the plane at height 0: `Look::heights`.
    pub hills: bool,
    /// RG: how low the great light reaches past the figures, as in the world's map; 0 where none stands in its way.
    /// B: how much smoke takes of it, A: how high that is.
    pub cast: Vec<u8>,
    /// Which tiles of it hold anything.
    marked: Vec<bool>,
    /// Rows of tiles that want sending.
    pub sent: Vec<usize>,
    /// `VEIL` texels for the lantern, then as many for each lamp's slot. R: how much smoke takes, G: how far off that
    /// is.
    pub veils: Vec<u8>,
    /// Which of them hold smoke, and which want sending.
    veiled: Vec<bool>,
    pub fresh: Vec<bool>,
    /// The block of air: how open each cell is, four layers to a texel.
    pub air: Vec<u8>,
    columns: Vec<Column>,
    /// How open the world alone leaves them, by column.
    open: Vec<[u8; AIR_LAYERS]>,
    /// The layer the block starts at.
    base: i32,
    /// Surface of the figures in each cell, and the cells that hold any, from the block's first.
    skin: Vec<f32>,
    filled: Vec<IVec3>,
    hid: Vec<f32>,
}

/// A ball of smoke as a lamp has it: which way, how far off, how large and how thick, and the angles over level
/// between which it stands.
struct Seen {
    dir: Vec3,
    d: f32,
    r: f32,
    dense: f32,
    low: f32,
    high: f32,
}

/// The cell of a window that starts at `first` which lies at `slot` of the image.
fn cell_in(slot: IVec2, first: IVec2, side: usize) -> IVec2 {
    first + (slot - first).rem_euclid(IVec2::splat(side as i32))
}

impl Shade {
    /// The height of the lowest layer of air.
    pub fn floor(&self) -> f32 {
        self.base as f32 * AIR_STEP
    }

    /// The next `fill_cast` and `fill_veils` send everything, for an image that holds nothing yet.
    pub fn resend(&mut self) {
        self.marked.clear();
        self.veiled.clear();
    }

    /// Has the air near a box looked at again.
    pub fn stale(&mut self, lo: Vec2, hi: Vec2) {
        for column in &mut self.columns {
            let Some(cell) = column.cell else { continue };
            let at = (cell.as_vec2() + 0.5) * AIR_STEP;
            column.stale |= at.cmpge(lo - REACH).all() && at.cmple(hi + REACH).all();
        }
    }

    /// Looks round in the air that is new about `centre`, nearest first, for as long as a frame may or, `at_once`, in
    /// all of it.
    pub fn look_round(&mut self, trees: &[&Bvh], centre: Vec3, at_once: bool) {
        // With nothing held yet all is done in one go.
        let at_once = at_once || self.columns.is_empty();
        self.columns.resize(AIR_SIDE * AIR_SIDE, Column::default());
        self.open.resize(AIR_SIDE * AIR_SIDE, [255; AIR_LAYERS]);
        let floor = floor_over(self.floor(), centre.z);
        if floor != self.floor() {
            self.base = (floor / AIR_STEP) as i32;
            self.columns.iter_mut().for_each(|c| c.stale = true);
        }
        let first = first_cell(centre.truncate());
        let mut behind = Vec::new();
        for (i, column) in self.columns.iter_mut().enumerate() {
            let cell = cell_in(ivec2((i % AIR_SIDE) as i32, (i / AIR_SIDE) as i32), first, AIR_SIDE);
            if column.cell != Some(cell) {
                (self.open[i], column.cell, column.stale) = ([255; AIR_LAYERS], Some(cell), true);
            }
            if column.stale {
                behind.push((i, (cell.as_vec2() + 0.5) * AIR_STEP));
            }
        }
        let far = |p: &Vec2| p.distance_squared(centre.truncate());
        behind.sort_by(|a, b| far(&a.1).total_cmp(&far(&b.1)));
        let begun = Instant::now();
        let (base, flat) = (self.base, !self.hills);
        for some in behind.chunks(if at_once { behind.len().max(1) } else { 96 }) {
            if !at_once && begun.elapsed() >= STAGE {
                break;
            }
            let mut traced = vec![[0u8; AIR_LAYERS]; some.len()];
            bands(&mut traced, 4, |n, columns| {
                for (column, (_, at)) in columns.iter_mut().zip(&some[n * 4..]) {
                    let near = reaching(trees, *at - REACH, *at + REACH);
                    for k in base..base + AIR_LAYERS as i32 {
                        let open = open_at(&near, flat, at.extend((k as f32 + 0.5) * AIR_STEP));
                        column[k.rem_euclid(AIR_LAYERS as i32) as usize] = (open * 255.0 + 0.5) as u8;
                    }
                }
            });
            for ((i, _), column) in some.iter().zip(traced) {
                (self.open[*i], self.columns[*i].stale) = (column, false);
            }
        }
    }

    /// Writes `air`: the world's share of it less what the figures hide. Each bit of their surface hides a share of
    /// all there is to see that falls with the square of how far it is.
    pub fn fill_air(&mut self, figures: &Bvh, centre: Vec2) {
        const CELLS: usize = AIR_SIDE * AIR_SIDE;
        let first = first_cell(centre).extend(self.base);
        let size = ivec3(AIR_SIDE as i32, AIR_SIDE as i32, AIR_LAYERS as i32);
        self.skin.resize(CELLS * AIR_LAYERS, 0.0);
        self.hid.resize(CELLS * AIR_LAYERS, 0.0);
        let place = |c: IVec3| (c.z as usize * AIR_SIDE + c.y as usize) * AIR_SIDE + c.x as usize;
        let (skin, filled) = (&mut self.skin, &mut self.filled);
        filled.drain(..).for_each(|c| skin[place(c)] = 0.0);
        // Their surface as points, by where those lie in the block.
        let found = gathered(figures.tris(), SHARE, |tris| {
            let mut found = Vec::new();
            let mut put = |at: Vec3, area: f32| {
                let at = at / AIR_STEP - 0.5 - first.as_vec3();
                let cell = at.floor().as_ivec3();
                if cell.cmpge(IVec3::NEG_ONE).all() && cell.cmplt(size).all() {
                    found.push((cell, at - at.floor(), area));
                }
            };
            for run in tris.chunks(4) {
                // Neighbours that are small are one point together.
                let corners = || run.iter().flat_map(|t| t.corners());
                let (lo, hi) =
                    corners().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
                if (hi - lo).max_element() < POINT {
                    let area = run.iter().map(|t| area(t.corners())).sum();
                    put(corners().sum::<Vec3>() / (3 * run.len()) as f32, area);
                } else {
                    run.iter().for_each(|t| points(t.corners(), POINT, &mut put));
                }
            }
            found
        });
        // Each point goes to the eight cells about it. A thread to a layer, so that no two write to one cell.
        let mut layers: Vec<(&mut [f32], Vec<IVec3>)> = skin.chunks_mut(CELLS).map(|s| (s, Vec::new())).collect();
        bands(&mut layers, 1, |z, layer| {
            let (skin, filled) = &mut layer[0];
            for &(cell, part, area) in found.iter().flatten() {
                let up = z as i32 - cell.z;
                if up != 0 && up != 1 {
                    continue;
                }
                for i in 0..4 {
                    let corner = ivec3(i & 1, i >> 1, up);
                    let share = Vec3::select(corner.cmpeq(IVec3::ONE), part, 1.0 - part).element_product();
                    let c = cell + corner;
                    if c.cmpge(IVec3::ZERO).all() && c.cmplt(size).all() && share > 0.0 {
                        let held = &mut skin[place(c.with_z(0))];
                        if *held == 0.0 {
                            filled.push(c);
                        }
                        *held += area * share;
                    }
                }
            }
        });
        filled.extend(layers.into_iter().flat_map(|layer| layer.1));
        let (skin, filled) = (&self.skin, &self.filled);
        const SPAN: i32 = (REACH / AIR_STEP) as i32;
        const WIDTH: usize = 2 * SPAN as usize + 1;
        // What one unit of surface hides of the cells so far off up or down, along one way and along the other.
        let hides = |dz: i32, dy: i32, dx: i32| {
            let d2 = (dz * dz + dy * dy + dx * dx) as f32 * AIR_STEP * AIR_STEP;
            HEAVY * far_off(d2.sqrt()) / (16.0 * std::f32::consts::PI * (d2 + 0.06))
        };
        let hides: [[[f32; WIDTH]; WIDTH]; WIDTH] = std::array::from_fn(|z| {
            std::array::from_fn(|y| std::array::from_fn(|x| hides(z as i32 - SPAN, y as i32 - SPAN, x as i32 - SPAN)))
        });
        bands(&mut self.hid, CELLS, |z, hid| {
            hid.fill(0.0);
            for c in filled {
                let dz = z as i32 - c.z;
                if dz.abs() > SPAN {
                    continue;
                }
                let area = skin[place(*c)];
                let (from, to) = ((c.x - SPAN).max(0), (c.x + SPAN).min(size.x - 1));
                for y in (c.y - SPAN).max(0)..=(c.y + SPAN).min(size.y - 1) {
                    let row = &mut hid[(y * size.x) as usize..][from as usize..=to as usize];
                    let hides = &hides[(dz + SPAN) as usize][(y - c.y + SPAN) as usize];
                    for (h, hides) in row.iter_mut().zip(&hides[(from - c.x + SPAN) as usize..]) {
                        *h += area * hides;
                    }
                }
            }
        });
        let (hid, open, base) = (&self.hid, &self.open, self.base);
        const WIDE: usize = AIR_SIDE * AIR_ACROSS;
        self.air.resize(air_size().element_product() as usize * 4, 255);
        bands(&mut self.air, WIDE * 4 * 4, |band, texels| {
            for (i, texel) in texels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let (x, y) = (i % WIDE, band * 4 + i / WIDE);
                let slot = ivec2((x % AIR_SIDE) as i32, (y % AIR_SIDE) as i32);
                let cell = cell_in(slot, first.truncate(), AIR_SIDE) - first.truncate();
                let tile = y / AIR_SIDE * AIR_ACROSS + x / AIR_SIDE;
                for (channel, byte) in texel.iter_mut().enumerate() {
                    let k = tile * 4 + channel;
                    let layer = (k as i32 - base).rem_euclid(AIR_LAYERS as i32);
                    let hid = hid[place(cell.extend(layer))] * 255.0;
                    let open = open[slot.y as usize * AIR_SIDE + slot.x as usize][k] as f32;
                    *byte = (open - hid).max(0.0) as u8;
                }
            }
        });
    }

    /// Writes `cast`: the figures and the smoke as the light meets them, held as `plane` says, round `centre` on it.
    pub(super) fn fill_cast(&mut self, figures: &Bvh, smoke: &[Puff], centre: Vec2, plane: Plane, gpu: bool) {
        self.cast.resize(CAST_SIDE * CAST_SIDE * 4, 0);
        // The first time all of it is sent.
        self.marked.resize(TILES * TILES, true);
        let old = std::mem::replace(&mut self.marked, vec![false; TILES * TILES]);
        let first = (centre / CAST_TEXEL).floor().as_ivec2() - CAST_SIDE as i32 / 2;
        let end = first + CAST_SIDE as i32 - 1;
        let (toward, span) = (plane.toward, plane.span);
        let side = IVec2::splat(TILES as i32);
        let mark = |marked: &mut [bool], lo: Vec2, hi: Vec2| {
            let texel = |p: Vec2| (p / CAST_TEXEL).floor().as_ivec2();
            let (lo, hi) = (texel(lo).max(first), texel(hi).min(end));
            let (lo, hi) = (lo.div_euclid(IVec2::splat(TILE as i32)), hi.div_euclid(IVec2::splat(TILE as i32)));
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    let slot = ivec2(x, y).rem_euclid(side);
                    marked[slot.y as usize * TILES + slot.x as usize] = true;
                }
            }
        };
        let marks = gathered(figures.tris(), SHARE, |tris| {
            let mut marked = [false; TILES * TILES];
            for t in tris {
                let [a, b, c] = t.corners().map(|p| plane.at(p));
                mark(&mut marked, a.min(b).min(c), a.max(b).max(c));
            }
            marked
        });
        let marked = &mut self.marked;
        for some in marks {
            marked.iter_mut().zip(some).for_each(|(all, one)| *all |= one);
        }
        let unit = toward.normalize();
        // The ellipse in which a ball of smoke stands before the light, by where it lies on the ground.
        let balls: Vec<(Vec2, f32, f32, f32)> = smoke
            .iter()
            .map(|&(at, r, dense)| {
                let ground = plane.at(at);
                mark(marked, ground - r / unit.z, ground + r / unit.z);
                (ground, r, dense, at.z)
            })
            .collect();
        let marked = &self.marked;
        let top = figures.hi().z + 0.1;
        bands(&mut self.cast, CAST_SIDE * 4, |y, texels| {
            // What the smoke takes along this row, and that times how high it is.
            let mut taken = Vec::new();
            let level = (cell_in(ivec2(0, y as i32), first, CAST_SIDE).y as f32 + 0.5) * CAST_TEXEL;
            for &(at, r, dense, z) in &balls {
                if (at.y - level).abs() >= r / unit.z {
                    continue;
                }
                taken.resize(CAST_SIDE, Vec2::ZERO);
                let texel = |x: f32| (x / CAST_TEXEL).floor() as i32;
                for x in texel(at.x - r / unit.z).max(first.x)..=texel(at.x + r / unit.z).min(end.x) {
                    let off = vec2((x as f32 + 0.5) * CAST_TEXEL, level) - at;
                    let d2 = (off.length_squared() - off.dot(unit.truncate()).powi(2)) / (r * r);
                    if d2 < 1.0 {
                        let takes = dense * (1.0 - d2).powi(2);
                        taken[x.rem_euclid(CAST_SIDE as i32) as usize] += vec2(takes, takes * z);
                    }
                }
            }
            for (x, tile) in texels.as_chunks_mut::<{ TILE * 4 }>().0.iter_mut().enumerate() {
                let slot = y / TILE * TILES + x;
                if !marked[slot] {
                    if old[slot] {
                        tile.fill(0);
                    }
                    continue;
                }
                let from = cell_in(ivec2((x * TILE) as i32, y as i32), first, CAST_SIDE);
                for (i, texel) in tile.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let g = ((from + ivec2(i as i32, 0)).as_vec2() + 0.5) * CAST_TEXEL;
                    let low = if gpu || figures.is_empty() { plane.low } else { height(&[figures], g, top, plane) };
                    texel[..2].copy_from_slice(&sixteen((low - plane.low) / span));
                    let of = taken.get(x * TILE + i).copied().unwrap_or(Vec2::ZERO);
                    let high = if of.x > 0.0 { (of.y / of.x - plane.low) / span } else { 0.0 };
                    texel[2] = share(1.0 - (-of.x).exp());
                    texel[3] = share(high);
                }
            }
        });
        let used = |row: &usize| (row * TILES..(row + 1) * TILES).any(|i| self.marked[i] || old[i]);
        self.sent = (0..TILES).filter(used).collect();
    }

    /// Writes `veils`: what the smoke takes of each of `lights`, which go by the place of their map, where they stand
    /// and the distance 1.0 stands for in it. `blocks` is how many places there are.
    pub fn fill_veils(&mut self, smoke: &[Puff], lights: &[(usize, Vec3, f32)], blocks: usize) {
        let (w, h) = (VEIL.x as usize, VEIL.y as usize);
        // The first time all are sent, or what the image starts with would pass for smoke.
        let first = self.veiled.len() != blocks;
        self.veiled.resize(blocks, false);
        self.fresh.resize(blocks, false);
        if !first && smoke.is_empty() && !self.veiled.contains(&true) {
            return;
        }
        self.veils.clear();
        self.veils.resize(blocks * w * h * 4, 0);
        let seen: Vec<Vec<Seen>> = lights
            .iter()
            .map(|&(_, from, scale)| {
                let ball = |&(at, r, dense): &Puff| {
                    let d = at.distance(from);
                    // Whoever stands in the smoke still sees out.
                    let clear = d > r + 0.1 && d < scale;
                    let dir = (at - from) / d.max(0.01);
                    let (up, wide) = (dir.z.clamp(-1.0, 1.0).asin(), (r / d.max(0.01)).min(1.0).asin());
                    clear.then_some(Seen { dir, d, r, dense, low: up - wide, high: up + wide })
                };
                smoke.iter().filter_map(ball).collect()
            })
            .collect();
        let mut balls_of: Vec<(&[Seen], f32)> = vec![(&[], 1.0); blocks];
        for (&(slot, _, scale), balls) in lights.iter().zip(&seen) {
            balls_of[slot] = (balls, scale);
        }
        for (i, (balls, _)) in balls_of.iter().enumerate() {
            // What held smoke is sent once more, to be cleared.
            self.fresh[i] |= first || self.veiled[i] || !balls.is_empty();
            self.veiled[i] = !balls.is_empty();
        }
        if smoke.is_empty() {
            return;
        }
        bands(&mut self.veils, w * 4, |line, row| {
            let (slot, y) = (line / h, line % h);
            let (balls, scale) = balls_of[slot];
            let up = lantern_ray_of(0, y, VEIL).z.asin();
            let near: Vec<_> = balls.iter().filter(|b| b.low < up && up < b.high).collect();
            if near.is_empty() {
                return;
            }
            for x in 0..w {
                let ray = lantern_ray_of(x, y, VEIL);
                let (mut sum, mut away) = (0.0, 0.0);
                for Seen { dir, d, r, dense, .. } in &near {
                    let along = dir.dot(ray);
                    let d2 = (1.0 - along * along) * d * d / (r * r);
                    if along > 0.0 && d2 < 1.0 {
                        let takes = dense * (1.0 - d2).powi(2);
                        (sum, away) = (sum + takes, away + takes * d);
                    }
                }
                if sum > 0.0 {
                    let texel = &mut row[x * 4..][..2];
                    texel[0] = share(1.0 - (-sum).exp());
                    texel[1] = share(away / sum / scale);
                }
            }
        });
    }
}

/// 0..1 as a byte.
fn share(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

fn first_cell(centre: Vec2) -> IVec2 {
    (centre / AIR_STEP).floor().as_ivec2() - AIR_SIDE as i32 / 2
}

fn area([a, b, c]: [Vec3; 3]) -> f32 {
    (b - a).cross(c - a).length() * 0.5
}

/// Hands over a triangle as points with the surface each stands for, cut up while it is large.
pub(super) fn points([a, b, c]: [Vec3; 3], limit: f32, put: &mut impl FnMut(Vec3, f32)) {
    let sides = [(b - c).length_squared(), (c - a).length_squared(), (a - b).length_squared()];
    let longest = if sides[0] >= sides[1].max(sides[2]) { 0 } else { 1 + (sides[2] > sides[1]) as usize };
    // What is larger than the block of air is no figure, and would take long to cut up.
    // A NaN corner fails every comparison and would be cut up for ever.
    if sides[longest] > 1600.0 || sides[longest].is_nan() {
        return;
    }
    if sides[longest] <= limit * limit {
        return put((a + b + c) / 3.0, area([a, b, c]));
    }
    let (tip, p, q) = [(a, b, c), (b, c, a), (c, a, b)][longest];
    let mid = (p + q) * 0.5;
    points([tip, p, mid], limit, put);
    points([tip, mid, q], limit, put);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Batch, Material};
    use crate::trace::MOON_LOW;
    use crate::trace::{MOON_SPAN, solids};
    use glam::vec3;

    fn block(centre: Vec3, half: Vec3) -> Bvh {
        let mut b = Batch::default();
        b.block(centre, half, 0.0, Vec3::ONE, Material::Wood);
        Bvh::new(solids(&b))
    }

    fn none() -> Bvh {
        Bvh::new(Vec::new())
    }

    /// The byte of the air at a place, by its own cell.
    fn air(shade: &Shade, p: Vec3) -> f32 {
        let cell = (p / AIR_STEP).floor().as_ivec3();
        let xy = cell.truncate().rem_euclid(IVec2::splat(AIR_SIDE as i32)).as_uvec2();
        let k = cell.z.rem_euclid(AIR_LAYERS as i32) as usize;
        let (x, y) = (k / 4 % AIR_ACROSS * AIR_SIDE + xy.x as usize, k / 4 / AIR_ACROSS * AIR_SIDE + xy.y as usize);
        shade.air[(y * AIR_SIDE * AIR_ACROSS + x) * 4 + k % 4] as f32 / 255.0
    }

    #[test]
    fn corners_and_what_a_figure_stands_on_are_shut_in_and_open_ground_is_not() {
        let wall = block(vec3(3.0, 0.0, 1.5), vec3(0.2, 3.0, 1.5));
        let centre = vec3(-7.0, 40.0, 0.0);
        let moved = |p: Vec3| p + centre;
        let wall_there = block(moved(vec3(3.0, 0.0, 1.5)), vec3(0.2, 3.0, 1.5));
        let mut shade = Shade::default();
        // Not at once, but the first time all is looked at; then moved on, a few columns are new.
        shade.look_round(&[&wall, &wall_there], Vec3::ZERO, false);
        for _ in 0..500 {
            shade.look_round(&[&wall, &wall_there], centre, false);
        }
        shade.fill_air(&none(), centre.truncate());
        let (open, corner) = (moved(vec3(-3.0, 0.1, 0.2)), moved(vec3(2.7, 0.1, 0.2)));
        assert!(air(&shade, open) > flat() * 0.75 && air(&shade, corner) < air(&shade, open) * 0.7);
        let before = air(&shade, open);
        let figure = block(open + Vec3::Z * 0.8, vec3(0.2, 0.2, 0.7));
        shade.fill_air(&figure, centre.truncate());
        assert!(air(&shade, open) < before * 0.7 && air(&shade, open + Vec3::X * 3.0) > before * 0.95);
        // It leaves nothing behind.
        shade.fill_air(&none(), centre.truncate());
        assert_eq!(air(&shade, open), before);
        // A NaN corner, in any of the three places, ends and hides nothing.
        for i in 0..3 {
            let mut corners = [open, open + Vec3::X * 0.1, open + Vec3::Z * 2.0];
            corners[i] = Vec3::NAN;
            let mut puts = 0;
            points(corners, POINT, &mut |at, _| {
                puts += 1;
                assert!(at.is_nan());
            });
            assert!(puts <= 1, "{puts}");
        }
        shade.fill_air(&block(Vec3::NAN, Vec3::ONE), centre.truncate());
        assert_eq!(air(&shade, open), before);
    }

    #[test]
    fn figures_and_smoke_stand_before_the_great_light_and_leave_nothing_behind() {
        let mut shade = Shade::default();
        let toward = vec3(0.6, 0.0, 0.8);
        let plane = Plane { toward, low: MOON_LOW, span: MOON_SPAN, base: 0.0 };
        let (at, puff) = (vec3(100.0, 50.0, 2.0), (vec3(103.0, 50.0, 2.0), 0.5, 0.5));
        let texel = |shade: &Shade, p: Vec3| {
            let g = p.truncate() - toward.truncate() / toward.z * p.z;
            let at = (g / CAST_TEXEL).floor().as_ivec2().rem_euclid(IVec2::splat(CAST_SIDE as i32)).as_uvec2();
            shade.cast[(at.y as usize * CAST_SIDE + at.x as usize) * 4..][..4].to_vec()
        };
        shade.fill_cast(&block(at, Vec3::splat(0.3)), &[puff], at.truncate(), plane, false);
        assert_eq!(shade.sent.len(), TILES);
        let (under, smoky) = (texel(&shade, at), texel(&shade, puff.0));
        let high = u16::from_be_bytes([under[0], under[1]]) as f32 / 65535.0 * MOON_SPAN + MOON_LOW;
        assert!((high - 2.3).abs() < 0.02 && under[2] == 0, "{high}");
        assert!(smoky[..2] == [0, 0] && smoky[2] > 80, "{smoky:?}");
        assert_eq!(texel(&shade, at + Vec3::Y * 2.0), [0; 4]);
        shade.fill_cast(&none(), &[], at.truncate(), plane, false);
        assert!(!shade.sent.is_empty() && shade.sent.len() < 6 && shade.cast.iter().all(|&b| b == 0));
        shade.fill_cast(&none(), &[], at.truncate(), plane, false);
        assert!(shade.sent.is_empty());
    }

    #[test]
    fn smoke_veils_a_lamp_its_own_way_only() {
        let mut shade = Shade::default();
        let lamp = [(1, Vec3::Z, 10.0)];
        shade.fill_veils(&[(vec3(3.0, 0.0, 1.0), 0.8, 0.7)], &lamp, 2);
        // The row that looks level, in the second map.
        let taken = |shade: &Shade, x: usize| shade.veils[((VEIL.y * VEIL.x + VEIL.y / 2 * VEIL.x) as usize + x) * 4];
        assert!(taken(&shade, 0) > 80 && taken(&shade, 16) == 0 && taken(&shade, 32) == 0);
        shade.fresh.fill(false);
        shade.fill_veils(&[], &lamp, 2);
        assert!(shade.fresh == [false, true] && shade.veils.iter().all(|&b| b == 0));
        shade.fresh.fill(false);
        shade.fill_veils(&[], &lamp, 2);
        assert_eq!(shade.fresh, [false; 2]);
    }
}
