//! Canonical pickup commands for items supported by both input modes.
//! The caller decides reach, free hands and how to animate the pickup.
use super::{Action, Object, Room, Vec3};
impl Room {
    pub(super) fn portable_pickup(&self, obj: Object) -> Option<(Action, Vec3)> {
        if self.apartment.reserved(obj) {
            return None;
        }
        match obj {
            Object::Remote if !self.remote.held => Some((Action::TakeRemote, self.remote.home())),
            Object::Phone if !self.phone.held => Some((Action::TakePhone, self.phone.hit_box().0)),
            Object::Mug if !self.drink.held && self.drink.service.is_none() => {
                Some((Action::TakeCup, self.cup()))
            }
            _ => None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_items_are_not_offered_again() {
        let mut r = Room::default();
        for obj in [Object::Phone, Object::Remote, Object::Mug] {
            assert!(r.portable_pickup(obj).is_some());
        }
        r.phone.held = true;
        r.remote.held = true;
        r.drink.held = true;
        for obj in [Object::Phone, Object::Remote, Object::Mug] {
            assert!(r.portable_pickup(obj).is_none());
        }
    }
}
