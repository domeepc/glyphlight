---
name: glyphlight-start
description: >
  Puts the Glyphlight engine into a project: a new game from nothing, or an existing Rust, C or C++ program, with
  Cargo.toml, compiler profiles, the prelude, a first window and the engine's skills copied into the game. Use for
  "start a glyphlight game", "add glyphlight to my project", "import the engine", "update glyphlight to the new
  version", "the build is slow", "install the glyphlight skills". Afterwards glyphlight-game takes over.
---

# Putting Glyphlight into a game

Building needs Rust, a C compiler and libclang. Three steps, then a window opens.

## 1. The project

```sh
cargo new my-game && cd my-game
cargo add glyphlight
```

`cargo add` brings all else: `glam`, `miniquad` and `rapier3d` come out of the engine (`glyphlight::glam`), so never add
them yourself, or two versions meet.

Append this to the game's `Cargo.toml`. Cargo heeds only the profiles of the program being built, not the engine's:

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

## 2. The first window

`src/main.rs`, whole. Someone walks over a field with a lantern, by WASD:

```rust,no_run
use glyphlight::prelude::*;

const MIDDLE: Vec3 = vec3(64.0, 64.0, 0.0);

struct Game {
    hero: Rig,
    speed: f32,
    at: Vec3,
    yaw: f32,
    /// Seconds into the walk, counted by the way covered.
    walked: f32,
}

impl Game {
    fn new() -> Self {
        let clothes = [
            Garment::new(Wear::Trousers, vec3(0.3, 0.2, 0.13)),
            Garment::new(Wear::Shirt, vec3(0.5, 0.12, 0.1)),
            Garment::new(Wear::Boots, vec3(0.2, 0.13, 0.08)),
        ];
        let hero = Human { wears: clothes.into(), ..Default::default() };
        Self { speed: hero.speeds()[0], hero: hero.rig(), at: MIDDLE, yaw: 0.0, walked: 0.0 }
    }

    fn frame(&mut self, app: &mut App) -> Scene {
        if app.frame == 0 {
            let mut ground = Batch::default();
            ground.sheet(vec2(44.0, 44.0), 40.0, 80, Material::Ground, |p| (0.0, vec3(0.2, 0.24, 0.16) * (0.7 + noise(p))));
            app.renderer.load_world(&[(MIDDLE.truncate(), ground)]);
            app.renderer.look.antialias = true;
            app.renderer.look.shadows = true;
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        let held = |key| app.key_down(key) as i32 as f32;
        let steer = vec2(held(KeyCode::D) - held(KeyCode::A), held(KeyCode::W) - held(KeyCode::S)) + app.pad.stick;
        let walk = (RIGHT * steer.x + AWAY * steer.y).clamp_length_max(1.0) * 2.0;
        if walk != Vec2::ZERO {
            self.yaw = walk.to_angle() + std::f32::consts::FRAC_PI_2;
        }
        self.at += walk.extend(0.0) * app.dt;
        self.walked += app.dt * walk.length() / self.speed;

        let clip = if walk == Vec2::ZERO { "idle" } else { "walk" };
        let time = if walk == Vec2::ZERO { app.time } else { self.walked };
        let pose = self.hero.sample(self.hero.clip(clip).unwrap(), time, true);
        self.hero.draw(&pose, &Place { pos: self.at, yaw: self.yaw, scale: 1.0 }, &mut app.layers.actors);
        app.scene(self.at)
    }
}

fn main() -> Result<(), &'static str> {
    let mut game = Game::new();
    app::run(Config { title: "My game".into(), ..Default::default() }, move |app| game.frame(app))
}
```

`app.scene(player)` is a plain scene: the camera on him, a lantern and a moon. Change what differs:
`Scene { moonlight: 0.3, ..app.scene(self.at) }`. Run it with `cargo run`; players get `cargo build --release`.

## 3. The skills

The crate carries these skills, the guide and all examples, always of the version in use:

```sh
crate=$(cargo metadata --format-version 1 | python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"]=="glyphlight")[:-11])')
mkdir -p .claude/skills && cp -r "$crate"/.claude/skills/glyphlight-* .claude/skills/
```

Or once for all games, in Claude Code: `/plugin marketplace add domeepc/glyphlight`, then
`/plugin install glyphlight@glyphlight`. Do one of the two. In the game's `CLAUDE.md` write one line: "Made with
Glyphlight: load the skill `glyphlight-game` first; the guide is `docs/GUIDE.md` in the crate."

`$crate/examples` holds programs to copy from; `$crate/examples/gallery` has people, animals, monsters and things ready
made (skill `glyphlight-assets`).

## C, C++ and others

`cargo build --release` in the engine's folder makes a shared and a static library; `include/glyphlight.h` is the whole
interface. `docs/C_API.md`, "Build and link", has the command for each system.

## Into a program that is there already

- It must hand its loop to `app::run`, once a program: the frame function is called with everything a frame needs.
- Units: z is up, 1 is a metre, angles in radians, colours 0 to 1. Turn y-up models and pixel positions at the edge.
- Assets: `.glb` for figures (skill `glyphlight-animation`); textures are not read, as all is written in characters.

## A new version

`cargo update -p glyphlight` for a fix, `cargo add glyphlight@0.8` for a step. The defaults draw what they drew, but where
the release says so. Copy the skills again. Save a frame before and after (`app.save_frame`) and look.

## Gotchas

- **It crawls in a debug build** → the game lacks `[profile.dev] opt-level = 2` → step 1.
- **"cannot find libclang"** → install `libclang-dev` (Debian), `clang-devel` (Fedora), `llvm` (Homebrew, Windows).
- **Two `Vec3` that do not match** → `glam` was added to the game → remove it, use the prelude's.
- **No window on a server** → it needs a display; tests of rules should not call `app::run`.

## Version notes

Last verified 2026-12-31, glyphlight 0.8.0.
