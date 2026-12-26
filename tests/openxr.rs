#[path = "../src/vr/driver.rs"]
mod driver;
#[path = "../src/vr/lifecycle.rs"]
mod lifecycle;
#[path = "../src/vr/snapshot.rs"]
mod snapshot;

use driver::Driver;
use lifecycle::{Backend, Event::*, Phase, SessionAction::*, EXIT_LIMIT, READY_LIMIT};
use std::{
    collections::VecDeque,
    sync::mpsc,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Mock {
    events: VecDeque<lifecycle::Event>,
    calls: Vec<&'static str>,
    fail: Option<&'static str>,
    gate: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
}
impl Mock {
    fn call(&mut self, name: &'static str) -> Result<(), &'static str> {
        self.calls.push(name);
        if self.fail == Some(name) {
            Err(name)
        } else {
            Ok(())
        }
    }
}
impl Backend for Mock {
    type Error = &'static str;
    fn poll(&mut self) -> Result<Option<lifecycle::Event>, Self::Error> {
        self.call("poll")?;
        Ok(self.events.pop_front())
    }
    fn begin(&mut self) -> Result<(), Self::Error> {
        self.call("begin")
    }
    fn request_exit(&mut self) -> Result<(), Self::Error> {
        self.call("exit")
    }
    fn end(&mut self) -> Result<(), Self::Error> {
        self.call("end")
    }
    fn frame(&mut self) -> Result<(), Self::Error> {
        if let Some((entered, release)) = self.gate.take() {
            entered.send(()).unwrap();
            release.recv_timeout(LIMIT).unwrap();
            self.events.push_back(Stopping);
        }
        self.call("frame")
    }
}

#[test]
fn waiting_yields_and_cancel_beats_queued_ready() {
    let now = Instant::now();
    let mut m = Mock::default();
    let mut phase = Phase::Waiting;
    assert_eq!(phase.tick(&mut m, None, now), Ok(PollLater));
    m.events.push_back(Ready);
    assert_eq!(phase.tick(&mut m, Some(now + EXIT_LIMIT), now), Ok(Close));
    assert_eq!(m.calls, ["poll"]);
}

#[test]
fn graceful_stop_keeps_frames_until_stopping_even_at_deadline() {
    let now = Instant::now();
    let stop = Some(now + EXIT_LIMIT);
    let mut phase = Phase::Waiting;
    let mut m = Mock::default();
    m.events.extend([Ready, Ready]);
    assert_eq!(phase.tick(&mut m, None, now), Ok(NextFrame));
    assert_eq!(phase.tick(&mut m, stop, now), Ok(PollAgain));
    assert_eq!(phase.tick(&mut m, stop, now), Ok(NextFrame));
    m.events.push_back(Stopping);
    assert_eq!(phase.tick(&mut m, stop, now + EXIT_LIMIT), Ok(Close));
    m.calls.retain(|c| *c != "poll");
    assert_eq!(m.calls, ["begin", "exit", "end"]);
}

#[test]
fn loss_and_timeout_do_not_end_without_stopping() {
    let now = Instant::now();
    for event in [Some(Lost), None] {
        let mut m = Mock::default();
        m.events.extend(event);
        let mut phase = Phase::Exiting;
        assert_eq!(phase.tick(&mut m, Some(now), now), Ok(Close));
        assert_eq!(m.calls, ["poll"]);
    }
}

#[test]
fn native_errors_propagate_without_retry() {
    let now = Instant::now();
    for (name, event, mut phase) in [
        ("poll", None, Phase::Waiting),
        ("begin", Some(Ready), Phase::Waiting),
        ("exit", None, Phase::Running),
        ("end", Some(Stopping), Phase::Running),
    ] {
        let mut m = Mock {
            fail: Some(name),
            ..Default::default()
        };
        m.events.extend(event);
        let stop = (name == "exit").then_some(now + EXIT_LIMIT);
        assert_eq!(phase.tick(&mut m, stop, now), Err(name));
        if name == "exit" {
            assert_eq!(phase.tick(&mut m, stop, now), Ok(NextFrame));
        }
        assert_eq!(m.calls.iter().filter(|c| **c == name).count(), 1);
    }
}

fn failed_start() -> Result<Mock, &'static str> {
    Err("missing runtime")
}
fn await_error(d: &mut Driver) -> String {
    let until = Instant::now() + LIMIT;
    loop {
        if let Err(e) = d.update(false, true, Instant::now(), failed_start) {
            return e;
        }
        assert!(Instant::now() < until);
        std::thread::yield_now();
    }
}

#[test]
fn startup_once_then_manual_retry_propagates_frame_error() {
    let mut d = Driver::default();
    d.update(false, true, Instant::now(), failed_start).unwrap();
    assert_eq!(await_error(&mut d), "missing runtime");
    assert_eq!(
        d.update(false, true, Instant::now(), failed_start),
        Ok(None)
    );
    assert!(!d.active());
    d.update(true, true, Instant::now(), || {
        Ok::<_, String>(Mock {
            events: [Ready].into(),
            fail: Some("frame"),
            ..Default::default()
        })
    })
    .unwrap();
    assert_eq!(await_error(&mut d), "frame");
}

fn blocked() -> (Driver, mpsc::Sender<()>) {
    let (tx, entered) = mpsc::channel();
    let (release, rx) = mpsc::channel();
    let mut d = Driver::default();
    d.update(true, false, Instant::now(), move || {
        Ok::<_, String>(Mock {
            events: [Ready].into(),
            gate: Some((tx, rx)),
            ..Default::default()
        })
    })
    .unwrap();
    entered.recv_timeout(LIMIT).unwrap();
    (d, release)
}

#[test]
fn blocked_first_frame_cannot_claim_readiness_or_spawn_second_session() {
    let (mut d, release) = blocked();
    let late = Instant::now() + READY_LIMIT;
    assert_eq!(
        d.update(false, false, late, failed_start),
        Ok(Some("Headset connection timed out"))
    );
    assert!(d
        .update(false, false, late + EXIT_LIMIT, failed_start)
        .unwrap()
        .is_some());
    assert_eq!(
        d.update(true, false, late + EXIT_LIMIT, failed_start),
        Ok(Some("Waiting for the previous session to close"))
    );
    d.force_shutdown();
    release.send(()).unwrap();
    let until = Instant::now() + LIMIT;
    while d.active() {
        d.update(false, false, Instant::now(), failed_start)
            .unwrap();
        assert!(Instant::now() < until);
        std::thread::yield_now();
    }
}

#[test]
fn reentry_defers_autostart_until_previous_session_finishes() {
    let (mut d, release) = blocked();
    d.leave();
    assert_eq!(
        d.update(false, true, Instant::now(), failed_start),
        Ok(None)
    );
    release.send(()).unwrap();
    assert_eq!(await_error(&mut d), "missing runtime");
}

#[cfg(all(windows, feature = "vr"))]
use openxr as xr;
#[cfg(all(windows, feature = "vr"))]
type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;
#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/graphics.rs"]
mod graphics;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/target.rs"]
mod target;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/camera.rs"]
mod camera;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/locomotion.rs"]
mod locomotion;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/player_rig.rs"]
mod player_rig;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/input/mod.rs"]
mod input;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/grid.rs"]
mod grid;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/hands/mod.rs"]
mod hands;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/swapchain.rs"]
mod swapchain;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/tracking.rs"]
mod tracking;

#[cfg(all(windows, feature = "vr"))]
#[path = "../src/vr/frame.rs"]
mod frame;

#[cfg(all(windows, feature = "vr"))]
#[test]
#[ignore = "requires a Windows OpenGL driver"]
fn wgl_reopens_on_worker_and_unbinds_on_drop() {
    use windows_sys::Win32::Graphics::OpenGL::wglGetCurrentContext;
    std::thread::spawn(|| {
        for _ in 0..3 {
            let g = graphics::Graphics::new(xr::Version::new(3, 3, 0)).unwrap();
            let _ = g.binding();
            g.pump();
            assert!(!unsafe { wglGetCurrentContext() }.is_null());
            drop(g);
            assert!(unsafe { wglGetCurrentContext() }.is_null());
        }
    })
    .join()
    .unwrap();
}

#[cfg(all(windows, feature = "vr"))]
#[test]
#[ignore = "requires a Windows OpenGL driver"]
fn stereo_clear_writes_distinct_pixels_and_reuses_framebuffer() {
    use eframe::glow::SRGB8_ALPHA8;
    use windows_sys::Win32::Graphics::OpenGL::*;
    let _context = graphics::Graphics::new(xr::Version::new(3, 3, 0)).unwrap();
    let mut renderer = target::Target::new().unwrap();
    let diagnostic = target::Diagnostic::new(&renderer, false).unwrap();
    // Only the test owns these textures. Read back both after drawing the pair.
    unsafe {
        let mut ids = [0; 2];
        glGenTextures(2, ids.as_mut_ptr());
        for format in [GL_RGBA8, SRGB8_ALPHA8] {
            for (eye, id) in ids.into_iter().enumerate() {
                let width = 2 + eye as i32;
                glBindTexture(GL_TEXTURE_2D, id);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    format as i32,
                    width,
                    1,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    std::ptr::null(),
                );
                glBindTexture(GL_TEXTURE_2D, 0);
                renderer
                    .render(
                        eye,
                        id,
                        xr::Extent2Di { width, height: 1 },
                        format == SRGB8_ALPHA8,
                        |gl| {
                            diagnostic.draw(gl, eye, glam::Mat4::IDENTITY, &Default::default());
                            Ok(())
                        },
                    )
                    .unwrap();
            }
            for (eye, id) in ids.into_iter().enumerate() {
                glBindTexture(GL_TEXTURE_2D, id);
                let mut pixels = [[0u8; 4]; 3];
                glGetTexImage(
                    GL_TEXTURE_2D,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    pixels.as_mut_ptr().cast(),
                );
                assert_eq!(glGetError(), GL_NO_ERROR);
                for &[r, g, b, a] in &pixels[..2 + eye] {
                    assert_eq!(a, 255);
                    assert!(if eye == 0 {
                        b > g && g > r
                    } else {
                        r > g && g > b
                    });
                    assert_eq!(r.max(b) > 100, format == SRGB8_ALPHA8);
                }
            }
        }
        // A nested room pass may rebind the framebuffer and return an error.
        // The XR attachment must be cleaned up on the original framebuffer.
        use eframe::glow::{self, HasContext};
        let failure = xr::sys::Result::ERROR_SESSION_LOST;
        let result = renderer.render(
            0,
            ids[0],
            xr::Extent2Di {
                width: 2,
                height: 1,
            },
            true,
            |gl| {
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                Err(failure)
            },
        );
        assert_eq!(result, Err(failure));
        assert_eq!(
            renderer.gl().get_parameter_i32(glow::FRAMEBUFFER_BINDING),
            0
        );
        renderer
            .render(
                0,
                ids[0],
                xr::Extent2Di {
                    width: 2,
                    height: 1,
                },
                true,
                |_| Ok(()),
            )
            .unwrap();
        glDeleteTextures(2, ids.as_ptr());
        diagnostic.destroy(renderer.gl());
    }
}

