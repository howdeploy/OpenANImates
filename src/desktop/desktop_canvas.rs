//! Desktop camera and native surface are deliberately different rectangles.
//! Windows only. All sizing math is in points until one atomic physical-pixel resize.
use super::{scene::Model, View};
use eframe::egui::{self, Rect, Vec2};
use std::time::{Duration, Instant};
use windows_sys::Win32::{Foundation::{RECT,HWND}, UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, IsIconic, IsZoomed, SetWindowPos,
    SWP_NOACTIVATE, SWP_NOZORDER, SWP_NOOWNERZORDER,
}};

// Scoped to this HWND. Menus and framed windows retain standard Windows DPI behavior.
pub(super) fn physical_window(hwnd: HWND, enabled: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetPropW, SetPropW, RemovePropW};
    let name = windows_sys::w!("OpenANImates.PhysicalCanvas");
    unsafe {
        if enabled != !GetPropW(hwnd, name).is_null() {
            if enabled { SetPropW(hwnd, name, hwnd); } else { RemovePropW(hwnd, name); }
        }
    }
}

pub(super) fn reference(m: Vec2) -> Vec2 {
    Vec2::new((m.x - 48.).clamp(480., 900.), (m.y - 48.).clamp(620., 940.))
}

#[derive(Default)]
pub(super) struct Canvas {
    // Measured screen half-extents in camera units, including pivot and tall hair.
    extent: Vec2,
    // Previous measurement bucket plus the current one: a single extreme pose
    // must not permanently inflate an otherwise small avatar.
    previous_extent: Vec2,
    bucket_extent: Vec2,
    bucket_start: Option<Instant>,
    budget: Budget,
    observed: Option<Instant>,
    issued: Option<Instant>,
    ready: bool,
    reference_px: Option<Vec2>,
    previous_ppp: Option<f32>,
}

fn base_scale(reference: Vec2) -> f32 { (reference.y * 0.42).min(reference.x * 0.94) }

// Discard optional padding before shrinking the requested content.
// Check integer pixels: rounding both axes up can exceed the area cap.
fn bounded_client(candidate: Vec2, requested: Vec2, ppp: f32) -> Vec2 {
    let fits = |v: Vec2| v.max_elem() <= 8192. && v.x as f64 * v.y as f64 <= 24_000_000.;
    if fits((candidate*ppp).round()) {return candidate;}
    let px = requested * ppp;
    if fits(px.round()) {return requested;}
    let (x,y) = (px.x as f64,px.y as f64);
    let scale = (8192./x.max(y)).min((24_000_000./(x*y)).sqrt()).min(1.);
    Vec2::new((x*scale).floor() as f32,(y*scale).floor() as f32).max(Vec2::splat(1.))/ppp
}

fn desired(reference: Vec2, extent: Vec2, zoom: f32, ppp: f32) -> Vec2 {
    // Only grow an axis if its content actually requires it. No full-monitor canvas at idle.
    let safe = extent.max(Vec2::new(0.65, 1.05));
    let required = safe * (2. * base_scale(reference) * zoom) + Vec2::splat(32.);
    let quantize = |n: f32, base:f32| if n <= base {base} else {(n/64.).ceil()*64.};
    let size = Vec2::new(quantize(required.x,reference.x),quantize(required.y,reference.y));
    // Guard malformed assets and prohibit enormous transparent backbuffers.
    let px=size*ppp;
    let limit=(8192./px.max_elem()).min((24_000_000./(px.x*px.y)).sqrt()).min(1.);
    let requested=(size*limit).max(reference);
    bounded_client(requested,requested,ppp)
}

