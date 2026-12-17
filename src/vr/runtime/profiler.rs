//! Sequential wall-clock checkpoints. GPU intervals overlap them.
mod gpu;
use super::{glow, HasContext};
use std::time::Instant;

#[derive(Clone, Copy)]
pub(super) enum Stage {
    Wait,
    Input,
    Simulation,
    Avatar,
    Contacts,
    Prepare,
    Acquire,
    Left,
    Right,
    Sync,
    Submit,
}
const N: usize = Stage::Submit as usize + 1;
#[derive(Default)]
struct Window {
    totals: [f64; N],
    work: Vec<f64>,
    gpu: [f64; 2],
    samples: [usize; 2],
    skin: usize,
}
fn percentile(sorted: &[f64], p: usize) -> f64 {
    sorted[(sorted.len() * p).div_ceil(100) - 1]
}
impl Window {
    fn report(&mut self) {
        self.work.sort_unstable_by(f64::total_cmp);
        let n = self.work.len();
        let avg = self.totals.map(|v| v / n as f64);
        let [l, r] = [0, 1].map(|i| self.gpu[i] / self.samples[i].max(1) as f64);
        eprintln!("OpenXR profile ms n={n} work_p50={:.2} work_p95={:.2} wait={:.2} input={:.2} sim={:.2} avatar={:.2} contacts={:.2} prepare={:.2} acquire={:.2} left={:.2} right={:.2} sync={:.2} submit={:.2} gpu_left={l:.2} gpu_right={r:.2} samples={:?} gpu_skin={}",
        percentile(&self.work,50),percentile(&self.work,95),avg[0],avg[1],avg[2],avg[3],avg[4],avg[5],avg[6],avg[7],avg[8],avg[9],avg[10],self.samples,self.skin);
        self.work.clear();
        *self = Self {
            work: std::mem::take(&mut self.work),
            ..Self::default()
        };
    }
}
#[derive(Default)]
pub(super) struct Profiler {
    enabled: bool,
    period: i64,
    last: Option<Instant>,
    frame: [f64; N],
    skin: bool,
    window: Window,
    timers: gpu::Timers,
}
impl Profiler {
    pub fn new() -> Self {
        let enabled = std::env::var("OPENANIMATES_VR_PROFILE").as_deref() == Ok("1");
        if enabled {
            eprintln!("OpenXR profiler enabled (180 focused frames/window)")
        }
        Self {
            enabled,
            ..Self::default()
        }
    }
    pub fn begin(&mut self, wait: Instant, period: i64, active: bool) {
        if !self.enabled {
            return;
        }
        if !active || period != self.period {
            self.window = Window::default();
            self.timers.reset();
            self.period = period;
        }
        self.last = active.then_some(wait);
        self.skin = false;
        self.frame.fill(0.);
        self.mark(Stage::Wait);
    }
    pub fn mark(&mut self, stage: Stage) {
        if let Some(last) = &mut self.last {
            let now = Instant::now();
            self.frame[stage as usize] += (now - *last).as_secs_f64() * 1000.;
            *last = now;
        }
    }
    pub unsafe fn start_eye(&mut self, gl: &glow::Context, i: usize) -> bool {
        if self.last.is_none() {
            return false;
        }
        if i == 0 {
            self.timers.poll(gl, |eye, ms| {
                self.window.gpu[eye] += ms;
                self.window.samples[eye] += 1;
            });
        }
        self.timers.start(gl, i)
    }
    pub fn submitted(&mut self) {
        self.mark(Stage::Submit);
        if self.last.take().is_none() {
            return;
        }
        self.timers.submit();
        self.window.work.push(self.frame[1..].iter().sum());
        for (sum, t) in self.window.totals.iter_mut().zip(self.frame) {
            *sum += t
        }
        self.window.skin += usize::from(self.skin);
        if self.window.work.len() == 180 {
            self.window.report()
        }
    }
    pub unsafe fn destroy(&mut self, gl: &glow::Context) {
        self.timers.destroy(gl)
    }
}
impl super::super::Room {
    fn vr_checkpoint(&mut self, stage: Stage, skin: bool) {
        if let Some(rt) = self.vr.runtime.get_mut().as_mut() {
            rt.profile.skin |= skin;
            rt.profile.mark(stage);
        }
    }
    pub(in crate::ui) fn vr_simulated(&mut self) {
        self.vr_checkpoint(Stage::Simulation, false)
    }
    pub(in crate::ui) fn vr_posed(&mut self, skin: bool) {
        self.vr_checkpoint(Stage::Avatar, skin)
    }
    pub(in crate::ui) fn vr_contacted(&mut self) {
        self.vr_checkpoint(Stage::Contacts, false)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focused_submissions_only() {
        let mut p = Profiler {
            enabled: true,
            ..Default::default()
        };
        p.begin(Instant::now(), 10, true);
        p.frame[0] = 10000.;
        p.submitted();
        p.submitted();
        assert_eq!(p.window.work.len(), 1);
        assert!(p.window.work[0] < 10000.);
        p.begin(Instant::now(), 10, false);
        p.submitted();
        assert!(p.window.work.is_empty());
    }
    #[test]
    fn nearest_rank() {
        let v: Vec<_> = (1..=180).map(f64::from).collect();
        assert_eq!(percentile(&v, 95), 171.);
        assert_eq!(percentile(&v, 50), 90.);
    }
}
