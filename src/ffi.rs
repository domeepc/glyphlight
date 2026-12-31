//! The C interface, and the only file with `unsafe extern`. `include/glyphlight.h` is generated from it.
//!
//! The Rust API under it trusts its caller, so everything is checked here. Refused input costs one line on stderr
//! and the failure value. An `App` is only ever reached field by field through its pointer: `run` still holds it, and
//! the layer pointers handed out must stay good.

// What a caller must hold to is the same everywhere, and said once in `docs/C_API.md`.
#![allow(clippy::missing_safety_doc)]

use crate::app::{self, App, Config, Cursor, CursorGlyph};
use crate::audio::Audio;
use crate::camera::Camera;
use crate::film::Flight;
use crate::gamepad::PadState;
use crate::hair::{self, Beard, Coat, Cut, Fur, Hair, Kind, Tie, Zone};
use crate::human::{self, Detail, Garment, Grip, Human, Side, Wear};
use crate::mesh::{Batch, FINE, Material, Vertex};
use crate::net::{self, Inputs, Net, Track};
use crate::particles::{self, Emitter, Meets};
use crate::path::{Cell, Grid, Route};
use crate::physics::{Body, BodyId, BodyKind, Cloth, Goal, Joint, JointId, JointKind, Motor, Physics, Shape};
use crate::plants::Plant;
use crate::profile::STAGES;
use crate::reload::Watch;
use crate::renderer::{
    Figures, GRAIN, Heights, LAMP_REACH, Lamp, Look, Open, Piece, Puddles, STROKE, Scene, Shade, Sky, Slice, Weather,
};
use crate::rig::{Place, Pose, Rig, Transform};
use crate::save::{self, Saves};
use crate::text::{self, Face};
use crate::ui::{Controls, Part, Style, Ui};
use glam::{Affine3A, Quat, Vec2, Vec3, Vec4, ivec2, vec2, vec3};
use miniquad::MouseButton;
use std::collections::BTreeSet;
use std::ffi::{CStr, c_char, c_void};
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};

/// What `gly_body_add` and `gly_body_add_mesh` give when they fail. The header defines it by hand.
pub const GLY_NO_BODY: u64 = u64::MAX;
/// What `gly_joint_add` gives when it fails. The header defines it by hand.
pub const GLY_NO_JOINT: u64 = u64::MAX;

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

/// The kinds of `GlyJoint`.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyJointKind {
    /// Not at all.
    Fixed,
    /// Turn any way about the point.
    Ball,
    /// Turn about the axis through the point: doors, wheels.
    Hinge,
    /// Slide along the axis without turning: lifts, drawers.
    Slider,
}

/// The kinds of `gly_emitter_preset`, and what of `size` each reads.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyEmitterKind {
    /// Flames that light what is round them. `x` is the radius of the hearth.
    Fire,
    /// Smoke that throws a soft shadow. `x` is the radius of the opening.
    Smoke,
    /// Sparks that fall and hop. `x` is the radius they start in.
    Sparks,
    /// Motes in the air. Half the size of the room.
    Dust,
    /// Leaves that fall and lie. Half the size of the crown.
    Leaves,
}

/// The shapes of `GlyEmitterDef`, and what of `extent` each reads.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyEmitterShape {
    Point,
    /// `x` is the radius.
    Round,
    /// Half its size.
    Room,
    /// The way from `position` to its other end.
    Line,
}

/// What becomes of a particle that meets something.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyMeets {
    Nothing,
    Dies,
    Lies,
    /// It keeps the share `bounce` of its speed.
    Bounces,
}

/// How `gly_net_send` sends.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlySend {
    /// May be lost and arrive out of order, up to 1200 bytes: for what the next one replaces.
    Once,
    /// Arrives, and in the order sent, up to a megabyte (1048576 bytes).
    Surely,
}

/// The kinds of `GlyNetEvent`.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyNetKind {
    /// To a host: `peer` came in, and `bytes` is its greeting. To a guest: the host let it in.
    Joined,
    /// `peer` is gone, `why` says how. For a guest it is the end: free the net and join anew.
    Left,
    /// `peer` sent `bytes`.
    Message,
}

/// Why a peer is gone.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyNetWhy {
    /// It left, or the host put this guest out or closed the game.
    Closed,
    /// Nothing was heard of it for ten seconds.
    Silent,
    /// The host never answered: a wrong address, key or version, or no way through its router.
    NoAnswer,
    /// The host has all the guests it takes.
    Full,
    /// It sent what is no part of the protocol, or too much is waiting for it.
    Broken,
}

/// What `gly_saves_read` found.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlySaveRead {
    /// Bad input, or neither the save nor its backup can be used.
    Refused,
    /// The slot was never written.
    None,
    /// The newest save.
    Newest,
    /// The backup, one save older: the newest could not be used.
    Backup,
}

/// What `gly_grid_find` found.
#[repr(u32)]
pub enum GlyRoute {
    /// Bad input: nothing was written.
    Refused,
    Found,
    /// There is none: proof.
    NoWay,
    /// The limit was reached: there may still be one.
    GaveUp,
}

/// Largest magnitude of any number taken in.
const LIMIT: f32 = 1e6;
/// Most elements of any array taken in.
const MOST: usize = 1 << 26;
/// How far along x and y a world may reach. The moon's map starts at the origin, and grows with the world.
const WORLD: f32 = 1024.0;
/// How far from the origin a chunk that is added may lie: a window of light follows the camera there.
const FAR_WORLD: f32 = 5000.0;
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

/// The ground of one cell of a `GlyGrid`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyCell {
    pub height: f32,
    /// 0 to 255. 0: not walkable. 1: the cheapest ground. 9: nine times as dear.
    pub cost: u32,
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

/// Where a bone is in its parent: scaled, then turned, then moved.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GlyTransform {
    pub position: GlyVec3,
    pub rotation: GlyQuat,
    pub scale: GlyVec3,
}

/// Where a figure stands: `yaw` radians about the vertical, `scale` 0.001 to 1000.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GlyPlace {
    pub position: GlyVec3,
    pub yaw: f32,
    pub scale: f32,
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

/// The great light of the sky, sun or moon. `moonlight` in `GlyScene` is its strength. The usual is `toward`
/// (-0.76, 0.08, 0.64), `direct` and `open` 1, `face` 1 and `clouds` 0.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlySky {
    /// The way to the light, in the world. Held well above the ground.
    pub toward: GlyVec3,
    /// Multiplies what comes straight from it, which shadows take away.
    pub direct: GlyVec3,
    /// Multiplies what comes from all round, which shadows keep.
    pub open: GlyVec3,
    /// How much of its round image shows in water, 0 to 1.
    pub face: f32,
    /// Shadows of clouds drifting over the land, 0 to 1.
    pub clouds: f32,
}

/// All zero is a still, dry night.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyWeather {
    /// How much is falling, 0 to 1.
    pub rain: f32,
    pub snow: f32,
    /// How wet what lies under the sky is, 0 to 1.
    pub wet: f32,
    /// How far snow lies on it, 0 to 1.
    pub white: f32,
    /// The way the wind blows over the ground, its length the strength, at most 2.
    pub wind: GlyVec2,
}

/// What lies on the ground somewhere, for `gly_underfoot`. All but `open` are 0 to 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyUnderfoot {
    /// 1 under the open sky, else 0, and then all the rest is 0 too.
    pub open: u32,
    /// How much rain and snow is falling here.
    pub rain: f32,
    pub snow: f32,
    /// How wet the ground is.
    pub wet: f32,
    /// How deep in a puddle this is: from 0.2 on a step splashes.
    pub puddle: f32,
    /// How far snow covers it.
    pub white: f32,
}

/// Someone for `gly_human_new`. Start from `gly_human_default`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyHuman {
    /// 0.8 to 2.4, which sets the proportions too: a grown man is 1.8, a child 1.25, a small one 0.9.
    pub height: f32,
    /// How broad, 0.6 to 1.6, 1 usual.
    pub build: f32,
    pub skin: GlyVec3,
    /// 0 for close-ups, with fingers and a face, 1 usual, 2 far off. All have the same bones, so a pose fits each.
    pub detail: u32,
}

/// Something a `GlyHuman` wears. What lies over what goes by the kind.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyGarment {
    /// A `GlyWear`.
    pub kind: u32,
    /// A `GlyMaterial`.
    pub material: u32,
    pub color: GlyVec3,
}

/// A light besides the lantern.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyLamp {
    pub at: GlyVec3,
    /// How far it reaches, 0 to 32. 0 is out.
    pub radius: f32,
    /// What a surface right at it gets, each part 0 to 16: the lantern's is (2.3, 1.38, 0.6).
    pub color: GlyVec3,
}

/// One character of the cursor, see `gly_set_cursor`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyCursorGlyph {
    /// Where its middle lies from the pointer, in window pixels, y up.
    pub offset: GlyVec2,
    /// A character from 32 to 127.
    pub ch: u32,
    /// Height in window pixels, 1 to 256.
    pub size: f32,
    /// Radians anticlockwise.
    pub angle: f32,
    pub color: GlyVec3,
}

/// How the menus look, see `gly_ui_style`. All fields count.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyUiStyle {
    /// Height of a character in pixels where the window's shorter side is 720, 4 to 200. Starts at 22.
    pub size: f32,
    /// The colours, each part 0 to 16. Starts at (0.9, 0.95, 0.85).
    pub text: GlyVec3,
    /// The panel, and the inside of the focused text field. Starts at (0.03, 0.035, 0.05).
    pub back: GlyVec3,
    /// Behind a widget. Starts at (0.09, 0.10, 0.13).
    pub field: GlyVec3,
    /// Behind the focused one. Starts at (0.42, 0.27, 0.08).
    pub focus: GlyVec3,
    /// Text of the focused one, and the caret. Starts at (1.0, 0.9, 0.6).
    pub lit: GlyVec3,
}

/// The gamepad. All zero without one.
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

/// A coat of strands or scales for `gly_coat_new`. Start from `gly_coat_default`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyCoat {
    /// Its `wind` and `time` are not used: `gly_coat_grow` is told both.
    pub fur: GlyFur,
    /// How far the strands of a lock draw together at the tips, 0 to 1.
    pub clump: f32,
    /// 0 is hair, 1 scales, `fur.length` long and `fur.thick` wide.
    pub kind: u32,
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

/// How hair is gathered.
#[repr(u32)]
#[derive(Clone, Copy)]
pub enum GlyTie {
    Loose,
    Tail,
    Bun,
    Braid,
}

/// A haircut, the same for a head of any size. Start from `gly_cut_default` or `gly_cut_named`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyCut {
    /// How far it reaches from the crown, over the head and down, in heights of the head, 0 to 20. Of tied hair, how long
    /// the tail or braid is. 0 is shaved.
    pub length: f32,
    /// How far it comes down the forehead: 0 is combed back, 1 to the eyes.
    pub fringe: f32,
    /// Where it is parted: -1 at one ear, 0 in the middle, 1 at the other. Anything above 1 is no parting: it falls every
    /// way from the crown.
    pub part: f32,
    /// How far it stands off the head, 0 to 1.
    pub volume: f32,
    /// 0 is combed, 1 goes every way.
    pub messy: f32,
    /// 0 is straight, 0.3 wavy, 1 ringlets.
    pub curl: f32,
    /// A `GlyTie`.
    pub tie: u32,
    /// Where it is tied, 0 at the nape to 1 on the crown.
    pub knot: f32,
    /// How many tails, buns or braids, 1 to 12, spread from behind one ear to behind the other.
    pub tails: u32,
    /// How far round to a side they sit: -1 at one ear, 0 behind, 1 at the other.
    pub aside: f32,
    /// 1 if only the upper half is tied, and the rest hangs loose to the same length. Else 0.
    pub half: u32,
    /// How long the sides and the back are, of `length`, 0 to 1. What is shorter than the rest is not tied, and 0 is
    /// shaved.
    pub sides: f32,
    pub back: f32,
    /// How far from the middle the top goes and the sides begin, 0 to 1 at the ears: 0.6 for an undercut, 0.2 for a
    /// crest.
    pub top: f32,
    /// 0 lies along the head, 1 stands straight out of it and holds. Of loose hair.
    pub up: f32,
    /// How far the hairline has gone back from the forehead: 0 not at all, 1 to the crown.
    pub hairline: f32,
}

/// Hair on a face, for a head of any size. Start from `gly_beard_default` or `gly_beard_named`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyBeard {
    /// How long it is at the chin, in heights of the head, 0 to 20. It is shorter towards the ears.
    pub length: f32,
    /// 1 if it grows on the chin, else 0.
    pub chin: u32,
    /// How far it goes up the jaw: 0 not at all, 1 to the hair at the ears.
    pub cheeks: f32,
    /// How long the moustache is to each side, in heights of the head, 0 to 20. 0 is none, and above 0.25 its ends hang.
    pub moustache: f32,
    /// How far it stands off the face, 0 to 1.
    pub volume: f32,
    /// 0 is combed, 1 goes every way.
    pub messy: f32,
    /// 0 is straight, 0.3 wavy, 1 ringlets.
    pub curl: f32,
}

/// Where on an animal the coat is of its own kind, as at the ruff, the belly or the tail.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyZone {
    /// Its middle, on the shape at rest, and how far it reaches, 0.001 to 1000. It gives way to its neighbours little by
    /// little.
    pub centre: GlyVec3,
    pub reach: f32,
    /// The way it is combed there. No length stands on end, 1 leans over halfway, more lies flatter.
    pub lie: GlyVec3,
    /// How long the hair is there, of the fur's length, 0 to 100.
    pub length: f32,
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

/// A joint to be made, between bodies as they now stand. Start from `gly_joint_default`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyJoint {
    pub body: u64,
    /// What `body` is joined to; `GLY_NO_BODY` is the fixed world.
    pub to: u64,
    /// A `GlyJointKind`.
    pub kind: u32,
    /// Where they are joined, in the world.
    pub at: GlyVec3,
    /// A hinge's or a slider's direction in the world, of any length but 0. Not read for the others.
    pub axis: GlyVec3,
    /// 1 to go no further than `low` and `high` from where it is now, 0 for any way. A hinge or a slider only.
    pub limited: u32,
    /// Radians from -pi to pi, or units, `low` not above `high`. Positive is `body` going along the axis, or turning
    /// right-handed about it, as seen from `to`. Not read with `limited` 0.
    pub low: f32,
    pub high: f32,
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

/// A body began or stopped being inside a zone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyVisit {
    pub zone: u64,
    pub body: u64,
    pub entered: bool,
}

/// Sound samples, shared with the mixer while it plays them.
pub struct GlySound(Arc<[f32]>);

/// Called once a frame: read input, fill layers, write the scene. Must not throw or longjmp.
pub type GlyFrameFn = Option<unsafe extern "C" fn(app: *mut App, user: *mut c_void, scene: *mut GlyScene)>;

/// How an emitter's particles begin, move and look. Start from `gly_emitter_preset`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlyEmitterDef {
    pub position: GlyVec3,
    /// A `GlyEmitterShape`.
    pub shape: u32,
    pub extent: GlyVec3,
    /// How many begin each second, up to 100000.
    pub rate: f32,
    /// Shortest and longest life in seconds, 0.01 to 600.
    pub life_min: f32,
    pub life_max: f32,
    /// What they begin with, in units a second, and how far from it any may be.
    pub velocity: GlyVec3,
    pub spread: f32,
    /// Units a second gained each second upwards: below 0 it falls.
    pub lift: f32,
    /// How soon the air takes them along, a second.
    pub drag: f32,
    /// How fast the air whirls about, in units a second.
    pub turbulence: f32,
    /// Radians a second any may turn.
    pub spin: f32,
    /// Height of the character at first and at last.
    pub size_first: f32,
    pub size_last: f32,
    pub color_first: GlyVec3,
    pub color_middle: GlyVec3,
    pub color_last: GlyVec3,
    /// How much of what is behind it hides, 0 to 1.
    pub opacity: f32,
    /// Its characters over its life, or, `mixed`, any one of them for good. Filled up with 0; 16 need no 0.
    pub chars: [c_char; 16],
    pub mixed: bool,
    /// It gives off its own light and has a halo.
    pub glows: bool,
    /// How much light one takes, 0 to 1, for their shadow under `gly_set_shadows`.
    pub thick: f32,
    /// A `GlyMeets`.
    pub meets: u32,
    pub bounce: f32,
    /// How far all of it together shines, 0 to 32, and in what colour: see `gly_emitter_lamp`. 0 is not at all.
    pub light_radius: f32,
    pub light_color: GlyVec3,
    /// No more than this many at a time, 1 to 5000.
    pub most: u32,
}

/// One stage of a frame, as `gly_profile` gives it.
#[repr(C)]
pub struct GlyStage {
    /// NUL-terminated, and there for good.
    pub name: *const c_char,
    /// 0 the main thread, 1 the tracing thread (times are per trace), 2 the graphics card.
    pub part: u32,
    /// Smoothed milliseconds, -1 while never measured.
    pub ms: f32,
}

/// What one switch of the look costs in milliseconds, as `gly_costs` gives it.
#[repr(C)]
pub struct GlyCost {
    /// NUL-terminated, and there for good.
    pub name: *const c_char,
    /// The main thread's work, without the game and the wait for the light.
    pub main: f32,
    pub trace: f32,
    pub gpu: f32,
}

/// What `gly_net_next` tells.
#[repr(C)]
pub struct GlyNetEvent {
    /// A `GlyNetKind`.
    pub kind: u32,
    /// 0 is the host; guests count from 1 in the order they came, and no number is used twice.
    pub peer: u32,
    /// A `GlyNetWhy`, for `GLY_NET_KIND_LEFT` alone.
    pub why: u32,
    /// Good until the next `gly_net_next` or `gly_net_free` with this net. From someone else: check it. NULL when empty.
    pub bytes: *const u8,
    pub len: usize,
}

/// What `gly_saves_read` gives.
#[repr(C)]
pub struct GlySave {
    /// The version it was written with: convert older ones, refuse newer ones.
    pub version: u32,
    /// Good until the next `gly_saves_read` or `gly_saves_free` with this handle. NULL when empty.
    pub bytes: *const u8,
    pub len: usize,
}

/// A slot that has been written, as `gly_saves_list` gives it.
#[repr(C)]
pub struct GlySlot {
    /// NUL-terminated.
    pub name: [c_char; 33],
    /// When it was written, in seconds since 1970.
    pub time: i64,
}

const _: () = assert!(save::LONGEST_SLOT == 32);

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
    pick(&[Stone, Wood, Water, Ground, Cloth, Flesh, Glow, Bone, Paper, Glass, Metal, Ice], m, "no such material")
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

// --- Camera flights ---

/// Reads a camera flight, as the editor saves it, held in `n` bytes. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_flight_load(bytes: *const u8, n: usize) -> *mut Flight {
    tried("gly_flight_load", null_mut(), || {
        let text = std::str::from_utf8(unsafe { slice(bytes, n) }?).map_err(|_| "a flight is text")?;
        Ok(given(Flight::parse(text)?))
    })
}

/// Frees a flight. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_flight_free(flight: *mut Flight) {
    unsafe { freed("gly_flight_free", flight) }
}

/// Seconds from 0 to the last key; -1 on a bad handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_flight_duration(flight: *const Flight) -> f32 {
    tried("gly_flight_duration", -1.0, || Ok(unsafe { live(flight.cast_mut()) }?.duration()))
}

/// Puts `scene`'s camera where the flight is `time` seconds in: sets `camera_target` and `zoom`, and turns the view
/// as `gly_set_turn` does, which stays until set again. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_flight_at(app: *mut App, flight: *const Flight, time: f32, scene: *mut GlyScene) -> bool {
    done("gly_flight_at", || {
        let app = some(app)?;
        let flight = unsafe { live(flight.cast_mut()) }?;
        let scene = unsafe { get_mut(scene) }?;
        sane(&[time])?;
        let camera = flight.at(time, unsafe { (*app).screen });
        let t = camera.target;
        scene.camera_target = GlyVec3 { x: t.x, y: t.y, z: t.z };
        scene.zoom = camera.zoom;
        unsafe { (*app).turn = camera.turn };
        Ok(())
    })
}

/// Opens the flight editor on the file at `path` (UTF-8, copied), a new one if there is none. While it is open the
/// camera is its own, the UI layer is dropped, and the keys, buttons, wheel and gamepad read as untouched. False if
/// one is open already, on a file that is not a flight, which is left alone, and on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_edit_flight(app: *mut App, path: *const c_char) -> bool {
    done("gly_edit_flight", || {
        let app = some(app)?;
        if path.is_null() {
            return Err("null path");
        }
        let path = unsafe { CStr::from_ptr(path) }.to_str().map_err(|_| "the path is not UTF-8")?;
        unsafe { &mut *app }.edit_flight(path).map_err(|why| {
            eprintln!("glyphlight: {why}");
            "the flight was not opened"
        })
    })
}

/// Whether the flight editor is open. False on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_editing(app: *mut App) -> bool {
    tried("gly_editing", false, || {
        let app = some(app)?;
        Ok(unsafe { (*app).editor.is_some() })
    })
}

// --- Drawing ---

fn within_x_y(batch: &Batch, x_y: std::ops::RangeInclusive<f32>, range: Option<Heights>) -> bool {
    let high = |z: f32| z.abs() <= WORLD_HEIGHT || range.is_some_and(|r| (r.low..=r.high).contains(&z));
    let inside = |p: Vec3| x_y.contains(&p.x) && x_y.contains(&p.y) && high(p.z);
    let all = batch.vertices.iter().map(|v| v.pos).chain(batch.glyphs.iter().chain(&batch.water).map(|g| g.pos));
    all.into_iter().all(inside)
}

fn loadable(batch: &Batch, range: Option<Heights>) -> Checked {
    let ok = within_x_y(batch, 0.0..=WORLD, range);
    if ok { Ok(()) } else { Err("a world must lie in x and y 0 to 1024, z -1000 to 1000 or the map's heights") }
}

