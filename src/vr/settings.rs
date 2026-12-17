//! Run the actual application settings in an XR-only egui context.
//! The desktop and VR windows share widgets but have separate event queues.
use super::super::super::{App, WindowMode};
use super::ui::{direction, feedback, key, scroll, Canvas, Navigation};
use super::{egui, pointer::Pointer, Input, Mat4, Room, Vec3};
use egui::{vec2, Event, Key, Vec2};
const SIZE: Vec2 = vec2(920., 680.);
const SCALE: f32 = 0.00082;

#[derive(Default)]
pub(super) struct Settings {
    pub pose: Option<Mat4>,
    last: Option<Mat4>,
    drag: Option<(usize, Vec3)>,
    pointer: Pointer,
    pub(super) pinch: f32,
    virtual_hover: bool,
    nav: Navigation,
    pending: Vec<Event>,
    cursor: Option<egui::Pos2>,
    opened: bool,
}

impl Settings {
    pub fn reset_input(&mut self) {
        self.drag = None;
        self.pending = self.pointer.cancel();
        self.pointer = Pointer::default();
        self.pinch = 0.;
        self.virtual_hover = false;
        self.nav = Navigation::default();
        self.cursor = None;
    }
    fn point(&mut self, input: Input, old: Input, pose: Mat4) {
        (self.cursor, self.pending) = self.pointer.sample(
            input,
            old.pads.map(|p| p.press),
            Canvas {
                pose,
                size: SIZE,
                scale: SCALE,
            },
        );
    }
    fn close(&mut self) {
        self.last = self.pose.take();
        self.reset_input();
    }
    pub(super) fn toggle(&mut self, head: Mat4) {
        if self.pose.is_some() {
            self.close();
            return;
        }
        let previous = self.last.filter(|m| {
            let p = head.inverse().transform_point3(m.w_axis.truncate());
            p.z < -0.3 && p.length() < 1.45 && p.x.abs() < -p.z * 0.65 && p.y.abs() < -p.z * 0.65
        });
        self.pose =
            previous.or_else(|| Some(head * Mat4::from_translation(Vec3::new(0., -0.045, -0.77))));
        self.opened = true;
        self.reset_input();
    }
}

impl Room {
    pub(in crate::ui) fn vr_settings_visible(&self) -> bool {
        self.vr.settings.pose.is_some()
    }
    pub(super) fn vr_settings_input(&mut self, current: Input, old: Input, dt: f32) -> bool {
        let head = self.vr.head;
        let s = &mut self.vr.settings;
        let left = current.pads[0];
        let facing = left.grip.is_some_and(|m| {
            m.x_axis
                .truncate()
                .dot((head.w_axis - m.w_axis).truncate().normalize_or_zero())
                > 0.55
        });
        let pinched =
            left.joints.is_some() && left.press && facing && self.wheel.is_none() && !self.vr.quick;
        let before = s.pinch;
        s.pinch = if pinched { before + dt.min(0.06) } else { 0. };
        if (current.settings && !old.settings) || (before < 0.52 && s.pinch >= 0.52) {
            s.toggle(head);
            s.pinch = if pinched { 1. } else { 0. };
            self.wheel = None;
            self.vr.quick = false;
            self.vr.hand_menu = Default::default();
            self.vr_drag(false);
            return true;
        }
        let Some(mut pose) = s.pose else { return false };
        if (current.cancel && !old.cancel) || (current.menu && !old.menu) {
            s.close();
            return true;
        }
        for (i, pad) in current.pads.iter().enumerate() {
            if pad.grab_started(&old.pads[i]) && s.drag.is_none() {
                if let Some(g) = pad.grip {
                    s.drag = Some((i, pose.w_axis.truncate() - g.w_axis.truncate()));
                }
            }
        }
        if let Some((i, offset)) = s.drag {
            if let Some(grip) = current.pads[i].grip.filter(|_| current.pads[i].holding()) {
                let eye = head.w_axis.truncate();
                let d = grip.w_axis.truncate() + offset - eye;
                let at = eye + d.clamp_length(0.39, 1.4);
                if d.length() > 0.05 && d.normalize().dot(head.y_axis.truncate()).abs() < 0.97 {
                    pose = Mat4::look_at_rh(at, eye, head.y_axis.truncate()).inverse()
                        * Mat4::from_rotation_y(std::f32::consts::PI);
                    s.pose = Some(pose);
                }
                s.pending = s.pointer.cancel();
                s.cursor = None;
                return true;
            }
            s.drag = None;
        }
        let mut sample = current;
        if pinched {
            sample.pads[0] = Default::default();
        }
        s.point(sample, old, pose);
        let right = current.pads[1].stick;
        let wheel = scroll(right, dt);
        // Scroll the pointed list, or the main page when aiming off the panel.
        let fallback = wheel.is_some() && s.cursor.is_none();
        if fallback {
            s.pending.push(Event::PointerMoved(egui::pos2(
                SIZE.x * 0.65,
                SIZE.y * 0.55,
            )));
        } else if s.virtual_hover && s.cursor.is_none() {
            s.pending.push(Event::PointerGone);
        }
        s.virtual_hover = fallback;
        let dir = direction(current.pads[0].stick).or_else(|| {
            if wheel.is_some() {
                None
            } else {
                direction(right)
            }
        });
        s.pending.extend(wheel);
        s.nav
            .update(&mut s.pending, dir, current.accept && !old.accept, dt);
        true
    }
}

