//! Linux TV adapter. System portal is view-only. Direct input targets a single X client.
use super::{tr, CastSource, Command, Displays, Picker, Receiver, Shared, HEIGHT, WIDTH};
use std::{
    io::{Read, Write},
    process::{Command as Process, Stdio},
    sync::mpsc,
    time::Duration,
};

#[derive(Clone, Copy)]
pub(super) enum Source {
    Portal,
    Browser,
    App(u32, u32, bool),
}

fn helper() -> Process {
    let mut p = Process::new("python3");
    p.args(["-I", "-u", "-c", include_str!("x11.py")]);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("OPENANIMATES_") {
            p.env_remove(name);
        }
    }
    p
}
#[derive(Default)]
pub(super) struct Browser {
    listing: Option<Receiver<Vec<(String, Source)>>>,
}
impl Browser {
    pub(super) fn cancel(&mut self) {
        self.listing = None
    }
    pub(super) fn sync(&mut self, _: &eframe::Frame, _: Option<&Mouse>) {}
    pub(super) fn pointer(&self, source: Source) -> Mouse {
        Mouse {
            source,
            tx: None,
            last: None,
        }
    }
}
impl Picker {
    pub(in crate::ui::game::tv) fn launch_tv_browser(&mut self) {
        self.browser.cancel();
        self.requested = Some((tr("Браузер для ТВ", "TV browser").into(), Source::Browser));
        self.list = None;
        self.notice = None;
    }
    pub(super) fn poll_browser(&mut self) {
        if let Some(rx) = &self.browser.listing {
            match rx.try_recv() {
                Ok(rows) => {
                    self.list = Some(rows);
                    self.browser.cancel();
                }
                Err(mpsc::TryRecvError::Disconnected) => self.browser.cancel(),
                _ => {}
            }
        }
    }
    pub(super) fn list_linux(&mut self) {
        let (tx, rx) = mpsc::channel();
        self.browser.listing = Some(rx);
        self.list = Some(vec![portal()]);
        std::thread::spawn(move || {
            let _ = tx.send(Source::list());
        });
    }
}
fn portal() -> (String, Source) {
    (
        tr(
            "Системный выбор · только просмотр",
            "System picker · view only",
        )
        .into(),
        Source::Portal,
    )
}
impl CastSource for Source {
    fn display(self) -> bool {
        matches!(self, Self::Portal)
    }
    fn list() -> Vec<(String, Self)> {
        let mut rows = vec![portal()];
        if let Ok(out) = helper().arg("list").output() {
            if let Ok(items) = serde_json::from_slice::<Vec<(u32, u32, String, bool)>>(&out.stdout)
            {
                for (id, pid, title, browser) in items {
                    if pid != std::process::id() && pid != 0 && !title.is_empty() {
                        rows.push((title, Self::App(id, pid, browser)));
                    }
                }
            }
        }
        rows
    }
    fn prepare(self, _: &eframe::Frame, _: &mut Displays) -> Result<super::Capture, String> {
        Ok(Box::new(move |rx, state| match self {
            Self::Portal => {
                let (_source, frames) = crate::ui::game::screens::tv_portal()?;
                loop {
                    if matches!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected)) {
                        return Ok(());
                    }
                    match frames.recv_timeout(Duration::from_millis(100)) {
                        Ok(frame) => publish(state, frame?),
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            return Err(tr(
                                "Выбор отменён или портал недоступен",
                                "Picker cancelled or portal unavailable",
                            )
                            .into())
                        }
                        _ => {}
                    }
                }
            }
            _ => capture(self, rx, state),
        }))
    }
}
fn publish(state: &Shared, picture: std::sync::Arc<Vec<u8>>) {
    let mut s = state.lock().unwrap();
    s.picture = Some(picture);
    s.capture_size = Some((WIDTH, HEIGHT));
    s.loaded = true;
}
fn capture(source: Source, rx: Receiver<Command>, state: &Shared) -> Result<(), String> {
    let mut p = helper();
    match source {
        Source::Browser => {
            p.arg("browser").arg(concat!(
                "const testPlayer=false;\n",
                include_str!("player.cjs"),
                "\n",
                include_str!("focus.cjs")
            ));
        }
        Source::App(id, pid, _) => {
            p.arg(id.to_string()).arg(pid.to_string());
        }
        _ => unreachable!(),
    }
    let mut child = p
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut out = child.stdout.take().unwrap();
    let mut input = child.stdin.take().unwrap();
    let shared = state.clone();
    let reader = std::thread::spawn(move || loop {
        let mut pixels = vec![0; WIDTH * HEIGHT * 4];
        if out.read_exact(&mut pixels).is_err() {
            break;
        }
        publish(&shared, std::sync::Arc::new(pixels));
    });
    let mut hidden = false;
    let cancelled = loop {
        if reader.is_finished() {
            break false;
        }
        let hide = state.lock().unwrap().hidden;
        if hide != hidden {
            hidden = hide;
            if writeln!(input, "{{\"hidden\":{hide}}}").is_err() {
                break false;
            }
        }
        match rx.recv_timeout(Duration::from_millis(60)) {
            Ok(Command::Remote(msg)) => {
                if writeln!(input, "{msg}").is_err() {
                    break false;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break true,
            _ => {}
        }
    };
    drop(input);
    for _ in 0..20 {
        if matches!(child.try_wait(), Ok(Some(_))) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();
    if cancelled {
        Ok(())
    } else {
        Err(tr(
            "Окно закрыто или нет X11. Проверьте python3-xlib, Pillow и браузер.",
            "Window closed or X11 unavailable. Check python3-xlib, Pillow and browser.",
        )
        .into())
    }
}
#[derive(Default, Clone, Copy)]
pub(in crate::ui::game::tv) struct Input {
    pub fullscreen: bool,
    pub pressed: usize,
    pub held: usize,
    pub wheel: i16,
}
pub(in crate::ui::game::tv) struct Mouse {
    source: Source,
    tx: Option<mpsc::Sender<Command>>,
    last: Option<((u32, u32), usize)>,
}
impl Mouse {
    pub(super) fn bind(mut self, tx: mpsc::Sender<Command>) -> Self {
        self.tx = Some(tx);
        self
    }
    pub(in crate::ui::game::tv) fn feedback(&self) -> Option<&'static str> {
        Some(match self.source {
            Source::Portal => tr("Портал · только просмотр", "Portal · view only"),
            Source::Browser => tr("Звук через браузер", "Audio via browser"),
            _ => tr(
                "X11 · ввод зависит от приложения",
                "X11 · input depends on app",
            ),
        })
    }
    pub(in crate::ui::game::tv) fn can_fullscreen(&self) -> bool {
        matches!(self.source, Source::Browser | Source::App(_, _, true))
    }
    pub(in crate::ui::game::tv) fn set_crop(&mut self, _: Option<super::Crop>) {}
    fn send(&self, msg: serde_json::Value) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Command::Remote(msg));
        }
    }
    pub(in crate::ui::game::tv) fn cancel(&mut self) {
        if self.last.take().is_some() {
            self.send(serde_json::json!([-1, -1, 0, 0, 0, false]));
        }
    }
    pub(in crate::ui::game::tv) fn dispatch(
        &mut self,
        _: (usize, usize),
        at: (u32, u32),
        i: Input,
    ) {
        if self.source.display() {
            return;
        }
        if self.last == Some((at, i.held)) && i.pressed == 0 && i.wheel == 0 && !i.fullscreen {
            return;
        }
        self.last = Some((at, i.held));
        self.send(serde_json::json!([
            at.0,
            at.1,
            i.pressed,
            i.held,
            i.wheel,
            i.fullscreen && self.can_fullscreen()
        ]));
    }
}

