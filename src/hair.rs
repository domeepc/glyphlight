//! Fur, grown from solids a batch already holds, and long hair that swings. Both are thin solids of their own, so they
//! are lit and written in characters like everything else.
use crate::mesh::{Batch, Material, Vertex};
use crate::rand::{Rng, noise};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;
use std::sync::LazyLock;

/// How a coat looks. It takes the colours of what it grows on, so a patterned hide has a patterned coat.
#[derive(Clone, Copy)]
pub struct Fur {
    pub length: f32,
    /// Width of a tuft at its root.
    pub thick: f32,
    /// Tufts to a square unit.
    pub density: f32,
    /// The way it is combed. No length stands on end, 1 leans over halfway, more lies flatter.
    pub lie: Vec3,
    /// 0 is brushed, 1 sticks out every way.
    pub unkempt: f32,
    /// What the colour beneath is multiplied by at the root, and at the tip.
    pub root: Vec3,
    pub tip: Vec3,
    /// How far the wind carries the tips, in lengths of the fur. It comes in waves as `time` passes.
    pub wind: Vec3,
    pub time: f32,
}

impl Default for Fur {
    fn default() -> Self {
        Self {
            length: 0.12,
            thick: 0.025,
            density: 1200.0,
            lie: vec3(0.0, 0.0, -1.5),
            unkempt: 0.2,
            root: Vec3::splat(0.7),
            tip: Vec3::splat(1.25),
            wind: Vec3::ZERO,
            time: 0.0,
        }
    }
}

/// One place along a strand: where it is, its radius, and which way is out of the body it grows on.
type Joint = (Vec3, f32, Vec3);

impl Batch {
    /// Grows `fur` on every triangle from the index `from` on: take `indices.len()` before adding what is to be furry.
    /// A tuft keeps its place on its triangle, so the coat of a thing modelled again each frame moves with it as
    /// long as it is made of the same shapes in the same order.
    pub fn fur(&mut self, from: usize, fur: &Fur) {
        let skin: Vec<[Vertex; 3]> = self.indices[from.min(self.indices.len())..]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| t.map(|i| self.vertices[i as usize]))
            .collect();
        let first = self.indices.len();
        for (t, [a, b, c]) in skin.into_iter().enumerate() {
            let area = area(&[a, b, c]);
            // Pure black is a painted shadow.
            if a.color == Vec3::ZERO || area < 1e-9 {
                continue;
            }
            let mut rng = Rng::new(t as u32 + 1);
            // The first numbers of neighbouring seeds are alike.
            (0..3).for_each(|_| _ = rng.unit());
            // The last tuft is only partly grown, so that none pops up when a limb stretches a little.
            let count = area * fur.density + rng.unit() - 0.5;
            for i in 0..count.ceil().max(0.0) as usize {
                let (mut u, mut v) = (rng.unit(), rng.unit());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let on = |a: Vec3, b: Vec3, c: Vec3| a + (b - a) * u + (c - a) * v;
                let root = on(a.pos, b.pos, c.pos);
                let out = on(a.normal, b.normal, c.normal).normalize_or(Vec3::Z);
                let color = on(a.color, b.color, c.color);
                let astray = vec3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * fur.unkempt;
                let (long, wave) = (rng.range(0.7, 1.15), rng.range(0.0, 0.8));
                let long = fur.length * long * (count - i as f32).min(1.0);
                let gust = 0.6 + 0.4 * (fur.time * 3.0 + wave - (root.x + root.y) * 3.0 + root.z).sin();
                // Combed along the skin, never into it.
                let along = |v: Vec3| v - out * v.dot(out).min(0.0);
                let flat = |v: Vec3| v - out * v.dot(out);
                let first = (out + flat(fur.lie) * 0.6 + along(astray) * 0.6).normalize_or(out);
                let last = (out * 0.5 + flat(fur.lie) + along(astray + fur.wind * gust)).normalize_or(out);
                let mid = root + first * long * 0.45;
                let path =
                    [(root, fur.thick * 0.5, out), (mid, fur.thick * 0.4, out), (mid + last * long * 0.55, 0.0, out)];
                self.strand(&path, color * fur.root, color * fur.tip, a.material);
            }
        }
        self.shadowless.push(first..self.indices.len());
    }

    /// About how many tufts `fur` would grow from the index `from` on.
    pub(crate) fn tufts(&self, from: usize, fur: &Fur) -> f32 {
        let corner = |i: u32| self.vertices[i as usize];
        self.indices[from..].as_chunks::<3>().0.iter().map(|t| area(&t.map(corner))).sum::<f32>() * fur.density
    }

    /// A three-sided thread through `path`, coloured from `root` to `tip`. It takes its light mostly as the body it
    /// grows on does: by its own sides, thin as it is, it would only glitter.
    fn strand(&mut self, path: &[Joint], root: Vec3, tip: Vec3, material: f32) {
        const SIDES: usize = 3;
        static ROUND: LazyLock<[Vec2; SIDES + 1]> =
            LazyLock::new(|| std::array::from_fn(|s| Vec2::from_angle(s as f32 / SIDES as f32 * TAU)));
        let rounds = &*ROUND;
        let (base, last) = (self.vertices.len(), path.len() - 1);
        for (i, &(at, radius, out)) in path.iter().enumerate() {
            let dir = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::Z);
            let u = dir.cross(out).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
            let v = u.cross(dir);
            // Never pure black, which is a painted shadow.
            let color = root.lerp(tip, i as f32 / last as f32).max(Vec3::splat(0.004));
            for round in rounds {
                let to = u * round.x + v * round.y;
                let normal = (out + to * 0.45).normalize_or(out);
                self.vertices.push(Vertex { pos: at + to * radius, normal, color, material });
            }
        }
        self.stitch(base, path.len(), SIDES + 1);
    }
}

