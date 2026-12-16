//! Adapters from desktop and VR input to room events.
mod events;
#[cfg(all(windows,feature="vr"))]
pub(super) mod gestures;
use super::{Mat4, Model, Room, Vec3};
pub(super) use events::{Action, Observation, Senses};
use std::time::Instant;
impl Room {
    pub(in crate::ui) fn room_observation(&self) -> Option<(&'static str, &'static str)> {
        self.senses.summary(Instant::now())
    }
    pub(super) fn observe_room(&mut self, _model: &Model, transform: Mat4, _dt: f32) {
        let mut observation = None;
        #[cfg(all(windows, feature = "vr"))]
        if self.vr_active() {
            observation = self.vr_response(_model, transform, _dt);
        }
        if observation.is_none() {
            use crate::Target::*;
            observation = self.scene_contact().map(|(t, p)| {
                Observation::new(
                    Action::Touch,
                    match t {
                        Head => "head",
                        LeftHand => "left hand",
                        RightHand => "right hand",
                        LeftFoot => "left foot",
                        RightFoot => "right foot",
                        Hem(_) | Stocking { .. } => "clothing",
                        _ => "torso",
                    },
                    transform.transform_point3(p),
                )
            });
        }
        if observation.is_none() && !self.vr_active() {
            let item = if self.phone.held {
                Some(("phone", self.phone_pose().0.w_axis.truncate()))
            } else if self.remote.held {
                Some(("remote", self.remote_pose().w_axis.truncate()))
            } else if self.drink.held && self.drink.service.is_none() {
                Some(("mug", self.cup()))
            } else {
                None
            };
            observation = item.map(|(label, p)| Observation::new(Action::Carry, label, p));
        }
        self.senses.record(Instant::now(), observation);
    }
}
