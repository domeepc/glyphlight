//! A figure that is read again when its file changes: export over it, or copy another one there, and watch.
//! `-- [<figure.glb>] [--shot <file.ppm> [<width>x<height>]]`; `tests/figure.glb` unless one is given.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Vec3, vec3};
use glyphlight::mesh::{Batch, Material::*};
use glyphlight::miniquad::KeyCode;
use glyphlight::rand::noise;
use glyphlight::reload::{Watch, replace};
use glyphlight::renderer::Scene;
use glyphlight::rig::{Place, Rig};

const MIDDLE: Vec3 = Vec3::new(30.0, 30.0, 0.0);
const ZOOM: f32 = 3.2;
/// The frame `--shot` saves.
const SHOT_FRAME: u64 = 150;

/// Right and away as the screen has them.
fn at(right: f32, away: f32, up: f32) -> Vec3 {
    MIDDLE + (RIGHT * right + AWAY * away).extend(up)
}

struct Show {
    ground: Batch,
    path: String,
    watch: Watch,
    rig: Rig,
}

impl Show {
    fn new(path: String) -> Result<Self, &'static str> {
        let mut ground = Batch::default();
        ground.sheet(MIDDLE.truncate() - 12.0, 24.0, 24, Ground, |p| {
            (0.0, vec3(0.20, 0.19, 0.13) * (0.7 + 0.6 * noise(p)))
        });
        let (mut watch, mut rig) = (Watch::default(), Rig::default());
        // Watched before it is read, so that no change falls between the two.
        watch.add(&path);
        if !replace(&path, &mut rig, Rig::load) {
            return Err("no figure to show");
        }
        Ok(Self { ground, path, watch, rig })
    }

    fn frame(&mut self, app: &mut App, shot: Option<&str>) -> Scene {
        if app.frame == 0 {
            app.renderer.look.antialias = true;
            app.renderer.load_world(&[(MIDDLE.truncate(), std::mem::take(&mut self.ground))]);
        }
        let mut time = app.time;
        if let Some(file) = shot {
            time = app.frame as f32 / 60.0;
            if app.frame == SHOT_FRAME {
                app.save_frame(file);
                app.quit();
            }
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        while self.watch.next_changed().is_some() {
            if replace(&self.path, &mut self.rig, Rig::load) {
                println!("reloaded");
            }
        }
        // Looked up by name every frame, as a new file may number its clips otherwise or have none.
        let rig = &self.rig;
        let pose = rig.clip("walk").map_or_else(|| rig.rest(), |clip| rig.sample(clip, time, true));
        // Walking on the spot, half towards us.
        let toward = -AWAY + RIGHT * 0.7;
        let yaw = toward.y.atan2(toward.x) + std::f32::consts::FRAC_PI_2;
        rig.draw_instanced(&pose, &Place { pos: at(0.0, 0.0, 0.0), yaw, scale: 1.0 }, &mut app.layers.actors);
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
    const USAGE: &str = "usage: reload [<figure.glb>] [--shot <file.ppm> [<width>x<height>]]";
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let path = match args.first() {
        Some(first) if !first.starts_with("--") => args.remove(0),
        _ => concat!(env!("CARGO_MANIFEST_DIR"), "/tests/figure.glb").to_string(),
    };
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
    let mut show = Show::new(path)?;
    app::run(config, move |app| show.frame(app, shot.as_deref()))
}
