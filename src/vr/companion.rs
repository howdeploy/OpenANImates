//! Capture a wrist only on a fresh grip. Goals are stored in avatar coordinates.
use super::{Mat4, Model, Room, Vec3};
use crate::Target;
#[path = "pair.rs"]
mod pair;

#[derive(Clone, Copy)]
struct Hold {
    hand: usize,
    start: Vec3,
    offset: Vec3,
    blend: f32,
    stretched: f32,
}
#[derive(Default)]
pub(super) struct Contact {
    palms: [Option<Vec3>; 2],
    wrists: [Option<Vec3>; 2],
    elbows: [Option<Vec3>; 2],
    tension: [Vec3; 2],
    local_tension: [Vec3; 2],
    held: [Option<Hold>; 2],
    pub pair: Option<pair::Pair>,
    pub goals: [Option<Vec3>; 2],
}

impl Contact {
    fn update_pair(&mut self, raw: [Option<Vec3>; 2], root: Vec3, yaw: f32, eye: Vec3) {
        if let [Some(a), Some(b)] = self.held {
            if let (Some(left), Some(right)) = (raw[a.hand], raw[b.hand]) {
                if self.pair.is_none() {
                    for (h, p) in self.held.iter_mut().flatten().zip([left, right]) {
                        h.start = p - root;
                    }
                }
                let pair = self
                    .pair
                    .get_or_insert_with(|| pair::Pair::new(yaw, eye - root));
                let rotation = pair.advance([left, right]);
                for hold in self.held.iter_mut().flatten() {
                    hold.start = rotation * hold.start;
                    hold.offset = rotation * hold.offset;
                }
                return;
            }
        }
        if self.pair.take().is_some() {
            for h in self.held.iter_mut().flatten() {
                if let Some(p) = raw[h.hand] {
                    h.start = p - root;
                }
            }
        }
    }

    pub(super) fn guidance(&self, hand: usize, relative: Vec3) -> Option<(&'static str, Vec3)> {
        let i = self
            .held
            .iter()
            .position(|h| h.is_some_and(|hold| hold.hand == hand))?;
        Some((
            ["left wrist", "right wrist"][i],
            relative - self.held[i]?.start,
        ))
    }
    pub(super) fn owns(&self, i: usize) -> bool {
        self.held.iter().flatten().any(|h| h.hand == i)
    }
    pub(super) fn attachment(&self, hand: usize) -> Option<(Vec3, f32)> {
        let i = self
            .held
            .iter()
            .position(|h| h.is_some_and(|h| h.hand == hand))?;
        Some((self.palms[i]?, self.held[i]?.blend))
    }
}

impl Room {
    pub(in crate::ui) fn vr_wrist_goals(&self) -> [Option<Vec3>; 2] {
        self.vr.companion.goals
    }

    pub(in crate::ui) fn vr_arm_tension(&self) -> [Vec3; 2] {
        self.vr.companion.local_tension
    }

    pub(super) fn take_wrist(&mut self, hand: usize) -> bool {
        self.capture_wrist(hand, 0.16)
    }
    pub(super) fn capture_wrist(&mut self, hand: usize, reach: f32) -> bool {
        if self.vr_contact_blocked() || self.vr_occupied(hand) {
            return false;
        }
        let Some(palm) = self.vr.input.pads[hand].grip.map(|g| g.w_axis.truncate()) else {
            return false;
        };
        // A fingertip touching the wrist retracts the entire displayed hand. Use the
        // tracked palm for intent, but reject wrists hidden behind the torso.
        let tracked = self.vr.raw_grip[hand].unwrap_or(palm);
        let c = &mut self.vr.companion;
        const SKIN: f32 = 0.008;
        let mut closest = reach;
        let mut selected = None;
        for (i, p) in c.wrists.iter().enumerate() {
            let Some(p) = p else { continue };
            let center = c.palms[i].unwrap_or(*p);
            if c.held[i].is_some() {
                continue;
            }
            // Test visibility at the selected point along the forearm.
            let arm = c.elbows[i].unwrap_or(*p) - *p;
            for q in [tracked, palm] {
                let t = (q - *p).dot(arm) / arm.length_squared().max(1e-8);
                for point in [center, *p + arm * t.clamp(0., 1.)] {
                    let distance = point.distance(q);
                    if distance >= closest
                        || self.body_space.grip(self.eye, point, SKIN).distance(point) > 0.16 + SKIN
                    {
                        continue;
                    }
                    closest = distance;
                    selected = Some((i, *p));
                }
            }
        }
        let Some((i, p)) = selected else { return false };
        c.held[i] = Some(Hold {
            hand,
            start: tracked - self.resident.position,
            offset: p - tracked,
            blend: 0.,
            stretched: 0.,
        });
        self.resident.stop_walking();
        true
    }

