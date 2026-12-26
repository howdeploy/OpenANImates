//! Physical cooking: the reticle selects real stations and opened ingredient trays.
use super::*;

const INGREDIENTS:[(&str,&str);4]=[("томаты","tomatoes"),("сыр","cheese"),("базилик","basil"),("грибы","mushrooms")];
const TOAST:[(&str,&str);3]=[("светлый","light"),("золотистый","golden"),("тёмный","dark")];
fn tr(s:(&'static str,&'static str))->&'static str {if russian(){s.0}else{s.1}}

pub(super) fn owns(t:Task)->bool {
    matches!(t,Egg|Batter|Flip|Herbs|Stir|Pizza|Blend|Toast|Rinse|Slice|Plate)
}

#[derive(Clone,Copy,Debug,PartialEq)]
enum Focus { Station, Ingredient(u8,bool) }

fn target(s:Session,aim:Option<Object>,g:&galley::Galley)->Option<Focus> {
    if aim==Some(s.object) {return Some(Focus::Station);}
    if matches!(s.task,Pizza|Herbs) {
        if let Some(Object::Station(i @ 0..=3))=aim {
            let open=g.open[i] && g.slide[i]>0.96;
            if s.task==Pizza || open {return Some(Focus::Ingredient(i as u8,open));}
        }
    }
    None
}

fn tray_point(room:&Room,i:u8)->Vec3 {
    // When open, use the front edge of the actual moving ingredient tray.
    room.kitchen.galley.point(i as usize)+vec3(-0.042,0.05,0.)
}

fn site(s:Session,room:&Room)->Vec3 {
    match s.object {
        Object::Pan=>kitchen::PAN+vec3(0.,0.03,0.),
        Object::Stove=>kitchen::POT+vec3(0.,0.05,0.),
        Object::Station(galley::OVEN)=>vec3(-3.336,0.351,7.447),
        Object::Station(i)=>room.kitchen.galley.point(i)+Vec3::Y*0.032,
        Object::Appliance(tool)=>tool.control()+Vec3::Y*0.04,
        Object::Snack=>super::super::snacks::GRIP_POINT+Vec3::Y*0.031,
        _=>room.eye,
    }
}

fn contact_site(s:Session,room:&Room,focus:Focus)->Vec3 {
    if let Focus::Ingredient(i,_)=focus{return tray_point(room,i);}
    match s.task {
        Flip=>kitchen::PAN+vec3(0.19,0.015,0.),
        Rinse=>vec3(-3.554,1.025,5.614+0.035*s.points[5].x),
        Batter|Stir=>{
            let a=s.points[5].x;
            site(s,room)+vec3(0.045*a.cos(),0.008,0.052*a.sin())
        }
        _=>site(s,room),
    }
}

fn choose(s:&mut Session,i:u8) {
    s.transfer108=i.min(3)+1;
    s.angle=Some(i.min(3) as f32); // exact moving drawer the hand contacted
    s.drive108=1.;s.valve108=false;
}
fn ingredient(s:Session)->Option<u8>{s.transfer108.checked_sub(1)}
fn add(s:&mut Session,i:u8) {
    s.choice=i.min(3);
    s.add(vec2(0.,0.));
    s.transfer108=0;
}

#[derive(Clone,Copy,Default)]
struct Input {
    press:bool, held:bool, quick:bool, submit:bool, delta:egui::Vec2, dt:f32, cycle:bool,
}
#[derive(Clone,Copy,Debug,PartialEq)]
enum Effect { Wait, Open(u8), Commit, Quick }

// Accumulate signed angular travel, not raw mouse distance. Straight
// scrubbing and alternating quarter turns cannot masquerade as stirring.
fn stir_turn109(s:&mut Session,d:egui::Vec2){
    let old=if s.points[4].length_sq()<0.01{vec2(42.,0.)}else{s.points[4]};
    let q=old+d;
    let len=q.length();
    let next=if len>75.{q*(75./len)}else{q};
    s.points[4]=next;
    if len<13.{s.angle=None;return;}
    let angle=next.y.atan2(next.x);
    let previous=s.angle.or_else(||(old.length()>13.).then_some(old.y.atan2(old.x)));
    s.angle=Some(angle);
    if let Some(previous)=previous{
        let da=angle-previous;
        let winding=da.sin().atan2(da.cos()).clamp(-0.68,0.68);
        s.points[3].x=(s.points[3].x+winding).clamp(-5.85,5.85);
    }
    s.points[5].x=angle;
    s.amount=(s.points[3].x.abs()/5.65).min(1.);
}

fn rinse_signal109(reach:f32,scrub:f32,valve:bool)->f32 {
    -(1.+4.*(reach.clamp(0.,1.)*127.).round()+if valve{2.}else{0.}
        +(scrub.clamp(-1.,1.)+1.)*0.25)
}

fn feed(s:&mut Session,focus:Focus,i:Input)->Effect {
    if let Focus::Ingredient(index,open)=focus {
        if !i.press && !i.submit{return Effect::Wait;}
        if !open{return Effect::Open(index);}
        choose(s,index);
        // Remember last actual reach anchor while it decays.
        s.points[5].y=index as f32+1.;
        return Effect::Wait;
    }
    if i.quick{return Effect::Quick;}
    let work=i.press || i.submit || i.held;
    s.points[5].y=0.;
    if work && ingredient(*s).is_none(){s.drive108=(s.drive108+i.dt*5.5).min(1.);}
    match s.task{
        Pizza|Herbs=>{
            if i.press || i.submit {
                if i.submit && ingredient(*s).is_none() && (s.task==Herbs || s.taps>0){return Effect::Commit;}
                if ingredient(*s).is_some(){
                    s.valve108=true;s.drive108=0.;
                }else if s.task==Herbs{
                    add(s,2); // pinch available at the pot, not a carried prop
                    if s.taps>=s.task.clicks(){return Effect::Commit;}
                    s.drive108=0.42;
                }
            }
        }
        Toast=>{
            if i.cycle{s.choice=(s.choice+1)%3;}
            if i.press || i.submit{return Effect::Commit;}
        }
        Blend=>{
            if (i.press || i.submit) && s.bits==3{return Effect::Commit;}
        }
        _=>{
            // Keyboard is an accessible physical action. The same existing
            // validated animation follows either tap or mouse progress.
            if i.submit{return Effect::Commit;}
            if i.held {
                let len=i.delta.length();
                let d=if len>42.{i.delta*(42./len)}else{i.delta};
                let gain=match s.task {
                    Egg|Slice|Plate=>d.x.max(0.)/99.,
                    Flip=>(-d.y).max(0.)/61.,
                    Rinse=>d.x.abs()/184.,
                    _=>0.,
                };
                if s.task.rotary(){
                    stir_turn109(s,d);
                }else{
                    if s.task==Rinse{
                        s.points[5].x=(s.points[5].x+d.x*0.018).clamp(-1.,1.);
                    }
                    s.amount=(s.amount+gain).min(1.);
                }
                if s.amount>=1.{return Effect::Commit;}
            }
        }
    }
    Effect::Wait
}

