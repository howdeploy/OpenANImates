//! One-shot welcome turn over the CC0 Universal Animation Library's neutral idle sway.
//! Retargets via world-space deltas from canonical T-pose onto any humanoid rig.
use super::{Rig, Trs};
use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};

pub(in crate::ui) fn duration() -> f32 {
    super::task_anim::welcome_motion().support[3]
}

pub(in crate::ui) const KNOCK_DURATION: f32 = 6.4;
pub(in crate::ui) const ARRIVE: f32 = 1.32;
pub(in crate::ui) const IMPACTS: [f32; 5] = [1.73, 1.98, 3.08, 3.32, 3.61];
pub(in crate::ui) const POWER: [f32; 5] = [0.41, 0.51, 0.76, 0.69, 0.88];
pub(in crate::ui) const LEAVE: f32 = 4.38;

// Keep the authored walk and head tilt. Sample the striking arm separately during the pause.
fn knock_sample(time: f32) -> f32 {
    let [a, b, c, d, e] = IMPACTS;
    let keys = [(0., 0.), (ARRIVE, 47.), (a, 61.), (b, 66.), (c, 115.),
                (d, 120.), (e, 125.), (LEAVE, 145.), (KNOCK_DURATION, 244.)];
    for pair in keys.windows(2) {
        let [(start, from), (end, to)] = [pair[0], pair[1]];
        if time <= end {
            return (from + (to - from) * (time - start) / (end - start)) / 30.;
        }
    }
    244. / 30.
}

#[derive(Deserialize)]
struct Pack {
    idle: ClipData,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Welcome {
    spin: [f32; 2],
    support: [f32; 4],
    free_foot: [f32; 4],
    foot_offset: [f32; 3],
    phrases: Vec<Phrase>,
}

#[derive(Deserialize)]
struct Phrase {
    window: [f32; 4],
    // Anatomical yaw, pitch and roll, in degrees relative to the standing pose.
    joints: Vec<(String, f32, f32, f32)>,
}

#[derive(Deserialize)]
struct KnockData {
    duration: f32,
    frames: usize,
    hips: Vec<[f32; 3]>,
    bones: HashMap<String, Vec<[f32; 4]>>,
    shapes: HashMap<String, Vec<f32>>,
}

struct KnockClip {
    duration: f32,
    frames: usize,
    hips: Vec<Vec3>,
    bones: HashMap<String, Vec<Quat>>,
    shapes: HashMap<String, Vec<f32>>,
}

impl KnockClip {
    fn from_data(d: KnockData) -> Self {
        let hips = d.hips.into_iter().map(Vec3::from_array).collect();
        let bones = d
            .bones
            .into_iter()
            .map(|(k, v)| (k, v.into_iter().map(|q| Quat::from_array(q).normalize()).collect()))
            .collect();
        Self {
            duration: d.duration.max(1e-3),
            frames: d.frames.max(1),
            hips,
            bones,
            shapes: d.shapes,
        }
    }

    fn frame_index(&self, time: f32) -> (usize, usize, f32) {
        let max_f = (self.frames.saturating_sub(1)) as f32;
        let scaled = (time.clamp(0., self.duration) / self.duration) * max_f;
        let i0 = (scaled.floor() as usize).min(self.frames.saturating_sub(1));
        let i1 = (i0 + 1).min(self.frames.saturating_sub(1));
        (i0, i1, scaled.fract())
    }

    fn hips_at(&self, time: f32) -> Vec3 {
        let (i0, i1, f) = self.frame_index(time);
        self.hips[i0].lerp(self.hips[i1], f)
    }

    fn rot_at(&self, bone: &str, time: f32) -> Option<Quat> {
        let track = self.bones.get(bone)?;
        let (i0, i1, f) = self.frame_index(time);
        Some(track[i0].slerp(track[i1], f).normalize())
    }

    fn shape_at(&self, name: &str, time: f32) -> f32 {
        let Some(track) = self.shapes.get(name) else { return 0. };
        let (i0, i1, f) = self.frame_index(time);
        let a = track.get(i0).copied().unwrap_or(0.);
        let b = track.get(i1).copied().unwrap_or(a);
        a + (b - a) * f
    }
}

fn knock_clip() -> &'static KnockClip {
    static CLIP: OnceLock<KnockClip> = OnceLock::new();
    CLIP.get_or_init(|| {
        let data: KnockData = serde_json::from_str(include_str!("knock_motion.json"))
            .expect("bundled knock_motion.json must be valid");
        KnockClip::from_data(data)
    })
}

#[derive(Deserialize)]
struct ClipData {
    duration: f32,
    frames: usize,
    hips: Vec<[f32; 3]>,
    bones: HashMap<String, Vec<[f32; 4]>>,
}

struct Clip {
    duration: f32,
    frames: usize,
    hips: Vec<Vec3>,
    bones: HashMap<String, Vec<Quat>>,
}

