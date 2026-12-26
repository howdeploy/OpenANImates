//! Dev-only reproducible room traversal. No profile writes or gameplay changes.
use eframe::egui;
use super::{actions, appliances::Tool, entry_level, vec3, Action, Mat4, Object, Room, Vec3};
use std::{collections::VecDeque, sync::{Mutex, OnceLock,atomic::{AtomicU8,Ordering}}, time::Instant};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Mode281 { Original, Day, Night }
fn mode281()->Mode281 {
    static MODE:OnceLock<Mode281>=OnceLock::new();
    *MODE.get_or_init(|| {
        if std::env::var_os("OPENANI_QA_ROUTE115").is_none()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() {return Mode281::Original;}
        match std::env::var("OPENANI_QA_ROUTE_HEAVY281").as_deref(){
            Ok("day")=>Mode281::Day, Ok("night")=>Mode281::Night, Err(_)=>Mode281::Original,
            _=>panic!("OPENANI_QA_ROUTE_HEAVY281 must be day or night"),
        }
    })
}
static ACTOR281:AtomicU8=AtomicU8::new(0);
pub(super) fn take_painted380()->u8 {ACTOR281.swap(0,Ordering::Relaxed)}
pub(super) fn mark_preview_painted380(actor:bool){ACTOR281.store(if actor {2} else {1},Ordering::Relaxed);}
pub(super) fn mark_painted281(actor:bool){
    if mode281()!=Mode281::Original {
        ACTOR281.store(if actor {2} else {1},Ordering::Relaxed);
    }
}
const ORIGINAL281:usize=15;
const SETTLE281:f32=0.85;
type Leg281=(&'static str,[f32;3],[f32;3],f32);
fn legs281()->&'static [Leg281] {
    static EXT:OnceLock<Vec<Leg281>>=OnceLock::new();
    if mode281()==Mode281::Original {return &LEGS;}
    EXT.get_or_init(|| {
        let hold=std::env::var("OPENANI_QA_ROUTE_HOLD281_SECS").ok()
            .and_then(|s|s.parse::<f32>().ok()).filter(|&s|(12. ..=30.).contains(&s)).unwrap_or(16.);
        let mut legs=LEGS.to_vec();
        // Only the new heavy benchmark uses the nearer aisle beside the remodeled table.
        // Existing action sites and the original Route115 coordinates stay intact.
        assert_eq!(legs[12].0,"low-table");
        legs[12].1=[1.10,1.58,-0.83];
        legs.extend([
            ("hold-bath-mirror",[5.11,1.60,5.94],[5.428,1.37,6.81],hold),
            ("hold-entry",[4.57,1.58,3.84],[3.32,1.58,3.84],hold),
            ("hold-hall",[3.02,1.58,4.93],[0.55,1.27,7.92],hold),
            ("hold-floor",[3.12,1.58,4.91],[0.81,0.86,7.55],hold),
            ("hold-sofa",[-0.32,1.55,5.58],[0.23,0.76,6.42],hold),
            ("hold-atelier",[-1.74,1.69,8.39],[-3.11,0.88,7.78],hold),
            ("hold-kitchen",[-1.80,1.58,5.60],[-3.47,1.30,6.85],hold),
            ("hold-wardrobe",[1.12,1.58,2.13],[2.115,1.14,2.508],hold),
            ("hold-bed-desk",[-0.58,1.49,-0.02],[1.142,1.02,-1.34],hold),
        ]);
        legs
    })
}
#[derive(Default)]
struct Bucket281 {ms:Vec<f32>,painted:usize,actor:usize}


