//! `u_lantern`, the lamps' image: its layout, the texture, and the one pass into it.

use super::gpu;
use super::lamps;
// These take the place of miniquad's.
#[cfg(target_os = "macos")]
use super::metal::{Context, RenderPass, TextureId};
use super::shade;
use super::trace;
use super::tracer::Work;
use glam::{UVec2, uvec2};
use miniquad::*;

#[cfg(not(target_os = "macos"))]
type Context = Box<dyn RenderingBackend>;

/// Where `u_lantern` holds what. From row 0 the figures' map and the air of `shade`, then the lamps' lists as
/// `lamps::table` makes them, a word to a texel in rows as wide as a block, then from row `top` a block for the
/// lantern's light and each of `most` lamps, `across` to a row: the map, under it that of the panes, under that the
/// veil. There is room for the maps `trace::FINER`; plain ones start where those would.
#[derive(Clone, Copy)]
pub(super) struct Sheet {
    pub most: u32,
    pub across: u32,
    pub top: u32,
}

impl Sheet {
    /// Room for a map; the panes' starts that far down, and the veil twice that.
    pub(super) const MAP: UVec2 =
        uvec2(trace::LANTERN_SIZE.x * trace::FINER as u32, trace::LANTERN_SIZE.y * trace::FINER as u32);
    pub(super) const VEIL_AT: u32 = 2 * Self::MAP.y;
    const BLOCK: UVec2 = uvec2(Self::MAP.x, Self::VEIL_AT + shade::VEIL.y);
    pub(super) const AIR_AT: u32 = shade::CAST_SIDE as u32;

    pub(super) const LISTS_AT: u32 = Self::AIR_AT + shade::air_size().y;

    /// For `limit` lamps in an image of at most `side` texels a side: in as few columns as they fit, and for fewer
    /// lamps if they fit in none.
    fn new(limit: usize, side: u32) -> Self {
        let columns = (side / Self::BLOCK.x).max(1);
        // No more than could ever fit, so that nothing overflows.
        let mut most = limit.min((columns * (side / Self::BLOCK.y)) as usize) as u32;
        loop {
            // The longest the table can get.
            let words = 2 * lamps::STARTS as u32 + most * (8 + 2 * lamps::ENTRIES as u32);
            let top = Self::LISTS_AT + words.div_ceil(Self::BLOCK.x);
            let fits = (1..=columns).map(|across| Self { most, across, top }).find(|s| s.size().y <= side);
            match fits {
                Some(sheet) => return sheet,
                None if most == 0 => return Self { most, across: 1, top },
                None => most -= 1,
            }
        }
    }

    pub fn size(&self) -> UVec2 {
        uvec2(self.across * Self::BLOCK.x, self.top + (self.most + 1).div_ceil(self.across) * Self::BLOCK.y)
    }

    /// Where the block of the lantern, 0, or of a lamp's slot and one begins.
    pub fn block(&self, n: u32) -> UVec2 {
        uvec2(n % self.across, n / self.across) * Self::BLOCK + uvec2(0, self.top)
    }
}

pub(super) struct Lantern {
    pub id: TextureId,
    /// Into `id`. Deleting it deletes the image too.
    pub pass: RenderPass,
    pub sheet: Sheet,
    /// `Look::lamps` as this was made for it; `sheet.most` may be lower.
    pub limit: usize,
    /// The turn the air was last listed for, and `u_tiles`.
    pub listed: Option<f32>,
    pub tiles: [[f32; 4]; 2],
}

impl Lantern {
    /// `u_lantern` for `limit` lamps, or for as many as the graphics card has room for, all white: nothing in the way.
    pub fn new(ctx: &mut Context, limit: usize) -> Self {
        let side = gpu::max_texture();
        // Only OpenGL can say that an image was too large.
        #[cfg_attr(target_os = "macos", allow(unused_mut))]
        let mut sheet = Sheet::new(limit, side);
        let image = loop {
            let size = sheet.size();
            #[cfg(not(target_os = "macos"))]
            unsafe {
                gl::glGetError();
            }
            // With no pixels given: those of many lamps are more than is worth filling here.
            let image = ctx.new_render_texture(TextureParams {
                width: size.x,
                height: size.y,
                min_filter: FilterMode::Nearest,
                mag_filter: FilterMode::Nearest,
                ..Default::default()
            });
            #[cfg(not(target_os = "macos"))]
            if sheet.most > 0 && unsafe { gl::glGetError() } != 0 {
                ctx.delete_texture(image);
                sheet = Sheet::new(sheet.most as usize / 2, side);
                continue;
            }
            break image;
        };
        if (sheet.most as usize) < limit {
            eprintln!("glyphlight: no room for {limit} lamps on this graphics card, {} are obeyed", sheet.most);
        }
        let pass = ctx.new_render_pass(image, None);
        ctx.begin_pass(Some(pass), PassAction::clear_color(1.0, 1.0, 1.0, 1.0));
        ctx.end_render_pass();
        Self { id: image, pass, sheet, limit, listed: None, tiles: [[0.0; 4]; 2] }
    }

