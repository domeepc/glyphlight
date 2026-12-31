//! Things to put down, carry and hold, each modelled once round its own origin: what stands has its foot at z 0, what
//! is held has its grip there and points up. Copy this file into a game and change it.
use glyphlight::glam::{Vec3, vec3};
use glyphlight::mesh::Batch;
use glyphlight::mesh::Material::{self, Bone, Cloth, Glow, Metal, Stone, Wood};
use glyphlight::plants::Plant;
use std::f32::consts::{FRAC_PI_2, TAU};

const OAK: Vec3 = vec3(0.42, 0.28, 0.16);
const DARK: Vec3 = vec3(0.26, 0.18, 0.11);
const STEEL: Vec3 = vec3(0.55, 0.58, 0.62);
const ROCK: Vec3 = vec3(0.34, 0.34, 0.36);
const HEMP: Vec3 = vec3(0.55, 0.44, 0.28);
const HIDE: Vec3 = vec3(0.36, 0.2, 0.1);

/// A batch made by `make`.
fn made(make: impl FnOnce(&mut Batch)) -> Batch {
    let mut b = Batch::default();
    make(&mut b);
    b
}

fn rod(b: &mut Batch, from: Vec3, to: Vec3, r: f32, color: Vec3, of: Material) {
    b.tube(&[(from, r), (to, r)], color, of);
}

fn post(b: &mut Batch, x: f32, y: f32, high: f32, r: f32, color: Vec3) {
    rod(b, vec3(x, y, 0.0), vec3(x, y, high), r, color, Wood);
}

// Held: the grip is at the origin.

pub fn sword() -> Batch {
    made(|b| {
        rod(b, vec3(0.0, 0.0, -0.09), vec3(0.0, 0.0, 0.08), 0.02, HIDE, Cloth);
        b.block(Vec3::Z * 0.1, vec3(0.02, 0.11, 0.02), 0.0, STEEL, Metal);
        b.block(Vec3::Z * 0.5, vec3(0.012, 0.035, 0.38), 0.0, STEEL * 1.3, Metal);
        b.blob(Vec3::Z * -0.11, Vec3::splat(0.032), 0.0, STEEL, Metal);
    })
}

pub fn axe() -> Batch {
    made(|b| {
        rod(b, Vec3::Z * -0.25, Vec3::Z * 0.5, 0.02, OAK, Wood);
        b.block(vec3(0.0, -0.08, 0.42), vec3(0.018, 0.1, 0.07), 0.0, STEEL, Metal);
    })
}

pub fn spear() -> Batch {
    made(|b| {
        rod(b, Vec3::Z * -0.8, Vec3::Z * 0.95, 0.018, OAK, Wood);
        b.tube(&[(Vec3::Z * 0.93, 0.02), (Vec3::Z * 1.0, 0.045), (Vec3::Z * 1.2, 0.004)], STEEL, Metal);
    })
}

/// Its face looks along -y.
pub fn shield() -> Batch {
    made(|b| {
        b.blob(Vec3::ZERO, vec3(0.32, 0.05, 0.4), 0.0, vec3(0.4, 0.1, 0.08), Wood);
        b.blob(vec3(0.0, -0.04, 0.0), vec3(0.08, 0.05, 0.08), 0.0, STEEL, Metal);
    })
}

/// Hangs from the hand. A lamp of the renderer, or the scene's lantern, gives its light.
pub fn lantern() -> Batch {
    made(|b| {
        rod(b, Vec3::ZERO, Vec3::Z * -0.1, 0.008, STEEL, Metal);
        b.block(Vec3::Z * -0.12, vec3(0.07, 0.07, 0.015), 0.0, STEEL, Metal);
        b.blob(Vec3::Z * -0.22, vec3(0.045, 0.045, 0.07), 0.0, vec3(1.0, 0.72, 0.3), Glow);
        b.block(Vec3::Z * -0.32, vec3(0.07, 0.07, 0.015), 0.0, STEEL, Metal);
    })
}

pub fn torch() -> Batch {
    made(|b| {
        rod(b, Vec3::Z * -0.2, Vec3::Z * 0.3, 0.022, DARK, Wood);
        b.blob(Vec3::Z * 0.38, vec3(0.05, 0.05, 0.1), 0.0, vec3(1.0, 0.55, 0.15), Glow);
    })
}

