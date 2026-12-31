//! How a head of hair is cut and tied, and where each of its locks then lies: along the head as far as it goes, and
//! down from there. `hair::Hair` lets what hangs swing, and draws it.
use crate::rand::Rng;
use glam::Vec3;
use std::f32::consts::TAU;

/// How hair is gathered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    Loose,
    Tail,
    Bun,
    Braid,
}

/// A haircut, the same for a head of any size. Start from one of `CUTS`, or the default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    /// How far it reaches from the crown, over the head and down, in heights of the head. Of tied hair, how long the
    /// tail or braid is. 0 is shaved.
    pub length: f32,
    /// How far it comes down the forehead: 0 is combed back, 1 to the eyes.
    pub fringe: f32,
    /// Where it is parted: -1 at one ear, 0 in the middle, 1 at the other. None falls every way from the crown.
    pub part: Option<f32>,
    /// How far it stands off the head, 0 to 1.
    pub volume: f32,
    /// 0 is combed, 1 goes every way.
    pub messy: f32,
    /// 0 is straight, 0.3 wavy, 1 ringlets.
    pub curl: f32,
    pub tie: Tie,
    /// Where it is tied, 0 at the nape to 1 on the crown.
    pub knot: f32,
    /// How many tails, buns or braids, 1 to 12, spread from behind one ear to behind the other.
    pub tails: u32,
    /// How far round to a side they sit: -1 at one ear, 0 behind, 1 at the other.
    pub aside: f32,
    /// Only the upper half is tied, and the rest hangs loose to the same length.
    pub half: bool,
    /// How long the sides and the back are, of `length`, 0 to 1. What is shorter than the rest is not tied, and 0 is shaved.
    pub sides: f32,
    pub back: f32,
    /// How far from the middle the top goes and the sides begin, 0 to 1 at the ears: 0.6 for an undercut, 0.2 for a crest.
    pub top: f32,
    /// 0 lies along the head, 1 stands straight out of it and holds. Of loose hair.
    pub up: f32,
    /// How far the hairline has gone back from the forehead: 0 not at all, 1 to the crown.
    pub hairline: f32,
}

const PLAIN: Cut = Cut {
    length: 0.75,
    fringe: 0.5,
    part: None,
    volume: 0.3,
    messy: 0.15,
    curl: 0.0,
    tie: Tie::Loose,
    knot: 0.5,
    tails: 1,
    aside: 0.0,
    half: false,
    sides: 1.0,
    back: 1.0,
    top: 0.6,
    up: 0.0,
    hairline: 0.0,
};

impl Default for Cut {
    fn default() -> Self {
        PLAIN
    }
}

