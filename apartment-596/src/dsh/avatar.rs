//! Requests cross onto the thread that owns the current avatar and its resources.
use crate::{wardrobe::Wardrobe, Action, Companion, HairColor, Pose, Reaction};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant},
};

const COLORS: [(&str, HairColor); 6] = [
    ("default", HairColor::Default),
    ("blond", HairColor::Blond),
    ("dark-green", HairColor::DarkGreen),
    ("acid-green", HairColor::AcidGreen),
    ("purple", HairColor::Purple),
    ("pink", HairColor::Pink),
];
pub fn snapshot(s: &Companion) -> Value {
    let outfits: Vec<_> = s
        .wardrobe
        .outfits
        .iter()
        .map(|o| {
            json!({
                "id": o.id,
                "name": o.name,
                "hem": o.hem,
                "stockings": o.stockings,
                "censor": o.censor,
            })
        })
        .collect();
    let outfit_id = s.outfit_id();
    let outfit_name = s
        .wardrobe
        .outfits
        .iter()
        .find(|o| o.id == outfit_id)
        .map(|o| o.name.as_str())
        .unwrap_or(outfit_id);
    json!({
        "name": s.wardrobe.name,
        "character": {
            "name": s.wardrobe.name,
            "aliases": s.wardrobe.aliases,
        },
        "outfit": outfit_id,
        "outfit_name": outfit_name,
        "hairstyle": s.hairstyle,
        "hair": COLORS.iter().find(|(_, v)| *v == s.color).map(|(id, _)| id),
        "pose": if s.pose == Pose::Back { "back" } else { "front" },
        "outfits": outfits,
        "colors": COLORS.map(|(id, _)| id),
        "poses": ["front", "back"],
    })
}
pub(crate) const OPENANI_GESTURES: &[&str] = &[
    "heart",
    "heart-cheek",
    "heart-send",
    "wave",
    "wave-both",
    "wave-high",
    "wave-left",
    "hem",
];

pub(crate) fn parse_gesture(raw: &str) -> Option<&'static str> {
    let norm = raw.trim().to_lowercase().replace('ё', "е").replace('_', "-");
    match norm.as_str() {
        "heart" | "hearts" | "love" | "сердце" | "сердечко" | "сердечки" | "любовь" => {
            Some("heart")
        }
        "heart-cheek" | "cheek-heart" | "сердце у щеки" | "сердечко у щеки" => {
            Some("heart-cheek")
        }
        "heart-send" | "send-heart" | "air-kiss" | "kiss" | "воздушный поцелуй"
        | "послать сердце" => Some("heart-send"),
        "wave" | "greet" | "hello" | "hi" | "привет" | "помаши" | "махать" => Some("wave"),
        "wave-both" | "both-hands" | "обеими руками" => Some("wave-both"),
        "wave-high" | "high-wave" => Some("wave-high"),
        "wave-left" | "left-wave" => Some("wave-left"),
        "hem" | "skirt" | "подол" => Some("hem"),
        _ => None,
    }
}

