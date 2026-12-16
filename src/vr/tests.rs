use super::*;

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a local humanoid VRM"]
fn vr_local_avatar_grab_to_rendered_pose() {
    use crate::ui::rig::{Rig, RoomMotion};
    use crate::Target::{Head, LeftHand, RightHand};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").expect("VRM path");
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    let model = rig.frame(None, &state, None);
    let m = Mat4::from_scale_rotation_translation(
        Vec3::splat(1.09),
        Quat::from_rotation_y(0.35),
        vec3(0.42, 1., -0.8),
    );
    let mut r = Room::default();
    r.eye = m.transform_point3(model.anchor(Head).unwrap()) + Vec3::Z * 0.68;
    r.body_space.update(&model, m, r.eye);
    r.vr_body_shape(&model, m);
    let targets = [LeftHand, RightHand];
    let starts = targets.map(|t| m.transform_point3(model.anchor(t).unwrap()));
    r.vr_contact(&model, m);
    for (i, p) in starts.into_iter().enumerate() {
        let grip = p + Vec3::Z * 0.09;
        r.vr.raw_grip[i] = Some(grip);
        r.vr.input.pads[i].grip = Some(Mat4::from_translation(grip));
        r.vr.input.pads[i].grab = 1.;
        r.vr.constrain(&r.body_space, r.eye);
        eprintln!(
            "Wrist {i}, corrected palm distance {:.3}, occlusion {:.3}",
            r.vr.input.pads[i]
                .grip
                .unwrap()
                .w_axis
                .truncate()
                .distance(p),
            r.body_space.grip(r.eye, p, 0.008).distance(p)
        );
        r.vr_grab(i);
        assert!(
            r.vr.input.pads[i]
                .grip
                .unwrap()
                .w_axis
                .truncate()
                .distance(p)
                < 0.16,
            "displayed palm outside wrist capture range"
        );
    }
    let delta = vec3(0., 0.055, 0.07);
    for grip in r.vr.raw_grip.iter_mut().flatten() {
        *grip += delta;
    }
    r.vr_contact(&model, m);
    let goals = r.vr_wrist_goals();
    eprintln!("Contact on both hands {:?}", r.vr.touching);
    assert_eq!(r.vr.touching, [true, true]);
    assert!(
        goals.iter().all(Option::is_some),
        "capture failed {goals:?}"
    );
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        vr_wrists: goals,
        ..Default::default()
    });
    let after = rig.frame(None, &state, None);
    for (i, t) in targets.into_iter().enumerate() {
        let actual = m.transform_point3(after.anchor(t).unwrap());
        let error = actual.distance(starts[i] + delta);
        eprintln!(
            "Hand {i} displacement {:?}, error {error:.4} m",
            actual - starts[i]
        );
        assert!(error < delta.length() * 0.7);
        r.vr.input.pads[i].grab = 0.;
    }
    r.vr_contact(&after, m);
    assert_eq!(r.vr_wrist_goals(), [None; 2]);
}

#[test]
fn television_panel_can_open_and_close_without_changing_the_view() {
    let mut room = Room::default();
    room.vr.head = Mat4::from_translation(vec3(0., 1.5, 0.));
    let start = room.eye;
    room.tv.visible = true;
    let s = room.vr_surface().unwrap();
    assert!(s.pose.w_axis.z < -0.5);
    room.vr_ui_close();
    assert!(!room.tv.visible && !room.vr_ui_active() && room.eye == start);
}

