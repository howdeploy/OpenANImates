//! Controller intent, independent of the desktop and world geometry.
use super::{input::Hand, xr};
use glam::Vec2;

const DEAD: f32 = 0.18;
const SPEED: f32 = 1.6;

#[derive(Default, Clone, Copy)]
pub(super) enum Turn {
    #[default]
    Snap,
    Smooth,
}

impl Turn {
    pub(super) fn configured() -> Self {
        match std::env::var("OPENANIMATES_XR_TURN").as_deref() {
            Ok("smooth") => Self::Smooth,
            _ => Self::Snap,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Stick {
    armed: Option<xr::Path>,
}

impl Stick {
    fn read(&mut self, hand: &Hand) -> Option<Vec2> {
        let (Some(profile), Some(axis)) = (hand.stick_profile, hand.stick) else {
            self.armed = None;
            return None;
        };
        if hand.joints.is_some() || hand.grip.is_none() || !axis.is_finite() {
            self.armed = None;
            return None;
        }
        if axis.length() <= DEAD {
            self.armed = Some(profile);
        } else if self.armed != Some(profile) {
            self.armed = None;
            return None;
        }
        Some(axis)
    }
}

fn strength(r: f32) -> f32 {
    ((r - DEAD) / (1. - DEAD)).clamp(0., 1.)
}

#[derive(Default, Clone, Copy)]
pub(super) struct Controls {
    previous: Option<i64>,
    walk: Stick,
    turn: Stick,
    latched: bool,
}

impl Controls {
    pub(super) fn step(&mut self, time: xr::Time, hands: &[Hand; 2], mode: Turn) -> (Vec2, f32) {
        let now = time.as_nanos();
        let dt = match self.previous.and_then(|t| now.checked_sub(t)) {
            Some(ns @ 1..=100_000_000) => ns.min(50_000_000) as f32 * 1e-9,
            _ => {
                *self = Self::default();
                0.
            }
        };
        self.previous = Some(now);
        let axis = self.walk.read(&hands[0]).unwrap_or_default();
        let walk = axis.normalize_or_zero() * (strength(axis.length()) * SPEED * dt);
        let x = self.turn.read(&hands[1]).unwrap_or_default().x;
        if x.abs() <= 0.25 {
            self.latched = false;
        }
        // OpenXR forward is -Z. Positive stick X turns clockwise.
        let yaw = match mode {
            Turn::Snap if !self.latched && x.abs() >= 0.7 => {
                self.latched = true;
                -x.signum() * 30_f32.to_radians()
            }
            Turn::Snap => 0.,
            Turn::Smooth => -x.signum() * strength(x.abs()) * 90_f32.to_radians() * dt,
        };
        (walk, yaw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Mat4, Vec3};

    fn stick(v: Vec2) -> Hand {
        Hand {
            grip: Some(Mat4::IDENTITY),
            stick: Some(v),
            stick_profile: Some(xr::Path::from_raw(1)),
            ..Default::default()
        }
    }

    #[test]
    fn rates_and_diagonals() {
        for hz in [72, 90, 120] {
            let mut c = Controls::default();
            let mut sum = (Vec2::ZERO, 0.);
            for i in 0..=hz {
                let v = if i == 0 { Vec2::ZERO } else { Vec2::ONE };
                let (d, a) = c.step(
                    xr::Time::from_nanos(i * 1_000_000_000 / hz),
                    &[stick(v); 2],
                    Turn::Smooth,
                );
                sum.0 += d;
                sum.1 += a;
            }
            assert!((sum.0.length() - SPEED).abs() < 1e-5);
            assert!((sum.1 + 90_f32.to_radians()).abs() < 1e-5);
        }
        assert_eq!(strength(DEAD), 0.);
    }

    #[test]
    fn snap_requires_center_and_pauses_disarm_both_sticks() {
        let mut c = Controls::default();
        let mut step = |ms: i64, x| {
            c.step(
                xr::Time::from_nanos(ms * 1_000_000),
                &[stick(Vec2::X * x); 2],
                Turn::Snap,
            )
        };
        for (ms, x, angle) in [
            (0, 1., 0.),
            (10, 0., 0.),
            (20, 0.71, -30.),
            (30, 1., 0.),
            (40, -1., 0.),
            (50, 0.25, 0.),
            (60, -0.71, 30.),
        ] {
            assert_eq!(step(ms, x).1, f32::to_radians(angle));
        }
        for ms in [100, 99, 201] {
            let mut c = Controls::default();
            let mut step = |ms: i64, v| {
                c.step(
                    xr::Time::from_nanos(ms * 1_000_000),
                    &[stick(v); 2],
                    Turn::Snap,
                )
            };
            step(100, Vec2::ZERO);
            assert_eq!(step(ms, Vec2::X), (Vec2::ZERO, 0.));
            assert_eq!(step(ms + 10, Vec2::X), (Vec2::ZERO, 0.));
            step(ms + 20, Vec2::ZERO);
            assert!((step(ms + 100, Vec2::X).0.x - 0.08).abs() < 1e-6);
        }
    }

    #[test]
    fn optical_takeover_cancels_snap_until_right_stick_returns_to_neutral() {
        let mut controls = Controls::default();
        let zero = stick(Vec2::ZERO);
        let held = stick(Vec2::X);
        let optical = Hand {
            stick_profile: None,
            ..held
        };
        for (i, right) in [zero, optical, held, zero, held, held]
            .into_iter()
            .enumerate()
        {
            let left = if i == 0 { zero } else { held };
            let (walk, angle) = controls.step(
                xr::Time::from_nanos(i as i64 * 10_000_000),
                &[left, right],
                Turn::Snap,
            );
            assert_eq!(walk.x > 0., i != 0);
            assert_eq!(angle != 0., i == 4);
        }
    }

    #[test]
    fn lost_or_replaced_controller_needs_its_own_neutral() {
        let held = stick(Vec2::X);
        for bad in [
            Hand {
                joints: Some([Vec3::ZERO; 25]),
                ..held
            },
            Hand {
                stick: None,
                ..held
            },
            Hand { grip: None, ..held },
            Hand {
                stick_profile: None,
                ..held
            },
            Hand {
                stick_profile: Some(xr::Path::from_raw(2)),
                ..held
            },
            Hand {
                stick: Some(Vec2::NAN),
                ..held
            },
        ] {
            let mut c = Controls::default();
            for (i, left) in [stick(Vec2::ZERO), bad, held, stick(Vec2::ZERO), held]
                .into_iter()
                .enumerate()
            {
                let right = if i == 0 { left } else { held };
                let (d, a) = c.step(
                    xr::Time::from_nanos(i as i64 * 10_000_000),
                    &[left, right],
                    Turn::Smooth,
                );
                assert_eq!(d.x > 0., i == 4);
                assert_eq!(a < 0., i > 0);
            }
        }
    }
}
