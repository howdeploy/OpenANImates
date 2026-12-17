//! An opt-in browser process for a single monitor. Never inherit a personal
//! profile or change the user's Chrome/Edge startup settings.
use super::tr;
#[path = "focus.rs"]
mod focus;
pub(super) use focus::{Host, Page};
use std::{path::Path, process::Command};

fn browser(profile: &Path) -> Result<Command, String> {
    let roots = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let exe = [
        r"Google\Chrome\Application\chrome.exe",
        r"Microsoft\Edge\Application\msedge.exe",
    ]
    .into_iter()
    .flat_map(|suffix| {
        roots
            .iter()
            .filter_map(std::env::var_os)
            .map(move |dir| Path::new(&dir).join(suffix))
    })
    .find(|path| path.is_file())
    .ok_or_else(|| tr("Не найден Chrome или Edge", "Chrome or Edge not found").to_owned())?;
    let mut profile_arg = std::ffi::OsString::from("--user-data-dir=");
    profile_arg.push(profile);
    let mut cmd = Command::new(exe);
    cmd.arg(profile_arg);
    #[cfg(test)]
    if std::env::var_os("OPENANIMATES_TEST_STANDARD_CHROME").is_some() {
        cmd.args(["--no-first-run", "--no-default-browser-check"]);
        return Ok(cmd);
    }
    cmd.args([
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-backgrounding-occluded-windows",
        "--disable-background-media-suspend",
        "--disable-renderer-backgrounding",
        "--disable-background-timer-throttling",
        "--disable-features=CalculateNativeWinOcclusion",
        "--disable-background-mode",
    ]);
    if std::env::var_os("OPENANIMATES_TV_SOFTWARE").is_some() {
        cmd.args(["--disable-gpu", "--disable-accelerated-video-decode"]);
    }
    Ok(cmd)
}

pub(super) fn launch() -> Result<Host, String> {
    let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?;
    let profile = Path::new(&local).join("OpenANImates").join("TV-Browser");
    Host::spawn(browser(&profile)?.arg("--new-window").arg("about:blank"))
}

// A second Chrome launch can forward to another process. Never guess its window by title.
pub(super) fn main_window(pid: u32) -> Option<super::Window> {
    let mut candidates = super::Window::enumerate().ok()?.into_iter().filter(|w| {
        w.process_id().ok() == Some(pid)
            && w.is_valid()
            && w.title().is_ok_and(|s| !s.trim().is_empty())
    });
    let first = candidates.next()?;
    candidates.next().is_none().then_some(first)
}

