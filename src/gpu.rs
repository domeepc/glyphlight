//! The lantern's, the lamps', the moon's and the figures' maps, the mist and the probes drawn by the graphics card, with `shaders/trace.frag`,
//! into the images the CPU would otherwise upload, in the same packing. The CPU still builds the trees, casts the
//! probes' rays and decides what wants drawing, and traces all of it itself where there is no GPU to do it.
use super::fog;
use super::glow::Tiles;
#[cfg(target_os = "macos")]
use super::metal::{Bindings, BufferId, Context, Pipeline, PipelineParams, RenderPass, TextureId, UniformsSource};
use super::probes;
use super::profile::{Profile, Stage};
use super::rays::Bvh;
use super::renderer::{Uniforms, try_shader};
use super::shade;
use super::sheet::{Lantern, Sheet};
use super::trace::{self, Light, Plane};
use super::tracer::Work;
use glam::{IVec2, UVec2, Vec2, Vec3, uvec2, vec2};
use miniquad::*;

#[cfg(not(target_os = "macos"))]
type Context = Box<dyn RenderingBackend>;

// Names of OpenGL's that miniquad leaves out.
#[cfg(not(target_os = "macos"))]
const GL_RENDERER: u32 = 0x1F01;
#[cfg(not(target_os = "macos"))]
const GL_ACTIVE_TEXTURE: u32 = 0x84E0;
#[cfg(not(target_os = "macos"))]
const GL_TEXTURE_BINDING_2D: u32 = 0x8069;

/// Texels to a row of the trees' images, as `texel` in `trace.frag`.
pub(super) const WIDE: usize = 2048;
/// The image of what the probes' rays hit: the fine block's columns, and the coarse one's in the rows under them.
const HITS: UVec2 = uvec2(
    (probes::SIDE * probes::RAYS * probes::HIT) as u32,
    (probes::SIDE * probes::LAYERS + probes::DEEP_SIDE * probes::DEEP_LAYERS) as u32,
);

/// Whether the GPU should trace: as `GLYPHLIGHT_TRACE` says, `cpu` or `gpu`, and without it wherever `renderer` is a
/// graphics card. On macOS only when asked, until the shaders have been seen at work there.
fn chosen(asked: Option<&str>, renderer: &str) -> bool {
    let software = ["llvmpipe", "softpipe", "SwiftShader", "GDI Generic", "Microsoft Basic"];
    match asked {
        Some("cpu") => false,
        Some("gpu") => true,
        _ => !cfg!(target_os = "macos") && !software.iter().any(|name| renderer.contains(name)),
    }
}

/// The longest side an image may have.
pub(super) fn max_texture() -> u32 {
    #[cfg(target_os = "macos")]
    return 16384;
    #[cfg(not(target_os = "macos"))]
    {
        let mut most = 0;
        unsafe { gl::glGetIntegerv(gl::GL_MAX_TEXTURE_SIZE, &mut most) };
        most as u32
    }
}

pub(super) fn wanted() -> bool {
    #[cfg(target_os = "macos")]
    let renderer = String::new();
    #[cfg(not(target_os = "macos"))]
    let renderer = unsafe {
        let name = gl::glGetString(GL_RENDERER);
        if name.is_null() { String::new() } else { std::ffi::CStr::from_ptr(name.cast()).to_string_lossy().into() }
    };
    chosen(std::env::var("GLYPHLIGHT_TRACE").ok().as_deref(), &renderer)
}

/// An image of floats, four to a texel, `WIDE` or less, which only the GPU reads. miniquad has none.
pub(super) struct Floats {
    pub id: TextureId,
    pub size: UVec2,
    #[cfg(not(target_os = "macos"))]
    raw: gl::GLuint,
}

