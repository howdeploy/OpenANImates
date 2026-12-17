//! Metre-space partitions shared by targeting, locomotion and route finding.
use super::{Action,Object,Room,Vec3,russian,smooth,vec3};

pub(super) fn inside(x:f32,z:f32) -> bool {
    (x.abs()<3. && (-3.0..3.).contains(&z))
        || (x.abs()<4. && (3.0..9.8).contains(&z))
        || ((4.0..5.2).contains(&x) && (3.0..4.6).contains(&z))
        || ((4.0..6.6).contains(&x) && (4.6..7.).contains(&z))
}

pub(super) fn zone(p:Vec3)->&'static str {
    if p.z<3. { "bedroom" } else if p.x<4. { "living_room" }
    else if p.z<4.6 { "entry" } else { "bathroom" }
}

#[derive(Default)]
pub(super) struct Home {
    pub open:[bool;2],
    pub lights:[bool;4],
    pub curtain:f32,
    pub(super) slide:[f32;2],
    blanket:f32,
    drape:Vec3,
    drape_velocity:Vec3,
    pub level:u8,
    throw:usize,
    swap:bool,
}

// Wall plates in hall.py, facing out from the wall.
pub(super) const SWITCHES:[(Vec3,Vec3);4]=[
    (vec3(0.84,1.14,3.088),Vec3::Z),
    (vec3(-0.84,1.14,3.088),Vec3::Z),
    (vec3(4.23,1.14,3.208),Vec3::Z),
    (vec3(3.912,1.14,4.718),Vec3::NEG_X),
];

pub(super) fn switch_cue(obj:Object,on:bool)->&'static str {
    match (obj,on) {
        (Object::Light(3),true)=>"BathLightOn",
        (Object::Light(3),false)=>"BathLightOff",
        _=>"LightRemoteSwitchOn",
    }
}

fn jamb(i:usize) -> Vec3 { if i==0 { vec3(0.,0.,3.) } else { vec3(4.,0.,5.46) } }
fn normal(i:usize) -> Vec3 { if i==0 { Vec3::Z } else { Vec3::X } }
fn along(i:usize) -> Vec3 { if i==0 { Vec3::X } else { -Vec3::Z } }

pub(super) fn door(i:usize,travel:f32)->(Object,Vec3,Vec3) {
    let frame=along(i);
    let shift=0.98*smooth(travel);
    (Object::Door(i),jamb(i)+Vec3::Y*1.106-frame*(shift*0.5),
        frame.abs()*(0.5315-shift*0.5)+normal(i)*0.041+Vec3::Y*1.1)
}

impl Home {
    // Take a nearby pleat and draw the linked pair along the track.
    pub fn curtain_grip(&self,x:f32)->Vec3 {
        let side=if x<1.23 {-1.} else {1.};
        let u=(2.49-(x-1.23).abs())/2.508;
        let fold=0.15+0.20*((u-0.15)*5.).round().clamp(0.,4.);
        vec3(1.23+side*(2.49-fold*(0.526+1.982*self.curtain)),1.36,
            9.496+0.012*side*self.curtain*fold)
    }

    // A screen-space overlay cannot depth-test against a partition. Cull the
    // whole actor only when its bounds cannot be seen through the aperture.
    pub fn sightline(&self,eye:Vec3,centre:Vec3,half:Vec3)->bool {
        for i in 0..2 {
            let across=|p:Vec3| if i==0 { p.z<3. } else { p.x>4. && p.z>4.6 };
            if across(eye)==across(centre) { continue; }
            if self.slide[i]<=0. {return false;}
            let n=normal(i);
            let u=along(i);
            let from=eye-jamb(i);
            let to=centre-jamb(i);
            let a=from.dot(n);
            let b=to.dot(n);
            if a*b>0. {return false;} // The entry and bathroom share a solid wall.
            let extent=half+Vec3::splat(0.19);
            let depth=extent.dot(n.abs());
            if b.abs()<=depth {continue;}
            let slope=(to-from).dot(u)/(b-a);
            let middle=from.dot(u)-a*slope;
            let width=a.abs()/(a.abs()+b.abs()-depth)*(extent.dot(u.abs())+slope.abs()*depth);
            if middle+width<0.5315-0.98*smooth(self.slide[i]) || middle-width>0.54 {return false;}
        }
        true
    }

