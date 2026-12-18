//! GPU morph/skinning transport. CPU collision vertices stay independent of GL.
use glam::{Mat4, Vec3};
use std::sync::Arc;
pub const WIDTH: usize = 1024;
pub static VALIDATED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static REJECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub struct Source<'a> {
    pub indices: &'a [u32],
    pub key: [usize; 4],
    pub positions: &'a [Vec3],
    pub normals: &'a [Vec3],
    pub influences: &'a [([u16; 4], [f32; 4])],
    pub extra: &'a [([u16; 4], [f32; 4])],
    pub morphs: &'a [Arc<[Vec3]>],
    pub normal_morphs: &'a [Arc<[Vec3]>],
    pub bone_base: Option<usize>,
    pub node: usize,
}
pub struct Part {
    pub ids: Vec<u32>,
    pub node: usize,
    pub weight_base: usize,
    pub count: usize,
}
pub struct Static {
    pub sections: Vec<(Arc<Section>, usize)>,
    pub texels: Vec<[f32; 4]>,
    pub parts: Vec<Part>,
    pub bones: usize,
}
// Immutable indices and UVs belong to the same rig as owner. Record which
// complete primitives were emitted, in order, and any varying attributes.
// Shared meshes often have many material sections. Keep corrections only for
// vertices actually referenced by this section, in first-use order.
pub struct Section {
    pub vertices: Vec<usize>,
    pub slot: Vec<u32>,
}
impl Section {
    pub fn new(count: usize, indices: &[u32]) -> Self {
        let mut slot = vec![u32::MAX; count];
        let mut vertices = Vec::new();
        for &idx in indices {
            let i = idx as usize;
            if slot[i] == u32::MAX {
                slot[i] = vertices.len() as u32;
                vertices.push(i);
            }
        }
        Self { vertices, slot }
    }
}
pub struct Frame {
    pub primitives: Vec<(usize, usize, eframe::egui::Color32, bool, bool)>,
    pub owner: Arc<Static>,
    pub dynamic: Vec<[f32; 4]>,
    pub eligible: Vec<bool>,
    pub skip_normals: Vec<bool>,
    pub table: usize,
    pub center: [f32; 4],
}
impl Static {
    pub fn new(sources: &[Source<'_>], bones: usize) -> Self {
        let mut out = Self {
            sections: vec![],
            texels: vec![],
            parts: vec![],
            bones,
        };
        let mut weight_base = bones * 8;
        let mut shared = std::collections::HashMap::<[usize; 4], usize>::new();
        for s in sources {
            if let Some(&old) = shared.get(&s.key) {
                let original = &out.parts[old];
                out.parts.push(Part {
                    ids: original.ids.clone(),
                    node: s.node,
                    weight_base: original.weight_base,
                    count: 0,
                });
                continue;
            }
            shared.insert(s.key, out.parts.len());
            let count = s.morphs.len().max(s.normal_morphs.len());
            let mut part = Part {
                ids: vec![],
                node: s.node,
                weight_base,
                count,
            };
            weight_base += count;
            if let Some(base) = s.bone_base.filter(|_| {
                s.normals.len() == s.positions.len() && s.influences.len() == s.positions.len()
            }) {
                for (i, &p) in s.positions.iter().enumerate() {
                    let at = out.texels.len();
                    part.ids.push(at as u32);
                    let (j, w) = s.influences[i];
                    let (j1, w1) = s.extra.get(i).copied().unwrap_or(([0; 4], [0.; 4]));
                    out.texels.extend([
                        [p.x, p.y, p.z, (at + 7) as f32],
                        [s.normals[i].x, s.normals[i].y, s.normals[i].z, count as f32],
                        j.map(|v| ((base + v as usize) * 8) as f32),
                        w,
                        j1.map(|v| ((base + v as usize) * 8) as f32),
                        w1,
                        [part.weight_base as f32, 0., 0., 0.],
                    ]);
                    for m in 0..count {
                        let p = s
                            .morphs
                            .get(m)
                            .and_then(|v| v.get(i))
                            .copied()
                            .unwrap_or(Vec3::ZERO);
                        let n = s
                            .normal_morphs
                            .get(m)
                            .and_then(|v| v.get(i))
                            .copied()
                            .unwrap_or(Vec3::ZERO);
                        out.texels.push([p.x, p.y, p.z, 0.]);
                        out.texels.push([n.x, n.y, n.z, 0.]);
                    }
                }
            }
            out.parts.push(part);
        }
        // Preserve triangle order, including the original first corner, so both
        // implementations accumulate the same area-weighted normals.
        for (s, part) in sources.iter().zip(&out.parts) {
            let sec = Arc::new(Section::new(s.positions.len(), s.indices));
            let offset = out.texels.len();
            if !part.ids.is_empty() {
                let mut rings = vec![Vec::new(); sec.vertices.len()];
                for t in s.indices.chunks_exact(3) {
                    let ids = [t[0], t[1], t[2]].map(|i| sec.slot[i as usize] as usize);
                    for i in ids {
                        rings[i].push([ids[0] as f32, ids[1] as f32, ids[2] as f32, 0.]);
                    }
                }
                out.texels.resize(offset + rings.len(), [0.; 4]);
                for (i, ring) in rings.into_iter().enumerate() {
                    out.texels[offset + i] = [out.texels.len() as f32, ring.len() as f32, 0., 0.];
                    out.texels.extend(ring);
                }
            }
            out.sections.push((sec, offset));
        }
        out
    }
}
impl Frame {
    pub fn new(
        owner: Arc<Static>,
        palettes: &[Vec<Mat4>],
        weights: &[Vec<f32>],
        center: Vec3,
        scale: f32,
    ) -> Self {
        let mut dynamic = Vec::new();
        for palette in palettes {
            for &m in palette {
                dynamic.extend(m.to_cols_array_2d());
                let a = glam::Mat3::from_mat4(m);
                let n = if a.determinant().abs() > 1e-12 {
                    a.inverse().transpose()
                } else {
                    glam::Mat3::ZERO
                };
                dynamic.extend(Mat4::from_mat3(n).to_cols_array_2d());
            }
        }
        debug_assert_eq!(dynamic.len(), owner.bones * 8);
        for part in &owner.parts {
            for i in 0..part.count {
                dynamic.push([
                    weights
                        .get(part.node)
                        .and_then(|v| v.get(i))
                        .copied()
                        .unwrap_or(0.),
                    0.,
                    0.,
                    0.,
                ]);
            }
        }
        let eligible = vec![false; owner.parts.len()];
        let skip_normals = vec![false; owner.parts.len()];
        let table = dynamic.len();
        dynamic.resize(table + owner.parts.len(), [0.; 4]);
        Self {
            primitives: Vec::new(),
            owner,
            dynamic,
            eligible,
            skip_normals,
            table,
            center: [center.x, center.y, center.z, scale],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn section_slots_follow_the_index_buffer() {
        let s = Section::new(6, &[4, 0, 3, 3, 1, 4]);
        assert_eq!(s.vertices, [4, 0, 3, 1]);
        assert_eq!(s.slot, [1, 3, u32::MAX, 2, 0, u32::MAX]);
    }
    #[test]
    fn gpu_skin_shared_materials_reuse_static_morphs_and_dynamic_weights() {
        let positions = [Vec3::X, Vec3::Y];
        let normals = [Vec3::Z; 2];
        let influences = [([0, 1, 0, 0], [0.5, 0.5, 0., 0.]); 2];
        let morphs = vec![Arc::from([Vec3::Y, Vec3::X])];
        let source = || Source {
            indices: &[],
            key: [1, 2, 0, 0],
            positions: &positions,
            normals: &normals,
            influences: &influences,
            extra: &[],
            morphs: &morphs,
            normal_morphs: &[],
            bone_base: Some(0),
            node: 0,
        };
        let owner = Arc::new(Static::new(&[source(), source()], 2));
        assert_eq!(owner.parts[0].ids, owner.parts[1].ids);
        assert_eq!(owner.texels.len(), 18);
        let frame = Frame::new(
            owner.clone(),
            &[vec![Mat4::IDENTITY, Mat4::from_translation(Vec3::X)]],
            &[vec![0.25]],
            Vec3::ZERO,
            1.,
        );
        assert_eq!(frame.table, 17);
        assert_eq!(frame.dynamic.len(), 19);
        assert_eq!(frame.dynamic[owner.parts[0].weight_base][0], 0.25);
        let at = owner.parts[0].ids[0] as usize;
        assert_eq!(owner.texels[at + 2], [0., 8., 0., 0.]);
        assert_eq!(owner.texels[at + 7], [0., 1., 0., 0.]);
    }
}
