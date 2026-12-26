//! Real egui E and radial events on authored fixture rays. No render/GPU I/O.
use super::{Action,Mat4,Object,Room,Vec3,vec3};
use eframe::egui::{self,Event,Key,Modifiers,Pos2,RawInput,Rect};

fn tap(r:&mut Room,key:Key,at:f64,radial:bool){
    let ctx=egui::Context::default();
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(1100.,710.));
    let input=RawInput{screen_rect:Some(rect),time:Some(at),events:vec![
        Event::Key{key,physical_key:Some(key),pressed:true,repeat:false,modifiers:Modifiers::NONE}
    ],..Default::default()};
    let _=ctx.run(input,|ctx|if radial{
        let eye=r.eye;
        egui::CentralPanel::default().show(ctx,|ui|r.hud(ui,rect,true,true,eye,Mat4::IDENTITY));
    }else{ctx.input(|i|r.compact_interaction_input(i,rect));});
}
fn look(r:&mut Room,eye:Vec3,at:Vec3){
    r.eye=eye; let d=(at-eye).normalize();
    r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
}
fn aim(r:&mut Room,o:Object,expected:Action){
    let mut points=r.volumes().filter_map(|(obj,p,h)|(obj==o).then_some([p,p+Vec3::Y*h.y*0.55,p-Vec3::Y*h.y*0.35])).flatten().collect::<Vec<_>>();
    // Wardrobe hardware is added by aim() as moving probes, not volumes().
    if matches!(o,Object::Closet|Object::ClosetRight|Object::WardrobeValet|Object::WardrobeShoe){
        let p=r.wardrobe_grip(o);
        points.insert(0,p);
        for z in [0.,-0.09,0.09,-0.15,0.15]{
            look(r,p+vec3(-0.74,1.58-p.y,z),p);
            if r.target()==Some(o) && r.available(o).contains(&expected){return;}
        }
    }
    if o==Object::Shower{
        look(r,vec3(5.305,1.58,5.239),super::bath::SHOWER_CONTROL);
        if r.target()==Some(o) && r.available(o).contains(&expected){return;}
    }
    for at in points {
        for h in [1.58,1.38,1.18] {
            for d in [0.62,0.8,1.,1.22]{
                for i in 0..24 {
                    let a=i as f32*std::f32::consts::TAU/24.;
                    let eye=vec3(at.x+a.cos()*d,h,at.z+a.sin()*d);
                    if !r.walkable(eye){continue;}
                    look(r,eye,at);
                    if r.target()==Some(o) && r.available(o).contains(&expected){return;}
                }
            }
        }
    }
    let label=match o{Object::Chair=>"chair",Object::Sofa=>"sofa",Object::Bed=>"bed",
        Object::Closet=>"wardrobe door",Object::WardrobeValet=>"wardrobe valet",
        Object::Shower=>"shower",_=>"other"};
    panic!("118 home fixture has no authored target: {label}, {}",expected.label());
}
fn activate(r:&mut Room,o:Object,a:Action){
    assert!(r.actions(o).iter().any(|c|c.action==a),"missing {} option",a.label());
    tap(r,Key::E,1.,false);
    if r.wheel==Some(o){
        let i=r.actions(o).iter().position(|c|c.action==a).expect("radial option");
        let keys=[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9];
        tap(r,keys[i],1.8,true);
    }
    assert!(r.wheel.is_none(),"radial selection did not close");
    for _ in 0..420 {r.tick(0.016);}
}
pub(super) fn verify(){
    let mut r=Room::default();
    aim(&mut r,Object::Chair,Action::Sit);
    activate(&mut r,Object::Chair,Action::Sit);
    assert!(r.seat==Some(Object::Chair));
    assert!(r.actions(Object::Chair).iter().any(|c|c.action==Action::Stand));

    let mut r=Room::default();
    aim(&mut r,Object::Sofa,Action::Sit);
    activate(&mut r,Object::Sofa,Action::Sit);
    assert!(r.seat==Some(Object::Sofa));
    for a in [Action::WatchTv,Action::BlanketLap,Action::Stand] {
        assert!(r.actions(Object::Sofa).iter().any(|c|c.action==a));
    }

    let mut r=Room::default();
    look(&mut r,super::BED+vec3(1.07,1.30,0.),super::BED+Vec3::Y*0.26);
    if r.target()!=Some(Object::Bed) {aim(&mut r,Object::Bed,Action::Rest);}
    activate(&mut r,Object::Bed,Action::Rest);
    assert!(r.seat==Some(Object::Bed));
    assert_eq!(r.sleep_fade,0.);

    let mut r=Room::default();
    for (o,a) in [(Object::Closet,Action::Open),(Object::WardrobeValet,Action::Open),(Object::WardrobeValet,Action::Close),(Object::Closet,Action::Close)]{
        aim(&mut r,o,a);activate(&mut r,o,a);
        let open=if o==Object::Closet {r.closet_open}else{r.wardrobe_valet_open};
        assert_eq!(open,a==Action::Open);
    }

    let mut r=Room::default();r.home.open[1]=true;r.home.slide[1]=1.;
    aim(&mut r,Object::Shower,Action::On);
    activate(&mut r,Object::Shower,Action::On);
    assert!(r.water.shower);
    aim(&mut r,Object::Shower,Action::Off);
    activate(&mut r,Object::Shower,Action::Off);
    assert!(!r.water.shower);
    eprintln!("HOME118_RAY_OK chair sofa bed wardrobe valet shower, real E/number input, retained seated actions");
}