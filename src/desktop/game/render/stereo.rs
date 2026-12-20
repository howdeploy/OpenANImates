//! The desktop publishes only CPU data. The XR worker owns every GL object here.
use super::{
    egui, glow, interior, surface_gl, Arc, Camera, Frame, HasContext, Mat4, Pipeline, PreparedRoom,
    Update, Vec3,
};

use glam::Vec2;
use super::super::walkability::Obstacles;

pub(super) struct Masks {
    anchors: [Vec3; 2],
    sizes: [Vec2; 2],
}

impl Masks {
    pub(super) fn new(model: &super::Model, transform: Mat4) -> Option<Self> {
        // The same uniform avatar scale applies to both dimensions of each bar.
        let anchors = model.censor?.map(|p| transform.transform_point3(p));
        let scale = transform.x_axis.truncate().length();
        let sizes = model
            .censor_sizes
            .unwrap_or(super::DEFAULT_CENSOR_SIZES)
            .map(|size| Vec2::from(size) * scale);
        Some(Self { anchors, sizes })
    }

    fn rectangles(&self, vp: Mat4, extent: Vec2) -> impl Iterator<Item = [i32; 4]> {
        // Remove the asymmetric frustum offset from scale only. The projected
        // anchor still uses the full per-eye matrix, including stereo disparity.
        let forward = vp.row(3).truncate().normalize();
        let axis = |i| {
            let row = vp.row(i).truncate();
            row - forward * row.dot(forward)
        };
        let (x, y) = (axis(0), axis(1));
        let focal = Vec2::new(x.length(), y.length()) * extent * 0.5;
        // Bound the rolled bar conservatively when the wearer tilts their head.
        let up = Vec2::new(x.normalize().y, y.normalize().y)
            .abs()
            .try_normalize()
            .unwrap_or(Vec2::Y);
        self.anchors
            .into_iter()
            .zip(self.sizes)
            .filter_map(move |(anchor, size)| {
                let clip = vp * anchor.extend(1.);
                if clip.w <= 0. || !clip.is_finite() {
                    return None;
                }
                let center = (clip.truncate().truncate() / clip.w + Vec2::ONE) * extent * 0.5;
                let rolled = size * up.y + Vec2::new(size.y, size.x) * up.x;
                let half = rolled.max(size) * focal * (0.5 / clip.w);
                // Scissor coordinates have a bottom-left origin. Round outwards.
                let lo = (center - half).floor().clamp(Vec2::ZERO, extent).as_ivec2();
                let hi = (center + half).ceil().clamp(Vec2::ZERO, extent).as_ivec2();
                (hi.x > lo.x && hi.y > lo.y).then_some([lo.x, lo.y, hi.x - lo.x, hi.y - lo.y])
            })
    }

    unsafe fn draw(&self, gl: &glow::Context, vp: Mat4, extent: Vec2) {
        let mut bars = self.rectangles(vp, extent).peekable();
        if bars.peek().is_none() {
            return;
        }
        let enabled = gl.is_enabled(glow::SCISSOR_TEST);
        let mut old = [0; 4];
        gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut old);
        let [r, g, b, a] = gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
        gl.color_mask(true, true, true, true);
        gl.enable(glow::SCISSOR_TEST);
        for [x, y, w, h] in bars {
            gl.scissor(x, y, w, h);
            // Clear just color attachment zero, preserving depth and clear color.
            gl.clear_buffer_f32_slice(glow::COLOR, 0, &[0., 0., 0., 1.]);
        }
        gl.scissor(old[0], old[1], old[2], old[3]);
        if !enabled {
            gl.disable(glow::SCISSOR_TEST);
        }
        gl.color_mask(r, g, b, a);
    }
}

pub(in crate::ui::game) struct VrSnapshot {
    pub(super) masks: Option<Masks>,
    pub(super) frame: Arc<Frame>,
    pub(super) actor: Option<(Arc<surface_gl::Geometry>, Arc<surface_gl::Assets>)>,
    pub(in crate::ui::game) obstacles: Obstacles,
    pub(super) spawn: (Vec3, f32),
    pub(super) mist: bool,
    pub(super) visible_wings: u8,
}

