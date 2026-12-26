use super::{Action,Object,Room,Vec3,vec3,smooth};

const QUICK_SECONDS:f32=7.0;
#[derive(Clone,Copy)]
enum Return {
    FromBook,
    FromWater{from:f32,yaw_offset:f32,pitch:f32},
    FromRim{from:f32,t:f32,start:Vec3,yaw:f32,pitch:f32,target_yaw:f32,target_pitch:f32},
}
#[derive(Default)]
pub(super) struct State {
    remaining:f32,
    reverse:Option<Return>,
}

impl Room{
    pub(super) fn quick_shower_outlet203(&self)->bool {
        self.water.mixer203.outlet!=super::bathwater203_state::Outlet203::Spout
    }
    pub(super) fn remember_shower258(&mut self){
        use super::bathwater203_state::Strength203;
        if self.quick_shower_outlet203(){
            let c=self.bath_thermometer232().0;
            let m=&self.water.mixer203;
            self.water.quick_saved258=Some([m.outlet.id() as u8,match m.strength{Strength203::Gentle=>0,Strength203::Normal=>1,Strength203::Strong=>2},c]);
        }
    }
    pub(super) fn quick_shower203(&mut self){
        use super::bathwater203_state::{Outlet203,Strength203};
        if let Some([outlet,pressure,temp])=self.water.quick_saved258{
            self.water.mixer203.outlet=if outlet==1{Outlet203::Hand}else{Outlet203::Rain};
            self.water.mixer203.strength=match pressure{0=>Strength203::Gentle,2=>Strength203::Strong,_=>Strength203::Normal};
            self.water.fine_c258=Some(temp);
        }else if !self.quick_shower_outlet203(){
            self.water.mixer203.outlet=Outlet203::Rain;
        }
        self.water.shower=true;
        self.bath_flow203.remaining=QUICK_SECONDS;
    }
    pub(super) fn stop_quick_shower203(&mut self)->bool{
        if self.bath_flow203.remaining<=0.{return false;}
        if self.water.shower{self.remember_shower258();}
        self.bath_flow203.remaining=0.;
        self.water.shower=false;
        true
    }
    pub(super) fn clear_quick_timer203(&mut self){
        self.bath_flow203.remaining=0.;
    }
    pub(super) fn tick_quick_shower203(&mut self,dt:f32){
        if self.bath_flow203.remaining<=0.{return;}
        if !self.around_bath() || !self.quick_shower_outlet203() || self.bath_flow203.remaining<=dt.max(0.){
            self.stop_quick_shower203();
        }else{
            self.bath_flow203.remaining-=dt.max(0.);
        }
    }

