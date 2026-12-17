//! Build UI once per frame. The runtime projects this snapshot for each eye.
mod eyes;
use super::ui::{feedback, Canvas};
use super::{egui, handset, menu, vec3, Mat4, Mic, Model, Room, Vec3};
pub(super) struct Overlay {
    pub(super) shade: f32,
    pub(super) anger: Option<(Vec3, f32)>,
    pub(super) mic: Mic,
    pub(super) voice_anchor: Vec3,
    pub(super) markers: [Option<Vec3>; 2],
    pub(super) pointer: Option<Vec3>,
    pub(super) meshes: Vec<egui::ClippedPrimitive>,
    pub(super) textures: egui::TexturesDelta,
    pub(super) panel: Mat4,
    pub(super) size: egui::Vec2,
    pub(super) censor: Option<([Vec3; 2], [[f32; 2]; 2], Mat4)>,
}

impl Room {
    fn quick_panel(&self, p: &egui::Painter, c: egui::Pos2) {
        use egui::{vec2, Align2, Color32 as Color, FontId};
        let mut labels = if super::super::russian() {
            ["Верхний свет", "Лампа", "Выйти из VR", "Центр"]
        } else {
            ["Ceiling light", "Lamp", "Exit VR", "Recenter"]
        };
        if self.interactions.reserved() {
            labels[0] = if super::super::russian() {
                "Остановить"
            } else {
                "Stop"
            };
        } else if self.seat.is_some() {
            labels[0] = if super::super::russian() {
                "Встать"
            } else {
                "Stand up"
            };
        }
        let mint = Color::from_rgb(125, 245, 210);
        let ink = Color::from_rgb(18, 25, 36);
        let ring = menu::QUICK;
        p.circle_filled(c, ring.outer + 6., ink);
        for (i, label) in labels.into_iter().enumerate() {
            let a = i as f32 * std::f32::consts::FRAC_PI_2;
            let hot = self.vr.sector == Some(i);
            let color = if hot {
                mint
            } else {
                Color::from_rgb(51, 66, 85)
            };
            super::super::wheel::sector(
                p,
                c,
                a,
                1.51,
                [ring.inner, ring.outer + if hot { 8. } else { 0. }],
                [color, color],
            );
            let pos = c + vec2(a.sin(), -a.cos()) * ((ring.inner + ring.outer) * 0.5 - 1.);
            p.text(
                pos,
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(21.),
                if hot { ink } else { Color::WHITE },
            );
        }
        if self.vr.hand_menu_open() {
            return;
        }
        p.text(
            c - vec2(0., 15.),
            Align2::CENTER_CENTER,
            "OpenANI",
            FontId::proportional(27.),
            mint,
        );
        p.text(
            c + vec2(0., 19.),
            Align2::CENTER_CENTER,
            if super::super::russian() {
                "B  Закрыть"
            } else {
                "B  Close"
            },
            FontId::proportional(17.),
            Color::WHITE,
        );
    }

