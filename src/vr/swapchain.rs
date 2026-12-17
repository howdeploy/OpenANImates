//! Two independent single-sample color swapchains, in PRIMARY_STEREO order.
use super::{xr, Result};
use eframe::glow::{RGBA8, SRGB8_ALPHA8};
use xr::sys::Result as Error;

pub(super) fn valid_views(flags: xr::ViewStateFlags, views: &[xr::View]) -> Option<[xr::View; 2]> {
    use xr::ViewStateFlags as Flags;
    if !flags.contains(Flags::POSITION_VALID | Flags::ORIENTATION_VALID) {
        return None;
    }
    views.try_into().ok()
}

fn color_format(formats: &[u32]) -> Result<u32> {
    [SRGB8_ALPHA8, RGBA8]
        .into_iter()
        .find(|f| formats.contains(f))
        .ok_or_else(|| "OpenXR has no supported sRGB8/RGBA8 color format".into())
}

fn extent(view: &xr::ViewConfigurationView) -> Result<xr::Extent2Di> {
    let width = view.recommended_image_rect_width;
    let height = view.recommended_image_rect_height;
    if width == 0
        || height == 0
        || width > view.max_image_rect_width
        || height > view.max_image_rect_height
        || view.max_swapchain_sample_count == 0
    {
        return Err("Invalid OpenXR eye dimensions or sample count".into());
    }
    Ok(xr::Extent2Di {
        width: width.try_into()?,
        height: height.try_into()?,
    })
}

pub(super) trait Images {
    fn sub_image(&self) -> xr::SwapchainSubImage<'_, xr::OpenGL>;
    fn acquire(&mut self) -> xr::Result<u32>;
    fn wait(&mut self) -> xr::Result<()>;
    fn release(&mut self) -> xr::Result<()>;

    fn draw(
        &mut self,
        textures: &[u32],
        render: impl FnOnce(u32) -> xr::Result<()>,
    ) -> xr::Result<()> {
        let index = self.acquire()? as usize;
        self.wait()?;
        // Never release before a successful wait. Afterwards even draw failures
        // must release the image, and release failure ends the session.
        let result = textures
            .get(index)
            .copied()
            .ok_or(Error::ERROR_RUNTIME_FAILURE)
            .and_then(render);
        self.release()?;
        result
    }
}

impl Images for xr::Swapchain<xr::OpenGL> {
    fn sub_image(&self) -> xr::SwapchainSubImage<'_, xr::OpenGL> {
        xr::SwapchainSubImage::new().swapchain(self)
    }
    fn acquire(&mut self) -> xr::Result<u32> {
        self.acquire_image()
    }
    fn wait(&mut self) -> xr::Result<()> {
        // openxr 0.23 treats positive TIMEOUT_EXPIRED as success. Worker only.
        self.wait_image(xr::Duration::INFINITE)
    }
    fn release(&mut self) -> xr::Result<()> {
        self.release_image()
    }
}

struct Eye<I = xr::Swapchain<xr::OpenGL>> {
    chain: I,
    // Borrowed GL names. Only the runtime deletes these textures.
    textures: Vec<u32>,
    extent: xr::Extent2Di,
}

impl Eye {
    fn new(
        session: &xr::Session<xr::OpenGL>,
        view: &xr::ViewConfigurationView,
        format: u32,
    ) -> Result<Self> {
        let extent = extent(view)?;
        let chain = session.create_swapchain(&xr::SwapchainCreateInfo {
            create_flags: xr::SwapchainCreateFlags::EMPTY,
            usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT,
            format,
            sample_count: 1,
            width: extent.width as u32,
            height: extent.height as u32,
            face_count: 1,
            array_size: 1,
            mip_count: 1,
        })?;
        let textures = chain.enumerate_images()?;
        if textures.is_empty() || textures.contains(&0) {
            return Err("OpenXR returned invalid color textures".into());
        }
        Ok(Self {
            chain,
            textures,
            extent,
        })
    }
}
impl<I: Images> Eye<I> {
    fn layer(&self, view: &xr::View) -> xr::CompositionLayerProjectionView<'_, xr::OpenGL> {
        xr::CompositionLayerProjectionView::new()
            .pose(view.pose)
            .fov(view.fov)
            .sub_image(
                self.chain
                    .sub_image()
                    .image_array_index(0)
                    .image_rect(xr::Rect2Di {
                        offset: xr::Offset2Di { x: 0, y: 0 },
                        extent: self.extent,
                    }),
            )
    }
}

