use super::{Bus,Icon,Mode,Speaker,theme,tr};
use eframe::egui::{self,Color32 as Color,Align2,Key,Rect,Pos2,Vec2,Stroke,StrokeKind,
    Painter,FontId,Sense,vec2};

const BASE:Color=Color::from_rgb(25,27,32);
const FIELD:Color=Color::from_rgb(37,40,47);
const INK:Color=Color::from_rgb(249,247,241);
const MUTED:Color=Color::from_rgb(168,175,185);
const EDGE:Color=Color::from_rgb(61,65,73);

fn stamp(seconds:f64)->String {
    let n=seconds.max(0.) as u32;
    format!("{}:{:02}",n/60,n%60)
}

fn accent(hex:&str)->Color {
    let [_,r,g,b]=u32::from_str_radix(hex.trim_start_matches('#'),16).unwrap_or(0xffc364).to_be_bytes();
    Color::from_rgb(r,g,b)
}

fn label(p:&Painter,at:Pos2,width:f32,text:&str,size:f32,color:Color) {
    let font=FontId::proportional(size);
    let mut job=egui::text::LayoutJob::simple_singleline(text.to_owned(),font,color);
    job.wrap.max_width=width;
    job.wrap.max_rows=1;
    job.wrap.break_anywhere=true;
    let galley=p.layout_job(job);
    p.galley(at-vec2(0.,galley.size().y*0.5),galley,color);
}

fn button(ui:&egui::Ui,rect:Rect,id:&str)->egui::Response {
    let response=ui.interact(rect,ui.id().with(id),Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter().rect_filled(rect,8.,Color::from_white_alpha(17));
    }
    if response.has_focus() && !response.hovered() {
        ui.painter().rect_stroke(rect,8.,Stroke::new(1.4_f32,INK),StrokeKind::Inside);
    }
    response
}

