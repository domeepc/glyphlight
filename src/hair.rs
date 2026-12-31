//! Fur and scales, grown from solids a batch already holds, and long hair that swings. All are thin solids of their
//! own, so they are lit and written in characters like everything else.
use crate::hairdo::{BEARDED, HAIRY, Laid, Skull, lay, lay_beard};
pub use crate::hairdo::{BEARDS, Beard, CUTS, Cut, Tie};
use crate::mesh::{Batch, Material, Vertex};
use crate::rand::{Rng, noise};
use glam::{IVec3, Quat, Vec2, Vec3, ivec3, vec2, vec3};
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;
use std::sync::{Arc, LazyLock};

/// How a coat looks. It takes the colours of what it grows on, so a patterned hide has a patterned coat.
#[derive(Clone, Copy)]
pub struct Fur {
    pub length: f32,
    /// Width of a tuft at its root.
    pub thick: f32,
    /// Tufts to a square unit.
    pub density: f32,
    /// The way it is combed. No length stands on end, 1 leans over halfway, more lies flatter.
    pub lie: Vec3,
    /// 0 is brushed, 1 sticks out every way.
    pub unkempt: f32,
    /// What the colour beneath is multiplied by at the root, and at the tip.
    pub root: Vec3,
    pub tip: Vec3,
    /// How far the wind carries the tips, in lengths of the fur. It comes in waves as `time` passes.
    pub wind: Vec3,
    pub time: f32,
}

impl Default for Fur {
    fn default() -> Self {
        Self {
            length: 0.12,
            thick: 0.025,
            density: 1200.0,
            lie: vec3(0.0, 0.0, -1.5),
            unkempt: 0.2,
            root: Vec3::splat(0.7),
            tip: Vec3::splat(1.25),
            wind: Vec3::ZERO,
            time: 0.0,
        }
    }
}

/// One place along a strand: where it is, its radius, and which way is out of the body it grows on.
type Joint = (Vec3, f32, Vec3);

impl Batch {
    /// Grows `fur` on every triangle from the index `from` on: take `indices.len()` before adding what is to be furry.
    /// A tuft keeps its place on its triangle, so the coat of a thing modelled again each frame moves with it as
    /// long as it is made of the same shapes in the same order.
    pub fn fur(&mut self, from: usize, fur: &Fur) {
        let skin = triangles(self, from);
        let first = self.indices.len();
        for (t, [a, b, c]) in skin.into_iter().enumerate() {
            let area = area(&[a, b, c]);
            // Pure black is a painted shadow.
            if a.color == Vec3::ZERO || area < 1e-9 {
                continue;
            }
            let mut rng = seeded(t as u32 + 1);
            // The last tuft is only partly grown, so that none pops up when a limb stretches a little.
            let count = area * fur.density + rng.unit() - 0.5;
            for i in 0..count.ceil().max(0.0) as usize {
                let (mut u, mut v) = (rng.unit(), rng.unit());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let on = |a: Vec3, b: Vec3, c: Vec3| a + (b - a) * u + (c - a) * v;
                let root = on(a.pos, b.pos, c.pos);
                let out = on(a.normal, b.normal, c.normal).normalize_or(Vec3::Z);
                let color = on(a.color, b.color, c.color);
                let astray = vec3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * fur.unkempt;
                let (long, wave) = (rng.range(0.7, 1.15), rng.range(0.0, 0.8));
                let long = fur.length * long * (count - i as f32).min(1.0);
                let gust = 0.6 + 0.4 * (fur.time * 3.0 + wave - (root.x + root.y) * 3.0 + root.z).sin();
                // Combed along the skin, never into it.
                let along = |v: Vec3| v - out * v.dot(out).min(0.0);
                let flat = |v: Vec3| v - out * v.dot(out);
                let first = (out + flat(fur.lie) * 0.6 + along(astray) * 0.6).normalize_or(out);
                let last = (out * 0.5 + flat(fur.lie) + along(astray + fur.wind * gust)).normalize_or(out);
                let mid = root + first * long * 0.45;
                let path =
                    [(root, fur.thick * 0.5, out), (mid, fur.thick * 0.4, out), (mid + last * long * 0.55, 0.0, out)];
                self.strand(&path, color * fur.root, color * fur.tip, a.material);
            }
        }
        self.shadowless.push(first..self.indices.len());
    }

    /// About how many tufts `fur` would grow from the index `from` on.
    pub(crate) fn tufts(&self, from: usize, fur: &Fur) -> f32 {
        let corner = |i: u32| self.vertices[i as usize];
        self.indices[from..].as_chunks::<3>().0.iter().map(|t| area(&t.map(corner))).sum::<f32>() * fur.density
    }

    /// A thread through `path`, coloured from `root` to `tip`. It takes its light mostly as the body it grows on does:
    /// by its own sides, thin as it is, it would only glitter.
    fn strand(&mut self, path: &[Joint], root: Vec3, tip: Vec3, material: f32) {
        let last = (path.len() - 1) as f32;
        self.blade(path, |i| root.lerp(tip, i as f32 / last), material, 1.0, 0.45);
    }

    /// Three-sided, with a ridge on its outer side. `flat` is how thick it is to its width, and `round` how far its own
    /// form shows in its light.
    fn blade(&mut self, path: &[Joint], color: impl Fn(usize) -> Vec3, material: f32, flat: f32, round: f32) {
        let rounds = &*ROUND;
        let (base, last) = (self.vertices.len(), path.len() - 1);
        for (i, &(at, radius, out)) in path.iter().enumerate() {
            let dir = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::Z);
            let u = dir.cross(out).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
            let v = u.cross(dir);
            // Never pure black, which is a painted shadow.
            let color = color(i).max(Vec3::splat(0.004));
            for side in rounds {
                let to = u * side.x + v * side.y * flat;
                let normal = (out + (u * side.x + v * side.y) * round).normalize_or(out);
                self.vertices.push(Vertex { pos: at + to * radius, normal, color, material });
            }
        }
        self.stitch(base, path.len(), SIDES + 1);
    }
}

/// Sides of a `blade`, and where its corners stand round it, the first of them twice.
const SIDES: usize = 3;
static ROUND: LazyLock<[Vec2; SIDES + 1]> =
    LazyLock::new(|| std::array::from_fn(|s| Vec2::from_angle((s as f32 / SIDES as f32 + 0.25) * TAU)));

/// The corners of any `blade`, each as the number of its joint and its place in `ROUND`, and their triangles.
pub(crate) fn template() -> (Vec<Vec3>, Vec<u32>) {
    let mut b = Batch::default();
    b.stitch(0, Kind::Scales.joints(), SIDES + 1);
    let corners = (0..Kind::Scales.joints()).flat_map(|i| ROUND.iter().map(move |r| vec3(i as f32, r.x, r.y)));
    (corners.collect(), b.indices)
}

/// The triangles from the index `from` on.
fn triangles(b: &Batch, from: usize) -> Vec<[Vertex; 3]> {
    let ids = &b.indices[from.min(b.indices.len())..];
    ids.as_chunks::<3>().0.iter().map(|t| t.map(|i| b.vertices[i as usize])).collect()
}

/// The first numbers of neighbouring seeds are alike, so they are thrown away.
fn seeded(seed: u32) -> Rng {
    let mut rng = Rng::new(seed);
    (0..3).for_each(|_| _ = rng.unit());
    rng
}

fn area([a, b, c]: &[Vertex; 3]) -> f32 {
    (b.pos - a.pos).cross(c.pos - a.pos).length() * 0.5
}

/// What a `Coat` is made of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Locks of strands, with longer guard hairs among them, over a darkened skin.
    Hair,
    /// Overlapping rows of scales, as of a fish or a dragon: `Fur::length` long and `Fur::thick` wide, their tips
    /// towards `Fur::lie`. They are stiff, and `density` and `unkempt` mean nothing to them.
    Scales,
}

impl Kind {
    /// Of the path of one strand or scale.
    fn joints(self) -> usize {
        if self == Kind::Hair { 3 } else { 4 }
    }

    /// How many of `template`'s indices one takes.
    pub(crate) fn indices(self) -> usize {
        (self.joints() - 1) * SIDES * 6
    }
}

/// How bright the skin is under hair, to the roots of that.
const UNDER: f32 = 0.6;

/// No two locks are quite of one colour.
fn tint(lock: u32) -> f32 {
    seeded(lock * 7 + 3).range(0.8, 1.15)
}

/// Strands to a lock.
const LOCK: f32 = 16.0;

/// A strand's place on the shape it was planted on: a triangle, where in it, and all else in terms of that triangle,
/// so that it follows however the shape is bent.
struct Root {
    face: u32,
    /// In the triangle's two sides from its first corner, as is `comb`, the way it lies.
    at: Vec2,
    comb: Vec2,
    /// Along the comb, across it and out.
    astray: Vec3,
    long: f32,
    shade: f32,
    /// Its lock, and where it stands in that: along and across, 1 at the rim.
    lock: u32,
    aside: Vec2,
}