impl Clip {
    fn from_data(d: ClipData) -> Self {
        let hips = d.hips.into_iter().map(Vec3::from_array).collect();
        let bones = d
            .bones
            .into_iter()
            .map(|(k, v)| (k, v.into_iter().map(|q| Quat::from_array(q).normalize()).collect()))
            .collect();
        Self { duration: d.duration.max(1e-3), frames: d.frames.max(1), hips, bones }
    }

    fn frame_index(&self, time: f32) -> (usize, usize, f32) {
        let phase = time.rem_euclid(self.duration) / self.duration;
        let scaled = phase * self.frames as f32;
        let i0 = (scaled.floor() as usize) % self.frames;
        let i1 = (i0 + 1) % self.frames;
        (i0, i1, scaled.fract())
    }

    fn hips_at(&self, time: f32) -> Vec3 {
        let (i0, i1, f) = self.frame_index(time);
        self.hips[i0].lerp(self.hips[i1], f)
    }

    fn rot_at(&self, bone: &str, time: f32) -> Option<Quat> {
        let track = self.bones.get(bone)?;
        let (i0, i1, f) = self.frame_index(time);
        Some(track[i0].slerp(track[i1], f).normalize())
    }
}

fn idle_clip() -> &'static Clip {
    static IDLE: OnceLock<Clip> = OnceLock::new();
    IDLE.get_or_init(|| {
        let pack: Pack = serde_json::from_str(include_str!("intro_motion.json"))
            .expect("bundled intro_motion.json must be valid");
        Clip::from_data(pack.idle)
    })
}

fn smoother(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * u * (u * (u * 6. - 15.) + 10.)
}

/// Sanitizes a T-pose shin delta `clip_ll` relative to its parent thigh delta `clip_ul`:
/// prevents knee hyperextension (`genu recurvatum`, `d.z > 0` in thigh T-pose frame where `-Y`
/// is down the thigh and `-Z` is anatomical knee flexion) and caps excessive tibial twist/valgus.
fn clamp_anatomical_knee(clip_ul: Quat, clip_ll: Quat) -> Quat {
    let q_knee = (clip_ul.inverse() * clip_ll).normalize();
    let d = q_knee * Vec3::NEG_Y;
    let dx = d.x.clamp(-0.05, 0.05);
    let dz = d.z.min(-0.050);
    let dy = if d.y <= -0.10 {
        -(1.0 - dx * dx - dz * dz).max(0.01).sqrt()
    } else {
        d.y.min(-0.10)
    };
    let d_clean = Vec3::new(dx, dy, dz).try_normalize().unwrap_or(Vec3::NEG_Y);
    let swing_fix = Quat::from_rotation_arc(d, d_clean);
    let q_swung = (swing_fix * q_knee).normalize();
    let pure_swing = Quat::from_rotation_arc(Vec3::NEG_Y, d_clean);
    let mut twist_q = (pure_swing.inverse() * q_swung).normalize();
    if twist_q.w < 0.0 {
        twist_q = -twist_q;
    }
    let twist_angle = (2.0 * twist_q.y.atan2(twist_q.w)).clamp(-0.24, 0.24);
    let q_clean = (pure_swing * Quat::from_rotation_y(twist_angle)).normalize();
    (clip_ul * q_clean).normalize()
}

/// Prevents downward clavicle depression from compounding onto avatars whose bind-pose clavicles
/// are already horizontal or sloped downward (e.g. Rigify / VRM A-pose), and scales angular
/// excursion on long clavicles so shoulder sockets never sink into the ribcage.
fn clamp_clavicle_clip(
    rig: &Rig,
    neutral: &[Mat4],
    side_sign: f32,
    chest_q: Quat,
    clav_q: Quat,
) -> Quat {
    let (sh_name, ua_name) = if side_sign > 0.0 {
        ("leftShoulder", "leftUpperArm")
    } else {
        ("rightShoulder", "rightUpperArm")
    };
    let (Some(&sh_i), Some(&ua_i)) = (rig.bones.get(sh_name), rig.bones.get(ua_name)) else {
        return clav_q;
    };
    let cvec = neutral[ua_i].w_axis.truncate() - neutral[sh_i].w_axis.truncate();
    let clen = cvec.length();
    if clen < 1e-4 {
        return clav_q;
    }
    let celev = (cvec.y / clen).clamp(-1.0, 1.0).asin();
    let mut rel = (chest_q.inverse() * clav_q).normalize();
    if rel.w < 0.0 {
        rel = -rel;
    }
    let (axis, angle) = rel.to_axis_angle();
    let mut rv = if angle.is_finite() { axis * angle } else { Vec3::ZERO };
    let len_scale = (0.085 / clen.max(0.04)).min(1.0);
    let mut elev_rot = side_sign * rv.z;
    if celev <= 1.0_f32.to_radians() {
        elev_rot = if elev_rot < 0.0 {
            (elev_rot * 0.15).max(-1.5_f32.to_radians())
        } else {
            elev_rot * len_scale
        };
    } else {
        let min_drop = -(celev * 0.65).min(10.0_f32.to_radians());
        elev_rot = if elev_rot < 0.0 {
            (elev_rot * len_scale).max(min_drop)
        } else {
            elev_rot * len_scale
        };
    }
    rv.z = side_sign * elev_rot;
    rv.y *= len_scale;
    rv.x *= 0.35 * len_scale;
    let new_ang = rv.length();
    let clean_rel = if new_ang > 1e-6 {
        Quat::from_axis_angle(rv / new_ang, new_ang)
    } else {
        Quat::IDENTITY
    };
    (chest_q * clean_rel).normalize()
}

