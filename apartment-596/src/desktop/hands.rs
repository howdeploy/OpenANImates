use super::{KettleGrip, Rig, Trs};
use crate::{Activity, Companion, Effect};
use glam::{Mat3, Mat4, Quat, Vec3};
use serde_json::{json, Value};

pub(super) fn rotation(m: Mat4) -> Quat {
    let mut x = m.x_axis.truncate();
    let mut y = m.y_axis.truncate();
    let mut z = m.z_axis.truncate();
    let lx = x.length();
    let ly = y.length();
    let lz = z.length();
    if lx < 1e-6 || ly < 1e-6 || lz < 1e-6 {
        return Quat::IDENTITY;
    }
    x /= lx;
    y /= ly;
    z /= lz;
    // Handle reflected/mirrored transforms (negative determinant) without panicking.
    if x.cross(y).dot(z) < 0. {
        z = -z;
    }
    let q = Quat::from_mat3(&Mat3::from_cols(x, y, z));
    if q.is_finite() && q.length_squared() > 1e-6 {
        q.normalize()
    } else {
        Quat::IDENTITY
    }
}
fn basis(along: Vec3, palm: Vec3) -> Option<Quat> {
    let x = along.normalize_or_zero();
    let z = x.cross(palm).normalize_or_zero();
    (x.length_squared() > 0.9 && z.length_squared() > 0.9)
        .then(|| Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).normalize())
}
pub(super) fn world_delta(rig: &Rig, local: &mut [Trs], world: &[Mat4], i: usize, delta: Quat) {
    let parent = rotation(rig.parents[i].map_or(rig.basis, |p| world[p]));
    local[i].r = (parent.inverse() * delta * parent * local[i].r).normalize();
}
pub(super) fn limit(mut q: Quat, max: f32) -> Quat {
    if q.w < 0. {
        q = -q;
    }
    let (axis, a) = q.to_axis_angle();
    Quat::from_axis_angle(axis, a.min(max))
}
#[derive(Clone, Copy, PartialEq)]
enum Gesture {
    Knock,
    Spray,
    Hem,
    Cheek,
    Balance,
}
struct Digit {
    name: &'static str,
    joints: [usize; 3],
    axis: [Vec3; 3],
    tip: Vec3,
    mesh_tip: Option<(usize, usize)>,
    terminal: bool,
}

impl KettleGrip {
    // The index finger sits above the little finger on the vertical bar.
    // Angle the spout across the body so most of the tilt is forearm roll.
    fn axes(self) -> (Vec3,Vec3) {
        let up=self.rotation*Vec3::Y;
        let palm=up.cross(Vec3::new(-0.15,0.,1.)).normalize_or_zero();
        (palm.cross(up),palm)
    }

    fn offset(self, hand:Option<&Hand>, scale:f32) -> Vec3 {
        let length=hand.map_or(0.083,|h| h.length/scale).clamp(0.042,0.135);
        let (along,palm)=self.axes();
        along*(length*0.89)+palm*(self.radius+length*0.126)
    }
}

impl Rig {
    // Target is in the seated pelvis frame. Lean from the spine for the far
    // ranks and solve the final centimetres from the posed pinch, not the wrist.
    pub(super) fn move_chess_piece(&self,local:&mut [Trs],world:&mut Vec<Mat4>,
                                  point:Vec3,weight:f32,pinch:f32) {
        let [Some(a),Some(b),Some(c)]=["rightUpperArm","rightLowerArm","rightHand"]
            .map(|name| self.bones.get(name).copied()) else { return };
        let target=self.middle()+point;
        let grip=self.hands.iter().find(|h| h.side=="right");
        let span=world[a].w_axis.distance(world[b].w_axis)+world[b].w_axis.distance(world[c].w_axis);
        let length=grip.map_or(0.081,|h| h.length/self.scale).clamp(0.05,0.115);
        let bow=((point.z-span-length+0.088)*2.1).clamp(0.12,0.88)*weight;
        let yaw=(0.24+point.x*1.14).clamp(0.045,0.47)*weight;
        for (name,tilt,twist) in [("spine",0.67,0.53),("chest",0.33,0.47),("neck",-0.65,-0.76)] {
            if let Some(&j)=self.bones.get(name) {
                world_delta(self,local,world,j,Quat::from_rotation_y(twist*yaw)*Quat::from_rotation_x(tilt*bow));
                self.world_into(local,world);
            }
        }
        let pole=Vec3::new(-0.74,-0.52,-0.31);
        let along=Vec3::new(0.19,-0.69,0.71).normalize();
        let offset=(along*1.11-Vec3::Y*0.47)*length;
        let goal=world[c].w_axis.truncate().lerp(target-offset,weight);
        self.solve_end_pole(local,world,[a,b,c],goal,pole,weight);
        if let Some(h)=grip {
            h.orient(self,local,world,along,Vec3::new(0.5,-0.69,-0.43),weight);
            h.pinch(local,weight*(0.48+0.49*pinch));
            self.world_into(local,world);
            if let (Some(index),Some(thumb))=(h.index_tip(world),h.digits.iter().find(|d| d.name=="Thumb")) {
                let pad=thumb.joints[2];
                let contact=index.lerp(world[pad].transform_point3(thumb.tip),0.5);
                let error=(target-contact).clamp_length_max(0.081)*weight;
                let goal=world[c].w_axis.truncate()+error;
                self.solve_end_pole(local,world,[a,b,c],goal,pole,weight);
            }
        }
    }

