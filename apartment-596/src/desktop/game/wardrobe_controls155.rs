use super::{Room, Vec3, vec3, wardrobe_doors};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target { Rail, Basket }

impl Target {
    pub(super) fn goal(self) -> f32 {
        match self { Self::Rail => 1., Self::Basket => -1. }
    }
    pub(super) fn caption(self, ru:bool, enabled:bool, show_keys:bool) -> &'static str {
        if !show_keys {
            return match (self, ru, enabled) {
                (Self::Rail, true, false) => "Раздвинуть вешалки",
                (Self::Rail, true, true) => "Вернуть вешалки",
                (Self::Basket, true, false) => "Открыть корзину",
                (Self::Basket, true, true) => "Закрыть корзину",
                (Self::Rail, false, false) => "Spread hangers",
                (Self::Rail, false, true) => "Reset hangers",
                (Self::Basket, false, false) => "Open basket",
                (Self::Basket, false, true) => "Close basket",
            };
        }
        match (self, ru, enabled) {
            (Self::Rail, true, false) => "E / G · Раздвинуть вешалки",
            (Self::Rail, true, true) => "E / G · Вернуть вешалки",
            (Self::Basket, true, false) => "E / B · Открыть корзину",
            (Self::Basket, true, true) => "E / B · Закрыть корзину",
            (Self::Rail, false, false) => "E / G · Spread hangers",
            (Self::Rail, false, true) => "E / G · Reset hangers",
            (Self::Basket, false, false) => "E / B · Open basket",
            (Self::Basket, false, true) => "E / B · Close basket",
        }
    }
}

fn hit(origin:Vec3,ray:Vec3,lo:Vec3,hi:Vec3,limit:f32)->Option<f32>{
    let (mut near,mut far)=(0_f32,limit);
    for axis in 0..3 {
        if ray[axis].abs()<1e-6 {
            if origin[axis]<lo[axis] || origin[axis]>hi[axis] {return None;}
        } else {
            let a=(lo[axis]-origin[axis])/ray[axis];
            let b=(hi[axis]-origin[axis])/ray[axis];
            near=near.max(a.min(b));far=far.min(a.max(b));
            if near>=far {return None;}
        }
    }
    (near>0.).then_some(near)
}

impl Room {
    pub(super) fn wardrobe_controls155(&self)->bool {
        self.closet_open && self.slide>=wardrobe_doors::SETTLED
            && self.pointer.looking() && self.flight.is_none() && self.seat.is_none()
            && self.motion.is_none() && self.airtime==0. && self.wheel.is_none()
            && self.carry.is_none() && !self.busy_hand() && self.held_item().is_none() && !self.remote.held
            && !self.task_lamp.dragging && !self.drag109_moving()
            && !self.interactions.reserved()
    }
    pub(super) fn wardrobe_target155(&self)->Option<(Target,Vec3)> {
        if !self.wardrobe_controls155() {return None;}
        let ray=self.rotation()*Vec3::NEG_Z;
        if ray.x<=0.22 || self.eye.x>=2.24 {return None;}
        let eye=self.eye;
        let reach=self.settings.reach_m;
        // Left rod/hooks versus basket, independently. The box footprints
        // deliberately end inside the physical envelopes rather than claiming
        // the entire bay, empty shelves or the opposite wardrobe section.
        let regions=[
            (Target::Rail,vec3(2.43,1.988,0.751),vec3(2.557,2.166,1.608)),
            (Target::Basket,vec3(2.263,0.178,0.754),vec3(2.679,0.349,1.159)),
        ];
        let (kind,t)=regions.into_iter().filter_map(|(kind,lo,hi)|{
            hit(eye,ray,lo,hi,reach).map(|t|(kind,t))
        }).min_by(|a,b|a.1.total_cmp(&b.1))?;
        // Let moving leaves, handles, valet, furniture and other interaction
        // volumes win. Same authored occluders as normal E, without a 2nd UI ray.
        let (occluder,_)=self.aim_along(eye,ray,true,t-0.002);
        if occluder.is_some() {return None;}
        Some((kind,eye+ray*t))
    }
    pub(super) fn wardrobe_toggle155(&mut self,target:Target) {
        let goal=target.goal();
        self.browse_goal=if self.browse_goal==goal {0.}else{goal};
    }
}

