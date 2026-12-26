use super::theme;
use crate::voice::Job;
use eframe::egui;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::net::Ipv4Addr;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ServiceRole {
    Llm,
    Stt,
    Tts,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LocalService {
    pub label: String,
    pub port: u16,
    pub base_url: String,
    pub models: Vec<String>,
    pub llm_models: Vec<String>,
    pub stt_models: Vec<String>,
    pub tts_models: Vec<String>,
    pub voices: Vec<String>,
    pub supports_llm: bool,
    pub supports_stt: bool,
    pub supports_tts: bool,
}

impl LocalService {
    pub fn chat_url(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    pub fn stt_url(&self) -> String {
        format!("{}/audio/transcriptions", self.base_url)
    }

    pub fn tts_url(&self) -> String {
        format!("{}/audio/speech", self.base_url)
    }

    pub fn matches(&self, role: ServiceRole) -> bool {
        match role {
            ServiceRole::Llm => self.supports_llm,
            ServiceRole::Stt => self.supports_stt,
            ServiceRole::Tts => self.supports_tts,
        }
    }

    pub fn primary_model(&self, role: ServiceRole) -> Option<&str> {
        let preferred = match role {
            ServiceRole::Llm => &self.llm_models,
            ServiceRole::Stt => &self.stt_models,
            ServiceRole::Tts => &self.tts_models,
        };
        preferred
            .first()
            .or_else(|| self.models.first())
            .map(String::as_str)
    }

    fn summary(&self, role: ServiceRole) -> String {
        let model_hint = self.primary_model(role);
        let extra = match role {
            ServiceRole::Tts if !self.voices.is_empty() => {
                format!(" · {}", self.voices[0])
            }
            _ => String::new(),
        };
        match model_hint {
            Some(m) => format!("{} :{} · {}{}", self.label, self.port, m, extra),
            None => format!("{} :{}{}", self.label, self.port, extra),
        }
    }
}

const KNOWN_PORTS: &[(u16, &str)] = &[
    (11434, "Ollama"),
    (1234, "LM Studio"),
    (8080, "llama.cpp / Local API"),
    (8000, "vLLM / Local API"),
    (8001, "Local API"),
    (8002, "Local API"),
    (8880, "Kokoro / TTS"),
    (5000, "Local WebUI / API"),
    (5001, "KoboldCpp / API"),
    (5002, "Coqui / Piper TTS"),
    (5050, "Edge TTS / API"),
    (1337, "Jan"),
    (8178, "whisper.cpp"),
    (8765, "Local Speech API"),
    (8766, "Local Speech API"),
    (9000, "Whisper / Local API"),
    (30000, "SGLang"),
];

#[derive(Default)]
pub(super) struct LocalScanner {
    pending: Option<Job<Vec<LocalService>>>,
    services: Vec<LocalService>,
    scanned: bool,
    status: String,
}

impl LocalScanner {
    pub fn ensure_scanned(&mut self, extra_ports: &[u16]) {
        if !self.scanned && self.pending.is_none() {
            self.scan(extra_ports);
        }
    }

    pub fn scan(&mut self, extra_ports: &[u16]) {
        let mut ports: Vec<(u16, &'static str)> = KNOWN_PORTS.to_vec();
        let mut seen: BTreeSet<u16> = ports.iter().map(|(p, _)| *p).collect();
        for &port in extra_ports {
            if port > 0 && seen.insert(port) {
                ports.push((port, "Local API"));
            }
        }
        let job = Job::start(async move { Ok(discover_ports(ports).await) });
        match job {
            Ok(job) => {
                self.pending = Some(job);
                self.status.clear();
            }
            Err(err) => {
                self.scanned = true;
                self.status = err;
            }
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.pending else { return };
        let Some(res) = job.poll() else {
            ctx.request_repaint_after(Duration::from_millis(60));
            return;
        };
        self.pending = None;
        self.scanned = true;
        match res {
            Ok(list) => {
                self.services = list;
                self.status.clear();
            }
            Err(err) => {
                self.status = err;
            }
        }
    }

    pub fn is_port_online(&self, raw_url: &str) -> Option<bool> {
        if !self.scanned {
            return None;
        }
        let parsed = reqwest::Url::parse(raw_url.trim()).ok()?;
        if !matches!(parsed.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")) {
            return None;
        }
        let port = parsed.port_or_known_default()?;
        Some(self.services.iter().any(|s| s.port == port))
    }

    /// Renders a compact picker for discovered local services matching `role`.
    /// Returns the chosen service when the user clicks one.
    pub fn picker_ui(
        &mut self,
        ui: &mut egui::Ui,
        role: ServiceRole,
        active_url: &str,
        extra_ports: &[u16],
    ) -> Option<LocalService> {
        self.ensure_scanned(extra_ports);
        self.poll(ui.ctx());

        let mut picked = None;
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(super::i18n::tr("Запущенные сервисы"))
                    .size(12.5)
                    .color(theme::muted()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.pending.is_some() {
                    ui.spinner();
                } else if theme::quiet(ui, "Обновить").clicked() {
                    self.scan(extra_ports);
                }
            });
        });

        if self.pending.is_some() {
            theme::caption(ui, "Поиск…");
            return None;
        }
        if !self.status.is_empty() {
            theme::caption(ui, &self.status);
            return None;
        }

        let display: Vec<&LocalService> =
            self.services.iter().filter(|s| s.matches(role)).collect();

        if display.is_empty() {
            theme::caption(ui, "Не найдены");
            return None;
        }

        let active_port = port_from_url(active_url);
        for svc in display {
            let selected = active_port == Some(svc.port)
                && (active_url.contains("127.0.0.1") || active_url.contains("localhost"));
            let text = svc.summary(role);
            let hover = if svc.models.is_empty() {
                svc.base_url.clone()
            } else {
                format!("{} · {}", svc.base_url, svc.models.join(", "))
            };
            if theme::choice(ui, &text, selected).on_hover_text(hover).clicked() {
                picked = Some(svc.clone());
            }
        }
        picked
    }
}

pub(super) fn is_cloud_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    match reqwest::Url::parse(trimmed) {
        Ok(url) => url.scheme() == "https" && !crate::chat::local_network(&url),
        Err(_) => trimmed.starts_with("https://"),
    }
}