/// A `Root` as the graphics card keeps it, for `solid.vert`.
#[repr(C)]
pub(crate) struct Strand {
    aside: Vec2,
    shade: f32,
    astray: Vec3,
    long: f32,
    /// Of its triangle, counted among those of `Grown::texels`.
    corners: [f32; 3],
    lock: f32,
    at: Vec2,
    comb: Vec2,
}

/// What a coat needs only once on the graphics card, while the shape it grows on is put together alike.
struct Kept {
    /// The shape's indices, from its least.
    ids: Vec<u32>,
    /// Each of them once, in order.
    corners: Vec<u32>,
    strands: Arc<Vec<Strand>>,
}

/// A coat as it is this frame, to be grown on the graphics card: see `Coat::grow_instanced`.
#[derive(Clone)]
pub struct Grown {
    pub(crate) kind: Kind,
    pub(crate) strands: Arc<Vec<Strand>>,
    /// `Coat::fur` and how many locks there are, how far the tip of each has drifted, then three to each corner of the
    /// skin: where it is and its material, its normal and its colour.
    pub(crate) texels: Vec<[f32; 4]>,
    /// `Batch::figure`.
    pub(crate) stands: Option<Vec3>,
}

/// The tip of a lock, which lags behind.
struct Tip {
    root: u32,
    at: Vec3,
    speed: Vec3,
    /// Where it would have hung as of the last frame.
    rest: Vec3,
}

/// Where a root now is.
struct Seat {
    at: Vec3,
    out: Vec3,
    along: Vec3,
    across: Vec3,
    lean: f32,
    color: Vec3,
}

impl Root {
    fn seat(&self, [a, b, c]: &[Vertex; 3]) -> Seat {
        let on = |a: Vec3, b: Vec3, c: Vec3| a + (b - a) * self.at.x + (c - a) * self.at.y;
        let out = on(a.normal, b.normal, c.normal).normalize_or(Vec3::Z);
        let comb = (b.pos - a.pos) * self.comb.x + (c.pos - a.pos) * self.comb.y;
        let flat = comb - out * comb.dot(out);
        let along = flat.try_normalize().unwrap_or_else(|| out.any_orthonormal_vector());
        let (at, color) = (on(a.pos, b.pos, c.pos), on(a.color, b.color, c.color));
        Seat { at, out, along, across: out.cross(along), lean: flat.length(), color }
    }
}

/// `v`, laid into the triangle, in terms of its two sides.
fn sides_of(v: Vec3, [a, b, c]: &[Vertex; 3]) -> Vec2 {
    let (e, f) = (b.pos - a.pos, c.pos - a.pos);
    let (ee, ef, ff, ve, vf) = (e.dot(e), e.dot(f), f.dot(f), v.dot(e), v.dot(f));
    let det = (ee * ff - ef * ef).max(1e-20);
    vec2(ve * ff - vf * ef, vf * ee - ve * ef) / det
}

/// Pure black is a painted shadow, and nothing grows on it.
fn bare(t: &[Vertex; 3]) -> bool {
    t[0].color == Vec3::ZERO || area(t) < 1e-9
}

/// The way scales point, how wide they are and how far one row is from the next.
fn scaled(fur: &Fur) -> (Vec3, f32, f32) {
    (fur.lie.normalize_or(Vec3::NEG_Z), fur.thick, fur.length * 0.55)
}

/// A triangle's corners counted in rows along `lie`, and the first and last row that cross it.
fn rows(t: &[Vertex; 3], lie: Vec3, pitch: f32) -> ([f32; 3], f32, f32) {
    let s = t.map(|v| v.pos.dot(lie) / pitch);
    (s, s[0].min(s[1]).min(s[2]).ceil(), s[0].max(s[1]).max(s[2]).floor())
}

/// Where the row `r` crosses a triangle.
fn cut(t: &[Vertex; 3], s: [f32; 3], r: f32) -> Option<(Vec3, Vec3)> {
    let mut ends = [(0, 1), (1, 2), (2, 0)].into_iter().filter(|&(i, j)| (s[i] < r) != (s[j] < r)).map(|(i, j)| {
        // The same point from both of the triangles that share a side.
        let (i, j) = if s[i] < s[j] { (i, j) } else { (j, i) };
        t[i].pos.lerp(t[j].pos, (r - s[i]) / (s[j] - s[i]))
    });
    Some((ends.next()?, ends.next()?))
}

/// Whether a `Coat` planted like this would have more than `most` strands or scales, or cross its triangles with more
/// than `most` rows of scales: for what trusts nobody.
pub(crate) fn exceeds(b: &Batch, from: usize, fur: &Fur, kind: Kind, most: f32) -> bool {
    if kind == Kind::Hair {
        return b.tufts(from, fur) > most;
    }
    let (lie, wide, pitch) = scaled(fur);
    if wide <= 0.0 || pitch <= 0.0 {
        return false;
    }
    let mut skin = triangles(b, from);
    skin.retain(|t| !bare(t));
    let crossed = |t: &[Vertex; 3]| {
        let (_, lo, hi) = rows(t, lie, pitch);
        (hi - lo + 1.0).max(0.0)
    };
    // Counted before any is walked, which could take for ever.
    if skin.iter().map(crossed).sum::<f32>() > most {
        return true;
    }
    let long = skin.iter().map(|t| {
        let (s, lo, hi) = rows(t, lie, pitch);
        (lo as i32..=hi as i32).filter_map(|r| cut(t, s, r as f32)).map(|(p, q)| p.distance(q)).sum::<f32>()
    });
    long.sum::<f32>() / wide > most
}

/// Where on an animal the coat is of its own kind, as at the ruff, the belly or the tail: see `Coat::zoned`.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    /// Its middle, on the shape at rest, and how far it reaches. It gives way to its neighbours little by little.
    pub at: Vec3,
    pub reach: f32,
    /// The way it is combed there, as `Fur::lie`.
    pub lie: Vec3,
    /// How long the hair is, of `Fur::length`.
    // shortcut: short hair sways as far as long, as one length a coat is all the graphics card is told; give a part its own
    // coat when that shows.
    pub length: f32,
}

/// The way the coat lies at `p`, and its length there: of `fur` where no zone reaches, and smoothly from each to the next.
fn flow(fur: &Fur, zones: &[Zone], p: Vec3) -> (Vec3, f32) {
    // The coat itself counts a little everywhere, and so is all there is far from every zone.
    let (mut lie, mut long, mut all) = (fur.lie * 0.05, 0.05, 0.05);
    for z in zones {
        let w = (-2.0 * p.distance_squared(z.at) / (z.reach * z.reach).max(1e-9)).exp();
        (lie, long, all) = (lie + z.lie * w, long + z.length * w, all + w);
    }
    (lie / all, long / all)
}

/// Coats to start from, by name, with how far their locks draw together: `Coat::clump`. For an animal about 1 high at
/// the back; see `Fur::sized` for others. Soft fur is dense and blends, coarse fur stands in locks.
pub const PELTS: [(&str, Fur, f32); 7] = {
    const PLAIN: Fur = Fur {
        length: 0.09,
        thick: 0.025,
        density: 1000.0,
        lie: vec3(0.0, 0.0, -1.5),
        unkempt: 0.15,
        root: Vec3::splat(0.7),
        tip: Vec3::splat(1.25),
        wind: Vec3::ZERO,
        time: 0.0,
    };
    [
        ("short", Fur { length: 0.045, thick: 0.02, density: 1500.0, unkempt: 0.05, ..PLAIN }, 0.4),
        ("medium", PLAIN, 0.8),
        ("long", Fur { length: 0.17, density: 900.0, ..PLAIN }, 0.85),
        ("shaggy", Fur { length: 0.2, thick: 0.03, density: 800.0, unkempt: 0.55, ..PLAIN }, 0.9),
        ("tufted", Fur { length: 0.15, thick: 0.035, density: 700.0, unkempt: 0.1, ..PLAIN }, 1.0),
        ("soft", Fur { length: 0.11, thick: 0.022, density: 1500.0, root: Vec3::splat(0.85), ..PLAIN }, 0.3),
        (
            "coarse",
            Fur { length: 0.13, thick: 0.035, density: 700.0, unkempt: 0.35, root: Vec3::splat(0.5), ..PLAIN },
            1.0,
        ),
    ]
};

impl Fur {
    /// The same coat for an animal `scale` times as large.
    pub fn sized(self, scale: f32) -> Self {
        Self {
            length: self.length * scale,
            thick: self.thick * scale,
            density: self.density / (scale * scale).max(1e-9),
            ..self
        }
    }
}

/// Fur made of strands, or scales: planted once on a shape and kept, so that every strand stays where it grows however
/// the shape is bent, and fur swings behind as it moves. One belongs to one body, or better one to each limb, each
/// combed its own way. Unlike `Batch::fur`, `Fur::wind` and `Fur::time` are not used: `grow` is told both.
pub struct Coat {
    /// `lie` and `density` are taken at planting; the rest may be changed at any time.
    pub fur: Fur,
    /// How far the strands of a lock draw together at the tips, 0 to 1.
    pub clump: f32,
    kind: Kind,
    /// Triangles of the shape it was planted on.
    faces: usize,
    roots: Vec<Root>,
    tips: Vec<Tip>,
    lock_size: f32,
    started: bool,
    time: f32,
    kept: Option<Kept>,
}

