//! Fur, scales and hair: a woman with long hair, a man with curls, a furry beast with a mane and a tail and a small
//! scaled dragon, in the wind.
//! `-- --shot <file.ppm> [WxH]` saves a frame and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Quat, Vec3, vec3};
use glyphlight::hair::{Coat, Cut, Fur, Hair, Kind};
use glyphlight::human::{Detail, Garment, Human, Wear};
use glyphlight::mesh::{Batch, Material::*, Vertex};
use glyphlight::miniquad::KeyCode;
use glyphlight::rand::noise;
use glyphlight::renderer::Scene;
use glyphlight::rig::{Place, Rig};

const MIDDLE: Vec3 = Vec3::new(30.0, 30.0, 0.0);
const SKIN: Vec3 = Vec3::new(0.90, 0.69, 0.54);
const ZOOM: f32 = 2.4;
/// The frame `--shot` saves.
const SHOT_FRAME: u64 = 150;

/// Right and away as the screen has them.
fn at(right: f32, away: f32, up: f32) -> Vec3 {
    MIDDLE + (RIGHT * right + AWAY * away).extend(up)
}

/// Someone in a robe, and their hair.
struct Person {
    rig: Rig,
    hair: Hair,
}

impl Person {
    fn new(height: f32, robe: Vec3, cut: &str) -> Self {
        let wears = vec![Garment::new(Wear::Robe, robe), Garment::new(Wear::Belt, robe * 0.5)];
        let human = Human { height, skin: SKIN, wears, detail: Detail::Close, ..Default::default() };
        let mut hair = Hair::cut(human.head(), Vec3::NEG_Y, &Cut::named(cut).unwrap(), 90);
        let rig = human.rig();
        hair.rate = rig.rate;
        Self { rig, hair }
    }

    /// Stands at `foot` and looks about, `turn` radians from the viewer.
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        b: &mut Batch,
        foot: Vec3,
        turn: f32,
        (dt, time): (f32, f32),
        wind: Vec3,
        root: Vec3,
        tip: Vec3,
    ) {
        let Self { rig, hair } = self;
        let bone = |name: &str| rig.bone(name).unwrap();
        let mut pose = rig.sample(rig.clip("idle").unwrap(), time, true);
        for name in ["neck", "head"] {
            pose.bones[bone(name)].turn = Quat::from_rotation_z(turn * 0.5);
        }
        let place = Place { pos: foot, yaw: (-AWAY).to_angle() + std::f32::consts::FRAC_PI_2, scale: 1.0 };
        b.figure(foot, |b| {
            rig.draw(&pose, &place, b);
            let at = |name: &str| rig.bone_at(&pose, &place, bone(name));
            let head = at("head.middle");
            let body = [("neck", 0.08), ("chest", 0.17), ("spine.2", 0.16)].map(|(n, r)| (at(n).translation.into(), r));
            hair.step(dt, head.translation.into(), Quat::from_affine3a(&head), wind, &body);
            hair.draw(b, root, tip, Cloth);
        });
    }
}

/// Puts a coat on all that was added from `from` on, planted the first time round. The animals are built of the same
/// parts in the same order every frame, so `next` counts them off.
#[allow(clippy::too_many_arguments)]
fn wear(
    coats: &mut Vec<Coat>,
    next: &mut usize,
    b: &mut Batch,
    from: usize,
    fur: Fur,
    kind: Kind,
    dt: f32,
    wind: Vec3,
) {
    if *next == coats.len() {
        coats.push(Coat::new(b, from, fur, kind));
    }
    coats[*next].grow_instanced(b, from, dt, wind);
    *next += 1;
}

/// One flat triangle, as of a wing.
fn skin(b: &mut Batch, p: Vec3, q: Vec3, r: Vec3, color: Vec3) {
    let normal = (q - p).cross(r - p).normalize_or(Vec3::Z);
    // Towards the eye, to be lit from there.
    let normal = if normal.dot((-AWAY).extend(0.5)) < 0.0 { -normal } else { normal };
    let base = b.vertices.len() as u32;
    b.vertices.extend([p, q, r].map(|pos| Vertex { pos, normal, color, material: Cloth as u8 as f32 }));
    b.indices.extend([base, base + 1, base + 2]);
}

struct Show {
    ground: Batch,
    long: Person,
    curls: Person,
    mane: Hair,
    tail: Hair,
    coats: Vec<Coat>,
}

