use super::{Anchor,Pose,Room,Quat,Vec3,vec3,flat};
use super::super::{Mat4,Model,Object,walk::Resident,interior::{palm_frame,wrist_frame}};
use crate::ui::interactions::Source;
use crate::Target;

/// A body frame is captured at acceptance. Looking around changes the view
/// matrix, never the shoulder the other participant is leaning on.
pub(super) struct Player {
    hips:Vec3,
    body:Quat,
    legs:Quat,
    size:f32,
    seated:bool,
    lying:bool,
}

impl Player {
    pub fn capture(room:&Room)->Self {
        if let Some(seat)=room.seat {
            let at=room.body_pose();
            let height=match seat {Object::Bed=>0.72,Object::Sofa=>0.583,Object::Bath=>0.712,
                Object::DiningChair(_)=>super::super::dining::HIP_HEIGHT,_=>0.608};
            let yaw=Quat::from_mat4(&at);
            let tilt=if seat==Object::Bath {room.tub_tilt()} else {1.48*room.recline};
            return Self {hips:at.transform_point3(Vec3::Y*height),
                body:yaw*Quat::from_rotation_x(tilt),legs:yaw,
                size:1.,seated:true,lying:room.recline>0.95};
        }
        let size=(room.eye.y/1.58).clamp(0.68,1.35);
        let body=Quat::from_rotation_y(room.yaw);
        Self {hips:room.eye-body*vec3(0.,0.675,-0.062)*size,body,legs:body,
            size,seated:false,lying:false}
    }

    fn point(&self,key:&str)->Vec3 {
        let s=if key.starts_with("left") {-1.} else {1.};
        let lower=key.ends_with("Knee") || key.ends_with("Foot");
        let p=match key {
            "head"=>vec3(0.,0.654,-0.062),
            "neck"=>vec3(0.,0.55,-0.018),
            "chest"=>vec3(0.,0.37,-0.113),
            "leftShoulder"|"rightShoulder"=>vec3(s*0.191,0.495,0.),
            "leftElbow"|"rightElbow"=>vec3(s*0.235,0.208,-0.096),
            "leftHand"|"rightHand"=>if self.seated {vec3(s*0.15,0.085,-0.262)}
                else {vec3(s*0.214,0.246,-0.395)},
            "leftKnee"|"rightKnee"=>if self.lying {vec3(s*0.129,0.076,-0.412)}
                else if self.seated {vec3(s*0.13,-0.105,-0.403)} else {vec3(s*0.104,-0.421,-0.022)},
            "leftFoot"|"rightFoot"=>if self.lying {vec3(s*0.136,0.046,-0.875)}
                else if self.seated {vec3(s*0.132,0.066-self.hips.y,-0.469)}
                else {vec3(s*0.124,-0.823,-0.05)},
            _=>Vec3::ZERO,
        };
        self.hips+(if lower {self.legs} else {self.body})*p*self.size
    }

    pub fn resolve(&self,resident:&Resident,anchor:Anchor,pose:&mut Pose) {
        let support=resident.support();
        let facing=Quat::from_rotation_y(resident.yaw);
        let (pivot,rotation)=support.map_or(
            (resident.position+Vec3::Y*resident.dimensions[0],facing),|s|(s.pivot,s.rotation()));
        let inverse=rotation.inverse();
        let seat=match anchor {
            Anchor::Chair=>self.hips-Vec3::Y*0.09,
            Anchor::Player=>self.hips,
            Anchor::Floor=>resident.position,
            _=>pivot-Vec3::Y*0.105,
        };
        for c in &mut pose.contacts {
            let hand=matches!(c.source,Source::PlayerLeft|Source::PlayerRight);
            if c.target.starts_with("companion.") {continue;}
            let (point,basis)=if let Some(part)=c.target.strip_prefix("player.") {
                let point=match part {
                    "nearShoulder"|"nearKnee"=>{
                        let (a,b)=if part=="nearShoulder" {("leftShoulder","rightShoulder")} else {("leftKnee","rightKnee")};
                        let (left,right)=(self.point(a),self.point(b));
                        if left.distance_squared(pivot)<right.distance_squared(pivot) {left} else {right}
                    }
                    _=>self.point(part),
                };
                (point,if part.ends_with("Knee") || part.ends_with("Foot") {self.legs} else {self.body})
            } else if c.target=="anchor.floor" {
                (flat(pivot),facing)
            } else {
                (seat,if matches!(anchor,Anchor::Player|Anchor::Chair) {self.body}
                    else {Quat::from_rotation_y(support.map_or(resident.yaw,|s|s.yaw))})
            };
            // Both participants use the same furniture frame. Player hands
            // render in room space, rig contacts in the companion's frame.
            let world=point+basis*Vec3::from(c.offset);
            let turn=basis*Quat::from_array(c.rotation).normalize();
            c.offset=(if hand {world} else {inverse*(world-pivot)}).to_array();
            c.rotation=(if hand {turn} else {inverse*turn}).normalize().to_array();
        }
    }
}

