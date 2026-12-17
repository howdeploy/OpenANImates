//! Recognize gestures from physical samples. No renderer or XR dependencies.
use glam::Vec3;
#[derive(Clone, Copy)]
pub(in crate::ui::game) struct CrownSample {
    pub hand: Vec3,
    pub normal: Vec3,
    pub side: f32,
}
#[derive(Clone, Copy)]
pub(in crate::ui::game) struct HeadStroke {
    pub travel: f32,
    pub side: f32,
}
impl HeadStroke {
    pub(in crate::ui::game) fn apply(self, state: &mut crate::Companion) {
        state.stroke_head(self.travel, self.side);
    }
}
#[derive(Default)]
pub(in crate::ui::game) struct StrokeDetector {
    last: Option<Vec3>,
    travel: f32,
    idle: f32,
    elapsed: f32,
}
impl StrokeDetector {
    pub(in crate::ui::game) fn active(&self) -> bool {
        self.elapsed >= 0.12 && self.travel >= 0.04
    }
    pub(in crate::ui::game) fn step(&mut self, s: CrownSample, dt: f32) -> Option<HeadStroke> {
        if !(0. ..=0.1).contains(&dt)
            || !s.hand.is_finite()
            || !s.normal.is_finite()
            || !s.side.is_finite()
        {
            *self = Self::default();
            return None;
        }
        let last = *self.last.get_or_insert(s.hand);
        self.idle += dt;
        self.elapsed += dt;
        let delta = s.hand - last;
        let tangent = delta - s.normal * delta.dot(s.normal);
        // Accumulate small motions before filtering tracking noise. Resting,
        // tapping vertically and a tracking jump cannot build a stroke.
        if self.idle > 0.24 || delta.length() > 0.012 + 1.4 * self.idle {
            *self = Self {
                last: Some(s.hand),
                ..Default::default()
            };
            return None;
        }
        if tangent.length() < 0.005 {
            return None;
        }
        self.idle = 0.;
        self.last = Some(s.hand);
        self.travel += tangent.length();
        if !self.active() {
            return None;
        }
        Some(HeadStroke {
            travel: self.travel / 0.115,
            side: s.side.clamp(-1., 1.),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_sustained_lateral_stroke_counts() {
        for hz in [60, 90, 120] {
            let mut d = StrokeDetector::default();
            let sample = |hand| CrownSample {
                hand,
                normal: Vec3::Y,
                side: 0.2,
            };
            let mut s = crate::Companion::default();
            for n in 0..hz {
                let p = Vec3::X * 0.001 * (n % 2) as f32 + Vec3::Y * (n as f32 * 0.13).sin() * 0.02;
                assert!(d.step(sample(p), 1. / hz as f32).is_none());
            }
            assert!(d.step(sample(Vec3::X), 1. / hz as f32).is_none());
            for n in 0..hz {
                s.advance(1000 / hz);
                if let Some(event) = d.step(
                    sample(Vec3::X * (1. + 0.16 * n as f32 / hz as f32)),
                    1. / hz as f32,
                ) {
                    event.apply(&mut s);
                }
            }
            assert_eq!(s.reaction(), crate::Reaction::HeadStroke);
            assert!(s.affection > 0.4);
            for _ in 0..hz * 2 {
                s.advance(1000 / hz);
            }
            assert_eq!(s.affection, 0.);
        }
    }
}
