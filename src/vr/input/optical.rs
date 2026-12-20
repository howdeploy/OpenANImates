//! Optional XR_EXT_hand_tracking, sampled in the same space and frame as actions.
use super::{xr, Hand, Session};
use glam::Vec3;
use xr::sys::HandTrackingDataSourceEXT as Source;

#[derive(Default)]
pub(in super::super) struct Optical {
    trackers: [Option<Tracker<xr::HandTracker>>; 2],
    sources: [HandSource; 2],
}

// Only trackers created with a source request may query the source on locate.
#[derive(Debug, PartialEq)]
enum Tracker<T> {
    WithSource(T),
    Legacy(T),
}

fn create_tracker<T>(
    source_supported: bool,
    request_source: impl FnOnce() -> xr::Result<T>,
    legacy: impl FnOnce() -> xr::Result<T>,
) -> xr::Result<Option<Tracker<T>>> {
    if source_supported {
        if let Some(tracker) = optional(request_source())? {
            return Ok(Some(Tracker::WithSource(tracker)));
        }
    }
    Ok(optional(legacy())?.map(Tracker::Legacy))
}

// A missing sensor must not interrupt controller input or hide a lost session.
fn optional<T>(result: xr::Result<T>) -> xr::Result<Option<T>> {
    use xr::sys::Result as E;
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e @ (E::ERROR_SESSION_LOST | E::ERROR_INSTANCE_LOST)) => Err(e),
        Err(_) => Ok(None),
    }
}

impl Optical {
    pub(in super::super) fn enable(supported: &xr::ExtensionSet, enabled: &mut xr::ExtensionSet) {
        enabled.ext_hand_tracking = supported.ext_hand_tracking;
        enabled.ext_hand_tracking_data_source =
            supported.ext_hand_tracking && supported.ext_hand_tracking_data_source;
    }

    pub(in super::super) fn new(
        session: &Session,
        system: xr::SystemId,
        enabled: &xr::ExtensionSet,
    ) -> xr::Result<Self> {
        if !enabled.ext_hand_tracking
            || optional(session.instance().supports_hand_tracking(system))? != Some(true)
        {
            return Ok(Self::default());
        }
        let create = |side| {
            create_tracker(
                enabled.ext_hand_tracking_data_source,
                || session.create_hand_tracker_with_data_sources(side, &[Source::UNOBSTRUCTED]),
                || session.create_hand_tracker(side),
            )
        };
        Ok(Self {
            trackers: [create(xr::Hand::LEFT)?, create(xr::Hand::RIGHT)?],
            sources: Default::default(),
        })
    }

    pub(super) fn suspend(&mut self) {
        for source in &mut self.sources {
            source.armed.fill(false);
        }
    }

    pub(in super::super) fn sample(
        &mut self,
        base: &xr::Space,
        time: xr::Time,
        hands: &mut [Hand; 2],
    ) -> xr::Result<()> {
        for ((hand, tracker), source) in hands.iter_mut().zip(&self.trackers).zip(&mut self.sources)
        {
            let Some(tracker) = tracker else { continue };
            let locations = match tracker {
                Tracker::WithSource(sensor) => {
                    optional(base.locate_hand_joints_with_data_source(sensor, time))?
                        .flatten()
                        .and_then(|(joints, kind)| accepts(hand, Some(kind)).then_some(joints))
                }
                Tracker::Legacy(sensor) if accepts(hand, None) => {
                    optional(base.locate_hand_joints(sensor, time))?.flatten()
                }
                Tracker::Legacy(_) => None,
            };
            source.resolve(hand, locations.as_ref());
        }
        Ok(())
    }
}

// Link can retain the grip after a controller is put down. Only a confirmed
// unobstructed source can override it. Older runtimes cannot identify emulation.
fn accepts(hand: &Hand, source: Option<Source>) -> bool {
    match source {
        Some(source) => source == Source::UNOBSTRUCTED,
        None => hand.grip.is_none(),
    }
}

