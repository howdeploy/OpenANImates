//! All gesture distances are in OpenXR tracking space, before virtual movement.
use super::{egui, Input, Mat4, Vec3};

#[derive(Default)]
pub(super) struct Locomotion {
    anchors: [Option<(Vec3, Vec3)>; 2],
    armed: [bool; 2],
    fists: [bool; 2],
}

impl Locomotion {
    pub fn markers(&self, world: Mat4) -> [Option<Vec3>; 2] {
        self.anchors
            .map(|a| a.map(|(p, _)| world.transform_point3(p)))
    }

    pub fn apply(&mut self, head: Mat4, input: &mut Input, enabled: bool) {
        for (i, pad) in input.pads.iter_mut().enumerate() {
            let (Some(j), Some(grip)) = (pad.joints, pad.grip) else {
                self.anchors[i] = None;
                self.armed[i] = false;
                self.fists[i] = false;
                continue;
            };
            let middle = pad.middle;
            // Keep a fist distinct from a two-finger pinch, with release hysteresis.
            let span = j[0].distance(j[11]).clamp(0.06, 0.12);
            let limit = span * if self.fists[i] { 1.24 } else { 1.03 };
            self.fists[i] = [9, 14, 19, 24]
                .into_iter()
                .all(|n| j[n].distance(j[0]) < limit);
            pad.grab = if self.fists[i] { 1. } else { 0. };
            if self.fists[i] {
                pad.press = false;
            }
            if !enabled || !middle || self.fists[i] {
                self.anchors[i] = None;
                self.armed[i] = enabled && !middle && !self.fists[i];
                continue;
            }
            let pinch = (j[4] + j[14]) * 0.5;
            if self.armed[i] {
                self.armed[i] = false;
                // Left grip +X is the palm normal. Accept a palm facing up or towards the face.
                let normal = grip.x_axis.truncate();
                let toward = (head.w_axis.truncate() - pinch).normalize_or_zero();
                let right = (head.x_axis.truncate() * Vec3::new(1., 0., 1.)).normalize_or_zero();
                if i == 1 || normal.y.max(normal.dot(toward)) > 0.35 {
                    self.anchors[i] = Some((pinch, right));
                }
            }
            if let Some((origin, right)) = self.anchors[i] {
                let d = pinch - origin;
                pad.stick = if i == 0 {
                    egui::vec2(d.dot(right), d.dot(Vec3::Y.cross(right))) / 0.12
                } else {
                    egui::vec2(d.dot(right) / 0.10, 0.)
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Pad;
    use super::*;
    fn palm(x: f32, z: f32) -> Pad {
        let mut j = [Vec3::Y * 0.16; 25];
        j[0] = Vec3::ZERO;
        j[11] = Vec3::Y * 0.09;
        j[4] = Vec3::new(x, 0.1, z);
        j[14] = j[4];
        Pad {
            grip: Some(Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            joints: Some(j),
            ..Default::default()
        }
    }
    #[test]
    fn pinch_displacement_and_loss() {
        let mut l = Locomotion::default();
        let mut input = Input {
            pads: [palm(0., -0.3); 2],
            ..Default::default()
        };
        l.apply(Mat4::IDENTITY, &mut input, true);
        for p in &mut input.pads {
            p.middle = true;
        }
        l.apply(Mat4::IDENTITY, &mut input, true);
        assert!(input.pads.iter().all(|p| p.stick == egui::Vec2::ZERO));
        input.pads = [palm(0., -0.42), palm(-0.09, -0.3)];
        for p in &mut input.pads {
            p.middle = true;
        }
        l.apply(Mat4::IDENTITY, &mut input, true);
        assert!(input.pads[0].stick.y > 0.99 && input.pads[1].stick.x < -0.8);
        assert_eq!(input.pads[0].grab, 0.);
        l.apply(Mat4::IDENTITY, &mut Input::default(), true);
        for p in &mut input.pads {
            p.stick = egui::Vec2::ZERO;
        }
        l.apply(Mat4::IDENTITY, &mut input, true);
        assert!(l.anchors.iter().all(Option::is_none));
    }
    #[test]
    fn fist_grabs_without_moving() {
        let mut l = Locomotion::default();
        let mut input = Input {
            pads: [palm(0., 0.); 2],
            ..Default::default()
        };
        l.apply(Mat4::IDENTITY, &mut input, true);
        let p = &mut input.pads[0];
        p.middle = true;
        for i in [9, 14, 19, 24] {
            p.joints.as_mut().unwrap()[i] = Vec3::Y * 0.05;
        }
        l.apply(Mat4::IDENTITY, &mut input, true);
        assert_eq!(input.pads[0].grab, 1.);
        assert!(l.anchors[0].is_none());
    }
}
