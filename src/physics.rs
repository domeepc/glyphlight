//! Rigid bodies and cloth over rapier: z is up and lengths are the world's units.
//!
//! Scene queries (`ray_cast`, `move_character`) see the world as of the last `step`: a body added or moved since
//! is not found there until the next one, and before the first step nothing is.
//! `transform` and `draw_cloth` give the last step's state, which judders above 60 Hz; `smooth_transform` and
//! `draw_cloth_smooth` blend the last two steps by the time left over, and so lag up to a step behind.
use crate::mesh::{Batch, Material};
use glam::{Quat, Vec3};
use rapier3d::control::KinematicCharacterController;
use rapier3d::prelude::*;
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{Receiver, channel};

/// Seconds of one simulation step.
pub const STEP: f32 = 1.0 / 60.0;
/// A stall is not caught up with beyond this.
const BACKLOG: f32 = 0.25;
/// Contacts, and visits, kept for a caller who does not read them; the oldest go first.
const CONTACTS: usize = 1024;
/// The most a cloth stands off what it lies on, and half of what two keep between them.
const THICK: f32 = 0.0625;
/// The `user_data` of a zone's collider, which tells it from a sensor a game put into `world` itself.
const ZONE: u128 = u128::from_le_bytes(*b"glyphlight zone\0");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyId(pub u64);

impl BodyId {
    fn of(handle: RigidBodyHandle) -> Self {
        let (index, generation) = handle.into_raw_parts();
        Self((generation as u64) << 32 | index as u64)
    }

    fn handle(self) -> RigidBodyHandle {
        RigidBodyHandle::from_raw_parts(self.0 as u32, (self.0 >> 32) as u32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    /// Never moves by itself.
    Fixed,
    /// Falls, and is pushed about.
    Dynamic,
    /// Goes only where it is sent, pushing what is in the way: `move_to`, `move_character`.
    Kinematic,
}

/// Sizes must be above 0.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Ball(f32),
    /// Half extents.
    Block(Vec3),
    /// Upright: `half` is half the straight part's height.
    Capsule {
        half: f32,
        radius: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub kind: BodyKind,
    pub shape: Shape,
    pub position: Vec3,
    pub rotation: Quat,
    pub density: f32,
    pub friction: f32,
    pub restitution: f32,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            kind: BodyKind::Dynamic,
            shape: Shape::Ball(0.5),
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            density: 1.0,
            friction: 0.5,
            restitution: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub body: BodyId,
    pub distance: f32,
    pub normal: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JointId(pub u64);

impl JointId {
    fn of(handle: ImpulseJointHandle) -> Self {
        let (index, generation) = handle.into_raw_parts();
        Self((generation as u64) << 32 | index as u64)
    }

    fn handle(self) -> ImpulseJointHandle {
        ImpulseJointHandle::from_raw_parts(self.0 as u32, (self.0 >> 32) as u32)
    }
}

/// How a joint lets its bodies move about one another. An axis is a direction in the world, of any length but 0.
#[derive(Clone, Copy, Debug)]
pub enum JointKind {
    /// Not at all.
    Fixed,
    /// Turn any way about the point.
    Ball,
    /// Turn about the axis through the point: doors, wheels.
    Hinge(Vec3),
    /// Slide along the axis without turning: lifts, drawers.
    Slider(Vec3),
}

/// Two bodies to be joined as they now stand, or one to the world. They no longer collide with each other.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub body: BodyId,
    /// `None` is the fixed world.
    pub to: Option<BodyId>,
    pub kind: JointKind,
    /// Where they are joined, in the world.
    pub at: Vec3,
    /// How far a hinge (radians, within -PI to PI) or a slider (units) may go from where it is now; `None` is any
    /// way, and the only choice for the others. Positive is `body` going along the axis, or turning right-handed
    /// about it, as seen from `to`.
    pub limits: Option<[f32; 2]>,
}

/// What a motor is after, counted as `Joint::limits` are.
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    /// Radians or units a second.
    Speed(f32),
    /// A hinge goes to an angle the short way round, whatever its limits bar.
    Position(f32),
}

/// What drives a hinge or a slider.
#[derive(Clone, Copy, Debug)]
pub struct Motor {
    pub goal: Goal,
    /// The most it may use, 0 or more: a force for a slider, a torque for a hinge.
    pub force: f32,
}

/// The one way a hinge or a slider goes.
fn free_axis(joint: &GenericJoint) -> Option<JointAxis> {
    match joint.locked_axes {
        JointAxesMask::LOCKED_REVOLUTE_AXES => Some(JointAxis::AngX),
        JointAxesMask::LOCKED_PRISMATIC_AXES => Some(JointAxis::LinX),
        _ => None,
    }
}

/// Two bodies began or stopped touching.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: BodyId,
    pub b: BodyId,
    pub started: bool,
}

/// A body began or stopped being inside a zone.
#[derive(Clone, Copy, Debug)]
pub struct Visit {
    pub zone: BodyId,
    pub body: BodyId,
    pub entered: bool,
}

/// A rectangle of cloth to be added, flat as given: `cols` x `rows` points joined into a sheet. Its points are named by
/// column, counted along `across`, and row, counted along `down`. It drapes over bodies and shoves them, but passes
/// through itself.
#[derive(Clone, Copy, Debug)]
pub struct Cloth {
    /// Where point (0, 0) is.
    pub corner: Vec3,
    /// The whole edge from there along which columns count, and the one along which rows do. Not parallel.
    pub across: Vec3,
    pub down: Vec3,
    /// At least 2 each. More costs more, and stretches more when it moves fast: 16 is a good number.
    pub cols: usize,
    pub rows: usize,
    /// Weight of one square unit, above 0.
    pub weight: f32,
    /// How hard it is to bend, in hertz: 0 is silk.
    pub stiffness: f32,
    pub friction: f32,
}

impl Default for Cloth {
    fn default() -> Self {
        Self {
            corner: Vec3::ZERO,
            across: Vec3::X,
            down: Vec3::NEG_Z,
            cols: 16,
            rows: 16,
            weight: 0.3,
            stiffness: 3.0,
            friction: 0.5,
        }
    }
}

// Rapier is built on an older glam than the engine, so vectors cross as arrays.
fn there(v: Vec3) -> Vector {
    v.to_array().into()
}

fn back(v: Vector) -> Vec3 {
    Vec3::from_array(v.to_array())
}

fn pose(position: Vec3, rotation: Quat) -> Pose {
    Pose::from_parts(there(position), Rotation::from_array(rotation.to_array()))
}

fn collider_shape(shape: Shape) -> SharedShape {
    match shape {
        Shape::Ball(radius) => SharedShape::ball(radius),
        Shape::Block(half) => SharedShape::cuboid(half.x, half.y, half.z),
        Shape::Capsule { half, radius } => SharedShape::capsule_z(half, radius),
    }
}

fn zone(collider: &Collider) -> bool {
    collider.user_data == ZONE && collider.is_sensor()
}

fn positions(sheet: &SoftBody) -> Vec<Vec3> {
    sheet.particle_positions().map(back).collect()
}

/// Both sides of a cloth of these points.
fn model(points: &[Vec3], cols: usize, out: &mut Batch, color: Vec3, material: Material) {
    let normals = normals(points, cols);
    // Two sheets a hair apart: nothing culls, so the nearer one, lit for its own side, hides the other.
    for side in [1.0, -1.0] {
        let base = out.vertices.len();
        for (&at, &normal) in points.iter().zip(&normals) {
            out.vertex(at + normal * side * 0.01, normal * side, color, material);
        }
        out.stitch(base, normals.len() / cols, cols);
    }
}

/// The unit normal at every point of a cloth, from its neighbours in the grid.
fn normals(points: &[Vec3], cols: usize) -> Vec<Vec3> {
    let rows = points.len() / cols;
    (0..points.len())
        .map(|i| {
            let (row, col) = (i / cols, i % cols);
            let across = points[row * cols + (col + 1).min(cols - 1)] - points[row * cols + col.saturating_sub(1)];
            let down = points[(row + 1).min(rows - 1) * cols + col] - points[row.saturating_sub(1) * cols + col];
            across.cross(down).try_normalize().unwrap_or(Vec3::Z)
        })
        .collect()
}

/// What `add_cloth` packed into the sheet's `user_data`.
fn columns(sheet: &SoftBody) -> usize {
    sheet.user_data as u32 as usize
}

fn weight(sheet: &SoftBody) -> f32 {
    f32::from_bits((sheet.user_data >> 32) as u32)
}

fn touchy(collider: ColliderBuilder) -> ColliderBuilder {
    collider.active_events(ActiveEvents::COLLISION_EVENTS).active_collision_types(ActiveCollisionTypes::all())
}