fn area([a, b, c]: &[Vertex; 3]) -> f32 {
    (b.pos - a.pos).cross(c.pos - a.pos).length() * 0.5
}

/// Points along a lock, the root included.
const JOINTS: usize = 8;
/// Longest step it is moved by, in seconds.
const STEP: f32 = 1.0 / 120.0;
const GRAVITY: f32 = 9.8;
/// How far a curl turns over one unit of length, in radians.
const COILS: f32 = 40.0;

struct Lock {
    /// Where it grows from the head, and which way, as the head has them.
    root: Vec3,
    out: Vec3,
    at: [Vec3; JOINTS],
    speed: [Vec3; JOINTS],
}

/// Hair, a mane or a tail: locks that hang, swing and blow about, each drawn as a few strands. One belongs to one head,
/// and is kept from frame to frame.
pub struct Hair {
    /// 0 falls limp from its roots, 1 keeps its shape.
    pub stiffness: f32,
    /// 0 is straight, 1 is ringlets.
    pub curl: f32,
    /// Width of a strand at its root. Too thin for a pixel, it breaks into dots.
    pub thick: f32,
    /// How far the strands of a lock stand from one another at the root.
    pub spread: f32,
    /// Strands to a lock.
    pub strands: usize,
    length: f32,
    locks: Vec<Lock>,
    /// The head as of the last step, once there was one.
    head: Option<(Vec3, Quat)>,
    time: f32,
}

impl Hair {
    /// Hair of `length`, one lock to each of `roots`: where it grows, measured from the middle of the head, and the way
    /// it grows there. `scalp` makes them for a plain head.
    pub fn new(roots: &[(Vec3, Vec3)], length: f32) -> Self {
        let lock = |&(root, out): &(Vec3, Vec3)| Lock {
            root,
            out: out.normalize_or(Vec3::Z),
            at: [Vec3::ZERO; JOINTS],
            speed: [Vec3::ZERO; JOINTS],
        };
        Self {
            stiffness: 0.15,
            curl: 0.0,
            thick: 0.035,
            spread: 0.05,
            strands: 4,
            length,
            locks: roots.iter().map(lock).collect(),
            head: None,
            time: 0.0,
        }
    }

