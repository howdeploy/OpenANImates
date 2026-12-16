//! Last known poses are for display only. Never synthesize a click from tracking recovery.
use super::{props::Item, HandSide, Mat4, Object, Room, Vr, SIDES};

#[derive(Default)]
pub(super) struct Tracking {
    last: [Option<Mat4>; 2],
    missing: [f32; 2],
}

impl Vr {
    pub(super) fn tracked_item(&self, side: HandSide) -> Option<Mat4> {
        self.prop(side)?;
        self.displayed(side)
    }
    pub(super) fn displayed(&self, side: HandSide) -> Option<Mat4> {
        let i=usize::from(side == HandSide::Right);
        let grip=self.prop(side).or(self.tracking.last[i])?;
        Some(self.items.offset[i].map_or(grip,|offset|grip*offset))
    }
}

// Read the canonical room state. There is deliberately no second inventory.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Held {
    Item(Item),
    Stick,
    Service,
}
impl Room {
    pub(super) fn vr_held(&self, i: usize) -> Option<Held> {
        let side = SIDES[i];
        if let Some(k) = self.vr.baked_in_hand[i] {
            return Some(Held::Item(Item::Baked(k)));
        }
        if let Some(o) = self.vr.loose[i] {
            return Some(Held::Item(Item::Prop(o)));
        }
        if self.remote.held && self.remote.hand == side {
            return Some(Held::Item(Item::Prop(Object::Remote)));
        }
        if self.phone.held && self.phone.hand == side {
            return Some(Held::Item(Item::Prop(Object::Phone)));
        }
        if self.drink.held && self.drink.hand == side {
            return Some(if self.drink.service.is_some() {
                Held::Service
            } else {
                Held::Item(Item::Prop(Object::Mug))
            });
        }
        if let Some(j)=self.vr.bath.held[i] {return Some(Held::Item(Item::Duck(j)))}
        if let Some(j) = self.water.held.filter(|_| self.water.hand == side) {
            return Some(Held::Item(Item::Duck(j)));
        }
        (self.kit.in_hand() && self.kit.hand == side).then_some(Held::Stick)
    }
    pub(super) fn vr_prop_busy(&self, i: usize) -> bool {
        self.vr_held(i).is_some()
    }
    pub(super) fn vr_occupied(&self, i: usize) -> bool {
        self.vr_prop_busy(i) || self.vr.body.held(i) || self.vr.companion.owns(i)
    }
    // Transfer and release share the same cleanup. A service or active
    // accessory retains its scripted lifecycle when tracking disappears.
    fn move_held(&mut self, from: usize, to: Option<usize>) -> bool {
        let Some(held) = self.vr_held(from) else {
            return false;
        };
        let side = to.map(|i| SIDES[i]);
        match held {
            Held::Service => return false,
            Held::Stick => {
                if let Some(s) = side {
                    self.kit.hand = s
                } else {
                    return false;
                }
            }
            Held::Item(Item::Baked(k)) => {
                self.vr.baked_in_hand[from] = None;
                if let Some(i) = to {
                    self.vr.baked_in_hand[i] = Some(k)
                }
            }
            Held::Item(Item::Duck(j)) => {
                if self.vr.bath.held[from].take().is_some(){
                    self.vr.bath.squeeze[j]=0.;
                    if let Some(i)=to {self.vr.bath.held[i]=Some(j);}
                    else {self.water.vr_detached[j]=false;}
                } else if let Some(s) = side {
                    self.water.hand = s
                } else {
                    self.water.held = None
                }
            }
            Held::Item(Item::Prop(Object::Remote)) => {
                self.vr.remote_down = false;
                if let Some(s) = side {
                    self.remote.hand = s
                } else {
                    self.remote.held = false
                }
            }
            Held::Item(Item::Prop(Object::Phone)) => {
                self.vr.phone_down = false;
                self.vr.phone_uv = None;
                if let Some(s) = side {
                    self.phone.hand = s
                } else {
                    self.phone.held = false;
                    self.displays
                        .os
                        .leave_display(super::super::openani_os::Display::Phone);
                }
            }
            Held::Item(Item::Prop(Object::Mug)) => {
                self.vr.sipping = false;
                if let Some(s) = side {
                    self.drink.hand = s
                } else {
                    self.drink.held = false
                }
            }
            Held::Item(Item::Prop(o)) => {
                self.vr.loose[from] = None;
                if let Some(i) = to {
                    self.vr.loose[i] = Some(o)
                }
            }
        }
        true
    }

