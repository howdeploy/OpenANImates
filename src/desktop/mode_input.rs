//! Reconcile an egui input snapshot after an explicitly requested root HWND
//! transition, before Context::run computes panel layout and paint clipping.
//! Window and camera then use the same physical client in both GL and DX12.
use eframe::egui::{self, Event, RawInput, Rect, ViewportId};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    UI::WindowsAndMessaging::{GetClientRect, GetWindowRect, IsIconic, IsWindow},
};

#[derive(Clone, Copy)]
struct Surface {
    origin: [i32; 2],
    size: [i32; 2],
    outer: [i32; 4],
    monitor: Option<[i32; 2]>,
    native_ppp: f32,
}

fn positive(v: f32) -> bool { v.is_finite() && v > 0. }

/// GetDpiForWindow is optional on older systems supported by the GL sibling.
fn native_scale(hwnd: HWND) -> Option<f32> {
    use std::{ffi::c_void, sync::OnceLock};
    type GetDpi = unsafe extern "system" fn(HWND) -> u32;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lpModuleName: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    }
    static API: OnceLock<Option<GetDpi>> = OnceLock::new();
    let get = (*API.get_or_init(|| unsafe {
        // user32 is already loaded by the UI. Do not load plugins or libraries.
        let module = GetModuleHandleW([117,115,101,114,51,50,46,100,108,108,0].as_ptr());
        if module.is_null() { return None; }
        let proc = GetProcAddress(module, b"GetDpiForWindow\0".as_ptr());
        (!proc.is_null()).then(|| std::mem::transmute::<*mut c_void, GetDpi>(proc))
    }))?;
    let dpi = unsafe { get(hwnd) };
    (dpi > 0).then_some(dpi as f32 / 96.)
}

pub(super) fn client_origin(hwnd: HWND) -> Option<[i32; 2]> {
    let mut p = POINT::default();
    if hwnd.is_null() || unsafe { ClientToScreen(hwnd, &mut p) == 0 } { return None; }
    Some([p.x, p.y])
}

fn measure(hwnd: HWND, fallback_scale: f32) -> Option<Surface> {
    if hwnd.is_null() || unsafe { IsWindow(hwnd) == 0 || IsIconic(hwnd) != 0 } { return None; }
    let origin = client_origin(hwnd)?;
    let (mut client, mut outer) = (RECT::default(), RECT::default());
    if unsafe { GetClientRect(hwnd, &mut client) == 0 || GetWindowRect(hwnd, &mut outer) == 0 } { return None; }
    let size = [client.right.checked_sub(client.left)?, client.bottom.checked_sub(client.top)?];
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let monitor = if !monitor.is_null() && unsafe { GetMonitorInfoW(monitor, &mut info) != 0 } {
        Some([info.rcMonitor.right.checked_sub(info.rcMonitor.left)?, info.rcMonitor.bottom.checked_sub(info.rcMonitor.top)?])
    } else { None };
    Some(Surface { origin, size, outer: [outer.left,outer.top,outer.right,outer.bottom], monitor,
        native_ppp: native_scale(hwnd).unwrap_or(fallback_scale) })
}

fn rebase(raw: &mut RawInput, before: [i32;2], ppp_before: f32, zoom: f32, after: Surface) -> bool {
    if raw.viewport_id != ViewportId::ROOT || !positive(ppp_before) || !positive(after.native_ppp) || !positive(zoom)
        || after.size[0] <= 0 || after.size[1] <= 0 || after.outer[2] <= after.outer[0] || after.outer[3] <= after.outer[1] { return false; }
    let now = after.native_ppp * zoom;
    if !positive(now) { return false; }
    let Some(viewport) = raw.viewports.get_mut(&ViewportId::ROOT) else { return false; };
    let points = |x: i32,y: i32| egui::pos2(x as f32 / now,y as f32 / now);
    let extent = egui::vec2(after.size[0] as f32 / now, after.size[1] as f32 / now);
    raw.screen_rect = Some(Rect::from_min_size(egui::Pos2::ZERO,extent));
    viewport.native_pixels_per_point = Some(after.native_ppp);
    viewport.inner_rect = Some(Rect::from_min_size(points(after.origin[0],after.origin[1]),extent));
    viewport.outer_rect = Some(Rect::from_min_max(points(after.outer[0],after.outer[1]),points(after.outer[2],after.outer[3])));
    if let Some([w,h]) = after.monitor.filter(|m| m[0] > 0 && m[1] > 0) {
        viewport.monitor_size = Some(egui::vec2(w as f32 / now,h as f32 / now));
    }
    // Preserve absolute screen pixels for every already queued mouse/touch
    // sample, in order, even a release outside the newly shrunken root.
    if before != after.origin || ppp_before != now {
        for event in &mut raw.events {
            match event {
                Event::PointerMoved(p) | Event::PointerButton { pos: p,.. } | Event::Touch { pos: p,.. } => {
                    let cvt = |v: f32, axis: usize| ((v as f64 * ppp_before as f64 +
                        before[axis] as f64 - after.origin[axis] as f64) / now as f64) as f32;
                    *p = egui::pos2(cvt(p.x,0),cvt(p.y,1));
                }
                // Pixel scroll from winit was divided by the old ppp. Line,
                // page and raw mouse-motion units are not physical screen positions.
                Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, .. } => *delta *= ppp_before / now,
                _ => {}
            }
        }
    }
    true
}

