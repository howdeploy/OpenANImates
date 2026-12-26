//! OpenANI OS and explicitly selected mirror sources. Frames never enter chat or DSH.
use eframe::egui;
use super::openani_os::Display;
use glam::{Mat4,Vec3,vec3};
use std::sync::{Arc,mpsc::{self,Receiver,SyncSender,TryRecvError}};
use std::time::{Duration,Instant};

#[cfg(target_os="linux")]
#[path="capture_linux.rs"]
mod platform;
#[cfg(target_os="windows")]
#[path="capture_windows.rs"]
mod platform;
#[cfg(target_os="macos")]
#[path="capture_macos.rs"]
mod platform;

pub(super) const WIDTH: usize = 1280;
pub(super) const HEIGHT: usize = 720;
#[cfg(not(target_os="windows"))]
const SIZE: usize = WIDTH*HEIGHT*4;
pub(super) type Picture = Arc<Vec<u8>>;
type Sender = SyncSender<Result<Picture,String>>;

#[derive(Clone)]
pub(super) struct Snapshot {
    pub pixels: Picture,
    pub size: [usize;2],
    // A patch is valid only on the exact image that preceded it.
    pub patch: Option<(std::sync::Weak<Vec<u8>>, [usize;4])>,
}

impl From<Picture> for Snapshot {
    fn from(pixels:Picture)->Self { Self {pixels,size:[WIDTH,HEIGHT],patch:None} }
}

#[derive(Clone,Copy)]
struct Geometry {
    origin: Option<egui::Pos2>,
    size: egui::Vec2,
}

type Area = Arc<std::sync::Mutex<Option<Geometry>>>;

impl Geometry {
    // The projected panel is 16:9. Only its letterboxed content maps to a desktop.
    fn content(self) -> egui::Rect {
        let frame = egui::vec2(WIDTH as f32,HEIGHT as f32);
        let scale = (frame.x/self.size.x).min(frame.y/self.size.y);
        egui::Rect::from_center_size(egui::pos2(0.5,0.5),self.size*scale/frame)
    }
}

pub(super) struct Displays {
    powered: bool,
    pub os: super::openani_os::Desktop,
    blank: [bool;2],
    clock: [bool;2],
    pub(super) brightness: [f32;2],
    private: bool,
    fan_speed: f32,
    fan_angle: f32,
    feeds: [Option<Feed>;2],
    request: Option<usize>,
    message: Option<(String,Instant)>,
    #[cfg(target_os="windows")]
    exclusion: Option<platform::Exclusion>,
}

struct Feed {
    area: Area,
    source: platform::Source,
    rx: Receiver<Result<Picture,String>>,
    latest: Option<Picture>,
    started: Instant,
    glow: [Vec3;2],
    size:[usize;2],
    sampled: Instant,
    #[cfg(target_os="windows")]
    portal_source: Option<u64>,
}

impl Default for Displays {
    fn default()->Self{
        Self{powered:false,os:Default::default(),blank:[false;2],clock:[false;2],brightness:[1.;2],
            private:false,fan_speed:0.,fan_angle:0.,feeds:[None,None],request:None,message:None,
            #[cfg(target_os="windows")] exclusion:None}
    }
}
impl Displays {
    pub fn private(&self)->bool{self.private}
    pub fn set_private(&mut self,on:bool){
        self.private=on;
        if !on{return;}
        self.request=None;
        for i in 0..2 {
            if self.feeds[i].is_some(){
                self.blank[i]=true;
                self.feeds[i]=None;
            }
        }
        #[cfg(target_os="windows")]
        {self.exclusion=None;}
    }
    pub fn clock(&self,i:usize)->bool{self.powered && self.clock[i]}
    pub fn role(&self,i:usize)->u8{
        if self.clock[i] {3} else if self.feeds[i].is_some() || self.request==Some(i) {2}
        else if self.blank[i] {0} else {1}
    }
    pub fn set_role(&mut self,i:usize,role:u8){
        if role==2{
            if !self.private{self.set_power(true);self.mirror(i);}
        }else{
            if role!=0{self.set_power(true);}
            self.select_system(i,role==1);
            self.clock[i]=role==3;
        }
    }
    pub fn swap_roles(&mut self){
        self.feeds.swap(0,1);self.blank.swap(0,1);self.clock.swap(0,1);
        self.request=self.request.map(|i|1-i);
        self.os.swap_monitors();
    }
    pub fn powered(&self) -> bool { self.powered }

