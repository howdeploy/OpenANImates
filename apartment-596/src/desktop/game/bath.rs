//! The water plane, hand grip, hit targets and the two toys share room metres.
use super::{Action, HandSide, Mat4, Object, Quat, Room, Vec3, furniture::BATH, smooth, vec3};
use glam::{Vec2, Vec3Swizzles, vec2};
use super::bathwater203_state::{Drain203,Heat203,Mixer203,Outlet203,Strength203};

#[path="bathimpact258_math.rs"] mod bathimpact258;
pub(super) const DOSE258:[(Vec3,Vec3);2]=[
    (vec3(6.546,1.215,5.970),vec3(0.047,0.103,0.040)),
    (vec3(6.549,1.194,6.126),vec3(0.039,0.082,0.035)),
];
pub(super) const SHOWER_CONTROL:Vec3=vec3(6.4,0.814,5.22);
pub(super) const SHOWER_TUB_CONTROL202:Vec3=vec3(6.483,0.910,6.120);
impl Room {
    pub(super) fn shower_inside202(&self)->bool {
        self.seat==Some(Object::Bath) && self.water.soak>=0.99 && self.eye.x>5.84
            && self.eye.distance(SHOWER_TUB_CONTROL202)<0.86
    }
    pub(super) fn shower_grip202(&self)->Vec3 {
        if self.shower_inside202(){SHOWER_TUB_CONTROL202}else{SHOWER_CONTROL}
    }
    pub(super) fn can_evening251(&self)->bool {
        self.seat.is_none() && !self.water.shower && !self.water.filling && !self.water.evening251
            && self.water.level<0.99 && !self.water.ducks && !self.resident.rest.is_some_and(|s|s.bath())
    }
    pub(super) fn can_stop251(&self)->bool {
        (self.water.evening251 || self.water.shower && (self.held_item().is_some() || self.busy_hand() || self.hands_full() || self.water.held.is_some()))
            && self.around_bath() && (self.seat.is_none() || self.shower_inside202())
            && self.flight.is_none() && !self.water.handset205.active() && !self.interactions.reserved()
            && self.carry.is_none() && self.airtime<=0.
    }
    pub(super) fn start_evening251(&mut self){
        self.water.evening251=true;
        self.water.fill_goal254=None;
        self.water.mixer203.drain=Drain203::Shut;
        self.home.bath_night192=true;
        self.home.lights[3]=false;
        self.home.bath_task192=false;
        self.warm_towel251();
        self.sound("BathValve248",self.shower_grip202());
    }
    pub(super) fn stop_water251(&mut self){
        if self.water.shower {self.remember_shower258();}
        self.clear_quick_timer203();
        self.water.shower=false;
        self.water.evening251=false;
        self.water.fill_goal254=None;
        self.sound("BathValve248",self.shower_grip202());
    }
    pub(super) fn tub_occupied254(&self)->bool{
        self.seat==Some(Object::Bath) || self.resident.rest.is_some_and(|s|s.bath() && s.progress>0.235)
    }
    pub(super) fn tub_reason254(&self)->Option<&'static str>{
        if self.seat==Some(Object::Bath){
            Some(if super::russian(){"Сначала встань"}else{"Stand up first"})
        }else if self.tub_occupied254(){
            Some(if super::russian(){"Ванна занята"}else{"Bath occupied"})
        }else{None}
    }
    pub(super) fn tub_drain_ready254(&self)->bool{
        self.tub_reason254().is_none() && self.water.held.is_none() &&
            !self.water.airborne() && self.motion.is_none() && !self.busy_hand()
    }
    pub(super) fn tub_fill_choices254(&self)->Vec<Action>{
        use Action::*;
        if self.water.evening251 && self.around_bath() && self.motion.is_none() && self.water.held.is_none() {
            return vec![BathFillStop254];
        }
        if self.tub_occupied254() || self.water.held.is_some() || self.water.ducks ||
            self.busy_hand() || self.motion.is_some() || self.water.shower ||
            self.water.handset205.active() || !self.around_bath(){return vec![];}
        let mut list=Vec::new();
        if self.water.level<0.499 {list.push(BathHalf254);}
        if self.water.level<0.999 {list.push(BathFull254);}
        list
    }
    pub(super) fn tub_fill_act254(&mut self,a:Action){
        use Action::*;
        if !self.tub_fill_choices254().contains(&a){return;}
        if a==BathFillStop254 {self.stop_water251();return;}
        self.water.evening251=true;
        self.water.fill_goal254=Some(if a==BathHalf254 {0.5}else{1.});
        self.water.mixer203.drain=Drain203::Shut;
        self.sound("BathValve248",SHOWER_CONTROL);
    }
    // Only classify a ray already confirmed against the original Bath target.
    // Individual affordances never reach through a nearer tray, screen or prop.
    pub(super) fn tub_aim254(&self)->Option<Action>{
        let (obj,range)=self.aim(true);
        if obj!=Some(Object::Bath){return None;}
        let ray=self.rotation()*Vec3::NEG_Z;
        if ray.y>= -0.08 { return None; }
        let plug=(self.water.height().max(0.151)-self.eye.y)/ray.y;
        if (0.12..=self.settings.reach_m).contains(&plug) && plug+0.11>=range {
            let at=self.eye+ray*plug;
            let drain=BATH+vec3(0.,-0.177,-0.519);
            if at.xz().distance(drain.xz())<0.077{return Some(Action::BathDrain203);}
        }
        if self.seat==Some(Object::Bath) && self.water.soak<=0.01 {
            // The existing upholstered pillow at the far, head end of the bath.
            let cushion=(6.664-self.eye.z)/ray.z;
            if (0.14..=self.settings.reach_m).contains(&cushion) && cushion+0.12>=range {
                let point=self.eye+ray*cushion;
                if (point.x-6.052).abs()<0.185 && (0.552..=0.659).contains(&point.y){
                    return Some(Action::Soak);
                }
            }
        }
        if self.seat.is_none() && (0.10..=self.settings.reach_m).contains(&range){
            let rim=(0.604-self.eye.y)/ray.y;
            if (0.10..=self.settings.reach_m).contains(&rim) && rim+0.115>=range {
                let hit=self.eye+ray*rim;
                if (5.573..=5.705).contains(&hit.x) && (5.42..=6.55).contains(&hit.z){
                    return Some(Action::SitRim);
                }
            }
        }
        None
    }
    pub(super) fn tub_exit258(&self)->Option<Vec3>{
        let aisle=super::rest::RIM+vec3(-0.43,1.58,-0.12);
        // Real bath mat: x=5.103±.373, z=5.879±.364. Test the end
        // and the final aisle-to-mat segment with the ordinary collision.
        [vec3(5.103,1.58,5.879),vec3(5.103,1.58,6.060),
         vec3(5.103,1.58,5.710),self.standing].into_iter().find(|&to|
            self.walkable(to) && (1..=8).all(|i|self.walkable(aisle.lerp(to,i as f32/8.))))
    }
    pub(super) fn tub_dose_candidate258(&self)->bool{
        self.motion.is_none() && self.around_bath() && !self.busy_hand() && !self.book_held204()
            && self.held_item().is_none() && self.water.level>=0.20 && self.water.additive258.is_none()
    }
    pub(super) fn tub_dose258(&self)->Option<u8>{
        if !self.tub_dose_candidate258(){return None;}
        let (raw,_)=self.aim(true);
        if raw!=Some(Object::Bath){return None;}
        let ray=self.rotation()*Vec3::NEG_Z;
        if ray.x<0.05{return None;}
        DOSE258.iter().enumerate().find_map(|(i,(c,h))|{
            let a=(*c-*h-self.eye)/ray;
            let b=(*c+*h-self.eye)/ray;
            let t=a.min(b).max_element();
            (t>0.10 && t<0.96 && t<=a.max(b).min_element()).then_some(i as u8)
        })
    }
    pub(super) fn tub_dose_mesh258(&self)->[Mat4;2]{
        let Some(m)=self.motion.as_ref() else{return [Mat4::IDENTITY;2];};
        let Action::BathDose258(i @ 0..=1)=m.action else{return [Mat4::IDENTITY;2];};
        let c=DOSE258[i as usize].0;
        let u=(m.time/m.duration).clamp(0.,1.);
        let grab=ease((u-0.16)/0.19)*(1.-ease((u-0.66)/0.20));
        let lift=ease((u-0.085)/0.20)*(1.-ease((u-0.74)/0.17));
        let angle=ease((u-0.31)/0.13)*(1.-ease((u-0.59)/0.13));
        let r=Quat::from_rotation_z(1.98*angle);
        let offset=vec3(-0.141*lift-0.148*grab,0.018*lift-0.119*grab,0.);
        let mut all=[Mat4::IDENTITY;2];
        all[i as usize]=Mat4::from_rotation_translation(r,c+offset-r*c);
        all
    }
    pub(super) fn tub_dose_event258(&mut self,i:u8){
        if i>1{return;}
        self.water.additive258=Some((i,0.));
        let at=vec3(6.170,self.water.height(),DOSE258[i as usize].0.z);
        self.bath_splash(at,0.25,if i==0{"BathPlop"}else{"BathBob"});
    }
    pub(super) fn shower_allowed202(&self)->bool {
        self.around_bath() && !self.busy_hand() && !self.hands_full() && self.water.held.is_none()
            && (self.seat.is_none() || self.shower_inside202())
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify_shower_inside202(out:&std::path::Path) {
    use eframe::egui::{self,Event,Key,Modifiers,Pos2,RawInput,Rect};
    use std::sync::OnceLock;
    static DONE:OnceLock<()> = OnceLock::new();
    DONE.get_or_init(||{
        let mut r=Room::default();
        r.has_resident=false;
        r.seat=Some(Object::Bath);
        r.water.soak=1.;
        r.bath_access192.curtain_write196(1.,true);
        r.eye=r.soak_eye();
        let direction=(SHOWER_TUB_CONTROL202-r.eye).normalize();
        r.yaw=(-direction.x).atan2(-direction.z);r.pitch=direction.y.asin();
        r.clamp_seated_view();
        assert!(r.shower_inside202() && r.target()==Some(Object::Shower),
            "seated shower control misses: eye={:?} grip={:?}",r.eye,SHOWER_TUB_CONTROL202);
        let view=Rect::from_min_size(Pos2::ZERO,egui::vec2(1100.,710.));
        for (act,expect) in [(Action::On,true),(Action::Off,false)] {
            assert!(r.available(Object::Shower).contains(&act));
            let ctx=egui::Context::default();
            let _=ctx.run(RawInput{events:vec![Event::Key{
                key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE
            }],..Default::default()},|cx|cx.input(|i|r.compact_interaction_input(i,view)));
            for _ in 0..90{r.tick(0.016);}
            assert!(r.water.shower==expect && r.seat==Some(Object::Bath) && r.water.soak>=0.99);
            assert_eq!(r.bath_access192.curtain_position196(),1.);
        }
        r.water.held=Some(0);
        assert!(r.target()==Some(Object::Bath) && r.available(Object::Shower).is_empty());
        r.water.held=None;
        r.water.soak=0.;
        assert!(!r.shower_inside202() && r.available(Object::Shower).is_empty());
        r.seat=None;
        r.eye=vec3(5.26,1.56,6.00);
        let d=(SHOWER_TUB_CONTROL202-r.eye).normalize();
        r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        assert!(r.target()!=Some(Object::Shower),"outside ray leaked to secondary control");
        std::fs::write(out.join("bath-shower-inside202.txt"),"PASS: actual seated view/yaw clamp; E toggles from within bath behind shut cloth; no stand or cloth movement; held duck and rim/cross-curtain routes blocked.").expect("shower inside report");
    });
}
const CATCH:f32=0.27;
const RELEASE:f32=0.22;
const SIZE:[f32;2]=[1.,0.71];

#[derive(Default)]
pub(super) struct Water {
    pub(super) contact258:[f32;4],
    pub(super) glass_run258:[f32;4],
    pub soak:f32,
    pub ducks:bool,
    pub filling:bool,
    pub(super) evening251:bool,
    fill_goal254:Option<f32>,
    pub shower:bool,
    pub shower_flow:f32,
    outlet49:super::bathwater_final49::Outlet49,
    outlet_heat232:f32,
    pub(super) fine_c258:Option<u8>,
    pub(super) quick_saved258:Option<[u8;3]>,
    pub(super) handset205:super::bathhandset205::Handset205,
    pub(super) wet_marks204:[f32;3],
    pub(super) mixer203:Mixer203,
    spout203:f32,
    cloth_drop229:ClothDrop229,
    pub held:Option<usize>,
    hand_water208:Option<(Vec3,f32)>,
    plug258:f32,
    additive258:Option<(u8,f32)>,
    foam_trace258:Option<(Vec3,f32)>,
    pub ripples:[[f32;4];2], // world XZ, age in seconds, amplitude
    level:f32,
    show:f32,
    toys:[Duck;2],
    pub hand:HandSide,
    squeeze:f32,
}

#[derive(Default)]
struct ClothDrop229 {
    flight:Option<(Vec3,Vec3,f32)>,
    pause:f32,
    n:u32,
}
impl ClothDrop229 {
    fn surface_tick239(&mut self,dt:f32,power:f32,start:Vec3,cloth:Option<(Vec3,Vec3)>)->Option<Vec3> {
        if let Some(cloth)=cloth {self.tick(dt,power,start,cloth)}
        else {self.flight=None;self.pause=0.;None}
    }
    fn point(start:Vec3,velocity:Vec3,t:f32)->Vec3 {
        start+velocity*t-Vec3::Y*(4.905*t*t)
    }
    fn tick(&mut self,dt:f32,power:f32,start:Vec3,cloth:(Vec3,Vec3))->Option<Vec3> {
        let dt=dt.clamp(0.,0.12);
        if dt<=0.{return None;}
        self.pause=(self.pause-dt).max(0.);
        let (center,half)=cloth;
        // Trace one sparse rebound packet, not the entire spray. Jets never target cloth directly.
        // In-flight packets remain ballistic even if the valve or curtain changes.
        if let Some((origin,v,age))=self.flight {
            let next=age+dt;
            let crossing=(center.x-origin.x)/v.x;
            if crossing>=age && crossing<next {
                let hit=Self::point(origin,v,crossing);
                let rim=(center.x+0.055-origin.x)/v.x;
                let clear=rim>=0. && Self::point(origin,v,rim).y>0.545;
                let on_cloth=(hit.y-center.y).abs()<half.y-0.012 && (hit.z-center.z).abs()<half.z-0.010;
                self.flight=None;
                if clear && on_cloth{return Some(hit);}
            }else if next>0.64 || Self::point(origin,v,next).y<0.115 {self.flight=None;}
            else{self.flight=Some((origin,v,next));}
        }
        if self.flight.is_none() && self.pause<=0. && power>0.47 {
            self.n=self.n.wrapping_mul(1664525).wrapping_add(1013904223);
            let u=(self.n>>16) as f32/65535.;
            let v=vec3(-0.90-0.27*u,1.52+1.31*power+0.36*u,(u-0.5)*0.31);
            self.flight=Some((start,v,0.));
            self.pause=0.36+0.34*u;
        }
        None
    }
}

#[derive(Default,Copy,Clone)]
struct Duck {
    at:Vec3,
    velocity:Vec3,
    yaw:f32,
    spin:f32,
    flying:bool,
    resurfacing:bool,
}

fn ease(t:f32)->f32 { smooth(t.clamp(0.,1.)) }

// Inset of the sloped enamel wall by the body and tail of each duck.
fn inside(p:Vec2,level:f32,size:f32)->Vec2 {
    let limits=vec2(0.223,0.636)+vec2(0.106,0.202)*level.sqrt()-vec2(0.089,0.129)*size;
    let q=((p-BATH.xz())/limits).abs();
    let radius=(q.x*q.x*q.x+q.y*q.y*q.y).cbrt();
    BATH.xz()+(p-BATH.xz())/radius.max(1.)
}

impl Water {
    #[cfg(feature="room-dev")]
    pub(super) fn visual_wet202(&mut self,mode:&str) {
        match mode {
            "empty"=>{self.level=0.;self.filling=false;}
            "pour"=>{self.level=0.53;self.filling=true;}
            "full"=>{self.level=1.;self.filling=false;}
            _=>{}
        }
    }

    pub(super) fn bath_wet_tick204(&mut self,dt:f32,outlet:usize,intensity:f32,filling:f32){
        let dt=dt.clamp(0.,0.5);
        for (i,amount) in self.wet_marks204.iter_mut().enumerate(){
            let mut get=if i==outlet {intensity.max(0.)}else{0.};
            if i==2 {get=get.max(filling);}
            let want=if get>0.001 {get.sqrt().min(1.)}else{0.};
            let tau=if want>*amount {0.42} else if i==2 {19.}else{24.};
            *amount+= (want-*amount)*(1.-(-dt/tau).exp());
        }
    }
    pub fn tick_shower(&mut self,dt:f32) {
        let goal=if self.shower{1.}else{0.};
        let step=dt.max(0.)*if self.shower{1.95}else{2.9};
        self.shower_flow+=(goal-self.shower_flow).clamp(-step,step);
        self.outlet49.step([self.mixer203.outlet.id(),self.rate203(),self.shower_flow],dt);
    }
    pub(super) fn visual_outlet49(&self)->[f32;4]{
        let a=self.outlet49.values([self.mixer203.outlet.id(),self.rate203(),self.shower_flow]);
        let open=self.mixer203.drain_rate(self.filling,self.shower);
        [a[0],a[1],a[2],super::bathwater_final49::drain(self.level,open,if self.filling{1.}else{self.spout203*self.rate203()})]
    }
    pub(super) fn temperature203(&self)->f32 {
        self.fine_c258.map_or_else(||self.mixer203.heat.value(),|c|
            if c<=36{0.54*(f32::from(c)-20.)/16.}else{0.54+0.46*(f32::from(c)-36.)/6.})
    }
    pub(super) fn outlet_heat232(&self)->f32 {self.outlet_heat232}
    fn heat_c232(v:f32)->f32 {
        if v<=0.54 {20.+16.*v/0.54}else{36.+6.*(v-0.54)/0.46}
    }
    fn outlet_heat_tick232(&mut self,dt:f32,auto:bool){
        let flow=(self.shower_flow*self.rate203()).max(if auto{0.72}else{0.});
        let want=if flow>0.01{self.temperature203()}else{0.};
        let gain=if flow>0.01{1.2+1.5*flow}else{0.24};
        self.outlet_heat232+=(want-self.outlet_heat232)*(1.-(-dt.clamp(0.,0.16)*gain).exp());
    }
    pub(super) fn additive258(&self)->[f32;4]{
        self.additive258.map_or([0.;4],|(i,t)|[6.170,DOSE258[i as usize].0.z,t,(i+1) as f32])
    }
    pub(super) fn plug258(&self)->f32{smooth(self.plug258)}
    pub(super) fn foam_trace258(&self)->[f32;4]{
        self.foam_trace258.map_or([0.;4],|(at,t)|[at.x,at.z,t,1.])
    }
    pub(super) fn rate203(&self)->f32 { self.mixer203.strength.value() }
    pub(super) fn mix_pose203(&self)->[f32;4] { [self.mixer203.outlet.id(),self.rate203(),self.temperature203(),self.spout203] }
    pub(super) fn fill_percent251(&self)->u8{(self.level*100.).round() as u8}
    pub(super) fn fill_caption265(&self)->Option<u8>{
        // Do not show a progress number during normal showering, drain-only,
        // tapering after explicit Off, or while standing at full overflow.
        if self.level>=0.9999{return None;}
        if self.evening251{return Some(self.fill_percent251());}
        if self.shower && self.mixer203.outlet==Outlet203::Spout && self.spout203>0.025{
            let supply=self.rate203()*self.shower_flow/2.38;
            if supply>self.mixer203.drain_rate(false,true)+0.001{return Some(self.fill_percent251());}
        }
        None
    }
    fn height(&self)->f32 { 0.12+0.31*smooth(self.level) }

    // Use linear progress for the recording, even though the surface eases in and out.
    pub(super) fn overflow227(&self)->f32 {self.mixer203.overflow227}
    pub(super) fn shower_sources223(&self)->[Vec3;2] {
        if self.visual_outlet49()[0]==1.0 {
            self.handset205.sound_sources223(self.height())
        } else {
            [vec3(6.36,1.12,5.23),vec3(6.38,self.height(),5.221)]
        }
    }
    pub(super) fn impact205(&self)->[f32;2] {
        let feed=if self.filling && self.level<0.999 {0.76_f32}else{0.};
        // Manual spout strength changes landing energy. The automatic
        // bath fill keeps its previous bed and level timing.
        [feed.max(self.spout203*self.rate203()).clamp(0.,1.),smooth(self.level)]
    }
    pub(super) fn drain_sound223(&self)->Option<(&'static str,Vec3,f32)> {
        // Positive drain flux can coexist with the feed (even if net level rises).
        // Guard by local water availability, not by the level alone.
        if self.level>0.001 && self.mixer203.drain_rate(self.filling,self.shower)>0. {
            Some(("BathDrain",BATH+vec3(0.,-0.177,-0.519),1.-self.level))
        } else {None}
    }
    pub(super) fn flow(&self)->Option<(&'static str,Vec3,f32)> {
        if (self.filling || self.spout203>0.02) && (self.level<1. || self.spout203>0.02) {
            Some(("BathFill",BATH+vec3(0.169,0.446,-0.588),self.level))
        } else if self.filling {
            Some(("BathFoam",BATH+Vec3::Y*0.128,0.))
        } else { None }
    }

    pub fn airborne(&self)->bool { self.toys.iter().any(|d|d.flying) }

    fn step(&mut self,dt:f32,time:f32,guest:Option<Vec3>)->Option<(Vec3,f32,&'static str)> {
        let level=smooth(self.level);
        let h=self.height();
        let mut hit=None;
        let waves=self.ripples;
        let spray=self.shower_sources223()[1].xz();
        let live_outlet=self.visual_outlet49()[0];
        let force=if live_outlet<2. && self.shower {self.shower_flow*self.rate203()}else{0.};
        for (i,d) in self.toys.iter_mut().enumerate() {
            if self.held==Some(i) {continue;}
            let size=SIZE[i];
            if d.flying {
                d.velocity.y-=9.81*dt;
                d.at+=d.velocity*dt;
                if d.at.y>h+0.023*size || d.velocity.y>=0. {continue;}
                d.flying=false;
                d.resurfacing=true;
                hit=Some((d.at,size,if i==0 {"BathSplash"} else {"BathPlop"}));
                d.velocity*=0.29;
                d.velocity.y=d.velocity.y.max(-1.16);
            }
            let phase=time*1.72+i as f32*2.83;
            let surface=h+size*(0.022-0.029*ease(level*5.))+0.004*level*phase.sin();
            let acc=(surface-d.at.y)*153.-d.velocity.y*7.6;
            d.velocity.y+=acc*dt;
            let mut drift=vec3((phase*0.52).cos(),0.,(phase*0.59).sin())*level*0.036;
            let push=|centre:Vec2,peak:f32,crest:f32|{
                let diff=d.at.xz()-centre;
                let r=diff.length();
                let amount=(1.-((r-crest)/0.18).abs()).max(0.)*peak*level;
                vec3(diff.x,0.,diff.y)*(amount/r.max(0.045))
            };
            if force>0.02 {drift+=push(spray,force*0.88,0.115);}
            for [x,z,t,a] in waves {
                if t<1. && a>0. {drift+=push(vec2(x,z),0.69*a*(1.-t),0.61*t);}
            }
            d.velocity+=(drift-vec3(d.velocity.x,0.,d.velocity.z)*2.1)*dt;
            d.at+=d.velocity*dt;
            d.at.y=d.at.y.max(0.117+0.024*size);
            if d.resurfacing && d.velocity.y>0. && d.at.y>=surface {
                d.resurfacing=false;
                hit=Some((d.at,0.22*size,"BathBob"));
            }
            d.spin*=(-2.2*dt).exp();
            d.yaw+=(d.spin+0.124*(phase*0.38).cos()*level)*dt;
        }

        // Separate toys in the horizontal plane. Do not deflect one in flight
        // or move the player's wrist when the other one drifts underneath.
        if self.held.is_none() && !self.airborne() {
            let [a,b]=&mut self.toys;
            let delta=a.at.xz()-b.at.xz();
            let overlap=0.169-delta.length();
            if overlap>0. {
                let v=delta.try_normalize().unwrap_or(Vec2::X)*overlap*0.5;
                a.at+=vec3(v.x,0.,v.y);
                b.at-=vec3(v.x,0.,v.y);
            }
        }
        for (i,d) in self.toys.iter_mut().enumerate() {
            if self.held==Some(i) || d.flying {continue;}
            let mut at=d.at.xz();
            if self.soak>0.74 {
                // The knees break the surface as the second bather sits down.
                let knee_x=if guest.is_some() {0.227} else {0.137};
                let side=if at.x<BATH.x {-1.} else {1.};
                let knee=BATH.xz()+vec2(knee_x*side,0.043);
                let delta=at-knee;
                let radius=0.064+SIZE[i]*0.079;
                if delta.length()<radius {at=knee+delta.try_normalize().unwrap_or(Vec2::Y)*radius;}
            }
            for centre in [guest,(self.soak>0.74).then_some(super::rest::TUB)].into_iter().flatten() {
                let delta=at-centre.xz();
                let radius=0.175+SIZE[i]*0.079;
                if delta.length()<radius {at=centre.xz()+delta.try_normalize().unwrap_or(Vec2::X)*radius;}
            }
            let wall=inside(at,level,SIZE[i]);
            if let Some(n)=(at-wall).try_normalize() {
                let normal=vec3(n.x,0.,n.y);
                d.velocity-=1.32*normal*d.velocity.dot(normal).max(0.);
            }
            d.at.x=wall.x;
            d.at.z=wall.y;
        }
        hit
    }
}

impl Room {
    pub(super) fn water_label203(&self,a:Action)->Option<&'static str>{
        let m=&self.water.mixer203;
        let (ru,en)=match a{
            Action::BathOutlet254(i)=>return Some(self.mixer_outlet_label254(i,true)),
            Action::BathRoute203=>match m.outlet{
                Outlet203::Rain=>("Верхний душ","Rain head"),Outlet203::Hand=>("Ручная лейка","Hand shower"),Outlet203::Spout=>("Излив ванны","Tub spout")},
            Action::BathFlow203=>match m.strength{
                Strength203::Gentle=>("Слабый напор","Gentle flow"),Strength203::Normal=>("Средний напор","Normal flow"),Strength203::Strong=>("Сильный напор","Strong flow")},
            Action::BathTemp258(false)=>("Холоднее на 1 °C","Cooler by 1 °C"),
            Action::BathTemp258(true)=>("Теплее на 1 °C","Warmer by 1 °C"),
            Action::BathHeat203=>match m.heat{
                Heat203::Cold=>("Холодная · 20 °C","Cold · 20 °C"),Heat203::Warm=>("Тёплая · 36 °C","Warm · 36 °C"),Heat203::Hot=>("Горячая · 42 °C","Hot · 42 °C")},
            Action::BathDrain203=>match m.drain{
                Drain203::Auto=>("Автослив · открыть пробку","Auto drain · open plug"),
                Drain203::Shut=>("Удержание воды · открыть пробку","Retaining water · open plug"),
                Drain203::Open=>("Пробка открыта · закрыть","Plug open · close"),
            },
            _=>return None,
        };
        Some(if super::russian(){ru}else{en})
    }
    pub(super) fn hand_water_start208(&mut self)->bool {
        if self.water.hand_water208.is_some() || self.seat!=Some(Object::Bath) || self.water.soak<0.98
            || self.water.level<0.36 || self.water.held.is_some() || self.hands_full() || self.busy_hand()
            || self.motion.is_some() || self.target()!=Some(Object::Bath) {return false;}
        let ray=self.rotation()*Vec3::NEG_Z;
        if ray.y>=-0.12{return false;}
        let dist=(self.water.height()-self.eye.y)/ray.y;
        if !(0.18..0.78).contains(&dist){return false;}
        let contact=self.eye+ray*dist;
        let clamp=inside(contact.xz(),smooth(self.water.level),0.46);
        if clamp.distance(contact.xz())>0.012{return false;}
        self.water.hand_water208=Some((contact,0.));
        true
    }

    pub(super) fn hand_water_pose208(&self,p:&mut super::interior::Pose) {
        let Some((contact,t))=self.water.hand_water208 else{return;};
        let retreat=ease((t-0.27)/0.29);
        let dip=ease(t/0.19)*(1.-retreat);
        if dip<=0.001{return;}
        let slide=0.087*ease((t-0.19_f32)/0.15)*(1.-retreat);
        let rotation=super::interior::palm_frame(Vec3::Y,self.rotation()*Vec3::NEG_Z);
        let start=self.eye+self.rotation()*vec3(0.20,-0.24,-0.39);
        let point=start.lerp(contact+vec3(slide,0.023,0.018),dip);
        p.reach(Mat4::from_rotation_translation(rotation,point),[21.,1.,3.,HandSide::Right.sign()]);
        p.brew_hands109=true;
    }

    pub(super) fn water_tick(&mut self,dt:f32) {
        if let Some((i,old))=self.water.additive258 {
            let next=old+dt.clamp(0.,0.10);
            self.water.additive258=(next<if i==0{3.2}else{10.0} && self.water.level>0.14).then_some((i,next));
        }
        if let Some((contact,old))=self.water.foam_trace258{
            let t=old+dt.clamp(0.,0.10);
            self.water.foam_trace258=(t<0.94 && self.water.level>0.10).then_some((contact,t));
        }
        if let Some((contact,old))=self.water.hand_water208 {
            let next=old+dt.clamp(0.,0.10);
            if self.seat!=Some(Object::Bath) || self.water.soak<0.98 || self.motion.is_some() || self.hands_full() {
                self.water.hand_water208=None;
            }else{
                if old<0.19 && next>=0.19{
                    self.water.foam_trace258=Some((contact,0.));
                    self.bath_splash(contact,0.39,"BathBob");
                }
                if old<0.32 && next>=0.32{self.bath_splash(contact+vec3(0.073,0.,0.018),0.25,"BathPlop");}
                self.water.hand_water208=(next<0.58).then_some((contact,next));
            }
        }
        let occupied254=self.tub_occupied254();
        let guest=self.resident.rest.filter(|s|s.bath() && s.progress>0.69).map(|_|self.resident.centre());
        let goal254=self.water.fill_goal254.unwrap_or(1.);
        if self.water.evening251 && (self.water.shower || self.water.handset205.active() || self.water.mixer203.drain!=Drain203::Shut) {
            self.water.evening251=false;self.water.fill_goal254=None;
        }
        let preset254=self.water.evening251;
        // A seating animation/companion is not permission to start a faucet.
        // The separately invoked duck preset keeps its established behaviour.
        let duck_start=self.water.ducks && self.water.mixer203.drain!=Drain203::Open && self.water.level<0.999999 &&
            (self.water.level<=0.00001 || self.water.mixer203.requested);
        let filling=preset254 || duck_start;
        let screen258=self.bath_screen_enabled2();
        let cloth=(!screen258).then(||self.bath_access192.curtain_blocker196());
        let completed254;
        let w=&mut self.water;
        let manual_drain258=w.mixer203.drain==Drain203::Open;
        let (auto,spout)=w.mixer203.tick(&mut w.level,dt,filling,occupied254 || w.ducks && !manual_drain258,w.shower,w.shower_flow);
        completed254=preset254 && w.level>=goal254;
        if completed254 {
            w.level=goal254;
            w.evening251=false;w.fill_goal254=None;
        }
        let auto=auto && !completed254;
        w.filling=auto;
        let plug=if w.mixer203.drain_rate(auto,w.shower)>0. {1.} else {0.};
        let dt258=dt.clamp(0.,0.10);
        w.plug258+=(plug-w.plug258).clamp(-dt258*4.35,dt258*4.35);
        w.spout203=spout;
        w.outlet_heat_tick232(dt,auto);
        let outlet=w.mix_pose203()[0] as usize;
        let power=w.shower_flow*w.rate203();
        w.bath_wet_tick204(dt,outlet,power,if auto {1.} else {spout});
        w.contact258=[0.;4];
        w.glass_run258[2]*=(-dt.clamp(0.,0.15)/9.6).exp();
        w.glass_run258[3]=w.outlet_heat232();
        let [visible,pressure,flow,_]=w.visual_outlet49();
        if visible>0.5 && visible<1.5 && flow>0.015 {
            let from=w.handset205.rig.transform_point3(vec3(6.376,1.609,5.415));
            let dir=w.handset205.rig.transform_vector3(-Vec3::X).normalize_or_zero();
            let hit=bathimpact258::first(from.to_array(),dir.to_array(),pressure,
                smooth(w.level),screen258);
            w.contact258=[hit.p[0],hit.p[1],hit.p[2],hit.kind];
            if hit.kind==bathimpact258::GLASS {
                w.glass_run258[0]=hit.p[2];w.glass_run258[1]=hit.p[1];
                w.glass_run258[2]+=(flow-w.glass_run258[2]).max(0.)*(1.-(-dt.clamp(0.,0.15)*3.8).exp());
            }else if hit.kind==bathimpact258::WATER && power>0.19 && w.ducks {
                let site=vec3(hit.p[0],hit.p[1],hit.p[2]);
                for (j,d) in w.toys.iter_mut().enumerate() {
                    if d.flying || w.held==Some(j) {continue;}
                    let delta=d.at-site;
                    let dist=delta.xz().length();
                    let dir=vec3(delta.x,0.,delta.z).normalize_or_zero();
                    let press=(1.-dist/0.22).clamp(0.,1.)*power;
                    d.velocity=(d.velocity+dir*(press*dt.clamp(0.,0.12)*1.34)).clamp_length_max(0.70);
                }
            }
        }
        let start=if outlet==1{w.shower_sources223()[1]}else{
            // Near-left edge of the rain footprint, ~167mm from its x6.117 axis.
            vec3(5.950,w.height().max(0.151),5.252)
        };
        if let Some(hit)=w.cloth_drop229.surface_tick239(dt,if outlet<2 {power}else{0.},start,cloth) {
            if let Some(audio)=&self.audio {audio.play("BathClothDrops229",hit);}
        }
        for ripple in &mut w.ripples {
            ripple[2]=(ripple[2]+dt).min(1.6);
            if ripple[2]>=1.6 {ripple[3]=0.;}
        }
        w.show=(w.show+if w.ducks {dt/0.53} else {-dt/0.32}).clamp(0.,1.);
        if completed254 && self.around_bath(){
            self.notice(if super::russian(){"Ванна готова"}else{"Bath ready"}.into());
        }
        let w=&mut self.water;
        if w.show<=0. {return;}
        w.squeeze=(w.squeeze-dt).max(0.);
        let steps=(dt*100.).ceil().clamp(1.,12.) as usize;
        let mut impact=None;
        for _ in 0..steps {
            impact=w.step(dt.min(0.12)/steps as f32,self.clock,guest).or(impact);
        }
        if let Some((at,strength,cue))=impact { self.bath_splash(at,strength,cue); }
    }

    pub(super) fn water_pose(&self)->[f32;4] {
        let w=&self.water;
        let agent=self.resident.rest.filter(|s|s.bath()).map_or(0.,|s|s.progress);
        [smooth(w.level),smooth(w.show),w.soak,agent]
    }

    pub(super) fn bath_splash(&mut self,at:Vec3,strength:f32,cue:&str) {
        let pos=vec3(at.x,self.water.height(),at.z);
        self.water.ripples[1]=self.water.ripples[0];
        self.water.ripples[0]=[at.x,at.z,0.,strength];
        self.sound(cue,pos);
    }

    // The leading foot clears the rim before the pelvis settles, in both rigs.
    pub(super) fn bath_transfer(&mut self,old:f32,t:f32,at:Vec3,forward:f32) {
        let entering=t>old;
        if (old<0.70)!=(t<0.70) {
            self.bath_splash(at+Vec3::Z*(0.42*forward),0.38,if entering {"BathStepIn"} else {"BathStepOut"});
        }
        if (old<0.825)!=(t<0.825) {
            self.bath_splash(at,0.87,if entering {"BathEnter"} else {"BathExit"});
        }
    }

    pub(super) fn show_ducks(&mut self,show:bool) {
        self.water.ducks=show;
        if show {
            let h=self.water.height();
            self.water.toys=[0,1].map(|i|{
                let p=if i==0 {vec2(-0.221,-0.147)} else {vec2(0.234,0.236)};
                Duck { at:vec3(BATH.x+p.x,h+0.023,BATH.z+p.y),yaw:if i==0 {0.72} else {-0.94},..Duck::default() }
            });
            if h<0.151 {return;}
        }
        self.bath_splash(BATH,0.43,if show {"BathDucks"} else {"BathLift"});
    }

    fn reachable_ducks(&self)->impl Iterator<Item=(usize,Vec3)>+'_ {
        self.water.toys.iter().enumerate().filter_map(move |(i,d)|{
            let delta=d.at+Vec3::Y*0.064*SIZE[i]-self.eye;
            let dist=delta.length();
            if !self.water.ducks || self.water.show<0.95 || d.flying || self.busy_hand() ||
                d.at.y<self.water.height()-0.033 || !(0.10..self.settings.reach_m).contains(&dist){return None;}
            let (hit,depth)=self.aim_along(self.eye,delta/dist,true,dist);
            (hit.is_none() || hit==Some(Object::Bath) || depth+0.045>=dist).then_some((i,delta))
        })
    }

    pub(super) fn aimed_duck(&self)->Option<usize> {
        let ray=self.rotation()*Vec3::NEG_Z;
        self.reachable_ducks().filter(|&(i,d)|d.dot(ray)>0. && d.cross(ray).length()<SIZE[i]*0.112)
            .min_by(|a,b|a.1.length_squared().total_cmp(&b.1.length_squared())).map(|v|v.0)
    }

    pub(super) fn nearest_duck(&self)->Option<usize> {
        self.aimed_duck().or_else(||self.reachable_ducks()
            .min_by(|a,b|a.1.length_squared().total_cmp(&b.1.length_squared())).map(|v|v.0))
    }

    pub(super) fn squeeze_duck(&mut self) {
        let Some(i)=self.water.held else {return;};
        if self.water.squeeze>0. {return;}
        self.water.squeeze=0.31;
        self.sound(if i==0 {"DuckQuack"} else {"DucklingQuack"},self.duck_grip(0.).0);
    }

    // One wrist path drives the mesh and the release point of the projectile.
    fn duck_grip(&self,t:f32)->(Vec3,f32) {
        let side=self.water.hand.sign();
        let windup=ease(t/0.10);
        let flick=ease((t-0.10)/(RELEASE-0.10));
        let offset=vec3(side*(0.169+0.029*windup-0.068*flick),
            -0.191-0.051*windup+0.108*flick,-0.422+0.081*windup-0.155*flick);
        let mut at=self.eye+self.rotation()*offset;
        if self.seat==Some(Object::Bath) {
            at.y=at.y.max(self.water.height()+0.044+0.086*flick);
            if self.water.soak>0.85 {
                at.x=at.x.clamp(BATH.x-0.306,BATH.x+0.306);
                at.z=at.z.min(BATH.z+0.71);
            }
        }
        (self.body_space.grip(self.eye,at,0.077),self.yaw-side*0.66)
    }

    pub(super) fn duck_step(&mut self,action:Action,prev:f32,t:f32) {
        match action {
            Action::TakeDuck(i) if prev<CATCH && t>=CATCH=>{
                let at=self.water.toys[i].at;
                self.water.hand=self.hand_near(at,BATH);
                self.water.held=Some(i);
                self.water.toys[i].velocity=Vec3::ZERO;
                self.water.toys[i].resurfacing=false;
                self.bath_splash(at,0.32,"BathLift");
            }
            Action::TossDuck(i) if prev<RELEASE && t>=RELEASE && self.water.held==Some(i)=>{
                let (from,yaw)=self.duck_grip(RELEASE);
                self.water.held=None;
                let h=self.water.height();
                let ray=self.rotation()*Vec3::NEG_Z;
                let travel=if ray.y< -0.05 {(self.eye.y-h)/-ray.y} else {1.15};
                let mut aim=(self.eye+ray*travel.clamp(0.15,2.4)).xz();
                if let Some(s)=self.resident.support().filter(|p|p.bath) {
                    if (aim.y-s.pivot.z).abs()<0.27 {aim.y=s.pivot.z+0.28;}
                }
                let landing=inside(aim,smooth(self.water.level),SIZE[i]);
                let end=vec3(landing.x,h+0.023*SIZE[i],landing.y);
                let flight=0.245+((from.y-end.y).max(0.)/4.905).sqrt();
                let velocity=(end-from)/flight+Vec3::Y*(4.905*flight);
                self.water.toys[i]=Duck {at:from,velocity,yaw,spin:self.water.hand.sign()*2.9,flying:true,resurfacing:false};
                self.water.squeeze=0.;
            }
            _=>{}
        }
    }

    pub(super) fn duck_pose(&self,pose:&mut super::interior::Pose) {
        if self.water.show<=0. {return;}
        let m=self.motion.as_ref();
        let toss=m.filter(|m|matches!(m.action,Action::TossDuck(_)));
        let take=m.and_then(|m|if let Action::TakeDuck(i)=m.action {Some((i,m.time))} else {None});
        let (hand_at,hand_yaw)=self.duck_grip(toss.map_or(0.,|m|m.time));
        let pressure=ease((0.31-self.water.squeeze)/0.068)*ease(self.water.squeeze/0.177);
        let show=smooth(self.water.show);
        for (i,d) in self.water.toys.iter().enumerate() {
            let held=self.water.held==Some(i);
            let mut at=d.at+Vec3::Y*((1.-show)*0.136);
            let mut yaw=d.yaw;
            let mut roll=if d.flying {d.velocity.y*0.165} else {
                0.066*(self.clock*2.3+i as f32*1.4).sin()+d.velocity.y*0.36
            };
            if held {
                let u=take.map_or(1.,|(_,t)|ease((t-CATCH)/0.52));
                at=at.lerp(hand_at,u)+Vec3::Y*(0.142*(u*std::f32::consts::PI).sin());
                yaw+=(hand_yaw-yaw).sin().atan2((hand_yaw-yaw).cos())*u;
                roll*=1.-u;
            }
            let press=if held {pressure} else {0.};
            let rotation=Quat::from_rotation_y(yaw)*Quat::from_rotation_x(roll);
            let scale=vec3(1.-0.236*press,1.-0.105*press,1.+0.092*press);
            pose.ducks[i]=Mat4::from_scale_rotation_translation(scale*show,rotation,at);
            let reaching=take.is_some_and(|(j,_)|i==j);
            if !held && !reaching {continue;}
            let weight=take.map_or(1.,|(_,t)|ease(t/CATCH));
            let side=if held {self.water.hand} else {self.hand_near(at,BATH)};
            // A floating toy may face away from the player or roll freely.
            let wrist=Quat::from_rotation_y(self.yaw-side.sign()*0.66);
            Self::duck_hand(pose,at,wrist,side,i,weight,press);
        }
        if let Some(m)=toss.filter(|m|m.time>=RELEASE) {
            let Action::TossDuck(i)=m.action else {return;};
            let weight=1.-ease((m.time-RELEASE)/(m.duration-RELEASE));
            let at=hand_at+(self.rotation()*vec3(self.water.hand.sign()*0.083,-0.118,0.106)-Vec3::Y*0.136)*(1.-weight);
            Self::duck_hand(pose,at,Quat::from_rotation_y(hand_yaw),self.water.hand,i,weight,0.);
        }
    }

    fn duck_hand(pose:&mut super::interior::Pose,at:Vec3,rot:Quat,side:HandSide,i:usize,weight:f32,press:f32) {
        // CupGrip wraps a 62 mm radius. Match the wings, keeping the wrist
        // full size for the duckling and tightening the fingers on squeeze.
        let size=SIZE[i];
        let scale=vec3((0.32+0.898*size)*(1.-0.208*press),0.928,0.26+0.956*size);
        let offset=vec3(0.,0.027*size,0.)+vec3(0.,0.136,0.061)*(1.-weight);
        pose.hand=Mat4::from_rotation_translation(rot,at)*side.mirror()
            *Mat4::from_translation(offset)*Mat4::from_scale(scale);
        pose.contact=[60.,weight,0.,side.sign()];
    }
}

