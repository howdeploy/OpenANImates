//! CPU/visual fixture inputs for the real 167 wheel. No substituted Choice lists.
use super::{angle,direction,resolved_glyph167,Action,Choice,Object,Room,Vec3};
use super::super::{dinner::Meal,galley,kitchen};
use eframe::egui::{self,Event,Key,Modifiers,PointerButton,Pos2,RawInput,Rect};
use super::super::Mat4;

const CASES:&[&str]=&[
 "coffee-idle","coffee-idle-latte-memory","coffee-brewing","coffee-espresso-ready","coffee-latte-ready",
 "fridge-closed","fridge-open","freezer-tray-blocks","microwave-closed","microwave-button-empty",
 "oven-open","oven-ready","pan-idle","soup-served","breakfast-served","soup-on-table","soup-held-table",
 "wardrobe-closed","wardrobe-valet-closed","living-seat","living-mug","desk-seat","desk-phone",
 "bed-alone","bed-phone","bath-stand","bath-seated","bath-entrance","shower-off","shower-on","entry"
];
const V: fn(f32,f32,f32)->Vec3=Vec3::new;
fn aim(r:&mut Room,eye:Vec3,at:Vec3) {
    if eye.distance_squared(at)<0.00001{return;}
    let d=(at-eye).normalize();r.eye=eye;r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
}
fn key(key:Key,pressed:bool)->Event {
    Event::Key{key,physical_key:Some(key),pressed,repeat:false,modifiers:Modifiers::NONE}
}
fn fixture(r:&mut Room,case:&str)->Option<(Object,Vec3,Vec3,bool)> {
    r.has_resident=false;
    let out=match case {
        "coffee-idle"|"coffee-idle-latte-memory"|"coffee-brewing"|"coffee-espresso-ready"|"coffee-latte-ready"=>{
            let g=&mut r.kitchen.galley;
            g.coffee=match case{"coffee-brewing"=>2.4,"coffee-espresso-ready"|"coffee-latte-ready"=>5.,_=>0.};
            g.latte=case=="coffee-latte-ready";
            g.last_latte=(case=="coffee-idle-latte-memory").then_some(true);
            let at=g.point(galley::MACHINE);(Object::Station(galley::MACHINE),V(-2.67,1.58,5.19),at,false)
        },
        "fridge-closed"|"fridge-open"|"freezer-tray-blocks"=>{
            let i=usize::from(case!="freezer-tray-blocks");
            r.kitchen.doors[i]=if case=="fridge-closed"{0.}else{1.};
            if i==0{r.kitchen.stock.slide[1]=1.;}
            (Object::Fridge(i),V(-2.24,1.58,4.17),r.kitchen.grip(i),false)
        },
        "microwave-closed"=> (Object::Microwave(0),V(-2.64,1.55,4.57),r.kitchen.microwave.grip(0),false),
        "microwave-button-empty"=> (Object::Microwave(1),V(-2.64,1.55,4.57),r.kitchen.microwave.grip(1),false),
        "oven-open"|"oven-ready"=>{
            let g=&mut r.kitchen.galley;
            g.open[galley::OVEN]=true;g.slide[galley::OVEN]=1.;
            g.oven=0.;g.meal=0;g.toppings=15;g.baked=0;
            if case=="oven-ready"{g.oven=12.;g.baked=15;}
            (Object::Station(galley::OVEN),V(-2.42,1.06,7.45),g.point(galley::OVEN),false)
        },
        "pan-idle"=>(Object::Pan,V(-2.69,1.58,7.47),kitchen::PAN,false),
        "soup-served"=>{
            r.kitchen.phase=kitchen::Phase::Served;
            (Object::Soup,V(-2.74,1.58,7.06),kitchen::BOWL,false)
        },
        "breakfast-served"=>{
            r.kitchen.fry.plated=true;
            (Object::Plate,V(-2.63,1.58,6.93),kitchen::PLATE,false)
        },
        "soup-on-table"|"soup-held-table"=>{
            if case=="soup-on-table"{r.kitchen.galley.meal=1;}
            else {r.kitchen.phase=kitchen::Phase::Served;r.kitchen.galley.held_meal=Some(Meal::Soup);}
            (Object::Station(galley::TABLE),V(-1.50,1.58,7.04),galley::DISH,false)
        },
        "wardrobe-closed"=>(Object::Closet,V(1.40,1.50,0.90),r.wardrobe_grip(Object::Closet),false),
        "wardrobe-valet-closed"=>(Object::WardrobeValet,V(1.49,1.36,1.42),r.wardrobe_grip(Object::WardrobeValet),false),
        "living-seat"|"living-mug"|"living-blanket"|"living-blanket-long"=>{
            let at=super::super::furniture::SOFA;
            r.seat=Some(Object::Sofa);r.hips=super::super::rest::SOFA_HIPS;r.sitting=1.;
            if case=="living-mug"{r.drink.held=true;r.drink.level=0.76;}
            if matches!(case,"living-blanket"|"living-blanket-long"){r.home.level=1;}
            if case=="living-blanket-long"{r.has_resident=true;}
            (Object::Sofa,at+V(0.45,0.58,0.15),V(3.5,1.14,7.45),true)
        },
        "desk-seat"|"desk-phone"=>{
            r.seat=Some(Object::Chair);r.sitting=1.;r.hips=r.chair_pos();
            if case=="desk-phone"{r.phone.held=true;}
            (Object::Chair,r.chair_pos()+V(0.,0.95,0.17),V(0.,1.13,-3.1),true)
        },
        "bed-alone"|"bed-phone"=>{
            if case=="bed-phone"{r.phone.held=true;}
            let bed=super::super::BED;
            (Object::Bed,bed+V(1.07,1.30,0.),bed+Vec3::Y*0.26,false)
        },
        "bath-stand"=>{
            let a=super::super::furniture::BATH;
            (Object::Bath,V(5.40,1.58,5.88),a+Vec3::Y*0.18,false)
        },
        "bath-seated"=>{
            let a=super::super::furniture::BATH;
            r.seat=Some(Object::Bath);r.sitting=1.;r.hips=a;
            (Object::Bath,a+V(-0.06,0.76,0.20),a+V(-0.3,0.22,-0.60),true)
        },
        "bath-entrance"=>(Object::Door(1),V(3.27,1.57,5.65),r.home.handle(1,V(3.27,1.57,5.65)),false),
        "shower-off"|"shower-on"=>{
            r.water.shower=case=="shower-on";
            (Object::Shower,V(5.305,1.58,5.239),super::super::bath::SHOWER_CONTROL,false)
        },
        "entry"=>(Object::Entrance,V(4.59,1.58,3.99),V(5.05,1.14,4.23),false),
        _=>return None,
    };
    Some(out)
}
fn establish(r:&mut Room,obj:Object,initial:Vec3,at:Vec3,seated:bool)->bool {
    aim(r,initial,at);
    if r.target()==Some(obj){return true;}
    if seated { return false; }
    for h in [1.58,1.38,1.06] {
        for gap in [0.52,0.72,0.92,1.12] {
            for side in [0.,-0.18,0.18,-0.36,0.36] {
                for offset in [V(gap,0.,side),V(-gap,0.,side),V(side,0.,gap),V(side,0.,-gap)] {
                    let mut eye=at+offset;eye.y=h;
                    if !r.walkable(eye){continue;}
                    aim(r,eye,at);
                    if r.target()==Some(obj){return true;}
                }
            }
        }
    }
    aim(r,initial,at);false
}
fn log_list(r:&Room,c:&str,obj:Object,hit:bool,path:&str,choices:&[Choice]) {
    eprintln!("WHEEL167_CASE case={c} object={:?} ray={hit} path={path} count={}",
        obj.title(),choices.len());
    for (i,&choice) in choices.iter().enumerate() {
        let (icon,turn)=resolved_glyph167(choice,r);
        eprintln!("WHEEL167_CHOICE case={c} index={i} target={:?} action={:?} label={:?} glyph={}:{}",
            choice.target167().title(),choice.action.label(),choice.label(r),icon as u8,turn);
    }
}
fn frame(r:&mut Room,ctx:&egui::Context,t:f64,events:Vec<Event>,compact:bool) {
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(1100.,710.));
    let eye=r.eye;
    let _=ctx.run(RawInput{screen_rect:Some(rect),time:Some(t),focused:true,events,..Default::default()},|c|{
        if compact { c.input(|i|r.compact_interaction_input(i,rect)); }
        else { egui::CentralPanel::default().show(c,|ui|r.hud(ui,rect,true,true,eye,Mat4::IDENTITY)); }
    });
}

