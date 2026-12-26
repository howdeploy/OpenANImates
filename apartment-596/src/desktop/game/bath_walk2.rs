
use super::{Room,Mat4,Vec3,vec3,Object,smooth};
use eframe::egui::{self,Event,ViewportCommand,UserData};
use std::{path::Path,sync::{Mutex,OnceLock},time::{Duration,Instant}};
struct Probe{way:usize,elapsed:f32,shown:bool,pending:bool,shots:usize,seeded:bool,start:Instant,total:f32,audio_tick:f32,held:bool,aborted:bool,route:Vec<Vec3>,route_initialized:bool,route_end:Vec3}
const PATH:[[f32;3];7]=[
    [3.20,1.58,5.46],[3.89,1.58,5.46],[4.45,1.58,5.46],[5.38,1.58,5.72],
    [5.18,1.58,5.88],[4.45,1.58,5.46],[3.20,1.58,5.46]
];
const LOOK:[[f32;3];7]=[
    [4.14,1.34,5.46],[5.0,1.33,5.85],[6.16,0.92,5.46],[6.433,1.395,5.449],
    [5.10,1.55,6.72],[3.37,1.28,5.46],[4.33,1.33,5.57]
];
fn aim(room:&mut Room,at:Vec3) {
    let n=(at-room.eye).normalize_or_zero();room.yaw=(-n.x).atan2(-n.z);room.pitch=n.y.asin();
}
fn press(room:&mut Room,key:egui::Key) {
    let c=egui::Context::default();
    let events=vec![Event::Key{key,physical_key:Some(key),pressed:true,repeat:false,modifiers:egui::Modifiers::NONE}];
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
    let _=c.run(egui::RawInput{events,..Default::default()},|x|x.input(|i|room.compact_interaction_input(i,rect)));
}
pub(super) fn view(ctx:&egui::Context,aspect:f32,room:&mut Room,dt:f32,out:&Path,mode:&str)->(Vec3,Mat4){
    if mode=="handset" {return handset(ctx,aspect,room,dt,out);}
    if mode=="doorpair49" {return doorpair49(ctx,aspect,room,out);}
    static PROBE:OnceLock<Mutex<Probe>>=OnceLock::new();
    let mut s=PROBE.get_or_init(||Mutex::new(Probe{way:0,elapsed:0.,shown:false,pending:false,shots:0,seeded:false,
        start:Instant::now(),total:0.,audio_tick:0.,held:false,aborted:false,route:Vec::new(),route_initialized:false,route_end:Vec3::ZERO})).lock().unwrap();
    if !s.seeded{
        s.seeded=true;room.eye=Vec3::from_array(PATH[0]);room.home.open[1]=true;room.home.slide[1]=1.;
        room.home.lights=[false;4];room.home.lights[3]=mode!="night";room.home.bath_night192=mode=="night";
        room.home.bath_task192=mode=="night";room.auto_eye=false;room.rain=false;room.visual_rain=Some(0.);
        aim(room,Vec3::from_array(LOOK[0]));
    }
    let dt=dt.clamp(0.0,0.065);
    if s.start.elapsed()>Duration::from_secs(38){
        if !s.aborted{eprintln!("BATH_WALK2_INCOMPLETE leg={} shots={} eye={:?}",s.way,s.shots,room.eye);s.aborted=true;}
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    if s.pending {
        if let Some(img)=ctx.input(|i|i.events.iter().find_map(|e|match e{Event::Screenshot{image,..}=>Some(image.clone()),_=>None})){
            let rgba:Vec<_>=img.pixels.iter().flat_map(|p|p.to_array()).collect();
            image::save_buffer(out.join(format!("{:02}-bath-walk2.png",s.shots+1)),&rgba,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8).unwrap();
            s.shots+=1;s.pending=false;s.shown=true;
        }
    }
    if s.way<PATH.len() && !s.aborted {
        s.total+=dt;
        let i=s.way;
        if !s.route_initialized{
            let wanted=Vec3::from_array(PATH[i]);
            s.route=super::walk_qa_path(room,wanted);
            s.route_end=s.route.first().copied().unwrap_or(room.eye);
            assert!(s.route_end.distance(wanted)<0.29,"walkable point too far from intended viewpoint {i}");
            if room.walkable(wanted) && s.route_end.distance(wanted)<0.10{s.route.insert(0,wanted);s.route_end=wanted;}
            s.route_initialized=true;
        }
        let at_node=s.route.last().copied().unwrap_or(s.route_end);
        if room.eye.distance_squared(at_node)<0.00008 && !s.route.is_empty(){s.route.pop();}
        let waypoint=s.route.last().copied().unwrap_or(s.route_end);
        let offset=waypoint-room.eye;
        if offset.length_squared()>0.00008{
            let move_=offset.normalize()*(dt*0.92).min(offset.length());let previous=room.eye;
            for delta in [Vec3::X*move_.x,Vec3::Z*move_.z]{
                if room.walkable(room.eye+delta){room.eye+=delta;}
            }
            if previous.distance_squared(room.eye)<1e-9 && dt>0.001 {s.elapsed+=dt;assert!(s.elapsed<1.0,"bath player route blocked at {}",i);}
            let aim_at=Vec3::from_array(LOOK[i.saturating_sub(1)]).lerp(Vec3::from_array(LOOK[i]),0.5);
            aim(room,aim_at);
        }else{
            s.elapsed+=dt;
            let at=Vec3::from_array(LOOK[i]);
            if mode=="audio" && i==3 {
                if !s.held {
                    aim(room,at);assert!(room.target()==Some(Object::BathHandset205),"handset ray at audio stance");
                    press(room,egui::Key::E);s.held=true;
                }
                if room.water.handset205.holding() && s.elapsed>1.05 && !room.water.shower && s.elapsed<3.4{
                    assert!(room.handset_water230());
                }
                let motion=smooth(((s.elapsed-1.12)/1.37).clamp(0.,1.));
                if s.elapsed>1.10 {aim(room,at.lerp(vec3(6.09,1.02,5.98),motion));}
                if s.elapsed>3.40 && room.water.handset205.active(){let _=room.handset_cancel215();}
            } else if i==4 {
                let u=smooth((s.elapsed/0.75).clamp(0.,1.));
                aim(room,at.lerp(vec3(5.43,1.79,6.79),u));
            }else{aim(room,at);}
            let before_shot=if mode=="audio" && i==3 {3.15}else if i==4 {1.15}else {0.32};
            if matches!(i,0|3|4|6) && !s.shown && !s.pending && s.elapsed>=before_shot{
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));s.pending=true;
            }
            let duration=if mode=="audio" && i==3 {4.35}else if i==4 {1.4}else{0.48};
            if s.elapsed>=duration && (!matches!(i,0|3|4|6)||s.shown) && (mode!="audio"||i!=3||!room.water.handset205.active()){
                s.way+=1;s.elapsed=0.;s.pending=false;s.shown=false;s.route_initialized=false;
            }
        }
        if mode=="audio" && matches!(i,0|1|2|5|6) {
            s.audio_tick+=dt;
            if s.audio_tick>=0.30 {
                s.audio_tick-=0.30;
                room.sound("BathKnock203",vec3(4.72,1.25,5.53));
            }
        }
    }
    if s.way==PATH.len() && !s.aborted{
        assert_eq!(s.shots,4);
        std::fs::write(out.join("bath-walk2.txt"),format!("PASS {mode}: actual Room::walkable continuous hall/bath path including mirror handoff, four captured checkpoints, {:.2} simulation seconds; recorded inside dedicated QA process.\n",s.total)).unwrap();
        s.aborted=true;ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    room.tick(dt);
    ctx.request_repaint_after(Duration::from_millis(12));
    let eye=room.eye;
    (eye,Mat4::perspective_rh_gl(55f32.to_radians(),aspect,0.035,96.)*Mat4::look_at_rh(eye,eye+room.rotation()*Vec3::NEG_Z,Vec3::Y))
}


