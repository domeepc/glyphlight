# The C interface

`include/glyphlight.h` is the whole interface. It works from C11, C++17 and any language that can call C.

## Build and link

`cargo build --release` makes the library in `target/release`. Building needs Rust, a C compiler and libclang.

### Linux (tested)

Shared library, `libglyphlight.so`:

```sh
g++ -std=c++17 -Iinclude main.cpp -o app -Ltarget/release -lglyphlight -Wl,-rpath,"$PWD/target/release"
```

Static library, `libglyphlight.a`:

```sh
g++ -std=c++17 -Iinclude main.cpp -o app target/release/libglyphlight.a \
    -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
```

The program needs X11 or Wayland and OpenGL 3.3 to open a window. Sound uses ALSA or PulseAudio. These are loaded
when it runs, so they are not linked.

### macOS (only in CI, shared library)

```sh
clang++ -std=c++17 -Iinclude main.cpp -o app -Ltarget/release -lglyphlight -Wl,-rpath,"$PWD/target/release"
```

The static library also needs system frameworks. This command lists them. It was not tried on a Mac.

```sh
cargo rustc --release --lib --crate-type staticlib -- --print native-static-libs
```

### Windows (only in CI, without a window)

CI builds the library and runs its tests with the Microsoft toolchain. Cross-compiling for `x86_64-pc-windows-gnu` needs a workaround: `maudio-sys` ships C enums of
the wrong sign for this target, so its `pregen_bindings/miniaudio-*/x86_64-pc-windows-gnu.rs` must first be replaced
by the `-msvc.rs` file next to it.

With the Microsoft toolchain the build should make `glyphlight.dll` with `glyphlight.dll.lib`, and the static `glyphlight.lib`. Link the first
import library and put the DLL next to the program. For the static library, run the command above to list what else
to link.

## A small program

A lit block on stone ground. Escape closes the window.

```cpp
#include "glyphlight.h"

static void frame(GlyApp *app, void *, GlyScene *scene) {
    GlyInput input;
    gly_input(app, &input);
    if (input.closing) return;
    if (input.frame == 0) {
        GlyBatch *world = gly_batch_new();
        gly_batch_block(world, {16, 16, -0.5f}, {12, 12, 0.5f}, 0, {0.3f, 0.3f, 0.25f}, GLY_MATERIAL_GROUND);
        gly_batch_block(world, {18, 16, 0.6f}, {0.6f, 0.6f, 0.6f}, 0.4f, {0.5f, 0.35f, 0.2f}, GLY_MATERIAL_WOOD);
        const GlyChunk chunk = {{16, 16}, world};
        gly_load_world(app, &chunk, 1);
        gly_batch_free(world);
    }
    gly_batch_text(gly_layer(app, GLY_LAYER_UI), {20, 20}, GLY_FACE_TITLE, 32, {1, 1, 1}, "Hello");
    if (gly_key_pressed(app, GLY_KEY_ESCAPE)) gly_quit(app);
    scene->camera_target = {16, 16, 0};
    scene->lantern = {16, 16, 1.5f};
    scene->lantern_radius = 9;
}

int main() {
    const GlyConfig config = {"Hello", 1280, 720, false, true};
    return gly_run(&config, frame, nullptr) ? 0 : 1;
}
```

`examples/demo.cpp` shows bodies, cloth, a walking character, sound and loose glyphs. `examples/physics.py` calls the
library from Python without a window. In other languages, declare every argument and return type. Pointers and body
ids are 64 bits wide.

## Units

- z is up. Lengths are world units.
- Colours are red, green and blue from 0.
- Window positions are pixels with y up.
- Sounds are mono, 44100 samples a second.

## Ownership

