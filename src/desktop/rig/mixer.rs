//! Compose local rotations on the live pose before IK. Translation belongs to the support or gait.
use super::{Mat4, Rig, Trs};
use crate::ui::dance::Motion;

#[derive(Clone, Copy)]
pub(super) enum Mask {
    Full,
    Upper,
    SupportedUpper,
}
impl Mask {
    fn weight(self, name: &str) -> f32 {
        if name.starts_with('@') {
            return 0.;
        }
        if matches!(self, Self::Full) {
            return 1.;
        }
        if name == "hips" || name.contains("Leg") || name.contains("Foot") || name.contains("Toes")
        {
            return 0.;
        }
        // Keep a reclined back supported while letting the shoulders and hands finish the gesture.
        match (self, name) {
            (Self::SupportedUpper, "spine") => 0.18,
            (Self::SupportedUpper, "chest") => 0.55,
            (Self::SupportedUpper, "upperChest") => 0.8,
            (Self::SupportedUpper, "neck" | "head") => 0.45,
            _ => 1.,
        }
    }
}

impl Rig {
    pub(super) fn mix_motion(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        clip: &Motion,
        time: f32,
        w: f32,
        mask: Mask,
    ) {
        for (name, delta) in clip.bone_rotations(time) {
            let w = mask.weight(name) * w.clamp(0., 1.);
            if !(w > 0.) {
                continue;
            }
            let Some(i) = self.motion_node(name) else {
                continue;
            };
            let basis = self.rest_rotations[i];
            let goal = (self.rest[i].r * basis.inverse() * delta * basis).normalize();
            local[i].r = local[i].r.slerp(goal, w).normalize();
        }
        self.world_into(local, world);
    }
}

#[test]
fn masked_overlay_preserves_support_and_fingers() {
    for name in [
        "hips",
        "leftUpperLeg",
        "rightLowerLeg",
        "leftFoot",
        "rightToes",
    ] {
        assert_eq!(Mask::SupportedUpper.weight(name), 0.);
        assert_eq!(Mask::Upper.weight(name), 0.);
        assert_eq!(Mask::Full.weight(name), 1.);
    }
    assert_eq!(Mask::SupportedUpper.weight("leftIndexDistal"), 1.);
    assert!(Mask::SupportedUpper.weight("spine") < Mask::SupportedUpper.weight("chest"));
}
