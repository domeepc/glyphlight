---
name: glyphlight-animation
description: >
  Animates figures in a Glyphlight game with glyphlight::rig: skeletons from Blender .glb files or built
  in code, clips, crossfades, upper body masks, two bone IK, bones that hold things and footfalls. Use
  for "import my Blender character", "play a walk cycle", "feet slide", "foot floats over the step",
  "wave while walking", "hold a lantern", "cape on a skeleton". Not for bodies and cloth
  (glyphlight-physics), input or camera (glyphlight-game), the look (glyphlight-visuals) or changing
  rig.rs itself (glyphlight-engine).
---

# Animating figures in Glyphlight

No Blender needed for people: `human::Human` gives a dressed rig with 14 clips (skill `glyphlight-assets`).

A `Rig` is a skeleton with solids and clips, a `Pose` one local `Transform` for each bone, a `Place` where the
figure stands. Each frame: sample, blend, correct by IK, draw into `app.layers.actors`.

## When to use

- Bringing in a Blender character, mixing clips, placing feet and hands. **Not** simulation or engine internals.

## Workflow

1. **Inspect.** Load the rig once at frame 0 and print `rig.clips` names; find bones with `rig.bone`.
2. **Export right** (guide, "From Blender"): `.glb`, +Y up, Actions, 4 influences, no Draco, Preserve Volume
   off, looped clips ending as they begin. Each material's name before the dot names its `Material`.
3. **Drive the clip by distance**, then blend, then IK, then `draw`. Read bones only after the last change.
4. **Check.** Save frames at several times of the clip, from the side and the front, and look: feet planted,
   joints whole, arms opposite to legs. A pass also has a planted foot that stays on its spot while walking.

To try a new export without a restart, watch the file with `reload::Watch` and load it with `reload::replace`
(guide: "Reloading files while the game runs"; `examples/reload.rs`).

## No flicker

A figure's characters are picked and laid relative to where it stands, so they travel with it. That holds for what is drawn
as one figure, and between poses only while the pose stays the same:

- **`rig.rate = 12.0`** takes 12 poses a second in `sample` (a `Human` has it set). The figure still moves smoothly over
  the ground; its limbs step, as in drawn animation, and its characters stand still in between. 8 is stiff, 24 busy, 0 every
  frame.
- **One `figure` for all of someone**: `actors.figure(place.pos, |b| { rig.draw(..); hair.draw(..); b.put(sword, ..) })`.
  What is drawn outside flickers against the body. Give it the feet, not the middle, and the same point every frame.
- **Only `layers.actors`** does this. `close` and `still` are for what does not walk.
- A `reach` or a turned bone after `sample` moves every frame again: change its target at the same rate, or only when the
  change is worth seeing.

## Patterns

### Walk, crossfade, wave, feet on the ground

```rust
use glyphlight::{app::App, glam::{Vec3, Vec3Swizzles}};
use glyphlight::rig::{Place, Rig};

struct Walker {
    time: f32,
    moving: f32,
    yaw: f32,
}

impl Walker {
    fn draw(&mut self, app: &mut App, rig: &Rig, at: Vec3, velocity: Vec3, wave: f32, ground: impl Fn(Vec3) -> f32) {
        let (Some(idle), Some(walk)) = (rig.clip("idle"), rig.clip("walk")) else { return };
        let speed = velocity.xy().length();
        // The clip's own walking speed: 1 unit a second for tools/figure.py's.
        self.time += app.dt * speed / 1.0;
        self.moving += ((speed > 0.1) as u8 as f32 - self.moving).clamp(-app.dt * 5.0, app.dt * 5.0);
        if speed > 0.1 {
            self.yaw = velocity.y.atan2(velocity.x) + std::f32::consts::FRAC_PI_2;
        }
        let place = Place { pos: at, yaw: self.yaw, scale: 1.0 };
        let mut pose = rig.sample(idle, app.frame as f32 / 60.0, true);
        pose.blend(&rig.sample(walk, self.time, true), self.moving, rig, None);
        if let Some(clip) = rig.clip("wave") {
            pose.blend(&rig.sample(clip, app.frame as f32 / 60.0, true), wave, rig, rig.bone("chest"));
        }
        for name in ["foot.L", "foot.R"] {
            let Some(foot) = rig.bone(name) else { continue };
            let was: Vec3 = rig.bone_at(&pose, &place, foot).translation.into();
            let ahead = Vec3::new(self.yaw.sin(), -self.yaw.cos(), 0.0);
            // `ground` is the height there over the height the figure stands at.
            rig.reach(&mut pose, &place, foot, was + Vec3::Z * ground(was), was + ahead * 2.0 + Vec3::Z);
        }
        rig.draw(&pose, &place, &mut app.layers.actors);
    }
}
```

