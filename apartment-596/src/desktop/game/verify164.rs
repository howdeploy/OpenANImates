//! Native engine matrix for added LMB targets. No desktop mouse injection.
use super::{Grab,InputState,Object,Room,Vec3,egui,fixture_grip163,wardrobe164,aux164};
use super::super::{Mat4,vec3,wardrobe_controls155::Target};
use egui::{Event,Modifiers,PointerButton,RawInput};
const CASES:&[(Object,&str)]=&[
    (Object::KitchenCabinet(0),"cabinet-sink"),(Object::KitchenCabinet(1),"cabinet-upper-left"),
    (Object::KitchenCabinet(2),"cabinet-upper-right"),(Object::KitchenCabinet(3),"cabinet-range-low"),
    (Object::KitchenCabinet(4),"cabinet-range-upper"),(Object::FreezerTray(0),"freezer-tray-low"),
    (Object::FreezerTray(1),"freezer-tray-middle"),(Object::FreezerTray(2),"freezer-tray-high"),
    (Object::Microwave(0),"microwave-door"),(Object::Station(4),"oven-door"),
    (Object::Closet,"wardrobe-left"),(Object::ClosetRight,"wardrobe-right"),
    (Object::WardrobeValet,"wardrobe-valet"),(Object::WardrobeShoe,"wardrobe-shoe"),
    (Object::WardrobeRail164,"wardrobe-hangers"),(Object::WardrobeBasket164,"wardrobe-basket"),
];
fn click(pressed:bool)->Event{
    Event::PointerButton{pos:egui::pos2(550.,355.),button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}
}
fn frame(ctx:&egui::Context,ev:Vec<Event>,f:impl FnOnce(&InputState)){
    let mut f=Some(f);
    let _=ctx.run(RawInput{events:ev,..Default::default()},|ctx|ctx.input(|i|f.take().unwrap()(i)));
}
fn seed(r:&mut Room,obj:Object,at:f32){
    r.pointer=super::super::control::Mode::Look;
    r.has_resident=false;
    if matches!(obj,Object::FreezerTray(_)){r.kitchen.doors[0]=1.;}
    if matches!(obj,Object::WardrobeValet|Object::WardrobeRail164|Object::WardrobeBasket164){
        r.closet_open=true;r.slide=1.;
    }
    if matches!(obj,Object::WardrobeShoe){r.closet_right_open=true;r.closet_right_slide=1.;}
    r.write164(obj,at,true);
}
fn found(r:&mut Room,obj:Object,initial:f32)->Option<(Vec3,Vec3,Grab)>{
    let jamb=match obj{
        Object::Closet if initial>0.8=>Some(vec3(2.235,1.16,0.709)),
        Object::ClosetRight if initial>0.8=>Some(vec3(2.235,1.16,2.620)),
        _=>None,
    };
    let p0=match obj{
        Object::WardrobeRail164=>vec3(2.489,2.075,0.95),
        Object::WardrobeBasket164=>r.aux_anchor164(obj,vec3(2.306,0.312,0.955)),
        _=>r.drag109_anchor(obj,Vec3::ZERO),
    };
    let facing=if wardrobe164(obj)||aux164(obj){-1.}else{1.};
    for target in [jamb.unwrap_or(p0),p0] {
        for h in [1.58,1.06] {
            for dist in [0.74,0.86,1.00,0.61,0.49,1.13,0.39] {
                for off in [0.,-0.12,0.12,-0.26,0.26,-0.40,0.40,-0.54,0.54] {
                    let e=vec3(target.x+facing*dist,h,target.z+off);
                    r.eye=e;
                    if !r.walkable(e) || !r.drag_can_step163(obj,initial,1.-initial){continue;}
                    let d=(target-e).normalize(); r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
                    let g=if aux164(obj){
                        r.wardrobe_target155().and_then(|(t,p)|r.aux_probe164(t,p)).filter(|g|g.object==obj)
                    }else{
                        let (hit,depth)=r.aim(true);
                        if hit==Some(obj)&&r.target()==Some(obj)&&r.drag_hint118(obj,depth).is_some(){
                            r.drag109_probe118(obj,depth)
                        }else{None}
                    };
                    if let Some(g)=g{return Some((e,target,g));}
                }
            }
        }
    }
    None
}
fn turn(r:&mut Room,g:Grab)->bool{
    let ctx=egui::Context::default();
    frame(&ctx,vec![click(true)],|i|{r.drag109_input(i,egui::Vec2::ZERO);});
    if !r.drag109_held()||r.drag109_moving(){return false;}
    let delta=g.axis*(if g.original<0.5{1.}else{-1.})*(g.span+10.);
    frame(&ctx,vec![Event::MouseMoved(delta)],|i|{r.drag109_input(i,i.pointer.motion().unwrap_or(delta));});
    if !r.drag109_moving(){return false;}
    for _ in 0..80 {r.drag109_update(0.016);r.tick(0.016);}
    frame(&ctx,vec![click(false)],|i|{r.drag109_input(i,egui::Vec2::ZERO);});
    for _ in 0..130 {r.drag109_update(0.016);r.tick(0.016);}
    !r.drag109_held() && (r.drag109_value(g.object)-(1.-g.original)).abs()<0.005
}
/// Fixed ordinary standing rays, including the lower visible part of the
/// top basket with the upper refrigerator door still shut. No searched
/// crouch/camera position and no direct action injection.
fn freezer171(out:&mut String) {
    use std::fmt::Write;
    let look=|r:&mut Room,e:Vec3,p:Vec3|{
        r.eye=e;let d=(p-e).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    };
    let keys=|k:egui::Key|Event::Key{key:k,physical_key:Some(k),pressed:true,repeat:false,modifiers:Modifiers::NONE};
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
    let mut routes=0;
    for (i,x,y) in [(0,-2.31,0.223),(1,-2.31,0.420),(2,-1.78,0.586)] {
        let o=Object::FreezerTray(i);
        for (offset,stance) in [(0.,"front"),(0.15,"oblique")] {
            let e=vec3(x,1.58,3.868+offset);
            let p=vec3(-3.310,y,3.868+offset*0.50);
            for drag in [false,true] {
                let mut r=Room::default();
                seed(&mut r,o,0.);
                r.kitchen.doors[1]=0.; // the opaque upper leaf stays shut
                look(&mut r,e,p);
                let (hit,depth)=r.aim(true);
                if hit!=Some(o) || r.target()!=Some(o) {
                    panic!("FREEZER171 tray={i}:{stance} opaque/occluded ray depth={depth:.3}; solid={} upper={} lower={} no-hit={}",
                        hit==Some(Object::Solid),hit==Some(Object::Fridge(1)),hit==Some(Object::Fridge(0)),hit.is_none());
                }
                let ctx=egui::Context::default();
                if drag {
                    assert!(r.drag_hint155(o,depth).is_some(),"FREEZER171 visible front has no LMB support {i}:{stance}");
                    frame(&ctx,vec![click(true)],|i|{r.drag109_input(i,egui::Vec2::ZERO);});
                    assert!(r.drag109_held());
                    for _ in 0..19 {
                        let d=egui::vec2(0.,5.);
                        frame(&ctx,vec![Event::MouseMoved(d)],|i|{r.drag109_input(i,i.pointer.motion().unwrap_or(d));});
                        r.drag109_update(0.016);r.tick(0.016);
                    }
                    assert!(r.drag109_held() && r.kitchen.stock.slide[i]>0.24);
                    frame(&ctx,vec![click(false)],|i|{r.drag109_input(i,egui::Vec2::ZERO);});
                    for _ in 0..110 {r.drag109_update(0.016);r.tick(0.016);}
                } else {
                    frame(&ctx,vec![keys(egui::Key::E)],|i|r.compact_interaction_input(i,rect));
                    assert!(r.motion.is_some(),"FREEZER171 actual E failed {i}:{stance}");
                    for _ in 0..140 {r.tick(0.016);}
                }
                assert!(r.kitchen.stock.slide[i]>0.99,"FREEZER171 endpoint not reached {i}:{stance}");
                assert!(r.available(Object::FreezerTray((i+1)%3)).is_empty() && r.available(Object::Fridge(0)).is_empty());
                let opened=r.kitchen.stock.grip(i);
                // With the basket out the metal lip, not the glass, is the
                // accessible closing target and contents remain selectable.
                look(&mut r,e,opened);
                assert!(r.target()==Some(o),"open lip close target {i}:{stance}");
                routes+=1;
                let _=writeln!(out,"FREEZER171_ROUTE tray={i} stance={stance} {} PASS",if drag{"LMB"}else{"E"});
            }
            let mut shut=Room::default();
            seed(&mut shut,o,0.);
            shut.kitchen.doors[0]=0.;
            look(&mut shut,e,p);
            assert!(shut.target()!=Some(o) && shut.available(o).is_empty(),"cannot grab through outer door");
        }
    }
    let _=writeln!(out,"FREEZER171_STANDING {routes}/12 E and stepped LMB");
}


