//! Windows adapter for WGC, input, browser focus and application audio.
use super::Crop;
use super::{tr, CastSource, Command, Displays, Picker, Receiver, Shared, HEIGHT, WIDTH};
use std::sync::mpsc;
use std::time::{Duration, Instant};
#[path = "browser.rs"]
mod browser;
#[path = "display.rs"]
mod display;
#[path = "mouse.rs"]
mod mouse;
#[path = "occlusion.rs"]
mod occlusion;
#[path = "recovery.rs"]
mod recovery;
pub(in crate::ui::game::tv) use mouse::{Input, Mouse};
use windows_capture::{
    capture::{Context, GraphicsCaptureApiHandler},
    frame::Frame,
    graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl},
    monitor::Monitor,
    settings::*,
    window::Window,
};

#[derive(Clone, Copy)]
pub(super) enum Source {
    Display(Monitor),
    App(Window, u32),
}

#[derive(Default)]
pub(super) struct Browser {
    cover: Option<occlusion::Cover>,
    launching: Option<(browser::Host, Instant)>,
    tv_browser: Option<(Window, browser::Host)>,
}
impl Browser {
    pub(super) fn pointer(&self, source: Source) -> Mouse {
        let mut mouse = Mouse::new(source);
        if let (Some((w, host)), Source::App(win, pid)) = (&self.tv_browser, source) {
            if w.as_raw_hwnd() == win.as_raw_hwnd() && pid == host.id() {
                mouse.page = Some(host.page.clone());
            }
        }
        mouse
    }
    pub(super) fn cancel(&mut self) {
        self.launching = None;
    }
    pub(super) fn sync(&mut self, frame: &eframe::Frame, mouse: Option<&Mouse>) {
        if let Some(Source::App(w, pid)) = mouse
            .filter(|m| m.chromium && m.page.is_none())
            .map(Mouse::source)
        {
            if self.cover.is_none() {
                self.cover = occlusion::Cover::new(frame);
            }
            if let Some(cover) = &mut self.cover {
                cover.update();
                cover.resume(w, pid);
            }
        } else {
            self.cover = None;
        }
        if let Some((w, host)) = &mut self.tv_browser {
            let source = mouse.map(Mouse::source);
            let selected = matches!(source, Some(Source::App(win,pid)) if win.as_raw_hwnd()==w.as_raw_hwnd() && pid==host.id());
            host.update(selected.then_some(*w));
        }
    }
}
impl Picker {
    pub(in crate::ui::game::tv) fn launch_tv_browser(&mut self) {
        if self.list.is_none() {
            self.refresh();
        }
        if let Some((w, child)) = &mut self.browser.tv_browser {
            let (win, pid) = (*w, child.id());
            if child.try_wait().is_ok_and(|s| s.is_none())
                && win.is_valid()
                && win.process_id().ok() == Some(pid)
            {
                self.connect_browser(win, pid);
                return;
            }
        }
        self.notice = Some(match browser::launch() {
            Ok(child) => {
                self.browser.launching = Some((child, Instant::now()));
                tr("Подключаем окно браузера…", "Connecting browser window…").to_owned()
            }
            Err(error) => error,
        });
    }

    fn connect_browser(&mut self, w: Window, pid: u32) {
        self.requested = Some((
            tr("Браузер для ТВ", "TV browser").into(),
            Source::App(w, pid),
        ));
        self.list = None;
        self.notice = None;
    }

