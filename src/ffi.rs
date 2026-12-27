//! The C interface, and the only file with `unsafe extern`. `include/glyphlight.h` is generated from it.
//!
//! The Rust API under it trusts its caller, so everything is checked here. Refused input costs one line on stderr
//! and the failure value. An `App` is only ever reached field by field through its pointer: `run` still holds it, and
//! the layer pointers handed out must stay good.

// What a caller must hold to is the same everywhere, and said once in `docs/C_API.md`.
#![allow(clippy::missing_safety_doc)]

use crate::app::{self, App, Config};
use crate::audio::Audio;
use crate::camera::Camera;
use crate::gamepad::PadState;
use crate::hair::{self, Fur, Hair};
use crate::mesh::{Batch, FINE, Material, Vertex};
use crate::physics::{Body, BodyId, BodyKind, Cloth, Physics, Shape};
use crate::renderer::{GRAIN, Look, STROKE, Scene, Slice};
use crate::text::{self, Face};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use miniquad::MouseButton;
use std::collections::BTreeSet;
use std::ffi::{CStr, c_char, c_void};
use std::ptr::null_mut;
use std::sync::{Arc, Mutex};

/// What `gly_body_add` and `gly_body_add_mesh` give when they fail. The header defines it by hand.
pub const GLY_NO_BODY: u64 = u64::MAX;

/// The four batches rebuilt each frame, for `gly_layer`.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyLayer {
    /// What moves, sampled from the player.
    Actors,
    /// What lies still, sampled from the world.
    Still,
    /// Close-ups, drawn large over everything but the UI.
    Close,
    /// Text and glyphs in window pixels, y up.
    Ui,
}

/// The bits of `GlyInput`'s buttons.
#[repr(u32)]
pub enum GlyButton {
    Left = 1,
    Right = 2,
    Middle = 4,
}

/// The kinds of `GlyBodyDef`.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyBody {
    /// Never moves by itself.
    Fixed,
    /// Falls, and is pushed about.
    Dynamic,
    /// Goes only where it is sent.
    Kinematic,
}

/// The shapes of `GlyBodyDef`, and what of `size` each reads.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyShape {
    /// `x` is the radius.
    Ball,
    /// Half extents.
    Block,
    /// Upright: `x` is the radius, `z` half the straight part's height.
    Capsule,
}

/// Largest magnitude of any number taken in.
const LIMIT: f32 = 1e6;
/// Most elements of any array taken in.
const MOST: usize = 1 << 26;
/// How far along x and y a world may reach. The moon's map starts at the origin, and grows with the world.
const WORLD: f32 = 1024.0;
const WORLD_HEIGHT: f32 = 1000.0;
/// Smallest length that still makes a shape with finite normals.
const THIN: f32 = 1e-4;

/// Two numbers.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GlyVec2 {
    pub x: f32,
    pub y: f32,
}

/// A point, direction or colour (red, green, blue from 0).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GlyVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A rotation. All zeros is not one; no rotation is w = 1.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GlyQuat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// What window `gly_run` opens.
#[repr(C)]
pub struct GlyConfig {
    /// NUL terminated, copied. NULL means "glyphlight".
    pub title: *const c_char,
    pub width: i32,
    pub height: i32,
    pub fullscreen: bool,
    /// A window that is not resizable keeps the size asked for.
    pub resizable: bool,
}

/// What is to be seen this frame. The callback finds it filled with a plain view of the origin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyScene {
    /// The point in the middle of the window.
    pub camera_target: GlyVec3,
    /// 1 is usual, 2 twice as close. Must be within 0.01 to 100.
    pub zoom: f32,
    pub time: f32,
    /// Figures keep their letters as this point moves.
    pub player: GlyVec3,
    pub lantern: GlyVec3,
    /// 0 puts the lantern out.
    pub lantern_radius: f32,
    pub moonlight: f32,
    /// 0 to 1: red ambient light.
    pub dread: f32,
    /// 0 to 1: greys the picture.
    pub memory: f32,
    /// Opens the view through scenery in front of the player. 0 is off, 1 usual.
    pub cut_away: f32,
    /// Change it when the whole picture changes, so that old light is dropped.
    pub cut: u32,
}

/// Switches over how frames look.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyLook {
    pub bloom: f32,
    pub fog: f32,
    pub antialias: bool,
    pub boughs: bool,
    pub lamp_tint: GlyVec3,
    pub sky_tint: GlyVec3,
}

/// The gamepad. All zero without one, and always outside Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyPad {
    /// -1 to 1, y up.
    pub stick: GlyVec2,
    pub south: bool,
    pub east: bool,
    pub west: bool,
    pub north: bool,
    pub right_shoulder: bool,
    pub start: bool,
}

/// What `gly_input` tells about the current frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyInput {
    /// Frames before this one.
    pub frame: u64,
    /// Seconds since the last frame, at most 0.05.
    pub dt: f32,
    /// Sum of every `dt`.
    pub time: f32,
    /// Window size in pixels.
    pub width: f32,
    pub height: f32,
    /// Window pixels, y up.
    pub mouse: GlyVec2,
    /// How far the wheel turned since the last frame.
    pub wheel: GlyVec2,
    /// `GlyButton` bits.
    pub buttons_down: u32,
    /// Those that went down since the last frame.
    pub buttons_pressed: u32,
    pub pad: GlyPad,
    /// The window is closing: this is the last call, so save now.
    pub closing: bool,
}

/// One corner of a mesh. `material` is a `GlyMaterial`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyVertex {
    pub position: GlyVec3,
    /// Any length above zero.
    pub normal: GlyVec3,
    pub color: GlyVec3,
    pub material: u32,
}

/// One point along a tube.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyRing {
    pub centre: GlyVec3,
    pub radius: f32,
}

/// A coat for `gly_batch_fur`. Start from `gly_fur_default`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyFur {
    /// 0 to 100, as is `thick`, the width of a tuft at its root.
    pub length: f32,
    pub thick: f32,
    /// Tufts to a square unit.
    pub density: f32,
    /// The way it is combed. No length stands on end, 1 leans over halfway, more lies flatter.
    pub lie: GlyVec3,
    /// 0 is brushed, 1 sticks out every way.
    pub unkempt: f32,
    /// What the colour beneath is multiplied by at the root, and at the tip.
    pub root: GlyVec3,
    pub tip: GlyVec3,
    /// How far the wind carries the tips, in lengths of the fur. It comes in waves as `time` passes.
    pub wind: GlyVec3,
    pub time: f32,
}

/// Where a lock of hair grows, from the middle of the head, and the way it grows there, of any length above zero.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyRoot {
    pub position: GlyVec3,
    pub out: GlyVec3,
}

/// How hair looks and hangs. Start from `gly_hair_style_default`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyHairStyle {
    /// 0 falls limp from its roots, 1 keeps its shape.
    pub stiffness: f32,
    /// 0 is straight, 1 is ringlets.
    pub curl: f32,
    /// Width of a strand at its root, 0 to 100, and how far the strands of a lock stand from one another there.
    pub thick: f32,
    pub spread: f32,
    /// Strands to a lock, 1 to 64.
    pub strands: u32,
}

/// Something hair keeps out of.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyBall {
    pub centre: GlyVec3,
    pub radius: f32,
}

/// One square of the static world. The batch is only read.
#[repr(C)]
pub struct GlyChunk {
    pub centre: GlyVec2,
    pub batch: *const Batch,
}

/// A body to be added. Start from `gly_body_def_default`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyBodyDef {
    /// A `GlyBody`.
    pub kind: u32,
    /// A `GlyShape`.
    pub shape: u32,
    /// Read as the shape says. What is read must be 0.001 to 10000.
    pub size: GlyVec3,
    pub position: GlyVec3,
    pub rotation: GlyQuat,
    /// 0 to 1000000.
    pub density: f32,
    pub friction: f32,
    pub restitution: f32,
}

/// A sheet of cloth to be added. Start from `gly_cloth_def_default`. Its points are named by column, counted along
/// `across` from `corner`, and row, counted along `down`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyClothDef {
    /// Where point (0, 0) is.
    pub corner: GlyVec3,
    /// The whole edges from there, each at most 100 long and not parallel.
    pub across: GlyVec3,
    pub down: GlyVec3,
    /// 2 to 32 points each way, at least 0.02 apart. 16 is a good number: more costs more and stretches more.
    pub cols: u32,
    pub rows: u32,
    /// Weight of one square unit, 0.01 to 1000.
    pub weight: f32,
    /// How hard it is to bend, in hertz, 0 to 60: 0 is silk.
    pub stiffness: f32,
    /// 0 to 1000000.
    pub friction: f32,
}

/// Where a ray met a body.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyHit {
    pub body: u64,
    pub distance: f32,
    pub normal: GlyVec3,
}

/// Two bodies began or stopped touching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyContact {
    pub a: u64,
    pub b: u64,
    pub started: bool,
}

/// Sound samples, shared with the mixer while it plays them.
pub struct GlySound(Arc<[f32]>);

/// Called once a frame: read input, fill layers, write the scene. Must not throw or longjmp.
pub type GlyFrameFn = Option<unsafe extern "C" fn(app: *mut App, user: *mut c_void, scene: *mut GlyScene)>;

type Checked<T = ()> = Result<T, &'static str>;

fn tried<T>(name: &str, failed: T, body: impl FnOnce() -> Checked<T>) -> T {
    body().unwrap_or_else(|why| {
        eprintln!("glyphlight: {name}: {why}");
        failed
    })
}

fn done(name: &str, body: impl FnOnce() -> Checked) -> bool {
    tried(name, false, || body().map(|()| true))
}

unsafe fn get<'a, T>(p: *const T) -> Checked<&'a T> {
    unsafe { p.as_ref() }.ok_or("null pointer")
}

