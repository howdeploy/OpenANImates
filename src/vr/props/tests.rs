use super::*;
use glam::vec3;
fn at(p: &Props, id: Item) -> Vec3 {
    p.matrix(id).unwrap().w_axis.truncate()
}

#[test]
fn release_velocity_uses_hand_motion_at_different_refresh_rates() {
    for hz in [60., 72., 90., 120.] {
        let mut s = Motion::default();
        for frame in 0..=24 {
            let t = frame as f32 / hz;
            s.sample(
                Item::Baked(2),
                Mat4::from_rotation_translation(Quat::from_rotation_z(t * 4.), Vec3::X * t * 2.),
                1. / hz,
            );
        }
        assert!(s.v.abs_diff_eq(Vec3::X * 2., 0.025));
        assert!(s.w.abs_diff_eq(Vec3::Z * 4., 0.05));
        s.sample(
            Item::Baked(2),
            Mat4::from_translation(Vec3::Y * 2.),
            1. / hz,
        );
        assert_eq!(s.v, Vec3::ZERO);
    }
}

#[test]
fn rapid_throw_hits_wall_and_settles_without_audio_chatter() {
    let r = Room::default();
    let mut p = Props::default();
    let id = Item::Baked(0);
    p.release(
        id,
        Mat4::from_translation(vec3(2.65, 2.52, 0.)),
        Vec3::X * 9.,
        Vec3::Y * 4.,
    );
    p.sim.sync(Props::boxes(&r), &r.body_space.1);
    let mut sounds = 0;
    for _ in 0..420 {
        p.advance(1. / 60., |_, _, _| sounds += 1);
        let pos = at(&p, id);
        assert!(pos.x < 2.96 && pos.y > 0.02, "{pos:?}");
    }
    assert!((1..17).contains(&sounds), "sounds {sounds}");
    assert!(
        p.sim
            .velocity(p.sim.keys().next().unwrap())
            .unwrap()
            .0
            .length()
            < 0.1
    );
}

