//! Skeletons and their animation: bones, clips, poses, two bone IK and skinning, on the CPU into a `Batch` or as
//! instances on the graphics card.
//!
//! A rig comes from a `.glb` file (`Rig::load`) or is built in code (`Rig::add_bone`, `Rig::add_part`). Poses are
//! local to each bone's parent, z is up, and at `Place::yaw` 0 a figure made in Blender faces -y as it did there.
use super::glb;
use super::mesh::{Batch, FINE, Model, Vertex, blended};
use glam::{Affine3A, EulerRot, Mat3, Quat, Vec3, Vec3A};
use std::f32::consts::{PI, TAU};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

/// Where a bone is in its parent: scaled, then turned, then moved.
#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub pos: Vec3,
    pub turn: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self::at(Vec3::ZERO)
    }
}

impl Transform {
    /// Moved to `pos`, neither turned nor scaled.
    pub fn at(pos: Vec3) -> Self {
        Transform { pos, turn: Quat::IDENTITY, scale: Vec3::ONE }
    }

    fn affine(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(self.scale, self.turn, self.pos)
    }
}

/// One transform for each bone of a rig, in the rig's order.
#[derive(Clone, Debug)]
pub struct Pose {
    pub bones: Vec<Transform>,
}

impl Pose {
    /// Moves this pose `weight` (0 to 1) of the way to `other`, a pose of the same rig: all of it, or only the bone
    /// `from` and what hangs on it.
    pub fn blend(&mut self, other: &Pose, weight: f32, rig: &Rig, from: Option<usize>) {
        let weight = weight.clamp(0.0, 1.0);
        // Parents come first, so one pass marks all below `from`.
        let mut masked = vec![from.is_none(); rig.bones.len()];
        for (i, (bone, to)) in self.bones.iter_mut().zip(&other.bones).enumerate() {
            masked[i] |= from == Some(i) || rig.bones[i].parent.is_some_and(|p| masked[p]);
            if masked[i] {
                bone.pos = bone.pos.lerp(to.pos, weight);
                bone.turn = bone.turn.slerp(to.turn, weight).normalize();
                bone.scale = bone.scale.lerp(to.scale, weight);
            }
        }
    }
}

/// Where a figure stands.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub pos: Vec3,
    /// Radians about the vertical. To face the ground direction `d`: `d.y.atan2(d.x) + FRAC_PI_2`.
    pub yaw: f32,
    pub scale: f32,
}

impl Default for Place {
    fn default() -> Self {
        Place { pos: Vec3::ZERO, yaw: 0.0, scale: 1.0 }
    }
}

impl Place {
    fn affine(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(Vec3::splat(self.scale), Quat::from_rotation_z(self.yaw), self.pos)
    }
}

/// How a track passes from key to key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ease {
    Step,
    Linear,
    /// A cubic spline as glTF's: three values a key, the tangent in, the value and the tangent out.
    Cubic,
}

/// What a track changes, with one value for each of its times (three if `Ease::Cubic`).
pub enum Keys {
    Pos(Vec<Vec3>),
    Turn(Vec<Quat>),
    Scale(Vec<Vec3>),
}

/// One bone's position, rotation or scale over time.
pub struct Track {
    pub bone: usize,
    /// In seconds, rising.
    pub times: Vec<f32>,
    pub keys: Keys,
    pub ease: Ease,
}

/// A named animation. Its first key is its start, so a clip that loops ends on the pose it began with.
pub struct Clip {
    pub name: String,
    pub tracks: Vec<Track>,
}

impl Clip {
    fn span(&self) -> (f32, f32) {
        let ends = self.tracks.iter().filter_map(|t| Some((*t.times.first()?, *t.times.last()?)));
        ends.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((0.0, 0.0))
    }
}

