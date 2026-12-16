//! Seat geometry in room metres. Desktop owns interpolation and XR owns tracking.
use super::{dining, furniture::DINING_CHAIRS, vec3, Object, Quat, Room, Vec3};

pub(super) const SOFA_HIP: f32 = 0.583;
pub(super) const SOFA_EYE: Vec3 = vec3(0., 0.622, -0.022);
pub(super) const OFFICE_EYE: Vec3 = vec3(0., 1.22, -0.095);

pub(super) fn dining_hips(index: usize, slide: f32) -> Vec3 {
    let at = DINING_CHAIRS[index];
    vec3(at.x, 0., at.z) + dining::back(index) * (0.024 + dining::TRAVEL * slide)
}
pub(super) fn dining_eye(index: usize, hips: Vec3) -> Vec3 {
    hips + Vec3::Y * (dining::HIP_HEIGHT + 0.622) - dining::back(index) * 0.034
}
impl Room {
    pub(super) fn seated_eye(&self, seat: Object) -> Vec3 {
        match seat {
            Object::Chair => self.hips + OFFICE_EYE,
            Object::DiningChair(i) => dining_eye(i, self.hips),
            Object::Beanbag(_) => {
                self.hips + Quat::from_rotation_y(self.seat_yaw()) * vec3(0., 1.025, 0.041)
            }
            Object::Sofa if self.recline == 0. => {
                self.hips + vec3(-SOFA_EYE.z, SOFA_HIP + SOFA_EYE.y, 0.)
            }
            Object::Toilet => self.hips + vec3(0., 1.161, 0.047),
            _ => self.bed_eye(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sliding_chairs_keep_eye_height_and_follow_the_rail() {
        for i in 0..2 {
            let inner = dining_eye(i, dining_hips(i, 0.));
            let outer = dining_eye(i, dining_hips(i, 1.));
            assert!((inner.y - 1.175).abs() < 0.001);
            assert!((outer - inner).abs_diff_eq(dining::back(i) * dining::TRAVEL, 0.0001));
        }
    }
    #[test]
    fn sofa_sitting_matches_start_of_recline() {
        let mut r = Room::default();
        r.seat = Some(Object::Sofa);
        r.hips = r.home.sit(r.eye);
        assert!(r.seated_eye(Object::Sofa).abs_diff_eq(r.bed_eye(), 0.0001));
        r.recline = 1.;
        assert_eq!(r.seated_eye(Object::Sofa), r.bed_eye());
    }
}
