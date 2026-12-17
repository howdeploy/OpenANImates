//! VR-only water input. Desktop owns filling, draining and the floating toys.
use super::super::{furniture::BATH, home};
use super::{props::Item, Room, Vec3, SIDES};
use glam::Vec3Swizzles;

#[derive(Default)]
pub(super) struct BathInput {
    pub held: [Option<usize>; 2],
    pub squeeze: [f32; 2],
    previous: [[Option<Vec3>; 6]; 2],
    cooldown: [f32; 2],
}
impl BathInput {
    pub fn reset_samples(&mut self) {
        self.previous = Default::default();
        self.cooldown = [0.; 2];
    }
}
pub(super) fn inside(p: Vec3, h: f32) -> bool {
    let d = (p - BATH).abs();
    let a = ((h - 0.12) / 0.051).clamp(0., 1.);
    let b = ((h - 0.171) / 0.054).clamp(0., 1.);
    let c = ((h - 0.225) / 0.205).clamp(0., 1.);
    let x = d.x / (0.231 + 0.054 * a + 0.022 * b + 0.033 * c);
    let z = d.z / (0.661 + 0.083 * a + 0.042 * b + 0.068 * c);
    x * x * x + z * z * z <= 1.
}
impl Room {
    pub(in crate::ui::game) fn vr_carries_duck(&self, j: usize) -> bool {
        self.vr.bath.held.contains(&Some(j))
    }
    pub(super) fn vr_take_duck(&mut self, hand: usize, at: Vec3, limit: f32) -> bool {
        let choice = (0..2)
            .filter_map(|j| {
                let pose = self
                    .vr
                    .items
                    .matrix(Item::Duck(j))
                    .or_else(|| self.vr_floating_duck(j))?;
                let p = pose.transform_point3(Vec3::Y * if j == 0 { 0.046 } else { 0.033 });
                let d = p.distance(at);
                (home::zone(at) == home::zone(p)
                    && d < limit.min(0.137)
                    && !self.vr_carries_duck(j))
                .then_some((j, pose, d))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((j, pose, _)) = choice else {
            return false;
        };
        let item = Item::Duck(j);
        self.vr_bind_item(hand, item, Some(pose));
        if self.vr.items.matrix(item).is_none() {
            self.bath_splash(pose.w_axis.truncate(), 0.32, "BathLift");
        }
        self.vr.items.take(item);
        self.vr.bath.held[hand] = Some(j);
        self.water.vr_detached[j] = true;
        true
    }
    pub(super) fn vr_water_hands(&mut self, dt: f32) {
        let h = self.water.height();
        for j in 0..2 {
            self.vr.bath.squeeze[j] = (self.vr.bath.squeeze[j] - dt).max(0.);
            if !self.water.ducks && self.vr.bath.held[j].is_some() {
                self.vr_return_hand(j);
            }
            self.water.vr_detached[j] =
                self.vr_carries_duck(j) || self.vr_duck_position(j).is_some();
        }
        if h < 0.124 || !(0.001..=0.075).contains(&dt) {
            self.vr.bath.reset_samples();
            return;
        }
        for i in 0..2 {
            let pad = self.vr.input.pads[i];
            let mut points = [None; 6];
            points[0] = self.vr.prop(SIDES[i]).map(|m| m.w_axis.truncate());
            if !points[0].is_some_and(|p| p.distance_squared(BATH) < 1.55) {
                self.vr.bath.previous[i] = [None; 6];
                continue;
            }
            if let Some(joints) = pad.joints {
                for (n, j) in [4, 9, 14, 19, 24].into_iter().enumerate() {
                    points[n + 1] = Some(joints[j]);
                }
            } else {
                points[1] = self.vr.fingertip(i);
            }
            let state = &mut self.vr.bath;
            state.cooldown[i] = (state.cooldown[i] - dt).max(0.);
            let prev = std::mem::replace(&mut state.previous[i], points);
            if state.cooldown[i] > 0. {
                continue;
            }
            let hit = points
                .into_iter()
                .zip(prev)
                .filter_map(|(now, old)| {
                    let (p, q) = (now?, old?);
                    let v = (p - q) / dt;
                    if !inside(p, h)
                        || p.y < 0.10
                        || p.y.min(q.y) > h + 0.014
                        || v.length() > 10.
                        || v.length() < 0.085
                    {
                        return None;
                    }
                    let crossing = (p.y - h) * (q.y - h) <= 0.;
                    let strength = (v.xz().length() * 0.32 + v.y.abs() * 0.45)
                        * (1. - (p.y - h).abs().min(0.30) * 2.);
                    Some((p, v, strength + if crossing { 0.22 } else { 0. }))
                })
                .max_by(|a, b| a.2.total_cmp(&b.2));
            if let Some((p, v, power)) = hit {
                state.cooldown[i] = 0.105;
                self.water.push_water(p, v);
                let strength = power.clamp(0.075, 0.95);
                if power > 0.62 && v.y < -0.75 {
                    self.bath_splash(p, strength, "BathPlop");
                } else {
                    self.water.ripple(p, strength);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;
    fn filled() -> Room {
        let mut r = Room::default();
        r.show_ducks(true);
        for _ in 0..200 {
            r.water_tick(1. / 90.);
        }
        assert!(r.water.height() > 0.42);
        r
    }
    #[test]
    fn both_menu_ducks_can_be_removed_and_returned_independently() {
        let mut r = filled();
        for j in 0..2 {
            let at = r.vr_duck_rest(j).w_axis.truncate() + Vec3::Y * 0.04;
            r.vr.input.pads[j].grip = Some(Mat4::from_translation(at));
            r.vr.input.pads[j].grab = 1.;
            r.vr_grab(j);
            assert_eq!(r.vr.bath.held[j], Some(j));
        }
        r.vr.input.pads[0].grab = 0.;
        r.vr_throw_input(0.01);
        r.vr_simulate(0.01);
        assert!(r.vr_duck_position(0).is_none());
        assert!(r.water.airborne());
        assert!(r.vr_carries_duck(1));
        r.vr_return_hand(1);
        assert!(!r.water.vr_detached[1]);
    }
    #[test]
    fn entering_and_sweeping_creates_wakes_but_stationary_hands_do_not() {
        let mut r = filled();
        r.water.ripples = Default::default();
        let p = BATH + Vec3::Y * (r.water.height() - BATH.y);
        for y in [0.065, 0.015, -0.025] {
            r.vr.input.pads[0].grip = Some(Mat4::from_translation(p + Vec3::Y * y));
            r.vr_water_hands(1. / 60.);
        }
        assert!(r.water.ripples[0][3] > 0.);
        r.water.ripples = Default::default();
        for _ in 0..20 {
            r.vr_water_hands(1. / 60.);
        }
        assert_eq!(r.water.ripples[0][3], 0.);
        r.vr.input.pads[0].grip.as_mut().unwrap().w_axis.x += 0.018;
        r.vr_water_hands(1. / 60.);
        assert!(r.water.ripples[0][3] > 0.);
    }
}
