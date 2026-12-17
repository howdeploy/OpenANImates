//! A TV click goes only to the current source, never to the room wheel.
use super::{lampa, Command, Tv, Vec3};
use eframe::egui::Vec2;

impl Tv {
    pub(in crate::ui::game) fn screen_hit(origin: Vec3, dir: Vec3) -> Option<(Vec3, (u32, u32))> {
        lampa::screen_pixel(origin, dir)
    }
    pub(in crate::ui::game) fn cancel_screen(&mut self) {
        if self.lampa() {
            self.release_mouse();
        }
        if let Some(mouse) = self.session.as_mut().and_then(|s| s.cast_mouse.as_mut()) {
            mouse.cancel();
        }
    }
    pub(in crate::ui::game) fn screen_input(&mut self, pixel: (u32, u32), press: bool, held: bool) {
        let Some(session) = self.session.as_mut() else {
            if press {
                self.visible = true;
            }
            return;
        };
        let Some((size, crop, paused)) = session.state.lock().ok().and_then(|s| {
            (s.loaded && !s.ended).then_some((s.capture_size, s.capture_crop, s.paused))
        }) else {
            self.cancel_screen();
            return;
        };
        if let Some(mouse) = session.cast_mouse.as_mut() {
            if let Some(size) = size {
                mouse.set_crop(crop);
                mouse.update(size, pixel, press, held);
            }
        } else if session.lampa {
            self.hover(Some(pixel));
            if press && !self.pointer.down {
                self.pointer.down = true;
                self.mouse("mousePressed", Vec2::ZERO);
            } else if !held && self.pointer.down {
                self.pointer.down = false;
                self.mouse("mouseReleased", Vec2::ZERO);
            }
        } else if press {
            self.send(Command::Pause(!paused));
        }
    }
}