// Reserve only a few wheel notches ahead. Growing is immediate; shrinking
// requires sustained oversizing and a stationary zoom so alternating notches,
// idle animation, and dragging cannot thrash the swapchain.
const SHRINK_DELAY:Duration=Duration::from_millis(1500);
const EXTENT_BUCKET:Duration=Duration::from_secs(2);
#[derive(Default)]
struct Budget {
    size:Option<Vec2>,
    previous_zoom:Option<f32>,
    smaller_since:Option<Instant>,
}
impl Budget {
    fn fit(&mut self, r:Vec2, extent:Vec2, zoom:f32, ppp:f32, now:Instant)->Vec2 {
        let needed=desired(r,extent,zoom,ppp);
        let predicted=desired(r,extent,(zoom*1.15+0.05).min(super::ZOOM.1),ppp);
        let buffered=Vec2::new(if needed.x>r.x+2. {predicted.x.max(needed.x)} else {r.x},
                               if needed.y>r.y+2. {predicted.y.max(needed.y)} else {r.y});
        let old=self.size.unwrap_or(r);
        let changed=self.previous_zoom.map_or(true,|z|(zoom-z).abs()>0.0001);
        self.previous_zoom=Some(zoom);
        let grow=(needed-old).max_elem()>1.;
        let trim_axis=|v:f32,b:f32,base:f32| v>b*1.35 || (b<=base+1. && v>b+2.);
        let trim=trim_axis(old.x,buffered.x,r.x)||trim_axis(old.y,buffered.y,r.y);
        let next=if grow {
            self.smaller_since=None;
            buffered.max(old)
        } else if trim && !changed {
            let since=*self.smaller_since.get_or_insert(now);
            if now.saturating_duration_since(since)>=SHRINK_DELAY {
                self.smaller_since=None; buffered
            } else {old}
        } else {self.smaller_since=None;old};
        let next=bounded_client(next,needed,ppp);
        self.size=Some(next);
        next
    }
}
fn resized_client(current: Vec2, requested: Vec2, reference: Vec2) -> Vec2 {
    let choose=|c:f32,t:f32,b:f32| if t>c+2. || (t<b+1. && c>b+2.) || c>t*1.35 {t} else {c};
    Vec2::new(choose(current.x,requested.x,reference.x),choose(current.y,requested.y,reference.y))
}

fn place(old_origin:[i32;2],old_client:[i32;2],new_client:[i32;2],border:[i32;2])->[i32;4] {
    [old_origin[0]+(old_client[0]-new_client[0])/2,old_origin[1]+(old_client[1]-new_client[1])/2,
        new_client[0]+border[0],new_client[1]+border[1]]
}

fn drawable(minimized:bool,maximized:bool,width:i32,height:i32)->bool {
    !minimized && !maximized && width>1 && height>1
}

impl Canvas {
    /// Resume after a staged mode handoff without immediately issuing another
    /// shrink from an old budget. Keep enough room for both the current and
    /// next wheel target while a fresh posed extent is measured.
    // A monitor change changes points per pixel, never the desktop camera in pixels.
    pub(super) fn camera(&self, fallback: Rect, ppp: f32) -> Rect {
        self.reference_px.map_or(fallback, |px| Rect::from_center_size(fallback.center(), px / ppp))
    }

    fn reference_points(&self, monitor: Vec2, ppp: f32) -> Vec2 {
        self.reference_px.map_or_else(|| reference(monitor), |px| px / ppp)
    }

    fn sync_dpi(&mut self, monitor: Vec2, ppp: f32) {
        self.reference_px.get_or_insert_with(|| reference(monitor) * ppp);
        if let Some(old) = self.previous_ppp.replace(ppp) {
            if old != ppp {
                self.budget.size = self.budget.size.map(|size| size * (old / ppp));
                self.budget.smaller_since = None;
            }
        }
    }

    pub(super) fn resume(&mut self,actual:Vec2,zoom:f32){
        self.budget.size=Some(actual); self.budget.previous_zoom=Some(zoom);
        self.budget.smaller_since=None;
        self.issued=Some(Instant::now()); self.ready=true;
    }

