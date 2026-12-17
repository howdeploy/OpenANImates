//! Capture only the explicitly selected window's process tree. No system mix or microphone.
use super::{app_output, generation, Mirror, Mode, OUTPUT};
use cpal::traits::{DeviceTrait, HostTrait};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};
use wasapi::{AudioClient, Direction, SampleType, StreamMode, WaveFormat};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn capture(pid: u32, mut on_samples: impl FnMut(&mut [f32]) -> bool) -> Result<()> {
    let format = WaveFormat::new(32, 32, SampleType::Float, 48000, 2, None);
    let mut audio = AudioClient::new_application_loopback_client(pid, true)?;
    audio.initialize_client(
        &format,
        Direction::Capture,
        StreamMode::EventsShared {
            autoconvert: true,
            buffer_duration_hns: 0,
        },
        None,
    )?;
    let ready = audio.set_get_eventhandle()?;
    let reader = audio.get_audiocaptureclient()?;
    let mut data = vec![0u8; 8192 * 8];
    let mut samples = vec![0f32; 8192 * 2];
    audio.start_stream()?;
    loop {
        let _ = ready.wait_for_event(40);
        let frames = reader.get_next_packet_size()?.unwrap_or(0) as usize;
        if frames > data.len() / 8 {
            return Err("unexpected audio packet size".into());
        }
        let mut len = 0;
        if frames > 0 {
            let (n, info) = reader.read_from_device(&mut data)?;
            len = n as usize * 2;
            if info.flags.silent {
                samples[..len].fill(0.);
            } else {
                for (s, b) in samples[..len].iter_mut().zip(data.chunks_exact(4)) {
                    *s = f32::from_le_bytes(b.try_into().unwrap());
                }
            }
        }
        if !on_samples(&mut samples[..len]) {
            break;
        }
    }
    audio.stop_stream()?;
    Ok(())
}