pub(super) fn port_from_url(raw: &str) -> Option<u16> {
    reqwest::Url::parse(raw.trim()).ok()?.port_or_known_default()
}

async fn discover_ports(ports: Vec<(u16, &'static str)>) -> Vec<LocalService> {
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_millis(1200))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .build()
    else {
        return Vec::new();
    };

    let mut set = tokio::task::JoinSet::new();
    for (port, hint) in ports {
        let client = client.clone();
        set.spawn(async move { probe_port(client, port, hint).await });
    }

    let mut found = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(Some(svc)) = res {
            found.push(svc);
        }
    }
    found.sort_by_key(|s| s.port);
    found
}

#[derive(Deserialize)]
struct RawModel {
    id: String,
    #[serde(default, alias = "pipeline_tag")]
    task: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ModelEntry {
    Full(RawModel),
    Id(String),
}

#[derive(Deserialize)]
struct ModelsResp {
    #[serde(default, alias = "models")]
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct OllamaTag {
    name: String,
}

#[derive(Deserialize)]
struct OllamaTagsResp {
    #[serde(default)]
    models: Vec<OllamaTag>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VoiceEntry {
    Obj {
        #[serde(alias = "name")]
        id: String,
    },
    Id(String),
}

#[derive(Deserialize)]
struct VoicesResp {
    #[serde(default, alias = "data")]
    voices: Vec<VoiceEntry>,
}

async fn probe_port(
    client: reqwest::Client,
    port: u16,
    hint: &'static str,
) -> Option<LocalService> {
    let open = tokio::time::timeout(
        Duration::from_millis(250),
        tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)),
    )
    .await
    .ok()?
    .is_ok();
    if !open {
        return None;
    }

    let origin = format!("http://127.0.0.1:{port}");
    let base_url = format!("{origin}/v1");

    let mut is_ollama = false;
    let mut is_lm_studio = false;
    let mut responded_api = false;

    let mut all_models: Vec<(String, Option<String>)> = Vec::new();
    let mut voices: Vec<String> = Vec::new();

