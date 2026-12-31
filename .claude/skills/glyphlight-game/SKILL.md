---
name: glyphlight-game
description: >
  Makes a game with the Glyphlight engine: opening the window with app::run, the frame loop, keyboard,
  mouse and gamepad input, camera, Scene, static or streamed worlds, layers, text, sound, multiplayer, saving games
  and frames and the C interface, and what every kind of game is made of. Start here; it says which other Glyphlight
  skill to load. Use for "make a game with glyphlight", "a strategy game", "an RPG", "move the player", "follow camera", "add a menu", "settings screen", "add sound", "call it from C or Python". Not for
  lighting and the look (glyphlight-visuals), bodies and cloth (glyphlight-physics) or changing the
  engine itself (glyphlight-engine).
---

# Making a game with Glyphlight

Glyphlight draws an isometric world of characters. The game owns its state and gives the engine one function a
frame. A project without the engine yet: `glyphlight-start` first. What the game is made of, by kind (story, action,
strategy, puzzle, co-op and more), with recipes: [references/kinds-of-games.md](references/kinds-of-games.md).
Also load `glyphlight-assets` for people, animals and things, `glyphlight-visuals` for the look, `glyphlight-physics` for bodies and cloth,
`glyphlight-animation` for skeletons and clips, `glyphlight-particles` for fire, smoke and dust, and
`glyphlight-engine` only when the engine must change.

## When to use

- Starting a game, or adding input, camera, world loading, text, menus, sound or saving.
- Calling the engine from C, C++ or another language.

**Not this skill:** light and materials, simulation, engine internals.

## Workflow

1. **Inspect.** Read the engine version in `Cargo.lock`, the game's frame function and `examples/demo.rs`.
2. **Place the work.** One-time setup goes under `app.frame == 0`, `save::Saves` under `app.closing`, the rest runs
   each frame: input, simulation, fill `app.layers`, return a `Scene`.
3. **Choose the world path.** `load_world` for a world that fits, `Renderer::add` / `remove` for one that does
   not. Guide: "What to draw where" and "A world too large to load at once".
4. **Check.** `cargo clippy --all-targets`, then save a frame with `app.save_frame(path)`, convert it with
   `magick a.ppm a.png` and look, once wide and once narrow (such as 560x900). A pass shows the player, the
   ground and the words on screen. Ask the user to play and report how input and sound feel.

`use glyphlight::prelude::*;` brings what nearly every game needs, and `app.scene(player)` a plain `Scene` to change from.
While working, `cargo run --profile fast`; for players `cargo build --release` (profiles: `glyphlight-start`).

Guide (`docs/GUIDE.md`): "A whole program", "The frame", "A pointer of your own", "Finding a way", "Games for several players", "Saving", "Sound".

For friends over the network start from `examples/coop.rs`: the host decides, a guest moves its own figure at once
(`net::Inputs`), others are smoothed (`net::Track`), and every message that arrives is checked. Try it with `Net::worsen`.

A game's own fonts go in with `text::set_font(Face::Mono, &bytes)` before `app::run` (guide: "Fonts"; C: `gly_set_font`).
Fonts are not reloaded; figures and sounds can be, with `reload::Watch` (guide: "Reloading files while the game runs").

## Patterns

### Input, a follow camera and positioned sound

```rust
use glyphlight::app::App;
use glyphlight::camera::Camera;
use glyphlight::gamepad::PadState;
use glyphlight::glam::{Vec2, Vec3};
use glyphlight::miniquad::KeyCode;
use std::sync::Arc;

/// Movement on screen (x right, y away) and whether jump went down, from either device.
fn read(app: &App, last: &mut PadState) -> (Vec2, bool) {
    let held = |k| app.key_down(k) as i32 as f32;
    let keys = Vec2::new(held(KeyCode::D) - held(KeyCode::A), held(KeyCode::W) - held(KeyCode::S));
    // The pad has held states only: keep the last one to find a press.
    let jump = app.key_pressed(KeyCode::Space) || (app.pad.south && !last.south);
    *last = app.pad;
    ((keys + app.pad.stick).clamp_length_max(1.0), jump)
}

fn follow(target: &mut Vec3, player: Vec3, app: &App) -> Camera {
    // The same speed at any frame rate.
    *target += (player - *target) * (1.0 - (-6.0 * app.dt).exp());
    Camera { target: *target, screen: app.screen, zoom: 1.0, turn: 0.0 }
}

fn hear(app: &App, camera: &Camera, sound: &Arc<[f32]>, at: Vec3) {
    let Some(audio) = &app.audio else { return };
    let off = (at - camera.target).truncate();
    let gain = (1.0 - off.length() / 20.0).max(0.0);
    audio.play(sound.clone(), gain, (off.dot(camera.right()) / 8.0).clamp(-1.0, 1.0));
}
```

