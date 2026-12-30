//! Camera flights for cutscenes: `Flight` is the data a game plays, `Editor` the in-engine mode that makes one.
use crate::app::shadowed;
use crate::camera::Camera;
use crate::mesh::Batch;
use crate::text::{self, BLOCK, Face};
use glam::{Vec2, Vec3, vec2, vec3};
use miniquad::{KeyCode, MouseButton};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const HEADER: &str = "glyphlight flight 1";
const MOST_KEYS: usize = 4096;
/// Far more than `MOST_KEYS` lines need.
const MOST_BYTES: u64 = 1 << 20;
/// Coordinates and the turn.
const FAR: f32 = 1e6;
/// Seconds. Beyond this an `f32` cannot keep keys `GAP` apart.
const LONG: f32 = 1e5;
const ZOOM: (f32, f32) = (0.01, 100.0);
/// The least the editor leaves between two keys, in seconds.
const GAP: f32 = 0.05;

/// Where the camera is at one moment of a flight.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Key {
    /// Seconds from the start.
    pub time: f32,
    pub target: Vec3,
    pub zoom: f32,
    /// Radians, not wrapped: a key two rounds further on turns twice on the way.
    pub turn: f32,
}

/// A way for the camera through the world, by keys in rising time.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Flight {
    pub keys: Vec<Key>,
}

impl Flight {
    /// Reads the text that `text` writes. The keys must be 1 to 4096, with times from 0 and strictly rising.
    pub fn parse(text: &str) -> Result<Flight, &'static str> {
        let mut lines = text.lines();
        if lines.next().map(str::trim_end) != Some(HEADER) {
            return Err("not a flight: the first line must be `glyphlight flight 1`");
        }
        let mut keys: Vec<Key> = Vec::new();
        for line in lines.filter(|line| !line.trim().is_empty()) {
            if keys.len() == MOST_KEYS {
                return Err("a flight has at most 4096 keys");
            }
            let mut fields = line.split_whitespace().map(str::parse::<f32>);
            let mut next = || match fields.next() {
                Some(Ok(n)) if n.is_finite() => Ok(n),
                _ => Err("a key is six numbers: time x y z zoom turn"),
            };
            let time = next()?;
            let target = vec3(next()?, next()?, next()?);
            let key = Key { time, target, zoom: next()?, turn: next()? };
            if fields.next().is_some() {
                return Err("a key is six numbers: time x y z zoom turn");
            }
            if !(0.0..=LONG).contains(&key.time) || keys.last().is_some_and(|last| key.time <= last.time) {
                return Err("times must be from 0 to 100000 and strictly rising");
            }
            if !(ZOOM.0..=ZOOM.1).contains(&key.zoom) {
                return Err("zoom must be 0.01 to 100");
            }
            if key.target.abs().max_element() > FAR || key.turn.abs() > FAR {
                return Err("coordinates and the turn must be within 1000000");
            }
            keys.push(key);
        }
        if keys.is_empty() {
            return Err("a flight needs at least one key");
        }
        Ok(Flight { keys })
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Flight, String> {
        let path = path.as_ref();
        read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    }

    pub fn text(&self) -> String {
        let mut text = format!("{HEADER}\n");
        for Key { time, target: t, zoom, turn } in &self.keys {
            text += &format!("{time} {} {} {} {zoom} {turn}\n", t.x, t.y, t.z);
        }
        text
    }

