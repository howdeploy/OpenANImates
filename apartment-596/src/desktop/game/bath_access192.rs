use super::{Action, Object, Room, Vec3, vec3};

pub(super) const DRAWER_TRAVEL:f32=0.260;
pub(super) const TAP:Vec3=Vec3::new(4.933,1.073,6.760);
pub(super) const CURTAIN_FRONT:f32=4.8260;
pub(super) const CURTAIN_STACK_FRONT:f32=6.4050;
pub(super) const CURTAIN_X:f32=5.7640;

#[derive(Default)]
pub(super) struct State {
    drawer:[f32;2],
    drawer_open:[bool;2],
    drawer_manual197:[bool;2],
    drawer_park49:[bool;2],
    pub(super) tap:bool,
    flow:f32,
    basin_tail49:Option<f32>,
    curtain:f32,
    curtain_closed:bool,
    curtain_manual196:bool,
    curtain_held196:Option<f32>,
}

fn advance(value:&mut f32,target:bool,step:f32){
    let goal=if target{1.}else{0.};
    *value+=(goal-*value).clamp(-step,step);
}
fn smooth(v:f32)->f32{v*v*(3.-2.*v)}
fn drawer_clear192(at:Vec3,r:f32,previous:f32,next:f32)->bool {
    let z0=6.332-DRAWER_TRAVEL*smooth(previous.max(next));
    let z1=6.446-DRAWER_TRAVEL*smooth(previous.min(next));
    let dx=at.x-at.x.clamp(4.450,5.312);
    let dz=at.z-at.z.clamp(z0,z1);
    dx*dx+dz*dz>=r*r
}
fn grip(i:usize,t:f32)->Vec3 {
    vec3(4.881,[0.541,0.711][i],6.351-DRAWER_TRAVEL*smooth(t))
}
fn curtain(t:f32)->Vec3 {
    vec3(CURTAIN_X,1.280,CURTAIN_STACK_FRONT+(CURTAIN_FRONT-CURTAIN_STACK_FRONT)*smooth(t))
}

impl State {
    pub(super) fn basin_tail49(&self)->f32 {self.basin_tail49.unwrap_or(9.)}
    fn basin_hits49(old:f32,new:f32)->[bool;3] {
        // Closure + launch offsets + sqrt(2*0.151/9.81).
        [0.3155,0.4655,0.5955].map(|t|old<t && new>=t)
    }
    pub(super) fn tick(&mut self,dt:f32){
        let dt=dt.clamp(0.,0.2);
        for i in 0..2{if !self.drawer_manual197[i] && !self.drawer_park49[i]{advance(&mut self.drawer[i],self.drawer_open[i],dt*2.2);}}
        advance(&mut self.flow,self.tap,dt*4.0);
        if let Some(t)=self.basin_tail49 {
            let next=t+dt;
            self.basin_tail49=(next<0.75).then_some(next);
        }
        if !self.curtain_manual196 && self.curtain_held196.is_none(){
            advance(&mut self.curtain,self.curtain_closed,dt*1.4);
        }
    }
    pub(super) fn drawer_position197(&self,i:usize)->f32 {self.drawer[i]}
    pub(super) fn drawer_catch197(&mut self,i:usize) {self.drawer_manual197[i]=true;}
    pub(super) fn drawer_release_idle197(&mut self,i:usize) {self.drawer_manual197[i]=false;}
    pub(super) fn drawer_write197(&mut self,i:usize,a:f32,done:bool){
        self.drawer[i]=a.clamp(0.,1.);
        self.drawer_manual197[i]=!done;
        if done {
            self.drawer_open[i]=self.drawer[i]>=0.5;
            self.drawer_park49[i]=(0.001..0.999).contains(&self.drawer[i]);
        }
    }
    pub(super) fn curtain_position196(&self)->f32 { self.curtain }
    pub(super) fn bridge_clearance203(&self)->bool {
        !self.curtain_manual196 && !self.curtain_closed && self.curtain<=0.30
    }
    pub(super) fn curtain_catch196(&mut self) { self.curtain_manual196=true; }
    pub(super) fn curtain_release_idle196(&mut self) { self.curtain_manual196=false; }
    pub(super) fn curtain_write196(&mut self,position:f32,done:bool){
        self.curtain=position.clamp(0.,1.);
        self.curtain_manual196=!done;
        if done{
            self.curtain_held196=Some(self.curtain);
            self.curtain_closed=self.curtain>=0.5;
        }
    }
    pub(super) fn curtain_blocker196(&self)->(Vec3,Vec3){
        // GLSL part154: shader for the opaque cloth, not the fixed rod.
        // Keep a narrow unmasked strip at the moving leading edge for both faces.
        let t=smooth(self.curtain);
        let z0=curtain(self.curtain).z+0.054;
        let z1=6.803;
        let x=0.042-0.021*t;
        (vec3(CURTAIN_X,1.542,(z1+z0)*0.5),vec3(x+0.001,0.856,(z1-z0)*0.5))
    }
    pub(super) fn pose(&self)->[f32;4]{
        [DRAWER_TRAVEL*smooth(self.drawer[0]),DRAWER_TRAVEL*smooth(self.drawer[1]),smooth(self.flow),smooth(self.curtain)]
    }
    #[cfg(feature="room-dev")]
    pub(super) fn visual(&mut self,flags:&str){
        for flag in flags.split(','){
            match flag {
                "drawers"=>{self.drawer=[1.;2];self.drawer_open=[true;2];}
                "drawer-lo"=>{self.drawer=[1.,0.];self.drawer_open=[true,false];}
                "tap"=>{self.tap=true;self.flow=1.;}
                "curtain"=>{self.curtain=1.;self.curtain_closed=true;}
                _=>{}
            }
        }
    }
}