/// Cuts to start from, by name.
pub const CUTS: [(&str, Cut); 30] = [
    ("short", Cut { length: 0.6, fringe: 0.45, messy: 0.2, ..PLAIN }),
    ("messy", Cut { length: 0.65, fringe: 0.55, volume: 0.5, messy: 0.9, ..PLAIN }),
    ("parted", Cut { length: 0.7, fringe: 0.4, part: Some(0.35), volume: 0.4, ..PLAIN }),
    ("topknot", Cut { length: 0.35, fringe: 0.4, tie: Tie::Bun, knot: 1.0, volume: 0.15, ..PLAIN }),
    ("samurai", Cut { length: 0.9, fringe: 0.0, tie: Tie::Tail, knot: 0.85, volume: 0.1, messy: 0.0, ..PLAIN }),
    ("bun", Cut { length: 0.3, fringe: 0.0, tie: Tie::Bun, knot: 0.8, volume: 0.1, messy: 0.0, ..PLAIN }),
    ("shaved", Cut { length: 0.0, fringe: 0.0, volume: 0.0, ..PLAIN }),
    ("long", Cut { length: 1.6, fringe: 0.0, part: Some(0.0), ..PLAIN }),
    ("bob", Cut { length: 1.05, fringe: 0.7, volume: 0.5, messy: 0.0, ..PLAIN }),
    ("tied", Cut { length: 1.1, fringe: 0.6, tie: Tie::Tail, knot: 0.3, ..PLAIN }),
    ("low bun", Cut { length: 0.35, fringe: 0.5, tie: Tie::Bun, knot: 0.1, ..PLAIN }),
    ("braid", Cut { length: 1.4, fringe: 0.6, tie: Tie::Braid, knot: 0.1, ..PLAIN }),
    ("double braid", Cut { length: 1.2, fringe: 0.6, tie: Tie::Braid, knot: 0.0, tails: 2, ..PLAIN }),
    ("half up", Cut { length: 1.5, fringe: 0.5, tie: Tie::Tail, knot: 0.7, half: true, ..PLAIN }),
    ("updo", Cut { length: 0.5, fringe: 0.4, tie: Tie::Bun, knot: 0.65, volume: 0.6, ..PLAIN }),
    ("straight", Cut { length: 0.95, fringe: 0.7, messy: 0.0, ..PLAIN }),
    ("wavy", Cut { length: 1.0, fringe: 0.5, volume: 0.45, curl: 0.3, ..PLAIN }),
    ("curly", Cut { length: 0.95, fringe: 0.5, volume: 0.7, messy: 0.4, curl: 1.0, ..PLAIN }),
    ("thick", Cut { length: 1.0, fringe: 0.6, volume: 1.0, messy: 0.35, ..PLAIN }),
    ("slicked", Cut { length: 0.9, fringe: 0.0, volume: 0.15, messy: 0.0, ..PLAIN }),
    ("undercut", Cut { length: 0.6, fringe: 0.0, volume: 0.6, sides: 0.0, back: 0.0, ..PLAIN }),
    ("fade", Cut { length: 0.5, fringe: 0.3, sides: 0.25, back: 0.25, up: 0.3, ..PLAIN }),
    ("mohawk", Cut { length: 0.45, messy: 0.0, sides: 0.0, top: 0.2, up: 1.0, ..PLAIN }),
    ("spiky", Cut { length: 0.3, messy: 0.6, up: 1.0, ..PLAIN }),
    ("afro", Cut { length: 0.35, volume: 1.0, messy: 0.5, curl: 1.0, up: 1.0, ..PLAIN }),
    ("receding", Cut { length: 0.6, fringe: 0.0, volume: 0.15, hairline: 0.8, ..PLAIN }),
    ("side tail", Cut { length: 1.0, fringe: 0.5, tie: Tie::Tail, knot: 0.4, aside: 0.8, ..PLAIN }),
    ("pigtails", Cut { length: 0.8, fringe: 0.6, tie: Tie::Tail, knot: 0.45, tails: 2, ..PLAIN }),
    ("space buns", Cut { length: 0.2, fringe: 0.5, tie: Tie::Bun, knot: 0.7, tails: 2, ..PLAIN }),
    ("box braids", Cut { length: 1.3, fringe: 0.0, tie: Tie::Braid, knot: 0.4, tails: 9, ..PLAIN }),
];

/// Hair on a face, for a head of any size. Start from one of `BEARDS`, or the default. It goes with any `Cut`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beard {
    /// How long it is at the chin, in heights of the head. It is shorter towards the ears.
    pub length: f32,
    /// Whether it grows on the chin.
    pub chin: bool,
    /// How far it goes up the jaw: 0 not at all, 1 to the hair at the ears.
    pub cheeks: f32,
    /// How long the moustache is to each side, in heights of the head. 0 is none, and above 0.25 its ends hang.
    pub moustache: f32,
    /// How far it stands off the face, 0 to 1.
    pub volume: f32,
    /// 0 is combed, 1 goes every way.
    pub messy: f32,
    /// 0 is straight, 0.3 wavy, 1 ringlets.
    pub curl: f32,
}

const FULL: Beard = Beard { length: 0.3, chin: true, cheeks: 1.0, moustache: 0.2, volume: 0.3, messy: 0.2, curl: 0.0 };

impl Default for Beard {
    fn default() -> Self {
        FULL
    }
}

/// Beards to start from, by name.
pub const BEARDS: [(&str, Beard); 6] = [
    ("stubble", Beard { length: 0.03, moustache: 0.12, volume: 0.0, messy: 0.0, ..FULL }),
    ("moustache", Beard { chin: false, cheeks: 0.0, moustache: 0.35, ..FULL }),
    ("goatee", Beard { length: 0.25, cheeks: 0.0, moustache: 0.18, ..FULL }),
    ("sideburns", Beard { length: 0.15, chin: false, moustache: 0.0, ..FULL }),
    ("full", FULL),
    ("long", Beard { length: 1.0, moustache: 0.4, curl: 0.2, ..FULL }),
];

