//! The scene layer shares the humanoid rest basis with dance playback. All
//! goals from the apartment are already expressed relative to the bind pelvis.
use super::{Rig,Trs,hands::{rotation,world_delta}};
use crate::ui::interactions::{Anchor,Contact,Pose,Scene,Source,Stance};
use glam::{Mat4,Quat,Vec3};

fn chain(source:Source)->Option<[&'static str;3]> {
    use Source::*;
    Some(match source {
        LeftHand|LeftElbow=>["leftUpperArm","leftLowerArm","leftHand"],
        RightHand|RightElbow=>["rightUpperArm","rightLowerArm","rightHand"],
        LeftFoot=>["leftUpperLeg","leftLowerLeg","leftFoot"],
        RightFoot=>["rightUpperLeg","rightLowerLeg","rightFoot"],
        _=>return None,
    })
}

fn bounded(delta:Quat,weight:f32,limit:f32)->Quat {
    let (axis,angle)=if delta.w<0. {(-delta).to_axis_angle()} else {delta.to_axis_angle()};
    Quat::from_axis_angle(axis,weight.clamp(0.,1.)*angle.min(limit))
}

impl Rig {
    pub(in crate::ui) fn supports_scene(&self,scene:&Scene)->bool {
        let has=|k:&str|self.bones.contains_key(k);
        if scene.states.values().any(|s|matches!(s.stance,Some(Stance::Crouch|Stance::Kneel)))
            && (self.rest_ankles.iter().any(Option::is_none) ||
                [Source::LeftFoot,Source::RightFoot].into_iter()
                    .any(|foot|chain(foot).is_none_or(|leg|!leg.into_iter().all(has)))) {return false;}
        if !matches!(scene.anchor,Anchor::Touch|Anchor::Floor) && self.rest_ankles.iter().any(Option::is_none) {
            return false;
        }
        if !has("hips") || !scene.requires.iter().all(|n|has(n))
            || scene.states.values().filter_map(|s|s.clip.as_ref()).any(|clip|!clip.compatible(self)) {return false;}
        scene.states.values().flat_map(|s|&s.contacts).all(|c|{
            if let Some(names)=chain(c.source) {
                return names.into_iter().all(has) && (c.target!="companion.chest" || has("head"));
            }
            match c.source {
                Source::NearHand=>[Source::LeftHand,Source::RightHand].into_iter()
                    .all(|hand|chain(hand).is_some_and(|arm|arm.into_iter().all(has))),
                Source::Head|Source::Mouth=>has("head") && (has("neck") || has("spine")),
                Source::PlayerLeft|Source::PlayerRight=>match c.target.as_str() {
                    "companion.head"|"companion.back"|"companion.chest"=>has("head"),
                    _=>c.target.strip_prefix("companion.").is_none_or(has),
                },
                _=>true,
            }
        })
    }