fn addable(batch: &Batch, range: Option<Heights>) -> Checked {
    let ok = within_x_y(batch, -FAR_WORLD..=FAR_WORLD, range);
    if ok {
        Ok(())
    } else {
        Err("an added chunk must lie in x and y -5000 to 5000, z -1000 to 1000 or the map's heights")
    }
}

/// A chunk as given, checked by `fits`, and copied.
unsafe fn copied(chunk: &GlyChunk, fits: impl Fn(&Batch) -> Checked) -> Checked<(Vec2, Batch)> {
    let batch = unsafe { get(chunk.batch) }?;
    fits(batch)?;
    let centre = two(chunk.centre)?;
    let mut copy = Batch::default();
    copy.append(batch);
    Ok((centre, copy))
}

/// Uploads the static world in place of the last: `n` chunks, each a batch and its centre. All is copied. Slow, as
/// the moonlight is traced here. No chunks at all empties the world. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_load_world(app: *mut App, chunks: *const GlyChunk, n: usize) -> bool {
    done("gly_load_world", || {
        let app = some(app)?;
        let chunks = unsafe { slice(chunks, n) }?;
        let range = unsafe { (*app).renderer.look.heights };
        let fits = |b: &Batch| loadable(b, range);
        let copies = chunks.iter().map(|c| unsafe { copied(c, fits) }).collect::<Checked<Vec<_>>>()?;
        unsafe { (*app).renderer.load_world(&copies) };
        Ok(())
    })
}

/// Adds one chunk to the world while it is played, for a world too large to load at once, and writes to `key` what
/// to remove or fade it by. All is copied. x and y may run from -5000 to 5000. From the first call until the next
/// `gly_load_world` light is traced only round the camera: add chunks well before they come into view. False, and
/// nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_add_chunk(app: *mut App, chunk: *const GlyChunk, key: *mut usize) -> bool {
    done("gly_add_chunk", || {
        let app = some(app)?;
        let key = unsafe { get_mut(key) }?;
        let range = unsafe { (*app).renderer.look.heights };
        let (centre, batch) = unsafe { copied(get(chunk)?, |b| addable(b, range)) }?;
        let piece = Piece::new(centre, batch);
        let piece = if range.is_some() { piece.on_hills() } else { piece };
        *key = unsafe { (*app).renderer.add(piece) };
        Ok(())
    })
}

/// Takes a chunk out of the world, by its key from `gly_add_chunk` or its index in the last `gly_load_world`. A key
/// that holds nothing does nothing; a key may be given out again. False on a null app.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_remove_chunk(app: *mut App, key: usize) -> bool {
    done("gly_remove_chunk", || {
        let app = some(app)?;
        unsafe { (*app).renderer.remove(key) };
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

/// `old` with what `GlyLook` holds: the rest have setters of their own, and keep what those set.
fn look(l: &GlyLook, old: Look) -> Checked<Look> {
    let amount = |v: f32| within(v, 0.0, LIMIT, "strengths and tints must be 0 or more");
    let tint = |v: GlyVec3| Ok::<_, &str>(vec3(amount(v.x)?, amount(v.y)?, amount(v.z)?));
    Ok(Look {
        bloom: amount(l.bloom)?,
        fog: amount(l.fog)?,
        antialias: l.antialias,
        boughs: l.boughs,
        lamp_tint: tint(l.lamp_tint)?,
        sky_tint: tint(l.sky_tint)?,
        ..old
    })
}

/// Sets how frames look from now on. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_look(app: *mut App, settings: *const GlyLook) -> bool {
    done("gly_set_look", || {
        let app = some(app)?;
        let new = look(unsafe { get(settings) }?, unsafe { (*app).renderer.look })?;
        unsafe { (*app).renderer.look = new };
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

fn figures(grain_beside: f32, wash_share: f32, shade: f32) -> Checked<Figures> {
    let shade = within(shade, 0.0, 1.0, "the shade must be from 0 to 1")?;
    Ok(Figures { grain: grain(grain_beside)?, wash: wash(wash_share)?, shade })
}

/// Sets how figures are written and lit from now on, apart from the world: `grain` the size of their characters
/// beside `gly_set_grain`, from 0.5 to 2; `wash` the share of `gly_set_wash` behind them, 0 to 1; `shade` how deep
/// their shade is, 0 to 1. 1, 1 and 0 are usual. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_figures(app: *mut App, grain: f32, wash: f32, shade: f32) -> bool {
    done("gly_set_figures", || {
        let app = some(app)?;
        let figures = figures(grain, wash, shade)?;
        unsafe { (*app).renderer.look.figures = figures };
        Ok(())
    })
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

/// Darkens the finished picture from now on from its edges, for words to stand in. `left`, `bottom`, `right` and `top`
/// are how far in the darkness reaches from each, 0 to 4 as a share of the window, whole over the first half of that
/// and then thinning to nothing; `dark`, 0 to 1, is how dark it is where whole. The UI layer stays as it is. `dark` 0 is
/// none, as at the start. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_shade(app: *mut App, left: f32, bottom: f32, right: f32, top: f32, dark: f32) -> bool {
    done("gly_set_shade", || {
        let app = some(app)?;
        let reach = |v: f32| within(v, 0.0, 4.0, "a reach is 0 to 4 of the window");
        let shade = Shade {
            reach: Vec4::new(reach(left)?, reach(bottom)?, reach(right)?, reach(top)?),
            dark: within(dark, 0.0, 1.0, "dark is 0 to 1")?,
        };
        unsafe { (*app).renderer.look.shade = shade };
        Ok(())
    })
}

fn sky(s: &GlySky) -> Checked<Sky> {
    let toward = |v: f32| within(v, -LIMIT, LIMIT, "the way to the light must be given in numbers");
    let tint = |v: GlyVec3| {
        let part = |c: f32| within(c, 0.0, 16.0, "the light's tints must be from 0 to 16");
        Ok::<_, &str>(vec3(part(v.x)?, part(v.y)?, part(v.z)?))
    };
    let share = |v: f32| within(v, 0.0, 1.0, "the face and the clouds must be from 0 to 1");
    Ok(Sky {
        toward: vec3(toward(s.toward.x)?, toward(s.toward.y)?, toward(s.toward.z)?),
        direct: tint(s.direct)?,
        open: tint(s.open)?,
        face: share(s.face)?,
        clouds: share(s.clouds)?,
    })
}

/// Sets the great light from now on: where it stands and what colour it gives. Its shadows are traced anew as it
/// moves, a little each frame, or all at once after a leap. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_sky(app: *mut App, settings: *const GlySky) -> bool {
    done("gly_set_sky", || {
        let app = some(app)?;
        let new = sky(unsafe { get(settings) }?)?;
        unsafe { (*app).renderer.look.sky = new };
        Ok(())
    })
}

fn weather(w: &GlyWeather) -> Checked<Weather> {
    let share = |v: f32| within(v, 0.0, 1.0, "rain, snow, wet and white must be from 0 to 1");
    let blows = |v: f32| within(v, -2.0, 2.0, "the wind must be from -2 to 2 each way");
    Ok(Weather {
        rain: share(w.rain)?,
        snow: share(w.snow)?,
        wet: share(w.wet)?,
        white: share(w.white)?,
        wind: vec2(blows(w.wind.x)?, blows(w.wind.y)?),
    })
}

/// Sets the weather from now on. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_weather(app: *mut App, settings: *const GlyWeather) -> bool {
    done("gly_set_weather", || {
        let app = some(app)?;
        let new = weather(unsafe { get(settings) }?)?;
        unsafe { (*app).renderer.look.weather = new };
        Ok(())
    })
}

/// Sets the puddles on ground under the open sky from now on: `density`, 0 to 1, is how much of it can hold one, and
/// `filled`, 0 to 1, how full they are, which `gly_settle` then raises and lowers. With `on` false, as at the start,
/// they go by `GlyWeather::wet` alone. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_puddles(app: *mut App, on: bool, density: f32, filled: f32) -> bool {
    done("gly_set_puddles", || {
        let app = some(app)?;
        let share = |v: f32| within(v, 0.0, 1.0, "puddles must be from 0 to 1");
        let new = Puddles { density: share(density)?, filled: share(filled)? };
        unsafe { (*app).renderer.look.puddles = on.then_some(new) };
        Ok(())
    })
}

/// Lets `dt` seconds, 0 to a million, of the weather pass over the ground: rain wets it and fills the puddles of
/// `gly_set_puddles`, snow comes to lie, and once neither falls it dries and melts. Once a frame; more seconds than have
/// passed have it quicker. Writes how full the puddles are now to `filled`, which may be NULL. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_settle(app: *mut App, dt: f32, filled: *mut f32) -> bool {
    done("gly_settle", || {
        let app = some(app)?;
        let dt = within(dt, 0.0, LIMIT, "dt must be 0 to a million")?;
        let look = unsafe { &mut (*app).renderer.look };
        look.settle(dt);
        if let Some(filled) = unsafe { filled.as_mut() } {
            *filled = look.puddles.map_or(0.0, |p| p.filled);
        }
        Ok(())
    })
}

/// Writes what the weather has made of the ground at `at`: whether a step there splashes, or treads in snow. False on
/// bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_underfoot(app: *mut App, at: GlyVec3, out: *mut GlyUnderfoot) -> bool {
    done("gly_underfoot", || {
        let (app, at) = (some(app)?, three(at)?);
        let out = unsafe { get_mut(out) }?;
        let u = unsafe { (*app).renderer.underfoot(at) };
        let (rain, snow, wet) = (u.rain, u.snow, u.wet);
        *out = GlyUnderfoot { open: u.open as u32, rain, snow, wet, puddle: u.puddle, white: u.white };
        Ok(())
    })
}

/// Turns on bounced light in large spaces from now on: a closed hall or cave is dark away from its lamps and
/// openings, and the great light bounces off what it falls on. Off at the start. False, and nothing changed, on bad
/// input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_deep(app: *mut App, on: bool) -> bool {
    done("gly_set_deep", || {
        let app = some(app)?;
        unsafe { (*app).renderer.look.deep = on };
        Ok(())
    })
}

fn glow_light(strength: f32) -> Checked<f32> {
    within(strength, 0.0, 8.0, "the glow light must be from 0 to 8")
}

/// Sets how strongly what glows lights what is round it: every surface of `GLY_MATERIAL_GLOW` that is not black, 1
/// usual, at most 8, 0 none. False, and nothing changed, if the number is out of range.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_glow_light(app: *mut App, strength: f32) -> bool {
    done("gly_set_glow_light", || {
        let app = some(app)?;
        let strength = glow_light(strength)?;
        unsafe { (*app).renderer.look.glow_light = strength };
        Ok(())
    })
}

fn heights(low: f32, high: f32) -> Checked<Heights> {
    let near = |v: f32| within(v, -LIMIT, LIMIT, "the map's heights must be given in numbers");
    let (low, high) = (near(low)?, near(high)?);
    Heights { low, high }.held().ok_or("the lowest point of the map must lie below the highest")
}

/// Says that the game's map lies between the heights `low` and `high`, wherever they are: all of it is then lit,
/// shaded and drawn right, its ground is what is of `GLY_MATERIAL_GROUND` instead of the plane at height 0, and the
/// great light's map follows the camera. Set it before the world is loaded or added. Water stays at
/// `GLY_WATER_LEVEL`. Chunks may then reach past z -1000 to 1000 as far as the range does. False, and nothing
/// changed, unless both are finite numbers within a million and `low` is below `high`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_heights(app: *mut App, low: f32, high: f32) -> bool {
    done("gly_set_heights", || {
        let app = some(app)?;
        let range = heights(low, high)?;
        unsafe { (*app).renderer.look.heights = Some(range) };
        Ok(())
    })
}

fn shafts(strength: f32) -> Checked<f32> {
    within(strength, 0.0, 4.0, "the shafts must be from 0 to 4")
}

/// Has figures stand in the way of the light of what glows from now on (see `gly_set_glow_light`): those of the layers
/// that throw shadows, but for their `GLY_MATERIAL_GLOW` surfaces. Off at the start. False, and nothing changed, on bad
/// input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_glow_shadows(app: *mut App, on: bool) -> bool {
    done("gly_set_glow_shadows", || {
        let app = some(app)?;
        unsafe { (*app).renderer.look.glow_shadows = on };
        Ok(())
    })
}

/// Sets how strongly the great light is seen in the dust where it comes in, and lamps glow in the air, from now on:
/// 0 is none, as at the start, 1 usual, at most 4. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_shafts(app: *mut App, strength: f32) -> bool {
    done("gly_set_shafts", || {
        let app = some(app)?;
        let strength = shafts(strength)?;
        unsafe { (*app).renderer.look.shafts = strength };
        Ok(())
    })
}

fn opening(x: f32, y: f32, radius: f32, height: f32, amount: f32) -> Checked<Open> {
    let place = |v: f32| within(v, -LIMIT, LIMIT, "the opening must be given in numbers");
    let size = |v: f32| within(v, 0.0, 1000.0, "the radius and the height must be from 0 to 1000");
    Ok(Open {
        at: vec2(place(x)?, place(y)?),
        radius: size(radius)?,
        height: size(height)?,
        amount: within(amount, 0.0, 1.0, "the amount must be from 0 to 1")?,
    })
}

/// Looks into a hall or under rock from now on: what stands above `height` over the ground within `radius` of
/// (`x`, `y`) dissolves, by `amount` from 0 (none, as at the start) to 1. It still casts its shadow and stops the
/// rain. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_open(app: *mut App, x: f32, y: f32, radius: f32, height: f32, amount: f32) -> bool {
    done("gly_set_open", || {
        let app = some(app)?;
        let open = opening(x, y, radius, height, amount)?;
        unsafe { (*app).renderer.look.open = open };
        Ok(())
    })
}

fn lamp(l: &GlyLamp) -> Checked<Lamp> {
    let part = |c: f32| within(c, 0.0, 16.0, "a lamp's colour must be from 0 to 16");
    Ok(Lamp {
        at: three(l.at)?,
        radius: within(l.radius, 0.0, LAMP_REACH, "a lamp's radius must be from 0 to 32")?,
        color: vec3(part(l.color.x)?, part(l.color.y)?, part(l.color.z)?),
    })
}

/// Sets how many of `gly_set_lamps` are obeyed at once from now on, 6 unless set: those that matter most to the view.
/// Set it at loading: a change drops all the light traced so far. Each takes about 0.6 MB of memory on the graphics
/// card; more than fit in one image are left out, with a line on stderr. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_lamp_limit(app: *mut App, n: u32) -> bool {
    done("gly_set_lamp_limit", || {
        let app = some(app)?;
        unsafe { (*app).renderer.look.lamps = n as usize };
        Ok(())
    })
}

/// Replaces the lights besides the lantern with these `n`; 0 puts them all out. Those that matter most to the view are
/// obeyed, as many as `gly_set_lamp_limit` says. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_lamps(app: *mut App, lamps: *const GlyLamp, n: usize) -> bool {
    done("gly_set_lamps", || {
        let app = some(app)?;
        let new = unsafe { slice(lamps, n) }?.iter().map(lamp).collect::<Checked<Vec<_>>>()?;
        unsafe { (*app).renderer.lamps = new };
        Ok(())
    })
}

/// Has plants answer the wind of `gly_set_weather` from now on: loose glyphs that bend lean the way it blows, gusts run
/// through them, they spring back, and whoever walks treads them down. Off at the start. False, and nothing changed, on
/// bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_plants(app: *mut App, on: bool) -> bool {
    done("gly_set_plants", || {
        let app = some(app)?;
        unsafe { (*app).renderer.look.plants = on };
        Ok(())
    })
}

/// Has shadows answer the light from now on: soft where what throws them is far off, sharp at its foot, thrown by the
/// still layer and by smoke too, with corners and what a figure stands on darker. Pure black in the layers of figures,
/// the painted shadow, is then left out. Off at the start. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_shadows(app: *mut App, on: bool) -> bool {
    done("gly_set_shadows", || {
        let app = some(app)?;
        unsafe { (*app).renderer.look.shadows = on };
        Ok(())
    })
}

/// Writes up to `n` of `all` to `out` and gives how many there are.
unsafe fn list<T>(out: *mut T, n: usize, all: impl ExactSizeIterator<Item = T>) -> Checked<usize> {
    let count = all.len();
    if n > 0 && out.is_null() {
        return Err("no room to write to");
    }
    for (i, item) in all.take(n).enumerate() {
        unsafe { out.add(i).write(item) };
    }
    Ok(count)
}

/// Shows where each frame's time goes over the picture, and times the graphics card, from now on. Off at the start.
/// False on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_profile(app: *mut App, on: bool) -> bool {
    done("gly_set_profile", || {
        let app = some(app)?;
        unsafe { (*app).renderer.profile.on = on };
        Ok(())
    })
}

/// Writes up to `n` stages to `out` and gives how many there are: call with 0 to ask. 0 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_profile(app: *mut App, out: *mut GlyStage, n: usize) -> usize {
    tried("gly_profile", 0, || {
        let app = some(app)?;
        let profile = unsafe { &(*app).renderer.profile };
        let all = STAGES.iter().map(|&(stage, name, part)| GlyStage {
            name: name.as_ptr(),
            part: part as u32,
            ms: profile.get(stage).unwrap_or(-1.0),
        });
        unsafe { list(out, n, all) }
    })
}

/// Measures what each switch of the look now on costs: each is off for a while in turn, 90 frames a phase, twice as
/// many phases as switches and one. False on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_compare(app: *mut App) -> bool {
    done("gly_compare", || {
        let app = some(app)?;
        unsafe { (*app).renderer.profile.compare() };
        Ok(())
    })
}

/// Writes up to `n` findings of the last `gly_compare` to `out` and gives how many there are, 0 until it is done. 0 on
/// bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_costs(app: *mut App, out: *mut GlyCost, n: usize) -> usize {
    tried("gly_costs", 0, || {
        let app = some(app)?;
        let costs = unsafe { (*app).renderer.profile.costs() };
        let all = costs.iter().map(|c| GlyCost { name: c.name.as_ptr(), main: c.main, trace: c.trace, gpu: c.gpu });
        unsafe { list(out, n, all) }
    })
}

/// Where the feet of the `n` figures besides the player are, until it is called again: with `gly_set_plants` on they
/// tread down what they stand on. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_walkers(app: *mut App, feet: *const GlyVec3, n: usize) -> bool {
    done("gly_set_walkers", || {
        let app = some(app)?;
        let new = unsafe { slice(feet, n) }?.iter().map(|&v| three(v)).collect::<Checked<Vec<_>>>()?;
        unsafe { (*app).renderer.walkers = new };
        Ok(())
    })
}

fn force(strength: f32) -> Checked<f32> {
    within(strength, 0.0, 1.0, "a step's strength must be from 0 to 1")
}

/// Rings spread from `at`, as from a step, wherever there is open water or a puddle of `wet`; on dry land nothing is
/// seen. From a `strength` of 0.3 drops jump up too, 1 is the most. Call it for each footfall. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ripple(app: *mut App, at: GlyVec3, strength: f32) -> bool {
    done("gly_ripple", || {
        let app = some(app)?;
        let (at, strength) = (three(at)?, force(strength)?);
        unsafe { (*app).renderer.ripple(at, strength) };
        Ok(())
    })
}

fn cursor_glyph(g: &GlyCursorGlyph) -> Checked<CursorGlyph> {
    let near = |v: f32| within(v, -LIMIT, LIMIT, "the cursor must be given in numbers");
    Ok(CursorGlyph {
        offset: vec2(near(g.offset.x)?, near(g.offset.y)?),
        ch: character(g.ch)?,
        size: within(g.size, 1.0, 256.0, "a cursor glyph's size must be from 1 to 256")?,
        angle: near(g.angle)?,
        color: three(g.color)?,
    })
}

/// Draws a pointer of these `n` characters, at most 64, over everything from now on, in place of the system's; 0
/// gives the system's back. False, and nothing changed, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_set_cursor(app: *mut App, glyphs: *const GlyCursorGlyph, n: usize) -> bool {
    done("gly_set_cursor", || {
        let app = some(app)?;
        if n > Cursor::MOST {
            return Err("a cursor has at most 64 glyphs");
        }
        let new = unsafe { slice(glyphs, n) }?.iter().map(cursor_glyph).collect::<Checked<Vec<_>>>()?;
        unsafe { (*app).cursor = (!new.is_empty()).then_some(Cursor { glyphs: new }) };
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

/// How much of a chunk, by its index in the last `gly_load_world` or its key from `gly_add_chunk`, is drawn: 1 all of
/// it (as loaded), 0 none. Light is still traced from the whole world. A key that holds nothing does nothing. False,
/// and nothing changed, on bad input.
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

// --- UI ---

/// A widget's label, copied. Unlike `words` it goes by characters, so that one not in the atlas is one `?`.
unsafe fn label(p: *const c_char) -> Checked<String> {
    if p.is_null() {
        return Err("null text");
    }
    Ok(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}

/// The app's `Ui`, reached through the pointer alone.
unsafe fn ui_of<'a>(app: *mut App) -> Checked<&'a mut Ui> {
    let app = some(app)?;
    Ok(unsafe { &mut (*app).ui })
}

/// Takes the frame's input for the menus. Call this and `gly_ui_end` once every frame, also with no menu open.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_begin(app: *mut App) -> bool {
    done("gly_ui_begin", || {
        let app = some(app)?;
        unsafe {
            let given = Controls {
                frame: (*app).frame,
                dt: (*app).dt,
                screen: (*app).screen,
                mouse: (*app).mouse,
                wheel: (*app).wheel.y,
                clicked: (*app).buttons.pressed.contains(&MouseButton::Left),
                held: (*app).buttons.held.contains(&MouseButton::Left),
                pad: (*app).pad,
                strokes: &(*app).strokes,
            };
            (*app).ui.start(&given);
        }
        Ok(())
    })
}

/// Draws what was made since `gly_ui_begin` into `GLY_LAYER_UI`. False without a begin, or with a panel not ended.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_end(app: *mut App) -> bool {
    done("gly_ui_end", || {
        let app = some(app)?;
        unsafe { (*app).ui.finish(&mut (*app).layers.ui) }
    })
}

/// Sets how the menus look from the next widget on.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_style(app: *mut App, style: *const GlyUiStyle) -> bool {
    done("gly_ui_style", || {
        let ui = unsafe { ui_of(app) }?;
        let style = *unsafe { get(style) }?;
        let color = |c: GlyVec3| -> Checked<Vec3> {
            for part in [c.x, c.y, c.z] {
                within(part, 0.0, 16.0, "a colour outside 0 to 16")?;
            }
            Ok(vec3(c.x, c.y, c.z))
        };
        ui.style = Style {
            size: within(style.size, 4.0, 200.0, "a size outside 4 to 200")?,
            text: color(style.text)?,
            back: color(style.back)?,
            field: color(style.field)?,
            focus: color(style.focus)?,
            lit: color(style.lit)?,
        };
        Ok(())
    })
}

