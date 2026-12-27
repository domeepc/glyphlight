//! The light that comes back off what the lantern hits, and how much sky reaches a place: a block of
//! probes on a world grid round the camera. Each remembers what its rays hit, so that a frame only
//! relights those points; new rays are cast only for the rows that walking brings in.
use super::trace::{Bvh, bands, lantern_seen, reaching};
use glam::{IVec2, Vec2, Vec3, Vec4, ivec2, vec2, vec3};

/// Probes along each side of the block, and layers of them.
pub const SIDE: usize = 48;
pub const LAYERS: usize = 6;
/// Ground units between probes, and height between layers.
pub const STEP: f32 = 0.5;
pub const RISE: f32 = 0.6;
/// Rays from each probe: the first half upward, the second the same downward.
const RAYS: usize = 16;
const REACH: f32 = 4.0;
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
    hits: [Option<Hit>; RAYS],
    open: f32,
    /// Shut in a trunk or a wall: it takes its neighbours' light instead.
    buried: bool,
    /// Bounced light and open sky, eased.
    light: Vec4,
}

#[derive(Clone, Copy, Default)]
struct Column {
    /// The world cell these probes stand in.
    cell: Option<IVec2>,
    probes: [Probe; LAYERS],
}

/// Columns lie by world cell modulo `SIDE`, so that one keeps its place while the block moves.
#[derive(Default)]
pub struct Probes {
    columns: Vec<Column>,
    time: f32,
    pub(super) texels: Vec<u8>,
}

fn ray(i: usize) -> Vec3 {
    let k = i % (RAYS / 2);
    let z = (k as f32 + 0.5) / (RAYS / 2) as f32;
    let turn = k as f32 * 2.399963 + if i < RAYS / 2 { 0.0 } else { 1.2 };
    let level = (1.0 - z * z).sqrt();
    vec3(turn.cos() * level, turn.sin() * level, if i < RAYS / 2 { z } else { -z })
}

fn trace(trees: &[&Bvh], from: Vec3) -> Probe {
    let mut probe = Probe { open: 1.0, ..Default::default() };
    let mut close = 0;
    for i in 0..RAYS {
        let dir = ray(i);
        // The ground is the plane at height 0.
        let ground = if dir.z < 0.0 { from.z / -dir.z } else { f32::INFINITY };
        let mut far = REACH.min(ground);
        let mut met = None;
        for t in trees {
            met = t.hit(from, dir, 0.0, &mut far).or(met);
        }
        let surface = match met {
            Some(t) => {
                let n = t.normal();
                Some((if n.dot(dir) > 0.0 { -n } else { n }, t.color() * 1.5))
            }
            None => (ground < REACH).then_some((Vec3::Z, SOIL)),
        };
        probe.hits[i] = surface.map(|(normal, albedo)| {
            close += (met.is_some() && far < 0.6) as usize;
            if i < RAYS / 2 {
                probe.open -= 2.0 / RAYS as f32;
            }
            Hit { pos: from + dir * far + normal * 0.02, normal, albedo }
        });
    }
    probe.buried = close >= RAYS * 3 / 4;
    probe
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
        let seen = lantern_seen(map, -to / d, d);
        sum += hit.albedo * ((1.0 - d / radius).powf(1.7) * square / d * seen);
    }
    sum * color / RAYS as f32
}

impl Probes {
    /// The next `update` keeps nothing of the light so far.
    pub fn forget(&mut self) {
        self.time = f32::NEG_INFINITY;
    }

    /// Traces the columns that are new round `centre`, relights all, and gives the image of them,
    /// `SIDE * LAYERS` wide and `SIDE` high: RGB the square root of the bounce, A the open sky.
    pub fn update(&mut self, trees: &[Bvh], map: &[u8], centre: Vec2, lamp: (Vec3, f32, Vec3), time: f32) -> &[u8] {
        // Eases a fifth of the way each sixtieth of a second, whatever the frame rate. After `forget`, all of it.
        let since = time - self.time;
        let ease = if since.is_finite() { 1.0 - 0.8f32.powf(since.clamp(0.0, 0.25) * 60.0) } else { 1.0 };
        self.time = time;
        self.columns.resize(SIDE * SIDE, Column::default());
        self.texels.resize(SIDE * SIDE * LAYERS * 4, 0);
        let first = (centre / STEP).floor().as_ivec2() - SIDE as i32 / 2;
        let all: Vec<&Bvh> = trees.iter().collect();
        bands(&mut self.columns, SIDE, |row, columns| {
            for (x, column) in columns.iter_mut().enumerate() {
                let slot = ivec2(x as i32, row as i32);
                let cell = first + (slot - first).rem_euclid(IVec2::splat(SIDE as i32));
                let at = (cell.as_vec2() + 0.5) * STEP;
                let fresh = column.cell != Some(cell);
                if fresh {
                    let near = reaching(&all, at - REACH, at + REACH);
                    let probes = std::array::from_fn(|k| trace(&near, at.extend((k as f32 + 0.5) * RISE)));
                    (column.cell, column.probes) = (Some(cell), probes);
                }
                let lamp_near = lamp.1 > 0.0 && at.distance(vec2(lamp.0.x, lamp.0.y)) < lamp.1 + REACH;
                for probe in &mut column.probes {
                    let back = if lamp_near { bounce(probe, map, lamp) } else { Vec3::ZERO };
                    let now = back.extend(probe.open);
                    probe.light = if fresh { now } else { probe.light.lerp(now, ease) };
                }
            }
        });
        for y in 0..SIDE {
            for x in 0..SIDE {
                for k in 0..LAYERS {
                    let at = |x: usize, y: usize| &self.columns[y % SIDE * SIDE + x % SIDE].probes[k];
                    let probe = at(x, y);
                    let mut light = probe.light;
                    if probe.buried {
                        let by = [at(x + 1, y), at(x + SIDE - 1, y), at(x, y + 1), at(x, y + SIDE - 1)];
                        let clear: Vec<Vec4> = by.iter().filter(|p| !p.buried).map(|p| p.light).collect();
                        if !clear.is_empty() {
                            light = clear.iter().sum::<Vec4>() / clear.len() as f32;
                        }
                    }
                    let [r, g, b] = light.truncate().to_array().map(|c| c.min(1.0).sqrt());
                    let texel = [r, g, b, light.w].map(|c| (c * 255.0 + 0.5) as u8);
                    self.texels[(y * SIDE * LAYERS + k * SIDE + x) * 4..][..4].copy_from_slice(&texel);
                }
            }
        }
        &self.texels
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
        probes.update(&[], &[], Vec2::ZERO, off, 0.0);
        let p = vec2(3.2, -1.1);
        let cell = over(&probes, p).cell;
        probes.update(&[], &[], vec2(2.0, 1.0), off, 0.1);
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
    fn open_sky_is_whole_in_the_open_and_less_under_a_roof() {
        let roof = [block(vec3(0.0, 0.0, 2.0), vec3(2.0, 2.0, 0.1), Vec3::ONE)];
        let mut probes = Probes::default();
        probes.update(&roof, &[], Vec2::ZERO, (Vec3::ZERO, 0.0, Vec3::ONE), 0.0);
        assert!(over(&probes, vec2(0.2, 0.2)).probes[1].open <= 0.5);
        assert_eq!(over(&probes, vec2(8.0, 8.0)).probes[1].open, 1.0);
    }
}
