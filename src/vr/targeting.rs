//! Controller and optical selection share scene occlusion, independent of desktop aim.
use super::super::{openani_os::Display, Action};
use super::{Input, Object, Room, Vr, SIDES};

impl Vr {
    pub(super) fn pointing_hand(&self) -> usize {
        usize::from(!self.left_pointer)
    }
}

impl Room {
    fn vr_available_hand(&self) -> Option<usize> {
        let first = self.vr.pointing_hand();
        [first, 1 - first]
            .into_iter()
            .find(|&i| !self.vr_occupied(i) && self.vr.input.pads[i].grip.is_some())
    }
    pub(in crate::ui::game) fn vr_portable_actions(&self, obj: Object) -> Option<Vec<Action>> {
        let displaced = self.vr_displaced(obj);
        if !displaced && !matches!(obj, Object::Phone | Object::Remote | Object::Mug) {
            return None;
        }
        let free = self.vr_available_hand().is_some();
        if obj == Object::Mug && !displaced {
            let mut actions = self.cup_actions();
            if !free {
                actions.retain(|a| *a != Action::TakeCup);
            }
            return Some(actions);
        }
        Some(
            self.portable_pickup(obj)
                .filter(|_| free)
                .map(|(a, _)| a)
                .into_iter()
                .collect(),
        )
    }
    pub(super) fn vr_select_hand(&mut self, old: Input) -> bool {
        let current = self.vr.input;
        let edge =
            |i: usize| current.pads[i].press && !old.pads[i].press && current.pads[i].aim.is_some();
        let initial = self.vr.pointing_hand();
        let other = 1 - initial;
        let left_gesture = current.pads[0].joints.is_some() && self.vr.settings.pinch > 0.;
        let pressed = |i| edge(i) && !(i == 0 && left_gesture);
        let mut hand = initial;
        if pressed(other)
            || current.pads[initial].aim.is_none()
            || (!pressed(initial)
                && self.vr_occupied(initial)
                && !self.vr_occupied(other)
                && current.pads[other].aim.is_some())
        {
            hand = other;
        }
        self.vr.left_pointer = hand == 0;
        pressed(hand)
    }

    pub(super) fn vr_aim(&self) -> (Option<Object>, f32) {
        let Some((origin, ray)) = self.vr.ray() else {
            return (None, 0.);
        };
        let hit = self.aim_from(true, origin, ray);
        if hit.0.is_none() && (self.seat == Some(Object::Sofa) || self.tv.sharing()) {
            let distant = self.aim_with_limit(true, origin, ray, 5.5);
            if distant.0 == Some(Object::Television) {
                return distant;
            }
        }
        hit
    }

    pub(in crate::ui::game) fn vr_direct_target(&self) -> Option<Object> {
        use Object::*;
        let obj = self.vr_aim().0?;
        if self.apartment.reserved(obj) || self.vr.loose.contains(&Some(obj)) {
            return None;
        }
        match obj {
            Television | Speaker | Workbench | Monitor(_) | Light(_) | CeilingSwitch | Lamp
            | Tower | Console | Entrance => Some(obj),
            Phone | Remote | Mug if !self.vr_occupied(0) || !self.vr_occupied(1) => Some(obj),
            Book(_) | Game(_) if self.seat.is_none() => Some(obj),
            Desk | CoffeeTable | BedCabinet | MediaUnit | DiningTable | Kitchen
                if self.can_place(obj) =>
            {
                Some(obj)
            }
            _ => None,
        }
    }

    pub(in crate::ui::game) fn vr_prop_action(&mut self, obj: Object, action: Action) -> bool {
        use Action::*;
        match action {
            TakeRemote | TakePhone | TakeCup => {
                let Some(i) = self.vr_available_hand() else {
                    return true;
                };
                let Some((_, at)) = self.portable_pickup(obj).filter(|(a, _)| *a == action) else {
                    return true;
                };
                if self.vr_claim(i, obj, self.vr.items.location(obj, at)) {
                    self.vr.pulse(i);
                }
            }
            SetRemote if self.remote.held => self.remote_step(obj, action, 0., 1., 1.),
            SetPhone if self.phone.held => {
                self.phone_step(obj, action, 0., 1., 1.);
                self.displays.os.leave_display(Display::Phone);
            }
            SetCup if self.drink.held => self.cup_step(obj, action, 0., 1., 1., 1.),
            TakeStick => {
                let Some(i) = self.vr_available_hand() else {
                    return true;
                };
                self.kit.hand = SIDES[i];
                self.kit_step(obj, action, 0.77, 1., 1.);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Mat4, Vec3};
    use super::*;
    #[test]
    fn left_trigger_can_target_tv_from_sofa_with_remote_in_right_hand() {
        let mut r = Room::default();
        r.seat = Some(Object::Sofa);
        r.eye = Vec3::new(0.55, 1.3, 7.45);
        let aim = Mat4::look_at_rh(r.eye, Vec3::new(3.729, 1.515, 7.45), Vec3::Y).inverse();
        r.vr.input.pads[0].aim = Some(aim);
        r.vr.input.pads[0].press = true;
        r.remote.held = true;
        r.remote.hand = SIDES[1];
        assert!(r.vr_select_hand(Input::default()));
        assert!(r.vr_direct_target() == Some(Object::Television));
        assert!(r.vr_aim().1 > r.settings.reach_m);
    }
    #[test]
    fn wheel_uses_free_hand_without_desktop_motion() {
        let mut r = Room::default();
        for p in &mut r.vr.input.pads {
            p.grip = Some(Mat4::IDENTITY);
        }
        assert!(r.vr_prop_action(Object::Phone, Action::TakePhone));
        assert!(r.vr_prop_action(Object::Remote, Action::TakeRemote));
        assert!(r.phone.held && r.remote.held && r.phone.hand != r.remote.hand);
        assert!(r.vr_prop_action(Object::Mug, Action::TakeCup));
        assert!(!r.drink.held && r.motion.is_none());
        assert!(r.vr_prop_action(Object::Desk, Action::SetRemote));
        assert!(!r.remote.held && r.phone.held && r.motion.is_none());
    }
}
