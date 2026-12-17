//! VR adapter. Confirm contact on the crown and measure the tracked hand,
//! never the correction applied to keep the rendered fingers outside the head.
use super::super::companion::{gestures::*, Action, Observation};
use super::{Mat4, Model, Room, Vec3};
#[derive(Default)]
pub(super) struct Gestures {
    hands: [StrokeDetector; 2],
    pub(super) affection: super::affection::Affection,
    emitting: [bool; 2],
    pub(super) pending: Option<HeadStroke>,
    pub(super) crown_contact: bool,
}
impl Room {
    pub(in crate::ui::game) fn vr_preserve_meditation(&self) -> bool {
        !self.vr_contact_blocked()
            && !self.vr_guiding()
            && (self.vr.gestures.crown_contact || self.vr.gestures.affection.pose.warmth > 0.)
    }
    pub(in crate::ui) fn apply_vr_gesture(&mut self, state: &mut crate::Companion) {
        if let Some(stroke) = self.vr.gestures.pending.take() {
            stroke.apply(state);
        }
    }
    pub(super) fn vr_gestures(
        &mut self,
        m: &Model,
        t: Mat4,
        dt: f32,
        blocked: bool,
    ) -> Option<Observation> {
        self.vr.gestures.pending = None;
        self.vr.gestures.crown_contact = false;
        let mut event = None;
        let mut samples = [None; 2];
        for i in 0..2 {
            let sample = (|| {
                if blocked || self.vr_occupied(i) || self.vr.input.pads[i].holding() {
                    return None;
                }
                let hand = self.vr.raw_grip[i]?;
                let (center, up, radius) = self.vr.body.crown()?;
                let axes = m.head_axes.unwrap_or_default();
                let optical = self.vr.input.pads[i].joints.is_some();
                let active = self.vr.gestures.hands[i].active();
                let side = t.transform_vector3(axes * Vec3::X).try_normalize()?;
                let front = t.transform_vector3(axes * Vec3::Z).try_normalize()?;
                // Only the gesture envelope changes. The collision surface stays
                // put so a larger hair allowance cannot lift the rendered hand.
                let mut best = None;
                let mut top = 0.16;
                super::hands::probes(self.vr.last_joints[i].as_ref()?, |p, r, _, _| {
                    let delta = p - center;
                    let n = delta.normalize_or_zero();
                    let height = n.dot(up);
                    if height <= top {
                        return;
                    }
                    let forehead = n.dot(front) > 0.72;
                    if height <= 0.35 && !forehead {
                        return;
                    }
                    let entry = match (optical, forehead) {
                        (true, _) => 0.055,
                        (false, true) => 0.035,
                        (false, false) => 0.025,
                    };
                    let clearance = entry + if active { 0.015 } else { 0. };
                    let gap = delta.length() - radius - r;
                    if (-0.02..=clearance).contains(&gap) {
                        top = height;
                        best = Some(n);
                    }
                });
                let normal = best?;
                let point = center + normal * radius;
                Some((
                    CrownSample {
                        hand,
                        normal,
                        side: normal.dot(side),
                    },
                    point,
                ))
            })();
            let detector = &mut self.vr.gestures.hands[i];
            let Some((sample, point)) = sample else {
                *detector = Default::default();
                self.vr.gestures.emitting[i] = false;
                continue;
            };
            self.vr.gestures.crown_contact = true;
            let stroke = detector.step(sample, dt);
            if detector.active() {
                // In model space, independent of player yaw and room translation.
                samples[i] = Some((
                    sample.side,
                    t.inverse().transform_point3(point + sample.normal * 0.045),
                ));
            }
            if !detector.active() {
                self.vr.gestures.emitting[i] = false;
            }
            if let Some(stroke) = stroke {
                let started = !std::mem::replace(&mut self.vr.gestures.emitting[i], true);
                self.emit_interaction(super::reactions::Interaction::HeadStroke {
                    hand: i,
                    started,
                    stroke,
                });
                event.get_or_insert_with(|| Observation::new(Action::HeadStroke, "head", point));
            }
        }
        let lost = self.vr.raw_grip.iter().all(Option::is_none);
        self.vr
            .gestures
            .affection
            .tick(samples, dt, blocked || lost);
        event
    }
}

