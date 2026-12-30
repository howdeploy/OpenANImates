//! GHOSTMETAL API defaults, private key storage, and OAuth Device Authorization Flow.
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;

pub const PUBLIC_BASE: &str = "https://ghostmetal.io";
pub const API_BASE: &str = "https://api.ghostmetal.io/v1";
pub const CHAT_ENDPOINT: &str = "https://api.ghostmetal.io/v1/chat/completions";
pub const DEFAULT_MODEL: &str = "deepseek-4.1";
pub const DEVICE_CLIENT: &str = "openanimates";
pub const REF_CODE: &str = "OPENANIMATES";
pub const REF_URL: &str = "https://ghostmetal.io/?ref=OPENANIMATES";
pub const CREDITS_URL: &str = "https://ghostmetal.io/credits?ref=OPENANIMATES";

pub fn api_base() -> String {
    std::env::var("OPENANIMATES_GHOSTMETAL_API")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| API_BASE.to_owned())
}

pub fn is_ghostmetal_url(url: &str) -> bool {
    let trimmed = url.trim().trim_end_matches('/');
    if let Ok(custom) = std::env::var("OPENANIMATES_GHOSTMETAL_API") {
        let custom = custom.trim().trim_end_matches('/');
        if !custom.is_empty() && trimmed.starts_with(custom) {
            return true;
        }
    }
    let Ok(parsed) = reqwest::Url::parse(trimmed) else {
        return false;
    };
    matches!(
        parsed.host_str().map(|h| h.to_ascii_lowercase()).as_deref(),
        Some("api.ghostmetal.io" | "ghostmetal.io")
    )
}

fn key_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("OpenANImates").join("ghostmetal.key"))
}

pub fn load_saved_key() -> Option<String> {
    let path = key_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

pub fn save_key(api_key: &str) -> Result<(), String> {
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return clear_saved_key();
    }
    let path = key_path().ok_or("Не удалось определить каталог локальных данных")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, trimmed).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn clear_saved_key() -> Result<(), String> {
    let Some(path) = key_path() else {
        return Ok(());
    };
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(0x08000000)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "android")]
    {
        let _ = url;
    }
}

#[derive(Clone, Debug)]
pub enum DeviceStatus {
    Starting,
    Waiting { user_code: String, url: String },
    Connected { api_key: String, email: String },
    Error(String),
}

#[derive(Deserialize)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri_complete: String,
    #[serde(default = "default_interval")]
    interval: u64,
    #[serde(default = "default_expires")]
    expires_in: u64,
}

fn default_interval() -> u64 {
    5
}
fn default_expires() -> u64 {
    1800
}

#[derive(Deserialize)]
struct DeviceTokenSuccess {
    api_key: String,
    #[serde(default)]
    email: String,
}

#[derive(Deserialize)]
struct DeviceTokenError {
    #[serde(default)]
    error: String,
    #[serde(default)]
    error_description: String,
    #[serde(default)]
    interval: Option<u64>,
}

pub struct DeviceFlow {
    status: Arc<Mutex<DeviceStatus>>,
    cancel: Option<oneshot::Sender<()>>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl DeviceFlow {
    pub fn start() -> Result<Self, String> {
        let (tx, rx) = oneshot::channel();
        let status = Arc::new(Mutex::new(DeviceStatus::Starting));
        let shared = status.clone();
        let worker = std::thread::Builder::new()
            .name("ghostmetal-connect".into())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        *shared.lock().unwrap() = DeviceStatus::Error(e.to_string());
                        return;
                    }
                };
                rt.block_on(run_device_flow(shared, rx));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            status,
            cancel: Some(tx),
            worker: Some(worker),
        })
    }

    pub fn status(&self) -> DeviceStatus {
        self.status.lock().unwrap().clone()
    }

    pub fn cancel(&mut self) {
        if let Some(tx) = self.cancel.take() {
            let _ = tx.send(());
        }
    }
}

