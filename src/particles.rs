//! Particles: fire, smoke, sparks, dust, leaves and whatever else is many, small and soon gone, each a character. An
//! `Emitter` is stepped and drawn by whoever owns it, as `Physics` and `Hair` are: it needs no window, and stops when
//! the game does. The renderer lights what it draws; see `Look::shadows` for the shadow that smoke throws.
use super::mesh::Batch;
use super::rand::Rng;
use super::renderer::Lamp;
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// The most particles one emitter may hold.
pub const MOST: usize = 5000;
/// Longest step they are moved by, and the longest a call lets pass, in seconds.
const STEP: f32 = 1.0 / 30.0;
const LONGEST: f32 = 0.25;
/// Ground units a second of the air in a wind of strength 1.
const BLOWS: f32 = 4.0;
/// Shares of its life in which a particle comes and goes, so that none pops.
const COMES: f32 = 0.15;
const GOES: f32 = 0.45;
/// How far the light of a fire may wander before its lamp follows, and how close it then comes: a lamp that moves has
/// its shadows traced anew.
const STRAYS: f32 = 0.4;

/// Where an emitter's particles begin, about its `at`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Point,
    /// Its radius.
    Ball(f32),
    /// Half its size.
    Box(Vec3),
    /// From `at` to `at` and this.
    Line(Vec3),
}

/// What becomes of a particle that meets something.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Meets {
    /// It passes through, and nothing is asked.
    Nothing,
    Dies,
    /// It stays where it fell. Water carries off what would bounce or lie there.
    Lies,
    /// With this share of its speed.
    Bounces(f32),
}

/// A place where the way of a particle ends, as `Renderer::meets` finds it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Met {
    pub at: Vec3,
    pub normal: Vec3,
    pub water: bool,
}

#[derive(Clone, Copy)]
struct Particle {
    at: Vec3,
    speed: Vec3,
    age: f32,
    life: f32,
    /// 0..1, its own: how large it is and how the air stirs it.
    own: f32,
    angle: f32,
    spin: f32,
    ch: u8,
    lies: bool,
}

/// Its fields may be changed at any time; what is in the air goes on by them.
#[derive(Clone)]
pub struct Emitter {
    /// Where it stands. Moved, it leaves a trail.
    pub at: Vec3,
    pub shape: Shape,
    /// How many begin each second; see `burst` for many at once.
    pub rate: f32,
    /// The shortest and the longest life, in seconds.
    pub life: (f32, f32),
    /// What they begin with, in units a second, and how far from it any may be, every way.
    pub velocity: Vec3,
    pub spread: f32,
    /// Units a second gained each second upwards: -9.8 is a stone, above 0 what is hot rises.
    pub lift: f32,
    /// How soon the air takes them along, a second: 0 is never, 5 at once. What rises settles at `lift / drag`.
    pub drag: f32,
    /// How fast the air whirls about, in units a second. It is felt as the wind is, by `drag`.
    pub turbulence: f32,
    /// Radians a second any may turn, either way.
    pub spin: f32,
    /// Height of the character at first and at last.
    pub size: [f32; 2],
    /// Over its life: at first, half way and at last.
    pub color: [Vec3; 3],
    /// How much of what is behind it hides, 0 to 1, when it is fully there.
    pub opacity: f32,
    /// Its character over its life, first to last; with `mixed`, any one of them for good.
    pub chars: Vec<u8>,
    pub mixed: bool,
    /// It gives off its own light and has a halo. Otherwise it is lit, and lies in shadow, where it is.
    pub glows: bool,
    /// How much of the light through its middle one takes, 0 to 1, for the shadow of them all under `Look::shadows`.
    pub thick: f32,
    pub meets: Meets,
    /// How far all of it together shines and in what colour, at its usual strength: see `lamp`.
    pub light: Option<(f32, Vec3)>,
    /// No more than this many at a time, up to `MOST`.
    pub most: usize,
    rng: Rng,
    particles: Vec<Particle>,
    /// The share of the next particle that is due, and how many are asked for at once.
    due: f32,
    asked: usize,
    /// Where it stood after the last step.
    was: Option<Vec3>,
    time: f32,
    /// Where its light stands, from `at`, and how strong it is.
    shines: (Vec3, f32),
}

