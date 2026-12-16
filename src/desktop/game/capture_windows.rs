use super::{HEIGHT,WIDTH,SIZE,Pump,Sender,Area,Geometry};
use eframe::egui;
use raw_window_handle::{HasWindowHandle,RawWindowHandle};
use std::ptr::{null,null_mut};
use windows_sys::Win32::{
    Foundation::{HWND,RECT,LPARAM},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::{GetWindowDisplayAffinity,SetWindowDisplayAffinity,WDA_EXCLUDEFROMCAPTURE},
};

pub(in crate::ui::game) struct Exclusion { handle: isize, old: u32 }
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

pub(super) struct Device {
    desktop: HDC,
    target: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    pixels: *mut u8,
    area: RECT,
}

impl Device {
    pub fn geometry(&self) -> Option<Geometry> {
        let a = self.area;
        Some(Geometry { origin:Some(egui::pos2(a.left as f32,a.top as f32)),
            size:egui::vec2((a.right-a.left) as f32,(a.bottom-a.top) as f32) })
    }

    pub fn open(index: usize) -> Result<Self,String> {
        unsafe {
            let mut list: Vec<RECT> = Vec::new();
            EnumDisplayMonitors(null_mut(),null(),Some(collect),&mut list as *mut Vec<RECT> as LPARAM);
            list.sort_by_key(|r| (r.left,r.top));
            let area = *list.get(index).or_else(|| list.first()).ok_or("Missing Windows display")?;
            let desktop = GetDC(null_mut());
            if desktop.is_null() { return Err("Cannot acquire desktop".into()); }
            let target = CreateCompatibleDC(desktop);
            if target.is_null() {
                ReleaseDC(null_mut(),desktop);
                return Err("Cannot create capture surface".into());
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = WIDTH as i32;
            info.bmiHeader.biHeight = -(HEIGHT as i32);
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
            Ok(Self {desktop,target,bitmap,old,pixels:ptr.cast(),area})
        }
    }

    pub fn read(&mut self) -> Result<Option<Vec<u8>>,String> {
        let a = self.area;
        let (w,h) = (a.right-a.left,a.bottom-a.top);
        let scale = (WIDTH as f32/w as f32).min(HEIGHT as f32/h as f32);
        let (tw,th) = ((w as f32*scale).round() as i32,(h as f32*scale).round() as i32);
        unsafe {
            if StretchBlt(self.target,(WIDTH as i32-tw)/2,(HEIGHT as i32-th)/2,tw,th,
                self.desktop,a.left,a.top,w,h,SRCCOPY|CAPTUREBLT)==0 { return Err("Screen unavailable".into()); }
            GdiFlush();
            let mut frame = std::slice::from_raw_parts(self.pixels,SIZE).to_vec();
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
