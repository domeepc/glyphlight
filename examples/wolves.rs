//! One wolf in six coats, each a single `Coat` whose zones comb it: back along the back, down at the belly and legs,
//! long at the ruff and the tail. Escape quits.
//! `--example wolves -- --shot <file.ppm> [<width>x<height>]` saves one frame and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Vec3, vec3};
use glyphlight::hair::{Coat, Kind, PELTS, Zone};
use glyphlight::mesh::Batch;
use glyphlight::mesh::Material::{Cloth, Glow};
use glyphlight::miniquad::KeyCode;
use glyphlight::renderer::Scene;

const MIDDLE: Vec3 = vec3(20.0, 20.0, 0.0);
/// The frame that is saved, once the coats have settled.
const SHOT_FRAME: u64 = 40;
/// The name of each pelt, and how much longer than the rest its ruff is.
const WOLVES: [(&str, f32); 6] =
    [("short", 1.5), ("medium", 1.6), ("long", 1.5), ("shaggy", 1.3), ("medium", 3.6), ("tufted", 1.6)];

/// A place on a wolf: ahead of its middle, to its side and up.
fn on(foot: Vec3, ahead: f32, side: f32, up: f32) -> Vec3 {
    foot + (-RIGHT * ahead + AWAY * side).extend(up)
}

/// The wolf at rest or as it breathes and wags its tail, always of the same shapes in the same order.
fn wolf(b: &mut Batch, foot: Vec3, time: f32) {
    let at = |ahead: f32, side: f32, up: f32| on(foot, ahead, side, up);
    let (hide, pale) = (vec3(0.42, 0.38, 0.35), vec3(0.62, 0.56, 0.48));
    let breath = 1.0 + 0.02 * (time * 2.0).sin();
    let wag = (time * 3.0).sin() * 0.05;
    let body = [
        (at(-0.55, 0.0, 0.84), 0.13),
        (at(-0.35, 0.0, 0.84), 0.19),
        (at(0.0, 0.0, 0.83), 0.19),
        (at(0.35, 0.0, 0.84), 0.24 * breath),
        (at(0.55, 0.0, 0.92), 0.19),
    ];
    b.tube(&body, hide, Cloth);
    b.tube(&[(at(0.42, 0.0, 0.92), 0.2), (at(0.72, 0.0, 1.2), 0.13)], hide, Cloth);
    b.blob(at(0.78, 0.0, 1.27), Vec3::splat(0.14), 0.0, hide, Cloth);
    b.tube(&[(at(0.84, 0.0, 1.24), 0.09), (at(1.08, 0.0, 1.18), 0.045)], pale, Cloth);
    for side in [-1.0, 1.0] {
        b.tube(&[(at(0.72, side * 0.09, 1.36), 0.05), (at(0.69, side * 0.11, 1.52), 0.01)], hide, Cloth);
        for (ahead, back) in [(0.4, 0.0), (-0.42, 0.08)] {
            let leg = |x: f32, up: f32| at(ahead - x, side * 0.12, up);
            b.tube(&[(leg(0.0, 0.8), 0.11), (leg(back * 0.3, 0.45), 0.065), (leg(back, 0.28), 0.045)], hide, Cloth);
            b.tube(&[(leg(back, 0.28), 0.045), (leg(0.0, 0.05), 0.045), (leg(-0.08, 0.04), 0.045)], pale, Cloth);
        }
    }
    let tail = [
        (at(-0.55, 0.0, 0.9), 0.05),
        (at(-0.75, wag, 0.8), 0.07),
        (at(-0.92, wag * 2.0, 0.6), 0.07),
        (at(-1.02, wag * 3.0, 0.42), 0.02),
    ];
    b.tube(&tail, hide, Cloth);
}

