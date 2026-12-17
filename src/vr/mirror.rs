//! Copy the completed right eye before OpenXR takes its image back.
//! The window callback runs later, on the same desktop GL context.
use eframe::glow::{self, HasContext};

#[derive(Default)]
pub(in crate::ui::game) struct Mirror {
    buffer: Option<(glow::Framebuffer, glow::Renderbuffer, [i32; 2])>,
    failed: bool,
    pub ready: bool,
}

fn fit([w, h]: [i32; 2], [width, height]: [i32; 2]) -> [i32; 4] {
    let scale = (width as f32 / w as f32).min(height as f32 / h as f32);
    let dx = (width - (w as f32 * scale).round() as i32) / 2;
    let dy = (height - (h as f32 * scale).round() as i32) / 2;
    [dx, dy, width - dx, height - dy]
}

impl Mirror {
    unsafe fn allocate(&mut self, gl: &glow::Context, size: [i32; 2]) -> Result<(), String> {
        let fbo = gl.create_framebuffer()?;
        let rb = match gl.create_renderbuffer() {
            Ok(rb) => rb,
            Err(e) => {
                gl.delete_framebuffer(fbo);
                return Err(e);
            }
        };
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
        gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, size[0], size[1]);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(fbo));
        gl.framebuffer_renderbuffer(
            glow::DRAW_FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::RENDERBUFFER,
            Some(rb),
        );
        self.buffer = Some((fbo, rb, size));
        if gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
            self.destroy(gl);
            return Err("incomplete mirror framebuffer".into());
        }
        Ok(())
    }

    // Runtime restores the framebuffer, viewport and scissor after both eyes.
    pub unsafe fn capture(
        &mut self,
        gl: &glow::Context,
        source: glow::Framebuffer,
        size: [i32; 2],
    ) {
        if self.failed {
            return;
        }
        if self.buffer.is_none() {
            if let Err(e) = self.allocate(gl, size) {
                eprintln!("OpenXR: desktop mirror unavailable: {e}");
                self.failed = true;
                return;
            }
            eprintln!(
                "OpenXR: desktop mirror ready, right eye {}x{}",
                size[0], size[1]
            );
        }
        let Some((fbo, _, [w, h])) = self.buffer else {
            return;
        };
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::FRAMEBUFFER_SRGB);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(source));
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(fbo));
        gl.blit_framebuffer(
            0,
            0,
            size[0],
            size[1],
            0,
            0,
            w,
            h,
            glow::COLOR_BUFFER_BIT,
            glow::NEAREST,
        );
        self.ready = true;
    }

    pub unsafe fn present(&self, gl: &glow::Context, [x, y, width, height]: [i32; 4]) {
        let Some((fbo, _, size)) = self.buffer else {
            return;
        };
        let [l, b, r, t] = fit(size, [width, height]);
        let old = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let srgb = gl.is_enabled(glow::FRAMEBUFFER_SRGB);
        gl.disable(glow::FRAMEBUFFER_SRGB);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fbo));
        gl.blit_framebuffer(
            0,
            0,
            size[0],
            size[1],
            x + l,
            y + b,
            x + r,
            y + t,
            glow::COLOR_BUFFER_BIT,
            glow::LINEAR,
        );
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, old);
        if srgb {
            gl.enable(glow::FRAMEBUFFER_SRGB);
        }
    }

    pub unsafe fn destroy(&mut self, gl: &glow::Context) {
        if let Some((fbo, rb, _)) = self.buffer.take() {
            gl.delete_framebuffer(fbo);
            gl.delete_renderbuffer(rb);
        }
        self.ready = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_the_full_eye_in_landscape_and_portrait() {
        assert_eq!(fit([1000, 1200], [1920, 1080]), [510, 0, 1410, 1080]);
        assert_eq!(fit([1000, 1200], [500, 1000]), [0, 200, 500, 800]);
    }
}
