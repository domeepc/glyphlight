# Guide

How to make a game with Glyphlight in Rust. The ideas are the same from C; the names there are in [C_API.md](C_API.md).
`cargo doc --open` has every function.

## A whole program

```rust,no_run
use glyphlight::app::{self, Config};
use glyphlight::camera::Camera;
use glyphlight::glam::{Quat, Vec2, Vec3, vec2, vec3};
use glyphlight::mesh::{Batch, Material};
use glyphlight::miniquad::KeyCode;
use glyphlight::physics::{Body, Physics, Shape};
use glyphlight::renderer::Scene;
use glyphlight::text::{self, Face};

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
        rotation: Quat::IDENTITY,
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
            camera: Camera { target: middle, screen: app.screen, zoom: 1.0, turn: 0.0 },
            time: app.time,
            player: at,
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

## The frame

`app::run` opens the window and calls your function once a frame. You fill `app.layers`, which are empty each time, and
return a `Scene`: where the camera is, where the lantern is, how bright the moon is. When the window closes, your
function is called a last time with `app.closing` set. Save the game there; nothing is drawn.

Units: z is up, 1 is about a metre, angles are in radians and colours go from 0 to 1. `camera::RIGHT` and
`camera::AWAY` are the ground directions that point right and up on the screen.

## What to draw where

A `Batch` holds shapes: `tube`, `blob`, `block`, `sheet`, `glyph`, `water_tile`.

| Put in | For |
|---|---|
| `Renderer::load_world` | Scenery that never moves, in chunks of (centre, batch). Slow to load, cheap to draw |
| `Renderer::fade` | How much of one of those chunks is drawn, 0 to 1. Its light is still traced, so a room without its roof stays dark |
| `Camera::turn` | Radians the view is turned about the vertical; `Camera::right()` and `away()` are the screen's directions on the ground. The world and its moon stay put |
| `layers.actors` | Figures and whatever moves. `Scene::player` pins their characters, so that they do not flicker |
| `layers.still` | Things that lie still but may go, such as an item to pick up |
| `layers.close` | Large pictures near the eye, such as a face |
| `layers.ui` | Text and marks on the screen, in window pixels with y up |

`Material` sets which characters a surface is made of and how it takes light. `Glow` ignores the light and blooms. Pure
black is the contact shadow: put a flat black blob under a thing to ground it.

## Light and the look

The lantern is `Scene::lantern`: a place and how far it reaches; 0 is out. Rays are traced on another thread and shown
one frame later. When the whole picture changes, as in a cut between scenes, change `Scene::cut`, and the light is
traced at once.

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
| `wash` | 0.0 | How much of each cell's own shaded colour lies behind its letter, 0 to 1: surfaces read as solid, letters as their texture |
| `stroke` | 1.0 | Width of the strokes of loose glyphs that bend in the wind, 0.25 to 1: finer grass of the same height |

Characters need not be one size. Raise `world_grain` for calm, broad surfaces, and set `Batch::fine`
(`gly_batch_set_fine`) while adding a small or telling thing of the static world, to have it written with the small,
shape-picked letters of figures. It is lit, misted, hidden and faded as before.

## Fur and hair

```rust,ignore
let from = b.indices.len();
b.tube(&body, brown, Material::Cloth);
b.fur(from, &Fur { length: 0.13, lie: vec3(1.0, 0.0, -1.0), time, ..Default::default() });
```

`Batch::fur` grows a coat on every shape added since `from`, in that shape's own colours. Model the animal anew each frame
with the same shapes in the same order, and every tuft keeps its place. `lie` is the way it is combed: the longer, the
flatter, and the quieter the picture. In the static world, grow it on moss or a pelt with `Batch::fine` set.

```rust,ignore
let roots = scalp(vec3(0.16, 0.16, 0.2), face, 90);          // or your own: (place, way it grows)
let mut hair = Hair::new(&roots, 0.85);                      // kept, one for each head
hair.step(dt, head, turn, wind, &[(head, 0.17), (chest, 0.25)]); // each frame: what it must keep out of
hair.draw(&mut app.layers.actors, dark_red, red, Material::Cloth);
```

`Hair` hangs, swings as the head moves and blows in the wind. A mane is a row of roots, a tail a few at one place.
`stiffness`, `curl`, `thick`, `spread` and `strands` are its fields. Over a coat, add the fur's length to the balls.

Both are thin solids: a tuft is 12 triangles, a strand of straight hair 42. Hair throws shadows, fur leaves that to what it
grows on. `cargo run --example fur` shows them.

## Fonts

There are four faces: `Mono`, which the whole world is written in, `Title`, `Typed` and `Hand`. Each can be given any
TrueType or OpenType font, before the window opens:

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
- Motion is not smoothed between steps, so on a screen faster than 60 Hz it can look slightly uneven.
- `Physics::world` is Rapier's own world, for joints, sensors and the rest.

### Cloth

```rust,ignore
let cape = physics.add_cloth(&Cloth { corner, across, down, cols: 12, rows: 16, ..Default::default() });
physics.hold(cape, 0, 0, Some(walker));   // column, row; `None` fixes it in the air instead
physics.hold(cape, 11, 0, Some(walker));
physics.wind = vec3(2.0, 0.0, 0.0);       // blows cloth only
physics.draw_cloth(cape, &mut app.layers.actors, red, Material::Cloth); // each frame
```

A cloth has a `BodyId`, which `remove`, `transform` (its middle), rays and contacts know; the setters of bodies refuse
it. `move_hold` moves a point held in the air, `release` lets one go. Cloth drapes over bodies and shoves them, lets
`move_character` through, and passes through itself. Removing the wearer drops the cape. A capsule does not turn with a
figure's facing, so neither does a cape held to one.

It comes to rest only in still air, and a steady wind gives little flutter: vary it. 16 by 16 points is a good size;
32 by 32 lying on things can take several milliseconds a step, and stretches more when it moves fast.

## Sound

```rust,ignore
app.audio = Some(Audio::open(vec![wind])); // loops, silent until raised
audio.set_loop(0, 0.4, 0.0);               // which, how loud, left -1 to right 1
audio.play(step.clone(), 0.8, 0.2);
```

Sounds are `Arc<[f32]>`, one channel at `audio::RATE` (44100 a second). Without a sound device the game runs silent.
