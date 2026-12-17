//! Shared voluntary rests. Reuse the apartment's normal approach, seat
//! support and reverse path. The short loop starts once weight is supported.
use super::super::{
    furniture::{BED_FRAME, SOFA},
    navigation::Floor,
    rest::Rest,
};
use super::{gesture_library as clips, transition::ease, Object, Room, Vec3};
use crate::ui::{dance::Motion, rig::RoomMotion};
type Layer = (&'static Motion, f32, f32);
#[derive(Default)]
pub(super) struct Quiet {
    standing: f32,
    pub(super) free: f32,
    bed_first: bool,
    pub(super) wall_next: bool,
    pub(super) phone_next: bool,
}
impl Room {
    pub(in crate::ui) fn room_standing_clip(&mut self, pose: RoomMotion, dt: f32) -> Option<Layer> {
        let clip = clips::idle()?;
        let visiting = self.visit_busy();
        let clock = &mut self.leisure.quiet.standing;
        if pose.idle <= 0.
            || pose.pivot.is_some()
            || pose.relax.is_some()
            || pose.bed > 0.
            || pose.perch.is_some()
            || pose.fixture.is_some()
            || pose.carry.is_some()
            || pose.serving.is_some()
            || pose.chess_reach.is_some()
            || visiting
        {
            *clock = 0.;
            return None;
        }
        *clock = (*clock + dt.clamp(0., 0.06)) % clip.duration;
        let w = pose.idle * (1. - pose.weight) * (1. - pose.preload.abs());
        Some((clip, *clock, w.clamp(0., 1.)))
    }
    pub(in crate::ui::game) fn room_beside_available(&self) -> bool {
        clips::beside().is_some()
    }
    pub(super) fn beside_gaze(&self) -> Option<(Vec3, f32)> {
        let slot = self.resident.rest?;
        if !slot.beside_turn || slot.kind != super::super::Action::Beside {
            return None;
        }
        clips::turned(slot.edge_side_positive())?;
        let support = self.resident.support()?;
        let target = support.rotation().inverse() * (self.eye - support.pivot) / self.actor_scale();
        Some((target, ease((slot.progress - 0.37) / 0.28)))
    }
    pub(in crate::ui) fn room_sitting_clip(&self) -> Option<Layer> {
        let slot = self.resident.rest?;
        if slot.kind == super::super::Action::Beside {
            let w = ease((slot.progress - 0.24) / 0.28);
            let clip = if slot.beside_turn {
                clips::turned(slot.edge_side_positive())
            } else {
                None
            };
            return Some((clip.or_else(clips::beside)?, 0., w));
        }
        let (_, elapsed) = slot.solo?;
        let clip = clips::sitting()?;
        let weight = ease((slot.progress - 0.18) / 0.16);
        (weight > 0.).then_some((clip, elapsed % clip.duration, weight))
    }
    pub(in crate::ui::game) fn room_rest_places(&self) -> [(&'static str, Object, Vec3); 2] {
        // Edge Y is the difference from the standard sofa seat support.
        let mut places = [
            (
                "sofa_edge",
                Object::Sofa,
                Vec3::new(SOFA.x + 0.473, 0., SOFA.z),
            ),
            (
                "bed_edge",
                Object::Bed,
                Vec3::new(
                    BED_FRAME.x + 0.51,
                    2. * BED_FRAME.y + 0.094 - (SOFA.y + 0.022),
                    BED_FRAME.z,
                ),
            ),
        ];
        if self.leisure.quiet.bed_first {
            places.reverse()
        }
        places
    }
    pub(in crate::ui::game) fn room_can_sit(&self, object: Object) -> bool {
        clips::sitting().is_some()
            && self.seat.is_none()
            && !self.invite
            && !self.leisure_blocked()
            && self.free_to_stand()
            && !self.leisure.wall.active()
            && !self.leisure.texting.active()
            && !self.visit_busy()
            && matches!(object, Object::Sofa | Object::Bed)
    }
    pub(in crate::ui::game) fn room_start_sit(
        &mut self,
        object: Object,
        edge: Vec3,
    ) -> Result<(), String> {
        let mut stop = edge + Vec3::X * 0.585;
        stop.y = 0.;
        if !self.room_can_sit(object)
            || Floor::new(self)
                .route(self.resident.position, &[stop])
                .is_none()
        {
            return Err("Seat unavailable".into());
        }
        self.resident.stop_walking();
        self.resident.rest = Some(Rest::seated(object, edge));
        self.leisure.quiet.free = 0.;
        self.leisure.quiet.bed_first = object == Object::Sofa;
        self.leisure.quiet.wall_next = true;
        Ok(())
    }
    pub(in crate::ui::game) fn room_quiet_tick(&mut self, free: bool, dt: f32) {
        let q = &mut self.leisure.quiet.free;
        if free && self.seat.is_none() && !self.resident.resting && self.resident.bed == 0. {
            *q += dt.clamp(0., 0.06)
        } else if self.seat.is_some()
            || self.invite
            || self.interactions.reserved()
            || self.resident.rest.is_some()
            || self.resident.resting
        {
            *q = 0.
        }
    }
    pub(in crate::ui::game) fn room_due_rest(&self) -> bool {
        self.leisure.quiet.free >= 45.
    }
}
#[test]
fn voluntary_seats_reverse_to_aisle() {
    for (id, object, edge) in Room::default().room_rest_places() {
        let mut r = Room::default();
        let mut start = edge + Vec3::new(0.585, 0., 0.42);
        start.y = 0.;
        r.resident.position = start;
        r.resident.rest = Some(Rest::seated(object, edge));
        for _ in 0..600 {
            r.advance_resident(1. / 60., true, true, true, true, 0.);
            if r.resident.rest.is_some_and(|s| s.progress >= 0.34) {
                break;
            }
        }
        let pose = r
            .resident
            .support()
            .unwrap_or_else(|| panic!("{id} could not sit at {edge:?} from {start:?}"));
        assert!((pose.pivot.y - edge.y - 0.612).abs() < 0.02 && pose.sit > 0.99);
        for _ in 0..860 {
            r.advance_resident(1. / 60., true, true, true, true, 0.);
        }
        assert!(r.resident.rest.is_none());
    }
}

#[cfg(feature = "vr")]
#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_idle_seat_and_dance() {
    use crate::ui::{dance::Catalog, rig::Rig};
    clips::preload();
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut state = crate::Companion::default();
    let mut room = Room::default();
    let base = RoomMotion {
        vr_contact_enabled: true,
        idle: 1.,
        ..Default::default()
    };
    rig.room_pose = Some(base);
    let initial = rig.frame(None, &state, None);
    if let Some(clip) = clips::idle() {
        for t in [0., 6., 8.5, clip.duration] {
            rig.room_pose = Some(RoomMotion {
                room_standing: Some((clip, t, 1.)),
                ..base
            });
            let m = rig.frame(None, &state, None);
            for b in [16, 20] {
                let d = (m.vr_bones[b].unwrap().w_axis - initial.vr_bones[b].unwrap().w_axis)
                    .length()
                    / m.metre;
                assert!(d < 0.045, "idle ankle drift {d}");
            }
        }
    }
    if let Some(clip) = clips::meditate() {
        for t in [0., clip.duration * 0.5, clip.duration] {
            rig.room_pose = Some(RoomMotion {
                room_meditation: Some((clip, t, 1.)),
                ..base
            });
            let m = rig.frame(None, &state, None);
            let at = |i: usize| m.vr_bones[i].unwrap().w_axis.truncate() / m.metre;
            let drop = initial.vr_bones[0].unwrap().w_axis.y / m.metre - at(0).y;
            eprintln!(
                "Meditate drop {drop} hips {:?} knees {:?} {:?} ankles {:?} {:?}",
                at(0),
                at(15),
                at(19),
                at(16),
                at(20)
            );
            assert!(drop > 0.4 && at(5).y > at(0).y + 0.3);
            assert!(at(15).x > at(16).x && at(19).x < at(20).x);
        }
    }
    if let Some(clip) = clips::look() {
        let mut turns = Vec::new();
        for t in [0., 3., 5., 8., 11., clip.duration] {
            rig.room_pose = Some(RoomMotion {
                room_look: Some((clip, t, 1.)),
                ..base
            });
            let m = rig.frame(None, &state, None);
            turns.push(m.head_axes.unwrap() * Vec3::Z);
            for b in [16, 20] {
                let d = (m.vr_bones[b].unwrap().w_axis - initial.vr_bones[b].unwrap().w_axis)
                    .length()
                    / m.metre;
                assert!(d < 0.065, "look ankle drift {d}");
            }
        }
        assert!(turns.iter().any(|d| d.distance(turns[0]) > 0.2));
    }
    if let Some(clip) = clips::sitting() {
        for (_, object, edge) in room.room_rest_places() {
            let mut slot = Rest::seated(object, edge);
            slot.progress = 0.34;
            room.resident.rest = Some(slot);
            room.resident.position = Vec3::new(edge.x + 0.585, 0., edge.z);
            room.resident.yaw = std::f32::consts::FRAC_PI_2;
            let mut feet = Vec::new();
            for t in [0., 0.4, 1., 1.7, clip.duration] {
                rig.room_pose = Some(RoomMotion {
                    room_rest_clip: Some((clip, t, 1.)),
                    relax: room.resident.support(),
                    idle: 0.,
                    ..base
                });
                let m = rig.frame(None, &state, None);
                let delta = (m.vr_bones[16].unwrap().w_axis - m.vr_bones[0].unwrap().w_axis)
                    .truncate()
                    / m.metre;
                assert!(
                    delta.is_finite() && delta.z > 0.08 && delta.y > -0.65,
                    "seat foot {delta:?}"
                );
                feet.push(delta);
            }
            eprintln!("seated feet {feet:?}");
            assert!(feet[0].distance(feet[1]) > 0.15);
        }
    }
    let file = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("OpenANImates/dances/dances.json");
    if file.exists() {
        let catalog = Catalog::load(&file).unwrap();
        if let Some((_, i)) = catalog.names().into_iter().find(|(k, _)| k == "тверк") {
            let (clip, _) = catalog.open(i).unwrap();
            assert!(clip.compatible(&rig));
            rig.room_pose = Some(RoomMotion {
                vr_contact_enabled: true,
                ..Default::default()
            });
            state.dance().unwrap();
            for t in [0., 4., 8., 12., clip.duration] {
                state.advance(500);
                let m = rig.frame_motion(None, &state, None, Some(&clip.sample(t)));
                assert!(m.vr_bones.iter().flatten().all(|b| b.is_finite()));
            }
            eprintln!("catalog dance {:.2}s validated", clip.duration);
        }
    }
}

#[cfg(feature = "vr")]
#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_beside_both_sides() {
    use super::super::Action;
    use crate::ui::rig::Rig;
    clips::preload();
    if clips::turned(true).is_none() || clips::turned(false).is_none() {
        return;
    }
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let state = crate::Companion::default();
    for z in [6.5, 7.45, 8.4] {
        let mut r = Room::default();
        r.seat = Some(Object::Sofa);
        r.sitting = 1.;
        r.standing = Vec3::new(1.95, 1.58, z);
        r.hips = r.home.sit(r.standing);
        r.eye = r.seated_eye(Object::Sofa);
        r.resident.position = Vec3::new(2.36, 0., 7.63);
        r.interactions.recline_rig = true;
        r.advance_scene(0., true);
        r.invite_rest(Action::Beside);
        let initial = r.resident.rest.unwrap().beside_turn;
        for _ in 0..900 {
            r.advance_resident(1. / 60., true, true, true, true, 0.);
            let slot = r.resident.rest.unwrap();
            assert_eq!(initial, slot.beside_turn);
            if slot.progress >= 1. {
                break;
            }
        }
        let slot = r.resident.rest.as_mut().unwrap();
        assert!(slot.progress >= 1.);
        slot.beside_turn = true;
        let support = r.resident.support().unwrap();
        let gaze = r.beside_gaze().unwrap();
        rig.room_pose = Some(RoomMotion {
            vr_contact_enabled: true,
            relax: Some(support),
            room_rest_clip: r.room_sitting_clip(),
            room_beside_gaze: Some(gaze),
            ..Default::default()
        });
        let m = rig.frame(None, &state, None);
        let tr = r.avatar_transform(&m, 0.);
        let head = tr.transform_point3(m.vr_bones[5].unwrap().w_axis.truncate());
        let aim = tr
            .transform_vector3(m.head_axes.unwrap() * Vec3::Z)
            .normalize();
        let score = aim.dot((r.eye - head).normalize());
        eprintln!(
            "beside z {z} head {head:?} target {:?} alignment {score}",
            r.eye
        );
        assert!(score > 0.80);
        r.resident.rest.as_mut().unwrap().beside_turn = false;
        assert!(r.beside_gaze().is_none());
        r.release_rest();
        for _ in 0..210 {
            r.advance_resident(1. / 60., true, true, true, true, 0.);
        }
        assert!(r.resident.rest.is_none());
    }
}
