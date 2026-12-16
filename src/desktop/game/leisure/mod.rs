//! Voluntary apartment activities shared by Windows desktop and OpenXR.
//! The planner owns the route. Sample authored clips after the gait step.
mod arrival;
pub(super) mod gesture_library;
mod lounge;
mod quiet_rest;
mod texting;
pub(super) mod transition;
mod wall_rest;
use super::{Mat4, Model, Object, Room, Vec3};
use crate::ui::rig::RoomMotion;
#[derive(Default)]
pub(super) struct Leisure {
    lounge: lounge::Lounge,
    arrival: arrival::Arrival,
    texting: transition::Transition,
    wall: wall_rest::Wall,
    quiet: quiet_rest::Quiet,
}
impl Room {
    #[cfg(feature = "vr")]
    pub(super) fn clear_leisure(&mut self) {
        self.room_end_wall();
        self.room_end_lounge();
        self.leisure = Default::default();
    }
    fn visit_busy(&self) -> bool {
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_visit_pending();
        }
        false
    }
    fn thanking(&self) -> bool {
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_thanking();
        }
        false
    }
    fn actor_scale(&self) -> f32 {
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_companion_scale();
        }
        1.
    }
    fn leisure_blocked(&self) -> bool {
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_pauses_autonomy();
        }
        self.hand.is_some() || self.carry.is_some() || self.hammer.is_some() || self.busy_hand()
    }
    fn free_to_stand(&self) -> bool {
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_can_idle();
        }
        let r = &self.resident;
        !r.resting
            && r.rest.is_none()
            && r.sit == 0.
            && r.bag.is_none()
            && r.bed == 0.
            && !self.interactions.reserved()
            && self.drink.service.is_none()
            && !self.apartment.reserved(Object::Resident)
            && self.motion.is_none()
            && self.wheel.is_none()
            && !self.panel_open()
            && !self.leisure_blocked()
    }
    pub(in crate::ui) fn leisure_planner_free(&mut self, free: bool, dt: f32) -> bool {
        static LOAD: std::sync::Once = std::sync::Once::new();
        LOAD.call_once(gesture_library::preload);
        let lounging = self.lounge_tick(free, dt);
        let free = free && !lounging;
        let wall = self.room_wall_tick(free, dt);
        let texting = self.room_text_tick(free && !wall, dt);
        let available = free && !wall && !texting;
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_planner_free(available, dt);
        }
        available && !self.leisure_blocked()
    }
    pub(in crate::ui) fn leisure_pose(
        &mut self,
        base: RoomMotion,
        available: bool,
        dt: f32,
    ) -> RoomMotion {
        let arrival = self.room_look_tick(base, available, dt);
        let seated = self.leisure.arrival.meditating;
        let standing = if self.vr_active() || self.free_to_stand() {
            self.room_standing_clip(base, dt)
        } else {
            None
        };
        let pose = RoomMotion {
            room_lounge: self.lounge_pose(base.relax),
            room_beside_gaze: self.beside_gaze(),
            room_look: arrival.filter(|_| !seated),
            room_meditation: arrival.filter(|_| seated),
            room_standing: standing,
            room_rest_clip: self.room_sitting_clip().or_else(|| self.room_wall_clip()),
            room_gesture: self.room_text_clip(),
            ..base
        };
        #[cfg(feature = "vr")]
        if self.vr_active() {
            return self.vr_performance(pose);
        }
        pose
    }
}

#[test]
fn desktop_idle_budget_survives_short_routine_interruptions() {
    let mut room = Room::default();
    assert!(!room.vr_active());
    for i in 0..3000 {
        room.room_quiet_tick(i % 120 != 0, 1. / 60.);
    }
    assert!(room.room_due_rest());
    room.invite = true;
    room.room_quiet_tick(false, 0.01);
    assert!(!room.room_due_rest());
}

#[test]
#[ignore = "Requires imported idle, sitting and lounge clips in LOCALAPPDATA"]
fn local_desktop_leisure_without_openxr() {
    let mut room = Room::default();
    let dt = 1. / 60.;
    assert!(room.leisure_planner_free(true, dt));
    assert!(!room.vr_active());
    let pose = room.leisure_pose(
        RoomMotion {
            idle: 1.,
            ..Default::default()
        },
        true,
        dt,
    );
    assert!(pose.room_standing.is_some());
    for (_, obj, edge) in room.room_rest_places() {
        let mut r = Room::default();
        r.resident.position = Vec3::new(edge.x + 0.585, 0., edge.z + 0.42);
        r.room_start_sit(obj, edge).unwrap();
        let mut sampled = false;
        for _ in 0..1500 {
            let free = r.leisure_planner_free(true, dt);
            let gait = r.advance_resident(dt, true, true, true, true, 0.);
            let pose = r.leisure_pose(gait, free, dt);
            sampled |= pose.room_rest_clip.is_some_and(|(_, _, w)| w > 0.95);
            if r.resident.rest.is_none() {
                break;
            }
        }
        assert!(sampled && r.resident.rest.is_none());
    }
    room.resident.position = super::walk::FOOT;
    room.resident.yaw = std::f32::consts::PI;
    room.room_start_lounge().unwrap();
    let mut sampled = false;
    for _ in 0..1800 {
        let free = room.leisure_planner_free(true, dt);
        let gait = room.advance_resident(dt, true, true, true, true, 0.);
        sampled |= room
            .leisure_pose(gait, free, dt)
            .room_lounge
            .is_some_and(|(_, w, _, _)| w > 0.95);
    }
    assert!(sampled && !room.resident.resting);
}