struct Bone {
    name: String,
    parent: Option<usize>,
    rest: Transform,
    joint: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Bind {
    /// All of the part goes with one bone, its vertices counted from that bone's joint.
    Rigid(usize),
    /// Each vertex follows up to four joints of one of `Rig::skins`.
    Skin(usize),
}

pub(crate) struct Part {
    pub(crate) bind: Bind,
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    /// `Batch::shadowless` of what it was made from: fur goes on throwing no shadow.
    pub(crate) shadowless: Vec<Range<usize>>,
    /// For a skin only: for each vertex the joints of the skin it follows and how much, adding to 1.
    pub(crate) weights: Vec<([u16; 4], [f32; 4])>,
}

/// A skeleton, the solids that hang on it and the clips that move it. Its figures are drawn into `Layers::actors`,
/// where all figures together throw shadows only up to 200,000 triangles.
#[derive(Default)]
pub struct Rig {
    bones: Vec<Bone>,
    pub(crate) parts: Vec<Part>,
    /// For each skin its joints: the bone, and the way from the mesh's space into the bone's at rest.
    pub(crate) skins: Vec<Vec<(usize, Affine3A)>>,
    pub clips: Vec<Clip>,
    /// How many times a second `sample` takes a new pose, so that a figure keeps its characters in between: 12 is lively
    /// and calm. 0, as a rig begins, is every frame.
    pub rate: f32,
    /// How far bones may turn, for `hold`.
    pub limits: Vec<Limit>,
    /// See `whole`; made when first drawn so.
    model: OnceLock<Whole>,
}

/// How far a bone may turn from its rest, in radians about each axis of its parent: turned about x first, then y, then z.
#[derive(Clone, Copy, Debug)]
pub struct Limit {
    pub bone: usize,
    pub low: Vec3,
    pub high: Vec3,
}

/// All parts of a rig as one model, and for each of its joints the bone it goes with and `Rig::skins`' way there.
type Whole = (Arc<Model>, Vec<(usize, Affine3A)>);

impl Rig {
    /// Reads a binary glTF file (`.glb`), as Blender exports it.
    pub fn load(bytes: &[u8]) -> Result<Rig, &'static str> {
        glb::load(bytes)
    }

    /// Adds a bone under `parent`, which must be there already, and gives its index. Panics otherwise.
    pub fn add_bone(&mut self, name: &str, parent: Option<usize>, rest: Transform) -> usize {
        assert!(parent.is_none_or(|p| p < self.bones.len()), "no such parent bone");
        self.bones.push(Bone { name: name.into(), parent, rest, joint: false });
        self.bones.len() - 1
    }

    pub(crate) fn mark_joint(&mut self, bone: usize) {
        self.bones[bone].joint = true;
    }

    /// Hangs the solids of `batch` on a bone, modelled round that bone's joint. Loose characters are not taken.
    /// Panics if there is no such bone.
    pub fn add_part(&mut self, bone: usize, batch: &Batch) {
        assert!(bone < self.bones.len(), "no such bone");
        self.model = OnceLock::new();
        let (vertices, indices) = (batch.vertices.clone(), batch.indices.clone());
        let shadowless = batch.shadowless.clone();
        self.parts.push(Part { bind: Bind::Rigid(bone), vertices, indices, shadowless, weights: Vec::new() });
    }

    pub fn bone_count(&self) -> usize {
        self.bones.len()
    }

    /// The bone of this name. A joint of a skin comes before a mesh or other object of the same name.
    pub fn bone(&self, name: &str) -> Option<usize> {
        let named = |b: &Bone| b.name == name;
        self.bones.iter().position(|b| b.joint && named(b)).or_else(|| self.bones.iter().position(named))
    }