#[test]
#[ignore = "Requires Chrome or Edge, FFmpeg and Windows Graphics Capture. Temporary profile only."]
fn covered_video_keeps_painting() {
    use super::{run, Shared, HEIGHT, WIDTH};
    use std::{
        ptr::{null, null_mut},
        thread,
        time::Duration,
    };
    use windows_sys::Win32::{Foundation::RECT, UI::WindowsAndMessaging::*};
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let result = Command::new("ffmpeg")
        .current_dir(dir)
        .args([
            "-v",
            "error",
            "-nostdin",
            "-f",
            "lavfi",
            "-i",
            "color=red:s=320x180:r=15:d=0.6",
            "-f",
            "lavfi",
            "-i",
            "color=blue:s=320x180:r=15:d=0.6",
            "-filter_complex",
            "[0:v][1:v]concat=n=2:v=1:a=0",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "test.mp4",
        ])
        .status()
        .unwrap();
    assert!(result.success());
    let start = dir.join("start.html");
    std::fs::write(&start,r#"<title>OpenANImates WGC Test</title><script>setTimeout(()=>location.href='test.html',1200)</script>"#).unwrap();
    let html = dir.join("test.html");
    std::fs::write(&html,r#"<title>OpenANImates WGC Test</title>
<style>body{margin:0;height:3000px}video{position:fixed;inset:0;width:100%;height:100%;object-fit:cover}</style>
<div id="movie_player" style="position:fixed;left:5vw;top:15vh;width:60vw;aspect-ratio:16/9">
<video autoplay muted loop src="test.mp4" style="position:absolute"></video>
<button class="ytp-fullscreen-button" style="position:absolute;inset:41%;opacity:0" onclick="document.title='NATIVE '+document.title">expand</button></div>
<script>
const v=document.querySelector('video');
setInterval(()=>document.title=document.title.split('|')[0]+'|'+[document.visibilityState,document.hasFocus(),v.currentTime,v.paused,v.readyState,v.getVideoPlaybackQuality().totalVideoFrames].join(':'),250);
onclick=()=>document.title='LEFT '+document.title;
onkeydown=e=>{if(e.code==='KeyF' && !e.repeat) {document.title='KEYF '+document.title;v.requestFullscreen()}};
document.onfullscreenchange=()=>{if(document.fullscreenElement)document.title='FULL '+document.title};
onmousemove=e=>{if(e.clientY>innerHeight*.87&&!document.title.includes("MOVE"))document.title="MOVE "+document.title};
oncontextmenu=e=>{e.preventDefault();document.title='RIGHT '+document.title};
onscroll=()=>{if(scrollY>0 && !document.title.includes('WHEEL'))document.title='WHEEL '+document.title};
</script>"#).unwrap();
    let mut child = Host::spawn(
        browser(&dir.join("profile"))
            .unwrap()
            .args(["--new-window", "--start-maximized"])
            .arg(&start),
    )
    .unwrap();
    let win = (0..150).find_map(|_| {
        thread::sleep(Duration::from_millis(100));
        main_window(child.id())
            .filter(|w| w.title().is_ok_and(|t| t.contains("OpenANImates WGC Test")))
    });
    let Some(win) = win else {
        panic!("temporary browser not ready")
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let shared = Shared::default();
    let output = shared.clone();
    let worker = thread::spawn(move || run(win, rx, &output));
    thread::sleep(Duration::from_millis(900));
    let mut rect = RECT::default();
    let hwnd = win.as_raw_hwnd();
    let mut changes = 0;
    let mut last = 0;
    let mut mouse = super::Mouse::new(super::Source::App(win, child.id()));
    mouse.page = Some(child.page.clone());
    mouse.bind_geometry(&shared);
    use crate::ui::game::{tv::Session, Room};
    use eframe::egui::{self, Event, Key, PointerButton};
    let mut room = Room::default();
    room.captured = true;
    room.yaw = -std::f32::consts::FRAC_PI_2;
    room.eye = glam::vec3(1.65, 1.515, 7.45);
    room.resident.position = glam::Vec3::ZERO;
    room.tv.session = Some(Session {
        cast_mouse: Some(mouse),
        state: shared.clone(),
        tx: tx.clone(),
        gain: 0,
        lampa: false,
        painting: true,
        live: true,
        #[cfg(feature = "vr")]
        application_audio: None,
    });
    let ctx = egui::Context::default();
    let observed;
    let title;
    let detached;
    let mut web_input = false;
    let background;
    unsafe {
        GetWindowRect(hwnd, &mut rect);
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
        let cover = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            windows_sys::core::w!("BUTTON"),
            null(),
            WS_POPUP | WS_VISIBLE,
            rect.left - 5,
            rect.top - 5,
            rect.right - rect.left + 10,
            rect.bottom - rect.top + 10,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        assert!(!cover.is_null());
        assert_ne!(SetWindowDisplayAffinity(cover, WDA_EXCLUDEFROMCAPTURE), 0);
        SetForegroundWindow(cover);
        let center = windows_sys::Win32::Foundation::POINT {
            x: (rect.left + rect.right) / 2,
            y: (rect.top + rect.bottom) / 2,
        };
        let mut hit_correct_window = false;
        let mut transitions = vec![];
        for i in 0..100 {
            if i == 6 && GetForegroundWindow() == hwnd {
                SetForegroundWindow(cover);
            }
            if i >= 8 {
                child.update(Some(win));
            }
            let mut msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, cover, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            thread::sleep(Duration::from_millis(100));
            if i == 18 {
                let under = super::display::root(center);
                let mut affinity = 0;
                let ok = GetWindowDisplayAffinity(cover, &mut affinity);
                eprintln!("game {cover:?} top {:?} affinity {ok} {affinity} under {under:?} expected {hwnd:?}",WindowFromPoint(center));
                hit_correct_window = under == hwnd && WindowFromPoint(center) == cover;
            }
            let size = shared.lock().unwrap().capture_size;
            if i % 10 == 0 {
                let center = shared.lock().unwrap().picture.as_ref().map(|p| {
                    let j = 4 * (HEIGHT / 2 * WIDTH + WIDTH / 2);
                    [p[j], p[j + 1], p[j + 2]]
                });
                eprintln!(
                    "{i}: {size:?} {center:?} bg={} {:?}",
                    GetForegroundWindow() != hwnd,
                    win.title()
                );
            }
            if matches!(i, 65 | 78 | 88 | 99) {
                transitions.push(shared.lock().unwrap().capture_crop.is_some());
            }
            if size.is_some() {
                if matches!(i, 31..=98) {
                    if i == 31 {
                        web_input = child.page.position(500, 500, 1920, 1080).is_some();
                    }
                    let pos = egui::pos2(640., 360.);
                    let mut events = vec![Event::PointerMoved(pos)];
                    match i {
                        38 | 39 | 45 | 46 | 67 | 68 => events.push(Event::PointerButton {
                            pos,
                            button: if i < 45 || i >= 67 {
                                PointerButton::Primary
                            } else {
                                PointerButton::Secondary
                            },
                            pressed: matches!(i, 38 | 45 | 67),
                            modifiers: Default::default(),
                        }),
                        53 => events.push(Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Line,
                            delta: egui::vec2(0., -1.),
                            modifiers: Default::default(),
                        }),
                        56 | 57 | 80 | 81 | 90 | 91 => events.push(Event::Key {
                            key: Key::F,
                            physical_key: Some(Key::F),
                            pressed: matches!(i, 56 | 80 | 90),
                            repeat: false,
                            modifiers: Default::default(),
                        }),
                        _ => {}
                    }
                    room.pitch = if i < 36 { -0.25 } else { 0. };
                    let _ = ctx.run(
                        egui::RawInput {
                            events,
                            focused: true,
                            ..Default::default()
                        },
                        |ctx| {
                            room.desktop_tv_input(ctx, true);
                        },
                    );
                }
            }
            if i < 20 || cover.is_null() {
                continue;
            }
            if let Some(frame) = &shared.lock().unwrap().picture {
                let mut samples = [1, 2, 3, 4, 5].map(|x| {
                    let j = 4 * (HEIGHT / 2 * WIDTH + WIDTH * x / 6);
                    frame[j] as i32 - frame[j + 2] as i32
                });
                if i % 10 == 0 {
                    eprintln!("samples {samples:?}");
                }
                samples.sort_unstable();
                let d = samples[2];
                if d.abs() > 140 && d.signum() != last {
                    changes += 1;
                    last = d.signum();
                }
            }
        }
        observed = transitions;
        title = win.title().unwrap_or_default();
        let before = child.releases.load(std::sync::atomic::Ordering::Acquire);
        background = GetForegroundWindow() != hwnd;
        SetForegroundWindow(cover);
        for _ in 0..45 {
            child.update(None);
            let mut msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, cover, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            thread::sleep(Duration::from_millis(100));
            if child.releases.load(std::sync::atomic::Ordering::Acquire) > before {
                break;
            }
        }
        // Chrome may report native page focus even before emulation. Verify the
        // disable and detach acknowledgements from the two CDP calls directly.
        detached = child.releases.load(std::sync::atomic::Ordering::Acquire) > before;
        DestroyWindow(cover);
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
        assert!(
            hit_correct_window,
            "monitor ray failed to resolve the covered test browser"
        );
    }
    room.tv.session = None;
    drop(tx);
    let capture = worker.join().unwrap();
    for _ in 0..40 {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    capture.unwrap();
    eprintln!("Covered video color changes: {changes}");
    eprintln!("Test window: {title}");
    assert!(
        background && title.contains("|visible:true:"),
        "page did not get focus"
    );
    assert!(web_input, "browser viewport was not available");
    assert!(
        detached,
        "Chrome did not acknowledge focus reset and detach"
    );
    assert!(["MOVE", "LEFT", "RIGHT", "WHEEL"]
        .iter()
        .all(|s| title.contains(s)));
    assert!(!title.contains("KEYF") && !title.contains("NATIVE") && !title.contains("FULL"));
    assert_eq!(observed, [true, false, true, false]);
    assert_eq!(child.page.feedback(), 7, "F acknowledgement missing");
    assert!(
        changes >= 5,
        "video stalled under a covering window: {changes}"
    );
}
