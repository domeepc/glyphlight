---
name: glyphlight-assets
description: >
  Defines and makes what fills a Glyphlight game: people of any age and dress, hands, animals, monsters, weapons,
  things to carry, furniture, buildings and terrain, each with an asset card (size, origin, sockets, materials, clips,
  detail) and the checks that say it is done. Use for "make a character", "add a soldier", "a monster", "put a sword in
  his hand", "asset list", "LOD", "asset spec", "a child version", "build a village". Mixing clips is
  glyphlight-animation; lights and weather are glyphlight-visuals.
---

# Assets for a Glyphlight game

Everything is solids in a `Batch` or a `Rig`, written in characters when drawn. There are no textures: shape, colour and
`Material` are all there is, and about 60 characters of a figure's height is all that is seen. Model the outline.

## Take before you make

| Wanted | Take |
|---|---|
| A person, any age, dress or build | `human::Human`, below |
| Hair, beard | `Hair::cut`, `Hair::beard` with `human.head()`; 30 cuts, 6 beards by name; set `hair.rate = rig.rate` |
| Animal on four legs | `examples/gallery/beasts.rs`: ten from one skeleton and a row of numbers each |
| Monster | the same file: a `Human` with claws, horns and eyes hung on; a spider; a slime |
| Weapon, tool, load, furniture, fence, bridge, house, rock, tree | `examples/gallery/props.rs`: a function each |
| Fur, scales | `hair::Coat` (skill `glyphlight-animation`) |
| Grass, reeds, bush, tree | `Batch::plant` |
| Fire, smoke, sparks, dust, leaves | `particles::Emitter` (skill `glyphlight-particles`) |
| Made in Blender | `Rig::load` (guide, "From Blender") |

The examples are in the crate's folder (skill `glyphlight-start` says where) and are made to be copied into the game and
changed. Look at them with `cargo run --example gallery` in the engine's repo; Space turns the page.

## A person

```rust
use glyphlight::prelude::*;

/// Made once, at loading.
fn soldier() -> (Human, Rig) {
    let steel = vec3(0.42, 0.42, 0.44);
    let who = Human {
        height: 1.8, // a boy of fifteen 1.6, a child 1.25, a small one 0.9: proportions follow
        build: 1.1,
        wears: vec![
            Garment::new(Wear::Trousers, vec3(0.3, 0.2, 0.13)),
            Garment::new(Wear::Shirt, vec3(0.5, 0.12, 0.1)),
            Garment::new(Wear::Armour, steel),
            Garment { material: Material::Cloth, ..Garment::new(Wear::Helmet, steel) },
        ],
        ..Default::default()
    };
    let rig = who.rig();
    (who, rig)
}

/// Each frame: one figure, so that body and sword keep their characters together and nothing flickers.
fn draw(app: &mut App, rig: &Rig, sword: &Batch, clip: &str, time: f32, place: &Place) {
    let mut pose = rig.sample(rig.clip(clip).unwrap(), time, true);
    human::hand(rig, &mut pose, Side::Right, Grip::Hold);
    app.layers.actors.figure(place.pos, |b| {
        rig.draw(&pose, place, b);
        b.put(sword, rig.bone_at(&pose, place, rig.bone("grip.R").unwrap()));
    });
}
```

- **Clothes**, skin outward: `Under`, `Trousers`, `Shorts`, `Shirt`, `Dress`, `Skirt`, `Suspenders`, `Boots`, `Gloves`,
  `Vest`, `Armour`, `Coat`, `Robe`, `Belt`, `Cloak`, `Hat`, `Helmet`, `Hood`. Any order; each lies over what is under it.
- **Clips** that go round: `idle`, `walk`, `run`, `sneak`, `push`, `carry`, `crouch`, `sit`, `block`. Once: `jump`,
  `pick_up`, `attack`, `hit`, `die`. `human.speeds()` has the speed that `walk` and `run` are made for.
- **Sockets**: `grip.L`, `grip.R`, `back`, `belt.L`, `belt.R`, `head.top`, `head.middle` (hair grows round it).
  What must hang or stand upright (lantern, bucket, staff) takes the socket's place but not its turn.
- **Hands**: `Open`, `Relaxed`, `Fist`, `HalfFist`, `Hold`, `Pinch`, `Point`, `Victory`, `Cup`, `Push`, `Reach`, `Claw`;
  fingers are modelled with `Detail::Close` only.
- **Joints**: `rig.hold(&mut pose)` turns back what was bent too far by hand or by `reach`.
- All people share one skeleton: a pose made for one fits any other.

## The asset card