    // At a threshold the opening becomes the apparent source. Sound travels
    // around the corner even when a direct ray would cut through the wall.
    pub fn street(&self,eye:Vec3)->(Vec3,f32,f32) {
        let mut from=super::WINDOW;
        let mut path=0.;
        let mut transmission=1.;
        let mut cutoff=18_000_f32;
        for i in 0..2 {
            let portal=jamb(i)+Vec3::Y*1.35;
            let distance=(eye-portal).dot(normal(i));
            let threshold=smooth(((distance+0.38)/0.88).clamp(0.,1.));
            if threshold==0. || (i==1 && eye.z<4.6) { continue; }
            let open=smooth(self.slide[i]);
            path+=threshold*from.distance(portal);
            from=from.lerp(portal,threshold);
            transmission*=1.-threshold*(0.94-0.44*open);
            cutoff+=threshold*((410.+3100.*open).min(cutoff)-cutoff);
        }
        let d=path+from.distance(eye);
        (from,transmission/(1.+0.16*d*d),cutoff)
    }

    pub fn bath_transmission(&self,eye:Vec3)->f32 {
        let d=eye-jamb(1);
        let outside=smooth(((0.28-d.x.min(eye.z-4.6))/0.64).clamp(0.,1.));
        let hall=1.-outside*(0.89-0.54*smooth(self.slide[1]));
        let bedroom=smooth(((3.32-eye.z)/0.64).clamp(0.,1.));
        hall*(1.-bedroom*(0.89-0.54*smooth(self.slide[0])))
    }

    pub fn pose(&self)->[f32;4] {
        [smooth(self.slide[0]),smooth(self.slide[1]),self.blanket,self.throw as f32]
    }

    pub fn throw_motion(&self,pressure:f32)->[f32;4] {
        [self.drape.x,self.drape.y,(self.blanket-self.drape.z).clamp(-0.5,0.5),pressure]
    }

    pub fn handle(&self,i:usize,eye:Vec3)->Vec3 {
        let side=(eye-jamb(i)).dot(normal(i)).signum();
        jamb(i)+Vec3::Y*1.06+normal(i)*(0.046*side)+along(i)*(0.458-0.98*smooth(self.slide[i]))
    }

    pub fn volumes(&self)->impl Iterator<Item=(Object,Vec3,Vec3)> {
        use Object::*;
        let half=0.32+0.94*self.curtain;
        let wall=|x,z,w:f32,d:f32| (Solid,vec3(x,1.5,z),vec3(w*0.5,1.5,d*0.5));
        [
            wall(0.,-2.97,6.,0.06), wall(-2.97,0.,0.06,6.), wall(2.97,0.,0.06,6.),
            wall(-2.27,3.,3.46,0.12), wall(2.27,3.,3.46,0.12), door(0,self.slide[0]),
            wall(-3.97,6.4,0.06,6.8), wall(0.,9.77,8.,0.06),
            (HallCurtain,vec3(-1.26+half,1.4,9.54),vec3(half,1.36,0.08)),
            (HallCurtain,vec3(3.72-half,1.4,9.54),vec3(half,1.36,0.08)),
            wall(4.,3.09,0.12,0.18), wall(4.,4.71,0.12,0.42), wall(4.,7.9,0.12,3.8),
            wall(4.63,3.087,1.37,0.186), wall(4.63,4.543,1.37,0.086),
            wall(5.245,3.84,0.09,1.42),
            (Entrance,vec3(5.119,1.137,3.84),vec3(0.081,1.137,0.547)),
            wall(5.292,4.625,2.49,0.07), wall(5.292,6.965,2.49,0.07),
            wall(6.565,5.8,0.07,2.4), door(1,self.slide[1]),
            (Solid,vec3(-3.49,0.99,4.217),vec3(0.48,0.99,0.43)),
            (Workbench,vec3(-2.51,1.37,9.62),vec3(0.874,0.46,0.06)),
        ].into_iter().chain(SWITCHES.into_iter().enumerate().map(|(i,(p,n))|
            (Light(i),p,vec3(0.104,0.135,0.104)-n.abs()*0.07)))
    }

    pub fn tick_doors(&mut self,dt:f32) {
        for i in 0..self.slide.len() {self.tick_door(i,dt);}
    }

    pub fn tick_door(&mut self,i:usize,dt:f32) {
        self.slide[i]=(self.slide[i]+if self.open[i] { dt/0.85 } else { -dt/0.85 }).clamp(0.,1.);
    }

