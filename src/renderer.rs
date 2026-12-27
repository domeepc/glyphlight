//! Draws a frame in layers: solids shaded into a character grid; figures, still things and anything
//! shown close up in finer characters picked by shape; then free-standing glyphs. All share one
//! depth buffer.
use super::camera::{Camera, TALL};
use super::fog;
use super::mesh::{Batch, FINE, Glyph, Layers, Vertex};
// These take the place of miniquad's.
#[cfg(target_os = "macos")]
use super::metal::{
    Bindings, BlendState, BufferId, BufferSource, Context, Pipeline, PipelineParams, RenderPass, ShaderId, TextureId,
    UniformsSource,
};
use super::probes;
use super::rand::Rng;
use super::text::{BLOCK, CELL_H, CELL_W, FONTS, PER_FACE};
use super::trace::{self, Light};
use super::tracer::{Frame, Tracer};
use glam::{UVec2, Vec2, Vec3, uvec2, vec2};
use miniquad::*;

#[cfg(not(target_os = "macos"))]
type Context = Box<dyn RenderingBackend>;

/// Characters each `Material` uses, darkest to brightest. Order matches the enum.
const RAMPS: [&[u8; 16]; 8] = [
    b" .`:;-=+ocxsd8&@",
    b" .':|!;iIl1][HNM",
    b" . -.~-_~=~+=o0@",
    b" .,`'.:,;~\"^*%&#",
    b" .-:=+/<xzXk%#W@",
    b" .':;(?JYVXAKRM@",
    b"  .:-=+*oxsO0#%@",
    b"  .:-=+*oxsO0#%@",
];
/// Atlas layout: ASCII 32..128 once per face, then one row per ramp. `glyph.vert` mirrors this.
const COLUMNS: usize = 16;
/// Colour and strength of the lantern's light.
const LAMP: Vec3 = Vec3::new(2.3, 1.38, 0.6);
/// Figures of more triangles than this throw no shadows.
/// shortcut: their tree is rebuilt every frame, keep it between frames if a still crowd needs shadows.
const FIGURE_TRIANGLES: usize = 200_000;
/// Character sizes in pixels on a 720-pixel-high window.
const WORLD_CELL: Vec2 = Vec2::new(6.0, 10.0);
/// Everything whose letters are picked by shape. The smallest at which a letter is still a letter,
/// so that a small figure and an eyelid in a close-up keep their form.
const LETTER_CELL: Vec2 = Vec2::new(4.0, 6.0);
/// Samples per character picked by shape; `letters.frag` averages them by twos into its 2x3 regions.
const LETTER_TEXELS: Vec2 = Vec2::new(4.0, 6.0);
/// How near water (`Light::damp`) grass and reeds are mirrored in it.
const EDGE: f32 = 0.8;
/// Atlas rows a letter picked by shape is cut to, so that it fills its cell.
const INK_ROWS: usize = 40;
/// Never picked by shape: their shapes otherwise fill flat areas with brackets and tails.
const UNUSED: &[u8] = b"[]{}|()jQ@$`~_\\gpqy,;";
/// Side of the `shapes` lookup: four levels in each of three regions.
const SHAPES: usize = 64;

/// Everything about a frame that is not geometry.
pub struct Scene {
    pub camera: Camera,
    pub time: f32,
    pub player: Vec3,
    /// Lantern position and radius. Radius 0 is out.
    pub lantern: (Vec3, f32),
    pub moonlight: f32,
    /// 0..1: red ambient light, for danger. 0 is off.
    pub dread: f32,
    /// 0..1: greys the picture into a faded past. 0 is off.
    pub memory: f32,
    /// Opens the view through scenery that stands between the camera and the player, and frames the window with
    /// boughs (see `Look::boughs`). 0 is off, 1 is usual.
    pub cut_away: f32,
    /// What is staged. It changes when the whole picture does, and the last frame's light no longer fits.
    pub cut: u32,
}

/// Switches over how a frame looks, kept on the `Renderer`.
#[derive(Clone, Copy)]
pub struct Look {
    /// Strength of the glow round what gives off light. 0 is none.
    pub bloom: f32,
    /// Strength of the ground mist and of the lantern's light on it. 0 is none.
    pub fog: f32,
    /// Draws the characters at twice the window's size and averages them down.
    pub antialias: bool,
    /// Boughs against the window's edges, while `Scene::cut_away` is above 0.
    pub boughs: bool,
    /// Multiplies the colour of the lantern's light.
    pub lamp_tint: Vec3,
    /// Multiplies the colours of the night: moonlight, mist, haze and water.
    pub sky_tint: Vec3,
    /// Size of the characters that the world and the figures are written in: smaller is finer. Loose
    /// glyphs and words keep their own size. Held within 0.5 to 2.
    pub grain: f32,
    /// Size of the static world's characters beside `grain`: above 1, broad surfaces are written larger and
    /// quieter than figures and what is `mesh::Batch::fine`. The two together are held as `grain` is.
    pub world_grain: f32,
    /// How much of each cell's own shaded colour lies behind its letter, in the world and on figures, so that
    /// surfaces read as solid and letters as their texture. 0 is the usual, 1 the fullest.
    pub wash: f32,
    /// Width of the strokes of the loose glyphs that bend in the wind, as a share of the usual: thinner grass of the
    /// same height. Held within 0.25 to 1.
    pub stroke: f32,
    /// A cut through the finished picture. None is usual.
    pub slice: Slice,
}

/// A cut through the finished picture: its two sides slide opposite ways along a line, so that the letters on it
/// are truly cut. The words of `Layers::ui` stay whole on top. What slides in from outside repeats the edge.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Slice {
    /// A point on the line, in window pixels with y up.
    pub at: Vec2,
    /// The line's angle, radians anticlockwise from rightwards.
    pub angle: f32,
    /// Window pixels the two sides have slid past one another, half each. 0 or less is no cut.
    pub apart: f32,
}

impl Slice {
    /// For `compose`: how far each side slides, in whole window pixels, and the line as a normal and its distance
    /// from the window's corner. All 0 when there is no cut, or one that is not made of numbers.
    fn uniforms(self) -> ([f32; 4], [f32; 4]) {
        let along = Vec2::from_angle(self.angle);
        let shift = (along * (self.apart * 0.5)).round();
        let normal = along.perp();
        let finite = shift.is_finite() && self.at.is_finite();
        if !finite || self.apart.is_nan() || self.apart <= 0.0 || shift == Vec2::ZERO {
            return Default::default();
        }
        ([shift.x, shift.y, 0.0, 0.0], [normal.x, normal.y, normal.dot(self.at), 0.0])
    }
}

impl Default for Look {
    fn default() -> Self {
        let (lamp_tint, sky_tint) = (Vec3::ONE, Vec3::ONE);
        let slice = Slice::default();
        Self {
            bloom: 1.0,
            fog: 1.0,
            antialias: false,
            boughs: true,
            lamp_tint,
            sky_tint,
            grain: 1.0,
            world_grain: 1.0,
            wash: 0.0,
            stroke: 1.0,
            slice,
        }
    }
}