#[test]
fn table_supports_props_and_regrab_clears_body() {
    let mut r = Room::default();
    let id = Item::Baked(4);
    let pos = vec3(-1.32, 1.02, 6.31);
    r.vr.items
        .release(id, Mat4::from_translation(pos), Vec3::ZERO, Vec3::ZERO);
    for _ in 0..150 {
        r.vr_simulate(1. / 72.);
    }
    let now = at(&r.vr.items, id);
    assert!((now.y - 0.826).abs() < 0.01, "{now:?}");
    assert!(r.vr.items.ray(now + Vec3::Y, -Vec3::Y, 1.2).is_some());
    assert!(!r.vr_pickup(0, tableware::centre(4)));
    assert!(r.vr_pickup(0, now));
    assert_eq!(r.vr.baked_in_hand[0], Some(4));
    assert!(r.vr.items.empty());
}
#[test]
fn mobile_props_can_be_scattered_and_picked_up_from_floor() {
    for o in [
        Object::Remote,
        Object::Phone,
        Object::Mug,
        Object::Book(1),
        Object::Game(0),
        Object::Kit(1),
    ] {
        let mut r = Room::default();
        let id = Item::Prop(o);
        let pos = vec3(-0.15, 0.43, 5.4);
        r.vr.items
            .release(id, Mat4::from_translation(pos), Vec3::ZERO, Vec3::ZERO);
        for _ in 0..90 {
            r.vr_simulate(1. / 60.);
        }
        let now = at(&r.vr.items, id);
        assert!(now.y < 0.18 && now.y > 0., "{now:?}");
        let (target, _) = r.aim_from(true, now + Vec3::Y, -Vec3::Y);
        assert!(target == Some(o));
        assert!(r.vr_pickup(1, now));
        assert!(r.vr_occupied(1));
        assert!(r.vr.items.empty());
    }
}
#[test]
fn interrupted_hold_can_release_without_a_velocity_spike() {
    let mut r = Room::default();
    let grip = Mat4::from_translation(tableware::centre(0));
    r.vr.input.pads[0].grip = Some(grip);
    r.vr.input.pads[0].grab = 1.;
    r.vr_grab(0);
    r.vr.input.pads[0].grip = None;
    r.vr_throw_input(0.01);
    r.vr.input.pads[0].grip = Some(Mat4::from_translation(Vec3::X * 0.06) * grip);
    r.tv.visible = true;
    r.vr_throw_input(0.01);
    assert!(r.vr.items.empty());
    r.tv.visible = false;
    r.vr.input.pads[0].grab = 0.;
    r.vr_throw_input(0.01);
    assert_eq!(
        r.vr.items.sim.velocity(Item::Baked(0)).unwrap().0,
        Vec3::ZERO
    );
}
#[test]
fn two_hands_release_and_tracking_loss_are_independent() {
    let mut r = Room::default();
    for i in 0..2 {
        r.vr.input.pads[i].grip = Some(Mat4::from_translation(tableware::centre(i)));
        r.vr.input.pads[i].grab = 1.;
        r.vr_grab(i);
    }
    assert_eq!(r.vr.baked_in_hand, [Some(0), Some(1)]);
    r.vr.input.pads[1].grip = None;
    for _ in 0..7 {
        r.vr_track_props(0.1);
        r.vr_throw_input(0.01);
    }
    assert!(r.vr.items.empty());
    for _ in 0..10 {
        r.vr.input.pads[0].grip.as_mut().unwrap().w_axis.x += 0.025;
        r.vr_throw_input(0.01);
    }
    r.vr.input.pads[0].grab = 0.;
    r.vr_throw_input(0.01);
    assert_eq!(r.vr.items.sim.keys().count(), 1);
    assert!(!r.vr_occupied(0));
    let p = &r.vr.items;
    assert!(p.sim.velocity(p.sim.keys().next().unwrap()).unwrap().0.x > 1.5);
    r.vr_leave();
    assert!(r.vr.items.empty());
}
#[test]
fn duck_returns_to_water_and_closed_chess_snaps_to_table() {
    let mut r = Room::default();
    r.water.ducks = true;
    r.vr.items.release(
        Item::Duck(0),
        Mat4::from_translation(super::super::super::furniture::BATH + Vec3::Y * 0.9),
        Vec3::ZERO,
        Vec3::ZERO,
    );
    for _ in 0..50 {
        r.vr_simulate(1. / 90.);
    }
    assert!(r.vr_duck_position(0).is_none());
    assert!(r.water.airborne());
    r.vr.loose[1] = Some(Object::Game(2));
    r.vr.input.pads[1].grip = Some(Mat4::from_translation(Room::game_at(2, true)));
    r.vr_arm_throw(1);
    r.vr_throw_input(0.01);
    assert_eq!(r.game_box, Some(2));
    assert!(r.vr.items.empty());
}
#[test]
fn turning_handoff_and_cleanup_do_not_create_speed() {
    let mut r = Room::default();
    let home = r.phone.hit_box().0;
    let grip = Mat4::from_translation(home);
    r.vr.input.pads[0].grip = Some(grip);
    assert!(r.vr_pickup(0, home));
    r.vr_arm_throw(0);
    r.vr.input.pads[1].grip = Some(grip);
    assert!(r.vr_handoff(1, r.vr.prop(SIDES[0]).unwrap().w_axis.truncate()));
    r.vr_arm_throw(1);
    r.vr.world = Mat4::from_rotation_y(0.8);
    r.vr.input.pads[1].grip = Some(r.vr.world * grip);
    r.vr_throw_input(0.01);
    assert_eq!(r.vr.items.sim.keys().count(), 1);
    let body = r.vr.items.sim.velocity(Item::Prop(Object::Phone)).unwrap();
    assert!(body.0.length() < 0.001 && body.1.length() < 0.001);
    r.vr.items = Default::default();
    assert_eq!(r.phone.hit_box().0, home);
    assert!(!r.vr_displaced(Object::Phone));
}
#[test]
fn impact_reaches_animated_body() {
    let mut r = Room::default();
    let mut m = super::super::Model::default();
    m.vr_bones[0] = Some(Mat4::from_translation(vec3(0., 0.9, 5.)));
    m.vr_bones[5] = Some(Mat4::from_translation(vec3(0., 1.62, 5.)));
    r.vr_body_shape(&m, Mat4::IDENTITY);
    r.vr.items.release(
        Item::Baked(0),
        Mat4::from_translation(vec3(0., 1.4, 5.6)),
        -Vec3::Z * 4.,
        Vec3::ZERO,
    );
    for _ in 0..25 {
        let event = r.vr_response(&m, Mat4::IDENTITY, 1. / 90.);
        if r.vr_pulls().iter().any(Option::is_some) {
            assert_eq!(event.unwrap().label, "mandarin");
            assert!(r.vr.tail.active());
            assert!(r.vr_tail_tick(&m, Mat4::IDENTITY, 1. / 90.).is_none());
            assert!(r.vr.tail.active(), "tailless avatar must still react");
            assert!(r.vr_tail_step(1. / 90.).is_some());
            return;
        }
    }
    panic!(
        "no collision impulse reached skeleton, final position {:?}, joints {}",
        at(&r.vr.items, Item::Baked(0)),
        r.body_space.1.len()
    );
}
#[test]
fn wheel_takes_the_requested_item_even_if_two_centres_coincide() {
    let mut r = Room::default();
    for p in &mut r.vr.input.pads {
        p.grip = Some(Mat4::IDENTITY);
    }
    let p = Mat4::from_translation(r.remote.home());
    r.vr.items
        .release(Item::Prop(Object::Phone), p, Vec3::ZERO, Vec3::ZERO);
    assert!(r.vr_prop_action(Object::Phone, crate::ui::game::Action::TakePhone));
    assert!(r.phone.held && !r.remote.held && !r.vr_displaced(Object::Phone));
}

