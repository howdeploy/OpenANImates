use super::{rig::Rig, App, Resource};
use crate::{
    openani::{
        producer::{context, Session, Status},
        Pose,
    },
    Companion, Target,
};
use eframe::egui;
use glam::Vec3;
use serde_json::{json, Value};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn discover_default_openani() -> Option<crate::openani::Settings> {
    static DISCOVERED: std::sync::OnceLock<Option<crate::openani::Settings>> =
        std::sync::OnceLock::new();
    DISCOVERED
        .get_or_init(|| {
            let mut dirs = Vec::new();
            if let Some(custom_dir) = std::env::var_os("OPENANIMATES_MODELS_DIR").map(std::path::PathBuf::from) {
                dirs.push(custom_dir.join("openani-1"));
                dirs.push(custom_dir);
            }
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    dirs.push(dir.join("models/openani-1"));
                }
            }
            if let Ok(cwd) = std::env::current_dir() {
                dirs.push(cwd.join("models/openani-1"));
            }
            if let Some(data_dir) = dirs::data_local_dir() {
                dirs.push(data_dir.join("OpenANImates/models/openani-1"));
            }
            for dir in dirs {
                let runner = dir.join("run-openani.sh");
                if runner.is_file() {
                    return Some(crate::openani::Settings {
                        program: runner.to_string_lossy().into_owned(),
                        args: vec!["--avatar".into(), "{avatar}".into()],
                        ..Default::default()
                    });
                }
                let script = dir.join("openani_producer.py");
                if script.is_file() {
                    return Some(crate::openani::Settings {
                        program: "python3".into(),
                        args: vec![
                            script.to_string_lossy().into_owned(),
                            "--avatar".into(),
                            "{avatar}".into(),
                        ],
                        ..Default::default()
                    });
                }
            }
            None
        })
        .clone()
}

fn resolve_openani_settings(saved: &crate::openani::Settings) -> Option<crate::openani::Settings> {
    if !saved.program.trim().is_empty() {
        return Some(saved.clone());
    }
    discover_default_openani()
}

