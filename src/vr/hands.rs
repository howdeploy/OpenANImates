//! VR-only skinned hands. Independent of studio.glb, its hand poses and room shaders.
use super::{Pad, Vr, SIDES};
use eframe::glow::{self, HasContext};
use glam::{vec3, Mat4, Quat, Vec3};
use std::sync::OnceLock;

const N: usize = 25;
pub(super) type Joints = [Vec3; N];
pub(super) type Bones = [Mat4; N];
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

struct Rig {
    rest: Joints,
    vertices: Vec<[f32; 14]>,
    indices: Vec<u32>,
}
impl Rig {
    fn load(bytes: &[u8], side: f32) -> Result<Self, String> {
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
            rest,
            vertices,
            indices,
        })
    }

    fn controller(&self, base: Mat4, curl: Vec3) -> Bones {
        let mut bones = [base; N];
        for (finger, (first, end)) in CHAINS.into_iter().enumerate() {
            let mut transform = base;
            for k in first..end {
                let rotation = if finger == 0 {
                    let amount = curl.z;
                    Mat4::from_rotation_y(-[0.60, 0.27, 0.30][k - first] * amount)
                        * Mat4::from_rotation_x(-[0.34, 0.17, 0.10][k - first] * amount)
                } else {
                    let amount = if finger == 1 {
                        curl.x
                    } else {
                        0.055 + 0.945 * curl.y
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

    fn tracked(&self, base: Mat4, points: &Joints) -> Bones {
        // Retarget joint positions rather than assuming a vendor bone roll.
        let map = |i: usize, rotation: Mat4| {
            Mat4::from_translation(points[i]) * rotation * Mat4::from_translation(-self.rest[i])
        };
        let mut rot = base;
        rot.w_axis = glam::Vec4::W;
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

fn rigs() -> Result<&'static [Rig; 2], String> {
    static RIGS: OnceLock<Result<[Rig; 2], String>> = OnceLock::new();
    RIGS.get_or_init(|| {
        Ok([
            Rig::load(include_bytes!("assets/left.glb"), -1.)?,
            Rig::load(include_bytes!("assets/right.glb"), 1.)?,
        ])
    })
    .as_ref()
    .map_err(Clone::clone)
}

// Close near 22 mm, release past 35 mm. A fist must not trigger both
// selection and grabbing. Keep the active gesture until it is released.
pub(super) fn pinches(points: &Joints, previous: [bool; 2]) -> [bool; 2] {
    let distances = [9, 14].map(|i| points[4].distance(points[i]));
    let mut result = [false; 2];
    if let Some(i) = previous.iter().position(|&b| b) {
        result[i] = distances[i] < 0.035;
    } else {
        let i = usize::from(distances[1] < distances[0]);
        result[i] = distances[i] < 0.022;
    }
    result
}

impl Pad {
    pub(super) fn optical(points: Joints, side: f32) -> Option<Self> {
        let forward = (points[11] - points[0]).try_normalize()?;
        let back = -forward;
        let lateral = (points[21] - points[6]) * side;
        let up = back.cross(lateral).try_normalize()?;
        let right = up.cross(back);
        let centre = points[0].lerp(points[11], 0.56);
        let grip = Mat4::from_cols(
            (up * side).extend(0.),
            (-right * side).extend(0.),
            back.extend(0.),
            centre.extend(1.),
        );
        let aim = Mat4::look_at_rh(points[6], points[6] + forward, up).inverse();
        Some(Self {
            grip: Some(grip),
            aim: Some(aim),
            joints: Some(points),
            ..Default::default()
        })
    }
}

// Include the palm surface and the spaces between phalanges. Use the same
// samples for contact, push-out and grabbing, including tracked hands.
pub(super) fn probes(points: &Joints, mut visit: impl FnMut(Vec3, f32, usize, usize)) {
    for (j, &p) in points.iter().enumerate() {
        let radius = if matches!(j, 0 | 5 | 6 | 10 | 11 | 15 | 16 | 20 | 21) {
            0.020
        } else {
            0.011
        };
        visit(p, radius, j, j);
    }
    for (first, end) in CHAINS {
        for j in first..end {
            visit(
                points[j].lerp(points[j + 1], 0.5),
                if j == first { 0.015 } else { 0.011 },
                j,
                j + 1,
            );
        }
    }
    for (a, b) in [(0, 6), (0, 11), (0, 16), (0, 21), (6, 16), (11, 21)] {
        visit(points[a].lerp(points[b], 0.5), 0.022, a, b);
    }
}

// Rigid body contact uses a closer fit than hair, cloth or gesture reach.
// Use the same probe sizes for separation and subsequent surface picking.
fn contact_probes(points: &Joints, mut visit: impl FnMut(Vec3, f32, usize, usize)) {
    probes(points, |p, r, a, b| {
        let inset = if r >= 0.020 { 0.005 } else { 0.002 };
        visit(p, r - inset, a, b);
    });
}

impl super::Room {
    pub(in crate::ui) fn vr_secondary_contacts(
        &self,
        rig: &crate::ui::rig::Rig,
        field: &mut crate::ui::skirt::hand_field::Field,
    ) {
        let origin = rig.unscaled(Vec3::ZERO);
        let scale = 1. / rig.unscaled(Vec3::X).distance(origin);
        let input = field.input(origin, scale);
        if !self.vr_active() || self.vr_contact_blocked() {
            return;
        }
        let Some(inverse) = self.vr.body.room_to_model() else {
            return;
        };
        let radius_scale = inverse.transform_vector3(Vec3::X).length();
        for (i, dst) in input.iter_mut().enumerate() {
            if self.vr_prop_busy(i) || self.vr.input.pads[i].grip.is_none() {
                continue;
            }
            if let Some(points) = &self.vr.last_joints[i] {
                probes(points, |p, r, _, _| {
                    dst.push((inverse.transform_point3(p), r * radius_scale))
                });
            }
        }
    }
}

impl Vr {
    pub(super) fn skin_contact(
        &self,
        i: usize,
        body: &super::placement::BodySpace,
    ) -> Option<Vec3> {
        let bones = self.bones(i)?;
        let rest = &rigs().ok()?[i].rest;
        let points = std::array::from_fn(|j| bones[j].transform_point3(rest[j]));
        let mut closest = None;
        let mut gap = f32::INFINITY;
        contact_probes(&points, |p, r, _, _| {
            if let Some((at, d)) = body.vr_surface_point(p, r) {
                if d < gap {
                    closest = Some(at);
                    gap = d;
                }
            }
        });
        closest
    }

    // Test the posed skin joints against the animated companion. The whole
    // hand retracts together so neither optical nor controller fingers stretch.
    pub(super) fn constrain(&mut self, body: &super::placement::BodySpace, eye: Vec3) {
        let Ok(rigs) = rigs() else { return };
        for i in 0..2 {
            let Some(bones) = self.bones(i) else {
                self.last_joints[i] = None;
                continue;
            };
            let points: Joints =
                std::array::from_fn(|j| bones[j].transform_point3(rigs[i].rest[j]));
            let mut shift = Vec3::ZERO;
            // If tracking starts with the palm embedded, resolve the whole hand
            // toward the player first, so fingers do not exit on opposite sides.
            if self.last_joints[i].is_none() {
                let palm = points[0].lerp(points[11], 0.56);
                let push = body.vr_joint_push(None, palm, 0.019, eye);
                if push.length() > 0.11 {
                    let axis = push.normalize();
                    shift = push
                        + axis
                            * points
                                .iter()
                                .map(|p| (palm - *p).dot(axis))
                                .fold(0., f32::max);
                }
            }
            for _ in 0..7 {
                let mut largest = Vec3::ZERO;
                contact_probes(&points, |p, r, a, b| {
                    let old = self.last_joints[i].as_ref().map(|j| j[a].lerp(j[b], 0.5));
                    let correction = body.vr_joint_push(old, p + shift, r, eye);
                    if correction.length_squared() > largest.length_squared() {
                        largest = correction;
                    }
                });
                if largest.length_squared() < 1e-8 {
                    break;
                }
                shift += largest;
            }
            let pad = &mut self.input.pads[i];
            self.last_joints[i] = Some(points.map(|p| p + shift));
            for m in [&mut pad.grip, &mut pad.aim].into_iter().flatten() {
                m.w_axis += shift.extend(0.);
            }
            if let Some(joints) = &mut pad.joints {
                for j in joints {
                    *j += shift;
                }
            }
        }
    }

    pub(super) fn hand(&self, i: usize) -> Option<Mat4> {
        let pad = self.input.pads[i];
        let grip = pad.grip?;
        let side = SIDES[i];
        let wrist = pad.aim.map_or(grip.z_axis, |aim| aim.z_axis).truncate();
        let normal = grip.x_axis.truncate() * side.sign();
        let x = normal.cross(wrist).try_normalize()?;
        Some(
            Mat4::from_cols(
                x.extend(0.),
                wrist.cross(x).extend(0.),
                wrist.extend(0.),
                grip.w_axis,
            ) * side.mirror(),
        )
    }
    pub(super) fn bones(&self, i: usize) -> Option<Bones> {
        let base = self.hand(i)?;
        let rig = &rigs().ok()?[i];
        Some(match &self.input.pads[i].joints {
            Some(points) => rig.tracked(base, points),
            None => rig.controller(base, self.curls[i]),
        })
    }
    // Only the rendered skeleton follows the companion. Raw tracking stays
    // independent for the walking signal, object picking and optical gestures.
    pub(super) fn display_bones(&self, i: usize) -> Option<Bones> {
        let Some((palm, blend)) = self.companion.attachment(i) else {
            return self.bones(i);
        };
        let rig = &rigs().ok()?[i];
        let grip = self.input.pads[i].grip?;
        let mut bones = if self.input.pads[i].joints.is_some() {
            self.bones(i)?
        } else {
            let curls = self.curls[i];
            rig.controller(self.hand(i)?, curls.lerp(vec3(0.62, 0.72, 0.58), blend))
        };
        let center = bones[0]
            .transform_point3(rig.rest[0])
            .lerp(bones[11].transform_point3(rig.rest[11]), 0.56);
        let inward = grip
            .transform_vector3(Self::palm_offset(SIDES[i]))
            .normalize_or_zero();
        let shift = (palm - inward * 0.042 - center).clamp_length_max(0.38) * blend;
        for bone in &mut bones {
            bone.w_axis += shift.extend(0.);
        }
        Some(bones)
    }
    pub(super) fn fingertip(&self, i: usize) -> Option<Vec3> {
        Some(self.bones(i)?[9].transform_point3(rigs().ok()?[i].rest[9]))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum HandPass {
    Opaque,
    Depth,
    Tint,
}
impl HandPass {
    fn accepts(self, opaque: bool) -> bool {
        (self == Self::Opaque) == opaque
    }
}

struct Mesh {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    ibo: glow::Buffer,
    count: i32,
}
pub(super) struct Renderer {
    program: glow::Program,
    meshes: [Mesh; 2],
}

unsafe fn bytes<T>(data: &[T]) -> &[u8] {
    std::slice::from_raw_parts(data.as_ptr().cast(), std::mem::size_of_val(data))
}

impl Renderer {
    pub(super) unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let rigs = rigs()?;
        let program = gl.create_program()?;
        for (kind, src) in [
            (glow::VERTEX_SHADER, include_str!("hands.vert")),
            (glow::FRAGMENT_SHADER, include_str!("hands.frag")),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, src);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let err = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                return Err(err);
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            let err = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(err);
        }
        let upload = |rig: &Rig| -> Result<Mesh, String> {
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            let ibo = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&rig.vertices), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ibo));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                bytes(&rig.indices),
                glow::STATIC_DRAW,
            );
            for (i, n, offset) in [(0, 3, 0), (1, 3, 12), (2, 4, 24), (3, 4, 40)] {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, n, glow::FLOAT, false, 56, offset);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            Ok(Mesh {
                vao,
                vbo,
                ibo,
                count: rig.indices.len() as i32,
            })
        };
        let meshes = [upload(&rigs[0])?, upload(&rigs[1])?];
        eprintln!("OpenXR: loaded both 25-joint hand meshes");
        Ok(Self { program, meshes })
    }
    pub(super) unsafe fn draw(
        &self,
        gl: &glow::Context,
        vp: Mat4,
        eye: Vec3,
        hands: &[Option<Bones>; 2],
        solid: [bool; 2],
    ) {
        if hands.iter().all(Option::is_none) {
            return;
        }
        gl.use_program(Some(self.program));
        let loc = |s| gl.get_uniform_location(self.program, s);
        gl.uniform_matrix_4_f32_slice(loc("vp").as_ref(), false, &vp.to_cols_array());
        gl.uniform_3_f32_slice(loc("eye").as_ref(), &eye.to_array());
        gl.enable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        // Opaque controller hands write colour and depth together. Render them
        // before any translucent hand, including mixed controller/optical input.
        let solid_uniform = loc("solid");
        let bone_uniform = loc("bones[0]");
        for pass in [HandPass::Opaque, HandPass::Depth, HandPass::Tint] {
            for ((mesh, pose), opaque) in self.meshes.iter().zip(hands).zip(solid) {
                let Some(bones) = pose else { continue };
                if !pass.accepts(opaque) {
                    continue;
                }
                let tint = pass == HandPass::Tint;
                let color = pass != HandPass::Depth;
                if tint {
                    gl.enable(glow::BLEND);
                    gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
                } else {
                    gl.disable(glow::BLEND);
                }
                gl.depth_mask(!tint);
                gl.color_mask(color, color, color, color);
                gl.depth_func(if tint { glow::EQUAL } else { glow::LEQUAL });
                gl.uniform_1_i32(solid_uniform.as_ref(), i32::from(opaque));
                let data = bones.map(|m| m.to_cols_array());
                gl.uniform_matrix_4_f32_slice(bone_uniform.as_ref(), false, data.as_flattened());
                gl.bind_vertex_array(Some(mesh.vao));
                gl.draw_elements(glow::TRIANGLES, mesh.count, glow::UNSIGNED_INT, 0);
            }
        }
        gl.depth_mask(true);
        gl.depth_func(glow::LEQUAL);
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }
    pub(super) unsafe fn destroy(&self, gl: &glow::Context) {
        for m in &self.meshes {
            gl.delete_vertex_array(m.vao);
            gl.delete_buffer(m.vbo);
            gl.delete_buffer(m.ibo);
        }
        gl.delete_program(self.program);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controller_and_optical_passes_do_not_double_draw() {
        use HandPass::*;
        let passes = |opaque| {
            [Opaque, Depth, Tint]
                .into_iter()
                .filter(|pass| pass.accepts(opaque))
                .collect::<Vec<_>>()
        };
        assert_eq!(passes(true), [Opaque]);
        assert_eq!(passes(false), [Depth, Tint]);
    }
    #[test]
    fn pinch_hysteresis_keeps_one_gesture() {
        let mut points = [Vec3::ZERO; N];
        points[9] = Vec3::X * 0.018;
        points[14] = Vec3::Y * 0.020;
        let select = pinches(&points, [false; 2]);
        assert_eq!(select, [true, false]);
        points[9].x = 0.030;
        assert_eq!(pinches(&points, select), select);
        points[9].x = 0.040;
        assert_eq!(pinches(&points, select), [false; 2]);
        assert_eq!(pinches(&points, [false; 2]), [false, true]);
    }
    #[test]
    fn both_skins_follow_every_tracked_joint() {
        for (i, r) in rigs().unwrap().iter().enumerate() {
            let mut points = r.rest.map(|v| v * 1.1 + Vec3::Y);
            points[9].y -= 0.02;
            let pad = Pad::optical(points, SIDES[i].sign()).unwrap();
            let mut vr = Vr::default();
            vr.input.pads[i] = pad;
            let bones = vr.bones(i).unwrap();
            for j in 0..N {
                assert!(bones[j]
                    .transform_point3(r.rest[j])
                    .abs_diff_eq(points[j], 1e-5));
            }
            assert!(vr.fingertip(i).unwrap().abs_diff_eq(points[9], 1e-5));
            assert!(r
                .vertices
                .iter()
                .all(|v| (v[10..].iter().sum::<f32>() - 1.).abs() < 0.01));
        }
    }
}

#[test]
fn displayed_palm_settles_without_changing_tracking() {
    use super::{Model, Room};
    for i in 0..2 {
        let mut r = Room::default();
        let mut m = Model::default();
        let grip = Vec3::Y + Vec3::Z * 0.095;
        m.anchors.push((crate::Target::LeftHand, Vec3::Y));
        m.vr_palms[0] = Some(Vec3::Y + Vec3::X * 0.03);
        r.vr.comfort.dt = 1. / 90.;
        r.vr.input.pads[i].grip = Some(Mat4::from_translation(grip));
        r.vr.input.pads[i].grab = 1.;
        r.vr.raw_grip[i] = Some(grip);
        r.vr_wrists(&m, Mat4::IDENTITY);
        r.vr_grab(i);
        assert!(r.vr.companion.owns(i));
        let rig = &rigs().unwrap()[i];
        let center = |bones: Bones| {
            bones[0]
                .transform_point3(rig.rest[0])
                .lerp(bones[11].transform_point3(rig.rest[11]), 0.56)
        };
        let before = center(r.vr.bones(i).unwrap());
        for _ in 0..30 {
            r.vr_wrists(&m, Mat4::IDENTITY);
        }
        let after = center(r.vr.display_bones(i).unwrap());
        assert!((after.distance(m.vr_palms[0].unwrap()) - 0.042).abs() < 0.001);
        assert_eq!(r.vr.raw_grip[i], Some(grip));
        assert_eq!(center(r.vr.bones(i).unwrap()), before);
        r.vr.input.pads[i].grab = 0.;
        r.vr_wrists(&m, Mat4::IDENTITY);
        assert_eq!(center(r.vr.display_bones(i).unwrap()), before);
    }
}

#[test]
fn rigid_contact_fits_closer_than_gesture_envelope() {
    let points = [Vec3::ZERO; 25];
    let mut palm = 0f32;
    let mut tip = 0f32;
    contact_probes(&points, |_, r, a, b| {
        palm = palm.max(r);
        if a == 9 && b == 9 {
            tip = r;
        }
    });
    assert!((palm - 0.017).abs() < 1e-6);
    assert!((tip - 0.009).abs() < 1e-6);
    let mut envelope = 0f32;
    probes(&points, |_, r, _, _| envelope = envelope.max(r));
    assert!((envelope - 0.022).abs() < 1e-6);
}
