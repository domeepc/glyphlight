//! What a game can be filled with: people of every age and dress, what they can do, hands, animals, monsters, things,
//! and a village in rain and snow. Space turns the page, Escape quits.
//! `--example gallery -- [<page>] [--shot <file.ppm> [<width>x<height>]]` shows one page, or saves a frame of it.
mod beasts;
mod props;

use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use glyphlight::hair::{BEARDS, CUTS, Hair};
use glyphlight::human::{Detail, Garment, Grip, Human, Side, Wear, hand};
use glyphlight::mesh::{Batch, Material};
use glyphlight::miniquad::KeyCode;
use glyphlight::particles::Emitter;
use glyphlight::rand::{Rng, noise};
use glyphlight::renderer::{Puddles, Scene};
use glyphlight::rig::{Place, Pose, Rig};
use std::f32::consts::FRAC_PI_2;

const PAGES: [&str; 10] = ["people", "clips", "hands", "animals", "monsters", "things", "rain", "snow", "fire", "glow"];
const MIDDLE: Vec2 = vec2(64.0, 64.0);
/// The frame that is saved, once hair and light have come to rest.
const SHOT_FRAME: u64 = 90;

/// The point `right` and `away` of the middle, as seen on screen.
fn at(right: f32, away: f32) -> Vec3 {
    (MIDDLE + RIGHT * right + AWAY * away).extend(0.0)
}

/// The yaw at which a figure looks along `way`.
fn facing(way: Vec2) -> f32 {
    way.to_angle() + FRAC_PI_2
}

/// How a thing is held.
#[derive(Clone, Copy, PartialEq)]
enum Hangs {
    /// Turned as the socket is: a sword.
    Fixed,
    /// Upright whatever the hand does: a lantern, a bucket, a staff.
    Upright,
}

/// Someone or something that moves.
struct Figure {
    rig: Rig,
    clip: usize,
    place: Place,
    /// What is held or worn, and the socket it hangs on.
    held: Vec<(usize, Batch, Hangs)>,
    hair: Vec<(Hair, Vec3)>,
    grip: Option<Grip>,
}

impl Figure {
    fn new(rig: Rig, clip: &str, pos: Vec3, way: Vec2) -> Self {
        let clip = rig.clip(clip).expect("a clip of the rig");
        let place = Place { pos, yaw: facing(way), scale: 1.0 };
        Self { rig, clip, place, held: Vec::new(), hair: Vec::new(), grip: None }
    }

    fn holds(mut self, socket: &str, thing: Batch, how: Hangs) -> Self {
        self.held.push((self.rig.bone(socket).expect("a socket of the rig"), thing, how));
        self
    }

    fn draw(&mut self, b: &mut Batch, time: f32, dt: f32, wind: Vec3) {
        let mut pose = self.rig.sample(self.clip, time, true);
        if let Some(grip) = self.grip {
            hand(&self.rig, &mut pose, Side::Left, grip);
            // Well away from the body.
            pose.bones[self.rig.bone("upper_arm.L").unwrap()].turn = Quat::from_rotation_y(-1.5);
            return only_hand(&self.rig, &pose, &self.place, b);
        }
        let Self { rig, place, held, hair, .. } = self;
        // One figure, so that body, hair and what it holds keep their letters together.
        b.figure(place.pos, |b| {
            rig.draw(&pose, place, b);
            for (socket, thing, how) in held {
                let mut at = rig.bone_at(&pose, place, *socket);
                if *how == Hangs::Upright {
                    at = Affine3A::from_rotation_translation(Quat::from_rotation_z(place.yaw), at.translation.into());
                }
                b.put(thing, at);
            }
            grow(rig, &pose, place, hair, b, dt, wind);
        });
    }
}

