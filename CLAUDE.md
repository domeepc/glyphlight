# Glyphlight

A game engine that draws an isometric world out of characters, lit by ray traced light. Rust, with a C interface for
every other language. It came out of The Counting Wood and must serve any game: nothing in it may name one.

## Commands

- `tools/check.sh` after every change: fmt, clippy, tests, the C header, then the graph. It prints only what fails.
- `cargo test -q NAME` runs the tests whose name holds NAME.
- `cargo run --profile fast` builds in seconds what `--release` takes a minute for.
- `cargo run -q --example demo -- --shot <file.ppm> [WxH]` saves one frame and exits. Any visual change must be looked at
  this way (`magick a.ppm a.png`), once wide and once at `560x900`.
- After a shader edit, or a change to a constant injected into one: `cargo test -q translate_shaders -- --ignored`
  (needs podman). After a change to the traced light: `cargo test -q --lib the_gpu_draws -- --ignored` (needs a window).
- After a change to `src/ffi.rs` or a type it exports:
  `cbindgen --config cbindgen.toml --output include/glyphlight.h 2>/dev/null`.
- After a change to `metal.rs`, or to what tests ask of the renderer: `CC_aarch64_apple_darwin=true
  AR_aarch64_apple_darwin=true cargo check -q --all-targets --target aarch64-apple-darwin`.

## Layout

In `src/`; `graphify outline src/FILE` lists what is in one.

- `app` window, loop, input. `ui` menus and widgets, laid out at size 1 and scaled when a panel closes. `renderer` GPU
  setup, the frame, `Look`. `metal` the same calls on macOS. `mesh` `Batch` and `Layers`, all the renderer accepts.
  `lib` holds the `prelude`. `camera`, `text`, `rand`, `profile` (times of stages), `film` (camera flights), `save` (saves).
- Light: `rays` triangles and their tree, `pool` work shared over the cores, `trace` the maps of lantern and moon, `lamps`, `probes` bounced light, `glow` light of `Glow`, `fog`,
  `shade` soft shadows, `gpu` all of these on the GPU with `shaders/trace.frag`, `tracer` the thread that does it, so
  light is one frame behind.
- World: `weather`, `ripples`, `plants`, `particles`, `path` (A* on a grid), `hair` (fur, coats, hair), `hairdo` (haircuts, beards), `physics` (Rapier).
- Figures: `rig`, `glb` (trusts nothing in a file), `human` (people, clothes, clips). `examples/gallery` shows them with
  animals, monsters and things. Other: `net` (friends over UDP; trusts nothing that arrives),
  `reload` (watched files), `audio`, `gamepad`, `ffi` the whole C interface.
- `shaders/`: `common.glsl` is in all of them, `cells.frag` and `letters.frag` pick the characters.
- Generated, never read or edited: `shaders/translated.metal`, `include/glyphlight.h`.
- `docs/GUIDE.md` for users, `docs/C_API.md` for C, `.claude/skills/` for agents (games get them with the crate or as the
  plugin of `.claude-plugin/`; their code is tested): keep them true when the API changes.

## Rules

- **What must change together** is in `.claude/pairs.md`, a fact a line. Before editing a shader, `Uniforms`, a map or
  texture layout, packing, or an exported type: `rg -i 'NAME|NAME' .claude/pairs.md` with all you touch, and heed each
  line. Never skip this: no test or graph sees most of it.
- **A new or updated crate**: follow `.claude/dependencies.md` before any of its code is built.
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

## Finding things

`graphify-out/` is a local map of the code. A lookup costs about 100 tokens, a whole file up to 30,000, so ask it first
and then read only the lines it names. Missing? `graphify update .`.

- `graphify def NAME`, `callers NAME`, `callees NAME`, `outline FILE`, `affected NAME --depth 1`. `Type.method` or
  `FILE:NAME` where a name is not unique.
- `graphify query "words from the code"` only when no name is known: it costs ten times as much.
- `callers` has searched the text too and lists what the graph lacks as `graph-miss`: count those as real, and do not grep
  again. `affected` does not list them.
- Shaders are not in the graph: `rg -n NAME src/shaders -g '!*.metal'`. Nor are the tests in `src/`: `graphify tests` finds
  none.
- Never read `graphify-out/` itself.

## Who does what

A subagent costs 35,000 tokens or more even for a small question, so start one only where it saves more.

- **The main session** looks things up itself, and makes changes of a few lines in one or two files itself.
- **cartographer** (Haiku): only when it would take more than about ten lookups to see what a task touches.
- **advisor** (Opus): a shader or data-layout change, a new system, or a coder that failed twice. It writes its plan to
  `target/plan-TASK.md`.
- **coder** (Sonnet): every larger change. Give it the task, the places and the plan's path; never retype or sum up a
  plan. One coder per independent step.

Every reply between agents is short: `file:line` and facts, no code that is in the repo, no account of what went well.
What failed, was skipped or is not sure is always said.