impl Coat {
    /// Plants a coat on every triangle from the index `from` on, the shape at rest: `fur.lie` is meant for it as it is now.
    pub fn new(b: &Batch, from: usize, fur: Fur, kind: Kind) -> Self {
        Self::zoned(b, from, fur, kind, &[])
    }

    /// `new`, but combed and as long as each of `zones` says, one flowing into the next, so that one coat covers a whole
    /// animal: back along the back, down at the chest and belly, long at the ruff. Scales take no zones.
    pub fn zoned(b: &Batch, from: usize, fur: Fur, kind: Kind, zones: &[Zone]) -> Self {
        let skin = triangles(b, from);
        let mut coat = Self {
            fur,
            clump: 0.85,
            kind,
            faces: skin.len(),
            roots: vec![],
            tips: vec![],
            lock_size: 0.0,
            started: false,
            time: 0.0,
            kept: None,
        };
        match kind {
            Kind::Hair => coat.sow(&skin, zones),
            Kind::Scales => coat.tile(&skin),
        }
        coat
    }

    fn sow(&mut self, skin: &[[Vertex; 3]], zones: &[Zone]) {
        let fur = self.fur;
        self.lock_size = (LOCK / fur.density.max(1.0)).sqrt();
        for (n, t) in skin.iter().enumerate().filter(|(_, t)| !bare(t)) {
            let mut rng = seeded(n as u32 + 1);
            for _ in 0..(area(t) * fur.density + rng.unit()) as usize {
                let (mut u, mut v) = (rng.unit(), rng.unit());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let astray = vec3(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                // Guard hairs stand over the rest, longer and lighter.
                let guard = rng.unit() < 0.12;
                let long = if guard { rng.range(1.2, 1.5) } else { rng.range(0.6, 1.05) };
                let shade = rng.range(0.85, 1.1) * if guard { 1.25 } else { 1.0 };
                let (lie, part) = if zones.is_empty() {
                    (fur.lie, 1.0)
                } else {
                    flow(&fur, zones, t[0].pos + (t[1].pos - t[0].pos) * u + (t[2].pos - t[0].pos) * v)
                };
                let (at, comb, long) = (vec2(u, v), sides_of(lie, t), long * part);
                self.roots.push(Root { face: n as u32, at, comb, astray, long, shade, lock: 0, aside: Vec2::ZERO });
            }
        }
        // Each lock gathers round one strand; the rest go to the nearest, looked for in a grid.
        let seats: Vec<Seat> = self.roots.iter().map(|r| r.seat(&skin[r.face as usize])).collect();
        let cell = |p: Vec3| (p / self.lock_size / 1.5).floor().as_ivec3();
        let mut near: HashMap<IVec3, Vec<u32>> = HashMap::new();
        let found = |tips: &mut Vec<Tip>, near: &mut HashMap<IVec3, Vec<u32>>, i: usize| {
            near.entry(cell(seats[i].at)).or_default().push(tips.len() as u32);
            tips.push(Tip { root: i as u32, at: Vec3::ZERO, speed: Vec3::ZERO, rest: Vec3::ZERO });
        };
        let mut rng = seeded(77);
        for i in 0..seats.len() {
            if rng.unit() < 1.0 / LOCK {
                found(&mut self.tips, &mut near, i);
            }
        }
        for (i, root) in self.roots.iter_mut().enumerate() {
            let (seat, c) = (&seats[i], cell(seats[i].at));
            let mut best = (f32::MAX, None);
            for n in 0..27 {
                let beside = c.wrapping_add(ivec3(n % 3, n / 3 % 3, n / 9) - 1);
                for &l in near.get(&beside).into_iter().flatten() {
                    let other = &seats[self.tips[l as usize].root as usize];
                    let off = other.at - seat.at;
                    // A lock is longer along the comb than across, and does not reach round to the other side.
                    let d = off.length_squared() + 3.0 * off.dot(seat.across).powi(2);
                    if d < best.0 && other.out.dot(seat.out) >= 0.3 {
                        best = (d, Some(l));
                    }
                }
            }
            let Some(lock) = best.1 else {
                root.lock = self.tips.len() as u32;
                found(&mut self.tips, &mut near, i);
                continue;
            };
            root.lock = lock;
            let off = seat.at - seats[self.tips[lock as usize].root as usize].at;
            root.aside = vec2(off.dot(seat.along) * 0.7, off.dot(seat.across) * 1.6) / self.lock_size;
        }
    }

    /// Rows of scales: each a cut through the shape square to the comb, walked round, every other one half a scale on.
    // shortcut: where the surface faces along the comb, as at a snout or a tail's end, the rows spread out; comb such a
    // part its own way, or cut by the surface's own lengths when that shows.
    fn tile(&mut self, skin: &[[Vertex; 3]]) {
        let (lie, wide, pitch) = scaled(&self.fur);
        if wide <= 0.0 || pitch <= 0.0 {
            return;
        }
        let key = |p: Vec3| (p * 1e4).round().as_ivec3();
        let mut cuts_of: BTreeMap<i32, Vec<(usize, Vec3, Vec3)>> = BTreeMap::new();
        for (n, t) in skin.iter().enumerate().filter(|(_, t)| !bare(t)) {
            let (s, lo, hi) = rows(t, lie, pitch);
            for row in lo as i32..=hi as i32 {
                if let Some((p, q)) = cut(t, s, row as f32) {
                    cuts_of.entry(row).or_default().push((n, p, q));
                }
            }
        }
        let top = (Vec3::Z - lie * lie.z).try_normalize().unwrap_or(Vec3::X);
        for (row, cuts) in cuts_of {
            let mut ends: HashMap<IVec3, Vec<usize>> = HashMap::new();
            for (i, &(_, p, q)) in cuts.iter().enumerate() {
                for e in [p, q] {
                    ends.entry(key(e)).or_default().push(i);
                }
            }
            let mut used = vec![false; cuts.len()];
            // From the top, so that rows line up.
            let mut order: Vec<usize> = (0..cuts.len()).collect();
            order.sort_by(|&a, &b| cuts[b].1.dot(top).total_cmp(&cuts[a].1.dot(top)));
            for first in order {
                if used[first] {
                    continue;
                }
                used[first] = true;
                let mut chain = vec![cuts[first]];
                let mut end = cuts[first].2;
                while let Some(&i) = ends[&key(end)].iter().find(|&&i| !used[i]) {
                    used[i] = true;
                    let (n, p, q) = cuts[i];
                    let (p, q) = if key(p) == key(end) { (p, q) } else { (q, p) };
                    chain.push((n, p, q));
                    end = q;
                }
                let total: f32 = chain.iter().map(|c| c.1.distance(c.2)).sum();
                let step = total / (total / wide).round().max(1.0);
                let mut next = step * if row % 2 == 0 { 0.25 } else { 0.75 };
                let mut past = 0.0;
                for (n, p, q) in chain {
                    let long = p.distance(q);
                    while next < past + long {
                        let t = &skin[n];
                        let at = p.lerp(q, (next - past) / long.max(1e-9));
                        let mut rng = seeded((row as u32).wrapping_mul(7919) ^ (next * 1e3) as u32);
                        self.roots.push(Root {
                            face: n as u32,
                            at: sides_of(at - t[0].pos, t),
                            comb: sides_of(lie, t),
                            astray: Vec3::ZERO,
                            long: 1.0,
                            shade: rng.range(0.8, 1.15),
                            lock: 0,
                            aside: Vec2::ZERO,
                        });
                        next += step;
                    }
                    past += long;
                }
            }
        }
    }

    /// Grows the coat on the shape as it now is, after `dt` more seconds in a `wind`: call it each frame, on the shape
    /// modelled anew from the index `from` on, from the same shapes in the same order as at planting, however they are
    /// bent. False, and nothing added, if the batch holds fewer triangles from there. It darkens the colours of the
    /// shape itself, which under fur is the undercoat.
    pub fn grow(&mut self, b: &mut Batch, from: usize, dt: f32, wind: Vec3) -> bool {
        let Some(ids) = b.indices.get(from..).and_then(|i| i.get(..self.faces * 3)) else { return false };
        let mut ids = ids.to_vec();
        let mut skin = triangles(b, from);
        skin.truncate(self.faces);
        let (first, start) = (b.indices.len(), b.vertices.len());
        match self.kind {
            Kind::Hair => self.comb(b, &skin, dt, wind),
            Kind::Scales => self.lay(b, &skin),
        }
        b.shadowless.push(first..b.indices.len());
        // Little light gets down between the strands. Not if the coat came to nothing, and so is to be taken back.
        if self.kind == Kind::Hair && b.vertices[start..].iter().all(|v| v.pos.is_finite()) {
            ids.sort_unstable();
            ids.dedup();
            for i in ids {
                b.vertices[i as usize].color *= self.fur.root * UNDER;
            }
        }
        true
    }

    /// `grow`, but each strand is built on the graphics card, which spares the processor nearly all of it: for crowds and
    /// thick coats. The picture is the same. The shape itself is still made of solids in `b`, and must stay in it. The
    /// strands are in `Batch::coats`, not among its solids. Not for the static world. False, and nothing added, also if
    /// the shape is not finite.
    pub fn grow_instanced(&mut self, b: &mut Batch, from: usize, dt: f32, wind: Vec3) -> bool {
        let Some(ids) = b.indices.get(from..).and_then(|i| i.get(..self.faces * 3)) else { return false };
        let least = ids.iter().copied().min().unwrap_or(0);
        let same = |k: &Kept| k.ids.iter().zip(ids).all(|(&kept, i)| kept == i - least);
        if !self.kept.as_ref().is_some_and(same) {
            self.kept = Some(self.keep(ids.iter().map(|i| i - least).collect()));
        }
        let drifts = match self.kind {
            Kind::Hair => {
                self.sway(|face| [0, 1, 2].map(|k| b.vertices[ids[face as usize * 3 + k] as usize]), dt, wind)
            }
            Kind::Scales => vec![],
        };
        let (fur, kept) = (&self.fur, self.kept.as_ref().unwrap());
        let mut texels = Vec::with_capacity(3 + drifts.len() + 3 * kept.corners.len());
        texels.push([fur.length, fur.thick, fur.unkempt, self.clump]);
        texels.push(fur.root.extend(self.lock_size).to_array());
        texels.push(fur.tip.extend(drifts.len() as f32).to_array());
        texels.extend(drifts.iter().map(|d| d.extend(0.0).to_array()));
        for i in &kept.corners {
            let v = &b.vertices[(least + i) as usize];
            texels.extend([(v.pos, v.material), (v.normal, 0.0), (v.color, 0.0)].map(|(v, w)| v.extend(w).to_array()));
        }
        if !texels.as_flattened().iter().all(|x| x.is_finite()) {
            // Or the locks would never come back from it.
            self.started = false;
            return false;
        }
        if self.kind == Kind::Hair {
            for i in &kept.corners {
                b.vertices[(least + i) as usize].color *= fur.root * UNDER;
            }
        }
        if !self.roots.is_empty() {
            b.coats.push(Grown { kind: self.kind, strands: kept.strands.clone(), texels, stands: b.stands });
        }
        true
    }

    fn keep(&self, ids: Vec<u32>) -> Kept {
        let mut corners = ids.clone();
        corners.sort_unstable();
        corners.dedup();
        let place = |i: u32| corners.binary_search(&i).unwrap() as f32;
        let strand = |r: &Root| Strand {
            aside: r.aside,
            shade: r.shade * if self.kind == Kind::Hair { tint(r.lock) } else { 1.0 },
            astray: r.astray,
            long: r.long,
            corners: [0, 1, 2].map(|k| place(ids[r.face as usize * 3 + k])),
            lock: r.lock as f32,
            at: r.at,
            comb: r.comb,
        };
        let strands = Arc::new(self.roots.iter().map(strand).collect());
        Kept { ids, corners, strands }
    }

    fn lay(&self, b: &mut Batch, skin: &[[Vertex; 3]]) {
        let fur = &self.fur;
        let w = fur.thick * 0.62;
        // The end that shows runs from dark to light, to a dark rim.
        let tones = [fur.root, fur.root, fur.tip, fur.tip * 0.6];
        for r in &self.roots {
            let t = &skin[r.face as usize];
            let s = r.seat(t);
            let (color, dir) = (s.color * r.shade, (s.along + s.out * 0.22).normalize_or(s.out));
            let p = s.at + s.out * fur.thick * 0.04;
            let joint = |along: f32, radius: f32| (p + dir * fur.length * along, radius, s.out);
            let path = [joint(0.0, w * 0.8), joint(0.55, w), joint(0.85, w * 0.6), joint(1.0, 0.0)];
            b.blade(&path, |i| color * tones[i], t[0].material, 0.3, 0.7);
        }
    }

    /// Moves the tips of the locks, and gives how far each has drifted from where it would hang.
    fn sway(&mut self, skin: impl Fn(u32) -> [Vertex; 3], dt: f32, wind: Vec3) -> Vec<Vec3> {
        let (fur, roots) = (self.fur, &self.roots);
        // Where the tips of the locks would hang, each after its own.
        let lying = |s: &Seat| (s.out * 0.55 + s.along * s.lean).normalize_or(s.out) * fur.length;
        let dt = dt.clamp(0.0, 0.1);
        let steps = (dt / STEP).ceil().max(1.0);
        let h = dt / steps;
        let drifts = self
            .tips
            .iter_mut()
            .map(|tip| {
                let r = &roots[tip.root as usize];
                let s = r.seat(&skin(r.face));
                let rest = s.at + lying(&s);
                // Put down at rest at first, and after a jump as in a cut to another place.
                if !self.started || tip.rest.distance(rest) > 1.0f32.max(fur.length * 3.0) {
                    (tip.at, tip.speed, tip.rest) = (rest, Vec3::ZERO, rest);
                }
                for n in 1..=steps as usize {
                    let time = self.time + h * n as f32;
                    let gust = 0.3 + 1.4 * noise(vec2(time * 1.7, s.at.x + s.at.y) + s.at.z);
                    let goal = tip.rest.lerp(rest, n as f32 / steps);
                    let pull = (goal - tip.at) * 260.0 + Vec3::NEG_Z * GRAVITY * 0.3 + wind * gust * 9.0 * fur.length;
                    tip.speed += (pull - tip.speed * 16.0) * h;
                    tip.at += tip.speed * h;
                }
                tip.rest = rest;
                // Never into the skin.
                let off = (tip.at - rest).clamp_length_max(fur.length * 0.8);
                off - s.out * off.dot(s.out).min(0.0)
            })
            .collect();
        (self.started, self.time) = (true, self.time + dt);
        drifts
    }

    fn comb(&mut self, b: &mut Batch, skin: &[[Vertex; 3]], dt: f32, wind: Vec3) {
        let drifts = self.sway(|face| skin[face as usize], dt, wind);
        let fur = self.fur;
        for r in &self.roots {
            let t = &skin[r.face as usize];
            let s = r.seat(t);
            let astray = (s.along * r.astray.x + s.across * r.astray.y + s.out * r.astray.z.abs()) * fur.unkempt;
            let long = fur.length * r.long;
            let up = (s.out + s.along * s.lean * 0.5 + astray * 0.5).normalize_or(s.out);
            let over = (s.out * 0.4 + s.along * s.lean + astray).normalize_or(s.out);
            // Drawn together towards the tip of its lock.
            let gather = -(s.across * r.aside.y / 1.6 + s.along * r.aside.x * 0.4) * self.lock_size * self.clump;
            let drift = drifts[r.lock as usize];
            let mid = s.at + up * long * 0.45 + gather * 0.4 + drift * 0.3;
            let end = mid + over * long * 0.55 + gather * 0.6 + drift * 0.7;
            // A lock is lit as the round thing it is, and dark where it meets the next.
            let rim = r.aside.length().min(1.2);
            let side = (s.across * r.aside.y + s.along * r.aside.x * 0.6) * 0.9 * self.clump;
            let round = (s.out + side).normalize_or(s.out);
            let dark = 1.0 - 0.6 * self.clump * rim * rim;
            let color = s.color * r.shade * tint(r.lock);
            let w = fur.thick * 0.5;
            let path = [(s.at, w, round), (mid, w * 0.8, round), (end, 0.0, round)];
            b.strand(&path, color * fur.root * dark, color * fur.tip * (0.5 + 0.5 * dark), t[0].material);
        }
    }
}

/// Points along a lock, the root included.
const JOINTS: usize = 8;
/// Longest step it is moved by, in seconds.
const STEP: f32 = 1.0 / 120.0;
const GRAVITY: f32 = 9.8;
/// How far a curl turns over one unit of length, in radians.
const COILS: f32 = 40.0;

struct Lock {
    /// Where it grows from the head, and which way, as the head has them.
    root: Vec3,
    out: Vec3,
    at: Vec<Vec3>,
    speed: Vec<Vec3>,
    /// How it lies on a head it was cut for.
    laid: Option<Laid>,
}

/// The rings of a `Hair::cap`, and the corners to each.
const RINGS: usize = 6;
const AROUND: usize = 24;

/// Hair, a mane or a tail: locks that hang, swing and blow about, each drawn as a few strands. One belongs to one head,
/// and is kept from frame to frame.
pub struct Hair {
    /// 0 falls limp from its roots, 1 keeps its shape.
    pub stiffness: f32,
    /// 0 is straight, 1 is ringlets.
    pub curl: f32,
    /// Width of a strand at its root. Too thin for a pixel, it breaks into dots.
    pub thick: f32,
    /// How far the strands of a lock stand from one another at the root.
    pub spread: f32,
    /// Strands to a lock.
    pub strands: usize,
    /// How many times a second it swings on, carried along stiffly with the head in between, so that its characters keep
    /// still. Give it its figure's `Rig::rate`, or it flickers on a body that holds its poses. 0 is at every step.
    pub rate: f32,
    length: f32,
    locks: Vec<Lock>,
    /// The head as of the last step, once there was one.
    head: Option<(Vec3, Quat)>,
    /// The head as it last swung, and the time since that the `rate` holds back.
    swung: Option<(Vec3, Quat)>,
    held: f32,
    time: f32,
    /// The head it was cut for, and the middles of its buns.
    skull: Option<Skull>,
    buns: Vec<(Vec3, f32)>,
    /// What lies beneath its locks, by rings of `AROUND` and one, from the crown to the hairline.
    cap: Vec<Vec3>,
}

impl Hair {
    /// Hair of `length`, one lock to each of `roots`: where it grows, measured from the middle of the head, and the way
    /// it grows there. `scalp` makes them for a plain head.
    pub fn new(roots: &[(Vec3, Vec3)], length: f32) -> Self {
        let lock = |&(root, out): &(Vec3, Vec3)| Lock {
            root,
            out: out.normalize_or(Vec3::Z),
            at: vec![Vec3::ZERO; JOINTS],
            speed: vec![Vec3::ZERO; JOINTS],
            laid: None,
        };
        Self {
            stiffness: 0.15,
            curl: 0.0,
            thick: 0.035,
            spread: 0.05,
            strands: 4,
            rate: 0.0,
            length,
            locks: roots.iter().map(lock).collect(),
            head: None,
            swung: None,
            held: 0.0,
            time: 0.0,
            skull: None,
            buns: Vec::new(),
            cap: Vec::new(),
        }
    }