impl Show {
    fn new() -> Self {
        let mut ground = Batch::default();
        ground.sheet(MIDDLE.truncate() - 12.0, 24.0, 24, Ground, |p| {
            (0.0, vec3(0.20, 0.19, 0.13) * (0.7 + 0.6 * noise(p)))
        });
        // A mane stands in rows along the neck, a tail grows from one place.
        let nape = |i: usize| {
            (
                (RIGHT * (i / 2) as f32 * 0.05 + AWAY * (i % 2) as f32 * 0.04).extend(0.0),
                Vec3::Z + AWAY.extend(0.0) * if i.is_multiple_of(2) { -1.0 } else { 1.0 },
            )
        };
        let mut mane = Hair::new(&(0..24).map(nape).collect::<Vec<_>>(), 0.45);
        mane.stiffness = 0.4;
        let mut tail = Hair::new(&[(Vec3::ZERO, RIGHT.extend(0.3)); 6], 0.8);
        (tail.spread, tail.strands, tail.thick) = (0.08, 9, 0.06);
        Self {
            ground,
            long: Person::new(1.7, vec3(0.20, 0.30, 0.42), "long"),
            curls: Person::new(1.82, vec3(0.40, 0.14, 0.12), "curly"),
            mane,
            tail,
            coats: Vec::new(),
        }
    }

    fn beast(&mut self, b: &mut Batch, next: &mut usize, dt: f32, time: f32, wind: Vec3) {
        let hide = |x: f32| if x < -0.35 { vec3(0.36, 0.25, 0.17) } else { vec3(0.46, 0.30, 0.17) };
        let place = |x: f32, up: f32| at(1.55 + x, -0.2, up);
        let breath = 1.0 + 0.02 * (time * 2.0).sin();
        // Each part is combed its own way, and short where it is close to the bone.
        let fur = |length: f32, lie: Vec3| Fur { length, lie, density: 900.0, ..Default::default() };
        let mut coat = |b: &mut Batch, from: usize, fur: Fur| {
            wear(&mut self.coats, next, b, from, fur, Kind::Hair, dt, wind * 0.12);
        };

        let from = b.indices.len();
        for (x, away) in [(-0.45, -0.14), (-0.4, 0.14), (0.45, -0.14), (0.5, 0.14)] {
            let leg = |up: f32| place(x, up) + (AWAY * away).extend(0.0);
            b.tube(&[(leg(0.75), 0.13), (leg(0.35), 0.07), (leg(0.04), 0.06)], hide(x) * 0.8, Cloth);
            b.blob(leg(0.02), vec3(0.13, 0.13, 0.012), 0.0, Vec3::ZERO, Glow);
        }
        coat(b, from, fur(0.055, Vec3::NEG_Z * 3.0));

        // Combed towards the tail and down.
        let from = b.indices.len();
        b.tube(
            &[
                (place(-0.6, 0.95), 0.2),
                (place(-0.3, 0.88), 0.3 * breath),
                (place(0.2, 0.9), 0.25),
                (place(0.62, 0.9), 0.17),
            ],
            hide(0.0),
            Cloth,
        );
        b.tube(&[(place(-0.5, 0.95), 0.19), (place(-0.85, 1.28), 0.14)], hide(-1.0), Cloth);
        coat(b, from, fur(0.12, RIGHT.extend(-0.8) * 1.6));

        // From the nose back.
        let from = b.indices.len();
        b.blob(place(-0.95, 1.36), Vec3::splat(0.16), 0.0, hide(-1.0), Cloth);
        b.tube(&[(place(-1.0, 1.33), 0.11), (place(-1.28, 1.26), 0.06)], hide(-1.0), Cloth);
        for away in [-0.09, 0.09] {
            let ear = place(-0.92, 1.46) + (AWAY * away).extend(0.0);
            b.tube(&[(ear, 0.05), (ear + Vec3::Z * 0.15, 0.01)], hide(-1.0), Cloth);
        }
        coat(b, from, Fur { thick: 0.018, density: 1500.0, unkempt: 0.1, ..fur(0.045, RIGHT.extend(-0.3) * 3.0) });

        b.blob(place(-1.31, 1.28), Vec3::splat(0.045), 0.0, vec3(0.06, 0.05, 0.05), Cloth);
        b.blob(place(-1.05, 1.42) - (AWAY * 0.14).extend(0.0), Vec3::splat(0.025), 0.0, vec3(1.0, 0.8, 0.3), Glow);
        let slope = Quat::from_axis_angle(AWAY.extend(0.0), 0.75);
        // Its body with the coat on.
        let body = [(place(-0.68, 1.1), 0.26), (place(-0.3, 0.88), 0.38), (place(-0.95, 1.36), 0.2)];
        self.mane.step(dt, place(-0.92, 1.56), slope, wind, &body);
        self.mane.draw(b, vec3(0.07, 0.04, 0.04), vec3(0.20, 0.12, 0.09), Cloth);
        let wag = Quat::from_rotation_z((time * 3.0).sin() * 0.5);
        self.tail.step(dt, place(0.72, 0.98), wag, wind, &[(place(0.55, 0.85), 0.18)]);
        self.tail.draw(b, vec3(0.26, 0.17, 0.10), vec3(0.62, 0.45, 0.28), Cloth);
    }

