//! Session protocol shared by the native backend and deterministic tests.
use std::time::{Duration, Instant};

pub(super) const EXIT_LIMIT: Duration = Duration::from_secs(2);
pub(super) const READY_LIMIT: Duration = Duration::from_secs(30);
pub(super) const POLL: Duration = Duration::from_millis(32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Event {
    Ready,
    Stopping,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Waiting,
    Running,
    Exiting,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum SessionAction {
    PollLater,
    NextFrame,
    PollAgain,
    Close,
}

pub(super) trait Backend {
    type Error;
    fn poll(&mut self) -> Result<Option<Event>, Self::Error>;
    fn begin(&mut self) -> Result<(), Self::Error>;
    fn request_exit(&mut self) -> Result<(), Self::Error>;
    fn end(&mut self) -> Result<(), Self::Error>;
    fn frame(&mut self) -> Result<(), Self::Error>;
}

impl Phase {
    pub(super) fn tick<B: Backend>(
        &mut self,
        backend: &mut B,
        stop: Option<Instant>,
        now: Instant,
    ) -> Result<SessionAction, B::Error> {
        use SessionAction::*;
        // Cancellation must win over a queued READY.
        if stop.is_some() && *self == Self::Waiting {
            return Ok(Close);
        }
        while let Some(event) = backend.poll()? {
            match event {
                Event::Ready if *self == Self::Waiting => {
                    backend.begin()?;
                    *self = Self::Running;
                }
                Event::Stopping => {
                    if *self != Self::Waiting {
                        backend.end()?;
                    }
                    return Ok(Close);
                }
                Event::Lost => return Ok(Close),
                Event::Ready => {}
            }
        }
        match *self {
            Self::Waiting => Ok(PollLater),
            _ if stop.is_some_and(|limit| now >= limit) => Ok(Close),
            Self::Running if stop.is_some() => {
                *self = Self::Exiting;
                backend.request_exit()?;
                Ok(PollAgain)
            }
            _ => Ok(NextFrame),
        }
    }
}
