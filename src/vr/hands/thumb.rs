//! Controller thumb targets in the neutral mesh basis. Both rigs use the
//! same axes here, before the left-hand reflection and the wrist transform.
use super::super::input::Hand;
use glam::{vec3, vec4, Mat4, Vec4};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Surface {
    Rest,
    Stick,
    Primary,
    Secondary,
}

impl Surface {
    const ALL: [Self; 4] = [Self::Rest, Self::Stick, Self::Primary, Self::Secondary];

    fn touching(self, hand: &Hand) -> bool {
        let t = hand.touch;
        (match self {
            Self::Rest => t.rest,
            Self::Stick => t.stick,
            Self::Primary => t.primary,
            Self::Secondary => t.secondary,
        }) == Some(true)
    }

    fn pressed(self, hand: &Hand) -> bool {
        (match self {
            Self::Rest => None,
            Self::Stick => hand.stick_click,
            Self::Primary => hand.primary,
            Self::Secondary => hand.secondary,
        }) == Some(true)
    }

    // Radians: base sweep, base opposition, MCP bend, IP bend. Move the
    // thumb back towards the wrist for the shelf and forward for B/Y.
    // Keep the base close to the palm and curl the two hinges to reach
    // the controls. Excess base opposition pushes the whole finger sideways.
    fn angles(self, pressed: bool) -> Vec4 {
        let contact = match self {
            Self::Rest => vec4(-0.37, 0.32, 0.92, 1.04),
            Self::Stick => vec4(-0.12, 0.08, 0.36, 0.48),
            Self::Primary => vec4(-0.20, 0.09, 0.70, 0.80),
            Self::Secondary => vec4(-0.10, -0.10, 0.55, 0.65),
        };
        if pressed {
            contact + vec4(0.01, 0.05, 0.11, 0.15)
        } else {
            contact
        }
    }
}

#[derive(Default)]
pub(super) struct Motion {
    pub(super) active: Option<Surface>,
    contact: Option<Surface>,
    pending: Option<(Surface, i64)>,
    previous: [bool; 4],
    last_contact: i64,
}

impl Motion {
    pub(super) fn sample(&mut self, hand: &Hand, now: i64) -> Vec4 {
        let pressed = Surface::ALL.into_iter().find(|s| s.pressed(hand));
        let rising = Surface::ALL
            .into_iter()
            .zip(self.previous)
            .find_map(|(s, was)| {
                (!was && self.contact != Some(s) && s.touching(hand)).then_some(s)
            });
        self.previous = Surface::ALL.map(|s| s.touching(hand));

        // Keep a newly touched surface eligible while the old sensor overlaps.
        if self.contact.is_some_and(|s| s.touching(hand)) {
            self.last_contact = now;
        } else if now.saturating_sub(self.last_contact) >= 40_000_000 {
            self.contact = None;
        }
        let candidate = rising
            .or_else(|| self.pending.map(|(s, _)| s).filter(|s| s.touching(hand)))
            .or_else(|| self.contact.filter(|s| s.touching(hand)))
            .or_else(|| Surface::ALL.into_iter().find(|s| s.touching(hand)));

        // Debounce even the first contact. Clicks override the displayed
        // target immediately without discarding changes under the thumb.
        match candidate.filter(|s| Some(*s) != self.contact) {
            Some(s) => match self.pending {
                Some((p, since)) if p == s => {
                    if now.saturating_sub(since) >= 16_000_000 {
                        self.contact = Some(s);
                        self.last_contact = now;
                        self.pending = None;
                    }
                }
                _ => self.pending = Some((s, now)),
            },
            None => self.pending = None,
        }
        self.active = pressed.or(self.contact);
        match self.active {
            Some(s) => s.angles(pressed == Some(s)),
            None if hand.touch.thumb_near == Some(true) => vec4(0.06, 0.14, 0.12, 0.19),
            None => vec4(0.06, 0.034, 0.027, 0.03) * hand.squeeze.unwrap_or_default(),
        }
    }
}

