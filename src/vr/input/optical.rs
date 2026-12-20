//! Optional XR_EXT_hand_tracking, sampled in the same space and frame as actions.
use super::{xr, Hand, Session};
use glam::Vec3;
use xr::sys::HandTrackingDataSourceEXT as Source;

#[derive(Default)]
pub(in super::super) struct Optical {
    trackers: [Option<Tracker<xr::HandTracker>>; 2],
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
        })
    }

    pub(in super::super) fn sample(
        &self,
        base: &xr::Space,
        time: xr::Time,
        hands: &mut [Hand; 2],
    ) -> xr::Result<()> {
        for (hand, tracker) in hands.iter_mut().zip(&self.trackers) {
            hand.joints = None;
            let Some(tracker) = tracker else { continue };
            let locations = match tracker {
                Tracker::WithSource(sensor) => {
                    optional(base.locate_hand_joints_with_data_source(sensor, time))?
                        .flatten()
                        .and_then(|(joints, source)| accepts(hand, Some(source)).then_some(joints))
                }
                Tracker::Legacy(sensor) if accepts(hand, None) => {
                    optional(base.locate_hand_joints(sensor, time))?.flatten()
                }
                Tracker::Legacy(_) => None,
            };
            hand.joints = locations.as_ref().and_then(positions);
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
