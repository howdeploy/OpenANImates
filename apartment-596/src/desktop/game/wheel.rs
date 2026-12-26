//! Native egui action wheel. Matte keyboard navigation and easing, immediate sector focus.
use super::{Action,Object,Room,Mat4,Vec3,actions::Choice,russian};
use super::super::{icons::Icon, theme};
use eframe::egui::{self, Align2, Color32 as Color, FontId, Key, Pos2, Rect, Stroke, Vec2, vec2};
use std::f32::consts::{PI, TAU};

#[path="wheel167_kitchen.rs"] mod wheel167_kitchen;
#[path="wheel167_home.rs"] mod wheel167_home;
#[path="wheel175_labels.rs"] mod labels175;
#[cfg(feature="room-dev")]
#[path="verify167.rs"] mod verify167;

fn resolved_glyph167(choice:Choice,room:&Room)->(Icon,u8){
    let target=choice.target167();
    choice.icon(room).map(|i|(i,0))
        .or_else(||wheel167_kitchen::kitchen167(room,target,choice.action))
        .or_else(||wheel167_home::home167(room,target,choice.action))
        .unwrap_or_else(||choice.action.glyph(target,room))
}
fn sector_text167(choice:Choice,room:&Room)->String{
    use Action::*;
    let target=choice.target167();
    if target==Object::Shower {if let Some(s)=room.mixer_change_label254(choice.action){return s;}}
    let label=match (target,choice.action){
        (Object::BathService229,Open)=>words108("Открыть лючок","Open service panel"),
        (Object::BathService229,Close)=>words108("Закрыть лючок","Close service panel"),
        (Object::Book(0),PlaceGame)=>words108("Взять книгу","Pick up book"),
        (Object::Book(0),StoreGame)=>words108("Вернуть книгу","Return book"),
        (Object::BathBridge203,StoreGame)=>words108("Положить книгу","Set down book"),
        (Object::BathLiner204,Open)=>words108("Снять мешок для белья","Remove laundry liner"),
        (Object::BathLiner204,Close)=>words108("Вернуть мешок в корзину","Line the hamper"),
        (Object::Bath,Open) if room.bridge_unblock258()=>words108("Открыть шторку","Open curtain"),
        (Object::Bath,Open)=>words108("Поставить полку","Place bath bridge"),
        (Object::BathBridge203,Close)=>words108("Убрать полку","Stow bath bridge"),
        (Object::Door(1),On)=>words108("Запереть изнутри","Lock from inside"),
        (Object::Door(1),Off)=>words108("Отпереть","Unlock"),
        (Object::Station(super::galley::MACHINE),On) if room.kitchen.galley.coffee==0.=>words108("Латте","Latte"),
        (Object::Station(super::galley::MACHINE),Inspect) if room.kitchen.galley.coffee==0.=>words108("Эспрессо","Espresso"),
        (_,LatteArt(1))=>words108("Сердце","Heart"),
        (_,LatteArt(2))=>words108("Розетта","Rosetta"),
        (_,LatteArt(3))=>words108("Тюльпан","Tulip"),
        (Object::Monitor(_),Control)=>words108("Управлять","Control"),
        (Object::Monitor(_),OpenAniOs)=>"OpenANI OS",
        (Object::Monitor(_),Mirror)=>words108("Трансляция","Screen share"),
        (Object::Monitor(_),Stop)=>words108("Стоп трансляции","Stop sharing"),
        (Object::Monitor(_),Off)=>words108("Выключить экран","Screen off"),
        (_,SetPhone) if target==Object::BedCabinet=>words108("На зарядку","Charge"),
        (_,SetPhone)=>words108("Положить","Set down"),
        (_,TakePhone)=>words108("Взять телефон","Pick up phone"),
        (_,TakeMeal)=>words108("Взять блюдо","Pick up dish"),
        (_,PutMeal)=>words108("Поставить блюдо","Set down dish"),
        _=>choice.label(room),
    };
    label.to_owned()
}
// Short only when the full contextual label cannot fit the slice.
fn sector_short175(choice:Choice)->&'static str{
    use Action::*;
    match (choice.target167(),choice.action){
        (Object::Shower,BathOutlet254(0))=>words108("Душ","Overhead"),
        (Object::Shower,BathOutlet254(1))=>words108("Лейка","Handset"),
        (Object::Shower,BathOutlet254(2))=>words108("Излив","Spout"),
        (Object::Shower,BathFlow203)=>words108("Напор","Pressure"),
        (Object::Shower,BathHeat203)=>words108("Температура","Temperature"),
        (Object::Shower,BathTemp258(true))=>"+1 °C",
        (Object::Shower,BathTemp258(false))=>"−1 °C",
        (Object::BathService229,Open)=>words108("Открыть","Open"),
        (Object::BathService229,Close)=>words108("Закрыть","Close"),
        (Object::Book(0),PlaceGame)=>words108("Взять","Pick up"),
        (Object::Book(0),StoreGame)=>words108("Вернуть","Return"),
        (Object::BathBridge203,StoreGame)=>words108("Положить","Set down"),
        (Object::Bath,Open)=>words108("Полка","Place bridge"),
        (Object::BathBridge203,Close)=>words108("Убрать","Stow"),
        (Object::Door(1),On)=>words108("Запереть","Lock"),
        (Object::Door(1),Off)=>words108("Отпереть","Unlock"),
        (Object::VanityDrawer192(_),Open)=>words108("Выдвинуть","Pull out"),
        (Object::VanityDrawer192(_),Close)=>words108("Задвинуть","Push in"),
        (Object::BathCurtain192,Open)|(Object::VanityTap192,On)=>words108("Открыть","Open"),
        (Object::BathCurtain192,Close)|(Object::VanityTap192,Off)=>words108("Закрыть","Close"),
        (_,BathTask192(_))=>words108("Зеркало","Mirror"),
        (_,BathNight192(_))=>words108("Ночник","Night light"),
        (Object::Toilet,On|Off)=>words108("Смыть","Flush"),
        (Object::Toilet,Open|Close)=>words108("Крышка","Lid"),
        (Object::Toilet,Pull|Push)=>words108("Сиденье","Seat"),
        (Object::Station(super::galley::OVEN),On)=>words108("Печь пиццу","Bake"),
        (Object::Monitor(_),Stop)=>words108("Отключить","Disconnect"),
        (Object::Monitor(_),Off)=>words108("Экран выкл.","Screen off"),
        (Object::Monitor(_),Mirror)=>words108("Трансляция","Share screen"),
        (Object::WardrobeShoe|Object::WardrobeValet|Object::Drawer(_)|Object::FreezerTray(_),Open)=>words108("Выдвинуть","Pull out"),
        (Object::WardrobeShoe|Object::WardrobeValet|Object::Drawer(_)|Object::FreezerTray(_),Close)=>words108("Задвинуть","Push in"),
        (_,TakePhone|TakeMeal)=>words108("Взять","Pick up"),
        (_,PutMeal|SetPhone)=>words108("Положить","Set down"),
        _=>"",
    }
}
fn direct_single167(obj:Object,c:Choice)->bool{
    !requires_wheel108(c.action) &&
        !(matches!(obj,Object::Monitor(_)) && c.action==Action::Stop)
}

const WHITE: Color = Color::from_rgb(248,248,245);
const DIM: Color = Color::from_rgb(186,190,196);

// E-wheel fallbacks (the item already in hand or the seat under the player)
// are not things currently under the reticle.
fn gaze_target(target:Option<Object>,aim:Option<Object>,seat:Option<Object>,held:Option<Object>)->Option<Object>{
    target.filter(|obj| Some(*obj)!=held && (Some(*obj)!=seat || Some(*obj)==aim))
}
fn reticle_active(target:Option<Object>,has_action:bool,blocked:bool)->bool{
    target.is_some() && has_action && !blocked
}

#[cfg(feature="room-dev")]
pub(super) fn reticle_qa107(){
    let lamp=Some(Object::Lamp);
    let bottle=Some(Object::Beverage(5));
    let seat=Some(Object::Sofa);
    let place=Some(Object::FreePlacement);
    assert!(!reticle_active(None,true,false));
    assert!(!reticle_active(lamp,false,false));
    assert!(!reticle_active(lamp,true,true));
    assert!(reticle_active(lamp,true,false));
    assert!(gaze_target(bottle,None,None,bottle).is_none());
    assert!(gaze_target(seat,None,seat,None).is_none());
    assert!(gaze_target(place,Some(Object::Kitchen),None,bottle)==place);
    assert!(gaze_target(lamp,lamp,seat,bottle)==lamp);
    eprintln!("CROSSHAIR107_OK idle=1 action=1 blocked=1 held_fallback=1 seated_fallback=1 placement=1");
}


#[cfg(feature="room-dev")]
pub(super) fn desk_lamp_qa117(){
    use egui::{Event,Modifiers,PointerButton,RawInput};
    let mut room=Room::default();
    let ctx=egui::Context::default();
    let screen=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let shade=room.task_lamp.shade().transform_point3(Vec3::Y*0.033);
    room.eye=super::vec3(-0.36,1.42,-1.65);
    let d=(shade-room.eye).normalize();
    room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
    room.lamp=false;
    let bedside=room.bedside_on115;
    assert!(room.aim(true).0==Some(Object::Lamp) && room.desk_lamp_drag_available117(room.target()),
        "exact rendered desk shade remains LMB-selectable");
    let before=(room.task_lamp.arm(),room.task_lamp.shade());
    let bw=Pos2::new(550.,355.);
    let pointer=|pressed|Event::PointerButton{pos:bw,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
    let press=RawInput{screen_rect:Some(screen),events:vec![Event::PointerMoved(bw),pointer(true)],..Default::default()};
    let _=ctx.run(press,|ctx|ctx.input(|i|{
        room.desk_lamp_release117(true,i.pointer.primary_down());
        let delta=room.drag109_input(i,vec2(0.,0.));
        assert!(!room.drag109_held(),"door/drawer gesture may not capture the lamp");
        assert!(room.desk_lamp_input117(i,delta));
    }));
    assert!(room.task_lamp.dragging && !room.lamp);
    assert_eq!(room.task_lamp.cue163,Vec2::ZERO,"idle lamp click has no movement arrow");
    let _=ctx.run(RawInput{screen_rect:Some(screen),events:vec![Event::MouseMoved(vec2(52.,-31.))],..Default::default()},|ctx|
        ctx.input(|i|assert!(room.desk_lamp_input117(i,i.pointer.motion().unwrap_or_default()))));
    assert_ne!(room.task_lamp.arm(),before.0,"mouse horizontal movement rotates arm");
    let moved=(room.task_lamp.arm(),room.task_lamp.shade());
    assert_ne!(moved.1,before.1,"mouse vertical movement tilts shade");
    assert!(room.task_lamp.cue163.x>0. && room.task_lamp.cue163.y<0.,"active arrow uses real, signed lamp movement");
    let cam=(room.yaw,room.pitch);
    let _=ctx.run(RawInput{screen_rect:Some(screen),modifiers:Modifiers::SHIFT,
        events:vec![Event::MouseMoved(vec2(17.,9.))],..Default::default()},|ctx|ctx.input(|i|{
            room.gesture_camera(i,0.016);
            assert!(room.desk_lamp_input117(i,i.pointer.motion().unwrap_or_default()));
        }));
    assert!((room.yaw,room.pitch)!=cam,"Shift preserves camera overview");
    assert_eq!((room.task_lamp.arm(),room.task_lamp.shade()),moved,"Shift cannot move physical lamp");
    assert_eq!(room.task_lamp.cue163,Vec2::ZERO,"Shift lookout has no movement arrow");
    let _=ctx.run(RawInput{screen_rect:Some(screen),events:vec![pointer(false)],..Default::default()},|ctx|
        ctx.input(|i|room.desk_lamp_release117(true,i.pointer.primary_down())));
    assert!(!room.task_lamp.dragging && room.task_lamp.arm()==moved.0);
    assert_eq!(room.task_lamp.cue163,Vec2::ZERO,"release clears lamp arrow");
    let d=(room.task_lamp.shade().transform_point3(Vec3::Y*0.033)-room.eye).normalize();
    room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
    assert!(room.target()==Some(Object::Lamp),"moved shade remains selectable");
    let lamp=room.actions(Object::Lamp);
    assert!(lamp.len()==1 && lamp[0].action==Action::On);
    let _=ctx.run(RawInput{screen_rect:Some(screen),events:vec![Event::Key {
        key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE
    }],..Default::default()},|ctx|ctx.input(|i|room.compact_interaction_input(i,screen)));
    for _ in 0..100 {room.tick(0.016);}
    assert!(room.lamp&&room.bedside_on115==bedside,"E powers desk lamp independently of bedside lamp");
    assert!(room.task_lamp.arm()==moved.0 && room.task_lamp.shade()==moved.1);
    room.displays.set_power(true);
    let monitor=Object::Monitor(0);
    let choices=room.actions(monitor);
    assert!(choices.iter().any(|c|c.action==Action::Mirror) && choices.iter().any(|c|c.action==Action::OpenAniOs));
    assert!(room.wheel_needed111(monitor,Some(monitor),0.7,&choices),"monitor actions still use wheel");
    eprintln!("DESK_LAMP117_OK actual shade ray, LMB arm+tilt, Shift overview, release/power, bedside independence, monitor wheel");
}

#[cfg(feature="room-dev")]
fn status_qa116(){
    let blocked=Room::blocked_fridge_notice116();
    let r=Rect::from_min_size(Pos2::ZERO,vec2(280.,240.));
    let goal=Rect::from_min_max(Pos2::new(8.,8.),Pos2::new(176.,58.));
    let action=Rect::from_min_max(Pos2::new(80.,76.),Pos2::new(210.,109.));
    // A realistic small notice and another control remain disjoint.
    let b=status_bounds116(r,vec2(116.,28.),44.,Some(goal),Some(action))
        .expect("find a free status lane in a narrow viewport");
    assert!(r.shrink(8.).contains_rect(b)&&!b.intersects(goal)&&!b.intersects(action));
    for tag in ["fridge","door"]{
        let mut room=Room::default();
        room.show_interaction_hints=false;
        room.seed_status_notice116(tag);
        let text=room.displays.status_notice116().expect("real blocked action emitted status");
        assert!(!text.is_empty());
        let ctx=egui::Context::default();
        for mint_or_other in [0,1,2]{
            let _=ctx.run(egui::RawInput{screen_rect:Some(r),..Default::default()},|ctx|{
                egui::CentralPanel::default().show(ctx,|ui|{
                    set_style112(ctx,135,50,mint_or_other);
                    assert!(status_notice116(ui.painter(),r,text,36.).is_some());
                });
            });
        }
    }
    assert!(blocked.z.is_finite());
    eprintln!("NOTICE116_OK real blocked fridge + doorway; independent toggle, three styles, narrow non-overlap");
}

#[cfg(feature="room-dev")]
fn objective_qa115(){
    let ctx=egui::Context::default();
    let rect=Rect::from_min_size(Pos2::ZERO,vec2(480.,360.));
    let half=vec2(53.,20.);
    let avoid=Rect::from_min_max(Pos2::ZERO,Pos2::new(164.,84.));
    for anchor in [Pos2::new(8.,20.),Pos2::new(470.,20.),Pos2::new(8.,346.),Pos2::new(470.,346.),rect.center()]{
        let (side,pos)=place_world115(rect,anchor,half,21.,Some(avoid),None,None).expect("free tooltip side");
        let painted=Rect::from_center_size(pos,half*2.);
        assert!(rect.shrink(6.).contains_rect(painted)&&!painted.expand(10.).contains(anchor)&&!painted.intersects(avoid));
        let bump=anchor+vec2(0.3,0.4);
        let (stable,steady)=place_world115(rect,bump,half,21.,Some(avoid),None,Some((side,anchor,pos))).unwrap();
        assert_eq!((stable,steady),(side,pos),"subpixel aim must not flip or wobble");
    }
    let room=Room::default();
    let rect_game=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let v=super::vec3;
    let eye=v(0.,1.58,3.68);
    let kitchen_eye=v(-2.23,1.58,3.87);
    let switch=super::home::SWITCHES[1].0;
    for (eye,view,point,object) in [
        (eye,v(0.,1.106,3.),room.home.handle(0,eye),Object::Door(0)),
        (v(-0.84,1.58,3.538),switch,switch,Object::Light(1)),
        (kitchen_eye,v(-2.978,1.44,4.172),room.kitchen.grip(1),Object::Fridge(1)),
    ]{
        let matrix=Mat4::perspective_rh_gl(65.89_f32.to_radians(),rect_game.width()/rect_game.height(),0.035,96.)
            *Mat4::look_at_rh(eye,view,Vec3::Y);
        let anchor=world_point108(rect_game,matrix,point).expect("physical QA anchor");
        let grip=physical_affordance115(rect_game,matrix,point,object).expect("projected physical control");
        let (side,pos)=place_world115(rect_game,anchor,vec2(69.,18.),26.,None,Some(grip),None)
            .expect("side room beside real control");
        assert!(matches!(side,PromptSide115::Left|PromptSide115::Right));
        assert!(!Rect::from_center_size(pos,vec2(138.,36.)).expand(6.).intersects(grip));
    }
    let _=ctx.run(egui::RawInput{screen_rect:Some(rect),..Default::default()},|ctx|{
        egui::CentralPanel::default().show(ctx,|ui|{
            let p=ui.painter();
            begin_objective115(p,rect,true);
            ambient_objective115(p,rect,"Look around");
            recipe_objective115(p,rect,"Recipe",Some("Step 1"),Some(0.33),false);
            assert!(recipe_goal_visible115(p));
            objective_hint108(p,rect,"Active step");
            recipe_objective115(p,rect,"Do not override",None,None,false);
            assert!(!recipe_goal_visible115(p));
            let winner=ctx.data(|d|d.get_temp::<ObjectiveFrame115>(objective_key115(p))).unwrap();
            assert_eq!(winner.best.unwrap().text,"Active step");
            end_objective115(p,rect,true);
            assert!(ctx.data(|d|d.get_temp::<ObjectiveFrame115>(objective_key115(p))).is_none());
            begin_objective115(p,rect,false);
            recipe_objective115(p,rect,"Recipe resumes",None,None,false);
            assert!(recipe_goal_visible115(p));
            let winner=ctx.data(|d|d.get_temp::<ObjectiveFrame115>(objective_key115(p))).unwrap();
            assert_eq!(winner.best.unwrap().text,"Recipe resumes");
            end_objective115(p,rect,false);
            assert!(ctx.data(|d|d.get_temp::<(u64,Rect)>(egui::Id::new("last-goal113"))).is_none());
        });
    });
    eprintln!("OBJECTIVE115_OK active > pin > ambient; pin resumes, overlay clears, physical handle clearance and stable edges");
}

#[path="guide119.rs"]
mod guide119;

#[path="held119.rs"]
mod held119;

#[cfg(feature="room-dev")]
pub(super) fn compact_qa108(){
    held119::verify119();
    strip_qa121();
    guide119::verify119();
    objective_qa115();
    status_qa116();
    status_duplicates_qa125();
    desk_lamp_qa117();
    use egui::{Event,Modifiers,MouseWheelUnit,RawInput};
    use super::{vec3,Vec3};
    fn aim(r:&mut Room,eye:Vec3,goal:Vec3){
        r.eye=eye;
        let ray=(goal-eye).normalize();
        r.pitch=ray.y.asin();
        r.yaw=(-ray.x).atan2(-ray.z);
    }
    fn input(r:&mut Room,key:bool,scroll:f32,mods:Modifiers){
        let ctx=egui::Context::default();
        let mut events=Vec::new();
        if key{events.push(Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:mods});}
        if scroll!=0.{events.push(Event::MouseWheel{unit:MouseWheelUnit::Line,delta:vec2(0.,scroll),modifiers:mods});}
        let rect=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
        let _=ctx.run(RawInput{screen_rect:Some(rect),events,modifiers:mods,..Default::default()},
            |ctx|ctx.input(|i|r.compact_interaction_input(i,rect)));
    }
    fn action(r:&Room,obj:Object,a:Action)->bool{
        r.motion.as_ref().is_some_and(|m|m.object==obj && m.action==a)
    }
    let mut door=Room::default();
    door.home.open[0]=false;
    let (_,centre,_)=super::home::door(0,0.);
    aim(&mut door,vec3(0.,1.58,3.68),centre);
    assert!(door.target()==Some(Object::Door(0)),"compact QA door ray");
    input(&mut door,true,0.,Modifiers::NONE);
    assert!(action(&door,Object::Door(0),Action::Open) && door.wheel.is_none(),"direct door action");
    for _ in 0..100{door.tick(0.016);}
    assert!(door.home.open[0],"door actually opens");

    // A real tea-bowl ray uses the transfer candidate instead of routing E
    // to the carried mug wheel. A filled mug is not exposed as transfer.
    let mut tea=Room::default();
    tea.drink.held=true;tea.drink.level=0.;tea.kitchen.cups[0]=true;
    let bowl=super::kitchen::tea_point(4);
    aim(&mut tea,bowl+vec3(0.62,0.58,-0.025),bowl);
    assert!(tea.target()==Some(Object::Tea(4)) && tea.available(Object::Tea(4))==vec![Action::Inspect]);
    input(&mut tea,true,0.,Modifiers::NONE);
    assert!(action(&tea,Object::Tea(4),Action::Inspect) && tea.wheel.is_none());
    for _ in 0..160{tea.tick(0.016);}
    assert!(tea.drink.held && tea.drink.level>0. && !tea.kitchen.cups[0],"tea transfers at post-contact");
    tea.kitchen.cups[0]=true;
    assert!(tea.target()!=Some(Object::Tea(4)),"filled mug is not a tea transfer");
    eprintln!("TEA_MUG_RAY115_OK empty mug E transfer, full mug excluded");

    let mut lighting=Room::default();
    let (switch,normal)=super::home::SWITCHES[1];
    let mut eye=switch+normal*0.45;eye.y=1.58;
    aim(&mut lighting,eye,switch);
    lighting.home.lights[1]=false;
    lighting.show_crosshair=false;
    lighting.show_interaction_hints=false;
    assert!(lighting.target()==Some(Object::Light(1)),"compact QA light ray");
    input(&mut lighting,true,0.,Modifiers::NONE);
    assert!(action(&lighting,Object::Light(1),Action::On) && lighting.wheel.is_none(),"direct switch independent of visibility");
    for _ in 0..100{lighting.tick(0.016);}
    assert!(lighting.home.lights[1],"switch actually toggles");

    let chair_eye=vec3(0.72,1.58,-1.51);
    let chair_target=super::CHAIR+Vec3::Y*0.22;
    let mut chair=Room::default();
    chair.pulled=false;
    aim(&mut chair,chair_eye,chair_target);
    assert!(chair.target()==Some(Object::Chair),"compact QA chair ray");
    input(&mut chair,true,0.,Modifiers::NONE);
    assert!(chair.wheel==Some(Object::Chair) && chair.motion.is_none(),"plain E restores chair radial");
    let mut chair=Room::default();
    chair.pulled=false;
    aim(&mut chair,chair_eye,chair_target);
    input(&mut chair,false,-1.,Modifiers::NONE);
    assert!(chair.motion.is_none() && chair.wheel.is_none(),"ordinary wheel does not change the one world action");
    input(&mut chair,true,0.,Modifiers::NONE);
    assert!(chair.wheel==Some(Object::Chair) && chair.motion.is_none(),"scroll does not prevent ordinary radial");
    let mut alt=Room::default();
    alt.pulled=false;
    aim(&mut alt,chair_eye,chair_target);
    input(&mut alt,true,0.,Modifiers::ALT);
    assert!(alt.wheel==Some(Object::Chair) && alt.motion.is_none(),"Alt+E preserves the radial selector");
    let choices=alt.actions(Object::Chair);
    let pull=choices.iter().position(|c|c.action==Action::Pull).expect("secondary pull remains in radial");
    let ctx=egui::Context::default();
    let event=Event::MouseWheel{unit:MouseWheelUnit::Line,delta:vec2(0.,-(pull as f32+1.)),modifiers:Modifiers::NONE};
    let _=ctx.run(RawInput{time:Some(alt.selection.opened+0.1),events:vec![event],..Default::default()},
        |ctx|ctx.input(|i|assert!(alt.selection.input(i,&choices,120.,false).is_none())));
    assert!(alt.selection.index==Some(pull),"radial wheel still selects the secondary action");

    let mut blocked=Room::default();
    blocked.displays.set_power(false);
    aim(&mut blocked,vec3(-0.42,1.58,-2.25),vec3(-0.42,1.24,-2.63));
    assert!(blocked.target()==Some(Object::Monitor(0)) && blocked.actions(Object::Monitor(0)).is_empty(),
        "compact QA powered-off monitor hit with no action");
    input(&mut blocked,true,0.,Modifiers::NONE);
    assert!(blocked.motion.is_none() && blocked.wheel.is_none(),"unavailable target cannot dispatch");
    let mut held=Room::default();
    held.kitchen.beverages.held=Some(5);
    aim(&mut held,vec3(-1.65,1.58,5.0),vec3(-1.65,3.0,5.2));
    let (ray,_)=held.aim(true);
    assert!(gaze_target(held.target(),ray,None,Some(Object::Beverage(5))).is_none(),"held fallback is not a gaze target");
    input(&mut held,false,-1.,Modifiers::NONE);
    assert!(held.kitchen.beverages.held==Some(5) && held.motion.is_none() && held.wheel.is_none(),"scroll alone cannot mutate held stock");
    let mut mug=Room::default();
    mug.drink.held=true;
    aim(&mut mug,vec3(0.4,1.58,-1.0),vec3(0.4,3.1,-1.0));
    assert!(mug.target()==Some(Object::Mug),"standing mug fallback");
    input(&mut mug,true,0.,Modifiers::NONE);
    assert!(mug.wheel==Some(Object::Mug),"ordinary E opens mug actions");
    let mut seated=Room::default();
    seated.seat=Some(Object::Chair);
    seated.drink.held=true;
    aim(&mut seated,vec3(0.4,1.58,-1.0),vec3(0.4,3.1,-1.0));
    assert!(seated.target()==Some(Object::Chair),"seated held fallback");
    input(&mut seated,true,0.,Modifiers::NONE);
    assert!(seated.wheel==Some(Object::Chair),"ordinary E opens seat and mug actions");
    // Check the original PC desk sockets via the true ray + E dispatch, not
    // merely the visibility of the landing shader.
    let mut placed_mug=Room::default();
    placed_mug.drink.held=true;
    let views=[vec3(0.95,1.58,-1.35),vec3(1.15,1.58,-1.5),vec3(0.68,1.58,-1.42),vec3(-0.9,1.58,-1.55)];
    let at=super::placement::Surface::Desk.cup(placed_mug.mug)+Vec3::Y*0.028;
    // Standing in front of the chair is intentionally blocked; choose a
    // real unobstructed view from either side, not a ray through furniture.
    let cup_visible=views.into_iter().any(|eye|{aim(&mut placed_mug,eye,at);
        let (hit,dist)=placed_mug.aim(true);
        placed_mug.aimed_marker(hit,dist)==Some((Object::Desk,Action::SetCup)) &&
        placed_mug.placements(Object::Desk).any(|a|a==Action::SetCup)});
    assert!(cup_visible,"original cup socket accessible from real unobstructed view");
    input(&mut placed_mug,true,0.,Modifiers::NONE);
    assert!(action(&placed_mug,Object::Desk,Action::SetCup),"ordinary E sets mug at original desk socket");
    for _ in 0..150 {placed_mug.tick(0.016);}
    assert!(!placed_mug.drink.held && placed_mug.drink.place==super::placement::Surface::Desk,"mug contact settles exactly at desk");
    let mut placed_remote=Room::default();
    placed_remote.remote.held=true;
    let at=super::placement::Surface::Desk.remote()+Vec3::Y*0.0745;
    let remote_visible=views.into_iter().any(|eye|{aim(&mut placed_remote,eye,at);
        let (hit,dist)=placed_remote.aim(true);
        placed_remote.aimed_marker(hit,dist)==Some((Object::Desk,Action::SetRemote)) &&
        placed_remote.placements(Object::Desk).any(|a|a==Action::SetRemote)});
    assert!(remote_visible,"original remote socket accessible from real unobstructed view");
    input(&mut placed_remote,true,0.,Modifiers::NONE);
    assert!(action(&placed_remote,Object::Desk,Action::SetRemote),"ordinary E sets remote at original desk socket");
    for _ in 0..150 {placed_remote.tick(0.016);}
    assert!(!placed_remote.remote.held && placed_remote.remote.place==super::placement::Surface::Desk,"remote contact settles exactly at desk");
    eprintln!("WHEEL111_OK ordinary chair, standing mug, seated mug, wheel scroll");
    eprintln!("LEGACY111_SOCKET_CONTACT_OK desk mug and remote from real E ray");
    assert!(requires_wheel108(Action::Control),"desktop transfer never uses a compact direct action");
    let rect=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let m=Mat4::perspective_rh_gl(1.,rect.aspect_ratio(),0.05,25.);
    assert_eq!(world_point108(rect,m,vec3(0.,0.,-1.)),Some(rect.center()));
    assert!(world_point108(rect,m,vec3(0.,0.,1.)).is_none());
    assert!(world_point108(rect,m,vec3(4.,0.,-1.)).is_none());
    assert!(world_point108(rect,m,vec3(0.,0.,-30.)).is_none());
    let center=rect.center();
    let right=drag_arrow_points110(rect,center,vec2(1.,0.)).expect("in-frame arrow");
    let left=drag_arrow_points110(rect,center,vec2(-1.,0.)).expect("reversed in-frame arrow");
    assert!(right[1].x>right[0].x && left[1].x<left[0].x);
    assert!((right[1].y-left[1].y).abs()<0.01,"direction flips without jumping sides");
    assert!(drag_arrow_points110(rect,center,vec2(f32::NAN,0.)).is_none());
    assert!(drag_arrow_points110(rect,rect.left_top(),vec2(1.,0.)).is_none());
    let mut occlusion=Room::default();
    let eye=vec3(0.,1.58,3.68);
    aim(&mut occlusion,eye,vec3(0.,1.1,3.));
    assert!(occlusion.world_prompt_visible108(occlusion.home.handle(0,eye),Object::Door(0)),"own door handle visible");
    assert!(!occlusion.world_prompt_visible108(vec3(0.,1.11,2.71),Object::Light(0)),"closer opaque door hides pin");
    eprintln!("INTERACTION108_OK door=1 light=1 hidden_hints=1 chair_radial=1 radial_scroll=1 unavailable=1 held=1 world_projection=1 occlusion=1");
}

