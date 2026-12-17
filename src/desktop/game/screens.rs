//! OpenANI OS and explicitly selected mirror sources. Frames never enter chat or DSH.
use eframe::egui;
use super::openani_os::Display;
use glam::{Mat4,vec3};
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

#[derive(Default)]
pub(super) struct Displays {
    powered: bool,
    pub os: super::openani_os::Desktop,
    blank: [bool;2],
    fan_speed: f32,
    fan_angle: f32,
    feeds: [Option<Feed>;2],
    request: Option<usize>,
    message: Option<(String,Instant)>,
    #[cfg(target_os="windows")]
    exclusion: Option<Arc<platform::Exclusion>>,
}

struct Feed {
    area: Area,
    source: platform::Source,
    rx: Receiver<Result<Picture,String>>,
    latest: Option<Picture>,
    started: Instant,
}

impl Displays {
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
        self.blank=[false;2];
        self.request=None;
        self.feeds=[None,None];
        self.message=None;
        #[cfg(target_os="windows")]
        if self.exclusion.as_ref().is_some_and(|g|Arc::strong_count(g)==1){ self.exclusion=None; }
    }

    pub fn tick_fans(&mut self, dt:f32) {
        self.fan_speed=if self.powered { (self.fan_speed+dt*1.7).min(1.) }
            else { (self.fan_speed-dt*0.91).max(0.) };
        self.fan_angle=(self.fan_angle+dt*9.4*self.fan_speed)%std::f32::consts::TAU;
    }

    pub fn case_pose(&self) -> [f32;4] {
        [self.powered as u8 as f32,0.,self.fan_angle,self.fan_speed]
    }

    pub fn notice(&mut self, text: String) { self.message = Some((text,Instant::now())); }

    pub fn active(&self, index: usize) -> bool { self.local(index) || self.feeds[index].is_some() }

    pub fn local(&self,i:usize)->bool {
        self.powered && !self.blank[i] && self.feeds[i].is_none() && self.request!=Some(i)
    }

    pub fn select_system(&mut self,i:usize,enabled:bool) {
        self.feeds[i]=None;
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
        if !self.powered { return; }
        self.message = None;
        self.os.hide(Display::Monitor(i));
        self.request=Some(i);
    }

    pub fn textures(&self) -> [Option<Snapshot>;2] {
        std::array::from_fn(|i| if self.local(i) {self.os.picture(Display::Monitor(i))}
            else {self.feeds[i].as_ref()?.latest.clone().map(Snapshot::from)})
    }

    #[cfg(windows)]
    pub(super) fn exclude_game(&mut self,frame:&eframe::Frame)->Result<Arc<platform::Exclusion>,String>{
        if self.exclusion.is_none(){self.exclusion=Some(Arc::new(platform::Exclusion::set(frame)?));}
        Ok(self.exclusion.as_ref().unwrap().clone())
    }
    fn start(&mut self, index: usize, _frame: &eframe::Frame) -> Result<(),String> {
        #[cfg(target_os="windows")]
        self.exclude_game(_frame)?;
        let (tx,rx) = mpsc::sync_channel(1);
        let area = Area::default();
        let source = platform::Source::open(index,tx,area.clone())?;
        self.feeds[index] = Some(Feed {source,area,rx,latest:None,started:Instant::now()});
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
                else if clip.w<1.6 { 30 } else { 10 });
            let error = match feed.rx.try_recv() {
                Ok(Ok(image)) => { feed.latest = Some(image); None }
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
                *slot = None;
            }
        }
        self.os.update(rate);
        #[cfg(target_os="windows")]
        if self.feeds.iter().all(Option::is_none) && self.exclusion.as_ref().is_some_and(|g|Arc::strong_count(g)==1) { self.exclusion = None; }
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
        let waiting = match (cfg!(target_os="linux"),super::russian()) {
            (true,true)=>"Выбери окно или экран без игры в системном диалоге  ·  Esc отменить",
            (true,false)=>"Choose a window or another display in the system dialog  ·  Esc to cancel",
            (false,true)=>"Подключаем экран  ·  Esc отменить",
            (false,false)=>"Connecting to display  ·  Esc to cancel",
        };
        let text = self.message.as_ref().filter(|(_,t)| t.elapsed()<Duration::from_secs(6))
            .map(|(s,_)| s.as_str()).or_else(|| self.choosing().then_some(waiting));
        if let Some(label) = text {
            let pos = rect.center_top()+egui::vec2(0.,54.);
            let line = overlay.layout_no_wrap(label.into(),egui::FontId::proportional(16.),egui::Color32::WHITE);
            overlay.rect_filled(egui::Rect::from_center_size(pos,line.size()+egui::vec2(28.,16.)),15.,
                egui::Color32::from_black_alpha(210));
            overlay.galley(pos-line.size()*0.5,line,egui::Color32::WHITE);
        }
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
struct Pump(Arc<AtomicU32>);

#[cfg(any(target_os="windows",target_os="macos"))]
impl Pump {
    fn new(index: usize, tx: Sender, area: Area) -> Self {
        let signal = Arc::new(AtomicU32::new(15));
        let fps = signal.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<(),String> {
                let mut device = platform::Device::open(index)?;
                loop {
                    let rate = fps.load(Ordering::Acquire);
                    if rate==u32::MAX { break; }
                    let start = Instant::now();
                    if rate>0 {
                        if let Some(image) = device.read()? {
                            if let Some(geometry) = device.geometry() { *area.lock().unwrap() = Some(geometry); }
                            if matches!(tx.try_send(Ok(Arc::new(image))),Err(mpsc::TrySendError::Disconnected(_))) { break; }
                        }
                    }
                    let ms = if rate==0 { 90 } else { 1000/rate };
                    std::thread::sleep(Duration::from_millis(ms as u64).saturating_sub(start.elapsed()));
                }
                Ok(())
            })();
            if let Err(e) = result { let _ = tx.try_send(Err(e)); }
        });
        Self(signal)
    }
    fn rate(&self, fps: u32) { self.0.store(fps,Ordering::Release); }
}

#[cfg(any(target_os="windows",target_os="macos"))]
impl Drop for Pump {
    fn drop(&mut self) { self.0.store(u32::MAX, Ordering::Release); }
}

#[cfg(target_os="linux")]
pub(super) fn tv_portal() -> Result<(impl Drop, Receiver<Result<Picture,String>>),String> {
    let (tx,rx)=mpsc::sync_channel(1);
    Ok((platform::Source::open(0,tx,Area::default())?,rx))
}