// Carried and put down.

pub fn log() -> Batch {
    made(|b| {
        rod(b, vec3(-0.6, 0.0, 0.13), vec3(0.6, 0.0, 0.13), 0.13, DARK, Wood);
        rod(b, vec3(-0.61, 0.0, 0.13), vec3(0.61, 0.0, 0.13), 0.1, HEMP, Wood);
    })
}

pub fn firewood() -> Batch {
    made(|b| {
        for (x, z) in [(-0.14, 0.06), (0.0, 0.06), (0.14, 0.06), (-0.07, 0.17), (0.07, 0.17), (0.0, 0.28)] {
            rod(b, vec3(x, -0.3, z), vec3(x, 0.3, z), 0.06, OAK * (0.8 + x.abs() * 2.0), Wood);
        }
        b.block(vec3(0.0, 0.0, 0.16), vec3(0.17, 0.02, 0.17), 0.0, HEMP, Cloth);
    })
}

/// For the socket `back`: worn, it lies along +y.
pub fn backpack() -> Batch {
    made(|b| {
        b.blob(vec3(0.0, 0.12, 0.0), vec3(0.18, 0.13, 0.24), 0.0, HIDE, Cloth);
        b.blob(vec3(0.0, 0.2, -0.07), vec3(0.11, 0.08, 0.1), 0.0, HIDE * 1.4, Cloth);
        rod(b, vec3(-0.24, 0.1, 0.25), vec3(0.24, 0.1, 0.25), 0.07, vec3(0.25, 0.3, 0.2), Cloth);
    })
}

pub fn bucket() -> Batch {
    made(|b| {
        b.tube(&[(Vec3::ZERO, 0.14), (Vec3::Z * 0.32, 0.19)], OAK, Wood);
        b.tube(&[(Vec3::Z * 0.07, 0.165), (Vec3::Z * 0.1, 0.17)], STEEL, Metal);
        b.tube(&[(Vec3::Z * 0.24, 0.19), (Vec3::Z * 0.27, 0.195)], STEEL, Metal);
        b.blob(Vec3::Z * 0.32, vec3(0.165, 0.165, 0.012), 0.0, vec3(0.05, 0.09, 0.12), Stone);
        arch(b, Vec3::Z * 0.3, 0.18, 0.2, 0.01, STEEL, Metal);
    })
}

/// Half a ring that stands along x.
fn arch(b: &mut Batch, at: Vec3, wide: f32, high: f32, r: f32, color: Vec3, of: Material) {
    let turn = |i: usize| (i as f32 / 8.0 * std::f32::consts::PI).sin_cos();
    let path: Vec<_> = (0..=8).map(|i| (at + vec3(-turn(i).1 * wide, 0.0, turn(i).0 * high), r)).collect();
    b.tube(&path, color, of);
}

pub fn rope() -> Batch {
    made(|b| {
        let ring = |i: usize| {
            let turn = i as f32 / 14.0 * TAU;
            (vec3(turn.cos() * 0.2, turn.sin() * 0.2, 0.04 + i as f32 * 0.0035), 0.035)
        };
        b.tube(&(0..=42).map(ring).collect::<Vec<_>>(), HEMP, Cloth);
    })
}

pub fn crate_() -> Batch {
    made(|b| {
        b.block(Vec3::Z * 0.35, Vec3::splat(0.32), 0.0, OAK, Wood);
        for x in [-0.32, 0.32] {
            for y in [-0.32, 0.32] {
                b.block(vec3(x, y, 0.35), vec3(0.04, 0.04, 0.35), 0.0, DARK, Wood);
            }
        }
    })
}

pub fn barrel() -> Batch {
    made(|b| {
        b.tube(&[(Vec3::ZERO, 0.25), (Vec3::Z * 0.45, 0.33), (Vec3::Z * 0.9, 0.25)], OAK, Wood);
        for z in [0.12, 0.72] {
            b.tube(&[(Vec3::Z * z, 0.3), (Vec3::Z * (z + 0.05), 0.31)], STEEL, Metal);
        }
    })
}

pub fn chest() -> Batch {
    made(|b| {
        b.block(Vec3::Z * 0.2, vec3(0.42, 0.26, 0.2), 0.0, OAK, Wood);
        rod(b, vec3(-0.42, 0.0, 0.4), vec3(0.42, 0.0, 0.4), 0.25, DARK, Wood);
        b.block(vec3(0.0, -0.27, 0.38), vec3(0.06, 0.02, 0.08), 0.0, vec3(0.9, 0.65, 0.2), Metal);
    })
}