/// Size in window pixels of one character of a grid, `base` at 720 high. Whole pixels even when drawn
/// `scale` times larger, or letters would lie between them and blur.
fn cell_size(base: Vec2, height: f32, scale: f32, grain: f32) -> Vec2 {
    (base * (height / scale * grain) / 720.0).round().max(Vec2::ONE) * scale
}

/// The finest and the coarsest `Look::grain`.
pub(crate) const GRAIN: (f32, f32) = (0.5, 2.0);

/// `Look::grain` as far as it is obeyed. Not a number is the usual size.
fn held(grain: f32) -> f32 {
    if grain.is_nan() { 1.0 } else { grain.clamp(GRAIN.0, GRAIN.1) }
}

/// The grain of the static world's grid: `grain` as held, times `Look::world_grain`.
fn held_world(grain: f32, world: f32) -> f32 {
    held(grain * if world.is_nan() { 1.0 } else { world })
}

/// `Look::wash` and `Look::stroke` as far as they are obeyed. Not a number is the usual.
fn held_look(wash: f32, stroke: f32) -> (f32, f32) {
    let wash = if wash.is_nan() { 0.0 } else { wash.clamp(0.0, 1.0) };
    let stroke = if stroke.is_nan() { 1.0 } else { stroke.clamp(STROKE.0, 1.0) };
    (wash, stroke)
}

/// The thinnest `Look::stroke`.
pub(crate) const STROKE: (f32, f32) = (0.25, 1.0);

/// Whether anything in a batch is written finely.
fn any_fine(batch: &Batch) -> bool {
    batch.vertices.iter().any(|v| v.material >= FINE)
}

/// `Renderer::fade`'s amount as far as it is obeyed. Not a number is all of it.
fn held_shown(shown: f32) -> f32 {
    if shown.is_nan() { 1.0 } else { shown.clamp(0.0, 1.0) }
}

/// `Uniforms::turn` for a square that is `shown` this much.
fn faded([cos, sin, _, wash]: [f32; 4], shown: f32) -> [f32; 4] {
    [cos, sin, 1.0 - shown, wash]
}

/// Field order is the order uniforms are declared to miniquad.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Uniforms {
    view: [f32; 4],
    light: [f32; 4],
    player: [f32; 4],
    mood: [f32; 4],
    cell: [f32; 4],
    grid: [f32; 4],
    fx: [f32; 4],
    lamp: [f32; 4],
    sky: [f32; 4],
    /// Cosine and sine of the camera's turn, how far the square being drawn has faded out, and `Look::wash`.
    turn: [f32; 4],
}

struct Chunk {
    centre: Vec2,
    radius: f32,
    solids: Bindings,
    indices: i32,
    glyphs: Bindings,
    glyph_count: i32,
    /// The glyphs at the water's edge, drawn again upside down in it.
    reeds: Bindings,
    reed_count: i32,
    water: Bindings,
    water_count: i32,
    /// See `Renderer::fade`.
    shown: f32,
    /// Whether some of its solids are `mesh::FINE`.
    fine: bool,
}

/// Off-screen target where one pixel stands for one character.
struct Grid {
    pass: RenderPass,
    cell: Vec2,
    pixels: Vec2,
    bindings: Bindings,
}

pub struct Renderer {
    pub look: Look,
    ctx: Context,
    solid: Pipeline,
    cells: Pipeline,
    letters: Pipeline,
    mirror: Pipeline,
    shapes: TextureId,
    glyph: Pipeline,
    water: Pipeline,
    ui: Pipeline,
    fore: Pipeline,
    atlas: TextureId,
    tracer: Tracer,
    lantern: TextureId,
    moon: TextureId,
    probes: TextureId,
    fog: TextureId,
    quad: BufferId,
    quad_indices: BufferId,
    chunks: Vec<Chunk>,
    bright: Pipeline,
    blur: Pipeline,
    compose: Pipeline,
    /// World, actor, still, close-up, mirrored actor and mirrored world grids, and the targets, for the current
    /// window size and grains.
    grids: Option<((Vec2, Vec2), [Grid; 6], Post)>,
}

/// A vertex and a fragment shader, the images they read in the order they are bound, and what is defined for both.
#[cfg(any(test, not(target_os = "macos")))]
struct Program {
    name: &'static str,
    vert: &'static str,
    frag: &'static str,
    images: &'static [&'static str],
    define: String,
}

/// Every program there is. For Metal they are translated beforehand, see `tests::shaders_for_metal_are_up_to_date`.
#[cfg(any(test, not(target_os = "macos")))]
fn programs() -> [Program; 9] {
    const LIGHT: &[&str] = &["u_lantern", "u_moon", "u_probes", "u_fog"];
    const LIT_ATLAS: &[&str] = &["tex0", "u_lantern", "u_moon", "u_probes", "u_fog"];
    const TEXTURES: &[&str] = &["tex0", "tex1", "tex2", "tex3", "tex4"];
    let solid = (include_str!("shaders/solid.vert"), include_str!("shaders/solid.frag"));
    let cells = (include_str!("shaders/cells.vert"), include_str!("shaders/cells.frag"));
    let letters = (cells.0, include_str!("shaders/letters.frag"));
    let bloom = (cells.0, include_str!("shaders/bloom.frag"));
    let glyph = (include_str!("shaders/glyph.vert"), include_str!("shaders/glyph.frag"));
    let texels = format!(
        "const vec2 TEXELS = vec2({}.0, {}.0);\nconst vec2 WORLD_CELL = vec2({}.0, {}.0);",
        LETTER_TEXELS.x, LETTER_TEXELS.y, WORLD_CELL.x, WORLD_CELL.y
    );
    [
        ("solid", solid, LIGHT, ""),
        ("cells", cells, &TEXTURES[..3], ""),
        ("letters", letters, TEXTURES, &texels),
        ("bright", bloom, &TEXTURES[..1], "#define BRIGHT"),
        ("blur", bloom, &TEXTURES[..1], "#define BLUR"),
        ("compose", bloom, &TEXTURES[..2], ""),
        ("glyph", glyph, LIT_ATLAS, ""),
        ("floating", glyph, LIT_ATLAS, "#define FLOATING"),
        ("ui", glyph, LIT_ATLAS, "#define UI"),
    ]
    .map(|(name, (vert, frag), images, define)| Program { name, vert, frag, images, define: define.into() })
}