impl Beard {
    /// One of `BEARDS`.
    pub fn named(name: &str) -> Option<Self> {
        BEARDS.iter().find(|b| b.0 == name).map(|b| b.1)
    }
}

impl Cut {
    /// One of `CUTS`.
    pub fn named(name: &str) -> Option<Self> {
        CUTS.iter().find(|c| c.0 == name).map(|c| c.1)
    }
}

/// Where a lock lies at rest, measured from the middle of the head as it is unturned.
pub(crate) struct Laid {
    pub path: Vec<Vec3>,
    /// The last joint the head carries. What comes after it hangs.
    pub free: usize,
    /// What its strands lie round.
    pub middle: Vec3,
    /// How wide it is at its root and at its end, of the hair's `spread`.
    pub wide: (f32, f32),
    /// Three strands wound about one another.
    pub plait: bool,
    /// How bright its end is: dark where it goes in under a knot.
    pub end: f32,
    /// It stands out of the head, so that is no way across it.
    pub stands: bool,
}

/// An ellipsoid of a head, which looks along `face`.
#[derive(Clone, Copy)]
pub(crate) struct Skull {
    pub radii: Vec3,
    face: Vec3,
}

/// The part of `v` that lies flat on a ball at `at`.
fn flat(v: Vec3, at: Vec3) -> Vec3 {
    v - at * v.dot(at)
}

impl Skull {
    pub fn new(radii: Vec3, face: Vec3) -> Self {
        Self { radii, face: face.with_z(0.0).normalize_or(Vec3::X) }
    }

    pub fn size(&self) -> f32 {
        self.radii.min_element()
    }

    /// Out of the head at `p`. Below its widest it stays level, for what hangs there does not turn in under the chin.
    pub fn out(&self, p: Vec3) -> Vec3 {
        let n = p / (self.radii * self.radii);
        n.with_z(n.z.max(0.0)).normalize_or(-self.face)
    }

    /// `p`, or if that is nearer than `lift` the place above it that is not.
    pub fn clear(&self, p: Vec3, lift: f32) -> Vec3 {
        let radii = self.radii + lift;
        let q = p / radii;
        if q.length_squared() < 1.0 { q.normalize_or(Vec3::Z) * radii } else { p }
    }

    /// Whether hair grows there: over the crown, sides and back, down to the nape.
    fn hairy(&self, d: Vec3, hairline: f32) -> bool {
        // The crown itself always has some, or `cap` would have nowhere to begin.
        d.z > -0.35 && d.dot(self.face) < 0.1 + (0.85 - 0.9 * hairline) * d.z.max(0.0)
    }

    /// How long hair is there, of the cut's length.
    fn share(&self, d: Vec3, cut: &Cut) -> f32 {
        if d.dot(self.side()).abs() > cut.top {
            cut.sides
        } else if d.z < 0.45 && d.dot(self.face) < 0.0 {
            cut.back
        } else {
            1.0
        }
    }

    /// Whether a beard grows there: on the chin below the mouth, and along the jaw up to the ears.
    fn bearded(&self, d: Vec3, beard: &Beard) -> bool {
        let aside = d.dot(self.side()).abs();
        if d.z < -0.85 || d.dot(self.face) < 0.05 {
            false
        } else if aside < 0.35 {
            beard.chin && d.z < -0.47
        } else {
            aside < 0.35 + 0.65 * beard.cheeks && d.z < -0.4 + (aside - 0.35) * 0.65
        }
    }

    /// Whether that is on the forehead or the face.
    fn bare(&self, d: Vec3) -> bool {
        d.z < 0.72 && d.dot(self.face) > 0.6 * (1.0 - d.z * d.z).max(0.0).sqrt()
    }

    fn side(&self) -> Vec3 {
        self.face.cross(Vec3::Z)
    }

    /// The silhouette beneath the locks: rings from the crown to the hairline, a corner and the way out of it each.
    pub fn cap(&self, rings: usize, around: usize, lift: f32, hairline: f32) -> Vec<Vec3> {
        let edge = |a: f32| {
            let at = |down: f32| {
                let level = self.face * a.cos() + self.side() * a.sin();
                level * down.sin() + Vec3::Z * down.cos()
            };
            // The hairline is met once on the way down.
            let (mut low, mut high) = (0.0, TAU / 2.0);
            for _ in 0..16 {
                let mid = (low + high) * 0.5;
                if self.hairy(at(mid), hairline) { low = mid } else { high = mid }
            }
            (0..=rings).map(|r| at(low * r as f32 / rings as f32)).collect::<Vec<_>>()
        };
        let lines: Vec<_> = (0..=around).map(|a| edge(a as f32 / around as f32 * TAU)).collect();
        (0..=rings).flat_map(|r| lines.iter().map(move |l| l[r] * (self.radii + lift))).collect()
    }
}

