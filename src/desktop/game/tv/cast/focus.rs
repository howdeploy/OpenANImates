//! The game keeps Windows focus. Only a selected TV window can request page focus.
use super::super::Window;
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(in crate::ui::game::tv::cast) struct Page {
    viewport: Arc<std::sync::Mutex<[f64; 6]>>,
    tx: mpsc::Sender<serde_json::Value>,
    last_input: Arc<AtomicU32>,
}
impl Page {
    pub(in crate::ui::game::tv::cast) fn geometry(&self) -> Arc<std::sync::Mutex<[f64; 6]>> {
        self.viewport.clone()
    }
    pub(in crate::ui::game::tv::cast) fn feedback(&self) -> u32 {
        self.last_input.load(Ordering::Acquire)
    }
    pub(in crate::ui::game::tv::cast) fn fullscreen(&self) {
        let _ = self.tx.send(serde_json::json!({"fullscreen":true}));
    }
    pub(in crate::ui::game::tv::cast) fn position(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Option<(f64, f64)> {
        let [width, height, ..] = *self.viewport.lock().ok()?;
        if width <= 0. || height <= 0. || w <= 0 || h <= 0 {
            return None;
        }
        let scale = width / f64::from(w);
        let y = height - f64::from(h - y) * scale;
        (y >= 0. && y < height).then_some((f64::from(x) * scale, y))
    }
    pub(in crate::ui::game::tv::cast) fn send(
        &self,
        x: f64,
        y: f64,
        pressed: usize,
        held: usize,
        wheel: i16,
    ) {
        let _ = self
            .tx
            .send(serde_json::json!([x, y, pressed, held, wheel]));
    }
}
pub(in crate::ui::game::tv::cast) struct Host {
    #[cfg(test)]
    pub(in crate::ui::game::tv::cast) releases: Arc<AtomicU32>,
    child: Child,
    pid: Arc<AtomicU32>,
    pub(in crate::ui::game::tv::cast) page: Page,
    last: Option<Instant>,
    active: bool,
}
impl Host {
    pub(super) fn spawn(cmd: &Command) -> Result<Self, String> {
        let helper = format!(
            "const testPlayer={};\n{}\n{}",
            cfg!(test),
            include_str!("player.cjs"),
            include_str!("focus.cjs")
        );
        let mut child = Command::new(crate::ui::game::tv::lampa::executable())
            .env("ELECTRON_RUN_AS_NODE", "1")
            .env_remove("NODE_OPTIONS")
            .args(["-e", helper.as_str(), "--"])
            .arg(cmd.get_program())
            .args(cmd.get_args())
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let pid = Arc::new(AtomicU32::new(0));
        let out = pid.clone();
        let stdout = child.stdout.take().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let (tx, rx) = mpsc::channel();
        let page = Page {
            tx,
            viewport: Default::default(),
            last_input: Default::default(),
        };
        let viewport = page.viewport.clone();
        let feedback = page.last_input.clone();
        #[cfg(test)]
        let releases = Arc::new(AtomicU32::new(0));
        #[cfg(test)]
        let released = releases.clone();
        std::thread::Builder::new()
            .name("tv-page-focus".into())
            .spawn(move || {
                let mut line = String::new();
                let mut stdout = BufReader::new(stdout);
                if stdout.read_line(&mut line).is_err() {
                    return;
                }
                let Ok(id) = line.trim().parse::<u32>() else {
                    return;
                };
                out.store(id, Ordering::Release);
                std::thread::spawn(move || {
                    for line in stdout.lines().map_while(Result::ok) {
                        #[cfg(test)]
                        if line == "released" {
                            released.fetch_add(1, Ordering::Release);
                        }
                        let code = match line.as_str() {
                            "left" => 1,
                            "right" => 2,
                            "wheel" => 3,
                            "keyf" => 4,
                            "input-error" => 5,
                            "expanded" => 6,
                            "restored" => 7,
                            _ => 0,
                        };
                        if code != 0 {
                            feedback.store(code, Ordering::Release);
                            continue;
                        }
                        if let Ok(size) = serde_json::from_str::<[f64; 6]>(&line) {
                            *viewport.lock().unwrap() = size;
                        }
                    }
                    *viewport.lock().unwrap() = [0.; 6];
                });
                // Merge only consecutive hover samples. Preserve every button,
                // wheel, key and focus transition, including a same-frame click.
                let mut held = 0;
                while let Ok(first) = rx.recv() {
                    let mut msg = first;
                    let mut packet = Vec::new();
                    for index in 0..64 {
                        let next = if index == 63 {
                            None
                        } else {
                            rx.try_recv().ok()
                        };
                        let movement = |m: &serde_json::Value| {
                            m.is_array() && m[2] == 0 && m[3] == held && m[4] == 0
                        };
                        if !(movement(&msg) && next.as_ref().is_some_and(movement)) {
                            if let Some(bits) = msg[3].as_u64() {
                                held = bits;
                            }
                            writeln!(packet, "{msg}").unwrap();
                        }
                        let Some(value) = next else { break };
                        msg = value;
                    }
                    if stdin.write_all(&packet).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            #[cfg(test)]
            releases,
            child,
            pid,
            page,
            last: None,
            active: false,
        })
    }
    pub(in crate::ui::game::tv::cast) fn id(&self) -> u32 {
        self.pid.load(Ordering::Acquire)
    }
    pub(in crate::ui::game::tv::cast) fn try_wait(
        &mut self,
    ) -> std::io::Result<Option<std::process::ExitStatus>> {
        self.child.try_wait()
    }
    pub(in crate::ui::game::tv::cast) fn update(&mut self, win: Option<Window>) {
        if win.is_none() && !self.active {
            return;
        }
        if win.is_some()
            && self
                .last
                .is_some_and(|t| t.elapsed() < Duration::from_millis(350))
        {
            return;
        }
        let title = win
            .filter(|w| w.process_id().ok() == Some(self.id()) && w.is_valid())
            .and_then(|w| w.title().ok())
            .unwrap_or_default();
        let active = !title.is_empty();
        if self.page.tx.send(serde_json::Value::String(title)).is_ok() {
            self.active = active;
            self.last = Some(Instant::now());
        }
    }
}
