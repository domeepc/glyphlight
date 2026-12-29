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
- `profile.rs`: where each frame's time goes, one row in `STAGES` per stage, and what each switch of `Look` costs
  (`SWITCHES`). A new pass is a `Stage`, its row and, on the GPU, a `profile.gpu` call.
- `trace.rs`: rays against triangles, in plain Rust: the lantern's shadow map each frame, the moon's when a world is
  loaded and again, a little each frame, when `Look::sky` moves the great light. For a world added chunk by chunk it
  keeps only a window of that map round the camera, traced a tile at a time. `probes.rs`: light that bounces.
  `fog.rs`: the lantern's light on the mist, summed along the view. `weather.rs`: the drops of rain and snow.
  `glow.rs`: the light that `Glow` surfaces give the probes, listed by tile.
  `ripples.rs`: steps in water. `plants.rs`: what `Batch::plant` grows, and the wind and feet as plants follow them.
  `lamps.rs`: the lights besides the lantern, each with a map like the lantern's.
  `shade.rs`: what `Look::shadows` adds, the figures' fine map, smoke before the lamps and how open the air is.
  `gpu.rs`: the lantern's, lamps', moon's and figures' maps, the mist and the probes drawn by the GPU with
  `shaders/trace.frag`; the CPU
  does them all on software OpenGL, on macOS, with `GLYPHLIGHT_TRACE=cpu` and wherever the GPU cannot.
  `tracer.rs`: the thread that traces each frame's light; the next frame uploads it, so light is one frame behind.
  Faster than 60 frames a second, frames do not wait for it (`tracer::LATE`): they keep the light on screen
  (`renderer::Lit`) until the next is done.
- `film.rs`: `Flight`, the camera's way through a cutscene, and the editor the engine lays over the game to make one.
- `rig.rs`: skeletons, clips, poses, two bone IK and CPU skinning into a `Batch`. `glb.rs`: the JSON reader and loader
  behind `Rig::load`, which trust nothing in a file. `tools/figure.py` makes `tests/figure.glb` with Blender.
- `particles.rs`: `Emitter`, stepped and drawn by the game as `Physics` and `Hair` are, so it needs no window.
- `hair.rs`: fur grown on a batch's solids, `Coat`s of strands or scales that are kept and follow a bent shape, and
  hair that swings, all drawn as thin solids.
- `physics.rs`: rapier3d behind a small `Physics`, bodies and cloth. `audio.rs`: the mixer and its device. `gamepad.rs`: evdev; a stub
  off Linux.
- `ffi.rs`: the whole C interface, and the only file with `unsafe extern`. `include/glyphlight.h` is generated from it.
- `docs/`: `GUIDE.md` for people who use the engine, `C_API.md` for those who call it from another language.
- `.claude/skills/`: how to make a game with the engine (`glyphlight-game`, `glyphlight-visuals`, `glyphlight-physics`),
  to animate figures (`glyphlight-animation`), for particles (`glyphlight-particles`) and to change the engine
  (`glyphlight-engine`); keep them true when the API changes.

## Things that must change together

The graph does not see GLSL or C, so check these by hand:

- `renderer::Uniforms`, its name list in `shader()`, and `shaders/common.glsl`.
- `Camera::world_pixels` and `iso()` in `common.glsl`; `afloat()` is its inverse, at `mesh::WATER_LEVEL`.
- `Camera::turn`: every screen direction on the ground comes from `Camera::right()` / `away()`, or in GLSL from
  `turned()` / `unturned()`. The great light and its traced map (with its mirrored trees) stay fixed to the world.
- `text::Face`, `text::FONTS` (atlas order) and the row maths in `glyph.vert`.
- `renderer::ink_top` is a constant in the shaders, also in the translated ones, so it must never follow a font given to
  `text::set_font`: `Font::load` makes that one as tall as the engine's own instead.
