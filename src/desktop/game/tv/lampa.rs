//! Only the hidden Lampa window sends pixels. There is no desktop capture or TCP listener.
use super::{Command,Shared,tr};
use super::super::{Mat4,Vec3,vec3};
use eframe::egui::{self,Align2,Color32 as Ink,FontId,Key,Pos2,Rect,Sense,Vec2,vec2};
use super::super::screens::{WIDTH,HEIGHT};
use serde_json::json;
use std::io::{BufRead,BufReader,Read,Write};
use std::path::PathBuf;
use std::process::{ChildStdout,Stdio};
use std::sync::{Arc,mpsc::{Receiver,RecvTimeoutError}};
use std::time::{Duration,Instant};

const STARTUP:Duration=Duration::from_secs(60);

#[derive(Default)]
pub(super) struct Pointer {
    hover:Option<(u32,u32)>,
    pub(super) down:bool,
    pulse:Option<(Pos2,f64)>,
    back:Option<Instant>,
}

fn loading(line:&[u8])->Option<String> {
    let mut fields=std::str::from_utf8(line.strip_prefix(b"OA-LOAD ")?).ok()?.split_ascii_whitespace();
    let stage=fields.next()?;
    Some(match stage {
        "boot"=>tr("Запускаю Electron…","Starting Electron…"),
        "window"=>tr("Создаю экран телевизора…","Creating TV surface…"),
        "page"=>tr("Открываю Lampa…","Opening Lampa…"),
        "retry"=>tr("Повторяю загрузку…","Retrying…"),
        "frame"=>tr("Ожидаю изображение…","Waiting for picture…"),
        _=>return None,
    }.to_owned())
}

pub(super) fn executable()->PathBuf {
    if let Some(path)=std::env::var_os("OPENANIMATES_ELECTRON").map(PathBuf::from).filter(|p|p.is_absolute()) {
        return path;
    }
    #[cfg(target_os="macos")]
    {
        let path=PathBuf::from("/Applications/Electron.app/Contents/MacOS/Electron");
        if path.is_file() { return path; }
    }
    #[cfg(target_os="windows")]
    if let Some(path)=std::env::current_exe().ok().and_then(|p|p.parent().map(|dir|dir.join("electron/electron.exe"))) {
        if path.is_file() { return path; }
    }
    PathBuf::from(if cfg!(target_os="windows") {"electron.exe"} else {"electron"})
}

// Same corner order and UVs as the glass quad in hall.py.
fn at_pixel(screen:Rect,matrix:Mat4,point:Pos2)->Option<(u32,u32)> {
    let p=(point-screen.center())*2.;
    let ndc=vec3(p.x/screen.width(),-p.y/screen.height(),0.);
    let inv=matrix.inverse();
    let start=inv.project_point3(ndc-Vec3::Z);
    let dir=inv.project_point3(ndc)-start;
    screen_pixel(start,dir).map(|(_,pixel)|pixel)
}

pub(super) fn screen_pixel(start:Vec3,dir:Vec3)->Option<(Vec3,(u32,u32))> {
    if dir.x<0.00001 || start.x>=3.729 { return None; }
    let hit=start+dir*((3.729-start.x)/dir.x);
    let u=(hit.z-6.33)/2.24;
    let v=(2.145-hit.y)/1.26;
    if !(0.0..1.).contains(&u) || !(0.0..1.).contains(&v) { return None; }
    Some((hit,((u*WIDTH as f32) as u32,(v*HEIGHT as f32) as u32)))
}

impl super::Tv {
    fn key(&self,key:&str) {
        self.send(Command::Remote(json!({"op":"key","key":key})));
    }

    pub(in crate::ui::game) fn back(&mut self) {
        if self.pointer.back.is_some_and(|t|t.elapsed()<Duration::from_millis(70)) {return;}
        self.pointer.back=Some(Instant::now());
        self.key("Backspace");
    }

    pub(super) fn mouse(&self,kind:&str,scroll:Vec2) {
        // Release outside the page on cancellation. Releasing at the last
        // in-bounds point would activate a button after dragging away.
        let (x,y)=self.pointer.hover.map_or((-1,-1),|(x,y)|(x as i32,y as i32));
        self.send(Command::Remote(json!({"op":"mouse","kind":kind,"x":x,"y":y,
            "dx":-scroll.x.clamp(-480.,480.),"dy":-scroll.y.clamp(-480.,480.),"down":self.pointer.down})));
    }

