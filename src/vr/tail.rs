//! Grip intent against posed tail links. No tail ownership or stretching.
use super::super::companion::{Action, Observation};
use super::{reactions::Interaction, Mat4, Model, Room, Vec3};
use crate::ui::rig::RoomMotion;
const DURATION: f32 = 2.65;
#[derive(Default)]
pub(super) struct Tail {
    links: Vec<[Vec3; 2]>,
    pending: Option<Vec3>,
    requires_tail: bool,
    supported: bool,
    remaining: f32,
    layer: super::transition::Transition,
    turn: Option<(f32, f32)>,
}
impl Tail {
    pub(super) fn active(&self) -> bool {
        self.remaining > 0. || self.layer.active()
    }
    pub(super) fn start(&mut self, point: Option<Vec3>, dir: Vec3, yaw: f32, standing: bool) {
        self.remaining = DURATION;
        self.layer = Default::default();
        self.pending = point;
        self.requires_tail = point.is_some();
        self.supported = false;
        let d = dir.x.atan2(dir.z) - yaw;
        let angle = d.sin().atan2(d.cos());
        self.turn = standing.then_some((angle, 0.));
    }
    pub(super) fn seated_gesture(&mut self, duration: f32) {
        self.supported = true;
        self.turn = None;
        self.layer = super::transition::Transition::start(duration.min(3.8));
    }
    pub(super) fn interrupt(&mut self) {
        self.turn = None;
        self.layer.interrupt();
        self.remaining = self
            .remaining
            .min(0.55 * super::transition::ease((DURATION - self.remaining) / 0.34));
    }
    fn amount(&self) -> f32 {
        if !self.active() {
            return 0.;
        }
        use super::transition::ease as fade;
        fade((DURATION - self.remaining) / 0.34) * fade(self.remaining / 0.55)
    }
}
impl Room {
    pub(super) fn vr_seated_reaction(&self) -> bool {
        self.resident.rest.is_some_and(|s| s.settled_in_bath())
    }
    pub(in crate::ui) fn vr_pout(&self) -> f32 {
        self.vr
            .tail
            .amount()
            .max(self.vr.tail.layer.sample().map_or(0., |s| s.1))
    }
    pub(in crate::ui) fn vr_angry(&self) -> Option<(&'static crate::ui::dance::Motion, f32, f32)> {
        let (time, w) = self.vr.tail.layer.sample()?;
        Some((self.vr.angry?, time, w))
    }
    pub(super) fn vr_tail_tick(&mut self, m: &Model, t: Mat4, dt: f32) -> Option<Observation> {
        let blocked = self.vr_contact_blocked();
        let valid = if self.vr.tail.supported {
            self.vr_seated_reaction()
        } else {
            self.can_guide()
        };
        let interrupted = self.vr_guiding() || (self.vr.tail.layer.active() && !valid);
        let state = &mut self.vr.tail;
        state.links.clear();
        if blocked || (m.vr_tail.is_empty() && state.requires_tail) {
            *state = Tail::default();
            return None;
        }
        state.links.extend(
            m.vr_tail
                .iter()
                .map(|link| link.map(|p| t.transform_point3(p)))
                .filter(|[a, b]| {
                    a.is_finite() && b.is_finite() && (0.001..0.65).contains(&a.distance(*b))
                }),
        );
        if interrupted {
            state.interrupt();
        }
        state.layer.advance(dt);
        state.remaining = (state.remaining - dt.clamp(0., 0.06)).max(0.);
        if !state.active() {
            state.turn = None;
        }
        state
            .pending
            .take()
            .map(|p| Observation::new(Action::TailGrab, "tail", p))
    }
    pub(super) fn vr_tail_grab(&mut self, i: usize) -> bool {
        if self.vr_contact_blocked() || self.vr_occupied(i) || self.vr.tail.links.is_empty() {
            return false;
        }
        let dir = self.eye - self.resident.position;
        let front = glam::Quat::from_rotation_y(self.resident.yaw) * Vec3::Z;
        if dir.dot(front) > -0.035 {
            return false;
        }
        let Some(p) = self.vr.raw_grip[i].filter(|p| p.is_finite()) else {
            return false;
        };
        let Some(point) = self
            .vr
            .tail
            .links
            .iter()
            .map(|&[a, b]| {
                let d = b - a;
                a + d * ((p - a).dot(d) / d.length_squared()).clamp(0., 1.)
            })
            .filter(|v| v.distance(p) < 0.092)
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        else {
            return false;
        };
        if !self.vr.tail.active() {
            self.emit_interaction(Interaction::TailGrab { hand: i, point });
        }
        true
    }
    pub(super) fn vr_tail_step(&mut self, dt: f32) -> Option<RoomMotion> {
        let (angle, t) = self.vr.tail.turn?;
        if self.vr_guiding() || !self.can_guide() {
            self.vr.tail.turn = None;
            return None;
        }
        // Split an about-face across two planted turns, each under 90 degrees.
        let steps = (angle.abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.);
        let arc = angle / steps;
        let next = (t + dt.clamp(0., 0.05) / (0.30 + 0.20 * arc.abs())).min(steps);
        let progress = |u: f32| u.floor() + RoomMotion::turn_progress(u.fract());
        self.resident.yaw += arc * (progress(next) - progress(t));
        self.vr.tail.turn = (next < steps).then_some((angle, next));
        if next >= steps {
            if let Some(clip) = self.vr.angry {
                self.vr.tail.layer = super::transition::Transition::start(clip.duration);
            }
        }
        let mut pose = self
            .resident
            .guided_step(self.resident.position, dt, self.audio.as_ref());
        pose.pivot = Some((arc, next.fract()));
        Some(pose)
    }
    pub(super) fn anger_mark(&self, m: &Model, t: Mat4) -> Option<(Vec3, f32)> {
        let strength = self.vr.tail.amount();
        if strength < 0.01 {
            return None;
        }
        let head = t.transform_point3(m.vr_bones[5]?.w_axis.truncate());
        let (center, up, radius) = self.vr.body.crown().unwrap_or_else(|| {
            let up = t
                .transform_vector3(m.head_axes.unwrap_or_default() * Vec3::Y)
                .normalize_or_zero();
            (head + up * 0.114, up, 0.112)
        });
        let side = up.cross(self.eye - head).normalize_or_zero();
        let beat = (self.vr.tail.remaining * 13.).sin();
        Some((
            center + up * (radius * 0.82 + beat * 0.004) + side * (radius + 0.036),
            strength * (1. + 0.08 * beat),
        ))
    }
}

