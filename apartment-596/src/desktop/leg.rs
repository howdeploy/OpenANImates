//! A foot the user holds: the leg that follows the hand and the stance that keeps the other
//! foot where it stands.
use super::{hands::world_delta, Rig, Trs};
use crate::{ui::FootGrip, Target};
use glam::{Mat4, Quat, Vec3};

pub(super) const LEGS: [[&str; 4]; 2] = [
    ["leftUpperLeg", "leftLowerLeg", "leftFoot", "leftToes"],
    ["rightUpperLeg", "rightLowerLeg", "rightFoot", "rightToes"],
];
/// How far the thigh may leave the vertical, degrees: forwards, backwards, out to its own
/// side and in across the other leg.
const FORWARD: f32 = 110.;
const BACKWARD: f32 = 35.;
const OUTWARD: f32 = 70.;
const INWARD: f32 = 25.;
/// The knee never closes further than this, degrees between thigh and shin.
const KNEE_CLOSED: f32 = 35.;
/// The thigh turns about its own length no further than this, degrees.
const TWIST: f32 = 50.;
/// The hips move this far towards the standing leg under a fully raised foot, metres.
const SHIFT: f32 = 0.03;
/// The spine and the chest lean this far over the standing leg, degrees.
const LEAN: [(&str, f32); 2] = [("spine", 3.), ("chest", 2.)];
/// Arms spread for balance: the one over the raised leg and the other, degrees from where they hang.
const SPREAD: [f32; 2] = [55., 40.];
/// An arm spread for balance stays this far below level, degrees.
const BELOW_LEVEL: f32 = 8.;
/// The forearms come forwards by this much, degrees.
const ELBOW: f32 = 28.;
const ARMS: [[&str; 3]; 2] = [
    ["leftUpperArm", "leftLowerArm", "leftHand"],
    ["rightUpperArm", "rightLowerArm", "rightHand"],
];

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn position(m: Mat4) -> Vec3 {
    m.w_axis.truncate()
}

