//! Only XR-specific overrides and interruptions belong here.
use super::Room;
use crate::ui::rig::RoomMotion;
impl Room {
    pub(in crate::ui::game) fn vr_visit_pending(&self) -> bool {
        self.vr_visit_holds() || self.vr.visit.route.is_some()
    }
    pub(in crate::ui::game) fn vr_can_idle(&self) -> bool {
        self.can_guide()
    }
    pub(in crate::ui::game) fn vr_planner_free(&mut self, free: bool, dt: f32) -> bool {
        let visiting = self.vr_visit_tick(free, dt);
        let available = free && !visiting && !self.vr_pauses_autonomy();
        let thanks = self.thanks_tick(available, dt);
        available && !thanks
    }
    pub(in crate::ui::game) fn vr_performance(&self, base: RoomMotion) -> RoomMotion {
        RoomMotion {
            vr_stroke: self.vr.gestures.affection.pose,
            vr_wrists: self.vr_wrist_goals(),
            vr_arm_tension: self.vr_arm_tension(),
            vr_pout: self.vr_pout(),
            vr_thanks_blush: self.thanks_blush(),
            room_gesture: self
                .vr_angry()
                .or(base.room_gesture)
                .or_else(|| self.thanks_clip()),
            vr_eye_closure: self.vr_eye_closure(),
            vr_visit: self.vr_visit_weight(),
            vr_pulls: self.vr_pulls(),
            vr_soft: self.vr_soft_offsets(),
            vr_contact_enabled: true,
            ..base
        }
    }
}