#[test]
fn rear_grip_triggers_once_turns_and_fades() {
    let mut r = Room::default();
    let mut m = Model::default();
    m.vr_tail
        .push([Vec3::new(0., 0.9, -0.23), Vec3::new(0., 0.65, -0.5)]);
    m.vr_bones[5] = Some(Mat4::from_translation(Vec3::Y * 1.5));
    r.resident.position = Vec3::ZERO;
    r.resident.yaw = 0.;
    let point = Vec3::new(0., 0.775, -0.365);
    r.vr.input.pads[1].grip = Some(Mat4::from_translation(point));
    r.vr.raw_grip[1] = Some(point);
    let dt = 1. / 90.;
    r.vr_tail_tick(&m, Mat4::IDENTITY, dt);
    r.eye = Vec3::Z;
    assert!(!r.vr_tail_grab(1));
    r.eye = Vec3::NEG_Z;
    r.vr_grab(1);
    assert!(r.vr_pauses_autonomy() && !r.vr_occupied(1));
    assert_eq!(
        r.vr_tail_tick(&m, Mat4::IDENTITY, dt).unwrap().label,
        "tail"
    );
    assert!(r.vr_tail_grab(1));
    assert!(r.vr_tail_tick(&m, Mat4::IDENTITY, dt).is_none());
    for _ in 0..140 {
        let last = r.resident.yaw;
        r.vr_tail_step(dt);
        assert!((r.resident.yaw - last).abs() < 0.065);
        r.vr_tail_tick(&m, Mat4::IDENTITY, dt);
    }
    assert!(r.resident.yaw.cos() < -0.99);
    assert_eq!(r.resident.position, Vec3::ZERO);
    assert!(r.vr_pout() > 0.95 && r.anger_mark(&m, Mat4::IDENTITY).is_some());
    for _ in 0..120 {
        r.vr_tail_tick(&m, Mat4::IDENTITY, dt);
    }
    assert_eq!(r.vr_pout(), 0.);
    assert!(!r.vr_pauses_autonomy());
}

