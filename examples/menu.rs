//! A pause menu and a settings page made with `glyphlight::ui`, over a small yard that they change.
//!
//! Walk with WASD or the arrows. Escape or the pad's Start opens the menu; the arrows, Tab, Enter, the mouse or a pad
//! work it, and Escape or the pad's east button go back a page.
//! `cargo run --example menu -- --shot <file.ppm> [<width>x<height>] [settings]` saves a picture of a page and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::gamepad::PadState;
use glyphlight::glam::{Vec2, Vec3, vec2, vec3};
use glyphlight::mesh::{Batch, Material};
use glyphlight::miniquad::KeyCode;
use glyphlight::renderer::{Scene, Weather};
use glyphlight::text::{self, Face};
use glyphlight::ui::Ui;

const MIDDLE: Vec2 = Vec2::new(64.0, 64.0);
const WEATHERS: [&str; 3] = ["clear", "rain", "snow"];
/// Frames before `--shot` saves.
const SHOT_FRAME: u64 = 60;

/// A point `right` and `away` of the middle as seen on screen.
fn at(right: f32, away: f32, up: f32) -> Vec3 {
    (MIDDLE + RIGHT * right + AWAY * away).extend(up)
}

/// Everything that stays where it is.
fn yard() -> Batch {
    let mut b = Batch::default();
    b.sheet(MIDDLE - 24.0, 48.0, 96, Material::Ground, |_| (0.0, vec3(0.19, 0.23, 0.16)));
    let yaw = RIGHT.to_angle();
    for (right, away, height) in [(-3.0, 2.0, 0.6), (-2.0, 2.6, 1.0), (3.2, 1.0, 0.4)] {
        let half = vec3(0.45, 0.45, height);
        b.block(at(right, away, height), half, yaw, vec3(0.36, 0.34, 0.33), Material::Stone);
    }
    for (right, away, size) in [(-4.2, -1.6, 0.6), (4.0, -2.0, 0.8), (1.6, 3.2, 0.5)] {
        b.blob(at(right, away, size * 0.6), Vec3::splat(size), 0.4, vec3(0.28, 0.34, 0.3), Material::Stone);
    }
    let foot = at(2.0, 2.0, 0.0);
    b.tube(&[(foot, 0.2), (foot + Vec3::Z * 1.8, 0.12)], vec3(0.3, 0.26, 0.22), Material::Wood);
    b.blob(foot + Vec3::Z * 2.1, Vec3::splat(0.3), 0.0, vec3(1.0, 0.7, 0.3), Material::Glow);
    b
}

fn figure(b: &mut Batch, foot: Vec3) {
    let coat = vec3(0.8, 0.18, 0.12);
    for way in [-1.0, 1.0] {
        let side = RIGHT.extend(0.0) * way;
        let hip = foot + side * 0.14 + Vec3::Z * 0.8;
        b.tube(&[(hip, 0.13), (foot + side * 0.18, 0.09)], vec3(0.22, 0.24, 0.36), Material::Cloth);
        let shoulder = foot + side * 0.3 + Vec3::Z * 1.38;
        b.tube(&[(shoulder, 0.1), (shoulder + side * 0.16 - Vec3::Z * 0.55, 0.07)], coat, Material::Cloth);
    }
    b.tube(&[(foot + Vec3::Z * 0.75, 0.24), (foot + Vec3::Z * 1.42, 0.3)], coat, Material::Cloth);
    b.blob(foot + Vec3::Z * 1.7, vec3(0.2, 0.2, 0.23), 0.0, vec3(0.85, 0.62, 0.45), Material::Flesh);
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Play,
    Pause,
    Settings,
}

struct Game {
    ui: Ui,
    page: Page,
    /// The last frame's, to find a press of Start.
    pad: PadState,
    /// Stands still while a menu is open.
    clock: f32,
    walker: Vec2,
    moonlight: f32,
    /// An index into `WEATHERS`.
    weather: usize,
    name: String,
}

