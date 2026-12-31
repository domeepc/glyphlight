//! A courtyard at night: a walker with a lantern among crates and falling balls, and a banner in the wind.
//!
//! Walk with WASD or the arrows, Space drops another ball, Escape leaves.
//! P shows where each frame's time goes, O measures what each switch of the look costs.
//! C opens the camera flight editor on `flight.txt`, V plays that file (and stops it).
//! `cargo run --example demo -- --shot <file.ppm> [<width>x<height>]` saves one picture and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::film::Flight;
use glyphlight::glam::{Quat, Vec2, Vec3, vec3};
use glyphlight::human::{Detail, Garment, Human, Wear};
use glyphlight::mesh::{Batch, Material};
use glyphlight::miniquad::KeyCode;
use glyphlight::physics::{Body, BodyId, BodyKind, Cloth, Physics, STEP, Shape};
use glyphlight::rand::{Rng, noise};
use glyphlight::renderer::Scene;
use glyphlight::rig::{Place, Rig};
use glyphlight::text::{self, Face};

const FLIGHT: &str = "flight.txt";
const MIDDLE: Vec2 = Vec2::new(64.0, 64.0);
/// Frames before `--shot` saves: four seconds.
const SHOT_FRAME: u64 = 240;
/// Units a second.
const WALK: f32 = 2.6;
/// How far right of the middle the banner's posts stand.
const BANNER_POSTS: [f32; 2] = [1.35, 3.0];

/// A point `right` and `away` of the middle as seen on screen.
fn at(right: f32, away: f32, up: f32) -> Vec3 {
    (MIDDLE + RIGHT * right + AWAY * away).extend(up)
}

/// Everything that stays where it is.
fn courtyard() -> Batch {
    let mut b = Batch::default();
    let mut rng = Rng::new(3);
    let yaw = RIGHT.to_angle();
    let paved = |p: Vec2| (p - MIDDLE).length() + noise(p * 0.9) * 2.0 < 6.0;
    b.sheet(MIDDLE - 28.0, 56.0, 112, Material::Ground, |p| {
        let soil = vec3(0.13, 0.20, 0.16).lerp(vec3(0.24, 0.21, 0.14), noise(p * 0.4));
        let slab = Vec3::splat(0.2 + 0.14 * noise(p * 1.6)) * vec3(1.05, 1.0, 0.9);
        (0.0, if paved(p) { slab } else { soil })
    });
    // A broken wall along the back, with a gap in it.
    for i in -9..=9 {
        let right = i as f32 * 0.95;
        if i == 2 || i == 3 {
            continue;
        }
        let height = 0.45 + noise(Vec2::splat(i as f32 * 0.7)) * 1.1;
        let stone = vec3(0.34, 0.34, 0.36) * rng.range(0.75, 1.1);
        b.block(at(right, 4.2, height * 0.5), vec3(0.45, 0.3, height * 0.5), yaw, stone, Material::Stone);
    }
    for (right, away, size) in [(-6.0, -0.5, 0.8), (6.2, 1.0, 1.0), (6.8, -2.6, 0.5), (-5.0, -3.6, 0.4)] {
        let radii = vec3(size, size, size * 1.3);
        b.blob(at(right, away, size * 0.6), radii, 0.5, vec3(0.3, 0.33, 0.34), Material::Stone);
    }
    // A kerb round the paving keeps what rolls from leaving.
    for i in 0..44 {
        let angle = i as f32 / 44.0 * std::f32::consts::TAU;
        let way = Vec2::from_angle(angle);
        let stone = vec3(0.3, 0.3, 0.31) * rng.range(0.7, 1.2);
        let at = (MIDDLE + way * 5.6).extend(0.1);
        b.block(at, vec3(0.16, 0.36, 0.14), angle, stone, Material::Stone);
    }
    // The banner's posts, in the wall's gap, and the bar between them.
    let wood = vec3(0.46, 0.33, 0.2);
    let [left, right] = BANNER_POSTS.map(|right| at(right, 3.6, 0.0));
    for foot in [left, right] {
        b.tube(&[(foot, 0.14), (foot + Vec3::Z * 3.4, 0.08)], wood, Material::Wood);
    }
    b.tube(&[(left + Vec3::Z * 3.33, 0.05), (right + Vec3::Z * 3.33, 0.05)], wood, Material::Wood);
    // Two lamps that give off light of their own.
    for (right, away, height, color) in [(-3.6, 2.7, 2.0, vec3(0.35, 0.9, 1.0)), (3.7, 2.8, 1.4, vec3(1.0, 0.45, 0.8))]
    {
        let foot = at(right, away, 0.0);
        b.tube(&[(foot, 0.3), (foot + Vec3::Z * height, 0.18)], vec3(0.3, 0.28, 0.26), Material::Stone);
        b.blob(foot + Vec3::Z * (height + 0.3), Vec3::splat(0.28), 0.0, color, Material::Glow);
    }
    // The wood behind.
    for _ in 0..46 {
        let foot = at(rng.range(-14.0, 14.0), rng.range(5.8, 14.0), 0.0);
        let lean = vec3(rng.range(-0.5, 0.5), rng.range(-0.5, 0.5), rng.range(3.5, 6.0));
        let girth = rng.range(0.18, 0.42);
        let bark = vec3(0.20, 0.17, 0.15) * rng.range(0.7, 1.2);
        b.tube(&[(foot, girth * 1.6), (foot + lean * 0.15, girth), (foot + lean, girth * 0.4)], bark, Material::Wood);
    }
    for _ in 0..9000 {
        let p = MIDDLE + Vec2::new(rng.range(-26.0, 26.0), rng.range(-26.0, 26.0));
        if paved(p) && rng.unit() > 0.03 {
            continue;
        }
        let green = vec3(0.17, 0.36, 0.23).lerp(vec3(0.36, 0.36, 0.17), rng.unit()) * rng.range(0.55, 1.2);
        b.glyph(p.extend(0.0), rng.pick(b"/|\\/|\\',"), rng.range(0.2, 0.4), rng.range(-0.55, 0.55), 0.22, green);
    }
    b
}