    pub(super) fn apply_interaction(&self,local:&mut [Trs],world:&mut Vec<Mat4>,pose:&Pose) {
        let Some(&hips)=self.bones.get("hips") else {return};
        self.floor_pose(local,world,pose.crouch,pose.kneel);
        let support=pose.crouch+pose.kneel;
        debug_assert!((0.0..=1.0001).contains(&support));
        // Even a full-body Humanoid clip carries leg tracks. Preserve the
        // selected floor support, then allow explicit contacts to refine it.
        let planted=(support>0.).then(||(local[hips],super::leg::LEGS.map(|leg|
            leg.map(|key|self.bones.get(key).map(|&i|(i,local[i]))))));
        let mut shift=pose.hips*self.room_dimensions()[0];
        if let (Some(([now,first],weight,mask)),Some((solver,nodes)))=(&pose.human,&self.humanoid) {
            let (body,start)=(solver.solve(now),solver.solve(first));
            for (turn,node) in body.turns.iter().zip(nodes) {
                if let (Some(q),Some(i))=(turn,*node) {
                    let delta=Quat::from_xyzw(q.x,-q.y,-q.z,q.w);
                    let basis=self.rest_rotations[i];
                    let target=(self.rest[i].r*basis.inverse()*delta*basis).normalize();
                    local[i].r=local[i].r.slerp(target,weight.clamp(0.,1.)).normalize();
                }
            }
            shift+=(body.hips-start.hips)*Vec3::new(-1.,1.,1.) * *mask * *weight;
        }
        for (bone,&(delta,w)) in &pose.rotations {
            let Some(i)=self.motion_node(bone) else {continue};
            let basis=self.rest_rotations[i];
            let to=(self.rest[i].r*basis.inverse()*delta*basis).normalize();
            local[i].r=local[i].r.slerp(to,w.clamp(0.,1.)).normalize();
        }
        self.turn_root(local,hips,pose.root_turn);
        if !pose.translations.is_empty() {
            self.world_into(&self.rest,world);
            self.translation_layer(local,world,&pose.translations);
        }
        if let Some((base,legs))=planted {
            let weight=support.min(1.);
            for (i,locked) in std::iter::once((hips,base)).chain(legs.into_iter().flatten().flatten()) {
                local[i].t=local[i].t.lerp(locked.t,weight);
                local[i].r=local[i].r.slerp(locked.r,weight).normalize();
            }
            shift*=1.-weight;
        }
        self.world_into(local,world);
        // Hips are a local displacement, never a contribution to path following.
        let current=world[hips].w_axis.truncate();
        for c in pose.contacts.iter().filter(|c|c.source==Source::Hips) {
            let target=self.middle()+Vec3::from(c.offset);
            shift+=(target-current-shift).clamp_length_max(0.19)*c.position_weight;
            let turn=Quat::from_array(c.rotation).normalize()*self.rest_rotations[hips];
            world_delta(self,local,world,hips,bounded(turn*rotation(world[hips]).inverse(),c.rotation_weight,0.65));
        }
        let inverse=self.parents[hips].map_or(self.basis,|i|world[i]).inverse();
        local[hips].t+=inverse.transform_vector3(shift);
        self.world_into(local,world);
        self.clip_ground(local,world,pose.foot_ik.max(pose.kneel));
        // A torso correction moves the shoulders. Solve the arms only after it.
        for c in pose.contacts.iter().filter(|c|matches!(c.source,Source::Head|Source::Mouth)) {
            let Some(&head)=self.bones.get("head") else {continue};
            let goal=self.middle()+Vec3::from(c.offset);
            // A facial landmark moves with the head, not with the target frame.
            let tip=if c.source==Source::Mouth {
                c.source_offset.map(Vec3::from).unwrap_or_else(||Vec3::new(0.,0.055,0.16)*self.rest_torso)
            } else {Vec3::ZERO};
            for (bone,limit) in [("spine",0.24),("chest",0.23),("neck",0.34)] {
                let Some(&i)=self.bones.get(bone) else {continue};
                let pivot=world[i].w_axis.truncate();
                let from=world[head].w_axis.truncate()-pivot+
                    rotation(world[head])*self.rest_rotations[head].inverse()*tip;
                let to=goal-pivot;
                if let (Some(a),Some(b))=(from.try_normalize(),to.try_normalize()) {
                    let delta=bounded(Quat::from_rotation_arc(a,b),c.position_weight,limit);
                    world_delta(self,local,world,i,delta);
                    self.world_into(local,world);
                }
            }
            let turn=Quat::from_array(c.rotation).normalize()*self.rest_rotations[head];
            world_delta(self,local,world,head,bounded(turn*rotation(world[head]).inverse(),c.rotation_weight,0.68));
            self.world_into(local,world);
        }
        for c in &pose.contacts {
            if let Some(names)=chain(c.source) {self.scene_limb(local,world,c,names);}
        }
        if pose.grip>0. {
            for hand in &self.hands {hand.soft_grip(self,local,pose.grip,0.56);}
            self.world_into(local,world);
        }
        if pose.look.length_squared()>0. {
            for bone in ["leftEye","rightEye"] {
                if pose.rotations.contains_key(bone) {continue;}
                let Some(&i)=self.bones.get(bone) else {continue;};
                let yaw=(pose.look.x*0.3).clamp(-self.eye_limits[0],self.eye_limits[0]);
                let pitch=(pose.look.y*0.22).clamp(-self.eye_limits[2],self.eye_limits[1]);
                let basis=self.rest_rotations[i];
                local[i].r=(self.rest[i].r*basis.inverse()*Quat::from_rotation_y(yaw)
                    *Quat::from_rotation_x(-pitch)*basis).normalize();
            }
            self.world_into(local,world);
        }
    }

