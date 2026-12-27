//! Rigid bodies over rapier: z is up and lengths are the world's units.
//!
//! Scene queries (`ray_cast`, `move_character`) see the world as of the last `step`: a body added or moved since
//! is not found there until the next one, and before the first step nothing is.
//! shortcut: bodies are not interpolated between steps, so motion can judder above 60 Hz.
use crate::mesh::{Batch, Material};
use glam::{Quat, Vec3};
use rapier3d::control::KinematicCharacterController;
use rapier3d::prelude::*;
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, channel};

/// Seconds of one simulation step.
pub const STEP: f32 = 1.0 / 60.0;
/// A stall is not caught up with beyond this.
const BACKLOG: f32 = 0.25;
/// Contacts kept for a caller who does not read them; the oldest go first.
const CONTACTS: usize = 1024;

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

/// Two bodies began or stopped touching.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: BodyId,
    pub b: BodyId,
    pub started: bool,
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

fn touchy(collider: ColliderBuilder) -> ColliderBuilder {
    collider.active_events(ActiveEvents::COLLISION_EVENTS).active_collision_types(ActiveCollisionTypes::all())
}

pub struct Physics {
    /// Everything rapier holds, for what is not wrapped here.
    pub world: PhysicsWorld,
    backlog: f32,
    contacts: VecDeque<Contact>,
}

impl Physics {
    pub fn new(gravity: Vec3) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = there(gravity);
        world.integration_parameters.dt = STEP;
        Self { world, backlog: 0.0, contacts: VecDeque::new() }
    }

    /// Lets `dt` seconds pass, in whole steps of `STEP`; what is left over is kept for next time.
    pub fn step(&mut self, dt: f32) {
        self.backlog = (self.backlog + dt.max(0.0)).min(BACKLOG);
        // The slack keeps rounding from losing a step.
        while self.backlog >= STEP - 1e-5 {
            self.backlog -= STEP;
            self.advance();
        }
    }

    fn advance(&mut self) {
        let (collisions, inbox): (_, Receiver<CollisionEvent>) = channel();
        let events = ChannelEventCollector::new(collisions, channel().0, channel().0);
        self.world.step_with_events(&(), &events);
        for event in inbox.try_iter() {
            let body = |c: ColliderHandle| self.world.colliders.get(c)?.parent().map(BodyId::of);
            let (Some(a), Some(b)) = (body(event.collider1()), body(event.collider2())) else { continue };
            if self.contacts.len() == CONTACTS {
                self.contacts.pop_front();
            }
            self.contacts.push_back(Contact { a, b, started: event.started() });
        }
    }

    pub fn next_contact(&mut self) -> Option<Contact> {
        self.contacts.pop_front()
    }

    pub fn add(&mut self, body: &Body) -> BodyId {
        let builder = match body.kind {
            BodyKind::Fixed => RigidBodyBuilder::fixed(),
            BodyKind::Dynamic => RigidBodyBuilder::dynamic(),
            BodyKind::Kinematic => RigidBodyBuilder::kinematic_position_based(),
        };
        let collider = match body.shape {
            Shape::Ball(radius) => ColliderBuilder::ball(radius),
            Shape::Block(half) => ColliderBuilder::cuboid(half.x, half.y, half.z),
            Shape::Capsule { half, radius } => ColliderBuilder::capsule_z(half, radius),
        };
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

    /// False if there is no such body, as with all that follows.
    pub fn remove(&mut self, body: BodyId) -> bool {
        self.world.remove_body(body.handle()).is_some()
    }

    pub fn transform(&self, body: BodyId) -> Option<(Vec3, Quat)> {
        let pose = self.world.bodies.get(body.handle())?.position();
        Some((back(pose.translation), Quat::from_array(pose.rotation.to_array())))
    }

    fn body(&mut self, body: BodyId) -> Option<&mut RigidBody> {
        self.world.bodies.get_mut(body.handle())
    }

    /// Puts it there at once, pushing nothing on the way.
    pub fn set_transform(&mut self, body: BodyId, position: Vec3, rotation: Quat) -> bool {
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
}
