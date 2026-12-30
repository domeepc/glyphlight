---
name: glyphlight-physics
description: >
  Physics in a Glyphlight game: Physics bodies, joints and motors, move_character, ray casts, contacts, zones, layers,
  overlaps, cloth for capes and banners, wind, the fixed step, and making movement and hits feel good. Use for "walls I can walk
  through", "character does not fall", "ray hits myself", "cape tangles", "cloth stretches", "motion
  judders", jumping, knockback or screen shake. Not for input, camera or sound setup (glyphlight-game),
  the look (glyphlight-visuals) or changing physics.rs itself (glyphlight-engine).
---

# Glyphlight physics and feel

`glyphlight::physics` is a small layer over Rapier: z is up, one unit is about a metre, and `step` runs whole
steps of 1/60 s.

## When to use

- Bodies, doors and lifts on joints, a walking character, picking with rays, triggers, collision layers, cloth.
- Movement or hits that feel floaty, sticky or weak.

**Not this skill:** reading the devices (`glyphlight-game`).

## Workflow

1. **Inspect.** Find `Physics::new`, where `step` is called, and which `BodyId` is what.
2. **Choose the kind.** `Fixed` scenery (`add_mesh` from the same `Batch` you draw), `Dynamic` for what falls,
   `Kinematic` for what the game steers.
3. **Implement** per frame: forces and moves, `step(app.dt)`, read `next_contact` and `next_visit` until `None`,
   then draw from `smooth_transform` and `draw_cloth_smooth`. Guide: "Physics" and "Cloth".
4. **Check.** Write a `cargo test` with no window: step for some seconds and assert where the body is, as the
   tests in `src/physics.rs` do. A pass rests where expected. Then ask the user to play it for feel.

## Patterns

### A walker with gravity and a jump

```rust
use glyphlight::glam::{Vec2, Vec3};
use glyphlight::physics::{BodyId, Physics};

struct Walker {
    id: BodyId,
    fall: f32,
    grounded: bool,
}

impl Walker {
    fn advance(&mut self, physics: &mut Physics, walk: Vec2, jump: bool, dt: f32) {
        // It feels no gravity but what is in the move.
        self.fall = if self.grounded { -1.0 } else { self.fall - 20.0 * dt };
        if jump && self.grounded {
            self.fall = 7.0;
        }
        let by = (walk * 3.0).extend(self.fall) * dt;
        // Stepped first: before the first step a move finds nothing to stand on.
        physics.step(dt);
        self.grounded = physics.move_character(self.id, by, dt).unwrap_or(false);
    }

    /// What is ahead. From outside the own capsule, or the ray hits it at 0.
    fn ahead(&self, physics: &Physics, way: Vec3) -> Option<BodyId> {
        let (at, _) = physics.transform(self.id)?;
        physics.ray_cast(at + way * 0.5, way, 1.5).map(|hit| hit.body)
    }
}
```

### A door

```rust
use glyphlight::glam::{Vec3, vec3};
use glyphlight::physics::{Body, Goal, Joint, JointId, JointKind, Motor, Physics, Shape};

fn door(physics: &mut Physics, edge: Vec3) -> Option<JointId> {
    let shape = Shape::Block(vec3(0.5, 0.05, 1.0));
    let body = physics.add(&Body { shape, position: edge + Vec3::X * 0.5, ..Default::default() });
    // Hung on the fixed world. Limits are radians from where it stands now.
    let kind = JointKind::Hinge(Vec3::Z);
    physics.join(&Joint { body, to: None, kind, at: edge, limits: Some([0.0, 1.6]) })
}

fn open(physics: &mut Physics, hinge: JointId) {
    physics.set_motor(hinge, Some(Motor { goal: Goal::Position(1.5), force: 100.0 }));
}
```

`Slider(axis)` makes lifts and drawers, `Ball` chains, `Fixed` glues. Joined bodies do not collide.

### A cape

```rust
use glyphlight::glam::{Vec3, vec3};
use glyphlight::mesh::{Batch, Material};
use glyphlight::physics::{BodyId, Cloth, Physics};

fn cape(physics: &mut Physics, wearer: BodyId, neck: Vec3) -> BodyId {
    let corner = neck - Vec3::X * 0.3;
    let across = Vec3::X * 0.6;
    let cape = physics.add_cloth(&Cloth { corner, across, cols: 12, rows: 16, ..Default::default() });
    // Column, row. `None` would fix the point in the air.
    physics.hold(cape, 0, 0, Some(wearer));
    physics.hold(cape, 11, 0, Some(wearer));
    cape
}

fn blow(physics: &mut Physics, cape: BodyId, time: f32, out: &mut Batch) {
    physics.wind = vec3(2.0 + 1.5 * (time * 2.3).sin(), 0.0, 0.0);
    physics.draw_cloth(cape, out, vec3(0.7, 0.1, 0.08), Material::Cloth);
}
```

Several cloths lie on one another and can be held each their own way. `move_hold` moves a point held in the
air, `release` lets one go, `cloth_point` says where one is, `remove` takes the cloth out.

## Feel

The engine has no shake or hit stop; the game does them with what it has. Shake: add a small,
fast-decaying offset along `camera.right()` and `away()` to the camera target only. Hit stop: for a few frames
neither step nor move. Knockback: `impulse` on a dynamic body. Flash: a `Glow` blob for a
few frames. Add one, look, then the next.

## Gotchas

- **Rays and moves find nothing at the start** → queries see the last `step` → step once first.
- **Motor does nothing** → `force` too small for the weight, or a fixed or ball joint (`set_motor` says false).
- **Walker hangs in the air** → no downward part in `by` → add the fall, as above.
- **Stuck on a low step** → it climbs none, not even on a way from `path` with a `step` → make ramps.
- **Walls you walk through** → water and pure black are left out of `add_mesh`, or the move was a
  `set_transform` or `move_to`, which do not slide → walk with `move_character`.
- **A fast body passes a thin wall** → make walls thicker or bodies slower.
- **Judder above 60 Hz** → drawn from `transform` → `smooth_transform`, `draw_cloth_smooth`, also for the camera's
  target.
- **A trigger blocks or reports scenery** → a fixed body as a trigger → `add_zone`, read with `next_visit`.
- **Area damage** → `overlapping` with the blast's shape, once stepped.
- **Contacts missing** → only the newest 1024 are kept → drain `next_contact` every frame.
- **Setters return false on a cloth** → it is moved by holds, gravity and wind.
- **Cloth hangs still in wind** → a steady wind gives little flutter → vary it.
- **Cloth stretches or steps cost milliseconds** → too many points → 16 by 16; C refuses above 32 a way.
- **Cloth folds through itself** → it passes through itself by design → less slack, fewer rows.
- **Two cloths stay crossed** → holds keep them so → move or release the holds; otherwise they part in some
  seconds.
- **A cape does not turn with the figure** → a capsule has no facing → hold in the air and `move_hold` each
  frame.

For other joints (ropes, springs) use `Physics::world`, Rapier's own; vectors cross its older glam as arrays.

## Related skills

- `glyphlight-game`, `glyphlight-visuals`.
- Optional, if installed: `physics-tuning`, `game-feel`.

## Version notes

Last verified 2026-12-29, glyphlight 0.5.0 (rapier3d 0.36).
