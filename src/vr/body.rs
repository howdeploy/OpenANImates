//! VR-only physical animation. Retain the picked point in bone space, and
//! smooth the hand target in metres before solving the animated hierarchy.
use super::{Mat4, Model, Room, Vec3};
use crate::ui::rig::wrist_ik::{Frames, Pull};

#[derive(Clone, Copy)]
struct Segment {
    bone: usize,
    a: Vec3,
    b: Vec3,
    r: f32,
}
impl Segment {
    fn axis_point(self, p: Vec3) -> Vec3 {
        let d = self.b - self.a;
        self.a + d * ((p - self.a).dot(d) / d.length_squared().max(1e-8)).clamp(0., 1.)
    }
    fn surface(self, p: Vec3) -> Vec3 {
        let c = self.axis_point(p);
        c + (p - c).try_normalize().unwrap_or(Vec3::Z) * self.r
    }
}

#[derive(Clone, Copy)]
struct Grip {
    bone: usize,
    local: Vec3,
    offset: Vec3,
    rest: Vec3,
    point: Vec3,
    velocity: Vec3,
    weight: f32,
    held: bool,
}
impl Grip {
    fn follow(&mut self, goal: Vec3, dt: f32) {
        // Closed-form critically damped spring, independent of headset refresh.
        let omega = if self.held { 29. } else { 20. };
        let decay = (-omega * dt).exp();
        let delta = self.point - goal;
        let c = self.velocity + omega * delta;
        self.point = goal + (delta + c * dt) * decay;
        self.velocity = (self.velocity - c * (omega * dt)) * decay;
        let target = if self.held { 1. } else { 0. };
        self.weight = target + (self.weight - target) * decay;
    }
}

#[derive(Default)]
pub(super) struct Body {
    recoil: Option<(Vec3, Vec3, f32)>,
    frames: Frames,
    segments: Vec<Segment>,
    grips: [Option<Grip>; 2],
    presses: [Option<pressure::Pressure>; 2],
    transform: Mat4,
    pulls: [Option<Pull>; 2],
}

mod pressure;
mod surface;
#[cfg(test)]
mod tests;

impl Body {
    pub(super) fn recoil(&mut self, hit: Option<(Vec3, Vec3)>, dt: f32) {
        if let Some((at, d)) = hit {
            self.recoil = Some((at, d, 1.));
        }
        let Some((at, d, weight)) = self.recoil else {
            return;
        };
        let next = weight * (-18. * dt.max(0.)).exp();
        self.recoil = (next > 0.02).then_some((at, d, next));
        let Some((bone, p)) = self.nearest(at) else {
            return;
        };
        if p.distance(at) > 0.38 {
            return;
        }
        let Some(m) = self.frames[bone] else { return };
        let Some(slot) = self.pulls.iter_mut().find(|p| p.is_none()) else {
            return;
        };
        *slot = Some(Pull {
            bone,
            local: m.inverse().transform_point3(p),
            goal: self.transform.inverse().transform_point3(p + d),
            weight,
        });
    }
    fn nearest(&self, point: Vec3) -> Option<(usize, Vec3)> {
        self.segments
            .iter()
            .map(|s| (s.bone, s.surface(point)))
            .min_by(|a, b| {
                a.1.distance_squared(point)
                    .total_cmp(&b.1.distance_squared(point))
            })
    }
    // Use the same cap for finger collision and gesture recognition.
    pub(super) fn crown(&self) -> Option<(Vec3, Vec3, f32)> {
        let head = self.segments.iter().find(|s| s.bone == 5)?;
        Some((head.b, (head.b - head.a).try_normalize()?, head.r))
    }
    pub(super) fn room_to_model(&self) -> Option<Mat4> {
        (self.frames[0].is_some()
            && self.transform.is_finite()
            && self.transform.determinant().abs() > 1e-10)
            .then(|| self.transform.inverse())
    }
    pub(super) fn tension(&self, i: usize) -> Option<Vec3> {
        let g = self.grips[i].filter(|g| g.held)?;
        Some(g.point - self.frames[g.bone]?.transform_point3(g.local))
    }
    pub(super) fn held(&self, i: usize) -> bool {
        self.grips[i].is_some_and(|g| g.held)
    }
}
impl Room {
    pub(in crate::ui) fn vr_holding_body(&self) -> bool {
        self.vr.body.held(0) || self.vr.body.held(1)
    }
    pub(in crate::ui) fn vr_pulls(&self) -> [Option<Pull>; 2] {
        self.vr.body.pulls
    }