impl Game {
    fn frame(&mut self, app: &mut App, shot: Option<&str>) -> Scene {
        if app.frame == 0 {
            app.renderer.look.antialias = true;
            app.renderer.load_world(&[(MIDDLE, yard())]);
        }
        if let Some(file) = shot.filter(|_| app.frame == SHOT_FRAME) {
            app.save_frame(file);
            app.quit();
        }
        let start = app.pad.start && !self.pad.start;
        self.pad = app.pad;

        let screen = app.screen;
        let foot = self.walker.extend(0.0);
        let camera = Camera {
            target: at(0.0, 0.5, 0.8),
            screen,
            zoom: 1.25 * (screen.x / screen.y / 1.6).clamp(0.55, 1.0),
            turn: 0.0,
        };
        figure(&mut app.layers.actors, foot);
        // Before the menu, so that a panel covers it. `text::print` takes ASCII alone.
        let name: String = self.name.chars().map(|c| if c.is_ascii() { c } else { '?' }).collect();
        let size = screen.min_element() * 0.035;
        let above = camera.project(foot + Vec3::Z * 2.3);
        text::print_centred(&mut app.layers.ui, above, Face::Title, size, vec3(0.95, 0.9, 0.75), &name);

        self.ui.begin(app);
        match self.page {
            Page::Play => {
                if app.key_pressed(KeyCode::Escape) || start {
                    self.page = Page::Pause;
                }
            }
            Page::Pause => {
                self.ui.panel(vec2(0.5, 0.5), 26, |ui| {
                    ui.label("Paused");
                    ui.row(2, |ui| {
                        if ui.button("Continue") {
                            self.page = Page::Play;
                        }
                        if ui.button("Quit") {
                            app.quit();
                        }
                    });
                    if ui.button("Settings") {
                        self.page = Page::Settings;
                    }
                });
                if self.ui.back() || start {
                    self.page = Page::Play;
                }
            }
            Page::Settings => {
                self.ui.panel(vec2(0.5, 0.5), 34, |ui| {
                    ui.label("Settings");
                    ui.slider("Moonlight", &mut self.moonlight, 0.0..=2.0, 0.1);
                    ui.checkbox("Shadows", &mut app.renderer.look.shadows);
                    ui.list("Weather", &WEATHERS, &mut self.weather, 3);
                    ui.text("Name", &mut self.name, 16);
                    if ui.button("Back") {
                        self.page = Page::Pause;
                    }
                });
                if self.ui.back() {
                    self.page = Page::Pause;
                }
            }
        }
        self.ui.end(app);

        if self.page == Page::Play && !self.ui.wants_keys() {
            let held = |keys: [KeyCode; 2]| keys.iter().any(|&k| app.key_down(k)) as i32 as f32;
            let steer = vec2(
                held([KeyCode::D, KeyCode::Right]) - held([KeyCode::A, KeyCode::Left]),
                held([KeyCode::W, KeyCode::Up]) - held([KeyCode::S, KeyCode::Down]),
            ) + app.pad.stick;
            let walk = (RIGHT * steer.x + AWAY * steer.y).clamp_length_max(1.0);
            self.walker = MIDDLE + (self.walker + walk * 2.6 * app.dt - MIDDLE).clamp_length_max(5.0);
        }
        if self.page == Page::Play {
            self.clock += app.dt;
        }
        let amount = |kind| if WEATHERS[self.weather] == kind { 1.0 } else { 0.0 };
        app.renderer.look.weather = Weather {
            rain: amount("rain"),
            wet: amount("rain"),
            snow: amount("snow"),
            white: amount("snow"),
            wind: vec2(0.2, 0.1),
        };

        Scene {
            camera,
            time: self.clock,
            player: foot,
            lantern: (foot + vec3(0.6, -0.6, 1.0), 7.0),
            moonlight: self.moonlight,
            dread: 0.0,
            memory: 0.0,
            cut_away: 0.0,
            cut: 0,
        }
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: menu [--shot <file.ppm> [<width>x<height>] [settings]]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut config = Config { title: "Menus".into(), ..Default::default() };
    let mut page = Page::Play;
    let shot = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => None,
        ["--shot", file, ref rest @ ..] => {
            page = Page::Pause;
            let rest = match rest {
                [rest @ .., "settings"] => {
                    page = Page::Settings;
                    rest
                }
                rest => rest,
            };
            match rest {
                [] => {}
                [size] => {
                    let (w, h) = size.split_once('x').ok_or(USAGE)?;
                    (config.width, config.height) = (w.parse().map_err(|_| USAGE)?, h.parse().map_err(|_| USAGE)?);
                }
                _ => return Err(USAGE),
            }
            config.resizable = false;
            Some(file.to_string())
        }
        _ => return Err(USAGE),
    };
    let mut game = Game {
        ui: Ui::default(),
        page,
        pad: PadState::default(),
        clock: 0.0,
        walker: MIDDLE,
        moonlight: 1.0,
        weather: 0,
        name: "Wanderer".into(),
    };
    app::run(config, move |app| game.frame(app, shot.as_deref()))
}
