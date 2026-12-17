//! An opt-in bed rest that never takes ownership of an invitation or carry.
use super::super::{home, navigation::Floor, walk::FOOT};
use super::{gesture_library as clips, transition::ease, Room, Vec3};
use crate::ui::{dance::Motion, rig::RelaxPose};
#[derive(Default)]
pub(super) struct Lounge {
    active: bool,
    age: f32,
    settled: f32,
    gaze: Vec3,
    attention: f32,
}
impl Room {
    pub(in crate::ui::game) fn room_can_lounge(&self) -> bool {
        clips::lounge().is_some()
            && self.seat.is_none()
            && self.free_to_stand()
            && !self.invite
            && !self.leisure.wall.active()
            && !self.room_texting()
            && !self.leisure_blocked()
            && !self.visit_busy()
            && !self.thanking()
    }
    pub(in crate::ui::game) fn room_try_lounge(&self) -> bool {
        let mut b = [0u8];
        self.room_can_lounge() && getrandom::fill(&mut b).is_ok() && b[0] < 64
    }
    pub(in crate::ui::game) fn room_start_lounge(&mut self) -> Result<(), String> {
        if !self.room_can_lounge()
            || Floor::new(self)
                .route(self.resident.position, &[FOOT])
                .is_none()
        {
            return Err("Bed unavailable".into());
        }
        self.leisure.quiet.free = 0.;
        self.resident.resting = true;
        self.resident.redirect();
        self.leisure.lounge = Lounge {
            active: true,
            ..Default::default()
        };
        Ok(())
    }
    pub(in crate::ui::game) fn room_end_lounge(&mut self) {
        if self.leisure.lounge.active {
            self.resident.resting = false;
        }
        self.leisure.lounge = Default::default();
    }
    pub(super) fn lounge_tick(&mut self, free: bool, dt: f32) -> bool {
        let s = &mut self.leisure.lounge;
        if !s.active {
            return false;
        }
        let dt = dt.clamp(0., 0.06);
        if free {
            s.age += dt;
            if self.resident.bed >= 1. {
                s.settled += dt;
            }
        }
        let here = home::zone(self.eye) == "bedroom";
        if here {
            let blend = if s.attention < 0.001 {
                1.
            } else {
                1. - (-dt * 9.).exp()
            };
            s.gaze = s.gaze.lerp(self.eye, blend);
        }
        s.attention = (s.attention + if here { dt * 2. } else { -dt * 3. }).clamp(0., 1.);
        if s.settled >= 16.
            || s.age > 55.
            || self.seat.is_some()
            || self.invite
            || self.carry.is_some()
            || self.drink.service.is_some()
        {
            self.resident.resting = false;
        }
        if !self.resident.resting && self.resident.bed <= 0. {
            self.room_end_lounge();
            return false;
        }
        true
    }
    pub(super) fn lounge_pose(
        &self,
        pose: Option<RelaxPose>,
    ) -> Option<(&'static Motion, f32, Vec3, f32)> {
        let s = &self.leisure.lounge;
        let support = pose.filter(|p| s.active && p.bed && p.time > 0.72)?;
        let target = support.rotation().inverse() * (s.gaze - support.pivot) / self.actor_scale();
        Some((
            clips::lounge()?,
            ease((support.time - 0.72) / 0.28),
            target,
            ease(s.attention),
        ))
    }
}
#[test]
fn lounge_releases_gaze_across_door_and_rises() {
    let mut r = Room::default();
    r.resident.position = FOOT;
    r.resident.yaw = std::f32::consts::PI;
    r.resident.resting = true;
    r.leisure.lounge.active = true;
    r.eye = Vec3::new(0., 1.62, 0.);
    for _ in 0..270 {
        r.lounge_tick(true, 1. / 60.);
        r.advance_resident(1. / 60., true, true, true, true, 0.);
    }
    assert!(r.resident.bed >= 1. && r.leisure.lounge.attention >= 1.);
    r.eye.z = 4.;
    for _ in 0..30 {
        r.lounge_tick(true, 1. / 60.);
    }
    assert_eq!(r.leisure.lounge.attention, 0.);
    assert_eq!(r.leisure.lounge.gaze.z, 0.);
    for _ in 0..1220 {
        r.lounge_tick(true, 1. / 60.);
        r.advance_resident(1. / 60., true, true, true, true, 0.);
    }
    assert!(!r.resident.resting && !r.leisure.lounge.active && r.resident.bed == 0.);
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn desktop_stroke_keeps_bed_pose() {
    use crate::ui::rig::{Rig, RoomMotion};
    use crate::Target;
    clips::preload();
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut r = Room::default();
    r.resident.position = FOOT;
    r.resident.yaw = std::f32::consts::PI;
    r.resident.resting = true;
    r.resident.bed = 1.;
    r.leisure.lounge.active = true;
    let relax = r.resident.support();
    let pose = RoomMotion {
        relax,
        bed: 1.,
        room_lounge: r.lounge_pose(relax),
        ..Default::default()
    };
    assert!(pose.room_lounge.is_some());
    rig.room_pose = Some(pose);
    let mut state = crate::Companion::default();
    let mut nylon = crate::ui::nylon::Simulator::default();
    let mut skirt = crate::ui::skirt::Simulation::default();
    let mut grab = crate::ui::rig::grab::Grab::default();
    let mut frame = |state: &crate::Companion, reach| {
        rig.frame_interactive(
            None, state, reach, None, &mut nylon, &mut skirt, &mut grab, false,
        )
    };
    let before = frame(&state, None);
    let head = before.anchor(Target::Head).unwrap();
    state.press(Target::Head).unwrap();
    let mut responded = false;
    for i in 0..45 {
        state.advance(32);
        if i < 22 {
            state.stroke_head(0.7, 0.65);
        }
        if i == 22 {
            state.stop_head_stroke();
            state.release().unwrap();
        }
        let m = frame(&state, (i < 31).then_some((Target::Head, head)));
        for joint in [Target::Backside, Target::LeftFoot, Target::RightFoot] {
            let drift = m
                .anchor(joint)
                .unwrap()
                .distance(before.anchor(joint).unwrap())
                / m.metre;
            assert!(drift < 0.005, "{joint:?} drift {drift} at frame {i}");
        }
        let delta = m.anchor(Target::Head).unwrap().distance(head) / m.metre;
        assert!(delta < 0.08, "head jumped {delta} at frame {i}");
        responded |= delta > 0.0001;
    }
    assert!(responded);
}

#[cfg(feature = "vr")]
#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_bed_and_thanks() {
    use super::super::vr::reactions::Interaction;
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
    if clips::thanks().is_some() {
        r.emit_interaction(Interaction::Gratitude);
        for _ in 0..40 {
            r.thanks_tick(true, 0.04);
        }
        assert!(r.thanks_clip().is_some());
        rig.room_pose = Some(RoomMotion {
            room_gesture: r.thanks_clip(),
            vr_thanks_blush: r.thanks_blush(),
            ..base
        });
        let m = rig.frame(None, &state, None);
        assert!((m.blush - 0.28).abs() < 0.001);
        for _ in 0..20 {
            r.thanks_tick(false, 0.04);
        }
        assert!(r.thanks_clip().is_none());
    }
    if clips::lounge().is_none() {
        return;
    }
    r.resident.position = FOOT;
    r.resident.dimensions = rig.room_dimensions();
    r.resident.yaw = std::f32::consts::PI;
    r.resident.resting = true;
    r.resident.bed = 1.;
    r.leisure.lounge.active = true;
    let relax = r.resident.support();
    let mut scores = Vec::new();
    for z in [4., -0.65] {
        r.eye = Vec3::new(0.6, 1.58, z);
        for _ in 0..36 {
            r.lounge_tick(true, 0.02);
        }
        rig.room_pose = Some(RoomMotion {
            relax,
            bed: 1.,
            room_lounge: r.lounge_pose(relax),
            ..base
        });
        let m = rig.frame(None, &state, None);
        let tr = r.avatar_transform(&m, 0.);
        let at = |i: usize| tr.transform_point3(m.vr_bones[i].unwrap().w_axis.truncate());
        let f = tr
            .transform_vector3(m.head_axes.unwrap() * Vec3::Z)
            .normalize();
        let score = f.dot((Vec3::new(0.6, 1.58, -0.65) - at(5)).normalize());
        scores.push(score);
        eprintln!(
            "lounge head {:?} hips {:?} elbow {:?} foot {:?} gaze {score}",
            at(5),
            at(0),
            at(12),
            at(20)
        );
        assert!(at(5).z > at(0).z + 0.25 && at(20).z < at(0).z - 0.5);
        assert!(at(5).y > 0.67 && at(5).y < 1.3);
    }
    assert!(scores[1] >= scores[0] - 0.01 && scores[1] > 0.5);
}
