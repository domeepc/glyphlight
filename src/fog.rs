//! The lantern's light on the mist, summed along the view so that the shader only looks it up.
use super::pool::bands;
use super::trace::{Light, SLANT, lantern_seen};
use glam::{IVec2, Vec2, Vec3, ivec2};

/// Columns along each side, and ground units between them: room for a lantern of radius 8.9, so that
/// the light has died before the edge of the grid.
pub const SIDE: usize = 88;
pub const STEP: f32 = 0.3;
/// Height of the lantern's mist.
pub const TOP: f32 = 2.0;
/// Heights kept of it, one to a channel, and steps of the sum from one to the next.
pub(super) const KEPT: usize = 4;
pub(super) const FINE: usize = 2;
/// What of a sum goes into a texel, and how much thicker the mist is by water.
pub(super) const THICK: f32 = 0.14;
pub(super) const WET: f32 = 1.4;

/// Columns lie by world cell modulo `SIDE`, as the probes do.
#[derive(Default)]
pub struct Fog {
    sums: Vec<[f32; KEPT]>,
    /// RGBA: the root of the light between the viewer and each kept height, from the ground up.
    pub texels: Vec<u8>,
    first: IVec2,
    time: f32,
}

impl Fog {
    /// The next `fill` keeps nothing of the light so far.
    pub fn forget(&mut self) {
        self.time = f32::NEG_INFINITY;
    }
}

/// What a sum starts from: the grid's first cell, the way the view slants over the ground, and how far the light
/// eases toward the new sum this time.
pub(super) fn begin(lamp: Vec2, fog: &mut Fog, time: f32, turn: f32) -> (IVec2, Vec2, f32) {
    // The view turns with the camera.
    let slant = Vec2::from_angle(turn).rotate(SLANT);
    let first = ((lamp + slant * TOP * 0.5) / STEP).floor().as_ivec2() - SIDE as i32 / 2;
    // Nothing old is kept after the lantern was out, another scene's clock, or a jump across the wood.
    let since = time - fog.time;
    let fresh = fog.sums.is_empty() || !(0.0..0.1).contains(&since) || (first - fog.first).abs().max_element() > 4;
    let ease = if fresh { 1.0 } else { 1.0 - 0.8f32.powf(since * 60.0) };
    (fog.first, fog.time) = (first, time);
    fog.sums.resize(SIDE * SIDE, [0.0; KEPT]);
    (first, slant, ease)
}

/// Sums the light of the lantern at `from` as its map was last traced. `trace.frag` has a twin of it.
pub fn fill(light: &Light, (from, radius): (Vec3, f32), fog: &mut Fog, time: f32, turn: f32) {
    let lamp = from.truncate();
    let (first, slant, ease) = begin(lamp, fog, time, turn);
    let rise = TOP / (KEPT * FINE) as f32;
    bands(&mut fog.sums, SIDE * 4, |band, sums| {
        for (i, texel) in sums.iter_mut().enumerate() {
            let slot = ivec2((i % SIDE) as i32, (band * 4 + i / SIDE) as i32);
            let cell = first + (slot - first).rem_euclid(IVec2::splat(SIDE as i32));
            let ground = (cell.as_vec2() + 0.5) * STEP;
            let mut sum = 0.0;
            for k in (0..KEPT * FINE).rev() {
                let z = (k as f32 + 0.5) * rise;
                let p = ground - slant * z;
                if p.distance_squared(lamp) < radius * radius {
                    let to = p.extend(z + light.ground) - from;
                    let d = to.length().max(0.01);
                    let lit = (1.0 - d / radius).max(0.0).powf(1.7) * lantern_seen(&light.lantern, to / d, d);
                    sum += lit * (1.0 - z / TOP) * (1.0 + WET * light.damp(p)) * rise * 2.0;
                }
                if k % FINE == 0 {
                    texel[k / FINE] += (sum - texel[k / FINE]) * ease;
                }
            }
        }
    });
    fog.texels.clear();
    fog.texels.extend(fog.sums.as_flattened().iter().map(|s| ((s * THICK).min(1.0).sqrt() * 255.0 + 0.5) as u8));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Batch, Material};
    use crate::rays::Bvh;
    use glam::{vec2, vec3};

    const LAMP: (Vec3, f32) = (vec3(0.0, 0.0, 0.75), 8.9);

    fn filled(batch: Batch) -> Fog {
        let mut light = Light::new(&[(Vec2::ZERO, batch)]);
        light.trace_lantern(LAMP.0, LAMP.1, &Bvh::new(Vec::new()));
        let mut fog = Fog::default();
        fill(&light, LAMP, &mut fog, 0.0, 0.0);
        fog
    }

    /// The whole sum standing over a point of the ground.
    fn over(fog: &Fog, p: Vec2) -> f32 {
        let slot = (p / STEP).floor().as_ivec2().rem_euclid(IVec2::splat(SIDE as i32));
        fog.sums[slot.y as usize * SIDE + slot.x as usize][0]
    }

    #[test]
    fn a_block_shades_the_mist_behind_it_and_none_reaches_the_edge() {
        let mut wall = Batch::default();
        wall.block(vec3(2.0, 0.5, 1.0), vec3(0.2, 1.4, 1.5), 0.0, Vec3::ONE, Material::Stone);
        let fog = filled(wall);
        // Two points mirrored about the view's diagonal.
        let (behind, open) = (over(&fog, vec2(4.0, 1.0)), over(&fog, vec2(1.0, 4.0)));
        assert!(behind < open * 0.5, "{behind} {open}");

        let side = SIDE as i32;
        for i in 0..side {
            for edge in [ivec2(i, 0), ivec2(i, side - 1), ivec2(0, i), ivec2(side - 1, i)] {
                let slot = (fog.first + edge).rem_euclid(IVec2::splat(side));
                assert_eq!(fog.sums[(slot.y * side + slot.x) as usize], [0.0; KEPT]);
            }
        }
    }

    #[test]
    fn mist_is_thicker_over_water() {
        let shore = |water: bool| {
            let mut b = Batch::default();
            b.sheet(Vec2::ZERO, 8.0, 16, Material::Ground, |_| (-0.2, Vec3::ONE));
            if water {
                b.sheet(Vec2::ZERO, 8.0, 1, Material::Water, |_| (0.0, Vec3::ONE));
            }
            over(&filled(b), vec2(2.0, 2.0))
        };
        let (wet, dry) = (shore(true), shore(false));
        assert!(wet > dry * 1.3, "{wet} {dry}");
    }
}
