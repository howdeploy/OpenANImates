//! Order matters. Sample the pose once and publish only semantic observations.
use super::super::companion::{Action, Observation};
use super::{Mat4, Model, Room, Vec3};
use crate::ui::rig::wrist_ik::NAMES;

impl Room {
    pub(super) fn vr_contact_blocked(&self) -> bool {
        self.interactions.reserved()
            || self.drink.service.is_some()
            || self.apartment.reserved(super::Object::Resident)
            || self.vr.quick
            || self.wheel.is_some()
            || self.vr.hand_menu.preview
            || self.vr.settings.pose.is_some()
            || self.vr_ui_active()
            || self.motion.is_some()
            || self.carry.is_some()
    }
    pub(in crate::ui) fn vr_guiding(&self) -> bool {
        self.vr_wrist_goals().iter().any(Option::is_some) || self.vr_holding_body()
    }
    // Pause the planner and autonomous gait together. Manual guidance
    // remains available before the gait check, including during re-grips.
    pub(in crate::ui) fn vr_pauses_autonomy(&self) -> bool {
        self.vr.tail.active()
            || self.vr.contact_pause > 0.
            || self.vr_guiding()
            || (0..2).any(|i| self.vr.companion.owns(i))
    }

    fn update_contact_pause(&mut self, dt: f32) {
        if self.vr_guiding()
            || self.vr.gestures.crown_contact
            || (self.vr.contact.is_some() && !self.vr_contact_blocked())
        {
            self.vr.contact_pause = 1.5;
        } else {
            self.vr.contact_pause = (self.vr.contact_pause - dt.clamp(0., 0.1)).max(0.);
        }
    }

    pub(in crate::ui::game) fn vr_response(
        &mut self,
        model: &Model,
        transform: Mat4,
        dt: f32,
    ) -> Option<Observation> {
        let tail = self.vr_tail_tick(model, transform, dt);
        self.vr_body_shape(model, transform);
        self.vr_contact(model, transform);
        self.vr_eye_tick(model, transform, dt);
        self.vr_body_tick(dt);
        self.vr_soft_tick(model, transform, dt);
        let mut force = Vec3::ZERO;
        let mut count = 0;
        let mut event = None;
        for i in 0..2 {
            let Some(p) = self.vr.raw_grip[i] else {
                continue;
            };
            let wrist = self.vr.companion.guidance(i, p - self.resident.position);
            let body = self
                .vr
                .body
                .tension(i)
                .zip(self.vr_pulls()[i])
                .map(|(d, pull)| (NAMES[pull.bone], d));
            if let Some((part, delta)) = wrist.or(body) {
                event = Some(Observation::new(Action::Grip, part, p));
                force += delta;
                count += 1;
            } else if event.is_none() && self.vr.contact.is_none() {
                if let Some((item, m)) = self.vr_carried(i) {
                    event = Some(Observation::new(
                        Action::Carry,
                        item.label(),
                        m.w_axis.truncate(),
                    ));
                }
            }
        }
        let pull = force / count.max(1) as f32;
        if self.vr_wrist_goals().iter().any(Option::is_some) {
            if let Some(pair) = &self.vr.companion.pair {
                self.vr
                    .balance
                    .dance(pair.step(pull, self.eye - self.resident.position), pair.yaw);
            } else {
                self.vr.balance.lead(pull);
            }
        } else {
            self.vr.balance.guide(pull);
        }
        self.vr_water_hands(dt);
        let hit = self.vr_simulate(dt);
        self.vr.body.recoil(hit.map(|(_, p, d)| (p, d)), dt);
        let gesture = self.vr_gestures(
            model,
            transform,
            dt,
            self.vr_contact_blocked() || hit.is_some(),
        );
        self.update_contact_pause(dt);
        if let Some((item, p, d)) = hit {
            self.vr.balance.bump(d);
            return Some(Observation::new(Action::Impact, item.label(), p));
        }
        tail.or(gesture).or(event)
    }
}

#[test]
fn contact_pauses_existing_route_until_release_and_grace_expire() {
    let mut r = Room::default();
    let start = r.resident.position;
    let end = start + Vec3::Z;
    r.resident.approach(end, [end].into(), 1.);
    assert!(r.resident.walking());
    for tick in 0..360 {
        r.vr.contact = (tick < 90).then_some((crate::Target::Torso, Vec3::ZERO));
        r.vr.gestures.crown_contact = (90..180).contains(&tick);
        r.update_contact_pause(1. / 90.);
        r.advance_resident(1. / 90., true, true, true, true, 0.);
        if tick < 310 {
            assert!(r.vr_pauses_autonomy());
            assert_eq!(r.resident.position, start);
        }
    }
    assert!(!r.vr_pauses_autonomy());
    assert!(r.resident.position.distance(start) > 0.01);
}

#[test]
fn contact_reset_clears_pause() {
    let mut r = Room::default();
    r.vr.gestures.crown_contact = true;
    r.update_contact_pause(0.01);
    assert!(r.vr_pauses_autonomy());
    r.vr.reset_contact();
    assert!(!r.vr_pauses_autonomy());
}
