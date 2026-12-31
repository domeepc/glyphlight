//! The light that what glows gives off: every surface of `Material::Glow` that is not black. A batch's such surfaces
//! are summed, by cells of the world, into emitters; each tile of a block of probes lists the emitters that reach it,
//! and a probe takes the light of those it has a straight way to. Nothing here is random, so still light never
//! flickers. `shaders/trace.frag` has the twin of `Emitter::given`.
use super::mesh::{Batch, Material};
use super::pool::gathered;
use super::rays::{Bvh, SHARE, Tri};
use super::shade;
use super::trace;
use glam::{IVec2, Vec2, Vec3, ivec2, vec2};
use std::collections::BTreeMap;

/// Ground units and height of the cells whose glowing surfaces count as one emitter.
const CELL: f32 = 1.0;
/// Triangles longer than this are cut up, so that a large one lights from all over itself.
const CUT: f32 = 0.5;
/// The most emitters a tile lists. Past it, those of ever larger cells are made one: none is left out.
pub const MOST: usize = 64;
/// No light goes further than this, and none is followed once it is fainter than `FAINT`.
const FAR: f32 = 16.0;
const FAINT: f32 = 0.01;
/// The ray to an emitter stops this short of it, so that a pane flush with its wall is not shut in by the wall.
pub const SHORT: f32 = 0.1;
/// A figure is met only this far from the probe, or a probe inside a body would be black.
pub const BODY: f32 = 0.35;
/// What strength 1 comes to.
const BRIGHT: f32 = 2.5;
/// Traces that a tile goes on easing after its list has changed.
pub const SETTLE: u8 = 60;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Emitter {
    pub at: Vec3,
    pub color: Vec3,
    /// A quarter of the surface: the light is `color * q / (d² + q)`.
    pub q: f32,
    /// Where it has faded to nothing. 0 until `lit`.
    pub reach: f32,
}

impl Emitter {
    fn reached(mut self) -> Self {
        self.reach = (self.q * self.color.max_element() / FAINT).sqrt().min(FAR);
        self
    }

    /// At `strength`, `Look::glow_light`.
    pub fn lit(mut self, strength: f32) -> Self {
        self.color *= strength * BRIGHT;
        self.reached()
    }

    /// What it gives the point `p`, past `trees` and `figures`.
    pub fn given(&self, p: Vec3, trees: &[&Bvh], figures: Option<&Bvh>) -> Vec3 {
        let to = self.at - p;
        let d2 = to.length_squared();
        if d2 >= self.reach * self.reach {
            return Vec3::ZERO;
        }
        let d = d2.sqrt();
        if d > SHORT {
            let far = d - SHORT;
            if trees.iter().any(|t| t.blocks(p, to / d, 0.0, far, |_| true)) {
                return Vec3::ZERO;
            }
            if figures.is_some_and(|t| t.blocks(p, to / d, BODY, far, |t| !t.glows())) {
                return Vec3::ZERO;
            }
        }
        let fade = 1.0 - (d2 / (self.reach * self.reach)).powi(2);
        self.color * (self.q / (d2 + self.q) * fade * fade)
    }
}

/// Those that lie in one cell of this size, as one. In the order of the cells, so that sums come out the same.
fn gather(pieces: impl IntoIterator<Item = Emitter>, cell: f32) -> Vec<Emitter> {
    let mut cells = BTreeMap::<[i32; 3], (Vec3, Vec3, f32)>::new();
    for e in pieces {
        let sum = cells.entry((e.at / cell).floor().as_ivec3().to_array()).or_default();
        *sum = (sum.0 + e.at * e.q, sum.1 + e.color * e.q, sum.2 + e.q);
    }
    cells.into_values().map(|(at, color, q)| Emitter { at: at / q, color: color / q, q, reach: 0.0 }).collect()
}

/// The emitters of what glows in a batch.
pub fn glowing(b: &Batch) -> Vec<Emitter> {
    emitters(&trace::made_of(b, Material::Glow))
}

