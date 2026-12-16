//! Protect one eye per approaching hand, using the posed head frame.
use super::{hands, Mat4, Model, Room, Vec3};
#[derive(Default)]
pub(super) struct Guard {
    closure: [f32; 2],
    near: [Option<usize>; 2],
}
impl Guard {
    fn approach(&mut self, targets: [Option<usize>; 2], dt: f32) {
        self.near = targets;
        for (i, v) in self.closure.iter_mut().enumerate() {
            let closed = targets.contains(&Some(i));
            let (goal, rate) = if closed { (1., 38.) } else { (0., 13.) };
            *v += (goal - *v) * (1. - (-rate * dt.clamp(0., 0.06)).exp());
            if *v < 0.001 {
                *v = 0.;
            }
        }
    }
}
impl Room {
    pub(in crate::ui) fn vr_eye_closure(&self) -> [f32; 2] {
        self.vr.eyes.closure
    }
    pub(super) fn vr_eye_tick(&mut self, m: &Model, t: Mat4, dt: f32) {
        let mut targets = [None; 2];
        if !self.vr_contact_blocked() {
            let eyes = m
                .vr_eye_targets
                .map(|pair| pair.map(|p| t.transform_point3(p)))
                .filter(|[l, r]| (0.012..0.18).contains(&l.distance(*r)))
                .or_else(|| {
                    // A VRM can supply wink morphs without eye joints. Estimate
                    // the target from the same head cap used for touch.
                    let (center, up, radius) = self.vr.body.crown()?;
                    let axes = m.head_axes.unwrap_or_default();
                    let side = t.transform_vector3(axes * Vec3::X).try_normalize()?;
                    let front = t.transform_vector3(axes * Vec3::Z).try_normalize()?;
                    let mid = center + radius * (front * 0.45 - up * 0.25);
                    Some([mid + side * radius * 0.31, mid - side * radius * 0.31])
                });
            if let Some([l, r]) = eyes {
                let axes = m.head_axes.unwrap_or_default();
                let front = t.transform_vector3(axes * Vec3::Z).normalize_or_zero();
                let up = t.transform_vector3(axes * Vec3::Y).normalize_or_zero();
                let side = (l - r).normalize_or_zero();
                let mid = (l + r) * 0.5;
                let half = (l.distance(r) * 0.5).clamp(0.026, 0.044);
                for (i, target) in targets.iter_mut().enumerate() {
                    if self.vr_occupied(i) || self.vr.raw_grip[i].is_none() {
                        continue;
                    }
                    let Some(points) = self.vr.last_joints[i].as_ref() else {
                        continue;
                    };
                    let old = self.vr.eyes.near[i];
                    let mut best = f32::INFINITY;
                    hands::probes(points, |point, radius, _, _| {
                        let d = point - mid;
                        let z = d.dot(front);
                        let y = d.dot(up);
                        let x = d.dot(side);
                        if z < -0.008 || y.abs() > 0.042 + radius || x.abs() > half + 0.042 + radius
                        {
                            return;
                        }
                        let eye = if x.abs() < 0.005 {
                            let Some(j) = old else { return };
                            j
                        } else {
                            usize::from(x < 0.)
                        };
                        let gap =
                            Vec3::new(x.abs() - half, y, (z - 0.034).max(0.)).length() - radius;
                        let score = gap - if old == Some(eye) { 0.012 } else { 0. };
                        if score < 0.065 && score < best {
                            best = score;
                            *target = Some(eye);
                        }
                    });
                }
            }
        }
        self.vr.eyes.approach(targets, dt);
    }
}

#[test]
fn tilted_head_guards_only_near_eye_and_reopens() {
    let mut r = Room::default();
    let mut m = Model::default();
    let axes = glam::Quat::from_rotation_x(0.45);
    let t = Mat4::from_rotation_y(1.6);
    m.head_axes = Some(axes);
    m.vr_eye_targets = Some([Vec3::X * 0.03, -Vec3::X * 0.03]);
    let pose = |p| t.transform_vector3(axes * p);
    for side in 0..2 {
        let p = pose(Vec3::new(if side == 0 { 0.03 } else { -0.03 }, 0., 0.079));
        r.vr.raw_grip[0] = Some(p);
        let mut points = [pose(Vec3::Z * 0.4); 25];
        points[9] = p;
        r.vr.last_joints[0] = Some(points);
        for _ in 0..12 {
            r.vr_eye_tick(&m, t, 1. / 90.);
        }
        assert!(r.vr_eye_closure()[side] > 0.97);
        assert_eq!(r.vr_eye_closure()[1 - side], 0.);
        r.vr.raw_grip[0] = None;
        for _ in 0..60 {
            r.vr_eye_tick(&m, t, 1. / 90.);
        }
        assert_eq!(r.vr_eye_closure(), [0.; 2]);
    }
    for p in [pose(Vec3::Y * 0.14), pose(-Vec3::Z * 0.05)] {
        r.vr.raw_grip[1] = Some(p);
        r.vr.last_joints[1] = Some([p; 25]);
        r.vr_eye_tick(&m, t, 0.02);
        assert_eq!(r.vr_eye_closure(), [0.; 2]);
    }
}

#[test]
fn missing_eye_joints_use_the_head_frame() {
    let mut r = Room::default();
    let mut m = Model::default();
    m.vr_bones[0] = Some(Mat4::from_translation(-Vec3::Y * 0.7));
    m.vr_bones[5] = Some(Mat4::IDENTITY);
    m.vr_eye_targets = Some([Vec3::ZERO; 2]);
    let t = Mat4::from_rotation_y(-0.8);
    r.vr_body_shape(&m, t);
    let p = t.transform_point3(Vec3::new(0.035, 0.09, 0.13));
    r.vr.raw_grip[0] = Some(p);
    r.vr.last_joints[0] = Some([p; 25]);
    for _ in 0..16 {
        r.vr_eye_tick(&m, t, 1. / 90.);
    }
    assert!(r.vr_eye_closure()[0] > 0.95);
    assert_eq!(r.vr_eye_closure()[1], 0.);
}
