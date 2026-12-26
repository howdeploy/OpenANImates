//! Pure time-of-flight for the real hand shower center, no allocations.
pub const WATER:f32=1.; pub const ENAMEL:f32=2.; pub const GLASS:f32=3.; pub const WALL:f32=4.;
#[derive(Default,Clone,Copy,Debug)]
pub struct Hit{pub p:[f32;3],pub kind:f32,pub t:f32}
fn width(y:f32)->[f32;2]{
 let s=|a:f32,b:f32|((y-a)/b).clamp(0.,1.);
 let x=0.199+0.030*s(0.118,0.006)+0.034*s(0.124,0.017)+0.017*s(0.141,0.030)+0.022*s(0.171,0.054)+0.025*s(0.225,0.155)+0.026*s(0.380,0.160);
 let z=0.619+0.036*s(0.118,0.006)+0.035*s(0.124,0.017)+0.047*s(0.141,0.030)+0.043*s(0.171,0.054)+0.050*s(0.225,0.155)+0.048*s(0.380,0.160);
 [x,z]
}
fn inside(p:[f32;3],y:f32)->bool{
 let w=width(y);
 // For 3.125 superellipse, 3.0 is a conservative cheap broad bound;
 // evaluate the tighter exponent only near the real ceramic profile.
 let (u,v)=((p[0]-6.052).abs()/w[0],(p[2]-5.808).abs()/w[1]);
 if u>=1. || v>=1. {return false;}
 if u*u*u+v*v*v<=1. {return true;}
 u.powf(3.125)+v.powf(3.125)<=1.
}
fn point(start:[f32;3],d:[f32;3],v:f32,t:f32)->[f32;3]{
 [start[0]+d[0]*v*t,start[1]+d[1]*v*t-4.905*t*t,start[2]+d[2]*v*t]
}
pub fn first(start:[f32;3],d:[f32;3],pressure:f32,level:f32,screen:bool)->Hit{
 let strength=((pressure-0.44)/0.56).clamp(0.,1.);
 let v=1.44+0.64*strength;
 let surface=0.120+0.31*level.clamp(0.,1.);
 let classify=|p:[f32;3]|{
  if p[0]>=6.527 || p[2]<=4.649 || p[2]>=6.943 {return WALL;}
  if level>0.008 && p[1]<=surface && inside(p,surface){return WATER;}
  if p[1]<=0.602 && (5.594..6.508).contains(&p[0]) && (4.802..6.788).contains(&p[2])
     && (p[1]<=0.118 || !inside(p,p[1].max(0.118))){return ENAMEL;}
  if p[1]<=0.003{return WALL;}
  0.
 };
 // The real fixed inside glass face; no virtual blocker beyond its bounds.
 let glass=if screen && start[0]>5.678 && d[0]< -0.001{
   let t=(5.678-start[0])/(v*d[0]);
   let p=point(start,d,v,t);
   if t>0. && (0.608..=2.088).contains(&p[1]) && (5.045..=5.735).contains(&p[2]){Some(Hit{p,kind:GLASS,t})}else{None}
 }else{None};
 let mut lo=0.;
 for k in 1..=94{
  let hi=k as f32*0.009;
  let p=point(start,d,v,hi);let k=classify(p);
  if k>0. {
   let mut a=lo;let mut b=hi;
   for _ in 0..8 {let t=(a+b)*0.5;if classify(point(start,d,v,t))>0.{b=t;}else{a=t;}}
   if let Some(g)=glass {if g.t<b{return g;}}
   let p=point(start,d,v,b);return Hit{p,kind:classify(p),t:b};
  }
  if let Some(g)=glass {if g.t<=hi{return g;}}
  lo=hi;
 }
 Hit::default()
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn glass_beats_surface_only_when_inside_real_edges(){
  let p=[6.26,1.63,5.48];let d=[-0.98,-0.13,0.05];
  let g=first(p,d,1.,0.7,true);assert_eq!(g.kind,GLASS,"{g:?}");
  assert!((g.p[0]-5.678).abs()<1.0e-6);
  let n=first(p,d,1.,0.7,false);assert_ne!(n.kind,GLASS,"{n:?}");assert!(n.t>g.t);
  assert_ne!(first([p[0],p[1],5.81],d,1.,0.7,true).kind,GLASS);
 }
 #[test]fn water_enamel_and_wall_are_distinct_and_local(){
  let p=[6.10,1.58,5.48];let d=[-0.34,-0.94,0.10];
  let w=first(p,d,0.72,0.82,false);let e=first(p,d,0.72,0.,false);
  assert_eq!(w.kind,WATER,"{w:?}");assert_eq!(e.kind,ENAMEL,"{e:?}");
  assert!(w.t<e.t && e.p[1]<0.25 && w.p[1]>0.36);
  assert_eq!(first([6.37,1.64,5.55],[0.95,-0.31,0.0],1.,0.9,true).kind,WALL);
 }
}
