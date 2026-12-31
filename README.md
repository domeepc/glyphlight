# Glyphlight

[![Crate](https://img.shields.io/crates/v/glyphlight.svg)](https://crates.io/crates/glyphlight)
[![CI](https://github.com/domeepc/glyphlight/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/domeepc/glyphlight/actions/workflows/ci.yml)

A game engine that draws an isometric world out of characters and lights it with traced rays. Written in Rust, callable
from C, C++ and any language that can call C.

![A walker with a lantern pushes over a tower of crates, under a red banner](docs/demo.png)

- **Ray traced light**, on the graphics card, or on the processor where there is none: a lantern with shadows,
  moonlight, and light that bounces off what it falls on.
- **Soft shadows and ambient occlusion**: shadows from sun, moon and every lamp soften with distance, and corners are
  darker, all of it traced. Off until you set `Look::shadows`.
- **Particles**: fire that lights what is round it, smoke that throws shadows, sparks, dust, leaves.
- **Weather**: rain, lying snow, clouds and wind, under a sun or a moon.
- **Everything that glows gives light**: each surface of `Material::Glow` lights what is round it, in its colour.
- **Bloom** round everything that gives off light.
- **Volumetric fog**: ground mist that the lantern shines into, with shadows in it.
- **Coloured glass**: light comes through it in its colour, with shafts behind it.
- **Anti-aliasing** by drawing at twice the size (4 samples a pixel).
- **Physics** on [Rapier](https://rapier.rs): balls, boxes, capsules, cloth in the wind, trigger zones and collision layers,
  scenery as a mesh, a character that walks, rays, contacts, joints with limits and motors.
- **Pathfinding** over a grid the game fills: heights, costs, chunk by chunk, the same way on every system.
- **Games for several players**: friends join a host by its address and a key, over an encrypted line that may lose
  packets, with what it takes to make everyone move smoothly.
- **Saves** in named slots in the system's folder, never half written, with the one before as a backup.
- **Skeletal animation** from Blender's `.glb` files or built in code: clips, crossfades, masks and IK.
- **Reloading**: figures and other assets are read again when their files change, while the game runs.
- **Plants** in one call that lean with the wind, let gusts run through them and part round whoever walks.
- **Fur, scales and hair**: thirty haircuts and six beards that lie along the head and swing below it, loose, tied or braided; pelts
  combed zone by zone over an animal, and overlapping rows of scales.
- **Maps of any height**: the game says where its lowest and highest points are, and light, depth and mist follow.
- **Menus and widgets** drawn in characters: buttons, checkboxes, sliders, lists and text fields, worked by keys, mouse
  or gamepad.
- **Cutscenes**: an editor inside the running game to fly the camera, set keys and play them.
- **A profiler** over the picture: where each frame's time goes, on the graphics card too, and what each effect costs.
- Water with reflections and rings from every step, text in four faces or your own fonts, a sound mixer, keyboard, mouse
  and gamepad.

![Four glowing lumps, orange, violet, green and cyan, light the ground, two walls and a figure](docs/glow.png)

| Strands and scales | Up close |
|---|---|
| ![Two people with long hair, a shaggy beast and a small green dragon](docs/fur.png) | ![The dragon's overlapping scales, its horns and wings](docs/scales.png) |

| Haircuts | Pelts |
|---|---|
| ![Twenty heads, each with another haircut: short, parted, tied, braided, curly](docs/hair.png) | ![Six wolves, from sleek to shaggy, one with a mane](docs/wolves.png) |

| More cuts, and beards |
|---|
| ![Ten more heads, with an undercut, a mohawk, an afro, pigtails and more, and six with beards](docs/beards.png) |

| The camera editor | The profiler |
|---|---|
| ![A dotted path through the yard with four numbered keys, over a list of them and a timeline](docs/flight.png) | ![Tables of milliseconds for the main thread, the tracing and the graphics card](docs/profile.png) |

## Try it

```sh
cargo run --example demo
```

Walk with WASD or the arrows, drop a ball with Space. P shows the profiler, O measures what each effect
costs, C opens the camera editor and V plays what you made. `--example fur` shows fur, scales and hair,
`--example hair` every haircut and beard, `--example wolves` one wolf in six coats,
`--example menu` a pause menu and settings,
`--example reload` a figure that is read again when its file changes,
and `--example coop -- host` opens a yard that friends can join.
Building needs Rust, a C compiler and libclang.

## Use it

From Rust, in `Cargo.toml`:

```toml
glyphlight = "0.7"
```

Then read the [guide](docs/GUIDE.md). From C++ or another language, read [the C interface](docs/C_API.md); there are
examples in [C++](examples/demo.cpp) and Python ([physics](examples/physics.py), [network](examples/net.py)).

A campfire with soft shadows takes a few lines:

![A walker beside a campfire throws a long, soft shadow, and smoke rises over the flames](docs/campfire.png)

```rust,ignore
app.renderer.look.shadows = true;
let mut fire = Emitter::fire(hearth, 0.35, 1);      // kept from frame to frame
let mut smoke = Emitter::smoke(hearth + Vec3::Z * 0.9, 0.3, 2);

let wind = app.renderer.look.weather.wind;          // each frame
for e in [&mut fire, &mut smoke] {
    e.step(app.dt, wind, |a, b| app.renderer.meets(a, b));
    e.draw(&mut app.layers.actors);
}
app.renderer.lamps = fire.lamp().into_iter().collect();
```

## What it does not do

- There is one style, characters, and one camera tilt; the view can turn all the way round.
- There is one lantern and one great light, sun or moon. Six lamps shine at once unless the game allows more with
  `Look::lamps`. The light of `Glow` is soft, and figures shadow it only with `Look::glow_shadows`. A fire made of particles
  gives light by the lamp that `Emitter::lamp()` gives.
- A world loaded at once must lie between 0 and 1024 in x and y. One added chunk by chunk may reach from -5000 to 5000.
- Players find each other by address: there is no lobby, no relay and no way round a router that does not forward the
  port. When the host leaves, the game ends.
- A save holds bytes that the game makes itself. There is no cloud and no encryption.
- Pathfinding knows one height a cell and no width of the walker: no bridges or floors, and ways touch corners.
- There is one gamepad: a stick, the D-pad and six buttons. On Windows only pads that speak XInput, as Xbox's do. Not yet
  tried with a real pad on macOS and Windows.

| System  | State |
|---------|-------|
| Linux   | Tested, OpenGL 3.3 |
| macOS   | On Metal. Built and drawn in CI only |
| Windows | Built and tested in CI, without a window; never drawn |

## Licences

The four fonts in `assets/fonts` carry their own licences, next to them; a program that includes the engine must ship
these and the licences of the crates it uses. The engine itself is under [MIT](LICENSE-MIT) or
[Apache 2.0](LICENSE-APACHE), whichever you choose. See [CONTRIBUTING.md](CONTRIBUTING.md) to help.