    pub(super) fn selfie_arm(&self,local:&mut [Trs],world:&mut Vec<Mat4>,camera:Quat,weight:f32) {
        let [Some(a),Some(b),Some(c)]=["rightUpperArm","rightLowerArm","rightHand"]
            .map(|name|self.bones.get(name).copied()) else {return};
        let [shoulder,elbow,wrist]=[a,b,c].map(|i|world[i].w_axis.truncate());
        let span=shoulder.distance(elbow)+elbow.distance(wrist);
        if span<0.001 || weight<=0. {return;}
        // The portrait is orthographic. Let the forearm exit below the lens
        // instead of projecting the phone grip over the face.
        let aim=camera*Vec3::new(-0.15,-0.36,0.92).normalize();
        let pole=camera*Vec3::new(-0.52,-0.85,-0.18);
        let target=wrist.lerp(shoulder+aim*(0.958*span),weight);
        self.solve_end_pole(local,world,[a,b,c],target,pole,weight);
        if let Some(hand)=self.hands.iter().find(|h|h.side=="right") {
            hand.orient(self,local,world,camera*Vec3::new(0.,0.46,0.89),camera*Vec3::X,weight);
            hand.grip_edge(self,local,weight);
            self.world_into(local,world);
        }
    }

    pub(super) fn reach_fixture(&self,local:&mut [Trs],world:&mut Vec<Mat4>,
        point:Vec3,weight:f32,press:bool) {
        let [Some(a),Some(b),Some(c)]=["rightUpperArm","rightLowerArm","rightHand"]
            .map(|name| self.bones.get(name).copied()) else { return };
        let hand=self.hands.iter().find(|h| h.side=="right");
        let mut origin=self.middle();
        origin.y=self.ground_y;
        let target=origin+point;
        let arm_span=world[a].w_axis.distance(world[b].w_axis)+world[b].w_axis.distance(world[c].w_axis);
        let length=hand.map_or(0.081,|h| h.length/self.scale);
        let low=(world[a].w_axis.y-target.y).clamp(0.,0.6);
        let extra=(world[a].w_axis.truncate().distance(target)-arm_span-length).clamp(0.,0.24);
        if let Some(&spine)=self.bones.get("spine") {
            let aim=(point.x.atan2(point.z)+0.21).clamp(-0.49,0.65);
            let bow=(0.045+low*0.35+extra*1.52)*weight;
            world_delta(self,local,world,spine,Quat::from_rotation_y(aim*weight)*Quat::from_rotation_x(bow));
            self.world_into(local,world);
            if let Some(&neck)=self.bones.get("neck") {
                world_delta(self,local,world,neck,Quat::from_rotation_x(-0.74*bow));
                self.world_into(local,world);
            }
        }
        let along=(target-world[a].w_axis.truncate()).normalize_or_zero();
        let palm=if low>0.25 { -Vec3::Y } else { Vec3::X };
        let offset=if press { along*(length*1.86) } else { along*length+palm*0.018 };
        let goal=world[c].w_axis.truncate().lerp(target-offset,weight);
        let pole=Vec3::new(-0.52,-0.83,-0.26);
        self.solve_end_pole(local,world,[a,b,c],goal,pole,0.91*weight);
        if let Some(hand)=hand {
            hand.orient(self,local,world,along,palm,weight);
            if press { hand.point(self,local,weight,0.,0.); }
            else { hand.grip_edge(self,local,weight*0.72); }
            self.world_into(local,world);
            if press && weight>0.94 {
                if let Some(tip)=hand.index_tip(world) {
                    let error=(target-tip).clamp_length_max(0.045)*((weight-0.94)/0.06);
                    let final_goal=world[c].w_axis.truncate()+error;
                    self.solve_end_pole(local,world,[a,b,c],final_goal,pole,0.91);
                }
            }
        }
    }

