use super::{Action,HandSide,Mat4,Object,Room,Vec3,vec3,interior::{Pose,palm_frame}};
pub(super) const FOLD:Vec3=Vec3::new(4.165,1.127,6.279);
pub(super) const ON:Vec3=Vec3::new(4.235,0.326,6.203);
const SECONDS:f32=2.05;
#[derive(Clone,Copy)]
struct Move { to_shelf:bool, age:f32, eye:Vec3, towel254:bool }
#[derive(Default)]
pub(super) struct Liner { stowed:bool, m:Option<Move>, damp:f32 }
fn ss(a:f32,b:f32,x:f32)->f32 { let q=((x-a)/(b-a)).clamp(0.,1.);q*q*(3.-2.*q) }
pub(super) fn path(p:f32)->(Vec3,f32){
    let p=p.clamp(0.,1.);
    let fold=ss(0.67,0.94,p);
    (vec3(0.210*ss(0.27,0.43,p)*(1.-ss(0.75,1.,p))-0.037*ss(0.78,1.,p),
          0.348*ss(0.,0.27,p)+0.775*ss(0.43,0.74,p)-0.0299*ss(0.89,1.,p),
          0.076*ss(0.77,1.,p)),fold)
}
impl Liner{
    pub(super) fn running(&self)->bool{self.m.is_some()}
    pub(super) fn stowed(&self)->bool{self.stowed}
    fn p(&self)->f32{self.m.map_or(if self.stowed{1.}else{0.},|m|if m.to_shelf{m.age/SECONDS}else{1.-m.age/SECONDS})}
    pub(super) fn pose(&self)->[f32;4]{
        [self.p(),if self.m.is_some(){1.}else{0.},if self.stowed{1.}else{0.},self.damp]
    }
}
impl Room{
    pub(super) fn bath_liner204_anchor(&self)->(Vec3,Vec3){
        if self.bath_liner204.stowed{(FOLD,vec3(0.074,0.014,0.040))}
        else{(ON,vec3(0.095,0.032,0.119))}
    }
    fn bath_liner204_available(&self,towel254:bool)->bool{
        if self.laundry_occupies_basket225(){return false;}
        let e=self.eye;
        self.flight.is_none() && self.seat.is_none() && self.motion.is_none() && self.carry.is_none()
        && (if towel254{self.towel_held_used254()}else{!self.busy_hand() && !self.hands_full()})
        && !self.bath_daily203.is_running204()
        && (4.36..5.05).contains(&e.x) && (5.83..6.54).contains(&e.z)
        && e.distance(self.bath_liner204_anchor().0)<=self.settings.reach_m.min(1.55)
    }
    pub(super) fn bath_liner204_can(&self)->bool{
        self.bath_liner204.stowed && !self.bath_liner204.running() && self.bath_liner204_available(false)
    }
    pub(super) fn bath_liner204_do(&mut self){
        if self.bath_liner204_can() && self.target()==Some(Object::BathLiner204) {
            self.bath_liner204.m=Some(Move{to_shelf:!self.bath_liner204.stowed,age:0.,eye:self.eye,towel254:false});
        }
    }
    pub(super) fn bath_liner_towel_allowed254(&self)->bool {
        self.bath_liner204.stowed && !self.bath_liner204.running() && self.bath_liner204_available(true)
    }
    pub(super) fn bath_liner_start_towel254(&mut self) {
        if self.bath_liner_towel_allowed254(){
            self.bath_liner204.m=Some(Move{to_shelf:false,age:0.,eye:self.eye,towel254:true});
        }
    }
    #[cfg(feature="room-dev")]
    pub(super) fn bath_liner_fixture254(&mut self){self.bath_liner204.stowed=true;}
    pub(super) fn bath_liner204_words(&self)->(&'static str,&'static str){
        if self.bath_liner204.stowed{("Вернуть мешок в корзину","Return laundry liner")}
        else{("Снять мешок для белья","Remove and fold liner")}
    }
    pub(super) fn bath_liner_cancel205(&mut self)->bool{
        let Some(m)=self.bath_liner204.m.as_mut() else{return false;};
        if m.to_shelf!=self.bath_liner204.stowed {
            m.to_shelf=!m.to_shelf;
            m.age=(SECONDS-m.age).clamp(0.,SECONDS);
        }
        true
    }
    pub(super) fn bath_liner204_tick(&mut self,dt:f32){
        if !dt.is_finite() || dt<=0.{return;}
        let dt=dt.min(0.10);
        let humid=self.bath_air203.uniforms().0[0];
        // This towel is outside direct spray. Only substantial room humidity
        // and sustained shower use can add weight; dry air restores its drape.
        let shower=self.water.shower_flow;
        let want=(0.74*ss(0.22,0.76,humid)+0.16*ss(0.35,0.90,shower)).clamp(0.,1.);
        let w=&mut self.bath_liner204.damp;
        *w+=(want-*w)*(1.-(-dt/(if want>*w{18.}else{44.})).exp());
        let Some(mut m)=self.bath_liner204.m else{return};
        if self.eye.distance(m.eye)>0.25 || !self.bath_liner204_available(m.towel254){
            self.bath_liner204.m=None;return;
        }
        m.age+=dt;
        if m.age>=SECONDS{
            self.bath_liner204.stowed=m.to_shelf;self.bath_liner204.m=None;
            if m.towel254 && !m.to_shelf{self.bath_towel_deposit_after_liner254();}
        }
        else{self.bath_liner204.m=Some(m);}
    }
    pub(super) fn bath_liner204_hands(&self,p:&mut Pose)->bool{
        let Some(m)=self.bath_liner204.m else{return false};
        let t=(m.age/SECONDS).clamp(0.,1.);
        let u=ss(0.,0.13,t)*(1.-ss(0.84,1.,t));
        let (offset,fold)=path(self.bath_liner204.p());
        let focus=vec3(4.202,0.014+(0.349)*(1.-0.9258*fold),6.203)+offset;
        p.contact=[0.;4];p.free_contact=[0.;4];p.brew_hands109=u>0.01;
        if m.towel254{self.towel_player_pose204(p);}
        for (j,side) in [HandSide::Left,HandSide::Right].into_iter().enumerate(){
            // Right hand continues holding the single service towel.
            if m.towel254 && j==1{continue;}
            let at=focus+vec3((2.*j as f32-1.)*0.082*(1.-0.28*fold),0.,-0.010);
            let rot=palm_frame(-Vec3::Y,-Vec3::Z);
            let dest=at-rot*vec3(0.023*side.sign(),-0.025,0.049);
            let idle=self.eye+self.rotation()*vec3(0.15*side.sign(),-0.25,-0.35);
            p.reach(Mat4::from_rotation_translation(rot,idle.lerp(dest,u))*side.mirror(),
                    [if j==0{21.}else{23.},u,1.95,side.sign()]);
        }
        true
    }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    let mut r=Room::default();
    assert!(!r.bath_liner204_can(),"empty hamper has no fold prompt");
    r.bath_liner_fixture254();
    for stowed in [true]{
        assert_eq!(r.bath_liner204.stowed(),stowed);
        r.eye=vec3(4.53,1.49,5.99);
        let d=(r.bath_liner204_anchor().0-r.eye).normalize();
        r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        assert!(r.target()==Some(Object::BathLiner204),"liner native ray");
        let ctx=egui::Context::default();
        let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},
         |ctx|ctx.input(|input|r.compact_interaction_input(input,screen)));
        assert!(r.bath_liner204.running(),"liner native E");
        for _ in 0..120{r.bath_liner204_tick(0.020);}
        assert_eq!(r.bath_liner204.stowed(),!stowed);
    }
    std::fs::write(out.join("bathliner204-native.txt"),"PASS: empty hamper has no fold action; legacy folded liner target + E restores").unwrap();
}

