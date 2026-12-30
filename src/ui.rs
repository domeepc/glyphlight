//! Menus and widgets in characters, immediate mode. A panel is laid out at size 1 into the `Ui`'s own batch; when it
//! closes, it is scaled and moved to window pixels and a background is put under it. The mouse is tested against the
//! last frame's rectangles and the focus moves over this frame's, so nothing is retained and laid out only once.
use crate::app::App;
pub use crate::app::Stroke;
use crate::gamepad::PadState;
use crate::mesh::Batch;
use crate::text::{self, ASPECT, BLOCK, CELL_H, CELL_W, Face};
use glam::{Vec2, Vec3, vec2, vec3};
use miniquad::{KeyCode, MouseButton};
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::RangeInclusive;

/// The height of a widget of one line, in characters. Its text stands `FOOT` over its foot.
const LINE: f32 = 1.3;
const FOOT: f32 = 0.15;
/// Between two widgets, in characters.
const GAP: f32 = 0.25;
/// Above and below in a panel, in characters. Left and right it is one character.
const PAD: f32 = 0.6;
/// The widest panel, in characters.
const WIDEST: usize = 200;

/// How a `Ui` looks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    /// Height of a character in pixels where the window's shorter side is 720; it grows and shrinks with that side.
    pub size: f32,
    pub text: Vec3,
    /// The panel, and the inside of the focused text field.
    pub back: Vec3,
    /// Behind a widget.
    pub field: Vec3,
    /// Behind the focused one.
    pub focus: Vec3,
    /// Text of the focused one, and the caret.
    pub lit: Vec3,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            size: 22.0,
            text: vec3(0.9, 0.95, 0.85),
            back: vec3(0.03, 0.035, 0.05),
            field: vec3(0.09, 0.10, 0.13),
            focus: vec3(0.42, 0.27, 0.08),
            lit: vec3(1.0, 0.9, 0.6),
        }
    }
}

/// What a frame's menus read, for `Ui::start`: the part of `App` that `Ui::begin` takes. With a window loop of your own,
/// fill it from your events.
#[derive(Clone, Copy)]
pub struct Controls<'a> {
    /// Counts up by one a frame. A `Ui` that missed a frame forgets the page it showed.
    pub frame: u64,
    /// Seconds since the last frame.
    pub dt: f32,
    /// The window in pixels.
    pub screen: Vec2,
    /// The pointer in window pixels, y up.
    pub mouse: Vec2,
    /// How far the wheel turned since the last frame, up positive.
    pub wheel: f32,
    /// The left button went down since the last frame.
    pub clicked: bool,
    /// The left button is down.
    pub held: bool,
    /// The pad as it is now; all default without one.
    pub pad: PadState,
    /// Keys and characters since the last frame, in order.
    pub strokes: &'a [Stroke],
}

/// Where a widget of the last finished frame lies, in window pixels, y up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub min: Vec2,
    pub max: Vec2,
    /// Left and right of what sets a value: a slider's track, and for other widgets the whole of it.
    pub track: (f32, f32),
    pub focused: bool,
}

/// What a key or the pad asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Up,
    Down,
    Left,
    Right,
    Next,
    Prev,
    Press,
    Home,
    End,
    Backspace,
    Delete,
    Char(u8),
}

impl Act {
    /// Moves the focus, where the focused widget does not take it.
    fn is_way(self) -> bool {
        matches!(self, Act::Up | Act::Down | Act::Left | Act::Right | Act::Next | Act::Prev)
    }
}

/// The hash of the label, and how many widgets of that label came before it this frame.
type Id = (u64, usize);

/// y up.
#[derive(Clone, Copy, Debug)]
struct Rect {
    min: Vec2,
    max: Vec2,
}

impl Rect {
    /// Of `width` characters from column `x`, `height` down from `y`, before the panel is scaled.
    fn cells(x: usize, y: f32, width: usize, height: f32) -> Self {
        let (left, right) = (x as f32 * ASPECT, (x + width) as f32 * ASPECT);
        Rect { min: vec2(left, -(y + height)), max: vec2(right, -y) }
    }

    fn has(&self, p: Vec2) -> bool {
        p.cmpge(self.min).all() && p.cmplt(self.max).all()
    }
}

#[derive(Clone, Copy)]
struct Widget {
    id: Id,
    panel: usize,
    rect: Rect,
    /// As `Placed::track`.
    track: (f32, f32),
    /// A text field: a mouse that only moves does not take the focus from it.
    typing: bool,
    /// Of a list: the first item shown, and the chosen one.
    scroll: usize,
    at: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Part {
    Panel,
    Row,
    Column,
}

/// A panel, row or column that is open: a stack is a row of one cell.
struct Area {
    part: Part,
    x: usize,
    width: usize,
    /// The top of the line of cells being filled, and the lowest foot so far, both down from the panel's top.
    y: f32,
    low: f32,
    cells: usize,
    used: usize,
}

/// Where a widget of this frame lies, and what is known of it.
struct Slot {
    x: usize,
    width: usize,
    y: f32,
    id: Id,
    focused: bool,
    /// Itself a frame ago. A widget that was not there takes no input.
    before: Option<Widget>,
}

/// Menus and widgets. Keep one in the game and every frame call `begin`, the panels and `end`.
#[derive(Default)]
pub struct Ui {
    pub style: Style,
    batch: Batch,
    areas: Vec<Area>,
    open: bool,
    frame: u64,
    screen: Vec2,
    last: Vec<Widget>,
    /// Becomes `last` in `end`.
    now: Vec<Widget>,
    last_panels: Vec<Rect>,
    panels: Vec<Rect>,
    /// Of the open panel: its first glyph and widget.
    first: (usize, usize),
    place: Vec2,
    /// Of the open panel, set by `panel_at`: the middle of its top edge.
    top: Option<Vec2>,
    /// The widget `focus` asked for.
    wanted: Option<usize>,
    columns: usize,
    focus: Option<Id>,
    acts: VecDeque<Act>,
    mouse: Vec2,
    over: Option<Id>,
    click: Option<Id>,
    grab: Option<Id>,
    /// The button that is down was pressed on a panel.
    ours: bool,
    wheel: f32,
    pad: PadState,
    /// Where the stick is held, and how long until it acts again.
    way: Vec2,
    wait: f32,
    /// In characters, not bytes.
    caret: Option<(Id, usize)>,
    back: bool,
    wants_mouse: bool,
    wants_keys: bool,
}

impl Ui {
    /// Takes the frame's input. Call `begin` and `end` once every frame, also with no menu open: that is how the `Ui`
    /// learns that a page went away and what the pad already held.
    pub fn begin(&mut self, app: &App) {
        self.start(&Controls {
            frame: app.frame,
            dt: app.dt,
            screen: app.screen,
            mouse: app.mouse,
            wheel: app.wheel.y,
            clicked: app.button_pressed(MouseButton::Left),
            held: app.button_down(MouseButton::Left),
            pad: app.pad,
            strokes: &app.strokes,
        });
    }

