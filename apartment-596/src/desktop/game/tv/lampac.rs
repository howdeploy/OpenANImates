//! Optional, machine-local Lampac. Only the TV button can start the configured container.
use super::{Command, Shared, tr};
use std::io::Read;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    url: String,
    container: Option<String>,
}

fn source() -> Result<Source, String> {
    let web = || Source { url: "https://lampa.app/".into(), container: None };
    if let Ok(url) = std::env::var("OPENANIMATES_LAMPA_URL") {
        return Ok(Source { url, container: None });
    }
    let Some(dir) = dirs::config_dir() else { return Ok(web()) };
    let file = match std::fs::File::open(dir.join("OpenANImates/lampa.json")) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(web()),
        Err(e) => return Err(format!("lampa.json · {e}")),
    };
    serde_json::from_reader(file.take(8193)).map_err(|e| format!("lampa.json · {e}"))
}

fn connected(rx: &Receiver<Command>, gain: &mut u8) -> bool {
    loop {
        match rx.try_recv() {
            Ok(Command::Volume(value)) => *gain = value,
            Ok(_) => (), // No remote input until the first frame.
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

pub(super) fn prepare(state: &Shared, rx: &Receiver<Command>, gain: &mut u8)
    -> Result<Option<reqwest::Url>, String>
{
    let source = source()?;
    let invalid = tr("Проверь адрес и имя контейнера Lampa", "Check the Lampa URL and container name");
    let url = reqwest::Url::parse(&source.url).map_err(|_| invalid)?;
    let host = url.host_str().ok_or(invalid)?;
    let local = host == "localhost" || match host.trim_matches(['[', ']']).parse() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private(),
        Ok(std::net::IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unique_local(),
        Err(_) => false,
    };
    if !(url.scheme() == "https" || (local && url.scheme() == "http"))
        || !url.username().is_empty() || url.password().is_some() || source.url.len() > 4096
    {
        return Err(invalid.into());
    }
    let Some(name) = source.container else { return Ok(Some(url)) };
    if !local || name.len() > 128 || !name.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !name.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    {
        return Err(invalid.into());
    }

    // Already on room-tv. Do not block the render loop, pull images or change login services.
    let progress = |label: &str| state.lock().unwrap().message = Some(label.into());
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_millis(1200)).build().map_err(|e| e.to_string())?;
        let probe = || client.get(url.clone()).send();
        progress(tr("Проверяю Lampac…", "Checking Lampac…"));
        let mut response = probe().await;
        if !connected(rx, gain) { return Ok(None); }
        if response.is_err() {
            progress(tr("Запускаю Lampac…", "Starting Lampac…"));
            let mut start = tokio::process::Command::new("docker");
            start.args(["start", &name]).kill_on_drop(true);
            #[cfg(windows)]
            start.creation_flags(0x08000000);
            let result = tokio::time::timeout(Duration::from_secs(12), start.output()).await;
            if !matches!(result, Ok(Ok(out)) if out.status.success()) {
                return Err(tr("Lampac не запущен. Проверь Docker и контейнер в lampa.json",
                              "Lampac failed to start. Check Docker and the container in lampa.json").into());
            }
        }
        let deadline = Instant::now() + Duration::from_secs(20);
        while !matches!(&response, Ok(r) if r.status().is_success() || r.status().is_redirection()) {
            if !connected(rx, gain) { return Ok(None); }
            if Instant::now() >= deadline {
                let reason = tr("Lampac не отвечает по адресу из lampa.json", "Lampac unavailable at the URL in lampa.json");
                return Err(match response {
                    Ok(r) => format!("{reason} · HTTP {}", r.status().as_u16()),
                    Err(_) => reason.into(),
                });
            }
            progress(tr("Жду ответа Lampac…", "Waiting for Lampac…"));
            tokio::time::sleep(Duration::from_millis(450)).await;
            response = probe().await;
        }
        Ok(connected(rx, gain).then_some(url))
    })
}
