//! Metres and seconds. The surface is a plane in the tapered cup, described
//! by its centre height and two slopes. Only the shader draws the meniscus.
use super::{Action, HandSide, Mat4, Model, Object, Quat, Room, Vec3, placement::Surface, russian, smooth, vec3};
use glam::Vec2;
use super::super::rig::KettleGrip;
use std::f32::consts::PI;

pub(super) struct Mug {
    pub hand: HandSide,
    pub handle_side: HandSide,
    rest_yaw: f32,
    last_sip: Option<HandSide>,
    pub held: bool,
    pub place: Surface,
    pub level: f32,
    pub before_sip: f32,
    pub tea: bool,
    ink120:u8, // 0: legacy coffee/tea; 3: latte; 4..=7: smoothie's authored fruit
    pub service: Option<Service>,
    pub aligned: bool,
    last: Option<Vec3>,
    velocity: Vec3,
    tilt: Vec2,
    angular: Vec2,
}

impl Default for Mug {
    fn default() -> Self {
        Self { hand:HandSide::Right, handle_side:HandSide::Right, rest_yaw:0., last_sip:None,
            held:false, place:Surface::Desk, level:1., before_sip:1., tea:false, ink120:0, service:None,
            aligned:false, last:None, velocity:Vec3::ZERO, tilt:Vec2::ZERO, angular:Vec2::ZERO }
    }
}

#[derive(Clone,Copy)]
pub(super) struct Service {
    pub tea: bool,
    pub age: f32,
    pub pour: f32,
    pub start: f32,
    pub initial: f32,
}

impl Service {
    pub fn blend(self) -> f32 {
        smooth((self.age/0.48).min(1.))*smooth(((3.32-self.pour)/0.42).clamp(0.,1.))
    }

    fn tip(self) -> f32 {
        smooth(((self.pour-0.31)/0.55).clamp(0.,1.))*smooth(((2.91-self.pour)/0.43).clamp(0.,1.))
    }
}

const SPOUT: Vec3=vec3(0.,0.195,-0.114);
const HANDLE: Vec3=vec3(0.,0.106,0.121);
const RADIUS:f32=0.049;
const BASE:f32= -0.051;
const LIP:f32=0.057;
#[derive(Clone,Copy)]
pub(super) enum MugSource120{Espresso,Latte,Smoothie(u8)}
impl MugSource120{
    fn ink(self)->u8{match self{Self::Espresso=>1,Self::Latte=>3,Self::Smoothie(fruit)=>4+fruit.min(3)}}
    fn level(self)->f32{match self{Self::Espresso=>0.20,Self::Latte|Self::Smoothie(_)=>0.60}}
}
const CAFE_PIVOT120:Vec3=vec3(-3.405,1.01,4.94);
const CAFE_LIP120:Vec3=vec3(-0.044,0.051,0.);

// Integrate the wetted portion of 16 chords across the cylindrical bore.
// At the last sip the lower end of the plane intersects the bottom.
fn depth_at_rim(slope:f32) -> f32 {
    let (mut sum,mut area)=(0.,0.);
    for i in 0..16 {
        let t=(i as f32+0.5)/8.-1.;
        let w=(1.-t*t).sqrt();
        sum+=w*(LIP-BASE-RADIUS*slope*(1.-t)).max(0.);
        area+=w;
    }
    sum/area
}

// Blender jar tag-8 outer rim vertex in Room121 KitchenAppliances GLB.
// Use the downhill edge for mug pours; legacy direct sip keeps Tool::lip.
const BLENDER_RIM122:Vec3=vec3(-3.649,1.194,6.165);

impl Room {
    // Transfer one ready serving, without replacing the physical mug or
    // touching any of its 111 landing sockets. Both UI and commit share guard.
    pub(super) fn can_transfer_tea115(&self, i:usize)->bool {
        (4..=5).contains(&i) && self.drink.held && self.drink.level<=0.001
            && self.drink.service.is_none() && !self.apartment.reserved(Object::Mug)
            && self.seat.is_none() && self.flight.is_none() && self.airtime<=0.
            && !self.phone.held && !self.remote.held && self.water.held.is_none()
            && self.kitchen.stock.held.is_none() && self.kitchen.beverages.held.is_none()
            && self.kitchen.beverages.flavor_hand.is_none() && !self.meal_hands_busy()
            && self.motion.as_ref().is_none_or(|m| m.object==Object::Tea(i) && m.action==Action::Inspect)
            && self.kitchen.brew==0. && self.kitchen.cups[i-4]
            && self.eye.distance(super::kitchen::tea_point(i))<=1.35
    }