    /// Draws what was made since `begin` into `app.layers.ui`.
    pub fn end(&mut self, app: &mut App) {
        said(self.finish(&mut app.layers.ui));
    }

    /// A box of widgets `columns` characters wide, the next below the last. `place` is 0 to 1 of the window, y up:
    /// (0, 0) sits in the bottom left corner, (0.5, 0.5) in the middle, and it is always wholly inside.
    pub fn panel(&mut self, place: Vec2, columns: usize, f: impl FnOnce(&mut Ui)) {
        let opened = self.open_panel(place, columns);
        self.within(opened, Part::Panel, f);
    }

    /// A `panel` that hangs from `top`, the middle of its top edge in window pixels, for a page that is laid out round
    /// other things. It too is kept inside the window. Its first widget starts 0.6 of a character under `top`.
    pub fn panel_at(&mut self, top: Vec2, columns: usize, f: impl FnOnce(&mut Ui)) {
        let opened = self.open_panel(Vec2::ZERO, columns);
        self.top = opened.is_ok().then_some(top);
        self.within(opened, Part::Panel, f);
    }

    /// The widgets of the last finished frame, in the order they were called: for a game that draws its menus itself. It
    /// gives `finish` a batch it throws away and paints at these.
    pub fn widgets(&self) -> impl Iterator<Item = Placed> {
        self.last.iter().map(|w| Placed {
            min: w.rect.min,
            max: w.rect.max,
            track: w.track,
            focused: Some(w.id) == self.focus,
        })
    }

    /// Focuses the widget `nth` in the order of the calls when this frame is finished, or the last one.
    pub fn focus(&mut self, nth: usize) {
        self.wanted = Some(nth);
    }

    /// The widgets in `f` side by side, `cells` of them sharing the width.
    pub fn row(&mut self, cells: usize, f: impl FnOnce(&mut Ui)) {
        let opened = self.open(Part::Row, cells);
        self.within(opened, Part::Row, f);
    }

    /// The widgets in `f` one below the other, in one cell of a row.
    pub fn column(&mut self, f: impl FnOnce(&mut Ui)) {
        let opened = self.open(Part::Column, 1);
        self.within(opened, Part::Column, f);
    }

    /// One line of text, cut to its cell. Characters that are not printable ASCII show as `?`, here and in all widgets.
    pub fn label(&mut self, text: &str) {
        if let Some((x, width, y)) = self.cell(LINE + GAP) {
            self.line(x, y, width, self.style.text, text);
        }
    }

    /// True when pressed.
    pub fn button(&mut self, label: &str) -> bool {
        let Some(slot) = self.widget(label, LINE, false) else { return false };
        let pressed = self.pressed(&slot);
        let indent = slot.width.saturating_sub(label.chars().count()) / 2;
        let color = self.shade(&slot);
        self.line(slot.x + indent, slot.y, slot.width - indent, color, label);
        pressed
    }

    /// True when toggled.
    pub fn checkbox(&mut self, label: &str, on: &mut bool) -> bool {
        let Some(slot) = self.widget(label, LINE, false) else { return false };
        let pressed = self.pressed(&slot);
        *on ^= pressed;
        let color = self.shade(&slot);
        let mark = if *on { 'x' } else { ' ' };
        self.line(slot.x, slot.y, slot.width, color, &format!("[{mark}] {label}"));
        pressed
    }

    /// A value within `range`, moved in `step`s; a `step` of 0 is smooth. True when changed.
    pub fn slider(&mut self, label: &str, value: &mut f32, range: RangeInclusive<f32>, step: f32) -> bool {
        let (lo, hi) = range.into_inner();
        if !(lo < hi && (hi - lo).is_finite()) {
            self.label(&format!("{label} {value}"));
            return false;
        }
        let Some(slot) = self.widget(label, LINE, false) else { return false };
        let name = if label.is_empty() { 0 } else { slot.width / 2 };
        let control = slot.width - name;
        let number = if control >= 10 { 6 } else { 0 };
        let track = control - number;
        if let Some(widget) = self.now.last_mut() {
            let cells = Rect::cells(slot.x + name, slot.y, track, LINE);
            widget.track = (cells.min.x, cells.max.x);
        }
        let stepped = step > 0.0 && step.is_finite();
        let held = |v: f32| if v.is_nan() { lo } else { v.clamp(lo, hi) };
        let mut moved = None;
        if let Some(before) = slot.before {
            while let Some(act) = slot.focused.then(|| self.next(|a| matches!(a, Act::Left | Act::Right))).flatten() {
                let v = moved.unwrap_or_else(|| held(*value));
                let by = if act == Act::Right { 1.0 } else { -1.0 };
                moved = Some(held(if stepped {
                    // From the nearest step that way, so that the end of a range that is no whole number of steps works.
                    let k = (v - lo) / step;
                    let k = if act == Act::Right { (k + 1e-3).floor() } else { (k - 1e-3).ceil() };
                    lo + (k + by) * step
                } else {
                    v + by * (hi - lo) / 20.0
                }));
            }
            let clicked = self.click.take_if(|c| *c == slot.id).is_some();
            let wide = before.rect.max.x - before.rect.min.x;
            if self.grab == Some(slot.id) && wide > 0.0 {
                let column = (self.mouse.x - before.rect.min.x) / wide * slot.width as f32 - name as f32;
                if clicked && !(0.0..=track as f32).contains(&column) {
                    // Pressing the name or the number must not set the value.
                    self.grab = None;
                } else {
                    let t = ((column - 0.5) / track.saturating_sub(1).max(1) as f32).clamp(0.0, 1.0);
                    let mut v = lo + t * (hi - lo);
                    if stepped {
                        v = lo + ((v - lo) / step).round() * step;
                    }
                    moved = Some(if t >= 1.0 { hi } else { held(v) });
                }
            }
        }
        let changed = moved.is_some_and(|v| v != *value);
        if let Some(v) = moved.filter(|_| changed) {
            *value = v;
        }
        let color = self.shade(&slot);
        self.line(slot.x, slot.y, name.saturating_sub(1), color, label);
        let knob = ((held(*value) - lo) / (hi - lo) * track.saturating_sub(1) as f32).round() as usize;
        let bar: String = (0..track).map(|i| if i == knob { '#' } else { '-' }).collect();
        self.line(slot.x + name, slot.y, track, color, &bar);
        if number > 0 {
            let decimals = (0..3)
                .find(|&d| {
                    let shifted = step * 10f32.powi(d);
                    shifted >= 1.0 && (shifted - shifted.round()).abs() < 1e-3
                })
                .unwrap_or(3) as usize;
            let shown = format!("{:>number$.decimals$}", held(*value));
            self.line(slot.x + name + track, slot.y, number, color, &shown);
        }
        changed
    }