Walk along `camera.right()` and `camera.away()` (times the steer), so that a turned view still steers as the
screen shows. `camera.project(point)` gives window pixels with y up, the same as `app.mouse`.

### Menus

`ui::Ui` is immediate mode: keep one in the game and every frame call `ui.begin(app)`, the panels of the open page
(`ui.panel(place, columns, |ui| ..)` with `button`, `checkbox`, `slider`, `list`, `text`, `row`), then `ui.end(app)`.
`ui.back()` is Escape or the pad's east button; `wants_keys` and `wants_mouse` say when to leave input alone. Pages are
an enum of the game's. Start from `examples/menu.rs`. Guide: "Menus".

### Cutscenes

`app.edit_flight(path)` (`gly_edit_flight`) opens the in-engine camera editor; bind it to a debug key. Play what it
saved with `scene.camera = flight.at(time, app.screen)` from `film::Flight::load` (`gly_flight_load`,
`gly_flight_at`), counting `time` yourself. The game runs on under it: pause what must wait while `app.editing()` or
while a flight plays, and stream a large world round the flight's target. With a window loop of your own, run `film::Editor`
yourself; its `origin` shows a flight stored relative to a spot. See the guide, "Camera flights".

### The C route

`cargo build --release` makes the library; `include/glyphlight.h` is the whole interface. The frame is a
callback that fills a `GlyScene`, starting with `gly_run`. See `docs/C_API.md`: "Build and link", "A small
program", "Ownership", "Threads", "Failure", "Limits"; `examples/demo.cpp` shows more.

## Gotchas

- **A second `app::run` returns an error** → one window per program → make menus and levels states inside the
  one frame function.
- **`wants_keys` stays true after the menu closed** → `begin` and `end` were not called → call them every frame.
- **Figures vanish after one frame** → `app.layers` are empty each frame → push everything that moves anew.
- **Characters on a figure flicker as it moves** → it was drawn with loose `tube`s and `blob`s → draw it inside
  `app.layers.actors.figure(at, |b| ..)`; `Rig::draw` does so by itself. For the player set `Scene::player` each frame.
- **Ball or walker does nothing on the first frame** → physics queries see the last step → call `step` first
  or accept one idle frame.
- **A cut or teleport shows old light for a frame** → light is one frame behind → change `Scene::cut`.
- **A static world is slow to load or takes hundreds of MB** → the great light is traced from the origin →
  keep it near the origin, or stream it with `Renderer::add`. Static worlds lie in x and y from 0 to 1024.
- **Hills, valleys or towers** → set `look.heights` to the map's lowest and highest point before loading; without it the
  ground is the plane at height 0 and nothing may stand above 61.
- **A `dt`-based timer runs slow after a stall** → `app.dt` is held to 0.05 s → use it for play, not for
  wall-clock time.
- **No sound and no error to handle** → no audio device; the engine prints a line and runs silent. One-shots
  past 32 at once are dropped, and loops are silent until `set_loop` raises them.
- **Progress lost on close** → nothing saved in the last call → `Saves::write` (C: `gly_saves_write`) when `app.closing`
  is set, and now and then before.
- **A broken save is wiped** → `Err` of `Saves::read` taken for `None` → `Err` is not `None`: never start afresh over it
  silently.
- **`path::Grid::find` gives `GaveUp`** → the limit is in cells searched, and a goal that cannot be reached spends all
  of it → a larger limit, or a nearer goal, and not every frame.
- **Searches cost far more than the way is long** → all ground costs more than 1 → give the common ground cost 1.
- **A PlayStation or Switch pad does nothing on Windows** → only XInput is read there → keep a keyboard path.

## Related skills

- `glyphlight-start`, `glyphlight-assets`, `glyphlight-visuals`, `glyphlight-physics`, `glyphlight-animation`, `glyphlight-particles`,
  `glyphlight-engine`.
- Optional, if installed: `game-loop`, `input-systems`, `camera-systems`, `audio-design`.

## Version notes

Last verified 2026-12-31, glyphlight 0.8.0.

- The C binary interface is not promised between versions: use header and library from the same build.
