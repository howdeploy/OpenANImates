//! An animated prop, independent of the player's phone, OS, and pickups.
use super::{gesture_library as clips, transition::Transition, Mat4, Model, Room, Vec3};
impl Room {
    pub(in crate::ui::game) fn room_texting(&self) -> bool {
        self.leisure.texting.active()
    }
    pub(in crate::ui::game) fn room_phone_next(&self) -> bool {
        self.leisure.quiet.phone_next
    }
    pub(in crate::ui::game) fn room_text_target(&self, standing: bool) -> Option<bool> {
        if self.room_texting() {
            return Some(true);
        }
        (standing
            && clips::texting().is_some()
            && self.free_to_stand()
            && self.seat.is_none()
            && !self.leisure.wall.active()
            && !self.leisure_blocked()
            && !self.invite
            && !self.visit_busy()
            && !self.resident.walking()
            && !self.resident.focused())
        .then_some(false)
    }
    pub(in crate::ui::game) fn room_set_texting(&mut self, start: bool) -> Result<(), String> {
        if start {
            let clip = clips::texting().ok_or("Missing texting clip")?;
            self.resident.stop_walking();
            self.leisure.texting = Transition::start(clip.duration);
            self.leisure.quiet.free = 0.;
            self.leisure.quiet.phone_next = false;
        } else {
            self.leisure.texting.interrupt()
        }
        Ok(())
    }
    pub(in crate::ui) fn room_text_tick(&mut self, free: bool, dt: f32) -> bool {
        if !self.room_texting() {
            return false;
        }
        if !free
            || !self.free_to_stand()
            || self.leisure_blocked()
            || self.invite
            || self.seat.is_some()
            || self.chess.viewing()
        {
            self.leisure.texting.interrupt()
        }
        self.leisure.texting.advance(dt);
        self.room_texting()
    }
    pub(in crate::ui) fn room_text_clip(
        &self,
    ) -> Option<(&'static crate::ui::dance::Motion, f32, f32)> {
        let (t, w) = self.leisure.texting.sample()?;
        Some((clips::texting()?, t, w))
    }
    pub(in crate::ui::game) fn room_companion_phone(
        &self,
        m: &Model,
        transform: Mat4,
    ) -> Option<Mat4> {
        let (clip, t, w) = self.room_text_clip()?;
        if t < 0.53 || t > clip.duration - 0.8 || w < 0.65 || self.leisure_blocked() {
            return None;
        }
        let fallback = || {
            let wrist = transform.transform_point3(m.anchor(crate::Target::RightHand)?);
            let head = transform.transform_point3(m.anchor(crate::Target::Head)?);
            Some((wrist, head, wrist, None::<Vec3>, None::<Vec3>))
        };
        #[cfg(feature = "vr")]
        let detailed = || {
            let point =
                |i: usize| Some(transform.transform_point3(m.vr_bones[i]?.w_axis.truncate()));
            let wrist = point(13)?;
            let head = point(5)?;
            let [index, little, _] = m
                .vr_grip_points
                .map(|p| p.map(|v| transform.transform_point3(v)));
            let grip = match (index, little) {
                (Some(a), Some(b)) => a.lerp(b, 0.5),
                _ => transform.transform_point3(m.vr_palms[1]?),
            };
            Some((wrist, head, grip, index, little))
        };
        #[cfg(feature = "vr")]
        let (wrist, head, grip, index, little) = detailed().or_else(fallback)?;
        #[cfg(not(feature = "vr"))]
        let (wrist, head, grip, index, little) = fallback()?;
        let normal = (head - grip).try_normalize()?;
        let up = index
            .zip(little)
            .and_then(|(a, b)| (a - b).try_normalize())
            .unwrap_or(Vec3::Y);
        let x = up.cross(normal).try_normalize()?;
        let z = x.cross(normal);
        let centre = grip + normal * 0.008 - z * 0.068 + (wrist - grip) * 0.12;
        let phone = Mat4::from_cols(
            x.extend(0.),
            normal.extend(0.),
            z.extend(0.),
            centre.extend(1.),
        );
        phone.is_finite().then_some(phone)
    }
}
#[cfg(feature = "vr")]
#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_texting_and_static_poses() {
    use crate::ui::rig::{Rig, RoomMotion};
    clips::preload();
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut r = Room::default();
    let state = crate::Companion::default();
    let base = RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    };
    if clips::texting().is_some() {
        r.room_set_texting(true).unwrap();
        let original = r.phone_pose().0;
        for i in 0..370 {
            r.room_text_tick(true, 0.05);
            if i % 40 != 0 {
                continue;
            }
            rig.room_pose = Some(RoomMotion {
                room_gesture: r.room_text_clip(),
                ..base
            });
            let m = rig.frame(None, &state, None);
            let tr = r.avatar_transform(&m, 0.);
            let phone = r.room_companion_phone(&m, tr);
            if i == 0 || i >= 360 {
                assert!(phone.is_none());
                continue;
            }
            let model = phone.unwrap();
            let local = |v: Vec3| model.inverse().transform_point3(tr.transform_point3(v));
            let thumb = local(m.vr_grip_points[2].unwrap());
            eprintln!("texting thumb {thumb:?}");
            assert!(local(m.vr_bones[5].unwrap().w_axis.truncate()).y > 0.15);
            assert!(local(m.vr_palms[1].unwrap()).length() < 0.14);
            assert!(
                thumb.x.abs() < 0.039 && thumb.z.abs() < 0.069 && (0.005..0.045).contains(&thumb.y)
            );
        }
        assert_eq!(original, r.phone_pose().0);
        r.room_text_tick(false, 0.06);
        assert!(!r.room_texting());
    }
    for clip in [clips::beside(), clips::wall()].into_iter().flatten() {
        rig.room_pose = Some(RoomMotion {
            room_rest_clip: Some((clip, 0., 1.)),
            ..base
        });
        let m = rig.frame(None, &state, None);
        let p = |i: usize| m.vr_bones[i].unwrap().w_axis.truncate() / m.metre;
        eprintln!(
            "static pose feet {:?} {:?} hands {:?} {:?}",
            p(16) - p(0),
            p(20) - p(0),
            p(9) - p(0),
            p(13) - p(0)
        );
        assert!(p(16).is_finite() && p(20).is_finite());
    }
}