    /// A small dragon, its head to the left.
    fn dragon(&mut self, b: &mut Batch, next: &mut usize, dt: f32, time: f32, wind: Vec3) {
        let place = |x: f32, away: f32, up: f32| at(0.35 + x, -2.0 + away, up);
        let (green, horn) = (vec3(0.16, 0.42, 0.22), vec3(0.75, 0.66, 0.45));
        let breath = 1.0 + 0.03 * (time * 1.6).sin();
        let mut coat = |b: &mut Batch, from: usize, lie: Vec3, long: f32| {
            let fur = Fur {
                length: long,
                thick: long * 0.75,
                lie,
                root: Vec3::splat(0.3),
                tip: Vec3::splat(1.4),
                ..Default::default()
            };
            wear(&mut self.coats, next, b, from, fur, Kind::Scales, dt, wind);
        };

        let from = b.indices.len();
        for (x, away) in [(-0.3, -0.22), (-0.3, 0.22), (0.35, -0.22), (0.35, 0.22)] {
            let leg = |x: f32, up: f32| place(x, away, up);
            b.tube(&[(leg(x, 0.5), 0.14), (leg(x + 0.08, 0.26), 0.09), (leg(x - 0.04, 0.05), 0.06)], green, Cloth);
        }
        coat(b, from, Vec3::NEG_Z, 0.12);

        let from = b.indices.len();
        b.tube(
            &[
                (place(-0.48, 0.0, 0.6), 0.18),
                (place(-0.2, 0.0, 0.57), 0.3 * breath),
                (place(0.25, 0.0, 0.55), 0.27),
                (place(0.52, 0.0, 0.52), 0.16),
            ],
            green,
            Cloth,
        );
        coat(b, from, RIGHT.extend(-0.15), 0.21);

        let from = b.indices.len();
        b.tube(
            &[(place(-0.4, 0.0, 0.62), 0.17), (place(-0.66, 0.0, 0.9), 0.1), (place(-0.68, 0.0, 1.16), 0.09)],
            green,
            Cloth,
        );
        coat(b, from, vec3(0.0, 0.0, -1.0) + RIGHT.extend(0.0) * 0.4, 0.13);

        let from = b.indices.len();
        b.blob(place(-0.72, 0.0, 1.22), Vec3::splat(0.14), 0.0, green, Cloth);
        b.tube(&[(place(-0.78, 0.0, 1.22), 0.1), (place(-1.08, 0.0, 1.13), 0.055)], green, Cloth);
        coat(b, from, RIGHT.extend(-0.1), 0.08);

        let wag = (time * 2.0).sin() * 0.12;
        let from = b.indices.len();
        let tail = [
            (place(0.45, 0.0, 0.53), 0.18),
            (place(0.85, wag * 0.4, 0.3), 0.11),
            (place(1.2, wag, 0.2), 0.06),
            (place(1.45, wag * 1.8, 0.34), 0.025),
        ];
        b.tube(&tail, green, Cloth);
        coat(b, from, RIGHT.extend(-0.2), 0.12);

        // Spines down its back, horns, eyes and the barb of its tail: all bare.
        for (x, up) in [(-0.71, 1.05), (-0.62, 0.88), (-0.32, 0.86), (-0.08, 0.84), (0.17, 0.81), (0.41, 0.72)] {
            b.tube(&[(place(x, 0.0, up), 0.05), (place(x + 0.12, 0.0, up + 0.17), 0.004)], horn, Cloth);
        }
        for s in [-1.0, 1.0] {
            b.tube(&[(place(-0.68, s * 0.07, 1.33), 0.035), (place(-0.47, s * 0.13, 1.52), 0.006)], horn, Cloth);
        }
        b.blob(place(-0.82, -0.12, 1.26), Vec3::splat(0.033), 0.0, vec3(1.0, 0.75, 0.1), Glow);
        b.blob(place(-1.12, 0.0, 1.13), Vec3::splat(0.04), 0.0, green * 0.5, Cloth);
        let end = tail[3].0;
        b.tube(
            &[(end - Vec3::Z * 0.03, 0.01), (end + Vec3::Z * 0.06, 0.09), (end + Vec3::Z * 0.2, 0.004)],
            horn,
            Cloth,
        );

        // Its wings, half raised and slowly beating.
        let beat = (time * 1.6).sin() * 0.06;
        for s in [-1.0, 1.0] {
            let shoulder = place(-0.18, s * 0.16, 0.8);
            let elbow = place(0.0, s * 0.42, 1.4 + beat);
            let tips = [(0.55, 0.7, 1.6), (0.75, 0.55, 1.28), (0.6, 0.38, 1.05), (0.34, 0.2, 0.9)]
                .map(|(x, away, up)| place(x, s * away, up + beat));
            b.tube(&[(shoulder, 0.06), (elbow, 0.035)], green * 0.8, Cloth);
            for tip in &tips[..3] {
                b.tube(&[(elbow, 0.025), (*tip, 0.006)], green * 0.8, Cloth);
            }
            let mut last = tips[0];
            for &tip in &tips[1..] {
                // The skin between two fingers, scalloped along its edge.
                let hollow = (last + tip) * 0.5 + (elbow - (last + tip) * 0.5) * 0.2;
                for [p, q, r] in [[elbow, last, hollow], [elbow, hollow, tip]] {
                    skin(b, p, q, r, vec3(0.55, 0.22, 0.12));
                }
                last = tip;
            }
            skin(b, elbow, tips[3], shoulder, vec3(0.55, 0.22, 0.12));
        }
        b.blob(place(0.0, 0.0, 0.02), vec3(0.7, 0.4, 0.012), 0.0, Vec3::ZERO, Glow);
    }