#[cfg(all(windows, feature = "vr"))]
#[test]
#[ignore = "requires a Windows OpenGL driver"]
fn grid_draws_three_cubes_with_stereo_parallax() {
    use windows_sys::Win32::Graphics::OpenGL::*;
    let _context = graphics::Graphics::new(xr::Version::new(3, 3, 0)).unwrap();
    let mut renderer = target::Target::new().unwrap();
    let diagnostic = target::Diagnostic::new(&renderer, true).unwrap();
    let mut camera = camera::Camera::default();
    let views = [-0.032, 0.032].map(|x| {
        let mut pose = xr::Posef::IDENTITY;
        pose.position = xr::Vector3f { x, y: 1.55, z: 0. };
        xr::View {
            pose,
            fov: xr::Fovf {
                angle_left: -0.9,
                angle_right: 0.9,
                angle_up: 0.9,
                angle_down: -0.9,
            },
        }
    });
    let vp = camera
        .matrices(&views, xr::Time::from_nanos(1), true)
        .unwrap();
    let mut centers = [0.; 2];
    let mut marker_centers = [0.; 2];
    unsafe {
        let mut id = 0;
        glGenTextures(1, &mut id);
        for size in [256, 320] {
            glBindTexture(GL_TEXTURE_2D, id);
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA8 as i32,
                size,
                size,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                std::ptr::null(),
            );
            for eye in 0..2 {
                let mut render = |hands: &[input::Hand; 2]| {
                    glBindTexture(GL_TEXTURE_2D, 0);
                    renderer
                        .render(
                            eye,
                            id,
                            xr::Extent2Di {
                                width: size,
                                height: size,
                            },
                            false,
                            |gl| {
                                diagnostic.draw(gl, eye, vp[eye], hands);
                                Ok(())
                            },
                        )
                        .unwrap();
                    glBindTexture(GL_TEXTURE_2D, id);
                    let mut pixels = vec![[0u8; 4]; (size * size) as usize];
                    glGetTexImage(
                        GL_TEXTURE_2D,
                        0,
                        GL_RGBA,
                        GL_UNSIGNED_BYTE,
                        pixels.as_mut_ptr().cast(),
                    );
                    assert_eq!(glGetError(), GL_NO_ERROR);
                    pixels
                };
                let pixels = render(&Default::default());
                let (mut amber, mut teal, mut blue, mut sum) = (0, 0, 0, 0);
                for (i, &[r, g, b, _]) in pixels.iter().enumerate() {
                    if r > 100 && g < 100 {
                        amber += 1;
                    }
                    if g > 60 && r < 15 && g > b {
                        teal += 1;
                        sum += i % size as usize;
                    }
                    if b > 100 && r > 15 && b as u16 > 2 * g as u16 {
                        blue += 1;
                    }
                }
                assert!(
                    amber > 20 && teal > 20 && blue > 20,
                    "{amber} {teal} {blue}"
                );
                centers[eye] = sum as f32 / teal as f32;

                // Place a pressed controller at eye level. Its yellow body must
                // have stereo disparity and vanish on the next empty frame.
                let marker = input::Hand {
                    grip: Some(glam::Mat4::from_translation(glam::vec3(0., 1.55, -0.5))),
                    trigger: Some(1.),
                    ..Default::default()
                };
                let marked = render(&[marker, input::Hand::default()]);
                let mut count = 0;
                let mut x = 0;
                for (i, &[r, g, b, _]) in marked.iter().enumerate() {
                    if r > 140 && g > 120 && b < 30 {
                        count += 1;
                        x += i % size as usize;
                    }
                }
                assert!(count > 20, "eye {eye}: no trigger marker");
                marker_centers[eye] = x as f32 / count as f32;
                assert!(
                    render(&Default::default()) == pixels,
                    "stale controller in eye {eye}"
                );
            }
            assert!(centers[0] > centers[1], "{centers:?}");
            assert!(marker_centers[0] > marker_centers[1], "{marker_centers:?}");
        }
        glDeleteTextures(1, &id);
        diagnostic.destroy(renderer.gl());
    }
}