#[test]
fn controller_crown_stroke_emits_and_menu_cancels() {
    check_stroke(false);
}
#[test]
fn free_hand_strokes_while_holding_wrist() {
    check_stroke(true);
}
#[cfg(test)]
fn check_stroke(holding: bool) {
    let mut r = Room::default();
    let mut model = Model::default();
    model.vr_bones[0] = Some(Mat4::from_translation(Vec3::NEG_Y * 0.70));
    model.vr_bones[5] = Some(Mat4::IDENTITY);
    r.vr_body_shape(&model, Mat4::IDENTITY);
    if holding {
        let wrist = Vec3::new(0.35, -0.5, 0.);
        model.anchors.push((crate::Target::LeftHand, wrist));
        r.vr.raw_grip[1] = Some(wrist);
        r.vr.input.pads[1].grip = Some(Mat4::from_translation(wrist));
        r.vr.input.pads[1].grab = 1.;
        r.vr_wrists(&model, Mat4::IDENTITY);
        assert!(r.take_wrist(1));
    }
    let mut state = crate::Companion::default();
    for n in 0..100 {
        let p = Vec3::new(0.075 * (n as f32 * 0.095).sin(), 0.215, 0.08);
        r.eye = Vec3::Z;
        r.vr.raw_grip[0] = Some(p);
        r.vr.input.pads[0].grip =
            Some(Mat4::from_translation(p) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2));
        r.vr.constrain(&r.body_space, r.eye);
        r.vr_response(&model, Mat4::IDENTITY, 1. / 90.);
        assert_eq!(r.vr.companion.owns(1), holding);
        assert!(r.vr_pauses_autonomy());
        r.apply_vr_gesture(&mut state);
        state.advance(11);
    }
    assert!(state.affection > 0.35, "affection {}", state.affection);
    assert!(r
        .vr_gestures(&model, Mat4::IDENTITY, 1. / 90., true)
        .is_none());
    assert!(r
        .vr_gestures(&model, Mat4::IDENTITY, 1. / 90., false)
        .is_none());
}

#[test]
fn raised_crown_supports_hand_and_keeps_stroke_until_lifted() {
    let mut r = Room::default();
    let mut m = Model::default();
    m.vr_bones[0] = Some(Mat4::from_translation(Vec3::NEG_Y * 0.70));
    m.vr_bones[5] = Some(Mat4::IDENTITY);
    let transform = Mat4::from_rotation_z(0.45);
    r.vr_body_shape(&m, transform);
    let (center, up, radius) = r.vr.body.crown().unwrap();
    let top = center + up * radius;
    assert!((top.dot(up) - 0.226).abs() < 0.0001);
    let start = top + up * 0.07;
    let at = top - up * 0.03;
    let safe = at + r.body_space.vr_joint_push(Some(start), at, 0.022, Vec3::Z);
    assert!((safe - top).dot(up) >= 0.022);
    let mut sweep = |gap: f32| {
        let mut events = 0;
        for n in 0..60 {
            let x = 0.04 * (n as f32 * 0.16).sin();
            let normal = transform.transform_vector3(Vec3::new(x / radius, 1., 0.).normalize());
            let point = center + normal * (radius + 0.022 + gap);
            r.vr.raw_grip[1] = Some(point);
            r.vr.last_joints[1] = Some([point; 25]);
            events += usize::from(r.vr_gestures(&m, transform, 1. / 90., false).is_some());
        }
        events
    };
    assert_eq!(sweep(0.035), 0);
    assert!(sweep(0.021) > 0);
    assert!(sweep(0.035) > 0);
    assert_eq!(sweep(0.055), 0);
    assert_eq!(sweep(0.035), 0);
}

#[test]
fn optical_hair_and_forehead_follow_head_orientation() {
    for optical in [true, false] {
        for i in 0..2 {
            let mut r = Room::default();
            let mut m = Model::default();
            m.vr_bones[0] = Some(Mat4::from_translation(Vec3::NEG_Y * 0.70));
            m.vr_bones[5] = Some(Mat4::IDENTITY);
            let axes = glam::Quat::from_rotation_y(1.3) * glam::Quat::from_rotation_x(0.35);
            m.head_axes = Some(axes);
            let t = Mat4::from_rotation_z(-0.25);
            r.vr_body_shape(&m, t);
            let (center, _, radius) = r.vr.body.crown().unwrap();
            let mut sweep = |dir: Vec3, gap: f32| {
                let mut hits = 0;
                for k in 0..72 {
                    let x = 0.28 * (k as f32 * 0.18).sin();
                    let normal = t.transform_vector3(axes * (dir + Vec3::X * x).normalize());
                    let p = center + normal * (radius + 0.022 + gap);
                    r.vr.raw_grip[i] = Some(p);
                    r.vr.input.pads[i].joints = optical.then_some([p; 25]);
                    r.vr.last_joints[i] = Some([p; 25]);
                    hits += usize::from(r.vr_gestures(&m, t, 1. / 90., false).is_some());
                }
                hits
            };
            assert_eq!(sweep(Vec3::Y, 0.049) > 0, optical);
            assert_eq!(sweep(Vec3::Y, 0.081), 0);
            assert!(sweep(Vec3::new(0., 0.24, 1.), 0.03) > 0);
            assert_eq!(sweep(Vec3::Z, 0.01), 0);
            assert_eq!(sweep(Vec3::new(0., 0.24, -1.), 0.01), 0);
            assert_eq!(sweep(Vec3::new(0., -0.2, 1.), 0.01), 0);
        }
    }
}

