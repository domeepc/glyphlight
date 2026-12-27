//! Fur and hair: a woman with long hair, a man with curls and a furry beast with a mane and a tail, in the wind.
//! `-- --shot <file.ppm> [WxH]` saves a frame and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Quat, Vec3, vec3};
use glyphlight::hair::{Fur, Hair, scalp};
use glyphlight::mesh::{Batch, Material::*};
use glyphlight::miniquad::KeyCode;
use glyphlight::rand::noise;
use glyphlight::renderer::Scene;

const MIDDLE: Vec3 = Vec3::new(30.0, 30.0, 0.0);
const SKIN: Vec3 = Vec3::new(0.90, 0.69, 0.54);
const ZOOM: f32 = 2.4;
/// The frame `--shot` saves.
const SHOT_FRAME: u64 = 150;

/// Right and away as the screen has them.
fn at(right: f32, away: f32, up: f32) -> Vec3 {
    MIDDLE + (RIGHT * right + AWAY * away).extend(up)
}

/// Someone standing at `foot`, whose head is turned by `turn`: what their hair has to keep out of.
fn person(b: &mut Batch, foot: Vec3, turn: Quat, coat: Vec3) -> [(Vec3, f32); 3] {
    let up = |z: f32| foot + Vec3::Z * z;
    b.tube(&[(up(0.05), 0.30), (up(0.8), 0.22), (up(1.2), 0.27), (up(1.42), 0.12)], coat, Cloth);
    b.tube(&[(up(1.35), 0.07), (up(1.55), 0.07)], SKIN, Flesh);
    let head = up(1.68);
    b.blob(head, vec3(0.16, 0.16, 0.2), 0.0, SKIN, Flesh);
    let face = turn * -AWAY.extend(0.0);
    let side = face.cross(Vec3::Z);
    for s in [-1.0, 1.0] {
        b.blob(head + face * 0.15 + side * s * 0.06, Vec3::splat(0.018), 0.0, vec3(0.05, 0.04, 0.04), Cloth);
        b.tube(&[(up(1.33) + side * s * 0.2, 0.1), (up(0.75) + side * s * 0.36, 0.06)], coat * 0.9, Cloth);
    }
    b.blob(foot.with_z(0.02), vec3(0.45, 0.45, 0.012), 0.0, Vec3::ZERO, Glow);
    [(head, 0.17), (up(1.25), 0.24), (up(0.95), 0.27)]
}

struct Show {
    ground: Batch,
    long: Hair,
    curls: Hair,
    mane: Hair,
    tail: Hair,
}

impl Show {
    fn new() -> Self {
        let mut ground = Batch::default();
        ground.sheet(MIDDLE.truncate() - 12.0, 24.0, 24, Ground, |p| {
            (0.0, vec3(0.20, 0.19, 0.13) * (0.7 + 0.6 * noise(p)))
        });
        let head = scalp(vec3(0.16, 0.16, 0.2), -AWAY.extend(0.0), 90);
        let mut curls = Hair::new(&scalp(vec3(0.16, 0.16, 0.2), -AWAY.extend(0.0), 45), 0.4);
        (curls.curl, curls.stiffness) = (1.0, 0.5);
        // A mane stands in rows along the neck, a tail grows from one place.
        let nape = |i: usize| {
            (
                (RIGHT * (i / 2) as f32 * 0.05 + AWAY * (i % 2) as f32 * 0.04).extend(0.0),
                Vec3::Z + AWAY.extend(0.0) * if i.is_multiple_of(2) { -1.0 } else { 1.0 },
            )
        };
        let mut mane = Hair::new(&(0..24).map(nape).collect::<Vec<_>>(), 0.45);
        mane.stiffness = 0.4;
        let mut tail = Hair::new(&[(Vec3::ZERO, RIGHT.extend(0.3)); 6], 0.8);
        (tail.spread, tail.strands, tail.thick) = (0.08, 9, 0.06);
        Self { ground, long: Hair::new(&head, 0.85), curls, mane, tail }
    }

