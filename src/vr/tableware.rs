//! World-space geometry from tools/apartment. The first 11 legacy items
//! use material-specific binding, the rest use whole connected islands.
pub(super) mod catalog;
mod islands;
use super::props::Item;
use super::{interior, vec3, Mat4, Vec3, Vr, SIDES};
pub(in crate::ui::game) use islands::bind;
const FIRST: usize = 95;
const ORIGINAL: usize = 11;
pub(in crate::ui::game) const COUNT: usize = ORIGINAL + catalog::OBJECTS.len();
pub(super) fn entry(i: usize) -> Option<&'static catalog::Entry> {
    catalog::OBJECTS.get(i.checked_sub(ORIGINAL)?)
}
pub(super) fn centre(i: usize) -> Vec3 {
    match i {
        0..=2 => {
            let angle = i as f32 * std::f32::consts::TAU / 3. + 0.26;
            vec3(
                -1.773 + 0.058 * angle.cos(),
                0.856,
                6.612 + 0.058 * angle.sin(),
            )
        }
        3 => vec3(-1.773, 0.916, 6.612),
        4..=5 => vec3(-3.562, 1.007, 4.94 + 0.156 * (i - 4) as f32),
        9 => vec3(-3.63, 1.0355, 7.591),
        10 => vec3(-3.756, 1.032, 5.988),
        i if i >= ORIGINAL => catalog::OBJECTS[i - ORIGINAL].centre,
        _ => vec3(-3.815, 1.35, 6.602 + 0.151 * (i - 6) as f32),
    }
}
pub(in crate::ui::game) fn binding(name: &str, tag: &str, p: Vec3) -> Option<f32> {
    let id = match name {
        "DiningTable" => {
            let (offset, parity) = match tag {
                "solid.ee922e" => (Vec3::ZERO, Some(0)),
                "solid.f3ba45" => (Vec3::ZERO, Some(1)),
                "leaf.617b49" => (Vec3::Y * 0.042, None),
                "leaf.698857" => (vec3(0.019, 0.046, 0.), None),
                _ => return None,
            };
            // The top fruit intersects the lower layer. Match the authored
            // ellipsoid surface, not the closest centre in the overlap.
            let error = |i| {
                let d = p - offset - centre(i);
                if parity.is_some() {
                    ((d / vec3(0.047, 0.04, 0.047)).length_squared() - 1.).abs()
                } else {
                    d.length_squared()
                }
            };
            (0..4)
                .filter(|i| parity.is_none_or(|v| i % 2 == v))
                .min_by(|&a, &b| error(a).total_cmp(&error(b)))?
        }
        "Kitchen" => (4..ORIGINAL).find(|&i| {
            let d = (p - centre(i)).abs();
            if i == 9 {
                matches!(tag, "enamel.d96b54" | "walnut.976249" | "metal.38444d")
                    && d.x < 0.107
                    && d.z < 0.158
                    && (0.946..1.126).contains(&p.y)
            } else if i == 10 {
                matches!(tag, "enamel.82aba0" | "metal.d6a361" | "metal.38444d")
                    && d.x < 0.070
                    && d.z < 0.045
                    && (0.927..1.143).contains(&p.y)
            } else if i < 6 {
                matches!(tag, "enamel.296572" | "enamel.d96b54" | "enamel.fff3dc")
                    && d.x < 0.11
                    && d.y < 0.05
                    && d.z < 0.05
            } else {
                matches!(
                    tag,
                    "metal.38444d" | "wood.eec292" | "enamel.82aba0" | "metal.abc2cc"
                ) && d.x < 0.055
                    && (1.12..1.51).contains(&p.y)
                    && d.z < 0.049
            }
        })?,
        _ => return None,
    };
    Some((FIRST + id) as f32)
}

// Keep carried triangles visible even when their original table is culled.
pub(in crate::ui::game) fn separate(vertices: &[interior::Vertex], indices: &mut [u32]) -> usize {
    let mut end = 0;
    for start in (0..indices.len()).step_by(3) {
        if vertices[indices[start] as usize][12] >= FIRST as f32 {
            for j in 0..3 {
                indices.swap(start + j, end + j);
            }
            end += 3;
        }
    }
    end
}

