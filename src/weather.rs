//! Rain and snow: a few thousand drops in a box of the world round the camera, each a character. A drop is given
//! one ray along its fall when it starts, so that it ends on a roof rather than under it.
use super::camera::{AWAY, RIGHT, TALL};
use super::mesh::Glyph;
use super::rand::Rng;
use super::trace::Light;
use super::tracer::Frame;
use glam::{Vec2, Vec3, vec2, vec3};

/// Drops in the air at an amount of 1, in a box of `FULL` ground units or more along each side.
const RAIN: f32 = 3000.0;
const SNOW: f32 = 1500.0;
const FULL: f32 = 30.0;
/// Seconds a drop is seen where it has landed.
const SPLASH: f32 = 0.18;
const MELT: f32 = 0.6;

#[derive(Clone, Copy)]
struct Drop {
    /// Where it is at `high`, the height it falls from: over everything near.
    from: Vec2,
    high: f32,
    /// Units a second.
    fall: Vec3,
    /// When it leaves `high`, and how long it is in the air.
    start: f32,
    life: f32,
    on_water: bool,
    /// 0..1, its own: which character and how large.
    own: f32,
}

pub struct Drops {
    rain: Vec<Drop>,
    snow: Vec<Drop>,
    rng: Rng,
    time: f32,
    /// What there is to draw.
    pub glyphs: Vec<Glyph>,
}

impl Default for Drops {
    fn default() -> Self {
        Self { rain: Vec::new(), snow: Vec::new(), rng: Rng::new(17), time: 0.0, glyphs: Vec::new() }
    }
}

/// The square of ground the drops are kept in: its middle and half its side.
#[derive(Clone, Copy)]
struct Box2 {
    mid: Vec2,
    half: f32,
}

impl Box2 {
    /// Round the window at any turn, and toward the viewer, where what is high over the ground is seen from.
    fn round(frame: &Frame) -> Self {
        let away = Vec2::from_angle(frame.turn).rotate(AWAY);
        let half = vec2(frame.view.x, frame.view.y * 2.0).length() + 2.0;
        Self { mid: frame.centre - away * TALL * 0.6, half }
    }

    /// Carries a point that has been left behind to the far side, out of sight either way.
    fn wrap(self, p: Vec2) -> Vec2 {
        let off = p - self.mid;
        if off.abs().max_element() <= self.half {
            return p;
        }
        p - (off / (2.0 * self.half)).round() * 2.0 * self.half
    }
}

/// Casts `d`'s ray.
fn aim(d: &mut Drop, light: &Light) {
    let (far, on_water) = light.lands(d.from.extend(d.high), d.fall.normalize());
    (d.life, d.on_water) = (far / d.fall.length(), on_water);
}

/// Brings one kind of drop up to `time`: as many as `want`, each falling at `fall` and staying `linger` seconds where
/// it lands.
fn run(drops: &mut Vec<Drop>, rng: &mut Rng, light: &Light, within: Box2, kind: (usize, Vec3, f32), time: f32) {
    // `Light::ground` is 0 but with `Look::heights`, where drops fall from over the player.
    let ground = light.ground;
    let (want, fall, linger) = kind;
    let fresh = drops.is_empty();
    let reach = Vec2::splat(within.half);
    let high = (ground + TALL).max(light.top_over(within.mid - reach, within.mid + reach) + 0.1);
    let make = |rng: &mut Rng, start: f32| {
        let from = within.mid + vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * within.half;
        let fall = fall * rng.range(0.85, 1.15);
        let mut d = Drop { from, high, fall, start, life: 0.0, on_water: false, own: rng.unit() };
        aim(&mut d, light);
        d
    };
    while drops.len() < want {
        // The first come already on their way; later ones start in their own time, not all together.
        let whole = (high - ground).min(2.0 * TALL) / -fall.z;
        let start = time + if fresh { -rng.unit() * whole } else { rng.unit() * whole };
        let d = make(rng, start);
        drops.push(d);
    }
    let mut i = 0;
    while i < drops.len() {
        let end = drops[i].start + drops[i].life + linger;
        if time >= end {
            // One too many is let fall to the ground before it goes.
            if drops.len() > want {
                drops.swap_remove(i);
                continue;
            }
            drops[i] = make(rng, if time - end > 0.5 { time } else { end });
        } else {
            let d = &mut drops[i];
            let from = within.wrap(d.from);
            if from != d.from {
                (d.from, d.high) = (from, high);
                aim(d, light);
            }
        }
        i += 1;
    }
}

impl Drops {
    /// Nothing is left in the air: what comes next is another picture.
    pub fn clear(&mut self) {
        self.rain.clear();
        self.snow.clear();
        self.glyphs.clear();
    }

