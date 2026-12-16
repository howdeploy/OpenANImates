//! Portable objects use the room's canonical state and designated landing sites.
use super::super::{home, Action};
use super::props::Item;
use super::{interior, Input, Mat4, Object, Room, Vec3, SIDES};

impl Room {
    // Shared by proximity, aim rays and the final hand assignment. Recheck
    // ownership at commit because both hands can act during the same frame.
    fn vr_can_take(&self, obj: Object) -> bool {
        if self.apartment.reserved(obj) || self.vr.loose.contains(&Some(obj)) {
            return false;
        }
        match obj {
            Object::Phone | Object::Remote | Object::Mug => self.portable_pickup(obj).is_some(),
            Object::Book(_) => true,
            Object::Kit(i) => self.vr_displaced(obj) || self.kit.out[i] || self.drawers[0] > 0.31,
            Object::Game(_) => {
                self.vr_displaced(obj)
                    || self
                        .available(obj)
                        .iter()
                        .any(|a| matches!(a, Action::PlaceGame | Action::StoreGame))
            }
            _ => false,
        }
    }

    fn vr_ray_item(&self, hand: usize) -> Option<Object> {
        let aim = self.vr.input.pads[hand].aim?;
        let origin = aim.w_axis.truncate();
        let ray = -aim.z_axis.truncate();
        let (obj, d) = self.aim_from(true, origin, ray);
        obj.filter(|&o| home::zone(origin) == home::zone(origin + ray * d) && self.vr_can_take(o))
    }
    pub(super) fn vr_pickup(&mut self, hand: usize, at: Vec3) -> bool {
        if self.vr_occupied(hand) {
            return false;
        }
        use Object::*;
        let mut nearest = None;
        let mut distance = 0.195;
        let mut offer = |obj, p: Vec3| {
            let p = self.vr.items.location(obj, p);
            let d = p.distance(at);
            if d < distance && home::zone(p) == home::zone(at) && self.vr_can_take(obj) {
                nearest = Some(obj);
                distance = d;
            }
        };
        for o in [Remote, Phone, Mug] {
            if let Some((_, p)) = self.portable_pickup(o) {
                offer(o, p);
            }
        }
        for i in 0..2 {
            offer(Book(i), Self::book_at(i));
        }
        for i in 0..3 {
            let at_home = self.kit_at(i, self.kit.out[i]);
            if self.vr_displaced(Kit(i)) || at.distance(at_home) < 0.085 {
                offer(Kit(i), at_home);
            }
            offer(Game(i), Self::game_at(i, self.game_box == Some(i)));
        }
        if self.vr_take_duck(hand,at,distance) {return true;}
        if let Some(id) = self
            .vr
            .tableware_target(hand, at, distance, self.slide, nearest.is_none())
        {
            let item=Item::Baked(id);
            let pose=self.vr.items.matrix(item).unwrap_or_else(||Mat4::from_translation(super::tableware::centre(id)));
            self.vr_bind_item(hand,item,Some(pose));
            self.vr.baked_in_hand[hand] = Some(id);
            self.vr.items.take(Item::Baked(id));
            self.sound("Grip", at);
            return true;
        }
        let Some(obj)=nearest.or_else(||self.vr_ray_item(hand)) else {return false};
        let pose=self.vr_pick_pose(obj);
        if !self.vr_claim(hand,obj,at) { return false; }
        self.vr_bind_item(hand,Item::Prop(obj),pose);
        true
    }

    // Only physical input resolves proximity. The menu already selected a specific object.
    pub(super) fn vr_claim(&mut self, hand: usize, obj: Object, at: Vec3) -> bool {
        use Object::*;
        if self.vr_occupied(hand) || !self.vr_can_take(obj) {
            return false;
        }
        let side = SIDES[hand];
        match obj {
            Remote => {
                self.remote.hand = side;
                self.remote.held = true;
            }
            Phone => {
                self.phone.hand = side;
                self.phone.held = true;
            }
            Mug => {
                self.grasp_cup(side);
                self.drink.held = true;
            }
            Book(_) | Game(_) | Kit(_) => self.vr.loose[hand] = Some(obj),
            _ => return false,
        }
        self.vr.items.take(Item::Prop(obj));
        self.sound("Grip", at);
        true
    }

    pub(super) fn vr_release_loose(&mut self, obj: Object, at: Vec3) {
        if let Object::Kit(i) = obj {
            let desk = self.kit_at(i, true);
            let drawer = self.kit_at(i, false);
            if desk.distance(at) < 0.20 {
                self.kit.out[i] = true;
            } else if self.drawers[0] > 0.31 && drawer.distance(at) < 0.19 {
                self.kit.out[i] = false;
            }
            self.sound(
                ["Ashtray", "Grip", "Pack"][i],
                self.kit_at(i, self.kit.out[i]),
            );
            return;
        }
        if let Object::Game(i) = obj {
            if at.distance(Self::game_at(i, true)) < 0.32 && self.game_box.is_none() {
                self.game_box = Some(i);
            } else if at.distance(Self::game_at(i, false)) < 0.25 && self.game_box == Some(i) {
                self.game_box = None;
            }
        }
        self.sound("BookSetDownDeskSoft", at);
    }

