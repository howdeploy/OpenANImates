//! Both chairs face the table. Enter from the open side, clear the backrest
//! and reverse the same path on departure, even after looking around.
use super::{Action,Motion,Object,Room,Vec3,vec3,russian,smooth,furniture::DINING_CHAIRS};
use std::f32::consts::PI;

pub(super) const TRAVEL:f32=0.396;

#[cfg(feature="room-dev")]
pub(super) fn verify_layout184(){
    use super::{actions,free_placement,galley,furniture::DINING};
    use Action::*;
    let mut r=Room::default();
    r.has_resident=false;
    let table=Object::DiningTable;
    assert!(r.volumes().any(|(o,c,_)|o==table && c==DINING));
    let act=|r:&mut Room,o: Object,a: Action|{
        r.act(o,actions::Step::plain(a),r.settings.gesture);
        assert!(r.motion.is_some(),"dining motion did not start");
        for _ in 0..340 {if r.motion.is_none(){break;}r.tick(0.016);}
        assert!(r.motion.is_none(),"dining motion did not settle");
    };
    for i in 0..2{
        let o=Object::DiningChair(i);
        let c=DINING_CHAIRS[i];
        let start=vec3(c.x-0.77,1.58,c.z+back(i).z*0.10);
        assert!(r.walkable(start));
        r.eye=start;
        let ray=(c+back(i)*0.15+Vec3::Y*0.20-r.eye).normalize();
        r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
        assert!(r.target()==Some(o),"new chair must be ray-targetable");
        act(&mut r,o,Sit);
        assert!(r.seat==Some(o));
        assert!((r.eye.x-c.x).abs()<0.01);
        act(&mut r,o,ScootOut);
        assert!((r.dining_position(i)-c).length()>0.38);
        act(&mut r,o,ScootIn);
        act(&mut r,o,Stand);
        assert!(r.seat.is_none() && r.eye.distance(start)<0.02);
    }
    let p=free_placement::saved_landing(1,-1835,6785).unwrap();
    assert_eq!(free_placement::saved_coords(p.at),(1,-1835,6785));
    assert!(r.free_clear(p,free_placement::Held::Drink(0).foot()));
    assert!((galley::DISH.x-DINING.x).abs()<0.36);
    for i in 0..28{
        let z=5.75+i as f32*0.103;
        assert!(r.walkable(vec3(-2.18,1.58,z)),"clear working aisle at z={z}");
    }
    eprintln!("LAYOUT184_OK two chair rays and sit/pull/tuck/stand; free-drink round trip and kitchen aisle");
}

pub(super) const HIP_HEIGHT:f32=0.553;
const SIT:f32=2.24;
const RISE:f32=1.61;

pub(super) fn back(i:usize)->Vec3 {if i==0 {Vec3::NEG_Z} else {Vec3::Z}}

pub(super) fn side(i:usize,x:f32)->f32 {if x<DINING_CHAIRS[i].x {-1.} else {1.}}

fn ease(t:f32,a:f32,b:f32)->f32 {smooth(((t-a)/(b-a)).clamp(0.,1.))}

// The hand, the seat and the sound cues share the same contact times.
fn phase(m:&Motion,t:f32)->f32 {
    if m.action==Action::Stand {RISE-t} else {t-(m.duration-SIT)}
}

pub(super) fn grip(m:&Motion)->f32 {
    let t=phase(m,m.time);
    ease(t,0.,0.17)*(1.-ease(t,0.59,0.79))
}

pub(super) fn entry(i:usize,from:Vec3)->(Vec3,Vec3) {
    let c=DINING_CHAIRS[i];
    let seat=vec3(c.x,1.58,c.z);
    let side=Vec3::X*side(i,from.x);
    let beside=seat+side*0.55+back(i)*0.084;
    let d=from-seat;
    let corner=if d.x.abs()<0.5 {
        seat+side*0.55+back(i)*d.dot(back(i)).max(0.54)
    } else if d.dot(back(i))<0. {
        seat+side*0.81+back(i)*0.084
    } else {beside};
    (corner,beside)
}

impl Room {
    pub(super) fn dining_seat(&self)->Option<usize> {
        match self.seat.or_else(||self.motion.as_ref().map(|m|m.object)) {
            Some(Object::DiningChair(i))=>Some(i),
            _=>None,
        }
    }

    pub(super) fn sliding_seat(&self)->Option<(Object,bool)> {
        let seat=self.seat?;
        match seat {
            Object::Chair=>Some((seat,self.pulled)),
            Object::DiningChair(i)=>Some((seat,self.dining[i]>0.5)),
            _=>None,
        }
    }

    pub(super) fn dining_position(&self,i:usize)->Vec3 {
        DINING_CHAIRS[i]+back(i)*(TRAVEL*self.dining[i])
    }