impl App {
    fn start_live(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.live.is_some() {
            return Err("Сначала остановите текущий процесс OpenANI-1".into());
        }
        let Some(Resource::Animated(rig)) = &self.mesh else {
            return Err("Выберите GLB или VRM с картой humanoid-костей".into());
        };
        let Some(cfg) = resolve_openani_settings(&self.saved.openani) else {
            return Err("Не найден генератор OpenANI-1".into());
        };
        let wake_ctx = ctx.clone();
        self.live = Some(Session::start_with_wake(
            cfg.for_avatar(&self.loaded_path),
            rig.stream_bones(),
            Some(Arc::new(move || wake_ctx.request_repaint())),
        )?);
        self.live_clock_ms = 0;
        self.live_last_tick = None;
        Ok(())
    }
    pub(super) fn stop_live(&mut self) {
        if let Some(process) = &mut self.live {
            process.stop();
        }
        self.live_last_tick = None;
        if let Some(Resource::Animated(rig)) = &mut self.mesh {
            rig.live_pose = None;
            rig.live_blend = 0.0;
        }
    }
    pub(super) fn tick_live(&mut self, ctx: &egui::Context) {
        let can_auto = self.saved.openani_auto_start && !self.live_user_stopped;
        if !can_auto {
            self.live_start_pending = false;
            self.live_retry_at = None;
        }
        let retry_now = can_auto
            && self.live.is_none()
            && self.live_retry_at.is_some_and(|at| Instant::now() >= at);
        if retry_now {
            self.live_retry_at = None;
        }
        let auto_start = can_auto
            && self.live.is_none()
            && matches!(&self.mesh, Some(Resource::Animated(_)))
            && (std::mem::take(&mut self.live_start_pending)
                || (self.live_retry_at.is_none() && resolve_openani_settings(&self.saved.openani).is_some()));
        if (retry_now || auto_start) && matches!(&self.mesh, Some(Resource::Animated(_))) {
            self.live_error = None;
            if let Err(e) = self.start_live(ctx) {
                self.live_error = Some(e.clone());
                self.notice = e;
                self.live_retry_at = Some(Instant::now() + Duration::from_secs(5));
            }
        }
        let Some(process) = &mut self.live else {
            if let Some(at) = self.live_retry_at {
                ctx.request_repaint_after(at.saturating_duration_since(Instant::now()).max(Duration::from_millis(100)));
            }
            return;
        };
        ctx.request_repaint_after(Duration::from_millis(16));
        let mut next = None;
        match process.status() {
            Status::Ready { latest, .. } if !process.stopping() => {
                // Advance OpenANI-1 on a clamped monotonic microsecond clock (<= 60 ms per UI tick)
                // so losing focus or brief pauses never cause large wall-clock jumps, while
                // sub-millisecond UI repaints never drift or accelerate the animation timeline.
                let now = Instant::now();
                if let Some(prev) = self.live_last_tick.replace(now) {
                    let step_us = now.saturating_duration_since(prev).as_micros().min(60_000) as u64;
                    self.live_clock_ms = self.live_clock_ms.saturating_add(step_us);
                }
                let ms = self.live_clock_ms / 1000;
                if std::mem::take(&mut self.speech.cleared_speech) {
                    process.clear_speech();
                }
                if let Some((gname, dur)) = self.live_pending_gesture.take() {
                    process.send_gesture(gname, ms, dur);
                }
                if let Some(wav) = self.speech.started_speech.take() {
                    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                    let id = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let path = std::env::temp_dir().join(format!(
                        "openani-speech-{}-{id}.wav",
                        std::process::id()
                    ));
                    if std::fs::write(&path, &wav).is_ok() {
                        process.send_speech(ms, path);
                    }
                }
                let Some(Resource::Animated(rig)) = &self.mesh else { return };
                process.sample(
                    ms,
                    sample_context(rig, &self.state, self.contact.map(|v| v.0), &self.saved.openani),
                );
                // Accept freshly received frames even if a diffusion chunk took >500 ms.
                next = latest
                    .filter(|(at, _)| at.elapsed() <= Duration::from_secs(4))
                    .map(|(_, p)| p);
                // Keep the displayed base through a brief inference pause. Contacts keep solving on that pose.
                if next.is_none() {
                    return;
                }
            }
            Status::Finished(result) => {
                let manual_stop = process.stopping();
                if let Err(e) = result {
                    self.live_error = Some(e.clone());
                    self.notice = e;
                }
                self.live = None;
                self.live_last_tick = None;
                if !manual_stop && self.saved.openani_auto_start && !self.live_user_stopped {
                    // Unexpected exit or timeout: automatically reconnect after a short cooldown.
                    self.live_retry_at = Some(Instant::now() + Duration::from_secs(2));
                }
            }
            _ => {}
        }
        if let Some(Resource::Animated(rig)) = &mut self.mesh {
            rig.live_pose = next;
            let want_ws = if rig.live_pose.is_some()
                && self.saved.openani.idle_preset.uses_weight_shift()
            {
                self.saved.openani.idle_amplitude.clamp(0.0, 1.5)
            } else {
                0.0
            };
            rig.live_weight_shift += (want_ws - rig.live_weight_shift) * 0.08;
            if (want_ws - rig.live_weight_shift).abs() < 1e-3 {
                rig.live_weight_shift = want_ws;
            }
        }
    }
    pub(super) fn live_settings(&mut self, ui: &mut egui::Ui) {
        use super::theme;
        let mut enabled = self.saved.openani_auto_start || self.live.is_some();
        let mut changed = theme::toggle(ui, &mut enabled, "OpenANI-1").changed();
        if changed {
            self.saved.openani_auto_start = enabled;
            if enabled {
                self.live_user_stopped = false;
                self.live_start_pending = true;
                self.live_retry_at = None;
                self.live_error = None;
            } else {
                self.live_user_stopped = true;
                self.live_start_pending = false;
                self.live_retry_at = None;
                self.stop_live();
            }
        }
        if let Some(err) = &self.live_error {
            theme::alert(ui, err);
        }
        theme::fold(ui, "Параметры запуска OpenANI-1", |ui| {
            let cfg = &mut self.saved.openani;
            theme::caption(ui, "Программа генератора");
            changed |= theme::field(ui, &mut cfg.program).changed();
            theme::caption(ui, "Аргументы запуска");
            let mut remove = None;
            for (i, arg) in cfg.args.iter_mut().enumerate() {
                if theme::removable(ui, "Убрать аргумент", |ui| { changed |= theme::field(ui, arg).changed(); }) {
                    remove = Some(i);
                }
            }
            if let Some(i) = remove {
                cfg.args.remove(i);
                changed = true;
            }
            if theme::quiet(ui, "+ Добавить аргумент").clicked() {
                cfg.args.push(String::new());
                changed = true;
            }
        });
        if changed {
            self.changed = Some(Instant::now());
        }
    }