/// Opens a box of widgets `columns` characters wide (1 to 200). `place` is 0 to 1 of the window, y up.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_panel(app: *mut App, place: GlyVec2, columns: usize) -> bool {
    done("gly_ui_panel", || {
        let ui = unsafe { ui_of(app) }?;
        for part in [place.x, place.y] {
            within(part, 0.0, 1.0, "a place outside 0 to 1")?;
        }
        if !(1..=200).contains(&columns) {
            return Err("columns outside 1 to 200");
        }
        ui.open_panel(vec2(place.x, place.y), columns)
    })
}

/// Closes the panel of `gly_ui_panel`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_panel_end(app: *mut App) -> bool {
    done("gly_ui_panel_end", || unsafe { ui_of(app) }?.close(Part::Panel))
}

/// The widgets up to `gly_ui_row_end` stand side by side, `cells` of them (1 to 64) sharing the width.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_row(app: *mut App, cells: usize) -> bool {
    done("gly_ui_row", || {
        let ui = unsafe { ui_of(app) }?;
        if !(1..=64).contains(&cells) {
            return Err("cells outside 1 to 64");
        }
        ui.open(Part::Row, cells)
    })
}

/// Closes the row of `gly_ui_row`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_row_end(app: *mut App) -> bool {
    done("gly_ui_row_end", || unsafe { ui_of(app) }?.close(Part::Row))
}

/// The widgets up to `gly_ui_column_end` stand one below the other, in one cell of a row.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_column(app: *mut App) -> bool {
    done("gly_ui_column", || unsafe { ui_of(app) }?.open(Part::Column, 1))
}

/// Closes the column of `gly_ui_column`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_column_end(app: *mut App) -> bool {
    done("gly_ui_column_end", || unsafe { ui_of(app) }?.close(Part::Column))
}

/// One line of text. True if it was drawn.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_label(app: *mut App, text: *const c_char) -> bool {
    done("gly_ui_label", || {
        let ui = unsafe { ui_of(app) }?;
        let text = unsafe { label(text) }?;
        if !ui.in_panel() {
            return Err("a widget outside a panel");
        }
        ui.label(&text);
        Ok(())
    })
}

/// True when pressed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_button(app: *mut App, text: *const c_char) -> bool {
    tried("gly_ui_button", false, || {
        let ui = unsafe { ui_of(app) }?;
        Ok(ui.button(&unsafe { label(text) }?))
    })
}

/// True when toggled, and `*on` is the new state.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_checkbox(app: *mut App, text: *const c_char, on: *mut bool) -> bool {
    tried("gly_ui_checkbox", false, || {
        let ui = unsafe { ui_of(app) }?;
        let text = unsafe { label(text) }?;
        Ok(ui.checkbox(&text, unsafe { get_mut(on) }?))
    })
}

/// A value from `low` to `high`, moved in `step`s; a `step` of 0 is smooth. True when changed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_slider(
    app: *mut App,
    text: *const c_char,
    value: *mut f32,
    low: f32,
    high: f32,
    step: f32,
) -> bool {
    tried("gly_ui_slider", false, || {
        let ui = unsafe { ui_of(app) }?;
        let text = unsafe { label(text) }?;
        let value = unsafe { get_mut(value) }?;
        sane(&[*value, low, high, step])?;
        if low >= high {
            return Err("low is not below high");
        }
        if step < 0.0 {
            return Err("a step below 0");
        }
        Ok(ui.slider(&text, value, low..=high, step))
    })
}

/// `rows` (1 to 100) of the `n` items at a time, `*chosen` of them marked. True when the choice moves or an item is
/// pressed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_list(
    app: *mut App,
    text: *const c_char,
    items: *const *const c_char,
    n: usize,
    chosen: *mut usize,
    rows: usize,
) -> bool {
    tried("gly_ui_list", false, || {
        let ui = unsafe { ui_of(app) }?;
        let text = unsafe { label(text) }?;
        let items = unsafe { slice(items, n) }?;
        let items = items.iter().map(|&item| unsafe { label(item) }).collect::<Checked<Vec<_>>>()?;
        let chosen = unsafe { get_mut(chosen) }?;
        if !(1..=100).contains(&rows) {
            return Err("rows outside 1 to 100");
        }
        Ok(ui.list(&text, &items, chosen, rows))
    })
}

/// The body of `gly_ui_text`, apart so that a test needs no `App`.
unsafe fn edit(ui: &mut Ui, text: &str, buffer: *mut c_char, capacity: usize) -> Checked<bool> {
    if buffer.is_null() {
        return Err("null buffer");
    }
    if !(1..=65536).contains(&capacity) {
        return Err("a capacity outside 1 to 65536");
    }
    // Byte by byte: what lies past the NUL may never have been written.
    let n = (0..capacity).find(|&i| unsafe { *buffer.add(i) } == 0).ok_or("no NUL within the capacity")?;
    let bytes = unsafe { std::slice::from_raw_parts(buffer.cast::<u8>(), n) };
    // A lossy copy written back would destroy it.
    let mut typed = std::str::from_utf8(bytes).map_err(|_| "the text is not UTF-8")?.to_owned();
    // Each typed character is one byte.
    let most = capacity - 1 - (n - typed.chars().count());
    let changed = ui.text(text, &mut typed, most);
    if changed && typed.len() < capacity {
        unsafe {
            std::ptr::copy_nonoverlapping(typed.as_ptr(), buffer.cast::<u8>(), typed.len());
            *buffer.add(typed.len()) = 0;
        }
    }
    Ok(changed)
}

/// A line to type in: UTF-8 ending in NUL within `capacity` (1 to 65536) bytes, edited in place. True when changed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_text(app: *mut App, text: *const c_char, buffer: *mut c_char, capacity: usize) -> bool {
    tried("gly_ui_text", false, || {
        let ui = unsafe { ui_of(app) }?;
        unsafe { edit(ui, &label(text)?, buffer, capacity) }
    })
}

/// Escape or the pad's east button, on a frame after one with a panel. True once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_back(app: *mut App) -> bool {
    tried("gly_ui_back", false, || Ok(unsafe { ui_of(app) }?.back()))
}

/// The mouse is over a panel, or its button was pressed on one. As of `gly_ui_begin`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_wants_mouse(app: *mut App) -> bool {
    tried("gly_ui_wants_mouse", false, || Ok(unsafe { ui_of(app) }?.wants_mouse()))
}

/// There were widgets last frame: the keys and the pad are theirs. As of `gly_ui_begin`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ui_wants_keys(app: *mut App) -> bool {
    tried("gly_ui_wants_keys", false, || Ok(unsafe { ui_of(app) }?.wants_keys()))
}

// --- Batches ---

/// A new empty batch, the caller's until `gly_batch_free`.
#[unsafe(no_mangle)]
pub extern "C" fn gly_batch_new() -> *mut Batch {
    given(Batch::default())
}

/// Frees a batch of `gly_batch_new`. NULL does nothing; a layer is refused.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_free(batch: *mut Batch) {
    unsafe { freed("gly_batch_free", batch) }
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

/// `gly_batch_append`, with all but water and coats turned and then moved from where it was modelled: a thing made once, put down anywhere or, with `gly_pose_bone_at`, into a hand. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_put(
    batch: *mut Batch,
    other: *const Batch,
    position: GlyVec3,
    rotation: GlyQuat,
) -> bool {
    done("gly_batch_put", || {
        if std::ptr::eq(batch, other) {
            return Err("a batch cannot be added to itself");
        }
        let at = transform(GlyTransform { position, rotation, scale: out3(Vec3::ONE) })?;
        let other = unsafe { get(other) }?;
        let at = Affine3A::from_rotation_translation(at.turn, at.pos);
        unsafe { get_mut(batch) }?.put(other, at);
        Ok(())
    })
}

/// Begins a figure standing at `at`: what is added to `batch` from here on has characters of its own that go along with
/// it, so that they do not flicker as it moves: its body, hair, coat and what it holds. NULL ends it, as does the next
/// one, or clearing the batch. `gly_pose_draw` does this by itself for the body alone. Only the layer of actors heeds
/// it. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_figure(batch: *mut Batch, at: *const GlyVec3) -> bool {
    done("gly_batch_figure", || {
        let at = unsafe { at.as_ref() }.map(|&at| three(at)).transpose()?;
        unsafe { get_mut(batch) }?.stand(at);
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
    let (vertices, indices, glyphs) = (batch.vertices.len(), batch.indices.len(), batch.glyphs.len());
    make(batch);
    if batch.vertices[vertices..].iter().all(|v| v.pos.is_finite() && v.normal.is_finite()) {
        return Ok(());
    }
    batch.vertices.truncate(vertices);
    batch.indices.truncate(indices);
    batch.glyphs.truncate(glyphs);
    batch.shadowless.retain(|r| r.end <= indices);
    batch.hair.retain(|r| r.end <= indices);
    batch.figures.retain(|(_, r)| r.end <= indices);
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

/// `gly_batch_glyph` for a part of a plant that hangs together: `up`, 0 to 63, is how high `position` is over its root,
/// so that with `gly_set_plants` all of it bends as one, and a `leaf` flutters besides. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_sprig(
    batch: *mut Batch,
    position: GlyVec3,
    ch: u32,
    size: f32,
    angle: f32,
    sway: f32,
    color: GlyVec3,
    up: f32,
    leaf: bool,
) -> bool {
    done("gly_batch_sprig", || {
        let batch = unsafe { get_mut(batch) }?;
        sane(&[angle, sway])?;
        let size = within(size, 0.0, LIMIT, "a size below 0")?;
        let up = within(up, 0.0, 63.0, "a part of a plant must be 0 to 63 over its root")?;
        batch.sprig(three(position)?, character(ch)?, size, angle, sway, three(color)?, up, leaf);
        Ok(())
    })
}

/// Plants a `GlyPlant` at `at` on level ground, in leaves of about `color`; every `seed` gives another. `size`, 0.1 to
/// 32, is the radius of a patch of grass or reeds and the height of a bush or tree. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_plant(
    batch: *mut Batch,
    kind: u32,
    at: GlyVec3,
    size: f32,
    seed: u32,
    color: GlyVec3,
) -> bool {
    done("gly_batch_plant", || {
        let batch = unsafe { get_mut(batch) }?;
        let kind = pick(&[Plant::Grass, Plant::Reeds, Plant::Bush, Plant::Tree], kind, "no such plant")?;
        let size = within(size, 0.1, 32.0, "a plant's size must be from 0.1 to 32")?;
        let (at, color) = (three(at)?, three(color)?);
        solid(batch, |b| b.plant(kind, at, size, seed, color))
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
    fur_out(Fur::default())
}

fn fur_out(fur: Fur) -> GlyFur {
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

fn fur_of(f: &GlyFur) -> Checked<Fur> {
    let size = |v| within(v, 0.0, 100.0, "fur's length and thickness must be 0 to 100");
    sane(&[f.time])?;
    Ok(Fur {
        length: size(f.length)?,
        thick: size(f.thick)?,
        density: within(f.density, 0.0, LIMIT, "a density below 0")?,
        lie: three(f.lie)?,
        unkempt: within(f.unkempt, 0.0, 1.0, "unkempt must be 0 to 1")?,
        root: three(f.root)?,
        tip: three(f.tip)?,
        wind: three(f.wind)?,
        time: f.time,
    })
}

/// Grows fur on every triangle from the index `from` on: ask `gly_batch_index_count` before adding what is to be furry.
/// It takes the colours of what it grows on. False, and nothing added, on bad input or above 200000 tufts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_batch_fur(batch: *mut Batch, from: usize, fur: *const GlyFur) -> bool {
    done("gly_batch_fur", || {
        let (batch, f) = (unsafe { get_mut(batch) }?, unsafe { get(fur) }?);
        let fur = fur_of(f)?;
        if from > batch.indices.len() || !from.is_multiple_of(3) {
            return Err("no triangle begins at that index");
        }
        within(batch.tufts(from, &fur), 0.0, MOST_TUFTS, "more than 200000 tufts")?;
        solid(batch, |b| b.fur(from, &fur))
    })
}

/// A coat of hair: `gly_fur_default`, clumped.
#[unsafe(no_mangle)]
pub extern "C" fn gly_coat_default() -> GlyCoat {
    GlyCoat { fur: gly_fur_default(), clump: 0.85, kind: 0 }
}

/// Plants a coat of strands or scales on every triangle from the index `from` on, the shape at rest. The caller's until
/// `gly_coat_free`. NULL on bad input, or above 200000 strands, scales or rows of scales over its triangles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_coat_new(batch: *const Batch, from: usize, def: *const GlyCoat) -> *mut Coat {
    tried("gly_coat_new", null_mut(), || unsafe { planted(batch, from, def, &[]) })
}

/// `gly_coat_new`, but combed and as long as each of `n` `zones` says, at most 256, one flowing into the next, so that one
/// coat covers a whole animal. Scales take no zones.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_coat_new_zoned(
    batch: *const Batch,
    from: usize,
    def: *const GlyCoat,
    zones: *const GlyZone,
    n: usize,
) -> *mut Coat {
    tried("gly_coat_new_zoned", null_mut(), || {
        if n > 256 {
            return Err("a coat has at most 256 zones");
        }
        let zones = unsafe { slice(zones, n) }?
            .iter()
            .map(|z| {
                Ok(Zone {
                    at: three(z.centre)?,
                    reach: within(z.reach, 0.001, 1000.0, "a zone's reach must be 0.001 to 1000")?,
                    lie: three(z.lie)?,
                    length: within(z.length, 0.0, 100.0, "a zone's length must be 0 to 100")?,
                })
            })
            .collect::<Checked<Vec<_>>>()?;
        unsafe { planted(batch, from, def, &zones) }
    })
}

/// Writes the pelt `name` to `out`, for an animal `height` high at the back, 0.04 to 100: "short", "medium", "long",
/// "shaggy", "tufted", "soft" or "coarse". False, and nothing written, on any other name or bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_coat_named(name: *const c_char, height: f32, out: *mut GlyCoat) -> bool {
    done("gly_coat_named", || {
        let (name, out) = (unsafe { words(name) }?, unsafe { get_mut(out) }?);
        // Any smaller, and the density would be more than `fur_of` takes.
        let height = within(height, 0.04, 100.0, "an animal must be 0.04 to 100 high")?;
        let pelt = hair::PELTS.iter().find(|p| p.0 == name).ok_or("no pelt of that name")?;
        *out = GlyCoat { fur: fur_out(pelt.1.sized(height)), clump: pelt.2, kind: 0 };
        Ok(())
    })
}

unsafe fn planted(batch: *const Batch, from: usize, def: *const GlyCoat, zones: &[Zone]) -> Checked<*mut Coat> {
    let (batch, def) = (unsafe { get(batch) }?, unsafe { get(def) }?);
    let fur = fur_of(&def.fur)?;
    let clump = within(def.clump, 0.0, 1.0, "clump must be 0 to 1")?;
    let kind = match def.kind {
        0 => Kind::Hair,
        1 => Kind::Scales,
        _ => return Err("a coat is hair, 0, or scales, 1"),
    };
    if from > batch.indices.len() || !from.is_multiple_of(3) {
        return Err("no triangle begins at that index");
    }
    if hair::exceeds(batch, from, &fur, kind, MOST_TUFTS) {
        return Err("more than 200000 strands, scales or rows of scales");
    }
    let mut coat = Coat::zoned(batch, from, fur, kind, zones);
    coat.clump = clump;
    Ok(given(coat))
}

/// Frees a coat. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_coat_free(coat: *mut Coat) {
    unsafe { freed("gly_coat_free", coat) }
}

/// Grows a coat on its shape as it now is, after `dt` more seconds in a `wind` of at most 50: call it each frame, on
/// the shape modelled anew from the index `from` on, as it was planted but bent as you like. It darkens the shape itself
/// under hair. False, and nothing added, on bad input or if the batch holds too few triangles from there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_coat_grow(
    coat: *mut Coat,
    batch: *mut Batch,
    from: usize,
    dt: f32,
    wind: GlyVec3,
) -> bool {
    done("gly_coat_grow", || unsafe { grown(coat, batch, from, dt, wind, Coat::grow) })
}

/// `gly_coat_grow`, but each strand is built on the graphics card, which spares the processor nearly all of it: for
/// crowds and thick coats, with the same picture. The batch still holds the shape itself, and does not count the strands
/// among its indices. It is for the layers of moving things: a batch loaded as the world shows no such coat. False, and
/// nothing added, on bad input or if the batch holds too few triangles from there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_coat_grow_instanced(
    coat: *mut Coat,
    batch: *mut Batch,
    from: usize,
    dt: f32,
    wind: GlyVec3,
) -> bool {
    done("gly_coat_grow_instanced", || unsafe { grown(coat, batch, from, dt, wind, Coat::grow_instanced) })
}

unsafe fn grown(
    coat: *mut Coat,
    batch: *mut Batch,
    from: usize,
    dt: f32,
    wind: GlyVec3,
    grow: fn(&mut Coat, &mut Batch, usize, f32, Vec3) -> bool,
) -> Checked {
    let (coat, batch) = (unsafe { live(coat) }?, unsafe { get_mut(batch) }?);
    let dt = within(dt, 0.0, LIMIT, "dt must be 0 to a million")?;
    let wind = three(wind)?;
    within(wind.length(), 0.0, 50.0, "wind must be 50 or less")?;
    if !from.is_multiple_of(3) {
        return Err("no triangle begins at that index");
    }
    let mut enough = true;
    solid(batch, |b| enough = grow(coat, b, from, dt, wind))?;
    if enough { Ok(()) } else { Err("too few triangles from that index for this coat") }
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
        Ok(given(Hair::new(&roots, length)))
    })
}

fn cut_out(cut: &Cut) -> GlyCut {
    GlyCut {
        length: cut.length,
        fringe: cut.fringe,
        part: cut.part.unwrap_or(2.0),
        volume: cut.volume,
        messy: cut.messy,
        curl: cut.curl,
        tie: match cut.tie {
            Tie::Loose => GlyTie::Loose,
            Tie::Tail => GlyTie::Tail,
            Tie::Bun => GlyTie::Bun,
            Tie::Braid => GlyTie::Braid,
        } as u32,
        knot: cut.knot,
        tails: cut.tails,
        aside: cut.aside,
        half: cut.half as u32,
        sides: cut.sides,
        back: cut.back,
        top: cut.top,
        up: cut.up,
        hairline: cut.hairline,
    }
}

/// A plain cut of middling length with a fringe.
#[unsafe(no_mangle)]
pub extern "C" fn gly_cut_default() -> GlyCut {
    cut_out(&Cut::default())
}

/// Writes the cut `name` to `out`: "short", "messy", "parted", "topknot", "samurai", "bun", "shaved", "long", "bob", "tied",
/// "low bun", "braid", "double braid", "half up", "updo", "straight", "wavy", "curly", "thick", "slicked", "undercut", "fade",
/// "mohawk", "spiky", "afro", "receding", "side tail", "pigtails", "space buns" or "box braids". False, and nothing written, on any other name or bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cut_named(name: *const c_char, out: *mut GlyCut) -> bool {
    done("gly_cut_named", || {
        let (name, out) = (unsafe { words(name) }?, unsafe { get_mut(out) }?);
        *out = cut_out(&Cut::named(&name).ok_or("no cut of that name")?);
        Ok(())
    })
}

/// Hair cut and combed for a head shaped like an ellipsoid of `radii`, 0.01 to 100, whose face looks along `face`, in about
/// `locks` locks, 1 to 2000: 90 will do. It lies along the head, keeps out of it by itself, and only what hangs from it
/// swings. Its curl is the cut's, and `gly_hair_set_style` takes sizes, not shares of the head. The caller's until
/// `gly_hair_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_cut(radii: GlyVec3, face: GlyVec3, cut: *const GlyCut, locks: usize) -> *mut Hair {
    tried("gly_hair_cut", null_mut(), || {
        let (radii, face, cut) = (head_of(radii, locks)?, three(face)?, unsafe { get(cut) }?);
        let share = |v| within(v, 0.0, 1.0, "a share of a cut must be 0 to 1");
        sane(&[cut.part])?;
        if !(1..=12).contains(&cut.tails) {
            return Err("a cut has 1 to 12 tails");
        }
        let tie = match cut.tie {
            0 => Tie::Loose,
            1 => Tie::Tail,
            2 => Tie::Bun,
            3 => Tie::Braid,
            _ => return Err("no such GlyTie"),
        };
        let cut = Cut {
            length: within(cut.length, 0.0, 20.0, "a cut must be 0 to 20 heads long")?,
            fringe: share(cut.fringe)?,
            part: (cut.part <= 1.0).then_some(cut.part.max(-1.0)),
            volume: share(cut.volume)?,
            messy: share(cut.messy)?,
            curl: share(cut.curl)?,
            tie,
            knot: share(cut.knot)?,
            tails: cut.tails,
            aside: within(cut.aside, -1.0, 1.0, "aside must be -1 to 1")?,
            half: cut.half != 0,
            sides: share(cut.sides)?,
            back: share(cut.back)?,
            top: share(cut.top)?,
            up: share(cut.up)?,
            hairline: share(cut.hairline)?,
        };
        Ok(given(Hair::cut(radii, face, &cut, locks)))
    })
}

