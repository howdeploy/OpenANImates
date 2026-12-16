//! Static, opaque skinned primitives. Deformed cloth, active morphs, translucent
//! materials and frames used for picking continue through the CPU mesh path.
use super::{triangle_target, Model, Rig, Role, Target};
use crate::ui::surface_gl::{Assets, SKIN_DEPTH_BIAS};
use glam::{Mat3, Mat4, Vec2, Vec3};
use std::sync::Arc;

pub(in crate::ui) const STRIDE: usize = 41;

pub(in crate::ui) struct Bind {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
    pub joints: usize,
}

#[derive(Clone, Copy)]
pub(in crate::ui) struct Draw {
    pub part: usize,
    pub first: i32,
    pub count: i32,
}

struct Part {
    draw: Draw,
    skin: usize,
    // Bounds of the vertices influenced by each joint in bind space.
    bounds: Vec<(usize, Vec3, Vec3)>,
    soles: [Vec<u32>; 2],
    morphs: Vec<usize>,
}

pub(in crate::ui) struct Plan(Vec<Part>);

pub(in crate::ui) struct Pose {
    pub draws: Vec<Draw>,
    pub palette: Vec<[f32; 4]>,
    #[cfg(all(windows,feature="vr"))]
    pub field:super::wrist_ik::Field,
    pub to_model: Mat4,
    pub bounds: Vec<(Vec3, Vec3)>,
}

impl Pose {
    pub(super) fn contains(&self, part: usize) -> bool {
        self.draws.binary_search_by_key(&part, |draw| draw.part).is_ok()
    }
}

