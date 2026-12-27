//! Light traced with rays against triangles, in plain Rust. Rays run from the two lights and fill
//! images that `lit()` in `shaders/common.glsl` reads: a map all round the lantern, redrawn every
//! frame, and one of how far down the moon reaches, drawn once for the wood and patched where the
//! figures stand.
use super::mesh::{Batch, Material};
use super::probes::Probes;
use glam::{UVec2, Vec2, Vec3, Vec3A, uvec2, vec2, vec3};
use std::f32::consts::TAU;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, Mutex};

/// Toward the moon.
pub const MOON: Vec3 = vec3(-0.76, 0.08, 0.64);
/// The lantern's map: columns round it, rows from straight down to straight up.
pub const LANTERN_SIZE: UVec2 = uvec2(256, 64);
/// Distance stored as 1.0 in the lantern's map.
pub const LANTERN_FAR: f32 = 16.0;
/// Ground units to a texel of the moon's map.
pub const MOON_TEXEL: f32 = 0.125;
/// Heights in the moon's map run from `MOON_LOW`, below any ground, over `MOON_SPAN`.
pub const MOON_LOW: f32 = -2.0;
pub const MOON_SPAN: f32 = 16.0;

/// Toward the viewer from anywhere (the camera is orthographic), mirrored in still water.
const MIRRORED: Vec3 = vec3(0.612, 0.612, 0.5);
/// How far over the ground the view runs for each unit it falls.
pub const SLANT: Vec2 = vec2(MIRRORED.x / MIRRORED.z, MIRRORED.y / MIRRORED.z);
const DAMP: f32 = 3.5;
/// Texels to the side of a square traced in one go, against the trees that can reach it.
const TILE: usize = 32;
const LEAF: usize = 4;
/// Figures this near the lantern cast nothing: whoever carries it must not stand in its light.
const CARRIED: f32 = 0.7;

#[derive(Clone, Copy)]
pub struct Tri {
    a: Vec3,
    ab: Vec3,
    ac: Vec3,
    color: Vec3,
}

#[derive(Clone, Copy)]
struct Bounds {
    lo: Vec3A,
    hi: Vec3A,
}

impl Bounds {
    const NONE: Self = Self { lo: Vec3A::INFINITY, hi: Vec3A::NEG_INFINITY };

    fn join(self, o: Self) -> Self {
        Self { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi) }
    }
}

/// A tree of boxes laid out as a heap: node `i` has children `2i+1` and `2i+2`, and the last row
/// are leaves of `LEAF` triangles each.
pub struct Bvh {
    tris: Vec<Tri>,
    nodes: Vec<Bounds>,
    first_leaf: usize,
}

/// Orders triangles so that every half of every half lies together, as the tree's shape wants them.
fn halve(tris: &mut [Tri], room: usize) {
    if tris.len() <= LEAF {
        return;
    }
    let half = room / 2;
    if tris.len() <= half {
        return halve(tris, half);
    }
    let mid = |t: &Tri| t.a + (t.ab + t.ac) / 3.0;
    let (lo, hi) =
        tris.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), t| (lo.min(mid(t)), hi.max(mid(t))));
    let wide = hi - lo;
    let axis = if wide.x >= wide.y.max(wide.z) {
        0
    } else if wide.y >= wide.z {
        1
    } else {
        2
    };
    tris.select_nth_unstable_by(half, |a, b| mid(a)[axis].total_cmp(&mid(b)[axis]));
    let (l, r) = tris.split_at_mut(half);
    halve(l, half);
    halve(r, half);
}

