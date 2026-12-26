//! Finished vestibule floor. Keep these bounds aligned with the tile and nosing.
pub(super) const DROP: f32 = -0.110;
const NOSING: f32 = 4.031;

pub(super) fn inside(x: f32, z: f32) -> bool {
    x >= NOSING && x < 5.26 && (3.17..4.51).contains(&z)
}
pub(super) fn surface(x: f32, z: f32) -> f32 {
    if inside(x,z) { DROP } else { 0. }
}
pub(super) fn on_mat(x: f32, z: f32) -> bool {
    (x-4.551).abs() <= 0.324 && (z-3.84).abs() <= 0.470
}
pub(super) fn eye_offset(x: f32, z: f32) -> f32 {
    // The virtual body transfers weight across the nosing before its centre
    // follows. Don't apply this transition elsewhere along the shared wall.
    if !(3.17..4.51).contains(&z) || x >= 5.26 { return 0.; }
    let t=((x-(NOSING-0.065))/0.152).clamp(0.,1.);
    DROP*t*t*(3.-2.*t)
}
#[cfg(test)]
mod test {
    use super::*;
    #[test] fn exact_floor_on_both_sides() {
        assert_eq!(surface(3.99,3.84),0.);
        assert_eq!(surface(4.05,3.84),DROP);
        assert_eq!(surface(5.0,3.84),DROP);
        assert_eq!(surface(4.3,5.5),0.);
        assert_eq!(surface(4.3,3.05),0.);
        assert!(on_mat(4.551,3.84) && !on_mat(4.11,3.84));
    }
    #[test] fn walking_transition_is_monotone_and_small_per_sample() {
        let mut last=eye_offset(3.8,3.84);
        for i in 1..=100 {
            let next=eye_offset(3.8+i as f32*0.006,3.84);
            assert!(next <= last+1e-7 && (next-last).abs()<0.007);
            last=next;
        }
        assert!((last-DROP).abs()<0.00001);
    }
}
