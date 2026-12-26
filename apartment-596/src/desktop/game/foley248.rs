//! Short dry Foley synthesized offline on the worker, never in the device callback.
/// Original procedural transients; no recordings/assets or license dependency.
pub(super) const RATE:u32=32_000;
#[repr(u8)]
#[derive(Clone,Copy,PartialEq,Eq,Hash)]
pub(super) enum Cue248 { WoodStep=1, TileStep, RugStep, TileTurn, SoftLand, TileLand,
    WheelOpen, WheelChoose, DoorOpen, DoorClose, Switch, Valve, Grip, Dock, Wash, Soap, Cloth, Splash, DrawerOpen, DrawerClose }
use Cue248::*;
pub(super) fn choose(name:&str,bath:bool)->Option<Cue248>{Some(match name{
 "Footstep"|"Jump"=>if bath{TileStep}else{WoodStep},"BathTileStep"|"BathTileJump"=>TileStep,
 "RugStep"|"RugLand"=>RugStep,"Shuffle"|"BathTileTurn"=>TileTurn,
 "BathTileLand"=>TileLand,"Land"=>if bath{TileLand}else{SoftLand},
 "WheelOpen"=>WheelOpen,"WheelChoose"=>WheelChoose,"BathDoorOpen"=>DoorOpen,"BathDoorClose"=>DoorClose,
 "BathLightOn"|"BathLightOff"|"BathSwitch248"=>Switch,"BathValve248"=>Valve,
 "Grip"|"BathHandsetGrip248"|"SoftTouch"|"BathRimSit"|"BathRimRise"|"BathSeatSit"|"BathSeatRise"=>Grip,
 "BathHandsetDock248"=>Dock,"BathHandRinse248"|"BathWashStart"=>Wash,
 "BathSoapPump248"=>Soap,"BathClothGrip248"|"ClothGrip"|"ClothPull"|"ClothRelease"=>Cloth,
 "BathBob"|"BathEnter"|"BathExit"|"BathLift"|"BathPlop"|"BathSplash"|"BathDucks"=>Splash,
 "DrawerOpen"=>DrawerOpen,"DrawerClose"=>DrawerClose,_=>return None,
})}
pub(super) fn legacy(name:&str)->&'static str{match name{
 "BathDoorOpen"=>"ClosetOpen","BathDoorClose"=>"ClosetClose",
 "BathLightOn"|"BathLightOff"|"BathSwitch248"=>"LightRemoteSwitchOn",
 "BathRimSit"|"BathRimRise"|"BathSeatSit"|"BathSeatRise"|"BathSoapPump248"=>"SoftTouch",
 "BathWashStart"|"BathEmbrace"|"BathHandRinse248"=>"HumanTouch",
 "BathHandsetGrip248"|"BathHandsetDock248"=>"Grip","BathClothGrip248"=>"ClothGrip",
 "BathEnter"|"BathExit"|"BathPlop"|"BathLift"|"BathDucks"|"BathBob"=>"BathSplash",
 _=>"",
}}
struct Noise{seed:u32,lo:f32,hi:f32}
impl Noise{
 fn tick(&mut self)->(f32,f32) {
  self.seed=self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
  let n=((self.seed>>8) as f32)/8_388_608.-1.;
  self.lo+=(n-self.lo)*0.067;self.hi+=(n-self.hi)*0.405;
  (self.lo,self.hi-self.lo)
 }
}
fn hit(t:f32,start:f32,decay:f32,attack:f32)->f32{
 let u=t-start;if u<0.{0.}else{(u/attack).min(1.)*(-u/decay).exp()}
}
fn bump(t:f32,start:f32,len:f32)->f32{
 let u=((t-start)/len).clamp(0.,1.);
 (std::f32::consts::PI*u).sin().powi(2)
}
pub(super) fn synth(k:Cue248,variant:u8)->Vec<f32>{
 let (duration,peak):(f32,f32)=match k{
  TileStep=>(0.183,0.162),WoodStep=>(0.205,0.141),RugStep=>(0.142,0.110),TileTurn=>(0.157,0.077),
  SoftLand=>(0.248,0.155),TileLand=>(0.240,0.187),WheelOpen=>(0.124,0.106),WheelChoose=>(0.094,0.111),
  DoorOpen=>(0.433,0.139),DoorClose=>(0.295,0.168),Switch=>(0.078,0.090),Valve=>(0.127,0.087),
  Grip=>(0.128,0.076),Dock=>(0.104,0.098),Wash=>(0.312,0.084),Soap=>(0.104,0.078),
  Cloth=>(0.251,0.071),Splash=>(0.184,0.078),DrawerOpen=>(0.275,0.096),DrawerClose=>(0.244,0.110),
 };
 let size=(duration*RATE as f32) as usize;
 let mut out=Vec::with_capacity(size+2);
 let lane=variant%4;
 let mut noise=Noise{seed:0x6eb4997d_u32.wrapping_add((k as u32)*7819+u32::from(lane)*27191),lo:0.,hi:0.};
 let wobble=[0.937_f32,1.014,1.059,0.983][lane as usize];
 let delay=[0.0_f32,0.006,-0.004,0.003][lane as usize];
 for i in 0..size {
  let t=i as f32/RATE as f32;let (lo,br)=noise.tick();
  let p=|f:f32| (std::f32::consts::TAU*f*wobble*t).sin();
  let h=|s,d|hit(t,s,d,0.0027);
  let sw=|s,d|bump(t,s,d);
  let raw=match k{
   TileStep|TileLand|SoftLand|WoodStep|RugStep=>{
    let tile=matches!(k,TileStep|TileLand);
    let soft=matches!(k,RugStep|SoftLand);
    let power=if matches!(k,SoftLand|TileLand){1.23}else{1.};
    let foot=h(0.,if soft{0.030}else{0.021});
    let toe=h(0.035+delay,if soft{0.027}else{0.019});
    let low=if tile{p(113.)*0.43+p(193.)*0.13}else{p(91.)*0.48+p(149.)*0.09};
    let heel=foot*(low+lo*0.58+br*if tile{0.94}else if soft{0.20}else{0.52});
    let scuff=sw(0.019,0.081+delay)*(0.22*lo+if tile{0.41}else{0.19}*br);
    power*heel+toe*(0.23*p(142.)+0.32*lo+0.31*br)+scuff
   }
   TileTurn=>sw(0.,0.100+delay)*(0.35*lo+0.71*br)+h(0.036,0.025)*0.25*p(142.),
   WheelOpen=>h(0.,0.013)*(0.54*br+0.23*p(1141.))+h(0.019,0.020)*(0.41*br+0.10*p(677.)),
   WheelChoose=>h(0.,0.012)*(0.67*br+0.49*p(826.))+h(0.015,0.014)*0.13*p(532.),
   DoorOpen|DoorClose=>{
    let a=if k==DoorOpen{0.027}else{0.123};
    let scrape=sw(if k==DoorOpen{0.045}else{0.004},if k==DoorOpen{0.261}else{0.114});
    let latch=h(a,0.016)*(0.67*br+0.11*p(987.))+h(a+0.014+delay,0.024)*(0.29*lo+0.26*p(163.));
    let timber=h(a,0.041)*0.56*p(if k==DoorOpen{109.}else{71.})+scrape*(0.29*lo+0.30*br);
    latch+timber
   }
   Switch=>h(0.,0.012)*(0.55*p(893.)+0.74*br)+h(0.015,0.008)*0.55*br,
   Valve=>h(0.,0.023)*(0.32*p(453.)+0.3*lo+0.52*br)+sw(0.008,0.070)*0.4*br,
   Dock=>h(0.,0.023)*(0.54*p(411.)+0.21*lo+0.49*br)+h(0.027,0.012)*0.27*p(665.),
   Grip=>h(0.,0.028)*(0.32*p(135.)+0.71*lo+0.24*br)+sw(0.01,0.082)*0.3*br,
   Wash=>sw(0.,0.198)*(0.54*br+0.32*lo)*(0.63+0.37*p(8.))+h(0.100,0.027)*0.46*br,
   Soap=>h(0.,0.018)*(0.46*p(512.)+0.48*br)+h(0.024,0.021)*(0.20*p(297.)+0.25*lo),
   Cloth=>sw(0.,0.184)*(0.48*br+0.68*lo)+h(0.053,0.047)*p(111.)*0.15,
   Splash=>h(0.,0.031)*(0.47*br+0.52*lo+0.13*p(248.))+h(0.036,0.032)*0.24*br,
   DrawerOpen|DrawerClose=>{
    let a=if k==DrawerOpen{0.008}else{0.121};
    sw(0.017,0.174)*(0.46*br+0.30*lo)+h(a,0.027)*(0.31*p(112.)+0.52*br)
   }
  };
  out.push(raw);
 }
 let dc=out.iter().sum::<f32>()/size as f32;
 let mut abs=0.0001_f32;
 for (i,x) in out.iter_mut().enumerate(){
  let taper=(i as f32/112.).min(1.)*((size-1-i) as f32/384.).min(1.);
  *x=(*x-dc)*taper;abs=abs.max(x.abs());
 }
 for x in &mut out{*x*=peak/abs;}
 out.extend([0.,0.]);out
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn native_cues_resolve_and_keep_existing_bank_alias(){
   assert!(choose("Footstep",true)==Some(TileStep));assert!(choose("Footstep",false)==Some(WoodStep));
   assert_eq!(legacy("BathDoorOpen"),"ClosetOpen");assert_eq!(legacy("BathSoapPump248"),"SoftTouch");
   for n in ["BathFill","BathDrain","BathToiletFlush192","BathBasinTail49","CityNight"]{assert!(choose(n,true).is_none());}
 }
 #[test] fn short_bounded_impulses_four_distinct_variants(){
  let mut peaks=vec![];
  for k in [TileStep, WoodStep, RugStep, WheelOpen, WheelChoose, DoorOpen, DoorClose, Switch, Valve, Dock, Grip, Wash, Soap, Cloth,Splash,TileTurn,SoftLand,TileLand,DrawerOpen,DrawerClose]{
   let a=synth(k,0);let b=synth(k,1);
   assert!(a.len()>2000 && a.len()<15_000 && a[0]==0. && a[a.len()-1]==0.);
   assert!(a.iter().zip(&b).any(|(x,y)|(x-y).abs()>0.02));
   let peak=a.iter().fold(0.0_f32,|z,&x|z.max(x.abs()));peaks.push(peak);
   let rms=(a.iter().map(|x|x*x).sum::<f32>()/a.len() as f32).sqrt();
   assert!(peak<0.20 && peak>0.065 && rms>0.002 && rms<0.075,"peak {peak}, rms {rms}");
  }
  assert!(peaks.iter().all(|p|p.is_finite()));
 }
}