    /// Hair cut and combed for a head shaped like an ellipsoid of `radii`, whose face looks along `face`, in about
    /// `locks` locks: 90 will do. It lies along the head as real hair does, keeps out of it by itself, and only what
    /// hangs from it swings.
    pub fn cut(radii: Vec3, face: Vec3, cut: &Cut, locks: usize) -> Self {
        let skull = Skull::new(radii, face);
        let size = skull.size();
        let (laid, buns) = lay(skull, cut, locks);
        Self {
            stiffness: 0.3,
            curl: cut.curl,
            thick: size * 0.2,
            buns,
            cap: skull.cap(RINGS, AROUND, size * 0.05, cut.hairline),
            ..Self::laid(skull, laid, HAIRY / locks.max(1) as f32, cut.length * 2.0 * radii.z)
        }
    }

    /// A beard for the same head, in about `locks` locks: 60 will do. It is a `Hair` of its own beside the one on the
    /// head, so it may have another colour: step and draw both.
    pub fn beard(radii: Vec3, face: Vec3, beard: &Beard, locks: usize) -> Self {
        let skull = Skull::new(radii, face);
        let laid = lay_beard(skull, beard, locks);
        Self {
            stiffness: 0.4,
            curl: beard.curl,
            thick: skull.size() * 0.17,
            ..Self::laid(skull, laid, BEARDED / locks.max(1) as f32, beard.length.max(beard.moustache) * 2.0 * radii.z)
        }
    }

