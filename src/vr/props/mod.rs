//! Game adapter. Only this module owns the physical world and interprets contact events.
mod catalog;
mod grip;
mod supports;
#[cfg(test)]
mod tests;
mod throws;
mod view;
mod water;
use super::{interior, tableware, Mat4, Object, Quat, Room, Vec3, SIDES};
pub(super) use catalog::Item;
use room_physics::World;
use throws::Motion;

#[derive(Default)]
pub(super) struct Props {
    sim: Box<World<Item>>,
    hands: [Motion; 2],
    armed: [bool; 2],
    pub(super) offset: [Option<Mat4>; 2],
    cooldown: Vec<(Item, f32)>,
    hit: Option<(Item, Vec3, Vec3)>,
    flights: Vec<(Item, f32)>,
    wet: Vec<Item>,
    protest: Option<Vec3>,
}
impl Props {
    pub(in crate::ui::game::vr) fn reset_sample(&mut self, i: usize) {
        self.hands[i] = Motion::default();
    }
    pub(super) fn disarm(&mut self, i: usize) {
        self.armed[i] = false;
        self.offset[i] = None;
        self.reset_sample(i);
    }
    pub(super) fn clear_motion(&mut self) {
        self.hands = Default::default();
        // vr_return_hand disarms on actual ownership loss.
    }
    pub(super) fn matrix(&self, id: Item) -> Option<Mat4> {
        self.sim.matrix(id)
    }
    pub(super) fn take(&mut self, id: Item) {
        self.sim.take(id);
        self.wet.retain(|k| *k != id);
        self.flights.retain(|(k, _)| *k != id);
        self.cooldown.retain(|(k, _)| *k != id);
    }
    pub(super) fn ray(&self, p: Vec3, d: Vec3, max: f32) -> Option<(Item, f32)> {
        self.sim.ray(p, d, max)
    }
    fn empty(&self) -> bool {
        self.sim.keys().next().is_none()
    }
    pub(super) fn location(&self, obj: Object, home: Vec3) -> Vec3 {
        self.matrix(Item::Prop(obj))
            .map_or(home, |m| m.w_axis.truncate())
    }

    fn release(&mut self, id: Item, m: Mat4, v: Vec3, w: Vec3) {
        self.take(id);
        self.sim.insert(id, id.properties().0, m, v, w);
        if v.length_squared() >= 1.0 && self.sim.matrix(id).is_some() {
            self.flights.push((id, 1.8));
        }
    }
    fn boxes(room: &Room) -> Vec<(Vec3, Vec3)> {
        supports::boxes(room)
    }
    fn advance(&mut self, dt: f32, mut sound: impl FnMut(Vec3, f32, f32)) {
        self.flights.retain_mut(|(_, remaining)| {
            *remaining -= dt;
            *remaining > 0.
        });
        self.cooldown.retain_mut(|(_, t)| {
            *t -= dt;
            *t > 0.
        });
        self.sim.advance(dt, |event| {
            let (mat, hz) = event.key.properties();
            if event.impulse / mat.mass < 0.42 {
                return;
            }
            // An intentional launch gets one reaction, on first solid contact.
            if let Some(i) = self.flights.iter().position(|(id, _)| *id == event.key) {
                self.flights.swap_remove(i);
                if event.kinematic_direction.is_some() {
                    self.protest = Some(event.at);
                }
            }
            if !self.cooldown.iter().any(|(id, _)| *id == event.key) {
                sound(event.at, hz, (event.impulse * 0.9).clamp(0.06, 1.));
                self.cooldown.push((event.key, 0.10));
            }
            if let Some(dir) = event.kinematic_direction {
                let d = dir * (event.impulse * 0.085).min(0.11);
                if self
                    .hit
                    .is_none_or(|(_, _, old)| old.length_squared() < d.length_squared())
                {
                    self.hit = Some((event.key, event.at, d));
                }
            }
        });
        let escaped: Vec<_> = self
            .sim
            .keys()
            .filter(|&id| {
                let p = self.sim.matrix(id).unwrap().w_axis.truncate();
                !p.is_finite() || p.y < -0.5 || p.y > 4. || p.x.abs() > 7. || p.z.abs() > 10.2
            })
            .collect();
        for id in escaped {
            self.take(id);
        }
    }
}
impl Room {
    pub(super) fn vr_simulate(&mut self, dt: f32) -> Option<(Item, Vec3, Vec3)> {
        if !self.vr.comfort.prefs.physics || self.vr.items.empty() {
            self.vr.items.hit = None;
            return None;
        }
        self.vr_water_bodies();
        let boxes = Props::boxes(self);
        let physics = &mut self.vr.items;
        physics.sim.sync(boxes, &self.body_space.1);
        physics.advance(dt, |at, hz, level| {
            if let Some(audio) = &self.audio {
                audio.impact(at, hz, level);
            }
        });
        let hit = physics.hit.take();
        if let Some(point) = physics.protest.take() {
            self.emit_interaction(super::reactions::Interaction::ThrownImpact { point });
        }
        hit
    }
}
