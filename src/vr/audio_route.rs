//! Application-only output routing. OpenXR owns the lifetime, audio workers
//! reopen their own streams. No Windows defaults or capture devices are changed.
use cpal::traits::{DeviceTrait, HostTrait};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    RwLock,
};
#[path="app_output.rs"]
mod app_output;
#[path="browser_audio.rs"]
mod browser_audio;
pub(in crate::ui) use browser_audio::ApplicationAudio;
#[path = "audio_mirror.rs"]
mod audio_mirror;
pub(super) use audio_mirror::Mirror;
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Mode {
    #[default]
    Headset,
    Both,
    Pc,
}
#[derive(Default, PartialEq)]
struct Route {
    headset: Option<String>,
    mode: Mode,
}
static OUTPUT: RwLock<Route> = RwLock::new(Route {
    headset: None,
    mode: Mode::Headset,
});
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub(super) fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}
pub(super) fn name() -> Option<String> {
    let r = OUTPUT.read().unwrap();
    if r.mode == Mode::Pc {
        None
    } else {
        r.headset.clone()
    }
}
fn publish(next: Route) {
    let mut current = OUTPUT.write().unwrap();
    if *current != next {
        *current = next;
        GENERATION.fetch_add(1, Ordering::Release);
    }
}
fn select(names: &[String], runtime: &str, requested: Option<&str>) -> Option<String> {
    let exact = |needle: &str| {
        names
            .iter()
            .find(|n| n.eq_ignore_ascii_case(needle))
            .cloned()
    };
    if let Some(value) = requested.filter(|v| !v.is_empty()) {
        return exact(value);
    }
    let find = |needle: &str| {
        names
            .iter()
            .find(|n| n.to_ascii_lowercase().contains(needle))
            .cloned()
    };
    let runtime = runtime.to_ascii_lowercase();
    let oculus = || find("oculus virtual audio").or_else(|| find("meta quest"));
    let steam = || find("steam streaming speakers");
    let virtual_desktop = || find("virtual desktop audio");
    if runtime.contains("oculus") || runtime.contains("meta quest") {
        return oculus();
    }
    if runtime.contains("steam") {
        return steam().or_else(virtual_desktop).or_else(oculus);
    }
    virtual_desktop().or_else(oculus).or_else(steam)
}

pub(super) fn set_mode(mode: Mode) {
    let mut r = OUTPUT.write().unwrap();
    if r.mode != mode {
        r.mode = mode;
        GENERATION.fetch_add(1, Ordering::Release);
    }
}
pub(super) fn headset() -> Option<String> {
    OUTPUT.read().unwrap().headset.clone()
}
pub(super) struct Session;
impl Session {
    pub(super) fn start(runtime: &str, mode: Mode) -> Self {
        let names: Vec<_> = cpal::default_host()
            .output_devices()
            .into_iter()
            .flatten()
            .filter_map(|d| d.name().ok())
            .collect();
        let requested = std::env::var("OPENANIMATES_VR_OUTPUT").ok();
        let target = select(&names, runtime, requested.as_deref());
        eprintln!(
            "OpenXR audio: {}",
            target
                .as_deref()
                .unwrap_or("no matching headset, using default output")
        );
        publish(Route {
            headset: target,
            mode,
        });
        Self
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        publish(Route::default())
    }
}
pub(super) fn device() -> Option<cpal::Device> {
    let host = cpal::default_host();
    if let Some(target) = name() {
        if let Some(d) = host.output_devices().ok().and_then(|mut ds| {
            ds.find(|d| {
                d.name().ok().as_ref() == Some(&target) && d.default_output_config().is_ok()
            })
        }) {
            return Some(d);
        }
        eprintln!("OpenXR audio: {target} unavailable, using default output");
    }
    host.default_output_device()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefer_runtime_and_honor_override() {
        let names = [
            "Speakers",
            "Steam Streaming Microphone",
            "Steam Streaming Speakers",
            "Наушники (Oculus Virtual Audio Device)",
            "Virtual Desktop Audio",
        ]
        .map(String::from);
        for (rt, i) in [("Oculus", 3), ("SteamVR", 2), ("VDXR", 4)] {
            assert_eq!(select(&names, rt, None), Some(names[i].clone()));
        }
        assert_eq!(
            select(&names, "SteamVR", Some(&names[3])),
            Some(names[3].clone())
        );
        assert_eq!(select(&names[..2], "SteamVR", None), None);
    }
    #[test]
    #[ignore = "requires local Quest audio endpoint"]
    fn vr_local_output() {
        let before = cpal::default_host()
            .default_output_device()
            .unwrap()
            .name()
            .unwrap();
        let session = Session::start("Oculus", Mode::Headset);
        let d = device().unwrap();
        assert!(d.name().unwrap().contains("Oculus"));
        use cpal::traits::StreamTrait;
        let config = d.default_output_config().unwrap();
        let s = d
            .build_output_stream(
                &config.config(),
                |samples: &mut [f32], _| samples.fill(0.),
                |e| panic!("{e}"),
                None,
            )
            .unwrap();
        s.play().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
        drop(s);
        set_mode(Mode::Both);
        let mirror = Mirror::new(&d, 48000);
        assert_eq!(mirror.is_some(), d.name().unwrap() != before);
        if let Some(m) = mirror {
            for _ in 0..15 {
                m.send(&[0f32; 960], 2);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        set_mode(Mode::Pc);
        assert_eq!(device().unwrap().name().unwrap(), before);
        set_mode(Mode::Headset);
        assert_eq!(device().unwrap().name().unwrap(), d.name().unwrap());
        drop(session);
        assert_eq!(device().unwrap().name().unwrap(), before);
    }
}
