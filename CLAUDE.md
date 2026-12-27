# Glyphlight

A game engine that draws an isometric world out of characters, lit by ray traced light. Rust, with a C interface for
every other language. It came out of The Counting Wood and must serve any game: nothing in it may name one.

## Commands

- `cargo test` checks everything that needs no window. `cargo clippy --all-targets` and `cargo fmt` must be clean.
- `cargo run --example demo` plays the demo; `-- --shot <file.ppm> [WxH]` saves one frame of it and exits. Any visual
  change must be looked at this way (`magick a.ppm a.png`), once wide and once in a narrow window such as `560x900`.
- `cargo test translate_shaders -- --ignored` (needs podman) rewrites `src/shaders/translated.metal`, the shaders for
  macOS. Needed after any shader edit or change to a constant injected into them; a normal test fails until then.
- `cbindgen --config cbindgen.toml --output include/glyphlight.h` rewrites the C header. Needed after any change to
  `src/ffi.rs` or a type it exports; CI fails until then.
- `tools/vet.sh` checks every dependency for advisories and known malware (see Dependencies).

## Layout

- `app.rs`: the window, the loop and input. `run` is the way in for Rust and C alike.
- `renderer.rs`: GPU setup, the frame, and `Look`, the switches a game sets. The world renders to a small target where
  one pixel is one character, and `cells.frag` turns it into glyphs. Figures, things that lie still and close-ups
  (`Layers::actors`, `still`, `close`) render with several samples per character, and `letters.frag` picks their letters
  by shape. Loose glyphs are instanced on top. Anti-aliasing draws that whole picture at twice the size and averages it.
- `metal.rs`: macOS only, the calls of miniquad's context that the renderer makes, on Metal. Linux and Windows are on
  OpenGL. `shaders/translated.metal` is generated from the GLSL: never edit it by hand.
- `mesh.rs`: `Batch` and `Layers`, the only things the renderer accepts. `camera.rs`: isometric projection. `text.rs`:
  font faces and text. `rand.rs`: seeded randomness.
- `trace.rs`: rays against triangles, in plain Rust: the lantern's shadow map each frame, the moon's when a world is
  loaded. `probes.rs`: light that bounces. `fog.rs`: the lantern's light on the mist, summed along the view.
  `tracer.rs`: the thread that traces each frame's light; the next frame uploads it, so light is one frame behind.
- `hair.rs`: fur grown on a batch's solids, and hair that swings, both drawn as thin solids.
- `physics.rs`: rapier3d behind a small `Physics`, bodies and cloth. `audio.rs`: the mixer and its device. `gamepad.rs`: evdev; a stub
  off Linux.
- `ffi.rs`: the whole C interface, and the only file with `unsafe extern`. `include/glyphlight.h` is generated from it.
- `docs/`: `GUIDE.md` for people who use the engine, `C_API.md` for those who call it from another language.

## Things that must change together

The graph does not see GLSL or C, so check these by hand:

- `renderer::Uniforms`, its name list in `shader()`, and `shaders/common.glsl`.
- `Camera::world_pixels` and `iso()` in `common.glsl`; `afloat()` is its inverse, at `mesh::WATER_LEVEL`.
- `Camera::turn`: every screen direction on the ground comes from `Camera::right()` / `away()`, or in GLSL from
  `turned()` / `unturned()`. The moon and the traced moon map (with its mirrored trees) stay fixed to the world.
- `text::Face`, `text::FONTS` (atlas order) and the row maths in `glyph.vert`.
- `renderer::ink_top` is a constant in the shaders, also in the translated ones, so it must never follow a font given to
  `text::set_font`: `Font::load` makes that one as tall as the engine's own instead.
- The index order of `renderer::shapes`, the `INK_TOP` / `INK_ROWS` / `TEXELS` constants it injects, and `letters.frag`.
- The image order of a letter grid in `Renderer::draw` and `tex0`..`tex4` in `letters.frag`.
- `mesh::Material`, `renderer::RAMPS`, and the material constants in `solid.frag` and `cells.frag`.
  `mesh::FINE` is added to a vertex's material for `Batch::fine`: `solid.frag` and `solid.vert` take it off again, and
  `u_grid.w` = 2 marks the pass that lays the world's fine solids on the still grid.