    fn scene_limb(&self,local:&mut [Trs],world:&mut Vec<Mat4>,c:&Contact,names:[&str;3]) {
        use Source::*;
        let [Some(a),Some(b),Some(d)]=names.map(|name|self.bones.get(name).copied()) else {return};
        let [base,mid,end]=[a,b,d].map(|n|world[n].w_axis.truncate());
        let origin=if c.target=="companion.chest" {
            let [Some(&hips),Some(&head)]=["hips","head"].map(|k|self.bones.get(k)) else {return;};
            c.torso(world[hips].w_axis.truncate(),world[head].w_axis.truncate(),Vec3::Z)
        } else {self.middle()};
        let mut target=origin+Vec3::from(c.offset);
        let turn=Quat::from_array(c.rotation).normalize();
        if matches!(c.source,LeftElbow|RightElbow) {
            if let (Some(from),Some(to))=((mid-base).try_normalize(),(target-base).try_normalize()) {
                world_delta(self,local,world,a,bounded(Quat::from_rotation_arc(from,to),c.position_weight,1.34));
                self.world_into(local,world);
            }
            let delta=turn*self.rest_rotations[b]*rotation(world[b]).inverse();
            world_delta(self,local,world,b,bounded(delta,c.rotation_weight,0.55));
            self.world_into(local,world);
            return;
        }
        let foot=matches!(c.source,LeftFoot|RightFoot);
        let left=matches!(c.source,LeftFoot|LeftHand);
        if foot && c.target=="anchor.floor" {
            // A floor marker is the sole contact, whereas the two-link chain
            // ends at the ankle. Keep the model's actual shoe clearance.
            if let Some(ankle)=self.rest_ankles[usize::from(!left)] {
                let up=self.room_pose.and_then(|m|m.relax)
                    .map_or(Vec3::Y,|s|s.rotation().inverse()*Vec3::Y);
                target+=up*(ankle.w_axis.y-self.ground_y).max(0.);
            }
        }
        let side=if left {1.} else {-1.};
        let length=base.distance(mid)+mid.distance(end);
        let distance=base.distance(target);
        // Reject extreme targets softly without straightening the joint to 180 degrees.
        let excess=(distance-length).max(0.);
        let w=c.position_weight*(1.-(excess/(length*0.65).max(0.08)).clamp(0.,1.));
        let pole=c.pole.map(Vec3::from).unwrap_or_else(||if foot {Vec3::new(side*0.06,0.1,1.)}
            else {Vec3::new(side*0.67,-0.73,-0.43)});
        if w>0.0001 {
            let to=base+(target-base).clamp_length_max(length*0.996);
            self.solve_end_pole(local,world,[a,b,d],end.lerp(to,w),pole,w);
        }
        if c.rotation_weight>0. {
            if !foot {
                let name=if left {"left"} else {"right"};
                if let Some(hand)=self.hands.iter().find(|h|h.side==name) {
                    if hand.orient(self,local,world,turn*Vec3::Z,turn*Vec3::NEG_Y,c.rotation_weight) {return;}
                }
            }
            let delta=turn*self.rest_rotations[d]*rotation(world[d]).inverse();
            world_delta(self,local,world,d,bounded(delta,c.rotation_weight,1.23));
            self.world_into(local,world);
        }
    }
}
