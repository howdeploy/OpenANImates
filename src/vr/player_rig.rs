//! Virtual motion is local to the session. Never write the desktop camera.
use super::{
    input::Hand,
    locomotion::{Controls, Turn},
    xr,
};
use glam::{Mat4, Vec2, Vec3};

const MIN_FLAT_SQUARED: f32 = 0.030154; // sin(10 degrees) squared
const XZ: Vec3 = Vec3::new(1., 0., 1.);

pub(super) trait Floor {
    fn is_clear(&self, point: Vec3) -> bool;
    fn allows_step(&self, from: Vec3, to: Vec3) -> bool;
    fn allows_return(&self, from: Vec3, to: Vec3) -> bool;
}

pub(super) struct Navigation<'a> {
    pub(super) hands: &'a [Hand; 2],
    pub(super) mode: Turn,
    pub(super) tracked: bool,
    pub(super) floor: &'a dyn Floor,
}

#[derive(Default, Clone, Copy)]
pub(super) struct PlayerRig {
    controls: Controls,
    yaw: f32,
    offset: Vec3,
    last_clear_center: Option<Vec3>,
}

// Pause within ten degrees of vertical and beyond it. Normalizing the
// projection alone would reverse forward motion just past a straight-down gaze.
fn heading(world: Mat4, eyes: &[Mat4; 2]) -> Option<Vec3> {
    let up = (eyes[0].y_axis + eyes[1].y_axis).truncate();
    let gaze = (eyes[0].z_axis + eyes[1].z_axis).truncate() * -0.5;
    let flat = world.transform_vector3(gaze) * XZ;
    (flat.length_squared() >= MIN_FLAT_SQUARED && world.transform_vector3(up).y > 0.)
        .then(|| flat.normalize())
}

impl PlayerRig {
    pub(super) fn suspend(&mut self) {
        self.controls = Controls::default();
    }

    fn recenter(&mut self, spawn: Vec3, nav: &Navigation<'_>) -> Vec3 {
        self.suspend();
        if let Some(last) = self.last_clear_center {
            if nav.floor.is_clear(last) || !nav.floor.is_clear(spawn) {
                return Vec3::new(last.x, spawn.y, last.z);
            }
        }
        spawn
    }

    fn walk(&mut self, floor: &dyn Floor, head: Vec3, delta: Vec3) {
        let clear = floor.is_clear(head);
        if clear {
            self.last_clear_center = Some(head);
        }
        if delta == Vec3::ZERO {
            return;
        }
        // Prefer normal sliding, including escape from a moving door.
        let mut body = head;
        for step in [Vec3::X * delta.x, Vec3::Z * delta.z] {
            if step != Vec3::ZERO && floor.allows_step(body, body + step) {
                body += step;
            }
        }
        if body != head {
            self.offset += body - head;
            if clear || floor.is_clear(body) {
                self.last_clear_center = Some(body);
            }
        } else if !clear {
            self.retreat(floor, head, delta);
        }
    }

    // A physical lean can trap the head between furniture and a wall.
    // Only consume requested movement towards a still-free floor contact.
    fn retreat(&mut self, floor: &dyn Floor, head: Vec3, delta: Vec3) {
        let Some(anchor) = self.last_clear_center.filter(|&p| floor.is_clear(p)) else {
            return;
        };
        let mut p = head;
        for axis in [Vec3::X, Vec3::Z] {
            let gap = (anchor - p).dot(axis);
            let d = delta.dot(axis).clamp(gap.min(0.), gap.max(0.));
            if d != 0. && floor.allows_return(p, p + axis * d) {
                p += axis * d;
            }
        }
        self.offset += p - head;
    }

