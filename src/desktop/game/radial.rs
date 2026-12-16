//! Action wheel layout in logical pixels, shared by desktop and stereo UI.
use super::egui::Vec2;
#[derive(Clone, Copy)]
pub(super) struct Ring {
    pub inner: f32,
    pub outer: f32,
    pub scale: f32,
}
impl Ring {
    pub fn actions(size: Vec2, preference: f32, open: f32) -> Self {
        let fit = (size.y / 464.).min(size.x / 696.);
        let scale = ((size.y / 540.).min(size.x / 720.).clamp(0.52, 1.18) * preference)
            .min(fit)
            .max(0.1)
            * (0.94 + 0.06 * open);
        Self {
            inner: 98. * scale,
            outer: 166. * scale,
            scale,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_keeps_the_opening_curve_and_fits_the_viewport() {
        let size = Vec2::new(720., 540.);
        let ring = Ring::actions(size, 1., 1.);
        assert_eq!((ring.inner, ring.outer), (98., 166.));
        assert_eq!(Ring::actions(size, 1., 0.).scale, 0.94);
        assert!((Ring::actions(size, 3., 1.).scale - 720. / 696.).abs() < 0.0001);
    }
}