#[test]
fn grab_at_handle_or_rim_preserves_contact_through_rotation_and_release() {
    for point in [vec3(0.09, 0., 0.), vec3(0., 0.045, 0.)] {
        let mut r = Room::default();
        let base = tableware::centre(4);
        let pivot = base + point;
        let grip = Mat4::from_translation(pivot - super::super::Vr::palm_offset(SIDES[0]));
        r.vr.input.pads[0].grip = Some(grip);
        r.vr.input.pads[0].grab = 1.;
        r.vr_grab(0);
        assert_eq!(r.vr.baked_in_hand[0], Some(4));
        let turn = Mat4::from_translation(pivot)
            * Mat4::from_rotation_z(0.35)
            * Mat4::from_translation(-pivot);
        r.vr.input.pads[0].grip = Some(turn * grip);
        let rendered = r.vr.tableware_pose()[0].1;
        assert!(rendered.transform_point3(pivot).distance(pivot) < 1e-5);
        let centre = rendered.transform_point3(base);
        assert!(centre.distance(turn.transform_point3(base)) < 1e-5);
        r.vr.input.pads[0].grab = 0.;
        r.vr_throw_input(0.016);
        assert!(at(&r.vr.items, Item::Baked(4)).distance(centre) < 1e-5);
        assert!(r.vr.items.offset[0].is_none());
    }
}

#[test]
fn faster_swing_travels_farther_after_release() {
    for hz in [30., 60., 90., 120.] {
        let launch = |speed: f32| {
            let mut r = Room::default();
            r.vr.baked_in_hand[0] = Some(0);
            let start = vec3(0., 1.5, 0.);
            r.vr.input.pads[0].grip = Some(Mat4::from_translation(start));
            r.vr.input.pads[0].grab = 1.;
            r.vr_arm_throw(0);
            for k in 1..=8 {
                r.vr.input.pads[0].grip = Some(Mat4::from_translation(
                    start + Vec3::X * speed * k as f32 / hz,
                ));
                if k == 8 {
                    r.vr.input.pads[0].grab = 0.;
                }
                r.vr_throw_input(1. / hz);
            }
            let p = &mut r.vr.items;
            let id = Item::Baked(0);
            let origin = at(p, id);
            for _ in 0..12 {
                p.advance(1. / 60., |_, _, _| {});
            }
            at(p, id).x - origin.x
        };
        assert!(launch(0.).abs() < 0.001);
        assert!(launch(7.) > launch(2.) * 3.);
        assert!(launch(12.) > launch(7.) * 1.5);
    }
}

#[test]
fn displaced_phone_keeps_grab_point_and_panel_alignment() {
    let mut r = Room::default();
    let pose = Mat4::from_translation(vec3(0., 1.4, 0.2)) * Mat4::from_rotation_y(0.35);
    let touch = Vec3::Z * 0.048;
    let palm = pose.transform_point3(touch);
    r.vr.items
        .release(Item::Prop(Object::Phone), pose, Vec3::ZERO, Vec3::ZERO);
    r.vr.input.pads[1].grip = Some(Mat4::from_translation(
        palm - super::super::Vr::palm_offset(SIDES[1]),
    ));
    assert!(r.vr_pickup(1, palm));
    let model = r.vr_phone_model().unwrap();
    assert!(model.transform_point3(touch).distance(palm) < 1e-5);
    let panel = r.vr_phone_panel().unwrap();
    assert!(
        panel
            .w_axis
            .truncate()
            .distance(model.transform_point3(Vec3::Y * 0.006))
            < 1e-5
    );
}