    pub(super) fn hold_kettle(&self,local:&mut [Trs],world:&mut Vec<Mat4>,grip:KettleGrip) {
        let [Some(a),Some(b),Some(c)]=["rightUpperArm","rightLowerArm","rightHand"]
            .map(|name| self.bones.get(name).copied()) else { return };
        let hand=self.hands.iter().find(|h| h.side=="right");
        let weight=grip.weight;
        let mut origin=self.middle();
        origin.y=self.ground_y;
        let offset=grip.offset(hand,self.scale);
        let mut target=origin+grip.centre-offset;
        let reach=grip.reach*weight;
        let low=(world[a].w_axis.y-target.y).clamp(0.,0.62);
        let span=world[a].w_axis.distance(world[b].w_axis)+world[b].w_axis.distance(world[c].w_axis);
        let extra=(world[a].w_axis.truncate().distance(target)-span*0.87).clamp(0.,0.17);
        // Move the shoulder over the working arm. Keep both feet planted.
        if let Some(&spine)=self.bones.get("spine") {
            let lean=reach*(0.046+low*0.22+extra*1.52);
            world_delta(self,local,world,spine,Quat::from_rotation_x(lean)
                *Quat::from_rotation_y(0.115*reach)*Quat::from_rotation_z(0.041*weight*grip.load));
            self.world_into(local,world);
            if let Some(&neck)=self.bones.get("neck") {
                world_delta(self,local,world,neck,Quat::from_rotation_x(-0.68*lean));
                self.world_into(local,world);
            }
        }
        if let Some(&shoulder)=self.bones.get("rightShoulder") {
            world_delta(self,local,world,shoulder,Quat::from_rotation_y(0.18*reach)
                *Quat::from_rotation_z(0.061*weight*grip.load-0.09*reach));
            self.world_into(local,world);
        }
        // A short arm can lower the spout on a high cabinet, a tall rig can
        // pour from higher above a low table. Keep the elbow slightly bent.
        let shoulder=world[a].w_axis.truncate();
        let delta=target-shoulder;
        let vertical=((span*0.94).powi(2)-delta.x*delta.x-delta.z*delta.z).max(0.).sqrt();
        target.y+=reach*(delta.y.clamp(-vertical,vertical)-delta.y)
            .clamp(0.093-grip.clearance,0.35-grip.clearance);
        let goal=world[c].w_axis.truncate().lerp(target,weight);
        let pole=Vec3::new(-0.57,-0.83-0.20*grip.load,-0.35);
        self.solve_end_pole(local,world,[a,b,c],goal,pole,0.93*weight);
        if let Some(hand)=hand {
            let (along,palm)=grip.axes();
            hand.orient(self,local,world,along,palm,weight);
            // Correct residual spout error from the wrist's rotation limit
            // with the arm, while preserving the joint-limited wrist frame.
            if reach>0.8 {
                if let Some((point,orientation))=self.kettle_contact(world,grip) {
                    let actual=self.unscaled(point)+orientation*grip.spout_from_grip;
                    let desired=target+offset+grip.rotation*grip.spout_from_grip;
                    let error=(desired-actual).clamp_length_max(0.082)*((reach-0.8)*5.);
                    if error.length_squared()>0.000004 {
                        let before=rotation(world[c]);
                        let end=world[c].w_axis.truncate()+error;
                        self.solve_end_pole(local,world,[a,b,c],end,pole,0.93);
                        let adjust=limit(before*rotation(world[c]).inverse(),0.20);
                        world_delta(self,local,world,c,adjust);
                        self.world_into(local,world);
                    }
                }
            }
            hand.wrap_handle(self,local,world,grip);
        }
    }

    pub(super) fn kettle_contact(&self, world:&[Mat4], grip:KettleGrip) -> Option<(Vec3,Quat)> {
        let wrist=world[*self.bones.get("rightHand")?];
        let hand=self.hands.iter().find(|h| h.side=="right");
        let mut delta=Quat::IDENTITY;
        if let Some(h)=hand {
            let q=rotation(wrist);
            let (along,palm)=grip.axes();
            delta=basis(q*h.along,q*h.palm)?*basis(along,palm)?.inverse();
        }
        let centre=wrist.w_axis.truncate()+delta*grip.offset(hand,self.scale);
        Some((self.scaled(centre),(delta*grip.rotation).normalize()))
    }
}