const NX:usize=131;
const NZ:usize=158;
const STEP:f32=0.08;
const LEGS:[(&str,[f32;3],[f32;3],f32);15]=[
    ("entry",[4.57,1.58,3.84],[3.32,1.58,3.84],0.55),
    ("hall",[3.02,1.58,4.93],[0.55,1.27,7.92],0.55),
    ("kitchen",[-1.80,1.58,5.60],[-3.47,1.30,6.85],0.55),
    ("fridge-open",[-1.87,1.58,4.14],[-3.33,1.43,3.87],1.65),
    ("fridge-close",[-1.87,1.58,4.14],[-3.33,1.43,3.87],1.65),
    ("blender",[-2.64,1.58,6.165],[-3.6316,0.977,6.165],1.75),
    ("bedroom",[-1.12,1.58,2.01],[-0.35,1.15,-1.8],0.55),
    ("wardrobe",[1.12,1.58,2.13],[2.115,1.14,2.508],1.75),
    ("wardrobe-close",[1.12,1.58,2.13],[2.115,1.14,2.508],1.25),
    ("bed-aisle",[-1.13,1.58,0.32],[-2.05,0.53,0.31],0.45),
    ("window",[-1.82,1.58,-1.51],[-2.86,1.62,-1.60],0.45),
    ("desk",[-0.72,1.58,-1.48],[-0.716,0.80,-2.195],0.5),
    ("low-table",[1.12,1.58,-1.13],[2.225,0.476,-1.105],0.5),
    ("bath-door",[3.55,1.58,5.46],[4.,1.30,5.46],0.45),
    ("bath",[5.34,1.58,5.65],[6.4,0.886,5.22],0.80),
];
struct Run {
    initial:Instant, leg:usize, paths:Vec<Vec<Vec3>>, anchors281:Vec<Vec3>, arrival:Option<Instant>,
    last:Option<Instant>, intervals:Vec<Vec<f32>>, heading:Vec3,
    buckets:Vec<[Bucket281;4]>, previous281:Option<(usize,usize)>, witnessed281:Vec<bool>,
    watchdog:Instant, finished:bool, last_painted281:Option<Instant>, smoke_start281:Option<Instant>, smoke_paints281:u32,
}
fn point(i:usize)->Vec3{vec3(-3.86+(i%NX) as f32*STEP,1.58,-2.91+(i/NX) as f32*STEP)}
fn nearest(open:&[bool], wanted:Vec3)->Option<usize>{
    (0..open.len()).filter(|&i|open[i]).min_by(|&a,&b|point(a).distance_squared(wanted).total_cmp(&point(b).distance_squared(wanted)))
}
fn paths(room:&Room)->(Vec<Vec<Vec3>>,Vec<Vec3>){
    let open:Vec<_>=(0..NX*NZ).map(|i|room.walkable(point(i))).collect();
    let mut from=nearest(&open,Vec3::from_array(LEGS[0].1)).expect("route entry node");
    let mut paths=vec![vec![point(from)]];
    let mut anchors=vec![point(from)];
    for (label,wanted,_,_) in legs281().iter().copied().skip(1){
        let wanted=Vec3::from_array(wanted);
        let dest=nearest(&open,wanted).expect("route destination node");
        let miss=point(dest).distance(wanted);
        // New static holds may use a nearby navigable cell. Record the actual
        // eye; the paired verifier rejects differing camera positions.
        // Do not relax the path or action checks on legacy route points.
        let radius=if mode281()!=Mode281::Original && label.starts_with("hold-"){0.46}else{0.30};
        assert!(miss<radius,"route target too far from navigation: {label}, {:?}, error={miss:.3}",point(dest));
        if mode281()!=Mode281::Original && label.starts_with("hold-") {
            eprintln!("QA route281 plan {label} requested={wanted:?} dest={:?} error={miss:.3}",point(dest));
        }
        let mut prev=vec![usize::MAX;open.len()];
        prev[from]=from;
        let mut queue=VecDeque::from([from]);
        while let Some(i)=queue.pop_front(){
            if i==dest{break;}
            let (x,z)=((i%NX) as i32,(i/NX) as i32);
            for (a,b) in [(x-1,z),(x+1,z),(x,z-1),(x,z+1)]{
                if a<0 || b<0 || a>=NX as i32 || b>=NZ as i32{continue;}
                let j=b as usize*NX+a as usize;
                if open[j] && prev[j]==usize::MAX{prev[j]=i;queue.push_back(j);}
            }
        }
        assert_ne!(prev[dest],usize::MAX,"route unreachable: {label}");
        let mut path=vec![];
        let mut i=dest;
        while i!=from{path.push(point(i));i=prev[i];}
        paths.push(path);
        anchors.push(point(dest));
        from=dest;
    }
    (paths,anchors)
}
fn stats(label:&str,times:&[f32])->serde_json::Value{
    let seconds=times.iter().map(|&x|f64::from(x)*0.001).sum::<f64>();
    let mut sorted=times.to_vec();
    sorted.sort_by(f32::total_cmp);
    let at=|p:f32|sorted.get(((sorted.len().saturating_sub(1) as f32)*p).round() as usize).copied().unwrap_or(0.);
    serde_json::json!({"label":label,"intervals":times.len(),"seconds":seconds,
        "average_fps":if seconds>0.{times.len() as f64/seconds}else{0.},
        "p99_ms":at(0.99),"p90_ms":at(0.90),"p50_ms":at(0.50),"max_ms":at(1.)})
}
fn action(room:&mut Room,leg:usize){
    let (obj,act)=match leg{
        3=>(Object::Fridge(1),Action::Open),
        4=>(Object::Fridge(1),Action::Close),
        5=>(Object::Appliance(Tool::Blender),Action::Inspect),
        7=>(Object::ClosetRight,Action::Open),
        8=>(Object::ClosetRight,Action::Close),
        _=>return,
    };
    let aim=match obj{
        Object::Fridge(1)=>room.kitchen.grip(1),
        Object::Appliance(t)=>t.control(),
        Object::ClosetRight=>room.wardrobe_grip(obj),
        _=>unreachable!(),
    };
    let ray=(aim-room.eye).normalize_or_zero();
    room.yaw=(-ray.x).atan2(-ray.z);
    room.pitch=ray.y.asin();
    assert!(room.available(obj).contains(&act),"route {} action unavailable at {:?}",LEGS[leg].0,room.eye);
    room.act(obj,actions::Step::plain(act),room.settings.gesture);
    eprintln!("QA route115 action begin: {}",LEGS[leg].0);
}
fn verify(room:&Room,leg:usize){
    match leg{
        3=>assert!(room.kitchen.doors[1]>0.90,"fridge did not visibly open"),
        4=>assert!(room.kitchen.doors[1]<0.10,"fridge did not visibly close"),
        5=>assert!(room.kitchen.galley.appliances.running(Tool::Blender)
            || room.kitchen.galley.appliances.ready(Tool::Blender),"blender did not start"),
        7=>assert!(room.closet_right_slide>0.80,"wardrobe did not visibly open"),
        8=>assert!(room.closet_right_slide<0.10,"wardrobe did not visibly close"),
        _=>return,
    }
    eprintln!("QA route115 action complete: {}",LEGS[leg].0);
}
pub(super) fn view(ctx:&egui::Context,aspect:f32,room:&mut Room,dt:f32)->(Vec3,Mat4){
    static RUN:OnceLock<Mutex<Run>>=OnceLock::new();
    let mut r=RUN.get_or_init(||{
        room.home.open=[true,true];
        room.home.tick_doors(10.);
        let mode=mode281();
        let lit=mode!=Mode281::Night;
        room.home.lights=[lit;4];
        room.ceiling=lit;
        room.lamp=false;
        room.auto_eye=false;
        room.rain=false;
        room.visual_rain=Some(0.);
        room.kitchen.quick=true;
        room.kitchen.doors=[0.;2];
        room.closet_right_slide=0.;
        room.closet_right_open=false;
        let (paths,anchors281)=paths(room);
        room.eye=paths[0][0];
        let hour=room.effective_hour();
        if mode!=Mode281::Original {
            let wanted=if mode==Mode281::Day{14.}else{2.};
            assert!((hour-wanted).abs()<0.001,"route281 wrong fixed hour: actual={hour}, target={wanted}");
            eprintln!("QA route281 mode={mode:?} hour={hour} zones={lit} ceiling={lit} asleep=false resident_loaded={}",room.has_resident);
        }
        let direction=(Vec3::from_array(LEGS[0].2)-room.eye).normalize_or_zero();
        eprintln!("QA route115 start: hour={} label={:?}",room.effective_hour(),std::env::var("OPENANI_QA_PERF_LABEL").unwrap_or_default());
        Mutex::new(Run{initial:Instant::now(),leg:0,paths,anchors281,arrival:None,last:None,
            intervals:(0..legs281().len()).map(|_|Vec::new()).collect(),heading:direction,
            buckets:(0..legs281().len()).map(|_|std::array::from_fn(|_|Bucket281::default())).collect(),
            previous281:None,witnessed281:vec![false;legs281().len()],watchdog:Instant::now(),finished:false,last_painted281:None,smoke_start281:None,smoke_paints281:0})
    }).lock().expect("route lock");
    ctx.request_repaint();
    let now=Instant::now();
    let heavy=mode281()!=Mode281::Original;
    let paint=if heavy {ACTOR281.swap(0,Ordering::Relaxed)}else{0};
    static SMOKE281:OnceLock<bool>=OnceLock::new();
    let smoke=heavy && *SMOKE281.get_or_init(||
        std::env::var("OPENANI_QA_ROUTE_WINDOW_SMOKE281").as_deref()==Ok("on"));
    if heavy && !r.finished {
        if paint!=0 {
            if r.last_painted281.is_none() {r.watchdog=now;}
            r.last_painted281=Some(now);
            if smoke {
                let first=*r.smoke_start281.get_or_insert(now);
                r.smoke_paints281=r.smoke_paints281.saturating_add(1);
                if now.duration_since(first).as_secs_f32()>=25. {
                    eprintln!("QA route281 window smoke: valid_paints={} leg={}",
                        r.smoke_paints281,legs281()[r.leg].0);
                    r.finished=true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }else if r.last_painted281.map_or_else(
            || now.duration_since(r.initial).as_secs_f32()>130.,
            |last|now.duration_since(last).as_secs_f32()>2.)
        {
            let (minimized,client)=ctx.input(|i|(i.viewport().minimized,i.viewport().inner_rect));
            eprintln!("QA route281 aborted: no exact-size painted frames; leg={} minimized={minimized:?} client_rect={client:?}",legs281()[r.leg].0);
            r.finished=true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    if !r.finished && r.initial.elapsed().as_secs_f32()>=3. && (!heavy || r.last_painted281.is_some()){
        assert!(r.watchdog.elapsed().as_secs_f32()<(if mode281()==Mode281::Original{35.}else{65.}),"route115 stuck in {} at {:?}",legs281()[r.leg].0,room.eye);
        let leg=r.leg;
        if let Some(last)=r.last{
            let ms=(now-last).as_secs_f32()*1000.;
            if mode281()==Mode281::Original {
                r.intervals[leg].push(ms);
            }else if let Some((old,phase))=r.previous281{
                r.intervals[old].push(ms);
                let b=&mut r.buckets[old][phase];
                b.ms.push(ms); b.painted+=usize::from(paint!=0); b.actor+=usize::from(paint==2);
            }
        }
        r.last=Some(now);
        if let Some(to)=r.paths[leg].last().copied(){
            let d=vec3(to.x-room.eye.x,0.,to.z-room.eye.z);
            if d.length()<0.007{r.paths[leg].pop();}
            else{
                let step=d.normalize_or_zero()*(2.20*dt.clamp(0.001,0.040)).min(d.length());
                for delta in [Vec3::X*step.x,Vec3::Z*step.z]{
                    if room.walkable(room.eye+delta){room.eye+=delta;}
                }
            }
        }
        if r.paths[leg].is_empty(){
            if r.arrival.is_none(){
                if mode281()!=Mode281::Original && leg>=ORIGINAL281 {
                    // Finish the natural walk to the same legal navigation cell in both arms.
                    // Old interactive legs keep their input/position; no tolerance is widened.
                    let dest=r.anchors281[leg];
                    let delta=vec3(dest.x-room.eye.x,0.,dest.z-room.eye.z).length();
                    let exact=vec3(dest.x,1.58+entry_level::eye_offset(dest.x,dest.z),dest.z);
                    assert!(delta<=0.0071 && room.walkable(exact),"route281 unsafe final snap: {:?} {delta}",exact);
                    room.eye=exact;
                    eprintln!("QA route281 pinned hold: {} eye={:?} correction_m={delta:.6}",legs281()[leg].0,exact.to_array());
                }
                if leg==0 {
                    let d=ctx.screen_rect().size()*ctx.pixels_per_point();
                    eprintln!("QA route115 viewport: {}x{}",d.x.round(),d.y.round());
                }
                action(room,leg);
                r.arrival=Some(now);
                eprintln!("QA route115 reached: {} {:.3} {:.3} {:.3}",legs281()[leg].0,room.eye.x,room.eye.y,room.eye.z);
            }
            let settle=if leg>=ORIGINAL281 {SETTLE281}else{0.};
            if (now-r.arrival.unwrap()).as_secs_f32()>=legs281()[leg].3+settle && room.motion.is_none(){
                verify(room,leg);
                if leg+1==legs281().len(){
                    let times=r.intervals.iter().flatten().copied().collect::<Vec<_>>();
                    let summary=stats("route",&times);
                    let legs:Vec<_>=r.intervals.iter().zip(legs281()).map(|(t,(name,..))|stats(name,t)).collect();
                    if mode281()!=Mode281::Original {
                        let phases=["transfer","settle","action","hold"];
                        for ((name,eye,target,_), bins) in legs281().iter().zip(&r.buckets){
                            for (phase,b) in phases.into_iter().zip(bins){
                                if b.ms.is_empty(){continue;}
                                eprintln!("QA route281 phase: {}",serde_json::json!({
                                  "leg":name,"kind":phase,"eye_target_profile":[eye,target],
                                  "painted":b.painted,"visible_actor":b.actor,
                                  "interval":stats(name,&b.ms)
                                }));
                            }
                        }
                    }
                    eprintln!("QA route115 report: {}",serde_json::json!({"route":summary,"legs":legs}));
                    r.finished=true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }else{
                    r.leg+=1;r.arrival=None;r.watchdog=now;
                }
            }
        }
    }
    let leg=r.leg;
    room.eye.y+=(1.58+entry_level::eye_offset(room.eye.x,room.eye.z)-room.eye.y)*(dt*10.).min(1.);
    let target=Vec3::from_array(legs281()[leg].2);
    let want=(target-room.eye).normalize_or_zero();
    if want.length_squared()>0.9{
        let blended=if leg>=ORIGINAL281 && r.arrival.is_some(){want}
            else{r.heading.lerp(want,(dt*8.).clamp(0.,1.))};
        r.heading=if blended.length_squared()>0.01{blended.normalize()}else{want};
    }
    room.yaw=(-r.heading.x).atan2(-r.heading.z);
    room.pitch=r.heading.y.asin();
    if mode281()!=Mode281::Original && r.last.is_some(){
        let phase=if let Some(at)=r.arrival{
            if leg>=ORIGINAL281 {
                if now.duration_since(at).as_secs_f32()>=SETTLE281{3}else{1}
            }else if matches!(leg,3|4|5|7|8){2}else{1}
        }else{0};
        if phase==3 && !r.witnessed281[leg] {
            r.witnessed281[leg]=true;
            eprintln!("QA route281 eye: {} eye={:?} target={:?}",legs281()[leg].0,room.eye.to_array(),target.to_array());
        }
        r.previous281=Some((leg,phase));
    }
    let matrix=Mat4::perspective_rh_gl(65.89f32.to_radians(),aspect,0.035,96.)
        *Mat4::look_to_rh(room.eye,r.heading,Vec3::Y);
    (room.eye,matrix)
}