fn slider(ui:&egui::Ui,r:Rect,id:&str,value:f32,ink:Color)->(egui::Response,f32) {
    let response=ui.interact(r,ui.id().with(id),Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let down=response.clicked() || response.dragged() || response.drag_stopped();
    let fraction=if down {
        response.interact_pointer_pos().map_or(value,|p| ((p.x-r.left())/r.width()).clamp(0.,1.))
    } else { value.clamp(0.,1.) };
    let p=ui.painter();
    let line=Rect::from_center_size(r.center(),vec2(r.width(),3.5));
    p.rect_filled(line,2.,EDGE);
    p.rect_filled(Rect::from_min_size(line.min,vec2(line.width()*fraction,line.height())),2.,ink);
    p.circle_filled(line.left_center()+vec2(fraction*line.width(),0.),
        if response.hovered() || down { 6. } else { 4. },ink);
    (response,fraction)
}

// Native adaptation of the adjoining polygon motion in SL UI Matte Playback.
fn transport(ui:&egui::Ui,r:Rect,playing:bool,tone:Color)->bool {
    let response=button(ui,r,"play");
    let t=if ui.style().animation_time>0. {
        ui.ctx().animate_bool_with_time(response.id.with("shape"),playing,0.42)
    } else { playing as u8 as f32 };
    let scale=r.width()/46.;
    let c=r.center()-vec2(0.,if response.hovered() {1.5*scale} else {0.});
    let radius=r.width()*if response.is_pointer_button_down_on() {0.473} else {0.5};
    let p=ui.painter();
    p.circle_filled(c,radius,tone);
    let shapes=[
        ([(7.,5.),(11.04,7.57),(11.04,16.43),(7.,19.)],[(6.,5.),(10.,5.),(10.,19.),(6.,19.)]),
        ([(11.,7.55),(18.,11.97),(18.,12.03),(11.,16.45)],[(14.,5.),(18.,5.),(18.,19.),(14.,19.)]),
    ];
    for (from,to) in shapes {
        let vertices=from.into_iter().zip(to).map(|((x,y),(a,b))|
            c+vec2(x+(a-x)*t-12.,y+(b-y)*t-12.)*scale*1.3).collect();
        p.add(egui::Shape::convex_polygon(vertices,BASE,Stroke::NONE));
    }
    response.on_hover_text(if playing {tr("Пауза","Pause")} else {tr("Играть","Play")}).clicked()
}

fn step(ui:&egui::Ui,r:Rect,next:bool)->bool {
    let b=button(ui,r,if next {"next"} else {"previous"});
    let c=r.center();
    let s=r.width()/38.;
    let sign=if next {1.} else {-1.};
    let pt=|x:f32,y:f32| c+vec2(sign*x,y)*s;
    ui.painter().add(egui::Shape::convex_polygon(vec![pt(-6.,-7.),pt(5.,0.),pt(-6.,7.)],INK,Stroke::NONE));
    ui.painter().line_segment([pt(6.,-6.),pt(6.,6.)],Stroke::new(s*2.7,INK));
    b.on_hover_text(if next {tr("Следующий","Next")} else {tr("Предыдущий","Previous")}).clicked()
}

impl Speaker {
    pub fn panel(&mut self,host:&egui::Ui,screen:Rect,bus:&Bus,already_open:bool) {
        let ctx=host.ctx();
        let k=((screen.width()-26.)/742.).min((screen.height()-26.)/506.).clamp(0.35,1.14);
        let now=ctx.input(|i|i.time);
        let since=*self.start_time.get_or_insert(now);
        let open=if host.style().animation_time>0. {theme::appear(ctx,since,0.,0.19)} else {1.};
        let size=vec2(742.,506.)*k;
        let bounds=Rect::from_center_size(screen.center()+vec2(0.,14.*(1.-open)),size);
        let dismiss=already_open && ctx.input(|i| i.key_pressed(Key::Escape) ||
            i.pointer.secondary_pressed() || (i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| !bounds.contains(p))));
        if dismiss {
            self.visible=false;
            self.seeking=None;
            return;
        }
        let dropped=ctx.input(|i|i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect::<Vec<_>>());
        if !dropped.is_empty() { self.add(dropped); }
        if let Some(rx)=&self.art {
            if let Ok(result)=rx.try_recv() {
                self.texture=result.map(|img|ctx.load_texture("room-album",img,egui::TextureOptions::LINEAR));
                self.art=None;
            }
        }
        host.painter().rect_filled(screen,0.,Color::from_black_alpha((112.*open) as u8));
        egui::Area::new(egui::Id::new("desk-speaker")).order(egui::Order::Foreground)
            .fixed_pos(bounds.min).default_size(size).movable(false).fade_in(false).show(ctx,|ui|{
            ui.set_min_size(size);
            let editing=ui.memory(|m| m.has_focus(ui.id().with("find")));
            if !editing {
                let key=ui.input_mut(|input| {
                    let toggle=super::super::pressed(input,Key::Space);
                    input.consume_key(egui::Modifiers::NONE,Key::Space);
                    toggle
                });
                if key { self.toggle(bus); }
            }
            let origin=ui.min_rect().min;
            let at=|x:f32,y:f32|origin+vec2(x,y)*k;
            let rect=|x:f32,y:f32,w:f32,h:f32|Rect::from_min_size(at(x,y),vec2(w,h)*k);
            let p=ui.painter().clone();
            let shell=Rect::from_min_size(origin,size);
            let tint=accent(&self.lists[self.browse].accent);
            let playing=self.current.map(|(i,_)|i).unwrap_or(self.browse);
            let active=accent(&self.lists[playing].accent);
            p.rect_filled(shell,19.*k,BASE);
            p.rect_stroke(shell,19.*k,Stroke::new(1_f32,EDGE),StrokeKind::Inside);
            p.line_segment([at(1.,58.),at(741.,58.)],Stroke::new(1_f32,EDGE));
            p.line_segment([at(286.,59.),at(286.,505.)],Stroke::new(1_f32,EDGE));
            Icon::Music.paint(&p,rect(22.,18.,22.,22.),active,0);
            label(&p,at(55.,28.),180.*k,tr("Колонка","Speaker"),18.*k,INK);
            let tab=rect(300.,11.,256.,36.);
            p.rect_filled(tab,10.*k,FIELD);
            for (i,(x,w,name)) in [(302.,102.,"KISA"),(406.,148.,tr("Моя музыка","My music"))].into_iter().enumerate() {
                let r=rect(x,13.,w,32.);
                let selected=(i==1)==(self.browse==0);
                if selected { p.rect_filled(r,8.*k,Color::from_rgb(65,69,79)); }
                if button(ui,r,name).clicked() { self.select(if i==1 {0} else {self.streaming}); }
                p.text(r.center(),Align2::CENTER_CENTER,name,FontId::proportional(14.*k),if selected {INK} else {MUTED});
            }
            if button(ui,rect(692.,10.,38.,38.),"close").on_hover_text("Esc").clicked() { self.visible=false; }
            Icon::Close.paint(&p,rect(701.,19.,20.,20.),MUTED,0);
            let art=rect(43.,80.,200.,200.);
            if let Some(pic)=&self.texture {
                egui::Image::new(pic).corner_radius(12.*k).paint_at(ui,art);
            } else {
                p.rect_filled(art,13.*k,FIELD);
                p.circle_filled(art.center(),87.*k,Color::from_rgb(14,15,19));
                for j in 0..15 {
                    p.circle_stroke(art.center(),(36.+3.28*j as f32)*k,Stroke::new(0.85_f32,Color::from_white_alpha(if j%4==0 {31} else {15})));
                }
                p.circle_filled(art.center(),31.*k,active);
                p.circle_filled(art.center(),4.*k,BASE);
            }
            let song=self.current.map(|(i,j)| &self.lists[i].tracks[j]);
            let title=song.map_or(tr("Выбери трек","Choose a track"),|t|t.title.as_str());
            label(&p,at(27.,306.),234.*k,title,18.*k,INK);
            let detail=if self.status.error.is_some() { tr("Ошибка аудио · повторить","Playback failed · retry") }
                else if self.status.loading { tr("Загрузка…","Buffering…") }
                else { song.map_or(tr("Воспроизведение в комнате","Room audio"),|t| if t.artist.is_empty() {tr("Локальный файл","Local file")} else {t.artist.as_str()}) };
            label(&p,at(27.,328.),234.*k,detail,13.7*k,if self.status.error.is_some() {Color::from_rgb(247,157,122)} else {MUTED});
            if let Some(e)=&self.status.error {
                ui.interact(rect(26.,317.,235.,22.),ui.id().with("error"),Sense::hover()).on_hover_text(e);
            }
            let duration=self.status.duration;
            let position=self.seeking.unwrap_or(self.status.position);
            let (scrub,progress)=slider(ui,rect(27.,343.,232.,20.),"timeline",
                if duration>0. {(position/duration) as f32} else {0.},active);
            if let Some(track)=song.filter(|_|duration>0. && self.status.error.is_none()) {
                let seconds=(progress as f64*duration).min((duration-0.1).max(0.));
                if scrub.dragged() { self.seeking=Some(seconds); }
                if scrub.drag_stopped() || scrub.clicked() {
                    self.seeking=None;
                    bus.start(track,seconds,self.volume,self.status.playing);
                    self.status=bus.status();
                }
            }
            p.text(at(27.,372.),Align2::LEFT_CENTER,stamp(position),FontId::monospace(11.4*k),MUTED);
            p.text(at(259.,372.),Align2::RIGHT_CENTER,if duration>0. {stamp(duration)} else {"–:––".into()},FontId::monospace(11.4*k),MUTED);
            if step(ui,rect(54.,395.,38.,38.),false) {self.skip(bus,-1,false);}
            if transport(ui,rect(120.,391.,46.,46.),self.status.playing,active) {self.toggle(bus);}
            if step(ui,rect(194.,395.,38.,38.),true) {self.skip(bus,1,false);}
            let speaker=rect(24.,452.,32.,32.);
            if button(ui,speaker,"mute").clicked() {
                if self.volume<0.001 { self.volume=self.restore_volume; }
                else { self.restore_volume=self.volume; self.volume=0.; }
                bus.volume(self.volume);
            }
            let c=speaker.center();
            p.add(egui::Shape::convex_polygon([(-8.,-3.),(-5.,-3.),(1.,-8.),(1.,8.),(-5.,3.),(-8.,3.)]
                .map(|(x,y)| c+vec2(x,y)*k).to_vec(),MUTED,Stroke::NONE));
            if self.volume<0.001 {
                p.line_segment([c+vec2(-8.,-8.)*k,c+vec2(9.,8.)*k],Stroke::new(1.4_f32,MUTED));
            } else {
                for j in 0..if self.volume>0.46 {2} else {1} {
                    let points=(0..11).map(|i|{
                        let a=(i as f32-5.)*0.145;
                        c+vec2(a.cos(),a.sin())*k*(5.2+4.*j as f32)
                    }).collect();
                    p.add(egui::Shape::line(points,Stroke::new(1.4_f32,MUTED)));
                }
            }
            let (vol,v)=slider(ui,rect(63.,458.,146.,20.),"volume",self.volume,INK);
            if vol.clicked() || vol.dragged() || vol.drag_stopped() {
                if v<=0.001 && self.volume>0.05 { self.restore_volume=self.volume; }
                self.volume=v;
                bus.volume(v);
            }
            p.text(at(257.,468.),Align2::RIGHT_CENTER,format!("{:.0}%",100.*self.volume),FontId::proportional(12.*k),MUTED);
            self.queue(ui,k,origin,tint,bus);
        });
    }

    fn queue(&mut self,ui:&mut egui::Ui,k:f32,origin:Pos2,tone:Color,bus:&Bus) {
        let at=|x:f32,y:f32|origin+vec2(x,y)*k;
        let rect=|x:f32,y:f32,w:f32,h:f32|Rect::from_min_size(at(x,y),vec2(w,h)*k);
        let p=ui.painter().clone();
        if self.browse==0 {
            label(&p,at(309.,91.),175.*k,tr("На компьютере","On this computer"),17.*k,INK);
            for (i,title) in [tr("Файл","File"),tr("Папка","Folder")].into_iter().enumerate() {
                let r=rect(517.+103.*i as f32,74.,96.,33.);
                p.rect_filled(r,8.*k,FIELD);
                if button(ui,r,title).clicked() { self.pick(ui.ctx(),i==1); }
                Icon::Plus.paint(&p,Rect::from_center_size(r.left_center()+vec2(18.*k,0.),Vec2::splat(15.*k)),tone,0);
                p.text(r.center()+vec2(8.*k,0.),Align2::CENTER_CENTER,title,FontId::proportional(14.*k),INK);
            }
        } else {
            label(&p,at(309.,91.),319.*k,&self.lists[self.browse].title,18.*k,INK);
            for i in [0,1] {
                let r=rect(643.+39.*i as f32,74.,34.,34.);
                let next=i==1;
                if button(ui,r,if next {"list-right"} else {"list-left"}).clicked() {
                    let count=self.lists.len()-1;
                    self.select(1+(self.browse-1+if next {1} else {count-1})%count);
                }
                let d=if next {1.} else {-1.};
                let c=r.center();
                p.add(egui::Shape::line(vec![c+vec2(-2.*d,-5.)*k,c+vec2(3.*d,0.)*k,c+vec2(-2.*d,5.)*k],Stroke::new(1.7_f32,MUTED)));
            }
        }
        let search=rect(306.,119.,414.,35.);
        p.rect_filled(search,8.*k,FIELD);
        let c=at(323.,135.);
        p.circle_stroke(c,5.4*k,Stroke::new(1.4_f32,MUTED));
        p.line_segment([c+vec2(4.,4.)*k,c+vec2(8.,8.)*k],Stroke::new(1.5_f32,MUTED));
        let edit=ui.put(rect(342.,121.,345.,31.),
            egui::TextEdit::singleline(&mut self.query).id(ui.id().with("find"))
            .hint_text(tr("Название или исполнитель","Track or artist"))
            .font(FontId::proportional(14.*k)).text_color(INK).frame(false).vertical_align(egui::Align::Center));
        if !self.query.is_empty() {
            if button(ui,rect(689.,122.,28.,28.),"clear").clicked() { self.query.clear(); }
            Icon::Close.paint(&p,rect(696.,129.,14.,14.),MUTED,0);
        }
        let needle=self.query.trim().to_lowercase();
        let list=&self.lists[self.browse].tracks;
        let matches:Vec<usize>=list.iter().enumerate().filter(|(_,t)|needle.is_empty()
            || t.title.to_lowercase().contains(&needle) || t.artist.to_lowercase().contains(&needle))
            .map(|(i,_)|i).collect();
        let count=matches.len();
        let region=rect(303.,165.,420.,283.);
        let mut clicked=None;
        if count==0 {
            let text=if self.files.is_some() || self.picker.is_some() { tr("Открываю…","Opening…") }
                else if let Some(msg)=self.message.as_ref() { msg.as_str() }
                else if !needle.is_empty() { tr("Нет совпадений","No matches") }
                else { tr("Выбери папку или перетащи файлы сюда","Choose a folder or drop audio files here") };
            p.text(region.center()-vec2(0.,8.*k),Align2::CENTER_CENTER,text,FontId::proportional(15.*k),INK);
            if needle.is_empty() {
                p.text(region.center()+vec2(0.,19.*k),Align2::CENTER_CENTER,"MP3    M4A    AAC    FLAC    WAV    OGG",FontId::proportional(12.*k),MUTED);
            }
        } else {
            let mut rows=ui.new_child(egui::UiBuilder::new().max_rect(region).id_salt("tracks"));
            rows.set_clip_rect(region);
            rows.spacing_mut().item_spacing.y=0.;
            let mut scroll=egui::ScrollArea::vertical().id_salt(("queue",self.browse)).auto_shrink([false,false]);
            if edit.changed() { scroll=scroll.vertical_scroll_offset(0.); }
            scroll.show_rows(&mut rows,47.*k,count,|ui,range| {
                for row in range {
                    let i=matches[row];
                    let track=&list[i];
                    let current=self.current==Some((self.browse,i));
                    let (r,b)=ui.allocate_exact_size(vec2(ui.available_width(),47.*k),Sense::click());
                    if b.clicked() {clicked=Some(i);}
                    let p=ui.painter();
                    let inner=r.shrink2(vec2(1.,1.5*k));
                    if current || b.hovered() || b.has_focus() {
                        p.rect_filled(inner,8.*k,if current {tone.gamma_multiply(0.12)} else {FIELD});
                    }
                    if b.has_focus() && !b.hovered() {
                        p.rect_stroke(inner,8.*k,Stroke::new(1_f32,EDGE),StrokeKind::Inside);
                    }
                    let num=r.left_center()+vec2(19.*k,0.);
                    if current && self.status.playing {
                        for j in -1..=1 {
                            let a=ui.input(|s|s.time) as f32*8.+j as f32*2.7;
                            let h=(5.+self.status.peak*(8.+6.*a.sin()))*k;
                            p.rect_filled(Rect::from_center_size(num+vec2(j as f32*4.*k,0.),vec2(2.4*k,h)),2.,tone);
                        }
                    } else {
                        p.text(num,Align2::CENTER_CENTER,format!("{:02}",i+1),FontId::monospace(11.8*k),MUTED);
                    }
                    let artist=if track.artist.is_empty() { tr("Локальный файл","Local file") } else { track.artist.as_str() };
                    let at=r.left_center()+vec2(40.*k,0.);
                    label(p,at-vec2(0.,8.6*k),r.width()-102.*k,&track.title,14.4*k,if current {tone} else {INK});
                    label(p,at+vec2(0.,9.2*k),r.width()-102.*k,artist,12.3*k,MUTED);
                    if track.duration>0. {
                        p.text(r.right_center()-vec2(12.*k,0.),Align2::RIGHT_CENTER,stamp(track.duration),FontId::monospace(11.7*k),MUTED);
                    }
                    b.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(&track.title);
                }
            });
        }
        if let Some(i)=clicked {
            if self.current==Some((self.browse,i)) { self.toggle(bus); }
            else { self.play(bus,self.browse,i); }
        }
        p.line_segment([at(307.,452.),at(719.,452.)],Stroke::new(1_f32,EDGE));
        let text=if self.browse==0 {format!("{}  ·  {}",tr("Файлы","Files"),count)}
            else {format!("{}/{}  ·  {} {}",self.browse,self.lists.len()-1,tr("треков","tracks"),count)};
        label(&p,at(309.,479.),185.*k,&text,12.5*k,MUTED);
        let name=match self.mode {
            Mode::Order=>tr("По порядку","In order"),
            Mode::Shuffle=>tr("Вперемешку","Shuffle"),
            Mode::Repeat=>tr("Повтор трека","Repeat track"),
        };
        let r=rect(550.,462.,170.,32.);
        if button(ui,r,"mode").clicked() {
            self.mode=match self.mode {Mode::Order=>Mode::Shuffle,Mode::Shuffle=>Mode::Repeat,Mode::Repeat=>Mode::Order};
        }
        p.text(at(687.,478.),Align2::RIGHT_CENTER,name,FontId::proportional(13.5*k),tone);
        Icon::Sliders.paint(&p,rect(696.,470.,16.,16.),tone,0);
    }
}