    /// Hair that lies on `skull`, each lock with `share` of a ball to cover.
    fn laid(skull: Skull, laid: Vec<Laid>, share: f32, length: f32) -> Self {
        let lock = |laid: Laid| Lock {
            root: laid.path[0],
            out: skull.out(laid.path[0]),
            at: vec![Vec3::ZERO; laid.path.len()],
            speed: vec![Vec3::ZERO; laid.path.len()],
            laid: Some(laid),
        };
        Self {
            // As far as from one lock to the next, so that no skin shows between.
            spread: skull.size() * (share * 2.0 * TAU).sqrt(),
            strands: 5,
            locks: laid.into_iter().map(lock).collect(),
            skull: Some(skull),
            ..Self::new(&[], length)
        }
    }

    /// Lets `dt` seconds pass, with the head now at `at` and turned by `turn`. The hair stays out of `balls`, each a middle
    /// and a radius: give it the shoulders, and the head itself unless
    /// the hair was `cut` for it. A jump farther than its own length, as in a cut to
    /// another place, puts it down there at rest.
    pub fn step(&mut self, dt: f32, at: Vec3, turn: Quat, wind: Vec3, balls: &[(Vec3, f32)]) {
        let near = |h: &(Vec3, Quat)| h.0.distance(at) <= self.length.max(1.0);
        let (from, faced) = self.head.filter(near).unwrap_or_else(|| {
            self.locks.iter_mut().for_each(|lock| lock.rest(at, turn, self.length));
            (at, turn)
        });
        let new = !self.head.is_some_and(|h| near(&h));
        // With no time to move in, it stays on the head as that was.
        if dt <= 0.0 && !new {
            return;
        }
        let (mut dt, mut from, mut faced) = (dt, from, faced);
        if self.rate > 0.0 && !new {
            self.held += dt.min(1.0);
            let poses = (self.held * self.rate + 1e-3).floor();
            if poses < 1.0 {
                self.carry((at, turn));
                return;
            }
            dt = poses / self.rate;
            self.held = (self.held - dt).max(0.0);
            (from, faced) = self.swung.unwrap_or((from, faced));
            self.carry((from, faced));
        }
        self.head = Some((at, turn));
        self.swung = self.head;
        let steps = (dt.clamp(0.0, 0.1) / STEP).ceil() as usize;
        let h = dt.clamp(0.0, 0.1) / steps.max(1) as f32;
        for n in 1..=steps {
            let t = n as f32 / steps as f32;
            let (at, turn) = (from.lerp(at, t), faced.slerp(turn, t));
            self.time += h;
            for (i, lock) in self.locks.iter_mut().enumerate() {
                // No two locks catch the same gust, or they would move as one sheet.
                let gust = 0.3 + 1.4 * noise(vec2(self.time * 1.7 + i as f32 * 0.21, i as f32 * 0.37));
                lock.swing(h, at, turn, self.length, self.stiffness, wind * gust, balls, self.skull);
            }
        }
    }

    /// Moves it stiffly along with the head.
    fn carry(&mut self, to: (Vec3, Quat)) {
        let Some((from, faced)) = self.head.replace(to) else { return };
        let turn = to.1 * faced.inverse();
        for lock in &mut self.locks {
            lock.at.iter_mut().for_each(|p| *p = to.0 + turn * (*p - from));
            lock.speed.iter_mut().for_each(|v| *v = turn * *v);
        }
    }

    /// Models it as of the last `step`, in colours from `root` to `tip`.
    pub fn draw(&self, b: &mut Batch, root: Vec3, tip: Vec3, material: Material) {
        let first = b.indices.len();
        match &self.skull {
            Some(skull) => self.draw_cut(b, skull, root, tip, material),
            None => self.draw_loose(b, root, tip, material),
        }
        b.hair.push(first..b.indices.len());
    }

    fn draw_loose(&self, b: &mut Batch, root: Vec3, tip: Vec3, material: Material) {
        let Some((middle, turn)) = self.head else { return };
        let last = (JOINTS - 1) as f32;
        // A curl needs more points than the lock it winds about: some six to a turn.
        let rows = if self.curl > 0.0 { JOINTS.max((self.length * COILS) as usize).min(64) } else { JOINTS };
        for (i, lock) in self.locks.iter().enumerate() {
            let mut rng = seeded(i as u32 + 1);
            let lock_shade = seeded(i as u32 * 7 + 3).range(0.75, 1.25);
            let out = turn * lock.out;
            let u = turn * lock.out.any_orthonormal_vector();
            let v = out.cross(u);
            // The strands of a lock wind together, or no ringlet would show.
            let phase = rng.range(0.0, TAU);
            for _ in 0..self.strands {
                let aside = rng.direction() * rng.range(0.3, 1.0) * self.spread;
                let (shade, long) = (rng.range(0.75, 1.2), rng.range(0.8, 1.0));
                let path: Vec<Joint> = (0..rows)
                    .map(|row| {
                        let t = row as f32 / (rows - 1) as f32;
                        let (k, part) = ((t * long * last) as usize, (t * long * last).fract());
                        let at = lock.at[k].lerp(lock.at[(k + 1).min(JOINTS - 1)], part);
                        let coil = Vec2::from_angle(phase + t * self.length * COILS) * self.curl * 0.3 * t.min(0.2);
                        // A lock draws together towards its end.
                        let off = aside * (1.0 - 0.6 * t) * (1.0 - 0.6 * self.curl) + coil;
                        // It thins out to nothing.
                        let radius = self.thick * 0.5 * (1.0 - t.powi(3));
                        // Lit as part of the round lock it is in.
                        let rounded = (u * aside.x + v * aside.y) / self.spread.max(1e-4) * 0.8;
                        let normal = ((at - middle).normalize_or(out) + rounded).normalize_or(out);
                        (at + u * off.x + v * off.y, radius, normal)
                    })
                    .collect();
                // Darker at the rim of its lock.
                let shade = shade * lock_shade * (1.1 - 0.4 * (aside.length() / self.spread.max(1e-4)).powi(2));
                b.strand(&path, root * shade, tip * shade, material as u8 as f32);
            }
        }
    }

