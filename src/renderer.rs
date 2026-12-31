//! Draws a frame in layers: solids shaded into a character grid; figures, still things and anything
//! shown close up in finer characters picked by shape; then free-standing glyphs. All share one
//! depth buffer.
use super::camera::{Camera, TALL};
use super::fog;
use super::glow;
use super::gpu::{self, Floats, Gpu};
use super::hair::{self, Kind, Strand};
use super::lamps;
pub use super::lamps::{FARTHEST as LAMP_REACH, MOST as LAMPS};
#[cfg(any(test, not(target_os = "macos")))]
use super::mesh::Material;
use super::mesh::{Batch, FINE, Glyph, Layers, Model, Vertex};
#[cfg(any(test, not(target_os = "macos")))]
use super::mesh::{PARTS, SPRIG};
// These take the place of miniquad's.
#[cfg(target_os = "macos")]
use super::metal::{
    Bindings, BlendState, BufferId, BufferSource, Context, Pipeline, PipelineParams, RenderPass, ShaderId, TextureId,
    UniformsSource,
};
use super::particles::Met;
use super::plants::{Bent, TREADS};
use super::probes;
use super::profile::{Part as Side, Profile, STAGES, Stage};
use super::rand::Rng;
use super::ripples::{self, Rings};
#[cfg(any(test, not(target_os = "macos")))]
use super::shade;
use super::sheet::Lantern;
#[cfg(any(test, not(target_os = "macos")))]
use super::sheet::Sheet;
use super::text::{BLOCK, CELL_H, CELL_W, FONTS, PER_FACE};
use super::trace::{self, Light, Part};
use super::tracer::{Frame, LATE, Tracer};
use super::weather;
pub use super::weather::{Puddles, Underfoot};
use glam::{IVec2, UVec2, Vec2, Vec3, Vec4, uvec2, vec2, vec3};
use miniquad::*;
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use std::time::Instant;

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
    // Glow, and Bone which is written as it is.
    b"  .:-=+*oxsO0#%@",
    b" ..,,-::;;==++xx",
];
/// Atlas layout: ASCII 32..128 once per face, then one row per ramp. `glyph.vert` mirrors this.
const COLUMNS: usize = 16;
/// Colour and strength of the lantern's light.
const LAMP: Vec3 = Vec3::new(2.3, 1.38, 0.6);
/// Figures of more triangles than this throw no shadows.
/// shortcut: their tree is rebuilt every frame, keep it between frames if a still crowd needs shadows.
const FIGURE_TRIANGLES: usize = 200_000;
/// How many runs of `b`'s hair may throw a shadow so that what does is no more than `most` triangles, where all of it
/// would be `all`, and what is then left: heads of hair go without first, the last first.
fn hair_that_fits(b: &Batch, all: usize, most: usize) -> (usize, usize) {
    let (mut kept, mut left) = (b.hair.len(), all);
    while kept > 0 && left > most {
        kept -= 1;
        left = left.saturating_sub(b.hair[kept].len() / 3);
    }
    (kept, left)
}

/// A roof no higher than this keeps the rain off, for `Renderer::underfoot`.
const COVER: f32 = 60.0;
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

/// A light of its own besides the lantern, see `Renderer::lamps`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lamp {
    pub at: Vec3,
    /// How far it reaches, at most `LAMP_REACH`. 0 is out.
    pub radius: f32,
    /// What a surface right at it gets: the lantern's is (2.3, 1.38, 0.6). Held within 0 and 16.
    pub color: Vec3,
}

/// A hole looked through into a hall or under rock: what stands above `height` over the ground within `radius` of
/// `at` dissolves. It still casts its shadow and stops the rain.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Open {
    pub at: Vec2,
    pub radius: f32,
    pub height: f32,
    /// How far it is open, 0 to 1.
    pub amount: f32,
}

impl Open {
    fn held(self) -> Self {
        if !self.at.is_finite() {
            return Self::default();
        }
        Self {
            at: self.at,
            radius: held_amount(self.radius, 1000.0, 0.0),
            height: held_amount(self.height, 1000.0, 0.0),
            amount: held_amount(self.amount, 1.0, 0.0),
        }
    }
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
    /// How figures are written and lit, apart from the world.
    pub figures: Figures,
    /// Width of the strokes of the loose glyphs that bend in the wind, as a share of the usual: thinner grass of the
    /// same height. Held within 0.25 to 1.
    pub stroke: f32,
    /// A cut through the finished picture. None is usual.
    pub slice: Slice,
    /// Darkness from the window's edges. None is usual.
    pub shade: Shade,
    /// The great light: where it stands and what colour it gives.
    pub sky: Sky,
    /// Rain, snow and wind. None is usual.
    pub weather: Weather,
    /// How much of the ground holds puddles and how full they are. None leaves both to `Weather::wet`, as is usual.
    pub puddles: Option<Puddles>,
    /// Bounced light in large spaces: a coarse block of probes out to 30 units and 35 high, so that a closed hall is
    /// dark, and the great light bounces off what it falls on.
    pub deep: bool,
    /// Strength of the great light seen in the dust where it comes in, and of the lamps' glow in the air. 0 is none,
    /// 1 usual, at most 4. With `deep` the shafts show indoors only.
    pub shafts: f32,
    /// Strength of the light that every surface of `mesh::Material::Glow` gives off, black ones aside: 1 usual, at
    /// most 8, 0 none. It reaches what the probes of bounced light reach, and its shadows are as coarse as they.
    pub glow_light: f32,
    /// Whether figures stand in the way of the light of `glow_light`: the solid ones of the layers that throw
    /// shadows, but for their `Material::Glow` surfaces.
    pub glow_shadows: bool,
    /// See `Open`.
    pub open: Open,
    /// Plants that answer the wind's direction: all loose glyphs that bend lean the way it blows, gusts run through
    /// them, they spring back, and whoever walks (see `Renderer::walkers`) treads them down. Off, they sway as ever.
    pub plants: bool,
    /// Shadows that answer the light: soft where what throws them is far off and sharp at its foot, finer round the
    /// figures, thrown by `Layers::still` and smoke too, and corners, eaves and what a figure stands on darker in the
    /// light from all round. The pure black that is painted at a figure's feet is then left out.
    pub shadows: bool,
    /// The lowest and highest point of the game's map: everything between them is lit, shaded and drawn right,
    /// however high it lies. The ground is then the triangles of `Material::Ground`, not the plane at height 0,
    /// and the great light's map follows the camera as with `Renderer::add`. None keeps every rule for a world that
    /// stands on 0 and is no more than 62 high. Water stays at `mesh::WATER_LEVEL`. Change it as seldom as you can:
    /// all the light is traced anew. A range that is not two finite numbers, `low` below `high`, is none.
    pub heights: Option<Heights>,
    /// How many of `Renderer::lamps` are obeyed at once, `LAMPS` unless set: those that matter most to the view. Each
    /// takes about 0.6 MB of memory on the graphics card and more without one, and only 6 have their maps brought up
    /// to date in a frame, so that the rest take turns. What does not fit in one image is left out, with a line on
    /// stderr. Set it at loading: a change drops all the light traced so far.
    pub lamps: usize,
}

/// See `Look::heights`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Heights {
    pub low: f32,
    pub high: f32,
}

impl Heights {
    pub(crate) fn held(self) -> Option<Self> {
        ((self.high - self.low).is_finite() && self.low < self.high).then_some(self)
    }
}

/// How what is in `Layers::actors`, `still` and `close` is shown. The default changes nothing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Figures {
    /// Size of the characters of `actors` and `close` beside `Look::grain`: below 1, finer. The two together are
    /// held as `grain` is.
    pub grain: f32,
    /// Share of `Look::wash` behind their letters, 0 to 1: at 0, letters stand on black.
    pub wash: f32,
    /// How deep their shade is: 0 the usual soft steps over their own colour, 1 mostly near black, with the light
    /// picking out what faces it.
    pub shade: f32,
}

impl Default for Figures {
    fn default() -> Self {
        Self { grain: 1.0, wash: 1.0, shade: 0.0 }
    }
}

/// The great light of the sky, sun or moon. `Scene::moonlight` is its strength and `Look::sky_tint` its colour with
/// that of all the sky lights; these part the two it is made of. The default is the usual night.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sky {
    /// The way to the light, in the world. Held well above the ground, or its shadows would run without end.
    pub toward: Vec3,
    /// Multiplies what comes straight from it, which shadows take away.
    pub direct: Vec3,
    /// Multiplies what comes from all round, which shadows keep.
    pub open: Vec3,
    /// How much of its round image shows in water, 0 to 1.
    pub face: f32,
    /// Shadows of clouds drifting over the land, 0 none to 1.
    pub clouds: f32,
}

impl Default for Sky {
    fn default() -> Self {
        Self { toward: trace::MOON, direct: Vec3::ONE, open: Vec3::ONE, face: 1.0, clouds: 0.0 }
    }
}

/// All 0 is a still, dry night.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Weather {
    /// How much is falling, 0 to 1.
    pub rain: f32,
    pub snow: f32,
    /// How wet what lies under the sky is, 0 to 1.
    pub wet: f32,
    /// How far snow lies on it, 0 to 1.
    pub white: f32,
    /// The way the wind blows over the ground, its length the strength: 1 is a hard wind.
    pub wind: Vec2,
}

/// The lowest the great light may stand, as the height of the unit way to it: its longest shadows.
const LOWEST: f32 = 0.3;
/// The most `Sky::direct` and `Sky::open` may multiply by.
const BRIGHTEST: f32 = 16.0;
/// Ground units a second that a wind of strength 1 carries clouds and gusts.
const DRIFT: f32 = 2.5;
/// How much faster than those the gusts that bend `Look::plants` run.
#[cfg(any(test, not(target_os = "macos")))]
const GUSTS: f32 = 1.6;

/// `Sky::toward` as far as it is obeyed. One that is no direction is the moon's usual place.
fn held_toward(toward: Vec3) -> Vec3 {
    let long = toward.length();
    if !long.is_finite() || long < 1e-6 {
        return trace::MOON;
    }
    let unit = toward / long;
    if unit.z >= LOWEST {
        // Nearly of length 1 is left as it is: the usual moon is not quite, and must draw what it did.
        return if (long - 1.0).abs() < 0.01 { toward } else { unit };
    }
    let level = (1.0 - LOWEST * LOWEST).sqrt();
    unit.truncate().try_normalize().map_or(trace::MOON, |flat| (flat * level).extend(LOWEST))
}

/// `v` within 0 and `most`; not a number is `usual`.
fn held_amount(v: f32, most: f32, usual: f32) -> f32 {
    if v.is_nan() { usual } else { v.clamp(0.0, most) }
}

impl Sky {
    fn held(self) -> Self {
        let tint = |v: Vec3| Vec3::from_array(v.to_array().map(|c| held_amount(c, BRIGHTEST, 1.0)));
        Self {
            toward: held_toward(self.toward),
            direct: tint(self.direct),
            open: tint(self.open),
            face: held_amount(self.face, 1.0, 1.0),
            clouds: held_amount(self.clouds, 1.0, 0.0),
        }
    }
}

impl Look {
    /// Lets `dt` seconds of `weather` pass over the ground: rain wets it and fills `puddles`, if there are any, snow comes
    /// to lie, and once neither falls it dries and melts. Full rain wets it in half a minute and fills the puddles in
    /// three, full snow lies in three; all go in about twice that. Give more seconds than have passed to have it quicker.
    pub fn settle(&mut self, dt: f32) {
        weather::settle(&mut self.weather, self.puddles.as_mut(), dt);
    }
}

impl Weather {
    fn held(self) -> Self {
        let share = |v: f32| held_amount(v, 1.0, 0.0);
        let wind = if self.wind.is_finite() { self.wind.clamp_length_max(2.0) } else { Vec2::ZERO };
        Self { rain: share(self.rain), snow: share(self.snow), wet: share(self.wet), white: share(self.white), wind }
    }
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

/// Darkness that falls over the finished picture from its edges, with no line where it ends: room for words to stand
/// in. The words of `Layers::ui` stay as bright as they are.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Shade {
    /// How far in from the left, bottom, right and top edges the darkness reaches, as a share of the window: whole over
    /// the first half of that, then thinning to nothing. 0 is none from that edge.
    pub reach: Vec4,
    /// 0..1: how dark it is where whole. 0 is off, as usual.
    pub dark: f32,
}

impl Shade {
    /// For `compose`. Nothing that is not a number darkens.
    fn uniforms(self) -> ([f32; 4], f32) {
        let share = |v: f32, most| if v.is_nan() { 0.0 } else { v.clamp(0.0, most) };
        (self.reach.to_array().map(|v| share(v, 4.0)), share(self.dark, 1.0))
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
            figures: Figures::default(),
            stroke: 1.0,
            slice,
            shade: Shade::default(),
            sky: Sky::default(),
            weather: Weather::default(),
            puddles: None,
            deep: false,
            shafts: 0.0,
            glow_light: 1.0,
            glow_shadows: false,
            open: Open::default(),
            plants: false,
            shadows: false,
            heights: None,
            lamps: lamps::MOST,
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

/// `Look::figures` as far as it is obeyed, with `grain` multiplied into its grain. Not a number is the usual.
fn held_figures(grain: f32, figures: Figures) -> Figures {
    let part = |v: f32, usual: f32| if v.is_nan() { usual } else { v.clamp(0.0, 1.0) };
    let size = if figures.grain.is_nan() { 1.0 } else { figures.grain };
    Figures { grain: held(grain * size), wash: part(figures.wash, 1.0), shade: part(figures.shade, 0.0) }
}

/// Whether anything in a batch is written finely.
fn any_fine(batch: &Batch) -> bool {
    batch.vertices.iter().any(|v| v.material >= FINE)
}

/// `Renderer::fade`'s amount as far as it is obeyed. Not a number is all of it.
fn held_shown(shown: f32) -> f32 {
    if shown.is_nan() { 1.0 } else { shown.clamp(0.0, 1.0) }
}

/// `Uniforms::turn` with this share of its wash.
fn thinned([cos, sin, gone, wash]: [f32; 4], share: f32) -> [f32; 4] {
    [cos, sin, gone, wash * share]
}

/// `Uniforms::turn` for a square that is `shown` this much.
fn faded([cos, sin, _, wash]: [f32; 4], shown: f32) -> [f32; 4] {
    [cos, sin, 1.0 - shown, wash]
}

/// Field order is the order uniforms are declared to miniquad.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Uniforms {
    pub(super) view: [f32; 4],
    pub(super) light: [f32; 4],
    pub(super) player: [f32; 4],
    pub(super) mood: [f32; 4],
    pub(super) cell: [f32; 4],
    pub(super) grid: [f32; 4],
    pub(super) fx: [f32; 4],
    pub(super) lamp: [f32; 4],
    pub(super) sky: [f32; 4],
    /// Cosine and sine of the camera's turn, how far the square being drawn has faded out, and `Look::wash`.
    pub(super) turn: [f32; 4],
    /// The way to the great light as the moon's map was traced, and `Sky::clouds`.
    pub(super) toward: [f32; 4],
    /// `Sky::direct` and `Sky::face`.
    pub(super) direct: [f32; 4],
    /// `Sky::open` and `Weather::wet`.
    pub(super) open: [f32; 4],
    /// `Weather::wind`, and how far the wind has carried things since the first frame.
    pub(super) wind: [f32; 4],
    /// `Weather::white`, `Figures::shade`, whether the maps have rows for glass, and how many `rings` there are.
    pub(super) snow: [f32; 4],
    /// The world texel the moon's map starts at, and where in it that lies.
    pub(super) window: [f32; 4],
    /// The moon map's span, how far the depth range is stretched and one over that, and `Look::deep`.
    pub(super) tall: [f32; 4],
    /// `Open::at`, `radius` and `height`.
    pub(super) hole: [f32; 4],
    /// `Open::amount`, `Look::shafts`, `Sheet::top`, and how much the far haze adds.
    pub(super) air: [f32; 4],
    /// The lamps' grids, see `lamps::table`.
    pub(super) tiles: [[f32; 4]; 2],
    /// See `Rings::uniforms`.
    pub(super) rings: [[f32; 4]; ripples::MOST],
    /// The wind as `Bent` follows it, `Look::plants`, and how many `treads` there are.
    pub(super) plants: [f32; 4],
    /// Where plants are pressed down, and how far.
    pub(super) treads: [[f32; 4]; TREADS],
    /// `Look::shadows`, and the height of the lowest layer of air, of the probes and of the coarse ones.
    pub(super) shade: [f32; 4],
    /// The lowest height `u_moon` can hold, the height it lies at, what fixed steps in depth are scaled by, and the
    /// height that mist is measured from.
    pub(super) span: [f32; 4],
    /// See `Puddles::uniform`.
    pub(super) puddles: [f32; 4],
}

impl Default for Uniforms {
    fn default() -> Self {
        // SAFETY: nothing but arrays of floats.
        unsafe { std::mem::zeroed() }
    }
}

// The most that Metal takes without a buffer.
const _: () = assert!(size_of::<Uniforms>() <= 4096);

/// A chunk of a world too large to load at once, made ready for `Renderer::add`. Making one is most of the work of
/// adding it, and can be done on any thread.
pub struct Piece {
    centre: Vec2,
    batch: Batch,
    part: Part,
    reeds: Vec<Glyph>,
}

impl Piece {
    /// A batch and its centre, as for `Renderer::load_world`.
    pub fn new(centre: Vec2, batch: Batch) -> Self {
        let part = Part::new(&batch);
        // shortcut: reeds are mirrored by their own chunk's water alone; one at the far side of a border is not.
        let reeds = batch.glyphs.iter().filter(|g| part.damp(g.pos.truncate()) > EDGE).copied().collect();
        Self { centre, batch, part, reeds }
    }