pub fn table() -> Batch {
    made(|b| {
        b.block(Vec3::Z * 0.76, vec3(0.75, 0.42, 0.04), 0.0, OAK, Wood);
        for (x, y) in [(-0.65, -0.33), (0.65, -0.33), (-0.65, 0.33), (0.65, 0.33)] {
            post(b, x, y, 0.74, 0.045, DARK);
        }
    })
}

/// The seat is as high as the clip `sit` of a grown man; it looks along -y.
pub fn chair() -> Batch {
    made(|b| {
        b.block(Vec3::Z * 0.42, vec3(0.23, 0.23, 0.03), 0.0, OAK, Wood);
        for x in [-0.19, 0.19] {
            post(b, x, -0.19, 0.42, 0.03, DARK);
            post(b, x, 0.2, 0.95, 0.03, DARK);
        }
        b.block(vec3(0.0, 0.2, 0.8), vec3(0.2, 0.02, 0.1), 0.0, OAK, Wood);
    })
}

pub fn bed() -> Batch {
    made(|b| {
        b.block(Vec3::Z * 0.25, vec3(0.5, 1.0, 0.1), 0.0, DARK, Wood);
        b.block(Vec3::Z * 0.4, vec3(0.46, 0.96, 0.08), 0.0, vec3(0.3, 0.12, 0.12), Cloth);
        b.blob(vec3(0.0, 0.72, 0.5), vec3(0.32, 0.17, 0.09), 0.0, vec3(0.75, 0.72, 0.65), Cloth);
        for (y, high) in [(-1.0, 0.55), (1.0, 0.95)] {
            b.block(vec3(0.0, y, high * 0.5), vec3(0.52, 0.04, high * 0.5), 0.0, OAK, Wood);
        }
    })
}

// Of the world. These belong in `Renderer::load_world`.

pub fn campfire() -> Batch {
    made(|b| {
        for i in 0..8 {
            let (sin, cos) = (i as f32 / 8.0 * TAU).sin_cos();
            b.blob(vec3(cos * 0.45, sin * 0.45, 0.08), vec3(0.14, 0.14, 0.11), 0.4, ROCK, Stone);
            if i % 2 == 0 {
                rod(b, vec3(cos * 0.35, sin * 0.35, 0.05), vec3(-cos * 0.03, -sin * 0.03, 0.35), 0.05, DARK, Wood);
            }
        }
        b.blob(Vec3::Z * 0.12, vec3(0.2, 0.2, 0.09), 0.3, vec3(1.0, 0.35, 0.08), Glow);
    })
}

pub fn well() -> Batch {
    made(|b| {
        for i in 0..12 {
            let turn = i as f32 / 12.0 * TAU;
            let at = vec3(turn.cos() * 0.6, turn.sin() * 0.6, 0.35);
            b.block(at, vec3(0.12, 0.17, 0.35), turn, ROCK * (0.8 + 0.4 * (i % 3) as f32 / 2.0), Stone);
        }
        for x in [-0.6, 0.6] {
            post(b, x, 0.0, 1.8, 0.06, OAK);
        }
        rod(b, vec3(-0.65, 0.0, 1.45), vec3(0.65, 0.0, 1.45), 0.06, DARK, Wood);
        rod(b, vec3(0.0, 0.0, 1.45), vec3(0.0, 0.0, 0.8), 0.015, HEMP, Cloth);
        roof(b, vec3(0.85, 0.55, 0.45), 1.7, DARK);
    })
}

/// Two slopes from the ridge along x, `size.z` high above `eaves`.
fn roof(b: &mut Batch, size: Vec3, eaves: f32, color: Vec3) {
    for row in 0..6 {
        let t = (row as f32 + 0.5) / 6.0;
        for y in [-1.0, 1.0] {
            let at = vec3(0.0, y * size.y * (1.0 - t), eaves + size.z * t);
            let half = vec3(size.x, size.y / 10.0, size.z / 10.0);
            b.block(at, half, 0.0, color * (0.85 + 0.3 * (row % 2) as f32), Wood);
        }
    }
}