- You free what a `_new` function returns, once, with its `_free`. Freeing NULL does nothing.
- Never free a sound or a physics world twice. This is not checked.
- A `GlyFlight *` is yours from `gly_flight_load` until `gly_flight_free`. A freed one is refused.
- A `GlySaves *` is yours from `gly_saves_new` until `gly_saves_free`. A freed one is refused.
- `GlyApp *` and the batches of `gly_layer` are borrowed. They are good only inside the callback. Never free a layer.
- Everything you pass in is copied. You may free or change it right after the call.

## Threads

- Call `gly_run` once in a program. On macOS call it from the main thread.
- Use a `GlyApp *` only inside the callback, on the thread that runs it.
- Batches, sounds, physics worlds, nets and grids may be used on any thread, but by one thread at a time.
- A `GlySaves` may be used on any thread, by one thread at a time a handle.
- Callbacks must not throw or `longjmp`.

## Functions

| Group | Function | What it does |
|---|---|---|
| App | `gly_run` | Opens the window and calls you every frame |
| | `gly_quit` | Closes the window after this frame |
| | `gly_input` | Clock, window size, mouse, gamepad, closing |
| | `gly_key_down` | Whether a key is held |
| | `gly_key_pressed` | Whether a key went down this frame |
| | `gly_save_frame` | Saves this frame as a PPM picture |
| | `gly_set_profile` | Shows where each frame's time goes, and times the graphics card |
| | `gly_profile` | The time of each stage, -1 while never measured; gives how many stages there are |
| | `gly_compare` | Measures what each switch of the look now on costs |
| | `gly_costs` | What `gly_compare` found, 0 entries until it is done |
| Drawing | `gly_load_world` | Uploads the static world |
| | `gly_add_chunk` | Adds one chunk of a world too large to load at once, and gives its key |
| | `gly_remove_chunk` | Takes a chunk out again |
| | `gly_layer` | One of the four per-frame batches |
| | `gly_look_default` | The starting look |
| | `gly_set_look` | Bloom, fog, anti-aliasing, boughs, tints |
| | `gly_set_grain` | Size of the characters, 0.5 to 2; smaller is finer |
| | `gly_set_world_grain` | Size of the static world's characters beside the grain, 0.5 to 2 |
| | `gly_batch_set_fine` | Solids added from now on are written with the small characters of figures |
| | `gly_set_figures` | Figures' own grain, share of the wash and depth of shade |
| | `gly_set_wash` | How much of a cell's own colour lies behind its letter, 0 to 1 |
| | `gly_set_stroke` | Width of the strokes of wind-blown loose glyphs, 0.25 to 1 |
| | `gly_set_shade` | Darkens the picture from its edges, for words to stand in; the UI stays as it is |
| | `gly_set_slice` | Cuts the finished picture along a line and slides its sides apart; the UI stays whole |
| | `gly_set_sky` | Where the sun or moon stands, the tints of its straight and all-round light, its face in water, cloud shadows |
| | `gly_set_weather` | Rain, snow, wet, lying snow and wind |
| | `gly_set_puddles` | How much of the ground can hold a puddle, and how full they are |
| | `gly_settle` | Lets time pass over the ground: rain wets it and fills the puddles, snow lies, both go again |
| | `gly_underfoot` | Whether a place is in a puddle, in snow, wet or under a roof (`GlyUnderfoot`) |
| | `gly_set_plants` | Plants lean with the wind, gusts run through them, and walkers tread them down |
| | `gly_set_shadows` | Shadows that answer the light, soft with distance, and darker corners |
| | `gly_set_walkers` | Where figures besides the player stand, for the same |
| | `gly_ripple` | A step in water: rings, and drops that jump up |
| | `gly_set_lamps` | Lights besides the lantern, up to 32 units far; those that matter most to the view are obeyed |
| | `gly_set_lamp_limit` | How many of them are obeyed at once, 6 unless set. Set it at loading: a change drops the light traced so far |
| | `gly_set_deep` | Bounced light in halls and caves: dark when closed, and the sun bounces |
| | `gly_set_shafts` | The great light seen in the dust, coloured behind `GLY_MATERIAL_GLASS`, and lamps glowing in the air, 0 to 4 |
| | `gly_set_heights` | The lowest and highest point of the map: all between is lit and drawn right, and the ground is its triangles |
| | `gly_set_glow_light` | How strongly every `GLY_MATERIAL_GLOW` surface lights what is round it, 0 to 8; 1 is usual and the default |
| | `gly_set_glow_shadows` | Figures shadow the light of what glows too, softly; off at the start |
| | `gly_set_open` | Dissolves what stands above a height within a radius, to look into a hall |
| | `gly_set_cursor` | A mouse pointer of characters in place of the system's |
| | `gly_project` | World point to window pixels |
| | `gly_set_turn` | Turns the view about the vertical, in radians |
| | `gly_fade` | How much of a chunk of the world is drawn, 0 to 1 |
| UI | `gly_ui_begin` | Takes the frame's input for the menus; once a frame |
| | `gly_ui_end` | Draws them into `GLY_LAYER_UI`; once a frame |
| | `gly_ui_style` | Size and colours |
| | `gly_ui_panel`, `gly_ui_panel_end` | A box of widgets, placed in the window |
| | `gly_ui_row`, `gly_ui_row_end` | Widgets side by side |
| | `gly_ui_column`, `gly_ui_column_end` | Widgets below each other, in one cell of a row |
| | `gly_ui_label` | A line of text |
| | `gly_ui_button` | True when pressed |
| | `gly_ui_checkbox` | On or off |
| | `gly_ui_slider` | A number within a range |
| | `gly_ui_list` | One of several items |
| | `gly_ui_text` | A line to type in, edited in the caller's buffer |
| | `gly_ui_back` | Escape or the pad's east button: close the page |
| | `gly_ui_wants_mouse` | The game should leave the mouse alone |
| | `gly_ui_wants_keys` | The game should leave the keys and the pad alone |
| Camera flights | `gly_flight_load` | Reads a flight held in memory, as the editor saves it (see the guide) |
| | `gly_flight_free` | Frees it |
| | `gly_flight_duration` | Seconds to its last key; -1 on a bad handle |
| | `gly_flight_at` | Puts a scene's camera and the turn where the flight is at a time |
| | `gly_edit_flight` | Opens the editor on a file, a new one if there is none |
| | `gly_editing` | Whether the editor is open |
| Batches | `gly_batch_new` | A new empty batch |
| | `gly_batch_free` | Frees it |
| | `gly_batch_clear` | Empties it |
| | `gly_batch_append` | Adds a copy of another batch |
| | `gly_batch_put` | The same, turned and moved: a thing made once, put down anywhere or into a hand |
| | `gly_batch_figure` | Begins a figure whose characters go along with it, so that it does not flicker; NULL ends it |
| | `gly_batch_mesh` | Triangles |
| | `gly_batch_tube` | A tube through rings |
| | `gly_batch_blob` | An ellipsoid |
| | `gly_batch_block` | A box |
| | `gly_batch_glyph` | One loose character |
| | `gly_batch_sprig` | One character of a plant that bends as a whole |
| | `gly_batch_plant` | A patch of grass or reeds, a bush or a tree (`GlyPlant`) |
| | `gly_batch_water_tile` | A character floating on water |
| | `gly_batch_text` | A line of text for the UI layer |
| | `gly_set_font` | Writes a face in a font of yours, before `gly_run` |
| | `gly_text_width` | How wide that text is |
| People | `gly_human_default` | Someone 1.8 tall, bare |
| | `gly_human_new` | A rig of someone of any height, build and dress, with 14 clips (`GlyWear`) |
| | `gly_human_measures` | The radii of the head, for hair, and the speeds of the walk and the run |
| | `gly_pose_hand` | Gives a hand a shape (`GlyGrip`) |
| | `gly_pose_hold` | Turns back joints that were bent too far |
| Rigs | `gly_rig_load` | Reads a `.glb` file held in memory |
| | `gly_rig_new` | An empty rig |
| | `gly_rig_free` | Frees it |
| | `gly_rig_set_rate` | How many poses a second: 12 keeps a figure's characters still in between |
| | `gly_rig_add_bone` | Adds a bone under another |
| | `gly_rig_add_part` | Hangs the solids of a batch on a bone |
| | `gly_rig_bone` | The index of a bone by name |
| | `gly_rig_clip` | The index of a clip by name |
| | `gly_rig_duration` | How long a clip is |
| Poses | `gly_pose_new` | A pose of a rig, at rest |
| | `gly_pose_free` | Frees it |
| | `gly_pose_rest` | Back to rest |
| | `gly_pose_sample` | What a clip shows at a time |
| | `gly_pose_blend` | Some of the way to another pose, whole or from a bone on |
| | `gly_pose_get` | One bone's place in its parent |
| | `gly_pose_set` | Sets that |
| | `gly_pose_reach` | Two bone IK: a foot or hand to a point |
| | `gly_pose_bone_at` | Where a bone is in the world |
| | `gly_pose_draw` | Models the posed rig into a batch |
| | `gly_pose_draw_instanced` | The same, bent on the graphics card: for crowds |
| Fur and hair | `gly_batch_index_count` | Where the next solid in a batch begins |
| | `gly_fur_default` | A coat to start from |
| | `gly_batch_fur` | Grows fur on what was added since |
| | `gly_coat_default` | A coat of hair to start from (`GlyCoat`; `kind` 1 is scales) |
| | `gly_coat_new` | Plants strands or scales on a shape at rest, to keep |
| | `gly_coat_named` | A pelt by name, for an animal of any height |
| | `gly_coat_new_zoned` | The same as `gly_coat_new`, combed and as long as each `GlyZone` of an animal says |
| | `gly_coat_grow` | Grows them on the shape as it now is, each frame |
| | `gly_coat_grow_instanced` | The same, built on the graphics card: for crowds and thick coats |
| | `gly_coat_free` | Frees it |
| | `gly_scalp` | Roots for a plain head |
| | `gly_hair_new` | Hair, a mane or a tail |
| | `gly_cut_default` | A haircut to start from (`GlyCut`) |
| | `gly_cut_named` | One by name: "bob", "braid", "topknot" |
| | `gly_hair_cut` | Hair cut and tied for a head, which lies along it |
| | `gly_beard_default` | A beard to start from (`GlyBeard`) |
| | `gly_beard_named` | One by name: "stubble", "goatee", "long" |
| | `gly_hair_beard` | A beard for the same head, stepped, drawn and freed as hair is |
| | `gly_hair_free` | Frees it |
| | `gly_hair_style_default` | A style to start from |
| | `gly_hair_set_style` | Sets how it looks and hangs |
| | `gly_hair_set_rate` | How many times a second it swings on: the rate of its figure keeps its characters still |
| | `gly_hair_step` | Lets it swing for a moment |
| | `gly_hair_draw` | Models it into a batch |
| Particles | `gly_emitter_preset` | Fire, smoke, sparks, dust or leaves to start from (`GlyEmitterKind`) |
| | `gly_emitter_new` | An emitter |
| | `gly_emitter_free` | Frees it |
| | `gly_emitter_set` | Changes it; what is in the air goes on |
| | `gly_emitter_burst` | Many at once |
| | `gly_emitter_step` | Lets it burn for a moment, in the wind and among the world's solids |
| | `gly_emitter_draw` | Adds its particles to a batch |
| | `gly_emitter_lamp` | The one light that all of it gives, for `gly_set_lamps` |
| Sound | `gly_sound_new` | A sound from samples |
| | `gly_sound_free` | Frees it |
| | `gly_audio_open` | Opens the device with looping sounds |
| | `gly_play` | Plays a sound once |
| | `gly_loop` | Raises or lowers a loop |
| | `gly_volume` | Master volume |
| Physics | `gly_physics_new` | A world of bodies |
| | `gly_physics_free` | Frees it |
| | `gly_physics_step` | Lets time pass |
| | `gly_body_def_default` | A body to start from |
| | `gly_body_add` | Adds a ball, box or capsule |
| | `gly_body_add_mesh` | Adds a fixed body shaped like a batch |
| | `gly_body_remove` | Takes a body out |
| | `gly_body_transform` | Where it is |
| | `gly_body_set_transform` | Puts it somewhere |
| | `gly_body_velocity` | How fast it moves |
| | `gly_body_set_velocity` | Sets that |
| | `gly_body_impulse` | Strikes it |
| | `gly_body_move` | Sends a kinematic body |
| | `gly_character_move` | Walks a kinematic body, sliding along walls |
| | `gly_ray_cast` | First body along a ray |
| | `gly_next_contact` | Bodies that began or stopped touching |
| | `gly_body_smooth_transform` | Where it is, blended between the last two steps |
| Zones and layers | `gly_zone_add` | A place bodies pass through, moved and removed as a kinematic body |
| | `gly_next_visit` | Bodies that entered or left a zone |
| | `gly_body_set_layers` | What it is, and what it meets, 32 bits each |
| | `gly_ray_cast_layers` | First body of some layers along a ray |
| | `gly_overlap` | Ids of the bodies a shape would overlap; gives how many there are |
| Joints | `gly_joint_default` | A joint to start from |
| | `gly_joint_add` | Joins two bodies, or one to the world |
| | `gly_joint_motor_speed` | Drives a hinge or slider at a speed |
| | `gly_joint_motor_position` | Drives it to an angle or distance, and holds it |
| | `gly_joint_motor_off` | Lets it swing free |
| | `gly_joint_remove` | Takes a joint out |
| Cloth | `gly_cloth_def_default` | A cloth to start from |
| | `gly_cloth_add` | Adds a sheet of cloth |
| | `gly_cloth_hold` | Holds a point to a body, or in the air (`GLY_NO_BODY`) |
| | `gly_cloth_move_hold` | Moves a point held in the air |
| | `gly_cloth_release` | Lets a point go |
| | `gly_cloth_point` | Where a point is |
| | `gly_cloth_draw` | Models it into a batch |
| | `gly_cloth_draw_smooth` | The same, blended between the last two steps |
| | `gly_physics_wind` | Sets the wind, which blows cloth only |
| Pathfinding | `gly_grid_new` | A grid of cells to find ways over |
| | `gly_grid_free` | Frees it |
| | `gly_grid_set` | Writes a rectangle of cells: height and cost |
| | `gly_grid_find` | The cheapest way from one place to another (`GlyRoute`) |
| Network | `gly_net_key` | A new random key, 64 digits: whoever has it can join |
|  | `gly_net_host` | Hosts a game on a UDP port |
|  | `gly_net_join` | Asks a host to be let in, with a greeting |
|  | `gly_net_free` | Leaves, or closes the game for all |
|  | `gly_net_port` | The port in use |
|  | `gly_net_update` | Takes in what has arrived, once a frame |
|  | `gly_net_next` | What happened: someone came, left or sent something |
|  | `gly_net_send` | Puts a message in line for a peer (`GlySend`) |
|  | `gly_net_flush` | Sends what is in line, once a frame |
|  | `gly_net_remove` | Puts a guest out |
|  | `gly_net_worsen` | Delays and loses what is sent, to try a game out |
| Smoothing | `gly_track_new` | Draws what another moves a little in the past, evenly |
|  | `gly_track_free` | Frees it |
|  | `gly_track_push` | Where it was at a time |
|  | `gly_track_step` | Where to draw it now |
|  | `gly_inputs_new` | What a guest did and the host has not confirmed |
|  | `gly_inputs_free` | Frees it |
|  | `gly_inputs_push` | Adds one and gives its number |
|  | `gly_inputs_confirm` | Lets go of those up to a number |
|  | `gly_inputs_get` | One of those left, to do again |
| Saves | `gly_saves_new` | A game's saves, in the system's folder or one of its own |
|  | `gly_saves_free` | Frees it |
|  | `gly_saves_write` | Saves a slot and keeps the old save as the backup |
|  | `gly_saves_read` | The save of a slot, or its backup |
|  | `gly_saves_list` | The slots written, newest first |
| Reloading | `gly_watch_new` | Says which files changed on disk |
|  | `gly_watch_free` | Frees it |
|  | `gly_watch_add` | Watches a file and gives its number |
|  | `gly_watch_next` | The number of one that changed, -1 when none |

