use super::*;

const DOCK108:Vec3=vec3(-3.525,0.952,5.186);
const BASIN108:Vec3=vec3(-3.598,0.833,5.614);
const PACK108:Vec3=vec3(-3.400,1.055,7.085);
const CUP108:Vec3=vec3(-3.405,0.969,4.94);
const CUP_REST108:Vec3=vec3(-3.290,0.929,5.034);

#[derive(Clone,Copy)]
pub(super) struct Input108 {
    pub(super) aim:Option<Object>, pub(super) dt:f32, pub(super) press:bool,
    pub(super) held:bool, pub(super) quick:bool, pub(super) tap:bool,
}

impl Session {
    pub(super) fn spatial_drink(self)->bool {matches!(self.task,Infuse|Beans|Milk)}
    pub(super) fn contains_brew_object(self,obj:Object)->bool{
        if self.tea.is_some(){matches!(obj,Object::Tea(0..=3)|Object::Station(galley::KETTLE)) || self.accepts(obj)} else {obj==self.object}
    }
    fn brew_target(self)->Object{
        match self.tea.map(|t|t.stage){
            Some(TakeKettle|ReturnKettle|SwitchKettle|TakeHot)=>Object::Station(galley::KETTLE),
            Some(CarryToSink|Water|TakeFilled)=>Object::Station(galley::SINK),
            Some(Unwrap)=>Object::Tea(self.tea.unwrap().blend),
            Some(CarryLeaves|Leaves|CarryHot|Fill|Steep)=>Object::Tea(3),
            Some(Heat)=>Object::Station(galley::KETTLE),
            None=>self.object,
        }
    }
    fn accepts(self,obj:Object)->bool{
        obj==self.brew_target() || self.task==Infuse &&
            matches!(self.tea.unwrap().stage,Steep) && matches!(obj,Object::Tea(4..=5))
    }
    fn actionable(self)->bool{self.tea.is_none_or(|t|t.stage!=Heat && (t.stage!=Steep || self.amount>=0.08))}
    pub(super) fn brew_point(self,room:&Room)->Vec3{
        if self.task==Beans{
            return if self.choice==0 {CUP_REST108+Vec3::Y*0.06}
                else {vec3(-3.333,1.271,4.94)};
        }
        if let Some(t)=self.tea{
            match t.stage{
                Water|TakeFilled=>return BASIN108+Vec3::Y*0.16,
                CarryToSink=>return vec3(-3.598,1.088,5.614),
                ReturnKettle=>return DOCK108+Vec3::Y*0.005,
                SwitchKettle=>return DOCK108+vec3(0.07,0.02,0.07),
                _=>{}
            }
        }
        match self.brew_target(){
            Object::Tea(i)=>kitchen::tea_point(i),
            Object::Station(i)=>room.kitchen.galley.point(i),
            Object::Appliance(tool)=>tool.control(),
            _=>room.eye,
        }
    }
}

