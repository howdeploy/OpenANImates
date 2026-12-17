//! Agent actions have their own schedule. They never impersonate a player
//! key press or enter the real-desktop, media or player camera controls.
use super::{Object,Quat,Room,Vec3,DESK,TABLE,BED,WALL_SWITCH,WINDOW,SPEAKER,TOWER,
    CLOSET,BAGS,render,navigation::Floor,smooth,vec3};
use super::super::rig::RoomMotion;
use crate::dsh::apartment::{Action as Intent,Command,Decision};
use serde_json::{Value,json};
use std::f32::consts::TAU;

struct Node {
    id:&'static str,
    object:Option<Object>,
    point:Vec3,
    state:Value,
    actions:Vec<Intent>,
}

struct Task {
    object:Object,
    intent:Intent,
    elapsed:f32,
}

pub(super) struct Life {
    task:Option<Task>,
    pending:Option<Decision>,
    next:f32,
    next_model:f32,
    routine:usize,
    last:Option<Command>,
    blocked:bool,
    autonomous:bool,
    unavailable:bool,
}

impl Default for Life {
    fn default() -> Self {
        Self { task:None,pending:None,next:7.,next_model:0.,routine:0,last:None,
            blocked:false,autonomous:false,unavailable:false }
    }
}

impl Life {
    pub fn suspend(&mut self) {
        self.pending=None;
        self.next=7.;
    }

    pub fn holds_position(&self)->bool { self.task.is_some() || self.pending.is_some() }
    pub fn can_ask(&self)->bool {self.autonomous}

    pub fn local_routine(&self)->bool { !self.autonomous || self.unavailable }

    pub fn blocked(&mut self) {
        self.task=None;
        self.blocked=true;
    }

    pub fn reserved(&self,obj:Object)->bool {
        self.task.as_ref().is_some_and(|t| {
            t.object==obj || obj==Object::Resident || matches!((obj,t.object),
                (Object::Window(_)|Object::Curtain,Object::Window(_)|Object::Curtain))
        })
    }

    pub fn awaiting_move(&self)->bool { self.pending.as_ref().is_some_and(|p| p.chess) }
}

fn position(p:Vec3) -> [f32;3] { p.to_array().map(|n| (n*100.).round()/100.) }

