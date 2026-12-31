//! People built in code: any height from a small child to a grown man, dressed in layers, with a skeleton down to the
//! fingers, joints that bend only so far, and a library of clips. What comes out is a plain `Rig`.
use super::mesh::{Batch, FINE, Material, Vertex};
use super::rig::{Bind, Clip, Ease, Keys, Limit, Part, Place, Pose, Rig, Track, Transform};
use glam::{Affine3A, Quat, Vec3, vec3};
use std::f32::consts::TAU;

/// Who it is. The height sets the proportions too: below 1.8 the head is larger and the legs shorter, as a child's are.
#[derive(Clone, Debug)]
pub struct Human {
    /// In units, 0.8 to 2.4: a grown man is 1.8, one of fifteen 1.6, a child 1.25, a small one 0.9.
    pub height: f32,
    /// How broad, 1 usual, held within 0.6 and 1.6.
    pub build: f32,
    pub skin: Vec3,
    /// In any order: what lies over what goes by the kind.
    pub wears: Vec<Garment>,
    pub detail: Detail,
}

impl Default for Human {
    fn default() -> Self {
        Self { height: 1.8, build: 1.0, skin: vec3(0.72, 0.5, 0.36), wears: Vec::new(), detail: Detail::Usual }
    }
}

/// How finely one is modelled. All have the same bones, so a pose fits each: draw a crowd or a far view with `Far`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Detail {
    /// With fingers, eyes and a nose: for close-ups. About 4300 triangles.
    Close,
    /// About 1700.
    Usual,
    /// About 750: hardly more than an outline.
    Far,
}

#[derive(Clone, Copy, Debug)]
pub struct Garment {
    pub kind: Wear,
    pub color: Vec3,
    pub material: Material,
}

impl Garment {
    /// One of cloth, or of what it is usually made of.
    pub fn new(kind: Wear, color: Vec3) -> Self {
        let material = match kind {
            Wear::Boots | Wear::Belt => Material::Wood,
            Wear::Armour | Wear::Helmet => Material::Metal,
            _ => Material::Cloth,
        };
        Self { kind, color, material }
    }
}

/// From the skin outward: each lies over all that come before it.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Wear {
    /// Trunks.
    Under,
    Trousers,
    Shorts,
    Shirt,
    Dress,
    Skirt,
    /// Straps over the shoulders.
    Suspenders,
    Boots,
    Gloves,
    Vest,
    Armour,
    /// To the knee, with sleeves.
    Coat,
    /// To the ankle, with sleeves.
    Robe,
    Belt,
    /// Down the back only. One that blows in the wind is a cloth of `physics`.
    Cloak,
    /// With a brim.
    Hat,
    Helmet,
    Hood,
}

/// What a garment covers.
#[derive(Default)]
struct Cut {
    trunk: bool,
    /// The trunk's lowest part too.
    seat: bool,
    /// How far down the arm and the leg, 0 to 1, and how far a skirt hangs.
    arm: f32,
    leg: f32,
    skirt: f32,
    feet: bool,
    hands: bool,
}

impl Wear {
    fn cut(self) -> Cut {
        let none = Cut::default();
        match self {
            Wear::Under => Cut { seat: true, leg: 0.12, ..none },
            Wear::Trousers => Cut { seat: true, leg: 1.0, ..none },
            Wear::Shorts => Cut { seat: true, leg: 0.42, ..none },
            Wear::Shirt => Cut { trunk: true, arm: 1.0, ..none },
            Wear::Dress => Cut { trunk: true, seat: true, arm: 0.35, skirt: 0.8, ..none },
            Wear::Skirt => Cut { seat: true, skirt: 0.7, ..none },
            Wear::Boots => Cut { feet: true, ..none },
            Wear::Gloves => Cut { hands: true, ..none },
            Wear::Vest => Cut { trunk: true, ..none },
            Wear::Armour => Cut { trunk: true, seat: true, arm: 0.2, ..none },
            Wear::Coat => Cut { trunk: true, seat: true, arm: 1.0, skirt: 0.5, ..none },
            Wear::Robe => Cut { trunk: true, seat: true, arm: 1.0, skirt: 0.92, ..none },
            _ => none,
        }
    }
}

/// How a hand is held, see `hand`.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grip {
    Open,
    Relaxed,
    Fist,
    HalfFist,
    /// Round a handle.
    Hold,
    Pinch,
    Point,
    Victory,
    Cup,
    /// Flat, bent back at the wrist.
    Push,
    Reach,
    Claw,
}

/// The left of the figure, which is on +x while it faces -y.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
}

const FINGERS: [&str; 5] = ["thumb", "index", "middle", "ring", "little"];
const SIDES: [(&str, f32); 2] = [("L", 1.0), ("R", -1.0)];

/// Gives a hand of a rig of `Human::rig` one of the usual shapes. Seen only with `Detail::Close`.
pub fn hand(rig: &Rig, pose: &mut Pose, side: Side, grip: Grip) {
    // How far the thumb is swung over the palm and how far it is bent, 0 to 1, how far each finger is curled, 0 to 1,
    // how far they are spread, and how far the wrist is bent back.
    let (thumb, curl, spread, wrist) = match grip {
        Grip::Open => ([0.0, 0.0], [0.0; 4], 0.8, 0.0),
        Grip::Relaxed => ([0.3, 0.2], [0.2, 0.25, 0.3, 0.35], 0.1, 0.0),
        Grip::Fist => ([1.0, 1.0], [1.0; 4], 0.0, 0.0),
        Grip::HalfFist => ([1.0, 0.8], [0.55, 0.6, 0.6, 0.6], 0.0, 0.0),
        Grip::Hold => ([1.0, 0.8], [0.75, 0.8, 0.85, 0.85], 0.0, 0.0),
        Grip::Pinch => ([0.9, 0.1], [0.55, 0.2, 0.2, 0.2], 0.2, 0.0),
        Grip::Point => ([1.0, 1.0], [0.0, 1.0, 1.0, 1.0], 0.0, 0.0),
        Grip::Victory => ([1.0, 1.0], [0.0, 0.0, 1.0, 1.0], 0.9, 0.0),
        Grip::Cup => ([0.6, 0.3], [0.35; 4], 0.0, 0.0),
        Grip::Push => ([0.0, 0.0], [0.0; 4], 0.3, 70.0),
        Grip::Reach => ([0.15, 0.1], [0.05, 0.1, 0.15, 0.2], 0.5, 20.0),
        Grip::Claw => ([0.5, 0.6], [0.5; 4], 1.0, 0.0),
    };
    let (name, x) = SIDES[side as usize];
    let mut turn = |bone: String, by: Quat| {
        if let Some(bone) = rig.bone(&bone).and_then(|b| pose.bones.get_mut(b)) {
            bone.turn = by;
        }
    };
    if wrist > 0.0 {
        turn(format!("hand.{name}"), ry(-wrist * x));
    }
    // The thumb stands out to the front, swings in before the palm, and there bends across it, to the back.
    let [swing, bend] = thumb;
    turn(format!("thumb.1.{name}"), ry(42.0 * swing * x) * rx(mix(-35.0, 5.0, swing)));
    turn(format!("thumb.2.{name}"), rx(45.0 * bend));
    turn(format!("thumb.3.{name}"), rx(45.0 * bend));
    for (i, finger) in FINGERS[1..].iter().enumerate() {
        // The palm looks inward, so fingers curl toward the body, and fan out to the front and back.
        let fan = rx((i as f32 - 1.5) * 9.0 * spread);
        for (joint, most) in [90.0, 105.0, 70.0].into_iter().enumerate() {
            let bend = ry(most * curl[i] * x);
            turn(format!("{finger}.{}.{name}", joint + 1), if joint == 0 { fan * bend } else { bend });
        }
    }
}

