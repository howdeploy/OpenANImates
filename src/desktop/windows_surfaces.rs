//! Visible Win32 windows that can act as ledges for the desktop companion.
use super::ledge::Surface;
use eframe::egui::{pos2, Pos2, Rect, Vec2};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        Gdi::{
            ClientToScreen, MonitorFromPoint, MONITOR_DEFAULTTONEAREST, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONULL,
        },
    },
    UI::WindowsAndMessaging::{
        GetCursorPos, EnumWindows, GetClassNameW, GetWindowRect, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, IsZoomed, SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    },
};

pub(super) struct Overlay {
    hwnd: HWND,
    scale: f32,
    pub(super) origin: Pos2,
    pub(super) client_offset: Vec2,
}

impl Overlay {
    pub(super) fn from_frame(frame: &eframe::Frame, scale: f32) -> Option<Self> {
        let RawWindowHandle::Win32(handle) = frame.window_handle().ok()?.as_raw() else {
            return None;
        };
        Self::from_hwnd(handle.hwnd.get() as HWND, scale)
    }

    fn from_hwnd(hwnd: HWND, scale: f32) -> Option<Self> {
        let mut outer = RECT::default();
        let mut client = POINT::default();
        // The renderer draws in client coordinates. Win32 moves the outer window.
        if unsafe { GetWindowRect(hwnd, &mut outer) == 0 || ClientToScreen(hwnd, &mut client) == 0 }
        {
            return None;
        }
        let origin = point(outer.left, outer.top, scale);
        Some(Self {
            hwnd,
            scale,
            origin,
            client_offset: point(client.x, client.y, scale) - origin,
        })
    }

    pub(super) fn monitor(&self)->Option<Rect>{
        let monitor=unsafe{MonitorFromWindow(self.hwnd,MONITOR_DEFAULTTONEAREST)};
        let mut info=MONITORINFO{cbSize:std::mem::size_of::<MONITORINFO>() as u32,..Default::default()};
        if monitor.is_null() || unsafe{GetMonitorInfoW(monitor,&mut info)}==0{return None;}
        let r=info.rcMonitor;
        Some(Rect::from_min_max(point(r.left,r.top,self.scale),point(r.right,r.bottom,self.scale)))
    }

    pub(super) fn move_to(&self, target: Pos2) -> bool {
        if (target - self.origin).length_sq() <= 1. {
            return true;
        }
        unsafe {
            SetWindowPos(
                self.hwnd,
                std::ptr::null_mut(),
                (target.x * self.scale).round() as i32,
                (target.y * self.scale).round() as i32,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
            ) != 0
        }
    }
}

struct EnumContext {
    surfaces: Vec<Surface>,
    own_pid: u32,
    scale: f32,
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> i32 {
    // EnumWindows calls synchronously with the live context passed by enumerate.
    let ctx = unsafe { &mut *(data as *mut EnumContext) };
    if let Some(surface) = surface(hwnd, ctx.own_pid, ctx.scale, -(ctx.surfaces.len() as i64)) {
        ctx.surfaces.push(surface);
    }
    1
}

fn surface(hwnd: HWND, own_pid: u32, scale: f32, z: i64) -> Option<Surface> {
    if hwnd.is_null() || unsafe { IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 } {
        return None;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid == 0 || pid == own_pid {
        return None;
    }

    let mut class = [0u16; 128];
    let class_len = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) };
    let class_name = String::from_utf16_lossy(&class[..class_len as usize]);
    let is_dock = match class_name.as_str() {
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => true,
        "Progman" | "WorkerW" => return None,
        _ => false,
    };

    let mut cloaked = 0u32;
    let cloak_result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            std::ptr::from_mut(&mut cloaked).cast(),
            4,
        )
    };
    if cloak_result == 0 && cloaked != 0 {
        return None;
    }
    let mut bounds = RECT::default();
    let has_frame = !is_dock
        && unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                std::ptr::from_mut(&mut bounds).cast(),
                std::mem::size_of::<RECT>() as u32,
            ) == 0
        }
        && bounds.right > bounds.left
        && bounds.bottom > bounds.top;
    if !has_frame && unsafe { GetWindowRect(hwnd, &mut bounds) == 0 } {
        return None;
    }
    let rect = Rect::from_min_max(
        point(bounds.left, bounds.top, scale),
        point(bounds.right, bounds.bottom, scale),
    );
    if !rect.is_positive() {
        return None;
    }
    Some(Surface {
        id: format!("hwnd:{:x}", hwnd as usize),
        rect,
        z,
        is_self: false,
        is_dock,
        visible: true,
        fullscreen: !is_dock && is_fullscreen(hwnd, bounds),
    })
}