    pub(super) fn start_dining(&mut self,i:usize,action:Action)->Option<f32> {
        if self.guest_chair()==Some(i){return None;}
        if matches!(action,Action::ScootIn|Action::ScootOut) {return Some(0.74);}
        let down=action==Action::Sit;
        let from=if down {vec3(self.eye.x,1.58,self.eye.z)} else {self.standing};
        let (corner,beside)=entry(i,from);
        if down {
            let (_,centre,half)=self.resident.volume(self.interactions.frame.as_deref());
            let delta=centre-DINING_CHAIRS[i];
            let blocked=self.has_resident && delta.x.abs()<half.x+0.29 && (delta.dot(back(i))-TRAVEL*0.5).abs()<half.z+0.28+TRAVEL*0.5;
            // A long reach can pick the far backrest across the tabletop.
            let clear=|a:Vec3,b:Vec3| {
                let steps=(a.distance(b)/0.12).ceil().max(1.) as usize;
                (1..=steps).all(|n|self.walkable(a.lerp(b,n as f32/steps as f32)))
            };
            if blocked || !clear(from,corner) || !clear(corner,beside) {
                self.notice(if russian() {"Нужно место сбоку и за спинкой стула"} else {"Clear the space beside and behind the chair"}.into());
                return None;
            }
            self.standing=from;
            self.on_bed=false;
        }
        let walk=(from.distance(corner)+corner.distance(beside))/self.settings.walk_mps.clamp(1.2,2.4);
        Some(walk+if down {SIT} else {RISE})
    }

    pub(super) fn dining_step(&mut self,i:usize,prev:f32) {
        use Action::*;
        let Some(m)=&self.motion else {return;};
        let (t,end,action,[yaw,pitch])=(m.time,m.duration,m.action,m.angles);
        let dir=back(i);
        let at=DINING_CHAIRS[i];
        let hips=|slide:f32|vec3(at.x,0.,at.z)+dir*(0.024+TRAVEL*slide);
        let eye=|p:Vec3|p+Vec3::Y*(HIP_HEIGHT+0.622)-dir*0.034;
        if matches!(action,ScootIn|ScootOut) {
            let out=action==ScootOut;
            let roll=ease(t,0.1,end-0.09);
            self.dining[i]=if out {roll} else {1.-roll};
            self.hips=hips(self.dining[i]);
            let lean=super::lean_pulse(t/end);
            self.eye=eye(self.hips)-(Vec3::Y*0.031+dir*0.041)*lean;
            self.pitch=pitch-0.044*lean;
            if prev<0.1 && t>=0.1 {self.sound(if out {"WoodChairPull"} else {"WoodChairPush"},self.dining_position(i));}
            return;
        }
        let down=action==Sit;
        let (a,b)=(phase(m,prev),phase(m,t));
        let (corner,beside)=entry(i,self.standing);
        let first=self.standing.distance(corner);
        let length=first+corner.distance(beside);
        let walk=end-(if down {SIT} else {RISE});
        let travel=length*ease(b,-walk.max(0.001),0.);
        let approach=if travel<first {
            self.standing.lerp(corner,travel/first)
        } else {
            corner.lerp(beside,(travel-first)/(length-first).max(0.0001))
        };
        let pull=ease(b,0.15,0.62);
        let tuck=ease(b,RISE,SIT);
        self.dining[i]=pull-tuck;
        let landing=hips(self.dining[i]);
        let pivot=ease(b,0.55,1.12);
        let drop=ease(b,1.04,RISE);
        let bend=(PI*pull).sin();
        let lean=(PI*tuck).sin();
        let gap=vec3(at.x,1.58,at.z)-dir*0.012;
        self.hips=landing-dir*(0.19*(1.-drop));
        self.eye=approach.lerp(gap,pivot).lerp(eye(landing),drop);
        self.eye.y-=0.101*bend+0.031*lean+0.022*(PI*drop).sin();
        if down {self.eye.y+=(m.start.y-1.58)*(1.-ease(t,0.,0.23));}
        self.sitting=ease(b,1.10,1.56);
        // Look towards the near end of the bow while pulling. The torso
        // remains aligned with the table once the legs come into view.
        let turn=ease(t,0.,if down {0.42} else {0.68});
        let glance=1.-ease(b,0.45,1.46);
        let azimuth=(self.eye.x-at.x).abs().atan2((self.eye-at).dot(dir)-0.165).min(1.83);
        let facing=self.seat_yaw();
        let delta=yaw-facing;
        self.yaw=facing+delta.sin().atan2(delta.cos())*(1.-turn)
            +side(i,self.standing.x)*dir.z*azimuth*glance*turn;
        let gaze=if down {-0.33} else {-0.18};
        let look=glance*ease(b,-0.45,0.09);
        self.pitch=pitch+(gaze+(-0.88-gaze)*look-pitch)*turn-0.055*lean;
        if length>0.33 && (a< -0.19)!=(b< -0.19) {self.sound("Footstep",vec3(approach.x,0.,approach.z));}
        if down {
            if a<0.15 && b>=0.15 {self.sound("WoodChairPull",at);}
            if a<1.38 && b>=1.38 {self.sound("WoodChairSitDown",self.dining_position(i));}
            if a<RISE && b>=RISE {self.sound("WoodChairPush",self.dining_position(i));}
        } else {
            if prev==0. {self.sound("WoodChairStandUp",self.dining_position(i));}
            if a>0.62 && b<=0.62 {self.sound("WoodChairPush",self.dining_position(i));}
        }
        if t>=end {
            debug_assert!(self.dining[i].abs()<0.0001 && (self.sitting==1.)==down);
            self.seat=down.then_some(Object::DiningChair(i));
            self.dining[i]=0.;
            self.eye=if down {eye(self.hips)} else {self.standing};
        }
    }
}