/// The left hand alone, its fingers up and its palm to the viewer, with the wrist where `place` is.
fn only_hand(rig: &Rig, pose: &Pose, place: &Place, b: &mut Batch) {
    let mut all = Batch::default();
    rig.draw(pose, &Place::default(), &mut all);
    let wrist = Vec3::from(rig.bone_at(pose, &Place::default(), rig.bone("hand.L").unwrap()).translation);
    let near = |i: &u32| all.vertices[*i as usize].pos.distance(wrist) < 0.24;
    all.indices = all.indices.chunks(3).filter(|tri| tri.iter().all(near)).flatten().copied().collect();
    // However the arm hangs, but bent at the wrist as it is.
    let arm = Quat::from_affine3a(&rig.bone_at(pose, &Place::default(), rig.bone("lower_arm.L").unwrap()));
    let turn = Quat::from_rotation_z(place.yaw) * Quat::from_rotation_x(std::f32::consts::PI) * arm.inverse();
    b.figure(place.pos, |b| b.put(&all, Affine3A::from_rotation_translation(turn, place.pos - turn * wrist)));
}

fn grow(rig: &Rig, pose: &Pose, place: &Place, hair: &mut [(Hair, Vec3)], b: &mut Batch, dt: f32, wind: Vec3) {
    if hair.is_empty() {
        return;
    }
    let bone = |name: &str| rig.bone_at(pose, place, rig.bone(name).unwrap());
    let head = bone("head.middle");
    let shoulders = ["upper_arm.L", "neck", "upper_arm.R"].map(|name| (bone(name).translation.into(), 0.09));
    for (hair, color) in hair {
        hair.rate = rig.rate;
        hair.step(dt, head.translation.into(), Quat::from_affine3a(&head), wind, &shoulders);
        hair.draw(b, *color * 0.45, *color, Material::Cloth);
    }
}

const RED: Vec3 = vec3(0.5, 0.12, 0.1);
const BLUE: Vec3 = vec3(0.16, 0.24, 0.42);
const GREEN: Vec3 = vec3(0.2, 0.32, 0.16);
const BROWN: Vec3 = vec3(0.34, 0.22, 0.13);
const GREY: Vec3 = vec3(0.42, 0.42, 0.44);
const LINEN: Vec3 = vec3(0.66, 0.6, 0.48);

/// Who lives here: a name, height and build, the haircut, a beard, its colour, and the clothes.
type Dweller = (&'static str, f32, f32, Option<&'static str>, Option<&'static str>, Vec3, &'static [(Wear, Vec3)]);

#[rustfmt::skip]
const PEOPLE: [Dweller; 10] = [
    ("soldier", 1.8, 1.1, None, None, BROWN, &[(Wear::Trousers, BROWN), (Wear::Shirt, RED), (Wear::Armour, GREY), (Wear::Boots, BROWN), (Wear::Gloves, BROWN), (Wear::Belt, BROWN), (Wear::Helmet, GREY)]),
    ("lumberjack", 1.88, 1.25, Some("short"), Some("full"), vec3(0.5, 0.24, 0.08), &[(Wear::Trousers, BLUE), (Wear::Shirt, RED), (Wear::Suspenders, BROWN), (Wear::Boots, BROWN)]),
    ("mother", 1.68, 0.9, Some("bun"), None, vec3(0.36, 0.18, 0.08), &[(Wear::Dress, GREEN), (Wear::Belt, BROWN), (Wear::Boots, BROWN)]),
    ("father", 1.8, 1.0, Some("parted"), Some("moustache"), vec3(0.16, 0.12, 0.1), &[(Wear::Trousers, GREY), (Wear::Shirt, LINEN), (Wear::Vest, BROWN), (Wear::Boots, BROWN)]),
    ("teen", 1.58, 0.85, Some("tied"), None, vec3(0.7, 0.5, 0.2), &[(Wear::Trousers, BROWN), (Wear::Shirt, BLUE), (Wear::Boots, BROWN)]),
    ("child", 1.2, 0.95, Some("bob"), None, vec3(0.55, 0.36, 0.16), &[(Wear::Shorts, BLUE), (Wear::Shirt, LINEN), (Wear::Suspenders, BROWN), (Wear::Boots, BROWN)]),
    ("small child", 0.92, 1.0, Some("pigtails"), None, vec3(0.62, 0.3, 0.12), &[(Wear::Dress, RED), (Wear::Boots, BROWN)]),
    ("traveller", 1.76, 1.0, None, None, BROWN, &[(Wear::Trousers, BROWN), (Wear::Coat, GREEN), (Wear::Boots, BROWN), (Wear::Belt, BROWN), (Wear::Cloak, BLUE), (Wear::Hat, BROWN)]),
    ("monk", 1.72, 1.2, None, Some("long"), GREY, &[(Wear::Robe, BROWN), (Wear::Belt, LINEN), (Wear::Hood, BROWN)]),
    ("swimmer", 1.8, 1.0, Some("fade"), None, vec3(0.1, 0.08, 0.07), &[(Wear::Under, BLUE)]),
];

