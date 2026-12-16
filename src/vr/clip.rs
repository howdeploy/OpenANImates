//! Clip in panel coordinates once, before the two eye projections transform
//! a scroll rectangle into a quadrilateral that a GPU scissor cannot represent.
use super::egui::{
    epaint::{Primitive, Vertex},
    ClippedPrimitive, Color32, Mesh, Rect,
};

fn between(a: Vertex, b: Vertex, t: f32) -> Vertex {
    let c = a.color.to_array();
    let d = b.color.to_array();
    let channel = |i: usize| (c[i] as f32 + (d[i] as f32 - c[i] as f32) * t).round() as u8;
    Vertex {
        pos: a.pos + (b.pos - a.pos) * t,
        uv: a.uv + (b.uv - a.uv) * t,
        color: Color32::from_rgba_premultiplied(channel(0), channel(1), channel(2), channel(3)),
    }
}
fn crop(mesh: &mut Mesh, rect: Rect) {
    if mesh.vertices.iter().all(|v| rect.contains(v.pos)) {
        return;
    }
    let mut result = Mesh::with_texture(mesh.texture_id);
    let mut poly = Vec::with_capacity(8);
    let mut next = Vec::with_capacity(8);
    for ids in mesh.indices.chunks_exact(3) {
        poly.clear();
        poly.extend(ids.iter().map(|&i| mesh.vertices[i as usize]));
        for (axis, limit, sign) in [
            (0, rect.left(), 1.),
            (0, rect.right(), -1.),
            (1, rect.top(), 1.),
            (1, rect.bottom(), -1.),
        ] {
            let Some(mut prev) = poly.last().copied() else {
                break;
            };
            next.clear();
            let mut a = (prev.pos[axis] - limit) * sign;
            for &v in &poly {
                let b = (v.pos[axis] - limit) * sign;
                if (a < 0.) != (b < 0.) {
                    let mut edge = between(prev, v, a / (a - b));
                    edge.pos[axis] = limit;
                    next.push(edge);
                }
                if b >= 0. {
                    next.push(v);
                }
                a = b;
                prev = v;
            }
            std::mem::swap(&mut poly, &mut next);
        }
        if poly.len() < 3 {
            continue;
        }
        let first = result.vertices.len() as u32;
        result.vertices.extend_from_slice(&poly);
        for i in 2..poly.len() as u32 {
            result.add_triangle(first, first + i - 1, first + i);
        }
    }
    *mesh = result;
}
pub(super) fn panel(mut jobs: Vec<ClippedPrimitive>) -> Vec<ClippedPrimitive> {
    jobs.retain_mut(|job| {
        if !job.clip_rect.is_positive() {
            return false;
        }
        let Primitive::Mesh(mesh) = &mut job.primitive else {
            return false;
        };
        crop(mesh, job.clip_rect);
        !mesh.indices.is_empty()
    });
    jobs
}

#[cfg(test)]
mod tests {
    use super::super::egui::{pos2, TextureId};
    use super::*;
    #[test]
    fn text_uv_and_visible_area_are_preserved() {
        let mut mesh = Mesh::with_texture(TextureId::Managed(11));
        let full = Rect::from_min_max(pos2(0., 0.), pos2(100., 100.));
        let clip = Rect::from_min_max(pos2(18., 30.), pos2(78., 60.));
        mesh.add_rect_with_uv(
            full,
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
        crop(&mut mesh, clip);
        assert_eq!(mesh.texture_id, TextureId::Managed(11));
        for v in &mesh.vertices {
            assert!(clip.contains(v.pos));
            assert!((v.pos.to_vec2() - v.uv.to_vec2() * 100.).length() < 0.001);
        }
        let area: f32 = mesh
            .indices
            .chunks_exact(3)
            .map(|ids| {
                let p = |i: usize| mesh.vertices[ids[i] as usize].pos;
                let a = p(1) - p(0);
                let b = p(2) - p(0);
                0.5 * (a.x * b.y - a.y * b.x).abs()
            })
            .sum();
        assert!((area - 1800.).abs() < 0.01);
        crop(
            &mut mesh,
            Rect::from_min_max(pos2(80., 70.), pos2(90., 90.)),
        );
        assert!(mesh.indices.is_empty());
    }
}