fn handset(ctx:&egui::Context,aspect:f32,room:&mut Room,dt:f32,out:&Path)->(Vec3,Mat4){
    #[derive(Default)]struct H{time:f32,started:bool,lit:bool,shot:bool,saved:bool,observed:u32}
    static H0:OnceLock<Mutex<H>>=OnceLock::new();
    let mut q=H0.get_or_init(||Mutex::new(H::default())).lock().unwrap();
    if !q.started{
        room.eye=vec3(5.38,1.58,5.43);room.has_resident=false;
        room.home.lights[3]=true;
        aim(room,super::bathhandset205::DOCK);
        assert!(room.target()==Some(Object::BathHandset205),"actual handset aim failed");
        room.handset_action205();
        assert!(room.water.handset205.active(),"actual pickup did not start");
        q.started=true;
    }
    q.time+=dt.clamp(0.,0.065);
    if q.time>=1.18 && !q.lit {
        assert!(room.water.handset205.holding() && room.handset_water230(),"native held valve");
        q.lit=true;
    }
    if q.lit && q.time<=4.0{
        let t=smooth(((q.time-1.18)/2.24).clamp(0.,1.));
        aim(room,super::bathhandset205::DOCK.lerp(vec3(6.12,1.01,6.06),t));
        if room.water.shower && room.water.handset205.holding(){q.observed+=1;}
    }
    if q.time>=2.72 && !q.shot {
        q.shot=true;
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));
    }
    if q.shot && !q.saved {
        if let Some(img)=ctx.input(|i|i.events.iter().find_map(|e|match e{Event::Screenshot{image,..}=>Some(image.clone()),_=>None})){
            let rgba:Vec<_>=img.pixels.iter().flat_map(|p|p.to_array()).collect();
            image::save_buffer(out.join("01-bath-handset-live.png"),&rgba,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8).unwrap();
            q.saved=true;
        }
    }
    if q.time>=4.20 && room.water.handset205.active(){let _=room.handset_cancel215();}
    if q.time>=5.5 && q.saved {
        assert!(!room.water.handset205.active() && !room.water.shower && q.observed>=18);
        std::fs::write(out.join("bath-handset-live.txt"),format!("PASS live held valve, {0} simulation samples aimed from fixed stance, native cancel docks with water off.",q.observed)).unwrap();
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    room.tick(dt);
    ctx.request_repaint_after(Duration::from_millis(10));
    let eye=room.eye;
    (eye,Mat4::perspective_rh_gl(55f32.to_radians(),aspect,0.035,96.)*Mat4::look_at_rh(eye,eye+room.rotation()*Vec3::NEG_Z,Vec3::Y))
}

