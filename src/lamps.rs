//! Lamps besides the lantern: the few that matter most to the view, each with a distance map of its own like the
//! lantern's. A still lamp's scenery is traced once; figures near it are laid over that each frame.
use super::renderer::Lamp;
use super::trace::{Bvh, FINER, MAP, PANES, cast};
use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, ivec2, vec2};

/// Lamps that are obeyed at once unless `Look::lamps` says otherwise.
pub const MOST: usize = 6;
/// Maps brought up to date in one frame at most, so that many lamps cost no more than these.
const A_FRAME: usize = 6;
/// The farthest a lamp reaches.
pub const FARTHEST: f32 = 32.0;
/// A lamp that has moved this far has its scenery traced again.
const MOVED: f32 = 0.05;
/// Lamps this near one another from a frame to the next are the same one.
const SAME: f32 = 1.5;
/// How far a lamp already lit may fall behind another before it gives way.
const KEPT: f32 = 2.0;
/// Seconds a lamp takes to come or go when more are near than are obeyed.
const FADE: f32 = 0.35;
/// Figures this near a lamp cast nothing: whoever carries it must not stand in its light.
const CARRIED: f32 = 0.7;
/// Tiles along a side of a `LampGrid` at most, the starts that takes in the table, and tiles a lamp is listed in at most.
const TILES: usize = 32;
pub const STARTS: usize = TILES * TILES + 1;
pub const ENTRIES: usize = 128;

/// Which lamps reach where: square tiles pinned to the world, over all that the lamps' discs cover. Outside them no
/// lamp reaches.
#[derive(Default)]
pub struct LampGrid {
    first: IVec2,
    tile: f32,
    across: i32,
    /// By tile, row by row, in the order the lamps were given, or the sums in floats would change.
    lists: Vec<Vec<u32>>,
}

impl LampGrid {
    /// Of lamps given by number, middle and radius.
    pub fn over(discs: impl Iterator<Item = (u32, Vec2, f32)>) -> Self {
        // Room for rounding, and nothing endless, or no tile would ever be large enough.
        let discs: Vec<_> = discs.filter(|d| d.1.is_finite()).map(|(i, at, r)| (i, at, r + 0.05)).collect();
        if discs.is_empty() {
            return Self::default();
        }
        let lo = discs.iter().fold(Vec2::INFINITY, |lo, d| lo.min(d.1 - d.2));
        let hi = discs.iter().fold(Vec2::NEG_INFINITY, |hi, d| hi.max(d.1 + d.2));
        // This ends: a disc smaller than a tile touches 4 at most.
        let mut tile = 4.0;
        loop {
            let first = (lo / tile).floor();
            let across = ((hi / tile).floor() - first).max_element() + 1.0;
            // Tiles far from the middle of the world are numbered inexactly in floats.
            if across <= TILES as f32 && first.abs().max_element() < 4e6 {
                let mut grid = Self { first: first.as_ivec2(), tile, across: across as i32, lists: Vec::new() };
                if grid.fill(&discs) {
                    return grid;
                }
            }
            tile *= 2.0;
        }
    }

    /// False if a lamp would be listed too often.
    fn fill(&mut self, discs: &[(u32, Vec2, f32)]) -> bool {
        self.lists.resize_with((self.across * self.across) as usize, Vec::new);
        let most = IVec2::splat(self.across - 1);
        for &(i, at, r) in discs {
            let cell = |p: Vec2| (p / self.tile).floor().as_ivec2().saturating_sub(self.first);
            let (from, to) = (cell(at - r).max(IVec2::ZERO), cell(at + r).min(most));
            let mut listed = 0;
            for y in from.y..=to.y {
                for x in from.x..=to.x {
                    let lo = self.first.saturating_add(ivec2(x, y)).as_vec2() * self.tile;
                    if at.distance_squared(at.max(lo).min(lo + self.tile)) <= r * r {
                        self.lists[(y * self.across + x) as usize].push(i);
                        listed += 1;
                    }
                }
            }
            if listed > ENTRIES {
                return false;
            }
        }
        true
    }

