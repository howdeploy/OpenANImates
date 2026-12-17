//! App-side timing only. These measurements do not include Link encoding,
//! transport or compositor reprojection.
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Timing {
    begin: Option<Instant>,
    window: Option<Instant>,
    budget: Duration,
    frames: u32,
    over: u32,
    peak: Duration,
    total: Duration,
}
impl Timing {
    pub fn begin(&mut self, period_ns: i64, active: bool) {
        if !active || period_ns <= 0 {
            *self = Self::default();
            return;
        }
        let budget = Duration::from_nanos(period_ns as u64);
        if self.budget != budget {
            *self = Self::default();
        }
        self.budget = budget;
        let now = Instant::now();
        self.window.get_or_insert(now);
        self.begin = Some(now);
    }
    pub fn submitted(&mut self) {
        let Some(start) = self.begin.take() else {
            return;
        };
        let now = Instant::now();
        let elapsed = now - start;
        self.total += elapsed;
        self.peak = self.peak.max(elapsed);
        self.frames += 1;
        self.over += u32::from(elapsed > self.budget);
        let window = now - self.window.unwrap_or(start);
        if window >= Duration::from_secs(5) {
            let ms = |t: Duration| t.as_secs_f64() * 1000.;
            eprintln!("OpenXR: app {:.1} fps, target interval {:.2} ms, work avg {:.2} ms, max {:.2} ms, over interval {}/{}",
                self.frames as f64/window.as_secs_f64(),ms(self.budget),ms(self.total)/self.frames as f64,ms(self.peak),self.over,self.frames);
            *self = Self {
                window: Some(now),
                budget: self.budget,
                ..Default::default()
            };
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_count_submitted_focused_frames_once() {
        let mut t = Timing::default();
        t.begin(11_111_111, true);
        t.submitted();
        t.submitted();
        assert_eq!(t.frames, 1);
        t.begin(11_111_111, false);
        t.submitted();
        assert_eq!(t.frames, 0);
    }
}