/// The locks of `cut`, about `locks` of them on the head, and the solid middles of its buns.
pub(crate) fn lay(skull: Skull, cut: &Cut, locks: usize) -> (Vec<Laid>, Vec<(Vec3, f32)>) {
    let (mut laid, mut buns) = (Vec::new(), Vec::new());
    if cut.length <= 0.0 {
        return (laid, buns);
    }
    let r = skull.size();
    let mut rng = Rng::new(7);
    let knots = knots(&skull, cut);
    for root in ball(locks, HAIRY) {
        let share = skull.share(root, cut);
        if !skull.hairy(root, cut.hairline) || share <= 0.0 {
            continue;
        }
        let fringe = cut.fringe > 0.0 && root.dot(skull.face) > 0.3;
        let lift = lifted(cut, r) * rng.range(0.7, 1.1);
        let nearest = knots.iter().max_by(|a, b| a.dot(root).total_cmp(&b.dot(root)));
        let loose = fringe || share < 1.0 || cut.half && root.z < 0.35;
        if let Some(&knot) = nearest.filter(|_| !loose) {
            // The hair over the ears is drawn back, not across the face.
            let turn = glam::Quat::from_rotation_arc(root, knot);
            let path = (0..=GATHER).map(|k| {
                let t = k as f32 / GATHER as f32;
                let d = glam::Quat::IDENTITY.slerp(turn, t) * root;
                d * (skull.radii + lift * (t * 4.0).min(1.0))
            });
            laid.push(Laid {
                path: path.collect(),
                free: GATHER,
                middle: Vec3::ZERO,
                wide: (1.0, 0.3),
                plait: false,
                end: 0.4,
                stands: false,
            });
        } else {
            laid.push(fall(&skull, cut, root, share, lift, &mut rng));
        }
    }
    let long = cut.length * 2.0 * skull.radii.z;
    for knot in knots {
        let at = knot * (skull.radii + lifted(cut, r));
        let out = (knot / skull.radii).normalize_or(knot);
        match cut.tie {
            Tie::Bun => {
                let ball = r * (0.32 + 0.4 * cut.length).min(1.0);
                let middle = at + out * ball * 0.65;
                buns.push((middle, ball * 0.8));
                // Wound round and round, no two turns alike.
                for n in 0..12 {
                    let u = glam::Quat::from_axis_angle(out, n as f32 * 2.399_963) * out.any_orthonormal_vector();
                    let v = (out * rng.range(0.1, 1.0) + u.cross(out) * rng.range(0.4, 1.0)).normalize_or(out);
                    let path = (0..=GATHER).map(|k| {
                        let (sin, cos) = (k as f32 / GATHER as f32 * TAU).sin_cos();
                        middle + (u * cos + v * sin) * ball * 0.85
                    });
                    laid.push(Laid {
                        path: path.collect(),
                        free: GATHER,
                        middle,
                        wide: (0.4, 0.4),
                        plait: false,
                        end: 1.0,
                        stands: false,
                    });
                }
            }
            Tie::Braid => laid.push(tail(&skull, at, out, long, true)),
            _ => {
                for n in 0..9 {
                    let aside = out.any_orthonormal_vector() * r * 0.09 * (n as f32 / 9.0).sqrt();
                    let from = at + glam::Quat::from_axis_angle(out, n as f32 * 2.399_963) * aside;
                    laid.push(tail(&skull, from, out, long * rng.range(0.85, 1.0), false));
                }
            }
        }
    }
    (laid, buns)
}

/// About how much of a ball has hair on it, and how much a beard.
pub(crate) const HAIRY: f32 = 0.56;
pub(crate) const BEARDED: f32 = 0.17;

/// Evenly spaced points on a ball, by the golden angle: `locks` of them on each `share` of it.
fn ball(locks: usize, share: f32) -> impl Iterator<Item = Vec3> {
    let total = (locks as f32 / share).ceil().max(1.0);
    (0..total as usize).map(move |i| {
        let z = 1.0 - (i as f32 + 0.5) / total * 2.0;
        (glam::Vec2::from_angle(i as f32 * 2.399_963) * (1.0 - z * z).sqrt()).extend(z)
    })
}