#[test]
fn controller_grab_moves_settings_and_release_pins_them() {
    let mut room = Room::default();
    room.vr.head = Mat4::IDENTITY;
    let mut current = Input::default();
    current.settings = true;
    assert!(room.vr_settings_input(current, Input::default(), 0.016));
    let start = room.vr.settings.pose.unwrap();
    current.settings = false;
    let mut old = current;
    current.pads[0].grab = 1.;
    current.pads[0].grip = Some(Mat4::IDENTITY);
    room.vr_settings_input(current, old, 0.016);
    old = current;
    current.pads[0].grip = Some(Mat4::from_translation(Vec3::X * 0.2));
    room.vr_settings_input(current, old, 0.016);
    let moved = room.vr.settings.pose.unwrap();
    assert!((moved.w_axis.x - start.w_axis.x - 0.2).abs() < 0.001);
    assert!(moved.z_axis.truncate().dot(-moved.w_axis.truncate()) > 0.);
    current.pads[0].grab = 0.;
    room.vr_settings_input(current, old, 0.016);
    assert_eq!(room.vr.settings.pose, Some(moved));
    current.cancel = true;
    room.vr_settings_input(current, old, 0.016);
    assert!(room.vr.settings.pose.is_none());
}

#[test]
fn vr_torso_contact_uses_skeleton_without_named_torso_anchor() {
    let mut r = Room::default();
    let mut model = Model::default();
    model.anchors.push((crate::Target::Head, Vec3::Y * 1.72));
    model.anchors.push((crate::Target::Backside, Vec3::Y * 0.9));
    r.eye = vec3(0., 1.24, 0.71);
    r.body_space.update(&model, Mat4::IDENTITY, r.eye);
    r.vr.input.pads[0].grip = Some(Mat4::from_translation(vec3(0., 1.24, 0.14)));
    r.vr_contact(&model, Mat4::IDENTITY);
    assert!(matches!(r.vr.contact, Some((crate::Target::Torso, _))));
    r.vr.input.pads[0].grip = Some(Mat4::from_translation(vec3(0., 1.24, 0.62)));
    r.vr_contact(&model, Mat4::IDENTITY);
    assert!(r.vr.contact.is_none());
}

#[test]
fn body_blocks_tracked_fingers_at_multiple_avatar_scales() {
    for scale in [0.8, 1.3] {
        let mut room = Room::default();
        let mut model = Model::default();
        model.anchors.push((crate::Target::Head, Vec3::Y * 1.6));
        model.anchors.push((crate::Target::Backside, Vec3::Y * 0.9));
        let m = Mat4::from_scale(Vec3::splat(scale));
        let head = m.transform_point3(Vec3::Y * 1.6);
        let eye = head + Vec3::Z * 0.62;
        room.body_space.update(&model, m, eye);
        for i in 0..2 {
            room.vr.input.pads[i].grip = Some(Mat4::from_translation(head));
            room.vr.constrain(&room.body_space, eye);
            assert!(room.vr.fingertip(i).unwrap().distance(head) > 0.134);
        }
    }
}

#[test]
fn vr_close_approach_and_side_reach_without_eye_ray_barrier() {
    let mut r = Room::default();
    let mut m = Model::default();
    m.anchors.push((crate::Target::Head, Vec3::Y * 1.65));
    m.anchors.push((crate::Target::Backside, Vec3::Y * 0.9));
    let eye = vec3(0., 1.65, 0.65);
    r.body_space.update(&m, Mat4::IDENTITY, eye);
    assert_eq!(
        r.body_space.vr_step(eye, vec3(0.20, 1.65, 0.21)),
        Some(true)
    );
    assert_eq!(r.body_space.vr_step(eye, vec3(0., 1.65, 0.10)), Some(false));
    let side = vec3(0.145, 1.65, -0.15);
    assert_eq!(
        r.body_space.vr_joint_push(None, side, 0.01, eye),
        Vec3::ZERO
    );
    let front = vec3(0., 1.65, 0.16);
    let behind = vec3(0., 1.65, -0.16);
    assert!((behind + r.body_space.vr_joint_push(Some(front), behind, 0.01, eye)).z > 0.10);
}