// Flex about each bone's hinge in the common bind pose. Rotating all
// phalanges around palm X/Y can straighten the distal joint on contact.
pub(super) fn rotations(a: Vec4) -> [Mat4; 3] {
    [
        Mat4::from_rotation_y(-a.x) * Mat4::from_rotation_x(-a.y),
        Mat4::from_axis_angle(vec3(0.15, 0.87, -0.48).normalize(), -a.z),
        Mat4::from_axis_angle(vec3(-0.05, 0.89, -0.45).normalize(), -a.w),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_noise_and_alternating_contacts_cannot_hold_an_absent_surface() {
        let mut h = Hand::default();
        let mut m = Motion::default();
        h.touch.rest = Some(true);
        assert_eq!(m.sample(&h, 0), Vec4::ZERO);
        h.touch.rest = Some(false);
        assert_eq!(m.sample(&h, 11_000_000), Vec4::ZERO);
        h.touch.rest = Some(true);
        m.sample(&h, 22_000_000);
        assert_eq!(m.sample(&h, 44_000_000), Surface::Rest.angles(false));
        h.touch.rest = Some(false);
        for i in 1..=10 {
            h.touch.primary = Some(i % 2 == 0);
            h.touch.secondary = Some(i % 2 == 1);
            m.sample(&h, 44_000_000 + i * 11_000_000);
            if i >= 4 {
                assert_eq!(m.active, None);
            }
        }
    }

    #[test]
    fn old_surface_reappearing_does_not_cancel_continuous_new_contact() {
        let mut h = Hand::default();
        let mut m = Motion::default();
        h.touch.primary = Some(true);
        m.sample(&h, 0);
        m.sample(&h, 20_000_000);
        h.touch.primary = Some(false);
        h.touch.secondary = Some(true);
        m.sample(&h, 30_000_000);
        h.touch.primary = Some(true);
        assert_eq!(m.sample(&h, 40_000_000), Surface::Primary.angles(false));
        assert_eq!(m.sample(&h, 50_000_000), Surface::Secondary.angles(false));
    }

    #[test]
    fn release_reveals_new_surface_that_stabilized_during_click() {
        let mut h = Hand::default();
        let mut m = Motion::default();
        h.touch.primary = Some(true);
        h.primary = Some(true);
        m.sample(&h, 0);
        m.sample(&h, 22_000_000);
        h.touch.rest = Some(true);
        m.sample(&h, 33_000_000);
        assert_eq!(m.sample(&h, 55_000_000), Surface::Primary.angles(true));
        h.primary = Some(false);
        assert_eq!(m.sample(&h, 66_000_000), Surface::Rest.angles(false));
    }

    #[test]
    fn new_contact_wins_overlap_but_one_frame_noise_does_not() {
        let mut h = Hand::default();
        let mut motion = Motion::default();
        h.touch.primary = Some(true);
        motion.sample(&h, -20_000_000);
        let a = motion.sample(&h, 0);
        assert_eq!(a, Surface::Primary.angles(false));
        h.touch.rest = Some(true);
        assert_eq!(motion.sample(&h, 11_000_000), a);
        h.touch.rest = Some(false);
        assert_eq!(motion.sample(&h, 22_000_000), a);
        h.touch.rest = Some(true);
        motion.sample(&h, 33_000_000);
        let rest = motion.sample(&h, 55_000_000);
        assert_eq!(rest, Surface::Rest.angles(false));
        assert_ne!(rest, a);
        h.touch.primary = Some(false);
        h.touch.rest = Some(false);
        assert_eq!(motion.sample(&h, 77_000_000), rest);
        assert_eq!(motion.sample(&h, 99_000_000), Vec4::ZERO);
        h.touch.rest = Some(true);
        motion.sample(&h, 110_000_000);
        h.secondary = Some(true);
        assert_eq!(
            motion.sample(&h, 121_000_000),
            Surface::Secondary.angles(true)
        );
    }
}
