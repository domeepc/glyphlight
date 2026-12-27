//! A reusable isometric ASCII engine: a world of characters lit by rays.

pub use {glam, miniquad, rapier3d};

pub mod app;
pub mod audio;
pub mod camera;
mod ffi;
mod fog;
pub mod gamepad;
pub mod hair;
pub mod mesh;
#[cfg(target_os = "macos")]
mod metal;
pub mod physics;
pub mod probes;
pub mod rand;
pub mod renderer;
pub mod text;
pub mod trace;
mod tracer;

/// Compiles the program in the guide, so that it cannot go stale.
#[cfg(doctest)]
#[doc = include_str!("../docs/GUIDE.md")]
struct Guide;
