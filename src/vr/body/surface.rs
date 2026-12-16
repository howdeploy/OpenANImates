//! Approximate the torso outline from the actual deformed mesh. Supplement
//! the skeleton only where clothing or skin projects past its coarse shape.
use super::{Frames, Mat4, Vec3};
const ROWS: usize = 12;
const SIDES: usize = 16;
pub(super) fn fit(
    out: &mut Vec<(Vec3, f32)>,
    skin: &[Vec3],
    transform: Mat4,
    frames: &Frames,
    scale: f32,
) {
    let pos = |i: usize| frames[i].map(|m| m.w_axis.truncate());
    let (Some(hips), Some(head)) = (pos(0), pos(5)) else {
        return;
    };
    let axis = (head - hips).normalize_or_zero();
    let across = pos(7)
        .zip(pos(11))
        .map(|(a, b)| b - a)
        .unwrap_or(transform.x_axis.truncate());
    let Some(front) = axis.cross(across).try_normalize() else {
        return;
    };
    let right = front.cross(axis);
    let mut bins = [None; ROWS * SIDES];
    let mut distances = [0.; ROWS * SIDES];
    for &p in skin {
        let p = transform.transform_point3(p);
        let h = (p - hips).dot(axis);
        let row = (h / scale + 0.12) / (0.666 / ROWS as f32);
        if !(0. ..ROWS as f32).contains(&row) {
            continue;
        }
        let radial = p - hips - axis * h;
        let r = radial.length();
        if !(0.09 * scale..0.245 * scale).contains(&r) {
            continue;
        }
        let angle = radial.dot(front).atan2(radial.dot(right));
        let sector = (angle * SIDES as f32 / std::f32::consts::TAU).round() as i32;
        let index = row as usize * SIDES + sector.rem_euclid(SIDES as i32) as usize;
        if r > distances[index] {
            distances[index] = r;
            bins[index] = Some((p, radial / r));
        }
    }
    let base = out.len();
    let radius = 0.061 * scale;
    for (point, dir) in bins.into_iter().flatten() {
        if out[..base]
            .iter()
            .any(|(c, r)| point.distance_squared(*c) < r * r)
        {
            continue;
        }
        out.push((point - dir * (radius - 0.002 * scale), radius));
    }
}

#[test]
fn torso_samples_follow_nearby_contours_with_two_mm_padding() {
    for scale in [0.7, 1., 1.4] {
        let mut frames: Frames = [None; 22];
        frames[0] = Some(Mat4::IDENTITY);
        frames[5] = Some(Mat4::from_translation(Vec3::Y * 0.7 * scale));
        let points = [Vec3::new(0., 0.035, 0.17), Vec3::new(0., 0.055, 0.16)];
        let mut out = Vec::new();
        fit(
            &mut out,
            &points,
            Mat4::from_scale(Vec3::splat(scale)),
            &frames,
            scale,
        );
        assert_eq!(out.len(), 2);
        for (p, (center, radius)) in points.into_iter().zip(out) {
            assert!(((center.z + radius) / scale - p.z - 0.002).abs() < 1e-5);
        }
    }
}
