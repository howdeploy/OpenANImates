//! Personal PCVR preferences. Never scale the physical tracking space.
use super::{egui, Room};
mod options;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    pub audio: crate::ui::vr_audio::Mode,
    pub offset_cm: i32,
    menu_cm: i32,
    pub render_percent: u32,
    phone_degrees: i32,
    eye_cm: i32,
    height_pending: bool,
    companion_percent: i32,
    pub smooth: bool,
    pub physics: bool,
    pub solid_controllers: bool,
    degrees: i32,
    speed: i32,
    strength: i32,
}
const MENU_RANGE: std::ops::RangeInclusive<i32> = 50..=100;
impl Preferences {
    pub(super) fn phone_pitch(self) -> f32 {
        (self.phone_degrees.clamp(-30, 60) as f32).to_radians()
    }
    fn read(data: &[u8]) -> serde_json::Result<Self> {
        let value: serde_json::Value = serde_json::from_slice(data)?;
        let legacy = value.get("height_pending").is_none();
        let mut prefs: Self = serde_json::from_value(value)?;
        // Previously a moved slider could save a target without applying it.
        if legacy && prefs.eye_cm != Self::default().eye_cm && prefs.offset_cm == 0 {
            prefs.height_pending = true;
        }
        Ok(prefs)
    }
    fn calibrate(&mut self, current: f32, applied: f32) {
        self.height_pending = false;
        self.offset_cm =
            (self.eye_cm - ((current - applied) * 100.).round() as i32).clamp(-80, 100);
    }
    pub(super) fn menu_depth(self) -> f32 {
        self.menu_cm.clamp(*MENU_RANGE.start(), *MENU_RANGE.end()) as f32 * 0.01
    }
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            audio: Default::default(),
            offset_cm: 0,
            menu_cm: 75,
            phone_degrees: 12,
            eye_cm: 165,
            height_pending: false,
            render_percent: 100,
            companion_percent: 106,
            smooth: false,
            physics: true,
            solid_controllers: true,
            degrees: 30,
            speed: 90,
            strength: 0,
        }
    }
}
#[derive(Default)]
pub(super) struct Comfort {
    pub prefs: Preferences,
    pub applied: f32,
    pub dt: f32,
    pub moved: bool,
    pub shade: f32,
    loaded: bool,
    error: Option<String>,
}
fn path() -> Result<std::path::PathBuf, String> {
    Ok(dirs::config_dir()
        .ok_or("APPDATA")?
        .join("OpenANImates")
        .join("vr-comfort.json"))
}
impl Comfort {
    pub fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        self.error = (|| {
            let file = path()?;
            if !file.exists() {
                return Ok(());
            }
            let mut p: Preferences =
                Preferences::read(&std::fs::read(file).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            p.menu_cm = p.menu_cm.clamp(*MENU_RANGE.start(), *MENU_RANGE.end());
            p.offset_cm = p.offset_cm.clamp(-80, 100);
            p.eye_cm = p.eye_cm.clamp(100, 210);
            p.phone_degrees = p.phone_degrees.clamp(-30, 60);
            p.companion_percent = p.companion_percent.clamp(90, 120);
            p.degrees = p.degrees.clamp(10, 90);
            p.speed = p.speed.clamp(30, 240);
            p.strength = p.strength.clamp(0, 100);
            self.prefs = p;
            Ok::<_, String>(())
        })()
        .err();
    }
    pub(super) fn apply_pending_height(&mut self, current: f32, applied: f32) {
        if self.prefs.height_pending && current.is_finite() {
            self.prefs.calibrate(current, applied);
            if self.loaded {
                self.error = self.save().err();
            }
        }
    }
    fn save(&self) -> Result<(), String> {
        let file = path()?;
        std::fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(
            file,
            serde_json::to_vec_pretty(&self.prefs).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }
    pub fn advance(&mut self, dt: f32) {
        self.dt = dt.clamp(0., 0.05);
        let target = if self.moved {
            self.prefs.strength as f32 * 0.01
        } else {
            0.
        };
        self.shade += (target - self.shade) * (1. - (-12. * self.dt).exp());
        if self.shade < 0.003 {
            self.shade = 0.;
        }
        self.moved = false;
    }
    pub fn angle(&self, x: f32, latch: &mut bool) -> f32 {
        if x.abs() < 0.35 {
            *latch = false;
        }
        if self.prefs.smooth {
            -x.signum()
                * ((x.abs() - 0.2) / 0.8).clamp(0., 1.)
                * (self.prefs.speed as f32).to_radians()
                * self.dt
        } else if !*latch && x.abs() > 0.75 {
            *latch = true;
            -x.signum() * (self.prefs.degrees as f32).to_radians()
        } else {
            0.
        }
    }
}
impl Room {
    pub(in crate::ui::game) fn vr_companion_scale(&self) -> f32 {
        if self.vr_active() {
            self.vr.comfort.prefs.companion_percent as f32 * 0.01
        } else {
            1.
        }
    }
    pub(in crate::ui) fn vr_options(&mut self, ui: &mut egui::Ui) {
        use crate::ui::vr_audio;
        let active = self.vr.active();
        let standing = active && self.vr.origin.is_some() && self.seat.is_none();
        let status = options::Status {
            active,
            standing_cm: standing.then_some(self.vr.head.w_axis.y * 100.),
            headset: if active { vr_audio::headset() } else { None },
            english: crate::ui::i18n::language() == crate::profile::UiLanguage::En,
        };
        let c = &mut self.vr.comfort;
        c.load();
        let old = c.prefs;
        let p = &mut c.prefs;
        if options::show(ui, p, status) {
            self.vr.items = Default::default();
        }
        if active && old.audio != p.audio {
            vr_audio::set_mode(p.audio);
        }
        if old != *p {
            if old.physics != p.physics {
                self.vr.items = Default::default();
            }
            c.error = c.save().err();
        }
        if let Some(e) = &c.error {
            ui.colored_label(egui::Color32::LIGHT_RED, e);
        }
    }
}

pub(super) fn vignette(screen: egui::Rect, opacity: f32) -> egui::ClippedPrimitive {
    let mut mesh = egui::Mesh::default();
    for (r, alpha) in [
        (0.51, 0.),
        (0.68, 0.12),
        (0.96, 0.94),
        (1.05, 1.),
        (1.5, 1.),
    ] {
        let start = mesh.vertices.len() as u32;
        for i in 0..64 {
            let dir = egui::Vec2::angled(i as f32 * std::f32::consts::TAU / 64.);
            mesh.colored_vertex(
                screen.center() + dir * screen.size() * (0.5 * r),
                egui::Color32::from_black_alpha((alpha * opacity * 255.) as u8),
            );
            if start > 0 {
                let a = start + i;
                let b = start + (i + 1) % 64;
                mesh.add_triangle(a - 64, a, b);
                mesh.add_triangle(a - 64, b, b - 64);
            }
        }
    }
    egui::ClippedPrimitive {
        clip_rect: screen,
        primitive: egui::epaint::Primitive::Mesh(mesh),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_profiles_load_with_comfortable_menu_depth() {
        let p: Preferences = serde_json::from_str(r#"{"offset_cm":10}"#).unwrap();
        assert_eq!(p.menu_depth(), 0.75);
        assert_eq!(p.offset_cm, 10);
        assert!(p.solid_controllers);
        let saved = serde_json::to_string(&Preferences {
            solid_controllers: false,
            ..p
        })
        .unwrap();
        assert!(
            !serde_json::from_str::<Preferences>(&saved)
                .unwrap()
                .solid_controllers
        );
        for (cm, depth) in [(0, 0.5), (85, 0.85), (120, 1.)] {
            let pref = Preferences { menu_cm: cm, ..p };
            let saved = serde_json::to_string(&pref).unwrap();
            assert!(
                (serde_json::from_str::<Preferences>(&saved)
                    .unwrap()
                    .menu_depth()
                    - depth)
                    .abs()
                    < 0.0001
            );
        }
    }
    #[test]
    fn calibration_is_absolute_and_repeatable() {
        let mut p = Preferences::default();
        p.eye_cm = 172;
        p.calibrate(1.47, 0.);
        assert_eq!(p.offset_cm, 25);
        p.calibrate(1.72, 0.25);
        assert_eq!(p.offset_cm, 25);
        assert_eq!(Room::default().vr_companion_scale(), 1.);
    }
    #[test]
    fn target_height_lifts_both_hands_once_and_allows_crouching() {
        use super::super::{Input, Mat4, Vec3, Vr};
        for floor in [true, false] {
            let mut vr = Vr::default();
            vr.comfort.prefs = Preferences::read(br#"{"eye_cm":186,"offset_cm":0}"#).unwrap();
            let raw = if floor { 1.38 } else { 0. };
            let mut input = Input::default();
            for pad in &mut input.pads {
                pad.grip = Some(Mat4::from_translation(Vec3::Y * (raw - 0.44)));
            }
            let eye = Vec3::Y * 1.38;
            let pose = Mat4::from_translation(Vec3::Y * raw);
            vr.track(pose, eye, 0., floor, Some(input));
            vr.settings.pose = Some(Mat4::from_translation(Vec3::Y * 1.28));
            vr.comfort.apply_pending_height(1.38, 0.);
            let (at, _) = vr.track(pose, eye, 0., floor, Some(input));
            assert!((at.y - 1.86).abs() < 0.001);
            for pad in vr.input.pads {
                assert!((pad.grip.unwrap().w_axis.y - 1.42).abs() < 0.001);
            }
            assert!((vr.settings.pose.unwrap().w_axis.y - 1.76).abs() < 0.001);
            vr.comfort.apply_pending_height(1.56, 0.48);
            let (lean, _) = vr.track(
                Mat4::from_translation(Vec3::Y * (raw - 0.30)),
                at,
                0.,
                floor,
                None,
            );
            assert!((lean.y - 1.56).abs() < 0.001);
            let saved = serde_json::to_vec(&vr.comfort.prefs).unwrap();
            assert!(!Preferences::read(&saved).unwrap().height_pending);
        }
    }
    #[test]
    fn height_offset_moves_tracking_space_once() {
        use super::super::{Mat4, Vec3, Vr};
        for floor in [true, false] {
            let mut vr = Vr::default();
            let eye = Vec3::Y * 1.6;
            let raw = Mat4::from_translation(if floor { eye } else { Vec3::ZERO });
            vr.comfort.prefs.offset_cm = 20;
            let (mut current, _) = vr.track(raw, eye, 0., floor, None);
            for reset in [false, true, false] {
                if reset {
                    vr.origin = None;
                }
                current = vr.track(raw, current, 0., floor, None).0;
                assert!((current.y - 1.8).abs() < 0.0001);
            }
            vr.comfort.prefs.offset_cm = 0;
            assert!((vr.track(raw, current, 0., floor, None).0.y - 1.6).abs() < 0.0001);
        }
    }
    #[test]
    fn snap_rearms_and_smooth_integrates() {
        let mut c = Comfort::default();
        let mut latch = false;
        assert_eq!(c.angle(1., &mut latch), -30f32.to_radians());
        assert_eq!(c.angle(1., &mut latch), 0.);
        c.angle(0., &mut latch);
        assert!(c.angle(-1., &mut latch) > 0.);
        c.prefs.smooth = true;
        c.advance(0.01);
        assert!((c.angle(1., &mut latch) * 100. + 90f32.to_radians()).abs() < 0.0001);
    }
    #[test]
    fn vignette_fades_after_steps() {
        let mut c = Comfort::default();
        c.prefs.strength = 85;
        c.moved = true;
        c.advance(0.05);
        assert!(c.shade > 0.);
        for _ in 0..20 {
            c.advance(0.05);
        }
        assert_eq!(c.shade, 0.);
    }
}
