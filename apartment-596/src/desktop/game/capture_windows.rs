use super::{HEIGHT,WIDTH,Pump,Sender,Area,Geometry};
use eframe::egui;
use raw_window_handle::{HasWindowHandle,RawWindowHandle};
use std::{ptr::{null,null_mut},mem::size_of};
use windows_sys::Win32::{
    Foundation::{HWND,RECT,LPARAM},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::{GetWindowDisplayAffinity,SetWindowDisplayAffinity,WDA_EXCLUDEFROMCAPTURE},
};

pub(super) struct Exclusion { handle: isize, old: u32 }
impl Exclusion {
    pub fn set(frame: &eframe::Frame) -> Result<Self,String> {
        let RawWindowHandle::Win32(window) = frame.window_handle().map_err(|e| e.to_string())?.as_raw()
            else { return Err("Missing Windows handle".into()) };
        let handle = window.hwnd.get();
        let mut old = 0;
        unsafe {
            if GetWindowDisplayAffinity(handle as HWND,&mut old)==0 ||
                SetWindowDisplayAffinity(handle as HWND,WDA_EXCLUDEFROMCAPTURE)==0 {
                return Err("Windows could not exclude the game from capture".into());
            }
        }
        Ok(Self {handle,old})
    }
}
impl Drop for Exclusion {
    fn drop(&mut self) { unsafe { SetWindowDisplayAffinity(self.handle as HWND,self.old); } }
}

pub(super) struct Source(Pump);
impl Source {
    pub fn open(index:usize, tx: Sender, area: Area) -> Result<Self,String> { Ok(Self(Pump::new(index,tx,area))) }
    pub fn open_portal(id:u64,tx:Sender,area:Area)->Result<Self,String>{
        if !sources().iter().any(|s|s.id==id){return Err(unavailable());}
        Ok(Self(Pump::new_source(0,tx,area,Some(id))))
    }
    pub fn detail(&self,active:bool){self.0.1.store(active,std::sync::atomic::Ordering::Relaxed);}
    pub fn rate(&self,fps:u32) { self.0.rate(fps); }
}

pub(super) fn place_cursor(point: egui::Pos2, _: &[egui::Rect]) -> bool {
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SetCursorPos(point.x as i32,point.y as i32)!=0 }
}

pub(super) fn pointer() -> Option<egui::Pos2> {
    let mut p = windows_sys::Win32::Foundation::POINT { x:0,y:0 };
    (unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) }!=0)
        .then(|| egui::pos2(p.x as f32,p.y as f32))
}

pub(super) fn escape() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState,VK_ESCAPE};
    unsafe { GetAsyncKeyState(i32::from(VK_ESCAPE))<0 }
}

unsafe extern "system" fn collect(_:HMONITOR, _:HDC, rect:*mut RECT, data:LPARAM) -> i32 {
    if !rect.is_null() { (*(data as *mut Vec<RECT>)).push(*rect); }
    1
}

fn unavailable()->String {
    if super::super::russian() {"Выбранный экран Windows недоступен. Выбери источник заново в настройках.".into()}
    else {"Selected Windows display unavailable. Choose a source again in Settings.".into()}
}
#[derive(Clone)]
pub(super) struct MonitorSource {
    pub id:u64,
    pub name:String,
    pub primary:bool,
    area:RECT,
}
fn wide_string(s:&[u16])->String{String::from_utf16_lossy(&s[..s.iter().position(|&c|c==0).unwrap_or(s.len())])}
fn monitor_source(h:HMONITOR)->Option<MonitorSource>{
    unsafe {
        let mut info:MONITORINFOEXW=std::mem::zeroed();
        info.monitorInfo.cbSize=size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(h,&mut info.monitorInfo)==0{return None;}
        let mut device:DISPLAY_DEVICEW=std::mem::zeroed();
        device.cb=size_of::<DISPLAY_DEVICEW>() as u32;
        // Device interface path identifies the attached monitor, not its position in
        // the enumeration. Include GDI device only if Windows has no interface ID.
        let found=EnumDisplayDevicesW(info.szDevice.as_ptr(),0,&mut device,
            windows_sys::Win32::UI::WindowsAndMessaging::EDD_GET_DEVICE_INTERFACE_NAME)!=0;
        let ident=if found && device.DeviceID[0]!=0{wide_string(&device.DeviceID)}else{wide_string(&info.szDevice)};
        let id=ident.as_bytes().iter().fold(14695981039346656037u64,|h,&v|(h^u64::from(v)).wrapping_mul(1099511628211)).max(1);
        let r=info.monitorInfo.rcMonitor;
        let display=wide_string(&info.szDevice);
        let label=if found && device.DeviceString[0]!=0{wide_string(&device.DeviceString)}else{display.clone()};
        Some(MonitorSource{id,name:format!("{} · {}×{} ({})",label,r.right-r.left,r.bottom-r.top,display.trim_start_matches(r"\\.\\")),primary:info.monitorInfo.dwFlags&1!=0,area:r})
    }
}
unsafe extern "system" fn collect_sources(h:HMONITOR,_:HDC,_:*mut RECT,data:LPARAM)->i32{
    if let Some(s)=monitor_source(h){(*(data as *mut Vec<MonitorSource>)).push(s);}
    1
}
pub(super) fn sources()->Vec<MonitorSource>{
    let mut list:Vec<MonitorSource>=Vec::new();
    unsafe {EnumDisplayMonitors(null_mut(),null(),Some(collect_sources),&mut list as *mut Vec<MonitorSource> as LPARAM);}
    list.sort_by_key(|s|(!s.primary,s.area.left,s.area.top));
    list
}
fn same_rect(a:RECT,b:RECT)->bool{(a.left,a.top,a.right,a.bottom)==(b.left,b.top,b.right,b.bottom)}

