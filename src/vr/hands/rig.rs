use super::{super::input::Hand, thumb};
use glam::{vec3, Mat4, Quat, Vec3, Vec4};

const N: usize = 25;
type Joints = [Vec3; N];
type Bones = [Mat4; N];

pub(super) struct Skin {
    pub(super) bones: Bones,
    pub(super) solid: bool,
}

const CHAINS: [(usize, usize); 5] = [(1, 4), (5, 9), (10, 14), (15, 19), (20, 24)];

// WebXR's named joints match OpenXR joints 1..25. The two GLBs use
// opposite storage orders, so remap both the vertices and the bind poses.
fn joint(name: &str) -> Option<usize> {
    if name == "wrist" {
        return Some(0);
    }
    let (finger, bone) = name.split_once('-')?;
    let first = match finger {
        "thumb" => 1,
        "index" => 5,
        "middle" => 10,
        "ring" => 15,
        "pinky" => 20,
        _ => return None,
    };
    let names = if first == 1 {
        &["metacarpal", "phalanx-proximal", "phalanx-distal", "tip"][..]
    } else {
        &[
            "finger-metacarpal",
            "finger-phalanx-proximal",
            "finger-phalanx-intermediate",
            "finger-phalanx-distal",
            "finger-tip",
        ][..]
    };
    names.iter().position(|&s| s == bone).map(|i| first + i)
}

// These are visual targets. Proximity, contact and button travel stay
// independent in the input snapshot (including when a sensor is absent).
#[derive(Clone, Copy)]
struct Fingers {
    thumb: Vec4,
    index: f32,
    grasp: f32,
}

#[derive(Default)]
pub(super) struct FingerMotion {
    previous: Option<(i64, Fingers)>,
    pub(super) thumb: thumb::Motion,
}

impl FingerMotion {
    fn sample(&mut self, hand: &Hand, time_ns: i64) -> Fingers {
        if self
            .previous
            .is_some_and(|(last, _)| !(1..100_000_000).contains(&time_ns.saturating_sub(last)))
        {
            *self = Self::default();
        }
        let mut target = controller_fingers(hand, self.thumb.sample(hand, time_ns));
        if let Some((last, previous)) = self.previous {
            let dt = time_ns.saturating_sub(last);

            // Ease discrete sensor transitions over a few frames. Keep
            // mechanical trigger travel, grip and wrist motion immediate.
            let blend = 1. - (-(dt as f32) / 30_000_000.).exp();
            target.thumb = previous.thumb.lerp(target.thumb, blend);
            target.index = previous.index + blend * (target.index - previous.index);
        }
        self.previous = Some((time_ns, target));
        target.index += (1. - target.index) * hand.trigger.unwrap_or_default();
        target
    }
}

fn controller_fingers(hand: &Hand, thumb: Vec4) -> Fingers {
    let touch = hand.touch;
    let squeeze = hand.squeeze.unwrap_or_default();
    // Touch Plus curl reaches 1 with the finger resting flat on the trigger.
    // The remaining bend comes from mechanical travel.
    let index = if touch.trigger == Some(true) {
        0.16 + 0.12 * touch.index_curl.unwrap_or(1.)
    } else if touch.index_near == Some(true) {
        0.10 + 0.18 * touch.index_curl.unwrap_or_default()
    } else {
        0.28 * touch.index_curl.unwrap_or_default()
    };
    Fingers {
        thumb,
        index,
        grasp: 0.055 + 0.945 * squeeze,
    }
}

