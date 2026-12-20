//! Controller state belongs to one predicted frame on the session worker.
mod actions;
mod bindings;
#[cfg(test)]
mod tests;

use super::{camera, xr};
use actions::Actions;
use glam::{Mat4, Vec2};
use std::io::Write;

type Session = xr::Session<xr::OpenGL>;

// Local to the tracking base until transformed once for the stereo pair.
// Inactive actions must be distinguishable from active buttons at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Hand {
    pub(super) grip: Option<Mat4>,
    pub(super) aim: Option<Mat4>,
    pub(super) trigger: Option<f32>,
    pub(super) squeeze: Option<f32>,
    pub(super) stick: Option<Vec2>,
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
        self.squeeze = self.squeeze.and_then(axis);
        self.stick = self
            .stick
            .filter(|v| v.is_finite())
            .map(|v| v.clamp(-Vec2::ONE, Vec2::ONE));
        self
    }

    pub(super) fn in_world(mut self, world: Mat4) -> Self {
        self.grip = self.grip.map(|p| world * p);
        self.aim = self.aim.map(|p| world * p);
        self
    }
}

// Require an observed release after focus, profile or action loss. A held
// trigger must never start feedback just because tracking has resumed.
#[derive(Default)]
struct PulseGate {
    armed: bool,
}

impl PulseGate {
    fn update(&mut self, trigger: Option<f32>) -> bool {
        match trigger {
            None => self.armed = false,
            Some(t) if t <= 0.25 => self.armed = true,
            Some(t) if t >= 0.75 => return std::mem::take(&mut self.armed),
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
        mut pulse: impl FnMut(usize) -> xr::Result<()>,
    ) -> xr::Result<()> {
        use xr::sys::Result as E;
        for (i, (hand, feedback)) in hands.iter().zip(&mut self.0).enumerate() {
            let trigger = hand
                .trigger
                .filter(|_| hand.grip.is_some() || hand.aim.is_some());
            if !feedback.gate.update(trigger) {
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

#[derive(Default)]
struct State {
    focused: bool,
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
        pulse: impl FnMut(usize) -> xr::Result<()>,
    ) -> xr::Result<[Hand; 2]> {
        if !self.focused {
            return Ok(Default::default());
        }
        sync()?;
        if !render {
            self.reset_feedback();
            return Ok(Default::default());
        }
        let hands = read()?.map(Hand::validated);
        if let Some(feedback) = &mut self.feedback {
            feedback.update(&hands, pulse)?;
        }
        Ok(hands)
    }
}

pub(super) struct Controllers {
    actions: Option<Actions>,
    state: State,
}

impl Controllers {
    pub(super) fn new(session: &Session, grid: bool) -> xr::Result<Self> {
        Ok(Self {
            actions: Actions::new(session)?,
            state: State {
                focused: false,
                feedback: grid.then(Feedback::default),
            },
        })
    }

    pub(super) fn focus(&mut self, focused: bool) {
        self.state.focused = focused;
        if !focused {
            self.state.reset_feedback();
        }
    }

    pub(super) fn profile_changed(&mut self) {
        self.state.reset_feedback();
    }

    pub(super) fn sample(
        &mut self,
        session: &Session,
        base: &xr::Space,
        time: xr::Time,
        render: bool,
    ) -> xr::Result<[Hand; 2]> {
        let Some(actions) = &self.actions else {
            return Ok(Default::default());
        };
        self.state.sample(
            render,
            || actions.sync(session),
            || actions.sample(session, base, time),
            |i| actions.pulse(session, i),
        )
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