    // 1. OpenAI-compatible /v1/models
    if let Ok(resp) = client.get(format!("{base_url}/models")).send().await {
        if resp.status().is_success() {
            let server_hdr = resp
                .headers()
                .get(reqwest::header::SERVER)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_lowercase();
            if server_hdr.contains("ollama") {
                is_ollama = true;
            }
            if let Ok(bytes) = resp.bytes().await {
                if bytes.len() <= 512 * 1024 {
                    if let Ok(parsed) = serde_json::from_slice::<ModelsResp>(&bytes) {
                        responded_api = true;
                        for entry in parsed.data {
                            match entry {
                                ModelEntry::Full(m) if !m.id.trim().is_empty() => {
                                    all_models.push((m.id, m.task));
                                }
                                ModelEntry::Id(id) if !id.trim().is_empty() => {
                                    all_models.push((id, None));
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Native Ollama /api/tags
    if port == 11434 || !responded_api {
        if let Ok(resp) = client.get(format!("{origin}/api/tags")).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    if let Ok(tags) = serde_json::from_slice::<OllamaTagsResp>(&bytes) {
                        is_ollama = true;
                        responded_api = true;
                        for tag in tags.models {
                            if !tag.name.trim().is_empty()
                                && !all_models.iter().any(|(id, _)| id == &tag.name)
                            {
                                all_models.push((tag.name, None));
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. OpenAI-compatible TTS /v1/audio/voices (Kokoro-FastAPI, OpenedAI-Speech, Speaches, etc.)
    if let Ok(resp) = client.get(format!("{base_url}/audio/voices")).send().await {
        if resp.status().is_success() {
            if let Ok(bytes) = resp.bytes().await {
                if let Ok(parsed) = serde_json::from_slice::<VoicesResp>(&bytes) {
                    responded_api = true;
                    for v in parsed.voices {
                        let id = match v {
                            VoiceEntry::Obj { id } => id,
                            VoiceEntry::Id(id) => id,
                        };
                        if !id.trim().is_empty() && !voices.contains(&id) {
                            voices.push(id);
                        }
                    }
                }
            }
        }
    }

    // 4. Fallback /health for lightweight local servers without /v1/models (e.g. whisper.cpp, speech bridges)
    if !responded_api {
        if let Ok(resp) = client.get(format!("{origin}/health")).send().await {
            if resp.status().is_success() {
                let ct = resp
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .to_lowercase();
                if let Ok(text) = resp.text().await {
                    let lower = text.to_lowercase();
                    if ct.contains("json")
                        || lower.contains("ok")
                        || lower.contains("llama")
                        || lower.contains("whisper")
                        || lower.contains("speech")
                        || lower.contains("kokoro")
                    {
                        responded_api = true;
                    }
                }
            }
        }
    }

    if !responded_api {
        return None;
    }

    if port == 1234 && !is_ollama {
        is_lm_studio = true;
    }

    let mut llm_models = Vec::new();
    let mut stt_models = Vec::new();
    let mut tts_models = Vec::new();
    let mut models = Vec::new();

    for (id, task) in all_models {
        models.push(id.clone());
        match classify_model(&id, task.as_deref()) {
            ModelKind::Stt => stt_models.push(id),
            ModelKind::Tts => tts_models.push(id),
            ModelKind::Llm => llm_models.push(id),
        }
    }

    let audio_port = matches!(port, 8880 | 5002 | 5050 | 8178 | 8765 | 8766 | 9000);
    let supports_stt = !stt_models.is_empty() || matches!(port, 8178 | 8765 | 9000);
    let supports_tts =
        !tts_models.is_empty() || !voices.is_empty() || matches!(port, 8880 | 5002 | 5050 | 8765 | 8766);
    let supports_llm = !llm_models.is_empty() || is_ollama || is_lm_studio || (!audio_port && !supports_stt && !supports_tts);

    let label = if is_ollama {
        "Ollama".to_owned()
    } else if is_lm_studio {
        "LM Studio".to_owned()
    } else {
        hint.to_owned()
    };

    Some(LocalService {
        label,
        port,
        base_url,
        models,
        llm_models,
        stt_models,
        tts_models,
        voices,
        supports_llm,
        supports_stt,
        supports_tts,
    })
}

enum ModelKind {
    Llm,
    Stt,
    Tts,
}

fn classify_model(id: &str, task: Option<&str>) -> ModelKind {
    match task {
        Some("automatic-speech-recognition" | "transcription") => return ModelKind::Stt,
        Some("text-to-speech" | "speech-synthesis") => return ModelKind::Tts,
        Some("text-generation" | "chat") => return ModelKind::Llm,
        _ => {}
    }
    let lower = id.to_lowercase();
    if [
        "whisper",
        "gigaam",
        "asr",
        "stt",
        "transcrib",
        "parakeet",
        "moonshine",
        "sensevoice",
        "vosk",
        "rnnt",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
    {
        return ModelKind::Stt;
    }
    if [
        "tts",
        "kokoro",
        "piper",
        "silero",
        "espeech",
        "xtts",
        "coqui",
        "orpheus",
        "chatterbox",
        "bark",
        "melotts",
        "f5-tts",
        "f5_tts",
        "v5_ru",
        "v4_ru",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
    {
        return ModelKind::Tts;
    }
    ModelKind::Llm
}