impl Room {
    pub(in super::super) fn spatial_prep_active(&self)->bool{
        self.kitchen.session.is_some_and(Session::spatial_drink)
    }
    fn tea_ray108(&self,p:Vec3,size:f32)->bool{
        let v=p-self.eye;let d=self.rotation()*Vec3::NEG_Z;
        let t=v.dot(d);
        t>0. && t<self.settings.reach_m && (v-t*d).length()<=size
    }
    fn prep_aim108(&self,s:Session)->Option<Object>{
        let actual=self.target();
        if s.task==Beans && s.choice==0 {
            return (self.tea_ray108(s.brew_point(self),0.075) && self.world_prompt_visible108(s.brew_point(self),s.object)).then_some(s.object);
        }
        if s.tea.is_some_and(|t|matches!(t.stage,Water|TakeFilled)) &&
            self.tea_ray108(s.brew_point(self),0.104){return Some(s.brew_target());}
        if s.tea.is_some_and(|t|t.stage==ReturnKettle) &&
            self.tea_ray108(s.brew_point(self),0.12) && self.world_prompt_visible108(s.brew_point(self),s.brew_target()){return Some(s.brew_target());}
        if s.tea.is_some_and(|t|t.stage==Steep) {
            for i in [4,5]{let obj=Object::Tea(i);let point=kitchen::tea_point(i);
                if self.tea_ray108(point,0.051) && self.world_prompt_visible108(point,obj){return Some(obj);}}
        }
        actual.filter(|&o|s.accepts(o))
    }
    pub(in super::super) fn spatial_prep_owns_primary(&self)->bool{
        self.spatial_prep_hint()
    }
    pub(in super::super) fn spatial_prep_hint(&self)->bool{
        self.kitchen.session.filter(|s|s.spatial_drink() && s.actionable()).is_some_and(|s|
            self.eye.distance(s.brew_point(self))<2.05 && self.prep_aim108(s).is_some())
    }
    fn tea_carry_anchor108(&self,packet:bool)->Vec3{
        self.eye+self.rotation()*if packet{vec3(0.12,-0.23,-0.58)}else{vec3(0.13,-0.255,-0.55)}
    }
    fn tea_carry_yaw108(&self,packet:bool)->f32{
        // Shader's XZ angle rotates authored +X. The kettle handle is -X;
        // bring its handle to the near-right while the nozzle points away.
        let dir=super::super::Quat::from_rotation_y(self.yaw)*
            if packet{Vec3::Z}else{vec3(-0.82,0.,-0.57)};
        dir.z.atan2(dir.x)
    }
    fn tea_carry_offset108(&self,packet:bool,v:Vec3)->Vec3{
        super::super::Quat::from_rotation_y(-self.tea_carry_yaw108(packet))*v
    }
    pub(in super::super) fn prep_drink_pose(&self)->[f32;4]{
        let Some(s)=self.kitchen.session else{return [0.;4]};
        let Some(t)=s.tea else{return [0.;4]};
        let mode=match t.stage{
            Water|TakeFilled=>1.,
            Fill=>2.,
            CarryLeaves|Leaves|CarryHot|Steep=>3.,
            _=>0.,
        };
        let moving=s.drive108>0.001 && s.transfer108==2 && t.stage==Steep;
        let param=match t.stage{
            CarryToSink|ReturnKettle|CarryHot=>self.tea_carry_yaw108(false),
            CarryLeaves=>self.tea_carry_yaw108(true),
            Water|TakeFilled=>if s.preview108 && s.valve108{1.}else{s.tap_hand109},
            _=>s.amount,
        };
        let liquor=match t.stage{Fill=>2.,Steep=>4.,_=>0.};
        [if moving{2.}else{mode},s.drive108,param,liquor+s.valve108 as u8 as f32+8.*t.blend as f32]
    }
    // The authored kettle and coffee mug take the same world transform as
    // their grasp. Never translate the fixed espresso machine or power dock.
    pub(in super::super) fn prep_drink_cargo108(&self)->[f32;4]{
        let Some(s)=self.kitchen.session else{return [0.;4]};
        if s.task==Beans && !s.preview108{
            let p=CUP_REST108.lerp(CUP108,super::super::smooth(s.drive108));
            return [p.x,p.y,p.z,4.];
        }
        let Some(t)=s.tea else{return [0.;4]};
        if s.preview108 && s.cargo108==Vec3::ZERO{return [0.;4];}
        let kind=match t.stage {
            CarryToSink|ReturnKettle|CarryHot=>2.,
            Water|TakeFilled|SwitchKettle=>1.,
            Fill|Steep if s.transfer108==2=>3.,
            _=>0.,
        };
        let p=if s.preview108 && kind==2.{self.tea_carry_anchor108(false)}else{s.cargo108};
        [p.x,p.y,p.z,kind]
    }
    pub(in super::super) fn prep_tea_packet108(&self)->[f32;4] {
        let Some(s)=self.kitchen.session else{return [0.;4]};
        let Some(t)=s.tea else{return [0.;4]};
        if (s.preview108 && s.cargo108==Vec3::ZERO) || t.repeat{return [0.;4];}
        if t.stage==CarryLeaves{
            let p=if s.preview108{self.tea_carry_anchor108(true)}else{s.cargo108};
            return [p.x,p.y,p.z,1.28+t.blend as f32];
        }
        if t.stage==Leaves{
            return [s.cargo108.x,s.cargo108.y,s.cargo108.z,1.+t.blend as f32+0.2*s.amount];
        }
        if matches!(t.stage,Heat|TakeHot|CarryHot|Fill|Steep){return [-3.275,0.952,6.788,1.45+t.blend as f32];}
        [0.;4]
    }
    pub(in super::super) fn prep_brew_grasp108(&self)->Option<Vec3>{
        let s=self.kitchen.session?;
        if (s.preview108 && s.cargo108==Vec3::ZERO) || self.motion.is_some(){return None;}
        let p=if s.task==Beans && s.choice==1 && s.drive108<0.99 {
            CUP_REST108.lerp(CUP108,super::super::smooth(s.drive108))+vec3(0.,0.066,0.072)
        }else{
            let t=s.tea?;
            match t.stage {
                CarryToSink|ReturnKettle|CarryHot=>{
                    let pivot=if s.preview108{self.tea_carry_anchor108(false)}else{s.cargo108};
                    pivot+self.tea_carry_offset108(false,vec3(-0.119,0.114,0.))
                }
                Water|TakeFilled if s.drive108>0.97=>s.cargo108+vec3(-0.105,0.11,0.),
                CarryLeaves=>{
                    let pivot=if s.preview108{self.tea_carry_anchor108(true)}else{s.cargo108};
                    pivot+self.tea_carry_offset108(true,vec3(0.014,-0.012,-0.077))
                }
                Leaves=>s.cargo108+vec3(0.011,-0.003,0.076),
                Fill=>{
                    let u=super::super::smooth(s.drive108);
                    let aim=vec3(-3.553362,1.128775,7.228607);
                    let pivot=s.cargo108.lerp(aim,u)+vec3(0.09,0.17,0.)*(u*std::f32::consts::PI).sin();
                    let v=super::super::Quat::from_rotation_y(1.48*super::super::smooth(((u-0.30)/0.60).clamp(0.,1.)))
                        *super::super::Quat::from_rotation_z(-0.74*super::super::smooth(((u-0.68)/0.32).clamp(0.,1.)))
                        *vec3(-0.105,0.11,0.);
                    pivot+v
                }
                _=>return None,
            }
        };
        (p.distance(self.eye)<0.99 && p.distance(self.eye)>0.16).then_some(p)
    }

