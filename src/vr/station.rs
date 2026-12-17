//! VR seating changes the tracking origin once, without driving headset pitch or roll.
use super::super::{rest, seating, Action, BED, FOOT_SEAT};
use super::{vec3, Mat4, Object, Room, Vec3};

pub(super) struct Station {
    exit: Vec3,
    floor: f32,
    seated: Option<SeatedHeight>,
}

// Both STAGE and LOCAL supply poses relative to the tracking origin.
// Station height is measured in the room, never relative to the cushion.
struct SeatedHeight {
    eye_y: f32,
    raw_y: f32,
}
impl Station {
    pub(super) fn origin_y(&mut self, raw_y: f32, recenter: bool) -> Option<f32> {
        let pose = self.seated.as_mut()?;
        if recenter {
            pose.raw_y = raw_y;
        }
        let delta = raw_y - pose.raw_y;
        // Keep ordinary head motion 1:1. Soften large changes of physical
        // posture instead of subtracting the full sitting height twice.
        const FREE: f32 = 0.10;
        const EXTRA: f32 = 0.04;
        let lean = if delta.abs() <= FREE {
            delta
        } else {
            delta.signum() * (FREE + EXTRA * ((delta.abs() - FREE) / EXTRA).tanh())
        };
        Some(pose.eye_y + lean - raw_y)
    }
}

impl Room {
    fn vr_place_head(&mut self, target: Vec3, yaw: f32) {
        let rotate = Mat4::from_rotation_y(yaw - self.yaw);
        let change = Mat4::from_translation(target)
            * rotate
            * Mat4::from_translation(-self.vr.head.w_axis.truncate());
        self.vr.world = change * self.vr.world;
        self.vr.origin = Some(self.vr.world.w_axis.truncate());
        self.vr.yaw += yaw - self.yaw;
        self.vr.head = change * self.vr.head;
        for pad in &mut self.vr.input.pads {
            for m in [&mut pad.grip, &mut pad.aim].into_iter().flatten() {
                *m = change * *m;
            }
            if let Some(j) = &mut pad.joints {
                for p in j {
                    *p = change.transform_point3(*p);
                }
            }
        }
        for point in self.vr.raw_grip.iter_mut().flatten() {
            *point = change.transform_point3(*point);
        }
        self.vr.last_joints = [None; 2];
        self.vr.locomotion = Default::default();
        self.eye = target;
        self.yaw = yaw;
    }

    pub(in crate::ui::game) fn vr_station(&mut self, obj: Object, action: Action) -> bool {
        use Action::*;
        if !matches!(
            action,
            Sit | Stand | Rest | SitRim | ScootIn | ScootOut | Lie | LieAlone | Soak
        ) {
            return false;
        }
        if action == Stand {
            let at = self.vr.station.take();
            let mut goal = at.as_ref().map_or(self.standing, |s| s.exit);
            if let Some(s) = at {
                goal.y = self.vr.head.w_axis.y - self.vr.world.w_axis.y + s.floor;
            }
            if let Object::DiningChair(i) = obj {
                self.dining[i] = 0.;
            }
            self.seat = None;
            self.sitting = 0.;
            self.on_bed = false;
            self.invite = false;
            self.recline = 0.;
            self.vr_place_head(goal, self.yaw);
            return true;
        }
        let entering = self.seat.is_none();
        if entering {
            if let Object::DiningChair(i) = obj {
                if self.start_dining(i, action).is_none() {
                    self.steps.clear();
                    return true;
                }
            }
            self.standing = vec3(self.eye.x, 1.58, self.eye.z);
            if obj == Object::Chair && self.standing.x.abs() < 0.58 {
                self.standing.z = self.standing.z.max(-0.455);
            }
            self.vr.station = Some(Station {
                exit: self.standing,
                floor: self.vr.world.w_axis.y,
                seated: None,
            });
            self.seat = Some(obj);
            self.on_bed = obj == Object::Bed;
            self.sitting = 1.;
            self.hips = match obj {
                Object::Sofa => self.home.sit(self.eye),
                Object::Bed if self.resident.bed > 0. => FOOT_SEAT,
                Object::Bed => vec3(BED.x + 0.507, 0., self.eye.z),
                Object::Beanbag(i) => Self::bag_hips(i),
                Object::Bath => rest::RIM,
                Object::Toilet => rest::TOILET,
                _ => self.chair_hips(),
            };
        }
        if matches!(action, Lie | LieAlone | Rest) {
            self.recline = if action == Rest { 0. } else { 1. };
            self.invite = obj == Object::Bed && action == Lie;
            if obj == Object::Sofa && action == Lie {
                self.invite_rest(Lie);
            }
        }
        let goal = match obj {
            Object::Chair => {
                self.pulled = action != ScootIn;
                self.chair = if self.pulled { 1. } else { 0. };
                self.hips = self.chair_hips();
                self.seated_eye(obj)
            }
            Object::DiningChair(i) => {
                self.dining[i] = if action == ScootOut { 1. } else { 0. };
                self.hips = seating::dining_hips(i, self.dining[i]);
                self.seated_eye(obj)
            }
            Object::Bath => {
                let old = self.water.soak;
                self.water.soak = if action == Soak { 1. } else { 0. };
                self.bath_transfer(old, self.water.soak, self.tub_pivot(), -1.);
                self.soak_eye()
            }
            _ => self.seated_eye(obj),
        };
        let yaw = if entering { self.seat_yaw() } else { self.yaw };
        if let Some(station) = &mut self.vr.station {
            station.seated = if matches!(
                obj,
                Object::Chair | Object::DiningChair(_) | Object::Sofa | Object::Beanbag(_)
            ) && self.recline == 0.
            {
                Some(SeatedHeight {
                    eye_y: goal.y,
                    raw_y: self.vr.head.w_axis.y - self.vr.world.w_axis.y,
                })
            } else {
                None
            };
        }
        self.vr_place_head(goal, yaw);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seat_preserves_tracking_and_restores_height() {
        let mut r = Room::default();
        let start = vec3(1., 1.74, 0.);
        r.eye = start;
        r.vr.head = Mat4::from_translation(start) * Mat4::from_rotation_x(0.35);
        let raw = r.vr.head;
        r.vr_station(Object::Chair, Action::Sit);
        assert!(r.motion.is_none() && r.seat == Some(Object::Chair));
        assert!((r.vr.world * raw).abs_diff_eq(r.vr.head, 0.001));
        r.vr_station(Object::Chair, Action::Stand);
        assert!(r.eye.abs_diff_eq(start, 0.001) && r.seat.is_none());
    }
}
#[cfg(test)]
mod height_tests {
    use super::super::Input;
    use super::*;
    use crate::ui::game::dining;

