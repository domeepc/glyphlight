//! Animals on four legs from one skeleton and a few numbers, and monsters. Copy this file into a game and change it.
use glyphlight::glam::{Quat, Vec3, vec3};
use glyphlight::human::{Detail, Garment, Human, Wear};
use glyphlight::mesh::Batch;
use glyphlight::mesh::Material::{Bone, Cloth, Flesh, Glow};
use glyphlight::rig::{Clip, Ease, Keys, Rig, Track, Transform};
use std::f32::consts::TAU;

/// An animal that faces -y as a person does. Lengths in units.
#[derive(Clone, Copy)]
pub struct Beast {
    pub name: &'static str,
    /// Of the trunk, and how high its back is.
    pub long: f32,
    pub high: f32,
    /// How thick the trunk is, and the legs.
    pub thick: f32,
    pub legs: f32,
    /// From the shoulders to the head: how far ahead and how far up.
    pub neck: (f32, f32),
    pub head: f32,
    pub snout: f32,
    pub tail: f32,
    /// How long the ears are, and the horns.
    pub ears: f32,
    pub horns: f32,
    pub color: Vec3,
    pub pale: Vec3,
}

const fn beast(
    name: &'static str,
    trunk: [f32; 4],
    neck: (f32, f32),
    head: [f32; 5],
    color: Vec3,
    pale: Vec3,
) -> Beast {
    let [long, high, thick, legs] = trunk;
    let [head, snout, ears, horns, tail] = head;
    Beast { name, long, high, thick, legs, neck, head, snout, tail, ears, horns, color, pale }
}

pub const BEASTS: [Beast; 10] = [
    beast(
        "wolf",
        [0.9, 0.85, 0.17, 0.05],
        (0.22, 0.22),
        [0.13, 0.2, 0.13, 0.0, 0.6],
        vec3(0.34, 0.33, 0.34),
        vec3(0.6, 0.56, 0.5),
    ),
    beast(
        "fox",
        [0.6, 0.5, 0.1, 0.03],
        (0.14, 0.13),
        [0.09, 0.15, 0.12, 0.0, 0.55],
        vec3(0.72, 0.32, 0.1),
        vec3(0.85, 0.8, 0.72),
    ),
    beast(
        "dog",
        [0.7, 0.65, 0.13, 0.042],
        (0.15, 0.22),
        [0.12, 0.14, 0.1, 0.0, 0.35],
        vec3(0.5, 0.34, 0.18),
        vec3(0.72, 0.6, 0.42),
    ),
    beast(
        "cat",
        [0.42, 0.32, 0.075, 0.024],
        (0.08, 0.1),
        [0.075, 0.045, 0.06, 0.0, 0.42],
        vec3(0.24, 0.22, 0.22),
        vec3(0.6, 0.57, 0.54),
    ),
    beast(
        "deer",
        [1.1, 1.25, 0.18, 0.04],
        (0.3, 0.55),
        [0.12, 0.19, 0.15, 0.6, 0.14],
        vec3(0.5, 0.31, 0.16),
        vec3(0.74, 0.62, 0.46),
    ),
    beast(
        "horse",
        [1.45, 1.6, 0.27, 0.065],
        (0.5, 0.6),
        [0.16, 0.36, 0.13, 0.0, 0.85],
        vec3(0.36, 0.2, 0.11),
        vec3(0.16, 0.1, 0.07),
    ),
    beast(
        "cow",
        [1.45, 1.4, 0.34, 0.075],
        (0.4, 0.08),
        [0.19, 0.26, 0.14, 0.2, 0.8],
        vec3(0.44, 0.24, 0.15),
        vec3(0.78, 0.7, 0.62),
    ),
    beast(
        "sheep",
        [0.8, 0.82, 0.27, 0.04],
        (0.26, 0.14),
        [0.12, 0.15, 0.1, 0.0, 0.15],
        vec3(0.76, 0.73, 0.64),
        vec3(0.2, 0.18, 0.17),
    ),
    beast(
        "boar",
        [0.95, 0.8, 0.25, 0.05],
        (0.3, -0.05),
        [0.18, 0.25, 0.1, 0.0, 0.25],
        vec3(0.24, 0.18, 0.14),
        vec3(0.36, 0.26, 0.22),
    ),
    beast(
        "bear",
        [1.35, 1.2, 0.38, 0.12],
        (0.36, 0.08),
        [0.23, 0.2, 0.09, 0.0, 0.08],
        vec3(0.27, 0.17, 0.1),
        vec3(0.42, 0.29, 0.18),
    ),
];

