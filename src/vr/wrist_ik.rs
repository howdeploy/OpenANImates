//! Compiled as a private Rig module so the desktop solver stays unchanged.
use super::{Mat4, Rig, Trs, Vec3};
#[path = "arm_response.rs"]
mod arm_response;
#[path = "idle_arms.rs"]
mod idle_arms;
#[path = "tail_rig.rs"]
mod tail_rig;
#[path = "thinking_pose.rs"]
mod thinking_pose;
pub(super) use tail_rig::tail_links;
#[path = "skin_samples.rs"]
mod skin_samples;
#[path = "soft_pose.rs"]
mod soft_pose;
pub(in crate::ui) use soft_pose::Field;

// The same indices identify collision segments and the articulated chain.
// Positions are in scaled model space, including any VRM import basis.
pub(in crate::ui) const NAMES: [&str; 22] = [
    "hips",
    "spine",
    "chest",
    "upperChest",
    "neck",
    "head",
    "leftShoulder",
    "leftUpperArm",
    "leftLowerArm",
    "leftHand",
    "rightShoulder",
    "rightUpperArm",
    "rightLowerArm",
    "rightHand",
    "leftUpperLeg",
    "leftLowerLeg",
    "leftFoot",
    "leftToes",
    "rightUpperLeg",
    "rightLowerLeg",
    "rightFoot",
    "rightToes",
];
pub(in crate::ui) type Frames = [Option<Mat4>; 22];
#[derive(Clone, Copy, Debug)]
pub(in crate::ui) struct Pull {
    pub bone: usize,
    pub local: Vec3,
    pub goal: Vec3,
    pub weight: f32,
}

impl Rig {
    fn vr_frame(&self, m: Mat4) -> Mat4 {
        Mat4::from_scale(Vec3::splat(self.scale)) * Mat4::from_translation(-self.center) * m
    }
    // Prefer the actual knuckles. Rigs without finger bones use the
    // forearm axis, with the wrist itself as the minimal fallback.
    pub(super) fn vr_palms(&self, world: &[Mat4]) -> [Option<Vec3>; 2] {
        let at = |name: &str| {
            self.bones
                .get(name)
                .map(|&i| self.scaled(world[i].w_axis.truncate()))
                .filter(|v| v.is_finite())
        };
        [
            ("leftHand", "leftMiddleProximal", "leftLowerArm"),
            ("rightHand", "rightMiddleProximal", "rightLowerArm"),
        ]
        .map(|(hand, finger, arm)| {
            let wrist = at(hand)?;
            if let Some(knuckle) =
                at(finger).filter(|p| (0.02..0.18).contains(&(p.distance(wrist) / self.scale)))
            {
                return Some(wrist.lerp(knuckle, 0.58));
            }
            Some(wrist + at(arm).map_or(Vec3::ZERO, |elbow| (wrist - elbow) * 0.19))
        })
    }
    pub(super) fn vr_frames(&self, world: &[Mat4]) -> Frames {
        NAMES.map(|n| {
            self.bones
                .get(n)
                .map(|&i| self.vr_frame(world[i]))
                .filter(|m| m.is_finite() && m.determinant().abs() > 1e-12)
        })
    }

