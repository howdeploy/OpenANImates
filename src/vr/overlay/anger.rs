//! Four tapered concave strokes with a pale rim, readable against dark hair.
use super::egui::{Color32, Mesh, Pos2, Vec2};
pub(super) fn mark(center: Pos2, radius: f32, amount: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let size = radius * (0.6 + 0.4 * amount);
    for (width, ink) in [
        (0.19, Color32::from_rgb(255, 235, 216)),
        (0.125, Color32::from_rgb(242, 32, 49)),
    ] {
        let color = ink.gamma_multiply(amount.min(1.));
        for turn in 0..4 {
            let u = Vec2::angled(turn as f32 * std::f32::consts::FRAC_PI_2 - 0.18);
            let v = Vec2::new(-u.y, u.x);
            for k in 0..=14 {
                let t = k as f32 / 14.;
                let s = 1. - t;
                let p = center
                    + size
                        * (u * (0.98 * s * s + 0.16 * t * t) + v * (0.98 * t * t + 0.16 * s * s));
                let tangent = u * (0.16 * t - 0.98 * s) + v * (0.98 * t - 0.16 * s);
                let normal = Vec2::new(-tangent.y, tangent.x).normalized()
                    * size
                    * width
                    * (0.36 + 2.56 * s * t);
                let i = mesh.vertices.len() as u32;
                mesh.colored_vertex(p - normal, color);
                mesh.colored_vertex(p + normal, color);
                if k > 0 {
                    mesh.add_triangle(i - 2, i - 1, i);
                    mesh.add_triangle(i, i - 1, i + 1);
                }
            }
        }
    }
    mesh
}
