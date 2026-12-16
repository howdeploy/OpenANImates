//! Place the right knuckles under the chin, then support that elbow
//! using its solved position. All calculations use unscaled rig coordinates.
use super::super::{Mat4, Rig, Trs, Vec3};
impl Rig {
    pub(in crate::ui::rig) fn vr_thinking_pose(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        w: f32,
    ) {
        let Some(&head) = self.bones.get("head") else {
            return;
        };
        let [Some(right), Some(left)] = [
            ["rightUpperArm", "rightLowerArm", "rightHand"],
            ["leftUpperArm", "leftLowerArm", "leftHand"],
        ]
        .map(|names| {
            let [a, b, c] = names.map(|name| self.bones.get(name).copied());
            Some([a?, b?, c?])
        }) else {
            return;
        };
        self.floor_pose(local, world, 0.68 * w, 0.);
        let at = |world: &[Mat4], j: usize| world[j].w_axis.truncate();
        let size = self.room_dimensions()[0] / 0.9;
        let chin = at(world, head) + Vec3::new(-0.034, -0.05, 0.134) * size;
        for (chain, side, pole, along, palm, curl) in [
            (
                right,
                "right",
                Vec3::new(0.35, -1., 0.74),
                Vec3::new(0.30, 0.92, -0.16),
                Vec3::NEG_Z,
                0.84,
            ),
            (
                left,
                "left",
                Vec3::new(0.8, -1., 0.36),
                Vec3::new(-1., 0.10, 0.14),
                Vec3::Y,
                0.48,
            ),
        ] {
            let goal = if side == "right" {
                chin
            } else {
                at(world, right[1]) + Vec3::new(0.066, -0.044, 0.012) * size
            };
            let wrist = at(world, chain[2]);
            let arc = Vec3::Z * (size * 0.16 * 4. * w * (1. - w));
            self.solve_end_pole(local, world, chain, wrist.lerp(goal, w) + arc, pole, w);
            if let Some(hand) = self.hands.iter().find(|h| h.side == side) {
                hand.orient(self, local, world, along, palm, w);
                hand.soft_grip(self, local, w, curl);
            }
        }
        self.world_into(local, world);
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_thinking_pose_and_wink() {
    use super::super::RoomMotion;
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    let pose = RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    };
    rig.room_pose = Some(pose);
    let base = rig.frame(None, &state, None);
    for side in 0..2 {
        let mut closure = [0.; 2];
        closure[side] = 1.;
        rig.room_pose = Some(RoomMotion {
            vr_visit: 1.,
            vr_eye_closure: closure,
            ..pose
        });
        let mut metrics = serde_json::Value::Null;
        let m = rig.evaluate_inner(
            None,
            &state,
            None,
            None,
            Some(&mut metrics),
            false,
            None,
            None,
            None,
        );
        let at = |b: usize| m.vr_bones[b].unwrap().w_axis.truncate();
        let chin = m.vr_palms[1].unwrap().distance(at(5)) / m.metre;
        let elbow = m.vr_palms[0].unwrap().distance(at(12)) / m.metre;
        let drop = (base.vr_bones[5].unwrap().w_axis.y - at(5).y) / m.metre;
        let blink = ["blinkLeft", "blinkRight"].map(|key| {
            rig.vrm_face
                .iter()
                .filter(|(k, ..)| k == key)
                .filter_map(|(_, n, i, ..)| metrics["morph_weights"][n.to_string()][*i].as_f64())
                .fold(0f64, f64::max)
        });
        eprintln!(
            "visit drop {drop:.3} hand-head {chin:.3} support {elbow:.3} wink {blink:?} eyes {:?}",
            m.vr_eye_targets
        );
        assert!(drop > 0.20 && drop < 0.7 && chin < 0.19 && elbow < 0.11);
        for b in [16, 20] {
            assert!((base.vr_bones[b].unwrap().w_axis.y - at(b).y).abs() / m.metre < 0.06);
        }
        if rig.vrm_face.iter().any(|(k, ..)| k == "blinkLeft") {
            assert!(blink[side] > 0.85 && blink[1 - side] < 0.15);
        }
    }
}
