//! Room-dev old desktop/held interaction audit. Local egui input only:
//! no device passthrough, external window capture, audio or web playback.
use super::{vec3, Action, Mat4, Object, Room, Vec3};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};

fn screen()->Rect{Rect::from_min_size(Pos2::ZERO,egui::vec2(1100.,710.))}
fn raw(events:Vec<Event>,modifiers:Modifiers,time:f64)->RawInput{
    RawInput{screen_rect:Some(screen()),events,modifiers,time:Some(time),..Default::default()}
}
fn key(k:Key)->Event{
    Event::Key{key:k,physical_key:Some(k),pressed:true,repeat:false,modifiers:Modifiers::NONE}
}
fn look(r:&mut Room,eye:Vec3,target:Vec3){
    r.eye=eye;
    let d=(target-eye).normalize();
    r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
}
// Find a reachable real ray toward an authored point. The object is never
// injected into the ordinary E dispatcher.
fn aim(r:&mut Room,o:Object,at:Vec3){
    for y in [1.58,1.18,1.06,1.44]{
        for d in [0.72,0.94,1.16,1.35]{
            for i in 0..16{
                let ang=i as f32*std::f32::consts::TAU/16.;
                let p=vec3(at.x+d*ang.cos(),y,at.z+d*ang.sin());
                if !r.walkable(p){continue;}
                look(r,p,at);
                if r.target()==Some(o){return;}
            }
        }
    }
    panic!("digital fixture cannot ray-target authored point {:?}",at);
}
fn point(r:&Room,o:Object)->Vec3{
    r.volumes().find_map(|(obj,c,_)|(obj==o).then_some(c)).expect("digital authored volume")
}
fn tap_e(r:&mut Room){
    let ctx=egui::Context::default();
    let _=ctx.run(raw(vec![key(Key::E)],Modifiers::NONE,1.),|ctx|
        ctx.input(|i|r.compact_interaction_input(i,screen())));
}
fn sector(r:&mut Room,k:Key){
    let ctx=egui::Context::default();
    let _=ctx.run(raw(vec![key(k)],Modifiers::NONE,1.75),|ctx|{
        egui::CentralPanel::default().show(ctx,|ui|{
            let eye=r.eye;
            r.hud(ui,screen(),true,true,eye,Mat4::IDENTITY);
        });
    });
}
fn ticks(r:&mut Room){for _ in 0..260{r.tick(0.016);}}
fn remote_event(r:&mut Room,events:Vec<Event>,modifiers:Modifiers,t:f64,inspect:bool){
    let ctx=egui::Context::default();
    let _=ctx.run(raw(events,modifiers,t),|ctx|ctx.input(|i|r.remote_input(i,screen(),inspect)));
}
fn assert_motion(r:&Room,o:Object,a:Action){
    assert!(r.motion.as_ref().is_some_and(|m|m.object==o && m.action==a),
            "digital contact motion {}",a.label());
}
pub(super) fn verify(){
    let mut pc=Room::default();
    assert!(!pc.displays.powered());
    assert!(pc.available(Object::Monitor(0)).is_empty());
    for expected in [true,false,true]{
        aim(&mut pc,Object::Tower,super::POWER_BUTTON);
        tap_e(&mut pc);ticks(&mut pc);
        assert_eq!(pc.displays.powered(),expected,"physical tower E and timed switch contact");
    }
    let monitor=Object::Monitor(0);
    let monitor_point=point(&pc,monitor);
    aim(&mut pc,monitor,monitor_point);
    tap_e(&mut pc);
    assert!(pc.wheel==Some(monitor));
    assert!(pc.actions(monitor).iter().any(|a|a.action==Action::Mirror));
    assert!(pc.actions(monitor)[0].action==Action::OpenAniOs);
    sector(&mut pc,Key::Num1);
    assert!(pc.displays.local(0),"monitor radial opens local OS, not OS desktop capture");
    aim(&mut pc,monitor,monitor_point);
    tap_e(&mut pc);
    assert!(pc.wheel==Some(monitor));
    assert!(pc.actions(monitor).iter().any(|a|a.action==Action::Stop));
    pc.wheel=None;
    pc.act(monitor,super::actions::Step::plain(Action::Stop),pc.settings.gesture);
    assert!(!pc.displays.local(0));

    let mut desk=Room::default();
    desk.displays.set_role(0,1);
    desk.displays.set_role(1,3);
    assert!(desk.displays.local(0) && desk.displays.clock(1));
    desk.seat=Some(Object::Chair);
    let desk_eye=vec3(0.,1.27,-1.75);
    look(&mut desk,desk_eye,point(&pc,monitor));
    assert!(desk.target()==Some(monitor));
    let look_before=(desk.yaw,desk.pitch);
    let ctx=egui::Context::default();
    let click=Event::PointerButton{pos:screen().center(),button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE};
    let _=ctx.run(raw(vec![click],Modifiers::NONE,1.),|ctx|{
        assert!(ctx.input(|i|desk.desk_click138(i)));
        assert!(desk.system_cursor() && desk.desk_wait_release138);
        assert!(desk.displays.os.picture(super::openani_os::Display::Monitor(0)).is_none());
        desk.exit_monitor(ctx);
    });
    assert!(desk.pointer.looking() && desk.seat==Some(Object::Chair));
    assert_eq!((desk.yaw,desk.pitch),look_before);
    desk.displays.swap_roles();
    assert!(desk.displays.clock(0) && desk.displays.local(1));
    desk.displays.set_role(1,0);
    assert!(!desk.displays.local(1) && desk.displays.clock(0));
    desk.displays.set_private(true);
    desk.displays.set_role(1,2);
    assert_eq!(desk.displays.role(1),0,"privacy must reject capture");
    assert!(!desk.displays.choosing());
    eprintln!("DESK140_OK live hit-test, click withheld, camera and seat restored, role swap, power isolation, privacy");
    let mut book=Room::default();
    let mut found=None;
    'poses: for i in 0..2{
        let o=Object::Book(i);let spine=Room::book_at(i);
        for d in [0.42,0.54,0.68,0.84,1.01,1.18,1.35,1.52,1.68]{
            for z in [0.015,-0.08,0.08,-0.15,0.15,-0.25,0.25,-0.38,0.38,-0.54,0.54]{
                let p=vec3(spine.x+d,1.58,spine.z+z);
                if !book.walkable(p){continue;}
                book.airtime=0.;book.jump_book=None;look(&mut book,p,spine);
                if book.aim(true).0!=Some(o){continue;}
                assert_ne!(book.target()==Some(o),true,"grounded E does not examine the shelf book");
                let ctx=egui::Context::default();
                let _=ctx.run(raw(vec![key(Key::Space)],Modifiers::NONE,1.),|ctx|ctx.input(|input|{
                    assert!(super::pressed(input,Key::Space));
                    book.jump_book=match book.aim(true).0{Some(Object::Book(i))=>Some(i),_=>None};
                    book.airtime=f32::EPSILON;
                }));
                assert_eq!(book.jump_book,Some(i));
                book.airtime=0.27;
                let airborne=p+Vec3::Y*book.jump_height();
                book.eye=airborne;
                // If the rising straight ray hits a shelf/wall, the legacy
                // latch deliberately rejects it. Keep the spine in view by
                // pitching the camera down as a player can.
                if book.target()!=Some(o){look(&mut book,airborne,spine);}
                if book.target()==Some(o){found=Some(o);break 'poses;}
            }
        }
    }
    let o=found.expect("old Jump+E spine targeting at a reachable vault");
    tap_e(&mut book);
    assert_motion(&book,o,Action::ReadBook);

    let mut phone=Room::default();
    assert!(!phone.pointer.phone());
    phone.phone.held=true;
    let ctx=egui::Context::default();
    let _=ctx.run(raw(vec![key(Key::R)],Modifiers::NONE,1.),|ctx|ctx.input(|i|{
        // Same held/R dispatch gate as prepare_view. The actual local phone
        // state machine is exercised; no native Frame/browser is opened.
        if phone.phone.held && super::pressed(i,Key::R){phone.open_phone();}
    }));
    assert!(phone.pointer.phone() && phone.phone.held,"R raises the held phone");
    let media=super::phone::SPOTS.iter().find(|(o,_)|*o==Object::MediaUnit).unwrap().1;
    let mut media_room=Room::default();
    media_room.phone.held=true;
    look(&mut media_room,media+vec3(-0.58,0.57,0.),media+Vec3::Y*0.087);
    assert!(media_room.placements(Object::MediaUnit).any(|a|a==Action::SetPhone));
    assert!(!media_room.placements(Object::MediaUnit).any(|a|a==Action::SetRemote));

    let mut remote=Room::default();remote.remote.held=true;
    let click=Event::PointerButton{pos:screen().center(),button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE};
    let old=remote.remote.strip_state();
    remote_event(&mut remote,vec![Event::PointerMoved(screen().center()),click],Modifiers::NONE,1.,false);
    assert_ne!(old["on"],remote.remote.strip_state()["on"]);
    let wheel=|modifiers|Event::MouseWheel{unit:egui::MouseWheelUnit::Line,delta:egui::vec2(0.,1.),modifiers};
    let old=remote.remote.strip_state();
    remote_event(&mut remote,vec![wheel(Modifiers::NONE)],Modifiers::NONE,2.,false);
    assert_ne!(old["rgb"],remote.remote.strip_state()["rgb"]);
    let old=remote.remote.strip_state();
    remote_event(&mut remote,vec![wheel(Modifiers::SHIFT)],Modifiers::SHIFT,3.,false);
    assert_ne!(old["brightness_percent"],remote.remote.strip_state()["brightness_percent"]);
    remote_event(&mut remote,vec![key(Key::Num1),key(Key::Minus)],Modifiers::NONE,4.,false);
    assert_ne!(old["rgb"],remote.remote.strip_state()["rgb"]);

    for object in [Object::Speaker,Object::Television,Object::Console,Object::Workbench]{
        let mut room=Room::default();
        let at=point(&room,object);
        aim(&mut room,object,at);tap_e(&mut room);
        match object{
            Object::Speaker=>assert!(room.speaker.visible,"E opens local music menu"),
            Object::Television=>assert!(room.tv.visible,"E opens local TV menu"),
            Object::Console=>assert!(room.displays.status_notice116().is_some(),"console inspect status"),
            Object::Workbench=>assert!(room.decor.visible,"E opens atelier"),
            _=>unreachable!(),
        }
    }

    let mut game=Room::default();
    let o=Object::Game(2);
    aim(&mut game,o,Room::game_at(2,false));tap_e(&mut game);
    assert_motion(&game,o,Action::PlaceGame);
    ticks(&mut game);assert_eq!(game.game_box,Some(2));
    aim(&mut game,o,Room::game_at(2,true));tap_e(&mut game);
    assert!(game.wheel==Some(o));
    assert!(game.actions(o).iter().any(|a|a.action==Action::Unfold));
    sector(&mut game,Key::Num1);
    ticks(&mut game);
    assert!(game.chess.choices().contains(&Action::PlayChess),"chess unfolds from actual E/radial; resident match not simulated");

    let mut kit=Room::default();
    kit.kit.out=[true;3];
    let pack=Object::Kit(2);let at=kit.kit_at(2,true);
    aim(&mut kit,pack,at);tap_e(&mut kit);
    assert!(kit.wheel==Some(pack));
    assert!(kit.actions(pack)[0].action==Action::TakeStick);
    sector(&mut kit,Key::Num1);ticks(&mut kit);
    assert!(kit.kit.in_hand() && kit.kit.needs_flame());
    let lighter=Object::Kit(1);let at=kit.kit_at(1,true);
    aim(&mut kit,lighter,at);tap_e(&mut kit);
    assert_motion(&kit,lighter,Action::Ignite);
    ticks(&mut kit);
    assert!(!kit.kit.needs_flame() && kit.kit.in_hand());

    eprintln!("DIGITAL118_OK tower/monitor ray & radial, jump+E book, phone R local handler, media phone socket, RGB LMB/wheel/shift, speaker/TV/console/workbench, game/chess and kit");
}

pub(super) fn verify_media179(){
    for object in [Object::Speaker,Object::Television,Object::Console]{
        let mut room=Room::default();
        let at=point(&room,object);
        aim(&mut room,object,at);tap_e(&mut room);
        match object{
            Object::Speaker=>assert!(room.speaker.visible),
            Object::Television=>assert!(room.tv.visible),
            Object::Console=>assert!(room.displays.status_notice116().is_some()),
            _=>unreachable!()
        }
    }
    for id in [0,1,8,9] {
        let mut room=Room::default();
        room.kitchen.stock.held=Some(id);
        assert!(room.stock_board_preview109().is_some());
        assert!(room.stock_choices(Object::StockLanding).contains(&Action::Inspect));
        room.stock_commit(Object::StockLanding,Action::Inspect);
        assert!(room.kitchen.stock.held.is_none() && room.kitchen.stock.board_busy());
    }
    eprintln!("MEDIA179_NATIVE_OK three actual E rays; BOARD179_STOCK_4_OK");
}
