//! Native kitchen controls QA: no direct action dispatch, pre-cooked fixtures,
//! written motion fields, or “ready” flags. Camera positions are the only
//! spatial fixture. The simulated renderer clock runs in fixed 16ms steps.
use super::{cookflow91, dinner::Meal, galley, kitchen::{self, Phase}, vec3,
    Action::{self, *}, Mat4, Object::{self, *}, Room, Vec3};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, RawInput, Rect, Pos2, Vec2, vec2};

struct Inputs {
    ctx:egui::Context,
    rect:Rect,
    clock:f64,
}
impl Inputs {
    fn new()->Self{Self{ctx:egui::Context::default(),rect:Rect::from_min_size(Pos2::ZERO,vec2(960.,600.)),clock:0.}}
    fn frame(&mut self,r:&mut Room,events:Vec<Event>,modifiers:Modifiers,process:bool){
        self.clock+=0.016;
        let rect=self.rect;
        let raw=RawInput{screen_rect:Some(rect),time:Some(self.clock),predicted_dt:0.016,modifiers,events,..Default::default()};
        let _=self.ctx.run(raw,|ctx|{
            if !process{return;}
            if r.wheel.is_some(){
                egui::CentralPanel::default().show(ctx,|ui|r.hud(ui,rect,true,true,r.eye,Mat4::IDENTITY));
            }else if !r.prep_input(ctx,true){
                ctx.input(|i|r.compact_interaction_input(i,rect));
            }
        });
    }
    fn key(&mut self,r:&mut Room,key:Key,mods:Modifiers){
        for down in [true,false]{
            self.frame(r,vec![Event::Key{key,physical_key:Some(key),pressed:down,repeat:false,modifiers:mods}],mods,down);
        }
    }
    fn e(&mut self,r:&mut Room){self.key(r,Key::E,Modifiers::NONE);}
    fn esc(&mut self,r:&mut Room){self.key(r,Key::Escape,Modifiers::NONE);}
    fn wheel(&mut self,r:&mut Room,obj:Object,a:Action){
        assert!(r.target()==Some(obj),"123 oven/soup/fry target lost before input");
        let choices=r.actions(obj);
        let i=choices.iter().position(|c|c.action==a).expect("123 authored action exposed");
        self.key(r,Key::E,Modifiers::SHIFT);
        if r.wheel.is_none(){
            // The real input intentionally executes a sole ordinary choice
            // immediately. The caller must still check the resulting action.
            assert_eq!(choices.len(),1,"123 Shift+E skipped a multi-choice wheel");
            assert!(!matches!(a,Control|Scene(_)),"123 modal action bypassed its wheel");
            return;
        }
        assert!(r.wheel==Some(obj),"123 Shift+E opened the wrong wheel");
        let keys=[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9];
        self.key(r,keys[i],Modifiers::NONE);
        assert!(r.wheel.is_none(),"123 numeric selection settles radial");
    }
    fn raw_mouse(&mut self,r:&mut Room,pressed:Option<bool>,delta:Vec2){
        let mut events=Vec::new();
        if let Some(pressed)=pressed{
            events.push(Event::PointerButton{pos:egui::pos2(480.,300.),button:PointerButton::Primary,
                pressed,modifiers:Modifiers::NONE});
        }
        if delta!=Vec2::ZERO{events.push(Event::MouseMoved(delta));}
        self.frame(r,events,Modifiers::NONE,true);
    }
    fn drag(&mut self,r:&mut Room,deltas:impl IntoIterator<Item=Vec2>){
        self.raw_mouse(r,Some(true),Vec2::ZERO);
        for delta in deltas{self.raw_mouse(r,None,delta);}
        self.raw_mouse(r,Some(false),Vec2::ZERO);
    }
}
fn ticks(r:&mut Room,n:usize){for _ in 0..n{r.tick(0.016);}}
fn settle(r:&mut Room){ticks(r,128);assert!(r.motion.is_none(),"123 action failed to settle");}
fn ray(r:&mut Room,eye:Vec3,at:Vec3,obj:Object,check:&str){
    let d=(at-eye).normalize();r.eye=eye;r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    assert!(r.aim(true).0==Some(obj) && r.target()==Some(obj),"123 missed real action ray: {check}");
}
fn station(r:&mut Room,i:usize,eye:Vec3,check:&str){
    let at=r.kitchen.galley.point(i);ray(r,eye,at,Station(i),check);
}
fn table(r:&mut Room){station(r,galley::TABLE,vec3(-2.55,1.58,6.41),"dining table");}
fn sink(r:&mut Room){station(r,galley::SINK,vec3(-2.66,1.58,5.615),"sink");}
fn rinse(r:&mut Room,k:&mut Inputs){sink(r);k.e(r);assert!(r.kitchen.session.is_some());k.e(r);settle(r);}
fn circle()->impl Iterator<Item=Vec2>{
    let mut previous=vec2(42.,0.);
    (1..=72).map(move|j|{
        let a=j as f32*std::f32::consts::TAU/72.;
        let next=vec2(a.cos(),a.sin())*42.;let delta=next-previous;previous=next;delta
    })
}

