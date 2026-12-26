//! Three counter appliances with independent physical targets and state.
use super::{russian, smooth, vec3, Action, Mat4, Object, Quat, Room, Vec3};

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
#[repr(u8)]
pub(super) enum Tool {
    #[default] Toaster=0, Blender=1, Frother=2,
}
impl Tool {
    pub(super) const ALL:[Self;3]=[Self::Toaster,Self::Blender,Self::Frother];
    pub(super) fn from_index(i:u8)->Option<Self>{Self::ALL.get(i as usize).copied()}
    pub(super) const fn index(self)->usize{self as usize}
    fn seconds(self)->f32{match self{Self::Toaster=>3.2,Self::Blender=>4.1,Self::Frother=>3.6}}
    pub(super) fn name(self)->(&'static str,&'static str){match self{
        Self::Toaster=>("Тостер","Toaster"),Self::Blender=>("Блендер","Blender"),
        Self::Frother=>("Вспениватель","Milk frother"),
    }}
    // Matches room.vert. Geometry stays canonical; housing and motion are
    // displaced only once. No duplicate appliance templates or scene buffers.
    pub(super) fn offset(self)->Vec3{match self{
        Self::Toaster=>Vec3::ZERO,Self::Blender=>vec3(-0.008,0.,0.305),
        Self::Frother=>vec3(0.308,0.,-1.664),
    }}
    pub(super) fn control(self)->Vec3{
        (match self{
            Self::Toaster=>vec3(-3.623,1.034,6.165), // front lever
            Self::Blender=>vec3(-3.6316,0.977,6.165), // knob
            Self::Frother=>vec3(-3.6488,0.986,6.165), // button
        })+self.offset()
    }
    pub(super) fn pivot(self)->Vec3 {
        match self{
            Self::Toaster=>vec3(-3.709,0.929,6.165),
            Self::Blender=>vec3(-3.709,1.043,6.165),
            Self::Frother=>vec3(-3.709,0.963,6.165),
        }
    }
    pub(super) fn lip(self)->Vec3{
        match self{
            Self::Toaster=>Vec3::ZERO,
            Self::Blender=>vec3(0.024,0.159,0.),
            Self::Frother=>vec3(0.026,0.133,0.),
        }
    }
    pub(super) fn volumes()->impl Iterator<Item=(Object,Vec3,Vec3)> {
        Self::ALL.into_iter().flat_map(|tool|{
            let offset=tool.offset();
            let (body,half)=match tool{
                Self::Toaster=>(vec3(-3.709,1.000,6.165),vec3(0.073,0.071,0.098)),
                Self::Blender=>(vec3(-3.709,1.063,6.174),vec3(0.065,0.134,0.076)),
                Self::Frother=>(vec3(-3.709,1.023,6.176),vec3(0.053,0.094,0.064)),
            };
            let object=Object::Appliance(tool);
            [(object,tool.control(),vec3(0.020,0.025,0.027)),(object,body+offset,half)]
        })
    }
}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
enum Stage{#[default] Idle,Running,Ready}

#[derive(Clone,Copy,Default)]
struct Slot { stage:Stage, age:f32 }
impl Slot {
    fn reset(&mut self){*self=Self::default();}
    fn start(&mut self){self.stage=Stage::Running;self.age=0.;}
    fn pose(self,tool:Tool)->[f32;4]{
        let speed=match self.stage{
            Stage::Idle=>0.,Stage::Running=>(self.age/tool.seconds()).clamp(0.,1.),
            Stage::Ready if tool==Tool::Toaster=>(self.age/0.45).clamp(0.,1.),
            Stage::Ready=>0.,
        };
        [0.,self.stage as u8 as f32,speed,0.] // transfer flag, stage, progress, drained fraction
    }
}

#[derive(Clone,Copy)]
pub(super) struct BlenderPending120{
    pub(super) mask:u16,
    pub(super) fruit:u8,
    pub(super) pose:[f32;4],
}

#[derive(Default)]
pub(super) struct Appliances {
    slots:[Slot;3],
    pub(super) fruit112:u8,
    pub(super) blender_pending120:Option<BlenderPending120>,
}
impl Appliances{
    pub(super) fn consume_blend120(&mut self){
        self.slots[Tool::Blender.index()].reset();
        self.fruit112=0;
    }
    pub(super) fn running(&self,tool:Tool)->bool{self.slots[tool.index()].stage==Stage::Running}
    pub(super) fn ready(&self,tool:Tool)->bool{self.slots[tool.index()].stage==Stage::Ready}
    pub(super) fn cookbook_progress(&self,tool:Tool)->Option<(f32,f32)>{
        self.running(tool).then_some((self.slots[tool.index()].age,tool.seconds()))
    }
    pub(super) fn step(&mut self,dt:f32){
        if !dt.is_finite() || dt<=0.{return;}
        for tool in Tool::ALL{
            let a=&mut self.slots[tool.index()];
            match a.stage{
                Stage::Running=>{
                    a.age+=dt;
                    if a.age>=tool.seconds(){a.stage=Stage::Ready;a.age=0.;}
                }
                Stage::Ready if tool==Tool::Toaster=>a.age=(a.age+dt).min(0.45),
                _=>{},
            }
        }
    }
    fn pose(&self)->[[f32;4];3]{Tool::ALL.map(|tool|self.slots[tool.index()].pose(tool))}
}

impl Room{
    pub(super) fn appliance_choices(&self,tool:Tool)->Vec<Action>{
        use Action::*;
        if tool==Tool::Blender && self.mug_source120(Object::Appliance(tool)).is_some(){return vec![Inspect];}
        if self.seat.is_some() || self.busy_hand() || self.airtime>0. || self.flight.is_some()
            || self.eye.distance(tool.control())>self.settings.reach_m+0.10{return vec![];}
        let g=&self.kitchen.galley;
        match (tool,g.appliances.slots[tool.index()].stage){
            (_,Stage::Idle)=>vec![Inspect],
            (_,Stage::Running)=>vec![Off],
            (Tool::Toaster,Stage::Ready) if !g.snacks.busy() && g.snacks.ready.is_none()=>vec![Inspect,Off],
            (Tool::Toaster,Stage::Ready)=>vec![Off],
            (Tool::Blender,Stage::Ready)=>vec![Inspect,Off],
            (Tool::Frother,Stage::Ready) if g.coffee>=5. && !g.latte=>vec![Inspect,On,Off],
            (Tool::Frother,Stage::Ready)=>vec![Inspect,Off],
        }
    }
    pub(super) fn appliance_label(&self,tool:Tool,action:Action)->Option<&'static str>{
        let g=&self.kitchen.galley;
        if action==Action::Inspect && self.mug_source120(Object::Appliance(tool)).is_some(){
            return Some(if russian(){"Налить в кружку"}else{"Pour into mug"});
        }
        let (ru,en)=match (tool,g.appliances.slots[tool.index()].stage,action){
            (Tool::Toaster,Stage::Idle,Action::Inspect)=>("Поджарить два тоста","Toast two slices"),
            (Tool::Blender,Stage::Idle,Action::Inspect)=>("Сделать смузи","Make a smoothie"),
            (Tool::Frother,Stage::Idle,Action::Inspect)=>("Вспенить молоко","Froth milk"),
            (Tool::Toaster,Stage::Ready,Action::Inspect)=>("Выложить тосты","Plate toast"),
            (Tool::Blender,Stage::Ready,Action::Inspect)=>("Выпить смузи","Drink smoothie"),
            (Tool::Frother,Stage::Ready,Action::Inspect)=>("Выпить молоко","Drink frothed milk"),
            (Tool::Frother,Stage::Ready,Action::On)=>("Добавить пену в эспрессо","Add foam to espresso"),
            (_,Stage::Running,Action::Off)=>("Остановить","Stop"),
            (Tool::Toaster,Stage::Ready,Action::Off) if g.snacks.ready.is_some() || g.snacks.busy()=>
                ("Убрать тосты: тарелка занята","Clear toast: plate occupied"),
            (_,Stage::Ready,Action::Off)=>("Убрать","Clear"),
            _=>return None,
        };
        Some(if russian(){ru}else{en})
    }
    pub(super) fn appliance_duration(&self,tool:Tool,action:Action)->f32{
        if action==Action::Inspect && self.kitchen.galley.appliances.ready(tool)
            && tool!=Tool::Toaster {1.65}
        else if action==Action::Inspect {0.88} else {0.58}
    }
    pub(super) fn do_appliance(&mut self,tool:Tool,action:Action){
        if !self.appliance_choices(tool).contains(&action){return;}
        let ru=russian();
        let g=&mut self.kitchen.galley;
        let a=&mut g.appliances.slots[tool.index()];
        let words=match (tool,a.stage,action){
            (Tool::Toaster,Stage::Idle,Action::Inspect)=>{a.start();("Тосты поджариваются","Toasting")}
            (Tool::Blender,Stage::Idle,Action::Inspect)=>{
                if let Some(pending)=g.appliances.blender_pending120.take(){
                    // The button contact is the recipe commit boundary.
                    g.appliances.fruit112=pending.fruit;
                }else{
                    g.appliances.fruit112=0;
                    g.snacks.finish_smoothie();
                }
                a.start();("Смузи смешивается","Blending")
            }
            (Tool::Frother,Stage::Idle,Action::Inspect)=>{a.start();("Молоко вспенивается","Frothing")}
            (_,Stage::Running,Action::Off)=>{a.reset();if tool==Tool::Blender{g.appliances.fruit112=0;}("Остановлено","Stopped")}
            (_,Stage::Ready,Action::Off)=>{a.reset();if tool==Tool::Blender{g.appliances.fruit112=0;}("Убрано","Cleared")}
            (Tool::Toaster,Stage::Ready,Action::Inspect)=>{
                if !g.snacks.plate_appliance_toast(){return;}
                a.reset();("Два тоста на тарелке","Two toast portions plated")
            }
            (Tool::Blender,Stage::Ready,Action::Inspect)=>{

                g.dirty=(g.dirty+1).min(3);a.reset();g.appliances.fruit112=0;("Смузи выпит","Smoothie finished")
            }
            (Tool::Frother,Stage::Ready,Action::Inspect)=>{
                g.snacks.finish_frothed_milk();
                g.dirty=(g.dirty+1).min(3);a.reset();("Молоко выпито","Milk finished")
            }
            (Tool::Frother,Stage::Ready,Action::On) if g.coffee>=5. && !g.latte=>{
                g.snacks.finish_frothed_milk();
                g.latte=true;g.last_latte=Some(true);a.reset();("Латте готов","Latte is ready")
            }
            _=>return,
        };
        self.notice(if ru{words.0}else{words.1}.into());
    }