fn part(rig: &mut Rig, bone: usize, make: impl FnOnce(&mut Batch)) {
    let mut b = Batch::default();
    make(&mut b);
    rig.add_part(bone, &b);
}

impl Beast {
    /// Its skeleton and body, and the clips `idle`, `walk` and `run`, which all go round.
    pub fn rig(&self) -> Rig {
        let mut rig = Rig::default();
        let Beast { long, high, thick, color, pale, .. } = *self;
        let trunk = high - thick;
        let body = rig.add_bone("body", None, Transform::at(Vec3::Z * trunk));
        let half = long * 0.5;
        part(&mut rig, body, |b| {
            let ring = |y: f32, z: f32, r: f32| (vec3(0.0, y * half, z * thick), r * thick);
            let rings = [
                ring(1.05, 0.1, 0.55),
                ring(0.8, 0.05, 0.95),
                ring(0.1, -0.05, 0.92),
                ring(-0.6, 0.0, 1.08),
                ring(-1.05, 0.15, 0.7),
            ];
            b.tube(&rings, color, Cloth);
        });
        let neck = rig.add_bone("neck", Some(body), Transform::at(vec3(0.0, -half * 0.85, thick * 0.3)));
        let ahead = vec3(0.0, -self.neck.0, self.neck.1);
        part(&mut rig, neck, |b| {
            b.tube(&[(Vec3::Y * thick * 0.3, thick * 0.75), (ahead, self.head * 0.8)], color, Cloth)
        });
        let head = rig.add_bone("head", Some(neck), Transform::at(ahead));
        part(&mut rig, head, |b| {
            let r = self.head;
            b.blob(Vec3::ZERO, vec3(r * 0.85, r, r * 0.9), 0.0, color, Cloth);
            let nose = vec3(0.0, -r * 0.6 - self.snout, -r * 0.45);
            b.tube(&[(vec3(0.0, -r * 0.4, -r * 0.1), r * 0.65), (nose, r * 0.36)], pale, Cloth);
            b.blob(nose + Vec3::NEG_Y * r * 0.1, Vec3::splat(r * 0.2), 0.0, Vec3::splat(0.04), Flesh);
            for x in [-1.0, 1.0] {
                b.blob(vec3(x * r * 0.5, -r * 0.75, r * 0.3), Vec3::splat(r * 0.14), 0.0, Vec3::splat(0.03), Flesh);
                let ear = vec3(x * r * 0.55, r * 0.2, r * 0.6);
                b.tube(&[(ear, r * 0.3), (ear + vec3(x * 0.35, 0.0, 1.0) * self.ears, r * 0.06)], color, Cloth);
                if self.horns > 0.0 {
                    let root = vec3(x * r * 0.35, 0.0, r * 0.75);
                    let at = |out: f32, back: f32, up: f32| root + vec3(x * out, back, up) * self.horns;
                    b.tube(
                        &[(root, r * 0.16), (at(0.45, 0.2, 0.4), r * 0.13), (at(0.5, 0.1, 1.0), r * 0.04)],
                        pale,
                        Bone,
                    );
                    if self.horns > 0.4 {
                        b.tube(&[(at(0.45, 0.2, 0.4), r * 0.11), (at(0.35, -0.35, 0.65), r * 0.03)], pale, Bone);
                    }
                }
            }
        });
        let tail = rig.add_bone("tail", Some(body), Transform::at(vec3(0.0, half, thick * 0.5)));
        part(&mut rig, tail, |b| {
            let t = self.tail;
            let bushy = self.legs * 1.4;
            b.tube(
                &[
                    (Vec3::ZERO, bushy * 0.7),
                    (vec3(0.0, 0.4, -0.35) * t, bushy),
                    (vec3(0.0, 0.6, -0.9) * t, bushy * 0.3),
                ],
                color,
                Cloth,
            );
        });
        let mut legs = Vec::new();
        for (name, y) in [("front", -0.7), ("back", 0.75)] {
            for (side, x) in [("L", 1.0), ("R", -1.0)] {
                let (long, r) = (trunk * 0.5, self.legs);
                let hip = vec3(x * thick * 0.55, y * half, 0.0);
                let upper = rig.add_bone(&format!("{name}_upper.{side}"), Some(body), Transform::at(hip));
                part(&mut rig, upper, |b| {
                    b.tube(&[(Vec3::Z * thick * 0.2, r * 2.0), (Vec3::NEG_Z * long, r * 1.05)], color, Cloth)
                });
                let lower =
                    rig.add_bone(&format!("{name}_lower.{side}"), Some(upper), Transform::at(Vec3::NEG_Z * long));
                part(&mut rig, lower, |b| {
                    b.tube(&[(Vec3::Z * r * 0.3, r), (Vec3::NEG_Z * (long - r), r * 0.8)], pale, Cloth);
                    b.blob(vec3(0.0, -r * 0.4, r * 0.6 - long), vec3(r, r * 1.4, r * 0.6), 0.0, pale * 0.5, Flesh);
                });
                // A walk sets down back left, front left, back right, front right.
                let at = if name == "back" { 0.0 } else { 0.25 } + if x > 0.0 { 0.0 } else { 0.5 };
                legs.push((upper, lower, at, if name == "back" { 1.0 } else { -1.0 }));
            }
        }
        let turns = |bone: usize, long: f32, at: &dyn Fn(f32) -> Quat| Track {
            bone,
            times: (0..=12).map(|i| i as f32 / 12.0 * long).collect(),
            keys: Keys::Turn((0..=12).map(|i| at(i as f32 / 12.0)).collect()),
            ease: Ease::Linear,
        };
        let wave = |t: f32| (t * TAU).sin();
        let mut clips = vec![Clip {
            name: "idle".into(),
            tracks: vec![
                turns(neck, 4.0, &|t| Quat::from_rotation_x(0.05 * wave(t))),
                turns(tail, 4.0, &|t| Quat::from_rotation_z(0.25 * wave(t * 2.0))),
            ],
        }];
        for (name, long, swing, lift) in [("walk", 1.0, 0.36, 0.7), ("run", 0.5, 0.75, 1.3)] {
            let mut tracks = vec![
                turns(neck, long, &|t| Quat::from_rotation_x(0.07 * wave(t * 2.0))),
                turns(tail, long, &|t| Quat::from_rotation_z(0.2 * wave(t))),
                turns(body, long, &|t| Quat::from_rotation_x(if name == "run" { 0.07 * wave(t) } else { 0.0 })),
            ];
            for &(upper, lower, at, bend) in &legs {
                // Both of a pair nearly together when it runs.
                let at = if name == "run" { at * 0.3 + if bend > 0.0 { 0.0 } else { 0.5 } } else { at };
                tracks.push(turns(upper, long, &|t| Quat::from_rotation_x(swing * wave(t + at))));
                let fold = |t: f32| (-((t + at) * TAU).cos()).max(0.0);
                tracks.push(turns(lower, long, &|t| {
                    Quat::from_rotation_x(lift * fold(t) * if bend > 0.0 { 1.0 } else { 0.8 })
                }));
            }
            clips.push(Clip { name: name.into(), tracks });
        }
        rig.clips = clips;
        rig.rate = 12.0;
        rig
    }
}

