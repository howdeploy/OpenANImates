//! A completely covered Chromium window may stop producing video frames.
//! Only resize the desktop mirror. OpenXR swapchains have independent sizes.
use super::{egui, Vr};
use egui::{Rect, ViewportCommand as Cmd};

#[derive(Default)]
pub(super) struct CastMirror {
    compact: bool,
}

impl CastMirror {
    fn transition(&mut self, active: bool, sharing: bool, bounds: Rect) -> Vec<Cmd> {
        let compact = active && sharing;
        if compact == self.compact {
            return Vec::new();
        }
        if !compact {
            self.compact = false;
            return vec![Cmd::Fullscreen(true)];
        }
        if !bounds.is_finite() || !bounds.is_positive() {
            return Vec::new();
        }
        self.compact = true;
        // Leave the central part of the browser visible, including on monitors
        // with a negative desktop origin. Keep the mirror's aspect ratio.
        let size = (bounds.size() * 0.44).max(egui::vec2(260., 300.));
        vec![
            Cmd::Fullscreen(false),
            Cmd::OuterPosition(bounds.min + bounds.size() * 0.025),
            Cmd::InnerSize(size),
        ]
    }
}

impl Vr {
    pub(in crate::ui::game) fn sync_cast_mirror(&mut self, ctx: &egui::Context, sharing: bool) {
        let active = self.active();
        if self.cast_mirror.compact == (active && sharing) {
            return;
        }
        let bounds = ctx.input(|i| i.viewport().outer_rect.unwrap_or(Rect::NOTHING));
        for cmd in self.cast_mirror.transition(active, sharing, bounds) {
            ctx.send_viewport_cmd(cmd);
        }
    }
}

#[test]
fn cast_mirror_changes_only_on_vr_share_edges() {
    let mut m = CastMirror::default();
    let bounds = Rect::from_min_size(egui::pos2(-1920., 0.), egui::vec2(1920., 1080.));
    assert!(m.transition(false, true, bounds).is_empty());
    assert!(m.transition(true, false, bounds).is_empty());
    assert!(m.transition(true, true, Rect::NOTHING).is_empty());
    for (vr, live) in [(true, false), (false, true)] {
        let commands = m.transition(true, true, bounds);
        let [Cmd::Fullscreen(false), Cmd::OuterPosition(pos), Cmd::InnerSize(size)] =
            commands.as_slice()
        else {
            panic!()
        };
        let mirror = Rect::from_min_size(*pos, *size);
        assert!(bounds.contains_rect(mirror));
        assert!(!mirror.contains(bounds.center()));
        assert!(m.transition(true, true, mirror).is_empty());
        assert!(matches!(
            m.transition(vr, live, Rect::NOTHING).as_slice(),
            [Cmd::Fullscreen(true)]
        ));
        assert!(m.transition(vr, live, bounds).is_empty());
    }
}