#[test]
#[ignore = "Run inside xvfb-run with python3-xlib and python3-pil"]
fn covered_x11_client_receives_pointer() {
    use std::io::BufRead;
    let mut client = Process::new("python3")
        .args([
            "-I",
            "-u",
            "-c",
            r#"
from Xlib import X,display,Xatom
import os,signal
signal.alarm(20)
d=display.Display()
root=d.screen().root
def window(color):
    w=root.create_window(0,0,640,360,0,X.CopyFromParent,background_pixel=color,
        override_redirect=True,event_mask=X.ButtonPressMask|X.PointerMotionMask|X.ButtonReleaseMask)
    w.change_property(d.intern_atom('_NET_WM_PID'),Xatom.CARDINAL,32,[os.getpid()])
    w.map()
    return w
w=window(0xff0000)
cover=window(0)
d.sync()
print(w.id)
while True:
    e=d.next_event()
    if not e.send_event or e.window.id!=w.id:continue
    if (e.event_x,e.event_y)!=(320,180):continue
    if e.type==X.ButtonPress and e.detail==1:
        w.change_attributes(background_pixel=0x00ff00)
        w.clear_area()
        d.sync()
"#,
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    std::io::BufReader::new(client.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let source = Source::App(line.trim().parse().unwrap(), client.id(), false);
    let state = Shared::default();
    let other = state.clone();
    let (tx, rx) = mpsc::channel();
    let worker = std::thread::spawn(move || capture(source, rx, &other));
    let mut mouse = Browser::default().pointer(source).bind(tx);
    let wait = |color: &[u8]| {
        (0..150).any(|_| {
            std::thread::sleep(Duration::from_millis(30));
            state
                .lock()
                .unwrap()
                .picture
                .as_ref()
                .is_some_and(|p| &p[..3] == color)
        })
    };
    let red = wait(&[255, 0, 0]);
    mouse.dispatch(
        (WIDTH, HEIGHT),
        (640, 360),
        Input {
            pressed: 1,
            ..Default::default()
        },
    );
    let green = wait(&[0, 255, 0]);
    drop(mouse);
    let result = worker.join().unwrap();
    let _ = client.kill();
    let _ = client.wait();
    assert!(red && green && result.is_ok(), "{red} {green} {result:?}");
}