#[test]
fn sofa_exit_does_not_run_desktop_animation() {
    let mut room = Room::default();
    room.eye = vec3(2., 1.55, 7.45);
    room.vr.head = Mat4::from_translation(room.eye);
    let start = room.eye;
    assert!(room.vr_station(Object::Sofa, super::super::Action::Sit));
    assert!(room.seat == Some(Object::Sofa) && room.motion.is_none());
    room.vr_station(Object::Sofa, super::super::Action::Stand);
    assert!(room.eye.abs_diff_eq(start, 0.001));
}

#[test]
fn asymmetric_frustum_maps_to_opengl_edges() {
    let f = xr::Fovf {
        angle_left: -0.9,
        angle_right: 0.72,
        angle_up: 0.77,
        angle_down: -0.88,
    };
    let vp = projection(f);
    for (x, y, z, expected) in [
        (f.angle_left, f.angle_down, 0.025, vec3(-1., -1., -1.)),
        (f.angle_right, f.angle_up, 80., vec3(1., 1., 1.)),
    ] {
        let p = vec3(x.tan(), y.tan(), -1.) * z;
        assert!(vp.project_point3(p).abs_diff_eq(expected, 1e-5));
    }
}

#[test]
fn floor_and_local_tracking_snap_around_current_head() {
    for floor in [true, false] {
        let mut vr = Vr::default();
        let start = vec3(2., 1.58, -1.);
        let y = if floor { 1.75 } else { 0. };
        let raw = Mat4::from_translation(vec3(2., y, 0.3));
        let (p, _) = vr.track(raw, start, 0., floor, None);
        assert!(p.abs_diff_eq(vec3(2., if floor { y } else { 1.58 }, -1.), 1e-5));
        let raw = Mat4::from_translation(Vec3::X * 0.25) * raw;
        let (p2, _) = vr.track(raw, p, 0., floor, None);
        assert!(p2.abs_diff_eq(p + Vec3::X * 0.25, 1e-5));
        let mut input = Input::default();
        input.pads[1].stick.x = 1.;
        input.pads[1].grip = Some(raw * Mat4::from_translation(Vec3::NEG_Z * 0.5));
        for _ in 0..2 {
            let (after, q) = vr.track(raw, p2, 0., floor, Some(input));
            assert!(after.abs_diff_eq(p2, 1e-5));
            assert!((vr.yaw + std::f32::consts::FRAC_PI_6).abs() < 1e-5);
            let grip = vr.input.pads[1].grip.unwrap().w_axis.truncate();
            assert!(grip.abs_diff_eq(after + q * Vec3::NEG_Z * 0.5, 1e-5));
        }
    }
}

#[test]
fn quick_menu_stands_without_toggling_ceiling() {
    let mut room = Room::default();
    room.seat = Some(Object::Sofa);
    let ceiling = room.ceiling;
    room.quick_input(egui::vec2(0., 1.), true, false);
    assert!(room.stand_requested && room.ceiling == ceiling);
}
#[test]
fn grip_uses_the_nearby_device_and_free_hand() {
    let mut room = Room::default();
    room.vr_grab(1);
    assert!(!room.busy_hand());
    let place = room.phone.hit_box().0;
    room.vr.input.pads[0].grip = Some(Mat4::from_translation(place));
    room.vr_grab(0);
    assert!(room.phone.held && room.phone.hand == HandSide::Left);
    room.vr.input.pads[0].grip = Some(Mat4::from_translation(phone::SPOTS[1].1));
    room.vr_grab(0);
    assert!(!room.phone.held && room.phone.spot == 1);
    room.vr.input.pads[1].grip = Some(Mat4::from_translation(room.remote.home()));
    room.vr_grab(1);
    assert!(room.remote.held && room.remote.hand == HandSide::Right);
    assert!(room.remote.touch_button(vec3(0., 0.015, 0.002)));
    assert_eq!(room.remote.strip_state()["on"], true);
    assert!(!room.remote.touch_button(Vec3::splat(1.)));
    room.vr_grab(1);
    assert!(!room.remote.held);
}