    /// The lamps that may reach `p`.
    pub fn at(&self, p: Vec2) -> &[u32] {
        if self.across == 0 {
            return &[];
        }
        let at = (p / self.tile).floor().as_ivec2().saturating_sub(self.first);
        let inside = at.min_element() >= 0 && at.max_element() < self.across;
        if inside { &self.lists[(at.y * self.across + at.x) as usize] } else { &[] }
    }
}

/// The table the shaders read, from `Lamps::uniforms`: the starts of two grids' lists, the slots' vectors, then the
/// lists of slots. The second grid is only there for a view turned by `view`, for the glow in the air. With it, each
/// grid as `u_tiles` says it.
pub fn table(lamps: &[[f32; 4]], view: Option<f32>) -> (Vec<u32>, [[f32; 4]; 2]) {
    let mut words = vec![0; 2 * STARTS];
    words.extend(lamps.as_flattened().iter().map(|v| v.to_bits()));
    let lit = || (0..lamps.len() / 2).filter(|i| lamps[2 * i][3] > 0.0).map(|i| (i as u32, lamps[2 * i]));
    let ground = LampGrid::over(lit().map(|(i, [x, y, _, r])| (i, vec2(x, y), r)));
    // A view's ray passes lamps far from its foot, so this one goes by the feet of the rays, as `dust()` does, and by
    // the reach of the glow as their slant stretches it.
    let air = view.map(|turn| {
        let slant = Vec2::from_angle(turn).rotate(Vec2::splat(-0.612)) / 0.5;
        LampGrid::over(lit().map(|(i, [x, y, z, r])| (i, vec2(x, y) - slant * z, 0.9 * r)))
    });
    let mut tiles = [[0.0; 4]; 2];
    for (g, grid) in [Some(ground), air].into_iter().enumerate() {
        let Some(grid) = grid else { continue };
        tiles[g] = [grid.first.x as f32, grid.first.y as f32, grid.tile, grid.across as f32];
        for (i, list) in grid.lists.iter().enumerate() {
            words[g * STARTS + i] = words.len() as u32;
            words.extend(list);
        }
        words[g * STARTS + grid.lists.len()] = words.len() as u32;
    }
    (words, tiles)
}

#[derive(Default)]
struct Slot {
    lamp: Option<Lamp>,
    /// Where its map was traced from, and the distance 1.0 stands for in it. 0 is no map.
    from: Vec3,
    reach: f32,
    strength: f32,
    stale: bool,
    /// The scenery alone, and with the figures laid over it.
    bare: Vec<u8>,
    shown: Vec<u8>,
    shaded: bool,
    /// `shown` is new and wants uploading.
    fresh: bool,
    /// How far outside its light the view's middle lies, and the frames it has waited for its turn.
    off: f32,
    waited: u32,
}

pub struct Lamps {
    /// The height the view is at, with `Look::heights`; `None` for the flat ground at 0.
    pub(super) height: Option<f32>,
    /// `Look::shadows`: the maps, and the lantern's, are `FINER`.
    pub(super) fine: bool,
    slots: Vec<Slot>,
    /// The texels of a map as last traced, with its panes.
    size: usize,
    time: Option<f32>,
}

impl Default for Lamps {
    fn default() -> Self {
        let mut lamps = Self { height: None, fine: false, slots: Vec::new(), size: 0, time: None };
        lamps.hold(MOST);
        lamps
    }
}

/// One lamp as it lights: where, how far, what colour, and its map with the distance 1.0 stands for.
pub struct Lit<'a> {
    pub at: Vec3,
    pub radius: f32,
    pub color: Vec3,
    pub map: &'a [u8],
    pub reach: f32,
}

/// `lamp` as far as it is obeyed. None gives no light.
fn held(lamp: &Lamp) -> Option<Lamp> {
    let color = Vec3::from_array(lamp.color.to_array().map(|c| if c.is_nan() { 0.0 } else { c.clamp(0.0, 16.0) }));
    (lamp.at.is_finite() && lamp.radius > 0.01 && color != Vec3::ZERO).then(|| Lamp {
        at: lamp.at,
        radius: lamp.radius.min(FARTHEST),
        color,
    })
}

