//! Slide a small service panel inside the sidewall, never into the aisle.
use super::{Action,Object,Room,Vec3,vec3};
pub(super) const PIN:Vec3=vec3(5.344,0.70,6.681);
pub(super) const HALF:Vec3=vec3(0.034,0.045,0.020);
#[derive(Default)]
pub(super) struct Service {pub open:bool,slide:f32}
impl Service {
 pub fn value(&self)->f32{self.slide*self.slide*(3.-2.*self.slide)}
 pub fn visual(&mut self){self.open=true;self.slide=1.;}
 pub fn tick(&mut self,dt:f32){
  let to=if self.open{1.}else{0.};let step=2.8*dt.clamp(0.,0.1);
  self.slide+=(to-self.slide).clamp(-step,step);
 }
}
pub(super) fn debug_action254()->bool{
 #[cfg(feature="room-dev")]
 { return std::env::var_os("OPENANI_QA_SERVICE_CHECK229").is_some(); }
 #[cfg(not(feature="room-dev"))]
 false
}
impl Room{
 pub(super) fn service_choices229(&self)->Vec<Action>{
  if !debug_action254() || self.flight.is_some() || self.seat.is_some() || self.motion.is_some() || self.busy_hand()
    || self.held_item().is_some() || self.hands_full() || self.eye.x<5.36 || self.eye.z<5.99
    || self.eye.distance(PIN)>=self.settings.reach_m.min(1.25){return vec![];}
  if self.bath_service229.open {vec![Action::Close]}else{vec![Action::Open]}
 }
 pub(super) fn service_act229(&mut self,a:Action){
  if self.service_choices229().contains(&a) && self.target()==Some(Object::BathService229){
   self.bath_service229.open=a==Action::Open;
   self.sound(if a==Action::Open{"DrawerOpen"}else{"DrawerClose"},PIN);
  }
 }
}
#[cfg(feature="room-dev")]
pub(super) fn verify(out:&std::path::Path){
 let mut r=Room::default();r.eye=vec3(5.49,1.39,6.18);
 let v=(PIN-r.eye).normalize();r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
 assert!(r.target()==Some(Object::BathService229),"actual vanity-side hatch ray");
 for (a,end) in [(Action::Open,1.),(Action::Close,0.)]{
  assert!(r.service_choices229().contains(&a));
  r.act(Object::BathService229,super::actions::Step::plain(a),r.settings.gesture);
  for _ in 0..80 {r.bath_service229.tick(0.016);}
  assert_eq!(r.bath_service229.value(),end);
 }
 std::fs::write(out.join("bathservice229-native.txt"),"PASS real recessed vanity hatch target, open/close, both endpoints").unwrap();
}
