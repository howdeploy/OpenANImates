use super::{Action, Object, Vec3, vec3, russian};
use super::kitchen::{Kitchen,Phase};

pub(super) const OVEN:usize=4;
pub(super) const SINK:usize=5;
pub(super) const MACHINE:usize=6;
pub(super) const TABLE:usize=7;
pub(super) const HOOD:usize=8;
pub(super) const KETTLE:usize=9;
pub(super) const DISH:Vec3=super::furniture::dining_at(-1.862,0.817,6.40);
// Only cosmetic dish state. No meal, appliance, or ingredient can be
// blocked by a full rack. The two-second action does not spend stock.
pub(super) const SINK_RINSE:f32=1.24;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
#[repr(u8)]
pub(super) enum SinkJob {#[default] None, Tap, Produce, Plate}

fn wash_arc(t:f32)->f32{
    super::smooth((t/0.30).clamp(0.,1.))*(1.-super::smooth(((t-0.70)/0.30).clamp(0.,1.)))
}
#[derive(Default)]
pub(super) struct Galley{
    pub open:[bool;5],pub slide:[f32;5],
    pub(super) manual_station164:Option<usize>,
    pub egg_mix:u8,pub soup_mix:u8,pub toppings:u8,pub baked:u8,pub oven:f32,pub meal:u8,
    pub(super) oven_program:super::cookflow91::Oven,
    pub wash:f32,pub clean:bool,pub dirty:u8,
    pub(super) sink_job:SinkJob,pub(super) drying:u8,
    pub coffee:f32,pub latte:bool,pub last_latte:Option<bool>,pub kettle:f32,pub(super) kettle_hold:f32,pub fan_speed:u8,pub vent:f32,
    pub(super) hood_lamp:bool,pub(super) hood_light:f32,
    pub(super) latte_art:u8, pub(super) latte_trace:f32,
    pub tilt:Vec3,velocity:Vec3,angular:Vec3,last:Option<Vec3>,
    pub help:bool,pub recipes:bool,pub page:usize,
    pub(super) recipe_hud:super::recipe_hud::Hud,
    pub held_meal:Option<super::dinner::Meal>,
    pub free_meals:[Option<super::free_placement::Landing>;16],
    pub pending_free:Option<super::free_placement::Landing>,
    pub snacks:super::snacks::Snacks,
    pub appliances:super::appliances::Appliances,
}
impl Galley{
    pub(super) fn rack_count(&self)->u8{self.dirty.saturating_add(self.drying).min(3)}
    pub(super) fn rack_grip(&self)->Vec3 {
        vec3(-3.305,0.944+0.016*self.rack_count().saturating_sub(1) as f32,5.269)
    }
    pub(super) fn wash_plate_grip(&self)->Option<Vec3>{
        if self.sink_job!=SinkJob::Plate || self.wash<=0.{return None;}
        let b=0.933+0.016*self.rack_count().saturating_sub(1) as f32;
        let t=(1.-self.wash/SINK_RINSE).clamp(0.,1.);
        let f=wash_arc(t);
        let mut at=vec3(-3.305,b,5.190).lerp(vec3(-3.598,1.006,5.614),f);
        at.y+=0.012*(f*std::f32::consts::PI).sin();
        Some(at+vec3(0.,0.019,0.079))
    }
    fn step_sink(&mut self,dt:f32){
        let previous=self.wash;
        self.wash=(self.wash-dt.max(0.)).max(0.);
        if previous>0. && self.wash==0. {
            match std::mem::take(&mut self.sink_job) {
                SinkJob::Plate if self.dirty>0=>{self.dirty-=1;self.drying=(self.drying+1).min(3);}
                SinkJob::Produce=>self.clean=true,
                _=>{}
            }
        }
    }
    // Damped free surface. Limit the slope to the spare height below the rim.
    pub fn slosh(&mut self,position:Option<Vec3>,dt:f32){
        if dt<0.0001{return;}
        let dt=dt.min(0.08);
        let v=match (position,self.last){
            (Some(p),Some(q))=>((p-q)/dt).clamp_length_max(3.),
            _=>Vec3::ZERO,
        };
        self.last=position;
        self.angular-=(v-self.velocity).clamp_length_max(1.4)*1.8;
        self.velocity=v;
        let count=(dt*120.).ceil() as usize;
        let h=dt/count as f32;
        for _ in 0..count{
            self.angular-=(self.tilt*178.+self.angular*9.)*h;
            self.tilt=(self.tilt+self.angular*h).clamp_length_max(0.16);
        }
    }
    pub fn point(&self,i:usize)->Vec3{
        match i{
            0..=2=>vec3(-3.198+self.slide[i]*0.385,[0.27,0.54,0.776][i],6.836),
            3=>vec3(-3.19+self.slide[3]*0.385,0.656,6.225),
            OVEN=>{let (s,c)=(self.slide[4]*1.39).sin_cos();vec3(-3.27+0.1*c+0.49*s,0.134+0.49*c-0.1*s,7.447)}
            SINK=>vec3(-3.55,0.99,5.615),
            MACHINE=>vec3(-3.51,1.12,4.94),
            TABLE=>DISH,
            HOOD=>vec3(-3.44,1.74,7.44),
            10..=12=>super::cookflow91::point(i),
            _=>vec3(-3.53,1.046,5.186)
        }
    }
    pub fn volumes(&self)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_ {
        (0..13).filter(|i| *i!=TABLE || self.meal!=0 || self.held_meal.is_some()).map(|i|{
            let size=match i{
                0..=2=>vec3(0.056,0.093,0.285),
                3=>vec3(0.06,0.19,0.256),
                OVEN=>vec3(0.07,0.098,0.25),
                SINK=>vec3(0.26,0.071,0.256),
                MACHINE=>vec3(0.152,0.18,0.143),
                TABLE=>vec3(0.163,0.079,0.163),
                HOOD=>vec3(0.134,0.054,0.30),
                10..=12=>super::cookflow91::size(i),
                _=>vec3(0.112,0.125,0.105)
            };
            (Object::Station(i),self.point(i),size)
        })
    }
    pub(super) fn coffee_seconds(&self)->f32{if self.latte{5.2}else{3.6}}

