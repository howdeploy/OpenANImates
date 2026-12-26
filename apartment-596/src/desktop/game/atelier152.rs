pub(super) fn qa_atelier_persist147() {
    let Ok(phase)=std::env::var("OPENANI_ATELIER_PHASE147") else{return;};
    let Some(out)=std::env::var_os("OPENANI_VISUAL_QA_OUT") else{return;};
    let path=&std::path::Path::new(&out).join("atelier152-test.json");
    let mut room=Room::default();
    let mut profile=crate::profile::Profile::default();
    if phase=="write" {
        room.set_decor(profile.decor);
        room.decor.open();
        room.decor.draft.bedroom_furniture=[2,1,0];
        room.decor.apply();
        assert_eq!(room.decor_settings().bedroom_furniture,[2,1,0]);
        room.decor.open();room.decor.draft.bedroom_furniture=[0,0,2];room.decor.cancel();
        assert_eq!(room.decor_settings().bedroom_furniture,[2,1,0]);
        profile.decor=room.decor_settings();
        profile.save(path).expect("QA isolation: write profile");
        eprintln!("ATELIER147_PROFILE_DISK_WRITE_OK pid={} apply=210 cancel=002 persisted=210",std::process::id());
    } else if phase=="read" {
        let profile=crate::profile::Profile::load(path).expect("read real QA-only profile");
        room.set_decor(profile.decor);room.decor.open();
        assert_eq!(room.decor.current().bedroom_furniture,[2,1,0]);
        let mask=super::furniture::choices(room.decor.current());
        assert_eq!(mask & 511,(1<<2)|(1<<4)|(1<<6));
        eprintln!("ATELIER147_PROFILE_DISK_READ_OK pid={} restored=210 draw_mask={} ",std::process::id(),mask&511);
    } else {panic!("unexpected OPENANI_ATELIER_PHASE147");}
}
pub(super) fn qa_atelier_ui147() {
    if std::env::var_os("OPENANI_ATELIER_UI147").is_none(){return;}
    use egui::{Context,Event,Modifiers,PointerButton,Pos2,RawInput};
    fn frame(decor:&mut Decor,ctx:&Context,screen:Rect,events:Vec<Event>,t:&mut f64) {
        *t+=1./60.;
        let raw=RawInput{screen_rect:Some(screen),time:Some(*t),events,focused:true,..Default::default()};
        let _=ctx.run(raw,|ctx|{egui::CentralPanel::default().show(ctx,|ui|{if decor.visible{decor.panel(ui,screen,true);}});});
    }
    fn click(decor:&mut Decor,ctx:&Context,s:Rect,x:f32,y:f32,t:&mut f64){
        let k=scale(s);let origin=s.right_center()-vec2((344.+20.)*k,615.*0.5*k);
        let p=origin+vec2(x,y)*k;
        frame(decor,ctx,s,vec![Event::PointerMoved(p)],t);
        for pressed in [true,false]{
            frame(decor,ctx,s,vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}],t);
        }
    }
    fn begin(d:&mut Decor,c:&Context,s:Rect,t:&mut f64) {
        d.open();frame(d,c,s,vec![],t);frame(d,c,s,vec![],t);
        click(d,c,s,70.,75.,t);assert_eq!(d.room,0,"Bedroom button");
        click(d,c,s,285.,176.,t);assert_eq!(d.tab,3,"Models tab");
    }
    let ctx=Context::default();let s=Rect::from_min_size(Pos2::ZERO,vec2(1000.,700.));
    let mut room=Room::default();room.set_decor(DecorSettings::default());let mut t=0.;
    begin(&mut room.decor,&ctx,s,&mut t);
    click(&mut room.decor,&ctx,s,258.,271.,&mut t);click(&mut room.decor,&ctx,s,164.,371.,&mut t);
    assert_eq!(room.decor.current().bedroom_furniture,[2,1,0]);
    click(&mut room.decor,&ctx,s,230.,575.,&mut t);
    assert!(!room.decor.visible);assert_eq!(room.decor_settings().bedroom_furniture,[2,1,0]);
    for escape in [false,true] {
       begin(&mut room.decor,&ctx,s,&mut t);click(&mut room.decor,&ctx,s,50.,271.,&mut t);
       assert_eq!(room.decor.current().bedroom_furniture,[0,1,0]);
       if escape{
           frame(&mut room.decor,&ctx,s,vec![Event::Key{key:Key::Escape,physical_key:Some(Key::Escape),pressed:true,repeat:false,modifiers:Modifiers::NONE}],&mut t);
       }else{click(&mut room.decor,&ctx,s,71.,575.,&mut t);}
       assert!(!room.decor.visible);assert_eq!(room.decor_settings().bedroom_furniture,[2,1,0]);
    }
    eprintln!("ATELIER147_EGUI_UI_OK bedroom>models>2,1,0>apply; original draft>cancel; original draft>Esc");
}