pub(super) struct Rig {
    side: f32,
    rest: Joints,
    pub(super) vertices: Vec<[f32; 14]>,
    pub(super) indices: Vec<u32>,
}
impl Rig {
    pub(super) fn load(index: usize) -> Result<Self, String> {
        let (bytes, side): (&[u8], f32) = match index {
            0 => (include_bytes!("../assets/left.glb"), -1.),
            1 => (include_bytes!("../assets/right.glb"), 1.),
            _ => return Err("invalid hand index".into()),
        };
        let file = gltf::Gltf::from_slice(bytes).map_err(|e| e.to_string())?;
        let data = file.blob.as_deref().ok_or("missing hand mesh data")?;
        let skin = file.skins().next().ok_or("missing hand skin")?;
        let mut order = Vec::new();
        for j in skin.joints() {
            let id = joint(j.name().unwrap_or("")).ok_or("unknown hand joint")?;
            if order.contains(&id) {
                return Err("duplicate hand joint".into());
            }
            order.push(id);
        }
        let binds = skin
            .reader(|_| Some(data))
            .read_inverse_bind_matrices()
            .ok_or("missing bind pose")?;
        if order.len() != N || binds.len() != N {
            return Err("invalid hand skeleton".into());
        }
        // Neutral coordinates: fingers along -Z, nails along +Y, thumb on -X.
        let axes = |p: Vec3| vec3(p.z, side * p.x, p.y);
        let mut rest = [Vec3::ZERO; N];
        for (&idx, b) in order.iter().zip(binds) {
            rest[idx] = axes(Mat4::from_cols_array_2d(&b).inverse().w_axis.truncate());
        }
        let centre = rest[0].lerp(rest[11], 0.56);
        for p in &mut rest {
            *p -= centre;
        }
        let prim = file
            .meshes()
            .next()
            .and_then(|m| m.primitives().next())
            .ok_or("missing hand primitive")?;
        let r = prim.reader(|_| Some(data));
        let positions = r.read_positions().ok_or("missing positions")?;
        let normals = r.read_normals().ok_or("missing normals")?;
        let joints = r.read_joints(0).ok_or("missing joints")?.into_u16();
        let weights = r.read_weights(0).ok_or("missing weights")?.into_f32();
        let mut vertices = Vec::new();
        for (((p, n), ids), w) in positions.zip(normals).zip(joints).zip(weights) {
            let mut v = [0.; 14];
            v[..3].copy_from_slice(&(axes(Vec3::from_array(p)) - centre).to_array());
            v[3..6].copy_from_slice(&axes(Vec3::from_array(n)).to_array());
            for k in 0..4 {
                v[6 + k] = *order.get(ids[k] as usize).ok_or("invalid joint")? as f32;
            }
            v[10..].copy_from_slice(&w);
            vertices.push(v);
        }
        let indices: Vec<_> = r
            .read_indices()
            .ok_or("missing indices")?
            .into_u32()
            .collect();
        if indices.is_empty() || indices.iter().any(|&i| i as usize >= vertices.len()) {
            return Err("invalid hand indices".into());
        }
        Ok(Self {
            side,
            rest,
            vertices,
            indices,
        })
    }

    // The shader applies these matrices directly to the neutral mesh.
    #[cfg(test)]
    fn pose(&self, hand: &Hand) -> Option<Skin> {
        // Measure the settled pose after confirming discrete contact.
        let mut motion = FingerMotion::default();
        motion.thumb.sample(hand, 0);
        self.pose_at(hand, &mut motion, 20_000_000)
    }

    pub(super) fn pose_at(
        &self,
        hand: &Hand,
        motion: &mut FingerMotion,
        time_ns: i64,
    ) -> Option<Skin> {
        if let Some(points) = &hand.joints {
            if let Some(base) = self.palm(points) {
                *motion = FingerMotion::default();
                return Some(Skin {
                    bones: self.tracked(base, points),
                    solid: false,
                });
            }
        }

        let Some(grip) = hand.grip else {
            *motion = FingerMotion::default();
            return None;
        };
        let wrist = hand.aim.unwrap_or(grip).z_axis.truncate().try_normalize()?;
        let normal = grip.x_axis.truncate() * self.side;
        let x = normal.cross(wrist).try_normalize()?;
        let base = Mat4::from_cols(
            (x * self.side).extend(0.),
            wrist.cross(x).extend(0.),
            wrist.extend(0.),
            grip.w_axis,
        );
        Some(Skin {
            bones: self.controller(base, motion.sample(hand, time_ns)),
            solid: true,
        })
    }

