//! An egui pointer in a world-space panel. No OS mouse injection or camera takeover.
use super::{egui, pointer::Pointer, ui::Canvas, Input, Mat4, Room, Vec3};
use egui::{vec2, Event, Pos2, Vec2};

#[derive(Default)]
pub(super) struct Panels {
    anchor: Option<Mat4>,
    pointer: Pointer,
    held: [bool; 2],
    kind: u8,
    nav: super::ui::Navigation,
    extra: Vec<Event>,
}

pub(super) struct Surface {
    pub pose: Mat4,
    pub scale: f32,
    pub size: Vec2,
    pub projection: Mat4,
    pub events: Vec<Event>,
    pub point: Option<Pos2>,
}

impl Panels {
    pub fn navigate(&mut self, current: Input, previous: Input, dt: f32) {
        self.held = previous.pads.map(|p| p.press);
        let stick = current.pads[1].stick;
        // Keep the left stick for locomotion. A ray over a scrollable surface
        // sends a wheel event, otherwise the right stick moves keyboard focus.
        let wheel = self
            .pointer
            .cursor
            .and_then(|_| super::ui::scroll(stick, dt));
        let dir = if wheel.is_some() {
            None
        } else {
            super::ui::direction(stick)
        };
        self.extra.extend(wheel);
        self.nav
            .update(&mut self.extra, dir, current.accept && !previous.accept, dt);
    }
}

impl Room {
    pub(super) fn vr_ui_active(&self) -> bool {
        self.tv.visible
            || self.speaker.visible
            || self.decor.visible
            || self.chess.viewing()
            || (self.pointer.panel().is_some() && !self.pointer.native())
    }
    pub(super) fn vr_ui_close(&mut self) {
        if self.tv.visible {
            self.tv.release_mouse();
            self.tv.visible = false;
        } else if self.chess.viewing() {
            self.chess.back();
        } else if self.speaker.visible {
            self.speaker.visible = false;
        } else if self.pointer.panel().is_some() && !self.pointer.native() {
            self.displays.os.release();
            self.pointer = super::super::control::Mode::Look;
        } else {
            self.decor.visible = false;
        }
        self.vr.panels = Default::default();
    }
    pub(super) fn vr_surface(&mut self) -> Option<Surface> {
        let kind = if self.tv.visible {
            if self.tv.lampa() {
                2
            } else {
                1
            }
        } else if self.speaker.visible {
            3
        } else if self.decor.visible {
            4
        } else if self.chess.viewing() {
            5
        } else if self.pointer.panel().is_some() && !self.pointer.native() {
            6
        } else {
            0
        };
        let pointing_hand = self.vr.pointing_hand();
        let panels = &mut self.vr.panels;
        if kind == 0 {
            *panels = Default::default();
            return None;
        }
        if panels.kind != kind {
            *panels = Panels {
                kind,
                held: self.vr.input.pads.map(|p| p.press),
                ..Default::default()
            };
        }
        let size = match kind {
            1 => vec2(832., 358.),
            4 => super::runtime::preview::SIZE,
            6 => vec2(1280., 720.),
            _ => vec2(960., 640.),
        };
        let head = self.vr.head;
        let mut scale = 0.00072;
        let mut projection = Mat4::IDENTITY;
        let mut pose = *panels
            .anchor
            .get_or_insert_with(|| head * Mat4::from_translation(Vec3::new(0., -0.05, -0.72)));
        if kind == 2 {
            // Match tv::camera and Lampa's pixel mapping on the physical TV.
            projection = super::super::tv::camera(size.x / size.y).1;
            pose = Mat4::from_translation(Vec3::new(3.729, 1.43, 7.45))
                * Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_2);
            scale = 2. * 0.854 / size.y;
        }
        if kind == 6 {
            let i = self.pointer.panel().unwrap();
            pose = Mat4::from_translation(Vec3::new(
                super::super::control::center_x(i),
                1.2295,
                -2.596,
            ));
            scale = 0.784 / 1280.;
        }
        let canvas = Canvas { pose, size, scale };
        let (point, mut events) = if kind == 5 {
            let mut hit = panels.pointer.hit_test(self.vr.input, canvas);
            let hand = hit.map_or(pointing_hand, |h| h.0);
            if let Some(m) = self.vr.input.pads[hand].aim {
                // Use the board's own piece and square hit tests.
                let at = hit.map_or((size * 0.5).to_pos2(), |v| v.1);
                let ndc = Vec3::new(at.x * 2. / size.x - 1., 1. - at.y * 2. / size.y, 0.);
                projection = Mat4::from_translation(ndc)
                    * Mat4::perspective_rh_gl(1., 1.5, 0.02, 10.)
                    * m.inverse();
                hit = Some((
                    hand,
                    at,
                    hit.is_some_and(|v| v.2) || self.vr.input.pads[hand].press,
                ));
            }
            (hit.map(|v| v.1), panels.pointer.events(hit))
        } else {
            panels.pointer.sample(self.vr.input, panels.held, canvas)
        };
        events.append(&mut panels.extra);
        Some(Surface {
            pose,
            size,
            scale,
            projection,
            events,
            point,
        })
    }
}
