//! One local event per frame. Only static labels may cross the chat boundary.
use super::Vec3;
use std::time::{Duration, Instant};
const ATTENTION: Duration = Duration::from_millis(650);
const CONTEXT: Duration = Duration::from_millis(5500);
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::ui::game) enum Action {
    Carry,
    Touch,
    #[cfg(all(windows,feature="vr"))]
    HeadStroke,
    #[cfg(all(windows,feature="vr"))]
    TailGrab,
    Grip,
    Impact,
}
impl Action {
    fn policy(self) -> (u8, &'static str) {
        match self {
            Self::Carry => (1, "player holding"),
            Self::Touch => (2, "player touching your"),
            #[cfg(all(windows,feature="vr"))]
            Self::HeadStroke => (3,"player gently stroking your"),
            #[cfg(all(windows,feature="vr"))]
            Self::TailGrab => (5,"player tried to grab your"),
            Self::Grip => (4, "player holding your"),
            Self::Impact => (6, "you were hit by"),
        }
    }
}
#[derive(Clone, Copy)]
pub(in crate::ui::game) struct Observation {
    action: Action,
    pub(in crate::ui::game) label: &'static str,
    position: Vec3,
}
impl Observation {
    pub(in crate::ui::game) fn new(action: Action, label: &'static str, position: Vec3) -> Self {
        Self {
            action,
            label,
            position,
        }
    }
}
#[derive(Default)]
pub(in crate::ui::game) struct Senses(Option<(Observation, Instant)>);
impl Senses {
    pub(super) fn record(&mut self, now: Instant, input: Option<Observation>) {
        let Some(obs) = input.filter(|o| o.position.is_finite()) else {
            return;
        };
        if self
            .recent(now, ATTENTION)
            .is_some_and(|prev| prev.action.policy().0 > obs.action.policy().0)
        {
            return;
        }
        self.0 = Some((obs, now));
    }
    fn recent(&self, now: Instant, ttl: Duration) -> Option<Observation> {
        self.0
            .filter(|(_, t)| now.duration_since(*t) < ttl)
            .map(|(o, _)| o)
    }
    pub(in crate::ui::game) fn gaze(&self) -> Option<Vec3> {
        self.recent(Instant::now(), ATTENTION).map(|o| o.position)
    }
    pub(super) fn summary(&self, now: Instant) -> Option<(&'static str, &'static str)> {
        self.recent(now, CONTEXT)
            .map(|o| (o.action.policy().1, o.label))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority_expiry_and_refresh() {
        let mut s = Senses::default();
        let t = Instant::now();
        s.record(t, Some(Observation::new(Action::Impact, "cup", Vec3::Y)));
        s.record(t, Some(Observation::new(Action::Carry, "phone", Vec3::X)));
        assert_eq!(s.summary(t), Some(("you were hit by", "cup")));
        let later = t + Duration::from_secs(1);
        assert!(s.recent(later, ATTENTION).is_none());
        for _ in 0..50 {
            s.record(later, Some(Observation::new(Action::Grip, "hand", Vec3::X)));
        }
        s.record(
            later,
            Some(Observation::new(Action::Impact, "invalid", Vec3::NAN)),
        );
        assert_eq!(s.summary(later), Some(("player holding your", "hand")));
        assert!(s.summary(later + CONTEXT).is_none());
    }
}