    pub(super) fn appliance_pose(&self)->([[f32;4];3],Mat4){
        let a=&self.kitchen.galley.appliances;
        let mut states=a.pose();
        if a.running(Tool::Blender)||a.ready(Tool::Blender){states[1][0]=-(a.fruit112 as f32)*0.1;}
        if let Some(v)=self.kitchen.session.and_then(|s|s.blend_vessel112())
            .or_else(||a.blender_pending120.map(|p|p.pose)){
            states[Tool::Blender.index()]=v;
        }
        let Some(m)=self.motion.as_ref().filter(|m|m.action==Action::Inspect && m.duration>1.2)
            else{return (states,Mat4::IDENTITY);};
        let Object::Appliance(tool)=m.object else{return (states,Mat4::IDENTITY);};
        if !a.ready(tool) || tool==Tool::Toaster{return (states,Mat4::IDENTITY);}
        let u=(m.time/m.duration).clamp(0.,1.);
        let lid=smooth((u/0.22).clamp(0.,1.))*(1.-smooth(((u-0.79)/0.21).clamp(0.,1.)));
        let lift=smooth(((u-0.12)/0.35).clamp(0.,1.))*(1.-smooth(((u-0.65)/0.27).clamp(0.,1.)));
        let drain=smooth(((u-0.46)/0.26).clamp(0.,1.));
        let tip=smooth(((u-0.33)/0.22).clamp(0.,1.))*(1.-smooth(((u-0.69)/0.22).clamp(0.,1.)));
        let transfer=self.mug_transfer_progress120();
        let drain=transfer.map_or(drain,|(_,_,_,f,_)|f);
        states[tool.index()]=[if tool==Tool::Blender{1.+a.fruit112 as f32*0.1}else{1.},Stage::Ready as u8 as f32,lid,drain];
        if tool==Tool::Blender && transfer.is_some(){return (states,self.mug_transfer_pose120().1);}
        let pivot=tool.pivot();
        let yaw=Quat::from_rotation_y(self.yaw);
        let tilt=yaw*Quat::from_rotation_z(-0.77*tip);
        let rot=Quat::IDENTITY.slerp(tilt,lift);
        let mouth=self.eye+self.rotation()*vec3(-0.028,-0.102,-0.152);
        let at=(pivot+tool.offset()).lerp(mouth-rot*tool.lip(),lift)+Vec3::Y*(0.077*(std::f32::consts::PI*lift).sin());
        // Matrix input remains canonical. Its world endpoint already contains
        // the appropriate tool offset, so the shader must not add it again.
        (states,Mat4::from_rotation_translation(rot,at)*Mat4::from_translation(-pivot))
    }

