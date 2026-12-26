
pub(crate) fn peak(open:f32, eye_y:f32, eye_z:f32)->(f32,f32) {
    // Drawers top at 0.793; a supported lean occupies only the upper body.
    // Feet stay outside the same full swept collision and drawer travel.
    let t=((open-0.075)/0.185).clamp(0.,1.);
    let depth=t*t*(3.-2.*t);
    let z=(0.207_f32*depth).min((6.20-eye_z).max(0.));
    let dy=(z*0.20).min((eye_y-1.421).max(0.));
    if eye_y<1.44 || eye_z<5.60 { (0.,0.) } else { (z,dy) }
}
pub(crate) fn follow(dt:f32)->f32 {1.-(-12.*dt.clamp(0.,0.1)).exp()}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn closed_does_not_lean(){assert_eq!(peak(0.,1.58,6.115),(0.,0.));}
    #[test] fn full_drawers_restore_reach_without_lowering_into_drawer(){
        let (x,y)=peak(0.260,1.58,5.845);
        assert!((x-0.207).abs()<1.0e-6 && 1.58-y>0.793+0.7);
        let old=(0.80_f32.powi(2)+0.35_f32.powi(2)).sqrt();
        let new=((0.80-x).powi(2)+(0.35-y).powi(2)).sqrt();
        assert!(old-new>0.19 && new<0.68);
    }
    #[test] fn limited_for_close_and_low_stances(){
        assert!(peak(0.26,1.58,6.18).0<0.021);
        assert_eq!(peak(0.26,1.40,5.845),(0.,0.));
        assert_eq!(peak(0.26,1.58,5.10),(0.,0.));
    }
    #[test] fn settles_at_stable_rate(){let mut k=0.21;for _ in 0..45{k*=1.-follow(0.02);}assert!(k<0.001);}
}

