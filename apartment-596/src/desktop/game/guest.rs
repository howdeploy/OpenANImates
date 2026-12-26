//! Optional dinner invitation. Furniture ownership, an actual floor route,
//! and a reversible seat transfer share the same authored chair position.
use super::{dining,galley,navigation::Floor,russian,smooth,vec3,Action,Object,Room,Vec3};

#[derive(Clone,Copy)]
pub(super) enum OfferKind { Meal(u8), Drink(usize), Mug }
#[derive(Clone,Copy)]
pub(super) struct Offer { pub kind:OfferKind, pub at:Vec3, pub remaining:f32 }
#[derive(Clone,Copy)]
pub(super) struct Guest{
    pub chair:usize,
    pub aisle:Vec3,
    pub time:f32,
    pub age:f32,
    pub leaving:bool,
    pub offer:Option<Offer>,
}

fn ease(t:f32,a:f32,b:f32)->f32{smooth(((t-a)/(b-a)).clamp(0.,1.))}
pub(super) fn floor_seat(i:usize)->Vec3{
    let chair=super::furniture::DINING_CHAIRS[i];
    vec3(chair.x,0.,chair.z)+dining::back(i)*0.024
}
impl Guest{
    pub(super) fn pulled(&self)->Vec3{floor_seat(self.chair)+dining::back(self.chair)*dining::TRAVEL}
    pub(super) fn slide(&self)->f32{ease(self.time,0.00,0.24)*(1.-ease(self.time,0.73,1.))}
    pub(super) fn weight(&self)->f32{ease(self.time,0.43,0.77)}
    pub(super) fn centre(&self)->Vec3{
        self.aisle.lerp(floor_seat(self.chair)+dining::back(self.chair)*(dining::TRAVEL*self.slide()),ease(self.time,0.23,0.69))
    }
    pub(super) fn foot_time(&self)->f32{ease(self.time,0.16,0.88)}
    pub(super) fn seated(&self)->bool{!self.leaving && self.time>=1.}
}

impl Room {
    pub(in crate::ui) fn keep_guest_if_rigged(&mut self,supported:bool){
        if !supported{self.clear_guest();}
    }
    pub(super) fn guest_chair(&self)->Option<usize>{self.resident.guest.map(|g|g.chair)}
    pub(super) fn guest_seated(&self)->bool{self.resident.guest.is_some_and(|g|g.seated())}

    pub(super) fn guest_candidate(&self,i:usize)->bool{
        i<2 && self.guest_chair().is_none() && self.dining_seat()!=Some(i) && self.can_lift
            && self.resident_available() && !self.interactions.reserved() && !self.apartment.holds_position()
            && !self.invite && self.flight.is_none() && self.airtime==0.
            && self.motion.is_none() && self.seat.is_none_or(|s|matches!(s,Object::DiningChair(_)))
    }

    pub(super) fn guest_choices(&self,i:usize)->Vec<Action>{
        if let Some(g)=self.resident.guest.filter(|g|g.chair==i){
            let mut choices=Vec::new();
            if g.seated() && g.offer.is_none(){
                if self.kitchen.galley.meal!=0 {choices.push(Action::OfferMeal);}
                if self.kitchen.beverages.guest_drink(i).is_some(){choices.push(Action::OfferDrink);}
            }
            if !g.leaving{choices.push(Action::EndDinner);}
            return choices;
        }
        let mut choices=if self.seat.is_none(){vec![Action::Sit]}else{vec![]};
        if self.guest_candidate(i){choices.push(Action::InviteDinner);}
        choices
    }

    pub(super) fn start_guest(&mut self,i:usize){
        if !self.guest_candidate(i){return;}
        let seat=floor_seat(i);
        let back=dining::back(i);
        let pulled=seat+back*dining::TRAVEL;
        let stage=Floor::excluding_dining_chair(self,i);
        let floor=Floor::new(self);
        let start=self.resident.position;
        for sign in [1.,-1.] {
            let aisle=pulled+Vec3::X*(0.665*sign);
            if !stage.clear(aisle,pulled){continue;}
            let Some(path)=floor.route(start,&[aisle]) else {continue;};
            let r=&mut self.resident;
            r.resting=false;
            r.approach(aisle-back*1.25,path,self.settings.agent_stride_m);
            r.guest=Some(Guest{chair:i,aisle,time:0.,age:0.,leaving:false,offer:None});
            self.can_serve=false;
            self.notice(if russian(){"Гость подходит к столу"}else{"Companion is coming to the table"}.into());
            return;
        }
        self.notice(if russian(){"Нет свободного прохода к стулу"}else{"Clear the aisle beside this chair"}.into());
    }