A `GlyRig` and its `GlyPose`s are handles of their own kinds: each call checks that they are live, of the right
kind, and that the pose has a transform for every bone of the rig. Loading takes the bytes of a `.glb` file, not a
path; [the guide](GUIDE.md#from-blender) says how to export one. A rig built in code is animated by `gly_pose_set`;
there is no call to make clips. Hair from `gly_hair_new` and an emitter from
`gly_emitter_new` are handles of their own kinds too, as is a coat from `gly_coat_new`. With NULL for the app, `gly_emitter_step` needs no window.

A `GlyWatch` is a handle of its own kind too. Add a file before first reading it. When `gly_watch_next` gives its number,
read the file and call `gly_rig_load`, and only if that is not NULL free the old rig. Then `gly_pose_rest` the poses with
the new one, look bones and clips up again and plant coats anew: a pose with as many bones in another order is not
noticed. More in [the guide](GUIDE.md#reloading-files-while-the-game-runs).

## Menus

Immediate mode: say each frame what is on the page, and act on what returns `true`. Call `gly_ui_begin` and `gly_ui_end`
once every frame, also with no menu open; that is how it learns that a page went away. Keys, mouse and gamepad all work.

```c
static bool open = true, shadows = true;
static float volume = 0.5f;
static char name[17] = "Ada";
gly_ui_begin(app);
if (open) {
    gly_ui_panel(app, (GlyVec2){0.5f, 0.5f}, 32);
    gly_ui_slider(app, "Volume", &volume, 0.0f, 1.0f, 0.1f);
    gly_ui_checkbox(app, "Shadows", &shadows);
    gly_ui_text(app, "Name", name, sizeof name);
    if (gly_ui_button(app, "Close") || gly_ui_back(app)) open = false;
    gly_ui_panel_end(app);
}
gly_ui_end(app);
```

`gly_ui_style` takes every field of a `GlyUiStyle`. The defaults: `size` 22, `text` (0.9, 0.95, 0.85), `back`
(0.03, 0.035, 0.05), `field` (0.09, 0.10, 0.13), `focus` (0.42, 0.27, 0.08), `lit` (1.0, 0.9, 0.6). Two widgets of one
label are told apart by their order. How layout and input work is in [the guide](GUIDE.md#menus).

## Network

How such a game is built is in [the guide](GUIDE.md#games-for-several-players), and `examples/net.py` runs both ends. A
`GlyNet`, a `GlyTrack` and a `GlyInputs` are handles of their own kinds. The `bytes` of a `GlyNetEvent` are borrowed until
the next `gly_net_next`, and come from someone else: check them before use. `gly_net_host` takes the port as it is
given, 0 for any that is free.

```c
char key[65];
gly_net_key(&key);
GlyNet *net = gly_net_host(7777, key, 1, 7);
/* each frame */
GlyNetEvent event;
gly_net_update(net);
while (gly_net_next(net, &event)) { /* event.kind: GLY_NET_KIND_JOINED, _LEFT or _MESSAGE */ }
gly_net_send(net, 1, state, state_len, GLY_SEND_ONCE);
gly_net_flush(net);
```

## Saves

The rules, the folders and the limits are in [the guide](GUIDE.md#saving). The bytes are yours: give them a version, and
check them when they come back. The `bytes` of a `GlySave` are borrowed from the `GlySaves`: they are good until the next
`gly_saves_read` or `gly_saves_free` with it, and writing does not change them.

```c
GlySaves *saves = gly_saves_new("The Wood", NULL); /* NULL: the system's folder */
GlySave save;
uint32_t found = gly_saves_read(saves, "slot-1", &save);
if (found == GLY_SAVE_READ_REFUSED) { /* say so, and do not start afresh over it */ }
if (found >= GLY_SAVE_READ_NEWEST && save.version == 1) { /* parse save.len of save.bytes */ }
gly_saves_write(saves, "slot-1", 1, state, state_len); /* when input.closing, and now and then */
GlySlot slots[8];
size_t count = gly_saves_list(saves, slots, 8); /* how many there are, newest first */
gly_saves_free(saves);
```

## Failure

Bad input never crashes. The call does nothing, writes one line to stderr and returns `false`, `NULL`, 0,
`GLY_NO_BODY` or `GLY_NO_JOINT`. `gly_ray_cast`, `gly_next_contact`, `gly_net_next`,
`gly_track_step` and `gly_inputs_get` also return `false`, silently, when there is nothing to report, and so do
`gly_net_send` and `gly_net_remove` for a peer that is gone. So is `GLY_SAVE_READ_NONE`, of a slot never written; the
failure value of `gly_saves_read` is `GLY_SAVE_READ_REFUSED`, 0. `gly_grid_find` returns `GLY_ROUTE_REFUSED`, also 0, and
writes nothing. `gly_watch_next` gives -1 silently when nothing has changed.

Refused input includes:

- null pointers, unknown enum values, too long arrays
- numbers that are not finite or are beyond a million
- mesh indices out of range or not in threes, normals of no length
- tubes with fewer than 2 rings, or with rings on top of each other
- rotations of all zeros (start from `gly_body_def_default`)
- body sizes outside 0.001 to 10000
- `gly_body_move` and `gly_character_move` on a body that is not kinematic
- `gly_body_set_transform`, `gly_body_set_velocity` and `gly_body_impulse` on a cloth
- a joint of an unknown body or a cloth, of a body to itself, with an axis of no length, limits out of order, outside
  -pi to pi on a hinge or on a fixed or ball joint; a motor on those two, or with a force below 0
- cloth of fewer than 2 or more than 32 points a way, points closer than 0.02, edges longer than 100 or parallel,
  a weight outside 0.01 to 1000, a stiffness outside 0 to 60
- a point outside its cloth, a body id passed as a cloth, a cloth held by a cloth
- wind longer than 50
- a key that is not 64 hexadecimal digits, a greeting over 255 bytes, more than 1024 guests, a message over 1200 bytes
  (`GLY_SEND_ONCE`) or 1048576 (`GLY_SEND_SURELY`), an input over 1200
- a flight whose text is not one (see the guide, "Camera flights"), and `gly_edit_flight` on such a file or while the
  editor is open
- a plant's size outside 0.1 to 32, a step's strength outside 0 to 1
- an emitter's `most` outside 1 to 5000, a life outside 0.01 to 600 seconds, or no characters
- more than 200000 tufts of fur in a call, hair of no locks or more than 4096
- a haircut or beard with a share outside 0 to 1, `aside` outside -1 to 1, `tails` outside 1 to 12, over 20 heads long or in more than 2000 locks, a head outside 0.01 to 100 a way,
  a cut, beard or pelt of no such name, more than 256 zones to a coat
- a coat of more than 200000 strands, scales or rows of scales over its triangles, and `gly_coat_grow` or
  `gly_coat_grow_instanced` on fewer triangles than it was planted on
- in the menus: a `place` outside 0 to 1, `columns` outside 1 to 200, `cells` outside 1 to 64, `rows` outside 1 to
  100, a slider with `low` not below `high` or a `step` below 0, a style's size outside 4 to 200 or colour outside 0 to 16
- a `gly_ui_text` buffer with no NUL within `capacity`, a capacity outside 1 to 65536, or text that is not UTF-8 (which
  is left as it is); a widget outside a panel, or an end without its begin
- a slot or a game name that is not one, an empty save folder, a save over 64 MiB
- a grid's cell side outside 0.01 to 1000, a cost above 255, cells beyond -1073741824 to 1073741824, a `step` below 0,
  a `limit` above 4194304, NULL `points` with a `capacity` above 0

A scene with bad numbers is replaced by a plain view of the origin.

A bad pointer that is not null cannot be detected. Neither can a `bool` that is not 0 or 1.

## Joints

A joint is made between bodies as they stand: `at` and `axis` are in the world, and the pose they are in is where
angles and distances count from, as seen from `to`. `GLY_NO_BODY` in `to` hangs `body` on the fixed world. Joined
bodies do not collide with each other, and removing one removes its joints. A motor's `force` is the most it may use, a
torque for a hinge.

```c
GlyJoint hinge = gly_joint_default();           /* about z */
hinge.body = door;
hinge.at = (GlyVec3){8.0f, 8.0f, 1.0f};         /* the edge it turns about */
uint64_t id = gly_joint_add(physics, &hinge);
gly_joint_motor_position(physics, id, 1.5f, 100.0f); /* swing open */
```

## Cloth

A cloth is a grid of points, named by column (along `across`) and row (along `down`). The physics world owns it. Its id
is a body id: `gly_body_remove` frees it, `gly_body_transform` gives its middle, and rays and contacts report it. Model
it anew each frame with `gly_cloth_draw`. It and dynamic bodies shove each other, a walking character passes into it and
parts it, and it passes through itself and other cloth. It sleeps only in still air. Removing the body that holds it
lets it fall.

## Pathfinding

A `GlyGrid` is a handle of its own kind: the ground as the game tells it, a height and a cost for each cell. A cost of 0
is not walkable, 1 the cheapest ground; what was never set is not walkable. What a search does and what it cannot do is
in [the guide](GUIDE.md#finding-a-way).

```c
GlyGrid *grid = gly_grid_new(1.0f);             /* cells of one unit */
gly_grid_set(grid, 0, 0, 64, 64, chunk);        /* GlyCell chunk[64 * 64], rows along x */

GlyVec3 way[256];
size_t count;
uint32_t route = gly_grid_find(grid, from, to, 0.3f, 5000, way, 256, &count);
if (route == GLY_ROUTE_FOUND) { /* walk way[0] to way[count < 256 ? count - 1 : 255] */ }
gly_grid_free(grid);
```

`limit` is the most cells searched and `step` the most two neighbouring cells may differ in height. With more points than
`capacity` the first are written and `count` says how many there are: walk those and search again from where they end.

## Limits

- A chunk given to `gly_add_chunk` must lie in x and y from -5000 to 5000, and z from -1000 to 1000 or within the range of `gly_set_heights`. It is made
  ready on the calling thread, a few milliseconds for a full one: add one a frame.
- The static world must lie in x and y from 0 to 1024, and z from -1000 to 1000 or within the range of
  `gly_set_heights`, which takes two finite numbers within a million, the lower first; set it before the world goes in. A large world is slow to load and
  takes hundreds of megabytes, as the moonlight starts at the origin.
- There is one lantern and one great light, sun or moon.
- Characters 32 to 127 only. Other bytes in text show as `?`.
- One gamepad, and on Windows only one that speaks XInput, as Xbox's do. Not yet tried with a real pad on macOS and
  Windows.
- A ray or a character sees bodies as of the last step. Before the first step it sees none.
- A cloth of 16 by 16 points is cheap; 32 by 32 lying on things can take several milliseconds a step, and stretches
  more when it moves fast.
- Without a sound device the sound calls succeed and nothing is heard.

## Versions

The version is in `Cargo.toml`. There is no promise yet that a new version keeps the binary interface. Use the header
and the library from the same build. Functions are added rather than changed. A changed function needs a new version.
