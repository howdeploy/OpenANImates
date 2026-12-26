use super::{Pump,Sender,SIZE,Area,Geometry};
use eframe::egui;
use std::ffi::c_void;

extern "C" {
    fn ani_display_open(index: usize) -> *mut c_void;
    fn ani_display_frame(handle:*mut c_void, dst:*mut u8) -> i32;
    fn ani_display_close(handle:*mut c_void);
    fn ani_display_bounds(handle:*mut c_void, rect:*mut f64);
    fn ani_cursor_to(x:f64,y:f64) -> i32;
    fn ani_cursor_get(point:*mut f64) -> i32;
    fn CGEventSourceKeyState(state_id: i32, key: u16) -> bool;
}

pub(super) fn place_cursor(point: egui::Pos2, _: &[egui::Rect]) -> bool {
    unsafe { ani_cursor_to(point.x as f64,point.y as f64)==0 }
}

pub(super) fn pointer() -> Option<egui::Pos2> {
    let mut p = [0.;2];
    (unsafe { ani_cursor_get(p.as_mut_ptr()) }!=0).then(|| egui::pos2(p[0] as f32,p[1] as f32))
}

pub(super) fn escape() -> bool { unsafe { CGEventSourceKeyState(1,0x35) } }

pub(super) struct Source(Pump);
impl Source {
    pub fn open(index:usize, tx: Sender, area: Area) -> Result<Self,String> { Ok(Self(Pump::new(index,tx,area))) }
    pub fn rate(&self,fps:u32) { self.0.rate(fps); }
}

pub(super) struct Device(*mut c_void);
impl Device {
    pub fn geometry(&self) -> Option<Geometry> {
        let mut r = [0.;4];
        unsafe { ani_display_bounds(self.0,r.as_mut_ptr()); }
        (r[2]>0. && r[3]>0.).then(|| Geometry { origin:Some(egui::pos2(r[0] as f32,r[1] as f32)),
            size:egui::vec2(r[2] as f32,r[3] as f32) })
    }

    pub fn open(index:usize) -> Result<Self,String> {
        let handle = unsafe { ani_display_open(index) };
        if handle.is_null() { return Err("ScreenCaptureKit requires macOS 12.3 or later".into()); }
        Ok(Self(handle))
    }

    pub fn read(&mut self) -> Result<Option<Vec<u8>>,String> {
        let mut bytes = vec![0u8;SIZE];
        match unsafe { ani_display_frame(self.0,bytes.as_mut_ptr()) } {
            1 => Ok(Some(bytes)),
            0 => Ok(None),
            _ => Err("Check Screen Recording access for OpenANImates".into()),
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) { unsafe { ani_display_close(self.0); } }
}
