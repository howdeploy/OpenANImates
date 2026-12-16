//! Rig adapter. Offsets and radial fields use unscaled skinned coordinates.
//! The skeleton, hand tracking, and root motion never inherit a surface offset.
use super::{Mat4, Rig, Vec3};
use crate::Target;

// Scale only the VR contact displacement on native bust chains.
// Authored spring animation, rest shape and collision anchors stay intact.
const BUST_TRAVEL: f32 = 2.0;

fn bust_shift(offset: Vec3, child: bool) -> Vec3 {
    offset * BUST_TRAVEL * if child { 1. } else { 0.72 }
}

#[derive(Default, Copy, Clone)]
pub(in crate::ui) struct Field {
    pub centers: [[f32; 4]; 4],
    pub shifts: [[f32; 4]; 4],
}
impl Field {
    // Same compact falloff as the GPU vertex path.
    pub(in crate::ui::rig) fn apply(&self, point: Vec3) -> Vec3 {
        let mut result = point;
        for (c, d) in self.centers.iter().zip(self.shifts.iter()) {
            if c[3] <= 0. {
                continue;
            }
            let k = (1. - point.distance_squared(Vec3::from_slice(c)) * c[3]).max(0.);
            result += Vec3::from_slice(d) * (k * k);
        }
        result
    }
}
impl Rig {
    pub(in crate::ui::rig) fn vr_soft_pose(
        &self,
        world: &mut [Mat4],
        shifts: [Vec3; 4],
        model: &mut super::super::Model,
    ) {
        let at = |name: &str| self.bones.get(name).map(|&i| world[i].w_axis.truncate());
        let (Some(hips), Some(head)) = (at("hips"), at("head")) else {
            return;
        };
        let size = (head.distance(hips) / 0.70).clamp(0.55, 1.65);
        let side = at("leftUpperLeg")
            .zip(at("rightUpperLeg"))
            .map(|(a, b)| (a - b).normalize_or_zero())
            .unwrap_or(Vec3::X);
        let up = (at("spine").unwrap_or(head) - hips).normalize_or_zero();
        let front = side.cross(up).normalize_or_zero();
        let chest = at("upperChest").or_else(|| at("chest"));
        let mut centers = [None; 4];
        for (i, s) in [1., -1.].into_iter().enumerate() {
            centers[i] = chest.map(|p| p + (side * (s * 0.078) + front * 0.13) * size);
            centers[i + 2] = Some(hips + (side * (s * 0.086) - up * 0.047 - front * 0.103) * size);
        }
        // Secondary bust chains already include authored spring motion.
        // Translate each posed node once, without re-solving the parent chain.
        let mut native = [false; 4];
        for &node in &self.order {
            if let Some(Target::Breast { left }) = self.hit_nodes[node] {
                let i = usize::from(!left);
                let child =
                    self.parents[node].is_some_and(|p| self.hit_nodes[p] == self.hit_nodes[node]);
                if !native[i]
                    || (child
                        && self.parents[node]
                            .and_then(|p| self.parents[p])
                            .is_none_or(|p| self.hit_nodes[p] != self.hit_nodes[node]))
                {
                    centers[i] = Some(world[node].w_axis.truncate());
                }
                native[i] = true;
                world[node].w_axis += bust_shift(shifts[i], child).extend(0.);
            }
        }
        for i in 0..4 {
            let Some(center) = centers[i].filter(|p| p.is_finite()) else {
                continue;
            };
            model.vr_soft_centers[i] = Some(self.scaled(center));
            if !native[i] && shifts[i].length_squared() > 1e-10 {
                let radius = if i < 2 { 0.128 } else { 0.152 } * size;
                model.vr_field.centers[i] = center.extend(1. / (radius * radius)).to_array();
                model.vr_field.shifts[i] = shifts[i].extend(0.).to_array();
            }
        }
    }
}

#[test]
fn native_bust_doubles_contact_travel_without_rest_offset() {
    for d in [Vec3::ZERO, Vec3::Y * 0.018, Vec3::NEG_Z * 0.029] {
        assert!(bust_shift(d, false).abs_diff_eq(d * 1.44, 1e-7));
        assert!(bust_shift(d, true).abs_diff_eq(d * 2., 1e-7));
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_soft_pose() {
    use super::super::RoomMotion;
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    let base = rig.frame(None, &state, None);
    for i in 0..4 {
        let mut offsets = [Vec3::ZERO; 4];
        offsets[i] = Vec3::Y * 0.018;
        rig.room_pose = Some(RoomMotion {
            vr_contact_enabled: true,
            vr_soft: offsets,
            ..Default::default()
        });
        let m = rig.frame(None, &state, None);
        assert_eq!(base.vr_bones, m.vr_bones);
        let center = base.vr_soft_centers[i].unwrap();
        let delta = base
            .vr_skin
            .iter()
            .zip(&m.vr_skin)
            .filter(|(p, _)| p.distance(center) < 0.16 * m.metre)
            .map(|(a, b)| (b.y - a.y) / m.metre)
            .fold(0f32, f32::max);
        eprintln!(
            "region {i} native={} peak {delta:.5} m",
            m.vr_field.centers[i][3] == 0.
        );
        let native_bust = i < 2 && m.vr_field.centers[i][3] == 0.;
        let limit = if native_bust { 0.037 } else { 0.019 };
        assert!(delta > 0.002 && delta <= limit);
    }
}
