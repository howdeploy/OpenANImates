use super::*;
#[derive(Default)]
pub(super) struct Motion {
    last: Option<(Item, Mat4)>,
    recent: [(Vec3, Vec3, f32); 10],
    pub(super) v: Vec3,
    pub(super) w: Vec3,
}
impl Motion {
    pub(super) fn sample(&mut self, item: Item, m: Mat4, dt: f32) {
        let last = self.last.replace((item, m));
        if let Some((id, old)) = last.filter(|_| (0.001..=0.07).contains(&dt)) {
            let delta = m.w_axis.truncate() - old.w_axis.truncate();
            let q = (Quat::from_mat4(&m) * Quat::from_mat4(&old).inverse()).normalize();
            let spin = if q.w < 0. { -q } else { q }.to_scaled_axis();
            let speed = delta / dt;
            let turn = spin / dt;
            // Keep a short time window, not a frame count. A single stationary
            // release sample should not erase a preceding flick.
            if id == item
                && delta.length() < 0.55
                && speed.length() < 21.
                && spin.length() < 1.65
                && turn.length() < 65.
            {
                self.recent.rotate_right(1);
                self.recent[0] = (speed, turn, dt);
                let mut elapsed = 0.;
                let (mut velocity, mut angular) = (Vec3::ZERO, Vec3::ZERO);
                for &(v, w, span) in &self.recent {
                    let duration = span.min(0.055 - elapsed);
                    if duration <= 0. {
                        break;
                    }
                    velocity += v * duration;
                    angular += w * duration;
                    elapsed += duration;
                }
                self.v = (velocity / elapsed).clamp_length_max(16.);
                self.w = (angular / elapsed).clamp_length_max(40.);
                return;
            }
        }
        self.recent = Default::default();
        self.v = Vec3::ZERO;
        self.w = Vec3::ZERO;
    }
}

impl Room {
    pub(in crate::ui::game::vr) fn vr_carried(&self, i: usize) -> Option<(Item, Mat4)> {
        let super::super::ownership::Held::Item(item) = self.vr_held(i)? else {
            return None;
        };
        let grip = self.vr.tracked_item(SIDES[i])?;
        let m = match item {
            Item::Prop(Object::Phone) => self.vr_phone_model()?,
            Item::Prop(Object::Kit(_) | Object::Mug) => {
                grip * Mat4::from_rotation_x(-super::super::PROP_PITCH)
            }
            _ => grip,
        };
        Some((item, m))
    }
    pub(in crate::ui::game::vr) fn vr_throw_input(&mut self, dt: f32) {
        if !self.vr.comfort.prefs.physics {
            return;
        }
        let blocked = self.vr.settings.pose.is_some()
            || self.vr.quick
            || self.wheel.is_some()
            || self.vr_ui_active()
            || self.vr.hand_menu.preview;
        for i in 0..2 {
            let pad = self.vr.input.pads[i];
            // A brief interruption loses velocity history, not ownership.
            if blocked || pad.grip.is_none() {
                self.vr.items.reset_sample(i);
                continue;
            }
            let Some((id, m)) = self.vr_carried(i) else {
                self.vr.items.disarm(i);
                continue;
            };
            let physics = &mut self.vr.items;
            if !physics.armed[i] {
                continue;
            }
            let motion = &mut physics.hands[i];
            // Exclude virtual translation, snap turning and seat changes.
            motion.sample(id, self.vr.world.inverse() * m, dt);
            if pad.holding() {
                continue;
            }
            let centre = id.properties().0.offset;
            let v = self.vr.world.transform_vector3(motion.v);
            let w = self.vr.world.transform_vector3(motion.w);
            let v = (v + w.cross(m.transform_vector3(centre))).clamp_length_max(16.);
            self.vr_return_hand(i);
            if let Item::Prop(Object::Game(j)) = id {
                let at = m.w_axis.truncate();
                if v.length() < 0.65
                    && (at.distance(Self::game_at(j, false)) < 0.24
                        || (at.distance(Self::game_at(j, true)) < 0.24
                            && self.game_box.is_none_or(|k| k == j)))
                {
                    self.vr_release_loose(Object::Game(j), at);
                    continue;
                }
            }
            self.vr
                .items
                .release(id, m, if v.length() < 0.16 { Vec3::ZERO } else { v }, w);
        }
    }
    pub(in crate::ui::game::vr) fn vr_arm_throw(&mut self, i: usize) {
        if !self.vr.comfort.prefs.physics {
            return;
        }
        if let Some((id, m)) = self.vr_carried(i) {
            self.vr.items.take(id);
            self.vr.items.hands[i] = Motion::default();
            self.vr.items.hands[i].sample(id, self.vr.world.inverse() * m, 0.);
            self.vr.items.armed[i] = true;
        }
    }
}
