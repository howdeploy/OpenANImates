//! Bath-only volume targets, separate from water, valve, light and ventilation state.
#[derive(Clone,Copy)]
pub(super) struct AudioLevels {
    pub(super) water:f32, pub(super) vent:f32, pub(super) cue:f32,
}
pub(super) fn step(current:f32,target:bool,frames:usize,rate:u32)->f32{
    let x=current.clamp(0.,1.);
    let t=if target{1.}else{0.};
    let dx=(frames as f32/rate.max(1) as f32)/0.22;
    (x+(t-x).clamp(-dx,dx)).clamp(0.,1.)
}
pub(super) fn levels(x:f32)->AudioLevels {
    let x=x.clamp(0.,1.);let s=x*x*(3.-2.*x);
    AudioLevels{water:1.-0.56*s,vent:1.-0.67*s,cue:1.-0.32*s}
}
pub(super) fn heat_memory(remember:bool,heat:Option<i64>)->Option<i64>{
    if remember {heat.filter(|h|(0..=2).contains(h))} else {None}
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn matching_time_for_hardware_rates_and_clickless_return(){
  for rate in [44_100,48_000,96_000] {
   let frames=rate as usize/100;
   let mut phase=0.;let mut l=levels(phase);
   for _ in 0..25{
    phase=step(phase,true,frames,rate);let next=levels(phase);
    assert!(next.water<=l.water && (next.water-l.water).abs()<0.042);
    l=next;
   }
   assert!((l.water-0.44).abs()<0.001);
   assert!((l.vent-0.33).abs()<0.001);
   assert!((l.cue-0.68).abs()<0.001);
   for _ in 0..25{phase=step(phase,false,frames,rate);}
   let end=levels(phase);assert_eq!((end.water,end.vent,end.cue),(1.,1.,1.));
  }
 }
 #[test] fn thermostat_only_three_exact_selections_and_opt_out(){
  for h in 0..3 {assert_eq!(heat_memory(true,Some(h)),Some(h));}
  assert_eq!(heat_memory(true,None),None);
  for h in [i64::MIN,-1,3,100,i64::MAX]{assert_eq!(heat_memory(true,Some(h)),None);}
  assert_eq!(heat_memory(false,Some(2)),None);
 }
}