/// What of a batch stops light. Ground and water only receive it; pure black is a painted shadow, and
/// fur leaves the shadow to what it grows on.
pub fn solids(b: &Batch) -> Vec<Tri> {
    let mut furry = b.shadowless.iter().peekable();
    b.indices
        .as_chunks::<3>()
        .0
        .iter()
        .enumerate()
        .filter(move |(n, _)| {
            while furry.next_if(|r| r.end <= n * 3).is_some() {}
            furry.peek().is_none_or(|r| n * 3 < r.start)
        })
        .filter_map(|(_, i)| {
            let [a, p, q] = [0, 1, 2].map(|k| &b.vertices[i[k] as usize]);
            let flat =
                [Material::Ground, Material::Water].map(|m| m as u8 as f32).contains(&(a.material % crate::mesh::FINE));
            let (ab, ac) = (p.pos - a.pos, q.pos - a.pos);
            (!flat && a.color != Vec3::ZERO && ab.cross(ac).length_squared() > 1e-12).then_some(Tri {
                a: a.pos,
                ab,
                ac,
                color: a.color,
            })
        })
        .collect()
}

/// Needles and leaves: one small triangle for each glyph that moves in the wind above the ground.
fn leaves(b: &Batch) -> Vec<Tri> {
    b.glyphs
        .iter()
        .filter(|g| g.sway > 0.0 && g.pos.z > 0.9)
        .map(|g| {
            let turn = g.pos.x * 91.0 + g.pos.y * 57.0;
            let ab = vec3(turn.cos(), turn.sin(), 0.3) * g.size * 0.45;
            let ac = vec3(-turn.sin(), turn.cos(), 0.5) * g.size * 0.45;
            Tri { a: g.pos - (ab + ac) / 3.0, ab, ac, color: g.color }
        })
        .collect()
}

impl Tri {
    pub(super) fn color(&self) -> Vec3 {
        self.color
    }

    pub(super) fn normal(&self) -> Vec3 {
        self.ab.cross(self.ac).normalize()
    }
}

impl Bvh {
    /// Takes the triangles as they come: quick, and good enough where neighbours are built in turn.
    pub fn new(tris: Vec<Tri>) -> Self {
        let leaves = tris.len().div_ceil(LEAF).max(1).next_power_of_two();
        let first_leaf = leaves - 1;
        let mut nodes = vec![Bounds::NONE; 2 * leaves - 1];
        for (n, run) in nodes[first_leaf..].iter_mut().zip(tris.chunks(LEAF)) {
            for t in run {
                let (p, q) = (t.a + t.ab, t.a + t.ac);
                *n = n.join(Bounds { lo: t.a.min(p).min(q).into(), hi: t.a.max(p).max(q).into() });
            }
        }
        for i in (0..first_leaf).rev() {
            nodes[i] = nodes[2 * i + 1].join(nodes[2 * i + 2]);
        }
        Self { tris, nodes, first_leaf }
    }

    /// Sorts them first, for what is built once and traced for good.
    fn sorted(mut tris: Vec<Tri>) -> Self {
        let room = LEAF * tris.len().div_ceil(LEAF).max(1).next_power_of_two();
        halve(&mut tris, room);
        Self::new(tris)
    }

    pub(super) fn lo(&self) -> Vec3 {
        self.nodes[0].lo.into()
    }

    pub(super) fn hi(&self) -> Vec3 {
        self.nodes[0].hi.into()
    }