unsafe fn get_mut<'a, T>(p: *mut T) -> Checked<&'a mut T> {
    unsafe { p.as_mut() }.ok_or("null pointer")
}

fn some(app: *mut App) -> Checked<*mut App> {
    if app.is_null() { Err("null app") } else { Ok(app) }
}

unsafe fn slice<'a, T>(p: *const T, n: usize) -> Checked<&'a [T]> {
    match n {
        0 => Ok(&[]),
        _ if p.is_null() => Err("null array"),
        _ if n > MOST => Err("array too long"),
        _ => Ok(unsafe { std::slice::from_raw_parts(p, n) }),
    }
}

/// Each finite and within `LIMIT`.
fn sane(values: &[f32]) -> Checked {
    let ok = values.iter().all(|v| v.abs() <= LIMIT);
    if ok { Ok(()) } else { Err("a number is not finite or is beyond a million") }
}

fn within(value: f32, low: f32, high: f32, why: &'static str) -> Checked<f32> {
    if (low..=high).contains(&value) { Ok(value) } else { Err(why) }
}

fn two(v: GlyVec2) -> Checked<Vec2> {
    sane(&[v.x, v.y])?;
    Ok(vec2(v.x, v.y))
}

fn three(v: GlyVec3) -> Checked<Vec3> {
    sane(&[v.x, v.y, v.z])?;
    Ok(vec3(v.x, v.y, v.z))
}

fn out2(v: Vec2) -> GlyVec2 {
    GlyVec2 { x: v.x, y: v.y }
}

fn out3(v: Vec3) -> GlyVec3 {
    GlyVec3 { x: v.x, y: v.y, z: v.z }
}

/// Made unit length.
fn turn(q: GlyQuat) -> Checked<Quat> {
    sane(&[q.x, q.y, q.z, q.w])?;
    let q = Quat::from_xyzw(q.x, q.y, q.z, q.w);
    if q.length_squared() < 1e-6 { Err("a rotation of no length") } else { Ok(q.normalize()) }
}

/// An enum that crossed as a number.
fn pick<T: Copy>(all: &[T], n: u32, why: &'static str) -> Checked<T> {
    all.get(n as usize).copied().ok_or(why)
}

fn material(m: u32) -> Checked<Material> {
    use Material::*;
    pick(&[Stone, Wood, Water, Ground, Cloth, Flesh, Glow, Bone], m, "no such material")
}

fn face(f: u32) -> Checked<Face> {
    pick(&[Face::Mono, Face::Title, Face::Typed, Face::Hand], f, "no such face")
}

fn character(ch: u32) -> Checked<u8> {
    if (32..=text::BLOCK as u32).contains(&ch) { Ok(ch as u8) } else { Err("a character outside 32 to 127") }
}

/// The atlas holds printable ASCII alone, and the text code panics on less.
unsafe fn words(p: *const c_char) -> Checked<String> {
    if p.is_null() {
        return Err("null text");
    }
    let bytes = unsafe { CStr::from_ptr(p) }.to_bytes();
    Ok(bytes.iter().map(|&b| if (32..127).contains(&b) { b as char } else { '?' }).collect())
}

// --- App ---

/// Opens the window and calls `frame` once a frame until it is closed, then returns true. A program can do this only
/// once. `user` is passed back untouched. False if the input is refused or a window was opened before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_run(config: *const GlyConfig, frame: GlyFrameFn, user: *mut c_void) -> bool {
    done("gly_run", || {
        let config = unsafe { get(config) }?;
        let frame = frame.ok_or("null callback")?;
        let side = |n: i32| if (1..=16384).contains(&n) { Ok(n) } else { Err("window sides must be 1 to 16384") };
        let title = if config.title.is_null() {
            Config::default().title
        } else {
            unsafe { CStr::from_ptr(config.title) }.to_string_lossy().into_owned()
        };
        let config = Config {
            title,
            width: side(config.width)?,
            height: side(config.height)?,
            fullscreen: config.fullscreen,
            resizable: config.resizable,
        };
        app::run(config, move |app| {
            let zero = GlyVec3::default();
            let mut scene = GlyScene {
                camera_target: zero,
                zoom: 1.0,
                time: app.time,
                player: zero,
                lantern: zero,
                lantern_radius: 0.0,
                moonlight: 1.0,
                dread: 0.0,
                memory: 0.0,
                cut_away: 0.0,
                cut: 0,
            };
            let plain = scene;
            let app: *mut App = app;
            unsafe { frame(app, user, &mut scene) };
            let (screen, turn) = unsafe { ((*app).screen, (*app).turn) };
            let mut seen = tried("the scene", None, || view(&scene, screen).map(Some))
                .unwrap_or_else(|| view(&plain, screen).expect("the plain scene is sound"));
            seen.camera.turn = turn;
            seen
        })
    })
}

fn view(s: &GlyScene, screen: Vec2) -> Checked<Scene> {
    sane(&[s.time, s.moonlight, s.dread, s.memory, s.cut_away])?;
    let zoom = within(s.zoom, 0.01, 100.0, "zoom must be 0.01 to 100")?;
    let radius = within(s.lantern_radius, 0.0, LIMIT, "the lantern's radius must be 0 or more")?;
    Ok(Scene {
        camera: Camera { target: three(s.camera_target)?, screen, zoom, turn: 0.0 },
        time: s.time,
        player: three(s.player)?,
        lantern: (three(s.lantern)?, radius),
        moonlight: s.moonlight,
        dread: s.dread,
        memory: s.memory,
        cut_away: s.cut_away,
        cut: s.cut,
    })
}

/// Closes the window once this frame is drawn. The callback is then called once more, with `closing` set.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_quit(app: *mut App) -> bool {
    done("gly_quit", || {
        let app = some(app)?;
        unsafe { (*app).quit = true };
        Ok(())
    })
}

fn bits(held: &std::collections::HashSet<MouseButton>) -> u32 {
    held.iter().fold(0, |bits, b| {
        bits | match b {
            MouseButton::Left => GlyButton::Left as u32,
            MouseButton::Right => GlyButton::Right as u32,
            MouseButton::Middle => GlyButton::Middle as u32,
            MouseButton::Unknown => 0,
        }
    })
}

/// Writes this frame's clock, window, mouse and gamepad to `out`. False, and `out` untouched, on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_input(app: *mut App, out: *mut GlyInput) -> bool {
    done("gly_input", || {
        let app = some(app)?;
        let out = unsafe { get_mut(out) }?;
        unsafe {
            let PadState { stick, south, east, west, north, right_shoulder, start } = (*app).pad;
            *out = GlyInput {
                frame: (*app).frame,
                dt: (*app).dt,
                time: (*app).time,
                width: (*app).screen.x,
                height: (*app).screen.y,
                mouse: out2((*app).mouse),
                wheel: out2((*app).wheel),
                buttons_down: bits(&(*app).buttons.held),
                buttons_pressed: bits(&(*app).buttons.pressed),
                pad: GlyPad { stick: out2(stick), south, east, west, north, right_shoulder, start },
                closing: (*app).closing,
            };
        }
        Ok(())
    })
}

/// Whether the key (a `GlyKey`) is held. False for an unknown key or a null app.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_key_down(app: *mut App, key: u32) -> bool {
    tried("gly_key_down", false, || {
        let app = some(app)?;
        Ok(unsafe { &(*app).keys.held }.iter().any(|&k| k as u32 == key))
    })
}

/// Whether the key went down since the last frame. A repeating key does not count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_key_pressed(app: *mut App, key: u32) -> bool {
    tried("gly_key_pressed", false, || {
        let app = some(app)?;
        Ok(unsafe { &(*app).keys.pressed }.iter().any(|&k| k as u32 == key))
    })
}

/// Writes this frame to `path` (UTF-8, copied) as a PPM picture, once it is drawn. A file that cannot be written is
/// reported on stderr then. False on null or bad UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_save_frame(app: *mut App, path: *const c_char) -> bool {
    done("gly_save_frame", || {
        let app = some(app)?;
        if path.is_null() {
            return Err("null path");
        }
        let path = unsafe { CStr::from_ptr(path) }.to_str().map_err(|_| "the path is not UTF-8")?;
        unsafe { (*app).save_to = Some(path.into()) };
        Ok(())
    })
}

// --- Drawing ---

fn loadable(batch: &Batch) -> Checked {
    let inside = |p: Vec3| (0.0..=WORLD).contains(&p.x) && (0.0..=WORLD).contains(&p.y) && p.z.abs() <= WORLD_HEIGHT;
    let all = batch.vertices.iter().map(|v| v.pos).chain(batch.glyphs.iter().chain(&batch.water).map(|g| g.pos));
    if all.into_iter().all(inside) { Ok(()) } else { Err("a world must lie in x and y 0 to 1024, z -1000 to 1000") }
}

/// Uploads the static world in place of the last: `n` chunks, each a batch and its centre. All is copied. Slow, as
/// the moonlight is traced here. No chunks at all empties the world. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_load_world(app: *mut App, chunks: *const GlyChunk, n: usize) -> bool {
    done("gly_load_world", || {
        let app = some(app)?;
        let chunks = unsafe { slice(chunks, n) }?;
        let copies = chunks
            .iter()
            .map(|chunk| {
                let batch = unsafe { get(chunk.batch) }?;
                loadable(batch)?;
                let centre = two(chunk.centre)?;
                let mut copy = Batch::default();
                copy.append(batch);
                Ok((centre, copy))
            })
            .collect::<Checked<Vec<_>>>()?;
        unsafe { (*app).renderer.load_world(&copies) };
        Ok(())
    })
}

