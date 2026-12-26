//! The tub bridge shares its rendered deck, ray target and mug socket.
use super::{Action,Object,Room,Vec3,vec3,placement::Surface};
pub(super) const ANCHOR:Vec3=vec3(6.052,0.607,5.535);
pub(super) const HALF:Vec3=vec3(0.449,0.035,0.111);
pub(super) const CUP:Vec3=vec3(6.362,0.697,5.537); // 0.638 m catcher top plus 59 mm mug origin
const CURTAIN_LIMIT:f32=0.30;
pub(super) const SCREEN_TRACK239:f32=0.350;
pub(super) fn curtain_ok(from:f32,to:f32)->bool {
    to<=CURTAIN_LIMIT+1.0e-5 || to<from
}
impl Room {
    pub(super) fn bridge_offset239(&self)->Vec3 {
        Vec3::Z*if self.bath_screen_enabled2(){SCREEN_TRACK239}else{0.}
    }
    pub(super) fn bridge_anchor239(&self)->Vec3 {ANCHOR+self.bridge_offset239()}
    pub(super) fn bridge_cup239(&self)->Vec3 {CUP+self.bridge_offset239()}
    pub(super) fn bridge_clear239(&self)->bool {
        self.bath_screen_enabled2() || self.bath_access192.bridge_clearance203()
    }
    fn bridge_reach203(&self)->bool {
        super::home::zone(self.eye)=="bathroom" && self.flight.is_none() &&
            self.eye.distance(self.bridge_anchor239())<self.settings.reach_m
    }
    pub(super) fn bridge_block_hint49(&self)->Option<&'static str>{
        if !self.bath_bridge203 || !self.bridge_reach203() || self.motion.is_some(){return None;}
        let book=self.book_on_bridge204();
        let mug=!self.drink.held && self.drink.place==Surface::BathBridge203;
        let ru=super::russian();
        match (book,mug){
            (true,true)=>Some(if ru{"Сначала уберите книгу и кружку"}else{"Remove the book and mug first"}),
            (true,false)=>Some(if ru{"Сначала уберите книгу"}else{"Remove the book first"}),
            (false,true)=>Some(if ru{"Сначала уберите кружку"}else{"Remove the mug first"}),
            _=>None,
        }
    }
    pub(super) fn bridge_empty203(&self)->bool {
        !self.book_on_bridge204() && (self.drink.held || self.drink.place!=Surface::BathBridge203)
    }
    pub(super) fn bridge_free_cues265(&self,view_eye:Vec3)->[Option<Vec3>;2]{
        if !self.bath_bridge203 || !self.bridge_reach203() || !self.bridge_clear239()
            || self.motion.is_some() || self.apartment.reserved(Object::BathBridge203)
            || self.water.handset205.active(){return [None;2];}
        let mounts=[(self.bridge_book_anchor239()+Vec3::Y*0.037,!self.book_on_bridge204()),
                    (self.bridge_cup239()+Vec3::Y*0.012,self.drink.held || self.drink.place!=Surface::BathBridge203)];
        mounts.map(|(at,free)|{
            let ray=at-view_eye;
            let length=ray.length();
            if !free || self.eye.distance(at)>=self.settings.reach_m || length<=0.09{return None;}
            if self.bath_screen_enabled2() && super::bathscreen2::blocks_hand240(view_eye,at){return None;}
            if !self.bath_screen_enabled2(){
                let (p,h)=self.bath_access192.curtain_blocker196();
                if super::bath_focus265::slab(view_eye,ray/length,p,h,length-0.004).is_some(){return None;}
            }
            // A descriptive socket cue still obeys the physical ray, never through
            // a resident, loaded object, curtain or bath screen.
            let obj=self.aim_along(view_eye,ray/length,true,length-0.007).0;
            (obj.is_none() || obj==Some(Object::BathBridge203)).then_some(at)
        })
    }
    pub(super) fn bath_mug_carry49(&self)->bool {
        self.drink.held && self.drink.service.is_none() && !self.phone.held &&
        !self.kit.in_hand() && !self.remote.held && !self.water.handset205.active() &&
        self.water.held.is_none() && !self.bath_towel204.player_owns() && !self.kitchen.carrying() &&
        !self.meal_hands_busy() && self.kitchen.beverages.held.is_none() &&
        self.kitchen.beverages.flavor_hand.is_none() && self.kitchen.stock.held.is_none()
    }
    fn bridge_site258(&self)->bool {
        let stand=self.seat.is_none() && !self.busy_hand() && !self.book_held204() && self.held_item().is_none();
        let settled=self.seat==Some(Object::Bath) && self.water.soak>=0.99 &&
            ((!self.busy_hand() && self.held_item().is_none()) || self.bath_mug_carry49());
        !self.bath_bridge203 && self.bridge_reach203() && (stand || settled) &&
            self.motion.is_none() && !self.resident.rest.is_some_and(|s|s.bath())
    }
    pub(super) fn bridge_deploy203(&self)->bool {
        self.bridge_site258() && self.bridge_clear239()
    }
    pub(super) fn bridge_unblock258(&self)->bool{
        self.bridge_site258() && !self.bridge_clear239() && self.bridge_curtain_access258()
    }
    pub(super) fn bridge_choices203(&self)->Vec<Action> {
        if !self.bath_bridge203 || !self.bridge_reach203() || self.motion.is_some(){return vec![];}
        if self.drink.held && self.drink.service.is_none() && self.can_place(Object::BathBridge203){
            return vec![Action::SetCup];
        }
        if self.bridge_empty203() && !self.busy_hand() && self.held_item().is_none() {
            return vec![Action::Close];
        }
        vec![]
    }
    pub(super) fn bridge_act203(&mut self,a:Action){
        if a==Action::Open && self.bridge_deploy203(){
            if self.bath_screen_enabled2() && !self.bath_access192.bridge_clearance203() {
                self.bath_access192.curtain_write196(0.,true);
            }
            self.bath_bridge203=true;
            self.sound("MugSetDownDesk",self.bridge_anchor239());
        }else if a==Action::Open && self.bridge_unblock258(){
            self.bridge_retract_curtain258();
        }else if a==Action::Close && self.bridge_choices203().contains(&a) {
            self.bath_bridge203=false;
            self.sound("SoftTouch",self.bridge_anchor239());
        }else if a==Action::Close{
            if let Some(reason)=self.bridge_block_hint49(){self.notice(reason.into());}
        }
    }
    pub(super) fn bridge_curtain203(&self,from:f32,to:f32)->bool {
        !self.bath_bridge203 || curtain_ok(from,to)
    }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
    static ONCE:std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ONCE.get_or_init(||{
        let mut r=Room::default();
        let look=|r:&mut Room,eye:Vec3,at:Vec3|{
            r.eye=eye;let ray=(at-eye).normalize();
            r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
        };
        let player=vec3(5.41,1.43,5.56);
        look(&mut r,player,ANCHOR);
        assert!(!r.bath_bridge203);
        assert!(!r.can_place(Object::BathBridge203));
        r.bath_access192.curtain_write196(1.,true);
        assert!(!r.bridge_deploy203());
        r.act(Object::Bath,super::actions::Step::plain(Action::Open),r.settings.gesture);
        assert!(!r.bath_bridge203);
        r.bath_access192.curtain_write196(0.,true);
        let tub=Object::Bath;
        assert!(r.available(tub).contains(&Action::Open));
        r.act(tub,super::actions::Step::plain(Action::Open),r.settings.gesture);
        assert!(r.bath_bridge203);
        assert!(r.aim(true).0==Some(Object::BathBridge203),"bridge deck must be an actual ray target");
        r.act(Object::BathCurtain192,super::actions::Step::plain(Action::Close),r.settings.gesture);
        for _ in 0..48 {r.bath192_tick(0.02);}
        assert!(r.bath_access192.curtain_position196()<=0.001);
        assert!(!r.bridge_curtain203(0.20,0.40));
        assert!(r.bridge_curtain203(0.30,0.20));
        r.drink.held=true;
        look(&mut r,player,CUP-Vec3::Y*0.059+Vec3::Y*0.087);
        assert!(r.can_place(Object::BathBridge203));
        assert!(r.socket_commit109(Object::BathBridge203,Action::SetCup));
        assert!(r.available(Object::BathBridge203).contains(&Action::SetCup));
        r.cup_step(Object::BathBridge203,Action::SetCup,0.,1.03,1.03,1.);
        assert!(!r.drink.held && r.drink.place==Surface::BathBridge203);
        assert!(r.cup().distance(CUP)<0.0001);
        r.act(Object::BathBridge203,super::actions::Step::plain(Action::Close),r.settings.gesture);
        assert!(r.bath_bridge203,"loaded bridge must not disappear");
        look(&mut r,player,CUP);
        assert!(r.aim(true).0!=Some(Object::BathCurtain192));
        assert!(r.aim(true).0==Some(Object::Mug));
        r.cup_step(Object::Mug,Action::TakeCup,0.,1.03,1.03,1.);
        assert!(r.drink.held);
        // While holding this same mug, removing a tray is intentionally refused.
        assert!(!r.bridge_choices203().contains(&Action::Close));
        r.drink.held=false;r.drink.place=Surface::Desk;
        r.act(Object::BathBridge203,super::actions::Step::plain(Action::Close),r.settings.gesture);
        assert!(!r.bath_bridge203);
        assert!(r.bridge_curtain203(0.,1.));
        std::fs::write(out.join("bath-bridge203.txt"),"BATH_BRIDGE203_OK real tray ray; works only with curtain open; actual mug socket/set/pick; loaded tray cannot disappear; empty tray stows and releases curtain\n").unwrap();
    });
}