    fn palm(&self, points: &Joints) -> Option<Mat4> {
        if !points.iter().all(|p| p.is_finite()) {
            return None;
        }
        let back = (points[0] - points[11]).try_normalize()?;
        let lateral = points[21] - points[6];
        let up = back.cross(lateral).try_normalize()? * self.side;
        // The neutral meshes share a thumb axis, so reflect X on the left.
        let x = up.cross(back) * self.side;
        Some(Mat4::from_cols(
            x.extend(0.),
            up.extend(0.),
            back.extend(0.),
            glam::Vec4::W,
        ))
    }

    fn controller(&self, base: Mat4, fingers: Fingers) -> Bones {
        let mut bones = [base; N];
        let thumb = thumb::rotations(fingers.thumb);
        for (finger, (first, end)) in CHAINS.into_iter().enumerate() {
            let mut transform = base;
            for k in first..end {
                let rotation = if finger == 0 {
                    thumb[k - first]
                } else {
                    let amount = if finger == 1 {
                        fingers.index
                    } else {
                        fingers.grasp
                    };
                    let hinge = [0., 1.22, 1.48, 0.84][k - first];
                    Mat4::from_rotation_x(-hinge * amount)
                };
                let p = self.rest[k];
                transform =
                    transform * Mat4::from_translation(p) * rotation * Mat4::from_translation(-p);
                bones[k] = transform;
            }
            bones[end] = transform;
        }
        bones
    }