    pub(super) fn end_guest(&mut self){
        let Some(g)=self.resident.guest.as_mut() else{return;};
        if g.time<=0. {
            self.clear_guest();
        }else{
            g.leaving=true;
            g.offer=None;
        }
    }
    pub(super) fn clear_guest(&mut self){
        if let Some(g)=self.resident.guest.take(){
            self.dining[g.chair]=0.;
            self.resident.stop_walking();
        }
    }

    pub(super) fn offer_to_guest(&mut self,kind:OfferKind,at:Vec3)->bool{
        let Some(g)=self.resident.guest.as_mut().filter(|g|g.seated()) else{return false;};
        if (at-g.centre()).length_squared()>2.0 || g.offer.is_some(){return false;}
        g.offer=Some(Offer{kind,at,remaining:OFFER_SPAN109});
        let (ru,en)=match kind{
            OfferKind::Meal(_)=>("Блюдо предложено","Meal offered"),
            OfferKind::Drink(_)|OfferKind::Mug=>("Напиток подан","Drink served"),
        };
        self.notice(if russian(){ru}else{en}.into());
        true
    }

    pub(super) fn dining_guest_action(&mut self,chair:usize,action:Action){
        if !self.guest_choices(chair).contains(&action){return;}
        match action{
            Action::InviteDinner=>self.start_guest(chair),
            Action::EndDinner=>self.end_guest(),
            Action::OfferMeal=>{self.offer_to_guest(OfferKind::Meal(self.kitchen.galley.meal),galley::DISH);}
            Action::OfferDrink=>{
                if let Some((i,p))=self.kitchen.beverages.guest_drink(chair){
                    self.offer_to_guest(OfferKind::Drink(i),p);
                }
            }
            _=>{}
        }
    }
}


// Interaction109: the tray, cup and dish remain real player-owned objects.
// Public to the room modules only: used by the old setting-down animations.
use super::{free_placement::{Foot,Landing}, placement::Surface};

const OFFER_SPAN109:f32=2.5;
fn flat_delta109(a:Vec3,b:Vec3)->Vec3{vec3(a.x-b.x,0.,a.z-b.z)}
fn guest_table_landing109(x:f32,z:f32)->Landing{
    Landing{surface:Object::DiningTable,at:super::furniture::dining_at(x,0.7785,z)}
}
pub(super) fn guest_mug_landing109(chair:usize)->Landing{
    guest_table_landing109(-1.153,if chair==0{5.900}else{6.954})
}
const MUG_FOOT109:Foot=Foot{radius:0.084,height:0.123};

impl Offer{
    pub(super) fn gesture109(self,guest:Vec3,yaw:f32)->Option<(Vec3,f32,bool)>{
        // Resident's existing right hand acknowledges at the open edge of the
        // setting, never pretending to hold a cup/dish still owned by the table.
        let age=OFFER_SPAN109-self.remaining;
        let gain=ease(age,0.12,0.55)*(1.-ease(age,1.12,1.78));
        if gain<=0.002{return None;}
        let inverse=super::Quat::from_rotation_y(-yaw);
        let centre=vec3(self.at.x,0.,self.at.z);
        let delta=flat_delta109(centre,guest);
        let toward=delta.try_normalize().unwrap_or(Vec3::Z);
        let local=inverse*(toward*(delta.length()-0.14).clamp(0.28,0.57));
        let top=0.88+if matches!(self.kind,OfferKind::Meal(_)){0.007}else{0.021};
        // Keep the hand palm above the tabletop even for a plate on its far side.
        Some((vec3(local.x.clamp(-0.37,0.37),top,local.z.clamp(0.24,0.55)),gain*0.80,false))
    }
}
impl Room {
    fn guest_reach109(&self,g:Guest,p:Landing,foot:Foot)->bool{
        p.surface==Object::DiningTable
            && self.eye.distance_squared(p.at+Vec3::Y*0.055)<(self.settings.reach_m-0.045).powi(2)
            && flat_delta109(p.at,g.centre()).length_squared()<0.79*0.79
            && super::home::zone(self.eye)==super::home::zone(p.at)
            && self.free_clear(p,foot)
    }