    pub(super) fn transfer_tea115(&mut self, i:usize)->bool {
        if !self.can_transfer_tea115(i){return false;}
        self.kitchen.cups[i-4]=false;
        // A small tea bowl is a 75 mL serving, not a full 300 mL mug.
        self.drink.level=0.25;
        self.drink.before_sip=self.drink.level;
        self.drink.tea=true;
        self.drink.ink120=0;
        true
    }

    pub(super) fn mug_transfer_target120(obj:Object)->bool{
        matches!(obj,Object::Station(super::galley::MACHINE)|Object::Appliance(super::appliances::Tool::Blender))
    }
    pub(super) fn mug_source120(&self,obj:Object)->Option<MugSource120>{
        if !Self::mug_transfer_target120(obj) || !self.drink.held || self.drink.level>0.001
            || self.drink.service.is_some() || self.kitchen.session.is_some()
            || self.apartment.reserved(Object::Mug) || self.apartment.reserved(obj)
            || self.seat.is_some() || self.flight.is_some() || self.airtime>0.
            || self.phone.held || self.remote.held || self.water.held.is_some()
            || self.kitchen.stock.held.is_some() || self.kitchen.beverages.held.is_some()
            || self.kitchen.beverages.flavor_hand.is_some() || self.meal_hands_busy()
            || self.kitchen.carrying() || self.carry.is_some() || self.interactions.reserved()
            || self.motion.as_ref().is_some_and(|m|m.object!=obj || m.action!=Action::Inspect){return None;}
        let g=&self.kitchen.galley;
        match obj{
            Object::Station(super::galley::MACHINE) if g.coffee>=5. &&
                self.eye.distance(g.point(super::galley::MACHINE))<=1.35=>
                Some(if g.latte{MugSource120::Latte}else{MugSource120::Espresso}),
            Object::Appliance(tool) if g.appliances.ready(tool) && self.eye.distance(tool.control())<=1.35=>
                Some(MugSource120::Smoothie(g.appliances.fruit112)),
            _=>None,
        }
    }
    pub(super) fn mug_transfer_progress120(&self)->Option<(MugSource120,f32,f32,f32,f32)>{
        let m=self.motion.as_ref()?;
        if m.action!=Action::Inspect{return None;}
        let source=self.mug_source120(m.object)?;
        let u=(m.time/m.duration).clamp(0.,1.);
        let lift=smooth(((u-0.12)/0.27).clamp(0.,1.))*(1.-smooth(((u-0.76)/0.24).clamp(0.,1.)));
        let tip=smooth(((u-0.32)/0.10).clamp(0.,1.))*(1.-smooth(((u-0.72)/0.16).clamp(0.,1.)));
        let drain=smooth(((u-0.43)/0.28).clamp(0.,1.));
        let flow=smooth(((u-0.43)/0.06).clamp(0.,1.))*(1.-smooth(((u-0.65)/0.06).clamp(0.,1.)));
        Some((source,lift,tip,drain,flow))
    }
    pub(super) fn mug_transfer_pose120(&self)->([f32;4],Mat4){
        let Some((source,lift,tip,drain,flow))=self.mug_transfer_progress120() else{return ([0.;4],Mat4::IDENTITY);};
        let blender=super::appliances::Tool::Blender;
        let (pivot,rest,lip,roll)=match source{
            MugSource120::Smoothie(_)=>(blender.pivot(),blender.pivot()+blender.offset(),BLENDER_RIM122-blender.pivot(),-1.10),
            _=>(CAFE_PIVOT120,CAFE_PIVOT120,CAFE_LIP120,1.20),
        };
        let tilt=Quat::from_rotation_y(self.yaw)*Quat::from_rotation_z(roll*tip);
        let rot=Quat::IDENTITY.slerp(tilt,lift);
        let nozzle=self.cup_pose().transform_point3(Vec3::Y*0.138);
        let p=rest.lerp(nozzle-rot*lip,lift)+Vec3::Y*(0.050*(PI*lift).sin());
        let matrix=Mat4::from_rotation_translation(rot,p)*Mat4::from_translation(-pivot);
        ([source.ink() as f32,drain,flow,lift],matrix)
    }
    pub(super) fn finish_mug_transfer120(&mut self,obj:Object)->bool{
        let Some(source)=self.mug_source120(obj) else{return false;};
        let g=&mut self.kitchen.galley;
        match source{
            MugSource120::Espresso|MugSource120::Latte=>{
                g.coffee=0.;g.latte_art=0;g.latte_trace=0.;
            }
            MugSource120::Smoothie(_)=>g.appliances.consume_blend120(),
        }
        g.dirty=(g.dirty+1).min(3);
        self.drink.level=source.level();self.drink.before_sip=self.drink.level;
        self.drink.tea=false;self.drink.ink120=source.ink();
        self.notice(self.mug_title());
        true
    }