/// A stage as OpenGL is given it: the constants shared with Rust, `common.glsl`, and the shader itself.
#[cfg(any(test, not(target_os = "macos")))]
fn source(body: &str, define: &str) -> String {
    let [w, h] = trace::LANTERN_SIZE.to_array();
    let moon = trace::MOON;
    format!(
        "#version 330\nconst vec3 MOON_DIR = vec3({}, {}, {});\nconst vec3 LAMP = vec3({}, {}, {});\n\
         const vec2 LANTERN_SIZE = vec2({w}.0, {h}.0);\nconst float LANTERN_FAR = {}.0;\n\
         const int PROBE_SIDE = {};\nconst int PROBE_LAYERS = {};\n\
         const float PROBE_STEP = {:?};\nconst float PROBE_RISE = {:?};\n\
         const float FOG_SIDE = {:?};\nconst float FOG_TOP = {:?};\nconst float SLANT = {:?};\n\
         const float WATER_LEVEL = {:?};\n\
         const float MOON_TEXEL = {};\nconst float MOON_LOW = {}.0;\nconst float MOON_SPAN = {}.0;\n\
         {}\n{define}\nconst vec2 GLYPH_PX = vec2({CELL_W}.0, {CELL_H}.0);\nconst float TEXT_ROWS = {}.0;\n\
         const float INK_TOP = {}.0;\nconst float INK_ROWS = {INK_ROWS}.0;\n{body}",
        moon.x,
        moon.y,
        moon.z,
        LAMP.x,
        LAMP.y,
        LAMP.z,
        trace::LANTERN_FAR,
        probes::SIDE,
        probes::LAYERS,
        probes::STEP,
        probes::RISE,
        fog::SIDE as f32 * fog::STEP,
        fog::TOP,
        trace::SLANT.x,
        super::mesh::WATER_LEVEL,
        trace::MOON_TEXEL,
        trace::MOON_LOW,
        trace::MOON_SPAN,
        include_str!("shaders/common.glsl"),
        text_rows(),
        ink_top()
    )
}

/// All stages in Metal's language, each under a line with its name and the mark of the GLSL it was made from.
#[cfg(any(test, target_os = "macos"))]
const METAL: &str = include_str!("shaders/translated.metal");

/// The translation of one stage: its mark, and the text.
#[cfg(any(test, target_os = "macos"))]
fn translated(stage: &str) -> (&'static str, &'static str) {
    let from = METAL.split("//@ ").find_map(|part| part.strip_prefix(stage)?.strip_prefix(' '));
    from.and_then(|part| part.split_once('\n')).unwrap_or_else(|| panic!("{stage} is not translated for Metal"))
}

#[cfg(target_os = "macos")]
fn shader(ctx: &mut Context, name: &str) -> ShaderId {
    let [vertex, fragment] = ["vert", "frag"].map(|kind| translated(&format!("{name}.{kind}")).1);
    ctx.new_shader(vertex, fragment)
}

#[cfg(not(target_os = "macos"))]
fn shader(ctx: &mut Context, name: &str) -> ShaderId {
    let program = programs().into_iter().find(|p| p.name == name).expect("a program in `programs`");
    let uniforms = ["u_view", "u_light", "u_player", "u_mood", "u_cell", "u_grid", "u_fx", "u_lamp", "u_sky", "u_turn"]
        .map(|name| UniformDesc::new(name, UniformType::Float4));
    let meta = ShaderMeta {
        images: program.images.iter().map(|s| s.to_string()).collect(),
        uniforms: UniformBlockLayout { uniforms: uniforms.to_vec() },
    };
    let (vertex, fragment) = (source(program.vert, &program.define), source(program.frag, &program.define));
    ctx.new_shader(ShaderSource::Glsl { vertex: &vertex, fragment: &fragment }, meta)
        .unwrap_or_else(|e| panic!("shader failed to compile (OpenGL 3.3 is required): {e}"))
}

/// Atlas rows taken by the text faces; the ramps follow.
fn text_rows() -> usize {
    FONTS.len() * PER_FACE / COLUMNS
}

fn bake_atlas(ctx: &mut Context) -> TextureId {
    let (w, h) = (COLUMNS * CELL_W, (text_rows() + RAMPS.len()) * CELL_H);
    let mut pixels = vec![0u8; w * h * 4];
    let text = FONTS.iter().flat_map(|f| (32..=BLOCK).map(move |ch| (f, ch)));
    // Ramps are drawn in the first face, mono.
    let ramps = RAMPS.iter().flat_map(|r| r.iter().map(|&ch| (&FONTS[0], ch)));
    for (slot, (font, ch)) in text.chain(ramps).enumerate() {
        let (left, top) = (slot % COLUMNS * CELL_W, slot / COLUMNS * CELL_H);
        let mut put = |x: usize, y: usize, ink: u8| {
            pixels[((top + y) * w + left + x) * 4..][..4].fill(ink);
        };
        if ch == BLOCK {
            (0..CELL_W * CELL_H).for_each(|i| put(i % CELL_W, i / CELL_W, 255));
            continue;
        }
        let (x0, y0, width, ink) = font.raster(ch);
        for (i, &a) in ink.iter().enumerate() {
            put(x0 as usize + i % width, y0 as usize + i / width, a);
        }
    }
    let atlas = ctx.new_texture_from_data_and_format(
        &pixels,
        TextureParams {
            width: w as u32,
            height: h as u32,
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            allocate_mipmaps: true,
            ..Default::default()
        },
    );
    ctx.texture_generate_mipmaps(atlas);
    atlas
}

/// First atlas row of a letter picked by shape: just above the tallest ones. It is injected into the shaders, and into
/// those translated for macOS for good, so it is the engine's own font's; a given one is set to the same height.
fn ink_top() -> usize {
    (FONTS[0].bundled().raster(b'd').1 as usize).saturating_sub(2)
}

/// How much of each region (2 wide, 3 high, row by row from the top) a letter inks, 0..1 of the box.
fn ink(ch: u8) -> [f32; 6] {
    let (x0, y0, width, pixels) = FONTS[0].raster(ch);
    let mut sums = [0.0; 6];
    for (i, &a) in pixels.iter().enumerate() {
        let x = x0 as usize + i % width;
        let y = (y0 as usize + i / width).wrapping_sub(ink_top());
        if y < INK_ROWS {
            sums[x * 2 / CELL_W + y * 3 / INK_ROWS * 2] += a as f32 / 255.0;
        }
    }
    sums.map(|s| s / (CELL_W * INK_ROWS / 6) as f32)
}