    /// In three layers: a cap down to the hairline, a broad dark strand to each lock for its body, and thin ones on that.
    fn draw_cut(&self, b: &mut Batch, skull: &Skull, root: Vec3, tip: Vec3, material: Material) {
        let Some((middle, turn)) = self.head else { return };
        let size = skull.size();
        let base = b.vertices.len();
        let shaded = if self.locks.is_empty() { root } else { root * 0.7 }.max(Vec3::splat(0.004));
        b.vertices.extend(self.cap.iter().map(|&p| Vertex {
            pos: middle + turn * p,
            normal: turn * (p / (skull.radii * skull.radii)).normalize_or(Vec3::Z),
            color: shaded,
            material: material as u8 as f32,
        }));
        if !self.cap.is_empty() {
            b.stitch(base, RINGS + 1, AROUND + 1);
        }
        for &(at, radius) in &self.buns {
            b.blob(middle + turn * at, Vec3::splat(radius), 0.0, shaded, material);
        }
        for (i, lock) in self.locks.iter().enumerate() {
            let Some(laid) = &lock.laid else { continue };
            let mut rng = seeded(i as u32 + 1);
            let lock_shade = seeded(i as u32 * 7 + 3).range(0.8, 1.2);
            let at: Vec<Vec3> = lock.at.iter().map(|p| turn.inverse() * (p - middle)).collect();
            let last = (at.len() - 1) as f32;
            let long = at.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
            // Waves are some half a head long, ringlets a third of that.
            let turns = long / (size * (1.6 - 1.0 * self.curl));
            let rows = if laid.plait {
                at.len().max((long / size * 8.0) as usize).min(64)
            } else if self.curl > 0.0 {
                at.len().max((turns * 7.0) as usize).min(64)
            } else {
                at.len()
            };
            let on_head = laid.middle == Vec3::ZERO;
            // Where the lock is at `t` along it, out of the head there, and across it.
            let frame = |t: f32| {
                let (k, part) = ((t * last) as usize, (t * last).fract());
                let next = (k + 1).min(at.len() - 1);
                let p = at[k].lerp(at[next], part);
                let out = if laid.stands {
                    lock.out.any_orthonormal_vector()
                } else if on_head {
                    skull.out(p)
                } else {
                    (p - laid.middle).normalize_or(Vec3::Z)
                };
                let dir = (at[next] - at[next - 1]).normalize_or(Vec3::NEG_Z);
                let side = dir.cross(out).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
                (p, out, side)
            };
            let phase = rng.range(0.0, TAU);
            let strands = if laid.plait { 3 } else { self.strands };
            for n in 0..strands {
                // The first strand is the body of the lock. A bun has its own.
                let body = n == 0 && !laid.plait && on_head;
                let aside = if body { Vec2::ZERO } else { rng.direction() * rng.range(0.3, 1.0) * self.spread };
                let (shade, long) = (rng.range(0.8, 1.15), if body { 0.92 } else { rng.range(0.85, 1.0) });
                let path: Vec<Joint> = (0..rows)
                    .map(|row| {
                        let t = row as f32 / (rows - 1) as f32;
                        let (p, out, side) = frame(t * long);
                        let (off, radius) = if laid.plait {
                            let a = (t * rows as f32 / 8.0 + n as f32 / 3.0) * TAU;
                            let slim = (1.0 - 0.6 * t.powi(4)) * size;
                            (vec2(a.sin() * 0.13, (a * 2.0).sin() * 0.08) * slim, slim * 0.13)
                        } else {
                            let coil = Vec2::from_angle(phase + t * turns * TAU) * self.curl.sqrt() * size * 0.16;
                            let wide = laid.wide.0 + (laid.wide.1 - laid.wide.0) * t;
                            let fat = if body { 1.4 } else { 0.55 };
                            // Blunt but for its last bit, or the ends would look moth-eaten.
                            let thin = 1.0 - 0.7 * t.powi(4);
                            (
                                vec2(aside.x, aside.y.abs() * 0.35) * wide + coil * (t * 4.0).min(1.0),
                                self.thick * fat * thin,
                            )
                        };
                        let mut p = p + side * off.x + out * off.y;
                        if on_head {
                            p = skull.clear(p, size * 0.06);
                        }
                        let rounded = side * off.x / self.spread.max(1e-4) * 0.5;
                        (middle + turn * p, radius, turn * (out + rounded).normalize_or(out))
                    })
                    .collect();
                let shade = shade * lock_shade * if body { 0.65 } else { 1.0 };
                b.strand(&path, root * shade, tip * shade * laid.end, material as u8 as f32);
            }
        }
    }
}

impl Lock {
    /// The way the piece that ends in joint `i` lies when the hair is as combed, and its length.
    fn combed(&self, i: usize, length: f32) -> (Vec3, f32) {
        if let Some(laid) = &self.laid {
            let piece = laid.path[i] - laid.path[i - 1];
            return (piece.normalize_or(Vec3::NEG_Z), piece.length());
        }
        // Out of the head, then down.
        let t = i as f32 / (JOINTS - 1) as f32;
        let way = (self.out * (1.0 - t).powi(3) + Vec3::NEG_Z * 1.4 * t).normalize_or(self.out);
        (way, length / (JOINTS - 1) as f32)
    }

    fn rest(&mut self, at: Vec3, turn: Quat, length: f32) {
        self.at[0] = at + turn * self.root;
        for i in 1..self.at.len() {
            let (way, seg) = self.combed(i, length);
            // In this order, for in another it rounds otherwise, and hair would no longer fall just as it always has.
            let piece = if self.laid.is_some() { turn * way * seg } else { turn * way * length / (JOINTS - 1) as f32 };
            self.at[i] = self.at[i - 1] + piece;
        }
        self.speed.fill(Vec3::ZERO);
    }