fn advance_drop(s:&mut Session,dt:f32)->Effect {
    if !s.valve108{return Effect::Wait;}
    s.drive108=(s.drive108+dt*3.45).min(1.);
    if s.drive108<1. {return Effect::Wait;}
    s.valve108=false;s.drive108=0.;s.angle=None;
    if let Some(i)=ingredient(*s){add(s,i);}
    if s.taps>=s.task.clicks(){Effect::Commit}else{Effect::Wait}
}

impl Room {
    pub(in super::super) fn cooking108_spatial(&self)->bool{
        self.kitchen.session.is_some_and(|s|owns(s.task))
    }
    pub(in super::super) fn cooking108_oven_ray(&self,origin:Vec3,ray:Vec3,hit:Option<Object>,nearest:f32,limit:f32)->Option<f32>{
        let g=&self.kitchen.galley;
        let staged=self.kitchen.session.is_some_and(|s|s.task==Pizza);
        if !g.open[galley::OVEN] || g.slide[galley::OVEN]<0.96 || !(staged || g.oven>0.)
           || g.meal==3 || origin.x<=-3.207 || ray.x>=-0.03 || ray.y>=-0.025 {return None;}
        // Actual tray x = authored centre + its rendered .164m rail travel.
        let slide=super::super::smooth(((g.slide[galley::OVEN]-0.73)/0.27).clamp(0.,1.));
        let centre_x=-3.50+0.164*slide;
        let t=(0.351-origin.y)/ray.y;
        if !t.is_finite() || t<=0. || t>=limit{return None;}
        let p=origin+ray*t;
        if (p.x-centre_x)*(p.x-centre_x)+(p.z-7.447)*(p.z-7.447)>0.168f32.powi(2){return None;}
        if t<=nearest{return Some(t);}
        // Only remove a false hit on the coarse counter front. Never promote
        // a ray through a real door, worktop, shelf, knob, or another object.
        if hit!=Some(Object::Kitchen){return None;}
        let front=origin+ray*nearest;
        if (front.x+3.207).abs()>0.009 || !(0.252..=0.581).contains(&front.y)
            || (front.z-7.447).abs()>=0.202{return None;}
        let frame_t=(-3.263-origin.x)/ray.x;
        if frame_t<t{
            let frame=origin+ray*frame_t;
            if !(0.248..=0.582).contains(&frame.y) || (frame.z-7.447).abs()>=0.205{return None;}
        }
        Some(t)
    }

    fn cooking108_focus(&self,s:Session,raw:Option<Object>)->Option<Focus>{
        if self.seat.is_some() || self.flight.is_some() || self.motion.is_some()
            || self.wheel.is_some(){return None;}
        let f=target(s,raw,&self.kitchen.galley)?;
        if !s.preview108 && !(s.task==Blend && self.kitchen.stock.held.is_some()) && !self.available(s.object).contains(&s.action){return None;}
        if self.eye.distance(contact_site(s,self,f))>self.settings.reach_m.min(1.94){return None;}
        Some(f)
    }
    pub(in super::super) fn cooking108_owns_aim(&self,raw:Option<Object>)->bool{
        self.kitchen.session.filter(|s|owns(s.task))
            .is_some_and(|s|self.cooking108_focus(s,raw).is_some())
    }

    /// Manual visual path: no soap/water counters or stock are consumed yet.
    fn rinse_live109(&self)->Option<(f32,f32,bool)>{
        let s=self.kitchen.session.filter(|s|s.task==Rinse && s.drive108>0.005)?;
        if self.motion.is_some() || self.kitchen.galley.wash>0.{return None;}
        let reach=super::super::smooth(s.drive108);
        Some(((reach*127.).round()/127.,s.points[5].x,s.lock108))
    }
    pub(in super::super) fn rinse_produce_pose109(&self)->Option<(f32,f32)>{
        if !self.kitchen.carrying(){return None;}
        if let Some((travel,scrub,_))=self.rinse_live109(){return Some((travel,scrub));}
        let g=&self.kitchen.galley;
        if self.motion.is_some() || g.sink_job!=galley::SinkJob::Produce || g.wash<=0. {return None;}
        let t=(1.-g.wash/galley::SINK_RINSE).clamp(0.,1.);
        let u=super::super::smooth((t/0.30).clamp(0.,1.));
        let d=super::super::smooth(((t-0.70)/0.30).clamp(0.,1.));
        Some((u*(1.-d),0.))
    }
    /// Render-only raw pizza: existing oven clock/heat stays untouched.
    pub(in super::super) fn cooking108_galley_pose(&self)->[[f32;4];6]{
        let g=&self.kitchen.galley;
        let mut pose=g.pose();
        if let Some((reach,scrub,water))=self.rinse_live109(){
            let job=if self.kitchen.carrying(){galley::SinkJob::Produce}else{galley::SinkJob::Plate};
            pose[2][0]=rinse_signal109(reach,scrub,water);
            pose[4][2]=((pose[4][2] as u8 & !6) | (2*job as u8)) as f32;
        }
        if let Some(s)=self.kitchen.session.filter(|s|s.task==Pizza){
            if g.oven==0. && g.open[galley::OVEN] && g.slide[galley::OVEN]>0.94 && g.meal!=3{
                pose[1][1]=-1.;
                pose[1][2]=(s.bits&15) as f32;
            }
        }
        pose
    }
    fn cooking108_commit(&mut self,s:Session,how:Effect)->bool{
        if !matches!(how,Effect::Commit|Effect::Quick)
            || self.motion.is_some() || !self.available(s.object).contains(&s.action){return false;}
        if how==Effect::Commit {
            match s.task{
                Pizza=>self.kitchen.galley.toppings=s.bits,
                Herbs=>self.kitchen.soup_season=s.bits,
                Toast=>self.kitchen.toast_level=s.choice,
                Rinse if s.amount>=1.=>{
                    // Manual scrub already took place: invoke the same real
                    // sink switch, then run its settling/stock update once.
                    let _=self.kitchen.station_use(galley::SINK,Action::Inspect);
                    if self.kitchen.galley.wash>0. {
                        self.kitchen.galley.wash=0.48*galley::SINK_RINSE;
                        return true;
                    }
                }
                _=>{},
            }
        }
        self.act(s.object,actions::Step::plain(s.action),self.settings.gesture);
        if s.task==Blend{
            if !self.motion.as_ref().is_some_and(|m|m.object==s.object && m.action==s.action){
                return false;
            }
            if s.bits==3{
                self.kitchen.galley.appliances.blender_pending120=Some(
                    super::super::appliances::BlenderPending120{
                        mask:s.blend_loaded115,fruit:s.choice+1,
                        pose:s.blend_vessel112().expect("the loaded blender has an authored vessel pose"),
                    });
            }
        }
        true
    }