impl Floats {
    #[cfg(target_os = "macos")]
    pub fn new(ctx: &mut Context, size: UVec2) -> Self {
        Self { id: ctx.new_float_texture(size.x, size.y), size }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn new(_: &mut Context, size: UVec2) -> Self {
        let mut raw = 0;
        unsafe { gl::glGenTextures(1, &mut raw) };
        let id = TextureId::from_raw_id(RawId::OpenGl(raw));
        let mut new = Self { id, size, raw };
        new.bound(|| unsafe {
            for filter in [gl::GL_TEXTURE_MIN_FILTER, gl::GL_TEXTURE_MAG_FILTER] {
                gl::glTexParameteri(gl::GL_TEXTURE_2D, filter, gl::GL_NEAREST as i32);
            }
        });
        new.resize_to(size.y);
        new
    }

    /// Does `work` with this image bound, and leaves miniquad's idea of what is bound true.
    #[cfg(not(target_os = "macos"))]
    fn bound(&self, work: impl FnOnce()) {
        unsafe {
            let (mut unit, mut was) = (0, 0);
            gl::glGetIntegerv(GL_ACTIVE_TEXTURE, &mut unit);
            gl::glActiveTexture(gl::GL_TEXTURE0);
            gl::glGetIntegerv(GL_TEXTURE_BINDING_2D, &mut was);
            gl::glBindTexture(gl::GL_TEXTURE_2D, self.raw);
            work();
            gl::glBindTexture(gl::GL_TEXTURE_2D, was as u32);
            gl::glActiveTexture(unit as u32);
        }
    }

    /// Makes it `height` rows. What it held is lost.
    #[cfg(not(target_os = "macos"))]
    fn resize_to(&mut self, height: u32) {
        self.size.y = height;
        let [w, h] = self.size.as_ivec2().to_array();
        self.bound(|| unsafe {
            let none = std::ptr::null();
            gl::glTexImage2D(gl::GL_TEXTURE_2D, 0, gl::GL_RGBA32F as i32, w, h, 0, gl::GL_RGBA, gl::GL_FLOAT, none);
        });
    }

    #[cfg(target_os = "macos")]
    pub fn grow(&mut self, ctx: &mut Context, height: u32) {
        ctx.delete_texture(self.id);
        *self = Self::new(ctx, uvec2(self.size.x, height));
    }

    #[cfg(not(target_os = "macos"))]
    pub fn grow(&mut self, _: &mut Context, height: u32) {
        // Under the same name, which miniquad holds to.
        self.resize_to(height);
    }

    fn write(&mut self, ctx: &mut Context, at: UVec2, size: UVec2, texels: &[[f32; 4]]) {
        assert!(texels.len() == size.element_product() as usize && (at + size).cmple(self.size).all());
        let [x, y] = at.as_ivec2().to_array();
        let [w, h] = size.as_ivec2().to_array();
        #[cfg(target_os = "macos")]
        ctx.texture_update_floats(self.id, x, y, w, h, texels);
        #[cfg(not(target_os = "macos"))]
        {
            let _ = ctx;
            self.bound(|| unsafe {
                let from = texels.as_ptr().cast();
                gl::glTexSubImage2D(gl::GL_TEXTURE_2D, 0, x, y, w, h, gl::GL_RGBA, gl::GL_FLOAT, from);
            });
        }
    }

    /// Whole rows from `row` on, the last filled out.
    pub fn write_rows(&mut self, ctx: &mut Context, row: u32, texels: &mut Vec<[f32; 4]>) {
        texels.resize(texels.len().next_multiple_of(WIDE), [0.0; 4]);
        let size = uvec2(WIDE as u32, (texels.len() / WIDE) as u32);
        self.write(ctx, uvec2(0, row), size, texels);
    }
}

/// One tree of a part in `world`, its places counted from the part's first texel.
struct Tree {
    nodes: usize,
    first_leaf: usize,
    tris: usize,
    count: usize,
    lo: Vec3,
    hi: Vec3,
    kind: u32,
}

/// Where a part's trees lie in `world`.
struct Placed {
    row: usize,
    rows: usize,
    trees: Vec<Tree>,
}

/// The first of `rows` free rows in a row, of `height`.
fn room(parts: &[Option<Placed>], rows: usize, height: usize) -> Option<usize> {
    let mut taken: Vec<(usize, usize)> = parts.iter().flatten().map(|p| (p.row, p.rows)).collect();
    taken.sort_unstable();
    let mut at = 0;
    for (row, held) in taken {
        if row >= at + rows {
            break;
        }
        at = at.max(row + held);
    }
    (at + rows <= height).then_some(at)
}

/// The two images a sum eases between, and which was written last.
struct State {
    images: [TextureId; 2],
    passes: [RenderPass; 2],
    last: usize,
    size: UVec2,
}

impl State {
    fn new(ctx: &mut Context, size: UVec2) -> Self {
        let images = [(); 2].map(|()| {
            ctx.new_render_texture(TextureParams {
                width: size.x,
                height: size.y,
                format: TextureFormat::RGBA16F,
                min_filter: FilterMode::Nearest,
                mag_filter: FilterMode::Nearest,
                ..Default::default()
            })
        });
        let passes = images.map(|image| {
            let pass = ctx.new_render_pass(image, None);
            ctx.begin_pass(Some(pass), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
            ctx.end_render_pass();
            pass
        });
        Self { images, passes, last: 0, size }
    }

    /// The image to draw into, and the one before it.
    fn turn(&mut self) -> (RenderPass, TextureId, TextureId) {
        self.last ^= 1;
        (self.passes[self.last], self.images[self.last], self.images[self.last ^ 1])
    }
}

pub(super) struct Gpu {
    quad: (BufferId, BufferId),
    world: Floats,
    moving: Floats,
    hits: Floats,
    /// By key, as `Light` has its parts.
    parts: Vec<Option<Placed>>,
    most_rows: u32,
    maps: Pipeline,
    mist: [Pipeline; 2],
    relit: [Pipeline; 2],
    /// The moon's and the figures' maps: one writes RG and leaves what the CPU put in B and A, one all four for panes.
    heights: [Pipeline; 2],
    turned: [Pipeline; 2],
    /// The pass into the renderer's `u_moon`, made when first drawn into.
    moon: Option<RenderPass>,
    /// The map for the light on its way.
    coming: Option<(TextureId, RenderPass, UVec2)>,
    /// How this trace's trees are found, see `stand`.
    found: [[f32; 4]; 2],
    /// The passes into the renderer's `u_fog` and `u_probes`.
    fog: RenderPass,
    probes: RenderPass,
    sums: State,
    light: State,
    /// What glows gives the probes, whether each block has been drawn into it, and where this trace's table of tiles
    /// begins in `moving`.
    shine: State,
    shining: Pipeline,
    glowed: [bool; 2],
    tables: [usize; 2],
}

impl Gpu {
    /// `targets` are the renderer's images of the mist and the probes, `lantern` the pass into its maps. An error is
    /// why this graphics card cannot.
    pub(super) fn new(
        ctx: &mut Context,
        quad: (BufferId, BufferId),
        targets: [TextureId; 2],
        #[cfg_attr(target_os = "macos", allow(unused_variables))] lantern: RenderPass,
    ) -> Result<Self, String> {
        let most_rows = max_texture();
        if most_rows < HITS.x {
            return Err(format!("textures go only to {most_rows} texels a side"));
        }
        let mut pipeline = |name: &str, color_write| -> Result<Pipeline, String> {
            let shader = try_shader(ctx, name)?;
            Ok(ctx.new_pipeline(
                &[BufferLayout::default()],
                &[VertexAttribute::new("corner", VertexFormat::Float2)],
                shader,
                PipelineParams { color_write, ..Default::default() },
            ))
        };
        let (all, rg) = ((true, true, true, true), (true, true, false, false));
        let maps = pipeline("maps", all)?;
        let mist = [pipeline("mist", all)?, pipeline("mist_out", all)?];
        let relit = [pipeline("relit", all)?, pipeline("relit_out", all)?];
        let shining = pipeline("shine", all)?;
        let heights = [pipeline("heights", rg)?, pipeline("heights", all)?];
        let turned = [pipeline("turned", rg)?, pipeline("turned", all)?];
        let [fog, probes] = targets.map(|image| ctx.new_render_pass(image, None));
        let image = |ctx: &mut Context, size: UVec2| Floats::new(ctx, size);
        let new = Self {
            quad,
            world: image(ctx, uvec2(WIDE as u32, 64)),
            moving: image(ctx, uvec2(WIDE as u32, 64)),
            hits: image(ctx, HITS),
            parts: Vec::new(),
            most_rows,
            maps,
            mist,
            relit,
            heights,
            turned,
            moon: None,
            coming: None,
            found: [[0.0; 4]; 2],
            fog,
            probes,
            sums: State::new(ctx, UVec2::splat(fog::SIDE as u32)),
            light: State::new(ctx, super::renderer::probe_size()),
            shine: State::new(ctx, super::renderer::probe_size()),
            shining,
            glowed: [false; 2],
            tables: [0; 2],
        };
        #[cfg(not(target_os = "macos"))]
        for pass in [lantern, new.fog, new.probes, new.sums.passes[0], new.light.passes[0], new.shine.passes[0]] {
            ctx.begin_pass(Some(pass), PassAction::Nothing);
            let status = unsafe { gl::glCheckFramebufferStatus(gl::GL_FRAMEBUFFER) };
            ctx.end_render_pass();
            if status != gl::GL_FRAMEBUFFER_COMPLETE {
                return Err(format!("it cannot draw into the light's images (framebuffer status {status:#x})"));
            }
        }
        Ok(new)
    }