fn rx(degrees: f32) -> Quat {
    Quat::from_rotation_x(degrees.to_radians())
}

fn ry(degrees: f32) -> Quat {
    Quat::from_rotation_y(degrees.to_radians())
}

fn rz(degrees: f32) -> Quat {
    Quat::from_rotation_z(degrees.to_radians())
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Lengths and heights at rest, in units.
#[derive(Clone, Copy)]
struct Size {
    all: f32,
    broad: f32,
    head: f32,
    hip: f32,
    shoulder: f32,
    chin: f32,
    ankle: f32,
    /// Of the thigh, and of the shin.
    leg: f32,
    arm: [f32; 2],
    /// From the middle to a shoulder and to a hip.
    aside: [f32; 2],
}

/// A ring of a limb: where, how wide and deep, and the two bones it follows, the second by this share.
type Ring = (Vec3, f32, f32, usize, usize, f32);

/// The solid of a person while it is made.
struct Maker {
    solid: Batch,
    weights: Vec<([u16; 4], [f32; 4])>,
    round: usize,
}

impl Maker {
    /// A tube through rings, closed at both ends, or with `arc` below 1 only that share of it, about its back.
    fn loft(&mut self, rings: &[Ring], arc: f32, (color, material): (Vec3, Material)) {
        let (base, across) = (self.solid.vertices.len(), self.round + 1);
        let Some(last) = rings.len().checked_sub(1).filter(|&n| n > 0) else { return };
        let along = (rings[last].0 - rings[0].0).normalize_or(Vec3::Z);
        // Lying rings for what stands, standing ones for a foot.
        let deep = if along.y.abs() > 0.7 { Vec3::Z } else { Vec3::Y };
        let whole = arc >= 1.0;
        let ends = if whole { vec![0, last] } else { vec![] };
        let row = |this: &mut Self, &(at, rx, ry, a, b, share): &Ring, size: f32, face: Option<Vec3>| {
            for s in 0..across {
                let turn = TAU * (0.25 + arc * (s as f32 / this.round as f32 - 0.5));
                let (sin, cos) = turn.sin_cos();
                let normal = face.unwrap_or_else(|| (Vec3::X * cos / rx + deep * sin / ry).normalize_or(Vec3::Z));
                let pos = at + (Vec3::X * cos * rx + deep * sin * ry) * size;
                this.solid.vertices.push(Vertex { pos, normal, color, material: material as u8 as f32 });
                this.weights.push(([a as u16, b as u16, 0, 0], [1.0 - share, share, 0.0, 0.0]));
            }
        };
        if whole {
            row(self, &rings[0], 0.0, Some(-along));
        }
        rings.iter().for_each(|ring| row(self, ring, 1.0, None));
        if whole {
            row(self, &rings[last], 0.0, Some(along));
        }
        self.solid.stitch(base, rings.len() + ends.len(), across);
    }

    /// A limb whose rings each lie at a share of its length, as the skin or as what covers them.
    fn dressed(&mut self, rings: &[(f32, Ring)], over: impl Fn(f32) -> (f32, Vec3, Material, usize)) {
        let mut from = 0;
        while from + 1 < rings.len() {
            let what = |i: usize| over((rings[i].0 + rings[i + 1].0) / 2.0);
            let (thick, color, material, id) = what(from);
            let to = (from + 1..rings.len() - 1).find(|&i| what(i).3 != id).unwrap_or(rings.len() - 1);
            let run: Vec<Ring> = rings[from..=to]
                .iter()
                .map(|&(_, (at, rx, ry, a, b, share))| (at, rx + thick, ry + thick, a, b, share))
                .collect();
            self.loft(&run, 1.0, (color, material));
            from = to;
        }
    }
}

impl Human {
    fn size(&self) -> Size {
        let all = if self.height.is_finite() { self.height.clamp(0.8, 2.4) } else { 1.8 };
        let broad = if self.build.is_finite() { self.build.clamp(0.6, 1.6) } else { 1.0 };
        let young = ((1.8 - all) / 0.9).clamp(0.0, 1.0);
        let head = all / mix(7.4, 5.0, young);
        let (chin, hip, ankle) = (all - head, all * mix(0.52, 0.46, young), all * 0.042);
        Size {
            all,
            broad,
            head,
            hip,
            shoulder: chin - all * 0.045,
            chin,
            ankle,
            leg: (hip - ankle) / 2.0,
            arm: [all * mix(0.165, 0.15, young), all * mix(0.145, 0.135, young)],
            aside: [all * 0.108 * mix(broad, 1.0, 0.4), all * 0.052 * mix(broad, 1.0, 0.4)],
        }
    }

    /// The radii of the head about the bone `head.middle`, for `Hair::cut` and `Hair::beard`; the face looks along -y.
    pub fn head(&self) -> Vec3 {
        self.size().head * vec3(0.38, 0.44, 0.5)
    }

    /// The speed the clip `walk` is made for, in units a second, and that of `run`: play them faster or slower by how
    /// fast the figure really goes, and its feet stay where they come down.
    pub fn speeds(&self) -> [f32; 2] {
        let leg = self.size().leg * 2.0;
        [WALK, RUN].map(|gait| 2.0 * gait.reach * leg / (gait.down * gait.long))
    }

    /// The skeleton, the body as dressed, and the clips `idle`, `walk`, `run`, `sneak`, `push`, `carry`, `crouch`, `sit`
    /// and `block`, which go round, and `jump`, `pick_up`, `attack`, `hit` and `die`, which do not. Each is shown in 12
    /// poses a second (`Rig::rate`).
    ///
    /// Its bones: `hips`, `spine`, `spine.2`, `chest`, `neck`, `head`; for `.L` and `.R` `clavicle`, `upper_arm`,
    /// `lower_arm`, `hand`, `thigh`, `shin`, `foot`, and for `thumb` to `little` such as `index.1.L` to `index.3.L`.
    /// Things are hung on `head.middle`, `head.top`, `back`, `belt.L`, `belt.R`, `grip.L` and `grip.R`: a
    /// thing that points up as it is modelled points forward out of a hand that hangs.
    pub fn rig(&self) -> Rig {
        let size = self.size();
        let mut rig = skeleton(&size);
        let mut maker = Maker {
            solid: Batch::default(),
            weights: Vec::new(),
            round: if self.detail == Detail::Far { 6 } else { 10 },
        };
        self.body(&rig, &size, &mut maker);
        let rest = rig.rest();
        let joints = (0..rig.bone_count()).map(|b| (b, rig.bone_at(&rest, &Place::default(), b).inverse())).collect();
        rig.skins.push(joints);
        let Maker { solid, weights, .. } = maker;
        debug_assert!(solid.vertices.iter().all(|v| v.material < FINE));
        rig.parts.push(Part {
            bind: Bind::Skin(0),
            vertices: solid.vertices,
            indices: solid.indices,
            shadowless: Vec::new(),
            weights,
        });
        rig.limits = limits(&rig);
        rig.clips = clips(&rig, &size);
        rig.rate = 12.0;
        rig
    }

    fn body(&self, rig: &Rig, size: &Size, out: &mut Maker) {
        let far = self.detail == Detail::Far;
        let h = size.all;
        let bone = |name: &str| rig.bone(name).unwrap_or(0);
        let skin = (0.0, self.skin, Material::Flesh, usize::MAX);
        let mut wears = self.wears.clone();
        wears.sort_by_key(|g| g.kind);
        // The outermost that covers a part, as thick as all that lie under it.
        let over = |covers: &dyn Fn(&Cut) -> bool| {
            let mut on = wears.iter().enumerate().filter(|(_, g)| covers(&g.kind.cut()));
            let under = on.clone().count() as f32;
            on.next_back().map_or(skin, |(i, g)| (h * (0.003 + 0.004 * under), g.color, g.material, i))
        };
        let thin = |rings: Vec<(f32, Ring)>| -> Vec<(f32, Ring)> {
            let last = rings.len() - 1;
            rings.into_iter().enumerate().filter(|(i, _)| !far || i % 2 == 0 || *i == last).map(|(_, r)| r).collect()
        };

        // The trunk.
        let spine = ["hips", "spine", "spine.2", "chest"].map(bone);
        let long = size.shoulder - size.hip;
        let shape = [
            (-0.14, 0.055, 0.05),
            (0.0, 0.09, 0.062),
            (0.12, 0.086, 0.06),
            (0.3, 0.076, 0.054),
            (0.5, 0.08, 0.056),
            (0.7, 0.092, 0.063),
            (0.88, 0.098, 0.062),
            (1.0, 0.072, 0.05),
            (1.08, 0.034, 0.034),
        ];
        let trunk = shape.map(|(t, x, y)| {
            let along = (t * 4.0f32).clamp(0.0, 3.0);
            let (a, b) = (along as usize, (along as usize + 1).min(3));
            let at = vec3(0.0, 0.0, size.hip + long * t);
            (t, (at, x * h * size.broad, y * h * size.broad, spine[a], spine[b], smooth(along.fract())))
        });
        out.dressed(&thin(trunk.to_vec()), |t| if t < 0.1 { over(&|c| c.seat) } else { over(&|c| c.trunk) });

        // The head on its neck.
        let (neck, head) = (bone("neck"), bone("head"));
        let up = |t: f32| vec3(0.0, -0.006 * h * t, size.chin + size.head * t);
        let r = size.head;
        out.loft(
            &[
                (vec3(0.0, 0.0, size.shoulder), 0.032 * h, 0.034 * h, bone("chest"), neck, 0.5),
                (up(-0.05), 0.029 * h, 0.031 * h, neck, head, 0.5),
                (up(0.12), 0.027 * h, 0.03 * h, head, head, 0.0),
            ],
            1.0,
            (self.skin, Material::Flesh),
        );
        let skull = [
            (0.0, 0.17, 0.2),
            (0.1, 0.27, 0.32),
            (0.3, 0.34, 0.41),
            (0.55, 0.37, 0.43),
            (0.8, 0.31, 0.37),
            (0.95, 0.16, 0.19),
        ];
        let skull = skull.map(|(t, x, y)| (t, (up(t), x * r, y * r, head, head, 0.0)));
        out.dressed(&thin(skull.to_vec()), |_| skin);
        if self.detail == Detail::Close {
            let nose = |t: f32, y: f32, w: f32| (up(t) - Vec3::Y * y * r, w * r, w * r, head, head, 0.0);
            out.loft(
                &[nose(0.52, 0.41, 0.02), nose(0.4, 0.45, 0.045), nose(0.35, 0.42, 0.04)],
                1.0,
                (self.skin, Material::Flesh),
            );
            for x in [-0.14, 0.14] {
                let eye = |t: f32| (up(t) + vec3(x, -0.385, 0.0) * r, 0.045 * r, 0.03 * r, head, head, 0.0);
                out.loft(&[eye(0.47), eye(0.53)], 1.0, (Vec3::splat(0.03), Material::Flesh));
            }
        }

        for (side, x) in SIDES {
            let of = |name: &str| bone(&format!("{name}.{side}"));
            let (upper, lower, hand) = (of("upper_arm"), of("lower_arm"), of("hand"));
            let shoulder = vec3(size.aside[0] * x, 0.0, size.shoulder);
            let whole = size.arm[0] + size.arm[1];
            let bend = size.arm[0] / whole;
            let arm = [
                (-0.04, 0.022, of("clavicle"), upper, 0.4),
                (0.02, 0.034, of("clavicle"), upper, 0.7),
                (0.15, 0.033, upper, upper, 0.0),
                (0.35, 0.028, upper, upper, 0.0),
                (bend - 0.06, 0.025, upper, lower, 0.2),
                (bend, 0.025, upper, lower, 0.5),
                (bend + 0.06, 0.026, upper, lower, 0.8),
                (0.75, 0.024, lower, lower, 0.0),
                (0.98, 0.018, lower, hand, 0.3),
            ];
            let wide = h * mix(size.broad, 1.0, 0.4);
            let arm =
                arm.map(|(t, r, a, b, share)| (t, (shoulder - Vec3::Z * whole * t, r * wide, r * wide, a, b, share)));
            out.dressed(&thin(arm.to_vec()), |t| over(&|c| c.arm > 0.0 && c.arm >= t));

            let wrist = shoulder - Vec3::Z * whole;
            let glove = over(&|c| c.hands);
            let palm = |t: f32, x: f32, y: f32| (t, (wrist - Vec3::Z * t * h, x * h, y * h, hand, hand, 0.0));
            if self.detail == Detail::Close {
                out.dressed(&[palm(-0.005, 0.013, 0.016), palm(0.02, 0.013, 0.024), palm(0.05, 0.011, 0.025)], |_| {
                    glove
                });
                for finger in FINGERS {
                    for joint in 1..=3 {
                        let own = of(&format!("{finger}.{joint}"));
                        let at = Vec3::from(rig.bone_at(&rig.rest(), &Place::default(), own).translation);
                        let (long, thick) = (finger_long(finger, joint) * h, h * (0.0072 - 0.0008 * joint as f32));
                        let ring = |t: f32, r: f32| (t, (at - Vec3::Z * long * t, r * thick, r * thick, own, own, 0.0));
                        out.dressed(&[ring(-0.1, 0.8), ring(0.5, 1.0), ring(1.05, 0.75)], |_| glove);
                    }
                }
            } else {
                let mitten = [
                    palm(-0.005, 0.014, 0.016),
                    palm(0.03, 0.015, 0.024),
                    palm(0.07, 0.013, 0.021),
                    palm(0.1, 0.008, 0.012),
                ];
                out.dressed(&mitten, |_| glove);
            }

            let (thigh, shin, foot) = (of("thigh"), of("shin"), of("foot"));
            let hip = vec3(size.aside[1] * x, 0.0, size.hip);
            let leg = [
                (0.0, 0.05, spine[0], thigh, 0.3),
                (0.08, 0.05, spine[0], thigh, 0.7),
                (0.2, 0.046, thigh, thigh, 0.0),
                (0.35, 0.039, thigh, thigh, 0.0),
                (0.45, 0.034, thigh, shin, 0.2),
                (0.5, 0.033, thigh, shin, 0.5),
                (0.55, 0.032, thigh, shin, 0.8),
                (0.68, 0.034, shin, shin, 0.0),
                (0.85, 0.025, shin, shin, 0.0),
                (1.0, 0.023, shin, foot, 0.4),
            ];
            let leg = leg
                .map(|(t, r, a, b, share)| (t, (hip - Vec3::Z * size.leg * 2.0 * t, r * wide, r * wide, a, b, share)));
            // What a skirt hides would only poke through it.
            let shown = if wears.iter().any(|g| g.kind.cut().skirt > 0.4) { 0.3 } else { 0.0 };
            let leg: Vec<_> = leg.into_iter().filter(|(t, _)| *t >= shown).collect();
            let boot = over(&|c| c.feet);
            out.dressed(&thin(leg), |t| {
                if t > 0.75 && boot.3 != usize::MAX { boot } else { over(&|c| c.leg > 0.0 && c.leg >= t) }
            });
            let sole = |y: f32, w: f32, z: f32| (0.0, (vec3(hip.x, y * h, z * h), w * h, z * h, foot, foot, 0.0));
            let sole = [
                sole(0.035, 0.015, 0.014),
                sole(0.02, 0.026, 0.024),
                sole(-0.03, 0.028, 0.022),
                sole(-0.08, 0.03, 0.017),
                sole(-0.105, 0.018, 0.011),
            ];
            out.dressed(&sole, |_| boot);
        }
        self.hanging(rig, size, out, &wears);
    }

    /// Skirts, straps, cloaks and hats.
    fn hanging(&self, rig: &Rig, size: &Size, out: &mut Maker, wears: &[Garment]) {
        let h = size.all;
        let bone = |name: &str| rig.bone(name).unwrap_or(0);
        let (hips, chest, head) = (bone("hips"), bone("chest"), bone("head"));
        let r = size.head;
        for (i, g) in wears.iter().enumerate() {
            let paint = (g.color, g.material);
            let out_by = h * (0.006 + 0.004 * i as f32);
            let hangs = g.kind.cut().skirt;
            if hangs > 0.0 {
                self.skirt(rig, size, out, (hangs, out_by), paint);
            }
            // About the trunk at a height, 0 the hips and 1 the shoulders.
            let round = |t: f32, x: f32, y: f32, on: usize| {
                let at = vec3(0.0, 0.0, mix(size.hip, size.shoulder, t));
                (at, x * h * size.broad + out_by, y * h * size.broad + out_by, on, on, 0.0)
            };
            let on_head =
                |t: f32, x: f32, y: f32| (vec3(0.0, -0.004 * h, size.chin + r * t), x * r, y * r, head, head, 0.0);
            match g.kind {
                Wear::Belt => {
                    out.loft(&[round(0.07, 0.09, 0.063, hips), round(0.16, 0.087, 0.061, hips)], 1.0, paint);
                }
                Wear::Suspenders => {
                    for x in [-0.045, 0.045] {
                        let strap = |t: f32, y: f32, on: usize| {
                            let at = vec3(x * h, y * h * size.broad, mix(size.hip, size.shoulder, t));
                            (at, 0.009 * h, 0.006 * h, on, on, 0.0)
                        };
                        for y in [-1.0, 1.0] {
                            let ends = [strap(0.1, 0.062 * y, hips), strap(0.5, 0.06 * y, bone("spine.2"))];
                            out.loft(
                                &[ends[0], ends[1], strap(0.88, 0.064 * y, chest), strap(1.04, 0.02 * y, chest)],
                                1.0,
                                paint,
                            );
                        }
                    }
                }
                Wear::Cloak => {
                    let leg = |t: f32, x: f32, y: f32| {
                        let at = vec3(0.0, 0.0, mix(size.shoulder, size.ankle * 3.0, t));
                        let on = if t < 0.4 { chest } else { hips };
                        (at, x * h * size.broad + out_by, y * h * size.broad + out_by, chest, on, t.clamp(0.0, 1.0))
                    };
                    let folds = [
                        leg(-0.02, 0.06, 0.05),
                        leg(0.05, 0.125, 0.075),
                        leg(0.4, 0.135, 0.09),
                        leg(0.75, 0.15, 0.12),
                        leg(1.0, 0.16, 0.145),
                    ];
                    out.loft(&folds, 0.6, paint);
                }
                Wear::Hat => {
                    out.loft(&[on_head(0.7, 0.78, 0.84), on_head(0.75, 0.74, 0.8)], 1.0, paint);
                    out.loft(
                        &[on_head(0.72, 0.42, 0.48), on_head(0.95, 0.38, 0.44), on_head(1.12, 0.3, 0.35)],
                        1.0,
                        paint,
                    );
                }
                Wear::Helmet => {
                    let dome = [
                        on_head(0.55, 0.45, 0.51),
                        on_head(0.8, 0.41, 0.47),
                        on_head(1.0, 0.27, 0.31),
                        on_head(1.08, 0.08, 0.1),
                    ];
                    out.loft(&dome, 1.0, paint);
                }
                Wear::Hood => {
                    let dome = [
                        on_head(-0.15, 0.4, 0.42),
                        on_head(0.3, 0.44, 0.52),
                        on_head(0.7, 0.44, 0.52),
                        on_head(1.0, 0.27, 0.34),
                        on_head(1.1, 0.05, 0.07),
                    ];
                    out.loft(&dome, 0.72, paint);
                }
                _ => {}
            }
        }
    }

    /// Hangs from the hips, each side of it carried along by the thigh there, so that no step comes through.
    fn skirt(&self, rig: &Rig, size: &Size, out: &mut Maker, (long, out_by): (f32, f32), paint: (Vec3, Material)) {
        let h = size.all;
        let hips = rig.bone("hips").unwrap_or(0);
        let thighs = ["thigh.L", "thigh.R"].map(|name| rig.bone(name).unwrap_or(0));
        let shins = ["shin.L", "shin.R"].map(|name| rig.bone(name).unwrap_or(0));
        let rows = if self.detail == Detail::Far { 3 } else { 6 };
        let rings: Vec<Ring> = (0..=rows)
            .map(|i| {
                let t = i as f32 / rows as f32 * long;
                let at = vec3(0.0, 0.0, mix(size.hip * 1.03, size.ankle, t));
                let wide = |waist: f32| (waist + 0.055 * t) * h * size.broad + out_by;
                (at, wide(0.092), wide(0.066), hips, hips, 0.0)
            })
            .collect();
        let first = out.weights.len();
        out.loft(&rings, 1.0, paint);
        for (v, w) in out.solid.vertices[first..].iter().zip(&mut out.weights[first..]) {
            let down = ((size.hip - v.pos.z) / (size.leg * 2.0)).clamp(0.0, 1.0);
            let left = smooth(v.pos.x / (0.12 * h) + 0.5);
            let (follow, knee) = (smooth(down * 3.0), 0.6 * smooth((down - 0.45) * 2.5));
            // Four bones at most: below the knee the hips have no more say.
            *w = if down > 0.45 {
                let [thigh, shin] = [1.0 - knee, knee];
                let bones = [thighs[0], thighs[1], shins[0], shins[1]].map(|b| b as u16);
                (bones, [thigh * left, thigh * (1.0 - left), shin * left, shin * (1.0 - left)])
            } else {
                let bones = [hips, thighs[0], thighs[1], hips].map(|b| b as u16);
                (bones, [1.0 - follow, follow * left, follow * (1.0 - left), 0.0])
            };
        }
    }
}

/// How long a piece of a finger is, as a share of the height.
fn finger_long(finger: &str, joint: usize) -> f32 {
    let whole = match finger {
        "thumb" => 0.05,
        "index" => 0.045,
        "middle" => 0.05,
        "ring" => 0.046,
        _ => 0.036,
    };
    whole * [0.45, 0.31, 0.24][joint - 1]
}

fn skeleton(size: &Size) -> Rig {
    let mut rig = Rig::default();
    let h = size.all;
    let mut add = |name: &str, parent: Option<usize>, at: Vec3| rig.add_bone(name, parent, Transform::at(at));
    let mut grips = Vec::new();
    let rise = (size.shoulder - size.hip) / 4.0;
    let hips = add("hips", None, vec3(0.0, 0.0, size.hip));
    let spine = add("spine", Some(hips), Vec3::Z * rise);
    let middle = add("spine.2", Some(spine), Vec3::Z * rise);
    let chest = add("chest", Some(middle), Vec3::Z * rise);
    let neck = add("neck", Some(chest), Vec3::Z * rise);
    let head = add("head", Some(neck), Vec3::Z * (size.chin - size.shoulder));
    add("head.middle", Some(head), vec3(0.0, -0.004 * h, size.head * 0.5));
    add("head.top", Some(head), Vec3::Z * size.head);
    add("back", Some(chest), vec3(0.0, 0.075 * h * size.broad, 0.02 * h));
    for (side, x) in SIDES {
        let mut of = |name: &str, parent: usize, at: Vec3| add(&format!("{name}.{side}"), Some(parent), at);
        of("belt", hips, vec3(0.1 * h * x * size.broad, 0.0, 0.03 * h));
        let clavicle = of("clavicle", chest, vec3(0.02 * h * x, 0.0, rise));
        let upper = of("upper_arm", clavicle, vec3(size.aside[0] * x - 0.02 * h * x, 0.0, 0.0));
        let lower = of("lower_arm", upper, Vec3::NEG_Z * size.arm[0]);
        let hand = of("hand", lower, Vec3::NEG_Z * size.arm[1]);
        for (i, finger) in FINGERS.into_iter().enumerate() {
            let at =
                if i == 0 { vec3(-0.004 * x, -0.018, -0.016) } else { vec3(0.0, (i as f32 - 2.5) * 0.0125, -0.053) };
            let mut last = of(&format!("{finger}.1"), hand, at * h);
            for joint in 2..=3 {
                let long = finger_long(finger, joint - 1) * h;
                last = of(&format!("{finger}.{joint}"), last, Vec3::NEG_Z * long);
            }
        }
        grips.push((side, hand, vec3(-0.012 * h * x, 0.0, -0.055 * h)));
        let thigh = of("thigh", hips, vec3(size.aside[1] * x, 0.0, 0.0));
        let shin = of("shin", thigh, Vec3::NEG_Z * size.leg);
        of("foot", shin, Vec3::NEG_Z * size.leg);
    }
    for (side, hand, at) in grips {
        // What a fist holds stands straight out of it, forward when the arm hangs.
        rig.add_bone(&format!("grip.{side}"), Some(hand), Transform { turn: rx(90.0), ..Transform::at(at) });
    }
    rig
}

/// How far a grown man's joints turn, in degrees. Forward is -y, so a bend forward is below 0 about x.
fn limits(rig: &Rig) -> Vec<Limit> {
    let mut all = Vec::new();
    let mut put = |name: String, low: Vec3, high: Vec3| {
        if let Some(bone) = rig.bone(&name) {
            let rad = |v: Vec3| v * std::f32::consts::PI / 180.0;
            all.push(Limit { bone, low: rad(low), high: rad(high) });
        }
    };
    put("neck".into(), vec3(-25.0, -15.0, -40.0), vec3(25.0, 15.0, 40.0));
    put("head".into(), vec3(-20.0, -15.0, -40.0), vec3(20.0, 15.0, 40.0));
    for (side, x) in SIDES {
        // Out to the side is below 0 about y on the left, and above it on the right.
        let mut of = |name: &str, low: Vec3, high: Vec3| {
            let (a, b) = (low * vec3(1.0, x, x), high * vec3(1.0, x, x));
            put(format!("{name}.{side}"), a.min(b), a.max(b));
        };
        of("upper_arm", vec3(-180.0, -120.0, -90.0), vec3(60.0, 40.0, 90.0));
        of("lower_arm", vec3(-150.0, 0.0, -80.0), vec3(0.0, 0.0, 80.0));
        of("hand", vec3(-45.0, -80.0, -10.0), vec3(45.0, 80.0, 10.0));
        of("thigh", vec3(-120.0, -45.0, -45.0), vec3(90.0, 30.0, 45.0));
        of("shin", vec3(0.0, 0.0, 0.0), vec3(150.0, 0.0, 0.0));
        of("foot", vec3(-45.0, -20.0, -20.0), vec3(45.0, 20.0, 20.0));
    }
    all
}

/// One moment of a clip. Turns are in degrees, lengths in legs.
#[derive(Clone, Copy)]
struct Stance {
    /// Where the hips are beside their rest, and how they are turned.
    hips: (Vec3, Vec3),
    /// Shared out over the bones of the back.
    back: Vec3,
    head: Vec3,
    /// For left and right: the shoulder, given as for the left, the elbow and the wrist.
    arms: [(Vec3, f32, f32); 2],
    /// Where each ankle is beside its rest, and how far the toes point up. None leaves the leg to `legs`.
    feet: Option<[(Vec3, f32); 2]>,
    /// The turns of hip and knee where there are no `feet`.
    legs: [(f32, f32); 2],
}

/// At ease.
const STAND: Stance = Stance {
    hips: (Vec3::ZERO, Vec3::ZERO),
    back: Vec3::ZERO,
    head: Vec3::ZERO,
    arms: [(vec3(0.0, -8.0, 0.0), 12.0, 0.0); 2],
    feet: Some([(Vec3::ZERO, 0.0); 2]),
    legs: [(0.0, 0.0); 2],
};

fn turned(v: Vec3) -> Quat {
    rz(v.z) * ry(v.y) * rx(v.x)
}

fn pose(rig: &Rig, size: &Size, s: &Stance) -> Pose {
    let mut pose = rig.rest();
    let place = Place::default();
    let leg = size.leg * 2.0;
    let bone = |name: &str| rig.bone(name).unwrap_or(0);
    pose.bones[0].pos += s.hips.0 * leg;
    pose.bones[0].turn = turned(s.hips.1);
    for name in ["spine", "spine.2", "chest"] {
        pose.bones[bone(name)].turn = turned(s.back / 3.0);
    }
    for name in ["neck", "head"] {
        pose.bones[bone(name)].turn = turned(s.head / 2.0);
    }
    for (i, (side, x)) in SIDES.into_iter().enumerate() {
        let of = |name: &str| bone(&format!("{name}.{side}"));
        let (shoulder, elbow, wrist) = s.arms[i];
        pose.bones[of("upper_arm")].turn = turned(shoulder * vec3(1.0, x, x));
        pose.bones[of("lower_arm")].turn = rx(-elbow);
        pose.bones[of("hand")].turn = rx(wrist);
        let (thigh, shin, foot) = (of("thigh"), of("shin"), of("foot"));
        pose.bones[thigh].turn = rx(-s.legs[i].0);
        pose.bones[shin].turn = rx(s.legs[i].1);
        if let Some(feet) = s.feet {
            let (off, toes) = feet[i];
            let target = vec3(size.aside[1] * x, 0.0, size.ankle) + off * leg;
            let carried = Quat::from_affine3a(&Affine3A::from_mat3(rig.bone_at(&pose, &place, shin).matrix3.into()));
            pose.bones[foot].turn = carried.inverse() * rx(-toes);
            rig.reach(&mut pose, &place, foot, target, target + vec3(0.0, -4.0, 1.0) * leg);
        }
    }
    rig.hold(&mut pose);
    pose
}

/// How a figure goes: seconds a round, the share of it a foot is down, how far before and behind the hips it comes down
/// and how high it is lifted, in legs.
#[derive(Clone, Copy)]
struct Gait {
    long: f32,
    down: f32,
    reach: f32,
    lift: f32,
}

const WALK: Gait = Gait { long: 1.0, down: 0.6, reach: 0.34, lift: 0.1 };
const RUN: Gait = Gait { long: 0.66, down: 0.36, reach: 0.4, lift: 0.34 };
const SNEAK: Gait = Gait { long: 1.6, down: 0.65, reach: 0.3, lift: 0.14 };
const SHOVE: Gait = Gait { long: 1.4, down: 0.65, reach: 0.26, lift: 0.07 };

impl Gait {
    /// `t` of a round, the left heel striking at 0.
    fn at(self, t: f32) -> Stance {
        let foot = |p: f32| {
            let p = p.rem_euclid(1.0);
            if p < self.down {
                let s = p / self.down;
                let toes = 18.0 * (1.0 - smooth(s / 0.2)) - 32.0 * smooth((s - 0.6) / 0.4);
                // A heel that is up lifts the ankle.
                (vec3(0.0, mix(-self.reach, self.reach, s), 0.07 * (-toes / 32.0).max(0.0)), toes)
            } else {
                let s = (p - self.down) / (1.0 - self.down);
                let up = self.lift * (s * std::f32::consts::PI).sin() + 0.07 * (1.0 - s);
                (vec3(0.0, mix(self.reach, -self.reach, smooth(s)), up), mix(-32.0, 18.0, smooth(s * 1.3)))
            }
        };
        let (wave, twice) = ((t * TAU).cos(), (t * TAU * 2.0).cos());
        let arm = |swing: f32| (vec3(20.0 * swing, -7.0, 0.0), 14.0 + 14.0 * (-swing).max(0.0), 0.0);
        Stance {
            hips: (vec3(0.0, 0.0, -0.035 - 0.015 * twice), vec3(0.0, 0.0, -6.0 * wave)),
            back: vec3(-4.0, 0.0, 11.0 * wave),
            head: vec3(2.0, 0.0, -5.0 * wave),
            arms: [arm(wave), arm(-wave)],
            feet: Some([foot(t), foot(t + 0.5)]),
            ..STAND
        }
    }
}

/// `keys` stances over `long` seconds, evenly, the last at 1.
fn clip(rig: &Rig, size: &Size, name: &str, (long, keys): (f32, usize), at: impl Fn(f32) -> Stance) -> Clip {
    let times: Vec<f32> = (0..=keys).map(|i| i as f32 / keys as f32 * long).collect();
    let poses: Vec<Pose> = (0..=keys).map(|i| pose(rig, size, &at(i as f32 / keys as f32))).collect();
    let rest = rig.rest();
    let mut tracks = Vec::new();
    for bone in 0..rig.bone_count() {
        // What never leaves its rest needs no track.
        if poses.iter().any(|p| p.bones[bone].turn.dot(rest.bones[bone].turn).abs() < 0.999_999) {
            let keys = Keys::Turn(poses.iter().map(|p| p.bones[bone].turn).collect());
            tracks.push(Track { bone, times: times.clone(), keys, ease: Ease::Linear });
        }
    }
    let keys = Keys::Pos(poses.iter().map(|p| p.bones[0].pos).collect());
    tracks.push(Track { bone: 0, times, keys, ease: Ease::Linear });
    Clip { name: name.into(), tracks }
}

/// Between stances given at rising times from 0 to 1.
fn between(keys: &[(f32, Stance)], t: f32) -> Stance {
    let after = keys.iter().position(|(at, _)| *at >= t).unwrap_or(keys.len() - 1).max(1);
    let ((from, a), (to, b)) = (keys[after - 1], keys[after]);
    let s = smooth((t - from) / (to - from));
    let arm = |i: usize| {
        let (p, q) = (a.arms[i], b.arms[i]);
        (p.0.lerp(q.0, s), mix(p.1, q.1, s), mix(p.2, q.2, s))
    };
    let legs = |i: usize| (mix(a.legs[i].0, b.legs[i].0, s), mix(a.legs[i].1, b.legs[i].1, s));
    let foot = |p: (Vec3, f32), q: (Vec3, f32)| (p.0.lerp(q.0, s), mix(p.1, q.1, s));
    Stance {
        hips: (a.hips.0.lerp(b.hips.0, s), a.hips.1.lerp(b.hips.1, s)),
        back: a.back.lerp(b.back, s),
        head: a.head.lerp(b.head, s),
        arms: [arm(0), arm(1)],
        feet: a.feet.zip(b.feet).map(|(p, q)| [foot(p[0], q[0]), foot(p[1], q[1])]),
        legs: [legs(0), legs(1)],
    }
}

fn clips(rig: &Rig, size: &Size) -> Vec<Clip> {
    let make = |name: &str, time: (f32, usize), at: &dyn Fn(f32) -> Stance| clip(rig, size, name, time, at);
    // Breath, as a wave that comes round.
    let breath = |t: f32| (t * TAU).sin();
    let apart = |x: f32, y: f32| Some([(vec3(x, -y, 0.0), 0.0), (vec3(-x, y, 0.0), 0.0)]);
    let crouched = Stance {
        hips: (vec3(0.0, 0.06, -0.45), vec3(18.0, 0.0, 0.0)),
        back: vec3(22.0, 0.0, 0.0),
        head: vec3(-22.0, 0.0, 0.0),
        arms: [(vec3(-38.0, -10.0, 0.0), 55.0, 0.0); 2],
        feet: apart(0.07, 0.16),
        ..STAND
    };
    let guard = Stance {
        hips: (vec3(0.0, 0.0, -0.1), vec3(0.0, 0.0, 12.0)),
        back: vec3(8.0, 0.0, 10.0),
        arms: [(vec3(-42.0, 0.0, 30.0), 75.0, 0.0), (vec3(-30.0, -12.0, 0.0), 80.0, 0.0)],
        feet: apart(0.08, 0.2),
        ..STAND
    };
    let breathing = |s: Stance, t: f32| Stance {
        hips: (s.hips.0 - Vec3::Z * 0.004 * (1.0 + breath(t)), s.hips.1),
        back: s.back - Vec3::X * 1.5 * breath(t),
        ..s
    };
    let fallen = Stance {
        hips: (vec3(0.0, 0.5, -0.87), vec3(-88.0, 0.0, 6.0)),
        back: vec3(4.0, 0.0, 0.0),
        head: vec3(0.0, 0.0, 30.0),
        arms: [(vec3(0.0, -60.0, 0.0), 20.0, 0.0), (vec3(-10.0, -35.0, 0.0), 45.0, 0.0)],
        feet: None,
        legs: [(8.0, 14.0), (2.0, 4.0)],
    };
    vec![
        make("idle", (4.0, 8), &|t| breathing(STAND, t)),
        make("walk", (WALK.long, 8), &|t| WALK.at(t)),
        make("run", (RUN.long, 8), &|t| {
            let (s, wave, twice) = (RUN.at(t), (t * TAU).cos(), (t * TAU * 2.0 + 0.6).cos());
            let arm = |swing: f32| (vec3(42.0 * swing - 8.0, -10.0, 0.0), 88.0, 0.0);
            Stance {
                hips: (vec3(0.0, 0.0, -0.09 - 0.045 * twice), vec3(8.0, 0.0, -9.0 * wave)),
                back: vec3(10.0, 0.0, 18.0 * wave),
                head: vec3(-12.0, 0.0, -8.0 * wave),
                arms: [arm(wave), arm(-wave)],
                ..s
            }
        }),
        make("sneak", (SNEAK.long, 8), &|t| {
            let s = SNEAK.at(t);
            Stance {
                hips: (s.hips.0 + vec3(0.0, 0.05, -0.24), s.hips.1 + Vec3::X * 14.0),
                arms: crouched.arms,
                back: vec3(18.0, 0.0, s.back.z),
                head: crouched.head,
                ..s
            }
        }),
        make("push", (SHOVE.long, 8), &|t| {
            let s = SHOVE.at(t);
            let arms = [(vec3(-72.0, 2.0, 0.0), 22.0, -60.0); 2];
            Stance {
                hips: (s.hips.0 + vec3(0.0, 0.12, -0.1), vec3(16.0, 0.0, 0.0)),
                back: vec3(12.0, 0.0, 0.0),
                head: vec3(-20.0, 0.0, 0.0),
                arms,
                ..s
            }
        }),
        make("carry", (WALK.long, 8), &|t| {
            let s = WALK.at(t);
            Stance { back: vec3(-6.0, 0.0, 0.0), arms: [(vec3(-28.0, 4.0, 0.0), 72.0, 0.0); 2], ..s }
        }),
        make("crouch", (3.0, 8), &|t| breathing(crouched, t)),
        make("sit", (4.0, 8), &|t| {
            let seat = Stance {
                hips: (vec3(0.0, 0.0, -0.48), Vec3::ZERO),
                arms: [(vec3(-25.0, -4.0, 0.0), 45.0, 0.0); 2],
                feet: Some([(vec3(0.03, -0.44, 0.0), 0.0), (vec3(-0.03, -0.44, 0.0), 0.0)]),
                ..STAND
            };
            breathing(seat, t)
        }),
        make("block", (2.0, 8), &|t| breathing(guard, t)),
        make("jump", (0.9, 12), &|t| {
            let low = Stance { arms: [(vec3(35.0, -12.0, 0.0), 25.0, 0.0); 2], feet: apart(0.02, 0.0), ..crouched };
            let air = Stance {
                arms: [(vec3(-120.0, -20.0, 0.0), 25.0, 0.0); 2],
                feet: None,
                legs: [(35.0, 55.0), (5.0, 30.0)],
                ..STAND
            };
            // Feet and turned legs do not mix, so the air has its own keys.
            if (0.25..0.75).contains(&t) {
                between(
                    &[
                        (0.25, Stance { legs: [(0.0, 0.0); 2], ..air }),
                        (0.5, air),
                        (0.75, Stance { legs: [(15.0, 15.0); 2], ..air }),
                    ],
                    t,
                )
            } else if t < 0.25 {
                between(&[(0.0, STAND), (0.15, low), (0.25, STAND)], t)
            } else {
                between(&[(0.75, STAND), (0.86, low), (1.0, STAND)], t)
            }
        }),
        make("pick_up", (1.2, 12), &|t| {
            let down = Stance {
                hips: (vec3(0.0, 0.12, -0.42), vec3(30.0, 0.0, 0.0)),
                back: vec3(38.0, 0.0, 10.0),
                head: vec3(-10.0, 0.0, 0.0),
                arms: [(vec3(-20.0, -10.0, 0.0), 50.0, 0.0), (vec3(-62.0, 0.0, 0.0), 8.0, 0.0)],
                feet: apart(0.05, 0.12),
                ..STAND
            };
            between(&[(0.0, STAND), (0.42, down), (0.55, down), (1.0, STAND)], t)
        }),
        make("attack", (0.7, 14), &|t| {
            let raised = Stance {
                back: vec3(-8.0, 0.0, -28.0),
                arms: [guard.arms[1], (vec3(-150.0, -18.0, 0.0), 75.0, 0.0)],
                ..guard
            };
            let struck = Stance {
                hips: (vec3(0.0, -0.08, -0.14), vec3(6.0, 0.0, 20.0)),
                back: vec3(24.0, 0.0, 34.0),
                arms: [guard.arms[1], (vec3(-48.0, 12.0, 0.0), 8.0, 0.0)],
                ..guard
            };
            between(&[(0.0, guard), (0.35, raised), (0.52, struck), (0.68, struck), (1.0, guard)], t)
        }),
        make("hit", (0.4, 8), &|t| {
            let back = Stance {
                hips: (vec3(0.0, 0.08, -0.06), vec3(-8.0, 0.0, -10.0)),
                back: vec3(-24.0, 0.0, -14.0),
                head: vec3(-18.0, 0.0, 10.0),
                arms: [(vec3(-30.0, -32.0, 0.0), 50.0, 0.0), (vec3(-15.0, -40.0, 0.0), 40.0, 0.0)],
                feet: apart(0.04, 0.12),
                ..STAND
            };
            between(&[(0.0, STAND), (0.3, back), (1.0, STAND)], t)
        }),
        make("die", (1.2, 14), &|t| {
            let sinks = Stance {
                hips: (vec3(0.0, 0.2, -0.38), vec3(-22.0, 0.0, 0.0)),
                legs: [(65.0, 95.0), (50.0, 80.0)],
                feet: None,
                ..STAND
            };
            let upright = Stance { feet: None, ..STAND };
            between(&[(0.0, upright), (0.4, sinks), (0.8, fallen), (1.0, fallen)], t)
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dressed(height: f32, detail: Detail) -> Human {
        let wears = [Wear::Coat, Wear::Trousers, Wear::Shirt, Wear::Boots, Wear::Hat, Wear::Belt, Wear::Cloak]
            .map(|kind| Garment::new(kind, Vec3::splat(0.4)));
        Human { height, detail, wears: wears.to_vec(), ..Default::default() }
    }

    #[test]
    fn people_of_every_age_stand_on_the_ground_as_tall_as_asked_and_share_their_poses() {
        for height in [0.9, 1.25, 1.6, 1.8, 2.2] {
            let mut counts = Vec::new();
            for detail in [Detail::Close, Detail::Usual, Detail::Far] {
                let bare = Human { height, detail, ..Default::default() }.rig();
                let mut out = Batch::default();
                bare.draw(&bare.rest(), &Place::default(), &mut out);
                let (low, high) =
                    out.vertices.iter().fold((9.0f32, 0.0f32), |(l, h), v| (l.min(v.pos.z), h.max(v.pos.z)));
                assert!(
                    low.abs() < 0.02 && (high - height).abs() < 0.04 * height,
                    "{height} {detail:?}: {low} to {high}"
                );
                assert!(out.vertices.iter().all(|v| v.pos.is_finite() && (v.normal.length() - 1.0).abs() < 1e-3));
                assert_eq!(bare.bone_count(), dressed(1.8, Detail::Usual).rig().bone_count());
                counts.push(out.indices.len() / 3);
            }
            assert!(counts[0] < 5000 && counts[1] < 2000 && counts[2] < 800, "{counts:?}");
        }
        let child = Human { height: 0.9, ..Default::default() };
        assert!(child.head().z / 0.9 > Human::default().head().z / 1.8 * 1.3, "a child's head is large for its body");
    }

    #[test]
    fn clips_keep_within_the_joints_limits_and_the_feet_out_of_the_ground() {
        let human = dressed(1.8, Detail::Usual);
        let rig = human.rig();
        for (i, clip) in rig.clips.iter().enumerate() {
            for step in 0..24 {
                let pose = rig.sample(i, step as f32 / 24.0 * rig.duration(i), false);
                let mut held = pose.clone();
                rig.hold(&mut held);
                for (b, (own, within)) in pose.bones.iter().zip(&held.bones).enumerate() {
                    let past = own.turn.angle_between(within.turn).to_degrees();
                    assert!(past < 1.0, "{} at {step}: bone {b} is {past} past its limit", clip.name);
                }
                for side in ["L", "R"] {
                    let foot = rig.bone_at(&pose, &Place::default(), rig.bone(&format!("foot.{side}")).unwrap());
                    assert!(foot.translation.z > -0.02, "{} at {step}: {}", clip.name, foot.translation.z);
                }
            }
        }
        for name in ["idle", "walk", "run", "sneak", "push", "carry", "crouch", "sit", "block"] {
            let clip = rig.clip(name).unwrap();
            let (a, b) = (rig.sample(clip, 0.0, false), rig.sample(clip, 99.0, false));
            assert!(
                a.bones.iter().zip(&b.bones).all(|(a, b)| a.turn.angle_between(b.turn) < 1e-2),
                "{name} comes round"
            );
        }
    }

    #[test]
    fn a_foot_that_is_down_goes_back_as_fast_as_the_walk_goes_on() {
        let human = Human::default();
        let mut rig = human.rig();
        rig.rate = 0.0;
        let (walk, foot) = (rig.clip("walk").unwrap(), rig.bone("foot.L").unwrap());
        let at = |t: f32| rig.bone_at(&rig.sample(walk, t, true), &Place::default(), foot).translation.y;
        let speed = (at(0.375) - at(0.125)) / 0.25;
        assert!((speed - human.speeds()[0]).abs() < 0.06 * speed, "{speed} but {}", human.speeds()[0]);
    }

    #[test]
    fn a_fist_brings_the_finger_tips_to_the_palm() {
        let rig = Human { detail: Detail::Close, ..Default::default() }.rig();
        for (side, name) in [(Side::Left, "L"), (Side::Right, "R")] {
            let tip = |grip| {
                let mut pose = rig.rest();
                hand(&rig, &mut pose, side, grip);
                let at = |bone: String| rig.bone_at(&pose, &Place::default(), rig.bone(&bone).unwrap()).translation;
                at(format!("middle.3.{name}")).distance(at(format!("hand.{name}")))
            };
            assert!(tip(Grip::Fist) < tip(Grip::HalfFist) && tip(Grip::HalfFist) < tip(Grip::Open));
        }
    }

    #[test]
    fn a_thumb_folds_over_the_palm_and_meets_the_index() {
        let rig = Human { detail: Detail::Close, ..Default::default() }.rig();
        for (side, (name, x)) in [Side::Left, Side::Right].into_iter().zip(SIDES) {
            // From the hand, in its own directions, as a share of the height.
            let place = |grip, finger: &str, joint: usize, along: f32| {
                let mut pose = rig.rest();
                hand(&rig, &mut pose, side, grip);
                let at =
                    |bone: &str| rig.bone_at(&pose, &Place::default(), rig.bone(&format!("{bone}.{name}")).unwrap());
                let end = Vec3::NEG_Z * finger_long(finger, joint) * along * Human::default().height;
                let end = at(&format!("{finger}.{joint}")).transform_point3(end);
                at("hand").inverse().transform_point3(end) / Human::default().height
            };
            let tip = |grip, finger| place(grip, finger, 3, 1.0);
            let far = |grip| tip(grip, "thumb").distance(place(grip, "middle", 1, 0.0));
            for grip in [Grip::Fist, Grip::Point] {
                assert!(far(grip) < far(Grip::Open), "{side:?} {grip:?}");
                assert!(tip(grip, "thumb").x * x < -0.02, "{side:?} {grip:?} {}", tip(grip, "thumb"));
            }
            let gap = tip(Grip::Pinch, "thumb").distance(tip(Grip::Pinch, "index"));
            assert!(gap < 0.013, "{side:?} {gap}");
        }
    }
}