    /// Pulls `far` in to the first triangle met between `near` and `far`, and gives that triangle.
    pub(super) fn hit(&self, from: Vec3, dir: Vec3, near: f32, far: &mut f32) -> Option<&Tri> {
        let inv = Vec3A::from(dir).recip();
        let origin = Vec3A::from(from);
        let back = Vec3A::from(dir).cmplt(Vec3A::ZERO);
        // Where the ray enters a box, or infinity if it misses it.
        let enter = |n: &Bounds, far: f32| {
            let t0 = ((Vec3A::select(back, n.hi, n.lo) - origin) * inv).max_element().max(near);
            let t1 = ((Vec3A::select(back, n.lo, n.hi) - origin) * inv).min_element().min(far);
            if t0 <= t1 { t0 } else { f32::INFINITY }
        };
        let mut found = None;
        if enter(&self.nodes[0], *far) == f32::INFINITY {
            return found;
        }
        let mut stack = [(0usize, 0f32); 32];
        let (mut top, mut at) = (0, 0);
        loop {
            if at >= self.first_leaf {
                let first = (at - self.first_leaf) * LEAF;
                let run = first.min(self.tris.len())..(first + LEAF).min(self.tris.len());
                for t in &self.tris[run] {
                    let p = dir.cross(t.ac);
                    let inv = 1.0 / t.ab.dot(p);
                    let s = from - t.a;
                    let u = s.dot(p) * inv;
                    let q = s.cross(t.ab);
                    let v = dir.dot(q) * inv;
                    let d = t.ac.dot(q) * inv;
                    if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && d > near && d < *far {
                        (*far, found) = (d, Some(t));
                    }
                }
            } else {
                let (l, r) = (2 * at + 1, 2 * at + 2);
                let (tl, tr) = (enter(&self.nodes[l], *far), enter(&self.nodes[r], *far));
                let (n, tn, f, tf) = if tl <= tr { (l, tl, r, tr) } else { (r, tr, l, tl) };
                if tf < f32::INFINITY {
                    stack[top] = (f, tf);
                    top += 1;
                }
                if tn < f32::INFINITY {
                    at = n;
                    continue;
                }
            }
            loop {
                if top == 0 {
                    return found;
                }
                top -= 1;
                if stack[top].1 < *far {
                    at = stack[top].0;
                    break;
                }
            }
        }
    }
}

