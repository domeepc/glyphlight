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
mod lamps;
pub mod mesh;
#[cfg(target_os = "macos")]
mod metal;
pub mod net;
pub mod particles;
pub mod path;
pub mod physics;
pub mod plants;
pub mod probes;
pub mod profile;
pub mod rand;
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

/// Compiles the program in the guide, so that it cannot go stale.
#[cfg(doctest)]
#[doc = include_str!("../docs/GUIDE.md")]
struct Guide;
