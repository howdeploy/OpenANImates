//! Secondary motion for direct contact. The grab solver still owns the
//! constrained limb. All distances below are fractions of the avatar's arm.
use super::{hands, Rig, Trs};
use crate::{Companion, Reaction, Target};
use glam::{Mat4, Quat, Vec3};

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn beat(t: f32, start: f32, peak: f32, end: f32) -> f32 {
    ease((t - start) / (peak - start)) * ease((end - t) / (end - peak))
}

pub(super) struct Hold {
    pub side: f32,
    pub age: f32,
    pub still: f32,
    pub travel: Vec3,
    pub velocity: Vec3,
    pub tug_age: Option<f32>,
    pub playful: bool,
    pub variant: usize,
}

#[derive(Default)]
pub(super) struct Motion {
    at: Option<u64>,
    pet_start: Option<u64>,
    variant: usize,
    lead: f32,
    path: f32,
    pace: f32,
    follow: Vec3,
    play: f32,
    rest: f32,
    curiosity: f32,
}

#[derive(Clone, Copy, Default)]
struct Arm {
    weight: f32,
    fold: f32,
    spread: f32,
    curl: f32,
}

#[derive(Default)]
pub(super) struct Response {
    // Positive pitch looks down, positive yaw and lean move to her left.
    angles: Vec3,
    arms: [Arm; 2],
    pub blink: f32,
    pub brow: f32,
    pub ease_eyes: f32,
    held_curl: f32,
    pub held_side: f32,
    pub quiet_gaze: f32,
}