fn doorpair49(ctx:&egui::Context,aspect:f32,room:&mut Room,out:&Path)->(Vec3,Mat4){
    static START:OnceLock<Instant>=OnceLock::new();
    let seeded=START.get().is_some();
    let now=START.get_or_init(Instant::now).elapsed().as_secs_f32();
    let eye=vec3(3.54,1.58,5.46);
    let target=vec3(5.45,1.28,5.57);
    if !seeded{
        room.eye=eye;room.home.open[1]=true;room.home.slide[1]=1.;
        room.has_resident=false;room.auto_eye=false;room.rain=false;room.visual_rain=Some(0.);
        room.water.mixer203.outlet=super::bathwater203_state::Outlet203::Rain;
        room.water.shower=true;room.home.bath_vent203=true;
        aim(room,target);
    }
    room.home.open[1]=now<4.;
    if now>8.0{
        room.water.shower=false;room.home.bath_vent203=false;
        let _=std::fs::write(out.join("bath-doorpair49.txt"),
            format!("doorpair49 source Rain+extractor; fixed hall ear=3.54,1.58,5.46; actual slide={:.4}; see silent callback.csv for measured bands",room.home.slide[1]));
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    ctx.request_repaint();
    (eye,Mat4::perspective_rh_gl(55f32.to_radians(),aspect,0.035,96.)*Mat4::look_at_rh(eye,target,Vec3::Y))
}

#[cfg(feature="room-dev")]
pub(super) fn verify_front248(out:&Path) {
    use super::{Action, actions::Step, placement::Surface};
    fn tick(r:&mut Room, seconds:f32) {
        for _ in 0..(seconds*60.).ceil() as usize {
            let dt=1./60.; r.water_tick(dt);r.bath_air_tick203(dt);r.tick(dt);
        }
    }
    fn travel(r:&mut Room, to:Vec3) {
        let path=super::walk_qa_path(r,to);
        assert!(path.first().is_some_and(|p|p.distance(to)<0.32),"route does not reach {to:?} from {:?}",r.eye);
        for end in path.into_iter().rev().chain(std::iter::once(to)) {
            let start=r.eye;
            for k in 1..=8 {
                let p=start.lerp(end,k as f32/8.);
                assert!(r.walkable(p),"blocked sample {p:?}, leg {end:?}");
                r.eye=p;tick(r,1./60.);
            }
        }
    }
    fn near(r:&mut Room,preferred:Vec3,target:Vec3,obj:Object) {
        let start=r.eye;
        let path=super::walk_qa_path(r,preferred);
        assert!(!path.is_empty(),"no approach {preferred:?}");
        let mut candidates=vec![preferred];
        for i in -8..=8 {for j in -8..=8 {
            candidates.push(preferred+vec3(i as f32*0.030,0.,j as f32*0.030));
        }}
        candidates.sort_by(|a,b|a.distance_squared(preferred).total_cmp(&b.distance_squared(preferred)));
        let mut chosen=None;
        for eye in candidates {
            r.eye=eye;aim(r,target);
            if r.walkable(eye) && r.target()==Some(obj) && !r.available(obj).is_empty() {
                chosen=Some(eye);break;
            }
        }
        r.eye=start;
        let eye=chosen.unwrap_or_else(||panic!("no usable ray at {target:?} around {preferred:?}"));
        travel(r,eye);aim(r,target);
        assert!(r.target()==Some(obj),"changed native aim after walk to {target:?}");
    }
    fn act(r:&mut Room,o:Object,a:Action) {
        assert!(r.available(o).contains(&a),"missing {:?} on {:?}, at {:?}",std::mem::discriminant(&a),std::mem::discriminant(&o),r.eye);
        r.act(o,Step::plain(a),r.settings.gesture);
    }
    let mut log=String::new();
    let hall=Vec3::from_array(PATH[0]);
    for glass in [false,true] {
        let mut r=Room::default();
        r.has_resident=false;r.eye=hall;r.home.open[1]=false;r.home.slide[1]=0.;
        aim(&mut r,super::home::door(1,0.).1);
        assert!(r.target()==Some(Object::Door(1)),"hall entry ray");
        press(&mut r,egui::Key::E);
        for _ in 0..120 {
            r.guard_bathdoor200(1./60.);
            r.home.tick_doors(1./60.);
            r.tick(1./60.);
        }
        assert!(r.home.open[1] && r.home.slide[1]>0.95,"entry E did not open bathroom");
        log.push_str("PASS hall closed door + E\n");
        r.set_decor(crate::profile::DecorSettings{bath_screen2:glass,..Default::default()});
        let handset=super::bathhandset205::DOCK;
        let pose=if glass{vec3(5.47,1.58,5.94)}else{vec3(5.38,1.58,5.43)};
        near(&mut r,pose,handset,Object::BathHandset205);
        press(&mut r,egui::Key::E);tick(&mut r,1.3);
        assert!(r.water.handset205.holding(),"E did not lift native handset");
        assert!(r.handset_water230(),"held water toggle");
        tick(&mut r,0.6);
        assert!(r.water.shower && r.water.shower_flow>0.01);
        assert!(r.handset_cancel215());
        tick(&mut r,1.75);
        assert!(!r.water.handset205.active() && !r.water.shower && r.water.shower_flow<0.001);
        let bath=Object::Bath;
        let p=vec3(5.37,1.58,5.79);
        travel(&mut r,p);
        r.drink.held=true;r.drink.level=0.4; // Seed the existing single mug; no duplicate inventory.
        act(&mut r,bath,Action::Soak);tick(&mut r,5.9);
        assert!(r.seat==Some(bath) && r.water.soak>=0.99 && r.drink.held);
        act(&mut r,bath,Action::Open);
        assert!(r.bath_bridge203);
        let deck=r.bridge_anchor239();aim(&mut r,deck);
        assert!(r.can_place(Object::BathBridge203));
        act(&mut r,Object::BathBridge203,Action::SetCup);tick(&mut r,2.2);
        assert!(!r.drink.held && r.drink.place==Surface::BathBridge203);
        assert!(r.consume_bath_cancel216(true,false));tick(&mut r,5.9);
        assert!(r.seat.is_none() && r.drink.place==Surface::BathBridge203);
        let p=r.eye;
        if glass {r.bath_access192.visual("drawers");}
        let tap=super::bath_access192::TAP;
        near(&mut r,vec3(4.94,1.58,5.88),tap,Object::VanityTap192);
        press(&mut r,egui::Key::E);tick(&mut r,1.4);
        assert!(r.bath_access192.pose()[2]>0.86);
        near(&mut r,vec3(4.89,1.58,5.87),super::bathdaily203::TARGET[0].0,Object::BathDaily203(0));
        press(&mut r,egui::Key::E);tick(&mut r,2.7);
        near(&mut r,vec3(4.94,1.58,5.88),tap,Object::VanityTap192);
        press(&mut r,egui::Key::E);tick(&mut r,1.4);
        assert!(r.bath_access192.pose()[2]<0.01);
        near(&mut r,vec3(4.49,1.58,5.90),super::bathdaily203::TARGET[2].0,Object::BathDaily203(2));
        press(&mut r,egui::Key::E);tick(&mut r,1.85);
        assert!(!r.bath_daily203_can(2),"hands should no longer be wet");
        travel(&mut r,hall);
        assert!(!r.water.shower && !r.drink.held && r.drink.place==Surface::BathBridge203);
        let mug=r.cup();
        near(&mut r,p,mug,Object::Mug);
        act(&mut r,Object::Mug,Action::TakeCup);tick(&mut r,3.8);
        assert!(r.drink.held && (r.drink.level-0.4).abs()<0.001);
        travel(&mut r,hall);
        assert!(r.drink.held && !r.water.handset205.active() && !r.water.shower);
        log.push_str(&format!("PASS glass={glass}: one Room; walkable hall/shower/bath/vanity/hall and return; native handset and basin/towel E; existing cup staged, placed and left while drying, same cup retrieved and carried out; no water left on. Door opened with E from closed.\n"));
        std::fs::write(out.join("bath-front248.txt"),&log).unwrap();
    }
}