pub(super) struct Hand {
    pinch_pose: Vec<[Quat; 3]>,
    pub side: &'static str,
    sign: f32,
    wrist: usize,
    lower: Option<usize>,
    along: Vec3,
    palm: Vec3,
    pub length: f32,
    digits: Vec<Digit>,
    radius: f32,
}
impl Hand {
    fn wrap_handle(&self,rig:&Rig,local:&mut [Trs],world:&mut Vec<Mat4>,grip:KettleGrip) {
        let Some((point,orientation))=rig.kettle_contact(world,grip) else { return };
        let centre=rig.unscaled(point);
        let up=orientation*Vec3::Y*0.053;
        let thickness=(self.radius*1.48).clamp(0.003,0.009);
        // Calculate each joint against the preceding posed phalanx. Stop
        // curling on contact, including the opposing thumb on short rigs.
        for k in 0..3 {
            for d in &self.digits {
                let i=d.joints[k];
                let parent=rotation(rig.parents[i].map_or(rig.basis,|p| world[p]));
                let q=rotation(world[i]);
                let rest=parent*rig.rest[i].r;
                let points=Self::points(d,world);
                let a=points[k];
                let segment=rest*q.inverse()*(points[k+1]-a);
                let axis=rest*d.axis[k];
                let thumb=d.name=="Thumb";
                let max_angle=match d.name {
                    "Thumb"=>[0.52,0.83,0.51],
                    "Index"=>[1.16,1.51,0.89],
                    "Middle"=>[1.23,1.65,0.97],
                    _=>[1.31,1.70,0.98],
                }[k];
                let min_gap=grip.radius+thickness*if thumb { 1.17 } else { 1. };
                let gap=|angle| {
                    let end=a+Quat::from_axis_angle(axis,angle)*segment;
                    segment_distance(a.lerp(end,0.12),end,centre-up,centre+up)
                };
                let mut angle=0.;
                let mut distance=gap(angle);
                for step in 1..=12 {
                    let next=max_angle*step as f32/12.;
                    let next_distance=gap(next);
                    if next_distance<min_gap && next_distance<distance { break; }
                    distance=next_distance;
                    angle=next;
                }
                let closed=rig.rest[i].r*Quat::from_axis_angle(d.axis[k],angle);
                let t=(grip.weight*if thumb { 1. } else { 1.16 }).min(1.);
                local[i].r=local[i].r.slerp(closed,t).normalize();
            }
            rig.world_into(local,world);
        }
    }

    // Let the little and ring fingers close first, with the index still
    // relaxed. Blend against the bind rotations so curl never accumulates.
    pub(super) fn soft_grip(&self, rig: &Rig, local: &mut [Trs], weight: f32, curl: f32) {
        for digit in &self.digits {
            let (lead, angles) = match digit.name {
                "Thumb" => (0.77, [0.15, 0.30, 0.18]),
                "Index" => (0.74, [0.28, 0.45, 0.24]),
                "Middle" => (0.95, [0.39, 0.61, 0.29]),
                "Ring" => (1.10, [0.46, 0.74, 0.36]),
                _ => (1.22, [0.52, 0.83, 0.42]),
            };
            for ((&i, &axis), angle) in digit.joints.iter().zip(&digit.axis).zip(angles) {
                let target = rig.rest[i].r * Quat::from_axis_angle(axis, angle * curl);
                local[i].r = local[i].r.slerp(target, (weight * lead).min(1.)).normalize();
            }
        }
    }

    pub(super) fn grip_edge(&self, rig: &Rig, local: &mut [Trs], weight: f32) {
        for digit in &self.digits {
            let angles = if digit.name == "Thumb" { [0.29, 0.44, 0.26] } else { [0.70, 1.05, 0.48] };
            for ((&i, &axis), angle) in digit.joints.iter().zip(&digit.axis).zip(angles) {
                let closed = rig.rest[i].r * Quat::from_axis_angle(axis, angle);
                local[i].r = local[i].r.slerp(closed, weight);
            }
        }
    }

    pub(super) fn point(&self, rig: &Rig, local: &mut [Trs], weight: f32, tap: f32, press: f32) {
        for digit in &self.digits {
            let angles = match digit.name {
                "Index" => [0.20 * (1. - tap), 0.25 * (1. - tap) + 0.09 * press, 0.05 * press],
                "Thumb" => [0.16, 0.24, 0.12],
                "Middle" => [0.53, 0.81, 0.39],
                "Ring" => [0.63, 0.92, 0.46],
                _ => [0.70, 0.97, 0.51],
            };
            for ((&i, &axis), angle) in digit.joints.iter().zip(&digit.axis).zip(angles) {
                let target = rig.rest[i].r * Quat::from_axis_angle(axis, angle);
                local[i].r = local[i].r.slerp(target, weight);
            }
        }
    }

    pub(super) fn orient(&self, rig: &Rig, local: &mut [Trs], world: &mut Vec<Mat4>, along: Vec3, palm: Vec3, amount: f32) -> bool {
        let current = rotation(world[self.wrist]);
        let (Some(frame), Some(desired_basis)) = (
            basis(current * self.along, current * self.palm),
            basis(along, palm),
        ) else {
            return false;
        };
        let desired = desired_basis * frame.inverse() * current;
        let target = current.slerp(desired, amount);
        // Distribute pronation around the forearm axis. This leaves the solved wrist position fixed.
        if let Some(lower) = self.lower {
            let axis = (world[self.wrist].w_axis - world[lower].w_axis)
                .truncate()
                .normalize_or_zero();
            let mut q = target * current.inverse();
            if q.w < 0. {
                q = -q;
            }
            if axis.length_squared() > 0.9 {
                let twist = 2. * q.xyz().dot(axis).atan2(q.w);
                world_delta(
                    rig,
                    local,
                    world,
                    lower,
                    Quat::from_axis_angle(axis, (twist * 0.63).clamp(-1.05, 1.05)),
                );
                rig.world_into(local, world);
            }
        }
        world_delta(
            rig,
            local,
            world,
            self.wrist,
            limit(target * rotation(world[self.wrist]).inverse(), 1.75),
        );
        rig.world_into(local, world);
        true
    }

