//! World input only. The screen consumes trigger presses, the bezel keeps the wheel.
use super::super::tv::Tv;
#[cfg(test)]
use super::egui;
use super::{Object, Room, Vec3};
impl Room {
    pub(super) fn vr_end_tv_pointer(&mut self) {
        if self.vr.tv_hand.take().is_some() {
            self.tv.cancel_screen();
        }
        self.vr.tv_hit = false;
    }
    pub(super) fn vr_tv_pointer(
        &mut self,
        obj: Option<Object>,
        origin: Vec3,
        dir: Vec3,
        select: bool,
    ) -> bool {
        if obj != Some(Object::Television) {
            return false;
        }
        let Some((point, pixel)) = Tv::screen_hit(origin, dir) else {
            return false;
        };
        let hand = self.vr.pointing_hand();
        let pad = self.vr.input.pads[hand];
        self.vr.pointer = Some(point);
        if self.vr_occupied(hand)
            || self.apartment.reserved(Object::Television)
            || pad.grip.is_none()
        {
            return true;
        }
        if self.vr.tv_hand != Some(hand) {
            self.vr_end_tv_pointer();
        }
        self.vr.tv_hand = Some(hand);
        self.vr.tv_hit = true;
        self.tv.screen_input(pixel, select, pad.press);
        true
    }
}

#[test]
fn screen_edges_and_bezel() {
    let cast = |y, z| Tv::screen_hit(Vec3::new(1., y, z), Vec3::X).map(|p| p.1);
    let (x, y) = cast(1.515, 7.45).unwrap();
    assert!(x.abs_diff(640) <= 1 && y.abs_diff(360) <= 1);
    assert_eq!(cast(2.1449, 6.3301), Some((0, 0)));
    assert_eq!(cast(0.8851, 8.5699), Some((1279, 719)));
    assert_eq!(cast(2.16, 7.45), None);
    assert!(Tv::screen_hit(Vec3::ZERO, -Vec3::X).is_none());
}

#[test]
fn both_triggers_use_the_screen_without_a_wheel() {
    for i in 0..2 {
        let mut r = Room::default();
        r.seat = Some(Object::Sofa);
        r.eye = Vec3::new(0.55, 1.3, 7.45);
        let aim = glam::Mat4::look_at_rh(r.eye, Vec3::new(3.729, 1.515, 7.45), Vec3::Y).inverse();
        r.vr.input.pads[i].grip = Some(aim);
        r.vr.input.pads[i].aim = Some(aim);
        r.vr.previous = Some(r.vr.input);
        r.vr.input.pads[i].press = true;
        r.vr_dispatch(1., 0.01, false, egui::Vec2::ZERO, None);
        assert!(r.tv.visible && r.wheel.is_none() && r.vr.tv_hand == Some(i));
        r.vr.input.pads[i] = Default::default();
        r.vr_dispatch(1.1, 0.01, false, egui::Vec2::ZERO, None);
        assert!(r.vr.tv_hand.is_none());
    }
}