/// Computes per-bone world-space corrections bringing an A-pose or lowered-arm model to canonical
/// T-pose (`+X` left arm, `-X` right arm, `-Y` legs, palms down `-Y` / knuckles `+Z`).
pub(super) fn compute_to_tpose(rig: &Rig, neutral: &[Mat4]) -> HashMap<String, Quat> {
    let mut map = HashMap::new();
    let pos = |name: &str| rig.bones.get(name).map(|&i| neutral[i].w_axis.truncate());
    let thresh = 4.0_f32.to_radians();
    for (side, sign) in [("left", 1.0_f32), ("right", -1.0_f32)] {
        let target = Vec3::X * sign;
        let mut cur_ua = Quat::IDENTITY;
        let ua = format!("{side}UpperArm");
        let la = format!("{side}LowerArm");
        let ha = format!("{side}Hand");
        let idx_p = format!("{side}IndexProximal");
        let lit_p = format!("{side}LittleProximal");
        if let (Some(p_ua), Some(p_la)) = (pos(&ua), pos(&la)) {
            if let Some(dir) = (p_la - p_ua).try_normalize() {
                let arc = Quat::from_rotation_arc(dir, target);
                if arc.angle_between(Quat::IDENTITY) > thresh {
                    cur_ua = arc;
                }
            }
        }
        let mut cur_la = cur_ua;
        if let (Some(p_la), Some(p_ha)) = (pos(&la), pos(&ha)) {
            if let Some(dir) = (cur_ua * (p_ha - p_la)).try_normalize() {
                let arc = Quat::from_rotation_arc(dir, target);
                if arc.angle_between(Quat::IDENTITY) > thresh {
                    cur_la = (arc * cur_ua).normalize();
                }
            }
        }
        // Align axial limb roll around `target` (`±X`) using the hand knuckle plane (`+Z`),
        // synced with `models/openani-1/rig.py` (0.40 share on upper arm, 30° cap).
        if let (Some(p_idx), Some(p_lit)) = (pos(&idx_p), pos(&lit_p)) {
            let mut knuckle = cur_la * (p_idx - p_lit);
            knuckle.x = 0.0;
            if let Some(k_dir) = knuckle.try_normalize() {
                let mut roll_q = Quat::from_rotation_arc(k_dir, Vec3::Z);
                if roll_q.w < 0.0 {
                    roll_q = -roll_q;
                }
                let (_r_axis, r_ang) = roll_q.to_axis_angle();
                if r_ang.is_finite() && r_ang > 1.5_f32.to_radians() && r_ang <= 30.0_f32.to_radians() {
                    // Keep hand pronation alignment strictly on LowerArm/Hand so
                    // UpperArm does not receive parasitic axial twist at the shoulder.
                    cur_la = (roll_q * cur_la).normalize();
                }
            }
        }
        map.insert(ua, cur_ua);
        map.insert(la, cur_la);
        map.insert(ha, cur_la);

        let mut leg_cur = Quat::IDENTITY;
        let ul = format!("{side}UpperLeg");
        let ll = format!("{side}LowerLeg");
        let ft = format!("{side}Foot");
        if let (Some(p_ul), Some(p_ll)) = (pos(&ul), pos(&ll)) {
            if let Some(dir) = (p_ll - p_ul).try_normalize() {
                let arc = Quat::from_rotation_arc(dir, Vec3::NEG_Y);
                if arc.angle_between(Quat::IDENTITY) > thresh {
                    leg_cur = arc;
                }
            }
        }
        map.insert(ul, leg_cur);
        if let (Some(p_ll), Some(p_ft)) = (pos(&ll), pos(&ft)) {
            if let Some(dir) = (leg_cur * (p_ft - p_ll)).try_normalize() {
                let arc = Quat::from_rotation_arc(dir, Vec3::NEG_Y);
                if arc.angle_between(Quat::IDENTITY) > thresh {
                    leg_cur = (arc * leg_cur).normalize();
                }
            }
        }
        map.insert(ll, leg_cur);
        map.insert(ft, leg_cur);
    }
    map
}

