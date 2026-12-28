//! Plants: what a game plants with one call, and what the engine keeps of the wind and of who treads on them.
//! `glyph.vert` bends them.
use super::mesh::{Batch, Material};
use super::rand::{Rng, noise};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// Places where plants are pressed down that are kept at once.
pub const TREADS: usize = 64;
/// How near one another, in units, two of them count as one, and how far from the camera's target any are kept.
const APART: f32 = 0.35;
const FAR: f32 = 24.0;
/// How much of the way a plant goes down under a foot and comes up again, a second.
const DOWN: f32 = 14.0;
const UP: f32 = 1.1;
/// The spring that plants are to a wind that turns or drops: radians a second, and how much is lost, 1 all at once.
const SPRING: f32 = 3.2;
const LOSS: f32 = 0.35;

/// What `Batch::plant` plants.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plant {
    /// A round patch of grass; its size is the radius.
    Grass,
    /// A round stand of reeds, some 1.5 high; its size is the radius.
    Reeds,
    /// A low bush; its size is the height.
    Bush,
    /// Trunk and boughs of wood, twigs and leaves; its size is the height.
    Tree,
}

impl Batch {
    /// Plants one `kind` at `at` on level ground, `size` large and in leaves of about `color`; every `seed` gives
    /// another. Lay several small patches over uneven ground. With `Look::plants` they bend in the wind and under feet.
    pub fn plant(&mut self, kind: Plant, at: Vec3, size: f32, seed: u32, color: Vec3) {
        let mut rng = Rng::new(seed);
        // Room for so many to a square unit, spread evenly over a round.
        let spread = |rng: &mut Rng, per: f32| -> Vec<Vec2> {
            let many = (PI * size * size * per).ceil() as usize;
            (0..many).map(|_| rng.direction() * size * rng.unit().sqrt()).collect()
        };
        match kind {
            Plant::Grass => {
                for off in spread(&mut rng, 14.0) {
                    let pos = at + off.extend(0.0);
                    // Tufts: thick and tall here, thin and low there.
                    let rich = noise(pos.truncate() * 0.9 + 40.0);
                    if rng.unit() < 0.25 + rich {
                        let high = rng.range(0.22, 0.36) + 0.22 * rich;
                        let shade = color * rng.range(0.7, 1.15);
                        self.sprig(pos, rng.pick(b"/|\\/|\\',"), high, rng.range(-0.4, 0.4), 0.24, shade, 0.0, false);
                    }
                }
            }
            Plant::Reeds => {
                for off in spread(&mut rng, 2.6) {
                    let (root, long, lean) = (at + off.extend(0.0), rng.range(0.3, 0.46), rng.range(-0.05, 0.05));
                    let shade = color * rng.range(0.7, 1.15);
                    for i in 0..3 {
                        let up = i as f32 * long * 0.8;
                        self.sprig(root + Vec3::Z * up, b'|', long, lean, 0.13, shade, up, false);
                    }
                    let up = 2.9 * long * 0.8;
                    let head = vec3(0.42, 0.28, 0.14) * rng.range(0.7, 1.1);
                    self.sprig(root + Vec3::Z * up, rng.pick(b"I!i"), long * 0.8, lean, 0.13, head, up, false);
                }
            }
            Plant::Bush => {
                for _ in 0..(30.0 + 90.0 * size * size) as usize {
                    let (high, out) = rng.range(-0.1, 1.0).max(0.0).sin_cos();
                    let off = rng.direction() * out * size * rng.range(0.4, 0.75);
                    let up = high * 1.1 * size * rng.range(0.6, 1.0);
                    let leaf = (rng.pick(b"%&*o#"), rng.range(0.2, 0.32), rng.range(-0.6, 0.6));
                    // Darker below, where little light comes.
                    let shade = color * (0.45 + 0.65 * up / size) * rng.range(0.8, 1.2);
                    self.sprig(at + off.extend(up), leaf.0, leaf.1, leaf.2, 0.09, shade, up, true);
                }
            }
            Plant::Tree => self.tree(at, size, &mut rng, color),
        }
    }

