//! Extra clearance for low, unoccupied arms while standing in VR.
//! Rotate at the shoulder before contact IK, retaining elbow and finger pose.
use super::super::{arm_stance::ARMS, hands, Mat4, Rig, RoomMotion, Trs};
use glam::Quat;

impl Rig {
    // Guidance cancels idle. Keep the unclaimed wrist accessible after
    // gait, spine and contact solvers have produced their final pose.
    pub(in crate::ui::rig) fn vr_free_arm(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        pose: RoomMotion,
    ) {
        if !pose.vr_contact_enabled
            || pose.vr_pulls.iter().any(Option::is_some)
            || pose.relax.is_some()
            || pose.perch.is_some()
            || pose.bed > 0.
        {
            return;
        }
        let [Some(l), Some(r)] =
            ["leftUpperLeg", "rightUpperLeg"].map(|k| self.bones.get(k).copied())
        else {
            return;
        };
        let hips = [l, r].map(|j| world[j].w_axis.truncate());
        let side = (hips[0] - hips[1]).normalize_or_zero();
        for (i, (_, sign, names)) in ARMS.into_iter().enumerate() {
            if pose.vr_wrists[i].is_some() {
                continue;
            }
            let [Some(a), Some(b), Some(c)] = names.map(|k| self.bones.get(k).copied()) else {
                continue;
            };
            let [shoulder, elbow, wrist] = [a, b, c].map(|j| world[j].w_axis.truncate());
            let span = shoulder.distance(elbow) + elbow.distance(wrist);
            let down = shoulder.y - wrist.y;
            if span < 0.001 || down < 0.45 * span {
                continue;
            }
            let out = side * sign;
            let gap = (wrist - hips[i]).dot(out);
            let angle = ((0.34 * span - gap) / down).clamp(0., 0.36);
            if angle > 0. {
                let axis = glam::Vec3::NEG_Y.cross(out).normalize_or_zero();
                hands::world_delta(self, local, world, a, Quat::from_scaled_axis(axis * angle));
                self.update_branch(local, world, a);
            }
        }
    }

    pub(in crate::ui::rig) fn vr_idle_arms(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        pose: RoomMotion,
    ) {
        if pose.idle <= 0.001
            || pose.relax.is_some()
            || pose.perch.is_some()
            || pose.pivot.is_some()
            || pose.bed > 0.
            || pose.carry.is_some()
            || pose.serving.is_some()
            || pose.fixture.is_some()
            || pose.chess_reach.is_some()
            || pose.vr_pulls.iter().any(Option::is_some)
        {
            return;
        }
        let Some(body) = self.body(world) else { return };
        let weight = pose.idle * (1. - pose.weight) * (1. - pose.preload.abs());
        for (i, (_, sign, names)) in ARMS.into_iter().enumerate() {
            if pose.vr_wrists[i].is_some() {
                continue;
            }
            let [Some(a), Some(b), Some(c)] = names.map(|name| self.bones.get(name).copied())
            else {
                continue;
            };
            let [shoulder, elbow, wrist] = [a, b, c].map(|j| world[j].w_axis.truncate());
            let span = shoulder.distance(elbow) + elbow.distance(wrist);
            let down = (shoulder - wrist).dot(body.up);
            let out = body.side * sign;
            let low = ((down / span.max(0.01) - 0.58) / 0.28).clamp(0., 1.);
            if low <= 0. || (wrist - shoulder).dot(out) > 0.36 * span {
                continue;
            }
            let Some(axis) = (-body.up).cross(out).try_normalize() else {
                continue;
            };
            let angle = 0.075 * low * weight.clamp(0., 1.);
            hands::world_delta(self, local, world, a, Quat::from_axis_angle(axis, angle));
            self.update_branch(local, world, a);
        }
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_idle_hand_clearance() {
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    let pose = RoomMotion {
        idle: 1.,
        ..Default::default()
    };
    rig.room_pose = Some(pose);
    let pc = rig.frame(None, &state, None);
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..pose
    });
    let vr = rig.frame(None, &state, None);
    let hip = vr.vr_bones[0].unwrap().w_axis.truncate();
    for (i, t) in [crate::Target::LeftHand, crate::Target::RightHand]
        .into_iter()
        .enumerate()
    {
        let sign = if i == 0 { 1. } else { -1. };
        let gain = sign * (vr.anchor(t).unwrap().x - pc.anchor(t).unwrap().x) / vr.metre;
        let palm = vr.vr_palms[i].unwrap();
        let gap = vr
            .vr_skin
            .iter()
            .filter(|v| (v.y - hip.y).abs() < 0.20 * vr.metre)
            .map(|v| palm.distance(*v) / vr.metre)
            .fold(f32::INFINITY, f32::min);
        eprintln!("idle wrist {i} outward {gain:.4} m palm to hip samples {gap:.4} m");
        assert!(gap.is_finite() && gain > 0.01 && gain < 0.065);
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_free_arm_during_lead() {
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    let pose = RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    };
    rig.room_pose = Some(pose);
    let base = rig.frame(None, &state, None);
    for held in 0..2 {
        let free = 1 - held;
        for d in [-0.2, 0., 0.2] {
            let mut p = pose;
            let hand = [crate::Target::LeftHand, crate::Target::RightHand][held];
            p.vr_wrists[held] = Some(base.anchor(hand).unwrap() + glam::Vec3::Z * d * base.metre);
            p.vr_arm_tension[held] = glam::Vec3::Z * d;
            rig.room_pose = Some(p);
            let m = rig.frame(None, &state, None);
            let at = |b: usize| m.vr_bones[b].unwrap().w_axis.truncate();
            let thigh = at(14 + 4 * free);
            let side = (thigh - at(14 + 4 * held)).normalize();
            let gap = (m.vr_palms[free].unwrap() - thigh).dot(side) / m.metre;
            eprintln!("free palm {free} load {d} gap {gap}");
            assert!(gap > 0.12);
        }
    }
}