    /// Lets `dt` seconds pass, with the head now at `at` and turned by `turn`. The hair stays out of `balls`, each a middle
    /// and a radius: give it the head itself and the shoulders. A jump farther than its own length, as in a cut to
    /// another place, puts it down there at rest.
    pub fn step(&mut self, dt: f32, at: Vec3, turn: Quat, wind: Vec3, balls: &[(Vec3, f32)]) {
        let near = |h: &(Vec3, Quat)| h.0.distance(at) <= self.length.max(1.0);
        let (from, faced) = self.head.filter(near).unwrap_or_else(|| {
            self.locks.iter_mut().for_each(|lock| lock.rest(at, turn, self.length));
            (at, turn)
        });
        // With no time to move in, it stays on the head as that was.
        if dt <= 0.0 && self.head.is_some_and(|h| near(&h)) {
            return;
        }
        self.head = Some((at, turn));
        let steps = (dt.clamp(0.0, 0.1) / STEP).ceil() as usize;
        let h = dt.clamp(0.0, 0.1) / steps.max(1) as f32;
        for n in 1..=steps {
            let t = n as f32 / steps as f32;
            let (at, turn) = (from.lerp(at, t), faced.slerp(turn, t));
            self.time += h;
            for (i, lock) in self.locks.iter_mut().enumerate() {
                // No two locks catch the same gust, or they would move as one sheet.
                let gust = 0.3 + 1.4 * noise(vec2(self.time * 1.7 + i as f32 * 0.21, i as f32 * 0.37));
                lock.swing(h, at, turn, self.length, self.stiffness, wind * gust, balls);
            }
        }
    }

    /// Models it as of the last `step`, in colours from `root` to `tip`.
    pub fn draw(&self, b: &mut Batch, root: Vec3, tip: Vec3, material: Material) {
        let Some((middle, turn)) = self.head else { return };
        let last = (JOINTS - 1) as f32;
        // A curl needs more points than the lock it winds about: some six to a turn.
        let rows = if self.curl > 0.0 { JOINTS.max((self.length * COILS) as usize).min(64) } else { JOINTS };
        for (i, lock) in self.locks.iter().enumerate() {
            let mut rng = Rng::new(i as u32 + 1);
            (0..3).for_each(|_| _ = rng.unit());
            let out = turn * lock.out;
            let u = turn * lock.out.any_orthonormal_vector();
            let v = out.cross(u);
            // The strands of a lock wind together, or no ringlet would show.
            let phase = rng.range(0.0, TAU);
            for _ in 0..self.strands {
                let aside = rng.direction() * rng.range(0.3, 1.0) * self.spread;
                let (shade, long) = (rng.range(0.75, 1.2), rng.range(0.8, 1.0));
                let path: Vec<Joint> = (0..rows)
                    .map(|row| {
                        let t = row as f32 / (rows - 1) as f32;
                        let (k, part) = ((t * long * last) as usize, (t * long * last).fract());
                        let at = lock.at[k].lerp(lock.at[(k + 1).min(JOINTS - 1)], part);
                        let coil = Vec2::from_angle(phase + t * self.length * COILS) * self.curl * 0.3 * t.min(0.2);
                        // A lock draws together towards its end.
                        let off = aside * (1.0 - 0.6 * t) * (1.0 - 0.6 * self.curl) + coil;
                        // It thins out to nothing.
                        let radius = self.thick * 0.5 * (1.0 - t.powi(3));
                        (at + u * off.x + v * off.y, radius, (at - middle).normalize_or(out))
                    })
                    .collect();
                b.strand(&path, root * shade, tip * shade, material as u8 as f32);
            }
        }
    }
}