    pub(super) fn cooking108_input(&mut self,ctx:&egui::Context,mut s:Session)->bool {
        let raw=self.aim(true).0;
        let focus=self.cooking108_focus(s,raw);
        let (m,dt)=ctx.input(|i|(i.modifiers,i.stable_dt.clamp(0.,0.085)));
        if s.task==Blend && s.valve108{
            s.drive108=(s.drive108+dt/0.72).min(1.);
            if s.drive108>=1.{
                let carried=self.kitchen.stock.held;
                if let Some(bit)=self.kitchen.stock.load_blender(){
                    s.bits|=bit;
                    if let Some(id)=carried{s.blend_loaded115|=1<<id;}
                }
                s.valve108=false;s.drive108=0.;s.transfer108=0;
            }
            self.kitchen.session=Some(s);
            return true;
        }
        if s.valve108 {
            let landed=advance_drop(&mut s,dt);
            if landed==Effect::Commit && self.cooking108_commit(s,landed){
                self.kitchen.session=None;
            }else{self.kitchen.session=Some(s);}
            // A brief treatment contact like existing hand actions; no modal.
            return true;
        }
        s.drive108=(s.drive108-dt*2.8).max(0.);
        let Some(f)=focus else {
            s.lock108=false;
            self.kitchen.session=Some(s);
            return false;
        };
        let input=ctx.input_mut(|i| Input{
            press:i.pointer.primary_pressed(),
            held:i.pointer.primary_down(),
            quick:m==egui::Modifiers::NONE && i.consume_key(m,Key::Enter),
            submit:m==egui::Modifiers::NONE && i.consume_key(m,Key::E),
            delta:i.pointer.motion().unwrap_or_else(||i.pointer.delta()),
            cycle:s.task==Toast && i.raw_scroll_delta.y.abs()>0.01,
            dt,
        });
        // A held button that started elsewhere cannot carry over into the station.
        if input.press && f==Focus::Station{s.lock108=true;}
        if !input.held{s.lock108=false;}
        let input=Input{held:input.held && s.lock108, ..input};
        if s.task==Blend && (input.press||input.submit||input.quick) && (s.bits!=3 || self.kitchen.stock.held.is_some()){
            let bit=match self.kitchen.stock.held{Some(5|10|11)=>1,Some(2)=>2,_=>0};
            if bit!=0 && s.bits&bit==0 {
                if bit==1{s.choice=match self.kitchen.stock.held{Some(10)=>1,Some(11)=>2,_=>0};}
                s.valve108=true;s.drive108=0.;
                s.transfer108=self.kitchen.stock.held.map_or(0,|id|id as u8+1);
                self.kitchen.session=Some(s);
            }else if self.kitchen.stock.held.is_some(){
                self.notice(tr(("Верни лишнюю упаковку на место","Return the extra package")).into());
            }else if input.quick && s.bits==0 {
                if self.cooking108_commit(s,Effect::Quick){self.kitchen.session=None;}
            }else{
                self.notice(self.blend_goal112(s).0.into());
            }
            return true;
        }
        let previous=s.points[3].x;
        let how=feed(&mut s,f,input);
        if s.task==Stir && f==Focus::Station && input.held &&
            (s.points[3].x-previous).abs()>0.0001{
            self.kitchen.stir_soup115(s.points[5].x);
        }
        let mut consumed=match how{
            Effect::Open(i)=>{
                let o=Object::Station(i as usize);
                if self.available(o).contains(&Action::Inspect){
                    self.act(o,actions::Step::plain(Action::Inspect),self.settings.gesture);
                    true
                }else{false}
            }
            Effect::Commit|Effect::Quick=>{
                if self.cooking108_commit(s,how){self.kitchen.session=None;return true;}
                false
            }
            Effect::Wait=>false,
        };
        consumed|=input.press || input.submit || input.held;
        self.kitchen.session=Some(s);
        consumed
    }

    pub(in super::super) fn cooking108_hand(&self,pose:&mut super::super::interior::Pose){
        if self.motion.is_some(){return;}
        let Some(s)=self.kitchen.session.filter(|s|owns(s.task) && (!s.preview108 || s.task==Rinse)) else{return;};
        if let Some(i)=ingredient(s){
            let hand=super::super::HandSide::Right;
            let ease=super::super::smooth(s.drive108.clamp(0.,1.));
            let relaxed=self.eye+self.rotation()*vec3(0.185,-0.196,-0.405);
            let drop=site(s,self)+vec3(0.022,0.029,0.);
            let from=tray_point(self,s.angle.unwrap_or(i as f32) as u8);
            let at=if s.valve108{relaxed.lerp(drop,ease)+Vec3::Y*(0.058*(std::f32::consts::PI*ease).sin())}
                   else{relaxed.lerp(from,ease)+Vec3::Y*(0.05*(std::f32::consts::PI*ease).sin())};
            pose.brew_hands109=true;
            let view_rot=super::super::interior::palm_frame(Vec3::Y,self.rotation()*Vec3::NEG_Z);
            let surface_rot=super::super::interior::palm_frame(-Vec3::Y,-Vec3::X);
            let rot=view_rot.slerp(surface_rot,ease);
            pose.reach(Mat4::from_rotation_translation(rot,at)*hand.mirror(),[if pose.contact[0]==21. && pose.contact[3]!=hand.sign(){23.}else{21.},1.,10.+i as f32,hand.sign()]);
            return;
        }
        if s.drive108<=0.005{return;}
        let focus=if s.points[5].y>=1. {
            Focus::Ingredient((s.points[5].y as u8).saturating_sub(1).min(3),true)
        }else{Focus::Station};
        let at=contact_site(s,self,focus);
        if let Some((travel,scrub,_))=self.rinse_live109(){
            if !self.kitchen.carrying() && self.kitchen.galley.dirty>0{
                // Match the uppermost authored plate's actual translation.
                let index=self.kitchen.galley.rack_count().saturating_sub(1);
                let rack=vec3(-3.305,0.933+0.016*index as f32,5.190);
                let mut plate=rack.lerp(vec3(-3.598,1.006,5.614),travel);
                plate.y+=0.012*(std::f32::consts::PI*travel).sin();
                plate.z+=0.035*scrub*travel;
                let left=super::super::HandSide::Left;
                let rot=super::super::interior::palm_frame(Vec3::Y,Vec3::X);
                pose.brew_hands109=true;
                pose.reach(Mat4::from_rotation_translation(rot,plate+vec3(0.058,0.012,-0.059))*left.mirror(),
                    [21.,(travel*1.2).min(1.),5.,left.sign()]);
            }
        }
        let strength=super::super::smooth(s.drive108)*(1.-super::super::smooth(((self.eye.distance(at)-1.18)/0.28).clamp(0.,1.)));
        if strength<0.002{return;}
        pose.brew_hands109=true;
        let hand=super::super::HandSide::Right;
        let relaxed=self.eye+self.rotation()*vec3(0.24,-0.36,-0.32);
        let palm=relaxed.lerp(at+vec3(0.023,0.016,0.),strength.max(0.25));
        let q=super::super::interior::palm_frame(-Vec3::Y,-Vec3::X);
        pose.reach(Mat4::from_rotation_translation(q,palm)*hand.mirror(),[if pose.contact[0]==21. && pose.contact[3]!=hand.sign(){23.}else{21.},strength,5.,hand.sign()]);
    }

