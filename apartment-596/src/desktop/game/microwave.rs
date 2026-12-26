//! Independent microwave. Owns one real soup bowl only while it is on the tray.
use super::{actions, dinner::Meal, kitchen, russian, smooth, vec3, Action, HandSide, Motion, Object, Quat, Room, Vec3};

pub(super) const BODY:Vec3=vec3(-3.6615,1.3485,4.585);
const HALF:Vec3=vec3(0.1745,0.1795,0.195);
const HINGE:Vec3=vec3(-3.511,1.359,4.752);
const ARC:f32=-1.56;
pub(super) const DISC:Vec3=vec3(-3.659,1.292,4.585);
// Authored bowl bottom .931, origin .976: put the foot 1 mm above the platter.
pub(super) const DISH:Vec3=vec3(DISC.x,DISC.y+0.046,DISC.z);
pub(super) const THROAT:Vec3=vec3(-3.312,DISH.y,DISC.z);
pub(super) const START:Vec3=vec3(-3.506,1.217,4.457);
pub(super) const TIMER:Vec3=vec3(-3.506,1.217,4.496);
const TIMER_MINUS:Vec3=vec3(-3.506,1.217,4.523);
pub(super) const STOP:Vec3=vec3(-3.506,1.217,4.704);
const GRIP:Vec3=vec3(-3.487,1.395,4.429);
const TIMES:[f32;3]=[10.,20.,30.];

#[derive(Default)]
pub(super) struct Microwave {
    door:f32,
    door_from:f32,
    presets:usize,
    remaining:f32,
    powered:bool,
    ready:bool,
    loaded:bool,
    angle:f32,
    warm:f32,
}

impl Microwave{
    pub(super) fn loaded(&self)->bool{self.loaded}
    pub(super) fn status144(&self)->Option<(&'static str,&'static str)>{
        if self.powered{Some(("Разогревается","Heating"))}
        else if self.ready{Some(("Разогрето","Warmed"))}
        else if self.loaded()&&self.remaining>0.{Some(("Нагрев на паузе","Heating paused"))}
        else{None}
    }
    pub(super) fn open(&self)->bool{self.door>=0.999}
    fn shut(&self)->bool{self.door<=0.001}
    pub(super) fn powered(&self)->bool{self.powered}
    pub(super) fn dish_rotation(&self)->Quat{Quat::from_rotation_y(self.angle)}
    pub(super) fn display(&self)->f32{
        if self.ready{0.}else if self.remaining>0.{self.remaining.ceil()}else{TIMES[self.presets]}
    }
    pub(super) fn pose(&self)->[f32;4]{
        [self.door,self.angle,self.display(),if self.powered{1.}else{(self.door*5.).clamp(0.,1.)*0.74}]
    }
    pub(super) fn warm(&self)->f32 {self.warm}
    pub(super) fn stash(&mut self) {*self=Self::default();}
    pub(super) fn step(&mut self,dt:f32)->bool{
        if !dt.is_finite() || dt<=0.{return false;}
        if !self.powered{
            self.warm=(self.warm-dt*0.0018).max(0.);
            return false;
        }
        if !self.shut() || !self.loaded{self.powered=false;return false;}
        let used=dt.min(self.remaining);
        self.angle=(self.angle+used*0.91).rem_euclid(std::f32::consts::TAU);
        self.warm=(self.warm+used*0.056).min(1.);
        self.remaining=(self.remaining-used).max(0.);
        if self.remaining<=0.00001{
            self.remaining=0.;self.powered=false;self.ready=true;true
        }else{false}
    }
    pub(super) fn grip(&self,i:usize)->Vec3 {
        match i {
            1=>START,2=>TIMER,3=>STOP,4=>TIMER_MINUS,_=>self.door_at(GRIP,self.door),
        }
    }
    fn door_at(&self,p:Vec3,f:f32)->Vec3{
        HINGE+Quat::from_rotation_y(ARC*f)*(p-HINGE)
    }
    pub(super) fn normal(&self,i:usize)->Vec3 {
        if i==0{Quat::from_rotation_y(ARC*self.door)*Vec3::X}else{Vec3::X}
    }
    fn clear_swing(&self,eye:Vec3,opening:bool)->bool{
        let to=if opening{1.}else{0.};
        (0..=20).all(|j|{
            let f=self.door+(to-self.door)*j as f32/20.;
            let a=self.door_at(vec3(-3.515,eye.y,4.437),f);
            let b=self.door_at(vec3(-3.515,eye.y,4.750),f);
            let d=b-a;
            let t=((eye-a).dot(d)/d.length_squared()).clamp(0.,1.);
            (eye-a-d*t).length_squared()>0.195*0.195
        })
    }
    pub(super) fn volumes(&self)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_ {
        let a=ARC*self.door;
        let (s,c)=a.sin_cos();
        let half=vec3(0.026*c.abs()+0.036*s.abs(),0.129,0.026*s.abs()+0.036*c.abs());
        [
            (Object::Solid,BODY,HALF),
            (Object::Microwave(0),vec3(-3.560,1.384,4.587),vec3(0.019,0.091,0.131)),
            (Object::Microwave(1),START,vec3(0.044,0.019,0.017)),
            (Object::Microwave(2),TIMER,vec3(0.044,0.019,0.013)),
            (Object::Microwave(3),STOP,vec3(0.044,0.019,0.018)),
            (Object::Microwave(4),TIMER_MINUS,vec3(0.044,0.019,0.013)),
        ].into_iter().chain((0..5).map(move|j|{
            let p=self.door_at(vec3(-3.515,1.385,4.464+0.061*j as f32),self.door);
            (Object::Microwave(0),p,half)
        })).chain([(Object::Microwave(0),self.grip(0),vec3(0.030,0.064,0.029))])
    }
}

