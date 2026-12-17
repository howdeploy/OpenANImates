//! Session lifecycle and conversion from one tracking sample to room coordinates.
use super::{egui, glow, Input, Mat4, Room, Runtime};
use std::sync::Arc;
impl super::super::super::App {
    // All panel input and drawing must precede stereo submission for this sample.
    pub(in crate::ui) fn vr_begin_frame(
        &mut self,
        ctx: &egui::Context,
        gl: Option<&Arc<glow::Context>>,
        dt: f32,
        blocked: bool,
    ) {
        self.game
            .update_vr(ctx, gl, dt, blocked || self.game.displays.choosing());
        self.vr_settings_pass(ctx);
    }
}
impl Room {
    pub(in crate::ui::game) fn vr_near_skinning(&self) -> bool {
        self.vr_active() && !self.pointer.native()
            && self.vr.runtime.borrow().as_ref().is_some_and(|rt| rt.rendering() && rt.near_skin)
    }

    pub(in crate::ui::game) fn update_vr(
        &mut self,
        ctx: &egui::Context,
        gl: Option<&Arc<glow::Context>>,
        dt: f32,
        blocked: bool,
    ) {
        let toggle = ctx.input(|i| i.key_pressed(egui::Key::F9));
        if let Some(err) = self.vr.error.get_mut().take() {
            self.vr_leave();
            self.notice(format!("OpenXR: {err}"));
            return;
        }
        if toggle && self.vr.active() {
            self.vr_leave();
            return;
        }
        if toggle || (!self.vr.attempted && std::env::var("OPENANIMATES_VR").as_deref() == Ok("1"))
        {
            self.tv.end_desktop_mouse();
            self.vr.attempted = true;
            let Some(gl) = gl else {
                return;
            };
            self.vr.comfort.load();
            super::gesture_library::preload();
            self.vr.angry=super::gesture_library::angry();
            match Runtime::new(gl.clone(), self.vr.comfort.prefs.audio, self.vr.comfort.prefs.render_percent) {
                Ok(rt) => {
                    self.senses = Default::default();
                    *self.vr.runtime.get_mut() = Some(rt);
                    self.capture(ctx, false);
                    self.wheel = None;
                }
                Err(e) => {
                    eprintln!("OpenXR: {e}");
                    self.notice(format!("OpenXR: {e}"));
                    return;
                }
            }
        }
        let Some(runtime) = self.vr.runtime.get_mut().as_mut() else {
            return;
        };
        ctx.request_repaint();
        let floor = runtime.floor;
        let (head, input) = match runtime.begin() {
            Ok(Some(pair)) => pair,
            Ok(None) => {
                self.vr_skip_frame();
                self.vr_track_props(dt);
                return;
            }
            Err(e) => {
                self.vr_failed_frame(e.to_string());
                return;
            }
        };

        self.vr_sample(
            head,
            input.filter(|_| !blocked),
            floor,
            ctx.input(|i| i.time),
            dt,
        );
    }

    // The session is torn down on the next update. Room simulation and
    // panel processing still run this frame and must see neutral input.
    fn vr_failed_frame(&mut self, message: String) {
        self.vr_cancel_frame();
        *self.vr.error.get_mut() = Some(message);
    }

    // A runtime may skip presentation for one frame. Drop input edges
    // and previews without dismissing an already placed wheel.
    fn vr_skip_frame(&mut self) {
        self.vr_end_tv_pointer();
        self.vr.bath.reset_samples();
        self.vr.input = Input::default();
        self.vr.voice = Default::default();
        self.vr.locomotion = Default::default();
        self.vr.button_down = false;
        self.vr.pointer = None;
        self.vr.phone_uv = None;
        self.vr.reset_contact();
        self.vr.settings.reset_input();
        self.vr.panels = Default::default();
        self.vr_drag(false);
        self.vr.previous = None;
        if self.vr.hand_menu.preview {
            self.vr.hand_menu = Default::default();
        }
    }