pub(super) fn expanded(out:&mut String){
    freezer171(out);
    use std::fmt::Write;
    let mut pass=0;
    for &(obj,name) in CASES {
        assert!(fixture_grip163(obj));
        for at in [0.,1.]{
            let mut r=Room::default();
            seed(&mut r,obj,at);
            if let Some((e,p,g))=found(&mut r,obj,at){
                let ok=turn(&mut r,g);
                pass+=usize::from(ok);
                let _=writeln!(out,"GRIP164_CASE {name} {at:.0}->{:.0} {} actual={:.3}  camera={:.4},{:.4},{:.4},{:.4},{:.4},{:.4}",1.-at,
                    if ok{"PASS"}else{"STALLED"},r.drag109_value(obj),e.x,e.y,e.z,p.x,p.y,p.z);
            }else{let _=writeln!(out,"GRIP164_CASE {name} {at:.0}->{:.0} NO_RAY",1.-at);}
        }
    }
    let mut r=Room::default();
    r.has_resident=false;
    r.kitchen.doors[0]=0.;
    assert!(!r.kitchen_allow164(Object::FreezerTray(1),0.,0.1));
    r.kitchen.doors[0]=1.;r.kitchen.stock.slide[0]=1.;
    assert!(!r.kitchen_allow164(Object::FreezerTray(1),0.,0.1));
    r.closet_right_open=true;r.closet_right_slide=1.;r.wardrobe_shoe_slide=1.;
    assert!(!r.wardrobe_allow164(Object::ClosetRight,1.,0.98));
    assert!(!r.wardrobe_allow164(Object::Closet,0.,0.02));
    r.kitchen.galley.oven=4.;
    assert!(!r.appliance_allow164(Object::Station(4),0.,0.1));
    let _=writeln!(out,"GRIP164_INTERLOCKS_OK freezer cover + single tray; wardrobe track + shoe tray; active oven");
    let _=writeln!(out,"GRIP164_APARTMENT {pass}/{} real LMB open/close outcomes",CASES.len()*2);
}
pub(super) fn camera164(room:&mut Room,mode:&str,aspect:f32)->Option<(Vec3,Mat4)>{
    let want=mode.strip_prefix("164-")?;
    let opened=want.ends_with("-open");
    let key=want.strip_suffix("-open").unwrap_or(want);
    let obj=CASES.iter().find(|e|e.1==key)?.0;
    let at=if opened{1.}else{0.};
    let mut r=Room::default();
    seed(&mut r,obj,at);
    let (eye,p,_)=found(&mut r,obj,at)?;
    seed(room,obj,at);
    let d=(p-eye).normalize();
    room.eye=eye;room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
    eprintln!("CONTROL118_VIEW {mode} real hover at {:.3?}",p.to_array());
    Some((eye,Mat4::perspective_rh_gl(65.89_f32.to_radians(),aspect,0.035,96.)*Mat4::look_to_rh(eye,d,Vec3::Y)))
}
