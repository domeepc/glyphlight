//! The window and its frame loop: each frame the caller's function reads the input, fills the layers and says
//! what is to be seen.
use crate::audio::Audio;
use crate::camera::Camera;
use crate::film::{Controls, Editor};
use crate::gamepad::{Gamepad, PadState};
use crate::mesh::{Batch, Layers};
use crate::profile::Stage;
use crate::renderer::{Renderer, Scene};
use crate::text::{self, BLOCK, Face};
use crate::ui::Ui;
use glam::{Vec2, Vec3, vec2, vec3};
use miniquad::conf::{AppleGfxApi, Conf, Platform};
use miniquad::{EventHandler, KeyCode, KeyMods, MouseButton, window};
use std::collections::HashSet;
use std::hash::Hash;
use std::path::{Path, PathBuf};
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

// Not derived: that would ask the same of `T`, which miniquad's codes are not.
impl<T> Default for Keys<T> {
    fn default() -> Self {
        Self { held: HashSet::new(), pressed: HashSet::new() }
    }
}

impl<T: Copy + Eq + Hash> Keys<T> {
    fn let_go(&mut self) {
        self.held.clear();
        self.pressed.clear();
    }

    fn down(&mut self, key: T) {
        self.held.insert(key);
        self.pressed.insert(key);
    }
}

/// What was typed since the last frame, in order, key repeat included: `Ui` alone reads it, from `App` or, with a window
/// loop of your own, from `ui::Controls`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stroke {
    /// A key that went down. `repeat` is set for those the keyboard sends again while it is held.
    Key { key: KeyCode, shift: bool, repeat: bool },
    /// 32 to 126, as the keyboard's layout gives it.
    Char(u8),
}

/// The printable ASCII a `char_event` typed, if it is no shortcut. AltGr is Ctrl+Alt on Windows.
fn typed(c: char, mods: KeyMods) -> Option<Stroke> {
    let shortcut = mods.logo || mods.ctrl && !mods.alt;
    (!shortcut && (' '..='~').contains(&c)).then_some(Stroke::Char(c as u8))
}

/// The input the flight editor takes for itself while it is open.
#[derive(Default)]
pub(crate) struct Input {
    pub(crate) keys: Keys<KeyCode>,
    pub(crate) buttons: Keys<MouseButton>,
    pub(crate) wheel: Vec2,
    pad: PadState,
    strokes: Vec<Stroke>,
}

impl Input {
    /// Trades what is here for the given. Once hides them from the caller's function, twice brings them back.
    fn swap(
        &mut self,
        keys: &mut Keys<KeyCode>,
        buttons: &mut Keys<MouseButton>,
        wheel: &mut Vec2,
        pad: &mut PadState,
        strokes: &mut Vec<Stroke>,
    ) {
        std::mem::swap(&mut self.keys, keys);
        std::mem::swap(&mut self.buttons, buttons);
        std::mem::swap(&mut self.wheel, wheel);
        std::mem::swap(&mut self.pad, pad);
        std::mem::swap(&mut self.strokes, strokes);
    }
}

/// One character of a `Cursor`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CursorGlyph {
    /// Where its middle lies from the pointer, in window pixels, y up.
    pub offset: Vec2,
    pub ch: u8,
    /// Height in window pixels.
    pub size: f32,
    /// Radians anticlockwise.
    pub angle: f32,
    pub color: Vec3,
}

/// A mouse pointer drawn in characters, over everything, each with a dark copy behind it. The hot spot is at the
/// pointer: place the glyphs round it.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Cursor {
    /// At most `Cursor::MOST` are drawn, the later over the earlier.
    pub glyphs: Vec<CursorGlyph>,
}

impl Cursor {
    pub const MOST: usize = 64;

    /// The glyphs as far as they are obeyed: numbers only, sizes from 1 to 256.
    fn held(&self) -> impl Iterator<Item = CursorGlyph> {
        self.glyphs
            .iter()
            .take(Self::MOST)
            .filter(|g| g.offset.is_finite() && g.color.is_finite() && g.size.is_finite() && g.angle.is_finite())
            .map(|&g| CursorGlyph { size: g.size.clamp(1.0, 256.0), ch: g.ch.clamp(32, BLOCK), ..g })
    }

