use super::*;
use glam::{vec3, Quat};
#[test]
fn two_hand_grab_follows_then_releases_and_cancels() {
    let mut r = Room::default();
    let mut m = Model::default();
    for (i, p) in [
        (0, Vec3::Y * 0.9),
        (5, Vec3::Y * 1.6),
        (14, vec3(0.1, 0.9, 0.)),
        (15, vec3(0.1, 0.48, 0.)),
        (16, vec3(0.1, 0.06, 0.)),
    ] {
        m.vr_bones[i] = Some(Mat4::from_translation(p));
    }
    let transform = Mat4::from_scale_rotation_translation(
        Vec3::splat(1.2),
        Quat::from_rotation_y(0.5),
        Vec3::X,
    );
    r.vr_body_shape(&m, transform);
    for (i, pos) in [vec3(0., 1.67, 0.123), vec3(0.10, 0.32, 0.075)]
        .into_iter()
        .enumerate()
    {
        let p = transform.transform_point3(pos);
        let pad = &mut r.vr.input.pads[i];
        pad.grip = Some(Mat4::from_translation(p));
        pad.grab = 1.;
        pad.joints = Some([p; 25]);
        r.vr.raw_grip[i] = Some(p);
        r.vr_grab(i);
        assert!(r.vr.body.held(i));
        r.vr.raw_grip[i] = Some(p + Vec3::X * 0.1);
    }
    for _ in 0..28 {
        r.vr_body_tick(1. / 90.);
    }
    for (i, g) in r.vr_pulls().into_iter().enumerate() {
        let g = g.unwrap();
        assert_eq!(g.bone, [5, 15][i]);
        let delta = transform
            .transform_vector3(g.goal - m.vr_bones[g.bone].unwrap().transform_point3(g.local));
        assert!(delta.abs_diff_eq(Vec3::X * 0.1, 0.002));
    }
    r.vr.input.pads[0].grab = 0.;
    r.vr.raw_grip[1] = None;
    r.vr_body_tick(0.01);
    assert!(r.vr_pulls()[0].unwrap().weight < 1.);
    assert!(r.vr_pulls()[1].is_none());
    assert!(!r.vr_holding_body());
    for _ in 0..30 {
        r.vr_body_tick(0.01);
    }
    assert!(r.vr_pulls().iter().all(Option::is_none));
}