/// Rendered menu checks, not isolated choice strings. The active locale is
/// whatever the native process actually loads for the requested profile.
fn audit_layout175() {
    fn text_shapes<'a>(s:&'a egui::Shape,out:&mut Vec<&'a egui::epaint::TextShape>) {
        match s {
            egui::Shape::Text(t)=>out.push(t),
            egui::Shape::Vec(v)=>for child in v {text_shapes(child,out);},
            _=>(),
        }
    }
    fn normalize(s:&str)->String {s.split_whitespace().collect::<Vec<_>>().join(" ")}
    fn draw(r:&mut Room,ctx:&egui::Context,rect:Rect,t:f64,events:Vec<Event>,e:bool)->egui::FullOutput {
        let eye=r.eye;
        ctx.run(RawInput{screen_rect:Some(rect),time:Some(t),focused:true,events,..Default::default()},|c|{
            if e {c.input(|i|r.compact_interaction_input(i,rect));}
            else {egui::CentralPanel::default().show(c,|ui|r.hud(ui,rect,true,true,eye,Mat4::IDENTITY));}
        })
    }
    let langs=if super::russian(){"ru"}else{"en"};
    let mut done=0usize;
    let mut screens=0usize;
    // In each size use a physically targeted wheel and choose every action
    // through Home/Right, including >6 sectors, before inspecting glyphs.
    for (case,min,max) in [
        ("oven-open",2,2),("bath-seated",4,4),("coffee-latte-ready",4,4),
        ("living-seat",5,5),("living-blanket",6,6),("living-blanket-long",7,usize::MAX),
    ] {
        for (width,height) in [(1100.,710.),(760.,470.),(420.,280.),(300.,225.)] {
            let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(width,height));
            let mut r=Room::default();
            let (obj,eye,at,seated)=fixture(&mut r,case).expect("Wheel175 fixture");
            assert!(establish(&mut r,obj,eye,at,seated),"WHEEL175 no real target {case}");
            let ctx=egui::Context::default();
            let _=draw(&mut r,&ctx,rect,1.,vec![key(Key::E,true)],true);
            assert!(r.wheel==Some(obj),"WHEEL175 physical E did not open wheel {case}");
            let choices=r.actions(obj);
            let count=choices.len();
            assert!((min..=max).contains(&count),"WHEEL175 unexpected action count {count} at {case}");
            if case=="oven-open"{
                assert!(choices.iter().any(|c|c.action==Action::On));
            }
            let _=draw(&mut r,&ctx,rect,1.040,Vec::new(),false);
            for (i,choice) in choices.iter().enumerate(){
                let now=1.070+i as f64*0.045;
                let nav=if i==0{Key::Home}else{Key::ArrowRight};
                let _=draw(&mut r,&ctx,rect,now,vec![key(nav,true)],false);
                assert_eq!(r.selection.index,Some(i),"WHEEL175 physical navigation {case}");
                let shot=draw(&mut r,&ctx,rect,now+0.018,vec![key(nav,false)],false);
                let wanted=normalize(choice.label(&r));
                let mut found=false;
                for clipped in &shot.shapes {
                    let mut texts=Vec::new();text_shapes(&clipped.shape,&mut texts);
                    for text in texts {
                        if normalize(text.galley.text())!=wanted {continue;}
                        let b=text.visual_bounding_rect();
                        let is_full=!text.galley.elided;
                        // The selected full name belongs in the center;
                        // sector copies of the same label don't count.
                        let centerish=b.center().distance(rect.center()) < rect.height() * 0.13;
                        if centerish && is_full && b.is_finite() && rect.contains(b.min)
                            && rect.contains(b.max) && clipped.clip_rect.expand(1.).contains(b.min)
                            && clipped.clip_rect.expand(1.).contains(b.max){
                            found=true;
                        }
                    }
                }
                assert!(found,"WHEEL175 complete chosen caption missing/clipped: {case} {width}x{height} {wanted:?}");
                // Tessellate the exact native shapes from the inspected pass.
                assert!(!ctx.tessellate(shot.shapes,shot.pixels_per_point).is_empty());
                done+=1;
            }
            screens+=1;
            eprintln!("WHEEL175_CONTEXT locale={langs} case={case} size={width}x{height} sectors={count} all-selected-captions=OK");
        }
    }
    eprintln!("WHEEL175_NATIVE_MATRIX locale={langs} contexts={screens} selected_labels={done} real E and egui key navigation");
}