    pub(super) fn consume_bath_cancel216(&mut self,focused:bool,monitoring:bool)->bool{
        if !focused || monitoring || self.wheel.is_some(){return false;}
        // Only Escape/RMB get this extension; Space in the hall stays a jump.
        if self.towel_cancel_scope223() && self.towel_cancel204(){return true;}
        self.bath_cancel_owns_input203()
    }
    // Returns true only when the bathroom owned this button press.
    pub(super) fn bath_cancel_owns_input203(&mut self)->bool{
        self.bath_flow203.reverse.is_some()
            || (self.around_bath() || self.seat==Some(Object::Bath) || self.seat==Some(Object::Toilet))
                && self.cancel_bath_action203()
    }
    pub(super) fn cancel_bath_action203(&mut self)->bool{
        if self.bath_flow203.reverse.is_some(){return true;}
        // Let the anchored hose finish docking before a second cancel can stand.
        if self.handset_cancel215(){self.clear_quick_timer203();return true;}
        if self.water.evening251 && self.seat.is_none() && self.motion.is_none(){
            self.stop_water251();return true;
        }
        let stopped_quick=self.stop_quick_shower203() | self.towel_cancel204();
        let stopped_daily=self.bath_daily203_cancel() | self.bath_kit_cancel205() | self.bath_liner_cancel205();
        let Some((obj,action,t,len,start,[yaw,pitch]))=self.motion.as_ref()
            .map(|m|(m.object,m.action,m.time,m.duration,m.start,m.angles)) else{
            if self.seat==Some(Object::Bath) || self.seat==Some(Object::Toilet){
                self.steps.clear();self.stand_requested=true;return true;
            }
            return stopped_quick || stopped_daily;
        };
        use Action::*;
        if obj==Object::Book(0) && matches!(action,PlaceGame|StoreGame|ReadBook){
            self.steps.clear();
            self.bath_flow203.reverse=Some(Return::FromBook);
            return true;
        }
        if obj==Object::Bath {
            self.steps.clear();
            if self.resident.rest.is_some_and(|s|s.bath() && !s.leaving){
                self.release_rest();
            }
            match action{
                Soak if self.water.soak>0.0001=>{
                    let yaw_offset=self.yaw-self.seat_yaw();
                    self.bath_flow203.reverse=Some(Return::FromWater{from:self.water.soak,
                        yaw_offset:yaw_offset.sin().atan2(yaw_offset.cos()),pitch:self.pitch});
                    if let Some(m)=self.motion.as_mut(){
                        // Existing companion recline safety sees an exit,
                        // and the same bathtub hand/camera lanes stay active.
                        m.action=SitRim;m.duration=3.32;m.time=(1.-self.water.soak)*3.32;
                    }
                    self.stand_requested=false;
                }
                SitRim if self.seat.is_none() && t>0.0001=>{
                    let u=(t/len).clamp(0.,1.);
                    self.bath_flow203.reverse=Some(Return::FromRim{from:u,t:u,start,
                        yaw:self.yaw,pitch:self.pitch,target_yaw:yaw,target_pitch:pitch});
                    self.stand_requested=false;
                }
                SitRim | Stand if self.seat==Some(Object::Bath)=>{
                    // Already on a safe route out: finish only the exit.
                    self.stand_requested=true;
                }
                TakeDuck(_) | TossDuck(_) => {
                    // Do not interrupt between pickup/release contact points.
                    self.stand_requested=self.seat==Some(Object::Bath);
                }
                _=>{self.motion=None;self.stand_requested=self.seat==Some(Object::Bath);}
            }
            return true;
        }
        if obj==Object::Toilet && action==Sit {
            // Seat approach uses the established short sit/rise controller.
            self.steps.clear();self.stand_requested=true;return true;
        }
        if obj==Object::Toilet && action==Stand { return true; }
        if matches!(obj,Object::Shower|Object::Toilet|Object::Door(1)){
            // A committed switch/door/flush state is not rolled back.
            // Clear only the in-flight hand action, never bath volume/spray pose.
            self.steps.clear();self.motion=None;
            self.stand_requested=self.seat==Some(Object::Bath)||self.seat==Some(Object::Toilet);
            return true;
        }
        stopped_quick || stopped_daily
    }

