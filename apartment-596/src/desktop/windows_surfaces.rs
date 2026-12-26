//! Win32 window positioning and visible surfaces for the desktop companion.
use super::ledge::Surface;
use eframe::egui::{pos2, Pos2, Rect, Vec2};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        Gdi::{
            ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR,
            MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
        },
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetGUIThreadInfo, GetTitleBarInfo, GetWindowRect,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, SetWindowPos,
        GUITHREADINFO, GUI_INMOVESIZE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, TITLEBARINFO,
    },
};

/// Keep a native room window recoverable without constraining Windows' drag or snap.
#[derive(Default)]
pub(super) struct CaptionGuard {
    checked: Option<([i32; 4], std::time::Instant)>,
}

impl CaptionGuard {
    pub(super) fn keep_reachable(&mut self, frame: &eframe::Frame) {
        let Ok(handle) = frame.window_handle() else { return };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else { return };
        let hwnd = handle.hwnd.get() as HWND;
        let mut outer = RECT::default();
        unsafe {
            if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0
                || GetWindowRect(hwnd, &mut outer) == 0
            {
                self.checked = None;
                return;
            }
        }
        let bounds = [outer.left, outer.top, outer.right, outer.bottom];
        if self.checked.is_some_and(|(last, at)| {
            last == bounds && at.elapsed() < std::time::Duration::from_secs(1)
        }) {
            return;
        }

        let mut thread = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        let tid = unsafe { GetWindowThreadProcessId(hwnd, std::ptr::null_mut()) };
        if tid == 0 || unsafe { GetGUIThreadInfo(tid, &mut thread) == 0 }
            || thread.flags & GUI_INMOVESIZE != 0
        {
            return;
        }

        let mut title = TITLEBARINFO {
            cbSize: std::mem::size_of::<TITLEBARINFO>() as u32,
            ..Default::default()
        };
        let caption = if unsafe { GetTitleBarInfo(hwnd, &mut title) != 0 }
            && title.rcTitleBar.left < title.rcTitleBar.right
            && title.rcTitleBar.top < title.rcTitleBar.bottom
        {
            title.rcTitleBar
        } else {
            // The native caption lies above the client area, even off screen.
            let mut client = POINT::default();
            if unsafe { ClientToScreen(hwnd, &mut client) == 0 } || client.y <= outer.top {
                return;
            }
            RECT { bottom: client.y, ..outer }
        };

        let mut work_areas = Vec::<RECT>::new();
        if unsafe {
            EnumDisplayMonitors(
                std::ptr::null_mut(),
                std::ptr::null(),
                Some(collect_work_area),
                std::ptr::from_mut(&mut work_areas) as LPARAM,
            )
        } == 0 || work_areas.is_empty() {
            return;
        }
        let nearest = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        let Some(work) = work_area(nearest) else { return };
        let Some((dx, dy)) = caption_recovery(caption, &work_areas, work) else {
            self.checked = Some((bounds, std::time::Instant::now()));
            return;
        };
        unsafe {
            SetWindowPos(
                hwnd, std::ptr::null_mut(), outer.left.saturating_add(dx),
                outer.top.saturating_add(dy), 0, 0, SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
        // A display can disappear between enumeration and the move. Try again on a new
        // position or after the inexpensive stable-position interval.
        self.checked = Some((bounds, std::time::Instant::now()));
    }
}

fn work_area(monitor: HMONITOR) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    (unsafe { GetMonitorInfoW(monitor, &mut info) } != 0
        && info.rcWork.left < info.rcWork.right
        && info.rcWork.top < info.rcWork.bottom).then_some(info.rcWork)
}

unsafe extern "system" fn collect_work_area(
    monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM,
) -> i32 {
    // EnumDisplayMonitors calls synchronously with the live vector passed above.
    if let Some(work) = work_area(monitor) {
        unsafe { &mut *(data as *mut Vec<RECT>) }.push(work);
    }
    1
}

fn caption_recovery(caption: RECT, work_areas: &[RECT], nearest: RECT) -> Option<(i32, i32)> {
    let width = caption.right - caption.left;
    let height = caption.bottom - caption.top;
    if width <= 0 || height <= 0 {
        return None;
    }
    // Leave the window wherever the user put it if there is still a draggable strip.
    // Size the strip relative to the real caption height (and thus the window's DPI).
    let grab_w = width.min(height * 3);
    let grab_h = (height / 2).max(1);
    if work_areas.iter().any(|work| {
        work.right.min(caption.right) - work.left.max(caption.left) >= grab_w
            && work.bottom.min(caption.bottom) - work.top.max(caption.top) >= grab_h
    }) {
        return None;
    }
    let keep_w = grab_w.min(nearest.right - nearest.left);
    let keep_h = height.min(nearest.bottom - nearest.top);
    let x = caption.left.clamp(nearest.left - width + keep_w, nearest.right - keep_w);
    let y = caption.top.clamp(nearest.top, nearest.bottom - keep_h);
    Some((x - caption.left, y - caption.top))
}

#[cfg(test)]
mod caption_tests {
    use super::caption_recovery;
    use windows_sys::Win32::Foundation::RECT;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    #[test]
    fn recovers_a_caption_above_the_desktop_or_behind_the_taskbar() {
        let work = rect(0, 40, 1920, 1080);
        assert_eq!(caption_recovery(rect(200, -46, 1200, -14), &[work], work), Some((0, 86)));
        assert_eq!(caption_recovery(rect(200, 4, 1200, 36), &[work], work), Some((0, 36)));
    }

    #[test]
    fn respects_a_grabbable_caption_or_an_upper_monitor() {
        let work = rect(0, 0, 1920, 1040);
        let above = rect(-192, -1080, 1728, 0);
        assert_eq!(caption_recovery(rect(250, -8, 1250, 24), &[work], work), None);
        assert_eq!(caption_recovery(rect(250, -75, 1250, -43), &[work, above], work), None);
    }

    #[test]
    fn recovers_at_the_side_and_bottom_without_recentring() {
        let work = rect(-1920, 0, 0, 1040);
        assert_eq!(caption_recovery(rect(-60, 20, 940, 52), &[work], work), Some((-36, 0)));
        assert_eq!(caption_recovery(rect(-1400, 1039, -350, 1071), &[work], work), Some((0, -31)));
    }
}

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