fn person(who: &Dweller, detail: Detail) -> (Human, Vec<(Hair, Vec3)>) {
    let &(_, height, build, cut, beard, color, wears) = who;
    let wears = wears.iter().map(|&(kind, color)| Garment::new(kind, color)).collect();
    let human = Human { height, build, wears, detail, ..Default::default() };
    let mut hair = Vec::new();
    if let Some(name) = cut {
        let cut = &CUTS.iter().find(|c| c.0 == name).expect("a haircut").1;
        hair.push((Hair::cut(human.head(), Vec3::NEG_Y, cut, 90), color));
    }
    if let Some(name) = beard {
        let beard = &BEARDS.iter().find(|c| c.0 == name).expect("a beard").1;
        hair.push((Hair::beard(human.head(), Vec3::NEG_Y, beard, 60), color));
    }
    (human, hair)
}

fn dweller(who: usize, detail: Detail, clip: &str, pos: Vec3, way: Vec2) -> Figure {
    let (human, hair) = person(&PEOPLE[who], detail);
    Figure { hair, ..Figure::new(human.rig(), clip, pos, way) }
}

/// One page: what stands, what moves, and how high the view reaches.
#[derive(Default)]
struct Page {
    ground: Batch,
    figures: Vec<Figure>,
    emitters: Vec<Emitter>,
    /// The units that must fit across and up.
    size: Vec2,
    middle: f32,
    close: bool,
}

/// Where the `i`th of `many` stands with `row` to a row, `apart` wide and deep.
fn cell(i: usize, many: usize, row: usize, apart: Vec2) -> Vec3 {
    let (col, line) = (i % row, i / row);
    let lines = many.div_ceil(row);
    let across = row.min(many - line * row);
    let off = vec2(col as f32 - (across as f32 - 1.0) * 0.5, (lines as f32 - 1.0) * 0.5 - line as f32) * apart;
    at(off.x, off.y)
}

