//! Light traced with rays against triangles, in plain Rust. Rays run from the two lights and fill
//! images that `lit()` in `shaders/common.glsl` reads: a map all round the lantern, redrawn every
//! frame, and one of how far down the great light reaches, drawn when a world is loaded, anew as that light moves,
//! and patched where the figures stand. A world too large for one map (`Renderer::add`) has a window of it round the
//! camera instead, traced a tile at a time.
use super::glow::{self, Emitter, Glow, Shadowers};
use super::lamps::{LampGrid, Lamps};
use super::mesh::{Batch, Instance, Material, WATER_LEVEL, blended};
use super::probes::{self, Probes};
use super::renderer::{Heights, Lamp};
use super::shade::{Puff, Shade};
use glam::{IVec2, UVec2, Vec2, Vec3, Vec3A, ivec2, uvec2, vec2, vec3};
use std::f32::consts::TAU;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// Toward the moon, where the great light stands unless `renderer::Sky` says otherwise.
pub const MOON: Vec3 = vec3(-0.76, 0.08, 0.64);
/// The lantern's map: columns round it, rows from straight down to straight up.
pub const LANTERN_SIZE: UVec2 = uvec2(256, 64);
/// Bytes of that map; in a world with glass as many again follow, for the panes.
pub(super) const MAP: usize = (LANTERN_SIZE.x * LANTERN_SIZE.y * 4) as usize;
/// Distance stored as 1.0 in the lantern's map.
pub const LANTERN_FAR: f32 = 16.0;
/// Ground units to a texel of the moon's map.
pub const MOON_TEXEL: f32 = 0.125;
/// Heights in the moon's map run from `MOON_LOW`, below any ground, over `MOON_SPAN`.
pub const MOON_LOW: f32 = -2.0;
pub const MOON_SPAN: f32 = 16.0;
/// The span of a world with something too tall for that: heights then reach 62, a fourth as finely.
pub const TALL_SPAN: f32 = 64.0;

/// The span that holds what stands `top` high.
fn span_for(top: f32) -> f32 {
    if top > MOON_LOW + MOON_SPAN { TALL_SPAN } else { MOON_SPAN }
}

/// Past a range the map and the rays still reach this far, so that nothing lies on its very edge.
const MARGIN: f32 = 2.0;
/// With `Look::heights` the map lies at a height near the camera's target, in steps of this above the lowest point;
/// it follows once the target is `ASTRAY` from it, and a step past `LEAPT_UP` is traced at once.
const PLANE_STEP: f32 = 16.0;
const ASTRAY: f32 = 12.0;
const LEAPT_UP: f32 = 40.0;

/// How the great light's map holds what it does: traced `toward` the light, it lies at the height `base`, and its
/// heights run from `low` over `span`.
#[derive(Clone, Copy)]
pub(super) struct Plane {
    pub toward: Vec3,
    pub low: f32,
    pub span: f32,
    pub base: f32,
}

impl Plane {
    /// Ground units the way to the light runs for each unit it climbs.
    pub fn slant(&self) -> Vec2 {
        self.toward.truncate() / self.toward.z
    }

    /// Where on the map `p` is seen from the light.
    pub fn at(&self, p: Vec3) -> Vec2 {
        p.truncate() - self.slant() * (p.z - self.base)
    }
}

/// Stretches the heights of a map traced for the span `from` to the span `to`.
fn respan(map: &mut [u8], from: f32, to: f32) {
    for texel in map.as_chunks_mut::<4>().0 {
        let height = u16::from_be_bytes([texel[0], texel[1]]) as f32 / 65535.0 * from;
        texel[..2].copy_from_slice(&sixteen(height / to));
    }
}

/// Toward the viewer from anywhere (the camera is orthographic), mirrored in still water.
const MIRRORED: Vec3 = vec3(0.612, 0.612, 0.5);
/// How far over the ground the view runs for each unit it falls.
pub const SLANT: Vec2 = vec2(MIRRORED.x / MIRRORED.z, MIRRORED.y / MIRRORED.z);
const DAMP: f32 = 3.5;
/// Texels to the side of a square traced in one go, against the trees that can reach it.
const TILE: usize = 32;
const LEAF: usize = 4;
/// Triangles of the figures handed to a thread at a time.
pub(super) const SHARE: usize = 4096;
/// Figures this near the lantern cast nothing: whoever carries it must not stand in its light.
const CARRIED: f32 = 0.7;
/// A great light that has moved this far in radians has the map traced again, a little each frame; one that has
/// leapt has it traced all at once.
const MOVED: f32 = 0.006;
const LEAPT: f32 = 0.09;
/// What a frame may spend on that.
const SLICE: Duration = Duration::from_micros(1500);
/// And on looking round in the air for `Look::shadows`.
pub(super) const STAGE: Duration = Duration::from_micros(1000);
/// Texel rows handed to a thread at a time.
const STRIP: usize = 4;
/// Texels of a coming map the GPU draws in a trace.
const SHADED: usize = 1 << 18;
/// Tiles a trace hands the GPU to draw the heights of.
const DRAWN: usize = 64;
/// Tiles along a side of the window of a streamed world's map. 128 units: the widest view at a zoom of 0.4, turned
/// any way, with what stands tall below it, and room to trace what comes in before it is seen.
const TILES: i32 = 32;
const WINDOW: usize = TILES as usize * TILE;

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
    triangles(b, stops)
}

fn stops(material: f32) -> bool {
    let passed = [Material::Ground, Material::Water, Material::Paper, Material::Glass].map(|m| m as u8 as f32);
    !passed.contains(&material)
}

/// What of a batch is made of one material.
pub(super) fn made_of(b: &Batch, material: Material) -> Vec<Tri> {
    triangles(b, |m| m == material as u8 as f32)
}

fn triangles(b: &Batch, of: impl Fn(f32) -> bool) -> Vec<Tri> {
    let mut out = Vec::new();
    walk(b, |material, tri| {
        if of(material) {
            out.push(tri);
        }
    });
    out
}

/// `solids` of a batch, with those that glow marked (`Tri::glows`), and what glows, in one walk over it: each added to
/// its list where one is asked for.
pub(super) fn sort_out(b: &Batch, mut figures: Option<&mut Vec<Tri>>, mut glows: Option<&mut Vec<Tri>>) {
    if figures.is_none() && glows.is_none() {
        return;
    }
    walk(b, |material, tri| {
        let glow = material == Material::Glow as u8 as f32;
        if let Some(out) = figures.as_mut().filter(|_| stops(material)) {
            let color = if glow { Vec3::NEG_ONE } else { tri.color.max(Vec3::ZERO) };
            out.push(Tri { color, ..tri });
        }
        if let Some(out) = glows.as_mut().filter(|_| glow) {
            out.push(tri);
        }
    });
}

/// The triangles of a batch that are not fur, which is leapt over, as it may be most of them.
fn shadowing(b: &Batch) -> impl Iterator<Item = &[u32; 3]> {
    let all = b.indices.len();
    let mut from = 0;
    let bare = b.shadowless.iter().map(move |r| (r.start.min(all), r.end.min(all))).chain([(all, all)]);
    bare.flat_map(move |(start, end)| {
        let run = &b.indices[from.min(start)..start];
        from = from.max(end);
        run.as_chunks::<3>().0
    })
}

/// For a `Model`: the triangles of `solids` however it is bent, and whether each glows.
pub(super) fn casting(b: &Batch) -> Vec<([u32; 3], bool)> {
    let of = |i: &[u32; 3]| {
        let a = &b.vertices[i[0] as usize];
        let material = a.material % crate::mesh::FINE;
        (stops(material) && a.color != Vec3::ZERO).then_some((*i, material == Material::Glow as u8 as f32))
    };
    shadowing(b).filter_map(of).collect()
}

/// `sort_out` for instances: of each, bent as it now is, the triangles that stop light, if it is to throw shadows, and
/// what glows.
pub(super) fn bend(instances: &[(Instance, bool)]) -> Vec<[Vec<Tri>; 2]> {
    gathered(instances, 1, |one| {
        let (Instance { model, joints, .. }, casts) = &one[0];
        let all = model.vertices.iter().zip(&model.weights);
        let at: Vec<Vec3> = all
            .map(|(v, (at, much))| {
                let follows = at.iter().map(|&j| j as usize).zip(much.iter().copied());
                blended(joints, follows).transform_point3(v.pos)
            })
            .collect();
        let mut out = [Vec::with_capacity(if *casts { model.casts.len() } else { 0 }), Vec::new()];
        for &(i, glows) in &model.casts {
            let [a, p, q] = i.map(|i| at[i as usize]);
            let (ab, ac) = (p - a, q - a);
            let size = ab.cross(ac).length_squared();
            if !(size > 1e-12 && size.is_finite()) {
                continue;
            }
            let color = model.vertices[i[0] as usize].color;
            if *casts {
                out[0].push(Tri { a, ab, ac, color: if glows { Vec3::NEG_ONE } else { color.max(Vec3::ZERO) } });
            }
            if glows {
                out[1].push(Tri { a, ab, ac, color });
            }
        }
        out
    })
}

/// Every triangle of a batch that can stop or give light, with its material: not fur, pure black or without area.
fn walk(b: &Batch, mut each: impl FnMut(f32, Tri)) {
    for i in shadowing(b) {
        let [a, p, q] = [0, 1, 2].map(|k| &b.vertices[i[k] as usize]);
        let (ab, ac) = (p.pos - a.pos, q.pos - a.pos);
        if a.color != Vec3::ZERO && ab.cross(ac).length_squared() > 1e-12 {
            each(a.material % crate::mesh::FINE, Tri { a: a.pos, ab, ac, color: a.color });
        }
    }
}