impl Plan {
    pub(in crate::ui) fn build(rig: &Rig, assets: &Assets, max_joints: usize) -> Option<(Self, Bind)> {
        let mut joints = 0;
        let offsets: Vec<_> = rig.skins.iter().map(|skin| {
            let at = joints;
            joints += skin.joints.len();
            at
        }).collect();
        if joints == 0 || joints > max_joints { return None; }
        let mut data = Bind { vertices: Vec::new(), indices: Vec::new(), joints };
        let mut parts = Vec::new();
        for (index, p) in rig.parts.iter().enumerate() {
            let Some(skin) = p.skin else { continue };
            let Some(uvs) = assets.skin_uvs(index) else { continue };
            if p.indices.is_empty() || p.normals.len() != p.positions.len()
                || p.nylon.is_some() || p.tags.role == Role::Skirt || p.cloth.targets().next().is_some()
                || rig.skirts.contains_key(&p.vertex_group) || rig.panel_edges.contains_key(&index)
                || rig.garment_fit.has_part(index) || rig.garment_fit.has_shell_guard(index)
                || p.indices.iter().any(|&i| p.normals[i as usize].length_squared() < 1e-12)
            {
                continue;
            }
            let first = data.indices.len() as i32;
            let mut ids = vec![u32::MAX; p.positions.len()];
            let mut limits = vec![(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
                rig.skins[skin].joints.len()];
            let targets = rig.hit_targets(p);
            let mut soles = [Vec::new(), Vec::new()];
            let bias = if p.tags.role == Role::Skin || assets.skin_bias(index) { SKIN_DEPTH_BIAS } else { 0. };
            let color = p.color.to_srgba_unmultiplied().map(|v| v as f32 * (1. / 255.));
            let mut referenced = Vec::new();
            for tri in p.indices.chunks_exact(3) {
                let target = triangle_target([tri[0], tri[1], tri[2]].map(|i| targets[i as usize]));
                if let Some(foot @ (Target::LeftFoot | Target::RightFoot)) = target {
                    soles[usize::from(foot == Target::RightFoot)].extend_from_slice(tri);
                }
                for &id in tri {
                    let i = id as usize;
                    if ids[i] == u32::MAX {
                        referenced.push(i);
                        let point = p.positions[i];
                        for (joint, weight) in p.joint_weights(i).filter(|&(_, w)| w > 0.) {
                            debug_assert!(weight.is_finite());
                            let (lo, hi) = &mut limits[joint as usize];
                            *lo = lo.min(point);
                            *hi = hi.max(point);
                        }
                        let vertices = &mut data.vertices;
                        ids[i] = (vertices.len() / STRIDE) as u32;
                        vertices.extend(point.extend(bias).to_array());
                        vertices.extend(p.normals[i].to_array());
                        vertices.extend(color);
                        vertices.extend(p.uv.get(i).map_or([0.; 2], |uv| [uv.x, uv.y]));
                        for channel in uvs {
                            vertices.extend(channel.get(i).copied().unwrap_or(Vec2::ZERO).to_array());
                        }
                        vertices.extend([0.; 2]);
                        for (j, w) in [p.influences[i], p.extra_influences.get(i).copied().unwrap_or_default()] {
                            vertices.extend(j.map(|k| (offsets[skin] + k as usize) as f32));
                            vertices.extend(w);
                        }
                        debug_assert_eq!(vertices.len(), (ids[i] as usize + 1) * STRIDE);
                    }
                    data.indices.push(ids[i]);
                }
            }
            for foot in &mut soles { foot.sort_unstable(); foot.dedup(); }
            // Some VRMs share the same morph accessor across unrelated materials.
            let morphs = (0..p.morphs.len().max(p.normal_morphs.len())).filter(|&m| {
                [p.morphs.get(m), p.normal_morphs.get(m)].into_iter().flatten().any(|delta|
                    !delta.is_empty() && referenced.iter().any(|&i| delta[i] != Vec3::ZERO))
            }).collect();
            let bounds = limits.into_iter().enumerate().filter_map(|(joint, (lo, hi))|
                lo.is_finite().then_some((joint, (lo + hi) * 0.5, (hi - lo) * 0.5))).collect();
            let draw = Draw { part: index, first, count: data.indices.len() as i32 - first };
            parts.push(Part { draw, skin, bounds, soles, morphs });
        }
        (!parts.is_empty()).then_some((Self(parts), data))
    }

    pub(super) fn pose(&self, rig: &Rig, model: &mut Model, weights: &[Vec<f32>],
        matrices: &[Vec<Mat4>], normals: &[Arc<[Mat3]>], visible: impl Fn(&super::Primitive) -> bool)
        -> Option<Arc<Pose>>
    {
        let mut draws = Vec::new();
        let mut bounds = Vec::new();
        for part in &self.0 {
            let p = &rig.parts[part.draw.part];
            if !visible(p) || part.morphs.iter().any(|&i| weights[p.node].get(i).is_some_and(|&w| w != 0.)) {
                continue;
            }
            draws.push(part.draw);
            let palette = &matrices[part.skin];
            // Positive, normalized skin weights keep the result inside the union's
            // enclosing box. Use that box to fit the light without CPU skinning.
            for &(joint, center, half) in &part.bounds {
                let m = palette[joint];
                let radius = (m.x_axis.abs() * half.x + m.y_axis.abs() * half.y
                    + m.z_axis.abs() * half.z).truncate() * rig.scale;
                let center = rig.scaled(m.transform_point3(center));
                bounds.push((center, radius));
            }
            for (side, foot) in part.soles.iter().enumerate() {
                for &id in foot {
                    let i = id as usize;
                    model.include_sole(side, rig.scaled(p.skin_point(i, p.positions[i], palette)));
                }
            }
        }
        if draws.is_empty() { return None; }
        // Six RGBA texels per bone, affine rows followed by inverse-transpose rows.
        let mut palette = Vec::with_capacity(matrices.iter().map(|m| m.len() * 6).sum());
        for (skin, normal) in matrices.iter().zip(normals) {
            for (m, n) in skin.iter().zip(normal.iter()) {
                palette.extend_from_slice(&m.transpose().to_cols_array_2d()[..3]);
                let n = n.transpose();
                for row in [n.x_axis, n.y_axis, n.z_axis] { palette.push(row.extend(0.).to_array()); }
            }
        }
        let to_model = Mat4::from_scale(Vec3::splat(rig.scale)) * Mat4::from_translation(-rig.center);
        Some(Arc::new(Pose { draws, palette, to_model, bounds, #[cfg(all(windows,feature="vr"))] field:model.vr_field }))
    }
}
