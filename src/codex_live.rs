//! Adapter protocol only. Only an explicitly launched loopback companion gets
//! the regular per-turn avatar/apartment queues. Never forward provider keys.
use super::{Request, MAX_REPLY};
use crate::dsh::{apartment, avatar};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, OnceLock,
};

pub(super) const CHAT: &str = "http://127.0.0.1:17843/v1/chat/completions";
pub(super) type Transcript = Arc<OnceLock<String>>;
pub(super) struct Turn {
    pub avatar: Option<avatar::Client>,
    pub room: Option<apartment::Client>,
    pub transcript: Transcript,
}
struct Active(Arc<AtomicBool>);
impl Drop for Active {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
impl Turn {
    pub(super) async fn send(self, request: &Request) -> Result<String, String> {
        let key = std::env::var("OPENANIMATES_LIVE_TOKEN")
            .ok()
            .filter(|v| v.len() >= 32)
            .ok_or("Запустите профиль через Quest-Codex.cmd")?;
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| e.to_string())?;
        let mut tools = Vec::new();
        if self.avatar.is_some() {
            tools.extend(
                avatar::schemas()["tools"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .cloned(),
            );
        }
        if self.room.is_some() {
            tools.extend(
                apartment::schemas()["tools"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .cloned(),
            );
        }
        let mut body = json!({"model":request.model,"messages":request.messages,"tools":tools,"optional":request.optional});
        let active = Active(Arc::new(AtomicBool::new(true)));
        let bridge = Arc::new(self);
        for _ in 0..17 {
            let mut response = client
                .post(CHAT)
                .bearer_auth(&key)
                .json(&body)
                .send()
                .await
                .map_err(|_| "Локальный адаптер Codex недоступен")?;
            let mut bytes = Vec::new();
            while let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| "Ошибка чтения ответа Codex")?
            {
                if chunk.len() > MAX_REPLY - bytes.len() {
                    return Err("Слишком большой ответ Codex".into());
                }
                bytes.extend_from_slice(&chunk);
            }
            let value: Value =
                serde_json::from_slice(&bytes).map_err(|_| "Некорректный ответ Codex")?;
            if !response.status().is_success() {
                return Err(value["error"]
                    .as_str()
                    .unwrap_or("Ошибка адаптера Codex")
                    .into());
            }
            let Some(call) = value.get("tool") else {
                let reply = value["choices"][0]["message"]["content"]
                    .as_str()
                    .ok_or("Нет ответа Codex")?;
                if reply.trim().is_empty() && !request.optional {
                    return Err("Пустой ответ Codex".into());
                }
                if let Some(t) = value["transcript"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                {
                    let _ = bridge.transcript.set(t.to_string());
                }
                return Ok(reply.to_string());
            };
            let name = call["name"].as_str().ok_or("Missing tool name")?.to_owned();
            let args = call["arguments"].clone();
            let work = bridge.clone();
            let live = active.0.clone();
            let result = tokio::task::spawn_blocking(move || match name.as_str() {
                "avatar_state" | "avatar_apply" => work
                    .avatar
                    .as_ref()
                    .ok_or("Avatar unavailable")?
                    .call(&name, &args, live),
                "apartment_state" | "apartment_act" => work
                    .room
                    .as_ref()
                    .ok_or("Room unavailable")?
                    .call(&name, &args, live),
                _ => Err("Unknown tool".into()),
            })
            .await
            .map_err(|_| "Ошибка вызова инструмента")?;
            body =
                json!({"resume":call["id"],"result":result.unwrap_or_else(|e|json!({"error":e}))});
        }
        Err("Лимит действий за один ход".into())
    }
}