impl Room {
    fn apartment_objects(&self) -> Vec<Node> {
        use Intent::*;
        let r=&self.resident;
        let free=self.can_lift && !self.interactions.reserved()
            && self.carry.is_none() && !self.holding() && self.apartment.task.is_none()
            && self.drink.service.is_none() && self.motion.is_none() && self.wheel.is_none()
            && self.pointer.looking() && !self.displays.choosing() && !self.panel_open()
            && !self.task_lamp.dragging && !self.chess.viewing() && !self.stand_requested;
        let standing=free && !r.resting && r.rest.is_none() && r.bed==0. && r.bag.is_none() && self.recline==0.;
        let mut nodes=Vec::with_capacity(32);
        let mut add=|id:&'static str,object:Option<Object>,point:Vec3,state:Value,extra:&[Intent]| {
            let mut actions=Vec::new();
            if standing {
                if id=="room" { actions.push(Wait); }
                else {
                    actions.push(Look);
                    if !matches!(object,None|Some(Object::Kit(_)|Object::Remote|Object::Mug|Object::Book(_))) {
                        actions.push(Walk);
                    }
                    for &intent in extra {
                        if matches!(intent,Open|Close|On|Off) && !self.can_serve { continue; }
                        if matches!(object,Some(Object::Window(_))) && self.curtain>0.01 { continue; }
                        if intent==Rest && self.seat==Some(Object::Bed) { continue; }
                        actions.push(intent);
                    }
                }
            } else if free && id=="bed" && r.resting { actions.push(Rise); }
            if id=="chess" && self.chess.agent_turn() { actions.push(Play); }
            #[cfg(all(windows,feature="vr"))]
            let point=if let Some(obj)=object.filter(|&o|self.vr_displaced(o)){
                actions.retain(|a|matches!(a,Look));
                self.vr_loose_location(obj,point)
            }else{point};
            nodes.push(Node { id,object,point,state,actions });
        };
        add("room",None,Vec3::ZERO,Value::Null,&[]);
        add("player",None,self.eye,json!({"seated":self.seat.is_some(),"lying":self.recline>0.}),&[]);
        for slot in super::furniture::SLOTS.iter().filter(|s|s.centre.z>3.) {
            let state=match slot.object {
                Object::Sofa=>json!({"occupied":self.seat==Some(Object::Sofa),"blanket":self.home.level,
                    "agent":r.rest.is_some_and(|s|s.sofa() && s.progress>0.),
                    "agent_blanket":r.rest.is_some_and(|s|s.covered)}),
                Object::DiningChair(i)=>json!({"occupied":self.dining_seat()==Some(i),"pulled":self.dining[i]>0.5}),
                Object::Bath=>json!({"player":self.seat==Some(Object::Bath),"ducks":self.water.ducks,
                    "agent":r.rest.is_some_and(|s|s.bath() && s.progress>0.)}),
                Object::Toilet=>json!({"occupied":self.seat==Some(Object::Toilet)}),
                Object::Television=>json!({"playing":self.tv.playing()}),
                Object::Console=>json!({"games":0}),
                _=>Value::Null,
            };
            add(slot.id,Some(slot.object),slot.volume(self).1,state,&[]);
        }
        for (i,id) in ["bedroom_door","bathroom_door"].into_iter().enumerate() {
            add(id,Some(Object::Door(i)),self.home.handle(i,r.position),
                json!({"open":self.home.open[i],"sliding":true}),&[]);
        }
        add("entrance",Some(Object::Entrance),vec3(5.038,1.17,4.231),json!({"locked":true}),&[]);
        add("desk",Some(Object::Desk),DESK,Value::Null,&[]);
        add("chair",Some(Object::Chair),self.chair_pos(),json!({"occupied":self.seat==Some(Object::Chair),"pulled":self.pulled}),&[]);
        for i in 0..2 {
            add(["monitor_left","monitor_right"][i],Some(Object::Monitor(i)),
                vec3(if i==0 {-0.42} else {0.42},1.225,-2.63),json!({"on":self.displays.active(i)}),&[]);
            add(["beanbag_corner","beanbag"][i],Some(Object::Beanbag(i)),BAGS[i]+Vec3::Y*0.3,
                json!({"occupied":self.seat==Some(Object::Beanbag(i)) || r.bag==Some(i),
                    "agent":r.bag==Some(i) && r.sit>=1.}),&[]);
            add(["book_lower","book_upper"][i],Some(Object::Book(i)),Self::book_at(i),Value::Null,&[]);
        }
        add("pc",Some(Object::Tower),TOWER,json!({"on":self.displays.powered()}),&[]);
        add("speaker",Some(Object::Speaker),SPEAKER,json!({"playing":self.speaker.playing()}),&[]);
        add("lamp",Some(Object::Lamp),vec3(-0.91,0.823,-2.31),json!({"on":self.lamp}),
            &[if self.lamp { Off } else { On }]);
        add("ceiling",Some(Object::CeilingSwitch),WALL_SWITCH,json!({"on":self.ceiling}),
            &[if self.ceiling { Off } else { On }]);
        for (i,(at,_)) in super::home::SWITCHES.into_iter().enumerate() {
            let on=self.home.lights[i];
            add(["living_light","kitchen_light","entry_light","bath_light"][i],Some(Object::Light(i)),
                at,json!({"on":on}),&[if on { Off } else { On }]);
        }
        // The near rail has a clear approach. The floor plant borders the far jamb.
        let sash=usize::from(self.sash<=0.);
        add("window",Some(Object::Window(sash)),self.window_grip(sash),json!({"open":self.sash!=0.}),
            &[if self.sash==0. { Open } else { Close }]);
        add("curtains",Some(Object::Curtain),WINDOW,json!({"closed":self.closed}),
            &[if self.closed { Open } else { Close }]);
        let closed=self.home.curtain>=0.5;
        add("living_curtains",Some(Object::HallCurtain),self.home.curtain_grip(-0.88),
            json!({"closed":closed}),&[if closed { Open } else { Close }]);
        add("bed",Some(Object::Bed),BED,json!({"player":self.on_bed && self.seat.is_some(),"agent":r.bed>0.}),
            &[Rest]);
        add("bed_cabinet",Some(Object::BedCabinet),vec3(-2.65,1.318,2.31),Value::Null,&[]);
        add("coffee_table",Some(Object::CoffeeTable),TABLE,Value::Null,&[]);
        add("wardrobe",Some(Object::Closet),CLOSET,json!({"open":self.closet_open}),&[]);
        for i in 0..3 {
            add(["drawer_bottom","drawer_middle","drawer_top"][i],Some(Object::Drawer(i)),self.drawer(i),
                json!({"open":self.drawers[i]>0.}),&[]);
            let location=if self.game_box==Some(i) { "coffee_table" } else { "shelf" };
            add(["cards","colour_cards","chess"][i],Some(Object::Game(i)),self.game_pose(i).w_axis.truncate(),
                json!({"location":location}),&[]);
            add(["ashtray","lighter","pack"][i],Some(Object::Kit(i)),self.kit_at(i,self.kit.out[i]),
                json!({"location":if self.kit.out[i] { "desk" } else { "drawer_bottom" }}),&[]);
        }
        add("remote",Some(Object::Remote),self.remote_pose().w_axis.truncate(),
            json!({"location":if self.remote.held { "hand" } else { self.remote.place.name() },
                "lighting":self.remote.strip_state()}),&[]);
        let mug=self.mug_state();
        let mut offer=Vec::new();
        if let Some(available)=mug["available"].as_array() {
            if available.iter().any(|v| v=="tea") { offer.push(ServeTea); }
            if available.iter().any(|v| v=="coffee") { offer.push(ServeCoffee); }
        }
        add("mug",Some(Object::Mug),self.cup(),mug,&offer);
        #[cfg(windows)]
        if free {
            if standing && self.room_can_lounge(){
                nodes.push(Node{id:"bed_lounge",object:Some(Object::Bed),point:BED,
                    state:json!({"pose":"rest on side, facing into the bedroom"}),actions:vec![Rest]});
            }
            if let Some(texting)=self.room_text_target(standing) {
                nodes.push(Node{id:"phone_chat",object:None,point:r.position,state:json!({"texting":texting,"pose":"pretend to text on own phone"}),
                    actions:vec![if texting {Rise}else{Rest}]});
            }
            if let Some((point,leaning))=self.room_wall_target(standing) {
                nodes.push(Node{id:"living_wall",object:None,point,state:json!({"leaning":leaning,"pose":"lean against wall"}),
                    actions:vec![if leaning {Rise}else{Rest}]});
            }
            for (id,object,point) in self.room_rest_places(){
                let sitting=r.rest.is_some_and(|s|s.solo.is_some_and(|(o,_)|o==object));
                if sitting || (standing && self.room_can_sit(object)) {
                    nodes.push(Node{id,object:Some(object),point,state:json!({"seated":sitting,"pose":"sit on edge"}),
                        actions:vec![if sitting {Rise}else{Rest}]});
                }
            }
        }
        nodes
    }

    fn apartment_snapshot(&self)->Value {
        let objects:Vec<_>=self.apartment_objects().into_iter().map(|n| json!({
            "id":n.id,"xyz":position(n.point),"zone":super::home::zone(n.point),
            "kind":super::furniture::SLOTS.iter().find(|f| f.id==n.id).map_or(n.id,|f|f.kind),
            "state":n.state,"actions":n.actions
        })).collect();
        let r=&self.resident;
        let activity=if self.interactions.running() {"scene"} else if self.carry.is_some() { "carried" } else if self.drink.service.is_some() { "serving" }
            else if self.chess.viewing() { "chess" } else if r.walking() { "walking" }
            else if self.apartment.task.is_some() { "interacting" }
            else if r.rest.is_some_and(|s|s.bath() && s.progress>0.) { "bathing" }
            else if r.bed>0. || r.rest.is_some_and(|s|s.progress>0.) { "resting" }
            else if self.holding() { "contact" } else { "idle" };
        json!({"room":"studio","recent_interaction":self.room_observation(),"coordinates":"xyz metres, y up",
            "hour":self.settings.hour.unwrap_or_else(render::hour).floor() as u8,
            "mode":if self.apartment.autonomous { "autonomous" } else { "scripted" },
            "agent":{"xyz":position(r.centre()),"zone":super::home::zone(r.centre()),"activity":activity,"last_request":self.apartment.last,
                "approach_blocked":self.apartment.blocked},
            "objects":objects,"chess":self.chess.snapshot(),"interactions":self.scene_snapshot()})
    }

    pub(in crate::ui) fn apartment_tool(&mut self,command:Option<&Command>)->Result<Value,String> {
        let Some(command)=command else { return Ok(self.apartment_snapshot()); };
        self.apartment.pending=None;
        self.issue(command)
    }

    fn issue(&mut self,command:&Command)->Result<Value,String> {
        use Intent::*;
        if matches!(command.action,OfferInteraction|AcceptInteraction|DeclineInteraction|TransitionInteraction|EndInteraction) {
            return self.scene_intent(command);
        }
        if self.interactions.reserved() {return Err("Interaction in progress".into());}
        let node=self.apartment_objects().into_iter().find(|item| item.id==command.target)
            .ok_or("Unknown apartment target")?;
        if !node.actions.contains(&command.action) {
            return Err("Action unavailable. Refresh apartment_state before retrying.".into());
        }
        let mut pending=false;
        match command.action {
            OfferInteraction|AcceptInteraction|DeclineInteraction|TransitionInteraction|EndInteraction=>
                return Err("Invalid scene command".into()),
            Wait=>self.resident.watch(None,7.),
            Look=>self.resident.watch(Some(node.point),4.5),
            #[cfg(windows)]
            Rest if node.id=="bed_lounge"=>{self.room_start_lounge()?;pending=true;}
            #[cfg(windows)]
            Rest|Rise if node.id=="phone_chat"=>{
                self.room_set_texting(command.action==Rest)?;
                pending=true;
            }
            #[cfg(windows)]
            Rest|Rise if node.id=="living_wall"=>{
                if command.action==Rise {self.room_release_wall();}else{self.room_start_wall(node.point)?;}
                pending=true;
            }
            #[cfg(windows)]
            Rest|Rise if matches!(node.id,"sofa_edge"|"bed_edge")=>{
                if command.action==Rise {self.release_rest();}
                else {self.room_start_sit(node.object.ok_or("Missing seat")?,node.point)?;}
                pending=true;
            }
            Rest|Rise=>{
                self.resident.resting=command.action==Rest;
                self.resident.redirect();
                pending=true;
            }
            ServeTea|ServeCoffee=>{ self.request_drink(command.action==ServeTea)?; pending=true; }
            Play=>{
                if !command.uci.as_deref().is_some_and(|s| self.chess.reply(s)) {
                    return Err("Illegal or stale black move".into());
                }
            }
            Walk|Open|Close|On|Off=>{
                let object=node.object.ok_or("Missing fixture")?;
                let using=command.action!=Walk;
                let target=match object {
                    Object::Game(i)=>if self.game_box==Some(i) { TABLE } else { vec3(2.46,1.92,-1.105) },
                    Object::Window(i) if using=>Self::window_midpoint(i),
                    Object::Curtain if using=>vec3(-2.659,1.31,-1.13),
                    _=>node.point,
                };
                let floor=Floor::new(self);
                let centre=vec3(target.x,0.,target.z);
                let mut stops=match object {
                    Object::Sofa=>[6.496,7.45,8.404].map(|z|vec3(2.,0.,z)).to_vec(),
                    Object::Television|Object::Console=>[6.48,7.45,8.42].map(|z|vec3(2.84,0.,z)).to_vec(),
                    Object::Workbench=>vec![vec3(-2.51,0.,8.35),vec3(-1.95,0.,8.35)],
                    Object::Kitchen=>vec![vec3(-2.652,0.,6.32),vec3(-2.652,0.,7.14)],
                    Object::Lamp if using=>vec![vec3(-0.95,0.,-1.68),vec3(-1.11,0.,-1.65)],
                    Object::Window(1) if using=>vec![vec3(-2.36,0.,-1.12),vec3(-2.31,0.,-1.21)],
                    Object::Window(_) if using=>vec![vec3(-2.49,0.,-1.89),vec3(-2.43,0.,-1.83)],
                    Object::Curtain if using=>vec![vec3(-2.27,0.,-1.12),vec3(-2.21,0.,-1.16)],
                    Object::HallCurtain if using=>vec![vec3(-0.88,0.,8.99),vec3(-0.75,0.,9.03)],
                    Object::CeilingSwitch if using=>vec![centre+vec3(0.13,0.,-0.465),centre+vec3(0.,0.,-0.54)],
                    Object::Light(i) if using=>{
                        let n=super::home::SWITCHES[i].1;
                        let at=centre+n*0.51;
                        vec![at,at+n.cross(Vec3::Y)*0.14,at-n.cross(Vec3::Y)*0.14]
                    }
                    _=>[0.66,0.92,1.17].into_iter().flat_map(|radius| (0..20).map(move |k| {
                        let angle=k as f32*TAU/20.;
                        centre+vec3(angle.cos(),0.,angle.sin())*radius
                    })).collect(),
                };
                if !matches!(object,Object::Door(_)) {
                    stops.retain(|p|super::home::zone(*p)==super::home::zone(target));
                }
                let path=floor.route(self.resident.position,&stops).ok_or("The approach is blocked")?;
                self.resident.approach(target,path,self.settings.agent_stride_m);
                if using {
                    if let Some(a)=&self.audio { a.prepare(object); }
                    self.apartment.task=Some(Task {object,intent:command.action,elapsed:0.});
                }
                pending=true;
            }
        }
        self.apartment.next=18.;
        self.apartment.blocked=false;
        self.apartment.last=Some(command.clone());
        Ok(json!({"accepted":true,"pending":pending,"action":command.action,"target":node.id}))
    }

    fn run_routine(&mut self) {
        let count=self.settings.agent_routine.len();
        self.apartment.next=18.;
        for _ in 0..count {
            let i=self.apartment.routine%count;
            self.apartment.routine=(i+1)%count;
            let command=self.settings.agent_routine[i].clone();
            if self.issue(&command).is_ok() { break; }
        }
    }

    pub(in crate::ui) fn plan_apartment(&mut self,dt:f32,free:bool,ready:bool,
        enabled:bool,harness:&str,model:&str,chat:&crate::chat::Chat) {
        let autonomous=enabled && harness=="dsh" && chat.dsh.stock() && !model.trim().is_empty();
        let chess=self.chess.agent_turn();
        #[cfg(windows)]
        let free=free && !self.room_meditating();
        let can_plan=free && ready && !chat.busy() && self.carry.is_none() && self.drink.service.is_none() && self.resident.rest.is_none()
            && self.apartment.task.is_none() && self.pointer.looking() && !self.displays.choosing()
            && !self.panel_open() && self.motion.is_none() && self.wheel.is_none() && !self.task_lamp.dragging
            && !self.busy_hand() && self.airtime==0. && self.recline==0. && !self.invite;
        #[cfg(windows)]
        {
            self.room_quiet_tick(can_plan && !chess && !self.chess.viewing() && !self.interactions.reserved(),dt);
        }
        if self.apartment.autonomous!=autonomous {
            self.apartment.autonomous=autonomous;
            self.apartment.pending=None;
            self.apartment.next=4.;
            self.apartment.unavailable=false;
        }
        self.apartment.next_model=(self.apartment.next_model-dt).max(0.);
        if self.interactions.reserved() {
            if self.awaiting_agent() && autonomous && free && !chat.busy() && self.wheel.is_none() {
                if let Some(pending)=&self.apartment.pending {
                    if let Some(result)=pending.poll() {
                        self.apartment.pending=None;
                        if !result.filter(|c|matches!(c.action,Intent::AcceptInteraction|Intent::DeclineInteraction))
                            .is_some_and(|c|self.scene_intent(&c).is_ok()) {
                            self.stop_scene();
                            self.notice(if super::russian() {"Нет ответа DSH"} else {"No reply from DSH"}.into());
                        }
                    }
                } else {
                    self.apartment.pending=Decision::start(chat.dsh.clone(),model.into(),
                        json!({"interactions":self.scene_snapshot()}),false);
                    if self.apartment.pending.is_none() {self.stop_scene();}
                }
            }
            return;
        }
        if !can_plan || (self.chess.viewing() && !chess) {
            self.apartment.pending=None;
            return;
        }
        if let Some(pending)=&self.apartment.pending {
            if pending.chess!=chess { self.apartment.pending=None; return; }
            let Some(answer)=pending.poll() else { return; };
            self.apartment.pending=None;
            let acted=answer.filter(|c| (c.action==Intent::Play)==chess)
                .is_some_and(|c| self.issue(&c).is_ok());
            if !acted && !self.apartment.unavailable {
                self.notice(if super::russian() { "Нет доступного решения DSH. Продолжаю по сценарию." }
                    else { "No usable DSH decision. Continuing with local scripts." }.into());
            }
            self.apartment.unavailable=!acted;
            if !acted && !chess { self.run_routine(); }
            return;
        }
        if chess {
            if autonomous && !self.chess.requested {
                self.chess.requested=true;
                self.apartment.pending=Decision::start(chat.dsh.clone(),model.into(),self.chess.snapshot(),true);
            }
            return;
        }
        self.apartment.next-=dt;
        if self.apartment.next>0. || self.resident.walking() || self.resident.focused()
            || (self.resident.bed>0. && self.resident.bed<1.) { return; }
        if autonomous && self.apartment.next_model<=0. {
            self.apartment.next_model=45.;
            let snapshot=self.apartment_snapshot();
            self.apartment.pending=Decision::start(chat.dsh.clone(),model.into(),snapshot,false);
            if self.apartment.pending.is_some() { return; }
            self.apartment.unavailable=true;
        }
        if self.apartment.local_routine() {
            #[cfg(windows)]
            if self.room_due_rest(){
                if self.room_try_lounge() && self.issue(&Command{action:Intent::Rest,target:"bed_lounge".into(),uci:None}).is_ok(){return;}
                if self.room_phone_next() && self.issue(&Command{action:Intent::Rest,target:"phone_chat".into(),uci:None}).is_ok(){return;}
                if self.room_wall_next() && self.issue(&Command{action:Intent::Rest,target:"living_wall".into(),uci:None}).is_ok(){return;}
                for (id,_,_) in self.room_rest_places(){
                    if self.issue(&Command{action:Intent::Rest,target:id.into(),uci:None}).is_ok(){return;}
                }
            }
            self.run_routine();
        }
    }

    // Independent of the player's Motion. An accepted order must reach its
    // stop, turn to the control, then cross the actual contact frame.
    pub(super) fn use_fixture(&mut self,dt:f32,pose:&mut RoomMotion) {
        let Some(mut task)=self.apartment.task.take() else { return; };
        if task.elapsed==0. {
            if !self.resident.focused() || self.drink.service.is_some() { return; }
            if !self.resident.facing_target() || dt==0. {
                self.apartment.task=Some(task);
                return;
            }
        }
        let opening=matches!(task.intent,Intent::Open|Intent::On);
        let (end,press)=match task.object {
            Object::Window(_)=>(1.79,false),
            Object::Curtain|Object::HallCurtain=>(1.83,false),
            _=>(0.87,true),
        };
        let prev=task.elapsed;
        task.elapsed=(prev+dt).min(end);
        let t=task.elapsed;
        let grip=match task.object {
            Object::Window(i)=>{
                self.handle_window(i,opening,prev,t,end);
                self.window_grip(i)
            }
            Object::HallCurtain=>{
                if prev<0.25 && t>=0.25 {
                    if let Some(a)=&self.audio {
                        a.play(if opening { "CurtainOpen" } else { "CurtainClose" },self.home.curtain_grip(-0.88));
                    }
                }
                let f=smooth(((t-0.25)/(end-0.50)).clamp(0.,1.));
                self.home.curtain=if opening { 1.-f } else { f };
                self.home.curtain_grip(-0.88)
            }
            Object::Curtain=>{
                if prev<0.25 && t>=0.25 {
                    if let Some(a)=&self.audio { a.play(if opening { "CurtainOpen" } else { "CurtainClose" },WINDOW); }
                }
                let f=smooth(((t-0.25)/(end-0.50)).clamp(0.,1.));
                self.curtain=if opening { 1.-f } else { f };
                if t>=end { self.closed=!opening; }
                vec3(-2.659,1.31,-1.6+0.913-0.887*self.curtain)
            }
            Object::Lamp|Object::CeilingSwitch|Object::Light(_)=>{
                let (at,state)=match task.object {
                    Object::Light(i)=>(super::home::SWITCHES[i].0,&mut self.home.lights[i]),
                    Object::CeilingSwitch=>(WALL_SWITCH,&mut self.ceiling),
                    _=>(vec3(-0.91,0.818,-2.31),&mut self.lamp),
                };
                if prev<0.435 && t>=0.435 {
                    *state=opening;
                    if let Some(a)=&self.audio { a.play(super::home::switch_cue(task.object,opening),at); }
                }
                at
            }
            _=>return,
        };
        let reach=if press { 0.39 } else { 0.25 };
        let amount=smooth((t.min(end-t)/reach).clamp(0.,1.));
        let target=Quat::from_rotation_y(-self.resident.yaw)*(grip-self.resident.position);
        pose.fixture=Some((target,amount,press));
        if t<end { self.apartment.task=Some(task); }
        else { self.resident.watch(Some(grip),2.6); }
    }
}
