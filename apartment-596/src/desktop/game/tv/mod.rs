//! TV sources draw directly on the screen. No desktop capture, OS input or DSH media access.
mod mpv;
mod lampa;
mod lampac;

use super::{russian,screens::Picture,Vec3,vec3};
use super::super::backdrop;
use eframe::egui::{self,Align2,Color32 as Ink,FontId,Key,Rect,Sense,vec2};
use std::path::PathBuf;
use std::sync::{Arc,Mutex,mpsc::{self,Receiver,Sender,TryRecvError}};

fn tr(ru:&'static str,en:&'static str)->&'static str { if russian() {ru} else {en} }

// Keep the virtual remote below the bottom bezel, even on a narrow monitor.
pub(super) fn camera(aspect:f32)->(Vec3,super::Mat4) {
    let eye=vec3(2.20,1.43,7.45);
    let half_height=0.854_f32.max(1.20/aspect);
    let fov=2.*(half_height/(3.729-eye.x)).atan();
    let view=super::Mat4::look_to_rh(eye,Vec3::X,Vec3::Y);
    (eye,super::Mat4::perspective_rh_gl(fov,aspect,0.035,96.)*view)
}

enum Command { Pause(bool), Seek(i32), Volume(u8), Remote(serde_json::Value) }

#[derive(Default)]
struct State {
    picture:Option<Picture>,
    cursor:egui::CursorIcon,
    hidden:bool,
    loaded:bool,
    paused:bool,
    time:f64,
    duration:f64,
    message:Option<String>,
    ended:bool,
}

type Shared=Arc<Mutex<State>>;

struct Session {
    tx:Sender<Command>,
    state:Shared,
    gain:u8,
    lampa:bool,
    painting:bool,
}

pub(super) struct Tv {
    pub visible:bool,
    picker:Option<Receiver<Option<PathBuf>>>,
    session:Option<Session>,
    url:String,
    title:String,
    volume:u8,
    pointer:lampa::Pointer,
    status:Option<String>,
    phone_suspended154:bool,
}

impl Default for Tv {
    fn default()->Self {
        Self{visible:false,picker:None,session:None,url:String::new(),title:String::new(),
             volume:58,status:None,pointer:Default::default(),phone_suspended154:false}
    }
}

fn stamp(time:f64)->String {
    let n=time as u64;
    if n>=3600 { format!("{}:{:02}:{:02}",n/3600,n/60%60,n%60) }
    else { format!("{}:{:02}",n/60,n%60) }
}

impl Tv {
    pub fn idle(&self)->bool{self.session.is_none() && !self.visible && self.picker.is_none()}
    #[cfg(feature="room-dev")]
    pub fn qa_tea_video(&mut self){
        self.volume=0;
        self.start_surface(Some("https://www.youtube.com/watch?v=cRm54SJxcao".into()),"Баста / Гуф — ЧП".into(),true);
    }
    pub fn tea_song(&mut self)->bool{
        if !self.idle() || self.volume==0{return false;}
        self.start_surface(Some("https://www.youtube.com/watch?v=cRm54SJxcao".into()),"Баста / Гуф — ЧП".into(),true);
        if let Some(s)=self.session.as_mut(){s.lampa=true;return true;}
        false
    }
    pub fn lampa(&self)->bool { self.session.as_ref().is_some_and(|s|s.lampa) }

    pub fn picture(&self)->Option<Picture> {
        self.session.as_ref()?.state.lock().ok()?.picture.clone()
    }

    pub fn playing(&self)->bool {
        self.session.as_ref().is_some_and(|s|s.state.lock().is_ok_and(|v|v.loaded && !v.paused && !v.ended))
    }