fn is_fullscreen(hwnd: HWND, bounds: RECT) -> bool {
    if unsafe { IsZoomed(hwnd) != 0 } {
        return false;
    }
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if monitor.is_null() || unsafe { GetMonitorInfoW(monitor, &mut info) == 0 } {
        return false;
    }
    let screen = info.rcMonitor;
    bounds.left.abs_diff(screen.left) <= 2
        && bounds.top.abs_diff(screen.top) <= 2
        && bounds.right.abs_diff(screen.right) <= 2
        && bounds.bottom.abs_diff(screen.bottom) <= 2
}

fn point(x: i32, y: i32, scale: f32) -> Pos2 {
    pos2(x as f32 / scale, y as f32 / scale)
}

pub(super) fn cursor_at(scale:f32)->Option<Pos2>{
    let mut p=POINT::default();
    (unsafe{GetCursorPos(&mut p)}!=0).then(||point(p.x,p.y,scale))
}

pub(super) fn monitor_at(at:Pos2,scale:f32)->Option<Rect>{
    let p=POINT{x:(at.x*scale).round() as i32,y:(at.y*scale).round() as i32};
    let monitor=unsafe{MonitorFromPoint(p,MONITOR_DEFAULTTONEAREST)};
    let mut info=MONITORINFO{cbSize:std::mem::size_of::<MONITORINFO>() as u32,..Default::default()};
    if monitor.is_null() || unsafe{GetMonitorInfoW(monitor,&mut info)}==0{return None;}
    let r=info.rcMonitor;
    Some(Rect::from_min_max(point(r.left,r.top,scale),point(r.right,r.bottom,scale)))
}

pub(super) fn enumerate(scale: f32) -> Vec<Surface> {
    let mut ctx = EnumContext {
        surfaces: Vec::new(),
        own_pid: std::process::id(),
        scale,
    };
    unsafe { EnumWindows(Some(collect), std::ptr::from_mut(&mut ctx) as LPARAM) };
    ctx.surfaces
}

pub(super) fn active_surface(scale: f32, id: &str) -> Option<Surface> {
    let hwnd = usize::from_str_radix(id.strip_prefix("hwnd:")?, 16).ok()? as HWND;
    surface(hwnd, std::process::id(), scale, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_OVERLAPPEDWINDOW,
    };

    #[test]
    fn moves_a_native_window_using_the_same_scale_as_the_client_probe() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPEDWINDOW,
                100,
                120,
                320,
                240,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(
            !window.is_null(),
            "could not create a hidden test window: {}",
            std::io::Error::last_os_error()
        );

        let before = Overlay::from_hwnd(window, 1.25);
        let target = pos2(128., 160.);
        let moved = before
            .as_ref()
            .is_some_and(|overlay| overlay.move_to(target));
        let after = Overlay::from_hwnd(window, 1.25);
        unsafe { DestroyWindow(window) };

        assert!(moved);
        let before = before.unwrap();
        let after = after.unwrap();
        assert_eq!(before.origin, pos2(80., 96.));
        assert_eq!(after.origin, target);
        assert!(before.client_offset.y > 0.);
        assert!((after.client_offset - before.client_offset).length() < 0.01);
    }
}

