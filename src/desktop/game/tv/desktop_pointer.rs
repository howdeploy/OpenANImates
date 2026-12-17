//! Desktop camera ownership stays in the room. Route only the visible TV surface.
use super::super::{furniture, Object, Room, Vec3};
use super::{cast, lampa, Tv};
use eframe::egui::{self, Key};

impl Room {
    pub(in crate::ui::game) fn desktop_screen(&self) -> Option<(u32, u32)> {
        if self.vr_active()
            || !self.captured
            || !self.pointer.looking()
            || self.motion.is_some()
            || self.holding()
            || self.task_lamp.dragging
            || self.wheel.is_some()
            || self.panel_open()
            || self.chess.viewing()
            || self.interactions.reserved()
            || self.carry.is_some()
            || self.apartment.reserved(Object::Television)
        {
            return None;
        }
        let ray = self.rotation() * Vec3::NEG_Z;
        let (point, pixel) = lampa::screen_pixel(self.eye, ray)?;
        // Use the couch footprint, so its end seats can reach the opposite screen edge.
        let (_, center, half) = furniture::SLOTS
            .iter()
            .find(|s| s.object == Object::Sofa)?
            .volume(self);
        if self.seat != Some(Object::Sofa)
            && (self.eye.x < center.x - half.x || (self.eye.z - center.z).abs() > half.z)
        {
            return None;
        }
        let (first, _) = self.aim_with_limit(true, self.eye, ray, self.eye.distance(point) + 0.02);
        (first == Some(Object::Television)).then_some(pixel)
    }

    pub(in crate::ui::game) fn desktop_tv_input(
        &mut self,
        ctx: &egui::Context,
        enabled: bool,
    ) -> bool {
        if self.vr_active() {
            self.tv.watching = false;
            return false;
        }
        let hit = if enabled { self.desktop_screen() } else { None };
        let exit = !enabled
            || !self.captured
            || self.panel_open()
            || self.motion.is_some()
            || ctx.input(|i| {
                [
                    Key::E,
                    Key::Escape,
                    Key::Space,
                    Key::W,
                    Key::A,
                    Key::S,
                    Key::D,
                ]
                .iter()
                .any(|k| i.key_pressed(*k))
            });
        if exit {
            self.tv.watching = false;
        } else if (hit.is_some() || self.tv.watching)
            && ctx.input(|i| super::super::pressed(i, Key::Q))
        {
            self.tv.watching = !self.tv.watching;
        }
        if self.tv.watching {
            self.tv.end_desktop_mouse();
            return true;
        }
        let Some(at) = hit else {
            self.tv.end_desktop_mouse();
            return false;
        };
        let input = ctx.input(|i| {
            if !i.focused
                || [Key::E, Key::Escape, Key::Space]
                    .iter()
                    .any(|k| i.key_pressed(*k))
                || (self.remote.held && i.key_down(Key::R))
            {
                return None;
            }
            let p = &i.pointer;
            let mut wheel = 0.;
            for event in &i.events {
                if let egui::Event::MouseWheel { unit, delta, .. } = event {
                    wheel += delta.y
                        * match unit {
                            egui::MouseWheelUnit::Line => 120.,
                            egui::MouseWheelUnit::Point => 3.,
                            egui::MouseWheelUnit::Page => 360.,
                        };
                }
            }
            Some(cast::Input {
                fullscreen: i.modifiers.is_none() && super::super::pressed(i, Key::F),
                pressed: p.primary_pressed() as usize | ((p.secondary_pressed() as usize) << 1),
                held: p.primary_down() as usize | ((p.secondary_down() as usize) << 1),
                wheel: wheel.round().clamp(-2880., 2880.) as i16,
            })
        });
        if let Some(input) = input {
            self.tv.desktop_mouse(at, input);
        } else {
            self.tv.end_desktop_mouse();
        }
        true
    }
}
impl Tv {
    pub(in crate::ui::game) fn can_fullscreen(&self) -> bool {
        self.session
            .as_ref()
            .and_then(|s| s.cast_mouse.as_ref())
            .is_some_and(cast::Mouse::can_fullscreen)
    }

    pub(in crate::ui::game) fn end_desktop_mouse(&mut self) {
        if let Some(mouse) = self.session.as_mut().and_then(|s| s.cast_mouse.as_mut()) {
            mouse.cancel();
        }
    }

    fn desktop_mouse(&mut self, at: (u32, u32), input: cast::Input) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let Some(mouse) = session.cast_mouse.as_mut() else {
            return;
        };
        let size = session.state.lock().ok().and_then(|s| {
            if s.loaded && !s.ended {
                s.capture_size.map(|size| (size, s.capture_crop))
            } else {
                None
            }
        });
        if let Some((size, crop)) = size {
            mouse.set_crop(crop);
            mouse.dispatch(size, at, input);
        } else {
            mouse.cancel();
        }
    }
}

#[test]
fn watch_mode_toggles_only_at_tv_and_allows_looking_away() {
    let mut r = Room::default();
    r.captured = true;
    r.resident.position = Vec3::ZERO;
    r.pitch = 0.;
    r.eye = Vec3::new(1.65, 1.515, 7.45);
    let ctx = egui::Context::default();
    let key = |r: &mut Room, key: Key, repeat: bool| {
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat,
                modifiers: Default::default(),
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            r.desktop_tv_input(ctx, true);
        });
        let _ = ctx.run(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: false,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |_| {},
        );
        r.tv.watching
    };
    r.yaw = 0.;
    assert!(!key(&mut r, Key::Q, false));
    r.yaw = -std::f32::consts::FRAC_PI_2;
    assert!(key(&mut r, Key::Q, false));
    r.yaw = 0.;
    assert!(!key(&mut r, Key::Q, false));
    r.yaw = -std::f32::consts::FRAC_PI_2;
    assert!(key(&mut r, Key::Q, false));
    assert!(!key(&mut r, Key::E, false));
}
#[test]
fn desktop_aim_stops_at_sofa_and_respects_occlusion() {
    let mut r = Room::default();
    r.captured = true;
    r.pitch = 0.;
    r.resident.position = Vec3::ZERO;
    r.yaw = -std::f32::consts::FRAC_PI_2;
    for x in [1.65, 2.4, 3.0] {
        r.eye = Vec3::new(x, 1.515, 7.45);
        assert!(r.desktop_screen().is_some(), "x={x}");
    }
    r.eye.x = -0.2;
    assert!(r.desktop_screen().is_none());
    r.seat = Some(Object::Sofa);
    for z in [6.15, 7.45, 8.75] {
        r.eye = Vec3::new(0.65, 1.515, z);
        r.yaw = -(3.729 - r.eye.x).atan2(z - 7.45);
        assert!(r.desktop_screen().is_some(), "z={z}");
    }
    r.eye.z = 7.45;
    r.yaw = -std::f32::consts::FRAC_PI_2;
    r.eye.y = 2.16;
    assert!(r.desktop_screen().is_none());
    r.eye.y = 1.3;
    r.tv.visible = true;
    assert!(r.desktop_screen().is_none());
    r.tv.visible = false;
    r.resident.position = Vec3::new(2.2, 0., 7.45);
    assert!(r.desktop_screen().is_none());
}