pub(super) fn name(i:usize)->(&'static str,&'static str){
    match i{
        1=>("Пуск СВЧ","Start microwave"),2=>("Таймер +","Timer +"),3=>("Стоп СВЧ","Stop microwave"),4=>("Таймер −","Timer −"),
        _=>("Микроволновка","Microwave"),
    }
}

impl Room {
    pub(super) fn microwave_hint(&self,i:usize)->&'static str{
        let m=&self.kitchen.microwave;
        let (ru,en)=match i{
            1 if !m.loaded()=>("Сначала поставь миску внутрь","Place soup inside first"),
            1 if m.open()=>("Закрой дверцу","Close the microwave door"),
            1 if m.powered()=>("Суп подогревается","Warming soup"),
            2|4 if m.powered()=>("Останови нагрев, чтобы изменить таймер","Stop heating to change the timer"),
            2=>("Максимум: 30 с","Maximum: 30 sec"),
            4=>("Минимум: 10 с","Minimum: 10 sec"),
            3=>("Нагрев не запущен","Not heating"),
            _=>("Микроволновка","Microwave"),
        };
        if russian(){ru}else{en}
    }

    pub(super) fn microwave_label(&self,i:usize,action:Action)->Option<&'static str>{
        let m=&self.kitchen.microwave;
        let (ru,en)=match action{
            Action::Open if m.powered()=>("Пауза и открыть","Pause and open"),
            Action::Open=>("Открыть дверцу","Open door"),
            Action::Close=>("Закрыть дверцу","Close door"),
            Action::On if m.remaining>0.=>("Продолжить нагрев","Resume warming"),
            Action::On=>("Подогреть суп","Warm soup"),
            Action::Off=>("Остановить нагрев","Stop heating"),
            Action::TakeMeal if m.warm()>=0.45=>("Достать тёплую миску","Take warm soup"),
            Action::TakeMeal=>("Достать миску","Take bowl"),
            Action::PutMeal=>("Поставить миску внутрь","Place bowl inside"),
            Action::Move=>match if i==4{m.presets.saturating_sub(1)}else{(m.presets+1).min(TIMES.len()-1)} {
                0=>("Таймер: 10 с","Set 10 sec"),
                1=>("Таймер: 20 с","Set 20 sec"),
                _=>("Таймер: 30 с","Set 30 sec"),
            },
            _=>return None,
        };
        Some(if russian(){ru}else{en})
    }

    pub(super) fn microwave_choices(&self,i:usize)->Vec<Action>{
        if self.seat.is_some() || self.airtime>0. || self.flight.is_some() || self.motion.is_some()
            || self.carry.is_some() || self.kitchen.carrying() || self.drink.service.is_some()
            || self.interactions.reserved() || self.apartment.reserved(Object::Microwave(i))
            || self.kitchen.galley.held_meal.is_none() && !self.kitchen_hands_ready(){return Vec::new();}
        let m=&self.kitchen.microwave;
        if self.eye.distance(m.grip(i))>self.settings.reach_m+0.18{return Vec::new();}
        let mut out=Vec::new();
        let hands=self.kitchen.galley.held_meal;
        if i==0{
            if m.shut(){out.push(Action::Open);}
            if m.open(){
                if m.loaded() && hands.is_none(){out.push(Action::TakeMeal);}
                if !m.loaded() && hands==Some(Meal::Soup){out.push(Action::PutMeal);}
                out.push(Action::Close);
            }
        }else if hands.is_none(){match i{
            1 if m.shut() && m.loaded() && !m.powered()=>out.push(Action::On),
            2 if !m.powered() && m.presets<TIMES.len()-1=>out.push(Action::Move),
            4 if !m.powered() && m.presets>0=>out.push(Action::Move),
            3 if m.remaining>0. || m.ready=>out.push(Action::Off),
            _=>{},
        }}
        out
    }

    pub(super) fn start_microwave(&mut self,i:usize,step:actions::Step,gesture:super::settings::Gesture){
        let a=step.motion;
        if !self.microwave_choices(i).contains(&a){return;}
        let m=&mut self.kitchen.microwave;
        let swing=matches!(a,Action::Open|Action::Close);
        if swing && !m.clear_swing(self.eye,a==Action::Open){
            self.notice(if russian(){"Отойди немного от дверцы"}else{"Step back from the microwave door"}.into());
            return;
        }
        if a==Action::Open || a==Action::Off {m.powered=false;}
        if swing {m.door_from=m.door;}
        let meal=matches!(a,Action::TakeMeal|Action::PutMeal);
        let duration=if swing{0.84}else if meal{1.18}else{0.44};
        self.motion=Some(Motion{action:a,object:Object::Microwave(i),
            hand:if meal{HandSide::Left}else{HandSide::Right},time:0.,duration,speed:1.,
            sounds:None,gesture,start:self.eye,angles:[self.yaw,self.pitch]});
    }

    pub(super) fn microwave_action(&mut self,i:usize,action:Action,time:f32,duration:f32,done:bool){
        let m=&mut self.kitchen.microwave;
        if matches!(action,Action::Open|Action::Close){
            let f=smooth(((time-0.12)/(duration-0.25)).clamp(0.,1.));
            let end=if action==Action::Open{1.}else{0.};
            m.door=m.door_from+(end-m.door_from)*f;
            if done{m.door=end;}
            return;
        }
        if !done{return;}
        match action{
            Action::On if m.shut() && m.loaded=>{
                if m.remaining<=0.{m.remaining=TIMES[m.presets];}
                m.ready=false;m.powered=true;
            }
            Action::Off=>{m.remaining=0.;m.ready=false;m.powered=false;}
            Action::Move=>{
                m.presets=if i==4{m.presets.saturating_sub(1)}else{(m.presets+1).min(TIMES.len()-1)};
                m.remaining=0.;m.ready=false;
            }
            Action::PutMeal if m.open() && !m.loaded && self.kitchen.galley.held_meal==Some(Meal::Soup)=>{
                self.kitchen.galley.held_meal=None;m.loaded=true;
            }
            Action::TakeMeal if m.open() && m.loaded && self.kitchen.galley.held_meal.is_none()=>{
                self.kitchen.galley.held_meal=Some(Meal::Soup);
                m.loaded=false;m.remaining=0.;m.ready=false;
            }
            _=>{},
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify()->String{
    fn action(r:&mut Room,i:usize,a:Action) {
        let obj=Object::Microwave(i);
        assert!(r.available(obj).contains(&a),"Microwave action unavailable");
        r.act(obj,actions::Step::plain(a),r.settings.gesture);
        assert!(r.motion.is_some(),"Microwave motion did not start");
        for _ in 0..85{r.tick(0.016);}
        assert!(r.motion.is_none(),"Microwave motion did not finish");
    }
    fn aim(r:&mut Room,p:Vec3,obj:Object){
        let d=(p-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        assert!(r.aim(true).0==Some(obj),"Microwave independent aim target failed");
    }
    let mut r=Room::default();
    r.eye=vec3(-2.64,1.55,4.57);
    aim(&mut r,GRIP,Object::Microwave(0));
    assert!(r.available(Object::Microwave(1)).is_empty());
    action(&mut r,0,Action::Open);
    assert!(r.kitchen.microwave.open());
    assert_eq!(r.kitchen.microwave.pose()[3],0.74);
    r.kitchen.phase=kitchen::Phase::Served;
    r.kitchen.galley.held_meal=Some(Meal::Soup);
    aim(&mut r,vec3(-3.545,1.392,4.587),Object::Microwave(0));
    action(&mut r,0,Action::PutMeal);
    assert!(!r.meal_hands_busy() && r.kitchen.microwave.loaded());
    assert!(!r.available(Object::Soup).contains(&Action::TakeMeal));
    assert!(r.available(Object::Microwave(1)).is_empty());
    action(&mut r,0,Action::Close);
    aim(&mut r,TIMER,Object::Microwave(2));
    action(&mut r,2,Action::Move);
    assert_eq!(r.kitchen.microwave.display(),20.);
    aim(&mut r,TIMER_MINUS,Object::Microwave(4));
    action(&mut r,4,Action::Move);
    assert_eq!(r.kitchen.microwave.display(),10.);
    assert!(r.available(Object::Microwave(4)).is_empty());
    action(&mut r,2,Action::Move);
    aim(&mut r,START,Object::Microwave(1));
    action(&mut r,1,Action::On);
    for _ in 0..125{r.tick(0.016);}
    assert!(r.kitchen.microwave.powered() && r.kitchen.microwave.display()<20.);
    action(&mut r,0,Action::Open);
    let paused=r.kitchen.microwave.display();
    let angle=r.kitchen.microwave.angle;
    for _ in 0..100{r.tick(0.016);}
    assert!(!r.kitchen.microwave.powered() && r.kitchen.microwave.display()==paused
        && r.kitchen.microwave.angle==angle);
    action(&mut r,0,Action::Close);
    action(&mut r,1,Action::On);
    aim(&mut r,STOP,Object::Microwave(3));
    action(&mut r,3,Action::Off);
    assert_eq!(r.kitchen.microwave.display(),20.);
    action(&mut r,1,Action::On);
    for _ in 0..1300{r.tick(0.016);}
    assert!(!r.kitchen.microwave.powered() && r.kitchen.microwave.ready);
    assert_eq!(r.kitchen.microwave.display(),0.);
    assert!(r.kitchen.microwave.warm()>=0.75);
    action(&mut r,0,Action::Open);
    action(&mut r,0,Action::TakeMeal);
    assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Soup));
    assert!(!r.kitchen.microwave.loaded());
    format!("Five independent aim points; same bowl loaded, no duplicate; empty/open interlock; light, timer, count, turntable, pause, resume, stop, warm and retake: PASS. Bowl base at Y {:.3} m.\n",DISC.y)
}

#[cfg(feature="room-dev")]
pub(super) fn preview(r:&mut Room,state:&str){
    r.kitchen.microwave=Microwave::default();
    let m=&mut r.kitchen.microwave;
    match state{
        "open"=>m.door=1.,
        "food"=>{m.door=1.;m.loaded=true;r.kitchen.phase=kitchen::Phase::Served;},
        "run"=>{m.loaded=true;m.powered=true;m.remaining=9.;m.angle=0.69;m.warm=0.58;r.kitchen.phase=kitchen::Phase::Served;},
        _=>{},
    }
}

include!("microwave164.inc.rs");
