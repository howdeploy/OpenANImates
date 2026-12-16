//! Load optional local clips once, when the room first needs animation.
use crate::ui::dance::Motion;
use std::sync::OnceLock;
static ANGRY: OnceLock<Option<Motion>> = OnceLock::new();

static TURN: OnceLock<Option<Motion>> = OnceLock::new();
static MIRROR: OnceLock<Option<Motion>> = OnceLock::new();
static BESIDE: OnceLock<Option<Motion>> = OnceLock::new();
static TEXTING: OnceLock<Option<Motion>> = OnceLock::new();
static WALL: OnceLock<Option<Motion>> = OnceLock::new();
static MEDITATE: OnceLock<Option<Motion>> = OnceLock::new();
static LOOK: OnceLock<Option<Motion>> = OnceLock::new();
static THANKS: OnceLock<Option<Motion>> = OnceLock::new();
static LOUNGE: OnceLock<Option<Motion>> = OnceLock::new();
static IDLE: OnceLock<Option<Motion>> = OnceLock::new();
static SITTING: OnceLock<Option<Motion>> = OnceLock::new();

pub(in crate::ui::game) fn preload() {
    for (slot, name) in [
        (&ANGRY, "angry"),
        (&IDLE, "idle"),
        (&LOUNGE, "lounge"),
        (&THANKS, "thanks"),
        (&MEDITATE, "meditate"),
        (&LOOK, "look-around"),
        (&SITTING, "sitting"),
        (&BESIDE, "beside"),
        (&TURN, "beside-turn"),
        (&MIRROR, "beside-mirror"),
        (&WALL, "wall"),
        (&TEXTING, "texting"),
    ] {
        slot.get_or_init(|| load_gesture(name));
    }
}
fn load_gesture(name: &str) -> Option<Motion> {
    let path = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join(format!("OpenANImates/gestures/{name}.json"));
    if !path.is_file() {
        return None;
    }
    let load = || -> Result<Motion, String> {
        if path.metadata().map_err(|e| e.to_string())?.len() > 8 * 1024 * 1024 {
            return Err("gesture too large".into());
        }
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        let motion: Motion = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        motion.validate_interaction()?;
        if motion.duration > 60. {
            return Err("gesture too long".into());
        }
        Ok(motion)
    };
    match load() {
        Ok(m) => {
            eprintln!("Room {name} loaded {:.2}s", m.duration);
            Some(m)
        }
        Err(e) => {
            eprintln!("Room {name} skipped: {e}");
            None
        }
    }
}
pub(in crate::ui::game) fn turned(positive: bool) -> Option<&'static Motion> {
    let slot = if positive { &MIRROR } else { &TURN };
    slot.get()?.as_ref()
}
pub(in crate::ui::game) fn beside() -> Option<&'static Motion> {
    BESIDE.get()?.as_ref()
}
pub(in crate::ui::game) fn wall() -> Option<&'static Motion> {
    WALL.get()?.as_ref()
}
pub(in crate::ui::game) fn texting() -> Option<&'static Motion> {
    TEXTING.get()?.as_ref()
}
pub(in crate::ui::game) fn meditate() -> Option<&'static Motion> {
    MEDITATE.get()?.as_ref()
}
pub(in crate::ui::game) fn look() -> Option<&'static Motion> {
    LOOK.get()?.as_ref()
}
pub(in crate::ui::game) fn thanks() -> Option<&'static Motion> {
    THANKS.get()?.as_ref()
}
pub(in crate::ui::game) fn lounge() -> Option<&'static Motion> {
    LOUNGE.get()?.as_ref()
}
pub(in crate::ui::game) fn idle() -> Option<&'static Motion> {
    IDLE.get()?.as_ref()
}
pub(in crate::ui::game) fn sitting() -> Option<&'static Motion> {
    SITTING.get()?.as_ref()
}
pub(in crate::ui::game) fn angry() -> Option<&'static Motion> {
    ANGRY.get()?.as_ref()
}