    /// Writes beside `path` and then renames, so that the file there is never left half written. A flight that could
    /// not be read back is not written.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let path = path.as_ref();
        // Through a link to the file itself, not over the link.
        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let failed = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", path.display());
        let text = self.text();
        Flight::parse(&text).map_err(|e| failed(&e))?;
        let mut beside = path.clone().into_os_string();
        beside.push(format!(".{}.tmp", std::process::id()));
        let beside = PathBuf::from(beside);
        let mut file = std::fs::File::create_new(&beside).map_err(|e| failed(&e))?;
        let written = file.write_all(text.as_bytes()).and_then(|()| file.sync_all());
        written.and_then(|()| std::fs::rename(&beside, &path)).map_err(|e| {
            let _ = std::fs::remove_file(&beside);
            failed(&e)
        })
    }

    /// Seconds from 0 to the last key.
    pub fn duration(&self) -> f32 {
        self.keys.last().map_or(0.0, |key| key.time)
    }

    /// The camera `time` seconds in, for a window of `screen` pixels. Before the first key and after the last it
    /// rests on them. Between keys each number moves smoothly and never overshoots, zoom in even ratios.
    pub fn at(&self, time: f32, screen: Vec2) -> Camera {
        let Key { target, zoom, turn, .. } = self.key_at(time);
        Camera { target, screen, zoom, turn }
    }

    fn key_at(&self, time: f32) -> Key {
        let keys = &self.keys;
        let still = |key: &Key| Key { time, ..*key };
        let next = keys.partition_point(|key| key.time <= time);
        if keys.is_empty() {
            return Key { time, target: Vec3::ZERO, zoom: 1.0, turn: 0.0 };
        }
        if next == 0 || next == keys.len() {
            return still(&keys[next.saturating_sub(1)]);
        }
        let i = next - 1;
        let h = keys[next].time - keys[i].time;
        let u = (time - keys[i].time) / h;
        let channel = |of: fn(&Key) -> f32| {
            // The slope at a key: none at the ends and where the way turns back (Fritsch and Carlson).
            let slope = |k: usize| {
                if k == 0 || k + 1 == keys.len() {
                    return 0.0;
                }
                let (h0, h1) = (keys[k].time - keys[k - 1].time, keys[k + 1].time - keys[k].time);
                let (d0, d1) = ((of(&keys[k]) - of(&keys[k - 1])) / h0, (of(&keys[k + 1]) - of(&keys[k])) / h1);
                if d0 * d1 <= 0.0 {
                    return 0.0;
                }
                let (a, b) = (2.0 * h1 + h0, h1 + 2.0 * h0);
                (a + b) / (a / d0 + b / d1)
            };
            let (p0, p1) = (of(&keys[i]), of(&keys[next]));
            let (u2, u3) = (u * u, u * u * u);
            p0 + (p1 - p0) * (3.0 * u2 - 2.0 * u3) + h * ((u3 - 2.0 * u2 + u) * slope(i) + (u3 - u2) * slope(next))
        };
        Key {
            time,
            target: vec3(channel(|k| k.target.x), channel(|k| k.target.y), channel(|k| k.target.z)),
            // Rounding may step a hair outside.
            zoom: channel(|k| k.zoom.ln()).exp().clamp(ZOOM.0, ZOOM.1),
            turn: channel(|k| k.turn),
        }
    }
}

fn read(path: &Path) -> Result<Flight, String> {
    let mut text = String::new();
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    file.take(MOST_BYTES + 1).read_to_string(&mut text).map_err(|e| e.to_string())?;
    if text.len() as u64 > MOST_BYTES {
        return Err("too large for a flight".into());
    }
    Ok(Flight::parse(&text)?)
}

/// What the `Editor` is told of one frame's input.
#[derive(Clone, Copy)]
pub struct Controls<'a> {
    pub keys_held: &'a HashSet<KeyCode>,
    /// Went down since the last frame; a key repeating does not count.
    pub keys_pressed: &'a HashSet<KeyCode>,
    pub buttons_held: &'a HashSet<MouseButton>,
    pub buttons_pressed: &'a HashSet<MouseButton>,
    /// How far the wheel turned since the last frame.
    pub wheel: Vec2,
    /// The pointer in window pixels, y up.
    pub pointer: Vec2,
}

/// The mode that flies a free camera and keeps its keys in a file. `App::edit_flight` runs one by itself; with a window
/// loop of your own, open one, `step` it every frame until it says it is over, and `save` it if the window closes first.
pub struct Editor {
    /// The keys in the file are counted from this spot, and the flight is shown there. Whoever plays it adds the spot
    /// to the target of `Flight::at`.
    pub origin: Vec3,
    path: PathBuf,
    flight: Flight,
    /// Changed since the file was read or written.
    dirty: bool,
    /// What is looked at. None until the first step, which takes the game's camera.
    view: Option<Key>,
    /// The playhead, in seconds.
    time: f32,
    playing: bool,
    /// Where the pointer was at the last step.
    mouse: Vec2,
    /// The last thing done, or why it could not be.
    note: String,
}

