//! Private, passive, real walking benchmark. No synthetic GL scene or OS input.
use super::*;
use std::{sync::{Mutex,OnceLock,atomic::{AtomicUsize,Ordering}},time::Instant};
static LEG:AtomicUsize=AtomicUsize::new(usize::MAX);
pub(super) fn leg()->usize{LEG.load(Ordering::Relaxed)}
fn target_leg()->Result<Option<usize>,()>{
    match std::env::var("OPENANI_PERF_DYNAMIC418_LEG"){
        Err(std::env::VarError::NotPresent)=>Ok(None),
        Ok(v)=>match v.as_str(){"all"=>Ok(None),"0"=>Ok(Some(0)),"1"=>Ok(Some(1)),"2"=>Ok(Some(2)),_=>Err(())},
        Err(_)=>Err(())
    }
}
pub(super) fn enabled()->bool{
    static ON:OnceLock<bool>=OnceLock::new();*ON.get_or_init(||cfg!(target_os="windows")
        && std::env::var("OPENANI_PERF_DYNAMIC418").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_NORMAL_WC391").as_deref()==Ok("on")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::args_os().any(|a|a=="--game-room"))
}
// A render callback, not a UI tick, is the only source of this witness.
#[derive(Clone,Copy)] struct Paint {eye:Vec3,actor:bool,viewport:[i32;2]}
static PAINT:Mutex<Option<Paint>>=Mutex::new(None);
pub(super) fn painted(eye:Vec3,actor:bool,viewport:[i32;2]){if enabled(){*PAINT.lock().unwrap()=Some(Paint{eye,actor,viewport});}}
struct S{boot:Instant,stage:usize,issued:bool,resize:bool,leg:usize,ends:[Vec3;2],target:usize,heading:f32,phase:Option<Instant>,settle:u32,
    paint:u32,actors:u32,last_eye:Option<Vec3>,path:f32,walk:f32,run:f32,turns:u32,min_yaw:f32,max_yaw:f32,done:bool,last_paint:Instant,progress:Instant}
fn fail(s:&mut S,ctx:&egui::Context,why:&str){eprintln!("DYNAMIC418 FAIL stage={} leg={} reason={why}",s.stage,s.leg);s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
const NAMES:[&str;3]=["kitchen_fridge","living_behind_sofa","corridor_bed_entry"];
const TARGETS:[[f32;3];3]=[[-3.50,1.32,5.18],[3.53,1.28,7.82],[1.75,1.55,2.65]];
const ACTORS:[[f32;3];3]=[[-2.635,0.,6.48],[2.36,0.,7.63],[2.42,0.,5.14]];
const CANDIDATES:[[[f32;4];3];3]=[
    [[-1.87,4.14,-1.80,5.60],[-1.45,4.45,-1.45,5.60],[-1.80,5.60,-1.80,6.55]],
    [[-0.32,5.58,-0.32,6.72],[-0.35,8.85,-0.35,7.70],[-0.32,5.58,-1.38,5.58]],
    [[0.15,3.92,1.30,3.92],[1.30,3.92,2.40,3.92],[3.02,4.93,3.02,3.90]],
];
fn view(room:&Room,aspect:f32)->(Vec3,Mat4){let fov=room.phone.fov(room.settings.fov_degrees.to_radians(),aspect,room.bed_phone147());room.chess.camera(room.eye+room.bath_daily248_camera_offset(),room.drag109_camera(room.rotation()),fov,aspect)}
fn setup_action(room:&mut Room,stage:usize,scripted484:bool)->bool{
    let obj=if stage<2{Object::Door(stage)}else{Object::Fridge(1)};
    let eyes=match stage{0=>[vec3(0.15,1.58,3.92),vec3(0.30,1.58,3.75),vec3(0.10,1.58,4.07)],1=>[vec3(3.15,1.58,5.36),vec3(3.16,1.58,5.58),vec3(3.28,1.58,5.28)],_=>[vec3(-1.87,1.58,4.14),vec3(-1.77,1.58,4.14),vec3(-2.18,1.58,3.65)]};
    let range=room.settings.reach_m;
    if let Some((eye,ray))=eyes.into_iter().find_map(|eye|{let aim=if stage<2{room.home.handle(stage,eye)}else{room.kitchen.grip(1)};let ray=(aim-eye).try_normalize()?;(room.walkable(eye) && room.aim_along(eye,ray,false,range).0==Some(obj)).then_some((eye,ray))}){
        room.eye=eye;room.yaw=(-ray.x).atan2(-ray.z);room.pitch=ray.y.asin();
        if room.available(obj).contains(&Action::Open){room.act(obj,actions::Step::plain(Action::Open),room.settings.gesture);if scripted484{eprintln!("MAIN484 SCRIPT action stage={stage} actual_aim=true eye={eye:?}");}else{eprintln!("DYNAMIC418 action stage={stage} actual_aim=true eye={eye:?}");}return true;}
    }false
}
pub(super) fn probe(ctx:&egui::Context,aspect:f32,room:&mut Room,dt:f32)->Option<(Vec3,Mat4)>{
    static STATE:OnceLock<Mutex<S>>=OnceLock::new();let now=Instant::now();let target=target_leg();let mut s=STATE.get_or_init(||Mutex::new(S{boot:now,stage:0,issued:false,resize:false,leg:target.as_ref().ok().copied().flatten().unwrap_or(0),ends:[Vec3::ZERO;2],target:1,heading:0.,phase:None,settle:0,paint:0,actors:0,last_eye:None,path:0.,walk:0.,run:0.,turns:0,min_yaw:0.,max_yaw:0.,done:false,last_paint:now,progress:now})).lock().unwrap();
    if s.done{return None;}
    let Ok(target)=target else{fail(&mut s,ctx,"invalid private target leg");return None;};
    if s.boot.elapsed().as_secs()>240{fail(&mut s,ctx,"global watchdog");return None;}
    if room.flight.is_some() || !room.has_resident || room.seat.is_some() || room.carry.is_some(){
        eprintln!("DYNAMIC418 guard flight={} resident={} seat={} carry={}",room.flight.is_some(),room.has_resident,room.seat.is_some(),room.carry.is_some());
        fail(&mut s,ctx,"private ordinary actor state");return None;
    }
    if s.stage>=3 && s.settle!=0 && ctx.input(|i|i.viewport().minimized==Some(true)){fail(&mut s,ctx,"native gameplay viewport minimized");return None;}
    let expected=std::env::var("OPENANI_PERF_DYNAMIC418_SIZE").ok().and_then(|v|{let (a,b)=v.split_once('x')?;Some([a.parse::<i32>().ok()?,b.parse::<i32>().ok()?])}).unwrap_or([1920,1080]);
    if !s.resize{let ppp=ctx.pixels_per_point();ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(expected[0] as f32/ppp,expected[1] as f32/ppp)));s.resize=true;}
    let paint=PAINT.lock().unwrap().take();
    if paint.is_some(){s.last_paint=now;}
    if s.stage<3 && s.progress.elapsed().as_secs()>15{fail(&mut s,ctx,"door/fridge setup progress watchdog");return None;}
    if s.stage>=3 && s.settle!=0 && s.last_paint.elapsed().as_secs()>5{
        eprintln!("DYNAMIC418 callback_starved leg={} settled={} measured_frames={} phase_ms={:?} minimized={:?}",s.leg,s.settle,s.paint,s.phase.map(|t|t.elapsed().as_millis()),ctx.input(|i|i.viewport().minimized));
        fail(&mut s,ctx,"native painted callback starvation");return None;
    }
    if s.stage>=3 && s.phase.is_none() && s.settle!=0 && s.progress.elapsed().as_secs()>10{fail(&mut s,ctx,"native exact viewport settle watchdog");return None;}
    if s.stage<3{
        let opened=if s.stage<2{room.home.open[s.stage] && room.home.slide[s.stage]>0.95}else{room.kitchen.doors[1]>0.95};
        if opened && room.motion.is_none(){eprintln!("DYNAMIC418 settled stage={} actual_open=true action_issued={}",s.stage,s.issued);s.stage+=1;s.issued=false;s.progress=now;}
        else if !s.issued{if !setup_action(room,s.stage,false){fail(&mut s,ctx,"actual open action unavailable");return None;}s.issued=true;}
        ctx.request_repaint();return Some(view(room,aspect));
    }
    if s.leg>=3{s.done=true;eprintln!("DYNAMIC418 DONE legs=3 ordinary_walk_run_yaw=true");ctx.send_viewport_cmd(egui::ViewportCommand::Close);return None;}
    if !room.home.open[0] || room.home.slide[0]<0.95 || room.kitchen.doors[1]<0.95{fail(&mut s,ctx,"door/fridge lost settled state");return None;}
    if s.settle==0 && s.phase.is_none(){
        let leg=s.leg;room.resident.stop_walking();room.resident.position=Vec3::from_array(ACTORS[leg]);room.resident.bed=0.;room.resident.sit=0.;
        // All relocations are unmeasured setup, every measured step collision checked.
        let ends=CANDIDATES[leg].iter().find_map(|q|{let a=vec3(q[0],1.58+entry_level::eye_offset(q[0],q[1]),q[1]);let b=vec3(q[2],1.58+entry_level::eye_offset(q[2],q[3]),q[3]);room.eye=a;
            ((0..=40).all(|i|room.walkable(a.lerp(b,i as f32/40.))) && a.distance(b)>0.65).then_some([a,b])});
        let Some(ends)=ends else{fail(&mut s,ctx,"no collision-clear measured aisle");return None;};
        s.ends=ends;room.eye=ends[0];s.target=1;let dir=(Vec3::from_array(TARGETS[leg])-room.eye).normalize();s.heading=(-dir.x).atan2(-dir.z);room.yaw=s.heading;room.pitch=dir.y.asin();s.settle=1;s.progress=now;s.last_paint=now;LEG.store(leg,Ordering::Relaxed);
        eprintln!("DYNAMIC418 setup leg={leg} name={} endpoints={:?} center_yaw={} actor={:?} hour={} expected_px={expected:?}",NAMES[leg],ends,s.heading,room.resident.position,room.visual_hour());
    }
    if let Some(p)=paint{
        if p.viewport!=expected{if s.phase.is_some(){fail(&mut s,ctx,"actual physical viewport changed");return None;}}
        else if s.phase.is_none(){s.settle+=1;}
        else{s.paint+=1;s.actors+=u32::from(p.actor);if let Some(prev)=s.last_eye{s.path+=p.eye.distance(prev);}s.last_eye=Some(p.eye);}
    }
    if s.phase.is_none() && s.settle>=21{
        room.renderer.benchmark_start();s.phase=Some(now);s.min_yaw=0.;s.max_yaw=0.;s.paint=0;s.actors=0;s.path=0.;s.walk=0.;s.run=0.;s.turns=0;s.last_eye=None;
        eprintln!("DYNAMIC418 start leg={} actual_px={expected:?} ordinary=true v_noclip=false fov={} walk_mps={} run_mps={} hora={}",s.leg,room.settings.fov_degrees,room.settings.walk_mps,room.settings.sprint_mps,room.visual_hour());
    }
    if let Some(start)=s.phase{
        let status=room.renderer.benchmark_status();
        if matches!(status,render::BenchmarkStatus::Idle){fail(&mut s,ctx,"native benchmark unexpectedly reset");return None;}
        if !matches!(status,render::BenchmarkStatus::Done(_)) && start.elapsed().as_secs()>24{
            eprintln!("DYNAMIC418 benchmark_stall leg={} paint={} actor={} phase_ms={} viewport_minimized={:?}",s.leg,s.paint,s.actors,start.elapsed().as_millis(),ctx.input(|i|i.viewport().minimized));
            fail(&mut s,ctx,"native benchmark did not finish within leg budget");return None;
        }
        if matches!(status,render::BenchmarkStatus::Done(_)){
            let yaw_span=s.max_yaw-s.min_yaw;if s.paint<100 || s.actors==0 || s.path<2. || s.walk<0.5 || s.run<0.5 || s.turns<2 || yaw_span<1.6{fail(&mut s,ctx,"insufficient actual painted motion/yaw/actor coverage");return None;}
            eprintln!("DYNAMIC418 leg_done leg={} name={} paint={} actor={} path_m={:.3} walk_m={:.3} run_m={:.3} reversals={} yaw_span_rad={:.3} actual_px={expected:?}",s.leg,NAMES[s.leg],s.paint,s.actors,s.path,s.walk,s.run,s.turns,yaw_span);
            if target==Some(s.leg){
                s.done=true;eprintln!("DYNAMIC418 DONE single_leg={} ordinary_walk_run_yaw=true",s.leg);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);return None;
            }
            s.leg+=1;s.phase=None;s.settle=0;s.progress=now;s.last_paint=now;ctx.request_repaint();return Some(view(room,aspect));
        }
        let elapsed=start.elapsed().as_secs_f32();let offset=1.05*(elapsed*std::f32::consts::TAU/4.).sin();room.yaw=s.heading+offset;s.min_yaw=s.min_yaw.min(offset);s.max_yaw=s.max_yaw.max(offset);
        // Actual walk speed then sprint speed, collision resolution identical to input path.
        let sprint=(elapsed%8.)>=4.;let speed=if sprint{room.settings.sprint_mps}else{room.settings.walk_mps};let to=s.ends[s.target];let delta=vec3(to.x-room.eye.x,0.,to.z-room.eye.z);
        if delta.length()<0.025{s.target=1-s.target;s.turns+=1;}else{let step=delta.normalize()*(speed*dt.clamp(0.,0.05)).min(delta.length());let old=room.eye;for d in [Vec3::X*step.x,Vec3::Z*step.z]{room.eye=walk_axis376(room.eye,d,|p|room.walkable(p));}let dist=room.eye.distance(old);if sprint{s.run+=dist;}else{s.walk+=dist;}}
        room.eye.y+=(1.58+entry_level::eye_offset(room.eye.x,room.eye.z)-room.eye.y)*(dt*10.).min(1.);
    }
    ctx.request_repaint();Some(view(room,aspect))
}

