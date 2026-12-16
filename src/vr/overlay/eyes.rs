//! Per-eye projection reads an immutable frame. Upload once before the left eye,
//! release textures only after the right eye has consumed them.
use super::super::{comfort, voice};
use super::{egui, Mat4, Mic, Overlay};
use eframe::egui_glow;
use glam::Vec4;
#[path = "anger.rs"]
mod anger;
impl Overlay {
    fn project(&self, size: [u32; 2], vp: Mat4) -> Vec<egui::ClippedPrimitive> {
        let pixels = egui::vec2(size[0] as f32, size[1] as f32);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, pixels);
        let to_screen = |v: Vec4| screen.center() + egui::vec2(v.x, -v.y) * pixels * (0.5 / v.w);
        let mut meshes = self.meshes.clone();
        let matrix = vp * self.panel;
        meshes.retain_mut(|job| {
            job.clip_rect = screen;
            let egui::epaint::Primitive::Mesh(mesh) = &mut job.primitive else {
                return false;
            };
            for vertex in &mut mesh.vertices {
                let p = vertex.pos.to_vec2() - self.size * 0.5;
                let clip = matrix * Vec4::new(p.x, p.y, 0., 1.);
                if clip.w < 0.03 {
                    return false;
                }
                vertex.pos = to_screen(clip);
            }
            true
        });
        if self.shade > 0. {
            meshes.insert(0, comfort::vignette(screen, self.shade));
        }
        if let Some((point, amount)) = self.anger {
            let clip = vp * point.extend(1.);
            if clip.w > 0.08 && clip.is_finite() {
                let radius = (0.021 * vp.row(1).truncate().length() * pixels.y / clip.w)
                    .clamp(6., (pixels.y * 0.095).max(6.));
                meshes.push(egui::ClippedPrimitive {
                    clip_rect: screen,
                    primitive: egui::epaint::Primitive::Mesh(anger::mark(
                        to_screen(clip),
                        radius,
                        amount,
                    )),
                });
            }
        }
        for marker in self.markers.iter().flatten() {
            let clip = vp * marker.extend(1.);
            if clip.w < 0.035 {
                continue;
            }
            let center = to_screen(clip);
            let radius = (0.005 * vp.y_axis.truncate().length() * pixels.y / clip.w).clamp(5., 45.);
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(
                center - egui::vec2(0.25, 0.3) * radius,
                egui::Color32::from_rgb(196, 246, 255),
            );
            for n in 0..24 {
                let edge =
                    center + egui::Vec2::angled(n as f32 * std::f32::consts::TAU / 24.) * radius;
                mesh.colored_vertex(edge, egui::Color32::from_rgb(12, 107, 250));
                mesh.add_triangle(0, n + 1, (n + 1) % 24 + 1);
            }
            meshes.push(egui::ClippedPrimitive {
                clip_rect: screen,
                primitive: egui::epaint::Primitive::Mesh(mesh),
            });
        }
        if self.mic != Mic::Off {
            let pos = to_screen(vp * self.voice_anchor.extend(1.));
            let size = pixels.y * 0.008;
            let mesh = voice::meter(self.mic, pos, size);
            meshes.push(egui::ClippedPrimitive {
                clip_rect: screen,
                primitive: egui::epaint::Primitive::Mesh(mesh),
            });
        }
        if let Some(point) = self.pointer {
            let clip = vp * point.extend(1.);
            if clip.w > 0.025 {
                let mut mesh = egui::Mesh::default();
                for (d, color) in [
                    (0.007, egui::Color32::from_black_alpha(180)),
                    (0.0045, egui::Color32::from_rgb(125, 255, 225)),
                ] {
                    mesh.add_colored_rect(
                        egui::Rect::from_center_size(
                            to_screen(clip),
                            egui::Vec2::splat(d * pixels.y),
                        ),
                        color,
                    );
                }
                meshes.push(egui::ClippedPrimitive {
                    clip_rect: screen,
                    primitive: egui::epaint::Primitive::Mesh(mesh),
                });
            }
        }
        if let Some((anchors, sizes, transform)) = self.censor {
            let m = vp * transform;
            for (p, [w, h]) in anchors.into_iter().zip(sizes) {
                let clip = m * p.extend(1.);
                if clip.w <= 0.025 {
                    continue;
                }
                let scale = m.row(1).truncate().length() * pixels.y / (2. * clip.w);
                let mut mesh = egui::Mesh::default();
                mesh.add_colored_rect(
                    egui::Rect::from_center_size(to_screen(clip), egui::vec2(w, h) * scale),
                    egui::Color32::BLACK,
                );
                meshes.push(egui::ClippedPrimitive {
                    clip_rect: screen,
                    primitive: egui::epaint::Primitive::Mesh(mesh),
                });
            }
        }
        meshes
    }
    pub(in crate::ui::game::vr) fn draw(
        &self,
        painter: &mut egui_glow::Painter,
        size: [u32; 2],
        vp: Mat4,
        eye: usize,
    ) {
        let meshes = self.project(size, vp);
        if eye == 0 {
            for (id, delta) in &self.textures.set {
                painter.set_texture(*id, delta);
            }
        }
        painter.paint_primitives(size, 1., &meshes);
        if eye == 1 {
            for id in &self.textures.free {
                painter.free_texture(*id);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eye_projection_does_not_accumulate_offsets() {
        let mut mesh = egui::Mesh::default();
        mesh.add_colored_rect(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2., 2.)),
            egui::Color32::WHITE,
        );
        let overlay = Overlay {
            shade: 0.,
            mic: Mic::Off,
            voice_anchor: Default::default(),
            markers: [None; 2],
            pointer: None,
            meshes: vec![egui::ClippedPrimitive {
                clip_rect: egui::Rect::EVERYTHING,
                primitive: egui::epaint::Primitive::Mesh(mesh),
            }],
            textures: Default::default(),
            panel: Mat4::IDENTITY,
            size: egui::vec2(2., 2.),
            censor: None,
            anger: Some((glam::Vec3::ZERO, 1.)),
        };
        let x = |dx| {
            let jobs = overlay.project([100, 100], Mat4::from_translation(glam::Vec3::X * dx));
            let egui::epaint::Primitive::Mesh(m) = &jobs[0].primitive else {
                panic!()
            };
            m.vertices[0].pos.x
        };
        let left = x(-0.1);
        let right = x(0.1);
        assert!((right - left - 10.).abs() < 1e-4);
        assert_eq!(x(-0.1), left);
        let mark = |dx| {
            let jobs = overlay.project([100, 100], Mat4::from_translation(glam::Vec3::X * dx));
            let egui::epaint::Primitive::Mesh(m) = &jobs[1].primitive else {
                panic!()
            };
            assert!(m.is_valid() && m.vertices.iter().all(|v| v.pos.is_finite()));
            m.vertices[0].pos.x
        };
        let first = mark(-0.1);
        assert!((mark(0.1) - first - 10.).abs() < 1e-4);
        assert_eq!(mark(-0.1), first);
    }
}