impl VrSnapshot {
    pub(in crate::ui::game) fn spawn(&self) -> (Vec3, f32) {
        self.spawn
    }
}

pub(in crate::ui::game) struct VrRenderer {
    pipe: Pipeline,
    actor: surface_gl::Renderer,
    prepared: Option<PreparedRoom>,
}

impl VrRenderer {
    // All methods require the same current XR context, including destruction.
    pub(in crate::ui::game) unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let mut pipe = Pipeline::default();
        pipe.install(gl, Update::embedded()?)?;
        let actor = match surface_gl::Renderer::new_eye(gl) {
            Ok(actor) => actor,
            Err(error) => {
                pipe.destroy(gl);
                return Err(error);
            }
        };
        Ok(Self {
            pipe,
            actor,
            prepared: None,
        })
    }

    // The target already binds a full-size color/depth FBO with sRGB conversion off.
    // The desktop shaders supply display-encoded colors.
    pub(in crate::ui::game) unsafe fn draw(
        &mut self,
        gl: &glow::Context,
        snapshot: &VrSnapshot,
        vp: Mat4,
        eye: Vec3,
        [width, height]: [i32; 2],
        index: usize,
        draw_solid: impl Fn(),
        draw_optical: impl FnOnce(),
    ) -> Result<(), String> {
        let prepared = match index {
            0 => None,
            1 => Some(self.prepared.take().ok_or("Missing left eye room pass")?),
            _ => return Err("Invalid stereo eye".into()),
        };
        self.prepared = None;
        let frame = &snapshot.frame;
        let visible_wings = snapshot.visible_wings;
        let wet = visible_wings & interior::SUDS != 0;
        let camera = Camera {
            matrix: vp,
            eye,
            visible_wings,
            show_avatar: true,
        };
        gl.viewport(0, 0, width, height);
        gl.clear_color(112. / 255., 160. / 255., 197. / 255., 1.);
        gl.clear(glow::COLOR_BUFFER_BIT);
        let mut draw_room = |depth| {
            let atlas =
                self.pipe
                    .draw_layers(gl, frame, camera, depth, prepared, Some(&draw_solid));
            if index == 0 {
                self.prepared = Some(PreparedRoom { atlas });
            }
            atlas
        };
        if let Some((geometry, assets)) = &snapshot.actor {
            let rect = egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width as f32, height as f32),
            );
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE_MINUS_DST_ALPHA,
                glow::ONE,
            );
            self.actor
                .draw_eye(gl, geometry, assets, rect, vp, &mut draw_room, index)?;
        } else {
            draw_room(None);
        }
        // Translucent hands need the completed room and avatar behind them.
        gl.viewport(0, 0, width, height);
        draw_optical();
        // Keep water and smoke over the actor without drawing desktop body geometry.
        if wet || snapshot.mist {
            gl.viewport(0, 0, width, height);
            self.pipe.draw_player(gl, false, wet, snapshot.mist);
        }
        if let Some(masks) = &snapshot.masks {
            masks.draw(gl, vp, Vec2::new(width as f32, height as f32));
        }
        Ok(())
    }

    pub(in crate::ui::game) unsafe fn destroy(self, gl: &glow::Context) {
        self.actor.destroy(gl);
        self.pipe.destroy(gl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asymmetric_eye_masks_preserve_scale_offset_and_clip_to_target() {
        let masks = Masks {
            anchors: [Vec3::new(0., 0., -2.), Vec3::Z],
            sizes: [Vec2::new(0.5, 0.25); 2],
        };
        let mut vp = Mat4::perspective_rh_gl(std::f32::consts::FRAC_PI_2, 1., 0.1, 80.);
        // Exact scales keep the outward pixel rounding deterministic.
        vp.x_axis.x = 1.;
        vp.y_axis.y = 2.;
        vp.z_axis.y = -0.5;
        for (off, expected) in [
            (0.25, [160, 176, 64, 32]),
            (-0.25, [288, 176, 64, 32]),
            (1., [0, 176, 32, 32]),
        ] {
            vp.z_axis.x = off;
            let rects: Vec<_> = masks.rectangles(vp, Vec2::new(512., 256.)).collect();
            assert_eq!(rects, [expected]);
        }
    }
}
