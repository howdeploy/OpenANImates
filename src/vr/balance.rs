//! Horizontal guidance only. The gait and floor remain owned by the room.
use super::super::navigation::Floor;
use super::{Room, Vec3};
use crate::ui::rig::RoomMotion;
#[derive(Default)]
pub(super) struct Balance {
    target: Vec3,
    speed: Vec3,
    kick: Vec3,
    leading: bool,
    neutral: Option<f32>,
    pair_yaw: Option<f32>,
    pivot: Option<(f32, f32)>,
}
const CATCH_UP_MPS: f32 = 2.15;
impl Balance {
    pub(super) fn guide(&mut self, d: Vec3) {
        self.track(d, false, None);
    }
    pub(super) fn lead(&mut self, d: Vec3) {
        self.track(d, true, None);
    }
    pub(super) fn dance(&mut self, d: Vec3, yaw: f32) {
        self.track(d, true, Some(yaw));
    }
    fn track(&mut self, d: Vec3, leading: bool, pair: Option<f32>) {
        if self.pair_yaw.is_some() != pair.is_some() {
            self.neutral = None;
            self.pivot = None;
        }
        self.pair_yaw = pair;
        self.leading = leading;
        let d = Vec3::new(d.x, 0., d.z);
        // Keep ordinary body pushes gentle. Wrist guidance has to catch up
        // with full stick speed (1.7 m/s), including acceleration after a pause.
        let (slack, gain, limit) = if leading {
            (
                if pair.is_some() { 0.028 } else { 0.075 },
                10.,
                CATCH_UP_MPS,
            )
        } else {
            (0.115, 6., 1.1)
        };
        self.target = d.normalize_or_zero() * ((d.length() - slack) * gain).clamp(0., limit);
        if self.target == Vec3::ZERO {
            self.speed = Vec3::ZERO;
        }
    }
    // Signed displacement relative to the first grip. The angle cannot
    // accumulate while a hand is held still. Complete each short footstep.
    fn turn(
        &mut self,
        yaw: &mut f32,
        eye: Vec3,
        loads: [Option<Vec3>; 2],
        walking: bool,
        dt: f32,
    ) -> Option<(f32, f32)> {
        if loads.iter().all(Option::is_none) {
            self.neutral = None;
            self.pivot = None;
            return None;
        }
        let base = *self.neutral.get_or_insert(*yaw);
        let ray = Vec3::new(eye.x, 0., eye.z).normalize_or_zero();
        let facing = glam::Quat::from_rotation_y(base) * Vec3::Z;
        let [left, right] = loads.map(Option::unwrap_or_default);
        let a = left.dot(ray);
        let b = right.dot(ray);
        let toward = if a.abs() > b.abs() { a } else { b };
        let lateral = facing.cross(ray).y;
        let twist = (right - left).dot(facing);
        let offset = (lateral * toward * 2.7 + twist * 1.25).clamp(-0.56, 0.56);
        let error = self.pair_yaw.unwrap_or(base + offset) - *yaw;
        let error = error.sin().atan2(error.cos());
        if walking {
            self.pivot = None;
            *yaw += (error * (1. - (-6. * dt).exp())).clamp(-1.9 * dt, 1.9 * dt);
            return None;
        }
        if self.pivot.is_none() {
            if error.abs() < 0.105 {
                return None;
            }
            self.pivot = Some((error.clamp(-0.32, 0.32), 0.));
        }
        let (angle, t) = self.pivot?;
        let next = (t + dt / 0.32).min(1.);
        *yaw += angle * (RoomMotion::turn_progress(next) - RoomMotion::turn_progress(t));
        self.pivot = (next < 1.).then_some((angle, next));
        self.pivot
    }
    // A close partner can block the player capsule before the tracked
    // hands move at all. Give her the first step, keeping floor checks.
    pub(super) fn make_room(&mut self, velocity: Vec3, to_partner: Vec3) {
        if self.pair_yaw.is_none() {
            return;
        }
        let delta = Vec3::new(to_partner.x, 0., to_partner.z);
        if delta.length() > 0.86 {
            return;
        }
        let away = delta.normalize_or_zero();
        let speed = velocity.dot(away).clamp(0., 0.78);
        if speed > 0. {
            self.target += away * (speed - self.target.dot(away)).max(0.);
        }
    }
    pub(super) fn bump(&mut self, d: Vec3) {
        self.kick = (Vec3::new(d.x, 0., d.z) * 7.).clamp_length_max(0.7);
    }
    fn advance(&mut self, dt: f32) -> Vec3 {
        let decay = (-14. * dt).exp();
        let step = self.target * dt + (self.speed - self.target) * ((1. - decay) / 14.);
        self.speed = self.target + (self.speed - self.target) * decay;
        let damp = (-8. * dt).exp();
        let push = self.kick * ((1. - damp) / 8.);
        self.kick *= damp;
        if self.kick.length() < 0.015 {
            self.kick = Vec3::ZERO;
        }
        (step + push).clamp_length_max(if self.leading {
            CATCH_UP_MPS * dt
        } else {
            1.2 * dt
        })
    }
}
impl Room {
    pub(super) fn can_guide(&self) -> bool {
        let r = &self.resident;
        !r.resting
            && r.rest.is_none()
            && r.sit == 0.
            && r.bag.is_none()
            && r.bed == 0.
            && !self.vr_contact_blocked()
    }
    pub(in crate::ui::game) fn vr_balance_step(
        &mut self,
        dt: f32,
        free: bool,
    ) -> Option<RoomMotion> {
        if !free || !self.vr_active() || !self.can_guide() {
            self.vr.balance = Balance::default();
            return None;
        }
        if let Some(pose) = self.vr_tail_step(dt) {
            return Some(pose);
        }
        self.guided_motion(dt)
    }
    pub(super) fn guided_motion(&mut self, dt: f32) -> Option<RoomMotion> {
        let dt = dt.clamp(0., 0.05);
        let mut step = self.vr.balance.advance(dt);
        let from = self.resident.position;
        if step.length_squared() <= 1e-12
            && !self.vr.balance.leading
            && self.vr.balance.neutral.is_none()
        {
            return None;
        }
        let mut floor = Floor::new(self);
        floor.player_radius(0.35);
        if step.length_squared() > 1e-12 && !floor.clear_guided(from, from + step, self.home.slide)
        {
            // Slide along a clear axis when brushing past furniture. Never
            // bypass a closed door or the player's personal space.
            let slide = [step * Vec3::X, step * Vec3::Z]
                .into_iter()
                .filter(|s| {
                    self.vr.balance.leading
                        && s.length_squared() > 1e-10
                        && floor.clear_guided(from, from + *s, self.home.slide)
                })
                .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            step = slide.unwrap_or(Vec3::ZERO);
        }
        let tension = self.vr_arm_tension();
        let orientation = glam::Quat::from_rotation_y(self.resident.yaw);
        let loads =
            std::array::from_fn(|i| self.vr_wrist_goals()[i].map(|_| orientation * tension[i]));
        let moving = step.length_squared() > 1e-12;
        let pivot =
            self.vr
                .balance
                .turn(&mut self.resident.yaw, self.eye - from, loads, moving, dt);
        if !moving && pivot.is_none() {
            return None;
        }
        let mut pose = self
            .resident
            .guided_step(from + step, dt, self.audio.as_ref());
        pose.pivot = pivot;
        Some(pose)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrist_lead_catches_full_stick_after_delayed_step() {
        for hz in [45, 72, 90, 120] {
            let mut r = Room::default();
            let dt = 1. / hz as f32;
            r.vr.comfort.dt = dt;
            let mut m = super::super::Model::default();
            m.anchors.push((crate::Target::LeftHand, Vec3::Y));
            r.resident.position = Vec3::ZERO;
            r.vr.input.pads[1].grip = Some(glam::Mat4::from_translation(Vec3::Y));
            r.vr.input.pads[1].grab = 1.;
            r.vr.raw_grip[1] = Some(Vec3::Y);
            r.vr_wrists(&m, glam::Mat4::IDENTITY);
            assert!(r.take_wrist(1));
            let mut worst = 0f32;
            let mut player = Vec3::ZERO;
            for n in 0..hz * 4 {
                player += Vec3::X * 1.7 * dt;
                let hand = player + Vec3::Y;
                r.vr.raw_grip[1] = Some(hand);
                let transform = glam::Mat4::from_translation(r.resident.position);
                r.vr_wrists(&m, transform);
                let (_, pull) =
                    r.vr.companion
                        .guidance(1, hand - r.resident.position)
                        .expect("dropped wrist");
                worst = worst.max(pull.length());
                r.vr.balance.lead(pull);
                if n > hz / 3 {
                    let step = r.vr.balance.advance(dt);
                    assert!(step.length() <= CATCH_UP_MPS * dt + 1e-5);
                    r.resident.position += step;
                }
            }
            assert!(worst > 0.42 && player.distance(r.resident.position) < 0.26);
            r.vr.input.pads[1].grab = 0.;
            r.vr_wrists(&m, glam::Mat4::from_translation(r.resident.position));
            assert!(!r.vr.companion.owns(1));
        }
    }

    #[test]
    fn live_door_blocks_a_guided_crossing() {
        let mut r = Room::default();
        r.eye = Vec3::new(1.5, 1.6, 1.);
        let floor = Floor::new(&r);
        let from = Vec3::new(0., 0., 2.60);
        let to = Vec3::new(0., 0., 3.40);
        assert!(floor.clear_guided(from, to, [1., 1.]));
        assert!(!floor.clear_guided(from, to, [0., 1.]));
    }
    #[test]
    fn wrist_tension_is_relative_and_lost_tracking_stops_motion() {
        use super::super::{Mat4, Model};
        let mut r = Room::default();
        let mut m = Model::default();
        m.anchors.push((crate::Target::LeftHand, Vec3::Y));
        r.vr.input.pads[0].grip = Some(Mat4::from_translation(Vec3::Y));
        r.vr.input.pads[0].grab = 1.;
        r.vr.raw_grip[0] = Some(Vec3::Y);
        r.vr_wrists(&m, Mat4::IDENTITY);
        assert!(r.take_wrist(0));
        r.vr.raw_grip[0] = Some(Vec3::Y + Vec3::X * 0.25);
        let obs = r.vr_response(&m, Mat4::IDENTITY, 0.01).unwrap();
        assert_eq!(obs.label, "left wrist");
        assert!(r.vr.balance.advance(0.01).x > 0.);
        r.resident.position.x += 0.25;
        r.vr_response(&m, Mat4::IDENTITY, 0.01);
        assert_eq!(r.vr.balance.advance(0.01), Vec3::ZERO);
        r.vr.raw_grip[0] = None;
        r.vr_response(&m, Mat4::IDENTITY, 0.01);
        assert!(!r.vr_guiding());
    }
    #[test]
    fn guidance_is_bounded_and_stops_on_release() {
        let simulate = |hz: u32| {
            let mut b = Balance::default();
            b.guide(Vec3::new(0.25, 1., 0.));
            let mut p = Vec3::ZERO;
            for _ in 0..hz {
                p += b.advance(1. / hz as f32);
            }
            b.guide(Vec3::ZERO);
            assert_eq!(b.advance(0.01), Vec3::ZERO);
            p
        };
        let p = simulate(72);
        assert!(p.x > 0.6 && p.x < 0.9 && p.y == 0.);
        assert!(p.distance(simulate(120)) < 0.001);
    }
    #[test]
    fn far_hand_turns_feet_even_when_translation_cancels() {
        for hz in [45, 72, 90, 120] {
            let mut b = Balance::default();
            let mut yaw = 0.;
            let dt = 1. / hz as f32;
            let near = Vec3::Z * 0.12;
            let mut pivoted = false;
            for _ in 0..hz {
                pivoted |= b
                    .turn(&mut yaw, Vec3::Z, [Some(near), Some(-near)], false, dt)
                    .is_some();
            }
            assert!(pivoted && (yaw + 0.30).abs() < 0.01);
            for _ in 0..hz {
                b.turn(&mut yaw, Vec3::Z, [Some(-near), Some(near)], false, dt);
            }
            assert!((yaw - 0.30).abs() < 0.01);
            assert!(b.turn(&mut yaw, Vec3::Z, [None, None], false, dt).is_none());
            assert!(b.neutral.is_none());
        }
    }
    #[test]
    fn side_lead_reverses_without_accumulating_turns() {
        for walking in [true, false] {
            let mut b = Balance::default();
            let mut yaw = 0.;
            for displacement in [0.12, -0.12, 0.] {
                for _ in 0..180 {
                    b.turn(
                        &mut yaw,
                        Vec3::X,
                        [None, Some(Vec3::X * displacement)],
                        walking,
                        1. / 90.,
                    );
                }
                assert!((yaw - displacement * 2.7).abs() < 0.02);
            }
        }
    }
    #[test]
    fn sitting_and_panels_reserve_pose() {
        let mut r = Room::default();
        assert!(r.can_guide());
        r.resident.sit = 1.;
        assert!(!r.can_guide());
        r.resident.sit = 0.;
        r.vr.settings.pose = Some(super::super::Mat4::IDENTITY);
        assert!(!r.can_guide());
    }
}

#[test]
fn paired_lead_turns_around_player_steps_back_and_releases() {
    use super::{Mat4, Model};
    use glam::Quat;
    for hz in [45, 90, 120] {
        let dt = 1. / hz as f32;
        let mut r = Room::default();
        r.resident.position = Vec3::ZERO;
        r.resident.yaw = 0.;
        r.eye = Vec3::Z * 0.75;
        r.vr.comfort.dt = dt;
        let origin = r.eye;
        let mut m = Model::default();
        let hands = [Vec3::new(0.25, 1., 0.3), Vec3::new(-0.25, 1., 0.3)];
        for (i, t) in [crate::Target::LeftHand, crate::Target::RightHand]
            .into_iter()
            .enumerate()
        {
            m.anchors.push((t, hands[i]));
            r.vr.raw_grip[i] = Some(hands[i]);
            r.vr.input.pads[i].grip = Some(Mat4::from_translation(hands[i]));
            r.vr.input.pads[i].grab = 1.;
        }
        r.vr_wrists(&m, Mat4::IDENTITY);
        assert!(r.take_wrist(0) && r.take_wrist(1));
        let angle = std::f32::consts::FRAC_PI_2;
        for n in 0..=hz * 3 {
            let time = n as f32 * dt;
            let rot = Quat::from_rotation_y(angle * time.min(1.));
            r.eye = origin - Vec3::X * 0.35 * ((time - 1.6) * 2.).clamp(0., 1.);
            r.vr.raw_grip = hands.map(|p| Some(r.eye + rot * (p - origin)));
            let transform = Mat4::from_rotation_translation(
                Quat::from_rotation_y(r.resident.yaw),
                r.resident.position,
            );
            r.vr_response(&m, transform, dt);
            assert!(r.vr.companion.pair.is_some());
            let step = r.vr.balance.advance(dt);
            r.vr.balance.turn(
                &mut r.resident.yaw,
                r.eye - r.resident.position,
                [Some(Vec3::ZERO); 2],
                step.length_squared() > 1e-12,
                dt,
            );
            r.resident.position += step;
            if n == hz * 3 / 2 {
                assert!(r.resident.position.distance(origin - Vec3::X * 0.75) < 0.055);
            }
        }
        assert!(r.resident.position.distance(origin - Vec3::X * 1.10) < 0.055);
        assert!((r.resident.yaw - angle).abs() < 0.11);
        r.vr.input.pads[0].grab = 0.;
        r.vr_response(&m, Mat4::from_translation(r.resident.position), dt);
        assert!(r.vr.companion.pair.is_none() && r.vr.companion.owns(1));
        assert_eq!(r.vr.balance.advance(dt), Vec3::ZERO);
    }
}

#[test]
fn forward_stick_starts_backward_step_at_contact() {
    use super::{Mat4, Model};
    let mut r = Room::default();
    let from = Vec3::new(0., 0., 3.4);
    r.home.slide = [1., 1.];
    r.resident.position = from;
    r.resident.yaw = 0.;
    r.yaw = 0.;
    r.eye = from + Vec3::Z * 0.42 + Vec3::Y * 1.6;
    let mut m = Model::default();
    for (i, t) in [crate::Target::LeftHand, crate::Target::RightHand]
        .into_iter()
        .enumerate()
    {
        let local = Vec3::new(0.23 - 0.46 * i as f32, 1., 0.22);
        m.anchors.push((t, local));
        r.vr.raw_grip[i] = Some(from + local);
        r.vr.input.pads[i].grip = Some(Mat4::from_translation(from + local));
        r.vr.input.pads[i].grab = 1.;
    }
    let t = Mat4::from_translation(from);
    r.vr_wrists(&m, t);
    assert!(r.take_wrist(0) && r.take_wrist(1));
    let dt = 1. / 90.;
    r.vr_response(&m, t, dt);
    r.body_space.1.push((from, 0.32));
    assert_eq!(
        r.body_space.vr_step(r.eye, r.eye - Vec3::Z * 0.01),
        Some(false)
    );
    r.vr.input.pads[0].stick.y = 1.;
    r.vr_walk(dt);
    r.guided_motion(dt).expect("backward step");
    assert!(r.resident.position.z < from.z);
    assert_eq!(r.resident.yaw, 0.);
}