    pub(super) fn vr_grab(&mut self, i: usize) {
        let Some(grip) = self.vr.prop(SIDES[i]) else {
            return;
        };
        let at = grip.w_axis.truncate();
        if let Some(Held::Item(item)) = self.vr_held(i) {
            self.move_held(i, None);
            self.vr.items.disarm(i);
            self.vr_place_item(item, at);
        } else {
            if self.vr_occupied(i) || self.interactions.reserved() || self.vr.drag.is_some() {
                return;
            }
            // Only a physical grip starts velocity sampling. Wheel pickups
            // have their own explicit set-down action.
            if self.vr_tail_grab(i) {
                return;
            }
            if self.vr_handoff(i, at) {
                self.vr_arm_throw(i);
            } else if !(self.capture_wrist(i, 0.135)
                || self.vr_take_body(i)
                || self.take_wrist(i)
                || self.vr_handle(i, at))
            {
                if !self.vr_pickup(i, at) {
                    return;
                }
                self.vr_arm_throw(i);
            }
        }
        self.vr.pulse(i);
    }

    fn vr_place_item(&mut self, item: Item, at: super::Vec3) {
        use super::super::home;
        use super::{phone, placement};
        let close = |p: super::Vec3| at.distance(p) < 0.20 && home::zone(at) == home::zone(p);
        match item {
            Item::Baked(_) => {}
            Item::Duck(j) => self.vr_drop_duck(j, at),
            Item::Prop(Object::Remote) => {
                if let Some(slot) = placement::PLACES.into_iter().find(|s| close(s.remote())) {
                    self.remote.place = slot;
                }
                self.sound("RemoteSetDown", self.remote.home());
            }
            Item::Prop(Object::Phone) => {
                if let Some(index) = phone::SPOTS.iter().position(|&(_, p)| close(p)) {
                    self.phone.spot = index;
                }
                self.sound("RemoteSetDown", self.phone.hit_box().0);
            }
            Item::Prop(Object::Mug) => {
                if let Some(slot) = placement::PLACES
                    .into_iter()
                    .find(|s| close(s.cup(self.mug)))
                {
                    self.drink.place = slot;
                }
                self.sound("MugSetDownDesk", self.cup());
            }
            Item::Prop(o) => self.vr_release_loose(o, at),
        }
    }

