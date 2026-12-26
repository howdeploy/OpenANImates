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
mod locomotion;
mod player_rig;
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

#[cfg(test)]
mod tests {
    use super::{
        super::walkability::Obstacles,
        input::Hand,
        locomotion::Turn,
        player_rig::{Floor, Navigation, PlayerRig},
        xr, Room,
    };
    use glam::{vec3, Mat4, Vec2, Vec3};

    #[test]
    fn stick_can_back_out_of_the_furnished_bedroom_corner() {
        let room = Room::default();
        let floor = Obstacles(room.volumes().collect());
        let spawn = vec3(1.2, 0., -0.75);
        let corner = vec3(2.72, 0., -2.8);
        assert!(floor.is_clear(spawn));
        assert!(!floor.is_clear(corner));
        for axis in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            assert!(!floor.allows_step(corner, corner + axis * 0.04));
        }
        let mut rig = PlayerRig::default();
        let mut frame = |n: i64, point: Vec3, stick: Vec2| {
            let hands = [
                Hand {
                    grip: Some(Mat4::IDENTITY),
                    stick: Some(stick),
                    stick_profile: Some(xr::Path::from_raw(1)),
                    ..Default::default()
                },
                Hand::default(),
            ];
            let nav = Navigation {
                hands: &hands,
                mode: Turn::Snap,
                tracked: true,
                floor: &floor,
            };
            let local = point - spawn;
            rig.advance(
                nav,
                xr::Time::from_nanos(n * 10_000_000),
                Mat4::from_translation(spawn),
                &[Mat4::from_translation(local); 2],
                n == 0,
            )
            .transform_point3(local)
        };
        frame(0, spawn, Vec2::ZERO);
        assert!(frame(1, corner, Vec2::ZERO).abs_diff_eq(corner, 1e-5));
        assert!(frame(2, corner, Vec2::X).abs_diff_eq(corner, 1e-5));
        let mut prev = corner;
        for i in 3..180 {
            let next = frame(i, corner, -Vec2::ONE);
            assert!(next.distance(prev) <= 0.01601);
            if floor.is_clear(next) {
                return;
            }
            prev = next;
        }
        panic!("stick could not recover the floor contact");
    }
}