#[test]
fn pressing_and_tracking_loss() {
    let mut r = Room::default();
    let mut m = Model::default();
    m.vr_bones[0] = Some(Mat4::from_translation(Vec3::Y * 0.9));
    m.vr_bones[5] = Some(Mat4::from_translation(Vec3::Y * 1.6));
    r.vr_body_shape(&m, Mat4::IDENTITY);
    let point = vec3(0., 1.2, 0.137);
    r.vr.input.pads[0].grip = Some(Mat4::from_translation(point));
    r.vr.input.pads[0].joints = Some([point; 25]);
    r.vr.raw_grip[0] = Some(point - Vec3::Z * 0.03);
    r.vr_body_tick(0.01);
    assert!(r.vr_pulls()[0].is_some());
    assert!(!r.vr_holding_body());
    r.vr.raw_grip[0] = None;
    r.vr_body_tick(0.01);
    assert!(r.vr_pulls()[0].is_none());
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_body_motion() {
    use crate::ui::rig::{wrist_ik::NAMES, Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    let base = rig.frame(None, &state, None);
    let mut r = Room::default();
    let matrix = r.avatar_transform(&base, 0.);
    r.vr_body_shape(&base, matrix);
    let mut count = 0;
    for s in &r.vr.body.segments {
        let at = s.a.lerp(s.b, 0.55) + Vec3::Z * s.r;
        let local = r.vr.body.frames[s.bone]
            .unwrap()
            .inverse()
            .transform_point3(at);
        let delta = if matches!(s.bone,7..=9|11..=13) {
            Vec3::Z
        } else {
            Vec3::X
        } * 0.065;
        let goal = matrix.inverse().transform_point3(at + delta);
        let pull = Pull {
            bone: s.bone,
            local,
            goal,
            weight: 1.,
        };
        rig.room_pose = Some(RoomMotion {
            vr_contact_enabled: true,
            vr_pulls: [Some(pull), None],
            ..Default::default()
        });
        let after = rig.frame(None, &state, None);
        let m = r.avatar_transform(&after, 0.);
        let moved =
            m.transform_point3(after.vr_bones[s.bone].unwrap().transform_point3(local)) - at;
        let along = moved.dot(delta.normalize());
        eprintln!("{} follows {:.1} mm", NAMES[s.bone], 1000. * along);
        assert!(
            moved.is_finite() && moved.length() < 0.17 && along > 0.001,
            "{} {:?}",
            NAMES[s.bone],
            moved
        );
        count += 1;
    }
    assert!(count >= 15);
    // Independent simultaneous pulls on opposite limbs, through actual
    // grip acquisition rather than directly supplying solver targets.
    for (i, bone) in [8, 19].into_iter().enumerate() {
        let s = r.vr.body.segments.iter().find(|s| s.bone == bone).unwrap();
        let pos = s.a.lerp(s.b, 0.38) + Vec3::Z * (s.r + 0.011);
        let pad = &mut r.vr.input.pads[i];
        pad.joints = Some([pos; 25]);
        pad.grip = Some(Mat4::from_translation(pos));
        pad.grab = 1.;
        r.vr.raw_grip[i] = Some(pos);
        r.vr_grab(i);
        assert!(r.vr.body.held(i), "missing grip on {}", NAMES[bone]);
        assert_eq!(r.vr.body.grips[i].unwrap().bone, bone);
        r.vr.raw_grip[i] = Some(pos + Vec3::Z * 0.055);
    }
    for _ in 0..28 {
        r.vr_body_tick(1. / 90.);
    }
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        vr_pulls: r.vr_pulls(),
        ..Default::default()
    });
    let both = rig.frame(None, &state, None);
    for p in r.vr_pulls().into_iter().flatten() {
        let before =
            matrix.transform_point3(base.vr_bones[p.bone].unwrap().transform_point3(p.local));
        let after = r
            .avatar_transform(&both, 0.)
            .transform_point3(both.vr_bones[p.bone].unwrap().transform_point3(p.local));
        assert!(
            after.z > before.z + 0.005,
            "{} {:?}",
            NAMES[p.bone],
            after - before
        );
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_sustained_pressure() {
    use crate::ui::rig::{Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    for held in [false, true] {
        let mut r = Room::default();
        let mut start = None;
        let mut last = None;
        let mut worst = 0f32;
        let mut drops = 0;
        for n in 0..100 {
            rig.room_pose = Some(RoomMotion {
                vr_contact_enabled: true,
                vr_pulls: r.vr_pulls(),
                vr_soft: r.vr_soft_offsets(),
                ..Default::default()
            });
            let m = rig.frame(None, &state, None);
            let t = r.avatar_transform(&m, 0.);
            r.vr_body_shape(&m, t);
            if n == 0 {
                eprintln!(
                    "skin samples {}, collision spheres {}",
                    m.vr_skin.len(),
                    r.body_space.1.len()
                );
                assert!(!m.vr_skin.is_empty());
            }
            let chest = r.vr.body.segments.iter().find(|s| s.bone == 2).unwrap();
            let mid = chest.a.lerp(chest.b, 0.5);
            let normal = t.transform_vector3(Vec3::Z).normalize();
            let initial = *start.get_or_insert(mid);
            let head = r.vr.body.frames[5].unwrap().w_axis.truncate();
            let p = initial + normal * (0.39 - 0.31 * (n as f32 / 34.).min(1.));
            r.eye = initial + normal * 0.68;
            r.vr.raw_grip[0] = Some(p);
            r.vr.input.pads[0].grip = Some(Mat4::look_at_rh(p, p - normal, Vec3::Y).inverse());
            r.vr.constrain(&r.body_space, r.eye);
            if held && n == 24 {
                r.vr.input.pads[0].grab = 1.;
                assert!(r.vr_take_body(0));
            }
            r.vr_body_tick(1. / 90.);
            r.vr_soft_tick(&m, t, 1. / 90.);
            let palm = r.vr.input.pads[0].grip.unwrap().w_axis.truncate();
            if n > 54 {
                if let Some((prev, h)) = last {
                    if palm.distance(prev) > 0.003 || head.distance(h) > 0.003 {
                        eprintln!(
                            "frame {n}, palm {:.5} head {:.5} pull {:?}",
                            palm.distance(prev),
                            head.distance(h),
                            r.vr_pulls()[0]
                        );
                    }
                    worst = worst.max(palm.distance(prev)).max(head.distance(h));
                }
                drops += usize::from(r.vr_pulls()[0].is_none());
            }
            last = Some((palm, head));
        }
        eprintln!("Stationary press held={held}: peak jump {worst:.5} m, missing {drops}");
        assert!(worst < 0.003 && drops == 0);
    }
}
