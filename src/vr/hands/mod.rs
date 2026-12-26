//! Skinned hands live entirely on the XR worker. Prepare one pose per stereo pair.
mod rig;
mod thumb;

use super::{camera::EyeCamera, input::Hand, Result};
use eframe::glow::{self, HasContext};
use rig::Rig;

struct Mesh {
    vao: glow::VertexArray,
    vertices: glow::Buffer,
    indices: glow::Buffer,
    count: i32,
}

impl Mesh {
    unsafe fn upload(gl: &glow::Context, rig: &Rig) -> Result<Self> {
        let vao = gl.create_vertex_array()?;
        let vertices = gl
            .create_buffer()
            .inspect_err(|_| gl.delete_vertex_array(vao))?;
        let indices = gl.create_buffer().inspect_err(|_| {
            gl.delete_buffer(vertices);
            gl.delete_vertex_array(vao);
        })?;
        let mesh = Self {
            vao,
            vertices,
            indices,
            count: rig.indices.len() as i32,
        };
        gl.bind_vertex_array(Some(vao));
        // Both slices contain only tightly packed 32-bit primitives.
        let v = rig.vertices.as_slice();
        let i = rig.indices.as_slice();
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vertices));
        gl.buffer_data_u8_slice(
            glow::ARRAY_BUFFER,
            std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)),
            glow::STATIC_DRAW,
        );
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(indices));
        gl.buffer_data_u8_slice(
            glow::ELEMENT_ARRAY_BUFFER,
            std::slice::from_raw_parts(i.as_ptr().cast(), std::mem::size_of_val(i)),
            glow::STATIC_DRAW,
        );
        for (attr, size, offset) in [(0, 3, 0), (1, 3, 12), (2, 4, 24), (3, 4, 40)] {
            gl.enable_vertex_attrib_array(attr);
            gl.vertex_attrib_pointer_f32(attr, size, glow::FLOAT, false, 56, offset);
        }
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        let error = gl.get_error();
        if error != glow::NO_ERROR {
            mesh.destroy(gl);
            return Err(format!("OpenXR hand upload failed ({error:#x})").into());
        }
        Ok(mesh)
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        gl.delete_buffer(self.vertices);
        gl.delete_buffer(self.indices);
    }
}