impl Drop for DeviceFlow {
    fn drop(&mut self) {
        self.cancel();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

async fn run_device_flow(status: Arc<Mutex<DeviceStatus>>, mut cancel: oneshot::Receiver<()>) {
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            *status.lock().unwrap() = DeviceStatus::Error(e.to_string());
            return;
        }
    };

    let base = api_base();
    let code_url = format!("{base}/device/code");
    let resp = match client
        .post(&code_url)
        .json(&serde_json::json!({ "client": DEVICE_CLIENT }))
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            *status.lock().unwrap() =
                DeviceStatus::Error(format!("Не удалось связаться с GHOSTMETAL: {e}"));
            return;
        }
    };

    if !resp.status().is_success() {
        let code = resp.status();
        let body = resp.text().await.unwrap_or_default();
        *status.lock().unwrap() =
            DeviceStatus::Error(format!("GHOSTMETAL вернул {code}: {}", body.trim()));
        return;
    }

    let info: DeviceCodeResponse = match resp.json().await {
        Ok(i) => i,
        Err(e) => {
            *status.lock().unwrap() = DeviceStatus::Error(format!("Некорректный ответ GHOSTMETAL: {e}"));
            return;
        }
    };

    open_browser(&info.verification_uri_complete);
    *status.lock().unwrap() = DeviceStatus::Waiting {
        user_code: info.user_code.clone(),
        url: info.verification_uri_complete.clone(),
    };

    let token_url = format!("{base}/device/token");
    let mut interval = info.interval.max(3);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(info.expires_in.max(60));

    loop {
        if tokio::time::Instant::now() >= deadline {
            *status.lock().unwrap() =
                DeviceStatus::Error("Время ожидания истекло. Нажмите «Подключить GHOSTMETAL» ещё раз.".into());
            return;
        }

        tokio::select! {
            _ = &mut cancel => return,
            _ = tokio::time::sleep(Duration::from_secs(interval)) => {}
        }

        let poll = match client
            .post(&token_url)
            .json(&serde_json::json!({ "device_code": info.device_code }))
            .send()
            .await
        {
            Ok(r) => r,
            Err(_) => continue,
        };

        if poll.status().is_success() {
            match poll.json::<DeviceTokenSuccess>().await {
                Ok(ok) if !ok.api_key.trim().is_empty() => {
                    let _ = save_key(&ok.api_key);
                    *status.lock().unwrap() = DeviceStatus::Connected {
                        api_key: ok.api_key,
                        email: ok.email,
                    };
                    return;
                }
                Ok(_) => {
                    *status.lock().unwrap() = DeviceStatus::Error("Пустой API-ключ от GHOSTMETAL".into());
                    return;
                }
                Err(e) => {
                    *status.lock().unwrap() = DeviceStatus::Error(format!("Ошибка разбора ответа: {e}"));
                    return;
                }
            }
        }

        if let Ok(err) = poll.json::<DeviceTokenError>().await {
            match err.error.as_str() {
                "authorization_pending" => continue,
                "slow_down" => {
                    interval = err.interval.unwrap_or(interval + 5).clamp(5, 60);
                    continue;
                }
                "access_denied" => {
                    *status.lock().unwrap() = DeviceStatus::Error(
                        if err.error_description.is_empty() {
                            "Подключение отклонено на сайте.".into()
                        } else {
                            err.error_description
                        },
                    );
                    return;
                }
                "expired_token" | "invalid_grant" => {
                    *status.lock().unwrap() = DeviceStatus::Error(
                        "Код подключения истёк. Попробуйте ещё раз.".into(),
                    );
                    return;
                }
                _ => {
                    *status.lock().unwrap() = DeviceStatus::Error(
                        if err.error_description.is_empty() {
                            format!("Ошибка подключения ({})", err.error)
                        } else {
                            err.error_description
                        },
                    );
                    return;
                }
            }
        }
    }
}