impl Vr {
    pub(super) fn tableware_pose(&self) -> [(i32, Mat4); 2] {
        std::array::from_fn(|hand| {
            if let Some(i) = self.baked_in_hand[hand] {
                if let Some(pose) = self.displayed(SIDES[hand]) {
                    return (
                        (FIRST + i) as i32,
                        pose * Mat4::from_translation(-centre(i)),
                    );
                }
            }
            (0, Mat4::IDENTITY)
        })
    }

    pub(super) fn tableware_target(
        &self,
        hand: usize,
        at: Vec3,
        limit: f32,
        slide: f32,
        ray: bool,
    ) -> Option<usize> {
        let pad = self.input.pads[hand];
        let palm = pad.grip.map_or(at, |m| m.w_axis.truncate());
        let mut best = None;
        let mut score = limit;
        let free = |i| {
            !self.baked_in_hand.contains(&Some(i))
                && (slide > 0.56
                    || !entry(i).is_some_and(|e| e.mesh == "WardrobeShared")
                    || self.items.matrix(Item::Baked(i)).is_some())
        };
        let same_room = |q| super::super::home::zone(at) == super::super::home::zone(q);
        for i in (0..COUNT).filter(|&i| free(i)) {
            let moved = self.items.matrix(Item::Baked(i));
            let p = moved.map_or_else(|| centre(i), |m| m.w_axis.truncate());
            if !same_room(p) || p.distance_squared(at) > 0.75 * 0.75 {
                continue;
            }
            let inv = moved.map(|m| m.inverse());
            let d = |q: Vec3| {
                let mut v = inv.map_or(q - p, |m| m.transform_point3(q));
                if let Some(info) = entry(i) {
                    // Distance to the nearest surface. Break ties inside a stack
                    // by distance to the centre, with preference for the palm.
                    return (v.abs() - info.half).max(Vec3::ZERO).length() + 0.04 * v.length();
                }
                match i {
                    4..=5 => v.x -= v.x.clamp(0., 0.093),
                    6..=8 => v.y -= v.y.clamp(-0.175, 0.11),
                    9 => v.z -= v.z.clamp(-0.145, 0.145),
                    10 => v.y -= v.y.clamp(-0.09, 0.09),
                    _ => {}
                }
                v.length()
            };
            let gap = d(at)
                .min(d(palm))
                .min(pad.joints.map_or(f32::INFINITY, |j| d(j[9]).min(d(j[4]))));
            let reach = if i < ORIGINAL { 0.122 } else { 0.074 };
            if gap < score.min(reach)
                && (i >= ORIGINAL || moved.is_some() || palm.y > if i < 4 { 0.78 } else { 0.93 })
            {
                best = Some(i);
                score = gap;
            }
        }
        if best.is_some() || !ray {
            return best;
        }
        let aim = pad.aim?;
        let origin = aim.w_axis.truncate();
        let dir = -aim.z_axis.truncate();
        let mut first = 1.35;
        if let Some((Item::Baked(k), d)) = self.items.ray(origin, dir, first) {
            if same_room(origin + dir * d) {
                best = Some(k);
                first = d;
            }
        }
        for i in (0..COUNT).filter(|&i| free(i)) {
            let p = centre(i);
            if !same_room(p) || self.items.matrix(Item::Baked(i)).is_some() {
                continue;
            }
            let h = entry(i).map_or_else(
                || match i {
                    0..=3 => Vec3::splat(0.047),
                    6..=8 => vec3(0.04, 0.17, 0.04),
                    9 => vec3(0.10, 0.09, 0.14),
                    _ => Vec3::splat(0.06),
                },
                |e| e.half,
            );
            let mut near = 0f32;
            let mut far = first;
            for k in 0..3 {
                let delta = p[k] - origin[k];
                if dir[k].abs() < 1e-6 {
                    if delta.abs() > h[k] {
                        far = -1.;
                        break;
                    }
                } else {
                    let a = (delta - h[k]) / dir[k];
                    let b = (delta + h[k]) / dir[k];
                    near = near.max(a.min(b));
                    far = far.min(a.max(b));
                }
            }
            if near < far {
                first = near;
                best = Some(i);
            }
        }
        best
    }
}
#[cfg(test)]
mod tests {
    use super::super::Room;
    use super::*;
    #[test]
    fn actual_glb_has_whole_props() {
        let scene = interior::Scene::load(
            include_bytes!("../desktop/game/assets/studio.glb"),
            include_bytes!("../desktop/game/furniture.json"),
        )
        .unwrap();
        let mut counts = [0; COUNT];
        for tri in scene.indices.chunks_exact(3) {
            let ids = [0, 1, 2].map(|j| scene.vertices[tri[j] as usize][12] as usize);
            if ids.iter().any(|&v| v >= FIRST) {
                assert_eq!(
                    ids,
                    [ids[0]; 3],
                    "split face at {:?}",
                    &scene.vertices[tri[0] as usize][..3]
                );
                counts[ids[0] - FIRST] += 1;
            }
        }
        eprintln!("baked prop triangles {counts:?}");
        for (i, n) in counts.into_iter().enumerate() {
            assert!(n > 0, "missing geometry for item {i}");
            if let Some(e) = entry(i) {
                match e.label {
                    "paintbrush" => assert_eq!(n, 260, "brush {i} missing tip or shaft"),
                    "potted plant" => {
                        assert_eq!(n, 12860, "plant {i} must not move nearby shelving")
                    }
                    "book" => assert!(n > 400, "book {i} missing covers"),
                    "rolled towel" => assert_eq!(n, 2604, "towel {i}"),
                    _ => {}
                }
            }
        }
        let shader = include_str!("../desktop/game/room.vert");
        assert!(shader.contains(&format!("loosePose[{}]", COUNT * 2)));
        assert!(shader.contains(&format!("part<{}", FIRST + COUNT)));
    }
    #[test]
    fn reach_over_counter_transfer_and_loss() {
        let mut r = Room::default();
        let p = centre(6) + Vec3::X * 0.75;
        let aim = Mat4::from_translation(p) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
        r.vr.input.pads[0].grip = Some(aim);
        r.vr.input.pads[0].aim = Some(aim);
        r.vr_grab(0);
        assert_eq!(r.vr.baked_in_hand[0], Some(6));
        r.vr.input.pads[1].grip = Some(aim);
        r.vr_grab(1);
        assert_eq!(r.vr.baked_in_hand, [None, Some(6)]);
        r.vr_track_props(0.01);
        r.vr.input.pads[1].grip = None;
        for _ in 0..7 {
            r.vr_track_props(0.1);
        }
        assert_eq!(r.vr.baked_in_hand, [None, None]);
    }

