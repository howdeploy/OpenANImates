//! A single draw on settling after a walk. A cancelled activity or turning
//! in place never rolls the dice again until the next walk.
use super::super::navigation::Floor;
use super::transition::{ENTER, EXIT};
use super::Vec3;

const MEDITATION_CYCLES: f32 = 5.;
const SEATED_RATE: f32 = 3.;
// Give even a short breath clip a full 5 s inhale/exhale cycle.
fn half_cycle(clip: f32) -> f32 {
    clip.max(2.5)
}
fn meditation_duration(clip: f32) -> f32 {
    2. * MEDITATION_CYCLES * half_cycle(clip) + (ENTER + EXIT) * SEATED_RATE
}
fn meditation_sample(t: f32, clip: f32) -> f32 {
    let half = half_cycle(clip);
    let elapsed = (t - ENTER * SEATED_RATE).clamp(0., 2. * MEDITATION_CYCLES * half);
    ping_pong(elapsed, half) * (clip / half)
}
use super::{gesture_library as clips, transition::Transition, Room};
use crate::ui::{dance::Motion, rig::RoomMotion};
#[derive(Default)]
pub(super) struct Arrival {
    pending: bool,
    look: Transition,
    pub(super) meditating: bool,
}
impl Arrival {
    fn choose(
        &mut self,
        walking: bool,
        settled: bool,
        available: bool,
        draw: impl FnOnce() -> bool,
    ) -> bool {
        if !available {
            self.pending = false;
            return false;
        }
        if walking {
            self.pending = true;
            return false;
        }
        settled && std::mem::take(&mut self.pending) && draw()
    }
}
impl Room {
    pub(in crate::ui::game) fn room_meditating(&self) -> bool {
        self.leisure.arrival.meditating && self.leisure.arrival.look.active()
    }
    pub(in crate::ui) fn room_look_tick(
        &mut self,
        pose: RoomMotion,
        free: bool,
        dt: f32,
    ) -> Option<(&'static Motion, f32, f32)> {
        let available = free
            && self.free_to_stand()
            && !self.leisure_blocked()
            && !self.apartment.holds_position()
            && !self.invite
            && !self.chess.viewing()
            && self.seat.is_none()
            && self.drink.service.is_none()
            && !self.interactions.reserved();
        let walking = self.resident.walking();
        #[cfg(feature = "vr")]
        let petting =
            self.mouse_head_contact() || (self.vr_active() && self.vr_preserve_meditation());
        #[cfg(not(feature = "vr"))]
        let petting = self.mouse_head_contact();
        let state = &mut self.leisure.arrival;
        let mut roll = [0u8];
        let choose = state.choose(
            walking,
            pose.idle > 0.1 && pose.pivot.is_none(),
            available,
            || getrandom::fill(&mut roll).is_ok() && roll[0] < 128,
        );
        if choose {
            let meditate = roll[0] >= 85 && clips::meditate().is_some() && self.meditation_space();
            let duration = if meditate {
                meditation_duration(clips::meditate()?.duration) / SEATED_RATE
            } else if roll[0] < 85 {
                clips::look()?.duration
            } else {
                return None;
            };
            // Walking is suspended during floor poses. Only the post-rise
            // pause counts against the locomotion clock.
            self.resident
                .watch(None, if meditate { 0.45 } else { duration + 0.45 });
            self.leisure.arrival.meditating = meditate;
            self.leisure.arrival.look = Transition::start(duration);
        }
        // A menu, loss of focus or sitting down nearby must not cancel an
        // existing meditation. Explicit tasks and physical grabs still win.
        let keep_floor = self.room_meditating()
            && !self.invite
            && !self.interactions.reserved()
            && !self.apartment.holds_position()
            && !self.resident.resting
            && self.resident.rest.is_none()
            && self.drink.service.is_none()
            && !self.chess.viewing()
            && !self.visit_busy()
            && !self.thanking()
            && (petting || !self.leisure_blocked());
        let state = &mut self.leisure.arrival;
        if (!available && !keep_floor) || walking || pose.pivot.is_some() {
            state.look.interrupt()
        }
        let rate = if state.meditating { SEATED_RATE } else { 1. };
        state.look.advance(dt.clamp(0., 0.06) / rate);
        let (t, w) = state.look.sample()?;
        let (clip, time) = if state.meditating {
            let clip = clips::meditate()?;
            (clip, meditation_sample(t * rate, clip.duration))
        } else {
            (clips::look()?, t)
        };
        Some((clip, time, w * (1. - pose.weight)))
    }
    fn meditation_space(&self) -> bool {
        let p = self.resident.position;
        let floor = Floor::new(self);
        [-0.24, 0.24].into_iter().all(|x| {
            [-0.24, 0.24]
                .into_iter()
                .all(|z| floor.clear_guided(p, p + Vec3::new(x, 0., z), self.home.slide))
        })
    }
}
fn ping_pong(t: f32, duration: f32) -> f32 {
    duration - ((t % (2. * duration)) - duration).abs()
}
#[test]
fn meditation_reverses_at_clip_edges() {
    for (t, expected) in [(0., 0.), (1., 1.), (1.5, 0.5), (2., 0.), (7.5, 0.5)] {
        assert_eq!(ping_pong(t, 1.), expected);
    }
}
#[test]
fn one_draw_per_arrival_even_after_cancel() {
    let mut a = Arrival::default();
    for _ in 0..2 {
        assert!(!a.choose(true, false, true, || panic!()));
        assert!(!a.choose(false, false, true, || panic!()));
        assert!(a.choose(false, true, true, || true));
        for _ in 0..100 {
            assert!(!a.choose(false, true, true, || panic!()))
        }
    }
    assert!(!a.choose(true, false, true, || panic!()));
    assert!(!a.choose(false, true, false, || panic!()));
    assert!(!a.choose(false, true, true, || panic!()));
}