    pub(super) fn bind(rig: &Rig, world: &[Mat4], side: &'static str, sign: f32) -> Option<Self> {
        let bone = |part: &str| rig.bones.get(&format!("{side}{part}")).copied();
        let wrist = bone("Hand")?;
        let pos = |i: usize| world[i].w_axis.truncate();
        let index = pos(bone("IndexProximal")?);
        let little = pos(bone("LittleProximal").or_else(|| bone("RingProximal"))?);
        let center = bone("MiddleProximal")
            .map(pos)
            .unwrap_or((index + little) * 0.5);
        let along = (center - pos(wrist)).normalize_or_zero();
        let across = (index - little).normalize_or_zero();
        let palm = (sign * along.cross(across)).normalize_or_zero();
        basis(along, palm)?;
        let wrist_inv = rotation(world[wrist]).inverse();
        let mut digits = vec![];
        for name in ["Thumb", "Index", "Middle", "Ring", "Little"] {
            let suffix = if name == "Thumb" && bone("ThumbMetacarpal").is_some() {
                ["Metacarpal", "Proximal", "Distal"]
            } else {
                ["Proximal", "Intermediate", "Distal"]
            };
            let [Some(a), Some(b), Some(c)] = suffix.map(|s| bone(&format!("{name}{s}"))) else {
                continue;
            };
            let last = pos(c) - pos(b);
            if last.length_squared() < 1e-12 {
                continue;
            }
            let child = rig
                .parents
                .iter()
                .enumerate()
                .filter(|(_, p)| **p == Some(c))
                .map(|(i, _)| pos(i) - pos(c))
                .filter(|d| {
                    d.length() > 0.1 * last.length()
                        && d.length() < 2. * last.length()
                        && d.normalize().dot(last.normalize()) > 0.6
                })
                .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            let tip = pos(c) + child.unwrap_or(last * 0.75);
            let fold = if name == "Thumb" {
                (palm * 0.6 - across * 0.8).normalize()
            } else {
                palm
            };
            let axes = [(a, pos(b)), (b, pos(c)), (c, tip)].map(|(j, end)| {
                rotation(world[j]).inverse() * (end - pos(j)).cross(fold).normalize_or_zero()
            });
            if axes.iter().any(|axis| axis.length_squared() < 0.8) {
                continue;
            }
            digits.push(Digit {
                name,
                joints: [a, b, c],
                axis: axes,
                tip: world[c].inverse().transform_point3(tip),
                mesh_tip: None,
                terminal: child.is_some(),
            });
        }
        // Recover the tip of the authored surface when the terminal phalanx carries skin weights.
        let distal: std::collections::HashMap<_, _> = digits
            .iter()
            .enumerate()
            .map(|(f, d)| (d.joints[2], f))
            .collect();
        let mut best = vec![-1.; digits.len()];
        for (pi, part) in rig.parts.iter().enumerate() {
            let Some(skin) = part.skin.map(|s| &rig.skins[s]) else {
                continue;
            };
            for &vi in &part.indices {
                let i = vi as usize;
                let Some((slot, _)) = part.joint_weights(i)
                    .find(|&(slot, w)| w >= 0.55 && distal.contains_key(&skin.joints[slot as usize]))
                else {
                    continue;
                };
                let f = distal[&skin.joints[slot as usize]];
                let digit = &mut digits[f];
                let p = part.joint_weights(i)
                    .map(|(slot, weight)| {
                        let b = slot as usize;
                        (world[skin.joints[b]] * skin.inverse[b])
                            .transform_point3(part.positions[i])
                            * weight
                    })
                    .sum::<Vec3>();
                let end = pos(digit.joints[2]);
                let axis = end - pos(digit.joints[1]);
                let len = axis.length();
                let d = (p - end).dot(axis / len);
                if d > 0.
                    && d > best[f]
                    && d <= 2.5 * len
                    && (p - end - axis / len * d).length() < len
                {
                    best[f] = d;
                    digit.mesh_tip = Some((pi, i));
                    digit.tip = world[digit.joints[2]].inverse().transform_point3(p);
                }
            }
        }
        let mut hand = Self {
            pinch_pose: vec![],
            side,
            sign,
            wrist,
            lower: bone("LowerArm"),
            along: wrist_inv * along,
            palm: wrist_inv * palm,
            length: center.distance(pos(wrist)) * rig.scale,
            digits,
            radius: index.distance(little) * 0.065,
        };
        let mut state = Companion::default();
        state.lift(crate::Zone::Center).ok()?;
        state.advance(600);
        let mut local = rig.rest.clone();
        let mut bind_world = world.to_vec();
        hand.apply(
            rig,
            &mut local,
            &mut bind_world,
            &state,
            0.,
            &rig.weights,
            false,
            &mut None,
        );
        hand.pinch_pose = hand
            .digits
            .iter()
            .map(|d| d.joints.map(|i| local[i].r))
            .collect();
        Some(hand)
    }
    fn gesture(&self, s: &Companion, balance: f32, room: bool) -> Option<(Gesture, f32)> {
        let this_hand = if self.side == "left" {
            crate::Target::LeftHand
        } else {
            crate::Target::RightHand
        };
        if s.contact.as_ref().is_some_and(|c| c.target == this_hand) {
            return None;
        }
        if !room && s.pet_joy() > 0.
            && !matches!(s.activity(), Activity::Lift(_))
            && !matches!(s.effect(), Some((Effect::Spray, _)))
        {
            return Some((Gesture::Cheek, s.pet_joy()));
        }
        if let Activity::Lift(zone) = s.activity() {
            return super::wardrobe::lift_uses_hand(zone, self.sign)
                .then_some((Gesture::Hem, s.lift_phase().0));
        }
        if self.side == "left" {
            if let Some((e, p)) = s.effect() {
                let amt = (p * 5.).min(1.).min((1. - p) * 5.);
                match e {
                    Effect::Knock => return Some((Gesture::Knock, amt)),
                    Effect::Spray => return Some((Gesture::Spray, amt)),
                    _ => {}
                }
            }
        }
        (balance.abs() > 1e-5).then_some((Gesture::Balance, (balance.abs() * 6.).min(1.)))
    }
    pub(super) fn apply(
        &self,
        rig: &Rig,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        state: &Companion,
        balance: f32,
        weights: &[Vec<f32>],
        align_hem: bool,
        selected_edge: &mut Option<Vec3>,
    ) {
        let Some((g, amount)) = self.gesture(state, balance, rig.room_pose.is_some()) else {
            return;
        };
        if amount <= 0. {
            return;
        }
        let (along, palm) = match g {
            Gesture::Knock => (Vec3::new(-self.sign * 0.20, 0.18, 1.), -Vec3::Y),
            Gesture::Spray => (Vec3::new(-self.sign * 0.18, 0., -1.), -self.sign * Vec3::X),
            Gesture::Hem => (Vec3::new(-self.sign * 0.16, -1., 0.), -Vec3::Z),
            Gesture::Cheek => (
                Vec3::new(-self.sign * 0.24, 1., -0.06),
                Vec3::new(-self.sign * 0.35, -0.05, -1.),
            ),
            Gesture::Balance => (Vec3::new(self.sign, -0.22, 0.15), -Vec3::Y),
        };
        if !self.orient(rig, local, world, along, palm, amount) {
            return;
        }
        if g == Gesture::Hem && !self.pinch_pose.is_empty() {
            self.pinch(local, amount);
            *world = rig.world(local);
        } else {
            let base: Vec<_> = self
                .digits
                .iter()
                .map(|d| d.joints.map(|i| local[i].r))
                .collect();
            let safe = self.clearance(world).min(self.radius * 2.);
            let bend = |local: &mut [Trs], scale: f32| {
                for (d, neutral) in self.digits.iter().zip(&base) {
                    let angles: [f32; 3] = match (g, d.name == "Thumb") {
                        (Gesture::Knock, false) => [54., 58., 34.],
                        (Gesture::Knock, true) => [24., 32., 18.],
                        (Gesture::Spray, false) => [43., 54., 31.],
                        (Gesture::Spray, true) => [24., 29., 18.],
                        (Gesture::Hem, false) => [29., 42., 20.],
                        (Gesture::Hem, true) => [24., 26., 16.],
                        (Gesture::Cheek, false) => [5., 7., 4.],
                        (Gesture::Cheek, true) => [6., 8., 4.],
                        (Gesture::Balance, _) => [5., 8., 4.],
                    };
                    for k in 0..3 {
                        local[d.joints[k]].r = neutral[k]
                            * Quat::from_axis_angle(
                                d.axis[k],
                                amount * scale * angles[k].to_radians(),
                            );
                    }
                }
            };
            bend(local, 1.);
            *world = rig.world(local);
            if self.clearance(world) + 1e-6 < safe {
                let (mut lo, mut hi) = (0., 1.);
                for _ in 0..6 {
                    let t = (lo + hi) * 0.5;
                    bend(local, t);
                    *world = rig.world(local);
                    if self.clearance(world) >= safe {
                        lo = t
                    } else {
                        hi = t
                    }
                }
                bend(local, lo);
                *world = rig.world(local);
            }
            if g == Gesture::Hem {
                if let (Some(thumb), Some(index)) = (
                    self.digits.iter().find(|d| d.name == "Thumb"),
                    self.digits.iter().find(|d| d.name == "Index"),
                ) {
                    let start = local.to_vec();
                    let desired_gap = self.radius * 0.65;
                    for _ in 0..4 {
                        for (moving, other) in [(thumb, index), (index, thumb)] {
                            for (k, &joint) in moving.joints[..2].iter().enumerate() {
                                let pivot = world[joint].w_axis.truncate();
                                let t = Self::points(moving, world)[3];
                                let i = Self::points(other, world)[3];
                                if t.distance(i) <= desired_gap + 0.0003 {
                                    break;
                                }
                                let goal = i + (t - i).normalize_or_zero() * desired_gap;
                                let a = (t - pivot).normalize_or_zero();
                                let b = (goal - pivot).normalize_or_zero();
                                if a.length_squared() < 0.9 || b.length_squared() < 0.9 {
                                    continue;
                                }
                                let delta = limit(
                                    Quat::from_rotation_arc(a, b),
                                    if moving.name == "Thumb" { 0.50 } else { 0.29 },
                                );
                                let original = local[joint].r;
                                world_delta(rig, local, world, joint, delta);
                                let initial = start[joint].r;
                                let bound = match (moving.name, k) {
                                    ("Thumb", 0) => 1.10,
                                    ("Thumb", _) => 0.70,
                                    (_, 0) => 0.60,
                                    _ => 0.45,
                                };
                                let desired =
                                    initial * limit(initial.inverse() * local[joint].r, bound);
                                for blend in [1., 0.75, 0.5, 0.25, 0.] {
                                    local[joint].r = original.slerp(desired, blend);
                                    *world = rig.world(local);
                                    if self.clearance_for(world, true) + 1e-6 >= safe
                                        && Self::points(moving, world)[3].distance(i)
                                            <= t.distance(i) + 1e-6
                                    {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if g == Gesture::Hem {
            if let (Some(thumb), Some(index)) = (
                self.digits.iter().find(|d| d.name == "Thumb"),
                self.digits.iter().find(|d| d.name == "Index"),
            ) {
                if let (true, Activity::Lift(zone), Some(&upper), Some(lower)) = (
                    align_hem,
                    state.activity(),
                    rig.bones.get(&format!("{}UpperArm", self.side)),
                    self.lower,
                ) {
                    if super::wardrobe::lift_uses_hand(zone, self.sign) {
                        let (reach_w, lift_w) = state.lift_phase();
                        let align = reach_w * reach_w;
                        let pole = Vec3::new(self.sign * 0.90, -0.15, -0.35);
                        let pinch =
                            (Self::points(thumb, world)[3] + Self::points(index, world)[3]) * 0.5;
                        let a = world[upper].w_axis.truncate();
                        let b = world[lower].w_axis.truncate();
                        let c = world[self.wrist].w_axis.truncate();
                        if let Some(edge) =
                            rig.hem_goal(state, zone, self.sign, lift_w, world, weights, |p| {
                                let wrist = c + (p / rig.scale + rig.center - pinch) * align;
                                super::super::ik::solve(a, b, c, wrist, pole)
                                    .1
                                    .distance(wrist)
                                    * rig.scale
                            })
                        {
                            *selected_edge = Some(edge);
                            let remain = ((edge / rig.scale + rig.center - pinch) * align)
                                .clamp_length_max(0.085 / rig.scale);
                            let q = rotation(world[self.wrist]);
                            let goal = world[self.wrist].w_axis.truncate() + remain;
                            rig.solve_end(local, world, [upper, lower, self.wrist], goal, pole);
                            world_delta(
                                rig,
                                local,
                                world,
                                self.wrist,
                                q * rotation(world[self.wrist]).inverse(),
                            );
                            *world = rig.world(local);
                        }
                    }
                }
            }
        }
    }
    fn pinch(&self, local: &mut [Trs], amount: f32) {
        for (d, baked) in self.digits.iter().zip(&self.pinch_pose) {
            for (&i, &r) in d.joints.iter().zip(baked) {
                local[i].r = local[i].r.slerp(r, amount);
            }
        }
    }

    pub(super) fn relax_fingers(&self, rig: &Rig, local: &mut [Trs], amount: f32) {
        for digit in &self.digits {
            let bend = match digit.name {
                "Ring" | "Little" => 0.12,
                "Middle" => 0.08,
                _ => 0.04,
            };
            for (&i, &axis) in digit.joints.iter().zip(&digit.axis) {
                let relaxed = rig.rest[i].r * Quat::from_axis_angle(axis, bend);
                local[i].r = local[i].r.slerp(relaxed, amount);
            }
        }
    }

    pub(super) fn index_tip(&self, world: &[Mat4]) -> Option<Vec3> {
        let digit = self.digits.iter().find(|d| d.name == "Index")?;
        Some(world[digit.joints[2]].transform_point3(digit.tip))
    }

    fn points(d: &Digit, world: &[Mat4]) -> [Vec3; 4] {
        let [a, b, c] = d.joints;
        [
            world[a].w_axis.truncate(),
            world[b].w_axis.truncate(),
            world[c].w_axis.truncate(),
            world[c].transform_point3(d.tip),
        ]
    }
    pub(super) fn finger_points<'a>(&'a self, world: &'a [Mat4]) -> impl Iterator<Item = Vec3> + 'a {
        self.digits.iter().flat_map(move |digit| Self::points(digit, world))
    }
    fn clearance(&self, world: &[Mat4]) -> f32 {
        self.clearance_for(world, false)
    }
    fn clearance_for(&self, world: &[Mat4], pinch: bool) -> f32 {
        let mut gap = f32::INFINITY;
        for (i, d) in self.digits.iter().enumerate() {
            let a = Self::points(d, world);
            for e in &self.digits[i + 1..] {
                let b = Self::points(e, world);
                for (i, a) in a.windows(2).enumerate() {
                    for (j, b) in b.windows(2).enumerate() {
                        let distal_contact =
                            pinch && i == 2 && j == 2 && d.name == "Thumb" && e.name == "Index";
                        let dist = segment_distance(a[0], a[1], b[0], b[1]);
                        gap = gap.min(if distal_contact { dist * 4. } else { dist });
                    }
                }
            }
        }
        gap
    }
    pub(super) fn spray_base(&self, rig: &Rig, world: &[Mat4]) -> Vec3 {
        let q = rotation(world[self.wrist]);
        let wrist = (world[self.wrist].w_axis.truncate() - rig.center) * rig.scale;
        wrist + q * self.along * self.length + q * self.palm * 0.028 - Vec3::Y * 0.043
    }
    pub(super) fn metrics(
        &self,
        rig: &Rig,
        world: &[Mat4],
        weights: &[Vec<f32>],
        palettes: &[Vec<Mat4>],
        state: &Companion,
        selected_edge: Option<Vec3>,
    ) -> Value {
        let norm = |p: Vec3| ((p - rig.center) * rig.scale).to_array();
        let wrist = world[self.wrist].w_axis.truncate();
        let q = rotation(world[self.wrist]);
        let mut digits = serde_json::Map::new();
        let (mut thumb, mut index) = (None, None);
        for d in &self.digits {
            let pts = Self::points(d, world);
            let (tip, source) = if let Some((pi, i)) = d.mesh_tip {
                let p = &rig.parts[pi];
                let mut v = p.positions[i];
                for (delta, &w) in p.morphs.iter().zip(&weights[p.node]) {
                    if w != 0. && !delta.is_empty() {
                        v += delta[i] * w;
                    }
                }
                (
                    p.joint_weights(i)
                        .map(|(slot, weight)| {
                            palettes[p.skin.unwrap()][slot as usize].transform_point3(v) * weight
                        })
                        .sum(),
                    "skinned_vertex",
                )
            } else {
                (
                    pts[3],
                    if d.terminal {
                        "terminal_node"
                    } else {
                        "estimated"
                    },
                )
            };
            let p = (tip - rig.center) * rig.scale;
            match d.name {
                "Thumb" => thumb = Some(p),
                "Index" => index = Some(p),
                _ => {}
            }
            let can_gap = (self.side == "left"
                && matches!(state.effect(), Some((Effect::Spray, _))))
            .then(|| {
                let base = self.spray_base(rig, world);
                let axis = base + Vec3::Y * (p.y - base.y).clamp(0., 0.10);
                p.distance(axis) - 0.028
            });
            digits.insert(d.name.into(),json!({"tip":p.to_array(),"source":source,"joints":[norm(pts[0]),norm(pts[1]),norm(pts[2])],"tip_to_wrist":tip.distance(wrist)*rig.scale,"can_tip_clearance":can_gap}));
        }
        let pinch=thumb.zip(index).map(|(a,b)|{
            let mid=(a+b)*0.5;let edge=selected_edge;
            json!({"center":mid.to_array(),"gap":a.distance(b),"hem_target":edge.map(|v|v.to_array()),"hem_distance":edge.map(|p|p.distance(mid))})
        });
        json!({"wrist":norm(wrist),"rotation":q.to_array(),"palm_normal":(q*self.palm).to_array(),"finger_direction":(q*self.along).to_array(),"min_digit_axis_distance":self.clearance(world)*rig.scale,"clearance_radius":self.radius*rig.scale,"digits":digits,"pinch":pinch})
    }
}
// Closest distance between two finite phalanx axes, including nearly parallel pairs.
fn segment_distance(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> f32 {
    let u = b - a;
    let v = d - c;
    let w = a - c;
    let uu = u.length_squared();
    let vv = v.length_squared();
    let uv = u.dot(v);
    let uw = u.dot(w);
    let vw = v.dot(w);
    let denom = uu * vv - uv * uv;
    let mut s = if denom > 1e-12 {
        ((uv * vw - vv * uw) / denom).clamp(0., 1.)
    } else {
        0.
    };
    let t = ((uv * s + vw) / vv.max(1e-12)).clamp(0., 1.);
    s = ((uv * t - uw) / uu.max(1e-12)).clamp(0., 1.);
    (w + s * u - t * v).length()
}
