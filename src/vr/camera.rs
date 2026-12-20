//! One rigid tracking-to-world transform for both eyes. OpenXR already includes IPD.
use super::xr;
use glam::{vec3, Mat4, Quat, Vec4};

pub(super) fn pose(p: xr::Posef) -> Option<Mat4> {
    let q = p.orientation;
    let rotation = Quat::from_xyzw(q.x, q.y, q.z, q.w);
    let position = vec3(p.position.x, p.position.y, p.position.z);
    (rotation.is_normalized() && position.is_finite())
        .then(|| Mat4::from_rotation_translation(rotation, position))
}

// OpenXR supplies independent angles for each side of each eye. OpenGL depth is [-1,1].
fn projection(f: xr::Fovf) -> Mat4 {
    let (l, r, b, t) = (
        f.angle_left.tan(),
        f.angle_right.tan(),
        f.angle_down.tan(),
        f.angle_up.tan(),
    );
    let (n, z) = (0.025, 80.);
    Mat4::from_cols(
        Vec4::X * (2. / (r - l)),
        Vec4::Y * (2. / (t - b)),
        Vec4::new(
            (r + l) / (r - l),
            (t + b) / (t - b),
            -(z + n) / (z - n),
            -1.,
        ),
        Vec4::Z * (-2. * z * n / (z - n)),
    )
}

#[derive(Clone, Copy, Debug)]
pub(super) struct EyeCamera {
    pub(super) vp: Mat4,
    pub(super) position: glam::Vec3,
}

#[derive(Default)]
pub(super) struct Camera {
    world: Option<Mat4>,
    resets: Vec<i64>,
}

impl Camera {
    pub(super) fn recenter(&mut self, time: xr::Time) {
        self.resets.push(time.as_nanos());
    }

    #[cfg(test)]
    pub(super) fn matrices(
        &mut self,
        views: &[xr::View; 2],
        time: xr::Time,
        floor: bool,
    ) -> Option<[Mat4; 2]> {
        self.eyes(views, time, floor, Mat4::IDENTITY)
            .map(|(pair, _)| pair.map(|eye| eye.vp))
    }