- `u_turn.w` is `Look::wash`, and `u_cell.x` is `Look::stroke` while loose glyphs are drawn.
- `mesh::Vertex` / `mesh::Glyph` fields and the vertex attributes in `Renderer::new`.
- `Batch::water_tile` packs a floating character into a `Glyph`; the `FLOATING` part of `glyph.vert` unpacks it.
- `u_grid`: z = 1 off the world grid, 2 for mirrored figures, 3 for mirrored scenery; w = 1 on close-ups.
- Pure black means contact shadow to `letters.frag`: nothing else may output it.
- The alpha of the finished frame marks what glows, for `bloom.frag`.
- `renderer::Slice`'s two vectors and the `u_cell` / `u_grid` that `compose` in `bloom.frag` reads them from.
- `trace.rs` and the shaders: the map layouts (`lantern_ray` and `lamp_seen`; `moon_seen` and `mirrored`), `MIRRORED`.
  `probes.rs` sizes and packing with `probes()`; `fog.rs` and `trace::SLANT` with `lamplit()` in `common.glsl`.
- `u_light` and `u_fx.zw` belong to the traced frame (`tracer::Frame`), not to the current `Scene`.
- With anti-aliasing on, cells and scroll still fall on whole window pixels, so that it never changes which letter is
  drawn.
- `on_water()` in `letters.frag` rounds half a pixel down where Rust rounds up, marked `shortcut:`. The Counting Wood
  has the same fault.
- For Metal: the image order in `programs()` is the binding numbers; `Uniforms` is buffer 0; the order of the vertex
  attributes is that of the `in`s. Anything new the renderer asks of miniquad's context must be added to `metal.rs`.
- A public type or function that other languages need: `ffi.rs`, the header, `docs/C_API.md` and `examples/demo.cpp`.

## Rules

- **The defaults are a promise.** `Look::default()` and `Scene` must draw what they drew before. A change to the picture
  needs a new switch or a new version.
- **The C interface trusts nobody.** Every pointer, length, number and enum is checked in `ffi.rs` before use. Bad input
  is refused with a line on stderr, never a crash. Functions are added, not changed; a changed one needs a new version.
- **Light is ray traced in Rust**, never faked in a shader; only `Glow` things and bright water bloom.
- **Everything on screen is made of characters**, and nothing flickers: grids are pinned to the world, or to
  `Scene::player`.
- **DRY, KISS, YAGNI**: one source for each fact, plain functions and structs, only what was asked for.
- Comments say why, not what. New logic gets one small test. A known limit is marked `shortcut:`.

## Dependencies

A new crate needs a reason that a few lines of code cannot meet. Before any code of a new or updated one is built:

1. Add it in a scratch copy of the crate, with the exact features to be used, and run `cargo fetch` there. Nothing from
   it runs yet.
2. `tools/vet.sh <scratch>/Cargo.lock` must pass. Read by eye whatever it lists that is new.
3. Check on crates.io that name, owner, age and downloads are those of the real project, and compare its source with
   the commit in `.cargo_vcs_info.json`.
4. Only then change `Cargo.toml`, and commit that same `Cargo.lock`.

An advisory may be accepted only in `tools/vet.sh`, with the reason it cannot reach us. Never call parry's mesh
intersection: it is what the accepted `heapless` advisories rest on.

## The graph

`graphify-out/` is a local map of the code (git-ignored). Missing? Run `graphify update .` (no tokens used).
Ask it before searching or reading files:

- `graphify def NAME`, `graphify callers NAME`, `graphify callees NAME`, `graphify outline FILE`
- `graphify affected NAME` for what a change can break, `graphify query "question"` for anything broader

The graph misses method calls made through a field. `graphify callers` lists those at the end as `graph-miss`: count
them as real. `affected` does not list them, so check `callers` too before changing a method.

Run `graphify update .` after every code change.

## Who does what

Every change goes through these subagents (`.claude/agents/`), cheapest model first, to save tokens:

1. **cartographer** (Haiku) queries the graph and returns the files, lines and connections involved.
2. **advisor** (Opus) is for bigger tasks only: more than three files, a shader or data-layout change, a new system, or
   a coder that failed twice. It returns a short plan and never edits.
3. **coder** (Sonnet) gets the map, plus the plan if there is one, applies the change, tests it, updates the graph.

The main session only routes: pass each result along verbatim, do not redo the lookup, and do not read whole files.
Questions about the code need the cartographer alone.