    fn tracked(&self, rot: Mat4, points: &Joints) -> Bones {
        // Retarget joint positions rather than assuming a vendor bone roll.
        let map = |i: usize, rotation: Mat4| {
            Mat4::from_translation(points[i]) * rotation * Mat4::from_translation(-self.rest[i])
        };
        let mut bones = [map(0, rot); N];
        for (first, end) in CHAINS {
            let mut orientation = rot;
            for k in first..end {
                let from = orientation
                    .transform_vector3(self.rest[k + 1] - self.rest[k])
                    .normalize_or_zero();
                let to = (points[k + 1] - points[k]).normalize_or_zero();
                if from.is_normalized() && to.is_normalized() {
                    orientation = Mat4::from_quat(Quat::from_rotation_arc(from, to)) * orientation;
                }
                bones[k] = map(k, orientation);
            }
            bones[end] = map(end, orientation);
        }
        bones
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_skins_follow_world_joints_even_with_a_controller() {
        for index in 0..2 {
            let rig = Rig::load(index).unwrap();
            assert!(rig.vertices.iter().all(|v| {
                v[6..10].iter().all(|&id| (0.0..N as f32).contains(&id))
                    && (v[10..].iter().sum::<f32>() - 1.).abs() < 0.01
            }));
            let mut points = rig.rest.map(|v| v * vec3(rig.side, 1., 1.) * 1.1 + Vec3::Y);
            points[9].y -= 0.02;
            let mut hand = Hand {
                joints: Some(points),
                ..Default::default()
            };
            let bones = rig.pose(&hand).unwrap().bones;
            let tip_axis = bones[8]
                .transform_vector3(rig.rest[9] - rig.rest[8])
                .normalize();
            assert!(tip_axis.abs_diff_eq((points[9] - points[8]).normalize(), 1e-4));
            hand.grip = Some(Mat4::IDENTITY);
            hand.touch.rest = Some(true);
            hand.touch.trigger = Some(true);
            hand.touch.index_curl = Some(1.0);
            assert!(!rig.pose(&hand).unwrap().solid);
            assert_eq!(rig.pose(&hand).unwrap().bones, bones);
            for j in 0..N {
                assert!(bones[j]
                    .transform_point3(rig.rest[j])
                    .abs_diff_eq(points[j], 1e-5));
                assert!((bones[j].determinant() - rig.side).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn contact_moves_only_the_expected_finger_before_click() {
        for side in 0..2 {
            let rig = Rig::load(side).unwrap();
            let mut hand = Hand {
                grip: Some(Mat4::IDENTITY),
                ..Default::default()
            };
            let tip =
                |h: &Hand, i: usize| rig.pose(h).unwrap().bones[i].transform_point3(rig.rest[i]);
            let open = tip(&hand, 4);
            let straight = tip(&hand, 9);
            hand.touch.thumb_near = Some(true);
            let near = tip(&hand, 4);
            hand.touch.rest = Some(true);
            let rest = tip(&hand, 4);
            hand.touch.rest = None;
            hand.touch.stick = Some(true);
            let stick = tip(&hand, 4);
            hand.touch.stick = None;
            hand.touch.secondary = Some(true);
            let secondary = tip(&hand, 4);
            hand.touch.secondary = None;
            hand.touch.primary = Some(true);
            let primary = tip(&hand, 4);
            hand.primary = Some(true);
            let pressed = tip(&hand, 4);
            let targets = [open, near, rest, stick, secondary, primary, pressed];
            for (i, p) in targets.iter().enumerate() {
                assert!(targets[..i].iter().all(|q| p.distance(*q) > 0.001));
            }
            assert_eq!(tip(&hand, 9), straight);
            hand.touch.index_near = Some(true);
            let hover = tip(&hand, 9);
            hand.touch.trigger = Some(true);
            let contact = tip(&hand, 9);
            hand.trigger = Some(1.);
            let full = tip(&hand, 9);
            assert!(straight.distance(hover) > 0.001);
            assert!(straight.distance(hover) < straight.distance(contact));
            assert!(straight.distance(contact) < straight.distance(full));
            assert_eq!(tip(&hand, 4), pressed);
            let mut last = 0.;
            for curl in [0., 0.25, 0.5, 0.75, 1.] {
                hand.touch.index_curl = Some(curl);
                assert!(tip(&hand, 9).abs_diff_eq(full, 1e-5));
                hand.trigger = Some(0.);
                let distance = straight.distance(tip(&hand, 9));
                assert!(distance > last);
                last = distance;
                hand.trigger = Some(1.);
            }
            hand.touch = Default::default();
            assert_eq!(tip(&hand, 9), full);
            hand.trigger = None;
            hand.touch.index_curl = Some(1.);
            assert_eq!(tip(&hand, 9), contact);
        }
    }

    #[test]
    fn thumb_flexes_at_both_hinges_and_reaches_distinct_surfaces() {
        for side in 0..2 {
            let rig = Rig::load(side).unwrap();
            let mut hand = Hand {
                grip: Some(Mat4::IDENTITY),
                ..Default::default()
            };
            let measure = |h: &Hand| {
                let bones = rig.pose(h).unwrap().bones;
                let [a, b, c, tip] = [1, 2, 3, 4].map(|i| bones[i].transform_point3(rig.rest[i]));
                let mcp = (b - a).angle_between(c - b).to_degrees();
                let ip = (c - b).angle_between(tip - c).to_degrees();
                (tip, mcp, ip)
            };
            let open = measure(&hand);
            hand.touch.rest = Some(true);
            let shelf = measure(&hand);
            hand.touch.rest = None;
            let [primary, secondary] = [true, false].map(|first| {
                hand.touch.primary = Some(first);
                hand.touch.secondary = Some(!first);
                let contact = measure(&hand);
                hand.primary = Some(first);
                hand.secondary = Some(!first);
                let click = measure(&hand);
                hand.primary = None;
                hand.secondary = None;
                assert!(
                    contact.1 > open.1 && contact.2 > open.2 + 12.,
                    "{contact:?}"
                );
                assert!(
                    click.1 > contact.1 + 3. && click.2 > contact.2 + 5.,
                    "{click:?}"
                );
                assert!(click.0.distance(contact.0) > 0.005);
                assert!(shelf.0.distance(contact.0) > 0.014);
                contact
            });
            assert!(primary.0.distance(secondary.0) > 0.010);
            assert!(shelf.0.distance(open.0) > 0.040);
        }
    }

    #[test]
    fn thumb_stays_close_to_the_palm_and_clear_of_the_trigger_finger() {
        for side in 0..2 {
            let rig = Rig::load(side).unwrap();
            for surface in 0..4 {
                let mut h = Hand {
                    grip: Some(Mat4::IDENTITY),
                    ..Default::default()
                };
                h.touch.rest = Some(surface == 0);
                h.touch.stick = Some(surface == 1);
                h.touch.primary = Some(surface == 2);
                h.touch.secondary = Some(surface == 3);
                for pressed in [false, true] {
                    h.stick_click = Some(pressed && surface == 1);
                    h.primary = Some(pressed && surface == 2);
                    h.secondary = Some(pressed && surface == 3);
                    for step in 0..=40 {
                        h.trigger = Some(step as f32 / 40.);
                        let bones = rig.pose(&h).unwrap().bones;
                        let point = |j: usize| bones[j].transform_point3(rig.rest[j]);
                        // With a neutral grip, world X measures lateral reach.
                        let tip = point(4);
                        assert!(
                            tip.x.abs() < 0.073,
                            "side {side}, surface {surface}: {tip:?}"
                        );
                        for j in 6..9 {
                            let a = point(j);
                            let axis = point(j + 1) - a;
                            let t = (tip - a).dot(axis) / axis.length_squared();
                            let closest = a + axis * t.clamp(0., 1.);
                            assert!(tip.distance(closest) > 0.018,
                                "side {side}, surface {surface}, trigger step {step}, click {pressed}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn touch_eases_without_delaying_trigger_or_carrying_across_tracking_loss() {
        let rig = Rig::load(0).unwrap();
        let mut motion = FingerMotion::default();
        let mut hand = Hand {
            grip: Some(Mat4::IDENTITY),
            ..Default::default()
        };
        motion.sample(&hand, 0);
        hand.touch.trigger = Some(true);
        hand.touch.rest = Some(true);
        let step = motion.sample(&hand, 11_000_000);
        assert!(step.index > 0. && step.index < 0.28);
        assert_eq!(step.thumb.w, 0.);
        let settled = motion.sample(&hand, 28_000_000);
        assert!(settled.thumb.w > 0. && settled.thumb.w < 0.98);
        hand.trigger = Some(1.);
        assert_eq!(motion.sample(&hand, 30_000_000).index, 1.);
        assert!(rig
            .pose_at(&Hand::default(), &mut motion, 33_000_000)
            .is_none());
        hand.trigger = None;
        assert_eq!(motion.sample(&hand, 44_000_000).index, 0.28);
        hand.touch = Default::default();
        assert_eq!(motion.sample(&hand, 200_000_000).index, 0.);
    }

    #[test]
    fn controller_uses_grip_position_aim_direction_and_independent_curls() {
        for index in 0..2 {
            let rig = Rig::load(index).unwrap();
            let mut hand = Hand {
                aim: Some(Mat4::IDENTITY),
                ..Default::default()
            };
            assert!(rig.pose(&hand).is_none());
            hand.grip = Some(Mat4::from_translation(Vec3::Y) * Mat4::from_rotation_x(0.75));
            let open = rig.pose(&hand).unwrap().bones;
            assert_eq!(open[0].w_axis, Vec3::Y.extend(1.));
            assert_eq!(open[0].z_axis, Vec3::Z.extend(0.));
            let tip = |bones: &Bones, j: usize| bones[j].transform_point3(rig.rest[j]);
            hand.squeeze = Some(1.);
            let squeezed = rig.pose(&hand).unwrap().bones;
            assert_eq!(tip(&open, 9), tip(&squeezed, 9));
            for j in [14, 19, 24] {
                assert!(tip(&open, j).distance(tip(&squeezed, j)) > 0.04);
            }
            hand.trigger = Some(1.);
            let bent = rig.pose(&hand).unwrap().bones;
            assert!(tip(&bent, 9).z > tip(&open, 9).z + 0.07);
            assert_eq!(tip(&bent, 14), tip(&squeezed, 14));
            hand.primary = Some(true);
            let pressed = rig.pose(&hand).unwrap().bones;
            assert!(tip(&pressed, 4).distance(tip(&bent, 4)) > 0.01);
            hand.joints = Some([Vec3::ZERO; N]);
            let fallback = rig.pose(&hand).unwrap();
            assert!(fallback.solid);
            assert_eq!(fallback.bones, pressed);
        }
    }
}
