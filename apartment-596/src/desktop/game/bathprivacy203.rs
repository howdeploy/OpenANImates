//! Session-only mechanical bathroom latch. No save can load a locked entrance.
#[derive(Default)]
pub(super) struct Privacy {
    pub locked:bool,
    knocked:bool,
    arm:f32,
    wait226:f32,
}
impl Privacy {
    pub fn permitted(inside:bool,near:bool,standing:bool,empty:bool,open:bool,slide:f32)->bool {
        inside && near && standing && empty && !open && (0.0..0.012).contains(&slide)
    }
    pub fn set(&mut self,locked:bool) {
        if self.locked!=locked {self.locked=locked;self.knocked=false;self.arm=0.;self.wait226=0.;}
    }
    pub fn approach(&mut self,outside:bool,dist:f32)->bool {
        if !self.locked || self.knocked || !outside || !(0.32..0.78).contains(&dist) {return false;}
        self.knocked=true;
        self.arm=0.84;
        self.wait226=10.;
        true
    }
    pub fn tick_arm(&mut self,dt:f32)->bool{
        let t=self.arm;
        self.wait226=(self.wait226-dt.clamp(0.,0.10)).max(0.);
        self.arm=(t-dt.clamp(0.,0.10)).max(0.);
        t>0.55 && self.arm<=0.55
    }
    pub fn arm(&self)->f32 { self.arm }
    pub fn pending226(&self)->bool{self.locked && self.knocked && self.wait226>0.}
    pub fn expired226(&self)->bool{self.locked && self.knocked && self.wait226==0.}
    pub fn reply226(&mut self,wait:bool)->bool{
        if !self.pending226(){return false;}
        self.wait226=if wait{18.}else{0.};
        if !wait{self.arm=0.;}
        true
    }
}
pub(super) fn bath_echo(amount:f32,transmission:f32,water:bool)->f32 {
    (if water {0.060} else {0.091})*transmission.clamp(0.,1.)*amount.clamp(0.,1.)
}
pub(super) fn bath_echo_amount227(x:f32,z:f32)->f32 {
    // Existing hall/bath plane x=4 and entry/bath seam z=4.60.
    // Smoothstep has zero slope at either end, keeping the tail stable.
    let u=((x-3.80).min(z-4.40)/0.46).clamp(0.,1.);
    u*u*(3.-2.*u)
}
pub(super) fn fade_vent(level:f32,on:bool,rate:f32)->f32 {
    let target=if on{1.}else{0.};
    level+(target-level).clamp(-1.35/rate,0.88/rate)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn access_is_closed_inside_and_hands_free(){
        assert!(Privacy::permitted(true,true,true,true,false,0.));
        for p in [(false,true,true,true,false,0.),(true,false,true,true,false,0.),
                  (true,true,false,true,false,0.),(true,true,true,false,false,0.),
                  (true,true,true,true,true,0.),(true,true,true,true,false,0.22)]{
            assert!(!Privacy::permitted(p.0,p.1,p.2,p.3,p.4,p.5));
        }
    }
    #[test] fn companion_knock_debounces_and_unlock_resets(){
        let mut p=Privacy::default();assert!(!p.approach(true,0.5));p.set(true);
        for (out,d) in [(false,0.5),(true,0.8),(true,0.2)]{assert!(!p.approach(out,d));}
        assert!(p.approach(true,0.68));for _ in 0..32{assert!(!p.approach(true,0.55));}
        p.set(false);assert!(!p.approach(true,0.68));p.set(true);assert!(p.approach(true,0.57));
    }
    #[test] fn bathroom_only_reflection_and_smooth_vent(){
        assert_eq!(bath_echo(0.,1.,false),0.);assert!(bath_echo(1.,1.,true)<bath_echo(1.,1.,false));
        let mut a=0.;for _ in 0..44100{a=fade_vent(a,true,44100.);}
        assert!(a>0.87 && a<0.89);for _ in 0..44100{a=fade_vent(a,false,44100.);}
        assert_eq!(a,0.);
    }
}

