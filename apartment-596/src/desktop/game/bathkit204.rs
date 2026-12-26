use super::{Action,HandSide, Mat4,Object,Quat,Room,Vec3,vec3,interior::{Pose,palm_frame}};
pub(super) const TITLE:[(&str,&str);7]=[("Крышка баночки","Cotton jar lid"),("Ватный диск","Cotton pad"),("Розовая щётка","Pink toothbrush"),("Бирюзовая щётка","Teal toothbrush"),("Стакан для полоскания","Rinse cup"),("Зубная паста","Toothpaste"),("Запас ватных дисков","Cotton pad reserve")];
const LID:Vec3=Vec3::new(4.524,0.958,6.543);
const PARK:Vec3=Vec3::new(4.473,0.940,6.543);
const PAD:Vec3=Vec3::new(4.524,0.920,6.543);
const B:[Vec3;2]=[Vec3::new(4.491,1.041,6.673),Vec3::new(4.555,1.041,6.673)];
const CUP:Vec3=Vec3::new(5.231,0.9292,6.527);
const LEN:[f32;7]=[0.95,1.22,0.79,0.79,4.48,1.47,1.54];
pub(super) const RESERVE_BASE:Vec3=vec3(5.196,0.4862,6.560);
const TUBE:Vec3=vec3(4.678,0.902,6.473);
const TEETH:[Vec3;2]=[vec3(4.477,1.128,6.6582),vec3(4.570,1.128,6.6582)];
const DOSE:f32=0.91;
const RIM:Vec3=vec3(4.881,0.924,6.451);
#[derive(Clone,Copy)]
struct Run {id:usize,t:f32,start:Vec3,reverse:bool,rewinding:bool,work:u8,auto:bool}
#[derive(Default)]
pub(super) struct State {run:Option<Run>,lid:bool,pad_used:bool,held:Option<usize>,hold_origin:Vec3,dosed:[bool;2], brushed:[bool;2], rinsed:[bool;2], dirty:bool,reserve_spent:u8}
fn duration(r:Run)->f32{match r.work{1|2=>2.52,3=>1.67,_ if r.id==4=>5.54,_=>LEN[r.id]}}
fn smooth(t:f32)->f32{let x=t.clamp(0.,1.);x*x*(3.-2.*x)}
fn place(p:Vec3,q:Vec3,r:Quat)->Mat4{Mat4::from_rotation_translation(r,q-r*p)}
fn travel(t:f32)->(Vec3,Quat){
 const PATH:[(f32,Vec3,f32);10]=[
 (0.,CUP,0.),(0.61,Vec3::new(5.231,1.113,6.527),0.),
 (1.12,Vec3::new(4.881,1.113,6.535),0.),
 (1.52,Vec3::new(4.881,1.017,6.550),0.),
 (1.86,Vec3::new(4.881,1.017,6.657),0.),
 (2.51,Vec3::new(4.881,1.017,6.657),0.),
 (3.02,Vec3::new(4.881,1.042,6.610),1.42),
 (3.34,Vec3::new(4.881,1.108,6.535),0.),
 (3.87,Vec3::new(5.231,1.108,6.527),0.),
 (4.45,CUP,0.)];
 for pair in PATH.windows(2){
  let (a,p,ra)=pair[0];let (b,q,rb)=pair[1];
  if t<=b{let u=smooth((t-a)/(b-a));return (p.lerp(q,u),Quat::from_rotation_x(ra+(rb-ra)*u));}
 }
 (CUP,Quat::IDENTITY)
}
impl Room{
 pub(super) fn cotton_wipe254(&self)->bool{self.bath_kit204.held==Some(1) && self.bath_kit204.dirty}
 pub(super) fn bath_kit204_busy(&self)->bool{self.bath_kit204.run.is_some()||self.bath_kit204.held.is_some()}
 pub(super) fn bath_kit204_label(&self,i:usize)->(&'static str,&'static str){
  match i{
   0 if self.bath_kit204.lid=>("Закрыть баночку","Close cotton jar"),
   0=>("Открыть баночку","Open cotton jar"),1 if self.bath_kit204.held==Some(1) && self.bath_kit204.dirty=>("Стереть брызги пасты","Wipe toothpaste spots"),
   1 if self.bath_kit204.held==Some(1)=>("Вернуть чистый диск","Return clean pad"),
   1=>("Взять ватный диск","Take one cotton pad"),
   2|3 if self.bath_kit204.held==Some(i) && self.bath_kit204.dosed[i-2]=>("Почистить зубы","Brush teeth"),
   2|3 if self.bath_kit204.held==Some(i) && self.bath_kit204.brushed[i-2]=>("Промыть щётку","Rinse toothbrush"),
   2|3 if self.bath_kit204.held==Some(i)=>("Вернуть щётку","Return toothbrush"),
   2|3=>("Взять щётку","Take toothbrush"),5=>("Нанести пасту","Apply toothpaste"),6=>("Пополнить диски","Refill cotton pads"),_ if self.bath_access192.tap=>("Прополоскать рот","Rinse mouth"),_=>("Набрать воду и прополоскать рот","Fill cup and rinse mouth")
  }
 }
 pub(super) fn bath_kit204_anchor(&self,i:usize)->(Vec3,Vec3){
  match i {
   6=>(self.bath_kit_reserve226(),vec3(0.036,0.013,0.036)),
   0 if self.bath_kit204.lid=>(PARK,vec3(0.015,0.040,0.034)),
   0=>(LID,vec3(0.042,0.015,0.042)),
   1 if self.bath_kit204.held==Some(1) && self.bath_kit204.dirty=>(RIM,vec3(0.053,0.019,0.024)),
   1=>(PAD+Vec3::Y*0.039,vec3(0.023,0.012,0.023)),
   2|3 if self.bath_kit204.held==Some(i)=>(vec3(4.524,1.008,6.680),vec3(0.040,0.030,0.040)),
   2|3=>(B[i-2]+vec3(0.,0.072,-0.006),vec3(0.029,0.060,0.023)),
   5=>(TUBE-Vec3::X*0.046,vec3(0.064,0.026,0.032)),
   _=>(CUP+vec3(0.,0.011,0.),vec3(0.039,0.031,0.032))
  }
 }
 pub(super) fn bath_kit_reserve226(&self)->Vec3{
  let open=self.bath_access192.drawer_position197(0);
  RESERVE_BASE+vec3(0.,if self.bath_kit204.reserve_spent==0{0.0044}else{0.},-0.260*smooth(open))
 }
 pub(super) fn kit_hint251(&self,i:usize)->Option<&'static str>{
  if !matches!(i,1|5) || self.bath_kit204.run.is_some() || self.bath_kit204.held.is_some()
     || self.flight.is_some() || self.seat.is_some() || self.motion.is_some() || self.busy_hand()
     || self.hands_full() || self.bath_daily203.occupied204() || !self.around_bath()
     || self.eye.distance(self.bath_kit204_anchor(i).0)>=self.settings.reach_m.min(1.24) {return None;}
  match i{
   1 if self.bath_kit204.lid && self.bath_kit204.pad_used=>Some(match (super::russian(), self.bath_kit204.reserve_spent<2){
    (true,true)=>"Запас в нижнем ящике",(false,true)=>"Reserve in the lower drawer",
    (true,false)=>"Запас дисков закончился",(false,false)=>"No cotton pads left"}),
   5=>Some(if super::russian(){"Возьми розовую или бирюзовую щётку из стакана"}else{"Take the pink or teal brush from the holder"}),
   _=>None
  }
 }
 pub(super) fn bath_kit204_can(&self,i:usize)->bool{
  if i>=7 || self.bath_kit204.run.is_some() || self.bath_daily203.occupied204() || self.flight.is_some() ||
     self.seat.is_some() || self.motion.is_some() || self.carry.is_some() ||
     self.busy_hand() || !(4.17..5.55).contains(&self.eye.x) ||
     !(5.55..6.61).contains(&self.eye.z) ||
     self.eye.distance(self.bath_kit204_anchor(i).0)>=self.settings.reach_m.min(1.24)+0.03{return false;}
  if let Some(j)=self.bath_kit204.held{return i==j || i==5 && matches!(j,2|3) && !(self.bath_kit204.dosed[j-2] || self.bath_kit204.brushed[j-2] || self.bath_kit204.rinsed[j-2]);}
  if self.hands_full(){return false;}
  match i {1=>self.bath_kit204.lid && !self.bath_kit204.pad_used,
   4=>true,5=>false,
   6=>self.bath_kit204.pad_used && self.bath_kit204.lid && self.bath_kit204.reserve_spent<2 &&
       self.bath_access192.drawer_position197(0)>0.97,_=>true}
 }
 pub(super) fn bath_kit204_act(&mut self,i:usize,action:Action){
  if action!=Action::Inspect||!self.bath_kit204_can(i)||self.target()!=Some(Object::BathKit204(i)){return;}
  let held=self.bath_kit204.held==Some(i);
  let work=if held && matches!(i,2|3) && self.bath_kit204.dosed[i-2]{1}
      else if held && matches!(i,2|3) && self.bath_kit204.brushed[i-2]{2}
      else if held && i==1 && self.bath_kit204.dirty{3}else{0};
  let rev=if i==0{self.bath_kit204.lid}else{held && work==0};
  let auto=(i==4 || work==2)&&!self.bath_access192.tap;
  if auto{self.basin_valve251(true);}
  self.bath_kit204.run=Some(Run{id:i,t:0.,start:self.eye,reverse:rev,rewinding:false,work,auto})
 }
 pub(super) fn bath_kit_cancel205(&mut self)->bool{
  if let Some(r)=self.bath_kit204.run.as_mut(){r.rewinding=true;return true;}
  if let Some(i)=self.bath_kit204.held{
   self.bath_kit204.run=Some(Run{id:i,t:0.,start:self.eye,reverse:true,rewinding:false,work:0,auto:false});
   return true;
  }
  false
 }
 pub(super) fn bath_kit204_tick(&mut self,dt:f32){
  if self.bath_kit204.held.is_some() && (self.eye.distance(self.bath_kit204.hold_origin)>0.42 || self.flight.is_some()){
   if let Some(i @ 2..=3)=self.bath_kit204.held{self.bath_kit204.dosed[i-2]=false;self.bath_kit204.brushed[i-2]=false;self.bath_kit204.rinsed[i-2]=false;}
   self.bath_kit204.held=None;
  }
  let Some(mut r)=self.bath_kit204.run else{return;};
  if self.eye.distance(r.start)>0.33 || self.flight.is_some() || self.seat.is_some() || self.motion.is_some() ||
     ((r.id==4 || r.work==2) && !r.rewinding && (0.85..2.50).contains(&r.t) && !self.bath_access192.tap) ||
     (r.id==6 && self.bath_access192.drawer_position197(0)<0.93){if r.auto{self.basin_valve251(false);} self.bath_kit204.run=None;return;}
  if r.rewinding{
   r.t=(r.t-dt.clamp(0.,0.1)*1.7).max(0.);
   if r.auto{self.basin_valve251(false);r.auto=false;}
   self.bath_kit204.run=(r.t>0.).then_some(r);return;
  }
  r.t+=dt.clamp(0.,0.1);
  let len=duration(r);
  if r.t<len{self.bath_kit204.run=Some(r);return;}
  if r.auto{self.basin_valve251(false);}
  self.bath_kit204.run=None;
  match r.id{
   0=>self.bath_kit204.lid=!r.reverse,
   1=>{
    if r.work==3{
      self.bath_kit204.dirty=false;self.bath_kit204.pad_used=true;self.bath_kit204.held=None;
      self.notice(if super::russian(){"Брызги вытерты, диск использован"}else{"Spots wiped, pad used"}.into());
    }else{
      self.bath_kit204.held=(!r.reverse).then_some(1);self.bath_kit204.hold_origin=self.eye;
    }
   },
   5=>if let Some(i @ 2..=3)=self.bath_kit204.held {
    self.bath_kit204.dosed[i-2]=true;
    self.notice(if super::russian(){"Теперь почисти зубы"}else{"Brush your teeth next"}.into());
   },
   6=>{self.bath_kit204.reserve_spent+=1;self.bath_kit204.pad_used=false;},
   2|3 if r.work==1=>{
    self.bath_kit204.dosed[r.id-2]=false;
    self.bath_kit204.brushed[r.id-2]=true;
    self.bath_kit204.dirty=true;
    self.notice(if super::russian(){"Теперь промой щётку"}else{"Rinse the brush next"}.into());
   },
   2|3 if r.work==2=>{
    self.bath_kit204.brushed[r.id-2]=false;
    self.bath_kit204.rinsed[r.id-2]=true;
    self.notice(if super::russian(){"Щётка чистая, верни её в своё гнездо"}else{"Return the clean brush to its slot"}.into());
   },
   2|3=>{
    self.bath_kit204.dosed[r.id-2]=false;
    self.bath_kit204.brushed[r.id-2]=false;
    self.bath_kit204.rinsed[r.id-2]=false;
    self.bath_kit204.held=(!r.reverse).then_some(r.id);self.bath_kit204.hold_origin=self.eye;
    if !r.reverse && !self.bath_kit204.dosed[r.id-2]{
     self.notice(if super::russian(){"Теперь возьми пасту у раковины"}else{"Use toothpaste by the basin"}.into());
    }
   },
   _=>{}
  }
 }
 pub(super) fn bath_kit204_pose(&self,p:&mut Pose)->bool{
  let rig=&self.bath_kit204;
  p.bath_kit204=[Mat4::IDENTITY;7];
  p.bath_kit204[6].w_axis.w=rig.reserve_spent as f32;
  p.bath_kit_state204=[if rig.pad_used{1.}else{0.},0.,u8::from(rig.dosed[0]) as f32,u8::from(rig.dosed[1]) as f32];
  let parked=Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
  if rig.lid{p.bath_kit204[0]=place(LID,PARK,parked);}
  let reach=self.eye+self.rotation()*vec3(0.164,-0.251,-0.347);
  let gr=Quat::from_rotation_y(self.yaw)*Quat::from_rotation_x(-0.75);
  let mut grip=None;
  let mut left=None;
  if let Some(i)=rig.held{p.bath_kit204[i]=place(if i==1{PAD}else{B[i-2]},reach,gr);grip=Some((reach,gr,1.));}
  if let Some(r)=rig.run{
   let t=r.t;
   let gain=smooth((t/0.23).min((duration(r)-t)/0.14));
   match r.id{
    0=>{
     let f=smooth((t-0.19)/0.60);let u=if r.reverse{1.-f}else{f};
     let rot=Quat::IDENTITY.slerp(parked,u);
     let q=LID.lerp(PARK,u)+Vec3::Y*(0.067*(std::f32::consts::PI*u).sin());
     p.bath_kit204[0]=place(LID,q,rot);
     grip=Some((q+Vec3::Y*0.023,rot,gain))
    }
    1 if r.work==3=>{
     let f=smooth((t-0.11)/0.33);
     let wipe=smooth((t-0.44)/0.82);
     let stow=smooth((t-1.29)/0.35);
     let target=RIM+vec3(0.082*(wipe-0.5),0.007,0.006*(wipe*12.56).sin());
     let q=reach.lerp(target,f).lerp(self.eye+self.rotation()*vec3(0.20,-0.45,-0.30),stow);
     let rot=gr.slerp(Quat::IDENTITY,f*(1.-stow));
     p.bath_kit204[1]=place(PAD,q,rot);grip=Some((q,rot,1.-stow));
    }
    1=>{
     let progress=smooth((t-0.23)/0.73);let f=if r.reverse{1.-progress}else{progress};
     let q=PAD.lerp(reach,f)+Vec3::Y*(0.074*(std::f32::consts::PI*f).sin());
     p.bath_kit204[1]=place(PAD,q,Quat::IDENTITY.slerp(gr,f));grip=Some((q+Vec3::Y*0.011,gr,gain));
    }
    2|3 if matches!(r.work,1|2)=>{
     let frame=self.rotation();
     let f=smooth((t-0.08)/0.47)*(1.-smooth((t-1.97)/0.55));
     let sweep=(t*23.).sin()*0.014;
     let target=if r.work==2{vec3(4.881+sweep*0.38,1.007,6.659)}
                else{self.eye+frame*vec3(sweep,-0.181,-0.205)};
     let head=TEETH[r.id-2]-B[r.id-2];
     let rot=if r.work==2{Quat::from_rotation_x(1.30)}else{frame*Quat::from_rotation_z(1.27)};
     let rot=gr.slerp(rot,f);
     let q=reach.lerp(target-rot*head,f);
     p.bath_kit204[r.id]=place(B[r.id-2],q,rot);grip=Some((q,rot,1.));
    }
    2|3=>{
     let f=smooth((t-0.12)/0.61);let u=if r.reverse{1.-f}else{f};
     let q=B[r.id-2].lerp(reach,u)+Vec3::Y*(0.146*(std::f32::consts::PI*u).sin());
     let rot=Quat::IDENTITY.slerp(gr,u);
     p.bath_kit204[r.id]=place(B[r.id-2],q,rot);grip=Some((q,rot,gain.max(if r.reverse{1.-f}else{f})));
    }
    6=>{
     let from=RESERVE_BASE+Vec3::Y*if rig.reserve_spent==0{0.0044}else{0.};
     let start=self.bath_kit_reserve226();
     let end=PAD+Vec3::Y*0.0001;
     let a=smooth((t-0.13)/0.32);
     let f=smooth((t-0.43)/0.69);
     let drop=smooth((t-1.13)/0.34);
     let q=(start+Vec3::Y*(0.72*a)).lerp(end+Vec3::Y*0.24,f)-Vec3::Y*(0.24*drop);
     p.bath_kit204[6]=place(from,q,Quat::IDENTITY);
     p.bath_kit204[6].w_axis.w=rig.reserve_spent as f32+0.5;
     grip=Some((q+Vec3::Y*0.011,Quat::IDENTITY,gain));
    }
    5=>if let Some(i)=rig.held {
     let head=p.bath_kit204[i].transform_point3(TEETH[i-2]);
     let f=smooth((t-0.16)/0.50)*(1.-smooth((t-0.95)/0.47));
     let axis=p.bath_kit204[i].transform_vector3(-Vec3::Z).normalize_or_zero();
     let q=TUBE.lerp(head+axis*0.009,f)+Vec3::Y*(0.063*(std::f32::consts::PI*f).sin());
     let rot=Quat::IDENTITY.slerp(Quat::from_rotation_z(0.61),f);
     p.bath_kit204[5]=place(TUBE,q,rot);
     left=Some((q-rot*Vec3::X*0.046,rot,gain));
    }
    _=>{
     let route=if t<2.51{t}else if t<3.56{2.51}else{t-1.05};
     let (mut q,mut rot)=travel(route);
     let sip=smooth((t-2.54)/0.37)*(1.-smooth((t-3.18)/0.37));
     q=q.lerp(self.eye+self.rotation()*vec3(0.041,-0.209,-0.197),sip);
     rot=rot.slerp(self.rotation()*Quat::from_rotation_x(-0.34),sip);
     p.bath_kit204[4]=place(CUP,q,rot);
     p.bath_kit_state204[1]=smooth((t-1.72)/0.18)*(1.-smooth((t-2.50)/0.14));
     grip=Some((q+rot*vec3(0.045,0.,0.),rot,gain));
    }
   }
  }
  if rig.run.is_some_and(|r|r.id==5 && r.t>=DOSE){
   if let Some(i @ 2..=3)=rig.held{p.bath_kit_state204[i]=1.;}
  }
  p.bath_kit204[5].w_axis.w=if rig.dirty{
    2.-rig.run.filter(|r|r.work==3).map_or(0.,|r|smooth((r.t-0.56)/0.63))
  }else{1.};
  let Some((at,rot,gain))=grip else{return false;};
  let side=HandSide::Right;
  let rot=palm_frame(rot*Vec3::Y,-Vec3::Z);
  let dst=at-rot*vec3(0.023,-0.025,0.049);
  p.contact=[0.;4];p.free_contact=[0.;4];p.brew_hands109=gain>0.005;
  p.reach(Mat4::from_rotation_translation(rot,reach.lerp(dst,gain))*side.mirror(),[21.,gain,4.7,side.sign()]);
  if let Some((at,frame,amount))=left {
   let side=HandSide::Left;
   let rot=palm_frame(frame*Vec3::Y,frame*Vec3::X);
   let dst=at-rot*vec3(0.023*side.sign(),-0.025,0.049);
   let idle=self.eye+self.rotation()*vec3(-0.16,-0.25,-0.35);
   p.reach(Mat4::from_rotation_translation(rot,idle.lerp(dst,amount))*side.mirror(),[23.,amount,4.7,side.sign()]);
  }
  true
 }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
 use eframe::egui::{self,Event,Key,Modifiers,RawInput};
 let mut r=Room::default();
 let mut log=String::new();
 for (i,eye) in [(0,vec3(4.61,1.39,5.94)),(1,vec3(4.61,1.39,5.94)),(1,vec3(4.61,1.39,5.94)),(0,vec3(4.56,1.39,5.94)),
                 (2,vec3(4.62,1.42,5.92)),(2,vec3(4.62,1.42,5.92)),(3,vec3(4.61,1.42,5.92)),(3,vec3(4.61,1.42,5.92)),(4,vec3(5.02,1.43,5.86))]{
  if i==4 {r.bath192_act(Object::VanityTap192,Action::On);for _ in 0..60 {r.bath192_tick(0.02);}}
  r.eye=eye;
  let d=(r.bath_kit204_anchor(i).0-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
  assert!(r.bath_kit204_can(i),"unavailable kit {i}");
  assert!(r.target()==Some(Object::BathKit204(i)),"kit ray {i} missed");
  let ctx=egui::Context::default();let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
  let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},
     |ctx|ctx.input(|input|r.compact_interaction_input(input,screen)));
  assert!(r.bath_kit204.run.is_some_and(|x|x.id==i),"E didn't activate kit {i}");
  for _ in 0..300 {r.bath_kit204_tick(0.02);}
  assert!(r.bath_kit204.run.is_none());
  log.push_str(&format!("Native ray, E, phase {i}; lid open = {}, pad removed = {}, brush = {:?}\n",r.bath_kit204.lid,r.bath_kit204.pad_used,r.bath_kit204.held));
 }
 assert!(!r.bath_kit204.lid && !r.bath_kit204.pad_used && r.bath_kit204.held.is_none());
 // Allow either brush; rinsing the cup never makes the next step mandatory.
 r.eye=vec3(4.62,1.42,5.92);assert!(!r.bath_kit204_can(5));
 for i in [2,3]{
  for j in [i,5,i,i,i]{
   let ray=(r.bath_kit204_anchor(j).0-r.eye).normalize();
   r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
   assert!(r.target()==Some(Object::BathKit204(j)) && r.bath_kit204_can(j),"routine ray {j}");
   r.bath_kit204_act(j,Action::Inspect);
   assert!(r.bath_kit204.run.is_some_and(|x|x.id==j));
   for _ in 0..150{r.bath_kit204_tick(0.02);}
  }
  assert!(!r.bath_kit204.dosed[i-2] && !r.bath_kit204.brushed[i-2] && !r.bath_kit204.rinsed[i-2] && r.bath_kit204.held.is_none() && r.bath_kit204.dirty);
 }
 log.push_str("Routine: existing cup then each brush/tube/dab; no solo tube action or repeated paste; original poses return\n");
 // Cup uses existing tap and returns ownership on rewind.
 r.basin_valve251(false);r.eye=vec3(5.02,1.43,5.86);
 let d=(r.bath_kit204_anchor(4).0-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
 assert!(r.target()==Some(Object::BathKit204(4)), "quick cup ray");
 r.bath_kit204_act(4,Action::Inspect);assert!(r.bath_access192.tap);
 assert!(r.bath_kit_cancel205());r.bath_kit204_tick(0.02);assert!(!r.bath_access192.tap);
 // Native ray: pickup alone is not use; only completing the targeted wipe consumes.
 r.bath_kit204.lid=true;r.eye=vec3(4.61,1.39,5.94);
 let d=(r.bath_kit204_anchor(1).0-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
 assert!(r.target()==Some(Object::BathKit204(1)));r.bath_kit204_act(1,Action::Inspect);
 for _ in 0..85{r.bath_kit204_tick(0.02);}
 assert!(r.bath_kit204.held==Some(1) && !r.bath_kit204.pad_used && r.bath_kit204.dirty);
 let d=(r.bath_kit204_anchor(1).0-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
 assert!(r.target()==Some(Object::BathKit204(1)), "ceramic rim wipe ray");
 r.bath_kit204_act(1,Action::Inspect);for _ in 0..100{r.bath_kit204_tick(0.02);}
 assert!(r.bath_kit204.held.is_none() && r.bath_kit204.pad_used && !r.bath_kit204.dirty);
 log.push_str("Real cup cancel restores valve; real rim ray consumes one pad only on wipe\n");
 // A real lower-drawer restock does not replenish a closed jar and is finite.
 r.eye=vec3(5.14,1.40,5.94);
 assert!(!r.bath_kit204_can(6));
 r.bath_access192.drawer_write197(0,1.,true);r.bath_kit204.lid=true;
 for j in 0..2 {
  r.bath_kit204.pad_used=true;
  let d=(r.bath_kit204_anchor(6).0-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
  assert!(r.bath_kit204_can(6) && r.target()==Some(Object::BathKit204(6)),"reserve ray");
  r.bath_kit204_act(6,Action::Inspect);
  for _ in 0..125 {r.bath_kit204_tick(0.02);}
  assert!(r.bath_kit204.reserve_spent==j+1 && !r.bath_kit204.pad_used);
 }
 r.bath_kit204.pad_used=true;assert!(!r.bath_kit204_can(6));
 log.push_str("Two real lower-drawer cotton pads consumed, same jar replenished, no third from empty stock\n");
 let (q,_) = travel(2.2);assert!((q.x-4.881).abs()<0.00001 && (q.z-6.659).abs()<0.004 && (1.04..1.062).contains(&(q.y+0.033)));
 std::fs::write(out.join("bathkit204-native.txt"),log).expect("bath kit proof");
}

