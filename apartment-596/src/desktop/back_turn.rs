use super::{hands, task_anim::{back_turn_motion, ease, envelope}, Rig, Trs};
use crate::{ui::stance::Body, Companion};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::PI;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Motion {
    live_sway_gain: f32,
    live_sway_limit_degrees: f32,
    step_width_variation: f32,
    torso_tilt_degrees: f32,
    travel: [[f32; 2]; 2],
    swivel: [[f32; 2]; 2],
    clearance: [f32; 2],
    heel: [[f32; 4]; 2],
    load_right: [f32; 4],
    load_left: [f32; 4],
    glance_seconds: f32,
    glances: [[f32; 2]; 5],
}

impl Motion {
    fn glance(&self, seconds: f32) -> Vec2 {
        let beat = seconds / self.glance_seconds;
        let i = beat as usize % self.glances.len();
        let next = (i + 1) % self.glances.len();
        Vec2::from_array(self.glances[i]).lerp(
            Vec2::from_array(self.glances[next]), ease(beat.fract(), 0.54, 0.98),
        )
    }
}

#[derive(Default)]
pub(in crate::ui) struct Frame {
    travel: [f32; 2],
    twist: [f32; 2],
    spread: [f32; 2],
    pub(in crate::ui) torso_pitch: f32,
    heel: [f32; 2],
    lift: [f32; 2],
    pub(super) plant: f32,
    /// Active only during the turn transition (`0..1`), returning to `0` once fully facing back
    /// so full OpenANI-1 motion resumes in the back-facing stance.
    pub(in crate::ui) turning: f32,
    pub(in crate::ui) lead: f32,
    pub(in crate::ui) attention: f32,
    balance: f32,
    pub(in crate::ui) gaze: Vec2,
    eyes: Vec2,
}

impl Frame {
    pub(in crate::ui) fn sample(state: &Companion) -> Self {
        let p = state.turn_fraction();
        let attention = ease(p, 0.56, 0.98) * state.screen_focus;
        if p <= 0. {
            return Self::default();
        }
        let m = back_turn_motion();
        let style = state.turn_style;
        let sign = style.sign();
        let roles = if style.mirrored { [1, 0] } else { [0, 1] };
        let phase = |[a, b]: [f32; 2]| ease(p, a, b);
        let travel = roles.map(|i| phase(m.travel[i]));
        let swivel = roles.map(|i| phase(m.swivel[i]));
        let width = style.step_width * m.step_width_variation;
        let time = (state.now() - state.screen_started) as f32 * 0.001;
        let gaze = m.glance(time) * attention;
        Self {
            // Remove stage yaw. Between steps the toe stays at its floor mark
            // while the heel and knee can still turn around it.
            travel: travel.map(|u| (u - p) * PI * sign),
            twist: swivel.map(|u| (u - p) * PI * sign),
            spread: [travel[0] * width, -travel[1] * width],
            torso_pitch: style.torso_tilt * m.torso_tilt_degrees.to_radians() * ease(p, 0., 0.22),
            heel: roles.map(|i| 0.25 * envelope(p, m.heel[i])),
            lift: std::array::from_fn(|i| m.clearance[roles[i]] * 4. * travel[i] * (1. - travel[i])),
            balance: sign * (envelope(p, m.load_left) - envelope(p, m.load_right)),
            plant: ease(p, 0., 0.035),
            turning: envelope(p, [0., 0.035, 0.88, 1.0]),
            lead: sign * envelope(p, [0., 0.16, 0.32, 0.83]),
            attention,
            gaze,
            eyes: m.glance(time + 0.14) * attention - gaze * 0.78,
        }
    }

    pub(in crate::ui) fn active(&self) -> bool { self.plant > 0. }

    pub(in crate::ui) fn marks(&self, pivot: Vec3, toes: [Vec3; 2]) -> [Vec3; 2] {
        let span = (toes[0] - toes[1]) * Vec3::new(1., 0., 1.);
        std::array::from_fn(|i| {
            pivot + Quat::from_rotation_y(self.travel[i]) * (toes[i] - pivot + span * self.spread[i])
        })
    }

