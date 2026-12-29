//! A yard for two to eight friends, each with a lantern, who shove the same crates about.
//!
//! `cargo run --example coop -- host [port]` opens it and prints a key. Friends then run
//! `cargo run --example coop -- join <address:port> <key>`. Walk with WASD or the arrows, Escape leaves.
//! `-- --shot <file.ppm> [WxH]` plays both sides on a bad line, saves what the guest sees and exits.
use glyphlight::app::{self, App, Config};
use glyphlight::camera::{AWAY, Camera, RIGHT};
use glyphlight::glam::{Quat, Vec2, Vec3, vec2, vec3};
use glyphlight::mesh::{Batch, Material};
use glyphlight::miniquad::KeyCode;
use glyphlight::net::{Event, HOST, Inputs, Key, Net, Send, Track};
use glyphlight::physics::{Body, BodyId, BodyKind, Physics, STEP, Shape};
use glyphlight::rand::noise;
use glyphlight::renderer::{Lamp, Scene};
use glyphlight::text::{self, Face};
use std::collections::{BTreeMap, VecDeque};
use std::error::Error;

/// Raise it when the messages or the rules change, so that only like meets like.
const VERSION: u64 = 1;
const PORT: u16 = 7777;
const FRIENDS: usize = 7;
const MIDDLE: Vec2 = Vec2::new(64.0, 64.0);
/// How far from the middle one can walk.
const YARD: f32 = 5.0;
const HALF: f32 = 0.36;
/// Where the crates stand at first: right, away and up.
const CRATES: [(f32, f32, f32); 6] =
    [(-0.4, 0.2, 0.0), (-0.4, 0.2, 0.73), (0.4, 0.2, 0.0), (0.4, 0.2, 0.73), (0.0, 0.2, 1.46), (2.2, -1.4, 0.0)];
/// The host tells where everything is on every third tick, 20 times a second.
const TELL: u32 = 3;
/// A guest sends again what is not confirmed, so that a lost packet costs nothing. Half a second is enough.
const AGAIN: usize = 30;
/// The frame `--shot` saves.
const SHOT_FRAME: u64 = 300;

/// One tick's walk over the ground in 127ths: in whole numbers, so that both sides reckon with the same.
type Step = [i8; 2];

/// The rule of walking, the same for the host and for a guest who does not wait for it.
fn walk(at: Vec2, step: Step) -> Vec2 {
    let way = vec2(step[0] as f32, step[1] as f32) / 127.0;
    MIDDLE + (at + way.clamp_length_max(1.0) * 2.8 * STEP - MIDDLE).clamp_length_max(YARD)
}

fn start(peer: u32) -> Vec2 {
    MIDDLE + RIGHT * (if peer.is_multiple_of(2) { -2.6 } else { 2.6 }) - AWAY * (0.9 + (peer / 2) as f32 * 0.8)
}

/// Takes numbers off the front of a message, None when it is too short: what comes over the network is never trusted.
fn take<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    let (first, rest) = bytes.split_first_chunk()?;
    *bytes = rest;
    Some(*first)
}

fn floats<const N: usize>(bytes: &mut &[u8]) -> Option<[f32; N]> {
    let mut all = [0.0; N];
    for x in &mut all {
        *x = f32::from_le_bytes(take(bytes)?);
    }
    all.iter().all(|x| x.is_finite()).then_some(all)
}

struct Player {
    peer: u32,
    at: Vec2,
    body: BodyId,
    /// The last step of its guest that was done, and those that came but were not.
    done: u32,
    steps: VecDeque<Step>,
}

/// Everything as it is, by the one who decides.
struct Host {
    net: Net,
    physics: Physics,
    crates: Vec<BodyId>,
    players: Vec<Player>,
    tick: u32,
}

impl Host {
    fn new(net: Net) -> Self {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        physics.add_mesh(&yard());
        let rotation = Quat::from_rotation_z(RIGHT.to_angle());
        let crates = CRATES.map(|(right, away, up)| {
            let position = (MIDDLE + RIGHT * right + AWAY * away).extend(HALF + 0.01 + up);
            let shape = Shape::Block(Vec3::splat(HALF));
            physics.add(&Body { shape, position, rotation, density: 0.15, ..Default::default() })
        });
        let mut host = Self { net, physics, crates: crates.to_vec(), players: Vec::new(), tick: 0 };
        host.enter(HOST);
        host
    }

