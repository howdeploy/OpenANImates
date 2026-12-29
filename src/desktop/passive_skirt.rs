//! Conservative, pose-driven secondary motion. No target, gesture, underlayer or tear.
use glam::{Vec2, Vec3};
use std::collections::{HashMap, HashSet};

#[path="passive_spring.rs"]
mod spring;

#[derive(Default)]
pub(crate) struct Swing {
    last: Option<(u64, Vec2)>,
    response: spring::Response,
}
impl Swing {
    #[cfg(all(test,ani_dx12))]
    pub(crate) fn proof_exact(&self,b:&Self)->bool{
        let Self{last,response}=self;
        last.map(|(t,v)|(t,v.to_array().map(f32::to_bits)))==b.last.map(|(t,v)|(t,v.to_array().map(f32::to_bits)))
            &&response.proof_exact(&b.response)
    }
    pub(crate) fn advance(&mut self, now: u64, driver: Vec2) -> Vec2 {
        if !driver.is_finite() { *self=Self::default(); return Vec2::ZERO; }
        let Some((then, prev))=self.last else { self.last=Some((now,driver)); return Vec2::ZERO; };
        if now == then { return self.response.value().truncate(); }
        self.last=Some((now,driver));
        let dt=(now.saturating_sub(then) as f32)*0.001;
        if !(0.0..=0.15).contains(&dt) || dt<0.0001 || driver.distance(prev)>0.18 {
            self.response=spring::Response::default(); return Vec2::ZERO;
        }
        let v=((prev-driver)/dt*1.7).clamp_length_max(1.);
        self.response.advance(dt,v.extend(0.)).truncate()
    }
}
pub(crate) struct Panel { weights:Vec<f32>, movable:usize, pub(crate) reason:&'static str }
impl Panel {
    pub(crate) fn inactive(reason:&'static str)->Self{Self{weights:Vec::new(),movable:0,reason}}
    pub(crate) fn movable(&self)->usize { self.movable }
    pub(crate) fn bind(points:&[Vec3], tris:&[u32], joint_weights:&[f32], metre:f32,
            opaque_face: impl Fn(usize)->bool) -> Self {
        let reject=Self::inactive;
        if !metre.is_finite() || metre<1e-5 || points.len()!=joint_weights.len() ||
            tris.len()<24 || tris.len()>300_000 || points.len()>100_000 || tris.len()%3!=0 {
            return reject("invalid_or_oversize_mesh");
        }
        let mut used=vec![false;points.len()]; let mut lo=Vec3::splat(f32::INFINITY); let mut hi=-lo;
        for &idx in tris {let i=idx as usize; if i>=points.len() || !points[i].is_finite() {return reject("invalid_vertex");}
            used[i]=true;lo=lo.min(points[i]);hi=hi.max(points[i]);}
        let size=(hi-lo)/metre;
        if !(0.035..1.4).contains(&size.y) || size.x<0.07 || size.z<0.048 {return reject("not_a_wraparound_skirt");}
        let c=(lo+hi)*0.5;
        let xz=|p:Vec3|Vec2::new(p.x-c.x,p.z-c.z)/metre;
        // A flat flap/coat tail cannot grant this binding. Both waist and hem
        // bands must encircle the centre, checked on actual triangle segments.
        for h in [0.35,0.65] {
            let y=lo.y+(hi.y-lo.y)*h;
            let mut covered=0u32;
            for t in tris.chunks_exact(3) {
                let v=[points[t[0] as usize],points[t[1] as usize],points[t[2] as usize]];
                let mut cut=[Vec2::ZERO;2];let mut k=0;
                for (a,b) in [(v[0],v[1]),(v[1],v[2]),(v[2],v[0])] {
                    if (a.y<=y && b.y>y)||(b.y<=y && a.y>y) {
                        if k<2 {cut[k]=xz(a.lerp(b,(y-a.y)/(b.y-a.y)));} k+=1;
                    }
                }
                if k!=2 {continue;}
                let edge=cut[1]-cut[0];
                for j in 0..24 {
                    if covered&(1<<j)!=0 {continue;}
                    let (sn,cs)=((j as f32+0.37)*std::f32::consts::TAU/24.).sin_cos();
                    let d=Vec2::new(cs,sn);let denom=d.perp_dot(edge);
                    if denom.abs()<1e-9 {continue;}
                    let r=cut[0].perp_dot(edge)/denom;let u=cut[0].perp_dot(d)/denom;
                    if r>0.02 && (0.0..=1.0).contains(&u) {covered|=1<<j;}
                }
                if covered==0xFFFFFF {break;}
            }
            if covered!=0xFFFFFF {return reject("open_or_unverified_skirt_bands");}
        }
        // Weld UV duplicates only for pinning and weights. Original buffers are never edited.
        let key=|i:usize| ((points[i]-c)*(100_000./metre)).round().as_ivec3().to_array();
        let mut pinned=HashSet::new();let mut edges=HashMap::<([i32;3],[i32;3]),u32>::new();
        let mut weights=HashMap::<[i32;3],f32>::new();
        for (f,t) in tris.chunks_exact(3).enumerate() {
            let ii=[t[0] as usize,t[1] as usize,t[2] as usize];let p=ii.map(key);
            for (a,b) in [(p[0],p[1]),(p[1],p[2]),(p[2],p[0])] {
                if a!=b {*edges.entry((a.min(b),a.max(b))).or_default()+=1;}
            }
            if !opaque_face(f) {pinned.extend(p);}
            for i in ii {
                let h=(points[i].y-lo.y)/(hi.y-lo.y);
                // Entire upper/lower bands and bell-opening remain exactly authored.
                let band=(((h-0.18)/0.28).clamp(0.,1.)*((0.82-h)/0.28).clamp(0.,1.)).powi(2);
                let jw=joint_weights[i];
                let w=if jw.is_finite(){band*jw.clamp(0.,1.)}else{0.};
                weights.entry(key(i)).and_modify(|v|*v=v.min(w)).or_insert(w);
            }
        }
        for ((a,b),n) in edges {if n!=2 {pinned.insert(a);pinned.insert(b);}}
        // One-ring guard around every open/material edge.
        let core=pinned.clone();
        for t in tris.chunks_exact(3) {let p=[key(t[0] as _),key(t[1] as _),key(t[2] as _)];
            if p.iter().any(|i|core.contains(i)) {pinned.extend(p);}}
        let weights=(0..points.len()).map(|i|if !used[i] || pinned.contains(&key(i)){0.}
            else {*weights.get(&key(i)).unwrap_or(&0.)}).collect::<Vec<_>>();
        let movable=weights.iter().filter(|&&w|w>0.02).count();
        if movable<12{return reject("no_verified_mobile_interior");}
        Self {weights,movable,reason:"weighted_outward_drape_pinned_hem"}
    }
    pub(crate) fn apply(&self, points:&[Vec3], hips:Vec3, flow:Vec2, metre:f32)->Option<Vec<Vec3>>{
        if self.movable==0 || self.weights.len()!=points.len() || !flow.is_finite() ||
            !hips.is_finite() || !(metre>0.) || flow.length_squared()<1e-7 {return None;}
        let flow=flow.clamp_length_max(1.);
        let mut out=points.to_vec();let mut changed=false;
        for ((p,q),&w) in points.iter().zip(&mut out).zip(&self.weights) {
            if w<=0. {continue;}
            let n=Vec2::new(p.x-hips.x,p.z-hips.z).normalize_or_zero();
            let disp=0.004*metre*w*n.dot(flow).max(0.);
            // Strictly horizontal + outward; no vertex lifts or pulls cloth inward.
            if disp>0.000001*metre {q.x+=n.x*disp;q.z+=n.y*disp;changed=true;}
        }
        changed.then_some(out)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_seam_caps_and_outward_only_on_covered_training_smock(){
        let mut points=Vec::new();let mut t=Vec::new();let mut jw=Vec::new();
        // Duplicated UV seam (columns 0/N); a solid nonanatomical core radius
        // 0.07 extends from y=-0.2 to 1.0; opaque training cloth radius is 0.15.
        const N:usize=24;const ROWS:usize=12;
        for r in 0..ROWS {for s in 0..=N {
            let (z,x)=((s%N) as f32*std::f32::consts::TAU/N as f32).sin_cos();
            points.push(Vec3::new(0.15*x,r as f32*0.025,0.15*z));jw.push(1.);
        }}
        for r in 0..ROWS-1 {for s in 0..N{let a=(r*(N+1)+s) as u32;let b=a+1;let c=a+N as u32+1;let d=c+1;t.extend([a,c,b,c,d,b]);}}
        let material_edge=2*(5*N+2);
        let panel=Panel::bind(&points,&t,&jw,1.,|f|f!=material_edge);
        assert!(panel.movable()>12);
        let moved=panel.apply(&points,Vec3::ZERO,Vec2::X,1.).unwrap();
        let delta=|i:usize|moved[i]-points[i];
        for i in 0..points.len(){
            let d=delta(i);
            assert_eq!(d.y,0.);
            assert!(d.dot(points[i])>=-1e-8 && d.length()<=0.004001);
            let r=i/(N+1);if r<=1 || r>=ROWS-2 {assert_eq!(d,Vec3::ZERO);}
        }
        for r in 0..ROWS {assert_eq!(delta(r*(N+1)),delta(r*(N+1)+N));}
        for &i in &t[material_edge*3..material_edge*3+3] {assert_eq!(delta(i as usize),Vec3::ZERO);}
        assert!(Panel::bind(&points,&t,&jw,1.,|_|false).movable()==0);
        assert!(Panel::bind(&points,&t,&vec![0.;jw.len()],1.,|_|true).movable()==0);
    }
    #[test]
    fn sampled_pose_motion_is_less_refresh_rate_dependent_than_previous_filter(){
        fn sample(hz:u32,legacy:bool)->Vec<Vec2>{
            let mut s=Swing::default(); s.advance(0,Vec2::ZERO);
            let mut flow=Vec2::ZERO; let mut prev=Vec2::ZERO; let mut then=0u64; let mut path=vec![];
            for i in 1..=hz*3{
                let ms=((i as f64*1000./hz as f64).round()) as u64;
                let t=ms as f32*0.001;
                let p=if t<=1.6{Vec2::X*(0.06*(t*1.25*std::f32::consts::TAU).sin())}else{Vec2::ZERO};
                if legacy{
                    let dt=(ms-then) as f32*0.001;
                    let v=((prev-p)/dt*1.7).clamp_length_max(1.);
                    let tau=if v.length_squared()<flow.length_squared(){0.15}else{0.07};
                    flow=flow.lerp(v,1.-(-dt/tau).exp()).clamp_length_max(1.);
                }else{flow=s.advance(ms,p);}
                prev=p;then=ms;if i%(hz/30)==0{path.push(flow);}
            }
            path
        }
        let error=|a:&[Vec2],b:&[Vec2]|a.iter().zip(b).map(|(x,y)|x.distance(*y)).fold(0.,f32::max);
        let old=sample(240,true);let new=sample(240,false);
        for hz in [30,60,120]{
            let before=error(&old,&sample(hz,true));let after=error(&new,&sample(hz,false));
            println!("neutral pose trace {hz} vs 240 Hz: old={before:.6}, bounded spring={after:.6}");
            assert!(after<0.008 && after<=before);
            // At 120 Hz the old filter was already within 0.0003; avoid a relative-only bound.
            if hz<=60{assert!(after<before*0.25);}
        }
    }
    #[test]
    fn passive_inertia_releases_rests_and_ignores_pose_teleports(){
        let mut s=Swing::default();assert_eq!(s.advance(0,Vec2::ZERO),Vec2::ZERO);
        let mut v=Vec2::ZERO;
        for i in 1..=12 {v=s.advance(i*16,Vec2::X*(i as f32*0.005));}
        assert!(v.x< -0.2 && v.length()<=1.);
        assert_eq!(v,s.advance(192,Vec2::X*0.06));
        for i in 13..110 {v=s.advance(i*16,Vec2::X*0.06);}
        assert_eq!(v,Vec2::ZERO);
        assert_eq!(s.advance(6100,Vec2::Y*3.),Vec2::ZERO);
    }
}