impl Emitter {
    /// Grey specks that hang in the air, for you to change. The same seed and steps give the same particles.
    pub fn new(at: Vec3, seed: u32) -> Self {
        Self {
            at,
            shape: Shape::Point,
            rate: 20.0,
            life: (1.0, 2.0),
            velocity: Vec3::ZERO,
            spread: 0.2,
            lift: 0.0,
            drag: 1.0,
            turbulence: 0.0,
            spin: 0.0,
            size: [0.15, 0.15],
            color: [Vec3::splat(0.6); 3],
            opacity: 1.0,
            chars: b".".to_vec(),
            mixed: false,
            glows: false,
            thick: 0.0,
            meets: Meets::Nothing,
            light: None,
            most: 500,
            rng: Rng::new(seed),
            particles: Vec::new(),
            due: 0.0,
            asked: 0,
            was: None,
            time: 0.0,
            shines: (Vec3::ZERO, 0.0),
        }
    }

    /// Flames over a hearth of this radius. It lights what is round it, by `lamp`.
    pub fn fire(at: Vec3, size: f32, seed: u32) -> Self {
        Self {
            shape: Shape::Ball(size * 0.8),
            rate: 130.0,
            life: (0.45, 1.1),
            velocity: Vec3::Z * size * 1.5,
            spread: size * 0.5,
            lift: size * 18.0,
            drag: 3.0,
            turbulence: size * 2.0,
            spin: 0.8,
            size: [size * 0.95, size * 0.3],
            color: [vec3(1.0, 0.78, 0.32), vec3(1.0, 0.42, 0.08), vec3(0.55, 0.09, 0.02)],
            opacity: 0.75,
            chars: b"#%&*^'".to_vec(),
            glows: true,
            light: Some((size * 6.0 + 7.0, vec3(2.6, 1.3, 0.5))),
            ..Self::new(at, seed)
        }
    }

    /// Smoke from an opening of this radius, thick enough to throw a soft shadow.
    pub fn smoke(at: Vec3, size: f32, seed: u32) -> Self {
        Self {
            shape: Shape::Ball(size * 0.6),
            rate: 22.0,
            life: (3.0, 5.5),
            velocity: Vec3::Z * 0.6,
            spread: size * 0.3,
            lift: 1.0,
            drag: 0.9,
            turbulence: 0.5,
            spin: 0.5,
            size: [size * 0.8, size * 3.5],
            color: [Vec3::splat(0.16), Vec3::splat(0.3), Vec3::splat(0.36)],
            opacity: 0.3,
            chars: b"%&8@oO".to_vec(),
            mixed: true,
            thick: 0.35,
            ..Self::new(at, seed)
        }
    }

    /// Sparks thrown up that fall and hop. For an anvil set `rate` to 0 and `burst` at each stroke.
    pub fn sparks(at: Vec3, size: f32, seed: u32) -> Self {
        Self {
            shape: Shape::Ball(size * 0.4),
            rate: 9.0,
            life: (0.7, 1.8),
            velocity: Vec3::Z * 3.2,
            spread: 1.3,
            lift: -4.0,
            drag: 0.7,
            turbulence: 1.5,
            size: [0.14, 0.09],
            color: [vec3(1.0, 0.85, 0.5), vec3(1.0, 0.5, 0.12), vec3(0.6, 0.12, 0.03)],
            chars: b"*+.".to_vec(),
            glows: true,
            meets: Meets::Bounces(0.35),
            ..Self::new(at, seed)
        }
    }