#[cfg(feature="room-dev")]
impl super::Room {
    pub(super) fn knock_live217(&mut self,ctx:&eframe::egui::Context,model:&super::Model,body:super::Mat4,rect:eframe::egui::Rect)->Option<(super::Vec3,super::Mat4)> {
        use super::{Vec3,Mat4,vec3};
        use eframe::egui::{Event,UserData,ViewportCommand};
        use std::{path::PathBuf,sync::{OnceLock,Mutex},time::Instant};
        static OUT:OnceLock<Option<PathBuf>>=OnceLock::new();
        let out=OUT.get_or_init(||std::env::var_os("OPENANI_QA_KNOCK_LIVE217").map(PathBuf::from)).as_ref()?;
        #[derive(Default)]struct Test{start:Option<Instant>,seeded:bool,requested:bool,knocking:bool,released:bool,hold:usize,hit:Option<f32>,done:bool}
        static TEST:OnceLock<Mutex<Test>>=OnceLock::new();
        let mut q=TEST.get_or_init(||Mutex::new(Test::default())).lock().ok()?;
        if q.done{return None;}
        ctx.request_repaint();
        let el=q.start.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        let finish=|msg:String| {let _=std::fs::write(out.join("result.txt"),msg);ctx.send_viewport_cmd(ViewportCommand::Close);};
        if !q.seeded && self.has_resident && self.can_serve {
            self.eye=vec3(4.79,1.51,4.96);
            self.home.open[1]=false;self.home.slide[1]=0.;
            self.set_bath_latch203(true);
            self.eye=vec3(3.08,1.52,4.99);
            let d=(vec3(3.75,1.23,5.43)-self.eye).normalize();
            self.yaw=(-d.x).atan2(-d.z);self.pitch=d.y.asin();
            self.resident.stop_walking();
            self.resident.position=vec3(3.40,0.,5.48);
            self.ceiling=true;self.home.lights=[true;4];
            let target=vec3(4.8,0.,5.48);
            self.resident.approach(target,std::collections::VecDeque::from([target]),self.settings.agent_stride_m);
            q.seeded=true;
        }
        let timer=self.home.privacy203.arm();
        if timer>0.{q.knocking=true;}
        if (0.36..0.61).contains(&timer){
            if let Some((wr,_))=model.kettle_grip{
                let x=body.transform_point3(wr).x;
                q.hit=Some(q.hit.map_or((x-3.945).abs(),|g|g.min((x-3.945).abs())));
                if !q.requested {q.requested=true;ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));}
            }
        }
        if q.requested && !out.join("knock217.png").is_file(){
            if let Some(img)=ctx.input(|i|i.events.iter().find_map(|e|match e{Event::Screenshot{image,..}=>Some(image.clone()),_=>None})){
                let pixels:Vec<_>=img.pixels.iter().flat_map(|p|p.to_array()).collect();
                let _=image::save_buffer(out.join("knock217.png"),&pixels,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8);
            }
        }
        if q.knocking && timer==0. && !q.released {
            if self.home.privacy203.locked && !self.home.open[1] && self.resident.position.x<3.67{q.hold+=1;}
            if q.hold>=8 && out.join("knock217.png").is_file(){q.released=true;}
        }
        if q.released && self.home.privacy203.locked && !self.home.open[1] && q.hit.is_some_and(|x|x<0.12){
            finish(format!("PASS actual humanoid knock; least wrist-to-door plane {:.3} m; {} consecutive sampled waiting frames while latched",q.hit.unwrap(),q.hold));q.done=true;
        }else if el>31. {
            finish(format!("NOT_VERIFIED: seeded={} knocked={} grip_gap={:?} waiting_frames={} released={} actor={:?} slide={}",q.seeded,q.knocking,q.hit,q.hold,q.released,self.resident.position,self.home.slide[1]));q.done=true;
        }
        let eye=self.eye;let at=vec3(3.75,1.23,5.43);
        Some((eye,Mat4::perspective_rh_gl(55f32.to_radians(),rect.aspect_ratio(),0.035,96.)*Mat4::look_at_rh(eye,at,Vec3::Y)))
    }
}