/// A person gone wrong: a rig of `Human` with claws, horns and eyes hung on its bones, so every clip of a person fits.
fn ghoul(height: f32, build: f32, skin: Vec3, horns: f32, eyes: Vec3, wears: &[Garment]) -> Rig {
    let human = Human { height, build, skin, wears: wears.to_vec(), detail: Detail::Close };
    let mut rig = human.rig();
    let r = human.head();
    let head = rig.bone("head.middle").unwrap();
    part(&mut rig, head, |b| {
        for x in [-1.0, 1.0] {
            b.blob(vec3(x * r.x * 0.4, -r.y * 0.9, r.z * 0.05), Vec3::splat(r.x * 0.2), 0.0, eyes, Glow);
            if horns > 0.0 {
                let at = |out: f32, y: f32, up: f32| vec3(x * r.x * out, y * r.y, r.z * up);
                let horn =
                    [(at(0.6, 0.0, 0.7), 0.035), (at(1.3, 0.1, 1.0), 0.028), (at(1.4, -0.2, 1.0 + horns), 0.006)];
                b.tube(&horn, vec3(0.6, 0.55, 0.45), Bone);
            }
        }
    });
    for side in ["L", "R"] {
        for finger in ["thumb", "index", "middle", "ring", "little"] {
            let tip = rig.bone(&format!("{finger}.3.{side}")).unwrap();
            part(&mut rig, tip, |b| {
                b.tube(&[(Vec3::ZERO, 0.012), (Vec3::NEG_Z * 0.05 * height, 0.002)], vec3(0.6, 0.55, 0.45), Bone)
            });
        }
    }
    rig
}

