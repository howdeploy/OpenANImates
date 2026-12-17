//! Chromium skips complex regions when computing occlusion (ui/gfx/win/hwnd_util.cc).
//! Keep the selected browser painting without touching its profile or activating it.
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};

pub(super) struct Cover {
    game: isize,
    size: Option<(i32, i32)>,
    active: Option<(isize, u32, isize)>,
}
impl Cover {
    pub(super) fn new(frame: &eframe::Frame) -> Option<Self> {
        let RawWindowHandle::Win32(w) = frame.window_handle().ok()?.as_raw() else {
            return None;
        };
        Some(Self {
            game: w.hwnd.get(),
            size: None,
            active: None,
        })
    }
    // Only on entry to the game or on source change. A normal opaque window
    // left between game and Chrome still occludes the browser for Chromium.
    pub(super) fn resume(&mut self, w: super::Window, pid: u32) {
        let game = self.game as HWND;
        let browser = w.as_raw_hwnd();
        // The game can stop drawing while minimized and miss focus loss.
        // Include the window immediately below it in the resume check.
        let key = (browser as isize, pid, unsafe { GetWindow(game, GW_HWNDNEXT) } as isize);
        unsafe {
            if GetForegroundWindow() != game || IsIconic(game) != 0 || IsIconic(browser) != 0 {
                self.active = None;
                return;
            }
            if self.active == Some(key) {
                return;
            }
            self.active = Some(key);
            if !self.owns() {
                self.size = None;
                self.update();
            }
            if self.owns()
                && w.process_id().ok() == Some(pid)
                && w.process_name().is_ok_and(|s| super::mouse::is_browser(&s))
                && GetForegroundWindow() == game
            {
                place_behind(game, browser);
            }
        }
    }
    fn owns(&self) -> bool {
        let Some((w, h)) = self.size else {
            return false;
        };
        unsafe {
            let mut r = RECT::default();
            GetWindowRgnBox(self.game as HWND, &mut r) == COMPLEXREGION
                && (r.left, r.top, r.right, r.bottom) == (0, 0, w, h)
        }
    }
    pub(super) fn update(&mut self) {
        unsafe {
            let hwnd = self.game as HWND;
            let mut r = RECT::default();
            if IsIconic(hwnd) != 0 || GetWindowRect(hwnd, &mut r) == 0 {
                return;
            }
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if w < 2 || h < 2 || self.size == Some((w, h)) {
                return;
            }
            // Never replace a custom shape belonging to another UI mode.
            if GetWindowRgnBox(hwnd, &mut r) != 0 && !self.owns() {
                return;
            }
            let points = [
                POINT { x: 1, y: 0 },
                POINT { x: w, y: 0 },
                POINT { x: w, y: h },
                POINT { x: 0, y: h },
                POINT { x: 0, y: 1 },
                POINT { x: 1, y: 1 },
            ];
            let region = CreatePolygonRgn(points.as_ptr(), 6, ALTERNATE);
            if region.is_null() {
                return;
            }
            if SetWindowRgn(hwnd, region, 1) == 0 {
                DeleteObject(region);
            } else {
                self.size = Some((w, h));
            }
        }
    }
}
impl Drop for Cover {
    fn drop(&mut self) {
        if self.owns() {
            unsafe {
                SetWindowRgn(self.game as HWND, std::ptr::null_mut(), 1);
            }
        }
    }
}

#[test]
fn restores_plain_game_region_after_cast() {
    use std::ptr::{null, null_mut};
    unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE,
            windows_sys::core::w!("STATIC"),
            null(),
            WS_POPUP,
            0,
            0,
            320,
            180,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        assert!(!hwnd.is_null());
        let mut cover = Cover {
            game: hwnd as isize,
            size: None,
            active: None,
        };
        cover.update();
        assert!(cover.owns());
        SetWindowPos(
            hwnd,
            null_mut(),
            0,
            0,
            640,
            360,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
        cover.update();
        assert_eq!(cover.size, Some((640, 360)));
        assert!(cover.owns());
        drop(cover);
        assert_eq!(GetWindowRgnBox(hwnd, &mut RECT::default()), 0);
        DestroyWindow(hwnd);
    }
}

// Do not raise a browser on another monitor, change its geometry/topmost
// status, activate it, or move owned dialogs with it.
unsafe fn place_behind(game: HWND, browser: HWND) -> bool {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
    };
    unsafe {
        if game == browser
            || GetWindow(game, GW_HWNDNEXT) == browser
            || !GetWindow(browser, GW_OWNER).is_null()
            || GetLastActivePopup(browser) != browser
        {
            return false;
        }
        let mut rects = [RECT::default(); 2];
        for (hwnd, r) in [game, browser].into_iter().zip(&mut rects) {
            let mut hidden = 0u32;
            if IsWindowVisible(hwnd) == 0
                || IsIconic(hwnd) != 0
                || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
                || DwmGetWindowAttribute(
                    hwnd,
                    DWMWA_CLOAKED as _,
                    (&mut hidden as *mut u32).cast(),
                    4,
                ) != 0
                || hidden != 0
                || DwmGetWindowAttribute(
                    hwnd,
                    DWMWA_EXTENDED_FRAME_BOUNDS as _,
                    (r as *mut RECT).cast(),
                    size_of::<RECT>() as _,
                ) != 0
            {
                return false;
            }
        }
        let [a, b] = rects;
        if b.left < a.left || b.top < a.top || b.right > a.right || b.bottom > a.bottom {
            return false;
        }
        SetWindowPos(
            browser,
            game,
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
        ) != 0
    }
}

#[test]
#[ignore = "Creates three small temporary non-activating Windows popups"]
fn browser_behind_game_after_third_window() {
    use std::ptr::{null, null_mut};
    unsafe {
        let popup = |size| {
            CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                windows_sys::core::w!("STATIC"),
                null(),
                WS_POPUP | WS_VISIBLE,
                30,
                30,
                size,
                size,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            )
        };
        let browser = popup(96);
        let other = popup(100);
        let game = popup(110);
        let focus = GetForegroundWindow();
        let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
        SetWindowPos(other, game, 0, 0, 0, 0, flags);
        SetWindowPos(browser, other, 0, 0, 0, 0, flags);
        assert_eq!(GetWindow(game, GW_HWNDNEXT), other);
        assert!(place_behind(game, browser));
        assert_eq!(GetWindow(game, GW_HWNDNEXT), browser);
        assert_eq!(GetWindow(browser, GW_HWNDNEXT), other);
        assert_eq!(GetForegroundWindow(), focus);
        assert!(!place_behind(game, browser));
        SetWindowPos(browser, other, 210, 210, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE);
        assert!(!place_behind(game, browser));
        for w in [game, other, browser] {
            DestroyWindow(w);
        }
    }
}
