//! The exposed mixer features share pick extents, UI verbs and dispatch.
use super::{Action,Object,Room,Vec3,vec3,bathwater203_state::{Outlet203,Strength203,Heat203}};
pub(super) const PARTS:[(Vec3,Vec3);4]=[
    (super::bath::SHOWER_CONTROL,vec3(0.052,0.030,0.108)),
    (vec3(6.400,0.814,5.054),vec3(0.057,0.036,0.051)),
    (vec3(6.400,0.814,5.386),vec3(0.057,0.036,0.051)),
    (vec3(6.400,0.889,5.220),vec3(0.030,0.034,0.035)),
];
impl Room {
    pub(super) fn mixer_part254(&self)->usize {
        if self.shower_inside202(){return 0;}
        let ray=self.rotation()*Vec3::NEG_Z;
        let mut best=(self.settings.reach_m+0.08,0);
        for (i,(p,h)) in PARTS.into_iter().enumerate() {
            let a=(p-h-self.eye)/ray;let b=(p+h-self.eye)/ray;
            let t=a.min(b).max_element().max(0.);
            if t<best.0 && t<=a.max(b).min_element(){best=(t,i);}
        }
        best.1
    }
    pub(super) fn mixer_primary254(&self)->Action {
        if self.can_stop251(){return Action::Off;}
        match self.mixer_part254(){
            1=>Action::BathFlow203,2=>Action::BathHeat203,3=>Action::BathRoute203,
            _=>if self.water.shower{Action::Off}else{Action::On},
        }
    }
    pub(super) fn mixer_point254(&self)->Vec3 {
        if self.shower_inside202(){self.shower_grip202()}else{PARTS[self.mixer_part254()].0}
    }
    pub(super) fn mixer_outlet254(&mut self,id:u8){
        let next=match id{0=>Outlet203::Rain,1=>Outlet203::Hand,2=>Outlet203::Spout,_=>return};
        if !self.shower_allowed202() || self.target()!=Some(Object::Shower){return;}
        if self.water.shower{self.remember_shower258();}
        self.water.mixer203.outlet=next;
        if !self.quick_shower_outlet203(){self.stop_quick_shower203();}
    }
    pub(super) fn mixer_outlet_label254(&self,id:u8,active_mark:bool)->&'static str{
        let ru=super::russian();
        match (id,ru,active_mark && self.water.mixer203.outlet.id()==id as f32){
            (0,true,true)=>"✓ Верхний душ",(0,false,true)=>"✓ Overhead shower",
            (1,true,true)=>"✓ Ручная лейка",(1,false,true)=>"✓ Hand shower",
            (2,true,true)=>"✓ Излив в ванну",(2,false,true)=>"✓ Tub spout",
            (0,true,_)=>"Верхний душ",(0,false,_)=>"Overhead shower",
            (1,true,_)=>"Ручная лейка",(1,false,_)=>"Hand shower",
            (_,true,_)=>"Излив в ванну",(_,false,_)=>"Tub spout",
        }
    }
    pub(super) fn mixer_change_label254(&self,a:Action)->Option<String>{
        let ru=super::russian();
        let m=&self.water.mixer203;
        let result=match a{
            Action::BathRoute203=>{
                let i=m.outlet.id() as u8;
                format!("{} → {}",self.mixer_outlet_label254(i,false),self.mixer_outlet_label254((i+1)%3,false))
            },
            Action::BathFlow203=>{
                let n=match m.strength{Strength203::Gentle=>0,Strength203::Normal=>1,Strength203::Strong=>2};
                let p=if ru{["слабый","средний","сильный"]}else{["gentle","normal","strong"]};
                format!("{}: {} → {}",if ru{"Напор"}else{"Pressure"},p[n],p[(n+1)%3])
            },
            Action::BathHeat203=>{
                let n=match m.heat{Heat203::Cold=>0,Heat203::Warm=>1,Heat203::Hot=>2};
                let t=[20,36,42];
                format!("{} → {} °C",self.bath_thermometer232().0,t[(n+1)%3])
            },
            Action::BathTemp258(up)=>{
                let c=self.bath_thermometer232().0;
                let next=(i16::from(c)+if up{1}else{-1}).clamp(20,42);
                let sign=if up{"+1"}else{"−1"};
                format!("{sign} °C · {next} °C")
            },
            Action::BathEvening251=>(if ru{"Набрать ванну · ночник · тёплое полотенце"}else{"Fill bath · night light · warm towel"}).to_owned(),
            _=>return None,
        };
        Some(result)
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify(out:&std::path::Path) {
    use eframe::egui::{self,Event,Key,Modifiers,Pos2,RawInput,Rect};
    fn aim(r:&mut Room,p:Vec3){let d=(p-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();}
    fn press(r:&mut Room,shift:bool){
        let modif=if shift{Modifiers::SHIFT}else{Modifiers::NONE};
        let ctx=egui::Context::default();
        let ev=Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:modif};
        let _=ctx.run(RawInput{events:vec![ev],modifiers:modif,..Default::default()},
            |c|c.input(|i|r.compact_interaction_input(i,Rect::from_min_size(Pos2::ZERO,egui::vec2(540.,420.)))));
    }
    let mut r=Room::default();r.has_resident=false;
    for (i,(p,_)) in PARTS.into_iter().enumerate() {
        r.eye=vec3(5.40,1.43,p.z);
        aim(&mut r,p);
        assert!(r.target()==Some(Object::Shower) && r.mixer_part254()==i,"mixer part {i} unavailable at {p:?}");
        let old=(r.water.mixer203.outlet,r.water.mixer203.strength,r.water.mixer203.heat);
        if i!=0{
            press(&mut r,false);
            let new=(r.water.mixer203.outlet,r.water.mixer203.strength,r.water.mixer203.heat);
            assert_eq!((old.0!=new.0,old.1!=new.1,old.2!=new.2),(i==3,i==1,i==2),"detail {i} affects another setting");
            assert!(!r.water.shower);
        }
    }
    r.eye=vec3(5.40,1.43,5.239);aim(&mut r,PARTS[0].0);
    press(&mut r,true);
    assert!(r.wheel==Some(Object::Shower) && !r.water.shower);
    for id in [2,0,1]{
        let options=r.actions(Object::Shower);
        r.choose(*options.iter().find(|c|c.action==Action::BathOutlet254(id)).expect("direct outlet"));
        assert!(!r.water.shower && r.water.mixer203.outlet.id()==id as f32);
        assert!(r.mixer_outlet_label254(id,true).starts_with('✓'));
    }
    r.wheel=None;press(&mut r,false);
    for _ in 0..120{r.tick(0.016);}
    assert!(r.water.shower);
    r.drink.held=true;aim(&mut r,PARTS[0].0);
    press(&mut r,false);assert!(!r.water.shower && r.drink.held);
    r.drink.held=false;
    r.water.mixer203.outlet=Outlet203::Hand;
    r.water.mixer203.strength=Strength203::Gentle;
    r.water.fine_c258=Some(36);
    let old=r.bath_thermometer232().0;
    for _ in 0..2{
        let choice=*r.actions(Object::Shower).iter().find(|x|x.action==Action::BathTemp258(true)).unwrap();
        r.choose(choice);
    }
    assert_eq!(r.bath_thermometer232().0,old+2);
    assert!(!r.water.shower && r.water.mixer203.strength==Strength203::Gentle);
    r.water.shower=true;r.remember_shower258();r.water.shower=false;
    let profile=serde_json::to_string(&r.bath_comfort2()).unwrap();
    let mut next=Room::default();next.load_bath_comfort2(serde_json::from_str(&profile).unwrap());
    assert!(!next.water.shower);
    next.water.mixer203.outlet=Outlet203::Spout;
    next.quick_shower203();
    assert!(next.water.shower && next.water.mixer203.outlet==Outlet203::Hand
        && next.water.mixer203.strength==Strength203::Gentle && next.bath_thermometer232().0==old+2);
    super::wheel::verify_mixer_hud254();
    std::fs::write(out.join("bath-mixer254.txt"),"PASS body/pressure/heat/diverter different real rays; native E changes one setting only; three direct outlets preserve valve, Shift+E opening-frame/release/persistent choices/close via real egui HUD; mug-carry water stop; exact +1°C steps and quick shower roundtrip never auto-starts.\n").unwrap();
}
