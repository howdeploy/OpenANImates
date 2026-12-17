//! Cache topology on import. Follow the final posed skeleton each frame.
use super::super::{is_hair_bone_name, is_tail_name, Rig};
use std::collections::HashMap;
pub(in crate::ui::rig) fn tail_links(
    names: &[&str],
    parents: &[Option<usize>],
) -> Vec<(usize, usize)> {
    let tail: Vec<_> = names
        .iter()
        .map(|n| is_tail_name(n) && !is_hair_bone_name(n))
        .collect();
    // Blender commonly exports Tail -> Bone.001 -> Bone.002 -> End.
    // Follow generic joints only below a known tail, never below hair.
    // Resolve ancestry independently of the order of nodes in the file.
    let generic = |name: &str| {
        let lower = name.to_ascii_lowercase();
        let base =
            lower.trim_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '_' | '-' | ' '));
        matches!(
            base,
            "" | "end" | "tip" | "bone" | "joint" | "end_site" | "nub"
        )
    };
    let mut links = Vec::new();
    for (i, p) in parents.iter().enumerate() {
        let Some(p) = *p else { continue };
        if !tail[i] && !generic(names[i]) {
            continue;
        }
        let mut current = Some(p);
        let mut named = false;
        for _ in 0..names.len() {
            let Some(j) = current else { break };
            if is_hair_bone_name(names[j]) {
                named = false;
                break;
            }
            if tail[j] {
                named = true;
            } else if !generic(names[j]) && !named {
                break;
            }
            current = parents[j];
        }
        if named {
            links.push((p, i));
        }
    }
    links
}
impl Rig {
    pub(in crate::ui::rig) fn vr_pout(
        &self,
        channels: &mut HashMap<String, f32>,
        amount: f32,
        speech: f32,
    ) {
        let mouth = amount * (1. - speech.clamp(0., 1.));
        for (name, ..) in &self.vrm_face {
            let value = match name.to_ascii_lowercase().as_str() {
                "angry" => 0.85 * amount,
                "fcl_mth_small" => 0.52 * mouth,
                "fcl_mth_down" => 0.16 * mouth,
                "cheekpuff" | "puff" | "pout" => 0.8 * mouth,
                "mouthpucker" | "mouthfrownleft" | "mouthfrownright" => 0.55 * mouth,
                "browdownleft" | "browdownright" => 0.65 * amount,
                _ => continue,
            };
            let v = channels.entry(name.clone()).or_default();
            *v = v.max(value);
        }
    }
}

#[test]
fn generic_segments_inherit_tail_only_from_anatomical_parent() {
    let names = [
        "Hips", "Bone.002", "Tail", "Bone.001", "End", "Hair", "Tail.1", "Tail.2", "Foot", "Tip",
    ];
    let parents = [
        None,
        Some(3),
        Some(0),
        Some(2),
        Some(1),
        Some(0),
        Some(5),
        Some(6),
        Some(0),
        Some(8),
    ];
    assert_eq!(tail_links(&names, &parents), vec![(3, 1), (2, 3), (1, 4)]);
}

#[test]
fn excludes_ponytail_from_tail_links() {
    let names = [
        "Hips",
        "FoxTail1",
        "FoxTail2",
        "PonyTail1",
        "PonyTail2",
        "Hair_Tail3",
    ];
    assert_eq!(
        tail_links(&names, &[None, Some(0), Some(1), Some(0), Some(3), Some(4)]),
        vec![(1, 2)]
    );
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_tail_and_pout() {
    use super::super::RoomMotion;
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        vr_pout: 1.,
        ..Default::default()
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
    let angry = rig
        .vrm_face
        .iter()
        .filter(|(k, ..)| k == "angry")
        .filter_map(|(_, n, i, ..)| metrics["morph_weights"][n.to_string()][*i].as_f64())
        .fold(0f64, f64::max);
    let pout = rig
        .vrm_face
        .iter()
        .filter(|(k, ..)| k.eq_ignore_ascii_case("Fcl_MTH_Small"))
        .filter_map(|(_, n, i, ..)| metrics["morph_weights"][n.to_string()][*i].as_f64())
        .reduce(f64::max);
    eprintln!(
        "tail links {} anger {angry:.3} pout {pout:?}",
        m.vr_tail.len()
    );
    if let Some(value) = pout {
        assert!(value > 0.4);
    }
    assert_eq!(m.vr_tail.len(), rig.vr_tail.len());
    assert!(m.vr_tail.iter().flatten().all(|p| p.is_finite()));
    if rig.vrm_face.iter().any(|(k, ..)| k == "angry") {
        assert!(angry > 0.6);
    }
}