/// One of the four batches rebuilt each frame (a `GlyLayer`), empty as the frame begins. Borrowed: good only inside
/// this callback, never to be freed. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_layer(app: *mut App, which: u32) -> *mut Batch {
    tried("gly_layer", null_mut(), || {
        let app = some(app)?;
        let all = [GlyLayer::Actors, GlyLayer::Still, GlyLayer::Close, GlyLayer::Ui];
        let which = pick(&all, which, "no such layer")?;
        unsafe {
            Ok(match which {
                GlyLayer::Actors => &raw mut (*app).layers.actors,
                GlyLayer::Still => &raw mut (*app).layers.still,
                GlyLayer::Close => &raw mut (*app).layers.close,
                GlyLayer::Ui => &raw mut (*app).layers.ui,
            })
        }
    })
}

/// The look a window starts with.
#[unsafe(no_mangle)]
pub extern "C" fn gly_look_default() -> GlyLook {
    let Look { bloom, fog, antialias, boughs, lamp_tint, sky_tint, .. } = Look::default();
    GlyLook { bloom, fog, antialias, boughs, lamp_tint: out3(lamp_tint), sky_tint: out3(sky_tint) }
}

fn look(l: &GlyLook) -> Checked<Look> {
    let amount = |v: f32| within(v, 0.0, LIMIT, "strengths and tints must be 0 or more");
    let tint = |v: GlyVec3| Ok::<_, &str>(vec3(amount(v.x)?, amount(v.y)?, amount(v.z)?));
    Ok(Look {
        bloom: amount(l.bloom)?,
        fog: amount(l.fog)?,
        antialias: l.antialias,
        boughs: l.boughs,
        lamp_tint: tint(l.lamp_tint)?,
        sky_tint: tint(l.sky_tint)?,
        ..Look::default()
    })
}

/// Sets how frames look from now on. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_look(app: *mut App, settings: *const GlyLook) -> bool {
    done("gly_set_look", || {
        let app = some(app)?;
        let new = look(unsafe { get(settings) }?)?;
        let old = unsafe { (*app).renderer.look };
        // Not in `GlyLook`: see `gly_set_grain`, `gly_set_world_grain`, `gly_set_wash`, `gly_set_stroke` and `gly_set_slice`.
        let kept = Look {
            grain: old.grain,
            world_grain: old.world_grain,
            wash: old.wash,
            stroke: old.stroke,
            slice: old.slice,
            ..new
        };
        unsafe { (*app).renderer.look = kept };
        Ok(())
    })
}

fn grain(size: f32) -> Checked<f32> {
    within(size, GRAIN.0, GRAIN.1, "the grain must be from 0.5 to 2")
}

/// Sets the size of the characters that the world and the figures are written in from now on: 1 is usual,
/// smaller is finer, from 0.5 to 2. Loose glyphs and words keep their own size. False, and nothing changed,
/// on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_grain(app: *mut App, size: f32) -> bool {
    done("gly_set_grain", || {
        let app = some(app)?;
        let size = grain(size)?;
        unsafe { (*app).renderer.look.grain = size };
        Ok(())
    })
}

/// Sets the size of the static world's characters beside `gly_set_grain` from now on, from 0.5 to 2: above 1,
/// broad surfaces are written larger than figures and fine things. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_world_grain(app: *mut App, size: f32) -> bool {
    done("gly_set_world_grain", || {
        let app = some(app)?;
        let size = grain(size)?;
        unsafe { (*app).renderer.look.world_grain = size };
        Ok(())
    })
}

fn wash(amount: f32) -> Checked<f32> {
    within(amount, 0.0, 1.0, "the wash must be from 0 to 1")
}

fn stroke(width: f32) -> Checked<f32> {
    within(width, STROKE.0, STROKE.1, "the stroke must be from 0.25 to 1")
}

/// Sets how much of each cell's own shaded colour lies behind its letter from now on, from 0, the usual, to 1.
/// False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_wash(app: *mut App, amount: f32) -> bool {
    done("gly_set_wash", || {
        let app = some(app)?;
        let amount = wash(amount)?;
        unsafe { (*app).renderer.look.wash = amount };
        Ok(())
    })
}

/// Sets the width of the strokes of the loose glyphs that bend in the wind from now on, from 0.25 to 1, the
/// usual. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_stroke(app: *mut App, width: f32) -> bool {
    done("gly_set_stroke", || {
        let app = some(app)?;
        let width = stroke(width)?;
        unsafe { (*app).renderer.look.stroke = width };
        Ok(())
    })
}

fn parted(x: f32, y: f32, angle: f32, apart: f32) -> Checked<Slice> {
    let place = |v: f32| within(v, -LIMIT, LIMIT, "the line must be given in numbers");
    let apart = within(apart, 0.0, LIMIT, "the sides can be 0 or more apart")?;
    Ok(Slice { at: vec2(place(x)?, place(y)?), angle: place(angle)?, apart })
}

/// Cuts the finished picture from now on along the line through (`x`, `y`), in window pixels with y up, at `angle`
/// radians anticlockwise from rightwards: its two sides slide `apart` window pixels past one another, and the words
/// of the UI layer stay whole. `apart` 0 is no cut, as at the start. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_slice(app: *mut App, x: f32, y: f32, angle: f32, apart: f32) -> bool {
    done("gly_set_slice", || {
        let app = some(app)?;
        let cut = parted(x, y, angle, apart)?;
        unsafe { (*app).renderer.look.slice = cut };
        Ok(())
    })
}

fn angle(radians: f32) -> Checked<f32> {
    within(radians, -LIMIT, LIMIT, "the turn must be a number")
}

/// Turns the view from now on, `radians` about the vertical; 0 is usual. The world, its moon and its traced maps
/// stay where they are. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_turn(app: *mut App, radians: f32) -> bool {
    done("gly_set_turn", || {
        let app = some(app)?;
        let radians = angle(radians)?;
        unsafe { (*app).turn = radians };
        Ok(())
    })
}

fn shown_share(shown: f32) -> Checked<f32> {
    within(shown, 0.0, 1.0, "what is shown must be from 0 to 1")
}

/// How much of chunk `chunk` of the last `gly_load_world` is drawn: 1 all of it (as loaded), 0 none. Light is still
/// traced from the whole world. An index out of range does nothing. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_fade(app: *mut App, chunk: usize, shown: f32) -> bool {
    done("gly_fade", || {
        let app = some(app)?;
        let shown = shown_share(shown)?;
        unsafe { (*app).renderer.fade(chunk, shown) };
        Ok(())
    })
}

/// Where in the window (pixels, y up) `point` of the world falls as `scene` sees it. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_project(app: *mut App, scene: *const GlyScene, point: GlyVec3, out: *mut GlyVec2) -> bool {
    done("gly_project", || {
        let app = some(app)?;
        let out = unsafe { get_mut(out) }?;
        let mut scene = view(unsafe { get(scene) }?, unsafe { (*app).screen })?;
        scene.camera.turn = unsafe { (*app).turn };
        *out = out2(scene.camera.project(three(point)?));
        Ok(())
    })
}

// --- Batches ---

/// Batches the caller owns, so that a borrowed layer handed to `gly_batch_free` is refused.
static OWNED: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());

fn owned() -> std::sync::MutexGuard<'static, BTreeSet<usize>> {
    OWNED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A new empty batch, the caller's until `gly_batch_free`.
#[unsafe(no_mangle)]
pub extern "C" fn gly_batch_new() -> *mut Batch {
    let batch = Box::into_raw(Box::<Batch>::default());
    owned().insert(batch as usize);
    batch
}

/// Frees a batch of `gly_batch_new`. NULL does nothing; a layer is refused.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_free(batch: *mut Batch) {
    if batch.is_null() {
        return;
    }
    done("gly_batch_free", || {
        if !owned().remove(&(batch as usize)) {
            return Err("not a batch of gly_batch_new, or freed already");
        }
        drop(unsafe { Box::from_raw(batch) });
        Ok(())
    });
}

/// Empties a batch. False on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_clear(batch: *mut Batch) -> bool {
    done("gly_batch_clear", || {
        unsafe { get_mut(batch) }?.clear();
        Ok(())
    })
}

/// Solids added to the batch from now on are written with the small characters of figures, or no longer. It only
/// matters in the static world. `gly_batch_clear` turns it off. False on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_set_fine(batch: *mut Batch, fine: bool) -> bool {
    done("gly_batch_set_fine", || {
        unsafe { get_mut(batch) }?.fine = fine;
        Ok(())
    })
}

/// Adds a copy of all of `other` to `batch`. False on null, or if both are one batch.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_append(batch: *mut Batch, other: *const Batch) -> bool {
    done("gly_batch_append", || {
        if std::ptr::eq(batch, other) {
            return Err("a batch cannot be added to itself");
        }
        let other = unsafe { get(other) }?;
        unsafe { get_mut(batch) }?.append(other);
        Ok(())
    })
}

/// Adds triangles. `indices` count into `vertices`, three to a triangle. All is copied. False, and nothing added, on
/// bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_mesh(
    batch: *mut Batch,
    vertices: *const GlyVertex,
    vertex_count: usize,
    indices: *const u32,
    index_count: usize,
) -> bool {
    done("gly_batch_mesh", || {
        let batch = unsafe { get_mut(batch) }?;
        let vertices = unsafe { slice(vertices, vertex_count) }?;
        let indices = unsafe { slice(indices, index_count) }?;
        if !indices.len().is_multiple_of(3) {
            return Err("indices do not come in threes");
        }
        if indices.iter().any(|&i| i as usize >= vertices.len()) {
            return Err("an index is beyond the vertices");
        }
        let made = vertices
            .iter()
            .map(|v| {
                let normal = three(v.normal)?.try_normalize().ok_or("a normal of no length")?;
                let fine = if batch.fine { FINE } else { 0.0 };
                let material = material(v.material)? as u8 as f32 + fine;
                Ok(Vertex { pos: three(v.position)?, normal, color: three(v.color)?, material })
            })
            .collect::<Checked<Vec<_>>>()?;
        let base = batch.vertices.len() as u32;
        batch.vertices.extend(made);
        batch.indices.extend(indices.iter().map(|i| base + i));
        Ok(())
    })
}