#[test]
fn simultaneous_strokes_emit_per_hand_and_apply_once() {
    let mut r = Room::default();
    let mut model = Model::default();
    model.vr_bones[0] = Some(Mat4::from_translation(Vec3::NEG_Y * 0.70));
    model.vr_bones[5] = Some(Mat4::IDENTITY);
    r.vr_body_shape(&model, Mat4::IDENTITY);
    let mut state = crate::Companion::default();
    let mut starts = [0; 2];
    let mut ticks = 0;
    for n in 0..90 {
        let last = r.vr.gestures.emitting;
        for i in 0..2 {
            let sign = if i == 0 { 1. } else { -1. };
            let p = Vec3::new(0.055 * sign * (n as f32 * 0.14).sin(), 0.25, 0.);
            r.vr.last_joints[i] = Some([p; 25]);
            r.vr.raw_grip[i] = Some(p);
        }
        r.vr_gestures(&model, Mat4::IDENTITY, 1. / 90., false);
        for i in 0..2 {
            if r.vr.gestures.emitting[i] && !last[i] {
                starts[i] += 1;
            }
        }
        ticks += usize::from(r.vr.gestures.pending.is_some());
        r.apply_vr_gesture(&mut state);
        assert!(r.vr.gestures.pending.is_none());
    }
    assert_eq!(starts, [1, 1]);
    assert!(ticks > 10);
    r.vr_gestures(&model, Mat4::IDENTITY, 1. / 90., true);
    assert_eq!(r.vr.gestures.emitting, [false; 2]);
}