    /// Lets go of the last world.
    pub(super) fn clear(&mut self) {
        self.parts.clear();
        self.glowed = [false; 2];
    }

    /// Brings the image of the trees up to the parts `light` says have changed.
    pub(super) fn sync(&mut self, ctx: &mut Context, light: &mut Light) -> Result<(), String> {
        let mut fresh = std::mem::take(&mut light.fresh);
        fresh.sort_unstable();
        fresh.dedup();
        // Those gone first, so that what comes may have their rows.
        for &key in &fresh {
            if let Some(old) = self.parts.get_mut(key) {
                *old = None;
            }
        }
        for key in fresh {
            let Some(part) = light.part(key) else { continue };
            let mut texels = Vec::new();
            let trees: Vec<Tree> = part
                .trees(light.range.is_some())
                .into_iter()
                .filter(|(tree, _)| !tree.is_empty())
                .map(|(tree, kind)| {
                    let [nodes, first_leaf, tris] = tree.texels(&mut texels);
                    let count = tree.tris().len();
                    Tree { nodes, first_leaf, tris, count, lo: tree.lo(), hi: tree.hi(), kind }
                })
                .collect();
            if trees.is_empty() {
                continue;
            }
            let rows = texels.len().div_ceil(WIDE);
            let Some(row) = room(&self.parts, rows, self.world.size.y as usize) else {
                let height = (self.world.size.y * 2).max(self.world.size.y + rows as u32).min(self.most_rows);
                if height == self.world.size.y {
                    return Err(format!("the world needs more than its {height} rows of texture"));
                }
                // Growing loses what it held, so all is written anew.
                self.world.grow(ctx, height);
                self.parts.clear();
                light.fresh = light.keys().collect();
                return self.sync(ctx, light);
            };
            if key >= self.parts.len() {
                self.parts.resize_with(key + 1, || None);
            }
            self.parts[key] = Some(Placed { row, rows, trees });
            self.world.write_rows(ctx, row as u32, &mut texels);
        }
        Ok(())
    }