pub fn sign() -> Batch {
    made(|b| {
        post(b, 0.0, 0.0, 1.5, 0.05, DARK);
        b.block(vec3(0.12, -0.05, 1.25), vec3(0.42, 0.025, 0.14), 0.0, OAK, Wood);
    })
}

/// Two units along x, so that they follow on one another.
pub fn fence() -> Batch {
    made(|b| {
        for x in [-0.95, 0.0, 0.95] {
            post(b, x, 0.0, 1.0, 0.06, DARK);
        }
        for z in [0.4, 0.75] {
            b.block(Vec3::Z * z, vec3(1.0, 0.03, 0.06), 0.0, OAK, Wood);
        }
    })
}

pub fn wall() -> Batch {
    made(|b| {
        for row in 0..4 {
            for i in 0..4 {
                let x = -0.75 + i as f32 * 0.5 + if row % 2 == 0 { 0.0 } else { 0.12 };
                let shade = 0.75 + ((i * 7 + row * 5) % 5) as f32 * 0.1;
                let half = vec3(0.235, 0.2, 0.14);
                b.block(vec3(x, 0.0, 0.15 + row as f32 * 0.29), half, 0.0, ROCK * shade, Stone);
            }
        }
    })
}

pub fn gate() -> Batch {
    made(|b| {
        for x in [-1.0, 1.0] {
            b.block(vec3(x, 0.0, 0.9), vec3(0.18, 0.18, 0.9), 0.0, ROCK, Stone);
        }
        b.block(Vec3::Z * 1.9, vec3(1.3, 0.12, 0.1), 0.0, DARK, Wood);
        for i in 0..7 {
            rod(
                b,
                vec3(-0.72 + i as f32 * 0.24, 0.0, 0.1),
                vec3(-0.72 + i as f32 * 0.24, 0.0, 1.5),
                0.025,
                STEEL,
                Metal,
            );
        }
        for z in [0.4, 1.2] {
            rod(b, vec3(-0.8, 0.0, z), vec3(0.8, 0.0, z), 0.025, STEEL, Metal);
        }
    })
}

/// Four units along x, its deck 0.5 up in the middle.
pub fn bridge() -> Batch {
    made(|b| {
        for i in 0..14 {
            let x = -1.86 + i as f32 * 0.286;
            let up = 0.5 * (1.0 - (x / 2.0).powi(2));
            b.block(vec3(x, 0.0, up), vec3(0.13, 0.65, 0.04), 0.0, OAK * (0.8 + 0.15 * (i % 3) as f32), Wood);
        }
        for y in [-0.62, 0.62] {
            let rail = |i: usize| {
                let x = -1.9 + i as f32 * 0.475;
                (vec3(x, y, 0.65 + 0.5 * (1.0 - (x / 2.0f32).powi(2))), 0.04)
            };
            b.tube(&(0..=8).map(rail).collect::<Vec<_>>(), DARK, Wood);
            for i in [0, 2, 4, 6, 8] {
                let (top, _) = rail(i);
                rod(b, top - Vec3::Z * 0.65, top, 0.04, DARK, Wood);
            }
        }
    })
}

pub fn house() -> Batch {
    made(|b| {
        b.block(Vec3::Z * 0.2, vec3(1.65, 1.25, 0.2), 0.0, ROCK, Stone);
        b.block(Vec3::Z * 1.2, vec3(1.55, 1.15, 0.8), 0.0, vec3(0.5, 0.44, 0.34), Stone);
        for x in [-1.55, 1.55] {
            for y in [-1.15, 1.15] {
                b.block(vec3(x, y, 1.1), vec3(0.09, 0.09, 0.95), 0.0, DARK, Wood);
            }
            // The gables, in steps.
            for i in 0..6 {
                let t = i as f32 / 6.0;
                b.block(vec3(x * 0.96, 0.0, 2.1 + t * 1.1), vec3(0.06, 1.1 * (1.0 - t), 0.1), 0.0, OAK, Wood);
            }
        }
        roof(b, vec3(1.85, 1.5, 1.35), 1.95, vec3(0.32, 0.2, 0.14));
        b.block(vec3(-0.5, -1.2, 0.85), vec3(0.32, 0.05, 0.65), 0.0, DARK, Wood);
        b.block(vec3(0.7, -1.17, 1.3), vec3(0.3, 0.05, 0.28), 0.0, vec3(1.0, 0.7, 0.3), Glow);
        b.block(vec3(0.7, -1.21, 1.3), vec3(0.025, 0.05, 0.28), 0.0, DARK, Wood);
        b.block(vec3(0.9, 0.6, 3.0), vec3(0.2, 0.2, 0.75), 0.0, ROCK, Stone);
    })
}