/// `glowing` of triangles already picked out.
pub(super) fn emitters(glows: &[Tri]) -> Vec<Emitter> {
    let mut pieces = Vec::new();
    for t in glows {
        shade::points(t.corners(), CUT, &mut |at, area| {
            pieces.push(Emitter { at, color: t.color(), q: area / 4.0, reach: 0.0 });
        });
    }
    gather(pieces, CELL)
}

/// What a block of probes is lit by in a trace.
#[derive(Clone, Copy, Default)]
pub struct Glow<'a> {
    /// All there are, `lit`.
    pub emitters: &'a [Emitter],
    /// The solids that do not glow: what stands between an emitter and a probe.
    pub dark: &'a [&'a Bvh],
    /// A chunk has come or gone since the last trace.
    pub moved: bool,
    /// The figures that stand between too, with `Look::glow_shadows`, and where they are not as last traced.
    pub figures: Option<&'a Bvh>,
    pub stirred: &'a [(Vec2, Vec2)],
}

/// The figures of the last trace, by cells of the ground: a hash of the triangles whose middle lies in each, and the
/// ground they cover.
#[derive(Default)]
pub struct Shadowers(BTreeMap<[i32; 2], (u64, Vec2, Vec2)>);

impl Shadowers {
    /// Takes the figures of this trace, and gives the rectangles of ground where they differ from the last one's. Those
    /// that glow do not count.
    pub fn stir(&mut self, tris: &[Tri]) -> Vec<(Vec2, Vec2)> {
        // Summed, so that the order of the triangles does not count.
        let join = |cell: &mut (u64, Vec2, Vec2), (hash, lo, hi): (u64, Vec2, Vec2)| {
            *cell = (cell.0.wrapping_add(hash), cell.1.min(lo), cell.2.max(hi));
        };
        const NONE: (u64, Vec2, Vec2) = (0, Vec2::INFINITY, Vec2::NEG_INFINITY);
        let shares = gathered(tris, SHARE, |tris| {
            let mut now = BTreeMap::<[i32; 2], (u64, Vec2, Vec2)>::new();
            for t in tris.iter().filter(|t| !t.glows()) {
                let [a, b, c] = t.corners();
                let hash = [a, b, c].iter().flat_map(|v| v.to_array()).fold(0xcbf2_9ce4_8422_2325, |h: u64, x| {
                    (h ^ u64::from(x.to_bits())).wrapping_mul(0x100_0000_01b3)
                });
                let at = ((a + b + c).truncate() / (3.0 * CELL)).floor().as_ivec2().to_array();
                let (lo, hi) = (a.min(b).min(c).truncate(), a.max(b).max(c).truncate());
                join(now.entry(at).or_insert(NONE), (hash, lo, hi));
            }
            now
        });
        let mut now = BTreeMap::new();
        for (at, cell) in shares.into_iter().flatten() {
            join(now.entry(at).or_insert(NONE), cell);
        }
        let was = std::mem::replace(&mut self.0, now);
        let differing = |from: &BTreeMap<[i32; 2], (u64, Vec2, Vec2)>, to: &BTreeMap<_, (u64, Vec2, Vec2)>| {
            let gone = from.iter().filter(|(at, cell)| to.get(*at).is_none_or(|other| other.0 != cell.0));
            gone.map(|(_, cell)| (cell.1, cell.2)).collect::<Vec<_>>()
        };
        let mut stirred = differing(&was, &self.0);
        stirred.extend(differing(&self.0, &was));
        stirred
    }
}

#[derive(Default)]
pub struct Tile {
    pub list: Vec<Emitter>,
    /// Traces yet for which its probes ease toward their light: `SETTLE` when the list is not the last trace's, or
    /// what stands about is not.
    pub restless: u8,
}