    /// Writes this trace's `moving`: the figures' tree as the tracer has `packed` it, and from the next row on the tree
    /// over the parts' trees and the `tiles`. Gives how both trees are found.
    fn stand(
        &mut self,
        ctx: &mut Context,
        figures: Option<&Bvh>,
        packed: &mut Vec<[f32; 4]>,
        tiles: [&Tiles; 2],
    ) -> Result<[[f32; 4]; 2], String> {
        let trees: Vec<(&Placed, &Tree)> =
            self.parts.iter().flatten().flat_map(|p| p.trees.iter().map(move |t| (p, t))).collect();
        let figures = figures.filter(|f| !f.is_empty());
        let row = figures.map_or(0, |_| packed.len().div_ceil(WIDE));
        let base = row * WIDE;
        let mut texels = Vec::new();
        let top = Bvh::over(trees.iter().map(|(_, t)| (t.lo, t.hi)));
        let [nodes, first_leaf, tris] = top.texels(&mut texels);
        // In the tree's order now: each entry is told which tree it stands for.
        for (k, entry) in top.tris().iter().enumerate() {
            let (part, tree) = trees[entry.color().x as usize];
            let at = tris + 3 * k;
            texels[at][3] = tree.kind as f32;
            texels[at + 1][3] = part.row as f32;
            texels[at + 2] = [tree.nodes, tree.first_leaf, tree.tris, tree.count].map(|n| n as f32);
        }
        let found = [
            [base + nodes, first_leaf, base + tris, trees.len()],
            figures.map_or([0; 4], |f| [0, f.first_leaf(), f.texel_count() - 3 * f.tris().len(), f.tris().len()]),
        ];
        for (block, tiles) in tiles.into_iter().enumerate() {
            let table = texels.len();
            self.tables[block] = base + table;
            texels.resize(table + tiles.tiles.len(), [0.0; 4]);
            for (i, tile) in tiles.tiles.iter().enumerate() {
                let start = base + texels.len();
                texels[table + i] = [start as f32, tile.list.len() as f32, tile.restless as f32, 0.0];
                for e in &tile.list {
                    texels.extend([e.at.extend(e.q).to_array(), e.color.extend(e.reach).to_array()]);
                }
            }
        }
        let rows = (row + texels.len().div_ceil(WIDE)) as u32;
        if rows > self.most_rows {
            return Err("the figures are more than a texture holds".into());
        }
        if rows > self.moving.size.y {
            self.moving.grow(ctx, rows.next_power_of_two().min(self.most_rows));
        }
        if row > 0 {
            self.moving.write_rows(ctx, 0, packed);
        }
        self.moving.write_rows(ctx, row as u32, &mut texels);
        Ok(found.map(|tree| tree.map(|n| n as f32)))
    }

    /// One quad over the rectangle at `at` of the target of the pass, `target` texels large.
    fn quad(
        &self,
        ctx: &mut Context,
        pipeline: &Pipeline,
        images: &[TextureId],
        (at, size, target): (Vec2, Vec2, Vec2),
        uniforms: Uniforms,
    ) {
        ctx.apply_pipeline(pipeline);
        ctx.apply_bindings(&Bindings {
            vertex_buffers: vec![self.quad.0],
            index_buffer: self.quad.1,
            images: images.to_vec(),
        });
        ctx.apply_uniforms(UniformsSource::table(&Uniforms {
            view: [at.x, at.y, target.x, target.y],
            cell: [size.x, size.y, 0.0, 0.0],
            ..uniforms
        }));
        ctx.draw(0, 6, 1);
    }

