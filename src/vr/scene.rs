//! The XR thread owns the target and all rendering resources. Only the CPU
//! snapshot crosses threads, and it cannot change between the two eye draws.
use super::{
    super::render::{VrRenderer, VrSnapshot},
    camera::EyeCamera,
    hands::{Hands, Pass},
    input::Hand,
    target::{Diagnostic, Target},
    xr, FrameReader, Result,
};
use glam::{Mat4, Quat, Vec3};
use std::{io::Write, sync::Arc};

use super::{
    super::walkability::{self, Obstacles, Walker},
    player_rig::Floor,
};

impl Floor for Obstacles {
    fn is_clear(&self, point: Vec3) -> bool {
        walkability::is_clear(point, self.0.iter().copied())
    }
    fn allows_step(&self, from: Vec3, to: Vec3) -> bool {
        walkability::permits(from, to, self.0.iter().copied(), Walker::Vr)
    }
    fn allows_return(&self, from: Vec3, to: Vec3) -> bool {
        walkability::permits(from, to, self.0.iter().copied(), Walker::Return)
    }
}

enum Content {
    Apartment {
        renderer: Box<VrRenderer>,
        models: Box<Hands>,
        frames: FrameReader,
        current: Option<Arc<VrSnapshot>>,
    },
    Check(Diagnostic),
}

pub(super) struct Scene {
    target: Target,
    content: Option<Content>,
    spawn: Option<Mat4>,
    failure: Option<String>,
}

impl Scene {
    pub(super) fn new(frames: FrameReader, colors: bool) -> Result<Self> {
        let target = Target::new()?;
        let content = if frames.enabled() {
            let renderer = unsafe { VrRenderer::new(target.gl())? };
            let models = match unsafe { Hands::new(target.gl()) } {
                Ok(models) => models,
                Err(error) => {
                    unsafe { renderer.destroy(target.gl()) };
                    return Err(error);
                }
            };
            Content::Apartment {
                models: Box::new(models),
                renderer: Box::new(renderer),
                frames,
                current: None,
            }
        } else {
            Content::Check(Diagnostic::new(&target, !colors)?)
        };
        Ok(Self {
            target,
            content: Some(content),
            spawn: None,
            failure: None,
        })
    }

    pub(super) fn is_grid(&self) -> bool {
        matches!(self.content, Some(Content::Check(Diagnostic::Grid(_))))
    }

    pub(super) fn uses_camera(&self) -> bool {
        !matches!(self.content, Some(Content::Check(Diagnostic::Colors)))
    }

    // Fix the XR origin once, independent of subsequent desktop camera motion.
    pub(super) fn prepare(&mut self) -> Option<Mat4> {
        match self.content.as_mut()? {
            Content::Apartment {
                frames, current, ..
            } => {
                *current = frames.latest();
                let snapshot = current.as_ref()?;
                Some(*self.spawn.get_or_insert_with(|| {
                    let (eye, yaw) = snapshot.spawn();
                    Mat4::from_rotation_translation(
                        Quat::from_rotation_y(yaw),
                        Vec3::new(eye.x, 0., eye.z),
                    )
                }))
            }
            Content::Check(_) => Some(Mat4::IDENTITY),
        }
    }

    pub(super) fn navigation(&self) -> Option<&dyn Floor> {
        match self.content.as_ref()? {
            Content::Apartment { current, .. } => Some(&current.as_ref()?.obstacles),
            Content::Check(_) => None,
        }
    }

    pub(super) fn report_touch(&mut self) {
        if let Some(Content::Apartment { models, .. }) = &mut self.content {
            models.report_touch();
        }
    }

    pub(super) fn prepare_hands(&mut self, hands: &[Hand; 2], time: xr::Time) {
        if let Some(Content::Apartment { models, .. }) = &mut self.content {
            models.prepare(hands, time);
        }
    }

    pub(super) fn draw(
        &mut self,
        index: usize,
        texture: u32,
        extent: xr::Extent2Di,
        srgb: bool,
        eye: EyeCamera,
        hands: &[Hand; 2],
    ) -> xr::Result<()> {
        let error = xr::sys::Result::ERROR_RUNTIME_FAILURE;
        let content = self.content.as_mut().ok_or(error)?;
        // Room shaders already produce display-encoded colors.
        let encode = srgb && matches!(content, Content::Check(_));
        self.target.render(index, texture, extent, encode, |gl| {
            match content {
                Content::Apartment {
                    renderer,
                    models,
                    current,
                    ..
                } => {
                    let snapshot = current.as_ref().ok_or(error)?;
                    unsafe {
                        renderer.draw(
                            gl,
                            snapshot,
                            eye.vp,
                            eye.position,
                            [extent.width, extent.height],
                            index,
                            || models.draw(gl, eye, Pass::Solid),
                            || models.draw(gl, eye, Pass::Optical),
                        )
                    }
                    .map_err(|msg| {
                        self.failure = Some(msg);
                        error
                    })?;
                }
                Content::Check(diagnostic) => diagnostic.draw(gl, index, eye.vp, hands),
            }
            Ok(())
        })
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let gl = self.target.gl();
        // Runtime drops Scene before the chains, session and WGL context.
        match self.content.take() {
            Some(Content::Apartment {
                renderer, models, ..
            }) => unsafe {
                models.destroy(gl);
                renderer.destroy(gl)
            },
            Some(Content::Check(diagnostic)) => diagnostic.destroy(gl),
            None => {}
        }
        if let Some(message) = &self.failure {
            let _ = writeln!(std::io::stderr(), "OpenXR: room draw failed: {message}");
        }
    }
}
