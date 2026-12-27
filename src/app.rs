//! The window and its frame loop: each frame the caller's function reads the input, fills the layers and says
//! what is to be seen.
use crate::audio::Audio;
use crate::gamepad::{Gamepad, PadState};
use crate::mesh::Layers;
use crate::renderer::{Renderer, Scene};
use glam::{Vec2, vec2};
use miniquad::conf::{AppleGfxApi, Conf, Platform};
use miniquad::{EventHandler, KeyCode, KeyMods, MouseButton, window};
use std::collections::HashSet;
use std::hash::Hash;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub struct Config {
    pub title: String,
    pub width: i32,
    pub height: i32,
    pub fullscreen: bool,
    /// A window that is not resizable keeps the size asked for, also under a tiling window manager.
    pub resizable: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { title: "glyphlight".into(), width: 1280, height: 720, fullscreen: false, resizable: true }
    }
}

/// What is held down, and what went down since the last frame.
pub(crate) struct Keys<T> {
    pub(crate) held: HashSet<T>,
    pub(crate) pressed: HashSet<T>,
}

impl<T: Copy + Eq + Hash> Keys<T> {
    fn new() -> Self {
        Self { held: HashSet::new(), pressed: HashSet::new() }
    }

    fn down(&mut self, key: T) {
        self.held.insert(key);
        self.pressed.insert(key);
    }
}

/// What the caller's function is given each frame.
pub struct App {
    pub renderer: Renderer,
    /// Empty when the frame begins.
    pub layers: Layers,
    /// None until the caller opens it.
    pub audio: Option<Audio>,
    /// Frames before this one.
    pub frame: u64,
    /// Seconds since the last frame, never more than 0.05, so that a stall lets nothing jump through a wall.
    pub dt: f32,
    /// The sum of every `dt`.
    pub time: f32,
    /// The window's size in pixels.
    pub screen: Vec2,
    /// The pointer in window pixels, y up.
    pub mouse: Vec2,
    /// How far the wheel turned since the last frame.
    pub wheel: Vec2,
    pub pad: PadState,
    /// The window is closing: this is the last call and nothing more is drawn, so save now.
    pub closing: bool,
    pub(crate) keys: Keys<KeyCode>,
    pub(crate) buttons: Keys<MouseButton>,
    pub(crate) quit: bool,
    /// Set by `gly_set_turn`: `GlyScene` has no room for `Camera::turn`.
    pub(crate) turn: f32,
    pub(crate) save_to: Option<PathBuf>,
}

impl App {
    pub fn key_down(&self, key: KeyCode) -> bool {
        self.keys.held.contains(&key)
    }

    /// Went down since the last frame; a key repeating does not count.
    pub fn key_pressed(&self, key: KeyCode) -> bool {
        self.keys.pressed.contains(&key)
    }

    pub fn button_down(&self, button: MouseButton) -> bool {
        self.buttons.held.contains(&button)
    }

    pub fn button_pressed(&self, button: MouseButton) -> bool {
        self.buttons.pressed.contains(&button)
    }

    /// Closes the window once this frame is drawn.
    pub fn quit(&mut self) {
        self.quit = true;
    }

    /// Writes this frame to `path` as a PPM picture, once it is drawn.
    pub fn save_frame(&mut self, path: impl Into<PathBuf>) {
        self.save_to = Some(path.into());
    }
}

struct Runner {
    app: App,
    frame: Box<dyn FnMut(&mut App) -> Scene>,
    gamepad: Gamepad,
    last: Instant,
}

impl Runner {
    /// The last call, with `closing` set.
    fn close(&mut self) {
        if !self.app.closing {
            self.app.closing = true;
            self.app.dt = 0.0;
            self.app.layers.clear();
            (self.frame)(&mut self.app);
        }
    }

    fn save(&mut self) {
        let Some(path) = self.app.save_to.take() else { return };
        let (w, h) = (self.app.screen.x as usize, self.app.screen.y as usize);
        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
        ppm.extend(self.app.renderer.screenshot(w, h));
        if let Err(e) = std::fs::write(&path, ppm) {
            eprintln!("cannot write {}: {e}", path.display());
        }
    }
}

impl EventHandler for Runner {
    fn update(&mut self) {}

    fn draw(&mut self) {
        // miniquad draws once more after the close button.
        if self.app.closing {
            return;
        }
        let now = Instant::now();
        let app = &mut self.app;
        app.dt = (now - self.last).as_secs_f32().min(0.05);
        app.time += app.dt;
        self.last = now;
        app.screen = window::screen_size().into();
        app.pad = self.gamepad.poll();
        app.layers.clear();
        let scene = (self.frame)(app);
        // A minimised window may have no size at all.
        if app.screen.min_element() >= 1.0 {
            app.renderer.draw(&scene, &app.layers);
            self.save();
        }
        let app = &mut self.app;
        app.frame += 1;
        app.wheel = Vec2::ZERO;
        app.keys.pressed.clear();
        app.buttons.pressed.clear();
        if app.quit {
            self.close();
            // Not `request_quit`: on X11 that waits for the next event, which may never come.
            window::order_quit();
        }
    }

    fn key_down_event(&mut self, key: KeyCode, _: KeyMods, repeat: bool) {
        if !repeat {
            self.app.keys.down(key);
        }
    }

    fn key_up_event(&mut self, key: KeyCode, _: KeyMods) {
        self.app.keys.held.remove(&key);
    }

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        self.app.mouse = vec2(x, window::screen_size().1 - y);
    }

    fn mouse_wheel_event(&mut self, x: f32, y: f32) {
        self.app.wheel += vec2(x, y);
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        self.mouse_motion_event(x, y);
        self.app.buttons.down(button);
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _: f32, _: f32) {
        self.app.buttons.held.remove(&button);
    }

    fn quit_requested_event(&mut self) {
        self.close();
    }

    fn window_minimized_event(&mut self) {
        self.app.keys.held.clear();
        self.app.buttons.held.clear();
    }
}

static STARTED: AtomicBool = AtomicBool::new(false);

/// Opens the window and calls `frame` for every frame until it is closed. A program can do this only once.
pub fn run(config: Config, frame: impl FnMut(&mut App) -> Scene + 'static) -> Result<(), &'static str> {
    if STARTED.swap(true, Ordering::SeqCst) {
        return Err("a window has been opened already, and there can be only one");
    }
    let conf = Conf {
        window_title: config.title,
        window_width: config.width,
        window_height: config.height,
        fullscreen: config.fullscreen,
        window_resizable: config.resizable,
        icon: None,
        platform: Platform { apple_gfx_api: AppleGfxApi::Metal, ..Default::default() },
        ..Default::default()
    };
    miniquad::start(conf, move || {
        let renderer = Renderer::new();
        let app = App {
            renderer,
            layers: Layers::default(),
            audio: None,
            frame: 0,
            dt: 0.0,
            time: 0.0,
            screen: window::screen_size().into(),
            mouse: Vec2::ZERO,
            wheel: Vec2::ZERO,
            pad: PadState::default(),
            closing: false,
            keys: Keys::new(),
            buttons: Keys::new(),
            quit: false,
            turn: 0.0,
            save_to: None,
        };
        Box::new(Runner { app, frame: Box::new(frame), gamepad: Gamepad::new(), last: Instant::now() })
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_window_is_refused() {
        STARTED.store(true, Ordering::SeqCst);
        assert!(run(Config::default(), |_| unreachable!()).is_err());
    }
}