impl Object {
    fn title(self) -> &'static str {
        let (ru,en) = match self {
            Self::Chair => ("Кресло","Chair"), Self::Bed => ("Кровать","Bed"),
            Self::Curtain => ("Шторы","Curtains"), Self::Lamp => ("Настольная лампа","Desk lamp"),
            Self::BedsideLamp => ("Свет у кровати","Bedside light"),
            Self::HallCurtain => ("Шторы в зале","Living room curtains"),
            Self::CeilingSwitch => ("Верхний свет","Ceiling light"),
            Self::Light(0) => ("Свет в зале","Living room light"),
            Self::Light(1) => ("Свет на кухне","Kitchen light"),
            Self::Light(2) => ("Свет в прихожей","Entry light"),
            Self::Light(_) => ("Свет в ванной","Bathroom light"),
            Self::Tower => ("Системный блок","Computer"),
            Self::BedCabinet => ("Тумба у кровати","Bedside cabinet"),
            Self::Remote => ("Подсветка RGB","RGB lighting"),
            Self::Phone => ("Смартфон","Phone"),
            Self::MediaUnit => ("Тумба под телевизором","TV cabinet"),
            Self::Mug => ("Кружка","Mug"), Self::Closet => ("Левая створка шкафа","Left wardrobe door"),
            Self::ClosetRight => ("Правая створка шкафа","Right wardrobe door"),
            Self::WardrobeValet => ("Лоток с аксессуарами","Accessory tray"),
            Self::WardrobeRail164 => ("Вешалки","Hangers"),
            Self::WardrobeBasket164 => ("Крышка корзины","Basket lid"),
            Self::WardrobeShoe => ("Полка для обуви","Shoe tray"),
            Self::Monitor(0) => ("Монитор 1","Display 1"), Self::Monitor(_) => ("Монитор 2","Display 2"),
            Self::Drawer(2) => ("Верхний ящик","Top drawer"),
            Self::Drawer(1) => ("Средний ящик","Middle drawer"),
            Self::Drawer(_) => ("Нижний ящик","Bottom drawer"),
            Self::Resident => ("Персонаж","Companion"),
            Self::Beanbag(_) => ("Кресло-мешок","Beanbag"),
            Self::Desk => ("Рабочий стол","Desk"), Self::CoffeeTable => ("Столик","Coffee table"),
            Self::Window(_) => ("Окно","Window"), Self::Speaker => ("Колонка","Speaker"),
            Self::Game(0) => ("Карты","Cards"), Self::Game(1) => ("Цветные карты","Colour cards"),
            Self::Game(_) => ("Шахматы","Chess"), Self::Book(_) => ("Книга","Book"),
            Self::Kit(0) => ("Пепельница","Ashtray"), Self::Kit(1) => ("Зажигалка","Lighter"),
            Self::Kit(_) => ("Пачка","Pack"), Self::Cigarette => ("Сигарета","Cigarette"),
            Self::Cookbook=>("Книга рецептов","Cookbook"),
            Self::Solid => ("",""),
            Self::Door(0) => ("Дверь спальни","Bedroom door"), Self::Door(_) => ("Санузел","Bathroom"),
            Self::Sofa => ("Диван","Sofa"), Self::Workbench => ("Верстак","Workbench"),
            Self::Entrance => ("Входная дверь","Front door"), Self::Television => ("Телевизор","Television"),
            Self::KitchenCabinet(i)=>super::kitchen_cabinets::name(i),
            Self::BathBridge203=>("Полка на ванне","Bath bridge"),
            Self::VanityDrawer192(0)=>("Нижний ящик","Lower vanity drawer"),
            Self::VanityDrawer192(_)=>("Верхний ящик","Upper vanity drawer"),
            Self::BathGlass203=>("Зеркало","Mirror"),
            Self::BathWarmer222=>("Полотенцесушитель","Towel warmer"),
            Self::BathFan203=>("Вытяжка","Exhaust fan"),
            Self::VanityTap192=>("Кран раковины","Basin tap"),
            Self::BathCurtain192=>("Шторка душа","Shower curtain"),
            Self::BathLiner204=>("Мешок для белья","Laundry liner"),
            Self::BathService229=>("Сервисный лючок","Service panel"),
            Self::BathKit204(i)=>super::bathkit204::TITLE[i.min(6)],
            Self::BathMakeup205=>("Маленькое зеркало","Makeup mirror"),
            Self::BathDaily203(i)=>super::bathdaily203::TITLE[i.min(2)],
            Self::FridgeNote(i)=>super::fridge_note::name(i),
            Self::StockFood(i)=>super::fridge_stock::name(i),
            Self::StockLanding=>("Запас ингредиентов","Recipe ingredients"),
            Self::FreezerTray(0)=>("Нижний ящик морозилки","Bottom freezer tray"),
            Self::FreezerTray(1)=>("Средний ящик морозилки","Middle freezer tray"),
            Self::FreezerTray(_)=>("Верхний ящик морозилки","Top freezer tray"),
            Self::Kitchen => ("Столешница","Kitchen counter"), Self::DiningTable => ("Обеденный стол","Dining table"),
            Self::DiningChair(_) => ("Кухонный стул","Dining chair"),
            Self::Console => ("Игровая консоль","Game console"),
            Self::BathHandset205 => ("Душевая лейка","Shower handset"),
            Self::Shower => ("Душ","Shower"),
            Self::Beverage(i)=>super::beverages::name(i),
            Self::BarFlavor(i)=>super::beverages::flavor_name(i),
            Self::BeverageSpot(i)=>super::beverages::spot_name(i),
            Self::FreePlacement=>("Свободное место","Free surface"),
            Self::LooseMeal(_)=>("Блюдо","Dish"),
            Self::Snack=>("Перекус","Snack"),
            Self::Appliance(tool)=>tool.name(),
            Self::Microwave(i)=>super::microwave::name(i),
            Self::Tea(0..=2)=>("Чай","Tea"),Self::Tea(3)=>("Чайник","Teapot"),Self::Tea(_)=>("Пиала","Teacup"),Self::Station(i @ 10..=12)=>super::cookflow91::LABELS[i-10],Self::Station(i)=>[("Ящик","Drawer"),("Ящик","Drawer"),("Ящик","Drawer"),("Шкаф","Pantry"),("Духовка","Oven"),("Мойка","Sink"),("Кофемашина","Coffee machine"),("Обед","Meal"),("Вытяжка","Hood"),("Чайник","Kettle")][i],Self::Pan=>("Сковорода","Pan"),Self::Plate=>("Завтрак","Breakfast"),Self::Prep=>("Доска","Cutting board"),Self::Soup=>("Суп","Soup"), Self::Fridge(0) => ("Морозилка","Freezer"), Self::Fridge(_) => ("Холодильник","Refrigerator"), Self::FridgeFood => ("Овощи","Vegetables"), Self::Stove => ("Плита","Induction hob"),
            Self::BathTowel204=>("Банное полотенце","Bath towel"),
            Self::Bath => ("Ванна","Bathtub"), Self::Toilet => ("Туалет","Toilet"),
        };
        if russian() { ru } else { en }
    }
}

impl Action {
    fn glyph(self, obj: Object, room: &Room) -> (Icon, u8) {
        use Action::*;
        let icon = match self {
            Scene(cmd) => return room.interactions.menu_glyph(cmd),
            Sit if obj == Object::Sofa => Icon::Sofa,
            Sit if matches!(obj,Object::Toilet|Object::DiningChair(_)) => Icon::Sitting,
            Sit => Icon::Armchair,
            Rest | SitRim => Icon::Sitting,
            Stand => Icon::GetUp,
            Lie if obj == Object::Sofa => Icon::SharedSofa,
            Lie => Icon::DoubleBed,
            LieAlone => Icon::Bed,
            PutToBed => Icon::LayDown,
            AskUp => Icon::Rise,
            Pull | ScootOut => Icon::RollOut,
            Push | ScootIn => Icon::RollIn,
            On if obj==Object::Door(1)=>Icon::DoorClosed,
            Off if obj==Object::Door(1)=>Icon::DoorOpen,
            Open | Close => match (obj, self == Open) {
                (Object::Drawer(_)|Object::VanityDrawer192(_), true) => Icon::Drawer,
                (Object::Drawer(_)|Object::VanityDrawer192(_), false) => Icon::ClosedDrawer,
                (Object::Curtain | Object::HallCurtain | Object::BathCurtain192, true) => Icon::Curtain,
                (Object::Curtain | Object::HallCurtain | Object::BathCurtain192, false) => Icon::ClosedCurtain,
                (Object::Window(_), true) => Icon::Casement,
                (Object::Window(_), false) => Icon::ClosedWindow,
                (Object::Closet | Object::ClosetRight, true) => Icon::OpenWardrobe,
                (Object::Closet | Object::ClosetRight, false) => Icon::Wardrobe,
                (Object::WardrobeShoe|Object::WardrobeValet, true) => Icon::Drawer,
                (Object::WardrobeShoe|Object::WardrobeValet, false) => Icon::ClosedDrawer,
                (_, true) => Icon::DoorOpen,
                (_, false) => Icon::DoorClosed,
            },
            TakeCup | TakeMeal => Icon::TakeMug,
            SetCup | PutMeal => Icon::SetMug,
            Drink => Icon::Mug,
            LatteArt(1) => Icon::Heart,
            LatteArt(_) => Icon::Palette,
            Move => Icon::Slide,
            PourTea => Icon::Tea,
            PourCoffee => Icon::Coffee,
            CancelPour => Icon::Close,
            SwitchMusic => Icon::Music,
            PlaceGame | TakeKit => Icon::Table,
            StoreGame => Icon::Shelf,
            ReadBook | Inspect => Icon::Inspect,
            Unfold => Icon::UnfoldBoard,
            Fold => Icon::FoldBoard,
            PlayChess => Icon::Chess,
            NewChess => Icon::NewChess,
            TakeStick => Icon::Cigarette,
            StowKit => Icon::Drawer,
            TakeRemote => Icon::TakeRemote,
            SetRemote => Icon::SetRemote,
            TakePhone | SetPhone => Icon::Phone,
            Ignite => Icon::Flame,
            Inhale => Icon::Inhale,
            Snuff => Icon::Ashtray,
            Wait => Icon::Clock,
            On => Icon::Sun,
            Off | Stop => Icon::Power,
            Cradle => Icon::Cradle,
            Shoulder => Icon::CarryShoulder,
            PutDown => return (Icon::GetUp, 2),
            OpenAniOs => Icon::Cursor,
            Mirror => Icon::Display,
            Browse => Icon::Cursor,
            Control => Icon::Mouse,
            WatchTv => Icon::Tv,
            Decorate => Icon::Palette,
            BlanketLap => Icon::BlanketLap,
            BlanketShoulders => Icon::BlanketShoulders,
            BlanketTent => Icon::Cocoon,
            Uncover => Icon::Uncover,
            SwapThrow => Icon::Swap,
            CoverGuest => Icon::CoverGuest,
            UncoverGuest => Icon::UncoverGuest,
            OnShoulder => Icon::Lean,
            AtFeet => Icon::Feet,
            Soak => Icon::Bath,
            InviteBath => Icon::InviteBath,
            InviteDinner => Icon::Table,
            EndDinner => Icon::Close,
            OfferMeal => Icon::Table,
            OfferDrink => Icon::Mug,
            FaceBath => Icon::FaceBath,
            FrontBath => Icon::TandemBath,
            TakeDuck(_) => Icon::Duck,
            TossDuck(_) => Icon::Splash,
            BathOutlet254(2) => Icon::Bath,
            BathOutlet254(_) => Icon::Splash,
            BathRoute203 => Icon::Swap,
            BathFlow203 => Icon::Splash,
            BathHeat203 | BathTemp258(_) => Icon::Flame,
            BathDrain203 | BathEvening251 | BathHalf254 | BathFull254 | BathFillStop254 | BathAutoDrain254 | BathDose258(_) => Icon::Bath,
            UseTowel225|HangTowel225|RecoverTowel225|AskTowel204|AcceptTowel204|ReturnTowel204|BathLeave226 => Icon::Curtain,
            BasketTowel225|LineBasketTowel254=>Icon::Drawer,
    BathWait226|BathDismiss226 => Icon::Clock,
            BathTask192(_) => Icon::Display,
            BathNight192(_) => Icon::Sun,
            ShowDucks => Icon::AddDuck,
            HideDucks => Icon::RemoveDuck,
        };
        (icon, 0)
    }
}

