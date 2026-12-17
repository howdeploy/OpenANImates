//! Personal desk items. The room still owns item state, remaining time and smoke.
use super::super::Action;
use super::{Input, Mat4, Object, Room, Vec3, SIDES};
type Pose = ([Mat4; 3], Mat4, [f32; 4], f32);
const TRAY: usize = 0;
const LIGHTER: usize = 1;
const PACK: usize = 2;
impl Room {
    pub(in crate::ui::game) fn vr_accessories(&self, mut pose: Pose) -> Pose {
        for (i, side) in SIDES.into_iter().enumerate() {
            let Some(m) = self.vr.displayed(side) else {
                continue;
            };
            if let Some(Object::Kit(j)) = self.vr.loose[i] {
                pose.0[j] = m * Mat4::from_rotation_x(-super::PROP_PITCH);
                if j == LIGHTER && self.vr.input.pads[i].press {
                    pose.2[2] = 2.57;
                    pose.2[3] = 1.;
                }
            }
            if self.kit.in_hand() && self.kit.hand == side {
                pose.1 = m;
                if self.vr.drawing {
                    pose.3 = 1.;
                }
            }
        }
        pose
    }
    fn vr_accessory_at(&self, j: usize) -> Option<Vec3> {
        if let Some(i) = self
            .vr
            .loose
            .iter()
            .position(|o| *o == Some(Object::Kit(j)))
        {
            return self.vr.tracked_item(SIDES[i]).map(|m| m.w_axis.truncate());
        }
        if let Some(m) = self
            .vr
            .items
            .matrix(super::props::Item::Prop(Object::Kit(j)))
        {
            return Some(m.w_axis.truncate());
        }
        self.kit.out[j].then(|| self.kit_at(j, true))
    }
    pub(super) fn vr_accessory_input(&mut self, old: Input) -> bool {
        let mut used = false;
        for i in 0..2 {
            let Some(Object::Kit(j)) = self.vr.loose[i] else {
                continue;
            };
            let pad = self.vr.input.pads[i];
            if !pad.press || pad.grip.is_none() {
                continue;
            }
            used = true;
            if j == PACK
                && !old.pads[i].press
                && !self.kit.in_hand()
                && !self.vr_occupied(1 - i)
                && self.vr.input.pads[1 - i].grip.is_some()
            {
                if let Some(message) = self.missing_kit() {
                    self.notice(message.into());
                    continue;
                }
                self.kit.hand = SIDES[1 - i];
                self.kit_step(Object::Kit(PACK), Action::TakeStick, 0.77, 1., 1.);
                self.vr.pulse(1 - i);
            }
            if j == LIGHTER && self.kit.needs_flame() {
                if let (Some(a), Some(b)) = (self.vr_accessory_at(j), self.vr.prop(self.kit.hand)) {
                    if a.distance(b.transform_point3(-Vec3::Z * 0.075)) < 0.105 {
                        self.kit_step(Object::Cigarette, Action::Ignite, 0.92, 1.34, 1.34);
                        self.vr.pulse(i);
                    }
                }
            }
        }
        let was = std::mem::take(&mut self.vr.drawing);
        if self.kit.in_hand() {
            if let Some(m) = self.vr.prop(self.kit.hand) {
                let tip = m.transform_point3(-Vec3::Z * 0.061);
                if self
                    .vr_accessory_at(TRAY)
                    .is_some_and(|p| tip.distance(p) < 0.065)
                {
                    self.kit_step(Object::Cigarette, Action::Snuff, 0.7, 1.04, 1.04);
                    return true;
                }
                let mouth = self.vr.head.transform_point3(Vec3::new(0., -0.085, -0.085));
                self.vr.drawing = self
                    .kit_actions(Object::Cigarette)
                    .contains(&Action::Inhale)
                    && mouth.distance(m.w_axis.truncate()) < if was { 0.15 } else { 0.085 };
                if self.vr.drawing && !was {
                    self.kit_step(Object::Cigarette, Action::Inhale, 0.62, 0.64, 0.64);
                }
            }
        }
        used
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_handed_accessories_follow_hands() {
        let mut r = Room::default();
        r.kit.out = [true; 3];
        for p in &mut r.vr.input.pads {
            p.grip = Some(Mat4::IDENTITY);
        }
        r.vr.loose[0] = Some(Object::Kit(PACK));
        r.vr.input.pads[0].press = true;
        assert!(r.vr_accessory_input(Input::default()));
        assert!(r.kit.needs_flame() && r.kit.hand == SIDES[1]);
        r.vr.loose[0] = Some(Object::Kit(LIGHTER));
        r.vr.input.pads[0].grip = Some(Mat4::from_translation(Vec3::new(-0.08, 0., -0.05)));
        assert!(r.vr_accessory_input(Input::default()));
        assert!(r.kit.smoking());
        r.vr.loose[0] = Some(Object::Kit(TRAY));
        r.vr_accessory_input(Input::default());
        assert!(!r.kit.in_hand() && r.kit.stubs == 1);
    }
}
