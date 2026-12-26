// Bath air never transports across the room partitions. Scene values are normalized.
use super::{Action,Object,Room,Vec3,vec3};
const GLASS_Z:f32=6.859;
pub(super) const FAN:Vec3=Vec3::new(4.103,1.240,6.395);
const MIRROR:Vec3=Vec3::new(4.881,1.6215,GLASS_Z);
const WIPE_REACH:f32=0.94;

#[derive(Clone,Copy,Default)]
struct Wipe { x:f32,y:f32,life:f32 }
#[derive(Clone,Copy,Default)]
struct FingerTrace258 { points:[f32;4],life:f32 }
#[derive(Default)]
pub(super) struct Air {
    steam:f32,
    condensate:f32,
    fan:f32,
    wet_tile:f32,
    wipes:[Wipe;2],
    finger258:Option<(Vec3,Vec3)>,
    trace258:[FingerTrace258;12],
    next258:usize,
}
fn move_toward(x:f32,y:f32,dt:f32)->f32 {
    x+(y-x)*(1.-(-dt).exp())
}
fn gate(v:f32,a:f32,b:f32)->f32 {
    let u=((v-a)/(b-a)).clamp(0.,1.); u*u*(3.-2.*u)
}
impl Air {
    fn tick(&mut self,heat:f32,flow:f32,fan:bool,dt:f32) {
        let dt=dt.clamp(0.,0.16);
        self.fan=move_toward(self.fan,if fan{1.}else{0.},3.2*dt);
        let exhaust=self.fan;
        let heat=gate(heat,0.44,0.93);
        let emission=(heat*flow.clamp(0.,1.)).clamp(0.,1.);
        self.steam=(self.steam+dt*(0.165*emission*(1.-self.steam)-(0.021+0.116*exhaust)*self.steam)).clamp(0.,1.);
        let wet=gate(self.steam,0.09,0.68);
        self.condensate=(self.condensate+dt*(0.136*wet*(1.-0.62*exhaust)*(1.-self.condensate)-
            (0.028+0.105*exhaust)*(1.-0.47*emission)*self.condensate)).clamp(0.,1.);
        for w in &mut self.wipes {w.life=(w.life-dt*(0.021+0.070*wet)).max(0.);}
        // Condensation regrows fastest during a steamy shower and slows as
        // the physical fan drops vapor; a dry mirror stores no trace.
        let regrow=dt*0.112*gate(self.steam,0.34,0.78)*(1.-0.64*exhaust);
        for w in &mut self.trace258 {w.life=(w.life-regrow).max(0.);}
        if self.condensate<0.012 {self.trace258=[FingerTrace258::default();12];}
    }
    fn segment258(&mut self,a:Vec3,b:Vec3) {
        self.trace258[self.next258]=FingerTrace258{points:[a.x,a.y,b.x,b.y],life:1.};
        self.next258=(self.next258+1)%self.trace258.len();
    }
    pub(super) fn trace_uniform258(&self)->([[f32;4];12],[[f32;4];3], [f32;4]){
        let segments=self.trace258.map(|s|s.points);
        let mut life=[[0.;4];3];
        for (i,s) in self.trace258.iter().enumerate(){life[i/4][i%4]=s.life;}
        let live=self.finger258.map_or([0.;4],|(a,b)|[a.x,a.y,b.x,b.y]);
        (segments,life,live)
    }
    pub(super) fn finger_contact258(&self)->Option<Vec3>{
        self.finger258.map(|(_,b)|b)
    }
    fn release258(&mut self) {
        if let Some((a,b))=self.finger258.take(){
            if a.distance_squared(b)>0.00001{self.segment258(a,b);}
        }
    }
    fn wipe(&mut self,x:f32,y:f32) {
        self.wipes[1]=self.wipes[0];
        self.wipes[0]=Wipe{x,y,life:1.};
    }
    pub(super) fn uniforms(&self)->([f32;4],[f32;4],[f32;4]) {
        let [a,b]=self.wipes;
        ([self.steam,self.condensate,self.fan,self.wet_tile],[a.x,a.y,a.life,0.],[b.x,b.y,b.life,0.])
    }
    #[cfg(feature="room-dev")]
    pub(super) fn visual203(&mut self,mode:&str) {
        match mode {
            "dry"=>{*self=Self::default();}
            "steam"=>{self.steam=0.80;self.condensate=0.82;}
            "wipe"=>{self.steam=0.80;self.condensate=0.82;self.wipe(4.88,1.58);}
            "finger258"|"finger-live258"=>{
                self.steam=0.90;self.condensate=0.94;
                let a=vec3(4.744,1.527,GLASS_Z);
                let b=vec3(4.848,1.652,GLASS_Z);
                let c=vec3(5.025,1.557,GLASS_Z);
                self.segment258(a,b);self.segment258(b,c);
                if mode=="finger-live258"{self.finger258=Some((c,c));}
            }
            "vent"=>{self.steam=0.45;self.condensate=0.36;self.fan=1.;}
            "tile"=>{*self=Self::default();self.wet_tile=1.;}
            _=>{}
        }
    }
}