    fn tree(&mut self, at: Vec3, high: f32, rng: &mut Rng, color: Vec3) {
        let bark = vec3(0.34, 0.23, 0.14);
        let bow = rng.direction() * high * 0.04;
        // Its middle at `t` of the height: bowed once, and straight again.
        let trunk = |t: f32| at + (bow * (t * PI).sin()).extend(t * high);
        let thick = high * 0.035;
        let path: Vec<(Vec3, f32)> =
            [-0.04, 0.05, 0.3, 0.55, 0.8].iter().map(|&t| (trunk(t), thick * (1.15 - t))).collect();
        self.tube(&path, bark, Material::Wood);
        // Boughs all round, the upper ones shorter and steeper.
        let (count, start) = (7, rng.range(0.0, TAU));
        let mut ends = vec![(trunk(0.8), high * 0.2)];
        for i in 0..count {
            let t = 0.4 + 0.38 * i as f32 / count as f32;
            let way = Vec2::from_angle(start + i as f32 * 2.4 + rng.range(-0.3, 0.3));
            let long = high * (0.42 - 0.3 * t) * rng.range(0.85, 1.15);
            let from = trunk(t);
            let mid = from + (way * long * 0.55).extend(long * 0.2);
            let end = from + (way * long).extend(long * rng.range(0.45, 0.7));
            self.tube(&[(from, thick * 0.5), (mid, thick * 0.32), (end, thick * 0.12)], bark, Material::Wood);
            ends.push((end, high * rng.range(0.13, 0.17)));
        }
        for (end, wide) in ends {
            let ball = |rng: &mut Rng| {
                let up = rng.range(-1.0, 1.0);
                let flat = rng.direction() * (1.0f32 - up * up).sqrt();
                (flat.extend(up * 0.75)) * wide * rng.unit().cbrt()
            };
            for _ in 0..7 {
                let pos = end + ball(rng) * 0.8;
                self.sprig(pos, rng.pick(b"/\\|Yy"), 0.4, rng.range(-0.8, 0.8), 0.035, bark, pos.z - at.z, false);
            }
            for _ in 0..(24.0 + 60.0 * wide * wide) as usize {
                let off = ball(rng);
                let pos = end + off;
                let shade = color * (0.85 + 0.35 * off.z / wide) * rng.range(0.75, 1.2);
                let leaf = (rng.pick(b"%&*#o@"), rng.range(0.22, 0.36), rng.range(-0.7, 0.7));
                self.sprig(pos, leaf.0, leaf.1, leaf.2, 0.035, shade, pos.z - at.z, true);
            }
        }
    }
}

/// What bends plants, brought up to each frame.
#[derive(Default)]
pub struct Bent {
    /// The wind as plants follow it, lagging and overshooting, and how fast that changes.
    wind: Vec2,
    speed: Vec2,
    /// Where feet are or were, and how far down plants are there, 0 to 1.
    treads: Vec<(Vec3, f32)>,
    time: Option<f32>,
}

impl Bent {
    /// The next `follow` has no past.
    pub fn forget(&mut self) {
        self.time = None;
    }

