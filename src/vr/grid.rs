//! Worker-local calibration scene. No apartment assets or desktop GL handles.
use super::Result;
use eframe::glow::{self, HasContext};
use glam::Mat4;

pub(super) struct Grid {
    program: glow::Program,
    vp: glow::UniformLocation,
    vao: glow::VertexArray,
}

impl Grid {
    pub(super) unsafe fn new(gl: &glow::Context) -> Result<Self> {
        let program = gl.create_program()?;
        let build = || -> Result<Self> {
            for (kind, src) in [
                (glow::VERTEX_SHADER, include_str!("grid.vert")),
                (glow::FRAGMENT_SHADER, include_str!("grid.frag")),
            ] {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, src);
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    let msg = gl.get_shader_info_log(shader);
                    gl.delete_shader(shader);
                    return Err(format!("OpenXR grid shader: {msg}").into());
                }
                gl.attach_shader(program, shader);
                gl.delete_shader(shader);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                return Err(
                    format!("OpenXR grid link: {}", gl.get_program_info_log(program)).into(),
                );
            }
            let vp = gl
                .get_uniform_location(program, "vp")
                .ok_or("Grid projection uniform missing")?;
            Ok(Self {
                program,
                vp,
                vao: gl.create_vertex_array()?,
            })
        };
        let result = build();
        if result.is_err() {
            gl.delete_program(program);
        }
        result
    }

    pub(super) unsafe fn draw(&self, gl: &glow::Context, vp: Mat4) {
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LESS);
        gl.depth_mask(true);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::BLEND);
        gl.clear_color(0.06, 0.105, 0.17, 1.);
        gl.clear(glow::DEPTH_BUFFER_BIT | glow::COLOR_BUFFER_BIT);
        gl.use_program(Some(self.program));
        gl.uniform_matrix_4_f32_slice(Some(&self.vp), false, &vp.to_cols_array());
        gl.bind_vertex_array(Some(self.vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.draw_arrays_instanced(glow::TRIANGLES, 6, 36, 3);
        gl.bind_vertex_array(None);
        gl.use_program(None);
        gl.disable(glow::DEPTH_TEST);
    }

    pub(super) unsafe fn destroy(self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        gl.delete_program(self.program);
    }
}
