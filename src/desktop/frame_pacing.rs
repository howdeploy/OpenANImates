//! A start-to-start cap for ordinary root-window render passes.
//!
//! The native adapter checks the deadline before consuming input. No frame
//! catch-up, artificial simulation timestep, sleeps or busy waits are needed.
use std::time::{Duration, Instant};

pub(super) fn normalize_fps(fps: u16) -> u16 {
    match fps {
        0 | 30 | 60 | 90 | 120 | 144 | 160 | 240 => fps,
        _ => 0,
    }
}

fn period(fps: u16) -> Option<Duration> {
    let fps = u64::from(normalize_fps(fps));
    (fps != 0).then(|| Duration::from_nanos(1_000_000_000_u64.div_ceil(fps)))
}

#[derive(Default)]
pub(super) struct FramePacer {
    last_start: Option<Instant>,
}

impl FramePacer {
    /// Never bring forward a previously requested deadline. An idle app
    /// stays idle; this only delays a repaint that was already requested.
    pub(super) fn not_before(&self, fps: u16, requested: Instant) -> Instant {
        match (self.last_start, period(fps)) {
            (Some(last), Some(interval)) => requested.max(last + interval),
            _ => requested,
        }
    }

    /// Reject ordinary renders that arrive too early, leaving input queued.
    /// A synchronous OS resize/resume paint is urgent and must not be delayed.
    /// Record its start as well so the regular render cannot immediately follow.
    pub(super) fn begin(&mut self, now: Instant, fps: u16, urgent: bool) -> Result<(), Instant> {
        let deadline = self.not_before(fps, now);
        if !urgent && deadline > now {
            return Err(deadline);
        }
        self.last_start = Some(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_values_and_unlimited() {
        for fps in [0, 30, 60, 90, 120, 144, 160, 240] {
            assert_eq!(normalize_fps(fps), fps);
        }
        for fps in [1, 29, 61, 1000, u16::MAX] {
            assert_eq!(normalize_fps(fps), 0);
        }
        let t = Instant::now();
        let mut pace = FramePacer::default();
        for _ in 0..10 {
            assert_eq!(pace.begin(t, 0, false), Ok(()));
            assert_eq!(pace.not_before(0, t), t);
        }
        assert_eq!(pace.begin(t, u16::MAX, false), Ok(()));
    }

    #[test]
    fn all_caps_have_a_ceil_period_and_preserve_later_deadlines() {
        let t = Instant::now();
        for fps in [30, 60, 90, 120, 144, 160, 240] {
            let interval = period(fps).unwrap();
            assert!(interval.as_nanos() * u128::from(fps) >= 1_000_000_000);
            let mut pace = FramePacer::default();
            assert_eq!(pace.begin(t, fps, false), Ok(()));
            assert_eq!(pace.begin(t + interval - Duration::from_nanos(1), fps, false), Err(t + interval));
            assert_eq!(pace.not_before(fps, t + interval * 2), t + interval * 2);
            assert_eq!(pace.begin(t + interval, fps, false), Ok(()));
        }
    }

    #[test]
    fn dense_input_requests_cannot_exceed_ordinary_frame_cap() {
        let t = Instant::now();
        for fps in [30, 60, 90, 120, 144, 160, 240] {
            let mut pace = FramePacer::default();
            let mut starts = Vec::new();
            for us in (0..5_000_000).step_by(100) {
                let now = t + Duration::from_micros(us);
                if pace.begin(now, fps, false).is_ok() { starts.push(now); }
            }
            assert!(starts.len() <= usize::from(fps) * 5 + 1);
            assert!(starts.windows(2).all(|p| p[1]-p[0] >= period(fps).unwrap()));
            assert!(starts.len() >= (usize::from(fps) * 5 * 97 / 100));
        }
    }

    #[test]
    fn a_slow_frame_or_long_idle_does_not_create_catch_up_bursts() {
        let t = Instant::now();
        let mut pace = FramePacer::default();
        pace.begin(t, 60, false).unwrap();
        let later = t + Duration::from_secs(8);
        pace.begin(later, 60, false).unwrap();
        assert_eq!(pace.begin(later, 60, false), Err(later + period(60).unwrap()));
    }

    #[test]
    fn live_changes_and_unlimited_do_not_reuse_a_stale_deadline() {
        let t = Instant::now();
        let mut pace = FramePacer::default();
        pace.begin(t, 30, false).unwrap();
        let later = t + period(120).unwrap();
        pace.begin(later, 120, false).unwrap();
        assert_eq!(pace.begin(later, 30, false), Err(later + period(30).unwrap()));
        assert_eq!(pace.begin(later, 0, false), Ok(()));
        assert_eq!(pace.begin(later, 0, false), Ok(()));
    }

    #[test]
    fn urgent_resize_is_not_delayed_and_reanchors_the_limit() {
        let t = Instant::now();
        let mut pace = FramePacer::default();
        pace.begin(t, 30, false).unwrap();
        let resized = t + Duration::from_millis(5);
        assert!(pace.begin(resized, 30, false).is_err());
        assert_eq!(pace.begin(resized, 30, true), Ok(()));
        assert_eq!(pace.not_before(30, resized), resized + period(30).unwrap());
    }
}