fn beard_out(beard: &Beard) -> GlyBeard {
    GlyBeard {
        length: beard.length,
        chin: beard.chin as u32,
        cheeks: beard.cheeks,
        moustache: beard.moustache,
        volume: beard.volume,
        messy: beard.messy,
        curl: beard.curl,
    }
}

/// A full beard of middling length.
#[unsafe(no_mangle)]
pub extern "C" fn gly_beard_default() -> GlyBeard {
    beard_out(&Beard::default())
}

/// Writes the beard `name` to `out`: "stubble", "moustache", "goatee", "sideburns", "full" or "long". False, and nothing
/// written, on any other name or bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_beard_named(name: *const c_char, out: *mut GlyBeard) -> bool {
    done("gly_beard_named", || {
        let (name, out) = (unsafe { words(name) }?, unsafe { get_mut(out) }?);
        *out = beard_out(&Beard::named(&name).ok_or("no beard of that name")?);
        Ok(())
    })
}

/// A beard for the same head as `gly_hair_cut`, in about `locks` locks, 1 to 2000: 60 will do. It is hair of its own beside
/// that on the head, so step and draw both. The caller's until `gly_hair_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_beard(
    radii: GlyVec3,
    face: GlyVec3,
    beard: *const GlyBeard,
    locks: usize,
) -> *mut Hair {
    tried("gly_hair_beard", null_mut(), || {
        let (radii, face, beard) = (head_of(radii, locks)?, three(face)?, unsafe { get(beard) }?);
        let share = |v| within(v, 0.0, 1.0, "a share of a beard must be 0 to 1");
        let long = |v| within(v, 0.0, 20.0, "a beard must be 0 to 20 heads long");
        let beard = Beard {
            length: long(beard.length)?,
            chin: beard.chin != 0,
            cheeks: share(beard.cheeks)?,
            moustache: long(beard.moustache)?,
            volume: share(beard.volume)?,
            messy: share(beard.messy)?,
            curl: share(beard.curl)?,
        };
        Ok(given(Hair::beard(radii, face, &beard, locks)))
    })
}

/// The size of a head that is to have `locks` locks.
fn head_of(radii: GlyVec3, locks: usize) -> Checked<Vec3> {
    let radii = three(radii)?;
    if radii.min_element() < 0.01 || radii.max_element() > 100.0 {
        return Err("a head must be 0.01 to 100 a way");
    }
    if !(1..=2000).contains(&locks) {
        return Err("cut hair has 1 to 2000 locks");
    }
    Ok(radii)
}

/// Frees hair. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_free(hair: *mut Hair) {
    unsafe { freed("gly_hair_free", hair) }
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
        let (hair, style) = (unsafe { live(hair) }?, unsafe { get(style) }?);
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

/// How many times a second, 0 to 240, hair swings on, carried along stiffly with the head in between: give it the rate of
/// its figure's `gly_rig_set_rate`, or it flickers. 0, as hair begins, is at every step. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_hair_set_rate(hair: *mut Hair, rate: f32) -> bool {
    done("gly_hair_set_rate", || {
        unsafe { live(hair) }?.rate = within(rate, 0.0, 240.0, "the rate must be 0 to 240")?;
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
        let hair = unsafe { live(hair) }?;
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
        let (hair, batch) = (unsafe { live(hair.cast_mut()) }?, unsafe { get_mut(batch) }?);
        let (root, tip, material) = (three(root)?, three(tip)?, material(material_id)?);
        solid(batch, |b| hair.draw(b, root, tip, material))
    })
}

// --- Particles ---

fn emitter_def(e: &Emitter) -> GlyEmitterDef {
    let (shape, extent) = match e.shape {
        particles::Shape::Point => (GlyEmitterShape::Point, Vec3::ZERO),
        particles::Shape::Ball(radius) => (GlyEmitterShape::Round, vec3(radius, 0.0, 0.0)),
        particles::Shape::Box(half) => (GlyEmitterShape::Room, half),
        particles::Shape::Line(to) => (GlyEmitterShape::Line, to),
    };
    let (meets, bounce) = match e.meets {
        Meets::Nothing => (GlyMeets::Nothing, 0.0),
        Meets::Dies => (GlyMeets::Dies, 0.0),
        Meets::Lies => (GlyMeets::Lies, 0.0),
        Meets::Bounces(share) => (GlyMeets::Bounces, share),
    };
    let (light_radius, light_color) = e.light.unwrap_or((0.0, Vec3::ZERO));
    GlyEmitterDef {
        position: out3(e.at),
        shape: shape as u32,
        extent: out3(extent),
        rate: e.rate,
        life_min: e.life.0,
        life_max: e.life.1,
        velocity: out3(e.velocity),
        spread: e.spread,
        lift: e.lift,
        drag: e.drag,
        turbulence: e.turbulence,
        spin: e.spin,
        size_first: e.size[0],
        size_last: e.size[1],
        color_first: out3(e.color[0]),
        color_middle: out3(e.color[1]),
        color_last: out3(e.color[2]),
        opacity: e.opacity,
        chars: std::array::from_fn(|i| e.chars.get(i).map_or(0, |&ch| ch as c_char)),
        mixed: e.mixed,
        glows: e.glows,
        thick: e.thick,
        meets: meets as u32,
        bounce,
        light_radius,
        light_color: out3(light_color),
        most: e.most as u32,
    }
}

/// Changes `e` to what `d` says, or nothing of it.
fn set_emitter(e: &mut Emitter, d: &GlyEmitterDef) -> Checked {
    let some = |v| within(v, 0.0, 1000.0, "spread, drag, turbulence and spin must be 0 to 1000");
    let size = |v| within(v, 0.0, 100.0, "a particle's size must be 0 to 100");
    let share = |v| within(v, 0.0, 1.0, "opacity, thick and bounce must be 0 to 1");
    let life = |v| within(v, 0.01, 600.0, "a life must be 0.01 to 600 seconds");
    let extent = three(d.extent)?;
    let shapes = [
        particles::Shape::Point,
        particles::Shape::Ball(extent.x.abs()),
        particles::Shape::Box(extent.abs()),
        particles::Shape::Line(extent),
    ];
    let ends = [Meets::Nothing, Meets::Dies, Meets::Lies, Meets::Bounces(share(d.bounce)?)];
    let chars = d.chars.iter().take_while(|&&ch| ch != 0).map(|&ch| character(ch as u8 as u32));
    let chars = chars.collect::<Checked<Vec<u8>>>()?;
    if chars.is_empty() || !(1..=particles::MOST as u32).contains(&d.most) {
        return Err("no characters, or most is not 1 to 5000");
    }
    let light = lamp(&GlyLamp { at: d.position, radius: d.light_radius, color: d.light_color })?;
    let mut new = e.clone();
    new.at = three(d.position)?;
    new.shape = pick(&shapes, d.shape, "no such emitter shape")?;
    new.rate = within(d.rate, 0.0, 1e5, "the rate must be 0 to 100000")?;
    new.life = (life(d.life_min)?, life(d.life_max)?);
    new.velocity = three(d.velocity)?;
    new.spread = some(d.spread)?;
    new.lift = within(d.lift, -1000.0, 1000.0, "the lift must be -1000 to 1000")?;
    new.drag = some(d.drag)?;
    new.turbulence = some(d.turbulence)?;
    new.spin = some(d.spin)?;
    new.size = [size(d.size_first)?, size(d.size_last)?];
    new.color = [three(d.color_first)?, three(d.color_middle)?, three(d.color_last)?];
    new.opacity = share(d.opacity)?;
    new.chars = chars;
    new.mixed = d.mixed;
    new.glows = d.glows;
    new.thick = share(d.thick)?;
    new.meets = pick(&ends, d.meets, "no such end for a particle")?;
    new.light = (light.radius > 0.0).then_some((light.radius, light.color));
    new.most = d.most as usize;
    *e = new;
    Ok(())
}

/// Writes how an emitter of a `GlyEmitterKind` at `position` works: `size` as the kind reads it, 0.01 to 100. False, and
/// nothing written, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_preset(
    kind: u32,
    position: GlyVec3,
    size: GlyVec3,
    out: *mut GlyEmitterDef,
) -> bool {
    done("gly_emitter_preset", || {
        let (at, size) = (three(position)?, three(size)?);
        within(size.x, 0.01, 100.0, "the size must be 0.01 to 100")?;
        if size.min_element() < 0.0 || size.max_element() > 100.0 {
            return Err("the size must be 0.01 to 100");
        }
        use GlyEmitterKind::*;
        let made = match pick(&[Fire, Smoke, Sparks, Dust, Leaves], kind, "no such kind of emitter")? {
            Fire => Emitter::fire(at, size.x.min(4.0), 0),
            Smoke => Emitter::smoke(at, size.x, 0),
            Sparks => Emitter::sparks(at, size.x, 0),
            Dust => Emitter::dust(at, size, 0),
            Leaves => Emitter::leaves(at, size, 0),
        };
        *unsafe { get_mut(out) }? = emitter_def(&made);
        Ok(())
    })
}

/// An emitter; the same seed and steps give the same particles. The caller's until `gly_emitter_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_new(def: *const GlyEmitterDef, seed: u32) -> *mut Emitter {
    tried("gly_emitter_new", null_mut(), || {
        let mut emitter = Emitter::new(Vec3::ZERO, seed);
        set_emitter(&mut emitter, unsafe { get(def) }?)?;
        Ok(given(emitter))
    })
}

/// Frees an emitter. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_free(emitter: *mut Emitter) {
    unsafe { freed("gly_emitter_free", emitter) }
}

/// Changes an emitter, as to move it or let it go out. What is in the air goes on. False, and nothing changed, on bad
/// input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_set(emitter: *mut Emitter, def: *const GlyEmitterDef) -> bool {
    done("gly_emitter_set", || set_emitter(unsafe { live(emitter) }?, unsafe { get(def) }?))
}

/// Has `count` particles more, up to 5000, begin with the next step. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_burst(emitter: *mut Emitter, count: u32) -> bool {
    done("gly_emitter_burst", || {
        let emitter = unsafe { live(emitter) }?;
        if count > particles::MOST as u32 {
            return Err("a burst is 5000 at most");
        }
        emitter.burst(count as usize);
        Ok(())
    })
}

/// Lets `dt` seconds pass, in the wind of `gly_set_weather` and among the solids of the static world. With NULL for
/// `app` the air is still and nothing is in the way. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_step(app: *mut App, emitter: *mut Emitter, dt: f32) -> bool {
    done("gly_emitter_step", || {
        let emitter = unsafe { live(emitter) }?;
        let dt = within(dt, 0.0, LIMIT, "dt must be 0 to a million")?;
        if app.is_null() {
            emitter.step(dt, Vec2::ZERO, |_, _| None);
        } else {
            let wind = unsafe { (*app).renderer.look.weather.wind };
            emitter.step(dt, wind, |from, to| unsafe { (*app).renderer.meets(from, to) });
        }
        Ok(())
    })
}

/// Adds an emitter's particles to a batch, the layer of figures as a rule. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_draw(emitter: *const Emitter, batch: *mut Batch) -> bool {
    done("gly_emitter_draw", || {
        let emitter = unsafe { live(emitter.cast_mut()) }?;
        emitter.draw(unsafe { get_mut(batch) }?);
        Ok(())
    })
}

/// Writes the lamp that all of it together is, for `gly_set_lamps`. False, and nothing written, if it gives no light now
/// or on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_emitter_lamp(emitter: *const Emitter, out: *mut GlyLamp) -> bool {
    tried("gly_emitter_lamp", false, || {
        let (emitter, out) = (unsafe { live(emitter.cast_mut()) }?, unsafe { get_mut(out) }?);
        let Some(lamp) = emitter.lamp() else { return Ok(false) };
        let color = lamp.color.min(Vec3::splat(16.0));
        *out = GlyLamp { at: out3(lamp.at), radius: lamp.radius, color: out3(color) };
        Ok(true)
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

fn shape(shape: u32, size: GlyVec3) -> Checked<Shape> {
    let side = |v: f32| within(v, 0.001, 1e4, "sizes must be 0.001 to 10000");
    let GlyVec3 { x, y, z } = size;
    let shapes = [GlyShape::Ball, GlyShape::Block, GlyShape::Capsule];
    Ok(match pick(&shapes, shape, "no such shape")? {
        GlyShape::Ball => Shape::Ball(side(x)?),
        GlyShape::Block => Shape::Block(vec3(side(x)?, side(y)?, side(z)?)),
        GlyShape::Capsule => Shape::Capsule { radius: side(x)?, half: side(z)? },
    })
}

fn body(def: &GlyBodyDef) -> Checked<Body> {
    let kinds = [GlyBody::Fixed, GlyBody::Dynamic, GlyBody::Kinematic];
    let kind = match pick(&kinds, def.kind, "no such kind of body")? {
        GlyBody::Fixed => BodyKind::Fixed,
        GlyBody::Dynamic => BodyKind::Dynamic,
        GlyBody::Kinematic => BodyKind::Kinematic,
    };
    let amount = |v: f32| within(v, 0.0, LIMIT, "density, friction and restitution must be 0 to a million");
    Ok(Body {
        kind,
        shape: shape(def.shape, def.size)?,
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
        let found = unsafe { get(physics) }?.transform(BodyId(body));
        unsafe { pose_out(found, position, rotation) }
    })
}

unsafe fn pose_out(found: Option<(Vec3, Quat)>, position: *mut GlyVec3, rotation: *mut GlyQuat) -> Checked {
    let (at, q) = found.ok_or(GONE)?;
    let (position, rotation) = unsafe { (get_mut(position)?, get_mut(rotation)?) };
    *position = out3(at);
    *rotation = GlyQuat { x: q.x, y: q.y, z: q.z, w: q.w };
    Ok(())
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
        let stands = physics.move_character(body, three(by)?, dt).ok_or("a zone, or a body of no shape")?;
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
    unsafe { ray("gly_ray_cast", physics, origin, direction, max, None, out) }
}

/// `gly_ray_cast`, seeing only what is in one of the layers `meets`; what those things meet does not count.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_ray_cast_layers(
    physics: *const Physics,
    origin: GlyVec3,
    direction: GlyVec3,
    max: f32,
    meets: u32,
    out: *mut GlyHit,
) -> bool {
    unsafe { ray("gly_ray_cast_layers", physics, origin, direction, max, Some(meets), out) }
}

unsafe fn ray(
    name: &str,
    physics: *const Physics,
    origin: GlyVec3,
    direction: GlyVec3,
    max: f32,
    meets: Option<u32>,
    out: *mut GlyHit,
) -> bool {
    tried(name, false, || {
        let physics = unsafe { get(physics) }?;
        let out = unsafe { get_mut(out) }?;
        let max = within(max, 0.0, LIMIT, "max must be 0 to a million")?;
        let direction = three(direction)?;
        if direction.try_normalize().is_none() {
            return Err("a direction of no length");
        }
        let origin = three(origin)?;
        let hit = match meets {
            Some(meets) => physics.ray_cast_layers(origin, direction, max, meets),
            None => physics.ray_cast(origin, direction, max),
        };
        if let Some(hit) = hit {
            *out = GlyHit { body: hit.body.0, distance: hit.distance, normal: out3(hit.normal) };
        }
        Ok(hit.is_some())
    })
}

/// Adds a zone, a place bodies pass through, and gives its id: `gly_next_visit` tells of each that enters or leaves.
/// `shape_id` and `size` are read as `GlyBodyDef`'s `shape` and `size`. It is moved and removed as a kinematic body is,
/// but does not walk. `GLY_NO_BODY` on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_zone_add(
    physics: *mut Physics,
    shape_id: u32,
    size: GlyVec3,
    position: GlyVec3,
    rotation: GlyQuat,
) -> u64 {
    tried("gly_zone_add", GLY_NO_BODY, || {
        let physics = unsafe { get_mut(physics) }?;
        Ok(physics.add_zone(shape(shape_id, size)?, three(position)?, turn(rotation)?).0)
    })
}

/// Takes the oldest visit not yet read. False when there is none (silently), or on null. 1024 are kept.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_next_visit(physics: *mut Physics, out: *mut GlyVisit) -> bool {
    tried("gly_next_visit", false, || {
        let physics = unsafe { get_mut(physics) }?;
        let out = unsafe { get_mut(out) }?;
        let visit = physics.next_visit();
        if let Some(v) = visit {
            *out = GlyVisit { zone: v.zone.0, body: v.body.0, entered: v.entered };
        }
        Ok(visit.is_some())
    })
}

/// Puts a body, cloth or zone into the layers `is`, a bit each, and lets it meet only what is in `meets`. Two things
/// meet if each is something the other meets; all begin in every layer, meeting every one. False if there is none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_set_layers(physics: *mut Physics, body: u64, is: u32, meets: u32) -> bool {
    done("gly_body_set_layers", || found(unsafe { get_mut(physics) }?.set_layers(BodyId(body), is, meets)))
}

/// Finds the bodies in one of the layers `meets` that a shape there would overlap, as of the last step, zones left
/// out. Writes at most `capacity` ids, in order, and gives how many there are; `ids` may be NULL if `capacity` is 0.
/// 0 on bad input. A mesh counts by its surface.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_overlap(
    physics: *const Physics,
    shape_id: u32,
    size: GlyVec3,
    position: GlyVec3,
    rotation: GlyQuat,
    meets: u32,
    ids: *mut u64,
    capacity: usize,
) -> usize {
    tried("gly_overlap", 0, || {
        let physics = unsafe { get(physics) }?;
        let found = physics.overlapping(shape(shape_id, size)?, three(position)?, turn(rotation)?, meets);
        unsafe { list(ids, capacity, found.into_iter().map(|b| b.0)) }
    })
}

/// `gly_body_transform` blended between the last two steps by the time left over, so that motion does not judder
/// above 60 Hz; it lags up to a step behind. False, and both untouched, if there is no such body.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_body_smooth_transform(
    physics: *const Physics,
    body: u64,
    position: *mut GlyVec3,
    rotation: *mut GlyQuat,
) -> bool {
    done("gly_body_smooth_transform", || {
        let found = unsafe { get(physics) }?.smooth_transform(BodyId(body));
        unsafe { pose_out(found, position, rotation) }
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

/// A hinge about z at the origin, without limits, between no bodies yet: set `body`.
#[unsafe(no_mangle)]
pub extern "C" fn gly_joint_default() -> GlyJoint {
    GlyJoint {
        body: GLY_NO_BODY,
        to: GLY_NO_BODY,
        kind: GlyJointKind::Hinge as u32,
        at: out3(Vec3::ZERO),
        axis: out3(Vec3::Z),
        limited: 0,
        low: 0.0,
        high: 0.0,
    }
}

fn joint(def: &GlyJoint) -> Checked<Joint> {
    let kinds = [GlyJointKind::Fixed, GlyJointKind::Ball, GlyJointKind::Hinge, GlyJointKind::Slider];
    let kind = match pick(&kinds, def.kind, "no such kind of joint")? {
        GlyJointKind::Fixed => JointKind::Fixed,
        GlyJointKind::Ball => JointKind::Ball,
        GlyJointKind::Hinge => JointKind::Hinge(three(def.axis)?),
        GlyJointKind::Slider => JointKind::Slider(three(def.axis)?),
    };
    let limits = match pick(&[false, true], def.limited, "limited must be 0 or 1")? {
        true => {
            sane(&[def.low, def.high])?;
            Some([def.low, def.high])
        }
        false => None,
    };
    let to = (def.to != GLY_NO_BODY).then_some(BodyId(def.to));
    Ok(Joint { body: BodyId(def.body), to, kind, at: three(def.at)?, limits })
}

/// Joins two bodies, or one to the world, and gives the joint's id. They no longer collide with each other, and
/// removing one removes its joints. `GLY_NO_JOINT` on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_joint_add(physics: *mut Physics, def: *const GlyJoint) -> u64 {
    tried("gly_joint_add", GLY_NO_JOINT, || {
        let physics = unsafe { get_mut(physics) }?;
        let joint = joint(unsafe { get(def) }?)?;
        let why = "no such body, a cloth, a body joined to itself, an axis of no length or bad limits";
        Ok(physics.join(&joint).ok_or(why)?.0)
    })
}

unsafe fn motor(name: &str, physics: *mut Physics, joint: u64, motor: Checked<Option<Motor>>) -> bool {
    done(name, || {
        let physics = unsafe { get_mut(physics) }?;
        let set = physics.set_motor(JointId(joint), motor?);
        if set { Ok(()) } else { Err("no such hinge or slider") }
    })
}

fn powered(goal: Goal, value: f32, force: f32) -> Checked<Option<Motor>> {
    sane(&[value])?;
    Ok(Some(Motor { goal, force: within(force, 0.0, LIMIT, "force must be 0 to a million")? }))
}

/// Drives a hinge or a slider at `speed`, radians or units a second, using at most `force` (a torque for a hinge).
/// It replaces any motor before it. False for another kind of joint, or bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_joint_motor_speed(physics: *mut Physics, joint: u64, speed: f32, force: f32) -> bool {
    unsafe { motor("gly_joint_motor_speed", physics, joint, powered(Goal::Speed(speed), speed, force)) }
}

/// As `gly_joint_motor_speed`, but to an angle or a distance from where it was joined, and there it holds. A hinge
/// goes the short way round, whatever its limits bar.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_joint_motor_position(
    physics: *mut Physics,
    joint: u64,
    position: f32,
    force: f32,
) -> bool {
    unsafe { motor("gly_joint_motor_position", physics, joint, powered(Goal::Position(position), position, force)) }
}

