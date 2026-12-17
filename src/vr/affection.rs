//! One clock for both hands. The detector owns travel, this layer owns the envelope.
use super::{transition::ease, Vec3};
use crate::ui::rig::StrokePose;

#[derive(Default)]
pub(super) struct Affection {
    owner: Option<usize>,
    elapsed: f32,
    gap: f32,
    release: f32,
    pub(super) pose: StrokePose,
}
impl Affection {
    pub(super) fn tick(&mut self, samples: [Option<(f32, Vec3)>; 2], dt: f32, blocked: bool) {
        if blocked || !(0.0..=0.1).contains(&dt) {
            *self = Self::default();
            return;
        }
        let samples = samples.map(|s| s.filter(|(side, p)| side.is_finite() && p.is_finite()));
        let owner = self
            .owner
            .filter(|&i| samples[i].is_some())
            .or_else(|| samples.iter().position(Option::is_some));
        let p = &mut self.pose;
        if let Some(i) = owner {
            let (side, target) = samples[i].unwrap();
            if self.owner != owner {
                self.elapsed = 0.;
                self.owner = owner;
            }
            self.gap = 0.;
            self.elapsed += dt;
            let follow = 1. - (-6. * dt).exp();
            p.side += (side.clamp(-1., 1.) - p.side) * follow;
            if p.reach < 0.001 {
                p.target = target;
            } else {
                p.target = p.target.lerp(target, follow);
            }
            p.warmth += (1. - p.warmth) * (1. - (-3. * dt).exp());
            p.lean += (ease((self.elapsed - 1.) / 3.) - p.lean) * follow;
            if self.elapsed >= 6. && p.reach < 0.001 {
                p.arm = usize::from(p.side < 0.);
            }
            p.reach += (ease((self.elapsed - 6.) / 1.1) - p.reach) * follow;
        } else {
            if self.gap == 0. {
                self.release = p.reach;
            }
            self.gap += dt;
            if self.gap > 0.18 {
                self.elapsed = 0.;
                self.owner = None;
            }
            let decay = (-5. * dt).exp();
            p.reach = self.release * (1. - ease(self.gap / 0.85));
            p.warmth *= decay;
            p.lean *= decay;
            if p.warmth < 0.001 {
                *self = Self::default();
            }
        }
    }
}

#[test]
fn one_clock_and_latched_arm_across_frame_rates() {
    for hz in [60, 72, 90, 120] {
        let dt = 1. / hz as f32;
        let mut a = Affection::default();
        for n in 0..8 * hz {
            let side = if n < 7 * hz { 0.6 } else { -0.6 };
            a.tick([Some((side, Vec3::Y)), Some((-side, Vec3::X))], dt, false);
            if n < 6 * hz - 1 {
                assert_eq!(a.pose.reach, 0.);
            }
        }
        assert!(a.pose.side < 0. && a.pose.reach > 0.98 && a.pose.arm == 0);
        for _ in 0..2 * hz {
            a.tick([None; 2], dt, false);
        }
        assert_eq!(a.pose.warmth, 0.);
        a.tick([Some((1., Vec3::Y)); 2], dt, false);
        a.tick([None; 2], dt, true);
        assert!(a.owner.is_none() && a.pose.warmth == 0.);
    }
}