fn breakfast(pancake:bool){
    let mut r=Room::default();r.kitchen.quick=false;
    let mut k=Inputs::new();
    let eye=vec3(-2.72,1.58,7.30);
    let pan=|r:&mut Room|ray(r,eye,kitchen::PAN,Pan,"pan");
    let start=if pancake{On}else{Inspect};
    pan(&mut r);k.wheel(&mut r,Pan,start);
    assert!(r.kitchen.session.is_some());
    k.drag(&mut r,[vec2(18.,4.)]);
    assert!(!r.kitchen.fry.cooking && r.motion.is_none());
    k.esc(&mut r);
    assert!(r.kitchen.session.is_none() && r.kitchen.hobs.pan==0);
    pan(&mut r);k.wheel(&mut r,Pan,start);
    if pancake { k.drag(&mut r,circle()); }
    else { k.drag(&mut r,[vec2(38.,0.);3]); }
    assert!(r.kitchen.session.is_none() && r.motion.is_some());
    assert!(!r.kitchen.fry.cooking,"before physical pan contact");
    settle(&mut r);
    assert!(r.kitchen.fry.cooking && r.kitchen.fry.pancake==pancake);
    assert_eq!(r.kitchen.hobs.pan,3);
    assert!(r.available(Pan).is_empty(),"never plate or flip early");
    ticks(&mut r,500);
    if pancake{
        assert_eq!(r.kitchen.fry.time,4.);
        pan(&mut r);k.e(&mut r);assert!(r.kitchen.session.is_some());
        k.drag(&mut r,[vec2(0.,-35.);2]);
        assert!(r.motion.is_some() && !r.kitchen.fry.flipped);
        settle(&mut r);assert!(r.kitchen.fry.flipped);
        ticks(&mut r,340);
    }
    pan(&mut r);k.e(&mut r);assert!(r.kitchen.session.is_some());
    k.drag(&mut r,[vec2(38.,0.);3]);settle(&mut r);
    assert!(r.kitchen.fry.plated && r.kitchen.hobs.pan==0);
    ray(&mut r,vec3(-2.72,1.58,6.20),kitchen::PLATE,Plate,"prepared breakfast plate");
    k.wheel(&mut r,Plate,TakeMeal);settle(&mut r);
    assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Breakfast));
    table(&mut r);k.wheel(&mut r,Station(galley::TABLE),PutMeal);settle(&mut r);
    assert_eq!(r.kitchen.galley.meal,2);
    table(&mut r);k.wheel(&mut r,Station(galley::TABLE),Inspect);settle(&mut r);
    assert!(!r.kitchen.fry.cooking && r.kitchen.galley.meal==0);
    assert_eq!(r.kitchen.galley.dirty,1);
    rinse(&mut r,&mut k);
    assert_eq!((r.kitchen.galley.dirty,r.kitchen.galley.drying),(0,1));
    eprintln!("COOK123_BREAKFAST_OK pancake={pancake}");
}