#[cfg(feature="room-dev")]
fn probe251(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers};
    let mut log=String::new();
    for (name,eye,point,axis,step) in [
        ("mixer",vec3(5.305,1.58,5.239),SHOWER_CONTROL,Vec3::Z,0.038),
        ("basin",vec3(4.88,1.44,5.86),super::bathdaily203::TARGET[0].0,Vec3::X,0.055),
        ("soap",vec3(5.00,1.44,5.87),super::bathdaily203::TARGET[1].0,Vec3::X,0.018)] {
        for j in -2..=2 {
            let mut r=Room::default();r.has_resident=false;r.eye=eye;
            let d=(point+axis*(j as f32*step)-eye).normalize();
            r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
            let ctx=egui::Context::default();
            let view=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
            let _=ctx.run(egui::RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|cx|cx.input(|i|r.compact_interaction_input(i,view)));
            for _ in 0..60{r.tick(0.016);}
            let ok=if name=="mixer"{r.water.shower}else{r.bath_daily203.is_running204()};
            if name=="mixer" && ok{
                let _=egui::Context::default().run(egui::RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|cx|cx.input(|i|r.compact_interaction_input(i,view)));
                for _ in 0..70{r.tick(0.016);}
                assert!(!r.water.shower,"mixer failed to stop at {j}");
            }
            log.push_str(&format!("{name} {j} active={ok}\n"));
        }
    }
    std::fs::write(out.join("press251.txt"),&log).unwrap();
    assert_eq!(log.matches("active=true").count(),15,"{log}");
    let mut r=Room::default();r.has_resident=false;r.eye=vec3(5.305,1.58,5.239);
    let rail=(vec3(6.436,1.15,5.22)-r.eye).normalize();
    r.yaw=(-rail.x).atan2(-rail.z);r.pitch=rail.y.asin();
    assert!(r.target()==Some(Object::Shower));
    let d=(SHOWER_CONTROL-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    for keys in [false,true]{
        r.show_interaction_keys=keys;
        let ctx=egui::Context::default();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        let mods=Modifiers::SHIFT;
        let events=vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:mods}];
        let _=ctx.run(egui::RawInput{events,modifiers:mods,screen_rect:Some(rect),..Default::default()},
            |cx|cx.input(|i|r.compact_interaction_input(i,rect)));
        assert!(r.wheel==Some(Object::Shower) && !r.water.shower,"Shift+E must open mixer settings without starting water");
        r.wheel=None;
    }
    let start=|r:&mut Room|{
        let c=r.actions(Object::Shower).into_iter().find(|c|c.action==Action::BathEvening251).unwrap();
        r.choose(c);
        assert!(r.water.evening251 && r.home.bath_night192 && !r.home.lights[3]);
    };
    start(&mut r);
    for _ in 0..20{r.water_tick(0.02);}
    assert!(r.cancel_bath_action203());
    let kept=r.water.level;
    for _ in 0..50{r.water_tick(0.02);}
    assert!(kept>0. && kept==r.water.level && !r.water.filling);
    start(&mut r);
    for _ in 0..120{r.water_tick(0.02);}
    assert!(!r.water.evening251 && !r.water.filling && r.water.level==1.);
    r.water.shower=true;r.drink.held=true;
    assert!(r.target()==Some(Object::Shower));
    let stop=r.actions(Object::Shower).into_iter().find(|c|c.action==Action::Off).unwrap();
    r.choose(stop);
    assert!(!r.water.shower && r.drink.held);
    r.bath_preset251=true;r.water.mixer203.outlet=Outlet203::Hand;r.water.mixer203.strength=Strength203::Gentle;
    let mut next=Room::default();
    next.load_bath_comfort2(serde_json::from_slice(&serde_json::to_vec(&r.bath_comfort2()).unwrap()).unwrap());
    assert!(next.water.mixer203.outlet==Outlet203::Hand && next.water.mixer203.strength==Strength203::Gentle && !next.water.shower && next.water.level==0.);
    std::fs::write(out.join("evening251.txt"),"PASS cancel, retain, fill, stop holding mug, restore settings").unwrap();
}
#[cfg(feature="room-dev")]
pub(super) fn verify_mix203(out:&std::path::Path){
    use std::sync::OnceLock;
    static DONE:OnceLock<()> = OnceLock::new();
    DONE.get_or_init(||{
        use Action::*;
        probe251(out);
        let mut r=Room::default(); r.has_resident=false;
        r.eye=vec3(5.305,1.58,5.239);
        let ray=(SHOWER_CONTROL-r.eye).normalize();
        r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
        assert!(r.target()==Some(Object::Shower));
        assert_eq!(r.water.mix_pose203()[..3],[0.,0.72,0.54]);
        for (a,axis,values) in [(BathRoute203,0,[1.,2.,0.]),(BathFlow203,1,[1.,0.44,0.72]),(BathHeat203,2,[1.,0.,0.54])] {
            for v in values{
                assert!(r.available(Object::Shower).contains(&a));
                let c=r.actions(Object::Shower).into_iter().find(|c|c.action==a).unwrap();
                r.choose(c);
                assert_eq!(r.water.mix_pose203()[axis],v);
            }
        }
        r.eye=vec3(5.32,1.58,5.75);
        let ray=(vec3(5.92,0.50,5.75)-r.eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
        assert!(r.target()==Some(Object::Bath));
        for expect in [Drain203::Open,Drain203::Shut]{
            let c=r.actions(Object::Bath).into_iter().find(|c|c.action==BathDrain203).unwrap();
            r.choose(c);
            assert!(r.water.mixer203.drain==expect);
        }
        std::fs::write(out.join("bath-water-controls203.txt"),"PASS: actual mixer and bathtub aim, native choices select three outlets, flow/temperature presets, and drain.").expect("mixer QA report");
    });
}

#[cfg(feature="room-dev")]
pub(super) fn hand_water_probe208(out:&std::path::Path) {
    let mut r=Room::default();
    r.has_resident=false;r.seat=Some(Object::Bath);r.water.soak=1.;r.eye=r.soak_eye();
    r.water.level=1.;
    for bx in [-0.13,0.04,0.16] {
        for bz in [-0.49,-0.25,0.02,0.25,0.46] {
            let at=vec3(BATH.x+bx,r.water.height(),BATH.z+bz);
            let dir=(at-r.eye).normalize();
            r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();r.clamp_seated_view();
            if !r.hand_water_start208(){continue;}
            let (hit,_)=r.water.hand_water208.unwrap();
            for _ in 0..22{r.water_tick(0.016);}
            assert!((r.water.ripples[1][0]-hit.x).abs()<0.005
                && (r.water.ripples[0][0]-hit.x-0.073).abs()<0.005);
            for _ in 0..30{r.water_tick(0.016);}
            assert!(r.water.hand_water208.is_none());
            r.water.held=Some(0);assert!(!r.hand_water_start208());
            r.water.held=None;r.water.level=0.;assert!(!r.hand_water_start208());
            std::fs::write(out.join("bath-handwater208.txt"),"PASS: real aim at seated water plane, two local contacts, safe return, and no activation with duck or empty tub.").unwrap();
            return;
        }
    }
    panic!("no playable water contact from the seated view");
}

impl Room{
    pub(in crate::ui) fn load_bath_comfort2(&mut self,p:crate::profile::RoomBathComfort2){
        self.bath_quiet2=p.quiet; self.bath_memory2=p.remember;
        self.book_spread258=p.book_spread258.unwrap_or(0).min(2);
        use super::bathcomfort2::heat_memory;
        self.water.mixer203.heat=match heat_memory(p.remember,p.last_heat){
            Some(0)=>Heat203::Cold,Some(2)=>Heat203::Hot,_=>Heat203::Warm,
        };
        self.water.fine_c258=p.last_heat.filter(|x|p.remember && (20..=42).contains(x)).map(|x|x as u8);
        self.water.quick_saved258=p.quick258.filter(|[o,pres,t]|p.remember && *o<=1 && *pres<=2 && (20..=42).contains(t));
        self.bath_preset251=p.shower251.is_some();
        if let Some([outlet,strength])=p.shower251 {
            self.water.mixer203.outlet=match outlet {1=>Outlet203::Hand,2=>Outlet203::Spout,_=>Outlet203::Rain};
            self.water.mixer203.strength=match strength {0=>Strength203::Gentle,2=>Strength203::Strong,_=>Strength203::Normal};
        }
    }
    pub(in crate::ui) fn bath_thermometer232(&self)->(u8,Option<u8>){
        let w=&self.water;
        let target=Water::heat_c232(w.temperature203()).round() as u8;
        let live=(w.filling || w.shower_flow>0.035).then(||Water::heat_c232(w.outlet_heat232()).round() as u8);
        (target,live)
    }
    pub(in crate::ui) fn bath_comfort2(&self)->crate::profile::RoomBathComfort2{
        let h=match self.water.mixer203.heat{Heat203::Cold=>0,Heat203::Warm=>1,Heat203::Hot=>2};
        crate::profile::RoomBathComfort2{remember:self.bath_memory2,
            last_heat:if self.bath_memory2{self.water.fine_c258.map(i64::from).or((h!=1).then_some(h))}else{None},
            quick258:if self.bath_memory2{self.water.quick_saved258}else{None},
            shower251:self.bath_preset251.then(||[self.water.mixer203.outlet.id() as u8,
                match self.water.mixer203.strength{Strength203::Gentle=>0,Strength203::Normal=>1,Strength203::Strong=>2}]),
            quiet:self.bath_quiet2,book_spread258:(self.book_spread258>0).then_some(self.book_spread258)}
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify_comfort2(out:&std::path::Path) {
    use crate::profile::{Profile,RoomBathComfort2};
    let old:Profile=serde_json::from_str("{}").unwrap();
    assert!(old.room_bath_comfort2.remember && !old.room_bath_comfort2.quiet);
    for (code,heat) in [(0,Heat203::Cold),(1,Heat203::Warm),(2,Heat203::Hot)]{
        let mut original=Room::default();
        original.water.mixer203.heat=heat;
        original.water.shower=true;
        original.water.shower_flow=0.8;
        original.bath_quiet2=true;
        let mut p=Profile::default();
        p.room_bath_comfort2=original.bath_comfort2();
        let reopened:Profile=serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        let mut fresh=Room::default();
        fresh.load_bath_comfort2(reopened.room_bath_comfort2);
        assert_eq!(fresh.water.mixer203.heat,heat);
        assert!(fresh.bath_quiet2);
        assert!(!fresh.water.shower && fresh.water.shower_flow==0. && fresh.water.level==0.);
        assert_eq!(fresh.bath_comfort2().last_heat,if code==1{None}else{Some(code)});
        let before=fresh.water.mix_pose203();
        fresh.bath_quiet2=false;
        assert_eq!(before,fresh.water.mix_pose203());
    }
    let mut room=Room::default();
    room.load_bath_comfort2(RoomBathComfort2{remember:false,last_heat:Some(2),shower251:None,book_spread258:None,quick258:None,quiet:false});
    assert_eq!(room.water.mixer203.heat,Heat203::Warm);
    assert_eq!(room.bath_comfort2().last_heat,None);
    std::fs::write(out.join("bathcomfort2-native.txt"),"Older and current profile roundtrips: cold/warm/hot, quiet preference, opt-out. Valve stays off and quiet does not alter mixer pose.").unwrap();
}

#[cfg(feature="room-dev")]
pub(super) fn verify_thermo232(out:&std::path::Path){
    let mut r=Room::default();r.water.mixer203.heat=Heat203::Hot;
    assert_eq!(r.bath_thermometer232(),(42,None));
    r.water.shower=true;r.water.shower_flow=1.;
    assert_eq!(r.bath_thermometer232(),(42,Some(20)));
    for _ in 0..36 {r.water_tick(0.10);}
    assert!(r.bath_thermometer232().1.is_some_and(|x|x>=41));
    r.water.mixer203.heat=Heat203::Cold;r.water_tick(0.05);
    assert!(r.bath_thermometer232().1.is_some_and(|x|x>33));
    for _ in 0..36 {r.water_tick(0.10);}
    assert_eq!(r.bath_thermometer232(),(20,Some(20)));
    assert!(r.water.shower && r.water.rate203()==0.72);
    std::fs::write(out.join("bath-thermometer232.txt"),"PASS: target and actual diverge at the cold start and converge; changing the target does not change pressure or the valve.").unwrap();
}

#[cfg(feature="room-dev")]
pub(super) fn verify_cloth239(out:&std::path::Path) {
    let mut r=Room::default();
    r.bath_access192.curtain_write196(1.,true);
    let start=vec3(5.950,0.430,5.252); // full tub; an empty tub cannot throw drops this high
    let mut hit=0;
    for _ in 0..500 {
        let cloth=(!r.bath_screen_enabled2()).then(||r.bath_access192.curtain_blocker196());
        hit+=usize::from(r.water.cloth_drop229.surface_tick239(0.01,1.,start,cloth).is_some());
    }
    assert!(hit>0,"baseline cloth must really intercept water");
    r.set_decor(crate::profile::DecorSettings{bath_screen2:true,..Default::default()});
    for _ in 0..500 {
        let cloth=(!r.bath_screen_enabled2()).then(||r.bath_access192.curtain_blocker196());
        assert!(r.water.cloth_drop229.surface_tick239(0.01,1.,start,cloth).is_none());
        assert!(r.water.cloth_drop229.flight.is_none());
    }
    r.set_decor(Default::default());
    let mut restored=0;
    for _ in 0..500 {
        let cloth=(!r.bath_screen_enabled2()).then(||r.bath_access192.curtain_blocker196());
        restored+=usize::from(r.water.cloth_drop229.surface_tick239(0.01,1.,start,cloth).is_some());
    }
    assert!(restored>0);
    std::fs::write(out.join("bath-cloth-glass239.txt"),format!("PASS cloth hits {hit}; zero cloth hits and no pending packet behind glass; cloth hits restored {restored}.")).unwrap();
}


#[cfg(feature="room-dev")]
pub(super) fn verify_tub254(out:&std::path::Path){
    use Action::*;
    let mut r=Room::default();r.has_resident=false;
    r.eye=vec3(5.32,1.58,5.75);
    let to=vec3(5.92,0.50,5.75);
    let ray=(to-r.eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
    assert!(r.target()==Some(Object::Bath));
    let press=|r:&mut Room,a| {
        let choice=r.actions(Object::Bath).into_iter().find(|c|c.action==a).expect("real bathtub action");
        r.choose(choice);
    };
    let frame=|r:&mut Room,n|for _ in 0..n {r.water_tick(0.016);r.tick(0.016);};
    press(&mut r,BathHalf254);frame(&mut r,120);
    assert!(r.water.level==0.5 && !r.water.filling && !r.water.evening251);
    press(&mut r,BathFull254);frame(&mut r,15);
    assert!((0.5..1.).contains(&r.water.level) && r.water.evening251);
    press(&mut r,BathFillStop254);let stop=r.water.level;frame(&mut r,120);
    assert!(r.water.level==stop && !r.water.filling);
    press(&mut r,BathFull254);frame(&mut r,120);
    assert!(r.water.level==1. && !r.water.filling);
    r.water.level=0.37;r.water.mixer203.drain=Drain203::Auto;
    r.seat=Some(Object::Bath);r.water.soak=0.;r.eye=r.soak_eye();
    r.act(Object::Bath,super::actions::Step::plain(Soak),r.settings.gesture);frame(&mut r,120);
    assert!(r.water.soak>0.25 && r.water.level==0.37 && !r.water.filling);
    assert!(!r.available(Object::Bath).contains(&BathDrain203) && r.tub_reason254().is_some());
    r.act(Object::Bath,super::actions::Step::plain(BathDrain203),r.settings.gesture);
    assert!(r.water.mixer203.drain==Drain203::Auto && r.water.level==0.37);
    r.water.mixer203.drain=Drain203::Open;frame(&mut r,1);
    assert!(r.water.mixer203.drain==Drain203::Auto && r.water.level==0.37 && r.water.drain_sound223().is_none());
    r.seat=None;r.motion=None;r.water.soak=0.;r.eye=vec3(5.32,1.58,5.75);
    frame(&mut r,21);
    assert!(r.water.level<0.37 && !r.water.filling);
    std::fs::write(out.join("tub254.txt"),"PASS: real bathtub choices run Half/Full/Stop; actual partial entry keeps 37%; seated manual drain refused; Open in use safely becomes Auto; automatic drain resumes after exit.").unwrap();
}

#[cfg(feature="room-dev")]
pub(super) fn verify_tub258(out:&std::path::Path){
    let mut r=Room::default();r.has_resident=false;
    r.seat=Some(Object::Bath);r.water.soak=1.;
    r.standing=vec3(5.37,1.58,5.79);r.eye=r.soak_eye();
    let to=r.tub_exit258().expect("supported exit");
    assert!((to.x-5.103).abs()<0.07 && (to.z-5.879).abs()<0.20 && r.walkable(to));
    r.show_ducks(true);r.water.show=1.;r.water.held=Some(0);r.water.level=0.45;
    r.act(Object::Bath,super::actions::Step::plain(Action::Stand),r.settings.gesture);
    for _ in 0..355{r.water_tick(0.016);r.tick(0.016);}
    assert!(r.seat.is_none() && r.water.held==Some(0) && r.eye.distance(to)<0.007);
    r.water.held=None;
    r.water.mixer203.drain=Drain203::Open;
    for _ in 0..355{r.water_tick(0.016);}
    assert!(r.water.level==0. && !r.water.filling && r.water.ducks && r.water.show==1.);
    assert!(r.water.toys.iter().all(|d|d.at.is_finite() && d.at.y>=0.117));
    std::fs::write(out.join("tub258.txt"),"PASS: supports collision-checked mat exit with the original duck; an explicit drain leaves both toys in a dry tub without refilling.").unwrap();
}

#[cfg(feature="room-dev")]
pub(super) fn verify_dose258(out:&std::path::Path){
    for i in [0_u8,1]{
        let mut r=Room::default();
        r.has_resident=false;r.seat=Some(Object::Bath);r.water.soak=1.;r.water.level=0.5;
        r.water.mixer203.drain=Drain203::Shut;
        r.eye=r.soak_eye();
        let pin=DOSE258[i as usize].0;
        let ray=(pin-r.eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
        assert!(r.tub_dose258()==Some(i) && r.target()==Some(Object::Bath),"physical bottle {i} misses at {:?}; depth {}",r.eye,r.aim(true).1);
        r.act(Object::Bath,super::actions::Step::plain(Action::BathDose258(i)),r.settings.gesture);
        for _ in 0..72{r.water_tick(0.016);r.tick(0.016);}
        let mat=r.tub_dose_mesh258();
        assert!(mat[i as usize].transform_point3(pin).x<pin.x-0.20 && mat[1-i as usize]==Mat4::IDENTITY);
        assert_eq!(r.water.additive258()[3],(i+1) as f32);
        for _ in 0..700{r.water_tick(0.016);r.tick(0.016);}
        assert!(r.water.additive258()[3]==0. && r.tub_dose_mesh258()==[Mat4::IDENTITY;2] && r.water.level==0.5);
    }
    std::fs::write(out.join("tub-dose258.txt"),"PASS: both original bottles target, tip, dose once, return; effects expire, water volume unchanged.").unwrap();
}