// Link can keep reporting a resting controller indefinitely. Once optical
// tracking takes over, only a new physical action can reclaim this side.
// Store input edges, never joint poses or controller transforms.
#[derive(Default)]
pub(in super::super) struct HandSource {
    optical: bool,
    armed: [bool; 7],
}

impl HandSource {
    pub(in super::super) fn resolve(
        &mut self,
        hand: &mut Hand,
        optical: Option<&xr::HandJointLocations>,
    ) {
        // Missing data is not a release. Require a neutral sample before
        // accepting a new press, with separate thresholds for analogue noise.
        let actions = [
            (hand.trigger, 0.12, 0.25),
            (hand.squeeze, 0.12, 0.25),
            (
                hand.stick.map(|v| v.length_squared()),
                0.18 * 0.18,
                0.5 * 0.5,
            ),
        ];
        let buttons = [hand.primary, hand.secondary, hand.stick_click, hand.menu];
        let samples = actions
            .into_iter()
            .chain(buttons.map(|v| (v.map(|b| u8::from(b) as f32), 0., 1.)));
        let mut pressed = false;
        for (armed, (value, low, high)) in self.armed.iter_mut().zip(samples) {
            match value {
                None => *armed = false,
                Some(v) if v <= low => *armed = true,
                Some(v) if v >= high => {
                    pressed |= *armed;
                    *armed = false;
                }
                _ => {}
            }
        }
        if optical.is_some() {
            self.optical = true;
        } else if hand.grip.is_some() && pressed {
            self.optical = false;
        }
        if self.optical {
            // Clear grip/aim and actions even for a partial skeleton, so
            // neither rendering nor locomotion can fall back to a parked grip.
            *hand = Hand {
                joints: optical.and_then(positions),
                ..Default::default()
            };
        }
    }
}