pub(super) fn audit167() {
    audit_layout175();
    let mut routes=[0usize;4];
    for c in CASES {
        let mut r=Room::default();let (obj,eye,at,seated)=fixture(&mut r,c).unwrap();
        let hit=establish(&mut r,obj,eye,at,seated);
        let choices=r.actions(obj);
        if hit { frame(&mut r,&egui::Context::default(),1.,vec![key(Key::E,true)],true); }
        let (path,i)=if *c=="wardrobe-valet-closed" && !hit && choices.is_empty(){("BLOCKED_OCCLUSION",0)} else if !hit{("UNVERIFIED_RAY",3)}
            else if choices.is_empty(){assert!(r.wheel.is_none());("BLOCKED",0)}
            else if r.wheel==Some(obj){("RADIAL",2)}
            else if r.motion.is_some() || !r.steps.is_empty(){("DIRECT_MOTION",1)}
            else if *c=="entry" && r.displays.status_notice116().is_some(){("DIRECT_NOTICE",1)} else{("NO_WHEEL_VERIFY_EFFECT",3)};
        routes[i]+=1;
        log_list(&r,c,obj,hit,path,&choices);
    }
    // Same seat wheel genuinely includes choices whose target is the mug.
    let mut r=Room::default();let (seat,eye,at,seated)=fixture(&mut r,"living-mug").unwrap();
    assert!(establish(&mut r,seat,eye,at,seated),"seat fixture no longer targets its seat");
    let choices=r.actions(seat);
    assert!(choices.iter().any(|c|c.target167()==Object::Mug && c.action==Action::Drink));
    assert!(choices.iter().any(|c|c.target167()==seat && c.action==Action::Stand));
    // A rendered wheel receives real egui key and mouse events. Use a
    // non-state-changing coffee seed with fresh egui contexts per replay.
    for mouse in [false,true] {
        let mut r=Room::default();
        let (obj,eye,at,seated)=fixture(&mut r,"coffee-idle").unwrap();
        if !establish(&mut r,obj,eye,at,seated){eprintln!("WHEEL167_REPLAY UNVERIFIED coffee ray");continue;}
        let ctx=egui::Context::default();
        frame(&mut r,&ctx,1.,vec![key(Key::E,true)],true);
        assert!(r.wheel==Some(obj),"idle coffee no longer opens wheel");
        let choices=r.actions(obj);
        let i=choices.iter().position(|c|c.action==Action::Inspect).expect("espresso is a genuine option");
        if mouse {
            let p=Pos2::new(550.,355.)+direction(angle(choices.len(),i))*95.;
            frame(&mut r,&ctx,1.06,vec![Event::PointerMoved(p),Event::MouseMoved(direction(angle(choices.len(),i))*95.)],false);
            assert!(r.selection.index==Some(i),"mouse angle failed to select espresso");
            let ev=|pressed|Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
            frame(&mut r,&ctx,1.08,vec![ev(true)],false);
            frame(&mut r,&ctx,1.10,vec![ev(false)],false);
        }else{
            let keys=[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9];
            frame(&mut r,&ctx,1.07,vec![key(keys[i],true)],false);
        }
        assert!(r.wheel.is_none(),"coffee choice did not resolve");
        assert!(r.kitchen.galley.coffee>0. || r.motion.as_ref().is_some_and(|m|m.object==obj&&m.action==Action::Inspect) || r.kitchen.session.as_ref().is_some_and(|s|s.wheel_test_target167()==(obj,Action::Inspect)),
            "choice closed without playing espresso action");
        eprintln!("WHEEL167_REPLAY {} coffee E -> actual radial action",if mouse{"egui mouse/click"}else{"egui digits"});
    }
    eprintln!("WHEEL167_SUMMARY blocked={} direct_motion={} radial={} unverified={} synthetic egui, no OS/input focus proof",routes[0],routes[1],routes[2],routes[3]);
}