    fn blend_goal112(&self,s:Session)->(&'static str,Object,Vec3){
        let k=&self.kitchen;
        let station=(s.object,Tool::Blender.control());
        let at=|words| (tr(words),station.0,station.1);
        if let Some(id)=k.stock.held{
            return match id{
                10|11 if s.bits&1==0=>at(("Добавь фрукт в блендер","Add fruit to the blender")),
                5 if s.bits&1==0=>at(("Добавь ягоды в блендер","Add berries to the blender")),
                2 if s.bits&2==0=>at(("Добавь йогурт в блендер","Add yogurt to the blender")),
                _=> (tr(("Верни упаковку на полку","Return the package")),Object::Fridge(if (4..=6).contains(&id){0}else{1}),k.grip(if (4..=6).contains(&id){0}else{1})),
            }
        }
        if s.bits==3{return at(("Включи блендер","Start the blender"));}
        if k.stock.board_busy(){return (tr(("Освободи доску","Clear the prep board")),Object::StockLanding,kitchen::BOARD);}
        let id=if s.bits&1!=0{2}else{k.stock.smoothie_fruit112(k.doors)};
        let d=if id==5{0}else{1};
        let door=|words| (tr(words),Object::Fridge(d),k.grip(d));
        if d==0 && k.stock.slide[0]<0.001 {
            for j in 1..3{if k.stock.slide[j]>0.001{return (tr(("Задвинь ящик морозилки","Close the open drawer")),Object::FreezerTray(j),k.stock.grip(j));}}
        }
        if k.stock.restock_needed(id){
            if d==0 && !k.stock.lower_clear(){return (tr(("Задвинь ящик","Close the drawer")),Object::FreezerTray(0),k.stock.grip(0));}
            return door(("Закрой дверцу для пополнения","Close the door to restock"));
        }
        if k.doors[d]<[0.93,0.72][d]{return if d==0{door(("Открой морозилку за ягодами","Open the freezer for berries"))}else if id>=10{door(("Открой холодильник за фруктами","Open the fridge for fruit"))}else{door(("Открой холодильник за йогуртом","Open the fridge for yogurt"))};}
        if d==0 && k.stock.slide[0]<0.99{return (tr(("Выдвини нижний ящик","Open the bottom drawer")),Object::FreezerTray(0),k.stock.grip(0));}
        let o=Object::StockFood(id);
        (if id==5{tr(("Возьми пакет ягод","Take frozen berries"))}else if id>=10{tr(k.stock.fruit_prompt145(k.doors))}else{tr(("Возьми йогурт сверху","Take yogurt from the top shelf"))},o,self.stock_prompt_anchor108(o).unwrap_or(k.grip(d)))
    }
    pub(super) fn cooking108_view(&mut self,ui:&mut egui::Ui,rect:Rect,matrix:Mat4,s:Session){
        let aim=self.aim(true).0;
        let p=ui.painter().with_clip_rect(rect);
        let focus=self.cooking108_focus(s,aim).or(s.preview108.then_some(Focus::Station));
        if let Some(f)=focus {
            let word=match f{
                Focus::Ingredient(i,false)=>format!("{}: {}",tr(("Открыть отсек","Open tray")),tr(INGREDIENTS[i as usize])),
                Focus::Ingredient(i,true)=>format!("{}: {}",tr(("Взять","Take")),tr(INGREDIENTS[i as usize])),
                Focus::Station=>match s.task {
                    Pizza=>if let Some(k)=ingredient(s){format!("{}: {}",tr(("Добавить","Add")),tr(INGREDIENTS[k as usize]))}
                          else if s.bits!=0{tr(("Запечь пиццу","Bake pizza")).into()}
                          else{tr(("Открыть ящики с начинкой","Open topping drawers")).into()},
                    Herbs=>if let Some(k)=ingredient(s){format!("{}: {}",tr(("Добавить","Add")),tr(INGREDIENTS[k as usize]))}
                           else if s.taps==0{tr(("Добавить овощи","Load vegetables")).into()}
                           else{tr(("Положить овощи в кастрюлю","Load the pot")).into()},
                    Blend if s.valve108=>String::new(),
                    Blend if self.kitchen.stock.held.is_some()=>tr(("Добавить","Add")).into(),
                    Blend if s.bits==3=>tr(("Смешать","Blend")).into(),
                    Blend=>String::new(),
                    Toast=>format!("{}: {}",tr(("Поставить тост","Start toaster")),tr(TOAST[(s.choice%3) as usize])),
                    _=>s.task.title(russian()).into(),
                },
            };
            let key=(!word.is_empty() && !(s.task==Pizza && f==Focus::Station && s.taps==0 && ingredient(s).is_none())).then_some("E");
            let anchor=if s.task==Blend{super::super::wheel::blender_anchor113(rect,matrix)}
                else if let Focus::Ingredient(i,_)=f{tray_point(self,i)}else{site(s,self)};
            if self.show_interaction_hints && !word.is_empty(){super::super::wheel::world_action115(&p,rect,matrix,anchor,&word,key,1.);}
        }
        let controls=match (s.task,focus){
            (Blend,Some(Focus::Station)) if !s.valve108 && s.bits==0 && self.kitchen.stock.held.is_none()=>
                tr(("Enter  Быстро · Esc  Отмена","Enter  Quick · Esc  Cancel")),
            (Toast,Some(Focus::Station))=>
                tr(("Колёсико  Прожарка · ЛКМ / E  Начать · Esc  Отмена","Scroll  Browning · LMB / E  Start · Esc  Cancel")),
            (Herbs,Some(Focus::Station)) if ingredient(s).is_none()=>
                tr(("ЛКМ  Приправить · E  В кастрюлю · Esc  Отмена","LMB  Season · E  Load the pot · Esc  Cancel")),
            (Egg|Flip|Stir|Batter|Plate|Rinse|Slice,Some(Focus::Station))=>
                tr(("Зажми ЛКМ и двигай мышью · E  Выполнить · Esc  Отмена","Hold LMB and move mouse · E  Perform · Esc  Cancel")),
            (_,Some(Focus::Ingredient(..)))=>tr(("ЛКМ / E  Выбрать · Esc  Отмена","LMB / E  Select · Esc  Cancel")),
            _=>tr(("Esc  Отмена","Esc  Cancel")),
        };
        prep_keys118(self,&p,rect,controls);
        if self.show_interaction_objectives && self.eye.x< -1.05 && (3.40..8.90).contains(&self.eye.z){
            if s.task==Blend{
                if s.valve108{
                    let obj=s.object;
                    super::super::wheel::ingredient_objective119(&p,rect,
                        tr(("Добавляем в блендер","Adding to the blender")),obj,true);
                    if self.show_interaction_hints{
                        let vessel=Tool::Blender.control();
                        if self.world_prompt_visible108(vessel,obj){
                            let anchor=super::super::wheel::blender_anchor113(rect,matrix);
                            super::super::wheel::vessel_progress119(&p,rect,matrix,anchor,s.drive108);
                        }
                    }
                    return;
                }
                let (line,obj,pos)=self.blend_goal112(s);
                super::super::wheel::ingredient_objective119(&p,rect,line,obj,true);
                if focus.is_none() || obj!=s.object{
                    let label=match obj{
                        Object::StockFood(5)=>tr(("Пакет ягод","Frozen berries")),
                        Object::StockFood(10)=>tr(("Яблоко","Apple")),
                        Object::StockFood(11)=>tr(("Апельсин","Orange")),
                        Object::StockFood(2)=>tr(("Йогурт","Yogurt")),
                        Object::Appliance(Tool::Blender)=>tr(("Блендер","Blender")),
                        Object::Fridge(0)=>tr(("Морозилка","Freezer")),
                        Object::Fridge(_)=>tr(("Холодильник","Fridge")),
                        _=>line,
                    };
                    let _=self.ingredient_locator119(&p,rect,matrix,obj,pos,label);
                    // The current objective stays the strongest label; other
                    // valid ingredients get compact in-world markers, never through a door.
                    if matches!(obj,Object::StockFood(5|10|11)){
                        for alt in [5,10,11]{
                            let alt_obj=Object::StockFood(alt);
                            if alt_obj==obj || !self.smoothie_visible_fruit144(alt){continue;}
                            if let Some(at)=self.stock_prompt_anchor108(alt_obj){
                                self.ingredient_alternative144(&p,rect,matrix,alt_obj,at,pos);
                            }
                        }
                    }
                }
                return;
            }
            if focus.is_none(){
                if s.task==Pizza && s.taps==0 && ingredient(s).is_none(){
                    let idx=(0..4).find(|&i|self.kitchen.galley.open[i]).unwrap_or(0);
                    self.guide112(&p,rect,matrix,Object::Station(idx),tray_point(self,idx as u8));
                }else{self.guide112(&p,rect,matrix,s.object,site(s,self));}
            }
            let goal=match s.task{
                Pizza if ingredient(s).is_some()=>tr(("К противню в духовке","Go to the oven tray")),
                Pizza if s.taps==0=>tr(("Выбери начинку в выдвижном ящике","Choose a topping in a drawer")),
                Pizza=>tr(("Добавь ещё начинку или запеки пиццу","Add another topping or start baking")),
                Herbs if s.taps==0=>tr(("Отнеси овощи к кастрюле","Bring the vegetables to the pot")),
                Egg=>tr(("Потяни вправо, чтобы разбить яйцо","Drag right to crack the egg")),
                Flip=>tr(("Потяни вверх, чтобы перевернуть блин","Drag up to flip the pancake")),
                Stir|Batter=>tr(("Зажми ЛКМ и мешай по кругу","Hold LMB and stir in circles")),
                Plate=>tr(("Потяни вправо к тарелке","Drag right to plate")),
                Rinse=>tr(("Под струёй двигай мышью влево и вправо","Scrub left and right under the tap")),
                Toast=>tr(("Колёсиком выбери прожарку, нажми E","Scroll to choose browning, press E")),
                Slice=>tr(("Проведи вправо, чтобы разрезать","Drag right to slice")),
                _=>s.task.title(russian()),
            };
            super::super::wheel::objective_hint108(&p,rect,goal);
        }
    }
}

