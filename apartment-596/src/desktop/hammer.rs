//! One vinyl toy for the desktop pointer and the room's depth-tested player pass.
use crate::Effect;
use eframe::egui::{self, Color32, Pos2};
use glam::{vec3, Quat, Vec3};
use std::{f32::consts::TAU, sync::OnceLock};

pub(super) const CAP: Vec3 = vec3(-0.096, 0.145, 0.);

pub(super) struct Face {
    pub points: [Vec3; 4],
    pub normal: Vec3,
    pub color: [u8; 3],
    pub head: bool,
}

pub(super) fn mesh() -> &'static [Face] {
    static MESH: OnceLock<Vec<Face>> = OnceLock::new();
    MESH.get_or_init(|| {
        let mut faces = Vec::new();
        let mut lathe = |head: bool, rings: &[(f32, f32)], color| {
            let point = |(a, r): (f32, f32), i: usize| {
                let (s, c) = (TAU * i as f32 / 20.).sin_cos();
                if head { vec3(a, CAP.y + r*c, r*s) } else { vec3(-r*c, a, r*s) }
            };
            for pair in rings.windows(2) {
                for i in 0..20 {
                    let points = [point(pair[0], i), point(pair[0], i+1),
                                  point(pair[1], i+1), point(pair[1], i)];
                    let normal = (points[2]-points[0]).cross(points[3]-points[1]).normalize_or_zero();
                    faces.push(Face { points, normal, color, head });
                }
            }
        };
        let mint = [60, 211, 199];
        let lemon = [255, 207, 66];
        let cherry = [247, 66, 94];
        let cream = [255, 246, 195];
        lathe(false, &[(-0.071,0.),(-0.070,0.010),(-0.066,0.017),(-0.058,0.019),
            (-0.051,0.016),(0.081,0.014),(0.107,0.020),(0.118,0.)], mint);
        for y in [-0.052,0.052,0.087] {
            lathe(false, &[(y-0.007,0.015),(y-0.004,0.020),(y+0.004,0.020),(y+0.007,0.015)], lemon);
        }
        lathe(true, &[(-0.039,0.029),(-0.028,0.040),(-0.021,0.043),(0.,0.044),
            (0.021,0.043),(0.028,0.040),(0.039,0.029)], lemon);
        for side in [-1.,1.] {
            let mut bellows = vec![(0.026,0.036)];
            for x in [0.034,0.049,0.064] {
                bellows.extend([(x-0.005,0.044),(x,0.047),(x+0.005,0.044),(x+0.007,0.036)]);
            }
            let mut cap = [(0.071,0.036),(0.074,0.047),(0.080,0.052),(0.087,0.052),
                (0.093,0.046),(0.095,0.031),(0.096,0.)];
            let mut seam = [(0.078,0.051),(0.080,0.053),(0.083,0.053),(0.085,0.051)];
            for (rings, color) in [(bellows.as_mut_slice(),cherry),(&mut cap[..],mint),(&mut seam[..],cream)] {
                if side < 0. {
                    rings.reverse();
                    for (x, _) in rings.iter_mut() { *x = -*x; }
                }
                lathe(true, rings, color);
            }
        }
        faces
    })
}

pub(super) fn bounce(effect: Option<(Effect, f32)>) -> (f32, f32) {
    let Some((Effect::Hammer, phase)) = effect else { return (0.,0.) };
    let t = phase * 0.65;
    let u = (t / 0.29).min(1.);
    let reach = 1. - u*u*(3. - 2.*u);
    let squash = 0.24 * (-24.*t).exp() * (37.*t).cos();
    (reach, squash)
}

pub(super) fn paint(painter: &egui::Painter, origin: Pos2, effect: Option<(Effect, f32)>) {
    let (reach, squash) = bounce(effect);
    let rotation = Quat::from_rotation_z(0.39 + 0.63*reach) * Quat::from_rotation_y(-0.52);
    let scale = vec3(1.-squash, 1.+0.26*squash, 1.+0.26*squash);
    let center = Vec3::Y*CAP.y;
    let tip = center + scale*(CAP-center);
    let offset = egui::vec2(4.,-7.) * (1.-reach);
    let mut visible = Vec::with_capacity(mesh().len()/2);
    for face in mesh() {
        let n = rotation * face.normal;
        if n.z <= 0.0001 { continue; }
        let points = face.points.map(|p| {
            let local = if face.head { center + scale*(p-center) } else { p };
            rotation*(local-tip)
        });
        let light = 0.63 + 0.37*n.dot(vec3(-0.42,0.60,0.68)).max(0.);
        let gloss = 82.*n.dot(vec3(-0.24,0.38,0.893)).max(0.).powi(24);
        let [r,g,b] = face.color.map(|v| (v as f32*light + gloss) as u8);
        let depth = points.iter().map(|p| p.z).sum::<f32>();
        visible.push((depth,points,Color32::from_rgb(r,g,b)));
    }
    visible.sort_unstable_by(|a,b| a.0.total_cmp(&b.0));
    let mut draw = egui::Mesh::default();
    for (_, points, color) in visible {
        let start = draw.vertices.len() as u32;
        for p in points {
            draw.colored_vertex(origin + offset + egui::vec2(p.x,-p.y)*226., color);
        }
        draw.add_triangle(start, start+1, start+2);
        draw.add_triangle(start, start+2, start+3);
    }
    painter.add(egui::Shape::mesh(draw));
}