impl Rig {
    /// Keep the loaded foot planted. Only the weight-shift preset releases the other heel.
    pub(super) fn weight_shift(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        time_sec: f32,
        amount: f32,
        support: f32,
    ) {
        let amount = amount.clamp(0., 1.);
        if amount <= 1e-4 && support.abs() <= 1e-4 {
            return;
        }
        let (Some(body), Some(&hips)) = (self.body(world), self.bones.get("hips")) else { return };
        let feet = LEGS.map(|[thigh, knee, ankle, toes]| {
            let ankle = *self.bones.get(ankle)?;
            let toe = self.bones.get(toes).map(|&i|position(world[i])-position(world[ankle]));
            Some(([*self.bones.get(thigh)?, *self.bones.get(knee)?, ankle], world[ankle],toe))
        });
        let [Some(left), Some(right)] = feet else { return };
        // A live chest bend must not steer the feet, their knee poles or the hip translation.
        let Some(left_axis) = Vec3::new(body.side.x, 0., body.side.z).try_normalize() else { return };
        let roll_axis = left_axis.cross(Vec3::Y);
        let front = if roll_axis.dot(body.front) < 0. { -roll_axis } else { roll_axis };
        // Keep the original quiet sway for other presets.
        let room = self.room_pose.is_some();
        let raw = if room {
            (1.55*(time_sec*0.91+0.52*(time_sec*0.537).sin()).sin()).tanh()
        } else { (time_sec*0.62).sin() };
        // A fading gesture must not crossfade into a sway with a different
        // phase. Only the preset selects the rhythm. A walking preload has no step.
        let mix = if amount > 0. { self.live_step_mix } else { 0. };
        let phase = (time_sec*0.84 + 0.39*(time_sec*0.63).sin()) / std::f32::consts::PI;
        let t = phase.fract();
        let beat = phase.floor() as u32;
        let side_sign = if beat%2==0 {1.} else {-1.};
        let load = smooth(t/0.32)*smooth((1.-t)/0.28);
        let old = raw.signum()*raw.abs().powf(0.9)*amount + support;
        let transfer = side_sign*load*amount + support*(1.-load);
        let sway = (old+(transfer-old)*mix).clamp(-1.,1.);
        let width = if room {0.054*body.length} else {0.015/self.scale};
        let depth = if room {0.014*body.length} else {0.005/self.scale};
        let stance = (position(left.1) - position(right.1)).dot(left_axis).abs();
        let travel = (stance * 0.39).clamp(0.025 * body.length, 0.09 * body.length);
        let lateral = sway*(width+(travel-width)*mix);
        let drop = sway.abs()*(depth+(0.017*body.length-depth)*mix);
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        let shift = left_axis*lateral-Vec3::Y*drop;
        local[hips].t += parent.inverse().transform_vector3(shift);
        // OpenANI already includes the source pelvis in its first upper-body rotation.
        // Preserve that world orientation even on rigs with intermediate spine joints.
        if let Some(spine) = ["spine", "chest", "upperChest"].iter()
            .find_map(|&key| self.bones.get(key).copied().filter(|&i| i != hips))
        {
            let before = super::hands::rotation(world[spine]);
            let base_roll = if room {2.26} else {0.7};
            let roll = (sway*(base_roll+(3.4-base_roll)*mix)).to_radians();
            world_delta(self, local, world, hips, Quat::from_axis_angle(roll_axis, roll));
            if self.parents[spine] == Some(hips) {
                world[hips] = parent * local[hips].matrix();
                world[spine] = world[hips] * local[spine].matrix();
            } else {
                self.update_branch(local, world, hips);
            }
            let correction = before * super::hands::rotation(world[spine]).inverse();
            world_delta(self, local, world, spine, correction);
        }
        self.world_into(local, world);
        for (side, (chain, planted, toe)) in [left, right].into_iter().enumerate() {
            let unloaded = if side == 0 { (-sway).max(0.) } else { sway.max(0.) };
            let sign = if side == 0 { 1. } else { -1. };
            let pole = (front + left_axis * (sign * 0.08 * unloaded)).normalize();
            let mut goal = position(planted);
            let mut tilt = Quat::IDENTITY;
            if mix>0. && sign*side_sign<0. && unloaded>0. {
                let release = mix*unloaded*smooth((t-0.18)/0.22)*smooth((0.86-t)/0.23);
                let axis = Vec3::Y.cross(front);
                tilt = Quat::from_axis_angle(axis,release*(0.14+0.055*(beat%3) as f32));
                // Rotate around the ball of the foot, including rigs with no toe bone.
                let forward = toe.map_or(0.135,|v| v.dot(front)/body.length).clamp(0.08,0.21);
                let pivot = front*(forward*body.length)
                    - Vec3::Y*(goal.y-self.ground_y).clamp(0.,0.19*body.length);
                goal += pivot-tilt*pivot;
                if beat%3==1 {
                    // Lift, place, pause, lift back. No sideways drift during either contact.
                    let out = smooth((t-0.31)/0.13);
                    let back = smooth((t-0.59)/0.13);
                    let lift = 4.*(out*(1.-out)+back*(1.-back));
                    let stride = front*(if beat%2==0 {0.057} else {-0.042})+left_axis*(sign*0.025);
                    goal += (stride*(out-back)+Vec3::Y*(0.027*lift))*(body.length*mix*unloaded);
                }
            }
            let previous = chain.map(|i| local[i].r);
            self.solve_leg_end(local, world, chain, goal, pole);
            let delta = tilt * super::hands::rotation(planted) * super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self, local, world, chain[2], delta);
            // The leg solver keeps at least two degrees of flexion. Return
            // even a straight bind knee to its exact incoming angle at rest.
            let engage = smooth((amount + support.abs()) / 0.10);
            if engage < 1. {
                for (i, start) in chain.into_iter().zip(previous) {
                    local[i].r = start.slerp(local[i].r, engage).normalize();
                }
                self.update_chain(local, world, chain);
            } else {
                self.update_branch(local, world, chain[2]);
            }
        }
    }

    pub(super) fn step(&self, local: &mut [Trs], world: &mut Vec<Mat4>, state: &crate::Companion) {
        let depth = state.step_depth();
        let Some(&hips) = self.bones.get("hips").filter(|_| depth > 0.) else { return };
        let forward = Quat::from_rotation_y(-state.turn_yaw()) * Vec3::Z;
        let stride = -0.24 * depth * forward;
        let dip = 0.026 * (std::f32::consts::PI * depth).sin().powi(2);
        let feet = LEGS.map(|[thigh, knee, ankle, _]| {
            let ankle = *self.bones.get(ankle)?;
            Some(([*self.bones.get(thigh)?, *self.bones.get(knee)?, ankle], world[ankle]))
        });
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        local[hips].t += parent.inverse().transform_vector3((stride - Vec3::Y * dip) / self.scale);
        *world = self.world(local);
        if depth >= 1. { return }
        for (side, foot) in feet.into_iter().enumerate() {
            let Some((chain, planted)) = foot else { continue };
            let (rise, offset) = state.step_offset(if side == 0 { 1. } else { -1. });
            let goal = position(planted) + (stride + forward * offset + Vec3::Y * rise) / self.scale;
            self.solve_leg_end(local, world, chain, goal, forward);
            let delta = super::hands::rotation(planted) * super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self, local, world, chain[2], delta);
            *world = self.world(local);
        }
    }
    // One cycle covers exactly two steps. While a sole bears weight its
    // target retreats by the same metres the room root advances.
    pub(super) fn walk_cycle(&self, local: &mut [Trs], world: &mut Vec<Mat4>, motion: super::RoomMotion) {
        let (Some(body),Some(&hips)) = (self.body(world),self.bones.get("hips")) else { return };
        let [Some(a),Some(b)] = self.rest_ankles else { return };
        let w = smooth(motion.weight);
        let frames=[motion.phase,(motion.phase+0.5).fract()].map(|p|super::gait::sample(p,motion.formal));
        let f=&frames[0];
        let length = body.length.clamp(0.35,1.3);
        let forward = motion.travel.try_normalize().unwrap_or(Vec3::Z);
        let side = Vec3::Y.cross(forward);
        let stride = motion.stride;
        let size=length/0.828;
        let pace=(stride/(length*1.35)).clamp(0.25,1.1);
        let feet=[0,1].map(|i| self.foot_chain(i).map(|(chain,toe)|(chain,toe,world[chain[2]])));
        // Blend from the actual idle ankles, before the pelvis moves under them.
        let drop=0.014*length+size*f.dip.max(0.)*pace*pace;
        let centre=self.middle()+side*(size*f.sway*pace)-Vec3::Y*drop;
        let parent = self.parents[hips].map_or(self.basis,|i| world[i]);
        local[hips].t += parent.inverse().transform_vector3((centre-position(world[hips]))*w);
        let twist=Quat::from_rotation_y(f.hip_yaw*pace*w)*Quat::from_rotation_z(f.hip_roll*pace*w);
        world_delta(self,local,world,hips,twist);
        self.world_into(local,world);
        if let Some(&spine) = self.bones.get("spine") {
            let counter=Quat::from_rotation_y((f.twist*pace+0.12*motion.bend)*w)
                *Quat::from_rotation_x((0.045+0.64*f.lean)*pace*w)
                *Quat::from_rotation_z((f.roll*pace-0.058*motion.bend)*w);
            world_delta(self,local,world,spine,counter);
            self.world_into(local,world);
        }
        for (i,rest) in [a,b].into_iter().enumerate() {
            let Some((chain,toes,current))=feet[i] else {continue};
            let f=&frames[i];
            let sign = if i==0 { 1. } else { -1. };
            let t = (motion.phase+i as f32*0.5).fract();
            let planted=1.-smooth((t-0.26)/0.25);
            let offset=stride*(planted*(super::RoomMotion::HEEL-t)+(1.-planted)*f.reach/1.30);
            // Roll round the actual ball of this foot, or the heel on landing.
            let pitch=f.pitch*0.39*pace;
            let toe_length=toes.filter(|&j|self.parents[j]==Some(chain[2]))
                .map(|j|(rest.transform_point3(self.rest[j].t)-position(rest)).z)
                .unwrap_or(length*0.17).clamp(length*0.09,length*0.26);
            let pivot=Vec3::new(0.,(self.ground_y-position(rest).y).min(0.),
                if pitch>0. {toe_length} else {-length*0.053});
            let roll=Quat::from_rotation_x(pitch);
            let mut landing = position(rest);
            landing.x=self.middle().x+sign*(body.width*0.48).clamp(length*0.076,length*0.136);
            let base=landing-self.middle();
            landing+=forward*offset;
            let mut foot_yaw=0.32*forward.x;
            if let Some((at,yaw))=motion.plant.filter(|_|t<0.5) {
                let pin=1.-smooth((t-0.31)/0.19);
                let lock=self.middle()+at+Quat::from_rotation_y(yaw)*base;
                let correction=(lock-landing)*Vec3::new(1.,0.,1.);
                landing+=correction.clamp_length_max(0.083*length)*pin;
                foot_yaw+=yaw.clamp(-0.45,0.45)*pin;
            }
            landing.y+=(pivot.y-(roll*pivot).y).max(0.)+size*pace*0.34*f.clearance.max(0.);
            let goal = position(current).lerp(landing,w);
            self.solve_leg_end(local,world,chain,goal,Vec3::Z.lerp(forward,0.68)+side*sign*0.065);
            let toe=Quat::from_rotation_y(foot_yaw+sign*0.052)*roll;
            let orient = super::hands::rotation(current).slerp(toe*super::hands::rotation(rest),w);
            let delta = orient * super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self,local,world,chain[2],delta);
            if let [Some(upper),Some(lower),Some(hand)]=ARMS[i].map(|n|self.bones.get(n).copied()) {
                // Match sagittal swing while retaining the garment solver's lateral clearance.
                let pitch=|v:Vec3|(-v.z).atan2((-v.y).max(0.001));
                let arm=pitch(position(world[lower])-position(world[upper]));
                let fore=pitch(position(world[hand])-position(world[lower]));
                let swing=((0.87*f.upper-0.028)*pace-arm).clamp(-0.67,0.67)*w;
                let elbow=((0.78*f.forearm+0.042)*pace-fore).clamp(-0.85,0.85)*w-swing;
                let spread=Quat::from_rotation_z(sign*0.32*f.spread*pace*w);
                world_delta(self,local,world,upper,spread*Quat::from_rotation_x(swing));
                world_delta(self,local,world,lower,Quat::from_rotation_x(elbow));
            }
            self.world_into(local,world);
        }
    }

    // Cancel root yaw on the planted side, then turn that foot in the air.
    pub(super) fn turn_step(&self, local: &mut [Trs], world: &mut Vec<Mat4>, angle: f32, t: f32) {
        let Some(&hips)=self.bones.get("hips") else { return };
        let lean = -(t*std::f32::consts::TAU).sin()*angle.signum();
        let amount = smooth(t.min(1.-t)*5.5);
        let parent = self.parents[hips].map_or(self.basis,|i| world[i]);
        let offset = Vec3::X*0.024*lean-Vec3::Y*(0.012+0.009*lean.abs());
        local[hips].t += parent.inverse().transform_vector3((self.middle()+offset-position(world[hips]))*amount);
        self.world_into(local,world);
        let lead=smooth(t/0.23)-smooth((t-0.34)/0.61);
        for (bone,yaw,roll) in [("spine",0.087,-0.027),("chest",0.068,0.012)] {
            if let Some(&n)=self.bones.get(bone) {
                let delta=Quat::from_rotation_y(yaw*angle*lead)*Quat::from_rotation_z(roll*lean*amount);
                world_delta(self,local,world,n,delta);
                self.world_into(local,world);
            }
        }
        for i in 0..2 {
            let (Some((chain,_)),Some(rest))=(self.foot_chain(i),self.rest_ankles[i]) else { continue };
            let first = (i==0)==(angle>0.);
            let u = ((t-if first { 0.035 } else { 0.535 })/0.43).clamp(0.,1.);
            let lift = (u*std::f32::consts::PI).sin().max(0.);
            let yaw = Quat::from_rotation_y(angle*(smooth(u)-super::RoomMotion::turn_progress(t)));
            let start = world[chain[2]];
            let target = self.middle()+yaw*(position(rest)-self.middle())+Vec3::Y*(0.046*lift);
            self.solve_leg_end(local,world,chain,position(start).lerp(target,amount),yaw*Vec3::Z);
            let orient = super::hands::rotation(start).slerp(yaw*super::hands::rotation(rest),amount);
            let delta = orient*super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self,local,world,chain[2],delta);
            self.world_into(local,world);
        }
    }

    // The scene fades the support pose independently of the upper-body clip.
    #[cfg(feature="desktop")]
    pub(super) fn floor_pose(&self,local:&mut [Trs],world:&mut Vec<Mat4>,squat:f32,kneel:f32) {
        let t=(squat+kneel).min(1.);
        if t<0.0001 {return;}
        let Some(&hips)=self.bones.get("hips") else { return };
        let root=self.middle();
        let height=self.room_dimensions()[0];
        let dip=(std::f32::consts::PI*t).sin();
        let ankles=[0,1].map(|i|self.foot_chain(i).map(|(chain,_)|(chain,world[chain[2]])));
        // In a tall kneel the hip socket is one thigh above the knee pad.
        let drop=ankles[0].map_or(0.,|([a,b,_],_)|{
            let thigh=position(world[a]).distance(position(world[b]));
            (world[a].w_axis.y-self.ground_y-thigh*0.98-0.058*height).max(0.)
        });
        let center=position(world[hips]).lerp(root,t)
            +Vec3::new(0.,-height*(0.634*squat+0.026*dip)-drop*kneel,-0.161*height*squat);
        let parent=self.parents[hips].map_or(self.basis,|i|world[i]);
        local[hips].t+=parent.inverse().transform_vector3(center-position(world[hips]));
        for bone in ["hips","spine","chest","upperChest","neck"] {
            if let Some(&n)=self.bones.get(bone) {
                local[n].r=local[n].r.slerp(self.rest[n].r,t*0.89);
            }
        }
        self.world_into(local,world);
        for (bone,pitch) in [("spine",0.275*squat+0.126*dip),("chest",0.11*squat),("neck",-0.52*squat)] {
            if let Some(&n)=self.bones.get(bone) {
                world_delta(self,local,world,n,Quat::from_rotation_x(pitch));
                self.world_into(local,world);
            }
        }
        for (i,arm) in ARMS.into_iter().enumerate() {
            let sign=if i==0 {1.} else {-1.};
            let Some((leg,initial))=ankles[i] else {continue};
            let rest=self.rest_ankles[i].unwrap_or(initial);
            let mut end=position(initial).lerp(position(rest),t);
            end.x+=(root.x+sign*height*0.153-end.x)*squat;
            end.z+=sign*0.022*squat;
            let fold=smooth((kneel-0.22*i as f32)/0.78);
            if fold>0. {
                let [hip,knee,ankle]=leg.map(|j|position(world[j]));
                let shin=knee.distance(ankle);
                let clearance=(position(rest).y-self.ground_y).max(0.18*height);
                let rise=clearance-0.058*height;
                let stride=(shin*shin-rise*rise).max(0.).sqrt();
                let heel=Vec3::new(hip.x+sign*0.034*height,self.ground_y+clearance,
                    hip.z+0.19*hip.distance(knee)-stride);
                end=end.lerp(heel,fold)+Vec3::Y*(0.052*height*(std::f32::consts::PI*fold).sin());
            }
            self.solve_leg_end(local,world,leg,end,Vec3::new(sign*(0.095+0.295*squat),0.04,1.));
            let ankle=leg[2];
            let toe=Quat::from_rotation_y(0.224*sign*squat)*Quat::from_rotation_x(1.02*fold)
                *super::hands::rotation(rest);
            let desired=super::hands::rotation(initial).slerp(toe,t);
            world_delta(self,local,world,ankle,desired*super::hands::rotation(world[ankle]).inverse());
            self.world_into(local,world);
            let [Some(a),Some(b),Some(c)]=arm.map(|name|self.bones.get(name).copied()) else {continue};
            let knee=position(world[leg[1]]);
            let thigh=knee.lerp(position(world[leg[0]]),0.49);
            let goal=knee.lerp(thigh,kneel)+Vec3::new(0.021*sign,0.071-0.04*kneel,-0.049+0.146*kneel);
            let at=position(world[c]).lerp(goal,t);
            self.solve_end_pole(local,world,[a,b,c],at,Vec3::new(0.68*sign,-0.36,-0.82),t);
            let side=if i==0 {"left"} else {"right"};
            if let Some(h)=self.hands.iter().find(|h|h.side==side) {
                let direction=Vec3::new(-0.21*sign,-0.25-kneel,1.-0.87*kneel);
                h.orient(self,local,world,direction,Vec3::NEG_Y.lerp(Vec3::NEG_Z,kneel),t);
                h.soft_grip(self,local,t,0.37);
            }
        }
        self.world_into(local,world);
    }

    pub(super) fn beanbag_pose(&self,local:&mut [Trs],world:&mut Vec<Mat4>,pose:super::BeanbagPose) {
        let Some(&hips)=self.bones.get("hips") else { return };
        let sit=pose.drop;
        let lean=if pose.dining{0.055*sit+0.17*(std::f32::consts::PI*sit).sin()}
            else {0.16*sit+0.235*(std::f32::consts::PI*sit).sin()};
        let parent=self.parents[hips].map_or(self.basis,|i| world[i]);
        local[hips].t+=parent.inverse().transform_vector3((self.middle()-position(world[hips]))*sit);
        local[hips].r=local[hips].r.slerp(self.rest[hips].r,sit);
        self.world_into(local,world);
        if let Some(&spine)=self.bones.get("spine") {
            world_delta(self,local,world,spine,Quat::from_rotation_x(lean));
            self.world_into(local,world);
        }
        for (i,arm) in ARMS.into_iter().enumerate() {
            let sign=if i==0 { 1. } else { -1. };
            if let (Some((chain,_)),Some(rest))=(self.foot_chain(i),self.rest_ankles[i]) {
                let ankle=chain[2];
                let initial=world[ankle];
                // Two side steps. Interpolating the offsets only during each swing
                // keeps the supporting foot in place as the pelvis moves past it.
                let delay=if (sign>0.)==(pose.seat.x>pose.aisle.x) { 0. } else { 0.205 };
                let swing=|start:f32| ((pose.time-start-delay)/0.215).clamp(0.,1.);
                let (first,second)=(swing(0.02),swing(0.43));
                let advance=0.43*smooth(first)+0.57*smooth(second);
                let lift=0.083*(std::f32::consts::PI*first).sin()+0.055*(std::f32::consts::PI*second).sin();
                let floor_offset=position(rest).y-self.ground_y;
                let [hip,knee,foot]=chain.map(|j|position(world[j]));
                let span=(hip.distance(knee)+knee.distance(foot)).clamp(0.54,1.15);
                let toe_clearance=(span*0.215).clamp(0.147,0.235);
                let reach=(span*0.47+sign*0.021).min(pose.table_edge+0.095-toe_clearance);
                let goal=self.middle()+Vec3::new(if pose.dining{0.102*sign}else{0.126*sign},floor_offset-pose.height,reach);
                let mut end=(position(initial)+pose.aisle).lerp(goal+pose.seat,advance);
                end.y=initial.w_axis.y+(goal.y-initial.w_axis.y)*sit+lift;
                let mut pole=Vec3::new(sign*0.19,0.25,1.);
                // Rotate a long leg's bend plane outward without stretching
                // either bone or pushing the boot through the book shelf.
                let edge=self.middle().z+pose.table_edge-0.089;
                let mut solved=crate::ui::ik::solve_leg(hip,knee,foot,end,pole);
                for _ in 0..5 {
                    if solved.0.z<=edge || sit<0.08 {break;}
                    pole.x+=sign*((solved.0.z-edge)*12.).clamp(0.095,0.46);
                    solved=crate::ui::ik::solve_leg(hip,knee,foot,end,pole);
                }
                self.align_chain(local,world,chain,solved.0,solved.1);
                let toes=Quat::from_rotation_y(sign*0.18)*super::hands::rotation(rest);
                let desired=super::hands::rotation(initial).slerp(toes,sit);
                world_delta(self,local,world,ankle,desired*super::hands::rotation(world[ankle]).inverse());
                self.world_into(local,world);
            }
            let [Some(a),Some(b),Some(c)]=arm.map(|name| self.bones.get(name).copied()) else {continue};
            let ledge=self.middle()+if pose.dining {Vec3::new(sign*0.15,0.124,0.26)}
                else{Vec3::new(sign*(0.128+0.12*(1.-sit)),0.139,0.224+sign*0.024)};
            let goal=position(world[c]).lerp(ledge,sit);
            self.solve_end_pole(local,world,[a,b,c],goal,Vec3::new(0.4*sign,-0.83,-0.52),sit);
            let side=if i==0 { "left" } else { "right" };
            if let Some(h)=self.hands.iter().find(|h| h.side==side) {
                h.orient(self,local,world,Vec3::new(-sign*0.34,-0.19,1.),-Vec3::Y,sit);
                h.soft_grip(self,local,sit,0.53);
            }
        }
        self.world_into(local,world);
    }

    // Goals below are in metres, relative to the moving pelvis but level
    // with the room. Remove its pitch/roll exactly once before solving IK.
    pub(super) fn relax_pose(&self,local:&mut [Trs],world:&mut Vec<Mat4>,pose:super::RelaxPose) {
        let Some(&hips)=self.bones.get("hips") else { return };
        let t=pose.time;
        let phase=|a:f32,b:f32| smooth((t-a)/(b-a));
        let take=phase(0.,0.15);
        let back=Quat::from_rotation_x(-pose.tilt)*Quat::from_rotation_z(-pose.roll);
        let root=self.middle();
        let parent=self.parents[hips].map_or(self.basis,|i|world[i]);
        local[hips].t+=parent.inverse().transform_vector3((root-position(world[hips]))*take);
        for (bone,amount) in [("hips",1.),("spine",0.92),("chest",0.82),("upperChest",0.8),("neck",0.68)] {
            if let Some(&n)=self.bones.get(bone) {
                local[n].r=local[n].r.slerp(self.rest[n].r,amount*take);
            }
        }
        self.world_into(local,world);
        let curl=pose.feet!=0.;
        let transfer=if pose.bath {phase(0.327,0.49)-phase(0.66,0.85)}
            else {phase(0.25,0.5)-phase(0.6,0.9)};
        let glance=phase(0.,0.092)-phase(0.104,0.265);
        let settle=phase(0.68,0.92)-phase(0.92,1.);
        let tuck=(std::f32::consts::PI*pose.blanket).sin().powi(2);
        let bow=0.30*(phase(0.032,0.19)-phase(0.19,0.39))+0.12*transfer-0.042*settle;
        let turn=if pose.bath {pose.bath_turn} else { -pose.feet };
        let look=if pose.bath_turn<0. {0.13} else if pose.bed || pose.together {0.49}
            else if curl {0.64*pose.feet} else {0.24*pose.roll};
        let rim_axes=Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2*pose.bath_turn*pose.swing);
        let bath_phase=|a:f32,b:f32| smooth((pose.transfer-a)/(b-a));
        let shoulder=if pose.bath_turn<0. {(-pose.tilt/0.47).clamp(0.,1.)} else {0.};
        for (bone,pitch,yaw,roll) in [
            ("spine",bow,0.14*turn*transfer,-pose.roll*0.21+0.12*shoulder),
            ("chest",-0.34*bow,0.09*turn*transfer+0.085*pose.check*glance,pose.roll*0.20+0.09*shoulder),
            ("neck",-0.46*bow+if pose.bath_turn<0. {0.055} else if pose.bath {0.19} else if curl {0.24} else {0.08}*pose.swing,
                look*pose.swing+0.21*turn*transfer+0.24*pose.check*glance,pose.roll*0.24+0.14*shoulder),
            ("head",0.114*glance+0.061*settle+0.082*tuck,0.113*pose.check*glance,
                -pose.check*(0.044*glance+0.037*tuck)),
        ] {
            if let Some(&n)=self.bones.get(bone) {
                let delta=Quat::from_rotation_y(yaw)*Quat::from_rotation_z(roll)*Quat::from_rotation_x(pitch);
                world_delta(self,local,world,n,delta);
                self.world_into(local,world);
            }
        }
        for (i,arm) in ARMS.into_iter().enumerate() {
            let sign=if i==0 {1.} else {-1.};
            let lag=if (turn<0. && i==0) || (turn>=0. && i==1) {0.084} else {0.};
            let trailing=sign*pose.bath_turn<0.;
            if let (Some((chain,_)),Some(rest))=(self.foot_chain(i),self.rest_ankles[i]) {
                let [hip,knee,ankle]=chain.map(|j|position(world[j]));
                let reach=hip.distance(knee)+knee.distance(ankle);
                let clearance=(position(rest).y-self.ground_y).clamp(0.035,0.225);
                let planted=clearance+pose.ground;
                let stance=position(rest)-root;
                let step=phase(0.005+lag*0.72,0.092+lag*0.72);
                let floor=pose.aisle+Vec3::new(stance.x,planted+0.041*(step*std::f32::consts::PI).sin(),
                    stance.z-0.155*step);
                let distance=(reach*0.57).clamp(0.28,0.55);
                let seated=Vec3::new(sign*0.113,planted-pose.pivot.y,distance);
                let mut foot=floor.lerp(seated,phase(0.19,0.32));
                let mut point=0.;
                let mut swivel=Quat::IDENTITY;
                if pose.bath {
                    let delay=if trailing {0.225} else {0.};
                    let rise=bath_phase(0.015+delay,0.27+delay);
                    let lower=if trailing {bath_phase(0.70,0.96)} else {bath_phase(0.55,0.83)};
                    // Keep the outside foot planted until its own lift, independent of hip yaw.
                    swivel=rim_axes.slerp(Quat::IDENTITY,rise);
                    let clear=Vec3::new(sign*0.151,0.766+0.52*clearance-pose.pivot.y,distance);
                    let extension=if pose.bath_turn>0. {(reach*0.69).min(0.496)} else {(reach*0.65).min(0.448)};
                    let end=Vec3::new(sign*0.079,0.135+clearance.max(0.082)-pose.pivot.y,extension);
                    foot=swivel*foot.lerp(clear,rise).lerp(end,lower);
                    point=0.46*rise+0.32*lower;
                } else if pose.feet_down {
                    // The torso turns along the cushion while the soles still face the aisle.
                    swivel=Quat::from_rotation_y(std::f32::consts::FRAC_PI_2*pose.feet*pose.swing);
                    let outer=sign*pose.feet>0.;
                    let step=phase(0.34+lag,0.74+lag);
                    let flat=Vec3::new(pose.feet*if outer {0.46} else {0.32},0.,if outer {0.19} else {0.36});
                    let joint=back.inverse()*(hip-root);
                    let drop=pose.pivot.y+joint.y-planted;
                    let span=((0.975*reach).powi(2)-drop*drop).max(0.).sqrt();
                    let base=Vec3::new(joint.x,0.,joint.z);
                    let end=base+(flat-base).clamp_length_max(span)+Vec3::Y*(planted-pose.pivot.y);
                    foot=(swivel*foot).lerp(end,step)+Vec3::Y*(0.047*(step*std::f32::consts::PI).sin());
                } else if pose.bed || curl {
                    let rise=phase(0.284+lag,0.46+lag);
                    let lower=phase(0.55+lag,0.88+lag);
                    let (surface,extension,flex)=if pose.bed {(0.65,reach*0.965,1.31)}
                        else if pose.together {(0.538,(reach*0.946).min(1.05),1.23)}
                        else {(0.532,(reach*0.77).min(0.51),0.94)};
                    let high=Vec3::new(sign*0.142,0.84+clearance*0.38-pose.pivot.y,distance*1.05);
                    let end=Vec3::new(sign*0.103+if curl && !pose.together {-pose.feet*0.11} else {0.},
                        surface+clearance.max(0.082)-pose.pivot.y,extension);
                    foot=foot.lerp(high,rise).lerp(end,lower);
                    point=0.58*rise+(flex-0.58)*lower;
                } else {
                    // Draw one foot back under the knee as the back meets the cushion.
                    foot.z+=(0.114+0.044*sign)*pose.swing;
                    foot.y+=0.038*(phase(0.34+lag,0.63+lag)*std::f32::consts::PI).sin();
                }
                let goal=ankle.lerp(root+back*foot,take);
                let pole=back*swivel*Vec3::new(0.074*sign,0.18+0.82*pose.sit,0.94-0.78*pose.swing);
                let before=super::hands::rotation(world[chain[2]]);
                self.solve_end_pole(local,world,chain,goal,pole,take);
                let toe=back*swivel*Quat::from_rotation_y(sign*0.116*pose.sit)*Quat::from_rotation_x(-point);
                let target=before.slerp(toe*super::hands::rotation(rest),take);
                world_delta(self,local,world,chain[2],target*super::hands::rotation(world[chain[2]]).inverse());
                self.world_into(local,world);
            }
            let [Some(a),Some(b),Some(c)]=arm.map(|name|self.bones.get(name).copied()) else {continue};
            let reach=phase(0.025+lag*0.4,0.27+lag*0.35);
            let release=if !pose.bath {phase(0.55+lag,0.86+lag)}
                else if trailing {bath_phase(0.72,0.97)} else {bath_phase(0.27,0.59)};
            let brace=if pose.bath {pose.rim+rim_axes*Vec3::X*(sign*0.228)}
                else {Vec3::new(sign*0.222,-0.044,-0.105+0.03*sign)};
            let mut relaxed=if pose.bath_turn<0. { Vec3::new(sign*0.121,0.279,0.202+sign*0.027) }
                else if pose.bath { Vec3::new(sign*0.159,0.195,0.138+sign*0.034) }
                else if pose.bed || pose.together {Vec3::new(sign*0.144,0.141,-0.126+sign*0.072)}
                else if curl { Vec3::new(0.126*sign,0.162,-0.074+sign*0.075) }
                else { Vec3::new(0.141*sign,0.123,0.183+sign*0.032) };
            // Draw the forearms inside the falling hem, then let the wrists settle.
            relaxed.x-=sign*(0.037*pose.blanket+0.015*tuck);
            if curl {relaxed.y-=0.021*pose.blanket;}
            else {relaxed.z-=0.054*pose.blanket;}
            let contact=brace.lerp(relaxed,release)+Vec3::Y*(0.092*(release*std::f32::consts::PI).sin());
            let goal=position(world[c]).lerp(root+back*contact,reach);
            self.solve_end_pole(local,world,[a,b,c],goal,back*Vec3::new(0.64*sign,-0.28,-0.72),reach);
            let side=if i==0 { "left" } else { "right" };
            if let Some(h)=self.hands.iter().find(|h|h.side==side) {
                let axis=rim_axes.slerp(Quat::IDENTITY,release)*Vec3::new(-sign*0.33,-0.12,1.);
                h.orient(self,local,world,back*axis,back*Vec3::NEG_Y,reach);
                h.soft_grip(self,local,reach,0.14+0.25*release);
            }
        }
        self.world_into(local,world);
    }

    // The room rotates the root about the pelvis. Work in the avatar's own
    // axes here so the chain lengths and bind rotations survive retargeting.
    pub(super) fn carry_pose(&self, local: &mut [Trs], world: &mut Vec<Mat4>,
                            kind: super::CarryKind, amount: f32) {
        let Some(&hips)=self.bones.get("hips") else { return };
        let cradle = kind==super::CarryKind::Cradle;
        let f=smooth(amount/0.82);
        let gather=smooth((amount-0.045)/0.70);
        // Ease out any gait or idle lean before folding the legs. Retain a
        // little of the live head movement while the player carries her.
        for (bone,weight) in [("hips",1.),("spine",0.9),("chest",0.85),("upperChest",0.85),
                              ("neck",0.73),("head",0.64)] {
            if let Some(&n)=self.bones.get(bone) {
                local[n].r=local[n].r.slerp(self.rest[n].r,f*weight);
            }
        }
        self.world_into(local,world);
        let parent=self.parents[hips].map_or(self.basis,|i| world[i]);
        local[hips].t+=parent.inverse().transform_vector3((self.middle()-position(world[hips]))*f);
        self.world_into(local,world);
        for (bone,pitch,yaw) in [
            ("spine",if cradle { 0.13 } else { 0.33 },0.),
            ("chest",if cradle { 0.08 } else { 0.20 },if cradle { -0.10 } else { 0.09 }),
            ("neck",if cradle { 0.065 } else { -0.14 },if cradle { -0.31 } else { 0.18 }),
            ("head",if cradle { 0.09 } else { -0.08 },if cradle { -0.20 } else { 0.11 }),
        ] {
            if let Some(&n)=self.bones.get(bone) {
                world_delta(self,local,world,n,
                    Quat::from_rotation_y(yaw*gather)*Quat::from_rotation_x(pitch*gather));
                self.world_into(local,world);
            }
        }
        let aim = |local: &mut [Trs], world: &mut Vec<Mat4>, chain: [usize;3],
                   upper:Vec3, lower:Vec3, weight:f32| {
            let [root,mid,tip]=chain.map(|n| position(world[n]));
            let segment = |v: Vec3, goal: Vec3| {
                let Some(dir)=v.try_normalize() else { return v; };
                let swing=Quat::from_rotation_arc(dir,goal.normalize());
                Quat::IDENTITY.slerp(swing,weight)*v
            };
            let bend=root+segment(mid-root,upper);
            let end=bend+segment(tip-mid,lower);
            self.align_chain(local,world,chain,bend,end);
        };
        for (i,arm) in ARMS.into_iter().enumerate() {
            let sign=if i==0 { 1. } else { -1. };
            if let Some((leg,_))=self.foot_chain(i) {
                let thigh = if cradle { -0.85+0.047*sign } else { -1.24+0.036*sign };
                let shin = if cradle { 1.02+0.07*sign } else { -0.81+0.048*sign };
                let dir = |a| Quat::from_rotation_x(a)*-Vec3::Y;
                aim(local,world,leg,dir(thigh)-Vec3::X*sign*0.061,dir(shin),gather);
                let before=super::hands::rotation(world[leg[2]]);
                let ankle=Quat::from_rotation_x(shin+0.20)*Quat::from_rotation_y(sign*0.10)
                    *self.rest_rotations[leg[2]];
                world_delta(self,local,world,leg[2],before.slerp(ankle,gather)*before.inverse());
                self.world_into(local,world);
            }
            let [Some(a),Some(b),Some(c)]=arm.map(|name| self.bones.get(name).copied()) else { continue };
            let (upper,lower) = if cradle && i==1 {
                // Keep the near elbow alongside the ribs, forearm across the waist.
                (Vec3::new(-0.06,-0.97,0.22), Vec3::new(0.78,0.27,0.59))
            } else if cradle {
                (Vec3::new(0.12,-0.94,0.32), Vec3::new(-0.68,-0.56,0.43))
            } else {
                (Vec3::new(0.14*sign,0.12,0.94), Vec3::new(-0.27*sign,0.49,0.78))
            };
            aim(local,world,[a,b,c],upper,lower,f);
        }
    }

    pub(super) fn carry_points(&self,world:&[Mat4],kind:super::CarryKind)->Option<[Vec3;2]> {
        let bone=|name:&str| self.bones.get(name).map(|&i| self.scaled(position(world[i])));
        let left=bone("leftUpperLeg")?.lerp(bone("leftLowerLeg")?,0.73);
        let right=bone("rightUpperLeg")?.lerp(bone("rightLowerLeg")?,0.73);
        if kind==super::CarryKind::Shoulder { return Some([left,right]); }
        let back=bone("chest").or_else(|| bone("spine")).or_else(|| bone("head"))?;
        Some([right.lerp(left,0.32),bone("hips")?.lerp(back,0.90)])
    }

    pub(super) fn foot_chain(&self, side: usize) -> Option<([usize; 3], Option<usize>)> {
        let [thigh, knee, ankle, toes] = LEGS[side].map(|bone| self.bones.get(bone).copied());
        Some(([thigh?, knee?, ankle?], toes))
    }

    // Correct only penetration after retargeting. An airborne foot keeps
    // its trajectory and the authored ankle turn survives the leg solve.
    pub(super) fn clip_ground(&self,local:&mut [Trs],world:&mut Vec<Mat4>,weight:f32) {
        if weight<=0.0001 || self.room_pose.is_some_and(|p|p.relax.is_some()
            || p.perch.is_some() || p.carry.is_some()) {return;}
        for side in 0..2 {
            let (Some((chain,toe)),Some(rest))=(self.foot_chain(side),self.rest_ankles[side]) else {continue};
            let ankle=chain[2];
            let turn=super::hands::rotation(world[ankle]);
            let delta=turn*super::hands::rotation(rest).inverse();
            let down=delta*Vec3::NEG_Y;
            let start=position(world[ankle]);
            let heel=start+down*(position(rest).y-self.ground_y).max(0.);
            let tip=toe.map_or(heel.y,|i|{
                let clearance=if self.parents[i]==Some(ankle) {
                    (rest.transform_point3(self.rest[i].t).y-self.ground_y).max(0.)
                } else {0.};
                position(world[i]).y-clearance
            });
            let lift=(self.ground_y-heel.y.min(tip)).clamp(0.,0.26)*weight;
            if lift<=0.0005 {continue;}
            let pole=delta*Vec3::Z;
            self.solve_end_pole(local,world,chain,start+Vec3::Y*lift,pole,(lift/0.09).min(0.65));
            world_delta(self,local,world,ankle,turn*super::hands::rotation(world[ankle]).inverse());
            self.world_into(local,world);
        }
    }

    /// Ankle and toes of each foot in the space the model is drawn in, with the length of the leg.
    pub(super) fn foot_segments(&self, world: &[Mat4]) -> [Option<(Vec3, Vec3, f32)>; 2] {
        let normalize = |p: Vec3| (p - self.center) * self.scale;
        [0, 1].map(|side| {
            let ([thigh, knee, ankle], toes) = self.foot_chain(side)?;
            let (thigh, knee, ankle) = (position(world[thigh]), position(world[knee]), position(world[ankle]));
            let toes = toes.map_or(ankle + Vec3::new(0., -0.02, 0.09), |b| position(world[b]));
            let length = thigh.distance(knee) + knee.distance(ankle);
            (length > 1e-5 && toes.distance_squared(ankle) > 1e-10)
                .then(|| (normalize(ankle), normalize(toes), length * self.scale))
        })
    }

    /// Turns the thigh and the shin of `chain` so that the ankle comes to `ankle`.
    /// The knee opens towards `pole`. The foot keeps its angle to the shin.
    pub(super) fn place_ankle(&self, local: &mut [Trs], world: &mut Vec<Mat4>, chain: [usize; 3], ankle: Vec3, pole: Vec3) {
        let [thigh, knee, foot] = chain;
        let hip = position(world[thigh]);
        let upper = hip.distance(position(world[knee]));
        let lower = position(world[knee]).distance(position(world[foot]));
        if upper < 1e-5 || lower < 1e-5 {
            return;
        }
        let closed = (upper * upper + lower * lower - 2. * upper * lower * KNEE_CLOSED.to_radians().cos())
            .max(0.)
            .sqrt();
        let Some(along) = (ankle - hip).try_normalize() else { return };
        let max_reach = (upper + lower) * 0.999;
        let min_reach = closed.min(max_reach).max(1e-5);
        let reach = hip.distance(ankle).clamp(min_reach, max_reach);
        let ankle = hip + along * reach;
        let run = (upper * upper - lower * lower + reach * reach) / (2. * reach);
        let rise = (upper * upper - run * run).max(0.).sqrt();
        let side = (pole - along * pole.dot(along)).try_normalize().unwrap_or_else(|| along.any_orthonormal_vector());
        let bend = hip + along * run + side * rise;
        // The thigh swings to the knee.
        if let (Some(from), Some(to)) = ((position(world[knee]) - hip).try_normalize(), (bend - hip).try_normalize()) {
            world_delta(self, local, world, thigh, Quat::from_rotation_arc(from, to));
            *world = self.world(local);
        }
        // Then it turns about its length until the shin can reach the ankle by folding alone.
        let axis = (position(world[knee]) - hip).try_normalize().unwrap_or(along);
        let across = |v: Vec3| v - axis * v.dot(axis);
        let now = across(position(world[foot]) - position(world[knee]));
        let wanted = across(ankle - position(world[knee]));
        if now.length() > upper * 0.02 && wanted.length() > upper * 0.02 {
            let angle = now.angle_between(wanted) * now.cross(wanted).dot(axis).signum();
            let limit = TWIST.to_radians();
            world_delta(self, local, world, thigh, Quat::from_axis_angle(axis, angle.clamp(-limit, limit)));
            *world = self.world(local);
        }
        let joint = position(world[knee]);
        if let (Some(from), Some(to)) = ((position(world[foot]) - joint).try_normalize(), (ankle - joint).try_normalize()) {
            world_delta(self, local, world, knee, Quat::from_rotation_arc(from, to));
            *world = self.world(local);
        }
    }

    /// Standing on one leg: the trunk leans over it and the arms spread, the wider the higher
    /// the other foot is. `outward` points to the side of the raised leg.
    fn keep_balance(&self, local: &mut [Trs], world: &mut Vec<Mat4>, side: usize, outward: Vec3, forward: Vec3, amount: f32) {
        if amount <= 0. {
            return;
        }
        let up = Vec3::Y;
        // A turn about `axis` that carries `from` towards `to`.
        let towards = |axis: Vec3, from: Vec3, to: Vec3, angle: f32| {
            Quat::from_axis_angle(axis, angle * axis.cross(from).dot(to).signum())
        };
        for (bone, degrees) in LEAN {
            if let Some(&bone) = self.bones.get(bone) {
                world_delta(self, local, world, bone, towards(forward, up, -outward, degrees.to_radians() * amount));
                *world = self.world(local);
            }
        }
        for (arm, names) in ARMS.iter().enumerate() {
            let [Some(&upper), Some(&lower), Some(&hand)] = names.map(|name| self.bones.get(name)) else { continue };
            let away = if arm == side { outward } else { -outward };
            let Some(hanging) = (position(world[lower]) - position(world[upper])).try_normalize() else { continue };
            let raised = hanging.angle_between(-up);
            let room = ((90. - BELOW_LEVEL).to_radians() - raised).max(0.);
            let spread = (SPREAD[usize::from(arm != side)].to_radians() * amount).min(room);
            world_delta(self, local, world, upper, towards(forward, hanging, away, spread));
            *world = self.world(local);
            let Some(forearm) = (position(world[hand]) - position(world[lower])).try_normalize() else { continue };
            let Some(hinge) = forearm.cross(forward).try_normalize() else { continue };
            world_delta(self, local, world, lower, towards(hinge, forearm, forward, ELBOW.to_radians() * amount));
            *world = self.world(local);
        }
    }

    pub(super) fn lift_foot(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        grip: FootGrip,
        target: Vec3,
    ) {
        let side = usize::from(grip.target == Target::RightFoot);
        let (Some((raised, raised_toes)), Some((support, support_toes)), Some(&pelvis)) =
            (self.foot_chain(side), self.foot_chain(1 - side), self.bones.get("hips"))
        else {
            return;
        };
        let engage = smooth(grip.engage);
        if engage <= 0. || self.scale <= 0. {
            return;
        }
        let planted = position(world[support[2]]);
        let ground = position(world[raised[2]]).y.min(planted.y);
        let leg = position(world[raised[0]]).distance(position(world[raised[1]]))
            + position(world[raised[1]]).distance(position(world[raised[2]]));
        // The body's own directions: up, out to the side of the raised leg and forwards.
        let up = Vec3::Y;
        let flat = |v: Vec3| (v - up * v.dot(up)).try_normalize();
        let Some(outward) = flat(position(world[raised[0]]) - position(world[support[0]])) else { return };
        let toes = support_toes.and_then(|b| flat(position(world[b]) - position(world[support[2]])));
        let forward = toes
            .and_then(|toes| (toes - outward * toes.dot(outward)).try_normalize())
            .unwrap_or_else(|| if side == 0 { up.cross(outward) } else { outward.cross(up) });
        // Where the hand wants the point of the foot it took.
        let raised_tip = raised_toes
            .map_or(position(world[raised[2]]) + forward * 0.09, |b| position(world[b]));
        let held = position(world[raised[2]]).lerp(raised_tip, grip.fraction.clamp(0., 1.));
        let mut goal = held.lerp(target / self.scale + self.center, engage);
        goal.y = goal.y.max(ground);
        // The hips lean over the standing foot as the other one leaves the ground.
        let height = ((goal.y - ground) / (leg * 0.5).max(1e-5)).clamp(0., 1.);
        let lean = -outward * (SHIFT / self.scale) * smooth(height) * engage;
        let parent = self.parents[pelvis].map_or(self.basis, |p| world[p]);
        local[pelvis].t += parent.inverse().transform_vector3(lean);
        *world = self.world(local);
        self.place_ankle(local, world, support, planted, forward);
        // The foot turns with the shin, so its offset from the ankle settles in a couple of rounds.
        for _ in 0..2 {
            let ankle_now = position(world[raised[2]]);
            let tip_now = raised_toes.map_or(ankle_now + forward * 0.09, |b| position(world[b]));
            let offset = ankle_now.lerp(tip_now, grip.fraction.clamp(0., 1.)) - ankle_now;
            let hip = position(world[raised[0]]);
            let wanted = goal - offset - hip;
            let Some(mut along) = wanted.try_normalize() else { return };
            // Keep the thigh inside what a hip allows.
            let (x, y, z) = (along.dot(outward), along.dot(up), along.dot(forward));
            let tilt = (-y).clamp(-1., 1.).acos();
            let level = Vec3::new(x, 0., z).try_normalize().unwrap_or(Vec3::Z);
            let widest = (if level.x >= 0. { OUTWARD } else { INWARD } * level.x * level.x
                + if level.z >= 0. { FORWARD } else { BACKWARD } * level.z * level.z)
                .to_radians();
            if tilt > widest {
                along = -up * widest.cos() + (outward * level.x + forward * level.z) * widest.sin();
            }
            // A knee points ahead; under a leg raised to the front it points up.
            let pole = forward + up * 2. * along.dot(forward).max(0.);
            self.place_ankle(local, world, raised, hip + along * wanted.length(), pole);
        }
        self.keep_balance(local, world, side, outward, forward, smooth(height) * engage);
    }
}
