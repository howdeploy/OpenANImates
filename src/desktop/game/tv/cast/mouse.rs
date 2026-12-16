//! Targeted client messages only. Never move the desktop cursor or activate a window.
use super::{fitted, Source, HEIGHT, WIDTH};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS},
        Gdi::{GetMonitorInfoW, ScreenToClient, MONITORINFO},
    },
    UI::{Input::KeyboardAndMouse::IsWindowEnabled, WindowsAndMessaging::*},
};

#[derive(Clone, Copy, PartialEq)]
struct Target {
    handle: isize,
    pid: u32,
}
impl Target {
    fn new(hwnd: HWND) -> Option<Self> {
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        (pid != 0 && pid != std::process::id()).then_some(Self {
            handle: hwnd as isize,
            pid,
        })
    }
    fn post(self, msg: u32, buttons: usize, xy: isize) -> bool {
        let h = self.handle as HWND;
        Self::new(h) == Some(self) && unsafe { PostMessageW(h, msg, buttons, xy) != 0 }
    }
}
fn pixel((x, y): (u32, u32), (w, h): (usize, usize)) -> Option<(i32, i32)> {
    if w == 0 || h == 0 {
        return None;
    }
    let (dw, dh) = fitted(w, h);
    let col = (x as usize).checked_sub((WIDTH - dw) / 2)?;
    let row = (y as usize).checked_sub((HEIGHT - dh) / 2)?;
    (col < dw && row < dh).then(|| ((col * w / dw) as i32, (row * h / dh) as i32))
}
fn resolve(source: Source, size: (usize, usize), pixel_xy: (u32, u32)) -> Option<(Target, isize)> {
    let (x, y) = pixel(pixel_xy, size)?;
    // Match WGC's physical frame and reject stale frames during a resize.
    unsafe {
        let (rect, window) = match source {
            Source::Display(m) => {
                let mut info: MONITORINFO = std::mem::zeroed();
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(m.as_raw_hmonitor(), &mut info) == 0 {
                    return None;
                }
                (info.rcMonitor, None)
            }
            Source::App(w, pid) => {
                let h = w.as_raw_hwnd();
                if Target::new(h)?.pid != pid || IsIconic(h) != 0 || IsWindowVisible(h) == 0 {
                    return None;
                }
                let mut r = RECT::default();
                if DwmGetWindowAttribute(
                    h,
                    DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                    (&mut r as *mut RECT).cast(),
                    std::mem::size_of::<RECT>() as u32,
                ) != 0
                {
                    return None;
                }
                if ((r.right - r.left) as usize, (r.bottom - r.top) as usize) != size {
                    if GetWindowRect(h, &mut r) == 0 {
                        return None;
                    }
                }
                (r, Some(h))
            }
        };
        if (
            (rect.right - rect.left) as usize,
            (rect.bottom - rect.top) as usize,
        ) != size
        {
            return None;
        }
        let screen = POINT {
            x: rect.left + x,
            y: rect.top + y,
        };
        let root = window.unwrap_or_else(|| GetAncestor(WindowFromPoint(screen), GA_ROOT));
        let owner = Target::new(root)?;
        let mut h = root;
        for _ in 0..10 {
            let mut p = screen;
            let mut area = RECT::default();
            if ScreenToClient(h, &mut p) == 0
                || GetClientRect(h, &mut area) == 0
                || p.x < 0
                || p.y < 0
                || p.x >= area.right
                || p.y >= area.bottom
                || p.x > 32767
                || p.y > 32767
            {
                return None;
            }
            let target = Target::new(h)?;
            if target.pid != owner.pid || IsWindowEnabled(h) == 0 {
                return None;
            }
            // Chromium dispatches mouse input through the top-level Aura host.
            let mut class = [0u16; 64];
            let n = GetClassNameW(h, class.as_mut_ptr(), 64);
            let chrome = class[..n as usize]
                .iter()
                .copied()
                .take(13)
                .eq("Chrome_Widget".encode_utf16());
            let child = ChildWindowFromPointEx(
                h,
                p,
                CWP_SKIPDISABLED | CWP_SKIPINVISIBLE | CWP_SKIPTRANSPARENT,
            );
            if chrome || child.is_null() || child == h {
                return Some((target, (p.x | (p.y << 16)) as isize));
            }
            h = child;
        }
    }
    None
}