    /// Motes that hang in a room of this half size, seen where light falls on them.
    pub fn dust(at: Vec3, half: Vec3, seed: u32) -> Self {
        Self {
            shape: Shape::Box(half),
            rate: 40.0,
            life: (5.0, 10.0),
            spread: 0.05,
            lift: -0.02,
            turbulence: 0.15,
            size: [0.2, 0.2],
            color: [vec3(1.0, 0.95, 0.82); 3],
            opacity: 0.9,
            chars: b"..,'`*".to_vec(),
            mixed: true,
            ..Self::new(at, seed)
        }
    }

    /// Leaves that fall out of a crown of this half size, drift with the wind and lie where they come down.
    pub fn leaves(at: Vec3, half: Vec3, seed: u32) -> Self {
        Self {
            shape: Shape::Box(half),
            rate: 5.0,
            life: (7.0, 12.0),
            spread: 0.3,
            lift: -1.6,
            drag: 1.8,
            turbulence: 1.2,
            spin: 3.0,
            size: [0.24, 0.24],
            color: [vec3(0.75, 0.42, 0.1), vec3(0.7, 0.3, 0.08), vec3(0.45, 0.2, 0.07)],
            chars: b"%&*vo".to_vec(),
            mixed: true,
            meets: Meets::Lies,
            ..Self::new(at, seed)
        }
    }

    /// Has this many more begin with the next step, where it stands by then: a splash, a stroke
    /// on an anvil, a puff of dust under a foot.
    pub fn burst(&mut self, count: usize) {
        self.asked = (self.asked + count).min(MOST);
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        self.particles.len()
    }

    /// Lets `dt` seconds pass, in the wind of `Weather::wind`. `meets` is asked, for each that `meets` anything, what
    /// lies between two points: `|a, b| renderer.meets(a, b)`, a ray of your physics, or `|_, _| None`.
    pub fn step(&mut self, dt: f32, wind: Vec2, mut meets: impl FnMut(Vec3, Vec3) -> Option<Met>) {
        let from = self.was.replace(self.at).unwrap_or(self.at);
        let dt = if dt.is_finite() { dt.clamp(0.0, LONGEST) } else { 0.0 };
        if dt == 0.0 {
            return;
        }
        let steps = (dt / STEP).ceil();
        let h = dt / steps;
        for n in 0..steps as usize {
            // Not a number is none.
            self.due += if self.rate > 0.0 { self.rate.min(1e6) * h } else { 0.0 };
            let new = self.due as usize;
            self.due -= new as f32;
            let burst = std::mem::take(&mut self.asked);
            let room = self.most.min(MOST).saturating_sub(self.particles.len());
            for i in 0..new.saturating_add(burst).min(room) {
                // A stream is spread along the way it has moved, a burst is where it is now.
                let share = if i < burst { 1.0 } else { (n as f32 + self.rng.unit()) / steps };
                let one = self.begin(from.lerp(self.at, share));
                self.particles.push(one);
            }
            self.time += h;
            let (time, lift, drag) = (self.time, self.lift, self.drag.max(0.0));
            let (whirl, end) = (self.turbulence, self.meets);
            let wind = (wind * BLOWS).extend(0.0);
            self.particles.retain_mut(|p| {
                p.age += h;
                if p.age >= p.life {
                    return false;
                }
                if p.lies {
                    return true;
                }
                let air = wind + stirred(p.at, time, p.own) * whirl;
                p.speed += (air - p.speed) * (1.0 - (-drag * h).exp()) + Vec3::Z * lift * h;
                p.angle += p.spin * h;
                let to = p.at + p.speed * h;
                let Some(met) = (if end == Meets::Nothing { None } else { meets(p.at, to) }) else {
                    p.at = to;
                    return true;
                };
                p.at = met.at + met.normal * 0.02;
                match end {
                    Meets::Bounces(share) if !met.water => {
                        p.speed = (p.speed - 2.0 * p.speed.dot(met.normal) * met.normal) * share;
                        p.spin *= share;
                    }
                    Meets::Lies if !met.water => p.lies = met.normal.z > 0.5,
                    _ => return false,
                }
                true
            });
        }
        self.shine(dt);
    }