#[test]
fn menu_ray_and_touch_do_not_fire_through_the_back() {
    let pose = Mat4::from_translation(vec3(0., 0., -0.6));
    let aim = Mat4::from_translation(vec3(0.1, 0., 0.));
    assert!(intersect(aim, pose)
        .unwrap()
        .abs_diff_eq(vec3(0.1, 0., 0.), 1e-5));
    assert!(intersect(aim * Mat4::from_rotation_y(std::f32::consts::PI), pose).is_none());
    assert!(intersect(pose, aim).is_none());
    let mut room = Room::default();
    let lamp = room.lamp;
    room.vr.quick = true;
    room.quick_input(egui::vec2(1., 0.), false, false);
    assert_eq!(room.vr.sector, Some(1));
    room.quick_input(egui::Vec2::ZERO, true, false);
    assert_eq!(room.lamp, !lamp);
    assert!(!room.vr.quick);
}

#[test]
fn contact_is_in_avatar_space_and_stops_when_tracking_is_lost() {
    let mut room = Room::default();
    let mut model = Model::default();
    model.anchors.push((crate::Target::Head, Vec3::Y));
    let transform =
        Mat4::from_scale_rotation_translation(Vec3::splat(1.5), Quat::IDENTITY, Vec3::X);
    let at = transform.transform_point3(Vec3::Y);
    for i in 0..2 {
        room.vr.input.pads[i].grip = Some(Mat4::from_translation(at));
        room.vr_contact(&model, transform);
        let Some((crate::Target::Head, point)) = room.vr.contact else {
            panic!("no contact")
        };
        // A straight index reaches the head first. Compare in world metres
        // to catch accidental use of the scaled avatar coordinates.
        let tip = room.vr.fingertip(i).unwrap();
        assert!(transform.transform_point3(point).abs_diff_eq(tip, 1e-5));
        assert!(tip.distance(at) < 0.15);
        room.vr.input.pads[i].grip = None;
        room.vr_contact(&model, transform);
        assert!(room.vr.contact.is_none());
    }
}

#[test]
fn mandarin_tracks_palm_and_throw_origin_on_both_hands() {
    for i in 0..2 {
        let mut r = Room::default();
        let grip = Mat4::from_translation(tableware::centre(0)) * Mat4::from_rotation_z(0.75);
        r.vr.input.pads[i].grip = Some(grip);
        r.vr.baked_in_hand[i] = Some(0);
        let hand = r.vr.hand(i).unwrap();
        let centre = r.vr.tableware_pose()[i]
            .1
            .transform_point3(tableware::centre(0));
        let local = hand.inverse().transform_point3(centre);
        assert!(local.distance(-Vec3::Y * 0.04) < 1e-5, "{local:?}");
        assert!(
            r.vr_carried(i)
                .unwrap()
                .1
                .w_axis
                .truncate()
                .distance(centre)
                < 1e-5
        );
    }
}
#[test]
fn hands_aim_forward_and_fingers_move_independently() {
    let mut vr = Vr::default();
    for i in 0..2 {
        let pad = Pad {
            grip: Some(Mat4::from_rotation_x(0.75)),
            aim: Some(Mat4::IDENTITY),
            ..Default::default()
        };
        vr.input.pads[i] = pad;
        let hand = vr.hand(i).unwrap();
        assert!(hand.z_axis.truncate().abs_diff_eq(Vec3::Z, 1e-5));
        assert!(hand.transform_point3(Vec3::ZERO).length() < 1e-5);
        let tip = vr.fingertip(i).unwrap();
        assert!(tip.z < -0.105);
        vr.curls[i] = Pad { grab: 1., ..pad }.curls();
        assert!(tip.abs_diff_eq(vr.fingertip(i).unwrap(), 1e-5));
        vr.curls[i] = Pad { trigger: 1., ..pad }.curls();
        let bent = vr.fingertip(i).unwrap();
        assert!(bent.z > tip.z + 0.07);
        assert!(bent.x * SIDES[i].sign() < -0.02);
        assert!(
            Pad {
                thumb_touch: true,
                ..pad
            }
            .curls()
            .z > 0.8
        );
    }
}