    /// Lists which of the `lamps` reach where, see `lamps::table`, and keeps `u_tiles`.
    pub fn list(&mut self, ctx: &mut Context, lamps: &[[f32; 4]], view: Option<f32>) {
        let (mut words, tiles) = lamps::table(lamps, view);
        let wide = Sheet::BLOCK.x as usize;
        words.resize(words.len().next_multiple_of(wide), 0);
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        ctx.texture_update_part(self.id, 0, Sheet::LISTS_AT as i32, wide as i32, (words.len() / wide) as i32, &bytes);
        (self.tiles, self.listed) = (tiles, view);
    }

    /// Uploads what of the image the CPU made for the trace that `work` holds: its maps, unless the GPU draws them,
    /// and with `Look::shadows` the figures' map, the veils and the air. Before `Gpu::light`, which draws over the
    /// figures' map.
    pub fn send(&self, ctx: &mut Context, work: &mut Work) {
        let Some(frame) = work.frame else { return };
        let cpu = !work.light.gpu;
        let finer = if frame.shadows { trace::FINER } else { 1 };
        let [w, h] = trace::LANTERN_SIZE.to_array().map(|n| n as i32 * finer as i32);
        // A light's map, and under it its panes'.
        let put = |ctx: &mut Context, slot: u32, maps: &[u8]| {
            let at = self.sheet.block(slot).as_ivec2();
            for (map, below) in maps.chunks(trace::MAP * finer * finer).zip([0, Sheet::MAP.y as i32]) {
                ctx.texture_update_part(self.id, at.x, at.y + below, w, h, map);
            }
        };
        if cpu && frame.lamp.1 > 0.0 {
            put(ctx, 0, &work.light.lantern);
        }
        // On the GPU the marks are left to `Gpu::light`, which draws the marked maps.
        if cpu {
            for (slot, map) in work.light.lamps.changed() {
                put(ctx, 1 + slot as u32, map);
            }
        }
        if frame.shadows {
            let shade = &mut work.light.shade;
            let (side, tile) = (shade::CAST_SIDE as i32, (shade::CAST_SIDE / shade::TILES) as i32);
            let rows = shade.cast.chunks(shade::CAST_SIDE * tile as usize * 4);
            for (row, texels) in rows.enumerate().filter(|(row, _)| shade.sent.contains(row)) {
                ctx.texture_update_part(self.id, 0, row as i32 * tile, side, tile, texels);
            }
            let size = shade::VEIL.as_ivec2();
            let veils = shade.veils.chunks((size.x * size.y) as usize * 4).zip(&mut shade.fresh);
            for (slot, (texels, fresh)) in veils.enumerate() {
                if std::mem::take(fresh) {
                    let at = (self.sheet.block(slot as u32) + uvec2(0, Sheet::VEIL_AT)).as_ivec2();
                    ctx.texture_update_part(self.id, at.x, at.y, size.x, size.y, texels);
                }
            }
            let size = shade::air_size().as_ivec2();
            ctx.texture_update_part(self.id, 0, Sheet::AIR_AT as i32, size.x, size.y, &shade.air);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lamps_image_takes_columns_and_then_fewer_lamps() {
        let usual = Sheet::new(6, 16384);
        assert_eq!((usual.most, usual.across), (6, 1));
        for (limit, side, all) in [(60, 4096, true), (usize::MAX, 4096, false), (usize::MAX, 16384, false)] {
            let sheet = Sheet::new(limit, side);
            let size = sheet.size();
            assert!(size.x <= side && size.y <= side && sheet.across > 1, "{limit} in {side}: {size}");
            assert!((sheet.most as usize == limit) == all && sheet.most > 6, "{limit} in {side}: {}", sheet.most);
            let end = sheet.block(sheet.most) + uvec2(1, 1);
            assert!(end.x <= size.x && end.y <= size.y);
        }
    }
}
