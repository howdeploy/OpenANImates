//! Near-hand interactions. Handles use the same positions and travel as the room geometry.
use super::super::{dining, home, lounge, DRAWER_TRAVEL, POWER_BUTTON, WALL_SWITCH};
use super::{egui, vec3, Object, Room, Vec3, SIDES};

#[derive(Clone, Copy)]
pub(super) struct Drag {
    hand: usize,
    obj: Object,
    start: Vec3,
    axis: Vec3,
    initial: f32,
    value: f32,
}

fn inverse_smooth(v: f32) -> f32 {
    0.5 - ((1. - 2. * v.clamp(0., 1.)).asin() / 3.).sin()
}

impl Room {
    pub(super) fn vr_handle(&mut self, hand: usize, at: Vec3) -> bool {
        if self.vr.drag.is_some() || self.interactions.reserved() || self.vr_occupied(hand) {
            return false;
        }
        let mut best = None;
        let mut distance = 0.15;
        let mut offer = |obj, point: Vec3, axis, initial| {
            let d = at.distance(point);
            if d < distance && !self.apartment.reserved(obj) {
                distance = d;
                best = Some(Drag {
                    hand,
                    obj,
                    start: at,
                    axis,
                    initial,
                    value: initial,
                });
            }
        };
        use Object::*;
        for i in 0..2 {
            offer(
                Door(i),
                self.home.handle(i, self.eye),
                if i == 0 { -Vec3::X } else { Vec3::Z } * 0.98,
                self.home.pose()[i],
            );
            let dir = if i == 0 { 1. } else { -1. };
            if self.sash * dir >= 0. && self.curtain < 0.7 {
                offer(
                    Window(i),
                    self.window_grip(i),
                    Vec3::Z * dir * lounge::TRAVEL,
                    self.sash.abs(),
                );
            }
        }
        for i in 0..self.drawers.len() {
            if i == 0
                && self.drawers[0] > 0.31
                && (0..3).any(|j| {
                    !self.kit.out[j]
                        && !self.vr.loose.contains(&Some(Kit(j)))
                        && at.distance(self.kit_at(j, false))
                            < at.distance(self.drawer(0)).min(0.085)
                })
            {
                continue;
            }
            offer(
                Drawer(i),
                self.drawer(i),
                Vec3::Z * DRAWER_TRAVEL,
                self.drawers[i] / DRAWER_TRAVEL,
            );
        }
        offer(
            Closet,
            vec3(2.011, 1.14, 0.832 + self.slide),
            Vec3::Z,
            self.slide,
        );
        // The curtain value measures coverage. Both edges move towards the
        // middle when closing, and away from the middle when opening.
        for side in [-1., 1.] {
            let mut edge = self.curtain_grip(vec3(0., 0., -1.6 + side));
            edge.y = at.y.clamp(0.65, 2.15);
            offer(
                Curtain,
                edge,
                -Vec3::Z * side * (1.159 * 0.99 * 0.78),
                self.curtain,
            );
            let mut pleat = self.home.curtain_grip(1.23 + side * 0.1);
            pleat.y = at.y.clamp(0.65, 2.15);
            offer(
                HallCurtain,
                pleat,
                -Vec3::X * side * (1.982 * 0.95),
                self.home.curtain,
            );
        }
        offer(Lamp, self.task_lamp.shade().w_axis.truncate(), Vec3::X, 0.);
        if self.seat.is_none() {
            offer(
                Chair,
                self.chair_pos() + vec3(at.x.clamp(-0.15, 0.15), 0.544, 0.314),
                Vec3::Z * 0.5,
                self.chair,
            );
            for i in 0..2 {
                let center = self.dining_position(i);
                let back = dining::back(i);
                let top =
                    center + vec3((at.x - center.x).clamp(-0.173, 0.173), 0.378, 0.) + back * 0.183;
                offer(DiningChair(i), top, back * dining::TRAVEL, self.dining[i]);
            }
        }
        self.vr.drag = best;
        best.is_some()
    }