    /// The ONLY ordinary native canvas geometry writer. Run before egui layout,
    /// never from App::update (where winit/DX12 already took a snapshot).
    pub(super) fn pre_input(&mut self,ctx:&egui::Context,raw:&mut egui::RawInput,hwnd:HWND,zoom:f32,busy:bool){
        if raw.viewport_id!=egui::ViewportId::ROOT || hwnd.is_null() || !zoom.is_finite(){return}
        // Open/reopening menus freeze only optional adaptive resizes. The
        // initial coherent native layout still happens before the first draw.
        let busy=busy&&self.ready;
        let now=Instant::now();
        let zoom_factor=ctx.zoom_factor();
        let Some(vp)=raw.viewports.get(&egui::ViewportId::ROOT) else{return};
        let ppp=vp.native_pixels_per_point.unwrap_or_else(||ctx.native_pixels_per_point().unwrap_or(1.))*zoom_factor;
        if !ppp.is_finite()||ppp<=0.{return}
        let monitor=vp.monitor_size;
        let current=raw.screen_rect.map(|r|r.size());
        let force=!self.ready || self.previous_ppp != Some(ppp) || monitor.is_none() || current.is_none();
        let recent=self.issued.is_some_and(|t|now.saturating_duration_since(t)<Duration::from_millis(500));
        let must_grow=monitor.zip(current).is_some_and(|(m,c)|
            (desired(self.reference_points(m,ppp),self.extent,zoom,ppp)-c).max_elem()>1.);
        let limited=self.ready&&!must_grow&&self.issued.is_some_and(|t|now.saturating_duration_since(t)<Duration::from_millis(150));
        // Steady-state sizing remains pure arithmetic. Measure the HWND only
        // for initialization, a requested resize, or the short event-ack period.
        let mut wanted=None;
        if !force&&!busy&&!limited{
            let r=self.reference_points(monitor.unwrap(),ppp);
            wanted=Some((r,self.budget.fit(r,self.extent,zoom,ppp,now)));
            let client=current.unwrap();
            let request=wanted.unwrap().1;
            let target=bounded_client(resized_client(client,request,r),request,ppp);
            if !recent && target==client {return}
        }else if !force&&!recent{return}
        let Some(before)=super::mode_input::client_origin(hwnd) else{return};
        if force || recent {
            super::mode_input::reconcile(raw,hwnd,before,ppp,zoom_factor);
        }
        let Some(vp)=raw.viewports.get(&egui::ViewportId::ROOT) else{return};
        let Some(monitor)=vp.monitor_size.filter(|m|m.is_finite()&&m.min_elem()>1.) else{return};
        let ppp=vp.native_pixels_per_point.unwrap_or(ppp/zoom_factor)*zoom_factor;
        self.sync_dpi(monitor,ppp);
        let r=self.reference_points(monitor,ppp);
        self.ready=true;
        if busy || limited {return}
        let wanted=wanted.filter(|(reference,_)|*reference==r).map_or_else(||self.budget.fit(r,self.extent,zoom,ppp,now),|(_,w)|w);
        let mut c=RECT::default(); let mut w=RECT::default();
        unsafe{
            if GetClientRect(hwnd,&mut c)==0 || !drawable(IsIconic(hwnd)!=0,IsZoomed(hwnd)!=0,c.right-c.left,c.bottom-c.top) || GetWindowRect(hwnd,&mut w)==0 {return;}
        }
        let old=[c.right-c.left,c.bottom-c.top];
        let actual=Vec2::new(old[0] as f32,old[1] as f32)/ppp;
        let size=bounded_client(resized_client(actual,wanted,r),wanted,ppp)*ppp;
        let new=[size.x.round() as i32,size.y.round() as i32];
        if new==old{return}
        let [x,y,width,height]=place([w.left,w.top],old,new,[w.right-w.left-old[0],w.bottom-w.top-old[1]]);
        if unsafe{SetWindowPos(hwnd,std::ptr::null_mut(),x,y,width,height,SWP_NOACTIVATE|SWP_NOZORDER|SWP_NOOWNERZORDER)}!=0{
            // A wheel/canvas resize is not a user drag: the previous complete
            // visual should stay at the same physical screen position until
            // the new swapchain has its fully rendered first frame.
            #[cfg(ani_dx12)]
            if !super::surface_gl::direct::preserve_visual(hwnd as isize,before){
                eprintln!("ANI visual handoff: old-frame compensation unavailable");
            }
            self.issued=Some(now);
            super::mode_input::reconcile(raw,hwnd,before,ppp,zoom_factor);
            ctx.request_repaint_after(Duration::from_millis(165));
        }
    }

