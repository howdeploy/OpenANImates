use super::{Action, HandSide, Mat4, Object, Room, Vec3, vec3, interior::{Pose, palm_frame}};
#[path="bathsoap241_math.rs"] mod soap241;
#[path="bathhands258_math.rs"] mod hands258;
#[path="bathaccess248_math.rs"] mod lean248;
pub(super) const TARGET:[(Vec3,Vec3);3]=[
 (Vec3::new(4.881,0.995,6.659),Vec3::new(0.055,0.025,0.039)),
 (Vec3::new(5.238,1.102,6.677),Vec3::new(0.022,0.018,0.036)),
 (Vec3::new(4.240,1.031,6.708),Vec3::new(0.091,0.116,0.027))];
const DUR:[f32;3]=[2.45,hands258::SOAP_END,1.56];
pub(super) const TITLE:[(&str,&str);3]=[("Раковина","Basin"),("Дозатор мыла","Soap dispenser"),("Полотенце","Hand towel")];
pub(super) const LABEL:[(&str,&str);3]=[("Вымыть руки","Wash hands"),("Намылить руки","Lather hands"),("Вытереть руки","Dry hands")];
#[derive(Clone,Copy)]
struct Active { id:usize, time:f32, origin:Vec3 }
#[derive(Default)]
pub(super) struct State { active:Option<Active>, auto_tap251:bool, wet:bool, soapy:bool, lean248:Vec3 }
fn smooth(x:f32)->f32{let t=x.clamp(0.,1.);t*t*(3.-2.*t)}
fn band(t:f32,a:f32,b:f32,c:f32,d:f32)->f32{smooth((t-a)/(b-a))*(1.-smooth((t-c)/(d-c)))}
impl State {
 pub(super) fn occupied204(&self)->bool{self.active.is_some()}
 pub(super) fn is_running204(&self)->bool{self.active.is_some()}
 fn visual(&self)->[f32;4]{
  let Some(a)=self.active else {return [0.;4]};
  let t=a.time;
  match a.id{
   0=>[0.,0.,0.,band(t,0.38,0.58,1.91,2.15)],
   1=>[soap241::pump(t),0.,0.,0.],
   2=>[0.,band(t,0.32,0.53,1.15,1.37)*(0.65+0.35*(t*11.).sin()),0.,0.],
   _=>[0.;4]
  }
 }
}
impl Room{
 pub(super) fn shower_hands251(&mut self){
  if self.water.shower_flow>0.5 && self.quick_shower_outlet203()
     && (self.shower_inside202() || self.water.handset205.holding()){
   self.bath_daily203.wet=true;
  }
 }
 pub(super) fn bath_daily248_camera_offset(&self)->Vec3 { self.bath_daily203.lean248 }
 fn bath_daily248_lean_peak(&self,eye:Vec3)->Vec3{
    let p=self.bath_access192.pose();
    if !self.walkable(eye) {return Vec3::ZERO;}
    let (forward,drop)=lean248::peak(p[0].max(p[1]),eye.y,eye.z);
    vec3(0.,-drop,forward)
 }
 fn daily203_free(&self)->bool{
  !self.bath_liner204.running() && self.flight.is_none() && self.seat.is_none() && self.motion.is_none() &&
  self.carry.is_none() && !self.busy_hand() && !self.hands_full() &&
  (4.18..5.55).contains(&self.eye.x) && (5.55..6.60).contains(&self.eye.z)
 }
 pub(super) fn bath_daily203_can(&self,i:usize)->bool{
  i<3 && self.bath_daily203.active.is_none() && self.daily203_free() &&
  self.eye.distance(TARGET[i].0)<self.settings.reach_m.min(1.24)+0.03 &&
  match i {0=>true,1=>!self.bath_daily203.soapy,2=>self.bath_daily203.wet,_=>false}
 }
 pub(super) fn bath_daily203_do(&mut self,i:usize){
  if !self.bath_daily203_can(i)||self.target()!=Some(Object::BathDaily203(i)){return;}
  if i==0 && !self.bath_access192.tap {
   self.basin_valve251(true);
   self.bath_daily203.auto_tap251=true;
  }
  self.bath_daily203.active=Some(Active{id:i,time:0.,origin:self.eye});
 }
 pub(super) fn bath_daily203_cancel(&mut self)->bool{
  if std::mem::take(&mut self.bath_daily203.auto_tap251){self.basin_valve251(false);}
  self.bath_daily203.active.take().is_some()
 }
 pub(super) fn bath_daily203_tick(&mut self,dt:f32){
  let target_lean=self.bath_daily203.active.filter(|a|self.daily203_free() && self.eye.distance(a.origin)<=0.29)
      .map_or(Vec3::ZERO,|a|self.bath_daily248_lean_peak(self.eye)*
              band(a.time,0.02,0.23,DUR[a.id]-0.43,DUR[a.id]-0.10));
  let old_lean=self.bath_daily203.lean248;
  self.bath_daily203.lean248=old_lean.lerp(target_lean,lean248::follow(dt));
  if let Some(mut a)=self.bath_daily203.active{
   if !self.daily203_free() || self.eye.distance(a.origin)>0.29 ||
      (a.id==0 && !self.bath_access192.tap) {
    self.bath_daily203_cancel();return;
   }
   let old=a.time;a.time+=dt.clamp(0.,0.10);
   // Commit at actual contact, never on focus/approach frame.
   if a.id==1 && old<0.484 && a.time>=0.484 {self.sound("BathSoapPump248",TARGET[1].0);}
   if a.id==1 && old<soap241::ARRIVE && a.time>=soap241::ARRIVE {
    self.bath_daily203.soapy=true;
    self.sound("BathBob",vec3(5.238,soap241::CATCH_Y,6.630));
   }
   if a.id==0 && old<hands258::RINSE_CONTACT && a.time>=hands258::RINSE_CONTACT {self.bath_daily203.wet=true;self.sound("BathHandRinse248",TARGET[0].0);}
   if a.id==0 && old<hands258::SOAP_CLEAR && a.time>=hands258::SOAP_CLEAR {self.bath_daily203.soapy=false;}
   if a.id==2 && old<hands258::CLOTH_DRY && a.time>=hands258::CLOTH_DRY {self.bath_daily203.wet=false;self.warmer_towel_dab222();self.sound("BathClothGrip248",TARGET[2].0);}
   if a.time<DUR[a.id]{self.bath_daily203.active=Some(a);}
   else{
    self.bath_daily203_cancel();
    if a.id==1 {self.notice(if super::russian(){"Смой мыло в раковине"}else{"Rinse at the basin"}.into());}
    if a.id==0 {self.notice(if super::russian(){"Вытри руки полосатым полотенцем у раковины"}else{"Dry your hands on the striped towel by the sink"}.into());}
   }
  }
 }
 pub(super) fn bath_daily203_pose(&self,p:&mut Pose)->bool{
  p.bath_daily203=self.bath_daily203.visual();
  p.bath_soap241=[0.;4];
  let mut a=self.bath_daily203.active;
  #[allow(unused_mut)]
  let (mut soapy,mut wet)=(self.bath_daily203.soapy,self.bath_daily203.wet);
  #[cfg(feature="room-dev")]
  if let Ok(phase)=std::env::var("OPENANI_QA_SOAP241") {
   let tick=match phase.as_str(){"press"=>0.526,"drop"=>0.616,"catch"=>0.763,"release"=>1.16,_=>0.};
   if tick>0. {a=Some(Active{id:1,time:tick,origin:self.eye});p.bath_daily203=[soap241::pump(tick),0.,0.,0.];}
  }
  #[cfg(feature="room-dev")]
  if let Ok(phase)=std::env::var("OPENANI_QA_HANDS258"){
   let sample=match phase.as_str(){
    "lather"=>Some((1,1.31,true,false)),"rinse"=>Some((0,0.91,true,true)),
    "wet"=>Some((0,1.84,false,true)),"dry"=>Some((2,1.08,false,false)),_=>None};
   if let Some((id,time,soap,film))=sample{
    a=Some(Active{id,time,origin:self.eye});soapy=soap;wet=film;
    p.bath_daily203=if id==0{[0.,0.,0.,band(time,0.38,0.58,1.91,2.15)]}else{[0.;4]};
   }
  }
  p.bath_hands258=hands258::coat(a.map(|x|(x.id,x.time)),soapy,wet,soap241::ARRIVE);
  let Some(a)=a else{return false;};
  let t=a.time;
  let u=if a.id==1{
   let extended=band(t,0.84,1.03,1.58,1.89);
   soap241::palms(t).max(extended)
  }else{band(t,0.05,0.38,DUR[a.id]-0.42,DUR[a.id]-0.06)};
  let rub=(t*15.).sin();
  let mut palm: [(Vec3,Vec3,f32);2]=match a.id {
    // Both palms stay above the bowl interior and pass directly beneath its real flow column.
    0=>[(vec3(4.857+0.030*rub,0.986,6.649+0.012*rub),Vec3::Y,0.2),
        (vec3(4.901-0.025*rub,1.015,6.644-0.014*rub),-Vec3::Y,0.2)],
    // Right hand contacts authored moving cap; left receives directly below outlet.
    1=>[(vec3(5.238,soap241::CATCH_Y,6.630),Vec3::Y,0.2),
        (vec3(5.238,1.113-soap241::TRAVEL*p.bath_daily203[0],6.688),-Vec3::Y,2.5)],
    _=>[(vec3(4.208,0.975+0.029*rub,6.661),Vec3::Z,2.7),
        (vec3(4.283,1.005-0.030*rub,6.674),Vec3::Z,2.7)]
  };
  // Preserve the measured pump contact and catch. Only after the catch, slide
  // the opposing palms together for two brief passes over the real counter.
  if a.id==1{
   let join=hands258::rub(t);
   let swipe=(t*20.).sin();
   palm[0].0=palm[0].0.lerp(vec3(5.221-0.020*swipe,1.011,6.608),join);
   palm[1].0=palm[1].0.lerp(vec3(5.232+0.020*swipe,1.036,6.612),join);
  }
  p.contact=[0.;4];p.free_contact=[0.;4];p.brew_hands109=u>0.01;
  for (j,side) in [HandSide::Left,HandSide::Right].into_iter().enumerate(){
   let (at,n,curl)=palm[j];
   let axis=if a.id==2{Vec3::Y}else{-Vec3::Z};
   let rot=palm_frame(n,axis);
   let dest=at-rot*vec3(0.023*side.sign(),-0.025,0.049);
   let idle=self.eye+self.bath_daily248_camera_offset()+self.rotation()*vec3(0.15*side.sign(),-0.25,-0.35);
   let wrist=idle.lerp(dest,u);
   if a.id==1 && j==0 && (soap241::RELEASE..1.11).contains(&t){
    let receiving=wrist+rot*vec3(0.023*side.sign(),-0.025,0.049)+Vec3::Y*0.0021;
    let f=soap241::airborne(t);
    if f<1. {
     let out=vec3(5.238,soap241::departure(),6.630);
     p.bath_soap241=out.lerp(receiving,f*f).extend(0.01+f*0.99).to_array();
    }else{
     let spread=smooth((t-soap241::ARRIVE)/0.42);
     p.bath_soap241=receiving.extend(1.05+0.65*spread).to_array();
    }
   }
   p.reach(Mat4::from_rotation_translation(rot,wrist)*side.mirror(),
           [if j==0{21.}else{23.},u,curl,side.sign()]);
  }
  true
 }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
 use eframe::egui::{self,Event,Key,Modifiers,RawInput};
 let mut r=Room::default();
 let mut log=String::new();
 // Mechanical dry test: no soap before arrival, no off-target activation.
 r.eye=vec3(5.00,1.44,5.87);r.yaw=0.;r.pitch=0.;
 r.bath_daily203_do(1);assert!(r.bath_daily203.active.is_none());
 let ray=(TARGET[1].0-r.eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
 assert!(r.target()==Some(Object::BathDaily203(1)));
 r.bath_daily203_do(1);
 for _ in 0..32{r.bath_daily203_tick(0.02);}
 assert!(!r.bath_daily203.soapy && r.bath_daily203.active.unwrap().time<soap241::ARRIVE);
 for _ in 0..3{r.bath_daily203_tick(0.02);}
 assert!(r.bath_daily203.soapy);
 r.bath_daily203=Default::default();
 for manual in [false,true]{
  for cancel in [false,true]{
   let mut test=Room::default();test.has_resident=false;test.eye=vec3(4.88,1.44,5.86);
   let d=(TARGET[0].0-test.eye).normalize();test.yaw=(-d.x).atan2(-d.z);test.pitch=d.y.asin();
   if manual{test.basin_valve251(true);}
   test.bath_daily203_do(0);
   assert!(test.bath_access192.tap && test.bath_daily203.active.is_some());
   if cancel{assert!(test.bath_daily203_cancel());}
   for _ in 0..160{test.tick(0.02);}
   assert!(test.bath_access192.tap==manual && test.bath_daily203.wet!=cancel);
  }
 }
 log.push_str("PASS automatic and manual tap, cancel and finish\n");
 log.push_str("Soap: off-ray refused; native pump ray; dose commits only after gravity arrival\n");
 for (i,eye) in [(1,vec3(5.00,1.44,5.87)),(0,vec3(4.88,1.44,5.86)),(2,vec3(4.49,1.44,5.91))]{
  if i==0 { r.bath192_act(Object::VanityTap192,Action::On);for _ in 0..70{r.bath192_tick(0.02);} }
  r.eye=eye;
  let d=(TARGET[i].0-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
  assert!(r.bath_daily203_can(i),"unavailable daily {i}");
  assert!(r.target()==Some(Object::BathDaily203(i)),"daily ray {i} missed");
  let ctx=egui::Context::default();
  let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
  let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},
     |ctx|ctx.input(|input|r.compact_interaction_input(input,screen)));
  assert!(r.bath_daily203.active.is_some_and(|a|a.id==i),"E didn't activate daily {i}");
  let mut peak=0.0_f32;
  for _ in 0..180 {r.bath_daily203_tick(0.02);for v in r.bath_daily203.visual(){peak=peak.max(v);}}
  assert!(peak>0.65 && r.bath_daily203.active.is_none());
  assert!(match i {0=>r.bath_daily203.wet && !r.bath_daily203.soapy,1=>r.bath_daily203.soapy,2=>!r.bath_daily203.wet,_=>false});
  log.push_str(&format!("Native ray + E + full phase {i}, peak {peak}\n"));
 }
 std::fs::write(out.join("bathdaily203-native.txt"),log).expect("bath daily native proof");
}


