//! Phone and remote panel interaction. Switches reuse the same finger samples.
use super::{egui, vec3, Room, Vec3};
impl Room {
    // Sample the distal pad as well as the tip. Require an extended finger
    // so a curled finger resting on the back of a device cannot tap its face.
    pub(super) fn vr_pads(&self, i: usize) -> impl Iterator<Item = Vec3> {
        let pad = self.vr.input.pads[i];
        let mut points = [None; 8];
        if !pad.holding() && !pad.middle && !self.vr_occupied(i) {
            if let Some(j) = pad.joints {
                for (n, end) in [9, 14, 19, 24].into_iter().enumerate() {
                    let length = j[end].distance(j[end - 3]);
                    if length > 0.036 && j[end].distance(j[0]) > j[end - 2].distance(j[0]) {
                        points[n * 2] = Some(j[end]);
                        points[n * 2 + 1] = Some(j[end].lerp(j[end - 1], 0.47));
                    }
                }
            } else {
                points[0] = self.vr.fingertip(i);
            }
        }
        points.into_iter().flatten()
    }

    fn vr_panel_touch(
        &self,
        i: usize,
        m: super::Mat4,
        dims: egui::Vec2,
        down: &mut bool,
        old: super::Input,
    ) -> Option<(Vec3, bool)> {
        let local = m.inverse();
        let inside = |p: &Vec3| p.x.abs() <= dims.x * 0.5 && p.y.abs() <= dims.y * 0.5;
        let pad = self.vr.input.pads[i];
        let tip = self
            .vr_pads(i)
            .map(|p| local.transform_point3(p))
            .filter(inside)
            .filter(|p| p.z >= -0.010 && p.z < if *down { 0.019 } else { 0.011 })
            .min_by(|a, b| a.z.abs().total_cmp(&b.z.abs()));
        let pressed = tip.is_some() && !*down;
        *down = tip.is_some();
        if let Some(p) = tip {
            return Some((p, pressed));
        }
        if self.vr_occupied(i) || pad.middle || pad.holding() {
            return None;
        }
        let p = super::intersect(pad.aim?, m).filter(inside)?;
        Some((p, pad.press && !old.pads[i].press))
    }

    pub(super) fn vr_remote_input(&mut self, old: super::Input) -> bool {
        if !self.remote.held {
            self.vr.remote_down = false;
            return false;
        }
        let i = usize::from(self.remote.hand == super::HandSide::Left);
        let Some(remote) = self.vr.tracked_item(self.remote.hand) else {
            self.vr.remote_down = false;
            return false;
        };
        let plane = remote
            * super::Mat4::from_translation(Vec3::Y * 0.015)
            * super::Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        let mut down = self.vr.remote_down;
        let hit = self.vr_panel_touch(i, plane, egui::vec2(0.070, 0.12), &mut down, old);
        self.vr.remote_down = down;
        let Some((point, tap)) = hit else {
            return false;
        };
        self.vr.pointer = Some(plane.transform_point3(vec3(point.x, point.y, 0.)));
        if tap && self.remote.touch_button(vec3(point.x, 0.015, -point.y)) {
            self.sound("RemoteButton", self.eye);
            self.vr.pulse(i);
        }
        true
    }
    pub(super) fn phone_mount(&self, grip: super::Mat4) -> super::Mat4 {
        let i = usize::from(self.phone.hand == super::HandSide::Right);
        if self.vr.input.pads[i].joints.is_some() {
            return grip;
        }
        let pitch = self.vr.comfort.prefs.phone_pitch();
        grip * super::Mat4::from_rotation_x(pitch - super::PROP_PITCH)
    }

    pub(super) fn vr_phone_model(&self) -> Option<super::Mat4> {
        let m = self.phone_mount(self.vr.displayed(self.phone.hand)?);
        Some(if self.vr_phone_app() {
            m * super::Mat4::from_rotation_y(self.phone.hand.sign() * std::f32::consts::FRAC_PI_2)
        } else {
            m
        })
    }

    pub(super) fn vr_phone_app(&self) -> bool {
        self.displays
            .os
            .on(super::super::openani_os::Display::Phone)
    }

    pub(super) fn vr_phone_panel(&self) -> Option<super::Mat4> {
        let mut m = self.phone_mount(self.vr.tracked_item(self.phone.hand)?)
            * super::Mat4::from_translation(Vec3::Y * 0.006)
            * super::Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        if self.vr_phone_app() {
            m *= super::Mat4::from_translation(Vec3::Z * 0.0005);
        }
        Some(m)
    }

    pub(super) fn vr_phone_input(&mut self, old: super::Input) -> bool {
        if !self.phone.held {
            self.vr.phone_down = false;
            return false;
        }
        let i = usize::from(self.phone.hand == super::HandSide::Left);
        let Some(m) = self.vr_phone_panel() else {
            self.vr.phone_down = false;
            return false;
        };
        let dims = super::handset::screen_size(self.vr_phone_app()) * super::handset::SCALE;
        let mut down = self.vr.phone_down;
        let hit = self.vr_panel_touch(i, m, dims, &mut down, old);
        self.vr.phone_down = down;
        let Some((hit, tap)) = hit else {
            return false;
        };
        self.vr.pointer = Some(m.transform_point3(hit));
        let uv = egui::pos2(0.5 + hit.x / dims.x, 0.5 - hit.y / dims.y);
        self.vr.phone_uv = Some(uv);
        if tap {
            if self.vr_phone_app() {
                self.vr_phone_tap(uv);
            } else {
                self.vr_phone_launch(uv);
            }
            self.sound("PhoneTap", self.eye);
            self.vr.pulse(i);
        }
        true
    }
}