/// The tiles under a block of probes, each `tile` columns a side, fixed to the world.
#[derive(Default)]
pub struct Tiles {
    /// The world tile the table starts at.
    pub first: IVec2,
    pub across: i32,
    pub tile: i32,
    /// Height between the block's layers.
    pub rise: f32,
    /// A column takes its turn at the restless every this many traces, and eases this far when it does.
    pub every: usize,
    pub ease: f32,
    pub tiles: Vec<Tile>,
}

impl Tiles {
    /// The tile the column of `cell` stands in.
    pub fn of(&self, cell: IVec2) -> Option<&Tile> {
        let at = cell.div_euclid(IVec2::splat(self.tile.max(1))) - self.first;
        let inside = at.min_element() >= 0 && at.max_element() < self.across;
        inside.then(|| &self.tiles[(at.y * self.across + at.x) as usize])
    }

    /// Lists anew, for the block of `side` columns, `step` apart, that starts at `cell`.
    pub fn update(&mut self, glow: Glow, cell: IVec2, (side, step, rise): (usize, f32, f32), tile: i32) {
        let first = cell.div_euclid(IVec2::splat(tile));
        let across = (side as i32 + tile - 1) / tile + 1;
        let (was, over) = (self.first, self.across);
        let mut old = std::mem::take(&mut self.tiles);
        let size = tile as f32 * step;
        let touches = |e: &Emitter, lo: Vec2, hi: Vec2| {
            e.at.truncate().distance_squared(e.at.truncate().clamp(lo, hi)) < e.reach * e.reach
        };
        let (lo, hi) = (first.as_vec2() * size, (first + across).as_vec2() * size);
        let near: Vec<Emitter> = glow.emitters.iter().copied().filter(|e| touches(e, lo, hi)).collect();
        self.tiles = (0..across * across)
            .map(|i| {
                let at = first + ivec2(i % across, i / across);
                let lo = at.as_vec2() * size;
                let mut list: Vec<Emitter> =
                    near.iter().copied().filter(|e| touches(e, lo, lo + vec2(size, size))).collect();
                let mut cell = CELL;
                while list.len() > MOST {
                    cell *= 2.0;
                    list = gather(list, cell).into_iter().map(Emitter::reached).collect();
                }
                let from = at - was;
                let held = (from.min_element() >= 0 && from.max_element() < over)
                    .then(|| std::mem::take(&mut old[(from.y * over + from.x) as usize]));
                // What a figure that moved may newly shade, or no longer does: between the tile and one of its emitters.
                let shaded = |e: &Emitter| {
                    let (a, b) = (lo.min(e.at.truncate()), (lo + size).max(e.at.truncate()));
                    glow.stirred.iter().any(|s| s.0.cmple(b).all() && s.1.cmpge(a).all())
                };
                // A tile new to the table has only new columns, which wait for no change.
                let changed = held.as_ref().is_some_and(|h| h.list != list)
                    || (glow.moved && !list.is_empty())
                    || list.iter().any(shaded);
                let restless = if changed { SETTLE } else { held.map_or(0, |h| h.restless.saturating_sub(1)) };
                Tile { list, restless }
            })
            .collect();
        (self.first, self.across, self.tile, self.rise) = (first, across, tile, rise);
    }