    pub(super) fn hover(&mut self,at:Option<(u32,u32)>) {
        if self.pointer.hover!=at {
            self.pointer.hover=at;
            self.mouse("mouseMoved",Vec2::ZERO);
        }
    }

    pub(in crate::ui::game) fn release_mouse(&mut self) {
        self.hover(None);
        if std::mem::take(&mut self.pointer.down) { self.mouse("mouseReleased",Vec2::ZERO); }
        self.pointer.pulse=None;
    }

    pub(super) fn remote(&mut self,host:&egui::Ui,screen:Rect,matrix:Mat4,open:bool) {
        let ctx=host.ctx();
        let k=((screen.width()-18.)/696.).min(screen.height()/480.).clamp(0.35,1.20);
        let size=vec2(696.,54.)*k;
        let pos=screen.center_bottom()-vec2(size.x*0.5,size.y+12.*k);
        let bar=Rect::from_min_size(pos,size);
        let wait=self.picture().is_none();
        if open {
            ctx.input(|i|{
                if !i.focused || i.key_pressed(Key::Escape) {
                    self.release_mouse();
                    if i.focused { self.visible=false; }
                    return;
                }
                if wait { return; }
                if i.pointer.secondary_pressed() { self.back(); }
                let pixel=|pos:Pos2| if bar.contains(pos) {None} else {at_pixel(screen,matrix,pos)};
                for event in &i.events {
                    match event {
                        egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,..}=>{
                            let at=pixel(*pos);
                            self.hover(at);
                            if *pressed && at.is_some() && !self.pointer.down {
                                self.pointer.down=true;
                                self.pointer.pulse=Some((*pos,i.time));
                                self.mouse("mousePressed",Vec2::ZERO);
                            } else if !pressed && std::mem::take(&mut self.pointer.down) {
                                self.mouse("mouseReleased",Vec2::ZERO);
                            }
                        }
                        egui::Event::PointerGone=>self.release_mouse(),
                        egui::Event::Key{key,pressed:true,modifiers,..} if !modifiers.command && !modifiers.alt=>{
                            let name=match key {
                                Key::ArrowUp=>"ArrowUp",Key::ArrowDown=>"ArrowDown",
                                Key::ArrowLeft=>"ArrowLeft",Key::ArrowRight=>"ArrowRight",
                                Key::Enter=>"Enter",Key::Backspace=>"Backspace",Key::Tab=>"Tab",
                                Key::Delete=>"Delete",Key::Space=>"Space",_=>continue,
                            };
                            self.key(name);
                        }
                        egui::Event::Text(value)|egui::Event::Paste(value) if value!=" "=>{
                            let value=value.chars().take(512).collect::<String>();
                            self.send(Command::Remote(json!({"op":"text","value":value})));
                        }
                        _=>{}
                    }
                }
                self.hover(i.pointer.hover_pos().and_then(pixel));
                if self.pointer.hover.is_some() && i.raw_scroll_delta!=Vec2::ZERO {
                    self.mouse("wheel",i.raw_scroll_delta);
                }
                if self.pointer.down && !i.pointer.primary_down() {self.release_mouse();}
            });
        }
        if !self.visible {return;}
        if self.pointer.hover.is_some() {
            let icon=self.session.as_ref().and_then(|s|Some(s.state.lock().ok()?.cursor)).unwrap_or_default();
            ctx.set_cursor_icon(icon);
        }
        if let Some((point,start))=self.pointer.pulse {
            let t=ctx.input(|i|((i.time-start)/0.24).clamp(0.,1.)) as f32;
            if t<1. {
                let radius=(5.+14.*t)*k;
                host.painter().circle_stroke(point,radius,egui::Stroke::new(2.*k,
                    Ink::from_rgba_unmultiplied(151,255,225,(230.*(1.-t)) as u8)));
                ctx.request_repaint();
            } else {self.pointer.pulse=None;}
        }
        if wait {
            let p=host.painter();
            let at=screen.center()-vec2(0.,screen.height()*0.05);
            let label=self.session.as_ref().and_then(|s|s.state.lock().ok()?.message.clone())
                .unwrap_or_else(||tr("Запускаю Lampa…","Starting Lampa…").into());
            p.text(at,Align2::CENTER_CENTER,label,
                FontId::proportional(21.*k),Ink::from_rgb(170,230,207));
        }
        egui::Area::new(egui::Id::new("lampa-remote")).order(egui::Order::Foreground)
            .fixed_pos(pos).default_size(size).movable(false).fade_in(false).show(ctx,|ui|{
            ui.set_min_size(size);
            let p=ui.painter().clone();
            let rect=|x,w|Rect::from_min_size(pos+vec2(x,8.)*k,vec2(w,38.)*k);
            let white=Ink::from_rgb(248,246,241);
            let mint=Ink::from_rgb(170,230,207);
            let button=|x:f32,w:f32,title:&str|{
                let area=rect(x,w);
                let resp=ui.interact(area,ui.id().with(x.to_bits()),Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let held=resp.is_pointer_button_down_on();
                p.rect_filled(area,8.,if held {mint} else if resp.hovered(){Ink::from_rgb(68,79,95)}else{Ink::from_rgb(46,54,67)});
                p.text(area.center(),Align2::CENTER_CENTER,title,FontId::proportional(14.*k),if held {Ink::BLACK} else {white});
                resp.clicked()
            };
            p.rect_filled(bar,16.,Ink::from_rgba_unmultiplied(25,30,39,247));
            p.text(rect(14.,90.).center(),Align2::CENTER_CENTER,if wait {"Lampa…"} else {"Lampa"},
                FontId::proportional(20.*k),mint);
            if button(112.,82.,tr("Назад","Back")) { self.back(); }
            p.text(rect(202.,145.).center(),Align2::CENTER_CENTER,tr("ЛКМ · ПКМ назад","Click · RMB back"),FontId::proportional(14.*k),white);
            if button(354.,37.,"−") {self.volume=self.volume.saturating_sub(5);}
            p.text(rect(392.,54.).center(),Align2::CENTER_CENTER,format!("{}%",self.volume),FontId::proportional(14.*k),white);
            if button(447.,37.,"+") {self.volume=(self.volume+5).min(100);}
            if button(493.,79.,tr("Стоп","Stop")) {
                self.release_mouse();
                self.session=None;
                self.title.clear();
            }
            if button(580.,108.,tr("Скрыть  Esc","Hide  Esc")) {
                self.release_mouse();
                self.visible=false;
            }
        });
    }
}