- The index order of `renderer::shapes`, the `INK_TOP` / `INK_ROWS` / `TEXELS` constants it injects, and `letters.frag`.
- The image order of a letter grid in `Renderer::draw` and `tex0`..`tex4` in `letters.frag`.
- With glass in the world (`Light::glazed`, `u_snow.z`) each of the light's maps is followed by as many rows for the
  panes: `Light::moon` and `u_moon`, `Light::lantern`, the lamps' maps, and in `u_lantern` all of those under all the
  maps. `trace::dye` and `dye()` pack the colour. Ask `moon_size()`, never `textureSize(u_moon)`.
- `in_mirror()` in `common.glsl` gives all that is mirrored its depth, in `letters.frag` and `glyph.vert`, between the
  water and the characters floating on it (`at.z -= 0.007`). It is drawn twice: `u_grid.z` = 4 lays down only depth.
- `mesh::Material`, `renderer::RAMPS`, and the material constants in `solid.frag` and `cells.frag`.
  `mesh::FINE` is added to a vertex's material for `Batch::fine`: `solid.frag` and `solid.vert` take it off again, and
  `u_grid.w` = 2 marks the pass that lays the world's fine solids on the still grid.
- A streamed world's map (`Renderer::add`) is a window: `Light::first` / `size`, `Uniforms::window` and `held()` in
  `common.glsl` say where a world texel lies in it. Without `Look::heights` nothing may stand
  higher than `MOON_LOW + TALL_SPAN`; with it every world has the window.
- `Light::low` / `span` / `base` (`trace::Plane`) are `u_span.xy` and `u_tall.x`: project along the great light only
  with `Plane::at` or `slanted()`; `Light::cast_centre` matches `cast_at`. `u_span.z` scales fixed depth steps,
  `u_span.w` is the ground's height, `u_shade.zw` the probes' floors.
- `Light::span` and `Uniforms::tall` are one: the map's heights are decoded by it. A tall world also stretches the
  depth range (`iso()`), which every use of a depth in the shaders (`grade`, `UNIT`, the cut-away) must undo.
- `u_lantern` holds the lantern's map and under it one per lamp slot; `lamps::Lamps::uniforms` and `u_lamps` go by
  slot. `u_probes` holds the fine block and under it the coarse one (`probes::DEEP_*`).
- `cells.frag` writes `Bone` with `Glow`'s ramp row and `Paper` with the one after: the atlas stays 32 rows, as a
  taller one moves every letter by a hair.
- `Uniforms::toward` is the light the moon's map on the GPU was traced for (`Light::toward`), not the newest wish.
- `u_grid.w` in `glyph.vert` while loose glyphs are drawn: 0 the world's (snow lies on them), 1 what moves, 3 rain and
  snow, 4 drops off water, shown only where `glyph.vert` finds some, 5 the soft ones of `Batch::puff`.
- Water's slope is `waves()` plus `rings()` wherever it is read: `solid.frag`, `letters.frag`, twice in `glyph.vert`.
  `rings()` may read no image: `letters.frag` is not given the light's maps.
  `u_snow.w` counts `u_rings`, `u_plants.w` counts `u_treads`. `Uniforms` stays within 4096 bytes, for Metal.
- `Batch::sprig` packs height over the root and leaf into `Glyph::ch` by `mesh::SPRIG`; `glyph.vert` unpacks them, and
  its `leaning()` reads the gusts by `DRIFT` and `GUSTS`, as `Renderer::draw` sums the wind.
- `u_turn.w` is `Look::wash`, and `u_cell.x` is `Look::stroke` while loose glyphs are drawn.
- `u_lantern` also holds, under the lamps' maps, `shade.rs`'s figures' map, veils and air: `renderer::shade_rows` and
  `CAST_TOP`, `VEIL_TOP`, `AIR_TOP` in `common.glsl`. The lamps' maps are `trace::FINER` times as fine with
  `Look::shadows` on, and stacked at their plain size with it off (`trace::map_texel`, `map_size()`).
- `Shade`'s layouts and `cast_at`, `past_smoke`, `lamp_soft` and `air_at` in `common.glsl`; `u_shade` is
  `Look::shadows` of the traced frame and the height of the lowest layer of air.
