---
name: glyphlight-particles
description: >
  Adds particles to a Glyphlight game with glyphlight::particles::Emitter: fire that lights the scene,
  smoke with soft shadows, sparks, dust motes, falling leaves, splashes, impact and footstep puffs.
  Use for "add a campfire", "smoke from the chimney", "sparks when the sword hits", "dust in the light",
  "make the hit punchier", "the fire gives no light", "particles pop" or "the smoke ignores the wind".
  Not for rain, snow and god rays (glyphlight-visuals), hair and cloth (glyphlight-animation,
  glyphlight-physics) or changing particles.rs itself (glyphlight-engine).
---

# Particles in Glyphlight

An `Emitter` belongs to the game: keep it, `step` it by the game's time and `draw` it into `app.layers.actors`
each frame. Every particle is one character, lit by the traced light unless it `glows`.

## When to use

- Fire, smoke, sparks, dust, leaves, magic, bursts for a hit, a landing or a pickup. **Not** weather.

## Workflow

1. **Inspect.** Find where the game keeps its state and its `dt`, sets `renderer.lamps`, and where the event happens.
2. **Say what it must tell the player**, then pick the preset nearest to that: `fire`, `smoke`, `sparks`, `dust`,
   `leaves`. Change its fields; use `Emitter::new` only when none is near.
3. **Tune in this order:** life and rate (how many hang there: rate times life), motion, size, colour, opacity.
4. **Check.** Save frames a third of a second apart (`app.save_frame`) and look, wide and at 560x900. A pass has a
   shape that reads when still, no particle that comes or goes at once, and figures that stay readable behind it.

## Patterns

### A campfire

```rust
use glyphlight::{app::App, glam::Vec3, particles::Emitter};

struct Campfire {
    parts: [Emitter; 3],
}

impl Campfire {
    fn new(at: Vec3) -> Self {
        let mut smoke = Emitter::smoke(at + Vec3::Z * 0.9, 0.3, 2);
        smoke.rate = 14.0;
        Self { parts: [Emitter::fire(at, 0.35, 1), smoke, Emitter::sparks(at, 0.35, 3)] }
    }

    fn frame(&mut self, app: &mut App) {
        let wind = app.renderer.look.weather.wind;
        for part in &mut self.parts {
            part.step(app.dt, wind, |a, b| app.renderer.meets(a, b));
            part.draw(&mut app.layers.actors);
            // Only the fire has a light. Clear `lamps` before the first fire of the frame.
            app.renderer.lamps.extend(part.lamp());
        }
    }

    /// Lets it die down: what is in the air burns out by itself, and its light with it.
    fn put_out(&mut self) {
        self.parts.iter_mut().for_each(|part| part.rate = 0.0);
    }
}
```

Set `look.shadows` for the shadow of the smoke, on the ground and before the lamps.

### A burst for an event

One emitter serves every hit: move it, then burst. Grade the count by weight: 0 to 4 for a step, 6 to 12 for a hit or a
landing, 20 to 40 for a blow that ends a fight. Few that start fast and slow down (high `drag`) read better than many.

```rust
use glyphlight::glam::{Vec3, vec3};
use glyphlight::particles::{Emitter, Meets, Shape};

fn dust_of_a_landing() -> Emitter {
    let mut puff = Emitter::new(Vec3::ZERO, 7);
    (puff.rate, puff.life) = (0.0, (0.35, 0.7));
    (puff.shape, puff.spread, puff.drag) = (Shape::Ball(0.2), 1.6, 5.0);
    (puff.size, puff.opacity) = ([0.15, 0.4], 0.5);
    puff.color = [vec3(0.6, 0.55, 0.45); 3];
    (puff.chars, puff.mixed) = (b"oO%".to_vec(), true);
    puff
}

/// Away from what was struck.
fn strike(sparks: &mut Emitter, at: Vec3, away: Vec3) {
    (sparks.rate, sparks.at, sparks.velocity) = (0.0, at, away * 4.0 + Vec3::Z);
    sparks.meets = Meets::Bounces(0.3);
    sparks.burst(10);
}
```

Put a short burst where the eye already is, at the moment of the event. It starts where the emitter stands; what `rate`
makes is spread along the way it has moved since the last step, as a trail.

## Gotchas

- **Nothing shows** → `draw` is not called each frame, `rate` is 0 without a `burst`, or `dt` is 0.
- **The fire gives no light** → `lamp()` was not put into `renderer.lamps`, or nearer lamps take all of `look.lamps` (six unless set).
- **Many fires cost much** → each lamp has a map of its own → one emitter with a wider `Shape`, or `light` set to
  `None` on the small ones.
- **Smoke is missing when a scene opens** → it has yet to rise → step it for some 5 seconds first, 0.1 at a time.
- **Smoke throws no shadow** → `look.shadows` is off, `thick` is 0, or it `glows`.
- **Dust is not seen** → it is lit, and hangs in the dark → that is right; move the light, or raise `rate` and `size`.
- **Sparks fall through a crate** → `Renderer::meets` knows only the static world → pass a ray of your physics.
- **Leaves lie in the air over low ground** → the ground is taken at height 0 → set `look.heights`, or the same.
- **A slow frame** → `Renderer::meets` waits for the tracer → step emitters last in the frame, or `|_, _| None`.
- **It hides the player** → fewer, thinner, or beside him; lower `opacity` before `rate`.
- **It is too much** → offer fewer flashes: lower the `light` and the bursts, and keep a sound or a pose as the cue.

## Related skills

`glyphlight-visuals`, `glyphlight-game`, `glyphlight-animation`, `glyphlight-engine`; if installed, `game-feel`.

## Version notes

Last verified 2026-12-28, glyphlight 0.3.0. At most 5000 particles an emitter. From C: `gly_emitter_*`, see
`docs/C_API.md`, "Functions".