    #[cfg(feature="room-dev")]
    pub(super) fn qa_tea_mug115(){
        let mut r=Self::default();
        let i=4;
        r.eye=super::kitchen::tea_point(i)+Vec3::Y*0.5;
        r.drink.held=true;
        r.drink.level=0.;
        r.kitchen.cups=[true,true];
        assert!(r.transfer_tea115(i));
        assert!(r.drink.held && r.drink.tea && r.can_sip());
        assert_eq!(r.kitchen.cups,[false,true]);
        assert!(!r.transfer_tea115(i+1));
        r.cup_step(Object::Mug,Action::Drink,0.,1.46,1.6,0.);
        assert!((r.drink.level-0.05).abs()<0.0001);
        assert!(r.can_sip());
        eprintln!("TEA115_MUG_OK single bowl transfer, no duplicate, sip retained");
    }
    #[cfg(feature="room-dev")]
    pub(super) fn mug_transfer_preview120(&mut self,mode:&str)->bool{
        use super::{appliances::{self,Tool},galley};
        let tool=Tool::Blender;
        let mut latte=false;
        let obj=match mode{
            "mug-pour120-smoothie"=>Object::Appliance(tool),
            "mug-pour120-latte"=>{latte=true;Object::Station(galley::MACHINE)}
            "mug-pour120-espresso"=>Object::Station(galley::MACHINE),
            _=>return false,
        };
        let point=if obj==Object::Appliance(tool){
            appliances::preview(self,tool,"ready");
            self.kitchen.galley.appliances.fruit112=3;tool.control()
        }else{
            self.kitchen.galley.coffee=5.;self.kitchen.galley.latte=latte;
            self.kitchen.galley.point(galley::MACHINE)
        };
        self.eye=vec3(-2.64,1.58,point.z);
        let look=(point-self.eye).normalize();
        self.yaw=(-look.x).atan2(-look.z);self.pitch=look.y.asin();
        self.drink.held=true;self.drink.level=0.;self.drink.before_sip=0.;
        self.act(obj,super::actions::Step::plain(Action::Inspect),self.settings.gesture);
        if let Some(m)=&mut self.motion{m.time=m.duration*0.56;}
        self.show_interaction_hints=false;self.show_interaction_objectives=false;
        self.motion.is_some()
    }

    #[cfg(feature="room-dev")]
    pub(super) fn qa_mug_transfer120(){
        use super::{appliances::{self,Tool},galley};
        use eframe::egui::{self,Context,Event,Key,Modifiers,RawInput};
        let b=Tool::Blender;
        let coffee=Object::Station(galley::MACHINE);
        let smoothie=Object::Appliance(b);
        for (obj,latte,ml) in [(coffee,false,60u16),(coffee,true,180),(smoothie,false,180)]{
            let mut r=Self::default();
            let at=if obj==smoothie{
                appliances::preview(&mut r,b,"ready");
                r.kitchen.galley.appliances.fruit112=2;b.control()
            }else{
                r.kitchen.galley.coffee=5.;r.kitchen.galley.latte=latte;
                r.kitchen.galley.point(galley::MACHINE)
            };
            r.eye=vec3(-2.64,1.58,at.z);
            let ray=(at-r.eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
            r.drink.held=true;r.drink.level=0.;
            assert!(r.target()==Some(obj) && r.available(obj)==vec![Action::Inspect],"actual pour target has one action");
            let ctx=Context::default();
            let key=|r:&mut Room,key:Key|{
                let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(960.,600.));
                let ev=|pressed|Event::Key{key,physical_key:Some(key),pressed,repeat:false,modifiers:Modifiers::NONE};
                let _=ctx.run(RawInput{screen_rect:Some(rect),events:vec![ev(true)],..Default::default()},|cx|{
                    if !r.prep_input(cx,true){cx.input(|i|r.compact_interaction_input(i,rect));}
                });
                let _=ctx.run(RawInput{events:vec![ev(false)],..Default::default()},|_|{});
            };
            key(&mut r,Key::E);
            assert!(r.motion.is_some() && r.wheel.is_none());
            for _ in 0..59{r.tick(0.016);}
            let (pose,matrix)=r.mug_transfer_pose120();
            assert!(pose[1]>0.30 && pose[1]<0.80 && pose[2]>0.50);
            let lip=if obj==smoothie{BLENDER_RIM122}else{CAFE_PIVOT120+CAFE_LIP120};
            let nozzle=matrix.transform_point3(lip);
            assert!(nozzle.distance(r.cup()+Vec3::Y*0.138)<0.002,"rendered spout stays over held mug");
            assert!(r.drink.level==0. && r.mug_source120(obj).is_some());
            assert!(r.liquid(r.cup_pose())[3]>0.,"actual render pose has provisional receiving volume");
            key(&mut r,Key::Escape);
            assert!(r.motion.is_none() && r.drink.level==0. && r.mug_source120(obj).is_some());
            assert_eq!(r.kitchen.galley.dirty,0);
            key(&mut r,Key::E);
            for _ in 0..112{r.tick(0.016);}
            assert!(r.motion.is_none() && r.drink.held);
            assert_eq!((r.drink.level*300.).round() as u16,ml);
            assert_eq!(r.kitchen.galley.dirty,1);
            assert!(r.mug_source120(obj).is_none() && !r.finish_mug_transfer120(obj));
            if obj==smoothie{assert!(!r.kitchen.galley.appliances.ready(b));}
            else{assert_eq!(r.kitchen.galley.coffee,0.);}
            let remaining=r.drink.level;
            r.act(Object::Mug,super::actions::Step::plain(Action::Drink),r.settings.gesture);
            for _ in 0..118{r.tick(0.016);}
            assert!(r.drink.held && r.drink.level<remaining);
            assert!((r.drink.level-(remaining-0.20).max(0.)).abs()<0.001);
            assert_eq!(r.kitchen.galley.dirty,1);
        }
        eprintln!("MUG_POUR120_OK espresso 60, latte/smoothie 180 mL; real aimed E, nozzle/stream alignment, Esc, one debit & 60 mL sip");
    }

