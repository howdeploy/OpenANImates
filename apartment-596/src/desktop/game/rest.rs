//! An invitation reserves a place, not a teleport. Walk to the aisle, turn,
//! sit on the edge and only then swing the legs onto the cushion or into water.
use super::{Action, Mat4, Model, Object, Room, Vec3, Quat, navigation::Floor, russian, smooth, vec3};
use super::super::rig::RelaxPose;
use super::furniture::{BED_FRAME,SOFA,BATH};
use std::f32::consts::FRAC_PI_2;

pub(super) const RIM:Vec3=vec3(BATH.x-0.407,0.,BATH.z+0.249);
pub(super) const TUB:Vec3=vec3(BATH.x,0.,BATH.z+0.377);
const GUEST_RIM:Vec3=vec3(RIM.x,0.,BATH.z-0.119);
pub(super) const TOILET:Vec3=vec3(5.148,0.,5.094);
pub(super) const SOFA_HIPS:Vec3=vec3(SOFA.x+0.045,0.,SOFA.z+0.17);

#[derive(Clone,Copy)]
pub(super) struct Rest {
    pub kind:Action,
    pub progress:f32,
    pub leaving:bool,
    pub recline:f32,
    pub covered:bool,
    pub blanket:f32,
    feet_down:bool,
    edge:Vec3,
    side:f32,
    change_side:Option<f32>,
    heading:f32,
    wait:f32,
}

fn interval(t:f32,a:f32,b:f32)->f32 { smooth(((t-a)/(b-a)).clamp(0.,1.)) }

// Both rigs turn on the rim, push off, then lower their weight inside the bowl.
fn turn_on_rim(t:f32)->f32 { interval(t,0.15,0.67) }
fn rim_transfer(t:f32)->f32 { ((t-0.327)/0.673).clamp(0.,1.) }

fn cross_rim(t:f32,travel:Vec3)->Vec3 {
    let push=interval(t,0.40,0.78);
    let drop=interval(t,0.70,0.97);
    travel*push+Vec3::Y*(0.032*(std::f32::consts::PI*push).sin()-0.48*drop)
}

impl Rest {
    pub fn bath(self)->bool { self.kind==Action::InviteBath }
    pub fn tandem(self)->bool { self.bath() && self.side<0. && self.change_side.is_none() }
    pub fn sofa(self)->bool { matches!(self.kind,Action::OnShoulder|Action::AtFeet|Action::Lie) }
    fn aisle(self)->Vec3 {
        self.edge+Vec3::X*if self.bath() { -0.49 } else { 0.585 }
    }

    pub fn blanket_pressure(self)->f32 {
        if self.kind==Action::OnShoulder {self.side*interval(self.progress,0.63,1.)} else {0.}
    }

}