On slopes also lower `place.pos.z` to the lower foot's ground, or that leg cannot reach. A rig built in code has
`add_bone` and `add_part` (solids modelled round the joint) and is animated by writing `pose.bones[i].turn`.

### A lantern, a cape and footfalls, by the bones

```rust
use glyphlight::{app::App, glam::{Affine3A, Vec3, vec3}};
use glyphlight::physics::{BodyId, Physics};
use glyphlight::rig::{Place, Pose, Rig};

/// `up` holds for each foot whether it is off the ground. The heights are the ankle joint's, at scale 1.
/// Gives where the lantern is, for `Scene::lantern`.
fn attach(app: &mut App, rig: &Rig, (pose, place): (&Pose, &Place), up: &mut [bool; 2], cape: (&mut Physics, BodyId))
-> Vec3 {
    let at = |name| rig.bone(name).map(|bone| rig.bone_at(pose, place, bone));
    for (name, raised) in ["foot.L", "foot.R"].into_iter().zip(up) {
        let Some(foot) = at(name).map(|f| Vec3::from(f.translation)) else { continue };
        let height = foot.z - place.pos.z;
        if height > 0.13 {
            *raised = true;
        } else if *raised && height < 0.1 {
            *raised = false;
            app.renderer.ripple(foot.truncate().extend(place.pos.z), 0.5);
        }
    }
    // The cape's top row of 12, held in the air (`hold(cape, col, 0, None)`): a figure's back is +y unturned.
    let chest = at("chest").unwrap_or(Affine3A::IDENTITY);
    for col in 0..12 {
        let x = (col as f32 / 11.0 - 0.5) * 0.4;
        cape.0.move_hold(cape.1, col, 0, chest.transform_point3(vec3(x, 0.14, 0.18)));
    }
    at("hand.R").map_or(place.pos, |hand| hand.transform_point3(vec3(0.0, 0.0, -0.15)))
}
```

Move the held points before `Physics::step`, then `draw_cloth`. Keep `app.renderer.walkers` to the feet of
figures other than the player, so that plants part round them.

For crowds call `rig.draw_instanced` in place of `rig.draw`: the same picture, bent on the graphics card. A `Coat` needs
the solids of `rig.draw`. A game with its own skinning keeps a `mesh::Model` and calls `Batch::instance`.

An animal's fur or scales is a `hair::Coat`: `Coat::new` once on what the rig draws at rest, `coat.grow_instanced` on
what `rig.draw` adds each frame, one coat per limb. `Batch::fur` is for moss and pelts. `hair::Hair` is stepped each frame at the head, with `hair.rate = rig.rate` so that it does not flicker: `Hair::cut` with a `Cut` for people, `Hair::beard` beside it for a beard, `Hair::new` for manes and tails (guide:
"Fur and hair"; `--example fur`).

## Gotchas

- **Feet slide** → the clip's time does not follow the distance covered → advance it by speed / clip speed.
- **Figure walks backwards or sideways** → a figure faces -y at yaw 0 → `yaw = dir.y.atan2(dir.x) + PI / 2`.
- **A clip is missing** → the action was not pushed to the NLA, or Actions mode was off → export again.
- **Joints pinch or differ from Blender** → Preserve Volume, or over 4 influences → turn off, limit to 4.
- **Knee bends backwards** → the pole is behind the figure → give a point ahead of it.
- **A hitch each loop** → the last key is not the first pose → key it again; a load error says what to export.
- **A figure shimmers as it walks** → no `rate`, or parts drawn outside `figure` → see "No flicker".
- **A joint bends the wrong way after `reach`** → `rig.hold(&mut pose)`, for a `Human` or a rig with `limits` of its own.
- **All figures lose their shadows** → more than 200,000 triangles in `actors` → fewer or simpler figures.
- **A cape goes through the body** → cloth does not collide with the rig → hold it further out.

## Related skills

`glyphlight-assets`, `glyphlight-game`, `glyphlight-physics`, `glyphlight-visuals`, `glyphlight-engine`; if installed, `game-feel`.

## Version notes

Last verified 2026-12-31, glyphlight 0.8.0. No state machine, root motion, retargeting, animation events,
morph targets or textures.
