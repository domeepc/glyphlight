//! Window-space text, built from the same glyphs as the world.
use super::mesh::{Batch, Glyph};
use glam::{Vec2, Vec3, vec2};
use std::sync::LazyLock;

/// Width of a mono character relative to its height.
pub const ASPECT: f32 = 0.6;
/// Atlas cell in pixels.
pub const CELL_W: usize = 32;
pub const CELL_H: usize = 52;
/// Characters per face in the atlas: ASCII 32..128.
pub const PER_FACE: usize = 96;
/// Drawn as a filled cell instead of a letter.
pub const BLOCK: u8 = 127;

/// Order is the order of the faces in the atlas.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum Face {
    Mono,
    Title,
    Typed,
    Hand,
}

pub struct Font {
    font: fontdue::Font,
    /// Raster size at which every glyph's ink fits an atlas cell.
    px: f32,
    /// Pixels from the top of a cell.
    baseline: i32,
    /// Advance of each character as a fraction of glyph height.
    advances: [f32; PER_FACE],
}

pub static FONTS: LazyLock<[Font; 4]> = LazyLock::new(|| {
    [
        Font::load(include_bytes!("../assets/fonts/mono.ttf"), Some(ASPECT)),
        Font::load(include_bytes!("../assets/fonts/title.ttf"), None),
        Font::load(include_bytes!("../assets/fonts/typed.ttf"), None),
        Font::load(include_bytes!("../assets/fonts/hand.ttf"), None),
    ]
});

impl Font {
    fn load(bytes: &[u8], fixed_advance: Option<f32>) -> Self {
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).expect("bundled font is valid");
        let mut this = Self { font, px: 50.0, baseline: 40, advances: [0.0; PER_FACE] };
        loop {
            let glyphs: Vec<_> = (32..BLOCK).map(|ch| this.font.metrics(ch as char, this.px)).collect();
            let top = glyphs.iter().map(|m| m.ymin + m.height as i32).max().unwrap_or(0);
            let bottom = glyphs.iter().map(|m| m.ymin).min().unwrap_or(0);
            let narrow = glyphs.iter().all(|m| {
                let x0 = left(m);
                x0 >= 0 && x0 + m.width as i32 <= CELL_W as i32
            });
            if narrow && top - bottom <= CELL_H as i32 {
                this.baseline = this.baseline.clamp(top, CELL_H as i32 + bottom);
                break;
            }
            this.px -= 1.0;
        }
        this.advances = std::array::from_fn(|i| {
            fixed_advance
                .unwrap_or_else(|| this.font.metrics((32 + i as u8) as char, this.px).advance_width / CELL_H as f32)
        });
        this
    }

    /// Coverage bitmap of `ch`: left, top and width inside its atlas cell, then the pixels.
    pub fn raster(&self, ch: u8) -> (i32, i32, usize, Vec<u8>) {
        let (m, ink) = self.font.rasterize(ch as char, self.px);
        (left(&m), self.baseline - m.ymin - m.height as i32, m.width, ink)
    }
}

/// Centres a glyph's advance in its cell.
fn left(m: &fontdue::Metrics) -> i32 {
    (CELL_W as i32 - m.advance_width.round() as i32) / 2 + m.xmin
}

fn advance(face: Face, ch: u8) -> f32 {
    FONTS[face as usize].advances[(ch - 32) as usize]
}

pub fn width(face: Face, text: &str, size: f32) -> f32 {
    text.bytes().map(|ch| advance(face, ch)).sum::<f32>() * size
}

fn glyph(ui: &mut Batch, pos: Vec2, face: Face, ch: u8, size: f32, color: Vec3) {
    let code = face as usize * PER_FACE + ch as usize;
    ui.glyphs.push(Glyph { pos: pos.extend(0.0), color, ch: code as f32, size, angle: 0.0, sway: 0.0 });
}

/// Draws `text` with the bottom-left of its first letter at `pos`.
pub fn print(ui: &mut Batch, pos: Vec2, face: Face, size: f32, color: Vec3, text: &str) {
    let mut x = pos.x;
    for ch in text.bytes() {
        let step = advance(face, ch) * size;
        if ch != b' ' {
            glyph(ui, vec2(x + step * 0.5, pos.y), face, ch, size, color);
        }
        x += step;
    }
}

pub fn print_centred(ui: &mut Batch, pos: Vec2, face: Face, size: f32, color: Vec3, text: &str) {
    print(ui, pos - vec2(width(face, text, size) * 0.5, 0.0), face, size, color, text);
}

/// Breaks `text` into lines at most `max` pixels wide, keeping its own line breaks.
pub fn wrap(text: &str, face: Face, size: f32, max: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && width(face, &line, size) + width(face, " ", size) + width(face, word, size) > max {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_respects_width_and_blank_lines() {
        let seven = width(Face::Mono, "1234567", 10.0) + 0.1;
        assert_eq!(wrap("one two three\n\nfour", Face::Mono, 10.0, seven), ["one two", "three", "", "four"]);
    }

    #[test]
    fn every_face_advances_and_fits_its_cells() {
        for (i, font) in FONTS.iter().enumerate() {
            for ch in 32..BLOCK {
                assert!(font.advances[(ch - 32) as usize] > 0.0, "face {i} {:?}", ch as char);
                let (x, y, w, ink) = font.raster(ch);
                if !ink.is_empty() {
                    let h = (ink.len() / w) as i32;
                    assert!(x >= 0 && x + w as i32 <= CELL_W as i32, "face {i} {:?} is too wide", ch as char);
                    assert!(y >= 0 && y + h <= CELL_H as i32, "face {i} {:?} is too tall", ch as char);
                }
            }
        }
    }
}
