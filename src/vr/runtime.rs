use super::{
    camera::{Camera, EyeCamera},
    frame::FrameTarget,
    graphics::Graphics,
    input::{Controllers, Hand, Optical},
    lifecycle::{Backend, Event},
    locomotion::Turn,
    player_rig::Navigation,
    scene::Scene,
    swapchain::Stereo,
    tracking::{HeadPose, Tracking},
    xr, FrameReader, Result,
};

const STEREO: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;

pub(super) struct Runtime {
    blend: xr::EnvironmentBlendMode,
    submitted_stereo: bool,
    waiter: xr::FrameWaiter,
    stream: xr::FrameStream<xr::OpenGL>,
    camera: Camera,
    turn: Turn,
    scene: Scene,
    stereo: Stereo,
    tracking: Tracking,
    controllers: Controllers,
    session: xr::Session<xr::OpenGL>,
    instance: xr::Instance,
    // Rust drops fields in declaration order. Keep WGL alive through xrDestroySession.
    graphics: Graphics,
}

impl Runtime {
    pub(super) fn new(frames: FrameReader) -> Result<Self> {
        let entry = xr::Entry::linked(&())?;
        let supported = entry.enumerate_extensions()?;
        if !supported.khr_opengl_enable {
            return Err("Runtime lacks XR_KHR_opengl_enable".into());
        }
        let mut extensions = xr::ExtensionSet::default();
        extensions.khr_opengl_enable = true;
        extensions.meta_touch_controller_plus = supported.meta_touch_controller_plus;
        let apartment = frames.enabled();
        if apartment {
            Optical::enable(&supported, &mut extensions);
        }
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
        let system = match instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY) {
            Err(xr::sys::Result::ERROR_FORM_FACTOR_UNAVAILABLE) => {
                return Err("Connect a PC VR headset and press F9 to retry".into())
            }
            other => other?,
        };
        let modes = instance.enumerate_environment_blend_modes(system, STEREO)?;
        let blend = modes
            .iter()
            .copied()
            .find(|m| *m == xr::EnvironmentBlendMode::OPAQUE)
            .or_else(|| modes.first().copied())
            .ok_or("No stereo blend mode")?;
        let req = instance.graphics_requirements::<xr::OpenGL>(system)?;
        let colors = std::env::var("OPENANIMATES_XR_COLORS").as_deref() == Ok("1");
        let min = req.min_api_version_supported;
        let graphics = Graphics::new(if !colors && (min.major(), min.minor()) < (3, 3) {
            xr::Version::new(3, 3, 0)
        } else {
            min
        })?;
        // The session is dropped before its thread-local WGL binding.
        let (session, waiter, stream) =
            unsafe { instance.create_session::<xr::OpenGL>(system, &graphics.binding())? };
        let config = instance.enumerate_view_configuration_views(system, STEREO)?;
        let stereo = Stereo::new(&session, &config)?;
        let tracking = Tracking::new(&session)?;
        let scene = Scene::new(frames, colors)?;
        let optical = apartment
            .then(|| Optical::new(&session, system, &extensions))
            .transpose()?;
        let controllers = Controllers::new(&session, scene.is_grid(), optical)?;
        Ok(Self {
            blend,
            submitted_stereo: false,
            waiter,
            stream,
            camera: Camera::default(),
            turn: Turn::configured(),
            scene,
            stereo,
            tracking,
            controllers,
            session,
            instance,
            graphics,
        })
    }
}
impl Backend for Runtime {
    type Error = xr::sys::Result;
    fn poll(&mut self) -> std::result::Result<Option<Event>, Self::Error> {
        self.graphics.pump();
        let mut buffer = xr::EventDataBuffer::new();
        while let Some(event) = self.instance.poll_event(&mut buffer)? {
            use xr::SessionState as S;
            match event {
                xr::Event::ReferenceSpaceChangePending(e)
                    if self.scene.uses_camera()
                        && e.reference_space_type() == self.tracking.origin() =>
                {
                    self.camera.recenter(e.change_time())
                }
                xr::Event::InstanceLossPending(_) => return Ok(Some(Event::Lost)),
                xr::Event::SessionStateChanged(e) => {
                    use std::io::Write;
                    let _ = writeln!(std::io::stderr(), "OpenXR: {:?}", e.state());
                    if e.state() != S::FOCUSED {
                        self.camera.suspend();
                    }
                    self.controllers.focus(e.state() == S::FOCUSED);
                    match e.state() {
                        S::READY => return Ok(Some(Event::Ready)),
                        S::STOPPING => return Ok(Some(Event::Stopping)),
                        S::EXITING | S::LOSS_PENDING => return Ok(Some(Event::Lost)),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        Ok(None)
    }
    fn begin(&mut self) -> std::result::Result<(), Self::Error> {
        self.session.begin(STEREO).map(|_| ())
    }
    fn end(&mut self) -> std::result::Result<(), Self::Error> {
        self.session.end().map(|_| ())
    }
    fn request_exit(&mut self) -> std::result::Result<(), Self::Error> {
        self.camera.suspend();
        self.controllers.shutdown();
        self.session.request_exit()
    }
    fn frame(&mut self) -> std::result::Result<(), Self::Error> {
        let frame = self.waiter.wait()?;
        let result = self.submit_frame(frame.predicted_display_time, frame.should_render);
        self.controllers.report_feedback_errors();
        self.scene.report_touch();
        result
    }
}

impl FrameTarget for Runtime {
    fn begin_frame(&mut self) -> xr::Result<()> {
        self.stream.begin()
    }

    fn sample_input(&mut self, time: xr::Time, render: bool) -> xr::Result<[Hand; 2]> {
        self.controllers
            .sample(&self.session, self.tracking.base(), time, render)
    }

    fn sample_head(&mut self, time: xr::Time) -> xr::Result<Option<HeadPose>> {
        self.tracking.sample(time)
    }

    fn draw_views(
        &mut self,
        time: xr::Time,
        hands: [Hand; 2],
    ) -> xr::Result<Option<[xr::View; 2]>> {
        let Some(spawn) = self.scene.prepare() else {
            return Ok(None);
        };
        let (flags, views) = self
            .session
            .locate_views(STEREO, time, self.tracking.base())?;
        let Some(views) = super::swapchain::valid_views(flags, &views) else {
            return Ok(None);
        };
        let floor = self.tracking.origin() == xr::ReferenceSpaceType::STAGE;
        let (pair, world) = if self.scene.uses_camera() {
            use xr::ViewStateFlags as F;
            let navigation = self.scene.navigation().map(|floor| Navigation {
                hands: &hands,
                mode: self.turn,
                tracked: flags.contains(F::POSITION_TRACKED | F::ORIENTATION_TRACKED),
                floor,
            });
            let Some(vp) = self.camera.eyes(&views, time, floor, spawn, navigation) else {
                return Ok(None);
            };
            vp
        } else {
            (
                [EyeCamera {
                    vp: glam::Mat4::IDENTITY,
                    position: glam::Vec3::ZERO,
                }; 2],
                glam::Mat4::IDENTITY,
            )
        };
        let hands = hands.map(|hand| hand.in_world(world));
        self.scene.prepare_hands(&hands, time);
        self.stereo.draw(|eye, texture, extent, srgb| {
            self.scene
                .draw(eye, texture, extent, srgb, pair[eye], &hands)
        })?;
        Ok(Some(views))
    }

    fn end_frame(&mut self, time: xr::Time, views: Option<[xr::View; 2]>) -> xr::Result<()> {
        let Some(views) = views else {
            self.camera.suspend();
            return self.stream.end(time, self.blend, &[]);
        };
        let eyes = self.stereo.layers(&views);
        let layer = xr::CompositionLayerProjection::new()
            .space(self.tracking.base())
            .views(&eyes);
        self.stream.end(time, self.blend, &[&layer])?;
        if !self.submitted_stereo {
            use std::io::Write;
            self.submitted_stereo = true;
            let _ = writeln!(
                std::io::stderr(),
                "OpenXR: first stereo projection submitted"
            );
        }
        Ok(())
    }

    fn trace_head(&mut self, time: xr::Time, pose: Option<HeadPose>) {
        self.tracking.trace(time, pose);
    }
}