    pub(super) fn poll_browser(&mut self) {
        let Some((child, start)) = &mut self.browser.launching else {
            return;
        };
        let pid = child.id();
        if !matches!(child.try_wait(), Ok(None)) || start.elapsed() > Duration::from_secs(12) {
            self.browser.launching = None;
            self.notice = Some(
                tr(
                    "Нажмите «Обновить» и выберите окно браузера.",
                    "Refresh and select the browser window.",
                )
                .into(),
            );
        } else if pid != 0 && start.elapsed() >= Duration::from_millis(450) {
            if let Some(w) = browser::main_window(pid) {
                let (child, _) = self.browser.launching.take().unwrap();
                self.browser.tv_browser = Some((w, child));
                self.connect_browser(w, pid);
            }
        }
    }
}
impl CastSource for Source {
    fn list() -> Vec<(String, Self)> {
        let mut rows = Vec::new();
        for (i, m) in Monitor::enumerate()
            .unwrap_or_default()
            .into_iter()
            .enumerate()
        {
            rows.push((
                format!(
                    "{} {}   ·   {} × {}",
                    tr("Экран", "Screen"),
                    i + 1,
                    m.width().unwrap_or_default(),
                    m.height().unwrap_or_default()
                ),
                Source::Display(m),
            ));
        }
        for w in Window::enumerate().unwrap_or_default() {
            let Ok(pid) = w.process_id() else { continue };
            if pid == std::process::id() || !w.is_valid() {
                continue;
            }
            let Ok(title) = w.title() else { continue };
            if !title.trim().is_empty() {
                rows.push((title, Source::App(w, pid)));
            }
        }
        rows
    }
    fn display(self) -> bool {
        matches!(self, Source::Display(_))
    }
    #[cfg(feature = "vr")]
    fn audio(self) -> Option<crate::ui::vr_audio::ApplicationAudio> {
        match self {
            Source::App(w, pid) => crate::ui::vr_audio::ApplicationAudio::start(w, pid),
            Source::Display(_) => None,
        }
    }
    fn prepare(
        self,
        frame: &eframe::Frame,
        displays: &mut Displays,
    ) -> Result<super::Capture, String> {
        let source = self;
        let guard = if self.display() {
            Some(displays.exclude_game(frame)?)
        } else {
            None
        };
        Ok(Box::new(move |rx, output| {
            let _guard = guard;
            match source {
                Source::Display(m) => capture(m, rx, output, CursorCaptureSettings::Default, None),
                Source::App(w, pid) if w.is_valid() && w.process_id().ok() == Some(pid) => {
                    run(w, rx, output)
                }
                _ => Err(tr("Окно закрыто", "Window closed").into()),
            }
        }))
    }
}
fn run(source: Window, rx: Receiver<Command>, state: &Shared) -> Result<(), String> {
    let cursor = if GraphicsCaptureApi::is_cursor_settings_supported().unwrap_or(false) {
        CursorCaptureSettings::WithoutCursor
    } else {
        CursorCaptureSettings::Default
    };
    capture(source, rx, state, cursor, recovery::Watch::new(source))
}
fn capture<T: Copy + TryInto<GraphicsCaptureItemType> + Send + 'static>(
    source: T,
    rx: Receiver<Command>,
    state: &Shared,
    cursor: CursorCaptureSettings,
    mut watch: Option<recovery::Watch>,
) -> Result<(), String> {
    let interval = if GraphicsCaptureApi::is_minimum_update_interval_supported().unwrap_or(false) {
        MinimumUpdateIntervalSettings::Custom(Duration::from_millis(33))
    } else {
        MinimumUpdateIntervalSettings::Default
    };
    let start_feed = || {
        let settings = Settings::new(
            source,
            cursor,
            DrawBorderSettings::Default,
            SecondaryWindowSettings::Default,
            interval,
            DirtyRegionSettings::Default,
            ColorFormat::Rgba8,
            state.clone(),
        );
        Feed::start_free_threaded(settings).map_err(|e| e.to_string())
    };
    let mut control = start_feed()?;
    let mut start = Instant::now();
    loop {
        if control.is_finished() {
            return control.wait().map_err(|e| e.to_string());
        }
        let callback = control.callback();
        let latest = callback.try_lock().map(|feed| feed.last);
        if let (Some(w), Some(last)) = (&mut watch, latest) {
            if w.retry(last) {
                control.stop().map_err(|e| e.to_string())?;
                if !w.valid() {
                    return Err(tr("Окно недоступно", "Window unavailable").into());
                }
                // Keep the last picture and the original audio session. Do not send
                // input using stale dimensions while waiting for the new surface.
                state.lock().unwrap().capture_size = None;
                control = start_feed()?;
                start = Instant::now();
                continue;
            }
        }
        if start.elapsed() > Duration::from_secs(8) && latest == Some(None) {
            let _ = control.stop();
            return Err(tr(
                "Нет кадров. Разверните окно и повторите.",
                "No frames. Restore the window and retry.",
            )
            .into());
        }
        if let Err(mpsc::RecvTimeoutError::Disconnected) =
            rx.recv_timeout(Duration::from_millis(50))
        {
            return control.stop().map_err(|e| e.to_string());
        }
    }
}
struct Feed {
    shared: Shared,
    last: Option<Instant>,
    hidden_update: Option<Instant>,
}
impl GraphicsCaptureApiHandler for Feed {
    type Flags = Shared;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    fn new(ctx: Context<Shared>) -> Result<Self, Self::Error> {
        Ok(Self {
            shared: ctx.flags,
            last: None,
            hidden_update: None,
        })
    }
    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        _: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        if self
            .last
            .is_some_and(|t| t.elapsed() < Duration::from_millis(26))
        {
            return Ok(());
        }
        self.last = Some(Instant::now());
        if self.shared.lock().is_ok_and(|s| s.hidden && s.loaded) {
            // Keep a low-rate reference for reflected light while the TV is out of view.
            if self
                .hidden_update
                .is_some_and(|t| t.elapsed() < Duration::from_millis(450))
            {
                return Ok(());
            }
            self.hidden_update = Some(Instant::now());
        }
        let mut pixels = frame.buffer()?;
        let (w, h, pitch) = (
            pixels.width() as usize,
            pixels.height() as usize,
            pixels.row_pitch() as usize,
        );
        let crop = self
            .shared
            .lock()
            .unwrap()
            .player_bounds
            .as_ref()
            .and_then(|bounds| player_crop(*bounds.lock().ok()?, w, h));
        let (x, y, cw, ch) = crop.unwrap_or((0, 0, w, h));
        let Some(src) = pixels.as_raw_buffer().get(y * pitch + x * 4..) else {
            return Ok(());
        };
        if let Some(data) = fit(src, cw, ch, pitch) {
            let mut state = self.shared.lock().unwrap();
            state.capture_crop = crop;
            state.capture_size = Some((w, h));
            state.picture = Some(std::sync::Arc::new(data));
            state.loaded = true;
        }
        Ok(())
    }
}
// Chrome content is bottom aligned, below the toolbar. Coordinates are CSS pixels.
fn player_crop([vw, vh, x, y, width, height]: [f64; 6], w: usize, h: usize) -> Option<Crop> {
    if vw <= 0. || vh <= 0. || width < 1. || height < 1. || w == 0 || h == 0 {
        return None;
    }
    let scale = w as f64 / vw;
    let left = (x * scale).round() as usize;
    let top = (h as f64 - (vh - y) * scale).round() as usize;
    let cw = ((width * scale).round() as usize).min(w.saturating_sub(left));
    let ch = ((height * scale).round() as usize).min(h.saturating_sub(top));
    (cw > 0 && ch > 0).then_some((left, top, cw, ch))
}
fn fitted(w: usize, h: usize) -> (usize, usize) {
    (
        WIDTH.min(w * HEIGHT / h).max(1),
        HEIGHT.min(h * WIDTH / w).max(1),
    )
}
fn fit(src: &[u8], w: usize, h: usize, pitch: usize) -> Option<Vec<u8>> {
    if w == 0
        || h == 0
        || pitch < w.checked_mul(4)?
        || src.len() < pitch.checked_mul(h - 1)?.checked_add(w * 4)?
    {
        return None;
    }
    let (dw, dh) = fitted(w, h);
    let mut dst = vec![0; WIDTH * HEIGHT * 4];
    let columns: [usize; WIDTH] = std::array::from_fn(|x| 4 * (x * w / dw));
    for y in 0..dh {
        let row = (y * h / dh) * pitch;
        let pos = ((y + (HEIGHT - dh) / 2) * WIDTH + (WIDTH - dw) / 2) * 4;
        for (pixel, &x) in dst[pos..pos + dw * 4].chunks_exact_mut(4).zip(&columns) {
            pixel.copy_from_slice(&src[row + x..row + x + 4]);
        }
    }
    Some(dst)
}
#[test]
fn padded_capture_is_centered_and_never_reads_short_rows() {
    let src = [1, 2, 3, 255, 0, 0, 0, 0, 4, 5, 6, 255, 0, 0, 0, 0];
    let out = fit(&src, 1, 2, 8).unwrap();
    let x = WIDTH / 2 * 4;
    assert_eq!(&out[x..x + 4], &src[..4]);
    let y = (HEIGHT - 1) * WIDTH * 4 + x;
    assert_eq!(&out[y..y + 4], &src[8..12]);
    assert_eq!(out[0], 0);
    assert!(fit(&src[..11], 1, 2, 8).is_none());
}
#[test]
#[ignore = "Requires an interactive Windows desktop. Captures only the temporary test window."]
fn capture_synthetic_window_and_stop() {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
    unsafe {
        // A non-activating popup with no title or user content.
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            windows_sys::core::w!("STATIC"),
            null(),
            WS_POPUP | WS_VISIBLE,
            20,
            20,
            192,
            128,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        assert!(!hwnd.is_null());
        let source = Window::from_raw_hwnd(hwnd);
        assert_eq!(source.process_id().unwrap(), std::process::id());
        let (tx, rx) = mpsc::channel();
        let state = Shared::default();
        let shared = state.clone();
        let worker = std::thread::spawn(move || run(source, rx, &shared));
        let mut count = 0;
        for (color, channel) in [(0x0000ff, 0), (0xff0000, 2)] {
            let start = Instant::now();
            let brush = CreateSolidBrush(color);
            while start.elapsed() < Duration::from_secs(5) && !worker.is_finished() {
                let mut msg = std::mem::zeroed();
                while PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&msg);
                }
                let dc = GetDC(hwnd);
                FillRect(
                    dc,
                    &RECT {
                        left: 0,
                        top: 0,
                        right: 192,
                        bottom: 128,
                    },
                    brush,
                );
                ReleaseDC(hwnd, dc);
                GdiFlush();
                std::thread::sleep(Duration::from_millis(40));
                let state = state.lock().unwrap();
                if let Some(image) = &state.picture {
                    let i = 4 * (HEIGHT / 2 * WIDTH + WIDTH / 2);
                    if image[i + channel] > 200 && image[i + 2 - channel] < 60 {
                        count += 1;
                        break;
                    }
                }
            }
            DeleteObject(brush);
        }
        drop(tx);
        let result = worker.join();
        DestroyWindow(hwnd);
        result.unwrap().unwrap();
        assert_eq!(count, 2);
    }
}