    pub(in crate::ui) fn shift(&self, body: Body, toes: [Vec3; 2], marks: [Vec3; 2]) -> Vec3 {
        let support = marks[1].lerp(marks[0], 0.5 + 0.36 * self.balance);
        let shift = support - (toes[0] + toes[1]) * 0.5;
        let dip = 0.014 * self.balance.abs();
        Vec3::new(shift.x, -dip * body.length, shift.z)
    }

    pub(in crate::ui) fn foot(&self, i: usize, body: Body, ankle: Vec3, toe: Vec3, mark: Vec3) -> (Vec3, Quat) {
        let rotation = Quat::from_rotation_y(self.twist[i]) * body.pitch(self.heel[i]);
        let ankle = mark + rotation * (ankle - toe) + Vec3::Y * (self.lift[i] * body.length);
        (ankle, rotation)
    }

    pub(super) fn toe_yaw(&self, i: usize) -> Quat { Quat::from_rotation_y(self.twist[i]) }

    pub(super) fn apply_live_sway(&self, rig: &Rig, local: &mut [Trs], world: &mut Vec<Mat4>, pose: &crate::openani::Pose, live_mix: f32) {
        let m = back_turn_motion();
        let weight = self.turning * live_mix;
        if weight <= 1e-4 {
            return;
        }
        let gaze = rig.bones.get("neck").or_else(|| rig.bones.get("head"))
            .map(|&i| (i, hands::rotation(world[i])));
        for name in ["spine", "chest", "upperChest"] {
            let (Some(&i), Some(&q)) = (rig.bones.get(name), pose.rotations.get(name)) else { continue };
            // The change in the live up axis carries pitch and roll, independent of heading.
            let tilt = Vec3::Y.cross(Quat::from_array(q) * Vec3::Y) * m.live_sway_gain;
            let tilt = tilt.clamp_length_max(m.live_sway_limit_degrees.to_radians()) * weight;
            let basis = rig.rest_rotations[i];
            local[i].r = (local[i].r * basis.inverse() * Quat::from_scaled_axis(tilt) * basis).normalize();
        }
        rig.world_into(local, world);
        if let Some((i, before)) = gaze {
            let correction = before * hands::rotation(world[i]).inverse();
            hands::world_delta(rig, local, world, i, correction);
            rig.world_into(local, world);
        }
    }

    pub(super) fn upper_body(&self, rig: &Rig, local: &mut [Trs], world: &mut Vec<Mat4>, body: Body) {
        let g = self.gaze;
        for (name, yaw, pitch, roll) in [
            ("spine", 0.12 * self.lead + 0.13 * g.x, 0.070 * self.attention + 0.60 * self.torso_pitch, -0.055 * self.balance),
            ("chest", 0.20 * self.lead + 0.14 * g.x, 0.045 * self.attention + 0.40 * self.torso_pitch, 0.020 * self.balance),
            ("neck", 0.25 * self.lead + 0.18 * g.x, 0.34 * g.y, 0.),
            ("head", 0.40 * self.lead + 0.33 * g.x, 0.66 * g.y - 0.050 * self.attention, 0.055 * g.x),
            ("leftUpperArm", 0., 0.13 * self.balance, -0.042 * self.lead.abs()),
            ("rightUpperArm", 0., -0.13 * self.balance, 0.042 * self.lead.abs()),
            ("leftEye", self.eyes.x, self.eyes.y, 0.),
            ("rightEye", self.eyes.x, self.eyes.y, 0.),
        ] {
            if yaw == 0. && pitch == 0. && roll == 0. { continue; }
            if let Some(&i) = rig.bones.get(name) {
                let delta = Quat::from_axis_angle(body.up, yaw) * body.pitch(pitch)
                    * Quat::from_axis_angle(body.front, roll);
                hands::world_delta(rig, local, world, i, delta);
                rig.world_into(local, world);
            }
        }
    }
}