#[test]
#[ignore = "Requires an installed OpenXR runtime"]
fn probe_runtime() {
    let entry = xr::Entry::linked(&()).unwrap();
    let extensions = entry.enumerate_extensions().unwrap();
    assert!(
        extensions.khr_opengl_enable,
        "XR_KHR_opengl_enable unavailable"
    );
    let instance = entry
        .create_instance(
            &xr::ApplicationInfo {
                application_name: "OpenANImates diagnostics",
                application_version: 1,
                engine_name: "OpenANImates",
                engine_version: 1,
                api_version: xr::Version::new(1, 0, 0),
            },
            &xr::ExtensionSet::default(),
            &[],
            &(),
        )
        .unwrap();
    println!(
        "OpenXR runtime: {}. OpenGL supported.",
        instance.properties().unwrap().runtime_name
    );
    let system = instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY);
    println!("Headset: {system:?}");
    if let Ok(id) = system {
        println!(
            "System: {}",
            instance.system_properties(id).unwrap().system_name
        );
    }
}
#[test]
fn walking_preserves_the_gap_between_tracked_and_displayed_hands() {
    let mut r = Room::default();
    let step = Vec3::new(0.018, 0., -0.01);
    for i in 0..2 {
        let p = Vec3::Y + Vec3::X * i as f32;
        r.vr.raw_grip[i] = Some(p);
        r.vr.input.pads[i].grip = Some(Mat4::from_translation(p + Vec3::Z * 0.03));
    }
    r.vr_translate(step);
    for i in 0..2 {
        let grip = r.vr.input.pads[i].grip.unwrap().w_axis.truncate();
        assert!((grip - r.vr.raw_grip[i].unwrap()).abs_diff_eq(Vec3::Z * 0.03, 1e-6));
    }
}
#[test]
fn leaving_vr_clears_transient_attention() {
    let mut r = Room::default();
    r.phone.held = true;
    r.observe_room(&Model::default(), Mat4::IDENTITY, 0.01);
    assert!(r.room_observation().is_some());
    r.vr_leave();
    assert!(r.room_observation().is_none());
}
// These tests inject a tracked frame after pose conversion, without an XR runtime.
#[cfg(test)]
mod routing_tests {
    use super::*;
    fn frame(r: &mut Room) {
        r.vr_dispatch(1., 1. / 90., true, egui::Vec2::ZERO, None);
    }
    fn ready() -> Room {
        let mut r = Room::default();
        r.vr.input.pads[0].grip = Some(Mat4::from_translation(tableware::centre(0)));
        r.vr.previous = Some(r.vr.input);
        r.vr.input.pads[0].grab = 1.;
        r
    }
    #[test]
    fn sofa_wheel_stays_in_room_until_cancelled() {
        let mut r = Room::default();
        r.vr.head = Mat4::from_translation(vec3(0., 1.6, 0.));
        r.vr.input.pads[0].grip = Some(Mat4::from_translation(vec3(-0.23, 1.3, -0.5)));
        r.vr.previous = Some(r.vr.input);
        r.eye = super::super::super::furniture::SOFA + vec3(1.2, 1., 0.);
        r.wheel = Some(Object::Sofa);
        assert!(!r.actions(Object::Sofa).is_empty());
        let target = vec3(0.35, 1.1, -2.);
        r.vr.hand_menu.pin_object(r.vr.head, Some(target), 0.75);
        let panel = r.vr.panel();
        assert!(panel
            .w_axis
            .truncate()
            .abs_diff_eq(vec3(0.13125, 1.4125, -0.75), 1e-5));
        assert!(!r.vr.hand_menu_open());
        r.vr.head = Mat4::from_translation(vec3(0.3, 1.45, 0.1)) * Mat4::from_rotation_y(0.56);
        r.vr.input.pads[0].grip = Some(Mat4::IDENTITY);
        frame(&mut r);
        assert_eq!(r.vr.panel(), panel);
        assert!(r.wheel == Some(Object::Sofa));
        r.vr.input.pads[0].grip = None;
        frame(&mut r);
        assert_eq!(r.vr.panel(), panel);
        r.vr.input.cancel = true;
        frame(&mut r);
        assert!(r.wheel.is_none() && r.vr.hand_menu.anchor.is_none());
        r.vr.hand_menu.pin_object(r.vr.head, Some(target), 0.75);
        assert_ne!(r.vr.panel(), panel);
    }
    #[test]
    fn grip_alone_grabs_once() {
        let mut r = ready();
        frame(&mut r);
        frame(&mut r);
        assert_eq!(r.vr.baked_in_hand[0], Some(0));
    }
    #[test]
    fn quick_menu_consumes_simultaneous_grip() {
        let mut r = ready();
        r.vr.input.menu = true;
        frame(&mut r);
        assert!(r.vr.quick);
        assert!(!r.vr_occupied(0));
    }
    #[test]
    fn only_y_opens_settings_and_b_still_goes_back() {
        let mut r = ready();
        r.vr.input.pads[0].grab = 0.;
        r.vr.input.cancel = true;
        frame(&mut r);
        assert!(!r.vr_settings_visible());
        r.vr.input.cancel = false;
        r.vr.input.settings = true;
        frame(&mut r);
        assert!(r.vr_settings_visible());
        r.vr.input.settings = false;
        frame(&mut r);
        r.vr.input.cancel = true;
        frame(&mut r);
        assert!(!r.vr_settings_visible());
        r.vr.input.cancel = false;
        r.tv.visible = true;
        frame(&mut r);
        r.vr.input.cancel = true;
        frame(&mut r);
        assert!(!r.tv.visible && !r.vr_settings_visible());
    }
    #[test]
    fn settings_consumes_simultaneous_grip() {
        let mut r = ready();
        r.vr.input.settings = true;
        frame(&mut r);
        assert!(r.vr.settings.pose.is_some());
        assert!(!r.vr_occupied(0));
    }
    #[test]
    fn changing_input_source_requires_a_fresh_grip() {
        let mut r = ready();
        r.vr.previous.as_mut().unwrap().pads[0].joints = Some([Vec3::ZERO; 25]);
        frame(&mut r);
        assert!(!r.vr_occupied(0));
        r.vr.input.pads[0].grab = 0.;
        frame(&mut r);
        r.vr.input.pads[0].grab = 1.;
        frame(&mut r);
        assert!(r.vr_occupied(0));
    }
    #[test]
    fn reconnect_while_squeezing_does_not_pick_up() {
        let mut r = ready();
        r.vr.previous = Some(Input::default());
        frame(&mut r);
        assert!(!r.vr_occupied(0));
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a local humanoid VRM"]
fn vr_local_gpu_contact_equivalence() {
    use crate::ui::rig::{gpu_skin::Plan, Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    rig.hide_shadow = true;
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    let Some((plan, _)) = rig.fragments.as_ref().and_then(|a| Plan::build(&rig, a, 16384)) else {
        eprintln!("No eligible primitives, CPU fallback");
        return;
    };
    rig.gpu_skin = Some(plan);
    let state = crate::Companion::default();
    let pose = |gpu| rig.frame_interactive(None, &state, None, None, &mut Default::default(),
        &mut Default::default(), &mut Default::default(), gpu);
    let full = pose(false);
    let mixed = pose(true);
    assert!(mixed.gpu_skin.is_some());
    assert!(!mixed.vr_skin.is_empty());
    assert_eq!(full.vr_skin, mixed.vr_skin);
    for target in [crate::Target::Head, crate::Target::LeftHand, crate::Target::RightHand] {
        assert_eq!(full.anchor(target), mixed.anchor(target));
    }
    eprintln!("VR CPU faces {} -> {}, contact points {}",full.faces.len(),mixed.faces.len(),mixed.vr_skin.len());
}