    fn beast(&mut self, b: &mut Batch, dt: f32, time: f32, wind: Vec3) {
        let hide = |x: f32| if x < -0.35 { vec3(0.36, 0.25, 0.17) } else { vec3(0.46, 0.30, 0.17) };
        let place = |x: f32, up: f32| at(1.55 + x, -0.2, up);
        let (breath, from) = (1.0 + 0.02 * (time * 2.0).sin(), b.indices.len());
        for (x, away) in [(-0.45, -0.14), (-0.4, 0.14), (0.45, -0.14), (0.5, 0.14)] {
            let leg = |up: f32| place(x, up) + (AWAY * away).extend(0.0);
            b.tube(&[(leg(0.75), 0.13), (leg(0.35), 0.07), (leg(0.04), 0.06)], hide(x) * 0.8, Cloth);
            b.blob(leg(0.02), vec3(0.13, 0.13, 0.012), 0.0, Vec3::ZERO, Glow);
        }
        b.tube(
            &[
                (place(-0.6, 0.95), 0.2),
                (place(-0.3, 0.88), 0.3 * breath),
                (place(0.2, 0.9), 0.25),
                (place(0.62, 0.9), 0.17),
            ],
            hide(0.0),
            Cloth,
        );
        b.tube(&[(place(-0.5, 0.95), 0.19), (place(-0.85, 1.28), 0.14)], hide(-1.0), Cloth);
        b.blob(place(-0.95, 1.36), Vec3::splat(0.16), 0.0, hide(-1.0), Cloth);
        b.tube(&[(place(-1.0, 1.33), 0.11), (place(-1.28, 1.26), 0.06)], hide(-1.0), Cloth);
        for away in [-0.09, 0.09] {
            let ear = place(-0.92, 1.46) + (AWAY * away).extend(0.0);
            b.tube(&[(ear, 0.05), (ear + Vec3::Z * 0.15, 0.01)], hide(-1.0), Cloth);
        }
        // Combed towards the tail and down.
        let lie = RIGHT.extend(-0.8) * 1.6;
        b.fur(from, &Fur { lie, wind: wind * 0.12, time, length: 0.13, ..Default::default() });
        b.blob(place(-1.31, 1.28), Vec3::splat(0.045), 0.0, vec3(0.06, 0.05, 0.05), Cloth);
        b.blob(place(-1.05, 1.42) - (AWAY * 0.14).extend(0.0), Vec3::splat(0.025), 0.0, vec3(1.0, 0.8, 0.3), Glow);
        let slope = Quat::from_axis_angle(AWAY.extend(0.0), 0.75);
        // Its body with the coat on.
        let body = [(place(-0.68, 1.1), 0.26), (place(-0.3, 0.88), 0.38), (place(-0.95, 1.36), 0.2)];
        self.mane.step(dt, place(-0.92, 1.56), slope, wind, &body);
        self.mane.draw(b, vec3(0.07, 0.04, 0.04), vec3(0.20, 0.12, 0.09), Cloth);
        let wag = Quat::from_rotation_z((time * 3.0).sin() * 0.5);
        self.tail.step(dt, place(0.72, 0.98), wag, wind, &[(place(0.55, 0.85), 0.18)]);
        self.tail.draw(b, vec3(0.26, 0.17, 0.10), vec3(0.62, 0.45, 0.28), Cloth);
    }

    fn frame(&mut self, app: &mut App, shot: Option<&str>) -> Scene {
        if app.frame == 0 {
            app.renderer.look.antialias = true;
            app.renderer.load_world(&[(MIDDLE.truncate(), std::mem::take(&mut self.ground))]);
        }
        let (mut dt, mut time) = (app.dt, app.time);
        if let Some(file) = shot {
            (dt, time) = (1.0 / 60.0, app.frame as f32 / 60.0);
            if app.frame == SHOT_FRAME {
                app.save_frame(file);
                app.quit();
            }
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        let wind = RIGHT.extend(0.0) * (1.0 + 4.0 * noise(glyphlight::glam::vec2(time * 0.5, 3.0)));
        let b = &mut app.layers.actors;
        for (hair, right, coat, root, tip) in [
            (&mut self.long, -1.5, vec3(0.20, 0.30, 0.42), vec3(0.42, 0.16, 0.05), vec3(0.95, 0.48, 0.16)),
            (&mut self.curls, -0.4, vec3(0.40, 0.14, 0.12), vec3(0.07, 0.05, 0.05), vec3(0.30, 0.21, 0.16)),
        ] {
            let turn = Quat::from_rotation_z((time * 1.3 + right).sin() * 0.7);
            let body = person(b, at(right, 0.0, 0.0), turn, coat);
            hair.step(dt, body[0].0, turn, wind, &body);
            hair.draw(b, root, tip, Cloth);
        }
        self.beast(b, dt, time, wind);
        let screen = app.screen;
        Scene {
            camera: Camera {
                target: at(0.0, 0.0, 0.9),
                screen,
                zoom: ZOOM * (screen.x / screen.y / 1.7).clamp(0.4, 1.0),
                turn: 0.0,
            },
            time,
            player: at(0.0, 0.0, 0.0),
            lantern: (at(-0.7, -1.6, 1.5), 7.0),
            moonlight: 1.4,
            dread: 0.0,
            memory: 0.0,
            cut_away: 0.0,
            cut: 0,
        }
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: fur [--shot <file.ppm> [<width>x<height>]]";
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
    let mut show = Show::new();
    app::run(config, move |app| show.frame(app, shot.as_deref()))
}