    fn vr_cancel_frame(&mut self) {
        self.vr_skip_frame();
        self.vr.hand_menu = Default::default();
        self.vr.quick = false;
        self.wheel = None;
    }
    fn vr_sample(&mut self, head: Mat4, input: Option<Input>, floor: bool, now: f64, dt: f32) {
        self.vr.comfort.load();
        self.vr.comfort.advance(dt);
        if input.is_some() && self.vr.station.is_none() && self.seat.is_none() {
            // Calibrate against one valid sample, never continuously counteract
            // real leaning or crouching. A seat owns the origin until exit.
            let (current, applied) = match self.vr.origin {
                Some(origin) => (origin.y + head.w_axis.y, self.vr.comfort.applied),
                None if floor => (head.w_axis.y, 0.),
                None => (self.eye.y, self.vr.comfort.applied),
            };
            self.vr.comfort.apply_pending_height(current, applied);
        }
        let mut sample = input.unwrap_or_default();
        let moving = input.is_some()
            && self.vr.settings.pose.is_none()
            && self.motion.is_none()
            && !self.interactions.running()
            && self.wheel.is_none()
            && !self.vr.quick
            && !self.vr.hand_menu.preview
            && !sample.menu;
        self.vr.locomotion.apply(head, &mut sample, moving);
        if input.is_some() {
            self.vr.voice.update(&mut sample, dt);
        } else {
            self.vr.voice = Default::default();
        }
        let mut stick = sample.pads[1].stick;
        let choice = if self.wheel.is_some() || self.vr.quick {
            self.vr.menu_stick.update(sample)
        } else {
            self.vr.menu_stick = Default::default();
            None
        };
        if let Some((dir, _)) = choice {
            stick = dir;
        }
        self.vr.pointer = None;
        self.vr.phone_uv = None;
        if self.wheel.is_some()
            || self.vr.quick
            || self.vr.hand_menu.preview
            || self.vr.settings.pose.is_some()
            || self.vr_ui_active()
        {
            sample.pads[1].stick = egui::Vec2::ZERO;
        }
        self.vr_apply_pose(head, floor, sample, dt);
        if input.is_none() {
            self.vr_cancel_frame();
            return;
        }
        self.vr_drag(moving);
        if self.vr.settings.pose.is_some() || self.vr_ui_active() {
            self.vr.input.pads[1].stick = stick;
        }
        self.vr_dispatch(now, dt, moving, stick, choice);
    }

    fn vr_apply_pose(&mut self, head: Mat4, floor: bool, sample: Input, dt: f32) {
        let (pos, rot) = self.vr.track(
            head,
            self.eye,
            self.yaw,
            floor && self.seat.is_none(),
            Some(sample),
        );
        for (i, pad) in sample.pads.iter().enumerate() {
            let target = pad.curls();
            let previous = self.vr.curls[i];
            self.vr.curls[i] = previous.lerp(target, 1. - (-32. * dt).exp());
        }
        self.eye = pos;
        self.vr.raw_grip = self
            .vr
            .input
            .pads
            .map(|p| p.grip.map(|m| m.w_axis.truncate()));
        self.vr.constrain(&self.body_space, self.eye);
        self.vr_track_props(dt);
        let (yaw, pitch, _) = rot.to_euler(glam::EulerRot::YXZ);
        self.yaw = yaw;
        self.pitch = pitch;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_begin_clears_live_input_before_session_teardown() {
        let mut r = Room::default();

        r.vr.previous = Some(Input::default());
        r.vr.input.pads[0].grab = 1.;
        r.vr.input.pads[0].grip = Some(Mat4::IDENTITY);
        r.vr.raw_grip[0] = Some(glam::Vec3::ZERO);
        r.vr.contact_pause = 1.;
        let mut model = super::super::Model::default();
        model
            .anchors
            .push((crate::Target::LeftHand, glam::Vec3::ZERO));

        r.vr_wrists(&model, Mat4::IDENTITY);
        assert!(r.take_wrist(0));
        r.vr_failed_frame("frame lost".into());
        assert_eq!(r.vr.error.borrow().as_deref(), Some("frame lost"));
        assert!(r.vr.previous.is_none() && r.vr.raw_grip[0].is_none());
        assert!(r.vr.input.pads[0].grip.is_none() && !r.vr.input.pads[0].holding());
        assert!(!r.vr_pauses_autonomy() && !r.vr.companion.owns(0));
    }
    #[test]
    fn skipped_render_preserves_placed_menu_but_not_input_edges() {
        let mut r = Room::default();
        r.vr.quick = true;
        r.vr.previous = Some(Input::default());
        r.vr.hand_menu.anchor = Some(Mat4::IDENTITY);
        r.vr_skip_frame();
        assert!(r.vr.quick && r.vr.previous.is_none());
        assert_eq!(r.vr.hand_menu.anchor, Some(Mat4::IDENTITY));
    }
    #[test]
    fn loss_cancels_ui_and_requires_neutral_frame() {
        let mut r = Room::default();
        r.vr.quick = true;
        r.vr.previous = Some(Input::default());
        r.vr.button_down = true;
        r.vr.hand_menu.preview = true;
        r.vr_cancel_frame();
        assert!(
            !r.vr.quick && !r.vr.hand_menu.preview && !r.vr.button_down && r.vr.previous.is_none()
        );
        r.vr.input.menu = true;
        r.vr_dispatch(1., 0.01, false, egui::Vec2::ZERO, None);
        assert!(!r.vr.quick);
    }
}
