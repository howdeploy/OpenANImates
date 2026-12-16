//! Explicit local-only Windows Graphics Capture. No frames enter chat or tool calls.
use super::super::screens::{Displays, HEIGHT, WIDTH};
use super::{egui, mpsc, tr, Command, Receiver, Session, Shared, Tv};
use std::time::{Duration, Instant};
#[cfg(feature = "vr")]
mod mouse;
#[cfg(feature = "vr")]
pub(super) use mouse::Mouse;
use windows_capture::{
    capture::{Context, GraphicsCaptureApiHandler},
    frame::Frame,
    graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl},
    monitor::Monitor,
    settings::*,
    window::Window,
};

#[derive(Clone, Copy)]
enum Source {
    Display(Monitor),
    App(Window, u32),
}
#[derive(Default)]
pub(super) struct Picker {
    list: Option<Vec<(String, Source)>>,
    page: usize,
    requested: Option<(String, Source)>,
}
impl Picker {
    pub(super) fn refresh(&mut self) {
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
        self.list = Some(rows);
        self.page = 0;
    }
    pub(super) fn draw(
        &mut self,
        ui: &egui::Ui,
        button: impl Fn(&egui::Ui, usize, egui::Rect, &str, bool, bool) -> bool,
        r: impl Fn(f32, f32, f32, f32) -> egui::Rect,
    ) -> bool {
        let Some(list) = &self.list else { return false };
        if button(
            ui,
            20,
            r(20., 12., 110., 34.),
            tr("Назад", "Back"),
            false,
            true,
        ) {
            self.list = None;
            return true;
        }
        if button(
            ui,
            21,
            r(140., 12., 125., 34.),
            tr("Обновить", "Refresh"),
            false,
            true,
        ) {
            self.refresh();
            return true;
        }
        let last = list.len().saturating_sub(1) / 4;
        if button(ui, 22, r(485., 12., 70., 34.), "◀", false, self.page > 0) {
            self.page -= 1;
        }
        if button(ui, 23, r(565., 12., 86., 34.), "▶", false, self.page < last) {
            self.page += 1;
        }
        let info = format!(
            "{}   {}/{}",
            tr("Экран или окно", "Screen or window"),
            self.page + 1,
            last + 1
        );
        ui.painter().text(
            r(272., 12., 203., 34.).center(),
            egui::Align2::CENTER_CENTER,
            info,
            egui::FontId::proportional(r(0., 0., 1., 14.).height()),
            egui::Color32::WHITE,
        );
        for (i, (label, source)) in list.iter().enumerate().skip(self.page * 4).take(4) {
            #[cfg(feature = "vr")]
            let label = if crate::ui::vr_audio::headset().is_some() {
                match source {
                    Source::Display(_) => format!("{} · {}", label, tr("без звука", "no audio")),
                    Source::App(_, _) => {
                        format!("{} · {}", tr("Со звуком приложения", "App audio"), label)
                    }
                }
            } else {
                label.clone()
            };
            let mut short = label.chars().take(52).collect::<String>();
            if short.len() < label.len() {
                short.push('…');
            }
            let b = r(20., 55. + (i % 4) as f32 * 43., 631., 37.);
            if button(
                ui,
                30 + i,
                b,
                &short,
                matches!(source, Source::Display(_)),
                true,
            ) {
                self.requested = Some((label.clone(), *source));
                self.list = None;
                return true;
            }
        }
        true
    }
}
impl Tv {
    #[cfg(feature = "vr")]
    pub(in crate::ui::game) fn sharing(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.live)
    }

    pub(in crate::ui::game) fn cast_request(
        &mut self,
        frame: &eframe::Frame,
        displays: &mut Displays,
    ) {
        if !self.visible {
            self.cast = Picker::default();
            return;
        }
        let Some((title, source)) = self.cast.requested.take() else {
            return;
        };
        let guard = if matches!(source, Source::Display(_)) {
            match displays.exclude_game(frame) {
                Ok(g) => Some(g),
                Err(e) => {
                    self.status = Some(e);
                    return;
                }
            }
        } else {
            None
        };
        let (tx, rx) = mpsc::channel();
        let state = Shared::default();
        let output = state.clone();
        let job = std::thread::Builder::new()
            .name("room-tv-capture".into())
            .spawn(move || {
                let _guard = guard;
                let result = match source {
                    Source::Display(m) => run(m, rx, &output),
                    Source::App(w, pid) if w.is_valid() && w.process_id().ok() == Some(pid) => {
                        run(w, rx, &output)
                    }
                    _ => Err(tr("Окно закрыто", "Window closed").into()),
                };
                let mut s = output.lock().unwrap();
                s.ended = true;
                s.message = Some(
                    result
                        .err()
                        .unwrap_or_else(|| tr("Трансляция завершена", "Sharing ended").into()),
                );
            });
        if let Err(e) = job {
            self.status = Some(e.to_string());
            return;
        }
        #[cfg(feature = "vr")]
        {
            self.session = None;
        }
        self.session = Some(Session {
            #[cfg(feature = "vr")]
            application_audio: match source {
                Source::App(w, pid) => crate::ui::vr_audio::ApplicationAudio::start(w, pid),
                Source::Display(_) => None,
            },
            #[cfg(feature = "vr")]
            cast_mouse: Some(Mouse::new(source)),
            tx,
            state,
            gain: 0,
            lampa: false,
            painting: true,
            live: true,
        });
        self.title = title;
        self.status = None;
    }
}
fn run<T: TryInto<GraphicsCaptureItemType> + Send + 'static>(
    source: T,
    rx: Receiver<Command>,
    state: &Shared,
) -> Result<(), String> {
    let interval = if GraphicsCaptureApi::is_minimum_update_interval_supported().unwrap_or(false) {
        MinimumUpdateIntervalSettings::Custom(Duration::from_millis(33))
    } else {
        MinimumUpdateIntervalSettings::Default
    };
    let settings = Settings::new(
        source,
        CursorCaptureSettings::Default,
        DrawBorderSettings::Default,
        SecondaryWindowSettings::Default,
        interval,
        DirtyRegionSettings::Default,
        ColorFormat::Rgba8,
        state.clone(),
    );
    let control = Feed::start_free_threaded(settings).map_err(|e| e.to_string())?;
    let start = Instant::now();
    loop {
        if control.is_finished() {
            return control.wait().map_err(|e| e.to_string());
        }
        if start.elapsed() > Duration::from_secs(8) && !state.lock().unwrap().loaded {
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
        if let Some(data) = fit(pixels.as_raw_buffer(), w, h, pitch) {
            let mut state = self.shared.lock().unwrap();
            #[cfg(feature = "vr")]
            {
                state.capture_size = Some((w, h));
            }
            state.picture = Some(std::sync::Arc::new(data));
            state.loaded = true;
        }
        Ok(())
    }
}
fn fitted(w: usize, h: usize) -> (usize, usize) {
    (
        WIDTH.min(w * HEIGHT / h).max(1),
        HEIGHT.min(h * WIDTH / w).max(1),
    )
}
fn fit(src: &[u8], w: usize, h: usize, pitch: usize) -> Option<Vec<u8>> {
    if w == 0 || h == 0 || pitch < w.checked_mul(4)? || src.len() < pitch.checked_mul(h)? {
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
    assert!(fit(&src[..15], 1, 2, 8).is_none());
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
