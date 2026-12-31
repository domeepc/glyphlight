//! What a ray meets: triangles in a tree of boxes. `shaders/trace.frag` has the twin of `Bvh::hit`.
use super::pool::bands;
use glam::{Vec3, Vec3A, Vec4, vec3};
use std::sync::OnceLock;

const LEAF: usize = 4;
/// Triangles of the figures handed to a thread at a time.
pub(super) const SHARE: usize = 4096;

#[derive(Clone, Copy)]
pub struct Tri {
    pub(super) a: Vec3,
    pub(super) ab: Vec3,
    pub(super) ac: Vec3,
    pub(super) color: Vec3,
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
    /// What the rays of the processor go through; made when first wanted.
    wide: OnceLock<Wide>,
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
        Self { tris, nodes, first_leaf, wide: OnceLock::new() }
    }

    /// Sorts them first, for what is built once and traced for good.
    pub(super) fn sorted(mut tris: Vec<Tri>) -> Self {
        let room = LEAF * tris.len().div_ceil(LEAF).max(1).next_power_of_two();
        halve(&mut tris, room);
        let tree = Self::new(tris);
        tree.wide();
        tree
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

    /// On this thread alone, which may be one that `bands` waits for.
    fn wide(&self) -> &Wide {
        self.wide.get_or_init(|| {
            let mut wide = Wide::sized(self);
            wide.leaves.iter_mut().enumerate().for_each(|(i, out)| *out = self.four_triangles(i));
            wide.boxes.iter_mut().enumerate().for_each(|(i, out)| *out = self.four_boxes(i));
            wide
        })
    }

    /// Makes on all cores what the first ray would otherwise wait for: for a large tree that the processor traces. Not
    /// from inside `bands`.
    pub(super) fn ready(self) -> Self {
        self.wide.get_or_init(|| {
            let mut wide = Wide::sized(&self);
            bands(&mut wide.leaves, SHARE / LEAF, |run, out| {
                out.iter_mut().enumerate().for_each(|(k, out)| *out = self.four_triangles(run * SHARE / LEAF + k));
            });
            bands(&mut wide.boxes, SHARE / LEAF, |run, out| {
                out.iter_mut().enumerate().for_each(|(k, out)| *out = self.four_boxes(run * SHARE / LEAF + k));
            });
            wide
        });
        self
    }

    fn four_triangles(&self, leaf: usize) -> [Vec4; 9] {
        let mut out = [[0.0; 4]; 9];
        for (k, t) in self.tris[leaf * LEAF..].iter().take(LEAF).enumerate() {
            for (part, v) in [t.a, t.ab, t.ac].into_iter().enumerate() {
                (0..3).for_each(|axis| out[part * 3 + axis][k] = v[axis]);
            }
        }
        out.map(Vec4::from_array)
    }

    fn four_boxes(&self, node: usize) -> [Vec4; 6] {
        let mut out = [[0.0; 4]; 6];
        for (k, n) in self.nodes[4 * node + 3..][..4].iter().enumerate() {
            (0..3).for_each(|axis| (out[axis][k], out[axis + 3][k]) = (n.lo[axis], n.hi[axis]));
        }
        out.map(Vec4::from_array)
    }

    /// Pulls `far` in to the first triangle met between `near` and `far`, and gives that triangle.
    pub(super) fn hit(&self, from: Vec3, dir: Vec3, near: f32, far: &mut f32) -> Option<&Tri> {
        self.search(from, dir, near, far, false, |_| true)
    }

    /// Whether any triangle that `counts` lies between `near` and `far`, which is found sooner than the first.
    pub(super) fn blocks(&self, from: Vec3, dir: Vec3, near: f32, mut far: f32, counts: impl Fn(&Tri) -> bool) -> bool {
        self.search(from, dir, near, &mut far, true, counts).is_some()
    }

    #[inline]
    fn search(
        &self,
        from: Vec3,
        dir: Vec3,
        near: f32,
        far: &mut f32,
        any: bool,
        counts: impl Fn(&Tri) -> bool,
    ) -> Option<&Tri> {
        let mut found = None;
        if self.tris.is_empty() {
            return found;
        }
        let wide = self.wide();
        let inv = dir.recip();
        let (over, origin) = (inv.to_array().map(Vec4::splat), from.to_array().map(Vec4::splat));
        // By `inv`, as -0.0 is not below zero: a light due east or overhead has such a part.
        let [x, y, z] = inv.to_array().map(|part| if part < 0.0 { 3 } else { 0 });
        // Three wait at most for each row gone down.
        let mut stack = [(0usize, f32::NEG_INFINITY); 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let (at, entered) = stack[top];
            if entered >= *far {
                continue;
            }
            if let Some(leaf) = at.checked_sub(self.first_leaf) {
                let Some(four) = wide.leaves.get(leaf) else { continue };
                let (met, d) = meet(four, from, dir, near, *far);
                if met == 0 {
                    continue;
                }
                for (k, d) in d.to_array().into_iter().enumerate().filter(|(k, _)| met >> k & 1 == 1) {
                    let t = &self.tris[leaf * LEAF + k];
                    if d < *far && counts(t) {
                        (*far, found) = (d, Some(t));
                        if any {
                            return found;
                        }
                    }
                }
                continue;
            }
            let Some(q) = wide.boxes.get(at) else {
                // The row over the leaves, in a tree of an odd number of rows.
                (stack[top], stack[top + 1]) = ((2 * at + 1, entered), (2 * at + 2, entered));
                top += 2;
                continue;
            };
            let wall = |side: usize, axis: usize| (q[side] - origin[axis]) * over[axis];
            let t0 = wall(x, 0).max(wall(1 + y, 1)).max(wall(2 + z, 2)).max(Vec4::splat(near));
            let t1 = wall(3 - x, 0).min(wall(4 - y, 1)).min(wall(5 - z, 2)).min(Vec4::splat(*far));
            // Asked this way round, a ray along a box's very face, which is not a number, looks inside.
            let mut open = !t0.cmpgt(t1).bitmask() & 15;
            let (t0, base) = (t0.to_array(), top);
            while open != 0 {
                let k = open.trailing_zeros() as usize;
                open &= open - 1;
                // The nearest on top.
                let mut j = top;
                while j > base && stack[j - 1].1 < t0[k] {
                    stack[j] = stack[j - 1];
                    j -= 1;
                }
                stack[j] = (4 * at + 3 + k, t0[k]);
                top += 1;
            }
        }
        found
    }
}