Write one for each asset before modelling it, in the game's `ASSETS.md`. A field that does not apply says "none".

```text
id:          soldier_01              lower case, never reused
type:        character | animal | monster | object | terrain | effect
origin:      on the ground between the feet; held things at the grip; faces -y, z up
size:        0.6 x 0.4 x 1.8 units   as it stands
collision:   capsule 0.3 x 1.8       a physics Shape, simpler than what is seen
sockets:     grip.R sword, back shield
materials:   Cloth, Metal, Flesh
clips:       idle, walk, attack, hit, die     and which go round; rate 12
layer:       world | still | actors  see "What to draw where" in the guide
detail:      near Close, usual Usual, far Far, and at what size each
budget:      1700 triangles
tags:        human, hostile
```

It is done when:

1. Its foot is at z 0 and its size on the card is the size of its vertices.
2. A frame is saved of it from the front, a quarter turn, the side and the back, at the zoom of the game, once wide and
   once at 560x900, and it is told from its neighbours by outline alone.
3. Every clip on the card is seen at four moments: no joint tears, feet stay on the ground, a planted foot stays put.
4. What it holds sits in the hand through every clip.
5. It stands in the dark, by the lantern and under the moon, and can still be made out.

## Materials

| Thing | `Material` | | Thing | `Material` |
|---|---|---|---|---|
| Stone, plaster, brick | `Stone` | | Blades, armour, chains | `Metal` |
| Wood, bark, leather | `Wood` | | Ice, gems, slime | `Ice` |
| Ground, soil, mud | `Ground` | | Window, bottle | `Glass`, world only |
| Clothes, hide, feathers | `Cloth` | | Paper wall, lampshade | `Paper` |
| Skin | `Flesh` | | Eyes, flames, runes | `Glow` |
| Water | `Water` with `water_tile` | | Bone, horn, teeth | `Bone` |

Rain wets and fills puddles on `Ground`; snow lies on whatever looks up. A colour's brightest part is best between 0.2 and
0.7: the light does the rest, and pure black means a contact shadow.

## Near and far

The camera has no perspective, so size on screen goes by zoom alone.

```rust
use glyphlight::prelude::*;

/// Which of three rigs of one person to draw, or none.
fn detail(camera: &Camera, at: Vec3) -> Option<Detail> {
    // Off the window. Keep those whose shadow or light still falls into it.
    if !camera.sees(at.truncate(), 3.0) {
        return None;
    }
    // How many pixels high he is.
    Some(match camera.pixels_per_unit() * 1.8 {
        240.0.. => Detail::Close,
        70.0.. => Detail::Usual,
        _ => Detail::Far,
    })
}
```

- Crowds: `rig.draw_instanced`, which looks the same and costs the game's thread almost nothing.
- Shadows of figures stop at 200,000 triangles together: 100 people of `Usual` are 170,000, of `Far` 75,000. Hair gives up
  its shadow first.
- What never moves goes into the world once (`load_world`, `add`), however much there is.

## A thing

```rust
use glyphlight::prelude::*;

/// A barrel, its foot at the origin.
fn barrel() -> Batch {
    let mut b = Batch::default();
    b.tube(&[(Vec3::ZERO, 0.25), (Vec3::Z * 0.45, 0.33), (Vec3::Z * 0.9, 0.25)], vec3(0.42, 0.28, 0.16), Material::Wood);
    b
}

/// Three of them into the world.
fn yard(world: &mut Batch) {
    let barrel = barrel();
    for (x, turn) in [(60.0, 0.0), (60.8, 1.0), (61.4, 2.2)] {
        world.put(&barrel, Affine3A::from_rotation_translation(Quat::from_rotation_z(turn), vec3(x, 64.0, 0.0)));
    }
}
```

A thing that is to be picked up lies in `layers.still`, goes to `layers.actors` in the hand, and is the same `Batch` in both.
Set `Batch::fine` for small things of the world, so that they are written with small characters.

## Gotchas

- **A sword points at the ground or sideways** → model it pointing up (+z) with the grip at the origin.
- **Characters crawl over a held thing** → it was drawn outside `Batch::figure`.
- **A figure is a blob** → colours of neighbouring parts are too alike: part them in brightness, not hue.
- **Thin parts vanish** → under about 0.03 units nothing is seen at zoom 1: make them thicker than life.
- **Clothes poke through** → the same `Garment` twice, or a rigid part hung on a bone that bends: use a garment.

## Version notes

Last verified 2026-12-31, glyphlight 0.8.0. From C: `gly_human_*`, `gly_pose_hand`, `gly_batch_put`, `gly_batch_figure`.
