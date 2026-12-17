//! Assign whole connected components, never split a triangle at a selection box.
use super::{catalog::OBJECTS, interior::Vertex, Vec3, FIRST, ORIGINAL};

fn root(ids: &mut [usize], mut i: usize) -> usize {
    while ids[i] != i {
        ids[i] = ids[ids[i]];
        i = ids[i];
    }
    i
}

pub(in crate::ui::game) fn bind(
    mesh: &str,
    tag: &str,
    vertices: &mut [Vertex],
    triangles: &[u32],
    base: u32,
) {
    let candidates: Vec<_> = OBJECTS
        .iter()
        .enumerate()
        .filter(|(_, e)| e.mesh == mesh)
        .collect();
    if candidates.is_empty() || triangles.is_empty() {
        return;
    }
    let mut ids: Vec<_> = (0..vertices.len()).collect();
    for t in triangles.chunks_exact(3) {
        let first = root(&mut ids, (t[0] - base) as usize);
        for &idx in &t[1..] {
            let parent = root(&mut ids, (idx - base) as usize);
            ids[parent] = first;
        }
    }
    let mut bounds = vec![(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)); ids.len()];
    for (i, v) in vertices.iter().enumerate() {
        let r = root(&mut ids, i);
        ids[i] = r;
        let p = Vec3::new(v[0], v[1], v[2]);
        bounds[r].0 = bounds[r].0.min(p);
        bounds[r].1 = bounds[r].1.max(p);
    }
    let mut keys = vec![None; ids.len()];
    for (r, (lo, hi)) in bounds.into_iter().enumerate() {
        if !lo.is_finite() {
            continue;
        }
        let mid = (lo + hi) * 0.5;
        let size = (hi - lo) * 0.5;
        // Narrow selections first (e.g. a brush inside a cup).
        let best = candidates
            .iter()
            .filter(|(_, e)| {
                if !((mid - e.centre).abs() + size)
                    .cmple(e.cover + Vec3::splat(0.00005))
                    .all()
                {
                    return false;
                }
                match e.label {
                    "potted plant" if mid.y < e.centre.y - e.half.y - 0.001 => false,
                    "potted plant" => {
                        matches!(
                            tag,
                            "ceramic.437781"
                                | "ceramic.fff6df"
                                | "metal.e6ac5a"
                                | "solid.215569"
                                | "solid.664540"
                                | "solid.91604a"
                                | "solid.a68365"
                                | "solid.674038"
                                | "ceramic.edd2b5"
                                | "solid.528364"
                                | "solid.bada7e"
                        ) || tag.starts_with("leaf.")
                    }
                    "flower vase" => mid.y > 0.784 && mid.z < 6.45,
                    "fruit bowl" => matches!(tag, "enamel.fff3dc" | "enamel.296572"),
                    "bath towel" | "tea towel" => {
                        tag.starts_with("fabric.")
                            || matches!(tag, "enamel.296572" | "solid.efca8a")
                    }
                    "rolled towel" => tag.starts_with("fabric.") || tag == "solid.efca8a",
                    "soap tray" => tag == "enamel.477c82",
                    "paper roll" => tag.starts_with("solid."),
                    "brush cup" => tag == "ceramic.fff6df",
                    "paintbrush" => {
                        matches!(tag, "wood.eec292" | "fabric.387b83") || tag.starts_with("solid.")
                    }
                    "pencil" => tag == "wood.eec292",
                    "gamepad" => {
                        mid.y > 0.185
                            && !(matches!(tag, "metal.353c48" | "metal.24283b") && mid.y < 0.244)
                    }
                    _ => true,
                }
            })
            .min_by(|(_, a), (_, b)| {
                let score = |e: &super::catalog::Entry| {
                    e.cover.x
                        * e.cover.y
                        * e.cover.z
                        * (1. + 0.1 * ((mid - e.centre) / e.cover).length_squared())
                };
                score(a).total_cmp(&score(b))
            });
        if let Some((id, _)) = best {
            keys[r] = Some((FIRST + ORIGINAL + id) as f32)
        }
    }
    for (i, v) in vertices.iter_mut().enumerate() {
        if v[12] < FIRST as f32 {
            if let Some(k) = keys[ids[i]] {
                v[12] = k + v[12] / 256.;
            }
        }
    }
}