    pub(in crate::ui::game) fn vr_body_shape(&mut self, m: &Model, transform: Mat4) {
        let s = &mut self.vr.body;
        s.segments.clear();
        self.body_space.1.clear();
        s.transform = transform;
        s.frames = m.vr_bones.map(|f| {
            f.map(|v| transform * v)
                .filter(|v| v.is_finite() && v.determinant().abs() > 1e-12)
        });
        let at = |b: usize| s.frames[b].map(|f| f.w_axis.truncate());
        let (Some(hips), Some(head)) = (at(0), at(5)) else {
            *s = Body::default();
            return;
        };
        // Follow the chain so leaning or nodding cannot shrink every collider.
        // Optional chest/neck joints can be absent on VRM 0.x or 1.0 rigs.
        let mut previous = hips;
        let mut length = 0.;
        for joint in (1..=5).filter_map(at) {
            length += previous.distance(joint);
            previous = joint;
        }
        let scale = (length / 0.70).clamp(0.55, 1.65);
        let mut add = |bone: usize, end: Vec3, r: f32| {
            let Some(a) = at(bone) else { return };
            let r = r * scale;
            if a.distance(end) > 1.1 * scale {
                return;
            }
            let n = (a.distance(end) / (r * 0.9)).ceil().clamp(1., 16.) as usize;
            for k in 0..=n {
                self.body_space
                    .1
                    .push((a.lerp(end, k as f32 / n as f32), r));
            }
            s.segments.push(Segment { bone, a, b: end, r });
        };
        for (i, r) in [0.127, 0.109, 0.127, 0.112, 0.065].into_iter().enumerate() {
            if let Some(mut b) = ((i + 1)..=5).find_map(at) {
                if b == head && i < 4 {
                    if let Some(a) = at(i) {
                        // Missing neck joints must not extend a torso capsule over the face.
                        b += (a - b).normalize_or_zero() * (0.14 * scale).min(a.distance(b) * 0.45);
                    }
                }
                add(i, b, r);
            }
        }
        let up = transform
            .transform_vector3(m.head_axes.unwrap_or_default() * Vec3::Y)
            .normalize_or_zero();
        // Extra clearance for hair along the head axis, without increasing
        // the radius at the face or moving the skeleton.
        // A head joint may be at the skull base or much closer to the eyes.
        // Preserve the usual placement and correct only atypical pivots.
        let shift = m
            .vr_eye_targets
            .and_then(|eyes| {
                let [a, b] = eyes.map(|e| transform.transform_point3(e));
                let height = ((a + b) * 0.5 - head).dot(up) / scale;
                if !(0.018..0.18).contains(&a.distance(b)) || !(-0.06..0.20).contains(&height) {
                    return None;
                }
                Some((height - height.clamp(0.075, 0.105)).clamp(-0.08, 0.075))
            })
            .unwrap_or(0.);
        add(5, head + up * ((0.114 + shift) * scale), 0.112);
        for side in 0..2 {
            let arm = 6 + 4 * side;
            let leg = 14 + 4 * side;
            for (bone, r) in [
                (arm, 0.061),
                (arm + 1, 0.055),
                (arm + 2, 0.043),
                (leg, 0.084),
                (leg + 1, 0.058),
                (leg + 2, 0.045),
            ] {
                if let Some(end) = at(bone + 1) {
                    add(bone, end, r);
                }
            }
            if let (Some(w), Some(e)) = (at(arm + 3), at(arm + 2)) {
                add(
                    arm + 3,
                    w + (w - e).normalize_or_zero() * 0.085 * scale,
                    0.041,
                );
            }
            if at(leg + 3).is_none() {
                if let Some((_, toe, _)) = m.feet[side] {
                    add(leg + 2, transform.transform_point3(toe), 0.045);
                }
            }
        }
        surface::fit(
            &mut self.body_space.1,
            &m.vr_skin,
            transform,
            &s.frames,
            scale,
        );
    }

