//! Metres, seconds and kilograms. K is an opaque key owned by the caller.
use glam::{Mat4, Quat, Vec3};
use rapier3d::prelude::{
    ColliderBuilder as Shape, ColliderHandle, PhysicsWorld, Pose, RigidBodyBuilder as Body,
    RigidBodyHandle, Rotation, SharedShape, Vector,
};
const STEP: f32 = 1. / 120.;
const KINEMATIC: u128 = 1;
use rapier3d::{
    dynamics::{SoftBodySet, SoftBodyTearEvent},
    prelude::{ActiveEvents, ColliderSet, CollisionEvent, ContactPair, EventHandler, RigidBodySet},
};
// Fast contacts can begin and end inside one CCD step. Collect the impulse
// while the solver still owns the manifold.
#[derive(Default)]
struct Impacts(std::sync::Mutex<Vec<(ColliderHandle, ColliderHandle, f32)>>);
impl EventHandler for Impacts {
    fn handle_collision_event(
        &self,
        _: &RigidBodySet,
        _: &ColliderSet,
        _: CollisionEvent,
        _: Option<&ContactPair>,
    ) {
    }
    fn handle_contact_force_event(
        &self,
        dt: f32,
        _: &RigidBodySet,
        _: &ColliderSet,
        p: &ContactPair,
        force: f32,
    ) {
        if force * dt >= 0.015 {
            self.0
                .lock()
                .unwrap()
                .push((p.collider1, p.collider2, force * dt));
        }
    }
    fn handle_soft_body_tear_event(&self, _: &SoftBodySet, _: &SoftBodyTearEvent) {}
}
fn vector(v: Vec3) -> Vector {
    Vector::from_array(v.to_array())
}
fn xyz(v: Vector) -> Vec3 {
    Vec3::from_array(v.to_array())
}
fn pose(m: Mat4) -> Pose {
    Pose::from_parts(
        vector(m.w_axis.truncate()),
        Rotation::from_array(Quat::from_mat4(&m).normalize().to_array()),
    )
}

#[derive(Clone, Copy)]
pub enum Geometry {
    Sphere(f32),
    Cylinder(f32, f32),
    Capsule(f32, f32),
    Box(f32, f32, f32),
}
#[derive(Clone, Copy)]
pub struct Material {
    pub geometry: Geometry,
    pub offset: Vec3,
    pub mass: f32,
    pub restitution: f32,
}
impl Material {
    fn build(self) -> Shape {
        match self.geometry {
            Geometry::Sphere(r) => Shape::ball(r),
            Geometry::Cylinder(h, r) => Shape::cylinder(h, r),
            Geometry::Capsule(h, r) => Shape::capsule_y(h, r),
            Geometry::Box(x, y, z) => Shape::cuboid(x, y, z),
        }
        .translation(vector(self.offset))
        .mass(self.mass)
        .friction(0.68)
        .restitution(self.restitution)
    }
}
pub struct Contact<K> {
    pub key: K,
    pub at: Vec3,
    pub impulse: f32,
    pub kinematic_direction: Option<Vec3>,
}
struct Free<K> {
    id: K,
    body: RigidBodyHandle,
    collider: ColliderHandle,
}
struct Block {
    handle: ColliderHandle,
    half: Vec3,
}
struct Joint {
    target: Vec3,
    handle: RigidBodyHandle,
    shape: ColliderHandle,
    r: f32,
}

