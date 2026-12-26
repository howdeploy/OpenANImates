//! Interactive preparation. Only the normal validated game action commits a dish.
use super::{Room,Object,Action,Mat4,Vec3,vec3,smooth,actions,russian,kitchen::{self,Phase},appliances::Tool,galley};
use eframe::egui::{self,vec2,Align2,Color32 as C,FontId,Rect,Stroke,Pos2,Key};

#[derive(Clone,Copy,PartialEq)]
enum Task { Infuse, Egg, Batter, Flip, Herbs, Stir, Pizza, Beans, Milk, Blend, Toast, Ice, Rinse, Pour, Garnish, Slice, Plate }
#[path="bar108.rs"]
mod bar108;
#[cfg(feature="room-dev")]
pub(super) fn verify_swap182(){bar108::verify_swap182();}
use Task::*;

#[path="cooking108.rs"]
mod cooking108;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum TeaStage { TakeKettle, CarryToSink, Water, TakeFilled, ReturnKettle, SwitchKettle, Unwrap, CarryLeaves, Leaves, Heat, TakeHot, CarryHot, Fill, Steep }
use TeaStage::*;

#[derive(Clone,Copy)]
struct Tea { blend:usize, repeat:bool, stage:TeaStage }

#[derive(Clone,Copy)]
pub(super) struct Session {
    object:Object, action:Action, task:Task, amount:f32, angle:Option<f32>,
    drive108:f32, lock108:bool, valve108:bool, tap_hand109:f32, transfer108:u8, preview108:bool, cargo108:Vec3,
    blend_loaded115:u16,
    taps:u8, points:[egui::Vec2;6], kinds:[u8;6], choice:u8, bits:u8, tea:Option<Tea>,
}
impl Task {
    fn title(self,ru:bool)->&'static str{
        let t=match self{
            Infuse=>("Чайная церемония","Tea ceremony"),
            Egg=>("Разбей яйцо","Crack the egg"),
            Batter=>("Замеси тесто","Whisk batter"),
            Flip=>("Переверни блин","Flip the pancake"),
            Herbs=>("Приправь овощи","Season the vegetables"),
            Stir=>("Перемешай суп","Stir the soup"),
            Pizza=>("Разложи начинку","Arrange toppings"),
            Beans=>("Смели зёрна","Grind coffee"),
            Milk=>("Взбей молоко","Froth the milk"),
            Blend=>("Добавь ягоды и йогурт","Add berries and yogurt"),
            Toast=>("Выбери прожарку","Choose the toast colour"),
            Ice=>("Выдави кубики","Release the ice"),
            Rinse=>("Промой под струёй","Rinse under the tap"),
            Pour=>("Наклони бутылку","Tilt to pour"),
            Garnish=>("Добавь лайм или лёд","Drop in the garnish"),
            Slice=>("Разрежь пиццу","Slice the pizza"),
            Plate=>("Выложи на тарелку","Plate the food"),
        };if ru{t.0}else{t.1}
    }
    fn rotary(self)->bool{matches!(self,Stir|Batter|Beans|Milk)}
    fn clicks(self)->u8{match self{Pizza=>5,Ice|Blend=>3,Herbs=>2,_=>0}}
}
impl Session {
    pub(super) fn stirring115(self)->bool{self.task==Stir}
    pub(super) fn flipping115(self)->bool{self.task==Flip}
    pub(super) fn blend_pour112(self)->Option<f32>{
        (self.task==Blend && self.valve108).then_some(self.drive108)
    }
    pub(super) fn blend_added112(self,id:usize)->bool{self.task==Blend && self.bits&(if id==2{2}else{1})!=0}
    pub(super) fn blend_vessel112(self)->Option<[f32;4]>{
        if self.task!=Blend{return None;}
        let yogurt=self.valve108 && self.transfer108==3;
        let fruit_falling=self.valve108 && matches!(self.transfer108,6|11|12) && self.drive108>=0.55;
        let pour=if yogurt{smooth(((self.drive108-0.55)/0.37).clamp(0.,1.))}else{0.};
        let yogurt_fill=if self.bits&2!=0{0.52}else{pour*0.52};
        let solid_fill=if self.bits&1!=0{0.24}else if fruit_falling{0.24*smooth(((self.drive108-0.73)/0.22).clamp(0.,1.))}else{0.};
        let fruit=if self.bits&1!=0 || fruit_falling{1.+self.choice as f32}else{0.};
        Some([-1.-fruit,2.,1.,1.-yogurt_fill-solid_fill])
    }
    fn new(object:Object,action:Action,task:Task)->Self{
        Self{object,action,task,amount:0.,angle:None,drive108:0.,lock108:false,valve108:false,tap_hand109:0.,transfer108:0,preview108:false,cargo108:Vec3::ZERO,blend_loaded115:0,taps:0,points:[egui::Vec2::ZERO;6],kinds:[0;6],choice:1,bits:0,tea:None}
    }
    fn add(&mut self,pt:egui::Vec2){
        let cap=self.task.clicks().min(self.points.len() as u8);
        if self.taps>=cap{return;}
        let i=self.taps as usize;
        self.points[i]=pt;
        self.kinds[i]=self.choice.min(3);
        self.bits|=1<<self.kinds[i];
        self.taps+=1;
        self.amount=self.taps as f32/cap as f32;
    }
    fn tea(object:Object,blend:usize,repeat:bool)->Self{
        let mut session=Self::new(object,Action::Inspect,Infuse);
        session.tea=Some(Tea{blend:blend.min(2),repeat,stage:TakeKettle});
        session
    }
    pub(super) fn reserve_hot_water(self)->bool{
        self.tea.is_some_and(|t|matches!(t.stage,Unwrap|CarryLeaves|Leaves|Heat|TakeHot|CarryHot|Fill|Steep))
    }
    pub(super) fn tick_tea(&mut self,dt:f32,hot:bool){
        if self.preview108{return;}
        let Some(t)=&mut self.tea else{return;};
        if t.stage==Heat && hot{t.stage=TakeHot;}
        if t.stage==Steep{
            let duration=[6.0,4.8,5.6][t.blend]*if t.repeat{0.62}else{1.};
            self.amount=(self.amount+dt/duration).min(1.);
        }
    }
    pub(super) fn bar_tilt_preview108(self)->f32{
        if self.task==Pour{self.amount.clamp(0.,1.)}else{0.}
    }
    fn drag(&mut self,d:egui::Vec2,q:egui::Vec2){
        let gain=if self.task.rotary(){
            if q.length()<12.{self.angle=None;return;}
            let a=q.y.atan2(q.x);
            let diff=a-self.angle.unwrap_or(a);
            self.angle=Some(a);
            diff.sin().atan2(diff.cos()).abs().min(0.85)/5.65
        }else{match self.task{
            Rinse=>d.x.abs()/215.,Flip=>-d.y/64.,Egg|Slice|Plate=>d.x/105.,
            Garnish=>d.y/65.,Pour=>d.x/118.,_=>0.,
        }};
        self.amount=(self.amount+gain).clamp(0.,1.);
    }
}