    fn guest_landing109(&self,g:Guest,foot:Foot,meal:bool)->Option<Landing>{
        let outer=g.chair==1;
        let centres=if meal {
            // Plates prefer a separate lane from the drink and from the runner.
            if outer {[(-1.796,6.882),(-1.826,6.857),(-1.783,6.841)]}
            else {[(-1.796,5.975),(-1.826,6.003),(-1.783,6.026)]}
        }else if outer {[(-1.19,6.923),(-1.197,6.69),(-1.795,6.938)]}
        else {[(-1.19,5.909),(-1.197,6.22),(-1.795,5.918)]};
        centres.into_iter().map(|(x,z)|guest_table_landing109(x,z))
            .find(|&p|self.guest_reach109(g,p,foot))
    }

    fn guest_for_target109(&self,obj:Object)->Option<Guest>{
        let g=self.resident.guest.filter(|g|g.seated() && g.offer.is_none())?;
        (obj==Object::Resident || obj==Object::DiningChair(g.chair)).then_some(g)
    }

    fn guest_invite_table109(&self)->Option<usize>{
        let table=super::furniture::DINING+Vec3::Y*0.39;
        if self.busy_hand() || self.kitchen.carrying() || self.seat.is_some()
            || self.kitchen.galley.meal!=0 || !self.pointer.looking()
            || self.eye.distance_squared(table)>self.settings.reach_m.powi(2) {
            return None;
        }
        let preferred=usize::from(self.eye.z>=table.z);
        [preferred,1-preferred].into_iter().find(|&chair|self.guest_candidate(chair))
    }

    pub(super) fn guest_context_action109(&self,obj:Object)->Option<Action>{
        if matches!(obj,Object::DiningTable|Object::Station(galley::TABLE)){
            return self.guest_invite_table109().map(|_|Action::InviteDinner);
        }
        let g=self.guest_for_target109(obj)?;
        if !self.has_resident || self.motion.is_some() || self.flight.is_some() || self.airtime>0.
            || self.seat.is_some() || !self.pointer.looking() || self.panel_open()
            || self.apartment.reserved(obj) || self.apartment.reserved(Object::DiningTable)
            || self.interactions.reserved() || self.carry.is_some()
            || self.kitchen.stock.held.is_some() || self.kitchen.beverages.flavor_hand.is_some()
        {return None;}
        if let Some(meal)=self.kitchen.galley.held_meal{
            return self.guest_landing109(g,meal.foot(),true).map(|_|Action::OfferMeal);
        }
        if let Some(id)=self.kitchen.beverages.held {
            return (self.kitchen.beverages.guest_servable109(id)
                && self.guest_landing109(g,self.kitchen.beverages.foot(id),false).is_some())
                .then_some(Action::OfferDrink);
        }
        if self.drink.held && self.can_sip() && self.guest_reach109(g,guest_mug_landing109(g.chair),MUG_FOOT109){
            return Some(Action::OfferDrink);
        }
        None
    }

    pub(super) fn dispatch_guest_context109(&mut self,obj:Object,action:Action,gesture:super::settings::Gesture)->bool{
        if self.guest_context_action109(obj)!=Some(action){return false;}
        if action==Action::InviteDinner{
            if let Some(i)=self.guest_invite_table109(){self.start_guest(i);}
            return true;
        }
        let Some(g)=self.guest_for_target109(obj) else{return false;};
        if let Some(meal)=self.kitchen.galley.held_meal{
            if let Some(p)=self.guest_landing109(g,meal.foot(),true){
                self.start_free_meal(p,gesture);
            }
        }else if let Some(id)=self.kitchen.beverages.held{
            if let Some(p)=self.guest_landing109(g,self.kitchen.beverages.foot(id),false){
                self.start_free_drink(id,p,gesture);
            }
        }else if self.drink.held {
            // Same translucent hand and ceramic handle grip as an ordinary
            // mug placement; only the real guest-side surface differs.
            self.motion=Some(super::Motion{
                action:Action::SetCup,object:Object::DiningChair(g.chair),hand:self.drink.hand,
                time:0.,duration:1.21,speed:1.,sounds:None,gesture,
                start:self.eye,angles:[self.yaw,self.pitch],
            });
        }
        true
    }