fn positions(locations: &xr::HandJointLocations) -> Option<[Vec3; 25]> {
    // OpenXR starts with palm. The rig starts with wrist and uses positions only.
    let mut points = [Vec3::ZERO; 25];
    for (point, joint) in points.iter_mut().zip(&locations[1..]) {
        if !joint
            .location_flags
            .contains(xr::SpaceLocationFlags::POSITION_VALID)
        {
            return None;
        }
        let p = joint.pose.position;
        *point = Vec3::new(p.x, p.y, p.z);
        if !point.is_finite() {
            return None;
        }
    }
    Some(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_fallback_is_local_to_each_tracker() {
        use xr::sys::Result as E;
        let left = create_tracker(true, || Err(E::ERROR_FEATURE_UNSUPPORTED), || Ok(1)).unwrap();
        let right = create_tracker(true, || Ok(2), || panic!()).unwrap();
        assert_eq!(left, Some(Tracker::Legacy(1)));
        assert_eq!(right, Some(Tracker::WithSource(2)));
        assert_eq!(
            create_tracker(false, || panic!(), || Ok(3)).unwrap(),
            Some(Tracker::Legacy(3))
        );
        assert_eq!(
            create_tracker::<i32>(true, || Err(E::ERROR_SESSION_LOST), || panic!()),
            Err(E::ERROR_SESSION_LOST)
        );
    }

    #[test]
    fn only_confirmed_tracking_overrides_grip() {
        let mut hand = Hand::default();
        assert!(accepts(&hand, None));
        assert!(!accepts(&hand, Some(Source::CONTROLLER)));
        hand.grip = Some(glam::Mat4::IDENTITY);
        assert!(accepts(&hand, Some(Source::UNOBSTRUCTED)));
        assert!(!accepts(&hand, Some(Source::CONTROLLER)));
        assert!(!accepts(&hand, None));
    }

    fn parked() -> Hand {
        Hand {
            grip: Some(glam::Mat4::IDENTITY),
            aim: Some(glam::Mat4::IDENTITY),
            stick: Some(glam::Vec2::ZERO),
            stick_profile: Some(xr::Path::from_raw(1)),
            ..Default::default()
        }
    }

    fn skeleton() -> xr::HandJointLocations {
        let mut joints = [xr::HandJointLocation::default(); xr::HAND_JOINT_COUNT];
        for joint in &mut joints {
            joint.location_flags = xr::SpaceLocationFlags::POSITION_VALID;
        }
        joints
    }

    #[test]
    fn losing_one_or_both_hands_never_shows_parked_grips() {
        let mut sources = [HandSource::default(), HandSource::default()];
        let full = skeleton();
        let mut partial = full;
        partial[14] = Default::default();
        for i in 0..600 {
            let mut hands = [parked(); 2];
            let left = match i {
                0 | 599 => Some(&full),
                1 => Some(&partial),
                _ => None,
            };
            let right = (i < 100).then_some(&full);
            sources[0].resolve(&mut hands[0], left);
            sources[1].resolve(&mut hands[1], right);
            for (hand, visible) in hands.iter().zip([i == 0 || i == 599, i < 100]) {
                assert_eq!(hand.joints.is_some(), visible);
                assert_eq!(
                    Hand {
                        joints: None,
                        ..*hand
                    },
                    Hand::default()
                );
            }
        }
    }

    #[test]
    fn only_a_fresh_action_reclaims_the_affected_side() {
        let mut source = HandSource::default();
        let held = Hand {
            trigger: Some(1.),
            ..parked()
        };
        let mut frame = |mut raw: Hand, optical| {
            source.resolve(&mut raw, optical);
            raw
        };
        let full = skeleton();
        assert_eq!(frame(parked(), None), parked());
        assert!(frame(held, Some(&full)).joints.is_some());
        assert_eq!(frame(held, None), Hand::default());
        assert_eq!(frame(parked(), None), Hand::default());
        assert_eq!(frame(held, None), Hand::default());
        let mut resting = parked();
        resting.trigger = Some(0.);
        resting.touch.trigger = Some(true);
        assert_eq!(frame(resting, None), Hand::default());
        assert_eq!(frame(held, None), held);
        assert_eq!(frame(parked(), None), parked());
    }

    #[test]
    fn focus_loss_keeps_optical_ownership_and_disarms_buttons() {
        let mut tracker = Optical::default();
        let released = Hand {
            primary: Some(false),
            ..parked()
        };
        let pressed = Hand {
            primary: Some(true),
            ..parked()
        };
        let mut raw = released;
        tracker.sources[0].resolve(&mut raw, Some(&skeleton()));
        tracker.suspend();
        for (input, expected) in [
            (pressed, Hand::default()),
            (released, Hand::default()),
            (pressed, pressed),
        ] {
            raw = input;
            tracker.sources[0].resolve(&mut raw, None);
            assert_eq!(raw, expected);
        }
    }

    #[test]
    fn require_complete_finite_positions_except_palm() {
        let mut joints = [xr::HandJointLocation::default(); xr::HAND_JOINT_COUNT];
        for (index, joint) in joints.iter_mut().enumerate().skip(1) {
            joint.location_flags = xr::SpaceLocationFlags::POSITION_VALID;
            joint.pose.position.x = index as f32;
        }
        let points = positions(&joints).unwrap();
        assert_eq!(points[0], Vec3::X);
        assert_eq!(points[24], 25. * Vec3::X);
        joints[25].pose.position.y = f32::NAN;
        assert!(positions(&joints).is_none());
        joints[25].pose.position.y = 0.;
        joints[1] = Default::default();
        assert!(positions(&joints).is_none());
    }

    #[test]
    fn optional_sensor_errors_preserve_loss_signals() {
        use xr::sys::Result as E;
        assert_eq!(optional::<()>(Err(E::ERROR_FEATURE_UNSUPPORTED)), Ok(None));
        for error in [E::ERROR_SESSION_LOST, E::ERROR_INSTANCE_LOST] {
            assert_eq!(optional::<()>(Err(error)), Err(error));
        }
    }
}
