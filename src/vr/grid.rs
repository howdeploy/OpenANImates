//! Worker-local calibration scene. No apartment assets or desktop GL handles.
use super::{input::Hand, Result};
use eframe::glow::{self, HasContext};
use glam::{vec3, Mat4, Vec3};

// Each marker is a unit cube transformed into world space, in metres.
fn markers(hand: &Hand, base: Vec3, mut emit: impl FnMut(Mat4, Vec3)) {
    let color = base.lerp(
        vec3(1., 0.9, 0.05),
        hand.trigger.unwrap_or_default().clamp(0., 1.),
    );
    if let Some(grip) = hand.grip {
        let mut marker = |offset, size, tint| {
            emit(
                grip * Mat4::from_translation(offset) * Mat4::from_scale(size),
                tint,
            )
        };
        marker(Vec3::ZERO, vec3(0.07, 0.05, 0.12), color);
        // A runtime can bind the click independently of the two axes.
        let clicked = hand.stick_click == Some(true);
        if hand.stick.is_some() || clicked {
            let stick = hand.stick.unwrap_or_default();
            marker(
                vec3(stick.x * 0.024, 0.031, -stick.y * 0.024),
                Vec3::splat(0.016),
                if clicked { Vec3::Y } else { Vec3::ONE },
            );
        }
        // Three lights across the back edge, from left to right.
        for (x, pressed) in [
            (-0.022, hand.primary),
            (0., hand.secondary),
            (0.022, hand.menu),
        ] {
            if pressed == Some(true) {
                marker(vec3(x, 0.027, 0.047), Vec3::splat(0.014), Vec3::Y);
            }
        }
        if let Some(squeeze) = hand.squeeze.filter(|v| *v > 0.) {
            marker(
                vec3(0., 0.026, -0.047),
                vec3(0.06 * squeeze, 0.008, 0.012),
                Vec3::ONE,
            );
        }
    }
    if let Some(aim) = hand.aim {
        emit(
            aim * Mat4::from_translation(Vec3::NEG_Z) * Mat4::from_scale(vec3(0.005, 0.005, 2.)),
            color,
        );
    }
}

pub(super) struct Grid {
    program: glow::Program,
    vp: glow::UniformLocation,
    model: glow::UniformLocation,
    color: glow::UniformLocation,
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
            let uniform = |name| {
                gl.get_uniform_location(program, name)
                    .ok_or_else(|| format!("Grid uniform {name} missing"))
            };
            Ok(Self {
                program,
                vp: uniform("vp")?,
                model: uniform("markerModel")?,
                color: uniform("markerColor")?,
                vao: gl.create_vertex_array()?,
            })
        };
        let result = build();
        if result.is_err() {
            gl.delete_program(program);
        }
        result
    }

    pub(super) unsafe fn draw(&self, gl: &glow::Context, vp: Mat4, hands: &[Hand; 2]) {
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
        for (hand, base) in hands.iter().zip([vec3(0.02, 0.8, 1.), vec3(1., 0.1, 0.52)]) {
            markers(hand, base, |model, color| {
                gl.uniform_matrix_4_f32_slice(Some(&self.model), false, &model.to_cols_array());
                gl.uniform_3_f32(Some(&self.color), color.x, color.y, color.z);
                gl.draw_arrays(glow::TRIANGLES, 42, 36);
            });
        }
        gl.bind_vertex_array(None);
        gl.use_program(None);
        gl.disable(glow::DEPTH_TEST);
    }

    pub(super) unsafe fn destroy(self, gl: &glow::Context) {
        gl.delete_vertex_array(self.vao);
        gl.delete_program(self.program);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(hand: Hand) -> Vec<(Mat4, Vec3)> {
        let mut boxes = Vec::new();
        markers(&hand, Vec3::Z, |model, color| boxes.push((model, color)));
        boxes
    }

    #[test]
    fn aim_only_starts_at_pose_and_extends_two_metres_forward() {
        let aim =
            Mat4::from_translation(Vec3::Y) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let ray = collect(Hand {
            aim: Some(aim),
            ..Hand::default()
        });
        assert_eq!(ray.len(), 1);
        assert!(ray[0]
            .0
            .transform_point3(Vec3::Z * 0.5)
            .abs_diff_eq(Vec3::Y, 1e-5));
        assert!(ray[0]
            .0
            .transform_point3(Vec3::NEG_Z * 0.5)
            .abs_diff_eq(vec3(-2., 1., 0.), 1e-5));
    }

    #[test]
    fn controls_follow_grip_and_disappear_without_it() {
        let mut hand = Hand {
            grip: Some(Mat4::from_translation(Vec3::X)),
            stick: Some(glam::Vec2::ONE),
            ..Hand::default()
        };
        let idle = collect(hand);
        assert_eq!(idle.len(), 2);
        assert_eq!(idle[0].1, Vec3::Z);
        assert!(idle[1]
            .0
            .transform_point3(Vec3::ZERO)
            .abs_diff_eq(vec3(1.024, 0.031, -0.024), 1e-5));
        hand.trigger = Some(1.);
        hand.stick_click = Some(true);
        hand.primary = Some(true);
        hand.squeeze = Some(0.5);
        let active = collect(hand);
        assert_eq!(active.len(), 4);
        assert_ne!(idle[0].1, active[0].1);
        assert_ne!(idle[1].1, active[1].1);
        hand.stick = None;
        let click_only = collect(hand);
        assert_eq!(click_only[1].1, Vec3::Y);
        assert!(click_only[1]
            .0
            .transform_point3(Vec3::ZERO)
            .abs_diff_eq(vec3(1., 0.031, 0.), 1e-5));
        hand.stick_click = Some(false);
        assert_eq!(collect(hand).len(), 3);
        hand.grip = None;
        assert!(collect(hand).is_empty());
    }
}
