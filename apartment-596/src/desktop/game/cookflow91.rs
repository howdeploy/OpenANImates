//! Independent zone power and oven program. The existing quick recipes are
//! still one gesture. Players can use the physical panel for finer control.
use super::{Action,Room,Vec3,russian,vec3};
use super::kitchen::{Kitchen,Phase};

pub(super) const PAN_HOB:usize=10;
pub(super) const SOUP_HOB:usize=11;
pub(super) const OVEN_MODE:usize=12;
pub(super) const LABELS:[(&str,&str);3]=[
    ("Конфорка сковороды","Pan zone"),("Конфорка кастрюли","Pot zone"),("Режим духовки","Oven program"),
];

#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub(super) enum Oven {
    #[default] Classic,
    Fan,
    Crisp,
}
impl Oven{
    pub(super) fn seconds(self)->f32{match self{Self::Classic=>12.,Self::Fan=>9.,Self::Crisp=>15.}}
    fn next(self)->Self{match self{Self::Classic=>Self::Fan,Self::Fan=>Self::Crisp,Self::Crisp=>Self::Classic}}
    fn labels(self)->(&'static str,&'static str){
        match self{
            Self::Classic=>("Верх и низ · 12 с","Top and bottom · 12 s"),
            Self::Fan=>("Конвекция · 9 с","Convection · 9 s"),
            Self::Crisp=>("Румяная корочка · 15 с","Crisp crust · 15 s"),
        }
    }
    pub(super) fn factor(self)->f32{12./self.seconds()}
}

pub(super) struct Hobs{pub(super) soup:u8,pub(super) pan:u8,pub(super) pan_heat:f32}
impl Default for Hobs{fn default()->Self{Self{soup:3,pan:0,pan_heat:0.}}}
impl Hobs{
    pub(super) fn energy(level:u8)->f32{[0.,0.46,0.73,1.][usize::from(level.min(3))]}
    fn cycle(level:u8)->u8{match level{1=>2,2=>3,_=>1}}
    pub(super) fn step(&mut self,dt:f32){
        let target=Self::energy(self.pan);
        self.pan_heat+=(target-self.pan_heat).clamp(-dt*0.118,dt*0.42);
    }
}

pub(super) fn point(i:usize)->Vec3{match i{
    PAN_HOB=>vec3(-3.392,0.959,7.292),
    SOUP_HOB=>vec3(-3.392,0.959,7.606),
    _=>vec3(-3.178,0.800,7.238)
}}
pub(super) fn size(i:usize)->Vec3{
    if i==OVEN_MODE{vec3(0.033,0.049,0.049)}else{vec3(0.031,0.061,0.065)}
}

impl Kitchen{
    pub(super) fn cook_controls(&self,i:usize)->Vec<Action>{
        use Action::*;
        match i{
            PAN_HOB if self.hobs.pan>0=>vec![Inspect,Off],
            PAN_HOB=>vec![Inspect],
            SOUP_HOB if self.galley.help=>vec![],
            SOUP_HOB if self.powered=>vec![Inspect,Off],
            SOUP_HOB if matches!(self.phase,Phase::Empty|Phase::Loaded)=>vec![Inspect],
            OVEN_MODE if self.galley.oven==0.=>vec![Inspect],
            _=>vec![],
        }
    }
    pub(super) fn cook_control_label(&self,i:usize,a:Action)->&'static str{
        let words=if i==OVEN_MODE{self.galley.oven_program.next().labels()}
            else if a==Action::Off{("Выключить конфорку","Switch zone off")}
            else{
                let v=if i==PAN_HOB{self.hobs.pan}else if self.powered{self.hobs.soup}else{0};
                match Hobs::cycle(v){
                    1=>("Слабый нагрев","Low heat"),
                    2=>("Средний нагрев","Medium heat"),
                    _=>("Сильный нагрев","High heat"),
                }
            };
        if russian(){words.0}else{words.1}
    }
    pub(super) fn use_cook_control(&mut self,i:usize,a:Action)->Option<(&'static str,&'static str)>{
        match i{
            PAN_HOB=>{
                self.hobs.pan=if a==Action::Off{0}else{Hobs::cycle(self.hobs.pan)};
                Some(match self.hobs.pan{
                    0=>("Сковорода остывает","Pan zone cooling"),
                    1=>("Сковорода: слабый нагрев","Pan zone: low"),
                    2=>("Сковорода: средний нагрев","Pan zone: medium"),
                    _=>("Сковорода: сильный нагрев","Pan zone: high"),
                })
            }
            SOUP_HOB=>{
                if a==Action::Off{self.powered=false;return Some(("Кастрюля остывает","Pot zone cooling"));}
                self.hobs.soup=Hobs::cycle(if self.powered{self.hobs.soup}else{0});
                self.powered=true;
                Some(match self.hobs.soup{
                    1=>("Кастрюля: слабый нагрев","Pot zone: low"),
                    2=>("Кастрюля: средний нагрев","Pot zone: medium"),
                    _=>("Кастрюля: сильный нагрев","Pot zone: high"),
                })
            }
            OVEN_MODE=>{
                self.galley.oven_program=self.galley.oven_program.next();
                Some(self.galley.oven_program.labels())
            }
            _=>None,
        }
    }
    pub(super) fn cook_flow(&self)->[f32;4]{
        [self.hobs.pan_heat,self.hobs.pan as f32,if self.powered{self.hobs.soup as f32}else{0.},self.galley.oven_program as u8 as f32]
    }
}