/// Takes the motor off a hinge or a slider, which then swings free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_joint_motor_off(physics: *mut Physics, joint: u64) -> bool {
    unsafe { motor("gly_joint_motor_off", physics, joint, Ok(None)) }
}

/// Takes a joint out. False if there is none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_joint_remove(physics: *mut Physics, joint: u64) -> bool {
    done("gly_joint_remove", || {
        let gone = unsafe { get_mut(physics) }?.unjoin(JointId(joint));
        if gone { Ok(()) } else { Err("no such joint") }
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
    unsafe { draw_cloth("gly_cloth_draw", Physics::draw_cloth, physics, cloth, batch, color, material_id) }
}

/// `gly_cloth_draw`, blended between the last two steps as `gly_body_smooth_transform` is.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_cloth_draw_smooth(
    physics: *const Physics,
    cloth: u64,
    batch: *mut Batch,
    color: GlyVec3,
    material_id: u32,
) -> bool {
    let draw = Physics::draw_cloth_smooth;
    unsafe { draw_cloth("gly_cloth_draw_smooth", draw, physics, cloth, batch, color, material_id) }
}

unsafe fn draw_cloth(
    name: &str,
    draw: fn(&Physics, BodyId, &mut Batch, Vec3, Material) -> bool,
    physics: *const Physics,
    cloth: u64,
    batch: *mut Batch,
    color: GlyVec3,
    material_id: u32,
) -> bool {
    done(name, || {
        let physics = unsafe { get(physics) }?;
        let batch = unsafe { get_mut(batch) }?;
        let (color, material) = (three(color)?, material(material_id)?);
        let mut drawn = false;
        solid(batch, |b| drawn = draw(physics, BodyId(cloth), b, color, material))?;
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

// --- Pathfinding ---

/// A grid of square cells to find ways over, `size` world units a side, 0.01 to 1000. Cell (x, y) covers `x * size` to
/// `(x + 1) * size`, likewise y. All cells start not walkable. The caller's until `gly_grid_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub extern "C" fn gly_grid_new(size: f32) -> *mut Grid {
    tried("gly_grid_new", null_mut(), || Ok(given(Grid::new(within(size, 0.01, 1000.0, "size must be 0.01 to 1000")?))))
}

/// Frees a grid. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_grid_free(grid: *mut Grid) {
    unsafe { freed("gly_grid_free", grid) }
}

/// Writes `height` rows of `width` cells, along x and then up y, from the cell (`x`, `y`): one cell or a loaded chunk,
/// all within -1073741824 to 1073741824. To unload, write cells of cost 0. False, and nothing written, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_grid_set(
    grid: *mut Grid,
    x: i32,
    y: i32,
    width: usize,
    height: usize,
    cells: *const GlyCell,
) -> bool {
    done("gly_grid_set", || {
        let grid = unsafe { live(grid) }?;
        let count = width.checked_mul(height).ok_or("array too long")?;
        let cells = unsafe { slice(cells, count) }?;
        if count == 0 {
            return Ok(());
        }
        let inside = |from: i32, n: usize| from >= -(1 << 30) && from as i64 + n as i64 <= 1 << 30;
        if !inside(x, width) || !inside(y, height) {
            return Err("cells beyond -2^30 to 2^30");
        }
        let cells = cells
            .iter()
            .map(|c| {
                sane(&[c.height])?;
                let cost = u8::try_from(c.cost).map_err(|_| "a cost above 255")?;
                Ok(Cell { height: c.height, cost })
            })
            .collect::<Checked<Vec<_>>>()?;
        grid.set(ivec2(x, y), width, &cells);
        Ok(())
    })
}

/// The cheapest way from the cell under `from` to the one under `to`, climbing or dropping at most `step` from a cell to
/// the next, searching at most `limit` cells, itself at most 4194304. Writes at most `capacity` points and puts how
/// many the way has in `count`: a cut way is still good to walk as far as it goes. `points` may be NULL if `capacity`
/// is 0. `count` is 0 if there is no way or the search gave up. A `GlyRoute`; nothing is written when it is refused.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_grid_find(
    grid: *const Grid,
    from: GlyVec2,
    to: GlyVec2,
    step: f32,
    limit: usize,
    points: *mut GlyVec3,
    capacity: usize,
    count: *mut usize,
) -> u32 {
    tried("gly_grid_find", GlyRoute::Refused as u32, || {
        let grid = unsafe { live(grid.cast_mut()) }?;
        let (from, to) = (two(from)?, two(to)?);
        let step = within(step, 0.0, LIMIT, "step must be 0 to a million")?;
        if limit > 1 << 22 {
            return Err("a limit above 4194304");
        }
        let count = unsafe { get_mut(count) }?;
        if points.is_null() && capacity > 0 {
            return Err("null array");
        }
        let (found, way) = match grid.find(from, to, step, limit) {
            Route::Found(way) => (GlyRoute::Found, way),
            Route::NoWay => (GlyRoute::NoWay, Vec::new()),
            Route::GaveUp => (GlyRoute::GaveUp, Vec::new()),
        };
        for (i, &point) in way.iter().take(capacity).enumerate() {
            unsafe { points.add(i).write(out3(point)) };
        }
        *count = way.len();
        Ok(found as u32)
    })
}

// --- Network ---

/// One end of a game over the network.
pub struct GlyNet {
    net: Net,
    /// The bytes of the event given last.
    told: Vec<u8>,
}

/// What a guest did and the host has not yet confirmed.
#[derive(Default)]
pub struct GlyInputs(Inputs<Vec<u8>>);

unsafe fn plain<'a>(p: *const c_char) -> Checked<&'a str> {
    if p.is_null() {
        return Err("null text");
    }
    unsafe { CStr::from_ptr(p) }.to_str().map_err(|_| "the text is not UTF-8")
}

fn opened_net(name: &str, net: std::io::Result<Net>) -> *mut GlyNet {
    match net {
        Ok(net) => given(GlyNet { net, told: Vec::new() }),
        Err(why) => {
            eprintln!("glyphlight: {name}: {why}");
            null_mut()
        }
    }
}

/// Writes a new random key into `key`: 64 digits and a NUL. Whoever has it can join. False on null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_key(key: *mut [c_char; 65]) -> bool {
    done("gly_net_key", || {
        let out = unsafe { get_mut(key) }?;
        *out = [0; 65];
        for (to, from) in out.iter_mut().zip(net::Key::random().to_string().bytes()) {
            *to = from as c_char;
        }
        Ok(())
    })
}

/// Hosts a game for up to `guests` others, 1 to 1024, on a UDP port, 0 for any that is free. Only games with the same
/// `version` meet. The caller's until `gly_net_free`. NULL on bad input or a port in use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_host(port: u16, key: *const c_char, version: u64, guests: u32) -> *mut GlyNet {
    tried("gly_net_host", null_mut(), || {
        let key = unsafe { plain(key) }?.parse()?;
        Ok(opened_net("gly_net_host", Net::host(port, &key, version, guests as usize)))
    })
}

/// Asks the host at `address` ("192.168.1.5:7777") to be let in, and has it hear `hello`, at most 255 bytes, such as a
/// name. Whether it answers, `gly_net_next` tells. The caller's until `gly_net_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_join(
    address: *const c_char,
    key: *const c_char,
    version: u64,
    hello: *const u8,
    len: usize,
) -> *mut GlyNet {
    tried("gly_net_join", null_mut(), || {
        let (address, key) = (unsafe { plain(address) }?, unsafe { plain(key) }?.parse()?);
        Ok(opened_net("gly_net_join", Net::join(address, &key, version, unsafe { slice(hello, len) }?)))
    })
}

/// Leaves, or closes the game for all, and frees it. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_free(net: *mut GlyNet) {
    unsafe { freed("gly_net_free", net) }
}

/// The UDP port this end uses, 0 on a bad handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_port(net: *const GlyNet) -> u16 {
    tried("gly_net_port", 0, || Ok(unsafe { live(net.cast_mut()) }?.net.port()))
}

/// Takes in what has arrived. Call it once a frame, then `gly_net_next` until it is false.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_update(net: *mut GlyNet) -> bool {
    done("gly_net_update", || {
        unsafe { live(net) }?.net.update();
        Ok(())
    })
}

/// Writes what happened next, oldest first. False, silently, when there is no more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_next(net: *mut GlyNet, out: *mut GlyNetEvent) -> bool {
    tried("gly_net_next", false, || {
        let (net, out) = (unsafe { live(net) }?, unsafe { get_mut(out) }?);
        let Some(event) = net.net.next() else { return Ok(false) };
        let (kind, peer, why, bytes) = match event {
            net::Event::Joined { peer, hello } => (GlyNetKind::Joined, peer, GlyNetWhy::Closed, hello),
            net::Event::Message { peer, bytes } => (GlyNetKind::Message, peer, GlyNetWhy::Closed, bytes),
            net::Event::Left { peer, why } => {
                let why = match why {
                    net::Why::Closed => GlyNetWhy::Closed,
                    net::Why::Silent => GlyNetWhy::Silent,
                    net::Why::NoAnswer => GlyNetWhy::NoAnswer,
                    net::Why::Full => GlyNetWhy::Full,
                    net::Why::Broken => GlyNetWhy::Broken,
                };
                (GlyNetKind::Left, peer, why, Vec::new())
            }
        };
        net.told = bytes;
        let bytes = if net.told.is_empty() { null() } else { net.told.as_ptr() };
        *out = GlyNetEvent { kind: kind as u32, peer, why: why as u32, bytes, len: net.told.len() };
        Ok(true)
    })
}

/// Puts a message in line for a peer; `how` is a `GlySend`. False on bad input, and silently when the peer is not there
/// or too much is still waiting for it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_send(net: *mut GlyNet, peer: u32, bytes: *const u8, len: usize, how: u32) -> bool {
    tried("gly_net_send", false, || {
        let (net, bytes) = (unsafe { live(net) }?, unsafe { slice(bytes, len) }?);
        let how = match pick(&[GlySend::Once, GlySend::Surely], how, "no such way to send")? {
            GlySend::Once => net::Send::Once,
            GlySend::Surely => net::Send::Surely,
        };
        if len > if how == net::Send::Once { net::MOST_ONCE } else { net::MOST_SURELY } {
            return Err("the message is too long");
        }
        Ok(net.net.send(peer, bytes, how))
    })
}

/// Sends what is in line, up to 8000 bytes to a peer. Call it once a frame, after the last `gly_net_send`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_flush(net: *mut GlyNet) -> bool {
    done("gly_net_flush", || {
        unsafe { live(net) }?.net.flush();
        Ok(())
    })
}

/// Puts a guest out, or leaves the host. Nothing more is told of that peer. False if it is not there.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_remove(net: *mut GlyNet, peer: u32) -> bool {
    tried("gly_net_remove", false, || Ok(unsafe { live(net) }?.net.remove(peer)))
}

/// To try a game on a bad line: what this end sends arrives about `delay` seconds later, 0 to 10, and the share `loss`
/// of it, 0 to 1, never. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_net_worsen(net: *mut GlyNet, delay: f32, loss: f32) -> bool {
    done("gly_net_worsen", || {
        let net = unsafe { live(net) }?;
        let delay = within(delay, 0.0, 10.0, "delay must be 0 to 10 seconds")?;
        net.net.worsen(delay, within(loss, 0.0, 1.0, "loss must be 0 to 1")?);
        Ok(())
    })
}

/// Smooths something that another moves, drawing it `delay` seconds in the past, 0 to 10; 0.1 suits 20 messages a second.
/// The caller's until `gly_track_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub extern "C" fn gly_track_new(delay: f32) -> *mut Track {
    tried("gly_track_new", null_mut(), || {
        let delay = within(delay, 0.0, 10.0, "delay must be 0 to 10 seconds")?;
        let mut track = Track::default();
        track.delay = delay;
        Ok(given(track))
    })
}

/// Frees a track. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_track_free(track: *mut Track) {
    unsafe { freed("gly_track_free", track) }
}

/// Tells where it was at `time` seconds on the sender's clock. What is older than the last is left out. False on bad
/// input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_track_push(track: *mut Track, time: f64, position: GlyVec3, rotation: GlyQuat) -> bool {
    done("gly_track_push", || {
        let track = unsafe { live(track) }?;
        if !time.is_finite() {
            return Err("the time is not finite");
        }
        track.push(time, three(position)?, turn(rotation)?);
        Ok(())
    })
}

/// Lets `dt` seconds pass and writes where to draw it. False on bad input, and silently before the first
/// `gly_track_push`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_track_step(
    track: *mut Track,
    dt: f32,
    position: *mut GlyVec3,
    rotation: *mut GlyQuat,
) -> bool {
    tried("gly_track_step", false, || {
        let track = unsafe { live(track) }?;
        let (position, rotation) = (unsafe { get_mut(position) }?, unsafe { get_mut(rotation) }?);
        let Some((at, turned)) = track.step(within(dt, 0.0, LIMIT, "dt must be 0 to a million")?) else {
            return Ok(false);
        };
        (*position, *rotation) = (out3(at), out_quat(turned));
        Ok(true)
    })
}

/// Keeps what a guest did until the host confirms it, to do it again from where the host says. The caller's until
/// `gly_inputs_free`.
#[unsafe(no_mangle)]
pub extern "C" fn gly_inputs_new() -> *mut GlyInputs {
    given(GlyInputs::default())
}

/// Frees it. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_inputs_free(inputs: *mut GlyInputs) {
    unsafe { freed("gly_inputs_free", inputs) }
}

/// Adds one, copied, at most 1200 bytes, and gives its number, from 1. 0 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_inputs_push(inputs: *mut GlyInputs, bytes: *const u8, len: usize) -> u32 {
    tried("gly_inputs_push", 0, || {
        let (inputs, bytes) = (unsafe { live(inputs) }?, unsafe { slice(bytes, len) }?);
        if len > net::MOST_ONCE {
            return Err("an input has at most 1200 bytes");
        }
        Ok(inputs.0.push(bytes.to_vec()))
    })
}

/// The host has done all up to `number`: they are let go. False on a bad handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_inputs_confirm(inputs: *mut GlyInputs, number: u32) -> bool {
    done("gly_inputs_confirm", || {
        unsafe { live(inputs) }?.0.confirm(number);
        Ok(())
    })
}

/// Writes the one `index` places after the oldest not yet confirmed; `bytes` are good until the next call with
/// `inputs`. False, silently, past the last.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_inputs_get(
    inputs: *const GlyInputs,
    index: usize,
    number: *mut u32,
    bytes: *mut *const u8,
    len: *mut usize,
) -> bool {
    tried("gly_inputs_get", false, || {
        let inputs = unsafe { live(inputs.cast_mut()) }?;
        let (number, bytes, len) = unsafe { (get_mut(number)?, get_mut(bytes)?, get_mut(len)?) };
        let Some((n, input)) = inputs.0.iter().nth(index) else { return Ok(false) };
        (*number, *bytes, *len) = (n, input.as_ptr(), input.len());
        Ok(true)
    })
}

// --- Saves ---

/// Where one game keeps its saves.
pub struct GlySaves {
    saves: Saves,
    /// The bytes of the save read last.
    told: Vec<u8>,
}

/// The saves of a game, whose name is 1 to 64 of letters, digits, spaces, `-` and `_`. They are kept in `dir`, or in
/// the system's folder if it is NULL. Creates nothing yet. The caller's until `gly_saves_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_saves_new(game: *const c_char, dir: *const c_char) -> *mut GlySaves {
    tried("gly_saves_new", null_mut(), || {
        let game = unsafe { plain(game) }?;
        let saves = if dir.is_null() {
            Saves::new(game)
        } else {
            let dir = unsafe { plain(dir) }?;
            if dir.is_empty() {
                return Err("an empty folder");
            }
            Saves::at(dir, game)
        };
        Ok(match saves {
            Ok(saves) => given(GlySaves { saves, told: Vec::new() }),
            Err(why) => {
                eprintln!("glyphlight: gly_saves_new: {why}");
                null_mut()
            }
        })
    })
}

/// Frees it; the saves stay. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_saves_free(saves: *mut GlySaves) {
    unsafe { freed("gly_saves_free", saves) }
}

/// Saves `len` bytes, at most 64 MiB, in a slot of 1 to 32 of `a-z 0-9 - _`, and keeps what it held as the backup.
/// Waits for the disk. False on bad input or if it cannot be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_saves_write(
    saves: *mut GlySaves,
    slot: *const c_char,
    version: u32,
    bytes: *const u8,
    len: usize,
) -> bool {
    tried("gly_saves_write", false, || {
        let saves = unsafe { live(saves) }?;
        let (slot, bytes) = (unsafe { plain(slot) }?, unsafe { slice(bytes, len) }?);
        Ok(match saves.saves.write(slot, version, bytes) {
            Ok(()) => true,
            Err(why) => {
                eprintln!("glyphlight: gly_saves_write: {why}");
                false
            }
        })
    })
}

/// Reads a slot and gives a `GlySaveRead`. `out` is written for the newest save and for the backup alone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_saves_read(saves: *mut GlySaves, slot: *const c_char, out: *mut GlySave) -> u32 {
    tried("gly_saves_read", GlySaveRead::Refused as u32, || {
        let saves = unsafe { live(saves) }?;
        let (slot, out) = (unsafe { plain(slot) }?, unsafe { get_mut(out) }?);
        let save = match saves.saves.read(slot) {
            Ok(Some(save)) => save,
            Ok(None) => return Ok(GlySaveRead::None as u32),
            Err(why) => {
                eprintln!("glyphlight: gly_saves_read: {why}");
                return Ok(GlySaveRead::Refused as u32);
            }
        };
        let found = match &save.backup {
            Some(why) => {
                eprintln!("glyphlight: gly_saves_read: the backup was read: {why}");
                GlySaveRead::Backup
            }
            None => GlySaveRead::Newest,
        };
        saves.told = save.bytes;
        let bytes = if saves.told.is_empty() { null() } else { saves.told.as_ptr() };
        *out = GlySave { version: save.version, bytes, len: saves.told.len() };
        Ok(found as u32)
    })
}

/// Writes up to `n` slots to `out`, newest first, and gives how many there are: call with 0 to ask. 0 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_saves_list(saves: *mut GlySaves, out: *mut GlySlot, n: usize) -> usize {
    tried("gly_saves_list", 0, || {
        let saves = unsafe { live(saves) }?;
        let slots = match saves.saves.list() {
            Ok(slots) => slots,
            Err(why) => {
                eprintln!("glyphlight: gly_saves_list: {why}");
                return Ok(0);
            }
        };
        let all = slots.into_iter().map(|slot| {
            let mut name = [0; 33];
            for (to, from) in name.iter_mut().zip(slot.name.bytes()) {
                *to = from as c_char;
            }
            let time = match slot.time.duration_since(std::time::UNIX_EPOCH) {
                Ok(after) => after.as_secs() as i64,
                Err(before) => -(before.duration().as_secs() as i64),
            };
            GlySlot { name, time }
        });
        unsafe { list(out, n, all) }
    })
}

// --- Rigs ---

/// The most bones of a rig built by hand: as many as a file may bring.
const BONES: usize = 4096;

type Handles = Mutex<BTreeSet<usize>>;

/// A kind of thing the caller owns by a pointer, with the set of those that live: so no handle passes for another kind,
/// nor for one freed.
trait Handle: Sized + 'static {
    fn lives() -> &'static Handles;
}

macro_rules! handles {
    ($($kind:ty),*) => {$(
        impl Handle for $kind {
            fn lives() -> &'static Handles {
                static LIVES: Handles = Mutex::new(BTreeSet::new());
                &LIVES
            }
        }
    )*};
}

// A layer is a batch too, but none of these.
handles!(Batch, Emitter, Hair, Coat, Rig, Pose, Flight, GlyNet, Grid, Track, GlyInputs, GlySaves, Watch);

fn locked<T: Handle>() -> std::sync::MutexGuard<'static, BTreeSet<usize>> {
    T::lives().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn given<T: Handle>(value: T) -> *mut T {
    let p = Box::into_raw(Box::new(value));
    locked::<T>().insert(p as usize);
    p
}

unsafe fn freed<T: Handle>(name: &str, p: *mut T) {
    if p.is_null() {
        return;
    }
    done(name, || {
        if !locked::<T>().remove(&(p as usize)) {
            return Err("not a handle of this kind that is the caller's, or freed already");
        }
        drop(unsafe { Box::from_raw(p) });
        Ok(())
    });
}

unsafe fn live<'a, T: Handle>(p: *mut T) -> Checked<&'a mut T> {
    if !locked::<T>().contains(&(p as usize)) {
        return Err("null, freed or not a handle of this kind");
    }
    unsafe { get_mut(p) }
}

unsafe fn rigged<'a>(rig: *const Rig) -> Checked<&'a Rig> {
    unsafe { live(rig.cast_mut()) }.map(|r| &*r)
}

/// A pose and its rig, which must have a transform for every bone.
unsafe fn posed<'a>(pose: *const Pose, rig: *const Rig) -> Checked<(&'a mut Pose, &'a Rig)> {
    let rig = unsafe { rigged(rig) }?;
    let pose = unsafe { live(pose.cast_mut()) }?;
    if pose.bones.len() != rig.bone_count() {
        return Err("the pose is not of this rig as it now is");
    }
    Ok((pose, rig))
}

fn bone_of(rig: &Rig, bone: u32) -> Checked<usize> {
    let bone = bone as usize;
    if bone < rig.bone_count() { Ok(bone) } else { Err("no such bone") }
}