pub struct World<K> {
    world: PhysicsWorld,
    free: Vec<Free<K>>,
    blocks: Vec<Block>,
    joints: Vec<Joint>,
    remainder: f32,
}
impl<K> Default for World<K> {
    fn default() -> Self {
        let mut world = PhysicsWorld::default();
        world.integration_parameters.dt = STEP;
        world.integration_parameters.max_ccd_substeps = 4;
        Self {
            world,
            free: vec![],
            blocks: vec![],
            joints: vec![],
            remainder: 0.,
        }
    }
}
impl<K: Copy + PartialEq> World<K> {
    pub fn keys(&self) -> impl Iterator<Item = K> + '_ {
        self.free.iter().map(|f| f.id)
    }
    pub fn velocity(&self, id: K) -> Option<(Vec3, Vec3)> {
        let f = self.free.iter().find(|f| f.id == id)?;
        let b = &self.world.bodies[f.body];
        Some((xyz(b.linvel()), xyz(b.angvel())))
    }
    /// Dimensionless immersion fraction supplied by the scene adapter.
    pub fn set_immersion(&mut self, id: K, amount: f32) {
        let Some(f) = self.free.iter().find(|f| f.id == id) else {return};
        let b=&mut self.world.bodies[f.body];
        let fraction=amount.clamp(0.,1.);
        b.set_linear_damping(0.12+9.0*fraction);
        b.set_angular_damping(1.6+7.0*fraction);
    }

    pub fn take(&mut self, id: K) {
        if let Some(i) = self.free.iter().position(|f| f.id == id) {
            let f = self.free.swap_remove(i);
            self.world.remove_body(f.body);
        }
    }
    pub fn matrix(&self, id: K) -> Option<Mat4> {
        let f = self.free.iter().find(|f| f.id == id)?;
        let b = &self.world.bodies[f.body];
        Some(Mat4::from_rotation_translation(
            Quat::from_array(b.rotation().to_array()),
            xyz(b.translation()),
        ))
    }

    pub fn insert(&mut self, id: K, mat: Material, m: Mat4, v: Vec3, w: Vec3) {
        if !m.is_finite() || !v.is_finite() || !w.is_finite() || m.determinant().abs() < 1e-6 {
            return;
        }
        self.take(id);
        let body = Body::dynamic()
            .pose(pose(m))
            .linvel(vector(v))
            .angvel(vector(w))
            .ccd_enabled(true)
            .angular_damping(1.6)
            .linear_damping(0.12);

        let (body, collider) = self.world.insert(
            body,
            mat.build()
                .active_events(ActiveEvents::CONTACT_FORCE_EVENTS)
                .contact_force_event_threshold(1.),
        );
        self.free.push(Free { id, body, collider });
    }
    pub fn sync(&mut self, boxes: impl IntoIterator<Item = (Vec3, Vec3)>, joints: &[(Vec3, f32)]) {
        let world = &mut self.world;
        let mut count = 0;
        for (p, h) in boxes {
            if !p.is_finite() || !h.is_finite() || h.min_element() <= 0. {
                continue;
            }
            if count == self.blocks.len() {
                let handle = world
                    .colliders
                    .insert(Shape::cuboid(h.x, h.y, h.z).translation(vector(p)));
                self.blocks.push(Block { handle, half: h });
            }
            let block = &mut self.blocks[count];
            let collider = &mut world.colliders[block.handle];
            if block.half != h {
                collider.set_shape(SharedShape::cuboid(h.x, h.y, h.z));
                block.half = h;
            }
            if collider.translation() != vector(p) {
                collider.set_translation(vector(p));
            }
            count += 1;
        }
        for b in self.blocks.drain(count..) {
            world.remove_collider(b.handle);
        }

        for (i, &(p, r)) in joints.iter().enumerate() {
            if i == self.joints.len() {
                let (handle, shape) = world.insert(
                    Body::kinematic_position_based().translation(vector(p)),
                    Shape::ball(r).user_data(KINEMATIC),
                );
                self.joints.push(Joint {
                    handle,
                    shape,
                    r,
                    target: p,
                });
            }
            let j = &mut self.joints[i];
            if (j.r - r).abs() > 0.005 {
                world.colliders[j.shape].set_shape(SharedShape::ball(r));
                j.r = r;
            }
            let b = &mut world.bodies[j.handle];
            if b.translation().distance(vector(p)) > 0.08 {
                b.set_translation(vector(p), true);
            }
            j.target = p;
        }
        for j in self.joints.drain(joints.len()..) {
            world.remove_body(j.handle);
        }
    }

    pub fn advance(&mut self, dt: f32, mut emit: impl FnMut(Contact<K>)) {
        if self.free.is_empty() || !dt.is_finite() {
            return;
        }
        self.remainder += dt.clamp(0., 0.067);
        let world = &mut self.world;
        while self.remainder >= STEP {
            // The input pose is at the end of the frame. Include the fractional
            // tick so a 60 Hz frame does not double velocity on the first step.
            for joint in &self.joints {
                let b = &mut world.bodies[joint.handle];
                let p = xyz(b.translation()).lerp(joint.target, STEP / self.remainder);
                b.set_next_kinematic_translation(vector(p));
            }
            self.remainder -= STEP;
            let events = Impacts::default();
            world.step_with_events(&(), &events);
            for (one, two, impulse) in events.0.into_inner().unwrap() {
                let Some(f) = self
                    .free
                    .iter()
                    .find(|f| f.collider == one || f.collider == two)
                else {
                    continue;
                };
                let at = xyz(world.bodies[f.body].translation());
                let other = &world.colliders[if one == f.collider { two } else { one }];
                emit(Contact {
                    key: f.id,
                    at,
                    impulse,
                    kinematic_direction: (other.user_data == KINEMATIC)
                        .then(|| (xyz(other.translation()) - at).normalize_or_zero()),
                });
            }
        }
    }
    pub fn ray(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(K, f32)> {
        use rapier3d::prelude::{QueryFilter, Ray};
        let world = &self.world;
        let (h, d) = world.cast_ray(
            &Ray::new(vector(origin), vector(dir)),
            max,
            true,
            QueryFilter::default(),
        )?;
        self.free
            .iter()
            .find(|f| f.collider == h)
            .map(|f| (f.id, d))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ball() -> Material {
        Material {
            geometry: Geometry::Sphere(0.05),
            offset: Vec3::ZERO,
            mass: 0.1,
            restitution: 0.1,
        }
    }
    #[test]
    fn drop_reaches_floor_and_removing_body_invalidates_queries() {
        let mut w = World::default();
        w.sync([(Vec3::NEG_Y, Vec3::splat(1.))], &[]);
        w.insert(
            1,
            ball(),
            Mat4::from_translation(Vec3::Y),
            Vec3::ZERO,
            Vec3::ZERO,
        );
        let mut impulse = 0f32;
        for _ in 0..180 {
            w.advance(1. / 90., |c| impulse = impulse.max(c.impulse));
        }
        assert!(impulse > 0.2);
        assert!((w.matrix(1).unwrap().w_axis.y - 0.05).abs() < 0.008);
        assert_eq!(w.ray(Vec3::Y, -Vec3::Y, 1.).unwrap().0, 1);
        w.take(1);
        assert!(w.matrix(1).is_none());
        assert!(w.ray(Vec3::Y, -Vec3::Y, 1.).is_none());
    }
    #[test]
    fn moving_joint_has_same_speed_at_different_refresh_rates() {
        for hz in [60., 72., 90., 120.] {
            let mut w = World::default();
            w.insert(
                1,
                ball(),
                Mat4::from_translation(Vec3::Y * 3.),
                Vec3::ZERO,
                Vec3::ZERO,
            );
            w.sync([], &[(Vec3::ZERO, 0.1)]);
            for i in 1..=12 {
                w.sync([], &[(Vec3::X * (i as f32 / hz), 0.1)]);
                w.advance(1. / hz, |_| {});
                let b = &w.world.bodies[w.joints[0].handle];
                assert!(
                    (b.linvel().x - 1.).abs() < 0.001,
                    "hz {hz}, velocity {:?}",
                    b.linvel()
                );
            }
        }
    }
    #[test]
    fn kinematic_contact_and_duplicate_keys() {
        let mut w = World::default();
        for _ in 0..2 {
            w.insert(
                7,
                ball(),
                Mat4::from_translation(Vec3::Y),
                Vec3::NEG_Y * 5.,
                Vec3::ZERO,
            );
        }
        assert_eq!(w.keys().count(), 1);
        w.sync([], &[(Vec3::ZERO, 0.2)]);
        let mut hit = false;
        for _ in 0..25 {
            w.advance(1. / 90., |c| {
                hit |= c.kinematic_direction.is_some_and(|v| v.y < -0.9)
            });
        }
        assert!(hit);
    }
}
