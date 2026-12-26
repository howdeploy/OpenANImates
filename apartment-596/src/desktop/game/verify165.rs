//! Real input/release regressions. No desktop cursor injection.
use super::{Grab,InputState,Object,Room,Vec3,egui};
use egui::{Event,Key,Modifiers,PointerButton,RawInput,Vec2};
fn button(pressed:bool)->Event{
    Event::PointerButton{pos:egui::pos2(550.,355.),button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}
}
fn key(key:Key,pressed:bool)->Event{Event::Key{key,physical_key:Some(key),pressed,repeat:false,modifiers:Modifiers::NONE}}
fn input(ctx:&egui::Context,r:&mut Room,events:Vec<Event>){
    let _=ctx.run(RawInput{events,..Default::default()},|ctx|ctx.input(|i:&InputState|{
        let raw=i.pointer.motion().unwrap_or(egui::Vec2::ZERO);
        r.drag109_input(i,raw);
    }));
}
fn ticks(r:&mut Room,n:usize){for _ in 0..n{r.drag109_update(0.016);r.tick(0.016);r.home.tick_doors(0.016);}}
fn look(r:&mut Room,eye:Vec3,point:Vec3){
    r.eye=eye;
    let d=(point-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
}
fn cabinet(i:usize,eye:Vec3)->(Room,Grab){
    let mut r=Room::default();r.has_resident=false;
    let o=Object::KitchenCabinet(i);
    let at=r.kitchen_grip164(o);look(&mut r,eye,at);
    let g=r.drag109_candidate().expect("actual cabinet ray capture");
    assert!(g.object==o);
    (r,g)
}
fn curtain()->(Room,Grab){
    let mut r=Room::default();r.has_resident=false;
    let o=Object::Curtain;
    for h in [1.58,1.06] { for d in [1.08,0.65,0.78,0.92,0.47,0.55,0.40] {
        if super::qa_pose118(&mut r,o,-1.,d,0.,h).is_some(){
            if let Some(g)=r.drag109_candidate().filter(|g|g.object==o){return (r,g);}
        }
    }}
    panic!("real curtain ray")
}
pub(super) fn intermittent(out:&mut String){
    use std::fmt::Write;
    // A real straight-on upper cabinet with the initial chevrons down.
    // 164 reprojected per frame and reversed this trajectory near its hinge.
    let (mut r,g)=cabinet(4,Vec3::new(-2.508,1.58,7.898));
    let ctx=egui::Context::default();
    input(&ctx,&mut r,vec![button(true)]);
    let mut last=0.;
    let mut reversal_was_possible=false;
    for _ in 0..36 {
        let before=r.drag109_value(g.object);
        if before>0.005 && before<0.35 {
            reversal_was_possible |= r.kitchen_axis164(g.object).dot(g.axis)< -0.2;
        }
        input(&ctx,&mut r,vec![Event::MouseMoved(g.axis*4.5)]);
        ticks(&mut r,1);
        let now=r.drag109_value(g.object);
        assert!(now+0.001>=last,"cabinet regressed {last}->{now}");
        last=now;
    }
    assert!(reversal_was_possible && r.drag109_moving() && last>0.86,"actual cabinet incremental progress {last}");
    input(&ctx,&mut r,vec![button(false)]);ticks(&mut r,100);
    assert!(r.drag109_value(g.object)>0.99);
    let _=writeln!(out,"GRIP165_INCREMENTAL_OK 36 small native mouse deltas; legacy tangent reverses, 165 opens");
    // New press before the preceding settle has finished, on the same grip.
    let (mut r,g)=cabinet(0,Vec3::new(-2.477,1.58,5.83));
    let c=egui::Context::default();
    input(&c,&mut r,vec![button(true)]);
    input(&c,&mut r,vec![Event::MouseMoved(g.axis*46.)]);ticks(&mut r,1);
    input(&c,&mut r,vec![button(false)]);
    assert!(r.drag109.grab.is_some_and(|g|!g.held));
    let eye=r.eye;let at=r.kitchen_grip164(g.object);look(&mut r,eye,at);
    input(&c,&mut r,vec![button(true)]);
    assert!(r.drag109_held(),"repress during settle must not disappear");
    let _=writeln!(out,"GRIP165_RETRY_OK new press accepted while previous grip settles");
    // Motion and button release arrive in the same frame. A stationary click
    // stays inert; a clear short command commits even before visible easing.
    let (mut r,g)=cabinet(0,Vec3::new(-2.477,1.58,5.83));
    let c=egui::Context::default();
    input(&c,&mut r,vec![button(true),button(false)]);ticks(&mut r,6);
    assert!(r.drag109_value(g.object)<0.001);
    input(&c,&mut r,vec![button(true)]);
    input(&c,&mut r,vec![Event::MouseMoved(g.axis*43.),button(false)]);
    ticks(&mut r,100);
    assert!(r.drag109_value(g.object)>0.99,"release-frame stroke lost");
    let _=writeln!(out,"GRIP165_RELEASE_OK click inert; strong last-frame motion retained without waiting for easing");
    // Same-target press while ending a walk/crouched look. Buffer does not
    // capture anything else if the ray is moved away.
    let (mut r,g)=curtain();
    let c=egui::Context::default();
    input(&c,&mut r,vec![key(Key::W,true),button(true)]);
    assert!(!r.drag109_held());
    input(&c,&mut r,vec![key(Key::W,false),Event::MouseMoved(g.axis*23.)]);
    assert!(r.drag109_moving() && r.drag109.grab.is_some_and(|g|g.object==Object::Curtain));
    ticks(&mut r,3);
    assert!(r.curtain>0.04);
    input(&c,&mut r,vec![button(false)]);ticks(&mut r,90);
    assert!(r.curtain>0.06 && r.curtain<0.70);
    let (mut r,_)=curtain();
    let c=egui::Context::default();
    input(&c,&mut r,vec![key(Key::W,true),button(true)]);
    r.yaw+=1.;
    input(&c,&mut r,vec![key(Key::W,false),Event::MouseMoved(Vec2::new(35.,0.))]);
    assert!(!r.drag109_held());
    let _=writeln!(out,"GRIP165_APPROACH_OK held press survives walking key release only on same actual curtain; no wall-to-handle capture");
}