    // Reuse the two existing translucent hand rigs. No forearm/body pose is
    // authored, and these contacts are render-only: never commit a recipe.
    pub(in super::super) fn prep_brew_hands109(&self)->[Option<(Vec3,super::super::HandSide,f32,f32)>;2]{
        use super::super::HandSide::{Left,Right};
        let Some(s)=self.kitchen.session else{return [None,None]};
        if self.motion.is_some() || !self.kitchen_hands_ready(){return [None,None];}
        let smooth=super::super::smooth;
        let ramp=|u:f32|smooth(u.clamp(0.,1.));
        let hand=|at:Vec3,side,weight:f32,curl:f32|{
            let d=at.distance(self.eye);
            let near=1.-ramp((d-0.995)/0.29);
            let gain=weight*near*ramp((d-0.15)/0.11);
            (gain>0.015 && at.is_finite()).then_some((at,side,gain,curl))
        };
        let grip=vec3(-0.119,0.114,0.);
        let handle=vec3(-3.523,1.009,6.868); // actual glazed clay handle
        if s.task==Beans && s.choice==2 && !s.preview108 {
            let f=smooth(s.drive108);
            let at=CUP_REST108.lerp(CUP108,f)+vec3(0.,0.066,0.074);
            return [hand(at,Right,ramp(s.drive108/0.13),5.),None];
        }
        let Some(t)=s.tea else{return [None,None]};
        match t.stage {
            Water|TakeFilled=>{
                let pivot=if s.preview108 && s.cargo108==Vec3::ZERO {BASIN108}else{s.cargo108};
                let yaw=-2.346*ramp((smooth(s.drive108)-0.35)/0.58);
                let kettle=pivot+super::super::Quat::from_rotation_y(-yaw)*grip;
                let f=if s.preview108 && s.valve108{1.}else{s.tap_hand109};
                let lever=vec3(-3.844,1.001,5.565)+super::super::Quat::from_rotation_z(-0.32*smooth(f))*vec3(0.038,0.082,0.);
                [hand(kettle,Left,ramp((s.drive108-0.25)/0.37),5.),hand(lever,Right,f,4.)]
            }
            Leaves=>{
                let f=s.amount.clamp(0.,1.);
                let packet=s.cargo108+vec3(-0.072,0.049,-0.028)*f+
                    super::super::Quat::from_rotation_z(-0.92*f)*vec3(0.014,-0.012,-0.077);
                // Support on the pot's opposite cool outside shoulder, clear
                // of the packet and the mouth. It releases before hot water.
                let stable=vec3(-3.462,0.993,7.009);
                [hand(packet,Right,1.,5.),hand(stable,Left,ramp(f/0.19),4.)]
            }
            Fill=>{
                let u=smooth(s.drive108);
                let target=vec3(-3.553362,1.128775,7.228607);
                let from=if s.preview108 && s.cargo108==Vec3::ZERO{DOCK108}else{s.cargo108};
                let pivot=from.lerp(target,u)+vec3(0.09,0.17,0.)*(u*std::f32::consts::PI).sin();
                let rot=super::super::Quat::from_rotation_y(1.48*ramp((u-0.30)/0.60))*
                        super::super::Quat::from_rotation_z(-0.74*ramp((u-0.68)/0.32));
                let kettle=pivot+rot*grip;
                let active=hand(kettle,Left,ramp(u/0.22),5.);
                let steady=hand(handle,Right,ramp((u-0.54)/0.26),5.);
                [active,steady]
            }
            _=>[self.prep_brew_grasp108().and_then(|at|hand(at,Right,1.,5.)),None],
        }
    }