fn frames(output:ChildStdout,state:&Shared)->std::io::Result<()> {
    let mut pipe=BufReader::new(output);
    let mut reuse=None;
    let mut line=Vec::new();
    loop {
        // Electron launchers can print diagnostics to stdout. Only scan
        // between frames, never inside the fixed-size bitmap payload.
        line.clear();
        if pipe.by_ref().take(8192).read_until(b'\n',&mut line)?==0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        if let Some(message)=loading(&line) {
            state.lock().unwrap().message=Some(message);
            continue;
        }
        if let Some(kind)=line.strip_prefix(b"OA-CURSOR ") {
            use egui::CursorIcon;
            state.lock().unwrap().cursor=match kind {
                b"hand\n"=>CursorIcon::PointingHand,
                b"text\n"=>CursorIcon::Text,
                b"wait\n"=>CursorIcon::Wait,
                b"grab\n"=>CursorIcon::Grab,
                b"grabbing\n"=>CursorIcon::Grabbing,
                _=>CursorIcon::Default,
            };
            continue;
        }
        if !line.ends_with(b"OA-TV\n") { continue; }
        let mut bytes=reuse.take().unwrap_or_else(||vec![0u8;WIDTH*HEIGHT*4]);
        pipe.read_exact(&mut bytes)?;
        let mut s=state.lock().unwrap();
        s.loaded=true;
        s.message=None;
        let old=s.picture.replace(Arc::new(bytes));
        drop(s);
        reuse=old.and_then(|frame|Arc::try_unwrap(frame).ok());
    }
}