#[cfg(feature="room-dev")]
pub(super) fn visual_wear215(r:&mut Room,mode:&str)->[f32;3]{
    // Integrate the same timers as gameplay. No arbitrary shader values are injected.
    let start=matches!(mode,"wet"|"dry15"|"dry60"|"dry180");
    r.bath_air203.visual203(if start{"steam"}else{"dry"});
    r.water.shower_flow=if start{1.}else{0.};
    r.water.visual_wet202("empty");
    if start {
        for _ in 0..800{
            r.bath_liner204_tick(0.10);
            r.water.bath_wet_tick204(0.10,0,0.92,0.);
        }
    }
    r.water.shower_flow=0.;
    r.bath_air203.visual203("dry");
    let secs=match mode{"dry15"=>15,"dry60"=>60,"dry180"=>180,_=>0};
    for _ in 0..secs*10{
        r.bath_liner204_tick(0.10);
        r.water.bath_wet_tick204(0.10,0,0.,0.);
    }
    r.bath_liner204.stowed=mode=="fold";
    [r.water.wet_marks204[0],r.bath_liner204.pose()[3],if r.bath_liner204.stowed{1.}else{0.}]
}
#[cfg(feature="room-dev")]
pub(super) fn verify_wear215(out:&std::path::Path){
    let vals=["wet","dry15","dry60","dry180","fold"].map(|m|visual_wear215(&mut Room::default(),m));
    for c in 0..2 {
        assert!(vals[0][c]>0.80 && vals[1][c]>vals[2][c] && vals[2][c]>vals[3][c] && vals[3][c]<0.03,"damp recovery {vals:?}");
    }
    assert_eq!(vals[4],[0.,0.,1.]);
    std::fs::write(out.join("bath-wear215.txt"),format!("Columns enamel wetness, material moisture, fold. Real ticks at 0, 15, 60, 180 seconds + fold: {vals:?}")).unwrap();
}