impl App {
    pub(in crate::ui) fn vr_settings_pass(&mut self, desktop: &egui::Context) {
        if self.window_mode != WindowMode::Game || self.settings {
            return;
        }
        let vr = &mut self.game.vr;
        let s = &mut vr.settings;
        let Some(pose) = s.pose else {
            return;
        };
        let Some(runtime) = vr.runtime.get_mut().as_ref() else {
            return;
        };
        if !runtime.rendering() {
            return;
        }
        let ctx = runtime.ui.clone();
        let cursor = s.cursor;
        let mut events = std::mem::take(&mut s.pending);
        if std::mem::take(&mut s.opened) {
            ctx.data_mut(|d| {
                d.remove::<bool>(egui::Id::new("settings placed"));
                d.remove::<f64>(egui::Id::new("settings opened"));
            });
            ctx.memory_mut(|m| m.reset_areas());
            key(&mut events, Key::Tab);
        }
        desktop.input(|i| {
            events.extend(
                i.events
                    .iter()
                    .filter(|e| matches!(e, Event::Text(_) | Event::Paste(_) | Event::Key { .. }))
                    .cloned(),
            )
        });
        ctx.set_style((*desktop.style()).clone());
        let count = self.ui_rects.len();
        self.settings = true;
        let canvas = Canvas {
            pose,
            size: SIZE,
            scale: SCALE,
        };
        let now = desktop.input(|i| i.time);
        let mut frame = canvas.compose(&ctx, now, events, |ctx| {
            self.settings_ui(ctx);
            feedback(ctx, cursor);
        });
        self.ui_rects.truncate(count);
        if !self.settings {
            self.game.vr.settings.close();
            frame.meshes.clear();
        }
        self.settings = false;
        if let Some(runtime) = self.game.vr.runtime.get_mut().as_mut() {
            runtime.overlay = Some(frame);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn right_stick_scrolls_without_aim_and_left_moves_focus() {
        let mut r = Room::default();
        r.vr.settings.toggle(Mat4::IDENTITY);
        let ctx = egui::Context::default();
        let mut old = Input::default();
        let mut offset = 0.;
        let mut at_bottom = 0.;
        for frame in 0..65 {
            let mut input = Input::default();
            input.pads[1].stick.y = match frame {
                0 => 0.,
                1..=32 => -1.,
                _ => 1.,
            };
            r.vr_settings_input(input, old, 1. / 60.);
            let events = std::mem::take(&mut r.vr.settings.pending);
            assert!(!events.iter().any(|e| matches!(e, Event::Key { .. })));
            let raw = egui::RawInput {
                time: Some(frame as f64 / 60.),
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
                events,
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    offset = egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_min_size(vec2(840., 2200.));
                        })
                        .state
                        .offset
                        .y;
                });
            });
            if frame == 32 {
                at_bottom = offset;
            }
            old = input;
        }
        assert!(
            at_bottom > 250. && offset < at_bottom - 150.,
            "{at_bottom} -> {offset}"
        );
        let mut input = Input::default();
        input.pads[0].stick.y = -1.;
        r.vr_settings_input(input, old, 0.016);
        assert!(r.vr.settings.pending.iter().any(|e| matches!(
            e,
            Event::Key {
                key: Key::ArrowDown,
                pressed: true,
                ..
            }
        )));
        assert!(scroll(vec2(0., 0.2), 0.016).is_none());
    }
    #[test]
    fn controller_button_clicks_once_with_trigger_motion() {
        for hand in 0..2 {
            for switch in [false, true] {
                let mut room = Room::default();
                room.vr.settings.toggle(Mat4::IDENTITY);
                let pose = room.vr.settings.pose.unwrap();
                let ctx = egui::Context::default();
                let mut old = Input::default();
                let mut clicks = 0;
                for (n, (pressed, dx)) in [
                    (false, 0.),
                    (false, 0.),
                    (false, 0.),
                    (true, 2.),
                    (true, 13.),
                    (false, 10.),
                    (false, 0.),
                ]
                .into_iter()
                .enumerate()
                {
                    let mut input = Input::default();
                    let pad = &mut input.pads[hand];
                    pad.grip = Some(pose * Mat4::from_translation(Vec3::Z * 0.4));
                    pad.aim = Some(pose * Mat4::from_translation(Vec3::new(dx * SCALE, 0., 0.4)));
                    pad.trigger = if pressed { 1. } else { 0. };
                    pad.press = pressed;
                    if switch {
                        input.pads[1 - hand].aim =
                            Some(pose * Mat4::from_translation(Vec3::new(-0.2, 0., 0.4)));
                        if n < 2 {
                            input.pads[hand].aim = None;
                        }
                    }
                    assert!(room.vr_settings_input(input, old, 0.016));
                    let events = std::mem::take(&mut room.vr.settings.pending);
                    let canvas = Canvas {
                        pose,
                        size: SIZE,
                        scale: SCALE,
                    };
                    let frame = canvas.compose(&ctx, n as f64 / 60., events, |ctx| {
                        use crate::ui::{icons::Icon, theme};
                        egui::Area::new("companion settings".into())
                            .order(egui::Order::Foreground)
                            .fixed_pos((SIZE * 0.5 - vec2(90., 20.)).to_pos2())
                            .show(ctx, |ui| {
                                ui.set_width(180.);
                                egui::ScrollArea::vertical()
                                    .max_height(100.)
                                    .show(ui, |ui| {
                                        if theme::sidebar_tab(ui, Icon::Sliders, "VR", false)
                                            .clicked()
                                        {
                                            clicks += 1;
                                        }
                                    });
                            });
                        feedback(ctx, room.vr.settings.cursor);
                    });
                    if n >= 2 {
                        assert!(!frame.meshes.is_empty());
                    }
                    old = input;
                }
                assert_eq!(clicks, 1, "hand={hand} switch={switch}");
            }
        }
    }
    #[test]
    fn controller_drag_and_tracking_loss_do_not_create_extra_clicks() {
        let mut s = Settings::default();
        let mut old = Input::default();
        for (frame, x) in [Some(0.), Some(4.), Some(50.), Some(6.), None, Some(0.)]
            .into_iter()
            .enumerate()
        {
            let mut input = Input::default();
            let pad = &mut input.pads[1];
            pad.aim = x.map(|x| Mat4::from_translation(Vec3::new(x * SCALE, 0., 0.4)));
            pad.press = true;
            pad.trigger = 1.;
            s.point(input, old, Mat4::IDENTITY);
            let presses = s
                .pending
                .iter()
                .filter(|e| matches!(e, Event::PointerButton { pressed: true, .. }))
                .count();
            assert_eq!(presses, usize::from(frame == 0));
            if let Some(x) = x {
                let delta = s.cursor.unwrap().x - SIZE.x * 0.5;
                let expected = if frame < 2 { 0. } else { x };
                assert!((delta - expected).abs() < 0.01);
            } else {
                assert!(s
                    .pending
                    .iter()
                    .any(|e| matches!(e,Event::PointerButton{pressed:false,pos,..} if pos.x<0.)));
            }
            old = input;
        }
    }
    #[test]
    fn both_axes_and_neutral() {
        assert_eq!(direction(vec2(0., 0.22)), None);
        assert_eq!(direction(vec2(0.2, 0.9)), Some(Key::ArrowUp));
        assert_eq!(direction(vec2(-0.88, 0.15)), Some(Key::ArrowLeft));
    }
}
