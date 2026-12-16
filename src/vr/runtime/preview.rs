//! Cache the cutaway on the GPU. Use the first eye's cleared target as scratch
//! before either eye is painted. The overlay painter owns the texture.
use super::{
    egui,
    glow::{self, HasContext},
    Mat4, Runtime,
};
use crate::{profile::DecorSettings, ui::game::decor::Decor};
use glam::Vec3;
pub(in crate::ui::game::vr) const SIZE: egui::Vec2 = egui::vec2(1152., 688.);
#[derive(Default)]
pub(super) struct Cache {
    texture: Option<(glow::Texture, egui::TextureId)>,
    shown: Option<(DecorSettings, [f32; 4])>,
    pending: Option<Preview>,
}
pub(in crate::ui::game) struct Preview {
    texture: glow::Texture,
    eye: Vec3,
    vp: Mat4,
}
impl Runtime {
    pub(in crate::ui::game::vr) fn preview_id(&mut self, visible: bool) -> Option<egui::TextureId> {
        self.preview.pending = None;
        if !visible {
            self.preview.shown = None;
            return None;
        }
        if self.preview.texture.is_none() {
            let tex = unsafe { self.gl.create_texture().ok()? };
            self.preview.texture = Some((tex, self.painter.register_native_texture(tex)));
        }
        Some(self.preview.texture?.1)
    }
    pub(in crate::ui::game::vr) fn request_preview(&mut self, decor: &Decor) {
        let key = (*decor.current(), decor.bounds());
        if !decor.visible || self.preview.shown == Some(key) {
            return;
        }
        if let Some((texture, _)) = self.preview.texture {
            let (eye, vp) = decor.camera(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE));
            self.preview.pending = Some(Preview { texture, eye, vp });
            self.preview.shown = Some(key);
        }
    }
}
impl super::super::Vr {
    pub(in crate::ui::game) fn take_preview(&self) -> Option<Preview> {
        self.runtime.borrow_mut().as_mut()?.preview.pending.take()
    }
}
impl Preview {
    pub(in crate::ui::game) unsafe fn paint(
        self,
        gl: &glow::Context,
        draw: impl FnOnce(Mat4, Vec3),
    ) {
        let mut v = [0; 4];
        gl.get_parameter_i32_slice(glow::VIEWPORT, &mut v);
        let scale = (v[2] as f32 / SIZE.x).min(v[3] as f32 / SIZE.y).min(1.);
        let [w, h] = [(SIZE.x * scale) as i32, (SIZE.y * scale) as i32];
        gl.viewport(0, 0, w, h);
        gl.clear_color(0.13, 0.15, 0.185, 1.);
        gl.clear(glow::COLOR_BUFFER_BIT);
        draw(self.vp, self.eye);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
        for mode in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, mode, glow::LINEAR as i32);
        }
        gl.copy_tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8, 0, 0, w, h, 0);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.viewport(v[0], v[1], v[2], v[3]);
        gl.clear_color(0.44, 0.63, 0.77, 1.);
        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
    }
}
#[test]
fn preview_fits_left_of_the_controls() {
    let mut decor = Decor::default();
    decor.open();
    let (_, matrix) = decor.camera(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE));
    let [x, z, r, b] = decor.bounds();
    let center = matrix.project_point3(Vec3::new((x + r) * 0.5, 1.42, (z + b) * 0.5));
    assert!(center.x < -0.3 && center.x > -0.5 && center.y.abs() < 0.01);
}
