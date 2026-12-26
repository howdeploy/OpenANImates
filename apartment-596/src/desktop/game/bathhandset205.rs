use super::{HandSide,Mat4,Object,Quat,Room,Vec3,vec3,smooth};
use super::bathwater203_state::Outlet203;
pub(super) const DOCK:Vec3=vec3(6.433,1.395,5.449);
const SOCKET:Vec3=vec3(6.441,1.312,5.462);
const NOZZLE:Vec3=vec3(6.376,1.609,5.415);
const TARGET:Vec3=vec3(5.96,0.121,5.49);
const BASE:Vec3=vec3(6.400,0.753,5.282);
const TURN:Vec3=vec3(6.443,0.645,5.422);
const HOSE_LEN:f32=0.9415;

#[derive(Default,Clone,Copy,PartialEq)]
enum Stage { #[default] Docked, Reaching, Lift, Held, Returning, Release }
#[derive(Clone,Copy)]
pub(super) struct Handset205 {
    stage:Stage, t:f32, side:HandSide, pivot:Vec3, q:Quat, from:Vec3, from_q:Quat,
    pub(super) rig:Mat4, pub(super) tube:[f32;4],
}
impl Default for Handset205 {
    fn default()->Self{Self{stage:Stage::Docked,t:0.,side:HandSide::Right,pivot:DOCK,q:Quat::IDENTITY,
        from:DOCK,from_q:Quat::IDENTITY,rig:Mat4::IDENTITY,tube:[0.;4]}}
}
fn curve(a:Vec3,b:Vec3,c:Vec3,d:Vec3,t:f32)->Vec3{
    let s=1.-t;
    a*s*s*s + b*3.*s*s*t + c*3.*s*t*t + d*t*t*t
}
fn rest(t:f32)->Vec3{
    if t<=0.39 {curve(BASE,vec3(6.4,0.678,5.284),vec3(6.430,0.645,5.362),TURN,t/0.39)}
    else {curve(TURN,vec3(6.478,0.645,5.584),vec3(6.477,0.975,5.575),SOCKET,(t-0.39)/0.61)}
}
fn hose(t:f32,delta:Vec3,sag:f32)->Vec3{
    let u=((t-0.15)/0.85).clamp(0.,1.);
    let hump=(std::f32::consts::PI*u).sin();
    rest(t)+delta*smooth(((t-0.28)/0.72).clamp(0.,1.))+Vec3::Z*(sag*hump*hump)
}
fn length(delta:Vec3,sag:f32)->f32{
    let mut v=BASE;let mut len=0.;
    for i in 1..=56{
        let n=hose(i as f32/56.,delta,sag);
        len+=n.distance(v);v=n;
    }
    len
}
fn cable(rig:Mat4)->Option<[f32;4]>{
    let delta=rig.transform_point3(SOCKET)-SOCKET;
    if delta.length_squared()<1.0e-9{return Some([0.;4]);}
    let l0=length(delta,0.);
    let mut best=(0.,(l0-HOSE_LEN).abs());
    // Find a real slack solution within the wet section, then bisect, never stretch.
    for k in [-1.,1.]{
        let mut prev=0.;let mut lv=l0-HOSE_LEN;
        for i in 1..=12{
            let now=k*(i as f32)*0.012;
            let ln=length(delta,now)-HOSE_LEN;
            if ln.abs()<best.1{best=(now,ln.abs());}
            if lv*ln<0.{
                let (mut a,mut b)=(prev,now);
                for _ in 0..11{
                    let mid=(a+b)*0.5;
                    if (length(delta,mid)-HOSE_LEN)*lv>0.{a=mid;}else{b=mid;}
                }
                best=((a+b)*0.5,0.);
                break;
            }
            prev=now;lv=ln;
        }
        if best.1<0.001 {break;}
    }
    if best.1>0.012 {return None;}
    // Every deformed cross section clears the outer lip and tile with a 20mm sleeve radius envelope.
    for i in 0..=36{
        let p=hose(i as f32/36.,delta,best.0);
        if p.y<0.626 || p.x>6.502 || p.x<5.94 || p.z<5.207 || p.z>5.741{return None;}
    }
    Some([delta.x,delta.y,delta.z,best.0])
}
fn rigid(at:Vec3,q:Quat)->Mat4{
    Mat4::from_rotation_translation(q,at-q*DOCK)
}
fn position(eye:Vec3,aim:Vec3,side:HandSide,rot:Quat)->(Vec3,Quat){
    let desired=eye+aim*0.68+rot*vec3(side.sign()*0.123,-0.203,0.052);
    let at=desired.clamp(vec3(6.12,1.36,5.426),vec3(6.34,1.47,5.58));
    let rig=rigid(at,Quat::IDENTITY);
    let head=rig.transform_point3(NOZZLE);
    let near_aim=(TARGET-head).normalize_or_zero();
    // Aiming remains constrained to the bowl; yaw the rigid handset, not an independent emitter.
    let q=Quat::from_rotation_arc(-Vec3::X,near_aim);
    (at,Quat::IDENTITY.slerp(q,0.21))
}
impl Handset205{
    pub(super) fn sound_sources223(&self,surface:f32)->[Vec3;2] {
        let nozzle=self.rig.transform_point3(NOZZLE);
        // Center of the rendered stream (handLanding in bathhandset205 shader).
        let direction=self.rig.transform_vector3(-Vec3::X).normalize_or_zero();
        let t=((nozzle.x-5.93)/(-direction.x).max(0.66)).clamp(0.14,0.53);
        let p=nozzle+direction*t+Vec3::Z*0.040;
        let width=|h:f32|{
            let s=|lo:f32,w:f32|((h-lo)/w).clamp(0.,1.);
            let a=s(0.118,0.006);let b=s(0.124,0.017);let c=s(0.141,0.030);
            (0.199+0.030*a+0.034*b+0.017*c,0.619+0.036*a+0.035*b+0.047*c)
        };
        let dx=p.x-6.052;let dz=p.z-5.808;
        let ratio=|x:f32,z:f32,w:f32,l:f32|(x.abs()/w).powf(3.125)+(z.abs()/l).powf(3.125);
        let (w,l)=width(0.158);
        let radius=ratio(dx,dz,w-0.009,l-0.009).powf(0.32).max(1.);
        let (dx,dz)=(dx/radius,dz/radius);
        let (mut lo,mut hi)=(0.116,0.171);
        for _ in 0..7{
            let y=(lo+hi)*0.5;
            let (w,l)=width(y);
            if ratio(dx,dz,w,l)>1.{lo=y;}else{hi=y;}
        }
        let landing=vec3(6.052+dx,surface.max(hi+0.0015),5.808+dz);
        [nozzle,landing]
    }
    pub(super) fn active(&self)->bool{self.stage!=Stage::Docked}
    pub(super) fn holding(&self)->bool{self.stage==Stage::Held}
    pub(super) fn guide254(&self)->bool{self.holding() && self.t<4.0}
    fn start(&mut self,side:HandSide){
        if self.stage==Stage::Docked{self.side=side;self.stage=Stage::Reaching;self.t=0.;}
    }
    fn returning(&mut self){
        if matches!(self.stage,Stage::Docked|Stage::Returning|Stage::Release){return;}
        self.from=self.pivot;self.from_q=self.q;self.t=0.;self.stage=Stage::Returning;
    }
    fn commit(&mut self,at:Vec3,q:Quat)->bool{
        let r=rigid(at,q);
        if let Some(tube)=cable(r){self.pivot=at;self.q=q;self.rig=r;self.tube=tube;true}else{false}
    }
    fn step(&mut self,dt:f32,at:Vec3,q:Quat)->bool{
        let dt=dt.clamp(0.,0.12);
        self.t+=dt;
        match self.stage{
            Stage::Docked=>{},
            Stage::Reaching if self.t>=0.31=>{self.t=0.;self.stage=Stage::Lift;},
            Stage::Lift=>{
                let u=smooth((self.t/0.45).min(1.));
                if !self.commit(DOCK.lerp(at,u),Quat::IDENTITY.slerp(q,u)){
                    if self.pivot.distance(DOCK)<0.013 {self.returning();}
                    else {self.t=0.;self.stage=Stage::Held;return true;}
                }
                else if self.t>=0.45{self.t=0.;self.stage=Stage::Held;return true;}
            }
            Stage::Held=>{
                let a=1.-(-dt*11.).exp();
                let _=self.commit(self.pivot.lerp(at,a),self.q.slerp(q,a));
            },
            Stage::Returning=>{
                // Same validated path/cable solver, but no sudden brake at its end.
                let q=(self.t/0.58).clamp(0.,1.);
                let u=q*q*q*(10.+q*(-15.+6.*q));
                let _=self.commit(self.from.lerp(DOCK,u),self.from_q.slerp(Quat::IDENTITY,u));
                if self.t>=0.58{self.commit(DOCK,Quat::IDENTITY);self.t=0.;self.stage=Stage::Release;}
            },
            Stage::Release if self.t>=0.26=>*self=Self::default(),
            _=>{},
        }
        false
    }
}

impl Room{
    pub(super) fn handset_sight205(&self,origin:Vec3,dir:Vec3)->bool{
        let f=self.bath_access192.curtain_position196();
        let lead=6.405+(4.826-6.405)*f;
        if !self.bath_screen_enabled2() && origin.x<5.764 && dir.x>0.001{
            let t=(5.764-origin.x)/dir.x;
            let a=origin+dir*t;
            if a.z>lead-0.035 && a.z<6.841 && a.y>0.650 && a.y<2.43{return false;}
        }
        self.around_bath() && origin.x>4.95 && origin.z>4.85 && origin.z<6.40
    }
    fn handset_spot205(&self)->bool{
        self.around_bath() && self.eye.distance(DOCK)<self.settings.reach_m.min(1.25)
            && self.eye.z>4.91 && self.eye.z<6.10 && self.eye.x>5.20
            && (!self.bath_screen_enabled2() || !super::bathscreen2::blocks_hand240(self.eye,DOCK))
            && (self.seat.is_none() || self.seat==Some(Object::Bath) && self.water.soak>0.98)
    }
    pub(super) fn handset_can205(&self)->bool{
        self.handset_spot205() && self.flight.is_none() && self.motion.is_none()
            && self.water.held.is_none() && self.held_item().is_none()
            && (self.water.handset205.holding() || !self.water.handset205.active() && !self.busy_hand() && !self.hands_full()
                && !self.interactions.reserved() && self.carry.is_none())
    }
    pub(super) fn handset_action205(&mut self){
        if !self.handset_can205() || self.aim(true).0!=Some(Object::BathHandset205){return;}
        if self.water.handset205.holding(){
            self.handset_cancel215();
            return;
        }
        let side=self.hand_near(DOCK,super::furniture::BATH);
        self.water.handset205.start(side);
    }
    pub(super) fn handset_water230(&mut self)->bool{
        if !self.water.handset205.holding() || !self.handset_can205(){return false;}
        self.clear_quick_timer203();
        self.water.mixer203.outlet=Outlet203::Hand;
        self.water.shower=!self.water.shower;
        self.notice(if super::russian(){if self.water.shower{"Вода включена"}else{"Вода выключена"}}
            else if self.water.shower{"Water on"}else{"Water off"}.into());
        true
    }
    pub(super) fn handset_cancel215(&mut self)->bool{
        if !self.water.handset205.active(){return false;}
        self.water.shower=false;
        self.water.handset205.returning();
        true
    }
    pub(super) fn handset_tick205(&mut self,dt:f32){
        if !self.water.handset205.active(){return;}
        if !self.handset_spot205() || self.flight.is_some() || self.motion.is_some() || self.water.held.is_some()
            || self.interactions.reserved() || self.carry.is_some(){
            self.water.shower=false;
            self.water.handset205.returning();
        }
        let rot=self.rotation();
        let (p,q)=position(self.eye,rot*Vec3::NEG_Z,self.water.handset205.side,rot);
        let before248=self.water.handset205.stage;
        if self.water.handset205.step(dt,p,q){
            self.water.mixer203.outlet=Outlet203::Hand;
            self.sound("BathHandsetGrip248",self.water.handset205.pivot);
        }
        if before248==Stage::Returning && self.water.handset205.stage==Stage::Release {
            self.sound("BathHandsetDock248",DOCK);
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify_native205(out:&std::path::Path){
    use std::sync::OnceLock;
    use eframe::egui::{self,Event,Key,Modifiers,Pos2,RawInput,Rect};
    fn press(r:&mut Room){
        let cx=egui::Context::default();
        let raw=RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()};
        let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(1100.,710.));
        let _=cx.run(raw,|cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    }
    static DONE:OnceLock<()>=OnceLock::new();
    DONE.get_or_init(||{
        let mut r=Room::default();r.has_resident=false;
        r.eye=vec3(5.38,1.58,5.43);
        let d=(DOCK-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        assert!(r.target()==Some(Object::BathHandset205),"authored grip aim must resolve");
        r.water.held=Some(0);
        assert!(!r.handset_can205());r.water.held=None;
        for _ in 0..2{
            press(&mut r);
            for _ in 0..80{r.tick(0.016);}
            assert!(r.water.handset205.holding(),"bounded real hand did not lift from dock");
            assert!(r.water.mixer203.outlet==Outlet203::Hand);
            assert!(r.handset_water230() && r.water.shower && r.water.handset205.holding());
            assert!(r.handset_water230() && !r.water.shower && r.water.handset205.holding());
            assert!(r.water.handset205.rig.transform_point3(NOZZLE).distance(NOZZLE)>0.065);
            let t=r.water.handset205.tube;
            assert!((length(Vec3::from_array([t[0],t[1],t[2]]),t[3])-HOSE_LEN).abs()<0.013);
            press(&mut r);
            for _ in 0..80{r.tick(0.016);}
            assert!(!r.water.handset205.active() && r.water.handset205.rig==Mat4::IDENTITY && r.water.handset205.tube==[0.;4]);
        }
        for phase_frames in [2,25,76]{
            press(&mut r);
            for _ in 0..phase_frames {r.tick(0.016);}
            assert!(r.water.handset205.active());
            r.water.shower=true;
            let cancel=eframe::egui::Context::default();
            let _=cancel.run(RawInput{events:vec![Event::Key{key:Key::Escape,physical_key:Some(Key::Escape),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|c|c.input_mut(|i|{
                assert!(super::pressed(i,Key::Escape) && i.consume_key(Modifiers::NONE,Key::Escape));
                assert!(r.consume_bath_cancel216(true,false));
            }));
            assert!(!r.water.shower,"cancel during handset reach, lift or hold must stop spray");
            for _ in 0..65{r.tick(0.016);}
            assert!(!r.water.handset205.active() && r.water.handset205.rig==Mat4::IDENTITY);
        }
        r.bath_access192.curtain_write196(1.,true);
        assert!(!r.handset_sight205(r.eye,d) && r.aim(true).0!=Some(Object::BathHandset205));
        std::fs::write(out.join("bath-handset205-native.txt"),"PASS: real holder aim, native pickup/return twice, moving original nozzle, hose length, exact re-dock, held duck and closed curtain guards, native Esc at three pickup phases.").expect("handset QA report");
    });
}





impl Room{
    pub(super) fn handset_hand205(&self,pose:&mut super::interior::Pose)->bool{
        let h=&self.water.handset205;
        if !h.active(){return false;}
        let near=self.eye+self.rotation()*vec3(h.side.sign()*0.155,-0.222,-0.455);
        let u=match h.stage {
            Stage::Reaching=>smooth((h.t/0.31).min(1.)),
            Stage::Release=>1.-smooth((h.t/0.26).min(1.)),
            _=>1.,
        };
        let grip=near.lerp(h.pivot,u);
        let wrist=h.q*Quat::from_rotation_y(0.96*h.side.sign())*Quat::from_rotation_z(-0.17);
        // The existing semi-transparent CupGrip closes around a vertical handle.
        let palm=grip-wrist*vec3(0.009,0.016,0.017);
        pose.hand=Mat4::from_rotation_translation(wrist,palm)*h.side.mirror()
            *Mat4::from_scale(vec3(0.65,0.80,0.68));
        pose.contact=[60.,u,0.,h.side.sign()];
        true
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify_screen_handset240(out:&std::path::Path){
    let mut r=Room::default();
    r.has_resident=false;
    r.bath_access192.curtain_write196(1.,true);
    let aim=|r:&mut Room,eye:Vec3,to:Vec3|{
        let d=(to-eye).normalize();r.eye=eye;r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    };
    let behind=vec3(5.38,1.58,5.43);
    let glass=crate::profile::DecorSettings{bath_screen2:true,..Default::default()};
    r.set_decor(glass);
    aim(&mut r,behind,DOCK);
    assert!(!r.handset_can205() && r.target()!=Some(Object::BathHandset205),"glass stays a real obstacle");
    let mut stance=None;let mut valve=0;let mut ok=0;
    for ix in 0..14{for iz in 0..17{
        let p=vec3(5.22+ix as f32*0.021,1.58,5.74+iz as f32*0.02);
        if !r.walkable(p){continue;}
        aim(&mut r,p,super::bath::SHOWER_CONTROL);
        if r.target()==Some(Object::Shower) && r.shower_allowed202(){valve+=1;}
        aim(&mut r,p,DOCK);
        if r.target()==Some(Object::BathHandset205) && r.handset_can205(){stance=Some(p);ok+=1;}
    }}
    assert!(valve>0,"standing mixer remains reachable from outside the glass");
    let p=stance.expect("holder remains reachable around the actual edge");
    aim(&mut r,p,DOCK); r.handset_action205();
    for _ in 0..85{r.handset_tick205(0.016);}
    assert!(r.water.handset205.holding(),"real hose and holder allow lift at the glass stance");
    assert!(r.handset_water230() && r.water.shower);
    aim(&mut r,behind,DOCK);r.handset_tick205(0.016);
    assert!(!r.water.shower,"moving across the pane sightline automatically redocks and shuts water");
    for _ in 0..82{r.handset_tick205(0.016);}
    assert!(!r.water.handset205.active());
    r.water.handset205.start(HandSide::Right);
    assert!(r.water.handset205.active());
    r.set_decor(Default::default());
    assert!(r.bath_screen_enabled2(),"screen cannot switch while handset is in transit");
    r.water.handset205=Default::default();
    r.set_decor(Default::default());
    aim(&mut r,p,DOCK);
    assert!(r.target()!=Some(Object::BathHandset205),"the original closed fabric still blocks pickup");
    std::fs::write(out.join("bath-screen-handset240.txt"),format!("PASS closed cloth remains effective only in cloth mode. Glass blocks straight through; {ok} valid standing handset poses and {valve} mixer poses around edge; hose lift, wet, automatic redock from blocked line, water off.")).unwrap();
}