impl Editor {
    /// Opens `path`. A missing file starts empty; one that does not read is refused, so that saving can never overwrite
    /// it.
    pub fn open(path: impl AsRef<Path>) -> Result<Editor, String> {
        let path = path.as_ref();
        let missing = matches!(std::fs::metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound);
        let flight = if missing { Flight::default() } else { Flight::load(path)? };
        Ok(Editor {
            origin: Vec3::ZERO,
            path: path.to_path_buf(),
            view: (!flight.keys.is_empty()).then(|| flight.key_at(0.0)),
            flight,
            dirty: false,
            time: 0.0,
            playing: false,
            mouse: Vec2::ZERO,
            note: if missing { "a new flight".into() } else { String::new() },
        })
    }

    /// Writes unsaved changes. False if it could not, with the reason on screen and on stderr.
    pub fn save(&mut self) -> bool {
        if self.dirty {
            match self.flight.save(&self.path) {
                Ok(()) => (self.dirty, self.note) = (false, "saved".into()),
                Err(why) => {
                    eprintln!("glyphlight: {why}");
                    self.note = why;
                }
            }
        }
        !self.dirty
    }

    /// The key nearest the playhead.
    fn nearest(&self) -> Option<usize> {
        let far = |i: &usize| (self.flight.keys[*i].time - self.time).abs();
        (0..self.flight.keys.len()).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Takes one frame's input and draws the editor into `ui`, where the game's own labels would be out of place. Gives
    /// the camera to look through, and whether the editor is over and to be dropped. `game` is the camera the game would
    /// have used, with the window's size.
    pub fn step(&mut self, input: &Controls, dt: f32, game: &Camera, ui: &mut Batch) -> (Camera, bool) {
        let down = |key| input.keys_held.contains(&key);
        let pressed = |key| input.keys_pressed.contains(&key);
        let axis = |plus, minus| down(plus) as i32 as f32 - down(minus) as i32 as f32;
        let moved = input.pointer - self.mouse;
        self.mouse = input.pointer;
        // The view, like the keys, is counted from `origin`.
        let new = || Key { time: 0.0, target: game.target - self.origin, zoom: game.zoom, turn: game.turn };
        let mut view = self.view.unwrap_or_else(new);
        let at = Camera { target: view.target, screen: game.screen, zoom: view.zoom, turn: view.turn };

        // Flying.
        let fast = if down(KeyCode::LeftShift) || down(KeyCode::RightShift) { 4.0 } else { 1.0 };
        let fly = at.right() * axis(KeyCode::D, KeyCode::A) + at.away() * axis(KeyCode::W, KeyCode::S);
        let up = axis(KeyCode::R, KeyCode::F);
        view.target += (fly * 6.0 / view.zoom).extend(up * 4.0) * fast * dt;
        view.turn += axis(KeyCode::Q, KeyCode::E) * fast * dt;
        if input.wheel.y != 0.0 {
            view.zoom *= (input.wheel.y.clamp(-1.0, 1.0) * 0.1).exp();
        }
        // A drag starts where the button went down, not where the pointer was before.
        let drags = |b| input.buttons_held.contains(&b) && !input.buttons_pressed.contains(&b);
        let ppu = at.pixels_per_unit();
        if drags(MouseButton::Left) && ppu > 0.0 {
            view.target -= ((at.right() * moved.x + at.away() * moved.y * 2.0) / ppu).extend(0.0);
        }
        if drags(MouseButton::Right) {
            view.turn += moved.x * 0.005;
        }
        view.target = view.target.clamp(Vec3::splat(-FAR), Vec3::splat(FAR));
        view.turn = view.turn.clamp(-FAR, FAR);
        view.zoom = view.zoom.clamp(ZOOM.0, ZOOM.1);

        // The playhead.
        let mut moved_to = None;
        let scrub = axis(KeyCode::Right, KeyCode::Left);
        if scrub != 0.0 {
            self.playing = false;
            let to = (self.time + scrub * fast * dt).clamp(0.0, LONG);
            self.time = to;
            // Past the last key the framed view stays, to be set as the next one.
            moved_to = (to <= self.flight.duration()).then_some(to);
        }
        for (key, later) in [(KeyCode::Comma, false), (KeyCode::Period, true)] {
            let mut times = self.flight.keys.iter().map(|k| k.time);
            let found = if later { times.find(|&t| t > self.time) } else { times.rfind(|&t| t < self.time) };
            if let Some(t) = found.filter(|_| pressed(key)) {
                (self.playing, self.time, moved_to) = (false, t, Some(t));
            }
        }
        if pressed(KeyCode::Space) && !self.flight.keys.is_empty() {
            self.playing = !self.playing;
            if self.playing && self.time >= self.flight.duration() {
                self.time = 0.0;
            }
        } else if self.playing {
            self.time = (self.time + dt).min(self.flight.duration());
            self.playing = self.time < self.flight.duration();
            moved_to = Some(self.time);
        }
        if let Some(t) = moved_to.filter(|_| !self.flight.keys.is_empty()) {
            view = self.flight.key_at(t);
        }
        self.view = Some(view);

        // The keys of the flight.
        if pressed(KeyCode::K) {
            self.set(view);
        }
        if let Some(i) = self.nearest() {
            if pressed(KeyCode::X) {
                self.flight.keys.remove(i);
                (self.dirty, self.note) = (true, format!("deleted key {}", i + 1));
            } else if pressed(KeyCode::LeftBracket) {
                self.shift(i, -0.1);
            } else if pressed(KeyCode::RightBracket) {
                self.shift(i, 0.1);
            }
        }

        let mut leave = pressed(KeyCode::Backspace);
        if pressed(KeyCode::Enter) {
            self.save();
        }
        if pressed(KeyCode::Escape) {
            leave |= self.save();
        }
        let target = view.target + self.origin;
        let camera = Camera { target, screen: game.screen, zoom: view.zoom, turn: view.turn };
        self.draw(&camera, ui);
        (camera, leave)
    }

    /// Sets `view` as the key at the playhead, in place of one close by.
    fn set(&mut self, view: Key) {
        let keys = &mut self.flight.keys;
        let near = keys.iter().position(|k| (k.time - self.time).abs() < GAP);
        let i = near.unwrap_or_else(|| keys.partition_point(|k| k.time < self.time));
        if near.is_some() {
            keys[i] = Key { time: keys[i].time, ..view };
        } else if keys.len() < MOST_KEYS {
            keys.insert(i, Key { time: self.time, ..view });
        } else {
            self.note = "no room for more than 4096 keys".into();
            return;
        }
        (self.dirty, self.note) = (true, format!("set key {}", i + 1));
        if i + 1 == keys.len() {
            self.time = (keys[i].time + 2.0).min(LONG);
        }
    }

    /// Moves key `i` and all later ones by `by` seconds, never up to the one before.
    fn shift(&mut self, i: usize, by: f32) {
        let keys = &mut self.flight.keys;
        let least = if i == 0 { 0.0 } else { keys[i - 1].time + GAP };
        let by =
            if by < 0.0 { by.max((least - keys[i].time).min(0.0)) } else { by.min(LONG - keys[keys.len() - 1].time) };
        if by == 0.0 {
            return;
        }
        keys[i..].iter_mut().for_each(|k| k.time += by);
        self.time = keys[i].time;
        (self.dirty, self.note) = (true, format!("key {} at {:.2} s", i + 1, self.time));
    }

    /// The path, the marks of the keys and, along the bottom, the list, the help and the timeline.
    fn draw(&self, camera: &Camera, ui: &mut Batch) {
        let screen = camera.screen;
        let size = (screen.y / 40.0).min(screen.x / 30.0).min(18.0);
        let (pale, warm, lit) = (vec3(0.9, 0.95, 0.85), vec3(1.0, 0.75, 0.3), vec3(0.4, 1.0, 1.0));
        let seen = |p: Vec2| p.cmpge(Vec2::ZERO).all() && p.cmple(screen).all();
        let keys = &self.flight.keys;
        let duration = self.flight.duration();
        let nearest = self.nearest();

        if keys.len() > 1 {
            let dots = (keys.len() * 24).min(600);
            for i in 0..=dots {
                let p = camera.project(self.flight.key_at(duration * i as f32 / dots as f32).target + self.origin);
                if seen(p) {
                    shadowed(ui, p, size, warm, ".");
                }
            }
        }
        for (i, key) in keys.iter().enumerate() {
            let p = camera.project(key.target + self.origin);
            if seen(p) {
                let color = if nearest == Some(i) { lit } else { warm };
                shadowed(ui, p, size * 1.2, color, &format!("+{}", i + 1));
            }
        }

        // From the bottom up.
        let mut line = 0.0;
        let mut put = |ui: &mut Batch, color: Vec3, words: &str| {
            let pos = vec2(size, size * (0.7 + line * 1.15));
            // A dark bar behind, so that it reads over a bright world.
            let block = (BLOCK as char).to_string();
            let cell = text::width(Face::Mono, &block, size);
            for i in 0..(text::width(Face::Mono, words, size) / cell).ceil() as usize {
                text::print(ui, pos + vec2(i as f32 * cell, 0.0), Face::Mono, size, Vec3::splat(0.02), &block);
            }
            shadowed(ui, pos, size, color, words);
            line += 1.0;
        };

        let cell = text::width(Face::Mono, "-", size);
        let cells = ((screen.x - 2.0 * size) / cell).max(1.0) as usize;
        let span = duration.max(self.time).max(1.0);
        let column = |t: f32| ((t / span * (cells - 1) as f32).round() as usize).min(cells - 1);
        let mut bar = vec![b'-'; cells];
        keys.iter().for_each(|k| bar[column(k.time)] = b'|');
        bar[column(self.time)] = b'#';
        put(ui, pale, &String::from_utf8_lossy(&bar));
        let state = if self.playing { "playing" } else { "paused" };
        let unsaved = if self.dirty { "  unsaved" } else { "" };
        put(ui, lit, &format!("{:.2}/{duration:.2} s  {state}  keys {}{unsaved}", self.time, keys.len()));
        // A long reason is cut at the window's edge, and is on stderr in full.
        if !self.note.is_empty() {
            let note: String = self.note.chars().map(|c| if c.is_ascii_graphic() { c } else { ' ' }).collect();
            put(ui, warm, &note);
        }
        for help in [
            "Space play  Enter save  Esc leave  Bksp drop",
            "K set  X delete  [ ] shift  , . jump",
            "drag: left pan, right turn  Left/Right time",
            "WASD R/F fly  Q/E turn  wheel zoom  Shift",
        ] {
            put(ui, pale, help);
        }
        // Six rows round the key nearest the playhead, the first on top.
        let first = nearest.unwrap_or(0).saturating_sub(3).min(keys.len().saturating_sub(6));
        for (i, k) in keys.iter().enumerate().skip(first).take(6).rev() {
            let (color, mark) = if nearest == Some(i) { (lit, '>') } else { (pale, ' ') };
            let t = k.target;
            let turn = k.turn.to_degrees();
            put(
                ui,
                color,
                &format!("{mark}{:<3}{:6.2}s {:.1} {:.1} {:.1} x{:.2} {turn:.0}", i + 1, k.time, t.x, t.y, t.z, k.zoom),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(time: f32, x: f32, zoom: f32, turn: f32) -> Key {
        Key { time, target: vec3(x, 2.5, -1.0), zoom, turn }
    }

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("glyphlight-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn a_flight_is_read_back_as_written_and_hostile_text_is_refused() {
        let flight = Flight { keys: vec![key(0.0, 0.1, 1.0, 0.0), key(1.5, 1e6, 0.01, -13.0)] };
        assert_eq!(Flight::parse(&flight.text()), Ok(flight.clone()));
        let path = scratch("round");
        flight.save(&path).unwrap();
        assert_eq!(Flight::load(&path), Ok(flight));
        assert!(Flight::default().save(&path).is_err() && Flight::load(&path).is_ok(), "an empty one is not written");
        std::fs::remove_file(&path).unwrap();

        let many: String = (0..=MOST_KEYS).map(|i| format!("{i} 0 0 0 1 0\n")).collect();
        for body in [
            "",
            "0 0 0 0 1",
            "0 0 0 0 1 0 7",
            "0 0 0 0 1 nan",
            "0 inf 0 0 1 0",
            "0 0 0 0 0 0",
            "0 0 0 0 101 0",
            "0 2e6 0 0 1 0",
            "-1 0 0 0 1 0",
            "1 0 0 0 1 0\n1 0 0 0 1 0",
            "a b c d e f",
            &many,
        ] {
            assert!(Flight::parse(&format!("{HEADER}\n{body}")).is_err(), "{}", &body[..body.len().min(40)]);
        }
        assert!(Flight::parse("glyphlight flight 2\n0 0 0 0 1 0").is_err());
    }

    #[test]
    fn a_flight_never_overshoots_rests_on_equal_keys_and_turns_whole_rounds() {
        let round = std::f32::consts::TAU;
        let flight = Flight {
            keys: vec![
                key(0.0, 0.0, 1.0, 0.0),
                key(1.0, 10.0, 4.0, round),
                key(3.0, 10.0, 4.0, 2.0 * round),
                key(4.0, 11.0, 1.0, 2.0 * round),
            ],
        };
        let mut last = flight.key_at(0.0);
        for i in 1..=400 {
            let now = flight.key_at(i as f32 * 0.01);
            assert!((0.0..=11.0).contains(&now.target.x) && (1.0..=4.0).contains(&now.zoom), "{now:?}");
            assert!(now.target.x >= last.target.x - 1e-4 && now.turn >= last.turn - 1e-4, "{now:?}");
            assert!((now.turn - last.turn).abs() < 0.2, "no jump: {now:?}");
            if (1.0..=3.0).contains(&now.time) {
                assert_eq!((now.target.x, now.zoom), (10.0, flight.key_at(2.0).zoom));
            }
            last = now;
        }
        assert_eq!(flight.at(3.0, Vec2::ONE).turn, 2.0 * round);
        assert_eq!(flight.at(99.0, Vec2::ONE).target.x, 11.0);
        assert_eq!(flight.at(f32::NAN, Vec2::ONE).target.x, 0.0);
    }

    fn press(editor: &mut Editor, keys: &[KeyCode]) -> bool {
        step(editor, keys).1
    }

    fn step(editor: &mut Editor, keys: &[KeyCode]) -> (Camera, bool) {
        let (keys, none, buttons) = (keys.iter().copied().collect(), HashSet::new(), HashSet::new());
        let input = Controls {
            keys_held: &none,
            keys_pressed: &keys,
            buttons_held: &buttons,
            buttons_pressed: &buttons,
            wheel: Vec2::ZERO,
            pointer: Vec2::ZERO,
        };
        let game = Camera { target: vec3(3.0, 4.0, 0.0), screen: vec2(800.0, 600.0), zoom: 2.0, turn: 1.0 };
        editor.step(&input, 0.02, &game, &mut Batch::default())
    }

    #[test]
    fn keys_are_counted_from_the_origin_and_shown_there() {
        let path = scratch("origin");
        let mut editor = Editor::open(&path).unwrap();
        editor.origin = vec3(10.0, 20.0, 1.0);
        let (camera, _) = step(&mut editor, &[KeyCode::K]);
        assert_eq!(camera.target, vec3(3.0, 4.0, 0.0), "a new flight starts at the game's camera");
        assert!(press(&mut editor, &[KeyCode::Escape]));
        assert_eq!(Flight::load(&path).unwrap().keys[0].target, vec3(-7.0, -16.0, -1.0));
        let mut editor = Editor::open(&path).unwrap();
        editor.origin = vec3(100.0, 0.0, 0.0);
        assert_eq!(step(&mut editor, &[]).0.target, vec3(93.0, -16.0, -1.0));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn the_editor_sets_moves_and_deletes_keys_and_keeps_the_file_safe() {
        let path = scratch("editor");
        let editor = &mut Editor::open(&path).unwrap();
        press(editor, &[KeyCode::K]);
        press(editor, &[KeyCode::K]);
        let times = |e: &Editor| e.flight.keys.iter().map(|k| k.time).collect::<Vec<_>>();
        assert_eq!((times(editor), editor.time), (vec![0.0, 2.0], 4.0));
        assert_eq!((editor.flight.keys[0].zoom, editor.flight.keys[0].turn), (2.0, 1.0), "the game's camera");
        press(editor, &[KeyCode::Comma]);
        press(editor, &[KeyCode::RightBracket]);
        assert_eq!(times(editor), vec![0.0, 2.1]);
        for _ in 0..40 {
            press(editor, &[KeyCode::LeftBracket]);
        }
        assert_eq!(times(editor), vec![0.0, GAP], "never past the one before");
        press(editor, &[KeyCode::X]);
        assert_eq!(times(editor), vec![0.0]);
        press(editor, &[KeyCode::X]);
        assert!(!press(editor, &[KeyCode::Escape]) && !path.exists(), "nothing to write: stays");
        press(editor, &[KeyCode::K]);
        assert!(press(editor, &[KeyCode::Escape]));
        assert_eq!(Flight::load(&path).unwrap().keys.len(), 1);

        // Backspace drops, and a file that does not read is refused.
        let editor = &mut Editor::open(&path).unwrap();
        editor.time = 5.0;
        press(editor, &[KeyCode::K]);
        assert!(press(editor, &[KeyCode::Backspace]));
        assert_eq!(Flight::load(&path).unwrap().keys.len(), 1);
        std::fs::write(&path, "my notes").unwrap();
        assert!(Editor::open(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "my notes");
        std::fs::remove_file(&path).unwrap();
    }
}
