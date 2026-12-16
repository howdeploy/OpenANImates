//! A one-shot overlay. Fade against the current underlying pose, not a
//! snapshot. Interrupted gestures coast into their exit and never resume.
pub(in crate::ui::game) const ENTER: f32 = 0.28;
pub(in crate::ui::game) const EXIT: f32 = 0.55;
pub(in crate::ui::game) fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Default)]
pub(in crate::ui::game) struct Transition {
    time: f32,
    duration: f32,
    release: Option<(f32, f32)>,
}
impl Transition {
    pub(in crate::ui::game) fn start(duration: f32) -> Self {
        Self {
            duration,
            ..Default::default()
        }
    }
    pub(in crate::ui::game) fn active(&self) -> bool {
        self.time < self.duration
    }
    pub(in crate::ui::game) fn sample(&self) -> Option<(f32, f32)> {
        let weight = if let Some((at, w)) = self.release {
            w * ease((self.duration - self.time) / (self.duration - at).max(0.00001))
        } else {
            ease(self.time / ENTER) * ease((self.duration - self.time) / EXIT)
        };
        (weight > 0.).then_some((self.time, weight))
    }
    pub(in crate::ui::game) fn interrupt(&mut self) {
        if self.release.is_none() && self.active() {
            let w = self.sample().map_or(0., |p| p.1);
            self.release = Some((self.time, w));
            self.duration = self.duration.min(self.time + 0.52 * w);
        }
    }
    pub(in crate::ui::game) fn advance(&mut self, dt: f32) {
        self.time = (self.time + dt.clamp(0., 0.06)).min(self.duration);
    }
}
#[test]
fn release_is_continuous_even_during_entry() {
    for steps in [1, 6, 40, 95] {
        let mut layer = Transition::start(2.);
        for _ in 0..steps {
            layer.advance(0.02)
        }
        let mut weight = layer.sample().unwrap().1;
        layer.interrupt();
        assert!((weight - layer.sample().unwrap().1).abs() < 0.0001);
        for _ in 0..30 {
            layer.interrupt();
            layer.advance(0.02);
            let next = layer.sample().map_or(0., |v| v.1);
            assert!(next <= weight);
            weight = next;
        }
        assert!(!layer.active());
    }
}