    #[allow(clippy::too_many_arguments)]
    fn swing(
        &mut self,
        h: f32,
        at: Vec3,
        turn: Quat,
        length: f32,
        stiffness: f32,
        wind: Vec3,
        balls: &[(Vec3, f32)],
        skull: Option<Skull>,
    ) {
        self.at[0] = at + turn * self.root;
        let mut free = 0;
        if let Some(laid) = &self.laid {
            // What lies on the head goes where the head goes.
            free = laid.free;
            for i in 1..=free {
                self.at[i] = at + turn * laid.path[i];
            }
        }
        let last = (self.at.len() - 1 - free) as f32;
        for i in free + 1..self.at.len() {
            let was = self.at[i];
            let (way, seg) = self.combed(i, length);
            let t = (i - free) as f32 / last;
            // The air carries it along, the ends more than what is near the head.
            let drag = 1.0 - (-3.0 * h).exp();
            let mut speed = self.speed[i];
            speed += (wind * (0.4 + t) - speed) * drag + Vec3::NEG_Z * GRAVITY * h;
            let mut p = was + speed * h;
            // It grows out of the head stiffly, and is freer towards its end.
            let hold = 40.0 * stiffness * (1.0 - 0.7 * t) + 90.0 * (1.0 - t).powi(6);
            let combed = self.at[i - 1] + turn * way * seg;
            p = p.lerp(combed, 1.0 - (-hold * h).exp());
            // Out of what is in the way, and back to its length, over and over, as each undoes a little of the other.
            for _ in 0..4 {
                if let Some(skull) = skull {
                    p = at + turn * skull.clear(turn.inverse() * (p - at), skull.size() * 0.08);
                }
                for &(c, r) in balls {
                    let off = p - c;
                    if off.length_squared() < r * r {
                        p = c + off.normalize_or(Vec3::Z) * r;
                    }
                }
                p = self.at[i - 1] + (p - self.at[i - 1]).normalize_or(Vec3::NEG_Z) * seg;
            }
            self.at[i] = p;
            // Capped, for a head may be flung about faster than any hair.
            self.speed[i] = ((p - was) / h).clamp_length_max(30.0);
        }
    }
}

/// Roots for a head shaped like an ellipsoid of `radii`, whose face looks along `face`: evenly over its crown, sides
/// and back, down to the nape, and combed back from the face.
pub fn scalp(radii: Vec3, face: Vec3, locks: usize) -> Vec<(Vec3, Vec3)> {
    let face = face.normalize_or(Vec3::X);
    // About this share of a ball has hair on it.
    let spread = (locks as f32 / 0.56).ceil().max(1.0);
    (0..spread as usize)
        .map(|i| {
            // Evenly spaced points on a ball, by the golden angle.
            let z = 1.0 - (i as f32 + 0.5) / spread * 2.0;
            (Vec2::from_angle(i as f32 * 2.399_963) * (1.0 - z * z).sqrt()).extend(z)
        })
        .filter(|d| d.z > -0.35 && d.dot(face) < 0.1 + 0.85 * d.z.max(0.0))
        .map(|d| (d * radii, ((d / radii).normalize_or(d) - face * 1.2).normalize_or(d)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ball(stretch: f32) -> Batch {
        let mut b = Batch::default();
        b.blob(Vec3::ZERO, vec3(1.0, 1.0, stretch), 0.0, Vec3::ONE, Material::Cloth);
        b
    }

    #[test]
    fn a_coat_grows_outwards_and_stays_in_its_place() {
        let grown = |stretch: f32| {
            let mut b = ball(stretch);
            let bare = b.vertices.len();
            b.fur(0, &Fur { lie: Vec3::X * 2.0, unkempt: 1.0, ..Default::default() });
            b.vertices.split_off(bare)
        };
        let (one, two) = (grown(1.0), grown(1.0));
        assert!(one.len() > 12 * 9000 && one.iter().all(|v| v.pos.is_finite() && v.pos.length() > 0.9));
        let mut b = Batch::default();
        b.append(&ball(1.0));
        let bald = crate::trace::solids(&b).len();
        b.fur(0, &Fur::default());
        let mut twice = ball(1.0);
        twice.append(&b);
        twice.append(&ball(1.0));
        assert_eq!(crate::trace::solids(&twice).len(), bald * 3, "fur throws no shadow, and all else does");
        assert!(one.iter().zip(&two).all(|(a, b)| a.pos == b.pos));
        // Stretched a little, no tuft goes elsewhere: what is new is only just coming up.
        assert!(one[..12 * 20].iter().zip(&grown(1.001)).all(|(a, b)| a.pos.distance(b.pos) < 0.02));
    }

    #[test]
    fn a_painted_shadow_grows_none_and_fur_may_start_at_the_end() {
        let mut b = Batch::default();
        b.blob(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ZERO, Material::Glow);
        let bare = b.vertices.len();
        b.fur(0, &Fur::default());
        b.fur(b.indices.len(), &Fur::default());
        assert_eq!(b.vertices.len(), bare);
    }

    #[test]
    fn hair_hangs_blows_keeps_its_length_and_out_of_the_way() {
        let head = |x: f32| [(vec3(x, 0.0, 2.0), 0.2), (vec3(x, 0.0, 1.5), 0.3)];
        let roots = scalp(Vec3::splat(0.2), Vec3::X, 60);
        assert!((50..=70).contains(&roots.len()));
        let mut hair = Hair::new(&roots, 0.7);
        let mean = |h: &Hair| h.locks.iter().map(|l| l.at[JOINTS - 1]).sum::<Vec3>() / h.locks.len() as f32;
        let run = |h: &mut Hair, wind: Vec3| {
            (0..180).for_each(|_| h.step(1.0 / 60.0, head(0.0)[0].0, Quat::IDENTITY, wind, &head(0.0)))
        };
        run(&mut hair, Vec3::ZERO);
        let still = mean(&hair);
        assert!(still.z < 1.7);
        run(&mut hair, Vec3::Y * 8.0);
        assert!(mean(&hair).y > still.y + 0.1);
        // Flung about, and then moved to another place at once.
        for n in 0..240 {
            let x = (n as f32 * 0.4).sin() * 0.8 + if n > 200 { 500.0 } else { 0.0 };
            hair.step(
                [0.05, 0.0, 0.004][n % 3],
                head(x)[0].0,
                Quat::from_rotation_z(n as f32),
                Vec3::Y * 50.0,
                &head(x),
            );
            for lock in &hair.locks {
                let x = hair.head.unwrap().0.x;
                assert!(lock.at.windows(2).all(|p| (p[0].distance(p[1]) - 0.1).abs() < 0.001));
                assert!(
                    lock.at.iter().all(|p| p.distance(head(x)[0].0) > 0.15),
                    "{n} through the head {}",
                    lock.at.iter().map(|p| p.distance(head(x)[0].0)).fold(9.0, f32::min)
                );
            }
        }
    }

    #[test]
    fn hair_moves_alike_at_any_frame_rate() {
        let sway = |rate: usize| {
            let mut hair = Hair::new(&[(Vec3::ZERO, Vec3::X)], 1.0);
            for n in 0..=rate {
                hair.step(1.0 / rate as f32, vec3(n as f32 / rate as f32, 0.0, 0.0), Quat::IDENTITY, Vec3::ZERO, &[]);
            }
            hair.locks[0].at[JOINTS - 1]
        };
        assert!(sway(30).distance(sway(120)) < 0.05, "{} {}", sway(30), sway(120));
    }

    #[test]
    fn hair_of_a_rate_keeps_its_shape_between_swings_and_still_swings() {
        let mut hair = Hair::new(&scalp(Vec3::splat(0.2), Vec3::X, 20), 0.8);
        hair.rate = 12.0;
        let shape = |hair: &Hair| {
            let (at, turn) = hair.head.unwrap();
            hair.locks.iter().map(|l| turn.inverse() * (l.at[JOINTS - 1] - at)).collect::<Vec<_>>()
        };
        let (mut old, mut changes) = (Vec::new(), 0);
        for i in 0..=60 {
            let t = i as f32 / 60.0;
            hair.step(1.0 / 60.0, Vec3::X * t, Quat::from_rotation_z(t), Vec3::Y, &[]);
            let new = shape(&hair);
            changes += (i > 0 && new.iter().zip(&old).any(|(a, b): (&Vec3, &Vec3)| a.distance(*b) > 1e-4)) as u32;
            old = new;
        }
        assert_eq!(changes, 12);
    }

    #[test]
    fn cut_hair_lies_still_on_the_head_and_swings_below_it() {
        let radii = vec3(0.16, 0.16, 0.2);
        let mut hair = Hair::cut(radii, Vec3::X, &Cut::named("long").unwrap(), 60);
        let shoulders = [(vec3(0.0, 0.0, 1.55), 0.2)];
        let mut b = Batch::default();
        hair.draw(&mut b, Vec3::ONE, Vec3::ONE, Material::Cloth);
        assert!(b.indices.is_empty(), "drawn before the first step");
        for n in 0..240 {
            let at = vec3((n as f32 * 0.1).sin() * 0.3, 0.0, 2.0);
            let turn = Quat::from_rotation_z((n as f32 * 0.05).sin());
            hair.step([1.0 / 60.0, 0.05, 0.0][n % 3], at, turn, Vec3::Y * 5.0, &shoulders);
            let (at, turn) = hair.head.unwrap();
            for lock in &hair.locks {
                let laid = lock.laid.as_ref().unwrap();
                for (i, p) in lock.at.iter().enumerate() {
                    let local = turn.inverse() * (*p - at);
                    assert!((local / radii).length() > 0.93, "{n} through the head at {local}");
                    assert!(i > laid.free || local.distance(laid.path[i]) < 1e-3, "{n} slides on the head");
                }
            }
        }
        hair.draw(&mut b, Vec3::ONE, Vec3::ONE, Material::Cloth);
        assert!(!b.indices.is_empty() && b.vertices.iter().all(|v| v.pos.is_finite() && v.normal.is_normalized()));
        // The same every time, or it would flicker.
        let mut again = Batch::default();
        hair.draw(&mut again, Vec3::ONE, Vec3::ONE, Material::Cloth);
        assert!(b.vertices.iter().zip(&again.vertices).all(|(a, b)| a.pos == b.pos));
    }

    #[test]
    fn a_beard_and_hair_that_stands_draw_whole() {
        let radii = vec3(0.16, 0.16, 0.2);
        let all = BEARDS.iter().map(|b| Hair::beard(radii, Vec3::X, &b.1, 60));
        for mut hair in all.chain(CUTS.iter().map(|c| Hair::cut(radii, Vec3::X, &c.1, 60))) {
            let mut b = Batch::default();
            for _ in 0..30 {
                hair.step(0.02, Vec3::Z, Quat::IDENTITY, Vec3::Y * 5.0, &[]);
            }
            hair.draw(&mut b, Vec3::ONE, Vec3::ONE, Material::Cloth);
            assert!(!b.indices.is_empty() && b.vertices.iter().all(|v| v.pos.is_finite() && v.normal.is_normalized()));
        }
    }

    #[test]
    fn zones_comb_one_coat_many_ways() {
        let fur = Fur { lie: Vec3::NEG_Z, ..PELTS[1].1 };
        let zone = |x: f32, lie: Vec3, length: f32| Zone { at: Vec3::X * x, reach: 0.5, lie, length };
        let (b, zones) = (ball(1.0), [zone(1.0, Vec3::Y * 2.0, 3.0), zone(-1.0, Vec3::NEG_Y * 2.0, 0.5)]);
        let coat = Coat::zoned(&b, 0, fur, Kind::Hair, &zones);
        let skin = triangles(&b, 0);
        let mean = |x: f32| {
            let near = coat.roots.iter().filter_map(|r| {
                let s = r.seat(&skin[r.face as usize]);
                (s.at.distance(Vec3::X * x) < 0.3).then_some((s.along, r.long))
            });
            let all: Vec<_> = near.collect();
            let n = all.len() as f32;
            (all.iter().map(|a| a.0).sum::<Vec3>() / n, all.iter().map(|a| a.1).sum::<f32>() / n)
        };
        let ((front, long), (back, short)) = (mean(1.0), mean(-1.0));
        assert!(front.y > 0.8 && back.y < -0.8 && long > short * 3.0, "{front} {long} {back} {short}");
        // With none it is the plain coat.
        let same = |a: &Root, b: &Root| a.comb == b.comb && a.long == b.long && a.at == b.at;
        let (plain, none) = (Coat::new(&b, 0, fur, Kind::Hair), Coat::zoned(&b, 0, fur, Kind::Hair, &[]));
        assert!(plain.roots.iter().zip(&none.roots).all(|(a, b)| same(a, b)));
    }

    const COAT: Fur = Fur {
        length: 0.12,
        thick: 0.025,
        density: 300.0,
        lie: Vec3::NEG_Z,
        unkempt: 0.2,
        root: Vec3::splat(0.7),
        tip: Vec3::splat(1.25),
        wind: Vec3::ZERO,
        time: 0.0,
    };

    /// A ball moved by `to`, and the coat it grows in one step.
    fn grown(coat: &mut Coat, to: Vec3, dt: f32) -> Vec<Vertex> {
        let mut b = ball(1.0);
        b.vertices.iter_mut().for_each(|v| v.pos += to);
        let bare = b.vertices.len();
        assert!(coat.grow(&mut b, 0, dt, Vec3::ZERO));
        b.vertices.split_off(bare)
    }

    #[test]
    fn a_kept_coat_is_the_same_for_the_same_shape_and_keeps_its_roots_as_it_turns() {
        for kind in [Kind::Hair, Kind::Scales] {
            let fur = Fur { thick: 0.15, length: 0.22, ..COAT };
            let plant = || Coat::new(&ball(1.0), 0, fur, kind);
            let (mut one, mut two) = (plant(), plant());
            let still = grown(&mut one, Vec3::ZERO, 0.0);
            assert!(
                still.len() > 1000 && still.iter().zip(grown(&mut two, Vec3::ZERO, 0.0)).all(|(a, b)| a.pos == b.pos)
            );
            let turn = Quat::from_rotation_x(1.0);
            let turned = |mut b: Batch| {
                b.vertices.iter_mut().for_each(|v| (v.pos, v.normal) = (turn * v.pos, turn * v.normal));
                b
            };
            let mut b = turned(ball(1.0));
            let bare = b.vertices.len();
            assert!(plant().grow(&mut b, 0, 0.0, Vec3::ZERO));
            // The first ring of a thread is its root.
            let each = (still.len()) / one.roots.len();
            let root = |v: &[Vertex]| (v[0].pos + v[1].pos + v[2].pos) / 3.0;
            let (still, bent) = (still.chunks(each), b.vertices[bare..].chunks(each));
            // A scale stands a hair off the skin, and its flat ring is not centred on its path.
            assert!(still.zip(bent).all(|(a, b)| (turn * root(a)).distance(root(b)) < 0.02), "{kind:?}");
        }
    }

    #[test]
    fn a_coat_for_the_graphics_card_sways_and_darkens_alike_and_keeps_its_roots() {
        for kind in [Kind::Hair, Kind::Scales] {
            let fur = Fur { length: 0.1, thick: 0.1, ..Default::default() };
            let mut both = [(); 2].map(|_| Coat::new(&ball(1.0), 0, fur, kind));
            let mut held: Option<Arc<Vec<Strand>>> = None;
            for stretch in [1.0, 1.1, 1.3] {
                let (mut solid, mut card) = (ball(stretch), ball(stretch));
                let bare = card.vertices.len();
                assert!(
                    both[0].grow(&mut solid, 0, 0.02, Vec3::X) && both[1].grow_instanced(&mut card, 0, 0.02, Vec3::X)
                );
                assert_eq!(card.vertices.len(), bare, "no strand is made of solids");
                assert!(card.vertices.iter().zip(&solid.vertices).all(|(a, b)| a.pos == b.pos && a.color == b.color));
                assert!(both[0].tips.iter().zip(&both[1].tips).all(|(a, b)| a.at == b.at));
                let grown = &card.coats[0];
                assert_eq!(grown.strands.len() * kind.indices(), solid.indices.len() - card.indices.len());
                assert_eq!(grown.texels.len(), 3 + both[1].tips.len() + 3 * bare);
                assert!(held.is_none_or(|h| Arc::ptr_eq(&h, &grown.strands)), "sent again though nothing changed");
                held = Some(grown.strands.clone());
            }
            let coat = &mut both[1];
            let mut turned = ball(1.0);
            turned.indices.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
            assert!(coat.grow_instanced(&mut turned, 0, 0.02, Vec3::X));
            assert!(!Arc::ptr_eq(held.as_ref().unwrap(), &turned.coats[0].strands), "another shape, but the old roots");
            let mut bad = ball(1.0);
            bad.vertices[0].pos.x = f32::NAN;
            let color = bad.vertices[1].color;
            assert!(!coat.grow_instanced(&mut bad, 0, 0.02, Vec3::X) && bad.coats.is_empty());
            assert!(bad.vertices[1].color == color && !coat.grow_instanced(&mut bad, 3, 0.02, Vec3::X));
        }
    }

    #[test]
    fn a_coat_lags_then_settles_alike_at_any_frame_rate() {
        let run = |rate: usize| {
            let mut coat = Coat::new(&ball(1.0), 0, COAT, Kind::Hair);
            grown(&mut coat, Vec3::ZERO, 0.0);
            // Carried along for half a second, then held.
            (1..=rate / 2)
                .for_each(|n| _ = grown(&mut coat, Vec3::X * 2.0 * n as f32 / rate as f32, 1.0 / rate as f32));
            let moving = coat.tips[0].at - coat.tips[0].rest;
            (0..rate * 2).for_each(|_| _ = grown(&mut coat, Vec3::X, 1.0 / rate as f32));
            (moving, coat.tips[0].at - coat.tips[0].rest)
        };
        let (slow, fast) = (run(30), run(120));
        // At rest gravity alone holds it off, by a hundredth.
        assert!(slow.0.x < -0.05 && slow.1.length() < 0.02, "{slow:?}");
        assert!(slow.0.distance(fast.0) < 0.02 && slow.1.distance(fast.1) < 0.005, "{slow:?} {fast:?}");
    }

    #[test]
    fn scales_stand_evenly_in_rows_and_black_grows_nothing() {
        let fur = Fur { thick: 0.15, length: 0.22, ..COAT };
        let shape = ball(1.0);
        let coat = Coat::new(&shape, 0, fur, Kind::Scales);
        let skin = triangles(&shape, 0);
        let at: Vec<Vec3> = coat.roots.iter().map(|r| r.seat(&skin[r.face as usize]).at).collect();
        // The row round the middle of the ball, in order of angle.
        let pitch = 0.55 * 0.22;
        let mut round: Vec<f32> = at.iter().filter(|p| p.z.abs() < pitch / 4.0).map(|p| p.y.atan2(p.x)).collect();
        round.sort_by(f32::total_cmp);
        let gaps: Vec<f32> = round.windows(2).map(|w| w[1] - w[0]).collect();
        let mean = gaps.iter().sum::<f32>() / gaps.len() as f32;
        assert!(round.len() > 30 && gaps.iter().all(|g| (g - mean).abs() < mean * 0.15), "{gaps:?}");

        let mut b = Batch::default();
        b.blob(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ZERO, Material::Glow);
        for kind in [Kind::Hair, Kind::Scales] {
            let bare = b.vertices.len();
            assert!(Coat::new(&b, 0, fur, kind).grow(&mut b, 0, 0.1, Vec3::X) && b.vertices.len() == bare);
        }
        // Fewer triangles than it was planted on.
        let (mut coat, mut none) = (Coat::new(&shape, 0, COAT, Kind::Hair), Batch::default());
        assert!(!coat.grow(&mut none, 0, 0.1, Vec3::ZERO) && !coat.grow(&mut ball(1.0), 3, 0.1, Vec3::ZERO));
    }

    #[test]
    fn a_coat_darkens_the_skin_beneath_and_a_strand_alone_is_a_lock_of_its_own() {
        let mut b = ball(1.0);
        let bare = b.vertices.len();
        // Too sparse for any to have been made a lock's middle by chance.
        let mut coat = Coat::new(&b, 0, Fur { density: 1.0, ..COAT }, Kind::Hair);
        assert!(!coat.roots.is_empty() && coat.roots.iter().all(|r| (r.lock as usize) < coat.tips.len()));
        assert!(
            coat.roots
                .iter()
                .enumerate()
                .all(|(i, r)| r.aside == Vec2::ZERO || coat.tips[r.lock as usize].root != i as u32)
        );
        assert!(coat.grow(&mut b, 0, 0.0, Vec3::ZERO));
        assert!(b.vertices[..bare].iter().all(|v| v.color.distance(COAT.root * 0.6) < 1e-6));
    }
}
