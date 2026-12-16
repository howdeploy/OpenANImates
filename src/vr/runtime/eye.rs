//! Per-eye swapchain creation and layer description.
use super::{xr, Result, Session};
fn scaled(size: u32, percent: u32) -> u32 {
    ((size as u64 * percent.clamp(60, 100) as u64 + 50) / 100).max(1) as u32
}
#[test]
fn scale_is_bounded() {
    assert_eq!(scaled(1648, 100), 1648);
    assert_eq!(scaled(1824, 80), 1459);
    assert_eq!(scaled(100, 0), 60);
    assert_eq!(scaled(100, 135), 100);
}

pub(super) struct Eye {
    pub(super) chain: xr::Swapchain<xr::OpenGL>,
    pub(super) textures: Vec<u32>,
    pub(super) size: [u32; 2],
}

impl Eye {
    pub(super) fn new(
        session: &Session,
        view: &xr::ViewConfigurationView,
        format: u32,
        scale: u32,
    ) -> Result<Self> {
        let percent = std::env::var("OPENANIMATES_VR_RENDER_PERCENT")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(scale)
            .clamp(60, 100);
        let width = scaled(view.recommended_image_rect_width, percent);
        let height = scaled(view.recommended_image_rect_height, percent);
        eprintln!("OpenXR eye {width}x{height} ({percent}%)");
        let chain = session.create_swapchain(&xr::SwapchainCreateInfo {
            create_flags: xr::SwapchainCreateFlags::EMPTY,
            usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT
                | xr::SwapchainUsageFlags::TRANSFER_SRC
                | xr::SwapchainUsageFlags::SAMPLED,
            format,
            sample_count: 1,
            width,
            height,
            face_count: 1,
            array_size: 1,
            mip_count: 1,
        })?;
        let textures = chain.enumerate_images()?;
        Ok(Self {
            chain,
            textures,
            size: [width, height],
        })
    }

    pub(super) fn layer(
        &self,
        view: &xr::View,
    ) -> xr::CompositionLayerProjectionView<'_, xr::OpenGL> {
        xr::CompositionLayerProjectionView::new()
            .pose(view.pose)
            .fov(view.fov)
            .sub_image(
                xr::SwapchainSubImage::new()
                    .swapchain(&self.chain)
                    .image_rect(xr::Rect2Di {
                        offset: xr::Offset2Di { x: 0, y: 0 },
                        extent: xr::Extent2Di {
                            width: self.size[0] as i32,
                            height: self.size[1] as i32,
                        },
                    }),
            )
    }
}