/// Lets `make` add a solid, and takes it back if any of it is not finite.
fn solid(batch: &mut Batch, make: impl FnOnce(&mut Batch)) -> Checked {
    let (vertices, indices) = (batch.vertices.len(), batch.indices.len());
    make(batch);
    if batch.vertices[vertices..].iter().all(|v| v.pos.is_finite() && v.normal.is_finite()) {
        return Ok(());
    }
    batch.vertices.truncate(vertices);
    batch.indices.truncate(indices);
    batch.shadowless.retain(|r| r.end <= indices);
    Err("these numbers make no finite shape")
}

/// Adds a closed tube through `n` rings, at least 2. Neighbouring centres, and those one apart, must differ. False,
/// and nothing added, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_tube(
    batch: *mut Batch,
    rings: *const GlyRing,
    n: usize,
    color: GlyVec3,
    material_id: u32,
) -> bool {
    done("gly_batch_tube", || {
        let batch = unsafe { get_mut(batch) }?;
        let path = unsafe { slice(rings, n) }?
            .iter()
            .map(|r| Ok((three(r.centre)?, within(r.radius, 0.0, LIMIT, "a radius below 0")?)))
            .collect::<Checked<Vec<_>>>()?;
        let apart = |step: usize| path.iter().zip(path.iter().skip(step)).all(|(a, b)| a.0.distance(b.0) >= THIN);
        if path.len() < 2 || !apart(1) || !apart(2) {
            return Err("a tube needs 2 rings or more, with centres apart");
        }
        let (color, material) = (three(color)?, material(material_id)?);
        solid(batch, |b| b.tube(&path, color, material))
    })
}

/// Adds an ellipsoid with radii of 0.0001 or more; `rough` roughens its surface, 0 is smooth. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_blob(
    batch: *mut Batch,
    centre: GlyVec3,
    radii: GlyVec3,
    rough: f32,
    color: GlyVec3,
    material_id: u32,
) -> bool {
    done("gly_batch_blob", || {
        let batch = unsafe { get_mut(batch) }?;
        let (centre, radii, color) = (three(centre)?, three(radii)?, three(color)?);
        within(radii.min_element(), THIN, LIMIT, "radii must be 0.0001 or more")?;
        sane(&[rough])?;
        let material = material(material_id)?;
        solid(batch, |b| b.blob(centre, radii, rough, color, material))
    })
}

/// Adds a box of half extents `half`, turned `yaw` radians about the vertical. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_block(
    batch: *mut Batch,
    centre: GlyVec3,
    half: GlyVec3,
    yaw: f32,
    color: GlyVec3,
    material_id: u32,
) -> bool {
    done("gly_batch_block", || {
        let batch = unsafe { get_mut(batch) }?;
        let (centre, half, color) = (three(centre)?, three(half)?, three(color)?);
        within(half.min_element(), 0.0, LIMIT, "half extents must be 0 or more")?;
        sane(&[yaw])?;
        let material = material(material_id)?;
        solid(batch, |b| b.block(centre, half, yaw, color, material))
    })
}

/// Adds one loose character (32 to 127, 127 a filled cell) `size` high. In the UI layer `position` and `size` are
/// window pixels. `sway` is how far wind bends it; negative makes it give its own light, and -2 or less also
/// keeps it from being cut away round the player. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_glyph(
    batch: *mut Batch,
    position: GlyVec3,
    ch: u32,
    size: f32,
    angle: f32,
    sway: f32,
    color: GlyVec3,
) -> bool {
    done("gly_batch_glyph", || {
        let batch = unsafe { get_mut(batch) }?;
        sane(&[angle, sway])?;
        let size = within(size, 0.0, LIMIT, "a size below 0")?;
        batch.glyph(three(position)?, character(ch)?, size, angle, sway, three(color)?);
        Ok(())
    })
}

/// Adds a character floating on water, which only the static world draws. `moon` is how far it lies from the moon's
/// image, `run` its drift speed towards `flow` (radians), `shine` how brightly it mirrors. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_water_tile(
    batch: *mut Batch,
    position: GlyVec3,
    ch: u32,
    size: f32,
    moon: GlyVec2,
    run: f32,
    flow: f32,
    shine: f32,
) -> bool {
    done("gly_batch_water_tile", || {
        let batch = unsafe { get_mut(batch) }?;
        sane(&[flow, shine])?;
        let size = within(size, 0.0, LIMIT, "a size below 0")?;
        let run = within(run, 0.0, LIMIT, "a speed below 0")?;
        batch.water_tile(three(position)?, character(ch)?, size, two(moon)?, run, flow, shine);
        Ok(())
    })
}

/// Writes NUL terminated text for the UI layer, `size` pixels high, the bottom left of its first letter at
/// `position`. Bytes other than printable ASCII show as '?'; there are no line breaks. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_text(
    batch: *mut Batch,
    position: GlyVec2,
    face_id: u32,
    size: f32,
    color: GlyVec3,
    string: *const c_char,
) -> bool {
    done("gly_batch_text", || {
        let batch = unsafe { get_mut(batch) }?;
        let size = within(size, 0.0, LIMIT, "a size below 0")?;
        let string = unsafe { words(string) }?;
        text::print(batch, two(position)?, face(face_id)?, size, three(color)?, &string);
        Ok(())
    })
}

/// Writes a face in another font: the `n` bytes of a TrueType or OpenType file, copied. Call it before `gly_run` and
/// before any text is measured. Characters the font lacks keep the engine's own. False if it is refused.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_font(face_id: u32, bytes: *const u8, n: usize) -> bool {
    done("gly_set_font", || text::set_font(face(face_id)?, unsafe { slice(bytes, n) }?))
}

/// The width of `string` as `gly_batch_text` would write it. 0 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_text_width(face_id: u32, size: f32, string: *const c_char) -> f32 {
    tried("gly_text_width", 0.0, || {
        let size = within(size, 0.0, LIMIT, "a size below 0")?;
        Ok(text::width(face(face_id)?, &unsafe { words(string) }?, size))
    })
}

// --- Fur and hair ---

/// Most tufts one call grows, and most locks of one head of hair.
const MOST_TUFTS: f32 = 200_000.0;
const MOST_LOCKS: usize = 4096;

/// How many indices a batch holds: where the next solid begins, for `gly_batch_fur`. 0 on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_index_count(batch: *const Batch) -> usize {
    tried("gly_batch_index_count", 0, || Ok(unsafe { get(batch) }?.indices.len()))
}

/// A short, tidy coat that hangs down.
#[unsafe(no_mangle)]
pub extern "C" fn gly_fur_default() -> GlyFur {
    let fur = Fur::default();
    GlyFur {
        length: fur.length,
        thick: fur.thick,
        density: fur.density,
        lie: out3(fur.lie),
        unkempt: fur.unkempt,
        root: out3(fur.root),
        tip: out3(fur.tip),
        wind: out3(fur.wind),
        time: fur.time,
    }
}

/// Grows fur on every triangle from the index `from` on: ask `gly_batch_index_count` before adding what is to be furry.
/// It takes the colours of what it grows on. False, and nothing added, on bad input or above 200000 tufts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_fur(batch: *mut Batch, from: usize, fur: *const GlyFur) -> bool {
    done("gly_batch_fur", || {
        let (batch, f) = (unsafe { get_mut(batch) }?, unsafe { get(fur) }?);
        let size = |v| within(v, 0.0, 100.0, "fur's length and thickness must be 0 to 100");
        sane(&[f.time])?;
        let fur = Fur {
            length: size(f.length)?,
            thick: size(f.thick)?,
            density: within(f.density, 0.0, LIMIT, "a density below 0")?,
            lie: three(f.lie)?,
            unkempt: within(f.unkempt, 0.0, 1.0, "unkempt must be 0 to 1")?,
            root: three(f.root)?,
            tip: three(f.tip)?,
            wind: three(f.wind)?,
            time: f.time,
        };
        if from > batch.indices.len() || !from.is_multiple_of(3) {
            return Err("no triangle begins at that index");
        }
        within(batch.tufts(from, &fur), 0.0, MOST_TUFTS, "more than 200000 tufts")?;
        solid(batch, |b| b.fur(from, &fur))
    })
}

/// Writes up to `n` roots for a head shaped like an ellipsoid of `radii`, whose face looks along `face`, combed back from
/// it. Gives how many it wrote, or 0 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_scalp(radii: GlyVec3, face: GlyVec3, roots: *mut GlyRoot, n: usize) -> usize {
    tried("gly_scalp", 0, || {
        let (radii, face) = (three(radii)?, three(face)?);
        if radii.min_element() < THIN || roots.is_null() || n > MOST_LOCKS {
            return Err("a head of no size, no room for roots, or more than 4096");
        }
        let made = hair::scalp(radii, face, n);
        let count = made.len().min(n);
        for (i, (position, out)) in made.into_iter().take(n).enumerate() {
            unsafe { roots.add(i).write(GlyRoot { position: out3(position), out: out3(out) }) };
        }
        Ok(count)
    })
}

/// Hair of `length`, 0.01 to 100, with a lock to each of `n` roots, 1 to 4096. The caller's until `gly_hair_free`. NULL on
/// bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_new(roots: *const GlyRoot, n: usize, length: f32) -> *mut Hair {
    tried("gly_hair_new", null_mut(), || {
        if !(1..=MOST_LOCKS).contains(&n) {
            return Err("hair has 1 to 4096 locks");
        }
        let length = within(length, 0.01, 100.0, "hair must be 0.01 to 100 long")?;
        let roots = unsafe { slice(roots, n) }?
            .iter()
            .map(|r| match (three(r.position)?, three(r.out)?) {
                (_, out) if out.length() < THIN => Err("a root that grows no way"),
                root => Ok(root),
            })
            .collect::<Checked<Vec<_>>>()?;
        Ok(Box::into_raw(Box::new(Hair::new(&roots, length))))
    })
}