    /// `rows` of `items` at a time, `chosen` of them marked. True when the choice moves or an item is pressed.
    pub fn list(&mut self, label: &str, items: &[impl AsRef<str>], chosen: &mut usize, rows: usize) -> bool {
        let mut changed = false;
        // One cell of a row for both.
        self.column(|ui| {
            if !label.is_empty() {
                ui.label(label);
            }
            changed = ui.items(label, items, chosen, rows);
        });
        changed
    }

    fn items(&mut self, label: &str, items: &[impl AsRef<str>], chosen: &mut usize, rows: usize) -> bool {
        let rows = rows.clamp(1, 100);
        let height = rows as f32 * LINE;
        if items.is_empty() {
            if let Some((x, width, y)) = self.cell(height + GAP) {
                self.fill_cells(x, y, width, height, self.style.field);
            }
            return false;
        }
        let Some(slot) = self.widget(label, height, false) else { return false };
        let len = items.len();
        *chosen = (*chosen).min(len - 1);
        let was = *chosen;
        let mut pressed = false;
        let mut scroll = slot.before.map_or(0, |w| w.scroll);
        if let Some(before) = slot.before {
            while slot.focused && !pressed {
                let at = *chosen;
                // At its ends the way is left to `finish`, which moves the focus on.
                let takes = |a| a == Act::Press || a == Act::Up && at > 0 || a == Act::Down && at + 1 < len;
                match self.next(takes) {
                    Some(Act::Up) => *chosen -= 1,
                    Some(Act::Down) => *chosen += 1,
                    Some(_) => pressed = true,
                    None => break,
                }
            }
            if self.over == Some(slot.id) && self.wheel != 0.0 {
                // By the sign only: Windows gives 120 a notch, others 1.
                scroll = if self.wheel > 0.0 { scroll.saturating_sub(1) } else { scroll + 1 };
            }
            if self.click.take_if(|c| *c == slot.id).is_some() {
                let down = (before.rect.max.y - self.mouse.y) / (before.rect.max.y - before.rect.min.y);
                let item = before.scroll + (down * rows as f32) as usize;
                if item < len {
                    *chosen = item;
                    pressed = true;
                }
            }
        }
        if slot.before.is_none_or(|w| w.at != *chosen) {
            scroll = scroll.min(*chosen).max((*chosen + 1).saturating_sub(rows));
        }
        scroll = scroll.min(len.saturating_sub(rows));
        if let Some(widget) = self.now.last_mut() {
            (widget.scroll, widget.at) = (scroll, *chosen);
        }
        self.fill_cells(slot.x, slot.y, slot.width, height, self.style.field);
        for (row, (i, item)) in items.iter().enumerate().skip(scroll).take(rows).enumerate() {
            let y = slot.y + row as f32 * LINE;
            let mut color = self.style.text;
            if i == *chosen {
                if slot.focused {
                    self.fill_cells(slot.x, y, slot.width, LINE, self.style.focus);
                    color = self.style.lit;
                }
                self.line(slot.x, y, 1, color, ">");
            }
            self.line(slot.x + 2, y, slot.width.saturating_sub(3), color, item.as_ref());
        }
        let right = slot.x + slot.width - 1;
        if scroll > 0 {
            self.line(right, slot.y, 1, self.style.text, "^");
        }
        if scroll + rows < len {
            self.line(right, slot.y + height - LINE, 1, self.style.text, "v");
        }
        pressed || *chosen != was
    }