    pub(super) fn advance(
        &mut self,
        nav: Navigation<'_>,
        time: xr::Time,
        base: Mat4,
        eyes: &[Mat4; 2],
        reanchored: bool,
    ) -> Mat4 {
        let local = (eyes[0].w_axis + eyes[1].w_axis).truncate() * 0.5;
        let point = base.transform_point3(local);
        let mut rotation = Mat4::from_rotation_y(self.yaw);
        let pivot = rotation.transform_point3(point);
        let center = if reanchored {
            let center = self.recenter(point, &nav);
            self.offset = (center - pivot) * XZ;
            center
        } else {
            pivot + self.offset
        };
        if !nav.tracked {
            self.suspend();
            return Mat4::from_translation(self.offset) * rotation * base;
        }

        let (walk, angle) = self.controls.step(time, nav.hands, nav.mode);
        if angle != 0. {
            self.yaw = (self.yaw + angle) % std::f32::consts::TAU;
            rotation = Mat4::from_rotation_y(self.yaw);
            // Rotate around the actual eye midpoint, not the floor contact.
            self.offset = (center - rotation.transform_point3(point)) * XZ;
        }
        let rotated = rotation * base;
        let mut delta = Vec3::ZERO;
        if walk != Vec2::ZERO {
            if let Some(forward) = heading(rotated, eyes) {
                delta = forward * walk.y + forward.cross(Vec3::Y) * walk.x;
            }
        }
        self.walk(nav.floor, center, delta);
        Mat4::from_translation(self.offset) * rotated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_blocked_return_does_not_prevent_normal_escape() {
        struct Door;
        impl Floor for Door {
            fn is_clear(&self, p: Vec3) -> bool {
                p.x < 0.5 || p.x > 1.1
            }
            fn allows_step(&self, from: Vec3, to: Vec3) -> bool {
                to.x > from.x
            }
            fn allows_return(&self, _: Vec3, _: Vec3) -> bool {
                false
            }
        }
        let mut rig = PlayerRig::default();
        rig.walk(&Door, Vec3::ZERO, Vec3::ZERO);
        rig.walk(&Door, Vec3::X, -Vec3::X * 0.04);
        assert_eq!(rig.offset, Vec3::ZERO);
        rig.walk(&Door, Vec3::X, Vec3::X * 0.04);
        assert!((rig.offset.x - 0.04).abs() < 1e-6);
    }

    #[test]
    fn retreat_stops_at_contact_and_tests_axes_in_order() {
        struct Corner;
        impl Floor for Corner {
            fn is_clear(&self, p: Vec3) -> bool {
                p == Vec3::ZERO
            }
            fn allows_step(&self, _: Vec3, _: Vec3) -> bool {
                false
            }
            fn allows_return(&self, from: Vec3, to: Vec3) -> bool {
                assert!(from.x == to.x || from.z == to.z);
                from.z == to.z || from.x == 0.
            }
        }
        let mut rig = PlayerRig::default();
        let diagonal = Vec3::X + Vec3::Z;
        rig.walk(&Corner, Vec3::ZERO, Vec3::ZERO);
        rig.walk(&Corner, diagonal * 0.02, -diagonal * 0.04);
        assert!(rig.offset.abs_diff_eq(-diagonal * 0.02, 1e-6));
    }

    #[test]
    fn pitch_never_reverses_walk_and_roll_preserves_heading() {
        let yaw = Mat4::from_rotation_y(0.7);
        let expected = yaw.transform_vector3(Vec3::NEG_Z);
        for sign in [-1., 1.] {
            for pitch in [79_f32, 89., 90., 91., 110., 79.] {
                let eyes = [Mat4::from_rotation_x(sign * pitch.to_radians()); 2];
                let direction = heading(yaw, &eyes);
                if pitch == 79. {
                    assert!(direction.unwrap().abs_diff_eq(expected, 1e-5));
                } else {
                    assert_eq!(direction, None);
                }
            }
        }
        let rolled = [Mat4::from_rotation_z(0.78); 2];
        assert!(heading(yaw, &rolled).unwrap().abs_diff_eq(expected, 1e-5));
    }
}
