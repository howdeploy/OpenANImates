//! Swept hand probes against the current pose, in room metres.
use super::{placement::BodySpace, Vec3};
impl BodySpace {
    pub(in crate::ui::game) fn vr_joint_push(
        &self,
        prev: Option<Vec3>,
        at: Vec3,
        margin: f32,
        eye: Vec3,
    ) -> Vec3 {
        let mut push = Vec3::ZERO;
        let from = prev.filter(|p| p.distance_squared(at) < 0.25);
        for (c, r) in self.vr_spheres() {
            let reach = r + margin;
            let d = at - c;
            let rr = reach * reach;
            // Keep the plane of first contact. The end point can already be on
            // the other side of a thin collider when a controller moves quickly.
            let normal = if let Some(start) = from {
                let v = start - c;
                let travel = at - start;
                let approach = -v.dot(travel);
                let dist = v.length_squared() - rr;
                if approach > 0. && dist >= -1e-6 {
                    let speed2 = travel.length_squared();
                    if speed2 < 1e-12 {
                        continue;
                    }
                    let disc = approach * approach - speed2 * dist.max(0.);
                    if disc < 0. {
                        continue;
                    }
                    let t = (approach - disc.sqrt()) / speed2;
                    if t > 1. {
                        continue;
                    }
                    let contact = (v + travel * t.max(0.)).normalize_or_zero();
                    // Deep compression must not ratchet a stationary fingertip
                    // sideways on every frame. Preserve the entry point, while
                    // allowing shallow, mostly tangential motion to slide.
                    if contact.dot(travel) < -0.5 * speed2.sqrt() {
                        let correction = travel * (t.max(0.) - 1.) + contact * 0.00015;
                        if correction.length_squared() > push.length_squared() {
                            push = correction;
                        }
                        continue;
                    }
                    contact
                } else if d.length_squared() < rr || (approach > 0. && v.dot(d) < 0.) {
                    // The animated body moved into the previous safe position.
                    // Keep the previous side under deep pressure, allow retreat.
                    if approach > 0. {
                        v.normalize_or_zero()
                    } else {
                        d.normalize_or_zero()
                    }
                } else {
                    continue;
                }
            } else {
                if d.length_squared() >= rr {
                    continue;
                }
                if d.length_squared() < 0.03 * 0.03 && reach > 0.12 {
                    (eye - c).normalize_or_zero()
                } else {
                    d.normalize_or_zero()
                }
            };
            let normal = if normal == Vec3::ZERO {
                (eye - c).try_normalize().unwrap_or(Vec3::Z)
            } else {
                normal
            };
            let amount = reach - d.dot(normal);
            if amount > 0. && amount * amount > push.length_squared() {
                push = normal * (amount + 0.00015);
            }
        }
        push
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;
    #[test]
    fn fast_diagonal_sweep_stays_on_entry_side_and_retreat_is_free() {
        let mut body = BodySpace::default();
        body.1.push((Vec3::ZERO, 0.12));
        let prev = vec3(0.06, 0., 0.19);
        let at = vec3(0.06, 0., -0.18);
        let corrected = at + body.vr_joint_push(Some(prev), at, 0.012, Vec3::Z);
        assert!(corrected.z > 0. && corrected.length() >= 0.132);
        assert_eq!(
            body.vr_joint_push(Some(Vec3::Z * 0.11), prev, 0.012, Vec3::Z),
            Vec3::ZERO
        );
    }
}