    /// A line to type in, of at most `most` characters. Only printable ASCII can be typed. True when changed.
    pub fn text(&mut self, label: &str, text: &mut String, most: usize) -> bool {
        let Some(slot) = self.widget(label, LINE, true) else { return false };
        let name = if label.is_empty() { 0 } else { slot.width / 2 };
        let field = (slot.width - name).max(1);
        let byte = |text: &str, at: usize| text.char_indices().nth(at).map_or(text.len(), |(i, _)| i);
        let count = text.chars().count();
        let mut caret = match self.caret {
            Some((id, at)) if id == slot.id => at.min(count),
            _ => count,
        };
        let mut changed = false;
        if slot.focused && slot.before.is_some() {
            // Also at its ends, so that they never leave the field.
            let takes = |a| {
                use Act::*;
                matches!(a, Left | Right | Home | End | Backspace | Delete | Char(_))
            };
            while let Some(act) = self.next(takes) {
                let count = text.chars().count();
                match act {
                    Act::Left => caret = caret.saturating_sub(1),
                    Act::Right => caret = (caret + 1).min(count),
                    Act::Home => caret = 0,
                    Act::End => caret = count,
                    Act::Backspace if caret > 0 => {
                        caret -= 1;
                        text.remove(byte(text, caret));
                        changed = true;
                    }
                    Act::Delete if caret < count => {
                        text.remove(byte(text, caret));
                        changed = true;
                    }
                    Act::Char(c) if count < most => {
                        text.insert(byte(text, caret), c as char);
                        caret += 1;
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        if slot.focused {
            self.caret = Some((slot.id, caret));
        }
        // The name stands on the panel itself, or it would look like the box to type in.
        let (color, inside) =
            if slot.focused { (self.shade(&slot), self.style.back) } else { (self.style.text, self.style.field) };
        self.line(slot.x, slot.y, name.saturating_sub(1), color, label);
        self.fill_cells(slot.x + name, slot.y, field, LINE, inside);
        let start = if slot.focused { (caret + 1).saturating_sub(field) } else { 0 };
        self.line(slot.x + name, slot.y, field, color, &text[byte(text, start)..]);
        if slot.focused {
            let x = slot.x + name + caret - start;
            self.fill_cells(x, slot.y, 1, LINE, self.style.lit);
            self.line(x, slot.y, 1, self.style.back, &text[byte(text, caret)..]);
        }
        changed
    }

    /// Escape or the pad's east button, on a frame after one with a panel. True once, so that one press closes one page.
    pub fn back(&mut self) -> bool {
        std::mem::take(&mut self.back)
    }

    /// The mouse is over a panel, or its button was pressed on one: the game should leave it alone. As of `begin`.
    pub fn wants_mouse(&self) -> bool {
        self.wants_mouse
    }

    /// There were widgets last frame: the keys and the pad are theirs. As of `begin`.
    pub fn wants_keys(&self) -> bool {
        self.wants_keys
    }

    /// `begin` for a window loop of your own: panels and widgets follow, then `finish`.
    pub fn start(&mut self, given: &Controls) {
        if self.open {
            said(Err("begin without end"));
        }
        self.batch.clear();
        self.areas.clear();
        self.now.clear();
        self.panels.clear();
        self.open = true;
        // A minimised window may have no size at all.
        self.screen = given.screen.max(Vec2::ONE);
        // Not called last frame: what was seen then is gone, and what is held now was held already.
        if given.frame > self.frame + 1 {
            self.last.clear();
            self.last_panels.clear();
            self.acts.clear();
            (self.focus, self.grab, self.ours) = (None, None, false);
            (self.mouse, self.pad) = (given.mouse, given.pad);
        }

        let panel = self.last_panels.iter().rposition(|r| r.has(given.mouse));
        let hit = |w: &&Widget| Some(w.panel) == panel && w.rect.has(given.mouse);
        self.over = self.last.iter().find(hit).map(|w| w.id);
        self.click = None;
        if given.clicked {
            self.ours = panel.is_some();
            (self.click, self.grab) = (self.over, self.over);
            self.focus = self.over.or(self.focus);
        } else {
            if !given.held {
                self.grab = None;
            }
            let typing = self.last.iter().any(|w| w.typing && Some(w.id) == self.focus);
            if given.mouse != self.mouse && self.grab.is_none() && !typing {
                self.focus = self.over.or(self.focus);
            }
        }
        self.wants_mouse = if given.held || given.clicked { self.ours } else { panel.is_some() };

        let mut escape = false;
        for &stroke in given.strokes {
            let act = match stroke {
                Stroke::Char(c) => Act::Char(c),
                Stroke::Key { key, shift, repeat } => match key {
                    KeyCode::Up => Act::Up,
                    KeyCode::Down => Act::Down,
                    KeyCode::Left => Act::Left,
                    KeyCode::Right => Act::Right,
                    KeyCode::Tab if shift => Act::Prev,
                    KeyCode::Tab => Act::Next,
                    KeyCode::Home => Act::Home,
                    KeyCode::End => Act::End,
                    KeyCode::Backspace => Act::Backspace,
                    KeyCode::Delete => Act::Delete,
                    KeyCode::Enter | KeyCode::KpEnter | KeyCode::Space if !repeat => Act::Press,
                    KeyCode::Escape => {
                        escape |= !repeat;
                        continue;
                    }
                    _ => continue,
                },
            };
            self.acts.push_back(act);
        }
        if given.pad.south && !self.pad.south {
            self.acts.push_back(Act::Press);
        }
        let way = aim(given.pad.stick, self.way);
        let mut step = false;
        if way != self.way {
            (self.way, self.wait, step) = (way, 0.4, way != Vec2::ZERO);
        } else if way != Vec2::ZERO {
            self.wait -= given.dt;
            if self.wait <= 0.0 {
                self.wait += 0.1;
                step = true;
            }
        }
        if step {
            self.acts.push_back(match (way.x, way.y) {
                (_, y) if y > 0.0 => Act::Up,
                (_, y) if y < 0.0 => Act::Down,
                (x, _) if x < 0.0 => Act::Left,
                _ => Act::Right,
            });
        }

        self.back = !self.last_panels.is_empty() && (escape || given.pad.east && !self.pad.east);
        self.wants_keys = !self.last.is_empty();
        // So that the press that opens a page presses nothing on it, and a stick held from walking moves no focus.
        if self.last.is_empty() {
            self.acts.clear();
            self.wait = f32::INFINITY;
        }
        (self.pad, self.mouse, self.frame, self.wheel) = (given.pad, given.mouse, given.frame, given.wheel);
    }

    /// `end` for a window loop of your own: moves the focus by what no widget took and adds the frame's panels to `out`,
    /// in window pixels. An error says what was wrong with the calls since `start`.
    pub fn finish(&mut self, out: &mut Batch) -> Result<(), &'static str> {
        if !self.open {
            return Err("end without begin");
        }
        let unended = !self.areas.is_empty();
        while let Some(part) = self.areas.last().map(|a| a.part) {
            self.close(part)?;
        }
        self.open = false;
        if let Some(wanted) = self.wanted.take().and_then(|n| self.now.get(n).or(self.now.last())) {
            self.focus = Some(wanted.id);
        }
        match self.now.iter().position(|w| Some(w.id) == self.focus) {
            Some(mut at) => {
                while let Some(&act) = self.acts.front().filter(|a| a.is_way()) {
                    self.acts.pop_front();
                    at = step(&self.now, at, act);
                }
                self.focus = Some(self.now[at].id);
            }
            None => {
                self.acts.clear();
                // With half of the widgets still there it is the same page, with one renamed or gone: stay in its
                // place. Otherwise it is another page.
                let kept = self.last.iter().filter(|w| self.now.iter().any(|n| n.id == w.id)).count();
                let at = self.last.iter().position(|w| Some(w.id) == self.focus);
                let at = at.filter(|_| 2 * kept >= self.last.len()).unwrap_or(0);
                self.focus = self.now.get(at.min(self.now.len().saturating_sub(1))).map(|w| w.id);
            }
        }
        out.append(&self.batch);
        std::mem::swap(&mut self.last, &mut self.now);
        std::mem::swap(&mut self.last_panels, &mut self.panels);
        if unended { Err("a panel was not ended") } else { Ok(()) }
    }

    /// Whether a widget has a panel to go into.
    pub(crate) fn in_panel(&self) -> bool {
        !self.areas.is_empty()
    }

    pub(crate) fn open_panel(&mut self, place: Vec2, columns: usize) -> Result<(), &'static str> {
        if !self.open {
            return Err("a panel before begin");
        }
        if !self.areas.is_empty() {
            return Err("a panel inside a panel");
        }
        self.first = (self.batch.glyphs.len(), self.now.len());
        self.top = None;
        self.place = place;
        self.columns = columns.clamp(1, WIDEST);
        let width = self.columns;
        self.areas.push(Area { part: Part::Panel, x: 1, width, y: PAD, low: PAD, cells: 1, used: 0 });
        Ok(())
    }

    /// A row or column in the next cell.
    pub(crate) fn open(&mut self, part: Part, cells: usize) -> Result<(), &'static str> {
        if self.areas.is_empty() {
            return Err("a row or column outside a panel");
        }
        if let Some((x, width, y)) = self.cell(0.0) {
            self.areas.push(Area { part, x, width, y, low: y, cells: cells.max(1), used: 0 });
        }
        Ok(())
    }

    pub(crate) fn close(&mut self, part: Part) -> Result<(), &'static str> {
        let Some(area) = self.areas.pop_if(|a| a.part == part) else { return Err("an end without its begin") };
        if let Some(parent) = self.areas.last_mut() {
            parent.low = parent.low.max(area.low);
        } else if area.used > 0 {
            self.close_panel(area.low - GAP + PAD);
        }
        Ok(())
    }