fn page(name: &str) -> Page {
    let mut p = Page { size: vec2(13.0, 7.5), middle: 0.9, ..Default::default() };
    let bright = match name {
        "rain" | "snow" => 1.3,
        // Lit by little.
        "fire" | "glow" => 2.5,
        _ => 1.0,
    };
    p.ground.sheet(MIDDLE - 24.0, 48.0, 96, Material::Ground, |at| {
        let soil = vec3(0.13, 0.15, 0.12).lerp(vec3(0.21, 0.18, 0.13), noise(at * 0.5));
        (0.0, soil * bright)
    });
    // A little to the side, which shows more of a figure than straight on.
    let front = Vec2::from_angle(0.45).rotate(-AWAY);
    match name {
        "people" => {
            for i in 0..PEOPLE.len() {
                let pos = cell(i, PEOPLE.len(), 5, vec2(1.9, 4.6));
                p.figures.push(dweller(i, Detail::Close, "idle", pos, front));
            }
            let soldier = p.figures.remove(0).holds("grip.R", props::spear(), Hangs::Upright).holds(
                "grip.L",
                props::shield(),
                Hangs::Upright,
            );
            p.figures.push(soldier);
            let lumberjack = p.figures.remove(0).holds("grip.R", props::axe(), Hangs::Fixed);
            p.figures.push(lumberjack);
            p.size = vec2(10.0, 5.6);
        }
        "clips" => {
            let clips = [
                "idle", "walk", "run", "sneak", "push", "carry", "crouch", "sit", "block", "jump", "pick_up", "attack",
                "hit", "die",
            ];
            for (i, clip) in clips.into_iter().enumerate() {
                let pos = cell(i, clips.len(), 7, vec2(1.9, 5.0));
                let mut figure =
                    dweller(if i % 2 == 0 { 3 } else { 4 }, Detail::Usual, clip, pos, RIGHT.lerp(-AWAY, 0.4));
                figure = match clip {
                    "carry" => figure.holds("grip.R", props::bucket(), Hangs::Upright),
                    "attack" => figure.holds("grip.R", props::sword(), Hangs::Fixed),
                    "block" => figure.holds("grip.L", props::shield(), Hangs::Upright),
                    _ => figure,
                };
                if clip == "sit" {
                    p.ground.put(&props::stool(), Affine3A::from_translation(pos + front.extend(0.0) * -0.05));
                }
                p.figures.push(figure);
            }
            p.size = vec2(13.6, 6.4);
        }
        "hands" => {
            let grips = [
                Grip::Open,
                Grip::Relaxed,
                Grip::Fist,
                Grip::HalfFist,
                Grip::Hold,
                Grip::Pinch,
                Grip::Point,
                Grip::Victory,
                Grip::Cup,
                Grip::Push,
                Grip::Reach,
                Grip::Claw,
            ];
            for (i, grip) in grips.into_iter().enumerate() {
                let pos = cell(i, 12, 6, vec2(0.34, 0.9));
                // The palm, which looks to its right, toward the viewer and a little aside.
                let mut figure = dweller(9, Detail::Close, "idle", pos, Vec2::from_angle(-0.5).rotate(RIGHT));
                figure.grip = Some(grip);
                p.figures.push(figure);
            }
            (p.size, p.middle, p.close) = (vec2(2.1, 1.15), 0.1, true);
        }
        "animals" => {
            for (i, beast) in beasts::BEASTS.iter().enumerate() {
                let pos = cell(i, 10, 5, vec2(2.5, 4.6));
                let clip = ["walk", "idle", "run"][i % 3];
                p.figures.push(Figure::new(beast.rig(), clip, pos, RIGHT.lerp(-AWAY, 0.35)));
            }
            (p.size, p.middle) = (vec2(12.8, 5.8), 0.7);
        }
        "monsters" => {
            for (i, (_, rig, clip)) in beasts::monsters().into_iter().enumerate() {
                p.figures.push(Figure::new(rig, clip, cell(i, 6, 3, vec2(2.8, 4.8)), front));
            }
            p.size = vec2(8.6, 6.4);
        }
        "things" => {
            /// Half as wide as a row of them.
            const ROW: f32 = 9.6;
            // The largest at the back.
            let mut things = props::STANDING;
            things.sort_by(|a, b| b.2.total_cmp(&a.2));
            let (mut right, mut line) = (-ROW, 0.0);
            for (_, make, wide) in things {
                if right + wide > ROW {
                    (right, line) = (-ROW, line + 1.0);
                }
                let spot = at(right + wide * 0.5, 6.0 - line * (5.0 - line * 0.5));
                let turn = Quat::from_rotation_z(facing(-AWAY));
                p.ground.put(&make(), Affine3A::from_rotation_translation(turn, spot));
                right += wide + 0.4;
            }
            (p.size, p.middle) = (vec2(ROW * 2.0 + 1.0, 10.2), 2.6);
        }
        "fire" => {
            let mut put = |thing: Batch, right: f32, away: f32, way: Vec2| {
                let turn = Quat::from_rotation_z(facing(way));
                p.ground.put(&thing, Affine3A::from_rotation_translation(turn, at(right, away)));
            };
            put(props::campfire(), 0.0, 0.0, -AWAY);
            put(props::wall(), -2.6, 2.2, Vec2::NEG_Y);
            put(props::stool(), 1.5, 0.6, -RIGHT);
            put(props::barrel(), 2.4, 1.9, -AWAY);
            put(props::rock(), -3.2, -1.6, -AWAY);
            p.figures = vec![
                dweller(1, Detail::Close, "idle", at(-1.6, -0.5), RIGHT),
                dweller(5, Detail::Close, "sit", at(1.45, 0.6), -RIGHT),
            ];
            let hearth = at(0.0, 0.0);
            p.emitters = vec![
                Emitter::fire(hearth + Vec3::Z * 0.15, 0.4, 1),
                Emitter::smoke(hearth + Vec3::Z, 0.3, 2),
                Emitter::sparks(hearth + Vec3::Z * 0.3, 0.3, 3),
            ];
            p.size = vec2(8.0, 5.6);
        }
        "glow" => {
            for (right, away, color) in [
                (-2.6, -1.4, vec3(1.0, 0.45, 0.1)),
                (-1.7, 1.0, vec3(0.75, 0.25, 1.0)),
                (0.7, 3.2, vec3(0.25, 1.0, 0.3)),
                (1.8, -0.9, vec3(0.15, 0.85, 1.0)),
            ] {
                p.ground.blob(at(right, away) + Vec3::Z * 0.2, vec3(0.32, 0.32, 0.28), 0.4, color, Material::Glow);
            }
            for (right, away) in [(-2.4, 2.4), (2.2, 0.9)] {
                let turn = Quat::from_rotation_z(facing(Vec2::NEG_Y));
                p.ground.put(&props::wall(), Affine3A::from_rotation_translation(turn, at(right, away)));
            }
            let soldier = dweller(0, Detail::Close, "idle", at(0.0, 0.2), front);
            p.figures = vec![soldier.holds("grip.R", props::spear(), Hangs::Upright)];
            p.size = vec2(9.0, 6.0);
        }
        _ => village_of(&mut p, name),
    }
    p
}

