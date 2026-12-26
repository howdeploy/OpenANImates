//! Measured pump/droplet timing independent from shaders, callbacks and Animator.
pub const TRAVEL:f32=0.0085;
pub const RELEASE:f32=0.542;
pub const FLIGHT:f32=0.127;
pub const ARRIVE:f32=RELEASE+FLIGHT;
pub const TOTAL:f32=1.40;
pub const NOZZLE_Y:f32=1.0878;
pub const CATCH_Y:f32=0.997;
pub fn smooth(t:f32)->f32{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
pub fn pump(t:f32)->f32 {
    smooth((t-0.375)/0.16)*(1.-smooth((t-0.635)/0.28))
}
pub fn palms(t:f32)->f32 {
    smooth((t-0.075)/0.30)*(1.-smooth((t-1.02)/0.33))
}
pub fn departure()->f32{NOZZLE_Y-TRAVEL*pump(RELEASE)-0.0043}
pub fn airborne(t:f32)->f32{((t-RELEASE)/FLIGHT).clamp(0.,1.)}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn measured_stroke_and_supply_release(){
  assert!(pump(0.)==0. && pump(1.4)==0. && pump(RELEASE)>0.99);
  assert!((TRAVEL*pump(RELEASE)-0.0085).abs()<0.00015);
  assert!((departure()-CATCH_Y-0.0021-0.5*9.81*FLIGHT*FLIGHT).abs()<0.009);
 }
 #[test] fn catch_during_full_stable_grip_and_return(){
  assert!(palms(RELEASE)==1. && palms(ARRIVE)==1. && palms(TOTAL)==0.);
  assert!(airborne(RELEASE)==0. && airborne(ARRIVE)>0.9999);
  for i in 1..100{let t=RELEASE+FLIGHT*i as f32/100.;
    assert!(airborne(t)>airborne(t-FLIGHT/100.));}
 }
}
