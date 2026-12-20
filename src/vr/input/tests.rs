use super::*;
use glam::{vec3, Vec3};
use xr::sys::Result as E;

fn hand(trigger: f32) -> Hand {
    Hand {
        grip: Some(Mat4::IDENTITY),
        trigger: Some(trigger),
        ..Default::default()
    }
}

#[test]
fn active_zero_is_distinct_from_inactive_or_invalid() {
    let bad = Hand {
        trigger: Some(f32::NAN),
        squeeze: Some(-1.),
        stick: Some(Vec2::new(0., f32::INFINITY)),
        primary: Some(false),
        ..Default::default()
    }
    .validated();
    assert_eq!(bad.trigger, None);
    assert_eq!(bad.squeeze, Some(0.));
    assert_eq!(bad.stick, None);
    assert_eq!(bad.primary, Some(false));
    assert_eq!(bad.secondary, None);
    let clamped = Hand {
        stick: Some(Vec2::new(-2., 0.6)),
        ..hand(2.)
    }
    .validated();
    assert_eq!(clamped.trigger, Some(1.));
    assert_eq!(clamped.stick, Some(Vec2::new(-1., 0.6)));
}

#[test]
fn grip_and_aim_require_valid_components_and_share_the_world_transform() {
    use xr::SpaceLocationFlags as F;
    let mut loc = xr::SpaceLocation {
        location_flags: F::POSITION_VALID,
        pose: xr::Posef::IDENTITY,
    };
    assert!(pose(loc).is_none());
    loc.location_flags |= F::ORIENTATION_VALID;
    loc.pose.position.z = -1.;
    let aim = pose(loc);
    loc.pose.position.x = f32::NAN;
    let raw = Hand {
        grip: pose(loc),
        aim,
        ..hand(0.7)
    };
    let world =
        Mat4::from_translation(Vec3::Y) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let h = raw.in_world(world);
    assert_eq!(h.grip, None);
    assert!(h
        .aim
        .unwrap()
        .transform_point3(Vec3::ZERO)
        .abs_diff_eq(vec3(-1., 1., 0.), 1e-5));
    assert_eq!(h.trigger, raw.trigger);
}

#[test]
fn independent_hysteresis_and_reconnect_while_held() {
    let mut f = Feedback::default();
    let mut pulses = Vec::new();
    let invisible = Hand {
        trigger: Some(0.),
        ..Default::default()
    };
    for pair in [
        [hand(1.), hand(0.)],
        [hand(0.25), hand(0.75)],
        [hand(0.75), hand(1.)],
        [hand(0.5), hand(0.)],
        [hand(1.), invisible],
        [hand(0.), hand(1.)],
        [Hand::default(), hand(0.)],
        [hand(1.), hand(1.)],
    ] {
        f.update(&pair, |i| {
            pulses.push(i);
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(pulses, [1, 0, 1]);
}

#[test]
fn focus_profile_and_skipped_frames_disarm_both_hands() {
    let mut c = Controllers {
        actions: None,
        state: State {
            focused: true,
            feedback: Some(Feedback::default()),
        },
    };
    let empty = [Hand::default(); 2];
    #[derive(Debug)]
    enum Interrupt {
        Focus,
        Profile,
        SkippedFrame,
    }
    for reason in [
        Interrupt::Focus,
        Interrupt::Profile,
        Interrupt::SkippedFrame,
    ] {
        let unexpected = |_| panic!("unexpected pulse after {reason:?}");
        c.state
            .sample(true, || Ok(()), || Ok([hand(0.); 2]), unexpected)
            .unwrap();
        match reason {
            Interrupt::Focus => {
                c.focus(false);
                assert_eq!(
                    c.state
                        .sample(true, || panic!(), || panic!(), unexpected)
                        .unwrap(),
                    empty
                );
                c.focus(true);
            }
            Interrupt::Profile => c.profile_changed(),
            Interrupt::SkippedFrame => {
                let mut synced = false;
                assert_eq!(
                    c.state
                        .sample(
                            false,
                            || {
                                synced = true;
                                Ok(())
                            },
                            || panic!(),
                            unexpected
                        )
                        .unwrap(),
                    empty
                );
                assert!(synced);
            }
        }
        let held = [hand(1.); 2];
        assert_eq!(
            c.state
                .sample(true, || Ok(()), || Ok(held), unexpected)
                .unwrap(),
            held
        );
    }
}

#[test]
fn apartment_reads_both_hands_once_without_pulses() {
    let mut state = State {
        focused: true,
        ..Default::default()
    };
    let synced = std::cell::Cell::new(false);
    for value in [0., 1.] {
        let hands = [hand(value), Hand::default()];
        let result = state
            .sample(
                true,
                || {
                    assert!(!synced.replace(true));
                    Ok(())
                },
                || {
                    assert!(synced.replace(false));
                    Ok(hands)
                },
                |_| panic!(),
            )
            .unwrap();
        assert_eq!(result, hands);
    }
    assert_eq!(
        state.sample(
            true,
            || Err(E::ERROR_SESSION_LOST),
            || panic!(),
            |_| panic!()
        ),
        Err(E::ERROR_SESSION_LOST)
    );
}

#[test]
fn haptic_failure_is_reported_once_and_session_loss_propagates() {
    let mut feedback = Feedback::default();
    for attempt in 0..2 {
        feedback.update(&[hand(0.); 2], |_| panic!()).unwrap();
        let mut calls = Vec::new();
        feedback
            .update(&[hand(1.); 2], |i| {
                calls.push(i);
                Err(E::ERROR_RUNTIME_FAILURE)
            })
            .unwrap();
        assert_eq!(calls, [0, 1]);
        for hand in &mut feedback.0 {
            assert_eq!(
                hand.pending.take(),
                (attempt == 0).then_some(E::ERROR_RUNTIME_FAILURE)
            );
        }
    }
    for error in [E::ERROR_SESSION_LOST, E::ERROR_INSTANCE_LOST] {
        feedback.update(&[hand(0.); 2], |_| panic!()).unwrap();
        assert_eq!(feedback.update(&[hand(1.); 2], |_| Err(error)), Err(error));
    }
}
