//! Windows OpenXR session integration. The desktop keeps its camera and input.
use super::{pressed, render::VrSnapshot, Room};
use eframe::egui;
use openxr as xr;
use std::{sync::Arc, time::Instant};

mod camera;
mod driver;
mod frame;
mod graphics;
mod grid;
mod hands;
mod input;
mod lifecycle;
mod runtime;
mod scene;
mod snapshot;
mod swapchain;
mod target;
mod tracking;
pub(super) type Driver = driver::Driver<VrSnapshot>;
type FrameReader = snapshot::Reader<VrSnapshot>;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn frames_enabled() -> bool {
    !["OPENANIMATES_XR_GRID", "OPENANIMATES_XR_COLORS"]
        .iter()
        .any(|key| std::env::var(key).as_deref() == Ok("1"))
}

impl Room {
    pub(super) fn xr_accepts_frames(&self) -> bool {
        self.xr.accepts_frames()
    }

    pub(super) fn xr_publish(&self, frame: Arc<VrSnapshot>) {
        self.xr.publish(frame);
    }

    pub(in crate::ui) fn xr_update(&mut self, ctx: &egui::Context) {
        if ctx.output(|o| o.num_completed_passes != 0) {
            return;
        }
        let toggle = ctx.input(|i| i.focused && pressed(i, egui::Key::F9));
        let auto = std::env::var("OPENANIMATES_VR").as_deref() == Ok("1");
        match self.xr.update_with_frames(
            toggle,
            auto,
            Instant::now(),
            frames_enabled,
            runtime::Runtime::new,
        ) {
            Ok(Some(status)) => self.notice(format!("OpenXR: {status}")),
            Ok(None) => {}
            Err(error) => {
                eprintln!("OpenXR: {error}");
                self.notice(format!("OpenXR: {error}"));
            }
        }
        if self.xr.active() {
            ctx.request_repaint_after(lifecycle::POLL);
        }
    }

    pub(in crate::ui) fn xr_shutdown(&mut self) {
        self.xr.force_shutdown();
    }
}