#[path="tea108.rs"]
mod tea108;

// One local key legend per active preparation, leaving the object label a
// verb and the original held-item HUD independent. Does not catch input.
fn prep_keys118(room:&Room,p:&egui::Painter,rect:Rect,text:&str){
    if !room.show_interaction_hints || !room.show_interaction_keys || text.is_empty(){return;}
    let _=super::wheel::command_strip121(p,rect,rect.center_bottom()-vec2(0.,77.),text,13.,530.,65.,1.);
}

impl Room {
    #[cfg(feature="room-dev")]
    pub(super) fn prep_preview(&mut self,mode:&str){
        if self.mug_transfer_preview120(mode){return;}
        let game=match mode{
            "prep-tea115-serve"=>{
                self.kitchen.brew=1.32;self.kitchen.brew_total=1.95;self.kitchen.served_strength=0.7;
                return;
            }
            "prep-blend115-spin"=>{
                super::appliances::preview(self,Tool::Blender,"run");
                self.kitchen.galley.appliances.fruit112=3;
                return;
            }
            "prep-soup115-stir"=>{
                self.kitchen.phase=Phase::Loaded;self.kitchen.galley.soup_mix=15;
                self.kitchen.stir_soup115(1.2);
                // Take the same lid-lift step as a live stirring session,
                // using the normal state update; recapture the stir phase
                // after that transition so the ingredients are still moving.
                self.kitchen.session=Some(Session::new(Object::Stove,Action::On,Stir));
                self.kitchen.step(0.42);
                self.kitchen.stir_soup115(1.2);
                // Keep the real stirring state and lid open until capture,
                // but suppress input UI for an unobstructed close-up.
                if let Some(s)=self.kitchen.session.as_mut(){s.preview108=true;}
                self.show_interaction_hints=false;self.show_interaction_objectives=false;
                return;
            }
            "prep-pan115-flip"|"prep-pan116-contact"=>{
                self.kitchen.fry=kitchen::Fry{cooking:true,pancake:true,time:4.32,flipped:false,plated:false};
                let _=self.kitchen.control_action(Object::Pan,Action::Inspect);
                // Freeze a point on the real animation curve; advancing ticks
                // while loading/capturing must not skip to the return motion.
                self.kitchen.freeze_pan_contact116(if mode=="prep-pan116-contact"{0.12}else{0.43});
                self.show_interaction_hints=false;self.show_interaction_objectives=false;
                return;
            }
            "prep-blend115-fruit"|"prep-blend115-yogurt"=>{
                let yogurt=mode=="prep-blend115-yogurt";
                let id=if yogurt{2}else{11};
                self.kitchen.stock.held=Some(id);
                let mut s=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
                s.valve108=true;s.transfer108=id as u8+1;s.drive108=if yogurt{0.72}else{0.74};
                s.bits=if yogurt{1}else{0};s.choice=2;
                s
            }
            "prep-guide119-handle"|"prep-guide119-fruit"|"prep-guide119-held"|"prep-guide119-cancel"=>{
                let s=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
                self.guide_mode112=2;
                if mode!="prep-guide119-handle"{self.kitchen.doors[1]=1.;}
                if mode=="prep-guide119-held"{self.kitchen.stock.held=Some(11);}
                if mode=="prep-guide119-cancel"{
                    self.kitchen.session=Some(s);
                    self.cancel_preparation115();
                    return;
                }
                s
            }
            "prep-blend112"|"prep-blend112-loaded"=>{
                let mut s=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
                self.guide_mode112=2;
                if mode.ends_with("loaded"){s.bits=3;s.choice=0;}else{self.kitchen.doors[1]=1.;}
                s
            }
            "prep-tea-take"|"prep-tea-carry-kettle"|"prep-tea-carry-packet"=>{
                let mut s=Session::tea(Object::Tea(0),0,false);
                s.tea.as_mut().unwrap().stage=match mode{
                    "prep-tea-take"=>TakeKettle,
                    "prep-tea-carry-kettle"=>CarryToSink,
                    _=>CarryLeaves,
                };
                if mode!="prep-tea-take"{s.cargo108=vec3(-2.98,1.18,6.02);}
                s
            }
            "prep-tea-water"|"prep-tea-pouring"=>{
                let pour=mode=="prep-tea-pouring";
                let mut s=Session::tea(Object::Tea(3),0,false);
                s.tea.as_mut().unwrap().stage=if pour{Fill}else{Water};
                s.drive108=1.;
                s.transfer108=if pour{2}else{1};
                s.amount=0.53;
                s.valve108=true;
                s
            }
            "prep-coffee"=>{
                self.kitchen.galley.coffee=1.55;
                self.kitchen.galley.latte=true;
                let mut s=Session::new(Object::Station(galley::MACHINE),Action::On,Beans);
                s.amount=0.42;
                s
            }
            "prep-milk"=>{
                super::appliances::preview(self,Tool::Frother,"run");
                let mut s=Session::new(Object::Appliance(Tool::Frother),Action::Inspect,Milk);
                s.amount=0.52;
                s
            }
            "prep-tea"|"prep-tea-leaves"|"prep-tea-heat"|"prep-tea-fill"|"prep-tea-sheng"|"prep-tea-gaba"=>{
                let blend=match mode{"prep-tea-sheng"=>1,"prep-tea-gaba"=>2,_=>0};
                let mut session=Session::tea(Object::Tea(3),blend,false);
                session.tea.as_mut().unwrap().stage=match mode{
                    "prep-tea-leaves"=>Unwrap,"prep-tea-heat"=>Heat,"prep-tea-fill"=>Fill,_=>Steep,
                };
                session.amount=0.41;
                if mode=="prep-tea-heat"{self.kitchen.start_tea_heat();}
                session
            }
            "prep-pizza"=>{
                self.kitchen.galley.open[galley::OVEN]=true;
                self.kitchen.galley.slide[galley::OVEN]=1.;
                let mut s=Session::new(Object::Station(galley::OVEN),Action::On,Pizza);
                s.choice=0;s.add(vec2(-18.,-8.));
                s.choice=2;s.add(vec2(24.,13.));
                s
            },
            "prep-soup"=>Session::new(Object::Stove,Action::Inspect,Herbs),
            "prep-stir"=>Session::new(Object::Stove,Action::On,Stir),
            "prep-egg"=>Session::new(Object::Pan,Action::Inspect,Egg),
            "prep-flip"=>{
                self.kitchen.fry=kitchen::Fry{cooking:true,pancake:true,time:4.5,flipped:false,plated:false};
                Session::new(Object::Pan,Action::Inspect,Flip)
            },
            "prep-rinse"=>Session::new(Object::Station(galley::SINK),Action::Inspect,Rinse),
            "prep-rinse-running"|"prep-rinse-paused"=>{
                self.kitchen.galley.dirty=2;
                let mut s=Session::new(Object::Station(galley::SINK),Action::Inspect,Rinse);
                s.drive108=1.;s.amount=0.55;s.points[5].x=0.24;
                // Frozen QA input; physical preview settles only in the real loop.
                s.lock108=mode=="prep-rinse-running";
                s
            },
            "prep-slice"=>{
                self.kitchen.galley.open[galley::OVEN]=true;
                self.kitchen.galley.slide[galley::OVEN]=1.;
                self.kitchen.galley.oven=12.;self.kitchen.galley.baked=7;
                Session::new(Object::Station(galley::OVEN),Action::On,Slice)
            },
            "prep-ice"=>{self.kitchen.doors[0]=1.;self.kitchen.stock.slide[1]=1.;return;},
            "prep-pour"=>{
                self.kitchen.beverages.held=Some(8);
                let mut p=Session::new(Object::Beverage(super::beverages::MIXED),Action::Move,Pour);
                p.amount=0.36;p
            },
            "prep-garnish"=>{self.kitchen.beverages.flavor_hand=Some(1);return;},
            _=>return,
        };
        let mut game=game;
        game.preview108=matches!(mode,"prep-tea-water"|"prep-tea-pouring"|"prep-coffee"|"prep-milk"|"prep-tea-take"|"prep-tea-carry-kettle"|"prep-tea-carry-packet");
        game.preview108|=matches!(mode,"prep-rinse-running"|"prep-rinse-paused"|"prep-blend115-fruit"|"prep-blend115-yogurt");
        self.kitchen.session=Some(game);
    }
    pub(super) fn manual_blend112(&self)->bool{
        self.kitchen.session.is_some_and(|s|s.task==Blend)
    }
    pub(super) fn kitchen_choice(&mut self,obj:Object,a:Action){
        if obj==Object::Cookbook {
            if a==Action::Inspect && self.available(obj).contains(&a){self.open_recipe_book119();}
            return;
        }
        if let Some(s)=self.kitchen.session.filter(|s|s.spatial_drink()){
            // Another worktop, cupboard or cup can still be used during the
            // boil/steep. Never replace the existing drink session.
            if s.contains_brew_object(obj){return;}
            self.act(obj,actions::Step::plain(a),self.settings.gesture);
            return;
        }
        let k=&self.kitchen;let g=&k.galley;
        if let (Object::Tea(i @ 0..=3),Action::Inspect)=(obj,a){
            if !k.quick{
                if self.motion.is_some() || !self.available(obj).contains(&a){return;}
                let repeat=i==3 && k.infusions>0;
                let mut session=Session::tea(obj,if i<3 {i}else{k.blend},repeat);
                if k.galley.kettle>0. {
                    session.tea.as_mut().unwrap().stage=if repeat{Heat}else{Unwrap};
                }
                self.kitchen.session=Some(session);
                return;
            }
        }
        let task=match (obj,a){
            (Object::Pan,Action::Inspect) if !k.fry.cooking=>Some(Egg),
            (Object::Pan,Action::On) if !k.fry.cooking=>Some(Batter),
            (Object::Pan,Action::Inspect) if k.fry.pancake && !k.fry.flipped=>Some(Flip),
            (Object::Pan,Action::Inspect)=>Some(Plate),
            (Object::Stove,Action::Inspect) if k.phase==Phase::Carried=>Some(Herbs),
            (Object::Stove,Action::On) if k.phase==Phase::Loaded=>Some(Stir),
            (Object::Station(galley::OVEN),Action::On) if g.oven==0.=>Some(Pizza),
            (Object::Station(galley::OVEN),Action::On) if g.oven>=12.=>Some(Slice),
            (Object::Station(galley::MACHINE),Action::On|Action::Inspect) if g.coffee==0.=>Some(Beans),
            (Object::Station(galley::SINK),Action::Inspect) if k.carrying() || g.dirty>0=>Some(Rinse),
            (Object::Appliance(t),Action::Inspect) if !g.appliances.ready(t)=>Some(match t{Tool::Blender=>Blend,Tool::Frother=>Milk,Tool::Toaster=>Toast}),
            // E uses the real ice/wedge/glass animations directly.
            // Optional secondary top-up retains a world-anchored tilt gesture.
            (Object::Beverage(super::beverages::MIXED),Action::Move)=>Some(Pour),
            (Object::Snack,Action::Inspect) if g.snacks.ready.is_none()=>Some(Plate),
            _=>None
        };
        if let Some(t)=task.filter(|_|!k.quick){
            if bar108::owns(t) && (self.motion.is_some() || !self.available(obj).contains(&a)){return;}
            if cooking108::owns(t) && (self.motion.is_some() || !self.available(obj).contains(&a)){return;}
            let mut game=Session::new(obj,a,t);
            if t==Pizza || t==Herbs || t==Beans{game.choice=0;}
            self.kitchen.session=Some(game);
        }else{self.act(obj,actions::Step::plain(a),self.settings.gesture);}
    }
    fn finish_tea(&mut self,tea:Tea,strength:Option<f32>)->bool{
        let pot=Object::Tea(3);
        if self.motion.is_some() || !self.available(pot).contains(&Action::Inspect){return false;}
        self.act(pot,actions::Step::plain(Action::Inspect),self.settings.gesture);
        if !self.motion.as_ref().is_some_and(|m|m.object==pot && m.action==Action::Inspect){return false;}
        if !tea.repeat{self.kitchen.infusions=0;}
        self.kitchen.blend=tea.blend;
        self.kitchen.tea_strength=strength;
        true
    }
    // Render-only close-up, leaving the player's actual position and aim intact.
    // The same eased weight brings back the exact original camera after Esc/serve.
    pub(super) fn tea_focus(&mut self,dt:f32,fov:f32,aspect:f32)->Option<(Vec3,Mat4)>{
        // No aim or motion hijack during active preparation. An optional
        // pre-existing serving camera can only ease BACK from its old pose.
        let direction=self.rotation()*Vec3::NEG_Z;
        let goal:Option<Vec3>=None;
        let (old,mut w)=self.kitchen.tea_camera.or_else(||goal.map(|p|(p,0.)))?;
        let ease=1.-(-10.*dt.clamp(0.,0.1)).exp();
        w+=((if goal.is_some(){1.}else{0.})-w)*ease;
        if goal.is_none() && w<0.002{self.kitchen.tea_camera=None;return None;}
        let at=old.lerp(goal.unwrap_or(old),ease);
        self.kitchen.tea_camera=Some((at,w));
        let eye=self.eye+(at-self.eye).clamp_length_max(0.22)*w;
        let aimed=(at-eye).normalize_or_zero();
        let looking=direction.lerp(aimed,w*0.92).try_normalize().unwrap_or(direction);
        let view=Mat4::look_to_rh(eye,looking,Vec3::Y);
        let proj=Mat4::perspective_rh_gl(fov*(1.-0.07*w),aspect,0.035,96.);
        Some((eye,proj*view))
    }
    pub(super) fn can_start_held_blend123(&self)->bool{
        let t=Tool::Blender;
        self.kitchen.session.is_none() && !self.kitchen.quick && self.motion.is_none() && self.wheel.is_none()
            && !self.kitchen.galley.recipe_hud.picking && self.seat.is_none() && self.flight.is_none()
            && matches!(self.kitchen.stock.held,Some(2|5|10|11))
            && !self.kitchen.galley.appliances.running(t) && !self.kitchen.galley.appliances.ready(t)
    }
    pub(super) fn blend_first112(&self,aim:Option<Object>)->bool{
        let t=Tool::Blender;
        self.can_start_held_blend123() && aim==Some(Object::Appliance(t))
            && self.eye.distance(t.control())<=self.settings.reach_m.min(1.94)
    }
    fn blender_contact_pending120(&self)->bool{
        self.motion.as_ref().is_some_and(|m|m.object==Object::Appliance(Tool::Blender) &&
            m.action==Action::Inspect && m.duration<=1.2 && m.time<0.36)
    }
    pub(super) fn cancel_preparation115(&mut self){
        if let Some(s)=self.kitchen.session.take(){
            if s.task==Blend{self.kitchen.stock.cancel_blender115(s.blend_loaded115);}
        }
        if let Some(p)=self.kitchen.galley.appliances.blender_pending120.take(){
            self.kitchen.stock.cancel_blender115(p.mask);
            if self.blender_contact_pending120(){self.motion=None;}
        }
    }
    pub(super) fn prep_input(&mut self,ctx:&egui::Context,allowed:bool)->bool{
        if allowed && self.mug_transfer_progress120().is_some()
            && ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Escape)){
            self.motion=None;return true; // no source debit before final contact
        }
        if self.kitchen.galley.appliances.blender_pending120.is_some(){
            if !self.blender_contact_pending120(){
                if let Some(p)=self.kitchen.galley.appliances.blender_pending120.take(){
                    self.kitchen.stock.cancel_blender115(p.mask);
                }
            }else if allowed && ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Escape)){
                self.cancel_preparation115();
                return true;
            }
        }
        if allowed && self.kitchen.stock.held.is_some() && self.blend_first112(self.aim(true).0)
            && ctx.input(|i|i.key_pressed(Key::E) && i.modifiers==egui::Modifiers::NONE){
            self.kitchen.session=Some(Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend));
        }
        let Some(session)=self.kitchen.session else{return false;};
        if session.preview108{return false;}
        if self.kitchen.galley.recipe_hud.picking{return false;}
        if cooking108::owns(session.task){
            if !allowed {
                if let Some(s)=self.kitchen.session.as_mut(){s.lock108=false;if !s.valve108{s.drive108=0.;}}
                return false;
            }
            if ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Escape)){
                self.cancel_preparation115();
                return true;
            }
            return self.cooking108_input(ctx,session);
        }
        if !allowed {
            // A launcher or temporary loss of focus pauses input, not a brew.
            if let Some(s)=self.kitchen.session.as_mut(){s.valve108=false;s.lock108=false;}
            if !session.spatial_drink(){self.kitchen.session=None;}
            return !session.spatial_drink();
        }
        if ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Escape)){
            self.kitchen.session=None;
            return !session.spatial_drink();
        }
        if session.spatial_drink(){self.prep_drink_input(ctx);return false;}
        true
    }
    pub(super) fn prep_view(&mut self,ui:&mut egui::Ui,rect:Rect,matrix:Mat4){
        let Some(mut game)=self.kitchen.session else{return};
        if cooking108::owns(game.task){self.cooking108_view(ui,rect,matrix,game);return;}
        if bar108::owns(game.task){self.bar108_view(ui,rect,matrix,game);return;}
        if game.spatial_drink(){self.prep_drink_view(ui,rect,matrix,game);return;}
        #[cfg(feature="room-dev")]
        if game.preview108 && game.task==Stir{return;}
        let (obj,a,t)=(game.object,game.action,game.task);
        let ru=russian();
        let tr=|r:&'static str,e:&'static str|if ru{r}else{e};
        let z=(rect.width()/520.).min(rect.height()/370.).min(1.24).max(0.25);
        // Keep the selected shelf/teapot visible beside the tea controls.
        let offset=if t==Infuse && rect.width()>=740.{-rect.width()*0.232}else{0.};
        let o=rect.center()+vec2(offset,rect.height()*0.10);
        let at=|x,y|o+vec2(x,y)*z;
        let area=|x,y,w,h|Rect::from_center_size(at(x,y),vec2(w,h)*z);
        let p=ui.painter().with_clip_rect(rect);
        let paper=C::from_rgb(251,248,233);let dark=C::from_rgb(20,55,54);
        let mint=C::from_rgb(156,232,199);let amber=C::from_rgb(244,184,96);
        let ink=C::from_rgb(84,46,34);let fruit=C::from_rgb(208,76,62);
        let text=|pos:Pos2,s:&str,size:f32,c|{p.text(pos,Align2::CENTER_CENTER,s,FontId::proportional(size*z),c);};
        let disc=|x,y,r,c|{p.circle_filled(at(x,y),r*z,c);};
        let line=|x,y,u,v,w,c|{p.line_segment([at(x,y),at(u,v)],Stroke::new(w*z,c));};
        let button=|id:usize,x,y,w,title:&str,on:bool|{
            let b=area(x,y,w,31.);
            let r=ui.interact(b,ui.id().with(("prep101",id)),egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            p.rect_filled(b,9.*z,if on{mint}else if r.hovered(){C::from_white_alpha(65)}else{C::from_white_alpha(23)});
            text(b.center(),title,13.,if on{dark}else{paper});
            r.clicked()
        };
        p.rect_filled(area(0.,0.,414.,287.),22.*z,C::from_rgba_unmultiplied(15,42,43,242));
        text(at(0.,-115.),t.title(ru),21.,paper);
        let (delta,held,pointer,click,dt,enter)=ui.ctx().input(|i|(i.pointer.delta()/z,i.pointer.primary_down(),i.pointer.interact_pos(),i.pointer.primary_clicked(),i.stable_dt.min(0.1),i.key_pressed(Key::Enter)));
        let q=pointer.map_or(vec2(999.,999.),|pt|(pt-o)/z);
        let play=q.x.abs()<177. && q.y.abs()<78.;
        let mut done=false;
        let mut hint=tr("Проведи вправо","Drag to the right");
        if held && play{game.drag(delta,q);}else{game.angle=None;}
        let f=game.amount;
        if t.rotary() || matches!(t,Pizza|Herbs|Slice|Plate){
            disc(0.,0.,69.,paper);disc(0.,0.,61.,if t==Pizza || t==Slice{amber}else{C::from_rgb(183,210,194)});
            disc(0.,0.,54.,match t{Beans=>ink,Stir|Herbs|Slice|Pizza=>fruit,Milk=>paper,_=>amber});
            if t.rotary(){
                hint=tr("Зажми ЛКМ и сделай круг","Hold and stir in a circle");
                for j in 0..21{
                    let theta=j as f32*2.39+f*6.;let r=9.+(j%6) as f32*7.;
                    disc(r*theta.cos(),r*theta.sin(),if t==Milk{2.}else{4.},if t==Beans{C::from_rgb(142,85,46)}else if t==Stir && j%2==0{mint}else{C::from_white_alpha(148)});
                }
                let th=game.angle.unwrap_or(-0.7);
                line(30.*th.cos(),30.*th.sin(),85.*th.cos(),85.*th.sin(),9.,amber);
                disc(30.*th.cos(),30.*th.sin(),10.,ink);
            }else if t==Slice{
                for k in 0..6{let a=k as f32*1.047;disc(35.*a.cos(),35.*a.sin(),10.,amber);}
                line(-62.,0.,-62.+124.*f,0.,3.,ink);disc(-62.+124.*f,0.,16.,paper);
            }else if t==Plate{
                line(-105.+105.*f,30.,-155.+105.*f,55.,9.,ink);
                disc(-105.+105.*f,24.,26.,paper);disc(-105.+105.*f,24.,13.,amber);
            }
        }
        if t.clicks()>0{
            hint=tr("Нажимай на продукты","Click the ingredients");
            let mut pick=None;
            if t==Pizza || t==Herbs{
                hint=if t==Herbs{tr("Выбери добавку и нажми на овощи","Choose a seasoning and tap the vegetables")}
                    else{tr("Выбери начинку и нажми на пиццу","Choose a topping and tap the pizza")};
                let colors=[
                    C::from_rgb(237,105,77),C::from_rgb(250,205,112),
                    C::from_rgb(105,172,112),C::from_rgb(185,151,122),
                ];
                let names=[tr("Томаты","Tomatoes"),tr("Сыр","Cheese"),tr("Базилик","Basil"),tr("Грибы","Mushrooms")];
                for j in 0..names.len(){
                    let y=(j as f32-1.5)*36.;
                    let b=area(-125.,y,124.,29.);
                    let response=ui.interact(b,ui.id().with(("topping",j)),egui::Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked(){game.choice=j as u8;}
                    let active=game.choice as usize==j;
                    p.rect_filled(b,7.*z,if active{mint}else if response.hovered(){C::from_white_alpha(65)}else{C::from_white_alpha(26)});
                    disc(-169.,y,6.,colors[j]);
                    text(at(-115.,y),names[j],13.,if active{dark}else{paper});
                }
                if click && q.length()<50.{pick=Some(q);}
                if let Some(pt)=pick.take(){game.add(pt);}
                for (pt,&kind) in game.points[..game.taps as usize].iter().zip(&game.kinds){
                    let (x,y)=(pt.x,pt.y);
                    let c=colors[kind as usize];
                    match kind{
                        0=>{disc(x,y,7.,c);disc(x+1.,y-1.,2.3,paper);disc(x-3.,y+3.,1.2,paper);}
                        1=>{p.rect_filled(area(x,y,14.,10.),2.*z,c);disc(x-3.,y+1.,1.5,amber);}
                        2=>{line(x-4.,y+4.,x+4.,y-4.,7.,c);line(x-4.,y+4.,x+4.,y-4.,1.1,dark);}
                        _=>{line(x,y-1.,x,y+5.,3.8,paper);disc(x,y-2.,6.,c);}
                    }
                }
                if t==Herbs && game.taps>0 && game.taps<t.clicks(){
                    done=button(10,126.,0.,136.,tr("В кастрюлю","Load the pot"),true);
                }
            }else{
                for j in 0..3{
                    let x=(j as f32-1.)*78.;
                    let b=area(x,0.,61.,61.);
                    let taken=game.points[..game.taps as usize].iter().any(|pt|pt.x==x);
                    p.rect_filled(b,15.*z,if taken{C::from_white_alpha(26)}else if t==Ice{C::from_rgb(142,203,224)}else{[fruit,amber,mint][j]});
                    if !taken{
                        line(x-19.,9.,x-19.,-16.,3.,paper);line(x-19.,-16.,x+3.,-16.,3.,paper);
                        if click && pointer.is_some_and(|pt|b.contains(pt)){pick=Some(vec2(x,0.));}
                    }else{text(at(x,0.),"✓",24.,mint);}
                }
            }
            if let Some(pt)=pick{game.add(pt);}
        }

        match t{
            Infuse=>unreachable!(),
            Toast=>{},
            Egg=>{
                for side in [-1.,1.]{
                    let x=side*(23.+f*49.);
                    disc(x,0.,32.,paper);
                    for j in 0..12{
                        let u=j as f32;
                        disc(side*(u*1.5)*f,u*4.*f,2.*f,paper);
                    }
                }
                disc(0.,f*32.,24.*f,amber);
            }
            Flip=>{hint=tr("Проведи вверх","Flick upwards");line(-80.,32.,76.,32.,13.,ink);
                line(-58.,19.-65.*f,58.-180.*f,19.-52.*f,14.,amber);}
            Rinse=>{hint=tr("Проведи влево и вправо","Scrub left and right");
                disc(0.,0.,58.,paper);disc(0.,0.,46.,mint);
                for j in 0..8{let r=j as f32*4.;disc(r*r.sin(),r*r.cos(),7.*(1.-f),ink);}
                for j in -2..=2{line(j as f32*8.,-68.,j as f32*8.,-12.,3.,C::from_rgb(121,194,234));}}
            Garnish|Pour=>{
                p.rect_filled(area(0.,25.,77.,76.),8.*z,paper);
                if t==Pour{p.rect_filled(area(0.,57.-30.*f,67.,60.*f),5.*z,amber);line(-85.,-46.+29.*f,-14.,-23.,25.,mint);line(-14.,-23.,0.,52.-57.*f,4.*f,amber);}
                else{hint=tr("Проведи вниз","Drag down");disc(0.,-54.+85.*f,15.,mint);}
            }
            _=>{}
        }
        if !matches!(t,Infuse|Toast){done|=game.amount>=1.;}
        text(at(0.,81.),hint,14.,mint);
        p.rect_filled(area(0.,96.,360.,3.),2.*z,C::from_white_alpha(35));
        if game.amount>0.{p.rect_filled(area(-180.+180.*game.amount,96.,360.*game.amount,3.),2.*z,mint);}
        let skip=button(0,96.,119.,182.,tr("Enter   Быстро","Enter   Quick"),false)||enter;
        if button(1,-96.,119.,182.,tr("Esc   Отмена","Esc   Cancel"),false){self.kitchen.session=None;return;}
        if !done && !skip{self.kitchen.session=Some(game);return;}
        self.kitchen.session=None;
        if let Some(tea)=game.tea{
            self.finish_tea(tea,done.then_some(game.amount));
            return;
        }
        if self.motion.is_some() || !self.available(obj).contains(&a){return;}
        if done{
            match t{
                Pizza=>self.kitchen.galley.toppings=game.bits,
                Herbs=>self.kitchen.soup_season=game.bits,
                Toast=>self.kitchen.toast_level=game.choice,
                _=>{}
            }
        }
        self.act(obj,actions::Step::plain(a),self.settings.gesture);
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify(){
    let mut s=Session::new(Object::Pan,Action::Inspect,Egg);
    s.drag(vec2(-30.,0.),vec2(0.,0.));assert_eq!(s.amount,0.);
    s.drag(vec2(120.,0.),vec2(0.,0.));assert_eq!(s.amount,1.);
    let mut soup=Room::default();
    soup.kitchen.phase=Phase::Loaded;
    soup.kitchen.session=Some(Session::new(Object::Stove,Action::On,Stir));
    soup.kitchen.stir_soup115(0.7);
    let first=soup.kitchen.prep_pose115();
    assert!(first[2]>0.99 && (first[1]-0.7).abs()<0.001);
    soup.kitchen.step(0.25);
    let still=soup.kitchen.prep_pose115();
    assert!(still[1]>first[1] && still[2]<first[2] && still[2]>0.);
    assert!(soup.kitchen.lid>0.6,"manual stirring opens the real pot lid");
    let spoon=soup.kitchen.utensil_motion115().expect("stirring takes original spoon");
    assert_eq!(spoon.0,1);
    soup.kitchen.session=None;
    soup.kitchen.step(0.5);
    assert_eq!(soup.kitchen.prep_pose115()[2],0.);
    assert_eq!(soup.kitchen.lid,0.,"cancelling returns an idle lid to the pot");
    soup.kitchen.fry=kitchen::Fry{cooking:true,pancake:true,time:4.,flipped:false,plated:false};
    assert!(soup.kitchen.control_action(Object::Pan,Action::Inspect).is_some());
    assert_eq!(soup.kitchen.fry_pose115()[2],1.);
    // The hand and real blade arrive before the pancake starts turning.
    soup.kitchen.step(0.08);
    assert!((soup.kitchen.fry_pose115()[2]-1.).abs()<0.0001);
    for _ in 0..38{soup.kitchen.step(0.016);}
    assert!((1.31..1.88).contains(&soup.kitchen.fry_pose115()[2]));
    let tool=soup.kitchen.utensil_motion115().expect("spatula reaches pancake");
    assert_eq!(tool.0,2);
    assert!(tool.1.is_finite() && tool.2.is_finite());
    let tip=tool.1.transform_point3(vec3(-3.797,1.170,6.753));
    assert!((tip.x+3.627).abs()<0.02 && (tip.z-7.30).abs()<0.02 && (0.974..=1.035).contains(&tip.y));
    assert!(tool.2.y>1.015 && tool.2.z<tip.z-0.075,"hand stays above the hob and off the pan handle");
    for _ in 0..100{soup.kitchen.step(0.016);}
    assert_eq!(soup.kitchen.fry_pose115()[2],2.);
    assert!(soup.kitchen.utensil_motion115().is_none(),"spatula returns to rack");
    eprintln!("UTENSILS115_OK reused spatula contacts pan before flip then returns");
    eprintln!("COOKING115_MOTION_OK stirred decay and time-driven pancake flip");
    let mut m=Session::new(Object::Stove,Action::On,Stir);
    for i in 0..40{let a=i as f32*0.17;m.drag(vec2(0.,0.),vec2(a.cos(),a.sin())*44.);}
    assert_eq!(m.amount,1.);
    let ctx=egui::Context::default();
    let now=std::cell::Cell::new(0.0);
    let frame=|r:&mut Room,events:Vec<egui::Event>|{
        let rect=Rect::from_min_size(egui::Pos2::ZERO,vec2(900.,640.));
        now.set(now.get()+0.1);
        let _=ctx.run(egui::RawInput{screen_rect:Some(rect),time:Some(now.get()),predicted_dt:0.10,events,..Default::default()},|ctx|{
            egui::CentralPanel::default().show(ctx,|ui|r.prep_view(ui,rect,Mat4::IDENTITY));
        });
    };
    let _mouse=|r:&mut Room,xy:Pos2,pressed:bool|frame(r,vec![egui::Event::PointerButton{
        pos:xy,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}]);
    use tea108::Input108;
    let interact=|r:&mut Room,obj:Object,press:bool,held:bool,tap:bool|{
        let s=r.kitchen.session.expect("spatial drink remains staged");
        let pos=s.brew_point(r);
        r.eye=pos+vec3(0.46,0.40,0.);
        r.prep_drink_step(Input108{aim:Some(obj),dt:0.1,press,held,quick:false,tap});
    };
    let work=|r:&mut Room,obj:Object,count:usize,held:bool|{
        for _ in 0..count{interact(r,obj,false,held,false);}
    };
    let tap=|r:&mut Room,obj:Object|interact(r,obj,false,false,true);
    let stage=|r:&Room|r.kitchen.session.and_then(|s|s.tea).map(|t|t.stage);
    let kettle=Object::Station(galley::KETTLE);
    let sink=Object::Station(galley::SINK);
    let pot=Object::Tea(3);
    for blend in 0..3{
        let mut r=Room::default();
        if blend!=0{r.kitchen.galley.kettle=4.;r.kitchen.galley.kettle_hold=12.;}
        r.kitchen_choice(Object::Tea(blend),Action::Inspect);
        assert!(r.tea_focus(0.1,1.,1.5).is_none());
        if blend==0{
            assert_eq!(stage(&r),Some(TakeKettle));
            tap(&mut r,sink);assert_eq!(stage(&r),Some(TakeKettle),"cannot fill interact through remote sink");
            tap(&mut r,kettle);assert_eq!(stage(&r),Some(CarryToSink));
            tap(&mut r,sink);assert_eq!(stage(&r),Some(Water));
            work(&mut r,sink,6,true);
            let amount=r.kitchen.session.unwrap().amount;
            assert!(amount>0. && amount<1.);
            work(&mut r,sink,4,false);
            assert_eq!(r.kitchen.session.unwrap().amount,amount);
            for _ in 0..12{if stage(&r)!=Some(Water){break;}work(&mut r,sink,1,true);}
            assert_eq!(stage(&r),Some(TakeFilled));
            tap(&mut r,sink);assert_eq!(stage(&r),Some(ReturnKettle));
            tap(&mut r,kettle);assert_eq!(stage(&r),Some(SwitchKettle));
            assert_eq!(r.kitchen.galley.kettle,0.,"placing the kettle doesn't heat it");
            work(&mut r,kettle,9,false);
            tap(&mut r,kettle);
            assert!(r.kitchen.galley.kettle>0.);
        }
        assert_eq!(stage(&r),Some(Unwrap));
        tap(&mut r,Object::Tea(blend));assert_eq!(stage(&r),Some(CarryLeaves));
        tap(&mut r,pot);assert_eq!(stage(&r),Some(Leaves));
        work(&mut r,pot,11,true);
        if blend==0{
            assert_eq!(stage(&r),Some(Heat));
            r.eye=vec3(-2.,1.58,7.7);
            r.kitchen.step(4.1);
        }
        assert_eq!(stage(&r),Some(TakeHot));
        tap(&mut r,kettle);assert_eq!(stage(&r),Some(CarryHot));
        tap(&mut r,pot);assert_eq!(stage(&r),Some(Fill));
        let mut flow_ticks=0;
        let flow=|r:&mut Room| {
            let previous=r.kitchen.session.unwrap().amount;
            work(r,pot,1,true);
            stage(r)==Some(Steep) || r.kitchen.session.unwrap().amount>previous
        };
        for _ in 0..6{flow_ticks+=flow(&mut r) as usize;}
        let amount=r.kitchen.session.unwrap().amount;
        assert!(amount>0. && amount<1.);
        work(&mut r,pot,1,false);
        assert_eq!(r.kitchen.session.unwrap().amount,amount);
        assert!(!r.kitchen.session.unwrap().valve108,"releasing stops the visible stream");
        let stopped=r.prep_drink_pose();
        assert_eq!(stopped[3]%2.,0.);
        assert!((stopped[2]-amount).abs()<0.0001,"visible level holds when valve is closed");
        for _ in 0..24{
            if stage(&r)!=Some(Fill){break;}
            flow_ticks+=flow(&mut r) as usize;
        }
        assert_eq!(stage(&r),Some(Steep));
        assert!((15..=20).contains(&flow_ticks),"manual flow duration outside 1.5–2.0 s: {flow_ticks} ticks");
        assert!(r.prep_drink_pose()[3]%8.>=4.,"render phase preserves a full teapot while steeping");
        r.kitchen.step(3.4);
        let strength=r.kitchen.session.unwrap().amount;
        assert!(strength>0.55 && strength<1.);
        tap(&mut r,pot);
        assert!(r.motion.is_some() && r.kitchen.session.is_none());
        for _ in 0..225{r.tick(0.016);}
        assert_eq!(r.kitchen.cups,[true,true]);
        assert_eq!(r.kitchen.infusions,1);
        assert_eq!(r.kitchen.blend,blend);
        assert!((r.kitchen.served_strength-strength).abs()<0.001);
        assert_eq!(r.kitchen.galley.kettle,0.);
    }
    for a in [Action::Inspect,Action::On] {
        let mut r=Room::default();
        let machine=Object::Station(galley::MACHINE);
        r.kitchen_choice(machine,a);
        tap(&mut r,machine);
        assert_eq!(r.kitchen.galley.coffee,0.);
        work(&mut r,machine,5,false);
        tap(&mut r,machine);
        assert!(r.kitchen.session.is_none());
        assert!(r.motion.as_ref().is_some_and(|m|m.object==machine && m.action==a));
        for _ in 0..70{r.tick(0.016);}
        assert!(r.kitchen.galley.coffee>0.);
        assert_eq!(r.kitchen.galley.latte,a==Action::On);
        for _ in 0..40{r.kitchen.step(0.2);}
        assert_eq!(r.kitchen.galley.coffee,5.);
    }
    {
        use super::HandSide::{Left,Right};
        let mut room=Room::default();
        room.eye=vec3(-2.83,1.46,5.60);
        let mut s=Session::tea(Object::Tea(3),0,false);
        s.tea.as_mut().unwrap().stage=Water;
        s.drive108=1.;s.cargo108=vec3(-3.598,0.833,5.614);
        s.tap_hand109=1.;s.valve108=true;
        room.kitchen.session=Some(s);
        let [left,right]=room.prep_brew_hands109();
        let (l,side_l,gain_l,_)=left.expect("left steadies kettle");
        let (r,side_r,gain_r,_)=right.expect("right follows tap lever");
        assert!(matches!(side_l,Left) && matches!(side_r,Right));
        assert!(gain_l>0. && gain_r>0. && l.distance(r)>0.12);
        assert!((r.z-5.565).abs()<0.0001 && r.x>-3.806);
        assert_eq!(room.kitchen.galley.kettle,0.,"poses never commit actions");
        let mut closed=s;
        closed.tap_hand109=0.;closed.valve108=false;
        room.kitchen.session=Some(closed);
        assert!(room.prep_brew_hands109()[0].is_some() && room.prep_brew_hands109()[1].is_none());
        room.eye=vec3(-2.89,1.43,6.95);
        s.tea.as_mut().unwrap().stage=Fill;
        s.transfer108=2;room.kitchen.session=Some(s);
        let [left,right]=room.prep_brew_hands109();
        assert!(left.is_some() && right.is_some(),"kettle and handle receive separate grips");
        room.eye+=Vec3::X*2.;
        assert!(room.prep_brew_hands109().iter().all(Option::is_none),"no distal ghost hands");
    }
    cooking108::verify();
    Room::qa_tea_mug115();
    Room::qa_mug_transfer120();
    bar108::verify();
    qa123_beverages::verify();
    eprintln!("PREP101_OK three manual teas, cold and preheated kettle, serving, repeat, cancel, quick and gestures");
}


#[cfg(feature="room-dev")]
#[path="qa123_beverages.rs"]
mod qa123_beverages;

#[cfg(feature="room-dev")]
pub(super) fn verify_guest126(){
    qa123_beverages::verify126();
}

#[cfg(feature="room-dev")]
pub(super) fn verify_flow125(){
    qa123_beverages::verify125();
}

#[cfg(feature="room-dev")] impl Session {pub(super) fn wheel_test_target167(&self)->(Object,Action){(self.object,self.action)}}

#[cfg(feature="room-dev")]
pub(super) fn verify_food178() {
    let mut k=kitchen::Kitchen::default();
    assert!(k.control_action(Object::Pan,Action::On).is_some());
    assert!(k.fry.cooking && k.fry.pancake);
    k.fry.time=4.;
    assert!(k.control_action(Object::Pan,Action::Inspect).is_some());
    assert!(k.fry.flipped && !k.fry.plated);
    k.fry.time=8.;
    assert!(k.control_action(Object::Pan,Action::Inspect).is_some());
    assert!(k.fry.plated);
    assert!(k.control_action(Object::Plate,Action::Inspect).is_some());
    assert!(!k.fry.cooking && k.galley.dirty==1);
    eprintln!("PANCAKE178_NATIVE_STATE_OK");
    qa123_beverages::tea_matrix();
}

// Consuming E/primary or a station contact frame blocks ordinary controls,
// but only a genuinely pointer-driven overlay should release OS capture.
impl Room {
    pub(super) fn world_cooking_capture181(&self)->bool {
        self.kitchen.session.is_some_and(|s| !s.preview108 && cooking108::owns(s.task))
    }

    pub(super) fn cooking_cursor_modal181(&self,consumed:bool,was_spatial:bool)->bool {
        self.kitchen.galley.recipe_hud.picking ||
            (consumed && !was_spatial && !self.world_cooking_capture181())
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify_cooking_cursor181(){
    use egui::{Event,Modifiers,RawInput};
    let mut room=Room::default();
    let obj=Object::Appliance(Tool::Blender);
    let base=Tool::Blender.control();
    let mut aimed=false;
    for at in [base,base+vec3(-0.053,0.116,0.),base+vec3(-0.031,0.044,0.)] {
        for eye in [vec3(-2.62,1.58,6.47),vec3(-2.86,1.43,6.46),vec3(-2.78,1.58,6.67)] {
            let d=(at-eye).normalize();
            room.eye=eye;room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
            if room.aim(true).0==Some(obj){aimed=true;break;}
        }
        if aimed{break;}
    }
    assert!(aimed,"must aim at actual blender");
    room.kitchen.stock.held=Some(10);
    room.kitchen.session=Some(Session::new(obj,Action::Inspect,Blend));
    let ctx=egui::Context::default();
    let mut presses=0;
    let mut consumed=0;
    for i in 0..125{
        if i==72 {room.kitchen.stock.held=Some(2);}
        let key_at=i==0 || i==72 || i==116;
        let release=i==1 || i==73 || i==117;
        let k=if i>=116{Key::Escape}else{Key::E};
        let events=if key_at || release {vec![Event::Key{key:k,physical_key:Some(k),pressed:key_at,
            repeat:false,modifiers:Modifiers::NONE}]}else{Vec::new()};
        let input=RawInput{time:Some((i as f64+1.)*0.016),predicted_dt:0.016,events,..Default::default()};
        let _=ctx.run(input,|ctx|{
            let was=room.world_cooking_capture181();
            let used=room.prep_input(ctx,true);
            if used {consumed+=1;if key_at{presses+=1;}}
            assert!(!room.cooking_cursor_modal181(used,was),"cursor must stay captured on spatial frame {i}");
        });
        if i==0{assert!(room.kitchen.session.is_some_and(|s|s.valve108),"E starts the real Blender transfer");}
    }
    assert!(consumed>=20 && presses>=3 && room.kitchen.session.is_none(),"E, transfer, E and Esc must all run");
    assert!(room.cooking_cursor_modal181(true,false),"a non-spatial device panel can release the cursor");
    room.kitchen.galley.recipe_hud.picking=true;
    assert!(room.cooking_cursor_modal181(false,true),"book wins over old spatial activity, keeps mouse usable");
    eprintln!("COOK_CURSOR181_BLENDER_OK repeatedly consumed E, in-world transfer and Esc kept capture and cookbook retained mouse");
}