    pub(super) fn appliance_grip(&self,tool:Tool,pose:Mat4)->Vec3{
        let a=&self.kitchen.galley.appliances;
        if a.ready(tool) && tool!=Tool::Toaster && self.motion.as_ref().is_some_and(|m|m.action==Action::Inspect && m.duration>1.2) {
            pose.transform_point3(tool.pivot()+vec3(0.055,0.077,0.))
        }else if tool==Tool::Toaster{
            let s=a.slots[tool.index()];
            let depth=match s.stage{
                Stage::Running=>0.030*smooth((s.age/(0.12*tool.seconds())).clamp(0.,1.)),
                Stage::Ready=>0.030*(1.-smooth((s.age/(0.43*0.45)).clamp(0.,1.))),
                Stage::Idle=>0.,
            };
            tool.control()-Vec3::Y*depth
        }else{tool.control()}
    }
}

#[cfg(feature="room-dev")]
pub(super) fn preview(r:&mut Room,tool:Tool,state:&str){
    let a=&mut r.kitchen.galley.appliances;
    let slot=&mut a.slots[tool.index()];
    slot.reset();
    if matches!(state,"run"|"ready"|"sip"){
        slot.stage=if state=="run"{Stage::Running}else{Stage::Ready};
        slot.age=if state=="run"{1.2}else{0.45};
    }
    if state=="sip" && tool!=Tool::Toaster && r.motion.is_none() {
        // Match historical character-vessel close-up previews, while runtime
        // still checks the same physical control and normal hand constraints.
        r.eye=vec3(-2.65,1.58,tool.control().z);
        let ray=(tool.control()-r.eye).normalize();
        r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
        r.act(Object::Appliance(tool),super::actions::Step::plain(Action::Inspect),r.settings.gesture);
        if let Some(m)=&mut r.motion{m.time=m.duration*0.54;}
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify()->String{
    use super::actions::Step;
    use Action::*;
    let mut r=Room::default();
    fn focus(r:&mut Room,tool:Tool){
        r.eye=vec3(-2.64,1.58,tool.control().z);
        let dir=(tool.control()-r.eye).normalize();
        r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
        assert!(r.target()==Some(Object::Appliance(tool)),"wrong small-appliance target {tool:?}");
    }
    fn run(r:&mut Room,tool:Tool,action:Action){
        focus(r,tool);
        let o=Object::Appliance(tool);
        assert!(r.available(o).contains(&action),"small appliance {tool:?} action not available");
        r.act(o,Step::plain(action),r.settings.gesture);
        assert!(r.motion.is_some(),"small appliance action did not start");
        for _ in 0..85{r.tick(0.016);}
        assert!(r.motion.is_none(),"small appliance action did not finish");
    }
    let [toaster,blender,frother]=Tool::ALL;
    for tool in Tool::ALL{
        focus(&mut r,tool);
        assert!(r.available(Object::Appliance(tool))==vec![Inspect]);
    }
    run(&mut r,toaster,Inspect);
    assert!(r.kitchen.galley.appliances.running(toaster));
    assert!(r.available(Object::Appliance(toaster))==vec![Off]);
    assert!(r.kitchen.galley.appliances.cookbook_progress(blender).is_none());
    run(&mut r,blender,Inspect);
    assert!(r.kitchen.galley.appliances.running(toaster) && r.kitchen.galley.appliances.running(blender));
    run(&mut r,frother,Inspect);
    assert!(r.kitchen.galley.appliances.ready(toaster) && r.kitchen.galley.appliances.running(blender)
        && r.kitchen.galley.appliances.running(frother));
    assert!(r.kitchen.galley.appliances.cookbook_progress(blender).is_some());
    run(&mut r,blender,Off);
    assert!(!r.kitchen.galley.appliances.running(blender) && !r.kitchen.galley.appliances.ready(blender));
    assert!(r.kitchen.galley.appliances.ready(toaster) && r.kitchen.galley.appliances.running(frother));
    run(&mut r,blender,Inspect);
    for _ in 0..310{r.tick(0.016);}
    assert!(Tool::ALL.into_iter().all(|tool|r.kitchen.galley.appliances.ready(tool)));
    assert!(r.kitchen.galley.snacks.start());
    r.kitchen.galley.snacks.step(10.);
    focus(&mut r,toaster);
    assert!(!r.available(Object::Appliance(toaster)).contains(&Inspect),"occupied plate is not overwritten");
    assert!(r.kitchen.galley.snacks.eat());
    run(&mut r,toaster,Inspect);
    assert_eq!(r.kitchen.galley.snacks.visual() as u8,3|8);
    assert!(!r.kitchen.galley.appliances.ready(toaster));
    assert!(!r.kitchen.galley.snacks.eat());
    assert!(r.kitchen.galley.snacks.eat());
    focus(&mut r,blender);
    r.act(Object::Appliance(blender),Step::plain(Inspect),r.settings.gesture);
    for _ in 0..55{r.tick(0.016);}
    let (a,moved)=r.appliance_pose();
    assert!(a[blender.index()][0]==1. && a[blender.index()][3]>0. && moved!=Mat4::IDENTITY);
    assert_eq!(a[frother.index()],[0.,2.,0.,0.]);
    for _ in 0..100{r.tick(0.016);}
    assert!(!r.kitchen.galley.appliances.ready(blender) && r.kitchen.galley.dirty==1);
    focus(&mut r,frother);
    assert!(!r.available(Object::Appliance(frother)).contains(&On),"foam needs espresso");
    r.kitchen.galley.coffee=5.;
    r.kitchen.galley.latte=false;
    run(&mut r,frother,On);
    assert!(r.kitchen.galley.latte && r.kitchen.galley.coffee==5.);
    assert!(r.kitchen.galley.last_latte==Some(true));
    assert!(!r.kitchen.galley.appliances.ready(frother));
    run(&mut r,frother,Inspect);
    for _ in 0..300{r.tick(0.016);}
    focus(&mut r,frother);
    r.act(Object::Appliance(frother),Step::plain(Inspect),r.settings.gesture);
    for _ in 0..52{r.tick(0.016);}
    let (a,moved)=r.appliance_pose();
    assert!(a[frother.index()][0]==1. && moved!=Mat4::IDENTITY);
    assert_eq!(a[blender.index()],[0.;4]);
    for _ in 0..100{r.tick(0.016);}
    assert!(!r.kitchen.galley.appliances.ready(frother) && r.kitchen.galley.dirty==2);
    "Three actual ray targets and independent concurrent timers; stopping Blender preserves the other two; toast plate protection and two servings; blender-only progress and animated drain; foam-to-espresso and frother-only sip: PASS.\n".into()
}
