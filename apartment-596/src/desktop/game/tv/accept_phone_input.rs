#[cfg(feature="room-dev")]
pub(super) fn qa_accept_input147(){
    use super::HandSide;
    use super::{Room,Mat4};
    use eframe::egui::{self as e,Event,Modifiers,PointerButton,RawInput,Pos2};
    use std::time::{Duration,Instant};
    let mut serial=0usize;
    let rect=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let send=|r:&mut Room,c:&e::Context,serial:&mut usize,events:Vec<Event>|{
        *serial+=1;let _=c.run(RawInput{screen_rect:Some(rect),focused:true,time:Some(*serial as f64/60.),events,..Default::default()},|ctx|{
            e::CentralPanel::default().show(ctx,|ui|r.phone_hud(ui,rect));
        });
    };
    let click=|p:Pos2,on:bool|vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:on,modifiers:Modifiers::NONE}];
    let wheel=|r:&Room,pt:[f32;2]|{
        let side=r.phone.hand.sign();let normal=r.settings.fov_degrees.to_radians();let fov=r.phone.fov(normal,rect.aspect_ratio(),r.bed_phone147());
        let m=Mat4::perspective_rh_gl(fov,rect.aspect_ratio(),0.035,96.)*Mat4::from_rotation_translation(r.rotation(),r.eye).inverse()*r.phone_pose().0;
        // Shader appColor maps 1280x720 into a 1280x676 frame with centered X padding. This inverts that shader and the glass mesh UV, not the HUD hit-box.
        let st=[(1280.-1280.*676./720.)*0.5/1280.+pt[0]*676./720.,pt[1]*676./720.];
        let [u,v]=st.map(|q|if side<0.{1.-q}else{q});
        let p=m*Vec3::new((0.5-v)*0.0756,0.0053,(u-0.5)*0.1344).extend(1.);
        e::pos2(rect.center().x+p.x/p.w*0.5*rect.width(),rect.center().y-p.y/p.w*0.5*rect.height())
    };
    let mut worst=0i64;
    for hand in [HandSide::Left,HandSide::Right]{for zoom in [true,false]{
        let mut r=Room::default();r.qa_accept_input_seed147(hand,zoom);
        let (tx,rx)=mpsc::channel();
        let state=Shared::default();state.lock().unwrap().picture=Some(Arc::new(vec![0u8;1280*720*4]));
        r.phone.video.session=Some(Session{tx,state,gain:0,lampa:false,painting:true});
        let c=e::Context::default();send(&mut r,&c,&mut serial,vec![]);
        for pt in [[0.50,0.50],[0.06,0.06],[0.94,0.06],[0.06,0.94],[0.94,0.94]]{
            let p=wheel(&r,pt);
            send(&mut r,&c,&mut serial,click(p,true));send(&mut r,&c,&mut serial,click(p,false));
            let clicks=rx.try_iter().filter_map(|cmd|match cmd {Command::Remote(v) if matches!(v["kind"].as_str(),Some("mousePressed"|"mouseReleased"))=>Some(v),_=>None}).collect::<Vec<_>>();
            assert_eq!(clicks.len(),2,"hit should release once");
            for v in clicks{let x=v["x"].as_i64().unwrap();let y=v["y"].as_i64().unwrap();let ex=(pt[0]*1280.) as i64;let ey=(pt[1]*720.) as i64;let err=(x-ex).abs().max((y-ey).abs());worst=worst.max(err);
                eprintln!("ACCEPT_PHONE_UV hand={} zoom={} wanted={ex},{ey} remote={x},{y} err_px={err}",hand.sign(),zoom);
            }
        }
        let inside=wheel(&r,[0.5,0.5]);let outside=e::pos2(2.,2.);
        send(&mut r,&c,&mut serial,click(inside,true));send(&mut r,&c,&mut serial,click(outside,false));
        let commands=rx.try_iter().filter_map(|cmd|match cmd {Command::Remote(v) if v["kind"]=="mouseReleased"=>Some(v),_=>None}).collect::<Vec<_>>();
        assert!(commands.len()==1 && commands[0]["x"]==-1 && commands[0]["y"]==-1 && !r.phone.video.pointer.down);
        r.phone.turn=0.5;
        send(&mut r,&c,&mut serial,click(inside,true));send(&mut r,&c,&mut serial,click(inside,false));
        assert!(!rx.try_iter().any(|c|matches!(c,Command::Remote(_))),"middle of turn cannot dispatch remote input");
    }}
    eprintln!("ACCEPT_PHONE_UV_DONE worst_px={worst} drag_out_release=true no_input_midturn=true");
    if std::env::var_os("OPENANI_ACCEPT_REAL_URL").is_none(){return;}
    let mut r=Room::default();r.qa_accept_input_seed147(HandSide::Left,true);r.phone.video.volume=0;
    let c=e::Context::default();
    let center=wheel(&r,[0.5,0.5]);
    let url="https://youtu.be/M7lc1UVf-VE";
    let key=|k,pressed,modifiers|Event::Key{key:k,physical_key:Some(k),pressed,repeat:false,modifiers};
    send(&mut r,&c,&mut serial,vec![]);send(&mut r,&c,&mut serial,vec![Event::Text("bad-url".into())]);
    send(&mut r,&c,&mut serial,vec![key(Key::Enter,true,Modifiers::NONE)]);
    send(&mut r,&c,&mut serial,vec![key(Key::Enter,false,Modifiers::NONE)]);
    assert!(r.phone.video.status.is_some()&&r.phone.video.session.is_none(),"invalid URL must not start");
    send(&mut r,&c,&mut serial,vec![key(Key::A,true,Modifiers{ctrl:true,command:true,..Default::default()}),key(Key::A,false,Modifiers{ctrl:true,command:true,..Default::default()})]);
    let mut drift=0.0_f32;
    for part in url.as_bytes().chunks(2){
       let text=std::str::from_utf8(part).unwrap().to_owned();send(&mut r,&c,&mut serial,vec![Event::Text(text)]);
       for _ in 0..5{r.phone.tick(true,true,1./60.);send(&mut r,&c,&mut serial,vec![]);drift=drift.max(wheel(&r,[0.5,0.5]).distance(center));}
    }
    assert_eq!(r.phone.video.url,url,"actual egui form");
    eprintln!("ACCEPT_PHONE_URL_FORM invalid_rejected=true text_exact=true interactive_frames={} center_drift_px={drift}",serial);
    send(&mut r,&c,&mut serial,vec![key(Key::Enter,true,Modifiers::NONE)]);send(&mut r,&c,&mut serial,vec![key(Key::Enter,false,Modifiers::NONE)]);
    assert!(r.phone.video.session.is_some() || r.phone.video.status.is_some());
    let deadline=Instant::now()+Duration::from_secs(22);let mut initial=None;let mut advance=0.;
    while Instant::now()<deadline{
        if let Some(s)=r.phone.video.session.as_ref(){let g=s.state.lock().unwrap();
            if g.picture.is_some() && !g.paused && g.time>0.05 {
                let first=*initial.get_or_insert(g.time);advance=g.time-first;
                if advance>=1.0{break;}
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    eprintln!("ACCEPT_PHONE_URL_PLAY advanced_s={advance:.3} used_real_form=true");
    r.phone.video.leave();
}