pub(super) struct Stereo<I = xr::Swapchain<xr::OpenGL>> {
    eyes: [Eye<I>; 2],
    srgb: bool,
}

impl Stereo {
    pub(super) fn new(
        session: &xr::Session<xr::OpenGL>,
        config: &[xr::ViewConfigurationView],
    ) -> Result<Self> {
        let [left, right] = config else {
            return Err("Expected exactly two PRIMARY_STEREO views".into());
        };
        let format = color_format(&session.enumerate_swapchain_formats()?)?;
        Ok(Self {
            eyes: [
                Eye::new(session, left, format)?,
                Eye::new(session, right, format)?,
            ],
            srgb: format == SRGB8_ALPHA8,
        })
    }
}

impl<I: Images> Stereo<I> {
    pub(super) fn draw(
        &mut self,
        mut render: impl FnMut(usize, u32, xr::Extent2Di, bool) -> xr::Result<()>,
    ) -> xr::Result<()> {
        for (index, eye) in self.eyes.iter_mut().enumerate() {
            eye.chain.draw(&eye.textures, |texture| {
                render(index, texture, eye.extent, self.srgb)
            })?;
        }
        Ok(())
    }
    pub(super) fn layers(
        &self,
        views: &[xr::View; 2],
    ) -> [xr::CompositionLayerProjectionView<'_, xr::OpenGL>; 2] {
        [self.eyes[0].layer(&views[0]), self.eyes[1].layer(&views[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        index: u32,
        calls: Vec<&'static str>,
        fail: Option<&'static str>,
    }
    impl Mock {
        fn call(&mut self, op: &'static str) -> xr::Result<()> {
            self.calls.push(op);
            if self.fail == Some(op) {
                return Err(Error::ERROR_SESSION_LOST);
            }
            Ok(())
        }
    }
    impl Images for Mock {
        fn sub_image(&self) -> xr::SwapchainSubImage<'_, xr::OpenGL> {
            // Inspect the builder only. No native handle is submitted by this test.
            xr::SwapchainSubImage::new()
        }
        fn acquire(&mut self) -> xr::Result<u32> {
            self.call("acquire")?;
            Ok(self.index)
        }
        fn wait(&mut self) -> xr::Result<()> {
            self.call("wait")
        }
        fn release(&mut self) -> xr::Result<()> {
            self.call("release")
        }
    }

    #[test]
    fn failed_acquire_or_wait_never_renders_or_releases() {
        for op in ["acquire", "wait"] {
            let mut chain = Mock {
                fail: Some(op),
                ..Default::default()
            };
            assert_eq!(
                chain.draw(&[1], |_| panic!()),
                Err(Error::ERROR_SESSION_LOST)
            );
            assert_eq!(
                chain.calls,
                &["acquire", "wait"][..if op == "wait" { 2 } else { 1 }]
            );
        }
    }

    #[test]
    fn bad_index_still_releases_and_release_error_takes_priority() {
        let mut chain = Mock::default();
        assert_eq!(
            chain.draw(&[], |_| panic!()),
            Err(Error::ERROR_RUNTIME_FAILURE)
        );
        assert_eq!(chain.calls, ["acquire", "wait", "release"]);
        let mut chain = Mock {
            fail: Some("release"),
            ..Default::default()
        };
        assert_eq!(
            chain.draw(&[1], |_| Err(Error::ERROR_RUNTIME_FAILURE)),
            Err(Error::ERROR_SESSION_LOST)
        );
        assert_eq!(chain.calls, ["acquire", "wait", "release"]);
    }

    #[test]
    fn asymmetric_pair_releases_both_on_second_draw_failure() {
        let eye = |width, index, textures| Eye {
            chain: Mock {
                index,
                ..Default::default()
            },
            textures,
            extent: xr::Extent2Di { width, height: 80 },
        };
        let mut stereo = Stereo {
            eyes: [eye(100, 1, vec![11, 12]), eye(120, 0, vec![21])],
            srgb: true,
        };
        let mut draws = vec![];
        let result = stereo.draw(|i, texture, size, srgb| {
            draws.push((i, texture, size.width, srgb));
            if i == 1 {
                Err(Error::ERROR_RUNTIME_FAILURE)
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(Error::ERROR_RUNTIME_FAILURE));
        assert_eq!(draws, [(0, 12, 100, true), (1, 21, 120, true)]);
        for eye in stereo.eyes {
            assert_eq!(eye.chain.calls, ["acquire", "wait", "release"]);
        }
    }

    #[test]
    fn projection_keeps_each_eye_with_its_pose_fov_and_rect() {
        let eye = |width| Eye {
            chain: Mock::default(),
            textures: vec![],
            extent: xr::Extent2Di {
                width,
                height: width / 2,
            },
        };
        let stereo = Stereo {
            eyes: [eye(100), eye(120)],
            srgb: true,
        };
        let view = |x, left, right| {
            let mut view = xr::View {
                pose: xr::Posef::IDENTITY,
                ..Default::default()
            };
            view.pose.position.x = x;
            view.fov = xr::Fovf {
                angle_left: left,
                angle_right: right,
                angle_up: 0.8,
                angle_down: -0.7,
            };
            view
        };
        let views = [view(-0.032, -0.9, 0.6), view(0.032, -0.6, 0.9)];
        let layers = stereo.layers(&views);
        for (i, layer) in layers.iter().enumerate() {
            let raw = layer.as_raw();
            assert_eq!(raw.pose, views[i].pose);
            assert_eq!(raw.fov, views[i].fov);
            assert_eq!(raw.sub_image.image_array_index, 0);
            assert_eq!(raw.sub_image.image_rect.extent, stereo.eyes[i].extent);
            assert_eq!(
                raw.sub_image.image_rect.offset,
                xr::Offset2Di { x: 0, y: 0 }
            );
        }
    }

    #[test]
    fn projection_requires_two_valid_views() {
        use xr::ViewStateFlags as F;
        let both = F::POSITION_VALID | F::ORIENTATION_VALID;
        let pair = [xr::View::default(); 2];
        assert!(valid_views(both, &pair).is_some());
        assert!(valid_views(both, &pair[..1]).is_none());
        for flags in [F::ORIENTATION_VALID, F::POSITION_VALID, F::EMPTY] {
            assert!(valid_views(flags, &pair).is_none());
        }
    }

    #[test]
    fn format_and_dimensions_are_checked_before_allocation() {
        assert_eq!(color_format(&[RGBA8, SRGB8_ALPHA8]).unwrap(), SRGB8_ALPHA8);
        assert_eq!(color_format(&[RGBA8]).unwrap(), RGBA8);
        assert!(color_format(&[]).is_err());
        let mut config = xr::ViewConfigurationView {
            recommended_image_rect_width: 100,
            max_image_rect_width: 120,
            recommended_image_rect_height: 80,
            max_image_rect_height: 90,
            recommended_swapchain_sample_count: 4,
            max_swapchain_sample_count: 4,
        };
        assert_eq!(extent(&config).unwrap().width, 100);
        config.recommended_image_rect_height = 0;
        assert!(extent(&config).is_err());
        config.recommended_image_rect_height = 91;
        assert!(extent(&config).is_err());
    }
}