#[cfg(feature="room-dev")]
mod trace248 {
    use std::sync::{Once,atomic::{AtomicBool,AtomicU32,Ordering::Relaxed}};
    static ACTIVE:AtomicBool=AtomicBool::new(false);
    static ONCE:Once=Once::new();
    static QUEUE:[AtomicU32;21]=[const {AtomicU32::new(0)};21];
    static RECV:[AtomicU32;21]=[const {AtomicU32::new(0)};21];
    static PEAK:[AtomicU32;21]=[const {AtomicU32::new(0)};21];
    pub(crate) fn enabled()->bool{ACTIVE.load(Relaxed)}
    pub(crate) fn queued(k:usize){if enabled(){QUEUE[k].fetch_add(1,Relaxed);}}
    pub(crate) fn received(k:usize){RECV[k].fetch_add(1,Relaxed);}
    pub(crate) fn mixed(k:usize,pk:f32){PEAK[k].fetch_max(pk.to_bits(),Relaxed);}
    pub(crate) fn start(){
      let Some(path)=std::env::var_os("OPENANI_QA_FOLEY248") else{return;};
      ONCE.call_once(|| {
       let Ok(mut f)=std::fs::File::create(path) else{return;};
       use std::io::Write;
       if writeln!(f,"ms\tkind\tqueued\treceived\tpeak_post_spatial_gain").is_err(){return;}
       ACTIVE.store(true,Relaxed);
       std::thread::spawn(move||{
        let now=std::time::Instant::now();let mut previous=[(0_u32,0_u32,0_u32);21];
        loop {
         std::thread::sleep(std::time::Duration::from_millis(170));
         for k in 1..=20 {
          let row=(QUEUE[k].load(Relaxed),RECV[k].load(Relaxed),PEAK[k].load(Relaxed));
          if previous[k]!=row {
           if writeln!(f,"{}\t{}\t{}\t{}\t{:.7}",now.elapsed().as_millis(),k,row.0,row.1,f32::from_bits(row.2)).is_err(){return;}
           previous[k]=row;
          }
         }
        }
       });
      });
    }
}
#[cfg(feature="room-dev")]
pub(super) use trace248::{enabled,queued,received,mixed,start as trace_start};

