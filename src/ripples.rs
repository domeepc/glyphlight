//! Steps in water: the rings that spread from each, which `rings()` in `common.glsl` turns into waves, and the drops
//! that jump up.
use super::mesh::{Glyph, WATER_LEVEL};
use super::rand::Rng;
use glam::{Vec2, Vec3, vec3};

/// Rings that are seen at once.
pub const MOST: usize = 32;
/// Seconds a ring lasts.
pub const LIFE: f32 = 2.6;
/// The weakest step that throws up drops, and how far above the water one may be to stir it: not on a bridge.
const SPLASHES: f32 = 0.3;
const OVER: f32 = 0.4;
/// Units a second, a second.
const FALLS: f32 = 9.0;

struct Ring {
    at: Vec3,
    strength: f32,
    born: f32,
}

#[derive(Default)]
pub struct Rings(Vec<Ring>);

impl Rings {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn start(&mut self, at: Vec3, strength: f32, time: f32) {
        if !at.is_finite() || strength.is_nan() || strength <= 0.0 {
            return;
        }
        // shortcut: the oldest goes at once, seen only if more than `MOST` start within some two seconds.
        if self.0.len() == MOST {
            self.0.remove(0);
        }
        self.0.push(Ring { at, strength: strength.min(1.0), born: time });
    }

    /// For the shaders, once those that are over at `time`, or not yet begun, are let go: where, how long ago and how
    /// strong, below 0 for one that is not in open water, by `water`, or too high over it. And how many there are.
    pub fn uniforms(&mut self, time: f32, water: impl Fn(Vec2) -> bool) -> ([[f32; 4]; MOST], usize) {
        self.0.retain(|r| (0.0..LIFE).contains(&(time - r.born)));
        let mut out = [[0.0; 4]; MOST];
        for (out, r) in out.iter_mut().zip(&self.0) {
            let open = r.at.z <= WATER_LEVEL + OVER && water(r.at.truncate());
            let strength = if open { r.strength } else { -r.strength };
            *out = [r.at.x, r.at.y, time - r.born, strength];
        }
        (out, self.0.len())
    }

    /// The drops in the air at `time`. `glyph.vert` shows those over water alone.
    pub fn drops(&self, time: f32) -> Vec<Glyph> {
        let mut out = Vec::new();
        for r in self.0.iter().filter(|r| r.strength >= SPLASHES) {
            let (age, foot) = (time - r.born, r.at.with_z(r.at.z.max(WATER_LEVEL)));
            // Its own drops, the same ones every frame.
            let mut rng = Rng::new(r.born.to_bits() ^ r.at.x.to_bits());
            for _ in 0..(2.0 + 7.0 * r.strength) as usize {
                let up = rng.range(1.2, 2.6) * (0.6 + 0.4 * r.strength);
                let way: Vec2 = rng.direction() * rng.range(0.3, 1.1);
                let (ch, size) = (rng.pick(b"'.,o"), rng.range(0.14, 0.26));
                let high = up * age - 0.5 * FALLS * age * age;
                if high >= 0.0 {
                    // Off the ankle, and out of nothing, so that none pops into view.
                    let pos = foot + (way * (0.15 + age)).extend(high);
                    let size = size * (age * 20.0).min(1.0) * (high * 20.0).min(1.0);
                    out.push(Glyph { pos, color: vec3(0.62, 0.62, 0.60), ch: ch as f32, size, angle: 0.0, sway: 0.0 });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_age_with_the_scenes_time_and_the_oldest_give_way() {
        let mut rings = Rings::default();
        rings.start(Vec3::ZERO, 0.0, 1.0);
        rings.start(Vec3::NAN, 1.0, 1.0);
        rings.start(Vec3::ZERO, f32::NAN, 1.0);
        assert_eq!(rings.uniforms(1.0, |p| p.x < 9.0).1, 0);
        rings.start(vec3(3.0, 4.0, -0.5), 7.0, 1.0);
        rings.start(vec3(3.0, 4.0, 1.0), 0.2, 1.0);
        rings.start(vec3(9.0, 4.0, -0.5), 0.2, 1.0);
        let (all, n) = rings.uniforms(1.5, |p| p.x < 9.0);
        assert_eq!((n, all[0], all[1]), (3, [3.0, 4.0, 0.5, 1.0], [3.0, 4.0, 0.5, -0.2]));
        // On dry land.
        assert_eq!(all[2], [9.0, 4.0, 0.5, -0.2]);
        // Only the strong one splashes, from the water and not from the bed, the same drops when asked again.
        let drops = rings.drops(1.1);
        assert!(!drops.is_empty() && drops.iter().all(|g| g.pos.z >= WATER_LEVEL));
        assert!(rings.drops(1.1).iter().zip(&drops).all(|(a, b)| a.pos == b.pos));
        assert!(rings.drops(2.5).is_empty());
        // Time that runs back has none, nor has much later.
        assert_eq!(rings.uniforms(0.9, |p| p.x < 9.0).1, 0);
        (0..99).for_each(|i| rings.start(Vec3::X * i as f32, 1.0, 2.0));
        assert_eq!(
            (rings.uniforms(2.0, |p| p.x < 9.0).1, rings.uniforms(2.0, |p| p.x < 9.0).0[MOST - 1][0]),
            (MOST, 98.0)
        );
        assert_eq!(rings.uniforms(2.0 + LIFE, |p| p.x < 9.0).1, 0);
    }
}