fn direction(angle: f32) -> Vec2 { vec2(angle.sin(),-angle.cos()) }

/// Shared near-reticle typography for kitchen actions and in-world tasks.
pub(super) fn interaction_hint108(p:&egui::Painter,rect:Rect,offset_y:f32,text:&str,size:f32,opacity:f32){
    if text.is_empty() || opacity<=0.001{return;}
    let opacity=opacity.clamp(0.,1.);
    let mut job=egui::text::LayoutJob::simple(text.to_owned(),FontId::proportional(size),WHITE,
        (rect.width()-26.).clamp(52.,385.));
    job.wrap.max_rows=1;
    job.halign=egui::Align::Center;
    let galley=p.layout_job(job);
    let at=rect.center()+vec2(0.,offset_y)-galley.rect.center().to_vec2();
    p.galley_with_override_text_color(at+vec2(0.,1.2),galley.clone(),
        Color::from_black_alpha(224).gamma_multiply(opacity));
    for shadow in [vec2(0.8,0.1),vec2(-0.8,0.1),vec2(0.,-0.65)]{
        p.galley_with_override_text_color(at+shadow,galley.clone(),
            Color::from_black_alpha(165).gamma_multiply(opacity));
    }
    p.galley_with_override_text_color(at,galley,WHITE.gamma_multiply(opacity));
}
/// Styles the existing keyboard legend. Callers still own copy, visibility,
/// input, placement and any dedicated parts of the HUD.
pub(super) fn command_strip121(p:&egui::Painter,rect:Rect,at:Pos2,text:&str,size:f32,width:f32,
    band:f32,fade:f32)->Option<Rect>{
    if text.is_empty() || fade<=0. || rect.width()<100. || rect.height()<72.{return None;}
    let (scale,opacity)=dimensions113(p,rect);
    let z=scale.clamp(0.76,1.42);
    let alpha=opacity.max(0.73)*fade;
    let keep=rect.shrink(5.);
    let width=(keep.width()-20.*z).min(width).max(40.);
    let pad=vec2(20.*z,7.*z);
    let ink=Color::WHITE.gamma_multiply(alpha);
    let label=[1.,0.94,0.86,0.77,0.67].into_iter().find_map(|fit|{
        let g=p.layout(text.to_owned(),FontId::proportional((size*z*fit).max(9.5)),ink,width);
        (g.size().y+pad.y<=band).then_some(g)
    })?;
    let size=label.size()+pad;
    let lower=keep.min+size*0.5;
    let upper=keep.max-size*0.5;
    if lower.x>upper.x || lower.y>upper.y{return None;}
    let bounds=Rect::from_center_size(at.clamp(lower,upper),size);
    let palette=palette113(p);
    let edge=palette.light.lerp_to_gamma(WHITE,0.36).gamma_multiply(0.80*alpha);
    let fill=palette.dark.gamma_multiply(alpha);
    let p=p.with_clip_rect(rect);
    p.rect_filled(bounds.translate(vec2(0.,1.5*z)),7.,Color::from_black_alpha(68).gamma_multiply(fade));
    p.rect_filled(bounds,7.,fill);
    p.rect_stroke(bounds,7.,Stroke::new(z.clamp(0.9,1.35),edge),egui::StrokeKind::Inside);
    p.galley(bounds.center()-label.rect.center().to_vec2(),label,ink);
    Some(bounds)
}

fn held_guide111(p:&egui::Painter,rect:Rect,lift:f32,text:&str,size:f32,alpha:f32){
    // A seat control remains below the held-item card, which ends 55px
    // above the floor of the display; adjacent legacy bands are 38px apart.
    let band=if lift<=35.{37.}else{35.};
    let _=command_strip121(p,rect,rect.center_bottom()-vec2(0.,lift),text,size,680.,band,alpha);
}
#[cfg(feature="room-dev")]
fn strip_qa121(){
    for theme in [0,1,2]{
        let rect=Rect::from_min_size(Pos2::ZERO,vec2(290.,300.));
        let ctx=egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            set_style112(ctx,135,50,theme);
            let p=ctx.layer_painter(egui::LayerId::background());
            let seat=command_strip121(&p,rect,rect.center_bottom()-vec2(0.,35.),
                "E  Отдых, плед и ТВ · Пробел  Встать",13.,680.,37.,1.).unwrap();
            let other=command_strip121(&p,rect,rect.center_bottom()-vec2(0.,77.),
                "ЛКМ Крякнуть · Наведи на ванну для броска",14.,680.,35.,1.).unwrap();
            let ward=command_strip121(&p,rect,rect.center_top()+vec2(0.,28.),
                "G · Раздвинуть / вернуть одежду     B · Открыть / закрыть корзину",14.,600.,36.,1.).unwrap();
            assert!(rect.contains_rect(seat) && rect.contains_rect(other) && rect.contains_rect(ward));
            assert!(!seat.intersects(other) && seat.top()>=rect.bottom()-55. && ward.bottom()<=rect.top()+48.);
        });
    }
    eprintln!("STRIP121_OK 3 palettes, 135%, 290px, seated/held gap and status reserve");
}

fn world_point108(rect:Rect,matrix:Mat4,world:Vec3)->Option<Pos2>{
    let clip=matrix*world.extend(1.);
    if !clip.is_finite() || clip.w<=0.06 || clip.x.abs()>clip.w || clip.y.abs()>clip.w
        || clip.z.abs()>clip.w{return None;}
    Some(rect.center()+vec2(clip.x*rect.width(),-clip.y*rect.height())*(0.5/clip.w))
}

/// Directional, open chevrons only. Their anchor remains the real handle;
/// when aim and grip nearly coincide, flank the reticle instead of vanishing.
fn grip_chevron_points155(rect:Rect,anchor:Pos2,axis:Vec2,z:f32,reticle:bool)->Option<[[Pos2;3];2]>{
    if !axis.x.is_finite() || !axis.y.is_finite() || axis.length_sq()<0.05{return None;}
    let along=axis.normalized();let side=vec2(-along.y,along.x);
    let kept=rect.shrink(3.);
    let scale=z.clamp(0.75,1.3);
    let clear=5.4*scale+1.5;
    let segment_near=|a:Pos2,b:Pos2|{
        let d=b-a;
        let t=((rect.center()-a).dot(d)/d.length_sq()).clamp(0.,1.);
        (a+d*t).distance(rect.center())<clear
    };
    for (normal,advance) in [(0.,0.),(-1.,0.),(1.,0.),(0.,-1.),(0.,1.)]{
        let anchor=anchor+(side*(11.*normal)+along*(9.*advance))*scale;
        let points=[-0.5,0.5].map(|i|{
            let tip=anchor+along*(6.2*i*scale);
            let base=tip-along*(4.3*scale);
            [base+side*(3.3*scale),tip,base-side*(3.3*scale)]
        });
        if points.iter().flatten().all(|&p|kept.contains(p)) && (!reticle ||
            points.iter().all(|&[a,b,c]|!segment_near(a,b)&&!segment_near(b,c))){
            return Some(points);
        }
    }
    None
}

pub(super) fn grip_marker155(p:&egui::Painter,rect:Rect,matrix:Mat4,grip:Vec3,axis:Vec2,fade:f32,reticle:bool){
    let Some(anchor)=world_point108(rect,matrix,grip)else{return;};
    let (z,opacity)=dimensions113(p,rect);
    let Some(points)=grip_chevron_points155(rect,anchor,axis,z,reticle)else{return;};
    let dark=Color::from_rgb(19,30,34).gamma_multiply(fade*opacity);
    let light=HUD_CREAM110.gamma_multiply(fade*opacity);
    let p=p.with_clip_rect(rect);
    for chevron in points {
        p.add(egui::Shape::line(chevron.to_vec(),Stroke::new(3.4,dark)));
        p.add(egui::Shape::line(chevron.to_vec(),Stroke::new(1.45,light)));
    }
}

#[cfg(test)]
mod grip155_geometry_tests {
    use super::*;
    #[test]
    fn paired_chevrons_keep_direction_and_stay_near_centered_control(){
        let rect=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
        for axis in [vec2(1.,0.),vec2(-1.,0.),vec2(0.,1.),vec2(0.7,-0.7)] {
            for reticle in [false,true] {
                let anchor=rect.center();
                let pair=grip_chevron_points155(rect,anchor,axis,1.,reticle).expect("center grip is visible");
                for [a,tip,c] in pair {
                    assert!((tip-a).dot(axis)>0. && (tip-c).dot(axis)>0.);
                    assert!(tip.distance(anchor)<17.);
                    if reticle {assert!(tip.distance(anchor)>6.);}
                }
            }
        }
        assert!(grip_chevron_points155(rect,rect.center(),Vec2::ZERO,1.,true).is_none());
    }
}
fn drag_arrow_points110(rect:Rect,anchor:Pos2,axis:Vec2)->Option<[Pos2;4]>{
    if !axis.x.is_finite() || !axis.y.is_finite() || axis.length_sq()<0.05{return None;}
    let along=axis.normalized();
    let side=vec2(-along.y,along.x);
    // The small lateral offset leaves the actual grip/finger readable.
    // Pick the upper (sideways for drawers) side consistently on reversal.
    let offset=if side.y>0.001 || side.y.abs()<0.001 && side.x<0. {-side}else{side};
    let kept=rect.shrink(3.);
    for n in [1.,-1.] {
        let middle=anchor+offset*(11.*n);
        let tip=middle+along*8.;
        let tail=middle-along*7.;
        let notch=tip-along*4.2;
        let a=notch+side*3.1;let b=notch-side*3.1;
        let points=[tail,tip,a,b];
        if points.iter().all(|&x|kept.contains(x)){return Some(points);}
    }
    None
}
fn drag_arrow110(p:&egui::Painter,rect:Rect,matrix:Mat4,at:Vec3,axis:Vec2){
    let Some(anchor)=world_point108(rect,matrix,at)else{return;};
    let Some([tail,tip,a,b])=drag_arrow_points110(rect,anchor,axis)else{return;};
    let p=p.with_clip_rect(rect);
    for (width,color) in [(3.1,Color::from_black_alpha(170)),(1.35,HUD_CREAM110.gamma_multiply(0.76))]{
        let stroke=Stroke::new(width,color);
        p.line_segment([tail,tip],stroke);
        p.line_segment([a,tip],stroke);
        p.line_segment([tip,b],stroke);
    }
}

// Shared, understated "enameled brass" language. The objective and radial
// use the same dark teal as the world tag, not a second HUD palette.
const HUD_INK110: Color=Color::from_rgb(36,31,54);
const HUD_EDGE110: Color=Color::from_rgb(150,239,212);
const HUD_CREAM110: Color=Color::from_rgb(255,248,232);

fn hud_fade110(p:&egui::Painter,id:egui::Id,label:&str,cap:f32)->f32{
    let limit=p.ctx().style().animation_time.min(cap);
    if limit<=0. {return 1.;}
    let now=p.ctx().input(|i|i.time);
    let t=p.ctx().data_mut(|data|{
        let prev=data.get_temp::<(String,f64,f64)>(id);
        let first=prev.filter(|x|x.0==label && now-x.1<0.16).map_or(now,|x|x.2);
        data.insert_temp(id,(label.to_owned(),now,first));
        ((now-first)/f64::from(limit)).clamp(0.,1.) as f32
    });
    if t<1.{p.ctx().request_repaint_after(std::time::Duration::from_millis(16));}
    1.-(1.-t).powi(3)
}

fn enamel_badge110(p:&egui::Painter,badge:Rect,round:f32,alpha:f32,edge_alpha:f32){
    let ink=|c:Color,m:f32| c.gamma_multiply(alpha*m);
    p.rect_filled(badge.translate(vec2(0.,2.)).expand(1.0),round+1.,ink(Color::from_black_alpha(71),1.));
    p.rect_filled(badge,round,ink(HUD_INK110,0.96));
    p.rect_stroke(badge,round,Stroke::new(0.85,ink(HUD_EDGE110,edge_alpha)),egui::StrokeKind::Inside);
}

// All dimensions below are logical pixels at 1100 x 710.
fn room_face(p:&egui::Painter,size:f32)->FontId{
    if p.ctx().data(|d|d.get_temp::<bool>(egui::Id::new("room-bold-ready"))).unwrap_or(false){
        FontId::new(size,egui::FontFamily::Name("room-bold".into()))
    }else{FontId::proportional(size)}
}
#[derive(Clone,Copy)]
struct Palette113{dark:Color,mid:Color,light:Color,sun:Color}
fn palette113(p:&egui::Painter)->Palette113{
    palette_for113(p.ctx().data(|d|d.get_temp::<u8>(egui::Id::new("hint-theme113")))
        .unwrap_or_else(crate::profile::default_hint_theme))
}
pub(super) fn placement_tints122(p:&egui::Painter)->(Color,Color,Color){
    let t=palette113(p);(t.dark,t.light.lerp_to_gamma(Color::WHITE,0.30),t.light.lerp_to_gamma(Color::WHITE,0.60))
}
fn palette_for113(theme:u8)->Palette113{
    let rgb=Color::from_rgb;
    match crate::profile::normalize_hint_theme(i64::from(theme)){
        0=>Palette113{dark:rgb(55,30,77),mid:rgb(150,52,140),light:rgb(255,112,200),sun:rgb(255,188,128)},
        2=>Palette113{dark:rgb(69,36,44),mid:rgb(162,69,60),light:rgb(255,145,103),sun:rgb(255,229,139)},
        _=>Palette113{dark:rgb(17,47,58),mid:rgb(17,107,112),light:rgb(99,233,215),sun:rgb(204,255,193)},
    }
}
fn dimensions113(p:&egui::Painter,rect:Rect)->(f32,f32){
    let (scale,opacity)=hud_style112(p);
    let z=(rect.height()/710.).min(rect.width()/1040.).clamp(0.76,1.52);
    (scale*z,opacity)
}
// Tessellate a pill in short vertical strips, including both curved ends.
fn ribbon113(p:&egui::Painter,r:Rect,left:Color,right:Color){
    let radius=r.height()*0.5;
    let mut mesh=egui::Mesh::default();
    for i in 0..=25{
        let f=(i%13) as f32/12.;
        let a=if i<13{(f-1.)*PI*0.5}else{f*PI*0.5};
        let x=if i<13{r.left()+radius}else{r.right()-radius}+a.sin()*radius;
        let color=left.lerp_to_gamma(right,((x-r.left())/r.width()).clamp(0.,1.));
        for side in [-1.,1.]{
            mesh.colored_vertex(Pos2::new(x,r.center().y+side*a.cos()*radius),color);
        }
        if i>0{let n=i*2;mesh.add_triangle(n-2,n-1,n);mesh.add_triangle(n,n-1,n+1);}
    }
    p.add(egui::Shape::mesh(mesh));
}
fn lettering113(p:&egui::Painter,at:Pos2,g:std::sync::Arc<egui::Galley>,z:f32,alpha:f32,dark:Color){
    let shadow=dark.gamma_multiply(alpha*0.93);
    p.galley_with_override_text_color(at+vec2(0.,1.55*z),g.clone(),shadow);
    p.galley_with_override_text_color(at,g,Color::WHITE.gamma_multiply(alpha));
}
fn hud_style112(p:&egui::Painter)->(f32,f32){
    p.ctx().data(|d|d.get_temp(egui::Id::new("hud-style112"))).unwrap_or((1.,1.))
}
pub(super) fn set_style112(ctx:&egui::Context,size:u8,opacity:u8,theme:u8){
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("hint-theme113"),theme));
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("hud-style112"),(size as f32/100.,opacity as f32/100.)));
}

impl Room{
    pub(super) fn guide112(&self,p:&egui::Painter,rect:Rect,m:Mat4,obj:Object,at:Vec3){
        if !self.show_interaction_objectives || self.motion.is_some() || self.wheel.is_some(){return;}
        let now=p.ctx().input(|i|i.time);
        let id=egui::Id::new("guide112");
        let forced=p.ctx().input(|i|i.key_down(Key::H));
        let (start,until)=p.ctx().data_mut(|d|{
            let (last,t,end,prev)=d.get_temp::<(Vec3,f64,f64,f64)>(id).unwrap_or((at,now,0.,now));
            let t=if last.distance(at)>0.07 || now-prev>0.4{now}else{t};
            let end=if forced{now+3.}else{end};
            d.insert_temp(id,(at,t,end,now));(t,end)
        });
        if now>until && (self.guide_mode112==0 || (self.guide_mode112==1 && now-start<2.4)){return;}
        let clip=m*at.extend(1.);
        if !clip.is_finite(){return;}
        let mut v=vec2(clip.x*rect.width(),-clip.y*rect.height());
        let stroke=Stroke::new(2.,HUD_EDGE110);
        if let Some(c)=world_point108(rect,m,at){
            if !self.world_prompt_visible108(at,obj){return;}
            let y=if c.y>rect.top()+66.{-1.}else{1.};
            let tip=c+vec2(0.,y*(19.+2.2*(now as f32*3.).sin()));
            for side in [-1.,1.]{
                let segment=[tip,tip+vec2(side*6.,y*5.)];
                p.line_segment(segment,Stroke::new(4.4,Color::from_black_alpha(125)));
                p.line_segment(segment,stroke);
            }
        }else{
            if v.length()<0.01 {v=vec2(1.,0.);}
            let half=rect.size()*0.5-vec2(33.,48.);
            if half.x<=0. || half.y<=0.{return;}
            let c=rect.center()+v/(v.x.abs()/half.x).max(v.y.abs()/half.y);
            let d=v.normalized();let n=vec2(-d.y,d.x);
            p.circle_filled(c,13.,HUD_INK110.gamma_multiply(0.88));
            for side in [-1.,1.]{p.line_segment([c+d*4.,c-d*3.+n*side*5.],stroke);}
        }
    }
}

pub(super) fn vessel_progress119(p:&egui::Painter,rect:Rect,m:Mat4,at:Vec3,fraction:f32){
    if !fraction.is_finite(){return;}
    let Some(anchor)=world_point108(rect,m,at) else{return;};
    let (z,opacity)=dimensions113(p,rect);
    let z=z.clamp(0.78,1.5);
    let obstacle=p.ctx().data(|d|d.get_temp::<ObjectiveFrame115>(objective_key115(p)).and_then(|f|f.reserve));
    let physical=physical_affordance115(rect,m,at,Object::Appliance(super::appliances::Tool::Blender));
    let Some((_,pos))=place_world115(rect,anchor,vec2(30.,4.5)*z,19.*z,obstacle,physical,None) else{return;};
    let b=Rect::from_center_size(pos,vec2(60.,9.)*z);
    if b.expand(7.).contains(rect.center()){return;}
    let ink=Color::from_rgb(19,30,34).gamma_multiply(opacity.max(0.78));
    let paper=Color::from_rgb(250,248,229).gamma_multiply(opacity.max(0.78));
    p.rect_filled(b,4.,ink);
    p.rect_stroke(b,4.,Stroke::new(z,paper),egui::StrokeKind::Inside);
    let mut fill=b.shrink(2.25*z);
    fill.max.x=fill.min.x+fill.width()*fraction.clamp(0.,1.);
    if fill.width()>0.{p.rect_filled(fill,2.,paper);}
}