    /// Lets the next draw fail, for the test of falling back while running.
    #[cfg(all(test, not(target_os = "macos")))]
    pub(super) fn starve(&mut self) {
        self.most_rows = 0;
    }

    /// Draws all that a trace has left to the GPU, over what of it has just been uploaded: the moon's map from the world,
    /// the light that reads it, then the figures. An error is why it cannot, and then nothing has been drawn.
    pub(super) fn light(
        &mut self,
        ctx: &mut Context,
        profile: &mut Profile,
        work: &mut Work,
        moon: TextureId,
        lantern: &Lantern,
    ) -> Result<(), String> {
        let Some(frame) = work.frame else { return Ok(()) };
        let drawn = std::mem::take(&mut work.unlit);
        if !(drawn || frame.shadows || work.light.shading.any()) {
            return Ok(());
        }
        self.ready(ctx, work)?;
        self.draw_moon(ctx, profile, work, moon);
        if drawn {
            self.draw(ctx, profile, work, moon, lantern);
        }
        self.draw_figures(ctx, profile, work, lantern);
        Ok(())
    }

    /// Brings the trees' images to what `work` holds, before any of the draws.
    fn ready(&mut self, ctx: &mut Context, work: &mut Work) -> Result<(), String> {
        self.sync(ctx, &mut work.light)?;
        let [fine, deep] = work.light.blocks().map(|block| std::mem::take(&mut block.tiles));
        let found = self.stand(ctx, work.stood.as_ref(), &mut work.packed, [&fine, &deep]);
        let [a, b] = work.light.blocks();
        (a.tiles, b.tiles) = (fine, deep);
        self.found = found?;
        Ok(())
    }

    /// Lets go of the pass into the moon's map, with that map, before the renderer makes another. False if there is
    /// none, and the map is the renderer's to delete.
    pub(super) fn release_moon(&mut self, ctx: &mut Context) -> bool {
        self.moon.take().map(|pass| ctx.delete_render_pass(pass)).is_some()
    }

    /// The heights of a rectangle of a map that starts at the world texel `first` and lies at `origin` in the target:
    /// what `trace::shade` writes, or for `panes` its second half.
    fn height_quad(&self, ctx: &mut Context, sky: &Sky, (at, size): (UVec2, UVec2), panes: bool) {
        let mut rings = [[0.0; 4]; super::ripples::MOST];
        [rings[0], rings[1]] = [self.found[0], self.found[1]];
        let origin = sky.origin + uvec2(0, if panes { sky.size.y } else { 0 });
        rings[2] = origin.as_vec2().extend(sky.first.x as f32).extend(sky.first.y as f32).to_array();
        rings[3] = [sky.size.x as f32, sky.size.y as f32, sky.texel, sky.top];
        let world = if panes { trace::GLASS } else { trace::SOLID | trace::CROWN | trace::PAPER };
        let world = if sky.world { world } else { 0 };
        rings[4] = [sky.plane.span, world as f32, (sky.figures && !panes) as u8 as f32, panes as u8 as f32];
        let Plane { toward, low, base, .. } = sky.plane;
        let span = [low, base, 0.0, 0.0];
        let uniforms = Uniforms { rings, toward: toward.extend(0.0).to_array(), span, ..Default::default() };
        // In bands, so that no draw is long enough to be taken for a hang.
        let band = ((1 << 20) / size.x).max(1);
        for y in (0..size.y).step_by(band as usize) {
            let at = (origin + at + uvec2(0, y)).as_vec2();
            let size = uvec2(size.x, band.min(size.y - y)).as_vec2();
            let images = [self.world.id, self.moving.id];
            self.quad(ctx, &self.heights[panes as usize], &images, (at, size, sky.target.as_vec2()), uniforms);
        }
    }

    /// A slot's or a whole map's heights, and its panes'.
    fn height_both(&self, ctx: &mut Context, sky: &Sky, rect: (UVec2, UVec2), glazed: bool) {
        for panes in 0..1 + glazed as usize {
            self.height_quad(ctx, sky, rect, panes == 1);
        }
    }

