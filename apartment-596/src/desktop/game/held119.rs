//! Held-item cards share the room palette while preserving dedicated controls.
use super::*;

#[derive(Copy,Clone)]
struct Key119(&'static str,&'static str);

fn card119(p:&egui::Painter,rect:Rect,base:f32,title:&str,keys:&[Key119])->Option<Rect>{
    if rect.width()<170. || rect.height()<126. || title.is_empty(){return None;}
    let (z,opacity)=dimensions113(p,rect);
    let z=z.clamp(0.76,1.44);
    let opacity=opacity.max(0.76);
    let t=palette113(p);
    let dark=t.dark.gamma_multiply(opacity);
    let ink=Color::WHITE.gamma_multiply(opacity);
    let accent=t.light.lerp_to_gamma(Color::WHITE,0.35);
    let width=(rect.width()-31.).min(460.*z);
    let mut title_job=egui::text::LayoutJob::simple(title.to_owned(),room_face(p,16.*z),ink,width-21.*z);
    title_job.wrap.max_rows=2;
    let title=p.layout_job(title_job);
    let badges=keys.iter().map(|k|{
        let key=p.layout_no_wrap(k.0.into(),room_face(p,11.5*z),t.dark);
        let text=p.layout(k.1.into(),FontId::proportional(13.*z),ink,width-key.size().x-36.*z);
        (key,text)
    }).collect::<Vec<_>>();
    let mut rows=vec![(0.,0.)];
    let mut labels=Vec::new();
    for (key,text) in badges{
        let w=key.size().x+text.size().x+16.*z;
        let h=(key.size().y.max(text.size().y)+5.*z).max(22.*z);
        let (x,_)=*rows.last()?;
        if x>0. && x+w>width-21.*z{rows.push((0.,0.));}
        let i=rows.len()-1;
        let (x,height)=rows[i];
        rows[i]=(x+w+12.*z,h.max(height));
        labels.push((i,x,key,text));
    }
    let span=rows.iter().map(|r|r.0).fold(title.size().x,f32::max);
    let body=rows.iter().map(|r|r.1).sum::<f32>();
    let size=vec2((span+21.*z).min(width),title.size().y+body+if labels.is_empty(){13.*z}else{18.*z});
    let bounds=Rect::from_center_size(rect.center_bottom()-vec2(0.,base+size.y*0.5),size);
    if !rect.shrink(5.).contains_rect(bounds){return None;}
    let p=p.with_clip_rect(rect);
    p.rect_filled(bounds.translate(vec2(0.,2.*z)),8.,Color::from_black_alpha(93));
    p.rect_filled(bounds,8.,dark);
    p.rect_stroke(bounds,8.,Stroke::new(z,accent.gamma_multiply(opacity)),egui::StrokeKind::Inside);
    let anchor=bounds.min+vec2(11.,6.)*z;
    let title_height=title.size().y;
    p.galley(anchor,title,ink);
    for (i,x,key,text) in labels{
        let y=anchor.y+title_height+5.*z+rows[..i].iter().map(|r|r.1).sum::<f32>();
        let keysize=key.size()+vec2(9.,3.)*z;
        let row=rows[i].1;
        let badge=Rect::from_min_size(Pos2::new(anchor.x+x,y+(row-keysize.y)*0.5),keysize);
        p.rect_filled(badge,4.,accent);
        p.galley(badge.center()-key.rect.center().to_vec2(),key,t.dark);
        let ht=text.size().y;
        p.galley(Pos2::new(badge.right()+6.*z,y+(row-ht)*0.5),text,ink);
    }
    Some(bounds)
}

impl Room{
    pub(in super::super) fn held_drink_primary119(&mut self,input:&egui::InputState)->bool{
        let Some(id)=self.kitchen.beverages.held.filter(|_|input.pointer.primary_pressed()) else{return false;};
        let obj=Object::Beverage(id);
        if self.beverage_choices(id).contains(&Action::Drink){
            self.act(obj,super::super::actions::Step::plain(Action::Drink),self.settings.gesture);
        }
        true
    }

