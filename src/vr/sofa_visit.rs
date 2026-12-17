//! An optional visit once per sofa sit. The resident's normal navigation
//! owns approach, footfalls and facing. Only the settled pose is overridden.
use super::super::navigation::Floor;
use super::{Object, Room, Vec3};
#[derive(Default)]
pub(super) struct Visit {
    wait: f32,
    pub(super) route: Option<Vec3>,
    elapsed: f32,
    pub(super) weight: f32,
    done: bool,
}
impl Room {
    pub(in crate::ui) fn vr_visit_weight(&self) -> f32 {
        let t = self.vr.visit.weight;
        super::transition::ease(t)
    }
    pub(in crate::ui::game) fn vr_visit_holds(&self) -> bool {
        self.vr.visit.weight > 0.
            || self.vr.visit.wait > 0. && self.vr.visit.route.is_none() && !self.vr.visit.done
    }
    pub(super) fn end_visit_route(&mut self) {
        if let Some(focus) = self.vr.visit.route.take() {
            if self.resident.vr_visit_target(focus) {
                self.resident.stop_walking();
            }
        }
    }
    pub(in crate::ui) fn vr_visit_tick(&mut self, free: bool, dt: f32) -> bool {
        let dt = dt.clamp(0., 0.06);
        let seated = self.seat == Some(Object::Sofa) && self.sitting > 0.95 && self.recline == 0.;
        let allowed = seated
            && !self.room_meditating()
            && free
            && self.can_guide()
            && !self.invite
            && !self.apartment.holds_position()
            && !self.vr.tail.active()
            && !self.vr_guiding()
            && !self.chess.viewing();
        if !allowed || self.vr.visit.done {
            self.end_visit_route();
            let v = &mut self.vr.visit;
            v.wait = 0.;
            v.elapsed = 0.;
            v.done = seated && (v.done || v.weight > 0.);
            v.weight = (v.weight - dt / 0.75).max(0.);
            return v.weight > 0.;
        }
        if self.vr.visit.weight > 0. {
            let v = &mut self.vr.visit;
            v.weight = (v.weight + dt / 1.05).min(1.);
            v.elapsed += dt;
            v.done = v.elapsed >= 9.;
            return true;
        }
        if let Some(focus) = self.vr.visit.route {
            if !self.resident.vr_visit_target(focus) || self.vr.visit.elapsed > 32. {
                self.end_visit_route();
                self.vr.visit.done = true;
                return false;
            }
            if self.resident.facing_target() {
                self.end_visit_route();
                self.vr.visit.elapsed = 0.;
                self.vr.visit.weight = (dt / 1.05).max(0.0001);
            } else if !self.vr_pauses_autonomy() {
                self.vr.visit.elapsed += dt;
            }
            return true;
        }
        if self.vr_pauses_autonomy() || self.resident.walking() || self.resident.focused() {
            self.vr.visit.wait = 0.;
            return false;
        }
        self.vr.visit.wait += dt;
        if self.vr.visit.wait < 2.8 {
            return true;
        }
        // Sofa faces +X. Use its seat position, independent of headset yaw.
        // Leave lateral alternatives for a player who stood directly in front.
        let floor = Floor::new(self);
        let mut path = None;
        for z in [0., 0.30, -0.30, 0.56, -0.56] {
            let stops = [0.86, 1.02].map(|d| self.hips + Vec3::new(d, 0., z));
            path = floor.route(self.resident.position, &stops);
            if path.is_some() {
                break;
            }
        }
        let Some(path) = path else {
            self.vr.visit.done = true;
            return false;
        };
        let focus = self.eye;
        self.resident
            .approach(focus, path, self.settings.agent_stride_m);
        self.vr.visit.route = Some(focus);
        true
    }
}

#[test]
fn sofa_visit_walks_faces_player_and_releases() {
    for z in [6.5, 7.45, 8.4] {
        let mut r = Room::default();
        r.seat = Some(Object::Sofa);
        r.sitting = 1.;
        r.standing = Vec3::new(1.95, 1.58, z);
        r.hips = r.home.sit(r.standing);
        r.eye = r.seated_eye(Object::Sofa);
        r.resident.position = Vec3::new(2.36, 0., 7.63);
        for _ in 0..180 {
            assert!(!r.vr_visit_tick(false, 1. / 60.));
        }
        assert!(!r.vr_visit_holds());
        for _ in 0..900 {
            r.vr_visit_tick(true, 1. / 60.);
            r.advance_resident(1. / 60., true, true, true, true, 0.);
            if r.vr_visit_weight() > 0.99 {
                break;
            }
        }
        assert!(
            r.vr_visit_weight() > 0.99,
            "seat {z} root {:?}",
            r.resident.position
        );
        let d = r.resident.position - r.hips;
        assert!(d.x > 0.7 && d.length() < 1.25);
        assert!((glam::Quat::from_rotation_y(r.resident.yaw) * Vec3::Z).dot(-d.normalize()) > 0.98);
        r.seat = None;
        for _ in 0..60 {
            r.vr_visit_tick(true, 1. / 60.);
        }
        assert!(!r.vr_visit_holds() && !r.resident.focused());
    }
}