// MAIN484: explicit ordinary private proof route only. Not a passive benchmark,
// no synthetic render mode, no OS input. Setup relocation is logged and never
// proof-eligible. Every sampled point is reached by the normal collision path.
#[derive(Clone,Copy)] struct ScriptReady484 {leg:usize,eye:Vec3}
static SCRIPT_READY484:Mutex<Option<ScriptReady484>>=Mutex::new(None);
pub(super) fn pack494_proof_leg()->Option<usize>{SCRIPT_READY484.lock().unwrap().map(|x|x.leg)}
pub(super) fn scripted484_ready(leg:usize,eye:Vec3)->bool{
    SCRIPT_READY484.lock().unwrap().is_some_and(|p|p.leg==leg&&p.eye.distance_squared(eye)<1e-8)
}
struct Script484 {
    boot:Instant,progress:Instant,stage:usize,issued:bool,leg:usize,
    ends:Option<[Vec3;2]>,last_count:usize,segment_path:f32,done:bool,
}
fn scripted484_fail(s:&mut Script484,ctx:&egui::Context,reason:&str){
    *SCRIPT_READY484.lock().unwrap()=None;
    s.done=true;eprintln!("MAIN484 SCRIPT FAIL stage={} leg={} reason={reason}",s.stage,s.leg);
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
pub(super) fn scripted484_probe(ctx:&egui::Context,aspect:f32,room:&mut Room,dt:f32)->Option<(Vec3,Mat4)>{
    if !render::scripted484_enabled()||!room.renderer.static_warm382_done(){return None;}
    static STATE:OnceLock<Mutex<Script484>>=OnceLock::new();
    let now=Instant::now();
    let mut s=STATE.get_or_init(||{
        eprintln!("MAIN484 SCRIPT start foreground_owned={} native_route=true setup_relocations_unmeasured=true",render::scripted484_foreground());
        Mutex::new(Script484{boot:now,progress:now,stage:0,issued:false,leg:0,ends:None,last_count:0,segment_path:0.,done:false})
    }).lock().unwrap();
    // Do not reuse movement witness on a different frame/state.
    *SCRIPT_READY484.lock().unwrap()=None;
    if s.done{return None;}
    if !render::scripted484_foreground()||ctx.input(|i|i.viewport().minimized==Some(true)){
        scripted484_fail(&mut s,ctx,"foreground or viewport lost");return None;
    }
    if s.boot.elapsed().as_secs()>240||s.progress.elapsed().as_secs()>40||render::scripted484_failed(){
        scripted484_fail(&mut s,ctx,"progress or native proof failure");return None;
    }
    if room.flight.is_some()||!room.has_resident||room.seat.is_some()||room.carry.is_some(){
        scripted484_fail(&mut s,ctx,"ordinary actor state changed");return None;
    }
    if s.stage<3{
        let opened=if s.stage<2{room.home.open[s.stage]&&room.home.slide[s.stage]>=0.95}else{room.kitchen.doors[0]==0.&&room.kitchen.doors[1]>=0.95};
        if opened&&room.motion.is_none(){
            eprintln!("MAIN484 SCRIPT settled stage={} actual_open=true action_issued={}",s.stage,s.issued);
            s.stage+=1;s.issued=false;s.progress=now;
        }else if !s.issued{
            if !setup_action(room,s.stage,true){
                scripted484_fail(&mut s,ctx,"actual aimed open unavailable");return None;
            }
            s.issued=true;s.progress=now;
        }
        ctx.request_repaint();return Some(view(room,aspect));
    }
    if !room.home.open[0]||!room.home.open[1]||room.home.slide[0]<0.95||room.home.slide[1]<0.95||room.kitchen.doors[0]!=0.||room.kitchen.doors[1]<0.95{
        scripted484_fail(&mut s,ctx,"settled doors/fridge lost");return None;
    }
    if s.leg>=3{
        let counts=std::array::from_fn::<_,3,_>(render::scripted484_count);
        if counts!=[6,6,6]{scripted484_fail(&mut s,ctx,"proof counts incomplete");return None;}
        if render::pack494_mode()==1&&!super::super::surface_gl::pack494_proof_done(){scripted484_fail(&mut s,ctx,"pack494 proof incomplete");return None;}
        s.done=true;eprintln!("MAIN484 SCRIPT DONE legs=3 proof_counts={counts:?} actual_collision_walk=true");
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);return None;
    }
    if s.ends.is_none(){
        let leg=s.leg;
        // Exact first narrow fixture aisle from existing DYNAMIC418. No wider
        // fallback outside the approved ordinary region is permitted.
        let q=CANDIDATES[leg][0];
        let a=vec3(q[0],1.58+entry_level::eye_offset(q[0],q[1]),q[1]);
        let b=vec3(q[2],1.58+entry_level::eye_offset(q[2],q[3]),q[3]);
        room.eye=a;
        if a.distance(b)<0.65||(0..=40).any(|i|{let p=a.lerp(b,i as f32/40.);!room.walkable(p)||render::scripted484_region(p)!=leg}){
            scripted484_fail(&mut s,ctx,"strict aisle not collision-clear");return None;
        }
        // Same actor fixture as the existing dynamic route, explicitly only
        // unmeasured setup, not a claim of a manually explored or paid frame.
        room.resident.stop_walking();room.resident.position=Vec3::from_array(ACTORS[leg]);room.resident.bed=0.;room.resident.sit=0.;
        let ends=[a,b];s.ends=Some(ends);s.last_count=0;s.segment_path=0.;s.progress=now;
        eprintln!("MAIN484 SCRIPT setup leg={leg} endpoints={ends:?} actor={:?} setup_relocation_unmeasured=true hour={}",room.resident.position,room.visual_hour());
    }
    let leg=s.leg;
    let count=render::scripted484_count(leg);
    if count>=6{
        s.leg+=1;s.ends=None;s.segment_path=0.;s.progress=now;
        ctx.request_repaint();return Some(view(room,aspect));
    }
    if count!=s.last_count{
        s.last_count=count;s.segment_path=0.;s.progress=now;
    }
    let ends=s.ends.unwrap();
    // Walk between six distinct points, holding each until an actual renderer
    // A/B/C receipt is observed. No stage counter can fabricate a proof.
    let target=ends[0].lerp(ends[1],(count+1) as f32/7.);
    let delta=vec3(target.x-room.eye.x,0.,target.z-room.eye.z);
    let d=delta.length();
    if d>0.005{
        let speed=room.settings.walk_mps;
        let step=delta.normalize()*(speed*dt.clamp(0.,0.05)).min(d);
        let old=room.eye;
        for axis in [Vec3::X*step.x,Vec3::Z*step.z]{room.eye=walk_axis376(room.eye,axis,|p|room.walkable(p));}
        s.segment_path+=glam::vec2(room.eye.x-old.x,room.eye.z-old.z).length();
    }
    room.eye.y+=(1.58+entry_level::eye_offset(room.eye.x,room.eye.z)-room.eye.y)*(dt*10.).min(1.);
    let dir=(Vec3::from_array(TARGETS[leg])-room.eye).normalize();
    room.yaw=(-dir.x).atan2(-dir.z);room.pitch=dir.y.asin();
    let actual=view(room,aspect);
    let remain=glam::vec2(target.x-room.eye.x,target.z-room.eye.z).length();
    if remain<=0.005&&s.segment_path>=0.06&&render::scripted484_region(actual.0)==leg&&room.motion.is_none(){
        *SCRIPT_READY484.lock().unwrap()=Some(ScriptReady484{leg,eye:actual.0});
    }
    ctx.request_repaint();Some(actual)
}
// MAIN486 timing is a distinct, receipt-authorized private route. Transport
// is an actual render-callback handshake, not synthetic application input.
const TIMING486_SAMPLES:usize=320;
const TIMING486_SETTLE:usize=12;
#[derive(Clone,Copy)] struct Request486{leg:usize,seq:usize,eye:Vec3,vp:Mat4,measure:bool}
#[derive(Clone,Copy)] struct Ack486{req:Request486,eye:Vec3,vp:Mat4,mode:u8,prefix:[u32;2]}
#[derive(Default)] struct Wire486{request:Option<Request486>,ack:Option<Ack486>,failed:bool}
static WIRE486:Mutex<Wire486>=Mutex::new(Wire486{request:None,ack:None,failed:false});
/// Diagnostic token is an actual pending measured camera, never setup or drain.
pub(super) fn timing488_request()->Option<[u64;3]>{
    let mode=render::timing486_mode();if mode==0{return None;}
    let w=WIRE486.lock().unwrap();
    if w.failed{return None;}
    w.request.filter(|r|r.measure).map(|r|[r.leg as u64,r.seq as u64,mode as u64])
}
pub(super) fn timing486_painted(eye:Vec3,vp:Mat4,viewport:[i32;4],ready:bool,ticket:bool,result:(u8,u32,u32))->Option<[u64;3]>{
    if render::timing486_mode()==0{return None;}
    let mut wire=WIRE486.lock().unwrap();
    if wire.failed{return None;}
    let Some(req)=wire.request.take()else{if wire.ack.is_some(){wire.failed=true;}return None;};
    // Receipt route is sampled only on the actual matching native callback.
    if !ready||viewport!=[0,0,1920,1080]||!render::scripted484_foreground()
        ||eye.to_array().map(f32::to_bits)!=req.eye.to_array().map(f32::to_bits)
        ||vp.to_cols_array().map(f32::to_bits)!=req.vp.to_cols_array().map(f32::to_bits)
        ||req.measure!=ticket||result.0!=render::timing486_mode()||render::scripted484_region(eye)!=req.leg{
        wire.failed=true;return None;
    }
    wire.ack=Some(Ack486{req,eye,vp,mode:result.0,prefix:[result.1,result.2]});
    req.measure.then_some([req.leg as u64,req.seq as u64,result.0 as u64])
}
struct Timing486{
    boot:Instant,progress:Instant,stage:usize,issued:bool,leg:usize,
    ends:Option<[Vec3;2]>,settle:usize,samples:usize,measuring:bool,done:bool,
    hash:sha2::Sha256,stock:usize,paid:usize,prefix:[u64;2],
}
fn timing486_fail(s:&mut Timing486,ctx:&egui::Context,reason:&str){
    *WIRE486.lock().unwrap()=Wire486{request:None,ack:None,failed:true};
    s.done=true;eprintln!("MAIN486 SCRIPT FAIL stage={} leg={} samples={} reason={reason}",s.stage,s.leg,s.samples);
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
pub(super) fn timing486_probe(ctx:&egui::Context,aspect:f32,room:&mut Room)->Option<(Vec3,Mat4)>{
    use sha2::{Digest,Sha256};
    let mode=render::timing486_mode();
    if mode==0||!room.renderer.static_warm382_done(){return None;}
    static STATE:OnceLock<Mutex<Timing486>>=OnceLock::new();
    let now=Instant::now();
    let mut s=STATE.get_or_init(||{
        eprintln!("MAIN486 SCRIPT start mode={mode} foreground_owned={} native_route=true setup_relocations_unmeasured=true",render::scripted484_foreground());
        Mutex::new(Timing486{boot:now,progress:now,stage:0,issued:false,leg:0,ends:None,settle:0,samples:0,measuring:false,done:false,hash:Sha256::new(),stock:0,paid:0,prefix:[0;2]})
    }).lock().unwrap();
    if s.done{return None;}
    if !render::scripted484_foreground()||ctx.input(|i|i.viewport().minimized==Some(true))||
        s.boot.elapsed().as_secs()>240||s.progress.elapsed().as_secs()>30||render::scripted484_failed(){
        timing486_fail(&mut s,ctx,"foreground, watchdog or native path failure");return None;
    }
    if room.flight.is_some()||!room.has_resident||room.seat.is_some()||room.carry.is_some(){
        timing486_fail(&mut s,ctx,"ordinary actor state changed");return None;
    }
    if s.stage<3{
        let open=if s.stage<2{room.home.open[s.stage]&&room.home.slide[s.stage]>=0.95}else{room.kitchen.doors[0]==0.&&room.kitchen.doors[1]>=0.95};
        if open&&room.motion.is_none(){
            eprintln!("MAIN486 SCRIPT settled stage={} actual_open=true action_issued={}",s.stage,s.issued);
            s.stage+=1;s.issued=false;s.progress=now;
        }else if !s.issued{
            if !setup_action(room,s.stage,true){timing486_fail(&mut s,ctx,"actual aimed open unavailable");return None;}
            s.issued=true;s.progress=now;
        }
        ctx.request_repaint();return Some(view(room,aspect));
    }
    if !room.home.open[0]||!room.home.open[1]||room.home.slide[0]<0.95||room.home.slide[1]<0.95||room.kitchen.doors[0]!=0.||room.kitchen.doors[1]<0.95{
        timing486_fail(&mut s,ctx,"settled doors/fridge lost");return None;
    }
    if s.leg>=3{
        s.done=true;eprintln!("MAIN486 SCRIPT DONE legs=3 mode={mode} samples_per_leg=320 actual_collision_walk=true");
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);return None;
    }
    let (failed,pending,ack)={let mut w=WIRE486.lock().unwrap();(w.failed,w.request,w.ack.take())};
    if failed{timing486_fail(&mut s,ctx,"actual callback mismatch or duplicate");return None;}
    if let Some(req)=pending{
        // UI can repaint before the callback. Do not advance or issue a second request.
        ctx.request_repaint();return Some((req.eye,req.vp));
    }
    if let Some(ack)=ack{
        if ack.req.leg!=s.leg||ack.mode!=mode||ack.req.measure!=s.measuring||
            ack.req.seq!=if s.measuring{s.samples}else{s.settle}{
            timing486_fail(&mut s,ctx,"actual callback sequence mismatch");return None;
        }
        s.progress=now;
        if s.measuring{
            s.hash.update((ack.req.leg as u32).to_le_bytes());
            s.hash.update((ack.req.seq as u32).to_le_bytes());
            for v in ack.eye.to_array().into_iter().chain(ack.vp.to_cols_array()){s.hash.update(v.to_bits().to_le_bytes());}
            if ack.mode==1{s.stock+=1;}else{s.paid+=1;}
            s.prefix[0]+=u64::from(ack.prefix[0]);s.prefix[1]+=u64::from(ack.prefix[1]);
            s.samples+=1;
        }else{s.settle+=1;}
    }
    if s.ends.is_none(){
        let leg=s.leg;let q=CANDIDATES[leg][0];
        let a=vec3(q[0],1.58+entry_level::eye_offset(q[0],q[1]),q[1]);
        let b=vec3(q[2],1.58+entry_level::eye_offset(q[2],q[3]),q[3]);
        room.eye=a;
        if a.distance(b)<0.65||(0..=40).any(|i|{let p=a.lerp(b,i as f32/40.);!room.walkable(p)||render::scripted484_region(p)!=leg}){
            timing486_fail(&mut s,ctx,"strict proof aisle not collision-clear");return None;
        }
        room.resident.stop_walking();room.resident.position=Vec3::from_array(ACTORS[leg]);room.resident.bed=0.;room.resident.sit=0.;
        let ends=[a,b];s.ends=Some(ends);s.progress=now;
        eprintln!("MAIN486 SCRIPT setup leg={leg} endpoints={ends:?} actor={:?} setup_relocation_unmeasured=true hour={}",room.resident.position,room.visual_hour());
    }
    if s.samples==TIMING486_SAMPLES{
        // No requested camera movement or timed callbacks during GPU query drain.
        let status=room.renderer.benchmark_status();
        if let render::BenchmarkStatus::Done(report)=status{
            if report.frames!=TIMING486_SAMPLES||s.stock+s.paid!=TIMING486_SAMPLES||
                (mode==1&&s.stock!=TIMING486_SAMPLES)||(mode==2&&s.paid!=TIMING486_SAMPLES){
                timing486_fail(&mut s,ctx,"timing counts diverged");return None;
            }
            let route_sha=format!("{:x}",s.hash.clone().finalize());
            eprintln!("MAIN486 ROUTE leg={} mode={mode} samples={} route_sha256={route_sha} stock={} paid={} prefix_draws={} prefix_indices={} zero_fallback=true",s.leg,s.samples,s.stock,s.paid,s.prefix[0],s.prefix[1]);
            s.leg+=1;s.ends=None;s.settle=0;s.samples=0;s.measuring=false;s.hash=Sha256::new();s.stock=0;s.paid=0;s.prefix=[0;2];s.progress=now;
        }else if matches!(status,render::BenchmarkStatus::Idle){timing486_fail(&mut s,ctx,"timing probe vanished");return None;}
        ctx.request_repaint();return Some(view(room,aspect));
    }
    if s.settle==TIMING486_SETTLE&&!s.measuring{
        if !room.renderer.benchmark_start486(s.leg,mode,TIMING486_SAMPLES){
            timing486_fail(&mut s,ctx,"timing probe not idle");return None;
        }
        s.measuring=true;s.progress=now;
    }
    let ends=s.ends.unwrap();
    let t=if s.measuring{let n=s.samples+1;if n<=TIMING486_SAMPLES/2{n as f32/(TIMING486_SAMPLES/2) as f32}else{(TIMING486_SAMPLES-n) as f32/(TIMING486_SAMPLES/2) as f32}}else{0.};
    let target=ends[0].lerp(ends[1],t);
    // Position steps are fixed by callback ordinal, not wall-time or refresh
    // rate; both arms render exactly the same trajectory. This is a scripted
    // diagnostic, not a manual or normal input throughput claim.
    let delta=vec3(target.x-room.eye.x,0.,target.z-room.eye.z);
    let old=room.eye;
    for axis in [Vec3::X*delta.x,Vec3::Z*delta.z]{room.eye=walk_axis376(room.eye,axis,|p|room.walkable(p));}
    room.eye.y=1.58+entry_level::eye_offset(room.eye.x,room.eye.z);
    if glam::vec2(target.x-room.eye.x,target.z-room.eye.z).length()>0.00001||
        (s.measuring&&glam::vec2(room.eye.x-old.x,room.eye.z-old.z).length()<0.001){
        timing486_fail(&mut s,ctx,"collision step did not reach deterministic point");return None;
    }
    let dir=(Vec3::from_array(TARGETS[s.leg])-room.eye).normalize();
    room.yaw=(-dir.x).atan2(-dir.z);room.pitch=dir.y.asin();
    let actual=view(room,aspect);
    if render::scripted484_region(actual.0)!=s.leg||room.motion.is_some(){
        timing486_fail(&mut s,ctx,"actual camera or settled action left proof scope");return None;
    }
    let req=Request486{leg:s.leg,seq:if s.measuring{s.samples}else{s.settle},eye:actual.0,vp:actual.1,measure:s.measuring};
    {let mut w=WIRE486.lock().unwrap();if w.request.is_some()||w.ack.is_some()||w.failed{drop(w);timing486_fail(&mut s,ctx,"mailbox was not empty");return None;}w.request=Some(req);}
    ctx.request_repaint();Some(actual)
}