/// Frees hair. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_free(hair: *mut Hair) {
    if !hair.is_null() {
        drop(unsafe { Box::from_raw(hair) });
    }
}

/// What new hair has: straight and rather limp.
#[unsafe(no_mangle)]
pub extern "C" fn gly_hair_style_default() -> GlyHairStyle {
    let hair = Hair::new(&[], 1.0);
    GlyHairStyle {
        stiffness: hair.stiffness,
        curl: hair.curl,
        thick: hair.thick,
        spread: hair.spread,
        strands: hair.strands as u32,
    }
}

/// Changes how hair looks and hangs. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_set_style(hair: *mut Hair, style: *const GlyHairStyle) -> bool {
    done("gly_hair_set_style", || {
        let (hair, style) = (unsafe { get_mut(hair) }?, unsafe { get(style) }?);
        let share = |v| within(v, 0.0, 1.0, "stiffness and curl must be 0 to 1");
        let size = |v| within(v, 0.0, 100.0, "thick and spread must be 0 to 100");
        if !(1..=64).contains(&style.strands) {
            return Err("a lock has 1 to 64 strands");
        }
        let (stiffness, curl) = (share(style.stiffness)?, share(style.curl)?);
        let (thick, spread) = (size(style.thick)?, size(style.spread)?);
        (hair.stiffness, hair.curl, hair.thick, hair.spread) = (stiffness, curl, thick, spread);
        hair.strands = style.strands as usize;
        Ok(())
    })
}

/// Lets `dt` seconds pass, with the head now at `position` and turned by `rotation`. The hair stays out of the `n` `balls`:
/// give it the head itself and the shoulders. A jump farther than its own length puts it down there at rest. The wind is
/// at most 50. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_step(
    hair: *mut Hair,
    dt: f32,
    position: GlyVec3,
    rotation: GlyQuat,
    wind: GlyVec3,
    balls: *const GlyBall,
    n: usize,
) -> bool {
    done("gly_hair_step", || {
        let hair = unsafe { get_mut(hair) }?;
        let dt = within(dt, 0.0, LIMIT, "dt must be 0 to a million")?;
        let (position, rotation, wind) = (three(position)?, turn(rotation)?, three(wind)?);
        within(wind.length(), 0.0, 50.0, "wind must be 50 or less")?;
        let balls = unsafe { slice(balls, n) }?
            .iter()
            .map(|b| Ok((three(b.centre)?, within(b.radius, 0.0, LIMIT, "a radius below 0")?)))
            .collect::<Checked<Vec<_>>>()?;
        hair.step(dt, position, rotation, wind, &balls);
        Ok(())
    })
}

/// Models hair as of the last step, in colours from `root` to `tip`. Before the first step there is none. False, and nothing
/// added, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_draw(
    hair: *const Hair,
    batch: *mut Batch,
    root: GlyVec3,
    tip: GlyVec3,
    material_id: u32,
) -> bool {
    done("gly_hair_draw", || {
        let (hair, batch) = (unsafe { get(hair) }?, unsafe { get_mut(batch) }?);
        let (root, tip, material) = (three(root)?, three(tip)?, material(material_id)?);
        solid(batch, |b| hair.draw(b, root, tip, material))
    })
}

// --- Sound ---

/// A sound of `n` mono samples, 44100 to the second, copied. The caller's until `gly_sound_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_sound_new(samples: *const f32, n: usize) -> *mut GlySound {
    tried("gly_sound_new", null_mut(), || {
        let samples = unsafe { slice(samples, n) }?;
        if samples.is_empty() {
            return Err("a sound needs samples");
        }
        sane(samples)?;
        Ok(Box::into_raw(Box::new(GlySound(samples.into()))))
    })
}

/// Frees a sound. It plays on if it is playing. NULL does nothing; never free one twice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_sound_free(sound: *mut GlySound) {
    if !sound.is_null() {
        drop(unsafe { Box::from_raw(sound) });
    }
}

/// Opens the sound device with `n` looping sounds, silent until `gly_loop` raises them. Opening again replaces all
/// that. Without a device all sound calls still succeed and nothing is heard. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_audio_open(app: *mut App, loops: *const *const GlySound, n: usize) -> bool {
    done("gly_audio_open", || {
        let app = some(app)?;
        let loops = unsafe { slice(loops, n) }?
            .iter()
            .map(|&s| Ok(unsafe { get(s) }?.0.clone()))
            .collect::<Checked<Vec<_>>>()?;
        unsafe { (*app).audio = Some(Audio::open(loops)) };
        Ok(())
    })
}

unsafe fn opened<'a>(app: *mut App) -> Checked<&'a Audio> {
    let app = some(app)?;
    unsafe { (*app).audio.as_ref() }.ok_or("gly_audio_open was not called")
}

fn level(gain: f32) -> Checked<f32> {
    within(gain, 0.0, LIMIT, "a gain below 0")
}

/// Plays a sound once. `pan` is -1 (left) to 1. False on bad input or before `gly_audio_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_play(app: *mut App, sound: *const GlySound, gain: f32, pan: f32) -> bool {
    done("gly_play", || {
        let audio = unsafe { opened(app) }?;
        sane(&[pan])?;
        audio.play(unsafe { get(sound) }?.0.clone(), level(gain)?, pan);
        Ok(())
    })
}

/// Sets the loudness and place of loop `slot`, its position in the array given to `gly_audio_open`. A slot that is
/// not there is ignored. False on bad input or before `gly_audio_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_loop(app: *mut App, slot: u32, gain: f32, pan: f32) -> bool {
    done("gly_loop", || {
        let audio = unsafe { opened(app) }?;
        sane(&[pan])?;
        audio.set_loop(slot as usize, level(gain)?, pan);
        Ok(())
    })
}

/// Sets the loudness of everything. False on bad input or before `gly_audio_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_volume(app: *mut App, gain: f32) -> bool {
    done("gly_volume", || {
        unsafe { opened(app) }?.set_master(level(gain)?);
        Ok(())
    })
}

// --- Physics ---

/// A new world of bodies with z up, the caller's until `gly_physics_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub extern "C" fn gly_physics_new(gravity: GlyVec3) -> *mut Physics {
    tried("gly_physics_new", null_mut(), || Ok(Box::into_raw(Box::new(Physics::new(three(gravity)?)))))
}

/// Frees a physics world and its bodies. NULL does nothing; never free one twice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_physics_free(physics: *mut Physics) {
    if !physics.is_null() {
        drop(unsafe { Box::from_raw(physics) });
    }
}

/// Lets `dt` seconds pass, in steps of 1/60; the rest is kept. At most 0.25 is caught up. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_physics_step(physics: *mut Physics, dt: f32) -> bool {
    done("gly_physics_step", || {
        let physics = unsafe { get_mut(physics) }?;
        physics.step(within(dt, 0.0, LIMIT, "dt must be 0 to a million")?);
        Ok(())
    })
}

/// A dynamic ball of radius 0.5 at the origin.
#[unsafe(no_mangle)]
pub extern "C" fn gly_body_def_default() -> GlyBodyDef {
    let body = Body::default();
    GlyBodyDef {
        kind: GlyBody::Dynamic as u32,
        shape: GlyShape::Ball as u32,
        size: out3(Vec3::splat(0.5)),
        position: out3(body.position),
        rotation: GlyQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
        density: body.density,
        friction: body.friction,
        restitution: body.restitution,
    }
}

fn body(def: &GlyBodyDef) -> Checked<Body> {
    let kinds = [GlyBody::Fixed, GlyBody::Dynamic, GlyBody::Kinematic];
    let kind = match pick(&kinds, def.kind, "no such kind of body")? {
        GlyBody::Fixed => BodyKind::Fixed,
        GlyBody::Dynamic => BodyKind::Dynamic,
        GlyBody::Kinematic => BodyKind::Kinematic,
    };
    let side = |v: f32| within(v, 0.001, 1e4, "sizes must be 0.001 to 10000");
    let GlyVec3 { x, y, z } = def.size;
    let shapes = [GlyShape::Ball, GlyShape::Block, GlyShape::Capsule];
    let shape = match pick(&shapes, def.shape, "no such shape")? {
        GlyShape::Ball => Shape::Ball(side(x)?),
        GlyShape::Block => Shape::Block(vec3(side(x)?, side(y)?, side(z)?)),
        GlyShape::Capsule => Shape::Capsule { radius: side(x)?, half: side(z)? },
    };
    let amount = |v: f32| within(v, 0.0, LIMIT, "density, friction and restitution must be 0 to a million");
    Ok(Body {
        kind,
        shape,
        position: three(def.position)?,
        rotation: turn(def.rotation)?,
        density: amount(def.density)?,
        friction: amount(def.friction)?,
        restitution: amount(def.restitution)?,
    })
}

/// Adds a body and gives its id. `GLY_NO_BODY` on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_add(physics: *mut Physics, def: *const GlyBodyDef) -> u64 {
    tried("gly_body_add", GLY_NO_BODY, || {
        let physics = unsafe { get_mut(physics) }?;
        Ok(physics.add(&body(unsafe { get(def) }?)?).0)
    })
}

/// Adds a fixed body shaped like the solids of `batch`, which is copied; water and pure black are left out.
/// `GLY_NO_BODY` on null or if no triangle is left.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_add_mesh(physics: *mut Physics, batch: *const Batch) -> u64 {
    tried("gly_body_add_mesh", GLY_NO_BODY, || {
        let physics = unsafe { get_mut(physics) }?;
        let batch = unsafe { get(batch) }?;
        Ok(physics.add_mesh(batch).ok_or("no solid triangle in the batch")?.0)
    })
}

