use super::{Contact,Scene,Source,Stance,State};
use crate::ui::dance::humanoid;
use glam::{Quat,Vec2,Vec3};
use std::collections::BTreeMap;
use std::sync::Arc;

fn ease(t:f32)->f32 {
    let v=t.clamp(0.,1.);
    v*v*(3.-2.*v)
}

#[derive(Clone)]
pub(in crate::ui) struct Pose {
    pub rotations:BTreeMap<String,(Quat,f32)>,
    pub translations:BTreeMap<String,[Vec3;2]>,
    pub human:Option<([humanoid::Pose;2],f32,Vec3)>,
    pub hips:Vec3,
    pub root_turn:Quat,
    pub foot_ik:f32,
    pub expressions:BTreeMap<String,f32>,
    pub look:Vec2,
    pub gaze:f32,
    pub grip:f32,
    pub crouch:f32,
    pub kneel:f32,
    pub contacts:Vec<Contact>,
}

impl Default for Pose {
    fn default()->Self {
        Self {rotations:BTreeMap::new(),translations:BTreeMap::new(),human:None,
            hips:Vec3::ZERO,root_turn:Quat::IDENTITY,foot_ik:0.,expressions:BTreeMap::new(),look:Vec2::ZERO,
            gaze:1.,grip:0.,crouch:0.,kneel:0.,contacts:Vec::new()}
    }
}

impl Pose {
    fn sample(state:&State,phase:f32)->Self {
        let w=state.weight;
        let mut pose=Self {grip:state.grip*w,..Default::default()};
        match state.stance {
            Some(Stance::Crouch)=>pose.crouch=w,
            Some(Stance::Kneel)=>pose.kneel=w,
            _=>{}
        }
        if let Some(clip)=&state.clip {
            let frame=clip.sample(clip.duration*phase);
            pose.hips=frame.hips*w;
            pose.root_turn=Quat::IDENTITY.slerp(frame.root_turn,w).normalize();
            pose.foot_ik=frame.foot_ik*w;
            pose.human=frame.human.map(|pair|(pair,w,frame.root_motion.filter(Vec3::ONE)));
            pose.translations=frame.translations;
            for v in pose.translations.values_mut().flatten() {*v*=w;}
            pose.look=frame.look*w;
            pose.expressions=frame.expressions;
            for v in pose.expressions.values_mut() {*v*=w;}
            for (bone,rotation) in frame.rotations {
                pose.rotations.insert(bone,(rotation,w));
            }
        }
        let owns_look=pose.human.is_some() || pose.rotations.contains_key("head") || pose.rotations.contains_key("neck")
            || pose.look!=Vec2::ZERO || state.contacts.iter().any(|c|matches!(c.source,Source::Head|Source::Mouth));
        pose.gaze=1.-w*(1.-state.gaze.unwrap_or(if owns_look {0.} else {1.}));
        for c in &state.contacts {
            let [a,b,d,e]=c.envelope;
            let up=if a==b {f32::from(u8::from(phase>=a))} else {ease((phase-a)/(b-a))};
            let down=if d==e {f32::from(u8::from(phase<=e))} else {ease((e-phase)/(e-d))};
            let gain=w*up*down;
            if gain<=0.0001 {continue;}
            let mut goal=c.clone();
            if let Some(travel)=goal.stroke {
                let along=0.5-0.5*(std::f32::consts::TAU*phase).cos();
                goal.offset=(Vec3::from(c.offset)+Vec3::from(travel)*along).to_array();
            }
            goal.position_weight*=gain;
            goal.rotation_weight*=gain;
            pose.contacts.push(goal);
        }
        pose
    }

