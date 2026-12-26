//! Controller state belongs to one predicted frame on the session worker.
mod actions;
mod bindings;
pub(super) mod optical;
pub(super) use optical::Optical;
#[cfg(test)]
mod tests;

use super::{camera, xr};
use actions::Actions;
use glam::{Mat4, Vec2};
use std::io::Write;

type Session = xr::Session<xr::OpenGL>;

// Contact and proximity describe finger posture only. Never synthesize clicks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Touch {
    pub(super) primary: Option<bool>,
    pub(super) secondary: Option<bool>,
    pub(super) stick: Option<bool>,
    pub(super) rest: Option<bool>,
    pub(super) trigger: Option<bool>,
    pub(super) thumb_near: Option<bool>,
    pub(super) index_near: Option<bool>,
    pub(super) index_curl: Option<f32>,
}

// Local to the tracking base until transformed once for the stereo pair.
// Inactive actions must be distinguishable from active buttons at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Hand {
    pub(super) touch: Touch,
    pub(super) joints: Option<[glam::Vec3; 25]>,
    pub(super) grip: Option<Mat4>,
    pub(super) aim: Option<Mat4>,
    pub(super) trigger: Option<f32>,
    pub(super) squeeze: Option<f32>,
    pub(super) stick: Option<Vec2>,
    pub(super) stick_profile: Option<xr::Path>,
    pub(super) stick_click: Option<bool>,
    pub(super) primary: Option<bool>,
    pub(super) secondary: Option<bool>,
    pub(super) menu: Option<bool>,
}

fn pose(location: xr::SpaceLocation) -> Option<Mat4> {
    use xr::SpaceLocationFlags as F;
    let valid = F::POSITION_VALID | F::ORIENTATION_VALID;
    location
        .location_flags
        .contains(valid)
        .then(|| camera::pose(location.pose))
        .flatten()
}

impl Hand {
    fn validated(mut self) -> Self {
        let axis = |value: f32| value.is_finite().then(|| value.clamp(0., 1.));
        self.trigger = self.trigger.and_then(axis);
        self.touch.index_curl = self.touch.index_curl.and_then(axis);
        self.squeeze = self.squeeze.and_then(axis);
        self.stick = self
            .stick
            .filter(|v| v.is_finite())
            .map(|v| v.clamp(-Vec2::ONE, Vec2::ONE));
        self
    }

    pub(super) fn in_world(mut self, world: Mat4) -> Self {
        self.joints = self
            .joints
            .map(|points| points.map(|p| world.transform_point3(p)));
        self.grip = self.grip.map(|p| world * p);
        self.aim = self.aim.map(|p| world * p);
        self
    }
}

// Require an observed release after focus, profile or action loss. A held
// trigger must never start feedback just because tracking has resumed.
#[derive(Default)]
struct PulseGate {
    armed: Option<xr::Path>,
}

impl PulseGate {
    fn update(&mut self, profile: xr::Path, trigger: Option<f32>) -> bool {
        if self.armed != Some(profile) {
            self.armed = None;
        }
        if profile == xr::Path::NULL {
            return false;
        }
        match trigger {
            None => self.armed = None,
            Some(t) if t <= 0.25 => self.armed = Some(profile),
            Some(t) if t >= 0.75 => return self.armed.take().is_some(),
            _ => {}
        }
        false
    }
}

#[derive(Default)]
struct HandFeedback {
    gate: PulseGate,
    pending: Option<xr::sys::Result>,
    warned: bool,
}

#[derive(Default)]
struct Feedback([HandFeedback; 2]);