    pub(super) fn can_sip(&self)->bool {
        self.drink.level>0.001 && self.drink.service.is_none() && !self.apartment.reserved(Object::Mug)
    }

    pub(super) fn cup_actions(&self)->Vec<Action> {
        use Action::*;
        let m=&self.drink;
        if m.service.is_some() { return vec![CancelPour]; }
        if self.seat==Some(Object::Bath){
            return if m.held{
                if self.can_sip(){vec![Drink]}else{vec![]}
            }else if !self.busy_hand() && m.place==Surface::BathBridge203 && self.eye.distance(self.cup())<self.settings.reach_m{
                vec![TakeCup]
            }else{vec![]};
        }
        let mut actions=Vec::new();
        if self.can_sip() { actions.push(Drink); }
        if !m.held {
            actions.push(TakeCup);
            if m.place==Surface::Desk { actions.push(Move); }
        }
        if m.level<0.999 && self.recline==0. && (m.level<0.001 || m.ink120<=1) {
            if m.level<0.001 || !m.tea { actions.push(PourCoffee); }
            if m.level<0.001 || m.tea { actions.push(PourTea); }
        }
        actions
    }

    pub(super) fn mug_direct_action108(&self,actions:&[Action])->Option<Action>{
        // A seated or carried mug is not a new automatic drink-order trigger.
        // The resident service remains a secondary deliberate action.
        let want=if self.drink.held {Action::Drink}else{Action::TakeCup};
        actions.contains(&want).then_some(want)
    }

    pub(super) fn mug_title(&self)->String {
        let ru=russian();
        let m=&self.drink;
        if let Some(s)=m.service.filter(|_|!self.kitchen.galley.help) {
            return match (s.tea,ru) {
                (true,true)=>"Ждём чай", (true,false)=>"Tea on the way",
                (false,true)=>"Ждём кофе", (false,false)=>"Coffee on the way",
            }.to_owned();
        }
        if m.level<=0.001 { return if ru { "Пустая кружка" } else { "Empty mug" }.into(); }
        let label=if m.ink120>=4{
            if ru{"Смузи"}else{"Smoothie"}
        }else if m.ink120==3{
            if ru{"Латте"}else{"Latte"}
        }else{match (m.tea,ru) {
            (true,true)=>"Чай", (true,false)=>"Tea", (false,true)=>"Кофе", (false,false)=>"Coffee",
        }};
        format!("{label} · {:.0} {}",300.*m.level,if ru {"мл"} else {"ml"})
    }

    pub(super) fn mug_hand(&self, action:Action, desk:Vec3) -> HandSide {
        let m=&self.drink;
        if m.held { return m.hand; }
        let cup=self.surface_cup239(m.place);
        let lateral=self.reach_offset(cup,if m.place==Surface::BathBridge203 {self.bridge_anchor239()} else {m.place.facing(self.eye,desk)});
        let near=if lateral< -0.012 { HandSide::Left } else { HandSide::Right };
        // A fresh reach can change hands. A held cup never changes hands mid-sip.
        if action==Action::Drink && m.last_sip==Some(near) && lateral.abs()<0.56 {
            near.opposite()
        } else { near }
    }

    pub(super) fn grasp_cup(&mut self, hand:HandSide) {
        if self.drink.held { return; }
        self.drink.hand=hand;
        // Keep the handle in its nearest half-turn. The other hand cups
        // the ceramic, so neither wrist has to turn through the vessel.
        self.drink.handle_side=if (self.drink.rest_yaw-self.yaw).cos()<0. {
            HandSide::Left
        } else { HandSide::Right };
    }

