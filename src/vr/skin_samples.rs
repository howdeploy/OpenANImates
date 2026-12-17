//! Sparse posed surface for VR only. Also available in GPU-only frames,
//! where the desktop path skips CPU triangle generation.
use super::super::{Mat4, Rig, Role, Target, Vec3};
impl Rig {
    pub(in crate::ui::rig) fn vr_skin_samples(
        &self,
        palettes: &[Vec<Mat4>],
        weights: &[Vec<f32>],
        state: &crate::Companion,
        field: &super::Field,
    ) -> Vec<Vec3> {
        let parts = || {
            self.parts.iter().filter(|p| {
                p.skin.is_some()
                    && !p.grip_passthrough
                    && matches!(p.tags.role, Role::Skin | Role::Plain | Role::Garment)
                    && (!self.bound || p.tags.visible(state))
            })
        };
        let total: usize = parts().map(|p| p.indices.len()).sum();
        if total == 0 {
            return Vec::new();
        }
        let stride = total.div_ceil(4800);
        let mut points = Vec::with_capacity(1500);
        for part in parts() {
            let palette = &palettes[part.skin.unwrap()];
            let targets = self.hit_targets(part);
            let active: Vec<_> = part
                .morphs
                .iter()
                .zip(&weights[part.node])
                .filter(|(d, w)| w.abs() > 1e-4 && !d.is_empty())
                .collect();
            for &id in part.indices.iter().step_by(stride) {
                let i = id as usize;
                if !matches!(
                    targets[i],
                    Some(Target::Torso | Target::Backside | Target::Breast { .. })
                ) {
                    continue;
                }
                let p = active
                    .iter()
                    .fold(part.positions[i], |p, (d, w)| p + d[i] * **w);
                let at = part.skin_point(i, p, palette);
                if at.is_finite() {
                    points.push(self.scaled(field.apply(at)));
                }
            }
        }
        points
    }
}
