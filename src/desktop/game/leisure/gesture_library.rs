//! Resolve one validated clip per activity. Never read a file in the mixer.
use crate::ui::dance::Motion;
use std::{path::Path, sync::OnceLock};
mod builtins;

struct Gesture {
    name: &'static str,
    embedded: Option<&'static [u8]>,
    motion: OnceLock<Motion>,
}

macro_rules! gestures {
    ($($slot:ident => $name:literal),+ $(,)?) => {
        $(static $slot: Gesture = Gesture {
            name: $name,
            #[cfg(room_embedded_gestures)]
            embedded: Some(include_bytes!(concat!(env!("ROOM_GESTURE_DIR"), "/", $name, ".json"))),
            #[cfg(not(room_embedded_gestures))]
            embedded: None,
            motion: OnceLock::new(),
        };)+
        static LIBRARY: &[&Gesture] = &[$(&$slot),+];
    }
}
gestures! {
    ANGRY => "angry", IDLE => "idle", LOUNGE => "lounge", THANKS => "thanks",
    MEDITATE => "meditate", LOOK => "look-around", SITTING => "sitting",
    BESIDE => "beside", TURN => "beside-turn", MIRROR => "beside-mirror",
    WALL => "wall", TEXTING => "texting",
}

pub(in crate::ui::game) fn preload() {
    let dir = std::env::var_os("LOCALAPPDATA").map(|p| Path::new(&p).join("OpenANImates/gestures"));
    for entry in LIBRARY {
        entry.motion.get_or_init(|| entry.resolve(dir.as_deref()));
    }
}

const LIMIT: usize = 8 * 1024 * 1024;
fn decode(data: &[u8]) -> Result<Motion, String> {
    if data.len() > LIMIT {
        return Err("gesture too large".into());
    }
    let motion: Motion = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    motion.validate_interaction()?;
    if motion.duration > 60. {
        return Err("gesture too long".into());
    }
    if motion.bone_rotations(0.).next().is_none() {
        return Err("missing joint rotations".into());
    }
    Ok(motion)
}
impl Gesture {
    fn resolve(&self, dir: Option<&Path>) -> Motion {
        let name = self.name;
        if let Some(path) = dir
            .map(|d| d.join(format!("{name}.json")))
            .filter(|p| p.is_file())
        {
            let read = || -> Result<Motion, String> {
                use std::io::Read;
                let mut data = Vec::new();
                std::fs::File::open(path)
                    .map_err(|e| e.to_string())?
                    .take(LIMIT as u64 + 1)
                    .read_to_end(&mut data)
                    .map_err(|e| e.to_string())?;
                decode(&data)
            };
            match read() {
                Ok(m) => {
                    eprintln!("Room {name} loaded {:.2}s", m.duration);
                    return m;
                }
                Err(e) => eprintln!("Room {name} skipped: {e}"),
            }
        }
        if let Some(bytes) = self.embedded {
            match decode(bytes) {
                Ok(m) => return m,
                Err(e) => eprintln!("Embedded {name} skipped: {e}"),
            }
        }
        builtins::motion(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twelve_gestures_without_a_profile() {
        assert_eq!(LIBRARY.len(), 12);
        for entry in LIBRARY {
            let clip = builtins::motion(entry.name);
            clip.validate_interaction().unwrap();
            for time in [0., clip.duration * 0.5, clip.duration] {
                assert!(clip.bone_rotations(time).count() >= 6, "{}", entry.name);
                assert!(clip.bone_rotations(time).all(|(_, q)| q.is_normalized()));
            }
            if let Some(data) = entry.embedded {
                assert_eq!(entry.resolve(None).duration, decode(data).unwrap().duration);
            }
        }
    }

    #[test]
    fn invalid_override_is_isolated() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("idle.json");
        std::fs::write(&file, b"broken").unwrap();
        assert_eq!(
            IDLE.resolve(Some(temp.path())).duration,
            IDLE.resolve(None).duration
        );
        std::fs::write(&file,br#"{"version":1,"duration":2.5,"rotations":{"head":{"times":[0],"values":[[0,0,0,1]]}}}"#).unwrap();
        assert_eq!(IDLE.resolve(Some(temp.path())).duration, 2.5);
    }
}
pub(in crate::ui::game) fn beside() -> Option<&'static Motion> {
    BESIDE.motion.get()
}
pub(in crate::ui::game) fn wall() -> Option<&'static Motion> {
    WALL.motion.get()
}
pub(in crate::ui::game) fn texting() -> Option<&'static Motion> {
    TEXTING.motion.get()
}
pub(in crate::ui::game) fn meditate() -> Option<&'static Motion> {
    MEDITATE.motion.get()
}
pub(in crate::ui::game) fn look() -> Option<&'static Motion> {
    LOOK.motion.get()
}
pub(in crate::ui::game) fn thanks() -> Option<&'static Motion> {
    THANKS.motion.get()
}
pub(in crate::ui::game) fn lounge() -> Option<&'static Motion> {
    LOUNGE.motion.get()
}
pub(in crate::ui::game) fn idle() -> Option<&'static Motion> {
    IDLE.motion.get()
}
pub(in crate::ui::game) fn sitting() -> Option<&'static Motion> {
    SITTING.motion.get()
}
pub(in crate::ui::game) fn angry() -> Option<&'static Motion> {
    ANGRY.motion.get()
}
pub(in crate::ui::game) fn turned(positive: bool) -> Option<&'static Motion> {
    if positive {
        MIRROR.motion.get()
    } else {
        TURN.motion.get()
    }
}
