//! Targeted client messages only. Never move the desktop cursor or activate a window.
use super::{fitted, Source, HEIGHT, WIDTH};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS},
        Gdi::{ClientToScreen, GetMonitorInfoW, ScreenToClient, MONITORINFO},
    },
    UI::{
        Input::KeyboardAndMouse::{IsWindowEnabled, VK_DOWN, VK_UP},
        WindowsAndMessaging::*,
    },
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
pub(super) fn is_browser(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "chrome.exe" | "msedge.exe" | "brave.exe" | "vivaldi.exe" | "opera.exe"
    )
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
fn resolve(
    source: Source,
    size: (usize, usize),
    pixel_xy: (u32, u32),
    crop: Option<super::Crop>,
) -> Option<(Target, isize, bool)> {
    let (x, y) = if let Some((left, top, w, h)) = crop {
        let (x, y) = pixel(pixel_xy, (w, h))?;
        (x + left as i32, y + top as i32)
    } else {
        pixel(pixel_xy, size)?
    };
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
        let root = window.unwrap_or_else(|| super::display::root(screen));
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
                return Some((target, (p.x | (p.y << 16)) as isize, chrome));
            }
            h = child;
        }
    }
    None
}

#[derive(Default, Clone, Copy)]
pub(in crate::ui::game::tv) struct Input {
    pub fullscreen: bool,
    pub pressed: usize,
    pub held: usize,
    pub wheel: i16,
}