const GONE: &str = "no such body";

fn found(there: bool) -> Checked {
    if there { Ok(()) } else { Err(GONE) }
}

fn kinematic(physics: &Physics, body: u64) -> Checked<BodyId> {
    match physics.kind(BodyId(body)).ok_or(GONE)? {
        BodyKind::Kinematic => Ok(BodyId(body)),
        _ => Err("only a kinematic body can be moved so"),
    }
}

/// Takes a body out. False if there is none, as with all `gly_body_*`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_remove(physics: *mut Physics, body: u64) -> bool {
    done("gly_body_remove", || found(unsafe { get_mut(physics) }?.remove(BodyId(body))))
}

/// Writes where a body is and how it is turned. False, and both untouched, if there is none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_transform(
    physics: *const Physics,
    body: u64,
    position: *mut GlyVec3,
    rotation: *mut GlyQuat,
) -> bool {
    done("gly_body_transform", || {
        let (at, q) = unsafe { get(physics) }?.transform(BodyId(body)).ok_or(GONE)?;
        let (position, rotation) = unsafe { (get_mut(position)?, get_mut(rotation)?) };
        *position = out3(at);
        *rotation = GlyQuat { x: q.x, y: q.y, z: q.z, w: q.w };
        Ok(())
    })
}

/// Puts a body somewhere at once, pushing nothing on the way. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_set_transform(
    physics: *mut Physics,
    body: u64,
    position: GlyVec3,
    rotation: GlyQuat,
) -> bool {
    done("gly_body_set_transform", || {
        let physics = unsafe { get_mut(physics) }?;
        found(physics.set_transform(BodyId(body), three(position)?, turn(rotation)?))
    })
}

/// Writes a body's velocity. False if there is no such body.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_velocity(physics: *const Physics, body: u64, out: *mut GlyVec3) -> bool {
    done("gly_body_velocity", || {
        let velocity = unsafe { get(physics) }?.velocity(BodyId(body)).ok_or(GONE)?;
        *unsafe { get_mut(out) }? = out3(velocity);
        Ok(())
    })
}

/// Sets a body's velocity. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_set_velocity(physics: *mut Physics, body: u64, velocity: GlyVec3) -> bool {
    done("gly_body_set_velocity", || {
        let physics = unsafe { get_mut(physics) }?;
        found(physics.set_velocity(BodyId(body), three(velocity)?))
    })
}

/// Strikes a dynamic body. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_impulse(physics: *mut Physics, body: u64, impulse: GlyVec3) -> bool {
    done("gly_body_impulse", || {
        let physics = unsafe { get_mut(physics) }?;
        found(physics.impulse(BodyId(body), three(impulse)?))
    })
}

/// Sends a kinematic body to `position`, where the next step takes it. False for any other kind, or bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_move(physics: *mut Physics, body: u64, position: GlyVec3) -> bool {
    done("gly_body_move", || {
        let physics = unsafe { get_mut(physics) }?;
        let body = kinematic(physics, body)?;
        found(physics.move_to(body, three(position)?))
    })
}

/// Walks a kinematic body `by`, sliding along what it cannot pass and shoving what it can. `grounded`, if not NULL,
/// is told whether it stands on something. It climbs no steps; put gravity into `by`. It sees the world as of the
/// last step. False for any other kind of body, or bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_character_move(
    physics: *mut Physics,
    body: u64,
    by: GlyVec3,
    dt: f32,
    grounded: *mut bool,
) -> bool {
    done("gly_character_move", || {
        let physics = unsafe { get_mut(physics) }?;
        let body = kinematic(physics, body)?;
        let dt = within(dt, 0.0, LIMIT, "dt must be 0 to a million")?;
        let stands = physics.move_character(body, three(by)?, dt).ok_or("the body has no shape")?;
        if let Some(out) = unsafe { grounded.as_mut() } {
            *out = stands;
        }
        Ok(())
    })
}

/// Finds the first body along `direction` within `max`, as of the last step. False if there is none (silently), or
/// on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ray_cast(
    physics: *const Physics,
    origin: GlyVec3,
    direction: GlyVec3,
    max: f32,
    out: *mut GlyHit,
) -> bool {
    tried("gly_ray_cast", false, || {
        let physics = unsafe { get(physics) }?;
        let out = unsafe { get_mut(out) }?;
        let max = within(max, 0.0, LIMIT, "max must be 0 to a million")?;
        let direction = three(direction)?;
        if direction.try_normalize().is_none() {
            return Err("a direction of no length");
        }
        let hit = physics.ray_cast(three(origin)?, direction, max);
        if let Some(hit) = hit {
            *out = GlyHit { body: hit.body.0, distance: hit.distance, normal: out3(hit.normal) };
        }
        Ok(hit.is_some())
    })
}

/// A square of cloth of side 1 at the origin, hanging from its first row, with 16 by 16 points.
#[unsafe(no_mangle)]
pub extern "C" fn gly_cloth_def_default() -> GlyClothDef {
    let cloth = Cloth::default();
    GlyClothDef {
        corner: out3(cloth.corner),
        across: out3(cloth.across),
        down: out3(cloth.down),
        cols: cloth.cols as u32,
        rows: cloth.rows as u32,
        weight: cloth.weight,
        stiffness: cloth.stiffness,
        friction: cloth.friction,
    }
}

fn cloth(def: &GlyClothDef) -> Checked<Cloth> {
    let side = |edge: GlyVec3, points: u32| {
        let edge = three(edge)?;
        if !(2..=32).contains(&points) {
            return Err("cloth has 2 to 32 points each way");
        }
        within(edge.length(), 0.02 * (points - 1) as f32, 100.0, "points 0.02 apart or more, edges 100 or less")?;
        Ok(edge)
    };
    let (across, down) = (side(def.across, def.cols)?, side(def.down, def.rows)?);
    if across.normalize().cross(down.normalize()).length() < 0.01 {
        return Err("the edges of a cloth must not be parallel");
    }
    Ok(Cloth {
        corner: three(def.corner)?,
        across,
        down,
        cols: def.cols as usize,
        rows: def.rows as usize,
        weight: within(def.weight, 0.01, 1000.0, "weight must be 0.01 to 1000")?,
        stiffness: within(def.stiffness, 0.0, 60.0, "stiffness must be 0 to 60")?,
        friction: within(def.friction, 0.0, LIMIT, "friction must be 0 to a million")?,
    })
}

const NO_POINT: &str = "no such cloth or point";

/// Adds a cloth and gives its id, a body id: `gly_body_remove`, `gly_body_transform` (its middle), rays and contacts
/// know it; the setters of bodies refuse it. `GLY_NO_BODY` on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_add(physics: *mut Physics, def: *const GlyClothDef) -> u64 {
    tried("gly_cloth_add", GLY_NO_BODY, || {
        let physics = unsafe { get_mut(physics) }?;
        Ok(physics.add_cloth(&cloth(unsafe { get(def) }?)?).0)
    })
}

/// Holds a point where it is: to the body `to`, which carries it along, or in the air if `to` is `GLY_NO_BODY`. False
/// on bad input, as with all `gly_cloth_*`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_hold(physics: *mut Physics, cloth: u64, col: u32, row: u32, to: u64) -> bool {
    done("gly_cloth_hold", || {
        let physics = unsafe { get_mut(physics) }?;
        let to = (to != GLY_NO_BODY).then_some(BodyId(to));
        let held = physics.hold(BodyId(cloth), col as usize, row as usize, to);
        if held { Ok(()) } else { Err("no such cloth, point or body to hold it, or that body is a cloth") }
    })
}

/// Moves a point held in the air to `position`, where the next step takes it. False for any other point.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_move_hold(
    physics: *mut Physics,
    cloth: u64,
    col: u32,
    row: u32,
    position: GlyVec3,
) -> bool {
    done("gly_cloth_move_hold", || {
        let physics = unsafe { get_mut(physics) }?;
        let moved = physics.move_hold(BodyId(cloth), col as usize, row as usize, three(position)?);
        if moved { Ok(()) } else { Err("no such cloth or point, or it is not held in the air") }
    })
}

/// Lets a point go. True also if nothing held it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_release(physics: *mut Physics, cloth: u64, col: u32, row: u32) -> bool {
    done("gly_cloth_release", || {
        let physics = unsafe { get_mut(physics) }?;
        if physics.release(BodyId(cloth), col as usize, row as usize) { Ok(()) } else { Err(NO_POINT) }
    })
}

/// Writes where a point of a cloth is.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_point(
    physics: *const Physics,
    cloth: u64,
    col: u32,
    row: u32,
    out: *mut GlyVec3,
) -> bool {
    done("gly_cloth_point", || {
        let at = unsafe { get(physics) }?.cloth_point(BodyId(cloth), col as usize, row as usize).ok_or(NO_POINT)?;
        *unsafe { get_mut(out) }? = out3(at);
        Ok(())
    })
}

/// Models a cloth into `batch` as it now is, both of its sides.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_draw(
    physics: *const Physics,
    cloth: u64,
    batch: *mut Batch,
    color: GlyVec3,
    material_id: u32,
) -> bool {
    done("gly_cloth_draw", || {
        let physics = unsafe { get(physics) }?;
        let batch = unsafe { get_mut(batch) }?;
        let (color, material) = (three(color)?, material(material_id)?);
        let mut drawn = false;
        solid(batch, |b| drawn = physics.draw_cloth(BodyId(cloth), b, color, material))?;
        if drawn { Ok(()) } else { Err("no such cloth") }
    })
}

