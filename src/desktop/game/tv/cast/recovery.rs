//! One WGC retry after a browser move, restore or fullscreen transition.
//! Never poll page contents, infer failure from black pixels, or reload a tab.
use super::Window;
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;

type Bounds = [i32; 4];
fn bounds(w: Window) -> Option<Bounds> {
    if unsafe { IsIconic(w.as_raw_hwnd()) } != 0 {
        return None;
    }
    let r = w.rect().ok()?;
    (r.right > r.left && r.bottom > r.top).then_some([r.left, r.top, r.right, r.bottom])
}
#[derive(Default)]
struct Transition {
    previous: Option<Bounds>,
    changed: Option<Instant>,
}
impl Transition {
    fn retry(&mut self, rect: Option<Bounds>, last: Option<Instant>, now: Instant) -> bool {
        if self.previous != rect {
            self.previous = rect;
            self.changed = rect.map(|_| now);
            return false;
        }
        let Some(at) = self.changed else { return false };
        // Give the native frame pool time to rebuild. A fresh frame disarms
        // recovery even if the page subsequently stays still indefinitely.
        if last.is_some_and(|t| t >= at) {
            self.changed = None;
            return false;
        }
        if now.duration_since(at) < Duration::from_millis(1200) {
            return false;
        }
        self.changed = None;
        true
    }
}
pub(super) struct Watch {
    window: Window,
    pid: u32,
    transition: Transition,
}
impl Watch {
    pub(super) fn new(window: Window) -> Option<Self> {
        if !super::mouse::is_browser(&window.process_name().ok()?) {
            return None;
        }
        Some(Self {
            window,
            pid: window.process_id().ok()?,
            transition: Transition {
                previous: bounds(window),
                changed: None,
            },
        })
    }
    pub(super) fn retry(&mut self, last: Option<Instant>) -> bool {
        self.transition
            .retry(bounds(self.window), last, Instant::now())
            && self.valid()
    }
    pub(super) fn valid(&self) -> bool {
        self.window.process_id().ok() == Some(self.pid)
            && self.window.is_valid()
            && bounds(self.window).is_some()
    }
}
#[test]
fn retry_once_only_after_settling() {
    let t = Instant::now();
    let mut watch = Transition::default();
    let a = Some([0, 0, 800, 600]);
    let b = Some([10, 10, 810, 610]);
    let at = |ms| t + Duration::from_millis(ms);
    assert!(!watch.retry(a, None, t));
    assert!(!watch.retry(b, None, at(1000)));
    assert!(!watch.retry(b, None, at(1500)));
    assert!(watch.retry(b, Some(t), at(2300)));
    assert!(!watch.retry(b, None, at(5000)));
    assert!(!watch.retry(None, None, at(5100)));
    assert!(!watch.retry(None, None, at(9000)));
    assert!(!watch.retry(a, None, at(9100)));
    assert!(!watch.retry(a, Some(at(9200)), at(9300)));
    assert!(!watch.retry(a, None, at(12000)));
}
