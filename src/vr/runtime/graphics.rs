//! WGL context ownership, switching and restoration.
use super::{glow, xr, HasContext, Result};
#[link(name = "opengl32")]
extern "system" {
    fn wglGetCurrentDC() -> isize;
    fn wglGetCurrentContext() -> isize;
    fn wglGetProcAddress(name: *const u8) -> *const std::ffi::c_void;
    fn wglMakeCurrent(dc: isize, context: isize) -> i32;
    fn wglDeleteContext(context: isize) -> i32;
    fn glGetIntegerv(name: u32, value: *mut i32);
}

// glutin may request exactly 3.3 even on a 4.6 driver. Keep eframe's VAOs
// and FBOs on its original context, and share the XR swapchain textures.
pub(super) struct Graphics {
    dc: isize,
    context: isize,
    pub(super) owned: bool,
}

pub(super) struct Restore(isize, isize);
impl Drop for Restore {
    fn drop(&mut self) {
        unsafe {
            wglMakeCurrent(self.0, self.1);
        }
    }
}
impl Drop for Graphics {
    fn drop(&mut self) {
        if self.owned {
            unsafe {
                wglDeleteContext(self.context);
            }
        }
    }
}
impl Graphics {
    pub(super) fn bind(&self) -> Result<Option<Restore>> {
        unsafe {
            let previous = wglGetCurrentContext();
            if previous == self.context {
                return Ok(None);
            }
            let dc = wglGetCurrentDC();
            if wglMakeCurrent(self.dc, self.context) == 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            Ok(Some(Restore(dc, previous)))
        }
    }
    pub(super) fn new(gl: &glow::Context, min: xr::Version) -> Result<Self> {
        unsafe {
            let dc = wglGetCurrentDC();
            let desktop = wglGetCurrentContext();
            let v = gl.version();
            eprintln!("OpenXR: desktop GL {v:?}, required {min}");
            if dc == 0 || desktop == 0 || v.is_embedded {
                return Err("OpenXR requires desktop OpenGL (WGL)".into());
            }
            if (v.major, v.minor) >= (min.major() as u32, min.minor() as u32) {
                return Ok(Self {
                    dc,
                    context: desktop,
                    owned: false,
                });
            }
            let addr = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr().cast());
            if matches!(addr as isize, -1..=3) {
                return Err("WGL_ARB_create_context unavailable".into());
            }
            let create: unsafe extern "system" fn(isize, isize, *const i32) -> isize =
                std::mem::transmute(addr);
            // WGL_CONTEXT_MAJOR_VERSION_ARB, MINOR_VERSION_ARB, PROFILE_MASK_ARB (core).
            let attrs = [
                0x2091,
                min.major() as i32,
                0x2092,
                min.minor() as i32,
                0x9126,
                1,
                0,
            ];
            let context = create(dc, desktop, attrs.as_ptr());
            if context == 0 {
                return Err(format!(
                    "Cannot create shared OpenGL {min}: {}",
                    std::io::Error::last_os_error()
                )
                .into());
            }
            let graphics = Self {
                dc,
                context,
                owned: true,
            };
            let _guard = graphics.bind()?;
            let (mut major, mut minor) = (0, 0);
            glGetIntegerv(glow::MAJOR_VERSION, &mut major);
            glGetIntegerv(glow::MINOR_VERSION, &mut minor);
            eprintln!("OpenXR: shared GL {major}.{minor}");
            if (major, minor) < (min.major() as i32, min.minor() as i32) {
                return Err(format!("OpenGL {major}.{minor} below OpenXR minimum {min}").into());
            }
            Ok(graphics)
        }
    }
}

pub(super) fn current_handles() -> Result<(isize, isize)> {
    unsafe {
        let h_dc = wglGetCurrentDC();
        let h_glrc = wglGetCurrentContext();
        if h_dc == 0 || h_glrc == 0 {
            return Err("OpenXR requires desktop OpenGL (WGL)".into());
        }
        Ok((h_dc, h_glrc))
    }
}