    /// Takes in the wind and those who stand on the ground round `centre` at `time`, and gives what the shaders need:
    /// the followed wind, then the treads and their number.
    pub fn follow(
        &mut self,
        wind: Vec2,
        walkers: impl Iterator<Item = Vec3>,
        centre: Vec2,
        time: f32,
    ) -> (Vec2, [[f32; 4]; TREADS], usize) {
        let step = self.time.map(|last| time - last).filter(|s| (0.0..=1.0).contains(s));
        self.time = Some(time);
        if let Some(step) = step {
            let parts = (step * 120.0).ceil();
            for _ in 0..parts as usize {
                let dt = step / parts;
                self.speed += ((wind - self.wind) * SPRING - self.speed * 2.0 * LOSS) * SPRING * dt;
                self.wind += self.speed * dt;
            }
        } else {
            (self.wind, self.speed) = (wind, Vec2::ZERO);
            self.treads.clear();
        }
        let mut held = vec![false; self.treads.len()];
        for at in walkers.filter(|w| w.is_finite() && w.truncate().distance(centre) < FAR) {
            match (0..held.len()).find(|&i| self.treads[i].0.distance(at) < APART) {
                Some(i) => held[i] = true,
                None => {
                    self.treads.push((at, 0.0));
                    held.push(true);
                }
            }
        }
        for (tread, &held) in self.treads.iter_mut().zip(&held) {
            let (to, rate) = if held { (1.0, DOWN) } else { (0.0, UP) };
            tread.1 += (to - tread.1) * step.map_or(1.0, |s| 1.0 - (-rate * s).exp());
        }
        let mut kept: Vec<_> = held.into_iter().zip(self.treads.drain(..)).filter(|(h, t)| *h || t.1 > 0.02).collect();
        // shortcut: past `TREADS` the least pressed go at once; raise it if many walk through grass in one view.
        kept.sort_by(|a, b| (b.0, b.1.1).partial_cmp(&(a.0, a.1.1)).unwrap());
        kept.truncate(TREADS);
        self.treads.extend(kept.into_iter().map(|(_, t)| t));
        let mut out = [[0.0; 4]; TREADS];
        for (out, &(at, down)) in out.iter_mut().zip(&self.treads) {
            *out = at.extend(down).to_array();
        }
        (self.wind, out, self.treads.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::SPRIG;
    use glam::vec2;

    #[test]
    fn plants_stand_on_their_roots_and_the_same_seed_gives_the_same() {
        let at = vec3(60.0, 60.0, 1.0);
        for kind in [Plant::Grass, Plant::Reeds, Plant::Bush, Plant::Tree] {
            let of = |seed| {
                let mut b = Batch::default();
                b.plant(kind, at, 2.0, seed, vec3(0.2, 0.4, 0.2));
                b
            };
            let (a, b, other) = (of(1), of(1), of(2));
            assert!(a.glyphs.len() > 20, "{kind:?}");
            assert!(a.glyphs.iter().zip(&b.glyphs).all(|(a, b)| a.pos == b.pos && a.ch == b.ch));
            assert!(a.glyphs.iter().zip(&other.glyphs).any(|(a, b)| a.pos != b.pos));
            for g in &a.glyphs {
                assert!(g.pos.z >= at.z && g.pos.distance(at) < 4.0 && (32.0..128.0).contains(&(g.ch % SPRIG)));
                // As `glyph.vert` unpacks it.
                let up = (g.ch / SPRIG / 2.0).floor() / 16.0;
                assert!((g.pos.z - up - at.z).abs() <= 1.0 / 16.0, "{kind:?} {up}");
            }
            assert_eq!(a.vertices.is_empty(), kind != Plant::Tree);
        }
    }

    #[test]
    fn plants_overshoot_a_wind_that_drops_and_rise_after_feet() {
        let (mut bent, wind, foot) = (Bent::default(), vec2(1.0, 0.0), vec3(5.0, 5.0, 0.0));
        let none = || std::iter::empty();
        let (at_once, treads, n) = bent.follow(wind, [foot].into_iter(), Vec2::splat(5.0), 9.0);
        assert_eq!((at_once, treads[0], n), (wind, [5.0, 5.0, 0.0, 1.0], 1));
        let mut lowest = 1.0f32;
        for i in 1..=600 {
            let (now, treads, n) = bent.follow(Vec2::ZERO, none(), Vec2::splat(5.0), 9.0 + i as f32 / 60.0);
            lowest = lowest.min(now.x);
            assert!(now.is_finite() && (i > 30 || (n == 1 && treads[0][3] > 0.5)));
        }
        assert!((-0.6..-0.1).contains(&lowest), "{lowest}");
        assert!(bent.wind.length() < 1e-2 && bent.treads.is_empty());
        // Many feet fill the room there is; far ones and bad ones take none of it.
        let crowd = (0..200).map(|i| vec3(i as f32, 5.0, 0.0)).chain([Vec3::NAN]);
        assert_eq!(bent.follow(wind, crowd, Vec2::splat(5.0), 30.0).2, 29);
        assert_eq!(bent.follow(wind, (0..200).map(|i| vec3(i as f32 * 0.1, 5.0, 0.0)), Vec2::splat(5.0), 1.0).2, 50);
    }
}