/// A banner held at four points of its top, closer together than it is wide, so that it hangs in folds.
fn hang_banner(physics: &mut Physics) -> BodyId {
    let middle = (BANNER_POSTS[0] + BANNER_POSTS[1]) * 0.5;
    let top = |along: f32, width: f32| at(middle + (along - 0.5) * width, 3.6, 3.27);
    let banner = physics.add_cloth(&Cloth {
        corner: top(0.0, 2.0),
        across: top(1.0, 2.0) - top(0.0, 2.0),
        down: Vec3::NEG_Z * 1.6,
        cols: 14,
        rows: 14,
        stiffness: 1.0,
        ..Default::default()
    });
    for col in [0, 4, 9, 13] {
        physics.hold(banner, col, 0, None);
        physics.move_hold(banner, col, 0, top(col as f32 / 13.0, 1.35));
    }
    banner
}

#[derive(Clone, Copy)]
struct Thing {
    id: BodyId,
    shape: Shape,
    color: Vec3,
}

struct Demo {
    physics: Physics,
    ground: Batch,
    walker: BodyId,
    facing: Vec2,
    /// Seconds into the walk, counted by the way covered.
    stride: f32,
    walking: bool,
    figure: Rig,
    /// Units a second that the walk is made for.
    pace: f32,
    things: Vec<Thing>,
    banner: BodyId,
    /// Seconds gone by, for the gusts.
    clock: f32,
    rng: Rng,
    /// Draws between the physics' steps; not for `--shot`.
    smooth: bool,
    /// The flight being played, and how many seconds into it.
    playing: Option<(Flight, f32)>,
}

impl Demo {
    fn new() -> Self {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        let ground = courtyard();
        physics.add_mesh(&ground);
        let walker = physics.add(&Body {
            kind: BodyKind::Kinematic,
            shape: Shape::Capsule { half: 0.55, radius: 0.35 },
            position: at(-4.0, -0.8, 0.91),
            // How hard he shoves.
            density: 8.0,
            ..Default::default()
        });
        let banner = hang_banner(&mut physics);
        let wears = [
            (Wear::Trousers, vec3(0.22, 0.24, 0.36)),
            (Wear::Shirt, vec3(0.5, 0.42, 0.3)),
            (Wear::Coat, vec3(0.6, 0.12, 0.08)),
            (Wear::Belt, vec3(0.24, 0.15, 0.08)),
            (Wear::Boots, vec3(0.24, 0.15, 0.08)),
            (Wear::Hat, vec3(0.62, 0.46, 0.14)),
        ];
        let wears = wears.map(|(kind, color)| Garment::new(kind, color)).into();
        let human = Human { wears, detail: Detail::Close, ..Default::default() };
        let mut demo = Self {
            physics,
            ground,
            walker,
            facing: RIGHT,
            stride: 0.0,
            walking: false,
            figure: human.rig(),
            pace: human.speeds()[0],
            things: Vec::new(),
            banner,
            clock: 0.0,
            rng: Rng::new(11),
            smooth: true,
            playing: None,
        };
        // A tower of crates to walk into, and two that stand about.
        let crates = [(-0.9, 0.0), (-0.9, 0.73), (-0.9, 1.46), (-0.9, 2.19), (1.0, 0.0), (2.1, 0.0)];
        for (i, (right, up)) in crates.into_iter().enumerate() {
            let wood = if i % 2 == 0 { vec3(0.55, 0.36, 0.18) } else { vec3(0.32, 0.2, 0.12) };
            demo.add(Shape::Block(Vec3::splat(0.36)), at(right, -0.8, 0.37 + up), wood);
        }
        for i in 0..14 {
            demo.drop_ball(2.5 + i as f32 * 0.9);
        }
        demo
    }