/// Sets the velocity of the air, at most 50 long, which blows cloth about and nothing else. Vary it to make cloth
/// flutter. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_physics_wind(physics: *mut Physics, wind: GlyVec3) -> bool {
    done("gly_physics_wind", || {
        let physics = unsafe { get_mut(physics) }?;
        let wind = three(wind)?;
        within(wind.length(), 0.0, 50.0, "wind must be at most 50")?;
        physics.wind = wind;
        Ok(())
    })
}

/// Takes the oldest contact not yet read. False when there is none (silently), or on null. 1024 are kept.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_next_contact(physics: *mut Physics, out: *mut GlyContact) -> bool {
    tried("gly_next_contact", false, || {
        let physics = unsafe { get_mut(physics) }?;
        let out = unsafe { get_mut(out) }?;
        let contact = physics.next_contact();
        if let Some(c) = contact {
            *out = GlyContact { a: c.a.0, b: c.b.0, started: c.started };
        }
        Ok(contact.is_some())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null;

    const UP: GlyVec3 = GlyVec3 { x: 0.0, y: 0.0, z: 1.0 };
    const ONE: GlyVec3 = GlyVec3 { x: 1.0, y: 1.0, z: 1.0 };
    const NONE: GlyVec3 = GlyVec3 { x: 0.0, y: 0.0, z: 0.0 };
    const NAN: GlyVec3 = GlyVec3 { x: f32::NAN, y: 0.0, z: 0.0 };

    fn ring(x: f32, z: f32) -> GlyRing {
        GlyRing { centre: GlyVec3 { x, y: 5.0, z }, radius: 0.5 }
    }

    fn corner(x: f32, y: f32) -> GlyVertex {
        GlyVertex { position: GlyVec3 { x, y, z: 0.0 }, normal: UP, color: ONE, material: 3 }
    }

    #[test]
    fn bad_fur_and_hair_are_refused_and_good_ones_grow() {
        unsafe {
            let b = gly_batch_new();
            assert!(gly_batch_blob(b, UP, ONE, 0.0, ONE, 4));
            let bare = gly_batch_index_count(b);
            let good = gly_fur_default();
            for bad in [
                GlyFur { length: -1.0, ..good },
                GlyFur { density: 1e6, ..good },
                GlyFur { lie: NAN, ..good },
                GlyFur { unkempt: 2.0, ..good },
                GlyFur { time: f32::INFINITY, ..good },
            ] {
                assert!(!gly_batch_fur(b, 0, &bad));
            }
            assert!(!gly_batch_fur(b, 1, &good) && !gly_batch_fur(b, bare + 3, &good) && !gly_batch_fur(b, 0, null()));
            assert_eq!(gly_batch_index_count(b), bare);
            assert!(gly_batch_fur(b, 0, &good) && gly_batch_index_count(b) > bare);
            gly_batch_clear(b);

            let mut roots = [GlyRoot { position: NONE, out: NONE }; 40];
            assert!(gly_hair_new(roots.as_ptr(), 40, 1.0).is_null() && gly_hair_new(null(), 3, 1.0).is_null());
            assert_eq!(gly_scalp(NONE, UP, roots.as_mut_ptr(), 40) + gly_scalp(ONE, UP, null_mut(), 40), 0);
            let n = gly_scalp(ONE, UP, roots.as_mut_ptr(), 40);
            assert!(n > 10 && gly_hair_new(roots.as_ptr(), n, 0.0).is_null());
            let hair = gly_hair_new(roots.as_ptr(), n, 2.0);
            let style = gly_hair_style_default();
            assert!(gly_hair_set_style(hair, &GlyHairStyle { curl: 1.0, ..style }));
            assert!(!gly_hair_set_style(hair, &GlyHairStyle { strands: 0, ..style }));
            assert!(gly_hair_draw(hair, b, ONE, ONE, 4) && gly_batch_index_count(b) == 0);
            let level = GlyQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
            let head = GlyBall { centre: UP, radius: 1.0 };
            assert!(gly_hair_step(hair, 0.02, UP, level, ONE, &head, 1));
            assert!(
                !gly_hair_step(hair, -1.0, UP, level, ONE, &head, 1)
                    && !gly_hair_step(hair, 0.1, NAN, level, ONE, null(), 0)
            );
            assert!(!gly_hair_step(hair, 0.1, UP, level, GlyVec3 { x: 51.0, ..NONE }, null(), 0));
            assert!(gly_hair_draw(hair, b, ONE, ONE, 4) && gly_batch_index_count(b) > 0);
            assert!(!gly_hair_draw(hair, b, ONE, ONE, 8) && !gly_hair_draw(null(), b, ONE, ONE, 4));
            gly_hair_free(hair);
            gly_hair_free(null_mut());
            gly_batch_free(b);
        }
    }

    #[test]
    fn bad_batches_are_refused_and_add_nothing() {
        unsafe {
            let b = gly_batch_new();
            let v = [corner(5.0, 0.0), corner(6.0, 0.0), corner(5.0, 1.0)];
            assert!(!gly_batch_mesh(b, v.as_ptr(), 3, [0u32, 1, 3].as_ptr(), 3));
            assert!(!gly_batch_mesh(b, v.as_ptr(), 3, [0u32, 1].as_ptr(), 2));
            assert!(!gly_batch_mesh(b, null(), 3, null(), 0));
            assert!(!gly_batch_mesh(b, v.as_ptr(), usize::MAX, null(), 0));
            let flat = [GlyVertex { normal: NONE, ..v[0] }];
            assert!(!gly_batch_mesh(b, flat.as_ptr(), 1, null(), 0));
            let odd = [GlyVertex { material: 8, ..v[0] }];
            assert!(!gly_batch_mesh(b, odd.as_ptr(), 1, null(), 0));
            for path in
                [vec![ring(0.0, 0.0)], vec![ring(0.0, 0.0); 2], vec![ring(0.0, 0.0), ring(0.0, 1.0), ring(0.0, 0.0)]]
            {
                assert!(!gly_batch_tube(b, path.as_ptr(), path.len(), ONE, 0));
            }
            assert!(!gly_batch_blob(b, NONE, NONE, 0.0, ONE, 0));
            assert!(!gly_batch_blob(b, NAN, ONE, 0.0, ONE, 0));
            assert!(!gly_batch_block(b, NONE, ONE, f32::INFINITY, ONE, 0));
            assert!(!gly_batch_glyph(b, NONE, 300, 1.0, 0.0, 0.0, ONE));
            assert!(!gly_batch_text(b, GlyVec2::default(), 4, 10.0, ONE, c"x".as_ptr()));
            assert!(!gly_batch_text(b, GlyVec2::default(), 0, 10.0, ONE, null()));
            assert!(!gly_batch_append(b, b));
            assert!((*b).vertices.is_empty() && (*b).glyphs.is_empty());
            // A right angle onto the tube's own side axis, and bytes the atlas lacks.
            let bent = [ring(5.0, 0.0), ring(5.0, 1.0), ring(6.0, 1.0), ring(7.0, 1.0)];
            assert!(gly_batch_tube(b, bent.as_ptr(), 4, ONE, 1));
            assert!(gly_batch_mesh(b, v.as_ptr(), 3, [0u32, 1, 2].as_ptr(), 3));
            assert!(gly_batch_text(b, GlyVec2::default(), 0, 10.0, ONE, c"a\n\xffb".as_ptr()));
            assert_eq!((*b).glyphs.len(), 4);
            assert!(gly_text_width(0, 10.0, c"\t".as_ptr()) > 0.0);
            assert!(!gly_set_font(9, [0u8; 4].as_ptr(), 4) && !gly_set_font(0, std::ptr::null(), 4));
            assert!(!gly_set_font(0, [0u8; 4].as_ptr(), 4) && !gly_set_font(0, std::ptr::null(), 0));
            assert!((*b).vertices.iter().all(|v| v.pos.is_finite() && v.normal.is_finite()));
            assert!(loadable(&*b).is_ok());
            assert!(gly_batch_glyph(b, GlyVec3 { x: -1.0, ..NONE }, 65, 1.0, 0.0, 0.0, ONE));
            assert!(loadable(&*b).is_err());
            gly_batch_free(b);
            // Twice, and a batch that is not ours to free.
            gly_batch_free(b);
            let mut borrowed = Batch::default();
            gly_batch_free(&mut borrowed);
            gly_batch_free(null_mut());
        }
    }

    #[test]
    fn bad_physics_is_refused_and_extremes_do_not_crash() {
        unsafe {
            assert!(gly_physics_new(NAN).is_null());
            let p = gly_physics_new(GlyVec3 { z: -LIMIT, ..NONE });
            let good = gly_body_def_default();
            for bad in [
                GlyBodyDef { kind: 3, ..good },
                GlyBodyDef { shape: 3, ..good },
                GlyBodyDef { size: NONE, ..good },
                GlyBodyDef { position: NAN, ..good },
                GlyBodyDef { rotation: GlyQuat::default(), ..good },
                GlyBodyDef { density: -1.0, ..good },
            ] {
                assert_eq!(gly_body_add(p, &bad), GLY_NO_BODY);
            }
            assert_eq!(gly_body_add(null_mut(), &good), GLY_NO_BODY);
            assert_eq!(gly_body_add(p, null()), GLY_NO_BODY);
            let empty = gly_batch_new();
            assert_eq!(gly_body_add_mesh(p, empty), GLY_NO_BODY);
            gly_batch_free(empty);

            let ball = gly_body_add(p, &good);
            assert!(!gly_body_move(p, ball, ONE) && !gly_character_move(p, ball, ONE, 0.1, null_mut()));
            assert!(!gly_body_remove(p, GLY_NO_BODY) && !gly_body_impulse(p, 12345, ONE));
            assert!(!gly_body_set_velocity(p, ball, NAN) && !gly_physics_step(p, f32::NAN));
            assert!(!gly_body_transform(p, ball, null_mut(), null_mut()));
            let mut hit = GlyHit { body: 0, distance: 0.0, normal: NONE };
            assert!(!gly_ray_cast(p, NONE, NONE, 1.0, &mut hit));
            assert!(!gly_ray_cast(p, NONE, UP, 1.0, null_mut()));

            // The largest of everything allowed, piled up and stepped.
            let huge = GlyVec3 { x: 1e4, y: 1e4, z: 1e4 };
            let tiny = GlyVec3 { x: 0.001, y: 0.001, z: 0.001 };
            for (kind, shape, size, density) in
                [(1, 1, huge, LIMIT), (1, 0, tiny, 0.0), (1, 2, tiny, 0.001), (2, 2, huge, LIMIT), (0, 1, huge, 0.0)]
            {
                let id = gly_body_add(p, &GlyBodyDef { kind, shape, size, density, ..good });
                gly_body_impulse(p, id, GlyVec3 { x: LIMIT, ..NONE });
                if kind == GlyBody::Kinematic as u32 {
                    gly_character_move(p, id, huge, 0.0, null_mut());
                    gly_character_move(p, id, huge, f32::MIN_POSITIVE, null_mut());
                }
            }
            for _ in 0..120 {
                assert!(gly_physics_step(p, 0.05));
            }
            let mut contact = GlyContact { a: 0, b: 0, started: false };
            while gly_next_contact(p, &mut contact) {}
            gly_physics_free(p);
            gly_physics_free(null_mut());
        }
    }

    #[test]
    fn bad_cloth_is_refused() {
        unsafe {
            let p = gly_physics_new(NONE);
            let good = gly_cloth_def_default();
            let x = |x| GlyVec3 { x, ..NONE };
            for bad in [
                GlyClothDef { corner: NAN, ..good },
                GlyClothDef { across: NAN, ..good },
                GlyClothDef { across: NONE, ..good },
                GlyClothDef { across: x(101.0), ..good },
                GlyClothDef { across: x(0.29), ..good },
                GlyClothDef { down: x(1.0), ..good },
                GlyClothDef { cols: 1, ..good },
                GlyClothDef { rows: 33, ..good },
                GlyClothDef { weight: 0.009, ..good },
                GlyClothDef { weight: f32::NAN, ..good },
                GlyClothDef { stiffness: 61.0, ..good },
                GlyClothDef { friction: -1.0, ..good },
            ] {
                assert_eq!(gly_cloth_add(p, &bad), GLY_NO_BODY);
            }
            assert_eq!(gly_cloth_add(null_mut(), &good), GLY_NO_BODY);
            assert_eq!(gly_cloth_add(p, null()), GLY_NO_BODY);
            assert!(!gly_physics_wind(p, x(51.0)) && !gly_physics_wind(p, NAN) && !gly_physics_wind(null_mut(), ONE));

            let ball = gly_body_add(p, &gly_body_def_default());
            let cloth = gly_cloth_add(p, &good);
            let batch = gly_batch_new();
            let mut at = NONE;
            // A body passed as cloth, a point outside, and a stale id.
            for (id, col) in [(ball, 0), (cloth, 16), (GLY_NO_BODY, 0)] {
                assert!(!gly_cloth_hold(p, id, col, 0, GLY_NO_BODY) && !gly_cloth_release(p, id, col, 0));
                assert!(!gly_cloth_move_hold(p, id, col, 0, ONE) && !gly_cloth_point(p, id, col, 0, &mut at));
            }
            assert!(!gly_cloth_hold(p, cloth, 0, 0, 12345) && !gly_cloth_hold(p, cloth, 0, 0, cloth));
            assert!(!gly_cloth_draw(p, ball, batch, ONE, 4) && !gly_cloth_draw(p, cloth, batch, ONE, 8));
            assert!(!gly_cloth_draw(p, cloth, batch, NAN, 4) && !gly_cloth_draw(p, cloth, null_mut(), ONE, 4));
            assert!((*batch).vertices.is_empty() && !gly_cloth_point(p, cloth, 0, 0, null_mut()));
            assert!(gly_cloth_hold(p, cloth, 0, 0, ball) && !gly_cloth_move_hold(p, cloth, 0, 0, ONE));
            assert!(gly_cloth_hold(p, cloth, 0, 0, GLY_NO_BODY) && !gly_cloth_move_hold(p, cloth, 0, 0, NAN));
            assert!(!gly_body_set_velocity(p, cloth, ONE) && !gly_body_move(p, cloth, ONE));
            assert!(!gly_character_move(p, cloth, ONE, 0.1, null_mut()));
            assert!(gly_cloth_draw(p, cloth, batch, ONE, 4) && gly_body_remove(p, cloth));
            assert!(!gly_cloth_draw(p, cloth, batch, ONE, 4) && !gly_cloth_point(p, cloth, 0, 0, &mut at));
            gly_batch_free(batch);
            gly_physics_free(p);
        }
    }

    #[test]
    fn cloth_at_the_limits_stays_finite() {
        unsafe {
            let p = gly_physics_new(GlyVec3 { z: -9.81, ..NONE });
            let good = gly_cloth_def_default();
            let edge = |x: f32, y: f32| GlyVec3 { x, y, z: 0.0 };
            // Smallest and largest of what is allowed, small enough in points that a test can step them.
            let defs = [
                GlyClothDef { across: edge(0.1, 0.0), down: edge(0.0, 0.1), cols: 6, rows: 6, weight: 0.01, ..good },
                GlyClothDef {
                    across: edge(100.0, 0.0),
                    down: edge(0.0, 100.0),
                    cols: 6,
                    rows: 6,
                    weight: 1000.0,
                    ..good
                },
                GlyClothDef { cols: 8, rows: 8, weight: 0.01, stiffness: 60.0, ..good },
                GlyClothDef { cols: 8, rows: 8, stiffness: 0.0, friction: LIMIT, ..good },
                GlyClothDef { across: edge(1.0, 0.0), down: edge(1.0, 0.02), cols: 2, rows: 2, ..good },
            ];
            let ball = gly_body_add(p, &gly_body_def_default());
            let cloths = defs.map(|def| gly_cloth_add(p, &def));
            assert!(cloths.iter().all(|&c| c != GLY_NO_BODY));
            // Held, loose, and tied to a falling body.
            assert!(gly_cloth_hold(p, cloths[0], 0, 0, GLY_NO_BODY) && gly_cloth_hold(p, cloths[2], 0, 0, ball));
            assert!(gly_cloth_hold(p, cloths[1], 0, 0, GLY_NO_BODY) && gly_cloth_hold(p, cloths[3], 7, 0, GLY_NO_BODY));
            for step in 0..600 {
                // As strong as allowed, turning about every half second.
                let way = if step / 30 % 2 == 0 { 28.0 } else { -28.0 };
                assert!(gly_physics_wind(p, GlyVec3 { x: way, y: way, z: way }));
                assert!(gly_physics_step(p, 1.0 / 60.0));
            }
            // A hold dragged as far as a number goes must not break the world either.
            assert!(gly_cloth_move_hold(p, cloths[0], 0, 0, edge(LIMIT, -LIMIT)));
            for _ in 0..60 {
                assert!(gly_physics_step(p, 1.0 / 60.0));
            }
            for (&cloth, def) in cloths.iter().zip(&defs) {
                for i in 0..def.cols * def.rows {
                    let mut at = NONE;
                    assert!(gly_cloth_point(p, cloth, i % def.cols, i / def.cols, &mut at));
                    assert!(at.x.is_finite() && at.y.is_finite() && at.z.is_finite(), "{:?}", (cloth, i));
                }
            }
            gly_physics_free(p);
        }
    }

    #[test]
    fn nothing_without_an_app_crashes() {
        unsafe {
            assert!(!gly_run(null(), None, null_mut()));
            let config = GlyConfig { title: null(), width: 0, height: 1, fullscreen: false, resizable: true };
            assert!(!gly_run(&config, None, null_mut()));
            assert!(!gly_quit(null_mut()) && !gly_key_down(null_mut(), 32) && gly_layer(null_mut(), 0).is_null());
            assert!(!gly_play(null_mut(), null(), 1.0, 0.0) && !gly_volume(null_mut(), 1.0));
            assert!(!gly_load_world(null_mut(), null(), 1));
            assert!(gly_sound_new(null(), 4).is_null() && gly_sound_new([f32::NAN].as_ptr(), 1).is_null());
            gly_sound_free(null_mut());
        }
        let header = include_str!("../include/glyphlight.h");
        assert!(header.contains("#define GLY_NO_BODY UINT64_MAX") && GLY_NO_BODY == u64::MAX);
        assert!(header.contains(&format!("#define GLY_SAMPLE_RATE {}\n", crate::audio::RATE)));
        let good = gly_look_default();
        assert!(look(&good).is_ok() && look(&GlyLook { fog: -1.0, ..good }).is_err());
        assert!(grain(0.7).is_ok() && grain(0.1).is_err() && grain(f32::NAN).is_err());
        assert!(wash(1.0).is_ok() && wash(1.1).is_err() && wash(f32::NAN).is_err());
        assert!(stroke(0.5).is_ok() && stroke(0.1).is_err() && stroke(f32::NAN).is_err());
        assert!(parted(5.0, -3.0, 4.0, 0.0).is_ok() && parted(0.0, 0.0, 0.0, -1.0).is_err());
        assert!(parted(f32::NAN, 0.0, 0.0, 1.0).is_err() && parted(0.0, 0.0, f32::INFINITY, 1.0).is_err());
        assert!(angle(-3.9).is_ok() && angle(f32::INFINITY).is_err());
        assert!(shown_share(0.0).is_ok() && shown_share(1.1).is_err() && shown_share(f32::NAN).is_err());
    }
}