    #[test]
    fn wardrobe_contents_require_an_open_door() {
        let mut r = Room::default();
        let k = (0..COUNT)
            .find(|&i| entry(i).is_some_and(|e| e.mesh == "WardrobeShared"))
            .unwrap();
        let at = centre(k);
        r.vr.input.pads[0].grip = Some(Mat4::from_translation(at));
        assert!(!r.vr_pickup(0, at));
        r.slide = 1.;
        assert!(r.vr_pickup(0, at));
        assert_eq!(r.vr.baked_in_hand[0], Some(k));
    }
    #[test]
    fn pick_each_hand_move_and_return() {
        for hand in 0..2 {
            for i in 0..COUNT {
                let mut room = Room::default();
                room.slide = 1.;
                let p = centre(i);
                room.vr.input.pads[hand].grip = Some(Mat4::from_translation(p));
                room.vr_grab(hand);
                assert_eq!(
                    room.vr.baked_in_hand[hand],
                    Some(i),
                    "hand {hand} target {i}"
                );
                room.vr.input.pads[hand].grip = Some(Mat4::from_translation(p + Vec3::Y));
                let (key, m) = room.vr.tableware_pose()[hand];
                assert_eq!(key, (FIRST + i) as i32);
                assert!(m.transform_point3(p).distance(p + Vec3::Y) < 0.1);
                room.vr_grab(hand);
                assert!(!room.vr_occupied(hand));
            }
        }
    }
}