    /// Scales and moves the panel to its place in the window and puts its background under it.
    fn close_panel(&mut self, height: f32) {
        let size = vec2((self.columns + 2) as f32 * ASPECT, height);
        let fit = self.screen / size;
        let scale = (self.style.size * self.screen.min_element() / 720.0).min(fit.min_element()).max(0.0);
        let place = if self.place.is_finite() { self.place.clamp(Vec2::ZERO, Vec2::ONE) } else { Vec2::splat(0.5) };
        let corner = match self.top.take() {
            Some(top) => (top - vec2(size.x * 0.5, size.y) * scale).min(self.screen - size * scale).max(Vec2::ZERO),
            None => place * (self.screen - size * scale),
        };
        // The top left, from which the layout counts.
        let origin = corner + vec2(0.0, size.y * scale);
        for glyph in &mut self.batch.glyphs[self.first.0..] {
            let mut pos = origin + glyph.pos.truncate() * scale;
            if glyph.ch != BLOCK as f32 {
                // Between two pixels, the character below in the atlas shows as a line under a small letter.
                pos.y = pos.y.round();
            }
            glyph.pos = pos.extend(0.0);
            glyph.size *= scale;
        }
        for widget in &mut self.now[self.first.1..] {
            widget.rect = Rect { min: origin + widget.rect.min * scale, max: origin + widget.rect.max * scale };
            widget.track = (origin.x + widget.track.0 * scale, origin.x + widget.track.1 * scale);
        }
        let rect = Rect { min: corner, max: corner + size * scale };
        let mut back = Batch::default();
        fill(&mut back, rect, self.style.back);
        // Glyphs are painted in order, so a later panel covers an earlier one, wholly.
        self.batch.glyphs.splice(self.first.0..self.first.0, back.glyphs);
        self.panels.push(rect);
    }

    fn within(&mut self, opened: Result<(), &'static str>, part: Part, f: impl FnOnce(&mut Ui)) {
        said(opened.and_then(|()| {
            f(self);
            self.close(part)
        }));
    }

    /// The next cell: x, width and top. None, with a line on stderr, outside a panel.
    fn cell(&mut self, height: f32) -> Option<(usize, usize, f32)> {
        let Some(a) = self.areas.last_mut() else {
            said(Err("a widget outside a panel"));
            return None;
        };
        let i = a.used % a.cells;
        if i == 0 {
            // A full row goes on in the next line.
            a.y = a.low;
        }
        a.used += 1;
        a.low = a.low.max(a.y + height);
        // One empty character between cells; shared out so that no cell is lost to rounding.
        let edge = |i: usize| a.x + i * (a.width + 1) / a.cells;
        Some((edge(i), (edge(i + 1) - edge(i)).saturating_sub(1).max(1), a.y))
    }

    fn widget(&mut self, label: &str, height: f32, typing: bool) -> Option<Slot> {
        let (x, width, y) = self.cell(height + GAP)?;
        let mut hasher = DefaultHasher::new();
        label.hash(&mut hasher);
        let hash = hasher.finish();
        let id = (hash, self.now.iter().filter(|w| w.id.0 == hash).count());
        let before = self.last.iter().find(|w| w.id == id).copied();
        let rect = Rect::cells(x, y, width, height);
        let track = (rect.min.x, rect.max.x);
        self.now.push(Widget { id, panel: self.panels.len(), rect, track, typing, scroll: 0, at: 0 });
        Some(Slot { x, width, y, id, focused: self.focus == Some(id), before })
    }

    /// Fills the cell of a widget of one line and gives the colour of its text.
    fn shade(&mut self, slot: &Slot) -> Vec3 {
        let (back, color) =
            if slot.focused { (self.style.focus, self.style.lit) } else { (self.style.field, self.style.text) };
        self.fill_cells(slot.x, slot.y, slot.width, LINE, back);
        color
    }

    fn pressed(&mut self, slot: &Slot) -> bool {
        slot.before.is_some()
            && (self.click.take_if(|c| *c == slot.id).is_some()
                || slot.focused && self.next(|a| a == Act::Press).is_some())
    }

    /// The next act for the focused widget. A way it does not take stays for `finish`; anything else it does not take
    /// is dropped.
    fn next(&mut self, takes: impl Fn(Act) -> bool) -> Option<Act> {
        while let Some(&act) = self.acts.front() {
            if takes(act) {
                return self.acts.pop_front();
            }
            if act.is_way() {
                break;
            }
            self.acts.pop_front();
        }
        None
    }

    fn fill_cells(&mut self, x: usize, y: f32, width: usize, height: f32, color: Vec3) {
        fill(&mut self.batch, Rect::cells(x, y, width, height), color);
    }