pub(super) fn blender_anchor113(rect:Rect,matrix:Mat4)->Vec3{
    let control=super::appliances::Tool::Blender.control();
    let lid=control+super::vec3(-0.0774,0.226,0.);
    if world_point108(rect,matrix,lid).is_some_and(|pt|pt.y>rect.top()+rect.height()*0.17){lid}
    else{control-Vec3::Y*0.135}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum PromptSide115 { Above, Below, Left, Right }

#[derive(Clone,Copy)]
struct PromptMemory115 { pass:u64, world:Vec3, side:PromptSide115, anchor:Pos2, pos:Pos2, bounds:Rect }

#[derive(Clone,Copy)]
enum ActionLayout115 {
    PreviewBelow(Option<Rect>),
    World { world:Vec3, avoid:Option<Rect>, physical:Option<Rect> },
}

/// Project conservative swept grip/control dimensions rather than a single
/// anchor. Corners just offscreen still contribute so no edge gets cut out.
fn physical_affordance115(rect:Rect,matrix:Mat4,world:Vec3,obj:Object)->Option<Rect>{
    use Object::*;
    let (centre,half)=match obj{
        Door(_)|Entrance=>(world,super::vec3(0.052,0.128,0.052)),
        Fridge(_)=>(world,super::vec3(0.060,0.208,0.060)),
        CeilingSwitch|Light(_)=>(world,super::vec3(0.085,0.084,0.085)),
        Cookbook=>(super::recipe_hud::BOOK_CENTRE,super::recipe_hud::BOOK_HALF),
        Lamp=>(world-Vec3::Y*0.07,super::vec3(0.174,0.177,0.174)),
        Appliance(super::appliances::Tool::Blender)=>{
            let knob=super::appliances::Tool::Blender.control();
            (knob+super::vec3(-0.034,0.115,0.),super::vec3(0.102,0.154,0.100))
        },
        KitchenCabinet(_)|Window(_)|Closet|ClosetRight|WardrobeShoe|WardrobeValet=>
            (world,super::vec3(0.068,0.078,0.068)),
        _=>return None,
    };
    let mut bounds=Rect::NOTHING;
    for x in [-1.,1.]{
        for y in [-1.,1.]{
            for z in [-1.,1.]{
                let clip=matrix*(centre+half*super::vec3(x,y,z)).extend(1.);
                if !clip.is_finite() || clip.w<=0.025{continue;}
                let xy=vec2(clip.x,-clip.y)/clip.w;
                bounds.extend_with(rect.center()+xy*rect.size()*0.5);
            }
        }
    }
    bounds.is_positive().then(||bounds.intersect(rect).expand(5.))
}

/// Keeps the geometric margin around the control even after viewport clamping.
/// Once placed, a side is sticky across small camera motion.
fn place_world115(rect:Rect,anchor:Pos2,half:Vec2,clearance:f32,avoid:Option<Rect>,physical:Option<Rect>,
    old:Option<(PromptSide115,Pos2,Pos2)>)->Option<(PromptSide115,Pos2)>{
    use PromptSide115::*;
    let keep=rect.shrink(6.);
    let lo=keep.min+half;
    let hi=keep.max-half;
    if lo.x>hi.x || lo.y>hi.y{return None;}
    let near_left=anchor.x<lo.x+14.;
    let near_right=anchor.x>hi.x-14.;
    let near_top=anchor.y-half.y-clearance<lo.y;
    let preferred=if near_left && !near_right{Right}else if near_right{Left}
        else if near_top{Below}else{Above};
    let sticky=old.filter(|(_,last_anchor,_)|last_anchor.distance(anchor)<26.);
    let toward_center=if anchor.x>rect.center().x{Left}else{Right};
    let other=if toward_center==Left{Right}else{Left};
    let order=if physical.is_some(){[toward_center,other,preferred,Above,Below]}else{[preferred,Above,Below,Right,Left]};
    let hold=sticky.map(|(side,_,_)|side).unwrap_or(order[0]);
    let choices=[hold,order[0],order[1],order[2],order[3],order[4]];
    let hot=physical.unwrap_or_else(||Rect::from_center_size(anchor,vec2(clearance,clearance)));
    let gap=physical.map_or(clearance*0.5,|_|(clearance*0.52).max(10.));
    let valid=|r:Rect|keep.contains_rect(r) && !r.intersects(hot) &&
        !avoid.is_some_and(|w|w.expand(6.).intersects(r));
    for side in choices{
        // Clamp only the orthogonal axis, never push a pill back onto its target.
        let pos=match side{
            Above=>Pos2::new(anchor.x.clamp(lo.x,hi.x),hot.top()-half.y-gap),
            Below=>Pos2::new(anchor.x.clamp(lo.x,hi.x),hot.bottom()+half.y+gap),
            Left=>Pos2::new(hot.left()-half.x-gap,anchor.y.clamp(lo.y,hi.y)),
            Right=>Pos2::new(hot.right()+half.x+gap,anchor.y.clamp(lo.y,hi.y)),
        };
        let bounds=Rect::from_center_size(pos,half*2.);
        let pos=if valid(bounds){pos}else if let Some(obstacle)=avoid.filter(|r|bounds.intersects(r.expand(6.))){
            // Slide farther out on that same side if a goal occupies the
            // immediate gap. Still reject absurd displacement or clipping.
            let pad=7.;
            let shifted=match side{
                Above=>Pos2::new(pos.x,(obstacle.top()-half.y-pad).min(pos.y)),
                Below=>Pos2::new(pos.x,(obstacle.bottom()+half.y+pad).max(pos.y)),
                Left=>Pos2::new((obstacle.left()-half.x-pad).min(pos.x),pos.y),
                Right=>Pos2::new((obstacle.right()+half.x+pad).max(pos.x),pos.y),
            };
            if pos.distance(shifted)>76. || !valid(Rect::from_center_size(shifted,half*2.)){continue;}
            shifted
        }else{continue;};
        let steady=sticky.filter(|(previous,_,last)|*previous==side && last.distance(pos)<2.)
            .map(|(_,_,last)|last)
            .filter(|last|valid(Rect::from_center_size(*last,half*2.)));
        return Some((side,steady.unwrap_or(pos)));
    }
    None
}

fn world_frame110(p:&egui::Painter,rect:Rect,matrix:Mat4,world:Vec3,caption:&str,key:Option<&str>,alpha:f32,lift:f32,object:Option<Object>)->bool{
    let Some(anchor)=world_point108(rect,matrix,world) else{return false;};
    let (z,opacity)=dimensions113(p,rect);
    let pass=p.ctx().cumulative_pass_nr();
    let avoid=p.ctx().data(|d|{
        d.get_temp::<(u64,Rect)>(egui::Id::new("last-goal113"))
            .filter(|(frame,_)|pass.saturating_sub(*frame)<=1).map(|(_,r)|r)
            .or_else(||d.get_temp::<ObjectiveFrame115>(objective_key115(p)).and_then(|s|s.reserve))
    });
    let held=p.ctx().input(|i|i.key_down(Key::E)||i.pointer.primary_down());
    let physical=object.and_then(|o|physical_affordance115(rect,matrix,world,o));
    action_frame114(p,rect,anchor,caption,key,z,alpha*opacity,lift,palette113(p),held,ActionLayout115::World{world,avoid,physical})
}

/// Screen-space rendering shared by real world hints and the settings sample.
fn action_frame114(p:&egui::Painter,rect:Rect,anchor:Pos2,caption:&str,key:Option<&str>,
    z:f32,alpha:f32,lift:f32,ink:Palette113,held:bool,layout:ActionLayout115)->bool{
    if caption.is_empty() || alpha<=0.003 || rect.width()<86. || rect.height()<50.{return false;}
    let z=z.min(rect.width()/220.);
    let key=key.filter(|k|!k.is_empty()).map(|k|p.layout_no_wrap(k.to_owned(),room_face(p,16.*z),Color::WHITE));
    let key_w=key.as_ref().map_or(0.,|g|(g.size().x+18.*z).max(32.*z));
    let mut job=egui::text::LayoutJob::simple(caption.to_owned(),room_face(p,16.*z),Color::WHITE,
        (rect.width()-48.*z-key_w).clamp(25.,290.*z));
    job.wrap.max_rows=2;
    let label=p.layout_job(job);
    let half=vec2(label.size().x+key_w+if key.is_some(){26.*z}else{32.*z},(label.size().y+12.*z).max(35.*z))*0.5;
    let clearance=(27.-5.*(1.-lift))*z;
    let pos=match layout{
        ActionLayout115::PreviewBelow(goal)=>{
            // Match 114's fixed showcase placement; this is not a world aim.
            let lo=rect.min+half+vec2(6.,6.);
            let hi=rect.max-half-vec2(6.,6.);
            if lo.x>hi.x || lo.y>hi.y{return false;}
            let mut pos=(anchor+vec2(0.,half.y+clearance)).clamp(lo,hi);
            if let Some(goal)=goal.filter(|g|g.intersects(Rect::from_center_size(pos,half*2.))){
                pos.y=pos.y.max(goal.bottom()+half.y+6.).min(hi.y);
            }
            pos
        },
        ActionLayout115::World{world,avoid,physical}=>{
            let id=p.layer_id().id.with("world-place115");
            let pass=p.ctx().cumulative_pass_nr();
            let old=p.ctx().data(|d|d.get_temp::<PromptMemory115>(id))
                .filter(|m|pass.saturating_sub(m.pass)<=2 && m.world.distance_squared(world)<0.08)
                .map(|m|(m.side,m.anchor,m.pos));
            let Some((side,pos))=place_world115(rect,anchor,half,clearance,avoid,physical,old) else{return false;};
            let bounds=Rect::from_center_size(pos,half*2.).expand(3.);
            p.ctx().data_mut(|d|d.insert_temp(id,PromptMemory115{pass,world,side,anchor,pos,bounds}));
            pos
        },
    };
    let r=Rect::from_center_size(pos,half*2.);
    let p=&p.with_clip_rect(rect);
    p.rect_filled(r.translate(vec2(0.,2.5*z)),255.,ink.dark.gamma_multiply(0.60*alpha));
    ribbon113(p,r,ink.mid.gamma_multiply(alpha),ink.dark.lerp_to_gamma(ink.mid,0.32).gamma_multiply(alpha));
    p.rect_stroke(r,255.,Stroke::new(1.2*z,ink.light.lerp_to_gamma(Color::WHITE,0.59).gamma_multiply(alpha)),egui::StrokeKind::Inside);
    if let Some(g)=key{
        let c=Pos2::new(r.left()+key_w*0.5+4.*z,pos.y);
        let kr=Rect::from_center_size(c,vec2(key_w,27.*z)).shrink(if held{1.5*z}else{0.});
        p.rect_filled(kr,255.,Color::WHITE.gamma_multiply(alpha));
        p.galley_with_override_text_color(c-g.rect.center().to_vec2(),g,ink.dark.gamma_multiply(alpha));
    }
    lettering113(p,pos+vec2(key_w*0.5,0.)-label.rect.center().to_vec2(),label,z,alpha,ink.dark);
    true
}

/// One compact label at a real 3D target. Kitchen callers keep this interface.
#[track_caller]
pub(super) fn world_hint108(p:&egui::Painter,rect:Rect,matrix:Mat4,world:Vec3,caption:&str,opacity:f32)->bool{
    let (body,key)=if let Some(label)=caption.strip_prefix("E  "){(label,Some("E"))}
        else if let Some(label)=caption.strip_suffix(" · E"){(label,Some("E"))}else{(caption,None)};
    world_action115(p,rect,matrix,world,body,key,opacity)
}
#[track_caller]
pub(super) fn world_action115(p:&egui::Painter,rect:Rect,matrix:Mat4,world:Vec3,caption:&str,key:Option<&str>,opacity:f32)->bool{
    if caption.is_empty() || opacity<=0.003{return false;}
    let caller=std::panic::Location::caller();
    let id=p.layer_id().id.with(("world-enamel110",caller.file(),caller.line()));
    let t=hud_fade110(p,id,caption,0.135);
    // Cooking uses the canonical blender anchor in this compatibility entry
    // point; resolve its physical control just as ordinary targeting does.
    let object=(world==blender_anchor113(rect,matrix)).then_some(Object::Appliance(super::appliances::Tool::Blender));
    world_frame110(p,rect,matrix,world,caption,key,opacity.clamp(0.,1.)*(0.19+0.81*t),t,object)
}

pub(super) fn fridge_swing_notice125()->&'static str{
    words108("Отойди от дверцы холодильника.","Step away from the refrigerator door.")
}

#[cfg(feature="room-dev")]
fn status_duplicates_qa125(){
    let rect=Rect::from_min_size(Pos2::ZERO,vec2(900.,560.));
    let eye=super::vec3(-2.23,1.58,3.87);
    let handle=Room::default().kitchen.grip(1);
    let visible=Mat4::perspective_rh_gl(65.89_f32.to_radians(),rect.width()/rect.height(),0.035,96.)
        *Mat4::look_at_rh(eye,handle,Vec3::Y);
    let away=Mat4::perspective_rh_gl(65.89_f32.to_radians(),rect.width()/rect.height(),0.035,96.)
        *Mat4::look_at_rh(eye,2.*eye-handle,Vec3::Y);
    let ctx=egui::Context::default();
    let status=fridge_swing_notice125();
    let _=ctx.run(Default::default(),|ctx|{
        let p=ctx.layer_painter(egui::LayerId::background());
        assert!(status_notice116(&p,rect,status,36.).is_some(),"fallback when hints disabled");
        assert!(!local_fridge_notice125(&p,rect,away,handle,Object::Fridge(1)));
        assert!(status_notice116(&p,rect,status,36.).is_some(),"failed local paint keeps fallback");
        assert!(local_fridge_notice125(&p,rect,visible,handle,Object::Fridge(1)));
        assert!(status_notice116(&p,rect,status,36.).is_none(),"same-pass equivalent fridge warning only once");
        assert!(status_notice116(&p,rect,"Different status",36.).is_some(),"unrelated status is preserved");
    });
    let _=ctx.run(Default::default(),|ctx|{
        let p=ctx.layer_painter(egui::LayerId::background());
        assert!(status_notice116(&p,rect,status,36.).is_some(),"look away/next pass restores fallback");
    });
    eprintln!("NOTICE125_DEDUP_OK actual local paint suppresses only equivalent status, same pass");
}

fn fridge_notice_key125(p:&egui::Painter)->egui::Id{p.layer_id().id.with("local-fridge-notice125")}

fn local_fridge_notice125(p:&egui::Painter,rect:Rect,matrix:Mat4,at:Vec3,obj:Object)->bool{
    let warning=words108("Отойди от дверцы","Step away from the door");
    if !world_frame110(p,rect,matrix,at,warning,None,1.,1.,Some(obj)){return false;}
    let pass=p.ctx().cumulative_pass_nr();
    p.ctx().data_mut(|d|d.insert_temp(fridge_notice_key125(p),pass));
    true
}

fn status_repeats_local125(p:&egui::Painter,text:&str)->bool{
    text==fridge_swing_notice125() &&
        p.ctx().data(|d|d.get_temp::<u64>(fridge_notice_key125(p)))==Some(p.ctx().cumulative_pass_nr())
}

/// Transient feedback uses the same selected ink as objectives and actions,
/// but a quiet, rectangular status bar: no objective icon or key chip.
pub(super) fn status_notice116(p:&egui::Painter,rect:Rect,text:&str,top:f32)->Option<Rect>{
    if text.is_empty() || rect.width()<116. || rect.height()<86. || status_repeats_local125(p,text){return None;}
    let (z,alpha)=dimensions113(p,rect);
    let z=z.min(rect.width()/225.);
    let width=(rect.width()-32.*z-20.).min(470.*z);
    if width<32.{return None;}
    let mut job=egui::text::LayoutJob::simple(text.to_owned(),room_face(p,15.*z),Color::WHITE,width);
    job.wrap.max_rows=3;
    job.wrap.break_anywhere=rect.width()<300.;
    let label=p.layout_job(job);
    let size=label.size()+vec2(34.*z,16.*z);
    let pass=p.ctx().cumulative_pass_nr();
    let (goal,action)=p.ctx().data(|d|(
        d.get_temp::<(u64,Rect)>(egui::Id::new("last-goal113")).filter(|(frame,_)|*frame==pass).map(|(_,r)|r),
        d.get_temp::<PromptMemory115>(p.layer_id().id.with("world-place115")).filter(|m|m.pass==pass).map(|m|m.bounds),
    ));
    let inset=if top>=48.{top.max(top*z)}else{top*z};
    let bar=status_bounds116(rect,size,inset,goal,action)?;
    let p=&p.with_clip_rect(rect);
    let ink=palette113(p);
    let shade=|c:Color,k:f32|c.gamma_multiply(k*alpha);
    let round=(8.*z).max(4.);
    p.rect_filled(bar.translate(vec2(0.,2.*z)),round,shade(Color::from_black_alpha(72),1.));
    p.rect_filled(bar,round,shade(ink.dark.lerp_to_gamma(ink.mid,0.22),0.96));
    p.rect_stroke(bar,round,Stroke::new(z,shade(ink.light,0.66)),egui::StrokeKind::Inside);
    let rail=Rect::from_center_size(Pos2::new(bar.left()+9.*z,bar.center().y),vec2(2.5*z,(bar.height()-14.*z).min(18.*z)));
    p.rect_filled(rail,2.,shade(ink.sun,0.88));
    lettering113(p,Pos2::new(bar.left()+18.*z,bar.center().y-label.size().y*0.5),
        label,z,alpha,ink.dark);
    Some(bar)
}

fn status_bounds116(rect:Rect,size:Vec2,top:f32,goal:Option<Rect>,action:Option<Rect>)->Option<Rect>{
    let keep=rect.shrink(8.);
    let row=rect.top()+top.max(10.);
    let goal_low=goal.map_or(row,|r|r.bottom()+10.);
    let action_low=action.map_or(row,|r|r.bottom()+10.);
    // Stable centered lane first, then the free side, then the next row
    // beneath the obstructing HUD. Never put feedback on the reticle.
    for (x,y) in [
        (rect.center().x-size.x*0.5,row),
        (keep.right()-size.x,row),
        (keep.left(),row),
        (rect.center().x-size.x*0.5,row.max(goal_low)),
        (keep.right()-size.x,row.max(goal_low)),
        (rect.center().x-size.x*0.5,row.max(action_low)),
        (rect.center().x-size.x*0.5,row.max(goal_low.max(action_low))),
        (keep.right()-size.x,row.max(goal_low.max(action_low))),
        (keep.left(),row.max(goal_low.max(action_low))),
        (rect.center().x-size.x*0.5,row.max(goal_low.max(action_low)).max(rect.center().y+26.)),
    ]{
        let b=Rect::from_min_size(Pos2::new(x,y),size);
        let reserved=Rect::from_center_size(rect.center(),vec2(32.,32.));
        if keep.contains_rect(b)&&!b.intersects(reserved)
            && goal.is_none_or(|g|!g.expand(8.).intersects(b))
            && action.is_none_or(|r|!r.expand(8.).intersects(b)){return Some(b);}
    }
    None
}

/// All top-left directives compete inside one room paint pass, not by painter order.
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum ObjectiveRank115 { Ambient, Recipe, Step }
#[derive(Clone)]
struct Objective115 { rank:ObjectiveRank115, text:String, detail:Option<String>, progress:Option<f32>, done:bool, icon:GoalIcon119 }
#[derive(Clone,Default)]
struct ObjectiveFrame115 { best:Option<Objective115>, reserve:Option<Rect> }