/// Work lent to a thread of the pool, and where it says it has finished.
type Job = (&'static (dyn Fn() + Sync), Sender<()>);

/// A thread for each core but the caller's, kept for good: starting threads every frame made the
/// NVIDIA driver on Windows stall for a tenth of a second at a time.
static WORKERS: LazyLock<Vec<Sender<Job>>> = LazyLock::new(|| {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let worker = |_| {
        let (tx, rx) = channel::<Job>();
        std::thread::spawn(move || {
            for (job, done) in rx {
                job();
                let _ = done.send(());
            }
        });
        tx
    };
    (1..cores).map(worker).collect()
});

/// Fills `out`, `run` items at a time, over all cores. `work` must not call this itself: it would
/// wait for the very thread it runs on.
pub(super) fn bands<T: Send>(out: &mut [T], run: usize, work: impl Fn(usize, &mut [T]) + Sync) {
    let next = Mutex::new(out.chunks_mut(run).enumerate());
    let job = || {
        loop {
            let Some((i, run)) = next.lock().unwrap().next() else { break };
            work(i, run)
        }
    };
    let job: &(dyn Fn() + Sync) = &job;
    // SAFETY: only the lifetime changes. No worker touches `job` after it has answered or dropped
    // its `done`, and this function neither returns nor unwinds before every one of them has.
    let lent = unsafe { std::mem::transmute::<&(dyn Fn() + Sync), &'static (dyn Fn() + Sync)>(job) };
    let (done, finished) = channel();
    let sent = WORKERS.iter().filter(|w| w.send((lent, done.clone())).is_ok()).count();
    drop(done);
    let own = catch_unwind(AssertUnwindSafe(job));
    // A worker that panics drops its `done` unanswered, so this ends, one short.
    let answered = finished.iter().count();
    if let Err(panic) = own {
        resume_unwind(panic);
    }
    assert_eq!(answered, sent, "a tracing thread panicked");
}

/// 0..1 as 16 bits, high byte first: 8 would move shadow edges in visible steps.
fn sixteen(x: f32) -> [u8; 2] {
    ((x.clamp(0.0, 1.0) * 65535.0) as u16).to_be_bytes()
}

/// The direction a texel of the lantern's map looks in. Rows crowd toward level, where the shadows are.
fn lantern_ray(x: usize, y: usize) -> Vec3 {
    let s = (y as f32 + 0.5) / LANTERN_SIZE.y as f32 * 2.0 - 1.0;
    let z = s * s.abs();
    let (sin, cos) = ((x as f32 + 0.5) / LANTERN_SIZE.x as f32 * TAU).sin_cos();
    let level = (1.0 - z * z).sqrt();
    vec3(cos * level, sin * level, z)
}

/// The wood as the rays see it, and the two images made from it, RGBA.
#[derive(Default)]
pub struct Light {
    trees: Vec<Bvh>,
    probes: Probes,
    pub lantern: Vec<u8>,
    /// Texels of the moon's map, which starts at the world's origin.
    pub size: UVec2,
    /// RG: the height the moonlight reaches down to. B: the water here mirrors a tree.
    pub moon: Vec<u8>,
}

impl Light {
    pub fn new(chunks: &[(Vec2, Batch)]) -> Self {
        let build = |tris: fn(&Batch) -> Vec<Tri>| {
            let mut trees: Vec<Option<Bvh>> = chunks.iter().map(|_| None).collect();
            bands(&mut trees, 1, |i, o| o[0] = Some(Bvh::sorted(tris(&chunks[i].1))));
            trees.into_iter().flatten().collect::<Vec<_>>()
        };
        let trees = build(solids);
        let crowns = build(leaves);

        // Water is told apart by the box round each batch's share of it.
        let water: Vec<(Vec3, Vec3)> = chunks
            .iter()
            .filter_map(|(_, b)| {
                let wet = b.vertices.iter().filter(|v| v.material == Material::Water as u8 as f32);
                wet.map(|v| (v.pos, v.pos)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            })
            .collect();

        // Where the ground lies under the water of its batch.
        let mut shore: Vec<Vec2> = Vec::new();
        for (_, b) in chunks {
            let of = |m: Material| b.vertices.iter().filter(move |v| v.material == m as u8 as f32);
            if let Some(level) = of(Material::Water).map(|v| v.pos.z).next() {
                shore.extend(of(Material::Ground).filter(|v| v.pos.z < level).map(|v| v.pos.truncate()));
            }
        }

        let far = chunks.iter().flat_map(|c| &c.1.vertices).fold(Vec2::ZERO, |m, v| m.max(v.pos.truncate()));
        let size = (far / (MOON_TEXEL * TILE as f32)).ceil().max(Vec2::ONE).as_uvec2() * TILE as u32;
        let width = size.x as usize;
        let mut moon = vec![0u8; width * size.y as usize * 4];
        let all: Vec<&Bvh> = trees.iter().chain(&crowns).collect();
        let top = all.iter().fold(1.0f32, |top, t| top.max(t.hi().z)) + 0.1;
        let to_moon = MOON.normalize();
        let lean = to_moon / to_moon.z;
        bands(&mut moon, width * TILE * 4, |row, texels| {
            for tile in 0..width / TILE {
                let lo = vec2(tile as f32, row as f32) * (TILE as f32 * MOON_TEXEL);
                let hi = lo + TILE as f32 * MOON_TEXEL;
                // Trees in the slanted column over this square.
                let shift = lean * top;
                let near = reaching(&all, lo.min(lo + shift.truncate()), hi.max(hi + shift.truncate()));
                // And those the mirrored rays off this square can run into.
                let wet = water.iter().find(|w| w.0.truncate().cmplt(hi).all() && w.1.truncate().cmpgt(lo).all());
                let shift = MIRRORED / MIRRORED.z * top;
                let mirrored = wet.map(|w| (w, reaching(&all, lo, hi + shift.truncate())));
                let banks: Vec<Vec2> =
                    shore.iter().copied().filter(|p| p.cmpgt(lo - DAMP).all() && p.cmplt(hi + DAMP).all()).collect();
                for y in 0..TILE {
                    for x in 0..TILE {
                        let g = lo + (vec2(x as f32, y as f32) + 0.5) * MOON_TEXEL;
                        let texel = &mut texels[(y * width + tile * TILE + x) * 4..][..4];
                        texel[..2].copy_from_slice(&sixteen((height(&near, g, top) - MOON_LOW) / MOON_SPAN));
                        let d = banks.iter().fold(DAMP * DAMP, |d, p| d.min(p.distance_squared(g))).sqrt() / DAMP;
                        texel[3] = ((1.0 - d * d * (3.0 - 2.0 * d)) * 255.0) as u8;
                        let Some((w, near)) = &mirrored else { continue };
                        if g.cmpge(w.0.truncate()).all() && g.cmple(w.1.truncate()).all() {
                            let mut far = top / MIRRORED.z;
                            let from = g.extend(w.0.z);
                            let tree = near.iter().any(|t| t.hit(from, MIRRORED.normalize(), 0.0, &mut far).is_some());
                            texel[2] = if tree { 255 } else { 0 };
                        }
                    }
                }
            }
        });
        let lantern = vec![255; (LANTERN_SIZE.x * LANTERN_SIZE.y * 4) as usize];
        Self { trees, probes: Probes::default(), lantern, size, moon }
    }

    /// 0..1: how near water `p` is.
    pub(super) fn damp(&self, p: Vec2) -> f32 {
        let at = (p / MOON_TEXEL).floor().as_ivec2();
        if at.min_element() < 0 || at.cmpge(self.size.as_ivec2()).any() {
            return 0.0;
        }
        self.moon[(at.y as usize * self.size.x as usize + at.x as usize) * 4 + 3] as f32 / 255.0
    }

    /// Redraws the distance to the first blocker all round a lantern lighting `radius` about it.
    pub fn trace_lantern(&mut self, from: Vec3, radius: f32, figures: &Bvh) {
        let radius = radius.min(LANTERN_FAR);
        let near: Vec<(&Bvh, f32)> = self
            .trees
            .iter()
            // Past his hand and the glass.
            .map(|t| (t, 0.2))
            .chain([(figures, CARRIED)])
            .filter(|(t, _)| (from.max(t.lo()).min(t.hi()) - from).length() < radius)
            .collect();
        let width = LANTERN_SIZE.x as usize;
        bands(&mut self.lantern, width * 4 * 4, |band, texels| {
            for (i, texel) in texels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let dir = lantern_ray(i % width, band * 4 + i / width);
                // Nothing lies under the ground.
                let mut far = if dir.z < 0.0 { radius.min((from.z + 0.3) / -dir.z) } else { radius };
                let met = near.iter().fold(false, |met, (t, past)| t.hit(from, dir, *past, &mut far).is_some() | met);
                texel[..2].copy_from_slice(&sixteen(if met { far / LANTERN_FAR } else { 1.0 }));
            }
        });
    }

    /// See `Probes::forget`.
    pub fn forget(&mut self) {
        self.probes.forget();
    }

    /// This frame's probes round `centre`, lit by the lantern as last traced. RGBA, see `probes`.
    pub fn trace_probes(&mut self, centre: Vec2, lamp: (Vec3, f32, Vec3), time: f32) -> &[u8] {
        self.probes.update(&self.trees, &self.lantern, centre, lamp, time)
    }

    /// The probes' image as last traced.
    pub fn probe_texels(&self) -> &[u8] {
        &self.probes.texels
    }

    /// Where on the moon's map figures can throw shadows, looking no further than `reach` from `about`.
    /// First texel and size.
    pub fn footprint(&self, figures: &Bvh, about: Vec2, reach: f32) -> Option<(UVec2, UVec2)> {
        if figures.tris.is_empty() {
            return None;
        }
        let (lo, hi) = (figures.lo(), figures.hi());
        let slant = MOON.truncate() / MOON.z;
        let (a, b) = (slant * lo.z, slant * hi.z);
        let min = (lo.truncate() - a.max(b)).max(about - reach);
        let max = (hi.truncate() - a.min(b)).min(about + reach);
        let texel = |p: Vec2| p.max(Vec2::ZERO).as_uvec2().min(self.size);
        let (first, end) = (texel(min / MOON_TEXEL), texel((max / MOON_TEXEL).ceil()));
        (end.x > first.x && end.y > first.y).then(|| (first, end - first))
    }

    /// The texels of the moon's map in a rectangle, with the figures' shadows laid over the wood's.
    pub fn patch(&self, (first, size): (UVec2, UVec2), figures: Option<&Bvh>) -> Vec<u8> {
        let top = figures.map_or(0.0, |f| f.hi().z + 0.1);
        let mut out = Vec::with_capacity((size.x * size.y * 4) as usize);
        for y in first.y..first.y + size.y {
            let row = (y * self.size.x + first.x) as usize * 4;
            out.extend_from_slice(&self.moon[row..row + size.x as usize * 4]);
        }
        if let Some(figures) = figures {
            bands(&mut out, size.x as usize * 4, |y, row| {
                for (x, texel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let g = ((first + uvec2(x as u32, y as u32)).as_vec2() + 0.5) * MOON_TEXEL;
                    let cast = sixteen((height(&[figures], g, top) - MOON_LOW) / MOON_SPAN);
                    if cast > [texel[0], texel[1]] {
                        texel[..2].copy_from_slice(&cast);
                    }
                }
            });
        }
        out
    }
}

/// Whether a lantern sees `d` away in the direction `dir`, by its map.
pub(super) fn lantern_seen(map: &[u8], dir: Vec3, d: f32) -> f32 {
    let column = (dir.y.atan2(dir.x) / TAU).rem_euclid(1.0) * LANTERN_SIZE.x as f32;
    let row = (0.5 + 0.5 * dir.z.signum() * dir.z.abs().sqrt()) * LANTERN_SIZE.y as f32;
    let at = ((row as u32).min(LANTERN_SIZE.y - 1) * LANTERN_SIZE.x + (column as u32).min(LANTERN_SIZE.x - 1)) as usize;
    let blocker = u16::from_be_bytes([map[at * 4], map[at * 4 + 1]]) as f32 / 65535.0 * LANTERN_FAR;
    1.0 - ((d - blocker - 0.05) / 0.25).clamp(0.0, 1.0)
}

/// The trees whose boxes overlap a square of ground.
pub(super) fn reaching<'a>(trees: &[&'a Bvh], lo: Vec2, hi: Vec2) -> Vec<&'a Bvh> {
    let over = |t: &&Bvh| t.lo().truncate().cmple(hi).all() && t.hi().truncate().cmpge(lo).all();
    trees.iter().copied().filter(over).collect()
}

