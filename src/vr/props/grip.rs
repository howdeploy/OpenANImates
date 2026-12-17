//! Capture the rigid transform once, before the scripted slot or body is removed.
//! A distance pickup still uses the authored palm pose.
use super::*;

impl Room {
    pub(in crate::ui::game::vr) fn vr_bind_item(
        &mut self,
        hand: usize,
        item: Item,
        pose: Option<Mat4>,
    ) {
        self.vr.items.offset[hand] = None;
        let Some(grip) = self.vr.prop(SIDES[hand]) else {
            return;
        };
        let Some(pose) = pose else { return };
        let reach = match item {
            Item::Baked(i) if i >= 11 => tableware::entry(i).unwrap().half.length() + 0.065,
            Item::Baked(6..=8) | Item::Prop(Object::Book(_) | Object::Game(_)) => 0.21,
            Item::Baked(9) => 0.19,
            Item::Baked(0..=3) => 0.075,
            _ => 0.135,
        };
        let local = grip.inverse() * pose;
        if !local.is_finite() || local.w_axis.truncate().length() > reach {
            return;
        }
        // The authored drinking and desk poses undo the default wrist pitch.
        let local = match item {
            Item::Prop(Object::Phone) => {
                // Keep the touched point in the palm while aligning the screen
                // with the preferred controller tilt.
                let contact = local.inverse().transform_point3(Vec3::ZERO);
                let mount = self.phone_mount(Mat4::IDENTITY);
                Mat4::from_translation(-mount.transform_vector3(contact))
            }
            Item::Prop(Object::Mug | Object::Kit(_)) => {
                local * Mat4::from_rotation_x(super::super::PROP_PITCH)
            }
            _ => local,
        };
        self.vr.items.offset[hand] = Some(local);
    }

    pub(in crate::ui::game::vr) fn vr_pick_pose(&self, obj: Object) -> Option<Mat4> {
        let id = Item::Prop(obj);
        self.vr.items.matrix(id).or_else(|| {
            Some(match obj {
                Object::Mug => self.cup_pose(),
                Object::Phone => self.phone_pose().0,
                Object::Remote => self.remote_pose(),
                Object::Book(j) => self.book_pose(j),
                Object::Game(j) => self.game_pose(j),
                Object::Kit(j) => self.smoking_pose().0[j],
                _ => return None,
            })
        })
    }
}