    /// The only way text is drawn: what the atlas lacks becomes `?`, which keeps `print` from panicking.
    fn line(&mut self, x: usize, y: f32, width: usize, color: Vec3, words: &str) {
        let shown = words.chars().map(|c| if (' '..='~').contains(&c) { c } else { '?' });
        let shown: String = shown.take(width).collect();
        let pos = vec2(x as f32 * ASPECT, -(y + LINE - FOOT));
        text::print(&mut self.batch, pos, Face::Mono, 1.0, color, &shown);
    }
}

fn said(result: Result<(), &'static str>) {
    if let Err(why) = result {
        eprintln!("glyphlight: ui: {why}");
    }
}

/// Covers `rect` with `BLOCK`s, few and large. They overlap: the edge of a small one is softened by the atlas's mipmaps
/// and would show as a seam.
fn fill(batch: &mut Batch, rect: Rect, color: Vec3) {
    let area = rect.max - rect.min;
    if area.min_element() <= 0.0 {
        return;
    }
    let ratio = CELL_W as f32 / CELL_H as f32;
    let size = area.y.min(area.x / ratio);
    let block = vec2(size * ratio, size);
    let step = vec2(size * ASPECT, size * 0.97);
    // How far the last one, flush with the far edge, stands from the first.
    let room = (area - block).max(Vec2::ZERO);
    let count = (room / step - 1e-3).ceil().max(Vec2::ZERO);
    for row in 0..=count.y as usize {
        for column in 0..=count.x as usize {
            let at = rect.min + (vec2(column as f32, row as f32) * step).min(room);
            batch.glyph((at + vec2(block.x * 0.5, 0.0)).extend(0.0), BLOCK, size, 0.0, 0.0, color);
        }
    }
}

/// The way the stick points, held more widely than it is reached so that a trembling thumb gives one step.
fn aim(stick: Vec2, was: Vec2) -> Vec2 {
    if stick.dot(was) > 0.4 {
        return was;
    }
    let way = if stick.x.abs() > stick.y.abs() { vec2(stick.x.signum(), 0.0) } else { vec2(0.0, stick.y.signum()) };
    if stick.dot(way) > 0.6 { way } else { Vec2::ZERO }
}

/// The widget `act` leads to from `all[from]`: by the order of the calls for `Next` and `Prev`, else by where they lie.
fn step(all: &[Widget], from: usize, act: Act) -> usize {
    let dir = match act {
        Act::Next => return (from + 1) % all.len(),
        Act::Prev => return (from + all.len() - 1) % all.len(),
        Act::Up => Vec2::Y,
        Act::Down => Vec2::NEG_Y,
        Act::Left => Vec2::NEG_X,
        _ => Vec2::X,
    };
    let me = all[from];
    let across = dir.perp().abs();
    // How far a rectangle reaches along `axis`.
    let span = |r: Rect, axis: Vec2| {
        let (a, b) = (r.min.dot(axis), r.max.dot(axis));
        (a.min(b), a.max(b))
    };
    let beside = |w: &Widget| {
        let (mine, its) = (span(me.rect, across), span(w.rect, across));
        // Up and down also within a panel, whatever the columns.
        dir.x == 0.0 && w.panel == me.panel || mine.1.min(its.1) - mine.0.max(its.0) > 0.01
    };
    // The least gap ahead, or else the greatest behind; then the nearest across.
    let best = |back: bool| {
        let score = |w: &Widget| {
            let (mine, its) = (span(me.rect, dir), span(w.rect, dir));
            let gap = if back { mine.0 - its.1 } else { its.0 - mine.1 };
            let aside = ((w.rect.min + w.rect.max) - (me.rect.min + me.rect.max)).dot(across).abs() * 0.5;
            (gap >= -0.01).then_some(if back { -gap } else { gap } * 1000.0 + aside)
        };
        let others = all.iter().enumerate().filter(|&(i, w)| i != from && beside(w));
        others.filter_map(|(i, w)| Some((i, score(w)?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    };
    best(false).or_else(|| best(true)).unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window and its input, one frame a `run`. Strokes, the click and the wheel last one frame.
    struct Test {
        ui: Ui,
        given: Controls<'static>,
        strokes: Vec<Stroke>,
    }

    impl Test {
        fn new() -> Self {
            let given = Controls {
                frame: 0,
                dt: 0.1,
                screen: vec2(1280.0, 720.0),
                mouse: Vec2::ZERO,
                wheel: 0.0,
                clicked: false,
                held: false,
                pad: PadState::default(),
                strokes: &[],
            };
            Test { ui: Ui::default(), given, strokes: Vec::new() }
        }

        fn run<T>(&mut self, f: impl FnOnce(&mut Ui) -> T) -> (T, Batch) {
            self.given.frame += 1;
            self.ui.start(&Controls { strokes: &self.strokes, ..self.given });
            let out = f(&mut self.ui);
            let mut batch = Batch::default();
            self.ui.finish(&mut batch).unwrap();
            self.strokes.clear();
            (self.given.clicked, self.given.wheel) = (false, 0.0);
            (out, batch)
        }

        /// A frame of one panel.
        fn frame<T: Default>(&mut self, f: impl FnOnce(&mut Ui) -> T) -> T {
            self.run(|ui| {
                let mut out = T::default();
                ui.panel(Vec2::splat(0.5), 30, |ui| out = f(ui));
                out
            })
            .0
        }

        fn key(&mut self, key: KeyCode) -> &mut Self {
            self.strokes.push(Stroke::Key { key, shift: false, repeat: false });
            self
        }

        /// Lets a chain of keys end in the frame they are for.
        fn then<T>(&mut self, page: &mut impl FnMut(&mut Test) -> T) -> T {
            page(self)
        }

        /// The place of the focused widget in the order of the calls.
        fn at(&self) -> usize {
            self.ui.last.iter().position(|w| Some(w.id) == self.ui.focus).unwrap()
        }

        fn point(&mut self, widget: usize) {
            let rect = self.ui.last[widget].rect;
            self.given.mouse = (rect.min + rect.max) * 0.5;
        }

        fn press(&mut self, widget: usize) {
            self.point(widget);
            (self.given.clicked, self.given.held) = (true, true);
        }
    }

    fn buttons(ui: &mut Ui, labels: &[&str]) -> Vec<bool> {
        labels.iter().map(|l| ui.button(l)).collect()
    }

    #[test]
    fn the_focus_goes_round_rows_and_cells() {
        let mut t = Test::new();
        let page = |ui: &mut Ui| {
            ui.button("a");
            ui.row(3, |ui| _ = buttons(ui, &["b", "c", "d"]));
            ui.button("e");
        };
        t.frame(page);
        assert_eq!(t.at(), 0);
        use KeyCode::*;
        for (key, to) in [(Down, 2), (Right, 3), (Right, 1), (Up, 0), (Up, 4), (Tab, 0)] {
            t.key(key).frame(page);
            assert_eq!(t.at(), to, "{key:?}");
        }
        t.strokes.push(Stroke::Key { key: Tab, shift: true, repeat: false });
        t.frame(page);
        assert_eq!(t.at(), 4);

        let mut t = Test::new();
        let nested = |ui: &mut Ui| {
            ui.row(2, |ui| {
                ui.column(|ui| _ = buttons(ui, &["f", "g"]));
                ui.button("h");
            });
        };
        t.frame(nested);
        for (key, to) in [(Down, 1), (Right, 1), (Up, 0), (Right, 2), (Left, 0)] {
            t.key(key).frame(nested);
            assert_eq!(t.at(), to, "{key:?}");
        }

        let mut t = Test::new();
        let panels = |ui: &mut Ui| {
            for (place, label) in [(vec2(0.0, 0.5), "left"), (vec2(1.0, 0.5), "right"), (vec2(0.0, 1.0), "above")] {
                ui.panel(place, 10, |ui| _ = ui.button(label));
            }
        };
        t.run(panels);
        for (key, to) in [(Right, 1), (Right, 0), (Up, 2), (Down, 0)] {
            t.key(key).run(panels);
            assert_eq!(t.at(), to, "{key:?}");
        }
    }

    #[test]
    fn what_opens_a_page_does_not_press_it() {
        let mut t = Test::new();
        let mut page = |t: &mut Test| t.frame(|ui| (ui.button("a") | ui.button("b"), ui.back()));
        t.given.pad.south = true;
        assert_eq!(t.key(KeyCode::Enter).key(KeyCode::Escape).then(&mut page), (false, false));
        assert_eq!(page(&mut t), (false, false), "south is still the same press");
        t.given.pad.south = false;
        assert_eq!(page(&mut t), (false, false));
        t.given.pad.south = true;
        assert_eq!(page(&mut t), (true, false));
        assert_eq!(t.key(KeyCode::Escape).then(&mut page), (false, true));
        t.given.frame += 5;
        assert_eq!(t.key(KeyCode::Enter).key(KeyCode::Escape).then(&mut page), (false, false));

        let mut t = Test::new();
        t.given.pad.stick = Vec2::NEG_Y;
        for _ in 0..8 {
            page(&mut t);
        }
        assert_eq!(t.at(), 0, "a stick held from walking");
        t.given.pad.stick = Vec2::ZERO;
        page(&mut t);
        t.given.pad.stick = Vec2::NEG_Y;
        page(&mut t);
        assert_eq!(t.at(), 1);
        for _ in 0..3 {
            page(&mut t);
        }
        assert_eq!(t.at(), 1);
        page(&mut t);
        page(&mut t);
        assert_eq!(t.at(), 0, "held, it repeats");
    }

    #[test]
    fn the_focus_stays_where_it_was_or_starts_anew() {
        let mut t = Test::new();
        let four = |ui: &mut Ui| _ = buttons(ui, &["a", "b", "c", "d"]);
        t.frame(four);
        t.key(KeyCode::Down).frame(four);
        t.key(KeyCode::Down).frame(four);
        t.frame(|ui| _ = buttons(ui, &["a", "b", "C", "d"]));
        assert_eq!(t.at(), 2, "renamed");
        t.frame(|ui| _ = buttons(ui, &["a", "b", "d"]));
        assert_eq!(t.at(), 2, "removed");
        t.frame(|ui| _ = buttons(ui, &["x", "y", "z"]));
        assert_eq!(t.at(), 0, "another page");
    }

    #[test]
    fn a_down_and_an_enter_in_one_frame_press_the_next() {
        let mut t = Test::new();
        let page = |ui: &mut Ui| buttons(ui, &["a", "b"]);
        t.frame(page);
        assert_eq!(t.key(KeyCode::Down).key(KeyCode::Enter).frame(page), [false, false]);
        assert_eq!(t.frame(page), [false, true]);
    }

    #[test]
    fn the_mouse_takes_the_focus_only_when_it_moves() {
        let mut t = Test::new();
        let mut name = String::new();
        let mut page = |ui: &mut Ui| (ui.button("a"), ui.button("b"), ui.text("name", &mut name, 8));
        t.frame(&mut page);
        t.point(1);
        t.frame(&mut page);
        assert_eq!(t.at(), 1);
        t.key(KeyCode::Up).frame(&mut page);
        t.frame(&mut page);
        assert_eq!(t.at(), 0, "it has not moved");

        // Typing is not lost to a mouse that is bumped.
        t.press(2);
        t.frame(&mut page);
        t.given.held = false;
        t.point(0);
        t.frame(&mut page);
        assert_eq!(t.at(), 2);
        t.press(0);
        assert!(t.frame(&mut page).0);
        assert_eq!(t.at(), 0);
        assert!(t.ui.wants_mouse());

        // Pressed outside and dragged in.
        t.given.held = false;
        t.given.mouse = Vec2::ZERO;
        t.frame(&mut page);
        (t.given.clicked, t.given.held) = (true, true);
        t.frame(&mut page);
        t.point(1);
        assert_eq!(t.frame(&mut page), (false, false, false));
        assert!(!t.ui.wants_mouse() && t.ui.grab.is_none());

        let mut t = Test::new();
        let two = |ui: &mut Ui| {
            let mut pressed = (false, false);
            ui.panel(Vec2::splat(0.5), 10, |ui| pressed.0 = ui.button("under"));
            ui.panel(Vec2::splat(0.5), 10, |ui| pressed.1 = ui.button("over"));
            pressed
        };
        t.run(two);
        t.press(0);
        assert_eq!(t.run(two).0, (false, true));
    }

    #[test]
    fn a_slider_keeps_to_its_steps_and_range() {
        let mut t = Test::new();
        let mut v = 0.0;
        let set = |t: &mut Test, v: &mut f32| t.frame(|ui| ui.slider("v", v, 0.0..=1.0, 0.3));
        set(&mut t, &mut v);
        for (key, to) in [(KeyCode::Right, [0.3, 0.6, 0.9, 1.0]), (KeyCode::Left, [0.9, 0.6, 0.3, 0.0])] {
            for to in to {
                assert!(t.key(key).then(&mut |t| set(t, &mut v)));
                assert!((v - to).abs() < 1e-6, "{v} for {to}");
            }
        }
        t.press(0);
        t.given.mouse.x = t.ui.last[0].rect.max.x - 100.0;
        set(&mut t, &mut v);
        assert!(v > 0.0, "{v}");
        t.given.mouse.x = 5000.0;
        set(&mut t, &mut v);
        assert_eq!(v, 1.0);
        t.given.mouse.x = -5000.0;
        set(&mut t, &mut v);
        assert_eq!(v, 0.0);
        t.given.held = false;
        set(&mut t, &mut v);
        // On the name.
        v = 0.6;
        t.press(0);
        t.given.mouse.x = t.ui.last[0].rect.min.x + 2.0;
        assert!(!set(&mut t, &mut v));
        t.given.mouse.x = 5000.0;
        assert!(!set(&mut t, &mut v));
        assert_eq!(v, 0.6);
        t.given.held = false;

        v = f32::NAN;
        assert!(!set(&mut t, &mut v));
        assert!(v.is_nan());
        assert!(t.key(KeyCode::Right).then(&mut |t| set(t, &mut v)));
        assert_eq!(v, 0.3);

        for (lo, hi) in [(1.0, 0.0), (0.0, f32::NAN), (1.0, 1.0)] {
            let changed = t.key(KeyCode::Right).frame(|ui| ui.slider("v", &mut v, RangeInclusive::new(lo, hi), 0.3));
            assert!(!changed && v == 0.3 && t.ui.last.is_empty());
        }
    }

    #[test]
    fn a_list_scrolls_and_lets_go_at_its_ends() {
        let mut t = Test::new();
        let items: Vec<String> = (0..10).map(|i| i.to_string()).collect();
        let mut at = 0;
        let page = |t: &mut Test, at: &mut usize| t.frame(|ui| (ui.list("", &items, at, 3), ui.button("b")).0);
        page(&mut t, &mut at);
        for _ in 0..3 {
            assert!(t.key(KeyCode::Down).then(&mut |t| page(t, &mut at)));
        }
        assert_eq!((at, t.ui.last[0].scroll, t.at()), (3, 1, 0));
        t.point(0);
        t.given.wheel = -120.0;
        assert!(!page(&mut t, &mut at));
        assert_eq!((at, t.ui.last[0].scroll), (3, 2));
        // The middle row of the three.
        t.press(0);
        assert!(page(&mut t, &mut at));
        assert_eq!(at, 3);
        t.given.held = false;
        at = 99;
        assert!(!page(&mut t, &mut at));
        assert_eq!((at, t.ui.last[0].scroll), (9, 7));
        t.key(KeyCode::Down).then(&mut |t| page(t, &mut at));
        assert_eq!((at, t.at()), (9, 1), "at the end the focus goes on");
        at = 0;
        page(&mut t, &mut at);
        t.key(KeyCode::Up).then(&mut |t| page(t, &mut at));
        t.key(KeyCode::Up).then(&mut |t| page(t, &mut at));
        assert_eq!((at, t.at()), (0, 1), "and round");

        let mut at = 7;
        assert!(!t.frame(|ui| ui.list("none", &[] as &[&str], &mut at, 3)));
        assert_eq!(at, 7);
        assert!(t.ui.last.is_empty());

        let mut two = |t: &mut Test| t.frame(|ui| ui.list("", &["x", "y"], &mut at, 3));
        two(&mut t);
        assert_eq!(t.ui.last[0].at, 1);
        t.press(0);
        t.given.mouse.y = t.ui.last[0].rect.min.y + 2.0;
        assert!(!two(&mut t), "below the last item");
        let mut at = 1;
        let mut t = Test::new();
        t.frame(|ui| ui.list("", &["x", "y"], &mut at, 0));
        assert_eq!(t.ui.last[0].scroll, 1);
    }

    #[test]
    fn a_named_list_takes_one_cell_of_a_row() {
        let mut t = Test::new();
        t.frame(|ui| {
            ui.row(2, |ui| {
                ui.list("items", &["a", "b"], &mut 0, 2);
                ui.button("beside");
            });
        });
        let [list, button] = [t.ui.last[0].rect, t.ui.last[1].rect];
        assert!(list.max.x <= button.min.x && list.min.y < button.max.y);
    }

    #[test]
    fn editing_never_splits_or_loses_a_character() {
        use KeyCode::*;
        let start = "aüß日";
        for caret in 0..=4 {
            for key in [Left, Right, Home, End, Backspace, Delete, Up] {
                let mut t = Test::new();
                let mut s = start.to_string();
                let page = |t: &mut Test, s: &mut String| t.frame(|ui| ui.text("n", s, 9));
                page(&mut t, &mut s);
                t.key(Home);
                for _ in 0..caret {
                    t.key(Right);
                }
                page(&mut t, &mut s);
                let changed = t.key(key).then(&mut |t| page(t, &mut s));
                t.strokes.push(Stroke::Char(b'|'));
                page(&mut t, &mut s);
                let mut model: Vec<char> = start.chars().collect();
                let at = match key {
                    Left => caret.max(1) - 1,
                    Right => (caret + 1).min(4),
                    Home => 0,
                    End => 4,
                    Backspace if caret > 0 => {
                        model.remove(caret - 1);
                        caret - 1
                    }
                    Delete if caret < 4 => {
                        model.remove(caret);
                        caret
                    }
                    _ => caret,
                };
                assert_eq!(changed, model.len() != 4, "{key:?} at {caret}");
                model.insert(at, '|');
                assert_eq!(s, model.iter().collect::<String>(), "{key:?} at {caret}");
            }
        }
        let mut t = Test::new();
        let mut s = start.to_string();
        let mut page = |t: &mut Test| t.frame(|ui| (ui.text("n", &mut s, 4), ui.button("b"), s.clone()));
        page(&mut t);
        t.strokes.push(Stroke::Char(b'x'));
        t.key(Space).key(Home).key(Left);
        assert_eq!(page(&mut t), (false, false, start.to_string()), "full, and a space presses nothing");
        assert_eq!(t.at(), 0);
    }

    #[test]
    fn panels_fit_the_window_and_draw_only_what_the_atlas_has() {
        for screen in [vec2(1280.0, 720.0), vec2(560.0, 900.0), Vec2::ZERO] {
            let mut t = Test::new();
            t.given.screen = screen;
            // Letters stand on whole pixels, so up to half a one off.
            let window = screen.max(Vec2::ONE) + vec2(0.01, 0.51);
            let long = "ünï\ncode ".repeat(20);
            let (_, batch) = t.run(|ui| {
                ui.panel(vec2(0.0, 1.0), 60, |ui| (0..40).for_each(|_| _ = ui.button(&long)));
            });
            assert_eq!(batch.glyphs[0].ch, BLOCK as f32);
            for g in &batch.glyphs {
                assert!(g.pos.is_finite() && g.size.is_finite() && (32.0..=127.0).contains(&g.ch));
                let middle = g.pos.truncate() + vec2(0.0, g.size * 0.5);
                assert!(middle.cmpge(vec2(-0.01, -0.51)).all() && middle.cmple(window).all(), "{middle} in {screen}");
                if g.ch != BLOCK as f32 {
                    let near = |w: &Widget| [-0.5, 0.0, 0.5].iter().any(|&y| w.rect.has(middle + vec2(0.0, y)));
                    assert!(t.ui.last.iter().any(near), "text in its cell");
                }
            }
            let (_, both) = t.run(|ui| {
                ui.panel(vec2(0.0, 1.0), 60, |ui| (0..40).for_each(|_| _ = ui.button(&long)));
                ui.panel(vec2(1.0, 0.0), 5, |ui| ui.label("z"));
            });
            assert_eq!(both.glyphs.last().unwrap().ch, b'z' as f32);
            assert!(both.glyphs.len() > batch.glyphs.len() + 1);
        }
    }

    #[test]
    fn unbalanced_calls_are_refused() {
        let mut ui = Ui::default();
        let mut out = Batch::default();
        assert!(ui.finish(&mut out).is_err());
        assert!(ui.open_panel(Vec2::ZERO, 10).is_err(), "before begin");
        let mut t = Test::new();
        t.run(|ui| {
            assert!(!ui.button("outside"));
            assert!(ui.open(Part::Row, 2).is_err());
            ui.open_panel(Vec2::ZERO, usize::MAX).unwrap();
            assert!(ui.open_panel(Vec2::ZERO, 10).is_err(), "a panel in a panel");
            ui.open(Part::Column, 1).unwrap();
            assert!(ui.close(Part::Row).is_err());
            ui.close(Part::Column).unwrap();
            ui.row(0, |ui| _ = ui.button("a"));
            ui.close(Part::Panel).unwrap();
        });
        assert_eq!(t.ui.last.len(), 1);
        assert!(t.ui.finish(&mut out).is_err(), "end twice");
        let given = t.given;
        t.ui.start(&given);
        t.ui.start(&given);
        t.ui.open_panel(Vec2::ZERO, 10).unwrap();
        assert!(t.ui.finish(&mut out).is_err(), "a panel left open");
        assert!(t.ui.finish(&mut out).is_err());
    }

    #[test]
    fn a_game_can_paint_the_widgets_itself_and_hang_them_where_it_likes() {
        let mut t = Test::new();
        let page = |ui: &mut Ui| {
            ui.panel_at(vec2(640.0, 400.0), 30, |ui| {
                ui.button("a");
                ui.slider("b", &mut 1.0, 0.0..=4.0, 1.0);
            });
        };
        t.run(page);
        let placed: Vec<Placed> = t.ui.widgets().collect();
        let size = t.ui.style.size;
        assert!((placed[0].max.y - (400.0 - PAD * size)).abs() < 0.01);
        assert!(((placed[0].min.x + placed[0].max.x) * 0.5 - 640.0).abs() < 0.01);
        assert!(placed[0].focused && !placed[1].focused);
        assert_eq!(placed[0].track, (placed[0].min.x, placed[0].max.x));
        let (left, right) = placed[1].track;
        assert!(placed[1].min.x < left && left < right && right < placed[1].max.x);

        t.ui.focus(9);
        t.run(page);
        assert_eq!(t.at(), 1);
        // A click at the right end of the track is the top of the range.
        t.given.mouse = vec2(right - 1.0, (placed[1].min.y + placed[1].max.y) * 0.5);
        (t.given.clicked, t.given.held) = (true, true);
        let mut value = 1.0;
        t.run(|ui| {
            ui.panel_at(vec2(640.0, 400.0), 30, |ui| {
                ui.button("a");
                ui.slider("b", &mut value, 0.0..=4.0, 1.0);
            });
        });
        assert_eq!(value, 4.0);
    }
}
