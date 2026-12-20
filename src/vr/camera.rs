//! One rigid tracking-to-world transform for both eyes. OpenXR already includes IPD.
use super::{
    player_rig::{Navigation, PlayerRig},
    xr,
};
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
    rig: PlayerRig,
    resets: Vec<i64>,
}

impl Camera {
    pub(super) fn suspend(&mut self) {
        self.rig.suspend();
    }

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
        self.eyes(views, time, floor, Mat4::IDENTITY, None)
            .map(|(pair, _)| pair.map(|eye| eye.vp))
    }

    pub(super) fn eyes(
        &mut self,
        views: &[xr::View; 2],
        time: xr::Time,
        floor: bool,
        spawn: Mat4,
        navigation: Option<Navigation<'_>>,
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
                // Do not anchor to an inferred pose while tracking is lost.
                if navigation.as_ref().is_some_and(|nav| !nav.tracked) {
                    return None;
                }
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
        let mut rig = self.rig;
        let base = spawn * world;
        let tracking_to_world = match navigation {
            Some(nav) => rig.advance(nav, time, base, &eyes, self.world.is_none()),
            None => base,
        };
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
        self.rig = rig;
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
                .eyes(&pair(n as f32, 1.52, 0.), time, true, spawn, None)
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

    use super::super::{input::Hand, locomotion::Turn};
    use glam::{Vec2, Vec3};

    fn sticks(left: Vec2, right: Vec2) -> [Hand; 2] {
        [left, right].map(|v| Hand {
            grip: Some(Mat4::from_translation(vec3(0.3, 1., -0.4))),
            stick_profile: Some(xr::Path::from_raw(1)),
            stick: Some(v),
            ..Default::default()
        })
    }

    struct TestFloor {
        limit: f32,
        slide: bool,
    }
    const OPEN: TestFloor = TestFloor {
        limit: f32::INFINITY,
        slide: false,
    };
    impl super::super::player_rig::Floor for TestFloor {
        fn is_clear(&self, p: Vec3) -> bool {
            p.x.abs() < self.limit
        }
        fn allows_step(&self, from: Vec3, to: Vec3) -> bool {
            (!self.slide || from.x == to.x) && self.is_clear(to)
        }
        fn allows_return(&self, from: Vec3, to: Vec3) -> bool {
            self.allows_step(from, to)
        }
    }

    fn nav(hands: &[Hand; 2]) -> Navigation<'_> {
        Navigation {
            hands,
            mode: Turn::Snap,
            tracked: true,
            floor: &OPEN,
        }
    }

    #[test]
    fn turn_pivots_about_physical_head_and_recenter_preserves_position() {
        let mut c = Camera::default();
        let spawn = Mat4::from_rotation_translation(Quat::from_rotation_y(0.6), vec3(2., 0., 3.));
        let t = |n: i64| xr::Time::from_nanos(n * 10_000_000);
        let zero = sticks(Vec2::ZERO, Vec2::ZERO);
        let held = sticks(Vec2::ZERO, Vec2::X);
        let center = |p: [EyeCamera; 2]| (p[0].position + p[1].position) * 0.5;
        c.eyes(&pair(0., 1.6, 0.), t(0), true, spawn, Some(nav(&zero)))
            .unwrap();
        let moved = pair(0.7, 1.1, 0.);
        let (before, w0) = c.eyes(&moved, t(1), true, spawn, Some(nav(&zero))).unwrap();
        c.recenter(t(3));
        c.recenter(t(5));
        let (after, w1) = c.eyes(&moved, t(2), true, spawn, Some(nav(&held))).unwrap();
        let pivot = center(before);
        assert!(center(after).abs_diff_eq(pivot, 1e-5));
        assert!(((after[1].position - after[0].position).length() - 0.064).abs() < 1e-5);
        let hand = |w| held[0].in_world(w).grip.unwrap().w_axis.truncate() - pivot;
        assert!(hand(w1).abs_diff_eq(Quat::from_rotation_y(-30_f32.to_radians()) * hand(w0), 1e-5));
        let mut bad = moved;
        bad[0].pose.position.x = f32::NAN;
        assert!(c.eyes(&bad, t(3), true, spawn, Some(nav(&held))).is_none());
        for i in [4, 5] {
            let (eyes, w) = c
                .eyes(
                    &pair(i as f32, 1.1, 0.),
                    t(i),
                    true,
                    spawn,
                    Some(nav(&held)),
                )
                .unwrap();
            assert!(center(eyes).abs_diff_eq(pivot, 1e-5));
            assert!(w.z_axis.abs_diff_eq(w1.z_axis, 1e-5));
        }
    }

    #[test]
    fn walking_slides_once_per_pair_and_resumes_only_from_neutral() {
        let mut c = Camera::default();
        let views = pair(0., 0., 0.);
        let zero = sticks(Vec2::ZERO, Vec2::ZERO);
        let moving = sticks(Vec2::ONE, Vec2::ZERO);
        let frame = |c: &mut Camera, n: i64, hands: &[Hand; 2], tracked| {
            let navigation = Navigation {
                tracked,
                floor: &TestFloor {
                    slide: true,
                    ..OPEN
                },
                ..nav(hands)
            };
            let (eyes, _) = c
                .eyes(
                    &views,
                    xr::Time::from_nanos(n * 10_000_000),
                    false,
                    Mat4::IDENTITY,
                    Some(navigation),
                )
                .unwrap();
            (eyes[0].position + eyes[1].position) * 0.5
        };
        let start = frame(&mut c, 0, &zero, true);
        let once = frame(&mut c, 1, &moving, true);
        assert!(once.abs_diff_eq(vec3(0., 1.65, -0.016 / 2_f32.sqrt()), 1e-6));
        assert_eq!(frame(&mut c, 2, &moving, false), once);
        assert_eq!(frame(&mut c, 3, &moving, true), once);
        frame(&mut c, 4, &zero, true);
        c.suspend();
        assert_eq!(frame(&mut c, 5, &moving, true), once);
        frame(&mut c, 6, &zero, true);
        assert!(frame(&mut c, 7, &moving, true).abs_diff_eq(once + (once - start), 1e-6));
    }

    #[test]
    fn recenter_waits_for_tracking_and_recovers_from_a_physical_step_outside() {
        let mut c = Camera::default();
        let zero = sticks(Vec2::ZERO, Vec2::ZERO);
        let frame = |c: &mut Camera, n, x, tracked| {
            let navigation = Navigation {
                tracked,
                floor: &TestFloor { limit: 1., ..OPEN },
                ..nav(&zero)
            };
            let (eyes, _) = c.eyes(
                &pair(x, 1.6, 0.),
                xr::Time::from_nanos(n),
                true,
                Mat4::IDENTITY,
                Some(navigation),
            )?;
            Some((eyes[0].position.x + eyes[1].position.x) * 0.5)
        };
        assert!(frame(&mut c, 0, 2., false).is_none());
        frame(&mut c, 1, 0., true).unwrap();
        frame(&mut c, 2, 0.7, true).unwrap();
        assert!(frame(&mut c, 3, 1.4, true).unwrap() > 1.);
        c.recenter(xr::Time::from_nanos(4));
        assert!(frame(&mut c, 4, 0., false).is_none());
        assert!((frame(&mut c, 5, 1., true).unwrap() - 0.7).abs() < 1e-5);
    }

    #[test]
    fn recenter_rechecks_the_current_door_and_spawn() {
        for spawn_clear in [false, true] {
            let mut c = Camera::default();
            let zero = sticks(Vec2::ZERO, Vec2::ZERO);
            let start = xr::Time::from_nanos(0);
            let change = xr::Time::from_nanos(2);
            c.eyes(
                &pair(0., 1.6, 0.),
                start,
                true,
                Mat4::IDENTITY,
                Some(nav(&zero)),
            )
            .unwrap();
            c.eyes(
                &pair(0.7, 1.6, 0.),
                xr::Time::from_nanos(1),
                true,
                Mat4::IDENTITY,
                Some(nav(&zero)),
            )
            .unwrap();
            c.recenter(change);
            let navigation = Navigation {
                floor: &TestFloor {
                    limit: if spawn_clear { 0.1 } else { 0. },
                    ..OPEN
                },
                ..nav(&zero)
            };
            let (eyes, _) = c
                .eyes(
                    &pair(1., 1.6, 0.),
                    change,
                    true,
                    Mat4::IDENTITY,
                    Some(navigation),
                )
                .unwrap();
            let expected = if spawn_clear { 0. } else { 0.7 };
            assert!(((eyes[0].position.x + eyes[1].position.x) * 0.5 - expected).abs() < 1e-5);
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
