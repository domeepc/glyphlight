//! A reusable isometric ASCII engine: a world of characters lit by rays.

pub use {glam, miniquad, rapier3d};

pub mod app;
pub mod audio;
pub mod camera;
mod ffi;
pub mod film;
mod fog;
pub mod gamepad;
mod glb;
mod glow;
mod gpu;
pub mod hair;
mod hairdo;
pub mod human;
mod lamps;
pub mod mesh;
#[cfg(target_os = "macos")]
mod metal;
pub mod net;
pub mod particles;
pub mod path;
pub mod physics;
pub mod plants;
mod pool;
mod probes;
pub mod profile;
pub mod rand;
mod rays;
pub mod reload;
pub mod renderer;
pub mod rig;
mod ripples;
pub mod save;
mod shade;
mod sheet;
pub mod text;
pub mod trace;
mod tracer;
pub mod ui;
mod weather;

/// What nearly every game uses, in one line: `use glyphlight::prelude::*;`.
pub mod prelude {
    pub use super::app::{self, App, Config};
    pub use super::camera::{AWAY, Camera, RIGHT};
    pub use super::glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
    pub use super::hair::Hair;
    pub use super::human::{self, Detail, Garment, Grip, Human, Side, Wear};
    pub use super::mesh::{Batch, Material};
    pub use super::miniquad::{KeyCode, MouseButton};
    pub use super::particles::Emitter;
    pub use super::physics::{Body, BodyId, BodyKind, Physics, Shape};
    pub use super::plants::Plant;
    pub use super::rand::{Rng, noise};
    pub use super::renderer::{Lamp, Puddles, Scene, Sky, Weather};
    pub use super::rig::{Place, Pose, Rig, Transform};
    pub use super::text::{self, Face};
}

/// Compiles the programs in the guide and in the skills for games, so that they cannot go stale.
#[cfg(doctest)]
mod told {
    #[doc = include_str!("../docs/GUIDE.md")]
    struct Guide;
    #[doc = include_str!("../.claude/skills/glyphlight-start/SKILL.md")]
    struct Start;
    #[doc = include_str!("../.claude/skills/glyphlight-game/SKILL.md")]
    struct Game;
    #[doc = include_str!("../.claude/skills/glyphlight-game/references/kinds-of-games.md")]
    struct Kinds;
    #[doc = include_str!("../.claude/skills/glyphlight-assets/SKILL.md")]
    struct Assets;
    #[doc = include_str!("../.claude/skills/glyphlight-animation/SKILL.md")]
    struct Animation;
    #[doc = include_str!("../.claude/skills/glyphlight-visuals/SKILL.md")]
    struct Visuals;
    #[doc = include_str!("../.claude/skills/glyphlight-particles/SKILL.md")]
    struct Particles;
    #[doc = include_str!("../.claude/skills/glyphlight-physics/SKILL.md")]
    struct Physics;
}