    pub fn tick(&mut self,dt:f32,yaw:f32,pitch:f32) {
        let target=if self.swap { 0. } else { self.level as f32 };
        self.blanket+=(target-self.blanket).clamp(-dt*3.4,dt*2.35);
        if self.swap && self.blanket<=0. {
            self.throw=1-self.throw;
            self.swap=false;
        }
        // A critically damped spring lets the hood follow a turn while the
        // hem settles behind the hands. The lap stays in the seat frame.
        if self.blanket<=0. {
            self.drape=Vec3::ZERO;
            self.drape_velocity=Vec3::ZERO;
        } else {
            let turn=yaw.sin().atan2(yaw.cos());
            let target=vec3((turn*0.72).clamp(-1.04,1.04),(pitch*0.45).clamp(-0.49,0.50),self.blanket);
            super::follow(&mut self.drape,&mut self.drape_velocity,target,16.,dt);
        }
    }

    pub fn sit(&mut self,eye:Vec3) -> Vec3 {
        let sofa=super::furniture::SOFA;
        self.throw=usize::from(eye.z>sofa.z);
        self.swap=false;
        self.level=0;
        vec3(sofa.x+0.213,0.,sofa.z+((eye.z-sofa.z)/0.954).round().clamp(-1.,1.)*0.954)
    }
}

impl Room {
    pub(super) fn panel_open(&self)->bool {
        self.speaker.visible || self.decor.visible || self.tv.visible
    }

    pub(super) fn on_sofa(&self)->bool {
        self.seat==Some(Object::Sofa) || self.motion.as_ref().is_some_and(|m| m.object==Object::Sofa)
    }

    pub(super) fn sofa_access(&self)->bool {
        let delta=self.eye-super::furniture::SOFA;
        self.seat.is_none() && delta.x>0.72 && delta.z.abs()<1.65
    }

    pub(super) fn above_throw(&self, mut p:Vec3)->Vec3 {
        let lap=smooth(self.home.blanket.min(1.));
        if lap==0. {return p;}
        let collar=smooth((self.home.blanket-1.).clamp(0.,1.));
        // Keep the resting wrist outside the shawl when looking down.
        let out=(p-self.eye)*vec3(1.,0.,1.);
        p+=out.normalize_or_zero()*(0.39-out.length()).max(0.)*collar;
        p.y+=(self.eye.y-0.306+0.12*collar-p.y).max(0.)*lap;
        p
    }

    pub(super) fn doorway_occupied(&self,i:usize)->bool {
        let across=|point:Vec3,r:f32| {
            let p=point-jamb(i);
            p.dot(normal(i)).abs()<r+0.048 && p.dot(along(i)).abs()<0.54+r
        };
        across(self.eye,0.21) || across(self.resident.centre(),0.32)
    }

    pub(super) fn set_door(&mut self,i:usize,open:bool) {
        if self.home.open[i]==open { return; }
        if !open && self.doorway_occupied(i) {
            self.notice(if russian() {"Освободи дверной проём"} else {"Clear the doorway first"}.into());
            return;
        }
        self.home.open[i]=open;
        let cue=match (i,open) {
            (1,true)=>"BathDoorOpen", (1,false)=>"BathDoorClose",
            (_,true)=>"ClosetOpen", (_,false)=>"ClosetClose",
        };
        self.sound(cue,self.home.handle(i,self.eye));
    }

    // The path planner sees a passage. Slow at the threshold until the
    // sliding panel actually clears both shoulders.
    pub(super) fn wait_for_door(&mut self,from:Vec3,goal:Vec3)->bool {
        for i in 0..2 {
            let a=(from-jamb(i)).dot(normal(i));
            let b=(goal-jamb(i)).dot(normal(i));
            let approaching=b.abs()<0.35 && b.abs()<a.abs();
            if a.abs()>1.4 || (a*b>0. && !approaching) || (a-b).abs()<0.001 { continue; }
            let crossing=from.lerp(goal,(a/(a-b)).clamp(0.,1.));
            if (crossing-jamb(i)).dot(along(i)).abs()>0.54 { continue; }
            self.set_door(i,true);
            if a.abs()<0.55 && self.home.slide[i]<0.96 { return true; }
        }
        false
    }

    pub(super) fn cover(&mut self,action:Action) {
        use Action::*;
        self.home.level=match action {
            BlanketLap=>1,BlanketShoulders=>2,BlanketTent=>3,
            SwapThrow=>{ self.home.swap=true; self.home.level },
            _=>{ self.home.swap=false; 0 },
        };
        self.sound("BedRollOver",self.hips+Vec3::Y*0.71);
    }
}
