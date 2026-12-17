//! Transfer hand load to the spine before solving arm endpoints.
//! Pelvis and support feet belong to the locomotion/seat pose.
use super::super::{hands, Mat4, Rig, Trs, Vec3};
use glam::Quat;

fn response([left, right]: [Vec3; 2], side: Vec3) -> Vec3 {
    let mean = (left + right) * 0.5;
    let torque = side.cross(left - right);
    let lean = Vec3::Y.cross(mean) * 0.70;
    let twist = Vec3::Y * (torque.y * 1.15).clamp(-0.32, 0.32);
    twist + (lean + Vec3::new(torque.x, 0., torque.z) * 0.31).clamp_length_max(0.15)
}

impl Rig {
    pub(in crate::ui::rig) fn vr_arm_response(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        pull: [Vec3; 2],
    ) {
        let [Some(l), Some(r)] =
            ["leftUpperArm", "rightUpperArm"].map(|k| self.bones.get(k).copied())
        else {
            return;
        };
        let side = (world[l].w_axis - world[r].w_axis)
            .truncate()
            .normalize_or_zero();
        let delta = response(pull, side);
        if !delta.is_finite() {
            return;
        }
        let chain = ["spine", "chest", "upperChest"].map(|k| self.bones.get(k).copied());
        let n = chain.iter().flatten().count().max(1) as f32;
        let q = Quat::from_scaled_axis(delta / n);
        for j in chain.into_iter().flatten() {
            hands::world_delta(self, local, world, j, q);
            self.update_branch(local, world, j);
        }
    }
}

#[test]
fn symmetric_pull_leans_and_opposing_hands_twist() {
    let f = Vec3::Z * 0.2;
    let single = response([f, Vec3::ZERO], Vec3::X);
    assert!(response([-f, Vec3::ZERO], Vec3::X).abs_diff_eq(-single, 1e-6));
    let both = response([f, f], Vec3::X);
    let opposite = response([f, -f], Vec3::X);
    assert!(single.y < -0.2 && single.x > 0.);
    assert!(both.y.abs() < 1e-5 && both.x > single.x);
    assert!(opposite.x.abs() < 1e-5 && opposite.y < single.y && opposite.length() <= 0.33);
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_seated_arm_turn() {
    use super::super::{BeanbagPose, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    let pose = RoomMotion {
        vr_contact_enabled: true,
        perch: Some(BeanbagPose {
            time: 1.,
            drop: 0.5,
            height: 0.38,
            table_edge: 1.,
            aisle: Vec3::ZERO,
            seat: Vec3::ZERO,
        }),
        ..Default::default()
    };
    rig.room_pose = Some(pose);
    let base = rig.frame(None, &state, None);
    let delta = Vec3::Z * 0.16;
    rig.room_pose = Some(RoomMotion {
        vr_arm_tension: [delta, Vec3::ZERO],
        vr_wrists: [
            Some(base.anchor(crate::Target::LeftHand).unwrap() + delta * base.metre),
            None,
        ],
        ..pose
    });
    let after = rig.frame(None, &state, None);
    for b in [0, 14, 16, 18, 20] {
        assert!(
            base.vr_bones[b]
                .unwrap()
                .abs_diff_eq(after.vr_bones[b].unwrap(), 1e-4),
            "support moved {b}"
        );
    }
    let at = |b: usize| {
        (after.vr_bones[b].unwrap().w_axis - base.vr_bones[b].unwrap().w_axis).z / base.metre
    };
    eprintln!("seated shoulders {} {}", at(7), at(11));
    assert!(at(7) - at(11) > 0.02);
}
