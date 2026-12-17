//! A private WGL drawable owned by the session thread. No eframe handles cross threads.
use super::{xr, Result};
use std::ptr::null_mut;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::HWND,
        Graphics::{
            Gdi::{GetDC, ReleaseDC, HDC},
            OpenGL::*,
        },
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, DispatchMessageW, PeekMessageW, MSG, PM_REMOVE,
            WS_POPUP,
        },
    },
};

pub(super) struct Graphics {
    window: HWND,
    dc: HDC,
    context: HGLRC,
}

impl Graphics {
    pub(super) fn new(min: xr::Version) -> Result<Self> {
        // The system STATIC class needs no application window procedure.
        unsafe {
            let window = CreateWindowExW(
                0,
                w!("STATIC"),
                w!("OpenANImates XR"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            if window.is_null() {
                return Err(std::io::Error::last_os_error().into());
            }
            let mut gl = Self {
                window,
                dc: GetDC(window),
                context: null_mut(),
            };
            if gl.dc.is_null() {
                return Err(std::io::Error::last_os_error().into());
            }
            let format = PIXELFORMATDESCRIPTOR {
                nSize: std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16,
                nVersion: 1,
                dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
                iPixelType: PFD_TYPE_RGBA,
                cColorBits: 32,
                cDepthBits: 24,
                ..Default::default()
            };
            let index = ChoosePixelFormat(gl.dc, &format);
            if index == 0 || SetPixelFormat(gl.dc, index, &format) == 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            gl.context = wglCreateContext(gl.dc);
            if gl.context.is_null() || wglMakeCurrent(gl.dc, gl.context) == 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            let (mut major, mut minor) = (0, 0);
            glGetIntegerv(0x821B, &mut major); // GL_MAJOR_VERSION
            glGetIntegerv(0x821C, &mut minor); // GL_MINOR_VERSION
            if (major, minor) < (min.major() as i32, min.minor() as i32) {
                // Some drivers expose only a legacy version until explicitly asked.
                let addr = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr().cast())
                    .filter(|f| !matches!(*f as usize as isize, -1..=3))
                    .ok_or_else(|| format!("OpenGL {major}.{minor} below {min}, WGL_ARB_create_context unavailable"))?;
                // WGL_ARB_create_context specifies this signature and attribute list.
                let create: unsafe extern "system" fn(HDC, HGLRC, *const i32) -> HGLRC =
                    std::mem::transmute(addr);
                let attrs = [0x2091, min.major() as i32, 0x2092, min.minor() as i32, 0];
                let upgraded = create(gl.dc, null_mut(), attrs.as_ptr());
                if upgraded.is_null() {
                    return Err(format!(
                        "Cannot create OpenGL {min}: {}",
                        std::io::Error::last_os_error()
                    )
                    .into());
                }
                if wglMakeCurrent(gl.dc, upgraded) == 0 {
                    let err = std::io::Error::last_os_error();
                    wglDeleteContext(upgraded);
                    return Err(err.into());
                }
                wglDeleteContext(gl.context);
                gl.context = upgraded;
                glGetIntegerv(0x821B, &mut major);
                glGetIntegerv(0x821C, &mut minor);
                if (major, minor) < (min.major() as i32, min.minor() as i32) {
                    return Err(format!("OpenGL {major}.{minor} below required {min}").into());
                }
            }
            Ok(gl)
        }
    }

    pub(super) fn binding(&self) -> xr::opengl::SessionCreateInfo {
        xr::opengl::SessionCreateInfo::Windows {
            h_dc: self.dc as isize,
            h_glrc: self.context as isize,
        }
    }

    pub(super) fn pump(&self) {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, self.window, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
        }
    }
}

impl Drop for Graphics {
    fn drop(&mut self) {
        unsafe {
            if !self.context.is_null() {
                if wglGetCurrentContext() == self.context {
                    wglMakeCurrent(null_mut(), null_mut());
                }
                wglDeleteContext(self.context);
            }
            if !self.dc.is_null() {
                ReleaseDC(self.window, self.dc);
            }
            DestroyWindow(self.window);
        }
    }
}