#[cfg(feature="room-dev")]
pub(super) fn verify_screen239(out:&std::path::Path) {
    let mut r=Room::default();
    let glass=crate::profile::DecorSettings{bath_screen2:true,..Default::default()};
    r.set_decor(glass);
    let dst=CUP+Vec3::Z*SCREEN_TRACK239;
    let eye=vec3(5.45,1.42,5.90);
    let aim=|r:&mut Room,at:Vec3|{
        r.eye=eye;let d=(at-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    };
    let tray=Object::BathBridge203;
    r.bath_access192.curtain_write196(1.,true);
    assert!(!r.bath_access192.bridge_clearance203() && r.bath_screen_enabled2());
    let anchor=r.bridge_anchor239();aim(&mut r,anchor);
    assert!(r.available(Object::Bath).contains(&Action::Open));
    r.act(Object::Bath,super::actions::Step::plain(Action::Open),r.settings.gesture);
    assert!(r.bath_bridge203 && r.target()==Some(tray),"actual accessible tray outside the screen");
    r.drink.held=true;
    aim(&mut r,dst+Vec3::Y*0.028);
    assert!(r.can_place(tray) && r.socket_commit109(tray,Action::SetCup));
    r.cup_step(tray,Action::SetCup,0.,1.03,1.03,1.);
    assert!(!r.drink.held && r.cup().distance(dst)<0.0001);
    aim(&mut r,dst);
    assert!(r.target()==Some(Object::Mug),"real shifted cup can be picked up");
    r.act(tray,super::actions::Step::plain(Action::Close),r.settings.gesture);
    assert!(r.bath_bridge203,"loaded tray cannot stow");
    r.drink.held=false;r.drink.place=Surface::Desk;
    r.book_204=super::bath_book204::Site::Bridge;
    let book=super::bath_book204::ON_BRIDGE+Vec3::Z*SCREEN_TRACK239;
    aim(&mut r,book);
    assert!(r.aim(true).0==Some(Object::Book(0)),"real relocated book geometry");
    assert!(r.target()==Some(Object::Book(0)),"real ray must reach normal book pickup dispatcher");
    assert!(r.available(Object::Book(0)).contains(&Action::PlaceGame));
    r.act(Object::Book(0),super::actions::Step::plain(Action::PlaceGame),r.settings.gesture);
    for _ in 0..135{r.tick(0.016);}
    assert!(r.book_held204() && !r.book_on_bridge204());
    // Put it back through the same normal targeting and motion paths.
    aim(&mut r,anchor);
    assert!(r.target()==Some(tray) && r.available(tray).contains(&Action::StoreGame));
    r.act(tray,super::actions::Step::plain(Action::StoreGame),r.settings.gesture);
    for _ in 0..135{r.tick(0.016);}
    assert!(!r.book_held204() && r.book_on_bridge204());
    assert!(r.book_transform204().w_axis.truncate().distance(book)<0.0001);
    r.set_decor(Default::default());
    assert!(r.bath_screen_enabled2() && r.book_transform204().w_axis.truncate().distance(book)<0.0001,"loaded tray cannot move through profile/style change");
    r.book_204=super::bath_book204::Site::Home;
    r.set_decor(Default::default());
    assert!(r.bath_bridge203 && !r.bath_screen_enabled2() && r.bath_access192.bridge_clearance203());
    std::fs::write(out.join("bath-glass-tray239.txt"),"PASS glass with previously closed cloth; shifted real tray ray; cup socket, commit, pickup and loaded stow guard; book ray and pose; loaded screen switch refused, empty switch works.").unwrap();
}