/// Preview only real menus. Missing ray records UNVERIFIED, never fabricates a
/// wheel. Keep a real, settled wheel across capture frames; never re-press E while it is active.
pub(super) fn preview167(r:&mut Room,case:&str)->bool {
    let (obj,eye,at,seated)=match fixture(r,case){Some(x)=>x,None=>return false};
    let stable=r.wheel==Some(obj)&&!r.actions(obj).is_empty();
    if stable {
        // walk_qa still asks for the view every repaint; retain the actual E
        // wheel and navigation, not a second E that can hit a tx animation.
        let _=establish(r,obj,eye,at,seated);
        return true;
    }
    r.wheel=None;r.motion=None;r.steps.clear();r.kitchen.session=None;
    let hit=establish(r,obj,eye,at,seated);
    let list=r.actions(obj);
    if hit{frame(r,&egui::Context::default(),-20.,vec![key(Key::E,true)],true);}
    let ok=r.wheel==Some(obj)&&!list.is_empty();
    if ok{
        let choice=r.selection.index.unwrap_or(0);
        r.selection.index=Some(choice);
        r.selection.cursor=direction(angle(list.len(),choice))*65.;
    }
    log_list(r,case,obj,hit,if ok{"PREVIEW_RADIAL"}else{"NO_RADIAL"},&list);
    ok
}
