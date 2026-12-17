//! TV picker and capture lifecycle. Only the platform module knows native window handles.
use super::super::screens::{Displays, HEIGHT, WIDTH};
use super::{egui, mpsc, tr, Command, Receiver, Session, Shared, Tv};

#[cfg(windows)]
#[path = "cast/windows.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "cast/linux.rs"]
mod platform;
use platform::Source;
pub(super) use platform::{Input, Mouse};
pub(super) type Crop = (usize, usize, usize, usize);
type Capture = Box<dyn FnOnce(Receiver<Command>, &Shared) -> Result<(), String> + Send>;
trait CastSource: Copy {
    fn list() -> Vec<(String, Self)>;
    fn display(self) -> bool;
    fn prepare(self, frame: &eframe::Frame, displays: &mut Displays) -> Result<Capture, String>;
    #[cfg(all(windows, feature = "vr"))]
    fn audio(self) -> Option<crate::ui::vr_audio::ApplicationAudio>;
}
#[derive(Default)]
pub(super) struct Picker {
    browser: platform::Browser,
    notice: Option<String>,
    list: Option<Vec<(String, Source)>>,
    page: usize,
    requested: Option<(String, Source)>,
}
impl Picker {
    pub(super) fn refresh(&mut self) {
        self.browser.cancel();
        self.notice = None;
        #[cfg(windows)]
        {
            self.list = Some(Source::list());
        }
        #[cfg(target_os = "linux")]
        self.list_linux();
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
            self.browser.cancel();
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
        if button(ui, 22, r(491., 12., 44., 34.), "◀", false, self.page > 0) {
            self.page -= 1;
        }
        if button(ui, 23, r(607., 12., 44., 34.), "▶", false, self.page < last) {
            self.page += 1;
        }
        let info = format!("{}/{}", self.page + 1, last + 1);
        ui.painter().text(
            r(536., 12., 70., 34.).center(),
            egui::Align2::CENTER_CENTER,
            info,
            egui::FontId::proportional(r(0., 0., 1., 14.).height()),
            egui::Color32::WHITE,
        );
        if let Some(notice) = &self.notice {
            ui.painter().with_clip_rect(r(20., 55., 631., 150.)).text(
                r(20., 55., 631., 150.).center(),
                egui::Align2::CENTER_CENTER,
                notice,
                egui::FontId::proportional(r(0., 0., 1., 14.).height()),
                egui::Color32::WHITE,
            );
            return true;
        }
        for (i, (label, source)) in list.iter().enumerate().skip(self.page * 4).take(4) {
            #[cfg(all(windows, feature = "vr"))]
            let label = if crate::ui::vr_audio::headset().is_some() {
                match source.display() {
                    true => format!("{} · {}", label, tr("без звука", "no audio")),
                    false => {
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
            if button(ui, 30 + i, b, &short, source.display(), true) {
                self.requested = Some((label.clone(), *source));
                self.list = None;
                return true;
            }
        }
        true
    }
}
impl Tv {
    pub(in crate::ui::game) fn sharing(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.live)
    }

    pub(in crate::ui::game) fn cast_request(
        &mut self,
        frame: &eframe::Frame,
        displays: &mut Displays,
    ) {
        #[cfg(feature = "room-dev")]
        {
            static START: std::sync::Once = std::sync::Once::new();
            START.call_once(|| {
                if std::env::var("OPENANIMATES_TV_BROWSER").as_deref() == Ok("1") {
                    self.visible = true;
                    self.cast.launch_tv_browser();
                }
            });
        }
        self.cast.browser.sync(
            frame,
            self.session.as_ref().and_then(|s| s.cast_mouse.as_ref()),
        );
        if !self.visible {
            self.cast.list = None;
            self.cast.browser.cancel();
            self.cast.requested = None;
            return;
        }
        self.cast.poll_browser();
        let Some((title, source)) = self.cast.requested.take() else {
            return;
        };

        let capture = match source.prepare(frame, displays) {
            Ok(job) => job,
            Err(e) => {
                self.status = Some(e);
                return;
            }
        };
        let (tx, rx) = mpsc::channel();
        let state = Shared::default();
        let pointer = self.cast.browser.pointer(source);
        #[cfg(windows)]
        pointer.bind_geometry(&state);
        #[cfg(target_os = "linux")]
        let pointer = pointer.bind(tx.clone());
        let output = state.clone();
        let job = std::thread::Builder::new()
            .name("room-tv-capture".into())
            .spawn(move || {
                let result = capture(rx, &output);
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
        #[cfg(all(windows, feature = "vr"))]
        {
            self.session = None;
        }
        self.session = Some(Session {
            #[cfg(all(windows, feature = "vr"))]
            application_audio: source.audio(),
            cast_mouse: Some(pointer),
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