#[test]
fn tail_respects_seat_menu_and_distance() {
    let mut r = Room::default();
    let mut m = Model::default();
    m.vr_tail.push([Vec3::ZERO, Vec3::NEG_Z * 0.4]);
    r.resident.position = Vec3::ZERO;
    r.resident.yaw = 0.;
    r.eye = Vec3::NEG_Z;
    r.resident.sit = 1.;
    r.vr_tail_tick(&m, Mat4::IDENTITY, 0.01);
    r.vr.raw_grip[0] = Some(Vec3::X);
    assert!(!r.vr_tail_grab(0));
    r.vr.raw_grip[0] = Some(Vec3::NEG_Z * 0.3);
    r.vr.quick = true;
    assert!(!r.vr_tail_grab(0));
    r.vr.quick = false;
    assert!(r.vr_tail_grab(0));
    assert!(r.vr_tail_step(0.01).is_none());
    r.vr.reset_contact();
    assert!(!r.vr.tail.active());
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_tail_grip() {
    use crate::ui::rig::{Rig, RoomMotion};
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    rig.room_pose = Some(RoomMotion {
        vr_contact_enabled: true,
        ..Default::default()
    });
    let m = rig.frame(None, &crate::Companion::default(), None);
    let mut r = Room::default();
    let rot = glam::Quat::from_rotation_y(r.resident.yaw);
    let t =
        Mat4::from_scale_rotation_translation(Vec3::splat(1. / m.metre), rot, r.resident.position);
    r.eye = r.resident.position - rot * Vec3::Z;
    r.vr_tail_tick(&m, t, 0.01);
    let Some([a, b]) = m
        .vr_tail
        .iter()
        .find(|[a, b]| a.distance(*b) > 0.01 * m.metre)
    else {
        assert!(r.vr.tail.links.is_empty());
        return;
    };
    let p = t.transform_point3(a.lerp(*b, 0.5));
    r.vr.raw_grip[0] = Some(p);
    r.vr.input.pads[0].grip = Some(Mat4::from_translation(p));
    r.vr.input.pads[0].grab = 1.;
    r.vr_grab(0);
    assert_eq!(r.vr_response(&m, t, 0.01).unwrap().label, "tail");
    assert!(!r.vr_occupied(0));
}

#[test]
#[ignore = "Set OPENANIMATES_TEST_AVATAR to a humanoid VRM"]
fn vr_local_angry_return() {
    use super::super::companion::gestures::HeadStroke;
    use crate::ui::rig::Rig;
    super::gesture_library::preload();
    let Some(clip) = super::gesture_library::angry() else {
        assert!(
            !std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
                .join("OpenANImates/gestures/angry.json")
                .exists()
        );
        return;
    };
    let path = std::env::var_os("OPENANIMATES_TEST_AVATAR").unwrap();
    let mut rig = Rig::open_for_window(std::path::Path::new(&path), true).unwrap();
    let mut r = Room::default();
    let mut m = Model::default();
    m.vr_tail.push([Vec3::ZERO, Vec3::NEG_Z * 0.2]);
    r.vr.angry = Some(clip);
    r.vr.tail.start(Some(Vec3::ZERO), Vec3::NEG_Z, 0., true);
    let mut frame = |layer| {
        rig.room_pose = Some(RoomMotion {
            vr_contact_enabled: true,
            room_gesture: layer,
            ..Default::default()
        });
        let model = rig.frame(None, &crate::Companion::default(), None);
        model.vr_palms.map(|p| p.unwrap() / model.metre)
    };
    let base = frame(None);
    let dt = 1. / 90.;
    for _ in 0..290 {
        r.vr_tail_step(dt);
        r.vr_tail_tick(&m, Mat4::IDENTITY, dt);
        if r.vr.tail.turn.is_some() {
            assert!(r.vr_angry().is_none())
        }
    }
    let crossed = frame(r.vr_angry());
    eprintln!("angry palms {base:?} -> {crossed:?}");
    assert!(crossed[0].x < crossed[1].x && crossed[0].y > base[0].y + 0.12);
    r.emit_interaction(Interaction::HeadStroke {
        hand: 1,
        started: true,
        stroke: HeadStroke {
            travel: 0.1,
            side: 1.,
        },
    });
    assert!(r.vr.gestures.pending.is_some());
    let mut last = crossed;
    for _ in 0..55 {
        r.vr_tail_tick(&m, Mat4::IDENTITY, dt);
        let now = frame(r.vr_angry());
        for i in 0..2 {
            assert!(now[i].distance(last[i]) < 0.08)
        }
        last = now;
    }
    assert!(r.vr_angry().is_none() && !r.vr.tail.active());
    assert!(last[0].distance(base[0]) < 0.01);
}

#[test]
fn agent_anger_does_not_report_a_fake_tail_grab() {
    let mut room = Room::default();
    room.emit_interaction(Interaction::AgentAnger);
    assert!(room.vr.tail.active());
    assert!(room.vr.tail.pending.is_none());
    assert!(!room.vr.tail.requires_tail);
}
