//! A push is unilateral. Keep one contact on the bone while the palm presses,
//! and measure travel from the original contact, not the last corrected pose.
use super::{Body, Pull, Vec3};

#[derive(Clone, Copy)]
pub(super) struct Pressure {
    bone: usize,
    local: Vec3,
    surface: Vec3,
    palm: Vec3,
    inward: Vec3,
    depth: f32,
    weight: f32,
    missing: f32,
}
impl Body {
    fn start_press(&self, hand: Vec3, palm: Vec3, contact: Option<Vec3>) -> Option<Pressure> {
        let surface = contact?;
        let (bone, point) = self.nearest(surface)?;
        let segment = self.segments.iter().find(|s| s.bone == bone)?;
        let normal = (segment.axis_point(point) - point).try_normalize()?;
        let frame = self.frames[bone]?;
        let travel = hand - palm;
        let inward = travel.try_normalize()?;
        if travel.dot(normal) < 0.003 {
            return None;
        }
        Some(Pressure {
            bone,
            local: frame.inverse().transform_point3(surface),
            surface,
            palm,
            inward,
            depth: 0.,
            weight: 0.,
            missing: 0.,
        })
    }

    pub(super) fn press(
        &mut self,
        i: usize,
        hand: Vec3,
        palm: Vec3,
        contact: Option<Vec3>,
        dt: f32,
    ) {
        let Some(mut p) = self.presses[i]
            .take()
            .or_else(|| self.start_press(hand, palm, contact))
        else {
            return;
        };
        let Some(frame) = self.frames[p.bone] else {
            return;
        };
        let delta = hand - p.palm;
        let depth = delta.dot(p.inward);
        let slip = (delta - depth * p.inward).length();
        let current = frame.transform_point3(p.local);
        if !delta.is_finite() || current.distance(p.surface) > 0.26 || delta.length() > 0.60 {
            return;
        }
        let pressing = depth > 0.001 && slip < 0.085 && (hand - palm).dot(p.inward) > 0.0005;
        p.missing = if pressing { 0. } else { p.missing + dt };
        // Brief gaps are normal when the animated skin moves away from the hand.
        let active = p.missing < 0.055 && depth > 0. && slip < 0.10;
        let rate = if active { 24. } else { 15. };
        let blend = 1. - (-rate * dt).exp();
        let target = if active { depth.clamp(0., 0.095) } else { 0. };
        p.depth += (target - p.depth) * blend;
        p.weight += ((if active { 0.64 } else { 0. }) - p.weight) * blend;
        if !active && p.weight < 0.008 {
            return;
        }
        self.pulls[i] = Some(Pull {
            bone: p.bone,
            local: p.local,
            goal: self
                .transform
                .inverse()
                .transform_point3(p.surface + p.inward * p.depth),
            weight: p.weight,
        });
        self.presses[i] = Some(p);
    }
}
