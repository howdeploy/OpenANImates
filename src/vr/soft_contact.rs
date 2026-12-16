//! One damped response per region, driven once per room tick.
//! Inputs are tracked in metres. Only the rig adapter deforms geometry.
use super::{Mat4, Model, Room, Vec3};

#[derive(Default, Copy, Clone)]
struct Spring {
    offset: Vec3,
    speed: Vec3,
}
impl Spring {
    fn advance(&mut self, goal: Vec3, dt: f32, damping: f32) {
        let dt = dt.clamp(0., 0.05);
        let steps = (dt * 180.).ceil().max(1.) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.speed += ((goal - self.offset) * 740. - self.speed * damping) * h;
            self.offset = (self.offset + self.speed * h).clamp_length_max(0.029);
        }
        if goal == Vec3::ZERO
            && self.offset.length_squared() < 1e-10
            && self.speed.length_squared() < 1e-7
        {
            *self = Self::default();
        }
    }
}
#[derive(Default)]
pub(super) struct Motion {
    parts: [Spring; 4],
    previous: [Option<Vec3>; 2],
}
impl Motion {
    fn step(
        &mut self,
        centers: [Option<Vec3>; 4],
        hands: [Option<(Vec3, Vec3, Vec3)>; 2],
        dt: f32,
    ) {
        let mut moving = [false; 2];
        let mut goals = [Vec3::ZERO; 4];
        for (i, sample) in hands.into_iter().enumerate() {
            let prev = self.previous[i].take();
            let Some((point, hand, compression)) = sample else {
                continue;
            };
            if !point.is_finite() || !hand.is_finite() || !compression.is_finite() {
                continue;
            }
            self.previous[i] = Some(hand);
            let velocity = ((hand - prev.unwrap_or(hand)) / dt.max(0.004)).clamp_length_max(1.5);
            for (j, center) in centers.iter().enumerate() {
                let Some(center) = center else { continue };
                let radius = if j < 2 { 0.148 } else { 0.165 };
                let proximity =
                    (1. - point.distance_squared(*center) / (radius * radius)).clamp(0., 1.);
                let force = compression.clamp_length_max(0.075) * 0.25 + velocity * 0.019;
                goals[j] += force * proximity;
                if j < 2 && proximity > 0. && velocity.length_squared() > 0.0025 {
                    moving[j] = true;
                }
            }
        }
        for (j, spring) in self.parts.iter_mut().enumerate() {
            if centers[j].is_none() {
                *spring = Spring::default();
                continue;
            }
            // Near-critical damping while stationary prevents the moving
            // surface feeding pressure back into a held palm. Free rebound
            // and moving contacts retain their original damping.
            let resting = j < 2 && !moving[j] && goals[j].length_squared() > 1e-8;
            spring.advance(
                goals[j].clamp_length_max(0.021),
                dt,
                if resting { 54. } else { 16. },
            );
        }
    }
}
impl Room {
    pub(in crate::ui) fn vr_soft_offsets(&self) -> [Vec3; 4] {
        self.vr.soft.parts.map(|s| s.offset)
    }
    pub(super) fn vr_soft_tick(&mut self, m: &Model, transform: Mat4, dt: f32) {
        if m.metre <= 0.
            || !dt.is_finite()
            || !transform.is_finite()
            || transform.determinant().abs() < 1e-10
        {
            self.vr.soft = Motion::default();
            return;
        }
        let inverse = transform.inverse();
        let centers = m.vr_soft_centers.map(|p| p.map(|p| p / m.metre));
        let blocked = self.vr_contact_blocked();
        let hands = std::array::from_fn(|i| {
            if blocked || self.vr_prop_busy(i) || self.vr.companion.owns(i) {
                return None;
            }
            let raw = self.vr.raw_grip[i]?;
            let palm = self.vr.input.pads[i].grip?.w_axis.truncate();
            let pull = self.vr_pulls()[i];
            let anchored = pull.and_then(|p| Some(m.vr_bones[p.bone]?.transform_point3(p.local)));
            let point = if self.vr.body.held(i) {
                anchored?
            } else {
                inverse.transform_point3(self.vr.skin_contact(i, &self.body_space)?)
            };
            let delta = self.vr.body.tension(i).unwrap_or(raw - palm);
            Some((
                point / m.metre,
                inverse.transform_point3(raw) / m.metre,
                inverse.transform_vector3(delta) / m.metre,
            ))
        });
        self.vr.soft.step(centers, hands, dt);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_press_settles_and_rebounds_without_driving_other_side() {
        for hz in [45, 72, 90, 120] {
            let mut m = Motion::default();
            let centers = [Some(Vec3::ZERO), Some(Vec3::X * 0.17), None, None];
            let hand = Some((Vec3::ZERO, Vec3::Z, Vec3::NEG_Z * 0.07));
            for _ in 0..hz {
                m.step(centers, [hand, None], 1. / hz as f32);
            }
            assert!((m.parts[0].offset.z + 0.0175).abs() < 0.0001);
            assert_eq!(m.parts[1].offset, Vec3::ZERO);
            let mut rebound = false;
            for _ in 0..hz {
                m.step(centers, [None, None], 1. / hz as f32);
                rebound |= m.parts[0].offset.z > 0.002;
            }
            assert!(rebound && m.parts[0].offset.length() < 0.0001);
        }
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_soft_contact() {
    use crate::ui::rig::{Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    for i in 0..4 {
        let mut r = Room::default();
        let mut start = None;
        let mut peak = 0f32;
        for n in 0..46 {
            rig.room_pose = Some(RoomMotion {
                vr_contact_enabled: true,
                vr_pulls: r.vr_pulls(),
                vr_soft: r.vr_soft_offsets(),
                ..Default::default()
            });
            let m = rig.frame(None, &state, None);
            let t = r.avatar_transform(&m, 0.);
            r.vr_body_shape(&m, t);
            let center = *start.get_or_insert(t.transform_point3(m.vr_soft_centers[i].unwrap()));
            let normal = t
                .transform_vector3(if i < 2 { Vec3::Z } else { Vec3::NEG_Z })
                .normalize();
            let at = center + normal * (0.29 - 0.34 * (n as f32 / 34.).min(1.));
            r.eye = center + normal * 0.68;
            r.vr.raw_grip[0] = Some(at);
            r.vr.input.pads[0].grip = Some(Mat4::look_at_rh(at, at - normal, Vec3::Y).inverse());
            r.vr.constrain(&r.body_space, r.eye);
            r.vr_body_tick(1. / 90.);
            r.vr_soft_tick(&m, t, 1. / 90.);
            peak = peak.max(r.vr_soft_offsets()[i].length());
        }
        eprintln!("region {i} controller peak {peak:.5} m");
        assert!((0.003..=0.0291).contains(&peak));
    }
}