    pub(super) fn guest_mug_clear109(&self,chair:usize)->bool{
        self.free_clear(guest_mug_landing109(chair),MUG_FOOT109)
    }

    pub(super) fn guest_landed109(&mut self,kind:OfferKind,at:Vec3)->bool{
        let Some(g)=self.resident.guest.filter(|g|g.seated() && g.offer.is_none())else{return false;};
        // A counter or a distant place on the table is not an implicit offer.
        if flat_delta109(at,g.centre()).length_squared()>0.79*0.79 {return false;}
        self.offer_to_guest(kind,at)
    }

    pub(super) fn guest_offer_exists109(&self,offer:Offer)->bool{
        let same=|at|flat_delta109(at,offer.at).length_squared()<0.075*0.075;
        match offer.kind{
            OfferKind::Meal(code)=>self.kitchen.galley.meal==code
                || self.kitchen.galley.free_meals.get(code as usize).and_then(|p|*p).is_some_and(|p|same(p.at)),
            OfferKind::Drink(id)=>self.kitchen.beverages.guest_placed109(id).is_some_and(same),
            OfferKind::Mug=>!self.drink.held && self.can_sip()
                && matches!(self.drink.place,Surface::Dining|Surface::GuestDining(_))
                && same(self.surface_cup239(self.drink.place)),
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn qa109(){
    use super::{actions::Step,dinner::Meal,control::Mode};
    fn vacant(chair:usize)->Room{
        let mut room=Room::default();
        room.has_resident=true;room.can_lift=true;room.pointer=Mode::Look;
        let c=floor_seat(chair);
        room.eye=vec3(-0.99,1.34,c.z+if chair==0{0.52}else{-0.52});
        room.resident.position=c;room.resident.yaw=if chair==0{0.}else{std::f32::consts::PI};
        room.resident.guest=Some(Guest{chair,aisle:c,time:1.,age:4.,leaving:false,offer:None});
        room
    }
    fn move_frames(r:&mut Room,n:usize){for _ in 0..n {r.tick(0.016);}}
    for chair in 0..2{
        let mut r=vacant(chair);
        r.kitchen.galley.held_meal=Some(Meal::Soup);
        r.kitchen.phase=super::kitchen::Phase::Served;
        assert!(r.available(Object::Resident).contains(&Action::OfferMeal),"direct dish offer unavailable");
        assert!(r.target_from_aim(Some(Object::Resident),0.72)==Some(Object::Resident));
        assert!(r.target_from_aim(Some(Object::Door(0)),0.51)!=Some(Object::Resident),"doors retain actual ray");
        r.act(Object::Resident,Step::plain(Action::OfferMeal),r.settings.gesture);
        assert!(r.dinner_pose().is_some() && r.resident.guest.unwrap().offer.is_none());
        move_frames(&mut r,85);
        assert!(r.kitchen.galley.held_meal.is_none());
        let at=r.kitchen.galley.free_meals[1].expect("the original dish remains on table");
        assert!(at.surface==Object::DiningTable);
        let offer=r.resident.guest.unwrap().offer.expect("reaction only after contact");
        assert!(matches!(offer.kind,OfferKind::Meal(1)) && r.guest_offer_exists109(offer));
        let mut fixture=false;
        for _ in 0..48{fixture|=r.advance_resident(0.016,true,true,true,true,0.).fixture.is_some();}
        assert!(fixture,"supported guest uses native fixture hand acknowledgment");
        r.kitchen.galley.free_meals[1]=None;
        r.advance_resident(0.016,true,true,true,true,0.);
        assert!(r.resident.guest.unwrap().offer.is_none(),"moved plate ends acknowledgment");

        let mut r=vacant(chair);
        r.kitchen.beverages.qa_hold_guest109(false);
        assert!(!r.available(Object::Resident).contains(&Action::OfferDrink),"sealed package is not served as ready");
        r.kitchen.beverages.qa_hold_guest109(true);
        assert!(r.available(Object::Resident).contains(&Action::OfferDrink));
        r.act(Object::Resident,Step::plain(Action::OfferDrink),r.settings.gesture);
        assert!(r.resident.guest.unwrap().offer.is_none());
        move_frames(&mut r,65);
        assert_eq!(r.kitchen.beverages.held,None);
        let offer=r.resident.guest.unwrap().offer.expect("actual drink contact triggers response");
        assert!(matches!(offer.kind,OfferKind::Drink(0)) && r.guest_offer_exists109(offer));

        let mut r=vacant(chair);
        r.drink.held=true;r.drink.level=0.5;
        assert!(r.available(Object::Resident).contains(&Action::OfferDrink));
        r.act(Object::Resident,Step::plain(Action::OfferDrink),r.settings.gesture);
        assert!(r.drink.held && r.resident.guest.unwrap().offer.is_none());
        move_frames(&mut r,82);
        assert!(!r.drink.held);assert_eq!(r.drink.level,0.5,"offer cannot silently drink the player's mug");
        assert!(r.drink.place==Surface::GuestDining(chair));
        let offer=r.resident.guest.unwrap().offer.expect("cup is placed in one real position");
        assert!(matches!(offer.kind,OfferKind::Mug) && r.guest_offer_exists109(offer));
    }
    let mut empty=vacant(0);empty.clear_guest();empty.has_resident=false;
    assert!(!empty.available(Object::DiningTable).contains(&Action::InviteDinner));
    eprintln!("GUEST109_OK two_seats=2 actual_meal=1 glass_or_package=1 ceramic_mug=1 no_clone=1 contact_before_ack=1 hand_only=1");
}

#[cfg(feature="room-dev")]
pub(super) fn screenshot109(room:&mut Room,mode:&str,index:usize)->Option<(Vec3,Vec3)>{
    let (item,chair)=match mode{
        "guest109-dish"=>(0,0),"guest109-drink"=>(1,0),"guest109-mug"=>(2,1),_=>return None,
    };
    if !room.has_resident {
        static ONCE:std::sync::OnceLock<()>=std::sync::OnceLock::new();
        ONCE.get_or_init(||eprintln!("GUEST109_VIEW_NO_RIG no compatible resident loaded"));
        return None;
    }
    let c=floor_seat(chair);
    let eye=vec3(-0.99,1.34,c.z+if chair==0{0.52}else{-0.52});
    let target=c+Vec3::Y*0.88;
    let d=(target-eye).normalize_or_zero();
    room.eye=eye;room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
    room.pointer=super::control::Mode::Look;room.seat=None;room.motion=None;room.dining[chair]=0.;
    room.resident.position=c;room.resident.yaw=if chair==0{0.}else{std::f32::consts::PI};
    room.resident.guest=Some(Guest{chair,aisle:c,time:1.,age:4.,leaving:false,offer:None});
    room.kitchen.galley.held_meal=None;
    room.kitchen.galley.pending_free=None;
    room.kitchen.galley.free_meals[1]=None;
    room.kitchen.galley.meal=0;
    room.kitchen.beverages=super::beverages::Drinks::default();
    room.drink=super::drink::Mug::default();
    match item{
        0=>{
            room.kitchen.galley.held_meal=Some(super::dinner::Meal::Soup);
            room.kitchen.phase=super::kitchen::Phase::Served;
            room.kitchen.galley.soup_mix=15;
        }
        1=>room.kitchen.beverages.qa_hold_guest109(true),
        _=>{room.drink.level=0.6;room.drink.held=true;room.drink.tea=true;}
    }
    if index>0{
        let action=if item==0{Action::OfferMeal}else{Action::OfferDrink};
        if room.dispatch_guest_context109(Object::Resident,action,room.settings.gesture){
            if index==1 {
                if let Some(m)=room.motion.as_mut(){m.time=m.duration*0.48;}
            }else{
                let transfer=room.motion.as_ref().map(|m|(m.object,m.action,m.duration));
                if let Some((object,action,end))=transfer{
                    if let Object::Beverage(i)=object{room.beverage_step(i,action,0.,end,end);}
                    else if action==Action::PutMeal{room.commit_meal_action(object,action);}
                    else if action==Action::SetCup{room.cup_step(object,action,0.,end,end,1.);}
                    room.motion=None;
                    if let Some(offer)=room.resident.guest.as_mut().and_then(|g|g.offer.as_mut()){
                        offer.remaining=1.85;
                    }
                }
            }
        }
    }
    Some((eye,target))
}