    pub(in crate::ui::game) fn vr_tick_doors(&mut self, dt: f32) {
        for i in 0..2 {
            if self.vr.drag.is_some_and(|d| d.obj == Object::Door(i)) {
                continue;
            }
            if !self.home.open[i] && self.home.slide[i] > 0. && self.doorway_occupied(i) {
                self.set_door(i, true);
            }
            self.home.tick_door(i, dt);
        }
    }

    pub(super) fn vr_drag(&mut self, enabled: bool) {
        let Some(mut d) = self.vr.drag.take() else {
            return;
        };
        let pad = self.vr.input.pads[d.hand];
        let held =
            enabled && pad.holding() && pad.grip.is_some() && !self.apartment.reserved(d.obj);
        if held {
            let at = self.vr.prop(SIDES[d.hand]).unwrap().w_axis.truncate();
            let delta = at - d.start;
            if d.obj == Object::Lamp {
                self.task_lamp
                    .adjust(egui::vec2(delta.x * 3., -delta.y * 3.));
                d.start = at;
            }
            d.value = (d.initial + delta.dot(d.axis) / d.axis.length_squared()).clamp(0., 1.);
            if d.obj == Object::Curtain && d.initial > 0.98 {
                // At the closed seam both folds are within tracking noise.
                d.value = (d.initial - delta.z.abs() / d.axis.length()).max(0.);
            }
        }
        let open = d.value >= 0.5;
        let v = if held {
            d.value
        } else if open {
            1.
        } else {
            0.
        };
        use Object::*;
        match d.obj {
            Door(i) => {
                if !held {
                    self.set_door(i, open);
                } else {
                    let (_, center, half) = home::door(i, inverse_smooth(d.value));
                    let inside = |p: Vec3, r: f32| {
                        let diff = (p - center).abs() - half;
                        diff.x < r && diff.z < r
                    };
                    if d.value >= self.home.pose()[i]
                        || (!inside(self.eye, 0.21) && !inside(self.resident.centre(), 0.32))
                    {
                        self.home.slide[i] = inverse_smooth(d.value);
                    } else {
                        d.value = self.home.pose()[i];
                    }
                }
            }
            Drawer(i) => self.drawers[i] = v * DRAWER_TRAVEL,
            DiningChair(i) => self.dining[i] = v,
            Closet => {
                self.slide = v;
                self.closet_open = open;
            }
            Curtain => {
                self.curtain = v;
                self.closed = open;
            }
            HallCurtain => self.home.curtain = v,
            Window(i) => {
                self.sash = if i == 0 { v } else { -v };
                self.latch = self.sash.signum() * if v > 0. { 1. } else { 0. };
            }
            Chair => {
                self.chair = v;
                self.pulled = open;
            }
            _ => {}
        }
        if held {
            self.vr.drag = Some(d);
        }
    }

