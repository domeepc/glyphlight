---
name: glyphlight-visuals
description: >
  Sets the look of a Glyphlight game: Look switches, materials, the lantern and lamps, sun and moon,
  halls with deep bounced light, god rays with shafts and Material::Glass, rain, snow, fog, water and
  reflections, steps in water, plants in the wind, soft shadows and dark corners, legibility and flicker.
  Use for "god rays", "stained glass window", "make it day", "too dark", "hard to read", "the characters shimmer", "why is nothing
  mirrored", "shadows look hard or painted", or frame cost of an effect.
  Not for fire, smoke and sparks (glyphlight-particles), game code (glyphlight-game), physics
  (glyphlight-physics) or editing shaders (glyphlight-engine).
---

# The look of a Glyphlight game

Change the picture through materials, lights and `app.renderer.look`, never by faking light. The defaults
draw the plain night; every effect is a switch.

## When to use

- Lighting a scene, choosing materials, weather, water, glass, halls.
- A picture that is unreadable, flickers or costs too much.

**Not this skill:** a new effect that needs shader or engine code (`glyphlight-engine`).

## Workflow

1. **Inspect.** Find where the game sets `look`, `Scene::lantern`, `moonlight` and `lamps`, and which
   `Material` the surfaces in question use.
2. **Start from what the player should see**, then change one switch at a time.
3. **Implement** with the guide: "Light and the look", "Day and weather", "Halls and caves".
4. **Check.** Save a frame before and after (`app.save_frame`, `magick a.ppm a.png`) and look, wide and in a
   narrow window such as 560x900. A pass shows the effect, with figures, pickups and words still readable.
   Judge flicker in motion: ask the user, or compare two frames a few steps apart.

## Patterns

### A lit hall with a stained window and god rays

```rust
use glyphlight::app::App;
use glyphlight::glam::{vec2, vec3};
use glyphlight::mesh::{Batch, Material};
use glyphlight::renderer::{Lamp, Sky, Weather};

/// A pane for the static world: its colour is the colour of the light that comes through.
fn window(world: &mut Batch) {
    world.block(vec3(40.0, 40.0, 3.0), vec3(1.0, 0.1, 1.5), 0.0, vec3(0.9, 0.2, 0.15), Material::Glass);
}

fn light(app: &mut App, time: f32) {
    let look = &mut app.renderer.look;
    look.deep = true;
    look.shafts = 1.0;
    // A low warm sun. `Scene::moonlight` is still its strength.
    look.sky = Sky { toward: vec3(-0.6, 0.3, 0.5), direct: vec3(1.6, 1.3, 0.9), face: 0.0, ..Default::default() };
    look.weather = Weather { rain: 0.6, wet: 0.8, wind: vec2(0.4, 0.0), ..Default::default() };
    let flicker = 1.0 + 0.08 * (time * 11.0).sin();
    app.renderer.lamps =
        vec![Lamp { at: vec3(42.0, 36.0, 3.0), radius: 14.0, color: vec3(2.3, 1.38, 0.6) * flicker }];
}
```

### Water that mirrors

The bed must dip below `WATER_LEVEL`. A water sheet's vertex colour is not a colour: it is the offset from
the moon's image, so give a far one where no moon should show. The floating characters come from `water_tile`.

```rust
use glyphlight::glam::{vec2, vec3};
use glyphlight::mesh::{Batch, Material, WATER_LEVEL};

fn pond(world: &mut Batch) {
    let low = vec2(30.0, 30.0);
    world.sheet(low, 8.0, 32, Material::Ground, |_| (-0.6, vec3(0.2, 0.26, 0.15)));
    world.sheet(low, 8.0, 4, Material::Water, |_| (WATER_LEVEL, vec3(30.0, 30.0, 0.0)));
    for i in 0..256 {
        let p = low + vec2((i % 16) as f32, (i / 16) as f32) * 0.5;
        // ch, size, offset from the moon, drift speed, drift direction, shine.
        world.water_tile(p.extend(WATER_LEVEL), b'~', 0.3, vec2(30.0, 30.0), 0.0, 0.0, 0.3);
    }
}
```

Water shows the moon's face (`Sky::face`), the lantern, figures and things lying still, the static world's
solids, and grass and reeds at its edge. It does not show the ground, what is under water, contact shadows,
UI, close-ups or other loose glyphs.

### Wind and steps

With `look.plants`, wind 0.3 is air and 1 hard; turn it slowly. Mix heights: grass, reeds and trees answer one gust at
different times. `ripple` by weight and speed: 0.25 wading, 0.5 a walk, 1 a landing. Rings need light to be seen.

### Rain, snow and puddles

```rust
use glyphlight::app::App;
use glyphlight::glam::Vec3;
use glyphlight::renderer::Puddles;

fn start(app: &mut App) {
    // How much of the ground can hold a puddle, and how full they are.
    app.renderer.look.puddles = Some(Puddles { density: 0.5, filled: 0.0 });
}

fn weather(app: &mut App, raining: f32, snowing: f32, feet: Vec3) {
    let look = &mut app.renderer.look;
    (look.weather.rain, look.weather.snow) = (raining, snowing);
    // Wets and fills, or covers in snow, and afterwards dries and melts. `dt * 20.0` has it twenty times as fast.
    look.settle(app.dt);
    let under = app.renderer.underfoot(feet);
    if under.puddle > 0.2 {
        app.renderer.ripple(feet, 0.4); // and a splash; for under.white > 0.5 a crunch
    }
}
```