    fn sample(r: &mut Room, y: f32, floor: bool) -> Vec3 {
        let raw = Mat4::from_translation(vec3(0., y, 0.)) * Mat4::from_rotation_x(0.20);
        let mut input = Input::default();
        input.pads[0].grip = Some(Mat4::from_translation(vec3(-0.2, y - 0.31, -0.35)));
        let (p, _) =
            r.vr.track(raw, r.eye, r.yaw, floor && r.seat.is_none(), Some(input));
        r.eye = p;
        assert!((r.vr.world * raw).abs_diff_eq(r.vr.head, 0.0001));
        assert!((r.vr.input.pads[0].grip.unwrap().w_axis.y - p.y + 0.31).abs() < 0.0001);
        p
    }
    #[test]
    fn seated_recenter_and_scoot_restore_the_seat_reference() {
        let mut r = Room::default();
        r.eye = vec3(1., 1.58, 0.);
        let start = sample(&mut r, 1.71, true);
        // Desktop animation may have touched the shared eye since the XR frame.
        r.eye.y += 0.45;
        r.vr_station(Object::Chair, Action::Sit);
        assert!((r.vr.head.w_axis.y - 1.22).abs() < 0.001);
        sample(&mut r, 1.14, true);
        r.vr.origin = None;
        assert!((sample(&mut r, 1.14, true).y - 1.22).abs() < 0.001);
        r.vr_station(Object::Chair, Action::ScootIn);
        assert!((sample(&mut r, 1.14, true).y - 1.22).abs() < 0.001);
        r.vr_station(Object::Chair, Action::Stand);
        assert!((sample(&mut r, 1.71, true).y - start.y).abs() < 0.001);
    }
    #[test]
    fn physical_sitting_after_virtual_sitting_preserves_eye_level() {
        for (seat, target) in [
            (Object::Chair, 1.22),
            (Object::Sofa, 1.205),
            (Object::DiningChair(0), 1.175),
            (Object::DiningChair(1), 1.175),
        ] {
            for floor in [true, false] {
                let mut r = Room::default();
                r.eye = match seat {
                    Object::DiningChair(i) => dining::entry(i, r.eye).1,
                    Object::Sofa => vec3(2., 1.58, 7.45),
                    _ => vec3(1., 1.58, 0.),
                };
                r.vr.comfort.prefs.offset_cm = 9;
                let y = if floor { 1.76 } else { 0. };
                let start = sample(&mut r, y, floor);
                assert!(r.vr_station(seat, Action::Sit));
                assert!(r.seat == Some(seat), "seat refused");
                let p = sample(&mut r, y, floor);
                assert!((p.y - target).abs() < 0.002, "entry {}", p.y);
                let lean = sample(&mut r, y - 0.065, floor);
                assert!((lean.y - p.y + 0.065).abs() < 0.001);
                let low = sample(&mut r, y - 0.57, floor);
                assert!(
                    low.y > target - 0.15,
                    "headset dropped to {} instead of {}",
                    low.y,
                    target
                );
                assert!(sample(&mut r, y - 0.57, floor).abs_diff_eq(low, 0.0001));
                r.vr_station(seat, Action::Stand);
                assert!((sample(&mut r, y, floor).y - start.y).abs() < 0.001);
            }
        }
    }
}