    fn enter(&mut self, peer: u32) {
        let at = start(peer);
        let shape = Shape::Capsule { half: 0.5, radius: 0.35 };
        let body =
            Body { kind: BodyKind::Kinematic, shape, position: at.extend(0.9), density: 8.0, ..Default::default() };
        let body = self.physics.add(&body);
        self.players.push(Player { peer, at, body, done: 0, steps: VecDeque::new() });
    }

    fn hear(&mut self) {
        self.net.update();
        while let Some(event) = self.net.next() {
            match event {
                Event::Joined { peer, .. } => {
                    self.enter(peer);
                    self.say(&format!("Friend {peer} came in."));
                }
                Event::Left { peer, why } => {
                    for gone in self.players.extract_if(.., |p| p.peer == peer) {
                        self.physics.remove(gone.body);
                    }
                    self.say(&format!("Friend {peer} is gone: {why:?}."));
                }
                Event::Message { peer, bytes } => {
                    if let Some(player) = self.players.iter_mut().find(|p| p.peer == peer) {
                        steps_of(&bytes, player);
                    }
                }
            }
        }
    }

    /// Tells every guest something that must not be missed.
    fn say(&mut self, words: &str) {
        println!("{words}");
        for player in &self.players[1..] {
            self.net.send(player.peer, words.as_bytes(), Send::Surely);
        }
    }

    fn step(&mut self, mine: Step) {
        self.players[0].steps.push_back(mine);
        for player in &mut self.players {
            // One a tick, as nobody walks faster than others. Two when they pile up, or the lag would stay.
            for _ in 0..if player.steps.len() > 6 { 2 } else { 1 } {
                let Some(step) = player.steps.pop_front() else { break };
                player.at = walk(player.at, step);
                player.done += 1;
            }
            self.physics.move_to(player.body, player.at.extend(0.9));
        }
        self.physics.step(STEP);
        self.tick += 1;
        if self.tick.is_multiple_of(TELL) {
            self.tell();
        }
    }

    /// The whole state to each guest: small enough here for one packet.
    fn tell(&mut self) {
        let mut state = vec![self.players.len() as u8];
        for player in &self.players {
            state.extend(player.peer.to_le_bytes());
            state.extend(player.at.to_array().into_iter().flat_map(f32::to_le_bytes));
        }
        for (at, turn) in self.crates() {
            state.extend(at.to_array().into_iter().chain(turn.to_array()).flat_map(f32::to_le_bytes));
        }
        for player in &self.players[1..] {
            // The tag tells it from words. Then the time, who the guest is and which of its steps are done.
            let mut bytes = vec![0];
            bytes.extend((self.tick as f64 * STEP as f64).to_le_bytes());
            bytes.extend(player.peer.to_le_bytes());
            bytes.extend(player.done.to_le_bytes());
            bytes.extend(&state);
            self.net.send(player.peer, &bytes, Send::Once);
        }
    }

    fn crates(&self) -> Vec<(Vec3, Quat)> {
        self.crates.iter().filter_map(|&id| self.physics.transform(id)).collect()
    }
}

/// The number of the first step, then the steps. Those that came before are passed over.
fn steps_of(mut bytes: &[u8], player: &mut Player) {
    let Some(first) = take(&mut bytes).map(u32::from_le_bytes) else { return };
    let next = player.done + player.steps.len() as u32 + 1;
    // Unless some are missing still: they are sent again.
    if first > next {
        return;
    }
    for step in bytes.as_chunks::<2>().0.iter().skip((next - first) as usize) {
        // Beyond a second's worth someone runs a faster clock than ours.
        if player.steps.len() < 60 {
            player.steps.push_back(step.map(|b| b as i8));
        }
    }
}

/// What a guest knows, and its own figure, which does not wait for the host.
struct Guest {
    net: Net,
    /// Which player this is, once the host has said.
    me: Option<u32>,
    at: Vec2,
    steps: Inputs<Step>,
    others: BTreeMap<u32, Track>,
    crates: [Track; CRATES.len()],
    words: String,
}

impl Guest {
    fn new(net: Net) -> Self {
        let words = "Knocking...".into();
        let (steps, others, crates) = Default::default();
        Self { net, me: None, at: MIDDLE, steps, others, crates, words }
    }