#[cfg(feature="room-dev")]
fn smoothie_flow120(){
    let blender=Tool::Blender;
    let object=Object::Appliance(blender);
    let phase=|r:&Room| (r.kitchen.galley.appliances.running(blender),r.kitchen.galley.appliances.ready(blender));
    let aim=|r:&mut Room,eye:Vec3,at:Vec3|{
        r.eye=eye;let d=(at-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    };
    let wait=|r:&mut Room,n:usize|{for _ in 0..n{r.tick(0.016);}};
    let rect=Rect::from_min_size(egui::Pos2::ZERO,vec2(960.,600.));
    for ending in 0..4{
        let ctx=egui::Context::default();
        let frame=|r:&mut Room,key:Option<Key>|{
            let events=key.map_or_else(Vec::new,|key|vec![
                egui::Event::Key{key,physical_key:Some(key),pressed:true,repeat:false,modifiers:egui::Modifiers::NONE}]);
            let raw=egui::RawInput{screen_rect:Some(rect),predicted_dt:0.016,events,..Default::default()};
            let _=ctx.run(raw,|ctx|{
                if r.wheel.is_some(){
                    egui::CentralPanel::default().show(ctx,|ui|r.hud(ui,rect,true,true,r.eye,Mat4::IDENTITY));
                }else if !r.prep_input(ctx,true){
                    ctx.input(|i|r.compact_interaction_input(i,rect));
                }
            });
            if let Some(key)=key{
                let event=egui::Event::Key{key,physical_key:Some(key),pressed:false,repeat:false,modifiers:egui::Modifiers::NONE};
                let _=ctx.run(egui::RawInput{events:vec![event],..Default::default()},|_|{});
            }
        };
        let mut r=Room::default();
        let b=blender.control();
        let spot=vec3(-2.64,1.58,b.z);
        aim(&mut r,spot,b);
        assert!(r.target()==Some(object));
        frame(&mut r,Some(Key::E));assert!(r.manual_blend112());
        let fridge=Object::Fridge(1);
        let handle=r.kitchen.grip(1);
        aim(&mut r,kitchen::ROOM_FRIDGE_PROBE,handle);
        assert!(r.target()==Some(fridge) && r.kitchen.doors[1]==0.);
        frame(&mut r,Some(Key::E));wait(&mut r,127);
        assert!(r.kitchen.doors[1]>0.99 && r.motion.is_none());
        for i in [10,2]{
            let item=Object::StockFood(i);
            let at=r.stock_prompt_anchor108(item).expect("real visible stock anchor");
            aim(&mut r,vec3(-2.42,1.58,3.99),at);
            assert!(r.target()==Some(item),"stock ray {i}");
            frame(&mut r,Some(Key::E));wait(&mut r,120);
            assert_eq!(r.kitchen.stock.held,Some(i));
            aim(&mut r,spot,b);
            frame(&mut r,Some(Key::E));
            if i==2 && ending==0{
                frame(&mut r,Some(Key::Escape));
                assert!(!r.kitchen.stock.restock_needed(10) && r.kitchen.stock.held==Some(2));
                assert!(r.kitchen.session.is_none() && phase(&r)==(false,false));
                break;
            }
            for _ in 0..62{frame(&mut r,None);wait(&mut r,1);}
            assert!(r.kitchen.stock.held.is_none() && r.kitchen.stock.restock_needed(i));
        }
        if ending==0{continue;}
        frame(&mut r,Some(Key::E));
        assert!(r.kitchen.session.is_none() && r.kitchen.galley.appliances.blender_pending120.is_some());
        assert!(r.motion.as_ref().is_some_and(|m|m.object==object) && phase(&r)==(false,false));
        if ending==1{
            frame(&mut r,Some(Key::Escape));
            assert!(r.motion.is_none() && r.kitchen.galley.appliances.blender_pending120.is_none());
            assert!(r.kitchen.stock.held.is_none());
            assert!([10,2].into_iter().all(|i|!r.kitchen.stock.restock_needed(i)));
            continue;
        }
        wait(&mut r,66);
        assert!(r.motion.is_none() && phase(&r)==(true,false));
        assert!(r.kitchen.galley.appliances.blender_pending120.is_none());
        assert_eq!(r.kitchen.galley.appliances.fruit112,2);
        if ending==2{
            frame(&mut r,Some(Key::E));wait(&mut r,50);
            assert_eq!(phase(&r),(false,false));
            assert_eq!(r.kitchen.galley.appliances.fruit112,0);
            assert!([10,2].into_iter().all(|i|r.kitchen.stock.restock_needed(i)));
            continue;
        }
        wait(&mut r,280);
        assert_eq!(phase(&r),(false,true));
        assert!(r.target()==Some(object));
        frame(&mut r,Some(Key::E));
        assert!(r.wheel==Some(object),"ready Blender exposes consume and clear");
        let index=r.actions(object).iter().position(|c|c.action==Action::Inspect).expect("real sip action");
        frame(&mut r,Some([Key::Num1,Key::Num2][index]));
        assert!(r.wheel.is_none() && r.motion.as_ref().is_some_and(|m|m.object==object && m.duration>1.2));
        wait(&mut r,67);
        assert!(r.appliance_pose().0[blender.index()][3]>0.3,"serving drains the authored blender vessel");
        wait(&mut r,70);
        assert_eq!(phase(&r),(false,false));
        assert_eq!(r.kitchen.galley.dirty,1);
        assert_eq!(r.kitchen.galley.appliances.fruit112,0);
        assert!([10,2].into_iter().all(|i|r.kitchen.stock.restock_needed(i)));
    }
    eprintln!("SMOOTHIE120_FLOW_OK closed door, E pickups/transfer/start, both Esc rollbacks, committed stop, radial serving/sip and one dirty vessel");
}

#[cfg(feature="room-dev")]
pub(super) fn verify(){
    smoothie_flow120();
    // Exercise the actual prep input owner with a stove ray, an egui LMB
    // press and raw circular motion, rather than poking the visual fixture.
    let mut soup=Room::default();
    soup.kitchen.phase=Phase::Loaded;
    soup.eye=vec3(-2.58,1.56,7.57);
    let ray=(kitchen::POT-soup.eye).normalize();
    soup.yaw=(-ray.x).atan2(-ray.z);soup.pitch=ray.y.asin();
    assert!(soup.aim(true).0==Some(Object::Stove),"live stir ray");
    soup.kitchen_choice(Object::Stove,Action::On);
    assert!(soup.kitchen.session.is_some_and(|s|s.task==Stir));
    let live=egui::Context::default();
    let events=vec![
        egui::Event::PointerButton{pos:egui::pos2(400.,300.),button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE},
        egui::Event::MouseMoved(vec2(-14.,21.)),
    ];
    let _=live.run(egui::RawInput{events,..Default::default()},|ctx|assert!(soup.prep_input(ctx,true)));
    assert!(soup.kitchen.prep_pose115()[2]>0.9,"real mouse stir reaches soup surface");
    soup.kitchen.step(0.08);
    assert!(soup.kitchen.utensil_motion115().is_some());
    assert!(!soup.kitchen.powered,"partial stir must not prematurely commit");
    eprintln!("STIR118_MOUSE_OK real stove ray + LMB + raw motion drives soup");
    let mut toaster=Room::default();
    let tool=Tool::Toaster;
    let obj=Object::Appliance(tool);
    let control=tool.control();
    toaster.eye=vec3(-2.57,1.58,control.z);
    let look=(control-toaster.eye).normalize();
    toaster.yaw=(-look.x).atan2(-look.z);toaster.pitch=look.y.asin();
    assert!(toaster.target()==Some(obj),"real toaster button ray");
    toaster.kitchen_choice(obj,Action::Inspect);
    let before=toaster.kitchen.session.expect("manual toast session").choice;
    let wheel=egui::Event::MouseWheel{unit:egui::MouseWheelUnit::Point,delta:vec2(0.,120.),modifiers:egui::Modifiers::NONE};
    let ctx=egui::Context::default();
    let _=ctx.run(egui::RawInput{events:vec![wheel],..Default::default()},|cx|{toaster.prep_input(cx,true);});
    assert_eq!(toaster.kitchen.session.unwrap().choice,(before+1)%3);
    assert!(toaster.motion.is_none(),"rolling the wheel only changes browning");
    let key=egui::Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:egui::Modifiers::NONE};
    let _=ctx.run(egui::RawInput{events:vec![key],..Default::default()},|cx|assert!(toaster.prep_input(cx,true)));
    assert!(toaster.motion.is_some() && toaster.kitchen.session.is_none(),"E starts chosen toast");
    assert_eq!(toaster.kitchen.toast_level,(before+1)%3);
    eprintln!("TOAST118_WHEEL_OK real appliance ray + wheel + E");
    let mut trial=Room::default();
    let mut session=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
    assert!(trial.blend_goal112(session).1==Object::Fridge(1));
    trial.kitchen.doors[0]=1.;
    assert!(trial.blend_goal112(session).1==Object::FreezerTray(0));
    trial.kitchen.stock.slide[0]=1.;
    for id in [5,2]{
        assert!(trial.blend_goal112(session).1==Object::StockFood(id));
        trial.stock_commit(Object::StockFood(id),Action::Inspect);
        assert!(trial.blend_goal112(session).1==session.object);
        session.bits|=trial.kitchen.stock.load_blender().unwrap();
        assert!(trial.kitchen.stock.held.is_none());
        trial.kitchen.doors[1]=1.;
    }
    assert_eq!(feed(&mut session,Focus::Station,Input{submit:true,..Default::default()}),Effect::Commit);
    eprintln!("BERRY112_OK");
    // An open but empty freezer must never block stocked refrigerator fruit.
    for prefer in [10,11]{
        let mut fruit=Room::default();
        fruit.kitchen.doors=[1.,1.];
        fruit.kitchen.stock.slide[0]=1.;
        for id in [5,if prefer==10{11}else{10}]{
            fruit.kitchen.stock.held=Some(id);
            assert_eq!(fruit.kitchen.stock.load_blender(),Some(1));
        }
        let empty=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
        assert!(fruit.blend_goal112(empty).1==Object::StockFood(prefer));
        fruit.kitchen.doors[1]=0.;
        assert!(fruit.blend_goal112(empty).1==Object::Fridge(1));
    }
    let mut berries=Room::default();
    berries.kitchen.doors=[0.,1.];
    for id in [10,11]{
        berries.kitchen.stock.held=Some(id);
        assert_eq!(berries.kitchen.stock.load_blender(),Some(1));
    }
    let empty=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
    assert!(berries.blend_goal112(empty).1==Object::Fridge(0));
    eprintln!("BLEND115_FRUIT_FALLBACK_OK");
    let mut interrupted=Room::default();
    let mut s=Session::new(Object::Appliance(Tool::Blender),Action::Inspect,Blend);
    interrupted.kitchen.stock.held=Some(11);
    s.bits=interrupted.kitchen.stock.load_blender().unwrap();
    s.blend_loaded115=1<<11;
    interrupted.kitchen.stock.held=Some(2);
    s.transfer108=3;s.valve108=true;s.drive108=0.32;
    assert!((s.blend_vessel112().unwrap()[3]-0.76).abs()<0.0001,"no yogurt fill before contact");
    s.drive108=0.80;
    assert!(s.blend_vessel112().unwrap()[3]<0.50,"yogurt increases liquid before stock commit");
    interrupted.kitchen.session=Some(s);
    interrupted.cancel_preparation115();
    assert!(!interrupted.kitchen.stock.restock_needed(11));
    assert_eq!(interrupted.kitchen.stock.held,Some(2));
    assert!(interrupted.kitchen.session.is_none());
    eprintln!("BLEND115_CANCEL_OK deposited fruit restored, in-flight yogurt retained");
    for id in [10,11]{
        let mut room=Room::default();
        let b=Tool::Blender.control();
        let aim=|r:&mut Room,eye:Vec3,target:Vec3|{
            r.eye=eye;
            let d=(target-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        };
        let spot=vec3(-2.64,1.58,b.z);
        aim(&mut room,spot,b);
        room.kitchen_choice(session.object,Action::Inspect);
        assert!(room.manual_blend112());
        let pending=room.kitchen.session.unwrap();
        let (expected,_,_)=room.blend_goal112(pending);
        let (_,door,handle)=room.blend_goal112(pending);
        assert!(door==Object::Fridge(1) && !expected.is_empty());
        aim(&mut room,kitchen::ROOM_FRIDGE_PROBE,handle);
        assert!(room.target()==Some(door),"guidance points to the real closed fridge handle");
        assert!(room.available(door).contains(&Action::Open));
        room.act(door,actions::Step::plain(Action::Open),room.settings.gesture);
        for _ in 0..128{room.tick(0.016);}
        assert!(room.kitchen.doors[1]>0.99 && room.motion.is_none());
        let (_,fruit,_) = room.blend_goal112(room.kitchen.session.unwrap());
        assert!(fruit==Object::StockFood(10),"opened fridge highlights stocked fruit immediately");
        let ctx=egui::Context::default();
        let press=|r:&mut Room|{
            let mut input=egui::RawInput::default();
            input.events.push(egui::Event::Key{key:Key::E,physical_key:None,pressed:true,repeat:false,modifiers:egui::Modifiers::NONE});
            let _=ctx.run(input,|ctx|{assert!(r.prep_input(ctx,true));});
        };
        for i in [id,2]{
            let obj=Object::StockFood(i);
            let point=room.stock_prompt_anchor108(obj).unwrap();
            aim(&mut room,vec3(-2.42,1.58,3.99),point);
            assert!(room.target()==Some(obj),"fruit ray {i}");
            room.kitchen_choice(obj,Action::Inspect);
            for _ in 0..120{room.tick(0.016);}
            assert_eq!(room.kitchen.stock.held,Some(i));
            let (_,next,_)=room.blend_goal112(room.kitchen.session.unwrap());
            assert!(next==session.object,"legal pickup immediately points back at blender");
            aim(&mut room,spot,b);
            press(&mut room);
            for _ in 0..60{
                let _=ctx.run(Default::default(),|ctx|{room.prep_input(ctx,true);});
                room.tick(0.016);
            }
            assert!(room.kitchen.stock.held.is_none(),"pour {i}");
        }
        press(&mut room);
        for _ in 0..360{room.tick(0.016);}
        assert!(room.kitchen.galley.appliances.ready(Tool::Blender));
    }
    let mut direct=Room::default();
    direct.eye=vec3(-2.64,1.58,Tool::Blender.control().z);
    direct.kitchen.stock.held=Some(10);
    assert!(direct.blend_first112(Some(session.object)));
    direct.kitchen.stock.held=Some(1);
    assert!(!direct.blend_first112(Some(session.object)));
    eprintln!("FRESH112_OK apple orange yogurt aim E pour ready");
    eprintln!("BLEND115_GUIDE_ROUTE_OK closed handle → stocked fruit → blender");
    let tap=Input{submit:true,..Input::default()};
    let click=Input{press:true,..Input::default()};
    let tick=|r:&mut Room|{for _ in 0..120{r.tick(0.016);}};
    let mut r=Room::default();

    // Ingredient focus is a real tracked drawer. No E side effects at the
    // wrong prop; closed drawer can open, but cannot yield an ingredient.
    let oven=Object::Station(galley::OVEN);
    r.kitchen.galley.open[galley::OVEN]=true;r.kitchen.galley.slide[galley::OVEN]=1.;
    let origin=vec3(-2.52,0.81,7.44);
    let desired=vec3(-3.336,0.351,7.447);
    let direction=(desired-origin).normalize();
    let panel=(-3.207-origin.x)/direction.x;
    assert!(r.cooking108_oven_ray(origin,direction,Some(Object::Kitchen),panel,2.0).is_none(),"empty oven has no pizza target");
    let staged=Session::new(oven,Action::On,Pizza);
    r.kitchen.session=Some(staged);
    assert!(r.aim_along(origin,direction,true,2.0).0==Some(oven),"visible open tray receives the actual aim ray");
    assert!(r.cooking108_oven_ray(origin,direction,Some(Object::Stove),panel,2.0).is_none(),"other target keeps its depth");
    r.kitchen.galley.open[galley::OVEN]=false;
    assert!(r.cooking108_oven_ray(origin,direction,Some(Object::Kitchen),panel,2.0).is_none(),"closed facade never pierced");
    r.kitchen.galley.open[galley::OVEN]=true;
    r.kitchen.session=None;
    let staple=Object::Station(1);
    let mut p=Session::new(oven,Action::On,Pizza);
    assert_eq!(target(p,Some(Object::Fridge(1)),&r.kitchen.galley),None);
    let closed=target(p,Some(staple),&r.kitchen.galley).unwrap();
    assert_eq!(feed(&mut p,closed,tap),Effect::Open(1));assert_eq!(p.transfer108,0);
    r.kitchen.galley.open[1]=true;r.kitchen.galley.slide[1]=1.;
    let shown=target(p,Some(staple),&r.kitchen.galley).unwrap();
    assert_eq!(feed(&mut p,shown,tap),Effect::Wait);assert_eq!(ingredient(p),Some(1));
    assert_eq!(r.kitchen.galley.toppings,0);
    assert_eq!(feed(&mut p,Focus::Station,click),Effect::Wait);
    assert!(p.valve108);
    assert_eq!(advance_drop(&mut p,0.12),Effect::Wait);
    assert_eq!(ingredient(p),Some(1),"real prop remains in hand while travelling");
    assert_eq!(p.bits,0,"placing does not toggle tray before arrival");
    assert_eq!(advance_drop(&mut p,0.20),Effect::Wait);
    assert_eq!(ingredient(p),None,"real prop releases only on arrival");
    r.kitchen.session=Some(p);
    let preview=r.cooking108_galley_pose();
    assert_eq!((preview[1][1],preview[1][2]),(-1.,2.));
    assert_eq!(r.kitchen.galley.oven,0.);
    assert_eq!(feed(&mut p,Focus::Station,tap),Effect::Commit);
    r.kitchen.session=None;
    assert!(r.cooking108_commit(p,Effect::Commit));tick(&mut r);
    assert_eq!(r.kitchen.galley.baked,2);
    assert_eq!(r.kitchen.galley.toppings,2);

    // Optional seasoning uses the pot itself; a quick load is still possible.
    r.kitchen.doors[1]=1.;
    let _=r.kitchen.control_action(Object::FridgeFood,Action::Inspect);
    let mut herbs=Session::new(Object::Stove,Action::Inspect,Herbs);
    assert_eq!(feed(&mut herbs,Focus::Station,click),Effect::Wait);
    assert_eq!(herbs.bits,4);
    assert_eq!(feed(&mut herbs,Focus::Station,tap),Effect::Commit);
    assert!(r.cooking108_commit(herbs,Effect::Commit));tick(&mut r);
    assert_eq!(r.kitchen.galley.soup_mix,4);
    assert_eq!(r.kitchen.galley.toppings,2);
    assert_eq!(r.kitchen.soup_season,0);
    let mut flip=Session::new(Object::Pan,Action::Inspect,Flip);
    for _ in 0..3 {let _=feed(&mut flip,Focus::Station,Input{held:true,delta:vec2(0.,-30.),dt:0.02,..Input::default()});}
    assert_eq!(flip.amount,1.);
    // Back-and-forth strokes cannot fill a rotary action; one continuous
    // clockwise loop does. Reversal cancels rather than double-counting it.
    let mut stir=Session::new(Object::Stove,Action::On,Stir);
    for _ in 0..30 {
        stir_turn109(&mut stir,vec2(12.,0.));stir_turn109(&mut stir,vec2(-12.,0.));
    }
    assert_eq!(stir.amount,0.);
    let mut prior=vec2(42.,0.);
    for j in 1..=72{
        let a=j as f32*std::f32::consts::TAU/72.;
        let next=vec2(a.cos(),a.sin())*42.;
        stir_turn109(&mut stir,next-prior);prior=next;
    }
    assert_eq!(stir.amount,1.);
    let mut rinse=Room::default();rinse.kitchen.galley.dirty=2;
    let mut m=Session::new(Object::Station(galley::SINK),Action::Inspect,Rinse);
    m.drive108=1.;m.lock108=true;
    rinse.kitchen.session=Some(m);
    assert_eq!(rinse.cooking108_galley_pose()[2][0],rinse_signal109(1.,0.,true));
    assert_eq!((rinse.kitchen.galley.dirty,rinse.kitchen.galley.wash),(2,0.));
    m.lock108=false;rinse.kitchen.session=Some(m);
    assert_eq!(rinse.cooking108_galley_pose()[2][0],rinse_signal109(1.,0.,false));
    m.amount=1.;
    assert!(rinse.cooking108_commit(m,Effect::Commit));
    rinse.kitchen.session=None;
    assert!(rinse.motion.is_none() && rinse.kitchen.galley.wash>0. && rinse.kitchen.galley.dirty==2);
    tick(&mut rinse);
    assert_eq!((rinse.kitchen.galley.dirty,rinse.kitchen.galley.drying),(1,1));
    eprintln!("COOK109_OK directional stir, physical latch, preview dry state, one plate settled");
    let mut cold=Room::default();
    cold.kitchen_choice(Object::Microwave(1),Action::On);
    assert!(cold.kitchen.session.is_none() && cold.motion.is_none() && !cold.kitchen.microwave.powered());
    eprintln!("COOKING108_OK direct stations, real opened ingredient tray, staged pizza, pot seasoning, hand gesture, safe microwave");
    eprintln!("SOUP101_SEASON_OK named typed toppings, isolated soup/pizza, cancel, single-use reset");
}