/// The locks of `beard`, about `locks` of them were it a full one, and a few for the moustache.
pub(crate) fn lay_beard(skull: Skull, beard: &Beard, locks: usize) -> Vec<Laid> {
    let (r, face, side) = (skull.size(), skull.face, skull.side());
    let high = 2.0 * skull.radii.z;
    let mut rng = Rng::new(11);
    let mut laid = Vec::new();
    let mut add = |path: Vec<Vec3>, free: usize| {
        laid.push(Laid { path, free, middle: Vec3::ZERO, wide: (1.0, 0.5), plait: false, end: 1.0, stands: false });
    };
    for root in ball(locks, BEARDED).filter(|d| beard.length > 0.0 && skull.bearded(*d, beard)) {
        let aside = root.dot(side);
        let long = (beard.length * high * (1.0 - aside * aside)).max(r * 0.1) * rng.range(0.85, 1.0);
        let (seg, n) = joints(&skull, long);
        let mut path = vec![root * skull.radii];
        // Out over the jaw and down, and towards the middle, so that it ends in a point.
        let mut dir = skull.out(path[0]) * (0.3 + beard.volume) - side * aside * 0.4 + Vec3::NEG_Z * 0.8;
        dir += (rng.direction() * beard.messy * 0.5).extend(0.0);
        for _ in 0..n {
            dir = (dir.normalize_or(Vec3::NEG_Z) + Vec3::NEG_Z * 0.5).normalize_or(Vec3::NEG_Z);
            let p = path[path.len() - 1];
            let next = skull.clear(p + dir * seg, r * 0.06);
            path.push(p + (next - p).normalize_or(Vec3::NEG_Z) * seg);
        }
        // What is short is stiff.
        add(path, if long < r * 0.5 { n } else { 1 });
    }
    if beard.moustache > 0.0 {
        for i in 0..10 {
            let (way, row) = (side * if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2) as f32);
            let mut q = (face + way * (0.03 + 0.02 * row) - Vec3::Z * (0.27 + 0.03 * row)).normalize();
            let (seg, n) = joints(&skull, beard.moustache * high * rng.range(0.85, 1.0));
            let (mut path, mut free, mut dir) = (vec![q * skull.radii], n, way);
            let lift = r * (0.1 + 0.2 * beard.volume);
            for k in 1..=n {
                let p = path[k - 1];
                if free < n {
                    dir = (dir + Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
                    path.push(p + dir * seg);
                    continue;
                }
                let next = p + flat(way - Vec3::Z * 0.35, q).normalize_or(way) * seg;
                q = (next / skull.radii).normalize_or(q);
                let next = q * (skull.radii + lift);
                dir = (next - p).normalize_or(dir);
                path.push(next);
                // Past the corner of the mouth.
                if q.dot(way) > 0.42 {
                    free = k;
                }
            }
            add(path, free);
        }
    }
    laid
}

/// Joints of hair drawn to a knot, or wound into one.
const GATHER: usize = 10;

/// How far hair stands off a head of the size `r`.
fn lifted(cut: &Cut, r: f32) -> f32 {
    r * (0.08 + 0.3 * cut.volume)
}

/// The ways from the middle of the head to where its hair is tied.
fn knots(skull: &Skull, cut: &Cut) -> Vec<Vec3> {
    if cut.tie == Tie::Loose {
        return Vec::new();
    }
    // Not farther round than just before the ears, or they would hang in the face.
    const MOST: f32 = 1.88;
    let n = cut.tails.clamp(1, 12);
    let up = -0.35 + 1.75 * cut.knot;
    let knot = |i: u32| {
        let round = MOST * (2 * i + 1) as f32 / n as f32 - MOST + cut.aside * TAU / 4.0;
        let (sin, cos) = round.clamp(-MOST, MOST).sin_cos();
        (skull.side() * sin - skull.face * cos) * up.cos() + Vec3::Z * up.sin()
    };
    (0..n).map(knot).collect()
}

/// How long a joint is, and how many of them a lock of `long` has.
fn joints(skull: &Skull, long: f32) -> (f32, usize) {
    let n = (long / (skull.size() * 0.3)).ceil().clamp(3.0, 24.0);
    (long / n, n as usize)
}