pub(super) fn member(o:Object)->bool{
    matches!(o,Object::VanityDrawer192(_)|Object::VanityTap192|Object::BathCurtain192)
}
impl Room{
    pub(super) fn bath192_anchor(&self,o:Object)->Vec3{
        match o {
            Object::VanityDrawer192(i) if i<2=>grip(i,self.bath_access192.drawer[i]),
            Object::BathCurtain192=>curtain(self.bath_access192.curtain),
            _=>TAP,
        }
    }
    pub(super) fn bath192_volumes(&self)->[(Object,Vec3,Vec3);2]{
        [0,1].map(|i|{
            let f=self.bath_access192.pose()[i];
            (Object::VanityDrawer192(i),vec3(4.881,[0.541,0.711][i],6.389-f*0.5),vec3(0.431,0.078,0.057+f*0.5))
        })
    }
    pub(super) fn bath192_choices(&self,o:Object)->Vec<Action>{
        if self.flight.is_some() || self.seat.is_some() || self.motion.is_some() ||
           self.busy_hand() || self.hands_full() || !(4.15..6.58).contains(&self.eye.x) ||
           !(4.58..6.89).contains(&self.eye.z) ||
           self.eye.distance(self.bath192_anchor(o))>=self.settings.reach_m+0.02 {
            return vec![];
        }
        use Action::*;
        match o {
            Object::VanityDrawer192(i) if i<2=>{
                if self.bath_access192.drawer_manual197[i]{return vec![];}
                let t=self.bath_access192.drawer[i];
                let open=self.bath_access192.drawer_open[i];
                if !self.bath_access192.drawer_park49[i] && ((open && t<0.999)||(!open && t>0.001)){return vec![];}
                vec![if open{Close}else{Open}]
            }
            Object::VanityTap192=>vec![if self.bath_access192.tap{Off}else{On}],
            Object::BathCurtain192=>{
                if self.bath_screen_enabled2(){return vec![];}
                let s=&self.bath_access192;
                if s.curtain_manual196{return vec![];}
                if self.bath_bridge203 && !s.curtain_closed && s.curtain>=0.285{
                    return vec![Open];
                }
                if self.bath_bridge203 && !s.curtain_closed{return vec![];}
                vec![if s.curtain_closed{Open}else{Close}]
            }
            _=>vec![],
        }
    }
    pub(super) fn bath192_drawer_clear(&self,from:f32,to:f32)->bool {
        drawer_clear192(self.eye,0.20,from,to) &&
        (!self.has_resident || drawer_clear192(self.resident.position,0.25,from,to))
    }
    pub(super) fn bath192_tick(&mut self,dt:f32){
        let before=self.bath_access192.drawer;
        let basin_before=self.bath_access192.basin_tail49();
        self.bath_access192.tick(dt);
        let basin_now=self.bath_access192.basin_tail49().min(0.75);
        if basin_before<0.75 {
            for (i,hit) in State::basin_hits49(basin_before,basin_now).into_iter().enumerate(){
                if hit {
                    if let Some(a)=&self.audio {
                        a.play("BathBasinTail49",vec3(4.881+0.0014*(i as f32-1.),0.9212,6.659));
                    }
                }
            }
        }
        for i in 0..2 {
            let next=self.bath_access192.drawer[i];
            if (before[i]-next).abs()>0.000001 && !self.bath192_drawer_clear(before[i],next){
                self.bath_access192.drawer[i]=before[i];
                self.bath_access192.drawer_park49[i]=true;
                self.bath_access192.drawer_open[i]=before[i]>=0.50;
                self.notice(if super::russian(){"Ящик остановлен: освободи место перед тумбой."}
                    else{"Drawer stopped: clear the space in front."}.into());
            }
        }
    }
    pub(super) fn basin_valve251(&mut self,on:bool){
        let state=&mut self.bath_access192;
        if state.tap==on{return;}
        state.basin_tail49=(!on && state.flow>0.18).then_some(0.);
        state.tap=on;
        self.sound("BathValve248",TAP);
    }
    pub(super) fn bridge_curtain_access258(&self)->bool{
        !self.bath_screen_enabled2() && !self.bath_access192.curtain_manual196 && self.flight.is_none()
            && self.bath_access192.curtain>0.30 && self.eye.distance(self.bath192_anchor(Object::BathCurtain192))
                <self.settings.reach_m
    }
    pub(super) fn bridge_retract_curtain258(&mut self){
        if !self.bridge_curtain_access258(){return;}
        self.bath_access192.curtain_held196=None;
        self.bath_access192.curtain_closed=false;
        self.sound("CurtainOpen",self.bath192_anchor(Object::BathCurtain192));
    }
    pub(super) fn bath192_act(&mut self,o:Object,a:Action){
        if !self.bath192_choices(o).contains(&a){return;}
        let at=self.bath192_anchor(o);
        match o {
            Object::VanityDrawer192(i) if i<2=>{
                let open=a==Action::Open;
                if !self.bath192_drawer_clear(self.bath_access192.drawer[i],if open{1.}else{0.}) {
                    self.notice(if super::russian(){"Отойди немного от тумбы."}else{"Step back from the vanity."}.into());
                    return;
                }
                self.bath_access192.drawer_park49[i]=false;
                self.bath_access192.drawer_open[i]=open;
                self.sound(if open{"DrawerOpen"}else{"DrawerClose"},at);
            }
            Object::VanityTap192=>{
                let on=a==Action::On;
                self.basin_valve251(on);
            },
            Object::BathCurtain192=>{
                if a==Action::Close && self.bath_bridge203 {
                    self.notice(if super::russian(){"Сначала уберите полку с ванны."}else{"Stow the bath bridge first."}.into());
                    return;
                }
                self.bath_access192.curtain_held196=None;
                self.bath_access192.curtain_closed=a==Action::Close;
            },
            _=>{},
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn drawer_mesh_and_grip_equal_and_stop_at_rails(){
        let mut s=State::default();s.drawer_open=[true,true];
        for _ in 0..200{s.tick(0.005);}
        assert_eq!(s.pose()[0],DRAWER_TRAVEL);
        assert!((grip(0,0.).z-grip(0,s.drawer[0]).z-DRAWER_TRAVEL).abs()<1e-5);
        s.drawer_open[0]=false; for _ in 0..200{s.tick(0.005);}
        assert_eq!(s.pose()[0],0.);
        assert_eq!(s.pose()[1],DRAWER_TRAVEL);
    }
    #[test] fn drawer_aisle_checks_actual_sweep_and_corner(){
        assert!(!drawer_clear192(vec3(4.88,1.58,5.94),0.20,0.,1.));
        assert!(drawer_clear192(vec3(4.88,1.58,5.84),0.20,0.,1.));
        assert!(!drawer_clear192(vec3(5.46,1.58,6.06),0.20,0.,1.));
        assert!(drawer_clear192(vec3(5.56,1.58,6.06),0.20,0.,1.));
        assert!(!drawer_clear192(vec3(4.88,1.58,5.84),0.25,0.,1.));
    }
    #[test] fn two_other_fixtures_move_independently(){
        let mut s=State::default();s.tap=true;s.curtain_closed=true;
        for _ in 0..200{s.tick(0.005);}
        assert_eq!(s.pose(),[0.,0.,1.,1.]);
        assert!((curtain(s.curtain).z-CURTAIN_FRONT).abs()<1e-5);
        s.tap=false;for _ in 0..200{s.tick(0.005);}
        assert_eq!(s.pose(),[0.,0.,0.,1.]);
    }
}