pub(crate) fn schemas() -> Value {
    let actions=["outfit","hair","pose","reaction","gesture", #[cfg(feature="desktop")] "serve"];
    json!({"tools":[
        {"name":"avatar_state","description":"Read the active 3D companion character/model identity (name, aliases, loaded model/package, current outfit, hair, pose), available OpenANI-1 3D gestures, and on Desktop also window mode, zoom, current touch/contact target, reaction, recent touch events with allowed reactions, and scene.mug in game mode. For one toy hammer complaint, scene.hammer_series tracks hits, duration_ms and last_hit_age_ms under a single sequence, including repeats after the initial response.","inputSchema":{"type":"object","properties":{},"additionalProperties":false}},
        {"name":"avatar_apply","description":"Set the outfit, hair color, base pose, perform a 3D body gesture via OpenANI-1 (action='gesture', value: heart, heart-cheek, heart-send, wave, wave-both, wave-high, wave-left, hem), or show an emotion/reaction (love, happy, hearts, wave, embarrassed, shy, angry, confused, frustrated, sad). Optional sequence links a reaction to a recent touch event; omit sequence to express an emotion or gesture freely in conversation. In game mode, use action='serve' and value='tea' or 'coffee' from scene.mug.available to start a refill. A successful order is pending until the companion reaches the cup. Use a stable request_id for retries.","inputSchema":{"type":"object","properties":{
            "action":{"type":"string","enum":actions},"value":{"type":"string","minLength":1,"maxLength":128},"request_id":{"type":"string","minLength":1,"maxLength":64},
            "sequence":{"type":"integer","minimum":1}},
            "required":["action","value","request_id"],"additionalProperties":false}}
    ]})
}
#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Change {
    action: String,
    value: String,
    request_id: String,
    sequence: Option<u64>,
}
impl Change {
    fn resolve(&self, s: &Companion) -> Result<(bool, Action), String> {
        let value = self.value.as_str();
        match self.action.as_str() {
            "outfit" => {
                let outfit = s
                    .wardrobe
                    .outfits
                    .iter()
                    .position(|o| o.id == value)
                    .and_then(|i| s.entry_at(i))
                    .ok_or("Наряд отсутствует в текущем гардеробе")?;
                Ok((s.outfit != outfit, Action::Wear(outfit)))
            }
            "hair" => {
                let (_, color) = COLORS
                    .iter()
                    .find(|(k, _)| *k == value)
                    .ok_or("Неизвестный цвет волос")?;
                Ok((s.color != *color, Action::Color(*color)))
            }
            "pose" => {
                let pose = match value {
                    "front" => Pose::Front,
                    "back" => Pose::Back,
                    _ => return Err("Неизвестная базовая поза".into()),
                };
                Ok((s.pose != pose, Action::Pose(pose)))
            }
            "reaction" => {
                let reaction = match value.to_lowercase().as_str() {
                    "love" | "heart" | "hearts" | "happy" | "excitement" | "smile" | "joy"
                    | "wave" | "greet" | "hello" => Reaction::Happy,
                    "embarrassed" | "shy" | "blush" | "stress" => Reaction::Embarrassed,
                    "angry" | "irritated" | "mad" => Reaction::Irritated,
                    "confused" | "puzzled" | "question" => Reaction::Puzzled,
                    "frustration" | "frustrated" | "disappointed" | "sad" | "gloom" => {
                        Reaction::Frustrated
                    }
                    _ => return Err("Неизвестная эмоция (доступны: love, happy, embarrassed, angry, confused, frustrated)".into()),
                };
                Ok((true, Action::React(reaction)))
            }
            "gesture" => {
                let g = parse_gesture(value).ok_or(
                    "Неизвестный 3D-жест (доступны: heart, heart-cheek, heart-send, wave, wave-both, wave-high, wave-left, hem)",
                )?;
                let reaction = if g == "hem" {
                    Reaction::Embarrassed
                } else {
                    Reaction::Happy
                };
                Ok((true, Action::React(reaction)))
            }
            _ => Err("Неизвестное действие аватара".into()),
        }
    }
}

fn effects(event: &crate::Event) -> &'static [(&'static str, Reaction)] {
    let kind = event.kind.as_str();
    if kind=="back_slap" {
        &[("embarrassed",Reaction::Embarrassed),("confused",Reaction::Puzzled),("angry",Reaction::Irritated)]
    } else if kind=="back_stroke" {
        &[("love",Reaction::Happy),("embarrassed",Reaction::Embarrassed)]
    } else if kind=="contact_begin Backside" || kind.starts_with("contact_end Backside") {
        // Defer until the input resolves to one gesture and offer exactly one reaction.
        &[]
    } else if kind.starts_with("contact_begin ") {
        &[("embarrassed", Reaction::Embarrassed), ("confused", Reaction::Puzzled)]
    } else if kind.starts_with("contact_end ") && kind.ends_with("reaction=HeadTap") {
        &[("confused", Reaction::Puzzled), ("excitement", Reaction::Happy)]
    } else if kind == "reaction HeadStroke" {
        &[("love", Reaction::Happy), ("excitement", Reaction::Happy)]
    } else if kind.starts_with("contact_end ") {
        &[("love", Reaction::Happy)]
    } else if matches!(kind, "broke_free" | "reaction Irritated" | "reaction Frustrated") {
        &[
            ("angry", Reaction::Irritated),
            ("frustration", Reaction::Frustrated),
            ("disappointed", Reaction::Frustrated),
            ("stress", Reaction::Embarrassed),
        ]
    } else if kind == "reaction Happy" {
        &[("excitement", Reaction::Happy), ("embarrassed", Reaction::Embarrassed)]
    } else {
        &[]
    }
}

fn recent(s: &Companion) -> impl Iterator<Item = &crate::Event> {
    s.events().iter().rev().filter(move |event| {
        s.now().saturating_sub(event.ms) <= 30_000 && !effects(event).is_empty()
    }).take(12)
}