#[test]
fn head_cap_respects_eye_pivot_and_optional_bones() {
    let mut m = Model::default();
    let mut r = Room::default();
    m.vr_bones[0] = Some(Mat4::from_translation(-Vec3::Y * 0.70));
    m.vr_bones[5] = Some(Mat4::IDENTITY);
    let at = |h: f32| [Vec3::new(0.03, h, 0.04), Vec3::new(-0.03, h, 0.04)];
    let mut cap = |eyes| {
        m.vr_eye_targets = eyes;
        r.vr_body_shape(&m, Mat4::IDENTITY);
        let (c, up, radius) = r.vr.body.crown().unwrap();
        (c + up * radius).y
    };
    let default = cap(None);
    assert_eq!(cap(Some(at(0.09))), default);
    assert!(cap(Some(at(0.16))) > default + 0.045);
    assert!(cap(Some(at(0.01))) < default - 0.045);
    assert_eq!(cap(Some(at(f32::NAN))), default);
    assert_eq!(cap(Some(at(10.))), default);
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_stroke_interrupts_impact_without_tail() {
    use crate::ui::rig::{Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    let mut m = rig.frame(None, &crate::Companion::default(), None);
    m.vr_tail.clear();
    let dt = 1. / 90.;
    for (hand, scale) in [(0, 0.8), (1, 1.2)] {
        let mut r = Room::default();
        let transform = Mat4::from_scale_rotation_translation(
            Vec3::splat(scale / m.metre),
            glam::Quat::from_rotation_y(0.7),
            r.resident.position,
        );
        r.vr_body_shape(&m, transform);
        let (center, up, radius) = r.vr.body.crown().expect("humanoid hips + head");
        let axes = m.head_axes.unwrap_or_default();
        let side = transform.transform_vector3(axes * Vec3::X).normalize();
        r.eye = r.resident.position + Vec3::Z;
        r.emit_interaction(super::reactions::Interaction::ThrownImpact { point: center });
        for _ in 0..50 {
            r.vr_tail_step(dt);
            assert!(r.vr_tail_tick(&m, transform, dt).is_none());
        }
        let (mark, weight) = r.anger_mark(&m, transform).unwrap();
        assert!(mark.is_finite() && (mark - center).dot(up) > radius * 0.65 && weight > 0.8);
        let mut state = crate::Companion::default();
        let mut strokes = 0;
        for n in 0..120 {
            let normal = (up + side * 0.46 * (n as f32 * 0.13).sin()).normalize();
            let point = center + normal * (radius + 0.035);
            r.vr.raw_grip[hand] = Some(point);
            r.vr.input.pads[hand].joints = (hand == 1).then_some([point; 25]);
            r.vr.last_joints[hand] = Some([point; 25]);
            strokes += usize::from(r.vr_gestures(&m, transform, dt, false).is_some());
            r.apply_vr_gesture(&mut state);
            state.advance(11);
            r.vr_tail_tick(&m, transform, dt);
        }
        assert!(strokes > 0 && state.affection > 0.);
        assert!(!r.vr.tail.active());
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_affection_supported_reach() {
    use crate::ui::game::{rest::Rest, Action as RoomAction, Object};
    use crate::ui::rig::{Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let dt = 1. / 90.;
    for bath in [false, true] {
        for hand in 0..2 {
            let mut r = Room::default();
            r.resident.dimensions = rig.room_dimensions();
            if bath {
                r.can_lift = true;
                r.invite_rest(RoomAction::InviteBath);
                r.resident.yaw = -std::f32::consts::FRAC_PI_2;
            } else {
                r.resident.rest = Some(Rest::seated(Object::Sofa, Vec3::ZERO));
                r.resident.yaw = std::f32::consts::FRAC_PI_2;
            }
            r.resident.rest.as_mut().unwrap().progress = 1.;
            let base = RoomMotion {
                relax: r.resident.support(),
                ..Default::default()
            };
            let mut state = crate::Companion::default();
            rig.room_pose = Some(r.vr_performance(base));
            let m = rig.frame(None, &state, None);
            let tr = r.avatar_transform(&m, 0.);
            r.vr_body_shape(&m, tr);
            let (center, up, radius) = r.vr.body.crown().unwrap();
            let axis = tr
                .transform_vector3(m.head_axes.unwrap_or_default() * Vec3::X)
                .normalize();
            let sign = if hand == 0 { 1. } else { -1. };
            for n in 0..720 {
                let normal =
                    (up + axis * sign * (0.48 + 0.27 * (n as f32 * 0.105).sin())).normalize();
                let point = center + normal * (radius + 0.034);
                r.vr.raw_grip[hand] = Some(point);
                r.vr.input.pads[hand].joints = (hand == 1).then_some([point; 25]);
                r.vr.last_joints[hand] = Some([point; 25]);
                r.vr_gestures(&m, tr, dt, false);
                r.apply_vr_gesture(&mut state);
                state.advance(11);
            }
            let pose = r.vr_performance(base);
            let p = pose.vr_stroke;
            assert!(
                p.reach > 0.95 && p.arm == hand && state.affection > 0.35,
                "reach {} arm {} side {}",
                p.reach,
                p.arm,
                p.side
            );
            rig.room_pose = Some(pose);
            let mixed = rig.frame(None, &state, None);
            let distance =
                |model: &Model| model.vr_palms[hand].unwrap().distance(p.target) / m.metre;
            eprintln!(
                "bath {bath} side {hand} target distance {:.3} -> {:.3}",
                distance(&m),
                distance(&mixed)
            );
            assert!(distance(&mixed) < distance(&m) * 0.5 && distance(&mixed) < 0.06);
            for j in [0, 14, 15, 16, 18, 19, 20] {
                assert!(
                    (m.vr_bones[j].unwrap().w_axis - mixed.vr_bones[j].unwrap().w_axis).length()
                        < 0.001 * m.metre
                );
            }
            assert!(mixed.vr_bones.iter().flatten().all(|b| b.is_finite()));
            let head =
                |model: &Model| tr.transform_point3(model.vr_bones[5].unwrap().w_axis.truncate());
            assert!((head(&mixed) - head(&m)).dot(axis) * sign > 0.);
            r.vr.last_joints[hand] = None;
            let mut last = p.reach;
            for _ in 0..90 {
                r.vr_gestures(&m, tr, dt, false);
                let next = r.vr_performance(base).vr_stroke.reach;
                assert!(next <= last && last - next < 0.025);
                last = next;
            }
            assert_eq!(last, 0.);
            r.vr_gestures(&m, tr, dt, true);
            assert_eq!(r.vr_performance(base).vr_stroke.warmth, 0.);
        }
    }
}