impl Lock {
    /// The way the piece that ends in joint `i` lies when the hair is as combed: out of the head, then down.
    fn combed(&self, i: usize) -> Vec3 {
        let t = i as f32 / (JOINTS - 1) as f32;
        (self.out * (1.0 - t).powi(3) + Vec3::NEG_Z * 1.4 * t).normalize_or(self.out)
    }

    fn rest(&mut self, at: Vec3, turn: Quat, length: f32) {
        self.at[0] = at + turn * self.root;
        for i in 1..JOINTS {
            self.at[i] = self.at[i - 1] + turn * self.combed(i) * length / (JOINTS - 1) as f32;
        }
        self.speed = [Vec3::ZERO; JOINTS];
    }

    #[allow(clippy::too_many_arguments)]
    fn swing(&mut self, h: f32, at: Vec3, turn: Quat, length: f32, stiffness: f32, wind: Vec3, balls: &[(Vec3, f32)]) {
        let seg = length / (JOINTS - 1) as f32;
        let was = self.at;
        self.at[0] = at + turn * self.root;
        for i in 1..JOINTS {
            let t = i as f32 / (JOINTS - 1) as f32;
            // The air carries it along, the ends more than what is near the head.
            let drag = 1.0 - (-3.0 * h).exp();
            self.speed[i] += (wind * (0.4 + t) - self.speed[i]) * drag + Vec3::NEG_Z * GRAVITY * h;
            let mut p = self.at[i] + self.speed[i] * h;
            // It grows out of the head stiffly, and is freer towards its end.
            let hold = 40.0 * stiffness * (1.0 - 0.7 * t) + 90.0 * (1.0 - t).powi(6);
            let combed = self.at[i - 1] + turn * self.combed(i) * seg;
            p = p.lerp(combed, 1.0 - (-hold * h).exp());
            // Out of what is in the way, and back to its length, over and over, as each undoes a little of the other.
            for _ in 0..4 {
                for &(c, r) in balls {
                    let off = p - c;
                    if off.length_squared() < r * r {
                        p = c + off.normalize_or(Vec3::Z) * r;
                    }
                }
                p = self.at[i - 1] + (p - self.at[i - 1]).normalize_or(Vec3::NEG_Z) * seg;
            }
            self.at[i] = p;
            // Capped, for a head may be flung about faster than any hair.
            self.speed[i] = ((p - was[i]) / h).clamp_length_max(30.0);
        }
    }
}