    pub(super) fn tick_bath_reverse203(&mut self,dt:f32)->bool{
        let Some(reverse)=self.bath_flow203.reverse else{return false;};
        match reverse{
            Return::FromBook=>{
                if let Some(m)=self.motion.as_mut(){m.time=(m.time-dt.max(0.)*1.6).max(0.);}
                if self.motion.as_ref().is_none_or(|m|m.time<=0.){
                    self.motion=None;self.book_dest204=self.book_204;self.bath_flow203.reverse=None;
                }
            }
            Return::FromWater{from,yaw_offset,pitch}=>{
                if self.resident.rest.is_some_and(|r|r.bath() && r.recline>0.) && self.can_lift{return true;}
                let old=self.water.soak;
                self.water.soak=(old-0.79_f32*dt.max(0.)).max(0.);
                let u=1.-self.water.soak/from.max(0.0001);
                self.eye=self.soak_eye();
                self.yaw=self.seat_yaw()+yaw_offset*(1.-smooth(u));
                self.pitch=pitch+(-0.34-pitch)*smooth(u);
                self.bath_transfer(old,self.water.soak,self.tub_pivot(),-1.);
                if let Some(m)=self.motion.as_mut(){m.time=(1.-self.water.soak)*m.duration;}
                if self.water.soak<=0.0001{
                    self.bath_flow203.reverse=None;self.motion=None;self.stand_requested=true;
                }
            }
            Return::FromRim{from,t,start,yaw,pitch,target_yaw,target_pitch}=>{
                let t=(t-0.98*dt.max(0.)).max(0.);
                let u=1.-t/from.max(0.0001);
                let approach=smooth((t/0.46).min(1.));
                let sit=smooth(((t-0.42)/0.58).clamp(0.,1.));
                let aisle=super::rest::RIM+vec3(-0.43,1.58,-0.12);
                self.eye=start.lerp(aisle,approach).lerp(self.soak_eye(),sit);
                self.eye.x-=0.075*(std::f32::consts::PI*sit).sin();
                let delta=target_yaw-yaw;
                self.yaw=yaw+delta.sin().atan2(delta.cos())*smooth(u);
                self.pitch=pitch+(target_pitch-pitch)*smooth(u);
                self.sitting=smooth(((t-0.61)/0.30).clamp(0.,1.));
                if let Some(m)=self.motion.as_mut(){m.time=t*m.duration;}
                self.bath_flow203.reverse=if t>0.0001{Some(Return::FromRim{from,t,start,yaw,pitch,target_yaw,target_pitch})}else{None};
                if self.bath_flow203.reverse.is_none(){
                    self.motion=None;self.stand_requested=false;self.seat=None;self.sitting=0.;
                }
            }
        }
        true
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify203(out:&std::path::Path) {
    static DONE:std::sync::OnceLock<()>=std::sync::OnceLock::new();
    DONE.get_or_init(||{
        use Action::*;
        let mut r=Room::default();r.has_resident=false;
        let start=vec3(5.24,1.58,5.82);
        let step=|r:&mut Room,obj,action|r.act(obj,super::actions::Step::plain(action),r.settings.gesture);
        r.eye=start;
        assert!(r.available(Object::Shower).contains(&Inspect));
        step(&mut r,Object::Shower,Inspect);
        for _ in 0..58{r.tick(0.016);}
        assert!(r.water.shower && r.water.shower_flow>0.10 && r.water.soak==0. && !r.water.filling);
        assert!(r.cancel_bath_action203());
        for _ in 0..55{r.tick(0.016);}
        assert!(!r.water.shower && r.water.shower_flow==0.);
        step(&mut r,Object::Shower,Inspect);
        for _ in 0..530{r.tick(0.016);}
        assert!(!r.water.shower && r.water.shower_flow==0. && r.seat.is_none());
        step(&mut r,Object::Shower,Inspect);
        for _ in 0..58{r.tick(0.016);}
        step(&mut r,Object::Shower,BathRoute203);
        assert!(r.water.shower && r.available(Object::Shower).contains(&Off));
        step(&mut r,Object::Shower,BathRoute203);
        assert!(!r.water.shower && r.available(Object::Shower).contains(&Inspect));
        assert!(!r.quick_shower_outlet203()); // spout stays idle; a new quick selection restores a saved shower route
        step(&mut r,Object::Shower,BathRoute203);
        step(&mut r,Object::Shower,On);
        for _ in 0..530{r.tick(0.016);}
        assert!(r.water.shower,"continuous shower not timed");
        step(&mut r,Object::Shower,Off);
        for _ in 0..65{r.tick(0.016);}
        assert!(!r.water.shower);
        r.water.filling=true;
        r.home.open[1]=true;
        r.home.slide[1]=1.;
        step(&mut r,Object::Bath,SitRim);
        for _ in 0..34{r.tick(0.016);}
        let rim=r.eye;
        assert!(r.cancel_bath_action203());
        r.tick(0.016);
        assert!(r.eye.distance(rim)<0.024,"rim reversal camera jumps");
        for _ in 0..115{r.tick(0.016);}
        assert!(r.seat.is_none() && r.motion.is_none() && r.eye.distance(start)<0.004);
        step(&mut r,Object::Bath,Soak);
        for _ in 0..171{r.tick(0.016);}
        let depth=r.water.soak;
        assert!(depth>0.17 && depth<0.60 && r.seat==Some(Object::Bath));
        let before=r.eye;
        assert!(r.cancel_bath_action203());
        r.tick(0.016);
        assert!(r.water.soak<depth && r.eye.distance(before)<0.024,"soak reversal camera jumps");
        for _ in 0..225{r.tick(0.016);}
        assert!(r.water.soak==0. && r.seat.is_none() && r.motion.is_none() && r.water.filling && r.home.open[1]);
        std::fs::write(out.join("bath-flow203.txt"),"PASS: actual short and continuous shower actions; short timeout and cancellation; interrupted rim and partial soak reverse continuously and walk out; water and bathroom door states preserved.\n").expect("bath flow report");
    });
}