    pub(super) fn held_card119(&self,p:&egui::Painter,rect:Rect,target:Option<Object>,blocked:bool)->Option<Rect>{
        if !self.show_interaction_hints{return None;}
        let mut buttons=Vec::new();
        let options=Key119("E",words108("Действия","Actions"));
        let selected=|obj|!blocked && target==Some(obj) && !self.actions(obj).is_empty();
        let title=if let Some(id)=self.kitchen.beverages.held{
            let (title,open)=self.kitchen.beverages.held_view119(id);
            if self.beverage_choices(id).contains(&Action::Drink){
                let label=if open {words108("Отпить","Sip")}else{words108("Открыть и отпить","Open and sip")};
                buttons.push(Key119(words108("ЛКМ","LMB"),label));
            }
            // Even one choice enters the original held-object wheel; do not
            // claim that E immediately returns, recycles, or sets it down.
            if selected(Object::Beverage(id)){buttons.push(options);}
            title
        }else if self.drink.held{
            if selected(Object::Mug){buttons.push(options);}
            self.mug_title()
        }else if let Some(item)=self.kitchen.galley.held_meal{
            use super::super::dinner::Meal;
            match item {
                Meal::Soup=>words108("Суп","Soup"),
                Meal::Breakfast=>words108("Завтрак","Breakfast"),
                Meal::Snack(recipe)=>recipe.name(russian()),
            }.into()
        }else if let Some(id)=self.kitchen.stock.held{
            let (ru,en)=super::super::fridge_stock::name(id);
            words108(ru,en).into()
        }else{return None;};
        // Give the original independent seat control a stable lower band.
        card119(p,rect,if self.seat.is_some(){55.}else{16.},&title,&buttons)
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify119(){
    use egui::{Event,Key,Modifiers,PointerButton,RawInput};
    let rect=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    for (mode,drink) in [("drink-held119-closed",true),("drink-held119-open",true),("drink-held119-empty",false)]{
        let mut room=Room::default();
        let id=super::super::beverages::COUNT-1;
        super::super::beverages::qa::view(&mut room,mode);
        assert_eq!(room.kitchen.beverages.held,Some(id));
        assert_eq!(room.beverage_choices(id).contains(&Action::Drink),drink);
        let ctx=egui::Context::default();
        let buttons=vec![Event::PointerButton{pos:rect.center(),button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}];
        let _=ctx.run(RawInput{events:buttons,..Default::default()},|ctx|{
            assert!(ctx.input(|i|room.held_drink_primary119(i)));
        });
        assert_eq!(room.motion.as_ref().is_some_and(|m|m.action==Action::Drink),drink);
        super::super::beverages::qa::view(&mut room,mode);
        room.pitch=1.14; // no landing or door should override the held target
        assert!(room.target()==Some(Object::Beverage(id)));
        let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|ctx|{
            ctx.input(|i|room.compact_interaction_input(i,rect));
        });
        assert!(room.wheel==Some(Object::Beverage(id)),"held self-action E opens the original wheel");
    }
    for theme in [0,1,2]{
        for width in [290.,1100.]{
            let ctx=egui::Context::default();
            let rect=Rect::from_min_size(Pos2::ZERO,vec2(width,310.));
            let _=ctx.run(Default::default(),|ctx|{
                set_style112(ctx,135,50,theme);
                let p=ctx.layer_painter(egui::LayerId::background());
                let box_=card119(&p,rect,55.,"Red Bull Peach Edition · 2/3",
                    &[Key119("ЛКМ","Открыть и отпить"),Key119("E","Действия")]).expect("narrow same-palette held card");
                assert!(rect.contains_rect(box_) && box_.bottom()<=rect.bottom()-55.);
            });
        }
    }
    eprintln!("HELD119_OK three Peach states, real pointer/E routes, three palettes, narrow and seat clearance");
}
