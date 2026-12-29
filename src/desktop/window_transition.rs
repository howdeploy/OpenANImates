//! Stage native moves and interpolate from the last physical frame.
use super::{scene::View, desktop_canvas};
use crate::profile::WindowMode;
use eframe::egui::{self, Rect, Vec2};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW,MonitorFromWindow,MonitorFromRect,MONITORINFO,MONITOR_DEFAULTTONEAREST,MONITOR_DEFAULTTONULL},
    UI::WindowsAndMessaging::{GetClientRect,GetWindowRect,IsIconic,IsZoomed,SetWindowPos,
        SWP_NOACTIVATE,SWP_NOOWNERZORDER,SWP_NOZORDER}
};
use std::time::{Duration,Instant};

#[derive(Clone, Copy, Debug, PartialEq,Eq)]
struct Bounds { left:i32,top:i32,right:i32,bottom:i32 }
impl From<RECT> for Bounds {
    fn from(r:RECT)->Self {Self{left:r.left,top:r.top,right:r.right,bottom:r.bottom}}
}
impl Bounds {
    fn valid(self)->bool { self.width()>1 && self.height()>1 }
    fn width(self)->i32 { self.right.saturating_sub(self.left) }
    fn height(self)->i32 { self.bottom.saturating_sub(self.top) }
    fn local_rect(self, surface:Self, scale:f32)->Rect {
        Rect::from_min_size(egui::pos2((self.left-surface.left) as f32/scale,
                                       (self.top-surface.top) as f32/scale),
                            egui::vec2(self.width() as f32/scale,self.height() as f32/scale))
    }
}
fn window_bounds(hwnd: HWND)->Option<Bounds>{
    let mut r=RECT::default();
    (unsafe{GetWindowRect(hwnd,&mut r)}!=0).then(||Bounds::from(r)).filter(|r|r.valid())
}
fn monitor_bounds(hwnd:HWND)->Option<Bounds>{
    // Windows chooses the monitor intersecting the largest area of this HWND.
    let m=unsafe{MonitorFromWindow(hwnd,MONITOR_DEFAULTTONEAREST)};
    let mut i=MONITORINFO{cbSize:std::mem::size_of::<MONITORINFO>() as u32,..Default::default()};
    if m.is_null() || unsafe{GetMonitorInfoW(m,&mut i)}==0{return None}
    let r=Bounds::from(i.rcMonitor);r.valid().then_some(r)
}
fn supported_monitor(b:Bounds)->bool{
    b.valid()&&b.width()<=8192&&b.height()<=8192&&i64::from(b.width())*i64::from(b.height())<=24_000_000
}
fn union(a:Bounds,b:Bounds)->Bounds{
    Bounds{left:a.left.min(b.left),top:a.top.min(b.top),right:a.right.max(b.right),bottom:a.bottom.max(b.bottom)}
}
fn stage_bounds(current:Bounds,monitor:Bounds,destination:Bounds)->Bounds{
    let b=union(union(current,monitor),destination);
    // Keep old oversize canvas and full target until the last staged frame.
    // Malformed/custom absurd windows may exceed the renderer's safety budget.
    if supported_monitor(b){b}else{monitor}
}
fn fit_restore(before:Bounds,monitor:Bounds,intersects:bool)->Bounds{
    if intersects{return before}
    let w=before.width().min(monitor.width());
    let h=before.height().min(monitor.height());
    let x=monitor.left+(monitor.width()-w)/2;
    let y=monitor.top+(monitor.height()-h)/2;
    Bounds{left:x,top:y,right:x+w,bottom:y+h}
}
fn return_bounds(before:Bounds,hwnd:HWND)->Bounds{
    let r=RECT{left:before.left,top:before.top,right:before.right,bottom:before.bottom};
    let intersects=!unsafe{MonitorFromRect(&r,MONITOR_DEFAULTTONULL)}.is_null();
    if intersects{return before}
    monitor_bounds(hwnd).map_or(before,|m|fit_restore(before,m,false))
}
fn ack_ready(viewport:Vec2,client:Vec2,ppp:f32,wait:f32,verified:bool)->bool{
    verified&&((ppp.is_finite()&&ppp>0.&&(viewport-client/ppp).abs().max_elem()<=4.)||wait>=0.75)
}
fn resize(hwnd:HWND,b:Bounds)->bool{
    if !b.valid(){return false}
    #[cfg(ani_dx12)]
    let old_origin=super::mode_input::client_origin(hwnd);
    let ok=unsafe{SetWindowPos(hwnd,std::ptr::null_mut(),
        b.left,b.top,b.width(),b.height(),
        SWP_NOACTIVATE|SWP_NOZORDER|SWP_NOOWNERZORDER)}!=0;
    // The newly coherent camera has not rendered yet. Keep the existing
    // displayed DComp visual screen-anchored until its replacement is ready.
    // Before the first Present there is no visual.
    #[cfg(ani_dx12)]
    if ok{
        if let Some(old)=old_origin{
            if !super::surface_gl::direct::preserve_visual(hwnd as isize,old){
                eprintln!("ANI visual handoff: old-frame compensation unavailable");
            }
        }
    }
    ok
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase { Expand, Travel, Restore }

#[derive(Clone,Copy)]
struct Session {
    surface:Bounds, monitor:Bounds, destination:Bounds, phase:Phase,
    // Snapshot of the LAST drawn camera and clip in physical desktop pixels.
    // These are never reconstructed from the destination mode's defaults.
    source:Option<Shot>, t:f32, first:bool,
}
#[derive(Clone,Copy)]
struct Shot { view:View, clip:Rect, portrait:f32 }
impl Shot {
    fn map(self, origin:Vec2, factor:f32)->Self {
        let map=|p:egui::Pos2|(p.to_vec2()*factor+origin).to_pos2();
        let mut v=self.view;
        v.center=map(v.center);v.scale*=factor;
        Self{view:v,clip:Rect::from_min_max(map(self.clip.min),map(self.clip.max)),portrait:self.portrait}
    }
}
#[derive(Clone,Copy)]
pub(super) struct Layout {
    pub target:Rect, pub camera:Rect, pub draw:Rect, pub portrait_alpha:f32,
}
#[derive(Default)]
pub(super) struct Runtime {
    session:Option<Session>, previous:WindowMode, intent:Option<(WindowMode,WindowMode)>,
    ordinary:Option<Bounds>, framed:Option<Bounds>,
    last_local:Option<Shot>, last_absolute:Option<Shot>,
    hwnd:isize, tick:Option<Instant>, result:Option<Sync>, ack_wait:f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sync { Unchanged, Restored(WindowMode), Unavailable }
fn origin(b:Bounds)->Vec2 {egui::vec2(b.left as f32,b.top as f32)}
fn measured_client(hwnd:HWND)->Option<Bounds>{
    use windows_sys::Win32::{Foundation::POINT,Graphics::Gdi::ClientToScreen};
    let mut r=RECT::default();let mut p=POINT::default();
    if unsafe{GetClientRect(hwnd,&mut r)==0||ClientToScreen(hwnd,&mut p)==0}{return None}
    let b=Bounds{left:p.x,top:p.y,right:p.x.saturating_add(r.right-r.left),bottom:p.y.saturating_add(r.bottom-r.top)};
    b.valid().then_some(b)
}
fn standard_bounds(m:Bounds,mode:WindowMode,ppp:f32)->Bounds{
    let size=egui::vec2(m.width() as f32,m.height() as f32)/ppp;
    let (size,center)=match mode{
        WindowMode::Transparent=>(desktop_canvas::reference(size),true),
        WindowMode::Framed=>((size-Vec2::splat(48.)).max(Vec2::splat(1.)),false),
    };
    let w=(size.x*ppp).round().max(2.) as i32;let h=(size.y*ppp).round().max(2.) as i32;
    let x=m.left+if center{(m.width()-w)/2}else{0};
    let y=m.top+if center{(m.height()-h)/2}else{0};
    Bounds{left:x,top:y,right:x+w,bottom:y+h}
}
fn mix_rect(from:Rect,to:Rect,t:f32)->Rect{
    if t<=0.{return from} if t>=1.{return to}
    Rect::from_min_max(from.min.lerp(to.min,t),from.max.lerp(to.max,t))
}
impl Runtime{
    pub fn active(&self)->bool{self.session.is_some()}
    pub fn previous(&self)->WindowMode{self.previous}
    pub fn request(&mut self,from:WindowMode,to:WindowMode){
        if from==to{return}
        if self.intent.is_none()&&!self.active(){self.previous=from;}
        // Two requests can arrive between real frames. Preserve the actual origin mode.
        let visible=self.intent.map_or(from,|r|r.0);
        self.intent=(visible!=to).then_some((visible,to));
    }
    pub fn bind_creation(&mut self,cc:&eframe::CreationContext<'_>){
        if let Ok(raw)=cc.window_handle(){if let RawWindowHandle::Win32(raw)=raw.as_raw(){self.hwnd=raw.hwnd.get();}}
    }
    pub(super) fn root_origin(&self)->Option<[i32;2]>{
        super::mode_input::client_origin(self.hwnd as HWND)
    }
    pub fn handle(&self)->HWND { self.hwnd as HWND }
    pub fn native_canvas(&self)->Option<HWND>{
        (self.hwnd!=0 && self.intent.is_none() && self.session.is_none() && self.result.is_none()).then_some(self.hwnd as HWND)
    }
    pub fn bind(&mut self,frame:&eframe::Frame)->Sync{
        if let Ok(raw)=frame.window_handle(){if let RawWindowHandle::Win32(raw)=raw.as_raw(){self.hwnd=raw.hwnd.get();}}
        self.result.take().unwrap_or(Sync::Unchanged)
    }
    pub fn frame_mode(&self,wants:WindowMode)->WindowMode{self.intent.map_or(wants,|r|r.0)}
    pub fn in_flight(&self)->bool{self.active()}
    pub fn pre_input(&mut self,ctx:&egui::Context,raw:&mut egui::RawInput,wants:WindowMode,input_ok:bool){
        if raw.viewport_id!=egui::ViewportId::ROOT || self.hwnd==0 || (self.intent.is_none()&&!self.active()){return}
        let hwnd=self.hwnd as HWND;
        let now=Instant::now();
        let dt=self.tick.replace(now).map_or(0.,|t|now.saturating_duration_since(t).as_secs_f32()).min(0.1);
        if unsafe{windows_sys::Win32::UI::WindowsAndMessaging::IsWindow(hwnd)}==0{return}
        let Some(old)=measured_client(hwnd) else{return};
        let zoom=ctx.zoom_factor();
        let ppp=raw.viewports.get(&egui::ViewportId::ROOT).and_then(|v|v.native_pixels_per_point)
            .map_or(ctx.pixels_per_point(),|d|d*zoom);
        // The current egui context can still describe a detached child. Only the
        // root input snapshot supplies screen dimensions and native DPI here.
        let viewport=raw.screen_rect.map_or_else(||egui::vec2(old.width() as f32,old.height() as f32)/ppp,|r|r.size());
        let outcome=self.tick_hwnd(ctx,hwnd,wants,input_ok,dt,viewport,ppp);
        if outcome==Sync::Unavailable{
            if let Some(s)=self.session {
                let b=self.destination(hwnd,s.monitor,self.previous,ppp);
                if window_bounds(hwnd)!=Some(b){let _=resize(hwnd,b);}
            }
            self.intent=None; self.session=None;self.last_absolute=None;
        }
        if outcome!=Sync::Unchanged{self.result=Some(outcome)}
        // Size, callback clip, and pointer coordinates must describe this SAME native epoch
        // before egui::Context::run, not one winit message later.
        if measured_client(hwnd).is_some_and(|b|b!=old) || self.in_flight() || outcome!=Sync::Unchanged {
            super::mode_input::reconcile(raw,hwnd,[old.left,old.top],ppp,zoom);
        }
    }
    #[cfg(test)]
    pub(super) fn sync_hwnd(&mut self,ctx:&egui::Context,hwnd:HWND,wants:WindowMode,input_ok:bool,dt:f32)->Sync{
        self.tick_hwnd(ctx,hwnd,wants,input_ok,dt,ctx.screen_rect().size(),ctx.pixels_per_point())
    }
    fn tick_hwnd(&mut self,ctx:&egui::Context,hwnd:HWND,wants:WindowMode,input_ok:bool,dt:f32,viewport:Vec2,ppp:f32)->Sync{
        if self.intent.is_none()&&!self.active(){return Sync::Unchanged}
        if unsafe{IsIconic(hwnd)!=0||IsZoomed(hwnd)!=0}{
            ctx.request_repaint_after(Duration::from_millis(120));return Sync::Unchanged
        }
        let Some(now)=window_bounds(hwnd) else{return Sync::Unavailable};
        if !ppp.is_finite()||ppp<=0.{return Sync::Unavailable}
        if !input_ok{
            let target=wants;
            let had_session=self.active();
            if had_session{
                let Some(m)=monitor_bounds(hwnd) else{return Sync::Unavailable};
                let restore=self.destination(hwnd,m,target,ppp);
                if now!=restore&&!resize(hwnd,restore){return Sync::Unavailable}
            }
            self.session=None;self.intent=None;self.last_absolute=None;
            // On native-input loss the actual saved geometry is already restored.
            // App must not issue its fallback ordinary size and undo that restoration.
            return Sync::Restored(target)
        }
        if let Some((from,to))=self.intent{
            let selected=self.session.map(|s|s.monitor).or_else(||monitor_bounds(hwnd));
            let monitor=match selected.filter(|m|supported_monitor(*m)){Some(m)=>m,None=>{self.intent=None;return Sync::Unavailable}};
            let Some(current)=measured_client(hwnd) else{return Sync::Unavailable};
            if !self.active()&&self.last_local.is_some(){
                match from{WindowMode::Transparent=>self.ordinary=Some(now),WindowMode::Framed=>self.framed=Some(now)}
            }
            let source=self.last_absolute.filter(|_|self.active()).or_else(||self.last_local.map(|s|s.map(origin(current),1.)));
            // A saved framed window launches directly at its real destination;
            // the 440x610 default HWND is not a displayed source frame.
            let destination=self.destination(hwnd,monitor,to,ppp);
            let stage=if source.is_none(){destination}else{stage_bounds(now,monitor,destination)};
            if now!=stage&&!resize(hwnd,stage){self.intent=None;return Sync::Unavailable}
            let Some(surface)=measured_client(hwnd) else{let _=resize(hwnd,now);self.intent=None;return Sync::Unavailable};
            if source.is_none(){
                self.intent=None;self.session=None;
                return Sync::Restored(to)
            }
            self.session=Some(Session{monitor,surface,destination,source,
                phase:Phase::Expand,
                t:0.,first:true});
            self.intent=None;self.ack_wait=0.;
            ctx.request_repaint();return Sync::Unchanged
        }
        let Some(mut s)=self.session else{return Sync::Unchanged};
        self.ack_wait+=dt.clamp(0.,0.1);
        let size=egui::vec2(s.surface.width() as f32,s.surface.height() as f32);
        let ready=ack_ready(viewport,size,ppp,self.ack_wait,true);
        match s.phase{
            Phase::Expand if ready=>{
                s.destination=self.destination(hwnd,s.monitor,wants,ppp);
                s.phase=Phase::Travel;
            }
            Phase::Travel if ready=>{
                if s.first{s.first=false;}
                else if s.t<1.{s.t=step_mix(s.t,true,dt);}

                else {
                    // A complete FINAL camera frame has already been submitted on the stage.
                    // Keep the same physical camera/clip while the destination viewport catches up.
                    if now!=s.destination&&!resize(hwnd,s.destination){return Sync::Unavailable}
                    s.surface=measured_client(hwnd).unwrap_or(s.destination);
                    s.phase=Phase::Restore;self.ack_wait=0.;
                }
            }
            Phase::Restore if ready=>{
                self.session=None;self.last_absolute=None;
                return Sync::Restored(wants)
            }
            _=>{}
        }
        self.session=Some(s);
        ctx.request_repaint_after(Duration::from_millis(16));
        Sync::Unchanged
    }
    fn destination(&self,hwnd:HWND,monitor:Bounds,mode:WindowMode,ppp:f32)->Bounds{
        match mode{
            WindowMode::Transparent=>self.ordinary.map_or_else(||standard_bounds(monitor,mode,ppp),|b|return_bounds(b,hwnd)),
            WindowMode::Framed=>self.framed.filter(|b|{
                // A corner overlay belongs to the active monitor, not another display.
                b.left>=monitor.left && b.top>=monitor.top && b.right<=monitor.right && b.bottom<=monitor.bottom
            }).unwrap_or_else(||standard_bounds(monitor,mode,ppp)),
        }
    }
    pub(super) fn layout(&self,screen:Rect,monitor:Vec2,ppp:f32,mode:WindowMode,overlay:bool,settings:&crate::profile::FrameSettings)->Layout{
        let canvas=self.session.map_or(screen,|s|s.destination.local_rect(s.surface,ppp).translate(screen.min.to_vec2()));
        let target=if mode==WindowMode::Framed&&overlay{super::backdrop::card_rect(canvas,settings)}else{canvas};
        let monitor=self.session.map_or(monitor,|s|egui::vec2(s.monitor.width() as f32,s.monitor.height() as f32)/ppp);
        let camera=if mode==WindowMode::Transparent && overlay{
            Rect::from_center_size(target.center(),desktop_canvas::reference(monitor))
        }else{target};
        let alpha=if mode==WindowMode::Framed{1.}else{0.};
        let (draw,portrait_alpha)=self.session.and_then(|s|s.source.map(|src|{
            let local=src.map(screen.min.to_vec2()-origin(s.surface)/ppp,1./ppp);
            let t=smooth(s.t);(mix_rect(local.clip,target,t),egui::lerp(local.portrait..=alpha,t))
        })).unwrap_or((target,alpha));
        Layout{target,camera,draw,portrait_alpha}
    }
    pub(super) fn present(&mut self,view:&mut View,screen:Rect,ppp:f32,layout:Layout){
        if !ppp.is_finite()||ppp<=0.{return}
        if let Some(s)=self.session{
            if let Some(src)=s.source{
                let saved=src.map(screen.min.to_vec2()-origin(s.surface)/ppp,1./ppp).view;
                *view=View::mode_lerp(saved,*view,smooth(s.t));
            }
        }
        let shot=Shot{view:*view,clip:layout.draw,portrait:layout.portrait_alpha}.map(-screen.min.to_vec2()*ppp,ppp);
        self.last_local=Some(shot);
        self.last_absolute=self.session.map(|s|shot.map(origin(s.surface),1.));
    }
}
fn step_mix(mix:f32,enter:bool,dt:f32)->f32{
    (mix + dt.clamp(0.,0.1)/0.42 * if enter {1.} else {-1.}).clamp(0.,1.)
}
fn smooth(v:f32)->f32 {let t=v.clamp(0.,1.);t*t*(3.-2.*t)}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pose;
    use eframe::egui::Pos2;
    #[test] fn camera_and_clip_use_last_physical_frame_through_dpi_changes_and_retarget() {
        let surface=Bounds{left:-1600,top:20,right:320,bottom:1100};
        let destination=Bounds{left:-1440,top:65,right:-540,bottom:1005};
        let src_clip=Rect::from_min_max(egui::pos2(-1400.,200.),egui::pos2(-970.,730.));
        let base=Rect::from_center_size(src_clip.center(),egui::vec2(440.,570.));
        let src=Shot{view:View::new(base,1.3,Pose::Front),clip:src_clip,portrait:1.};
        let d=crate::profile::FrameSettings::default();
        for ppp in [1.,1.25,2.]{
            let screen=Rect::from_min_size(egui::pos2(5.,7.),egui::vec2(1920.,1080.)/ppp);
            let mut r=Runtime::default();
            r.session=Some(Session{surface,monitor:surface,destination,phase:Phase::Travel,source:Some(src),t:0.,first:false});
            let mut last_x=src.view.center.x;
            let mut sign=0.;
            for i in 0..=18 {
                r.session.as_mut().unwrap().t=i as f32/30.;
                let l=r.layout(screen,screen.size(),ppp,WindowMode::Transparent,true,&d);
                let mut v=View::new(l.camera,0.9,Pose::Front);
                r.present(&mut v,screen,ppp,l);
                let physical=r.last_absolute.unwrap();
                if i==0{assert!((physical.view.center-src.view.center).length()<0.001);assert!((physical.clip.min-src_clip.min).length()<0.001);}
                else{
                    let delta=physical.view.center.x-last_x;
                    if i==1{sign=delta.signum();}
                    assert!(sign*delta>=-0.001);
                }
                last_x=physical.view.center.x;
            }
            let interrupted=r.last_absolute.unwrap();
            let s=r.session.as_mut().unwrap();s.source=Some(interrupted);s.destination=surface;s.t=0.;
            let l=r.layout(screen,screen.size(),ppp,WindowMode::Framed,true,&d);
            let mut v=View::new(l.camera,0.67,Pose::Front);
            super::super::backdrop::apply_view(&mut v,l.target,&d);
            r.present(&mut v,screen,ppp,l);
            let restart=r.last_absolute.unwrap();
            assert!((restart.view.center-interrupted.view.center).length()<0.001);
            assert!((restart.view.scale-interrupted.view.scale).abs()<0.001);
            assert!((restart.clip.min-interrupted.clip.min).length()<0.001);
            assert!((restart.clip.max-interrupted.clip.max).length()<0.001);
            assert!((restart.portrait-interrupted.portrait).abs()<1e-6);
        }
    }
    #[test] fn stage_never_crops_a_bounded_oversized_canvas_before_handoff() {
        let monitor=Bounds{left:0,top:0,right:3840,bottom:2160};
        let oversized=Bounds{left:576,top:-1032,right:3264,bottom:3192};
        let stage=stage_bounds(oversized,monitor,monitor);
        assert_eq!(stage,Bounds{left:0,top:-1032,right:3840,bottom:3192});
        assert!(supported_monitor(stage));
        assert_eq!(stage_bounds(stage,monitor,oversized),stage);
        let excessive=Bounds{left:-16000,top:-5000,right:10000,bottom:12000};
        assert_eq!(stage_bounds(excessive,monitor,monitor),monitor);
    }
    #[test] fn negative_monitor_origin_keeps_original_camera() {
        let before=Bounds{left:-1600,top:200,right:-900,bottom:1120};
        let monitor=Bounds{left:-2560,top:-120,right:0,bottom:1320};
        let b=before.local_rect(monitor,1.25);
        assert_eq!(b.min,egui::pos2(768.,256.));
        assert_eq!(b.size(),egui::vec2(560.,736.));
    }
    #[test] fn topology_fallback_only_changes_an_offscreen_restore(){
        let before=Bounds{left:-1600,top:100,right:-700,bottom:1040};
        let replacement=Bounds{left:0,top:0,right:1920,bottom:1080};
        assert_eq!(fit_restore(before,replacement,true),before);
        let target=fit_restore(before,replacement,false);
        assert_eq!(target.width(),900);
        assert_eq!(target.height(),940);
        assert_eq!(target.left,510);
        assert_eq!(target.top,70);
        let oversized=Bounds{left:-9000,top:-9000,right:-2000,bottom:-2000};
        assert_eq!(fit_restore(oversized,replacement,false),replacement);
    }
    #[test] fn viewport_ack_has_finite_fallback_only_after_native_geometry_known(){
        let client=egui::vec2(1920.,1080.);
        let stale=egui::vec2(900.,940.);
        assert!(ack_ready(client/1.5,client,1.5,0.,true));
        assert!(!ack_ready(stale,client,1.5,0.74,true));
        assert!(!ack_ready(stale,client,1.5,0.9,false));
        assert!(ack_ready(stale,client,1.5,0.75,true));
    }
    #[test] fn interrupted_transitions_reverse_with_no_jump() {
        let mut m=0.;
        let mut samples=Vec::new();
        for _ in 0..15 {m=step_mix(m,true,0.016);samples.push(m);}
        assert!(m>0.49 && m<0.7);
        let p=m;
        m=step_mix(m,false,0.016);
        assert!(m<p && m>p-0.05);
        for _ in 0..60 {m=step_mix(m,false,0.016);}
        assert_eq!(m,0.);
        for _ in 0..60 {m=step_mix(m,true,0.016);}
        assert_eq!(m,1.);
    }
}