    pub fn from_previous(mut self,old:&Self,t:f32)->Self {
        if t>=1. {return self;}
        if t<=0. {return old.clone();}
        self.hips=old.hips.lerp(self.hips,t);
        self.root_turn=old.root_turn.slerp(self.root_turn,t).normalize();
        self.foot_ik=old.foot_ik+(self.foot_ik-old.foot_ik)*t;
        self.human=match (old.human,self.human) {
            (Some((a,aw,am)),Some((b,bw,bm)))=>{
                let w=aw*(1.-t)+bw*t;
                let f=bw*t/w.max(0.00001);
                Some(([a[0].lerp(&b[0],f),a[1].lerp(&b[1],f)],w,am.lerp(bm,f)))
            }
            (Some((a,w,m)),None)=>Some((a,w*(1.-t),m)),
            (None,Some((b,w,m)))=>Some((b,w*t,m)),
            _=>None,
        };
        for v in self.translations.values_mut().flatten() {*v*=t;}
        for (k,v) in &old.translations {
            let dst=self.translations.entry(k.clone()).or_default();
            for (to,from) in dst.iter_mut().zip(v) {*to+=*from*(1.-t);}
        }
        self.look=old.look.lerp(self.look,t);
        self.gaze=old.gaze+(self.gaze-old.gaze)*t;
        self.grip=old.grip+(self.grip-old.grip)*t;
        self.crouch=old.crouch+(self.crouch-old.crouch)*t;
        self.kneel=old.kneel+(self.kneel-old.kneel)*t;
        for v in self.expressions.values_mut() {*v*=t;}
        for (k,v) in &old.expressions {*self.expressions.entry(k.clone()).or_default()+=v*(1.-t);}
        for (_,w) in self.rotations.values_mut() {*w*=t;}
        for (bone,&(from,gain)) in &old.rotations {
            let (to,w)=self.rotations.entry(bone.clone()).or_insert((from,0.));
            let amount=*w+gain*(1.-t);
            *to=from.slerp(*to,*w/amount.max(0.00001)).normalize();
            *w=amount;
        }
        for goal in &mut self.contacts {
            goal.position_weight*=t;
            goal.rotation_weight*=t;
        }
        for prev in &old.contacts {
            let wp=prev.position_weight*(1.-t);
            let wr=prev.rotation_weight*(1.-t);
            if let Some(goal)=self.contacts.iter_mut().find(|c|c.source==prev.source && c.target==prev.target) {
                let p=goal.position_weight/(goal.position_weight+wp).max(0.00001);
                let r=goal.rotation_weight/(goal.rotation_weight+wr).max(0.00001);
                goal.offset=Vec3::from(prev.offset).lerp(goal.offset.into(),p).to_array();
                if let (Some(a),Some(b))=(prev.source_offset,goal.source_offset) {
                    goal.source_offset=Some(Vec3::from(a).lerp(b.into(),p).to_array());
                }
                goal.rotation=Quat::from_array(prev.rotation).normalize()
                    .slerp(Quat::from_array(goal.rotation).normalize(),r).normalize().to_array();
                if let (Some(a),Some(b))=(prev.pole,goal.pole) {
                    goal.pole=Some(Vec3::from(a).lerp(b.into(),t).to_array());
                }
                goal.position_weight+=wp;
                goal.rotation_weight+=wr;
            } else if wp.max(wr)>0.001 && self.contacts.len()<20 {
                let mut goal=prev.clone();
                goal.position_weight=wp;
                goal.rotation_weight=wr;
                self.contacts.push(goal);
            }
        }
        self
    }
}

pub(in crate::ui) struct Timeline {
    pub scene:Arc<Scene>,
    pub key:String,
    pub speed:f32,
    pub closing:bool,
    elapsed:f32,
    started:bool,
    previous:Option<Pose>,
    fade:Option<f32>,
}

impl Timeline {
    pub fn new(scene:Arc<Scene>)->Self {
        Self {key:scene.start.clone(),scene,speed:1.,closing:false,elapsed:0.,started:false,
            previous:Some(Pose::default()),fade:None}
    }

    pub fn state(&self)->&State {&self.scene.states[&self.key]}

    pub fn phase(&self)->f32 {(self.elapsed/self.state().seconds()).clamp(0.,1.)}

    pub fn pose(&self)->Pose {
        let s=self.state();
        let mut pose=Pose::sample(s,self.phase());
        if let Some(previous)=&self.previous {
            let blend=s.blend_time();
            if blend>0. {pose=pose.from_previous(previous,ease(self.elapsed/blend));}
        }
        if let Some(fade)=self.fade {
            return Pose::default().from_previous(&pose,ease(fade/0.24));
        }
        pose
    }

    fn enter(&mut self,key:String) {
        self.previous=Some(self.pose());
        self.key=key;
        self.elapsed=0.;
        self.started=false;
    }

    pub fn switch(&mut self,key:&str)->bool {
        if self.closing || !self.state().links.iter().any(|k|k==key) {return false;}
        self.enter(key.to_owned());
        true
    }

    pub fn end(&mut self) {
        if self.closing {return;}
        self.closing=true;
        if let Some(exit)=self.scene.exit.clone() {self.enter(exit);}
        else {self.fade=Some(0.);}
    }

    // Consume every crossed cue, including phase zero on each loop. A held
    // state samples its final pose without re-firing its last event.
    pub fn advance(&mut self,dt:f32,mut sound:impl FnMut(&str))->bool {
        let mut left=dt.clamp(0.,0.12)*self.speed;
        while left>0. {
            if let Some(fade)=&mut self.fade {
                *fade+=left;
                return *fade<0.24;
            }
            let state=self.state();
            let duration=state.seconds();
            let end=(self.elapsed+left).min(duration);
            for (at,name) in &state.sounds {
                let time=at*duration;
                if time<=end && (!self.started || time>self.elapsed) {sound(name);}
            }
            left-=end-self.elapsed;
            self.started=true;
            self.elapsed=end;
            if self.elapsed>=self.state().blend_time() { self.previous=None; }
            if end<duration || self.state().hold {break;}
            if let Some(next)=self.state().next.clone() {self.enter(next);}
            else if self.state().repeat {self.enter(self.key.clone());}
            else {
                self.closing=true;
                self.fade=Some(0.);
            }
        }
        true
    }
}