fn view(s: &Companion, desktop: Option<&Value>) -> Value {
    let mut value = snapshot(s);
    if let Some(scene) = desktop {
        value["scene"] = scene.clone();
        value["scene"]["activity"] = json!(format!("{:?}", s.activity()));
        value["scene"]["reaction"] = json!(format!("{:?}", s.reaction()));
        value["scene"]["hammer"] = json!(s.hammer);
        value["scene"]["hammer_series"] = s.recent_hammer().map_or(Value::Null, |series| json!({
            "sequence": series.seq,
            "hits": series.hits,
            "duration_ms": series.last - series.first,
            "last_hit_age_ms": s.now() - series.last,
        }));
        value["scene"]["stockings_damaged"] = json!(s.stockings_damaged());
        value["scene"]["held_target"] = json!(s.contact.as_ref().map(|contact| format!("{:?}", contact.target)));
        value["scene"]["back_gesture"]=json!(s.back_gesture());
        value["scene"]["back_side"]=json!(s.back_contact_side());
        value["scene"]["last_reacted_sequence"] = json!(s.last_reacted_sequence);
        value["scene"]["sequence"] = json!(s.events().back().map_or(0, |event| event.seq));
        value["scene"]["counts"] = json!(s.gestures());
        value["interactions"] = json!(recent(s).map(|e| json!({
            "sequence": e.seq,
            "event": e.kind,
            "side": e.side,
            "age_ms": s.now().saturating_sub(e.ms),
            "effects": effects(e).iter().filter(|_| e.seq > s.last_reacted_sequence)
                .map(|(id, _)| *id).collect::<Vec<_>>()
        })).collect::<Vec<_>>());
    }
    value
}
type ResultValue = Result<Value, String>;
type Receipts = Arc<Mutex<BTreeMap<String, (Change, Value)>>>;
pub struct Client {
    sender: mpsc::SyncSender<Call>,
    catalog: Arc<Wardrobe>,
    generation: u64,
    receipts: Receipts,
    attached: Arc<AtomicBool>,
    pub(crate) error: Mutex<Option<String>>,
}
pub(crate) struct Owner {
    attached: Arc<AtomicBool>,
    pub(crate) queue: mpsc::Receiver<Call>,
}
impl Drop for Owner {
    fn drop(&mut self) {
        self.attached.store(false, Ordering::Release);
    }
}
pub(crate) fn connect(s: &Companion) -> (Client, Owner) {
    let (sender, rx) = mpsc::sync_channel(1);
    let attached = Arc::new(AtomicBool::new(true));
    (
        Client {
            sender,
            catalog: s.wardrobe.clone(),
            generation: s.body_generation,
            receipts: Default::default(),
            attached: attached.clone(),
            error: Default::default(),
        },
        Owner {
            attached,
            queue: rx,
        },
    )
}
impl Client {
    pub(crate) fn confirmed(&self) -> bool {
        !self.receipts.lock().unwrap().is_empty()
    }
    pub(crate) fn call(&self, name: &str, args: &Value, active: Arc<AtomicBool>) -> ResultValue {
        let op = match name {
            "avatar_state" if args.as_object().is_some_and(|v| v.is_empty()) => None,
            "avatar_apply" => {
                let op: Change = serde_json::from_value(args.clone())
                    .map_err(|_| "Неверные параметры действия")?;
                if op.request_id.is_empty()
                    || op.request_id.len() > 64
                    || op.value.is_empty()
                    || op.value.len() > 128
                    || (op.action != "reaction" && op.sequence.is_some())
                    || op.sequence == Some(0)
                {
                    return Err("Неверный идентификатор действия или цели".into());
                }
                Some(op)
            }
            _ => return Err("Неизвестный инструмент или параметры аватара".into()),
        };
        let (reply, rx) = mpsc::sync_channel(1);
        let deadline = Instant::now() + Duration::from_secs(7);
        let started = Arc::new(AtomicBool::new(false));
        let end = Instant::now() + Duration::from_secs(85);
        self.sender
            .try_send(Call {
                reply,
                op,
                active: active.clone(),
                started: started.clone(),
                attached: self.attached.clone(),
                deadline,
                catalog: self.catalog.clone(),
                generation: self.generation,
                receipts: self.receipts.clone(),
            })
            .map_err(|_| "Текущий аватар больше не принимает действие")?;
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(result) => return result,
                Err(mpsc::RecvTimeoutError::Timeout)
                    if active.load(Ordering::Acquire)
                        && self.attached.load(Ordering::Acquire)
                        && Instant::now() < end
                        && (Instant::now() < deadline || started.load(Ordering::Acquire)) => {}
                Err(_) => return Err("Хост аватара не подтвердил действие".into()),
            }
        }
    }
}
pub struct Call {
    reply: mpsc::SyncSender<ResultValue>,
    op: Option<Change>,
    active: Arc<AtomicBool>,
    started: Arc<AtomicBool>,
    attached: Arc<AtomicBool>,
    deadline: Instant,
    catalog: Arc<Wardrobe>,
    generation: u64,
    receipts: Receipts,
}
pub(crate) enum OwnerAction {
    Avatar(Action),
    #[cfg(feature="desktop")]
    Serve { tea:bool },
}

impl Call {
    pub(crate) fn requested_gesture(&self) -> Option<(&'static str, bool)> {
        let op = self.op.as_ref()?;
        match op.action.as_str() {
            "gesture" => parse_gesture(&op.value).map(|name| (name, false)),
            "reaction" if op.sequence.is_none() => parse_gesture(&op.value).map(|name| (name, true)),
            _ => None,
        }
    }

