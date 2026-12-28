# Glyphlight

A game engine that draws an isometric world out of characters and lights it with traced rays. Written in Rust, callable
from C, C++ and any language that can call C.

![A walker with a lantern pushes over a tower of crates, under a red banner](docs/demo.png)

- **Ray traced light**, on the processor, so it needs no special graphics card: a lantern with shadows, moonlight, and
  light that bounces off what it falls on.
- **Shadows** that soften with distance, from sun, moon and every lamp, and darker corners, all of it traced.
- **Particles**: fire that lights what is round it, smoke that throws shadows, sparks, dust, leaves.
- **Bloom** round everything that gives off light.
- **Volumetric fog**: ground mist that the lantern shines into, with shadows in it.
- **Coloured glass**: light comes through it in its colour, with shafts behind it.
- **Anti-aliasing** by drawing at twice the size (4 samples a pixel).
- **Physics** on [Rapier](https://rapier.rs): balls, boxes, capsules, cloth in the wind, scenery as a mesh, a character that
  walks, rays, contacts.
- **Skeletal animation** from Blender's `.glb` files or built in code: clips, crossfades, masks and IK.
- **Plants** in one call that lean with the wind, let gusts run through them and part round whoever walks.
- Water with reflections and rings from every step, text in four faces, a sound mixer, keyboard, mouse and gamepad.

## Try it

```sh
cargo run --example demo
```

Walk with WASD or the arrows, drop a ball with Space. `--example fur` shows fur and hair. Building needs Rust, a C compiler
and libclang.

## Use it

From Rust, in `Cargo.toml`:

```toml
glyphlight = "0.3"
```

Then read the [guide](docs/GUIDE.md). From C++ or another language, read [the C interface](docs/C_API.md); there are
examples in [C++](examples/demo.cpp) and [Python](examples/physics.py).

## What it does not do

- There is one style, characters, and one camera angle.
- The light is a lantern, up to six lamps and one great light, sun or moon. Things made of `Glow` shine and bloom but
  light nothing.
- Physics gives no joints of its own; from Rust, `Physics::world` is Rapier itself and has them.
- The world must lie between 0 and 1024 in x and y.
- Gamepads work on Linux only.

| System  | State |
|---------|-------|
| Linux   | Tested, OpenGL 3.3 |
| macOS   | On Metal. Built and drawn in CI only |
| Windows | The library and the Rust demo compile for `windows-gnu`; never run |

## Licences

The four fonts in `assets/fonts` carry their own licences, next to them; a program that includes the engine must ship
these and the licences of the crates it uses. The engine itself is under [MIT](LICENSE-MIT) or
[Apache 2.0](LICENSE-APACHE), whichever you choose.