    pub(super) fn eyes(
        &mut self,
        views: &[xr::View; 2],
        time: xr::Time,
        floor: bool,
        spawn: Mat4,
    ) -> Option<([EyeCamera; 2], Mat4)> {
        let pending = self.resets.len();
        self.resets.retain(|&t| t > time.as_nanos());
        if self.resets.len() != pending {
            self.world = None;
        }
        let eyes = [pose(views[0].pose)?, pose(views[1].pose)?];
        let projections = views.map(|v| projection(v.fov));
        if !projections
            .iter()
            .all(|p| p.is_finite() && p.x_axis.x != 0. && p.y_axis.y != 0.)
        {
            return None;
        }
        let world = match self.world {
            Some(m) => m,
            None => {
                // Face the initial horizontal gaze, preserving pitch and roll in the view.
                let mut forward = -(eyes[0].z_axis + eyes[1].z_axis).truncate();
                forward.y = 0.;
                if forward.length_squared() < 1e-4 {
                    return None;
                }
                let mut center = (eyes[0].w_axis + eyes[1].w_axis).truncate() * 0.5;
                // STAGE y=0 is the floor. LOCAL has no absolute floor height.
                center.y = if floor { 0. } else { center.y - 1.65 };
                Mat4::from_rotation_y(forward.x.atan2(-forward.z)) * Mat4::from_translation(-center)
            }
        };
        let tracking_to_world = spawn * world;
        let pair = std::array::from_fn(|i| {
            let camera = tracking_to_world * eyes[i];
            EyeCamera {
                vp: projections[i] * camera.inverse(),
                position: camera.w_axis.truncate(),
            }
        });
        if !pair
            .iter()
            .all(|eye| eye.vp.is_finite() && eye.position.is_finite())
        {
            return None;
        }
        self.world = Some(world);
        Some((pair, tracking_to_world))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asymmetric_frustum_maps_to_opengl_edges() {
        let f = xr::Fovf {
            angle_left: -0.9,
            angle_right: 0.72,
            angle_up: 0.77,
            angle_down: -0.88,
        };
        let vp = projection(f);
        for (x, y, z, expected) in [
            (f.angle_left, f.angle_down, 0.025, vec3(-1., -1., -1.)),
            (f.angle_right, f.angle_up, 80., vec3(1., 1., 1.)),
        ] {
            let p = vec3(x.tan(), y.tan(), -1.) * z;
            assert!(vp.project_point3(p).abs_diff_eq(expected, 1e-5));
        }
    }

    fn pair(x: f32, y: f32, yaw: f32) -> [xr::View; 2] {
        let q = Quat::from_rotation_y(yaw);
        [-0.032, 0.032].map(|offset| {
            let p = vec3(x, y, 0.) + q * glam::Vec3::X * offset;
            xr::View {
                pose: xr::Posef {
                    position: xr::Vector3f {
                        x: p.x,
                        y: p.y,
                        z: p.z,
                    },
                    orientation: xr::Quaternionf {
                        x: q.x,
                        y: q.y,
                        z: q.z,
                        w: q.w,
                    },
                },
                fov: xr::Fovf {
                    angle_left: -0.8,
                    angle_right: 0.8,
                    angle_down: -0.8,
                    angle_up: 0.8,
                },
            }
        })
    }
    #[test]
    fn stereo_disparity_and_motion_are_not_applied_twice() {
        let mut camera = Camera::default();
        let t = xr::Time::from_nanos(10);
        let vp = camera.matrices(&pair(1., 1.5, 0.), t, true).unwrap();
        let center = vec3(0., 1.5, -2.);
        for (m, offset) in vp.into_iter().zip([0.032, -0.032]) {
            let projected = m.project_point3(center);
            assert!((projected.x - offset / (2. * 0.8f32.tan())).abs() < 1e-5);
            assert!(projected.y.abs() < 1e-5);
        }
        let moved =
            camera.matrices(&pair(1.3, 1.3, 0.), t, true).unwrap()[0].project_point3(center);
        assert!(moved.x < 0. && moved.y > 0.);
    }

    #[test]
    fn local_yaw_and_timed_recenter() {
        let mut c = Camera::default();
        let get = |c: &mut Camera, x, n| {
            c.matrices(
                &pair(x, 0., std::f32::consts::FRAC_PI_2),
                xr::Time::from_nanos(n),
                false,
            )
            .unwrap()[0]
        };
        let first = get(&mut c, 0., 1);
        let p = first.project_point3(vec3(0., 1.65, -2.));
        assert!(p.y.abs() < 1e-5 && p.x.abs() < 0.02);
        c.recenter(xr::Time::from_nanos(3));
        c.recenter(xr::Time::from_nanos(5));
        assert!(!get(&mut c, 1., 2).abs_diff_eq(first, 1e-5));
        assert!(get(&mut c, 1., 3).abs_diff_eq(first, 1e-5));
        assert!(!get(&mut c, 2., 4).abs_diff_eq(first, 1e-5));
        assert!(get(&mut c, 2., 5).abs_diff_eq(first, 1e-5));
    }

    #[test]
    fn vertical_start_and_invalid_rotation_recover_without_a_bad_anchor() {
        let mut c = Camera::default();
        let t = xr::Time::from_nanos(1);
        let mut views = pair(4., 1.6, 0.);
        let s = std::f32::consts::FRAC_1_SQRT_2;
        for v in &mut views {
            v.pose.orientation = xr::Quaternionf {
                x: s,
                y: 0.,
                z: 0.,
                w: s,
            };
        }
        assert!(c.matrices(&views, t, true).is_none());
        views[0].pose.orientation.w = f32::NAN;
        assert!(c.matrices(&views, t, true).is_none());
        assert!(c.world.is_none());
        assert!(c.matrices(&pair(0., 1.6, 0.), t, true).is_some());
    }

    #[test]
    fn pitch_roll_and_per_eye_fovs_survive_anchoring() {
        let mut c = Camera::default();
        let mut views = pair(0., 1.6, 0.);
        views[1].fov.angle_right = 0.61;
        let q = Quat::from_rotation_x(0.25) * Quat::from_rotation_z(-0.2);
        for v in &mut views {
            v.pose.orientation = xr::Quaternionf {
                x: q.x,
                y: q.y,
                z: q.z,
                w: q.w,
            };
        }
        let vp = c.matrices(&views, xr::Time::from_nanos(1), true).unwrap();
        for (i, v) in views.iter().enumerate() {
            let point = vec3(v.pose.position.x, 1.6, 0.)
                + q * vec3(v.fov.angle_right.tan(), v.fov.angle_up.tan(), -1.);
            assert!(vp[i]
                .project_point3(point)
                .truncate()
                .abs_diff_eq(glam::Vec2::ONE, 1e-5));
        }
    }

    #[test]
    fn spawn_rotates_both_eyes_and_preserves_floor_after_recenter() {
        let mut c = Camera::default();
        let start = vec3(3., 0., 5.);
        let yaw = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let spawn = Mat4::from_rotation_translation(yaw, start);
        for n in 1..=2 {
            let time = xr::Time::from_nanos(n);
            c.recenter(time);
            let (eyes, tracking_to_world) = c
                .eyes(&pair(n as f32, 1.52, 0.), time, true, spawn)
                .unwrap();
            assert!(tracking_to_world
                .transform_point3(vec3(n as f32, 1.52, 0.))
                .abs_diff_eq((eyes[0].position + eyes[1].position) * 0.5, 1e-5));
            let middle = (eyes[0].position + eyes[1].position) * 0.5;
            assert!(middle.abs_diff_eq(vec3(3., 1.52, 5.), 1e-5));
            assert!((eyes[1].position - eyes[0].position).abs_diff_eq(vec3(0., 0., -0.064), 1e-5));
            for eye in eyes {
                assert!(
                    eye.vp
                        .project_point3(eye.position + yaw * glam::Vec3::NEG_Z)
                        .truncate()
                        .length()
                        < 1e-5
                );
            }
        }
    }

    #[test]
    fn bad_eye_does_not_anchor_camera() {
        let mut c = Camera::default();
        let mut views = pair(4., 1.6, 0.);
        views[1].fov.angle_right = views[1].fov.angle_left;
        assert!(c.matrices(&views, xr::Time::from_nanos(0), true).is_none());
        assert!(c.world.is_none());
    }
}