#[cfg(feature="room-dev")]
pub(super) fn checks(){
    use super::galley::OVEN;
    use super::{Action::*,Object};
    let mut k=Kitchen::default();
    k.phase=Phase::Loaded;
    let _=k.station_use(PAN_HOB,Inspect);
    assert_eq!((k.hobs.pan,k.powered),(1,false));
    let _=k.station_use(SOUP_HOB,Inspect);
    assert_eq!((k.hobs.pan,k.hobs.soup,k.powered),(1,1,true));
    for _ in 0..45{k.step(0.016);}
    let h=k.heat;let pan=k.hobs.pan_heat;
    let _=k.station_use(PAN_HOB,Off);
    assert_eq!((k.hobs.pan,k.powered),(0,true));
    k.step(0.016);
    assert!(k.hobs.pan_heat<pan && k.hobs.pan_heat>0. && k.heat>h);
    let _=k.control_action(Object::Pan,Inspect);
    assert_eq!(k.hobs.pan,3,"quick recipe starts a cold zone at quick power");
    let _=k.station_use(PAN_HOB,Off);
    let t=k.fry.time;
    for _ in 0..30{k.step(0.016);}
    assert_eq!(k.fry.time,t,"pan heat off pauses its cook timer");

    for (mode,secs) in [(Oven::Classic,12.0),(Oven::Fan,9.0),(Oven::Crisp,15.0)]{
        let mut g=Kitchen::default();g.galley.oven_program=mode;
        g.galley.open[OVEN]=true;g.galley.slide[OVEN]=1.;
        let _=g.station_use(OVEN,On);
        assert!(g.station_actions(OVEN_MODE).is_empty());
        // Time starts on physically closed door, not while a hot door is moving.
        for _ in 0..65{g.step(0.016);}
        let progress=g.galley.oven;
        assert!(progress>0. && progress<1.5);
        g.galley.open[OVEN]=true;
        for _ in 0..65{g.step(0.016);}
        assert_eq!(g.galley.oven,progress);
        g.galley.open[OVEN]=false;
        for _ in 0..65{g.step(0.016);}
        let baseline=g.galley.oven;
        for _ in 0..30{g.step(0.016);}
        assert!((g.galley.oven-baseline-0.48*12./secs).abs()<0.001);
        for _ in 0..1000{g.step(0.016);}
        assert_eq!(g.galley.oven,12.);
    }
    eprintln!("COOKFLOW91_OK independent_hobs=2 cooling=1 oven_modes=3 physical_pause=1");
}
#[cfg(feature="room-dev")]
pub(super) fn view(r:&mut Room,mode:&str){
    let k=&mut r.kitchen;
    match mode{
        "flow-hobs"=>{k.hobs.pan=2;k.hobs.pan_heat=0.74;k.hobs.soup=3;k.powered=true;k.heat=0.96;k.phase=Phase::Loaded;}
        "flow-residual"=>{k.hobs.pan_heat=0.7;k.heat=0.74;}
        "flow-oven-fan"=>{k.galley.oven=5.75;k.galley.oven_program=Oven::Fan;k.galley.baked=15;}
        "flow-oven-crisp"=>{k.galley.oven=9.;k.galley.oven_program=Oven::Crisp;k.galley.baked=15;}
        "flow-oven-tray"=>{k.galley.oven=12.;k.galley.open[4]=true;k.galley.slide[4]=1.;k.galley.baked=15;}
        "flow-oven-empty"=>{k.galley.open[4]=true;k.galley.slide[4]=1.;}
        _=>{}
    }
}