    pub(super) fn observe(&mut self, model:&Model, view:View, rect:Rect, reference:Vec2, zoom:f32) {
        let now=Instant::now();
        if self.observed.is_some_and(|t|now.saturating_duration_since(t)<Duration::from_millis(180)){return;}
        self.observed=Some(now);
        let mut radial_sq=0.0_f32; let mut height=0.0_f32;
        // Bound every yaw, not just the front silhouette. Reuse posed vertices; no allocations.
        let mut visit=|p:glam::Vec3| {
            if p.is_finite() {radial_sq=radial_sq.max(p.x*p.x+p.z*p.z);height=height.max(p.y.abs());}
        };
        for &p in &model.unique {visit(p);}
        // Mixed indexed and dynamically split faces can coexist. Include real
        // unindexed corners too, otherwise a visible extremity can be clipped.
        for i in 0..model.face_count() {
            if model.indexed.get(i).is_some_and(|ids|ids[0]!=u32::MAX){continue;}
            for p in model.face_vertices_at(i) {visit(p);}
        }
        let radius=radial_sq.sqrt();
        let pitch=view.pitch();
        let bounds=Vec2::new(radius,height*pitch.cos().abs()+radius*pitch.sin().abs());
        let normalization=base_scale(reference)*zoom;
        if normalization>0. {
            let extent=((view.center-rect.center()).abs()+bounds*view.scale.abs())/normalization;
            if extent.is_finite() {
                let elapsed=now.saturating_duration_since(*self.bucket_start.get_or_insert(now));
                if elapsed>=EXTENT_BUCKET {
                    self.previous_extent=if elapsed>=2*EXTENT_BUCKET {Vec2::ZERO} else {self.bucket_extent};
                    self.bucket_extent=Vec2::ZERO;
                    self.bucket_start=Some(now);
                }
                self.bucket_extent=self.bucket_extent.max(extent.min(Vec2::splat(6.)));
                self.extent=self.previous_extent.max(self.bucket_extent);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_camera_roundtrips_between_4k_and_fullhd() {
        let mut canvas = Canvas::default();
        let fallback = Rect::from_center_size(egui::pos2(-320., 400.), Vec2::splat(900.));
        let original = reference(Vec2::new(2560.,1440.)) * 1.5;
        canvas.budget.size = Some(Vec2::new(960.,1280.));
        for dpi in [1.5, 1., 1.25, 2., 1., 1.5] {
            let monitor = if dpi == 1.5 { Vec2::new(2560.,1440.) } else { Vec2::new(1920.,1080.) / dpi };
            canvas.sync_dpi(monitor, dpi);
            let cam = canvas.camera(fallback,dpi);
            assert_eq!(cam.center(),fallback.center());
            assert!((cam.size()*dpi-original).length()<0.01);
            assert!((canvas.budget.size.unwrap()*dpi-Vec2::new(1440.,1920.)).length()<0.01);
        }
    }

    #[test]
    fn handoff_keeps_physical_camera_after_resume() {
        let mut canvas = Canvas::default();
        for (start, end) in [(2., 1.), (1., 2.)] {
            canvas.sync_dpi(Vec2::new(1920.,1080.), start);
            let target = Rect::from_center_size(egui::pos2(-860.,470.), reference(Vec2::new(1920.,1080.)));
            let endpoint = canvas.camera(target, end);
            canvas.resume(target.size(), 1.);
            canvas.sync_dpi(Vec2::new(1920.,1080.), end);
            assert_eq!(canvas.camera(target, end), endpoint);
            assert_eq!(endpoint.size()*end, Vec2::new(1800.,1880.));
        }
    }

    #[test]
    fn growth_and_rounding_obey_physical_limits() {
        for dpi in [1.,1.25,1.5,2.,3.] {
            for px in [Vec2::new(5632.,4899.),Vec2::splat(4898.98),Vec2::new(9999.,500.)] {
                let request = px/dpi;
                let size = bounded_client(request,request,dpi);
                let out = (size*dpi).round();
                assert!(out.max_elem()<=8192. && out.x as u64*out.y as u64<=24_000_000);
                assert_eq!(bounded_client(request,size,dpi),size);
            }
        }
        let requested=Vec2::splat(2449.);
        assert_eq!(bounded_client(Vec2::new(2816.,2449.),requested,2.),requested);
    }

    #[test] fn suspended_or_maximized_window_never_resizes(){
        assert!(!drawable(true,false,900,940));assert!(!drawable(false,true,900,940));
        assert!(!drawable(false,false,1,1));assert!(drawable(false,false,900,940));
    }
    #[test] fn native_start_and_wheel_update_the_layout_before_the_same_frame(){
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW,DestroyWindow,IsWindowVisible,WS_POPUP};
        let hwnd=unsafe{CreateWindowExW(0,[83u16,84,65,84,73,67,0].as_ptr(),std::ptr::null(),
            WS_POPUP,200,300,440,610,std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null())};
        assert!(!hwnd.is_null());
        struct Owned(HWND); impl Drop for Owned{fn drop(&mut self){unsafe{DestroyWindow(self.0);}}}
        let _owned=Owned(hwnd);
        let ctx=egui::Context::default();
        let mut canvas=Canvas::default(); canvas.extent=Vec2::new(0.65,1.12);
        let mut raw=egui::RawInput::default();
        raw.screen_rect=Some(Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(440.,610.)));
        let center=egui::vec2(420.,605.);
        let measure=|hwnd|{
            let p=super::super::mode_input::client_origin(hwnd).unwrap();let mut b=RECT::default();
            assert!(unsafe{GetClientRect(hwnd,&mut b)}!=0);
            let d=egui::vec2((b.right-b.left) as f32,(b.bottom-b.top) as f32);
            (egui::vec2(p[0] as f32,p[1] as f32)+d*0.5,d)
        };
        let mut last=Vec2::ZERO;
        for (i,zoom) in [0.85,1.146,1.35,1.55,1.75,2.0,2.3].into_iter().enumerate(){
            // Production hook receives winit's prior layout, not a fictional
            // pre-adjusted rectangle. Advance only the throttle clock.
            canvas.issued=Some(Instant::now()-Duration::from_millis(650));
            // The very first coherent frame cannot be deferred, even when
            // the caller already received an RMB menu opening event.
            canvas.pre_input(&ctx,&mut raw,hwnd,zoom,i==0);
            let (at,size)=measure(hwnd);
            if i==0{assert!((size-egui::vec2(440.,610.)).length()>100.);}
            if i==1{
                // Menu-open path must postpone an otherwise-required large
                // grow at fixed native origin, without changing input layout.
                canvas.issued=Some(Instant::now()-Duration::from_secs(2));
                canvas.pre_input(&ctx,&mut raw,hwnd,2.5,true);
                assert_eq!(measure(hwnd),(at,size));
            }
            let scale=raw.viewport().native_pixels_per_point.unwrap()*ctx.zoom_factor();
            assert!((raw.screen_rect.unwrap().size()*scale-size).abs().max_elem()<=1.);
            assert!((at-center).abs().max_elem()<=1.);
            assert!((size-last).min_elem()>=0.);
            let mut observed_size=None; let _=ctx.run(raw.clone(),|ctx|{
                observed_size=Some(ctx.screen_rect().size()*ctx.pixels_per_point());
            });
            assert!((observed_size.unwrap()-size).abs().max_elem()<=1.);
            last=size;
        }
        // A mature shrink budget is likewise held until the menu closes.
        let prior=measure(hwnd);
        canvas.issued=Some(Instant::now()-Duration::from_secs(2));
        canvas.budget.previous_zoom=Some(0.85);
        canvas.budget.smaller_since=Some(Instant::now()-Duration::from_secs(2));
        canvas.pre_input(&ctx,&mut raw,hwnd,0.85,true);
        assert_eq!(measure(hwnd),prior);
        canvas.pre_input(&ctx,&mut raw,hwnd,0.85,false);
        let after=measure(hwnd);
        assert!((prior.1-after.1).max_elem()>10.);
        assert!((prior.0-after.0).abs().max_elem()<=1.);
        assert_eq!(unsafe{IsWindowVisible(hwnd)},0);
    }
    #[test] fn default_camera_uses_original_framing_and_surface(){
        let r=reference(Vec2::new(1920.,1080.));assert_eq!(r,Vec2::new(900.,940.));
        assert_eq!(desired(r,Vec2::ZERO,1.,1.),r);
        assert!((base_scale(r)-394.8).abs()<0.001);
    }
    #[test] fn close_inspection_fits_crown_at_every_yaw_and_dpi_without_rescaling_camera(){
        use crate::Pose;
        use egui::Pos2;
        let r=reference(Vec2::new(1920.,1080.));
        let mut model=Model::default(); model.unique=vec![glam::vec3(0.23,1.10,-0.30),glam::vec3(-0.15,-1.05,0.12)];
        let old=Rect::from_center_size(Pos2::new(450.,470.),r);
        for dpi in [1.,1.25,1.5,2.] {for zoom in [0.35,1.,1.7,2.5] {for angle in [0.,1.57,3.14,4.71] {
            let mut view=View::new(old,zoom,Pose::Front);view.add_yaw(angle);
            let mut canvas=Canvas::default();canvas.observe(&model,view,old,r,zoom);
            let size=desired(r,canvas.extent,zoom,dpi);
            let outer=Rect::from_center_size(old.center(),size);
            let adjusted=View::new(Rect::from_center_size(outer.center(),r),zoom,Pose::Front);
            assert_eq!(view.scale,adjusted.scale);
            for &p in &model.unique {let p=view.rot()*p;
                let screen=view.center+Vec2::new(p.x,-p.y)*view.scale;
                if zoom==2.5 && p.y>0. {assert!(!old.contains(screen));}
                assert!(outer.shrink(8.).contains(screen));
            }
        }}}
    }
    #[test] fn resize_preserves_negative_monitor_anchor_to_half_a_physical_pixel(){
        for old in [[900,940],[1125,1175],[1800,1880]] {
            let new=[old[0]+257,old[1]+1101]; let origin=[-1725,-15];
            let [x,y,w,h]=place(origin,old,new,[8,10]);assert_eq!([w,h],[new[0]+8,new[1]+10]);
            assert!((2*x+new[0]-(2*origin[0]+old[0])).abs()<=1);
            assert!((2*y+new[1]-(2*origin[1]+old[1])).abs()<=1);
        }
    }
    #[test] fn wheel_buffers_in_chunks_then_shrinks_only_after_zoom_settles(){
        let r=Vec2::new(900.,940.);let e=Vec2::new(0.65,1.05);let dpi=2.;
        let mut budget=Budget::default();let mut last=r;let mut growths=0;
        let t=Instant::now();
        for i in 0..=100 {
            let z=0.5+0.02*i as f32;
            let size=budget.fit(r,e,z,dpi,t+Duration::from_millis(20*i));
            assert!((desired(r,e,z,dpi)-size).max_elem()<=1.);
            if size!=last {growths+=1; last=size;}
            if i==42 {assert!(size.y<desired(r,e,super::super::ZOOM.1,dpi).y*0.8);}
        }
        assert!((2..=10).contains(&growths));
        for i in 1..=100 {
            let z=2.5-0.02*i as f32;
            assert_eq!(budget.fit(r,e,z,dpi,t+Duration::from_millis(2000+20*i)),last);
        }
        assert_eq!(budget.fit(r,e,0.5,dpi,t+Duration::from_millis(4001)),last);
        assert_eq!(budget.fit(r,e,0.5,dpi,t+Duration::from_millis(5450)),last);
        assert_eq!(budget.fit(r,e,0.5,dpi,t+Duration::from_millis(5600)),r);
        assert!(budget.fit(r,e,2.5,dpi,t+Duration::from_millis(5601)).y>=desired(r,e,2.5,dpi).y);
    }
    #[test] fn under_budget_height_changes_dont_grow_width_or_thrash_at_fixed_zoom(){
        let r=Vec2::new(900.,940.);let mut b=Budget::default();let t=Instant::now();
        let size=b.fit(r,Vec2::new(0.5,1.25),1.2,2.,t);
        assert_eq!(size.x,r.x);assert!(size.y>r.y);
        for i in 1..120 {let e=Vec2::new(0.5,1.25+(i%3) as f32*0.005);
            assert_eq!(b.fit(r,e,1.2,2.,t+Duration::from_millis(30*i)),size);}
    }
    #[test] fn varying_frame_rates_do_not_pump_window_while_wheel_is_moving(){
        for hz in [30u32,60,144] {
            let r=Vec2::new(900.,940.);let e=Vec2::new(0.65,1.05);let dpi=2.;
            let mut b=Budget::default();let mut previous=r;let mut growth=0;
            let start=Instant::now();
            let frame=|i:u32,z:f32,b:&mut Budget| {
                b.fit(r,e,z,dpi,start+Duration::from_secs_f64(i as f64/hz as f64))
            };
            for i in 0..=2*hz {
                let z=0.5+i as f32/hz as f32;let size=frame(i,z,&mut b);
                assert!((desired(r,e,z,dpi)-size).max_elem()<=1.);
                assert!((size-previous).min_elem()>=0.);
                if size!=previous {growth+=1;} previous=size;
            }
            assert!((2..=10).contains(&growth));
            for i in 1..=2*hz {assert_eq!(frame(2*hz+i,2.5-i as f32/hz as f32,&mut b),previous);}
            let mut trims=0;
            for i in 1..=2*hz {let size=frame(4*hz+i,0.5,&mut b);
                if size!=previous {trims+=1;}previous=size;}
            assert_eq!(trims,1);assert_eq!(previous,r);
        }
    }
    #[test] fn sizing_hysteresis_for_bucket_jitter(){
        let r=Vec2::new(900.,940.);
        assert_eq!(resized_client(Vec2::new(1024.,1984.),Vec2::new(1024.,1920.),r),Vec2::new(1024.,1984.));
        assert_eq!(resized_client(Vec2::new(1024.,1984.),r,r),r);
        let size=desired(r,Vec2::splat(500.),2.5,2.)*2.;
        assert!(size.max_elem()<=8192. && size.x*size.y<=24_000_004.);
    }
}