#[cfg(feature="room-dev")]
pub(super) fn visual_fixture(r:&mut Room, mode:&str) {
    let eye=vec3(1.55,1.48,0.955);
    let rail=vec3(2.49,2.07,0.955);
    let basket=vec3(2.46,0.31,0.955);
    let (eye,at,expected)=match mode {
        "rail"|"rail-keys"|"rail-hidden" => (eye,rail,Some(Target::Rail)),
        "basket"|"basket-keys"|"basket-hidden" => (eye,basket,Some(Target::Basket)),
        "closed"|"held" => (eye,basket,None),
        "right" => (vec3(1.55,1.48,2.2),vec3(2.49,2.07,2.2),None),
        "far" => (vec3(0.50,1.48,0.955),rail,None),
        _ => panic!("invalid OPENANI_QA_WARDROBE155 fixture: {mode}"),
    };
    r.pointer=super::control::Mode::Look;
    r.eye=eye;
    let d=(at-eye).normalize();
    r.yaw=(-d.x).atan2(-d.z);
    r.pitch=d.y.asin();
    r.closet_open=mode!="closed";
    r.slide=if r.closet_open {1.}else{0.};
    r.phone.held=mode=="held";
    r.settings.reach_m=1.75;
    r.show_interaction_hints=!mode.ends_with("-hidden");
    r.show_interaction_keys=mode.ends_with("-keys");
    let actual=r.wardrobe_target155().map(|(t,_)|t);
    assert_eq!(actual,expected,"wardrobe target in {mode}");
    if let Some(kind)=actual {
        let previous=r.browse_goal;
        r.browse_goal=0.;
        r.wardrobe_toggle155(kind);
        assert_eq!(r.browse_goal,kind.goal());
        r.wardrobe_toggle155(kind);
        assert_eq!(r.browse_goal,0.);
        r.browse_goal=previous;
    }
    let caption=actual.filter(|_|r.show_interaction_hints)
        .map(|kind|kind.caption(super::russian(),r.browse_goal==kind.goal(),true));
    eprintln!("WARDROBE155_TARGET_OK mode={mode} target={actual:?} hints={} keys={} caption={caption:?}",r.show_interaction_hints,r.show_interaction_keys);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_targets_do_not_steal_closed_far_right_or_occupied_controls() {
        let mut r=Room::default();
        r.pointer=super::super::control::Mode::Look;
        r.settings.reach_m=1.75;
        let look=|r:&mut Room, eye:Vec3, at:Vec3| {
            let v=(at-eye).normalize();
            r.eye=eye; r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
        };
        let eye=vec3(1.55,1.48,0.955);
        let rail=vec3(2.49,2.07,0.955);
        let basket=vec3(2.46,0.31,0.955);
        look(&mut r,eye,rail);
        assert!(r.wardrobe_target155().is_none());
        r.closet_open=true; r.slide=1.;
        assert_eq!(r.wardrobe_target155().map(|(t,_)|t),Some(Target::Rail));
        r.wardrobe_toggle155(Target::Rail);
        assert_eq!(r.browse_goal,1.);
        r.wardrobe_toggle155(Target::Rail);
        assert_eq!(r.browse_goal,0.);
        look(&mut r,eye,basket);
        assert_eq!(r.wardrobe_target155().map(|(t,_)|t),Some(Target::Basket));
        r.wardrobe_toggle155(Target::Basket);
        assert_eq!(r.browse_goal,-1.);
        r.wardrobe_toggle155(Target::Basket);
        assert_eq!(r.browse_goal,0.);
        r.phone.held=true;
        assert!(r.wardrobe_target155().is_none());
        r.phone.held=false;
        look(&mut r,vec3(1.55,1.48,2.2),vec3(2.49,2.07,2.2));
        assert!(r.wardrobe_target155().is_none());
        look(&mut r,vec3(0.5,1.48,0.955),rail);
        assert!(r.wardrobe_target155().is_none());
    }

    #[test]
    fn rejects_parallel_miss_and_hit_outside_reach() {
        let (lo,hi)=(vec3(2.,1.,0.),vec3(3.,2.,2.));
        assert_eq!(hit(vec3(1.,1.5,1.),Vec3::X,lo,hi,1.5),Some(1.));
        assert_eq!(hit(vec3(1.,0.5,1.),Vec3::X,lo,hi,1.5),None);
        assert_eq!(hit(vec3(1.,1.5,1.),Vec3::X,lo,hi,0.95),None);
        assert_eq!(hit(vec3(1.,1.5,1.),Vec3::NEG_X,lo,hi,1.5),None);
    }
}