impl Rig {
    pub(super) fn curtain_pose(&self, local: &mut [Trs], world: &mut Vec<Mat4>, time: f32) {
        use super::{hands, task_anim::envelope};
        let motion = super::task_anim::avatar_change_motion();
        let (dip, raise, yaw) = motion.pose(time);
        let body = self.body(world).unwrap_or_else(|| crate::ui::stance::Body::mannequin(Vec3::ZERO));
        let hip_turn = Quat::from_axis_angle(body.up, yaw * 0.4);
        let body_turn = Quat::from_axis_angle(body.up, yaw);
        if let Some(&hips) = self.bones.get("hips").filter(|_| dip > 0.) {
            let feet = ["leftFoot", "rightFoot"].map(|name| self.bones.get(name).map(|&i| world[i]));
            let parent = self.parents[hips].map_or(self.basis, |p| world[p]);
            let shift = -(Vec3::Y + body.front * 0.48) * (motion.depth * dip * body.length);
            local[hips].t += parent.inverse().transform_vector3(shift);
            hands::world_delta(self, local, world, hips, hip_turn);
            self.world_into(local, world);
            for (names, planted) in [
                ["leftUpperLeg", "leftLowerLeg", "leftFoot"],
                ["rightUpperLeg", "rightLowerLeg", "rightFoot"],
            ].into_iter().zip(feet) {
                let [Some(a), Some(b), Some(c)] = names.map(|n| self.bones.get(n).copied()) else { continue };
                let Some(planted) = planted else { continue };
                let [hip, knee, foot] = [a,b,c].map(|i| world[i].w_axis.truncate());
                let (knee, ankle) = super::super::ik::solve_leg(hip, knee, foot, planted.w_axis.truncate(), hip_turn * body.front);
                self.align_chain(local, world, [a,b,c], knee, ankle);
                let sole = hands::rotation(planted) * hands::rotation(world[c]).inverse();
                hands::world_delta(self, local, world, c, sole);
                self.world_into(local, world);
            }
        }
        if let Some(&spine) = self.bones.get("spine") {
            let lean = body.pitch(motion.torso_pitch(dip, raise));
            hands::world_delta(self, local, world, spine, body_turn * lean * hip_turn.inverse());
            self.world_into(local, world);
        }
        let [show, clear] = motion.reveal;
        let look = envelope(time, [0., 0.19, 0.38, 0.79]);
        let nod = envelope(time, [clear, clear + 0.19, clear + 0.24, clear + 0.61]);
        if let Some(&head) = self.bones.get("head") {
            let pitch = 0.27 * look - 0.19 * raise + 0.14 * nod;
            hands::world_delta(self, local, world, head, body.pitch(pitch));
            self.world_into(local, world);
        }
        let grip = envelope(time, [0.30, 0.48, show + 0.24, show + 0.41]);
        let arm_weight = envelope(time, [0.07, 0.45, clear - 0.08, clear + 0.53]);
        for (side, sign, chain) in [("left", 1., ["leftUpperArm","leftLowerArm","leftHand"]),
                                   ("right", -1., ["rightUpperArm","rightLowerArm","rightHand"])] {
            let [Some(a), Some(b), Some(c)] = chain.map(|n| self.bones.get(n).copied()) else { continue };
            for (joint, child, low, high) in [
                (a, b, Vec3::new(0.22, -0.83, 0.50), Vec3::new(0.68, 0.67, 0.30)),
                (b, c, Vec3::new(0.09, -0.55, 0.83), Vec3::new(0.16, 0.96, 0.19)),
            ] {
                let path = low.lerp(high, raise) + Vec3::Z * (0.32 * (raise * std::f32::consts::PI).sin());
                let aimed = body_turn * (body.side * (sign * path.x) + body.up * path.y + body.front * path.z).normalize();
                let current = world[child].w_axis.truncate() - world[joint].w_axis.truncate();
                if let Some(dir) = current.try_normalize() {
                    let delta = Quat::IDENTITY.slerp(Quat::from_rotation_arc(dir, aimed), arm_weight);
                    hands::world_delta(self, local, world, joint, delta);
                    self.world_into(local, world);
                }
            }
            if let Some(hand) = self.hands.iter().find(|h| h.side == side) {
                let along = body.front + body.up * (1.5 * raise - 0.65);
                hand.orient(self, local, world, along, -body.up - body.front * (1. - raise), arm_weight);
                hand.grip_edge(self, local, grip);
                self.world_into(local, world);
            }
        }
    }