    fn hear(&mut self) {
        self.net.update();
        while let Some(event) = self.net.next() {
            match event {
                Event::Joined { .. } => self.words = "You are in.".into(),
                Event::Left { why, .. } => {
                    self.words = format!("The host is gone: {why:?}. Check the address, the key and the version.");
                }
                Event::Message { bytes, .. } => match bytes.split_first() {
                    Some((0, state)) => {
                        // A message that makes no sense is dropped where the sense ends.
                        let _ = self.learn(state);
                    }
                    // Text the font has: the engine draws no other.
                    _ => {
                        self.words =
                            bytes.iter().map(|&b| if (32..127).contains(&b) { b as char } else { '?' }).collect()
                    }
                },
            }
        }
    }

    fn learn(&mut self, mut state: &[u8]) -> Option<()> {
        let state = &mut state;
        let time = f64::from_le_bytes(take(state)?);
        let me = u32::from_le_bytes(take(state)?);
        let done = u32::from_le_bytes(take(state)?);
        let [count] = take(state)?;
        let mut here = Vec::new();
        for _ in 0..count {
            let peer = u32::from_le_bytes(take(state)?);
            let at = Vec2::from(floats(state)?);
            here.push(peer);
            if peer != me {
                self.others.entry(peer).or_default().push(time, at.extend(0.0), Quat::IDENTITY);
                continue;
            }
            // Older news than was had already would set the figure back.
            if self.me.is_some() && self.steps.iter().next().is_some_and(|(first, _)| done + 1 < first) {
                continue;
            }
            self.me = Some(me);
            self.steps.confirm(done);
            self.at = self.steps.iter().fold(at, |at, (_, &step)| walk(at, step));
        }
        self.others.retain(|peer, _| here.contains(peer));
        for track in &mut self.crates {
            let [x, y, z, i, j, k, w] = floats(state)?;
            track.push(time, vec3(x, y, z), Quat::from_xyzw(i, j, k, w).normalize());
        }
        Some(())
    }

    fn step(&mut self, mine: Step) {
        if self.me.is_none() {
            return;
        }
        self.steps.push(mine);
        self.at = walk(self.at, mine);
        let mut bytes = Vec::new();
        for (number, step) in self.steps.iter().take(AGAIN) {
            if bytes.is_empty() {
                bytes.extend(number.to_le_bytes());
            }
            bytes.extend(step.map(|b| b as u8));
        }
        self.net.send(HOST, &bytes, Send::Once);
    }
}

/// How a figure is seen to move, from where it was last frame.
#[derive(Default)]
struct Gait {
    at: Vec2,
    facing: Vec2,
    stride: f32,
}

struct Game {
    host: Option<Host>,
    guest: Option<Guest>,
    gaits: BTreeMap<u32, Gait>,
    backlog: f32,
}

impl Game {
    fn frame(&mut self, app: &mut App, shot: Option<&str>) -> Scene {
        if app.closing {
            // Tells the others at once. Not every system drops what it ran.
            (self.host, self.guest) = (None, None);
            return seen(app, MIDDLE, Vec3::ZERO);
        }
        if app.frame == 0 {
            app.renderer.look.antialias = true;
            app.renderer.load_world(&[(MIDDLE, yard())]);
        }
        if app.key_pressed(KeyCode::Escape) {
            app.quit();
        }
        let held = |keys: [KeyCode; 2]| keys.iter().any(|&k| app.key_down(k)) as i32 as f32;
        let steer = vec2(
            held([KeyCode::D, KeyCode::Right]) - held([KeyCode::A, KeyCode::Left]),
            held([KeyCode::W, KeyCode::Up]) - held([KeyCode::S, KeyCode::Down]),
        ) + app.pad.stick;
        let (mut hosts, mut guests) = (steer, steer);
        if let Some(file) = shot {
            // The host walks into the crates while the guest comes nearer.
            hosts = if (100..200).contains(&app.frame) { vec2(1.0, 0.45) } else { Vec2::ZERO };
            guests = if (100..150).contains(&app.frame) { vec2(-0.4, -1.0) } else { Vec2::ZERO };
            if app.frame == SHOT_FRAME {
                app.save_frame(file);
                app.quit();
            }
        }
        let step = |steer: Vec2| {
            let way = (RIGHT * steer.x + AWAY * steer.y).clamp_length_max(1.0) * 127.0;
            [way.x as i8, way.y as i8]
        };

        self.host.iter_mut().for_each(Host::hear);
        self.guest.iter_mut().for_each(Guest::hear);
        self.backlog += app.dt;
        while self.backlog >= STEP {
            self.backlog -= STEP;
            self.host.iter_mut().for_each(|h| h.step(step(hosts)));
            self.guest.iter_mut().for_each(|g| g.step(step(guests)));
        }
        self.host.iter_mut().for_each(|h| h.net.flush());
        self.guest.iter_mut().for_each(|g| g.net.flush());

        // With both sides here, as for `--shot`, the guest's view is shown.
        let (me, figures, crates, words) = if let Some(guest) = &mut self.guest {
            let mut figures: Vec<_> = guest.me.map(|me| (me, guest.at)).into_iter().collect();
            for (&peer, track) in &mut guest.others {
                figures.extend(track.step(app.dt).map(|(at, _)| (peer, at.truncate())));
            }
            let crates = guest.crates.iter_mut().filter_map(|t| t.step(app.dt)).collect();
            (guest.at, figures, crates, guest.words.clone())
        } else if let Some(host) = &self.host {
            let figures = host.players.iter().map(|p| (p.peer, p.at)).collect();
            (host.players[0].at, figures, host.crates(), format!("{} here", host.players.len()))
        } else {
            return seen(app, MIDDLE, Vec3::ZERO);
        };
        self.gaits.retain(|peer, _| figures.iter().any(|f| f.0 == *peer));
        self.draw(app, me, &figures, &crates, &words)
    }

