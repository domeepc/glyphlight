//! Geometry the renderer understands: shaded solids plus free-standing glyphs.
use super::{hair::Grown, rand::noise, trace};
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};
use std::ops::Range;
use std::sync::{Arc, LazyLock};

/// Height of all open water.
pub const WATER_LEVEL: f32 = -0.2;

/// Picks the row of characters a surface is drawn with. Rows live in `renderer::RAMPS`.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material {
    Stone,
    Wood,
    Water,
    Ground,
    Cloth,
    Flesh,
    /// Ignores all lighting, and has a halo round it.
    Glow,
    /// Pale of itself as `Glow` is, with no halo.
    Bone,
    /// Lets lamp light through, dimly, and glows on its far side by what is behind it.
    Paper,
    /// Seen through, and lets every light through in its own colour, darker where that is dark.
    Glass,
    /// Mirrors the lantern and the lamps in its own colour: blades, armour, buckles.
    Metal,
    /// Hard and slippery to look at: it mirrors them white, and the sky a little.
    Ice,
}

/// Added to `Vertex::material` of what a batch marks `fine`.
pub const FINE: f32 = 16.0;

/// What `Batch::sprig` packs into `Glyph::ch` is counted in these, above every face's characters.
pub const SPRIG: f32 = 1024.0;

/// Steps of what `Batch::puff` packs: its opacity, and above it how thick it is.
pub(crate) const PARTS: f32 = 63.0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
    pub material: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Glyph {
    /// World position, or window pixels (y up) when drawn as UI.
    pub pos: Vec3,
    pub color: Vec3,
    pub ch: f32,
    /// Height in world units, or in pixels when drawn as UI.
    pub size: f32,
    pub angle: f32,
    /// How far wind bends it, in radians. Negative marks a glyph that gives off its own light; -2 or less
    /// one that is also never cut away by `Scene::cut_away`.
    pub sway: f32,
}

/// Up to four joints a vertex follows, and how much it follows each, adding to 1.
pub type Weights = ([u32; 4], [f32; 4]);

/// A shape that bends with joints and is kept: once on the graphics card, however many `Batch::instance`s of it are
/// drawn. It leaves the card with its last `Arc`.
#[derive(Default)]
pub struct Model {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    pub(crate) weights: Vec<Weights>,
    /// How many joints an instance must bring.
    pub(crate) joints: usize,
    /// Its triangles that stop light, and whether each glows.
    pub(crate) casts: Vec<([u32; 3], bool)>,
}

impl Model {
    /// Takes the solids of `batch`, with a `Weights` for each vertex. Loose characters are not taken. An error is what
    /// does not fit together.
    pub fn new(batch: &Batch, weights: Vec<Weights>) -> Result<Arc<Self>, &'static str> {
        if weights.len() != batch.vertices.len() {
            return Err("a model needs weights for each vertex, and no more");
        }
        let there = |i: &u32| (*i as usize) < batch.vertices.len();
        if !batch.indices.len().is_multiple_of(3) || !batch.indices.iter().all(there) {
            return Err("a model's indices must be whole triangles of its vertices");
        }
        let used = weights.iter().flat_map(|(at, much)| at.iter().zip(much)).filter(|(_, w)| **w > 0.0);
        let joints = used.map(|(at, _)| *at as usize + 1).max().unwrap_or(0);
        let (vertices, indices) = (batch.vertices.clone(), batch.indices.clone());
        Ok(Arc::new(Self { vertices, indices, weights, joints, casts: trace::casting(batch) }))
    }
}

/// How `joints` together move a vertex that follows them so.
pub(crate) fn blended(joints: &[Affine3A], at: impl IntoIterator<Item = (usize, f32)>) -> Affine3A {
    let mut sum = Affine3A::ZERO;
    for (j, w) in at {
        if w > 0.0 {
            sum.matrix3 += joints[j].matrix3 * w;
            sum.translation += joints[j].translation * w;
        }
    }
    sum
}

/// One of a model, as its joints now are.
#[derive(Clone)]
pub struct Instance {
    pub(crate) model: Arc<Model>,
    pub(crate) joints: Vec<Affine3A>,
    /// `Batch::fine`.
    pub(crate) fine: bool,
    /// `Batch::figure`.
    pub(crate) stands: Option<Vec3>,
}