    fn welcome_turn(&self, local: &mut [Trs], world: &mut Vec<Mat4>, neutral: &[Mat4], t: f32, weight: f32) {
        use super::{hands, task_anim::{envelope, welcome_motion}};
        let clip = welcome_motion();
        let load = envelope(t, clip.support) * weight;
        if load <= 0. { return; }
        let Some(&hips) = self.bones.get("hips") else { return };
        let body = self.body(world);
        let horizontal = |v: Vec3, fallback| Vec3::new(v.x, 0., v.z).try_normalize().unwrap_or(fallback);
        let front = horizontal(body.map_or(Vec3::Z, |b| b.front), Vec3::Z);
        let side = horizontal(body.map_or(Vec3::X, |b| b.side), Vec3::X);
        let pitch_axis = Vec3::Y.cross(front);
        let roll_axis = side.cross(Vec3::Y);
        let support = self.bones.get("rightToes").or_else(|| self.bones.get("rightFoot")).copied().unwrap_or(hips);
        let pivot = world[support].w_axis.truncate().lerp(neutral[support].w_axis.truncate(), load);
        let free_leg = self.bones.get("leftUpperLeg").zip(self.bones.get("leftLowerLeg")).zip(self.bones.get("leftFoot"))
            .map(|((&a, &b), &foot)| ([a, b, foot], world[foot]));

        for phrase in &clip.phrases {
            let mix = envelope(t, phrase.window) * weight;
            if mix <= 0. { continue; }
            for (bone, yaw, pitch, roll) in &phrase.joints {
                let Some(&i) = self.bones.get(bone) else { continue };
                let delta = Quat::from_rotation_y(yaw.to_radians() * mix)
                    * Quat::from_axis_angle(pitch_axis, pitch.to_radians() * mix)
                    * Quat::from_axis_angle(roll_axis, roll.to_radians() * mix);
                let base = hands::rotation(world[i]);
                local[i].r = (local[i].r * base.inverse() * delta * base).normalize();
            }
        }
        self.world_into(local, world);
        let parent = self.parents[hips].map_or(self.basis, |p| world[p]);
        let parent_inv = parent.inverse();
        local[hips].t += parent_inv.transform_vector3(pivot - world[support].w_axis.truncate());
        self.world_into(local, world);

        if let Some((chain, foot_base)) = free_leg {
            let [hip, knee, foot] = chain.map(|i| world[i].w_axis.truncate());
            let length = hip.distance(knee) + knee.distance(foot);
            let [x, y, z] = clip.foot_offset;
            let lift = envelope(t, clip.free_foot) * weight;
            let goal = foot_base.w_axis.truncate() + (side*x + Vec3::Y*y + front*z) * (length*lift);
            let (knee_goal, ankle_goal) = super::super::ik::solve_leg(hip, knee, foot, goal, front);
            let base = chain.map(|i| local[i].r);
            self.align_chain(local, world, chain, knee_goal, ankle_goal);
            let sole = hands::rotation(foot_base) * hands::rotation(world[chain[2]]).inverse();
            hands::world_delta(self, local, world, chain[2], sole);
            for (i, start) in chain.into_iter().zip(base) {
                local[i].r = start.slerp(local[i].r, load).normalize();
            }
            self.world_into(local, world);
        }
        let [start, end] = clip.spin;
        let u = ((t - start) / (end - start)).clamp(0., 1.);
        if u > 0. && u < 1. {
            let yaw = std::f32::consts::TAU * u * u * (3. - 2. * u);
            let spin = Quat::IDENTITY.slerp(Quat::from_rotation_y(yaw), weight);
            let offset = world[hips].w_axis.truncate() - pivot;
            local[hips].t += parent_inv.transform_vector3(spin * offset - offset);
            hands::world_delta(self, local, world, hips, spin);
            self.world_into(local, world);
        }
    }

