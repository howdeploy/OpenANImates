//! Mixamo overlays before contact IK. Navigation retains ownership of the root.
use super::{hands, mixer::Mask, Mat4, Rig, RoomMotion, Trs};
use crate::ui::dance::Motion;
impl RoomMotion {
    // A mouse stroke is additive, including the pointer's release interpolation.
    // Limb targets and authored interactions continue to own their normal IK.
    pub(super) fn desktop_supported_touch(self, target: Option<crate::Target>) -> bool {
        #[cfg(feature = "vr")]
        if self.vr_contact_enabled {
            return false;
        }
        matches!(target, None | Some(crate::Target::Head))
            && (self.room_lounge.is_some()
                || self.relax.is_some_and(|s| !s.bath && (s.bed || self.room_rest_clip.is_some()))
                || self.room_meditation.is_some())
            && self.chess_reach.is_none()
            && self.serving.is_none()
            && self.fixture.is_none()
            && self.carry.is_none()
    }
}
impl Rig {
    // The animation planner owns clip selection in both modes. Keep locomotion
    // and seated clips separate so the latter can use the authored leg pose.
    pub(super) fn room_standing_layers(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        pose: RoomMotion,
    ) {
        if let Some((clip, time, w)) = pose.room_standing {
            let idle = w * (1. - pose.room_look.map_or(0., |s| s.2));
            if idle > 0.001 {
                self.room_standing_pose(local, world, clip, time, idle);
            }
        }
        if let Some((clip, time, w)) = pose.room_look {
            self.room_standing_pose(local, world, clip, time, w);
        }
    }

    pub(super) fn room_activity_layers(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        pose: RoomMotion,
    ) {
        if let Some((clip, time, w)) = pose.room_meditation {
            self.room_floor_pose(local, world, clip, time, w);
        }
        if let (Some((clip, w, target, attention)), Some(support)) = (pose.room_lounge, pose.relax)
        {
            self.room_lounge_pose(local, world, clip, w, support.rotation(), target, attention);
        } else if let Some((clip, time, w)) = pose.room_rest_clip {
            self.mix_motion(local, world, clip, time, w, Mask::Full);
            if let Some((target, strength)) = pose.room_beside_gaze {
                self.room_support_gaze(local, world, target, strength, 0.42);
            }
        }
        if let Some((clip, time, w)) = pose.room_gesture {
            let mask = if pose.relax.is_some() {
                Mask::SupportedUpper
            } else {
                Mask::Upper
            };
            self.mix_motion(local, world, clip, time, w, mask);
        }
    }

    fn room_floor_pose(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        clip: &Motion,
        time: f32,
        w: f32,
    ) {
        let Some(&hips) = self.bones.get("hips") else {
            return;
        };
        self.mix_motion(local, world, clip, time, w, Mask::Full);
        let height = self.room_dimensions()[0];
        let seated = self.ground_y + height * 0.135;
        let mut drop = (world[hips].w_axis.y - seated).max(0.) * w;
        for side in 0..2 {
            if let Some((chain, _)) = self.foot_chain(side) {
                for i in [chain[1], chain[2]] {
                    drop = drop.min((world[i].w_axis.y - self.ground_y - 0.065 * height).max(0.));
                }
            }
        }
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        local[hips].t -= parent.inverse().transform_vector3(glam::Vec3::Y * drop);
        self.world_into(local, world);
    }
    fn room_standing_pose(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        clip: &Motion,
        time: f32,
        w: f32,
    ) {
        use glam::Vec3;
        let Some(&hips) = self.bones.get("hips") else {
            return;
        };
        let feet = [0, 1].map(|i| {
            self.foot_chain(i)
                .map(|(chain, _)| (chain, world[chain[2]]))
        });
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        let shift =
            clip.hip_offset(time).clamp_length_max(0.16) * self.room_dimensions()[0] * 0.75 * w;
        local[hips].t += parent.inverse().transform_vector3(shift);
        self.mix_motion(local, world, clip, time, w, Mask::Full);
        for (chain, foot) in feet.into_iter().flatten() {
            self.solve_end_pole(local, world, chain, foot.w_axis.truncate(), Vec3::Z, w);
            let id = chain[2];
            hands::world_delta(
                self,
                local,
                world,
                id,
                hands::rotation(foot) * hands::rotation(world[id]).inverse(),
            );
            self.update_branch(local, world, id);
        }
    }
}

impl Rig {
    fn room_lounge_pose(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        clip: &Motion,
        w: f32,
        support: glam::Quat,
        target: glam::Vec3,
        attention: f32,
    ) {
        let Some(&hips) = self.bones.get("hips") else {
            return;
        };
        let base = local[hips].r;
        self.mix_motion(local, world, clip, 0., w, Mask::Full);
        // The imported clip is already horizontal. Remove the mattress
        // transform from its root before blending with the room's lie-down.
        let basis = self.rest_rotations[hips];
        if let Some((_, delta)) = clip.bone_rotations(0.).find(|(n, _)| *n == "hips") {
            let goal = self.rest[hips].r * basis.inverse() * support.inverse() * delta * basis;
            local[hips].r = base.slerp(goal.normalize(), w).normalize();
            self.world_into(local, world);
        }
        self.room_support_gaze(local, world, target, w * attention, 0.75);
    }
    fn room_support_gaze(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        target: glam::Vec3,
        attention: f32,
        limit: f32,
    ) {
        use glam::{Quat, Vec3};
        let (Some(&hips), Some(&head)) = (self.bones.get("hips"), self.bones.get("head")) else {
            return;
        };
        if attention <= 0. {
            return;
        }
        let at = world[head].w_axis.truncate() - world[hips].w_axis.truncate();
        let Some(direction) = (target - at).try_normalize() else {
            return;
        };
        let forward = hands::rotation(world[head]) * self.rest_rotations[head].inverse() * Vec3::Z;
        let delta = Quat::from_rotation_arc(forward.normalize(), direction)
            .to_scaled_axis()
            .clamp_length_max(limit);
        hands::world_delta(
            self,
            local,
            world,
            head,
            Quat::from_scaled_axis(delta * attention),
        );
        self.update_branch(local, world, head);
    }
}