    /// For a world with `Look::heights`: tells tufts from crowns by their height over the chunk's ground, not over 0.
    pub fn on_hills(mut self) -> Self {
        self.part.on_hills(&self.batch);
        self
    }
}

/// Frames after which the graphics card is surely done with a buffer, or writing to it would wait for that.
#[cfg(not(target_os = "macos"))]
const IN_FLIGHT: u64 = 3;

/// A buffer of an earlier frame, to be written again.
#[cfg(not(target_os = "macos"))]
struct Spare {
    id: BufferId,
    vertices: bool,
    /// In bytes.
    room: usize,
    /// The frame it was last drawn in.
    given: u64,
}

/// Gives each `Batch::figure` characters that go along with it: it is drawn a little beside its place, less than one
/// character, so that it always falls on their grid the same way. One that moves then does so by whole characters.
#[derive(Clone, Copy)]
struct Pins {
    camera: Camera,
    /// What the grid is pinned to, in pixels of the world, and the size of its cells.
    grid: Vec2,
    cell: Vec2,
}

impl Pins {
    /// How far to nudge what stands at `at`, in pixels, and a mark of -3 to 4 but 0 that tells `letters.frag` how far
    /// its characters are from the grid's own: over a row and three up its picks of letters repeat every 7.
    fn of(&self, at: Vec3) -> (Vec2, f32) {
        let off = self.camera.world_pixels(at) - self.grid;
        let cells = (off / self.cell).round();
        let along = (cells.x + 3.0 * cells.y).rem_euclid(7.0);
        (cells * self.cell - off, if along < 3.0 { along - 3.0 } else { along - 2.0 })
    }