    /// Layers the welcome turn over the retargeted idle pose used for the live-motion handoff.
    pub(super) fn apply_intro(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        vrm_channels: &mut HashMap<String, f32>,
        t: f32,
        weight: f32,
    ) {
        if weight <= 1e-4 {
            return;
        }
        let idle = idle_clip();

        let neutral = self.world(&self.rest);
        let root_rot = self.basis.to_scale_rotation_translation().1;
        let mut goal_w = vec![Quat::IDENTITY; self.rest.len()];
        let mut driven: HashMap<usize, &str> = HashMap::new();
        for (name, &node) in &self.bones {
            if idle.bones.contains_key(name.as_str()) {
                driven.insert(node, name.as_str());
            }
        }

        let sample_clip = |name: &str| idle.rot_at(name, t).unwrap_or(Quat::IDENTITY);

        let chest_track = if idle.bones.contains_key("upperChest") && self.bones.contains_key("upperChest") {
            "upperChest"
        } else {
            "chest"
        };
        for &node in &self.order {
            let goal_parent = self.parents[node].map_or(root_rot, |p| goal_w[p]);
            if let Some(&bname) = driven.get(&node) {
                let raw_clip_q = sample_clip(bname);
                let clip_q = match bname {
                    "leftShoulder" => clamp_clavicle_clip(&self, &neutral, 1.0, sample_clip(chest_track), raw_clip_q),
                    "rightShoulder" => clamp_clavicle_clip(&self, &neutral, -1.0, sample_clip(chest_track), raw_clip_q),
                    "leftLowerLeg" => clamp_anatomical_knee(sample_clip("leftUpperLeg"), raw_clip_q),
                    "rightLowerLeg" => clamp_anatomical_knee(sample_clip("rightUpperLeg"), raw_clip_q),
                    _ => raw_clip_q,
                };
                let to_t = self.to_tpose.get(bname).copied().unwrap_or(Quat::IDENTITY);
                let target_world = (clip_q * to_t * self.rest_rotations[node]).normalize();
                let goal_local = (goal_parent.inverse() * target_world).normalize();
                goal_w[node] = target_world;
                local[node].r = local[node].r.slerp(goal_local, weight).normalize();
            } else {
                goal_w[node] = (goal_parent * local[node].r).normalize();
            }
        }

        // Apply normalized hips sway and plant the lowest foot onto rest ground level.
        if let Some(&hips) = self.bones.get("hips") {
            let rest_hips_y = neutral[hips].w_axis.y;
            let foot_rest_y = ["leftFoot", "rightFoot"]
                .into_iter()
                .filter_map(|k| self.bones.get(k).map(|&i| neutral[i].w_axis.y))
                .reduce(f32::min);
            let leg_h = foot_rest_y
                .map(|fy| (rest_hips_y - fy).abs())
                .filter(|&h| h > 0.1)
                .unwrap_or(0.85);
            let shift = idle.hips_at(t) * (leg_h * weight);
            let parent_inv = self.parents[hips].map_or(self.basis, |p| neutral[p]).inverse();
            local[hips].t = self.rest[hips].t + parent_inv.transform_vector3(shift);

            *world = self.world(local);
            if let Some(rest_fy) = foot_rest_y {
                let posed_fy = ["leftFoot", "rightFoot"]
                    .into_iter()
                    .filter_map(|k| self.bones.get(k).map(|&i| world[i].w_axis.y))
                    .reduce(f32::min);
                if let Some(fy) = posed_fy {
                    let lift_y = (rest_fy - fy) * weight;
                    if lift_y.abs() > 1e-4 {
                        local[hips].t += parent_inv.transform_vector3(Vec3::Y * lift_y);
                        *world = self.world(local);
                    }
                }
            }
        } else {
            *world = self.world(local);
        }

        let end = duration();
        if t < end {
            self.welcome_turn(local, world, &neutral, t, weight);
        }
        let smile = 0.30 * super::task_anim::envelope(t, [0.20, 0.72, 2.08, end]) * weight;
        let blink_cycle = (t + 1.4) % 4.2;
        let blink = if blink_cycle < 0.07 {
            smoother(blink_cycle / 0.07) * weight
        } else if blink_cycle < 0.17 {
            (1. - smoother((blink_cycle - 0.07) / 0.10)) * weight
        } else {
            0.
        };
        let mut arkit = BTreeMap::<String, f32>::new();
        if blink > 0.002 {
            arkit.insert("eyeBlinkLeft".into(), blink);
            arkit.insert("eyeBlinkRight".into(), blink);
        }
        if smile > 0.002 {
            arkit.insert("mouthSmileLeft".into(), smile);
            arkit.insert("mouthSmileRight".into(), smile);
            arkit.insert("cheekSquintLeft".into(), smile * 0.45);
            arkit.insert("cheekSquintRight".into(), smile * 0.45);
        }
        if !arkit.is_empty() {
            super::accumulate_arkit_into_vrm(&arkit, vrm_channels);
        }
        if smile > 0.002 {
            let e = vrm_channels.entry("happy".into()).or_insert(0.);
            *e = e.max(smile * 0.65);
        }
    }

    /// World-space hips position during the universal humanoid knock clip (in rig space).
    pub(super) fn knock_middle(&self, t: f32) -> Vec3 {
        let rest = self.middle();
        let Some(&hips) = self.bones.get("hips") else { return rest };
        let neutral = self.world(&self.rest);
        let rest_hips_y = neutral[hips].w_axis.y;
        let foot_rest_y = ["leftFoot", "rightFoot"]
            .into_iter()
            .filter_map(|k| self.bones.get(k).map(|&i| neutral[i].w_axis.y))
            .reduce(f32::min);
        let leg_h = foot_rest_y
            .map(|fy| (rest_hips_y - fy).abs())
            .filter(|&h| h > 0.1)
            .unwrap_or(0.85);
        rest + knock_clip().hips_at(knock_sample(t)) * leg_h
    }

