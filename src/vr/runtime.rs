//! One OpenXR frame per room update. Desktop and XR share GL texture storage.
use super::{pose, projection, Input, Pad};
use eframe::{
    egui, egui_glow,
    glow::{self, HasContext},
};
use glam::Mat4;
use openxr as xr;
use std::sync::Arc;

mod actions;
mod eye;
mod graphics;
mod timing;
pub(super) mod preview;
mod profiler;
use profiler::Stage;
use actions::Actions;
use eye::Eye;
use graphics::Graphics;
const STEREO: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;
type Session = xr::Session<xr::OpenGL>;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(super) struct Runtime {
    _audio: crate::ui::vr_audio::Session,
    instance: xr::Instance,
    session: Session,
    base: xr::Space,
    pub floor: bool,
    actions: Actions,
    trackers: [Option<xr::HandTracker>; 2],
    hand_source: bool,
    modes: [&'static str; 2],
    pinch: [[bool; 2]; 2],
    hands: super::hands::Renderer,
    running: bool,
    focused: bool,
    waiter: xr::FrameWaiter,
    stream: xr::FrameStream<xr::OpenGL>,
    pending: Option<xr::Time>,
    views: Vec<xr::View>,
    eyes: [Eye; 2],
    gl: Arc<glow::Context>,
    target: glow::Framebuffer,
    depth: glow::Renderbuffer,
    depth_size: [u32; 2],
    preview: preview::Cache,
    painter: egui_glow::Painter,
    pub ui: egui::Context,
    pub overlay: Option<super::Overlay>,
    timing: timing::Timing,
    profile: profiler::Profiler,
    pub(super) near_skin: bool,
    reported: bool,
    // Must outlive the session and both swapchains.
    graphics: Graphics,
}

impl Runtime {
    pub fn new(gl: Arc<glow::Context>, audio: crate::ui::vr_audio::Mode, scale: u32) -> Result<Self> {
        let entry = xr::Entry::linked(&())?;
        let supported = entry.enumerate_extensions()?;
        if !supported.khr_opengl_enable {
            return Err(
                "XR_KHR_opengl_enable unavailable. Try SteamVR as your OpenXR runtime.".into(),
            );
        }
        let mut extensions = xr::ExtensionSet::default();
        extensions.khr_opengl_enable = true;
        extensions.ext_hand_tracking = supported.ext_hand_tracking;
        extensions.ext_hand_tracking_data_source =
            supported.ext_hand_tracking && supported.ext_hand_tracking_data_source;
        let instance = entry.create_instance(
            &xr::ApplicationInfo {
                application_name: "OpenANImates",
                application_version: 1,
                engine_name: "OpenANImates",
                engine_version: 1,
                api_version: xr::Version::new(1, 0, 0),
            },
            &extensions,
            &[],
            &(),
        )?;
        eprintln!("OpenXR: {}", instance.properties()?.runtime_name);
        let system = match instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY) {
            Err(xr::sys::Result::ERROR_FORM_FACTOR_UNAVAILABLE) => {
                return Err("Headset unavailable. Connect PC VR, then press F9 to retry.".into())
            }
            other => other?,
        };
        let req = instance.graphics_requirements::<xr::OpenGL>(system)?;
        let graphics = Graphics::new(&gl, req.min_api_version_supported)?;
        let guard = graphics.bind()?;
        let (session, waiter, stream) = unsafe {
            let (h_dc, h_glrc) = graphics::current_handles()?;
            instance.create_session::<xr::OpenGL>(
                system,
                &xr::opengl::SessionCreateInfo::Windows { h_dc, h_glrc },
            )?
        };
        let actions = Actions::new(&instance, &session)?;
        let tracking = extensions.ext_hand_tracking
            && instance.supports_hand_tracking(system).unwrap_or(false);
        let trackers = [xr::Hand::LEFT, xr::Hand::RIGHT].map(|hand| {
            if tracking {
                if extensions.ext_hand_tracking_data_source {
                    if let Ok(tracker) = session.create_hand_tracker_with_data_sources(
                        hand,
                        &[xr::sys::HandTrackingDataSourceEXT::UNOBSTRUCTED],
                    ) {
                        return Some(tracker);
                    }
                }
                session
                    .create_hand_tracker(hand)
                    .map_err(|e| eprintln!("OpenXR: {hand:?} tracker failed: {e}"))
                    .ok()
            } else {
                None
            }
        });
        eprintln!(
            "OpenXR: hand trackers {:?}",
            trackers.each_ref().map(Option::is_some)
        );
        let floor = session
            .enumerate_reference_spaces()?
            .contains(&xr::ReferenceSpaceType::STAGE);
        let base = session.create_reference_space(
            if floor {
                xr::ReferenceSpaceType::STAGE
            } else {
                xr::ReferenceSpaceType::LOCAL
            },
            xr::Posef::IDENTITY,
        )?;
        let formats = session.enumerate_swapchain_formats()?;
        let format = [glow::SRGB8_ALPHA8, glow::RGBA8]
            .into_iter()
            .find(|f| formats.contains(f))
            .ok_or("No compatible OpenXR colour format")?;
        let config = instance.enumerate_view_configuration_views(system, STEREO)?;
        let [l, r] = config.as_slice() else {
            return Err("Expected two OpenXR views".into());
        };
        let eyes = [
            Eye::new(&session, l, format, scale)?,
            Eye::new(&session, r, format, scale)?,
        ];
        drop(guard);
        eprintln!("OpenXR: stereo swapchains ready");
        let hands = unsafe { super::hands::Renderer::new(&gl)? };
        let painter = egui_glow::Painter::new(gl.clone(), "", None, false)?;
        let target = unsafe { gl.create_framebuffer()? };
        let depth = unsafe { gl.create_renderbuffer()? };
        Ok(Self {
            _audio: crate::ui::vr_audio::Session::start(
                &instance.properties()?.runtime_name,
                audio,
            ),
            instance,
            session,
            base,
            floor,
            actions,
            trackers,
            hand_source: extensions.ext_hand_tracking_data_source,
            modes: ["idle"; 2],
            pinch: [[false; 2]; 2],
            hands,
            running: false,
            focused: false,
            waiter,
            stream,
            pending: None,
            views: Vec::new(),
            eyes,
            gl,
            target,
            depth,
            depth_size: [0; 2],
            preview: Default::default(),
            painter,
            ui: Default::default(),
            overlay: None,
            timing: Default::default(),
            profile: profiler::Profiler::new(),
            near_skin: std::env::var("OPENANIMATES_VR_NEAR_SKIN").as_deref() != Ok("0"),
            reported: false,
            graphics,
        })
    }

    pub fn pulse(&self, i: usize) {
        self.actions.pulse(&self.session, i);
    }
    fn discard(&mut self) -> xr::Result<()> {
        if let Some(time) = self.pending.take() {
            self.stream
                .end(time, xr::EnvironmentBlendMode::OPAQUE, &[])?;
        }
        Ok(())
    }

    pub fn begin(&mut self) -> Result<Option<(Mat4, Option<Input>)>> {
        let _guard = self.graphics.bind()?;
        self.discard()?;
        self.overlay = None;
        let mut events = xr::EventDataBuffer::new();
        while let Some(event) = self.instance.poll_event(&mut events)? {
            use xr::SessionState as S;
            match event {
                xr::Event::SessionStateChanged(e) => {
                    eprintln!("OpenXR: {:?}", e.state());
                    self.focused = e.state() == S::FOCUSED;
                    match e.state() {
                        S::READY => {
                            self.session.begin(STEREO)?;
                            self.running = true;
                        }
                        S::STOPPING => {
                            self.running = false;
                            self.session.end()?;
                        }
                        S::EXITING | S::LOSS_PENDING => return Err("OpenXR session closed".into()),
                        _ => (),
                    }
                }
                xr::Event::InstanceLossPending(_) => return Err("OpenXR runtime closed".into()),
                _ => (),
            }
        }
        if !self.running {
            return Ok(None);
        }
        let wait = std::time::Instant::now();
        let frame = self.waiter.wait()?;
        self.profile.begin(wait,frame.predicted_display_period.as_nanos(),self.focused && frame.should_render);
        let time = frame.predicted_display_time;
        self.timing.begin(
            frame.predicted_display_period.as_nanos(),
            self.focused && frame.should_render,
        );
        self.stream.begin()?;
        self.pending = Some(time);
        if !frame.should_render {
            self.discard()?;
            return Ok(None);
        }
        let (flags, views) = self.session.locate_views(STEREO, time, &self.base)?;
        use xr::ViewStateFlags as F;
        if views.len() != 2 || !flags.contains(F::POSITION_VALID | F::ORIENTATION_VALID) {
            self.discard()?;
            return Ok(None);
        }
        self.views = views;
        let mut head = pose(self.views[0].pose);
        head.w_axis = (head.w_axis + pose(self.views[1].pose).w_axis) * 0.5;
        let mut input = self
            .focused
            .then(|| self.actions.read(&self.session, &self.base, time))
            .transpose()?;
        if let Some(sample) = &mut input {
            sample.sample_ns = time.as_nanos();
            for (i, tracker) in self.trackers.iter().enumerate() {
                let Some(tracker) = tracker else { continue };
                // Link may retain the last controller pose after it is put down.
                // Prefer confirmed optical joints over that stale pose.
                let joints = if self.hand_source {
                    match self.base.locate_hand_joints_with_data_source(tracker, time) {
                        Ok(Some((j, xr::sys::HandTrackingDataSourceEXT::UNOBSTRUCTED))) => j,
                        _ => continue,
                    }
                } else {
                    if sample.pads[i].grip.is_some() {
                        continue;
                    }
                    let Ok(Some(j)) = self.base.locate_hand_joints(tracker, time) else {
                        continue;
                    };
                    j
                };
                if !joints[1..].iter().all(|j| {
                    j.location_flags
                        .contains(xr::SpaceLocationFlags::POSITION_VALID)
                }) {
                    continue;
                }
                let points = std::array::from_fn(|k| {
                    let p = joints[k + 1].pose.position;
                    glam::vec3(p.x, p.y, p.z)
                });
                if let Some(mut pad) = Pad::optical(points, super::SIDES[i].sign()) {
                    let [select, middle] = super::hands::pinches(&points, self.pinch[i]);
                    self.pinch[i] = [select, middle];
                    pad.press = select;
                    pad.middle = middle;
                    sample.pads[i] = pad;
                }
            }
            for (i, pad) in sample.pads.iter().enumerate() {
                let mode = if pad.joints.is_some() {
                    if self.hand_source {
                        "optical"
                    } else {
                        "joints"
                    }
                } else if pad.grip.is_some() {
                    "controller"
                } else {
                    "idle"
                };
                if self.modes[i] != mode {
                    eprintln!("OpenXR: {} hand -> {mode}", ["left", "right"][i]);
                    self.modes[i] = mode;
                }
                if pad.joints.is_none() {
                    self.pinch[i] = [false; 2];
                }
            }
        }
        self.profile.mark(Stage::Input);
        Ok(Some((head, input)))
    }

    pub fn rendering(&self) -> bool {
        self.pending.is_some()
    }

    pub fn render(
        &mut self,
        world: Mat4,
        hands: &[Option<super::hands::Bones>; 2],
        solid: [bool; 2],
        mirror: &mut super::Mirror,
        mut draw: impl FnMut(&glow::Context, Mat4, glam::Vec3),
    ) -> Result<()> {
        let Some(time) = self.pending else {
            return Ok(());
        };
        self.profile.mark(Stage::Prepare);
        let gl = &self.gl;
        // Restore the window's targets even if a swapchain fails mid-frame.
        unsafe {
            let read = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
            let write = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            let rb = gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING);
            let mut viewport = [0; 4];
            let mut scissor = [0; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
            gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut scissor);
            let clip = gl.is_enabled(glow::SCISSOR_TEST);
            let srgb = gl.is_enabled(glow::FRAMEBUFFER_SRGB);
            // The two swapchains are independent. Wait for both images in the
            // XR context, then enqueue both eyes together in the desktop context.
            let mut ready = 0;
            let result = (|| -> Result<()> {
                let mut indices = [0usize; 2];
                {
                    let _guard = self.graphics.bind()?;
                    for (eye, index) in self.eyes.iter_mut().zip(&mut indices) {
                        *index = eye.chain.acquire_image()? as usize;
                        eye.chain.wait_image(xr::Duration::INFINITE)?;
                        ready += 1;
                    }
                }
                self.profile.mark(Stage::Acquire);
                for (i, eye) in self.eyes.iter().enumerate() {
                    let index = indices[i];
                    let texture = glow::NativeTexture(
                        std::num::NonZeroU32::new(eye.textures[index])
                            .ok_or("Invalid OpenXR texture")?,
                    );
                    let [w, h] = eye.size.map(|v| v as i32);
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.target));
                    gl.framebuffer_texture_2d(
                        glow::FRAMEBUFFER,
                        glow::COLOR_ATTACHMENT0,
                        glow::TEXTURE_2D,
                        Some(texture),
                        0,
                    );
                    if self.depth_size != eye.size {
                        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(self.depth));
                        gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, w, h);
                        gl.framebuffer_renderbuffer(
                            glow::FRAMEBUFFER,
                            glow::DEPTH_ATTACHMENT,
                            glow::RENDERBUFFER,
                            Some(self.depth),
                        );
                        self.depth_size = eye.size;
                    }
                    if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE
                    {
                        return Err("Incomplete OpenXR framebuffer".into());
                    }
                    let timed = self.profile.start_eye(gl, i);
                    gl.viewport(0, 0, w, h);
                    gl.disable(glow::SCISSOR_TEST);
                    // The desktop shaders already emit display-referred colours.
                    gl.disable(glow::FRAMEBUFFER_SRGB);
                    gl.clear_color(0.44, 0.63, 0.77, 1.);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                    let camera = world * pose(self.views[i].pose);
                    let vp = projection(self.views[i].fov) * camera.inverse();
                    draw(gl, vp, camera.w_axis.truncate());
                    self.hands
                        .draw(gl, vp, camera.w_axis.truncate(), hands, solid);
                    if let Some(overlay) = &mut self.overlay {
                        overlay.draw(&mut self.painter, eye.size, vp, i);
                    }
                    if i == 1 {
                        mirror.capture(gl, self.target, [w, h]);
                    }
                    if timed { gl.end_query(glow::TIME_ELAPSED); }
                    self.profile.mark(if i == 0 { Stage::Left } else { Stage::Right });
                }
                Ok(())
            })();
            // The compositor must never see unfinished writes from a shared
            // context. One barrier covers both eyes, including the mirror copy.
            if ready > 0 {
                if self.graphics.owned {
                    gl.finish();
                } else {
                    gl.flush();
                }
            }
            self.profile.mark(Stage::Sync);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, read);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, write);
            gl.bind_renderbuffer(glow::RENDERBUFFER, rb);
            gl.viewport(viewport[0], viewport[1], viewport[2], viewport[3]);
            gl.scissor(scissor[0], scissor[1], scissor[2], scissor[3]);
            if clip {
                gl.enable(glow::SCISSOR_TEST);
            } else {
                gl.disable(glow::SCISSOR_TEST);
            }
            if srgb {
                gl.enable(glow::FRAMEBUFFER_SRGB);
            }
            if ready > 0 {
                let _guard = self.graphics.bind()?;
                let mut released = Ok(());
                for eye in self.eyes.iter_mut().take(ready) {
                    released = released.and(eye.chain.release_image());
                }
                released?;
            }
            result?;
        }
        let layers = [
            self.eyes[0].layer(&self.views[0]),
            self.eyes[1].layer(&self.views[1]),
        ];
        self.pending = None;
        let _guard = self.graphics.bind()?;
        self.stream.end(
            time,
            xr::EnvironmentBlendMode::OPAQUE,
            &[&xr::CompositionLayerProjection::new()
                .space(&self.base)
                .views(&layers)],
        )?;
        self.timing.submitted();
        self.profile.submitted();
        if !self.reported {
            eprintln!("OpenXR: first stereo frame submitted");
            self.reported = true;
        }
        Ok(())
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        let guard = self.graphics.bind();
        let _ = self.discard();
        if self.running {
            let _ = self.session.request_exit();
        }
        drop(guard);
        self.painter.destroy();
        unsafe {
            self.profile.destroy(&self.gl);
            self.hands.destroy(&self.gl);
            self.gl.delete_framebuffer(self.target);
            self.gl.delete_renderbuffer(self.depth);
        }
    }
}
