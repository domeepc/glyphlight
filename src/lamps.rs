//! Lamps besides the lantern: the few that matter most to the view, each with a distance map of its own like the
//! lantern's. A still lamp's scenery is traced once; figures near it are laid over that each frame.
use super::renderer::Lamp;
use super::trace::{Bvh, FINER, MAP, PANES, cast};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// Lamps that are obeyed at once.
pub const MOST: usize = 6;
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
}

#[derive(Default)]
pub struct Lamps {
    /// The height the view is at, with `Look::heights`; `None` for the flat ground at 0.
    pub(super) height: Option<f32>,
    /// `Look::shadows`: the maps, and the lantern's, are `FINER`.
    pub(super) fine: bool,
    /// The GPU casts the maps: only say which want it.
    pub(super) gpu: bool,
    slots: [Slot; MOST],
    time: Option<f32>,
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
    /// The next `update` fades nothing.
    pub fn forget(&mut self) {
        self.time = None;
    }

    /// Has the maps that what stands in a box can shade traced anew.
    pub fn stale(&mut self, lo: Vec3, hi: Vec3) {
        for slot in &mut self.slots {
            slot.stale |= (slot.from.clamp(lo, hi) - slot.from).length() < slot.reach;
        }
    }

    /// Picks the lamps that matter most round `centre` and brings their maps up to now.
    pub fn update(
        &mut self,
        lamps: &[Lamp],
        // `None` for the glass keeps the maps without rows for it.
        (solid, paper, glass): (&[&Bvh], &[&Bvh], Option<&[&Bvh]>),
        figures: &Bvh,
        centre: Vec2,
        time: f32,
    ) {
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
        near.truncate(MOST);
        let mut wanted = [false; MOST];
        let mut rest = Vec::new();
        // Those already lit keep their slots, then the new take free ones.
        for (_, lamp) in near {
            let same = (0..MOST)
                .filter(|&i| !wanted[i])
                .filter_map(|i| Some((i, self.slots[i].lamp?.at.distance(lamp.at))))
                .filter(|&(_, d)| d < SAME)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            match same {
                Some((i, _)) => (self.slots[i].lamp, wanted[i]) = (Some(lamp), true),
                None => rest.push(lamp),
            }
        }
        for lamp in rest {
            if let Some(i) = (0..MOST).find(|&i| !wanted[i] && self.slots[i].lamp.is_none()) {
                (self.slots[i].lamp, self.slots[i].reach, wanted[i]) = (Some(lamp), 0.0, true);
            }
        }
        for (slot, wanted) in self.slots.iter_mut().zip(wanted) {
            slot.strength = (slot.strength + if wanted { step } else { -step }).clamp(0.0, 1.0);
            let Some(lamp) = slot.lamp else { continue };
            if !wanted && slot.strength == 0.0 {
                slot.lamp = None;
                continue;
            }
            let size = MAP * if self.fine { FINER * FINER } else { 1 };
            let traced = slot.stale
                || slot.bare.len() != size * (1 + glass.is_some() as usize)
                || slot.reach == 0.0
                || slot.from.distance(lamp.at) > MOVED
                || lamp.radius > slot.reach
                || lamp.radius < slot.reach * 0.5;
            if traced {
                // Some room to grow, so that a flickering lamp is not traced every frame.
                (slot.from, slot.reach, slot.stale) = (lamp.at, (lamp.radius * 1.25).clamp(4.0, FARTHEST), false);
                slot.bare.clear();
                slot.bare.resize(size * (1 + glass.is_some() as usize), 255);
                for (trees, past, channel) in [(solid, 0.4, 0), (paper, 0.05, 2), (glass.unwrap_or(&[]), 0.05, PANES)] {
                    let trees: Vec<(&Bvh, f32)> = trees
                        .iter()
                        .filter(|t| (slot.from.clamp(t.lo(), t.hi()) - slot.from).length() < slot.reach)
                        .map(|&t| (t, past))
                        .collect();
                    let (map, panes) = slot.bare.split_at_mut(size);
                    let map = if channel == PANES { panes } else { map };
                    if !self.gpu {
                        cast(map, height.is_none(), slot.from, slot.reach, slot.reach, &trees, channel);
                    }
                }
            }
            let shaded =
                !figures.is_empty() && (slot.from.clamp(figures.lo(), figures.hi()) - slot.from).length() < slot.reach;
            if traced || shaded || slot.shaded {
                if !self.gpu {
                    slot.shown.clone_from(&slot.bare);
                }
                if shaded && !self.gpu {
                    cast(
                        &mut slot.shown[..size],
                        height.is_none(),
                        slot.from,
                        slot.reach,
                        slot.reach,
                        &[(figures, CARRIED)],
                        0,
                    );
                }
                (slot.shaded, slot.fresh) = (shaded, true);
            }
        }
    }

    /// Those that give light.
    pub fn lit(&self) -> Vec<Lit<'_>> {
        self.slots
            .iter()
            .filter(|s| s.strength > 0.0 && s.reach > 0.0)
            .filter_map(|s| {
                let lamp = s.lamp?;
                let color = lamp.color * s.strength;
                Some(Lit { at: s.from, radius: lamp.radius, color, map: &s.shown, reach: s.reach })
            })
            .collect()
    }

    /// The lamps' maps: the place of each below the lantern's, where it was traced from and its reach.
    pub fn stand(&self) -> impl Iterator<Item = (usize, Vec3, f32)> {
        let slots = self.slots.iter().enumerate().filter(|(_, s)| s.lamp.is_some() && s.reach > 0.0);
        slots.map(|(i, s)| (i + 1, s.from, s.reach))
    }

    /// For the shaders, by slot: where and how far, then colour and the map's reach. And how many slots to look at.
    pub fn uniforms(&self) -> ([[f32; 4]; 2 * MOST], usize) {
        let mut out = [[0.0; 4]; 2 * MOST];
        let mut used = 0;
        for (i, slot) in self.slots.iter().enumerate() {
            let Some(lamp) = slot.lamp.filter(|_| slot.strength > 0.0 && slot.reach > 0.0) else { continue };
            out[2 * i] = slot.from.extend(lamp.radius).to_array();
            out[2 * i + 1] = (lamp.color * slot.strength).extend(slot.reach).to_array();
            used = i + 1;
        }
        (out, used)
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