// Let DWM clip the avatar exactly like its supporting window, including
// partial overlaps. Only reposition the avatar, never activate another HWND.
#[derive(Default)]
pub(super) struct SeatOrder { following:bool }
impl SeatOrder {
    pub(super) fn update(&mut self,overlay:&Overlay,id:Option<&str>){
        let foreground=unsafe{windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow()};
        self.place(overlay,id,foreground);
    }
    fn place(&mut self,overlay:&Overlay,id:Option<&str>,foreground:HWND){
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindow,GetWindowLongW,GW_HWNDPREV,GWL_EXSTYLE,WS_EX_TOPMOST,
            HWND_TOPMOST,HWND_NOTOPMOST,HWND_TOP,SWP_NOMOVE,SWP_NOOWNERZORDER,IsWindow,
        };
        let hwnd=overlay.hwnd;
        let set=|after|unsafe{SetWindowPos(hwnd,after,0,0,0,0,
            SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER)!=0};
        let top=|w|unsafe{GetWindowLongW(w,GWL_EXSTYLE) as u32 & WS_EX_TOPMOST!=0};
        let support=id.and_then(|s|s.strip_prefix("hwnd:"))
            .and_then(|s|usize::from_str_radix(s,16).ok()).map(|n|n as HWND)
            .filter(|&w|w!=hwnd && unsafe{IsWindow(w)!=0});
        let Some(w)=support else{
            if self.following && set(HWND_TOPMOST){self.following=false;}
            return;
        };
        self.following=true;
        // Preserve the foreground workaround only at the band boundary.
        // A NOACTIVATE cover can be above the support without taking focus.
        let previous=unsafe{GetWindow(w,GW_HWNDPREV)};
        if previous==hwnd {return;}
        if foreground==w && !top(w) && (previous.is_null() || top(previous)) {
            if previous.is_null(){set(HWND_TOPMOST);}else{set(previous);}
            return;
        }
        let band=top(w);
        if top(hwnd)!=band && !set(if band{HWND_TOPMOST}else{HWND_NOTOPMOST}) {return;}
        let prev=unsafe{GetWindow(w,GW_HWNDPREV)};
        if prev==hwnd{return;}
        // Inserting after a topmost HWND would promote a normal window.
        let after=if prev.is_null() || top(prev)!=band {
            if band{HWND_TOPMOST}else{HWND_TOP}
        }else{prev};
        set(after);
    }
}

#[cfg(test)]
#[test]
fn seated_order_tracks_cover_and_restores_topmost(){
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    // Use only hidden test windows and never activate them.
    let class:Vec<u16>="STATIC\0".encode_utf16().collect();
    unsafe{
        let make=||CreateWindowExW(WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW,class.as_ptr(),std::ptr::null(),WS_POPUP,
            0,0,320,240,std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null());
        let support=make();let cover=make();let pet=make();
        assert!(!support.is_null() && !cover.is_null() && !pet.is_null());
        let flags=SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE;
        SetWindowPos(pet,HWND_TOPMOST,0,0,0,0,flags);
        let mut seat=SeatOrder::default();
        let overlay=Overlay::from_hwnd(pet,1.).unwrap();
        let id=format!("hwnd:{:x}",support as usize);
        SetWindowPos(support,cover,0,0,0,0,flags);
        seat.update(&overlay,Some(&id));
        // Windows may insert unrelated hidden helper HWNDs between the
        // cover and our pair. Assert the order of the three test windows.
        let higher=|a:HWND,b:HWND|{
            let mut cursor=b;
            for _ in 0..4096 {
                cursor=GetWindow(cursor,GW_HWNDPREV);
                if cursor.is_null(){return false;}
                if cursor==a{return true;}
            }
            false
        };
        let behind=GetWindow(support,GW_HWNDPREV)==pet && higher(cover,pet);
        SetWindowPos(cover,support,0,0,0,0,flags);
        seat.update(&overlay,Some(&id));
        let above=GetWindow(support,GW_HWNDPREV)==pet && higher(support,cover);
        // Inject foreground identity so the test never has to steal focus.
        SetWindowPos(cover,HWND_TOPMOST,0,0,0,0,flags);
        SetWindowPos(pet,HWND_TOPMOST,0,0,0,0,flags);
        seat.place(&overlay,Some(&id),support);
        let covered=higher(cover,pet) && higher(pet,support);
        DestroyWindow(support);
        seat.update(&overlay,Some(&id));
        let released=GetWindowLongW(pet,GWL_EXSTYLE) as u32 & WS_EX_TOPMOST!=0;
        DestroyWindow(pet);DestroyWindow(cover);
        assert!(behind && above && covered && released,"covered={covered} behind={behind} above={above} released={released}");
    }
}