    fn frame(&mut self, app: &mut App, shot: Option<&str>) -> Scene {
        if app.frame == 0 {
            app.renderer.look.antialias = true;
            app.renderer.load_world(&[(MIDDLE.truncate(), std::mem::take(&mut self.ground))]);
        }
        let (mut dt, mut time) = (app.dt, app.time);
        if let Some(file) = shot {
            (dt, time) = (1.0 / 60.0, app.frame as f32 / 60.0);
            if app.frame == SHOT_FRAME {
                app.save_frame(file);
                app.quit();
            }
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        let wind = RIGHT.extend(0.0) * (1.0 + 4.0 * noise(glyphlight::glam::vec2(time * 0.5, 3.0)));
        let b = &mut app.layers.actors;
        for (person, right, root, tip) in [
            (&mut self.long, -1.5, vec3(0.42, 0.16, 0.05), vec3(0.95, 0.48, 0.16)),
            (&mut self.curls, -0.4, vec3(0.07, 0.05, 0.05), vec3(0.30, 0.21, 0.16)),
        ] {
            let turn = (time * 1.3 + right).sin() * 0.7;
            person.draw(b, at(right, 0.0, 0.0), turn, (dt, time), wind, root, tip);
        }
        let mut next = 0;
        self.beast(b, &mut next, dt, time, wind);
        self.dragon(b, &mut next, dt, time, wind);
        let screen = app.screen;
        Scene {
            camera: Camera {
                target: at(0.0, 0.0, 0.9),
                screen,
                zoom: ZOOM * (screen.x / screen.y / 1.7).clamp(0.4, 1.0),
                turn: 0.0,
            },
            time,
            lantern: (at(-0.7, -1.6, 1.5), 7.0),
            moonlight: 1.4,
            ..app.scene(at(0.0, 0.0, 0.0))
        }
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: fur [--shot <file.ppm> [<width>x<height>]]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut config = Config::default();
    let shot = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => None,
        ["--shot", file, ref rest @ ..] if rest.len() <= 1 => {
            if let Some(size) = rest.first() {
                let (w, h) = size.split_once('x').ok_or(USAGE)?;
                (config.width, config.height) = (w.parse().map_err(|_| USAGE)?, h.parse().map_err(|_| USAGE)?);
            }
            config.resizable = false;
            Some(file.to_string())
        }
        _ => return Err(USAGE),
    };
    let mut show = Show::new();
    app::run(config, move |app| show.frame(app, shot.as_deref()))
}