pub(in crate::ui::game::tv) struct Mouse {
    pub(super) page: Option<super::browser::Page>,
    crop: Option<super::Crop>,
    web: Option<(isize, usize)>,
    source: Source,
    pub(super) chromium: bool,
    fullscreen_target: bool,
    video_hover: Option<(std::time::Instant, bool)>,
    hover: Option<(Target, isize)>,
    buttons: usize,
    scroll_remainder: i32,
}
impl Mouse {
    pub(in crate::ui::game::tv::cast) fn bind_geometry(&self, state: &super::Shared) {
        state.lock().unwrap().player_bounds = self.page.as_ref().map(|p| p.geometry());
    }
    pub(in crate::ui::game::tv) fn feedback(&self) -> Option<&'static str> {
        let tr = super::tr;
        Some(match self.page.as_ref()?.feedback() {
            1 => tr("Браузер принял ЛКМ", "Browser received left click"),
            2 => tr("Браузер принял ПКМ", "Browser received right click"),
            3 => tr("Браузер принял прокрутку", "Browser received scroll"),
            4 => tr("Браузер принял F", "Browser received F"),
            6 => tr("Видео на весь ТВ", "Player fills TV"),
            7 => tr("Вся страница", "Full page"),
            5 => tr("Ошибка ввода в браузере", "Browser input failed"),
            _ => return None,
        })
    }
    pub(in crate::ui::game::tv) fn set_crop(&mut self, crop: Option<super::Crop>) {
        if self.crop != crop {
            self.cancel();
            self.crop = crop;
        }
    }
    pub(in crate::ui::game::tv) fn can_fullscreen(&self) -> bool {
        self.web.is_some() || self.fullscreen_target
    }
    pub(super) fn source(&self) -> Source {
        self.source
    }
    pub(in crate::ui::game::tv::cast) fn new(source: Source) -> Self {
        Self {
            chromium: matches!(source, Source::App(w, _) if w.process_name().is_ok_and(|name| is_browser(&name))),
            page: None,
            web: None,
            crop: None,
            source,
            hover: None,
            fullscreen_target: false,
            video_hover: None,
            buttons: 0,
            scroll_remainder: 0,
        }
    }
    // A covered Chromium HWND immediately loses tracking on a plain move:
    // Windows posts WM_MOUSELEAVE, so every DOM movementX/Y becomes zero.
    // Scope the workaround to YouTube in an explicitly selected external browser.
    fn covered_player(&mut self, target: Target) -> bool {
        let Source::App(w, pid) = self.source else {
            return false;
        };
        if !self.chromium
            || self.page.is_some()
            || pid != target.pid
            || w.as_raw_hwnd() as isize != target.handle
            || unsafe { GetForegroundWindow() } == w.as_raw_hwnd()
        {
            return false;
        }
        if let Some((at, enabled)) = self.video_hover {
            if at.elapsed() < std::time::Duration::from_millis(300) {
                return enabled;
            }
        }
        let enabled = w
            .title()
            .is_ok_and(|s| s.contains(" - YouTube") || s.starts_with("YouTube - "));
        self.video_hover = Some((std::time::Instant::now(), enabled));
        enabled
    }
    pub(in crate::ui::game::tv) fn cancel(&mut self) {
        self.video_hover = None;
        self.fullscreen_target = false;
        if self.web.take().is_some() {
            if let Some(page) = &self.page {
                page.send(-1., -1., 0, 0, 0);
            }
        }
        self.scroll_remainder = 0;
        let buttons = std::mem::take(&mut self.buttons);
        if let Some((t, _)) = self.hover.take() {
            if buttons != 0 {
                t.post(WM_CANCELMODE, 0, 0);
            }
            if buttons & 1 != 0 {
                t.post(WM_LBUTTONUP, 0, 0xffff_ffffu32 as isize);
            }
            if buttons & 2 != 0 {
                t.post(WM_RBUTTONUP, 0, 0xffff_ffffu32 as isize);
            }
            t.post(0x02a3, 0, 0); // WM_MOUSELEAVE
        }
    }
    #[cfg(any(feature = "vr", test))]
    pub(in crate::ui::game::tv) fn update(
        &mut self,
        size: (usize, usize),
        pixel: (u32, u32),
        press: bool,
        held: bool,
    ) {
        self.dispatch(
            size,
            pixel,
            Input {
                fullscreen: false,
                pressed: press as usize,
                held: held as usize,
                wheel: 0,
            },
        );
    }
    pub(in crate::ui::game::tv) fn dispatch(
        &mut self,
        size: (usize, usize),
        at: (u32, u32),
        input: Input,
    ) {
        if input.fullscreen && self.page.is_some() {
            if let Some(page) = &self.page {
                page.fullscreen();
            }
            return;
        }
        let Some((target, xy, chrome)) = resolve(self.source, size, at, self.crop) else {
            self.cancel();
            return;
        };
        // The TV browser accepts viewport-relative CSS coordinates. Browser
        // chrome (tabs, toolbar) still uses client messages on its own HWND.
        if let Some(page) = self.page.clone() {
            let mut r = RECT::default();
            if unsafe { GetClientRect(target.handle as HWND, &mut r) } != 0 {
                if let Some((x, y)) =
                    page.position((xy & 65535) as i32, (xy >> 16) as i32, r.right, r.bottom)
                {
                    if self.hover.is_some() {
                        self.cancel();
                    }
                    if self.web != Some((xy, input.held)) || input.pressed != 0 || input.wheel != 0
                    {
                        page.send(x, y, input.pressed, input.held, input.wheel);
                        self.web = Some((xy, input.held));
                    }

                    return;
                }
            }
            if self.web.is_some() {
                self.cancel();
            }
        }
        let changed = self.hover.is_some_and(|(t, _)| t != target);
        if changed {
            self.cancel();
            if matches!(self.source, Source::Display(_))
                && (input.pressed != 0 || input.wheel != 0 || input.fullscreen)
            {
                return;
            }
        }
        // Chrome may drop its hover after Alt+Tab while the room's aim stays fixed.
        if self.hover != Some((target, xy)) || (chrome && input.pressed != 0) {
            // XBUTTON1 is a move-only modifier; no button transitions, capture,
            // or navigation commands. Real clicks, drags and wheels keep their masks.
            const MK_XBUTTON1_MOVE: usize = 0x20;
            let mask = if chrome
                && self.buttons == 0
                && input.pressed == 0
                && input.held == 0
                && input.wheel == 0
                && !input.fullscreen
                && self.covered_player(target)
            {
                MK_XBUTTON1_MOVE
            } else {
                self.buttons
            };
            if !target.post(WM_MOUSEMOVE, mask, xy) {
                self.cancel();
                return;
            }
            if self.hover.is_none() {
                self.fullscreen_target = chrome
                    && (self.chromium
                        || (matches!(self.source, Source::Display(_))
                            && super::Window::from_raw_hwnd(target.handle as HWND)
                                .process_name()
                                .is_ok_and(|name| is_browser(&name))));
            }
            self.hover = Some((target, xy));
        }
        for (bit, down, up) in [
            (1, WM_LBUTTONDOWN, WM_LBUTTONUP),
            (2, WM_RBUTTONDOWN, WM_RBUTTONUP),
        ] {
            if input.pressed & bit != 0
                && self.buttons & bit == 0
                && target.post(down, self.buttons | bit, xy)
            {
                self.buttons |= bit;
            }
            if input.held & bit == 0 && self.buttons & bit != 0 {
                self.buttons &= !bit;
                target.post(up, self.buttons, xy);
            }
        }
        if input.fullscreen && self.fullscreen_target {
            let code = 1 | (0x21 << 16);
            if target.post(WM_KEYDOWN, 0x46, code) {
                target.post(WM_KEYUP, 0x46, code | (3 << 30));
            }
        }
        if input.wheel != 0 {
            // WM_MOUSEWHEEL takes signed screen coordinates, even for a child HWND.
            let mut p = POINT {
                x: (xy & 0xffff) as i32,
                y: (xy >> 16) as i32,
            };
            if unsafe { ClientToScreen(target.handle as HWND, &mut p) } != 0 {
                // Chromium checks WindowFromPoint before dispatching a wheel.
                // If covered, scroll the selected application's focused page
                // without activating it or scrolling the window above it.
                if chrome
                    && unsafe { GetAncestor(WindowFromPoint(p), GA_ROOT) } != target.handle as HWND
                {
                    if self.buttons != 0 {
                        return;
                    }
                    self.scroll_remainder += i32::from(input.wheel);
                    let lines = self.scroll_remainder / 40;
                    self.scroll_remainder %= 40;
                    let (key, scan) = if lines < 0 {
                        (VK_DOWN, 0x50)
                    } else {
                        (VK_UP, 0x48)
                    };
                    let code = 1 | (scan << 16) | (1 << 24);
                    for _ in 0..lines.abs().min(24) {
                        if !target.post(WM_KEYDOWN, key as usize, code) {
                            break;
                        }
                        target.post(WM_KEYUP, key as usize, code | (3 << 30));
                    }
                    return;
                }
                self.scroll_remainder = 0;
                let pos = (p.x as u16 as u32) | ((p.y as u16 as u32) << 16);
                let keys = self.buttons | ((input.wheel as u16 as usize) << 16);
                target.post(WM_MOUSEWHEEL, keys, pos as isize);
            }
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
setTimeout(()=>app.quit(),30000);
let win,cover;
app.whenReady().then(async()=>{
app.commandLine.appendSwitch("disable-backgrounding-occluded-windows");
win=new BrowserWindow({width:640,height:360,frame:false,show:false,skipTaskbar:true,webPreferences:{backgroundThrottling:false}});
await win.loadURL('data:text/html,'+encodeURIComponent(`<title>Offline - YouTube</title><button style="position:fixed;inset:30%">test</button>
<script>
document.body.style.height='3000px';
let click, drag=false, right=false, scroll=false, hover=false, down=false;
onmousedown=e=>{down=true; if(e.button!==0 && e.button!==2)document.title='unexpected-button'};
window.events=[];
for(const name of ["mousedown","mouseup","click","mousemove","contextmenu","wheel","keydown","scroll"]){
  addEventListener(name,e=>events.push([name,e.buttons,e.clientX,e.clientY,e.deltaY]));
}
function finish(){if(hover && click && drag && right && scroll)document.title=click;}
onmousemove=e=>{if(!down && e.movementX>0 && e.movementY>0)hover=true;if(e.buttons===1 && e.clientX>330)drag=true;finish()};
onclick=e=>{click=e.clientX+','+e.clientY;finish()};
oncontextmenu=e=>{e.preventDefault();right=e.button===2;finish()};
onscroll=()=>{scroll=scrollY>0;finish()};
</script>`));
win.showInactive();
if(process.argv.includes('--cover-window')){
 cover=new BrowserWindow({...win.getBounds(),frame:false,show:false,skipTaskbar:true,parent:win});
 cover.showInactive();
}
setTimeout(async()=>{
 const trace=await win.webContents.executeJavaScript('JSON.stringify(window.events)');
 fs.writeFileSync(path.join(__dirname,'result'),'trace:'+trace);
 app.quit();
},12000);
win.on('page-title-updated',(_,title)=>{fs.writeFileSync(path.join(__dirname,'result'),title);app.quit()});
fs.writeFileSync(path.join(__dirname,'hwnd'),String(win.getNativeWindowHandle().readBigUInt64LE()));
});
"#).unwrap();
    let mut child = Command::new("target/room-dev/electron/electron.exe")
        .arg(script)
        .args(std::env::var_os("OPENANIMATES_TEST_COVER").map(|_| "--cover-window"))
        .spawn()
        .unwrap();
    let read = |name: &str| {
        for _ in 0..300 {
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
    for _ in 0..300 {
        if state.lock().unwrap().loaded {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let size = state.lock().unwrap().capture_size.unwrap();
    eprintln!("WGC size {size:?}");
    // Exercise the external browser path on the offline Electron fixture.
    mouse.chromium = true;
    for at in [(400, 240), (460, 280), (540, 320)] {
        mouse.update(size, at, false, false);
        std::thread::sleep(Duration::from_millis(110));
    }
    assert_eq!(mouse.buttons, 0);
    assert!(mouse.can_fullscreen());
    for (down, held) in [(false, false), (true, true), (false, true), (false, false)] {
        mouse.update(
            size,
            (if held && !down { 680 } else { 640 }, 360),
            down,
            held,
        );
        std::thread::sleep(Duration::from_millis(160));
    }
    for (pressed, held, wheel) in [(2, 2, 0), (0, 0, 0), (0, 0, -120)] {
        mouse.dispatch(
            size,
            (640, 360),
            Input {
                fullscreen: false,
                pressed,
                held,
                wheel,
            },
        );
        std::thread::sleep(Duration::from_millis(70));
    }
    let result = read("result");
    mouse.cancel();
    assert!(mouse.hover.is_none() && mouse.buttons == 0);
    assert!(!mouse.can_fullscreen());
    drop(tx);
    let _ = worker.join();
    let _ = child.wait();
    assert!(!result.starts_with("trace:"), "{result}");
    let (x, y) = result.split_once(',').expect("no Chromium click");
    assert!(
        x.parse::<i32>().unwrap().abs_diff(320) <= 2
            && y.parse::<i32>().unwrap().abs_diff(180) <= 2
    );
}