    // Lowering only hides the phone surface. Home still calls leave() and
    // New link still discards the current session explicitly.
    pub(super) fn phone_layer154(&mut self, lifted:bool) {
        if !lifted && self.visible {
            self.release_mouse();
            self.visible=false;
            self.phone_suspended154=true;
            self.send(Command::Remote(serde_json::json!({"op":"phone-layer154","active":false})));
        } else if lifted && self.phone_suspended154 {
            self.phone_suspended154=false;
            self.visible=true;
            self.send(Command::Remote(serde_json::json!({"op":"phone-layer154","active":true})));
        }
    }

    pub fn leave(&mut self) {
        self.phone_suspended154=false;
        self.pointer=Default::default();
        self.session=None;
        self.picker=None;
        self.visible=false;
        self.url.clear();
        self.title.clear();
        self.status=None;
    }

    fn send(&self,command:Command) {
        if let Some(session)=&self.session { let _=session.tx.send(command); }
    }

    fn begin(&mut self,source:Option<String>,title:String) {
        self.start_surface(source,title,false);
    }
    fn start_surface(&mut self,source:Option<String>,title:String,youtube:bool) {
        let (tx,rx)=mpsc::channel();
        let lampa=source.is_none();
        let state=Shared::default();
        let output=state.clone();
        let gain=self.volume;
        match std::thread::Builder::new().name("room-tv".into()).spawn(move || {
            let result=match source {
                Some(url) if youtube=>lampa::surface(&url,gain,rx,&output),
                Some(url)=>mpv::play(url,gain,rx,&output),
                None=>lampa::play(gain,rx,&output),
            };
            let mut s=output.lock().unwrap();
            s.message=result.err();
            s.ended=true;
        }) {
            Ok(_)=>{
                self.pointer=Default::default();
                self.session=Some(Session{tx,state,gain,lampa,painting:true});
                self.title=title;
                self.status=None;
            }
            Err(e)=>self.status=Some(e.to_string()),
        }
    }

    fn local(&mut self,path:PathBuf) {
        if !path.is_absolute() || !path.is_file() || path.to_str().is_none() {
            self.status=Some(tr("Файл недоступен","File unavailable").into());
            return;
        }
        let name=path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.begin(Some(path.to_string_lossy().into_owned()),name);
    }

    fn stream(&mut self) {
        let Ok(url)=reqwest::Url::parse(self.url.trim()) else {
            self.status=Some(tr("Нужна прямая ссылка на видео","Enter a direct video URL").into());
            return;
        };
        if !matches!(url.scheme(),"http"|"https") || !url.has_host() || !url.username().is_empty() || url.password().is_some() {
            self.status=Some(tr("Поддерживаются только HTTP и HTTPS без пароля","Use HTTP or HTTPS without credentials").into());
            return;
        }
        let title=url.host_str().unwrap_or_default().to_owned();
        if url.host_str()==Some("lampa.app") && url.path()=="/" {
            self.begin(None,"Lampa".into());
        } else { self.begin(Some(url.to_string()),title); }
        self.url.clear();
    }

    pub fn tick(&mut self,eye:Vec3,forward:Vec3,door_open:bool,bath_open:bool)->Option<String> {
        if let Some(picker)=&self.picker {
            match picker.try_recv() {
                Ok(Some(file))=>{ self.picker=None; self.local(file); }
                Ok(None)|Err(TryRecvError::Disconnected)=>self.picker=None,
                Err(TryRecvError::Empty)=>{}
            }
        }
        let session=self.session.as_mut()?;
        let delta=vec3(3.729,1.515,7.45)-eye;
        // Keep the last texture for reflected light. The screen has a 1.29 m half-diagonal.
        let paint=self.visible || ((eye.z>2.94 || door_open) && (eye.x<4.06 || eye.z<4.6 || bath_open)
            && delta.dot(forward)> -1.30) || session.state.lock().is_ok_and(|s|s.picture.is_none());
        if session.painting!=paint {
            if session.lampa {
                let _=session.tx.send(Command::Remote(serde_json::json!({"op":"paint","value":paint})));
            } else if let Ok(mut state)=session.state.lock() {
                state.hidden=!paint;
            }
            session.painting=paint;
        }
        let distance=delta.length();
        let barrier=if eye.z<3. && !door_open {0.15} else if eye.x>4. {0.55} else {1.};
        let gain=(self.volume as f32*barrier*(3.25/distance.max(3.25))).round() as u8;
        if session.gain!=gain {
            let _=session.tx.send(Command::Volume(gain));
            session.gain=gain;
        }
        let mut state=session.state.lock().ok()?;
        if !state.ended { return None; }
        let error=state.message.take();
        drop(state);
        self.session=None;
        self.status=Some(error.clone().unwrap_or_else(||tr("Видео закончилось","Playback ended").into()));
        if self.visible {None} else {error}
    }