// One placement for the mesh, virtual contacts, navigation volume and rig.
// Measurements come from the bind pose, never from a head already bent by IK.
impl super::walk::Resident {
    pub fn support(&self)->Option<RelaxPose> {
        let [height,head]=self.dimensions;
        let bed=self.bed>0.;
        let together=!bed && self.rest.is_some_and(|s|s.kind==Action::Lie);
        let feet_down=!bed && self.rest.is_some_and(|s|s.feet_down);
        let (t,edge,bath,feet,shoulder)=if bed {
            (self.bed,vec3(super::COMPANION_HIPS.x,2.*BED_FRAME.y+0.094,BED_FRAME.z-0.961),false,0.,0.)
        } else {
            let slot=self.rest.filter(|s|s.progress>0.)?;
            (slot.progress,slot.edge+Vec3::Y*if slot.bath() {2.*BATH.y+0.108} else {SOFA.y+0.022},slot.bath(),
                if together {-1.} else if slot.kind==Action::AtFeet {slot.side} else {0.},
                if slot.kind==Action::OnShoulder {slot.side} else {0.})
        };
        let sit=interval(t,0.092,0.32);
        let transfer=rim_transfer(t);
        let swing=if bath { turn_on_rim(transfer) } else { interval(t,0.37,0.73) };
        let lean=if bath {interval(transfer,0.73,0.98)} else {interval(t,if bed {0.64} else {0.56},0.968)};
        let bath_turn=self.rest.filter(|s|bath && s.bath()).map_or(0.,|s|s.side);
        let check=if bed {1.} else {self.rest.map_or(1.,|s|s.side)};
        let recline=self.rest.map_or(0.,|s|smooth(s.recline));
        let yaw=self.yaw+FRAC_PI_2*swing*(bath_turn-feet);
        let tilt=if bed {-1.49} else if bath_turn>0. {-0.55} else if bath {0.075-0.545*recline}
            else if together {-1.46} else if feet!=0. {-1.39} else {-0.095};
        // Test the support with one foot before transferring the hips. Reverse
        // this same path when rising, including the cushion compression.
        let load=interval(t,0.,0.08)-interval(t,0.08,0.19);
        let mut pivot=self.position.lerp(edge,0.27*interval(t,0.021,0.16)+0.73*interval(t,0.113,0.32));
        pivot+=Quat::from_rotation_y(self.yaw)*Vec3::X*(check*0.025*load);
        pivot.y=height+(edge.y-height)*sit-0.012*load
            -0.017*(interval(t,0.26,0.32)-interval(t,0.32,0.39));
        if bed {
            // Shift weight to the palms twice rather than sliding a metre on a mattress.
            let first=interval(t,0.36,0.60);
            let second=interval(t,0.59,0.84);
            pivot.z+=(BED_FRAME.z+0.775-head-edge.z)*(0.47*first+0.53*second);
            pivot.x+=0.032*((first*3.141593).sin()-(second*3.141593).sin());
            pivot.y+=0.024*((first*3.141593).sin()+(second*3.141593).sin())+0.01*lean;
        } else if bath {
            // Slide back between the player's knees only once both are seated.
            let facing=bath_turn>0.;
            let z=if facing { -(0.767-0.523*head).clamp(0.295,0.407) } else { -0.162+0.238*recline };
            let x=if facing {BATH.x-0.037} else {BATH.x};
            pivot+=cross_rim(transfer,vec3(x,0.,BATH.z+z)-GUEST_RIM);
        } else {
            let mut end=if together {vec3(SOFA.x+0.455,SOFA.y+0.04,SOFA_HIPS.z)}
                else if feet!=0. {vec3(SOFA.x+0.393,SOFA.y+0.03,edge.z+feet*(head*0.977-0.618))}
                else {vec3(SOFA.x+0.204,SOFA.y+0.013,edge.z+shoulder*(head*0.47-0.295))};
            if feet_down {
                end.x=SOFA.x+0.505;
                end.y=SOFA.y+0.012;
            }
            pivot+=(end-edge)*swing;
        }
        let local=Quat::from_rotation_y(-yaw);
        let aisle=local*(self.position-pivot);
        let rim=local*(GUEST_RIM+Vec3::Y*(2.*BATH.y+0.035)-pivot);
        let roll=if feet_down {-feet*0.26} else {-shoulder*0.49};
        let sink=if bath {0.} else {0.012*(interval(t,0.79,0.94)-interval(t,0.94,1.))};
        pivot.y-=sink;
        Some(RelaxPose {time:t,bed,together,feet_down,pivot,yaw,aisle,sit,swing,tilt:tilt*lean,
            check,ground:0.018*super::walk::rug(self.position),
            blanket:self.rest.map_or(0.,|s|smooth(s.blanket)),
            roll:roll*lean,bath,bath_turn,transfer,rim,feet})
    }
}

impl Room {
    pub(super) fn tub_pivot(&self)->Vec3 {
        RIM+cross_rim(self.water.soak,TUB-RIM)
    }

    pub(super) fn tub_turn(&self)->f32 {
        turn_on_rim(self.water.soak)
    }

    pub(super) fn tub_tilt(&self)->f32 {
        let t=self.water.soak;
        let pair=self.resident.rest.filter(|s|s.bath()).map_or(0.,|s|interval(s.progress,0.22,0.62));
        (0.76-0.43*pair)*interval(t,0.75,1.)-0.15*(interval(t,0.,0.22)-interval(t,0.48,0.74))
    }

    pub(in crate::ui) fn bathing(&self)->bool {
        self.resident.rest.is_some_and(|s|s.bath() && (s.progress>=0.88 || s.change_side.is_some()))
    }

    pub(in crate::ui) fn bath_requested(&self)->bool {
        self.bathing() || self.resident.rest.is_some_and(|s|s.bath() && !s.leaving)
    }

    pub(super) fn around_bath(&self)->bool {
        self.eye.x>4.06 && self.eye.z>4.66 && self.eye.z<6.93
    }