    pub(super) fn vr_switches(&mut self) -> bool {
        let mut hit = None;
        for i in 0..2 {
            if self.vr.input.pads[i].holding() || self.vr.input.pads[i].middle {
                continue;
            }
            for tip in self.vr_pads(i) {
                let mut probe = |obj, p: Vec3, r| {
                    if tip.distance(p) < r && home::zone(p) == home::zone(self.eye) {
                        hit = Some((obj, p, i));
                    }
                };
                probe(Object::Tower, POWER_BUTTON, 0.032);
                probe(Object::CeilingSwitch, WALL_SWITCH, 0.06);
                probe(
                    Object::Lamp,
                    self.task_lamp.shade().w_axis.truncate(),
                    0.065,
                );
                for (j, (p, _)) in home::SWITCHES.iter().enumerate() {
                    probe(Object::Light(j), *p, 0.06);
                }
            }
        }
        let previous = self.vr.switch;
        self.vr.switch = hit.map(|v| v.0);
        let Some((obj, p, i)) = hit else {
            return false;
        };
        if previous != Some(obj) && !self.apartment.reserved(obj) {
            match obj {
                Object::Tower => self.displays.set_power(!self.displays.powered()),
                Object::Light(j) => self.home.lights[j] = !self.home.lights[j],
                Object::CeilingSwitch => self.ceiling = !self.ceiling,
                Object::Lamp => self.lamp = !self.lamp,
                _ => {}
            }
            self.vr.pulse(i);
            self.sound("PowerButton", p);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Input, Mat4};
    use super::*;
    fn move_to(r: &mut Room, hand: usize, at: Vec3) {
        let pad = &mut r.vr.input.pads[hand];
        pad.grab = 1.;
        pad.grip = Some(Mat4::from_translation(
            at - super::super::Vr::palm_offset(SIDES[hand]),
        ));
        r.vr_drag(true);
    }

    fn release(r: &mut Room, hand: usize) {
        r.vr.input.pads[hand].grab = 0.;
        r.vr_drag(true);
        assert!(r.vr.drag.is_none());
    }

    #[test]
    fn door_grip_owns_position_and_occupied_threshold_reopens() {
        for (i, axis) in [-Vec3::X, Vec3::Z].into_iter().enumerate() {
            for hand in 0..2 {
                let mut r = Room::default();
                let threshold = home::door(i, 0.).1;
                let normal = if i == 0 { Vec3::Z } else { Vec3::X };
                r.eye = threshold + normal * SIDES[hand].sign() * 0.7;
                r.resident.position = Vec3::ZERO;
                let start = r.home.handle(i, r.eye);
                assert!(r.vr_handle(hand, start));
                move_to(&mut r, hand, start + axis * 0.49);
                let position = r.home.pose()[i];
                for _ in 0..30 {
                    r.vr_tick_doors(1. / 90.);
                }
                assert_eq!(r.home.pose()[i], position);
                move_to(&mut r, hand, start + axis * 0.75);
                release(&mut r, hand);
                r.vr_tick_doors(1.);
                assert_eq!(r.home.pose()[i], 1.);
                let back = r.home.handle(i, r.eye);
                assert!(r.vr_handle(hand, back));
                move_to(&mut r, hand, back - axis * 0.55);
                release(&mut r, hand);
                assert!(!r.home.open[i]);
                if hand == 0 {
                    r.eye = threshold;
                } else {
                    r.resident.position = threshold;
                }
                r.vr_tick_doors(1.);
                assert!(r.home.open[i] && r.home.pose()[i] == 1.);
                r.eye = threshold + normal;
                r.resident.position = Vec3::ZERO;
                r.set_door(i, false);
                r.vr_tick_doors(1.);
                assert_eq!(r.home.pose()[i], 0.);
            }
        }
    }

    #[test]
    fn curtains_follow_grabbed_edge_in_both_directions() {
        for hand in 0..2 {
            let side = SIDES[hand].sign();
            let mut r = Room::default();
            let guide = vec3(0., 0., -1.6 + side);
            let start = r.curtain_grip(guide);
            assert!(r.vr_handle(hand, start));
            let mid = start - Vec3::Z * side * 0.54;
            move_to(&mut r, hand, mid);
            assert!((r.curtain_grip(guide).z - mid.z).abs() < 0.001);
            release(&mut r, hand);
            assert!(r.closed && r.curtain == 1.);
            let seam = r.curtain_grip(guide);
            assert!(r.vr_handle(hand, seam));
            move_to(&mut r, hand, start);
            release(&mut r, hand);
            assert!(!r.closed && r.curtain == 0.);
            let x = 1.23 + side * 0.1;
            let start = r.home.curtain_grip(x);
            assert!(r.vr_handle(hand, start));
            let mid = start - Vec3::X * side * 1.1;
            move_to(&mut r, hand, mid);
            assert!((r.home.curtain_grip(x).x - mid.x).abs() < 0.001);
            release(&mut r, hand);
            assert_eq!(r.home.curtain, 1.);
            let closed = r.home.curtain_grip(x);
            assert!(r.vr_handle(hand, closed));
            move_to(&mut r, hand, start);
            release(&mut r, hand);
            assert_eq!(r.home.curtain, 0.);
        }
    }

    #[test]
    fn windows_drawers_and_closet_round_trip() {
        for hand in 0..2 {
            let mut r = Room::default();
            for j in 0..r.drawers.len() {
                let from = r.drawer(j);
                assert!(r.vr_handle(hand, from));
                move_to(&mut r, hand, from + Vec3::Z * 0.3);
                release(&mut r, hand);
                assert_eq!(r.drawers[j], DRAWER_TRAVEL);
                assert!(r.vr_handle(hand, r.drawer(j)));
                move_to(&mut r, hand, from);
                release(&mut r, hand);
                assert_eq!(r.drawers[j], 0.);
            }
            let from = vec3(2.011, 1.14, 0.832);
            assert!(r.vr_handle(hand, from));
            move_to(&mut r, hand, from + Vec3::Z);
            release(&mut r, hand);
            assert!(r.closet_open);
            assert!(r.vr_handle(hand, from + Vec3::Z));
            move_to(&mut r, hand, from);
            release(&mut r, hand);
            assert!(!r.closet_open);
            let from = r.window_grip(hand);
            assert!(r.vr_handle(hand, from));
            move_to(
                &mut r,
                hand,
                from - Vec3::Z * SIDES[hand].sign() * lounge::TRAVEL,
            );
            release(&mut r, hand);
            assert_eq!(r.sash, -SIDES[hand].sign());
            assert!(r.vr_handle(hand, r.window_grip(hand)));
            move_to(&mut r, hand, from);
            release(&mut r, hand);
            assert_eq!(r.sash, 0.);
        }
    }
    #[test]
    fn backrests_have_grips_at_the_rendered_height() {
        let mut r = Room::default();
        let chair = r.chair_pos() + vec3(0.10, 0.544, 0.314);
        assert!(r.vr_handle(0, chair));
        assert!(r.vr.drag.take().unwrap().obj == Object::Chair);
        for i in 0..2 {
            let top = r.dining_position(i) + vec3(-0.15, 0.378, 0.) + dining::back(i) * 0.183;
            assert!(r.vr_handle(1, top));
            assert!(r.vr.drag.take().unwrap().obj == Object::DiningChair(i));
        }
    }
    #[test]
    fn remote_pad_contact_toggles_once_until_lifted() {
        let mut r = Room::default();
        assert!(r.vr_pickup(0, r.remote.home()));
        r.vr.input.pads[0].grip = Some(Mat4::IDENTITY);
        let remote = r.vr.prop(SIDES[0]).unwrap();
        let mut j: super::super::hands::Joints = Default::default();
        j[0] = vec3(0., 0.015, 0.15);
        j[6] = vec3(0., 0.015, 0.07);
        j[7] = vec3(0., 0.015, 0.05);
        j[8] = vec3(0., 0.019, 0.);
        j[9] = vec3(0., 0.029, 0.);
        r.vr.input.pads[1].joints = Some(j.map(|p| remote.transform_point3(p)));
        let before = r.remote.strip_state();
        assert!(r.vr_remote_input(Input::default()));
        assert!(r.vr_remote_input(Input::default()));
        assert_ne!(before["on"], r.remote.strip_state()["on"]);
        let hand = r.vr.input.pads[1].joints.take();
        assert!(!r.vr_remote_input(Input::default()));
        r.vr.input.pads[1].joints = hand;
        assert!(r.vr_remote_input(Input::default()));
        assert_eq!(before["on"], r.remote.strip_state()["on"]);
    }

    #[test]
    fn both_sliding_doors_follow_their_rails() {
        for (i, axis) in [-Vec3::X, Vec3::Z].into_iter().enumerate() {
            let mut r = Room::default();
            r.home.slide[i] = 0.;
            r.home.open[i] = false;
            let at = r.home.handle(i, r.eye);
            assert!(r.vr_handle(0, at));
            let pad = &mut r.vr.input.pads[0];
            pad.grab = 1.;
            pad.grip = Some(Mat4::from_translation(
                at + axis * 0.65 - super::super::Vr::palm_offset(SIDES[0]),
            ));
            r.vr_drag(true);
            assert!((r.home.pose()[i] - 0.65 / 0.98).abs() < 0.001);
            r.vr.input.pads[0].grab = 0.;
            r.vr_drag(true);
            assert!(r.home.open[i]);
        }
    }
    #[test]
    fn door_follows_hand_linearly() {
        for n in 0..=100 {
            let t = n as f32 / 100.;
            assert!((super::super::super::smooth(inverse_smooth(t)) - t).abs() < 0.0001);
        }
    }
}