    pub(super) fn vr_handoff(&mut self, to: usize, at: super::Vec3) -> bool {
        let from = 1 - to;
        if self.vr_occupied(to)
            || !self.vr_occupied(from)
            || !self
                .vr
                .prop(SIDES[from])
                .is_some_and(|p| at.distance(p.w_axis.truncate()) < 0.115)
        {
            return false;
        }
        let carried = self.vr_carried(from);
        if !self.move_held(from, Some(to)) {
            return false;
        }
        self.vr.items.disarm(from);
        self.vr.items.disarm(to);
        if let Some((id,m))=carried {
            self.vr_bind_item(to,id,Some(m));
        }
        self.vr.pulse(from);
        true
    }
    pub(super) fn vr_return_hand(&mut self, i: usize) {
        self.vr.items.disarm(i);
        self.move_held(i, None);
        self.vr.tracking.last[i] = None;
    }
    pub(super) fn vr_track_props(&mut self, dt: f32) {
        for (i, side) in SIDES.into_iter().enumerate() {
            if let Some(pose) = self.vr.prop(side) {
                self.vr.tracking.last[i] = Some(pose);
                self.vr.tracking.missing[i] = 0.;
            } else {
                self.vr.tracking.missing[i] += dt.clamp(0., 0.1);
                if self.vr.tracking.missing[i] >= 0.65 && self.vr.tracking.last[i].is_some() {
                    self.vr_return_hand(i);
                }
            }
        }
    }
    pub(super) fn vr_leave(&mut self) {
        self.vr_end_tv_pointer();
        self.end_visit_route();
        if self.resident.rest.is_some_and(|s|s.solo.is_some()){ self.release_rest(); }
        if self.resident.rest.is_some_and(|s|s.kind==super::super::Action::Beside){ self.release_rest(); }
        self.clear_leisure();
        self.vr.thanks=Default::default();
        self.vr_drag(false);
        for i in 0..2 {
            self.vr_return_hand(i);
        }
        if let Some(obj) = self.seat.filter(|_| self.vr.station.is_some()) {
            self.vr_station(obj, super::super::Action::Stand);
            self.eye = self.standing;
        } else if self.seat.is_none() {
            self.eye.y = 1.58;
        }
        self.wheel = None;
        self.senses = Default::default();
        self.water.vr_detached=[false;2];
        self.vr.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_portable_item_has_one_owner_after_transfer_and_none_after_return() {
        for from in 0..2 {
            for item in [
                Item::Baked(0),
                Item::Duck(1),
                Item::Prop(Object::Phone),
                Item::Prop(Object::Remote),
                Item::Prop(Object::Mug),
                Item::Prop(Object::Game(0)),
                Item::Prop(Object::Book(1)),
                Item::Prop(Object::Kit(1)),
            ] {
                let mut r = Room::default();
                r.drawers[0] = 0.365;
                let to = 1 - from;
                for pad in &mut r.vr.input.pads {
                    pad.grip = Some(Mat4::IDENTITY);
                }
                match item {
                    Item::Baked(k) => r.vr.baked_in_hand[from] = Some(k),
                    Item::Duck(k) => {
                        r.water.hand = SIDES[from];
                        r.water.held = Some(k);
                    }
                    Item::Prop(o) => assert!(r.vr_claim(from, o, super::super::Vec3::ZERO)),
                }
                r.vr_arm_throw(from);
                let at = r.vr.prop(SIDES[from]).unwrap().w_axis.truncate();
                assert!(r.vr_handoff(to, at));
                assert!(!r.vr_occupied(from));
                assert!(r.vr_held(to) == Some(Held::Item(item)));
                assert!(r.vr_carried(to).is_some_and(|(id, _)| id == item));
                r.vr_return_hand(to);
                assert!(!r.vr_occupied(to) && r.vr_carried(to).is_none());
            }
        }
    }
    #[test]
    fn handoff_needs_a_free_hand_in_reach() {
        let mut r = Room::default();
        r.vr.input.pads[0].grip = Some(Mat4::IDENTITY);
        assert!(r.vr_pickup(0, r.phone.hit_box().0));
        assert!(!r.vr_handoff(1, super::super::Vec3::Y));
        let at = r.vr.prop(SIDES[0]).unwrap().w_axis.truncate();
        assert!(r.vr_pickup(1, r.remote.home()));
        assert!(!r.vr_handoff(1, at));
        r.remote.held = false;
        assert!(r.vr_handoff(1, at));
        assert!(r.phone.held && r.phone.hand == SIDES[1] && !r.vr_occupied(0));
    }
    #[test]
    fn loss_freezes_only_the_missing_side_then_returns_it() {
        let mut r = Room::default();
        for p in &mut r.vr.input.pads {
            p.grip = Some(Mat4::IDENTITY);
        }
        assert!(r.vr_pickup(0, r.phone.hit_box().0));
        assert!(r.vr_pickup(1, r.remote.home()));
        r.vr_track_props(0.01);
        let last = r.vr.prop(SIDES[0]);
        r.vr.input.pads[0].grip = None;
        r.vr_track_props(0.05);
        assert!(r.phone.held && r.vr.prop(SIDES[0]).is_none());
        assert_eq!(r.vr.displayed(SIDES[0]), last);
        for _ in 0..8 {
            r.vr_track_props(0.1);
        }
        assert!(!r.phone.held && r.remote.held);
        assert!(r.vr.displayed(SIDES[0]).is_none());
        r.vr_leave();
        assert!(!r.remote.held);
    }
}