    fn in_hand(&self) -> Vec3 {
        // Keep the rim in the lower part of the view at rest. The elbow
        // follows the gaze a little, but the liquid stays level.
        let aim=Quat::from_rotation_y(self.yaw)*Quat::from_rotation_x((self.pitch*0.56).clamp(-0.49,0.37));
        let mut p=self.eye+aim*vec3(0.178*self.drink.hand.sign(),-0.211,-0.427);
        if self.eye.z<3. {
            p.x=p.x.clamp(-2.51,2.61);
            p.z=p.z.max(-2.50);
        }
        if p.z< -1.932 && p.x.abs()<1.29 { p.y=p.y.max(0.935); }
        if self.on_bed && self.seat.is_some() { p.y=p.y.max(0.83); }
        self.clear_grip(self.above_throw(p))
    }

    fn sip_angle(&self) -> f32 {
        let Some(m)=self.motion.as_ref().filter(|m| m.action==Action::Drink && !matches!(m.object,Object::Beverage(_))) else { return 0.; };
        let f=smooth(((m.time.min(m.duration-m.time)-0.70)/0.31).clamp(0.,1.));
        if f==0. { return 0.; }
        let depth=0.089*self.drink.level.max(0.004);
        let (mut low,mut high)=(0.,7.5);
        for _ in 0..10 {
            let slope=(low+high)*0.5;
            if depth_at_rim(slope)>depth { low=slope; } else { high=slope; }
        }
        f*low.atan().min((m.gesture.sip_tilt_degrees+31.).to_radians())
    }

    pub(super) fn cup_pose(&self) -> Mat4 {
        let m=&self.drink;
        let side=m.hand.sign();
        let handle=m.handle_side.sign();
        let hand=Quat::from_rotation_y(self.yaw+if handle<0. { PI } else { 0. });
        let rest=Quat::from_rotation_y(m.rest_yaw);
        let mut rot=if m.held { hand } else { rest };
        let mut p=if m.held { self.in_hand() } else { self.surface_cup239(m.place) };
        let mut free=if m.held {1.} else {0.};
        if let Some(motion)=self.motion.as_ref().filter(|m|!matches!(m.object,Object::Beverage(_))) {
            let t=motion.time;
            let f=smooth(((t.min(motion.duration-t)-0.25)/0.58).clamp(0.,1.));
            match motion.action {
                Action::Drink=>{
                    if !m.held {free=f;}
                    rot=rot.slerp(hand,f)*Quat::from_rotation_x(handle*self.sip_angle());
                    let lip=self.eye+self.rotation()*vec3(0.014*side,-0.073,-0.122);
                    let width=if m.hand==m.handle_side { 0.145 } else { 0.205 };
                    let lift=if m.held { 0.08 } else { 0.29 };
                    let arc=self.rotation()*Vec3::X*(width*side)+Vec3::Y*lift;
                    p=p.lerp(lip-rot*vec3(0.,0.059,0.051*handle),f)+arc*(f*(1.-f));
                }
                Action::Move=>p.y+=motion.gesture.mug_lift_m*
                    ((t.min(motion.duration-t)-0.25)/0.27).clamp(0.,1.),
                Action::TakeCup | Action::SetCup=>{
                    let taking=motion.action==Action::TakeCup;
                    let place=if taking { m.place } else if let Object::DiningChair(i)=motion.object{
                        Surface::GuestDining(i)
                    }else{Surface::from_object(motion.object).unwrap_or(m.place)};
                    let phase=smooth(((t-0.25)/(motion.duration-0.5)).clamp(0.,1.));
                    let u=if taking { phase } else { 1.-phase };
                    free=smooth((u*3.).min(1.));
                    let from=self.surface_cup239(place);
                    let to=self.in_hand();
                    let lower=smooth(((u-0.63)/0.37).clamp(0.,1.));
                    let lift=0.146*(u*PI).sin()+(from.y-to.y).max(0.)*(u-lower);
                    p=from.lerp(to,u)+Vec3::Y*lift;
                    rot=if taking { rest.slerp(hand,u) } else { hand };
                }
                _=>{}
            }
        }
        if free>0. {p=p.lerp(self.body_space.grip(self.eye,p,0.114),free);}
        Mat4::from_rotation_translation(rot,p)
    }

    pub(super) fn cup(&self)->Vec3 { self.cup_pose().w_axis.truncate() }

