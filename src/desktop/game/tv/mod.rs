//! TV sources draw directly on the screen. Windows casting supports direct VR pointing and nearby desktop aim.
#[cfg(any(windows,target_os="linux"))]
mod cast;
#[cfg(any(windows,target_os="linux"))]
mod desktop_pointer;
#[cfg(all(windows,feature="vr"))]
mod screen_input;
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
    #[cfg(any(windows,target_os="linux"))]
    capture_size: Option<(usize,usize)>,
    #[cfg(windows)]
    player_bounds: Option<Arc<Mutex<[f64;6]>>>,
    #[cfg(any(windows,target_os="linux"))]
    capture_crop: Option<cast::Crop>,
    picture:Option<Picture>,
    // Latest pose only. Never queue head samples behind decoder or network work.
    pan:Option<i8>,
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
    #[cfg(any(windows,target_os="linux"))]
    cast_mouse:Option<cast::Mouse>,
    #[cfg(all(windows,feature="vr"))]
    application_audio:Option<crate::ui::vr_audio::ApplicationAudio>,
    tx:Sender<Command>,
    state:Shared,
    gain:u8,
    lampa:bool,
    painting:bool,
    live:bool,
}

pub(super) struct Tv {
    pub visible:bool,
    pub(super) watching:bool,
    #[cfg(any(windows,target_os="linux"))]
    cast:cast::Picker,
    picker:Option<Receiver<Option<PathBuf>>>,
    session:Option<Session>,
    url:String,
    title:String,
    volume:u8,
    pointer:lampa::Pointer,
    status:Option<String>,
}

impl Default for Tv {
    fn default()->Self {
        Self{visible:false,watching:false,
             #[cfg(any(windows,target_os="linux"))] cast:Default::default(),picker:None,session:None,url:String::new(),title:String::new(),
             volume:58,status:None,pointer:Default::default()}
    }
}

// A broad stereo source keeps the opposite ear audible even at a 90° turn.
// Distance and door occlusion are shared with the desktop mix.
fn spatial(delta: Vec3, forward: Vec3, right: Option<Vec3>) -> (Option<i8>, f32) {
    let Some(right) = right else { return (None, 1.); };
    let dir = delta.normalize_or_zero();
    let pan = (dir.dot(right).clamp(-1.,1.) * 78.).round() as i8;
    (Some(pan), 1. + 0.26 * dir.dot(forward).clamp(-1.,0.))
}

#[test]
fn tv_tracks_head_turns_and_returns_to_desktop_stereo() {
    let space = |d| spatial(d, Vec3::NEG_Z, Some(Vec3::X));
    assert_eq!(space(Vec3::NEG_Z), (Some(0),1.));
    assert_eq!(space(Vec3::X), (Some(78),1.));
    assert_eq!(space(Vec3::NEG_X), (Some(-78),1.));
    assert!(space(Vec3::Z).1<1.);
    assert_eq!(space(Vec3::ZERO), (Some(0),1.));
    assert_eq!(spatial(Vec3::Z,Vec3::NEG_Z,None), (None,1.));
}

fn stamp(time:f64)->String {
    let n=time as u64;
    if n>=3600 { format!("{}:{:02}:{:02}",n/3600,n/60%60,n%60) }
    else { format!("{}:{:02}",n/60,n%60) }
}

impl Tv {
    pub fn lampa(&self)->bool { self.session.as_ref().is_some_and(|s|s.lampa) }

    pub fn picture(&self)->Option<Picture> {
        self.session.as_ref()?.state.lock().ok()?.picture.clone()
    }

    pub fn playing(&self)->bool {
        self.session.as_ref().is_some_and(|s|s.state.lock().is_ok_and(|v|v.loaded && !v.paused && !v.ended))
    }

    pub fn leave(&mut self) {
        self.watching=false;
        self.pointer=Default::default();
        self.session=None;
        self.picker=None;
        #[cfg(any(windows,target_os="linux"))] {self.cast=Default::default();}
        self.visible=false;
        self.url.clear();
        self.title.clear();
        self.status=None;
    }