fn objective_key115(p:&egui::Painter)->egui::Id{p.layer_id().id.with("objective-broker115")}
pub(super) fn begin_objective115(p:&egui::Painter,rect:Rect,reserve:bool){
    let (z,_)=dimensions113(p,rect);
    let reserve=reserve.then(||Rect::from_min_size(rect.min,vec2((390.*z).min(rect.width()*0.7),(105.*z).min(rect.height()*0.36))));
    p.ctx().data_mut(|d|d.insert_temp(objective_key115(p),ObjectiveFrame115{best:None,reserve}));
}
pub(super) fn end_objective115(p:&egui::Painter,rect:Rect,visible:bool){
    let item=p.ctx().data_mut(|d|d.remove_temp::<ObjectiveFrame115>(objective_key115(p))).and_then(|f|f.best);
    if let Some(item)=item.filter(|_|visible){
        let id=p.layer_id().id.with("recipe-completion119");
        let now=p.ctx().input(|i|i.time);
        let visible=p.ctx().data_mut(|d|{
            if item.rank!=ObjectiveRank115::Recipe{return true;}
            if !item.done{d.remove::<(String,f64)>(id);return true;}
            // A completed pinned recipe remains pinned; its short success
            // acknowledgement does not permanently occupy the play view.
            let key=item.detail.as_ref().unwrap_or(&item.text);
            let first=d.get_temp::<(String,f64)>(id).filter(|(k,_)|k==key).map_or_else(||{
                d.insert_temp(id,(key.clone(),now));
                now
            },|(_,t)|t);
            now-first<3.
        });
        if visible{
            if item.done{p.ctx().request_repaint_after(std::time::Duration::from_millis(150));}
            paint_objective115(p,rect,&item.text,item.detail.as_deref(),item.progress,item.done,item.icon);
        }else{
            p.ctx().data_mut(|d|d.remove::<(u64,Rect)>(egui::Id::new("last-goal113")));
        }
    }else{
        p.ctx().data_mut(|d|d.remove::<(u64,Rect)>(egui::Id::new("last-goal113")));
    }
}
pub(super) fn recipe_goal_visible115(p:&egui::Painter)->bool{
    p.ctx().data(|d|d.get_temp::<ObjectiveFrame115>(objective_key115(p))
        .and_then(|f|f.best).is_none_or(|item|item.rank!=ObjectiveRank115::Step))
}
fn submit_objective115(p:&egui::Painter,rect:Rect,rank:ObjectiveRank115,text:&str,detail:Option<&str>,progress:Option<f32>,done:bool,icon:GoalIcon119){
    if text.is_empty(){return;}
    let queued=p.ctx().data_mut(|d|{
        let id=objective_key115(p);
        let Some(mut frame)=d.get_temp::<ObjectiveFrame115>(id) else{return false;};
        if frame.best.as_ref().is_none_or(|prev|rank>prev.rank){
            frame.best=Some(Objective115{rank,text:text.to_owned(),detail:detail.map(str::to_owned),progress,done,icon});
            d.insert_temp(id,frame);
        }
        true
    });
    // An isolated prep screenshot/test can paint without the whole Room.
    if !queued{paint_objective115(p,rect,text,detail,progress,done,icon);}
}
pub(super) fn objective_hint108(p:&egui::Painter,rect:Rect,text:&str){
    submit_objective115(p,rect,ObjectiveRank115::Step,text,None,None,false,GoalIcon119::Direction);
}
pub(super) fn recipe_objective115(p:&egui::Painter,rect:Rect,text:&str,sub:Option<&str>,progress:Option<f32>,done:bool){
    submit_objective115(p,rect,ObjectiveRank115::Recipe,text,sub,progress,done,GoalIcon119::Direction);
}
fn ambient_objective115(p:&egui::Painter,rect:Rect,text:&str){
    submit_objective115(p,rect,ObjectiveRank115::Ambient,text,None,None,false,GoalIcon119::Direction);
}
#[derive(Clone,Copy)]
enum GoalIcon119 { Direction, Door, Fruit, Cup, Blender }

pub(super) fn ingredient_objective119(p:&egui::Painter,rect:Rect,line:&str,target:Object,active:bool){
    let icon=match target {
        Object::Fridge(_)|Object::FreezerTray(_)=>GoalIcon119::Door,
        Object::StockFood(5|10|11)=>GoalIcon119::Fruit,
        Object::StockFood(2)=>GoalIcon119::Cup,
        Object::Appliance(super::appliances::Tool::Blender)=>GoalIcon119::Blender,
        _=>GoalIcon119::Direction,
    };
    let rank=if active{ObjectiveRank115::Step}else{ObjectiveRank115::Recipe};
    submit_objective115(p,rect,rank,line,None,None,false,icon);
}

fn paint_objective115(p:&egui::Painter,rect:Rect,text:&str,sub:Option<&str>,progress:Option<f32>,done:bool,icon:GoalIcon119){
    let (scale,alpha)=dimensions113(p,rect);
    let t=hud_fade110(p,p.layer_id().id.with("goal113"),text,0.22);
    if let Some(r)=objective_frame114(p,rect,text,sub,progress,done,scale,alpha,palette113(p),t,icon) {
        let frame=p.ctx().cumulative_pass_nr();
        p.ctx().data_mut(|d|d.insert_temp(egui::Id::new("last-goal113"),(frame,r)));
    }
}

fn objective_frame114(p:&egui::Painter,rect:Rect,text:&str,sub:Option<&str>,progress:Option<f32>,
    done:bool,scale:f32,alpha:f32,ink:Palette113,t:f32,icon:GoalIcon119)->Option<Rect>{
    if text.is_empty() || rect.width()<160. || rect.height()<94.{return None;}
    let p=&p.with_clip_rect(rect);
    let z=scale.min(rect.width()/300.);
    let width=(rect.width()-115.*z).min(450.*z);
    let mut job=egui::text::LayoutJob::simple(text.to_owned(),room_face(p,22.*z),Color::WHITE,width);
    job.wrap.max_rows=2;
    let label=p.layout_job(job);
    let detail=sub.map(|s|{
        let mut job=egui::text::LayoutJob::simple(s.to_owned(),room_face(p,13.5*z),Color::WHITE,width);
        job.wrap.max_rows=2;p.layout_job(job)
    });
    let extra=detail.as_ref().map_or(Vec2::ZERO,|g|g.size()+vec2(0.,3.*z));
    let h=(label.size().y+extra.y+17.*z).max(49.*z);
    let top=rect.min+vec2(16.-8.*(1.-t),17.)*z;
    let alpha=alpha*(0.80+0.20*t);
    let c=top+vec2(26.,h*0.5/z)*z;
    let r=Rect::from_min_size(top+vec2(7.,0.)*z,vec2(label.size().x.max(extra.x)+80.*z,h));
    let left=top.x+56.*z;
    let shadow=Color::from_black_alpha(58).gamma_multiply(alpha);
    p.rect_filled(r.translate(vec2(0.,3.)*z),255.,shadow);
    ribbon113(p,r,ink.dark.lerp_to_gamma(ink.mid,0.38).gamma_multiply(alpha*0.96),ink.dark.gamma_multiply(alpha*0.79));
    p.rect_stroke(r,255.,Stroke::new(1.*z,Color::from_white_alpha(65).gamma_multiply(alpha)),egui::StrokeKind::Inside);
    let radius=23.*z;
    p.circle_filled(c+vec2(0.,2.)*z,radius+1.3*z,ink.dark.gamma_multiply(alpha*0.71));
    let (a,b)=if done{(Color::from_rgb(38,167,145),Color::from_rgb(137,229,179))}else{(ink.light,ink.sun)};
    let mut mesh=egui::Mesh::default();
    mesh.colored_vertex(c,a.lerp_to_gamma(b,0.5).gamma_multiply(alpha));
    for i in 0..=48{
        let ang=TAU*(i as f32/48.);
        let v=vec2(ang.cos(),ang.sin());
        mesh.colored_vertex(c+v*radius,a.lerp_to_gamma(b,(0.5+0.35*(v.x-v.y)).clamp(0.,1.)).gamma_multiply(alpha));
        if i>0{mesh.add_triangle(0,i,i+1);}
    }
    p.add(egui::Shape::mesh(mesh));
    let white=Color::WHITE.gamma_multiply(alpha);
    p.circle_stroke(c,radius,Stroke::new(1.5*z,white.gamma_multiply(0.85)));
    if done{
        p.add(egui::Shape::line(vec![c+vec2(-10.,0.)*z,c+vec2(-3.,7.)*z,c+vec2(11.,-8.)*z],Stroke::new(4.*z,white)));
    }else{
        let glyph=Stroke::new(2.15*z,Color::from_rgb(23,36,40).gamma_multiply(alpha));
        let point=|(x,y)|c+vec2(x,y)*z;
        let line=|xy:&[(f32,f32)]|{p.add(egui::Shape::line(xy.iter().copied().map(point).collect(),glyph));};
        match icon{
            GoalIcon119::Door=>{
                line(&[(-8.,11.),(-8.,-11.),(6.,-11.),(6.,11.),(-8.,11.)]);
                line(&[(-8.,-2.),(6.,-2.)]);
                line(&[(2.,2.),(2.,6.)]);
            }
            GoalIcon119::Fruit=>{
                line(&[(0.,-4.),(-5.,-6.),(-9.,-3.),(-9.,3.),(-5.,9.),(0.,8.),(5.,9.),(9.,3.),(9.,-3.),(5.,-6.),(0.,-4.),(1.,-10.),(6.,-13.)]);
            }
            GoalIcon119::Cup=>{
                line(&[(-8.,-7.),(-6.,10.),(6.,10.),(8.,-7.),(-8.,-7.)]);
                line(&[(-6.,0.),(6.,0.)]);
            }
            GoalIcon119::Blender=>{
                line(&[(-8.,-11.),(8.,-11.),(5.,3.),(-5.,3.),(-8.,-11.)]);
                line(&[(-5.,3.),(-8.,10.),(8.,10.),(5.,3.)]);
                line(&[(-4.,-5.),(4.,-5.)]);
            }
            GoalIcon119::Direction=>{
                p.circle_stroke(c,10.*z,glyph);
                line(&[(-4.,4.),(-2.,-2.),(5.,-5.),(2.,2.),(-4.,4.)]);
            }
        }
    }
    let y=c.y-(label.size().y+extra.y)*0.5;
    lettering113(p,Pos2::new(left,y),label.clone(),z,alpha,ink.dark);
    if let Some(g)=detail{
        p.galley_with_override_text_color(Pos2::new(left,y+label.size().y+z),g,white.gamma_multiply(0.9));
    }
    if let Some(f)=progress{
        let start=Pos2::new(top.x+56.*z,r.bottom()-z);
        let len=r.right()-start.x-28.*z;
        p.line_segment([start,start+vec2(len,0.)],Stroke::new(2.6*z,white.gamma_multiply(0.26)));
        p.line_segment([start,start+vec2(len*f.clamp(0.,1.),0.)],Stroke::new(2.6*z,a.gamma_multiply(alpha)));
    }
    Some(r)
}

/// Render the actual active room crosshair at a logical screen position.
fn crosshair_frame114(p:&egui::Painter,center:Pos2,t:f32,progress:Option<f32>){
    let ctx=p.ctx();
    let t=theme::ease(t);
    // Pixel-sized even if egui is scaled. White outer edge is about
    // 9.8 px idle and 11 px active, with a transparent center at rest.
    let px=1./ctx.pixels_per_point().max(0.75);
    if progress.is_none() && t<0.02{return;}
    let radius=(3.0+3.2*t)*px;
    let width=1.20*px;
    let contour=Stroke::new(width,Color::WHITE);
    p.circle_stroke(center+vec2(0.,0.35)*px,radius,Stroke::new(3.0*px,Color::from_black_alpha(50)));
    p.circle_stroke(center,radius,Stroke::new(2.12*px,Color::from_black_alpha(153)));
    if let Some(value)=progress.filter(|v|v.is_finite()){
        let value=value.clamp(0.,1.);
        p.circle_stroke(center,radius,Stroke::new(width,Color::from_white_alpha(92)));
        if value>=0.998{
            p.circle_stroke(center,radius,contour);
        }else if value>0.003{
            let steps=(24.*value).ceil() as u32;
            let arc=(0..=steps).map(|i|center+direction(TAU*value*i as f32/steps as f32)*radius)
                .collect::<Vec<_>>();
            p.add(egui::Shape::line(arc,contour));
        }
    }else{
        if t>0. {p.circle_filled(center,1.25*px*t,HUD_EDGE110);}
        p.circle_stroke(center,radius,contour);
    }
}

fn words108(ru:&'static str,en:&'static str)->&'static str{if russian(){ru}else{en}}
fn requires_wheel108(action:Action)->bool{matches!(action,Action::Control|Action::Scene(_))}
fn short_action108(obj:Object,a:Action,label:&str)->String{
    use Action::*;
    use Object::*;
    match (obj,a) {
        (BedCabinet,SetPhone)=>words108("Поставить на зарядку","Charge phone").into(),
        (Light(_)|CeilingSwitch|BedsideLamp,On)=>words108("Включить свет","Turn on light").into(),
        (Light(_)|CeilingSwitch|BedsideLamp,Off)=>words108("Выключить свет","Turn off light").into(),
        (BathKit204(0..=6),Inspect)=>label.into(),
        (BathMakeup205,Inspect)=>label.into(),
        (BathDaily203(i @ 0..=2),Inspect)=>{
            let (ru,en)=super::bathdaily203::LABEL[i];words108(ru,en).into()
        },
        (Cookbook,Inspect)=>words108("Открыть книгу","Open cookbook").into(),
        (Lamp,On)=>words108("Включить лампу","Turn on lamp").into(),
        (Lamp,Off)=>words108("Выключить лампу","Turn off lamp").into(),
        (Tower,On)=>words108("Включить компьютер","Turn on computer").into(),
        (Tower,Off)=>words108("Выключить компьютер","Turn off computer").into(),
        (Door(1),On)=>words108("Запереть дверь","Lock bathroom door").into(),
        (Door(1),Off)=>words108("Отпереть дверь","Unlock bathroom door").into(),
        (Bath,Open)=>words108("Поставить полку","Place bath bridge").into(),
        (BathBridge203,Close)=>words108("Убрать полку","Stow bath bridge").into(),
        (Book(0),PlaceGame)=>words108("Взять книгу","Pick up book").into(),
        (Book(0),StoreGame)=>words108("Вернуть книгу","Return book").into(),
        (BathBridge203,StoreGame)=>words108("Положить книгу на полку","Set book on bath bridge").into(),
        (BathService229,Open)=>words108("Открыть лючок","Open service panel").into(),
        (BathService229,Close)=>words108("Закрыть лючок","Close service panel").into(),
        (Door(_),Open)=>words108("Открыть дверь","Open door").into(),
        (Door(_),Close)=>words108("Закрыть дверь","Close door").into(),
        (Window(_),Open)=>words108("Открыть окно","Open window").into(),
        (Window(_),Close)=>words108("Закрыть окно","Close window").into(),
        (Object::Curtain|HallCurtain,Open)=>words108("Открыть шторы","Open curtains").into(),
        (Object::Curtain|HallCurtain,Close)=>words108("Закрыть шторы","Close curtains").into(),
        (Closet|ClosetRight|KitchenCabinet(_),Open)=>words108("Открыть шкаф","Open cabinet").into(),
        (Closet|ClosetRight|KitchenCabinet(_),Close)=>words108("Закрыть шкаф","Close cabinet").into(),
        (Drawer(_)|FreezerTray(_)|WardrobeValet|WardrobeShoe,Open)=>words108("Выдвинуть ящик","Open drawer").into(),
        (Drawer(_)|FreezerTray(_)|WardrobeValet|WardrobeShoe,Close)=>words108("Задвинуть ящик","Close drawer").into(),
        (Fridge(0),Open)=>words108("Открыть морозилку","Open freezer").into(),
        (Fridge(0),Close)=>words108("Закрыть морозилку","Close freezer").into(),
        (Fridge(_),Open)=>words108("Открыть холодильник","Open fridge").into(),
        (Fridge(_),Close)=>words108("Закрыть холодильник","Close fridge").into(),
        (Shower,On)=>words108("Включить душ","Turn on shower").into(),
        (BathCurtain192,Open)=>words108("Открыть шторку","Open shower curtain").into(),
        (BathCurtain192,Close)=>words108("Закрыть шторку","Close shower curtain").into(),
        (VanityTap192,On)=>words108("Открыть кран","Turn on basin tap").into(),
        (VanityTap192,Off)=>words108("Закрыть кран","Turn off basin tap").into(),
        (Shower,Off)=>words108("Выключить душ","Turn off shower").into(),
        (FreePlacement|BeverageSpot(_),SetCup) if label==SetCup.label()=>words108("Поставить напиток","Set drink down").into(),
        (Television,WatchTv)=>words108("Смотреть телевизор","Watch TV").into(),
        (_,a) if requires_wheel108(a)=>format!("{}…",label.trim_end_matches('…')),
        _=>label.to_owned(),
    }
}

// Keep even a dark custom accent legible against the other buttons and the glyph.
fn wheel_accent([r, g, b]: [u8; 3]) -> Color {
    let accent = Color::from_rgb(r, g, b);
    let linear = egui::Rgba::from(accent);
    let luminance = 0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b();
    if luminance >= 0.38 { return accent; }
    let lift = (0.38 - luminance) / (1. - luminance);
    (linear * (1. - lift) + egui::Rgba::WHITE * lift).into()
}

fn sector(p: &egui::Painter, origin: Pos2, angle: f32, span: f32,
          radius: [f32;2], colors:[Color;2]) {
    let mut mesh = egui::Mesh::default();
    let steps = (span*28.).ceil() as u32;
    mesh.reserve_vertices(2 * (steps as usize + 1));
    mesh.reserve_triangles(2 * steps as usize);
    for i in 0..=steps {
        let d = direction(angle+span*(i as f32/steps as f32-0.5));
        for j in 0..2 { mesh.colored_vertex(origin+d*radius[j],colors[j]); }
        if i>0 {
            let k = 2*i;
            mesh.add_triangle(k-2,k-1,k);
            mesh.add_triangle(k,k-1,k+1);
        }
    }
    let rim = (span < TAU).then(|| {
        let inner = mesh.vertices.iter().step_by(2);
        let outer = mesh.vertices.iter().rev().step_by(2);
        let outline = inner.chain(outer).map(|v| v.pos).collect();
        let edge = Color::from_white_alpha(54).gamma_multiply_u8(colors[0].a());
        egui::Shape::closed_line(outline, Stroke::new(1_f32, edge))
    });
    p.add(egui::Shape::mesh(mesh));
    if let Some(rim) = rim { p.add(rim); }
}

// Drawing and pointer selection share the same sectors and the same cancel gap below.
fn pitch(count: usize) -> f32 {
    match count {
        1 => PI,
        2 => PI-0.29,
        _ => TAU / (count + 1) as f32,
    }
}

fn gutter(step: f32) -> f32 { 0.036_f32.min(step * 0.14) }

fn angle(count: usize, i: usize) -> f32 {
    (i as f32 - (count - 1) as f32 * 0.5) * pitch(count)
}

pub(super) fn notches(input:&egui::InputState,delta:f32)->i32 {
    let lines=input.events.iter().filter_map(|e|match e {
        egui::Event::MouseWheel{unit:egui::MouseWheelUnit::Line,delta,..}=>
            Some(if delta.y!=0. {delta.y} else {delta.x}),
        _=>None,
    }).sum::<f32>();
    if lines.abs()>=1. {lines.round().clamp(-24.,24.) as i32} else {delta.signum() as i32}
}

#[derive(Clone)]
struct FadingWorld110 {
    object:Object,
    at:Vec3,
    text:String,
    key:Option<&'static str>,
    alpha:f32,
    lmb:bool,
}

#[derive(Default)]
pub(super) struct Selection {
    opened: f64,
    cursor: Vec2,
    index: Option<usize>,
    changed: f64,
    hover: Option<Object>,
    since: f64,
    fading_world110:Option<FadingWorld110>,
    offers167:Vec<(Choice,String)>,
}

impl Selection {
    fn select(&mut self, next: Option<usize>, now: f64) {
        if next==self.index { return; }
        self.changed = now;
        self.index = next;
    }

    fn reconcile167(&mut self,actions:&[Choice],room:&Room,now:f64,radius:f32)->bool{
        let next:Vec<_>=actions.iter().copied().map(|c|(c,c.label(room).to_owned())).collect();
        if self.offers167.is_empty(){self.offers167=next;return false;}
        if next==self.offers167{return false;}
        let selected=self.index.and_then(|i|self.offers167.get(i));
        let remap=selected.and_then(|c|{
            let mut hit=next.iter().enumerate().filter(|(_,n)|*n==c).map(|(i,_)|i);
            let i=hit.next()?;
            hit.next().is_none().then_some(i)
        });
        self.offers167=next;
        self.select(remap,now);
        self.cursor=remap.map_or(Vec2::ZERO,|i|direction(angle(actions.len(),i))*radius*0.64);
        // Never allow the click/Enter that coincides with a changed offer to
        // execute whatever happens to occupy the old physical wedge.
        true
    }
    fn world_focus108(&mut self,target:Option<Object>,now:f64){
        if self.hover!=target {
            self.hover=target;
            self.since=now;
        }
    }
    fn reset_compact(&mut self){
        self.hover=None;
        self.fading_world110=None;
    }
    fn input(&mut self, input: &egui::InputState, actions: &[Choice], radius: f32, persistent:bool) -> Option<Option<Choice>> {
        let now = input.time;
        let elapsed = now-self.opened;
        if elapsed<=0.001 { return None; }
        let count = actions.len();
        let delta = input.pointer.motion().unwrap_or_else(|| input.pointer.delta());
        if delta.length_sq()>0.01 {
            self.cursor += delta;
            if self.cursor.length()>radius { self.cursor = self.cursor.normalized()*radius; }
            let distance = self.cursor.length()/radius;
            if distance>0.18 {
                let a = self.cursor.x.atan2(-self.cursor.y);
                let step = pitch(count);
                let limit = step * count as f32 * 0.5;
                // Avoid flicker in the narrow gap between two buttons.
                let keep = self.index.is_some_and(|i| i < count
                    && (a - angle(count, i)).abs() < (step + gutter(step)) * 0.5);
                if a.abs() >= limit {
                    self.select(None, now);
                } else if !keep {
                    let index = (((a + limit) / step) as usize).min(count - 1);
                    self.select(Some(index), now);
                }
            } else if distance<0.11 && count>1 {
                self.select(None,now);
            }
        }
        let pressed = |k| input.key_pressed(k);
        let digit = [Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9]
            .iter().take(count).position(|k| pressed(*k));
        let next = if digit.is_some() { digit }
            else if pressed(Key::Home) { Some(0) }
            else if pressed(Key::End) { Some(count-1) }
            else if pressed(Key::ArrowLeft) || pressed(Key::ArrowUp) {
                Some((self.index.unwrap_or(0)+count-1)%count)
            } else if pressed(Key::ArrowRight) || pressed(Key::ArrowDown) {
                Some((self.index.map_or(0,|i| i+1))%count)
            } else if input.raw_scroll_delta.y.abs()>0.1 {
                let steps = -notches(input,input.raw_scroll_delta.y);
                let from = self.index.map_or(if steps>0 {-1} else {0},|i|i as i32);
                Some((from+steps).rem_euclid(count as i32) as usize)
            } else { None };
        if let Some(i) = next {
            self.select(Some(i),now);
            self.cursor = direction(angle(count,i))*radius*0.64;
        }
        let selected = self.index.and_then(|i| actions.get(i)).copied();
        let click = input.pointer.primary_clicked() || pressed(Key::Enter);
        let release = elapsed>=0.21 && input.key_released(Key::E);
        let toggle = super::pressed(input,Key::E);
        // Only a deliberate click or Enter can hand the pointer over to the OS.
        if click { return Some(selected); }
        if selected.is_some_and(|c| c.action == Action::Control) { return None; }
        (digit.is_some() || !persistent && (release || toggle)).then_some(selected)
    }
}