    pub(super) fn live_behavior_settings(&mut self, ui: &mut egui::Ui) {
        use super::theme;
        use crate::openani::IdlePreset;

        let mut changed = false;
        let non_default = self.saved.openani.idle_preset != IdlePreset::default()
            || (self.saved.openani.idle_amplitude - 1.0).abs() > 0.01
            || (self.saved.openani.idle_smoothing - 0.50).abs() > 0.01;
        if theme::card_title_action(
            ui,
            "Поведение в покое (OpenANI-1)",
            non_default.then_some("Сбросить"),
        ) {
            self.saved.openani.idle_preset = IdlePreset::default();
            self.saved.openani.idle_amplitude = 1.0;
            self.saved.openani.idle_smoothing = 0.50;
            changed = true;
        }
        theme::card(ui, |ui| {
            let mut enabled = self.saved.openani_auto_start || self.live.is_some();
            if theme::toggle(ui, &mut enabled, "Включить OpenANI-1").changed() {
                self.saved.openani_auto_start = enabled;
                if enabled {
                    self.live_user_stopped = false;
                    self.live_start_pending = true;
                    self.live_retry_at = None;
                    self.live_error = None;
                } else {
                    self.live_user_stopped = true;
                    self.live_start_pending = false;
                    self.live_retry_at = None;
                    self.stop_live();
                }
                changed = true;
            }
            if let Some(err) = &self.live_error {
                theme::alert(ui, err);
            }
            theme::rule(ui);
            let items = [
                (IdlePreset::Calm, "Спокойный", true, ""),
                (IdlePreset::Lively, "Живой", true, ""),
                (IdlePreset::WeightShift, "С переносом веса", true, ""),
            ];
            if theme::segmented_modes(
                ui,
                "openani_idle_preset",
                &mut self.saved.openani.idle_preset,
                &items,
            ) {
                changed = true;
            }
            let desc = match self.saved.openani.idle_preset {
                IdlePreset::Calm => {
                    "Едва заметное движение корпуса, головы и рук — базовая тихая стойка."
                }
                IdlePreset::Lively => {
                    "Голова и корпус двигаются заметнее, плечи свободнее, кисти остаются спокойными."
                }
                IdlePreset::WeightShift => {
                    "Мягкое смещение таза к опорной ноге и сгиб свободного колена с фиксацией стоп + живой верх тела."
                }
            };
            theme::note(ui, desc);
            theme::rule(ui);
            let amp_lbl = format!("{:.0}%", self.saved.openani.idle_amplitude * 100.0);
            if theme::slider(
                ui,
                "Амплитуда движения",
                &mut self.saved.openani.idle_amplitude,
                0.0..=2.0,
                &amp_lbl,
            )
            .changed()
            {
                changed = true;
            }
            theme::rule(ui);
            let smooth_lbl = format!("{:.0}%", self.saved.openani.idle_smoothing * 100.0);
            if theme::slider(
                ui,
                "Сглаживание",
                &mut self.saved.openani.idle_smoothing,
                0.0..=1.0,
                &smooth_lbl,
            )
            .changed()
            {
                changed = true;
            }
            theme::rule(ui);
            theme::fold(ui, "Параметры запуска OpenANI-1", |ui| {
                let cfg = &mut self.saved.openani;
                theme::caption(ui, "Программа генератора");
                changed |= theme::field(ui, &mut cfg.program).changed();
                theme::caption(ui, "Аргументы запуска");
                let mut remove = None;
                for (i, arg) in cfg.args.iter_mut().enumerate() {
                    if theme::removable(ui, "Убрать аргумент", |ui| {
                        changed |= theme::field(ui, arg).changed();
                    }) {
                        remove = Some(i);
                    }
                }
                if let Some(i) = remove {
                    cfg.args.remove(i);
                    changed = true;
                }
                if theme::quiet(ui, "+ Добавить аргумент").clicked() {
                    cfg.args.push(String::new());
                    changed = true;
                }
            });
        });

        if changed {
            self.changed = Some(Instant::now());
            ui.ctx().request_repaint();
        }
    }
}
fn sample_context(
    rig: &Rig,
    state: &Companion,
    held: Option<Target>,
    openani: &crate::openani::Settings,
) -> Value {
    let mut sample = context(state, held);
    sample["garment"] = json!(rig.garment(state));
    sample["standing_arms"] = json!(rig.standing);
    sample["idle"] = openani.idle_wire();
    sample
}