/// A tree laid out for four boxes or triangles at a time.
struct Wide {
    /// For each node its four grandchildren: their three lowest sides, then their highest.
    boxes: Vec<[Vec4; 6]>,
    /// For each leaf its triangles: a corner and two sides. What is left over has no size and is never met.
    leaves: Vec<[Vec4; 9]>,
}

impl Wide {
    fn sized(tree: &Bvh) -> Self {
        let quads = tree.nodes.len().saturating_sub(3) / 4;
        Self { boxes: vec![[Vec4::ZERO; 6]; quads], leaves: vec![[Vec4::ZERO; 9]; tree.tris.len().div_ceil(LEAF)] }
    }
}

/// Which of four triangles a ray meets between `near` and `far`, a bit each, and how far off.
#[inline(always)]
fn meet(four: &[Vec4; 9], from: Vec3, dir: Vec3, near: f32, far: f32) -> (u32, Vec4) {
    let [ax, ay, az, bx, by, bz, cx, cy, cz] = *four;
    let [dx, dy, dz] = dir.to_array().map(Vec4::splat);
    let (px, py, pz) = (dy * cz - cy * dz, dz * cx - cz * dx, dx * cy - cx * dy);
    let inv = Vec4::ONE / (bx * px + by * py + bz * pz);
    let (sx, sy, sz) = (from.x - ax, from.y - ay, from.z - az);
    let u = (sx * px + sy * py + sz * pz) * inv;
    let (qx, qy, qz) = (sy * bz - by * sz, sz * bx - bz * sx, sx * by - bx * sy);
    let v = (dx * qx + dy * qy + dz * qz) * inv;
    let d = (cx * qx + cy * qy + cz * qz) * inv;
    let inside = u.cmpge(Vec4::ZERO) & v.cmpge(Vec4::ZERO) & (u + v).cmple(Vec4::ONE);
    ((inside & d.cmpgt(Vec4::splat(near)) & d.cmplt(Vec4::splat(far))).bitmask(), d)
}

/// The first thing met in any of the trees, with `far` pulled in to it.
pub(super) fn first<'a>(
    trees: impl IntoIterator<Item = &'a Bvh>,
    from: Vec3,
    dir: Vec3,
    far: &mut f32,
) -> Option<&'a Tri> {
    trees.into_iter().fold(None, |met, t| t.hit(from, dir, 0.0, far).or(met))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rand::Rng;

    #[test]
    fn the_tree_finds_what_trying_every_triangle_finds() {
        let mut rng = Rng::new(3);
        let mut point = |spread: f32| vec3(rng.unit(), rng.unit(), rng.unit()) * spread - spread * 0.5;
        let tris: Vec<Tri> =
            (0..300).map(|_| Tri { a: point(20.0), ab: point(3.0), ac: point(3.0), color: Vec3::ONE }).collect();
        let every = tris.clone();
        let tree = Bvh::sorted(tris);
        let mut met = 0;
        for _ in 0..500 {
            let (from, dir) = (point(30.0), point(2.0).normalize());
            let mut slow = 40.0;
            for t in &every {
                Bvh::new(vec![*t]).hit(from, dir, 0.0, &mut slow);
            }
            let mut far = 40.0;
            assert_eq!(tree.blocks(from, dir, 0.0, 40.0, |_| true), slow < 40.0);
            met += tree.hit(from, dir, 0.0, &mut far).is_some() as usize;
            assert_eq!(far, slow);
        }
        assert!(met > 20);
        assert!(Bvh::new(Vec::new()).hit(Vec3::ZERO, vec3(-1.0, 0.0, 1.0), 0.0, &mut 9.0).is_none());
    }
}