/// Roots for a head shaped like an ellipsoid of `radii`, whose face looks along `face`: evenly over its crown, sides
/// and back, down to the nape, and combed back from the face.
pub fn scalp(radii: Vec3, face: Vec3, locks: usize) -> Vec<(Vec3, Vec3)> {
    let face = face.normalize_or(Vec3::X);
    // About this share of a ball has hair on it.
    let spread = (locks as f32 / 0.56).ceil().max(1.0);
    (0..spread as usize)
        .map(|i| {
            // Evenly spaced points on a ball, by the golden angle.
            let z = 1.0 - (i as f32 + 0.5) / spread * 2.0;
            (Vec2::from_angle(i as f32 * 2.399_963) * (1.0 - z * z).sqrt()).extend(z)
        })
        .filter(|d| d.z > -0.35 && d.dot(face) < 0.1 + 0.85 * d.z.max(0.0))
        .map(|d| (d * radii, ((d / radii).normalize_or(d) - face * 1.2).normalize_or(d)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ball(stretch: f32) -> Batch {
        let mut b = Batch::default();
        b.blob(Vec3::ZERO, vec3(1.0, 1.0, stretch), 0.0, Vec3::ONE, Material::Cloth);
        b
    }

    #[test]
    fn a_coat_grows_outwards_and_stays_in_its_place() {
        let grown = |stretch: f32| {
            let mut b = ball(stretch);
            let bare = b.vertices.len();
            b.fur(0, &Fur { lie: Vec3::X * 2.0, unkempt: 1.0, ..Default::default() });
            b.vertices.split_off(bare)
        };
        let (one, two) = (grown(1.0), grown(1.0));
        assert!(one.len() > 12 * 9000 && one.iter().all(|v| v.pos.is_finite() && v.pos.length() > 0.9));
        let mut b = Batch::default();
        b.append(&ball(1.0));
        let bald = crate::trace::solids(&b).len();
        b.fur(0, &Fur::default());
        let mut twice = ball(1.0);
        twice.append(&b);
        twice.append(&ball(1.0));
        assert_eq!(crate::trace::solids(&twice).len(), bald * 3, "fur throws no shadow, and all else does");
        assert!(one.iter().zip(&two).all(|(a, b)| a.pos == b.pos));
        // Stretched a little, no tuft goes elsewhere: what is new is only just coming up.
        assert!(one[..12 * 20].iter().zip(&grown(1.001)).all(|(a, b)| a.pos.distance(b.pos) < 0.02));
    }

    #[test]
    fn a_painted_shadow_grows_none_and_fur_may_start_at_the_end() {
        let mut b = Batch::default();
        b.blob(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ZERO, Material::Glow);
        let bare = b.vertices.len();
        b.fur(0, &Fur::default());
        b.fur(b.indices.len(), &Fur::default());
        assert_eq!(b.vertices.len(), bare);
    }

    #[test]
    fn hair_hangs_blows_keeps_its_length_and_out_of_the_way() {
        let head = |x: f32| [(vec3(x, 0.0, 2.0), 0.2), (vec3(x, 0.0, 1.5), 0.3)];
        let roots = scalp(Vec3::splat(0.2), Vec3::X, 60);
        assert!((50..=70).contains(&roots.len()));
        let mut hair = Hair::new(&roots, 0.7);
        let mean = |h: &Hair| h.locks.iter().map(|l| l.at[JOINTS - 1]).sum::<Vec3>() / h.locks.len() as f32;
        let run = |h: &mut Hair, wind: Vec3| {
            (0..180).for_each(|_| h.step(1.0 / 60.0, head(0.0)[0].0, Quat::IDENTITY, wind, &head(0.0)))
        };
        run(&mut hair, Vec3::ZERO);
        let still = mean(&hair);
        assert!(still.z < 1.7);
        run(&mut hair, Vec3::Y * 8.0);
        assert!(mean(&hair).y > still.y + 0.1);
        // Flung about, and then moved to another place at once.
        for n in 0..240 {
            let x = (n as f32 * 0.4).sin() * 0.8 + if n > 200 { 500.0 } else { 0.0 };
            hair.step(
                [0.05, 0.0, 0.004][n % 3],
                head(x)[0].0,
                Quat::from_rotation_z(n as f32),
                Vec3::Y * 50.0,
                &head(x),
            );
            for lock in &hair.locks {
                let x = hair.head.unwrap().0.x;
                assert!(lock.at.windows(2).all(|p| (p[0].distance(p[1]) - 0.1).abs() < 0.001));
                assert!(
                    lock.at.iter().all(|p| p.distance(head(x)[0].0) > 0.15),
                    "{n} through the head {}",
                    lock.at.iter().map(|p| p.distance(head(x)[0].0)).fold(9.0, f32::min)
                );
            }
        }
    }

    #[test]
    fn hair_moves_alike_at_any_frame_rate() {
        let sway = |rate: usize| {
            let mut hair = Hair::new(&[(Vec3::ZERO, Vec3::X)], 1.0);
            for n in 0..=rate {
                hair.step(1.0 / rate as f32, vec3(n as f32 / rate as f32, 0.0, 0.0), Quat::IDENTITY, Vec3::ZERO, &[]);
            }
            hair.locks[0].at[JOINTS - 1]
        };
        assert!(sway(30).distance(sway(120)) < 0.05, "{} {}", sway(30), sway(120));
    }
}
