//! Late additive stroke response. Physical hand ownership is resolved afterwards.
use super::{hands, touch_pose::Response, Mat4, Rig, RoomMotion, Trs, Vec3};
use glam::Quat;

#[derive(Default, Clone, Copy)]
pub(in crate::ui) struct StrokePose {
    pub warmth: f32,
    pub lean: f32,
    pub side: f32,
    pub reach: f32,
    pub arm: usize,
    pub target: Vec3,
}

impl Rig {
    pub(super) fn stroke_pose(&self, local: &mut [Trs], world: &mut Vec<Mat4>, pose: RoomMotion) {
        let p = pose.vr_stroke;
        let pillow = pose.bed > 0.
            || pose.room_lounge.is_some()
            || pose.relax.is_some_and(|s| s.tilt.abs() > 1.);
        let bath = pose.relax.is_some_and(|s| s.bath);
        let still = pose.room_meditation.is_some();
        let lift = if pillow {
            0.015
        } else if bath {
            0.11
        } else {
            0.064
        };
        let lean = if pillow || still {
            0.045
        } else if pose.relax.is_some() {
            0.22
        } else {
            0.15
        };
        let side = (p.side * 1.65).clamp(-1., 1.);
        Response::tilt(Vec3::new(
            -lift * p.warmth,
            side * p.warmth * if pillow { 0.24 } else { 0.085 },
            side * (0.035 * p.warmth + lean * p.lean),
        ))
        .apply(self, local, world);
        if pillow
            || still
            || pose.vr_visit > 0.
            || pose.vr_pulls.iter().any(Option::is_some)
            || pose.vr_wrists.iter().any(Option::is_some)
        {
            return;
        }
        let Some(body) = self.body(world) else {
            return;
        };
        for (name, sign) in [("leftShoulder", 1.), ("rightShoulder", -1.)] {
            if let Some(&j) = self.bones.get(name) {
                hands::world_delta(
                    self,
                    local,
                    world,
                    j,
                    Quat::from_axis_angle(body.front, -sign * 0.045 * p.warmth),
                );
            }
        }
        self.world_into(local, world);
        if p.reach < 0.002 || pose.room_gesture.is_some() || !p.target.is_finite() {
            return;
        }
        let (side, sign, names) = super::arm_stance::ARMS[p.arm];
        let [Some(a), Some(b), Some(c)] = names.map(|name| self.bones.get(name).copied()) else {
            return;
        };
        let [shoulder, elbow, wrist] = [a, b, c].map(|i| world[i].w_axis.truncate());
        let span = shoulder.distance(elbow) + elbow.distance(wrist);
        if !span.is_finite() || span < 0.001 {
            return;
        }
        // Approach from outside the temple, leaving room for the player's palm.
        let out = body.side * sign;
        let middle = if p.arm == 0 {
            "leftMiddleProximal"
        } else {
            "rightMiddleProximal"
        };
        let palm = self.bones.get(middle).map_or(0.09 * span, |&j| {
            (0.58 * wrist.distance(world[j].w_axis.truncate())).clamp(0.055 * span, 0.12 * span)
        });
        let target = self.unscaled(p.target)
            + out * (palm + 0.012 * span)
            + (body.up * 0.012 + body.front * 0.016) * span;
        let end = shoulder + (target - shoulder).clamp_length_max(0.96 * span);
        let before = [local[a].r, local[b].r];
        self.solve_end_pole(
            local,
            world,
            [a, b, c],
            end,
            out * 0.84 - body.up * 0.52 + body.front * 0.38,
            1.,
        );
        for (j, base) in [a, b].into_iter().zip(before) {
            local[j].r = base.slerp(local[j].r, p.reach).normalize();
        }
        self.world_into(local, world);
        if let Some(hand) = self.hands.iter().find(|h| h.side == side) {
            hand.orient(self, local, world, -out + body.up * 0.2, -body.up, p.reach);
            hand.soft_grip(self, local, p.reach, 0.12);
            self.world_into(local, world);
        }
    }
}
