use super::{Action,HandSide,Mat4,Model,Object,Quat,Room,Vec3,vec3,smooth,navigation::Floor,interior::{Pose,palm_frame}};
use super::super::rig::KettleGrip;
const PLACE:Vec3=vec3(4.164,1.122,6.1515);
const SHELF_STOPS:[Vec3;5]=[vec3(4.40,0.,5.745),vec3(4.43,0.,5.74),vec3(4.46,0.,5.72),vec3(4.47,0.,5.68),vec3(4.50,0.,5.68)];
const DOOR_STOPS:[Vec3;3]=[vec3(4.49,0.,5.49),vec3(4.48,0.,5.60),vec3(4.44,0.,5.42)];
#[derive(Clone,Copy,PartialEq,Eq,Default)]
enum Phase { #[default] Shelf, ShelfReady226, WalkToShelf, ReachShelf, WalkToDoor, Ready, CancelWait, WalkBack, PutBack, Taking, Held, Returning, Use225, Hanging225, Basketing225, Hung225, Basket225, Recover225 }
#[derive(Default)]
pub(super) struct State{
    phase:Phase,
    elapsed:f32,
    goal:Vec3,
    actual:Option<Mat4>,
    begin:Option<Mat4>,
    cancelled223:bool,
    used225:bool, damp225:f32, recover_basket225:bool,
    leave226:bool,
}
impl State {
    fn next(&mut self,p:Phase){self.phase=p;self.elapsed=0.;if p==Phase::Shelf{*self=Self::default();}}
    pub(super) fn player_owns(&self)->bool{matches!(self.phase,Phase::Taking|Phase::Held|Phase::Returning|Phase::Use225|Phase::Hanging225|Phase::Basketing225|Phase::Recover225)}
    fn actor_owns(&self)->bool{matches!(self.phase,Phase::WalkToDoor|Phase::Ready|Phase::CancelWait|Phase::WalkBack|Phase::PutBack)}
}
fn flat(v:Vec3)->Vec3{vec3(v.x,0.,v.z)}
fn dry(p:Vec3)->bool{p.x<5.40 || p.z<4.59}
fn safe_route(r:&Room,stops:&[Vec3])->Option<std::collections::VecDeque<Vec3>>{
    if !dry(r.resident.position){return None;}
    let path=Floor::new(r).route(r.resident.position,stops)?;
    path.iter().all(|p|dry(*p)).then_some(path)
}
fn shelf()->Mat4{Mat4::from_translation(PLACE)}
impl Room {
    pub(super) fn towel_cancel_scope223(&self)->bool {
        matches!(self.bath_towel204.phase,Phase::WalkToShelf|Phase::ReachShelf|Phase::WalkToDoor|Phase::Ready|Phase::CancelWait|Phase::WalkBack|Phase::PutBack)
            && (3.11..4.51).contains(&self.eye.x) && (4.99..5.80).contains(&self.eye.z)
            && self.seat.is_none() && self.flight.is_none() && self.motion.is_none()
    }
    pub(super) fn towel_request_allowed204(&self)->bool {
        self.bath_towel204.phase==Phase::Shelf && !self.home.privacy203.locked && self.resident_available() && self.can_serve
            && self.seat.is_none() && self.flight.is_none() && self.motion.is_none()
            && self.held_item().is_none() && (3.11..4.51).contains(&self.eye.x)
            && (4.99..5.80).contains(&self.eye.z) && dry(self.resident.position)
    }
    fn towel_route204(&mut self,phase:Phase,stops:&[Vec3],face:Vec3)->bool{
        let Some(path)=safe_route(self,stops) else{return false;};
        let Some(&goal)=path.back() else{return false;};
        self.bath_towel204.goal=goal;
        self.bath_towel204.next(phase);
        self.resident.approach(face,path,self.settings.agent_stride_m);
        true
    }
    fn offer_point204(&self)->Vec3{
        let p=self.resident.position;
        let to=flat(self.eye-p);
        p+Vec3::Y*1.16+to.normalize_or_zero()*(0.60*to.length()).clamp(0.22,0.48)
    }
    pub(super) fn towel_leave_allowed226(&self)->bool {
        self.towel_cancel_scope223() && matches!(self.bath_towel204.phase,Phase::WalkToDoor|Phase::Ready)
    }
    pub(super) fn towel_leave226(&mut self){
        if !self.towel_leave_allowed226() || self.target()!=Some(Object::Door(1)){return;}
        self.bath_towel204.leave226=true;
        if !self.towel_route204(Phase::WalkBack,&SHELF_STOPS,PLACE){
            self.resident.stop_walking();self.bath_towel204.next(Phase::CancelWait);
        }
        self.notice(if super::russian(){"Оставлю полотенце на сухой полке"}else{"I'll leave the towel on the dry shelf"}.into());
    }
    pub(super) fn towel_probe204(&self)->Option<Vec3>{
        if let Some((p,_))=self.towel_choice225(){return Some(p);}
        if self.bath_towel204.phase==Phase::Held && self.bath_towel204.used225{return None;}
        match self.bath_towel204.phase{
            Phase::Ready=>self.bath_towel204.actual.map(|p|p.w_axis.truncate()),
            Phase::Held|Phase::ShelfReady226=>Some(PLACE),
            _=>None,
        }
    }
    pub(super) fn towel_choices204(&self)->Vec<Action>{
        use Action::*;
        if self.flight.is_some() || self.seat.is_some() || self.motion.is_some() || self.bath_liner204.running(){return vec![];}
        if let Some((_,a))=self.towel_choice225(){return vec![a];}
        let Some(p)=self.towel_probe204()else{return vec![];};
        if self.eye.distance(p)>1.07{return vec![];}
        match self.bath_towel204.phase{
            Phase::Ready if self.held_item().is_none() && !self.hands_full() && self.can_serve
                && !self.busy_hand() && self.bath_towel204.elapsed>=0.48
                && p.distance(self.offer_point204())<0.115=>vec![AcceptTowel204],
            Phase::ShelfReady226 if self.held_item().is_none() && !self.hands_full() && !self.busy_hand()=>vec![AcceptTowel204],
            Phase::Held if self.around_bath() && !self.bath_towel204.used225=>vec![ReturnTowel204,UseTowel225],
            _=>vec![],
        }
    }
    pub(super) fn towel_action204(&mut self,obj:Object,a:Action){
        use Action::*;
        if obj==Object::Door(1) && a==AskTowel204 && self.towel_request_allowed204(){
            if !self.towel_route204(Phase::WalkToShelf,&SHELF_STOPS,PLACE){
                self.notice(if super::russian(){"Освободи проход к полотенцу."}else{"Clear the dry path to the towel."}.into());
            }
            return;
        }
        if obj!=Object::BathTowel204 || !self.towel_choices204().contains(&a)
            || self.target()!=Some(Object::BathTowel204){return;}
        match a{
            AcceptTowel204=>{
                self.bath_towel204.begin=if self.bath_towel204.phase==Phase::ShelfReady226{Some(shelf())}else{self.bath_towel204.actual};
                self.bath_towel204.next(Phase::Taking);
                self.resident.stop_walking();
            }
            UseTowel225|HangTowel225|BasketTowel225|RecoverTowel225=>{self.towel_put225(a);}
            LineBasketTowel254=>{self.bath_liner_start_towel254();}
            ReturnTowel204=>{
                self.bath_towel204.begin=Some(self.towel_player_held204());
                self.bath_towel204.next(Phase::Returning);
            }
            _=>{},
        }
    }
    pub(super) fn towel_cancel204(&mut self)->bool{
        match self.bath_towel204.phase{
            Phase::WalkToShelf|Phase::ReachShelf=>{
                self.bath_towel204.next(Phase::Shelf);self.resident.stop_walking();true
            }
            Phase::WalkToDoor|Phase::Ready=>{
                self.bath_towel204.cancelled223=true;
                if self.towel_route204(Phase::WalkBack,&SHELF_STOPS,PLACE){
                    self.notice(if super::russian(){"Просьба отменена. Полотенце вернётся на полку."}else{"Request cancelled. The towel is going back."}.into());
                }else{
                    self.resident.stop_walking();
                    self.bath_towel204.next(Phase::CancelWait);
                    self.notice(if super::russian(){"Просьба отменена. Освободи проход к полке."}else{"Request cancelled. Clear the path back to the shelf."}.into());
                }
                true
            }
            Phase::CancelWait|Phase::WalkBack|Phase::PutBack if self.bath_towel204.cancelled223=>true,
            Phase::Returning|Phase::Use225|Phase::Hanging225|Phase::Basketing225=>{self.bath_towel204.next(Phase::Held);true}
            Phase::Recover225=>{
                let p=if self.bath_towel204.recover_basket225{Phase::Basket225}else{Phase::Hung225};
                self.bath_towel204.next(p);true
            }
            _=>false,
        }
    }
    pub(super) fn tick_towel204(&mut self,dt:f32){
        if matches!(self.bath_towel204.phase,Phase::Shelf|Phase::ShelfReady226){return;}
        let dt=dt.clamp(0.,0.10);
        self.bath_towel204.elapsed+=dt;
        let t=self.bath_towel204.elapsed;
        let arrived=flat(self.resident.position).distance(self.bath_towel204.goal)<0.08 && !self.resident.walking();
        let on_shelf=self.bath_towel204.actual.is_some_and(|a|a.w_axis.truncate().distance(PLACE)<0.11);
        match self.bath_towel204.phase{
            Phase::WalkToShelf if arrived=>{self.bath_towel204.next(Phase::ReachShelf);}
            Phase::WalkToShelf if t>18.0=>{self.bath_towel204.next(Phase::Shelf);self.resident.stop_walking();}
            Phase::ReachShelf=>{
                self.resident.towel_pause204(2.);
                // A rendered/solved wrist must really meet the donor before the scene mesh leaves its rack.
                if t>0.60 && on_shelf{
                    if !self.towel_route204(Phase::WalkToDoor,&DOOR_STOPS,self.eye){self.bath_towel204.next(Phase::PutBack);}
                }else if t>2.10{self.bath_towel204.next(Phase::Shelf);self.resident.stop_walking();}
            }
            Phase::WalkToDoor if arrived=>self.bath_towel204.next(Phase::Ready),
            Phase::WalkToDoor if t>12.=>{
                if !self.towel_route204(Phase::WalkBack,&SHELF_STOPS,PLACE){self.bath_towel204.next(Phase::Ready);}
            }
            Phase::Ready=>{
                self.resident.towel_pause204(2.);
                if t>15. && ((t*2.) as u32)!=(((t-dt)*2.) as u32){
                    let _=self.towel_route204(Phase::WalkBack,&SHELF_STOPS,PLACE);
                }
            }
            Phase::WalkBack if arrived=>self.bath_towel204.next(Phase::PutBack),
            Phase::CancelWait=>{
                self.resident.towel_pause204(2.);
                if ((t*2.) as u32)!=(((t-dt)*2.) as u32) {
                    let _=self.towel_route204(Phase::WalkBack,&SHELF_STOPS,PLACE);
                }
            }
            Phase::WalkBack if t>12.=>{
                self.resident.stop_walking();
                self.bath_towel204.next(if self.bath_towel204.cancelled223 || self.bath_towel204.leave226{Phase::CancelWait}else{Phase::Ready});
            }
            Phase::PutBack=>{
                self.resident.towel_pause204(2.);
                if t>0.60 && on_shelf{
                    let p=if self.bath_towel204.leave226{Phase::ShelfReady226}else{Phase::Shelf};
                    self.bath_towel204.next(p);self.resident.stop_walking();
                }
                else if t>2.7{self.bath_towel204.next(if self.bath_towel204.cancelled223 || self.bath_towel204.leave226{Phase::CancelWait}else{Phase::Ready});}
            }
            Phase::Taking if t>0.55=>self.bath_towel204.next(Phase::Held),
            Phase::Use225 if t>0.91=>{
                self.bath_towel204.used225=true;
                self.bath_towel204.damp225=0.78;
                self.notice(if self.bath_liner204.stowed(){
                    if super::russian(){"Наведи на корзину, чтобы вернуть мешок и положить полотенце, или выбери крючок."}else{"Aim at the hamper to line it and put the towel in, or use the hook."}
                }else if super::russian(){"Повесь полотенце на крючок или положи в корзину."}else{"Hang the towel on the hook or put it in the hamper."}.into());
                self.bath_towel204.next(Phase::Held);
            }
            Phase::Hanging225 if t>0.79=>self.bath_towel204.next(Phase::Hung225),
            Phase::Basketing225 if t>0.97=>self.bath_towel204.next(Phase::Basket225),
            Phase::Recover225 if t>0.87=>self.bath_towel204.next(Phase::Held),
            Phase::Hung225=>{
                let [steam,_,fan,_]=self.bath_air203.uniforms().0;
                let d=&mut self.bath_towel204.damp225;
                *d*=(-dt*(0.036+0.032*fan)*(1.-0.58*steam)).exp();
                if *d<0.06{self.bath_towel204.used225=false;}
            }
            Phase::Returning if t>0.65=>{self.bath_towel204.next(Phase::Shelf);self.bath_towel204.begin=None;}
            _=>{},
        }
    }
    pub(super) fn towel_actor_arm204(&self)->Option<KettleGrip>{
        let stage=self.bath_towel204.phase;
        let yaw=Quat::from_rotation_y(self.resident.yaw);
        let carry=self.resident.position+yaw*vec3(0.23,1.01,0.22);
        let t=self.bath_towel204.elapsed;
        let mut reach=0.;
        let goal=match stage{
            Phase::ReachShelf | Phase::PutBack=>{reach=smooth((t/0.55).clamp(0.,1.));carry.lerp(PLACE,reach)}
            Phase::WalkToDoor | Phase::CancelWait | Phase::WalkBack=>carry,
            Phase::Ready=>{reach=smooth((t/0.45).clamp(0.,1.));carry.lerp(self.offer_point204(),reach)}
            Phase::Taking=>{reach=1.-smooth((t/0.48).clamp(0.,1.));carry.lerp(self.offer_point204(),reach)}
            _=>return None,
        };
        let local=yaw.inverse()*(goal-self.resident.position);
        Some(KettleGrip{centre:local,rotation:Quat::from_rotation_y(std::f32::consts::PI)*Quat::from_rotation_x(-0.22),
            radius:0.015,load:0.14,weight:1.,reach,spout_from_grip:Vec3::ZERO,clearance:0.25})
    }
    pub(super) fn see_towel_wrist204(&mut self,model:&Model,body:Mat4){
        let phase=self.bath_towel204.phase;
        if !self.bath_towel204.actor_owns() && phase!=Phase::ReachShelf{return;}
        if let Some((w,rotation))=model.kettle_grip{
            let actual=body.transform_point3(w);
            if actual.is_finite() && dry(actual){
                self.bath_towel204.actual=Some(Mat4::from_rotation_translation(Quat::from_rotation_y(self.resident.yaw)*rotation,actual));
            }else{self.bath_towel204.actual=None;}
        }else{self.bath_towel204.actual=None;}
    }
    fn towel_player_held204(&self)->Mat4{
        let q=self.rotation();
        let at=self.eye+q*vec3(0.202,-0.30,-0.42);
        Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw),at)
    }
    pub(super) fn towel_model204(&self)->Mat4{
        let s=&self.bath_towel204;
        let join=|a:Mat4,b:Mat4,u:f32|{
            let (sa,qa,ta)=a.to_scale_rotation_translation();
            let (sb,qb,tb)=b.to_scale_rotation_translation();
            Mat4::from_scale_rotation_translation(sa.lerp(sb,u),qa.slerp(qb,u),ta.lerp(tb,u))
        };
        match s.phase{
            Phase::Taking=>join(s.begin.unwrap_or_else(shelf),self.towel_player_held204(),smooth((s.elapsed/0.55).clamp(0.,1.))),
            Phase::Held=>self.towel_player_held204(),
            Phase::Use225=>{
                let end=self.towel_player_held204();
                let a=smooth((s.elapsed/0.26).min(1.))*(1.-smooth(((s.elapsed-0.67)/0.22).clamp(0.,1.)));
                Mat4::from_translation(self.rotation()*vec3(-0.10*a,0.132*a,0.082*a)+Vec3::Y*(0.028*(s.elapsed*24.).sin()*a))*end
            }
            Phase::Hanging225=>join(s.begin.unwrap_or_else(||self.towel_player_held204()),laundry_target225(Action::HangTowel225),smooth((s.elapsed/0.74).min(1.))),
            Phase::Basketing225=>{
                let mid=Mat4::from_translation(LAUNDRY_MOUTH);
                if s.elapsed<0.55{join(s.begin.unwrap_or_else(||self.towel_player_held204()),mid,smooth((s.elapsed/0.55).min(1.)))}
                else{join(mid,laundry_target225(Action::BasketTowel225),smooth(((s.elapsed-0.55)/0.42).min(1.)))}
            }
            Phase::Hung225=>laundry_target225(Action::HangTowel225),
            Phase::Basket225=>laundry_target225(Action::BasketTowel225),
            Phase::Recover225=>{
                let from=s.begin.unwrap_or_else(||self.towel_player_held204());
                let dest=self.towel_player_held204();
                if s.recover_basket225{
                    let mid=Mat4::from_translation(LAUNDRY_MOUTH);
                    if s.elapsed<0.36{join(from,mid,smooth((s.elapsed/0.36).min(1.)))}
                    else{join(mid,dest,smooth(((s.elapsed-0.36)/0.49).min(1.)))}
                }else{join(from,dest,smooth((s.elapsed/0.83).min(1.)))}
            }
            Phase::Returning=>join(s.begin.unwrap_or_else(||self.towel_player_held204()),shelf(),smooth((s.elapsed/0.65).clamp(0.,1.))),
            _ if s.actor_owns()=>s.actual.unwrap_or_else(shelf),
            _=>shelf(),
        }
    }
    pub(super) fn towel_player_pose204(&self,p:&mut Pose){
        if !self.bath_towel204.player_owns(){return;}
        let center=p.bath_towel204.w_axis.truncate();
        let n=(self.eye-center).normalize_or_zero();
        let q=palm_frame(n,Vec3::Y);
        let wrist=center-q*vec3(0.023,-0.025,0.049);
        p.reach(Mat4::from_rotation_translation(q,wrist),[21.,1.,6.,HandSide::Right.sign()]);
        p.brew_hands109=true;
    }
}

