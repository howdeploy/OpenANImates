use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    pub hour: Option<f32>,
    pub daylight: f32,
    pub lamp_strength: f32,
    pub ceiling_strength: Option<f32>,
    pub fov_degrees: f32,
    pub mouse_sensitivity: f32,
    pub walk_mps: f32,
    pub sprint_mps: f32,
    pub reach_m: f32,
    pub agent_mps: f32,
    pub agent_stride_m: f32,
    pub agent_pause_seconds: f32,
    #[serde(default)]
    pub agent_routine: Vec<crate::dsh::apartment::Command>,
    pub wheel: Wheel,
    pub gesture: Gesture,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Wheel {
    pub scale: f32,
    pub accent: [u8; 3],
    pub open_ms: u16,
    pub slide_ms: u16,
}

// Snapshot these values at the start of a gesture, just like its duration and cues.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Gesture {
    pub sip_tilt_degrees: f32,
    pub mug_lift_m: f32,
    pub bed_pitch_degrees: f32,
    pub chair_pitch_degrees: f32,
}

impl Settings {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let s: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if s.agent_routine.len()>64 { return Err("agent_routine: at most 64 actions".into()); }
        for command in &s.agent_routine {
            if command.uci.is_some() || command.action==crate::dsh::apartment::Action::Play
                || command.target.is_empty() || command.target.len()>40 {
                return Err("agent_routine: expected an apartment object and a routine action".into());
            }
        }
        for (name, value, range) in [
            ("hour", s.hour.unwrap_or(0.), 0.0..=24.0),
            ("daylight", s.daylight, 0.0..=3.0),
            ("lamp_strength", s.lamp_strength, 0.0..=5.0),
            ("ceiling_strength", s.ceiling_strength.unwrap_or(1.), 0.0..=3.0),
            ("fov_degrees", s.fov_degrees, 30.0..=120.0),
            ("mouse_sensitivity", s.mouse_sensitivity, 0.0001..=0.05),
            ("walk_mps", s.walk_mps, 0.1..=8.0),
            ("sprint_mps", s.sprint_mps, 0.1..=8.0),
            ("reach_m", s.reach_m, 0.2..=4.0),
            ("agent_mps", s.agent_mps, 0.1..=3.0),
            ("agent_stride_m", s.agent_stride_m, 0.1..=2.0),
            ("agent_pause_seconds", s.agent_pause_seconds, 0.0..=3600.0),
            ("wheel.scale", s.wheel.scale, 0.5..=2.0),
            ("gesture.sip_tilt_degrees", s.gesture.sip_tilt_degrees, 0.0..=100.0),
            ("gesture.mug_lift_m", s.gesture.mug_lift_m, 0.0..=0.4),
            ("gesture.bed_pitch_degrees", s.gesture.bed_pitch_degrees, -80.0..=80.0),
            ("gesture.chair_pitch_degrees", s.gesture.chair_pitch_degrees, -80.0..=80.0),
        ] {
            if !range.contains(&value) { return Err(format!("{name}: expected {range:?}")); }
        }
        Ok(s)
    }

    pub fn initial() -> Self {
        #[cfg(not(feature = "room-dev"))]
        match Self::parse(include_bytes!("room.json")) {
            Ok(settings) => return settings,
            Err(e) => eprintln!("room.json: {e}"),
        }
        // Also used during the first asynchronous load in room-dev.
        Self {
            hour: None, daylight: 1., lamp_strength: 1., ceiling_strength: None, fov_degrees: 65.89,
            mouse_sensitivity: 0.0026, walk_mps: 1.95, sprint_mps: 3.6, reach_m: 1.85,
            agent_mps: 1.14, agent_stride_m: 1.01, agent_pause_seconds: 3.5,
            agent_routine:Vec::new(),
            wheel: Wheel { scale: 1., accent: [255,195,100], open_ms: 200, slide_ms: 180 },
            gesture: Gesture { sip_tilt_degrees: 52.71, mug_lift_m: 0.065,
                bed_pitch_degrees: -53.86, chair_pitch_degrees: -9.17 },
        }
    }
}