    fn begin(&mut self, at: Vec3) -> Particle {
        let rng = &mut self.rng;
        let mut within = || loop {
            let v = vec3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
            if v.length_squared() <= 1.0 {
                break v;
            }
        };
        let (off, any) = (within(), within());
        let from = match self.shape {
            Shape::Point => Vec3::ZERO,
            Shape::Ball(radius) => off * radius,
            Shape::Box(half) => vec3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * half,
            Shape::Line(to) => to * rng.unit(),
        };
        let (shortest, longest) = self.life;
        let life = rng.range(shortest.min(longest), longest.max(shortest));
        Particle {
            at: at + from,
            speed: self.velocity + any * self.spread,
            age: 0.0,
            // Not a number is no life at all.
            life: if life > 0.0 { life } else { 0.0 },
            own: rng.unit(),
            angle: if self.spin != 0.0 { rng.range(0.0, TAU) } else { 0.0 },
            spin: rng.range(-1.0, 1.0) * self.spin,
            ch: if self.chars.is_empty() { b'.' } else { rng.pick(&self.chars) },
            lies: false,
        }
    }

    /// Where the light of what is in the air stands, and how strong it is beside the usual.
    fn shine(&mut self, dt: f32) {
        let (sum, mid) = self.particles.iter().fold((0.0, Vec3::ZERO), |(sum, mid), p| {
            let there = there(p.age / p.life) * (1.0 - 0.5 * p.age / p.life);
            (sum + there, mid + (p.at - self.at) * there)
        });
        // What a steady stream holds; for bursts, fifty.
        let usual = self.rate * (self.life.0 + self.life.1) * 0.5 * 0.55;
        let usual = if usual > 0.0 { usual } else { 50.0 };
        let (at, strength) = &mut self.shines;
        let now = (sum / usual).min(1.5);
        // Eased, or it would flicker by every single spark.
        *strength += (now - *strength) * (1.0 - (-dt * 18.0).exp());
        let mid = if sum > 0.0 { mid / sum } else { *at };
        if *at == Vec3::ZERO || at.distance(mid) > STRAYS {
            *at = mid;
        }
    }

    /// The lamp that all of it together is, for `Renderer::lamps`, once `light` is set and something burns: one for
    /// each emitter, that flickers as the flames do and stands still while they do, so that its shadows are kept.
    pub fn lamp(&self) -> Option<Lamp> {
        let ((radius, color), (at, strength)) = (self.light?, self.shines);
        (strength > 0.01).then(|| Lamp { at: self.at + at, radius, color: color * strength })
    }

    /// Adds what there is to a batch, `Layers::actors` as a rule.
    pub fn draw(&self, b: &mut Batch) {
        for p in &self.particles {
            let t = p.age / p.life;
            let mid = |c: [Vec3; 3]| if t < 0.5 { c[0].lerp(c[1], t * 2.0) } else { c[1].lerp(c[2], t * 2.0 - 1.0) };
            let ch = if self.mixed || self.chars.is_empty() {
                p.ch
            } else {
                self.chars[((t * self.chars.len() as f32) as usize).min(self.chars.len() - 1)]
            };
            let size = (self.size[0] + (self.size[1] - self.size[0]) * t) * (0.7 + 0.6 * p.own);
            let shown = there(t) * self.opacity;
            b.puff(p.at, ch, size, p.angle, mid(self.color), shown, (!self.glows).then_some(self.thick));
        }
    }
}

/// 0..1: how much of a particle is there at this share of its life.
fn there(t: f32) -> f32 {
    let smooth = |x: f32| x.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
    smooth(t / COMES) * smooth((1.0 - t) / GOES)
}

