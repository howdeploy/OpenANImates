use super::*;
use glam::{vec3, Vec3};
use xr::sys::Result as E;

fn profile_a() -> xr::Path {
    xr::Path::from_raw(1)
}
fn profile_b() -> xr::Path {
    xr::Path::from_raw(2)
}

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
        touch: Touch {
            index_curl: Some(f32::INFINITY),
            ..Default::default()
        },
        trigger: Some(f32::NAN),
        squeeze: Some(-1.),
        stick: Some(Vec2::new(0., f32::INFINITY)),
        primary: Some(false),
        ..Default::default()
    }
    .validated();
    assert_eq!(bad.touch.index_curl, None);
    assert_eq!(bad.trigger, None);
    assert_eq!(bad.squeeze, Some(0.));
    assert_eq!(bad.stick, None);
    assert_eq!(bad.primary, Some(false));
    assert_eq!(bad.secondary, None);
    let clamped = Hand {
        touch: Touch {
            index_curl: Some(1.2),
            ..Default::default()
        },
        stick: Some(Vec2::new(-2., 0.6)),
        ..hand(2.)
    }
    .validated();
    assert_eq!(clamped.touch.index_curl, Some(1.));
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
        joints: Some([Vec3::NEG_Z; 25]),
        grip: pose(loc),
        aim,
        ..hand(0.7)
    };
    let world =
        Mat4::from_translation(Vec3::Y) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let grip = Mat4::from_translation(Vec3::X);
    let valid = Hand {
        grip: Some(grip),
        ..raw
    }
    .in_world(world);
    assert_eq!(valid.grip, Some(world * grip));
    let h = raw.in_world(world);
    assert_eq!(h.grip, None);
    assert!(h
        .joints
        .unwrap()
        .iter()
        .all(|p| p.abs_diff_eq(vec3(-1., 1., 0.), 1e-5)));
    assert!(h
        .aim
        .unwrap()
        .transform_point3(Vec3::ZERO)
        .abs_diff_eq(vec3(-1., 1., 0.), 1e-5));
    assert_eq!(h.trigger, raw.trigger);
}

#[test]
fn finger_contact_neither_clicks_nor_consumes_the_next_pulse() {
    let mut c = grid();
    let mut h = hand(0.);
    assert!(grid_frame(&mut c, [h; 2], [profile_a(); 2]).is_empty());
    h.touch = Touch {
        primary: Some(true),
        secondary: Some(true),
        stick: Some(true),
        rest: Some(true),
        trigger: Some(true),
        thumb_near: Some(true),
        index_near: Some(true),
        index_curl: Some(1.),
    };
    assert!(grid_frame(&mut c, [h; 2], [profile_a(); 2]).is_empty());
    h.trigger = Some(1.);
    assert_eq!(grid_frame(&mut c, [h; 2], [profile_a(); 2]), [0, 1]);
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
        f.update(&pair, [profile_a(); 2], |i| {
            pulses.push(i);
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(pulses, [1, 0, 1]);
}

fn grid() -> Controllers {
    Controllers {
        actions: None,
        optical: None,
        state: State {
            focus: Focus::Focused,
            feedback: Some(Feedback::default()),
        },
    }
}

fn grid_frame(c: &mut Controllers, hands: [Hand; 2], profiles: [xr::Path; 2]) -> Vec<usize> {
    let mut pulses = Vec::new();
    let synced = std::cell::Cell::new(false);
    let result = c
        .state
        .sample(
            true,
            || {
                synced.set(true);
                Ok(())
            },
            || Ok(hands),
            || {
                assert!(synced.get());
                Ok(profiles)
            },
            |i| {
                pulses.push(i);
                Ok(())
            },
        )
        .unwrap();
    assert_eq!(result, hands);
    pulses
}

fn assert_inactive(c: &mut Controllers) {
    assert_eq!(
        c.state
            .sample(true, || panic!(), || panic!(), || panic!(), |_| panic!())
            .unwrap(),
        [Hand::default(); 2]
    );
}

#[test]
fn late_focus_cannot_resume_input_after_shutdown() {
    let mut c = grid();
    c.shutdown();
    c.focus(false);
    c.focus(true);
    assert_inactive(&mut c);
}

#[test]
fn profile_change_disarms_only_the_replaced_hand_before_feedback() {
    let mut c = grid();
    let held = [hand(1.); 2];
    let released = [hand(0.); 2];
    assert!(grid_frame(&mut c, released, [profile_a(), profile_a()]).is_empty());
    assert_eq!(grid_frame(&mut c, held, [profile_b(), profile_a()]), [1]);
    assert!(grid_frame(&mut c, released, [profile_b(), xr::Path::NULL]).is_empty());
    assert_eq!(grid_frame(&mut c, held, [profile_b(), xr::Path::NULL]), [0]);
    assert!(grid_frame(&mut c, released, [profile_a(), profile_a()]).is_empty());
    assert!(grid_frame(&mut c, [hand(0.5); 2], [profile_b(), xr::Path::NULL]).is_empty());
    assert!(grid_frame(&mut c, held, [profile_a(), profile_a()]).is_empty());
}

#[test]
fn focus_loss_and_skipped_frames_require_a_fresh_press() {
    for skip in [false, true] {
        let mut c = grid();
        let held = [hand(1.); 2];
        let released = [hand(0.); 2];
        assert!(grid_frame(&mut c, released, [profile_a(); 2]).is_empty());
        if skip {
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
                        || panic!(),
                        |_| panic!()
                    )
                    .unwrap(),
                [Hand::default(); 2]
            );
            assert!(synced);
        } else {
            c.focus(false);
            assert_inactive(&mut c);
            c.focus(true);
        }
        assert!(grid_frame(&mut c, held, [profile_a(); 2]).is_empty());
        assert!(grid_frame(&mut c, released, [profile_a(); 2]).is_empty());
        assert_eq!(grid_frame(&mut c, held, [profile_a(); 2]), [0, 1]);
    }
}

#[test]
fn apartment_reads_both_hands_once_without_pulses() {
    let mut state = State {
        focus: Focus::Focused,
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
                || panic!(),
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
        feedback
            .update(&[hand(0.); 2], [profile_a(); 2], |_| panic!())
            .unwrap();
        let mut calls = Vec::new();
        feedback
            .update(&[hand(1.); 2], [profile_a(); 2], |i| {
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
        feedback
            .update(&[hand(0.); 2], [profile_a(); 2], |_| panic!())
            .unwrap();
        assert_eq!(
            feedback.update(&[hand(1.); 2], [profile_a(); 2], |_| Err(error)),
            Err(error)
        );
    }
}

#[test]
fn active_apartment_sticks_receive_only_valid_profiles() {
    let mut state = State {
        focus: Focus::Focused,
        ..Default::default()
    };
    let hands = [Hand {
        stick: Some(Vec2::ZERO),
        ..hand(0.)
    }; 2];
    let result = state
        .sample(
            true,
            || Ok(()),
            || Ok(hands),
            || Ok([profile_a(), xr::Path::NULL]),
            |_| panic!(),
        )
        .unwrap();
    assert_eq!(result[0].stick_profile, Some(profile_a()));
    assert_eq!(result[1].stick_profile, None);
}