    pub(super) fn at_fixture(&self,obj:Object)->bool {
        self.seat==Some(obj) || self.motion.as_ref().is_some_and(|m|m.object==obj)
    }

    pub(super) fn can_invite(&self)->bool {
        self.can_lift && self.resident_available()
    }

    pub(super) fn guest_uses_throw(&self)->bool {
        self.resident.rest.is_some_and(|s|s.covered || s.blanket>0.)
    }

    pub(super) fn guest_action(&self)->Option<Action> {
        let slot=self.resident.rest?;
        if self.seat!=Some(Object::Sofa) || !slot.sofa() || slot.leaving || slot.progress<1.
            || self.busy_hand() || self.motion.is_some() {return None;}
        Some(if slot.covered {Action::UncoverGuest} else {Action::CoverGuest})
    }

    // Seven sections from ankle to collar. Each gives the centre, half-width
    // and outward arch of the sheet in room space. No per-vertex CPU skinning.
    pub(super) fn guest_drape(&self,model:&Model,world:Mat4)->[[f32;4];21] {
        let mut rows=[[0.;4];21];
        if !self.guest_uses_throw() {return rows;}
        let Some(pose)=self.resident.support().filter(|s|s.blanket>0.) else {return rows;};
        let at=|p:Vec3|world.transform_point3(p);
        let axis=|v:Vec3|world.transform_vector3(v).normalize_or_zero();
        let (side,up,front)=(axis(Vec3::X),axis(Vec3::Y),axis(Vec3::Z));
        let hips=model.anchor(crate::Target::Backside).map_or(pose.pivot,at);
        let [shoulders,elbows,knees]=model.blanket_joints.map(|pair|pair.map(|p|p.map(at)));
        let mid=|[l,r]:[Vec3;2]| (l+r)*0.5;
        let neck=shoulders.map_or(hips+up*(self.resident.dimensions[1]*0.79),mid);
        let width=|pair:Option<[Vec3;2]>,pad:f32,min:f32|pair.map_or(min,|[l,r]|
            (0.5*l.distance(r)+pad).clamp(min,0.355));
        let chest=width(shoulders,0.105,0.237);
        let arm=width(elbows,0.080,chest);
        let hanging=pose.feet_down || pose.feet==0.;
        let shin=if hanging {Vec3::X} else {Vec3::Y};
        let across=if hanging {Vec3::NEG_Z} else {side};
        let legs=width(knees,0.122,0.245);
        let ankle=match model.feet {
            [Some((l,_,_)),Some((r,_,_))]=>at((l+r)*0.5),
            _ if hanging=>vec3(hips.x+0.48,0.115,hips.z),
            _=>hips-up*self.resident.dimensions[0],
        };
        let knee=knees.map_or_else(|| if hanging {vec3(ankle.x,hips.y,ankle.z)}
            else {hips.lerp(ankle,0.51)},mid);
        let knee_out=(shin+Vec3::Y).normalize();
        let thigh=(across+side).try_normalize().unwrap_or(side);
        let sections=[
            (ankle,across*legs,shin*0.145),
            (ankle.lerp(knee,0.62),across*legs,shin*0.132),
            (knee,across*(legs+0.016),knee_out*0.149),
            (hips.lerp(knee,0.62),thigh*(legs+0.033),Vec3::Y*0.162),
            (hips+Vec3::Y*0.043,side*arm,front*0.199+Vec3::Y*0.057),
            (hips.lerp(neck,0.51),side*arm,front*0.223),
            (neck+up*0.016,side*chest,front*0.143),
        ];
        for (row,(centre,span,rise)) in rows.chunks_exact_mut(3).zip(sections) {
            row.copy_from_slice(&[centre,span,rise].map(|v|v.extend(0.).to_array()));
        }
        rows[0][3]=pose.blanket;
        rows
    }

