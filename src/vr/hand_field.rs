//! Shared kinematic contact input for secondary animation. No avatar names,
//! mouse events, rendering or ownership logic in the projection step.
use glam::Vec3;
#[derive(Clone, Copy)]
struct Probe {
    at: Vec3,
    from: Vec3,
    radius: f32,
}
#[derive(Default)]
struct Hand {
    probes: Vec<Probe>,
    lo: Vec3,
    hi: Vec3,
}
#[derive(Default)]
pub(in crate::ui) struct Field {
    incoming: [Vec<(Vec3, f32)>; 2],
    hands: [Hand; 2],
    origin: Vec3,
    scale: f32,
    solved: f32,
}
impl Field {
    pub(in crate::ui) fn input(&mut self, origin: Vec3, scale: f32) -> &mut [Vec<(Vec3, f32)>; 2] {
        if self.origin != origin || self.scale != scale {
            self.clear();
        }
        self.origin = origin;
        self.scale = scale;
        for probes in &mut self.incoming {
            probes.clear();
        }
        &mut self.incoming
    }
    pub(in crate::ui) fn clear(&mut self) {
        for h in &mut self.hands {
            h.probes.clear();
        }
        for probes in &mut self.incoming {
            probes.clear();
        }
    }
    // When rendering is faster than physics, the sweep starts at the last
    // completed tick, even across intervening frames with zero solver steps.
    pub(super) fn sample(&mut self, reset: bool, solved: f32) {
        let previous = std::mem::replace(&mut self.solved, solved);
        for (h, input) in self.hands.iter_mut().zip(&mut self.incoming) {
            if reset || input.len() != h.probes.len() {
                h.probes.clear();
            }
            h.lo = Vec3::splat(f32::INFINITY);
            h.hi = -h.lo;
            for (i, (at, radius)) in input.drain(..).enumerate() {
                if !at.is_finite() || !(radius > 0. && radius.is_finite()) {
                    h.probes.clear();
                    break;
                }
                let from = h
                    .probes
                    .get(i)
                    .map(|p| p.from.lerp(p.at, previous))
                    .filter(|p| p.distance(at) < 0.32 * self.scale)
                    .unwrap_or(at);
                let pad = Vec3::splat(radius);
                h.lo = h.lo.min(at.min(from) - pad);
                h.hi = h.hi.max(at.max(from) + pad);
                let probe = Probe { at, from, radius };
                if i < h.probes.len() {
                    h.probes[i] = probe;
                } else {
                    h.probes.push(probe);
                }
            }
        }
    }
    // Mesh nodes use scaled model coordinates. Spring nodes use raw rig coordinates.
    pub(super) fn cloth(&self, p: Vec3, r: f32, start: f32, end: f32) -> Option<(Vec3, Vec3)> {
        self.project(p, p, r.min(0.022 * self.scale), start, end)
    }
    pub(super) fn strand(
        &self,
        base: Vec3,
        tip: Vec3,
        r: f32,
        start: f32,
        end: f32,
    ) -> Option<Vec3> {
        if self.scale <= 0. || self.hands.iter().all(|h| h.probes.is_empty()) {
            return None;
        }
        let a = (base - self.origin) * self.scale;
        let b = (tip - self.origin) * self.scale;
        self.project(a, b, r.clamp(0.008, 0.045) * self.scale, start, end)
            .map(|(shift, _)| shift / self.scale)
    }
    fn project(&self, a: Vec3, b: Vec3, r: f32, start: f32, end: f32) -> Option<(Vec3, Vec3)> {
        let mut best = 0.;
        let mut out = None;
        let axis = b - a;
        let len2 = axis.length_squared();
        for h in &self.hands {
            if h.probes.is_empty()
                || (a.min(b) - Vec3::splat(r)).cmpgt(h.hi).any()
                || (a.max(b) + Vec3::splat(r)).cmplt(h.lo).any()
            {
                continue;
            }
            for p in &h.probes {
                let now = p.from.lerp(p.at, end);
                let prev = p.from.lerp(p.at, start);
                let travel = now - prev;
                let along = if len2 < 1e-10 {
                    1.
                } else {
                    ((now - a).dot(axis) / len2).clamp(0.15, 1.)
                };
                let point = a + axis * along;
                let u =
                    ((point - prev).dot(travel) / travel.length_squared().max(1e-12)).clamp(0., 1.);
                let rel = point - (prev + travel * u);
                let reach = r + p.radius;
                if rel.length_squared() >= reach * reach {
                    continue;
                }
                let normal = if u > 0. && u < 1. && travel.length_squared() > 1e-10 {
                    (point - prev)
                        .try_normalize()
                        .unwrap_or_else(|| travel.normalize_or_zero())
                } else {
                    rel.try_normalize()
                        .unwrap_or_else(|| travel.try_normalize().unwrap_or(Vec3::Y))
                };
                let depth = reach - (point - now).dot(normal);
                if depth > best {
                    best = depth;
                    let shift = normal * (depth / along.max(0.6)).min(0.012 * self.scale);
                    out = Some((shift, travel.clamp_length_max(0.012 * self.scale)));
                }
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swept_contact_in_both_spaces_and_loss() {
        let mut f = Field::default();
        for (x, t) in [(-0.06, 1.), (0.035, 0.), (0.06, 1.)] {
            f.input(Vec3::Z, 2.)[1].push((Vec3::X * x, 0.02));
            f.sample(false, t);
        }
        assert!(f.cloth(Vec3::ZERO, 0.01, 0., 1.).unwrap().0.x > 0.);
        assert!(
            f.strand(Vec3::Z - Vec3::Y, Vec3::Z + Vec3::Y, 0.01, 0., 1.)
                .unwrap()
                .x
                > 0.
        );
        f.sample(false, 1.);
        assert!(f.cloth(Vec3::ZERO, 0.01, 0., 1.).is_none());
    }
}