    // Power belongs to the simulated case. Only the player can start a feed.
    pub fn set_power(&mut self, on: bool) {
        self.powered=on;
        if !on {
            self.clear_monitors();
            if !self.os.on(Display::Phone) {self.os=Default::default();}
        }
    }

    pub fn disconnect(&mut self) {
        self.os=Default::default();
        self.clear_monitors();
    }

    fn clear_monitors(&mut self) {
        self.blank=[false;2];self.clock=[false;2];
        self.request=None;
        self.feeds=[None,None];
        self.message=None;
        #[cfg(target_os="windows")]
        { self.exclusion=None; }
    }

    pub fn tick_fans(&mut self, dt:f32) {
        self.fan_speed=if self.powered { (self.fan_speed+dt*1.7).min(1.) }
            else { (self.fan_speed-dt*0.91).max(0.) };
        self.fan_angle=(self.fan_angle+dt*9.4*self.fan_speed)%std::f32::consts::TAU;
    }

    pub fn case_pose(&self) -> [f32;4] {
        [self.powered as u8 as f32,0.,self.fan_angle,self.fan_speed]
    }

    pub(super) fn clear_notice258(&mut self){self.message=None;}

    pub fn notice(&mut self, text: String) {
        // Repeated attempts should not keep restarting the same warning.
        if self.message.as_ref().is_some_and(|(old,t)|*old==text && t.elapsed()<Duration::from_secs(6)){return;}
        self.message = Some((text,Instant::now()));
    }

    pub fn active(&self, index: usize) -> bool { self.local(index) || self.feeds[index].is_some() }

    pub fn local(&self,i:usize)->bool {
        self.powered && !self.blank[i] && !self.clock[i] && self.feeds[i].is_none() && self.request!=Some(i)
    }

    pub fn select_system(&mut self,i:usize,enabled:bool) {
        self.feeds[i]=None;
        self.clock[i]=false;
        self.blank[i]=!enabled;
        self.message=None;
        if !enabled { self.os.hide(Display::Monitor(i)); }
    }

    pub fn ready(&self, index: usize) -> bool {
        self.feeds[index].as_ref().is_some_and(|f| f.latest.is_some())
    }

    fn geometry(&self, index: usize) -> Option<Geometry> {
        *self.feeds[index].as_ref()?.area.lock().ok()?
    }

    #[cfg(target_os="windows")]
    pub fn desktop_rect(&self,index:usize)->Option<egui::Rect> {
        let g=self.geometry(index)?;
        Some(egui::Rect::from_min_size(g.origin?,g.size))
    }