    pub(super) fn vr_loose_poses(&self, p: &mut interior::Pose) {
        for (i, side) in SIDES.into_iter().enumerate() {
            let Some(m) = self.vr.displayed(side) else {
                continue;
            };
            match self.vr.loose[i] {
                Some(Object::Game(j)) => p.games[j] = m,
                Some(Object::Book(j)) => p.books[j] = m,
                _ => {}
            }
            if let Some(j)=self.vr.bath.held[i] {
                let t=self.vr.bath.squeeze[j];
                let press=(t*8.).min(1.)*((0.31-t)*16.).clamp(0.,1.);
                p.ducks[j]=m*Mat4::from_scale(Vec3::new(1.-0.236*press,1.-0.105*press,1.+0.092*press));
            }
            if let Some(j) = self.water.held.filter(|_| self.water.hand == side) {
                let scale = p.ducks[j].to_scale_rotation_translation().0;
                p.ducks[j] = m * Mat4::from_scale(scale);
            }
        }
    }

    pub(super) fn vr_use(&mut self, old: Input) -> bool {
        let pressed = |side| {
            let i = usize::from(side == super::HandSide::Right);
            self.vr.input.pads[i].press && !old.pads[i].press
        };
        for i in 0..2 {
            if let Some(j)=self.vr.bath.held[i].filter(|_|pressed(SIDES[i])){
                if self.vr.bath.squeeze[j]<=0. {
                    self.vr.bath.squeeze[j]=0.31;
                    let p=self.vr.displayed(SIDES[i]).unwrap_or(Mat4::IDENTITY).w_axis.truncate();
                    self.sound(if j==0 {"DuckQuack"} else {"DucklingQuack"},p);
                }
                return true;
            }
        }
        if self.water.held.is_some() && pressed(self.water.hand) {
            self.squeeze_duck();
            return true;
        }
        let mouth = self.vr.head.transform_point3(Vec3::new(0., -0.085, -0.085));
        let near = self.drink.held
            && self.vr.tracked_item(self.drink.hand).is_some_and(|m| {
                m.w_axis.truncate().distance(mouth) < if self.vr.sipping { 0.20 } else { 0.13 }
            });
        if near && !self.vr.sipping && self.can_sip() {
            self.drink.level = (self.drink.level - 0.2).max(0.);
            self.sound("DrinkGulp", mouth);
        }
        self.vr.sipping = near;
        near
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commit_rechecks_drawer_and_both_hand_slots() {
        let mut r = Room::default();
        for p in &mut r.vr.input.pads {
            p.grip = Some(Mat4::IDENTITY);
        }
        let kit = Object::Kit(0);
        r.drawers[0] = 0.365;
        assert!(r.vr_can_take(kit));
        r.drawers[0] = 0.;
        assert!(!r.vr_claim(0, kit, Vec3::ZERO));
        assert!(r.vr_claim(0, Object::Book(0), Vec3::ZERO));
        assert!(!r.vr_claim(1, Object::Book(0), Vec3::ZERO));
        assert!(r.vr_claim(1, Object::Book(1), Vec3::ZERO));
        for obj in [Object::Phone, Object::Remote, Object::Mug] {
            let (action, _) = r.portable_pickup(obj).unwrap();
            assert!(!r.vr_portable_actions(obj).unwrap().contains(&action));
            r.vr_return_hand(0);
            assert!(r.vr_portable_actions(obj).unwrap().contains(&action));
            assert!(r.vr_claim(0, Object::Book(0), Vec3::ZERO));
        }
    }
    #[test]
    fn high_book_can_be_reached_with_either_ray() {
        for i in 0..2 {
            let mut r = Room::default();
            let from = Vec3::new(-1.85, 1.35, 0.64);
            r.vr.input.pads[i].aim =
                Some(Mat4::look_at_rh(from, Room::book_at(1), Vec3::Y).inverse());
            assert!(r.vr_pickup(i, from));
            assert!(r.vr.loose[i] == Some(Object::Book(1)));
            r.vr.input.pads[1 - i].aim = r.vr.input.pads[i].aim;
            assert!(!r.vr_pickup(1 - i, from));
        }
    }
    #[test]
    fn separate_hands_hold_different_props() {
        let mut r = Room::default();
        assert!(r.vr_pickup(0, r.phone.hit_box().0));
        assert!(!r.vr_pickup(0, r.remote.home()));
        assert!(r.vr_pickup(1, r.remote.home()));
        assert!(r.remote.held && r.phone.held && r.remote.hand != r.phone.hand);
    }
    #[test]
    fn drawer_items_respect_access_and_ownership() {
        let mut r = Room::default();
        for i in 0..3 {
            r.drawers[0] = 0.;
            assert!(!r.vr_pickup(0, r.kit_at(i, false)));
            r.drawers[0] = 0.365;
            assert!(r.vr_pickup(0, r.kit_at(i, false)));
            assert!(r.vr.loose[0] == Some(Object::Kit(i)));
            let obj = r.vr.loose[0].take().unwrap();
            r.vr_release_loose(obj, r.kit_at(i, true));
            assert!(r.kit.out[i]);
            assert!(r.vr_pickup(1, r.kit_at(i, true)));
            let obj = r.vr.loose[1].take().unwrap();
            r.vr_release_loose(obj, r.kit_at(i, false));
            assert!(!r.kit.out[i]);
        }
    }
    #[test]
    fn book_returns_and_cup_can_be_picked_up() {
        let mut r = Room::default();
        assert!(r.vr_pickup(1, Room::book_at(0)));
        assert!(r.vr.loose[1] == Some(Object::Book(0)));
        r.vr.input.pads[1].grip = Some(Mat4::IDENTITY);
        r.vr_grab(1);
        assert!(r.vr.loose[1].is_none());
        assert!(r.vr_pickup(1, r.cup()));
        assert!(r.drink.held);
    }
}