    pub(in crate::ui::game) fn vr_overlay(&mut self, model: &Model, transform: Mat4, now: f64) {
        let Some(runtime) = self.vr.runtime.get_mut().as_mut() else {
            return;
        };
        let prepared = runtime.overlay.take();
        if !runtime.rendering() {
            return;
        }
        let preview=runtime.preview_id(self.decor.visible);
        let ctx = runtime.ui.clone();
        let wheel = self.wheel.is_some() || self.vr.quick || self.vr.hand_menu.preview;
        let mut surface = if wheel || self.vr.settings.pose.is_some() {
            None
        } else {
            self.vr_surface()
        };
        let phone = self.phone.held && !wheel && surface.is_none();
        let censor = model.censor.map(|a| {
            (
                a,
                model.censor_sizes.unwrap_or([[0.58, 0.2], [0.54, 0.24]]),
                transform,
            )
        });
        let anger = self.anger_mark(model, transform);
        if let Some(mut out) = prepared {
            out.anger = anger;
            out.censor = censor;
            out.shade = self.vr.comfort.shade;
            out.mic = self.vr.mic;
            out.voice_anchor = self.vr.head.transform_point3(vec3(0., 0.23, -0.75));
            if self.vr.settings.pose.is_none() {
                out.meshes.clear();
            }
            if let Some(rt) = self.vr.runtime.get_mut().as_mut() {
                rt.overlay = Some(out);
            }
            return;
        }
        let markers = self.vr.locomotion.markers(self.vr.world);
        if !wheel
            && self.vr.comfort.shade == 0.
            && self.vr.mic == Mic::Off
            && surface.is_none()
            && !phone
            && censor.is_none()
            && anger.is_none()
            && self.vr.pointer.is_none()
            && markers.iter().all(Option::is_none)
        {
            return;
        }
        let app = phone && self.vr_phone_app();
        let size = if let Some(s) = &surface {
            s.size
        } else if phone {
            handset::screen_size(app)
        } else {
            menu::CANVAS
        };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut panel = self.vr.panel();
        if phone {
            let Some(m) = self.vr_phone_panel() else {
                return;
            };
            panel = m;
        }
        let scale = if let Some(s) = &surface {
            panel = s.pose;
            s.scale
        } else if phone {
            handset::SCALE
        } else {
            menu::SCALE
        };
        let canvas = Canvas {
            pose: panel,
            size,
            scale,
        };
        let events = surface
            .as_mut()
            .map(|s| std::mem::take(&mut s.events))
            .unwrap_or_default();
        let mut frame = canvas.compose(&ctx, now, events, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    if let Some(s) = &surface {
                        if self.tv.visible {
                            self.tv.panel(ui, rect, true, s.projection);
                        } else if self.speaker.visible {
                            if let Some(a) = &self.audio {
                                self.speaker.panel(ui, rect, &a.music, true);
                            }
                        } else if self.decor.visible {
                            if let Some(id)=preview {
                                let uv=egui::Rect::from_min_max(egui::pos2(0.,1.),egui::pos2(1.,0.));
                                ui.painter().image(id,rect,uv,egui::Color32::WHITE);
                            }
                            self.decor.panel(ui, rect, true);
                            if let Some(rt)=self.vr.runtime.get_mut().as_mut() {
                                rt.request_preview(&self.decor);
                            }
                        } else if self.chess.viewing() {
                            self.chess.input(ctx, rect, s.projection);
                            self.chess.hud(ui, rect);
                        } else if let Some(i) = self.pointer.panel() {
                            let uv = s.point.map_or(egui::pos2(-1., -1.), |p| {
                                egui::pos2(p.x / s.size.x, p.y / s.size.y)
                            });
                            if self.system_cursor() {
                                self.pointer = super::super::control::Mode::System(i, uv);
                                if ctx.input(|input| self.system_input(input, rect, false)) {
                                    self.vr_ui_close();
                                }
                                self.displays.os.paint(
                                    ui.painter(),
                                    rect,
                                    super::super::openani_os::Display::Monitor(i),
                                    uv,
                                    self.displays.local(1 - i),
                                );
                            }
                        }
                        feedback(ctx, s.point);
                        return;
                    }
                    if self.vr.hand_menu.preview {
                        self.vr.hand_menu.paint(
                            ui.painter(),
                            rect.center(),
                            super::super::russian(),
                        );
                        return;
                    } else if self.vr.quick {
                        self.quick_panel(ui.painter(), rect.center());
                    } else if wheel {
                        self.hud(ui, rect, false);
                    }
                    if wheel && self.vr.hand_menu_open() {
                        self.vr.hand_menu.paint(
                            ui.painter(),
                            rect.center(),
                            super::super::russian(),
                        );
                    }
                    if app {
                        self.displays.os.paint(
                            ui.painter(),
                            rect,
                            super::super::openani_os::Display::Phone,
                            self.vr.phone_uv.unwrap_or(egui::pos2(-1., -1.)),
                            false,
                        );
                    } else if phone {
                        self.vr_phone_home(ui.painter());
                    }
                });
        });
        frame.shade = self.vr.comfort.shade;
        frame.mic = self.vr.mic;
        frame.voice_anchor = self.vr.head.transform_point3(vec3(0., 0.23, -0.75));
        frame.markers = markers;
        frame.pointer = self.vr.pointer;
        frame.censor = censor;
        frame.anger = anger;
        if let Some(rt) = self.vr.runtime.get_mut().as_mut() {
            rt.overlay = Some(frame);
        }
    }
}