    pub(super) fn vr_wrists(&mut self, model: &Model, transform: Mat4) {
        let blocked = self.vr_contact_blocked();
        let occupied = [self.vr_prop_busy(0), self.vr_prop_busy(1)];
        let standing = self.can_guide();
        let c = &mut self.vr.companion;
        if standing && self.vr.input.pads.iter().all(|p| p.holding()) {
            c.update_pair(
                self.vr.raw_grip,
                self.resident.position,
                self.resident.yaw,
                self.eye,
            );
        } else if !standing {
            c.pair = None;
        }
        c.wrists = [Target::LeftHand, Target::RightHand].map(|t| {
            model
                .anchor(t)
                .map(|p| transform.transform_point3(p))
                .filter(|p| p.is_finite())
        });
        c.elbows = [8, 12].map(|b| {
            model.vr_bones[b]
                .map(|m| transform.transform_point3(m.w_axis.truncate()))
                .filter(|v| v.is_finite())
        });
        c.palms = std::array::from_fn(|i| {
            model.vr_palms[i]
                .map(|p| transform.transform_point3(p))
                .filter(|p| p.is_finite())
                .or(c.wrists[i])
        });
        let dt = self.vr.comfort.dt.clamp(0., 0.05);
        let mut tension = [Vec3::ZERO; 2];
        let inverse = transform.inverse();
        c.goals = [None; 2];
        for i in 0..2 {
            let Some(mut hold) = c.held[i].take() else {
                continue;
            };
            let Hold { hand, offset, .. } = hold;
            let Some(wrist) = c.wrists[i] else { continue };
            let Some(p) = self.vr.raw_grip[hand] else {
                continue;
            };
            if !self.vr.input.pads[hand].holding() || occupied[hand] || blocked || !p.is_finite() {
                continue;
            }
            // The solver can saturate at arm length during a turn or a
            // delayed step. Release only on a sustained, unreachable pull.
            let error = (p + offset).distance(wrist);
            hold.stretched = if error > 0.85 {
                hold.stretched + dt
            } else {
                0.
            };
            if hold.stretched >= 0.85 || error > 1.8 {
                continue;
            }
            hold.blend += (1. - hold.blend) * (1. - (-22. * dt).exp());
            let goal = inverse.transform_point3(p + offset);
            if goal.is_finite() {
                c.goals[i] = Some(goal);
                c.held[i] = Some(hold);
                tension[i] = (p - self.resident.position - hold.start).clamp_length_max(0.35);
            }
        }
        if c.held.iter().any(Option::is_none) && c.pair.is_some() {
            c.update_pair(
                self.vr.raw_grip,
                self.resident.position,
                self.resident.yaw,
                self.eye,
            );
            tension = [Vec3::ZERO; 2];
        }
        // Filter room displacement, never feedback from solved IK.
        for (i, target) in tension.into_iter().enumerate() {
            c.tension[i] = c.tension[i].lerp(target, 1. - (-13. * dt).exp());
            let v = inverse.transform_vector3(c.tension[i]);
            c.local_tension[i] = v.normalize_or_zero() * c.tension[i].length();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_settings_releases_wrist_and_book_blocks_regrab() {
        let mut r = Room::default();
        let mut model = Model::default();
        model.anchors.push((Target::LeftHand, Vec3::ZERO));
        r.vr.input.pads[1].grip = Some(Mat4::IDENTITY);
        r.vr.input.pads[1].grab = 1.;
        r.vr.raw_grip[1] = Some(Vec3::ZERO);
        r.vr_wrists(&model, Mat4::IDENTITY);
        assert!(r.take_wrist(1));
        r.tv.visible = true;
        r.vr_wrists(&model, Mat4::IDENTITY);
        assert!(!r.vr.companion.owns(1));
        assert!(!r.take_wrist(1));
        r.tv.visible = false;
        assert!(r.take_wrist(1));
        r.vr.settings.pose = Some(Mat4::IDENTITY);
        r.vr_wrists(&model, Mat4::IDENTITY);
        assert!(r.vr_wrist_goals().iter().all(Option::is_none));
        r.vr.settings.pose = None;
        r.vr.loose[1] = Some(super::super::Object::Book(1));
        assert!(!r.take_wrist(1));
    }
    #[test]
    fn forearm_selects_hand_before_generic_body_grab() {
        for t in [0., 0.5, 0.95, 1.] {
            let mut r = Room::default();
            let mut m = Model::default();
            m.anchors.push((Target::LeftHand, Vec3::ZERO));
            m.vr_bones[8] = Some(Mat4::from_translation(Vec3::Y * 0.28));
            let p = Vec3::Y * (0.28 * t) + Vec3::Z * 0.11;
            r.vr.raw_grip[1] = Some(p);
            r.vr.input.pads[1].grip = Some(Mat4::from_translation(p));
            r.vr.input.pads[1].grab = 1.;
            r.vr_wrists(&m, Mat4::IDENTITY);
            r.vr_grab(1);
            r.vr_wrists(&m, Mat4::IDENTITY);
            assert_eq!(r.vr_wrist_goals()[0], Some(Vec3::ZERO));
            assert_eq!(r.vr_arm_tension(), [Vec3::ZERO; 2]);
        }
    }
    #[test]
    fn wrist_goals_follow_model_scale_and_release() {
        let mut r = Room::default();
        let mut model = Model::default();
        model.anchors.push((Target::RightHand, Vec3::Y));
        let m = Mat4::from_scale(Vec3::splat(2.));
        r.vr_wrists(&model, m);
        r.vr.input.pads[0].grip = Some(Mat4::from_translation(Vec3::Y * 2.));
        r.vr.input.pads[0].grab = 1.;
        assert!(r.take_wrist(0));
        r.vr.raw_grip[0] = Some(Vec3::Y * 2. + Vec3::X * 0.1);
        r.vr_wrists(&model, m);
        assert!(r.vr_wrist_goals()[1]
            .unwrap()
            .abs_diff_eq(Vec3::Y + Vec3::X * 0.05, 1e-5));
        r.vr.raw_grip[0] = None;
        r.vr_wrists(&model, m);
        assert!(r.vr_wrist_goals()[1].is_none());
    }
}