#[cfg(all(windows, feature = "vr"))]
#[test]
#[ignore = "requires a Windows OpenGL driver"]
fn mixed_hands_respect_depth_and_disappear_on_tracking_loss() {
    use glam::{vec3, Mat4, Vec3};
    use windows_sys::Win32::Graphics::OpenGL::*;
    let _context = graphics::Graphics::new(xr::Version::new(3, 3, 0)).unwrap();
    let mut target = target::Target::new().unwrap();
    let mut models = unsafe { hands::Hands::new(target.gl()) }.unwrap();
    let left = input::Hand {
        grip: Some(Mat4::from_translation(vec3(-0.15, 0., -0.52)) * Mat4::from_rotation_x(0.9)),
        ..Default::default()
    };
    // Right palm facing the camera, with five separate chains.
    let mut points = [vec3(0.15, -0.09, -0.52); 25];
    for (finger, range) in [1..5, 5..10, 10..15, 15..20, 20..25]
        .into_iter()
        .enumerate()
    {
        for (joint, index) in range.enumerate() {
            points[index] += vec3(
                (finger as f32 - 2.5) * 0.024,
                0.036 + joint as f32 * 0.031,
                0.,
            );
        }
    }
    let mut source = input::optical::HandSource::default();
    let mut joints = [xr::HandJointLocation::default(); xr::HAND_JOINT_COUNT];
    for (joint, p) in joints[1..].iter_mut().zip(points) {
        joint.location_flags = xr::SpaceLocationFlags::POSITION_VALID;
        joint.pose.position = xr::Vector3f {
            x: p.x,
            y: p.y,
            z: p.z,
        };
    }
    let parked = input::Hand {
        grip: Some(Mat4::from_translation(vec3(0.15, 0., -0.52)) * Mat4::from_rotation_x(0.9)),
        ..Default::default()
    };
    let mut right = parked;
    source.resolve(&mut right, Some(&joints));
    models.prepare(&[left, right], xr::Time::from_nanos(1));
    unsafe {
        let mut texture = 0;
        glGenTextures(1, &mut texture);
        glBindTexture(GL_TEXTURE_2D, texture);
        glTexImage2D(
            GL_TEXTURE_2D,
            0,
            GL_RGBA8 as i32,
            256,
            256,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            std::ptr::null(),
        );
        glBindTexture(GL_TEXTURE_2D, 0);
        let mut render = |models: &hands::Hands, index: usize, depth: f64| {
            let position = Vec3::X * [-0.032, 0.032][index];
            let eye = camera::EyeCamera {
                vp: Mat4::perspective_rh_gl(1.45, 1., 0.025, 80.)
                    * Mat4::from_translation(-position),
                position,
            };
            let mut pixels = vec![[0u8; 4]; 256 * 256];
            let mut solid_counts = [0; 2];
            target
                .render(
                    index,
                    texture,
                    xr::Extent2Di {
                        width: 256,
                        height: 256,
                    },
                    false,
                    |gl| {
                        glClearColor(0., 0., 0., 0.);
                        glClearDepth(depth);
                        glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
                        models.draw(gl, eye, hands::Pass::Solid);
                        // At the glass pass only the left (controller) hand may be present.
                        glReadPixels(
                            0,
                            0,
                            256,
                            256,
                            GL_RGBA,
                            GL_UNSIGNED_BYTE,
                            pixels.as_mut_ptr().cast(),
                        );
                        for (i, p) in pixels.iter().enumerate() {
                            if p[2] > 20 {
                                solid_counts[(i % 256) / 128] += 1;
                            }
                        }
                        models.draw(gl, eye, hands::Pass::Optical);
                        glReadPixels(
                            0,
                            0,
                            256,
                            256,
                            GL_RGBA,
                            GL_UNSIGNED_BYTE,
                            pixels.as_mut_ptr().cast(),
                        );
                        Ok(())
                    },
                )
                .unwrap();
            assert_eq!(glGetError(), GL_NO_ERROR);
            let mut counts = [0; 2];
            let mut translucent = 0;
            for (i, pixel) in pixels.iter().enumerate() {
                if pixel[2] > 20 {
                    let side = (i % 256) / 128;
                    counts[side] += 1;
                    if side == 0 {
                        assert_eq!(pixel[3], 255, "controller hand must be opaque");
                    } else if (1..255).contains(&pixel[3]) {
                        translucent += 1;
                    }
                }
            }
            assert!(
                translucent * 2 >= counts[1],
                "optical hand lost transparency"
            );
            assert_eq!(solid_counts, [counts[0], 0]);
            counts
        };
        for eye in 0..2 {
            let counts = render(&models, eye, 1.);
            assert!(counts.iter().all(|n| *n > 50), "eye {eye}: {counts:?}");
            assert_eq!(render(&models, eye, 0.), [0, 0]);
        }
        let mut lost = parked;
        source.resolve(&mut lost, None);
        models.prepare(&[left, lost], xr::Time::from_nanos(2));
        for eye in 0..2 {
            let counts = render(&models, eye, 1.);
            assert!(counts[0] > 50);
            assert_eq!(counts[1], 0);
        }
        models.prepare(&Default::default(), xr::Time::from_nanos(3));
        assert_eq!(render(&models, 0, 1.), [0, 0]);
        glDeleteTextures(1, &texture);
        models.destroy(target.gl());
    }
}