    pub(super) fn cup_step(&mut self, obj:Object, a:Action, prev:f32,t:f32,end:f32,travel:f32) {
        use Action::*;
        let crossed=|v| prev<v && t>=v;
        if !self.drink.held && crossed(0.25) { self.sound("MugPickUpDesk",self.cup()); }
        if a==Drink {
            if crossed(1.02) { self.sound("DrinkGulp",self.cup()); }
            let swallowed=0.2*smooth(((t-1.005)/0.455).clamp(0.,1.));
            self.drink.level=(self.drink.before_sip-swallowed).max(0.);
            if self.drink.level<0.001 { self.drink.level=0.; }
        } else if a==Move {
            self.mug=if self.moved { 1.-travel } else { travel };
            if t>=end { self.moved=!self.moved; }
        }
        let clear=a!=SetCup || if let Object::DiningChair(i)=obj {self.guest_mug_clear109(i)} else {self.socket_commit109(obj,a)};
        if clear && (a==SetCup || (!self.drink.held && a!=TakeCup)) && crossed(end-0.25) {
            self.sound("MugSetDownDesk",self.cup());
        }
        if t>=end {
            if a==TakeCup { self.drink.held=true; }
            if a==Drink { self.drink.last_sip=Some(self.drink.hand); }
            if a==SetCup && clear {
                self.drink.held=false;
                let place=if let Object::DiningChair(i)=obj{
                    Surface::GuestDining(i)
                }else{Surface::from_object(obj).unwrap_or(self.drink.place)};
                self.drink.place=place;
                self.drink.rest_yaw=self.yaw+if self.drink.handle_side==HandSide::Left { PI } else { 0. };
                self.drink.last_sip=None;
                if matches!(place,Surface::Dining|Surface::GuestDining(_)) && self.can_sip(){
                    self.guest_landed109(super::guest::OfferKind::Mug,self.surface_cup239(place));
                }
            }
        }
    }

    pub(super) fn slosh(&mut self, dt:f32) {
        if dt<0.0001 { return; }
        let p=self.cup();
        let m=&mut self.drink;
        let velocity=((p-m.last.replace(p).unwrap_or(p))/dt).clamp_length_max(3.);
        let impulse=(velocity-m.velocity).clamp_length_max(1.1);
        m.velocity=velocity;
        m.angular-=Vec2::new(impulse.x,impulse.z)*1.58;
        let steps=(dt*120.).ceil() as usize;
        let h=dt/steps as f32;
        for _ in 0..steps {
            m.angular-=(m.tilt*184.+m.angular*7.9)*h;
            m.tilt=(m.tilt+m.angular*h).clamp_length_max(0.19);
        }
    }

    pub(super) fn liquid(&self, cup:Mat4) -> [f32;4] {
        let m=&self.drink;
        let preview=self.mug_transfer_progress120().map(|(source,_,_,drain,_)|(source.level()*drain,source.ink()));
        let (amount,ink)=preview.unwrap_or((m.level,if m.tea{2}else{m.ink120.max(1)}));
        if amount<0.001 { return [0.;4]; }
        let n=cup.inverse().transform_vector3(vec3(-m.tilt.x,1.,-m.tilt.y));
        let slope=(-Vec2::new(n.x,n.z)/n.y.max(0.12)).clamp_length_max(7.5);
        let h=(BASE+0.089*amount).min(LIP-slope.length()*RADIUS);
        [slope.x,slope.y,h,ink as f32]
    }

