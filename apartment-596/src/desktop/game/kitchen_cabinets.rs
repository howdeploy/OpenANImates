//! Articulated doors for the sink base and nearby upper cabinet.
use super::{Action,Object,Room,Vec3,vec3};
use glam::{Vec2,Vec3Swizzles};

pub(super) const COUNT:usize=5;
const HINGES:[Vec2;COUNT]=[Vec2::new(-3.268,5.341),Vec2::new(-3.539,4.705),Vec2::new(-3.539,5.852),Vec2::new(-3.251,8.333),Vec2::new(-3.522,8.347)];
const ARC:[f32;COUNT]=[1.48,1.45,-1.45,-1.42,-1.39];
// Actual fascia envelopes at rest, measured on the base mesh.
pub(super) const FACES:[(Vec3,Vec3);COUNT]=[
    (vec3(-3.269,0.489,5.614),vec3(0.022,0.371,0.3005)),
    (vec3(-3.539,2.066,4.981),vec3(0.022,0.437,0.294)),
    (vec3(-3.539,2.066,5.578),vec3(0.022,0.437,0.294)),
    (vec3(-3.269,0.489,8.058),vec3(0.022,0.371,0.3005)),
    (vec3(-3.539,2.066,8.099),vec3(0.022,0.437,0.277)),
];
const PULLS:[Vec3;COUNT]=[
    vec3(-3.217,0.727,5.830),vec3(-3.488,1.762,5.199),vec3(-3.488,1.762,5.360),
    vec3(-3.217,0.727,7.842),vec3(-3.488,1.762,7.898),
];

#[derive(Default)]
pub(super) struct Cabinets {
    pub position:[f32;COUNT],
    initial:[f32;COUNT],
}

fn moved(i:usize,p:Vec3,open:f32)->Vec3 {
    let q=p.xz()-HINGES[i];
    let (s,c)=(ARC[i]*open).sin_cos();
    let q=HINGES[i]+Vec2::new(c*q.x+s*q.y,-s*q.x+c*q.y);
    vec3(q.x,p.y,q.y)
}

pub(super) fn name(i:usize)->(&'static str,&'static str) {
    match i {
        0=>("Шкаф под мойкой","Under-sink cabinet"),
        1=>("Верхний шкаф: левая дверца","Wall cabinet: left door"),
        2=>("Верхний шкаф: правая дверца","Wall cabinet: right door"),
        3=>("Нижний шкаф у духовки","Base cabinet by the oven"),
        _=>("Верхний шкаф у плиты","Wall cabinet by the range"),
    }
}

impl Cabinets {
    pub fn pose(&self)->[f32;COUNT] {self.position}
    pub fn grip(&self,i:usize)->Vec3 { moved(i,PULLS[i],self.position[i]) }
    pub fn normal(&self,i:usize)->Vec3 {
        let (s,c)=(ARC[i]*self.position[i]).sin_cos();
        vec3(c,0.,-s)
    }
    pub fn begin(&mut self,i:usize) {self.initial[i]=self.position[i];}
    pub fn choice(&self,i:usize)->Action {if self.position[i]>0.50{Action::Close}else{Action::Open}}
    fn planned(&self,i:usize,open:bool,progress:f32)->f32 {
        self.initial[i]+((if open{1.}else{0.})-self.initial[i])*progress
    }
    pub fn volumes(&self)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_ {
        // Six small slices closely cover the rotating panel rather than
        // blocking the whole swept quarter circle while it is stationary.
        (0..COUNT).flat_map(move |i| {
            let (p,h)=FACES[i];
            let (s,c)=(ARC[i]*self.position[i]).sin_cos();
            let depth=h.z/6.;
            let half=vec3(h.x*c.abs()+depth*s.abs(),h.y,h.x*s.abs()+depth*c.abs());
            (0..6).map(move |k| {
                let z=p.z-h.z+(2*k+1) as f32*depth;
                (Object::KitchenCabinet(i),moved(i,vec3(p.x,p.y,z),self.position[i]),half)
            })
        })
    }
    fn clear_arc(&self,i:usize,to:f32,p:Vec3,radius:f32)->bool {
        let (centre,half)=FACES[i];
        let a=centre-Vec3::Z*half.z;
        let b=centre+Vec3::Z*half.z;
        let from=self.position[i];
        (0..=16).all(|j|{
            let t=from+(to-from)*(j as f32/16.);
            let a=moved(i,a,t).xz();
            let b=moved(i,b,t).xz();
            let v=b-a;
            let q=p.xz()-a;
            let near=q-v*(q.dot(v)/v.length_squared()).clamp(0.,1.);
            near.length_squared()>(radius+half.x)*(radius+half.x)
        })
    }
}
impl Room {
    pub(super) fn cabinet_can_move(&self,i:usize,next:f32)->bool {
        self.kitchen.cabinets.clear_arc(i,next,self.eye,0.20) &&
            (!self.has_resident || self.kitchen.cabinets.clear_arc(i,next,self.resident.position,0.25))
    }
    pub(super) fn advance_cabinet(&mut self,i:usize,open:bool,progress:f32) {
        let next=self.kitchen.cabinets.planned(i,open,progress);
        if self.cabinet_can_move(i,next){ self.kitchen.cabinets.position[i]=next; }
    }
}