#[test]
fn meditation_finishes_five_round_trips_before_rising() {
    let clip = 1.416667;
    let total = meditation_duration(clip);
    assert!((total - 27.49).abs() < 0.001);
    for i in 0..=10 {
        let t = ENTER * SEATED_RATE + half_cycle(clip) * i as f32;
        let expected = if i % 2 == 0 { 0. } else { clip };
        assert!((meditation_sample(t, clip) - expected).abs() < 1e-5);
    }
    assert!(meditation_sample(total, clip) < 1e-5);
}

#[test]
fn meditation_survives_attention_turn_and_ui_until_five_cycles() {
    clips::preload();
    let clip = clips::meditate().unwrap().duration;
    let duration = meditation_duration(clip);
    for hz in [30., 90.] {
        let dt = 1. / hz;
        let mut r = Room::default();
        r.resident.yaw = 0.;
        r.eye = r.resident.position - Vec3::Z * 2.;
        r.resident.watch(None, 0.45);
        r.leisure.arrival.meditating = true;
        r.leisure.arrival.look = Transition::start(duration / SEATED_RATE);
        let mut elapsed = 0.;
        let mut peaks = 0;
        let mut high = false;
        while r.room_meditating() {
            assert!(elapsed < duration + 0.2);
            r.tv.visible = (4.0..5.0).contains(&elapsed);
            let free = !r.tv.visible;
            let plan = r.leisure_planner_free(free, dt);
            let gait = r.advance_resident(dt, free, free, true, true, 0.);
            assert!(gait.pivot.is_none() && !r.resident.walking());
            let pose = r.leisure_pose(gait, plan, dt);
            if let Some((_, t, w)) = pose.room_meditation {
                if w > 0.99 && t > clip * 0.96 && !high {
                    high = true;
                    peaks += 1;
                }
                if t < clip * 0.1 {
                    high = false;
                }
            }
            elapsed += dt;
        }
        assert_eq!(peaks, 5);
        assert!((elapsed - duration).abs() < 0.1);
    }
}