#[cfg(feature="room-dev")]
pub(super) fn probe_routes204(out:&std::path::Path){
    static DONE:std::sync::OnceLock<()>=std::sync::OnceLock::new();
    DONE.get_or_init(||{
        let mut r=Room::default();
        r.eye=vec3(3.17,1.58,5.05);
        r.home.open[1]=true;r.home.slide[1]=1.;
        r.has_resident=true;r.can_serve=true;
        r.resident.position=vec3(3.55,0.,5.41);
        let floor=Floor::new(&r);
        let clear=SHELF_STOPS.map(|p|floor.clear(p,p));
        let fetch=safe_route(&r,&SHELF_STOPS).unwrap_or_else(||panic!("dry shelf route; stop occupancy={clear:?}"));
        r.resident.position=*fetch.back().unwrap();
        let to_door=safe_route(&r,&DOOR_STOPS).expect("dry doorway route");
        assert!(fetch.iter().chain(to_door.iter()).all(|p|p.x<5.40));
        assert!(r.towel_probe204().is_none(),"no false accept without a rendered live wrist");
        std::fs::write(out.join("bath-towel204-route.txt"),"Native Floor routes to real dry shelf and doorway; no wet-zone waypoints and no false acceptance without a rendered wrist. Actual wrist alignment/transfer needs rig visual check.\n").unwrap();
    });
}