fn pizza(){
    let mut r=Room::default();r.kitchen.quick=false;
    let mut k=Inputs::new();
    let oven=Station(galley::OVEN);
    let mode=cookflow91::OVEN_MODE;
    let eye=vec3(-2.54,1.58,7.447);
    let handle=|r:&mut Room|station(r,galley::OVEN,eye,"oven door handle");
    let tray=|r:&mut Room|ray(r,vec3(-2.52,0.81,7.44),vec3(-3.336,0.351,7.447),oven,"exposed pizza tray");
    station(&mut r,mode,vec3(-2.46,1.58,7.238),"oven program knob");
    k.e(&mut r);settle(&mut r);
    assert_eq!(r.kitchen.galley.oven_program,cookflow91::Oven::Fan);
    handle(&mut r);k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.galley.open[galley::OVEN]);
    handle(&mut r);k.wheel(&mut r,oven,On);
    assert!(r.kitchen.session.is_some());
    let t=|r:&mut Room|station(r,1,vec3(-2.42,1.25,6.836),"ingredient drawer");
    t(&mut r);k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.galley.open[1] && r.kitchen.galley.slide[1]==1.);
    t(&mut r);k.e(&mut r);
    tray(&mut r);k.raw_mouse(&mut r,Some(true),Vec2::ZERO);
    k.raw_mouse(&mut r,Some(false),Vec2::ZERO);
    k.esc(&mut r);
    assert!(r.kitchen.session.is_none());
    assert_eq!((r.kitchen.galley.toppings,r.kitchen.galley.oven),(0,0.),"in-flight topping cancel is dry");

    handle(&mut r);k.wheel(&mut r,oven,On);
    t(&mut r);k.e(&mut r);tray(&mut r);
    k.raw_mouse(&mut r,Some(true),Vec2::ZERO);
    k.raw_mouse(&mut r,Some(false),Vec2::ZERO);
    for _ in 0..30{k.raw_mouse(&mut r,None,Vec2::ZERO);}
    assert_eq!(r.cooking108_galley_pose()[1][2],2.,"real topping landed on preview");
    assert_eq!(r.kitchen.galley.toppings,0);
    k.e(&mut r);settle(&mut r);
    assert_eq!(r.kitchen.galley.baked,2);
    assert!(r.kitchen.galley.oven>0. && !r.kitchen.galley.open[galley::OVEN]);
    assert!(r.available(Station(mode)).is_empty(),"program interlocked while heating");
    handle(&mut r);k.e(&mut r);settle(&mut r);
    let paused=r.kitchen.galley.oven;
    assert!(paused>0. && paused<12. && r.kitchen.galley.open[galley::OVEN]);
    ticks(&mut r,125);assert_eq!(r.kitchen.galley.oven,paused);
    handle(&mut r);k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.galley.oven>paused && !r.kitchen.galley.open[galley::OVEN]);
    ticks(&mut r,630);assert_eq!(r.kitchen.galley.oven,12.);
    handle(&mut r);k.e(&mut r);settle(&mut r);
    tray(&mut r);k.wheel(&mut r,oven,On);
    k.drag(&mut r,[vec2(38.,0.);3]);settle(&mut r);
    assert_eq!((r.kitchen.galley.meal,r.kitchen.galley.oven),(3,0.));
    table(&mut r);k.wheel(&mut r,Station(galley::TABLE),Inspect);settle(&mut r);
    assert_eq!((r.kitchen.galley.meal,r.kitchen.galley.dirty),(0,1));
    rinse(&mut r,&mut k);
    assert_eq!((r.kitchen.galley.dirty,r.kitchen.galley.drying),(0,1));
    eprintln!("COOK123_PIZZA_OK topping/Escape + actual tray, program, pause, slicing, table, wash");
}