    fn send(&self,command:Command) {
        if let Some(session)=&self.session { let _=session.tx.send(command); }
    }

    fn begin(&mut self,source:Option<String>,title:String) {
        let (tx,rx)=mpsc::channel();
        let lampa=source.is_none();
        let state=Shared::default();
        let output=state.clone();
        let gain=self.volume;
        match std::thread::Builder::new().name("room-tv".into()).spawn(move || {
            let result=match source {
                Some(url)=>mpv::play(url,gain,rx,&output),
                None=>lampa::play(gain,rx,&output),
            };
            let mut s=output.lock().unwrap();
            s.message=result.err();
            s.ended=true;
        }) {
            Ok(_)=>{
                self.pointer=Default::default();
                self.session=Some(Session{tx,state,gain,lampa,painting:true,live:false,
                    #[cfg(any(windows,target_os="linux"))] cast_mouse:None,
                    #[cfg(all(windows,feature="vr"))] application_audio:None});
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

    pub fn tick(&mut self,eye:Vec3,forward:Vec3,door_open:bool,bath_open:bool,right:Option<Vec3>)->Option<String> {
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
        let (pan,rear)=spatial(delta,forward,right);
        let gain=(self.volume as f32*barrier*rear*(3.25/distance.max(3.25))).round() as u8;
        if !session.live && session.gain!=gain {
            let _=session.tx.send(Command::Volume(gain));
            session.gain=gain;
        }
        let mut state=session.state.lock().ok()?;
        if !session.live {state.pan=pan;}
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
                p.with_clip_rect(b.shrink(2.)).text(b.center(),Align2::CENTER_CENTER,label,font(14.),if !enabled {Ink::GRAY} else if primary {dark} else {white});
                enabled && resp.clicked()
            };
            p.rect_filled(Rect::from_min_size(origin,size),18.,Ink::from_rgba_unmultiplied(25,30,39,247));
            #[cfg(any(windows,target_os="linux"))]
            {
                if self.cast.draw(ui,button,r){return;}
                if button(ui,8,r(192.,13.,185.,31.),tr("Экран или окно","Screen or window"),false,self.picker.is_none()){
                    self.cast.refresh();
                    return;
                }
            }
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
            if self.session.as_ref().is_some_and(|s|s.live){
                let label=tr("Трансляция с ПК · только изображение","Live from PC · video only");
                #[cfg(all(windows,feature="vr"))]
                let label=if self.session.as_ref().is_some_and(|s|s.application_audio.is_some()) && crate::ui::vr_audio::headset().is_some() {
                    tr("Звук приложения · все вкладки","App audio · all tabs")
                } else {label};
                p.text(at(22.,165.),Align2::LEFT_CENTER,label,font(15.),accent);
                #[cfg(any(windows,target_os="linux"))]
                if let Some(tip)=self.session.as_ref().and_then(|s|s.cast_mouse.as_ref()).and_then(|m|m.feedback()){
                    p.text(at(22.,128.),Align2::LEFT_CENTER,tip,font(13.),pale);
                }
                #[cfg(all(windows,feature="vr"))]
                if crate::ui::vr_audio::headset().is_some() {
                    let tip=if self.session.as_ref().is_some_and(|s|s.application_audio.is_some()){
                        tr("Триггер — клик. Меню — на рамке ТВ.","Trigger to click. Aim at bezel for menu.")
                    }else{tr("Для звука в шлеме выберите окно","Select a window for headset audio")};
                    p.text(at(22.,192.),Align2::LEFT_CENTER,tip,font(14.),pale);
                }
                if button(ui,9,r(432.,152.,220.,48.),tr("Остановить показ","Stop sharing"),true,true){
                    self.session=None;self.title.clear();self.status=None;
                }
                return;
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