#[derive(Default)]
pub struct Batch {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub glyphs: Vec<Glyph>,
    /// Characters lying on water, see `water_tile`. Only the static world has any.
    pub water: Vec<Glyph>,
    /// Characters seen through, see `puff`. Only `Layers::actors` and `still` have any.
    pub soft: Vec<Glyph>,
    /// While set, the solids added are written with the small letters of figures, so that a small or telling thing
    /// can be told by its shape. It only matters in the static world: the other layers are written so already.
    pub fine: bool,
    /// Runs of `indices` that throw no shadow, in order: fur, which lies on something that throws one already.
    pub shadowless: Vec<Range<usize>>,
    /// Runs of `indices` that are hair, in order: a head of it throws more shadow than its body, so when the figures are
    /// too many for all to throw one, these are left out before anything else.
    pub hair: Vec<Range<usize>>,
    /// See `instance`. The static world and `Layers::ui` have none.
    pub instances: Vec<Instance>,
    /// See `Coat::grow_instanced`. The static world and `Layers::ui` have none.
    pub coats: Vec<Grown>,
    /// See `figure`: where each stands, and its run of `indices`, in order.
    pub(crate) figures: Vec<(Vec3, Range<usize>)>,
    /// Where the one that is being added stands.
    pub(crate) stands: Option<Vec3>,
}

/// What the caller rebuilds every frame.
#[derive(Default)]
pub struct Layers {
    /// Sampled from the player.
    pub actors: Batch,
    /// Sampled from the world, so that what stays put does not crawl while the player walks.
    pub still: Batch,
    /// Shown large: solids only, drawn as characters picked by their shape, over everything but the UI.
    pub close: Batch,
    pub ui: Batch,
}

impl Layers {
    pub fn clear(&mut self) {
        for batch in [&mut self.actors, &mut self.still, &mut self.close, &mut self.ui] {
            batch.clear();
        }
    }
}

impl Glyph {
    /// The ball of smoke that one made by `Batch::puff` is, if it takes any light.
    pub(crate) fn smoke(&self) -> Option<(Vec3, f32, f32)> {
        let thick = (self.ch / SPRIG / (PARTS + 1.0)).floor() / PARTS;
        (thick > 0.0 && self.size > 0.0 && self.pos.is_finite()).then(|| {
            let shown = (self.ch / SPRIG).floor() % (PARTS + 1.0) / PARTS;
            (self.pos, (self.size * 0.8).min(2.0), thick * shown.sqrt())
        })
    }
}

/// The sine and cosine of each corner of a round of `sides`, first and last the same place.
fn round<const N: usize>(sides: usize) -> [(f32, f32); N] {
    std::array::from_fn(|s| (s as f32 / sides as f32 * TAU).sin_cos())
}