pub struct Physics {
    /// Everything rapier holds, for what is not wrapped here.
    pub world: PhysicsWorld,
    /// The air's own velocity, which blows cloth about and nothing else. Steady wind hardly makes cloth flutter:
    /// vary it for that.
    pub wind: Vec3,
    backlog: f32,
    /// The body, of no shape, that joints to the world hang on; made when first wanted.
    anchor: Option<RigidBodyHandle>,
    contacts: VecDeque<Contact>,
    visits: VecDeque<Visit>,
    /// Where bodies that can move, and cloths' points, were before the last step.
    poses: HashMap<RigidBodyHandle, Pose>,
    points: HashMap<RigidBodyHandle, Vec<Vec3>>,
}

impl Physics {
    pub fn new(gravity: Vec3) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = there(gravity);
        world.integration_parameters.dt = STEP;
        // Or two cloths that were once pulled into one another stay so: rapier only lets go of them there.
        world.integration_parameters.soft_bodies.recovery.crossing_repulsion = true;
        Self {
            world,
            wind: Vec3::ZERO,
            backlog: 0.0,
            anchor: None,
            contacts: VecDeque::new(),
            visits: VecDeque::new(),
            poses: HashMap::new(),
            points: HashMap::new(),
        }
    }

    /// Lets `dt` seconds pass, in whole steps of `STEP`; what is left over is kept for next time.
    pub fn step(&mut self, dt: f32) {
        self.backlog = (self.backlog + dt.max(0.0)).min(BACKLOG);
        // The slack keeps rounding from losing a step.
        while self.backlog >= STEP - 1e-5 {
            self.backlog -= STEP;
            // Only the last step is blended from.
            if self.backlog < STEP - 1e-5 {
                self.note();
            }
            self.advance();
        }
    }

    fn note(&mut self) {
        self.poses.clear();
        self.points.clear();
        // A kinematic body may be asleep and yet be sent somewhere by this step.
        let moving = self.world.bodies.iter().filter(|(_, b)| b.is_kinematic() || !(b.is_fixed() || b.is_sleeping()));
        self.poses.extend(moving.map(|(handle, b)| (handle, *b.position())));
        for (_, sheet) in self.world.soft_bodies.iter() {
            if sheet.user_data != 0 && !sheet.is_sleeping() {
                self.points.insert(sheet.root_body(), positions(sheet));
            }
        }
    }

    /// How far from the noted state to the present one the time left over reaches.
    fn blend(&self) -> f32 {
        (self.backlog / STEP).clamp(0.0, 1.0)
    }

    /// The air drags on cloth, mostly across its face. Without that, even in still air, a hung cloth never comes
    /// to rest and a trailing one stretches to several times its length.
    fn blow(&mut self) {
        let wind = self.wind;
        for (_, sheet) in self.world.soft_bodies.iter_mut() {
            if sheet.user_data == 0 || (wind == Vec3::ZERO && sheet.is_sleeping()) {
                continue;
            }
            // Capped at 1, or the drag on a light cloth would overshoot the air and blow up.
            let drag = (1.2 * STEP / weight(sheet)).min(1.0);
            for (i, normal) in normals(&positions(sheet), columns(sheet)).into_iter().enumerate() {
                let past = wind - back(sheet.particle_velocity(i));
                let push = (normal * past.dot(normal) * 0.9 + past * 0.1) * drag;
                let mass = sheet.particles()[i].mass();
                sheet.apply_particle_impulse(i, there(push * mass), false);
            }
            if wind != Vec3::ZERO {
                sheet.wake_up();
            }
        }
    }

    /// Rapier lets a slow body sleep, motor or no motor, where it would stop for good.
    fn drive(&mut self) {
        let PhysicsWorld { impulse_joints, islands, bodies, .. } = &mut self.world;
        for (_, joint) in impulse_joints.iter() {
            if !joint.data.motor_axes.is_empty() {
                islands.wake_up(bodies, joint.body1(), true);
                islands.wake_up(bodies, joint.body2(), true);
            }
        }
    }

    fn advance(&mut self) {
        self.blow();
        self.drive();
        let (collisions, inbox): (_, Receiver<CollisionEvent>) = channel();
        let events = ChannelEventCollector::new(collisions, channel().0, channel().0);
        self.world.step_with_events(&(), &events);
        for event in inbox.try_iter() {
            let found = |c: ColliderHandle| self.world.colliders.get(c);
            let (Some(one), Some(two)) = (found(event.collider1()), found(event.collider2())) else { continue };
            let (Some(a), Some(b)) = (one.parent(), two.parent()) else { continue };
            if zone(one) || zone(two) {
                let (at, other, collider) = if zone(one) { (a, b, two) } else { (b, a, one) };
                if let Some(visit) = self.visit(at, other, collider, event.started()) {
                    queue(&mut self.visits, visit);
                }
            } else {
                queue(&mut self.contacts, Contact { a: BodyId::of(a), b: BodyId::of(b), started: event.started() });
            }
        }
    }

    /// `None` for scenery and other zones, which are no visitors.
    fn visit(&self, at: RigidBodyHandle, body: RigidBodyHandle, of: &Collider, entered: bool) -> Option<Visit> {
        let visitor = !zone(of) && !self.world.bodies.get(body)?.is_fixed();
        visitor.then(|| Visit { zone: BodyId::of(at), body: BodyId::of(body), entered })
    }

    pub fn next_contact(&mut self) -> Option<Contact> {
        self.contacts.pop_front()
    }

    pub fn next_visit(&mut self) -> Option<Visit> {
        self.visits.pop_front()
    }

    /// A place that bodies pass through, which tells through `next_visit` of each that enters or leaves it: every
    /// one that can move, and cloth. It makes no contacts, and rays and walkers pass it by. It is kinematic, so
    /// `move_to`, `set_transform`, `set_layers` and `remove` work on it.
    pub fn add_zone(&mut self, shape: Shape, position: Vec3, rotation: Quat) -> BodyId {
        let builder = RigidBodyBuilder::kinematic_position_based().pose(pose(position, rotation));
        let collider = touchy(ColliderBuilder::new(collider_shape(shape))).sensor(true).user_data(ZONE);
        BodyId::of(self.world.insert(builder, collider).0)
    }

    /// Puts a body, a cloth or a zone into the layers `is`, a bit each, and lets it meet only what is in `meets`.
    /// Two things meet if each is something the other meets; all begin in every layer, meeting every one. A
    /// walker passes what he does not meet.
    pub fn set_layers(&mut self, body: BodyId, is: u32, meets: u32) -> bool {
        let handle = body.handle();
        let Some(found) = self.world.bodies.get(handle) else { return false };
        let (own, sheet) = (found.colliders().to_vec(), found.soft_body());
        let groups = InteractionGroups::new(is.into(), meets.into(), InteractionTestMode::And);
        // What lies asleep on it, or it on, must notice.
        let mut wake = vec![handle];
        for collider in own {
            for pair in self.world.narrow_phase.contact_pairs_with(collider) {
                let other = if pair.collider1 == collider { pair.collider2 } else { pair.collider1 };
                wake.extend(self.world.colliders.get(other).and_then(|c| c.parent()));
            }
            self.world.colliders[collider].set_collision_groups(groups);
        }
        for body in wake {
            self.world.islands.wake_up(&mut self.world.bodies, body, true);
        }
        if let Some(sheet) = sheet.and_then(|s| self.world.soft_bodies.get_mut(s)) {
            sheet.wake_up();
        }
        true
    }

    pub fn add(&mut self, body: &Body) -> BodyId {
        let builder = match body.kind {
            BodyKind::Fixed => RigidBodyBuilder::fixed(),
            BodyKind::Dynamic => RigidBodyBuilder::dynamic(),
            BodyKind::Kinematic => RigidBodyBuilder::kinematic_position_based(),
        };
        let collider = ColliderBuilder::new(collider_shape(body.shape));
        let collider = touchy(collider).density(body.density).friction(body.friction).restitution(body.restitution);
        BodyId::of(self.world.insert(builder.pose(pose(body.position, body.rotation)), collider).0)
    }

    /// A fixed body shaped like the solids of `batch`, but for water and the pure black of painted shadows.
    /// `None` if that leaves no triangle.
    pub fn add_mesh(&mut self, batch: &Batch) -> Option<BodyId> {
        let water = Material::Water as u8 as f32;
        let solid = |t: &&[u32; 3]| {
            let corners = t.map(|i| &batch.vertices[i as usize]);
            corners[0].material != water && corners.iter().any(|v| v.color != Vec3::ZERO)
        };
        let triangles: Vec<[u32; 3]> = batch.indices.as_chunks().0.iter().filter(solid).copied().collect();
        let points = batch.vertices.iter().map(|v| there(v.pos)).collect();
        // Refused when there is no triangle.
        let collider = touchy(ColliderBuilder::trimesh(points, triangles).ok()?);
        Some(BodyId::of(self.world.insert(RigidBodyBuilder::fixed(), collider).0))
    }

    /// Adds a cloth and gives its id, which `remove`, `transform` (its middle), rays and contacts know as that of a
    /// dynamic body. The setters of bodies refuse it: it is moved by what holds it, by gravity and by the wind.
    pub fn add_cloth(&mut self, cloth: &Cloth) -> BodyId {
        let (cols, rows) = (cloth.cols.max(2), cloth.rows.max(2));
        let material = SoftBodyMaterial {
            edge_softness: SpringCoefficients::new(120.0, 1.0),
            bend_softness: SpringCoefficients::new(cloth.stiffness, 1.0),
            ..Default::default()
        };
        // Its shape is ignored: the surface collides.
        let surface = touchy(ColliderBuilder::ball(1.0)).friction(cloth.friction);
        // Rapier's first direction runs slowest, so point (col, row) is particle `row * cols + col`.
        let (row, col) = (cloth.down / (rows - 1) as f32, cloth.across / (cols - 1) as f32);
        let builder = SoftBodyBuilder::cloth(there(cloth.corner), there(row), there(col), rows, cols)
            .mass(cloth.weight * cloth.across.cross(cloth.down).length())
            .material(material)
            // Rapier's own is half the way between points, which holds large cloths far apart.
            .particle_radius((row.length().min(col.length()) * 0.5).min(THICK))
            .user_data(cols as u128 | (cloth.weight.to_bits() as u128) << 32)
            .surface_collider(surface);
        let handle = self.world.insert_soft_body(builder);
        BodyId::of(self.world.soft_bodies[handle].root_body())
    }

    fn sheet(&self, cloth: BodyId) -> Option<(SoftBodyHandle, &SoftBody)> {
        let handle = self.world.bodies.get(cloth.handle())?.soft_body()?;
        let sheet = self.world.soft_bodies.get(handle)?;
        // One put into `world` by hand is not ours: it has no grid.
        (sheet.user_data != 0).then_some((handle, sheet))
    }

    fn point(&self, cloth: BodyId, col: usize, row: usize) -> Option<(SoftBodyHandle, usize)> {
        let (handle, sheet) = self.sheet(cloth)?;
        let cols = columns(sheet);
        let inside = col < cols && row < sheet.particles().len() / cols;
        inside.then(|| (handle, row * cols + col))
    }

    /// Holds a point of a cloth where it is: fixed in the air (`None`), or to a body, which carries it along and
    /// feels its pull. A new hold replaces the old. False if there is no such point or body, or `to` is a cloth.
    pub fn hold(&mut self, cloth: BodyId, col: usize, row: usize, to: Option<BodyId>) -> bool {
        if to.is_some_and(|b| self.world.bodies.get(b.handle()).is_none_or(|b| b.is_soft_frame())) {
            return false;
        }
        let Some((handle, i)) = self.point(cloth, col, row) else { return false };
        let sheet = &mut self.world.soft_bodies[handle];
        sheet.detach_particle(i);
        sheet.set_particle_pinned(i, to.is_none());
        if let Some(body) = to {
            sheet.attach_particle(i, body.handle(), &self.world.bodies);
        }
        true
    }

    /// Moves a point held in the air to `at`, where the next step takes it. False for any other point.
    pub fn move_hold(&mut self, cloth: BodyId, col: usize, row: usize, at: Vec3) -> bool {
        let Some((handle, i)) = self.point(cloth, col, row) else { return false };
        let sheet = &mut self.world.soft_bodies[handle];
        let held = sheet.particles()[i].is_pinned();
        if held {
            sheet.set_particle_kinematic_target(i, there(at));
        }
        held
    }

    /// Lets a point go. True also if nothing held it.
    pub fn release(&mut self, cloth: BodyId, col: usize, row: usize) -> bool {
        let Some((handle, i)) = self.point(cloth, col, row) else { return false };
        let sheet = &mut self.world.soft_bodies[handle];
        sheet.detach_particle(i);
        sheet.set_particle_pinned(i, false);
        true
    }

    /// Where a point of a cloth is.
    pub fn cloth_point(&self, cloth: BodyId, col: usize, row: usize) -> Option<Vec3> {
        let (handle, i) = self.point(cloth, col, row)?;
        Some(back(self.world.soft_bodies[handle].particles()[i].position()))
    }

    /// Models a cloth into `out` as it now is, both of its sides.
    pub fn draw_cloth(&self, cloth: BodyId, out: &mut Batch, color: Vec3, material: Material) -> bool {
        let Some((_, sheet)) = self.sheet(cloth) else { return false };
        model(&positions(sheet), columns(sheet), out, color, material);
        true
    }

    /// `draw_cloth`, blended between the last two steps as `smooth_transform` is.
    pub fn draw_cloth_smooth(&self, cloth: BodyId, out: &mut Batch, color: Vec3, material: Material) -> bool {
        let Some((_, sheet)) = self.sheet(cloth) else { return false };
        let mut points = positions(sheet);
        if let Some(noted) = self.points.get(&cloth.handle()) {
            for (now, was) in points.iter_mut().zip(noted) {
                *now = was.lerp(*now, self.blend());
            }
        }
        model(&points, columns(sheet), out, color, material);
        true
    }

    /// Joins two bodies, or one to the world. `None` for an unknown body or a cloth, a body joined to itself, an
    /// axis of no length, numbers that are not finite, or limits out of order, out of range or for a joint that
    /// takes none. Removing a body removes its joints.
    pub fn join(&mut self, joint: &Joint) -> Option<JointId> {
        let Joint { body, to, kind, at, limits } = *joint;
        let (locked, axis) = match kind {
            JointKind::Fixed => (JointAxesMask::LOCKED_FIXED_AXES, Vec3::X),
            JointKind::Ball => (JointAxesMask::LOCKED_SPHERICAL_AXES, Vec3::X),
            JointKind::Hinge(axis) => (JointAxesMask::LOCKED_REVOLUTE_AXES, axis),
            JointKind::Slider(axis) => (JointAxesMask::LOCKED_PRISMATIC_AXES, axis),
        };
        let axis = axis.try_normalize()?;
        let frame = pose(at, Quat::from_rotation_arc(Vec3::X, axis));
        let local = |id: BodyId| {
            let found = self.world.bodies.get(id.handle()).filter(|b| !b.is_soft_frame())?;
            Some(found.position().inverse() * frame)
        };
        let own = local(body)?;
        let other = match to {
            Some(to) => local(to)?,
            None => frame,
        };
        if to == Some(body) || !at.is_finite() {
            return None;
        }
        let mut data = GenericJoint::new(locked);
        data.set_local_frame1(other).set_local_frame2(own).set_contacts_enabled(false);
        if let Some([low, high]) = limits {
            let free = free_axis(&data)?;
            let most = if free == JointAxis::AngX { std::f32::consts::PI } else { f32::MAX };
            if !(-most <= low && low <= high && high <= most) {
                return None;
            }
            data.set_limits(free, [low, high]);
        }
        let other = match to {
            Some(to) => to.handle(),
            None => match self.anchor.filter(|&a| self.world.bodies.contains(a)) {
                Some(anchor) => anchor,
                None => *self.anchor.insert(self.world.bodies.insert(RigidBodyBuilder::fixed())),
            },
        };
        Some(JointId::of(self.world.insert_impulse_joint(other, body.handle(), data)))
    }

    /// Drives a hinge or a slider, or with `None` lets it swing free. False for any other joint, one that is gone,
    /// or a motor of numbers that are not finite or a force below 0.
    pub fn set_motor(&mut self, joint: JointId, motor: Option<Motor>) -> bool {
        let handle = joint.handle();
        let Some(axis) = self.world.impulse_joints.get(handle).and_then(|j| free_axis(&j.data)) else {
            return false;
        };
        // Position, speed, stiffness, damping and force. The model scales by mass, so these suit any body: speed
        // is held tightly, and a position is reached with more damping than would ring.
        let set = match motor {
            None => None,
            Some(Motor { goal, force }) => {
                let (position, speed, stiffness, damping) = match goal {
                    Goal::Speed(speed) => (0.0, speed, 0.0, 1e5),
                    Goal::Position(position) => (position, 0.0, 1e4, 2000.0),
                };
                if !(position.is_finite() && speed.is_finite() && force.is_finite() && force >= 0.0) {
                    return false;
                }
                Some((position, speed, stiffness, damping, force))
            }
        };
        let Some(found) = self.world.impulse_joints.get_mut(handle, true) else { return false };
        match set {
            None => found.data.motor_axes = JointAxesMask::empty(),
            Some((position, speed, stiffness, damping, force)) => {
                found.data.set_motor(axis, position, speed, stiffness, damping).set_motor_max_force(axis, force);
            }
        }
        true
    }

    /// Takes a joint out. False if there is none.
    pub fn unjoin(&mut self, joint: JointId) -> bool {
        self.world.remove_impulse_joint(joint.handle()).is_some()
    }

    /// False if there is no such body, as with all that follows.
    pub fn remove(&mut self, body: BodyId) -> bool {
        self.leave(body.handle());
        self.poses.remove(&body.handle());
        self.points.remove(&body.handle());
        self.world.remove_body(body.handle()).is_some()
    }

    /// The visits that end with a body or a zone: rapier's own word of it comes when the collider is already gone.
    fn leave(&mut self, body: RigidBodyHandle) {
        let Some(found) = self.world.bodies.get(body) else { return };
        for &collider in found.colliders() {
            for (one, two, inside) in self.world.narrow_phase.intersection_pairs_with(collider) {
                let other = if one == collider { two } else { one };
                let both = (self.world.colliders.get(collider), self.world.colliders.get(other));
                let (true, (Some(own), Some(met))) = (inside, both) else { continue };
                let Some(parent) = met.parent() else { continue };
                let visit = match () {
                    () if zone(own) => self.visit(body, parent, met, false),
                    () if zone(met) => self.visit(parent, body, own, false),
                    () => None,
                };
                if let Some(visit) = visit {
                    queue(&mut self.visits, visit);
                }
            }
        }
    }

    pub fn transform(&self, body: BodyId) -> Option<(Vec3, Quat)> {
        let pose = self.world.bodies.get(body.handle())?.position();
        Some((back(pose.translation), Quat::from_array(pose.rotation.to_array())))
    }

    /// `transform`, blended between the last two steps by the time left over, so that motion does not judder above
    /// 60 Hz.
    pub fn smooth_transform(&self, body: BodyId) -> Option<(Vec3, Quat)> {
        let (position, rotation) = self.transform(body)?;
        let Some(was) = self.poses.get(&body.handle()) else { return Some((position, rotation)) };
        let (at, turned) = (back(was.translation), Quat::from_array(was.rotation.to_array()));
        Some((at.lerp(position, self.blend()), turned.slerp(rotation, self.blend())))
    }

    pub fn kind(&self, body: BodyId) -> Option<BodyKind> {
        let found = self.world.bodies.get(body.handle())?;
        Some(match () {
            () if found.is_dynamic() => BodyKind::Dynamic,
            () if found.is_kinematic() => BodyKind::Kinematic,
            () => BodyKind::Fixed,
        })
    }

    /// Not a cloth: rapier would take these and do nothing, or move only its frame.
    fn body(&mut self, body: BodyId) -> Option<&mut RigidBody> {
        self.world.bodies.get_mut(body.handle()).filter(|b| !b.is_soft_frame())
    }

    /// Puts it there at once, pushing nothing on the way.
    pub fn set_transform(&mut self, body: BodyId, position: Vec3, rotation: Quat) -> bool {
        // Or it would be seen to glide there.
        self.poses.remove(&body.handle());
        self.body(body).map(|b| b.set_position(pose(position, rotation), true)).is_some()
    }

    pub fn velocity(&self, body: BodyId) -> Option<Vec3> {
        Some(back(self.world.bodies.get(body.handle())?.linvel()))
    }

    pub fn set_velocity(&mut self, body: BodyId, velocity: Vec3) -> bool {
        self.body(body).map(|b| b.set_linvel(there(velocity), true)).is_some()
    }

    pub fn impulse(&mut self, body: BodyId, impulse: Vec3) -> bool {
        self.body(body).map(|b| b.apply_impulse(there(impulse), true)).is_some()
    }

    /// Sends a kinematic body to `position`, where the next step takes it.
    pub fn move_to(&mut self, body: BodyId, position: Vec3) -> bool {
        self.body(body).map(|b| b.set_next_kinematic_translation(there(position))).is_some()
    }

    /// Walks a kinematic body `by`, sliding along what it cannot pass and shoving what it can. It climbs no
    /// steps and feels no gravity but what is in `by`. Cloth does not stop it, but is pushed aside by the step.
    /// Returns whether it stands on something; `None` if there is no such body, it is a cloth or a zone, or it has
    /// no shape.
    pub fn move_character(&mut self, body: BodyId, by: Vec3, dt: f32) -> Option<bool> {
        let handle = body.handle();
        let found = self.world.bodies.get(handle).filter(|b| !b.is_soft_frame())?;
        // Not from where it is: moves made since the last step would be lost.
        let from = *found.next_position();
        let collider = self.world.colliders.get(*found.colliders().first()?).filter(|c| !zone(c))?;
        let (shape, mass, groups) = (collider.shared_shape().clone(), collider.mass(), collider.collision_groups());
        let controller = KinematicCharacterController { up: there(Vec3::Z), ..Default::default() };
        // Or a walker would be stopped by his own cape.
        let solid = |_: ColliderHandle, c: &Collider| c.deformable_mesh_ref().is_none() && !zone(c);
        let filter = QueryFilter::default().exclude_rigid_body(handle).groups(groups).predicate(&solid);
        let mut hits = Vec::new();
        let queries = self.world.query_pipeline_with_filter(filter);
        let moved = controller.move_shape(dt, &queries, &*shape, &from, there(by), |hit| hits.push(hit));
        if dt > 0.0 {
            let world = &mut self.world;
            let mut queries = world.broad_phase.as_query_pipeline_mut(
                world.narrow_phase.query_dispatcher(),
                &mut world.bodies,
                &mut world.colliders,
                filter,
            );
            controller.solve_character_collision_impulses(dt, &mut queries, &*shape, mass, &hits);
        }
        self.world.bodies[handle].set_next_kinematic_translation(from.translation + moved.translation);
        Some(moved.grounded)
    }

    /// The first body along `direction` within `max` units. A ray starting inside one hits it at 0.
    pub fn ray_cast(&self, origin: Vec3, direction: Vec3, max: f32) -> Option<Hit> {
        self.ray(origin, direction, max, &|_, c| !zone(c))
    }

    /// `ray_cast`, seeing only what is in one of the layers `meets`; what those things meet does not count.
    pub fn ray_cast_layers(&self, origin: Vec3, direction: Vec3, max: f32, meets: u32) -> Option<Hit> {
        self.ray(origin, direction, max, &|_, c| !zone(c) && c.collision_groups().memberships.bits() & meets != 0)
    }

    fn ray(
        &self,
        origin: Vec3,
        direction: Vec3,
        max: f32,
        seen: &dyn Fn(ColliderHandle, &Collider) -> bool,
    ) -> Option<Hit> {
        let ray = Ray::new(there(origin), there(direction.try_normalize()?));
        let filter = QueryFilter::default().predicate(&seen);
        let (collider, hit) = self.world.cast_ray_and_get_normal(&ray, max, true, filter)?;
        let body = BodyId::of(self.world.colliders.get(collider)?.parent()?);
        Some(Hit { body, distance: hit.time_of_impact, normal: back(hit.normal) })
    }

    /// The bodies in one of the layers `meets` that `shape` there would overlap, as of the last step, sorted by id;
    /// zones are not among them. A mesh counts by its surface: a shape wholly inside it misses.
    pub fn overlapping(&self, shape: Shape, position: Vec3, rotation: Quat, meets: u32) -> Vec<BodyId> {
        let seen = |_: ColliderHandle, c: &Collider| !zone(c) && c.collision_groups().memberships.bits() & meets != 0;
        let filter = QueryFilter::default().predicate(&seen);
        let shape = collider_shape(shape);
        let mut found: Vec<BodyId> = self
            .world
            .intersect_shape(pose(position, rotation), &*shape, filter)
            .filter_map(|(_, c)| c.parent().map(BodyId::of))
            .collect();
        found.sort_by_key(|b| b.0);
        found.dedup();
        found
    }
}