fn village_of(p: &mut Page, name: &str) {
    let mut put = |thing: Batch, right: f32, away: f32, way: Vec2| {
        let turn = Quat::from_rotation_z(facing(way));
        p.ground.put(&thing, Affine3A::from_rotation_translation(turn, at(right, away)));
    };
    put(props::house(), -4.2, 4.6, -AWAY);
    put(props::house(), 4.6, 5.0, Vec2::NEG_Y);
    put(props::well(), 0.6, 2.8, -AWAY);
    put(props::campfire(), 0.0, -2.0, -AWAY);
    put(props::sign(), -2.6, 1.0, -AWAY);
    put(props::barrel(), -1.8, 3.6, -AWAY);
    put(props::crate_(), 2.6, 2.3, Vec2::X);
    put(props::log(), 1.5, -3.3, RIGHT);
    for i in 0..4 {
        put(props::fence(), 4.4 + i as f32 * 1.95, 0.4, -AWAY);
        put(props::fence(), -5.6 - i as f32 * 1.95, 0.9, -AWAY);
    }
    let mut rng = Rng::new(4);
    for i in 0..10 {
        let (right, away) = (-13.0 + i as f32 * 2.9, rng.range(8.0, 11.0));
        p.ground.plant(glyphlight::plants::Plant::Tree, at(right, away), rng.range(3.2, 5.0), i, vec3(0.18, 0.36, 0.2));
    }
    let leaf = if name == "snow" { vec3(0.2, 0.24, 0.16) } else { vec3(0.2, 0.4, 0.2) };
    for i in 0..34 {
        let spot = at(rng.range(-11.0, 11.0), rng.range(-7.0, 7.0));
        if spot.truncate().distance(MIDDLE) > 4.0 {
            p.ground.plant(glyphlight::plants::Plant::Grass, spot, 1.0, i, leaf);
        }
    }
    let people = [
        (7, "walk", -2.4, -1.0, RIGHT),
        (2, "idle", 1.6, -1.2, -RIGHT),
        (5, "run", 2.6, 0.7, -RIGHT),
        (1, "carry", -1.0, 1.4, -AWAY),
    ];
    p.figures =
        people.map(|(who, clip, right, away, way)| dweller(who, Detail::Usual, clip, at(right, away), way)).into();
    let lumberjack = p.figures.remove(3).holds("back", props::backpack(), Hangs::Fixed);
    p.figures.push(lumberjack);
    let traveller = p.figures.remove(0).holds("grip.R", props::lantern(), Hangs::Upright);
    p.figures.push(traveller);
    let mother = p.figures.remove(0).holds("grip.L", props::torch(), Hangs::Upright);
    p.figures.push(mother);
    let dog = beasts::BEASTS.iter().find(|b| b.name == "dog").unwrap();
    p.figures.push(Figure::new(dog.rig(), "run", at(3.6, 0.3), -RIGHT));
    p.emitters = vec![
        Emitter::fire(at(0.0, -2.0) + Vec3::Z * 0.15, 0.4, 1),
        Emitter::smoke(at(-3.6, 5.6) + Vec3::Z * 3.8, 0.9, 2),
    ];
    (p.size, p.middle) = (vec2(17.5, 10.0), 1.3);
}