    fn draw(
        &mut self,
        app: &mut App,
        me: Vec2,
        figures: &[(u32, Vec2)],
        crates: &[(Vec3, Quat)],
        words: &str,
    ) -> Scene {
        let b = &mut app.layers.actors;
        for &(at, turn) in crates {
            let first = b.vertices.len();
            b.block(Vec3::ZERO, Vec3::splat(HALF), 0.0, vec3(0.55, 0.36, 0.18), Material::Wood);
            for v in &mut b.vertices[first..] {
                v.pos = turn * v.pos + at;
                v.normal = turn * v.normal;
            }
            b.blob(at.with_z(0.02), vec3(0.47, 0.47, 0.012), 0.0, Vec3::ZERO, Material::Glow);
        }
        app.renderer.lamps.clear();
        let mut lantern = me.extend(1.0);
        for &(peer, at) in figures {
            let gait = self.gaits.entry(peer).or_insert(Gait { at, facing: -AWAY, stride: 0.0 });
            let moved = at - gait.at;
            if moved.length() > 0.004 {
                gait.facing = gait.facing.lerp(moved.normalize(), 0.3).normalize_or(moved.normalize());
                gait.stride += moved.length() * 3.4;
            }
            gait.at = at;
            let light = figure(b, at, gait, peer);
            if at == me {
                lantern = light;
            } else {
                app.renderer.lamps.push(Lamp { at: light, radius: 8.0, color: vec3(2.0, 1.25, 0.6) });
            }
        }
        let screen = app.screen;
        let size = (screen.x * 0.03).min(24.0);
        for (i, line) in text::wrap(words, Face::Title, size, screen.x * 0.8).iter().enumerate() {
            let at = vec2(screen.x * 0.5, screen.y * 0.09 - i as f32 * size * 1.2);
            text::print_centred(&mut app.layers.ui, at - 2.0, Face::Title, size, Vec3::ZERO, line);
            text::print_centred(&mut app.layers.ui, at, Face::Title, size, vec3(0.85, 0.8, 0.68), line);
        }
        seen(app, me, lantern)
    }
}

fn seen(app: &App, me: Vec2, lantern: Vec3) -> Scene {
    let screen = app.screen;
    Scene {
        camera: Camera {
            target: MIDDLE.extend(0.7),
            screen,
            zoom: 1.35 * (screen.x / screen.y / 1.6).clamp(0.5, 1.0),
            turn: 0.0,
        },
        time: app.time,
        player: me.extend(0.0),
        lantern: (lantern, 9.0),
        moonlight: 1.1,
        dread: 0.0,
        memory: 0.0,
        cut_away: 1.0,
        cut: 0,
    }
}