pub(super) struct Device {
    selected:Option<u64>,
    desktop: HDC,
    target: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    pixels: *mut u8,
    area: RECT,
    size:[usize;2],
}

impl Device {
    pub fn geometry(&self) -> Option<Geometry> {
        let a = self.area;
        Some(Geometry { origin:Some(egui::pos2(a.left as f32,a.top as f32)),
            size:egui::vec2((a.right-a.left) as f32,(a.bottom-a.top) as f32) })
    }

    pub fn open(index: usize) -> Result<Self,String> {Self::open_source(index,None)}
    pub fn open_source(index:usize,selected:Option<u64>)->Result<Self,String>{
        if let Some(id)=selected {
            let source=sources().into_iter().find(|s|s.id==id).ok_or_else(unavailable)?;
            return Self::allocate(source.area,[WIDTH,HEIGHT],selected);
        }
        unsafe {
            let mut list: Vec<RECT> = Vec::new();
            EnumDisplayMonitors(null_mut(),null(),Some(collect),&mut list as *mut Vec<RECT> as LPARAM);
            list.sort_by_key(|r| (r.left,r.top));
            let area = *list.get(index).or_else(|| list.first()).ok_or("Missing Windows display")?;
            Self::allocate(area,[WIDTH,HEIGHT],None)
        }
    }

    pub(super) fn detail(&mut self,near:bool){
        let a=self.area;
        let units=if near {
            (((a.right-a.left) as usize).div_ceil(16).max(((a.bottom-a.top) as usize).div_ceil(9))).clamp(80,240)
        }else{80};
        let size=[16*units,9*units];
        if size!=self.size {
            if let Ok(new)=Self::allocate(a,size,self.selected){
                *self=new;
                if cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_PORTAL129").is_some(){
                    eprintln!("PORTAL132_CAPTURE {}x{}",size[0],size[1]);
                }
            }
        }
    }

    fn allocate(area:RECT,size:[usize;2],selected:Option<u64>)->Result<Self,String>{
        unsafe {
            let desktop = GetDC(null_mut());
            if desktop.is_null() { return Err("Cannot acquire desktop".into()); }
            let target = CreateCompatibleDC(desktop);
            if target.is_null() {
                ReleaseDC(null_mut(),desktop);
                return Err("Cannot create capture surface".into());
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = size[0] as i32;
            info.bmiHeader.biHeight = -(size[1] as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut ptr = null_mut();
            let bitmap = CreateDIBSection(desktop,&info,DIB_RGB_COLORS,&mut ptr,null_mut(),0);
            if bitmap.is_null() {
                DeleteDC(target);
                ReleaseDC(null_mut(),desktop);
                return Err("Cannot allocate the screen buffer".into());
            }
            let old = SelectObject(target,bitmap);
            SetStretchBltMode(target,COLORONCOLOR);
            Ok(Self {desktop,target,bitmap,old,pixels:ptr.cast(),area,size,selected})
        }
    }

    pub fn read(&mut self) -> Result<Option<Vec<u8>>,String> {
        let a = self.area;
        // Revalidate before reading a single pixel after hotplug or layout change.
        if let Some(id)=self.selected {
            if !sources().iter().any(|s|s.id==id&&same_rect(s.area,a)){return Err(unavailable());}
        }
        let (w,h) = (a.right-a.left,a.bottom-a.top);
        let [width,height]=self.size;
        let scale = (width as f32/w as f32).min(height as f32/h as f32);
        let (tw,th) = ((w as f32*scale).round() as i32,(h as f32*scale).round() as i32);
        unsafe {
            if StretchBlt(self.target,(width as i32-tw)/2,(height as i32-th)/2,tw,th,
                self.desktop,a.left,a.top,w,h,SRCCOPY|CAPTUREBLT)==0 { return Err("Screen unavailable".into()); }
            GdiFlush();
            let mut frame = std::slice::from_raw_parts(self.pixels,width*height*4).to_vec();
            for px in frame.chunks_exact_mut(4) { px.swap(0,2); px[3]=255; }
            Ok(Some(frame))
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.target,self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.target);
            ReleaseDC(null_mut(),self.desktop);
        }
    }
}