/// Eight legs, each of one bone, that step in two fours.
fn spider() -> Rig {
    let mut rig = Rig::default();
    let (dark, red) = (vec3(0.13, 0.11, 0.12), vec3(1.0, 0.15, 0.05));
    let body = rig.add_bone("body", None, Transform::at(Vec3::Z * 0.45));
    part(&mut rig, body, |b| {
        b.blob(vec3(0.0, 0.45, 0.12), vec3(0.4, 0.5, 0.36), 0.2, dark, Cloth);
        b.blob(vec3(0.0, -0.18, 0.0), vec3(0.26, 0.28, 0.2), 0.0, dark * 1.4, Cloth);
        for (x, z) in [(-0.1, 0.08), (0.1, 0.08), (-0.05, 0.15), (0.05, 0.15)] {
            b.blob(vec3(x, -0.42, z), Vec3::splat(0.03), 0.0, red, Glow);
        }
    });
    let mut tracks = Vec::new();
    for i in 0..8 {
        let (x, row) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2) as f32);
        let way = vec3(x, (row - 1.5) * 0.55, 0.0);
        let leg = rig.add_bone(&format!("leg.{i}"), Some(body), Transform::at(way * 0.2));
        let knee = way * 0.55 + Vec3::Z * 0.45;
        part(&mut rig, leg, |b| {
            b.tube(&[(Vec3::ZERO, 0.05), (knee, 0.045), (way * 1.05 - Vec3::Z * 0.44, 0.012)], dark, Cloth)
        });
        let at = if (i / 2 + i % 2) % 2 == 0 { 0.0 } else { 0.5 };
        let turn = |k: usize| {
            let (sin, cos) = ((k as f32 / 8.0 + at) * TAU).sin_cos();
            Quat::from_rotation_z(0.22 * sin * x) * Quat::from_rotation_y(-0.18 * cos.max(0.0) * x)
        };
        let (times, keys) = ((0..=8).map(|k| k as f32 * 0.08).collect(), Keys::Turn((0..=8).map(turn).collect()));
        tracks.push(Track { bone: leg, times, keys, ease: Ease::Linear });
    }
    rig.clips = vec![Clip { name: "walk".into(), tracks }];
    rig.rate = 12.0;
    rig
}

/// A drop of slime that sinks and swells.
fn slime() -> Rig {
    let mut rig = Rig::default();
    let body = rig.add_bone("body", None, Transform::default());
    part(&mut rig, body, |b| {
        b.blob(Vec3::Z * 0.36, vec3(0.55, 0.55, 0.4), 0.25, vec3(0.2, 0.62, 0.25), glyphlight::mesh::Material::Ice);
        for x in [-0.17, 0.17] {
            b.blob(vec3(x, -0.47, 0.48), Vec3::splat(0.07), 0.0, vec3(0.95, 0.95, 0.4), Glow);
        }
    });
    let size = |k: usize| {
        let s = 0.12 * (k as f32 / 8.0 * TAU).sin();
        vec3(1.0 - s * 0.6, 1.0 - s * 0.6, 1.0 + s)
    };
    let (times, keys) = ((0..=8).map(|k| k as f32 * 0.15).collect(), Keys::Scale((0..=8).map(size).collect()));
    rig.clips = vec![Clip { name: "walk".into(), tracks: vec![Track { bone: body, times, keys, ease: Ease::Linear }] }];
    rig.rate = 12.0;
    rig
}

/// Every monster, with the clip it is shown in.
pub fn monsters() -> Vec<(&'static str, Rig, &'static str)> {
    let rags = |color: Vec3| [Garment::new(Wear::Shorts, color), Garment::new(Wear::Vest, color * 1.2)];
    let (red, gold) = (vec3(1.0, 0.2, 0.05), vec3(1.0, 0.8, 0.2));
    vec![
        ("goblin", ghoul(1.1, 0.9, vec3(0.28, 0.42, 0.16), 0.0, gold, &rags(vec3(0.3, 0.2, 0.12))), "sneak"),
        (
            "ghoul",
            ghoul(1.9, 0.65, vec3(0.46, 0.48, 0.44), 0.0, red, &[Garment::new(Wear::Shorts, vec3(0.2, 0.18, 0.16))]),
            "walk",
        ),
        (
            "demon",
            ghoul(2.3, 1.45, vec3(0.5, 0.12, 0.08), 0.9, gold, &[Garment::new(Wear::Skirt, vec3(0.15, 0.1, 0.1))]),
            "block",
        ),
        (
            "wraith",
            ghoul(
                2.0,
                0.8,
                vec3(0.1, 0.1, 0.14),
                0.0,
                vec3(0.4, 0.9, 1.0),
                &[Garment::new(Wear::Robe, vec3(0.12, 0.12, 0.17)), Garment::new(Wear::Hood, vec3(0.12, 0.12, 0.17))],
            ),
            "carry",
        ),
        ("spider", spider(), "walk"),
        ("slime", slime(), "walk"),
    ]
}