impl Batch {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
        self.glyphs.clear();
        self.water.clear();
        self.soft.clear();
        self.fine = false;
        self.shadowless.clear();
        self.hair.clear();
        self.instances.clear();
        self.coats.clear();
        self.figures.clear();
        self.stands = None;
    }

    /// All that `make` adds is one figure standing at `at`, which has characters of its own that go along with it, so
    /// that they do not flicker as it moves: its body, hair, coat and what it holds. `Rig::draw` does this by itself for
    /// the body alone. One within another is part of it. Only `Layers::actors` heeds it.
    pub fn figure<R>(&mut self, at: Vec3, make: impl FnOnce(&mut Self) -> R) -> R {
        if self.stands.is_some() {
            return make(self);
        }
        self.stand(Some(at));
        let made = make(self);
        self.stand(None);
        made
    }

    /// Begins a figure, or with `None` ends it.
    pub(crate) fn stand(&mut self, at: Option<Vec3>) {
        let here = self.indices.len();
        if let (Some(_), Some((_, run))) = (self.stands, self.figures.last_mut()) {
            run.end = here;
        }
        self.stands = at.filter(|at| at.is_finite());
        self.figures.extend(self.stands.map(|at| (at, here..here)));
    }

    /// Draws `model` bent on the graphics card, each of its joints moved by one of `joints` from where it was modelled
    /// to where it is in the world. It throws shadows and glows as solids do, but nothing here can be read of it: a
    /// `Coat` grows only on solids. Panics with fewer joints than the model follows.
    pub fn instance(&mut self, model: &Arc<Model>, joints: Vec<Affine3A>) {
        assert!(joints.len() >= model.joints, "fewer joints than the model follows");
        if !model.indices.is_empty() {
            self.instances.push(Instance { model: model.clone(), joints, fine: self.fine, stands: self.stands });
        }
    }

    /// Adds what was built before, for things too many to model again every frame.
    pub fn append(&mut self, other: &Batch) {
        let (base, first) = (self.vertices.len() as u32, self.indices.len());
        let after = |r: &Range<usize>| r.start + first..r.end + first;
        self.shadowless.extend(other.shadowless.iter().map(after));
        self.hair.extend(other.hair.iter().map(after));
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|i| base + i));
        self.glyphs.extend_from_slice(&other.glyphs);
        self.water.extend_from_slice(&other.water);
        self.soft.extend_from_slice(&other.soft);
        let (instances, coats) = (self.instances.len(), self.coats.len());
        self.instances.extend_from_slice(&other.instances);
        self.coats.extend_from_slice(&other.coats);
        if self.stands.is_some() {
            self.instances[instances..].iter_mut().for_each(|one| one.stands = self.stands);
            self.coats[coats..].iter_mut().for_each(|one| one.stands = self.stands);
        } else {
            self.figures.extend(other.figures.iter().map(|(at, r)| (*at, after(r))));
        }
    }

    /// `append`, with all but water and coats moved by `at` from where it was modelled: a thing made once, put down
    /// anywhere or into a hand (`Rig::bone_at`). Many of one kind are cheaper as `instance`s.
    pub fn put(&mut self, other: &Batch, at: Affine3A) {
        let (vertices, glyphs, soft) = (self.vertices.len(), self.glyphs.len(), self.soft.len());
        let (figures, instances) = (self.figures.len(), self.instances.len());
        self.append(other);
        let normals = at.matrix3.inverse().transpose();
        for v in &mut self.vertices[vertices..] {
            v.pos = at.transform_point3(v.pos);
            v.normal = (normals * v.normal).normalize_or(Vec3::Z);
        }
        for g in self.glyphs[glyphs..].iter_mut().chain(&mut self.soft[soft..]) {
            g.pos = at.transform_point3(g.pos);
        }
        for (stands, _) in &mut self.figures[figures..] {
            *stands = at.transform_point3(*stands);
        }
        for one in &mut self.instances[instances..] {
            one.joints.iter_mut().for_each(|joint| *joint = at * *joint);
            if self.stands.is_none() {
                one.stands = one.stands.map(|stands| at.transform_point3(stands));
            }
        }
    }

    /// A character floating at `pos`, which `glyph.vert` tilts with the waves. `moon` is how far it lies
    /// from where the moon's image is seen, `run` the speed it drifts towards `flow` (radians), `shine`
    /// how brightly it mirrors. It packs these into a `Glyph`: moon and shine in `color`, the flow in
    /// `angle`, and -2 - `run` in `sway`.
    #[allow(clippy::too_many_arguments)]
    pub fn water_tile(&mut self, pos: Vec3, ch: u8, size: f32, moon: Vec2, run: f32, flow: f32, shine: f32) {
        let color = moon.extend(shine);
        self.water.push(Glyph { pos, color, ch: ch as f32, size, angle: flow, sway: -2.0 - run });
    }

    pub fn glyph(&mut self, pos: Vec3, ch: u8, size: f32, angle: f32, sway: f32, color: Vec3) {
        self.glyphs.push(Glyph { pos, color, ch: ch as f32, size, angle, sway });
    }

    /// `glyph` for a part of a plant that hangs together: `up` is how high `pos` is over the root, 0 to 63, so that
    /// with `Look::plants` all of it bends as one, and a `leaf` flutters besides. It packs both into `ch`, as
    /// `glyph.vert` unpacks them.
    #[allow(clippy::too_many_arguments)]
    pub fn sprig(&mut self, pos: Vec3, ch: u8, size: f32, angle: f32, sway: f32, color: Vec3, up: f32, leaf: bool) {
        self.glyph(pos, ch, size, angle, sway, color);
        let above = 2 * (up.clamp(0.0, 63.0) * 16.0) as u32 + leaf as u32;
        self.glyphs.last_mut().unwrap().ch += SPRIG * above as f32;
    }

    /// A character of smoke or fire with its middle at `pos`, laid softly over what is behind it: `opacity` from 0 to 1.
    /// With `thick` it is lit, and takes that share, 0 to 1, of the light through its middle under `Look::shadows`; with
    /// none it shines by itself and has a halo. It packs both into `ch`, as `glyph.vert` unpacks them.
    #[allow(clippy::too_many_arguments)]
    pub fn puff(&mut self, pos: Vec3, ch: u8, size: f32, angle: f32, color: Vec3, opacity: f32, thick: Option<f32>) {
        let share = |v: f32| (v.clamp(0.0, 1.0) * PARTS + 0.5) as u32;
        let packed = share(opacity) + (PARTS as u32 + 1) * share(thick.unwrap_or(0.0));
        let sway = if thick.is_some() { 0.0 } else { -2.0 };
        self.soft.push(Glyph { pos, color, ch: ch as f32 + SPRIG * packed as f32, size, angle, sway });
    }

    pub(crate) fn vertex(&mut self, pos: Vec3, normal: Vec3, color: Vec3, material: Material) {
        self.vertices.push(Vertex {
            pos,
            normal,
            color,
            material: material as u8 as f32 + if self.fine { FINE } else { 0.0 },
        });
    }

    /// Joins `rows` x `cols` vertices, pushed row by row starting at `base`, into quads.
    pub(crate) fn stitch(&mut self, base: usize, rows: usize, cols: usize) {
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let a = (base + r * cols + c) as u32;
                let b = a + cols as u32;
                self.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
    }

    /// A closed tube through `path` points of (centre, radius): trunks, limbs, coats, posts.
    pub fn tube(&mut self, path: &[(Vec3, f32)], color: Vec3, material: Material) {
        const SIDES: usize = 9;
        static ROUND: LazyLock<[(f32, f32); SIDES + 1]> = LazyLock::new(|| round(SIDES));
        let turns = &*ROUND;
        let base = self.vertices.len();
        let last = path.len() - 1;
        let first_dir = (path[1].0 - path[0].0).normalize();
        let mut u = first_dir.any_orthonormal_vector();
        let mut ring = |centre: Vec3, radius: f32, dir: Vec3, cap: Option<Vec3>| {
            // A path may bend to lie along `u`, which then has to be picked afresh.
            u = (u - dir * u.dot(dir)).try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
            let v = dir.cross(u);
            for (sin, cos) in turns {
                let out = u * cos + v * sin;
                self.vertex(centre + out * radius, cap.unwrap_or(out), color, material);
            }
        };
        ring(path[0].0, 0.0, first_dir, Some(-first_dir));
        let mut dir = first_dir;
        for (i, &(centre, radius)) in path.iter().enumerate() {
            dir = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize();
            ring(centre, radius, dir, None);
        }
        ring(path[last].0, 0.0, dir, Some(dir));
        self.stitch(base, path.len() + 2, SIDES + 1);
    }

    /// An ellipsoid. `rough` displaces its surface, turning a ball into a boulder.
    pub fn blob(&mut self, centre: Vec3, radii: Vec3, rough: f32, color: Vec3, material: Material) {
        const RINGS: usize = 9;
        const SIDES: usize = 14;
        static ROUND: LazyLock<[(f32, f32); SIDES + 1]> = LazyLock::new(|| round(SIDES));
        let turns = &*ROUND;
        let base = self.vertices.len();
        for r in 0..=RINGS {
            let (ring, z) = (r as f32 / RINGS as f32 * PI).sin_cos();
            for s in 0..=SIDES {
                let (sin, cos) = turns[s % SIDES];
                let dir = vec3(ring * cos, ring * sin, z);
                // Most are smooth, and noise is what costs.
                let bump = if rough == 0.0 {
                    0.0
                } else {
                    noise(vec2(dir.x + centre.x, dir.y + centre.y) * 1.7 + dir.z * 1.3) - 0.5
                };
                let pos = centre + dir * radii * (1.0 + bump * rough);
                self.vertex(pos, (dir / radii + dir * bump * rough).normalize(), color, material);
            }
        }
        self.stitch(base, RINGS + 1, SIDES + 1);
    }

    /// A box turned by `yaw` radians around the vertical.
    pub fn block(&mut self, centre: Vec3, half: Vec3, yaw: f32, color: Vec3, material: Material) {
        let turn = |v: Vec3| Vec2::from_angle(yaw).rotate(v.truncate()).extend(v.z);
        for axis in 0..3 {
            for sign in [-1.0, 1.0] {
                let base = self.vertices.len();
                let mut n = Vec3::ZERO;
                n[axis] = sign;
                for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let mut corner = n;
                    corner[(axis + 1) % 3] = a;
                    corner[(axis + 2) % 3] = b;
                    self.vertex(centre + turn(corner * half), turn(n), color, material);
                }
                self.stitch(base, 2, 2);
            }
        }
    }

    /// A square sheet of `cells`² quads from `min`; `surface` gives each point's height and colour.
    pub fn sheet(
        &mut self,
        min: Vec2,
        size: f32,
        cells: usize,
        material: Material,
        surface: impl Fn(Vec2) -> (f32, Vec3),
    ) {
        let base = self.vertices.len();
        for y in 0..=cells {
            for x in 0..=cells {
                let p = min + vec2(x as f32, y as f32) * (size / cells as f32);
                let (z, color) = surface(p);
                self.vertex(p.extend(z), Vec3::Z, color, material);
            }
        }
        self.stitch(base, cells + 1, cells + 1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_figure_holds_all_that_is_added_while_it_stands_and_keeps_it_where_it_is_put() {
        let mut one = Batch::default();
        let cube = |b: &mut Batch| b.block(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ONE, Material::Wood);
        one.figure(Vec3::X, |b| {
            cube(b);
            // Within another it is part of that.
            b.figure(Vec3::Y, cube);
        });
        cube(&mut one);
        assert_eq!(one.figures, [(Vec3::X, 0..72)]);
        let mut both = Batch::default();
        cube(&mut both);
        both.put(&one, Affine3A::from_rotation_translation(Quat::from_rotation_z(PI / 2.0), Vec3::Z * 5.0));
        assert_eq!(both.figures.len(), 1);
        assert!(both.figures[0].0.distance(vec3(0.0, 1.0, 5.0)) < 1e-5 && both.figures[0].1 == (36..108));
        assert!(both.vertices[24..].iter().all(|v| v.pos.z >= 3.99 && (v.normal.length() - 1.0).abs() < 1e-5));
    }

    #[test]
    fn a_model_takes_only_what_fits_together() {
        let mut b = Batch::default();
        b.block(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ONE, Material::Wood);
        let two = |n: usize| vec![([4, 1, 0, 0], [0.5, 0.5, 0.0, 0.0]); n];
        let model = Model::new(&b, two(b.vertices.len())).unwrap();
        assert_eq!((model.joints, model.casts.len()), (5, 12));
        assert!(Model::new(&b, two(3)).is_err());
        b.indices[0] = 999;
        assert!(Model::new(&b, two(b.vertices.len())).is_err());
        assert!(std::panic::catch_unwind(|| Batch::default().instance(&model, vec![Affine3A::IDENTITY; 4])).is_err());
    }

    use super::*;
    use glam::Quat;

    #[test]
    fn every_shape_is_finite_and_indexes_its_own_vertices() {
        let mut b = Batch::default();
        b.tube(&[(Vec3::ZERO, 1.0), (Vec3::Z, 0.5), (vec3(0.5, 0.0, 2.0), 0.1)], Vec3::ONE, Material::Wood);
        b.blob(Vec3::ONE, Vec3::splat(2.0), 0.4, Vec3::ONE, Material::Stone);
        b.block(Vec3::ONE, Vec3::ONE, 0.7, Vec3::ONE, Material::Wood);
        b.sheet(Vec2::ZERO, 4.0, 3, Material::Ground, |_| (0.0, Vec3::ONE));
        let mut twice = Batch::default();
        twice.append(&b);
        twice.append(&b);
        assert_eq!(twice.indices[b.indices.len()] as usize, b.vertices.len() + b.indices[0] as usize);
        assert!(b.vertices.iter().all(|v| v.pos.is_finite() && v.normal.is_normalized()));
        assert!(b.indices.iter().all(|&i| (i as usize) < b.vertices.len()));
        // What is marked fine says so in its material, until the batch is cleared.
        assert!(b.vertices.iter().all(|v| v.material < FINE));
        // A puff that is thick gives its smoke back, and one that shines none.
        b.puff(Vec3::ONE, b'%', 0.5, 0.0, Vec3::ONE, 1.0, Some(0.5));
        b.puff(Vec3::ONE, b'%', 0.5, 0.0, Vec3::ONE, 1.0, None);
        let (at, _, thick) = b.soft[0].smoke().unwrap();
        assert!(at == Vec3::ONE && (thick - 0.5).abs() < 0.02 && b.soft[1].smoke().is_none());
        assert_eq!(b.soft[0].ch % SPRIG, b'%' as f32);
        b.fine = true;
        b.block(Vec3::ZERO, Vec3::ONE, 0.0, Vec3::ONE, Material::Wood);
        assert_eq!(b.vertices.last().unwrap().material, FINE + Material::Wood as u8 as f32);
        b.clear();
        assert!(!b.fine);
    }
}