    // Bounded cyclic coordinate descent. Each pass spends only a fraction of
    // the joint's angular budget. Local bone translations and scales are fixed.
    pub(super) fn vr_pull_body(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        pulls: [Option<Pull>; 2],
    ) {
        use glam::Quat;
        let ids = NAMES.map(|name| self.bones.get(name).copied());
        let Some(hips) = ids[0] else { return };
        let feet = [16, 20].map(|b| ids[b].map(|i| world[i].w_axis.truncate()));
        let mut shift = Vec3::ZERO;
        for p in pulls.into_iter().flatten() {
            let Some(i) = ids[p.bone] else { continue };
            if p.bone <= 5 {
                let d = self.unscaled(p.goal) - world[i].transform_point3(p.local);
                shift += d * p.weight * if p.bone == 0 { 0.65 } else { 0.12 };
            }
        }
        let height = ids[5].map_or(0.7, |j| {
            world[j]
                .w_axis
                .truncate()
                .distance(world[hips].w_axis.truncate())
        });
        let shift = shift.clamp_length_max(0.069 * height);
        if shift.length_squared() > 1e-12 {
            let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
            local[hips].t += parent.inverse().transform_vector3(shift);
            self.update_branch(local, world, hips);
        }
        for pass in 0..3 {
            for hand in [pass % 2, 1 - pass % 2] {
                let Some(p) = pulls[hand] else { continue };
                let Some(node) = ids[p.bone] else { continue };
                let mut cursor = Some(node);
                while let Some(j) = cursor {
                    if j == hips {
                        break;
                    }
                    cursor = self.parents[j];
                    let Some(b) = ids.iter().position(|&id| id == Some(j)) else {
                        continue;
                    };
                    let limit: f32 = match b {
                        1..=3 => 0.12,
                        4 | 5 => 0.18,
                        6 | 10 => 0.19,
                        7 | 11 => 0.65,
                        8 | 12 => 0.45,
                        14 | 18 => 0.44,
                        15 | 19 => 0.34,
                        _ => 0.23,
                    };
                    let at = world[node].transform_point3(p.local);
                    let pivot = world[j].w_axis.truncate();
                    let inv = self.parents[j].map_or(self.basis, |i| world[i]).inverse();
                    let a = inv.transform_vector3(at - pivot);
                    let d = inv.transform_vector3(self.unscaled(p.goal) - at);
                    let (Some(u), Some(v)) = (a.try_normalize(), (a + d).try_normalize()) else {
                        continue;
                    };
                    let q = Quat::from_rotation_arc(u, v);
                    let (axis, angle) = q.to_axis_angle();
                    if angle < 1e-5 || !axis.is_finite() {
                        continue;
                    }
                    let step = (angle * 0.68).min(limit / 3.) * p.weight;
                    local[j].r = (Quat::from_axis_angle(axis, step) * local[j].r).normalize();
                    self.update_branch(local, world, j);
                }
            }
        }
        // Keep support feet where the animation placed them during a torso pull.
        for (k, a) in [14, 18].into_iter().enumerate() {
            let [Some(u), Some(l), Some(f)] = [ids[a], ids[a + 1], ids[a + 2]] else {
                continue;
            };
            let Some(foot) = feet[k] else { continue };
            let moved = world[f].w_axis.truncate();
            let held = pulls.iter().flatten().any(|p| (a..a + 4).contains(&p.bone));
            let target = if held {
                Vec3::new(moved.x, moved.y.max(foot.y), moved.z)
            } else {
                foot
            };
            if moved.distance_squared(target) > 1e-10 {
                self.solve_end(local, world, [u, l, f], target, Vec3::Z);
            }
        }
    }
}

impl Rig {
    pub(super) fn vr_wrists(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        goals: [Option<Vec3>; 2],
    ) {
        for (i, goal) in goals.into_iter().enumerate() {
            let Some(goal) = goal else { continue };
            let names = if i == 0 {
                ["leftUpperArm", "leftLowerArm", "leftHand"]
            } else {
                ["rightUpperArm", "rightLowerArm", "rightHand"]
            };
            let [Some(a), Some(b), Some(c)] = names.map(|name| self.bones.get(name).copied())
            else {
                continue;
            };
            let shoulder = world[a].w_axis.truncate();
            let wrist = world[c].w_axis.truncate();
            let elbow = world[b].w_axis.truncate();
            let span = shoulder.distance(elbow) + elbow.distance(wrist);
            if span < 0.001 {
                continue;
            }
            let end = shoulder + (self.unscaled(goal) - shoulder).clamp_length_max(0.985 * span);
            let pole = Vec3::new(if i == 0 { 0.52 } else { -0.52 }, -0.85, -0.23);
            self.solve_end_pole(local, world, [a, b, c], end, pole, 0.87);
        }
    }
}