/// Models someone and gives where the lantern in their hand is.
fn figure(b: &mut Batch, at: Vec2, gait: &Gait, peer: u32) -> Vec3 {
    const COATS: [Vec3; 4] =
        [vec3(0.85, 0.16, 0.10), vec3(0.15, 0.45, 0.85), vec3(0.25, 0.65, 0.25), vec3(0.75, 0.6, 0.15)];
    let coat = COATS[peer as usize % COATS.len()];
    let foot = at.extend(0.0);
    let up = |z: f32| foot + Vec3::Z * z;
    let (ahead, side) = (gait.facing.extend(0.0), gait.facing.perp().extend(0.0));
    for way in [-1.0, 1.0] {
        let swing = ahead * (gait.stride.sin() * way * 0.35);
        let hip = up(0.8) + side * way * 0.14;
        b.tube(&[(hip, 0.13), (up(0.02) + side * way * 0.17 + swing, 0.09)], vec3(0.22, 0.24, 0.36), Material::Cloth);
        let shoulder = up(1.38) + side * way * 0.3;
        b.tube(
            &[(shoulder, 0.1), (shoulder + side * way * 0.14 - swing * 0.6 - Vec3::Z * 0.55, 0.07)],
            coat,
            Material::Cloth,
        );
    }
    b.tube(&[(up(0.75), 0.24), (up(1.42), 0.3)], coat, Material::Cloth);
    b.blob(up(1.7), vec3(0.2, 0.2, 0.23), 0.0, vec3(0.85, 0.62, 0.45), Material::Flesh);
    b.blob(up(1.86) - ahead * 0.04, vec3(0.23, 0.23, 0.15), 0.0, coat * 0.6, Material::Cloth);
    b.blob(up(0.02), vec3(0.42, 0.42, 0.012), 0.0, Vec3::ZERO, Material::Glow);
    let lantern = up(0.96) - side * 0.5 + ahead * 0.3;
    b.blob(lantern, Vec3::splat(0.11), 0.0, vec3(1.0, 0.72, 0.3), Material::Glow);
    lantern
}

fn yard() -> Batch {
    let mut b = Batch::default();
    b.sheet(MIDDLE - 20.0, 40.0, 80, Material::Ground, |p| {
        let slab = Vec3::splat(0.2 + 0.14 * noise(p * 1.6)) * vec3(1.05, 1.0, 0.9);
        let soil = vec3(0.13, 0.20, 0.16).lerp(vec3(0.24, 0.21, 0.14), noise(p * 0.4));
        (0.0, if (p - MIDDLE).length() + noise(p * 0.9) < 6.0 { slab } else { soil })
    });
    // A kerb keeps what is shoved from leaving.
    for i in 0..44 {
        let angle = i as f32 / 44.0 * std::f32::consts::TAU;
        let at = (MIDDLE + Vec2::from_angle(angle) * 5.8).extend(0.15);
        b.block(at, vec3(0.16, 0.38, 0.2), angle, Vec3::splat(0.24 + 0.1 * noise(at.truncate())), Material::Stone);
    }
    b
}

fn main() -> Result<(), Box<dyn Error>> {
    const USAGE: &str = "usage: coop host [port] | join <address:port> <key> | --shot <file.ppm> [<width>x<height>]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut config = Config { title: "coop".into(), ..Default::default() };
    let (mut host, mut guest, mut shot) = (None, None, None);
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["host", ref rest @ ..] if rest.len() <= 1 => {
            let port = rest.first().map_or(Ok(PORT), |p| p.parse()).map_err(|_| USAGE)?;
            let key = Key::random();
            host = Some(Net::host(port, &key, VERSION, FRIENDS)?);
            println!("Friends join with: join <your address>:{port} {key}");
        }
        ["join", address, key] => guest = Some(Net::join(address, &key.parse()?, VERSION, b"")?),
        ["--shot", file, ref rest @ ..] if rest.len() <= 1 => {
            if let Some(size) = rest.first() {
                let (w, h) = size.split_once('x').ok_or(USAGE)?;
                (config.width, config.height) = (w.parse().map_err(|_| USAGE)?, h.parse().map_err(|_| USAGE)?);
            }
            config.resizable = false;
            let key = Key::random();
            let mut one = Net::host(0, &key, VERSION, FRIENDS)?;
            let mut other = Net::join(&format!("127.0.0.1:{}", one.port()), &key, VERSION, b"")?;
            one.worsen(0.05, 0.05);
            other.worsen(0.05, 0.05);
            (host, guest, shot) = (Some(one), Some(other), Some(file.to_string()));
        }
        _ => return Err(USAGE.into()),
    }
    let (host, guest) = (host.map(Host::new), guest.map(Guest::new));
    let mut game = Game { host, guest, gaits: BTreeMap::new(), backlog: 0.0 };
    Ok(app::run(config, move |app| game.frame(app, shot.as_deref()))?)
}