impl Motion {
    pub(super) fn sample(&mut self, state: &Companion, room: bool, hold: Option<Hold>) -> Response {
        let now = state.now();
        let dt = self.at.replace(now).map_or(0., |t| now.saturating_sub(t) as f32 * 0.001).min(0.10);
        let mut pose = Response::default();
        let contact = state.contact.as_ref();
        let head = contact.filter(|c| c.target == Target::Head && !state.hammer);
        if let Some(c) = head.filter(|_| room) {
            // Meet the descending palm, then settle even if the player holds still.
            let t = now.saturating_sub(c.started) as f32 * 0.001;
            pose.angles.x = 0.054 * beat(t, 0.09, 0.19, 0.51);
            pose.blink = 0.57 * beat(t, 0.09, 0.16, 0.32);
        }
        if state.affection > 0. {
            let (path, side) = head.map(|c| (c.stroke_travel, c.stroke_side))
                .or_else(|| state.hover_stroke.map(|(_, travel, side)| (travel, side)))
                .unwrap_or((self.path, state.head_lean));
            if self.pet_start.is_none() {
                self.pet_start = Some(now);
                self.variant = (self.variant + 1) % 3;
                self.lead = if side.abs() > 0.09 { side.signum() }
                    else if self.variant == 1 { -1. } else { 1. };
                self.path = path;
                self.pace = 0.;
            }
            // Path is measured in head radii. Do not count the first sample
            // or a reset of the stroke accumulator as a burst of speed.
            let speed = (path - self.path).max(0.) / (dt.max(0.001) * 4.8);
            self.path = path;
            self.pace = (self.pace + (speed - self.pace) * (1. - (-8. * dt).exp())).min(1.);
            let t = now.saturating_sub(self.pet_start.unwrap_or(now)) as f32 * 0.001;
            let soft = ease(state.affection / 0.63);
            let lead = self.lead;
            let lean = state.head_lean;
            let inhale = beat(t, 0., 0.48, 1.42);
            let settle = (t * [2.41, 1.82, 2.16][self.variant]).sin();
            if room {
                let dip = [0.085, -0.042, 0.026][self.variant];
                pose.angles += soft * Vec3::new(
                    dip - 0.064 * inhale + 0.030 * settle + 0.041 * self.pace,
                    0.13 * lean + 0.052 * lead * inhale,
                    0.18 * lean + lead * (0.036 + 0.026 * settle),
                );
                // Open the eyes again during a sustained stroke. A quick
                // sweep produces a shorter squeeze than a slow caress.
                let cycle = t.rem_euclid([2.77, 3.53, 3.15][self.variant]);
                let close = beat(cycle, 0., 0.39, 1.73 - 0.56 * self.pace);
                pose.ease_eyes = 0.78 * (1. - close);
                pose.quiet_gaze = soft * (0.36 + 0.43 * close);
                for (i, sign) in [1., -1.].into_iter().enumerate() {
                    let near = sign == lead;
                    let delay = if near { 0.10 } else { 0.29 };
                    let weight = ease((t - delay) / 0.64) * ease((state.affection - 0.04) / 0.73);
                    let fold = if near { [0.56, 0.14, 0.93][self.variant] } else { 0.10 };
                    pose.arms[i] = Arm {
                        weight: weight * if near { 0.98 } else { 0.61 },
                        fold: fold * (0.91 + 0.07 * settle),
                        spread: if near { 0.08 } else { 0.13 + 0.30 * self.pace },
                        curl: 0.29 + 0.24 * fold + 0.12 * inhale,
                    };
                }
            } else {
                // Keep the cheek gesture in the two flat views.
                pose.angles = state.affection * Vec3::new(-0.087 - 0.032 * inhale,
                    0.048 * lead * inhale, 0.227 * lean + 0.022 * settle);
            }
        } else {
            self.pet_start = None;
        }

        if let Some(hold) = hold {
            let side = hold.side;
            let engage = ease(hold.age / 0.28);
            let pull = hold.tug_age.map_or(0., |t| beat(t, 0., 0.092, 0.46));
            let recover = hold.tug_age.map_or(0., |t| beat(t, 0.13, 0.36, 0.73));
            let lift = hold.travel.y.clamp(-0.6, 0.86);
            let outward = (side * hold.travel.x).clamp(-0.6, 0.9);
            let forward = hold.travel.z.clamp(-0.55, 0.85);
            self.follow += (hold.velocity.clamp_length_max(1.) - self.follow) * (1. - (-7. * dt).exp());
            self.play += (f32::from(hold.playful) - self.play) * (1. - (-5. * dt).exp());
            // A single movement resets the stillness clock, but the idle arm
            // and inquisitive head tilt need time to unwind.
            self.rest += (ease((hold.still - 0.55) / 0.56) - self.rest) * (1. - (-8. * dt).exp());
            let puzzled = f32::from(state.reaction() == Reaction::Puzzled);
            self.curiosity += (puzzled - self.curiosity) * (1. - (-7. * dt).exp());
            let pause = self.rest;
            let question = self.curiosity;
            let soft = beat(hold.age, 0.06, 0.32, 0.92);
            let drift = self.follow.x * (0.034 + 0.052 * self.play);
            pose.angles += engage * Vec3::new(
                0.045 * soft - 0.067 * lift + 0.063 * forward + 0.105 * pull - 0.040 * recover,
                side * (0.050 * pause - 0.061 * pull) + 0.34 * drift,
                side * (0.047 * outward - 0.041 * pause + 0.065 * pull + 0.16 * question) + drift,
            );
            pose.blink = pose.blink.max(0.73 * pull + 0.31 * beat(hold.still, 0.72, 0.82, 0.96));
            pose.brow = engage * (0.22 * soft + 0.26 * question + 0.13 * lift.max(0.));
            pose.held_side = side;
            pose.held_curl = engage * (0.34 + 0.26 * pause + 0.27 * pull + 0.12 * self.play);
            let free = usize::from(side > 0.);
            if room || state.affection == 0. {
                let folded = [0.16, 0.61, 0.36][hold.variant];
                let spread = 0.18 + 0.45 * outward.max(0.) + 0.38 * lift.max(0.)
                    + 0.36 * pull + 0.26 * self.follow.length() + 0.12 * self.play;
                pose.arms[free] = Arm {
                    weight: ease((hold.age - 0.09) / 0.41) * if room { 0.94 } else { 0.54 },
                    fold: (0.13 + folded * pause + 0.17 * question + 0.22 * pull).min(1.),
                    spread: spread.min(1.),
                    curl: 0.23 + 0.24 * pause + 0.43 * pull,
                };
            }
        } else {
            self.play = 0.;
            self.follow = Vec3::ZERO;
            self.rest = 0.;
            self.curiosity = 0.;
        }
        pose
    }
}