/// A lock from a knot at `from`: out of it, over and down.
fn tail(skull: &Skull, from: Vec3, out: Vec3, long: f32, plait: bool) -> Laid {
    let (seg, n) = joints(skull, long);
    let mut path = vec![from];
    // What is tied low falls at once, and what is tied high first stands up.
    let (mut p, mut dir) = (from, (out + Vec3::NEG_Z * 0.6).normalize_or(out));
    for i in 0..n {
        if i > 0 {
            dir = (dir + Vec3::NEG_Z * 0.8 - skull.face * 0.1).normalize_or(Vec3::NEG_Z);
        }
        let next = skull.clear(p + dir * seg, skull.size() * 0.12);
        p += (next - p).normalize_or(Vec3::NEG_Z) * seg;
        path.push(p);
    }
    Laid { path, free: 1, middle: Vec3::ZERO, wide: (0.6, 1.0), plait, end: 1.0, stands: false }
}

/// A loose lock: combed along the head from the crown or the parting, and straight down from where the head is widest.
/// Or out of it, as far as it stands `up`.
fn fall(skull: &Skull, cut: &Cut, root: Vec3, share: f32, lift: f32, rng: &mut Rng) -> Laid {
    let (r, face, side) = (skull.size(), skull.face, skull.side());
    let crown = (Vec3::Z - face * 0.45).normalize();
    // All of it is cut at one line, so what grows lower is shorter. What stands is cut alike all over.
    let grown = root.angle_between(crown) * r * (1.0 - cut.up);
    let long = (cut.length * 2.0 * skull.radii.z * share - grown).max(r * 0.5 * share);
    let (seg, n) = joints(skull, long * rng.range(1.0 - 0.3 * cut.messy, 1.0));
    let line = cut.part.unwrap_or(0.0) * 0.8;
    let away = if root.dot(side) >= line { side } else { -side };
    let stray = (rng.direction() * cut.messy).extend(0.0);
    let brow = 0.72 - 0.6 * cut.fringe;
    let front = root.dot(face) > 0.05;
    let stands = cut.up > 0.5;
    let up = |q: Vec3, t: f32| {
        // Loose ends stand off a little more.
        q * (skull.radii + lift * (t * 5.0).min(1.0) + r * 0.25 * cut.messy * stray.x.abs() * t * t)
    };
    let mut path = vec![root * skull.radii];
    let mut free = None;
    let (mut q, mut p, mut dir) = (root, path[0], Vec3::NEG_Z);
    for i in 1..=n {
        if free.is_some() {
            dir = (dir + Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
            p += dir * seg;
            path.push(p);
            continue;
        }
        let from_crown = flat(q - crown, q).normalize_or_zero();
        let mut comb = match cut.part {
            Some(_) if front || root.dot(face) > crown.dot(face) => away * 1.2 + from_crown * 0.4,
            _ if cut.fringe <= 0.0 && front => -face + away * 0.3,
            _ => from_crown,
        };
        if cut.fringe <= 0.0 && q.dot(face) > 0.0 {
            comb -= face * 0.5;
        }
        comb += Vec3::NEG_Z * 0.5 + stray;
        let bare = skull.bare(q);
        if bare && (cut.fringe <= 0.0 || !front) {
            comb += away * 2.0;
        }
        dir = flat(comb, q).normalize_or(flat(Vec3::NEG_Z, q).normalize_or(away));
        q = ((p + dir * seg) / skull.radii).normalize_or(q);
        let next = up(q, i as f32 / n as f32);
        dir = (next - p).normalize_or(dir);
        p = next;
        path.push(p);
        if !stands && cut.fringe > 0.0 && skull.bare(q) && q.z < brow {
            free = Some(i);
            break;
        }
        if q.z < 0.05 {
            free = Some(i);
        }
    }
    let mut free = free.unwrap_or(path.len() - 1);
    if cut.up > 0.0 {
        let way = (skull.out(path[0]) + stray * 0.5).normalize_or(root);
        let from = path[0];
        for (i, p) in path.iter_mut().enumerate().skip(1) {
            *p = skull.clear(p.lerp(from + way * seg * i as f32, cut.up), r * 0.02);
        }
        if stands {
            free = path.len() - 1;
        }
    }
    let wide = (1.0, 0.7 - 0.4 * cut.up * cut.messy);
    Laid { path, free, middle: Vec3::ZERO, wide, plait: false, end: 1.0, stands }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    #[test]
    fn every_cut_lies_along_the_head_and_leaves_the_eyes_free() {
        let radii = vec3(0.16, 0.16, 0.2);
        let skull = Skull::new(radii, Vec3::X);
        for (name, cut) in CUTS {
            let (laid, buns) = lay(skull, &cut, 90);
            assert_eq!(laid.is_empty(), name == "shaved");
            assert_eq!(buns.len(), if cut.tie == Tie::Bun { cut.tails as usize } else { 0 });
            for lock in laid.iter().filter(|l| l.middle == Vec3::ZERO) {
                assert!(lock.free < lock.path.len() && lock.path.iter().all(|p| p.is_finite()));
                for p in &lock.path {
                    assert!((*p / radii).length() > 0.99, "{name}: into the head at {p}");
                    let q = p.normalize();
                    assert!(!(q.x > 0.8 && q.z.abs() < 0.08), "{name}: over the eyes at {p}");
                }
                // The very fault this is here to mend: hair that rises from its root and then comes down. What is combed
                // back may go over the crown, but stays as near to the head as all the rest.
                if cut.tie == Tie::Loose && cut.up == 0.0 {
                    let off = |p: &Vec3| (*p / radii).length() - 1.0;
                    let most = lock.path[..=lock.free].iter().map(off).fold(0.0, f32::max);
                    assert!(most < 0.36 + 0.3 * cut.messy, "{name}: stands {most} off the head");
                    let hung = &lock.path[lock.free..];
                    assert!(hung.windows(2).all(|p| p[1].z < p[0].z), "{name}: what hangs goes up");
                }
            }
        }
        assert!(Cut::named("bob").is_some() && Cut::named("mullet").is_none());
    }

    #[test]
    fn cuts_differ_where_they_say() {
        let skull = Skull::new(vec3(0.16, 0.16, 0.2), Vec3::X);
        let roots = |name| -> Vec<Vec3> {
            lay(skull, &Cut::named(name).unwrap(), 200)
                .0
                .iter()
                .map(|l| (l.path[0] / skull.radii).normalize())
                .collect()
        };
        assert!(roots("mohawk").iter().all(|d| d.y.abs() <= 0.2) && roots("mohawk").iter().any(|d| d.x < -0.9));
        assert!(roots("undercut").iter().all(|d| d.y.abs() <= 0.6 && (d.z >= 0.45 || d.x >= 0.0)));
        let front = |name| roots(name).iter().map(|d| d.x).fold(-1.0, f32::max);
        assert!(front("receding") < front("slicked") - 0.3);
        // What stands is as far off the head as it is long.
        for lock in lay(skull, &Cut::named("mohawk").unwrap(), 90).0 {
            assert!(lock.stands && lock.path[0].distance(lock.path[lock.free]) > 0.17);
        }
        let away = |knots: Vec<Vec3>| knots.iter().map(|k| k.y).collect::<Vec<_>>();
        let two = away(knots(&skull, &Cut::named("pigtails").unwrap()));
        assert!(two.len() == 2 && two[0] * two[1] < -0.1);
        assert!(away(knots(&skull, &Cut::named("side tail").unwrap()))[0].abs() > 0.7);
    }

    #[test]
    fn every_beard_keeps_to_the_lower_face() {
        let radii = vec3(0.16, 0.16, 0.2);
        for (name, beard) in BEARDS {
            let laid = lay_beard(Skull::new(radii, Vec3::X), &beard, 60);
            assert!(laid.len() >= 10, "{name}: {} locks", laid.len());
            for lock in &laid {
                assert!(lock.free < lock.path.len());
                for p in &lock.path {
                    assert!(p.is_finite() && (*p / radii).length() > 0.99, "{name}: into the head at {p}");
                    let q = *p / radii;
                    assert!(q.z < 0.1 && !(q.x > 0.7 && q.z > -0.2), "{name}: over the eyes at {p}");
                    // The mouth is left free.
                    assert!(!(q.x > 0.7 && q.y.abs() < 0.15 && (-0.46..-0.44).contains(&q.z)), "{name}: mouth {p}");
                }
            }
        }
        let none = Beard { length: 0.0, moustache: 0.0, ..FULL };
        assert!(lay_beard(Skull::new(radii, Vec3::X), &none, 60).is_empty());
        assert!(Beard::named("goatee").is_some() && Beard::named("bob").is_none());
    }
}