fn clip_of(rig: &Rig, clip: u32) -> Checked<usize> {
    let clip = clip as usize;
    if clip < rig.clips.len() { Ok(clip) } else { Err("no such clip") }
}

fn transform(t: GlyTransform) -> Checked<Transform> {
    Ok(Transform { pos: three(t.position)?, turn: turn(t.rotation)?, scale: three(t.scale)? })
}

fn place(p: GlyPlace) -> Checked<Place> {
    let scale = within(p.scale, 0.001, 1000.0, "a figure's scale must be 0.001 to 1000")?;
    Ok(Place { pos: three(p.position)?, yaw: angle(p.yaw)?, scale })
}

fn out_quat(q: Quat) -> GlyQuat {
    GlyQuat { x: q.x, y: q.y, z: q.z, w: q.w }
}

/// Reads a binary glTF file (`.glb`) held in `n` bytes, which are copied. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_load(bytes: *const u8, n: usize) -> *mut Rig {
    tried("gly_rig_load", null_mut(), || Ok(given(Rig::load(unsafe { slice(bytes, n) }?)?)))
}

/// An empty rig, to build with `gly_rig_add_bone` and `gly_rig_add_part`.
#[unsafe(no_mangle)]
pub extern "C" fn gly_rig_new() -> *mut Rig {
    given(Rig::default())
}

/// Frees a rig. NULL does nothing. Its poses stay yours to free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_free(rig: *mut Rig) {
    unsafe { freed("gly_rig_free", rig) }
}

/// How many times a second, 0 to 240, `gly_pose_sample` takes a new pose of this rig, so that a figure keeps its
/// characters in between: 12 is lively and calm. 0, as a rig begins, is every frame. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_set_rate(rig: *mut Rig, rate: f32) -> bool {
    done("gly_rig_set_rate", || {
        unsafe { live(rig) }?.rate = within(rate, 0.0, 240.0, "the rate must be 0 to 240")?;
        Ok(())
    })
}

/// Someone 1.8 tall, bare, of the usual detail.
#[unsafe(no_mangle)]
pub extern "C" fn gly_human_default() -> GlyHuman {
    let Human { height, build, skin, detail, .. } = Human::default();
    GlyHuman { height, build, skin: out3(skin), detail: detail as u32 }
}

fn human(h: &GlyHuman) -> Checked<Human> {
    Ok(Human {
        height: within(h.height, 0.8, 2.4, "a person is 0.8 to 2.4 high")?,
        build: within(h.build, 0.6, 1.6, "the build must be 0.6 to 1.6")?,
        skin: three(h.skin)?,
        wears: Vec::new(),
        detail: pick(&[Detail::Close, Detail::Usual, Detail::Far], h.detail, "no such detail")?,
    })
}

/// A rig of someone in `n` garments, at most 32, with a skeleton down to the fingers and the clips `idle`, `walk`,
/// `run`, `sneak`, `push`, `carry`, `crouch`, `sit` and `block`, which go round, and `jump`, `pick_up`, `attack`, `hit`
/// and `die`, which do not. It faces -y, and its rate is 12. Things hang on the bones `grip.L`, `grip.R`, `back`,
/// `belt.L`, `belt.R` and `head.top`; hair grows round `head.middle`, see `gly_human_measures`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_human_new(who: *const GlyHuman, wears: *const GlyGarment, n: usize) -> *mut Rig {
    tried("gly_human_new", null_mut(), || {
        let mut who = human(unsafe { get(who) }?)?;
        if n > 32 {
            return Err("more than 32 garments");
        }
        for g in unsafe { slice(wears, n) }? {
            let kind = pick(&WEARS, g.kind, "no such garment")?;
            who.wears.push(Garment { kind, color: three(g.color)?, material: material(g.material)? });
        }
        Ok(given(who.rig()))
    })
}

const WEARS: [Wear; 18] = {
    use Wear::*;
    [
        Under, Trousers, Shorts, Shirt, Dress, Skirt, Suspenders, Boots, Gloves, Vest, Armour, Coat, Robe, Belt, Cloak,
        Hat, Helmet, Hood,
    ]
};

/// Writes the radii of someone's head, for `gly_hair_cut`, and the speeds in units a second that their clips `walk` and
/// `run` are made for: play these faster or slower by how fast they really go. Each may be NULL. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_human_measures(
    who: *const GlyHuman,
    head: *mut GlyVec3,
    walk: *mut f32,
    run: *mut f32,
) -> bool {
    done("gly_human_measures", || {
        let who = human(unsafe { get(who) }?)?;
        if let Some(head) = unsafe { head.as_mut() } {
            *head = out3(who.head());
        }
        for (out, speed) in [walk, run].into_iter().zip(who.speeds()) {
            if let Some(out) = unsafe { out.as_mut() } {
                *out = speed;
            }
        }
        Ok(())
    })
}

/// Adds a bone under the bone `parent`, or under none if it is -1, and gives its index; -1 on bad input. Poses made
/// before no longer fit the rig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_add_bone(rig: *mut Rig, name: *const c_char, parent: i32, rest: GlyTransform) -> i32 {
    tried("gly_rig_add_bone", -1, || {
        let rig = unsafe { live(rig) }?;
        if name.is_null() {
            return Err("null text");
        }
        let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
        let parent = if parent == -1 { None } else { Some(bone_of(rig, parent as u32)?) };
        if rig.bone_count() >= BONES {
            return Err("too many bones");
        }
        Ok(rig.add_bone(&name, parent, transform(rest)?) as i32)
    })
}

/// Hangs a copy of the solids of a batch on a bone, modelled round that bone's joint. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_add_part(rig: *mut Rig, bone: u32, batch: *const Batch) -> bool {
    done("gly_rig_add_part", || {
        let rig = unsafe { live(rig) }?;
        let bone = bone_of(rig, bone)?;
        rig.add_part(bone, unsafe { get(batch) }?);
        Ok(())
    })
}

/// The index of the bone of this name, or -1: silently if there is none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_bone(rig: *const Rig, name: *const c_char) -> i32 {
    tried("gly_rig_bone", -1, || {
        let rig = unsafe { rigged(rig) }?;
        if name.is_null() {
            return Err("null text");
        }
        let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
        Ok(rig.bone(&name).map_or(-1, |b| b as i32))
    })
}

/// The index of the clip of this name, or -1: silently if there is none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_clip(rig: *const Rig, name: *const c_char) -> i32 {
    tried("gly_rig_clip", -1, || {
        let rig = unsafe { rigged(rig) }?;
        if name.is_null() {
            return Err("null text");
        }
        let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
        Ok(rig.clip(&name).map_or(-1, |c| c as i32))
    })
}

/// The length of a clip in seconds; 0 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_rig_duration(rig: *const Rig, clip: u32) -> f32 {
    tried("gly_rig_duration", 0.0, || {
        let rig = unsafe { rigged(rig) }?;
        Ok(rig.duration(clip_of(rig, clip)?))
    })
}

/// A new pose of a rig, at rest, yours until `gly_pose_free`. NULL on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_new(rig: *const Rig) -> *mut Pose {
    tried("gly_pose_new", null_mut(), || Ok(given(unsafe { rigged(rig) }?.rest())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_free(pose: *mut Pose) {
    unsafe { freed("gly_pose_free", pose) }
}

/// Puts every bone back as the rig was built, and fits the pose to a rig that has grown.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_rest(pose: *mut Pose, rig: *const Rig) -> bool {
    done("gly_pose_rest", || {
        let rig = unsafe { rigged(rig) }?;
        *unsafe { live(pose) }? = rig.rest();
        Ok(())
    })
}

/// Sets the pose to what a clip shows `time` seconds in, going round if `looped` and held at the ends if not.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_sample(pose: *mut Pose, rig: *const Rig, clip: u32, time: f32, looped: bool) -> bool {
    done("gly_pose_sample", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        sane(&[time])?;
        *pose = rig.sample(clip_of(rig, clip)?, time, looped);
        Ok(())
    })
}

/// Moves a pose `weight` (0 to 1) of the way to `other`, a pose of the same rig: all of it if `from` is -1, else only
/// that bone and what hangs on it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_blend(
    pose: *mut Pose,
    other: *const Pose,
    weight: f32,
    rig: *const Rig,
    from: i32,
) -> bool {
    done("gly_pose_blend", || {
        // Copied first: the two may be one.
        let other = unsafe { posed(other, rig) }?.0.clone();
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let weight = within(weight, 0.0, 1.0, "a weight must be 0 to 1")?;
        let from = if from == -1 { None } else { Some(bone_of(rig, from as u32)?) };
        pose.blend(&other, weight, rig, from);
        Ok(())
    })
}

/// Writes where a bone is in its parent.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_get(pose: *const Pose, rig: *const Rig, bone: u32, out: *mut GlyTransform) -> bool {
    done("gly_pose_get", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let t = pose.bones[bone_of(rig, bone)?];
        let out = unsafe { get_mut(out) }?;
        *out = GlyTransform { position: out3(t.pos), rotation: out_quat(t.turn), scale: out3(t.scale) };
        Ok(())
    })
}

/// Sets where a bone is in its parent. The rotation is made of unit length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_set(pose: *mut Pose, rig: *const Rig, bone: u32, to: GlyTransform) -> bool {
    done("gly_pose_set", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let bone = bone_of(rig, bone)?;
        pose.bones[bone] = transform(to)?;
        Ok(())
    })
}

/// Gives a hand of a rig of `gly_human_new`, the left one (0) or the right (1), the shape of a `GlyGrip`. False on bad
/// input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_hand(pose: *mut Pose, rig: *const Rig, side: u32, grip: u32) -> bool {
    use Grip::*;
    const GRIPS: [Grip; 12] = [Open, Relaxed, Fist, HalfFist, Hold, Pinch, Point, Victory, Cup, Push, Reach, Claw];
    done("gly_pose_hand", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let side = pick(&[Side::Left, Side::Right], side, "a side is 0 or 1")?;
        human::hand(rig, pose, side, pick(&GRIPS, grip, "no such grip")?);
        Ok(())
    })
}

/// Turns back every joint of someone made by `gly_human_new` that `gly_pose_set` or `gly_pose_reach` has bent further
/// than it goes. False on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_hold(pose: *mut Pose, rig: *const Rig) -> bool {
    done("gly_pose_hold", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        rig.hold(pose);
        Ok(())
    })
}

/// Two bone IK: turns the parent and grandparent of the bone `end` so that it comes to `target`, the middle joint bent
/// towards `pole`, both points in the world. False on bad input, or if the bone has no such two above it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_reach(
    pose: *mut Pose,
    rig: *const Rig,
    at: GlyPlace,
    end: u32,
    target: GlyVec3,
    pole: GlyVec3,
) -> bool {
    done("gly_pose_reach", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let end = bone_of(rig, end)?;
        let reached = rig.reach(pose, &place(at)?, end, three(target)?, three(pole)?);
        if reached { Ok(()) } else { Err("the bone has no limb of two above it to reach with") }
    })
}

/// Writes where a bone of a posed figure is in the world, and how it is turned: for what it holds or wears.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_bone_at(
    pose: *const Pose,
    rig: *const Rig,
    at: GlyPlace,
    bone: u32,
    position: *mut GlyVec3,
    rotation: *mut GlyQuat,
) -> bool {
    done("gly_pose_bone_at", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let world = rig.bone_at(pose, &place(at)?, bone_of(rig, bone)?);
        let (_, turn, pos) = world.to_scale_rotation_translation();
        let (position, rotation) = (unsafe { get_mut(position) }?, unsafe { get_mut(rotation) }?);
        *position = out3(pos);
        // A bone scaled to nothing has no rotation to give.
        *rotation = out_quat(if turn.is_finite() { turn } else { Quat::IDENTITY });
        Ok(())
    })
}

/// Models the rig as posed into a batch, standing at `at`. False, and nothing added, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_draw(pose: *const Pose, rig: *const Rig, at: GlyPlace, batch: *mut Batch) -> bool {
    done("gly_pose_draw", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let at = place(at)?;
        solid(unsafe { get_mut(batch) }?, |b| rig.draw(pose, &at, b))
    })
}

/// `gly_pose_draw`, but bent on the graphics card from a model kept there, which spares the processor nearly all of it:
/// for crowds. The batch does not get the solids themselves, so no coat grows on them. It is for the layers of moving
/// things: a batch loaded as the world shows none. False, and nothing added, on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_pose_draw_instanced(
    pose: *const Pose,
    rig: *const Rig,
    at: GlyPlace,
    batch: *mut Batch,
) -> bool {
    done("gly_pose_draw_instanced", || {
        let (pose, rig) = unsafe { posed(pose, rig) }?;
        let at = place(at)?;
        let batch = unsafe { get_mut(batch) }?;
        let before = batch.instances.len();
        rig.draw_instanced(pose, &at, batch);
        if batch.instances[before..].iter().all(|i| i.joints.iter().all(|j| j.is_finite())) {
            return Ok(());
        }
        batch.instances.truncate(before);
        Err("these numbers make no finite shape")
    })
}

// --- Reloading ---

/// Watches files for changes, so that a game can read them again while it runs. Free it with `gly_watch_free`.
#[unsafe(no_mangle)]
pub extern "C" fn gly_watch_new() -> *mut Watch {
    given(Watch::default())
}

/// Frees it. NULL does nothing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_watch_free(watch: *mut Watch) {
    unsafe { freed("gly_watch_free", watch) }
}

/// Watches the file at `path`, which need not exist yet, and gives its number, from 0. Call it before first reading the
/// file, or a change between the two is missed. -1 on bad input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_watch_add(watch: *mut Watch, path: *const c_char) -> i32 {
    tried("gly_watch_add", -1, || {
        let (watch, path) = (unsafe { live(watch) }?, unsafe { plain(path) }?);
        if path.is_empty() {
            return Err("an empty path");
        }
        i32::try_from(watch.add(path)).map_err(|_| "too many files")
    })
}