impl Feedback {
    fn update(
        &mut self,
        hands: &[Hand; 2],
        profiles: [xr::Path; 2],
        mut pulse: impl FnMut(usize) -> xr::Result<()>,
    ) -> xr::Result<()> {
        use xr::sys::Result as E;
        for (i, (hand, feedback)) in hands.iter().zip(&mut self.0).enumerate() {
            let trigger = hand
                .trigger
                .filter(|_| hand.grip.is_some() || hand.aim.is_some());
            if !feedback.gate.update(profiles[i], trigger) {
                continue;
            }
            match pulse(i) {
                Err(e @ (E::ERROR_SESSION_LOST | E::ERROR_INSTANCE_LOST)) => return Err(e),
                Err(e) if !feedback.warned => {
                    feedback.warned = true;
                    feedback.pending = Some(e);
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[derive(Default, PartialEq, Eq)]
enum Focus {
    #[default]
    Unfocused,
    Focused,
    Stopping,
}

#[derive(Default)]
struct State {
    focus: Focus,
    // Only the diagnostic grid drives trigger feedback.
    feedback: Option<Feedback>,
}

impl State {
    fn reset_feedback(&mut self) {
        if let Some(feedback) = &mut self.feedback {
            for hand in &mut feedback.0 {
                hand.gate = PulseGate::default();
            }
        }
    }

    fn sample(
        &mut self,
        render: bool,
        sync: impl FnOnce() -> xr::Result<()>,
        read: impl FnOnce() -> xr::Result<[Hand; 2]>,
        profiles: impl FnOnce() -> xr::Result<[xr::Path; 2]>,
        pulse: impl FnMut(usize) -> xr::Result<()>,
    ) -> xr::Result<[Hand; 2]> {
        if self.focus != Focus::Focused {
            return Ok(Default::default());
        }
        sync()?;
        if !render {
            self.reset_feedback();
            return Ok(Default::default());
        }
        let mut hands = read()?.map(Hand::validated);
        if let Some(feedback) = &mut self.feedback {
            // A profile change caused by sync may only be polled next frame.
            feedback.update(&hands, profiles()?, pulse)?;
        } else if hands.iter().any(|h| h.stick.is_some()) {
            for (hand, profile) in hands.iter_mut().zip(profiles()?) {
                hand.stick_profile = hand
                    .stick
                    .and((profile != xr::Path::NULL).then_some(profile));
            }
        }
        Ok(hands)
    }
}

pub(super) struct Controllers {
    actions: Option<Actions>,
    optical: Option<Optical>,
    state: State,
}

impl Controllers {
    pub(super) fn new(session: &Session, grid: bool, optical: Option<Optical>) -> xr::Result<Self> {
        Ok(Self {
            actions: Actions::new(session)?,
            optical,
            state: State {
                focus: Focus::Unfocused,
                feedback: grid.then(Feedback::default),
            },
        })
    }

    pub(super) fn focus(&mut self, focused: bool) {
        if self.state.focus == Focus::Stopping {
            return;
        }
        self.state.focus = if focused {
            Focus::Focused
        } else {
            Focus::Unfocused
        };
        if !focused {
            self.state.reset_feedback();
            if let Some(optical) = &mut self.optical {
                optical.suspend();
            }
        }
    }

    pub(super) fn shutdown(&mut self) {
        self.state.focus = Focus::Stopping;
        self.state.reset_feedback();
    }

    pub(super) fn sample(
        &mut self,
        session: &Session,
        base: &xr::Space,
        time: xr::Time,
        render: bool,
    ) -> xr::Result<[Hand; 2]> {
        let mut hands = if let Some(actions) = &self.actions {
            self.state.sample(
                render,
                || actions.sync(session),
                || actions.sample(session, base, time),
                || actions.profiles(session),
                |i| actions.pulse(session, i),
            )?
        } else {
            [Hand::default(); 2]
        };
        // Optical tracking does not require a supported controller profile.
        if let Some(optical) = &mut self.optical {
            if render && self.state.focus == Focus::Focused {
                optical.sample(base, time, &mut hands)?;
            } else {
                optical.suspend();
            }
        }
        Ok(hands)
    }

    // Keep diagnostic I/O outside the begin/end frame interval.
    pub(super) fn report_feedback_errors(&mut self) {
        if let Some(feedback) = &mut self.state.feedback {
            for (hand, state) in bindings::HANDS.iter().zip(&mut feedback.0) {
                if let Some(error) = state.pending.take() {
                    let _ = writeln!(
                        std::io::stderr(),
                        "OpenXR: {hand} haptic feedback failed: {error}"
                    );
                }
            }
        }
    }
}