pub(super) fn play(mut gain:u8,rx:Receiver<Command>,state:&Shared)->Result<(),String> {
    let Some(url)=super::lampac::prepare(state,&rx,&mut gain)? else {return Ok(())};
    state.lock().unwrap().message=None;
    let dir=tempfile::Builder::new().prefix("openanimates-tv-").tempdir().map_err(|e|e.to_string())?;
    let script=dir.path().join("lampa.cjs");
    std::fs::write(&script,include_bytes!("lampa.cjs")).map_err(|e|e.to_string())?;
    let mut app=std::process::Command::new(executable());
    app.arg(script).arg(gain.to_string()).env("OPENANIMATES_LAMPA_URL",url.as_str())
        .env_remove("ELECTRON_RUN_AS_NODE").env_remove("NODE_OPTIONS").env_remove("NODE_PATH")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        app.creation_flags(0x08000000);
    }
    let missing=tr("Нужен Electron. Укажи путь в OPENANIMATES_ELECTRON",
                   "Electron required. Set OPENANIMATES_ELECTRON to its path");
    let mut child=app.spawn().map_err(|e|format!("{missing} ({e})"))?;
    let output=child.stdout.take().unwrap();
    let mut input=child.stdin.take().unwrap();
    let start=Instant::now();
    std::thread::scope(|scope| {
        let reader=scope.spawn(move ||frames(output,state));
        #[cfg(all(windows,feature="vr"))]
        let mut generation=0;
        let mut applied=None;
        let result=loop {
            let pan=state.lock().unwrap().pan;
            if applied!=pan {
                let msg=json!({"op":"pan","value":pan});
                if writeln!(input,"{msg}").is_err(){break Err(None);}
                applied=pan;
            }
            #[cfg(all(windows,feature="vr"))]
            if generation!=crate::ui::vr_audio::generation(){
                generation=crate::ui::vr_audio::generation();
                let msg=json!({"op":"sink","name":crate::ui::vr_audio::name()});
                if writeln!(input,"{msg}").is_err(){break Err(None);}
            }
            if reader.is_finished() || child.try_wait().ok().flatten().is_some() { break Err(None); }
            if start.elapsed()>Duration::from_secs(15) {
                let s=state.lock().unwrap();
                if !s.loaded && s.message.is_none() {
                    break Err(Some(tr("Electron не ответил. Проверь OPENANIMATES_ELECTRON",
                                      "Electron did not respond. Check OPENANIMATES_ELECTRON")));
                }
                if !s.loaded && start.elapsed()>STARTUP {
                    break Err(Some(tr("Lampa не передала изображение","Lampa did not send a picture")));
                }
            }
            let message=match rx.recv_timeout(Duration::from_millis(75)) {
                Err(RecvTimeoutError::Disconnected)=>break Ok(()),
                Err(RecvTimeoutError::Timeout)=>continue,
                Ok(Command::Remote(message))=>message,
                Ok(Command::Volume(value))=>json!({"op":"volume","value":value}),
                Ok(Command::Pause(_)|Command::Seek(_))=>continue,
            };
            if writeln!(input,"{message}").is_err() {
                break Err(None);
            }
        };
        // EOF asks Electron to flush the private profile and quit. Bound the
        // shutdown time even if a page or the renderer has stopped responding.
        drop(input);
        let deadline=Instant::now()+Duration::from_millis(950);
        while Instant::now()<deadline && matches!(child.try_wait(),Ok(None)) {
            std::thread::sleep(Duration::from_millis(20));
        }
        if !matches!(child.try_wait(),Ok(Some(_))) { let _=child.kill(); }
        let code=child.wait().ok().and_then(|s|s.code());
        let _=reader.join();
        result.map_err(|reason| {
            let message=reason.unwrap_or_else(||match code {
                Some(2)=>tr("Ошибка запуска Electron","Electron initialization failed"),
                Some(3)=>tr("Процесс отрисовки Lampa завершился","Lampa renderer exited"),
                Some(4)=>tr("Неверный размер кадра Lampa","Invalid Lampa frame size"),
                Some(5)=>tr("Не удалось открыть страницу Lampa","Could not open the Lampa page"),
                Some(6)=>tr("Lampa не передала изображение","Lampa did not send a picture"),
                Some(8)=>tr("Не удалось скачать скрипт Lampa","Could not download the Lampa script"),
                _=>tr("Потеряна связь с Lampa","Lost connection to Lampa"),
            });
            let stage=state.lock().ok().and_then(|s|s.message.clone());
            eprintln!("OpenANImates Lampa: {message} (exit {code:?}, stage {stage:?})");
            match (reason,stage) {
                (Some(_),Some(last))=>format!("{message} · {last}"),
                _=>message.to_owned(),
            }
        })
    })
}
