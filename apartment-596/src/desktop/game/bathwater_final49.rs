//! Visually/audibly fade the previous outlet before the next starts.
#[derive(Default)]
pub(super) struct Outlet49(Option<[f32;3]>);
impl Outlet49{
 pub(super) fn values(&self,wanted:[f32;3])->[f32;3]{ self.0.unwrap_or(wanted) }
 pub(super) fn step(&mut self,want:[f32;3],dt:f32){
  let dt=dt.clamp(0.,0.1);
  let [mut outlet,mut pressure,mut flow]=self.values(want);
  if outlet!=want[0]{
   flow=(flow-7.4*dt).max(0.);
   if flow==0.{outlet=want[0];}
  }else{
   flow+=(want[2]-flow).clamp(-6.1*dt,5.9*dt);
   pressure+=(want[1]-pressure).clamp(-2.15*dt,2.15*dt);
  }
  self.0=Some([outlet,pressure,flow]);
 }
}
fn smooth(x:f32)->f32 {let x=x.clamp(0.,1.);x*x*(3.-2.*x)}
pub(super) fn drain(level:f32,open:f32,feed:f32)->f32{
 if open<=0. || !open.is_finite() || feed>0.08{return 0.;}
 smooth((level-0.004)/0.029)*(1.-smooth((level-0.078)/0.184))
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn no_visible_jump_or_old_flow_after_switch(){
  let mut s=Outlet49::default();s.step([0.,0.72_f32,1.],0.01);
  for new in [1.,2.,0.]{
   let mut last=s.values([new,1.,1.]);
   for _ in 0..60{
    s.step([new,1.,1.],0.01);let n=s.values([0.;3]);
    if n[0]!=last[0]{ assert_eq!(n[2],0.); }
    assert!((n[2]-last[2]).abs()<=0.075);
    last=n;
   }
   assert_eq!(last,[new,1.,1.]);
  }
 }
 #[test] fn vortex_is_only_the_last_part_of_a_real_drain(){
  assert!(drain(0.09,1.,0.)>0.95);
  for (h,d,inlet) in [(0.,1.,0.),(0.33,1.,0.),(0.12,0.,0.),(0.12,1.,0.24)]{
   assert_eq!(drain(h,d,inlet),0.);
  }
 }
}