impl Room {
    pub(super) fn open_wheel(&mut self, now: f64) {
        self.interactions.reset_menu();
        let Some(obj) = self.target() else { return };
        let actions = self.wheel_choices254(obj);
        let count = actions.len();
        if count == 0 { return; }
        if obj==Object::Bath && !self.interactions.reserved() {
            let quick=self.water.held.map(Action::TossDuck).or_else(||self.aimed_duck().map(Action::TakeDuck));
            if let Some(choice)=actions.iter().find(|c|Some(c.action)==quick) {
                self.choose(*choice);
                return;
            }
        }
        if count==1 && direct_single167(obj,actions[0]) {
            self.choose(actions[0]);
            return;
        }
        if obj!=Object::Light(3) && matches!(obj,Object::CeilingSwitch|Object::Light(_)|Object::Lamp|Object::BedsideLamp|Object::Tower) {
            if let Some(toggle) = actions.into_iter().find(|c| matches!(c.action,Action::On|Action::Off)) {
                self.choose(toggle);
            }
            return;
        }
        if obj==Object::Resident && !self.interactions.reserved() {
            if self.carry.is_some() {
                self.choose(actions[0]);
                return;
            }
            self.resident.stop_walking();
        }
        self.sound("WheelOpen",self.eye);
        self.wheel = Some(obj);
        // Suggest the last coffee, but still require a deliberate choice.
        // This only changes the coffee wheel at idle, never an ongoing brew.
        let preferred=if obj==Object::Station(super::galley::MACHINE) && self.kitchen.galley.coffee==0. {
            self.kitchen.galley.last_latte.and_then(|latte| {
                let action=if latte {Action::On} else {Action::Inspect};
                actions.iter().position(|c|c.action==action)
            })
        } else {None};
        self.selection = Selection { opened: now, changed: now, index: preferred.or_else(|| (count==1).then_some(0)),
                                     ..Default::default() };
    }

    fn object_title(&self,obj:Object)->String {
        if let Some(title)=self.interactions.title() {return title;}
        if self.seat==Some(obj) {
            if let Some(item)=self.held_item() {
                let name=match item {
                    Object::Mug=>self.mug_title(), Object::Cigarette=>self.kit.title(russian()),
                    _=>item.title().into(),
                };
                return format!("{} · {name}",obj.title());
            }
        }
        match obj {
            Object::Mug=>self.mug_title(),
            Object::Cigarette=>self.kit.title(russian()),
            Object::Kit(0) if self.kit.stubs>0 => format!("{} · {} {}",obj.title(),
                if russian() { "Окурков" } else { "Butts" },self.kit.stubs),
            _=>obj.title().into(),
        }
    }

    pub(super) fn draw_crosshair(&self,p:&egui::Painter,rect:Rect,interactive:bool){
        self.draw_crosshair_progress(p,rect,interactive,None);
    }

    pub(super) fn draw_crosshair_progress(&self,p:&egui::Painter,rect:Rect,interactive:bool,progress:Option<f32>){
        if !self.show_crosshair {return;}
        let ctx=p.ctx();
        let t=ctx.animate_bool_with_time(egui::Id::new("room-crosshair-fill"),interactive,
            ctx.style().animation_time.min(0.105)).clamp(0.,1.);
        crosshair_frame114(p,rect.center(),t,progress);
    }

    /// A screen-space sample; no world target, room interaction or progress is touched.
    pub(in crate::ui) fn interaction_preview114(&self,ui:&egui::Ui,response:&egui::Response){
        let rect=response.rect;
        let p=&ui.painter().with_clip_rect(rect);
        let dark=ui.visuals().dark_mode;
        let (wall,door,panel,edge,metal)=if dark{
            (Color::from_rgb(44,55,58),Color::from_rgb(66,79,80),Color::from_rgb(59,72,73),
             Color::from_rgb(88,104,104),Color::from_rgb(187,178,155))
        }else{
            (Color::from_rgb(203,208,202),Color::from_rgb(224,228,218),Color::from_rgb(215,222,211),
             Color::from_rgb(173,186,174),Color::from_rgb(121,109,85))
        };
        p.rect_filled(rect,8.,wall);

        // The handle is at the true viewport center; the hint is set apart from it.
        let center=rect.center();
        let span=(rect.width()*0.28).min(155.);
        let fit=(rect.height()/174.).min(1.);
        let leaf=Rect::from_min_max(center+vec2(-span,-44.*fit),center+vec2(span,61.*fit));
        p.rect_filled(leaf,5.,door);
        p.rect_stroke(leaf,5.,Stroke::new(1.,edge),egui::StrokeKind::Inside);
        p.rect_stroke(leaf.shrink(7.),3.,Stroke::new(1.,edge),egui::StrokeKind::Inside);
        p.rect_filled(Rect::from_min_max(center+vec2(-13.,-12.),center+vec2(6.,16.)),4.,panel);
        p.line_segment([center+vec2(-8.,0.),center+vec2(9.,0.)],Stroke::new(3.5,metal));

        let ink=palette_for113(self.hint_theme113);
        let z=(f32::from(self.hint_scale112)/100.)*fit;
        let alpha=f32::from(self.hint_alpha112)/100.;
        let now=ui.input(|i|i.time);
        let elapsed=ui.ctx().data_mut(|data|{
            let id=response.id.with("demo114");
            if response.hovered(){
                let start=data.get_temp::<f64>(id).unwrap_or_else(||{
                    data.insert_temp(id,now);now
                });
                now-start
            }else{
                data.remove::<f64>(id);
                0.
            }
        });
        let phase=(elapsed%2.8) as f32;
        let progress=if (0.45..2.35).contains(&phase) {
            Some(((phase-0.45)/1.25).clamp(0.,1.))
        }else{None};
        let done=progress.is_some_and(|v|v>=1.);
        if response.hovered() && (self.show_crosshair || self.show_interaction_objectives || self.show_interaction_hints){
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(32));
        }

