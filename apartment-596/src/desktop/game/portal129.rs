//! Explicitly enabled Windows desktop shortcut. Only the existing local mirror reads pixels.
use super::*;
use raw_window_handle::{HasWindowHandle,RawWindowHandle};
use std::{sync::mpsc, time::{Instant,Duration}};
use windows_sys::Win32::{Foundation::HWND,UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::{RegisterHotKey,UnregisterHotKey,MOD_NOREPEAT,VK_F8}}};

fn tracing()->bool{cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_PORTAL129").is_some()}
use windows_sys::Win32::{Foundation::{POINT,RECT},Graphics::{Gdi::ClientToScreen,
    Dwm::{DwmSetWindowAttribute,DwmFlush,DWMWA_TRANSITIONS_FORCEDISABLED}}};

// This flag is write-only on Windows. Our own game window starts with the default (false).
struct Transitions { hwnd:isize }
impl Transitions {
    fn suppress(hwnd:isize)->Option<Self>{
        let attr=DWMWA_TRANSITIONS_FORCEDISABLED as u32;
        unsafe {
            if DwmSetWindowAttribute(hwnd as HWND,attr,(&1i32 as *const i32).cast(),4)<0 {return None;}
        }
        Some(Self{hwnd})
    }
}
impl Drop for Transitions {
    fn drop(&mut self){
        unsafe {DwmSetWindowAttribute(self.hwnd as HWND,DWMWA_TRANSITIONS_FORCEDISABLED as u32,
            (&0i32 as *const i32).cast(),4);}
    }
}

fn client_rect(hwnd:isize)->Option<egui::Rect>{
    let win=hwnd as HWND;
    let mut rc=RECT::default();
    let mut origin=POINT::default();
    unsafe{
        if IsIconic(win)!=0 || GetClientRect(win,&mut rc)==0 || ClientToScreen(win,&mut origin)==0 {return None;}
    }
    let size=egui::vec2((rc.right-rc.left) as f32,(rc.bottom-rc.top) as f32);
    (size.min_elem()>0.).then(||egui::Rect::from_min_size(egui::pos2(origin.x as f32,origin.y as f32),size))
}

// Map the actual pixel rectangle underneath the client to the LCD. Never sample another display.
fn viewport_match(screen:egui::Rect,window:egui::Rect,content:egui::Vec2)->Option<(Vec3,f32)>{
    if !screen.contains_rect(window) || screen.size().min_elem()<=0. || window.size().min_elem()<=0.{return None;}
    let uv=(window.center()-screen.center())/screen.size();
    let offset=vec3(0.784*content.x*uv.x,-0.441*content.y*uv.y,0.);
    Some((offset,0.2205*content.y*window.height()/screen.height()))
}

struct Shortcut {
    hwnd:isize,
    key:u8,
    events:mpsc::Receiver<(bool,Option<(i32,i32)>,Option<(isize,u32)>)>,
    stop:mpsc::Sender<()>,
    worker:Option<std::thread::JoinHandle<()>>,
}
impl Drop for Shortcut {
    fn drop(&mut self){
        let _=self.stop.send(());
        if let Some(t)=self.worker.take(){let _=t.join();}
    }
}
impl Shortcut {
    fn new(key:u8,ctx:egui::Context,hwnd:isize)->Self{
        let (tx,events)=mpsc::channel();
        let (stop,halt)=mpsc::channel();
        // A minimized winit window may never repaint. Wake it from the hotkey thread.
        let worker=std::thread::spawn(move||unsafe{
            let null=std::ptr::null_mut();
            if RegisterHotKey(null,1,MOD_NOREPEAT,u32::from(VK_F8)-u32::from(key))==0 {
                drop(tx);ctx.request_repaint();return;
            }
            let transitions=Transitions::suppress(hwnd);
            if tracing(){
                eprintln!("PORTAL131_DWM suppressed={}",transitions.is_some());
                extern "system" {fn GetCurrentThreadId()->u32;}
                eprintln!("PORTAL129_READY tid={} key={}",GetCurrentThreadId(),8-key);
            }
            let win=hwnd as HWND;
            let mut msg:MSG=std::mem::zeroed();
            while let Err(mpsc::RecvTimeoutError::Timeout)=halt.recv_timeout(Duration::from_millis(25)){
                if PeekMessageW(&mut msg,null,WM_HOTKEY,WM_HOTKEY,PM_REMOVE)==0{continue;}
                let fg=GetForegroundWindow();
                let enter=IsIconic(win)!=0 || fg!=win;
                let mut pid=0;
                if enter && !fg.is_null() && fg!=win {GetWindowThreadProcessId(fg,&mut pid);}
                let previous=(pid!=0).then_some((fg as isize,pid));
                let mut p=POINT::default();
                let cursor=(enter && GetCursorPos(&mut p)!=0).then_some((p.x,p.y));
                if tx.send((enter,cursor,previous)).is_err(){break;}
                if enter {
                    if IsIconic(win)!=0{
                        ShowWindowAsync(win,SW_RESTORE);
                        // Let the UI thread restore the window before requesting activation.
                        for _ in 0..25 {
                            if IsIconic(win)==0 {break;}
                            std::thread::sleep(Duration::from_millis(4));
                        }
                    }
                    SetForegroundWindow(win);
                }
                ctx.request_repaint();
            }
            UnregisterHotKey(null,1);
        });
        Self{hwnd,key,events,stop,worker:Some(worker)}
    }
}
#[derive(Default)]
pub(super) struct Portal {
    shortcut:Option<Shortcut>,
    failed:bool,
    pub(super) leaving:bool,
    present:Option<f64>,
    cursor:Option<(i32,i32)>,
    previous_window:Option<(isize,u32)>,
    previous_room:Option<(Vec3,f32,f32)>,
    borderless:bool,
    origin:Option<(Vec3,Quat)>,
    glance:Option<Instant>,
    owned:Option<usize>,
    pub(super) travel:Option<Travel>,
}
pub(super) struct Travel {
    enter:bool,
    requested:Instant,
    started:Option<Instant>,
    seconds:f32,
    zoom:f32,
    last:Option<Instant>,
}
fn duration(speed:u8)->f32{match speed{1=>1.2,2=>0.,3=>2.,_=>0.4}}
fn ramp(t:f32,a:f32,b:f32)->f32{smooth(((t-a)/(b-a)).clamp(0.,1.))}

// DeskShared mesh, materials 94 and 97. The stand is lower than the LCD centre.
const LCD_Y:f32=1.2295;
fn camera(i:usize,t:f32,eye:Vec3,rot:Quat,fov:f32,aspect:f32,cinema:bool,inertia:bool,content:egui::Vec2,aligned:Option<(Vec3,f32)>)->(Vec3,Mat4){
    let t=t.clamp(0.,1.);
    let u=smooth(t);
    let distance=0.50;
    let x=control::center_x(i);
    let panel=vec3(x,LCD_Y,-2.596+distance);
    let mut pos=eye.lerp(panel,u);
    let mut look=rot.slerp(Quat::IDENTITY,u);
    if cinema {
        // Retract before turning away from the LCD. The mirrored path works on both desks.
        let reach=ramp(t,0.12,0.95);
        pos=eye.lerp(panel,reach);
        let arc=4.*reach*(1.-reach);
        pos+=vec3(-x*0.085,0.033,0.076)*arc;
        let nod=ramp(t,0.,0.235)*(1.-ramp(t,0.32,0.66));
        let settle=if inertia {ramp(t,0.,0.12)*(1.-ramp(t,0.12,0.28))}else{0.};
        pos+=vec3(0.,-0.009,0.029)*settle;
        look=Quat::from_rotation_y(-x*0.32*arc)*look
            *Quat::from_rotation_x(-0.295*nod+0.022*settle)
            *Quat::from_rotation_z(if inertia{x*0.026*arc}else{0.});
    }
    let half=(0.2205*content.y).max(0.392*content.x/aspect);
    let end=2.*(half*0.998/distance).atan();
    let mut angle=fov+(end-fov)*u;
    if let Some((offset,h))=aligned {
        let blend=ramp(t,0.54,1.);
        pos+=offset*blend;
        angle+=(2.*(h/distance).atan()-end)*blend;
    }
    let projection=Mat4::perspective_rh_gl(angle,aspect,0.035,96.);
    (pos,projection*Mat4::look_to_rh(pos,look*Vec3::NEG_Z,look*Vec3::Y))
}
impl Room{
    pub(super) fn swap_portal_side140(&mut self){
        self.desktop_options.right=!self.desktop_options.right;
        self.portal.owned=self.portal.owned.map(|i|1-i);
    }
    pub(in crate::ui) fn desktop_sources138()->Vec<(u64,String)> {
        super::screens::Displays::portal_sources()
    }
    fn restore_cursor(&mut self){
        if let Some((x,y))=self.portal.cursor.take(){
            unsafe{
                use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint,MONITOR_DEFAULTTONULL};
                if !MonitorFromPoint(POINT{x,y},MONITOR_DEFAULTTONULL).is_null(){
                    let ok=SetCursorPos(x,y)!=0;
                    if tracing(){
                        let mut point=POINT::default();
                        let matched=ok && GetCursorPos(&mut point)!=0 && (point.x,point.y)==(x,y);
                        eprintln!("PORTAL132_CURSOR matched={matched}");
                    }
                }
            }
        }
    }
    pub(super) fn arrival_glance(&self)->f32{
        let Some(at)=self.portal.glance else{return 0.};
        let t=at.elapsed().as_secs_f32();
        ramp(t,0.,0.32)*(1.-ramp(t,1.05,1.65))
    }
    pub(super) fn close_monitor(&self)->Option<usize>{
        let t=self.portal.travel.as_ref()?;
        (t.zoom>0.38 && t.seconds>0. && !self.portal.leaving).then_some(self.desktop_options.right as usize)
    }
    pub(super) fn transition_shade(&self)->f32{
        let Some(t)=self.portal.travel.as_ref() else{return 0.};
        if self.portal.origin.is_none() || t.enter{return 0.;}
        ramp(t.zoom,0.,0.072)*(1.-ramp(t.zoom,0.091,0.18))
    }
    pub(in crate::ui) fn desktop_key_error(&self)->bool{self.portal.failed}
    pub(super) fn portal_camera(&self,fov:f32,aspect:f32)->Option<(Vec3,Mat4)>{
        let t=self.portal.travel.as_ref()?;
        if !t.enter && t.zoom<0.082 {
            if let Some((eye,look))=self.portal.origin{
                let direction=look*Vec3::NEG_Z;
                let from=eye+direction*(0.02*ramp(t.zoom,0.,0.082));
                return Some((from,Mat4::perspective_rh_gl(fov,aspect,0.035,96.)*Mat4::look_to_rh(from,direction,Vec3::Y)));
            }
        }
        let d=self.desktop_options;
        let i=d.right as usize;
        let content=self.displays.content(i).size();
        let aligned=self.portal.shortcut.as_ref().and_then(|s|{
            viewport_match(self.displays.desktop_rect(i)?,client_rect(s.hwnd)?,content)
        });
        let (eye,view)=camera(i,t.zoom,self.eye,self.rotation(),fov,aspect,t.seconds==2.,!d.no_inertia,content,aligned);
        let rig=self.desk_matrix141(i,ramp(t.zoom,0.35,1.));
        Some((rig.transform_point3(eye),view*rig.inverse()))
    }
    pub(super) fn cinema_zoom(&self)->Option<f32>{
        self.portal.travel.as_ref().filter(|t|t.seconds==2.).map(|t|t.zoom)
    }
    pub(super) fn desk_pose(&self,pose:&mut interior::Pose)->bool{
        let Some(t)=self.cinema_zoom() else{return false};
        if !self.desktop_options.no_inertia{
            pose.joints[0]+=0.028*ramp(t,0.,0.12)*(1.-ramp(t,0.12,0.28));
        }
        if self.desktop_options.no_desk_hands{return false;}
        let palm=|x:f32,y:f32,z:f32,start:f32|{
            let a=ramp(t,start,start+0.27);
            let lift=4.*a*(1.-a);
            let pos=vec3(x,y,z)+vec3(-x*0.19,-0.034,0.225)*(1.-a)+vec3(0.,0.074,0.)*lift;
            let rot=Quat::from_rotation_y(-x*0.42)*Quat::from_rotation_x(-0.18*lift);
            (Mat4::from_rotation_translation(rot,pos),ramp(t,start,start+0.10))
        };
        let (right,r)=palm(0.307,0.85,-2.332,0.035);
        let (left,l)=palm(-0.157,0.851,-2.337,0.091);
        if r+l<0.002{return false;}
        pose.hand=right;
        pose.support=left;
        pose.contact=[23.,r,l,0.];
        true
    }
    #[cfg(feature="room-dev")]
    pub(super) fn portal_fixture(&mut self){
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return;}
        let Some(v)=std::env::var("OPENANI_QA_CINEMA130").ok().and_then(|s|s.parse::<f32>().ok()) else{return};
        self.desktop_options.speed=3;
        self.desktop_options.right=v<0.;
        self.seat_at_desk();
        self.portal.travel=Some(Travel{enter:true,last:None,requested:Instant::now(),started:None,seconds:2.,zoom:v.abs()});
    }
    fn seat_at_desk(&mut self){
        self.seat=Some(Object::Chair);
        self.standing=vec3(0.,1.58,-0.455);
        self.hips=self.chair_hips();
        self.eye=self.hips+vec3(0.,1.22,-0.095);
        self.sitting=1.;
        self.yaw=0.;
        self.pitch=self.settings.gesture.chair_pitch_degrees.to_radians();
        self.previous_pointer=None;
    }
    pub(in crate::ui) fn desktop_tick(&mut self,ctx:&egui::Context,frame:&eframe::Frame,game:bool,blocked:bool){
        let opt=self.desktop_options;
        let i=opt.right as usize;
        let enabled=game && opt.enabled && !self.displays.private();
        if let Some(old)=self.portal.owned{
            if !enabled || old!=i || !self.displays.mirroring(old) || self.displays.portal_source(old)!=opt.source {
                if self.displays.mirroring(old){self.displays.stop_portal(old);}
                self.portal.owned=None;
            }
        }
        if self.portal.borderless && (!enabled || (self.portal.travel.is_none() && self.portal.shortcut.as_ref().is_some_and(|s|unsafe{IsIconic(s.hwnd as HWND)==0}))){
            if game {ctx.send_viewport_cmd(Cmd::Decorations(true));}
            self.portal.borderless=false;
        }
        if !enabled {
            if self.portal.shortcut.is_some(){self.portal=Default::default();}
            return;
        }
        let key=opt.key.min(2);
        if self.portal.shortcut.as_ref().map(|s|s.key)!=Some(key){
            self.portal.shortcut=None;
            let Ok(handle)=frame.window_handle() else{return};
            let RawWindowHandle::Win32(win)=handle.as_raw() else{return};
            self.portal.shortcut=Some(Shortcut::new(key,ctx.clone(),win.hwnd.get()));
            self.portal.failed=false;
        }
        let press=self.portal.shortcut.as_ref().unwrap().events.try_recv();
        if matches!(press,Err(mpsc::TryRecvError::Disconnected)){self.portal.failed=true;}
        if self.portal.leaving {
            self.portal.leaving=false;
            self.portal.travel=None;
        }
        // Do not steal focus when the user has already switched to another application.
        if let Some(s)=self.portal.shortcut.as_ref().filter(|_|self.portal.travel.is_none()){
            let hwnd=s.hwnd as HWND;
            if unsafe{IsIconic(hwnd)!=0} {
                if let Some((previous,pid))=self.portal.previous_window.take(){
                    unsafe {
                        let previous=previous as HWND;
                        let foreground=GetForegroundWindow();
                        let mut current_pid=0;
                        if IsWindowVisible(previous)!=0 && IsIconic(previous)==0
                            && GetWindowThreadProcessId(previous,&mut current_pid)!=0 && current_pid==pid
                            && (foreground==hwnd || foreground.is_null() || foreground==GetDesktopWindow()
                                || foreground==GetShellWindow()) {SetForegroundWindow(previous);}
                    }
                }
            }
        }
        // Viewport commands may run before swap_buffers. Allow the last LCD frame to
        // reach the compositor before minimizing. Never stall a skipped or instant cut.
        if let Some(frame_time)=self.portal.present {
            ctx.request_repaint();
            if ctx.input(|i|i.time)==frame_time {return;}
            self.portal.present=None;
            if press.is_err() {
                unsafe {DwmFlush();}
                self.portal.leaving=true;
                self.displays.pause_portal();
                self.restore_cursor();
                ctx.send_viewport_cmd(Cmd::Minimized(true));
                if tracing(){eprintln!("PORTAL131_PRESENTED");}
                return;
            }
        }
        let skip=press.is_ok() && self.portal.travel.is_some();
        if let Ok((enter,cursor,previous))=press {
            let speed=if enter {opt.speed} else {opt.exit_speed.unwrap_or(opt.speed)};
            if !skip {

                let own_startup=self.portal.owned==Some(i) && self.displays.mirroring(i) && !self.displays.ready(i);
                if blocked || self.interactions.reserved() || self.carry.is_some() || self.kit.in_hand() || self.panel_open() || (self.displays.choosing() && !own_startup) || self.motion.is_some() || self.wheel.is_some()
                    || self.flight.is_some() || self.decor.visible || self.chess.viewing() || self.tv.visible
                    || self.seat.is_some_and(|s|s!=Object::Chair) || self.airtime>0. || !self.pointer.looking()
                    || self.holding() || self.busy_hand() || self.phone.held || self.remote.held || self.drink.held
                    || self.kitchen.session.is_some() || self.kitchen.galley.recipe_hud.picking{
                    if tracing(){eprintln!("PORTAL129_BUSY blocked={blocked} choosing={} hand={} motion={}",self.displays.choosing(),self.busy_hand(),self.motion.is_some());}
                    let message=if self.drink.held {
                        if russian() {"Поставь кружку или напиток"} else {"Put down your drink"}
                    } else if self.kitchen.galley.recipe_hud.picking {
                        if russian() {"Закрой книгу рецептов"} else {"Close the recipe book"}
                    } else if blocked {
                        if russian() {"Закрой открытое меню"} else {"Close the open menu"}
                    } else {
                        if russian() {"Закончи действие и освободи руки"} else {"Finish your action and free your hands"}
                    };
                    self.notice(message.into());
                    return;
                }
                if enter {ctx.send_viewport_cmd(Cmd::Focus);}
                // Instant exit needs no preview. Starting a feed before minimizing
                // would leave the first frame pending and block the return shortcut.
                if (enter || duration(speed)>0.) && (!self.displays.mirroring(i) || opt.source.is_some() && self.displays.portal_source(i)!=opt.source) {
                    let powered=self.displays.powered();
                    self.displays.set_power(true);
                    let starting=match opt.source {
                        Some(id)=>self.displays.start_portal(i,id,frame),
                        None=>self.displays.start(i,frame),
                    };
                    if let Err(e)=starting{
                        self.displays.set_power(powered);
                        self.notice(e);
                        return;
                    }
                    self.portal.owned=Some(i);
                }
                if enter {
                    self.portal.cursor=cursor;
                    self.portal.previous_window=previous;
                } else {
                    self.portal.previous_room=(opt.resume_room_position && self.seat.is_none())
                        .then_some((self.eye,self.yaw,self.pitch));
                }
                if tracing() && std::env::var_os("OPENANI_QA_PORTAL136_LEGACY_FRAME").is_some() && opt.speed!=2 && !self.portal.borderless && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
                    && !ctx.input(|i|i.viewport().fullscreen.unwrap_or(false)) {
                    ctx.send_viewport_cmd(Cmd::Decorations(false));
                    self.portal.borderless=true;
                }
                self.portal.origin=(!enter && speed==3 && self.seat.is_none()).then(|| (self.eye,self.rotation()));
                if enter || self.seat.is_none(){self.seat_at_desk();}
                if tracing(){eprintln!("PORTAL129_START enter={enter} i={i} speed={}",opt.speed);}
                self.portal.travel=Some(Travel{enter,last:None,requested:Instant::now(),started:None,
                    seconds:duration(speed),zoom:if enter{1.}else{0.}});
            }
        }
        let Some(t)=self.portal.travel.as_mut() else{return};
        ctx.request_repaint();
        if t.enter && t.started.is_none() && t.seconds>0. && !skip && self.displays.ready(i)
            && !self.displays.updated_since(i,t.requested) && t.requested.elapsed()<Duration::from_millis(180){
            return;
        }
        if !self.displays.ready(i) && t.seconds>0. && !skip {
            if !self.displays.mirroring(i) || t.requested.elapsed()>Duration::from_secs(2){
                self.portal.travel=None;
                self.notice(if russian(){"Экран Windows недоступен"}else{"Windows display unavailable"}.into());
            }
            return;
        }
        // Do not skip the reveal when Windows or the GPU stalls on restore.
        let now=Instant::now();
        let gap=now.duration_since(t.last.replace(now).unwrap_or(now));
        let start=t.started.get_or_insert(now);
        *start+=gap.saturating_sub(Duration::from_millis(65));
        let elapsed=now.duration_since(*start).as_secs_f32();
        let u=if skip || t.seconds==0. {1.}else{(elapsed/t.seconds).min(1.)};
        t.zoom=if t.enter{1.-u}else{u};
        if u>=1.{
            if tracing(){
                eprintln!("PORTAL129_END enter={} skip={skip} elapsed={elapsed:.3} ready={} chair={}",t.enter,self.displays.ready(i),self.seat==Some(Object::Chair));
            }
            if t.enter {
                if let Some((eye,yaw,pitch))=self.portal.previous_room.take().filter(|_|opt.resume_room_position) {
                    if self.walkable(eye) {
                        self.seat=None;
                        self.sitting=0.;
                        self.eye=eye;
                        self.yaw=yaw;
                        self.pitch=pitch;
                        self.previous_pointer=None;
                    }
                } else {self.portal.glance=Some(Instant::now());}
                self.portal.travel=None;
                if self.portal.borderless {
                    ctx.send_viewport_cmd(Cmd::Decorations(true));
                    self.portal.borderless=false;
                }
            }
            else if !skip && t.seconds>0. && self.displays.ready(i) {
                self.portal.present=Some(ctx.input(|i|i.time));
                self.capture(ctx,false);
            } else {
                self.capture(ctx,false);
                if self.portal.owned==Some(i) && !self.displays.ready(i){
                    self.displays.stop_portal(i);
                    self.portal.owned=None;
                }
                self.portal.leaving=true;
                self.restore_cursor();
                ctx.send_viewport_cmd(Cmd::Minimized(true));
            }
        }
    }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn portal_matches_physical_desktop(){
    let screen=egui::Rect::from_min_size(egui::pos2(-1920.,0.),egui::vec2(1920.,1080.));
    let window=egui::Rect::from_min_size(egui::pos2(-1750.,105.),egui::vec2(1100.,710.));
    let size=egui::vec2(1.,1.);
    assert!(viewport_match(screen,window.translate(egui::vec2(1000.,0.)),size).is_none());
    for i in 0..2 {
        let aligned=viewport_match(screen,window,size);
        let (_,m)=camera(i,1.,Vec3::ZERO,Quat::IDENTITY,1.,window.aspect_ratio(),true,true,size,aligned);
        for (corner,x,y) in [(window.min,-1.,1.),(window.max,1.,-1.)]{
            let uv=(corner-screen.center())/screen.size();
            let point=vec3(control::center_x(i)+0.784*uv.x,LCD_Y-0.441*uv.y,-2.596);
            let p=m.project_point3(point);
            assert!((p.x-x).abs()<0.0001 && (p.y-y).abs()<0.0001);
        }
    }
 }
 #[test]
 fn desktop_camera_endpoints(){
    assert_eq!([duration(0),duration(1),duration(2),duration(3)],[0.4,1.2,0.,2.]);
    let eye=vec3(0.,1.22,-1.71);
    for i in 0..2{
        for aspect in [4./3.,16./9.,21./9.]{
            assert_eq!(camera(i,0.,eye,Quat::IDENTITY,1.,aspect,true,true,egui::vec2(1.,1.),None).0,eye);
            let (_,m)=camera(i,1.,eye,Quat::IDENTITY,1.,aspect,true,true,egui::vec2(1.,1.),None);
            let center=vec3(control::center_x(i),LCD_Y,-2.596);
            let p=m.project_point3(center);
            assert!(p.x.abs()<0.0001 && p.y.abs()<0.0001);
            let corner=m.project_point3(center+vec3(0.392,0.2205,0.));
            assert!((corner.x.max(corner.y)-1.).abs()<0.004);
            assert!((corner.x*aspect/corner.y-16./9.).abs()<0.001);
        }
    }
 }
}