pub(in crate::ui) struct ApplicationAudio {
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl ApplicationAudio {
    pub(in crate::ui) fn start(window: windows_capture::window::Window, pid: u32) -> Option<Self> {
        if pid == std::process::id() || pid == 0 {
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let worker = thread::Builder::new()
            .name("TV application sound".into())
            .spawn(move || {
                if wasapi::initialize_mta().is_err() {
                    return;
                }
                let running =
                    || !flag.load(Ordering::Acquire) && window.process_id().ok() == Some(pid);
                while running() {
                    let version = generation();
                    let (mode, name) = {
                        let route = OUTPUT.read().unwrap();
                        (route.mode, route.headset.clone())
                    };
                    let active = || running() && version == generation();
                    if let Err(e) = route(pid, mode, name, active) {
                        eprintln!("TV application audio: {e}");
                        for _ in 0..50 {
                            if !active() {
                                break;
                            }
                            thread::sleep(Duration::from_millis(40));
                        }
                    }
                }
                unsafe {
                    wasapi::deinitialize();
                }
            })
            .ok()?;
        Some(Self {
            stop,
            worker: Some(worker),
        })
    }
}
impl Drop for ApplicationAudio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn route(pid: u32, mode: Mode, name: Option<String>, active: impl Fn() -> bool) -> Result<()> {
    let host = cpal::default_host();
    let default = host.default_output_device().and_then(|d| d.name().ok());
    let headset = name.filter(|n| mode != Mode::Pc && Some(n) != default.as_ref());
    let mut guard = None;
    if let Some(name) = headset {
        match mode {
            Mode::Headset => {
                while active() {
                    if let Some(owner) = app_output::session_pid(pid)? {
                        if !active() {
                            return Ok(());
                        }
                        guard = Some(app_output::Override::apply(owner, &name)?);
                        eprintln!("TV application audio: headset {name}");
                        break;
                    }
                    for _ in 0..20 {
                        if !active() {
                            return Ok(());
                        }
                        thread::sleep(Duration::from_millis(40));
                    }
                }
            }
            Mode::Both => {
                let device = host
                    .output_devices()?
                    .find(|d| d.name().ok().as_ref() == Some(&name))
                    .ok_or("missing VR output")?;
                let output = Mirror::to_device(device, 48000).ok_or("cannot open mirror")?;
                eprintln!("TV application audio: PC + {name}");
                return capture(pid, |s| {
                    if !active() {
                        return false;
                    }
                    output.send(s, 2);
                    true
                });
            }
            Mode::Pc => {}
        }
    }
    while active() {
        thread::sleep(Duration::from_millis(40));
    }
    drop(guard);
    Ok(())
}

#[test]
#[ignore = "Requires separate PC and Oculus outputs and local Electron. Uses only a temporary offline test window."]
fn chromium_audio_routes() {
    use super::{headset, set_mode, Session};
    use std::{fs, process::Command, time::Instant};
    use windows_capture::window::Window;
    wasapi::initialize_mta().ok().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("audio.cjs");
    fs::write(&script,r#"
const {app,BrowserWindow}=require('electron'),fs=require('fs'),path=require('path');
app.setPath('userData',__dirname);
app.commandLine.appendSwitch('autoplay-policy','no-user-gesture-required');
let w;
setTimeout(()=>app.quit(),20000);
app.whenReady().then(async()=>{
w=new BrowserWindow({show:false,webPreferences:{backgroundThrottling:false}});
await w.loadURL('data:text/html,test');
await w.webContents.executeJavaScript('const a=new AudioContext(),o=a.createOscillator(),g=a.createGain();g.gain.value=0.00015;o.connect(g);g.connect(a.destination);o.start();true');
fs.writeFileSync(path.join(__dirname,'hwnd'),String(w.getNativeWindowHandle().readBigUInt64LE()));
setInterval(()=>{if(fs.existsSync(path.join(__dirname,'done')))app.quit()},100);
});
"#).unwrap();
    let mut child = Command::new("target/room-dev/electron/electron.exe")
        .arg(script)
        .spawn()
        .unwrap();
    let wait = |check: &dyn Fn() -> bool| {
        let start = Instant::now();
        while !check() {
            assert!(
                start.elapsed() < Duration::from_secs(4),
                "session transition timed out"
            );
            thread::sleep(Duration::from_millis(80));
        }
    };
    let pid = child.id();
    wait(&|| dir.path().join("hwnd").exists() && app_output::session_pid(pid).unwrap().is_some());
    let owner = app_output::session_pid(pid).unwrap().unwrap();
    let h = fs::read_to_string(dir.path().join("hwnd"))
        .unwrap()
        .parse::<isize>()
        .unwrap();
    let w = Window::from_raw_hwnd(h as _);
    assert_eq!(w.process_id().unwrap(), pid);
    let vr = Session::start("Oculus", Mode::Headset);
    let devices = wasapi::DeviceEnumerator::new()
        .unwrap()
        .get_device_collection(Direction::Render)
        .unwrap();
    let device = (0..devices.get_nbr_devices().unwrap())
        .filter_map(|i| devices.get_device_at_index(i).ok())
        .find(|d| d.get_friendlyname().ok() == headset())
        .unwrap();
    let on_headset = |pid| {
        let sessions = device
            .get_iaudiosessionmanager()
            .unwrap()
            .get_audiosessionenumerator()
            .unwrap();
        (0..sessions.get_count().unwrap())
            .filter_map(|i| sessions.get_session(i).ok())
            .any(|s| {
                s.get_process_id().ok() == Some(pid)
                    && matches!(s.get_state(), Ok(wasapi::SessionState::Active))
            })
    };
    let stream = ApplicationAudio::start(w, pid).unwrap();
    wait(&|| on_headset(owner));
    set_mode(Mode::Both);
    wait(&|| {
        app_output::session_pid(pid).unwrap() == Some(owner) && on_headset(std::process::id())
    });
    let start = Instant::now();
    let mut peak = 0f32;
    capture(pid, |s| {
        for x in s {
            peak = peak.max(x.abs());
        }
        start.elapsed() < Duration::from_millis(600)
    })
    .unwrap();
    assert!(peak > 0.000001, "missing audio in process loopback");
    set_mode(Mode::Pc);
    wait(&|| !on_headset(std::process::id()) && !on_headset(owner));
    set_mode(Mode::Headset);
    wait(&|| on_headset(owner));
    drop(stream);
    wait(&|| app_output::session_pid(pid).unwrap() == Some(owner));
    drop(vr);
    fs::write(dir.path().join("done"), "").unwrap();
    child.wait().unwrap();
    unsafe {
        wasapi::deinitialize();
    }
}