    pub fn clip(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name == name)
    }

    /// The length of a clip in seconds; 0 if there is no such clip.
    pub fn duration(&self, clip: usize) -> f32 {
        self.clips.get(clip).map_or(0.0, |c| {
            let (first, last) = c.span();
            last - first
        })
    }

    /// The pose the rig was built in.
    pub fn rest(&self) -> Pose {
        Pose { bones: self.bones.iter().map(|b| b.rest).collect() }
    }

    /// The pose `time` seconds into a clip, going round if `looped` and held at the ends if not. What the clip does
    /// not move is at rest, as is all of it if there is no such clip.
    pub fn sample(&self, clip: usize, time: f32, looped: bool) -> Pose {
        let mut pose = self.rest();
        let Some(clip) = self.clips.get(clip) else { return pose };
        let (first, last) = clip.span();
        let long = last - first;
        // Not the last of a clip that ends, which would never be reached.
        let time = if self.rate > 0.0 && (looped || time < long) {
            (time * self.rate + 1e-3).floor() / self.rate
        } else {
            time
        };
        let time = first + if looped && long > 0.0 { time.rem_euclid(long) } else { time.clamp(0.0, long) };
        for track in &clip.tracks {
            let Some(bone) = pose.bones.get_mut(track.bone) else { continue };
            // The key at or before `time`, and how far it is to the next.
            let after = track.times.partition_point(|&t| t <= time);
            let a = after.saturating_sub(1);
            let b = after.min(track.times.len().saturating_sub(1));
            let dt = track.times.get(b).zip(track.times.get(a)).map_or(0.0, |(b, a)| b - a);
            let s =
                if dt > 0.0 && track.ease != Ease::Step { ((time - track.times[a]) / dt).clamp(0.0, 1.0) } else { 0.0 };
            let cubic = track.ease == Ease::Cubic;
            let per = if cubic { 3 } else { 1 };
            let count = match &track.keys {
                Keys::Pos(v) | Keys::Scale(v) => v.len(),
                Keys::Turn(v) => v.len(),
            };
            if track.times.is_empty() || count < track.times.len() * per {
                continue;
            }
            // The weights of value, tangent out, next value and next tangent in.
            let (s2, s3) = (s * s, s * s * s);
            let hermite = [2.0 * s3 - 3.0 * s2 + 1.0, (s3 - 2.0 * s2 + s) * dt, 3.0 * s2 - 2.0 * s3, (s3 - s2) * dt];
            let at = |key: usize| key * per + per / 2;
            let vector = |v: &[Vec3]| {
                if cubic {
                    let [p, out, q, into] = hermite;
                    v[at(a)] * p + v[at(a) + 1] * out + v[at(b)] * q + v[at(b) - 1] * into
                } else {
                    v[at(a)].lerp(v[at(b)], s)
                }
            };
            match &track.keys {
                Keys::Pos(v) => bone.pos = vector(v),
                Keys::Scale(v) => bone.scale = vector(v),
                Keys::Turn(v) => {
                    let turn = if cubic {
                        let [p, out, q, into] = hermite;
                        // q and -q are one rotation: the near one is the short way.
                        let near = if v[at(a)].dot(v[at(b)]) < 0.0 { -1.0 } else { 1.0 };
                        v[at(a)] * p + v[at(a) + 1] * out + v[at(b)] * (q * near) + v[at(b) - 1] * (into * near)
                    } else {
                        v[at(a)].slerp(v[at(b)], s)
                    };
                    bone.turn = if turn.length_squared() > 1e-12 { turn.normalize() } else { v[at(a)] };
                }
            }
        }
        pose
    }

    /// Turns back every bone of `pose` that has gone past its `limits`: after a pose was changed by hand, or by `reach`.
    pub fn hold(&self, pose: &mut Pose) {
        for limit in &self.limits {
            let (Some(own), Some(bone)) = (pose.bones.get_mut(limit.bone), self.bones.get(limit.bone)) else {
                continue;
            };
            let turn = own.turn * bone.rest.turn.inverse();
            let (z, y, x) = turn.to_euler(EulerRot::ZYX);
            let past = |angle: f32| angle - PI.copysign(angle);
            // Near a right angle about y only this sum of the other two counts, however it is shared out.
            let side = 1f32.copysign(y);
            let sum = (x - side * z + PI).rem_euclid(TAU) - PI;
            let about_x = sum.max(limit.low.x).min(limit.high.x);
            // One turn reads in several ways, of which any may be the one the limits mean.
            let ways = [
                Vec3::new(x, y, z),
                Vec3::new(past(x), PI.copysign(y) - y, past(z)),
                Vec3::new(about_x, y, side * (about_x - sum)),
            ];
            let held = ways
                .map(|v| v.max(limit.low).min(limit.high))
                .into_iter()
                .filter(|v| v.is_finite())
                .map(|v| Quat::from_euler(EulerRot::ZYX, v.z, v.y, v.x))
                .max_by(|a, b| a.dot(turn).abs().total_cmp(&b.dot(turn).abs()));
            // Left as it is within them, or rounding would move it.
            if let Some(held) = held.filter(|held| held.dot(turn).abs() < 1.0 - 1e-6) {
                own.turn = (held * bone.rest.turn).normalize();
            }
        }
    }

    fn worlds(&self, pose: &Pose, place: &Place) -> Vec<Affine3A> {
        let mut out: Vec<Affine3A> = Vec::with_capacity(self.bones.len());
        for (bone, local) in self.bones.iter().zip(&pose.bones) {
            let parent = bone.parent.map_or_else(|| place.affine(), |p| out[p]);
            out.push(parent * local.affine());
        }
        out
    }

    fn world(&self, pose: &Pose, place: &Place, bone: usize) -> Affine3A {
        // A loop, not a call to itself: a file may bring a chain of thousands.
        let mut world = pose.bones[bone].affine();
        let mut at = self.bones[bone].parent;
        while let Some(p) = at {
            world = pose.bones[p].affine() * world;
            at = self.bones[p].parent;
        }
        place.affine() * world
    }

    /// Where a bone of a posed figure is in the world: for what it holds or wears. Panics if there is no such bone.
    pub fn bone_at(&self, pose: &Pose, place: &Place, bone: usize) -> Affine3A {
        self.world(pose, place, bone)
    }

    /// Two bone IK: turns the parent and grandparent of `end` (a shin and thigh, for a foot) so that its joint comes
    /// to `target`, or as near as they reach, with the middle joint bent towards `pole`. Both are points in the
    /// world. `end` stays turned as it was. False, and nothing done, if the bones are not there or have no length.
    pub fn reach(&self, pose: &mut Pose, place: &Place, end: usize, target: Vec3, pole: Vec3) -> bool {
        let Some(mid) = self.bones.get(end).and_then(|b| b.parent) else { return false };
        let Some(root) = self.bones[mid].parent else { return false };
        if !(target.is_finite() && pole.is_finite()) || pose.bones.len() != self.bones.len() {
            return false;
        }
        let joint = |pose: &Pose, bone| Vec3::from(self.world(pose, place, bone).translation);
        let (a, b, c) = (joint(pose, root), joint(pose, mid), joint(pose, end));
        let (upper, lower) = (a.distance(b), b.distance(c));
        if !(upper > 1e-6 && lower > 1e-6 && upper.is_finite() && lower.is_finite()) {
            return false;
        }
        let end_was = self.world(pose, place, end).matrix3;
        // Short of dead straight and dead folded, where the bend has no side.
        let slack = 1e-4 * (upper + lower);
        let (near, far) = ((upper - lower).abs() + slack, upper + lower - slack);
        let dir = (target - a).try_normalize().or_else(|| (c - a).try_normalize()).unwrap_or(Vec3::NEG_Z);
        let dist = a.distance(target).clamp(near, far.max(near));
        let across = |v: Vec3| (v - dir * v.dot(dir)).try_normalize();
        let side = across(pole - a).or_else(|| across(b - a)).unwrap_or_else(|| dir.any_orthonormal_vector());
        let cos = ((upper * upper + dist * dist - lower * lower) / (2.0 * upper * dist)).clamp(-1.0, 1.0);
        let bent = a + (dir * cos + side * (1.0 - cos * cos).sqrt()) * upper;
        let tip = a + dir * dist;

        // The upper bone turns in its parent's space, taking the plane of the bend along with it.
        let up = self.bones[root].parent.map_or_else(|| place.affine(), |p| self.world(pose, place, p)).inverse();
        let local = |p: Vec3| up.transform_point3(p);
        let turn = swing([local(b) - local(a), local(c) - local(a)], [local(bent) - local(a), local(tip) - local(a)]);
        pose.bones[root].turn = (turn * pose.bones[root].turn).normalize();
        let up = self.world(pose, place, root).inverse();
        let (b, c) = (joint(pose, mid), joint(pose, end));
        let local = |p: Vec3| up.transform_point3(p);
        let (from, to) = ((local(c) - local(b)).try_normalize(), (local(tip) - local(b)).try_normalize());
        if let (Some(from), Some(to)) = (from, to) {
            pose.bones[mid].turn = (Quat::from_rotation_arc(from, to) * pose.bones[mid].turn).normalize();
        }
        let back = Mat3::from(self.world(pose, place, mid).matrix3.inverse() * end_was);
        let (_, turn, _) = Affine3A::from_mat3(back).to_scale_rotation_translation();
        if turn.is_finite() {
            pose.bones[end].turn = turn.normalize();
        }
        true
    }

    /// `draw`, but bent on the graphics card from a model kept there, which spares the processor nearly all of it: for
    /// crowds. What needs the solids themselves, as a `Coat` does, needs `draw`. Not for the static world.
    pub fn draw_instanced(&self, pose: &Pose, place: &Place, out: &mut Batch) {
        let (model, joints) = self.model.get_or_init(|| self.whole());
        let worlds = self.worlds(pose, place);
        let joints = joints.iter().map(|&(bone, bind)| worlds[bone] * bind).collect();
        out.figure(place.pos, |out| out.instance(model, joints));
    }

    fn whole(&self) -> Whole {
        let mut joints = Vec::new();
        // Where the joints of each skin begin.
        let mut skins = Vec::new();
        for skin in &self.skins {
            skins.push(joints.len() as u32);
            joints.extend_from_slice(skin);
        }
        let (mut all, mut weights) = (Batch::default(), Vec::new());
        for part in &self.parts {
            match part.bind {
                Bind::Skin(skin) => {
                    weights.extend(part.weights.iter().map(|&(at, much)| (at.map(|j| skins[skin] + j as u32), much)));
                }
                Bind::Rigid(bone) => {
                    weights.resize(
                        weights.len() + part.vertices.len(),
                        ([joints.len() as u32, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
                    );
                    joints.push((bone, Affine3A::IDENTITY));
                }
            }
            let (base, first) = (all.vertices.len() as u32, all.indices.len());
            all.vertices.extend_from_slice(&part.vertices);
            all.indices.extend(part.indices.iter().map(|i| base + i));
            all.shadowless.extend(part.shadowless.iter().map(|r| r.start + first..r.end + first));
        }
        let model = Model::new(&all, weights).unwrap_or_else(|why| {
            eprintln!("glyphlight: this rig cannot be drawn instanced: {why}");
            Arc::default()
        });
        (model, joints)
    }

    /// Models the rig as posed into `out`, standing at `place`. The pose must be one of this rig.
    pub fn draw(&self, pose: &Pose, place: &Place, out: &mut Batch) {
        out.figure(place.pos, |out| self.model_into(pose, place, out));
    }

    fn model_into(&self, pose: &Pose, place: &Place, out: &mut Batch) {
        let worlds = self.worlds(pose, place);
        let fine = if out.fine { FINE } else { 0.0 };
        for part in &self.parts {
            let joints: Vec<Affine3A> = match part.bind {
                Bind::Rigid(bone) => vec![worlds[bone]],
                Bind::Skin(skin) => self.skins[skin].iter().map(|&(bone, bind)| worlds[bone] * bind).collect(),
            };
            let base = out.vertices.len() as u32;
            // A mirrored figure turns its triangles inside out.
            let mirrored = joints.first().is_some_and(|j| j.matrix3.determinant() < 0.0);
            out.vertices.extend(part.vertices.iter().enumerate().map(|(i, v)| {
                let m = match part.weights.get(i) {
                    Some((at, much)) => blended(&joints, at.iter().map(|&j| j as usize).zip(much.iter().copied())),
                    None => joints[0],
                };
                // Cofactors, which keep normals square to a surface that was scaled unevenly.
                let (x, y, z): (Vec3A, Vec3A, Vec3A) = (m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis);
                let n = y.cross(z) * v.normal.x + z.cross(x) * v.normal.y + x.cross(y) * v.normal.z;
                let n = Vec3::from(n) * if mirrored { -1.0 } else { 1.0 };
                Vertex {
                    pos: m.transform_point3(v.pos),
                    normal: n.try_normalize().unwrap_or(Vec3::Z),
                    color: v.color,
                    material: v.material % FINE + fine.max(v.material - v.material % FINE),
                }
            }));
            let first = out.indices.len();
            out.shadowless.extend(part.shadowless.iter().map(|r| r.start + first..r.end + first));
            for t in part.indices.as_chunks::<3>().0.iter() {
                let (b, c) = if mirrored { (t[2], t[1]) } else { (t[1], t[2]) };
                out.indices.extend([base + t[0], base + b, base + c]);
            }
        }
    }
}

/// The rotation that takes a bent limb (its upper bone, and the way from root to tip) to another, bend and all. A
/// straight limb has no bend to take, so it is swung the short way.
fn swing(from: [Vec3; 2], to: [Vec3; 2]) -> Quat {
    let frame = |[bone, tip]: [Vec3; 2]| {
        let bone = bone.try_normalize()?;
        let normal = bone.cross(tip.try_normalize()?);
        (normal.length() > 1e-3).then(|| {
            let normal = normal.normalize();
            Mat3::from_cols(bone, normal, bone.cross(normal))
        })
    };
    match (frame(from), frame(to)) {
        (Some(a), Some(b)) => Quat::from_mat3(&(b * a.transpose())).normalize(),
        _ => Quat::from_rotation_arc(from[0].normalize_or(Vec3::Z), to[0].normalize_or(Vec3::Z)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Material;
    use crate::trace;
    use glam::vec3;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 1e-3
    }

    /// A hip 2 up with a thigh, a shin and a foot below it, and an arm beside them.
    fn leg() -> Rig {
        let mut rig = Rig::default();
        let hip = rig.add_bone("hip", None, Transform::at(vec3(0.0, 0.0, 2.0)));
        let thigh = rig.add_bone("thigh", Some(hip), Transform::default());
        let shin = rig.add_bone("shin", Some(thigh), Transform::at(vec3(0.0, 0.0, -1.0)));
        rig.add_bone("foot", Some(shin), Transform::at(vec3(0.0, 0.0, -1.0)));
        rig.add_bone("arm", Some(hip), Transform::default());
        rig
    }

    fn track(keys: Keys, times: &[f32], ease: Ease) -> Clip {
        Clip { name: "c".into(), tracks: vec![Track { bone: 0, times: times.to_vec(), keys, ease }] }
    }

    #[test]
    fn a_rate_holds_each_pose_for_its_time() {
        let mut rig = leg();
        rig.clips.push(track(Keys::Pos(vec![Vec3::ZERO, Vec3::X]), &[0.0, 1.0], Ease::Linear));
        rig.rate = 4.0;
        let at = |time| rig.sample(0, time, true).bones[0].pos.x;
        assert_eq!([0.0, 0.2, 0.25, 0.49, 0.5, 1.3].map(at), [0.0, 0.0, 0.25, 0.25, 0.5, 0.25]);
        // One that ends comes to its end, wherever that lies.
        rig.rate = 3.0;
        rig.clips.push(track(Keys::Pos(vec![Vec3::ZERO, Vec3::X]), &[0.0, 0.9], Ease::Linear));
        assert_eq!(rig.sample(1, 0.9, false).bones[0].pos.x, 1.0);
        assert!([f32::NAN, f32::MAX, -1e30].iter().all(|&t| rig.sample(1, t, true).bones[0].pos.is_finite()));
    }

    #[test]
    fn a_joint_is_held_to_its_limits_also_past_a_right_angle() {
        let mut rig = leg();
        let wide = vec3(1.0, 2.1, 0.5);
        rig.limits.push(Limit { bone: 1, low: -wide, high: wide });
        let held = |x: f32, y: f32, z: f32| {
            let mut pose = rig.rest();
            let turn = Quat::from_euler(EulerRot::ZYX, z, y, x);
            pose.bones[1].turn = turn;
            rig.hold(&mut pose);
            (turn, pose.bones[1].turn)
        };
        // All within them stays, near the right angle and beyond it too.
        for y in [-2.0, -1.6, -FRAC_PI_2, -1.5, 0.0, 1.5, FRAC_PI_2, 1.5709, 1.6, 2.0] {
            for (x, z) in [(0.0, 0.0), (0.9, -0.4), (-0.9, -0.4), (0.9, 0.4)] {
                let (turn, now) = held(x, y, z);
                assert!(turn.angle_between(now) < 5e-3, "{x} {y} {z}: {}", turn.angle_between(now));
            }
        }
        // What is past them comes back to them.
        for (x, y, z, to) in [(1.4, 0.0, 0.0, vec3(1.0, 0.0, 0.0)), (0.0, 2.6, 0.0, vec3(0.0, 2.1, 0.0))] {
            let to = Quat::from_euler(EulerRot::ZYX, to.z, to.y, to.x);
            assert!(held(x, y, z).1.angle_between(to) < 5e-3);
        }
        assert!(held(f32::NAN, 0.0, 0.0).1.is_nan());
    }

    #[test]
    fn clips_step_glide_curve_loop_and_hold() {
        let mut rig = leg();
        let x = |x: f32| vec3(x, 0.0, 0.0);
        rig.clips.push(track(Keys::Pos(vec![x(1.0), x(3.0)]), &[1.0, 2.0], Ease::Step));
        rig.clips.push(track(Keys::Pos(vec![x(1.0), x(3.0)]), &[1.0, 2.0], Ease::Linear));
        // Flat tangents at both keys: an S curve.
        let cubic = [0.0, 1.0, 0.0, 0.0, 3.0, 0.0].map(x).to_vec();
        rig.clips.push(track(Keys::Pos(cubic), &[0.0, 2.0], Ease::Cubic));
        let at = |clip, time, looped| rig.sample(clip, time, looped).bones[0].pos.x;
        assert_eq!((at(0, 0.99, false), at(0, 1.0, false)), (1.0, 3.0));
        assert_eq!((at(1, 0.25, false), at(1, -1.0, false), at(1, 9.0, false)), (1.5, 1.0, 3.0));
        // A loop starts over after its length, whenever its first key was.
        assert_eq!((rig.duration(1), at(1, 1.0, true), at(1, 2.25, true)), (1.0, 1.0, 1.5));
        assert!((at(2, 0.5, false) - 1.3125).abs() < 1e-5 && (at(2, 1.0, false) - 2.0).abs() < 1e-5);
        assert_eq!(rig.sample(9, 0.0, true).bones[0].pos, vec3(0.0, 0.0, 2.0));
    }

    #[test]
    fn turns_go_the_short_way_and_stay_of_unit_length() {
        let mut rig = leg();
        let a = Quat::from_rotation_z(0.0);
        // The same turn of a quarter, written the long way round.
        let b = -Quat::from_rotation_z(FRAC_PI_2);
        rig.clips.push(track(Keys::Turn(vec![a, b]), &[0.0, 1.0], Ease::Linear));
        let zero = a * 0.0;
        rig.clips.push(track(Keys::Turn(vec![zero, a, zero, zero, b, zero]), &[0.0, 1.0], Ease::Cubic));
        let want = Quat::from_rotation_z(FRAC_PI_4);
        for clip in 0..2 {
            let q = rig.sample(clip, 0.5, false).bones[0].turn;
            assert!(q.is_normalized() && q.dot(want).abs() > 0.9999, "{clip} {q}");
        }
        let mut pose = rig.rest();
        let mut other = rig.rest();
        other.bones[0].turn = b;
        pose.blend(&other, 0.5, &rig, None);
        assert!(pose.bones[0].turn.is_normalized() && pose.bones[0].turn.dot(want).abs() > 0.9999);
    }

    #[test]
    fn a_masked_blend_moves_only_the_branch() {
        let rig = leg();
        let mut other = rig.rest();
        for bone in &mut other.bones {
            bone.pos.x += 1.0;
        }
        let mut pose = rig.rest();
        pose.blend(&other, 0.5, &rig, rig.bone("shin"));
        let moved: Vec<f32> = pose.bones.iter().map(|b| b.pos.x).collect();
        assert_eq!(moved, [0.0, 0.0, 0.5, 0.5, 0.0]);
    }

    #[test]
    fn a_limb_reaches_bends_to_the_pole_and_keeps_its_foot() {
        let rig = leg();
        let (foot, shin) = (rig.bone("foot").unwrap(), rig.bone("shin").unwrap());
        for yaw in [0.0, 2.0] {
            let place = Place { pos: vec3(5.0, 6.0, 0.0), yaw, scale: 1.5 };
            let at = |pose: &Pose, b| Vec3::from(rig.bone_at(pose, &place, b).translation);
            let hip = at(&rig.rest(), 1);
            let forward = Quat::from_rotation_z(yaw) * Vec3::NEG_Y;
            for offset in [vec3(0.0, 0.0, -2.0), vec3(0.5, -0.8, -1.5), vec3(-1.0, 0.3, 0.2)] {
                let mut pose = rig.rest();
                let target = hip + offset;
                assert!(rig.reach(&mut pose, &place, foot, target, hip + forward * 3.0));
                assert!(near(at(&pose, foot), target), "{offset} {}", at(&pose, foot));
                let knee = at(&pose, shin) - hip;
                let dir = (target - hip).normalize();
                assert!((knee - dir * knee.dot(dir)).dot(forward) > 0.0, "{offset}");
                let turned = rig.bone_at(&pose, &place, foot).matrix3;
                assert!(turned.abs_diff_eq(rig.bone_at(&rig.rest(), &place, foot).matrix3, 1e-4));
            }
            // Out of reach it points that way; at no distance, and with a useless pole, it does not break.
            let mut pose = rig.rest();
            assert!(rig.reach(&mut pose, &place, foot, hip + vec3(9.0, 0.0, 0.0), hip + vec3(1.0, 0.0, 0.0)));
            assert!(at(&pose, foot).distance(hip + vec3(3.0, 0.0, 0.0)) < 1e-2);
            assert!(rig.reach(&mut pose, &place, foot, hip, hip));
            assert!(pose.bones.iter().all(|b| b.turn.is_normalized()));
        }
        let mut pose = rig.rest();
        assert!(!rig.reach(&mut pose, &Place::default(), 0, Vec3::ZERO, Vec3::Y));
        assert!(!rig.reach(&mut pose, &Place::default(), foot, Vec3::NAN, Vec3::Y));
    }

    #[test]
    fn fur_on_a_rig_throws_no_shadow() {
        let mut rig = leg();
        let mut batch = Batch::default();
        batch.block(Vec3::ZERO, vec3(0.1, 0.2, 0.3), 0.0, Vec3::ONE, Material::Wood);
        let bald = crate::trace::solids(&batch).len();
        batch.fur(0, &Default::default());
        rig.add_part(3, &batch);
        rig.add_part(2, &batch);
        let mut out = Batch::default();
        rig.draw(&rig.rest(), &Place::default(), &mut out);
        assert!(out.indices.len() > batch.indices.len());
        assert_eq!(crate::trace::solids(&out).len(), bald * 2);
    }

    #[test]
    fn an_instance_throws_the_shadows_of_what_draw_draws() {
        let mut rig = Rig::load(include_bytes!("../tests/figure.glb")).unwrap();
        let (hand, walk) = (rig.bone("hand.R").unwrap(), rig.clip("walk").unwrap());
        // Something rigid that glows, with fur on it, which throws none.
        let mut torch = Batch::default();
        torch.block(Vec3::ZERO, Vec3::splat(0.1), 0.0, vec3(1.0, 0.5, 0.2), Material::Glow);
        torch.fur(0, &Default::default());
        rig.draw_instanced(&rig.rest(), &Place::default(), &mut Batch::default());
        rig.add_part(hand, &torch);
        let mut pose = rig.sample(walk, 0.3, true);
        // Mirrored.
        pose.bones[0].scale.x *= -1.0;
        let place = Place { pos: vec3(3.0, -2.0, 0.5), yaw: 1.0, scale: 1.3 };
        let (mut solid, mut bent) = (Batch::default(), Batch::default());
        rig.draw(&pose, &place, &mut solid);
        rig.draw_instanced(&pose, &place, &mut bent);
        rig.draw_instanced(&pose, &place, &mut bent);
        assert!(bent.vertices.is_empty() && Arc::ptr_eq(&bent.instances[0].model, &bent.instances[1].model));
        let (mut casts, mut glows) = (Vec::new(), Vec::new());
        trace::sort_out(&solid, usize::MAX, Some(&mut casts), Some(&mut glows));
        let got = trace::bend(&[(bent.instances[0].clone(), true)]).remove(0);
        assert!(casts.len() > 1000 && glows.len() == 12);
        for (got, expected) in got.iter().zip([casts, glows]) {
            assert_eq!(got.len(), expected.len());
            for (a, b) in got.iter().zip(&expected) {
                // Mirrored ones are listed the other way round, which light does not mind.
                assert!(a.color() == b.color() && b.corners().iter().all(|p| a.corners().iter().any(|q| near(*p, *q))));
            }
        }
        assert!(trace::bend(&[(bent.instances.remove(0), false)])[0][0].is_empty());
    }

    #[test]
    fn a_coat_follows_the_limb_it_grows_on_as_that_bends() {
        use crate::hair::{Coat, Kind};
        let mut rig = leg();
        let mut limb = Batch::default();
        limb.block(vec3(0.0, 0.0, -0.5), vec3(0.1, 0.2, 0.3), 0.0, Vec3::ONE, Material::Cloth);
        let shin = rig.bone("shin").unwrap();
        rig.add_part(shin, &limb);
        let posed = |pose: &Pose| {
            let mut b = Batch::default();
            rig.draw(pose, &Place::default(), &mut b);
            b
        };
        let straight = posed(&rig.rest());
        let mut coat = Coat::new(&straight, 0, Default::default(), Kind::Hair);
        // The roots of its strands, three threads of four points each.
        let mut roots = |mut b: Batch| {
            let bare = b.vertices.len();
            assert!(coat.grow(&mut b, 0, 0.0, Vec3::ZERO));
            b.vertices[bare..].chunks(12).map(|v| (v[0].pos + v[1].pos + v[2].pos) / 3.0).collect::<Vec<_>>()
        };
        let before = roots(straight);
        let mut pose = rig.rest();
        let turn = Quat::from_rotation_x(1.2);
        pose.bones[shin].turn = turn;
        let after = roots(posed(&pose));
        // The knee, a unit under the hip.
        let knee = vec3(0.0, 0.0, 1.0);
        assert!(before.len() > 100 && before.len() == after.len());
        assert!(before.iter().zip(&after).all(|(&a, &b)| (turn * (a - knee) + knee).distance(b) < 1e-4));
    }

    #[test]
    fn parts_follow_their_bones_and_mirroring_keeps_them_right_side_out() {
        let mut rig = leg();
        let mut batch = Batch::default();
        batch.block(Vec3::ZERO, vec3(0.1, 0.2, 0.3), 0.0, Vec3::ONE, Material::Wood);
        rig.add_part(3, &batch);
        let mut out = Batch::default();
        rig.draw(&rig.rest(), &Place { pos: vec3(1.0, 0.0, 0.0), ..Default::default() }, &mut out);
        assert!(out.vertices.iter().zip(&batch.vertices).all(|(a, b)| near(a.pos, b.pos + vec3(1.0, 0.0, 0.0))));
        assert_eq!(out.indices, batch.indices);
        let mut pose = rig.rest();
        pose.bones[0].scale = vec3(-2.0, 1.0, 1.0);
        out.clear();
        rig.draw(&pose, &Place::default(), &mut out);
        // Every triangle still winds round its normal as it did.
        let wound = |b: &Batch, t: &[u32]| {
            let [p, q, r] = [0, 1, 2].map(|i| b.vertices[t[i] as usize]);
            (q.pos - p.pos).cross(r.pos - p.pos).dot(p.normal).signum()
        };
        assert!(
            out.indices.as_chunks::<3>().0.iter().zip(batch.indices.as_chunks::<3>().0.iter()).all(|(a, b)| wound(
                &out, a
            ) == wound(
                &batch, b
            ))
        );
    }
}