    fn glass_contact(&self, local: &mut [Trs], world: &mut Vec<Mat4>, neutral: &[Mat4], travel: Vec3, time: f32) {
        use super::{hands, task_anim::envelope};
        let Some(body) = self.body(neutral) else { return };
        let mut strike = 0_f32;
        let mut recoil = 0_f32;
        for (at, power) in IMPACTS.into_iter().zip(POWER) {
            let dt = time - at;
            strike = strike.max(envelope(dt, [-0.11, 0., 0.012, 0.105]));
            recoil = recoil.max(power * envelope(dt, [0., 0.062, 0.076, 0.155]));
        }
        let notice = envelope(time, [0., 0.28, 0.48, 0.91]);
        let stare = envelope(time, [3.65, 3.88, 4.12, 4.43]);
        for (name, delta) in [
            ("head", Quat::from_axis_angle(body.front, 0.13 * notice) * body.pitch(-0.085 * stare)),
            ("rightShoulder", Quat::from_axis_angle(body.up, -0.10 * recoil)),
        ] {
            if let Some(&i) = self.bones.get(name) {
                hands::world_delta(self, local, world, i, delta);
                self.world_into(local, world);
            }
        }
        let hold = envelope(time, [1.06, 1.65, 3.97, 4.46]);
        if hold <= 0. { return; }
        // A single plane in rig space, independent of the leaning chest and moving shoulders.
        let glass = body.center + travel + body.front * (0.62 * body.length);
        for (side, sign) in [("right", -1.), ("left", 1.)] {
            let [Some(a), Some(b), Some(c)] = ["UpperArm", "LowerArm", "Hand"]
                .map(|part| self.bones.get(&format!("{side}{part}")).copied()) else { continue };
            let [shoulder, elbow, wrist] = [a, b, c].map(|i| neutral[i].w_axis.truncate());
            let length = shoulder.distance(elbow) + elbow.distance(wrist);
            let outward = body.side * sign;
            let fist = side == "right";
            let rotation = hands::rotation(world[c]);
            let start = world[c].w_axis.truncate();
            let contact = if fist {
                ["rightIndexProximal", "rightMiddleProximal"].into_iter()
                    .filter_map(|key| self.bones.get(key))
                    .map(|&i| (world[i].w_axis.truncate() - start).dot(body.front))
                    .reduce(f32::max).unwrap_or(0.12 * length)
            } else { 0.03 * length };
            let pull = if fist { (0.14 * (1. - strike) + 0.105 * recoil) * length } else { 0. };
            let lateral = if fist { 0.16 } else { 0.24 };
            let height = if fist { 0.15 - 0.035 * strike } else { -0.16 };
            let target = shoulder + travel + (outward * lateral + body.up * height) * length;
            let goal = target + body.front * ((glass - target).dot(body.front) - contact - pull);
            let base = [local[a].r, local[b].r];
            self.solve_end_pole(local, world, [a,b,c], goal, outward * 0.56 - body.up, 1.);
            for (i, from) in [a,b].into_iter().zip(base) {
                local[i].r = from.slerp(local[i].r, hold);
            }
            self.world_into(local, world);
            if fist {
                hands::world_delta(self, local, world, c, rotation * hands::rotation(world[c]).inverse());
            } else if let Some(hand) = self.hands.iter().find(|h| h.side == side) {
                hand.relax_fingers(self, local, hold);
                hand.orient(self, local, world, body.up + outward * 0.15, body.front, hold);
            }
            self.world_into(local, world);
        }
    }