    pub(super) fn prep_drink_input(&mut self,ctx:&egui::Context){
        let Some(s)=self.kitchen.session else{return};
        let aim=self.prep_aim108(s);
        let near=self.eye.distance(s.brew_point(self))<2.05;
        let actionable=near && aim.is_some() && s.actionable();
        let (press,tap,held,quick,dt)=ctx.input_mut(|i|{
            let m=egui::Modifiers::NONE;
            (actionable && i.consume_key(m,Key::E),actionable && i.pointer.primary_pressed(),
                actionable && i.pointer.primary_down(),near && i.consume_key(m,Key::Enter),i.stable_dt.clamp(0.,0.1))
        });
        self.prep_drink_step(Input108{aim,dt,press,held,quick,tap});
    }
    pub(super) fn prep_drink_step(&mut self,input:Input108){
        let Some(mut s)=self.kitchen.session else{return};
        if !s.spatial_drink(){return;}
        let near=self.eye.distance(s.brew_point(self))<2.05;
        let aimed=input.aim.is_some_and(|o|s.accepts(o));
        let active=near && aimed && self.motion.is_none();
        let click=active && (input.press || input.tap);
        let dt=input.dt.clamp(0.,0.1);
        let carry=self.tea_carry_anchor108(false);
        let settle=|p:Vec3,q:Vec3|p.lerp(q,(dt*11.).min(1.));
        if let Some(mut tea)=s.tea{
            if input.quick && near && self.finish_tea(tea,None){self.kitchen.session=None;return;}
            s.valve108=false;
            if !active{s.lock108=false;}
            match tea.stage{
                TakeKettle if click=>{
                    s.cargo108=DOCK108;tea.stage=CarryToSink;
                }
                CarryToSink=>{
                    s.cargo108=settle(s.cargo108,carry);
                    if click {tea.stage=Water;s.amount=0.;s.drive108=0.;}
                }
                Water=>{
                    s.cargo108=settle(s.cargo108,BASIN108);
                    s.drive108=(s.drive108+dt*3.25).min(1.);
                    if active && input.press{s.lock108=!s.lock108;}
                    s.valve108=active && (input.held || s.lock108) && s.drive108>0.98;
                    if s.valve108{s.amount=(s.amount+dt*1.45).min(1.);}
                    if s.amount>=1.{tea.stage=TakeFilled;s.lock108=false;s.valve108=false;s.cargo108=BASIN108;}
                }
                TakeFilled if click=>{
                    tea.stage=ReturnKettle;s.drive108=0.;s.amount=0.;
                }
                ReturnKettle=>{
                    s.cargo108=settle(s.cargo108,carry);
                    if click{tea.stage=SwitchKettle;s.drive108=0.;}
                }
                SwitchKettle=>{
                    s.cargo108=settle(s.cargo108,DOCK108);
                    if click && s.cargo108.distance(DOCK108)<0.032{
                        self.kitchen.start_tea_heat();
                        tea.stage=if tea.repeat{Heat}else{Unwrap};
                    }
                }
                Unwrap if click=>{
                    s.cargo108=kitchen::tea_point(tea.blend);
                    tea.stage=CarryLeaves;s.amount=0.;
                }
                CarryLeaves=>{
                    s.cargo108=settle(s.cargo108,self.tea_carry_anchor108(true));
                    if click{tea.stage=Leaves;s.amount=0.;}
                }
                Leaves=>{
                    s.cargo108=settle(s.cargo108,PACK108);
                    if active && input.press{s.lock108=true;}
                    if active && (input.held||s.lock108) && s.cargo108.distance(PACK108)<0.035{
                        s.amount=(s.amount+dt*2.25).min(1.);
                    }
                    if s.amount>=1.{
                        self.kitchen.start_tea_heat();
                        tea.stage=if self.kitchen.galley.kettle>=4.{TakeHot}else{Heat};
                        s.amount=0.;s.lock108=false;
                    }
                }
                TakeHot if click=>{
                    s.cargo108=DOCK108;tea.stage=CarryHot;s.drive108=0.;
                }
                CarryHot=>{
                    s.cargo108=settle(s.cargo108,carry);
                    if click{tea.stage=Fill;s.amount=0.;s.drive108=0.;s.transfer108=2;}
                }
                Fill=>{
                    s.drive108=(s.drive108+dt*2.9).min(1.);
                    if active && input.press{s.lock108=!s.lock108;}
                    s.valve108=active && (input.held||s.lock108) && s.drive108>0.98;
                    if s.valve108{s.amount=(s.amount+dt*0.57).min(1.);}
                    if s.amount>=1.{
                        tea.stage=Steep;s.cargo108=DOCK108;
                        s.amount=0.;s.lock108=false;s.valve108=false;
                    }
                }
                Steep=>{
                    s.drive108=(s.drive108-dt*2.9).max(0.);
                    if s.drive108<=0.001{s.transfer108=0;}
                    if click && s.amount>=0.08 && self.finish_tea(tea,Some(s.amount)){
                        self.kitchen.session=None;return;
                    }
                }
                _=>{}
            }
            let lever_goal=if tea.stage==Water && active && (s.valve108||input.held||s.lock108){1.}else{0.};
            s.tap_hand109+=(lever_goal-s.tap_hand109).clamp(-dt*6.5,dt*5.);
            s.tea=Some(tea);
        }else{
            if s.task==Beans && s.choice==0 && click {s.choice=2;}
            if s.task==Beans && s.choice==2{
                s.drive108=(s.drive108+dt*3.2).min(1.);
                if s.drive108>=1.{s.choice=1;}
            }
            if s.task==Milk && active && input.held{s.amount=(s.amount+dt*2.8).min(1.);}
            let commit=input.quick && near || active &&
                ((s.task==Beans && s.choice==1 && click) || (s.task==Milk && (input.press || s.amount>=1.)));
            if commit && self.motion.is_none() && self.available(s.object).contains(&s.action){
                self.act(s.object,actions::Step::plain(s.action),self.settings.gesture);
                if self.motion.as_ref().is_some_and(|m|m.object==s.object && m.action==s.action){
                    self.kitchen.session=None;return;
                }
            }
        }
        self.kitchen.session=Some(s);
    }
    pub(super) fn prep_drink_view(&self,ui:&egui::Ui,rect:Rect,matrix:Mat4,s:Session){
        let tr=|a:&'static str,b:&'static str|if russian(){a}else{b};
        let (verb,goal)=if let Some(t)=s.tea{
            match t.stage{
                TakeKettle=>(tr("Взять чайник","Take kettle"),tr("Набрать воду","Fill the kettle")),
                CarryToSink=>(tr("Поставить под кран","Put under tap"),tr("К раковине","Go to the sink")),
                Water=>(tr("Набрать воду","Fill"),tr("Набрать воду","Fill the kettle")),
                TakeFilled=>(tr("Взять чайник","Take kettle"),tr("К подставке","Back to the dock")),
                ReturnKettle=>(tr("Поставить на подставку","Dock"),tr("К подставке","Back to the dock")),
                SwitchKettle=>(tr("Включить","Switch on"),tr("Нагреть воду","Heat the water")),
                Unwrap=>(tr("Взять чай","Take tea"),tr("Взять чай с полки","Pick tea from the shelf")),
                CarryLeaves=>(tr("Поднести чай","Set down tea"),tr("К заварочному чайнику","Go to the teapot")),
                Leaves=>(tr("Засыпать чай","Add leaves"),tr("Подготовить чай","Prepare the leaves")),
                Heat=>("",tr("Вода нагревается","Water is heating")),
                TakeHot=>(tr("Взять чайник","Take kettle"),tr("Залить чай","Fill the teapot")),
                CarryHot=>(tr("Поднести чайник","Bring kettle"),tr("К заварочному чайнику","Go to the teapot")),
                Fill=>(tr("Налить","Pour"),tr("Залить чай","Fill the teapot")),
                Steep=>(tr("Разлить по пиалам","Serve"),tr("Чай настаивается","Tea is steeping")),
            }
        }else if s.preview108 && s.task==Beans{("",tr("Кофе наливается","Coffee is pouring"))}
        else if s.preview108 && s.task==Milk{("",tr("Молоко вспенивается","Milk is frothing"))}
        else if s.task==Milk{(tr("Взбить","Froth"),tr("Подготовить молоко","Prepare milk"))}
        else if s.choice==0{(tr("Подставить чашку","Place cup"),tr("Подставить чашку","Place the cup"))}
        else if s.choice==2{("",tr("Чашка под носиком","Moving cup beneath spout"))}
        else{(tr("Запустить","Start"),tr("Заварить кофе","Brew coffee"))};
        let near=self.eye.distance(s.brew_point(self))<2.05;
        let target=self.prep_aim108(s);
        let aimed=near && target.is_some() && s.actionable();
        let p=ui.painter();
        if aimed {
            let progress=s.tea.and_then(|t|matches!(t.stage,Water|Leaves|Fill).then_some(s.amount));
            self.draw_crosshair_progress(p,rect,true,progress);
        }
        if aimed && self.show_interaction_hints && !verb.is_empty() {
            let world=match target{Some(Object::Tea(i @ 4..=5))=>kitchen::tea_point(i),_=>s.brew_point(self)};
            let text=format!("E  {verb}");
            let _=super::super::wheel::world_hint108(p,rect,matrix,world,&text,0.94);
        }
        let controls=if !near{tr("Esc  Отмена","Esc  Cancel")}else{
            match s.tea.map(|t|t.stage){
                Some(Water|Fill) if aimed=>tr("Зажми ЛКМ · E  Пуск / стоп · Enter  Быстро · Esc  Отмена","Hold LMB · E  Start / stop · Enter  Quick · Esc  Cancel"),
                Some(Leaves) if aimed=>tr("Зажми ЛКМ или нажми E · Enter  Быстро · Esc  Отмена","Hold LMB or press E · Enter  Quick · Esc  Cancel"),
                Some(_) if aimed=>tr("ЛКМ / E  Действие · Enter  Быстро · Esc  Отмена","LMB / E  Act · Enter  Quick · Esc  Cancel"),
                Some(_)=>tr("Enter  Быстро · Esc  Отмена","Enter  Quick · Esc  Cancel"),
                None if s.task==Milk && aimed=>tr("Удерживай ЛКМ или нажми E · Esc  Отмена","Hold LMB or press E · Esc  Cancel"),
                None if s.task==Beans && aimed=>tr("ЛКМ / E  Действие · Esc  Отмена","LMB / E  Act · Esc  Cancel"),
                None=>tr("Esc  Отмена","Esc  Cancel"),
            }
        };
        prep_keys118(self,p,rect,controls);
        if self.show_interaction_objectives && !goal.is_empty(){
            if !aimed && !verb.is_empty(){self.guide112(p,rect,matrix,s.brew_target(),s.brew_point(self));}
            super::super::wheel::objective_hint108(p,rect,goal);
        }
    }
}