    pub fn fall(&mut self, light: &Light, frame: &Frame) {
        let (time, weather) = (frame.time, frame.weather);
        self.glyphs.clear();
        if time < self.time || time - self.time > 1.0 {
            self.clear();
        }
        self.time = time;
        if weather.rain <= 0.0 && weather.snow <= 0.0 && self.rain.is_empty() && self.snow.is_empty() {
            return;
        }
        let within = Box2::round(frame);
        let room = (2.0 * within.half / FULL).powi(2).min(1.0);
        let wind = weather.wind;
        let many = |amount: f32, most: f32| (amount * most * room).ceil() as usize;
        let rain = (wind * 4.0).extend(-13.0);
        let kind = (many(weather.rain, RAIN), rain, SPLASH);
        run(&mut self.rain, &mut self.rng, light, within, kind, time);
        let snow = (wind * 1.6).extend(-1.2);
        let kind = (many(weather.snow, SNOW), snow, MELT);
        run(&mut self.snow, &mut self.rng, light, within, kind, time);

        let right = Vec2::from_angle(frame.turn).rotate(RIGHT);
        let away = Vec2::from_angle(frame.turn).rotate(AWAY);
        let mut put = |pos: Vec3, ch: u8, size: f32, angle: f32, color: Vec3| {
            self.glyphs.push(Glyph { pos, color, ch: ch as f32, size, angle, sway: 0.0 });
        };
        for (drops, snow) in [(&self.rain, false), (&self.snow, true)] {
            for d in drops {
                let age = time - d.start;
                if age < 0.0 {
                    continue;
                }
                let mut pos = d.from.extend(d.high) + d.fall * age.min(d.life);
                let landed = (age - d.life) / if snow { MELT } else { SPLASH };
                // Comes out of nothing, so that none pops into view.
                let grown = (age * -d.fall.z).min(1.0);
                if snow {
                    let swing = (time * 1.7 + d.own * 40.0).sin() * 0.18 * (-landed * d.life).clamp(0.0, 1.0);
                    pos += (right * swing).extend(0.03);
                    let size = (0.16 + 0.12 * d.own) * grown * (1.0 - landed.max(0.0));
                    put(pos, if d.own > 0.8 { b'*' } else { b'.' }, size, 0.0, vec3(0.95, 0.9, 0.82));
                } else if landed < 0.0 {
                    // Along its fall as the window shows it.
                    let level = d.fall.truncate();
                    let shown = vec2(level.dot(right), level.dot(away) * 0.5 + d.fall.z * 0.866);
                    let angle = shown.x.atan2(-shown.y);
                    // Warm of itself, or the night's blue would make bars of it.
                    put(pos, b'|', (0.26 + 0.16 * d.own) * grown, angle, vec3(0.50, 0.46, 0.40));
                } else {
                    pos.z += 0.03;
                    let color = vec3(0.62, 0.58, 0.50);
                    if d.on_water {
                        put(pos, b'o', 0.1 + 0.25 * landed, 0.0, color);
                    } else {
                        put(pos, if d.own > 0.5 { b'\'' } else { b'.' }, 0.26 * (1.0 - 0.6 * landed), 0.0, color);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Batch, Material};
    use crate::renderer::Weather;

    #[test]
    fn rain_stays_out_from_under_a_roof_follows_the_camera_and_stops() {
        let mut b = Batch::default();
        b.block(vec3(20.0, 20.0, 3.0), vec3(4.0, 4.0, 0.1), 0.0, Vec3::ONE, Material::Wood);
        let light = Light::new(&[(Vec2::ZERO, b)]);
        let mut frame = Frame {
            centre: vec2(20.0, 20.0),
            view: vec2(7.0, 4.0),
            weather: Weather { rain: 1.0, ..Default::default() },
            ..Default::default()
        };
        let mut drops = Drops::default();
        for step in 0..120 {
            frame.time = step as f32 / 60.0;
            drops.fall(&light, &frame);
            let under = |g: &Glyph| g.pos.z < 2.8 && g.pos.truncate().distance(vec2(20.0, 20.0)) < 3.9;
            assert!(!drops.glyphs.iter().any(under), "at {step}");
        }
        assert!(drops.glyphs.len() > 1000);
        frame.centre += 30.0;
        frame.time += 0.1;
        drops.fall(&light, &frame);
        let within = Box2::round(&frame);
        assert!(drops.rain.iter().all(|d| (d.from - within.mid).abs().max_element() <= within.half + 1e-3));
        frame.weather.rain = 0.0;
        for _ in 0..90 {
            frame.time += 1.0 / 60.0;
            drops.fall(&light, &frame);
        }
        assert!(drops.rain.is_empty() && drops.glyphs.is_empty());
    }

    #[test]
    fn rain_lands_on_a_roof_higher_than_what_drops_fall_from_by_habit() {
        let mut b = Batch::default();
        b.block(vec3(20.0, 20.0, 11.9), vec3(4.0, 4.0, 0.1), 0.0, Vec3::ONE, Material::Wood);
        let light = Light::new(&[(Vec2::ZERO, b)]);
        let mut frame = Frame {
            centre: vec2(20.0, 20.0),
            view: vec2(7.0, 4.0),
            weather: Weather { rain: 1.0, ..Default::default() },
            ..Default::default()
        };
        let mut drops = Drops::default();
        let mut on_roof = 0;
        for step in 0..120 {
            frame.time = step as f32 / 60.0;
            drops.fall(&light, &frame);
            let under = |g: &&Glyph| g.pos.truncate().distance(vec2(20.0, 20.0)) < 3.9;
            assert!(drops.glyphs.iter().filter(under).all(|g| g.pos.z > 11.9), "at {step}");
            on_roof += drops.glyphs.iter().filter(under).filter(|g| g.pos.z < 12.1).count();
        }
        assert!(on_roof > 0);
    }
}