        let goal=if self.show_interaction_objectives{
            objective_frame114(p,rect,words108("Возьми фрукты","Grab fruit"),None,
                progress,done,z*0.73,alpha,ink,1.,GoalIcon119::Fruit)
        }else{None};
        if self.show_interaction_hints{
            // Place below the handle even with the goal switched off.
            action_frame114(p,rect,center,words108("Открыть","Open"),
                self.show_interaction_keys.then_some("E"),z,alpha,1.,ink,
                progress.is_some_and(|v|v<1.),ActionLayout115::PreviewBelow(goal));
        }
        if self.show_crosshair{crosshair_frame114(p,center,1.,progress);}
    }

    fn wheel_choices254(&self,obj:Object)->Vec<Choice>{
        let mut a=self.actions(obj);
        if obj==Object::Shower {
            use Action::*;
            a.retain(|c|matches!(c.action,BathOutlet254(_)|BathFlow203|BathHeat203|BathTemp258(_)|Inspect|BathEvening251));
            a.sort_by_key(|c|match c.action{BathOutlet254(i)=>i,BathFlow203=>3,BathHeat203=>4,BathTemp258(false)=>5,BathTemp258(true)=>6,Inspect=>7,_=>8});
        }
        a
    }
    fn prompt_choices(&self,target:Option<Object>)->(Vec<Choice>,Option<Action>){
        let Some(obj)=target else{return (Vec::new(),None);};
        if obj==Object::FreePlacement{
            // target_from_aim only returns FreePlacement after validating the
            // actual landing. Do not call free_choices(), which recasts it.
            use super::free_placement::Held;
            let place=self.free_hand().map(|held|match held{Held::Drink(_)=>Action::SetCup,Held::Dish(_)=>Action::PutMeal});
            return (Vec::new(),place);
        }
        let mut a=self.actions(obj);
        if obj==Object::Shower {a.retain(|c|!matches!(c.action,Action::BathOutlet254(_)|Action::BathTemp258(_)));}
        (a,None)
    }
    fn compact_default(&self,obj:Object,choices:&[Choice])->usize{
        if choices.len()<=1{return 0;}
        use Action::*;
        use Object::*;
        let idx=|a|choices.iter().position(|c|c.action==a);
        let some=|f:fn(Action)->bool|choices.iter().position(|c|f(c.action));
        let safe=|i:&usize| !requires_wheel108(choices[*i].action) && choices[*i].action!=Wait;
        let primary=match obj{
            Object::Curtain|HallCurtain=>idx(self.curtain_quick_action(obj)),
            Door(_)|Fridge(_)|Window(_)|Drawer(_)|Closet|ClosetRight|KitchenCabinet(_)|FreezerTray(_)=>
                some(|a|matches!(a,Open|Close)),
            Shower=>idx(self.mixer_primary254()),
            Light(_)|CeilingSwitch|Lamp|BedsideLamp|Tower=>some(|a|matches!(a,On|Off)),
            Toilet if self.seat.is_none()=>self.aimed_toilet_pad202().and_then(idx).or_else(||idx(Sit)),
            Chair|DiningChair(_)|Beanbag(_) if self.seat.is_none()=>idx(Sit),
            Bath=>self.water.held.map(TossDuck).or_else(||self.aimed_duck().map(TakeDuck)).and_then(idx)
                .or_else(||self.tub_aim254().and_then(idx))
                .or_else(||idx(BathFillStop254))
                .or_else(||idx(Soak)).or_else(||idx(SitRim)),
            Bed=>idx(Rest),
            Monitor(_)=>idx(Browse).or_else(||idx(OpenAniOs)).or_else(||idx(Mirror)),
            Station(super::galley::MACHINE) if self.kitchen.galley.coffee==0.=>
                idx(if self.kitchen.galley.last_latte.unwrap_or(false){On}else{Inspect}),
            _=>None,
        };
        primary.filter(safe).or_else(||{
            let available=choices.iter().map(|c|c.action).collect::<Vec<_>>();
            self.kitchen_direct_action108(obj,&available).and_then(idx).filter(safe)
        }).or_else(||(0..choices.len()).find(safe)).unwrap_or(0)
    }

    // Only ordinary world controls route here. Recipe/prep and remote
    // inspection remain owners of their own input, not hidden choice menus.
    pub(super) fn compact_interaction_input(&mut self,input:&egui::InputState,rect:Rect){
        if self.flight.is_some() || self.task_lamp.dragging || self.bathroom_grab49(){return;}
        let activate=super::pressed(input,Key::E);
        if activate && !input.modifiers.mac_cmd && self.wc_refill254() {
            self.notice(words108("\u{411}\u{430}\u{447}\u{43e}\u{43a} \u{43d}\u{430}\u{43f}\u{43e}\u{43b}\u{43d}\u{44f}\u{435}\u{442}\u{441}\u{44f}","Tank refilling").into());
            return;
        }
        if self.motion.is_some(){return;}
        let legacy=input.modifiers==egui::Modifiers::ALT || input.modifiers==egui::Modifiers::SHIFT;
        if activate && input.modifiers==egui::Modifiers::SHIFT
            && matches!(self.aim(true).0,Some(Object::Curtain|Object::HallCurtain|Object::BathCurtain192)) {
            return; // Do not replace the removed curtain panel with a radial popup.
        }
        if activate && legacy{self.open_wheel(input.time);return;}
        if input.modifiers.alt || input.modifiers.shift || input.modifiers.mac_cmd{return;}
        if !activate{return;}
        let (aim,distance)=self.aim(true);
        let target=self.target_override().unwrap_or_else(||self.target_from_aim(aim,distance));
        let Some(obj)=target else{self.selection.reset_compact();return;};
        if aim.is_some_and(|o|self.apartment.reserved(o)) || self.apartment.reserved(obj){
            self.selection.reset_compact();return;
        }
        if self.carry.is_some() || self.interactions.reserved(){self.open_wheel(input.time);return;}
        if obj==Object::Bath && aim==Some(obj) && self.tub_aim254()==Some(Action::BathDrain203){
            if let Some(reason)=self.tub_reason254(){self.notice(reason.into());return;}
        }
        if self.seat==Some(obj) && aim!=Some(obj) && !(obj==Object::Bath &&
            (self.water.held.is_some() || self.aimed_duck().is_some())){self.open_wheel(input.time);return;}
        if (self.held_item()==Some(obj) && !(obj==Object::Mug && self.seat==Some(Object::Bath))) || self.kitchen.beverages.held.is_some_and(|held|obj==Object::Beverage(held)){
            self.open_wheel(input.time);return;
        }
        let (choices,place)=self.prompt_choices(target);
        if self.wheel_needed111(obj,aim,distance,&choices){self.open_wheel(input.time);return;}
        let index=self.pointed_socket_action109(obj,aim,distance)
            .and_then(|a|choices.iter().position(|c|c.action==a))
            .unwrap_or_else(||self.compact_default(obj,&choices));
        if let Some(place)=place{
            self.interactions.reset_menu();
            self.steps.clear();
            self.kitchen_choice(obj,place);
        }
        else if let Some(&choice)=choices.get(index){
            // Desktop control and scripted scene choices keep the legacy
            // deliberate confirmation path, never an implicit E transfer.
            if requires_wheel108(choice.action){
                self.open_wheel(input.time);
                if choice.action==Action::Control && self.wheel==Some(obj){
                    self.selection.select(Some(index),input.time);
                    self.selection.cursor=direction(angle(choices.len(),index))*65.;
                }
                return;
            }
            self.interactions.reset_menu();
            if obj==Object::Resident && !self.interactions.reserved(){self.resident.stop_walking();}
            self.choose(choice);
        }
    }
    // Specific landing sockets still execute directly; an ambiguous target
    // keeps the original radial and never silently picks a secondary action.
    fn wheel_needed111(&self,obj:Object,aim:Option<Object>,distance:f32,choices:&[Choice])->bool{
        // Stop was originally a deliberate one-choice monitor wheel.
        (matches!(obj,Object::Monitor(_)) && choices.len()==1 && choices[0].action==Action::Stop)
        || choices.len()>1 && self.pointed_socket_action109(obj,aim,distance).is_none()
            && !matches!(obj,Object::CeilingSwitch|Object::Light(_)|Object::Lamp|Object::Tower|
                Object::Curtain|Object::HallCurtain|Object::Shower)
            && !(obj==Object::Bath && (self.water.held.is_some() || self.aimed_duck().is_some()))
            && !(aim==Some(obj) && matches!(obj,Object::Toilet|Object::Door(1)|Object::Shower))
            && !(aim==Some(Object::Bath) && obj==Object::Bath && (choices.iter().any(|c|matches!(c.action,Action::Soak|Action::BathFillStop254))
                || self.tub_aim254().is_some_and(|part|choices.iter().any(|c|c.action==part))))
    }
    fn world_prompt_visible_from108(&self,eye:Vec3,at:Vec3,target:Object)->bool{
        let offset=at-eye;
        let length=offset.length();
        if !length.is_finite() || !(0.085..=4.0).contains(&length){return false;}
        let (hit,depth)=self.aim_along(eye,offset/length,true,length+0.015);
        hit.is_none() || hit==Some(target) || depth+0.045>=length
    }
    pub(super) fn world_prompt_visible108(&self,at:Vec3,target:Object)->bool{
        self.world_prompt_visible_from108(self.eye,at,target)
    }
    fn world_target_anchor108(&self,view_eye:Vec3,obj:Object,aim:Option<Object>,distance:f32)->Option<Vec3>{
        use Object::*;
        if let FreezerTray(i @ 0..=2)=obj {
            let grip=self.kitchen.stock.grip(i);
            let hit=(aim==Some(obj)&&distance.is_finite()&&distance>0.075)
                .then(||self.eye+(self.rotation()*Vec3::NEG_Z)*distance)
                .map(|point|self.kitchen.stock.tray_grab_anchor171(i,point));
            return [Some(grip),hit].into_iter().flatten()
                .find(|&p|self.world_prompt_visible_from108(view_eye,p,obj));
        }
        let semantic=self.drink_prompt_anchor108(obj).or_else(||Some(match obj{
            Door(i)=>self.home.handle(i,self.eye), // choose the same face as the physical ray
            Window(i)=>self.window_grip(i),
            HallCurtain=>self.home.curtain_grip(self.eye.x),
            Closet|ClosetRight|WardrobeValet|WardrobeShoe=>self.wardrobe_grip(obj),
            Drawer(i)=>self.drawer(i),
            Fridge(i)=>self.kitchen.grip(i),
            Microwave(i)=>self.kitchen.microwave.grip(i),
            KitchenCabinet(i)=>self.kitchen.cabinets.grip(i),
            Bath if self.tub_dose258().is_some()=>super::bath::DOSE258[self.tub_dose258().unwrap() as usize].0,
            BathBridge203=>self.bridge_anchor239(),
            VanityDrawer192(_)|VanityTap192|BathCurtain192=>self.bath192_anchor(obj),
            BathLiner204=>self.bath_liner204_anchor().0,
            BathKit204(i @ 0..=6)=>self.bath_kit204_anchor(i).0,
            BathService229=>super::bathservice229::PIN,
            BathMakeup205=>self.makeup205_anchor(),
            BathDaily203(i @ 0..=2)=>super::bathdaily203::TARGET[i].0,
            BathWarmer222=>self.warmer_focus258(),
            BathFan203=>super::bathair203::FAN,
            BathGlass203=>self.bath_air_wipe_hit203()?,
            Lamp=>self.task_lamp.arm().transform_point3(super::lighting::NECK),
            Tower=>super::POWER_BUTTON,
            CeilingSwitch=>super::WALL_SWITCH,
            Light(i)=>super::home::SWITCHES[i].0,
            BedsideLamp=>Self::BEDSIDE_SWITCH115,
            BathTowel204=>self.towel_probe204()?,
            BathHandset205=>super::bathhandset205::DOCK,
            Shower=>self.mixer_point254(),
            Toilet if self.seat.is_none()=>self.wc_hit254()
                .map(|h|self.eye+self.rotation()*Vec3::NEG_Z*h.t)
                .unwrap_or(super::rest::TOILET),
            Chair=>self.chair_pos()+Vec3::Y*0.40+Vec3::Z*0.16,
            DiningChair(i)=>self.dining_position(i)+super::dining::back(i)*0.171+Vec3::Y*0.334,
            Remote if !self.remote.held=>self.remote.home(),
            Phone if !self.phone.held=>self.phone.hit_box().0,
            Book(0)=>self.book_target_half204().0,
            Book(i)=>Self::book_at(i),
            Cookbook=>super::recipe_hud::BOOK_CENTRE + Vec3::Y*0.085,
            Game(i)=>Self::game_at(i,self.game_box==Some(i)),
            Prep=>super::kitchen::BOARD,
            Tea(i)=>super::kitchen::tea_point(i),
            Pan=>super::kitchen::PAN,
            Stove=>super::kitchen::CONTROL,
            Station(i)=>self.kitchen.galley.point(i),
            FreePlacement=>self.free_aim(aim,distance,self.free_hand()?)?.at,
            _=>return None,
        }));
        let hit=(aim==Some(obj) && distance.is_finite() && distance>0.075)
            .then(||self.eye+(self.rotation()*Vec3::NEG_Z)*distance);
        if let Some(at)=semantic{
            // Frequently the semantic center and existing reticle hit are
            // the same small fixture. Only distinct world pins need a trace.
            if hit.is_some_and(|sample|sample.distance_squared(at)<=0.023*0.023)
                || self.world_prompt_visible_from108(view_eye,at,obj){return Some(at);}
            // A blocked explicit handle must not get a fake center prompt.
            return None;
        }
        hit
    }
    fn prompt(&mut self,p:&egui::Painter,rect:Rect,view_eye:Vec3,matrix:Mat4,grip_enabled:bool) {
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_QA_GRIP154").is_some() && p.ctx().input(|i|i.pointer.primary_pressed()) {
            let (obj,depth)=self.aim(true);
            if let Some(Object::Door(i))=obj {
                let hit=self.eye+self.rotation()*Vec3::NEG_Z*depth;let at=self.home.handle(i,self.eye);
                eprintln!("GRIP154_PROJECTION door={i} logic_eye={:?} view_eye={view_eye:?} ray_px={:?} handle_px={:?} reticle_px={:?} handle_on_view_side={:?}",self.eye,world_point108(rect,matrix,hit),world_point108(rect,matrix,at),rect.center(),self.home.handle(i,view_eye));
            }
        }
        if self.drag109_held() {
            self.selection.reset_compact();
            self.draw_crosshair(p,rect,true);
            if self.show_interaction_hints && grip_enabled {
                if let Some((object,at,axis))=self.drag_cue110(){
                    if self.world_prompt_visible_from108(view_eye,at,object){
                        drag_arrow110(p,rect,matrix,at,axis);
                    }
                }
                let line=if self.bathroom_grab49() && !self.show_interaction_keys{
                    words108("Перемещение вручную","Moving by hand")
                }else if self.drag109_moving(){
                    words108("Отпусти ЛКМ — применить · Shift — отменить","Release LMB to apply · Shift to cancel")
                }else{
                    words108("Двигай мышь · Shift — отменить","Move the mouse · Shift to cancel")
                };
                held_guide111(p,rect,39.,line,13.,1.);
            }
            return;
        }
        let hints=self.show_interaction_hints;
        // Bathroom text remains readable with optional shortcut chips disabled.
        let bathroom=self.around_bath() || self.aim(true).0==Some(Object::Door(1));
        let keys=!bathroom || self.show_interaction_keys;
        let objectives=self.show_interaction_objectives;
        let key_for=|key:&'static str|(keys && !key.is_empty()).then_some(key);
        let pill=|at,label:&str,key:&'static str,opacity|{
            let t=hud_fade110(p,p.layer_id().id.with("in-world-special110"),label,0.13);
            let object=(at==blender_anchor113(rect,matrix)).then_some(Object::Appliance(super::appliances::Tool::Blender));
            world_frame110(p,rect,matrix,at,label,key_for(key),opacity*(0.19+0.81*t),t,object)
        };
        if let Some(title)=self.interactions.title().filter(|_|self.interactions.reserved()){
            self.selection.reset_compact();
            if objectives{objective_hint108(p,rect,&title);}
            if hints {held_guide111(p,rect,39.,if !keys{words108("Действие выполняется","Action in progress")}
                else if self.bath_touch(){words108("ЛКМ Погладить · Пробел Отмена","LMB Stroke · Space Cancel")}else{words108("E Действия · Пробел Отмена","E Actions · Space Cancel")},14.,1.);}
            return;
        }
        if self.task_lamp.dragging{
            self.selection.reset_compact();
            if hints && grip_enabled {
                let at=self.task_lamp.grip163();
                let axis=self.task_lamp.cue163.normalized();
                if axis.length_sq()>0.05 && p.ctx().input(|i|i.time<=self.task_lamp.cue_until163 && !i.modifiers.shift)
                    && self.world_prompt_visible_from108(view_eye,at,Object::Lamp) {
                    drag_arrow110(p,rect,matrix,at,axis);
                }
                let line=if !keys {words108("Поверни лампу","Adjust the lamp")}else if p.ctx().input(|i|i.modifiers.shift){
                    words108("Обзор · Отпусти Shift, чтобы повернуть лампу","Look around · Release Shift to adjust the lamp")
                }else{
                    words108("Поверни мышью · Отпусти ЛКМ, чтобы закончить · Shift — обзор",
                        "Move the mouse to adjust · Release LMB to finish · Shift to look around")
                };
                held_guide111(p,rect,39.,line,14.,1.);
            }
            return;
        }
        if self.carry.is_some(){
            self.selection.reset_compact();
            let mut anchored=false;
            if hints && !self.lifting() && self.aiming_at_bed(){
                let bed=super::BED+Vec3::Y*0.24;
                if self.world_prompt_visible_from108(view_eye,bed,Object::Bed){
                    anchored=pill(bed,Action::PutToBed.label(),"E",1.);
                }
            }
            if !self.lifting(){
                let tap=if self.on_shoulder(){words108("ЛКМ  Шлёпнуть","LMB  Slap")}else{""};
                let power=if self.aiming_at_bed(){Action::PutToBed.label()}else{Action::PutDown.label()};
                if hints{
                    let line=if anchored{tap.to_owned()}else if tap.is_empty(){
                        format!("{}{power}",if keys{"E  "}else{""})
                    }else{format!("{}{power} · {tap}",if keys{"E  "}else{""})};
                    if !line.is_empty(){held_guide111(p,rect,39.,&line,13.,1.);}
                }else if objectives{objective_hint108(p,rect,power);}
            }
            return;
        }
        if self.remote.held {
            self.remote.hud(p,rect,self.seat.is_some(),self.remote_view_height());
            if hints && self.seat.is_some() && !self.remote.inspecting(){
                held_guide111(p,rect,35.,words108("Пробел  Встать","Space  Stand up"),13.,1.);
            }
            if self.remote.inspecting(){self.selection.reset_compact();return;}
        }
        let (aim,distance)=self.aim(true);
        if self.blend_first112(aim){
            self.draw_crosshair(p,rect,true);
            if hints{pill(blender_anchor113(rect,matrix),words108("Добавить в блендер","Add to blender"),"E",1.);}
            return;
        }
        if self.cooking108_owns_aim(aim){
            self.selection.reset_compact();
            self.draw_crosshair(p,rect,true);
            return;
        }
        if objectives && !self.manual_blend112(){
            if let Some(line)=self.bar_objective108().or_else(||self.stock_carried_hint108()){
                objective_hint108(p,rect,line);
            }
        }
        let target=self.target_override().unwrap_or_else(||self.target_from_aim(aim,distance));
        let blocked=aim.is_some_and(|obj|self.apartment.reserved(obj)) ||
            target.is_some_and(|obj|self.apartment.reserved(obj));
        let held_card=self.held_card119(p,rect,target,blocked);
        if hints && !blocked && aim==Some(Object::Solid) && self.bath_screen_enabled2()
            && self.around_bath() && (4.92..super::bathscreen2::CENTER.x).contains(&self.eye.x) {
            let dir=self.rotation()*Vec3::NEG_Z;
            let hit=self.eye+dir*distance;
            let pane=super::bathscreen2::CENTER;
            let edge=pane.z+super::bathscreen2::HALF.z;
            let exit=super::vec3(self.eye.x,self.eye.y,edge+0.14);
            if (hit.x-pane.x).abs()<0.012 && (0.78..1.96).contains(&hit.y)
                && (edge-0.20..edge+0.019).contains(&hit.z) && self.walkable(exit) {
                pill(super::vec3(pane.x-0.012,hit.y,edge-0.01),
                    words108("Свободный край стекла","Open edge of glass"),"",1.);
            }
        }
        let mut held_actions_guide148=false;
        let duck_legacy=self.water.ducks && target==Some(Object::Bath) && self.aimed_duck().is_some()
            && !self.apartment.reserved(Object::Bath);
        if self.water.held.is_some() || duck_legacy {
            let (ru,en)=if self.water.held.is_none() {
                ("E    Взять уточку","E    Pick up duck")
            } else if target==Some(Object::Bath) {
                ("ЛКМ    Крякнуть      E    Бросить в ванну","LMB    Quack      E    Toss into bath")
            } else if matches!(target,Some(Object::Door(_))) {
                ("ЛКМ    Крякнуть      E    Дверь","LMB    Quack      E    Door")
            } else {
                ("ЛКМ    Крякнуть      Наведи на ванну для броска","LMB    Quack      Aim at the bath to throw")
            };
            held_guide111(p,rect,39.,if russian(){ru}else{en},14.,1.);
        }

        if hints && !blocked && self.water.handset205.guide254(){
            let guide=if keys{words108("ЛКМ · Вода    Esc · Вернуть","LMB · Water    Esc · Return")}
                else{words108("Можно пустить воду или вернуть лейку","Start the water or dock the handset")};
            held_guide111(p,rect,39.,guide,14.,1.);
        }

        let held_drink=self.kitchen.beverages.held;
        let held=self.held_item().or_else(||held_drink.map(Object::Beverage));
        let duck=target==Some(Object::Bath) && self.water.ducks && self.aimed_duck().is_some();
        let seat_fallback=target.is_some() && target==self.seat && aim!=target
            && self.water.held.is_none() && !duck;
        let book=matches!(aim,Some(Object::Book(1))) && self.airtime==0. && self.seat.is_none() && !self.busy_hand();
        let focus=target.filter(|&obj|!blocked && !seat_fallback && !book && Some(obj)!=held);
        if hints && !blocked && held_card.is_none() && (focus.is_none() || seat_fallback) {
            if let Some(obj)=target.filter(|&o|self.held_item()==Some(o) || Some(o)==self.seat
                || self.kitchen.beverages.held.is_some_and(|held|o==Object::Beverage(held))) {
                if !self.actions(obj).is_empty() && self.kitchen.beverages.held.is_none() {
                    if !seat_fallback || held.is_some()
                        || !matches!(self.seat,Some(Object::Sofa|Object::Bath|Object::Bed)){
                        let line=words108("E  Действия","E  Actions");
                        if self.phone.held{held_actions_guide148=true;}else{held_guide111(p,rect,if self.seat.is_some(){76.}else{39.},line,14.,1.);}
                    }
                }
            }
        }
        if self.phone.held {
            let raise=words108("R  Поднять смартфон","R  Raise phone");
            let band=held_card.map_or(if self.seat.is_some(){76.}else{39.},
                |card|rect.bottom()-card.top()+22.);
            if held_actions_guide148 {
                let actions=words108("E  Действия","E  Actions");
                let combined=format!("{actions}  ·  {raise}");
                let fit=rect.width()>=285. && command_strip121(p,rect,rect.center_bottom()-vec2(0.,band),&combined,14.,680.,35.,1.).is_some();
                if !fit {
                    // Preserve both keys and the lower seat band on genuinely narrow viewports.
                    held_guide111(p,rect,band+40.,raise,14.,1.);
                    held_guide111(p,rect,band,actions,14.,1.);
                }
                #[cfg(feature="room-dev")] if std::env::var_os("OPENANI_ACCEPT_HUD").is_some(){
                    static LOG:std::sync::OnceLock<()> = std::sync::OnceLock::new();
                    LOG.get_or_init(||eprintln!("PHONE148_HUD_COMPOSED R+E layout={} width={:.0} seated={} separate_space={}",if fit{"single"}else{"stacked"},rect.width(),self.seat.is_some(),hints&&self.seat.is_some()));
                }
            }else{
                held_guide111(p,rect,band,raise,14.,1.);
            }
        }
        if hints && !blocked && book {
            if let Some(obj)=aim {
                if let Some(at)=self.world_target_anchor108(view_eye,obj,aim,distance){
                    let line=if keys{words108("Прыжок + E: осмотреть","Jump + E: examine")}
                        else{words108("Осмотреть в прыжке","Examine while jumping")};
                    pill(at,line,"",1.);
                }
            }
        }
        if hints && !blocked && self.seat.is_some() && !self.remote.held {
            let seat_actions=seat_fallback && held.is_none() && !duck
                && self.seat.is_some_and(|seat|!self.actions(seat).is_empty());
            let text=match self.sliding_seat(){
                Some((_,true))=>words108("W  К столу · Пробел  Встать","W  Move in · Space  Stand up"),
                Some((_,false))=>words108("S  Отодвинуться · Пробел  Встать","S  Move back · Space  Stand up"),
                _=>match self.seat{
                    Some(Object::Sofa) if seat_actions && self.recline>0. =>
                        words108("E  Отдых и ТВ · Пробел  Встать","E  Rest and TV · Space  Stand up"),
                    Some(Object::Sofa) if seat_actions =>
                        words108("E  Отдых, плед и ТВ · Пробел  Встать","E  Rest, blanket and TV · Space  Stand up"),
                    Some(Object::Bath) if self.bath_touch() && !self.busy_hand() && seat_actions =>
                        words108("ЛКМ  Погладить · E  Ванна · Пробел  Встать","LMB  Stroke · E  Bath · Space  Stand up"),
                    Some(Object::Bath) if seat_actions =>
                        words108("E  Ванна · Пробел  Встать","E  Bath · Space  Stand up"),
                    Some(Object::Bed) if seat_actions && !self.busy_hand()=>
                        words108("E  Кровать · Пробел  Встать","E  Bed · Space  Stand up"),
                    _=>words108("Пробел  Встать","Space  Stand up"),
                },
            };
            let occupied=self.water.held.is_some() || duck_legacy;
            let text=if !keys && matches!(self.seat,Some(Object::Bath|Object::Toilet)){
                if self.seat==Some(Object::Bath){words108("Можно встать","You can stand up")}
                else{words108("Можно встать","You can stand")}
            }else{text};
            held_guide111(p,rect,if occupied{77.}else{35.},text,13.,1.);
        }
        let gaze=if duck && !blocked{focus}else{gaze_target(focus,aim,self.seat,held)};
        let (choices,place)=if hints || self.show_crosshair{self.prompt_choices(focus)}else{(Vec::new(),None)};
        if let Some(Object::Fridge(i))=focus.filter(|&obj|aim==Some(obj)){
            if choices.iter().any(|c|matches!(c.action,Action::Open|Action::Close)
                && !self.kitchen.clear_swing(i,self.eye,c.action==Action::Open)){
                self.selection.reset_compact();
                self.draw_crosshair(p,rect,false);
                if hints{
                    if let Some(at)=self.world_target_anchor108(view_eye,Object::Fridge(i),aim,distance){
                        local_fridge_notice125(p,rect,matrix,at,Object::Fridge(i));
                    }
                }
                return;
            }
        }
        let refilling=focus==Some(Object::Toilet) && self.aimed_toilet_pad202().is_some() && !self.toilet202.ready();
        let blocked_drain254=focus==Some(Object::Bath) && aim==Some(Object::Bath)
            && self.tub_aim254()==Some(Action::BathDrain203) && self.tub_reason254().is_some();
        let actionable=!refilling && !blocked_drain254 && (place.is_some() || !choices.is_empty());
        self.draw_crosshair(p,rect,reticle_active(gaze,actionable,blocked));
        if hints && !blocked && !actionable {
            if let Some(obj)=focus {
                let note=match obj {
                    Object::Monitor(_) if !self.displays.powered()=>Some(words108("Включи ПК под столом у ящиков","Turn on the PC under the desk by the drawers")),
                    Object::Door(1) if aim==Some(obj) && self.eye.x<3.94 && self.home.privacy203.locked=>
                        Some(words108("Занято","Occupied")),
                    Object::Microwave(i)=>Some(self.microwave_hint(i)),
                    Object::BathKit204(i) if aim==Some(obj)=>self.kit_hint251(i),
                    Object::BathHandset205 if aim==Some(obj) && self.held_item().is_none() && !self.busy_hand()=>
                        Some(words108("Подойди ближе к лейке","Move closer to the handset")),
                    Object::Shower if aim==Some(obj) && (self.busy_hand() || self.hands_full() || self.water.held.is_some())=>
                        Some(if self.water.handset205.active(){words108("Верни лейку","Dock the handset")}
                        else if self.drink.held{words108("Поставь кружку на свободную поверхность","Put the cup on a free surface")}
                        else if self.bath_towel204.player_owns(){words108("Повесь полотенце или положи в корзину","Hang the towel or use the hamper")}
                        else{words108("Сначала освободи руку","Free a hand first")}),
                    Object::Toilet if self.aimed_toilet_pad202().is_some() && !self.toilet202.ready()=>
                        Some(words108("Бачок наполняется","Tank refilling")),
                    Object::Bath if blocked_drain254=>self.tub_reason254(),
                    Object::BathBridge203 if aim==Some(obj)=>self.bridge_block_hint49(),
                    Object::BathCurtain192 if aim==Some(obj) && self.bath_bridge203=>
                        Some(words108("Сначала уберите подставку","Stow the bath tray first")),
                    _=>self.kitchen_block_hint118(obj),
                };
                if let Some(note)=note {
                    if let Some(at)=self.world_target_anchor108(view_eye,obj,aim,distance){pill(at,note,"",1.);}
                }
            }
        }
        if !hints || blocked{
            self.selection.reset_compact();
            return;
        }
        if aim==Some(Object::BathBridge203) {
            let cues=self.bridge_free_cues265(view_eye);
            for (at,label) in cues.into_iter().zip([words108("Книга","Book"),words108("Кружка","Mug")]){
                if let Some(at)=at{pill(at,label,"",0.83);}
            }
        }
        let now=p.ctx().input(|i|i.time);
        let default=focus.map_or(0,|obj|self.pointed_socket_action109(obj,aim,distance)
            .and_then(|a|choices.iter().position(|c|c.action==a))
            .unwrap_or_else(||self.compact_default(obj,&choices)));
        self.selection.world_focus108(focus.filter(|_|actionable),now);
        let selected=default;
        let age=(now-self.selection.since).max(0.) as f32;
        let fade_time=p.ctx().style().animation_time.min(0.13);
        let t=if fade_time>0.{(age/fade_time).clamp(0.,1.)}else{1.};
        let lift=1.-(1.-t).powi(3);
        let fade=0.19+0.81*lift;
        if actionable && age<fade_time {
            p.ctx().request_repaint_after(std::time::Duration::from_millis(16));
        }
        if let Some(obj)=focus.filter(|_|actionable){
            self.selection.fading_world110=None;
            let (action,label)=if let Some(place)=place{
                (place,self.kitchen_label(obj,place).unwrap_or_else(||place.label()))
            }else if let Some(choice)=choices.get(selected){
                let label=if obj==Object::StockLanding && self.kitchen.stock.held.is_some() && choice.action==Action::Inspect{words108("Положить на доску","Place on board")}
                    else{choice.label(self)};
                (choice.action,label)
            }else{return;};
            // The visible handle already identifies the object. Keep the
            // action concise, with full verbs only for ambiguous controls.
            let line=if let Some(caption)=self.appliance_caption146(obj) { caption }
            else if action==Action::SetCup && self.drink.held { words108("Поставить кружку","Set mug down").to_owned() } else if self.wheel_needed111(obj,aim,distance,&choices){
                words108("Действия","Actions").to_owned()
            }else if matches!(obj,Object::Door(_)|Object::Window(_)|Object::Curtain|Object::HallCurtain|
                Object::Closet|Object::ClosetRight|Object::Fridge(_)|Object::Light(_)|Object::CeilingSwitch|Object::Lamp)
                && matches!(action,Action::Open|Action::Close|Action::On|Action::Off)
                {action.label().to_owned()} else{short_action108(obj,action,label)};
            // Power remains E. The old simultaneous manual alternative
            // belongs to this one physical lamp, not to bedside/ceiling switches.
            let line=if obj==Object::Bed && keys && !self.tidy152 && self.bed_access() && !self.resident.resting {
                format!("{}   B · {}",line,words108("Застелить","Make bed"))
            }else{line};
            let line=match (obj,action) {
                (Object::Shower,Action::On|Action::Off)=>{
                    let (goal,live)=self.bath_thermometer232();
                    let temp=match live{
                        Some(t) if t!=goal=>format!("{} {t} → {goal} °C",words108("Сейчас","Now")),
                        _=>format!("{goal} °C"),
                    };
                    let verb=if action==Action::Off{words108("Выключить воду","Water off")}
                        else if !self.quick_shower_outlet203(){words108("Набрать ванну","Fill tub")}
                        else if self.water.mix_pose203()[0]==1.{words108("Включить лейку","Hand shower on")}
                        else{words108("Включить душ","Shower on")};
                    if let Some(level)=self.water.fill_caption265(){format!("{verb} · {level}%")}
                    else{format!("{verb} · {temp}")}
                }
                (Object::BathHandset205,Action::Inspect)=>if self.water.handset205.holding(){words108("Повесить лейку","Dock handset")}else{words108("Взять лейку","Pick up handset")}.to_owned(),
                (Object::Shower,_)=>self.mixer_change_label254(action).unwrap_or(line),
                (Object::Bath,Action::BathDrain203)=>self.water_label203(Action::BathDrain203).map_or(line,str::to_owned),
                (Object::Bath,Action::BathFillStop254)=>
                    format!("{} · {}%",words108("Остановить набор","Stop filling"),self.water.fill_percent251()),
                (Object::Bath,Action::SitRim) if self.seat.is_none()=>
                    words108("Присесть на борт","Sit on tub rim").to_owned(),
                (Object::Bath,Action::Soak) if self.seat==Some(Object::Bath) && self.tub_aim254()==Some(Action::Soak)=>
                    words108("Откинуться на подголовник","Lean back on headrest").to_owned(),
                (Object::Bath,Action::Open) if self.bridge_unblock258()=>
                    words108("Открыть шторку для полки","Open curtain for bath tray").to_owned(),
                (Object::Bath,Action::Soak) if self.seat.is_none()=>
                    words108("Залезть в ванну","Get in tub").to_owned(),
                (Object::VanityTap192,Action::On)=>words108("Открыть кран","Turn tap on").to_owned(),
                (Object::VanityTap192,Action::Off)=>words108("Закрыть кран","Turn tap off").to_owned(),
                _=>line,
            };
            let fresh_grip=grip_enabled && p.ctx().input(|i|self.grip_input_ready154(i) && !i.pointer.primary_down());
            let drag=aim.filter(|&raw|raw==obj && fresh_grip)
                .and_then(|raw|self.drag_hint155(raw,distance));
            let adjust_lamp=fresh_grip && aim==Some(Object::Lamp) && obj==Object::Lamp
                && self.desk_lamp_drag_available117(Some(obj));
            let mut line=line;
            let mut prompt_key=key_for("E");
            if drag.is_some() || adjust_lamp {
                let alt=if adjust_lamp {
                    if keys { words108("Повернуть","Adjust") } else { words108("Повернуть мышью","Drag to adjust") }
                } else if matches!(obj,Object::Drawer(_)|Object::Station(0..=3)|Object::FreezerTray(_)|Object::WardrobeValet|Object::WardrobeShoe|Object::VanityDrawer192(0..=1))
                    && self.grip_closing163(obj) {
                    if keys { words108("Задвинуть","Push in") } else { words108("Задвинуть мышью","Drag to push in") }
                } else if matches!(obj,Object::Fridge(_)|Object::KitchenCabinet(_)|Object::Microwave(0)|Object::Station(4))
                    && self.grip_closing163(obj){
                    words108("Закрыть","Drag closed")
                } else if matches!(obj,Object::Curtain|Object::HallCurtain|Object::BathCurtain192|Object::Window(_)|Object::Closet|Object::ClosetRight){
                    if keys { words108("Сдвинуть","Slide") } else { words108("Сдвинуть мышью","Drag to slide") }
                } else {
                    if keys { words108("Потянуть","Pull") } else { words108("Потянуть мышью","Drag to pull") }
                };
                line=if keys {format!("E · {line}\n{} · {alt}",words108("ЛКМ","LMB"))}
                    else {format!("{line}\n{alt}")};
                prompt_key=None;
            }
            if obj==Object::Resident && aim==Some(obj) && !self.busy_hand() && self.drink.service.is_none()
                && self.resident.rest.is_none_or(|s|!s.bath()){
                line.push_str(if keys{words108(" · ЛКМ: коснуться"," · LMB: touch")}else{words108(" · Коснуться"," · Touch")});
            }
            // Secondary actions must remain discoverable when optional key badges are off.
            if choices.len()>1 && aim==Some(obj) && !self.wheel_needed111(obj,aim,distance,&choices)
                && matches!(obj,Object::Shower|Object::Bath|Object::Toilet|Object::Door(1)|Object::Light(3))
                && !(obj==Object::Bath && (self.water.held.is_some() || self.aimed_duck().is_some())){
                if line.contains('\n'){
                    line.push_str(" · Shift+E");
                }else{
                    line.push_str("\nShift+E · ");
                    line.push_str(if obj==Object::Shower{
                        if rect.width()<630.{words108("Настройки","Settings")}else{words108("Лейка, напор, °C","Outlet, pressure, °C")}
                    }else{words108("Ещё действия","More actions")});
                }
            }
            if let Some(preview)=self.placement_preview109(obj,action,aim,distance){
                // Already targeted by the validated world ray. The footprint
                // lies on the real support plane, not under the crosshair.
                // The room shader paints the destination on the supporting
                // mesh. No screen-space outline that can leak through it.
                world_frame110(p,rect,matrix,preview.at+Vec3::Y*0.078,&line,key_for("E"),fade,lift,None);
            }else if let Some(at)=drag.map(|(at,_)|at).or_else(||self.world_target_anchor108(view_eye,obj,aim,distance)){
                let at=if obj==Object::Appliance(super::appliances::Tool::Blender){blender_anchor113(rect,matrix)}else{at};
                if let Some((grip,axis))=drag.filter(|&(grip,_)|self.world_prompt_visible_from108(view_eye,grip,obj)){
                    grip_marker155(p,rect,matrix,grip,axis,fade,self.show_crosshair);
                }
                // Lamp is free two-axis adjustment, not one prescribed
                // direction. The moving lamp still draws the measured arrow.
                #[cfg(feature="room-dev")]
                if std::env::var_os("OPENANI_QA_GRIP163").is_some(){
                    eprintln!("GRIP163_HOVER kind={:?} directed={} lamp_adjust={adjust_lamp} grip_enabled={grip_enabled}",std::mem::discriminant(&obj),drag.is_some());
                }                if world_frame110(p,rect,matrix,at,&line,prompt_key,fade,lift,Some(obj)){
                    #[cfg(feature="room-dev")]
                    if std::env::var_os("OPENANI_QA_NO_EXTRA_KEYS156").is_some(){
                        let kind=match obj{Object::Door(_)=>"Door",Object::Fridge(_)=>"Fridge",_=>"Other"};
                        eprintln!("HOVER156 extra_keys={} object={kind} key={prompt_key:?} lines={line:?}",self.show_interaction_keys);
                    }
                    self.selection.fading_world110=Some(FadingWorld110{object:obj,at,text:line,key:prompt_key,alpha:fade,lmb:drag.is_some() || adjust_lamp});
                }
            }
        }else if aim==Some(Object::Resident) && !self.busy_hand() && self.drink.service.is_none()
            && self.resident.rest.is_none_or(|s|!s.bath()){
            self.selection.fading_world110=None;
            if let Some(at)=self.world_target_anchor108(view_eye,Object::Resident,aim,distance){
                pill(at,words108("Коснуться","Touch"),words108("ЛКМ","LMB"),0.88);
            }
        }else if let Some(last)=self.selection.fading_world110.as_ref(){
            // Briefly breathe out only while the old world point is still
            // visible and reasonably near the gaze. Never leave an action
            // lingering through a wall or over another actionable object.
            let out=p.ctx().style().animation_time.min(0.075);
            let ray=(last.at-view_eye).normalize_or_zero();
            let near=ray.dot(self.rotation()*Vec3::NEG_Z)>=0.95;
            if !last.lmb && (keys || !last.text.starts_with("E · ")) && out>0. && age<out && near && self.world_prompt_visible_from108(view_eye,last.at,last.object) {
                let fade=(1.-age/out).clamp(0.,1.).powi(2)*last.alpha;
                if world_frame110(p,rect,matrix,last.at,&last.text,if keys{last.key}else{None},fade,1.,Some(last.object)){
                    p.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                }
            }else{
                self.selection.fading_world110=None;
            }
        }
    }

    // Status replaces a generic wheel label. Never draw two prompts at one appliance.
    fn appliance_caption146(&self,obj:Object)->Option<String>{
        use super::galley::{OVEN,MACHINE,KETTLE,HOOD,SINK};
        if self.kitchen.session.is_some() || self.busy_hand(){return None;}
        let g=&self.kitchen.galley;
        let caption=match obj {
            Object::Station(OVEN) if g.oven>=12.=>words108("Готово · Подать","Ready · Serve"),
            Object::Station(OVEN) if g.oven>0. && (g.open[OVEN]||g.slide[OVEN]>0.05)=>
                words108("Пауза · Закрыть дверцу","Paused · Close door"),
            Object::Station(OVEN) if g.oven>0.=>{
                let sec=((12.-g.oven)*g.oven_program.seconds()/12.).ceil().max(1.);
                return Some(if russian(){format!("Духовка · {sec:.0} с")}else{format!("Oven · {sec:.0} s")});
            }
            Object::Station(MACHINE) if g.coffee>=5. && g.latte=>words108("Латте · Выбрать действие","Latte · Options"),
            Object::Station(MACHINE) if g.coffee>=5.=>words108("Выпить эспрессо","Drink espresso"),
            Object::Station(KETTLE) if g.kettle>=4.=>words108("Чайник · Вода нагрета","Kettle · Water ready"),
            Object::Station(HOOD) if g.fan_speed!=0=>return Some(format!("{} · {}",words108("Вытяжка","Hood"),g.fan_speed)),
            Object::Station(SINK) if g.drying>0 && g.dirty==0=>words108("Раковина · Посуда сохнет","Sink · Dishes drying"),
            Object::Microwave(_) => {
                let (ru,en)=self.kitchen.microwave.status144()?;
                words108(ru,en)
            }
            _=>return None,
        };
        Some(caption.to_owned())
    }

    pub(super) fn hud(&mut self,ui:&egui::Ui,rect:Rect,active:bool,grip_enabled:bool,view_eye:Vec3,matrix:Mat4) {
        let p = ui.painter();
        let Some(obj) = self.wheel else {
            if self.holding() && self.show_interaction_objectives && self.show_interaction_keys && !self.recipe_pin_visible110(rect) && ui.input(|i|i.focused){
                ambient_objective115(p,rect,words108("Shift + мышь · Осмотреться","Shift + mouse · Look around"));
            }
            let qa_aim=cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var_os("OPENANI_QA_AIM").is_some();
            if (active || qa_aim) && self.motion.is_none() { self.prompt(p,rect,view_eye,matrix,grip_enabled || qa_aim); }
            else { self.selection.reset_compact(); }
            return;
        };
        let mixer=obj==Object::Shower;
        if mixer && (self.target()!=Some(obj) || ui.input(|i|i.time-self.selection.opened>0.001 && i.modifiers.shift && super::pressed(i,Key::E))){
            self.wheel=None;self.interactions.reset_menu();return;
        }
        let actions = self.wheel_choices254(obj);
        let count = actions.len();
        if count == 0 { self.wheel = None; self.interactions.reset_menu(); return; }
        let now = ui.input(|i| i.time);
        let motion = ui.style().animation_time>0.;
        let style = &self.settings.wheel;
        // Retain a deliberate custom accent. The factory orange becomes aged
        // brass, tying the advanced radial to the small world labels.
        let palette=palette113(p);
        let accent=if style.accent==[255,195,100]{palette.light.lerp_to_gamma(Color::WHITE,0.34)}else{wheel_accent(style.accent)};
        let open = if motion && style.open_ms>0 {
            theme::ease((now-self.selection.opened) as f32*1000./f32::from(style.open_ms))
        } else { 1. };
        let fit = (rect.height()/444.).min(rect.width()/380.);
        let scale = ((rect.height()/540.).min(rect.width()/720.).clamp(0.52,1.18)*style.scale)
            .min(fit).max(0.1)*(0.94+0.06*open);
        let c = rect.center();
        let labels=(2..=5).contains(&count);
        let inner = (if labels {91.}else{99.})*scale;
        let outer = (if labels {174.}else{162.})*scale;
        // Move the selection out while resolving borrowed and scripted choices.
        let mut selection=std::mem::take(&mut self.selection);
        let changed=selection.reconcile167(&actions,self,now,outer);
        self.selection=selection;
        let event = if changed{None}else{ui.input(|input| self.selection.input(input,&actions,outer,mixer))};
        if let Some(result) = event {
            self.wheel = None;
            if let Some(action) = result {
                self.sound("WheelChoose",self.eye);
                let keep=mixer && matches!(action.action,Action::BathOutlet254(_)|Action::BathFlow203|Action::BathHeat203|Action::BathTemp258(_));
                self.choose(action);
                if keep && self.target()==Some(Object::Shower){self.wheel=Some(Object::Shower);}
                if self.wheel.is_some() {
                    self.selection=Selection {opened:now,changed:now,..Default::default()};
                }
            }
            if self.wheel.is_none() {self.interactions.reset_menu();}
            return;
        }
        let selected = self.selection.index.filter(|&i| i < count);
        let lift = if motion && style.slide_ms > 0 && selected.is_some() {
            theme::ease((now - self.selection.changed) as f32 * 1000. / f32::from(style.slide_ms))
        } else { 1. };
        let faded = |color: Color| color.gamma_multiply(open);
        let step = pitch(count);
        let span = step - gutter(step);
        let mid = (outer + inner) * 0.5;
        let base=palette.dark.gamma_multiply(0.94);
        p.rect_filled(rect,0.,faded(Color::from_black_alpha(36)));
        sector(p,c,0.,TAU,[outer,outer+37.*scale],[faded(Color::from_black_alpha(76)),Color::TRANSPARENT]);
        p.circle_filled(c,outer+5.*scale,faded(base));
        p.circle_stroke(c,outer+5.*scale,Stroke::new(0.9,faded(accent.gamma_multiply(0.68))));
        p.circle_filled(c,inner-4.*scale,faded(Color::from_rgb(19,30,37)));
        p.circle_stroke(c,inner-4.*scale,Stroke::new(0.8,faded(accent.gamma_multiply(0.45))));
        for (i,action) in actions.iter().enumerate() {
            let hot=selected==Some(i);
            let active_outlet=mixer && matches!(action.action,Action::BathOutlet254(id) if self.water.mixer203.outlet.id()==id as f32);
            let a=angle(count,i);
            let d=direction(a);
            let light=if hot {0.16+0.08*lift} else {0.};
            let fill=[palette.dark.lerp_to_gamma(accent,light*0.65),
                      palette.dark.lerp_to_gamma(palette.mid,0.34).lerp_to_gamma(accent,light)];
            sector(p,c,a,span,[inner,outer],fill.map(faded));
            if active_outlet {sector(p,c,a,span*0.66,[inner+1.0*scale,inner+4.*scale],[faded(accent);2]);}
            if hot {
                let arc=(span-0.03).max(0.02)*(0.79+0.21*lift);
                sector(p,c,a,arc,[outer-2.25*scale,outer],[faded(accent);2]);
            }
            let pos=c+d*mid;
            let size=((if labels{27.}else{30.}+if hot{3.*lift}else{0.})*scale).min(mid*span*0.72);
            let (icon,turn)=resolved_glyph167(*action,self);
            let ink=faded(if hot {accent} else {WHITE});
            let icon_at=pos-vec2(0.,if labels{11.*scale}else{0.});
            icon.paint_stroked(p,Rect::from_center_size(icon_at,Vec2::splat(size)),Stroke::new((size*0.073).max(1.15),ink),turn);
            let text=sector_text167(*action,self);
            labels175::sector(p,c,i,count,inner,outer,a,span,scale,labels,&text,
                sector_short175(*action),ink,faded(if labels{DIM}else if hot{accent}else{DIM}));
        }
        let title=self.object_title(obj);
        let disk=inner-4.*scale;
        labels175::center(p,c,0,disk,-48.,&title,13.,132.,scale,2,16.,faded(accent));
        p.line_segment([c+vec2(-11.,-26.)*scale,c+vec2(11.,-26.)*scale],Stroke::new(1.5*scale,faded(accent)));
        if let Some(i)=selected {
            let change=if mixer{self.mixer_change_label254(actions[i].action)}else{None};
            labels175::center(p,c,1,disk,2.,change.as_deref().unwrap_or_else(||actions[i].label(self)),19.,166.,scale,3,23.,faded(WHITE));
            let help=if actions[i].action==Action::BathEvening251{
                words108("Вода, ночник и тёплое полотенце","Water, night light and a warm towel")
            }else if self.seat==Some(Object::Bath){
                words108("Пробел · Встать","Space · Stand up")
            }else{words108("ЛКМ  /  Enter","Click  /  Enter")};
            labels175::center(p,c,2,disk,51.,help,12.5,134.,scale,2,13.,faded(DIM));
        } else {
            labels175::center(p,c,1,disk,2.,if russian() {"Выбери действие"} else {"Choose action"},17.,162.,scale,2,23.,faded(WHITE));
            let help=if self.seat==Some(Object::Bath){words108("Пробел · Встать","Space · Stand up")}
                else{words108("Мышь  /  Стрелки","Mouse  /  Arrows")};
            labels175::center(p,c,2,disk,51.,help,12.,135.,scale,2,13.,faded(DIM));
        }
        let footer=if labels{202.}else{191.};
        let cancel=Rect::from_center_size(c+vec2(0.,footer*scale),vec2(252.,27.)*scale);
        enamel_badge110(p,cancel,7.,open,0.60);
        let escape=words108("Стрелки / колесо    Esc","Arrows / scroll    Esc");
        p.text(cancel.center(),Align2::CENTER_CENTER,escape,FontId::proportional(12.*scale),faded(DIM));
    }

    #[cfg(feature="room-dev")]
    pub(super) fn native_wheel167(&mut self,case:&str)->bool{verify167::preview167(self,case)}
    #[cfg(feature="room-dev")]
    pub(super) fn preview_wheel(&mut self,index:usize) {
        self.eye=super::BED+super::vec3(1.1,1.3,0.);
        self.yaw=PI*0.5;
        self.wheel=Some(Object::Bed);
        self.selection.index=Some(index);
        self.selection.changed=-1.;
        self.selection.opened=-1.;
    }
}