#[test]
fn regrab_and_transfer_keep_the_same_pose_and_reset_velocity() {
    let mut r = Room::default();
    let pose = Mat4::from_translation(vec3(0., 1.4, 0.2)) * Mat4::from_rotation_x(0.8);
    let item = Item::Baked(9);
    r.vr.items.release(item, pose, Vec3::Y, Vec3::ZERO);
    for hand in 0..2 {
        let palm = pose.transform_point3(vec3(0., 0., 0.14 - 0.09 * hand as f32));
        r.vr.input.pads[hand].grip = Some(Mat4::from_translation(
            palm - super::super::Vr::palm_offset(SIDES[hand]),
        ));
        if hand == 0 {
            assert!(r.vr_pickup(hand, palm));
        } else {
            assert!(r.vr_handoff(hand, palm));
        }
        r.vr_arm_throw(hand);
        assert!(r.vr_carried(hand).unwrap().1.abs_diff_eq(pose, 1e-5));
    }
    r.vr_throw_input(0.016);
    assert_eq!(r.vr.items.sim.velocity(item).unwrap().0, Vec3::ZERO);
}

#[test]
fn sink_through_water_then_retrieve_from_tub_floor() {
    let mut r = Room::default();
    r.show_ducks(true);
    for _ in 0..200 {
        r.water_tick(1. / 90.);
    }
    r.water.ripples = Default::default();
    let id = Item::Baked(0);
    let start = super::super::super::furniture::BATH + Vec3::Y * 0.65;
    r.vr.items
        .release(id, Mat4::from_translation(start), -Vec3::Y * 2., Vec3::ZERO);
    let mut wet = false;
    for _ in 0..200 {
        r.vr_simulate(1. / 90.);
        wet |= r.vr.items.wet.contains(&id);
    }
    assert!(wet && r.water.ripples[0][3] > 0.);
    let p = at(&r.vr.items, id);
    assert!((p.y - 0.164).abs() < 0.01, "{p:?}");
    r.vr.input.pads[0].grip = Some(Mat4::from_translation(p));
    assert!(r.vr_pickup(0, p));
    assert_eq!(r.vr.baked_in_hand[0], Some(0));
    assert!(r.vr.items.wet.is_empty());
}
#[test]
fn a_drop_does_not_arm_protest() {
    let mut p = Props::default();
    p.release(Item::Baked(0), Mat4::IDENTITY, Vec3::Y * 0.2, Vec3::ZERO);
    assert!(p.flights.is_empty());
    assert!(p.protest.is_none());
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_duck_bath_remix() {
    use super::super::gesture_library;
    use crate::ui::rig::{Rig, RoomMotion};
    gesture_library::preload();
    let Some(clip) = gesture_library::angry() else {
        return;
    };
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut r = Room::default();
    r.can_lift = true;
    r.water.ducks = true;
    r.vr.angry = Some(clip);
    r.resident.dimensions = rig.room_dimensions();
    r.invite_rest(crate::ui::game::Action::InviteBath);
    r.resident.rest.as_mut().unwrap().progress = 1.;
    let yaw = r.resident.yaw;
    let base = RoomMotion {
        relax: r.resident.support(),
        ..Default::default()
    };
    let state = crate::Companion::default();
    rig.room_pose = Some(r.vr_performance(base));
    let m = rig.frame(None, &state, None);
    let tr = r.avatar_transform(&m, 0.);
    let head = tr.transform_point3(m.vr_bones[5].unwrap().w_axis.truncate());
    r.vr_body_shape(&m, tr);
    r.vr.items.release(
        Item::Duck(0),
        Mat4::from_translation(head + Vec3::Z * 0.49),
        -Vec3::Z * 4.,
        Vec3::ZERO,
    );
    let dt = 1. / 90.;
    for _ in 0..30 {
        r.vr_simulate(dt);
        if r.vr.tail.active() {
            break;
        }
    }
    assert!(r.vr.tail.active(), "missed head {head:?}");
    for i in 0..360 {
        r.vr_tail_tick(&m, tr, dt);
        assert!(r.vr_tail_step(dt).is_none());
        if i == 48 {
            assert!(r.anger_mark(&m, tr).is_some() && r.vr_pout() > 0.9);
        }
        if i == 156 {
            let pose = r.vr_performance(base);
            assert!(pose.room_gesture.is_some());
            rig.room_pose = Some(pose);
            let mixed = rig.frame(None, &state, None);
            for j in [0, 14, 15, 16, 18, 19, 20] {
                let d = (mixed.vr_bones[j].unwrap().w_axis - m.vr_bones[j].unwrap().w_axis)
                    .length()
                    / m.metre;
                assert!(d < 0.001, "joint {j} drifted {d}");
            }
            for j in 0..2 {
                assert!(
                    mixed.vr_palms[j].unwrap().distance(m.vr_palms[j].unwrap()) / m.metre > 0.06
                );
            }
        }
    }
    assert_eq!(r.resident.yaw, yaw);
    assert!(r.vr_seated_reaction() && !r.vr.tail.active());
}