/// How a wolf's coat flows over it.
fn zones(foot: Vec3, ruff: f32) -> Vec<Zone> {
    let way = |ahead: f32, up: f32| (-RIGHT * ahead).extend(up);
    let zone = |ahead: f32, side: f32, up: f32, reach: f32, lie: Vec3, length: f32| Zone {
        at: on(foot, ahead, side, up),
        reach,
        lie,
        length,
    };
    let mut all = vec![
        // The muzzle and brow, back from the nose and short.
        zone(1.0, 0.0, 1.2, 0.18, way(-2.5, 0.3), 0.3),
        zone(0.8, 0.0, 1.34, 0.18, way(-2.5, -0.2), 0.45),
        // The ruff, the chest under it, the back and the belly.
        zone(0.54, 0.0, 1.12, 0.3, way(-0.7, -0.3), ruff),
        zone(0.62, 0.0, 0.88, 0.24, way(0.1, -0.9), ruff),
        zone(0.0, 0.0, 1.05, 0.35, way(-2.0, -0.2), 1.0),
        zone(-0.05, 0.0, 0.62, 0.3, way(-0.6, -1.0), 0.9),
        // Along the tail, and bushy.
        zone(-0.72, 0.0, 0.8, 0.16, way(-1.0, -0.8), 1.4),
        zone(-0.95, 0.0, 0.52, 0.2, way(-0.5, -1.2), 1.7),
    ];
    for side in [-1.0, 1.0] {
        all.push(zone(0.7, side * 0.1, 1.48, 0.12, way(-0.2, 2.5), 0.4));
        all.push(zone(0.0, side * 0.2, 0.84, 0.3, way(-1.5, -0.9), 1.0));
        for ahead in [0.4, -0.45] {
            all.push(zone(ahead, side * 0.12, 0.5, 0.2, way(-0.4, -2.0), 0.6));
            all.push(zone(ahead, side * 0.12, 0.12, 0.25, way(0.0, -3.0), 0.25));
        }
    }
    all
}

struct Wolf {
    foot: Vec3,
    coat: Coat,
}

fn wolves() -> Vec<Wolf> {
    let grown = |(i, &(name, ruff)): (usize, &(&str, f32))| {
        let foot = MIDDLE + (RIGHT * ((i % 3) as f32 - 1.0) * 2.6 - AWAY * (i / 3) as f32 * 3.0).extend(0.0);
        let mut rest = Batch::default();
        wolf(&mut rest, foot, 0.0);
        let &(_, fur, clump) = PELTS.iter().find(|p| p.0 == name).unwrap();
        let mut coat = Coat::zoned(&rest, 0, fur, Kind::Hair, &zones(foot, ruff));
        coat.clump = clump;
        Wolf { foot, coat }
    };
    WOLVES.iter().enumerate().map(grown).collect()
}

fn frame(app: &mut App, wolves: &mut [Wolf], shot: Option<&str>) -> Scene {
    if app.frame == 0 {
        app.renderer.look.antialias = true;
        let mut ground = Batch::default();
        ground.sheet(MIDDLE.truncate() - 12.0, 24.0, 24, glyphlight::mesh::Material::Ground, |_| {
            (0.0, vec3(0.10, 0.10, 0.08))
        });
        app.renderer.load_world(&[(MIDDLE.truncate(), ground)]);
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
    let b = &mut app.layers.actors;
    for Wolf { foot, coat } in wolves {
        let from = b.indices.len();
        wolf(b, *foot, time);
        coat.grow_instanced(b, from, dt, RIGHT.extend(0.0) * 0.2);
        for side in [-1.0, 1.0] {
            b.blob(on(*foot, 0.88, side * 0.09, 1.32), Vec3::splat(0.022), 0.0, vec3(1.0, 0.75, 0.2), Glow);
        }
        b.blob(on(*foot, 1.12, 0.0, 1.19), Vec3::splat(0.04), 0.0, vec3(0.05, 0.05, 0.05), Cloth);
        b.blob(foot.with_z(0.02), vec3(0.6, 0.6, 0.012), 0.0, Vec3::ZERO, Glow);
    }
    let screen = app.screen;
    let target = MIDDLE - (AWAY * 1.5).extend(-0.5);
    let camera = Camera { target, screen, zoom: 2.0 * (screen.x / screen.y / 1.7).clamp(0.35, 1.0), turn: 0.0 };
    Scene {
        camera,
        time,
        player: target,
        lantern: (target - (AWAY * 5.0 + RIGHT * 2.0).extend(-3.0), 16.0),
        moonlight: 1.6,
        dread: 0.0,
        memory: 0.0,
        cut_away: 0.0,
        cut: 0,
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: wolves [--shot <file.ppm> [<width>x<height>]]";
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
    let mut wolves = wolves();
    app::run(config, move |app| frame(app, &mut wolves, shot.as_deref()))
}