pub(super) fn reconcile(raw: &mut RawInput, hwnd: HWND, old_client_origin: [i32;2], ppp_before: f32, zoom_factor: f32) -> bool {
    if raw.viewport_id != ViewportId::ROOT || !positive(zoom_factor) || !positive(ppp_before) { return false; }
    let Some(s) = measure(hwnd, ppp_before / zoom_factor) else {return false;};
    if !rebase(raw, old_client_origin, ppp_before, zoom_factor, s) {return false;}
    let scale = s.native_ppp * zoom_factor;
    if s.origin != old_client_origin || scale != ppp_before {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, WindowFromPoint};
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) } != 0 {
            let at = (unsafe { WindowFromPoint(p) } == hwnd).then_some([p.x,p.y]);
            refresh_pointer(raw, s, scale, at);
        }
    }
    true
}

// A delayed resize can occur between mouse events. Refresh hover before
// scroll handling, without resurrecting a departed pointer or changing clicks.
fn refresh_pointer(raw: &mut RawInput, s: Surface, scale: f32, cursor: Option<[i32;2]>) {
    if raw.events.iter().any(|e| matches!(e, Event::PointerMoved(_) | Event::PointerGone |
        Event::PointerButton{..} | Event::Touch{..})) {return;}
    let event = cursor.and_then(|[x,y]| {
        let local = [x-s.origin[0], y-s.origin[1]];
        ((0..s.size[0]).contains(&local[0]) && (0..s.size[1]).contains(&local[1]))
            .then(|| Event::PointerMoved(egui::pos2(local[0] as f32/scale,local[1] as f32/scale)))
    }).unwrap_or(Event::PointerGone);
    raw.events.insert(0,event);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dest() -> Surface {
        Surface { origin:[-1000,100],size:[1200,900],outer:[-1004,75,204,1004],monitor:Some([1920,1080]),native_ppp:1.5 }
    }
    #[test]
    fn stationary_pointer_follows_resize_and_respects_leave() {
        let mut raw = RawInput::default();
        refresh_pointer(&mut raw, dest(), 1.5, Some([-850,250]));
        assert_eq!(raw.events, vec![Event::PointerMoved(egui::pos2(100.,100.))]);
        raw.events.clear();
        refresh_pointer(&mut raw, dest(), 1.5, Some([-1001,250]));
        refresh_pointer(&mut raw, dest(), 1.5, Some([-850,250]));
        assert_eq!(raw.events, vec![Event::PointerGone]);
    }
    #[test] fn root_resize_rebases_all_queued_positions_once_without_changing_clicks() {
        let p=egui::pos2(16.,32.);
        let mods=egui::Modifiers { shift:true,..Default::default() };
        let mut r=RawInput::default();
        r.events=vec![Event::PointerMoved(p),Event::PointerButton {pos:p,button:egui::PointerButton::Secondary,pressed:true,modifiers:mods},
            Event::PointerButton {pos:p,button:egui::PointerButton::Secondary,pressed:false,modifiers:mods},
            Event::Touch {device_id:egui::TouchDeviceId(1),id:egui::TouchId(3),phase:egui::TouchPhase::Move,pos:p,force:Some(0.7)},
            Event::PointerGone,Event::Text("keep".into()),Event::MouseMoved(egui::vec2(4.,8.)),
            Event::MouseWheel {unit:egui::MouseWheelUnit::Point,delta:egui::vec2(6.,12.),modifiers:mods},
            Event::MouseWheel {unit:egui::MouseWheelUnit::Line,delta:egui::vec2(0.,2.),modifiers:mods}];
        let keep=r.events.clone();
        let other=ViewportId::from_hash_of("settings");
        r.viewports.insert(other,Default::default());
        let child_before=r.viewports[&other].clone();
        assert!(rebase(&mut r,[-1380,0],1.25,1.25,dest()));
        let target=egui::pos2(-360./1.875,-60./1.875);
        let mut want=keep;
        want[0]=Event::PointerMoved(target);
        if let Event::PointerButton{pos,..}=&mut want[1]{*pos=target}
        if let Event::PointerButton{pos,..}=&mut want[2]{*pos=target}
        if let Event::Touch{pos,..}=&mut want[3]{*pos=target}
        if let Event::MouseWheel{delta,..}=&mut want[7]{*delta=egui::vec2(4.,8.)}
        assert_eq!(r.events,want);
        assert_eq!(r.screen_rect.unwrap().size(),egui::vec2(640.,480.));
        assert_eq!(r.viewport().native_pixels_per_point,Some(1.5));
        assert_eq!(r.viewport().inner_rect.unwrap().min,egui::pos2(-1000./1.875,100./1.875));
        assert_eq!(r.viewport().outer_rect.unwrap().min,egui::pos2(-1004./1.875,75./1.875));
        assert_eq!(r.viewport().monitor_size,Some(egui::vec2(1024.,576.)));
        assert_eq!(r.viewports[&other],child_before);
    }
    #[test] fn hidden_native_size_and_client_origin_match_paint_snapshot() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW,DestroyWindow,SetWindowPos,
            IsWindowVisible,WS_POPUP,SWP_NOACTIVATE,SWP_NOZORDER};
        let hwnd=unsafe { CreateWindowExW(0,[83u16,84,65,84,73,67,0].as_ptr(),std::ptr::null(),WS_POPUP,
            130,220,900,940,std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null()) };
        assert!(!hwnd.is_null());
        struct Guard(HWND); impl Drop for Guard { fn drop(&mut self){unsafe {DestroyWindow(self.0);}}}
        let _owned=Guard(hwnd);
        assert_eq!(unsafe { IsWindowVisible(hwnd) },0);
        let mut r=RawInput::default();
        for [x,y,w,h] in [[0,0,1200,880],[80,40,940,1020],[130,220,900,940]] {
            let from=client_origin(hwnd).unwrap(); let old=measure(hwnd,1.).unwrap().native_ppp;
            let source=egui::pos2(57.,89.); r.events=vec![Event::PointerMoved(source)];
            assert_ne!(unsafe { SetWindowPos(hwnd,std::ptr::null_mut(),x,y,w,h,SWP_NOACTIVATE|SWP_NOZORDER) },0);
            assert!(reconcile(&mut r,hwnd,from,old,1.));
            let new=r.viewport().native_pixels_per_point.unwrap();
            let target=r.screen_rect.unwrap().size()*new;
            assert!((target-egui::vec2(w as f32,h as f32)).length()<0.02);
            let Event::PointerMoved(dest)=r.events[0] else { panic!("pointer event lost") };
            let at=[dest.x * new + x as f32,dest.y * new + y as f32];
            assert!((at[0]-source.x*old-from[0] as f32).abs()<0.02);
            assert!((at[1]-source.y*old-from[1] as f32).abs()<0.02);
            assert_eq!(unsafe { IsWindowVisible(hwnd) },0);
        }
    }
    #[test] fn child_invalid_and_minimized_samples_leave_the_input_untouched() {
        let mut r=RawInput::default();
        r.events.push(Event::PointerGone);
        r.viewport_id=ViewportId::from_hash_of("settings");
        for (root,scale,sz) in [(false,1.,[8,8]),(true,0.,[8,8]),(true,1.,[0,0])] {
            if root { r.viewport_id=ViewportId::ROOT; }
            let before=r.clone(); let mut s=dest();s.size=sz;
            assert!(!rebase(&mut r,[0,0],scale,1.,s));assert_eq!(r,before);
        }
        let before=r.clone();
        assert!(!reconcile(&mut r,std::ptr::null_mut(),[0,0],1.,1.)); assert_eq!(r,before);
    }
}