`density` is how many there are, `filled` how far each has grown from its deepest place; set `filled` yourself for a place
that is always flooded. `underfoot` says too whether it is under a roof, how hard it rains there and how wet it is.
Lightning: `moonlight` times 6 for 0.08 s, off for 0.1 s, times 3 for 0.15 s, the thunder 1 to 4 s later, and offer to
leave flashes out.

### Shadows that ground things

`look.shadows` makes shadows softer with distance, lets `layers.still` and smoke throw them and darkens corners and the ground
at a figure's feet; painted black blobs are left out. A low lamp to one side tells the shape of a room, one overhead
hides it. It adds 1 to 4 ms to the tracer: check a small machine.

### Fur and scales

`hair::Coat::new(&batch, from, fur, Kind::Hair | Kind::Scales)` once on the shape at rest, `coat.grow(&mut batch, from,
dt, wind)` each frame on the shape modelled anew; `grow_instanced` is the same picture built on the graphics card, far
cheaper, but not for the static world. One coat per limb, each with its own `lie`, short on head and legs.
Scales about 0.22 long and 0.15 wide read at zoom 2.4; at most 10000 strands an animal (guide: "Fur and hair").
One coat for a whole animal: `Coat::zoned` with a `Zone` each for ruff, back, belly, legs and tail, from a `PELTS` entry.

## What glass and shafts do, and cost

`Material::Glass` colours the great light, the lantern and the lamps, on floors, figures and bounce; with
`shafts` above 0 the shafts behind it are coloured. Rain, snow and the open sky stop at it. Its limits:
static world only (in `layers` it only looks like glass), the first pane decides the colour, and the light
maps take twice the memory from the first pane on. Shafts are summed only for the world's broad characters,
and glass makes that march take four times the steps. `antialias` costs four times the pixels. `Material::Paper`
passes lamp light dimly and shows shadows of whoever stands behind.

## What glows gives light

Every `Material::Glow` surface that is not black lights what is round it, `look.glow_light` 0 to 8, 1 by default. Glowing
mushrooms, windows and eyes need no `Lamp`. Its shadows are coarse (probes, 0.5 units) and thrown by the static world,
with `look.glow_shadows` by figures too (soft, faint under a large glowing surface). It needs `deep` beyond 11.5 units of
the view's centre or above 3.6, and particles that glow give none. Where a lamp is needed to be sharp or far, use a
`Lamp`, outside the glowing ball, or turn `glow_light` down.

## A map of any height

A world with hills below 0, or taller than 61, sets `look.heights = Some(Heights { low, high })` (`gly_set_heights`)
before loading it: the ground is then its `Material::Ground` triangles, and the light follows the camera's height
(guide: "A map of any height"). Water stays at `mesh::WATER_LEVEL`.

## Metal and ice

`Material::Metal` mirrors the lantern and the lamps in its own colour, `Ice` in white with a little of the sky, both on
figures too. They need a light to mirror: a blade in the dark is dark.

## Gotchas

- **A glowing thing washes out its surroundings** → a `Lamp` sits in it, so it lights twice, or it is large → lower
  `glow_light` or the lamp.
- **No shafts** → `look.shafts` is 0, nothing stands between sun and air to shape them, or with `deep` the air
  is outdoors → set it to 1 and put the window or broken roof between sun and view.
- **A closed hall is lit like a field** → `look.deep` is off → turn it on; make walls and roofs a unit thick
  or light seeps through.
- **High parts of a tall world are lit wrongly** → loaded too near the origin → start 40 units or more away;
  nothing may stand above about 61.
- **A lamp is missing** → only `look.lamps` of them are obeyed, six unless set, those that matter most to the view;
  radius at most 32. Raise it once, at loading (`gly_set_lamp_limit`): a change drops all the light traced.
- **A lamp costs or stutters** → it moves, so its map is traced anew → flicker its colour or radius.
- **A lamp gives no light** → it is shut inside a solid larger than 0.4 from it → move it out.
- **Figures and walls are not mirrored** → no `water_tile` in a chunk in view → add them; a water sheet
  alone does not count.
- **Scenery shimmers** → it is redrawn in `layers.actors` → put what never moves in the world, what lies
  still in `layers.still`, and set `Scene::player`.
- **A small thing cannot be told** → world characters are large → set `Batch::fine` while adding it.
- **Words lost on a busy picture** → print a dark copy 2 pixels offset first; keep `Glow` for few things,
  since only it and bright water bloom.
- **Grass ignores wind or figures** → `look.plants` is off, or `renderer.walkers` is not set.
- **Puddles are always the same** → `look.puddles` is `None`, so they go by `wet` alone → set it and call `settle`.
- **A step makes no ring** → there is no puddle there (`underfoot(at).puddle`), or the foot is too high over the water.
- **A bush throws no shadow, or far corners stay light** → limits of `look.shadows` (guide, "Shadows").
- **A hole where black was meant** → pure black is the contact shadow → use a near-black such as 0.01.

## Related skills

- `glyphlight-game`, `glyphlight-particles`, `glyphlight-engine`.
- Optional, if installed: `game-visuals`, `shader-programming`, `performance-optimization`.

## Version notes

Last verified 2026-12-31, glyphlight 0.8.0.

- From C: `gly_set_sky`, `gly_set_weather`, `gly_set_deep`, `gly_set_shafts`, `gly_set_glow_light`,
  `gly_set_glow_shadows`, `gly_set_lamps`,
  `gly_set_plants`, `gly_set_shadows`, `gly_set_puddles`, `gly_settle`, `gly_underfoot`, `gly_set_walkers`, `gly_ripple`, `gly_batch_plant`, `GLY_MATERIAL_GLASS`; see
  `docs/C_API.md`, "Functions".
