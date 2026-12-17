//! Hit-test the same desktop layer that WGC sees, skipping only our excluded window.
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
    UI::{Input::KeyboardAndMouse::IsWindowEnabled, WindowsAndMessaging::*},
};
struct Hit {
    game: HWND,
    point: POINT,
    below: bool,
    window: HWND,
}
unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> i32 {
    unsafe {
        let hit = &mut *(data as *mut Hit);
        if hwnd == hit.game {
            hit.below = true;
            return 1;
        }
        if !hit.below || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return 1;
        }
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r) == 0 {
            return 1;
        }
        let inside = |r: RECT| {
            hit.point.x >= r.left
                && hit.point.x < r.right
                && hit.point.y >= r.top
                && hit.point.y < r.bottom
        };
        if !inside(r) {
            return 1;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as _,
            (&mut cloaked as *mut u32).cast(),
            4,
        );
        if cloaked != 0 {
            return 1;
        }
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as _,
            (&mut r as *mut RECT).cast(),
            size_of::<RECT>() as _,
        ) == 0
            && !inside(r)
        {
            return 1;
        }
        // Never click through blocked windows or route input to another hidden application.
        let mut affinity = 0;
        if IsWindowEnabled(hwnd) != 0
            && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT == 0
            && (GetWindowDisplayAffinity(hwnd, &mut affinity) == 0 || affinity == WDA_NONE)
        {
            hit.window = hwnd;
        }
        0
    }
}
pub(super) fn root(point: POINT) -> HWND {
    unsafe {
        let game = GetAncestor(WindowFromPoint(point), GA_ROOT);
        let mut pid = 0;
        GetWindowThreadProcessId(game, &mut pid);
        if pid != std::process::id() {
            return game;
        }
        let mut affinity = 0;
        if GetWindowDisplayAffinity(game, &mut affinity) == 0 || affinity != WDA_EXCLUDEFROMCAPTURE
        {
            return std::ptr::null_mut();
        }
        let mut hit = Hit {
            game,
            point,
            below: false,
            window: std::ptr::null_mut(),
        };
        EnumWindows(Some(visit), (&mut hit as *mut Hit) as LPARAM);
        hit.window
    }
}
