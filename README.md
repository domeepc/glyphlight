# Glyphlight

[![Crate](https://img.shields.io/crates/v/glyphlight.svg)](https://crates.io/crates/glyphlight)
[![CI](https://github.com/domeepc/glyphlight/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/domeepc/glyphlight/actions/workflows/ci.yml)

A game engine that draws an isometric world out of characters and lights it with traced rays. Written in Rust, callable
from C, C++ and any language that can call C.

![A walker with a lantern pushes over a tower of crates, under a red banner](docs/demo.png)

- **Ray traced light**, on the graphics card, or on the processor where there is none: a lantern with shadows, sun or
  moon, lamps, and light that bounces off what it falls on. Soft shadows and dark corners with `Look::shadows`.
- **Everything that glows gives light** in its own colour, with bloom round it. Coloured glass tints what passes, ground
  mist takes light and shadow, metal and ice mirror lantern and lamps.
- **People** made in code, of any age and build, in eighteen kinds of clothes: fourteen clips from walking to fighting,
  hands with twelve grips, and places to hang a sword or a pack on.
- **Figures that do not flicker**: each has characters of its own that go along with it.
- **Fur, scales and hair**: thirty haircuts and six beards that swing, loose, tied or braided; pelts combed zone by zone.
- **Skeletal animation** from Blender's `.glb` files or built in code: clips, crossfades, masks and IK.
- **Weather**: rain that fills puddles, snow that lies and melts, clouds and wind. The game can ask what is underfoot.
- **Particles and plants**: fire that lights what is round it, smoke that throws shadows, sparks, dust and leaves; grass
  and trees that lean with the wind and part round whoever walks. Water mirrors, and rings spread from every step.
- **Physics** on [Rapier](https://rapier.rs): bodies, a character that walks, joints with motors, cloth in the wind, zones,
  layers and rays.
- **Pathfinding** over a grid the game fills, the same way on every system.
- **Worlds of any height**, loaded whole or chunk by chunk.
- **Games for several players**: friends join a host by its address and a key, over an encrypted line that may lose
  packets, with what it takes to make everyone move smoothly.
- **Menus and widgets** drawn in characters, worked by keys, mouse or gamepad. Text in four faces or your own fonts.
- **Saves** in named slots, never half written, with the one before as a backup.
- **Tools inside the running game**: an editor for camera flights, a profiler that says what each effect costs, and assets
  read again when their files change.
- A sound mixer, and anti-aliasing at 4 samples a pixel.

| People | What they can do |
|---|---|
| ![Ten people, from a soldier with spear and shield to a small child](docs/people.png) | ![Fourteen figures, each in another clip: walking, running, pushing, sitting, fighting](docs/clips.png) |

| Rain | Snow |
|---|---|
| ![A village in the rain, with lit windows, a fire and puddles](docs/rain.png) | ![The same village under snow](docs/snow.png) |

| Animals | Monsters |
|---|---|
| ![Ten animals, among them a wolf, a deer, a horse and a bear](docs/animals.png) | ![Six monsters, among them a ghoul, a demon, a spider and a slime](docs/monsters.png) |

| Things | Light of what glows |
|---|---|
| ![A house, trees, a well, fences, furniture and other things](docs/things.png) | ![Four glowing lumps, orange, violet, green and cyan, light the ground, two walls and a soldier](docs/glow.png) |

| Strands and scales | Up close |
|---|---|
| ![Two people in robes, a shaggy beast and a small green dragon](docs/fur.png) | ![The dragon's overlapping scales, its horns and wings](docs/scales.png) |

| Haircuts | More cuts, and beards |
|---|---|
| ![Twenty heads, each with another haircut: short, parted, tied, braided, curly](docs/hair.png) | ![Ten more heads, with a mohawk, an afro, pigtails and more, and six with beards](docs/beards.png) |

| Pelts | Hands |
|---|---|
| ![Six wolves, from sleek to shaggy, one with a mane](docs/wolves.png) | ![Twelve hands, each in another grip](docs/hands.png) |

| The camera editor | The profiler |
|---|---|
| ![A dotted path through the yard with four numbered keys, over a list of them and a timeline](docs/flight.png) | ![Tables of milliseconds for the main thread, the tracing and the graphics card](docs/profile.png) |

## Try it

Building needs Rust, a C compiler and libclang.

```sh
cargo run --example gallery
```

Space turns the page. `cargo run --example gallery -- snow` opens one: `people`, `clips`, `hands`, `animals`, `monsters`,
`things`, `rain`, `snow`, `fire` or `glow`. All that is in it is yours to copy into a game.

| `--example` | |
|---|---|
| `demo` | A yard to walk in with WASD or the arrows. Space drops a ball, P shows the profiler, O measures what each effect costs, C opens the camera editor, V plays what you made |
| `fur`, `hair`, `wolves` | Fur, scales and hair; every haircut and beard; one wolf in six coats |
| `menu` | A pause menu and settings |
| `reload` | A figure that is read again when its file changes |
| `coop -- host` | A yard that friends can join |

## Use it

```sh
cargo new my-game && cd my-game
cargo add glyphlight
```

That writes `glyphlight = "0.8"` into `Cargo.toml`. Add these too, as Cargo heeds only the game's own profiles:

```toml
# The light may be traced on the processor, far too slow unoptimised.
[profile.dev]
opt-level = 2

# What players get. About a minute to build.
[profile.release]
lto = "fat"
codegen-units = 1

# Nearly as fast, and built again in seconds: cargo run --profile fast
[profile.fast]
inherits = "release"
lto = false
codegen-units = 256
incremental = true
```

A whole program, `src/main.rs`: someone stands in a field by lantern light.

```rust
use glyphlight::prelude::*;

fn main() -> Result<(), &'static str> {
    let middle = vec3(64.0, 64.0, 0.0);
    let robe = Garment::new(Wear::Robe, vec3(0.5, 0.12, 0.1));
    let hero = Human { wears: vec![robe], ..Default::default() }.rig();
    app::run(Config::default(), move |app| {
        if app.frame == 0 {
            let mut ground = Batch::default();
            ground.sheet(vec2(44.0, 44.0), 40.0, 80, Material::Ground, |_| (0.0, vec3(0.2, 0.24, 0.16)));
            app.renderer.load_world(&[(middle.truncate(), ground)]);
        }
        let pose = hero.sample(hero.clip("idle").unwrap(), app.time, true);
        hero.draw(&pose, &Place { pos: middle, yaw: 0.0, scale: 1.0 }, &mut app.layers.actors);
        app.scene(middle)
    })
}
```

Then read the [guide](docs/GUIDE.md). A campfire with soft shadows takes a few lines more:

![Two people by a campfire, one of them sitting, with smoke rising over the flames](docs/campfire.png)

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

**With an agent**: the crate carries skills that teach a coding agent the engine. Copy them into the game:

```sh
crate=$(cargo metadata --format-version 1 | python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"]=="glyphlight")[:-11])')
mkdir -p .claude/skills && cp -r "$crate"/.claude/skills/glyphlight-* .claude/skills/
```

Or, once for all games, in Claude Code: `/plugin marketplace add domeepc/glyphlight`, then
`/plugin install glyphlight@glyphlight`.

**From C++ or another language**, read [the C interface](docs/C_API.md); there are examples in [C++](examples/demo.cpp) and
Python ([physics](examples/physics.py), [network](examples/net.py)).

## What it does not do

- Everything is drawn in characters, seen from one tilt with no perspective. The view turns all the way round.
- No textures: a thing is its shape, its colour and its material.
- One lantern, one sun or moon, and six lamps at once unless you ask for more.
- Players join by address. There is no lobby or server of ours, and the game ends when the host leaves.
- Paths are found on one level: no bridges and no floors above each other.
- Saves stay on the player's computer, and the game turns its state into bytes itself.
- One gamepad. On Windows it must be of the Xbox kind.

| System  | State |
|---------|-------|
| Linux   | Tested, OpenGL 3.3 |
| macOS   | On Metal. Built and drawn in CI only |
| Windows | Built and tested in CI, without a window; never drawn |

## Licences

The four fonts in `assets/fonts` carry their own licences, next to them; a program that includes the engine must ship
these and the licences of the crates it uses. The engine itself is under [MIT](LICENSE-MIT) or
[Apache 2.0](LICENSE-APACHE), whichever you choose. See [CONTRIBUTING.md](CONTRIBUTING.md) to help.