    /// `figure` in `solid.vert`: of what begins at `first`, is of this `kind` and stands at `at`.
    fn place(this: Option<&Self>, first: usize, kind: f32, at: Option<Vec3>) -> [f32; 4] {
        let (nudge, mark) = this.zip(at).map_or((Vec2::ZERO, 0.0), |(pins, at)| pins.of(at));
        [first as f32, kind + 8.0 * mark.rem_euclid(8.0), nudge.x, nudge.y]
    }
}

/// All instances of one model in one layer, or the strands of one coat, for one draw.
struct Crowd {
    pipeline: Pipeline,
    bindings: Bindings,
    indices: i32,
    count: i32,
}

/// A vertex of a `Model` as the graphics card holds it.
#[repr(C)]
struct Skinned {
    vertex: Vertex,
    joints: [f32; 4],
    weights: [f32; 4],
}

struct Chunk {
    centre: Vec2,
    radius: f32,
    /// The height it is culled by, and with `Look::heights` the one it starts at.
    tall: f32,
    low: f32,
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

/// What a frame needs to know of the light that is on the GPU. Shaded by the lamp and centre the maps were traced for,
/// they always agree.
struct Lit {
    traced: Frame,
    /// When it came on screen, and the next was begun.
    since: f32,
    /// `Light::toward`.
    toward: Vec3,
    /// `Lamps::uniforms` and `Ripples::uniforms`.
    lamps: Vec<[f32; 4]>,
    rings: ([[f32; 4]; ripples::MOST], usize),
    /// Heights the moon's map holds.
    span: f32,
    haze: f32,
    /// `Shade::floor`, and those of the two blocks of probes.
    floors: [f32; 3],
    /// The lowest height the map holds, the height it lies at, and the one mist is measured from.
    heights: [f32; 3],
    /// The map's first texel, in the world and in the image.
    first: IVec2,
    wrap: IVec2,
    /// Rain and snow in the air.
    falling: Vec<Glyph>,
}

pub struct Renderer {
    pub look: Look,
    /// Lights besides the lantern. The `Look::lamps` that matter most to the view are obeyed; they may change every frame,
    /// and one that stays put costs little.
    pub lamps: Vec<Lamp>,
    /// Where the feet of figures besides `Scene::player` are, for `Look::plants`: set it anew each frame. Those near
    /// the camera's target tread down what they stand on, and it rises again behind them.
    pub walkers: Vec<Vec3>,
    /// Where each frame's time goes.
    pub profile: Profile,
    ctx: Context,
    /// Draws the light's maps, mist and probes. `None` where the CPU traces them.
    gpu: Option<Gpu>,
    solid: Pipeline,
    /// `solid` for `Batch::instances`, whose joints this frame are in `bones`.
    skinned: Pipeline,
    /// `solid` for `Batch::coats`, and the strand it draws over and over.
    coated: Pipeline,
    strand: [BufferId; 2],
    /// Their roots on the graphics card.
    roots: Vec<(Weak<Vec<Strand>>, BufferId)>,
    unbent: BufferId,
    #[cfg(not(target_os = "macos"))]
    spares: Vec<Spare>,
    /// Counted for `spares`.
    #[cfg(not(target_os = "macos"))]
    frames: u64,
    bones: Floats,
    /// Their models on the graphics card: vertices and indices.
    models: Vec<(Weak<Model>, [BufferId; 2])>,
    cells: Pipeline,
    letters: Pipeline,
    mirror: Pipeline,
    shapes: TextureId,
    glyph: Pipeline,
    water: Pipeline,
    /// For `Batch::soft`: what is lit, and what shines.
    soft: [Pipeline; 2],
    ui: Pipeline,
    fore: Pipeline,
    atlas: TextureId,
    tracer: Tracer,
    /// How far the wind has carried clouds and gusts, and the `Scene::time` it has done so up to. Summed, so that
    /// a wind that changes does not move them all at once.
    drift: (Vec2, f32),
    rings: Rings,
    bent: Bent,
    /// `Scene::cut` of the last frame.
    cut: u32,
    lantern: Lantern,
    /// The turn the air is to be listed for, `None` while there are no shafts.
    view: Option<f32>,
    moon: TextureId,
    probes: TextureId,
    fog: TextureId,
    quad: BufferId,
    quad_indices: BufferId,
    /// By key, empty where one has been removed.
    chunks: Vec<Option<Chunk>>,
    /// What the light has yet to hear of chunks added and removed: the tracer has it until the next frame.
    changes: Vec<(usize, Option<Part>)>,
    /// The light on screen. `None` until a world has been drawn.
    lit: Option<Lit>,
    /// The moon's map is a window round the camera, not the whole world.
    streamed: bool,
    /// `Look::heights` as the light has it.
    heights: Option<Heights>,
    /// The images of the maps have rows for glass, as `Light::glazed` had it.
    glazed: bool,
    bright: Pipeline,
    blur: Pipeline,
    compose: Pipeline,
    /// World, actor, still, close-up, mirrored actor and mirrored world grids, and the targets, for the current
    /// window size and grains.
    grids: Option<((Vec2, Vec3), [Grid; 6], Post)>,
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
fn programs() -> [Program; 17] {
    const LIGHT_BONES: &[&str] = &["u_lantern", "u_moon", "u_probes", "u_fog", "u_bones"];
    const LIT_ATLAS: &[&str] = &["tex0", "u_lantern", "u_moon", "u_probes", "u_fog"];
    const TEXTURES: &[&str] = &["tex0", "tex1", "tex2", "tex3", "tex4"];
    let solid = (include_str!("shaders/solid.vert"), include_str!("shaders/solid.frag"));
    let cells = (include_str!("shaders/cells.vert"), include_str!("shaders/cells.frag"));
    let letters = (cells.0, include_str!("shaders/letters.frag"));
    let bloom = (cells.0, include_str!("shaders/bloom.frag"));
    let glyph = (include_str!("shaders/glyph.vert"), include_str!("shaders/glyph.frag"));
    let trace = (include_str!("shaders/trace.vert"), include_str!("shaders/trace.frag"));
    let kinds = format!(
        "const int SOLID = {};\nconst int PAPER = {};\nconst int GLASS = {};\n\
         const float CARRIED = {:?}, THIN = {:?};\n",
        trace::SOLID,
        trace::PAPER,
        trace::GLASS,
        trace::CARRIED,
        trace::THIN
    );
    let maps = format!("#define MAPS\n{kinds}");
    let heights = "#define HEIGHTS".to_string();
    let shine = format!(
        "#define SHINE\nconst int DARK = {};\nconst int HIT = {};\nconst int RAYS = {};\nconst int DEEP_ROW = {};\n\
         const int MOST = {};\nconst float SHORT = {:?};\nconst float BODY = {:?};",
        trace::DARK,
        probes::HIT,
        probes::RAYS,
        probes::SIDE,
        glow::MOST,
        glow::SHORT,
        glow::BODY
    );
    let mist = format!(
        "#define MIST\nconst int MIST_SIDE = {};\nconst float MIST_STEP = {:?};\nconst int MIST_FINE = {};\n\
         const float MIST_WET = {:?};",
        fog::SIDE,
        fog::STEP,
        fog::FINE,
        fog::WET
    );
    let mist_out = format!("#define MIST_OUT\nconst float MIST_THICK = {:?};", fog::THICK);
    let relit = format!(
        "#define RELIT\nconst int RAYS = {};\nconst int HIT = {};\nconst int DEEP_ROW = {};",
        probes::RAYS,
        probes::HIT,
        probes::SIDE
    );
    let relit_out = relit.replacen("RELIT", "RELIT_OUT", 1);
    let texels = format!(
        "const vec2 TEXELS = vec2({}.0, {}.0);\nconst vec2 WORLD_CELL = vec2({}.0, {}.0);",
        LETTER_TEXELS.x, LETTER_TEXELS.y, WORLD_CELL.x, WORLD_CELL.y
    );
    let materials: String = [
        ("STONE", Material::Stone),
        ("WOOD", Material::Wood),
        ("WATER", Material::Water),
        ("GROUND", Material::Ground),
        ("GLOW", Material::Glow),
        ("BONE", Material::Bone),
        ("PAPER", Material::Paper),
        ("GLASS", Material::Glass),
        ("CLOTH", Material::Cloth),
        ("METAL", Material::Metal),
        ("ICE", Material::Ice),
    ]
    .map(|(name, m)| format!("const float {name} = {:?};\n", m as u8 as f32))
    .concat();
    let materials = format!("{materials}const float FINE = {FINE:?};");
    let texels = format!("{materials}\n{texels}");
    [
        ("solid", solid, LIGHT_BONES, &materials[..]),
        ("cells", cells, &TEXTURES[..3], &materials),
        ("letters", letters, TEXTURES, &texels),
        ("bright", bloom, &TEXTURES[..1], "#define BRIGHT"),
        ("blur", bloom, &TEXTURES[..1], "#define BLUR"),
        ("compose", bloom, &TEXTURES[..2], ""),
        ("glyph", glyph, LIT_ATLAS, ""),
        ("floating", glyph, LIT_ATLAS, "#define FLOATING"),
        ("ui", glyph, LIT_ATLAS, "#define UI"),
        ("maps", trace, &["u_world", "u_moving"], &maps),
        ("heights", trace, &["u_world", "u_moving"], &heights),
        ("shine", trace, &["u_world", "u_moving", "u_previous", "u_hits"], &shine),
        ("turned", trace, &["u_previous"], "#define TURNED"),
        ("mist", trace, &["u_lantern", "u_moon", "u_previous"], &mist),
        ("mist_out", trace, &["u_previous"], &mist_out),
        ("relit", trace, &["u_hits", "u_previous", "u_lantern", "u_moon"], &relit),
        ("relit_out", trace, &["u_previous", "u_hits", "u_shine"], &relit_out),
    ]
    .map(|(name, (vert, frag), images, define)| Program { name, vert, frag, images, define: define.into() })
}

/// A stage as OpenGL is given it: the constants shared with Rust, `common.glsl`, and the shader itself.
#[cfg(any(test, not(target_os = "macos")))]
fn source(body: &str, define: &str) -> String {
    let [w, h] = trace::LANTERN_SIZE.to_array();
    format!(
        "#version 330\nconst vec3 LAMP = vec3({}, {}, {});\n\
         const vec2 LANTERN_SIZE = vec2({w}.0, {h}.0);\nconst float LANTERN_FAR = {}.0;\n\
         const int PROBE_SIDE = {};\nconst int PROBE_LAYERS = {};\n\
         const float PROBE_STEP = {:?};\nconst float PROBE_RISE = {:?};\n\
         const float FOG_SIDE = {:?};\nconst float FOG_TOP = {:?};\nconst float SLANT = {:?};\n\
         const float WATER_LEVEL = {:?};\n\
         const float MOON_TEXEL = {};\nconst int LIST_AT = {};\nconst int STARTS = {};\n\
         const int RINGS = {};\nconst float RING_LIFE = {:?};\nconst int TREADS = {TREADS};\n\
         const float DRIFT = {DRIFT:?};\nconst float GUSTS = {GUSTS:?};\nconst float SPRIG = {SPRIG:?};\n\
         const float PARTS = {PARTS:?};\nconst float FINER = {}.0;\nconst ivec2 VEIL = ivec2({}, {});\n\
         const int CAST_SIDE = {};\nconst float CAST_TEXEL = {:?};\n\
         const int AIR_SIDE = {};\nconst int AIR_LAYERS = {};\nconst int AIR_ACROSS = {};\n\
         const float AIR_STEP = {:?};\nconst float AIR_FLAT = {:?};\n\
         const int DEEP_SIDE = {};\nconst int DEEP_LAYERS = {};\nconst int DEEP_ACROSS = {};\n\
         const float DEEP_STEP = {:?};\nconst float DEEP_RISE = {:?};\nconst float PAPER_LETS = {:?};\n\
         {}\n{define}\nconst vec2 GLYPH_PX = vec2({CELL_W}.0, {CELL_H}.0);\nconst float TEXT_ROWS = {}.0;\n\
         const float INK_TOP = {}.0;\nconst float INK_ROWS = {INK_ROWS}.0;\n{body}",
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
        Sheet::LISTS_AT,
        lamps::STARTS,
        ripples::MOST,
        ripples::LIFE,
        trace::FINER,
        shade::VEIL.x,
        shade::VEIL.y,
        shade::CAST_SIDE,
        shade::CAST_TEXEL,
        shade::AIR_SIDE,
        shade::AIR_LAYERS,
        shade::AIR_ACROSS,
        shade::AIR_STEP,
        shade::flat(),
        probes::DEEP_SIDE,
        probes::DEEP_LAYERS,
        probes::DEEP_ACROSS,
        probes::DEEP_STEP,
        probes::DEEP_RISE,
        trace::PAPER_LETS,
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
pub(super) fn shader(ctx: &mut Context, name: &str) -> ShaderId {
    let [vertex, fragment] = ["vert", "frag"].map(|kind| translated(&format!("{name}.{kind}")).1);
    ctx.new_shader(vertex, fragment)
}

#[cfg(not(target_os = "macos"))]
pub(super) fn shader(ctx: &mut Context, name: &str) -> ShaderId {
    try_shader(ctx, name).unwrap_or_else(|e| panic!("shader failed to compile (OpenGL 3.3 is required): {e}"))
}

#[cfg(target_os = "macos")]
pub(super) fn try_shader(ctx: &mut Context, name: &str) -> Result<ShaderId, String> {
    Ok(shader(ctx, name))
}

#[cfg(not(target_os = "macos"))]
pub(super) fn try_shader(ctx: &mut Context, name: &str) -> Result<ShaderId, String> {
    let program = programs().into_iter().find(|p| p.name == name).expect("a program in `programs`");
    let uniforms = [
        "u_view", "u_light", "u_player", "u_mood", "u_cell", "u_grid", "u_fx", "u_lamp", "u_sky", "u_turn", "u_toward",
        "u_direct", "u_open", "u_wind", "u_snow", "u_window", "u_tall", "u_hole", "u_air",
    ]
    .map(|name| UniformDesc::new(name, UniformType::Float4));
    let mut uniforms = uniforms.to_vec();
    for (name, count) in [
        ("u_tiles", 2),
        ("u_rings", ripples::MOST),
        ("u_plants", 1),
        ("u_treads", TREADS),
        ("u_shade", 1),
        ("u_span", 1),
        ("u_puddles", 1),
    ] {
        uniforms.push(UniformDesc::new(name, UniformType::Float4).array(count));
    }
    let meta = ShaderMeta {
        images: program.images.iter().map(|s| s.to_string()).collect(),
        uniforms: UniformBlockLayout { uniforms },
    };
    let (vertex, fragment) = (source(program.vert, &program.define), source(program.frag, &program.define));
    let built = ctx.new_shader(ShaderSource::Glsl { vertex: &vertex, fragment: &fragment }, meta);
    built.map_err(|e| e.to_string())
}

fn on_cpu(why: String) {
    eprintln!("glyphlight: the light is traced on the CPU: {why}");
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

/// The probes' image: the fine block's layers side by side, and below them the coarse block's.
pub(super) fn probe_size() -> UVec2 {
    let deep = probes::DEEP_LAYERS.div_ceil(probes::DEEP_ACROSS) * probes::DEEP_SIDE;
    uvec2((probes::SIDE * probes::LAYERS) as u32, (probes::SIDE + deep) as u32)
}

/// The moon's map, with the panes' rows if there are any.
fn moon_map(ctx: &mut Context, light: &Light) -> TextureId {
    light_map(ctx, light.size * uvec2(1, 1 + light.glazed as u32), &light.moon)
}

/// An image of light made by `trace`, read texel by texel.
fn light_map(ctx: &mut Context, size: UVec2, pixels: &[u8]) -> TextureId {
    let nearest = (FilterMode::Nearest, TextureWrap::Clamp);
    drawable(ctx, size, nearest, pixels)
}

/// An image with `pixels` in it that can be drawn into too.
fn drawable(ctx: &mut Context, size: UVec2, (filter, wrap): (FilterMode, TextureWrap), pixels: &[u8]) -> TextureId {
    let texture = ctx.new_render_texture(TextureParams {
        width: size.x,
        height: size.y,
        wrap,
        min_filter: filter,
        mag_filter: filter,
        ..Default::default()
    });
    ctx.texture_update(texture, pixels);
    texture
}

/// On GL miniquad tests depth only for what also writes it: this turns the one on without the other, and back. Metal's
/// pipelines have it right.
fn test_depth_only(_on: bool) {
    #[cfg(not(target_os = "macos"))]
    unsafe {
        if _on {
            gl::glEnable(gl::GL_DEPTH_TEST);
            gl::glDepthFunc(gl::GL_LEQUAL);
        }
        gl::glDepthMask(!_on as u8);
    }
}

/// `Batch::soft` parted into what is lit and what shines, each from the farthest on.
fn soft_order(glyphs: Vec<Glyph>, far: impl Fn(&Glyph) -> f32) -> [Vec<Glyph>; 2] {
    let (mut lit, mut shining): (Vec<Glyph>, Vec<Glyph>) = glyphs.into_iter().partition(|g| g.sway >= 0.0);
    lit.sort_by(|a, b| far(b).total_cmp(&far(a)));
    shining.sort_by(|a, b| far(b).total_cmp(&far(a)));
    [lit, shining]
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
        let lantern = Lantern::new(&mut ctx, lamps::MOST);
        // Until a wood is loaded, open sky.
        let moon = light_map(&mut ctx, UVec2::ONE, &[0; 4]);
        let probes = light_map(&mut ctx, probe_size(), &vec![0; probe_size().element_product() as usize * 4]);
        let size = UVec2::splat(fog::SIDE as u32);
        let fog =
            drawable(&mut ctx, size, (FilterMode::Linear, TextureWrap::Repeat), &vec![0; fog::SIDE * fog::SIDE * 4]);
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
        // One program, as this one takes seconds to compile. What tells of joints comes with each vertex of a `Model`;
        // for plain solids it is all 0, once for the whole draw, from `unbent`.
        let mut solid_pipeline = |joints: usize| {
            ctx.new_pipeline(
                &[BufferLayout::default(), BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() }],
                &[
                    VertexAttribute::with_buffer("pos", VertexFormat::Float3, 0),
                    VertexAttribute::with_buffer("normal", VertexFormat::Float3, 0),
                    VertexAttribute::with_buffer("color", VertexFormat::Float4, 0),
                    VertexAttribute::with_buffer("joints", VertexFormat::Float4, joints),
                    VertexAttribute::with_buffer("weights", VertexFormat::Float4, joints),
                    VertexAttribute::with_buffer("figure", VertexFormat::Float4, 1),
                ],
                solid_shader,
                depth,
            )
        };
        let (solid, skinned) = (solid_pipeline(1), solid_pipeline(0));
        // The same `in`s hold a `Strand` here, and `figure` is one for the whole draw.
        let one = |step_rate| BufferLayout { step_func: VertexStep::PerInstance, step_rate, ..Default::default() };
        let coated = ctx.new_pipeline(
            &[BufferLayout::default(), one(1), one(i32::MAX)],
            &[
                VertexAttribute::with_buffer("pos", VertexFormat::Float3, 0),
                VertexAttribute::with_buffer("normal", VertexFormat::Float3, 1),
                VertexAttribute::with_buffer("color", VertexFormat::Float4, 1),
                VertexAttribute::with_buffer("joints", VertexFormat::Float4, 1),
                VertexAttribute::with_buffer("weights", VertexFormat::Float4, 1),
                VertexAttribute::with_buffer("figure", VertexFormat::Float4, 2),
            ],
            solid_shader,
            depth,
        );
        let (corners, indices) = hair::template();
        let strand = [
            ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&corners)),
            ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&indices)),
        ];
        let unbent =
            ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&[0.0f32; 12]));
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
        // Smoke and fire hide one another by how thick they are, not by depth. Only fire marks what it covers as glowing.
        let soft = [unmarked, over].map(|alpha_blend| {
            glyph_pipeline(
                "glyph",
                PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    color_blend: over,
                    alpha_blend,
                    ..Default::default()
                },
            )
        });
        let ui = glyph_pipeline("ui", PipelineParams { color_blend: blend, ..Default::default() });
        // Window pixels like the UI, but depth-tested: something held up close still covers the foreground.
        let fore = glyph_pipeline("ui", PipelineParams { color_blend: blend, alpha_blend: unmarked, ..depth });

        let gpu = gpu::wanted().then(|| Gpu::new(&mut ctx, (quad, quad_indices), [fog, probes], lantern.pass));
        let gpu = gpu.and_then(|made| made.map_err(on_cpu).ok());
        let bones = Floats::new(&mut ctx, uvec2(gpu::WIDE as u32, 1));
        let mut tracer = Tracer::new();
        tracer.work().light.gpu = gpu.is_some();

        Self {
            gpu,
            look: Look::default(),
            lamps: Vec::new(),
            walkers: Vec::new(),
            ctx,
            solid,
            skinned,
            coated,
            strand,
            roots: Vec::new(),
            unbent,
            #[cfg(not(target_os = "macos"))]
            spares: Vec::new(),
            #[cfg(not(target_os = "macos"))]
            frames: 0,
            bones,
            models: Vec::new(),
            cells,
            letters,
            mirror,
            shapes,
            glyph,
            water,
            soft,
            ui,
            fore,
            atlas,
            tracer,
            drift: (Vec2::ZERO, 0.0),
            rings: Rings::default(),
            bent: Bent::default(),
            cut: 0,
            lantern,
            view: None,
            moon,
            probes,
            fog,
            quad,
            quad_indices,
            chunks: Vec::new(),
            changes: Vec::new(),
            lit: None,
            streamed: false,
            heights: None,
            glazed: false,
            bright,
            blur,
            compose,
            grids: None,
            profile: Profile::default(),
        }
    }

    /// For good.
    fn bind_solids(&mut self, batch: &Batch) -> Bindings {
        let still = BufferUsage::Immutable;
        let vertices = self.ctx.new_buffer(BufferType::VertexBuffer, still, BufferSource::slice(&batch.vertices));
        let indices = self.ctx.new_buffer(BufferType::IndexBuffer, still, BufferSource::slice(&batch.indices));
        self.solid_bindings(vertices, indices)
    }

    /// For this frame; `give_back` them after.
    fn lend_solids(&mut self, batch: &Batch) -> Bindings {
        let vertices = self.lend(BufferType::VertexBuffer, &batch.vertices);
        let indices = self.lend(BufferType::IndexBuffer, &batch.indices);
        self.solid_bindings(vertices, indices)
    }

    fn solid_bindings(&self, vertices: BufferId, index_buffer: BufferId) -> Bindings {
        Bindings { vertex_buffers: vec![vertices, self.unbent], index_buffer, images: self.solid_images().to_vec() }
    }

    /// A buffer that holds `data`, one of those given back if any will do. Made anew each frame, large ones cost more
    /// than all that is written to them: the driver asks the system for their memory every time.
    #[cfg(not(target_os = "macos"))]
    fn lend<T>(&mut self, kind: BufferType, data: &[T]) -> BufferId {
        let (size, vertices) = (std::mem::size_of_val(data), kind == BufferType::VertexBuffer);
        let fits = |s: &Spare| s.vertices == vertices && s.room >= size && self.frames >= s.given + IN_FLIGHT;
        let best = self.spares.iter().enumerate().filter(|(_, s)| fits(s)).min_by_key(|(_, s)| s.room);
        let id = match best.map(|(i, _)| i) {
            Some(i) => self.spares.swap_remove(i).id,
            None => {
                let room = data.len().max(1024).next_power_of_two();
                self.ctx.new_buffer(kind, BufferUsage::Stream, BufferSource::empty::<T>(room))
            }
        };
        if !data.is_empty() {
            self.ctx.buffer_update(id, BufferSource::slice(data));
        }
        id
    }

    /// Keeps what `lend_solids` gave for a later frame, and lets go of what none has asked for in a while.
    #[cfg(not(target_os = "macos"))]
    fn give_back(&mut self, lent: &Bindings) {
        for (id, vertices) in [(lent.vertex_buffers[0], true), (lent.index_buffer, false)] {
            self.spares.push(Spare { id, vertices, room: self.ctx.buffer_size(id), given: self.frames });
        }
        let (ctx, frames) = (&mut self.ctx, self.frames);
        self.spares.retain(|s| {
            let wanted = frames < s.given + 60;
            if !wanted {
                ctx.delete_buffer(s.id);
            }
            wanted
        });
    }

    #[cfg(target_os = "macos")]
    fn lend<T>(&mut self, kind: BufferType, data: &[T]) -> BufferId {
        self.ctx.new_buffer(kind, BufferUsage::Stream, BufferSource::slice(data))
    }

    #[cfg(target_os = "macos")]
    fn give_back(&mut self, lent: &Bindings) {
        self.ctx.delete_buffer(lent.vertex_buffers[0]);
        self.ctx.delete_buffer(lent.index_buffer);
    }

    /// Puts the joints of all instances and the skin under all coats on the graphics card, and models and roots it has
    /// not yet; lets go of those nobody else holds. The caller deletes the last vertex buffer of each crowd.
    fn bind_instances(&mut self, layers: [&Batch; 3], pins: &Pins) -> [Vec<Crowd>; 3] {
        let ctx = &mut self.ctx;
        self.models.retain(|(model, buffers)| {
            let held = model.strong_count() > 0;
            if !held {
                buffers.iter().for_each(|&b| ctx.delete_buffer(b));
            }
            held
        });
        self.roots.retain(|(strands, buffer)| {
            let held = strands.strong_count() > 0;
            if !held {
                ctx.delete_buffer(*buffer);
            }
            held
        });
        let mut rows = Vec::new();
        // `figure` counts them in a float.
        let most = (gpu::WIDE * gpu::max_texture() as usize).min(1 << 24);
        // Each model once, with `figure` in `solid.vert` for each of its instances.
        // Only the first of them has figures with characters of their own.
        let pinned = |b: &Batch| std::ptr::eq(b, layers[0]).then_some(pins);
        let grouped = layers.map(|b| {
            let mut found = HashMap::new();
            let mut groups: Vec<(&Arc<Model>, Vec<[f32; 4]>)> = Vec::new();
            for one in &b.instances {
                // shortcut: joints past what one image holds, some ten million, are not drawn.
                if rows.len() + 3 * one.model.joints > most {
                    break;
                }
                let group = *found.entry(Arc::as_ptr(&one.model)).or_insert_with(|| {
                    groups.push((&one.model, Vec::new()));
                    groups.len() - 1
                });
                groups[group].1.push(Pins::place(pinned(b), rows.len(), 1.0 + one.fine as u8 as f32, one.stands));
                rows.extend(one.joints[..one.model.joints].iter().flat_map(|j| {
                    let (m, t) = (j.matrix3.transpose(), j.translation);
                    [(m.x_axis, t.x), (m.y_axis, t.y), (m.z_axis, t.z)].map(|(row, t)| row.extend(t).to_array())
                }));
            }
            groups
        });
        let coats = layers.map(|b| {
            let mut put = Vec::new();
            for coat in &b.coats {
                if rows.len() + coat.texels.len() > most {
                    break;
                }
                let kind = if coat.kind == Kind::Hair { 3.0 } else { 4.0 };
                put.push((coat, Pins::place(pinned(b), rows.len(), kind, coat.stands)));
                rows.extend_from_slice(&coat.texels);
            }
            put
        });
        if !rows.is_empty() {
            let high = rows.len().div_ceil(gpu::WIDE) as u32;
            if high > self.bones.size.y {
                self.bones.grow(&mut self.ctx, high.next_power_of_two());
                // On Metal it is another image now.
                self.rebind();
            }
            self.bones.write_rows(&mut self.ctx, 0, &mut rows);
        }
        let images = self.solid_images().to_vec();
        let mut crowds = grouped.map(|groups| {
            let crowd = |(model, places): (&Arc<Model>, Vec<[f32; 4]>)| {
                let [vertices, index_buffer] = self.model(model);
                let source = BufferSource::slice(&places);
                let places_buffer = self.ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, source);
                let vertex_buffers = vec![vertices, places_buffer];
                let bindings = Bindings { vertex_buffers, index_buffer, images: images.clone() };
                let (indices, count) = (model.indices.len() as i32, places.len() as i32);
                Crowd { pipeline: self.skinned, bindings, indices, count }
            };
            groups.into_iter().map(crowd).collect::<Vec<_>>()
        });
        for (crowds, coats) in crowds.iter_mut().zip(coats) {
            for (coat, place) in coats {
                let roots = self.roots(&coat.strands);
                let place =
                    self.ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::slice(&place));
                let [corners, index_buffer] = self.strand;
                let bindings =
                    Bindings { vertex_buffers: vec![corners, roots, place], index_buffer, images: images.clone() };
                let (indices, count) = (coat.kind.indices() as i32, coat.strands.len() as i32);
                crowds.push(Crowd { pipeline: self.coated, bindings, indices, count });
            }
        }
        crowds
    }

    /// `model` for the roots of a coat.
    fn roots(&mut self, strands: &Arc<Vec<Strand>>) -> BufferId {
        if let Some((_, buffer)) = self.roots.iter().find(|(held, _)| held.as_ptr() == Arc::as_ptr(strands)) {
            return *buffer;
        }
        let source = BufferSource::slice(strands);
        let buffer = self.ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, source);
        self.roots.push((Arc::downgrade(strands), buffer));
        buffer
    }

    /// A model's buffers, made if it is new.
    fn model(&mut self, model: &Arc<Model>) -> [BufferId; 2] {
        // The address is not another's while the `Weak` lives.
        if let Some((_, buffers)) = self.models.iter().find(|(held, _)| held.as_ptr() == Arc::as_ptr(model)) {
            return *buffers;
        }
        let vertices: Vec<Skinned> = model
            .vertices
            .iter()
            .zip(&model.weights)
            .map(|(&vertex, &(joints, weights))| Skinned { vertex, joints: joints.map(|j| j as f32), weights })
            .collect();
        let still = BufferUsage::Immutable;
        let buffers = [
            self.ctx.new_buffer(BufferType::VertexBuffer, still, BufferSource::slice(&vertices)),
            self.ctx.new_buffer(BufferType::IndexBuffer, still, BufferSource::slice(&model.indices)),
        ];
        self.models.push((Arc::downgrade(model), buffers));
        buffers
    }

    fn bind_glyphs(&mut self, glyphs: &[Glyph], usage: BufferUsage) -> Bindings {
        let instances = self.ctx.new_buffer(BufferType::VertexBuffer, usage, BufferSource::slice(glyphs));
        Bindings {
            vertex_buffers: vec![self.quad, instances],
            index_buffer: self.quad_indices,
            images: [self.atlas].into_iter().chain(self.light_images()).collect(),
        }
    }

    /// The images of the `solid` program.
    fn solid_images(&self) -> [TextureId; 5] {
        let [lantern, moon, probes, fog] = self.light_images();
        [lantern, moon, probes, fog, self.bones.id]
    }

    /// The light's images, in the order `solid` and the glyph programs take them.
    fn light_images(&self) -> [TextureId; 4] {
        [self.lantern.id, self.moon, self.probes, self.fog]
    }

    /// Gives every chunk the light's images, after one of them was made anew.
    fn rebind(&mut self) {
        let (images, solid) = (self.light_images(), self.solid_images());
        for chunk in self.chunks.iter_mut().flatten() {
            chunk.solids.images.copy_from_slice(&solid);
            for loose in [&mut chunk.glyphs, &mut chunk.reeds, &mut chunk.water] {
                // The atlas stays first.
                loose.images[1..].copy_from_slice(&images);
            }
        }
    }

    /// Uploads the static world: one batch per square of ground, each with its centre.
    pub fn load_world(&mut self, chunks: &[(Vec2, Batch)]) {
        for old in std::mem::take(&mut self.chunks).into_iter().flatten() {
            self.delete_chunk(old);
        }
        self.changes.clear();
        self.lit = None;
        self.rings.clear();
        self.bent.forget();
        self.heights = self.look.heights.and_then(Heights::held);
        self.streamed = self.heights.is_some();
        // Waited for first: `Light::new` traces too, on the same threads.
        let work = self.tracer.work();
        let toward = held_toward(self.look.sky.toward);
        let gpu = work.light.gpu;
        work.load(Light::lit_within(chunks, toward, gpu, self.heights));
        // At once, so that a world too large for it is traced on the CPU from the start.
        let synced = self.gpu.as_mut().map_or(Ok(()), |gpu| {
            gpu.clear();
            gpu.sync(&mut self.ctx, &mut work.light)
        });
        if let Err(why) = synced {
            self.fall_back(why);
        }
        self.new_moon();
        let work = self.tracer.work();
        self.glazed = work.light.glazed;
        let reeds: Vec<Vec<Glyph>> = chunks
            .iter()
            .enumerate()
            .map(|(i, (_, b))| {
                // A window has yet to be traced: by the chunk's own water, as a chunk that is added.
                let damp = |g: &&Glyph| match work.light.part(i).filter(|_| self.streamed) {
                    Some(part) => part.damp(g.pos.truncate()) > EDGE,
                    None => work.light.damp(g.pos.truncate()) > EDGE,
                };
                b.glyphs.iter().filter(damp).copied().collect()
            })
            .collect();
        self.chunks = chunks
            .iter()
            .zip(&reeds)
            .map(|((centre, batch), reeds)| {
                let top = batch.vertices.iter().map(|v| v.pos.z).chain(batch.glyphs.iter().map(|g| g.pos.z + g.size));
                Some(self.chunk(*centre, batch, reeds, top.fold(TALL, f32::max)))
            })
            .collect();
    }

    fn chunk(&mut self, centre: Vec2, batch: &Batch, reeds: &[Glyph], tall: f32) -> Chunk {
        Chunk {
            centre,
            radius: batch.vertices.iter().map(|v| v.pos.truncate().distance(centre)).fold(0.0, f32::max),
            tall,
            low: {
                let all = batch.vertices.iter().map(|v| v.pos.z);
                let all = all.chain(batch.glyphs.iter().chain(&batch.water).map(|g| g.pos.z - g.size));
                let low = all.fold(f32::INFINITY, f32::min);
                if low.is_finite() { low } else { 0.0 }
            },
            solids: self.bind_solids(batch),
            indices: batch.indices.len() as i32,
            glyphs: self.bind_glyphs(&batch.glyphs, BufferUsage::Immutable),
            glyph_count: batch.glyphs.len() as i32,
            reeds: self.bind_glyphs(reeds, BufferUsage::Immutable),
            reed_count: reeds.len() as i32,
            water: self.bind_glyphs(&batch.water, BufferUsage::Immutable),
            water_count: batch.water.len() as i32,
            shown: 1.0,
            fine: any_fine(batch),
        }
    }

    fn delete_chunk(&mut self, old: Chunk) {
        // Not the glyphs' first buffer: that quad is shared.
        let loose = [&old.glyphs, &old.reeds, &old.water].map(|b| b.vertex_buffers[1]);
        for buffer in [old.solids.vertex_buffers[0], old.solids.index_buffer].into_iter().chain(loose) {
            self.ctx.delete_buffer(buffer);
        }
    }

    /// Adds one chunk to the world while it is played, and gives the key to `remove` or `fade` it by. From the first
    /// call until the next `load_world` the great light is traced only round the camera, so the world may be of any
    /// size. Add chunks well before they come into view: their light is traced over the frames that follow.
    pub fn add(&mut self, piece: Piece) -> usize {
        if !self.streamed {
            self.stream();
        }
        let Piece { centre, batch, part, reeds } = piece;
        let chunk = self.chunk(centre, &batch, &reeds, part.hi.z.max(TALL));
        let key = self.chunks.iter().position(Option::is_none).unwrap_or_else(|| {
            self.chunks.push(None);
            self.chunks.len() - 1
        });
        self.chunks[key] = Some(chunk);
        self.changes.push((key, Some(part)));
        key
    }

    /// Takes a chunk out of the world, by the key `add` gave or its index in the last `load_world`. A key that holds
    /// nothing is ignored. The key may be given out again.
    pub fn remove(&mut self, key: usize) {
        let Some(old) = self.chunks.get_mut(key).and_then(Option::take) else { return };
        if !self.streamed {
            self.stream();
        }
        self.delete_chunk(old);
        self.changes.push((key, None));
    }

    /// Makes the moon's map a window, once, and binds what there is to it. Waits for the tracer.
    fn stream(&mut self) {
        self.streamed = true;
        self.tracer.work().stream();
        self.rebind_moon();
    }

    /// Takes a new `Look::heights`: the map becomes a window, and all is traced anew.
    fn set_heights(&mut self, heights: Option<Heights>) {
        (self.heights, self.streamed, self.lit) = (heights, true, None);
        self.tracer.work().set_range(heights);
        self.rebind_moon();
    }

    /// Takes a new `Look::lamps`: the lamps' image is made anew, and all the light traced again.
    fn set_limit(&mut self, limit: usize) {
        // Or what of the moon's map is still to go up would be lost with the frame.
        self.upload();
        // The new one first, or miniquad would take a reused name for one still bound.
        let old = std::mem::replace(&mut self.lantern, Lantern::new(&mut self.ctx, limit));
        self.ctx.delete_render_pass(old.pass);
        self.lit = None;
        self.rebind();
        let work = self.tracer.work();
        work.frame = None;
        // `aim` gives it the new number.
        work.light.lamps.hold(0);
        work.light.shade.resend();
    }

    /// Gives the GPU up for good, and has all of it traced again, on the CPU.
    fn fall_back(&mut self, why: String) {
        on_cpu(why);
        self.gpu = None;
        let work = self.tracer.work();
        work.light.fall_back();
        // The frame is forgotten, so that `relight` traces it again.
        (work.frame, work.redrawn) = (None, true);
        work.forget();
        work.light.lamps.drop_maps();
    }

    /// Puts the moon's map as the tracer has it in a new image.
    fn new_moon(&mut self) {
        // The new one first: given the old one's name, miniquad would think it still bound, and bind nothing.
        let new = moon_map(&mut self.ctx, &self.tracer.work().light);
        let old = std::mem::replace(&mut self.moon, new);
        if !self.gpu.as_mut().is_some_and(|gpu| gpu.release_moon(&mut self.ctx)) {
            self.ctx.delete_texture(old);
        }
    }

    /// Makes the image of the moon's map anew, for one of another size.
    fn rebind_moon(&mut self) {
        self.new_moon();
        let light = &mut self.tracer.work().light;
        // The heights the GPU drew went with the old one.
        light.shading.all = true;
        self.glazed = light.glazed;
        self.rebind();
    }

    /// How much of a chunk, by its key or its index in the last `load_world`, is drawn: 1 all of it (as loaded), 0
    /// none. Its solids dissolve and its glyphs shrink, but light is still traced from the whole world. A key that
    /// holds nothing is ignored.
    pub fn fade(&mut self, chunk: usize, shown: f32) {
        let Some(Some(chunk)) = self.chunks.get_mut(chunk) else { return };
        chunk.shown = held_shown(shown);
    }

    /// Rings spread from `at`, as from a step or a stone, wherever there is water: open water, if `at` is no higher
    /// over it than a wader's foot, and the puddles of `Weather::wet`. On dry land nothing is seen. `strength` goes up to 1;
    /// from 0.3 drops jump up too. Call it for each footfall, and for a wader's wake weakly every fifth of a unit.
    pub fn ripple(&mut self, at: Vec3, strength: f32) {
        self.rings.start(at, strength, self.drift.1);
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
        let began = Instant::now();
        self.upload_traced();
        self.profile.lap(Stage::Upload, began);
    }

    /// Takes the times of a trace not yet counted.
    fn count_trace(&mut self) {
        let Some(times) = self.tracer.work().times.take() else { return };
        for &(stage, _, part) in STAGES {
            if part == Side::Trace {
                self.profile.record(stage, times[stage as usize]);
            }
        }
    }

    fn upload_traced(&mut self) {
        let work = self.tracer.work();
        let Some(frame) = work.frame else { return };
        if std::mem::take(&mut work.redrawn) {
            self.ctx.texture_update(self.moon, &work.light.moon);
            work.light.shading.all = true;
        }
        for ((first, size), texels) in &work.patches {
            let [x, y, w, h] = [first.x, first.y, size.x, size.y].map(|n| n as i32);
            self.ctx.texture_update_part(self.moon, x, y, w, h, texels);
        }
        // Before what the GPU draws, which reads them.
        let lamps = work.light.lamps.uniforms();
        self.lantern.list(&mut self.ctx, &lamps, self.view);
        self.lantern.send(&mut self.ctx, work);
        // Over what has just been uploaded, or the CPU's mist and probes beside it.
        if let Some(gpu) = &mut self.gpu {
            if let Err(why) = gpu.light(&mut self.ctx, &mut self.profile, work, self.moon, &self.lantern) {
                self.fall_back(why);
            }
            return;
        }
        if frame.lamp.1 > 0.0 {
            self.ctx.texture_update(self.fog, &work.mist.texels);
        }
        let fine = probes::SIDE as i32;
        let across = probe_size().x as i32;
        self.ctx.texture_update_part(self.probes, 0, 0, across, fine, work.light.probe_texels());
        if frame.sun.is_some() {
            let deep = probe_size().y as i32 - fine;
            self.ctx.texture_update_part(self.probes, 0, fine, across, deep, &work.light.deep.texels);
        }
    }

    /// Puts the light traced since the last frame on the GPU, if it still fits `now`, or traces it at once. Waits for the
    /// tracer.
    fn relight(&mut self, now: Frame, actors: &Batch, still: &Batch, close: &Batch) -> Lit {
        let began = Instant::now();
        self.tracer.work();
        self.profile.lap(Stage::Wait, began);
        self.count_trace();
        self.upload();
        // The tracer is at home now.
        for (key, part) in self.changes.drain(..) {
            self.tracer.work().light.put(key, part);
        }
        // The first glass in a streamed world. What figures shade lies only in the patches, so they go up again.
        if self.tracer.work().light.glazed != self.glazed {
            self.rebind_moon();
            self.upload();
        }
        if !self.tracer.work().frame.is_some_and(|traced| traced.fits(&now)) {
            self.aim(now, actors, still, close);
            self.tracer.work().forget();
            let began = Instant::now();
            self.tracer.work().run();
            self.profile.lap(Stage::Wait, began);
            self.count_trace();
            self.upload();
        }
        let work = self.tracer.work();
        let (traced, light) = (work.frame.unwrap_or(now), &work.light);
        Lit {
            toward: light.toward,
            lamps: light.lamps.uniforms(),
            rings: self.rings.uniforms(now.time, |p| light.damp(p) > 0.98),
            span: if light.span > 0.0 { light.span } else { trace::MOON_SPAN },
            // Indoors the far haze has no night sky to take its colour from.
            haze: if traced.sun.is_some() { light.deep.open_over(traced.centre) } else { 1.0 },
            floors: [light.shade.floor(), light.floor(), light.deep.floor],
            heights: [light.low(), light.base, light.ground],
            first: light.first,
            wrap: light.first.rem_euclid(light.size.as_ivec2().max(IVec2::ONE)),
            falling: std::mem::take(&mut work.drops.glyphs),
            traced,
            since: now.time,
        }
    }

    /// Hands a frame and the figures in it to the tracer, with `Look::shadows` what lies still and the smoke too.
    fn aim(&mut self, frame: Frame, actors: &Batch, still: &Batch, close: &Batch) {
        let posed = |b: &Batch| b.instances.iter().map(|i| i.model.casts.len()).sum::<usize>();
        let count = |b: &Batch| {
            let solid = (b.indices.len() - b.shadowless.iter().map(|r| r.len()).sum::<usize>()) / 3;
            solid + posed(b)
        };
        let work = self.tracer.work();
        work.frame = Some(frame);
        work.lamps.clone_from(&self.lamps);
        work.light.lamps.hold(self.lantern.sheet.most as usize);
        let (hair, own) = hair_that_fits(actors, count(actors), FIGURE_TRIANGLES);
        let (fits, glows) = (own <= FIGURE_TRIANGLES, frame.glow > 0.0);
        work.figures.clear();
        work.smoke.clear();
        let mut lit = Vec::new();
        trace::sort_out(actors, hair, fits.then_some(&mut work.figures), glows.then_some(&mut lit));
        work.light.movers = glow::emitters(&lit);
        let before = work.figures.len() + if fits { posed(actors) } else { 0 };
        let room = frame.shadows && before + count(still) <= FIGURE_TRIANGLES;
        // The tracer bends them.
        work.posed.clear();
        for (b, casts) in [(actors, fits), (still, room), (close, false)] {
            if casts || glows {
                work.posed.extend(b.instances.iter().map(|one| (one.clone(), casts)));
            }
        }
        lit.clear();
        trace::sort_out(still, usize::MAX, room.then_some(&mut work.figures), glows.then_some(&mut lit));
        work.light.movers.extend(glow::emitters(&lit));
        if glows {
            work.light.movers.extend(glow::glowing(close));
        }
        if frame.shadows {
            work.smoke.extend(actors.soft.iter().chain(&still.soft).filter_map(Glyph::smoke));
        }
    }

    /// What is first met on the straight way between two points of the static world, for `Emitter::step`. The ground is
    /// taken to lie at height 0. The first call in a frame waits for the light to be traced: make it after what else
    /// the frame has to do.
    pub fn meets(&mut self, from: Vec3, to: Vec3) -> Option<Met> {
        let met = self.tracer.work().light.meets(from, to);
        met.map(|(at, normal, water)| Met { at, normal, water })
    }

    /// What the weather is and has left at `at`, a point on the ground of the static world: for the sound of a step, for
    /// who gets wet, for ground that is slow to walk. Like `meets` it waits for the light of this frame.
    pub fn underfoot(&mut self, at: Vec3) -> Underfoot {
        let weather = self.look.weather.held();
        let covered = self.meets(at + Vec3::Z * 0.3, at + Vec3::Z * COVER).is_some();
        weather::underfoot(&weather, self.look.puddles, at.truncate(), covered)
    }

    pub fn draw(&mut self, scene: &Scene, layers: &Layers) {
        let Layers { actors, still, close, ui } = layers;
        let began = Instant::now();
        let mut look = self.look;
        self.profile.step(&mut look);
        // Anti-aliasing draws everything but the words at twice the size; `compose` averages it down.
        // shortcut: `bright` takes four taps each way, so above 720 high it now skips pixels; add taps if small glows shimmer.
        let scale = if look.antialias { 2.0 } else { 1.0 };
        let window = scene.camera.screen;
        let camera = Camera { screen: window * scale, ..scene.camera };
        let screen = camera.screen;
        let grain = held(look.grain);
        let (wash, stroke) = held_look(look.wash, look.stroke);
        let broad = held_world(grain, look.world_grain);
        let figures = held_figures(grain, look.figures);
        let sized = (screen, vec3(grain, broad, figures.grain));
        if self.grids.as_ref().is_none_or(|(size, ..)| *size != sized) {
            if let Some((_, old, post)) = self.grids.take() {
                for pass in old.map(|g| g.pass).into_iter().chain(post.glow).chain([post.scene]) {
                    self.ctx.delete_render_pass(pass);
                }
            }
            let world_cell = cell_size(WORLD_CELL, screen.y, scale, broad);
            let letter_cell = cell_size(LETTER_CELL, screen.y, scale, grain);
            let world = self.grid(screen, world_cell, Vec2::ONE, FilterMode::Nearest);
            let figure_cell = cell_size(LETTER_CELL, screen.y, scale, figures.grain);
            let cells = [figure_cell, letter_cell, figure_cell, figure_cell, letter_cell];
            let [actor, still, near, mirror, upside] = cells.map(|cell| {
                let mut grid = self.grid(screen, cell, LETTER_TEXELS, FilterMode::Linear);
                grid.bindings.images.insert(2, self.shapes);
                grid.bindings.images.push(world.bindings.images[1]);
                grid
            });
            let post = self.post(screen);
            self.grids = Some((sized, [world, actor, still, near, mirror, upside], post));
        }

        let (sky, weather) = (look.sky.held(), look.weather.held());
        let since = (scene.time - self.drift.1).clamp(0.0, 0.25);
        self.drift = (self.drift.0 + weather.wind * since * DRIFT, scene.time);
        if std::mem::replace(&mut self.cut, scene.cut) != scene.cut {
            self.rings.clear();
            self.bent.forget();
        }
        let (bent, treads, trodden) = if look.plants {
            let walkers = self.walkers.iter().copied().chain([scene.player]);
            self.bent.follow(weather.wind, walkers, scene.camera.target.truncate(), scene.time)
        } else {
            self.bent.forget();
            (Vec2::ZERO, [[0.0; 4]; TREADS], 0)
        };

        let range = look.heights.and_then(Heights::held);
        if look.lamps != self.lantern.limit {
            self.set_limit(look.lamps);
        }
        if range != self.heights {
            self.set_heights(range);
        }

        // The light on screen is what was traced since the last frame, unless that no longer fits.
        let now = Frame {
            lamp: scene.lantern,
            colour: LAMP * look.lamp_tint,
            centre: scene.camera.target.truncate(),
            time: scene.time,
            cut: scene.cut,
            turn: scene.camera.turn,
            toward: sky.toward,
            weather,
            shadows: look.shadows,
            glow: held_amount(look.glow_light, 8.0, 0.0),
            glow_shadows: look.glow_shadows,
            height: scene.camera.target.z,
            ground: range.map_or(0.0, |_| scene.player.z),
            view: (window * 0.5 / scene.camera.pixels_per_unit()).min(Vec2::splat(40.0)),
            // What `lit()` gives for what comes straight from it.
            sun: look.deep.then(|| Vec3::new(0.30, 0.42, 0.72) * scene.moonlight * 0.6 * sky.direct * look.sky_tint),
        };
        // Between two traces, while the light is fresh, frames do not wait: they show the last one again.
        let still_good = |lit: &Lit| {
            let soon = now.time - lit.since < LATE && lit.traced.shadows == now.shadows;
            soon && lit.traced.fits(&now) && self.changes.is_empty() && !self.tracer.done()
        };
        let shafts = held_amount(look.shafts, 4.0, 0.0);
        self.view = (shafts > 0.0).then_some(scene.camera.turn);
        let held = self.lit.take().filter(still_good);
        let kept = held.is_some();
        let lit = held.unwrap_or_else(|| self.relight(now, actors, still, close));
        let Lit {
            traced,
            toward,
            lamps,
            rings: (rings, ringing),
            span,
            haze,
            floors,
            heights,
            first,
            wrap,
            falling,
            ..
        } = &lit;
        // The light is a frame late, the turn is not.
        if self.lantern.listed != self.view {
            self.lantern.list(&mut self.ctx, lamps, self.view);
        }
        let (lantern, radius) = traced.lamp;
        // A world taller than the usual map holds is also deeper than the usual depth range; with a range, deep
        // enough for all of it and for where the view is. Fixed steps in depth then keep their length in the world.
        let (stretch, nudge) = match range {
            None => (if *span > trace::MOON_SPAN { 3.0 } else { 1.0 }, 1.0),
            Some(r) => {
                let (seen, him) = (scene.camera.target.z, scene.player.z);
                let tall = r.high.max(seen).max(him) - r.low.min(seen).min(him);
                let stretch = ((4.0 * tall + 40.0) / 40.0).max(1.0);
                (stretch, 1.0 / stretch)
            }
        };
        let mut camera_depth = scene.camera.target.truncate().dot(scene.camera.away()) * 0.866;
        if range.is_some() {
            camera_depth -= scene.camera.target.z * 0.5;
        }
        let open = look.open.held();
        let shade = [traced.shadows as u8 as f32, floors[0], floors[1], floors[2]];

        // Scaled after snapping, so that characters keep their place whether anti-aliased or not.
        let origin = scene.camera.origin() * scale;
        let frame = Uniforms {
            view: [origin.x, origin.y, screen.x, screen.y],
            light: lantern.extend(radius).to_array(),
            player: scene.player.extend(camera.pixels_per_unit()).to_array(),
            mood: [scene.time, scene.moonlight, scene.dread, camera_depth],
            fx: [scene.memory, scene.cut_away, traced.centre.x, traced.centre.y],
            lamp: look.lamp_tint.extend(look.fog).to_array(),
            sky: look.sky_tint.extend(look.bloom).to_array(),
            turn: [scene.camera.turn.cos(), scene.camera.turn.sin(), 0.0, wash],
            // Read by the loose glyphs; 0 is the usual width.
            cell: [if stroke < 1.0 { stroke } else { 0.0 }, 0.0, 0.0, 0.0],
            toward: toward.extend(sky.clouds).to_array(),
            direct: sky.direct.extend(sky.face).to_array(),
            open: sky.open.extend(weather.wet).to_array(),
            wind: [weather.wind.x, weather.wind.y, self.drift.0.x, self.drift.0.y],
            snow: [weather.white, figures.shade, self.glazed as u8 as f32, *ringing as f32],
            window: first.as_vec2().extend(wrap.x as f32).extend(wrap.y as f32).to_array(),
            tall: [*span, stretch, 1.0 / stretch, traced.sun.is_some() as u8 as f32],
            hole: [open.at.x, open.at.y, open.radius, open.height],
            air: [open.amount, shafts, self.lantern.sheet.top as f32, *haze],
            tiles: self.lantern.tiles,
            rings: *rings,
            plants: [bent.x, bent.y, look.plants as u8 as f32, trodden as f32],
            treads,
            shade,
            span: [heights[0], heights[1], nudge, heights[2]],
            puddles: Puddles::uniform(look.puddles),
            grid: [0.0; 4],
        };
        let splashes = self.rings.drops(scene.time);
        // From here, or the time the card takes to copy all this would be counted as the light's.
        self.profile.gpu(Stage::Grids);
        // Before all else that binds the image of their joints.
        let him = camera.world_pixels(scene.player);
        let pins = Pins { camera, grid: him, cell: self.grids.as_ref().unwrap().1[1].cell };
        let crowds = self.bind_instances([actors, still, close], &pins);
        // Each figure by itself, and what lies between two.
        // shortcut: a draw for each, some 5 us; crowds are better drawn as instances, which take one for all.
        let mut runs = Vec::new();
        let mut from = 0;
        let all = actors.indices.len();
        for (at, run) in &actors.figures {
            // A game may have taken solids back since.
            let run = run.start.min(all)..run.end.min(all);
            let (nudge, mark) = pins.of(*at);
            runs.extend([(from..run.start, [0.0; 3]), (run.clone(), [nudge.x, nudge.y, mark])]);
            from = run.end;
        }
        runs.push((from..all, [0.0; 3]));
        runs.retain(|(run, _)| !run.is_empty());
        let actor_solids = self.lend_solids(actors);
        let actor_glyphs = self.bind_glyphs(&actors.glyphs, BufferUsage::Stream);
        let still_solids = self.lend_solids(still);
        let still_glyphs = self.bind_glyphs(&still.glyphs, BufferUsage::Stream);
        let close_solids = self.lend_solids(close);
        let framed = look.boughs && scene.cut_away > 0.0;
        let over = if framed { foreground(&camera, scene.time) } else { Vec::new() };
        let over_glyphs = self.bind_glyphs(&over, BufferUsage::Stream);
        let ui_glyphs = self.bind_glyphs(&ui.glyphs, BufferUsage::Stream);
        let rain_glyphs = self.bind_glyphs(falling, BufferUsage::Stream);
        let splash_glyphs = self.bind_glyphs(&splashes, BufferUsage::Stream);
        // Farthest first, and what shines over all that is lit.
        let (into, soft) = (scene.camera.away(), actors.soft.iter().chain(&still.soft));
        let far = |g: &Glyph| g.pos.truncate().dot(into) * 0.866 - g.pos.z * 0.5;
        let soft =
            soft_order(soft.copied().collect(), far).map(|g| (self.bind_glyphs(&g, BufferUsage::Stream), g.len()));

        let (ctx, profile) = (&mut self.ctx, &mut self.profile);
        let (_, grids, post) = self.grids.as_ref().unwrap();
        let chunks = || self.chunks.iter().flatten();
        let sees = |c: &Chunk, at: Vec2| {
            let low = range.map_or(0.0, |_| c.low);
            scene.camera.sees_up_to(at, c.radius, (low, c.tall - low))
        };
        let visible: Vec<&Chunk> = chunks().filter(|c| sees(c, c.centre)).collect();
        // What stands up mirrors downwards, so its image reaches the window from above it.
        let up = scene.camera.away() * 2.0;
        let mirrored: Vec<&Chunk> = chunks().filter(|c| sees(c, c.centre - up * c.tall)).collect();
        // Snapping the grid to whole cells pins characters to the world instead of the window. The actor
        // grid is pinned to the player instead, so he is sampled the same way wherever he walks.
        let exact = camera.exact_origin();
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
        let used = |i: &usize| match i {
            3 => !(close.indices.is_empty() && close.instances.is_empty()),
            4 | 5 => wet,
            _ => true,
        };
        let layer = |i: usize| [0.0, 1.0, 1.0, 1.0, 2.0, 3.0][i];
        for i in (0..6).filter(used) {
            let (grid, (corner, first, _)) = (&grids[i], snapped[i]);
            ctx.begin_pass(Some(grid.pass), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
            ctx.apply_pipeline(&self.solid);
            let texels = if i > 0 { LETTER_TEXELS } else { Vec2::ONE };
            // `kind` 2 marks the world's finely lettered solids.
            let begin =
                |ctx: &mut Context, layer: f32, bindings: &Bindings, shown: f32, kind: f32, [x, y, mark]: [f32; 3]| {
                    ctx.apply_bindings(bindings);
                    ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                        view: [corner.x, corner.y, grid.pixels.x, grid.pixels.y],
                        // Thinned contact shadows are pinned texel by texel.
                        grid: [first.x * texels.x, first.y * texels.y, layer, kind],
                        turn: faded(frame.turn, shown),
                        cell: [0.0, x, y, mark],
                        ..frame
                    }));
                };
            let mut draw = |bindings: &Bindings, count, shown, kind| {
                begin(ctx, layer(i), bindings, shown, kind, [0.0; 3]);
                ctx.draw(0, count, 1);
            };
            match i {
                0 => visible.iter().for_each(|c| draw(&c.solids, c.indices, c.shown, 0.0)),
                1 | 4 => {
                    for (run, pin) in &runs {
                        begin(ctx, layer(i), &actor_solids, 1.0, 0.0, *pin);
                        ctx.draw(run.start as i32, run.len() as i32, 1);
                    }
                }
                5 => {
                    mirrored.iter().for_each(|c| draw(&c.solids, c.indices, c.shown, 0.0));
                    begin(ctx, layer(4), &still_solids, 1.0, 0.0, [0.0; 3]);
                    ctx.draw(0, still.indices.len() as i32, 1);
                }
                2 => {
                    draw(&still_solids, still.indices.len() as i32, 1.0, 0.0);
                    // What the world asks to have written finely goes onto the same small grid.
                    visible.iter().filter(|c| c.fine).for_each(|c| draw(&c.solids, c.indices, c.shown, 2.0));
                }
                _ => draw(&close_solids, close.indices.len() as i32, 1.0, 0.0),
            }
            let (crowds, layer) = match i {
                0 => (&[][..], 0.0),
                1 | 4 => (&crowds[0][..], layer(i)),
                2 => (&crowds[1][..], layer(i)),
                5 => (&crowds[1][..], layer(4)),
                _ => (&crowds[2][..], layer(i)),
            };
            for crowd in crowds {
                ctx.apply_pipeline(&crowd.pipeline);
                begin(ctx, layer, &crowd.bindings, 1.0, 0.0, [0.0; 3]);
                ctx.draw(0, crowd.indices, crowd.count);
            }
            ctx.end_render_pass();
        }

        profile.gpu(Stage::Scene);
        ctx.begin_pass(Some(post.scene), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
        ctx.apply_pipeline(&self.cells);
        // What is mirrored goes twice, first only its depth: it is seen through, and would show what lies behind it.
        let depths = [(5, 4.0), (4, 4.0)];
        let laid = [0, 5, 4, 1, 2, 3].map(|i| (i, layer(i)));
        for (i, layer) in laid[..1].iter().chain(&depths).chain(&laid[1..]).copied().filter(|(i, _)| used(i)) {
            let (grid, (_, first, scroll)) = (&grids[i], snapped[i]);
            if i == 4 {
                ctx.apply_pipeline(&self.glyph);
                for c in &mirrored {
                    ctx.apply_bindings(&c.reeds);
                    let turn = faded(frame.turn, c.shown);
                    ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                        grid: [0.0, 0.0, layer.max(3.0), 0.0],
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
                // These must not hide each other.
                test_depth_only(true);
                for c in &visible {
                    ctx.apply_bindings(&c.water);
                    ctx.apply_uniforms(UniformsSource::table(&Uniforms { turn: faded(frame.turn, c.shown), ..frame }));
                    ctx.draw(0, 6, c.water_count);
                }
                test_depth_only(false);
                ctx.apply_pipeline(&self.letters);
            }
            ctx.apply_bindings(&grid.bindings);
            ctx.apply_uniforms(UniformsSource::table(&Uniforms {
                // `on_water()` in `letters.frag` finds the world's cell from the scale and the window's height,
                // which the world's grain stretches as `cell_size` does.
                view: [origin.x, origin.y, scale, window.y * broad],
                cell: [grid.cell.x, grid.cell.y, scroll.x, scroll.y],
                grid: [first.x, first.y, layer, (i == 3) as u8 as f32],
                // Actors, close-ups and their mirror image.
                turn: if matches!(i, 1 | 3 | 4) { thinned(frame.turn, figures.wash) } else { frame.turn },
                ..frame
            }));
            ctx.draw(0, 6, 1);
        }
        profile.gpu(Stage::Glyphs);
        ctx.apply_pipeline(&self.glyph);
        // The last number is `u_grid.w` to `glyph.vert`: 0 the world's, 1 what moves, 3 rain and snow, 4 drops off water.
        let moving = [(&actor_glyphs, actors.glyphs.len()), (&still_glyphs, still.glyphs.len())];
        let moving = moving.map(|(bindings, count)| (bindings, count as i32, 1.0, 1.0));
        let world = visible.iter().map(|c| (&c.glyphs, c.glyph_count, c.shown, 0.0));
        let weathered =
            [(&rain_glyphs, falling.len() as i32, 1.0, 3.0), (&splash_glyphs, splashes.len() as i32, 1.0, 4.0)];
        for (bindings, count, shown, kind) in world.chain(moving).chain(weathered) {
            ctx.apply_bindings(bindings);
            let turn = faded(frame.turn, shown);
            ctx.apply_uniforms(UniformsSource::table(&Uniforms { grid: [0.0, 0.0, 0.0, kind], turn, ..frame }));
            ctx.draw(0, 6, count);
        }
        for ((bindings, count), pipeline) in soft.iter().zip(&self.soft).filter(|((_, count), _)| *count > 0) {
            ctx.apply_pipeline(pipeline);
            test_depth_only(true);
            ctx.apply_bindings(bindings);
            ctx.apply_uniforms(UniformsSource::table(&Uniforms { grid: [0.0, 0.0, 0.0, 5.0], ..frame }));
            ctx.draw(0, 6, *count as i32);
            test_depth_only(false);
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
        profile.gpu(Stage::Bloom);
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
        profile.gpu(Stage::Window);
        ctx.begin_default_pass(PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        ctx.apply_pipeline(&self.compose);
        ctx.apply_bindings(&post.compose);
        let (cell, grid) = look.slice.uniforms();
        let (fx, dark) = look.shade.uniforms();
        let cell = [cell[0], cell[1], dark, 0.0];
        ctx.apply_uniforms(UniformsSource::table(&Uniforms { cell, grid, fx, ..plain }));
        ctx.draw(0, 6, 1);
        ctx.apply_pipeline(&self.ui);
        ctx.apply_bindings(&ui_glyphs);
        ctx.apply_uniforms(UniformsSource::table(&plain));
        ctx.draw(0, 6, ui.glyphs.len() as i32);
        ctx.end_render_pass();
        profile.gpu_end();
        ctx.commit_frame();

        for buffer in [
            actor_glyphs.vertex_buffers[1],
            still_glyphs.vertex_buffers[1],
            over_glyphs.vertex_buffers[1],
            ui_glyphs.vertex_buffers[1],
            rain_glyphs.vertex_buffers[1],
            splash_glyphs.vertex_buffers[1],
            soft[0].0.vertex_buffers[1],
            soft[1].0.vertex_buffers[1],
        ]
        .into_iter()
        .chain(crowds.iter().flatten().map(|crowd| *crowd.bindings.vertex_buffers.last().unwrap()))
        {
            ctx.delete_buffer(buffer);
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.frames += 1;
        }
        [&actor_solids, &still_solids, &close_solids].into_iter().for_each(|lent| self.give_back(lent));
        self.lit = Some(lit);
        // Traced while this frame waits for the screen, and used in the next, or the first after that to find it done.
        if !kept {
            self.aim(now, actors, still, close);
            self.tracer.start();
        }
        self.profile.drawn(began);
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
    use glam::vec3;

    #[test]
    fn heads_of_hair_lose_their_shadows_before_figures_do() {
        let b = Batch { hair: vec![0..30, 60..120, 120..150], ..Default::default() };
        // Of 100 triangles 10, 20 and 10 are hair.
        for (most, kept) in [(100, (3, 100)), (99, (2, 90)), (90, (2, 90)), (89, (1, 70)), (10, (0, 60))] {
            assert_eq!(hair_that_fits(&b, 100, most), kept, "{most}");
        }
    }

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
    fn a_piece_can_be_made_on_another_thread() {
        fn send<T: Send>() {}
        send::<Piece>();
    }

    #[test]
    fn what_is_faded_is_held_between_none_and_all() {
        assert_eq!([-1.0, 0.25, 7.0, f32::NAN].map(held_shown), [0.0, 0.25, 1.0, 1.0]);
        assert_eq!(faded([1.0, 0.0, 0.0, 0.0], 0.25), [1.0, 0.0, 0.75, 0.0]);
    }

    #[test]
    fn figures_are_held_and_the_default_changes_nothing() {
        let usual = held_figures(0.7, Figures::default());
        assert_eq!(usual, Figures { grain: 0.7, wash: 1.0, shade: 0.0 });
        let odd = held_figures(0.7, Figures { grain: 0.1, wash: f32::NAN, shade: 7.0 });
        assert_eq!(odd, Figures { grain: GRAIN.0, wash: 1.0, shade: 1.0 });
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
    fn the_sky_and_weather_are_held_and_none_changes_the_usual() {
        assert_eq!((Sky::default().held(), Weather::default().held()), (Sky::default(), Weather::default()));
        for none in [Vec3::ZERO, Vec3::splat(f32::NAN), Vec3::splat(f32::INFINITY), Vec3::NEG_Z] {
            assert_eq!(held_toward(none), trace::MOON, "{none}");
        }
        // Too low, or under the ground: raised, the same way round.
        for low in [vec3(3.0, 4.0, 0.0), vec3(3.0, 4.0, -9.0)] {
            let held = held_toward(low);
            assert!((held.z - LOWEST).abs() < 1e-6 && (held.length() - 1.0).abs() < 1e-6, "{held}");
            assert!((held.y / held.x - 4.0 / 3.0).abs() < 1e-5);
        }
        assert_eq!(held_toward(vec3(0.0, 0.0, 5.0)), Vec3::Z);
        let wild = Sky { direct: vec3(-1.0, f32::NAN, 99.0), face: 9.0, clouds: f32::NAN, ..Default::default() };
        let held = wild.held();
        assert_eq!((held.direct, held.face, held.clouds), (vec3(0.0, 1.0, BRIGHTEST), 1.0, 0.0));
        let storm = Weather { rain: 7.0, snow: -1.0, wet: f32::NAN, white: 0.5, wind: vec2(30.0, 40.0) }.held();
        assert_eq!((storm.rain, storm.snow, storm.wet, storm.white), (1.0, 0.0, 0.0, 0.5));
        assert!((storm.wind.length() - 2.0).abs() < 1e-5);
        assert_eq!(Weather { wind: vec2(f32::NAN, 0.0), ..storm }.held().wind, Vec2::ZERO);
    }

    #[test]
    fn the_opening_is_held_and_none_changes_the_usual() {
        assert_eq!(
            (Look::default().open.held(), Look::default().shafts, Look::default().deep),
            (Open::default(), 0.0, false)
        );
        let wild = Open { at: vec2(3.0, 4.0), radius: -2.0, height: f32::NAN, amount: 7.0 }.held();
        assert_eq!(wild, Open { at: vec2(3.0, 4.0), radius: 0.0, height: 0.0, amount: 1.0 });
        assert_eq!(Open { at: vec2(f32::NAN, 0.0), ..wild }.held(), Open::default());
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

    #[test]
    fn no_program_reads_more_images_than_a_pipeline_is_sure_of() {
        assert!(programs().iter().all(|p| p.images.len() <= 5));
    }

    /// Blocks of every kind of stuff round (8, 8), in three chunks, the last so large that the trees' image must grow.
    // Not on macOS, from here on: `metal.rs` cannot read a texture back.
    #[cfg(not(target_os = "macos"))]
    fn yard() -> Vec<(Vec2, Batch)> {
        use crate::mesh::Material;
        let mut near = Batch::default();
        near.sheet(Vec2::ZERO, 16.0, 16, Material::Ground, |p| (if p.x > 11.0 { -0.3 } else { 0.0 }, Vec3::ONE));
        near.sheet(vec2(11.0, 0.0), 5.0, 1, Material::Water, |_| (-0.1, Vec3::ONE));
        near.block(vec3(10.0, 8.0, 1.0), vec3(0.3, 1.0, 1.0), 0.3, vec3(0.8, 0.2, 0.1), Material::Stone);
        near.block(vec3(6.0, 6.0, 0.8), Vec3::splat(0.5), 0.7, vec3(0.3, 0.6, 0.2), Material::Wood);
        near.block(vec3(8.0, 11.0, 1.0), vec3(1.0, 0.05, 1.0), 0.0, vec3(0.9, 0.9, 0.8), Material::Paper);
        near.block(vec3(5.0, 9.0, 1.0), vec3(0.05, 1.0, 1.0), 0.0, vec3(0.2, 0.5, 1.0), Material::Glass);
        near.block(vec3(7.0, 7.5, 0.4), Vec3::splat(0.25), 0.2, vec3(1.0, 0.5, 0.1), Material::Glow);
        near.block(vec3(10.45, 8.0, 0.8), vec3(0.05, 0.3, 0.3), 0.3, vec3(0.2, 1.0, 0.4), Material::Glow);
        let mut roof = Batch::default();
        roof.block(vec3(8.0, 4.0, 1.0), Vec3::splat(0.15), 0.0, vec3(0.3, 0.4, 1.0), Material::Glow);
        roof.block(vec3(8.0, 4.0, 2.4), vec3(2.0, 1.5, 0.1), 0.0, vec3(0.7, 0.7, 0.7), Material::Wood);
        let mut many = Batch::default();
        let mut rng = Rng::new(5);
        for _ in 0..3000 {
            let at = vec3(rng.range(0.0, 16.0), rng.range(13.0, 16.0), rng.range(0.1, 2.0));
            many.block(at, Vec3::splat(0.08), rng.range(0.0, 3.0), Vec3::splat(0.5), Material::Stone);
        }
        vec![(vec2(8.0, 8.0), near), (vec2(8.0, 4.0), roof), (vec2(8.0, 14.0), many)]
    }

    /// The share of a map's texels whose two distances agree to 0.02 units.
    #[cfg(not(target_os = "macos"))]
    fn near_alike(gpu: &[u8], cpu: &[u8], scale: f32) -> f32 {
        let read = |t: &[u8], at: usize| u16::from_be_bytes([t[at], t[at + 1]]) as f32 / 65535.0 * scale;
        let alike = gpu.as_chunks::<4>().0.iter().zip(cpu.as_chunks::<4>().0);
        let count = alike.filter(|(g, c)| [0, 2].iter().all(|&at| (read(*g, at) - read(*c, at)).abs() <= 0.02)).count();
        count as f32 * 4.0 / cpu.len() as f32
    }

    /// The share of bytes within 3 of each other, and the farthest apart.
    #[cfg(not(target_os = "macos"))]
    fn alike(gpu: &[u8], cpu: &[u8]) -> (f32, u8) {
        let off: Vec<u8> = gpu.iter().zip(cpu).map(|(g, c)| g.abs_diff(*c)).collect();
        let within = off.iter().filter(|&&d| d <= 3).count() as f32 / cpu.len() as f32;
        (within, off.iter().copied().max().unwrap_or(0))
    }

    /// The least share, of any square of 32 texels a side, that agrees: a tile left undrawn or drawn late shows.
    /// Heights in RG are compared to 0.02 units, B and A to the byte.
    #[cfg(not(target_os = "macos"))]
    fn maps_alike(gpu: &[u8], cpu: &[u8], wide: usize, span: f32, settled: &[bool]) -> f32 {
        let read = |t: &[u8]| u16::from_be_bytes([t[0], t[1]]) as f32 / 65535.0 * span;
        let mut bad = std::collections::HashMap::new();
        for (i, (g, c)) in gpu.as_chunks::<4>().0.iter().zip(cpu.as_chunks::<4>().0).enumerate() {
            if settled[i % settled.len()] && ((read(g) - read(c)).abs() > 0.02 || g[2..] != c[2..]) {
                *bad.entry((i % wide / 32, i / wide / 32)).or_insert(0u32) += 1;
            }
        }
        1.0 - bad.values().copied().max().unwrap_or(0) as f32 / 1024.0
    }

    #[cfg(not(target_os = "macos"))]
    fn read(r: &mut Renderer, id: TextureId, size: UVec2) -> Vec<u8> {
        let mut bytes = vec![0; size.element_product() as usize * 4];
        r.ctx.texture_read_pixels(id, &mut bytes);
        bytes
    }

    /// The four products of a trace of light, as bytes.
    #[cfg(not(target_os = "macos"))]
    struct Seen {
        moon: Vec<u8>,
        /// The lantern's and the lamps': slot, how far it reaches, its map and its panes'.
        maps: Vec<(usize, f32, [Vec<u8>; 2])>,
        cast: Vec<u8>,
        mist: Vec<u8>,
        /// The fine block and the coarse one.
        probes: [Vec<u8>; 2],
    }

    /// The size of the moon's image, as `moon_map` makes it.
    #[cfg(not(target_os = "macos"))]
    fn moon_texels(light: &Light) -> UVec2 {
        light.size * uvec2(1, 1 + light.glazed as u32)
    }

    /// The lantern and every lamp that stands: slot and reach.
    #[cfg(not(target_os = "macos"))]
    fn slots(light: &Light) -> Vec<(usize, f32)> {
        let lamps = light.lamps.stand().map(|(slot, _, reach)| (slot, reach));
        [(0, trace::LANTERN_FAR)].into_iter().chain(lamps).collect()
    }

    #[cfg(not(target_os = "macos"))]
    fn map_wide(light: &Light) -> UVec2 {
        trace::LANTERN_SIZE * if light.lamps.fine { trace::FINER as u32 } else { 1 }
    }

    /// What the renderer's images hold.
    #[cfg(not(target_os = "macos"))]
    fn on_screen(r: &mut Renderer) -> Seen {
        let light = &r.tracer.work().light;
        let (moon_size, slots, [w, h]) =
            (moon_texels(light), slots(light), map_wide(light).to_array().map(|n| n as usize));
        let moon = read(r, r.moon, moon_size);
        let size = r.lantern.sheet.size();
        let all = read(r, r.lantern.id, size);
        let rect = |at: UVec2, w: usize, h: usize| {
            let at = at.as_usizevec2();
            let rows = all.chunks(size.x as usize * 4).skip(at.y).take(h);
            rows.flat_map(|row| &row[at.x * 4..][..w * 4]).copied().collect::<Vec<u8>>()
        };
        let maps = slots.into_iter().map(|(slot, reach)| {
            let at = r.lantern.sheet.block(slot as u32);
            (slot, reach, [0, 1].map(|panes| rect(at + uvec2(0, panes * Sheet::MAP.y), w, h)))
        });
        let maps = maps.collect();
        let cast = rect(UVec2::ZERO, shade::CAST_SIDE, shade::CAST_SIDE);
        let mist = read(r, r.fog, UVec2::splat(fog::SIDE as u32));
        let mut fine = read(r, r.probes, probe_size());
        let coarse = fine.split_off(probes::SIDE * probe_size().x as usize * 4);
        Seen { moon, maps, cast, mist, probes: [fine, coarse] }
    }

    /// The same where `work` keeps it, `moon` being the moon's map as an image would hold it.
    #[cfg(not(target_os = "macos"))]
    fn traced(work: &mut crate::tracer::Work, moon: Vec<u8>) -> Seen {
        let area = map_wide(&work.light).element_product() as usize * 4;
        let slots = slots(&work.light);
        let lit = work.light.lamps.lit();
        assert_eq!(slots.len(), 1 + lit.len());
        let all = [work.light.lantern.as_slice()].into_iter().chain(lit.iter().map(|lamp| lamp.map));
        let held = |map: &[u8], panes: usize| map[panes * area..][..area].to_vec();
        let maps = slots.into_iter().zip(all).map(|((slot, reach), map)| (slot, reach, [0, 1].map(|p| held(map, p))));
        let maps = maps.collect();
        let (cast, mist) = (work.light.shade.cast.clone(), work.mist.texels.to_vec());
        let probes = [work.light.probe_texels().to_vec(), work.light.deep.texels.to_vec()];
        Seen { moon, maps, cast, mist, probes }
    }

    /// Writes patches of a map `wide` texels wide over `map`.
    #[cfg(not(target_os = "macos"))]
    fn lay<'a>(map: &mut [u8], wide: usize, patches: impl IntoIterator<Item = &'a ((UVec2, UVec2), Vec<u8>)>) {
        for ((at, size), texels) in patches {
            for (y, row) in texels.chunks(size.x as usize * 4).enumerate() {
                let start = ((at.y as usize + y) * wide + at.x as usize) * 4;
                map[start..][..row.len()].copy_from_slice(row);
            }
        }
    }

    /// Gives the tracer what streaming has changed, as `relight` does.
    #[cfg(not(target_os = "macos"))]
    fn take_changes(r: &mut Renderer) {
        let changes = std::mem::take(&mut r.changes);
        changes.into_iter().for_each(|(key, part)| r.tracer.work().light.put(key, part));
    }

    /// The moon's map the renderer holds against one traced here for the same light, the figures' shadows on it
    /// without `Look::shadows`, and with it their own map.
    /// `stale`: a chunk has changed under a whole map, which only a window traces again.
    #[cfg(not(target_os = "macos"))]
    fn sky_alike(r: &mut Renderer, frame: Frame, stale: bool, what: &str) -> Vec<u8> {
        let work = r.tracer.work();
        let (mut expected, settled) = work.light.traced_here();
        let wide = work.light.size.x as usize;
        if !frame.shadows {
            let rect = work.rects[1].expect("the figures shade the ground");
            let own = std::mem::replace(&mut work.light.moon, expected);
            let parts = work.light.patches(rect, work.stood.as_ref());
            expected = std::mem::replace(&mut work.light.moon, own);
            lay(&mut expected, wide, &parts);
        }
        let span = work.light.span;
        let size = moon_texels(&work.light);
        let moon = read(r, r.moon, size);
        let least = maps_alike(&moon, &expected, wide, span, &settled);
        assert!(stale || least >= 0.95, "{what}: moon's map, {least} of its worst tile");
        assert!(expected.as_chunks::<4>().0.iter().any(|t| t[0] > 0), "{what}: nothing shades the ground");
        if frame.shadows {
            let work = r.tracer.work();
            let (plane, figures) = (work.light.plane(), work.stood.as_ref().unwrap());
            let (side, top) = (shade::CAST_SIDE, figures.hi().z + 0.1);
            let centre = work.light.cast_centre(frame.centre);
            let first = (centre / shade::CAST_TEXEL).floor().as_ivec2() - side as i32 / 2;
            let span = plane.span;
            let mut expected = work.light.shade.cast.clone();
            for (i, texel) in expected.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let p = IVec2::new((i % side) as i32, (i / side) as i32);
                let at = first + (p - first).rem_euclid(IVec2::splat(side as i32));
                let low = trace::height(&[figures], (at.as_vec2() + 0.5) * shade::CAST_TEXEL, top, plane);
                texel[..2].copy_from_slice(&trace::sixteen((low - plane.low) / span));
            }
            let size = r.lantern.sheet.size();
            let maps = read(r, r.lantern.id, size);
            let rows = maps.chunks(size.x as usize * 4).take(side);
            let cast: Vec<u8> = rows.flat_map(|row| &row[..side * 4]).copied().collect();
            let least = maps_alike(&cast, &expected, side, span, &[true]);
            assert!(least >= 0.95, "{what}: figures' map, {least} of its worst tile");
            assert!(expected.as_chunks::<4>().0.iter().any(|t| t[0] > 0), "{what}: figures cast nothing");
        }
        moon
    }

    #[cfg(not(target_os = "macos"))]
    fn both_ways(heights: Option<Heights>) {
        use crate::mesh::Material;
        use crate::tracer::Work;
        let mut chunks = yard();
        let mut r = Renderer::new();
        assert!(r.tracer.work().light.gpu, "no GPU to compare with");
        r.look.heights = heights;
        r.load_world(&chunks);
        let mut cpu = Work::default();
        cpu.load(Light::lit_within(&chunks, trace::MOON, false, heights));
        // More lamps than usual: the image is made anew for them, and they take turns at their maps.
        r.set_limit(9);
        for work in [&mut cpu, r.tracer.work()] {
            work.light.lamps.hold(9);
        }
        let figure = |x: f32| {
            let mut b = Batch::default();
            b.block(vec3(x, 8.5, 0.6), vec3(0.2, 0.2, 0.6), 0.4, Vec3::ONE, crate::mesh::Material::Wood);
            trace::solids(&b)
        };
        let smoke = vec![(vec3(6.5, 8.0, 1.2), 0.8, 0.9)];
        // The moon's map as the CPU path's renderer would hold it.
        let mut seen = cpu.light.moon.clone();
        let lamps = vec![
            Lamp { at: vec3(9.0, 6.0, 1.5), radius: 6.0, color: vec3(0.2, 0.8, 1.0) },
            Lamp { at: vec3(4.0, 10.0, 1.2), radius: 5.0, color: vec3(1.0, 0.3, 0.3) },
            Lamp { at: vec3(6.0, 6.0, 1.6), radius: 4.0, color: vec3(0.3, 1.0, 0.3) },
            Lamp { at: vec3(11.0, 10.0, 1.4), radius: 5.0, color: vec3(1.0, 0.8, 0.2) },
            Lamp { at: vec3(5.0, 8.0, 1.8), radius: 4.0, color: vec3(0.8, 0.2, 1.0) },
            Lamp { at: vec3(12.0, 7.0, 1.2), radius: 4.0, color: vec3(0.2, 0.9, 0.8) },
            Lamp { at: vec3(7.0, 12.0, 1.5), radius: 5.0, color: vec3(0.9, 0.9, 0.9) },
            Lamp { at: vec3(10.0, 12.0, 1.7), radius: 4.0, color: vec3(1.0, 0.5, 0.1) },
            Lamp { at: vec3(3.0, 5.0, 1.3), radius: 6.0, color: vec3(0.3, 0.5, 1.0) },
        ];
        let mut time = 0.0;
        // As loaded, with the finer maps, without the roof, with another in its place, and then streamed: a chunk
        // taken away and one added, which makes the great light's map a window that wraps round.
        for phase in 0..6 {
            let shadows = phase == 1;
            if phase >= 4 {
                if phase == 4 {
                    // As the renderer does, which a range has made a window already: streaming again would trace
                    // every probe anew here and only those near the chunk there.
                    if !r.streamed {
                        cpu.stream();
                    }
                    r.remove(1);
                    cpu.light.put(1, None);
                    seen = cpu.light.moon.clone();
                } else {
                    let wall = || {
                        let mut b = Batch::default();
                        b.block(vec3(10.0, 5.0, 1.0), vec3(0.2, 1.0, 1.0), 0.0, Vec3::ONE, crate::mesh::Material::Wood);
                        b
                    };
                    let key = r.add(Piece::new(vec2(10.0, 5.0), wall()));
                    cpu.light.put(key, Some(Part::new(&wall())));
                }
                take_changes(&mut r);
            } else if phase >= 2 {
                let other = (phase == 3).then(|| {
                    let mut b = Batch::default();
                    b.block(vec3(9.0, 9.0, 2.0), vec3(1.0, 1.0, 0.1), 0.0, Vec3::ONE, crate::mesh::Material::Wood);
                    chunks[1].1 = b;
                    Part::new(&chunks[1].1)
                });
                let part = (phase == 3).then(|| Part::new(&chunks[1].1));
                cpu.light.put(1, other);
                r.tracer.work().light.put(1, part);
            }
            let mut last = None;
            for step in 0..90 {
                time += 1.0 / 60.0;
                let frame = Frame {
                    lamp: (vec3(8.0, 8.0, 1.0), 7.0),
                    colour: LAMP,
                    centre: vec2(8.0, 8.0),
                    time,
                    toward: trace::MOON,
                    shadows,
                    sun: Some(vec3(0.3, 0.4, 0.7)),
                    glow: 2.0,
                    glow_shadows: phase % 2 == 1,
                    ..Default::default()
                };
                // Walking, and then still for the light to settle.
                let x = 7.5 + ((60 - step.min(60)) as f32 * 0.1).sin();
                for work in [&mut cpu, r.tracer.work()] {
                    work.frame = Some(frame);
                    work.lamps.clone_from(&lamps);
                    // As if a part of the figure glowed, which shades all but the light of what glows.
                    let mut body = Batch::default();
                    if phase < 4 {
                        body.block(vec3(x, 8.0, 0.9), Vec3::splat(0.3), 0.0, Vec3::ONE, Material::Glow);
                    }
                    work.figures = figure(x);
                    trace::sort_out(&body, usize::MAX, Some(&mut work.figures), None);
                    let mut eyes = Batch::default();
                    eyes.block(vec3(x, 8.5, 1.4), Vec3::splat(0.1), 0.0, vec3(1.0, 0.2, 0.9), Material::Glow);
                    work.light.movers = glow::glowing(&eyes);
                    work.smoke.clone_from(&smoke);
                    work.run();
                }
                if std::mem::take(&mut cpu.redrawn) {
                    seen = cpu.light.moon.clone();
                }
                lay(&mut seen, cpu.light.size.x as usize, &cpu.patches);
                r.upload();
                last = Some(frame);
            }
            let moon = sky_alike(&mut r, last.unwrap(), phase == 2 || phase == 3, &format!("phase {phase}"));
            // A window of the CPU's may still be on its way; a whole map is not.
            if phase < 4 {
                let settled = [true];
                let least = maps_alike(&moon, &seen, cpu.light.size.x as usize, cpu.light.span, &settled);
                println!("phase {phase} moon: {:.3}% of its worst tile alike with the CPU's", least * 100.0);
                assert!(least >= 0.95, "phase {phase} moon against the CPU's: {least}");
            }
            let (gpu, cpu) = (on_screen(&mut r), traced(&mut cpu, seen.clone()));
            assert_eq!(cpu.maps.len(), 1 + lamps.len());
            for ((at, scale, cpu), (_, _, gpu)) in cpu.maps.iter().zip(&gpu.maps) {
                for panes in 0..2 {
                    let (gpu, cpu) = (&gpu[panes], &cpu[panes]);
                    let share = near_alike(gpu, cpu, *scale);
                    // Of the panes' rows BA is a colour, so it must be the same to the byte.
                    println!("phase {phase} map {at} panes {panes}: {:.3}% of texels alike", share * 100.0);
                    assert!(share >= 0.995, "phase {phase} map {at} panes {panes}: {share}");
                    // Or two empty maps would pass for alike.
                    assert!(panes == 1 || cpu.iter().any(|&b| b != 255), "nothing is in map {at}");
                }
            }
            let (share, worst) = alike(&gpu.mist, &cpu.mist);
            println!("phase {phase} mist: {:.3}% within 3, worst {worst}", share * 100.0);
            assert!(share >= 0.995 && gpu.mist.iter().any(|&b| b > 8), "mist {share}");
            for ((name, gpu), cpu) in ["fine", "coarse"].into_iter().zip(&gpu.probes).zip(&cpu.probes) {
                let (share, worst) = alike(gpu, cpu);
                println!("phase {phase} {name} probes: {:.3}% within 3, worst {worst}", share * 100.0);
                let least = if name == "coarse" { 1.0 } else { 0.995 };
                assert!(share >= least && gpu.iter().step_by(4).any(|&b| b > 8), "{name} probes {share}");
            }
        }
        // The streamed world now walked over, under a turning light, with chunks coming and going, and a leap: every
        // frame must hold what tracing here would, or something flashes.
        let (mut key, mut turns, mut was) = (None, 0, trace::MOON);
        let mut angle = 0.0;
        for step in 0..90 {
            time += 1.0 / 60.0;
            if step == 20 {
                let mut b = Batch::default();
                b.block(vec3(14.0, 9.0, 2.0), vec3(0.5, 0.5, 2.0), 0.0, Vec3::ONE, crate::mesh::Material::Wood);
                b.block(
                    vec3(12.0, 10.0, 1.0),
                    vec3(0.05, 1.0, 1.0),
                    0.0,
                    vec3(1.0, 0.5, 0.2),
                    crate::mesh::Material::Glass,
                );
                key = Some(r.add(Piece::new(vec2(13.0, 9.0), b)));
            } else if step == 55 {
                r.remove(key.unwrap());
            }
            take_changes(&mut r);
            angle += if step == 70 { 0.5 } else { 0.01 };
            let turn = glam::Quat::from_rotation_z(angle);
            let centre = vec2(8.0 + step as f32 * 0.3, 8.0 + step as f32 * 0.1);
            let frame = Frame {
                lamp: (centre.extend(1.0), 7.0),
                colour: LAMP,
                centre,
                time,
                toward: turn * trace::MOON,
                shadows: (40..65).contains(&step),
                sun: Some(vec3(0.3, 0.4, 0.7)),
                ..Default::default()
            };
            let work = r.tracer.work();
            work.frame = Some(frame);
            work.figures = figure(centre.x);
            work.smoke.clone_from(&smoke);
            work.run();
            r.upload();
            let toward = r.tracer.work().light.toward;
            turns += (toward != was) as u32;
            was = toward;
            sky_alike(&mut r, frame, false, &format!("turning, frame {step}"));
        }
        assert!(turns > 5, "the light was to come round, it turned {turns} times");

        // The GPU given up while running: the CPU must trace all of it again and put it in the images.
        let frame = Frame {
            lamp: (vec3(8.0, 8.0, 1.0), 7.0),
            colour: LAMP,
            centre: vec2(8.0, 8.0),
            time,
            toward: trace::MOON,
            shadows: true,
            sun: Some(vec3(0.3, 0.4, 0.7)),
            glow: 2.0,
            ..Default::default()
        };
        let mut go = |r: &mut Renderer, y: f32| {
            time += 1.0 / 60.0;
            let work = r.tracer.work();
            work.frame = Some(Frame { time, ..frame });
            work.lamps.clone_from(&lamps);
            let mut b = Batch::default();
            b.block(vec3(8.0, y, 0.6), vec3(0.2, 0.2, 0.6), 0.4, Vec3::ONE, Material::Wood);
            work.figures = trace::solids(&b);
            work.smoke.clone_from(&smoke);
            work.run();
            r.upload();
        };
        go(&mut r, 2.0);
        go(&mut r, 2.0);
        r.gpu.as_mut().unwrap().starve();
        // Stepping away in the very frame that fails, clear of the smoke: the row left must still be cleared in the image.
        go(&mut r, 13.0);
        let work = r.tracer.work();
        assert!(!work.light.gpu && work.frame.is_none());
        work.forget();
        // More than once, as the lamps take turns at their maps.
        (0..10).for_each(|_| go(&mut r, 13.0));
        let gpu = on_screen(&mut r);
        let work = r.tracer.work();
        let moon = work.light.moon.clone();
        let cpu = traced(work, moon);
        assert_eq!(cpu.maps.len(), 1 + lamps.len());
        assert!(gpu.moon == cpu.moon, "after falling back: the moon's map");
        assert!(gpu.maps == cpu.maps, "after falling back: the lantern's and lamps' maps");
        assert!(gpu.cast == cpu.cast, "after falling back: the figures' map");
        assert!(gpu.mist == cpu.mist, "after falling back: the mist");
        assert!(gpu.probes == cpu.probes, "after falling back: the probes");
    }

    /// `both_ways` in a process of its own, as miniquad opens only one window in each: the test `name` runs itself
    /// again, and there opens it.
    #[cfg(not(target_os = "macos"))]
    fn in_a_window(name: &str, run: impl FnOnce() + 'static) {
        struct Idle;
        impl EventHandler for Idle {
            fn update(&mut self) {}
            fn draw(&mut self) {}
        }
        const OWN: &str = "GLYPHLIGHT_OWN_WINDOW";
        if std::env::var_os(OWN).is_none() {
            let mut again = std::process::Command::new(std::env::current_exe().unwrap());
            again.args([&format!("renderer::tests::{name}"), "--exact", "--ignored", "--nocapture"]).env(OWN, "1");
            assert!(again.status().unwrap().success(), "{name} failed in its own process, see above");
            return;
        }
        start(conf::Conf::default(), move || {
            run();
            window::order_quit();
            Box::new(Idle)
        });
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "needs a window and a graphics card"]
    fn the_gpu_draws_the_light_the_cpu_traces() {
        in_a_window("the_gpu_draws_the_light_the_cpu_traces", || both_ways(None));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "needs a window and a graphics card"]
    fn the_gpu_draws_the_light_the_cpu_traces_with_a_range() {
        // Far below the yard, so that the map moves well off its lowest point.
        let range = Heights { low: -204.0, high: 40.0 };
        in_a_window("the_gpu_draws_the_light_the_cpu_traces_with_a_range", move || both_ways(Some(range)));
    }

    /// 100 still lamps, about 20 of them in view, at 1920x1080: what each stage takes.
    #[cfg(not(target_os = "macos"))]
    fn hundred_lamps() {
        use crate::mesh::Material;
        use crate::profile::{Part, STAGES, Stage};
        let mut r = Renderer::new();
        r.look.lamps = 100;
        let mut b = Batch::default();
        b.sheet(vec2(-48.0, -48.0), 96.0, 192, Material::Ground, |_| (0.0, Vec3::splat(0.25)));
        for i in 0..100 {
            let at = vec2((i % 10) as f32, (i / 10) as f32) * 8.0 - 36.0;
            b.block(at.extend(1.0), vec3(0.4, 0.4, 1.0), 0.3, vec3(0.5, 0.45, 0.4), Material::Stone);
        }
        r.load_world(&[(Vec2::ZERO, b)]);
        r.lamps = (0..100)
            .map(|i| {
                let at = vec2((i % 10) as f32, (i / 10) as f32) * 8.0 - 34.0;
                Lamp { at: at.extend(2.0), radius: 10.0, color: vec3(1.5, 0.7, 0.4) }
            })
            .collect();
        let mut layers = Layers::default();
        for i in 0..5 {
            let at = vec3(i as f32 * 2.0 - 4.0, -1.0, 0.0);
            layers.actors.tube(&[(at, 0.2), (at + Vec3::Z * 1.6, 0.3)], vec3(0.8, 0.2, 0.1), Material::Cloth);
        }
        r.profile.on = true;
        let mut read = vec![0; fog::SIDE * fog::SIDE * 4];
        let mut time = 0.0;
        for on in [false, true] {
            (r.look.shadows, r.look.shafts) = (on, if on { 1.0 } else { 0.0 });
            let mut began = Instant::now();
            for frame in 0..360 {
                // The first ones trace the maps and fade the lamps in.
                if frame == 60 {
                    began = Instant::now();
                }
                time += 1.0 / 60.0;
                let screen = vec2(1920.0, 1080.0);
                let scene = Scene {
                    camera: Camera { target: vec3(0.0, 0.0, 0.8), screen, zoom: 1.0, turn: 0.0 },
                    time,
                    player: Vec3::ZERO,
                    lantern: (vec3(0.4, -0.3, 1.0), 8.0),
                    moonlight: 1.0,
                    dread: 0.0,
                    memory: 0.0,
                    cut_away: 0.0,
                    cut: 0,
                };
                r.draw(&scene, &layers);
                // Waits for the graphics card, or its clocks would be read before they stop.
                r.ctx.texture_read_pixels(r.fog, &mut read);
            }
            let sum = |of: fn(&(Stage, &std::ffi::CStr, Part)) -> bool| {
                STAGES.iter().filter(|row| of(row)).filter_map(|row| r.profile.get(row.0)).sum::<f32>()
            };
            // Not the great light's map: loading draws it once, and that one long draw stays in the smoothed time for so
            // long that a run now and then failed by it. It is printed with the rest.
            let gpu = sum(|row| row.2 == Part::Gpu && row.0 != Stage::LightSky);
            let trace = sum(|row| row.2 == Part::Trace);
            let main = sum(|row| matches!(row.0, Stage::Upload | Stage::Draw));
            println!("shadows and shafts {on}:\n{}", r.profile.lines().join("\n"));
            println!("gpu {gpu:.2} ms, trace {trace:.2} ms, upload and draw {main:.2} ms");
            println!("a frame {:.2} ms", began.elapsed().as_secs_f32() * 1000.0 / 300.0);
            assert!(gpu.max(trace).max(main) < 1000.0 / 60.0, "slower than 60 frames a second");
        }
    }

    /// What `Rig::draw` and `Rig::draw_instanced`, or on the first of them `Coat::grow` and `Coat::grow_instanced`, put on
    /// the grids, over land and water, in every layer that takes figures.
    #[cfg(not(target_os = "macos"))]
    fn both_draws(coats: bool) {
        use crate::hair::{Coat, Fur, Kind};
        use crate::mesh::Material;
        use crate::rig::{Place, Rig};
        let mut r = Renderer::new();
        let mut b = Batch::default();
        b.sheet(vec2(-8.0, -8.0), 8.0, 16, Material::Ground, |_| (0.0, Vec3::splat(0.3)));
        b.sheet(vec2(0.0, -8.0), 8.0, 16, Material::Water, |_| (crate::mesh::WATER_LEVEL, Vec3::ZERO));
        b.water_tile(vec3(1.0, 1.0, crate::mesh::WATER_LEVEL), b'~', 0.3, Vec2::ZERO, 0.0, 0.0, 0.5);
        r.load_world(&[(Vec2::ZERO, b)]);
        let rig = Rig::load(include_bytes!("../tests/figure.glb")).unwrap();
        let walk = rig.clip("walk").unwrap();
        (r.look.shadows, r.look.glow_shadows) = (true, true);
        let screen = vec2(1920.0, 1080.0);
        let mut seen = Vec::new();
        for instanced in [false, true] {
            let mut layers = Layers::default();
            for i in 0..24 {
                let mut pose = rig.sample(walk, i as f32 * 0.13, true);
                if i % 5 == 0 {
                    pose.bones[0].scale.x = -1.0;
                }
                let pos = vec3((i % 6) as f32 * 1.4 - 3.5, (i / 6) as f32 * 1.4 - 2.0, 0.0);
                let place = Place { pos, yaw: i as f32, scale: 1.0 };
                let out = match i % 4 {
                    0 | 1 => &mut layers.actors,
                    2 => &mut layers.still,
                    _ => &mut layers.close,
                };
                if !coats {
                    let draw = if instanced { Rig::draw_instanced } else { Rig::draw };
                    draw(&rig, &pose, &place, out);
                    continue;
                }
                let kind = if i % 3 == 0 { Kind::Scales } else { Kind::Hair };
                let fur = Fur { length: 0.1, thick: 0.04, density: 900.0, ..Default::default() };
                let (mut one, mut coat) = (Batch { fine: i % 2 == 0, ..Default::default() }, None);
                for step in 0..6 {
                    let from = one.indices.len();
                    let place = Place { pos: place.pos - Vec3::X * (5 - step) as f32 * 0.03, ..place };
                    rig.draw(&pose, &place, &mut one);
                    let coat = coat.get_or_insert_with(|| Coat::new(&one, from, fur, kind));
                    let grow = if instanced { Coat::grow_instanced } else { Coat::grow };
                    assert!(grow(coat, &mut one, from, 1.0 / 60.0, Vec3::Y * 2.0));
                    if step < 5 {
                        one.clear();
                        one.fine = i % 2 == 0;
                    }
                }
                out.append(&one);
            }
            for step in 0..12 {
                let scene = Scene {
                    camera: Camera { target: vec3(0.0, 0.0, 0.8), screen, zoom: 2.0, turn: 0.0 },
                    // Each way from a cut, so that both ease through the same light.
                    time: step as f32 / 60.0,
                    player: Vec3::ZERO,
                    lantern: (vec3(0.4, -0.3, 1.0), 8.0),
                    moonlight: 1.0,
                    dread: 0.0,
                    memory: 0.0,
                    cut_away: 0.0,
                    cut: instanced as u32,
                };
                r.draw(&scene, &layers);
            }
            let (_, grids, _) = r.grids.as_ref().unwrap();
            let grids = grids.each_ref().map(|g| (g.bindings.images[1], g.pixels / g.cell));
            seen.push(grids.map(|(id, cells)| {
                let (w, h) = r.ctx.texture_size(id);
                assert!(w as f32 >= cells.x);
                let mut pixels = vec![0; (w * h * 4) as usize];
                r.ctx.texture_read_pixels(id, &mut pixels);
                pixels
            }));
        }
        for (i, (a, b)) in seen[0].iter().zip(&seen[1]).enumerate() {
            let filled = a.chunks(4).filter(|t| t[3] > 0 || t[..3] != [0; 3]).count();
            let other = a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 8));
            let other = other.count();
            println!("grid {i}: {filled} texels, {other} of them not alike");
            assert!(filled > 1000 && other * 500 < filled, "grid {i}");
        }
        assert_eq!((r.models.len(), r.roots.len()), if coats { (0, 24) } else { (1, 0) });
        // Two buffers for each of three layers, in as many frames as may be on their way.
        assert!(r.spares.len() <= 6 * (IN_FLIGHT as usize + 1), "{} buffers are kept", r.spares.len());
        drop(rig);
        let camera = Camera { target: Vec3::ZERO, screen, zoom: 1.0, turn: 0.0 };
        let pins = Pins { camera, grid: Vec2::ZERO, cell: Vec2::ONE };
        r.bind_instances([&Batch::default(), &Batch::default(), &Batch::default()], &pins);
        assert!(r.models.is_empty() && r.roots.is_empty(), "a model nobody holds stays on the card");
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "needs a window and a graphics card"]
    fn the_gpu_draws_figures_as_draw_does() {
        in_a_window("the_gpu_draws_figures_as_draw_does", || both_draws(false));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "needs a window and a graphics card"]
    fn the_gpu_draws_coats_as_grow_does() {
        in_a_window("the_gpu_draws_coats_as_grow_does", || both_draws(true));
    }

    /// 100 figures walking in smoke at 1920x1080, some in fur, scales or long hair and some with a light, all within
    /// `FIGURE_TRIANGLES`: what each stage takes, and by itself each part of what the game and the renderer do for them.
    #[cfg(not(target_os = "macos"))]
    fn hundred_figures() {
        use crate::hair::{Coat, Fur, Hair, Kind, scalp};
        use crate::mesh::Material;
        use crate::particles::Emitter;
        use crate::profile::{Part, STAGES, Stage};
        use crate::rig::{Place, Rig};
        use std::collections::BTreeMap;
        const FRAMES: usize = 240;
        /// From here on the parts are timed too, which does their work twice.
        const PARTS: usize = 180;
        let mut r = Renderer::new();
        let mut b = Batch::default();
        b.sheet(vec2(-24.0, -24.0), 48.0, 96, Material::Ground, |_| (0.0, Vec3::splat(0.25)));
        for i in 0..36 {
            let at = vec2((i % 6) as f32, (i / 6) as f32) * 6.0 - 15.0;
            b.block(at.extend(1.0), vec3(0.4, 0.4, 1.0), 0.3, vec3(0.5, 0.45, 0.4), Material::Stone);
        }
        r.load_world(&[(Vec2::ZERO, b)]);
        r.lamps = (0..4)
            .map(|i| {
                let at = vec2((i % 2) as f32, (i / 2) as f32) * 8.0 - 4.0;
                Lamp { at: at.extend(2.5), radius: 10.0, color: vec3(1.5, 0.7, 0.4) }
            })
            .collect();
        let rig = Rig::load(include_bytes!("../tests/figure.glb")).unwrap();
        let walk = rig.clip("walk").unwrap();
        let head = rig.bone("head").unwrap();
        let mut coats: Vec<Option<Coat>> = (0..20).map(|_| None).collect();
        let mut manes: Vec<Hair> =
            (0..10).map(|_| Hair::new(&scalp(Vec3::splat(0.12), Vec3::NEG_Y, 24), 0.4)).collect();
        let mut smoke: Vec<Emitter> =
            (0..4).map(|i| Emitter::smoke(vec3(i as f32 * 4.0 - 6.0, 2.0, 0.2), 0.4, i)).collect();
        r.profile.on = true;
        (r.look.shadows, r.look.glow_shadows, r.look.glow_light) = (true, true, 1.0);
        let mut read = vec![0; fog::SIDE * fog::SIDE * 4];
        let mut layers = Layers::default();
        let mut time = 0.0;
        let mut times = BTreeMap::<&str, Vec<f32>>::new();
        let mut stages = vec![Vec::new(); STAGES.len()];
        for frame in 0..FRAMES {
            time += 1.0 / 60.0;
            let mut spent = BTreeMap::<&str, f32>::new();
            let mut clock = |name: &'static str, began: Instant| {
                *spent.entry(name).or_default() += began.elapsed().as_secs_f32() * 1000.0;
            };
            layers.clear();
            let out = &mut layers.actors;
            for i in 0..100 {
                let began = Instant::now();
                let pose = rig.sample(walk, time + i as f32 * 0.37, true);
                let at = vec2((i % 10) as f32, (i / 10) as f32) * 1.5 - 6.75 + vec2(0.0, (time * 0.5 + i as f32).sin());
                let place = Place { pos: at.extend(0.0), yaw: i as f32, scale: 1.0 };
                clock("sample", began);
                let (from, began) = (out.indices.len(), Instant::now());
                // A coat grows on solids only.
                if i < coats.len() {
                    rig.draw(&pose, &place, out);
                    clock("Rig::draw", began);
                } else {
                    rig.draw_instanced(&pose, &place, out);
                    clock("Rig::draw_instanced", began);
                }
                let began = Instant::now();
                if let Some(coat) = coats.get_mut(i) {
                    let kind = if i < 10 { Kind::Hair } else { Kind::Scales };
                    let fur = match kind {
                        Kind::Hair => Fur { length: 0.08, density: 1200.0, ..Default::default() },
                        Kind::Scales => Fur { length: 0.08, thick: 0.05, ..Default::default() },
                    };
                    let coat = coat.get_or_insert_with(|| Coat::new(out, from, fur, kind));
                    assert!(coat.grow_instanced(out, from, 1.0 / 60.0, Vec3::X * 0.5));
                    clock(if i < 10 { "Coat, fur" } else { "Coat, scales" }, began);
                } else if let Some(mane) = manes.get_mut(i - 20) {
                    let bone = rig.bone_at(&pose, &place, head);
                    let (_, turn, at) = bone.to_scale_rotation_translation();
                    mane.step(1.0 / 60.0, at, turn.normalize(), Vec3::X * 0.5, &[(at, 0.12)]);
                    mane.draw(out, vec3(0.2, 0.1, 0.05), vec3(0.4, 0.2, 0.1), Material::Cloth);
                    clock("Hair", began);
                } else if i < 40 {
                    let at = rig.bone_at(&pose, &place, head).translation;
                    out.block(at.into(), Vec3::splat(0.04), 0.0, vec3(1.0, 0.7, 0.3), Material::Glow);
                }
            }
            let began = Instant::now();
            for e in &mut smoke {
                e.step(1.0 / 60.0, vec2(0.2, 0.0), |_, _| None);
                e.draw(&mut layers.still);
            }
            clock("smoke", began);
            let screen = vec2(1920.0, 1080.0);
            let scene = Scene {
                camera: Camera { target: vec3(0.0, 0.0, 0.8), screen, zoom: 1.0, turn: 0.0 },
                time,
                player: Vec3::ZERO,
                lantern: (vec3(0.4, -0.3, 1.0), 8.0),
                moonlight: 1.0,
                dread: 0.0,
                memory: 0.0,
                cut_away: 0.0,
                cut: 0,
            };
            r.draw(&scene, &layers);
            if frame >= PARTS {
                let actors = &layers.actors;
                let mut part = |name: &'static str, run: &mut dyn FnMut()| {
                    let began = Instant::now();
                    run();
                    clock(name, began);
                };
                part("in draw: trace::solids", &mut || drop(std::hint::black_box(trace::solids(actors))));
                part("in draw: glow::glowing", &mut || drop(std::hint::black_box(glow::glowing(actors))));
                let mut sent = None;
                part("in draw: figures' upload", &mut || sent = Some(r.lend_solids(actors)));
                let sent = sent.unwrap();
                r.give_back(&sent);
                let work = r.tracer.work();
                let lights: Vec<_> = work.light.lamps.stand().collect();
                let stood = work.stood.as_ref().unwrap();
                let shade = &mut work.light.shade;
                part("in shade: fill_air", &mut || shade.fill_air(stood, Vec2::ZERO));
                let slots = 1 + work.light.lamps.most();
                part("in shade: fill_veils", &mut || shade.fill_veils(&work.smoke, &lights, slots));
            }
            // Waits for the graphics card, or its clocks would be read before they stop.
            r.ctx.texture_read_pixels(r.fog, &mut read);
            // The first ones trace the maps, plant the coats and fill the smoke.
            if frame >= 60 {
                spent.into_iter().for_each(|(name, ms)| times.entry(name).or_default().push(ms));
            }
            if (60..PARTS).contains(&frame) {
                for &(stage, ..) in STAGES {
                    stages[stage as usize].extend(r.profile.get(stage));
                }
            }
        }
        let median = |all: &mut Vec<f32>| {
            all.sort_by(f32::total_cmp);
            all.get(all.len() / 2).copied().unwrap_or(0.0)
        };
        let bent = |b: &Batch| b.instances.iter().map(|i| i.model.indices.len() / 3).sum::<usize>();
        let count = |b: &Batch| b.indices.len() / 3 + bent(b);
        let grown: usize = layers.actors.coats.iter().map(|c| c.strands.len() * c.kind.indices() / 3).sum();
        let bodies = count(&layers.actors) - layers.actors.shadowless.iter().map(|r| r.len() / 3).sum::<usize>();
        assert!(bodies <= FIGURE_TRIANGLES, "{bodies} triangles: these figures throw no shadows");
        println!("{} triangles, {bodies} of them not fur", count(&layers.actors) + grown);
        let mut of = [0.0; 3];
        for &(stage, name, part) in STAGES {
            let seen = &mut stages[stage as usize];
            // One that never changes is smoothed no more: a map drawn once, at the start.
            let ms = if seen.iter().any(|ms| *ms != seen[0]) { median(seen) } else { 0.0 };
            if !matches!(stage, Stage::Frame | Stage::Game | Stage::Wait) {
                of[part as usize] += ms;
            }
            println!("  {:<38}{ms:>7.2}", format!("{part:?} {}", name.to_string_lossy()));
        }
        for (name, all) in &mut times {
            let ms = median(all);
            of[Part::Main as usize] += if name.starts_with("in ") { 0.0 } else { ms };
            println!("  {name:<38}{ms:>7.2}");
        }
        println!("main {:.2} ms, trace {:.2} ms, gpu {:.2} ms", of[0], of[1], of[2]);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "needs a window and a graphics card; run with --release"]
    fn a_hundred_figures() {
        in_a_window("a_hundred_figures", hundred_figures);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "needs a window and a graphics card; run with --release"]
    fn a_hundred_lamps() {
        in_a_window("a_hundred_lamps", hundred_lamps);
    }
}