// The frame is not wipeable, nor is any point from the backside or past arm reach.
pub(super) fn glass_hit(origin:Vec3,ray:Vec3,limit:f32)->Option<Vec3>{
    if !(4.27..5.65).contains(&origin.x) || !(5.77..6.82).contains(&origin.z) || ray.z<=0.08 {return None;}
    let t=(GLASS_Z-origin.z)/ray.z;
    if !(0.065..limit.min(WIPE_REACH)).contains(&t){return None;}
    let p=origin+t*ray;
    let x=(p.x-MIRROR.x)/0.320;
    let y=(p.y-MIRROR.y)/0.387;
    (x*x+y*y<1.).then_some(p)
}
pub(super) fn member(o:Object)->bool { matches!(o,Object::BathGlass203|Object::BathFan203) }
impl Room {
    pub(super) fn bath_air_tick203(&mut self,dt:f32){
        let w=self.water_pose()[0];
        let flow=(self.water.shower_flow*self.water.rate203()).max(if self.water.filling && w<0.999 {0.71} else {0.13*w});
        self.bath_air203.tick(self.water.outlet_heat232(),flow,self.home.bath_vent203,dt);
        let [outlet,rate,_,_]=self.water.mix_pose203();
        let dose=if outlet<1.5{self.water.shower_flow*rate}else{0.};
        let w=&mut self.bath_air203.wet_tile;
        *w=(*w+dt.clamp(0.,0.16)*(0.33*dose*(1.-*w)-0.026**w)).clamp(0.,1.);
    }
    pub(super) fn bath_air_choices203(&self,o:Object)->Vec<Action>{
        if self.flight.is_some() || self.seat.is_some() || self.motion.is_some() || self.busy_hand() ||
            self.held_item().is_some() || !(4.08..6.53).contains(&self.eye.x) || !(4.65..6.88).contains(&self.eye.z){
            return vec![];
        }
        match o {
            Object::BathGlass203 if self.bath_air203.condensate>0.12 && self.bath_air_wipe_hit203().is_some()=>vec![Action::Inspect],
            Object::BathFan203 if self.eye.distance(FAN)<self.settings.reach_m=>vec![if self.home.bath_vent203{Action::Off}else{Action::On}],
            _=>vec![],
        }
    }
    pub(super) fn bath_finger_input258(&mut self,down:bool,pressed:bool)->bool{
        if !down || !(pressed || self.bath_air203.finger258.is_some()) {
            self.bath_air203.release258();return false;
        }
        let hit=if !self.bath_air_choices203(Object::BathGlass203).is_empty() &&
            self.target()==Some(Object::BathGlass203){self.bath_air_wipe_hit203()}else{None};
        let Some(b)=hit else{self.bath_air203.release258();return false;};
        let air=&mut self.bath_air203;
        if let Some((a,prev))=air.finger258{
            if prev.distance_squared(b)>0.009 {
                air.release258();air.finger258=Some((b,b));
            }else if a.distance_squared(b)>=0.0049 {
                air.segment258(a,b);air.finger258=Some((b,b));
            }else{
                // Preserve a bend rather than cutting through untouched fog.
                let d=b-a;
                let t=if d.length_squared()>0.000001{((prev-a).dot(d)/d.length_squared()).clamp(0.,1.)}else{0.};
                if prev.distance_squared(a+t*d)>0.000065{
                    air.segment258(a,prev);air.finger258=Some((prev,b));
                }else{air.finger258=Some((a,b));}
            }
        }else{air.finger258=Some((b,b));}
        true
    }
    pub(super) fn bath_air_wipe_hit203(&self)->Option<Vec3>{
        glass_hit(self.eye,self.rotation()*Vec3::NEG_Z,self.settings.reach_m)
    }
    pub(super) fn bath_air_act203(&mut self,o:Object,a:Action){
        if !self.bath_air_choices203(o).contains(&a) || self.aim(true).0!=Some(o) {return;}
        match o {
            Object::BathGlass203=>{
                if let Some(p)=self.bath_air_wipe_hit203(){self.bath_air203.wipe(p.x,p.y);}
            }
            Object::BathFan203=>{self.home.bath_vent203=a==Action::On;
                self.notice(match (super::russian(),self.home.bath_vent203){
                    (true,true)=>"Вытяжка включена · пар уходит быстрее",(true,false)=>"Вытяжка выключена",
                    (false,true)=>"Fan on · clears steam faster",(false,false)=>"Fan off",
                }.into());}
            _=>{}
        }
    }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check203(out:&std::path::Path){
    let mut r=Room::default();
    let look=|r:&mut Room,eye:Vec3,p:Vec3,o:Object|{
        r.eye=eye;let d=(p-eye).normalize();r.pitch=d.y.asin();r.yaw=(-d.x).atan2(-d.z);
        assert!(r.target()==Some(o),"bath air native target mismatch");
    };
    r.bath_air203.visual203("steam");
    look(&mut r,vec3(4.88,1.62,6.06),MIRROR,Object::BathGlass203);
    assert_eq!(r.bath_air_choices203(Object::BathGlass203).len(),1);
    r.bath_air_act203(Object::BathGlass203,Action::Inspect);
    assert!(r.bath_air203.wipes[0].life==1. && r.bath_air203.condensate>0.8);
    assert!(r.bath_finger_input258(true,true));
    let a=r.bath_air203.finger_contact258().unwrap();
    let v=(a+Vec3::X*0.12+Vec3::Y*0.04-r.eye).normalize();
    r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
    assert!(r.bath_finger_input258(true,false));
    let b=r.bath_air203.finger_contact258().unwrap();
    assert!(a.distance(b)>0.10 && (b.z-GLASS_Z).abs()<0.00001);
    assert!(!r.bath_finger_input258(false,false));
    assert!(r.bath_air203.finger_contact258().is_none());
    // Inter-frame jumps of 95 mm are not bridged across untouched glass.
    assert!(r.bath_air203.trace258.iter().all(|x|x.life==0.));
    assert!(r.bath_finger_input258(true,true));
    let v=(b+Vec3::Y*0.047-r.eye).normalize();
    r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
    assert!(r.bath_finger_input258(true,false));
    assert!(!r.bath_finger_input258(false,false));
    assert!(r.bath_air203.trace258.iter().any(|x|x.life>0.9));
    look(&mut r,vec3(4.74,1.50,6.12),FAN,Object::BathFan203);
    for enabled in [false,true]{
        r.home.bath_vent203=enabled;
        let action=if enabled{Action::Off}else{Action::On};
        let choices=r.actions(Object::BathFan203);
        assert_eq!(choices.len(),1);
        assert!(choices[0].action==action);
        let expected=match (super::russian(),enabled){
            (true,false)=>"Включить вытяжку",
            (true,true)=>"Выключить вытяжку",
            (false,false)=>"Turn on exhaust fan",
            (false,true)=>"Turn off exhaust fan",
        };
        assert_eq!(choices[0].label(&r),expected);
    }
    r.home.bath_vent203=false;
    let press=|r:&mut Room|{
        use eframe::egui::{self,Event,Key,Modifiers};
        let ctx=egui::Context::default();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        for pressed in [true,false]{
            let events=vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed,repeat:false,modifiers:Modifiers::NONE}];
            let _=ctx.run(egui::RawInput{screen_rect:Some(rect),events,..Default::default()},|cx|{
                cx.input(|i|r.compact_interaction_input(i,rect));
            });
        }
    };
    assert!(super::audio::silent_fixture252("DrawerOpen",FAN));
    assert!(super::audio::silent_fixture252("BathDoorClose",vec3(3.95,1.,5.4)));
    assert!(!super::audio::silent_fixture252("DrawerOpen",vec3(-2.,1.,6.)));
    press(&mut r);
    assert!(r.home.bath_vent203);
    let fog=r.bath_air203.condensate;
    for _ in 0..120{r.bath_air203.tick(0.,0.,true,0.1);}
    assert!(r.bath_air203.condensate<fog*0.47 && r.bath_air203.fan>0.99);
    press(&mut r);
    assert!(!r.home.bath_vent203);
    std::fs::write(out.join("bath-air203-action.txt"),"Actual mirror ellipse aim, targeted wipe; exhaust rocker aim and E on/off, silent fixtures, kitchen cue retained plus gradual clearing.\n").expect("write bath air proof");
}