    /// A successful commit must install the candidate in the live owner before it returns.
    pub fn process(
        self,
        current: &Companion,
        commit: impl FnOnce(Companion, Action, &dyn Fn() -> bool) -> Result<(), String>,
    ) {
        self.process_in(current, None, |next,op,live| match op {
            OwnerAction::Avatar(action) => commit(next,action,live),
            #[cfg(feature="desktop")]
            OwnerAction::Serve { .. } => Err("Доступно только в игровой комнате".into()),
        });
    }

    pub(crate) fn process_in(
        self,
        current: &Companion,
        desktop: Option<Value>,
        commit: impl FnOnce(Companion, OwnerAction, &dyn Fn() -> bool) -> Result<(), String>,
    ) {
        let result = (|| {
            let live =
                || self.active.load(Ordering::Acquire) && self.attached.load(Ordering::Acquire);
            self.started.store(true, Ordering::Release);
            if !live() || Instant::now() >= self.deadline {
                return Err("Ход аватара истёк".into());
            }
            if self.generation != current.body_generation
                || !Arc::ptr_eq(&self.catalog, &current.wardrobe)
            {
                return Err("Активный аватар сменился".into());
            }
            let Some(op) = self.op else {
                return Ok(view(current, desktop.as_ref()));
            };
            let mut receipts = self.receipts.lock().unwrap();
            if let Some((old, receipt)) = receipts.get(&op.request_id) {
                if old != &op {
                    return Err("request_id уже использован для другого действия".into());
                }
                return Ok(receipt.clone());
            }
            #[cfg(feature="desktop")]
            if op.action=="serve" {
                let tea=match op.value.as_str() {
                    "tea"=>true, "coffee"=>false,
                    _=>return Err("Доступны tea и coffee".into()),
                };
                let mut state=view(current,desktop.as_ref());
                if !state["scene"]["mug"].is_object() {
                    return Err("Напитки доступны в игровом режиме".into());
                }
                // Queue on the owner thread under the same cancellation and retry
                // rules as pose changes. The room advances the liquid over time.
                commit(current.clone(),OwnerAction::Serve { tea },&live)?;
                state["scene"]["mug"]["order"]=json!(op.value);
                state["scene"]["mug"]["available"]=json!([]);
                let receipt=json!({"request_id":op.request_id,"changed":true,"state":state});
                receipts.insert(op.request_id.clone(), (op,receipt.clone()));
                return Ok(receipt);
            }
            let (changed, action) = match op.sequence {
                Some(sequence) if desktop.is_some() => {
                    if current.last_reacted_sequence >= sequence {
                        return Err("Реакция на это событие уже применена".into());
                    }
                    let reaction = recent(current)
                        .find(|e| e.seq == sequence)
                        .and_then(|e| effects(e).iter().find(|(id, _)| *id == op.value.as_str()))
                        .ok_or("Событие устарело или реакция недоступна")?.1;
                    (true, Action::React(reaction))
                }
                Some(_) => return Err("Реакции на касания доступны в окне Desktop".into()),
                None => op.resolve(current)?,
            };
            let mut next = current.clone();
            if changed {
                next.act(action)?;
                if let Some(sequence) = op.sequence {
                    next.last_reacted_sequence = sequence;
                }
            }
            let receipt =
                json!({"request_id":op.request_id,"changed":changed,"state":view(&next, desktop.as_ref())});
            if changed {
                commit(next, OwnerAction::Avatar(action), &live)
                    .map_err(|_| "Хост не смог применить действие или загрузить ресурс")?;
            }
            receipts.insert(op.request_id.clone(), (op, receipt.clone()));
            Ok(receipt)
        })();
        let _ = self.reply.send(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queued_action_cannot_cross_cancellation_recovery_or_body_replacement() {
        for mode in ["cancel", "recovery", "body"] {
            let mut state = Companion::default();
            let (client, owner) = connect(&state);
            let active = Arc::new(AtomicBool::new(true));
            std::thread::scope(|scope| {
                let worker = scope.spawn(|| {
                    client.call(
                        "avatar_apply",
                        &json!({"action":"pose","value":"back","request_id":"test"}),
                        active.clone(),
                    )
                });
                let call = owner.queue.recv_timeout(Duration::from_secs(1)).unwrap();
                match mode {
                    "cancel" => drop(owner),
                    "recovery" => active.store(false, Ordering::Release),
                    _ => state.changed_body(),
                }
                call.process(&state, |_, _, _| {
                    panic!("A stale ticket reached the live scene")
                });
                assert!(worker.join().unwrap().is_err());
            });
            assert_eq!(state.pose, Pose::Front);
        }
    }
}