/// Needles and leaves: one small triangle for each glyph that moves in the wind at these heights.
fn leaves(b: &Batch, ground: Option<&Bvh>, high: std::ops::Range<f32>) -> Vec<Tri> {
    let over = |p: Vec3| match ground {
        None => p.z,
        // How far over the ground under it, or all the way up where there is none.
        Some(ground) => {
            let mut far = f32::INFINITY;
            ground.hit(p + Vec3::Z * 0.05, Vec3::NEG_Z, 0.0, &mut far);
            far - 0.05
        }
    };
    b.glyphs
        .iter()
        .filter(|g| g.sway > 0.0 && Some(over(g.pos)).is_some_and(|z| z > high.start && z <= high.end))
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

    /// Whether it is a figure's that glows, as `sort_out` marks them: it does not shade the light of what glows.
    pub(super) fn glows(&self) -> bool {
        self.color.x < 0.0
    }

    pub(super) fn corners(&self) -> [Vec3; 3] {
        [self.a, self.a + self.ab, self.a + self.ac]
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

    pub(super) fn first_leaf(&self) -> usize {
        self.first_leaf
    }

    pub(super) fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    pub(super) fn tris(&self) -> &[Tri] {
        &self.tris
    }

    /// The tree as `shaders/trace.frag` reads it, added to `out`: two texels a node, its box, then three a triangle,
    /// its colour in their w. Gives where the nodes begin, the first leaf, and where the triangles begin.
    pub(super) fn texels(&self, out: &mut Vec<[f32; 4]>) -> [usize; 3] {
        let nodes = out.len();
        out.resize(nodes + self.texel_count(), [0.0; 4]);
        self.pack(&mut out[nodes..]);
        [nodes, self.first_leaf, nodes + 2 * self.nodes.len()]
    }

    /// Texels that `texels` adds.
    pub(super) fn texel_count(&self) -> usize {
        2 * self.nodes.len() + 3 * self.tris.len()
    }

    /// Writes `texels` over `out`, of `texel_count`, on all cores.
    pub(super) fn pack(&self, out: &mut [[f32; 4]]) {
        let bound = |v: Vec3A| v.clamp(Vec3A::splat(-1e30), Vec3A::splat(1e30)).extend(0.0).to_array();
        let (nodes, tris) = out.split_at_mut(2 * self.nodes.len());
        bands(nodes, 2 * SHARE, |i, texels| {
            for (two, n) in texels.as_chunks_mut::<2>().0.iter_mut().zip(&self.nodes[i * SHARE..]) {
                *two = [bound(n.lo), bound(n.hi)];
            }
        });
        bands(tris, 3 * SHARE, |i, texels| {
            for (three, t) in texels.as_chunks_mut::<3>().0.iter_mut().zip(&self.tris[i * SHARE..]) {
                *three = [(t.a, t.color.x), (t.ab, t.color.y), (t.ac, t.color.z)].map(|(v, c)| v.extend(c).to_array());
            }
        });
    }

    /// Its triangles' memory, emptied, for the next tree.
    pub(super) fn emptied(mut self) -> Vec<Tri> {
        self.tris.clear();
        self.tris
    }

    /// A tree over boxes. Each stands in it as a triangle from `lo` to `hi`, its place in `boxes` as its colour's x.
    pub(super) fn over(boxes: impl Iterator<Item = (Vec3, Vec3)>) -> Self {
        let stand = |(i, (lo, hi)): (usize, (Vec3, Vec3))| Tri {
            a: lo,
            ab: hi - lo,
            ac: Vec3::ZERO,
            color: vec3(i as f32, 0.0, 0.0),
        };
        Self::sorted(boxes.enumerate().map(stand).collect())
    }

    /// Pulls `far` in to the first triangle met between `near` and `far`, and gives that triangle.
    pub(super) fn hit(&self, from: Vec3, dir: Vec3, near: f32, far: &mut f32) -> Option<&Tri> {
        self.hit_of(from, dir, near, far, |_| true)
    }

    /// `hit`, only of those triangles that `counts` says.
    pub(super) fn hit_of(
        &self,
        from: Vec3,
        dir: Vec3,
        near: f32,
        far: &mut f32,
        counts: impl Fn(&Tri) -> bool,
    ) -> Option<&Tri> {
        let inv = Vec3A::from(dir).recip();
        let origin = Vec3A::from(from);
        // By `inv`, as -0.0 is not below zero: a light due east or overhead has such a part.
        let back = inv.cmplt(Vec3A::ZERO);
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
                    if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && d > near && d < *far && counts(t) {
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
    if out.len() <= run {
        // Not worth waking anyone for.
        if !out.is_empty() {
            work(0, out);
        }
        return;
    }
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

/// What `work` makes of each `run` of `items`, in their order, over all cores, by `bands`.
pub(super) fn gathered<T: Sync, R: Send>(items: &[T], run: usize, work: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let mut out: Vec<Option<R>> = items.chunks(run).map(|_| None).collect();
    bands(&mut out, 1, |i, out| out[0] = Some(work(&items[i * run..items.len().min((i + 1) * run)])));
    out.into_iter().flatten().collect()
}

/// 0..1 as 16 bits, high byte first: 8 would move shadow edges in visible steps.
pub(super) fn sixteen(x: f32) -> [u8; 2] {
    ((x.clamp(0.0, 1.0) * 65535.0) as u16).to_be_bytes()
}

/// A pane's colour in two bytes: 5 bits of red, 6 of green and 5 of blue.
fn dye(color: Vec3) -> [u8; 2] {
    let [r, g, b] = (color.clamp(Vec3::ZERO, Vec3::ONE) * vec3(31.0, 63.0, 31.0) + 0.5).to_array().map(|c| c as u16);
    (r << 11 | g << 5 | b).to_be_bytes()
}

/// The colour that `dye` packed. `dye()` in `common.glsl` is its twin.
fn dyed(bytes: [u8; 2]) -> Vec3 {
    let n = u16::from_be_bytes(bytes);
    vec3((n >> 11) as f32 / 31.0, (n >> 5 & 63) as f32 / 63.0, (n & 31) as f32 / 31.0)
}

/// The direction a texel of a lantern's map of this size looks in. Rows crowd toward level, where the shadows are.
pub(super) fn lantern_ray_of(x: usize, y: usize, size: UVec2) -> Vec3 {
    let s = (y as f32 + 0.5) / size.y as f32 * 2.0 - 1.0;
    let z = s * s.abs();
    let (sin, cos) = ((x as f32 + 0.5) / size.x as f32 * TAU).sin_cos();
    let level = (1.0 - z * z).sqrt();
    vec3(cos * level, sin * level, z)
}

/// What one chunk of the world is to the rays. Made on any thread.
pub(super) struct Part {
    solids: Bvh,
    crowns: Bvh,
    /// Leaves too low to throw a shadow in the great light, which still shut in what is under them.
    bushes: Bvh,
    paper: Bvh,
    glass: Bvh,
    /// What glows in it, not yet `lit`, and, if anything does, its solids that do not.
    glows: Vec<Emitter>,
    dark: Bvh,
    /// What rays meet in place of the plane at height 0, with `Look::heights`.
    ground: Bvh,
    /// The box round its share of the water.
    water: Option<(Vec3, Vec3)>,
    /// Where its ground lies under its water.
    shore: Vec<Vec2>,
    /// The box round everything it draws.
    pub(super) lo: Vec3,
    pub(super) hi: Vec3,
}

/// What a tree is made of, a bit each for the GPU's rays to pick by.
pub(super) const SOLID: u32 = 1;
pub(super) const CROWN: u32 = 2;
pub(super) const BUSH: u32 = 4;
pub(super) const PAPER: u32 = 8;
pub(super) const GLASS: u32 = 16;
/// Stands between what glows and what it lights.
pub(super) const DARK: u32 = 32;

impl Part {
    /// With `hills` its ground too, which then is all that the plane at height 0 is otherwise.
    pub(super) fn trees(&self, hills: bool) -> [(&Bvh, u32); 7] {
        static NONE: LazyLock<Bvh> = LazyLock::new(|| Bvh::new(Vec::new()));
        let ground = if hills { &self.ground } else { &NONE };
        let solid = if self.glows.is_empty() { SOLID | DARK } else { SOLID };
        let rest = [(&self.crowns, CROWN), (&self.bushes, BUSH), (&self.paper, PAPER), (&self.glass, GLASS)];
        let [a, b, c, d] = rest;
        [(&self.solids, solid), a, b, c, d, (&self.dark, DARK), (ground, SOLID | DARK)]
    }

    /// Its solids that do not glow.
    fn unlit(&self) -> &Bvh {
        if self.glows.is_empty() { &self.solids } else { &self.dark }
    }

    /// Tells leaves high and low by their height over the ground instead of over 0, for `Look::heights`.
    pub(super) fn on_hills(&mut self, b: &Batch) {
        let [crowns, bushes] =
            [0.9..f32::INFINITY, 0.3..0.9].map(|high| Bvh::sorted(leaves(b, Some(&self.ground), high)));
        (self.crowns, self.bushes) = (crowns, bushes);
    }

    pub(super) fn new(b: &Batch) -> Self {
        let of = |m: Material| b.vertices.iter().filter(move |v| v.material == m as u8 as f32);
        let water = of(Material::Water).map(|v| (v.pos, v.pos)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        let level = of(Material::Water).map(|v| v.pos.z).next();
        let under = |level| of(Material::Ground).filter(move |v| v.pos.z < level).map(|v| v.pos.truncate());
        let shore = level.into_iter().flat_map(under).collect();
        let loose = b.glyphs.iter().chain(&b.water).flat_map(|g| [g.pos - g.size, g.pos + g.size]);
        let (lo, hi) = b
            .vertices
            .iter()
            .map(|v| v.pos)
            .chain(loose)
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let (paper, glass) = (made_of(b, Material::Paper), made_of(b, Material::Glass));
        let (crowns, bushes) = (leaves(b, None, 0.9..f32::INFINITY), leaves(b, None, 0.3..0.9));
        let ground = Bvh::sorted(made_of(b, Material::Ground));
        let [solids, crowns, bushes, paper, glass] = [solids(b), crowns, bushes, paper, glass].map(Bvh::sorted);
        let glows = glow::glowing(b);
        let dark = if glows.is_empty() {
            Vec::new()
        } else {
            let shining = Material::Glow as u8 as f32;
            let passed = [Material::Ground, Material::Water, Material::Paper, Material::Glass].map(|m| m as u8 as f32);
            triangles(b, |m| m != shining && !passed.contains(&m))
        };
        let dark = Bvh::sorted(dark);
        Self { solids, crowns, bushes, paper, glass, glows, dark, ground, water, shore, lo, hi }
    }

    /// Its shore near enough to `p` to be all that tells how damp the ground there is.
    pub(super) fn damp(&self, p: Vec2) -> f32 {
        let at = ((p / MOON_TEXEL).floor() + 0.5) * MOON_TEXEL;
        wetness(self.shore.iter().copied(), at) as f32 / 255.0
    }
}

/// How near water `g` is, by the banks round it.
fn wetness(banks: impl Iterator<Item = Vec2>, g: Vec2) -> u8 {
    let d = banks.fold(DAMP * DAMP, |d, p| d.min(p.distance_squared(g))).sqrt() / DAMP;
    ((1.0 - d * d * (3.0 - 2.0 * d)) * 255.0) as u8
}

/// The parts' ground trees, where rays have to meet the ground: with `hills`, which is `Look::heights`.
fn ground_of(parts: &[Option<Part>], hills: bool) -> impl Iterator<Item = &Bvh> {
    let parts = hills.then_some(parts.iter().flatten());
    parts.into_iter().flatten().map(|p| &p.ground).filter(|t| !t.is_empty())
}

/// The window of a streamed world's map: which tiles of it, by slot, are behind.
struct Window {
    /// Wants tracing anew.
    dirty: Vec<bool>,
    /// Traced already for the light that is coming.
    done: Vec<bool>,
    /// Cleared and not traced since: it holds no heights.
    blank: Vec<bool>,
}

/// What the GPU has yet to draw of the moon's map, whose RG the CPU then leaves 0.
#[derive(Default)]
pub(super) struct Shading {
    /// Every slot that is not blank, or the whole map.
    pub all: bool,
    /// Slots of the window traced since.
    pub tiles: Vec<usize>,
    /// Slots to draw in the coming map besides its rows: those that changed while it was on its way.
    pub coming: Vec<usize>,
    /// Rows of the coming map, from and to.
    pub rows: Option<(usize, usize)>,
    /// The coming map is whole and goes into the map.
    pub turned: bool,
}

impl Shading {
    pub fn any(&self) -> bool {
        self.all || self.turned || self.rows.is_some() || !self.tiles.is_empty() || !self.coming.is_empty()
    }
}

/// The world tile a slot of the window holds, when the window starts at the tile `first`.
fn tile_in(slot: usize, first: IVec2) -> IVec2 {
    let slot = ivec2(slot as i32 % TILES, slot as i32 / TILES);
    first + (slot - first).rem_euclid(IVec2::splat(TILES))
}

/// Copies the `channels` of a tile's texels into its slot of the window. The panes' part of a tile, if it has one,
/// goes into theirs whole.
fn put_tile(map: &mut [u8], slot: usize, tile: &[u8], channels: std::ops::Range<usize>) {
    let (x, y) = (slot % TILES as usize * TILE, slot / TILES as usize * TILE);
    for (row, texels) in tile.as_chunks::<{ TILE * 4 }>().0.iter().enumerate() {
        let (y, channels) = if row < TILE { (y + row, channels.clone()) } else { (y + row - TILE + WINDOW, 0..4) };
        let into = &mut map[(y * WINDOW + x) * 4..][..TILE * 4];
        for (to, from) in into.as_chunks_mut::<4>().0.iter_mut().zip(texels.as_chunks::<4>().0) {
            to[channels.clone()].copy_from_slice(&from[channels.clone()]);
        }
    }
}

/// The wood as the rays see it, and the two images made from it, RGBA.
#[derive(Default)]
pub struct Light {
    shadowers: Shadowers,
    /// What glows of what moves, not yet `lit`, `Look::glow_light`, and that a chunk has come or gone since last lit.
    pub(super) movers: Vec<Emitter>,
    pub(super) glow_light: f32,
    moved: bool,
    /// By chunk, empty where one has been taken away.
    parts: Vec<Option<Part>>,
    /// The maps, mist and probes are drawn by `gpu`, so no rays are cast for them here. Nothing else says so.
    pub(super) gpu: bool,
    /// Keys of the parts changed since the GPU last took them.
    pub(super) fresh: Vec<usize>,
    pub(super) shading: Shading,
    probes: Probes,
    /// The coarse block round the fine one, see `Look::deep`.
    pub(super) deep: Probes,
    pub(super) lamps: Lamps,
    /// See `Look::shadows`.
    pub(super) shade: Shade,
    /// What the heights of `moon` run over from `low()`.
    pub(super) span: f32,
    /// `Look::heights`, as held.
    pub(super) range: Option<Heights>,
    /// The height the moon's map lies at, and the one it is wished at. 0 without a range.
    pub(super) base: f32,
    wish_base: f32,
    /// The height of the player, from which mist is measured. 0 without a range.
    pub(super) ground: f32,
    /// RG: how far the first blocker is, BA: the first paper. The panes' rows, RG: how far the first pane is, BA: its
    /// `dye`.
    pub lantern: Vec<u8>,
    /// Texels of the moon's map, which starts at the world's origin unless it is a window.
    pub size: UVec2,
    /// The world texel the map starts at. A texel of the world lies at its own place modulo `size`.
    pub(super) first: IVec2,
    /// RG: the height the moonlight reaches down to. B: the water here mirrors a tree. A: how damp.
    /// Once there is glass, as many rows again follow. RG: the height below which the light has come through a pane,
    /// BA: its `dye`.
    pub moon: Vec<u8>,
    /// There is glass in the world, or has been: `moon`, `lantern` and the lamps' maps have the panes' rows.
    pub(super) glazed: bool,
    /// Toward the great light, as `moon` was traced for. The shaders must be told this, not a newer wish.
    pub(super) toward: Vec3,
    window: Option<Window>,
    /// The next map, the light it is for, and, of a whole map or one the GPU draws, how many of its texel rows are
    /// done. The GPU keeps its own map, and the one here is empty.
    coming: Option<(Vec3, f32, Vec<u8>, usize)>,
}

impl Light {
    pub fn new(chunks: &[(Vec2, Batch)]) -> Self {
        Self::lit_from(chunks, MOON, false)
    }

    /// As `new`, with the great light `toward`, which must point well above the ground.
    /// With `gpu` the map's heights are left to it.
    pub(super) fn lit_from(chunks: &[(Vec2, Batch)], toward: Vec3, gpu: bool) -> Self {
        Self::lit_within(chunks, toward, gpu, None)
    }

    /// `lit_from`, with `range` as `Look::heights`: the map is then a window, and nothing of it is traced yet.
    pub(super) fn lit_within(chunks: &[(Vec2, Batch)], toward: Vec3, gpu: bool, range: Option<Heights>) -> Self {
        let mut parts: Vec<Option<Part>> = chunks.iter().map(|_| None).collect();
        bands(&mut parts, 1, |i, o| {
            let mut part = Part::new(&chunks[i].1);
            if range.is_some() {
                part.on_hills(&chunks[i].1);
            }
            o[0] = Some(part);
        });

        let far = chunks.iter().flat_map(|c| &c.1.vertices).fold(Vec2::ZERO, |m, v| m.max(v.pos.truncate()));
        let size = (far / (MOON_TEXEL * TILE as f32)).ceil().max(Vec2::ONE).as_uvec2() * TILE as u32;
        let lantern = vec![255; (LANTERN_SIZE.x * LANTERN_SIZE.y * 4) as usize];
        let fresh = (0..parts.len()).collect();
        let mut light = Self { parts, fresh, lantern, size, toward, deep: Probes::deep(), gpu, ..Default::default() };
        if range.is_some() {
            if light.parts.iter().flatten().any(|p| !p.glass.is_empty()) {
                light.glaze();
            }
            light.set_range(range);
            return light;
        }
        let top = light.top() - 0.1;
        light.span = span_for(top);
        // What stands tall throws its shadow past the last vertex, and the map must hold where it falls.
        // shortcut: only on the far side of the world's origin; a tall world should start some way from it.
        if light.span > MOON_SPAN {
            let slant = toward.truncate() / toward.z * top;
            let reach = far - slant.min(Vec2::ZERO);
            light.size = (reach / (MOON_TEXEL * TILE as f32)).ceil().max(Vec2::ONE).as_uvec2() * TILE as u32;
        }
        let size = light.size;
        let width = size.x as usize;
        let mut moon = vec![0u8; width * size.y as usize * 4];
        bands(&mut moon, width * TILE * 4, |row, texels| {
            for tile in 0..width / TILE {
                let origin = ivec2(tile as i32, row as i32) * TILE as i32;
                light.soak(origin, &mut texels[tile * TILE * 4..], width);
            }
        });
        light.moon = moon;
        if light.parts.iter().flatten().any(|p| !p.glass.is_empty()) {
            light.glaze();
        }
        if gpu {
            light.shading.all = true;
        } else {
            light.all_heights();
        }
        light
    }

    /// The heights of a whole map, panes and all, for `toward`.
    fn all_heights(&mut self) {
        let mut moon = std::mem::take(&mut self.moon);
        let (map, panes) = moon.split_at_mut((self.size.element_product() * 4) as usize);
        self.heights(self.toward, 0, map);
        if !panes.is_empty() {
            self.heights(self.toward, self.size.y as usize, panes);
        }
        self.moon = moon;
    }

    /// Takes the moon's map back from a GPU that has failed: it holds no heights of its own.
    pub(super) fn fall_back(&mut self) {
        (self.gpu, self.coming, self.shading) = (false, None, Shading::default());
        match &mut self.window {
            Some(window) => window.dirty.fill(true),
            None => self.all_heights(),
        }
    }

    pub(super) fn part(&self, key: usize) -> Option<&Part> {
        self.parts.get(key)?.as_ref()
    }

    pub(super) fn keys(&self) -> std::ops::Range<usize> {
        0..self.parts.len()
    }

    /// Gives the maps the panes' rows, empty.
    fn glaze(&mut self) {
        if !std::mem::replace(&mut self.glazed, true) {
            let maps = [Some(&mut self.moon), self.coming.as_mut().map(|c| &mut c.2)];
            maps.into_iter().flatten().for_each(|map| map.resize(map.len() * 2, 0));
            self.restart();
            // Theirs come with the next trace.
            self.lamps.stale(Vec3::NEG_INFINITY, Vec3::INFINITY);
        }
    }

    /// The GPU's coming map is of another size or span now.
    fn restart(&mut self) {
        if let Some(coming) = self.coming.as_mut().filter(|_| self.gpu) {
            coming.3 = 0;
        }
    }

    /// Bytes of a tile's texels, with the panes' if there are any.
    fn tile_bytes(&self) -> usize {
        TILE * TILE * 4 * (1 + self.glazed as usize)
    }

    /// From now on the map is a window that `follow`s the camera, traced a tile at a time.
    pub(super) fn stream(&mut self) {
        let tiles = (TILES * TILES) as usize;
        self.window = Some(Window { dirty: vec![true; tiles], done: vec![false; tiles], blank: vec![true; tiles] });
        self.shading = Shading::default();
        (self.size, self.first, self.coming) = (UVec2::splat(WINDOW as u32), IVec2::ZERO, None);
        self.moon = vec![0; WINDOW * WINDOW * 4 * (1 + self.glazed as usize)];
        self.span = self.span_over(0.0);
        self.deep = Probes::deep();
        self.lantern.resize((LANTERN_SIZE.x * LANTERN_SIZE.y * 4) as usize, 255);
        if self.toward == Vec3::ZERO {
            self.toward = MOON;
        }
    }

    /// The lowest height the moon's map can hold, below any ground.
    pub(super) fn low(&self) -> f32 {
        self.range.map_or(MOON_LOW, |r| r.low - MARGIN)
    }

    /// The span of the map's heights for a world whose highest thing is `top` high.
    fn span_over(&self, top: f32) -> f32 {
        self.range.map_or_else(|| span_for(top), |r| r.high - r.low + 2.0 * MARGIN)
    }

    /// The map as it lies, or for the light and height on their way.
    pub(super) fn plane(&self) -> Plane {
        let span = if self.span > 0.0 { self.span } else { MOON_SPAN };
        Plane { toward: self.toward, low: self.low(), span, base: self.base }
    }

    pub(super) fn coming_plane(&self) -> Plane {
        let (toward, base) = self.coming.as_ref().map_or((self.toward, self.base), |c| (c.0, c.1));
        Plane { toward, base, ..self.plane() }
    }

    /// Takes `Look::heights`. All that was traced is let go: the map becomes a window round the camera, empty.
    pub(super) fn set_range(&mut self, range: Option<Heights>) {
        self.range = range;
        self.base = range.map_or(0.0, |_| self.low());
        (self.wish_base, self.ground) = (self.base, 0.0);
        self.stream();
        (self.probes, self.shade) = Default::default();
        self.lamps.stale(Vec3::NEG_INFINITY, Vec3::INFINITY);
        // Their ground goes to the GPU, or leaves it.
        self.fresh = (0..self.parts.len()).collect();
    }

    /// Wishes the map at a height near that of the camera's target.
    pub(super) fn aim_height(&mut self, height: f32) {
        if self.range.is_some() && (height - self.wish_base).abs() > ASTRAY {
            self.wish_base = self.low() + ((height - self.low()) / PLANE_STEP).round() * PLANE_STEP;
        }
    }

    /// The ground, where rays have to meet it: with a range.
    fn grounds(&self) -> impl Iterator<Item = &Bvh> {
        ground_of(&self.parts, self.range.is_some())
    }

    /// Everything but the leaves, paper and glass too.
    fn solid_trees(&self) -> Vec<&Bvh> {
        self.parts
            .iter()
            .flatten()
            .flat_map(|p| [&p.solids, &p.paper, &p.glass])
            .filter(|t| !t.tris.is_empty())
            .chain(self.grounds())
            .collect()
    }

    /// What stops the great light.
    fn all_trees(&self) -> Vec<&Bvh> {
        let crowns = self.parts.iter().flatten().map(|p| &p.crowns);
        self.parts.iter().flatten().flat_map(|p| [&p.solids, &p.paper]).chain(crowns).chain(self.grounds()).collect()
    }

    fn panes(&self) -> Vec<&Bvh> {
        self.parts.iter().flatten().map(|p| &p.glass).filter(|t| !t.is_empty()).collect()
    }

    /// Just over the highest thing there is.
    pub(super) fn top(&self) -> f32 {
        top_of(&self.all_trees()).max(top_of(&self.panes()))
    }

    /// The top of the highest solid standing over a square of ground, 0 (or the lowest there is) over none.
    pub(super) fn top_over(&self, lo: Vec2, hi: Vec2) -> f32 {
        let none = self.range.map_or(0.0, |_| self.low());
        reaching(&self.solid_trees(), lo, hi).iter().fold(none, |top, t| top.max(t.hi().z))
    }

    /// Puts a chunk in place `key`, or takes away what is there, and marks what of the light that changes.
    pub(super) fn put(&mut self, key: usize, part: Option<Part>) {
        if key >= self.parts.len() {
            self.parts.resize_with(key + 1, || None);
        }
        if part.as_ref().is_some_and(|p| !p.glass.is_empty()) {
            self.glaze();
        }
        let old = std::mem::replace(&mut self.parts[key], part);
        self.fresh.push(key);
        self.moved = true;
        let boxes: Vec<(Vec3, Vec3)> =
            old.iter().chain(&self.parts[key]).filter(|p| p.lo.x <= p.hi.x).map(|p| (p.lo, p.hi)).collect();
        for (lo, hi) in boxes {
            self.probes.stale(lo.truncate(), hi.truncate());
            self.deep.stale(lo.truncate(), hi.truncate());
            self.lamps.stale(lo, hi);
            self.shade.stale(lo.truncate(), hi.truncate());
            self.soil(lo, hi);
        }
    }

    /// Marks the tiles that what stands in a box can shade, dampen or be mirrored in.
    fn soil(&mut self, lo: Vec3, hi: Vec3) {
        let now = self.plane();
        let planes = [Some(now), self.coming.as_ref().map(|_| self.coming_plane())];
        let Some(window) = &mut self.window else { return };
        let (mut back, mut on) = (Vec2::ZERO, Vec2::ZERO);
        for plane in planes.into_iter().flatten() {
            // What the box, and all between it and the map's height, throws onto the map.
            let slant = plane.slant();
            let (under, over) = (slant * (lo.z - plane.base).min(0.0), slant * (hi.z - plane.base).max(0.0));
            (back, on) = (back.max(under).max(over), on.max(-under).max(-over));
        }
        // What is mirrored in the water, up to the top of the box.
        back = back.max(SLANT * hi.z.max(0.0));
        let tile = |p: Vec2| (p / (TILE as f32 * MOON_TEXEL)).floor().as_ivec2();
        let first = self.first / TILE as i32;
        let from = tile(lo.truncate() - back - DAMP).max(first);
        let to = tile(hi.truncate() + on + DAMP).min(first + TILES - 1);
        for y in from.y..=to.y {
            for x in from.x..=to.x {
                let slot = ivec2(x, y).rem_euclid(IVec2::splat(TILES));
                let slot = (slot.y * TILES + slot.x) as usize;
                (window.dirty[slot], window.done[slot]) = (true, false);
                if self.gpu && self.coming.is_some() {
                    self.shading.coming.push(slot);
                }
            }
        }
    }

    /// Moves the window round `centre`. What it leaves behind is cleared, to read as open and dry until traced; the
    /// slots of those are given.
    pub(super) fn follow(&mut self, centre: Vec2) -> Vec<usize> {
        let mut cleared = Vec::new();
        let blank = vec![0; self.tile_bytes()];
        let Some(window) = &mut self.window else { return cleared };
        let old = self.first / TILE as i32;
        let new = (centre / (TILE as f32 * MOON_TEXEL)).floor().as_ivec2() - TILES / 2;
        if old != new {
            for slot in 0..window.dirty.len() {
                if tile_in(slot, old) != tile_in(slot, new) {
                    put_tile(&mut self.moon, slot, &blank, 0..4);
                    if let Some((_, _, map, _)) = &mut self.coming {
                        match self.gpu {
                            true => self.shading.coming.push(slot),
                            false => put_tile(map, slot, &blank, 0..4),
                        }
                    }
                    (window.dirty[slot], window.done[slot], window.blank[slot]) = (true, false, true);
                    cleared.push(slot);
                }
            }
            self.first = new * TILE as i32;
        }
        cleared
    }

    /// Traces the tiles that are behind, nearest `about` first, for as long as a frame may or, `at_once`, all of them.
    /// Gives their slots.
    pub(super) fn trace_tiles(&mut self, about: Vec2, at_once: bool) -> Vec<usize> {
        let Some(window) = &self.window else { return Vec::new() };
        let first = self.first / TILE as i32;
        let far = |slot: &usize| {
            let mid = (tile_in(*slot, first).as_vec2() + 0.5) * TILE as f32 * MOON_TEXEL;
            mid.distance_squared(about)
        };
        let mut behind: Vec<usize> = (0..window.dirty.len()).filter(|&s| window.dirty[s]).collect();
        behind.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let begun = Instant::now();
        let mut traced = 0;
        let step = if at_once { behind.len().max(1) } else { WORKERS.len() + 1 };
        let most = if self.gpu { DRAWN } else { usize::MAX };
        for slots in behind.chunks(step) {
            if !at_once && (begun.elapsed() >= SLICE || traced >= most) {
                break;
            }
            let mut tiles: Vec<(usize, Vec<u8>)> = slots.iter().map(|&s| (s, vec![0; self.tile_bytes()])).collect();
            let (all, panes) = (self.all_trees(), self.panes());
            bands(&mut tiles, 1, |_, tile| {
                let (slot, texels) = &mut tile[0];
                let origin = tile_in(*slot, first) * TILE as i32;
                self.soak(origin, texels, TILE);
                if !self.gpu {
                    shade_tile((&all, &panes), self.plane(), origin, texels);
                }
            });
            for (slot, texels) in &tiles {
                put_tile(&mut self.moon, *slot, texels, 0..4);
                // The coming light's map takes what does not depend on the light; its heights are traced after.
                if let (Some((_, _, map, _)), Some(window)) = (&mut self.coming, &mut self.window)
                    && !self.gpu
                {
                    put_tile(map, *slot, texels, 2..4);
                    window.done[*slot] = false;
                }
            }
            traced += slots.len();
        }
        behind.truncate(traced);
        if let Some(window) = &mut self.window {
            behind.iter().for_each(|&s| (window.dirty[s], window.blank[s]) = (false, false));
        }
        if self.gpu {
            self.shading.tiles.extend(&behind);
            if self.coming.is_some() {
                self.shading.coming.extend(&behind);
            }
        }
        behind
    }

    /// The texels of a slot of the window, and where they lie in the image; and the panes' of it.
    #[allow(clippy::type_complexity)]
    pub(super) fn tile(&self, slot: usize) -> impl Iterator<Item = ((UVec2, UVec2), Vec<u8>)> {
        (0..1 + self.glazed as usize).map(move |half| {
            let (at, size) = Self::slot_rect(slot);
            let (x, y) = (at.x as usize, at.y as usize + half * WINDOW);
            let mut texels = Vec::with_capacity(TILE * TILE * 4);
            for y in y..y + TILE {
                texels.extend_from_slice(&self.moon[(y * WINDOW + x) * 4..][..TILE * 4]);
            }
            ((uvec2(x as u32, y as u32), size), texels)
        })
    }

    /// Where in the map a slot of the window lies.
    pub(super) fn slot_rect(slot: usize) -> (UVec2, UVec2) {
        let at = uvec2((slot % TILES as usize) as u32, (slot / TILES as usize) as u32);
        (at * TILE as u32, UVec2::splat(TILE as u32))
    }

    /// The slots that hold heights, `None` for all there is.
    pub(super) fn filled(&self) -> Option<Vec<usize>> {
        let blank = &self.window.as_ref()?.blank;
        blank.contains(&true).then(|| (0..blank.len()).filter(|&s| !blank[s]).collect())
    }

    /// Writes into B and A of a tile of `texels`, `stride` to a row, from the world texel `origin`: whether the water
    /// mirrors a tree, and how near water it is.
    fn soak(&self, origin: IVec2, texels: &mut [u8], stride: usize) {
        let lo = origin.as_vec2() * MOON_TEXEL;
        let hi = lo + TILE as f32 * MOON_TEXEL;
        // Water is told apart by the box round each chunk's share of it.
        let over = |w: &(Vec3, Vec3)| w.0.truncate().cmplt(hi).all() && w.1.truncate().cmpgt(lo).all();
        let mut wet: Vec<(Vec3, Vec3)> = self.parts.iter().flatten().filter_map(|p| p.water).filter(over).collect();
        // shortcut: a whole map mirrors only the first water box of a tile, as it always has; a window mirrors all.
        if self.window.is_none() {
            wet.truncate(1);
        }
        // The trees the mirrored rays off this square can run into.
        let mirrored = (!wet.is_empty()).then(|| {
            let all = self.all_trees();
            let top = top_of(&all);
            let shift = MIRRORED / MIRRORED.z * top;
            (top, reaching(&all, lo, hi + shift.truncate()))
        });
        let banks: Vec<Vec2> = self
            .parts
            .iter()
            .flatten()
            .filter(|p| p.lo.truncate().cmplt(hi + DAMP).all() && p.hi.truncate().cmpgt(lo - DAMP).all())
            .flat_map(|p| p.shore.iter().copied())
            .filter(|p| p.cmpgt(lo - DAMP).all() && p.cmplt(hi + DAMP).all())
            .collect();
        for y in 0..TILE {
            for x in 0..TILE {
                let g = lo + (vec2(x as f32, y as f32) + 0.5) * MOON_TEXEL;
                let texel = &mut texels[(y * stride + x) * 4..][..4];
                texel[3] = wetness(banks.iter().copied(), g);
                let Some((top, near)) = &mirrored else { continue };
                if let Some(w) = wet.iter().find(|w| g.cmpge(w.0.truncate()).all() && g.cmple(w.1.truncate()).all()) {
                    let mut far = top / MIRRORED.z;
                    let from = g.extend(w.0.z);
                    let tree = near.iter().any(|t| t.hit(from, MIRRORED.normalize(), 0.0, &mut far).is_some());
                    texel[2] = if tree { 255 } else { 0 };
                }
            }
        }
    }

    /// Writes into the RG of `texels`, whole rows of a whole map from row `first` on, how low the light reaches from
    /// `toward`. From row `size.y` on the rows are the panes', and all four channels are written.
    fn heights(&self, toward: Vec3, first: usize, texels: &mut [u8]) {
        let panes = first >= self.size.y as usize;
        let (trees, first) =
            if panes { (self.panes(), first - self.size.y as usize) } else { (self.all_trees(), first) };
        let top = top_of(&trees);
        let width = self.size.x as usize;
        let plane = Plane { toward, ..self.plane() };
        bands(texels, width * STRIP * 4, |strip, texels| {
            shade(&trees, plane, top, ivec2(0, (first + strip * STRIP) as i32), width, texels, panes);
        });
    }

    /// `turn_to` for a window: true when `moon` is a new map. A leap is traced here and now.
    fn turn_window(&mut self, wish: Vec3, at_once: bool) -> bool {
        let off = self.toward.angle_between(wish);
        let rise = (self.wish_base - self.base).abs();
        if off > LEAPT || rise > LEAPT_UP || (at_once && (off > MOVED || rise > 0.0)) {
            (self.toward, self.base, self.coming, self.shading) = (wish, self.wish_base, None, Shading::default());
            if let Some(window) = &mut self.window {
                window.dirty.fill(true);
            }
            self.trace_tiles(Vec2::ZERO, true);
            return true;
        }
        if self.coming.is_none() && off <= MOVED && rise == 0.0 {
            return false;
        }
        if self.gpu {
            return self.turn_on_gpu(wish);
        }
        let (toward, base, mut map, row) = self.coming.take().unwrap_or_else(|| {
            if let Some(window) = &mut self.window {
                window.done.fill(false);
            }
            (wish, self.wish_base, self.moon.clone(), 0)
        });
        let plane = Plane { toward, base, ..self.plane() };
        let Some(done) = self.window.as_ref().map(|w| &w.done) else { return false };
        let first = self.first / TILE as i32;
        let behind: Vec<usize> = (0..done.len()).filter(|&s| !done[s]).collect();
        let (all, panes) = (self.all_trees(), self.panes());
        let begun = Instant::now();
        let mut traced = 0;
        for slots in behind.chunks(WORKERS.len() + 1) {
            if begun.elapsed() >= SLICE {
                break;
            }
            let mut tiles: Vec<(usize, Vec<u8>)> = slots.iter().map(|&s| (s, vec![0; self.tile_bytes()])).collect();
            bands(&mut tiles, 1, |_, tile| {
                let (slot, texels) = &mut tile[0];
                shade_tile((&all, &panes), plane, tile_in(*slot, first) * TILE as i32, texels);
            });
            tiles.iter().for_each(|(slot, texels)| put_tile(&mut map, *slot, texels, 0..2));
            traced += slots.len();
        }
        if let Some(window) = &mut self.window {
            behind[..traced].iter().for_each(|&s| window.done[s] = true);
        }
        if traced < behind.len() {
            self.coming = Some((toward, base, map, row));
            return false;
        }
        (self.toward, self.base, self.moon) = (toward, base, map);
        true
    }

    /// Hands the GPU the next rows of the coming map, and with the last of them that map. Never a new `moon`.
    fn turn_on_gpu(&mut self, wish: Vec3) -> bool {
        let (toward, base, map, row) = self.coming.take().unwrap_or_else(|| (wish, self.wish_base, Vec::new(), 0));
        let rows = self.size.y as usize * (1 + self.glazed as usize);
        let next = rows.min(row + SHADED.div_ceil(self.size.x as usize));
        let from = self.shading.rows.map_or(row, |r| r.0.min(row));
        self.shading.rows = Some((from, next));
        if next < rows {
            self.coming = Some((toward, base, map, next));
        } else {
            (self.toward, self.base, self.shading.turned) = (toward, base, true);
            if let Some(window) = &mut self.window {
                window.blank.fill(false);
            }
        }
        false
    }

    /// Brings the moon's map round to the great light at `wish`, true when `moon` is a new map. A small move is
    /// traced over several calls; `at_once` or a leap, in this one.
    /// shortcut: one map takes the last one's place without blending; blend them if shadows are seen to step.
    /// shortcut: the whole map is traced and uploaded anew, which for a world hundreds of units wide is slow to
    /// follow and may hitch at the swap; a world that large is better added chunk by chunk, which keeps a window.
    pub(super) fn turn_to(&mut self, wish: Vec3, at_once: bool) -> bool {
        if self.window.is_some() {
            return self.turn_window(wish, at_once);
        }
        // No world yet: there is nothing to trace.
        if self.size == UVec2::ZERO {
            self.toward = wish;
            return false;
        }
        let off = self.toward.angle_between(wish);
        let at_once = off > LEAPT || (at_once && off > MOVED);
        if at_once {
            self.coming = None;
        }
        if self.coming.is_none() && off <= MOVED {
            return false;
        }
        if self.gpu {
            if at_once {
                (self.toward, self.shading) = (wish, Shading::default());
                return true;
            }
            return self.turn_on_gpu(wish);
        }
        let (toward, base, mut map, mut row) = self.coming.take().unwrap_or_else(|| (wish, 0.0, self.moon.clone(), 0));
        let (width, half) = (self.size.x as usize * 4, self.size.y as usize);
        let rows = map.len() / width;
        // A strip for each thread, again and again until the time is spent.
        let step = STRIP * (WORKERS.len() + 1);
        let begun = Instant::now();
        while row < rows && (at_once || begun.elapsed() < SLICE) {
            // The panes' rows are begun afresh.
            let next = (if row < half { half } else { rows }).min(row + step);
            self.heights(toward, row, &mut map[row * width..next * width]);
            row = next;
        }
        if row < rows {
            self.coming = Some((toward, base, map, row));
            return false;
        }
        (self.toward, self.moon) = (toward, map);
        true
    }

    /// Where something falling from `from` along `dir`, downwards, comes to rest: on what is in the way, or on
    /// the ground or the water. True is the water.
    pub(super) fn lands(&self, from: Vec3, dir: Vec3) -> (f32, bool) {
        let to = |level: f32| (from.z - level) / -dir.z;
        // Without a range the ground is the plane at height 0; with one it is among the trees below.
        let (level, floor) = self.range.map_or((0.0, 0.0), |_| (WATER_LEVEL, self.low()));
        let ground = (from + dir * to(level)).truncate();
        let over = |w: &(Vec3, Vec3)| w.0.truncate().cmple(ground).all() && w.1.truncate().cmpge(ground).all();
        // Water lies under the dry ground too, as in `solid.frag`.
        let water = self.parts.iter().flatten().filter_map(|p| p.water).find(over);
        let water = water.filter(|w| (self.range.is_none() || from.z > w.0.z) && self.damp(ground) > 0.9);
        let floor = to(water.map_or(floor, |w| w.0.z));
        let mut far = floor;
        for t in self.solid_trees() {
            t.hit(from, dir, 0.0, &mut far);
        }
        (far, water.is_some() && far == floor)
    }

    /// 0..1: how near water `p` is.
    pub(super) fn damp(&self, p: Vec2) -> f32 {
        let at = (p / MOON_TEXEL).floor().as_ivec2();
        let from = at - self.first;
        if from.min_element() < 0 || from.cmpge(self.size.as_ivec2()).any() {
            return 0.0;
        }
        self.moon[self.byte(at) + 3] as f32 / 255.0
    }

    /// Where in `moon` the world texel `at` lies.
    fn byte(&self, at: IVec2) -> usize {
        let at = at.rem_euclid(self.size.as_ivec2()).as_uvec2();
        (at.y * self.size.x + at.x) as usize * 4
    }

    /// Redraws the distance to the first blocker all round a lantern lighting `radius` about it.
    pub fn trace_lantern(&mut self, from: Vec3, radius: f32, figures: &Bvh) {
        let radius = radius.min(LANTERN_FAR);
        let near = |t: &&Bvh| (from.max(t.lo()).min(t.hi()) - from).length() < radius;
        let solid: Vec<(&Bvh, f32)> = self
            .parts
            .iter()
            .flatten()
            .map(|p| &p.solids)
            // Past his hand and the glass.
            .map(|t| (t, 0.2))
            .chain(ground_of(&self.parts, self.range.is_some()).map(|t| (t, 0.2)))
            .chain([(figures, CARRIED)])
            .filter(|(t, _)| near(t))
            .collect();
        let paper: Vec<(&Bvh, f32)> =
            self.parts.iter().flatten().map(|p| &p.paper).filter(near).map(|t| (t, 0.05)).collect();
        let glass: Vec<(&Bvh, f32)> =
            self.parts.iter().flatten().map(|p| &p.glass).filter(near).map(|t| (t, 0.05)).collect();
        let size = MAP * if self.lamps.fine { FINER * FINER } else { 1 };
        self.lantern.resize(size * (1 + self.glazed as usize), 255);
        self.lantern.fill(255);
        let (map, panes) = self.lantern.split_at_mut(size);
        let flat = self.range.is_none();
        cast(map, flat, from, radius, LANTERN_FAR, &solid, 0);
        cast(map, flat, from, radius, LANTERN_FAR, &paper, 2);
        cast(panes, flat, from, radius, LANTERN_FAR, &glass, PANES);
    }

    /// Brings the lamps' maps up to `time`, see `Lamps::pick`.
    pub(super) fn trace_lamps(&mut self, lamps: &[Lamp], figures: &Bvh, centre: Vec3, time: f32) {
        let height = self.range.map(|_| centre.z);
        let centre = centre.truncate();
        self.lamps.height = height;
        let due = self.lamps.pick(lamps, self.glazed, figures, centre, time);
        if self.gpu {
            return;
        }
        let solid: Vec<&Bvh> = self
            .parts
            .iter()
            .flatten()
            .map(|p| &p.solids)
            .chain(ground_of(&self.parts, self.range.is_some()))
            .collect();
        let paper: Vec<&Bvh> = self.parts.iter().flatten().map(|p| &p.paper).collect();
        let glass: Option<Vec<&Bvh>> = self.glazed.then_some(self.parts.iter().flatten().map(|p| &p.glass).collect());
        self.lamps.trace(&due, (&solid, &paper, glass.as_deref()), figures);
    }

    /// All that `Look::shadows` needs besides: `figures` and `smoke` round `centre`, whose height is that of what is
    /// looked at, before the great light, the `lantern` and the lamps as last traced.
    pub(super) fn trace_shade(
        &mut self,
        figures: &Bvh,
        smoke: &[Puff],
        centre: Vec3,
        lantern: (Vec3, f32),
        at_once: bool,
    ) {
        let mut shade = std::mem::take(&mut self.shade);
        let bushes = self.parts.iter().flatten().map(|p| &p.bushes);
        let trees: Vec<&Bvh> = self.all_trees().into_iter().chain(bushes).filter(|t| !t.is_empty()).collect();
        shade.hills = self.range.is_some();
        shade.look_round(&trees, centre, at_once);
        shade.fill_air(figures, centre.truncate());
        let plane = self.plane();
        shade.fill_cast(figures, smoke, self.cast_centre(centre.truncate()), plane, self.gpu);
        let lit = (lantern.1 > 0.0).then_some((0, lantern.0, LANTERN_FAR));
        let lights: Vec<_> = lit.into_iter().chain(self.lamps.stand()).collect();
        shade.fill_veils(smoke, &lights, 1 + self.lamps.most());
        self.shade = shade;
    }

    /// The middle of the figures' own map, which lies at the height of the great light's: where on it what is at the
    /// player's height round `centre` is seen.
    pub(super) fn cast_centre(&self, centre: Vec2) -> Vec2 {
        self.plane().at(centre.extend(self.ground))
    }

    /// The first thing met on the straight way between two points: where, the way its face looks, and whether it is
    /// water. The ground is the plane at height 0, or with a range its triangles.
    pub(super) fn meets(&self, from: Vec3, to: Vec3) -> Option<(Vec3, Vec3, bool)> {
        let (lo, hi) = (from.min(to), from.max(to));
        let dir = to - from;
        let mut far = 1.0;
        let mut met = None;
        for t in self.parts.iter().flatten().flat_map(|p| [&p.solids, &p.paper, &p.glass]).chain(self.grounds()) {
            if !t.is_empty() && t.lo().cmple(hi).all() && t.hi().cmpge(lo).all() {
                met = t.hit(from, dir, 0.0, &mut far).or(met);
            }
        }
        if let Some(t) = met {
            let n = t.normal();
            return Some((from + dir * far, if n.dot(dir) > 0.0 { -n } else { n }, false));
        }
        if from.z < WATER_LEVEL || to.z > 0.0 || dir.z >= 0.0 {
            return None;
        }
        let ground = to.truncate();
        let water = self.damp(ground) > 0.9;
        if !water && self.range.is_some() {
            return None;
        }
        let level = if water { WATER_LEVEL } else { 0.0 };
        (to.z <= level && from.z >= level).then(|| (from + dir * ((from.z - level) / -dir.z), Vec3::Z, water))
    }

    /// Takes the span that holds the tallest thing loaded, true when `moon` is rewritten for it.
    pub(super) fn fit_span(&mut self) -> bool {
        let span = self.span_over(self.top() - 0.1);
        if span == self.span || self.span == 0.0 {
            return false;
        }
        respan(&mut self.moon, self.span, span);
        if let Some((_, _, map, _)) = &mut self.coming {
            respan(map, self.span, span);
        }
        self.restart();
        self.span = span;
        true
    }

    /// 0..1: how much of the great light `p` sees, by its map.
    pub(super) fn sunlit(&self, p: Vec3) -> f32 {
        if self.size == UVec2::ZERO {
            return 1.0;
        }
        let at = (self.plane().at(p) / MOON_TEXEL).floor().as_ivec2();
        let from = at - self.first;
        if from.min_element() < 0 || from.cmpge(self.size.as_ivec2()).any() {
            return 1.0;
        }
        let texel = &self.moon[self.byte(at)..];
        let low = u16::from_be_bytes([texel[0], texel[1]]) as f32 / 65535.0 * self.span + self.low();
        ((p.z - low + 0.3) / 0.24).clamp(0.0, 1.0)
    }

    /// The colour in which the great light comes to `p`, white but where it has come through a pane.
    fn stained(&self, p: Vec3) -> Vec3 {
        let at = (self.plane().at(p) / MOON_TEXEL).floor().as_ivec2();
        let from = at - self.first;
        if !self.glazed || from.min_element() < 0 || from.cmpge(self.size.as_ivec2()).any() {
            return Vec3::ONE;
        }
        let texel = &self.moon[self.moon.len() / 2 + self.byte(at)..];
        let pane = u16::from_be_bytes([texel[0], texel[1]]) as f32 / 65535.0 * self.span + self.low();
        if p.z < pane - 0.18 { dyed([texel[2], texel[3]]) } else { Vec3::ONE }
    }

    /// See `Probes::forget`.
    pub fn forget(&mut self) {
        self.probes.forget();
        self.deep.forget();
        self.lamps.forget();
    }

    /// This frame's probes round `centre`, lit by the lantern as last traced. RGBA, see `probes`.
    pub fn trace_probes(&mut self, centre: Vec2, lamp: (Vec3, f32, Vec3), time: f32) -> &[u8] {
        self.trace_blocks((centre, 0.0), lamp, time, None, None)
    }

    /// `trace_probes`, and with `sun` (the colour of what comes straight from the great light) the coarse block too
    /// and the great light's own bounce in both.
    pub(super) fn trace_blocks(
        &mut self,
        (centre, height): (Vec2, f32),
        lamp: (Vec3, f32, Vec3),
        time: f32,
        sun: Option<Vec3>,
        figures: Option<&Bvh>,
    ) -> &[u8] {
        let mut probes = std::mem::take(&mut self.probes);
        let mut deep = std::mem::replace(&mut self.deep, Probes::deep());
        let gpu = self.gpu;
        // The GPU relights from the hits; here only the open sky is eased.
        let lamp = if gpu { (lamp.0, 0.0, lamp.2) } else { lamp };
        let moved = std::mem::take(&mut self.moved);
        let stirred = self.shadowers.stir(figures.map_or(&[][..], |f| f.tris()));
        let trees: Vec<&Bvh> = self.parts.iter().flatten().map(|p| &p.solids).filter(|t| !t.is_empty()).collect();
        // With them the paper and the glass, as the probes have always had.
        let thin = self.parts.iter().flatten().flat_map(|p| [&p.paper, &p.glass]).filter(|t| !t.is_empty());
        let trees: Vec<&Bvh> = trees.into_iter().chain(thin).collect();
        let lamps = self.lamps.lit();
        let grid = LampGrid::over(lamps.iter().enumerate().map(|(i, l)| (i as u32, l.at.truncate(), l.radius)));
        // What reaches one hit from all but the lantern.
        let others = |at: Vec3, normal: Vec3| {
            let mut sum = probes::from_lamps(&lamps, &grid, at, normal);
            if let Some(sun) = sun {
                let facing = normal.dot(self.toward.normalize()).max(0.0);
                if facing > 0.0 {
                    sum += sun * (facing * self.sunlit(at)) * self.stained(at);
                }
            }
            sum
        };
        let others = (!gpu && (sun.is_some() || !lamps.is_empty())).then_some(&others as probes::Others);
        let strength = self.glow_light;
        let still = self.parts.iter().flatten().flat_map(|p| &p.glows);
        let emitters: Vec<Emitter> =
            still.chain(&self.movers).filter(|_| strength > 0.0).map(|e| e.lit(strength)).collect();
        let ground: Vec<&Bvh> = self.grounds().collect();
        let dark = self.parts.iter().flatten().map(Part::unlit).filter(|t| !t.is_empty());
        let dark: Vec<&Bvh> = dark.chain(ground.iter().copied()).collect();
        let land = self.range.map(|_| (height, ground.as_slice()));
        let glow = Glow { emitters: &emitters, dark: &dark, moved, figures, stirred: &stirred };
        let relight = |block: &mut Probes| {
            block.update_with(&trees, &self.lantern, centre, lamp, (others, glow), (land, time));
            if !gpu {
                block.paint(glow.dark, glow.figures);
            }
        };
        relight(&mut probes);
        if sun.is_some() {
            relight(&mut deep);
        }
        drop((trees, dark, ground));
        (self.probes, self.deep) = (probes, deep);
        &self.probes.texels
    }

    /// The height of the lowest layer of the fine block of probes.
    pub(super) fn floor(&self) -> f32 {
        self.probes.floor
    }

    /// The fine block and the coarse.
    pub(super) fn blocks(&mut self) -> [&mut Probes; 2] {
        [&mut self.probes, &mut self.deep]
    }

    /// The probes' image as last traced.
    pub fn probe_texels(&self) -> &[u8] {
        &self.probes.texels
    }

    /// Where on the moon's map figures can throw shadows, looking no further than `reach` from `about`.
    /// First texel and size.
    pub fn footprint(&self, figures: &Bvh, about: Vec2, reach: f32) -> Option<(UVec2, UVec2)> {
        self.shadowed(figures, about, reach).map(|(first, size)| (first.as_uvec2(), size))
    }

    /// The texels of the moon's map in a rectangle, with the figures' shadows laid over the wood's.
    pub fn patch(&self, (first, size): (UVec2, UVec2), figures: Option<&Bvh>) -> Vec<u8> {
        // Only a window wraps round, and only the renderer has one: here it is one part.
        self.patches((first.as_ivec2(), size), figures).pop().map_or_else(Vec::new, |part| part.1)
    }

    /// `footprint` in world texels, which is what a window needs.
    pub(super) fn shadowed(&self, figures: &Bvh, about: Vec2, reach: f32) -> Option<(IVec2, UVec2)> {
        if figures.tris.is_empty() {
            return None;
        }
        let (lo, hi) = (figures.lo(), figures.hi());
        let slant = self.plane().slant();
        let (a, b) = (slant * (lo.z - self.base), slant * (hi.z - self.base));
        let about = self.cast_centre(about);
        let min = (lo.truncate() - a.max(b)).max(about - reach);
        let max = (hi.truncate() - a.min(b)).min(about + reach);
        let end = self.first + self.size.as_ivec2();
        let texel = |p: Vec2| p.as_ivec2().clamp(self.first, end);
        let (first, end) = (texel((min / MOON_TEXEL).floor()), texel((max / MOON_TEXEL).ceil()));
        (end.x > first.x && end.y > first.y).then(|| (first, (end - first).as_uvec2()))
    }

    /// `patch` of a rectangle of world texels, as parts of the image to upload, each with where it lies: more than one
    /// where a window wraps round.
    #[allow(clippy::type_complexity)]
    pub(super) fn patches(&self, rect: (IVec2, UVec2), figures: Option<&Bvh>) -> Vec<((UVec2, UVec2), Vec<u8>)> {
        let top = figures.map_or(0.0, |f| f.hi().z + 0.1);
        let mut parts = Vec::new();
        let plane = self.plane();
        for (first, place, size) in self.parts_of(rect) {
            let wide = size.x as usize;
            let mut out = Vec::with_capacity((size.element_product() * 4) as usize);
            for y in first.y..first.y + size.y as i32 {
                out.extend_from_slice(&self.moon[self.byte(ivec2(first.x, y))..][..wide * 4]);
            }
            if let Some(figures) = figures {
                bands(&mut out, wide * 4, |y, row| {
                    for (x, texel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let g = ((first + ivec2(x as i32, y as i32)).as_vec2() + 0.5) * MOON_TEXEL;
                        let cast = sixteen((height(&[figures], g, top, plane) - plane.low) / plane.span);
                        if cast > [texel[0], texel[1]] {
                            texel[..2].copy_from_slice(&cast);
                        }
                    }
                });
            }
            parts.push(((place, size), out));
        }
        parts
    }

    /// A rectangle of world texels as far as the map still holds it, in parts that do not wrap: the world texel each
    /// starts at, where in the image that lies, and its size.
    pub(super) fn parts_of(&self, rect: (IVec2, UVec2)) -> Vec<(IVec2, UVec2, UVec2)> {
        let size = self.size.as_ivec2();
        // What the window has left behind since is no longer there to restore.
        let from = rect.0.max(self.first);
        let to = (rect.0 + rect.1.as_ivec2()).min(self.first + size);
        // Cut where the image ends.
        let cut = |a: i32, b: i32, size: i32| {
            let edge = (a.div_euclid(size) + 1) * size;
            [(a, b.min(edge)), (edge, b)].into_iter().filter(|(a, b)| b > a)
        };
        let mut parts = Vec::new();
        for (y0, y1) in cut(from.y, to.y, size.y) {
            for (x0, x1) in cut(from.x, to.x, size.x) {
                let first = ivec2(x0, y0);
                parts.push((first, first.rem_euclid(size).as_uvec2(), uvec2((x1 - x0) as u32, (y1 - y0) as u32)));
            }
        }
        parts
    }
}

#[cfg(test)]
impl Light {
    /// The map as tracing it here would have it for `toward`, and which of its texels do not wait for a new chunk.
    #[cfg(not(target_os = "macos"))]
    pub(super) fn traced_here(&self) -> (Vec<u8>, Vec<bool>) {
        let mut moon = self.moon.clone();
        let mut settled = vec![true; (self.size.element_product()) as usize];
        let Some(window) = &self.window else {
            let (map, panes) = moon.split_at_mut((self.size.element_product() * 4) as usize);
            self.heights(self.toward, 0, map);
            if !panes.is_empty() {
                self.heights(self.toward, self.size.y as usize, panes);
            }
            return (moon, settled);
        };
        let first = self.first / TILE as i32;
        let (all, panes) = (self.all_trees(), self.panes());
        let mut tiles = Vec::new();
        for slot in 0..window.dirty.len() {
            if window.dirty[slot] && !window.blank[slot] {
                let (at, size) = Self::slot_rect(slot);
                for y in at.y..at.y + size.y {
                    let row = (y * self.size.x + at.x) as usize;
                    settled[row..row + TILE].fill(false);
                }
            }
            if !window.blank[slot] {
                tiles.push((slot, vec![0; self.tile_bytes()]));
            }
        }
        bands(&mut tiles, 1, |_, tile| {
            let (slot, texels) = &mut tile[0];
            shade_tile((&all, &panes), self.plane(), tile_in(*slot, first) * TILE as i32, texels);
        });
        tiles.iter().for_each(|(slot, texels)| put_tile(&mut moon, *slot, texels, 0..2));
        (moon, settled)
    }
}

/// Whether a lantern sees `d` away in the direction `dir`, by its map.
pub(super) fn lantern_seen(map: &[u8], dir: Vec3, d: f32) -> f32 {
    map_seen(map, dir, d, LANTERN_FAR)
}

/// `map_seen`, in the colour of the pane the light has come through on its way.
pub(super) fn map_light(map: &[u8], dir: Vec3, d: f32, scale: f32) -> Vec3 {
    let seen = map_seen(map, dir, d, scale);
    let finer = finer(map);
    let at = MAP * finer * finer + map_texel(dir, finer);
    let Some(texel) = map.get(at..at + 4) else { return Vec3::splat(seen) };
    let pane = u16::from_be_bytes([texel[0], texel[1]]);
    let through = pane < u16::MAX && d > pane as f32 / 65535.0 * scale + 0.05;
    if through { seen * dyed([texel[2], texel[3]]) } else { Vec3::splat(seen) }
}

/// How much light paper lets through, as `PAPER_LETS` in the shaders.
pub const PAPER_LETS: f32 = 0.4;

/// How much finer than usual, along each side, the lantern's and the lamps' maps are with `Look::shadows`.
pub(super) const FINER: usize = 2;

/// Whether a map, with its panes or without, is one of those: 1 or `FINER`.
fn finer(map: &[u8]) -> usize {
    if map.len() >= MAP * FINER * FINER { FINER } else { 1 }
}

/// The byte at which the texel for a direction starts in a lantern's map.
fn map_texel(dir: Vec3, finer: usize) -> usize {
    let size = LANTERN_SIZE * finer as u32;
    let column = (dir.y.atan2(dir.x) / TAU).rem_euclid(1.0) * size.x as f32;
    let row = (0.5 + 0.5 * dir.z.signum() * dir.z.abs().sqrt()) * size.y as f32;
    ((row as u32).min(size.y - 1) * size.x + (column as u32).min(size.x - 1)) as usize * 4
}

/// `lantern_seen` for a map whose distance 1.0 is `scale`.
pub(super) fn map_seen(map: &[u8], dir: Vec3, d: f32, scale: f32) -> f32 {
    let at = map_texel(dir, finer(map));
    let read = |c: usize| u16::from_be_bytes([map[at + c], map[at + c + 1]]);
    let blocker = read(0) as f32 / 65535.0 * scale;
    let paper = read(2);
    let through = if paper < u16::MAX && d > paper as f32 / 65535.0 * scale + 0.05 { PAPER_LETS } else { 1.0 };
    (1.0 - ((d - blocker - 0.05) / 0.25).clamp(0.0, 1.0)) * through
}

/// For `cast`, in place of a channel: distances into RG and what is hit as `dye` into BA.
pub(super) const PANES: usize = 4;

/// Pulls the distances in `channel` of a map round `from`, 1.0 being `scale`, in to whatever of `trees` lies
/// nearer and within `radius`. Each tree goes with how near a hit may be.
/// With `flat` nothing lies under height 0.
pub(super) fn cast(
    map: &mut [u8],
    flat: bool,
    from: Vec3,
    radius: f32,
    scale: f32,
    trees: &[(&Bvh, f32)],
    channel: usize,
) {
    if trees.is_empty() {
        return;
    }
    let size = LANTERN_SIZE * finer(map) as u32;
    let width = size.x as usize;
    let (panes, channel) = (channel == PANES, channel % PANES);
    bands(map, width * 4 * 4, |band, texels| {
        for (i, texel) in texels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let dir = lantern_ray_of(i % width, band * 4 + i / width, size);
            let held = u16::from_be_bytes([texel[channel], texel[channel + 1]]);
            // Nothing lies under the ground.
            let mut far = if flat && dir.z < 0.0 { radius.min((from.z + 0.3) / -dir.z) } else { radius };
            if held < u16::MAX {
                far = far.min(held as f32 / 65535.0 * scale);
            }
            let met = trees.iter().fold(None, |met, (t, past)| t.hit(from, dir, *past, &mut far).or(met));
            if let Some(met) = met {
                texel[channel..channel + 2].copy_from_slice(&sixteen(far / scale));
                if panes {
                    texel[2..].copy_from_slice(&dye(met.color));
                }
            }
        }
    });
}

/// The trees whose boxes overlap a square of ground.
pub(super) fn reaching<'a>(trees: &[&'a Bvh], lo: Vec2, hi: Vec2) -> Vec<&'a Bvh> {
    let over = |t: &&Bvh| t.lo().truncate().cmple(hi).all() && t.hi().truncate().cmpge(lo).all();
    trees.iter().copied().filter(over).collect()
}

/// Just over the highest of the trees.
fn top_of(trees: &[&Bvh]) -> f32 {
    trees.iter().fold(1.0f32, |top, t| top.max(t.hi().z)) + 0.1
}

/// `shade` for one tile and, where it has them, its panes.
fn shade_tile((all, panes): (&[&Bvh], &[&Bvh]), plane: Plane, origin: IVec2, texels: &mut [u8]) {
    let (map, stains) = texels.split_at_mut(TILE * TILE * 4);
    shade(all, plane, top_of(all), origin, TILE, map, false);
    shade(panes, plane, top_of(panes), origin, TILE, stains, true);
}

/// Writes into the RG of `texels`, rows of `width` from the world texel `origin`, how low the light reaches from
/// `toward`, past `trees` none of which is higher than `top`. For `panes`, their height and `dye`, or 0 where none is.
/// shortcut: light that comes through several panes takes the colour of the first; multiply them if that is seen.
fn shade(trees: &[&Bvh], plane: Plane, top: f32, origin: IVec2, width: usize, texels: &mut [u8], panes: bool) {
    let to_light = plane.toward.normalize();
    let slant = (to_light / to_light.z).truncate();
    let shift = slant * (top - plane.base);
    // The ray also runs on below the map's height. Without a range that is under the ground, where nothing is.
    let under = if plane.base == 0.0 && plane.low == MOON_LOW { Vec2::ZERO } else { slant * (plane.low - plane.base) };
    let rows = texels.len() / (width * 4);
    for tile in 0..width / TILE {
        let lo = (origin + ivec2((tile * TILE) as i32, 0)).as_vec2() * MOON_TEXEL;
        let hi = lo + vec2(TILE as f32, rows as f32) * MOON_TEXEL;
        // Trees in the slanted column over this piece.
        let near = reaching(trees, lo + shift.min(under).min(Vec2::ZERO), hi + shift.max(under).max(Vec2::ZERO));
        for y in 0..rows {
            for x in 0..TILE {
                let g = lo + (vec2(x as f32, y as f32) + 0.5) * MOON_TEXEL;
                let (height, met) = met_at(&near, g, top, plane);
                let texel = &mut texels[(y * width + tile * TILE + x) * 4..][..4];
                let low = sixteen((height - plane.low) / plane.span);
                match met {
                    Some(pane) if panes => texel.copy_from_slice(&[low, dye(pane.color)].concat()),
                    None if panes => texel.fill(0),
                    _ => texel[..2].copy_from_slice(&low),
                }
            }
        }
    }
}

/// The height the light first meets something on its way down past `top` to `g` on the map, and on to its lowest.
pub(super) fn height(trees: &[&Bvh], g: Vec2, top: f32, plane: Plane) -> f32 {
    met_at(trees, g, top, plane).0
}

/// `height`, and what is met there.
fn met_at<'a>(trees: &[&'a Bvh], g: Vec2, top: f32, plane: Plane) -> (f32, Option<&'a Tri>) {
    let to_moon = plane.toward.normalize();
    let from = g.extend(plane.base) + to_moon / to_moon.z * (top - plane.base);
    let mut far = (top - plane.low) / to_moon.z;
    let met = trees.iter().fold(None, |met, t| t.hit(from, -to_moon, 0.0, &mut far).or(met));
    (top - far * to_moon.z, met)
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
    fn one_walk_sorts_out_what_stops_light_and_what_glows() {
        let mut b = Batch::default();
        b.block(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ONE, Material::Wood);
        b.block(Vec3::X, Vec3::ONE, 0.0, Vec3::ONE, Material::Glow);
        let first = b.indices.len();
        b.block(Vec3::Y, Vec3::ONE, 0.0, Vec3::ONE, Material::Wood);
        b.shadowless.push(first..b.indices.len());
        let (mut all, mut glows) = (Vec::new(), Vec::new());
        sort_out(&b, Some(&mut all), Some(&mut glows));
        assert_eq!((all.len(), all.iter().filter(|t| t.glows()).count(), glows.len()), (24, 12, 12));
        // What glows still stops other light.
        let tree = Bvh::new(all);
        let hit = |counts: fn(&Tri) -> bool| tree.hit_of(vec3(1.7, 0.0, 5.0), Vec3::NEG_Z, 0.0, &mut 9.0, counts);
        assert!(hit(|_| true).is_some() && hit(|t| !t.glows()).is_none());
        assert_eq!(solids(&b).len(), 24);
    }

    #[test]
    fn what_threads_gather_comes_in_order_with_nothing_left_out() {
        let items: Vec<u32> = (0..1003).collect();
        assert_eq!(gathered(&items, 10, |run| run.to_vec()).concat(), items);
        assert!(gathered(&[0u32; 0], 10, |run| run.len()).is_empty());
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
    fn a_range_holds_both_its_ends_and_streams_round_the_camera() {
        let range = Heights { low: -200.0, high: 300.0 };
        let mut b = Batch::default();
        b.sheet(Vec2::ZERO, 16.0, 16, Material::Ground, |_| (-200.0, Vec3::ONE));
        b.block(vec3(8.0, 8.0, 299.0), vec3(1.0, 1.0, 0.5), 0.0, Vec3::ONE, Material::Wood);
        let mut light = Light::lit_within(&[(Vec2::ZERO, b)], MOON, false, Some(range));
        assert_eq!((light.span, light.low(), light.base), (504.0, -202.0, -202.0));
        light.aim_height(-200.0);
        assert!(light.base == -202.0, "near enough to stay");
        light.aim_height(299.0);
        assert!(light.turn_to(MOON, false) && (light.base - 299.0).abs() <= PLANE_STEP);
        // Under the block, down its light's way to the ground far below; and on the ground beside, which is not.
        let under = vec3(8.0, 8.0, 298.5) - MOON / MOON.z * 3.0;
        assert_eq!(light.sunlit(under), 0.0);
        assert_eq!(light.sunlit(vec3(8.0, 8.0, 300.0)), 1.0);
        light.aim_height(-200.0);
        light.turn_to(MOON, true);
        let shadow = vec3(8.0, 8.0, 298.5) - MOON / MOON.z * 498.5;
        light.follow(shadow.truncate());
        light.trace_tiles(shadow.truncate(), true);
        assert_eq!(light.sunlit(shadow), 0.0, "the block's shadow, 500 below it");
        assert_eq!(light.sunlit(shadow + vec3(6.0, -6.0, 0.0)), 1.0, "the ground does not shade itself");
        // Drops and particles land on the ground where it is, and on nothing at height 0.
        let (far, water) = light.lands(vec3(3.0, 3.0, 10.0), Vec3::NEG_Z);
        assert!((far - 210.0).abs() < 0.01 && !water, "{far}");
        assert!(light.meets(vec3(3.0, 3.0, 1.0), vec3(3.0, 3.0, -1.0)).is_none());
        assert!(light.meets(vec3(3.0, 3.0, -199.0), vec3(3.0, 3.0, -201.0)).is_some());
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

    #[test]
    fn a_map_brought_round_bit_by_bit_is_the_map_traced_at_once() {
        let mut b = block(vec3(3.0, 3.0, 2.0), 0.4);
        b.sheet(Vec2::ZERO, 40.0, 4, Material::Ground, |_| (0.0, Vec3::ONE));
        b.glyph(vec3(9.0, 9.0, 2.0), b'*', 1.0, 0.0, 0.2, Vec3::ONE);
        let world = [(Vec2::ZERO, b)];
        for (degrees, at_once) in [(2.0f32, false), (2.0, true), (40.0, false)] {
            let wish = glam::Quat::from_rotation_z(degrees.to_radians()) * MOON;
            let mut light = Light::new(&world);
            let usual = light.moon.clone();
            assert!(!light.turn_to(MOON, true), "nothing has moved");
            let mut calls = 1;
            while !light.turn_to(wish, at_once) {
                assert_eq!((light.toward, &light.moon), (MOON, &usual), "the old map stays until the new is whole");
                calls += 1;
                assert!(calls < 100_000);
            }
            assert!(calls == 1 || !at_once && degrees < 3.0);
            assert_eq!(light.toward, wish);
            assert!(light.moon == Light::lit_from(&world, wish, false).moon && light.moon != usual);
        }
    }

    #[test]
    fn a_tall_world_takes_the_wide_span_and_a_low_one_keeps_the_usual() {
        let low = Light::new(&[(Vec2::ZERO, block(vec3(3.0, 3.0, 12.0), 1.0))]);
        let high = Light::new(&[(Vec2::ZERO, block(vec3(3.0, 20.0, 30.0), 1.0))]);
        assert_eq!((low.span, high.span), (MOON_SPAN, TALL_SPAN));
        // The map of the tall one reaches where its shadow falls, and the roof of it is seen there.
        let fall = vec2(3.0, 20.0) - MOON.truncate() / MOON.z * 30.0;
        assert!(high.sunlit(fall.extend(0.0)) < 0.5 && high.sunlit(vec3(3.0, 20.0, 32.0)) > 0.5);
        let mut streamed = Light::default();
        streamed.stream();
        streamed.put(0, Some(Part::new(&block(vec3(3.0, 3.0, 2.0), 1.0))));
        assert!(!streamed.fit_span());
        streamed.put(1, Some(Part::new(&block(vec3(3.0, 3.0, 30.0), 1.0))));
        assert!(streamed.fit_span() && streamed.span == TALL_SPAN);
        streamed.put(1, None);
        assert!(streamed.fit_span() && streamed.span == MOON_SPAN);
    }

    #[test]
    fn paper_lets_a_lamp_through_dimly() {
        let mut b = Batch::default();
        b.block(vec3(2.0, 0.0, 1.0), vec3(0.05, 1.0, 1.0), 0.0, Vec3::ONE, Material::Paper);
        let mut light = Light::new(&[(Vec2::ZERO, b)]);
        light.trace_lantern(vec3(0.0, 0.0, 1.0), 10.0, &Bvh::new(Vec::new()));
        assert_eq!(lantern_seen(&light.lantern, Vec3::X, 1.5), 1.0);
        assert_eq!(lantern_seen(&light.lantern, Vec3::X, 4.0), PAPER_LETS);
        assert_eq!(lantern_seen(&light.lantern, Vec3::NEG_X, 4.0), 1.0);
    }

    #[test]
    fn a_pane_lets_light_through_in_its_colour() {
        let red = vec3(1.0, 0.0, 0.0);
        let mut b = Batch::default();
        b.sheet(Vec2::ZERO, 16.0, 1, Material::Ground, |_| (0.0, Vec3::ONE));
        let clear = Light::new(&[(Vec2::ZERO, b)]);
        assert!(!clear.glazed && clear.moon.len() == clear.size.element_product() as usize * 4);
        let mut b = Batch::default();
        b.sheet(Vec2::ZERO, 16.0, 1, Material::Ground, |_| (0.0, Vec3::ONE));
        b.block(vec3(8.0, 8.0, 3.0), vec3(1.0, 1.0, 0.05), 0.0, red, Material::Glass);
        let mut streamed = Light::default();
        streamed.stream();
        streamed.follow(vec2(8.0, 8.0));
        streamed.put(0, Some(Part::new(&b)));
        streamed.trace_tiles(vec2(8.0, 8.0), true);
        let whole = Light::new(&[(Vec2::ZERO, b)]);
        // Once as traced at first, and once the light has moved a little, over several calls.
        let wish = glam::Quat::from_rotation_z(0.05) * MOON;
        for mut light in [whole, streamed] {
            for toward in [MOON, wish] {
                let mut calls = 0;
                while light.toward != toward {
                    light.turn_to(toward, false);
                    calls += 1;
                    assert!(calls < 100_000);
                }
                let below = vec3(8.0, 8.0, 3.0) - toward / toward.z * 2.0;
                let above = vec3(8.0, 8.0, 3.0) + toward / toward.z * 2.0;
                assert_eq!((light.sunlit(below), light.stained(below), light.stained(above)), (1.0, red, Vec3::ONE));
                assert_eq!(light.stained(below + Vec3::Y * 3.0), Vec3::ONE);
            }
            light.trace_lantern(vec3(8.0, 8.0, 1.0), 10.0, &Bvh::new(Vec::new()));
            let seen = |dir: Vec3, d: f32| map_light(&light.lantern, dir, d, LANTERN_FAR);
            assert_eq!((seen(Vec3::Z, 1.5), seen(Vec3::Z, 4.0), seen(Vec3::X, 4.0)), (Vec3::ONE, red, Vec3::ONE));
        }
    }

    #[test]
    fn a_map_left_to_a_gpu_that_fails_is_traced_here_after_all() {
        let world = [(Vec2::ZERO, block(vec3(2.0, 2.0, 1.0), 0.5))];
        let mut light = Light::lit_from(&world, MOON, true);
        assert!(light.shading.any() && light.moon.as_chunks::<4>().0.iter().all(|t| t[..2] == [0, 0]));
        light.fall_back();
        assert!(!light.shading.any() && light.moon == Light::new(&world).moon);
    }

    #[test]
    fn what_falls_lands_on_a_roof_and_not_under_it() {
        let mut b = block(vec3(3.0, 3.0, 2.0), 1.0);
        b.sheet(Vec2::ZERO, 8.0, 16, Material::Ground, |p| (if p.x > 6.0 { -0.5 } else { 0.0 }, Vec3::ONE));
        b.sheet(Vec2::ZERO, 8.0, 1, Material::Water, |_| (-0.2, Vec3::ONE));
        let light = Light::new(&[(Vec2::ZERO, b)]);
        let down = |x: f32, y: f32| light.lands(vec3(x, y, 8.0), Vec3::NEG_Z);
        assert_eq!(down(3.0, 3.0), (5.0, false));
        assert_eq!(down(1.0, 6.0), (8.0, false));
        assert_eq!(down(7.0, 3.0), (8.2, true));
        // Slanting in from the side, it is stopped by the wall rather than passing under the roof.
        let (far, _) = light.lands(vec3(0.0, 3.0, 8.0), vec3(0.4, 0.0, -1.0));
        assert!(far < 8.0, "{far}");
        // And what flies any way: onto the roof, the ground, the water, past all of it, and under the ground.
        let meets = |a: Vec3, b: Vec3| light.meets(a, b).map(|(at, n, water)| (at.z, n, water));
        assert_eq!(meets(vec3(3.0, 3.0, 5.0), vec3(3.0, 3.0, 1.0)), Some((3.0, Vec3::Z, false)));
        assert_eq!(meets(vec3(1.0, 6.0, 1.0), vec3(1.0, 6.0, -1.0)), Some((0.0, Vec3::Z, false)));
        let (z, _, water) = meets(vec3(7.0, 3.0, 1.0), vec3(7.0, 3.0, -1.0)).unwrap();
        assert!((z - WATER_LEVEL).abs() < 1e-5 && water);
        assert_eq!(meets(vec3(1.0, 6.0, 1.0), vec3(1.0, 6.0, 0.5)), None);
        assert_eq!(meets(vec3(1.0, 6.0, -3.0), vec3(1.0, 6.0, -4.0)), None);
    }

    /// A yard of ground with a pond and a post in it, its corner at `at`.
    fn yard(at: Vec2) -> Batch {
        let mut b = block((at + vec2(9.0, 9.0)).extend(2.0), 0.6);
        let pond = |p: Vec2| (p - at - vec2(4.0, 4.0)).length() < 2.0;
        b.sheet(at, 16.0, 32, Material::Ground, |p| (if pond(p) { -0.5 } else { 0.0 }, Vec3::ONE));
        b.sheet(at + 1.0, 6.0, 4, Material::Water, |_| (-0.2, Vec3::ONE));
        b
    }

    /// Where the window and a whole map differ, texels of the world both hold.
    fn differ(window: &Light, whole: &Light) -> usize {
        let from = window.first.max(IVec2::ZERO);
        let to = (window.first + window.size.as_ivec2()).min(whole.size.as_ivec2());
        assert!(to.x - from.x >= 256 && to.y - from.y >= 256, "{from} {to}");
        (from.y..to.y)
            .flat_map(|y| (from.x..to.x).map(move |x| ivec2(x, y)))
            .filter(|&at| window.moon[window.byte(at)..][..4] != whole.moon[whole.byte(at)..][..4])
            .count()
    }

    #[test]
    fn a_window_finds_a_texel_at_its_own_place_however_it_has_moved() {
        let mut light = Light::default();
        light.stream();
        light.put(0, Some(Part::new(&yard(vec2(200.0, 40.0)))));
        for about in [vec2(208.0, 48.0), vec2(150.0, 48.0), vec2(190.0, 70.0), vec2(208.0, 48.0)] {
            light.follow(about);
            light.trace_tiles(about, true);
            // The pond is damp, the dry ground far from it is not, nor is what lies outside the window.
            assert!(light.damp(vec2(204.0, 44.0)) > 0.9 && light.damp(vec2(214.0, 54.0)) == 0.0, "{about}");
            assert_eq!(light.damp(vec2(204.0, 44.0) + 128.0), 0.0);
            let rect = (light.first + (WINDOW as i32 / 2), uvec2(8, 8));
            assert_eq!(light.patches(rect, None).iter().map(|p| p.1.len()).sum::<usize>(), 256);
        }
        light.follow(vec2(-300.0, -300.0));
        assert_eq!(light.damp(vec2(204.0, 44.0)), 0.0);
    }

    #[test]
    fn a_map_streamed_tile_by_tile_is_the_map_traced_at_once_and_a_chunk_taken_away_leaves_none() {
        let world = [
            (Vec2::ZERO, yard(vec2(16.0, 16.0))),
            (Vec2::ZERO, yard(vec2(40.0, 24.0))),
            (Vec2::ZERO, yard(Vec2::ZERO)),
        ];
        let whole = Light::new(&world);
        let mut light = Light::default();
        light.stream();
        light.follow(vec2(32.0, 32.0));
        let trace = |light: &mut Light| while !light.trace_tiles(vec2(32.0, 32.0), false).is_empty() {};
        for (i, (_, b)) in world.iter().enumerate().take(2) {
            light.put(i, Some(Part::new(b)));
            trace(&mut light);
        }
        let two = light.moon.clone();
        light.put(2, Some(Part::new(&world[2].1)));
        trace(&mut light);
        assert_eq!(differ(&light, &whole), 0);
        assert!(light.moon != two);
        light.put(2, None);
        trace(&mut light);
        assert_eq!(differ(&light, &Light::new(&world[..2])), 0);

        // And a light brought round in the window is the light traced for it at once.
        let wish = glam::Quat::from_rotation_z(0.05) * MOON;
        let old = light.moon.clone();
        while !light.turn_to(wish, false) {
            assert_eq!((light.toward, &light.moon), (MOON, &old));
        }
        assert_eq!(differ(&light, &Light::lit_from(&world[..2], wish, false)), 0);
    }
}