    fn add(&mut self, shape: Shape, position: Vec3, color: Vec3) {
        let rotation = Quat::from_rotation_z(RIGHT.to_angle());
        let id = self.physics.add(&Body { shape, position, rotation, density: 0.15, ..Default::default() });
        self.things.push(Thing { id, shape, color });
    }

    fn drop_ball(&mut self, height: f32) {
        let colors = [vec3(0.25, 0.5, 0.75), vec3(0.7, 0.62, 0.3), vec3(0.35, 0.6, 0.35)];
        let color = colors[(self.rng.unit() * 3.0) as usize % 3];
        let radius = self.rng.range(0.22, 0.4);
        let position = at(self.rng.range(-0.5, 3.5), self.rng.range(-1.2, 1.8), height);
        self.add(Shape::Ball(radius), position, color);
    }

    /// Walks towards `steer` (x right, y away on screen) and lets the world move on.
    fn advance(&mut self, steer: Vec2, dt: f32) {
        let walk = (RIGHT * steer.x + AWAY * steer.y).normalize_or_zero();
        if walk != Vec2::ZERO {
            self.facing = walk;
            self.stride += dt * WALK / self.pace;
        }
        self.walking = walk != Vec2::ZERO;
        // Gusts from behind the wall: cloth hardly flutters in a steady wind.
        self.clock += dt;
        let gust = 2.0 + 1.6 * (self.clock * 2.3).sin();
        self.physics.wind = (RIGHT * (self.clock * 1.3).sin() * 1.5 - AWAY * gust).extend(0.0);
        // Not yet on the first frames: the world is only seen by queries once it has stepped.
        self.physics.step(dt);
        self.physics.move_character(self.walker, (walk * WALK).extend(-4.0) * dt, dt);
    }

    fn pose(&self, id: BodyId) -> Option<(Vec3, Quat)> {
        if self.smooth { self.physics.smooth_transform(id) } else { self.physics.transform(id) }
    }

    fn walker_at(&self) -> Vec3 {
        self.pose(self.walker).map_or(Vec3::ZERO, |(at, _)| at)
    }

    fn lantern(&self) -> Vec3 {
        let side = self.facing.perp() * -0.5 + self.facing * 0.3;
        self.walker_at() + side.extend(0.05)
    }

    /// Everything that moves.
    fn model(&self, b: &mut Batch) {
        for thing in &self.things {
            let Some((position, rotation)) = self.pose(thing.id) else { continue };
            match thing.shape {
                Shape::Ball(radius) => b.blob(position, Vec3::splat(radius), 0.0, thing.color, Material::Cloth),
                Shape::Block(half) => {
                    let first = b.vertices.len();
                    b.block(Vec3::ZERO, half, 0.0, thing.color, Material::Wood);
                    for v in &mut b.vertices[first..] {
                        v.pos = rotation * v.pos + position;
                        v.normal = rotation * v.normal;
                    }
                }
                Shape::Capsule { .. } => {}
            }
        }
        let draw = if self.smooth { Physics::draw_cloth_smooth } else { Physics::draw_cloth };
        draw(&self.physics, self.banner, b, vec3(0.75, 0.09, 0.07), Material::Cloth);
        // Dark patches under all of it: pure black is the engine's contact shadow.
        let mut shadow = |p: Vec3, radius: f32| {
            b.blob(p.truncate().extend(0.02), vec3(radius, radius, 0.012), 0.0, Vec3::ZERO, Material::Glow);
        };
        for thing in &self.things {
            let Some((position, _)) = self.pose(thing.id) else { continue };
            match thing.shape {
                Shape::Ball(radius) => shadow(position, radius),
                Shape::Block(half) => shadow(position, half.x * 1.3),
                Shape::Capsule { .. } => {}
            }
        }
        shadow(self.walker_at(), 0.42);
        // The walker, and in his hand the lantern.
        let clip = self.figure.clip(if self.walking { "walk" } else { "idle" }).unwrap();
        let pose = self.figure.sample(clip, if self.walking { self.stride } else { self.clock }, true);
        let yaw = self.facing.to_angle() + std::f32::consts::FRAC_PI_2;
        let place = Place { pos: self.walker_at() - Vec3::Z * 0.9, yaw, scale: 1.0 };
        self.figure.draw(&pose, &place, b);
        b.blob(self.lantern(), Vec3::splat(0.11), 0.0, vec3(1.0, 0.72, 0.3), Material::Glow);
    }

