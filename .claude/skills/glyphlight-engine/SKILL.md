---
name: glyphlight-engine
description: >
  Changes the Glyphlight engine itself: renderer, GLSL shaders, ray traced light, the C interface and
  its generated files, with the checks that keep the defaults promise. Use when editing src/, a .frag or
  .vert file, common.glsl, translated.metal, ffi.rs or glyphlight.h, for "add a Look switch", "the
  translate_shaders test fails", "CI says the header changed", comparing pixels or measuring frame cost.
  Not for making a game on the engine (glyphlight-game) or only tuning its settings
  (glyphlight-visuals).
---

# Changing the Glyphlight engine

`CLAUDE.md` is the contract: its commands, layout and rules. The engine must serve any game, so nothing in it names one.

## When to use

- Fixing or adding something in `src/`, shaders, the C interface or the examples.

**Not this skill:** using the engine as it is.

## Workflow

1. **Inspect.** Follow the repo's agent workflow if it sets one. Ask the graph (`graphify def NAME`,
   `callers`, `affected`), then `rg -i 'NAME|NAME' .claude/pairs.md` with all you will change and heed each line it
   gives. The graph does not see GLSL or C.
2. **Keep the promise.** `Look::default()` and `Scene` draw what they drew before. A new picture needs a new
   switch, off by default. Light is ray traced, not faked: on the GPU by `shaders/trace.frag`, on the CPU in Rust
   as the fallback. A change to one is a change to both.
3. **Take a before picture** of the demo and any scene that shows the area.
4. **Implement** the smallest change. New logic gets one small test; a known limit is marked `shortcut:`.
5. **Regenerate**, as needed:
   - `cargo test translate_shaders -- --ignored` after a shader or injected constant (needs podman).
   - `cbindgen --config cbindgen.toml --output include/glyphlight.h` after `src/ffi.rs` or an exported type.
   - For other languages: `ffi.rs`, the header, `docs/C_API.md` and `examples/demo.cpp`.
6. **Check.** `tools/check.sh`, then the pictures below. A pass is all clean, defaults unchanged, the new effect seen. After a change to the traced
   light also `cargo test --lib the_gpu_draws -- --ignored` (needs a window and a graphics card): it compares the
   maps both ways, frame by frame for a streamed world under a turning light, with more lamps than usual. Speed with
   many lamps: `cargo test --release --lib a_hundred_lamps -- --ignored --nocapture`; with many figures and fur:
   `a_hundred_figures` the same way. What glows lights the probes by
   `src/glow.rs` and the `SHINE` pass; `Look::glow_light` is on by default (the one switch that is, since 0.4.0).
   With `Look::glow_shadows` the figures that do not glow shade it too (`glow::Shadowers` says which tiles to redo).
   With `Look::heights` the ground is triangles (`Part::ground`), the great light's map is a window that lies at
   `Light::base`, and `u_span` carries that to the shaders: every height there is measured from `u_span` or the probes'
   floors (`u_shade.zw`), never from 0.

## Patterns

### Look at a change

Only `GLYPHLIGHT_TRACE=cpu` gives the same bytes from run to run on every machine; compare before and after with it,
then `gpu` against `cpu`.

```sh
cargo run --example demo -- --shot /tmp/x/after.ppm
cargo run --example demo -- --shot /tmp/x/narrow.ppm 560x900
magick /tmp/x/after.ppm /tmp/x/after.png
magick compare -metric AE /tmp/x/before.ppm /tmp/x/after.ppm /tmp/x/diff.png
```

Put pictures in your scratch directory, not the repo. `--shot` uses a fixed clock. Take two shots of the
unchanged build first: what differs between them is noise, not your change. For a default-safe change the
count stays at that level.

### A throwaway scene

For what the demo does not show (glass, water, a hall), make a crate in the scratch directory with
`glyphlight = { path = "<repo>" }` and `[profile.dev] opt-level = 2` (the light is far too slow without),
copy the repo's `Cargo.lock` into it so that no new versions come in, and take the switch under test from an
argument. Leave nothing in the repo.

```rust
use glyphlight::app::{self, Config};
use glyphlight::camera::Camera;
use glyphlight::glam::{Vec2, vec3};
use glyphlight::mesh::{Batch, Material};
use glyphlight::renderer::Scene;

fn main() -> Result<(), &'static str> {
    let file = std::env::args().nth(1).ok_or("which file?")?;
    let config = Config { resizable: false, ..Default::default() };
    app::run(config, move |app| {
        let middle = vec3(64.0, 64.0, 0.0);
        if app.frame == 0 {
            let mut world = Batch::default();
            world.sheet(Vec2::splat(44.0), 40.0, 80, Material::Ground, |_| (0.0, vec3(0.2, 0.24, 0.16)));
            app.renderer.load_world(&[(Vec2::splat(64.0), world)]);
        }
        // Light settles over some frames.
        if app.frame == 120 {
            app.save_frame(&file);
            app.quit();
        }
        Scene {
            camera: Camera { target: middle, screen: app.screen, zoom: 1.0, turn: 0.0 },
            time: app.frame as f32 / 60.0,
            player: middle,
            lantern: (middle + vec3(1.5, -1.5, 1.5), 9.0),
            moonlight: 1.0,
            dread: 0.0,
            memory: 0.0,
            cut_away: 0.0,
            cut: 0,
        }
    })
}
```

### Flicker

Save the same walk frame by frame (`app.save_frame` each frame, a fixed clock) and count, over the figure's box moved along
with it, the pixels that differ from the frame before. Characters of a figure are pinned by `renderer::Pins`: what
is outside a `Batch::figure` is not. A new thing that writes characters needs a grid pinned to the world or to a figure.

### Measure cost

`app.renderer.profile` has the time of each stage and `compare()` the cost of each `Look` switch (`src/profile.rs`;
`docs/GUIDE.md`, "What a frame costs"). A new pass needs a `Stage`, its row in `STAGES` and a `profile.gpu` call.

For what it does not cover, such as macOS GPU time or a change between two builds, time a fixed number of frames of one scene with `std::time::Instant`, with
vsync off (`vblank_mode=0` on Mesa, `__GL_SYNC_TO_VBLANK=0` on NVIDIA), effect off and on, several runs
each. The frame waits for the tracer thread, so tracing cost shows in frame time too; `perf record` tells
Rust from driver time. A difference within the spread between runs is noise.

## Gotchas

- **A normal test fails after a shader edit** → `translated.metal` is stale → regenerate; never edit it.
- **CI fails on the header** → `glyphlight.h` is stale → run cbindgen.
- **Right in Rust, garbled on screen** → `Uniforms`, its name list and `common.glsl` differ → match order.
- **Something lit or placed wrongly only in a tall, streamed or glazed world** → a second decode of the same
  fact → `rg -i 'span|window|glazed' .claude/pairs.md`.
- **Only Metal is wrong** → image order, attribute order or a new miniquad call missing in `metal.rs`.
- **C input crashes** → a value in `ffi.rs` went unchecked → check every pointer, number and enum; add
  functions, do not change them.
- **A new crate** → follow `.claude/dependencies.md` before building any of it.

## Related skills

- `glyphlight-visuals`, `glyphlight-game`.
- Optional, if installed: `shader-programming`, `performance-optimization`.

## Version notes

Last verified 2026-12-31, glyphlight 0.8.0.
