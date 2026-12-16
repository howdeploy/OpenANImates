//! Normalized controller and optical samples. The two thresholds prevent
//! noise between activation and release from toggling a held object.
use super::{egui, hands, vec3, Mat4, Vec3};
const PRESS: f32 = 0.60;
const RELEASE: f32 = 0.35;
const MOVE: f32 = 0.55;

#[derive(Default, Copy, Clone)]
pub(super) struct Pad {
    pub(super) joints: Option<hands::Joints>,
    pub(super) grip: Option<Mat4>,
    pub(super) aim: Option<Mat4>,
    pub(super) stick: egui::Vec2,
    pub(super) grab: f32,
    pub(super) middle: bool,
    pub(super) trigger: f32,
    pub(super) index_touch: bool,
    pub(super) thumb_touch: bool,
    pub(super) press: bool,
}

impl Pad {
    pub(super) fn curls(self) -> Vec3 {
        let rest = if self.index_touch { 0.24 } else { 0. };
        vec3(
            rest + (1. - rest) * self.trigger,
            self.grab,
            if self.thumb_touch {
                0.87
            } else {
                0.10 * self.grab
            },
        )
        .clamp(Vec3::ZERO, Vec3::ONE)
    }
}

#[derive(Default, Copy, Clone)]
pub(super) struct Input {
    pub(super) sample_ns: i64,
    pub(super) pads: [Pad; 2],
    pub(super) menu: bool,
    pub(super) cancel: bool,
    pub(super) talk: Option<bool>,
    pub(super) settings: bool,
    pub(super) accept: bool,
}

impl Pad {
    pub(super) fn squeezing(&self) -> bool {
        self.grab > PRESS
    }
    pub(super) fn holding(&self) -> bool {
        self.grab > RELEASE
    }
    pub(super) fn grab_started(&self, previous: &Self) -> bool {
        self.grip.is_some() && self.squeezing() && !previous.squeezing()
    }
    pub(super) fn moving(&self) -> bool {
        self.stick.length() > MOVE
    }
    pub(super) fn source_changed(&self, previous: &Self) -> bool {
        (previous.grip.is_none() && self.grip.is_some())
            || previous.joints.is_some() != self.joints.is_some()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grip_hysteresis_and_missing_pose() {
        let mut old = Pad {
            grip: Some(Mat4::IDENTITY),
            ..Default::default()
        };
        for (grab, starts, holds) in [
            (0.60, false, true),
            (0.61, true, true),
            (0.5, false, true),
            (0.35, false, false),
        ] {
            let p = Pad { grab, ..old };
            assert_eq!(p.grab_started(&old), starts);
            assert_eq!(p.holding(), holds);
            old = p;
        }
        assert!(!Pad {
            grab: 1.,
            ..Default::default()
        }
        .grab_started(&old));
    }
}
