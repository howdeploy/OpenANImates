//! The living-room face of the solid bedroom partition, away from the door.
//! Keep navigation clearance until arrival, then align the posed back to the wall.
use super::super::navigation::Floor;
use super::{gesture_library as clips, transition::ease, Mat4, Model, Room, Vec3};
const FACE: f32 = 3.06;
const STOP: Vec3 = Vec3::new(1.95, 0., FACE + 0.38);
#[derive(Default)]
pub(super) struct Wall {
    focus: Option<Vec3>,
    elapsed: f32,
    weight: f32,
    leaving: bool,
}
impl Wall {
    pub(super) fn active(&self) -> bool {
        self.focus.is_some() || self.weight > 0.
    }
}
impl Room {
    pub(in crate::ui::game) fn room_wall_next(&self) -> bool {
        self.leisure.quiet.wall_next || clips::sitting().is_none()
    }
    pub(in crate::ui::game) fn room_wall_target(&self, standing: bool) -> Option<(Vec3, bool)> {
        if self.leisure.wall.active() {
            return Some((STOP, true));
        }
        (standing
            && clips::wall().is_some()
            && !self.leisure.texting.active()
            && self.free_to_stand()
            && !self.leisure_blocked()
            && !self.invite
            && self.seat.is_none()
            && !self.visit_busy())
        .then_some((STOP, false))
    }
    pub(in crate::ui::game) fn room_start_wall(&mut self, stop: Vec3) -> Result<(), String> {
        let path = Floor::new(self)
            .route(self.resident.position, &[stop])
            .ok_or("Wall is blocked")?;
        let focus = stop + Vec3::Z;
        self.resident
            .approach(focus, path, self.settings.agent_stride_m);
        self.leisure.wall = Wall {
            focus: Some(focus),
            ..Default::default()
        };
        self.leisure.quiet.free = 0.;
        self.leisure.quiet.wall_next = false;
        self.leisure.quiet.phone_next = true;
        Ok(())
    }
    pub(in crate::ui::game) fn room_end_wall(&mut self) {
        if self
            .leisure
            .wall
            .focus
            .is_some_and(|p| self.resident.vr_visit_target(p))
        {
            self.resident.stop_walking()
        }
        self.leisure.wall = Wall::default();
    }
    pub(in crate::ui::game) fn room_release_wall(&mut self) {
        self.leisure.wall.leaving = true;
    }
    pub(in crate::ui::game) fn room_wall_holds(&self) -> bool {
        self.leisure.wall.weight > 0.
    }
    pub(in crate::ui) fn room_wall_tick(&mut self, free: bool, dt: f32) -> bool {
        if !self.leisure.wall.active() {
            return false;
        }
        let dt = dt.clamp(0., 0.06);
        let cancel = !free
            || !self.free_to_stand()
            || self.leisure_blocked()
            || self.seat.is_some()
            || self.invite
            || self.chess.viewing();
        let w = &mut self.leisure.wall;
        w.elapsed += dt;
        w.leaving |= cancel;
        if let Some(p) = w.focus {
            if w.leaving || w.elapsed > 32. || !self.resident.vr_visit_target(p) {
                self.room_end_wall();
                return false;
            }
            if !self.resident.facing_target() {
                return true;
            }
            self.resident.stop_walking();
            w.focus = None;
            w.elapsed = 0.;
        }
        w.leaving |= w.elapsed >= 13.;
        w.weight = (w.weight + if w.leaving { -dt / 0.8 } else { dt / 1.1 }).clamp(0., 1.);
        w.active()
    }
    pub(in crate::ui) fn room_wall_clip(
        &self,
    ) -> Option<(&'static crate::ui::dance::Motion, f32, f32)> {
        if !self.room_wall_holds() {
            return None;
        }
        Some((clips::wall()?, 0., ease(self.leisure.wall.weight)))
    }
    pub(in crate::ui::game) fn room_wall_support(&self, m: &Model, base: Mat4) -> Mat4 {
        if !self.room_wall_holds() {
            return base;
        }
        let mut back = f32::INFINITY;
        #[cfg(feature = "vr")]
        for (i, pad) in [
            (0, 0.12),
            (2, 0.11),
            (5, 0.115),
            (8, 0.05),
            (9, 0.04),
            (12, 0.05),
            (13, 0.04),
        ] {
            if let Some(b) = m.vr_bones[i] {
                back = back.min((base * b).w_axis.z - pad)
            }
        }
        if !back.is_finite() {
            for (target, pad) in [
                (crate::Target::Torso, 0.14),
                (crate::Target::Head, 0.115),
                (crate::Target::LeftHand, 0.04),
                (crate::Target::RightHand, 0.04),
            ] {
                if let Some(p) = m.anchor(target) {
                    back = back.min(base.transform_point3(p).z - pad);
                }
            }
        }
        if !back.is_finite() {
            return base;
        }
        let correction = (FACE + 0.01 - back).clamp(-0.31, 0.12);
        Mat4::from_translation(Vec3::Z * (correction * ease(self.leisure.wall.weight))) * base
    }
}
#[test]
fn wall_route_faces_room_then_releases() {
    let mut r = Room::default();
    r.resident.position = Vec3::new(2.36, 0., 7.63);
    r.room_start_wall(STOP).unwrap();
    for _ in 0..1100 {
        r.room_wall_tick(true, 1. / 60.);
        r.advance_resident(1. / 60., true, true, true, true, 0.);
        if r.leisure.wall.weight >= 1. {
            break;
        }
    }
    assert!(
        r.leisure.wall.weight >= 1.
            && r.resident.position.distance(STOP) < 0.04
            && r.resident.yaw.cos() > 0.99
    );
    r.room_release_wall();
    for _ in 0..60 {
        r.room_wall_tick(true, 1. / 60.);
    }
    assert!(!r.leisure.wall.active() && !r.resident.focused());
}