/// For every way six regions can each be at level 0..3, up to four letters shaped like that,
/// as offsets from space. `letters.frag` mirrors the indexing.
fn shapes() -> Vec<u8> {
    let mut set: Vec<(u8, [f32; 6])> = (32..BLOCK).filter(|ch| !UNUSED.contains(ch)).map(|ch| (ch, ink(ch))).collect();
    // The densest letter stands for full in each region.
    let most: [f32; 6] = std::array::from_fn(|r| set.iter().map(|(_, c)| c[r]).fold(0.0, f32::max));
    set.iter_mut().for_each(|(_, c)| *c = std::array::from_fn(|r| c[r] / most[r].max(0.001)));
    let mut table = vec![0u8; SHAPES * SHAPES * 4];
    // Entry 0 stays blank.
    for (i, entry) in table.chunks_mut(4).enumerate().skip(1) {
        let want: [f32; 6] = std::array::from_fn(|r| (i >> (2 * r) & 3) as f32 / 3.0);
        let off = |c: &[f32; 6]| (0..6).map(|r| (c[r] - want[r]).powi(2)).sum::<f32>();
        let mut near: Vec<(f32, u8)> = set.iter().map(|(ch, c)| (off(c), ch - 32)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let fits = near.iter().take(4).take_while(|n| n.0 <= near[0].0 + 0.16).count();
        entry.iter_mut().enumerate().for_each(|(k, byte)| *byte = near[k % fits].1);
    }
    table
}

/// The probes' image: their layers side by side.
fn probe_size() -> UVec2 {
    uvec2((probes::SIDE * probes::LAYERS) as u32, probes::SIDE as u32)
}

/// An image of light made by `trace`, read texel by texel.
fn light_map(ctx: &mut Context, size: UVec2, pixels: &[u8]) -> TextureId {
    ctx.new_texture_from_data_and_format(
        pixels,
        TextureParams {
            width: size.x,
            height: size.y,
            min_filter: FilterMode::Nearest,
            mag_filter: FilterMode::Nearest,
            ..Default::default()
        },
    )
}

/// Rows of the target the glow is blurred on.
const BLOOM_ROWS: f32 = 180.0;

/// The full-size picture, and the two small targets its glow goes back and forth between.
struct Post {
    scene: RenderPass,
    glow: [RenderPass; 2],
    size: Vec2,
    bright: Bindings,
    /// Across, then down.
    blur: [Bindings; 2],
    compose: Bindings,
}

/// Boughs and fronds right against the window, in window pixels. They hang from its edges and slide
/// along them faster than the wood does, and never reach far enough in to hide the middle third.
fn foreground(camera: &Camera, time: f32) -> Vec<Glyph> {
    let screen = camera.screen;
    let slide = camera.origin() * 1.35;
    let mut rng = Rng::new(7);
    let mut out = Vec::new();
    // Per edge: the way inward, the way along, the edge's length and how far in it may reach.
    let edges = [
        (vec2(0.0, screen.y), vec2(0.0, -1.0), Vec2::X, screen.x, screen.y * 0.17),
        (Vec2::ZERO, vec2(0.0, 1.0), Vec2::X, screen.x, screen.y * 0.15),
        (Vec2::ZERO, vec2(1.0, 0.0), Vec2::Y, screen.y, screen.x * 0.12),
        (vec2(screen.x, 0.0), vec2(-1.0, 0.0), Vec2::Y, screen.y, screen.x * 0.12),
    ];
    for (corner, inward, along, length, depth) in edges {
        let span = length * 1.5;
        let count = (span / (screen.y * 0.42)).ceil() as usize;
        for i in 0..count {
            let at = (i as f32 + rng.range(0.0, 0.7)) / count as f32 * span;
            let at = (at - slide.dot(along)).rem_euclid(span) - length * 0.25;
            let root = corner + along * at - inward * depth * 0.15;
            let reach = depth * rng.range(0.55, 1.15);
            let lean = rng.range(-0.9, 0.9);
            let sway = (time * 0.6 + at * 0.01).sin() * screen.y * 0.006;
            for twig in 0..9 {
                let t = twig as f32 / 9.0;
                let spine = root + (inward + along * lean * t) * reach * t + along * sway * t;
                for side in [-1.0f32, 1.0] {
                    let long = (1.0 - t * 0.7) * reach * 0.55;
                    let dir = (along * side + inward * 0.55).normalize();
                    for k in 0..5 {
                        let p = spine + dir * long * (k as f32 + rng.unit()) / 5.0;
                        let shade = rng.range(0.4, 1.0) + if k == 4 { 0.7 } else { 0.0 };
                        out.push(Glyph {
                            // Nearer than any scenery.
                            pos: p.extend(-0.4),
                            color: Vec3::new(0.012, 0.032, 0.036) * shade,
                            ch: rng.pick(b"WM%&#*Y") as f32,
                            size: screen.y * 0.042 * (1.15 - t * 0.6),
                            angle: dir.to_angle() - std::f32::consts::FRAC_PI_2 + rng.range(-0.5, 0.5),
                            sway: 0.0,
                        });
                    }
                }
            }
        }
    }
    out
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    pub fn new() -> Self {
        #[cfg(target_os = "macos")]
        let mut ctx = Context::new();
        #[cfg(not(target_os = "macos"))]
        let mut ctx = window::new_rendering_backend();
        let atlas = bake_atlas(&mut ctx);
        let lantern =
            light_map(&mut ctx, trace::LANTERN_SIZE, &vec![255; trace::LANTERN_SIZE.element_product() as usize * 4]);
        // Until a wood is loaded, open sky.
        let moon = light_map(&mut ctx, UVec2::ONE, &[0; 4]);
        let probes = light_map(&mut ctx, probe_size(), &vec![0; probe_size().element_product() as usize * 4]);
        let fog = ctx.new_texture_from_data_and_format(
            &vec![0; fog::SIDE * fog::SIDE * 4],
            TextureParams {
                width: fog::SIDE as u32,
                height: fog::SIDE as u32,
                wrap: TextureWrap::Repeat,
                min_filter: FilterMode::Linear,
                mag_filter: FilterMode::Linear,
                ..Default::default()
            },
        );
        let corners = [vec2(-0.5, 0.0), vec2(0.5, 0.0), vec2(0.5, 1.0), vec2(-0.5, 1.0)];
        let quad = ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&corners));
        let quad_indices = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&[0u32, 1, 2, 0, 2, 3]),
        );

        let depth = PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() };
        let blend = Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        ));

        let solid_shader = shader(&mut ctx, "solid");
        let solid = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("pos", VertexFormat::Float3),
                VertexAttribute::new("normal", VertexFormat::Float3),
                VertexAttribute::new("color", VertexFormat::Float4),
            ],
            solid_shader,
            depth,
        );
        let cells_shader = shader(&mut ctx, "cells");
        let cells = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[VertexAttribute::new("corner", VertexFormat::Float2)],
            cells_shader,
            depth,
        );
        let letters_shader = shader(&mut ctx, "letters");
        let letters = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[VertexAttribute::new("corner", VertexFormat::Float2)],
            letters_shader,
            depth,
        );
        // What is mirrored lets the water through and leaves its glow alone. (Without `depth_write` miniquad
        // tests no depth either, and they would lie on land.)
        let mirror = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[VertexAttribute::new("corner", VertexFormat::Float2)],
            letters_shader,
            PipelineParams {
                color_blend: blend,
                alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
                ..depth
            },
        );
        let shapes = ctx.new_texture_from_data_and_format(
            &shapes(),
            TextureParams {
                width: SHAPES as u32,
                height: SHAPES as u32,
                min_filter: FilterMode::Nearest,
                mag_filter: FilterMode::Nearest,
                ..Default::default()
            },
        );
        let mut bloom_pipeline = |name: &str| {
            let id = shader(&mut ctx, name);
            ctx.new_pipeline(
                &[BufferLayout::default()],
                &[VertexAttribute::new("corner", VertexFormat::Float2)],
                id,
                PipelineParams::default(),
            )
        };
        let bright = bloom_pipeline("bright");
        let blur = bloom_pipeline("blur");
        let compose = bloom_pipeline("compose");
        let mut glyph_pipeline = |name: &str, params: PipelineParams| {
            let id = shader(&mut ctx, name);
            ctx.new_pipeline(
                &[BufferLayout::default(), BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() }],
                &[
                    VertexAttribute::with_buffer("corner", VertexFormat::Float2, 0),
                    VertexAttribute::with_buffer("pos", VertexFormat::Float3, 1),
                    VertexAttribute::with_buffer("color", VertexFormat::Float3, 1),
                    VertexAttribute::with_buffer("style", VertexFormat::Float4, 1),
                ],
                id,
                params,
            )
        };
        // Grass and boughs take the glow mark out of what they cover, and have none of their own.
        let unmarked = Some(BlendState::new(
            Equation::Add,
            BlendFactor::Zero,
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        ));
        let glyph = glyph_pipeline("glyph", PipelineParams { color_blend: blend, alpha_blend: unmarked, ..depth });
        // Characters on water add their light, and mark in the alpha how much of it glows.
        let over =
            Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha)));
        let water = glyph_pipeline(
            "floating",
            PipelineParams {
                depth_test: Comparison::LessOrEqual,
                color_blend: over,
                alpha_blend: over,
                ..Default::default()
            },
        );
        let ui = glyph_pipeline("ui", PipelineParams { color_blend: blend, ..Default::default() });
        // Window pixels like the UI, but depth-tested: something held up close still covers the foreground.
        let fore = glyph_pipeline("ui", PipelineParams { color_blend: blend, alpha_blend: unmarked, ..depth });

        Self {
            look: Look::default(),
            ctx,
            solid,
            cells,
            letters,
            mirror,
            shapes,
            glyph,
            water,
            ui,
            fore,
            atlas,
            tracer: Tracer::new(),
            lantern,
            moon,
            probes,
            fog,
            quad,
            quad_indices,
            chunks: Vec::new(),
            bright,
            blur,
            compose,
            grids: None,
        }
    }

    fn bind_solids(&mut self, batch: &Batch, usage: BufferUsage) -> Bindings {
        Bindings {
            vertex_buffers: vec![self.ctx.new_buffer(
                BufferType::VertexBuffer,
                usage,
                BufferSource::slice::<Vertex>(&batch.vertices),
            )],
            index_buffer: self.ctx.new_buffer(BufferType::IndexBuffer, usage, BufferSource::slice(&batch.indices)),
            images: vec![self.lantern, self.moon, self.probes, self.fog],
        }
    }

    fn bind_glyphs(&mut self, glyphs: &[Glyph], usage: BufferUsage) -> Bindings {
        let instances = self.ctx.new_buffer(BufferType::VertexBuffer, usage, BufferSource::slice(glyphs));
        Bindings {
            vertex_buffers: vec![self.quad, instances],
            index_buffer: self.quad_indices,
            images: vec![self.atlas, self.lantern, self.moon, self.probes, self.fog],
        }
    }

    /// Uploads the static world: one batch per square of ground, each with its centre.
    pub fn load_world(&mut self, chunks: &[(Vec2, Batch)]) {
        for old in std::mem::take(&mut self.chunks) {
            // Not the glyphs' first buffer: that quad is shared.
            let loose = [&old.glyphs, &old.reeds, &old.water].map(|b| b.vertex_buffers[1]);
            for buffer in [old.solids.vertex_buffers[0], old.solids.index_buffer].into_iter().chain(loose) {
                self.ctx.delete_buffer(buffer);
            }
        }
        // Waited for first: `Light::new` traces too, on the same threads.
        let work = self.tracer.work();
        work.load(Light::new(chunks));
        self.ctx.delete_texture(self.moon);
        self.moon = light_map(&mut self.ctx, work.light.size, &work.light.moon);
        let damp = |g: &&Glyph| work.light.damp(g.pos.truncate()) > EDGE;
        let reeds: Vec<Vec<Glyph>> =
            chunks.iter().map(|(_, b)| b.glyphs.iter().filter(damp).copied().collect()).collect();
        self.chunks = chunks
            .iter()
            .zip(&reeds)
            .map(|((centre, batch), reeds)| Chunk {
                centre: *centre,
                radius: batch.vertices.iter().map(|v| v.pos.truncate().distance(*centre)).fold(0.0, f32::max),
                solids: self.bind_solids(batch, BufferUsage::Immutable),
                indices: batch.indices.len() as i32,
                glyphs: self.bind_glyphs(&batch.glyphs, BufferUsage::Immutable),
                glyph_count: batch.glyphs.len() as i32,
                reeds: self.bind_glyphs(reeds, BufferUsage::Immutable),
                reed_count: reeds.len() as i32,
                water: self.bind_glyphs(&batch.water, BufferUsage::Immutable),
                water_count: batch.water.len() as i32,
                shown: 1.0,
                fine: any_fine(batch),
            })
            .collect();
    }

    /// How much of a square of the last `load_world` is drawn: 1 all of it (as loaded), 0 none. Its solids
    /// dissolve and its glyphs shrink, but light is still traced from the whole world. An index out of range is ignored.
    pub fn fade(&mut self, chunk: usize, shown: f32) {
        let Some(chunk) = self.chunks.get_mut(chunk) else { return };
        chunk.shown = held_shown(shown);
    }

    fn grid(&mut self, screen: Vec2, cell: Vec2, texels: Vec2, filter: FilterMode) -> Grid {
        // One spare cell each way, since the grid scrolls by less than a cell.
        let size = (screen / cell).ceil() + 1.0;
        let params = TextureParams {
            width: (size.x * texels.x) as u32,
            height: (size.y * texels.y) as u32,
            min_filter: filter,
            mag_filter: filter,
            ..Default::default()
        };
        let color = self.ctx.new_render_texture(params);
        let depth = self.ctx.new_render_texture(TextureParams { format: TextureFormat::Depth32, ..params });
        Grid {
            pass: self.ctx.new_render_pass(color, Some(depth)),
            cell,
            pixels: size * cell,
            bindings: Bindings {
                vertex_buffers: vec![self.quad],
                index_buffer: self.quad_indices,
                images: vec![self.atlas, color, depth],
            },
        }
    }

    /// A colour image to draw into and then sample.
    fn target(&mut self, size: Vec2, format: TextureFormat) -> TextureId {
        self.ctx.new_render_texture(TextureParams {
            width: size.x as u32,
            height: size.y as u32,
            format,
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        })
    }

    fn post(&mut self, screen: Vec2) -> Post {
        let size = vec2((screen.x * BLOOM_ROWS / screen.y).round(), BLOOM_ROWS);
        let color = self.target(screen, TextureFormat::RGBA8);
        let depth = self.target(screen, TextureFormat::Depth32);
        let glow = [(); 2].map(|()| self.target(size, TextureFormat::RGBA16F));
        let bindings = |images: Vec<TextureId>| Bindings {
            vertex_buffers: vec![self.quad],
            index_buffer: self.quad_indices,
            images,
        };
        Post {
            bright: bindings(vec![color]),
            blur: glow.map(|g| bindings(vec![g])),
            compose: bindings(vec![color, glow[0]]),
            scene: self.ctx.new_render_pass(color, Some(depth)),
            glow: glow.map(|g| self.ctx.new_render_pass(g, None)),
            size,
        }
    }

    /// Puts what was last traced on the GPU.
    fn upload(&mut self) {
        let work = self.tracer.work();
        let Some(frame) = work.frame else { return };
        if frame.lamp.1 > 0.0 {
            self.ctx.texture_update(self.lantern, &work.light.lantern);
            self.ctx.texture_update(self.fog, &work.mist.texels);
        }
        self.ctx.texture_update(self.probes, work.light.probe_texels());
        for ((first, size), texels) in &work.patches {
            let [x, y, w, h] = [first.x, first.y, size.x, size.y].map(|n| n as i32);
            self.ctx.texture_update_part(self.moon, x, y, w, h, texels);
        }
    }

    /// Hands a frame and the figures in it to the tracer.
    fn aim(&mut self, frame: Frame, actors: &Batch) {
        let furry: usize = actors.shadowless.iter().map(|r| r.len()).sum();
        let few = (actors.indices.len() - furry) / 3 <= FIGURE_TRIANGLES;
        let work = self.tracer.work();
        work.frame = Some(frame);
        work.figures = if few { trace::solids(actors) } else { Vec::new() };
    }

    pub fn draw(&mut self, scene: &Scene, layers: &Layers) {
        let Layers { actors, still, close, ui } = layers;
        let look = self.look;
        // Anti-aliasing draws everything but the words at twice the size; `compose` averages it down.
        // shortcut: `bright` takes four taps each way, so above 720 high it now skips pixels; add taps if small glows shimmer.
        let scale = if look.antialias { 2.0 } else { 1.0 };
        let window = scene.camera.screen;
        let camera = Camera { screen: window * scale, ..scene.camera };
        let screen = camera.screen;
        let grain = held(look.grain);
        let (wash, stroke) = held_look(look.wash, look.stroke);
        let broad = held_world(grain, look.world_grain);
        let sized = (screen, vec2(grain, broad));
        if self.grids.as_ref().is_none_or(|(size, ..)| *size != sized) {
            if let Some((_, old, post)) = self.grids.take() {
                for pass in old.map(|g| g.pass).into_iter().chain(post.glow).chain([post.scene]) {
                    self.ctx.delete_render_pass(pass);
                }
            }
            let world_cell = cell_size(WORLD_CELL, screen.y, scale, broad);
            let letter_cell = cell_size(LETTER_CELL, screen.y, scale, grain);
            let world = self.grid(screen, world_cell, Vec2::ONE, FilterMode::Nearest);
            let [actor, still, near, mirror, upside] = [(); 5].map(|()| {
                let mut grid = self.grid(screen, letter_cell, LETTER_TEXELS, FilterMode::Linear);
                grid.bindings.images.insert(2, self.shapes);
                grid.bindings.images.push(world.bindings.images[1]);
                grid
            });
            let post = self.post(screen);
            self.grids = Some((sized, [world, actor, still, near, mirror, upside], post));
        }

        // The light on screen is what was traced since the last frame, unless that no longer fits.
        let now = Frame {
            lamp: scene.lantern,
            colour: LAMP * look.lamp_tint,
            centre: scene.camera.target.truncate(),
            time: scene.time,
            cut: scene.cut,
            turn: scene.camera.turn,
        };
        self.upload();
        if !self.tracer.work().frame.is_some_and(|traced| traced.fits(&now)) {
            self.aim(now, actors);
            self.tracer.work().forget();
            self.tracer.work().run();
            self.upload();
        }
        // Shade by the lamp and centre the maps were traced for, so that they always agree.
        let traced = self.tracer.work().frame.unwrap_or(now);
        let (lantern, radius) = traced.lamp;

        // Scaled after snapping, so that characters keep their place whether anti-aliased or not.
        let origin = scene.camera.origin() * scale;
        let frame = Uniforms {
            view: [origin.x, origin.y, screen.x, screen.y],
            light: lantern.extend(radius).to_array(),
            player: scene.player.extend(camera.pixels_per_unit()).to_array(),
            mood: [
                scene.time,
                scene.moonlight,
                scene.dread,
                scene.camera.target.truncate().dot(scene.camera.away()) * 0.866,
            ],
            fx: [scene.memory, scene.cut_away, traced.centre.x, traced.centre.y],
            lamp: look.lamp_tint.extend(look.fog).to_array(),
            sky: look.sky_tint.extend(look.bloom).to_array(),
            turn: [scene.camera.turn.cos(), scene.camera.turn.sin(), 0.0, wash],
            // Read by the loose glyphs; 0 is the usual width.
            cell: [if stroke < 1.0 { stroke } else { 0.0 }, 0.0, 0.0, 0.0],
            ..Default::default()
        };
        let actor_solids = self.bind_solids(actors, BufferUsage::Stream);
        let actor_glyphs = self.bind_glyphs(&actors.glyphs, BufferUsage::Stream);
        let still_solids = self.bind_solids(still, BufferUsage::Stream);
        let still_glyphs = self.bind_glyphs(&still.glyphs, BufferUsage::Stream);
        let close_solids = self.bind_solids(close, BufferUsage::Stream);
        let framed = look.boughs && scene.cut_away > 0.0;
        let over = if framed { foreground(&camera, scene.time) } else { Vec::new() };
        let over_glyphs = self.bind_glyphs(&over, BufferUsage::Stream);
        let ui_glyphs = self.bind_glyphs(&ui.glyphs, BufferUsage::Stream);

        let ctx = &mut self.ctx;
        let (_, grids, post) = self.grids.as_ref().unwrap();
        let visible: Vec<&Chunk> = self.chunks.iter().filter(|c| scene.camera.sees(c.centre, c.radius)).collect();
        // What stands up mirrors downwards, so its image reaches the window from above it.
        let up = scene.camera.away() * 2.0 * TALL;
        let mirrored: Vec<&Chunk> = self.chunks.iter().filter(|c| scene.camera.sees(c.centre - up, c.radius)).collect();
        // Snapping the grid to whole cells pins characters to the world instead of the window. The actor
        // grid is pinned to the player instead, so he is sampled the same way wherever he walks.
        let exact = camera.exact_origin();
        let him = camera.world_pixels(scene.player);
        let pins = [Vec2::ZERO, him, Vec2::ZERO, Vec2::ZERO, him, Vec2::ZERO];
        // Per grid: its pin, the whole cells from there to its corner, and the sub-cell scroll.
        let snapped: [(Vec2, Vec2, Vec2); 6] = std::array::from_fn(|i| {
            // Close-ups are pinned to the window: nothing under them scrolls.
            if i == 3 {
                return (exact, Vec2::ZERO, Vec2::ZERO);
            }
            let (cell, pin) = (grids[i].cell, pins[i]);
            let o = if pin == him { exact } else { origin };
            let first = ((o - pin) / cell).floor();
            let corner = pin + first * cell;
            // To a whole window pixel.
            (corner, first, ((o - corner) / scale).round() * scale)
        });

        // In the order they are laid down. Things are mirrored only while there is water in view.
        let wet = visible.iter().any(|c| c.water_count > 0);
        let used = [0, 5, 4, 1, 2, 3].into_iter().filter(|i| match i {
            3 => !close.indices.is_empty(),
            4 | 5 => wet,
            _ => true,
        });
        let layer = |i: usize| [0.0, 1.0, 1.0, 1.0, 2.0, 3.0][i];
        for i in used.clone() {
            let (grid, (corner, first, _)) = (&grids[i], snapped[i]);
            ctx.begin_pass(Some(grid.pass), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
            ctx.apply_pipeline(&self.solid);
            let texels = if i > 0 { LETTER_TEXELS } else { Vec2::ONE };
            // `kind` 2 marks the world's finely lettered solids.
            let mut draw = |bindings: &Bindings, count: i32, shown: f32, kind: f32| {
                ctx.apply_bindings(bindings);
                ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                    view: [corner.x, corner.y, grid.pixels.x, grid.pixels.y],
                    // Thinned contact shadows are pinned texel by texel.
                    grid: [first.x * texels.x, first.y * texels.y, layer(i), kind],
                    turn: faded(frame.turn, shown),
                    ..frame
                }));
                ctx.draw(0, count, 1);
            };
            match i {
                0 => visible.iter().for_each(|c| draw(&c.solids, c.indices, c.shown, 0.0)),
                1 | 4 => draw(&actor_solids, actors.indices.len() as i32, 1.0, 0.0),
                5 => mirrored.iter().for_each(|c| draw(&c.solids, c.indices, c.shown, 0.0)),
                2 => {
                    draw(&still_solids, still.indices.len() as i32, 1.0, 0.0);
                    // What the world asks to have written finely goes onto the same small grid.
                    visible.iter().filter(|c| c.fine).for_each(|c| draw(&c.solids, c.indices, c.shown, 2.0));
                }
                _ => draw(&close_solids, close.indices.len() as i32, 1.0, 0.0),
            }
            ctx.end_render_pass();
        }

        ctx.begin_pass(Some(post.scene), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
        ctx.apply_pipeline(&self.cells);
        for i in used {
            let (grid, (_, first, scroll)) = (&grids[i], snapped[i]);
            if i == 4 {
                ctx.apply_pipeline(&self.glyph);
                for c in &visible {
                    ctx.apply_bindings(&c.reeds);
                    let turn = faded(frame.turn, c.shown);
                    ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                        grid: [0.0, 0.0, layer(5), 0.0],
                        turn,
                        ..frame
                    }));
                    ctx.draw(0, 6, c.reed_count);
                }
            }
            if i > 3 {
                ctx.apply_pipeline(&self.mirror);
            }
            // Right after the world, so that whoever wades, and whatever is shown close up, lies over it.
            if i == 1 {
                ctx.apply_pipeline(&self.water);
                // On GL miniquad tests depth only for what writes it, and these must not hide each other.
                #[cfg(not(target_os = "macos"))]
                unsafe {
                    gl::glEnable(gl::GL_DEPTH_TEST);
                    gl::glDepthFunc(gl::GL_LEQUAL);
                    gl::glDepthMask(0);
                }
                for c in &visible {
                    ctx.apply_bindings(&c.water);
                    ctx.apply_uniforms(UniformsSource::table(&Uniforms { turn: faded(frame.turn, c.shown), ..frame }));
                    ctx.draw(0, 6, c.water_count);
                }
                #[cfg(not(target_os = "macos"))]
                unsafe {
                    gl::glDepthMask(1)
                };
                ctx.apply_pipeline(&self.letters);
            }
            ctx.apply_bindings(&grid.bindings);
            ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                // `on_water()` in `letters.frag` finds the world's cell from the scale and the window's height,
                // which the world's grain stretches as `cell_size` does.
                view: [origin.x, origin.y, scale, window.y * broad],
                cell: [grid.cell.x, grid.cell.y, scroll.x, scroll.y],
                grid: [first.x, first.y, layer(i), (i == 3) as u8 as f32],
                ..frame
            }));
            ctx.draw(0, 6, 1);
        }
        ctx.apply_pipeline(&self.glyph);
        let moving = [(&actor_glyphs, actors.glyphs.len() as i32), (&still_glyphs, still.glyphs.len() as i32)];
        let moving = moving.map(|(bindings, count)| (bindings, count, 1.0));
        for (bindings, count, shown) in visible.iter().map(|c| (&c.glyphs, c.glyph_count, c.shown)).chain(moving) {
            ctx.apply_bindings(bindings);
            ctx.apply_uniforms(UniformsSource::table(&Uniforms { turn: faded(frame.turn, shown), ..frame }));
            ctx.draw(0, 6, count);
        }
        ctx.apply_pipeline(&self.fore);
        ctx.apply_bindings(&over_glyphs);
        ctx.apply_uniforms(UniformsSource::table(&frame));
        ctx.draw(0, 6, over.len() as i32);
        ctx.end_render_pass();

        let steps = [vec2(1.0 / post.size.x, 0.0), vec2(0.0, 1.0 / post.size.y)];
        let stages = [
            (post.glow[0], &self.bright, &post.bright, Vec2::ZERO),
            (post.glow[1], &self.blur, &post.blur[0], steps[0]),
            (post.glow[0], &self.blur, &post.blur[1], steps[1]),
        ];
        for (pass, pipeline, bindings, step) in stages {
            ctx.begin_pass(Some(pass), PassAction::Nothing);
            ctx.apply_pipeline(pipeline);
            ctx.apply_bindings(bindings);
            ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                view: [0.0, 0.0, post.size.x, post.size.y],
                cell: [step.x, step.y, 0.0, 0.0],
                ..frame
            }));
            ctx.draw(0, 6, 1);
            ctx.end_render_pass();
        }

        // Words, bars and papers go on after, clean of any glow, in the window's own pixels.
        let plain = Uniforms { view: [0.0, 0.0, window.x, window.y], ..frame };
        ctx.begin_default_pass(PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        ctx.apply_pipeline(&self.compose);
        ctx.apply_bindings(&post.compose);
        let (cell, grid) = look.slice.uniforms();
        ctx.apply_uniforms(UniformsSource::table(&Uniforms { cell, grid, ..plain }));
        ctx.draw(0, 6, 1);
        ctx.apply_pipeline(&self.ui);
        ctx.apply_bindings(&ui_glyphs);
        ctx.apply_uniforms(UniformsSource::table(&plain));
        ctx.draw(0, 6, ui.glyphs.len() as i32);
        ctx.end_render_pass();
        ctx.commit_frame();

        for buffer in [
            actor_solids.vertex_buffers[0],
            actor_solids.index_buffer,
            actor_glyphs.vertex_buffers[1],
            still_solids.vertex_buffers[0],
            still_solids.index_buffer,
            still_glyphs.vertex_buffers[1],
            close_solids.vertex_buffers[0],
            close_solids.index_buffer,
            over_glyphs.vertex_buffers[1],
            ui_glyphs.vertex_buffers[1],
        ] {
            ctx.delete_buffer(buffer);
        }
        // Traced while this frame waits for the screen, and used in the next.
        self.aim(now, actors);
        self.tracer.start();
    }

    /// Reads back the frame just drawn as top-down RGB rows.
    pub fn screenshot(&mut self, width: usize, height: usize) -> Vec<u8> {
        let mut pixels = vec![0u8; width * height * 4];
        #[cfg(target_os = "macos")]
        self.ctx.read_pixels(&mut pixels);
        #[cfg(not(target_os = "macos"))]
        unsafe {
            gl::glReadPixels(
                0,
                0,
                width as i32,
                height as i32,
                gl::GL_RGBA,
                gl::GL_UNSIGNED_BYTE,
                pixels.as_mut_ptr().cast(),
            );
        }
        pixels.chunks(width * 4).rev().flat_map(|row| row.chunks(4).flat_map(|p| [p[0], p[1], p[2]])).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each stage as the translator takes it, with its name: the images numbered as they are bound.
    fn for_metal() -> Vec<(String, String)> {
        let stage = |p: &Program, kind: &str, body: &str| {
            let mut glsl = source(body, &p.define).replacen("#version 330", "#version 450", 1);
            for (i, image) in p.images.iter().enumerate() {
                let plain = format!("uniform sampler2D {image};");
                glsl = glsl.replace(&plain, &format!("layout(binding = {i}) {plain}"));
            }
            (format!("{}.{kind}", p.name), glsl)
        };
        programs().iter().flat_map(|p| [stage(p, "vert", p.vert), stage(p, "frag", p.frag)]).collect()
    }

    /// FNV-1a.
    fn mark(glsl: &str) -> String {
        format!("{:016x}", glsl.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)))
    }

    #[test]
    fn what_is_faded_is_held_between_none_and_all() {
        assert_eq!([-1.0, 0.25, 7.0, f32::NAN].map(held_shown), [0.0, 0.25, 1.0, 1.0]);
        assert_eq!(faded([1.0, 0.0, 0.0, 0.0], 0.25), [1.0, 0.0, 0.75, 0.0]);
    }

    #[test]
    fn wash_and_stroke_are_held_and_none_changes_the_usual() {
        let look = Look::default();
        assert_eq!(held_look(look.wash, look.stroke), (0.0, 1.0));
        assert_eq!(held_look(f32::NAN, f32::NAN), (0.0, 1.0));
        assert_eq!(held_look(9.0, -1.0), (1.0, STROKE.0));
        let mut b = Batch::default();
        b.block(glam::Vec3::ZERO, glam::Vec3::ONE, 0.0, glam::Vec3::ONE, crate::mesh::Material::Wood);
        assert!(!any_fine(&b));
        b.fine = true;
        b.block(glam::Vec3::ZERO, glam::Vec3::ONE, 0.0, glam::Vec3::ONE, crate::mesh::Material::Wood);
        assert!(any_fine(&b));
        assert_eq!(held_world(1.0, 1.0), 1.0);
        assert_eq!(held_world(0.6, f32::NAN), 0.6);
        assert_eq!(held_world(0.6, 9.0), GRAIN.1);
    }

    #[test]
    fn a_finer_grain_writes_smaller_characters_and_none_changes_the_usual() {
        assert_eq!(cell_size(WORLD_CELL, 2160.0, 2.0, held(Look::default().grain)), vec2(18.0, 30.0));
        assert_eq!(cell_size(WORLD_CELL, 2160.0, 2.0, 0.5), vec2(10.0, 16.0));
        assert_eq!((held(0.0), held(99.0), held(f32::NAN)), (0.5, 2.0, 1.0));
    }

    #[test]
    fn shaders_for_metal_are_up_to_date() {
        for (name, glsl) in for_metal() {
            let (made_from, text) = translated(&name);
            assert_eq!(made_from, mark(&glsl), "{name} has changed: run `cargo test translate_shaders -- --ignored`");
            // Bindings go by number: uniforms first, images as listed.
            assert!(!text.contains("[[buffer(1)]]") && !text.contains("[[texture(5)]]"));
        }
    }

    #[test]
    #[ignore = "writes shaders/translated.metal, with podman"]
    fn translate_shaders() {
        let dir = std::env::temp_dir().join("glyphlight-shaders");
        std::fs::create_dir_all(&dir).unwrap();
        let stages = for_metal();
        stages.iter().for_each(|(name, glsl)| std::fs::write(dir.join(name), glsl).unwrap());
        // Upside down and with depth from 0 to 1, see `metal.rs`. The uniforms get a set of their own, so that they
        // are buffer 0 whatever number the images have.
        let script = "apt-get update -qq && apt-get install -y -qq --no-install-recommends glslang-tools spirv-cross
            cd /shaders && for f in *.vert *.frag; do
                glslang -V -R --aml --sdub Uniforms 1 0 --amb $f -o /tmp/$f.spv
                spirv-cross /tmp/$f.spv --msl --msl-version 20200 --msl-decoration-binding --flip-vert-y \\
                    --fixup-clipspace --output $f.metal
            done";
        let done = std::process::Command::new("podman")
            .args(["run", "--rm", "--security-opt", "label=disable", "-v", &format!("{}:/shaders", dir.display())])
            .args(["docker.io/library/debian:13", "sh", "-ec", script])
            .status();
        assert!(done.expect("podman is needed").success());
        let all: String = stages
            .iter()
            .map(|(name, glsl)| {
                let text = std::fs::read_to_string(dir.join(format!("{name}.metal"))).unwrap();
                format!("//@ {name} {}\n{text}", mark(glsl))
            })
            .collect();
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders/translated.metal"), all).unwrap();
    }

    #[test]
    fn a_slice_shifts_whole_pixels_along_its_line_or_not_at_all() {
        let cut = Slice { at: vec2(10.0, 20.0), angle: 0.0, apart: 9.0 };
        assert_eq!(cut.uniforms(), ([5.0, 0.0, 0.0, 0.0], [-0.0, 1.0, 20.0, 0.0]));
        for none in [0.0, -4.0, f32::NAN, f32::INFINITY] {
            assert_eq!(Slice { apart: none, ..cut }.uniforms(), Default::default(), "{none}");
        }
        assert_eq!(Slice { angle: f32::NAN, ..cut }.uniforms(), Default::default());
    }

    #[test]
    fn shaped_letters_are_picked_by_where_their_ink_is() {
        let table = shapes();
        // The four letters offered for regions at levels `s`.
        let pick = |s: [usize; 6]| {
            let i = (0..6).map(|r| s[r] << (2 * r)).sum::<usize>();
            table[i * 4..][..4].to_vec()
        };
        let side = |letters: &[u8], regions: [usize; 3]| {
            letters.iter().map(|&l| regions.iter().map(|&r| ink(l + 32)[r]).sum::<f32>()).sum::<f32>()
        };
        assert_eq!(pick([0; 6]), [0; 4]);
        let left = pick([3, 0, 3, 0, 3, 0]);
        assert!(side(&left, [0, 2, 4]) > side(&left, [1, 3, 5]));
        let top = pick([3, 3, 0, 0, 0, 0]);
        assert!(ink(top[0] + 32)[..2].iter().sum::<f32>() > ink(top[0] + 32)[4..].iter().sum::<f32>());
        let mut full = pick([3; 6]);
        full.dedup();
        assert!(full.len() >= 3);
        // The cut-down box must not clip any letter it may offer.
        for ch in (33..BLOCK).filter(|ch| !UNUSED.contains(ch)) {
            let (_, top, width, pixels) = FONTS[0].raster(ch);
            let end = top as usize + pixels.len() / width;
            assert!(top as usize >= ink_top() && end <= ink_top() + INK_ROWS, "{} is clipped", ch as char);
        }
    }
}