pub(super) fn fragment(s:&str)->Option<String>{
    let marker="void main(){";
    let lens="result=vec4(reflected.rgb*vec3(.94,.97,.966)+vec3(.009,.013,.015),1.);";
    let end="    result=vec4(painted*alpha,alpha);";
    for a in [marker,lens,end]{if s.matches(a).count()!=1{return None;}}
    let pre=include_str!("bathair203.glsl");
    Some(s.replacen(marker,&format!("{pre}\n{marker}"),1)
        .replacen(lens,"result=vec4(fogGlass203(reflected.rgb*vec3(.94,.97,.966)+vec3(.009,.013,.015),world),1.);",1)
        .replacen(end,r#"    if(kind==57 && bathAir203.w>.003) painted=bathWetTile203(painted,world,n,view);
    if(kind==60 && world.x>4.55 && world.x<5.212 && world.y>1.22 &&
        world.y<2.023 && abs(world.z-6.859)<.003) painted=fogGlass203(painted,world);
    else if(bathAir203.x>.003 && (bathMirrorMode==1 ||
        (eye.x>4.05 && eye.x<6.55 && eye.z>4.64 && eye.z<6.95))) painted=steam203(painted,world);
    if(kind==2 && bathAir203.z>.003 && world.x>4.096 && world.x<4.110 &&
        abs(world.z-6.395)<.015 && world.y>1.255 && world.y<1.268)
        painted+=vec3(.18,.52,.24)*bathAir203.z;
    if(world.x>4.094 && world.x<4.115 && n.x>.82 &&
        abs(world.y-1.229)<.018 && abs(world.z-6.395)<.018){
        // Three-blade enamel symbol printed on the fixed front of the rocker.
        vec2 q=(world.zy-vec2(6.395,1.229))/.012;
        float r=length(q);
        float angle=atan(q.y,q.x+.00001);
        float edge=max(.035,length(fwidth(q))*.58);
        float ring=1.-smoothstep(.06,.06+edge,abs(r-.92));
        float blade=smoothstep(.22,.54,cos(3.*angle-2.4*r))*
            smoothstep(.17,.32,r)*(1.-smoothstep(.59,.75,r));
        float hub=1.-smoothstep(.10,.16+edge,r);
        float mark=max(ring,max(blade,hub));
        painted=mix(painted,painted*vec3(.45,.58,.63),mark*.76);
    }
    result=vec4(painted*alpha,alpha);"#,1))
}