struct Pose {
    bones: [[f32; 16]; 25],
    solid: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct ThumbSample {
    controller: Option<bool>,
    rest: Option<bool>,
    stick: Option<bool>,
    primary: Option<bool>,
    secondary: Option<bool>,
    clicks: [Option<bool>; 3],
    near: Option<bool>,
    selected: Option<thumb::Surface>,
}

#[derive(Default)]
struct Trace {
    time_ns: i64,
    current: [Option<ThumbSample>; 2],
    reported: [Option<ThumbSample>; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Pass {
    Solid,
    Optical,
}

pub(super) struct Hands {
    program: glow::Program,
    vp: glow::UniformLocation,
    eye: glow::UniformLocation,
    bones: glow::UniformLocation,
    solid: glow::UniformLocation,
    meshes: [Mesh; 2],
    rigs: [Rig; 2],
    motion: [rig::FingerMotion; 2],
    trace: Option<Trace>,
    poses: [Option<Pose>; 2],
}

impl Hands {
    pub(super) unsafe fn new(gl: &glow::Context) -> Result<Self> {
        let mut rigs = [Rig::load(0)?, Rig::load(1)?];
        let program = gl.create_program()?;
        let build = || -> Result<Self> {
            for (kind, source) in [
                (glow::VERTEX_SHADER, include_str!("skin.vert")),
                (glow::FRAGMENT_SHADER, include_str!("skin.frag")),
            ] {
                let shader = gl.create_shader(kind)?;
                gl.shader_source(shader, source);
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    let msg = gl.get_shader_info_log(shader);
                    gl.delete_shader(shader);
                    return Err(format!("OpenXR hand shader: {msg}").into());
                }
                gl.attach_shader(program, shader);
                gl.delete_shader(shader);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                return Err(
                    format!("OpenXR hand link: {}", gl.get_program_info_log(program)).into(),
                );
            }
            let uniform = |name| {
                gl.get_uniform_location(program, name)
                    .ok_or_else(|| format!("Missing hand uniform {name}"))
            };
            let vp = uniform("vp")?;
            let eye = uniform("eye")?;
            let bones = uniform("bones[0]")?;
            let solid = uniform("solid")?;
            let left = Mesh::upload(gl, &rigs[0])?;
            let right = match Mesh::upload(gl, &rigs[1]) {
                Ok(mesh) => mesh,
                Err(error) => {
                    left.destroy(gl);
                    return Err(error);
                }
            };
            for rig in &mut rigs {
                rig.vertices = Vec::new();
                rig.indices = Vec::new();
            }
            Ok(Self {
                program,
                vp,
                eye,
                bones,
                solid,
                meshes: [left, right],
                rigs,
                motion: Default::default(),
                trace: (std::env::var("OPENANIMATES_XR_TRACE_TOUCH").as_deref() == Ok("1"))
                    .then(Trace::default),
                poses: [None, None],
            })
        };
        build().inspect_err(|_| gl.delete_program(program))
    }

    pub(super) fn prepare(&mut self, hands: &[Hand; 2], time: super::xr::Time) {
        self.poses = std::array::from_fn(|i| {
            let hand = &hands[i];
            self.rigs[i]
                .pose_at(hand, &mut self.motion[i], time.as_nanos())
                .map(|skin| Pose {
                    bones: skin.bones.map(|matrix| matrix.to_cols_array()),
                    solid: skin.solid,
                })
        });
        if let Some(trace) = &mut self.trace {
            trace.time_ns = time.as_nanos();
            for (i, h) in hands.iter().enumerate() {
                trace.current[i] = Some(ThumbSample {
                    controller: self.poses[i].as_ref().map(|p| p.solid),
                    rest: h.touch.rest,
                    stick: h.touch.stick,
                    primary: h.touch.primary,
                    secondary: h.touch.secondary,
                    clicks: [h.primary, h.secondary, h.stick_click],
                    near: h.touch.thumb_near,
                    selected: self.motion[i].thumb.active,
                });
            }
        }
    }

    // Only changed sensor states, after the stereo frame is submitted.
    pub(super) fn report_touch(&mut self) {
        use std::io::Write;
        if let Some(trace) = &mut self.trace {
            for (i, side) in ["left", "right"].iter().enumerate() {
                if trace.current[i] != trace.reported[i] {
                    trace.reported[i] = trace.current[i];
                    if let Some(sample) = trace.current[i] {
                        let _ = writeln!(
                            std::io::stderr(),
                            "OpenXR: {} ns {side} {sample:?}",
                            trace.time_ns
                        );
                    }
                }
            }
        }
    }

    pub(super) unsafe fn draw(&self, gl: &glow::Context, eye: EyeCamera, pass: Pass) {
        if !self
            .poses
            .iter()
            .flatten()
            .any(|p| p.solid == (pass == Pass::Solid))
        {
            return;
        }
        gl.use_program(Some(self.program));
        gl.uniform_matrix_4_f32_slice(Some(&self.vp), false, &eye.vp.to_cols_array());
        gl.uniform_3_f32_slice(Some(&self.eye), &eye.position.to_array());
        gl.enable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::BLEND);
        gl.depth_func(glow::LEQUAL);
        gl.depth_mask(true);
        gl.color_mask(true, true, true, true);

        if pass == Pass::Solid {
            self.draw_meshes(gl, true);
        } else {
            // Resolve the nearest optical surface across both hands before tinting.
            gl.color_mask(false, false, false, false);
            self.draw_meshes(gl, false);
            gl.color_mask(true, true, true, true);
            gl.depth_mask(false);
            gl.depth_func(glow::EQUAL);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.draw_meshes(gl, false);
            gl.depth_mask(true);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::BLEND);
        }
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    unsafe fn draw_meshes(&self, gl: &glow::Context, solid: bool) {
        for (mesh, pose) in self.meshes.iter().zip(&self.poses) {
            let Some(pose) = pose else { continue };
            if pose.solid != solid {
                continue;
            }
            gl.uniform_1_i32(Some(&self.solid), i32::from(solid));
            gl.uniform_matrix_4_f32_slice(Some(&self.bones), false, pose.bones.as_flattened());
            gl.bind_vertex_array(Some(mesh.vao));
            gl.draw_elements(glow::TRIANGLES, mesh.count, glow::UNSIGNED_INT, 0);
        }
    }

    pub(super) unsafe fn destroy(self, gl: &glow::Context) {
        for mesh in self.meshes {
            mesh.destroy(gl);
        }
        gl.delete_program(self.program);
    }
}