/// The number of a file that has changed and is no longer being written: call it each frame until it gives -1. -1,
/// silently, when there is none, and on a bad handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gly_watch_next(watch: *mut Watch) -> i32 {
    tried("gly_watch_next", -1, || {
        let next = unsafe { live(watch) }?.next_changed();
        Ok(next.and_then(|n| i32::try_from(n).ok()).unwrap_or(-1))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn bad_emitters_are_refused_and_good_ones_burn() {
        unsafe {
            let mut def = std::mem::zeroed::<GlyEmitterDef>();
            assert!(gly_emitter_new(&def, 1).is_null() && gly_emitter_new(null(), 1).is_null());
            assert!(!gly_emitter_preset(5, UP, ONE, &mut def) && !gly_emitter_preset(0, UP, NONE, &mut def));
            assert!(!gly_emitter_preset(0, NAN, ONE, &mut def) && !gly_emitter_preset(0, UP, ONE, null_mut()));
            // Every kind passes its own check.
            for kind in (0..5).rev() {
                assert!(gly_emitter_preset(kind, UP, ONE, &mut def));
                let e = gly_emitter_new(&def, 1);
                assert!(!e.is_null());
                gly_emitter_free(e);
            }
            let fire = gly_emitter_new(&def, 1);
            for bad in [
                GlyEmitterDef { shape: 4, ..def },
                GlyEmitterDef { meets: 4, ..def },
                GlyEmitterDef { rate: f32::NAN, ..def },
                GlyEmitterDef { life_min: 0.0, ..def },
                GlyEmitterDef { position: NAN, ..def },
                GlyEmitterDef { chars: [0; 16], ..def },
                GlyEmitterDef { chars: [7; 16], ..def },
                GlyEmitterDef { most: 5001, ..def },
                GlyEmitterDef { light_radius: 33.0, ..def },
            ] {
                assert!(!gly_emitter_set(fire, &bad) && gly_emitter_new(&bad, 1).is_null());
            }
            assert!(gly_emitter_set(fire, &GlyEmitterDef { chars: [b'*' as c_char; 16], ..def }));
            let mut lamp = std::mem::zeroed::<GlyLamp>();
            assert!(!gly_emitter_lamp(fire, &mut lamp) && gly_emitter_burst(fire, 9) && !gly_emitter_burst(fire, 5001));
            for _ in 0..30 {
                assert!(gly_emitter_step(null_mut(), fire, 0.02));
            }
            assert!(!gly_emitter_step(null_mut(), fire, -1.0) && !gly_emitter_step(null_mut(), null_mut(), 0.1));
            assert!(gly_emitter_lamp(fire, &mut lamp) && lamp.color.x > 0.1 && !gly_emitter_lamp(fire, null_mut()));
            let b = gly_batch_new();
            assert!(gly_emitter_draw(fire, b) && !(*b).soft.is_empty() && !gly_emitter_draw(fire, null_mut()));
            // Emitters and batches do not pass for one another.
            gly_emitter_free(b.cast());
            gly_batch_free(fire.cast());
            assert!(!gly_emitter_draw(b.cast(), b) && gly_emitter_draw(fire, b));
            gly_batch_free(b);
            gly_emitter_free(fire);
            gly_emitter_free(fire);
            gly_emitter_free(null_mut());
            assert!(!gly_emitter_step(null_mut(), fire, 0.1));
        }
    }

    #[test]
    fn bad_coats_are_refused_and_good_ones_grow() {
        unsafe {
            let b = gly_batch_new();
            assert!(gly_batch_blob(b, UP, ONE, 0.0, ONE, 4));
            let bare = gly_batch_index_count(b);
            let good = gly_coat_default();
            let fur = good.fur;
            let scales = GlyCoat { kind: 1, fur: GlyFur { length: 0.22, thick: 0.15, ..fur }, ..good };
            for bad in [
                GlyCoat { kind: 2, ..good },
                GlyCoat { clump: 1.5, ..good },
                GlyCoat { fur: GlyFur { density: 1e6, ..fur }, ..good },
                GlyCoat { fur: GlyFur { lie: NAN, ..fur }, ..good },
                // Too many rows, and too many scales in a few of them.
                GlyCoat { fur: GlyFur { length: 1e-6, ..fur }, ..scales },
                GlyCoat { fur: GlyFur { thick: 1e-6, ..fur }, ..scales },
            ] {
                assert!(gly_coat_new(b, 0, &bad).is_null());
            }
            assert!(gly_coat_new(b, 1, &good).is_null() && gly_coat_new(b, bare + 3, &good).is_null());
            assert!(gly_coat_new(null(), 0, &good).is_null() && gly_coat_new(b, 0, null()).is_null());
            for def in [good, scales] {
                let coat = gly_coat_new(b, 0, &def);
                assert!(!gly_coat_grow(coat, b, bare, 0.02, NONE) && !gly_coat_grow(coat, b, 1, 0.02, NONE));
                assert!(!gly_coat_grow(coat, b, 0, -1.0, NONE) && !gly_coat_grow(coat, b, 0, 0.02, NAN));
                assert!(!gly_coat_grow(coat, null_mut(), 0, 0.02, NONE));
                assert_eq!(gly_batch_index_count(b), bare);
                assert!(gly_coat_grow(coat, b, 0, 0.02, ONE) && gly_batch_index_count(b) > bare);
                let (grow, all) = (gly_coat_grow_instanced, gly_batch_index_count(b));
                assert!(!grow(coat, b, all, 0.02, NONE) && !grow(coat, b, 1, 0.02, NONE));
                assert!(!grow(coat, b, 0, -1.0, NONE) && !grow(coat, b, 0, 0.02, NAN));
                assert!(!grow(coat, null_mut(), 0, 0.02, NONE) && !grow(null_mut(), b, 0, 0.02, NONE));
                assert!((*b).coats.is_empty() && grow(coat, b, 0, 0.02, ONE) && (*b).coats.len() == 1);
                assert_eq!(gly_batch_index_count(b), all);
                gly_hair_free(coat.cast());
                gly_coat_free(coat);
                gly_coat_free(coat);
                assert!(!gly_coat_grow(coat, b, 0, 0.02, NONE) && !grow(coat, b, 0, 0.02, NONE));
                gly_batch_clear(b);
                assert!(gly_batch_blob(b, UP, ONE, 0.0, ONE, 4));
            }
            gly_coat_free(null_mut());
            gly_batch_free(b);
        }
    }

    #[test]
    fn bad_cuts_and_zones_are_refused_and_good_ones_grow() {
        unsafe {
            let b = gly_batch_new();
            let good = gly_cut_default();
            let head = GlyVec3 { x: 0.16, y: 0.16, z: 0.2 };
            for bad in [
                GlyCut { length: -1.0, ..good },
                GlyCut { length: 21.0, ..good },
                GlyCut { fringe: 1.5, ..good },
                GlyCut { part: f32::NAN, ..good },
                GlyCut { tie: 4, ..good },
                GlyCut { tails: 0, ..good },
                GlyCut { tails: 13, ..good },
                GlyCut { aside: -1.5, ..good },
                GlyCut { sides: 2.0, ..good },
                GlyCut { up: f32::NAN, ..good },
                GlyCut { knot: f32::INFINITY, ..good },
            ] {
                assert!(gly_hair_cut(head, UP, &bad, 90).is_null());
            }
            assert!(gly_hair_cut(NONE, UP, &good, 90).is_null() && gly_hair_cut(head, NAN, &good, 90).is_null());
            assert!(gly_hair_cut(head, UP, null(), 90).is_null() && gly_hair_cut(head, UP, &good, 0).is_null());
            let mut cut = good;
            assert!(!gly_cut_named(c"mullet".as_ptr(), &mut cut) && !gly_cut_named(null(), &mut cut));
            assert!(!gly_cut_named(c"bob".as_ptr(), null_mut()));
            let level = GlyQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
            for name in [c"half up", c"double braid", c"bun", c"parted", c"curly", c"mohawk", c"box braids"] {
                assert!(gly_cut_named(name.as_ptr(), &mut cut));
                // The least and the most locks, and a face that looks nowhere level.
                for locks in [1, 2000] {
                    let hair = gly_hair_cut(head, UP, &cut, locks);
                    let before = gly_batch_index_count(b);
                    assert!(gly_hair_step(hair, 0.02, UP, level, ONE, null(), 0));
                    assert!(gly_hair_draw(hair, b, ONE, ONE, 4) && gly_batch_index_count(b) > before);
                    gly_hair_free(hair);
                }
            }
            let full = gly_beard_default();
            for bad in [
                GlyBeard { length: 21.0, ..full },
                GlyBeard { cheeks: -0.1, ..full },
                GlyBeard { moustache: f32::NAN, ..full },
            ] {
                assert!(gly_hair_beard(head, UP, &bad, 60).is_null());
            }
            assert!(gly_hair_beard(NONE, UP, &full, 60).is_null() && gly_hair_beard(head, UP, null(), 60).is_null());
            let mut beard = full;
            assert!(!gly_beard_named(c"bob".as_ptr(), &mut beard) && !gly_beard_named(c"full".as_ptr(), null_mut()));
            for name in [c"stubble", c"long"] {
                assert!(gly_beard_named(name.as_ptr(), &mut beard));
                for locks in [1, 2000] {
                    let hair = gly_hair_beard(head, UP, &beard, locks);
                    let before = gly_batch_index_count(b);
                    assert!(gly_hair_step(hair, 0.02, UP, level, ONE, null(), 0));
                    assert!(gly_hair_draw(hair, b, ONE, ONE, 4) && gly_batch_index_count(b) > before);
                    gly_hair_free(hair);
                }
            }
            gly_batch_clear(b);

            assert!(gly_batch_blob(b, UP, ONE, 0.0, ONE, 4));
            let mut coat = gly_coat_default();
            assert!(!gly_coat_named(c"bald".as_ptr(), 1.0, &mut coat));
            assert!(!gly_coat_named(c"long".as_ptr(), 0.0, &mut coat));
            for (pelt, height) in [(c"soft", 0.04), (c"shaggy", 100.0)] {
                assert!(gly_coat_named(pelt.as_ptr(), height, &mut coat) && fur_of(&coat.fur).is_ok());
            }
            assert!(gly_coat_named(c"long".as_ptr(), 1.0, &mut coat) && coat.fur.length > 0.1);
            let zone = GlyZone { centre: UP, reach: 0.5, lie: ONE, length: 2.0 };
            let zoned = |z: GlyZone| gly_coat_new_zoned(b, 0, &coat, &z, 1);
            assert!(zoned(GlyZone { reach: 0.0, ..zone }).is_null() && zoned(GlyZone { lie: NAN, ..zone }).is_null());
            assert!(gly_coat_new_zoned(b, 0, &coat, null(), 1).is_null());
            assert!(gly_coat_new_zoned(b, 0, &coat, &zone, 257).is_null());
            let grown = zoned(zone);
            assert!(gly_coat_grow(grown, b, 0, 0.02, NONE));
            gly_coat_free(grown);
            gly_batch_free(b);
        }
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
                gly_hair_set_rate(hair, 12.0)
                    && !gly_hair_set_rate(hair, f32::NAN)
                    && !gly_hair_step(hair, -1.0, UP, level, ONE, &head, 1)
                    && !gly_hair_step(hair, 0.1, NAN, level, ONE, null(), 0)
            );
            assert!(!gly_hair_step(hair, 0.1, UP, level, GlyVec3 { x: 51.0, ..NONE }, null(), 0));
            assert!(gly_hair_draw(hair, b, ONE, ONE, 4) && gly_batch_index_count(b) > 0);
            assert!(!gly_hair_draw(hair, b, ONE, ONE, 12) && !gly_hair_draw(null(), b, ONE, ONE, 4));
            // Hair, batches and rigs do not pass for one another.
            let rig = gly_rig_new();
            gly_batch_free(hair.cast());
            gly_rig_free(hair.cast());
            gly_hair_free(b.cast());
            gly_hair_free(rig.cast());
            assert!(!gly_hair_set_style(rig.cast(), &style) && !gly_hair_draw(b.cast(), b, ONE, ONE, 4));
            assert!(gly_hair_draw(hair, b, ONE, ONE, 4), "a refused free took something");
            gly_rig_free(rig);
            gly_hair_free(hair);
            gly_hair_free(hair);
            assert!(!gly_hair_step(hair, 0.02, UP, level, ONE, null(), 0));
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
            let odd = [GlyVertex { material: 12, ..v[0] }];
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
            assert!(!gly_batch_sprig(b, NONE, 65, 1.0, 0.0, 0.1, ONE, -1.0, true));
            assert!(!gly_batch_plant(b, 4, NONE, 1.0, 1, ONE) && !gly_batch_plant(b, 3, NONE, 33.0, 1, ONE));
            // Where a unit is less than a number can tell, a trunk has no shape.
            let far = GlyVec3 { x: LIMIT, y: LIMIT, z: LIMIT };
            assert!(!gly_batch_plant(b, 3, far, 0.1, 1, ONE));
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
            assert!(loadable(&*b, None).is_ok());
            assert!(gly_batch_glyph(b, GlyVec3 { x: -1.0, ..NONE }, 65, 1.0, 0.0, 0.0, ONE));
            // Too far from the origin for a whole world, not for a chunk of a streamed one.
            assert!(loadable(&*b, None).is_err() && addable(&*b, None).is_ok());
            assert!(gly_batch_glyph(b, GlyVec3 { x: 6000.0, ..NONE }, 65, 1.0, 0.0, 0.0, ONE));
            assert!(addable(&*b, None).is_err());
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
    fn bad_zones_layers_and_overlaps_are_refused() {
        unsafe {
            let p = gly_physics_new(NONE);
            let good = gly_body_def_default();
            let still = good.rotation;
            let size = out3(Vec3::splat(0.5));
            for (shape, size, position, rotation) in [
                (3, size, NONE, still),
                (0, NONE, NONE, still),
                (0, size, NAN, still),
                (0, size, NONE, GlyQuat::default()),
            ] {
                assert_eq!(gly_zone_add(p, shape, size, position, rotation), GLY_NO_BODY);
                assert_eq!(gly_overlap(p, shape, size, position, rotation, !0, null_mut(), 0), 0);
            }
            assert_eq!(gly_zone_add(null_mut(), 0, size, NONE, still), GLY_NO_BODY);
            assert_eq!(gly_overlap(null_mut(), 0, size, NONE, still, !0, null_mut(), 0), 0);

            let zone = gly_zone_add(p, 0, size, NONE, still);
            let balls = [gly_body_add(p, &good), gly_body_add(p, &good)];
            assert!(!gly_character_move(p, zone, ONE, 0.1, null_mut()));
            assert!(!gly_body_set_layers(p, GLY_NO_BODY, 1, 1) && !gly_body_set_layers(null_mut(), zone, 1, 1));
            assert!(gly_body_set_layers(p, zone, !0, !0));
            assert!(gly_physics_step(p, 0.02));

            let mut visit = GlyVisit { zone: 0, body: 0, entered: false };
            assert!(!gly_next_visit(p, null_mut()) && !gly_next_visit(null_mut(), &mut visit));
            assert!(gly_next_visit(p, &mut visit) && visit.zone == zone && visit.entered);
            assert!(gly_next_visit(p, &mut visit) && !gly_next_visit(p, &mut visit));

            let mut ids = [7u64; 2];
            assert_eq!(gly_overlap(p, 0, size, NONE, still, !0, null_mut(), 1), 0);
            assert_eq!(gly_overlap(p, 0, size, NONE, still, !0, null_mut(), 0), 2);
            assert_eq!(gly_overlap(p, 0, size, NONE, still, !0, ids.as_mut_ptr(), 1), 2);
            assert_eq!(ids, [balls[0], 7]);
            assert_eq!(gly_overlap(p, 0, size, NONE, still, 0, ids.as_mut_ptr(), 2), 0);

            let mut hit = GlyHit { body: 0, distance: 0.0, normal: NONE };
            let down = GlyVec3 { z: -1.0, ..NONE };
            let above = GlyVec3 { z: 3.0, ..NONE };
            assert!(gly_ray_cast_layers(p, above, down, 9.0, !0, &mut hit) && hit.body != zone);
            assert!(!gly_ray_cast_layers(p, above, down, 9.0, 0, &mut hit));
            assert!(!gly_ray_cast_layers(p, above, NONE, 9.0, !0, &mut hit));
            assert!(!gly_ray_cast_layers(p, above, down, 9.0, !0, null_mut()));

            let (mut at, mut turned) = (NONE, still);
            assert!(gly_body_smooth_transform(p, balls[0], &mut at, &mut turned));
            assert!(!gly_body_smooth_transform(p, balls[0], null_mut(), &mut turned));
            assert!(!gly_body_smooth_transform(p, 12345, &mut at, &mut turned));
            let batch = gly_batch_new();
            assert!(!gly_cloth_draw_smooth(p, balls[0], batch, ONE, 4));
            assert!(!gly_cloth_draw_smooth(p, balls[0], null_mut(), ONE, 4));
            let cloth = gly_cloth_add(p, &gly_cloth_def_default());
            assert!(!gly_cloth_draw_smooth(p, cloth, batch, ONE, 12));
            assert!(gly_cloth_draw_smooth(p, cloth, batch, ONE, 4) && !(*batch).vertices.is_empty());
            gly_batch_free(batch);
            gly_physics_free(p);
        }
    }

    #[test]
    fn bad_joints_are_refused_and_extremes_do_not_crash() {
        unsafe {
            let p = gly_physics_new(NONE);
            let ball = gly_body_add(p, &gly_body_def_default());
            let massless = gly_body_add(p, &GlyBodyDef { density: 0.0, position: ONE, ..gly_body_def_default() });
            let good = GlyJoint { body: ball, limited: 1, high: 1.0, ..gly_joint_default() };
            for bad in [
                gly_joint_default(),
                GlyJoint { to: ball, ..good },
                GlyJoint { to: 12345, ..good },
                GlyJoint { kind: 4, ..good },
                GlyJoint { kind: GlyJointKind::Ball as u32, ..good },
                GlyJoint { at: NAN, ..good },
                GlyJoint { axis: NAN, ..good },
                GlyJoint { axis: NONE, ..good },
                GlyJoint { limited: 2, ..good },
                GlyJoint { low: 2.0, ..good },
                GlyJoint { high: 4.0, ..good },
                GlyJoint { high: f32::NAN, ..good },
            ] {
                assert_eq!(gly_joint_add(p, &bad), GLY_NO_JOINT);
            }
            assert_eq!(gly_joint_add(null_mut(), &good), GLY_NO_JOINT);
            assert_eq!(gly_joint_add(p, null()), GLY_NO_JOINT);

            let hinge = gly_joint_add(p, &good);
            let slider = gly_joint_add(p, &GlyJoint { kind: 3, to: massless, limited: 0, ..good });
            let welded = gly_joint_add(p, &GlyJoint { kind: 0, body: massless, limited: 0, ..good });
            assert!(hinge != GLY_NO_JOINT && slider != GLY_NO_JOINT && welded != GLY_NO_JOINT);
            assert!(!gly_joint_motor_speed(p, welded, 1.0, 1.0) && !gly_joint_motor_off(p, welded));
            assert!(!gly_joint_motor_speed(p, hinge, f32::NAN, 1.0));
            assert!(!gly_joint_motor_speed(p, hinge, 1.0, -1.0));
            assert!(!gly_joint_motor_position(p, hinge, f32::INFINITY, 1.0));
            assert!(!gly_joint_motor_position(p, hinge, 1.0, f32::NAN));
            assert!(!gly_joint_motor_speed(null_mut(), hinge, 1.0, 1.0) && !gly_joint_remove(p, GLY_NO_JOINT));
            assert!(gly_joint_motor_speed(p, hinge, LIMIT, LIMIT) && gly_joint_motor_position(p, slider, LIMIT, LIMIT));
            for _ in 0..120 {
                assert!(gly_physics_step(p, 0.05));
            }
            assert!(gly_joint_motor_off(p, hinge) && gly_joint_remove(p, hinge) && !gly_joint_remove(p, hinge));
            gly_physics_free(p);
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
            assert!(!gly_cloth_draw(p, ball, batch, ONE, 4) && !gly_cloth_draw(p, cloth, batch, ONE, 12));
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
    fn no_menu_call_without_an_app_crashes() {
        let (app, s) = (null_mut(), c"a".as_ptr());
        let style = GlyUiStyle { size: 22.0, text: ONE, back: NONE, field: NONE, focus: NONE, lit: ONE };
        let place = GlyVec2 { x: 0.5, y: 0.5 };
        unsafe {
            assert!(!gly_ui_begin(app) && !gly_ui_end(app) && !gly_ui_style(app, &style));
            assert!(!gly_ui_panel(app, place, 10) && !gly_ui_panel_end(app));
            assert!(!gly_ui_row(app, 2) && !gly_ui_row_end(app) && !gly_ui_column(app) && !gly_ui_column_end(app));
            assert!(!gly_ui_label(app, s) && !gly_ui_button(app, s) && !gly_ui_checkbox(app, s, null_mut()));
            assert!(!gly_ui_slider(app, s, null_mut(), 0.0, 1.0, 0.0));
            assert!(!gly_ui_list(app, s, null(), 0, null_mut(), 1) && !gly_ui_text(app, s, null_mut(), 8));
            assert!(!gly_ui_back(app) && !gly_ui_wants_mouse(app) && !gly_ui_wants_keys(app));
        }
    }

    #[test]
    fn a_text_field_keeps_within_its_buffer() {
        use crate::app::Stroke;
        let mut ui = Ui::default();
        // One frame with a panel that holds the field alone, which has the focus from the second on.
        let mut frame = 0;
        let mut run = |strokes: &[Stroke], buffer: &mut [u8], capacity: usize| {
            frame += 1;
            let screen = vec2(1280.0, 720.0);
            let pad = PadState::default();
            ui.start(&Controls {
                frame,
                dt: 0.02,
                screen,
                mouse: Vec2::ZERO,
                wheel: 0.0,
                clicked: false,
                held: false,
                pad,
                strokes,
            });
            ui.open_panel(vec2(0.5, 0.5), 20).unwrap();
            let changed = unsafe { edit(&mut ui, "name", buffer.as_mut_ptr().cast(), capacity) };
            ui.close(Part::Panel).unwrap();
            ui.finish(&mut Batch::default()).unwrap();
            changed
        };
        assert!(run(&[], &mut b"abc".to_owned(), 3).is_err() && run(&[], &mut [0], 0).is_err());
        let mut latin = *b"\xfc\0";
        assert!(run(&[], &mut latin, 2).is_err() && latin == *b"\xfc\0");
        let mut full = *b"\xc3\xbc\0";
        run(&[], &mut full, 3).unwrap();
        assert_eq!(run(&[Stroke::Char(b'a')], &mut full, 3), Ok(false));
        assert_eq!(full, *b"\xc3\xbc\0");
        let mut room = *b"\xc3\xbc\0??";
        assert_eq!(run(&[Stroke::Char(b'a'), Stroke::Char(b'b')], &mut room, 4), Ok(true));
        assert_eq!(room, *b"\xc3\xbca\0?");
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
            let mut key = 0;
            assert!(!gly_add_chunk(null_mut(), null(), &mut key) && !gly_remove_chunk(null_mut(), 0));
            assert!(gly_sound_new(null(), 4).is_null() && gly_sound_new([f32::NAN].as_ptr(), 1).is_null());
            gly_sound_free(null_mut());
        }
        let header = include_str!("../include/glyphlight.h");
        assert!(header.contains("#define GLY_NO_BODY UINT64_MAX") && GLY_NO_BODY == u64::MAX);
        assert!(header.contains(&format!("#define GLY_SAMPLE_RATE {}\n", crate::audio::RATE)));
        let good = gly_look_default();
        let old = Look { fog: 0.5, wash: 0.5, lamps: 40, ..Look::default() };
        assert!(look(&good, old).is_ok_and(|l| (l.fog, l.wash, l.lamps) == (1.0, 0.5, 40)));
        assert!(look(&GlyLook { fog: -1.0, ..good }, old).is_err());
        assert!(grain(0.7).is_ok() && grain(0.1).is_err() && grain(f32::NAN).is_err());
        assert!(wash(1.0).is_ok() && wash(1.1).is_err() && wash(f32::NAN).is_err());
        assert!(figures(1.0, 1.0, 0.0).is_ok() && figures(1.0, 1.0, 2.0).is_err() && figures(0.1, 1.0, 0.0).is_err());
        assert!(stroke(0.5).is_ok() && stroke(0.1).is_err() && stroke(f32::NAN).is_err());
        assert!(parted(5.0, -3.0, 4.0, 0.0).is_ok() && parted(0.0, 0.0, 0.0, -1.0).is_err());
        assert!(parted(f32::NAN, 0.0, 0.0, 1.0).is_err() && parted(0.0, 0.0, f32::INFINITY, 1.0).is_err());
        assert!(angle(-3.9).is_ok() && angle(f32::INFINITY).is_err());
        let one = GlyVec3 { x: 1.0, y: 1.0, z: 1.0 };
        let good = GlySky { toward: one, direct: one, open: one, face: 0.0, clouds: 1.0 };
        assert!(sky(&good).is_ok() && sky(&GlySky { face: 2.0, ..good }).is_err());
        assert!(sky(&GlySky { toward: GlyVec3 { x: f32::NAN, ..one }, ..good }).is_err());
        let calm = GlyWeather { rain: 0.0, snow: 0.0, wet: 0.0, white: 1.0, wind: GlyVec2 { x: -2.0, y: 0.0 } };
        assert!(weather(&calm).is_ok() && weather(&GlyWeather { rain: -0.1, ..calm }).is_err());
        assert!(weather(&GlyWeather { wind: GlyVec2 { x: 0.0, y: f32::INFINITY }, ..calm }).is_err());
        assert!(shown_share(0.0).is_ok() && shown_share(1.1).is_err() && shown_share(f32::NAN).is_err());
        assert!(glow_light(8.0).is_ok() && glow_light(8.1).is_err() && glow_light(f32::NAN).is_err());
        assert!(heights(-200.0, 300.0).is_ok());
        for (low, high) in [(1.0, 1.0), (2.0, 1.0), (f32::NAN, 1.0), (0.0, f32::INFINITY), (-2e6, 0.0)] {
            assert!(heights(low, high).is_err(), "{low} {high}");
        }
        assert!(shafts(4.0).is_ok() && shafts(-0.1).is_err() && shafts(f32::NAN).is_err());
        assert!(opening(1.0, 2.0, 9.0, 4.0, 1.0).is_ok() && opening(1.0, 2.0, -1.0, 4.0, 1.0).is_err());
        assert!(opening(f32::NAN, 0.0, 1.0, 1.0, 0.0).is_err() && opening(0.0, 0.0, 1.0, 1.0, 1.5).is_err());
        assert!(force(1.0).is_ok() && force(1.1).is_err() && force(f32::NAN).is_err());
        let torch = GlyLamp { at: one, radius: 32.0, color: one };
        assert!(lamp(&torch).is_ok() && lamp(&GlyLamp { radius: 33.0, ..torch }).is_err());
        assert!(lamp(&GlyLamp { at: GlyVec3 { x: f32::NAN, ..one }, ..torch }).is_err());
        let tip = GlyCursorGlyph { offset: GlyVec2 { x: 0.0, y: 0.0 }, ch: 65, size: 20.0, angle: 0.0, color: one };
        assert!(cursor_glyph(&tip).is_ok() && cursor_glyph(&GlyCursorGlyph { ch: 7, ..tip }).is_err());
        assert!(cursor_glyph(&GlyCursorGlyph { size: 0.0, ..tip }).is_err());
        unsafe {
            assert!(!gly_set_lamps(null_mut(), null(), 0) && !gly_set_cursor(null_mut(), null(), 0));
            assert!(!gly_set_lamp_limit(null_mut(), 40));
            assert!(
                !gly_set_deep(null_mut(), true)
                    && !gly_set_shafts(null_mut(), 1.0)
                    && !gly_set_glow_light(null_mut(), 1.0)
                    && !gly_set_glow_shadows(null_mut(), true)
                    && !gly_set_heights(null_mut(), 0.0, 1.0)
            );
            assert!(!gly_set_open(null_mut(), 0.0, 0.0, 1.0, 1.0, 1.0));
            assert!(!gly_set_shadows(null_mut(), true));
            assert!(!gly_set_plants(null_mut(), true) && !gly_set_walkers(null_mut(), null(), 0));
            assert!(!gly_ripple(null_mut(), one, 1.0));
        }
    }

    #[test]
    fn bad_grids_are_refused_and_good_ones_searched() {
        let at = |x, y| GlyVec2 { x, y };
        for size in [0.0, -1.0, 1001.0, f32::NAN] {
            assert!(gly_grid_new(size).is_null(), "{size}");
        }
        let grid = gly_grid_new(1.0);
        // Three open, the middle one of the row above walled off.
        let open = GlyCell { height: 0.0, cost: 1 };
        let shut = GlyCell { cost: 0, ..open };
        let ground = [open, shut, open, open, open, open];
        let set = |x, width, height, cells: *const GlyCell| unsafe { gly_grid_set(grid, x, 0, width, height, cells) };
        assert!(set(0, 3, 2, ground.as_ptr()));
        assert!(set(0, 0, 2, null()), "no cells are no error");
        assert!(!set(0, 3, 2, null()));
        assert!(!set(0, usize::MAX, 2, ground.as_ptr()));
        assert!(!set(1 << 30, 3, 2, ground.as_ptr()));
        assert!(!set(i32::MIN, 3, 2, ground.as_ptr()));
        for bad in [GlyCell { cost: 256, ..open }, GlyCell { height: f32::NAN, ..open }] {
            // The good cell before it is not written either.
            assert!(!set(0, 2, 1, [shut, bad].as_ptr()));
        }

        let mut points = [GlyVec3::default(); 8];
        let mut count = 99;
        let out = points.as_mut_ptr();
        let find = |to, step, limit, points, capacity, count: *mut usize| unsafe {
            gly_grid_find(grid, at(0.5, 0.5), to, step, limit, points, capacity, count)
        };
        let refused = GlyRoute::Refused as u32;
        assert_eq!(find(at(f32::NAN, 0.5), 0.0, 100, out, 8, &mut count), refused);
        assert_eq!(find(at(2.5, 0.5), -1.0, 100, out, 8, &mut count), refused);
        assert_eq!(find(at(2.5, 0.5), f32::NAN, 100, out, 8, &mut count), refused);
        assert_eq!(find(at(2.5, 0.5), 0.0, (1 << 22) + 1, out, 8, &mut count), refused);
        assert_eq!(find(at(2.5, 0.5), 0.0, 100, out, 8, null_mut()), refused);
        assert_eq!(find(at(2.5, 0.5), 0.0, 100, null_mut(), 8, &mut count), refused);
        assert_eq!(count, 99);

        assert_eq!(find(at(2.5, 0.5), 0.0, 100, out, 8, &mut count), GlyRoute::Found as u32);
        assert!(count > 2 && points[0].x == 0.5 && points[count - 1].x == 2.5, "{count}");
        let mut one = [GlyVec3::default(); 2];
        let all = count;
        assert_eq!(find(at(2.5, 0.5), 0.0, 100, one.as_mut_ptr(), 1, &mut count), GlyRoute::Found as u32);
        assert!(count == all && one[0].x == 0.5 && one[1].x == 0.0, "written past the capacity");
        assert_eq!(find(at(2.5, 0.5), 0.0, 100, null_mut(), 0, &mut count), GlyRoute::Found as u32);
        assert_eq!(find(at(2.5, 0.5), 0.0, 1, out, 8, &mut count), GlyRoute::GaveUp as u32);
        assert_eq!(count, 0);
        assert_eq!(find(at(1.5, 0.5), 0.0, 100, out, 8, &mut count), GlyRoute::NoWay as u32);

        unsafe { gly_grid_free(grid) };
        assert_eq!(find(at(2.5, 0.5), 0.0, 100, out, 8, &mut count), refused);
        assert!(!set(0, 3, 2, ground.as_ptr()));
        unsafe { gly_grid_free(grid) };
        unsafe { gly_grid_free(null_mut()) };
    }

    #[test]
    fn a_figure_that_is_not_finite_is_taken_back_whole() {
        let mut b = Batch::default();
        let mut add = |size: f32| {
            solid(&mut b, |b| {
                b.figure(Vec3::X, |b| b.block(Vec3::ZERO, Vec3::splat(size), 0.0, Vec3::ONE, Material::Wood))
            })
        };
        assert!(add(1.0).is_ok() && add(f32::INFINITY).is_err());
        assert_eq!((b.figures.len(), b.indices.len()), (1, 36));
    }

    #[test]
    fn bad_people_are_refused_and_good_ones_hold_things() {
        unsafe {
            let good = gly_human_default();
            let coat = GlyGarment { kind: 11, material: 4, color: ONE };
            for bad in [
                GlyHuman { height: 9.0, ..good },
                GlyHuman { build: f32::NAN, ..good },
                GlyHuman { skin: NAN, ..good },
                GlyHuman { detail: 3, ..good },
            ] {
                assert!(gly_human_new(&bad, null(), 0).is_null());
                assert!(!gly_human_measures(&bad, null_mut(), null_mut(), null_mut()));
            }
            for bad in [GlyGarment { kind: 18, ..coat }, GlyGarment { material: 12, ..coat }] {
                assert!(gly_human_new(&good, &bad, 1).is_null());
            }
            assert!(gly_human_new(null(), null(), 0).is_null() && gly_human_new(&good, null(), 1).is_null());
            assert!(gly_human_new(&good, &coat, 33).is_null());
            let (mut head, mut walk) = (NONE, 0.0);
            assert!(gly_human_measures(&good, &mut head, &mut walk, null_mut()) && head.z > 0.1 && walk > 0.9);

            let rig = gly_human_new(&good, &coat, 1);
            assert!(gly_rig_clip(rig, c"die".as_ptr()) >= 0 && gly_rig_bone(rig, c"grip.R".as_ptr()) >= 0);
            assert!(!gly_rig_set_rate(rig, -1.0) && !gly_rig_set_rate(null_mut(), 1.0) && gly_rig_set_rate(rig, 0.0));
            let pose = gly_pose_new(rig);
            assert!(gly_pose_hand(pose, rig, 1, 11) && gly_pose_hold(pose, rig));
            assert!(
                !gly_pose_hand(pose, rig, 2, 0) && !gly_pose_hand(pose, rig, 0, 12) && !gly_pose_hold(null_mut(), rig)
            );

            let (out, thing) = (gly_batch_new(), gly_batch_new());
            assert!(gly_batch_block(thing, NONE, ONE, 0.0, ONE, 1));
            let still = GlyQuat { w: 1.0, ..Default::default() };
            assert!(!gly_batch_figure(out, &NAN) && !gly_batch_figure(null_mut(), &ONE) && gly_batch_figure(out, &ONE));
            assert!(gly_batch_put(out, thing, UP, still) && (*out).figures.len() == 1);
            assert!(gly_batch_figure(out, null()) && (&(*out).figures)[0].1 == (0..36));
            assert!(!gly_batch_put(out, out, UP, still) && !gly_batch_put(out, thing, UP, GlyQuat::default()));
            assert!(!gly_batch_put(out, thing, NAN, still) && (&(*out).figures)[0].1 == (0..36));
            gly_batch_free(out);
            gly_batch_free(thing);
            gly_pose_free(pose);
            gly_rig_free(rig);
        }
    }

    #[test]
    fn bad_rigs_and_poses_are_refused() {
        unsafe {
            let at = GlyPlace { position: NONE, yaw: 0.0, scale: 1.0 };
            let rest = GlyTransform { position: UP, rotation: GlyQuat { w: 1.0, ..Default::default() }, scale: ONE };
            assert!(gly_rig_load(null(), 4).is_null() && gly_rig_load(b"glTF".as_ptr(), 4).is_null());
            let figure = include_bytes!("../tests/figure.glb");
            let loaded = gly_rig_load(figure.as_ptr(), figure.len());
            let (walk, foot) = (gly_rig_clip(loaded, c"walk".as_ptr()), gly_rig_bone(loaded, c"foot.L".as_ptr()));
            assert!(walk >= 0 && foot >= 0 && gly_rig_duration(loaded, walk as u32) > 0.9);
            assert_eq!((gly_rig_bone(loaded, c"tail".as_ptr()), gly_rig_clip(loaded, null())), (-1, -1));
            assert_eq!(gly_rig_duration(loaded, 99), 0.0);

            let rig = gly_rig_new();
            assert_eq!(gly_rig_add_bone(rig, c"a".as_ptr(), -1, rest), 0);
            assert_eq!(gly_rig_add_bone(rig, c"b".as_ptr(), 0, rest), 1);
            for (name, parent, rest) in [
                (null(), 0, rest),
                (c"c".as_ptr(), 2, rest),
                (c"c".as_ptr(), -2, rest),
                (c"c".as_ptr(), 0, GlyTransform { position: NAN, ..rest }),
                (c"c".as_ptr(), 0, GlyTransform { rotation: GlyQuat::default(), ..rest }),
            ] {
                assert_eq!(gly_rig_add_bone(rig, name, parent, rest), -1);
            }
            let batch = gly_batch_new();
            assert!(gly_batch_block(batch, NONE, ONE, 0.0, ONE, 1));
            assert!(gly_rig_add_part(rig, 1, batch));
            assert!(!gly_rig_add_part(rig, 2, batch) && !gly_rig_add_part(rig, 0, null()));

            let pose = gly_pose_new(rig);
            let other = gly_pose_new(loaded);
            let out = gly_batch_new();
            assert!(gly_pose_draw(pose, rig, at, out) && !(*out).vertices.is_empty());
            assert!(gly_pose_draw_instanced(pose, rig, at, out) && (*out).instances.len() == 1);
            let far = GlyPlace { scale: f32::MAX, ..at };
            for (pose, rig, at) in [(other, rig, at), (pose, rig, far), (null_mut(), rig, at), (pose, pose.cast(), at)]
            {
                assert!(!gly_pose_draw_instanced(pose, rig, at, out) && (*out).instances.len() == 1);
            }
            assert!(!gly_pose_draw_instanced(pose, rig, at, null_mut()));
            assert!(gly_pose_blend(pose, pose, 0.5, rig, 1) && gly_pose_set(pose, rig, 1, rest));
            let mut got = GlyTransform::default();
            let (mut position, mut rotation) = (NONE, GlyQuat::default());
            assert!(gly_pose_get(pose, rig, 1, &mut got) && got.position.z == 1.0);
            assert!(gly_pose_bone_at(pose, rig, at, 1, &mut position, &mut rotation) && position.z == 2.0);
            // The wrong rig's pose, a pose as a rig and the other way about, foreign and null pointers.
            assert!(!gly_pose_draw(other, rig, at, out) && !gly_pose_blend(pose, other, 0.5, rig, -1));
            assert!(!gly_pose_sample(pose, loaded, 0, 0.0, true));
            assert!(gly_pose_new(pose.cast()).is_null() && !gly_pose_rest(rig.cast(), rig));
            let mut borrowed = Pose { bones: Vec::new() };
            assert!(!gly_pose_rest(&mut borrowed, rig) && !gly_pose_draw(null(), rig, at, out));
            gly_pose_free(&mut borrowed);
            gly_rig_free(pose.cast());
            gly_batch_free(rig.cast());
            assert!(gly_pose_set(pose, rig, 0, rest), "a refused free took something");
            // Bad numbers and indices.
            let far = GlyPlace { scale: 0.0, ..at };
            assert!(!gly_pose_draw(pose, rig, far, out) && !gly_pose_draw(pose, rig, at, null_mut()));
            assert!(!gly_pose_draw(pose, rig, GlyPlace { yaw: f32::NAN, ..at }, out));
            assert!(!gly_pose_set(pose, rig, 2, rest) && !gly_pose_get(pose, rig, 0, null_mut()));
            assert!(!gly_pose_blend(pose, pose, f32::NAN, rig, -1) && !gly_pose_blend(pose, pose, 1.0, rig, 7));
            assert!(!gly_pose_sample(other, loaded, 99, 0.0, true));
            assert!(!gly_pose_sample(other, loaded, 0, f32::NAN, true));
            assert!(gly_pose_sample(other, loaded, walk as u32, 0.5, true));
            assert!(!gly_pose_reach(other, loaded, at, foot as u32, NAN, UP));
            assert!(!gly_pose_reach(other, loaded, at, 999, UP, UP) && !gly_pose_reach(pose, rig, at, 0, UP, UP));
            assert!(gly_pose_reach(other, loaded, at, foot as u32, UP, NONE));
            // A rig that grew no longer fits its old poses until they are put at rest.
            assert_eq!(gly_rig_add_bone(rig, c"c".as_ptr(), 1, rest), 2);
            assert!(!gly_pose_draw(pose, rig, at, out));
            assert!(gly_pose_rest(pose, rig) && gly_pose_draw(pose, rig, at, out));
            gly_rig_free(rig);
            assert!(!gly_pose_draw(pose, rig, at, out) && gly_pose_new(rig).is_null());
            gly_rig_free(rig);
            gly_pose_free(pose);
            gly_pose_free(pose);
            gly_pose_free(other);
            gly_rig_free(loaded);
            gly_batch_free(batch);
            gly_batch_free(out);
        }
    }

    #[test]
    fn the_profiler_refuses_no_app_and_no_room() {
        unsafe {
            assert!(!gly_set_profile(null_mut(), true) && !gly_compare(null_mut()));
            assert_eq!(gly_profile(null_mut(), null_mut(), 0) + gly_costs(null_mut(), null_mut(), 0), 0);
            assert!(list(null_mut(), 1, [1].into_iter()).is_err());
            let mut two = [0, 0];
            assert_eq!(list(two.as_mut_ptr(), 2, [1, 2, 3].into_iter()), Ok(3));
            assert_eq!((list(null_mut(), 0, [1].into_iter()), two), (Ok(1), [1, 2]));
        }
    }

    #[test]
    fn flights_load_and_refuse_bad_input() {
        unsafe {
            let text = b"glyphlight flight 1\n0 1 2 3 1 0\n2 1 2 3 1 0\n";
            let flight = gly_flight_load(text.as_ptr(), text.len());
            assert_eq!(gly_flight_duration(flight), 2.0);
            assert!(gly_flight_load(text.as_ptr(), 4).is_null() && gly_flight_load(null_mut(), 9).is_null());
            assert!(!gly_flight_at(null_mut(), flight, 0.0, null_mut()) && !gly_editing(null_mut()));
            assert!(!gly_edit_flight(null_mut(), c"x".as_ptr()));
            gly_flight_free(flight);
            gly_flight_free(flight);
            assert_eq!(gly_flight_duration(flight), -1.0);
        }
    }

    #[test]
    fn a_net_is_checked_and_carries_bytes() {
        unsafe {
            let mut key = [0 as c_char; 65];
            assert!(gly_net_key(&mut key) && !gly_net_key(null_mut()));
            let key = key.as_ptr();
            let short = c"12".as_ptr();
            assert!(gly_net_host(0, null(), 1, 1).is_null() && gly_net_host(0, short, 1, 1).is_null());
            assert!(gly_net_host(0, key, 1, 0).is_null() && gly_net_join(null(), key, 1, null(), 0).is_null());
            assert!(gly_net_join(c"127.0.0.1:1".as_ptr(), key, 1, null(), 3).is_null());
            assert!(gly_net_join(c"127.0.0.1:1".as_ptr(), key, 1, [0; 256].as_ptr(), 256).is_null());
            let host = gly_net_host(0, key, 1, 7);
            assert!(gly_net_host(gly_net_port(host), key, 1, 7).is_null());
            let address = std::ffi::CString::new(format!("127.0.0.1:{}", gly_net_port(host))).unwrap();
            let guest = gly_net_join(address.as_ptr(), key, 1, b"Ann".as_ptr(), 3);
            assert!(!gly_net_worsen(guest, f32::NAN, 0.0) && !gly_net_worsen(guest, 0.0, 2.0));
            assert!(gly_net_worsen(guest, 0.0, 0.0));
            let mut event = std::mem::zeroed::<GlyNetEvent>();
            let mut wait = |net| {
                for _ in 0..2000 {
                    assert!(gly_net_update(host) && gly_net_update(guest));
                    if gly_net_next(net, &mut event) {
                        let bytes =
                            if event.len == 0 { &[] } else { std::slice::from_raw_parts(event.bytes, event.len) };
                        return (event.kind, event.peer, bytes.to_vec());
                    }
                    assert!(gly_net_flush(host) && gly_net_flush(guest));
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                panic!("nothing came");
            };
            assert_eq!(wait(host), (GlyNetKind::Joined as u32, 1, b"Ann".to_vec()));
            assert_eq!(wait(guest), (GlyNetKind::Joined as u32, 0, vec![]));
            let surely = GlySend::Surely as u32;
            assert!(!gly_net_send(host, 1, b"x".as_ptr(), 1, 2) && !gly_net_send(host, 1, null(), 1, surely));
            assert!(
                !gly_net_send(host, 9, b"x".as_ptr(), 1, surely) && !gly_net_send(host, 1, [0; 1201].as_ptr(), 1201, 0)
            );
            assert!(gly_net_send(host, 1, b"hi".as_ptr(), 2, surely));
            assert_eq!(wait(guest), (GlyNetKind::Message as u32, 0, b"hi".to_vec()));
            assert!(gly_net_remove(host, 1) && !gly_net_remove(host, 1));
            assert_eq!(wait(guest), (GlyNetKind::Left as u32, 0, vec![]));
            assert!(!gly_net_next(guest, null_mut()));
            gly_net_free(guest);
            assert!(!gly_net_update(guest) && !gly_net_flush(null_mut()));
            gly_net_free(host);
            gly_net_free(null_mut());
        }
    }

    #[test]
    fn saves_are_checked_and_carry_bytes() {
        let dir = std::env::temp_dir().join(format!("glyphlight-{}-ffi-saves", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let folder = std::ffi::CString::new(dir.to_str().unwrap()).unwrap();
        unsafe {
            let (game, slot, empty) = (c"test".as_ptr(), c"a".as_ptr(), c"".as_ptr());
            assert!(gly_saves_new(null(), folder.as_ptr()).is_null() && gly_saves_new(game, empty).is_null());
            assert!(gly_saves_new(c"a/b".as_ptr(), folder.as_ptr()).is_null());
            assert!(gly_saves_new(c"\xff".as_ptr(), folder.as_ptr()).is_null());
            let saves = gly_saves_new(game, folder.as_ptr());
            let mut got = GlySave { version: 9, bytes: null(), len: 9 };
            let mut slots: [GlySlot; 1] = std::mem::zeroed();
            for bad in [null(), c"../x".as_ptr(), c"\xff".as_ptr()] {
                assert!(!gly_saves_write(saves, bad, 1, null(), 0));
                assert_eq!(gly_saves_read(saves, bad, &mut got), GlySaveRead::Refused as u32);
            }
            assert!(!gly_saves_write(null_mut(), slot, 1, null(), 0) && !gly_saves_write(saves, slot, 1, null(), 3));
            assert_eq!(gly_saves_read(saves, slot, null_mut()), GlySaveRead::Refused as u32);
            assert_eq!(gly_saves_read(saves, slot, &mut got), GlySaveRead::None as u32);
            assert_eq!((got.version, got.len), (9, 9));
            assert!(gly_saves_write(saves, slot, 1, null(), 0));
            assert_eq!(gly_saves_read(saves, slot, &mut got), GlySaveRead::Newest as u32);
            assert_eq!((got.version, got.bytes, got.len), (1, null(), 0));
            assert!(gly_saves_write(saves, slot, 2, b"two".as_ptr(), 3));
            assert_eq!(gly_saves_read(saves, slot, &mut got), GlySaveRead::Newest as u32);
            assert_eq!(std::slice::from_raw_parts(got.bytes, got.len), b"two");
            std::fs::write(dir.join("a.save"), "bad").unwrap();
            assert_eq!(gly_saves_read(saves, slot, &mut got), GlySaveRead::Backup as u32);
            assert_eq!(got.version, 1);
            assert_eq!(gly_saves_list(saves, null_mut(), 0), 1);
            assert_eq!(gly_saves_list(saves, null_mut(), 1), 0);
            assert_eq!(gly_saves_list(saves, slots.as_mut_ptr(), 1), 1);
            assert!(CStr::from_ptr(slots[0].name.as_ptr()) == c"a" && slots[0].time > 0);
            gly_saves_free(saves);
            gly_saves_free(saves);
            gly_saves_free(null_mut());
            assert!(!gly_saves_write(saves, slot, 1, null(), 0) && gly_saves_list(saves, null_mut(), 0) == 0);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tracks_and_inputs_are_checked() {
        unsafe {
            assert!(gly_track_new(f32::NAN).is_null());
            let track = gly_track_new(0.1);
            let (mut at, mut turned) = (NONE, GlyQuat::default());
            assert!(!gly_track_step(track, 0.1, &mut at, &mut turned));
            let still = GlyQuat { w: 1.0, ..Default::default() };
            assert!(!gly_track_push(track, f64::NAN, ONE, still) && !gly_track_push(track, 1.0, NAN, still));
            assert!(!gly_track_push(track, 1.0, ONE, GlyQuat::default()) && gly_track_push(track, 1.0, ONE, still));
            assert!(gly_track_step(track, 0.1, &mut at, &mut turned) && at.x == 1.0 && turned.w == 1.0);
            assert!(
                !gly_track_step(track, -1.0, &mut at, &mut turned)
                    && !gly_track_step(track, 0.1, null_mut(), &mut turned)
            );
            gly_track_free(track);

            let inputs = gly_inputs_new();
            assert!(gly_inputs_push(inputs, null(), 1) == 0 && gly_inputs_push(null_mut(), null(), 0) == 0);
            assert!(gly_inputs_push(inputs, b"a".as_ptr(), 1) == 1 && gly_inputs_push(inputs, b"bc".as_ptr(), 2) == 2);
            assert!(gly_inputs_confirm(inputs, 1));
            let (mut number, mut bytes, mut len) = (0, null(), 0);
            assert!(gly_inputs_get(inputs, 0, &mut number, &mut bytes, &mut len) && (number, len) == (2, 2));
            assert_eq!(std::slice::from_raw_parts(bytes, len), b"bc");
            assert!(!gly_inputs_get(inputs, 1, &mut number, &mut bytes, &mut len));
            gly_inputs_free(inputs);
            assert!(!gly_inputs_confirm(inputs, 2));
        }
    }

    #[test]
    fn watches_refuse_bad_input() {
        unsafe {
            let (watch, foreign) = (gly_watch_new(), gly_inputs_new());
            let path = c"/nowhere/figure.glb".as_ptr();
            for bad in [null_mut(), foreign.cast::<Watch>()] {
                assert_eq!((gly_watch_add(bad, path), gly_watch_next(bad)), (-1, -1));
            }
            for bad in [std::ptr::null(), c"".as_ptr(), c"\xff".as_ptr()] {
                assert_eq!(gly_watch_add(watch, bad), -1);
            }
            // The file is not there, which is no error.
            assert_eq!((gly_watch_add(watch, path), gly_watch_add(watch, path)), (0, 1));
            assert_eq!(gly_watch_next(watch), -1);
            gly_watch_free(watch);
            gly_watch_free(watch);
            gly_watch_free(null_mut());
            assert_eq!(gly_watch_next(watch), -1);
            gly_inputs_free(foreign);
        }
    }
}