    fn order_allowed(&self,tea:bool)->Result<(),&'static str> {
        let ru=russian();
        let m=&self.drink;
        if m.service.is_some() { return Err(if ru { "Заказ уже принят" } else { "Already serving a drink" }); }
        if m.level>=0.999 { return Err(if ru { "Кружка уже полная" } else { "The mug is full" }); }
        if m.level>0.001 && (m.tea!=tea || m.ink120>1) {
            return Err(if ru { "Сначала допей напиток в кружке" } else { "Finish your current drink first" });
        }
        if !self.can_serve || self.carry.is_some() || self.holding() || self.recline>0.
            || self.chess.viewing() || self.resident.bag.is_some() || self.resident.rest.is_some() || self.apartment.reserved(Object::Resident) {
            return Err(if ru { "Для подачи нужен свободный агент с ригом, лицом вперёд" }
                       else { "Serving needs an idle, forward-facing rigged companion" });
        }
        if self.motion.is_some() || self.stand_requested || self.airtime>0. || self.wheel.is_some() || self.panel_open() {
            return Err(if ru { "Дождись завершения текущего действия" } else { "Finish the current action first" });
        }
        Ok(())
    }

    pub(in crate::ui) fn mug_state(&self)->serde_json::Value {
        let m=&self.drink;
        let name=|tea:bool| if tea { "tea" } else { "coffee" };
        let available:Vec<_>=[false,true].into_iter().filter(|&t| self.order_allowed(t).is_ok()).map(name).collect();
        serde_json::json!({
            "capacity_ml":300, "remaining_ml":(300.*m.level).round() as u32,
            "drink":(m.level>0.001).then(||if m.ink120>=4{"smoothie"}else if m.ink120==3{"latte"}else{name(m.tea)}),
            "location":if m.held { "hand" } else { m.place.name() },
            "order":m.service.filter(|_|!self.kitchen.galley.help).map(|s| name(s.tea)), "available":available,
        })
    }

    pub(in crate::ui) fn request_drink(&mut self,tea:bool)->Result<(),&'static str> {
        self.order_allowed(tea)?;
        self.drink.aligned=false;
        self.drink.ink120=0;
        self.drink.service=Some(Service { tea, age:0., pour:0., start:self.drink.level, initial:self.drink.level });
        self.resident.redirect();
        if let Some(a)=&self.audio { a.prepare_name("Pour"); }
        self.notice(self.mug_title());
        Ok(())
    }

    pub(super) fn ask_broth(&mut self)->Result<(),&'static str>{
        if !self.can_serve || self.drink.service.is_some() || self.carry.is_some() || self.resident.bag.is_some() || self.resident.rest.is_some() || self.apartment.reserved(Object::Resident){
            return Err(if russian(){"Сейчас занята"}else{"Busy right now"});
        }
        self.kitchen.galley.help=true;
        self.drink.aligned=false;
        self.drink.service=Some(Service{tea:false,age:0.,pour:0.,start:0.,initial:0.});
        self.resident.redirect();
        self.notice(if russian(){"Освободи место у плиты"}else{"Make room by the stove"}.into());
        Ok(())
    }
    pub(super) fn pour_target(&self)->Vec3{
        if self.kitchen.galley.help{super::kitchen::POT+Vec3::X*0.037}else{self.cup()}
    }
    pub(super) fn cancel_service(&mut self) {
        self.kitchen.galley.help=false;
        self.drink.aligned=false;
        if self.drink.service.take().is_some() { self.resident.stop_walking(); }
    }

    fn serving_poured(&self,s:Service)->f32 {
        if self.kitchen.galley.help {
            smooth(((s.pour-0.89)/1.62).clamp(0.,1.))
        } else {
            (self.drink.level-s.initial).max(0.)
        }
    }

    pub(super) fn serving_arm(&self, s:Service)->KettleGrip {
        let forward=Quat::from_rotation_y(self.resident.yaw);
        let reach=smooth((s.pour/0.72).min(1.))*smooth(((3.3-s.pour)/0.72).clamp(0.,1.));
        let poured=self.serving_poured(s);
        let load=1.-0.39*poured;
        let tilt=(0.79+0.21*poured)*s.tip();
        let rotation=Quat::from_rotation_y(PI+0.34+0.51*reach)*Quat::from_rotation_x(-tilt);
        let cup=forward.inverse()*(self.pour_target()-self.resident.position);
        let height=(0.50-0.31*cup.y).clamp(0.126,0.328);
        let goal=cup+Vec3::Y*height+rotation*(HANDLE-SPOUT);
        let travel=vec3(-0.27,1.071-0.039*load,0.265);
        let mut centre=travel.lerp(goal,reach);
        centre.y+=0.069*(PI*reach).sin();
        KettleGrip { centre,rotation,radius:0.012,load,weight:s.blend(),reach,
            spout_from_grip:SPOUT-HANDLE,clearance:height }
    }

    fn kettle_pose(&self, model:&Model, transform:Mat4) -> Option<Mat4> {
        let (point,rotation)=model.kettle_grip?;
        let centre=transform.transform_point3(point);
        let rot=Quat::from_rotation_y(self.resident.yaw)*rotation;
        Some(Mat4::from_rotation_translation(rot,centre-rot*HANDLE))
    }

    pub(super) fn pour_aligned(&self, model:&Model, transform:Mat4)->bool {
        let Some(pose)=self.kettle_pose(model,transform) else { return false; };
        let delta=pose.transform_point3(SPOUT)-self.pour_target();
        (0.069..0.40).contains(&delta.y) && delta.x.hypot(delta.z)<RADIUS*0.90
    }

    pub(super) fn pot_pose(&self, model:&Model, transform:Mat4) -> (Mat4, [f32;4]) {
        let (Some(s),Some(pose))=(self.drink.service,self.kettle_pose(model,transform))
            else { return (Mat4::IDENTITY,[0.;4]); };
        let pour=if self.drink.aligned {
            smooth(((s.pour-0.77)/0.14).clamp(0.,1.))*smooth(((2.53-s.pour)/0.14).clamp(0.,1.))
        } else { 0. };
        let level=0.132-0.033*self.serving_poured(s);
        (pose,[s.blend(),pour,if self.kitchen.galley.help { 2. } else if s.tea { 1. } else { 0. },level])
    }


    #[cfg(feature="room-dev")]
    pub(super) fn live_broth127(&mut self, ctx:&eframe::egui::Context, model:&Model, transform:Mat4,
        rect:eframe::egui::Rect)->Option<(Vec3,Mat4)>{
        use std::sync::{Mutex,OnceLock};
        use std::time::Instant;
        use eframe::egui::{Event,UserData,ViewportCommand};
        static OUT:OnceLock<Option<std::path::PathBuf>>=OnceLock::new();
        let out=OUT.get_or_init(||std::env::var_os("OPENANI_QA_BROTH127_OUT").map(std::path::PathBuf::from))
            .as_ref()?;
        #[derive(Default)]
        struct Probe{first:Option<Instant>,started:Option<Instant>,reported:bool,requested:bool,saved:bool,done:bool}
        static TEST:OnceLock<Mutex<Probe>>=OnceLock::new();
        let mut p=TEST.get_or_init(||Mutex::new(Probe::default())).lock().ok()?;
        let first=*p.first.get_or_insert_with(Instant::now);
        if p.done{return None;}
        if p.started.is_none(){
            if !(self.has_resident && self.can_lift && self.can_serve){
                if first.elapsed().as_secs_f32()>6. {
                    eprintln!("GUEST127_RIG_NOT_READY resident={} lift={} right_arm={} (check selected animated avatar and focused window)",
                        self.has_resident,self.can_lift,self.can_serve);
                    p.done=true;
                }
                return None;
            }
            // Seed only test preconditions, never motion/IK/contact. Normal
            // navigation and the loaded model must solve the actual service.
            if self.motion.is_some() || self.seat.is_some(){return None;}
            self.eye=vec3(-2.25,1.58,5.38);
            let ray=(super::kitchen::POT-self.eye).normalize();
            self.yaw=(-ray.x).atan2(-ray.z);self.pitch=ray.y.asin();
            self.resident.stop_walking();
            self.resident.position=vec3(-2.42,0.,5.93);
            self.kitchen.phase=super::kitchen::Phase::Loaded;
            assert!(self.kitchen.recipe_soup_elapsed()<0.001,"fresh room soup timer");
            self.kitchen.powered=false;
            if let Err(err)=self.ask_broth(){eprintln!("GUEST127_SERVICE_REJECTED {err}");p.done=true;return None;}
            eprintln!("GUEST127_RIG_READY actual animated carry and right-arm reach capabilities");
            p.started=Some(Instant::now());
        }
        if p.requested && !p.saved{
            if let Some(img)=ctx.input(|i|i.events.iter().find_map(|ev|match ev{
                Event::Screenshot{image,..}=>Some(image.clone()),_=>None
            })){
                let rgba:Vec<_>=img.pixels.iter().flat_map(|v|v.to_array()).collect();
                match image::save_buffer(out.join("guest127-live-spout.png"),&rgba,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8){
                    Ok(())=>{p.saved=true;eprintln!("GUEST127_SPOT_CAPTURED");}
                    Err(err)=>{p.done=true;eprintln!("GUEST127_CAPTURE_ERROR {err}");}
                }
            }
        }
        if let Some(s)=self.drink.service{
            let (pose,by_model)=self.pot_pose(model,transform);
            if self.drink.aligned && by_model[1]>0.70 && !p.reported{
                let delta=pose.transform_point3(SPOUT)-self.pour_target();
                assert!(model.kettle_grip.is_some() && by_model[2]==2. && (0.069..0.40).contains(&delta.y));
                assert!(delta.x.hypot(delta.z)<RADIUS*0.90);
                eprintln!("GUEST127_CONTACT_OK actual_kettle_grip=true pour={:.3} shader_flow={:.3} spout_height_m={:.4} radial_m={:.4}",
                    s.pour,by_model[1],delta.y,delta.x.hypot(delta.z));
                p.reported=true;p.requested=true;
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));
            }
        }else if p.reported && self.kitchen.powered{
            if p.saved{
                p.done=true;
                eprintln!("GUEST127_LIVE_OK real animated spout contact, screenshot saved and hob started");
            }
        }else if p.started.is_some_and(|t|t.elapsed().as_secs_f32()>3.){
            p.done=true;
            eprintln!("GUEST127_CONTACT_FAILED ended_without_power contact={} captured={}",p.reported,p.saved);
        }
        if !p.done && p.started.is_some_and(|t|t.elapsed().as_secs_f32()>32.){
            p.done=true;
            eprintln!("GUEST127_CONTACT_TIMEOUT grip={} contact={} captured={} power={}",
                model.kettle_grip.is_some(),p.reported,p.saved,self.kitchen.powered);
        }
        if p.done{return None;}
        // Render camera only; the player's collision and service planner
        // keep the observed position above throughout.
        let eye=vec3(-2.12,1.52,6.77);
        let focus=super::kitchen::POT+Vec3::Y*0.28;
        Some((eye,Mat4::perspective_rh_gl(53f32.to_radians(),rect.aspect_ratio(),0.035,96.)
            *Mat4::look_at_rh(eye,focus,Vec3::Y)))
    }

}