#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
    static DONE:std::sync::OnceLock<()> = std::sync::OnceLock::new();
    DONE.get_or_init(||{
        let mut r=Room::default();
        let look=|r:&mut Room,eye:Vec3,o:Object|{
            r.eye=eye;
            let d=(r.bath192_anchor(o)-eye).normalize();
            r.yaw=(-d.x).atan2(-d.z);
            r.pitch=d.y.asin();
            assert!(r.target()==Some(o),"bath_access_aim: target mismatch at {:?}",r.bath192_anchor(o));
        };
        let vanity=vec3(4.88,1.44,5.79);
        for i in 0..2 {
            let drawer=Object::VanityDrawer192(i);
            for (act,state) in [(Action::Open,1.),(Action::Close,0.)] {
                look(&mut r,vanity,drawer);
                assert!(r.available(drawer).as_slice()==&[act]);
                r.act(drawer,super::actions::Step::plain(act),r.settings.gesture);
                for _ in 0..60 {r.bath192_tick(0.02);}
                assert_eq!(r.bath_access192.pose()[i],DRAWER_TRAVEL*state);
            }
        }
        let lower=Object::VanityDrawer192(0);
        look(&mut r,vec3(4.88,1.44,5.94),lower);
        assert!(r.available(lower).as_slice()==&[Action::Open]);
        r.act(lower,super::actions::Step::plain(Action::Open),r.settings.gesture);
        for _ in 0..60 {r.bath192_tick(0.02);}
        assert_eq!(r.bath_access192.pose()[0],0.0);
        r.eye=vanity;
        r.has_resident=true;
        r.resident.position=vec3(4.88,0.00,5.86);
        r.bath192_act(lower,Action::Open);
        for _ in 0..60 {r.bath192_tick(0.02);}
        r.has_resident=false;
        assert_eq!(r.bath_access192.pose()[0],0.0);
        let faucet=Object::VanityTap192;
        for (act,state) in [(Action::On,1.),(Action::Off,0.)]{
            look(&mut r,vanity,faucet);
            assert!(r.available(faucet).as_slice()==&[act]);
            r.act(faucet,super::actions::Step::plain(act),r.settings.gesture);
            for _ in 0..60 {r.bath192_tick(0.02);}
            assert_eq!(r.bath_access192.pose()[2],state);
        }
        for (eye,act,state) in [(vec3(5.08,1.52,5.92),Action::Close,1.),(vec3(5.21,1.52,5.16),Action::Open,0.)]{
            let screen=Object::BathCurtain192;
            look(&mut r,eye,screen);
            assert!(r.available(screen).as_slice()==&[act]);
            r.act(screen,super::actions::Step::plain(act),r.settings.gesture);
            for _ in 0..60 {r.bath192_tick(0.02);}
            assert_eq!(r.bath_access192.pose()[3],state);
        }
        std::fs::write(out.join("bath-access193-action.txt"),"Bath aim and native actions: drawers 0/1 full travel and player/resident obstruction; basin tap on/off; curtain close/open.").expect("bath access proof");
    });
}