    pub fn content(&self, index: usize) -> egui::Rect {
        self.geometry(index).map(Geometry::content)
            .unwrap_or_else(|| egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.,1.)))
    }

    pub fn desktop(&self, index: usize) -> bool { self.geometry(index).is_some() }

    #[cfg(any(target_os="windows",target_os="macos"))]
    pub fn native_pointer(&self, selected: usize) -> Option<(usize,egui::Pos2)> {
        let p = platform::pointer()?;
        [selected,1-selected].into_iter().find_map(|i| {
            let g = self.geometry(i)?;
            let origin = g.origin?;
            if !self.ready(i) || p.x<origin.x || p.y<origin.y
                || p.x>=origin.x+g.size.x || p.y>=origin.y+g.size.y { return None; }
            let content = g.content();
            Some((i,content.min + (p-origin)/g.size*content.size()))
        })
    }

    pub fn escape(&self) -> bool {
        #[cfg(any(target_os="windows",target_os="macos"))]
        { platform::escape() }
        #[cfg(target_os="linux")]
        { false }
    }

    pub fn handoff(&self, index: usize, uv: egui::Pos2, outputs: &[egui::Rect], game: Option<egui::Rect>) -> bool {
        let Some(g) = self.geometry(index) else { return false };
        let mut matched = outputs.iter().filter(|r| {
            (r.size()-g.size).abs().max_elem()<1.1 && !game.is_some_and(|win| r.contains(win.center()))
        });
        let origin = match g.origin {
            Some(p) => p,
            None => match (matched.next(),matched.next()) {
                (Some(rect),None) => rect.min,
                _ => return false,
            },
        };
        let bounds = g.content();
        let point = origin + ((bounds.clamp(uv)-bounds.min)/bounds.size()*(g.size-egui::Vec2::splat(1.))).round();
        platform::place_cursor(point,outputs)
    }

    pub fn choosing(&self) -> bool {
        self.request.is_some() || self.feeds.iter().flatten().any(|f| f.latest.is_none())
    }

    pub fn mirror(&mut self, i: usize) {
        if !self.powered || self.private { return; }
        self.clock[i]=false;
        self.message = None;
        self.os.hide(Display::Monitor(i));
        self.request=Some(i);
    }

    #[cfg(target_os="windows")]
    pub fn updated_since(&self,i:usize,at:Instant)->bool {
        self.feeds[i].as_ref().is_some_and(|f|f.sampled>=at)
    }

    #[cfg(target_os="windows")]
    pub fn near_monitor(&self,index:Option<usize>){
        for (i,f) in self.feeds.iter().enumerate(){
            if let Some(feed)=f{feed.source.detail(index==Some(i));}
        }
    }
    pub fn desk_glow(&self)->[[f32;4];4] {
        std::array::from_fn(|i|self.feeds[i/2].as_ref().filter(|f|f.latest.is_some())
            .map_or([0.;4],|f|(f.glow[i%2]*self.brightness[i/2]).extend(1.).to_array()))
    }

    pub fn textures(&self) -> [Option<Snapshot>;2] {
        std::array::from_fn(|i| if self.local(i) {self.os.picture(Display::Monitor(i))}
            else {{
                let f=self.feeds[i].as_ref()?;
                Some(Snapshot{pixels:f.latest.clone()?,size:f.size,patch:None})
            }})
    }

    #[cfg(target_os="windows")]
    pub fn mirroring(&self,i:usize)->bool{ self.feeds[i].is_some() }
    #[cfg(target_os="windows")]
    pub fn stop_portal(&mut self,i:usize){
        self.feeds[i]=None;
        if self.feeds.iter().all(Option::is_none){self.exclusion=None;}
    }
    #[cfg(target_os="windows")]
    pub fn pause_portal(&self){for feed in self.feeds.iter().flatten(){feed.source.rate(0);}}
    #[cfg(target_os="windows")]
    pub fn portal_source(&self,i:usize)->Option<u64>{self.feeds[i].as_ref()?.portal_source}
    #[cfg(target_os="windows")]
    pub fn portal_sources()->Vec<(u64,String)>{
        platform::sources().into_iter().map(|s|(s.id,s.name)).collect()
    }
    #[cfg(target_os="windows")]
    pub fn start_portal(&mut self,index:usize,id:u64,frame:&eframe::Frame)->Result<(),String>{
        let (tx,rx)=mpsc::sync_channel(1);
        let area=Area::default();
        if self.exclusion.is_none(){self.exclusion=Some(platform::Exclusion::set(frame)?);}
        let source=match platform::Source::open_portal(id,tx,area.clone()){
            Ok(s)=>s,
            Err(e)=>{self.select_system(index,false);if self.feeds.iter().all(Option::is_none){self.exclusion=None;}return Err(e);}
        };
        self.feeds[index]=Some(Feed{source,area,rx,latest:None,started:Instant::now(),glow:[Vec3::ZERO;2],size:[WIDTH,HEIGHT],sampled:Instant::now(),portal_source:Some(id)});
        Ok(())
    }
    pub(super) fn start(&mut self, index: usize, _frame: &eframe::Frame) -> Result<(),String> {
        #[cfg(target_os="windows")]
        if self.exclusion.is_none() { self.exclusion = Some(platform::Exclusion::set(_frame)?); }
        let (tx,rx) = mpsc::sync_channel(1);
        let area = Area::default();
        let source = platform::Source::open(index,tx,area.clone())?;
        self.feeds[index] = Some(Feed {source,area,rx,latest:None,started:Instant::now(),glow:[Vec3::ZERO;2],size:[WIDTH,HEIGHT],sampled:Instant::now(), #[cfg(target_os="windows")] portal_source:None});
        Ok(())
    }

    // Called at the start of a frame, after winit has processed CursorGrab::None.
    pub fn open_requested(&mut self, frame: &eframe::Frame) {
        if let Some(i) = self.request.take() {
            if let Err(e) = self.start(i,frame) { self.message = Some((e,Instant::now())); }
        }
    }

    pub fn cancel_choice(&mut self) {
        self.request=None;
        for slot in &mut self.feeds {
            if slot.as_ref().is_some_and(|feed|feed.latest.is_none()) { *slot=None; }
        }
    }

    pub fn update(&mut self, ctx: &egui::Context, rect: egui::Rect, matrix: Mat4, focused: bool, cursor:Option<Display>) {
        // The handheld does not depend on sight of the desk or power to the tower.
        let mut rate=if cursor==Some(Display::Phone) && self.os.on(Display::Phone) {60} else {0};
        for (i,slot) in self.feeds.iter_mut().enumerate() {
            let clip = matrix * vec3(if i==0 {-0.42} else {0.42},1.225,-2.59).extend(1.);
            let visible = clip.w>0. && clip.x.abs()<clip.w+0.9 && clip.y.abs()<clip.w+0.65;
            if self.os.on(Display::Monitor(i)) && focused && visible {
                rate=if cursor==Some(Display::Monitor(i)) {60} else {8};
            }
            let Some(feed) = slot else { continue };
            feed.source.rate(if feed.latest.is_none() { 15 }
                else if !focused || !visible { 0 }
                else if clip.w<1.6 { 30 } else { 8 });
            let error = match feed.rx.try_recv() {
                Ok(Ok(image)) => {
                    // A small stratified sample per new local frame. Smooth flashes over ~200 ms.
                    // Windows always pads to a 16:9 texture, including portrait desktops.
                    #[cfg(target_os="windows")]
                    {
                        const BLOCK:usize=16*9*4;
                        let units=((image.len()/BLOCK) as f64).sqrt() as usize;
                        if units==0 || units*units*BLOCK!=image.len(){continue;}
                        feed.size=[16*units,9*units];
                    }
                    let [w,h]=feed.size;
                    let mut color=[Vec3::ZERO;2];
                    for y in 0..9 {
                        for x in 0..16 {
                            let p=4*(((2*y+1)*h/18)*w+(2*x+1)*w/32);
                            let rgb=vec3(image[p] as f32,image[p+1] as f32,image[p+2] as f32)/255.;
                            color[x/8]+=rgb*rgb;
                        }
                    }
                    let a=if feed.latest.is_none(){1.}else{1.-(-5.*feed.sampled.elapsed().as_secs_f32()).exp()};
                    for (g,c) in feed.glow.iter_mut().zip(color){*g=g.lerp(c/72.,a);}
                    feed.sampled=Instant::now();
                    feed.latest=Some(image);
                    None
                }
                Ok(Err(e)) => Some(e),
                Err(TryRecvError::Disconnected) if feed.latest.is_none() => Some(if super::russian() {
                    "Источник не выбран. Нажми E на мониторе, чтобы попробовать снова".into()
                } else { "No source selected. Press E on the monitor to retry".into() }),
                Err(TryRecvError::Disconnected) => Some(if super::russian() {
                    "Трансляция остановлена".into()
                } else { "Screen sharing stopped".into() }),
                Err(TryRecvError::Empty) if feed.latest.is_none() && feed.started.elapsed()>Duration::from_secs(90) =>
                    Some(if super::russian() { "Время выбора экрана истекло".into() } else { "Screen selection timed out".into() }),
                Err(TryRecvError::Empty) => None,
            };
            if let Some(e) = error {
                self.message = Some((e,Instant::now()));
                // Do not show stale private pixels or silently substitute the local OS.
                self.blank[i]=true;
                *slot = None;
            }
        }
        self.os.update(rate);
        #[cfg(target_os="windows")]
        if self.feeds.iter().all(Option::is_none) { self.exclusion = None; }
        let overlay = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle,egui::Id::new("local display")));
        if self.feeds.iter().any(Option::is_some) {
            // A short status stripe is also the feedback signature in a portal image.
            for (i,rgb) in STRIPE.iter().enumerate() {
                let w = rect.width()*0.008;
                let origin = rect.left_top()+egui::vec2(w*(i as f32+1.),rect.height()*0.012);
                overlay.rect_filled(egui::Rect::from_min_size(origin,egui::vec2(w+0.2,rect.height()*0.009)),
                    0.,egui::Color32::from_rgb(rgb[0],rgb[1],rgb[2]));
            }
        }
    }

    /// Unthemed device/room status; the apartment owns its visual placement.
    pub(super) fn status_notice116(&self) -> Option<&str> {
        let waiting = match (cfg!(target_os="linux"),super::russian()) {
            (true,true)=>"Выбери окно или экран без игры в системном диалоге  ·  Esc отменить",
            (true,false)=>"Choose a window or another display in the system dialog  ·  Esc to cancel",
            (false,true)=>"Подключаем экран  ·  Esc отменить",
            (false,false)=>"Connecting to display  ·  Esc to cancel",
        };
        self.message.as_ref().filter(|(_,t)| t.elapsed()<Duration::from_secs(6))
            .map(|(s,_)| s.as_str()).or_else(|| self.choosing().then_some(waiting))
    }
}