    pub(super) fn vr_take_body(&mut self, i: usize) -> bool {
        if self.vr_contact_blocked() {
            return false;
        }
        let Some(pad) = self.vr.input.pads[i].grip else {
            return false;
        };
        let palm = pad.w_axis.truncate();
        let tracked = self.vr.raw_grip[i].unwrap_or(palm);
        let skin = self.vr.skin_contact(i, &self.body_space);
        let body = &mut self.vr.body;
        let Some((bone, at)) = body.nearest(skin.unwrap_or(palm)) else {
            return false;
        };
        if matches!(bone, 9 | 13)
            || (matches!(bone, 8 | 12)
                && body.frames[bone + 1]
                    .is_some_and(|m| m.w_axis.truncate().distance(tracked) < 0.112))
        {
            return false;
        }
        if at.distance(palm) > 0.19
            || at.distance(tracked) > 0.22
            || (skin.is_none() && at.distance(palm) > 0.086)
        {
            return false;
        }
        if body.grips[1 - i].is_some_and(|g| g.held && g.point.distance(at) < 0.045) {
            return false;
        }
        let Some(frame) = body.frames[bone] else {
            return false;
        };
        let local = frame.inverse().transform_point3(at);
        body.grips[i] = Some(Grip {
            bone,
            local,
            offset: at - tracked,
            rest: body.transform.inverse().transform_point3(at),
            point: at,
            velocity: Vec3::ZERO,
            weight: 0.,
            held: true,
        });
        self.resident.stop_walking();
        true
    }

    pub(in crate::ui::game) fn vr_body_tick(&mut self, dt: f32) {
        let dt = dt.clamp(0., 0.05);
        let blocked = self.vr_contact_blocked();
        let occupied = [self.vr_prop_busy(0), self.vr_prop_busy(1)];
        for i in 0..2 {
            let raw = self.vr.raw_grip[i];
            let pad = self.vr.input.pads[i];
            let contact = self.vr.skin_contact(i, &self.body_space);
            let body = &mut self.vr.body;
            body.pulls[i] = None;
            if blocked
                || occupied[i]
                || raw.is_none()
                || pad.grip.is_none()
                || self.vr.companion.owns(i)
            {
                body.grips[i] = None;
                body.presses[i] = None;
                continue;
            }
            let hand = raw.unwrap();
            if let Some(mut g) = body.grips[i].take() {
                body.presses[i] = None;
                let Some(frame) = body.frames[g.bone] else {
                    continue;
                };
                let current = frame.transform_point3(g.local);
                let goal = hand + g.offset;
                if !goal.is_finite() {
                    continue;
                }
                g.held &= pad.holding() && current.distance(goal) <= 0.55;
                g.follow(if g.held { goal } else { current }, dt);
                if g.held || g.weight > 0.008 {
                    // Keep full hand travel for balance steps. Limit only the
                    // spine solver so its target cannot follow a hand through the torso.
                    let mut target = g.point;
                    if g.bone <= 5 {
                        let rest = body.transform.transform_point3(g.rest);
                        target = rest + (target - rest).clamp_length_max(0.13);
                    }
                    body.pulls[i] = Some(Pull {
                        bone: g.bone,
                        local: g.local,
                        goal: body.transform.inverse().transform_point3(target),
                        weight: g.weight,
                    });
                    body.grips[i] = Some(g);
                }
            } else {
                body.press(i, hand, pad.grip.unwrap().w_axis.truncate(), contact, dt);
            }
        }
    }
}