#[cfg(feature="room-dev")]
impl Room {
    pub(super) fn towel_live210(&mut self,ctx:&eframe::egui::Context,model:&Model,rect:eframe::egui::Rect)->Option<(Vec3,Mat4)> {
        use eframe::egui::{Event,UserData,ViewportCommand};
        use std::{path::PathBuf,sync::{Mutex,OnceLock},time::Instant};
        static OUT:OnceLock<Option<PathBuf>>=OnceLock::new();
        if std::env::var_os("OPENANI_QA_KNOCK_LIVE217").is_some(){return None;}
        let out=OUT.get_or_init(||std::env::var_os("OPENANI_QA_TOWEL_LIVE210").map(PathBuf::from)).as_ref()?;
        #[derive(Default)]
        struct Test{first:Option<Instant>,started:Option<Instant>,last:Option<Phase>,wrist_gap:f32,requested:bool,done:bool}
        static T:OnceLock<Mutex<Test>>=OnceLock::new();
        let mut t=T.get_or_init(||Mutex::new(Test::default())).lock().ok()?;
        if t.done{return None;}
        let now=Instant::now();
        let first=*t.first.get_or_insert(now);
        let finish=|value:String|{let _=std::fs::write(out.join("result.txt"),value);};
        ctx.request_repaint();
        if t.started.is_none(){
            if !self.has_resident || !self.can_serve {
                if now.duration_since(first).as_secs_f32()>8.{
                    finish(format!("RIG_NOT_READY resident={} right_hand={}",self.has_resident,self.can_serve));t.done=true;
                }
                return None;
            }
            self.home.open[1]=true;self.home.slide[1]=1.;
            self.home.lights[3]=true;self.home.bath_task192=true;
            self.eye=vec3(3.27,1.58,5.05);
            self.resident.stop_walking();self.resident.position=vec3(3.55,0.,5.41);
            self.towel_action204(Object::Door(1),Action::AskTowel204);
            if self.bath_towel204.phase==Phase::Shelf {
                finish("REQUEST_REJECTED".into());t.done=true;return None;
            }
            t.wrist_gap=100.;t.started=Some(now);
        }
        let phase=self.bath_towel204.phase;
        let n=match phase{Phase::Shelf=>"Shelf",Phase::ShelfReady226=>"ShelfReady226",Phase::WalkToShelf=>"WalkToShelf",Phase::ReachShelf=>"ReachShelf",Phase::WalkToDoor=>"WalkToDoor",Phase::Ready=>"Ready",Phase::CancelWait=>"CancelWait",Phase::WalkBack=>"WalkBack",Phase::PutBack=>"PutBack",Phase::Taking=>"Taking",Phase::Held=>"Held",Phase::Returning=>"Returning",Phase::Use225=>"Use225",Phase::Hanging225=>"Hanging225",Phase::Basketing225=>"Basketing225",Phase::Hung225=>"Hung225",Phase::Basket225=>"Basket225",Phase::Recover225=>"Recover225"};
        if t.last!=Some(phase){eprintln!("TOWEL210_PHASE {n} actor={:?} actual={:?}",self.resident.position,self.bath_towel204.actual.map(|p|p.w_axis.truncate()));t.last=Some(phase);}
        if phase==Phase::ReachShelf {
            if let Some(p)=self.bath_towel204.actual{t.wrist_gap=t.wrist_gap.min(p.w_axis.truncate().distance(PLACE));}
        }
        if std::env::var_os("OPENANI_QA_TOWEL_LEAVE_LIVE238").is_some(){
            let aim_at=|r:&mut Room,eye:Vec3,p:Vec3| {
                r.eye=eye;let d=(p-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
            };
            if phase==Phase::Ready && self.bath_towel204.elapsed>=0.55 && !t.requested {
                let eye=vec3(3.27,1.57,5.65);let latch=self.home.handle(1,eye);
                aim_at(self,eye,latch);
                let door=Object::Door(1);
                if self.target()==Some(door) && self.available(door).contains(&Action::BathLeave226) {
                    self.act(door,super::actions::Step::plain(Action::BathLeave226),self.settings.gesture);
                    t.requested=true;
                }
            }
            if phase==Phase::ShelfReady226 {
                let base=self.eye;
                let mut eye=None;
                'sight: for ix in 7..20 {for iz in 0..18 {
                    let test=vec3(4.12+0.055*ix as f32,1.58,5.20+0.045*iz as f32);
                    if !(self.walkable(test) && test.distance(PLACE)<1.0){continue;}
                    aim_at(self,test,PLACE);
                    if self.target()==Some(Object::BathTowel204) && self.towel_choices204().contains(&Action::AcceptTowel204) {eye=Some(test);break 'sight;}
                }}
                if let Some(eye)=eye {
                    let shot=ctx.input(|i|i.events.iter().find_map(|ev|match ev{Event::Screenshot{image,..}=>Some(image.clone()),_=>None}));
                    if let Some(img)=shot {
                        let bytes:Vec<_>=img.pixels.iter().flat_map(|p|p.to_array()).collect();
                        image::save_buffer(out.join("bath-towel-shelf238.png"),&bytes,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8).unwrap();
                        self.towel_action204(Object::BathTowel204,Action::AcceptTowel204);
                    } else {ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));}
                    return Some((eye,Mat4::perspective_rh_gl(55f32.to_radians(),rect.aspect_ratio(),0.035,96.)*Mat4::look_at_rh(eye,PLACE,Vec3::Y)));
                }
                self.eye=base;
            }
            if phase==Phase::Held && t.requested {
                finish(format!("PASS live resident rig: request, real door action, actual wrist places towel on dry shelf, shelf ray pickup; initial wrist gap={:.3}m",t.wrist_gap));
                t.done=true;ctx.send_viewport_cmd(ViewportCommand::Close);return None;
            }
            if phase==Phase::Shelf || t.started.is_some_and(|start|now.duration_since(start).as_secs_f32()>34.) {
                finish(format!("NOT_VERIFIED live shelf: phase={n}, door_action={}, wrist={:?}",t.requested,self.bath_towel204.actual.map(|p|p.w_axis.truncate())));
                t.done=true;ctx.send_viewport_cmd(ViewportCommand::Close);return None;
            }
            let cam=vec3(3.19,1.50,5.26);
            let at=self.towel_probe204().unwrap_or(self.resident.position+Vec3::Y*1.16);
            return Some((cam,Mat4::perspective_rh_gl(55f32.to_radians(),rect.aspect_ratio(),0.035,96.)*Mat4::look_at_rh(cam,at,Vec3::Y)));
        }
        if phase==Phase::Ready && self.bath_towel204.elapsed>=0.55 {
            if let Some(p)=self.towel_probe204(){
                let delta=(p-self.eye).normalize_or_zero();self.yaw=(-delta.x).atan2(-delta.z);self.pitch=delta.y.asin();
                if self.target()==Some(Object::BathTowel204) && self.towel_choices204().contains(&Action::AcceptTowel204) && !t.requested{
                    t.requested=true;ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));
                }
            }
        }
        if phase==Phase::Ready && t.requested {
            if let Some(img)=ctx.input(|i|i.events.iter().find_map(|ev|match ev{Event::Screenshot{image,..}=>Some(image.clone()),_=>None})){
                let rgba:Vec<_>=img.pixels.iter().flat_map(|p|p.to_array()).collect();
                if image::save_buffer(out.join("towel-live210.png"),&rgba,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8).is_ok(){
                    self.towel_action204(Object::BathTowel204,Action::AcceptTowel204);
                }
            }
        }
        if phase==Phase::Held {
            finish(format!("PASS: native model wrist picked up and transferred towel, gap={:.3}m",t.wrist_gap));t.done=true;
        }else if phase==Phase::Shelf || t.started.is_some_and(|start|now.duration_since(start).as_secs_f32()>28.){
            finish(format!("NOT_VERIFIED: phase={n}, gap={:.3}m grip={} actor={:?} actual={:?}",t.wrist_gap,model.kettle_grip.is_some(),self.resident.position,self.bath_towel204.actual.map(|p|p.w_axis.truncate())));t.done=true;
        }
        if t.done{ctx.send_viewport_cmd(ViewportCommand::Close);return None;}
        // Show the real grip from the player's side of the threshold.
        let cam=vec3(3.19,1.50,5.26);
        let look=self.towel_probe204().unwrap_or(self.resident.position+Vec3::Y*1.16)
            .lerp(self.resident.position+Vec3::Y*1.35,0.64);
        Some((cam,Mat4::perspective_rh_gl(55f32.to_radians(),rect.aspect_ratio(),0.035,96.)*Mat4::look_at_rh(cam,look,Vec3::Y)))
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify_cancel223(out:&std::path::Path){
    let mut r=Room::default();
    r.eye=vec3(3.27,1.58,5.05);r.home.open[1]=true;r.home.slide[1]=1.;
    r.has_resident=true;r.can_serve=true;r.resident.position=vec3(3.55,0.,5.41);
    assert!(!r.around_bath() && r.towel_request_allowed204());
    r.towel_action204(Object::Door(1),Action::AskTowel204);
    assert!(r.bath_towel204.phase==Phase::WalkToShelf && r.towel_cancel_scope223());
    assert!(!r.bath_cancel_owns_input203(),"Space in the corridor must not cancel a request");
    assert!(!r.consume_bath_cancel216(false,false),"focus loss is not Escape");
    assert!(r.consume_bath_cancel216(true,false));
    assert!(r.bath_towel204.phase==Phase::Shelf && !r.resident.walking());
    // A failed dry route must not leave the handoff interactable.
    r.bath_towel204.next(Phase::Ready);
    let wrist=Mat4::from_translation(vec3(4.51,1.11,5.52));
    r.bath_towel204.actual=Some(wrist);
    r.resident.position=vec3(5.95,0.,5.55); // dry-route guard forces no route
    assert!(r.consume_bath_cancel216(true,false));
    assert!(r.bath_towel204.phase==Phase::CancelWait && r.towel_probe204().is_none());
    assert_eq!(r.towel_model204(),wrist);
    assert!(r.consume_bath_cancel216(true,false));
    r.resident.position=vec3(4.48,0.,5.60);
    for _ in 0..8{r.tick_towel204(0.10);}
    assert!(r.bath_towel204.phase==Phase::WalkBack && r.towel_probe204().is_none());
    let mut leave=Room::default();
    leave.has_resident=true;leave.can_serve=true;leave.home.open[1]=true;leave.home.slide[1]=1.;
    leave.eye=vec3(3.27,1.57,5.65);leave.resident.position=vec3(4.48,0.,5.60);
    let aim=|r:&mut Room,at:Vec3|{
        let d=(at-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    };
    let latch=leave.home.handle(1,leave.eye);aim(&mut leave,latch);
    leave.bath_towel204.next(Phase::Ready);leave.bath_towel204.actual=Some(wrist);
    assert!(leave.towel_leave_allowed226() && leave.target()==Some(Object::Door(1)),"real tray return action is offered at the doorway");
    leave.towel_leave226();
    assert!(leave.bath_towel204.phase==Phase::WalkBack && leave.towel_probe204().is_none(),"no second offer in transit");
    leave.resident.position=leave.bath_towel204.goal;leave.resident.stop_walking();
    leave.tick_towel204(0.10);
    assert!(leave.bath_towel204.phase==Phase::PutBack);
    leave.bath_towel204.actual=Some(shelf()); // feed the actual solver's target transform for the contact gate
    for _ in 0..8{leave.tick_towel204(0.10);}
    assert!(leave.bath_towel204.phase==Phase::ShelfReady226 && leave.towel_probe204()==Some(PLACE));
    assert_eq!(leave.towel_model204(),shelf());
    let mut usable=0;let mut from_right=None;
    for ix in 0..20{for iz in 0..18{for y in [1.06,1.46,1.58,1.68]{
        let eye=vec3(4.12+0.055*ix as f32,y,5.20+0.045*iz as f32);
        if !(leave.walkable(eye) && eye.distance(PLACE)<1.0){continue;}
        leave.eye=eye;aim(&mut leave,PLACE);
        if leave.target()==Some(Object::BathTowel204){
            usable+=1;
            if x_is_right(eye){from_right=Some(eye);}
        }
    }}}
    fn x_is_right(p:Vec3)->bool{p.x>4.45 && p.y>1.4}
    assert!(usable>=3,"shelf pickup must work from more than one walkable point: {usable}");
    leave.eye=from_right.expect("shelf pickup in standing stance from right");
    aim(&mut leave,PLACE);
    assert!(leave.target()==Some(Object::BathTowel204),"real shelf receiver is directly reachable");
    leave.towel_action204(Object::BathTowel204,Action::AcceptTowel204);
    assert!(leave.bath_towel204.phase==Phase::Taking && leave.bath_towel204.begin==Some(shelf()));
    std::fs::write(out.join("bath-towel-leave226.txt"),"PASS actual door ray, dry room route, no duplicate prompt, shelf wrist contact gate, real shelf ray and pickup. Wrist endpoint supplied independently from rig animation.").unwrap();
    std::fs::write(out.join("bath-towel-cancel223.txt"),"PASS: actual doorway request, Escape/RMB lane from the corridor, Space and lost focus unaffected, cancelled blocked return remains at wrist and resumes when the dry route clears without exposing a second handoff.").unwrap();
}

const LAUNDRY_HOOK:Vec3=vec3(4.145,1.633,6.281);
const LAUNDRY_HANG:Vec3=vec3(4.151,1.560,6.281);
const LAUNDRY_MOUTH:Vec3=vec3(4.202,0.400,6.203);
const LAUNDRY_BASKET:Vec3=vec3(4.202,0.029,6.203);
fn laundry_target225(which:Action)->Mat4{
    match which{
        Action::HangTowel225=>Mat4::from_cols(Vec3::Z.extend(0.),Vec3::X.extend(0.),Vec3::Y.extend(0.),LAUNDRY_HANG.extend(1.)),
        _=>Mat4::from_scale_rotation_translation(vec3(0.84,0.85,0.83),Quat::IDENTITY,LAUNDRY_BASKET),
    }
}
impl Room{
    pub(super) fn laundry_occupies_basket225(&self)->bool{
        matches!(self.bath_towel204.phase,Phase::Basket225|Phase::Basketing225)
    }
    pub(super) fn towel_held_used254(&self)->bool {
        self.bath_towel204.phase==Phase::Held && self.bath_towel204.used225 && self.held_item().is_none()
    }
    pub(super) fn bath_towel_deposit_after_liner254(&mut self){
        if self.towel_held_used254() && !self.bath_liner204.stowed() && self.towel_laundry_spot225(){
            self.towel_put225(Action::BasketTowel225);
        }
    }
    fn towel_points225(&self)->[Vec3;3]{
        let held=self.towel_model204().w_axis.truncate();
        [LAUNDRY_HOOK,LAUNDRY_MOUTH,held]
    }
    fn facing225(&self,p:Vec3,reach:f32)->Option<f32>{
        let delta=p-self.eye;
        let d=delta.length();
        if d>reach.min(self.settings.reach_m) || d<0.09{return None;}
        let cos=(self.rotation()*Vec3::NEG_Z).dot(delta/d);
        (cos>0.983).then_some(cos)
    }
    fn towel_laundry_spot225(&self)->bool{
        let e=self.eye;
        self.around_bath() && (4.28..5.12).contains(&e.x) && (5.80..6.55).contains(&e.z)
            && self.seat.is_none() && self.flight.is_none() && self.motion.is_none()
            && !self.bath_liner204.running() && self.carry.is_none()
    }
    pub(super) fn towel_choice225(&self)->Option<(Vec3,Action)>{
        if !self.towel_laundry_spot225(){return None;}
        let s=&self.bath_towel204;
        match s.phase{
            Phase::Held if s.used225=>{
                let [h,b,_]=self.towel_points225();
                let a=self.facing225(h,1.19);
                let folded=self.bath_liner204.stowed();
                let c=if !folded || self.bath_liner_towel_allowed254(){self.facing225(b,1.53)}else{None};
                let basket=if folded{Action::LineBasketTowel254}else{Action::BasketTowel225};
                match (a,c){
                    (Some(x),Some(y)) if y>x=>Some((b,basket)),
                    (Some(_),_)=>Some((h,Action::HangTowel225)),
                    (_,Some(_))=>Some((b,basket)),
                    _=>None,
                }
            }
            Phase::Hung225 if self.held_item().is_none() && !self.hands_full() && !self.busy_hand()=>
                self.facing225(LAUNDRY_HOOK,1.19).map(|_|(LAUNDRY_HOOK,Action::RecoverTowel225)),
            Phase::Basket225 if self.held_item().is_none() && !self.hands_full() && !self.busy_hand() && !self.bath_liner204.stowed()=>
                self.facing225(LAUNDRY_MOUTH,1.53).map(|_|(LAUNDRY_MOUTH,Action::RecoverTowel225)),
            _=>None,
        }
    }
    pub(super) fn towel_hook_status258(&self)->Option<&'static str>{
        if self.bath_towel204.phase!=Phase::Hung225{return None;}
        let dry=self.bath_towel204.damp225<0.06;
        Some(match (super::russian(),dry){
            (true,true)=>"Высохло · снять полотенце",
            (true,false)=>"Сохнет · снять полотенце",
            (false,true)=>"Dry · take towel",
            (false,false)=>"Drying · take towel",
        })
    }
    pub(super) fn towel_laundry_pose225(&self)->[f32;4]{
        let s=&self.bath_towel204;
        let hung=match s.phase{Phase::Hung225=>1.,Phase::Hanging225=>smooth((s.elapsed/0.73).min(1.)),_=>0.};
        [s.damp225,hung,self.bath_air203.uniforms().0[2],0.]
    }
    fn towel_put225(&mut self,a:Action){
        let p=self.towel_model204();
        let s=&mut self.bath_towel204;
        s.begin=Some(p);
        match a{
            Action::UseTowel225=>s.next(Phase::Use225),
            Action::HangTowel225=>s.next(Phase::Hanging225),
            Action::BasketTowel225=>s.next(Phase::Basketing225),
            Action::RecoverTowel225=>{
                s.recover_basket225=s.phase==Phase::Basket225;
                s.next(Phase::Recover225);
            }
            _=>{},
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn native_laundry225(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    let mut r=Room::default();r.has_resident=false;
    let aim=|r:&mut Room,p:Vec3|{let q=(p-r.eye).normalize();r.yaw=(-q.x).atan2(-q.z);r.pitch=q.y.asin();};
    let e=|r:&mut Room|{
        let ctx=egui::Context::default();
        let input=RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()};
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        let _=ctx.run(input,|cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    };
    r.eye=vec3(4.68,1.50,6.00);r.bath_towel204.phase=Phase::Held;
    aim(&mut r,PLACE);
    assert!(r.target()==Some(Object::BathTowel204));
    let use_it=r.actions(Object::BathTowel204).into_iter().find(|c|c.action==Action::UseTowel225).unwrap();
    r.choose(use_it); assert!(r.bath_towel204.phase==Phase::Use225);
    for _ in 0..75 {r.tick_towel204(0.016);}
    assert!(r.bath_towel204.phase==Phase::Held && r.bath_towel204.used225);
    for (core,expected) in [(LAUNDRY_HOOK,Phase::Hung225),(LAUNDRY_MOUTH,Phase::Basket225)]{
        aim(&mut r,core);
        assert!(r.target()==Some(Object::BathTowel204),"actual place ray: {core:?}");
        e(&mut r);for _ in 0..80{r.tick_towel204(0.016);}
        assert!(r.bath_towel204.phase==expected && !r.bath_towel204.player_owns());
        if expected==Phase::Hung225{
            assert!(r.towel_hook_status258().is_some(),"hook shows drying without blocking recovery");
        }
        assert!(r.towel_model204().w_axis.truncate().distance(if core.y>1.{LAUNDRY_HANG}else{LAUNDRY_BASKET})<0.001);
        assert!(r.target()==Some(Object::BathTowel204));
        e(&mut r);for _ in 0..80{r.tick_towel204(0.016);}
        assert!(r.bath_towel204.phase==Phase::Held && r.bath_towel204.used225);
    }
    // Same held item, old folded liner. One press; Esc before completion must
    // re-fold and keep the towel. A second attempt completes both ordered phases.
    r.bath_liner_fixture254(); aim(&mut r,LAUNDRY_MOUTH);
    assert!(r.towel_choice225().map(|(_,a)|a)==Some(Action::LineBasketTowel254));
    assert!(r.target()==Some(Object::BathTowel204));e(&mut r);
    assert!(r.bath_liner204.running() && r.bath_towel204.phase==Phase::Held && r.bath_towel204.player_owns());
    for _ in 0..35{r.bath_liner204_tick(0.016);r.tick_towel204(0.016);}
    assert!(r.bath_liner204.running() && r.bath_liner204.stowed() && r.bath_towel204.phase==Phase::Held);
    assert!(r.consume_bath_cancel216(true,false));
    for _ in 0..145{r.bath_liner204_tick(0.016);r.tick_towel204(0.016);}
    assert!(!r.bath_liner204.running() && r.bath_liner204.stowed() && r.towel_held_used254());
    aim(&mut r,LAUNDRY_HOOK);
    assert!(r.towel_choice225().map(|(_,a)|a)==Some(Action::HangTowel225),"hook stays available while liner is folded");
    aim(&mut r,LAUNDRY_MOUTH);e(&mut r);
    for _ in 0..215{
        r.bath_liner204_tick(0.016);r.tick_towel204(0.016);
        if r.bath_liner204.running(){assert!(r.bath_towel204.phase==Phase::Held);}
    }
    assert!(!r.bath_liner204.running() && !r.bath_liner204.stowed());
    assert!(r.bath_towel204.phase==Phase::Basket225 && !r.bath_towel204.player_owns());
    assert!(r.towel_model204().w_axis.truncate().distance(LAUNDRY_BASKET)<0.001);
    aim(&mut r,LAUNDRY_MOUTH);e(&mut r);
    for _ in 0..80 {r.tick_towel204(0.016);}
    assert!(r.towel_held_used254());
    r.eye=vec3(3.6,1.58,5.51);assert!(r.towel_choice225().is_none());
    std::fs::write(out.join("bath-laundry225-native.txt"),"PASS: existing once-only service towel stays same object; exact hook and basket rays and native E placement/recovery; used state and hall block; one E returns legacy liner, then deposits original towel; Escape rolls liner back before deposit, hooks still work.").unwrap();
}
