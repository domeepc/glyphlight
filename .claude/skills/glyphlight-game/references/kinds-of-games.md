# Kinds of games, and what each is made of

Find the row, load the skills it names, start from its example. The engine draws, lights, sounds, moves bodies and sends
packets; rules, state and content are the game's. What is the same for all: one frame function, one state struct, one
enum for the page or level that is on.

| Kind | Camera | World | Take | Start from |
|---|---|---|---|---|
| Adventure, story | follows, `zoom` 1 | `load_world` a place; `Scene::cut` between them | `film` flights, `ui`, `Saves`, `audio` loops by place | `demo`, `menu` |
| Role play, action | follows | `Renderer::add` by chunk | `Human` clips `attack`, `block`, `hit`, `die`; `Physics::overlapping`; `path` | `gallery`, `demo` |
| Survival, building | follows | chunks, rebuilt when built on | `Look::settle`, `underfoot`, plants, emitters, `Saves` | `gallery rain` |
| Horror | near, `zoom` 1.3 | halls with `look.deep` | small lantern, `Scene::dread`, fog, `moonlight` 0.2 | `demo` |
| Stealth | follows | walls, `look.open` | clip `sneak`; `Physics::ray_cast` for who sees whom; light level by distance to lamps | `demo` |
| Strategy, tactics | free, `zoom` 0.6; `camera.turn` | `load_world`; `world_grain` above 1 | `path::Grid`, `draw_instanced`, `Detail::Far`, `app.mouse` | `gallery`, `menu` |
| City, colony | free, `zoom` 0.5 | a chunk for each block | `path`, instanced crowds, `Look::sky` for the day | `gallery` |
| Tower defence | fixed | one `load_world` | `path` once a map, emitters for hits, lamps for towers | `gallery` |
| Puzzle, physics toy | fixed | one small room | `Physics` joints, zones, `smooth_transform` | `demo` |
| Platformer, runner | follows from the side, `turn` | `look.heights` for tall maps | `move_character`, clips `run`, `jump` | `demo` |
| Racing, vehicles | follows ahead of the car | chunks along the road | `Physics` wheel joints with motors, dust, sparks | `demo` |
| Roguelike, dungeon | follows or by the room | rooms as chunks from `Rng::new(seed)` | `path` with `Grid`, `look.open`, `Saves` | `gallery` |
| Party, co-op | fits all players | one `load_world` | `net::Net`, `Inputs`, `Track` | `coop` |
| Fishing, farming, calm | slow follow | ponds with `water_tile`, plants | `ripple`, `Look::settle`, sky by the hour, sound | `gallery rain` |
| Card, board, text | fixed on a table | one small room | `ui`, `text`, `layers.close` for faces | `menu` |

Not a fit: first person or perspective views, photographs and textures, and matches of strangers over the internet
(friends join by address).

## Recipes every kind needs

### Pages: title, play, pause

```rust
use glyphlight::prelude::*;

enum Page {
    Title,
    Play,
    Paused,
}

fn frame(app: &mut App, page: &mut Page, player: Vec3) -> Scene {
    *page = match page {
        Page::Title if app.key_pressed(KeyCode::Enter) => Page::Play,
        Page::Play if app.key_pressed(KeyCode::Escape) => Page::Paused,
        Page::Paused if app.key_pressed(KeyCode::Escape) => Page::Play,
        _ => return app.scene(player),
    };
    app.scene(player)
}
```

Step the game only in `Play`; draw it in all three. Another place is another `load_world` and another `Scene::cut`.

### Someone who hunts the player

```rust
use glyphlight::glam::Vec3Swizzles;
use glyphlight::prelude::*;

struct Foe {
    at: Vec3,
    /// Seconds left of the blow or the stagger that is on.
    busy: f32,
}

impl Foe {
    /// The clip to show, and whether his blow lands now.
    fn step(&mut self, player: Vec3, dt: f32) -> (&'static str, bool) {
        self.busy -= dt;
        let way = (player - self.at).xy();
        if self.busy > 0.0 {
            // The blow falls half way through.
            return ("attack", (self.busy - 0.35).abs() < dt * 0.5);
        }
        match way.length() {
            ..1.2 => {
                self.busy = 0.7;
                ("attack", false)
            }
            ..12.0 => {
                self.at += (way.normalize() * 1.6 * dt).extend(0.0);
                ("walk", false)
            }
            _ => ("idle", false),
        }
    }
}
```

Round walls, walk along `path::Grid::find` and ask anew twice a second, not every frame.

### Weather that lasts

```rust
use glyphlight::prelude::*;

/// Rain that comes and goes, and what a step in it does.
fn weather(app: &mut App, feet: Vec3, steps: bool) {
    let look = &mut app.renderer.look;
    look.puddles.get_or_insert_default();
    look.weather.rain = ((app.time * 0.02).sin() * 2.0).clamp(0.0, 1.0);
    look.settle(app.dt);
    if steps && app.renderer.underfoot(feet).puddle > 0.2 {
        app.renderer.ripple(feet, 0.5);
    }
}
```

### Things to pick up

Keep them in a list; draw each into `layers.still` with `Batch::put`; the nearest within 1.2 units and in front is the one
that a key takes. Play `pick_up`, and at 0.5 s move the thing from the list to the hand.