pub(in crate::ui::game::tv) struct Mouse {
    source: Source,
    hover: Option<(Target, isize)>,
    down: Option<Target>,
}
impl Mouse {
    pub(super) fn new(source: Source) -> Self {
        Self {
            source,
            hover: None,
            down: None,
        }
    }
    pub(in crate::ui::game::tv) fn cancel(&mut self) {
        if let Some(t) = self.down.take() {
            t.post(WM_LBUTTONUP, 0, 0xffff_ffffu32 as isize);
        }
        if let Some((t, _)) = self.hover.take() {
            t.post(0x02a3, 0, 0);
        } // WM_MOUSELEAVE
    }
    pub(in crate::ui::game::tv) fn update(
        &mut self,
        size: (usize, usize),
        pixel: (u32, u32),
        press: bool,
        held: bool,
    ) {
        let Some((target, xy)) = resolve(self.source, size, pixel) else {
            self.cancel();
            return;
        };
        if self.hover.is_some_and(|(t, _)| t != target) {
            self.cancel();
        }
        if self.hover != Some((target, xy)) {
            if !target.post(WM_MOUSEMOVE, usize::from(self.down.is_some()), xy) {
                self.cancel();
                return;
            }
            self.hover = Some((target, xy));
        }
        if press && self.down.is_none() && target.post(WM_LBUTTONDOWN, 1, xy) {
            self.down = Some(target);
        }
        if !held && self.down.take().is_some() {
            target.post(WM_LBUTTONUP, 0, xy);
        }
    }
}
impl Drop for Mouse {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[test]
fn ignores_bars_and_inverts_capture_scaling() {
    assert_eq!(pixel((640, 360), (1920, 1080)), Some((960, 540)));
    assert_eq!(pixel((159, 360), (800, 600)), None);
    assert_eq!(pixel((160, 360), (800, 600)), Some((0, 300)));
    assert_eq!(pixel((1120, 360), (800, 600)), None);
    assert_eq!(pixel((640, 100), (2560, 720)), None);
}

#[test]
#[ignore = "Requires local Electron. Only the spawned offline page receives clicks."]
fn chromium_background_click() {
    use std::{process::Command, time::Duration};
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("click.cjs");
    std::fs::write(&script,r#"
const {app,BrowserWindow}=require('electron'),fs=require('fs'),path=require('path');
app.setPath('userData',__dirname);
setTimeout(()=>app.quit(),15000);
let win;
app.whenReady().then(async()=>{
win=new BrowserWindow({width:640,height:360,frame:false,show:false,skipTaskbar:true});
await win.loadURL('data:text/html,'+encodeURIComponent('<button style="position:fixed;inset:30%" onclick="document.title=event.clientX+\',\'+event.clientY">test</button>'));
win.showInactive();
win.on('page-title-updated',(_,title)=>{fs.writeFileSync(path.join(__dirname,'result'),title);app.quit()});
fs.writeFileSync(path.join(__dirname,'hwnd'),String(win.getNativeWindowHandle().readBigUInt64LE()));
});
"#).unwrap();
    let mut child = Command::new("target/room-dev/electron/electron.exe")
        .arg(script)
        .spawn()
        .unwrap();
    let read = |name: &str| {
        for _ in 0..100 {
            if let Ok(data) = std::fs::read_to_string(temp.path().join(name)) {
                if !data.is_empty() {
                    return data;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        String::new()
    };
    let hwnd = read("hwnd").parse::<isize>().unwrap() as HWND;
    let w = windows_capture::window::Window::from_raw_hwnd(hwnd);
    assert_eq!(w.process_id().unwrap(), child.id());
    let mut mouse = Mouse::new(Source::App(w, child.id()));
    let state = super::Shared::default();
    let output = state.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || super::run(w, rx, &output));
    for _ in 0..100 {
        if state.lock().unwrap().loaded {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let size = state.lock().unwrap().capture_size.unwrap();
    eprintln!("WGC size {size:?}");
    for (down, held) in [(false, false), (true, true), (false, true), (false, false)] {
        mouse.update(size, (640, 360), down, held);
        std::thread::sleep(Duration::from_millis(55));
    }
    eprintln!("TV hover {:?}", mouse.hover.map(|(_, xy)| xy));
    drop(tx);
    let _ = worker.join();
    let result = read("result");
    let _ = child.wait();
    let (x, y) = result.split_once(',').expect("no Chromium click");
    assert!(
        x.parse::<i32>().unwrap().abs_diff(320) <= 2
            && y.parse::<i32>().unwrap().abs_diff(180) <= 2
    );
}