#[cfg(feature="room-dev")]
pub(super) fn verify_basin_wc49(out:&std::path::Path) {
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    static RUN:std::sync::OnceLock<()>=std::sync::OnceLock::new();
    RUN.get_or_init(||{
        let look=|r:&mut Room,eye:Vec3,p:Vec3|{
            r.eye=eye;
            let v=(p-eye).normalize();
            r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
        };
        let key=|r:&mut Room|{
            let cx=egui::Context::default();
            let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
            let _=cx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),
                pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|cx|
                cx.input(|i|r.compact_interaction_input(i,rect)));
        };
        let mut r=Room::default();
        r.has_resident=false;
        let faucet=Object::VanityTap192;
        look(&mut r,vec3(4.88,1.44,5.79),TAP);
        assert!(r.target()==Some(faucet));
        key(&mut r);for _ in 0..32 {r.tick(0.016);}
        assert!(r.bath_access192.pose()[2]>0.98 && r.bath_access192.basin_tail49()>1.);
        key(&mut r);
        let mut hits=0;
        for _ in 0..52 {
            let old=r.bath_access192.basin_tail49();
            r.tick(0.016);
            if old<0.75 {
                let next=r.bath_access192.basin_tail49().min(0.75);
                hits+=State::basin_hits49(old,next).into_iter().filter(|q|*q).count();
            }
        }
        assert_eq!(hits,3);
        assert_eq!(r.bath_access192.pose()[2],0.);
        assert!(r.bath_access192.basin_tail49()>1.);
        let eye=vec3(5.17,1.58,5.65);
        for pad in [super::toilet202::HALF,Room::TOILET_FLUSH192] {
            look(&mut r,eye,pad);
            assert!(r.target()==Some(Object::Toilet));
            assert!(r.aimed_toilet_pad202().is_some());
        }
        look(&mut r,eye,vec3(5.147,0.882,4.773));
        assert!(r.aimed_toilet_pad202().is_none());
        look(&mut r,eye,vec3(5.185,0.882,4.807));
        assert!(r.aimed_toilet_pad202().is_none());
        std::fs::write(out.join("bath-basin-wc49.txt"),"PASS: faucet real ray + native E both ways; exactly 3 closure impacts; WC both insert rays and no false slit/rim ray.").unwrap();
    });
}
