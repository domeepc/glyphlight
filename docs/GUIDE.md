# Guide

How to make a game with Glyphlight in Rust. To put it into a project, with the build settings worth copying, see
[Use it](../README.md#use-it) in the README. The ideas are the same from C; the names there are in [C_API.md](C_API.md).
`cargo doc --open` has every function.

## A whole program

```rust,no_run
use glyphlight::prelude::*;

fn main() -> Result<(), &'static str> {
    let middle = vec3(64.0, 64.0, 0.0);

    // What never moves: 40 units of ground.
    let mut ground = Batch::default();
    ground.sheet(vec2(44.0, 44.0), 40.0, 80, Material::Ground, |_| (0.0, vec3(0.2, 0.24, 0.16)));

    let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
    physics.add_mesh(&ground);
    let ball = physics.add(&Body {
        shape: Shape::Ball(0.6),
        position: middle + Vec3::Z * 6.0,
        restitution: 0.6,
        ..Default::default()
    });

    let mut world = Some(ground);
    app::run(Config { title: "Ball".into(), ..Default::default() }, move |app| {
        if let Some(ground) = world.take() {
            app.renderer.load_world(&[(Vec2::splat(64.0), ground)]);
            app.renderer.look.antialias = true;
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        if app.key_pressed(KeyCode::Space) {
            physics.impulse(ball, vec3(0.0, 0.0, 5.0));
        }
        physics.step(app.dt);

        let (at, _) = physics.transform(ball).unwrap_or((middle, Quat::IDENTITY));
        app.layers.actors.blob(at, Vec3::splat(0.6), 0.0, vec3(0.8, 0.3, 0.2), Material::Cloth);
        text::print_centred(
            &mut app.layers.ui,
            vec2(app.screen.x * 0.5, 40.0),
            Face::Title,
            32.0,
            Vec3::ONE,
            "Space: jump",
        );
        Scene {
            // Else on the ball.
            camera: Camera { target: middle, screen: app.screen, zoom: 1.0, turn: 0.0 },
            lantern: (middle + vec3(1.5, -1.5, 1.5), 9.0),
            ..app.scene(at)
        }
    })
}
```

## The frame

`app::run` opens the window and calls your function once a frame. You fill `app.layers`, which are empty each time, and
return a `Scene`: where the camera is, where the lantern is, how bright the moon is. `app.scene(player)` is a plain one to
change from. When the window closes, your
function is called a last time with `app.closing` set. [Save the game](#saving) there; nothing is drawn.

Units: z is up, 1 is about a metre, angles are in radians and colours go from 0 to 1. `camera::RIGHT` and
`camera::AWAY` are the ground directions that point right and up on the screen.

## What to draw where

A `Batch` holds shapes: `tube`, `blob`, `block`, `sheet`, `glyph`, `puff`, `water_tile`, `plant`.

| Put in | For |
|---|---|
| `Renderer::load_world` | Scenery that never moves, in chunks of (centre, batch). Slow to load, cheap to draw |
| `Renderer::add`, `remove` | The same, a chunk at a time, for a world too large to load at once (below) |
| `Renderer::fade` | How much of one of those chunks is drawn, 0 to 1. Its light is still traced, so a room without its roof stays dark |
| `Camera::turn` | Radians the view is turned about the vertical; `Camera::right()` and `away()` are the screen's directions on the ground. The world and its moon stay put |
| `layers.actors` | Figures and whatever moves. Draw each inside `Batch::figure`, and its characters go along with it and do not flicker (`Rig::draw` does so by itself); all else here goes by `Scene::player` |
| `layers.still` | Things that lie still but may go, such as an item to pick up |
| `layers.close` | Large pictures near the eye, such as a face |
| `layers.ui` | Text and marks on the screen, in window pixels with y up; `ui::Ui` draws its menus here ("Menus") |

`Material` sets which characters a surface is made of and how it takes light. `Glow` ignores the light, blooms and lights what is round it (see `glow_light`). Pure
black is the contact shadow: put a flat black blob under a thing to ground it. With `look.shadows` such blobs are
left out, as the traced shade takes their place.

## A world too large to load at once

Keep only what is near loaded. A `renderer::Piece` is a chunk made ready, the slow part, and can be made on any thread;
`Renderer::add` puts it in the world and gives the key that `remove` takes it out by.

```rust,no_run
use glyphlight::glam::{IVec2, Vec2, Vec3, ivec2};
use glyphlight::mesh::{Batch, Material};
use glyphlight::renderer::{Piece, Renderer};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};

/// Units to the side of a chunk, and how many chunks are kept each way of the camera's.
const SIDE: f32 = 32.0;
const NEAR: i32 = 3;

fn build(at: IVec2) -> Piece {
    let mut b = Batch::default();
    let corner = at.as_vec2() * SIDE;
    b.sheet(corner, SIDE, 64, Material::Ground, |_| (0.0, Vec3::new(0.2, 0.24, 0.16)));
    Piece::new(corner + SIDE / 2.0, b)
}

struct World {
    wanted: Sender<IVec2>,
    made: Receiver<(IVec2, Piece)>,
    /// The key of each chunk in the world, `None` while it is being made.
    kept: HashMap<IVec2, Option<usize>>,
}

impl World {
    fn new() -> Self {
        let (wanted, jobs) = channel::<IVec2>();
        let (done, made) = channel();
        std::thread::spawn(move || jobs.into_iter().try_for_each(|at| done.send((at, build(at)))));
        Self { wanted, made, kept: HashMap::new() }
    }

    /// Once a frame.
    fn follow(&mut self, target: Vec2, renderer: &mut Renderer) {
        let here = (target / SIDE).floor().as_ivec2();
        for y in -NEAR..=NEAR {
            for x in -NEAR..=NEAR {
                let at = here + ivec2(x, y);
                self.kept.entry(at).or_insert_with(|| {
                    let _ = self.wanted.send(at);
                    None
                });
            }
        }
        // One a frame: uploading is work too.
        if let Ok((at, piece)) = self.made.try_recv()
            && let Some(key) = self.kept.get_mut(&at)
        {
            *key = Some(renderer.add(piece));
        }
        // One further out, so that walking to and fro does not build the same chunks over.
        self.kept.retain(|&at, key| {
            let near = (at - here).abs().max_element() <= NEAR + 1;
            if let (false, Some(key)) = (near, *key) {
                renderer.remove(key);
            }
            near
        });
    }
}
# fn main() {}
```

The great light is then traced only round the camera, so the world may run for thousands of units. Keep chunks loaded
well past the window's edge, here three each way: their light is traced over the frames after they are added, and a
chunk added in view is seen to settle. Anything may stand up to about 61 units high. `load_world` makes the world whole
again.

A world loaded whole must lie between 0 and 1024 in x and y. One added chunk by chunk may reach from -5000 to 5000.

## Light and the look

The lantern is `Scene::lantern`: a place and how far it reaches; 0 is out. Rays are traced on another thread and shown
one frame later. When the whole picture changes, as in a cut between scenes, change `Scene::cut`, and the light is
traced at once.

The graphics card traces the shadows of the lantern, the lamps, the great light and the figures, the mist and the bounced
light; the rest is traced on the processor. On macOS, on software OpenGL, and where the card cannot, the processor traces all of it, saying why on
stderr in the last case. The environment variable `GLYPHLIGHT_TRACE` set to `cpu` or `gpu` overrides the choice. Both
give the same picture but for a letter here and there; only `cpu` gives the same bytes on every machine.

`app.renderer.look` holds the switches:

| Field | Default | |
|---|---|---|
| `bloom` | 1 | Strength of the glow. 0 is none |
| `fog` | 1 | Strength of the mist and of the light in it. 0 is none |
| `antialias` | off | Smooths the edges of characters, not the steps between them. Costs four times the pixels |
| `boughs` | on | Dark branches at the window's edge while `Scene::cut_away` is above 0 |
| `lamp_tint`, `sky_tint` | white | Multiply the colours of the lantern and of the night |
| `grain` | 1.0 | Size of the characters of the world and the figures, 0.5 to 2: smaller is finer. Loose glyphs and words keep their size |
| `world_grain` | 1.0 | Size of the static world's characters beside `grain`: above 1, broad surfaces are larger and quieter |
| `figures` | 1, 1, 0 | Figures apart from the world: `grain` beside the grain (below 1, finer), `wash` as a share of the wash, `shade` how deep their shade is (1: near black but for what faces the light) |
| `wash` | 0.0 | How much of each cell's own shaded colour lies behind its letter, 0 to 1: surfaces read as solid, letters as their texture |
| `stroke` | 1.0 | Width of the strokes of loose glyphs that bend in the wind, 0.25 to 1: finer grass of the same height |
| `sky` | the night | Where the great light stands and what colour it gives, see below |
| `weather` | none | Rain, snow, wet, lying snow and wind, see below |
| `deep` | off | Bounced light in large spaces, see below |
| `shafts` | 0.0 | The great light seen in dust, and lamps glowing in the air; 1 is usual, at most 4 |
| `glow_light` | 1.0 | Light that every `Glow` surface gives off, 0 to 8; 0 is none, see below |
| `glow_shadows` | off | Figures shadow the light of `Glow` surfaces too, see below |
| `open` | none | A hole looked through into a hall, see below |
| `lamps` | 6 | Lamps obeyed at once, see below. Set it at loading: a change drops all the light traced so far |
| `plants` | off | Plants answer the wind's direction and are trodden down, see below |
| `shadows` | off | Shadows answer the light, softer the farther they fall, and corners are darker, see below |

Characters need not be one size. Raise `world_grain` for calm, broad surfaces, and set `Batch::fine`
(`gly_batch_set_fine`) while adding a small or telling thing of the static world, to have it written with the small,
shape-picked letters of figures. It is lit, misted, hidden and faded as before.

### Day and weather

`Look::sky` moves the great light and parts its colour. `Scene::moonlight` stays its strength and `sky_tint` the colour
of everything the sky lights.

| `Sky` | Default | |
|---|---|---|
| `toward` | `trace::MOON` | The way to the light. Held well above the ground: its longest shadows are about three times a thing's height |
| `direct` | white | Multiplies what comes straight from it, which shadows take away |
| `open` | white | Multiplies what comes from all round, which shadows keep |
| `face` | 1 | How much of its round image shows in water. 0 by day |
| `clouds` | 0 | Soft shadows drifting over the land |

So a day is high `moonlight`, a warm `direct`, a bluish `open`, a pale `sky_tint` and `face` 0; a `wash` near 1 makes it
read like ink on paper. Move `toward` a little each frame: the shadows are traced anew in the background and follow a
fraction of a second behind. A leap of more than five degrees is traced at once, which costs a frame or two.

`Look::weather` is all 0 to begin with. `rain` and `snow` are how much falls; neither falls through a roof. `wet`
darkens what lies under the sky and lets it shine, and `white` lays snow on what looks up. `Look::settle(app.dt)`, called
each frame, raises and lowers both by what falls. `wind` is the way it blows over the ground, its length the strength (1 is hard): it bends what
bends, slants rain and snow, and carries clouds and mist. For lightning, brighten `sky` for a moment.

`Look::puddles` (`gly_set_puddles`) says how much of the open ground can hold a puddle, `density`, and how full they are,
`filled`: each grows from its deepest place outward, and `settle` fills them in about three minutes of full rain and dries
them in six. While it is `None` they go by `wet` alone. `app.renderer.underfoot(at)` (`gly_underfoot`) tells the game
what lies at a point: how deep in a puddle it is, how far snow covers it, how wet it is, how hard it rains there, and whether
a roof is over it. Splash, slip, crunch and leave prints by that.

![A village in the rain, with puddles before the houses and a fire](rain.png)
![The same village under snow](snow.png)

### Plants and wind

`Batch::plant` grows a round patch of grass or reeds, a bush or a tree with trunk, boughs, twigs and leaves; the same
seed gives the same one. It takes the ground to be level, so lay several small patches over a slope.

With `look.plants` on, every loose glyph with a `sway` above 0 leans the way `Weather::wind` blows, more as it blows
harder. Gusts run over the land with the wind; plants follow late, tall ones slower, and swing past upright when it
drops. Leaves flutter besides. Whoever walks parts the undergrowth, which rises again within some three seconds:
`Scene::player` always, others by `renderer.walkers`. Off, all sways as it did before.

```rust
# use glyphlight::{app::App, glam::{Vec3, vec2, vec3}, mesh::Batch, plants::Plant, renderer::Weather};
fn garden(world: &mut Batch) {
    let green = vec3(0.25, 0.42, 0.2);
    world.plant(Plant::Grass, vec3(64.0, 64.0, 0.0), 12.0, 1, green);
    world.plant(Plant::Tree, vec3(67.0, 66.0, 0.0), 6.0, 2, green);
}

fn each_frame(app: &mut App, others: &[Vec3], landed: Option<Vec3>) {
    app.renderer.look.plants = true;
    app.renderer.look.weather = Weather { wind: vec2(0.8, 0.3), wet: 1.0, ..Default::default() };
    app.renderer.walkers.clear();
    app.renderer.walkers.extend(others);
    // A foot has come down.
    if let Some(foot) = landed {
        app.renderer.ripple(foot, 0.7);
    }
}
```

For a plant of your own, `Batch::sprig` is a `glyph` that also knows how high it is over its root, so that a stalk of
several characters bends as one, and whether it is a leaf. A `sway` near 0.24 suits grass, 0.13 reeds, 0.03 a tree.
What stands is still: trunks, boughs and all shadows, for their light is traced once.

### Shadows

With `look.shadows` every shadow comes from a light and answers it. It is sharp at the foot of what throws it and softer
the farther it falls, from the great light, the lantern and the lamps alike; the maps are finer; and what lies in
`layers.still` and thick smoke throw shadows too. Corners, eaves, the ground under a table and round a figure's feet
are darker in the light from all round, which a lamp shining straight in still brightens. All of it is traced; there
is nothing to place by hand, and the painted black blobs are left out.

It costs time on the thread that traces, about 1.3 ms a frame with one figure and 4 ms with twenty near four lamps, and
some on the graphics card. The first frame after it is turned on takes longer. Its limits: darker corners reach 12 units
round the camera and 6 up; without `look.heights` the ground is taken to be at height 0; bushes and grass darken the ground under them
but throw no shadow; loose glyphs lie in shadow, but with hard edges.

### Steps in water

`Renderer::ripple(at, strength)` starts rings where a foot comes down, in open water and in the puddles that `wet` makes
on `Material::Ground`. They bend what is mirrored and what floats, end at the water's edge and are gone in some three
seconds; from a strength of 0.3 drops jump up. Call it for every footfall: on dry land nothing is seen. Whoever wades
leaves a wake if it is called weakly, about 0.25, every fifth of a unit he moves. `at` is the foot, in a pond the point
on its bed. The newest 32 rings are kept. They go by `Scene::time`, so they stop when it does.

## What a frame costs

`app.renderer.profile.on = true` (`gly_set_profile`) writes over the picture where each frame's time goes, in smoothed
milliseconds: the main thread's work a frame, the tracing thread's a trace (above 60 frames a second not every frame has
one) and the graphics card's a frame, which is measured only while `on` and never on macOS. `profile.get(Stage::Draw)`
gives one of them; `game` is your own function. The stages named `light` are what the graphics card traces.

`profile.compare()` (`gly_compare`) finds what each switch of `look` now on costs, by switching it off and on again, 90
frames at a time: with four on, about 800 frames. `profile.costs()` (`gly_costs`), also in the table, then has for each
the main thread's work, the tracing and the graphics card's time. Your `look` is not touched. Keep the scene steady
meanwhile: what you change in it counts against whichever switch is off. A few hundredths of a millisecond, either
sign, is noise. Passes run also at strength 0, so `bloom` and `fog` honestly show about nothing.

## A map of any height

```rust,ignore
app.renderer.look.heights = Some(Heights { low: -40.0, high: 400.0 }); // before the world is loaded or added
```

`look.heights` (`gly_set_heights`) gives the lowest and highest point of the game's map, wherever they are. Everything
between is then lit, shaded and drawn right, and:

- The ground is the triangles of `Material::Ground`: hills and valleys throw shadows, stop the light, and drops and
  particles land on them. Where there is no ground there is nothing to land on.
- The great light's map is a window round the camera, as with `Renderer::add`, whichever way the world is loaded.
- Bounced light, sky, glow, mist and the air's shadows are taken at the height of what the camera looks at: the probes
  hold some 3.6 units from there (35 with `deep`), and what lies far above or below takes the light of the nearest.
  Mist, dust and the plants near the player go by the height of `Scene::player`.
- Set it before the world goes in, so that leaves are told from tufts by their height over the ground; a chunk for
  `Renderer::add` takes `Piece::on_hills` (the C interface does this itself). It may be changed while playing, which
  traces all the light anew; setting the same range every frame costs nothing. None, the default, keeps every rule below
  and above; taking a range away leaves the window until the next `load_world`.
- Water stays at `mesh::WATER_LEVEL`, and lies only there.
- The map holds heights in 65536 steps of the range: 0.01 units over 600, 0.15 over 10000. Keep the range as tight as
  the map.

Without a range, things may stand up to 61 units high. Above 14 the heights of the great light's map are kept a fourth as finely, and the
view reaches farther in depth; a world with nothing so tall is drawn as before. A tall world loaded whole should start
some 40 units or more from the origin, or the high parts near its edge are taken to be in the light.

Turn on `look.deep` for what is large and roofed. A coarse second block of probes, 2 units apart, reaching 30 units each
way and 35 high, then carries the bounced light: a closed hall is dark away from its lamps and openings, what the sun or
moon falls on through a door lights what is round it, and snow and rain know a roof from far off. It settles over a few
frames as the camera moves. Make outer walls and roofs a unit or more thick, or light is seen to seep through them.

`app.renderer.lamps` are lights besides the lantern, each `Lamp { at, radius, color }`: the radius up to 32, the colour
what a surface right at it gets (the lantern's is 2.3, 1.38, 0.6). Set them anew each frame or leave them. Those that
matter most to the view are obeyed, `look.lamps` of them: six unless set; one that gives way fades over a third of a
second. A lamp that stays put is traced once; flicker it by its colour or radius, not its place. Figures throw shadows
from the lamps near them, except from one they hold, within 0.7 of it. Do not shut a lamp inside a solid: its own model
is ignored only within 0.4.

For more than six, raise `look.lamps` once, at loading (`gly_set_lamp_limit` from C): a change drops all the light traced
so far. Each takes about 0.6 MB of memory on the graphics card, and more without one; what does not fit in one image is
left out, with a line on stderr. No more than 6 have their maps brought up to date in a frame, so the rest take turns:
after a cut the nearest 6 are lit at once and the others fade in as theirs are done, and where many move or have figures
near them, each is renewed every few frames.

Every surface of `Material::Glow` that is not black casts its own colour on what is round it, scenery, chunks and
figures in `layers` alike; how strongly is `look.glow_light`. It is traced with the bounced light, so:

- With `look.heights` the heights below count from that of what the camera looks at, not from 0.
- Its shadows are soft and as coarse as the probes (0.5 units). The static world casts them, and with
  `look.glow_shadows` (`gly_set_glow_shadows`) figures too: those of the layers that throw shadows, but for their `Glow`
  surfaces, and not onto what is within 0.35 units of them. A large `Glow` surface gives a faint one. Glowing surfaces,
  glass and paper let the light pass. It lights nothing above about 3.6 units, and with `deep`, coarsely, to 35.
- Without `deep` it is seen within 11.5 units of what the camera looks at.
- A surface's light goes by its area and colour and fades to nothing within 16 units at most: a small eye is faint.
- Glowing surfaces within a cell of 1 unit are one light. Where more than 64 lights reach one patch of 4 units, those in
  cells of 2 units (then 4) are one: none is left out.
- A `Lamp` or the lantern inside a `Glow` ball lights twice; lower `glow_light` if that is too bright.
- Particles that glow are characters, not surfaces: give a fire a lamp, as before.

`look.shafts` shows the great light in the dust where it comes through doors, windows and broken roofs (with `deep`,
indoors only), and lets lamps glow in the air.

`Material::Paper` is for screens and paper doors: lamp light passes it, dimly, it glows by what lies behind it, and
whoever stands between a lamp and the paper is seen on it as a shadow. The sun lights the paper through but does not
pass to the floor behind.

`Material::Glass` is for windows of the static world. Some of its characters are written and the rest is seen through.
The great light, the lantern and the lamps come through it in its colour, which falls on floors and figures and is
bounced; with `look.shafts` above 0 the great light's shafts behind it stand in the air in that colour, with `deep` or
without. Rain, snow and the open sky stop at it. Light that crosses several panes takes the colour of the first, and
glass among `layers` only looks like glass. The light's maps take twice the memory from the first pane on.

Water is ground that dips below `mesh::WATER_LEVEL`, a `Material::Water` sheet at that height and characters from
`water_tile` floating on it, all in the static world; with no such characters in view, nothing is mirrored. The sheet's
vertex colour is not a colour but the offset from the moon's image, so give a far one where no moon should show. Water
mirrors the figures in `layers.actors`, what lies in `layers.still`, the static world's solids and the grass and reeds
at its edge, and these hide one another as seen from the water. The ground hides what is behind it but is not itself
mirrored. UI, close-ups and other loose glyphs are not mirrored.

`look.open` looks into a hall or under rock. What stands above `height` over the ground within `radius` of `at`
dissolves by `amount`, its edge soft and still; what is cut away still casts its shadow and stops the rain. Keep the
radius inside the walls and they stand as a rim, which shows how large the place is.

```rust
# use glyphlight::{app::App, glam::{vec2, vec3}, renderer::{Lamp, Open}};
# fn light(app: &mut App, time: f32) {
let flicker = 1.0 + 0.08 * (time * 11.0).sin() * (time * 7.0).sin();
app.renderer.lamps =
    vec![Lamp { at: vec3(52.0, 40.0, 3.0), radius: 18.0, color: vec3(2.3, 1.38, 0.6) * flicker }];
app.renderer.look.deep = true;
app.renderer.look.shafts = 1.0;
app.renderer.look.open = Open { at: vec2(50.0, 40.0), radius: 14.0, height: 9.0, amount: 1.0 };
# }
```

## A pointer of your own

While `app.cursor` is Some, it is drawn at the mouse over everything, each character with a dark copy behind it, and the
system's pointer is hidden. Each `CursorGlyph` has its middle at `offset` window pixels (y up) from the hot spot.

```rust
# use glyphlight::{app::{App, Cursor, CursorGlyph}, glam::{vec2, vec3}};
# fn point(app: &mut App) {
let colour = vec3(0.9, 0.85, 0.7);
let mark = |x, y, ch, angle| CursorGlyph { offset: vec2(x, y), ch, size: 22.0, angle, color: colour };
app.cursor = Some(Cursor { glyphs: vec![mark(7.0, -9.0, b'|', 0.6), mark(3.0, -3.0, b'^', 0.6)] });
# }
```

## Menus

`ui::Ui` draws menus and widgets in characters. It is immediate mode: keep one `Ui` in the game, and every frame call
`begin`, then the panels of the page that is open, then `end`. A widget is a call that returns true when it was pressed
or changed. `examples/menu.rs` is a whole game with a pause menu and a settings page.

```rust,no_run
use glyphlight::app::App;
use glyphlight::glam::vec2;
use glyphlight::miniquad::KeyCode;
use glyphlight::ui::Ui;

enum Page { Play, Pause, Settings }

fn menus(app: &mut App, ui: &mut Ui, page: &mut Page, volume: &mut f32) {
    ui.begin(app);
    match page {
        Page::Play => {
            if app.key_pressed(KeyCode::Escape) {
                *page = Page::Pause;
            }
        }
        Page::Pause => {
            ui.panel(vec2(0.5, 0.5), 26, |ui| {
                ui.row(2, |ui| {
                    if ui.button("Continue") {
                        *page = Page::Play;
                    }
                    if ui.button("Settings") {
                        *page = Page::Settings;
                    }
                });
            });
            if ui.back() {
                *page = Page::Play;
            }
        }
        Page::Settings => {
            ui.panel(vec2(0.5, 0.5), 30, |ui| {
                ui.slider("Volume", volume, 0.0..=1.0, 0.1);
            });
            if ui.back() {
                *page = Page::Pause;
            }
        }
    }
    ui.end(app);
}
```

With a window loop of your own, without `App`, fill a `ui::Controls` from your events and call `ui.start(&controls)`,
the panels, then `ui.finish(&mut batch)`. A game that draws its menus itself keeps the `Ui` for what it does: it hangs
its panel where it wants with `panel_at`, hands `finish` a batch it throws away, and paints at `ui.widgets()`, which
says where each widget lies, which one has the focus and where a slider's track is. `ui.focus(n)` moves the focus, for
a page that remembers its row.

To darken the picture behind a menu, `renderer.look.shade` lays a `renderer::Shade` over it: darkness that reaches in
from the window's edges and ends without a line, under the words.

The widgets are `label`, `button`, `checkbox`, `slider`, `list` and `text`. In a panel they stand one below the other;
`row(n, ..)` puts them side by side in `n` cells of one width, and `column` stacks several in one cell. A panel is as
many characters wide as you say and as high as what is in it. `place` is 0 to 1 of the window, y up: (0, 0) is the bottom
left corner, (0.5, 0.5) the middle, and the panel is always wholly inside. `ui.style` sets the height of a character and
the colours.

| | Keys | Pad | Mouse |
|---|---|---|---|
| Move the focus | arrows, Tab, Shift+Tab | stick or D-pad | move over a widget |
| Press, toggle | Enter, Space | south | click |
| Slider | Left, Right | left, right | click or drag the track |
| List | Up, Down, Enter | up, down, south | click, wheel |
| Text field | type; Left, Right, Home, End, Backspace, Delete | left, right move the caret | click |
| Back a page (`back`) | Escape | east | |

- A slider and a text field keep Left and Right, so with a pad give them a row of their own: a neighbour beside one is
  reached only by way of another row, or by Tab or the mouse.
- A text field takes only what the keyboard types; a pad cannot type. While it has the focus, a mouse that only moves
  does not take the focus away: only a click does.
- Two widgets of one label are told apart by their order: a label that changes counts as a new widget.
- Call `begin` and `end` every frame, also while no menu is open. `wants_keys` and `wants_mouse` say whether the game
  should leave the keys, the pad and the mouse alone; they are set by `begin`, so they go stale if it is not called.
- The mouse is tested against what was drawn last frame, and a page takes input from the frame after it appears.
- Characters that are not printable ASCII show as `?`.
- There is one gamepad, `app.pad`: a stick, the D-pad and six buttons. On Windows it must speak XInput, as Xbox's do. No
  real pad has been tried on macOS and Windows yet.
- For a modal page draw only its panel: what is not drawn cannot be pressed.

## Camera flights

A flight is a way for the camera through the world, for cutscenes. You make it in the game itself:
`app.edit_flight("intro.txt")` opens the editor on that file, a new one if there is none, and `app.editing()` says
whether it is open. Call it from a key of your own.

While it is open the game keeps running, but the camera is the editor's, the UI layer is dropped, and your function
sees no keys, buttons, wheel or gamepad.

| Key | |
|---|---|
| WASD, R, F | Fly, up and down; Shift faster |
| Q, E, right drag | Turn |
| Wheel, left drag | Zoom, pan |
| K | Set a key at the playhead, in place of one within 0.05 s; at the end the playhead moves on 2 s |
| X | Delete the key nearest the playhead |
| Left, Right, `,`, `.` | Move the playhead, or jump from key to key |
| `[`, `]` | Move the nearest key and all later ones by 0.1 s |
| Space | Play or pause |
| Enter | Save |
| Escape | Save and leave; stays, saying why, if it cannot write |
| Backspace | Leave without saving |

Closing the window saves too. A file that is not a flight is refused and left alone.

With a window loop of your own (a `Renderer` without `App`), run the editor yourself. Open it, and every frame give it
the input, the camera you would have used and an empty UI layer; look through the camera it gives back. While it is
open, do not act on the keys, buttons or wheel yourself. Call `save` if the window closes before it is over.

```rust
# use glyphlight::{camera::Camera, film::{Controls, Editor}, glam::Vec3, mesh::Batch, renderer::Scene};
# fn frame(editor: &mut Option<Editor>, input: &Controls, dt: f32, scene: &mut Scene, ui: &mut Batch) {
if let Some(open) = editor {
    ui.clear();
    let (camera, over) = open.step(input, dt, &scene.camera, ui);
    scene.camera = camera;
    if over {
        *editor = None;
    }
}
# }
# fn open(spot: Vec3) -> Result<Editor, String> {
let mut editor = Editor::open("intro.txt")?;
editor.origin = spot;
# Ok(editor) }
```

`origin` is for flights stored relative to a place: the file's targets are counted from it, and the flight is shown
there. It is zero unless you set it. When you play such a flight, add the same spot to the target of `flight.at(..)`.

To play one, load it and put your scene's camera where it says, at a time you count yourself:

```rust
# use glyphlight::{app::App, film::Flight, renderer::Scene};
# fn play(app: &App, scene: &mut Scene, flight: &Flight, time: &mut f32) {
scene.camera = flight.at(*time, app.screen);
*time += app.dt;
let over = *time > flight.duration();
# }
```

Between keys every number moves smoothly and never past a key, and two equal keys stand still. The turn is not wrapped:
a key two rounds further on turns twice on the way. The zoom is by the window's height, so a narrow window shows less
to the sides. A streamed world loads round what your game says: stream it round `flight.at(..).target` while a flight
plays, and keep in mind that the editor flies wherever you like, past what is loaded.

The file is text: `glyphlight flight 1`, then a line of `time x y z zoom turn` for each of 1 to 4096 keys, times from 0
and rising, the turn in radians.

## Fur and hair

```rust,ignore
let from = b.indices.len();
b.tube(&body, brown, Material::Cloth);
b.fur(from, &Fur { length: 0.13, lie: vec3(1.0, 0.0, -1.0), time, ..Default::default() });
```

`Batch::fur` grows a coat on every shape added since `from`, in that shape's own colours. Model the animal anew each frame
with the same shapes in the same order, and every tuft keeps its place. `lie` is the way it is combed: the longer,
the flatter, and the quieter the picture. In the static world, grow it on moss or a pelt with `Batch::fine` set.

An animal's own fur, or its scales, is a `Coat`: planted once on the shape at rest and kept.

```rust,ignore
let from = b.indices.len();                                  // each frame: the shape, modelled anew
b.tube(&body, brown, Material::Cloth);
let coat = self.coat.get_or_insert_with(|| {
    Coat::new(b, from, Fur { length: 0.12, lie: vec3(1.0, 0.0, -1.0), ..Default::default() }, Kind::Hair)
});
coat.grow(b, from, app.dt, wind);
```

Strands keep their place however the shape is bent or turned, a rig's parts included (grow it on what
`Rig::draw` added), so `lie` is given once, for the shape at rest. `Kind::Hair` is locks of strands with longer guard
hairs, drawn together at the tips (`coat.clump`, 0 to 1), over a darkened skin; the tips swing behind as the animal
moves and blow in the wind (`Fur::wind` and `Fur::time` are not used). `Kind::Scales` is rows of stiff scales for a
fish or a dragon, `length` long and `thick` wide, tips towards `lie`; about 0.22 by 0.15 reads well at zoom 2.4. Give
each limb its own coat, combed its own way and shorter on head and legs. Where a surface faces along `lie`, as at a
snout, rows of scales spread out. Keep to 10000 strands an animal and 20000 on screen (area times `density`): 9000
take about 2 ms a frame.

`coat.grow_instanced`, with the same arguments, draws the same picture but builds the strands on the graphics card, which
keeps their roots: the game's thread only moves the tips of the locks and sends the shape, a twentieth of the time. It
suits any solids: what `Rig::draw` added, a tube, or a skin you bend yourself. The shape must stay in the batch, and its
strands are not among `Batch::indices`. Not for the static world, where only `grow` shows.

```rust,ignore
let roots = scalp(vec3(0.16, 0.16, 0.2), face, 90);          // or your own: (place, way it grows)
let mut hair = Hair::new(&roots, 0.85);                      // kept, one for each head
hair.step(dt, head, turn, wind, &[(head, 0.17), (chest, 0.25)]); // each frame: what it must keep out of
hair.draw(&mut app.layers.actors, dark_red, red, Material::Cloth);
```

`Hair` hangs, swings as the head moves and blows in the wind. A mane is a row of roots, a tail a few at one place.
`stiffness`, `curl`, `thick`, `spread` and `strands` are its fields. On a figure with a `Rig::rate`, as every `Human`,
set `hair.rate = rig.rate`, or the hair flickers while the body holds its pose. Over a coat, add the fur's length to the balls.

Such hair grows straight out of its roots, as a mane does, and then falls. For a person take a `Cut`: it lies along the
head from the crown or the parting, hangs only from where the head is widest, and keeps out of the head by itself.

```rust,ignore
use glyphlight::hair::{Cut, Hair, Tie};
let mut hair = Hair::cut(vec3(0.16, 0.16, 0.2), face, &Cut::named("bob").unwrap(), 90);
let braid = Cut { length: 1.4, fringe: 0.6, tie: Tie::Braid, knot: 0.1, ..Default::default() }; // or your own
hair.step(dt, head, turn, wind, &[(chest, 0.25)]);           // the shoulders alone
```

`CUTS` names thirty, and the fields of `Cut` vary them, all in shares of the head. `sides`, `back` and `top` make an
undercut or a crest, `up` lets hair stand, `tails` and `aside` say how many tails, buns or braids there are and to which
side, and `hairline` thins the forehead. It is drawn in three layers: a cap down to the hairline, a broad dark strand to each lock and thin
ones over it. `cargo run --example hair` shows them all.

A beard is a second `Hair` on the same head, with a colour of its own. `BEARDS` names six, and it goes with any cut:

```rust,ignore
use glyphlight::hair::Beard;
let goatee = Beard { cheeks: 0.0, length: 0.5, ..Default::default() }; // or Beard::named("goatee")
let mut beard = Hair::beard(vec3(0.16, 0.16, 0.2), face, &goatee, 60);
beard.step(dt, head, turn, wind, &[(chest, 0.25)]);
beard.draw(&mut app.layers.actors, black, grey, Material::Cloth);
```

## Pelts and zones

One `Coat` can cover a whole animal if it is told how the fur flows over it:

```rust,ignore
let (_, fur, clump) = PELTS[2]; // "long", for an animal about 1 high; fur.sized(2.0) for one twice as large
let zones = [
    Zone { at: neck, reach: 0.3, lie: back * 0.8, length: 2.0 },   // a ruff, long and standing off
    Zone { at: spine, reach: 0.35, lie: back * 2.0, length: 1.0 }, // swept along the back
    Zone { at: belly, reach: 0.3, lie: Vec3::NEG_Z, length: 0.8 }, // hanging
];
let mut coat = Coat::zoned(&batch, from, fur, Kind::Hair, &zones);
coat.clump = clump;
```

Zones are places on the shape at rest and blend into one another. Comb it from the nose back to the tail and down the
legs, short on muzzle and paws, long at ruff, chest and tail: that keeps the outline clear.
`cargo run --example wolves` puts six coats on one wolf.

All are thin solids: a tuft or strand of fur is 12 triangles, a scale 18, a strand of straight hair 42, a head of long `Cut` hair
about 35000. Hair throws
shadows, fur and scales leave that to what they grow on. `cargo run --example fur` shows them.

## Particles

An `Emitter` is fire, smoke, sparks, dust, leaves or whatever else is many, small and soon gone. You keep it, step it and
draw it, as you do `Physics` and `Hair`; the same seed and steps always give the same particles.

```rust,ignore
let mut fire = Emitter::fire(hearth, 0.35, 1);               // kept, one for each fire
let mut smoke = Emitter::smoke(hearth + Vec3::Z * 0.9, 0.3, 2);
let mut sparks = Emitter::sparks(hearth, 0.35, 3);
let wind = app.renderer.look.weather.wind;                   // each frame
for e in [&mut fire, &mut smoke, &mut sparks] {
    e.step(app.dt, wind, |a, b| app.renderer.meets(a, b));   // or `|_, _| None`, or a ray of your own physics
    e.draw(&mut app.layers.actors);
}
app.renderer.lamps = fire.lamp().into_iter().collect();
```

`dust` and `leaves` take half the size of a room or a crown. Every field may be changed at any time: `at` to move it,
`rate` to 0 to let it go out, `burst(n)` for a puff at a footfall or a stroke on an anvil. `Emitter::new` has the plain
start for one of your own: `shape`, `rate`, `life`, `velocity`, `spread`, `lift`, `drag`, `turbulence`, `spin`, and
`size`, `color` and `chars` over its life.

- What `glows` shines and has a halo. The rest is lit where it hangs and lies in shadow there, so dust is seen in a
  shaft of light. With `look.shadows`, `thick` smoke throws a soft shadow.
- `lamp` is one light for the whole emitter, that flickers with it and stays put while it does. As many lamps as `look.lamps`
  says are obeyed at a time, six unless set: give `light` to the fire, not to its sparks.
- `meets` says what becomes of one that meets something: `Dies`, `Lies` or `Bounces`. `Renderer::meets` knows the static
  world, the ground at height 0 (with `look.heights`, its triangles) and water, not figures or bodies.
- An emitter holds `most` particles, at most 5000. Step it for a few seconds before it is first seen, or the smoke has
  yet to rise.

`Batch::puff` draws one such soft character for you to move yourself.

## Fonts

There are four faces: `Mono`, which the whole world is written in, `Title`, `Typed` and `Hand`. Each can be given any
TrueType or OpenType font, before the window opens (so restart to see a new one):

```rust,no_run
use glyphlight::text::{self, Face};

let bytes = std::fs::read("my.ttf").expect("the font is there");
text::set_font(Face::Mono, &bytes).expect("a usable font");
// Then `app::run`.
```

- A font made for text of uneven width will do for `Mono` too: its letters are as tall as the engine's own, each stands
  in the middle of its cell, and one that is too wide is squeezed.
- In the other faces, a font with very wide letters is made smaller until they fit; print it at a larger size.
- Only the characters 32 to 126 are used. Those a font lacks are drawn in the engine's own.
- Of a font collection the first font is taken, and of a variable font its usual style.
- A web font (`.woff`) must be converted first. Ship your font's licence with your game.

## Physics

`Physics::step(dt)` moves the world in steps of 1/60 s, however long the frame was. A body is `Fixed`, `Dynamic` (falls
and is pushed) or `Kinematic` (goes where you say).

- `add_mesh` makes scenery solid from the same `Batch` you draw. It leaves out water and contact shadows.
- `move_character` walks a kinematic body: it slides along walls and shoves what is loose, but climbs no steps, and
  falls only if you put the fall into the move. Its
  weight is how hard it shoves. It says whether the body stands on something.
- `ray_cast` and `move_character` see the world as it was after the last `step`. Before the first one they find nothing.
- `next_contact` hands over who began or stopped touching whom. Read them all each frame.
- `transform` gives the last step's state, so on a screen faster than 60 Hz motion can look uneven. Draw from
  `smooth_transform` and `draw_cloth_smooth` instead: they blend the last two steps by the time left over, and lag up
  to a step behind. Keep `transform` for the game's own reckoning.
- `Physics::world` is Rapier's own world, for what is not wrapped here.

### Zones, layers and overlaps

```rust,ignore
let gate = physics.add_zone(Shape::Block(vec3(1.0, 1.0, 1.0)), vec3(8.0, 8.0, 1.0), Quat::IDENTITY);
while let Some(Visit { zone, body, entered }) = physics.next_visit() {}  // each frame, after `step`

const GROUND: u32 = 1;
const GHOST: u32 = 2;
physics.set_layers(floor, GROUND, u32::MAX);      // what it is, and what it meets
physics.set_layers(spirit, GHOST, !GROUND);       // falls through the floor
let below = physics.ray_cast_layers(at, Vec3::NEG_Z, 9.0, GROUND);
let near = physics.overlapping(Shape::Ball(3.0), at, Quat::IDENTITY, u32::MAX); // who an explosion reaches
```

- A zone is a place bodies pass through. It tells of every body that can move, cloth too, as it enters and leaves, also
  when either is removed. Scenery and other zones are not told of. It makes no contacts, rays and walkers pass it by,
  and `move_to`, `set_transform`, `set_layers` and `remove` work on it.
- Layers are 32 bits. Two things meet if each is something the other meets; all begin in every layer, meeting every
  one. A walker passes what he does not meet, and a zone notices only what it meets.
- `ray_cast_layers` and `overlapping` take the layers to look for, and go by what a thing is, not by what it meets.
- `overlapping` gives the bodies and cloths in the shape as of the last step, sorted by id. A mesh counts by its
  surface: a shape wholly inside it misses.

### Joints

```rust,ignore
let door = physics.add(&Body { shape: Shape::Block(vec3(0.5, 0.05, 1.0)), position: vec3(8.5, 8.0, 1.0),
    ..Default::default() });
let hinge = physics.join(&Joint {
    body: door,
    to: None,                        // the fixed world, or another body
    kind: JointKind::Hinge(Vec3::Z), // or Fixed, Ball, Slider(axis)
    at: vec3(8.0, 8.0, 1.0),         // the edge it turns about
    limits: Some([0.0, 1.6]),        // radians; a slider's are units
});
if let Some(hinge) = hinge {
    physics.set_motor(hinge, Some(Motor { goal: Goal::Position(1.5), force: 100.0 })); // swing open
}
```

`at` and the axis are in the world, and the bodies are joined as they stand: angles and distances count from there,
positive being `body` going along the axis, or turning right-handed about it. Without a motor a hinge or slider swings
free; `set_motor` with `None` makes it so again. A motor is after a `Speed` or a `Position`, uses no more than `force`
(a torque for a hinge) and keeps its bodies awake. A hinge goes to a position the short way round, whatever its limits
bar. Joined bodies do not collide with each other. `unjoin` takes a joint out, and removing a body takes its joints
with it. Joints do not break.

### Cloth

```rust,ignore
let cape = physics.add_cloth(&Cloth { corner, across, down, cols: 12, rows: 16, ..Default::default() });
physics.hold(cape, 0, 0, Some(walker));   // column, row; `None` fixes it in the air instead
physics.hold(cape, 11, 0, Some(walker));
physics.wind = vec3(2.0, 0.0, 0.0);       // blows cloth only
physics.draw_cloth(cape, &mut app.layers.actors, red, Material::Cloth); // each frame
```

A cloth has a `BodyId`, which `remove`, `transform` (its middle), layers, zones, rays and contacts know; the setters of bodies refuse
it. `move_hold` moves a point held in the air, `release` lets one go. Cloth drapes over bodies and shoves them, lets
`move_character` through, and passes through itself. Two cloths lie on one another; if a hold or a fast body drags one
through the other they part again within some seconds, unless their holds keep them crossed. Removing the wearer drops
the cape. A capsule does not turn with a figure's facing, so neither does a cape held to one.

It comes to rest only in still air, and a steady wind gives little flutter: vary it. 16 by 16 points is a good size;
32 by 32 lying on things can take several milliseconds a step, and stretches more when it moves fast.

## People

`human::Human` makes a dressed person in code: no file, no modelling.

![Ten people from a soldier to a small child](people.png)

```rust
# use glyphlight::prelude::*;
# fn made() -> Rig {
let mother = Human {
    height: 1.68,                    // below 1.8 the head is larger and the legs shorter: a child is 1.25
    wears: vec![Garment::new(Wear::Dress, vec3(0.2, 0.32, 0.16)), Garment::new(Wear::Boots, vec3(0.3, 0.2, 0.1))],
    ..Default::default()
};
let mut hair = Hair::cut(mother.head(), Vec3::NEG_Y, &glyphlight::hair::CUTS[0].1, 90);
let rig = mother.rig();
hair.rate = rig.rate;                // both change at once, so that no letter flickers in between
let [walk, _run] = mother.speeds();  // units a second its clips are made for
# let _ = (hair, walk);
# rig
# }
```

The rig is one like any other ("Animation"). It has the clips `idle`, `walk`, `run`, `sneak`, `push`, `carry`, `crouch`, `sit`
and `block`, which go round, and `jump`, `pick_up`, `attack`, `hit` and `die`, which do not; bones down to the fingers, the
same for everyone, so that a pose fits all; and places to hang things on: `grip.L`, `grip.R`, `back`, `belt.L`, `belt.R` and
`head.top`. `head.middle` is where hair is stepped and drawn.

![Fourteen figures, each in another clip](clips.png)

- `human::hand(&rig, &mut pose, Side::Right, Grip::Hold)` shapes a hand in one of twelve ways, seen with `Detail::Close`.
- `rig.hold(&mut pose)` turns back joints that `reach` or the game bent too far.
- `Detail::Far` has 750 triangles, `Usual` 1700, `Close` 4300. The view has no perspective: choose by
  `camera.pixels_per_unit()`, and leave out whom `camera.sees` does not see.
- Put a thing into a hand, and keep both free of flicker, by drawing them as one figure:

```rust
# use glyphlight::prelude::*;
# fn draw(b: &mut Batch, rig: &Rig, pose: &Pose, place: &Place, sword: &Batch) {
b.figure(place.pos, |b| {
    rig.draw(pose, place, b);
    b.put(sword, rig.bone_at(pose, place, rig.bone("grip.R").unwrap()));
});
# }
```

`examples/gallery` has these people, ten animals from one skeleton, monsters, and some thirty things to hold, carry and build
with, each a function to copy into a game.

![Ten animals](animals.png)
![Six monsters](monsters.png)
![Things from a stool to a house](things.png)

## Animation

`glyphlight::rig` moves a skeleton and models it into a batch each frame: clips, crossfades and two bone IK, skinned on
the CPU or, with `Rig::draw_instanced`, on the graphics card. A `Rig` comes from a Blender file or is built in code.

```rust
# use glyphlight::{app::App, glam::{Vec3, Vec3Swizzles}, rig::{Place, Rig}};
# use std::f32::consts::FRAC_PI_2;
/// `time` counts what the walk has covered, so that a planted foot stays put at any speed.
fn walker(app: &mut App, rig: &Rig, at: Vec3, velocity: Vec3, time: &mut f32, moving: &mut f32) {
    let (Some(idle), Some(walk)) = (rig.clip("idle"), rig.clip("walk")) else { return };
    // The speed the walk was made for, in units a second.
    let made_for = 1.0;
    let speed = velocity.xy().length();
    *time += app.dt * speed / made_for;
    // Crossfade over a fifth of a second.
    *moving += ((speed > 0.1) as u8 as f32 - *moving).clamp(-app.dt * 5.0, app.dt * 5.0);
    let mut pose = rig.sample(idle, app.frame as f32 / 60.0, true);
    pose.blend(&rig.sample(walk, *time, true), *moving, rig, None);
    // A figure faces -y at yaw 0.
    let yaw = velocity.y.atan2(velocity.x) + FRAC_PI_2;
    rig.draw(&pose, &Place { pos: at, yaw, scale: 1.0 }, &mut app.layers.actors);
}
```

For figures whose characters stay still, set `rig.rate` to 12: `sample` then takes 12 poses a second, and the characters,
which travel with the figure, change only with the pose. 0, as a rig begins, is every frame.

Keep the yaw of the last movement while the figure stands, or it turns to face +x.

- `Pose::blend` with `from: rig.bone("chest")` moves only that bone and what hangs on it: a wave or a strike over
  walking legs.
- `Rig::reach(&mut pose, &place, foot, target, pole)` brings a foot to a point, the knee towards `pole`, and keeps the
  foot turned as it was. For uneven ground, take where the clip has the foot
  (`rig.bone_at(&pose, &place, foot).translation`), raise the target by the ground's height there, and reach.
- `Rig::bone_at` is where a bone is in the world: put a lantern at a hand's, or move a cape's held points by the
  chest's with `Physics::move_hold`.
- A footfall is a foot bone that was raised and is down again. Call `Renderer::ripple` there, and keep
  `Renderer::walkers` to where figures other than the player stand.
- For crowds, `rig.draw_instanced(&pose, &place, &mut app.layers.actors)` looks the same as `draw` and takes the same
  arguments, but keeps the model on the graphics card and sends only its joints: 80 figures of 1400 triangles cost
  the game's thread a tenth of a millisecond. Shadows and light are theirs as before. Use `draw` where something needs the
  solids themselves: a `Coat` does, though its strands need not be (`Coat::grow_instanced`). Not for the static world.
- A game that bends its own shapes gets the same from `mesh::Model::new(&batch, weights)`, up to four joints a vertex
  and once for each shape, and each frame `batch.instance(&model, joints)`, a matrix for each joint from where it was
  modelled to where it is in the world.
- A rig built in code has `add_bone` and `add_part`, the solids of a part modelled round its bone's joint; animate it
  by writing `pose.bones`, or fill `rig.clips`.

### From Blender

File, Export, glTF 2.0, with:

| Setting | Value |
|---|---|
| Format | glTF Binary (`.glb`) |
| Transform: +Y Up | on |
| Data, Mesh: Apply Modifiers | off |
| Data, Skinning | on, Bone Influences 4 |
| Data, Shape Keys | off |
| Compression | off: Draco is refused |
| Animation: mode | Actions |
| Animation: Always Sample Animations | on |
| Animation: Set all glTF Animation starting at 0 | on |

- Turn **Preserve Volume** off in the armature modifier: glTF blends bones linearly, and so does the engine.
- Each action becomes a clip of its name: push it to an NLA track so that it is exported. A clip that loops must end
  on the pose it began with.
- A material's name before the first `.` picks the engine's `Material` (`Flesh.skin` is `Flesh`), `Cloth` if it names
  none. The colour is the base colour times the vertex colour; textures are not read.
- A mesh may follow an armature or be parented to a bone. Morph targets and a second set of joints are left out.
- A figure faces -y at `yaw` 0, as it does from Blender's front view. One unit is one Blender unit.

Figures throw shadows while `layers.actors` holds no more than 200,000 triangles, all of them together. Past that, hair
gives its shadows up first and the bodies keep theirs (before 0.8 all shadows went at once).
`tools/figure.py` makes a small figure to start from (`tests/figure.glb`, walking at 1 unit a second).

## Finding a way

`path` finds ways over a grid that the game fills: a height and a cost for each square cell. A cost of 0 is not
walkable, 1 is the cheapest ground and 9 nine times as dear; what was never set is not walkable. It needs no window and
no physics.

```rust
# use glyphlight::glam::{Vec3, Vec3Swizzles, ivec2, vec2};
# use glyphlight::path::{Cell, Grid, Route};
# use glyphlight::physics::{BodyId, Physics};
let mut grid = Grid::new(1.0); // the side of a cell in world units

// A chunk of 64 by 64 as it is loaded, from its first cell. Here with a wall across part of it.
let chunk: Vec<Cell> = (0..64 * 64)
    .map(|i| Cell { height: 0.0, cost: if i % 64 == 32 && i / 64 < 40 { 0 } else { 1 } })
    .collect();
grid.set(ivec2(0, 0), 64, &chunk);

// Search once, when he is told where to go, and keep the points. 0.3 is the most two cells may differ in height, and
// 5000 the most cells searched.
let way = match grid.find(vec2(4.0, 4.0), vec2(60.0, 4.0), 0.3, 5000) {
    Route::Found(points) => points,
    Route::NoWay | Route::GaveUp => Vec::new(),
};
# assert!(way.len() > 2);

/// Each frame. `fall` is how far gravity takes him in it, below 0.
fn follow(physics: &mut Physics, walker: BodyId, way: &mut Vec<Vec3>, speed: f32, fall: f32, dt: f32) {
    let Some((at, _)) = physics.transform(walker) else { return };
    while way.first().is_some_and(|p| p.xy().distance(at.xy()) < 0.2) {
        way.remove(0);
    }
    let by = way.first().map_or(vec2(0.0, 0.0), |p| (p.xy() - at.xy()).clamp_length_max(speed * dt));
    physics.move_character(walker, by.extend(fall), dt);
}
```

The points are the middles of cells, his own first and the goal's last, joined by straight lines that cost no more than
the steps they replace, so a detour round a swamp stays. To unload a chunk set its cells to `Cell::default()`. The same
grid and question give the same way on every system, and `find` takes `&self`, so it may run on a thread of its own.

What to know:

- **`move_character` climbs no steps.** A way over a step can be walked by a body only where the scenery has a ramp;
  without physics, set z from your own ground. z is right at the points only, not between them.
- `step` holds going down too: no jumping off ledges.
- One height a cell: no bridge over a road, no floor above another.
- The walker has no width here, so ways touch the corners of blocked cells. Block the cells next to walls, or use cells
  wider than he is and let `move_character` slide.
- Slopes cost nothing: give steep cells a higher cost.
- Give the cheapest common ground cost 1. If all of it costs 3, the way is right but the search spreads far wider.
- A goal that cannot be reached uses up the whole limit: do not ask again every frame.
- A goal in a chunk not loaded is `NoWay`: head for the edge of what is loaded.
- The way is not always the very shortest: its lines join cells of the cheapest way of eight directions.

A search costs about 1.3 microseconds a cell searched, so a limit of 5000 is at most some 7 milliseconds. Measured on a
grid of 2048 by 2048, on a 12 core desktop busy with other work, best of five: filling it in chunks 105 ms, changing a
cell under a microsecond, corner to corner over open ground 4 ms, with 30 in 100 cells blocked 1.4 s, and a goal walled
in, which searches all 4 million cells, 5.2 s. The grid takes 32 MB, and such a search another 64 MB or more while it
runs.

## Games for several players

`net` joins a few friends over the network. One of them hosts, in the game or in a program without a window (`Net` and
`Physics` need none), and decides everything; the others tell it what they do and are told what is so. The engine carries
bytes: what they mean is yours to say, and to check, as they come from someone else.

```rust,no_run
use glyphlight::net::{Event, HOST, Key, Net, Send};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
/// Raise it with every change to the messages or the rules: only like meets like.
const VERSION: u64 = 1;

let key = Key::random(); // give it to your friends: `key.to_string()`, and back with `text.parse()`
let mut host = Net::host(7777, &key, VERSION, 7)?;
let mut guest = Net::join("127.0.0.1:7777", &key, VERSION, b"Ann")?;

// Each frame, on either side: take in, read all, send, flush.
host.update();
while let Some(event) = host.next() {
    match event {
        Event::Joined { peer, hello } => println!("{peer} is {}", String::from_utf8_lossy(&hello)),
        Event::Message { peer, bytes } => println!("{peer} sent {} bytes", bytes.len()),
        Event::Left { peer, why } => println!("{peer} is gone: {why:?}"),
    }
}
host.send(1, b"where everyone is", Send::Once);
host.flush();
guest.send(HOST, b"what I do", Send::Once);
# Ok(())
# }
```

- `Send::Once` may be lost, up to 1200 bytes: for what the next one replaces. `Send::Surely` arrives and in order, up to
  a megabyte: for the world when someone joins, for chat, for what is picked up. Between the two there is no order.
- A `flush` sends a peer at most 8000 bytes. `Once` goes first, and what of it is beyond that is lost.
- Friends may join at any time. The host is `HOST` (0) and has no connection to itself; guests count from 1, and one who
  comes back gets a new number: tell who it is by the greeting. When the host ends, the game ends for all.
- **Another's figure** is drawn a tenth of a second in the past, so that it moves evenly: `Track::push` what comes, with
  the host's time, and draw where `Track::step(app.dt)` says. The same serves crates and foes that the host moves.
- **One's own figure** does not wait. Move it at once by the host's own rule, keep each input in `Inputs` and send its
  number with it. The host answers with the place it reckons and the last number done: `confirm` that, start from that
  place and do again what `iter` still gives. Send what is unconfirmed again each time, and a lost packet costs nothing.
- Send inputs each tick and the state about 20 times a second. Cloth, hair, plants and particles need not be sent.
- `Net::worsen(0.1, 0.05)` delays and loses what one side sends. Try the game so before your friends do.
- `Why::NoAnswer` means a wrong address, key or version, or a router in the way: the host does not say which.
- Outside one local network the host's router must forward the UDP port to it. IPv4 only.
- Whoever has the key is trusted. They could pose as another guest or flood the host; others can neither join nor read.
- Set your net to `None` under `app.closing`, which tells the others at once. After ten seconds without a frame they
  give you up. On Linux a hidden window goes on; on macOS and Windows this was not tried.

`cargo run --example coop -- host` is a whole game of this kind: a yard, a lantern each, and crates to shove.

## Saving

`save` keeps a game's bytes in named slots, and the save before the last as a backup. Turning your state into bytes and
back is the game's own work.

```rust,no_run
use glyphlight::{app::{self, App, Config}, camera::Camera, glam::Vec3, renderer::Scene, save::Saves};

/// Raise it with every change to what the bytes mean.
const VERSION: u32 = 2;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let saves = Saves::new("The Wood")?;
    let mut steps = 0u32;
    let mut may_write = true;
    match saves.read("slot-1")? {
        None => {} // a first start
        Some(save) => {
            if let Some(why) = &save.backup {
                println!("The newest save is lost, this is the one before: {why}");
            }
            match (save.version, save.bytes.as_slice()) {
                (1, &[low]) => steps = low.into(), // an older one is converted
                (VERSION, bytes) => steps = u32::from_le_bytes(bytes.try_into()?),
                _ => may_write = false, // a newer one is refused, and left alone
            }
        }
    }
    app::run(Config::default(), move |app: &mut App| {
        if app.closing
            && may_write
            && let Err(why) = saves.write("slot-1", VERSION, &steps.to_le_bytes())
        {
            eprintln!("{why}");
        }
        steps = steps.wrapping_add(1);
        Scene {
            camera: Camera { target: Vec3::ZERO, screen: app.screen, zoom: 1.0, turn: 0.0 },
            time: app.time,
            player: Vec3::ZERO,
            lantern: (Vec3::Z * 1.5, 9.0),
            moonlight: 1.0,
            dread: 0.0,
            memory: 0.0,
            cut_away: 0.0,
            cut: 0,
        }
    })?;
    Ok(())
}
```

`read` gives `Ok(None)` for a slot never written and `Err` for one that cannot be used: never take the second for the
first and start afresh over it. `list` gives the slots, newest first; a damaged one is listed too.

`Saves::new` keeps them in `GAME/saves` under `$XDG_DATA_HOME` or `~/.local/share` on Linux,
`~/Library/Application Support` on macOS and `%APPDATA%` on Windows. `Saves::at` takes a folder of your own.

- 64 MiB a save. Slot: 1 to 32 of `a-z 0-9 - _`. Game: 1 to 64 of `A-Z a-z 0-9 space - _`, no space at either end.
  Neither may be a Windows device name (`con`, `nul`, `com1`...). Others are refused, not altered. A title the player
  types, in any script, belongs in the game's own bytes.
- There is no cloud and no encryption. The checksum finds accidents, not cheating. Bytes that pass are still to be parsed with care.
- The game name is the folder: pick one no other game has, and never change it. A folder given to `at` belongs to one
  game.
- A save by a newer version of the game loads as any other: compare `version`, and do not write to that slot, or two
  writes later the newer save is gone.
- A write waits for the disk, often 10 to 100 ms: save at a pause or on a thread of the game's own (`Saves` can be
  cloned). Save now and then too: a crash or a killed process never reaches `closing`.
- A power cut right after a write may bring back the former save, never half a one (as far as the disk keeps its word).
- Two copies of a game do not damage a file, but the last to write a slot wins. Where a network drive has no locks, only
  one copy may run.
- On Windows it is `%APPDATA%`, not "Saved Games", which a player may have moved and the standard library cannot find.

## Sound

```rust,ignore
app.audio = Some(Audio::open(vec![wind])); // loops, silent until raised
audio.set_loop(0, 0.4, 0.0);               // which, how loud, left -1 to right 1
audio.play(step.clone(), 0.8, 0.2);
```

Sounds are `Arc<[f32]>`, one channel at `audio::RATE` (44100 a second). Without a sound device the game runs silent.

## Reloading files while the game runs

`reload::Watch` says which files have changed on disk, and `reload::replace` loads one in the old value's place. Add a
file before first reading it, and ask each frame:

```rust,no_run
use glyphlight::{reload::{Watch, replace}, rig::Rig};

let (mut watch, mut rig) = (Watch::default(), Rig::default());
watch.add("assets/figure.glb"); // number 0
replace("assets/figure.glb", &mut rig, Rig::load);
// Each frame:
while let Some(_number) = watch.next_changed() {
    if replace("assets/figure.glb", &mut rig, Rig::load) {
        // Make kept poses and coats anew here.
    }
}
```

On failure `replace` keeps the old value, says why on stderr and gives false. `cargo run --example reload -- figure.glb`
shows a figure that changes as you export over it.

- A change is told about half a second after the last write. A missing file is not told until it is back. The files are
  looked at, at most four times a second, on the thread that asks.
- Poses of the old rig do not fit the new one: make them anew with `rig.rest()`, or drawing may panic. Bone and clip
  numbers may mean something else, so look names up again. A game that looks up and samples each frame need do nothing.
- A clip that has vanished gives None from `rig.clip`, and sampling a number that is not there gives the rest pose.
- A `Coat` is planted on the old triangles: drop it and plant a new one at rest. `Hair` can stay.
- Sounds: bring your decoder, `replace(path, &mut sound, my_decoder)`; the next `play` uses the new one. Loops are handed
  to `Audio::open`, so a new loop needs the audio opened again.
- A second save of the same length within the file system's time step (2 s on FAT) is missed, and a failed read is not
  tried again until the file changes: on Windows a program may hold it locked, so save again.
- Loading happens on your thread, so a large figure costs a hitch, and a dead network drive can stall the look. Files
  over 64 MiB are refused.