impl Lamps {
    /// Obeys `most` lamps at once from now on. Another number than before drops all their maps.
    pub fn hold(&mut self, most: usize) {
        if most != self.slots.len() {
            self.slots.clear();
            self.slots.resize_with(most, Slot::default);
        }
    }

    pub fn most(&self) -> usize {
        self.slots.len()
    }

    /// No map is good any more: each lamp is dark until its own is traced again.
    pub fn drop_maps(&mut self) {
        for slot in &mut self.slots {
            (slot.reach, slot.strength) = (0.0, 0.0);
        }
    }

    /// The next `pick` fades nothing.
    pub fn forget(&mut self) {
        self.time = None;
    }

    /// Has the maps that what stands in a box can shade traced anew.
    pub fn stale(&mut self, lo: Vec3, hi: Vec3) {
        for slot in &mut self.slots {
            slot.stale |= (slot.from.clamp(lo, hi) - slot.from).length() < slot.reach;
        }
    }

    /// Picks the lamps that matter most round `centre` and, of those whose maps are due now, gives the slot, whether
    /// to cast it anew and whether figures shade it. `glazed` keeps rows for the panes.
    pub fn pick(
        &mut self,
        lamps: &[Lamp],
        glazed: bool,
        figures: &Bvh,
        centre: Vec2,
        time: f32,
    ) -> Vec<(usize, bool, bool)> {
        let step = self.time.map_or(1.0, |last| ((time - last) / FADE).clamp(0.0, 1.0));
        self.time = Some(time);
        // How far outside its own light the middle of the view lies.
        let height = self.height;
        let mut near: Vec<(f32, Lamp)> = lamps
            .iter()
            .filter_map(held)
            .map(|l| {
                let lit = self.slots.iter().any(|s| s.lamp.is_some_and(|o| o.at.distance(l.at) < SAME));
                // With a range, height counts: a lamp far up a tower is far.
                let off = height.map_or_else(|| l.at.xy().distance(centre), |z| l.at.distance(centre.extend(z)));
                (off - l.radius - if lit { KEPT } else { 0.0 }, l)
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let most = self.slots.len();
        near.truncate(most);
        let mut wanted = vec![false; most];
        let mut rest = Vec::new();
        // Those already lit keep their slots, then the new take free ones.
        for (off, lamp) in near {
            let same = (0..most)
                .filter(|&i| !wanted[i])
                .filter_map(|i| Some((i, self.slots[i].lamp?.at.distance(lamp.at))))
                .filter(|&(_, d)| d < SAME)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            match same {
                Some((i, _)) => (self.slots[i].lamp, self.slots[i].off, wanted[i]) = (Some(lamp), off, true),
                None => rest.push((off, lamp)),
            }
        }
        for (off, lamp) in rest {
            if let Some(i) = (0..most).find(|&i| !wanted[i] && self.slots[i].lamp.is_none()) {
                let slot = &mut self.slots[i];
                (slot.lamp, slot.off, slot.reach, slot.waited, wanted[i]) = (Some(lamp), off, 0.0, 0, true);
            }
        }
        for (slot, _) in self.slots.iter_mut().zip(&wanted).filter(|(_, wanted)| !**wanted) {
            slot.off = f32::INFINITY;
            slot.strength = (slot.strength - step).max(0.0);
            if slot.strength == 0.0 {
                slot.lamp = None;
            }
        }
        let all = self.map_len() * (1 + glazed as usize);
        if std::mem::replace(&mut self.size, all) != all {
            self.slots.iter_mut().for_each(|s| s.reach = 0.0);
        }
        // Those that want their map traced, or figures laid over it or taken off it.
        let mut due = Vec::new();
        for (i, slot) in self.slots.iter_mut().enumerate() {
            let Some(lamp) = slot.lamp else { continue };
            let traced = slot.stale
                || slot.reach == 0.0
                || slot.from.distance(lamp.at) > MOVED
                || lamp.radius > slot.reach
                || lamp.radius < slot.reach * 0.5;
            // Some room to grow, so that a flickering lamp is not traced every frame.
            let (from, reach) =
                if traced { (lamp.at, (lamp.radius * 1.25).clamp(4.0, FARTHEST)) } else { (slot.from, slot.reach) };
            let shaded = !figures.is_empty() && (from.clamp(figures.lo(), figures.hi()) - from).length() < reach;
            if traced || shaded || slot.shaded {
                due.push((i, traced.then_some((from, reach)), shaded));
            } else {
                slot.waited = 0;
            }
        }
        // Those with no map first, then the longest waiting, so that none is left out for good, then the nearest.
        let slots = &self.slots;
        let turn = |i: usize| (slots[i].reach > 0.0, std::cmp::Reverse(slots[i].waited));
        due.sort_by(|a, b| turn(a.0).cmp(&turn(b.0)).then(slots[a.0].off.total_cmp(&slots[b.0].off)));
        let mut picked = Vec::new();
        for (n, (i, traced, shaded)) in due.into_iter().enumerate() {
            let slot = &mut self.slots[i];
            if n >= A_FRAME {
                slot.waited += 1;
                continue;
            }
            slot.waited = 0;
            if let Some((from, reach)) = traced {
                (slot.from, slot.reach, slot.stale) = (from, reach, false);
            }
            (slot.shaded, slot.fresh) = (shaded, true);
            picked.push((i, traced.is_some(), shaded));
        }
        // A lamp comes up only once it has a map.
        for (slot, wanted) in self.slots.iter_mut().zip(wanted) {
            if slot.reach == 0.0 {
                slot.strength = 0.0;
            } else if wanted {
                slot.strength = (slot.strength + step).min(1.0);
            }
        }
        picked
    }

    /// Casts the maps of those that `pick` has just given.
    pub fn trace(
        &mut self,
        due: &[(usize, bool, bool)],
        // `None` for the glass keeps the maps without rows for it.
        (solid, paper, glass): (&[&Bvh], &[&Bvh], Option<&[&Bvh]>),
        figures: &Bvh,
    ) {
        let (size, all, flat) = (self.map_len(), self.size, self.height.is_none());
        for &(i, anew, shaded) in due {
            let slot = &mut self.slots[i];
            let (from, reach) = (slot.from, slot.reach);
            if anew {
                slot.bare.clear();
                slot.bare.resize(all, 255);
                for (trees, past, channel) in [(solid, 0.4, 0), (paper, 0.05, 2), (glass.unwrap_or(&[]), 0.05, PANES)] {
                    let trees: Vec<(&Bvh, f32)> = trees
                        .iter()
                        .filter(|t| (from.clamp(t.lo(), t.hi()) - from).length() < reach)
                        .map(|&t| (t, past))
                        .collect();
                    let (map, panes) = slot.bare.split_at_mut(size);
                    let map = if channel == PANES { panes } else { map };
                    cast(map, flat, from, reach, reach, &trees, channel);
                }
            }
            slot.shown.clone_from(&slot.bare);
            if shaded {
                cast(&mut slot.shown[..size], flat, from, reach, reach, &[(figures, CARRIED)], 0);
            }
        }
    }

    /// The texels of one map, without its panes.
    fn map_len(&self) -> usize {
        MAP * if self.fine { FINER * FINER } else { 1 }
    }

    /// `pick` and `trace` in one.
    #[cfg(test)]
    fn update(
        &mut self,
        lamps: &[Lamp],
        trees: (&[&Bvh], &[&Bvh], Option<&[&Bvh]>),
        figures: &Bvh,
        centre: Vec2,
        time: f32,
    ) {
        let due = self.pick(lamps, trees.2.is_some(), figures, centre, time);
        self.trace(&due, trees, figures);
    }

    /// Those that give light.
    pub fn lit(&self) -> Vec<Lit<'_>> {
        self.slots
            .iter()
            .filter(|s| s.strength > 0.0 && s.reach > 0.0)
            .filter_map(|s| {
                let lamp = s.lamp?;
                let color = lamp.color * s.strength;
                Some(Lit { at: s.from, radius: lamp.radius.min(s.reach), color, map: &s.shown, reach: s.reach })
            })
            .collect()
    }

    /// The lamps' maps: the place of each below the lantern's, where it was traced from and its reach.
    pub fn stand(&self) -> impl Iterator<Item = (usize, Vec3, f32)> {
        let slots = self.slots.iter().enumerate().filter(|(_, s)| s.lamp.is_some() && s.reach > 0.0);
        slots.map(|(i, s)| (i + 1, s.from, s.reach))
    }

    /// For the shaders, by slot: where and how far, then colour and the map's reach.
    pub fn uniforms(&self) -> Vec<[f32; 4]> {
        let mut out = vec![[0.0; 4]; 2 * self.slots.len()];
        for (i, slot) in self.slots.iter().enumerate() {
            let Some(lamp) = slot.lamp.filter(|_| slot.strength > 0.0 && slot.reach > 0.0) else { continue };
            out[2 * i] = slot.from.extend(lamp.radius.min(slot.reach)).to_array();
            out[2 * i + 1] = (lamp.color * slot.strength).extend(slot.reach).to_array();
        }
        out
    }

    /// The maps that have changed since last asked, each with its slot.
    pub fn changed(&mut self) -> impl Iterator<Item = (usize, &[u8])> {
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(|(i, s)| std::mem::take(&mut s.fresh).then_some((i, s.shown.as_slice())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Batch, Material};
    use crate::trace::solids;
    use glam::{vec2, vec3};

    fn block(centre: Vec3, half: f32) -> Bvh {
        let mut b = Batch::default();
        b.block(centre, Vec3::splat(half), 0.3, Vec3::ONE, Material::Wood);
        Bvh::new(solids(&b))
    }

    fn lamp(x: f32) -> Lamp {
        Lamp { at: vec3(x, 0.0, 2.0), radius: 10.0, color: Vec3::ONE }
    }

    #[test]
    fn a_figure_laid_over_a_lamps_map_is_one_traced_with_it() {
        let (wall, figure) = (block(vec3(4.0, 1.0, 1.0), 1.0), block(vec3(2.0, 0.5, 1.5), 0.4));
        let mut lamps = Lamps::default();
        lamps.update(&[lamp(0.0)], (&[&wall], &[], None), &figure, Vec2::ZERO, 0.0);
        let mut both = vec![255; lamps.slots[0].bare.len()];
        cast(&mut both, true, lamp(0.0).at, 12.5, 12.5, &[(&wall, 0.4), (&figure, CARRIED)], 0);
        assert!(lamps.slots[0].shown == both && lamps.slots[0].bare != both);
        assert_eq!(lamps.changed().count(), 1);
        // The figure gone, the scenery alone is left; and nothing is traced or sent while nothing moves.
        lamps.update(&[lamp(0.0)], (&[&wall], &[], None), &Bvh::new(Vec::new()), Vec2::ZERO, 0.1);
        assert!(lamps.slots[0].shown == lamps.slots[0].bare);
        assert_eq!(lamps.changed().count(), 1);
        lamps.update(&[lamp(0.0)], (&[&wall], &[], None), &Bvh::new(Vec::new()), Vec2::ZERO, 0.2);
        assert_eq!(lamps.changed().count(), 0);
    }

    #[test]
    fn many_moving_lamps_take_turns_and_none_is_left_out() {
        let none = Bvh::new(Vec::new());
        let mut lamps = Lamps::default();
        lamps.hold(20);
        let mut since = [0; 20];
        for frame in 0..40 {
            // Also right after a cut.
            if frame == 20 {
                lamps.forget();
            }
            let all: Vec<Lamp> = (0..20).map(|i| lamp(i as f32 * 4.0 + frame as f32 * 0.1)).collect();
            lamps.update(&all, (&[], &[], None), &none, Vec2::ZERO, frame as f32 / 60.0);
            let done: Vec<usize> = lamps.changed().map(|(slot, _)| slot).collect();
            assert_eq!(done.len(), A_FRAME, "frame {frame}");
            since.iter_mut().for_each(|n| *n += 1);
            done.iter().for_each(|&slot| since[slot] = 0);
            assert!(since.iter().all(|&n| n < 4), "frame {frame}: {since:?}");
            // The first frame lights the nearest, and no lamp lights before it has a map.
            assert!(frame != 0 || lamps.lit().iter().all(|l| l.at.x < 24.0) && lamps.lit().len() == A_FRAME);
        }
        assert_eq!(lamps.lit().len(), 20);
    }

    #[test]
    fn a_grid_lists_every_lamp_that_reaches_a_place() {
        let mut rng = crate::rand::Rng::new(5);
        for (lamps, spread, turn) in [(6, 10.0, 0.0), (6, 3000.0, 0.7), (60, 80.0, -2.0), (1, 1e30, 1.0)] {
            let mut all = Vec::new();
            for _ in 0..lamps {
                let at = vec3(rng.range(-spread, spread), rng.range(-spread, spread), rng.range(0.0, 8.0));
                all.extend([at.extend(rng.range(0.5, FARTHEST)).to_array(), [1.0; 4]]);
            }
            let (words, tiles) = table(&all, Some(turn));
            assert!(words.len() <= 2 * STARTS + lamps * (8 + 2 * ENTRIES), "{}", words.len());
            // As `listed` in the shaders finds them.
            let listed = |g: usize, p: Vec2| {
                let [x, y, tile, across] = tiles[g];
                let at = (p / tile).floor() - vec2(x, y);
                if at.min_element() < 0.0 || at.max_element() >= across {
                    return &words[..0];
                }
                let i = g * STARTS + (at.y * across + at.x) as usize;
                &words[words[i] as usize..words[i + 1] as usize]
            };
            let slant = Vec2::from_angle(turn).rotate(Vec2::splat(-0.612)) / 0.5;
            let view = slant.extend(1.0).normalize();
            for n in 0..2000 {
                let [x, y, z, r] = all[n % lamps * 2];
                let off = vec3(rng.range(-r, r), rng.range(-r, r), rng.range(-r, r));
                let p = vec3(x, y, z) + off;
                for (i, lamp) in all.chunks(2).enumerate() {
                    let at = Vec3::from_slice(&lamp[0][..3]);
                    let near = at.distance(p) < lamp[0][3];
                    assert!(!near || listed(0, p.truncate()).contains(&(i as u32)), "ground {i} {p}");
                    let along = (at - p).dot(view).max(0.0);
                    let glows = at.distance(p + view * along) < lamp[0][3] * 0.45;
                    assert!(!glows || listed(1, p.truncate() - slant * p.z).contains(&(i as u32)), "air {i} {p}");
                }
            }
        }
    }

    #[test]
    fn the_nearest_are_lit_and_those_that_give_way_fade() {
        let none = Bvh::new(Vec::new());
        let mut lamps = Lamps::default();
        let all: Vec<Lamp> = (0..8).map(|i| lamp(i as f32 * 4.0)).collect();
        lamps.update(&all, (&[], &[], None), &none, vec2(0.0, 0.0), 0.0);
        assert_eq!(lamps.lit().len(), MOST);
        assert!(lamps.lit().iter().all(|l| l.at.x <= 20.0 && l.color == Vec3::ONE));
        lamps.update(&all, (&[], &[], None), &none, vec2(28.0, 0.0), 0.1);
        assert!(lamps.lit().iter().any(|l| l.color.x < 1.0));
        for i in 2..20 {
            lamps.update(&all, (&[], &[], None), &none, vec2(28.0, 0.0), i as f32 * 0.1);
        }
        assert!(lamps.lit().iter().all(|l| l.at.x >= 8.0 && l.color == Vec3::ONE));
        let odd = Lamp { radius: f32::NAN, ..lamp(0.0) };
        assert_eq!((held(&odd), held(&Lamp { radius: 99.0, ..lamp(0.0) }).map(|l| l.radius)), (None, Some(FARTHEST)));
    }
}