#[cfg(test)]
#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a local humanoid VRM"]
fn vr_both_wrists_on_local_avatar() {
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").expect("VRM path");
    let rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut local = rig.rest.clone();
    let mut world = rig.world(&local);
    let wrists = ["leftHand", "rightHand"].map(|name| rig.bones[name]);
    let shoulders = ["leftUpperArm", "rightUpperArm"].map(|name| rig.bones[name]);
    let start = wrists.map(|i| rig.scaled(world[i].w_axis.truncate()));
    let goals = std::array::from_fn(|i| {
        Some(
            start[i].lerp(rig.scaled(world[shoulders[i]].w_axis.truncate()), 0.2)
                + Vec3::new(0., -0.09, 0.12),
        )
    });
    rig.vr_wrists(&mut local, &mut world, goals);
    assert!(world.iter().all(|m| m.is_finite()));
    for i in 0..2 {
        let target = goals[i].unwrap();
        let end = rig.scaled(world[wrists[i]].w_axis.truncate());
        eprintln!(
            "Wrist {i} error in metres {:.3} -> {:.3}",
            target.distance(start[i]),
            target.distance(end)
        );
        assert!(target.distance(end) < target.distance(start[i]) * 0.5);
    }
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_secondary_contacts() {
    use crate::ui::skirt::{PhysicsKind, Simulation};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let rest = rig.world(&rig.rest);
    let mut count = 0;
    for chains in [&rig.chains, &rig.original_chains] {
        for (i, c) in chains.iter().enumerate() {
            if !matches!(c.kind, PhysicsKind::Hair | PhysicsKind::EarsTails) {
                continue;
            }
            let mut a = Simulation::default();
            let mut b = Simulation::default();
            let nodes: Vec<_> = c.nodes().collect();
            let mut peak = 0f32;
            for n in 0..22 {
                let mut base = rest.clone();
                let mut pressed = rest.clone();
                a.begin(n * 16);
                a.sway(i, c, &mut base, &[], &rig.hit_nodes);
                if n >= 5 {
                    let p = base[nodes[nodes.len() / 2]].w_axis.truncate();
                    b.hand_field.input(rig.center, rig.scale)[0]
                        .push((rig.scaled(p - Vec3::X * 0.015), 0.026 * rig.scale));
                }
                b.begin(n * 16);
                b.sway(i, c, &mut pressed, &[], &rig.hit_nodes);
                for &j in &nodes {
                    assert!(pressed[j].is_finite());
                    let test = Vec3::Y * 0.05;
                    peak = peak.max(
                        pressed[j]
                            .transform_point3(test)
                            .distance(base[j].transform_point3(test)),
                    );
                }
            }
            eprintln!("chain {} peak {:.5}", nodes[0], peak);
            if peak > 0.0001 {
                count += 1;
            }
        }
    }
    assert!(count > 0);
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_pet_face() {
    use super::RoomMotion;
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut state = crate::Companion::default();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    for _ in 0..90 {
        state.stroke_head(0.7, 0.2);
        state.advance(11);
    }
    let mut metrics = serde_json::Value::Null;
    let model = rig.evaluate_inner(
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
    let blink = rig
        .vrm_face
        .iter()
        .filter(|(k, ..)| k.starts_with("blink"))
        .filter_map(|(_, n, i, ..)| metrics["morph_weights"][n.to_string()][*i].as_f64())
        .fold(0f64, f64::max);
    let gap = model.vr_eyes.map(|[a, b]| a.distance(b) / model.metre);
    eprintln!(
        "pet face blink {blink:.3} blush {:.3} eyes {gap:?}",
        model.blush
    );
    assert!(blink > 0.6 && model.blush > 0.4);
    assert!(
        gap.is_some_and(|v| (0.02..0.17).contains(&v))
            || rig.vrm_face.iter().any(|(k, ..)| k == "blush")
    );
}