    fn draw(&self, at: Vec2, ui: &mut Batch) {
        let mut put = |g: CursorGlyph, shift: Vec2, color: Vec3| {
            // A glyph turns and stands on the middle of its foot.
            let foot = at + g.offset + shift - Vec2::from_angle(g.angle).rotate(vec2(0.0, g.size * 0.5));
            ui.glyph(foot.extend(0.0), g.ch, g.size, g.angle, 0.0, color);
        };
        // All the shadows first, so that none darkens a neighbour.
        self.held().for_each(|g| put(g, vec2(2.0, -2.0), Vec3::splat(0.01)));
        self.held().for_each(|g| put(g, Vec2::ZERO, g.color));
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
    /// Drawn at the pointer in place of the system's while it is Some. It stays until changed.
    pub cursor: Option<Cursor>,
    /// The window is closing: this is the last call and nothing more is drawn, so save now.
    pub closing: bool,
    pub(crate) keys: Keys<KeyCode>,
    pub(crate) buttons: Keys<MouseButton>,
    pub(crate) strokes: Vec<Stroke>,
    /// The one the C interface draws with.
    pub(crate) ui: Ui,
    pub(crate) quit: bool,
    /// Set by `gly_set_turn`: `GlyScene` has no room for `Camera::turn`.
    pub(crate) turn: f32,
    pub(crate) save_to: Option<PathBuf>,
    pub(crate) editor: Option<Editor>,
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

    /// Opens the flight editor on the file at `path`, a new one if there is none. While it is open the camera is its
    /// own, the UI layer is dropped, and your function sees no keys, buttons, wheel or gamepad. A file that is not a
    /// flight is refused and left alone.
    pub fn edit_flight(&mut self, path: impl AsRef<Path>) -> Result<(), String> {
        if self.editing() {
            return Err("a flight is open already".into());
        }
        self.editor = Some(Editor::open(path)?);
        Ok(())
    }

    /// Whether the flight editor is open.
    pub fn editing(&self) -> bool {
        self.editor.is_some()
    }

    /// Forgets what is held, so that nothing sticks or acts twice as the editor opens or closes.
    fn let_go(&mut self) {
        self.keys.let_go();
        self.buttons.let_go();
        self.wheel = Vec2::ZERO;
        self.strokes.clear();
    }

    /// Calls the caller's function, and lays the flight editor over what it gives.
    fn call(&mut self, frame: &mut dyn FnMut(&mut App) -> Scene) -> Scene {
        let was = self.editing();
        let mut input = Input::default();
        if was {
            input.swap(&mut self.keys, &mut self.buttons, &mut self.wheel, &mut self.pad, &mut self.strokes);
        }
        // Opened just now, `input` is empty: the key that opened it is the game's, not the editor's.
        let mut scene = frame(self);
        let Some(editor) = &mut self.editor else { return scene };
        let game = Camera { screen: self.screen, ..scene.camera };
        let controls = Controls {
            keys_held: &input.keys.held,
            keys_pressed: &input.keys.pressed,
            buttons_held: &input.buttons.held,
            buttons_pressed: &input.buttons.pressed,
            wheel: input.wheel,
            pointer: self.mouse,
        };
        // The game's labels would be out of place under another camera.
        self.layers.ui.clear();
        let (camera, leave) = editor.step(&controls, self.dt, &game, &mut self.layers.ui);
        scene.camera = camera;
        if was {
            input.swap(&mut self.keys, &mut self.buttons, &mut self.wheel, &mut self.pad, &mut self.strokes);
        }
        if leave {
            self.editor = None;
        }
        if leave || !was {
            self.let_go();
        }
        scene
    }

    /// A plain scene with the player at `player`: the camera on him, a lantern in his hand and a moon. Change what
    /// differs: `Scene { moonlight: 0.3, ..app.scene(player) }`.
    pub fn scene(&self, player: Vec3) -> Scene {
        Scene {
            camera: Camera { target: player, screen: self.screen, zoom: 1.0, turn: 0.0 },
            time: self.time,
            player,
            lantern: (player + Vec3::Z * 1.5, 9.0),
            moonlight: 1.0,
            dread: 0.0,
            memory: 0.0,
            cut_away: 0.0,
            cut: 0,
        }
    }

    /// Writes this frame to `path` as a PPM picture, once it is drawn.
    pub fn save_frame(&mut self, path: impl Into<PathBuf>) {
        self.save_to = Some(path.into());
    }
}

/// Fixed width text with a dark copy behind it.
pub(crate) fn shadowed(ui: &mut Batch, pos: Vec2, size: f32, color: Vec3, words: &str) {
    text::print(ui, pos - Vec2::splat(1.5), Face::Mono, size, Vec3::ZERO, words);
    text::print(ui, pos, Face::Mono, size, color, words);
}

/// Lines of fixed width from the top left, each with a dark copy behind it.
fn table(lines: &[String], screen: Vec2, ui: &mut Batch) {
    // All of the longest table fits in the window.
    let size = (screen.y / 36.0).min(screen.x / 24.0).min(18.0);
    for (i, line) in lines.iter().enumerate() {
        let pos = vec2(size, screen.y - size * (i as f32 + 1.5));
        shadowed(ui, pos, size, vec3(0.9, 0.95, 0.85), line);
    }
}

struct Runner {
    app: App,
    frame: Box<dyn FnMut(&mut App) -> Scene>,
    gamepad: Gamepad,
    last: Instant,
    /// `App::time`, finer.
    clock: f64,
    /// The system's pointer is hidden.
    hidden: bool,
}

impl Runner {
    /// The last call, with `closing` set.
    fn close(&mut self) {
        if !self.app.closing {
            self.app.closing = true;
            self.app.dt = 0.0;
            self.app.layers.clear();
            (self.frame)(&mut self.app);
            // Nothing made in the editor is lost with the window.
            if let Some(editor) = &mut self.app.editor {
                editor.save();
            }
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
        let passed = (now - self.last).as_secs_f32();
        app.renderer.profile.record(Stage::Frame, passed * 1000.0);
        app.dt = passed.min(0.05);
        // Kept finer than a game sees it: summed as it is seen, hours of play would round each frame's step.
        if self.clock as f32 != app.time {
            self.clock = app.time as f64;
        }
        self.clock += app.dt as f64;
        app.time = self.clock as f32;
        self.last = now;
        app.screen = window::screen_size().into();
        app.pad = self.gamepad.poll();
        app.layers.clear();
        let called = Instant::now();
        let scene = app.call(&mut self.frame);
        app.renderer.profile.record(Stage::Game, called.elapsed().as_secs_f32() * 1000.0);
        if app.renderer.profile.on {
            table(&app.renderer.profile.lines(), app.screen, &mut app.layers.ui);
        }
        if let Some(cursor) = &app.cursor {
            cursor.draw(app.mouse, &mut app.layers.ui);
        }
        // It hides over this window only, so outside it the pointer is the system's.
        if self.hidden != app.cursor.is_some() {
            self.hidden = app.cursor.is_some();
            window::show_mouse(!self.hidden);
        }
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
        app.strokes.clear();
        if app.quit {
            self.close();
            // Not `request_quit`: on X11 that waits for the next event, which may never come.
            window::order_quit();
        }
    }

    fn key_down_event(&mut self, key: KeyCode, mods: KeyMods, repeat: bool) {
        self.app.strokes.push(Stroke::Key { key, shift: mods.shift, repeat });
        if !repeat {
            self.app.keys.down(key);
        }
    }

    fn char_event(&mut self, c: char, mods: KeyMods, _: bool) {
        self.app.strokes.extend(typed(c, mods));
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
            cursor: None,
            closing: false,
            keys: Keys::default(),
            buttons: Keys::default(),
            strokes: Vec::new(),
            ui: Ui::default(),
            quit: false,
            turn: 0.0,
            save_to: None,
            editor: None,
        };
        Box::new(Runner {
            app,
            frame: Box::new(frame),
            gamepad: Gamepad::new(),
            last: Instant::now(),
            clock: 0.0,
            hidden: false,
        })
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_is_held_and_drawn_with_a_shadow_round_the_pointer() {
        let glyph = CursorGlyph { offset: vec2(4.0, -4.0), ch: 7, size: 900.0, angle: 0.0, color: Vec3::ONE };
        let odd = CursorGlyph { offset: vec2(f32::NAN, 0.0), ..glyph };
        let cursor = Cursor { glyphs: vec![glyph, odd] };
        let mut ui = Batch::default();
        cursor.draw(vec2(100.0, 200.0), &mut ui);
        assert_eq!(ui.glyphs.len(), 2);
        let drawn = ui.glyphs[1];
        assert_eq!((drawn.ch, drawn.size, drawn.color), (32.0, 256.0, Vec3::ONE));
        assert_eq!(drawn.pos, vec2(104.0, 68.0).extend(0.0));
        assert!(ui.glyphs[0].color.max_element() < 0.05);
        assert_eq!(Cursor { glyphs: vec![glyph; 99] }.held().count(), Cursor::MOST);
    }

    #[test]
    fn input_is_hidden_from_the_game_and_brought_back() {
        let (mut keys, mut buttons) = (Keys::default(), Keys::default());
        let mut wheel = vec2(0.0, 1.0);
        let mut pad = PadState { south: true, ..Default::default() };
        let mut strokes = vec![Stroke::Char(b'a')];
        keys.down(KeyCode::Escape);
        buttons.down(MouseButton::Left);
        let mut input = Input::default();
        input.swap(&mut keys, &mut buttons, &mut wheel, &mut pad, &mut strokes);
        assert!(keys.held.is_empty() && keys.pressed.is_empty() && buttons.held.is_empty());
        assert!(wheel == Vec2::ZERO && !pad.south && strokes.is_empty());
        input.swap(&mut keys, &mut buttons, &mut wheel, &mut pad, &mut strokes);
        assert!(keys.pressed.contains(&KeyCode::Escape) && buttons.held.contains(&MouseButton::Left));
        assert!(wheel.y == 1.0 && pad.south && strokes == [Stroke::Char(b'a')]);
    }

    #[test]
    fn only_printable_ascii_that_is_no_shortcut_is_typed() {
        let none = KeyMods::default();
        for c in ['a', '~', ' '] {
            assert_eq!(typed(c, none), Some(Stroke::Char(c as u8)));
        }
        for c in ['\u{8}', '\r', '\u{7f}', 'é', '\u{f700}'] {
            assert_eq!(typed(c, none), None, "{c:?}");
        }
        assert_eq!(typed('a', KeyMods { ctrl: true, ..none }), None);
        assert_eq!(typed('a', KeyMods { logo: true, ..none }), None);
        assert_eq!(typed('@', KeyMods { ctrl: true, alt: true, ..none }), Some(Stroke::Char(b'@')));
    }

    #[test]
    fn a_second_window_is_refused() {
        STARTED.store(true, Ordering::SeqCst);
        assert!(run(Config::default(), |_| unreachable!()).is_err());
    }
}