    pub fn step(&mut self,dt:f32,reserve_tea_water:bool){
        for (index,(v,open)) in self.slide.iter_mut().zip(self.open).enumerate(){
            if self.manual_station164==Some(index){continue;}
            // Common physical coordinate for both hitboxes and rails. Keep
            // a positive minimum speed so the exact endpoint is reached.
            let t=(*v).clamp(0.,1.);
            let speed=0.70+2.10*(4.*t*(1.-t)).max(0.).sqrt();
            let target=if open{1.}else{0.};
            *v=t+(target-t).clamp(-dt*speed,dt*speed);
        }
        if self.oven>0. && !self.open[OVEN] && self.slide[OVEN]<0.035{
            self.oven=(self.oven+dt*self.oven_program.factor()).min(12.);
        }
        if self.coffee>0.{self.coffee=(self.coffee+dt*(5./self.coffee_seconds())).min(5.);}
        if self.coffee>=5. && self.latte && self.latte_art!=0 {self.latte_trace=(self.latte_trace+dt.max(0.)*1.6).min(1.);}
        if self.kettle>0. && self.kettle<4.{
            self.kettle=(self.kettle+dt).min(4.);
            if self.kettle>=4.{self.kettle_hold=24.;}
        }else if self.kettle>=4. && !reserve_tea_water{
            self.kettle_hold=(self.kettle_hold-dt).max(0.);
            if self.kettle_hold==0.{self.kettle=0.;}
        }
        let requested=[0.,0.32,0.64,1.][self.fan_speed.min(3) as usize];
        self.vent+=(requested-self.vent)*(1.-(-4.6*dt.clamp(0.,0.25)).exp());
        if (self.vent-requested).abs()<0.00025{self.vent=requested;}
        let goal=f32::from(u8::from(self.hood_lamp));
        self.hood_light+=(goal-self.hood_light)*(1.-(-9.*dt.clamp(0.,0.25)).exp());
        if (self.hood_light-goal).abs()<0.0003{self.hood_light=goal;}
        self.step_sink(dt);
        self.snacks.step(dt);
        self.appliances.step(dt);
    }
    pub fn pose(&self)->[[f32;4];6]{
        let [a,b,c,d,e]=self.slide;
        [[a,b,c,d],[e,self.oven,self.baked as f32,self.meal as f32],
        [self.wash,self.coffee,self.latte as u8 as f32,self.kettle],
        [self.toppings as f32,self.dirty as f32,self.vent,self.help as u8 as f32],[self.egg_mix as f32,self.soup_mix as f32,(self.clean as u8+2*(self.sink_job as u8)+8*self.drying) as f32,self.snacks.visual()],[self.tilt.x,self.tilt.z,0.,if self.latte && self.coffee>=5.{self.latte_art as f32+0.125*self.latte_trace}else{0.}]]
    }
}
impl Kitchen{
    pub fn station_actions(&self,i:usize)->Vec<Action>{
        use Action::*;
        let g=&self.galley;
        if self.carrying() && i!=SINK{return vec![];}
        if (10..=12).contains(&i){return self.cook_controls(i);}
        match i{
            0..=4 if g.slide[i]!=(g.open[i] as u8 as f32)=>vec![],
            0..=3 if g.open[i]=>vec![Inspect,On],
            OVEN if g.open[i] && g.meal!=3 && (g.oven==0. || g.oven>=12. && g.meal==0)=>vec![Inspect,On],
            0..=4=>vec![Inspect],
            SINK if g.wash==0.=>vec![Inspect],
            MACHINE if g.coffee==0.=>vec![Inspect,On],
            MACHINE if g.coffee>=5. && g.latte=>vec![Inspect,LatteArt(1),LatteArt(2),LatteArt(3)],
            MACHINE if g.coffee>=5.=>vec![Inspect],
            TABLE if super::dinner::Meal::at_table(g.meal).is_some()=>vec![Inspect,TakeMeal],
            TABLE if g.meal!=0=>vec![Inspect],
            HOOD if g.fan_speed!=0=>vec![Inspect,Off,On],
            HOOD=>vec![Inspect,On],
            KETTLE if self.brew==0. && (g.kettle==0. || g.kettle>=4.)=>vec![Inspect],
            _=>vec![]
        }
    }
    pub fn station_label(&self,i:usize,a:Action)->&'static str{
        if (10..=12).contains(&i){return self.cook_control_label(i,a);}
        let g=&self.galley;
        let pair=match i{
            0..=3 if a==Action::On=>{
                let add=g.toppings&(1<<i)==0;
                if add{[("Добавить томаты","Add tomatoes"),("Добавить сыр","Add cheese"),("Добавить базилик","Add basil"),("Добавить грибы","Add mushrooms")][i]}
                else{[("Убрать томаты","Remove tomatoes"),("Убрать сыр","Remove cheese"),("Убрать базилик","Remove basil"),("Убрать грибы","Remove mushrooms")][i]}
            }
            OVEN if a==Action::On && g.oven>=12.=>("Подать пиццу","Serve pizza"),
            OVEN if a==Action::On=>("Поставить пиццу","Bake pizza"),
            0..=4 if g.open[i]=>("Закрыть","Close"),
            OVEN if g.oven>=12. && g.meal!=0=>("Освободи стол","Clear table first"),
            OVEN if g.oven>=12.=>("Пицца готова · открыть","Pizza ready · open"),
            OVEN if g.oven>0.=>("Проверить пиццу","Check pizza"),
            0..=4=>("Открыть","Open"),
            SINK if self.carrying()=>("Промыть овощи","Rinse vegetables"),
            SINK if g.dirty>0=>("Вымыть одну тарелку","Wash one plate"),
            SINK=>("Ополоснуть раковину","Rinse sink"),
            MACHINE if matches!(a,Action::LatteArt(_))=>latte_art_label(a),
            MACHINE if g.coffee>=5.=>("Выпить кофе","Drink coffee"),
            MACHINE if g.last_latte==Some(a==Action::On)=>if a==Action::On {("Латте · последнее","Latte · last used")} else {("Эспрессо · последний","Espresso · last used")},
            MACHINE if a==Action::On=>("Латте","Latte"),
            MACHINE=>("Эспрессо","Espresso"),
            TABLE=>("Поесть","Enjoy meal"),
            HOOD if a==Action::On && g.hood_lamp=>("Выключить подсветку","Switch task light off"),
            HOOD if a==Action::On=>("Включить подсветку","Switch task light on"),
            HOOD if a==Action::Off=>("Выключить вытяжку","Stop hood"),
            HOOD if g.fan_speed==1=>("Вытяжка: скорость 2","Hood: level 2"),
            HOOD if g.fan_speed==2=>("Вытяжка: скорость 3","Hood: level 3"),
            HOOD=>("Вытяжка: скорость 1","Hood: level 1"),
            _ if g.kettle>=4.=>("Сменить воду","Refresh water"),
            _=>("Вскипятить воду","Boil water")
        };
        if russian(){pair.0}else{pair.1}
    }
    pub fn station_use(&mut self,i:usize,a:Action)->Option<(&'static str,&'static str)>{
        if a==Action::TakeMeal || !self.station_actions(i).contains(&a){return None;}
        if (10..=12).contains(&i){return self.use_cook_control(i,a);}
        let carrying=self.carrying();
        let g=&mut self.galley;
        match i{
            0..=3 if a==Action::On=>{
                g.toppings^=1<<i;
                return Some(("Начинка изменена · рецепт в телефоне","Toppings updated · check phone"));
            }
            OVEN if a==Action::On=>{
                if g.oven>=12.{g.meal=3;g.oven=0.;}
                else{g.baked=g.toppings;g.oven=0.01;}
                g.open[OVEN]=false;
                return Some(if g.meal==3 && g.oven==0.{("Пицца на столе","Pizza served")}else{("Выпекается · можно отойти","Baking · take your time")});
            }
            0..=4=>{g.open[i]=!g.open[i];}
            SINK=>{
                g.wash=SINK_RINSE;
                g.sink_job=if carrying{SinkJob::Produce}else if g.dirty>0{SinkJob::Plate}else{SinkJob::Tap};
            }
            MACHINE if matches!(a,Action::LatteArt(1..=3))=>{
                if let Action::LatteArt(n)=a{g.latte_art=n;g.latte_trace=0.;}
                return None;
            }
            MACHINE if g.coffee>=5.=>{g.coffee=0.;g.latte_art=0;g.latte_trace=0.;g.dirty=(g.dirty+1).min(3);}
            MACHINE=>{g.coffee=0.01;g.latte=a==Action::On;g.last_latte=Some(g.latte);g.latte_art=0;g.latte_trace=0.;}
            TABLE=>{
                if super::snacks::RecipeId::from_table(g.meal).is_some() && !g.snacks.eat(){
                    return Some(("Осталась порция","One serving left"));
                }
                if g.meal==1{self.phase=Phase::Empty;self.cuts=0;self.bites=0;}
                if g.meal==2{self.fry=Default::default();}
                g.meal=0;g.dirty=(g.dirty+1).min(3);
                return Some(("Посуда у раковины","Dishes by the sink"));
            }
            HOOD if a==Action::On=>g.hood_lamp=!g.hood_lamp,
            HOOD=>g.fan_speed=if a==Action::Off{0}else{match g.fan_speed{1=>2,2=>3,_=>1}},
            KETTLE=>{
                g.kettle_hold=0.;
                g.kettle=if g.kettle>=4.{0.}else{0.01};
            }
            _=>{}
        }
        None
    }
}

pub(super) fn latte_art_label(a:Action)->(&'static str,&'static str){
    match a{
        Action::LatteArt(1)=>("Нарисовать сердце","Pour a heart"),
        Action::LatteArt(2)=>("Нарисовать розетту","Pour a rosetta"),
        Action::LatteArt(3)=>("Нарисовать тюльпан","Pour a tulip"),
        _=>("Рисунок на пене","Latte art"),
    }
}
