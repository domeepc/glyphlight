//! Every haircut of `hair::CUTS` and every beard of `hair::BEARDS`, on heads that turn. Space turns the
//! page, Escape quits.
//! `--example hair -- [2] --shot <file.ppm> [<width>x<height>]` saves one frame and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Quat, Vec3, vec3};
use glyphlight::hair::{BEARDS, CUTS, Cut, Hair};
use glyphlight::mesh::Material::{Cloth, Flesh};
use glyphlight::miniquad::KeyCode;
use glyphlight::renderer::Scene;

/// Heads to a row.
const ROW: usize = 5;
/// Heads to a page.
const PAGE: usize = 20;
/// The frame that is saved, once the hair has come to rest.
const SHOT_FRAME: u64 = 60;
const HEAD: Vec3 = vec3(0.32, 0.32, 0.4);

fn frame(app: &mut App, heads: &mut [Vec<Hair>], page: &mut usize, shot: Option<&str>) -> Scene {
    if app.frame == 0 {
        app.renderer.look.antialias = true;
    }
    let (mut dt, mut time) = (app.dt, app.time);
    if let Some(file) = shot {
        (dt, time) = (1.0 / 60.0, 0.0);
        if app.frame == SHOT_FRAME {
            app.save_frame(file);
            app.quit();
        }
    }
    if app.key_pressed(KeyCode::Escape) {
        app.quit();
    }
    if app.key_pressed(KeyCode::Space) {
        *page = (*page + 1) % heads.len().div_ceil(PAGE);
    }
    let heads = heads.chunks_mut(PAGE).nth(*page).unwrap();
    let rows = heads.len().div_ceil(ROW);
    let middle = vec3(20.0, 20.0, 0.0);
    for (i, hairs) in heads.iter_mut().enumerate() {
        let (across, down) = ((i % ROW) as f32 - (ROW - 1) as f32 * 0.5, (i / ROW) as f32);
        let head = middle + RIGHT.extend(0.0) * across * 1.7 + Vec3::Z * (1.2 + (rows as f32 - 1.0 - down) * 2.0);
        // Three quarters on, and slowly round.
        let turn = Quat::from_rotation_z(0.6 + (time * 0.5).sin() * 2.0);
        let b = &mut app.layers.actors;
        let up = |z: f32| head + Vec3::Z * z;
        let skin = vec3(0.80, 0.55, 0.42);
        b.blob(head, HEAD, 0.0, skin, Flesh);
        b.tube(&[(up(-0.7), 0.15), (up(-0.3), 0.15)], skin, Flesh);
        let side = turn * RIGHT.extend(0.0);
        let shoulders = [(up(-0.75) - side * 0.35, 0.16), (up(-0.68), 0.2), (up(-0.75) + side * 0.35, 0.16)];
        b.tube(&shoulders, vec3(0.20, 0.30, 0.42), Cloth);
        let face = turn * -AWAY.extend(0.0);
        for s in [-1.0, 1.0] {
            b.blob(head + face * 0.3 + side * s * 0.12, Vec3::splat(0.036), 0.0, vec3(0.05, 0.04, 0.04), Cloth);
            b.blob(head + side * s * 0.32 - Vec3::Z * 0.04, vec3(0.05, 0.05, 0.08), 0.0, skin, Flesh);
        }
        b.blob(head + face * 0.32 - Vec3::Z * 0.09, vec3(0.05, 0.05, 0.07), 0.0, skin, Flesh);
        for (n, hair) in hairs.iter_mut().enumerate() {
            hair.step(dt, head, turn, Vec3::ZERO, &shoulders);
            // The beard darker, to tell it from the face.
            let shade = if n == 0 { 1.0 } else { 0.25 };
            hair.draw(b, vec3(0.30, 0.13, 0.05) * shade, vec3(0.75, 0.38, 0.14) * shade, Cloth);
        }
    }
    let screen = app.screen;
    let zoom = (1.35 * (screen.x / screen.y / 1.2).min(1.0)).max(0.3);
    let target = middle + Vec3::Z * (rows as f32 + 0.1);
    let camera = Camera { target, screen, zoom, turn: 0.0 };
    Scene {
        camera,
        time,
        player: target,
        lantern: (target - AWAY.extend(0.0) * 5.0 - RIGHT.extend(0.0) * 3.0 + Vec3::Z, 16.0),
        moonlight: 1.6,
        dread: 0.0,
        memory: 0.0,
        cut_away: 0.0,
        cut: 0,
    }
}

fn main() -> Result<(), &'static str> {
    const USAGE: &str = "usage: hair [2] [--shot <file.ppm> [<width>x<height>]]";
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut page = 0;
    if args.first().is_some_and(|a| a == "2") {
        page = 1;
        args.remove(0);
    }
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
    let face = -AWAY.extend(0.0);
    let cut = |cut: &Cut| Hair::cut(HEAD, face, cut, 90);
    let beards = BEARDS.iter().map(|(_, beard)| vec![cut(&CUTS[0].1), Hair::beard(HEAD, face, beard, 60)]);
    let mut heads: Vec<Vec<Hair>> = CUTS.iter().map(|(_, c)| vec![cut(c)]).chain(beards).collect();
    app::run(config, move |app| frame(app, &mut heads, &mut page, shot.as_deref()))
}