- `Batch::puff` packs opacity and thickness into a `Glyph`, `Glyph::smoke` and the `puff` part of `glyph.vert` unpack
  them.
- `mesh::Vertex` / `mesh::Glyph` fields and the vertex attributes in `Renderer::new`.
- `Batch::water_tile` packs a floating character into a `Glyph`; the `FLOATING` part of `glyph.vert` unpacks it.
- `u_grid`: z = 1 off the world grid, 2 for mirrored figures, 3 for mirrored scenery, 4 for the depth of both; w = 1 on
  close-ups.
- Pure black means contact shadow to `letters.frag`: nothing else may output it. With `Look::shadows` `solid.frag`
  leaves it out.
- The alpha of the finished frame marks what glows, for `bloom.frag`.
- `renderer::Slice`'s two vectors and the `u_cell` / `u_grid` that `compose` in `bloom.frag` reads them from.
- `trace.frag` has twins of `Bvh::hit` and `lantern_ray_of`, `cast` (with its near limits, in `Gpu::draw` too),
  `map_seen`, `fog::fill` and the relighting in `probes.rs`. `Bvh::texels` is the layout it reads, `Probes::unsent`
  and `Probes::pass` what it is told of the probes; `Gpu::draw` fills `u_rings`, which these passes use as they like.
  A new product of light is skipped on the CPU where `Light::gpu` is set.
- `glow::Emitter::given` and the `SHINE` part of `trace.frag` are twins; `Gpu::stand` packs `glow::Tiles` for it, and
  `Probes::shine` decides which columns are worked out, as that part does.
- On the GPU the CPU writes only B and A of `u_moon` and of the figures' map, with RG 0: every upload of them must be
  followed, in the same frame, by drawing the heights again. `Light::shading` says which, `Window::blank` which slots
  hold none, and `trace::met_at` / `shade` / `shade::fill_cast` have their twin in the `HEIGHTS` part of `trace.frag`.
  A pipeline that writes RG alone leaves GL's mask so: apply a full one before the pass ends, or the next clear is
  masked too.
- `trace.rs` and the shaders: the map layouts (`lantern_ray` and `lamp_seen`; `moon_seen` and `mirrored`), `MIRRORED`.
  `probes.rs` sizes and packing with `probes()`; `fog.rs` and `trace::SLANT` with `lamplit()` in `common.glsl`.
- `u_toward`, `u_light` and `u_fx.zw` belong to the traced frame (`tracer::Frame`), not to the current `Scene`.
- With anti-aliasing on, cells and scroll still fall on whole window pixels, so that it never changes which letter is
  drawn.
- `on_water()` in `letters.frag` rounds half a pixel down where Rust rounds up, marked `shortcut:`. The Counting Wood
  has the same fault.
- For Metal: the image order in `programs()` is the binding numbers; `Uniforms` is buffer 0; the order of the vertex
  attributes is that of the `in`s. Anything new the renderer asks of miniquad's context must be added to `metal.rs`.
- A public type or function that other languages need: `ffi.rs`, the header, `docs/C_API.md` and `examples/demo.cpp`.

- `tools/figure.py`'s bone and clip names and walking speed, `tests/figure.glb`, the tests in `glb.rs` and the guide's
  "Animation".
- What `glb.rs` reads or leaves out, and the export settings in the guide, `figure.py` and `glyphlight-animation`.

## Rules

- **The defaults are a promise.** `Look::default()` and `Scene` must draw what they drew before. A change to the picture
  needs a new switch or a new version.
- **The C interface trusts nobody.** Every pointer, length, number and enum is checked in `ffi.rs` before use. Bad input
  is refused with a line on stderr, never a crash. Functions are added, not changed; a changed one needs a new version.
- **Light is ray traced**, never faked: on the GPU by the shader twins in `trace.frag`, on the CPU as the fallback,
  and both must agree (`cargo test --lib the_gpu_draws -- --ignored`, needs a window). Only `Glow` things, particles
  that shine and bright water bloom.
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
