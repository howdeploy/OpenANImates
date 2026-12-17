//! Order the native frame calls independently of the session lifecycle.
use super::{tracking::HeadPose, xr};

pub(super) trait FrameTarget {
    fn begin_frame(&mut self) -> xr::Result<()>;
    fn sample_head(&mut self, time: xr::Time) -> xr::Result<Option<HeadPose>>;
    fn draw_views(&mut self, time: xr::Time) -> xr::Result<Option<[xr::View; 2]>>;
    fn end_frame(&mut self, time: xr::Time, views: Option<[xr::View; 2]>) -> xr::Result<()>;
    fn trace_head(&mut self, time: xr::Time, pose: Option<HeadPose>);

    fn submit_frame(&mut self, time: xr::Time, should_render: bool) -> xr::Result<()> {
        self.begin_frame()?;
        // A locate error must not skip end_frame. Keep stderr outside the frame.
        let mut views = None;
        let sample = should_render.then(|| {
            let pose = self.sample_head(time)?;
            views = self.draw_views(time)?;
            Ok(pose)
        });
        self.end_frame(time, views)?;
        if let Some(result) = sample {
            self.trace_head(time, result?);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xr::sys::Result as Error;

    #[derive(Debug, Copy, Clone, PartialEq)]
    enum Call {
        Begin,
        Sample(xr::Time),
        Draw(xr::Time),
        End(xr::Time, bool),
        Trace(xr::Time),
    }
    use Call::*;

    #[derive(Default)]
    struct Target {
        calls: Vec<Call>,
        fail: Option<Call>,
        invalid_views: bool,
    }

    impl Target {
        fn record(&mut self, call: Call) -> xr::Result<()> {
            self.calls.push(call);
            if self.fail == Some(call) {
                return Err(Error::ERROR_RUNTIME_FAILURE);
            }
            Ok(())
        }
    }

    impl FrameTarget for Target {
        fn begin_frame(&mut self) -> xr::Result<()> {
            self.record(Begin)
        }
        fn sample_head(&mut self, time: xr::Time) -> xr::Result<Option<HeadPose>> {
            self.record(Sample(time))?;
            Ok(None)
        }
        fn draw_views(&mut self, time: xr::Time) -> xr::Result<Option<[xr::View; 2]>> {
            self.record(Draw(time))?;
            Ok((!self.invalid_views).then_some([xr::View::default(); 2]))
        }
        fn end_frame(&mut self, time: xr::Time, views: Option<[xr::View; 2]>) -> xr::Result<()> {
            self.record(End(time, views.is_some()))
        }
        fn trace_head(&mut self, time: xr::Time, _: Option<HeadPose>) {
            self.calls.push(Trace(time));
        }
    }

    #[test]
    fn same_display_time_and_trace_only_after_end() {
        let t = xr::Time::from_nanos(123456);
        let mut target = Target::default();
        target.submit_frame(t, true).unwrap();
        assert_eq!(
            target.calls,
            [Begin, Sample(t), Draw(t), End(t, true), Trace(t)]
        );
    }

    #[test]
    fn skipped_render_still_ends_without_tracking() {
        let t = xr::Time::from_nanos(123456);
        let mut target = Target::default();
        target.submit_frame(t, false).unwrap();
        assert_eq!(target.calls, [Begin, End(t, false)]);
    }

    #[test]
    fn invalid_views_end_without_a_projection() {
        let t = xr::Time::from_nanos(71);
        let mut target = Target {
            invalid_views: true,
            ..Default::default()
        };
        target.submit_frame(t, true).unwrap();
        assert_eq!(
            target.calls,
            [Begin, Sample(t), Draw(t), End(t, false), Trace(t)]
        );
    }

    #[test]
    fn each_successful_begin_has_one_end_even_when_locate_fails() {
        let t = xr::Time::from_nanos(123456);
        for fail in [Begin, Sample(t), Draw(t), End(t, true)] {
            let mut target = Target {
                fail: Some(fail),
                ..Default::default()
            };
            assert_eq!(
                target.submit_frame(t, true),
                Err(Error::ERROR_RUNTIME_FAILURE)
            );
            if fail == Begin {
                assert_eq!(target.calls, [Begin]);
            } else if fail == Sample(t) {
                assert_eq!(target.calls, [Begin, Sample(t), End(t, false)]);
            } else {
                assert_eq!(
                    target.calls,
                    [Begin, Sample(t), Draw(t), End(t, fail == End(t, true))]
                );
            }
        }
    }
}