    /// Draws what of the moon's map the CPU has left to be drawn, from the world alone.
    fn draw_moon(&mut self, ctx: &mut Context, profile: &mut Profile, work: &mut Work, moon: TextureId) {
        let shading = std::mem::take(&mut work.light.shading);
        let old = work.rects[0];
        if !shading.any() && old.is_none() {
            return;
        }
        profile.gpu(Stage::LightSky);
        let light = &work.light;
        let (glazed, halves) = (light.glazed, 1 + light.glazed as u32);
        let target = light.size * uvec2(1, halves);
        let sky = Sky {
            origin: UVec2::ZERO,
            target,
            first: light.first,
            size: light.size,
            texel: trace::MOON_TEXEL,
            top: light.top(),
            plane: light.plane(),
            world: true,
            figures: false,
        };
        let whole = (UVec2::ZERO, light.size);

        if shading.rows.is_some() || !shading.coming.is_empty() {
            if self.coming.is_none_or(|(.., size)| size != target) {
                let image = ctx.new_render_texture(TextureParams {
                    width: target.x,
                    height: target.y,
                    min_filter: FilterMode::Nearest,
                    mag_filter: FilterMode::Nearest,
                    ..Default::default()
                });
                // The new one first, or miniquad would think the old one still bound.
                if let Some((_, pass, _)) = self.coming.replace((image, ctx.new_render_pass(image, None), target)) {
                    ctx.delete_render_pass(pass);
                }
            }
            let Some((_, pass, _)) = self.coming else { return };
            let plane = if shading.turned { light.plane() } else { light.coming_plane() };
            let coming = Sky { plane, ..sky };
            ctx.begin_pass(Some(pass), PassAction::Nothing);
            if let Some((from, to)) = shading.rows {
                let half = light.size.y as usize;
                for panes in 0..halves as usize {
                    let (a, b) = (from.max(panes * half), to.min((panes + 1) * half));
                    if a < b {
                        let rect = (uvec2(0, (a - panes * half) as u32), uvec2(light.size.x, (b - a) as u32));
                        self.height_quad(ctx, &coming, rect, panes == 1);
                    }
                }
            }
            for &slot in &shading.coming {
                self.height_both(ctx, &coming, Light::slot_rect(slot), glazed);
            }
            ctx.apply_pipeline(&self.maps);
            ctx.end_render_pass();
        }

        let pass = *self.moon.get_or_insert_with(|| ctx.new_render_pass(moon, None));
        ctx.begin_pass(Some(pass), PassAction::Nothing);
        if let Some((image, ..)) = self.coming.filter(|_| shading.turned) {
            for half in 0..halves as usize {
                let at = vec2(0.0, (half as u32 * light.size.y) as f32);
                let rect = (at, light.size.as_vec2(), target.as_vec2());
                self.quad(ctx, &self.turned[half], &[image], rect, Uniforms::default());
            }
        }
        let filled = shading.all.then(|| light.filled());
        match &filled {
            Some(None) => self.height_both(ctx, &sky, whole, glazed),
            _ => {
                let slots = filled.as_ref().and_then(Option::as_ref).unwrap_or(&shading.tiles);
                for &slot in slots {
                    self.height_both(ctx, &sky, Light::slot_rect(slot), glazed);
                }
            }
        }
        for (_, at, size) in old.into_iter().flat_map(|rect| light.parts_of(rect)) {
            self.height_quad(ctx, &sky, (at, size), false);
        }
        // Or what is cleared next keeps its B and A.
        ctx.apply_pipeline(&self.maps);
        ctx.end_render_pass();
    }

    /// Lays the figures' shadows on the moon's map, or with `Look::shadows` draws their own, whose rows the CPU has
    /// just uploaded.
    fn draw_figures(&mut self, ctx: &mut Context, profile: &mut Profile, work: &Work, lantern: &Lantern) {
        let Some(frame) = work.frame else { return };
        let light = &work.light;
        let figures = work.stood.as_ref().filter(|f| !f.is_empty());
        let top = figures.map_or(0.0, |f| f.hi().z + 0.1);
        if frame.shadows {
            profile.gpu(Stage::LightShade);
            let side = shade::CAST_SIDE as u32;
            let tile = side / shade::TILES as u32;
            let sky = Sky {
                origin: UVec2::ZERO,
                target: lantern.sheet.size(),
                first: (light.cast_centre(frame.centre) / shade::CAST_TEXEL).floor().as_ivec2() - side as i32 / 2,
                size: UVec2::splat(side),
                texel: shade::CAST_TEXEL,
                top,
                plane: light.plane(),
                world: false,
                figures: figures.is_some(),
            };
            ctx.begin_pass(Some(lantern.pass), PassAction::Nothing);
            for &row in &light.shade.sent {
                self.height_quad(ctx, &sky, (uvec2(0, row as u32 * tile), uvec2(side, tile)), false);
            }
        } else {
            let (Some(rect), Some(pass), Some(_)) = (work.rects[1], self.moon, figures) else { return };
            profile.gpu(Stage::LightShade);
            let sky = Sky {
                origin: UVec2::ZERO,
                target: light.size * uvec2(1, 1 + light.glazed as u32),
                first: light.first,
                size: light.size,
                texel: trace::MOON_TEXEL,
                top: light.top().max(top),
                plane: light.plane(),
                world: true,
                figures: true,
            };
            ctx.begin_pass(Some(pass), PassAction::Nothing);
            for (_, at, size) in light.parts_of(rect) {
                self.height_quad(ctx, &sky, (at, size), false);
            }
        }
        ctx.apply_pipeline(&self.maps);
        ctx.end_render_pass();
    }

