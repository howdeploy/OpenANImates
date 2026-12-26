//! Window and taskbar poses in the avatar's anatomical frame, anchored under the hips.
use super::{hands, task_anim, wardrobe, Rig, Trs};
use crate::ui::ledge::LedgePose;
use crate::{Activity, Companion, Effect, Target};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

const ARMS: [[&str; 4]; 2] = [
    [
        "leftUpperArm",
        "leftLowerArm",
        "leftHand",
        "leftMiddleProximal",
    ],
    [
        "rightUpperArm",
        "rightLowerArm",
        "rightHand",
        "rightMiddleProximal",
    ],
];

fn ease(phase: f32, start: f32, end: f32) -> f32 {
    let t = ((phase - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn resting_hands(started_at: u64, now: u64) -> (f32, f32) {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

    // Jitter both ends of a rest independently, leaving 25–40 s between moves.
    const REST_MS: u64 = 25_000;
    const JITTER_MS: u64 = 7_500;
    const MOVE_MS: u64 = 1_500;
    const SLOT_MS: u64 = REST_MS + JITTER_MS + MOVE_MS;
    let elapsed = now.saturating_sub(started_at).saturating_sub(800); // Let the seat settle first.
    let slot = elapsed / SLOT_MS;
    let schedule = BuildHasherDefault::<DefaultHasher>::default();
    let start = REST_MS + schedule.hash_one((started_at, slot)) % (JITTER_MS + 1);
    let t = task_anim::ease((elapsed % SLOT_MS) as f32, start as f32, (start + MOVE_MS) as f32);
    let weight = if slot % 2 == 0 { t } else { 1. - t };

    // Return to the lap before swapping wrists. Vary which side goes first in each pair.
    let lead_first = schedule.hash_one((started_at, slot / 4)) & 1 == 0;
    if (slot % 4 < 2) == lead_first { (weight, 0.) } else { (0., weight) }
}

pub(super) struct Lap {
    center: Vec3,
    side: Vec3,
    front: Vec3,
    thighs: [Vec3; 2],
    width: f32,
    length: f32,
    blend: f32,
}

impl Lap {
    pub(super) fn supports(&self, p: Vec3) -> bool {
        let d = (p - self.center) / self.length;
        (-0.18..-0.045).contains(&d.y)
            && d.dot(self.side).abs() < 0.18
            && (-0.17..0.055).contains(&d.dot(self.front))
    }

    pub(super) fn drape(&self, panel: &[(usize, Vec3)], points: &mut [Vec3]) {
        if self.blend <= 0. { return; }
        let radius = (self.width * 0.49).clamp(self.length * 0.078, self.length * 0.12);
        for &(i, rest) in panel {
            // Front folds follow the two thighs. Side pleats turn gradually
            // into the rear panel, which hangs down behind the seat.
            let across = (0.5 + rest.x / self.width).clamp(0., 1.);
            let thigh = self.thighs[1].lerp(self.thighs[0], across);
            let span = thigh.length();
            if span < 1e-5 { continue; }
            let along = thigh / span;
            let front = ease(rest.z / radius, -0.65, 0.52);
            let drop = (-rest.y).max(0.);
            let waist = ease(-rest.y / radius, -0.55, 0.85);
            let outer = (rest.x.abs() - self.width * 0.5).max(0.);
            let clearance = (radius * radius - outer * outer).max(0.).sqrt();
            let height = clearance + radius * 0.09 + (rest.z - radius) * 0.22;
            let normal = (Vec3::Y - along * along.y).normalize_or_zero();
            let origin = self.center + self.side * rest.x;
            let lap = origin + along * drop.min(span) + normal * height
                - Vec3::Y * (drop - span).max(0.);
            let hanging = origin + self.front * rest.z + Vec3::Y * rest.y;
            let target = hanging.lerp(lap, front);
            // Keep the simulator's small folds, limit how far a rising leg can carry the hem.
            let delta = points[i] - target;
            let guided = target + delta.clamp_length_max(radius * 0.14);
            points[i] = points[i].lerp(guided, self.blend * waist);
        }
    }
}

impl Rig {
    pub(super) fn seated_lap(&self, body: super::super::stance::Body, world: &[Mat4],
        state: &Companion, reach: Option<Target>) -> Option<Lap> {
        let thigh = |a: &str, b: &str| -> Option<Vec3> {
            Some((world[*self.bones.get(b)?].w_axis - world[*self.bones.get(a)?].w_axis).truncate() * self.scale)
        };
        let thighs = [thigh("leftUpperLeg", "leftLowerLeg")?, thigh("rightUpperLeg", "rightLowerLeg")?];
        let side = (body.side - Vec3::Y * body.side.y).try_normalize()?;
        let mut front = side.cross(Vec3::Y);
        if front.dot(thighs[0] + thighs[1]) < 0. { front = -front; }
        let manual = matches!(reach, Some(Target::Hem(_))) || matches!(state.activity(), Activity::Lift(_));
        Some(Lap {
            center: self.scaled(body.center), side, front, thighs,
            width: body.width * self.scale, length: body.length * self.scale,
            blend: if manual { 0. } else {
                ease(state.ledge_seat_blend, 0.23, 0.78) * (1. - state.torso_hold).clamp(0., 1.)
            },
        })
    }

    pub(in crate::ui) fn ledge_anchor(&self) -> Vec3 {
        let hips = self.middle();
        // Stable drag probe. The skinned pelvis supplies the final contact height.
        hips - Vec3::Y * (hips.y - self.ground_y).max(0.) * 0.12
    }

    pub(super) fn sit_on_ledge(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        state: &Companion,
        reach: Option<Target>,
    ) {
        use LedgePose::*;

        let (Some(body), Some(&hips)) = (self.body(world), self.bones.get("hips")) else {
            return;
        };
        let up = Vec3::Y;
        let Some(forward) = (body.front - up * body.front.y).try_normalize() else {
            return;
        };
        let lateral = up.cross(forward);
        let side = lateral * lateral.dot(body.side).signum();
        let style = state.ledge_style.unwrap_or_default();
        let pose = style.pose;
        let lead = if style.mirrored { -1. } else { 1. };
        let headward = side * lead;
        let edge = self.ledge_anchor();

        let phase = state.ledge_seat_blend;
        let weight = (1. - state.torso_hold).clamp(0., 1.);
        let anticipation = ease(phase, 0., 0.26) * (1. - ease(phase, 0.30, 0.69)) * weight;
        let sit = ease(phase, 0.13, 0.82) * weight;
        let cushion = ease(phase, 0.56, 0.77) * (1. - ease(phase, 0.77, 1.)) * weight;
        let idle = ease(phase, 0.78, 1.) * weight;
        let sway = ((state.now() % 4_000) as f32 * std::f32::consts::TAU / 4_000.).sin() * idle;
        let (first, second) = if style.lying() {
            (0., 0.)
        } else {
            resting_hands(style.started_at, state.now())
        };
        let lean = lead * match pose {
            Brace => 0.21 * sit + 0.025 * first * idle,
            Dangle => 0.20 * (first - second) * idle,
            _ => 0.055 * (first - second) * idle,
        };

        // Turn towards the edge before lowering the shoulders. The hips stay over the drop.
        let lie = if style.lying() { ease(phase, 0.23, 0.95) * weight } else { 0. };
        let toward = forward.cross(headward).dot(up).signum();
        let turn = match pose {
            Dangle => 0.34 * lead,
            CrossAnkles => -0.22 * lead,
            Brace => 0.52 * lead,
            Tuck => -0.46 * lead,
            Side => 0.,
            Prone => FRAC_PI_2 * toward,
            Recline => -FRAC_PI_2 * toward,
        };
        let yaw = Quat::from_axis_angle(up, turn * sit);
        let axis = up.cross(headward);
        let roll = Quat::from_axis_angle(axis, FRAC_PI_2 * lie);
        let along = roll * up;
        let facing = roll * (yaw * forward);
        let across = roll * (yaw * side);
        let camera_side = forward;
        let forward = yaw * forward;
        let side = yaw * side;
        let pitch = up.cross(forward).normalize();
        let shift = (side * (0.026 * sit + 0.003 * sway) * lead
            + forward * (0.036 * anticipation - 0.046 * sit)
            + up * (0.022 * anticipation - 0.018 * sit - 0.019 * cushion))
            * body.length;
        let mut rotation = if style.lying() {
            roll * yaw
        } else {
            Quat::from_axis_angle(forward, 0.048 * sit * lead)
                * Quat::from_axis_angle(pitch, -0.13 * sit) * yaw
        };
        // Keep both hip sockets level on an imported skirt rig. The spine
        // still carries the pose-specific lean and idle weight shifts.
        if !style.lying() && self.parts.iter().any(|part| !part.seat_panel.is_empty()) {
            let axis = rotation * body.side;
            if let Some(level) = (axis - up * axis.y).try_normalize() {
                let correction = Quat::from_rotation_arc(axis, level);
                rotation = Quat::IDENTITY.slerp(correction, sit) * rotation;
            }
        }
        let pivot = world[hips].w_axis.truncate();
        let pelvis = pivot + rotation * (body.center - pivot);
        let pad = if pose == Side { 0.18 } else { 0.12 };
        let shift = shift.lerp(edge + up * (pad * body.length) - pelvis, lie);
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        local[hips].t += parent.inverse().transform_vector3(shift);
        hands::world_delta(self, local, world, hips, rotation);
        self.world_into(local, world);
        let bends = match pose {
            Dangle => [0.11, 0.055, -0.06],
            CrossAnkles => [0.20, 0.12, -0.14],
            Brace => [-0.14, -0.045, 0.16],
            Tuck => [0.19, 0.15, -0.11],
            Side => [-0.17, -0.14, -0.16],
            Prone => [-0.21, -0.24, -0.38],
            Recline => [-0.32, -0.20, -0.28],
        };
        for (bone, tilt, prepare, roll) in [
            ("spine", bends[0], 0.18 * anticipation + 0.035 * cushion, 0.45 * lean),
            ("chest", bends[1], 0.10 * anticipation + 0.011 * sway, 0.55 * lean),
            ("neck", bends[2], -0.13 * anticipation, -0.60 * lean),
        ] {
            let joint = self.bones.get(bone).or_else(|| {
                if bone == "neck" { self.bones.get("head") } else { None }
            });
            if let Some(&i) = joint {
                let mut bend = if style.lying() {
                    Quat::from_axis_angle(axis, tilt * lie)
                } else {
                    Quat::from_axis_angle(pitch, tilt * sit)
                };
                if bone == "neck" && matches!(pose, Prone | Recline) {
                    let look = if pose == Prone { -0.68 } else { 0.52 };
                    bend = Quat::from_axis_angle(up.cross(camera_side), look * lie) * bend;
                }
                let tilt_sideways = Quat::from_axis_angle(up.cross(side), roll);
                hands::world_delta(self, local, world, i, tilt_sideways * bend * Quat::from_axis_angle(pitch, prepare));
                self.world_into(local, world);
            }
        }

        let contact = state.contact.as_ref().map(|value| value.target);
        let hands_busy = matches!(reach.or(contact), Some(Target::Hem(_)))
            || matches!(state.effect(), Some((Effect::Spray, _)));
        for (index, sign, delay) in [(0, 1., 0.), (1, -1., 0.075)] {
            let Some((leg, _)) = self.foot_chain(index) else {
                continue;
            };
            let [thigh, knee, ankle] = leg;
            let [hip, knee_pos, ankle_pos] = leg.map(|i| world[i].w_axis.truncate());
            let upper = hip.distance(knee_pos);
            let lower = knee_pos.distance(ankle_pos);
            let length = upper + lower;
            let out = side * sign;
            let leading = sign == lead;
            let stagger = sign * lead;
            // Pick up the legs while the carry pose is fading, before they can straighten.
            let legs = ease(phase, 0.015 + delay, 0.67 + delay) * (1. - 0.45 * state.torso_hold);
            if legs > 0. {
                let base = leg.map(|i| local[i].r);
                let foot_rotation = hands::rotation(world[ankle]);
                let foot_pad = edge.y + length * 0.075 - hip.y;
                let (offset, pole, toes) = match pose {
                    CrossAnkles => (
                        forward * (upper + lower * (0.04 + stagger * 0.17 + 0.045 * sway))
                            - up * (lower * 0.97 + upper * 0.10) - out * (length * 0.155),
                        forward + out * 0.14,
                        0.36 + stagger * 0.08,
                    ),
                    Brace if !leading => (
                        forward * (upper * 0.97 + lower * (0.54 + 0.05 * sway))
                            - up * (lower * 0.92) + out * (length * 0.09),
                        forward + out * 0.12,
                        0.52,
                    ),
                    Tuck => (
                        forward * (length * (0.48 + 0.05 * stagger))
                            + up * foot_pad + out * (length * 0.035),
                        up + out * 0.22 + forward * 0.20,
                        0.05,
                    ),
                    Side => {
                        let reach = if leading { 0.95 } else { 0.66 };
                        let mut v = (-along * reach + facing * (0.035 - stagger * 0.055)) * length;
                        let pad = foot_pad + if leading { 0. } else { 0.10 * length };
                        v.y += (pad - v.y) * lie;
                        (v, facing + up * (if leading { 0.05 } else { 0.55 }), 0.40)
                    }
                    Prone => {
                        // The knees bear weight while the heels alternate above the edge.
                        let kick = 0.91 + stagger * (0.24 + 0.32 * sway);
                        let drop = ((hip.y - edge.y - 0.06 * length) * lie).clamp(-upper, upper);
                        let run = (upper * upper - drop * drop).max(0.).sqrt();
                        (
                            -along * (run + lower * kick.cos()) + facing * (drop - lower * kick.sin())
                                + across * (sign * length * 0.055),
                            facing + across * (0.07 * sign),
                            kick + 0.32,
                        )
                    }
                    Recline => {
                        let reach = if leading { 0.51 } else { 0.96 };
                        let mut v = -along * (reach * length) + across * (sign * length * 0.04);
                        v.y += (foot_pad - v.y) * lie;
                        (v, facing + across * (sign * 0.12), if leading { 0.08 } else { 0.46 })
                    }
                    Dangle | Brace => {
                        let swing = 0.09 + stagger * (0.12 * sway + 0.20 * (first - second) * idle);
                        (
                            forward * (upper * (0.94 + stagger * 0.055) + lower * swing.sin())
                                - up * (upper * 0.15 + lower * 0.96 * swing.cos()) + out * (length * 0.035),
                            forward + out * 0.09,
                            0.28 + 0.26 * swing,
                        )
                    }
                };
                self.place_ankle(local, world, leg, hip + offset, pole);
                let toes_down = Quat::from_axis_angle(along.cross(facing).normalize(), toes);
                let foot_delta =
                    toes_down * foot_rotation * hands::rotation(world[ankle]).inverse();
                hands::world_delta(self, local, world, ankle, foot_delta);
                for (i, start) in leg.into_iter().zip(base) {
                    local[i].r = start.slerp(local[i].r, legs).normalize();
                }
                self.world_into(local, world);
            }

            let arms = ease(phase, 0.26 + delay, 0.89 + delay) * weight;
            let lifting = matches!(state.activity(), Activity::Lift(zone) if wardrobe::lift_uses_hand(zone, sign));
            if arms <= 0. || hands_busy || lifting {
                continue;
            }
            let [upper_arm, elbow, wrist, middle] =
                ARMS[index].map(|name| self.bones.get(name).copied());
            let (Some(upper_arm), Some(elbow), Some(wrist)) = (upper_arm, elbow, wrist) else {
                continue;
            };
            let chain = [upper_arm, elbow, wrist];
            let base = chain.map(|i| local[i].r);
            let thigh_pos = world[thigh].w_axis.truncate();
            let knee_pos = world[knee].w_axis.truncate();
            let adjust = if leading { first } else { second };
            let arc = |t: f32| 4. * t * (1. - t);
            let mut palm = -up;
            let mut curl = 0.045 + 0.035 * stagger * sway;
            let fingers_toward = if matches!(pose, Prone | Recline) || pose == Side && leading {
                // Project the upper arm onto the ledge. Pinning the elbow keeps a supporting
                // forearm from floating as the chest breathes or the head follows the pointer.
                let shoulder = world[upper_arm].w_axis.truncate();
                let humerus = shoulder.distance(world[elbow].w_axis.truncate());
                let drop = (shoulder.y - edge.y - 0.045 * length).clamp(0., humerus);
                let run = (humerus * humerus - drop * drop).max(0.).sqrt();
                let base = shoulder - up * drop;
                // A forearm pointing at the chin would continue through the face at the fingers.
                let (support, aim, fingers) = match pose {
                    Prone => {
                        curl = 0.01;
                        let inward = camera_side * stagger;
                        let elbow = base + (headward - inward * 0.65).normalize() * run;
                        let along_edge = headward + inward * 0.48 - up * 0.05;
                        (elbow, elbow + along_edge * length, headward + inward * 0.05 - up * 0.06)
                    }
                    Side => {
                        let head = self.bones.get("head").map_or(shoulder, |&i| world[i].w_axis.truncate());
                        let cradle = head + (headward * 0.045 - up * 0.10 - camera_side * 0.08) * length;
                        // Intersect the two arm lengths on the support plane, choosing the
                        // elbow towards the viewer. Clamp to the nearest point if out of reach.
                        let forearm = world[elbow].w_axis.truncate().distance(world[wrist].w_axis.truncate());
                        let delta = cradle - base;
                        let flat = delta - up * delta.y;
                        let axis = flat.try_normalize().unwrap_or(headward);
                        let x = ((delta.length_squared() + run * run - forearm * forearm)
                            / (2. * flat.length().max(1e-6))).clamp(-run, run);
                        let z = (run * run - x * x).max(0.).sqrt();
                        let contact = base + axis * x + axis.cross(up) * (toward * z);
                        // Lead with a bent arm until the ledge is within reach. At first
                        // contact the two circles are tangent and the elbow would snap back.
                        let approach = shoulder + (headward * 0.64 + camera_side * 0.48 - up * 0.60) * humerus;
                        let elbow = approach.lerp(contact, ease(phase, 0.73, 0.95));
                        palm = up - headward * 0.47 + camera_side * 0.50;
                        (elbow, cradle, headward + up * 0.65 - camera_side * 0.28)
                    }
                    _ => {
                        let elbow = base + (headward + camera_side * (stagger * 0.32)).normalize() * run;
                        (elbow, elbow - headward * length, -headward)
                    }
                };
                self.align_chain(local, world, chain, support, aim);
                fingers
            } else {
                let lap = thigh_pos.lerp(knee_pos, 0.58 + stagger * 0.07)
                    + (up * 0.11 + out * (0.045 + 0.04 * anticipation)) * length;
                let (goal, pole, fingers) = match pose {
                    Dangle => {
                        let beside = edge + (out * 0.245 + forward * 0.035 + up * 0.018) * length;
                        let lift = (up * 0.085 + out * 0.06) * (arc(adjust) * length);
                        (
                            lap.lerp(beside, adjust) + lift,
                            out - forward * 0.45,
                            forward + out * (0.75 * adjust) - up * (0.14 + 0.315 * adjust),
                        )
                    }
                    CrossAnkles => {
                        // Alternate which wrist passes over the other on the way into the lap.
                        let fold = first + second;
                        let top = if leading { second } else { first };
                        let together = pelvis + shift + (forward * 0.24 + out * 0.055 + up * 0.105) * length;
                        let lift = up * ((0.06 * top + 0.045 * arc(fold)) * length);
                        curl += top * 0.08;
                        (
                            lap.lerp(together, fold) + lift,
                            out - forward * 0.45,
                            forward.lerp(forward * 0.45 - out, fold) - up * 0.09,
                        )
                    }
                    Brace if leading => {
                        curl = 0.;
                        (
                            edge + (out * 0.26 - forward * 0.255) * length,
                            out * 0.50 - forward * 0.90,
                            out * 0.82 + forward * 0.48 - up * 0.14,
                        )
                    }
                    Brace => {
                        let slide = first - second;
                        let rest = thigh_pos.lerp(knee_pos, 0.39 + 0.055 * slide)
                            + (up * 0.11 + out * (0.055 - 0.022 * slide)) * length;
                        curl += 0.05 * second;
                        (
                            rest,
                            out - forward * 0.45,
                            forward - out * (0.20 + 0.06 * slide) - up * 0.11,
                        )
                    }
                    Tuck => {
                        let hug = adjust;
                        let shin = knee_pos.lerp(world[ankle].w_axis.truncate(), 0.27)
                            + (forward * 0.105 + out * 0.055) * length;
                        let rest = knee_pos + (up * 0.071 - out * 0.04) * length;
                        let lift = (forward * 0.055 + up * 0.05) * (arc(hug) * length);
                        palm = palm.lerp(-forward - out * 0.25, hug);
                        curl += 0.15 * hug;
                        (
                            rest.lerp(shin, hug) + lift,
                            out - up * 0.75,
                            -out + forward * 0.22 - up * (0.10 + 0.42 * hug),
                        )
                    }
                    Side => (
                        thigh_pos.lerp(knee_pos, 0.48) + (up * 0.10 + camera_side * 0.065) * length,
                        up - camera_side * 0.62,
                        -headward + camera_side * 0.38,
                    ),
                    Prone | Recline => unreachable!("both elbows support this pose"),
                };
                self.solve_end_pole(local, world, chain, goal, pole, 0.9);
                fingers
            };
            let side_name = if index == 0 { "left" } else { "right" };
            let orient = !style.lying() || pose == Prone || (pose == Side && leading);
            let hand = self.hands.iter().find(|h| h.side == side_name && orient);
            let oriented = hand.is_some_and(|hand| {
                hand.relax_fingers(self, local, arms);
                hand.grip_edge(self, local, curl * arms);
                // Long forearms can otherwise fold the wrist back at a fixed support.
                let forearm = (world[wrist].w_axis - world[elbow].w_axis).truncate();
                let along = match (forearm.try_normalize(), fingers_toward.try_normalize()) {
                    (Some(axis), Some(aim)) => hands::limit(Quat::from_rotation_arc(axis, aim), 1.40) * axis,
                    _ => fingers_toward,
                };
                hand.orient(self, local, world, along, palm, 1.)
            });
            if let Some(middle) = middle.filter(|_| !oriented) {
                let fingers = (world[middle].w_axis - world[wrist].w_axis)
                    .truncate()
                    .try_normalize();
                if let (Some(fingers), Some(direction)) = (fingers, fingers_toward.try_normalize()) {
                    let turn = Quat::from_rotation_arc(fingers, direction);
                    hands::world_delta(self, local, world, wrist, hands::limit(turn, 1.15));
                }
            }
            for (i, start) in chain.into_iter().zip(base) {
                local[i].r = start.slerp(local[i].r, arms).normalize();
            }
            self.world_into(local, world);
        }
    }
}

#[test]
fn procedural_ledge_hand_rests_are_long_and_varied() {
    let mut rests = Vec::new();
    let mut held_ms = 0_u32;
    for ms in (800..300_800).step_by(100) {
        let (first, second) = resting_hands(0, ms);
        assert!(first == 0. || second == 0.);
        if first + second == 0. || first + second == 1. {
            held_ms += 100;
        } else if held_ms > 0 {
            rests.push(held_ms);
            held_ms = 0;
        }
    }
    assert!(rests.len() >= 7 && rests.iter().all(|ms| (25_000..=40_100).contains(ms)), "{rests:?}");
    assert!(rests.windows(2).any(|pair| pair[0].abs_diff(pair[1]) > 1_000), "{rests:?}");
}