    pub fn panel(&mut self,host:&egui::Ui,screen:Rect,already_open:bool,matrix:super::Mat4) {
        if self.lampa() {
            self.remote(host,screen,matrix,already_open);
            return;
        }
        let ctx=host.ctx();
        let k=((screen.width()-26.)/674.).min(screen.height()/344.).clamp(0.35,1.17);
        let size=vec2(674.,238.)*k;
        let pos=screen.center_bottom()-vec2(size.x*0.5,size.y+26.*k);
        let dismiss=already_open && ctx.input(|i|i.key_pressed(Key::Escape)||i.pointer.secondary_pressed()
            || (i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|p|!Rect::from_min_size(pos,size).contains(p))));
        if dismiss { self.visible=false; return; }
        if let Some(path)=ctx.input(|i|i.raw.dropped_files.iter().find_map(|f| f.path.clone())) { self.local(path); }
        let (active,loaded,paused,time,duration,message)=self.session.as_ref().map(|session|{
            let s=session.state.lock().unwrap();
            (true,s.loaded,s.paused,s.time,s.duration,s.message.clone())
        }).unwrap_or_default();
        let white=Ink::from_rgb(248,246,241);
        let pale=Ink::from_rgb(178,194,209);
        let accent=Ink::from_rgb(170,230,207);
        let dark=Ink::from_rgb(28,33,42);
        egui::Area::new(egui::Id::new("living-room-tv")).order(egui::Order::Foreground)
            .fixed_pos(pos).default_size(size).movable(false).fade_in(false).show(ctx,|ui|{
            ui.set_min_size(size);
            let origin=ui.min_rect().min;
            let at=|x,y| origin+vec2(x,y)*k;
            let r=|x,y,w,h| Rect::from_min_size(at(x,y),vec2(w,h)*k);
            let font=|s|FontId::proportional(s*k);
            let p=ui.painter().clone();
            let button=|ui:&egui::Ui,id:usize,b:Rect,label:&str,primary:bool,enabled:bool|{
                let resp=ui.interact(b,ui.id().with(id),if enabled {Sense::click()} else {Sense::hover()});
                let hover=resp.hovered() && enabled;
                if hover { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                let bg=if primary && enabled { if hover {white} else {accent} }
                    else if hover {Ink::from_rgb(67,78,94)} else {Ink::from_rgb(46,54,67)};
                p.rect_filled(b,9.,bg);
                p.text(b.center(),Align2::CENTER_CENTER,label,font(14.),if !enabled {Ink::GRAY} else if primary {dark} else {white});
                enabled && resp.clicked()
            };
            p.rect_filled(Rect::from_min_size(origin,size),18.,Ink::from_rgba_unmultiplied(25,30,39,247));
            p.text(at(22.,17.),Align2::LEFT_TOP,tr("Телевизор","Television"),font(22.),white);
            if button(ui,7,r(389.,13.,123.,31.),"Lampa",true,self.picker.is_none()) {
                self.begin(None,"Lampa".into());
                return;
            }
            if button(ui,0,r(524.,13.,128.,31.),tr("Скрыть   Esc","Hide   Esc"),false,true) {
                self.visible=false;
            }
            let status=if let Some(text)=self.status.as_ref().or(message.as_ref()) { text.as_str() }
                else if !active { tr("Открой видео, перетащи файл или вставь ссылку на поток","Open a video, drop a file or paste a stream URL") }
                else if !loaded { tr("Подключение…","Connecting…") } else { self.title.as_str() };
            p.with_clip_rect(r(22.,48.,620.,24.)).text(at(22.,50.),Align2::LEFT_TOP,status,font(14.),pale);
            if button(ui,1,r(22.,80.,144.,38.),tr("Видео с ПК","Open file"),false,self.picker.is_none()) {
                self.picker=Some(backdrop::pick_file_async(ctx.clone(),tr("Выбрать видео","Choose video"),tr("Видео","Video"),
                    "*.mp4 *.mkv *.webm *.avi *.mov *.m4v *.ts *.MP4 *.MKV *.WEBM *.AVI *.MOV *.M4V *.TS"));
            }
            p.rect_filled(r(175.,80.,354.,38.),9.,Ink::from_rgb(16,21,30));
            let field=ui.put(r(186.,84.,333.,30.),egui::TextEdit::singleline(&mut self.url)
                .font(font(14.)).text_color(white).frame(false).vertical_align(egui::Align::Center)
                .hint_text(tr("Прямая ссылка · MP4, HLS","Direct URL · MP4, HLS")));
            let enter=field.lost_focus() && ui.input(|i|i.key_pressed(Key::Enter));
            if button(ui,2,r(538.,80.,114.,38.),tr("Открыть","Play URL"),true,!self.url.trim().is_empty()) || enter {
                self.stream();
            }
            let track=r(22.,146.,469.,4.);
            p.rect_filled(track,2.,Ink::from_rgb(67,78,94));
            if duration>0. {
                let w=track.width()*(time/duration).clamp(0.,1.) as f32;
                p.rect_filled(Rect::from_min_size(track.min,vec2(w,track.height())),2.,accent);
            }
            let clock=if duration>0. {format!("{}  /  {}",stamp(time),stamp(duration))} else {stamp(time)};
            p.text(at(652.,148.),Align2::RIGHT_CENTER,clock,font(13.),pale);
            if button(ui,3,r(22.,176.,119.,39.),if paused {tr("Продолжить","Resume")} else {tr("Пауза","Pause")},true,loaded) {
                self.send(Command::Pause(!paused));
            }
            for (id,x,dt,title) in [(4,150.,-10,"−10"),(5,218.,10,"+10")] {
                if button(ui,id,r(x,176.,59.,39.),title,false,loaded) { self.send(Command::Seek(dt)); }
            }
            if button(ui,6,r(286.,176.,91.,39.),tr("Стоп","Stop"),false,active) {
                self.session=None;
                self.title.clear();
                self.status=None;
            }
            p.text(at(398.,195.),Align2::LEFT_CENTER,tr("Громкость","Volume"),font(13.),pale);
            let volume=r(483.,176.,126.,39.);
            let slider=ui.interact(volume,ui.id().with("volume"),Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if let Some(pt)=slider.interact_pointer_pos().filter(|_|slider.clicked()||slider.dragged()) {
                self.volume=(((pt.x-volume.left())/volume.width()).clamp(0.,1.)*100.).round() as u8;
            }
            let current=volume.left()+volume.width()*self.volume as f32/100.;
            p.line_segment([volume.left_center(),volume.right_center()],egui::Stroke::new(4.*k,Ink::from_rgb(74,83,98)));
            p.line_segment([volume.left_center(),egui::pos2(current,volume.center().y)],egui::Stroke::new(4.*k,accent));
            p.circle_filled(egui::pos2(current,volume.center().y),6.*k,white);
            p.text(at(652.,195.),Align2::RIGHT_CENTER,self.volume.to_string(),font(14.),white);
        });
    }
}

fn video_id(raw:&str)->Option<String>{
    let url=reqwest::Url::parse(raw.trim()).ok()?;
    if !matches!(url.scheme(),"https"|"http"){return None;}
    let id=match url.host_str()? {
        "youtu.be"=>url.path().trim_matches('/').to_owned(),
        "www.youtube.com"|"youtube.com"|"m.youtube.com"|"music.youtube.com"=>match url.path() {
            "/watch"=>url.query_pairs().find(|(k,_)|k=="v")?.1.to_string(),
            path=>["/shorts/","/live/","/embed/"].into_iter().find_map(|p|path.strip_prefix(p))?.trim_matches('/').to_owned(),
        },
        _=>return None,
    };
    (id.len()==11 && id.bytes().all(|x|x.is_ascii_alphanumeric()||x==b'_'||x==b'-')).then_some(id)
}
impl Tv {
    #[cfg(feature="room-dev")]
    pub(super) fn qa_start_video(&mut self) {
        if self.session.is_some() || self.status.is_some() {return;}
        self.volume=0;
        eprintln!("ACCEPT147 QA_START"); self.start_surface(Some("https://www.youtube.com/watch?v=M7lc1UVf-VE".into()),"YouTube QA".into(),true);
    }
    pub(super) fn video_screen(&mut self,ui:&mut egui::Ui,glass:Rect,zoom:&mut bool) {
        use eframe::egui::{self,Color32,Align2,FontId,vec2,Rect};
        let p=ui.painter().with_clip_rect(glass);
        let k=(glass.width()/800.).clamp(0.45,1.5);
        // Match appColor(): 676 rows for the browser image, 44 for controls.
        let bar=glass.height()*44./720.;
        let picture_rect=Rect::from_min_size(
            egui::pos2(glass.center().x-glass.width()*676./1440.,glass.top()),
            vec2(glass.width()*676./720.,glass.height()*676./720.));
        if self.picture().is_some(){if let Some(path)=std::env::var_os("OPENANI_QA_PANEL_TRACE"){static PANEL:std::sync::OnceLock<()>=std::sync::OnceLock::new();PANEL.get_or_init(||{let _=std::fs::write(path,format!("{} {} {} {} {}",picture_rect.left(),picture_rect.top(),picture_rect.width(),picture_rect.height(),ui.ctx().pixels_per_point()));});}}let at=glass.left_bottom()+vec2(0.,-bar);
        #[cfg(feature="room-dev")] if self.picture().is_some(){if let Some(path)=std::env::var_os("OPENANI_ACCEPT_ZOOM_RECT"){let scale=ui.ctx().pixels_per_point();let info=format!("{} {} {} {}",*zoom,((at.x+168.*k)*scale).round() as i32,((at.y+bar*0.5)*scale).round() as i32,(glass.width()*scale).round() as i32);static LAST:std::sync::OnceLock<std::sync::Mutex<String>>=std::sync::OnceLock::new();let mut last=LAST.get_or_init(||std::sync::Mutex::new(String::new())).lock().unwrap();if *last!=info{let _=std::fs::write(path,&info);*last=info;}}}
        let button=|ui:&egui::Ui,x:f32,w:f32,title:&str| {
            let rect=Rect::from_min_size(at+vec2(x*k,1.),vec2(w*k,bar-2.));
            let b=ui.interact(rect,ui.id().with(("phone-player",x as i32)),egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            p.rect_filled(rect,5.,if b.hovered(){Color32::from_rgb(93,102,119)}else{Color32::from_rgb(40,47,62)});
            p.text(rect.center(),Align2::CENTER_CENTER,title,FontId::proportional(14.*k),Color32::WHITE);
            b.clicked()
        };
        let fail=self.session.as_ref().and_then(|s|s.state.lock().ok().map(|v|v.ended)).unwrap_or(false);
        if fail { self.session=None; self.status=Some(tr("Нет связи с YouTube. Проверь сеть и повтори.","Cannot reach YouTube. Check connection and retry.").into()); }
        if self.session.is_none() || self.picture().is_none(){
            p.rect_filled(glass,0.,Color32::from_rgb(19,22,31));
            p.text(glass.center()-vec2(0.,75.*k),Align2::CENTER_CENTER,"YouTube",FontId::proportional(32.*k),Color32::WHITE);
        }
        p.rect_filled(Rect::from_min_max(at,glass.max),0.,Color32::from_rgb(14,18,27));
        if button(ui,6.,100.,tr("Домой","Home")) {self.leave();return;}
        if button(ui,114.,108.,if *zoom {tr("Отдалить","Zoom out")}else{tr("Приблизить","Zoom in")}){*zoom=!*zoom;}
        if button(ui,378.,122.,if self.volume==0 {tr("Вкл. звук","Unmute")}else{tr("Выкл. звук","Mute")}) {
            self.volume=if self.volume==0 {58}else{0};
            self.send(Command::Volume(self.volume));
        }
        if self.session.is_none() {
            let input=Rect::from_center_size(glass.center(),vec2(glass.width()*0.81,34.*k));
            let edit=ui.put(input,egui::TextEdit::singleline(&mut self.url).char_limit(2048).hint_text("https://youtu.be/…").font(FontId::proportional(16.*k)));
            if !edit.has_focus() && !ui.input(|i|i.pointer.any_down()){edit.request_focus();}
            if button(ui,230.,139.,tr("Смотреть","Play")) || ui.input(|i|i.key_pressed(egui::Key::Enter)) {
                if let Some(id)=video_id(&self.url) {
                    self.start_surface(Some(format!("https://www.youtube.com/watch?v={id}")),"YouTube".into(),true);
                } else {self.status=Some(tr("Вставь ссылку на ролик YouTube","Paste a YouTube video link").into());}
            }
            if let Some(msg)=&self.status {p.text(glass.center()+vec2(0.,55.*k),Align2::CENTER_CENTER,msg,FontId::proportional(14.*k),Color32::LIGHT_RED);}
        } else if button(ui,230.,139.,tr("Другая ссылка","New link")) {
            self.session=None;self.url.clear();self.pointer=Default::default();
        } else if self.picture().is_none() {
            p.text(glass.center(),Align2::CENTER_CENTER,tr("Загрузка…","Loading…"),FontId::proportional(18.*k),Color32::WHITE);
        } else {
            ui.input(|i|{
                if std::env::var_os("OPENANI_QA_PHONE_TRACE").is_some() && (i.pointer.primary_pressed() || i.pointer.primary_released()){eprintln!("ACCEPT147 POINTER pos={:?} rect={:?} down={} up={}",i.pointer.hover_pos(),picture_rect,i.pointer.primary_pressed(),i.pointer.primary_released());} let uv=i.pointer.hover_pos().filter(|p|picture_rect.contains(*p))
                    .map(|p|(p-picture_rect.min)/picture_rect.size());
                self.hover(uv.map(|v|((v.x*1280.).clamp(0.,1279.) as u32,(v.y*720.).clamp(0.,719.) as u32)));
                if uv.is_some() && i.pointer.primary_pressed(){self.pointer.down=true;self.mouse("mousePressed",egui::Vec2::ZERO);}
                if self.pointer.down && !i.pointer.primary_down(){
                    // Complete the click at its actual pixel; outside the
                    // image the hover has already reset to (-1,-1).
                    self.pointer.down=false;
                    self.mouse("mouseReleased",egui::Vec2::ZERO);
                }
                if uv.is_some() && i.raw_scroll_delta.y!=0.{self.mouse("mouseWheel",i.raw_scroll_delta);}
            });
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(32));
    }
}

#[cfg(feature="room-dev")]
include!("accept_phone_input.rs");