    // Keep the wheel stable across short-lived gestures. Recheck availability
    // on selection, including after the sit and uncover steps.
    pub(super) fn sofa_choices(&self)->Vec<Action> {
        use Action::*;
        let seated=self.seat==Some(Object::Sofa);
        let mut choices=vec![if seated {WatchTv} else {Sit}];
        if self.has_resident && !self.busy_hand() {
            if self.resident.rest.is_some_and(|s|s.sofa() && !s.leaving) {
                choices.extend(self.guest_action());
                choices.push(AskUp);
            } else {
                choices.push(Lie);
                if self.recline==0. {choices.push(Scene(super::interactions::Command::SofaInvite));}
            }
        }
        if !seated {return choices;}
        if self.recline>0. {
            choices.push(Rest);
        } else {
            for (i,a) in [(1,BlanketLap),(2,BlanketShoulders),(3,BlanketTent)] {
                if self.home.level!=i {choices.push(a);}
            }
            if self.home.level>0 {
                if !self.guest_uses_throw() {choices.push(SwapThrow);}
                choices.push(Uncover);
            }
        }
        choices.push(Stand);
        choices
    }

    pub(super) fn sofa_blocker(&self)->Option<&'static str> {
        let (ru,en)=if self.busy_hand() {
            ("Сначала освободи руки","Free your hands first")
        } else if !self.interactions.recline_rig {
            ("Для отдыха нужна модель с тазом и стопами","Resting requires a rig with hips and feet")
        } else if self.resident.rest.is_some_and(|s|s.bath() && !s.leaving) {
            ("Сначала позови компаньона из ванны","Ask your companion to leave the bath first")
        } else if self.resident.guest.is_some() || !self.interactions.sofa_ready() || self.resident.rest.is_some() || self.resident.bag.is_some()
            || self.apartment.reserved(Object::Resident) || self.carry.is_some() || self.drink.service.is_some() {
            ("Дай компаньону закончить действие","Let your companion finish first")
        } else {return None;};
        Some(if russian() {ru} else {en})
    }

    pub(super) fn resident_available(&self)->bool {
        let r=&self.resident;
        self.has_resident && r.guest.is_none() && r.rest.is_none() && r.bag.is_none() && !r.resting && r.bed==0.
            && !self.apartment.reserved(Object::Resident) && self.carry.is_none()
            && self.drink.service.is_none() && !self.busy_hand()
    }

    pub(super) fn bath_choices(&self,door:bool)->Vec<Action> {
        use Action::*;
        let mut list=Vec::new();
        let here=self.seat==Some(Object::Bath);
        let occupied=self.resident.rest.filter(|s|s.bath());
        if door {
            if self.home.privacy203.locked {
                if self.bath_latch203(){list.extend([Open,Off]);}
                if self.can_bath_reply226(){list.extend([BathWait226,BathDismiss226]);}
                return list;
            }
            list.push(if self.home.open[1] {Close} else {Open});
            if self.towel_request_allowed204(){list.push(AskTowel204);}
            if self.towel_leave_allowed226(){list.push(BathLeave226);}
            if self.bath_latch203(){list.push(On);}
        }
        if let Some(r)=occupied {
            if !r.leaving { list.push(AskUp); }
        } else if !here && self.can_invite() {
            list.push(InviteBath);
        }
        if !door {
            let ready=occupied.is_none_or(|s|!s.leaving && s.progress>=1. && s.change_side.is_none());
            if ready && (here || (self.eye.z>5.33 && self.eye.z<6.4)) {
                if !here { list.insert(0,SitRim); }
                if self.water.soak==0. { list.insert(0,Soak); }
                else { list.push(SitRim); }
                if let Some(s)=occupied {
                    if self.water.soak<1. || !s.tandem() { list.push(FrontBath); }
                    else { list.push(FaceBath); }
                } else if self.can_invite() {
                    list.extend([FaceBath,FrontBath]);
                }
            }
            if let Some(i)=self.nearest_duck() { list.push(TakeDuck(i)); }
            if !self.water.airborne() {list.push(if self.water.ducks { HideDucks } else { ShowDucks });}
            if here { list.push(Stand); }
            if self.bridge_deploy203() || self.bridge_unblock258(){list.push(Open);}
            if self.bath_bridge203 && !here {list.retain(|a|!matches!(a,Soak|SitRim|FaceBath|FrontBath|InviteBath));}
            if self.tub_drain_ready254(){ list.extend([BathDrain203,BathAutoDrain254]); }
            list.extend(self.tub_fill_choices254());
            if self.held_item().is_some() {
                let mug=self.bath_mug_carry49();
                list.retain(|a|matches!(a,SitRim|Stand) || mug && matches!(a,Soak|Open));
            }
        }
        list
    }

    pub(super) fn share_bath(&mut self,action:Action) {
        let side=if action==Action::FaceBath {1.} else {-1.};
        if self.resident.rest.is_none() { self.invite_rest(Action::InviteBath); }
        if let Some(slot)=self.resident.rest.as_mut().filter(|s|s.bath() && !s.leaving) {
            if slot.progress==0. {slot.side=side;}
            else if slot.side!=side {slot.change_side=Some(side);}
        }
    }

    pub(super) fn invite_rest(&mut self,kind:Action) {
        if kind==Action::InviteBath {
            if !self.can_invite() {return;}
        } else {
            if self.sofa_blocker().is_some() {return;}
            self.apartment.suspend();
            self.resident.resting=false;
        }
        // Pick once per invitation. Reversing the motion must use the same feet.
        let mut variant=[0u8];
        let feet_down=matches!(kind,Action::Lie|Action::AtFeet)
            && getrandom::fill(&mut variant).is_ok() && variant[0]&1!=0;
        let side=if self.hips.z>SOFA.z { -1. } else { 1. };
        let heading=if kind==Action::InviteBath {-FRAC_PI_2} else {FRAC_PI_2};
        let edge=match kind {
            Action::InviteBath=>GUEST_RIM,
            Action::Lie if feet_down=>vec3(SOFA.x+0.473,0.,SOFA_HIPS.z),
            Action::Lie=>vec3(SOFA.x+0.473,0.,SOFA.z+if self.standing.z>SOFA.z {-0.60} else {0.60}),
            Action::AtFeet=>vec3(SOFA.x+0.473,0.,self.hips.z+side*0.81),
            _=>vec3(SOFA.x+0.473,0.,self.hips.z+side*0.56),
        };
        self.resident.stop_walking();
        let side=if kind==Action::InviteBath {1.} else {side};
        self.resident.rest=Some(Rest {kind,edge,side,heading,feet_down,recline:0.,
            change_side:None,progress:0.,leaving:false,wait:0.,covered:false,blanket:0.});
        if let Some(audio)=&self.audio {
            audio.prepare(if kind==Action::InviteBath { Object::Bath } else { Object::Sofa });
        }
    }

    pub(super) fn release_rest(&mut self) {
        if let Some(rest)=&mut self.resident.rest { rest.leaving=true; rest.change_side=None; }
    }

    // Return true while this animation owns the skeleton. Ordinary walking
    // and pivot steps still own the approach, including automatic doors.
    pub(super) fn rest_step(&mut self,dt:f32)->bool {
        let Some(mut slot)=self.resident.rest else { return false; };
        if slot.sofa() {
            if !self.on_sofa() || self.stand_requested {slot.leaving=true;}
            if slot.leaving && slot.blanket>0. {
                self.resident.rest=Some(slot);
                return true;
            }
            // A reserved place must not replace the bed rise or put both
            // participants on the outer cushion while the player turns.
            if !slot.leaving && slot.progress==0. {
                if self.resident.bed>0. {return false;}
                if self.seat.is_none() || (slot.kind==Action::Lie && self.recline<1.) {return true;}
            }
        }
        if slot.leaving && slot.progress==0. {
            self.resident.rest=None;
            self.resident.stop_walking();
            return false;
        }
        if slot.progress==0. && !self.resident.focused() {
            let retry=slot.wait==0. || (slot.wait*2.).floor()!=((slot.wait+dt)*2.).floor();
            slot.wait+=dt;
            let at=slot.aisle();
            if retry {
                let stops=[0.,-0.10,0.10].map(|dz|at+Vec3::Z*dz);
                if let Some(path)=Floor::new(self).route(self.resident.position,&stops) {
                    let end=path.back().copied().unwrap_or(at);
                    let facing=end+Quat::from_rotation_y(slot.heading)*Vec3::Z;
                    self.resident.approach(facing,path,self.settings.agent_stride_m);
                } else if slot.wait>15. {
                    self.resident.rest=None;
                    self.resident.stop_walking();
                    self.notice(if russian() {"Подойти не удалось. Освободи проход и позови ещё раз"}
                        else {"The way is blocked. Clear the path and try again"}.into());
                    return false;
                } else if slot.wait<=dt {
                    self.notice(if russian() {"Освободи проход, я подожду"} else {"Let me through, I'll wait"}.into());
                }
            }
            self.resident.rest=Some(slot);
            if !self.resident.focused() { return true; }
        }
        if slot.progress==0. && !self.resident.facing_target() { return false; }
        if slot.progress==0. && (slot.heading-self.resident.yaw).cos()<0.99998 {
            let delta=slot.heading-self.resident.yaw;
            self.resident.align(delta,3.1,dt);
            return true;
        }
        let old=slot.progress;
        if slot.bath() && old>=1. {
            let back=slot.tandem() && !slot.leaving && self.water.soak>=1.
                && !self.motion.as_ref().is_some_and(|m|m.action==Action::SitRim)
                && !self.interactions.upright_bath();
            let before=slot.recline;
            slot.recline=(slot.recline+if back {dt/1.12} else {-dt/0.84}).clamp(0.,1.);
            if (before<0.5)!=(slot.recline<0.5) {
                self.bath_splash(self.resident.centre(),0.34,"BathShift");
            }
            if slot.recline>0. {
                self.resident.rest=Some(slot);
                return true;
            }
        }
        if old==0. {
            self.resident.yaw=slot.heading;
            slot.wait=0.;
        }
        let duration=if slot.bath() {5.36} else if matches!(slot.kind,Action::AtFeet|Action::Lie) {3.42} else {2.68};
        // Reverse to the supported, feet-out pose before changing direction.
        // Both directions use exactly the same pelvis and foot targets here.
        if let Some(side)=slot.change_side.filter(|&side|side!=slot.side) {
            slot.progress=(old-1.22*dt/duration).max(0.327);
            if slot.progress<=0.327 {slot.side=side;}
        } else {
            slot.progress=(old+dt/duration*if slot.leaving {-1.12} else {1.}).clamp(0.,1.);
            if slot.progress>=1. {slot.change_side=None;}
        }
        self.resident.rest=Some(slot);
        if slot.progress==0. { return true; }
        let at=slot.edge+Vec3::Y*0.61;
        if slot.bath() {
            if (old<0.28)!=(slot.progress<0.28) {
                self.sound(if slot.progress>old {"BathRimSit"} else {"BathRimRise"},at);
            }
            self.bath_transfer(rim_transfer(old),rim_transfer(slot.progress),self.resident.centre(),slot.side);
        } else if old<0.28 && slot.progress>=0.28 {
            self.sound("BedSitDown",at);
        } else if old<0.735 && slot.progress>=0.735 {
            self.sound("BedLieDown",at);
        } else if old>0.36 && slot.progress<=0.36 && slot.change_side.is_none() {
            self.sound("BedRise",at);
        }
        true
    }


    pub(super) fn soak_eye(&self)->Vec3 {
        let head=Quat::from_rotation_x(self.tub_tilt())*vec3(0.,0.607,-0.05);
        let mut eye=self.tub_pivot()+Vec3::Y*0.712+Quat::from_rotation_y(self.seat_yaw())*head;
        // Leave room for the head to cross between shoulders. Use the resting
        // torso length so breathing and hand gestures never shake the camera.
        if let Some(pose)=self.resident.support().filter(|s|s.bath_turn<0. && s.tilt<0.) {
            let crown=pose.pivot+pose.rotation()*Vec3::Y*self.resident.dimensions[1];
            eye.z+=(crown.z+0.22-eye.z).clamp(0.,0.105);
        }
        eye
    }
}

