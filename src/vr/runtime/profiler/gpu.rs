//! Query names belong to the desktop context, never the XR context.
use super::{glow, HasContext};
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct Timers {
    free: Vec<glow::Query>,
    pending: VecDeque<(usize, glow::Query)>,
    issued: Vec<(usize, glow::Query)>,
    count: usize,
    failed: bool,
}
impl Timers {
    pub fn reset(&mut self) {
        self.free.extend(
            self.pending
                .drain(..)
                .chain(self.issued.drain(..))
                .map(|(_, q)| q),
        );
    }
    pub fn submit(&mut self) {
        self.pending.extend(self.issued.drain(..));
    }
    // Never block the render loop waiting for a measurement.
    pub unsafe fn poll(&mut self, gl: &glow::Context, mut record: impl FnMut(usize, f64)) {
        self.free.extend(self.issued.drain(..).map(|(_, q)| q));
        while let Some(&(eye, q)) = self.pending.front() {
            if gl.get_query_parameter_u32(q, glow::QUERY_RESULT_AVAILABLE) == 0 {
                break;
            }
            let ns = gl.get_query_parameter_u32(q, glow::QUERY_RESULT);
            record(eye, ns as f64 / 1e6);
            self.pending.pop_front();
            self.free.push(q);
        }
    }
    pub unsafe fn start(&mut self, gl: &glow::Context, eye: usize) -> bool {
        let q = if let Some(q) = self.free.pop() {
            q
        } else if self.count < 8 && !self.failed {
            match gl.create_query() {
                Ok(q) => {
                    self.count += 1;
                    q
                }
                Err(e) => {
                    eprintln!("OpenXR GPU timer unavailable: {e}");
                    self.failed = true;
                    return false;
                }
            }
        } else {
            return false;
        };
        self.issued.push((eye, q));
        gl.begin_query(glow::TIME_ELAPSED, q);
        true
    }
    pub unsafe fn destroy(&mut self, gl: &glow::Context) {
        self.reset();
        for q in self.free.drain(..) {
            gl.delete_query(q)
        }
    }
}
