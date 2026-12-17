//! A two-hand lead is a planar rigid transform. Use the line through
//! the grips for yaw, leaving hand height and extension to arm IK.
use glam::{Quat, Vec3};

pub(in super::super) struct Pair {
    axis: Option<Vec3>,
    pub yaw: f32,
    distance: f32,
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0., v.z)
}

impl Pair {
    pub fn new(yaw: f32, to_player: Vec3) -> Self {
        Self {
            axis: None,
            yaw,
            distance: flat(to_player).length().clamp(0.35, 0.85),
        }
    }
    pub fn advance(&mut self, hands: [Vec3; 2]) -> Quat {
        let line = flat(hands[1] - hands[0]);
        // Rebase when the hands meet. Never infer a half-turn from crossing.
        if line.length() < 0.14 {
            self.axis = None;
            return Quat::IDENTITY;
        }
        let axis = line.normalize();
        let Some(old) = self.axis.replace(axis) else {
            return Quat::IDENTITY;
        };
        let angle = old.cross(axis).y.atan2(old.dot(axis));
        if angle.abs() > 1.75 {
            return Quat::IDENTITY;
        }
        self.yaw += angle;
        Quat::from_rotation_y(angle)
    }
    pub fn step(&self, pull: Vec3, to_player: Vec3) -> Vec3 {
        // A step into the partner closes the gap even if the player
        // bends both elbows. Never add the same displacement twice.
        let ray = flat(to_player);
        let away = -ray.normalize_or_zero();
        let compression = (self.distance - ray.length() - 0.035).max(0.);
        if compression > 0. {
            pull + away * (compression - pull.dot(away)).max(0.)
        } else {
            pull
        }
    }
}

#[test]
fn closing_distance_helps_without_doubling_push() {
    let mut pair = Pair::new(0., Vec3::Z * 0.75);
    let eye = Vec3::Z * 0.55;
    assert!((pair.step(Vec3::ZERO, eye).z + 0.165).abs() < 0.001);
    let push = -Vec3::Z * 0.2;
    assert_eq!(pair.step(push, eye), push);
    pair.advance([Vec3::X, -Vec3::X]);
    pair.advance([Vec3::ZERO, Vec3::ZERO]);
    pair.advance([-Vec3::X, Vec3::X]);
    assert_eq!(pair.yaw, 0.);
}