#[cfg(feature="room-dev")]
pub(super) fn qa_bed_phone115(){
    // The focused glass stays in front of the eye in camera space, independent
    // of roll and portrait/landscape. Opening it never starts the sleep fade.
    let mut r=Room::default();
    r.seat=Some(Object::Bed);
    r.recline=1.;
    r.phone.held=true;
    r.phone.focus=1.;
    r.open_phone();
    assert!(r.pointer.phone());
    for goal in [1.,2.,1.,0.,-1.,-2.,0.] {
        r.bed_goal=goal;
        for _ in 0..100 {r.bed_update(1./60.);}
        assert!((r.bed_turn-goal).abs()<0.001);
        for turn in [0.,1.] {
            r.phone.turn=turn;
            let (pose,_,_)=r.phone_pose();
            let at=r.rotation().inverse()*(pose.w_axis.truncate()-r.eye);
            assert!(at.x.abs()<0.0001 && at.y.abs()<0.0001 && at.z<0.);
            assert_eq!(r.sleep_fade,0.);
        }
    }
    let mut lamp=Room::default();
    let baseline=lamp.lamp_targets();
    lamp.eye=Room::BEDSIDE_SWITCH115+vec3(0.44,0.24,0.);
    for (action,want) in [(Action::On,1.),(Action::Off,0.)] {
        assert!(lamp.available(Object::BedsideLamp).contains(&action));
        lamp.act(Object::BedsideLamp,super::actions::Step::plain(action),lamp.settings.gesture);
        for _ in 0..90 {lamp.tick(0.016);lamp.tick_visual_lighting(0.016);}
        assert!((lamp.bedside_level115-want).abs()<0.001);
        assert_eq!(lamp.lamp_targets(),baseline);
        assert_eq!(lamp.sleep_fade,0.);
    }
    eprintln!("BED115_PHONE_OK phone center across poses, no implicit sleep");
    eprintln!("BEDSIDE115_SWITCH_OK separate state and local lighting envelope");
}
#[cfg(feature="room-dev")]
pub(super) fn qa_phone147(){
    use super::{control::Mode, HandSide, PILLOW_HIPS};
    use eframe::egui;
    let dt=1./60.;
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
    let mut combinations=0;
    let mut frames=0;
    for hand in [HandSide::Left,HandSide::Right] {
        for pose in [0.0_f32,1.,-1.,2.] {
            for covered in [false,true] {
                let mut r=Room::default();
                r.seat=Some(Object::Bed);r.hips=PILLOW_HIPS;r.recline=1.;r.sitting=1.;r.on_bed=true;
                r.bed_turn=pose;r.bed_goal=pose;r.covered=covered;r.duvet=if covered{1.}else{0.};
                r.pitch=-0.31;r.yaw=-0.18-1.24*(pose*std::f32::consts::FRAC_PI_2).sin();
                r.eye=r.bed_eye();
                r.phone.held=true;r.phone.hand=hand;
                let mut prev=r.phone_pose().0.w_axis.truncate();
                let mut step=|r:&mut Room, open:bool, app:bool|{
                    r.bed_update(dt);r.phone.tick(open,app,dt);
                    let (m,grip,lift)=r.phone_pose();
                    let centre=m.w_axis.truncate();
                    assert!(m.is_finite() && centre.distance(prev)<0.11,
                        "phone motion at bed: pose={pose} covered={covered} sign={} travel={}",hand.sign(),centre.distance(prev));
                    assert!(grip==1. && lift==1. && r.phone.hand==hand && r.phone.held);
                    assert_eq!(r.sleep_fade,0.);
                    prev=centre;frames+=1;
                };
                r.open_phone(); assert!(r.pointer.phone());
                for _ in 0..22{step(&mut r,true,false);}
                let portrait=r.phone_panel147(rect,false);
                assert!(portrait.is_positive() && portrait.height()>portrait.width() && rect.contains(portrait.center()));
                for _ in 0..22{step(&mut r,true,true);}
                let landscape=r.phone_panel147(rect,true);
                assert!(landscape.is_positive() && landscape.width()>landscape.height() && rect.contains(landscape.center()));
                r.phone.video.visible=true;
                for _ in 0..14{step(&mut r,true,true);}
                let wider=r.phone_panel147(rect,true);
                assert!(wider.width()<landscape.width());
                r.phone.zoom=true;
                for _ in 0..14{step(&mut r,true,true);}
                assert!((r.phone_panel147(rect,true).width()-landscape.width()).abs()<1.);
                r.pointer=Mode::Look;r.phone.video.visible=false;
                for _ in 0..19{step(&mut r,false,false);}
                r.covered=!covered;
                r.bed_goal=if pose>=2.{1.}else if pose<0.{-2.}else{pose+1.};
                for _ in 0..62{step(&mut r,false,false);}
                assert_eq!(r.phone.focus,0.);assert_eq!(r.phone.turn,0.);
                // A second rise may be cancelled before reaching the screen.
                r.open_phone();for _ in 0..6{step(&mut r,true,false);}
                r.pointer=Mode::Look;for _ in 0..17{step(&mut r,false,false);}
                assert_eq!(r.phone.focus,0.);
                combinations+=1;
            }
        }
    }
    eprintln!("BED147_PHONE_MATRIX_OK combinations={combinations} integrated_frames={frames} settled_projection rollback no_implicit_sleep");
}