const STRIPE: [[u8;3];6] = [
    [56,209,196],[246,122,103],[56,209,196],[27,29,53],[246,122,103],[255,228,149],
];

#[cfg(target_os="linux")]
fn recursive(pixels: &[u8]) -> bool {
    // Look in the top-left including the letterbox offset of an ultrawide source.
    for y in (0..HEIGHT/3).step_by(2) {
        for x in (2..WIDTH/3).step_by(3) {
            let pixel = |x:usize| &pixels[(y*WIDTH+x)*4..][..3];
            let matches = |x:usize, rgb:[u8;3]| pixel(x).iter().zip(rgb)
                .all(|(&c,v)| c.abs_diff(v)<36);
            if !matches(x,STRIPE[0]) { continue; }
            for w in 4..=11 {
                if STRIPE.iter().enumerate().skip(1).all(|(i,&c)| matches(x+i*w,c)) { return true; }
            }
        }
    }
    false
}

#[cfg(any(target_os="windows",target_os="macos"))]
use std::sync::atomic::{AtomicU32,Ordering};

#[cfg(any(target_os="windows",target_os="macos"))]
struct Pump(Arc<AtomicU32>,Arc<std::sync::atomic::AtomicBool>);

#[cfg(any(target_os="windows",target_os="macos"))]
impl Pump {
    fn new(index:usize,tx:Sender,area:Area)->Self{
        Self::new_source(index,tx,area,#[cfg(target_os="windows")] None)
    }
    fn new_source(index: usize, tx: Sender, area: Area,#[cfg(target_os="windows")] selected:Option<u64>) -> Self {
        let signal = Arc::new(AtomicU32::new(15));
        let fps = signal.clone();
        let detail=Arc::new(std::sync::atomic::AtomicBool::new(false));
        let arc_dedup=cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var("OPENANI_QA_SCREEN_ARC_DEDUP").as_deref()==Ok("on");
        #[cfg(target_os="windows")]
        let near=detail.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<(),String> {
                let mut last_sent:std::sync::Weak<Vec<u8>>=Default::default();
                #[cfg(target_os="windows")]
                let mut device=platform::Device::open_source(index,selected)?;
                #[cfg(target_os="macos")]
                let mut device=platform::Device::open(index)?;
                loop {
                    let rate = fps.load(Ordering::Acquire);
                    if rate==u32::MAX { break; }
                    let start = Instant::now();
                    if rate>0 {
                        #[cfg(target_os="windows")]
                        device.detail(near.load(Ordering::Relaxed));
                        if let Some(image) = device.read()? {
                            if let Some(geometry) = device.geometry() { *area.lock().unwrap() = Some(geometry); }
                            if arc_dedup {
                                // Keep EVERY original feed event and timing, even identical pixels;
                                // the receiver must still smooth desk glow. Only share allocation.
                                let previous=last_sent.upgrade();
                                let same=previous.as_ref().is_some_and(|v|v.as_slice()==image.as_slice());
                                let payload=if same {previous.unwrap()}else{Arc::new(image)};
                                let weak=Arc::downgrade(&payload);
                                match tx.try_send(Ok(payload)){
                                    Ok(())=>last_sent=weak,
                                    Err(mpsc::TrySendError::Full(_))=>{},
                                    Err(mpsc::TrySendError::Disconnected(_))=>break,
                                }
                            }else if matches!(tx.try_send(Ok(Arc::new(image))),Err(mpsc::TrySendError::Disconnected(_))) { break; }
                        }
                    }
                    let ms = if rate==0 { 90 } else { 1000/rate };
                    std::thread::sleep(Duration::from_millis(ms as u64).saturating_sub(start.elapsed()));
                }
                Ok(())
            })();
            if let Err(e) = result { let _ = tx.try_send(Err(e)); }
        });
        Self(signal,detail)
    }
    fn rate(&self, fps: u32) { self.0.store(fps,Ordering::Release); }
}

#[cfg(any(target_os="windows",target_os="macos"))]
impl Drop for Pump {
    fn drop(&mut self) { self.0.store(u32::MAX, Ordering::Release); }
}