struct Gallery {
    shown: usize,
    turned: bool,
    page: Page,
    shot: Option<String>,
}

impl Gallery {
    fn frame(&mut self, app: &mut App) -> Scene {
        let name = PAGES[self.shown];
        if self.turned {
            self.turned = false;
            self.page = page(name);
            app.renderer.load_world(&[(MIDDLE, std::mem::take(&mut self.page.ground))]);
            let look = &mut app.renderer.look;
            *look = Default::default();
            look.antialias = true;
            look.figures.grain = if self.page.close { 0.5 } else { 0.75 };
            look.world_grain = 0.7;
            look.shadows = true;
            look.glow_shadows = true;
            look.glow_light = if name == "glow" { 4.0 } else { 1.0 };
            if matches!(name, "rain" | "snow") {
                look.plants = true;
                look.puddles = Some(Puddles { density: 0.55, filled: 0.0 });
                look.weather.wind = RIGHT * 0.35;
                (look.weather.rain, look.weather.snow) = if name == "rain" { (0.8, 0.0) } else { (0.0, 0.8) };
                // As if it had fallen for a while; from here on it goes by the clock.
                look.settle(150.0);
            }
        }
        let (mut dt, mut time) = (app.dt, app.time);
        if let Some(file) = &self.shot {
            (dt, time) = (1.0 / 60.0, app.frame as f32 / 60.0);
            if app.frame == SHOT_FRAME {
                app.save_frame(file);
                app.quit();
            }
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        if app.key_pressed(KeyCode::Space) {
            (self.shown, self.turned) = ((self.shown + 1) % PAGES.len(), true);
        }
        app.renderer.look.settle(dt);
        let wind = app.renderer.look.weather.wind;
        for (i, figure) in self.page.figures.iter_mut().enumerate() {
            // Not in step.
            figure.draw(&mut app.layers.actors, time + i as f32 * 0.37, dt, wind.extend(0.0));
        }
        app.renderer.lamps.clear();
        for emitter in &mut self.page.emitters {
            emitter.step(dt, wind, |_, _| None);
            emitter.draw(&mut app.layers.actors);
            app.renderer.lamps.extend(emitter.lamp());
        }
        let screen = app.screen;
        let size = self.page.size;
        // As close as shows all of it, whichever way the window is long.
        let zoom = (10.5 / size.y).min(screen.x / screen.y * 10.5 / size.x);
        let target = at(0.0, 0.0) + Vec3::Z * self.page.middle;
        let camera = Camera { target, screen, zoom, turn: 0.0 };
        let (lantern, moonlight) = match name {
            "rain" | "snow" => ((at(-2.0, -1.4) + Vec3::Z * 0.9, 7.0), 2.4),
            "fire" | "glow" => ((Vec3::ZERO, 0.0), 0.5),
            _ => ((at(-2.0, -5.0) + Vec3::Z * 5.0, 26.0), 1.5),
        };
        Scene { camera, time, lantern, moonlight, ..app.scene(at(0.0, 0.0)) }
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: gallery [people|clips|hands|animals|monsters|things|rain|snow|fire|glow] [--shot <file.ppm> [<width>x<height>]]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut args = args.iter().map(String::as_str).peekable();
    let shown = args.peek().and_then(|name| PAGES.iter().position(|p| p == name));
    if shown.is_some() {
        args.next();
    }
    let mut config = Config { title: "gallery".into(), ..Default::default() };
    let shot = match args.collect::<Vec<_>>()[..] {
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
    let mut gallery = Gallery { shown: shown.unwrap_or(0), turned: true, page: Page::default(), shot };
    app::run(config, move |app| gallery.frame(app))
}
