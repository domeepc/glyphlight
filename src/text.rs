//! Window-space text, built from the same glyphs as the world.
use super::mesh::{Batch, Glyph};
use glam::{Vec2, Vec3, vec2};
use std::sync::{LazyLock, Mutex};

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
    /// The engine's own font for a face that was given another: it draws the characters that one lacks.
    own: Option<Box<Font>>,
}

/// What `set_font` was given, until the fonts are first used.
static GIVEN: Mutex<Option<[Option<Font>; 4]>> = Mutex::new(Some([const { None }; 4]));

pub static FONTS: LazyLock<[Font; 4]> = LazyLock::new(|| {
    let given = GIVEN.lock().unwrap().take().expect("only taken here");
    let mut faces = [Face::Mono, Face::Title, Face::Typed, Face::Hand].into_iter();
    given.map(|font| {
        let face = faces.next().expect("as many as there are faces");
        font.unwrap_or_else(|| Font::own(face))
    })
});

/// Writes `face` in another font: the bytes of a TrueType or OpenType file (of a collection, its first font). Call it
/// before the window opens and before any text is measured. Characters the font lacks keep the engine's own. The
/// whole world is written in `Face::Mono`: any font will do for it, its widest letters are squeezed into their cell.
pub fn set_font(face: Face, bytes: &[u8]) -> Result<(), &'static str> {
    let font = Font::given(face, bytes)?;
    let mut given = GIVEN.lock().unwrap();
    given.as_mut().ok_or("the fonts are already in use")?[face as usize] = Some(font);
    Ok(())
}

impl Font {
    fn own(face: Face) -> Self {
        let bytes: &[u8] = match face {
            Face::Mono => include_bytes!("../assets/fonts/mono.ttf"),
            Face::Title => include_bytes!("../assets/fonts/title.ttf"),
            Face::Typed => include_bytes!("../assets/fonts/typed.ttf"),
            Face::Hand => include_bytes!("../assets/fonts/hand.ttf"),
        };
        Self::load(face, bytes, None).expect("bundled font is valid")
    }

    fn given(face: Face, bytes: &[u8]) -> Result<Self, &'static str> {
        Self::load(face, bytes, Some(Box::new(Self::own(face))))
    }

    fn load(face: Face, bytes: &[u8], own: Option<Box<Font>>) -> Result<Self, &'static str> {
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(|_| "not a TrueType or OpenType font")?;
        let mut this = Self { font, px: 50.0, baseline: 40, advances: [0.0; PER_FACE], own };
        let inked = |ch: &u8| this.font.metrics(*ch as char, 50.0).height > 0;
        let has: Vec<u8> = (33..BLOCK).filter(|&ch| this.has(ch)).filter(inked).collect();
        if has.is_empty() {
            return Err("none of the characters 33 to 126 can be drawn from this font");
        }
        let fixed = matches!(face, Face::Mono);
        if let Some(own) = this.own.as_ref().filter(|_| fixed && has.contains(&b'd')) {
            // As tall as the engine's own, whatever the font calls its size, so that it fills the cells of the world.
            let tall = |f: &Font| f.font.metrics('d', f.px).height as f32;
            this.px = (this.px * tall(own) / tall(&this)).min(200.0);
        }
        loop {
            let glyphs: Vec<_> = has.iter().map(|&ch| this.font.metrics(ch as char, this.px)).collect();
            let top = glyphs.iter().map(|m| m.ymin + m.height as i32).max().unwrap_or(0);
            let bottom = glyphs.iter().map(|m| m.ymin).min().unwrap_or(0);
            let narrow = glyphs.iter().all(|m| {
                let x0 = left(m);
                x0 >= 0 && x0 + m.width as i32 <= CELL_W as i32
            });
            if (narrow || fixed) && top - bottom <= CELL_H as i32 {
                this.baseline = this.baseline.clamp(top, CELL_H as i32 + bottom);
                break;
            }
            this.px -= 1.0;
            if this.px < 4.0 {
                return Err("a font whose characters are too large to fit a cell");
            }
        }
        this.advances = std::array::from_fn(|i| {
            let ch = 32 + i as u8;
            match &this.own {
                _ if fixed => ASPECT,
                Some(own) if !this.has(ch) => own.advances[i],
                _ => this.font.metrics(ch as char, this.px).advance_width / CELL_H as f32,
            }
        });
        Ok(this)
    }

    fn has(&self, ch: u8) -> bool {
        self.own.is_none() || self.font.lookup_glyph_index(ch as char) != 0
    }

    /// The engine's own font for this face.
    pub(crate) fn bundled(&self) -> &Font {
        self.own.as_deref().unwrap_or(self)
    }

    /// Coverage bitmap of `ch`: left, top and width inside its atlas cell, then the pixels.
    pub fn raster(&self, ch: u8) -> (i32, i32, usize, Vec<u8>) {
        if !self.has(ch) {
            return self.bundled().raster(ch);
        }
        let (m, mut ink) = self.font.rasterize(ch as char, self.px);
        let width = m.width.min(CELL_W);
        if width < m.width {
            ink = ink.chunks(m.width).flat_map(|row| squeeze(row, width)).collect();
        }
        let x0 = left(&m).clamp(0, (CELL_W - width) as i32);
        (x0, self.baseline - m.ymin - m.height as i32, width, ink)
    }
}

/// A row of pixels made `width` long, each the mean of those it covers.
fn squeeze(row: &[u8], width: usize) -> impl Iterator<Item = u8> {
    let step = row.len() as f32 / width as f32;
    (0..width).map(move |i| {
        let (from, to) = (i as f32 * step, (i + 1) as f32 * step);
        let covered = |x: usize| (to.min(x as f32 + 1.0) - from.max(x as f32)).max(0.0);
        let last = (to.ceil() as usize).min(row.len());
        (from as usize..last).map(|x| row[x] as f32 * covered(x)).sum::<f32>().mul_add(1.0 / step, 0.5) as u8
    })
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

    fn fits(font: &Font, name: &str) {
        for ch in 32..BLOCK {
            let (x, y, w, ink) = font.raster(ch);
            if !ink.is_empty() {
                let h = (ink.len() / w) as i32;
                assert!(x >= 0 && x + w as i32 <= CELL_W as i32, "{name} {:?} is too wide", ch as char);
                assert!(y >= 0 && y + h <= CELL_H as i32, "{name} {:?} is too tall", ch as char);
            }
        }
    }

    #[test]
    fn every_face_advances_and_fits_its_cells() {
        for (i, font) in FONTS.iter().enumerate() {
            assert!(font.advances.iter().all(|&a| a > 0.0), "face {i}");
            fits(font, &format!("face {i}"));
        }
    }

    #[test]
    fn a_given_font_fits_and_bad_ones_are_refused() {
        // A proportional one for the world, whose W is wider than a cell.
        let title = include_bytes!("../assets/fonts/title.ttf");
        let font = Font::given(Face::Mono, title).unwrap();
        fits(&font, "title as mono");
        assert!(font.advances.iter().all(|&a| a == ASPECT));
        assert!(Font::given(Face::Title, b"not a font").is_err());
        assert!(Font::given(Face::Title, &title[..title.len() / 2]).is_err());
        assert_eq!(squeeze(&[0, 90, 90, 0, 0, 30], 2).collect::<Vec<_>>(), [60, 10]);
        // Too late once they are in use.
        LazyLock::force(&FONTS);
        assert!(set_font(Face::Title, title).is_err());
    }
}