/// The height the moon's light first meets something on its way down past `top` to the ground at `g`.
fn height(trees: &[&Bvh], g: Vec2, top: f32) -> f32 {
    let to_moon = MOON.normalize();
    let from = g.extend(0.0) + to_moon / to_moon.z * top;
    let mut far = (top - MOON_LOW) / to_moon.z;
    for t in trees {
        t.hit(from, -to_moon, 0.0, &mut far);
    }
    top - far * to_moon.z
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rand::Rng;

    fn block(centre: Vec3, half: f32) -> Batch {
        let mut b = Batch::default();
        b.block(centre, Vec3::splat(half), 0.0, Vec3::ONE, Material::Wood);
        b
    }

    fn read(texel: &[u8]) -> f32 {
        u16::from_be_bytes([texel[0], texel[1]]) as f32 / 65535.0
    }

    #[test]
    fn bands_fill_every_row_once_each_time() {
        let mut rows = vec![0; 1000];
        for call in 1..=50 {
            bands(&mut rows, 7, |i, run| {
                for (k, row) in run.iter_mut().enumerate() {
                    *row += i * 7 + k;
                }
            });
            assert!(rows.iter().enumerate().all(|(n, &r)| r == n * call));
        }
    }

    #[test]
    fn the_tree_finds_what_trying_every_triangle_finds() {
        let mut rng = Rng::new(3);
        let mut point = |spread: f32| vec3(rng.unit(), rng.unit(), rng.unit()) * spread - spread * 0.5;
        let tris: Vec<Tri> =
            (0..300).map(|_| Tri { a: point(20.0), ab: point(3.0), ac: point(3.0), color: Vec3::ONE }).collect();
        let every = Bvh { nodes: vec![], first_leaf: 0, tris: tris.clone() };
        let tree = Bvh::sorted(tris);
        let mut met = 0;
        for _ in 0..500 {
            let (from, dir) = (point(30.0), point(2.0).normalize());
            let mut slow = 40.0;
            for t in &every.tris {
                Bvh::new(vec![*t]).hit(from, dir, 0.0, &mut slow);
            }
            let mut far = 40.0;
            met += tree.hit(from, dir, 0.0, &mut far).is_some() as usize;
            assert_eq!(far, slow);
        }
        assert!(met > 20);
        assert!(Bvh::new(Vec::new()).hit(Vec3::ZERO, vec3(-1.0, 0.0, 1.0), 0.0, &mut 9.0).is_none());
    }

    #[test]
    fn a_block_shadows_the_lantern_only_its_own_way() {
        let mut light = Light::new(&[(Vec2::ZERO, block(vec3(5.0, 0.0, 1.0), 0.5))]);
        light.trace_lantern(vec3(0.0, 0.0, 1.0), 10.0, &Bvh::new(Vec::new()));
        let row = LANTERN_SIZE.y as usize / 2;
        let seen = |x: usize| read(&light.lantern[(row * LANTERN_SIZE.x as usize + x) * 4..]) * LANTERN_FAR;
        assert!((seen(0) - 4.5).abs() < 0.05, "{}", seen(0));
        assert_eq!(seen(LANTERN_SIZE.x as usize / 4), LANTERN_FAR);
        assert_eq!(seen(LANTERN_SIZE.x as usize / 2), LANTERN_FAR);
    }

    #[test]
    fn whoever_carries_the_lantern_does_not_shade_it() {
        let mut light = Light::new(&[]);
        let from = vec3(0.0, 0.0, 1.0);
        let seen = |light: &Light| lantern_seen(&light.lantern, Vec3::X, 5.0);
        light.trace_lantern(from, 10.0, &Bvh::new(solids(&block(vec3(0.4, 0.0, 1.0), 0.2))));
        assert_eq!(seen(&light), 1.0);
        light.trace_lantern(from, 10.0, &Bvh::new(solids(&block(vec3(2.0, 0.0, 1.0), 0.5))));
        assert_eq!(seen(&light), 0.0);
    }

    #[test]
    fn the_moon_is_blocked_down_slant_of_a_block_and_figures_add_to_it() {
        // A floor to give the map its size, and a block held over it.
        let mut b = block(vec3(3.0, 3.0, 2.0), 0.4);
        b.sheet(Vec2::ZERO, 8.0, 1, Material::Ground, |_| (0.0, Vec3::ONE));
        let light = Light::new(&[(Vec2::ZERO, b)]);
        let under = vec2(3.0, 3.0) - MOON.truncate() / MOON.z * 2.0;
        let at =
            |map: &[u8], width: u32, p: UVec2| read(&map[(p.y * width + p.x) as usize * 4..]) * MOON_SPAN + MOON_LOW;
        let texel = (under / MOON_TEXEL).as_uvec2();
        let beside = texel - uvec2(0, 20);
        assert!(at(&light.moon, light.size.x, texel) > 1.5);
        assert!(at(&light.moon, light.size.x, beside) <= MOON_LOW + 0.01);

        let figure = Bvh::new(solids(&block(vec3(3.0, 1.0, 1.0), 0.4)));
        let (first, size) = light.footprint(&figure, vec2(3.0, 3.0), 16.0).unwrap();
        let patch = light.patch((first, size), Some(&figure));
        let there = ((vec2(3.0, 1.0) - MOON.truncate() / MOON.z) / MOON_TEXEL).as_uvec2();
        assert!(at(&patch, size.x, there - first) > 0.5);
        assert!(at(&light.moon, light.size.x, there) <= MOON_LOW + 0.01);
    }
}
