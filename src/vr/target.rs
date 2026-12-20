//! Stereo render target on the worker's private, current WGL context.
use super::{grid::Grid, input::Hand, xr, Result};
use eframe::glow::{self, HasContext};
use std::{io::Write, num::NonZeroU32, ptr};
use windows_sys::{
    core::w,
    Win32::{
        Graphics::OpenGL::{wglGetCurrentContext, wglGetProcAddress},
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
    },
};

pub(super) struct Target {
    gl: glow::Context,
    depth: [Option<(glow::Renderbuffer, xr::Extent2Di)>; 2],
    fbo: glow::NativeFramebuffer,
    failure: Option<(usize, u32, u32)>,
}

impl Target {
    pub(super) fn new() -> Result<Self> {
        // opengl32 is already linked. WGL only resolves extension / newer entry points.
        unsafe {
            let dll = GetModuleHandleW(w!("opengl32.dll"));
            if dll.is_null() || wglGetCurrentContext().is_null() {
                return Err("Missing current WGL context".into());
            }
            let gl = glow::Context::from_loader_function_cstr(|name| {
                let name = name.as_ptr().cast();
                wglGetProcAddress(name)
                    .filter(|f| !matches!(*f as usize as isize, -1..=3))
                    .or_else(|| GetProcAddress(dll, name))
                    .map_or(ptr::null(), |f| f as *const _)
            });
            let fbo = gl.create_framebuffer()?;
            Ok(Self {
                gl,
                fbo,
                depth: [None; 2],
                failure: None,
            })
        }
    }

    pub(super) fn gl(&self) -> &glow::Context {
        &self.gl
    }

    // Allocate before attaching the borrowed color texture. Eye sizes can differ.
    unsafe fn depth(&mut self, eye: usize, size: xr::Extent2Di) -> xr::Result<glow::Renderbuffer> {
        let gl = &self.gl;
        let slot = &mut self.depth[eye];
        if let Some((id, old)) = *slot {
            if old == size {
                return Ok(id);
            }
            gl.delete_renderbuffer(id);
            *slot = None;
        }
        let id = gl
            .create_renderbuffer()
            .map_err(|_| xr::sys::Result::ERROR_RUNTIME_FAILURE)?;
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(id));
        gl.renderbuffer_storage(
            glow::RENDERBUFFER,
            glow::DEPTH_COMPONENT24,
            size.width,
            size.height,
        );
        gl.bind_renderbuffer(glow::RENDERBUFFER, None);
        if gl.get_error() != glow::NO_ERROR {
            gl.delete_renderbuffer(id);
            return Err(xr::sys::Result::ERROR_RUNTIME_FAILURE);
        }
        *slot = Some((id, size));
        Ok(id)
    }

    pub(super) fn render(
        &mut self,
        eye: usize,
        texture: u32,
        extent: xr::Extent2Di,
        srgb: bool,
        draw: impl FnOnce(&glow::Context) -> xr::Result<()>,
    ) -> xr::Result<()> {
        let error = xr::sys::Result::ERROR_RUNTIME_FAILURE;
        let texture = glow::NativeTexture(NonZeroU32::new(texture).ok_or(error)?);
        let mut result = Ok(());
        // Only the acquired image is attached. No references survive release_image.
        unsafe {
            let depth = Some(self.depth(eye, extent)?);
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                depth,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(texture),
                0,
            );
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            if status == glow::FRAMEBUFFER_COMPLETE {
                gl.viewport(0, 0, extent.width, extent.height);
                gl.disable(glow::SCISSOR_TEST);
                gl.color_mask(true, true, true, true);
                if srgb {
                    gl.enable(glow::FRAMEBUFFER_SRGB)
                } else {
                    gl.disable(glow::FRAMEBUFFER_SRGB)
                }
                gl.depth_mask(true);
                result = draw(gl);
                // Shadow and postprocessing passes may have rebound both targets.
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            }
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                None,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                None,
                0,
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.flush();
            let code = gl.get_error();
            if code != glow::NO_ERROR || status != glow::FRAMEBUFFER_COMPLETE {
                self.failure = Some((eye, code, status));
                return Err(error);
            }
        }
        result
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // Wait for outstanding writes before destroying the runtime's swapchains.
        unsafe {
            self.gl.finish();
            for (depth, _) in self.depth.into_iter().flatten() {
                self.gl.delete_renderbuffer(depth);
            }
            self.gl.delete_framebuffer(self.fbo);
        }
        if let Some((eye, code, status)) = self.failure {
            let _ = writeln!(
                std::io::stderr(),
                "OpenXR: eye {eye}, GL error {code:#x}, framebuffer status {status:#x}"
            );
        }
    }
}

pub(super) enum Diagnostic {
    Grid(Grid),
    Colors,
}
impl Diagnostic {
    pub(super) fn new(target: &Target, grid: bool) -> Result<Self> {
        if grid {
            Ok(Self::Grid(unsafe { Grid::new(target.gl())? }))
        } else {
            Ok(Self::Colors)
        }
    }
    pub(super) fn draw(&self, gl: &glow::Context, eye: usize, vp: glam::Mat4, hands: &[Hand; 2]) {
        unsafe {
            match self {
                Self::Grid(grid) => grid.draw(gl, vp, hands),
                Self::Colors => {
                    if eye == 0 {
                        gl.clear_color(0.02, 0.12, 0.24, 1.0)
                    } else {
                        gl.clear_color(0.24, 0.09, 0.02, 1.0)
                    }
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
            }
        }
    }
    pub(super) fn destroy(self, gl: &glow::Context) {
        if let Self::Grid(grid) = self {
            unsafe { grid.destroy(gl) }
        }
    }
}