/// How the air stirs at a place: whirls about a unit wide, that pass; within -1 and 1 each way.
fn stirred(p: Vec3, time: f32, own: f32) -> Vec3 {
    let t = time * 1.3 + own * 2.0;
    let wave = |a: f32, b: f32| ((a * 1.9 + t).sin() + (b * 3.1 - t * 1.7).sin()) * 0.5;
    vec3(wave(p.y, p.z), wave(p.z + 2.0, p.x), wave(p.x + 4.0, p.y) * 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mut e: Emitter, steps: usize) -> Emitter {
        (0..steps).for_each(|_| e.step(1.0 / 60.0, Vec2::X, |_, _| None));
        e
    }

    #[test]
    fn the_same_seed_and_steps_give_the_same_and_no_more_than_most() {
        let fire = || Emitter { most: 30, ..Emitter::fire(Vec3::ZERO, 0.5, 7) };
        let (mut a, mut b) = (Batch::default(), Batch::default());
        run(fire(), 200).draw(&mut a);
        run(fire(), 200).draw(&mut b);
        assert_eq!(a.soft.len(), 30);
        assert!(a.soft.iter().zip(&b.soft).all(|(a, b)| (a.pos, a.color, a.ch) == (b.pos, b.color, b.ch)));
        let mut one = Emitter { rate: 0.0, ..Emitter::sparks(Vec3::ZERO, 0.1, 1) };
        one = run(one, 1);
        // A burst starts where it stands by then, not on the way there.
        one.at.x = 9.0;
        one.burst(12);
        one = run(one, 1);
        assert!(one.count() == 12 && one.particles.iter().all(|p| p.at.x > 8.0));
        assert_eq!(run(one, 200).count(), 0);
        // What is no number does no harm.
        let mut odd = Emitter { rate: f32::NAN, life: (f32::NAN, 1.0), lift: f32::NAN, ..fire() };
        odd.burst(usize::MAX);
        odd.step(f32::NAN, Vec2::NAN, |_, _| None);
        odd.step(1.0, Vec2::NAN, |_, _| None);
    }

    #[test]
    fn a_leaf_lies_a_spark_hops_and_water_takes_both() {
        let floor = |water: bool| {
            move |a: Vec3, b: Vec3| (b.z < 0.0 && a.z >= 0.0).then(|| Met { at: a.with_z(0.0), normal: Vec3::Z, water })
        };
        for (meets, water, left, lies) in [
            (Meets::Lies, false, 1, true),
            (Meets::Bounces(0.5), false, 1, false),
            (Meets::Dies, false, 0, false),
            (Meets::Lies, true, 0, false),
        ] {
            let drop = Emitter {
                rate: 0.0,
                lift: -9.8,
                drag: 0.0,
                life: (9.0, 9.0),
                spread: 0.0,
                meets,
                ..Emitter::new(Vec3::Z, 1)
            };
            let mut e = drop;
            e.burst(1);
            (0..60).for_each(|_| e.step(1.0 / 60.0, Vec2::ZERO, floor(water)));
            assert_eq!((e.count(), e.particles.iter().any(|p| p.lies)), (left, lies));
            assert!(e.particles.iter().all(|p| p.at.z >= 0.0));
        }
    }

    #[test]
    fn a_fire_is_one_lamp_that_stands_still() {
        let mut fire = run(Emitter::fire(Vec3::ONE, 0.5, 3), 120);
        let first = fire.lamp().unwrap();
        for _ in 0..600 {
            fire.step(1.0 / 60.0, Vec2::ZERO, |_, _| None);
            let lamp = fire.lamp().unwrap();
            assert!(lamp.at == first.at || lamp.at.distance(first.at) > STRAYS * 0.5);
            assert!(lamp.color.x > 1.0 && lamp.color.x < 4.0, "{}", lamp.color);
        }
        fire.rate = 0.0;
        assert!(run(fire, 300).lamp().is_none() && Emitter::smoke(Vec3::ZERO, 1.0, 1).lamp().is_none());
    }
}