fn soup_and_microwave(){
    let mut r=Room::default();r.kitchen.quick=false;
    let mut k=Inputs::new();
    let handle=r.kitchen.grip(1);
    ray(&mut r,kitchen::ROOM_FRIDGE_PROBE,handle,Fridge(1),"closed fridge");
    k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.doors[1]>0.999);
    ray(&mut r,kitchen::ROOM_FRIDGE_PROBE,kitchen::PRODUCE,FridgeFood,"fridge vegetables");
    k.e(&mut r);settle(&mut r);assert_eq!(r.kitchen.phase,Phase::Carried);
    rinse(&mut r,&mut k);assert!(r.kitchen.galley.clean);

    let board=|r:&mut Room|ray(r,vec3(-2.72,1.58,6.58),kitchen::BOARD,Prep,"cutting board");
    board(&mut r);k.e(&mut r);settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Board);
    for cut in 1..=kitchen::CUTS{
        board(&mut r);k.e(&mut r);settle(&mut r);assert_eq!(r.kitchen.cuts,cut);
    }
    board(&mut r);k.e(&mut r);settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Carried);

    let hob=|r:&mut Room|ray(r,vec3(-2.69,1.58,7.447),kitchen::CONTROL,Stove,"pot control");
    hob(&mut r);k.e(&mut r);
    assert!(r.kitchen.session.is_some());
    k.raw_mouse(&mut r,Some(true),Vec2::ZERO);
    k.raw_mouse(&mut r,Some(false),Vec2::ZERO);
    k.esc(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Carried,"abort seasoning before vegetables leave hand");
    assert!(r.kitchen.session.is_none() && !r.kitchen.powered);
    hob(&mut r);k.e(&mut r);
    k.raw_mouse(&mut r,Some(true),Vec2::ZERO);
    k.raw_mouse(&mut r,Some(false),Vec2::ZERO);
    k.e(&mut r);settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Loaded);
    assert_eq!(r.kitchen.galley.soup_mix,4);
    hob(&mut r);k.e(&mut r);assert!(r.kitchen.session.is_some());
    k.drag(&mut r,circle());settle(&mut r);
    assert!(r.kitchen.powered && r.kitchen.hobs.pan==0);
    let p=cookflow91::PAN_HOB;
    station(&mut r,p,vec3(-2.46,1.58,7.292),"independent pan heat knob");
    k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.powered && r.kitchen.hobs.pan==1);
    station(&mut r,p,vec3(-2.46,1.58,7.292),"independent pan off");
    k.wheel(&mut r,Station(p),Off);settle(&mut r);
    assert!(r.kitchen.powered && r.kitchen.hobs.pan==0);
    hob(&mut r);k.e(&mut r);settle(&mut r);
    assert!(!r.kitchen.powered);
    let progress=r.kitchen.recipe_soup_elapsed();ticks(&mut r,130);
    assert_eq!(r.kitchen.recipe_soup_elapsed(),progress);
    hob(&mut r);k.e(&mut r);
    k.e(&mut r);settle(&mut r);assert!(r.kitchen.powered);
    ticks(&mut r,1050);assert_eq!(r.kitchen.phase,Phase::Ready);
    assert!(!r.kitchen.powered);
    hob(&mut r);k.e(&mut r);settle(&mut r);assert_eq!(r.kitchen.phase,Phase::Served);

    let microwave=Microwave(0);
    let eye=vec3(-2.64,1.55,4.57);
    let door=|r:&mut Room|{
        let at=if r.kitchen.microwave.open(){vec3(-3.545,1.392,4.587)}else{r.kitchen.microwave.grip(0)};
        ray(r,eye,at,microwave,"microwave door/meal throat");
    };
    let button=|r:&mut Room,i:usize|{
        let at=r.kitchen.microwave.grip(i);
        ray(r,eye,at,Microwave(i),"microwave panel");
    };
    door(&mut r);
    assert!(r.available(Microwave(1)).is_empty(),"no heat without food");
    k.e(&mut r);settle(&mut r);assert!(r.kitchen.microwave.open());
    let soup=|r:&mut Room|ray(r,vec3(-2.68,1.58,7.90),kitchen::BOWL,Soup,"served soup bowl");
    soup(&mut r);k.wheel(&mut r,Soup,TakeMeal);settle(&mut r);
    assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Soup));
    door(&mut r);k.wheel(&mut r,microwave,PutMeal);settle(&mut r);
    assert!(r.kitchen.microwave.loaded() && !r.meal_hands_busy());
    assert!(r.available(Microwave(1)).is_empty(),"open-door switch");
    assert!(!r.available(Soup).contains(&TakeMeal),"there is only one bowl");
    door(&mut r);k.wheel(&mut r,microwave,Close);settle(&mut r);
    button(&mut r,2);k.e(&mut r);settle(&mut r);assert_eq!(r.kitchen.microwave.display(),20.);
    button(&mut r,4);k.e(&mut r);settle(&mut r);assert_eq!(r.kitchen.microwave.display(),10.);
    button(&mut r,1);k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.microwave.powered() && r.kitchen.microwave.display()<10.);
    assert!(!r.available(Microwave(2)).contains(&Move),"active timer cannot change preset");
    door(&mut r);k.e(&mut r);settle(&mut r);
    let paused=r.kitchen.microwave.display();
    let angle=r.kitchen.microwave.dish_rotation();
    ticks(&mut r,120);
    assert!(r.kitchen.microwave.open() && !r.kitchen.microwave.powered());
    assert_eq!(r.kitchen.microwave.display(),paused);
    assert_eq!(r.kitchen.microwave.dish_rotation(),angle);
    door(&mut r);k.wheel(&mut r,microwave,Close);settle(&mut r);
    button(&mut r,1);k.e(&mut r);settle(&mut r);
    assert!(r.kitchen.microwave.display()<paused);
    button(&mut r,3);k.e(&mut r);settle(&mut r);
    assert!(!r.kitchen.microwave.powered());
    assert_eq!(r.kitchen.microwave.display(),10.);
    button(&mut r,1);k.e(&mut r);settle(&mut r);
    ticks(&mut r,700);
    assert!(!r.kitchen.microwave.powered() && r.kitchen.microwave.display()==0.);
    assert!(r.kitchen.microwave.warm()>=0.70);
    door(&mut r);k.e(&mut r);settle(&mut r);
    door(&mut r);k.wheel(&mut r,microwave,TakeMeal);settle(&mut r);
    assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Soup));
    assert!(!r.kitchen.microwave.loaded());

    table(&mut r);k.wheel(&mut r,Station(galley::TABLE),PutMeal);settle(&mut r);
    assert_eq!(r.kitchen.galley.meal,1);
    table(&mut r);k.wheel(&mut r,Station(galley::TABLE),Inspect);settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Empty);
    assert_eq!((r.kitchen.galley.meal,r.kitchen.galley.dirty),(0,1));
    rinse(&mut r,&mut k);
    assert_eq!((r.kitchen.galley.dirty,r.kitchen.galley.drying),(0,1));
    eprintln!("COOK123_SOUP_MICROWAVE_OK fridge/rinse/cuts/season cancel/stir/pause, same bowl, interlocks, presets, warm, table, wash");
}

pub(super) fn verify(){
    let only=std::env::var("OPENANI_QA_COOK123").unwrap_or_default();
    let all=only=="1" || only=="all";
    if all || only=="egg"{breakfast(false);}
    if all || only=="pancake"{breakfast(true);}
    if all || only=="pizza"{pizza();}
    if all || only=="soup"{soup_and_microwave();}
    assert!(all || ["egg","pancake","pizza","soup"].contains(&only.as_str()),"unknown cook123 suite");
    eprintln!("COOK123_SUITE_OK suite={only}");
}