    /// Applies the universal humanoid screen-knock clip (retargeted from `UAL1.glb` via T-pose deltas)
    /// for models without a custom `clips/knock.json`.
    pub(super) fn apply_knock(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        vrm_channels: &mut HashMap<String, f32>,
        t: f32,
    ) {
        let time = t;
        let t = knock_sample(time);
        let clip = knock_clip();
        let neutral = self.world(&self.rest);
        let root_rot = self.basis.to_scale_rotation_translation().1;
        let mut w_rot = vec![Quat::IDENTITY; self.rest.len()];
        let vrm1_thumb = ["leftThumbMetacarpal", "rightThumbMetacarpal"]
            .iter()
            .any(|name| self.bones.contains_key(*name));
        let mut driven: HashMap<usize, (&str, &str)> = HashMap::new();
        for (name, &node) in &self.bones {
            let track_name = if vrm1_thumb {
                match name.as_str() {
                    "leftThumbMetacarpal" => "leftThumbProximal",
                    "leftThumbProximal" => "leftThumbIntermediate",
                    "rightThumbMetacarpal" => "rightThumbProximal",
                    "rightThumbProximal" => "rightThumbIntermediate",
                    other => other,
                }
            } else {
                name.as_str()
            };
            if clip.bones.contains_key(track_name) {
                let tpose_key = if name.starts_with("right")
                    && (name.contains("Thumb")
                        || name.contains("Index")
                        || name.contains("Middle")
                        || name.contains("Ring")
                        || name.contains("Little"))
                {
                    "rightHand"
                } else if name.starts_with("left")
                    && (name.contains("Thumb")
                        || name.contains("Index")
                        || name.contains("Middle")
                        || name.contains("Ring")
                        || name.contains("Little"))
                {
                    "leftHand"
                } else {
                    name.as_str()
                };
                driven.insert(node, (track_name, tpose_key));
            }
        }

        let chest_track = if clip.bones.contains_key("upperChest") && self.bones.contains_key("upperChest") {
            "upperChest"
        } else {
            "chest"
        };
        for &node in &self.order {
            let parent_rot = self.parents[node].map_or(root_rot, |p| w_rot[p]);
            if let Some(&(track_name, tpose_key)) = driven.get(&node) {
                // Skip the source's middle pair of taps while she waits for a response.
                let sample = if track_name.starts_with("right") && !track_name.contains("Leg")
                    && !matches!(track_name, "rightFoot" | "rightToes" | "rightShoulder")
                    && (2.4..3.1).contains(&t) { 2.4 } else { t };
                let raw_clip_q = clip.rot_at(track_name, sample).unwrap_or(Quat::IDENTITY);
                let clip_q = match track_name {
                    "leftShoulder" => clamp_clavicle_clip(
                        &self,
                        &neutral,
                        1.0,
                        clip.rot_at(chest_track, t).unwrap_or(Quat::IDENTITY),
                        raw_clip_q,
                    ),
                    "rightShoulder" => clamp_clavicle_clip(
                        &self,
                        &neutral,
                        -1.0,
                        clip.rot_at(chest_track, t).unwrap_or(Quat::IDENTITY),
                        raw_clip_q,
                    ),
                    "leftLowerLeg" => clamp_anatomical_knee(
                        clip.rot_at("leftUpperLeg", t).unwrap_or(Quat::IDENTITY),
                        raw_clip_q,
                    ),
                    "rightLowerLeg" => clamp_anatomical_knee(
                        clip.rot_at("rightUpperLeg", t).unwrap_or(Quat::IDENTITY),
                        raw_clip_q,
                    ),
                    _ => raw_clip_q,
                };
                let to_t = self.to_tpose.get(tpose_key).copied().unwrap_or(Quat::IDENTITY);
                let target_world = (clip_q * to_t * self.rest_rotations[node]).normalize();
                local[node].r = (parent_rot.inverse() * target_world).normalize();
                w_rot[node] = (parent_rot * local[node].r).normalize();
            } else {
                w_rot[node] = (parent_rot * local[node].r).normalize();
            }
        }

        if let Some(&hips) = self.bones.get("hips") {
            let rest_hips_y = neutral[hips].w_axis.y;
            let foot_rest_y = ["leftFoot", "rightFoot"]
                .into_iter()
                .filter_map(|k| self.bones.get(k).map(|&i| neutral[i].w_axis.y))
                .reduce(f32::min);
            let leg_h = foot_rest_y
                .map(|fy| (rest_hips_y - fy).abs())
                .filter(|&h| h > 0.1)
                .unwrap_or(0.85);
            let shift = clip.hips_at(t) * leg_h;
            let parent_inv = self.parents[hips].map_or(self.basis, |p| neutral[p]).inverse();
            local[hips].t = self.rest[hips].t + parent_inv.transform_vector3(shift);

            *world = self.world(local);
            if let Some(rest_fy) = foot_rest_y {
                let posed_fy = ["leftFoot", "rightFoot"]
                    .into_iter()
                    .filter_map(|k| self.bones.get(k).map(|&i| world[i].w_axis.y))
                    .reduce(f32::min);
                if let Some(fy) = posed_fy {
                    let lift_y = rest_fy - fy;
                    if lift_y.abs() > 1e-4 {
                        local[hips].t += parent_inv.transform_vector3(Vec3::Y * lift_y);
                        *world = self.world(local);
                    }
                }
            }
            let travel = clip.hips_at(knock_sample(IMPACTS[0])) * leg_h;
            self.glass_contact(local, world, &neutral, travel, time);
        } else {
            *world = self.world(local);
        }

        let mut arkit = BTreeMap::<String, f32>::new();
        let annoyed = super::task_anim::ease(time, 2.54, 3.03);
        for name in clip.shapes.keys() {
            let val = clip.shape_at(name, t) * (0.18 + 0.82 * annoyed);
            if val > 0.002 {
                arkit.insert(name.clone(), val);
            }
        }
        let wait = super::task_anim::envelope(time, [2.03, 2.34, 2.62, 2.94]);
        if wait > 0. {
            for side in ["Left", "Right"] {
                arkit.insert(format!("eyeSquint{side}"), 0.31 * wait);
            }
            arkit.insert("browInnerUp".into(), 0.38 * wait);
            arkit.insert("jawOpen".into(), 0.10 * wait);
        }
        if !arkit.is_empty() {
            super::accumulate_arkit_into_vrm(&arkit, vrm_channels);
            let brow = arkit
                .get("browDownLeft")
                .copied()
                .unwrap_or(0.)
                .max(arkit.get("browDownRight").copied().unwrap_or(0.));
            if brow > 0.01 {
                let e = vrm_channels.entry("angry".into()).or_insert(0.);
                *e = e.max(brow * 0.85);
            }
        }
    }
}
