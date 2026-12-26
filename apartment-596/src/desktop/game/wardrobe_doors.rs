//! Sequential interlock for the two wardrobe tracks and the right shoe tray.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part { Left, Right, Shoe, Valet }

pub(super) const SETTLED: f32=0.985;

pub(super) struct Positions {pub left:f32,pub right:f32,pub shoe:f32,pub valet:f32}

impl Positions {
    pub fn prerequisite(&self,part:Part,opening:bool)->Option<Part> {
        match (part,opening) {
            (Part::Left,true) if self.right>0. => Some(if self.shoe>0. {Part::Shoe} else {Part::Right}),
            (Part::Right,true) if self.left>0. => Some(if self.valet>0. {Part::Valet} else {Part::Left}),
            (Part::Left,false) if self.valet>0. => Some(Part::Valet),
            (Part::Right,false) if self.shoe>0. => Some(Part::Shoe),
            _=>None,
        }
    }
}

pub(super) fn position(opening:bool,time:f32,duration:f32)->f32 {
    if time>=duration {return if opening {1.} else {0.};}
    let u=((time-0.25)/(duration-0.50).max(0.001)).clamp(0.,1.);
    if opening {u*u*(3.-2.*u)}
    else { (1.-u*u*u*(10.+u*(-15.+6.*u))).clamp(0.,1.) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opposite_leaf_waits_until_current_leaf_is_shut() {
        assert_eq!(Positions{left:1.,right:0.,shoe:0.,valet:0.}.prerequisite(Part::Right,true),Some(Part::Left));
        assert_eq!(Positions{left:0.,right:1.,shoe:0.,valet:0.}.prerequisite(Part::Left,true),Some(Part::Right));
        assert_eq!(Positions{left:0.,right:0.,shoe:0.,valet:0.}.prerequisite(Part::Right,true),None);
    }

    #[test]
    fn shoe_retracts_before_switching_or_closing_right() {
        let p=Positions{left:0.,right:1.,shoe:1.,valet:0.};
        assert_eq!(p.prerequisite(Part::Right,false),Some(Part::Shoe));
        assert_eq!(p.prerequisite(Part::Left,true),Some(Part::Shoe));
        assert_eq!(p.prerequisite(Part::Shoe,false),None);
    }

    #[test]
    fn accessories_retract_before_switching_or_closing_left() {
        let p=Positions{left:1.,right:0.,shoe:0.,valet:1.};
        assert_eq!(p.prerequisite(Part::Right,true),Some(Part::Valet));
        assert_eq!(p.prerequisite(Part::Left,false),Some(Part::Valet));
        assert_eq!(p.prerequisite(Part::Valet,false),None);
    }

    #[test]
    fn soft_close_and_open_are_monotonic_and_land_exactly() {
        for duration in [0.98,1.56] {
            let mut open=0.;let mut close=1.;
            for i in 0..=1000 {
                let t=duration*(i as f32/1000.);
                let a=position(true,t,duration);let b=position(false,t,duration);
                assert!(a>=open-1e-6 && b<=close+1e-6);
                open=a; close=b;
            }
            assert_eq!(open,1.);assert_eq!(close,0.);
            let fast=position(false,duration*0.55,duration)-position(false,duration*0.65,duration);
            let slow=position(false,duration*0.70,duration)-position(false,duration*0.75,duration);
            assert!(fast>slow);
        }
    }
}