fn queue<T>(queue: &mut VecDeque<T>, item: T) {
    if queue.len() == CONTACTS {
        queue.pop_front();
    }
    queue.push_back(item);
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{vec2, vec3};

    fn floor(physics: &mut Physics) -> BodyId {
        let mut batch = Batch::default();
        batch.sheet(vec2(0.0, 0.0), 20.0, 4, Material::Ground, |_| (0.0, Vec3::ONE));
        physics.add_mesh(&batch).unwrap()
    }

    fn run(physics: &mut Physics, seconds: f32) {
        for _ in 0..(seconds / STEP) as usize {
            physics.step(STEP);
        }
    }

    fn walker(physics: &mut Physics, position: Vec3) -> BodyId {
        let shape = Shape::Capsule { half: 0.4, radius: 0.3 };
        physics.add(&Body { kind: BodyKind::Kinematic, shape, position, ..Default::default() })
    }

    #[test]
    fn a_ball_rests_on_a_mesh_and_starts_one_contact() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        let ground = floor(&mut physics);
        let ball = physics.add(&Body { position: vec3(5.0, 5.0, 2.0), ..Default::default() });
        run(&mut physics, 3.0);
        assert!((physics.transform(ball).unwrap().0.z - 0.5).abs() < 0.02);
        let first = physics.next_contact().unwrap();
        assert!(first.started && [first.a, first.b].contains(&ball) && [first.a, first.b].contains(&ground));
        assert!(physics.next_contact().is_none());
    }

    #[test]
    fn water_and_black_triangles_are_not_solid() {
        let mut batch = Batch::default();
        batch.sheet(vec2(0.0, 0.0), 1.0, 1, Material::Water, |_| (0.0, Vec3::ONE));
        batch.sheet(vec2(0.0, 0.0), 1.0, 1, Material::Ground, |_| (0.0, Vec3::ZERO));
        assert!(Physics::new(Vec3::ZERO).add_mesh(&batch).is_none());
    }

    #[test]
    fn a_character_stops_at_a_wall_and_climbs_nothing() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        floor(&mut physics);
        // Waist high.
        let wall = Body {
            kind: BodyKind::Fixed,
            shape: Shape::Block(vec3(0.5, 5.0, 0.5)),
            position: vec3(8.0, 5.0, 0.5),
            ..Default::default()
        };
        physics.add(&wall);
        let him = walker(&mut physics, vec3(5.0, 5.0, 0.72));
        physics.step(STEP);
        for _ in 0..180 {
            assert_eq!(physics.move_character(him, vec3(3.0, 0.0, -3.0) * STEP, STEP), Some(true));
            physics.step(STEP);
        }
        let at = physics.transform(him).unwrap().0;
        assert!((at.x - 7.2).abs() < 0.05 && (at.z - 0.71).abs() < 0.05, "{at}");
    }

    #[test]
    fn a_character_shoves_what_is_in_the_way() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        floor(&mut physics);
        let crate_ = Body {
            shape: Shape::Block(Vec3::splat(0.36)),
            position: vec3(7.0, 5.0, 0.36),
            density: 0.4,
            ..Default::default()
        };
        let crate_ = physics.add(&crate_);
        let him = walker(&mut physics, vec3(5.0, 5.0, 0.72));
        physics.step(STEP);
        for _ in 0..180 {
            physics.move_character(him, vec3(2.6, 0.0, -4.0) * STEP, STEP);
            physics.step(STEP);
        }
        let (him, crate_) = (physics.transform(him).unwrap().0, physics.transform(crate_).unwrap().0);
        assert!(crate_.x > 9.0 && him.x > 8.0, "{him} {crate_}");
    }

    #[test]
    fn a_ray_hits_at_the_right_distance_once_stepped() {
        let mut physics = Physics::new(Vec3::ZERO);
        let ball = Body { kind: BodyKind::Fixed, position: vec3(5.0, 0.0, 0.0), ..Default::default() };
        let ball = physics.add(&ball);
        assert!(physics.ray_cast(Vec3::ZERO, Vec3::X, 100.0).is_none(), "not there before a step");
        physics.step(STEP);
        let hit = physics.ray_cast(Vec3::ZERO, Vec3::X * 7.0, 100.0).unwrap();
        assert!(hit.body == ball && (hit.distance - 4.5).abs() < 1e-3 && hit.normal.x < -0.99);
        assert!(physics.ray_cast(Vec3::ZERO, Vec3::X, 4.0).is_none());
        assert!(physics.ray_cast(Vec3::ZERO, Vec3::ZERO, 4.0).is_none());
        assert!(physics.remove(ball) && !physics.remove(ball) && physics.transform(ball).is_none());
        assert!(physics.ray_cast(Vec3::ZERO, Vec3::X, 100.0).is_none());
    }

    /// A square of cloth with its first row along x, `down` hanging from it.
    fn square(physics: &mut Physics, corner: Vec3, down: Vec3) -> BodyId {
        physics.add_cloth(&Cloth { corner, across: Vec3::X, down, cols: 9, rows: 9, ..Default::default() })
    }

    fn points(physics: &Physics, cloth: BodyId) -> Vec<Vec3> {
        let (_, sheet) = physics.sheet(cloth).unwrap();
        sheet.particle_positions().map(back).collect()
    }

    fn asleep(physics: &Physics, cloth: BodyId) -> bool {
        physics.sheet(cloth).unwrap().1.is_sleeping()
    }

    #[test]
    fn hung_cloth_keeps_its_length_sleeps_and_wakes_when_let_go() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        let cloth = square(&mut physics, vec3(5.0, 5.0, 3.0), Vec3::NEG_Z);
        assert!(physics.hold(cloth, 0, 0, None) && physics.hold(cloth, 8, 0, None));
        run(&mut physics, 8.0);
        let low = physics.cloth_point(cloth, 4, 8).unwrap().z;
        assert!((low - 2.0).abs() < 0.1 && asleep(&physics, cloth), "{low}");
        assert_eq!(physics.kind(cloth), Some(BodyKind::Dynamic));
        assert!((physics.transform(cloth).unwrap().0.z - 2.5).abs() < 0.2);
        // A hold moves a sleeping cloth, and so does letting go.
        assert!(physics.move_hold(cloth, 0, 0, vec3(5.0, 5.0, 3.5)));
        run(&mut physics, 0.5);
        assert!((physics.cloth_point(cloth, 0, 0).unwrap().z - 3.5).abs() < 1e-3 && !asleep(&physics, cloth));
        run(&mut physics, 8.0);
        assert!(physics.release(cloth, 0, 0) && physics.release(cloth, 8, 0));
        run(&mut physics, 0.5);
        assert!(physics.cloth_point(cloth, 8, 0).unwrap().z < 2.5);
    }

    #[test]
    fn dropped_cloth_stays_on_a_ball_and_above_the_floor() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        let ground = floor(&mut physics);
        let ball = Body { kind: BodyKind::Fixed, position: vec3(5.0, 5.0, 0.5), ..Default::default() };
        let ball = physics.add(&ball);
        let cloth = square(&mut physics, vec3(4.5, 4.5, 1.5), Vec3::Y);
        run(&mut physics, 4.0);
        assert!(points(&physics, cloth).iter().all(|p| p.z > 0.0 && p.distance(vec3(5.0, 5.0, 0.5)) > 0.45));
        assert!(physics.cloth_point(cloth, 4, 4).unwrap().z > 0.9);
        let touched: Vec<_> = std::iter::from_fn(|| physics.next_contact()).map(|c| (c.a, c.b)).collect();
        assert!(touched.contains(&(cloth, ball)) || touched.contains(&(ball, cloth)), "{ground:?} {touched:?}");
        let hit = physics.ray_cast(vec3(5.0, 5.0, 3.0), Vec3::NEG_Z, 9.0).unwrap();
        assert_eq!(hit.body, cloth);
    }

    /// How often the threads of one cloth go through the weave of the other.
    fn pierced(physics: &Physics, cloths: [BodyId; 2]) -> usize {
        let sheets = cloths.map(|c| {
            let mut batch = Batch::default();
            physics.draw_cloth(c, &mut batch, Vec3::ONE, Material::Cloth);
            let front = batch.indices.len() / 2;
            let corner = |i: &u32| batch.vertices[*i as usize].pos;
            let triangles: Vec<[Vec3; 3]> =
                batch.indices[..front].as_chunks::<3>().0.iter().map(|t| t.each_ref().map(corner)).collect();
            triangles
        });
        let through = |[a, b, c]: [Vec3; 3], from: Vec3, to: Vec3| {
            let normal = (b - a).cross(c - a);
            let (near, far) = ((from - a).dot(normal), (to - a).dot(normal));
            let at = from + (to - from) * (near / (near - far));
            let inside = [(a, b), (b, c), (c, a)].iter().all(|&(p, q)| (q - p).cross(at - p).dot(normal) >= 0.0);
            near * far < 0.0 && inside
        };
        let one_way = |threads: &[[Vec3; 3]], weave: &[[Vec3; 3]]| {
            let sides = threads.iter().flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]);
            sides.map(|(a, b)| weave.iter().filter(|&&t| through(t, a, b)).count()).sum::<usize>()
        };
        one_way(&sheets[0], &sheets[1]) + one_way(&sheets[1], &sheets[0])
    }

    #[test]
    fn a_cloth_pulled_through_another_comes_free_of_it() {
        for speed in [1.0, 2.0, 4.0] {
            let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
            let cloths = [5.0, 5.8].map(|y| square(&mut physics, vec3(5.0, y, 3.0), Vec3::NEG_Z));
            for cloth in cloths {
                assert!(physics.hold(cloth, 0, 0, None) && physics.hold(cloth, 8, 0, None));
            }
            // There and back.
            for i in 0..(3.2 / speed / STEP) as usize {
                let y = 6.6 - (1.6 - i as f32 * speed * STEP).abs();
                assert!(physics.move_hold(cloths[0], 0, 0, vec3(5.0, y, 3.0)));
                assert!(physics.move_hold(cloths[0], 8, 0, vec3(6.0, y, 3.0)));
                physics.step(STEP);
            }
            run(&mut physics, 5.0);
            assert_eq!(pierced(&physics, cloths), 0, "{speed}");
        }
    }

    #[test]
    fn large_cloths_lie_close_on_one_another() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        floor(&mut physics);
        let sheet = |z: f32| Cloth {
            corner: vec3(5.0, 5.0, z),
            across: Vec3::X * 3.0,
            down: Vec3::Y * 3.0,
            cols: 12,
            rows: 12,
            ..Default::default()
        };
        let [low, high] = [0.4, 0.8].map(|z| physics.add_cloth(&sheet(z)));
        run(&mut physics, 4.0);
        let gap = physics.cloth_point(high, 6, 6).unwrap().z - physics.cloth_point(low, 6, 6).unwrap().z;
        assert!(gap > 0.05 && gap < 0.15, "{gap}");
    }

    #[test]
    fn a_cape_follows_its_walker_and_falls_when_he_is_gone() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        floor(&mut physics);
        let him = walker(&mut physics, vec3(3.0, 5.0, 0.72));
        // Behind his shoulders, and walked into when he turns back.
        let cape =
            Cloth { corner: vec3(2.65, 4.6, 1.3), across: Vec3::Y * 0.8, cols: 9, rows: 9, ..Default::default() };
        let cape = physics.add_cloth(&cape);
        assert!(physics.hold(cape, 0, 0, Some(him)) && physics.hold(cape, 8, 0, Some(him)));
        physics.step(STEP);
        for (way, frames) in [(1.0, 180), (-1.0, 90)] {
            let start = physics.transform(him).unwrap().0.x;
            for _ in 0..frames {
                physics.move_character(him, vec3(2.0 * way, 0.0, -3.0) * STEP, STEP).unwrap();
                physics.step(STEP);
            }
            physics.step(STEP);
            let gone = (physics.transform(him).unwrap().0.x - start) * way;
            assert!((gone - 2.0 * frames as f32 * STEP).abs() < 0.1, "{gone}");
            let top = physics.cloth_point(cape, 0, 0).unwrap();
            assert!(top.distance(physics.transform(him).unwrap().0) < 0.9, "{top}");
        }
        assert!(points(&physics, cape).iter().all(|p| p.z > 0.0 && p.is_finite()));
        assert!(physics.remove(him));
        run(&mut physics, 4.0);
        assert!(points(&physics, cape).iter().all(|p| p.z < 0.3), "{:?}", points(&physics, cape));
    }

    #[test]
    fn wind_moves_every_cloth_downwind_and_no_body() {
        let mut physics = Physics::new(vec3(0.0, 0.0, -9.81));
        let ball = physics.add(&Body { kind: BodyKind::Dynamic, position: vec3(9.0, 9.0, 9.0), ..Default::default() });
        let flags = [0.0, 3.0].map(|x| square(&mut physics, vec3(x, 0.0, 3.0), Vec3::NEG_Z));
        for flag in flags {
            physics.hold(flag, 0, 0, None);
            physics.hold(flag, 8, 0, None);
        }
        run(&mut physics, 8.0);
        assert!(flags.iter().all(|&f| asleep(&physics, f)));
        physics.wind = vec3(0.0, 6.0, 0.0);
        run(&mut physics, 2.0);
        assert!(flags.iter().all(|&f| physics.cloth_point(f, 4, 8).unwrap().y > 0.4));
        assert!(physics.transform(ball).unwrap().0.y == 9.0);
    }

    #[test]
    fn a_cloth_is_no_body_to_set_and_is_removed_once() {
        let mut physics = Physics::new(Vec3::ZERO);
        let ball = physics.add(&Body::default());
        let cloth = square(&mut physics, Vec3::ZERO, Vec3::Y);
        let other = square(&mut physics, Vec3::Z, Vec3::Y);
        assert!(!physics.set_transform(cloth, Vec3::ONE, Quat::IDENTITY) && !physics.set_velocity(cloth, Vec3::X));
        assert!(!physics.impulse(cloth, Vec3::X) && !physics.move_to(cloth, Vec3::X));
        assert!(physics.move_character(cloth, Vec3::X, STEP).is_none());
        assert!(
            !physics.hold(cloth, 9, 0, None) && !physics.hold(cloth, 0, 9, None) && !physics.hold(ball, 0, 0, None)
        );
        assert!(!physics.hold(cloth, 0, 0, Some(other)) && !physics.hold(cloth, 0, 0, Some(cloth)));
        assert!(!physics.hold(cloth, 0, 0, Some(BodyId(12345))) && !physics.move_hold(cloth, 0, 0, Vec3::X));
        assert!(physics.hold(cloth, 0, 0, Some(ball)) && !physics.move_hold(cloth, 0, 0, Vec3::X));
        assert!(physics.cloth_point(cloth, 9, 0).is_none() && physics.cloth_point(ball, 0, 0).is_none());

        let mut batch = Batch::default();
        assert!(physics.draw_cloth(cloth, &mut batch, Vec3::ONE, Material::Cloth));
        assert!(!physics.draw_cloth(ball, &mut batch, Vec3::ONE, Material::Cloth));
        let (front, hind) = batch.vertices.split_at(81);
        assert!(front.iter().zip(hind).all(|(a, b)| a.normal == -b.normal && (a.normal.length() - 1.0).abs() < 1e-5));
        assert_eq!(batch.indices.len(), 2 * 8 * 8 * 6);

        assert!(physics.remove(cloth) && !physics.remove(cloth) && physics.world.soft_bodies.len() == 1);
        assert!(
            physics.cloth_point(cloth, 0, 0).is_none()
                && !physics.draw_cloth(cloth, &mut batch, Vec3::ONE, Material::Cloth)
        );
        physics.step(STEP);
    }

    #[test]
    fn a_walker_is_not_stopped_by_cloth() {
        let mut physics = Physics::new(Vec3::ZERO);
        let him = walker(&mut physics, vec3(5.0, 3.0, 1.0));
        square(&mut physics, vec3(4.5, 5.0, 1.5), Vec3::NEG_Z);
        physics.step(STEP);
        // Right through it in one move: only a later step parts it.
        physics.move_character(him, Vec3::Y * 4.0, STEP);
        physics.step(STEP);
        assert!((physics.transform(him).unwrap().0.y - 7.0).abs() < 1e-3);
    }

    const DOWN: Vec3 = vec3(0.0, 0.0, -9.81);

    fn block(physics: &mut Physics, kind: BodyKind, position: Vec3, half: Vec3) -> BodyId {
        physics.add(&Body { kind, position, shape: Shape::Block(half), ..Default::default() })
    }

    /// A bar from x = 0 to 2, hung on the world at its near end.
    fn arm(physics: &mut Physics, axis: Vec3, limits: Option<[f32; 2]>) -> (BodyId, JointId) {
        let arm = block(physics, BodyKind::Dynamic, vec3(1.0, 0.0, 0.0), vec3(1.0, 0.1, 0.1));
        let joint = Joint { body: arm, to: None, kind: JointKind::Hinge(axis), at: Vec3::ZERO, limits };
        (arm, physics.join(&joint).unwrap())
    }

    #[test]
    fn a_hinge_turns_about_its_point_the_right_way_and_within_limits() {
        let mut physics = Physics::new(DOWN);
        // About +y, right-handed, +x goes down: gravity turns it the positive way.
        let (arm, _) = arm(&mut physics, Vec3::Y, Some([-0.2, 0.5]));
        run(&mut physics, 4.0);
        let (at, turned) = physics.transform(arm).unwrap();
        let angle = turned.to_scaled_axis().y;
        assert!((angle - 0.5).abs() < 0.03, "{angle}");
        assert!((at.length() - 1.0).abs() < 0.02 && at.z < -0.4, "{at}");
    }

    #[test]
    fn a_motor_reaches_a_speed_and_a_position_under_load_and_no_further_than_its_force() {
        let mut physics = Physics::new(DOWN);
        let (arm, joint) = arm(&mut physics, Vec3::Y, None);
        let angle = |physics: &Physics| physics.transform(arm).unwrap().1.to_scaled_axis().y;
        let motor = |goal, force| Some(Motor { goal, force });
        assert!(physics.set_motor(joint, motor(Goal::Position(-1.0), 100.0)));
        run(&mut physics, 3.0);
        assert!((angle(&physics) + 1.0).abs() < 0.05, "{}", angle(&physics));
        // Asleep by now, and woken.
        assert!(physics.set_motor(joint, motor(Goal::Speed(1.0), 100.0)));
        run(&mut physics, 0.5);
        assert!((angle(&physics) + 0.5).abs() < 0.05, "{}", angle(&physics));
        // Too weak to hold it up, and then none at all.
        for weak in [motor(Goal::Position(-1.0), 0.01), None] {
            assert!(physics.set_motor(joint, weak));
            run(&mut physics, 0.5);
            assert!(angle(&physics) > 0.0, "{}", angle(&physics));
        }
    }

    #[test]
    fn a_slow_motor_does_not_fall_asleep() {
        let mut physics = Physics::new(DOWN);
        let lift = block(&mut physics, BodyKind::Dynamic, Vec3::ZERO, Vec3::splat(0.5));
        let joint = Joint { body: lift, to: None, kind: JointKind::Slider(Vec3::Z), at: Vec3::ZERO, limits: None };
        let joint = physics.join(&joint).unwrap();
        assert!(physics.set_motor(joint, Some(Motor { goal: Goal::Speed(0.05), force: 100.0 })));
        run(&mut physics, 10.0);
        let (at, turned) = physics.transform(lift).unwrap();
        assert!((at - vec3(0.0, 0.0, 0.5)).length() < 0.05 && turned.angle_between(Quat::IDENTITY) < 0.01, "{at}");
    }

    #[test]
    fn a_ball_joint_holds_its_point_between_two_bodies() {
        let mut physics = Physics::new(DOWN);
        let post = block(&mut physics, BodyKind::Fixed, Vec3::ZERO, Vec3::splat(0.5));
        // Overlapping the post, which it does not collide with.
        let weight = physics.add(&Body { position: vec3(0.8, 0.0, 0.0), ..Default::default() });
        let joint = Joint { body: weight, to: Some(post), kind: JointKind::Ball, at: Vec3::ZERO, limits: None };
        physics.join(&joint).unwrap();
        run(&mut physics, 0.4);
        let (at, _) = physics.transform(weight).unwrap();
        assert!((at.length() - 0.8).abs() < 0.02 && at.z < -0.3, "{at}");
        assert!(physics.next_contact().is_none());
    }

    #[test]
    fn joining_keeps_bodies_turned_differently_as_they_are() {
        for kind in [JointKind::Fixed, JointKind::Hinge(vec3(1.0, 2.0, 3.0)), JointKind::Slider(Vec3::NEG_X)] {
            let mut physics = Physics::new(Vec3::ZERO);
            let poses = [(Vec3::ZERO, vec3(0.3, -1.2, 0.5)), (vec3(2.0, 1.0, 0.0), vec3(2.0, 0.4, -0.7))];
            let ids = poses.map(|(position, turn)| {
                physics.add(&Body { position, rotation: Quat::from_scaled_axis(turn), ..Default::default() })
            });
            let at = vec3(1.0, 0.0, 1.0);
            let limits = matches!(kind, JointKind::Hinge(_) | JointKind::Slider(_)).then_some([0.0, 0.0]);
            physics.join(&Joint { body: ids[0], to: Some(ids[1]), kind, at, limits }).unwrap();
            run(&mut physics, 1.0);
            for (id, (position, turn)) in ids.into_iter().zip(poses) {
                let (now, turned) = physics.transform(id).unwrap();
                let turn = turned.angle_between(Quat::from_scaled_axis(turn));
                assert!(now.distance(position) < 0.01 && turn < 0.01, "{kind:?} {now} {turn}");
            }
        }
    }

    #[test]
    fn a_world_joint_cannot_be_hit_and_bad_or_stale_joints_are_refused() {
        let mut physics = Physics::new(Vec3::ZERO);
        let ball = physics.add(&Body { position: vec3(3.0, 0.0, 0.0), ..Default::default() });
        let cloth = square(&mut physics, Vec3::Z, Vec3::Y);
        let good = Joint { body: ball, to: None, kind: JointKind::Hinge(Vec3::Z), at: Vec3::ZERO, limits: None };
        for bad in [
            Joint { body: BodyId(12345), ..good },
            Joint { to: Some(BodyId(12345)), ..good },
            Joint { to: Some(ball), ..good },
            Joint { body: cloth, ..good },
            Joint { to: Some(cloth), ..good },
            Joint { kind: JointKind::Hinge(Vec3::ZERO), ..good },
            Joint { kind: JointKind::Slider(Vec3::NAN), ..good },
            Joint { at: Vec3::INFINITY, ..good },
            Joint { limits: Some([1.0, -1.0]), ..good },
            Joint { limits: Some([0.0, f32::NAN]), ..good },
            Joint { limits: Some([0.0, 4.0]), ..good },
            Joint { kind: JointKind::Ball, limits: Some([0.0, 1.0]), ..good },
        ] {
            assert!(physics.join(&bad).is_none(), "{bad:?}");
        }
        assert_eq!(physics.world.bodies.len(), 2, "nothing made for a refused joint");
        let hinge = physics.join(&good).unwrap();
        let fixed = physics.join(&Joint { kind: JointKind::Fixed, ..good }).unwrap();
        physics.step(STEP);
        assert!(physics.ray_cast(vec3(0.0, 0.0, -5.0), Vec3::Z, 4.0).is_none() && physics.next_contact().is_none());
        let motor = Some(Motor { goal: Goal::Speed(1.0), force: 1.0 });
        assert!(!physics.set_motor(fixed, motor));
        assert!(!physics.set_motor(hinge, Some(Motor { goal: Goal::Speed(f32::NAN), force: 1.0 })));
        assert!(!physics.set_motor(hinge, Some(Motor { goal: Goal::Position(0.0), force: -1.0 })));
        assert!(physics.unjoin(fixed) && !physics.unjoin(fixed) && physics.set_motor(hinge, motor));
        assert!(physics.remove(ball) && !physics.set_motor(hinge, motor) && !physics.unjoin(hinge));
        // Its slot taken again, the old id still names nothing.
        let ball = physics.add(&Body::default());
        let again = physics.join(&Joint { body: ball, ..good }).unwrap();
        assert!(again != hinge && again != fixed && !physics.unjoin(hinge) && physics.unjoin(again));
    }

    fn visits(physics: &mut Physics) -> Vec<(BodyId, BodyId, bool)> {
        std::iter::from_fn(|| physics.next_visit()).map(|v| (v.zone, v.body, v.entered)).collect()
    }

    fn zone_at(physics: &mut Physics, position: Vec3, half: f32) -> BodyId {
        physics.add_zone(Shape::Block(Vec3::splat(half)), position, Quat::IDENTITY)
    }

    #[test]
    fn a_zone_tells_of_each_who_passes_and_touches_nothing() {
        let fall = |zoned: bool| {
            let mut physics = Physics::new(DOWN);
            let ground = floor(&mut physics);
            let ball = physics.add(&Body { position: vec3(5.0, 5.0, 6.0), restitution: 0.3, ..Default::default() });
            // In the air, and one on the ground that also holds floor and the other zone.
            let zones =
                zoned.then(|| [(3.0, 0.5), (0.0, 1.5)].map(|(z, h)| zone_at(&mut physics, vec3(5.0, 5.0, z), h)));
            let mut path = Vec::new();
            for _ in 0..240 {
                physics.step(STEP);
                path.push(physics.transform(ball).unwrap());
            }
            (physics, ball, ground, zones, path)
        };
        let (mut physics, ball, ground, zones, path) = fall(true);
        let [high, low] = zones.unwrap();
        let (mut bare, .., alone) = fall(false);
        assert_eq!(path, alone);
        assert_eq!(visits(&mut physics), [(high, ball, true), (high, ball, false), (low, ball, true)]);
        let contacts =
            |p: &mut Physics| std::iter::from_fn(|| p.next_contact()).map(|c| (c.a, c.b)).collect::<Vec<_>>();
        assert_eq!(contacts(&mut physics), contacts(&mut bare));
        // Rays, shapes and walkers pass it by.
        assert_eq!(physics.ray_cast(vec3(5.0, 5.0, 9.0), Vec3::NEG_Z, 20.0).unwrap().body, ball);
        assert!(physics.overlapping(Shape::Ball(0.2), vec3(5.0, 5.0, 3.0), Quat::IDENTITY, u32::MAX).is_empty());
        assert!(physics.move_character(high, Vec3::X, STEP).is_none());

        // Removed with the body inside, then nothing more.
        assert!(physics.remove(ball));
        assert_eq!(visits(&mut physics), [(low, ball, false)]);
        physics.step(STEP);
        assert!(visits(&mut physics).is_empty() && physics.next_contact().is_none());

        // Moved onto a sleeping body, and removed with it inside.
        let other = physics.add(&Body { position: vec3(12.0, 12.0, 0.5), ..Default::default() });
        run(&mut physics, 4.0);
        assert!(physics.world.bodies[other.handle()].is_sleeping() && visits(&mut physics).is_empty());
        assert!(physics.move_to(high, vec3(12.0, 12.0, 0.5)));
        run(&mut physics, 0.1);
        assert_eq!(visits(&mut physics), [(high, other, true)]);
        assert!(physics.set_transform(high, vec3(2.0, 2.0, 9.0), Quat::IDENTITY));
        physics.step(STEP);
        assert_eq!(visits(&mut physics), [(high, other, false)]);
        assert!(physics.set_transform(high, vec3(12.0, 12.0, 0.5), Quat::IDENTITY));
        physics.step(STEP);
        assert_eq!(visits(&mut physics), [(high, other, true)]);
        assert!(physics.remove(high));
        assert_eq!(visits(&mut physics), [(high, other, false)]);
        physics.step(STEP);
        assert!(visits(&mut physics).is_empty() && physics.remove(ground));
    }

    #[test]
    fn zones_and_shapes_notice_cloth_and_layers_part_it() {
        let mut physics = Physics::new(DOWN);
        let ground = floor(&mut physics);
        let area = zone_at(&mut physics, vec3(5.5, 5.5, 0.0), 1.0);
        let cloth = square(&mut physics, vec3(5.0, 5.0, 2.0), Vec3::Y);
        run(&mut physics, 3.0);
        assert_eq!(visits(&mut physics), [(area, cloth, true)]);
        let found = physics.overlapping(Shape::Ball(0.3), vec3(5.5, 5.5, 0.0), Quat::IDENTITY, u32::MAX);
        assert_eq!(found, [ground, cloth]);
        assert!(physics.remove(cloth));
        assert_eq!(visits(&mut physics), [(area, cloth, false)]);

        // Lying asleep on the floor, then no longer of one layer with it.
        let cloth = square(&mut physics, vec3(9.0, 9.0, 0.2), Vec3::Y);
        run(&mut physics, 6.0);
        assert!(asleep(&physics, cloth));
        assert!(physics.set_layers(cloth, 2, 2) && physics.set_layers(ground, 1, 1));
        run(&mut physics, 1.0);
        assert!(points(&physics, cloth).iter().all(|p| p.z < -1.0));

        // Two cloths of layers apart fall through one another.
        let [low, high] = [1.0, 2.0].map(|z| square(&mut physics, vec3(2.0, 2.0, z), Vec3::Y));
        assert!(physics.set_layers(low, 4, 4) && physics.set_layers(high, 8, 8));
        for col in [0, 8] {
            assert!(physics.hold(low, col, 0, None) && physics.hold(low, col, 8, None));
        }
        run(&mut physics, 3.0);
        assert!(points(&physics, high).iter().all(|p| p.z < -1.0));
    }

    #[test]
    fn layers_part_bodies_walkers_rays_and_zones() {
        let mut physics = Physics::new(DOWN);
        let ground = floor(&mut physics);
        let [ball, ghost] =
            [5.0, 9.0].map(|x| physics.add(&Body { position: vec3(x, 5.0, 1.0), ..Default::default() }));
        assert!(physics.set_layers(ground, 1, 1) && physics.set_layers(ghost, 2, 2));
        assert!(!physics.set_layers(BodyId(12345), 1, 1));
        run(&mut physics, 3.0);
        assert!((physics.transform(ball).unwrap().0.z - 0.5).abs() < 0.02);
        assert!(physics.transform(ghost).unwrap().0.z < -5.0);

        // Asleep on the floor until it stops meeting it.
        assert!(physics.world.bodies[ball.handle()].is_sleeping());
        assert!(physics.set_layers(ball, 2, 2));
        run(&mut physics, 0.5);
        assert!(physics.transform(ball).unwrap().0.z < 0.0);

        let mut physics = Physics::new(Vec3::ZERO);
        let wall = block(&mut physics, BodyKind::Fixed, vec3(2.0, 0.0, 0.0), vec3(0.2, 2.0, 2.0));
        let [stopped, through] = [0.0, 1.0].map(|y| walker(&mut physics, vec3(0.0, y, 0.0)));
        // Of the walkers' layer, but not one that meets theirs: each must meet the other.
        assert!(
            physics.set_layers(wall, 4, 1) && physics.set_layers(stopped, 1, 4) && physics.set_layers(through, 2, 4)
        );
        physics.step(STEP);
        for him in [stopped, through] {
            physics.move_character(him, Vec3::X * 4.0, STEP);
        }
        physics.step(STEP);
        assert!(physics.transform(stopped).unwrap().0.x < 2.0 && physics.transform(through).unwrap().0.x > 3.9);

        // A ray goes by what a thing is, not by what it meets.
        let from = vec3(2.0, 0.0, 9.0);
        assert_eq!(physics.ray_cast_layers(from, Vec3::NEG_Z, 20.0, 4).unwrap().body, wall);
        assert!(physics.ray_cast_layers(from, Vec3::NEG_Z, 20.0, 1).is_none());
        assert_eq!(physics.ray_cast(from, Vec3::NEG_Z, 20.0).unwrap().body, wall);

        let area = zone_at(&mut physics, vec3(8.0, 0.0, 0.0), 1.0);
        let body = physics.add(&Body { position: vec3(8.0, 0.0, 0.0), ..Default::default() });
        physics.step(STEP);
        assert_eq!(visits(&mut physics), [(area, body, true)]);
        assert!(physics.set_layers(area, 1, 2) && physics.set_layers(body, 4, u32::MAX));
        physics.step(STEP);
        assert_eq!(visits(&mut physics), [(area, body, false)]);
        assert!(physics.set_layers(body, 2, u32::MAX));
        physics.step(STEP);
        assert_eq!(visits(&mut physics), [(area, body, true)]);
    }

    #[test]
    fn overlapping_finds_what_a_shape_would_in_order_of_id() {
        let mut physics = Physics::new(Vec3::ZERO);
        let near = [1.0, 0.0, 9.0].map(|x| physics.add(&Body { position: vec3(x, 0.0, 0.0), ..Default::default() }));
        assert!(physics.set_layers(near[1], 2, 0));
        let ask = |p: &Physics, at, meets| p.overlapping(Shape::Ball(1.0), at, Quat::IDENTITY, meets);
        assert!(ask(&physics, Vec3::ZERO, u32::MAX).is_empty(), "not there before a step");
        physics.step(STEP);
        assert_eq!(ask(&physics, Vec3::ZERO, u32::MAX), [near[0], near[1]]);
        assert_eq!(ask(&physics, Vec3::ZERO, 2), [near[0], near[1]]);
        assert_eq!(ask(&physics, Vec3::ZERO, 4), [near[0]]);
        assert!(ask(&physics, vec3(5.0, 0.0, 0.0), u32::MAX).is_empty());
    }

    #[test]
    fn smooth_is_between_the_last_two_steps_and_does_not_smear_a_teleport() {
        let mut physics = Physics::new(Vec3::ZERO);
        let ball = physics.add(&Body::default());
        let wall = block(&mut physics, BodyKind::Fixed, vec3(9.0, 9.0, 0.0), Vec3::ONE);
        physics.set_velocity(ball, Vec3::X * 6.0);
        let cloth = square(&mut physics, vec3(0.0, 5.0, 0.0), Vec3::Y);
        physics.wind = vec3(0.0, 0.0, 9.0);
        physics.step(STEP);
        physics.step(STEP * 1.5);
        let x = |p: &Physics| p.smooth_transform(ball).unwrap().0.x;
        let now = physics.transform(ball).unwrap().0.x;
        assert!((now - 0.2).abs() < 1e-4 && (x(&physics) - 0.15).abs() < 1e-3, "{now} {}", x(&physics));
        assert_eq!(physics.smooth_transform(wall), physics.transform(wall));

        let drawn = |smooth: bool, p: &Physics| {
            let mut b = Batch::default();
            let draw = if smooth { Physics::draw_cloth_smooth } else { Physics::draw_cloth };
            assert!(draw(p, cloth, &mut b, Vec3::ONE, Material::Cloth));
            b.vertices.iter().map(|v| v.pos.z).sum::<f32>()
        };
        let (smooth, last) = (drawn(true, &physics), drawn(false, &physics));
        assert!(smooth > 0.0 && smooth < last, "{smooth} {last}");

        assert!(physics.set_transform(ball, Vec3::Z * 7.0, Quat::IDENTITY));
        assert_eq!(physics.smooth_transform(ball), physics.transform(ball));
        assert!(physics.remove(ball) && physics.smooth_transform(ball).is_none());
        assert!(
            physics.remove(cloth)
                && !physics.draw_cloth_smooth(cloth, &mut Batch::default(), Vec3::ONE, Material::Cloth)
        );
    }

    #[test]
    fn frame_rate_does_not_change_how_far_things_get() {
        let after_a_second = |hz: u32| {
            let mut physics = Physics::new(Vec3::ZERO);
            let ball = physics.add(&Body::default());
            physics.set_velocity(ball, Vec3::X);
            let him = walker(&mut physics, vec3(0.0, 9.0, 0.0));
            for _ in 0..hz {
                physics.move_character(him, Vec3::X / hz as f32, 1.0 / hz as f32);
                physics.step(1.0 / hz as f32);
            }
            // Any move after the last step is taken by one more.
            physics.step(STEP);
            (physics.transform(ball).unwrap().0.x, physics.transform(him).unwrap().0.x)
        };
        let (slow, fast) = (after_a_second(60), after_a_second(144));
        assert!((slow.0 - fast.0).abs() < 0.03 && (slow.1 - 1.0).abs() < 1e-3 && (fast.1 - 1.0).abs() < 1e-3);
    }
}