#[cfg(feature="room-dev")]
pub(super) fn ergonomics229(out:&std::path::Path) {
    let mut r=Room::default();r.has_resident=false;
    let mut report=String::new();
    let mut room_front=[0.0_f32;3];
    for mode in ["closed","drawers"]{
        r.bath_access192=Default::default();
        r.bath_access192.visual(mode);r.bath_access192.visual("tap");
        r.bath_daily203.wet=true;
        for id in 0..3 {
            let target=TARGET[id].0;
            let mut sample_count=0;
            let mut best:Option<(f32,Vec3,f32)>=None;
            for ix in 0..=27 {
                for iz in 0..=21 {
                    let eye=vec3(4.21+0.045*ix as f32,1.58,5.62+0.045*iz as f32);
                    r.eye=vec3(5.39,1.58,5.52);
                    if !r.walkable(eye){continue;}
                    r.eye=eye;
                    let d=(target-eye).normalize();
                    r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
                    if r.target()!=Some(Object::BathDaily203(id)) || !r.bath_daily203_can(id){continue;}
                    sample_count+=1;
                    let dir=vec3(d.x,0.,d.z).normalize_or_zero();
                    let side=dir.cross(Vec3::Y);
                    let visual=r.bath_daily248_lean_peak(eye);
                    let anchor=eye+visual-Vec3::Y*0.235+dir*0.054;
                    let left=anchor-side*0.171;let right=anchor+side*0.171;
                    let reach=left.distance(target).min(right.distance(target));
                    // Conservative shoulder-to-contact envelope, independent of hand model.
                    let vertical=target.y.min(anchor.y)-0.04;
                    if best.is_none_or(|(old,_,_)| reach<old){best=Some((reach,eye,vertical));}
                }
            }
            let (reach,eye,vertical)=best.expect("there must be a clear player pose");
            assert!(sample_count>0 && vertical>0.89);
            if mode=="closed"{room_front[id]=reach;}else{
                assert!(reach-room_front[id]<0.078,"drawer access gap remains id={id}: {reach} vs {}",room_front[id]);
                r.eye=eye;
                assert!(r.walkable(eye));
                let baseline=r.eye;
                let d=(target-eye).normalize();
                r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
                r.bath_daily203.active=None;r.bath_daily203.soapy=false;r.bath_daily203.wet=true;
                r.bath_daily203_do(id);
                assert!(r.bath_daily203.active.is_some());
                let mut peak=0.0_f32;
                for _ in 0..55 {
                    r.bath_daily203_tick(0.02);
                    peak=peak.max(r.bath_daily248_camera_offset().z);
                    assert_eq!(r.eye,baseline,"supported lean must not move feet");
                    assert!(r.eye.y+r.bath_daily248_camera_offset().y>1.43);
                }
                assert!(peak>0.15 && peak<0.211);
                assert!(r.bath_daily203_cancel());
                for _ in 0..45 {r.bath_daily203_tick(0.02);}
                assert!(r.bath_daily248_camera_offset().length()<0.001);
                report.push_str(&format!("supported lean action={id} max={peak:.3} m; stance unchanged; cancel returned to rest\n"));
            }
            report.push_str(&format!("{mode} action={id} poses={sample_count} eye={eye:?} shoulder_to_target={reach:.3} m lowest_contact_envelope={vertical:.3} m\n"));
        }
    }
    std::fs::write(out.join("bath-ergonomics229.txt"),report).unwrap();
}