    fn frame(&mut self, app: &mut App, shot: Option<&str>) -> Scene {
        if app.frame == 0 {
            app.renderer.look.antialias = true;
            app.renderer.load_world(&[(MIDDLE, std::mem::take(&mut self.ground))]);
        }
        let held = |keys: [KeyCode; 2]| keys.iter().any(|&k| app.key_down(k)) as i32 as f32;
        let mut steer = Vec2::new(
            held([KeyCode::D, KeyCode::Right]) - held([KeyCode::A, KeyCode::Left]),
            held([KeyCode::W, KeyCode::Up]) - held([KeyCode::S, KeyCode::Down]),
        ) + app.pad.stick;
        let (mut dt, mut time) = (app.dt, app.time);
        if let Some(file) = shot {
            // The same picture every time: a fixed clock, and a walk into the crates.
            (dt, time) = (STEP, app.frame as f32 * STEP);
            steer = if (90..180).contains(&app.frame) { Vec2::new(1.0, 0.0) } else { Vec2::ZERO };
            if app.frame == SHOT_FRAME {
                app.save_frame(file);
                app.quit();
            }
            // Caught in the air.
            if (205..=225).contains(&app.frame) && app.frame % 10 == 5 {
                self.drop_ball(3.2);
            }
        }
        if app.key_pressed(KeyCode::Space) {
            self.drop_ball(6.0);
        }
        if app.key_pressed(KeyCode::P) {
            app.renderer.profile.on ^= true;
        }
        if app.key_pressed(KeyCode::O) {
            app.renderer.profile.on = true;
            app.renderer.profile.compare();
        }
        if app.key_pressed(KeyCode::C) {
            self.playing = None;
            if let Err(why) = app.edit_flight(FLIGHT) {
                eprintln!("{why}");
            }
        }
        if app.key_pressed(KeyCode::V) {
            self.playing = match self.playing {
                Some(_) => None,
                None => Flight::load(FLIGHT).map_err(|why| eprintln!("{why}")).ok().map(|flight| (flight, 0.0)),
            };
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        self.advance(steer, dt);
        self.model(&mut app.layers.actors);

        let screen = app.screen;
        let size = (screen.y * 0.04).min(screen.x * 0.04);
        let words = "The lantern is lit. Something is still falling.";
        for (i, line) in text::wrap(words, Face::Title, size, screen.x * 0.8).iter().enumerate() {
            let pos = Vec2::new(screen.x * 0.5, screen.y * 0.085 - i as f32 * size * 1.2);
            // A dark copy behind, so that it reads over anything.
            text::print_centred(&mut app.layers.ui, pos - Vec2::splat(2.0), Face::Title, size, Vec3::ZERO, line);
            text::print_centred(&mut app.layers.ui, pos, Face::Title, size, vec3(0.85, 0.8, 0.68), line);
        }

        let mut camera = Camera {
            target: at(0.0, 0.8, 0.8),
            screen,
            // Stands further off in a narrow window, so that the lamps stay in view.
            zoom: 1.25 * (screen.x / screen.y / 1.6).clamp(0.55, 1.0),
            turn: 0.0,
        };
        if let Some((flight, time)) = &mut self.playing {
            camera = flight.at(*time, screen);
            *time += dt;
            if *time > flight.duration() {
                self.playing = None;
            }
        }

        Scene {
            camera,
            time,
            lantern: (self.lantern(), 9.0),
            moonlight: 1.1,
            cut_away: 1.0,
            ..app.scene(self.walker_at() - Vec3::Z * 0.9)
        }
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: demo [--shot <file.ppm> [<width>x<height>]]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut config = Config::default();
    let shot = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => None,
        ["--shot", file, ref rest @ ..] if rest.len() <= 1 => {
            if let Some(size) = rest.first() {
                let (w, h) = size.split_once('x').ok_or(USAGE)?;
                (config.width, config.height) = (w.parse().map_err(|_| USAGE)?, h.parse().map_err(|_| USAGE)?);
            }
            config.resizable = false;
            Some(file.to_string())
        }
        _ => return Err(USAGE),
    };
    let mut demo = Demo::new();
    demo.smooth = shot.is_none();
    app::run(config, move |app| demo.frame(app, shot.as_deref()))
}