    /// Draws the light of the trace that `work` holds. `moon` is the great light's map, already brought up to it.
    fn draw(&mut self, ctx: &mut Context, profile: &mut Profile, work: &mut Work, moon: TextureId, lantern: &Lantern) {
        let Some(frame) = work.frame else { return };
        let [top, figures] = self.found;
        let shading = if work.glow_figures().is_some() { figures } else { [0.0; 4] };
        let changed: Vec<usize> = work.light.lamps.changed().map(|(slot, _)| slot + 1).collect();
        let light = &work.light;
        let (from, radius) = frame.lamp;
        let radius = radius.min(trace::LANTERN_FAR);
        let wrap = light.first.rem_euclid(light.size.as_ivec2().max(IVec2::ONE));
        let base = Uniforms {
            light: from.extend(radius).to_array(),
            toward: light.toward.extend(0.0).to_array(),
            snow: [0.0, 0.0, light.glazed as u8 as f32, 0.0],
            window: light.first.as_vec2().extend(wrap.x as f32).extend(wrap.y as f32).to_array(),
            tall: [if light.span > 0.0 { light.span } else { trace::MOON_SPAN }, 0.0, 0.0, 0.0],
            air: [0.0, 0.0, lantern.sheet.top as f32, 0.0],
            tiles: lantern.tiles,
            shade: [frame.shadows as u8 as f32, 0.0, light.floor(), light.deep.floor],
            span: [light.low(), light.base, 1.0, light.ground],
            ..Default::default()
        };

        // Maps: the lantern's, then those of the lamps that want it, each with its panes far below.
        profile.gpu(Stage::LightMaps);
        let finer = if frame.shadows { trace::FINER } else { 1 };
        let size = (trace::LANTERN_SIZE * finer as u32).as_vec2();
        let target = lantern.sheet.size().as_vec2();
        let own = (radius > 0.0).then_some((0, from, radius, trace::LANTERN_FAR, 0.2));
        let stood = light.lamps.stand().filter(|(slot, ..)| changed.contains(slot));
        ctx.begin_pass(Some(lantern.pass), PassAction::Nothing);
        for (slot, from, radius, scale, near) in own.into_iter().chain(stood.map(|(s, at, r)| (s, at, r, r, 0.4))) {
            for panes in 0..1 + light.glazed as usize {
                let mut rings = base.rings;
                [rings[0], rings[1], rings[2]] = [top, figures, from.extend(radius).to_array()];
                rings[3] = [scale, near, panes as f32, light.range.is_some() as u8 as f32];
                let at = (lantern.sheet.block(slot as u32) + uvec2(0, panes as u32 * Sheet::MAP.y)).as_vec2();
                let images = [self.world.id, self.moving.id];
                self.quad(ctx, &self.maps, &images, (at, size, target), Uniforms { rings, ..base });
            }
        }
        ctx.end_render_pass();

        // The mist, summed into one state from the other, then packed into the image the shaders read.
        if let Some((first, slant, ease)) = work.misted {
            profile.gpu(Stage::LightMist);
            let mut rings = base.rings;
            rings[2] = from.extend(radius).to_array();
            rings[3] = [first.x as f32, first.y as f32, slant.x, slant.y];
            rings[4] = [ease, 0.0, 0.0, 0.0];
            let (pass, now, before) = self.sums.turn();
            let all = (Vec2::ZERO, self.sums.size.as_vec2(), self.sums.size.as_vec2());
            ctx.begin_pass(Some(pass), PassAction::Nothing);
            self.quad(ctx, &self.mist[0], &[lantern.id, moon, before], all, Uniforms { rings, ..base });
            ctx.end_render_pass();
            ctx.begin_pass(Some(self.fog), PassAction::Nothing);
            self.quad(ctx, &self.mist[1], &[now], all, base);
            ctx.end_render_pass();
        }

        // The probes: the fine block and, when the great light is bounced, the coarse one under it in the images.
        let sun = frame.sun.map_or([0.0; 4], |colour| colour.extend(1.0).to_array());
        let target = self.light.size.as_vec2();
        let (pass, now, before) = self.light.turn();
        let mut drawn = Vec::new();
        let mut shone = Vec::new();
        let blocks = 1 + frame.sun.is_some() as usize;
        // A block that is left out keeps nothing worth easing from.
        self.glowed[1] &= blocks == 2;
        for (coarse, block) in work.light.blocks().into_iter().enumerate().take(blocks) {
            let [update, shape, near] = block.pass();
            let [side, layers, across] = [shape[0], shape[1], shape[2]].map(|n| n as u32);
            for (row, texels) in block.unsent() {
                let base = coarse as u32 * (probes::SIDE * probes::LAYERS) as u32;
                let size = uvec2(side * (probes::RAYS * probes::HIT) as u32, layers);
                self.hits.write(ctx, uvec2(0, base + row as u32 * layers), size, &texels);
            }
            let mut rings = base.rings;
            rings[2] = from.extend(radius).to_array();
            rings[3] = frame.colour.extend(0.0).to_array();
            [rings[4], rings[5], rings[6]] = [update, shape, [near[0], coarse as f32, 0.0, 0.0]];
            rings[7] = sun;
            let at = vec2(0.0, (coarse * probes::SIDE) as f32);
            let size = uvec2(side * across, side * layers.div_ceil(across)).as_vec2();
            // Once anything has glowed, its pass goes on, or columns new to the block would keep what others left.
            if block.tiles.any() || self.glowed[coarse] {
                let tiles = &block.tiles;
                let mut shine = rings;
                shine[3] = shading;
                [shine[0], shine[1]] = [top, [self.tables[coarse] as f32, 0.0, 0.0, tiles.across as f32]];
                [shine[1][1], shine[1][2]] = [tiles.first.x as f32, tiles.first.y as f32];
                shine[2] = [tiles.tile as f32, tiles.rise, tiles.every as f32, tiles.ease];
                if !std::mem::replace(&mut self.glowed[coarse], true) {
                    shine[2][3] = 1.0;
                }
                shone.push(((at, size, target), Uniforms { rings: shine, ..base }));
                rings[6][2] = 1.0;
            }
            drawn.push(((at, size, target), Uniforms { rings, ..base }));
        }
        if !shone.is_empty() {
            profile.gpu(Stage::LightGlow);
            let (pass, _, before) = self.shine.turn();
            ctx.begin_pass(Some(pass), PassAction::Nothing);
            for (rect, uniforms) in shone {
                let images = [self.world.id, self.moving.id, before, self.hits.id];
                self.quad(ctx, &self.shining, &images, rect, uniforms);
            }
            ctx.end_render_pass();
        }
        profile.gpu(Stage::LightProbes);
        let shine = self.shine.images[self.shine.last];
        ctx.begin_pass(Some(pass), PassAction::Nothing);
        for &(rect, uniforms) in &drawn {
            let images = [self.hits.id, before, lantern.id, moon];
            self.quad(ctx, &self.relit[0], &images, rect, uniforms);
        }
        ctx.end_render_pass();
        ctx.begin_pass(Some(self.probes), PassAction::Nothing);
        for &(rect, uniforms) in &drawn {
            self.quad(ctx, &self.relit[1], &[now, self.hits.id, shine], rect, uniforms);
        }
        ctx.end_render_pass();
    }
}

/// A map of how low the great light reaches, as `height_quad` draws into it.
#[derive(Clone, Copy)]
struct Sky {
    /// Where the map lies in the target, and the target's size.
    origin: UVec2,
    target: UVec2,
    /// The world texel it starts at, its size and ground units to a texel.
    first: IVec2,
    size: UVec2,
    texel: f32,
    /// Where the rays start, and what the heights run over.
    top: f32,
    plane: Plane,
    /// Which of the two cast: the world's trees, and the figures'.
    world: bool,
    figures: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_is_traced_on_the_cpu_unless_asked() {
        assert!(!chosen(None, "llvmpipe (LLVM 19.1.7, 256 bits)"));
        assert!(!chosen(Some("cpu"), "NVIDIA GeForce"));
        assert!(chosen(Some("gpu"), "llvmpipe"));
        assert_eq!(chosen(None, "AMD Radeon"), !cfg!(target_os = "macos"));
    }

    #[test]
    fn a_part_takes_the_first_rows_free_for_it() {
        let held = |row, rows| Some(Placed { row, rows, trees: Vec::new() });
        let parts = [held(4, 2), None, held(0, 2)];
        assert_eq!(room(&parts, 2, 16), Some(2));
        assert_eq!(room(&parts, 3, 16), Some(6));
        assert_eq!(room(&parts, 3, 8), None);
    }
}