pub fn rock() -> Batch {
    made(|b| {
        b.blob(Vec3::Z * 0.25, vec3(0.7, 0.55, 0.5), 0.7, ROCK, Stone);
        b.blob(vec3(0.6, -0.3, 0.1), vec3(0.3, 0.26, 0.22), 0.7, ROCK * 0.85, Stone);
    })
}

pub fn cliff() -> Batch {
    made(|b| {
        for (i, (x, high, wide)) in [(-1.0, 1.5, 0.6), (0.0, 2.3, 0.75), (1.0, 1.8, 0.6)].into_iter().enumerate() {
            let at = vec3(x, 0.15 * i as f32, 0.0);
            let layer = |t: f32| {
                (at + vec3(0.12 * (t * 9.0).sin(), 0.0, high * t), wide * (1.05 - 0.3 * t + 0.1 * (t * 14.0).sin()))
            };
            b.tube(&(0..=7).map(|s| layer(s as f32 / 7.0)).collect::<Vec<_>>(), ROCK * (0.8 + 0.15 * i as f32), Stone);
        }
    })
}

pub fn bones() -> Batch {
    made(|b| {
        let pale = vec3(0.7, 0.66, 0.55);
        b.blob(vec3(-0.3, 0.0, 0.13), vec3(0.13, 0.15, 0.13), 0.0, pale, Bone);
        for i in 0..5 {
            arch(b, vec3(0.0, 0.0, 0.0) + Vec3::X * (i as f32 * 0.02), 0.17 - i as f32 * 0.012, 0.2, 0.014, pale, Bone);
            let back = i as f32 * 0.09;
            for v in b.vertices.iter_mut().rev().take(11 * 10) {
                v.pos.y += back - 0.15;
            }
        }
    })
}

fn tree(high: f32, seed: u32) -> Batch {
    made(|b| b.plant(Plant::Tree, Vec3::ZERO, high, seed, vec3(0.2, 0.42, 0.2)))
}

pub fn shrub() -> Batch {
    made(|b| b.plant(Plant::Bush, Vec3::ZERO, 0.9, 5, vec3(0.24, 0.42, 0.2)))
}

/// A name, what models it and its width.
pub type Thing = (&'static str, fn() -> Batch, f32);

/// Everything here that stands on the ground.
pub const STANDING: [Thing; 26] = [
    ("log", log, 1.3),
    ("firewood", firewood, 0.7),
    ("bucket", bucket, 0.5),
    ("rope", rope, 0.5),
    ("crate", crate_, 0.8),
    ("barrel", barrel, 0.7),
    ("chest", chest, 1.0),
    ("table", table, 1.6),
    ("chair", chair, 0.6),
    ("bed", bed, 1.1),
    ("campfire", campfire, 1.2),
    ("well", well, 1.7),
    ("sign", sign, 1.1),
    ("fence", fence, 2.0),
    ("wall", wall, 2.2),
    ("gate", gate, 2.6),
    ("bridge", bridge, 4.0),
    ("rock", rock, 1.6),
    ("cliff", cliff, 3.3),
    ("bones", bones, 0.8),
    ("shrub", shrub, 1.0),
    ("tree S", || tree(2.0, 3), 1.6),
    ("tree M", || tree(3.2, 8), 2.2),
    ("tree L", || tree(4.6, 12), 3.0),
    ("house", house, 3.8),
    ("stool", stool, 0.5),
];

pub fn stool() -> Batch {
    made(|b| {
        b.tube(&[(Vec3::Z * 0.4, 0.2), (Vec3::Z * 0.45, 0.2)], OAK, Wood);
        for i in 0..3 {
            let (sin, cos) = (i as f32 / 3.0 * TAU + FRAC_PI_2).sin_cos();
            rod(b, vec3(cos * 0.18, sin * 0.18, 0.0), vec3(cos * 0.1, sin * 0.1, 0.42), 0.028, DARK, Wood);
        }
    })
}