fn wait(
    session: &Session,
    wanted: Option<u64>,
    limit: Duration,
) -> Result<Option<Arc<Pose>>, String> {
    let end = Instant::now() + limit;
    loop {
        match session.status() {
            Status::Ready { latest, .. } => {
                if wanted.is_none() {
                    return Ok(None);
                }
                if let Some((_, p)) = latest.filter(|(_, p)| Some(p.time_ms) == wanted) {
                    return Ok(Some(p));
                }
            }
            Status::Finished(Err(e)) => return Err(e),
            Status::Finished(Ok(())) => return Err("Процесс OpenANI-1 завершился".into()),
            Status::Starting => {}
        }
        if Instant::now() >= end {
            return Err("Истекло время диагностического кадра OpenANI-1".into());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
const USAGE:&str="probe-openani MODEL --profile AGENT.json --times-ms 0,250,500 [--hold left-hand X Y Z] [--dance] [--baseline]";
pub fn probe_openani(args: &[String]) -> Result<Value, String> {
    let [model, mut_args @ ..] = args else {
        return Err(USAGE.into());
    };
    let mut args = mut_args;
    let mut profile = None;
    let mut times = vec![0, 250, 500];
    let mut reach = None;
    let mut dance = false;
    let mut baseline = false;
    while !args.is_empty() {
        match args {
            [k, v, tail @ ..] if k == "--profile" => {
                profile = Some(Path::new(v));
                args = tail;
            }
            [k, v, tail @ ..] if k == "--times-ms" => {
                times = v
                    .split(',')
                    .map(|s| s.parse::<u64>().map_err(|_| USAGE))
                    .collect::<Result<_, _>>()?;
                if times.len() > 128
                    || times.windows(2).any(|w| w[0] >= w[1])
                    || times.last().is_none_or(|t| *t > 86_400_000)
                {
                    return Err(USAGE.into());
                }
                args = tail;
            }
            [k, t, x, y, z, tail @ ..] if k == "--hold" => {
                let limb = match t.as_str() {
                    "left-hand" => Target::LeftHand,
                    "right-hand" => Target::RightHand,
                    "left-foot" => Target::LeftFoot,
                    "right-foot" => Target::RightFoot,
                    _ => return Err(USAGE.into()),
                };
                let number = |s: &str| s.parse::<f32>().ok().filter(|n| n.is_finite()).ok_or(USAGE);
                reach = Some((limb, Vec3::new(number(x)?, number(y)?, number(z)?)));
                args = tail;
            }
            [k, tail @ ..] if k == "--baseline" => {
                baseline = true;
                args = tail;
            }
            [k, tail @ ..] if k == "--dance" => {
                dance = true;
                args = tail;
            }
            _ => return Err(USAGE.into()),
        }
    }
    if !baseline && profile.is_none() {
        return Err(USAGE.into());
    }
    let p = profile
        .map(crate::profile::Profile::load)
        .transpose()?
        .unwrap_or_default();
    let mut state = Companion::default();
    p.apply(&mut state, &mut Default::default());
    let path = Path::new(model);
    let mut rig = Rig::open(path)?;
    let bones = rig.stream_bones();
    if dance {
        state.dance()?;
    }
    if let Some((t, _)) = reach {
        state.press(t)?;
    }
    let clip = (dance && !rig.clips.is_empty()).then_some(0);
    let snapshot = |rig: &Rig, s: &Companion, t: u64| -> Result<Value, String> {
        let mut report = rig.report(path, clip, t, reach, s)?;
        Ok(
            json!({"time_ms":t,"received_rotations":rig.live_pose.as_ref().map(|p|&p.rotations),
            "geometry_fnv64":report["geometry_fnv64"].take(),"pose_metrics":report["pose_metrics"].take(),"anchors":report["anchors"].take(),"state":context(s,reach.map(|v|v.0))}),
        )
    };
    let mut session = if baseline {
        None
    } else {
        Some(Session::start(p.openani.for_avatar(model), bones.clone())?)
    };
    let result = (|| {
        if let Some(s) = &session {
            wait(s, None, Duration::from_secs(65))?;
        }
        let mut frames = vec![];
        for &time in &times {
            state.advance(time - state.now());
            if let Some(s) = &mut session {
                s.sample(
                    time,
                    sample_context(&rig, &state, reach.map(|v| v.0), &crate::openani::Settings::default()),
                );
                rig.live_pose = wait(s, Some(time), Duration::from_secs(3))?;
            }
            frames.push(snapshot(&rig, &state, time)?);
        }
        Ok::<_, String>(frames)
    })();
    if let Some(s) = &mut session {
        s.finish();
    }
    rig.live_pose = None;
    Ok(
        json!({"version":1,"bones":bones,"frames":result?,"after_stop":snapshot(&rig,&state,state.now())?}),
    )
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn openani_transport_keeps_latest_and_reaps_on_stop_and_error() {
        let dir = tempfile::tempdir().unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/openani_peer.py");
        for mode in ["ok", "wrong", "hang"] {
            let log = dir.path().join(mode);
            let cfg = crate::openani::Settings {
                program: "python3".into(),
                args: vec![
                    fixture.display().to_string(),
                    log.display().to_string(),
                    mode.into(),
                ],
                ..Default::default()
            };
            let mut s = Session::start(cfg, vec!["leftUpperArm".into()]).unwrap();
            let limit = Duration::from_secs(3);
            wait(&s, None, limit).unwrap();
            let state = context(&Companion::default(), None);
            s.sample(0, state.clone());
            let deadline = Instant::now() + limit;
            while !log.exists() {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(2));
            }
            match mode {
                "ok" => {
                    for time in 1..=100 {
                        s.sample(time, state.clone());
                    }
                    assert_eq!(
                        wait(&s, Some(100), limit).unwrap().unwrap().rotations.len(),
                        1
                    );
                }
                "wrong" => assert!(wait(&s, Some(0), limit).is_err()),
                _ => {}
            }
            let before = Instant::now();
            s.finish();
            assert!(before.elapsed() < Duration::from_secs(2));
            assert!(matches!(s.status(), Status::Finished(_)));
            if mode == "ok" {
                assert_eq!(
                    std::fs::read_to_string(log).unwrap(),
                    "0\n100\nstop\nexit\n"
                );
            }
        }
    }
}