#[cfg(feature="room-dev")]
pub(super) fn qa_action_wheel167(){
    static DONE: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    DONE.get_or_init(||{
        let r=Room::default();
        let coffee=Object::Station(super::galley::MACHINE);
        let a=r.actions(coffee);
        if let (Some(&espresso),Some(&latte))=(a.iter().find(|c|c.action==Action::Inspect),a.iter().find(|c|c.action==Action::On)){
            let esp=resolved_glyph167(espresso,&r);
            let lat=resolved_glyph167(latte,&r);
            assert!(esp.0 as u8!=lat.0 as u8 && lat.0!=Icon::Sun && esp.0!=Icon::Inspect);
            let mut s=Selection{index:Some(0),..Default::default()};
            assert!(!s.reconcile167(&[espresso,latte],&r,1.,120.));
            assert!(s.reconcile167(&[latte,espresso],&r,1.05,120.) && s.index==Some(1));
            assert!(s.reconcile167(&[latte],&r,1.1,120.) && s.index.is_none());
            eprintln!("WHEEL167_IDENTITY_OK coffee glyph semantics and changed/reordered offer protection");
        }else{panic!("missing idle coffee options in wheel167 test");}
        verify167::audit167();
        labels175::verify175();
    });
}

#[cfg(feature="room-dev")]
pub(super) fn verify_mixer_hud254() {
    use eframe::egui::{Event,Modifiers,RawInput};
    use super::vec3;
    let mut r=Room::default();r.has_resident=false;
    r.eye=vec3(5.40,1.43,5.239);
    let d=(super::bath::SHOWER_CONTROL-r.eye).normalize();
    r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    let ctx=egui::Context::default();
    let frame=|r:&mut Room,time:f64,key:Key,down:bool,shift:bool,open:bool|{
        let mods=if shift{Modifiers::SHIFT}else{Modifiers::NONE};
        let input=RawInput{time:Some(time),modifiers:mods,events:vec![Event::Key{
            key,physical_key:Some(key),pressed:down,repeat:false,modifiers:mods}],
            screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(540.,420.))),..Default::default()};
        let _=ctx.run(input,|cx|egui::CentralPanel::default().show(cx,|ui|{
            let rect=ui.max_rect();
            if open{ui.input(|i|r.compact_interaction_input(i,rect));}
            let eye=r.eye;
            r.hud(ui,rect,true,false,eye,Mat4::IDENTITY);
        }).inner);
    };
    frame(&mut r,1.,Key::E,true,true,true);
    assert!(r.wheel==Some(Object::Shower),"same Shift+E frame closed mixer");
    frame(&mut r,1.35,Key::E,false,false,false);
    assert!(r.wheel==Some(Object::Shower) && !r.water.shower,"nonchosen release closed or enabled mixer");
    frame(&mut r,1.50,Key::Num3,true,false,false);
    assert!(r.wheel==Some(Object::Shower) && r.water.mixer203.outlet.id()==2. && !r.water.shower);
    frame(&mut r,1.70,Key::Num1,true,false,false);
    assert!(r.wheel==Some(Object::Shower) && r.water.mixer203.outlet.id()==0. && !r.water.shower);
    frame(&mut r,1.92,Key::E,true,true,false);
    assert!(r.wheel.is_none() && !r.water.shower,"second Shift+E failed to close safely");
}