impl Response {
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn tilt(angles: Vec3) -> Self {
        Self { angles, ..Self::default() }
    }
    #[cfg(all(windows,feature="desktop"))]
    pub(super) fn apply_supported(&self, rig: &Rig, local: &mut [Trs], world: &mut Vec<Mat4>) {
        // Leave the arms on the mattress or seat. Facial channels are mixed separately.
        Self { angles: self.angles, ..Self::default() }.apply(rig, local, world);
    }
    pub(super) fn apply(&self, rig: &Rig, local: &mut [Trs], world: &mut Vec<Mat4>) {
        let turning = self.angles.length_squared() >= 1e-10;
        if !turning && self.held_side == 0.
            && self.arms.iter().all(|a| a.weight < 0.001) { return; }
        rig.world_into(local, world);
        let body = rig.body(world);
        let up = body.map_or(Vec3::Y, |b| b.up);
        let front = body.map_or(Vec3::Z, |b| b.front);
        let left = body.map_or(Vec3::X, |b| b.side);
        let lying = rig.room_pose.map_or(0., |r| r.bed);
        // Keep the pelvis and both feet planted. On the pillow most of the
        // response belongs to the neck and head, with very little trunk roll.
        if turning {
            // Chest and neck are optional on humanoid rigs. Transfer their
            // share to the neighbouring joint instead of losing the motion.
            let trunk = 1. - 0.92 * lying;
            let chest = rig.bones.get("chest").or_else(|| rig.bones.get("upperChest"));
            let neck = rig.bones.get("neck");
            for (bone, share) in [
                (rig.bones.get("spine"), trunk * if chest.is_some() { 0.12 } else { 0.29 }),
                (chest, trunk * 0.17),
                (neck, 0.29),
                (rig.bones.get("head"), if neck.is_some() { 0.42 } else { 0.71 }),
            ] {
                let Some(&bone) = bone else { continue };
                let a = self.angles * share;
                let q = Quat::from_axis_angle(up, a.y) * Quat::from_axis_angle(left, a.x)
                    * Quat::from_axis_angle(front, -a.z);
                hands::world_delta(rig, local, world, bone, q);
                rig.world_into(local, world);
            }
        }
        for (i, (side, sign, names)) in super::arm_stance::ARMS.into_iter().enumerate() {
            let hand = rig.hands.iter().find(|h| h.side == side);
            let arm = self.arms[i];
            // The solver owns the held wrist, and the bed pose both elbows.
            // Fingers can still respond without changing either contact.
            let held = sign == self.held_side;
            if let Some(h) = hand.filter(|_| held || arm.weight >= 0.001) {
                let (weight, curl) = if held { (self.held_curl, 1.) } else { (arm.weight, arm.curl) };
                h.soft_grip(rig, local, weight, curl);
            }
            let w = arm.weight * (1. - lying);
            if held || w < 0.001 { continue; }
            let [Some(a), Some(b), Some(c)] = names.map(|n| rig.bones.get(n).copied()) else { continue };
            let clavicle = if i == 0 { "leftShoulder" } else { "rightShoulder" };
            if let Some(&j) = rig.bones.get(clavicle).filter(|&&j| rig.parents[a] == Some(j)) {
                let span = (world[a].w_axis - world[j].w_axis).truncate();
                if let Some(axis) = span.cross(up).try_normalize() {
                    let lift = (0.067 * arm.fold + 0.043 * arm.spread) * w;
                    hands::world_delta(rig, local, world, j, Quat::from_axis_angle(axis, lift));
                    rig.world_into(local, world);
                }
            }
            let [shoulder, elbow, wrist] = [a,b,c].map(|j| world[j].w_axis.truncate());
            let length = shoulder.distance(elbow) + elbow.distance(wrist);
            if length < 1e-4 { continue; }
            let out = left * sign;
            let bend = arm.fold;
            let arc = 4. * w * (1. - w);
            let goal = shoulder + length * (
                out * (0.091 + 0.32 * arm.spread - 0.21 * bend + 0.086 * arc)
                - up * (0.93 - 0.68 * bend - 0.16 * arm.spread)
                + front * (0.17 + 0.27 * bend + 0.13 * arc));
            // Blend the solved rotations. A straight wrist interpolation can cut
            // through a wide skirt, and switching elbow planes halfway can pop.
            let before = [local[a].r, local[b].r];
            rig.solve_end_pole(local, world, [a,b,c], goal, out * 0.51 - up - front * 0.32, 1.);
            for (bone, from) in [a,b].into_iter().zip(before) {
                local[bone].r = from.slerp(local[bone].r, w).normalize();
            }
            rig.world_into(local, world);
            if let Some(h) = hand {
                let along = -out * (0.12 + 0.78 * bend) + up * (1.48 * bend - 1.) + front * 0.15;
                let palm = -out * (1. - bend) - front * (0.28 + 0.72 * bend);
                h.orient(rig, local, world, along, palm, w);
            }
        }
    }
}
