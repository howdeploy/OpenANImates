//! The water plane, hand grip, hit targets and the two toys share room metres.
use super::{Action, HandSide, Mat4, Object, Quat, Room, Vec3, furniture::BATH, smooth, vec3};
use glam::{Vec2, Vec3Swizzles, vec2};

const CATCH:f32=0.27;
const RELEASE:f32=0.22;
const SIZE:[f32;2]=[1.,0.71];

#[derive(Default)]
pub(super) struct Water {
    pub soak:f32,
    pub ducks:bool,
    pub filling:bool,
    pub held:Option<usize>,
    #[cfg(all(windows,feature="vr"))]
    pub vr_detached:[bool;2],
    pub ripples:[[f32;4];6], // world XZ, age in seconds, amplitude
    level:f32,
    show:f32,
    toys:[Duck;2],
    pub hand:HandSide,
    squeeze:f32,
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
    pub(super) fn ripple(&mut self,at:Vec3,strength:f32) {
        self.ripples.rotate_right(1);
        self.ripples[0]=[at.x,at.z,0.,strength];
    }

    pub(super) fn height(&self)->f32 { 0.12+0.31*smooth(self.level) }

    // Use linear progress for the recording, even though the surface eases in and out.
    pub(super) fn flow(&self)->Option<(&'static str,Vec3,f32)> {
        if self.filling && self.level<1. {
            Some(("BathFill",BATH+vec3(0.169,0.446,-0.588),self.level))
        } else if self.filling {
            Some(("BathFoam",BATH+Vec3::Y*0.128,0.))
        } else if self.level>0. {
            Some(("BathDrain",BATH+vec3(0.,-0.177,-0.519),1.-self.level))
        } else { None }
    }

    pub fn airborne(&self)->bool { self.toys.iter().any(|d|d.flying) }

    fn detached(&self,i:usize)->bool {
        #[cfg(all(windows,feature="vr"))]
        if self.vr_detached[i]{return true;}
        self.held==Some(i)
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn push_water(&mut self,p:Vec3,velocity:Vec3) {
        for i in 0..2 {
            if self.detached(i) || self.toys[i].flying {continue}
            let distance=self.toys[i].at.xz().distance(p.xz());
            let influence=(1.-distance/0.30).clamp(0.,1.);
            let wave=velocity.clamp_length_max(1.6)*influence;
            self.toys[i].velocity+=wave*0.19;
            self.toys[i].spin+=wave.x-wave.z;
        }
    }

    fn step(&mut self,dt:f32,time:f32,guest:Option<Vec3>)->Option<(Vec3,f32,&'static str)> {
        let level=smooth(self.level);
        let h=self.height();
        let mut hit=None;
        let detached=[self.detached(0),self.detached(1)];
        for (i,d) in self.toys.iter_mut().enumerate() {
            if detached[i] {continue;}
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
            let drift=vec3((phase*0.52).cos(),0.,(phase*0.59).sin())*level*0.036;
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
        if !detached.contains(&true) && !self.airborne() {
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
            if detached[i] || d.flying {continue;}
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
    pub(super) fn water_tick(&mut self,dt:f32) {
        let guest=self.resident.rest.filter(|s|s.bath() && s.progress>0.235);
        let filling=self.water.ducks || self.water.soak>0. || guest.is_some()
            || self.motion.as_ref().is_some_and(|m|m.action==Action::Soak);
        let guest=guest.filter(|s|s.progress>0.69).map(|_|self.resident.centre());
        let w=&mut self.water;
        w.filling=filling;
        w.level=(w.level+if filling {dt/1.76} else {-dt/2.62}).clamp(0.,1.);
        for ripple in &mut w.ripples {
            ripple[2]=(ripple[2]+dt).min(1.6);
            if ripple[2]>=1.6 {ripple[3]=0.;}
        }
        w.show=(w.show+if w.ducks {dt/0.53} else {-dt/0.32}).clamp(0.,1.);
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
        self.water.ripple(at,strength);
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

    pub(super) fn reachable_ducks(&self)->impl Iterator<Item=(usize,Vec3)>+'_ {
        self.water.toys.iter().enumerate().filter_map(move |(i,d)|{
            #[cfg(all(windows,feature="vr"))]
            if self.water.vr_detached[i] || self.vr_duck_position(i).is_some(){return None;}
            let delta=d.at+Vec3::Y*0.064*SIZE[i]-self.eye;
            (self.water.ducks && self.water.show>=0.95 && !d.flying && !self.busy_hand()
                && d.at.y>=self.water.height()-0.033 && delta.length()<self.settings.reach_m).then_some((i,delta))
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

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_drop_duck(&mut self,i:usize,at:Vec3){
        self.vr_float_duck(i,at,Vec3::ZERO);
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_float_duck(&mut self,i:usize,at:Vec3,velocity:Vec3){
        let xz=inside(at.xz(),smooth(self.water.level),SIZE[i]);
        let start=vec3(xz.x,at.y.max(self.water.height()+0.065),xz.y);
        self.water.toys[i]=Duck{at:start,flying:true,velocity:velocity.clamp_length_max(3.),..Default::default()};
        self.water.vr_detached[i]=false;
        if self.water.held==Some(i) {
            self.water.held=None;
            self.water.squeeze=0.;
        }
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

    fn duck_rest(&self,i:usize,show:f32)->(Vec3,f32,f32) {
        let d=&self.water.toys[i];
        let roll=if d.flying {d.velocity.y*0.165} else {
            0.066*(self.clock*2.3+i as f32*1.4).sin()+d.velocity.y*0.36
        };
        (d.at+Vec3::Y*((1.-show)*0.136),d.yaw,roll)
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_floating_duck(&self,i:usize)->Option<Mat4> {
        (self.water.ducks && self.water.show>=0.95 && !self.water.detached(i) && !self.water.toys[i].flying)
            .then(||self.vr_duck_rest(i))
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_duck_rest(&self,i:usize)->Mat4 {
        let (at,yaw,roll)=self.duck_rest(i,smooth(self.water.show));
        Mat4::from_rotation_translation(Quat::from_rotation_y(yaw)*Quat::from_rotation_x(roll),at)
    }

    pub(super) fn duck_pose(&self,pose:&mut super::interior::Pose) {
        if self.water.show<=0. {return;}
        let m=self.motion.as_ref();
        let toss=m.filter(|m|matches!(m.action,Action::TossDuck(_)));
        let take=m.and_then(|m|if let Action::TakeDuck(i)=m.action {Some((i,m.time))} else {None});
        let (hand_at,hand_yaw)=self.duck_grip(toss.map_or(0.,|m|m.time));
        let pressure=ease((0.31-self.water.squeeze)/0.068)*ease(self.water.squeeze/0.177);
        let show=smooth(self.water.show);
        for i in 0..self.water.toys.len() {
            let held=self.water.held==Some(i);
            let (mut at,mut yaw,mut roll)=self.duck_rest(i,show);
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