    /// Whether any probe is, or has just been, lit.
    pub fn any(&self) -> bool {
        self.tiles.iter().any(|t| !t.list.is_empty() || t.restless > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::solids;
    use glam::vec3;

    fn cube(at: Vec3, color: Vec3, material: Material) -> Batch {
        let mut b = Batch::default();
        b.block(at, Vec3::splat(0.25), 0.0, color, material);
        b
    }

    #[test]
    fn what_glows_lights_less_further_off_and_nothing_past_a_wall() {
        let found = glowing(&cube(vec3(0.5, 0.5, 0.5), Vec3::X, Material::Glow));
        assert_eq!(found.len(), 1);
        // A cube of 0.5: a surface of 1.5.
        assert!((found[0].q - 0.375).abs() < 0.01 && found[0].at.distance(Vec3::splat(0.5)) < 0.01, "{found:?}");
        let e = found[0].lit(1.0);
        let at = |x: f32| e.given(vec3(0.5 + x, 0.5, 0.5), &[], None);
        assert!(at(1.0).x > at(2.0).x && at(2.0).x > 0.0 && at(2.0).y == 0.0);
        assert_eq!(at(e.reach + 0.1), Vec3::ZERO);
        let mut wall = Batch::default();
        wall.block(vec3(1.5, 0.5, 1.0), vec3(0.05, 1.0, 1.0), 0.0, Vec3::ONE, Material::Stone);
        let wall = [Bvh::new(solids(&wall))];
        assert_eq!(e.given(vec3(2.5, 0.5, 0.5), &[&wall[0]], None), Vec3::ZERO);
        assert!(e.given(vec3(1.0, 0.5, 0.5), &[&wall[0]], None).x > 0.0);
        assert!(glowing(&cube(Vec3::ZERO, Vec3::ZERO, Material::Glow)).is_empty());
        assert!(glowing(&cube(Vec3::ZERO, Vec3::X, Material::Stone)).is_empty());
    }

    #[test]
    fn a_figure_shades_but_not_from_within_and_its_tiles_rest_once_it_stops() {
        let lamp = glowing(&cube(vec3(0.5, 0.5, 0.5), Vec3::X, Material::Glow))[0].lit(1.0);
        let body = |x: f32| solids(&cube(vec3(x, 0.5, 0.5), Vec3::ONE, Material::Cloth));
        let tree = Bvh::new(body(2.0));
        assert_eq!(lamp.given(vec3(3.0, 0.5, 0.5), &[], Some(&tree)), Vec3::ZERO);
        assert!(lamp.given(vec3(2.0, 0.5, 0.5), &[], Some(&tree)).x > 0.0);
        let mut shadowers = Shadowers::default();
        let mut tiles = Tiles::default();
        let mut trace = |x: f32| {
            let stirred = shadowers.stir(&body(x));
            let glow = Glow { emitters: &[lamp], stirred: &stirred, ..Default::default() };
            tiles.update(glow, IVec2::ZERO, (48, 0.5, 0.6), 8);
            tiles.of(ivec2(6, 0)).unwrap().restless
        };
        // The first: the table is new, but the figure is news.
        trace(2.0);
        assert_eq!(trace(2.1), SETTLE);
        for left in (0..SETTLE).rev() {
            assert_eq!(trace(2.1), left);
        }
        assert!(!shadowers.stir(&[]).is_empty() && shadowers.stir(&[]).is_empty());
    }

    #[test]
    fn a_crowded_tile_merges_and_loses_no_light() {
        // Two hundred small things on two units of ground.
        let crowd: Vec<Emitter> = (0..200)
            .map(|i| {
                let at = vec3((i % 20) as f32 * 0.1, (i / 20) as f32 * 0.2, 0.5);
                Emitter { at, color: Vec3::ONE, q: 0.02, reach: 0.0 }.lit(1.0)
            })
            .collect();
        let mut tiles = Tiles::default();
        tiles.update(Glow { emitters: &crowd, ..Default::default() }, IVec2::ZERO, (48, 0.5, 0.6), 8);
        let list = &tiles.of(IVec2::ZERO).unwrap().list;
        assert!(list.len() <= MOST);
        assert!((list.iter().map(|e| e.q).sum::<f32>() - 4.0).abs() < 0.001);
        // Nor does what a tile lists go by where the block stands, so the camera can make nothing pop.
        let mut moved = Tiles::default();
        moved.update(Glow { emitters: &crowd, ..Default::default() }, ivec2(-13, -7), (48, 0.5, 0.6), 8);
        assert!(moved.of(IVec2::ZERO).unwrap().list == *list);
    }
}