impl Room {
    pub(in crate::ui::game) fn scene_hands(&self,m:&Model,transform:Mat4)->Option<([Mat4;2],[f32;2])> {
        let c=&self.interactions;
        let a=c.active.as_ref()?;
        let frame=c.frame.as_ref()?;
        let player=&a.player;
        let mut hands=[Mat4::IDENTITY;2];
        let mut weights=[0.;2];
        // A crossfade can temporarily have two different targets for one
        // palm. Keep its reach and opacity while moving between the targets.
        let reach=[Source::PlayerRight,Source::PlayerLeft].map(|s|frame.contacts.iter()
            .filter(|c|c.source==s).map(|c|c.position_weight).sum::<f32>().clamp(0.,1.));
        let at=|key|m.anchor(key).map(|p|transform.transform_point3(p));
        let orientation=self.avatar_rotation(0.);
        for goal in &frame.contacts {
            let (i,side,name)=match goal.source {
                Source::PlayerLeft=>(1,-1.,"leftHand"),Source::PlayerRight=>(0,1.,"rightHand"),_=>continue,
            };
            if goal.position_weight<=0. {continue;}
            let mut basis=orientation;
            let mut surface=None;
            let target=match goal.target.as_str() {
                "companion.head"=>at(Target::Head)?,
                "companion.leftHand"=>at(Target::LeftHand)?,
                "companion.rightHand"=>at(Target::RightHand)?,
                "companion.leftFoot"=>at(Target::LeftFoot)?,
                "companion.rightFoot"=>at(Target::RightFoot)?,
                "companion.chest"|"companion.back"=>{
                    let (hips,head)=(at(Target::Backside)?,at(Target::Head)?);
                    let up=(head-hips).try_normalize().unwrap_or(orientation*Vec3::Y);
                    basis=palm_frame(up,orientation*Vec3::Z);
                    let front=basis*Vec3::Z;
                    surface=Some(if goal.target=="companion.back" {-front} else {front});
                    goal.torso(hips,head,front)
                }
                "companion.hips"=>at(Target::Backside)?,
                "anchor.floor"|"anchor.origin"=>{basis=Quat::IDENTITY;Vec3::ZERO}
                _=>continue,
            }+basis*Vec3::from(goal.offset);
            let start=player.point(name);
            let shoulder=player.point(if i==1 {"leftShoulder"} else {"rightShoulder"});
            let limited=shoulder+(target-shoulder).clamp_length_max(0.72*player.size);
            let weight=reach[i];
            let mut center=start.lerp(limited,weight)+player.body*Vec3::X*side*(0.092*(weight*std::f32::consts::PI).sin());
            let relaxed=wrist_frame(shoulder-start,player.body*Vec3::Y);
            let aim=if let Some(normal)=surface {
                // On the near side the fingers face up. A hug reaches around
                // the far side, with the wrists outside and fingers inward.
                let near=(normal.dot(player.body*Vec3::Z)*0.5+0.5).clamp(0.,1.);
                let outside=player.body*Vec3::X*side;
                let wrist=outside*(1.-0.64*near)-basis*Vec3::Y*(0.15+0.85*near);
                palm_frame(normal,wrist)
            } else {
                wrist_frame(shoulder-center,player.body*Vec3::Y)
            };
            let authored=basis*Quat::from_array(goal.rotation).normalize();
            let mut rotation=relaxed.slerp(aim,super::super::smooth((weight/0.85).min(1.)))
                .slerp(authored,(goal.rotation_weight*weight/goal.position_weight).clamp(0.,1.));
            let scale=vec3(side,1.,1.);
            let pad=vec3(0.022,-0.018,0.077);
            if weights[i]>0. {
                let share=goal.position_weight/(weights[i]+goal.position_weight);
                center=hands[i].transform_point3(pad).lerp(center,share);
                let from=Quat::from_mat4(&(hands[i]*Mat4::from_scale(scale)));
                rotation=from.slerp(rotation,share).normalize();
            }
            hands[i]=Mat4::from_scale_rotation_translation(scale,rotation,center-rotation*(scale*pad));
            weights[i]=(weights[i]+goal.position_weight).min(1.);
        }
        // A manual stroke takes over just the near palm. Undo its mirror before
        // interpolating rotations, then hand the wrist back to the hug on release.
        if let Some(hand)=self.hand.as_ref().filter(|h|h.brushing()) {
            let (manual,[_,amount,_,side])=hand.pose(self);
            let i=usize::from(side<0.);
            let scale=vec3(side,1.,1.);
            let mirror=Mat4::from_scale(scale);
            let from=if weights[i]>0. {hands[i]} else {manual};
            let rotation=Quat::from_mat4(&(from*mirror)).slerp(Quat::from_mat4(&(manual*mirror)),amount);
            let pad=vec3(0.022,-0.018,0.077);
            let point=from.transform_point3(pad).lerp(manual.transform_point3(pad),amount)
                -rotation*(pad*scale);
            hands[i]=Mat4::from_scale_rotation_translation(scale,rotation,point);
            weights[i]+=amount*(1.-weights[i]);
        }
        (weights[0]>0.001 || weights[1]>0.001).then_some((hands,weights))
    }
}
