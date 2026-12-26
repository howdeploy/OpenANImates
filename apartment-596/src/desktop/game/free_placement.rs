//! Point placement is intentionally limited to measured flat worktop regions.
//! The same footprint, hit test and stored position drive picking and preview.
use super::{beverages, dinner::Meal, home, vec3, Action, Object, Room, Vec3};

#[derive(Clone,Copy)]
pub(super) struct Landing {pub surface:Object,pub at:Vec3}
#[derive(Clone,Copy)]
pub(super) enum Held {Drink(usize),Dish(Meal)}
#[derive(Clone,Copy)]
pub(super) struct Foot {pub radius:f32,pub height:f32}
impl Held {
    pub(super) fn foot(self)->Foot{
        match self{
            Self::Drink(i)=>Foot{radius:beverages::WIDTH[i]*0.5,height:beverages::HEIGHT[i]},
            Self::Dish(m)=>m.foot(),
        }
    }
}
#[derive(Clone,Copy)]
struct Surface{ object:Object,y:f32, x:[f32;2],z:[f32;2] }
const SURFACES:[Surface;5]=[
    Surface{object:Object::CoffeeTable,y:0.476,x:[1.84,2.61],z:[-1.45,-0.76]},
    Surface{object:Object::Kitchen,y:0.928,x:[-3.46,-3.235],z:[4.335,4.766]},
    Surface{object:Object::Kitchen,y:0.928,x:[-3.58,-3.235],z:[6.215,6.510]},
    Surface{object:Object::Kitchen,y:0.928,x:[-3.64,-3.235],z:[7.800,8.320]},
    Surface{object:Object::DiningTable,y:0.7785,x:[-2.037+super::furniture::DINING_DX,-1.009+super::furniture::DINING_DX],
        z:[5.786+super::furniture::DINING_DZ,7.068+super::furniture::DINING_DZ]},
];
impl Surface{
    fn fits(self,at:Vec3,r:f32)->bool{
        self.y==at.y && self.x[0]+r<=at.x && at.x<=self.x[1]-r &&
            self.z[0]+r<=at.z && at.z<=self.z[1]-r
    }
}
pub(super) fn saved_landing(surface:u8,x_mm:i16,z_mm:i16)->Option<Landing>{
    let object=match surface{0=>Object::Kitchen,1=>Object::DiningTable,_=>return None};
    let profile=SURFACES.iter().find(|p|p.object==object)?;
    let x=f32::from(x_mm)/1000.; let z=f32::from(z_mm)/1000.;
    let at=if surface==1 {super::furniture::dining_at(x,profile.y,z)}else{vec3(x,profile.y,z)};
    Some(Landing{surface:object,at})
}
pub(super) fn saved_coords(at:Vec3)->(u8,i16,i16){
    let surface=if at.y>0.85{0}else{1};
    // Preserve the established on-disk coordinate frame across upgrades and rollback.
    let (x,z)=if surface==1 {(at.x-super::furniture::DINING_DX,at.z-super::furniture::DINING_DZ)}else{(at.x,at.z)};
    (surface,(x*1000.).round() as i16,(z*1000.).round() as i16)
}
pub(super) fn overlap(at:Vec3,foot:Foot,p:Vec3,h:Vec3)->bool{
    if at.y+foot.height+0.014<p.y-h.y || at.y+0.005>p.y+h.y {return false;}
    let dx=((at.x-p.x).abs()-h.x).max(0.);
    let dz=((at.z-p.z).abs()-h.z).max(0.);
    dx*dx+dz*dz<(foot.radius+0.016).powi(2)
}
impl Room{
    pub(super) fn free_hand(&self)->Option<Held>{
        self.kitchen.beverages.held.map(Held::Drink)
            .or_else(||self.kitchen.galley.held_meal.filter(|m|m.code()<16).map(Held::Dish))
    }
    pub(super) fn free_click(&self)->Option<(Landing,Held)>{
        let h=self.free_hand()?;
        let (hit,t)=self.aim(true);
        self.free_aim(hit,t,h).map(|p|(p,h))
    }
    pub(super) fn free_aim(&self,hit:Option<Object>,hit_depth:f32,h:Held)->Option<Landing>{
        if self.flight.is_some() || self.airtime>0. || self.seat.is_some() || !self.pointer.looking() ||
            self.motion.is_some() || self.panel_open() || self.interactions.reserved() ||
            self.kitchen.stock.held.is_some() || self.kitchen.beverages.flavor_hand.is_some(){return None;}
        let ray=self.rotation()*Vec3::NEG_Z;
        if ray.y>= -0.11{return None;}
        for s in SURFACES.iter().filter(|s|Some(s.object)==hit){
            if s.object==Object::CoffeeTable && matches!(h,Held::Drink(_)){continue;}
            let t=(s.y-self.eye.y)/ray.y;
            // Both the actual reticle and an analytic ray/plane intersection
            // must identify this tabletop, not its vertical rim or its back.
            if !(0.20..=self.settings.reach_m-0.035).contains(&t) || (t-hit_depth).abs()>0.027 {continue;}
            let raw=self.eye+ray*t;
            let p=Landing{surface:s.object,at:vec3(raw.x,s.y,raw.z)};
            let foot=match h{Held::Drink(i)=>self.kitchen.beverages.foot(i),Held::Dish(_)=>h.foot()};
            if home::zone(self.eye)!=home::zone(p.at){continue;}
            if self.free_clear(p,foot) {return Some(p);}
            // Snap a near miss only on the same measured tabletop. Candidate
            // points still need the complete footprint/clearance test and a
            // clear line. No snap across gaps, through props, or onto new surfaces.
            if self.apartment.reserved(s.object){continue;}
            let inset=foot.radius+0.019;
            if s.x[0]+inset>s.x[1]-inset || s.z[0]+inset>s.z[1]-inset {continue;}
            if raw.x<s.x[0]-0.035 || raw.x>s.x[1]+0.035 ||
                raw.z<s.z[0]-0.035 || raw.z>s.z[1]+0.035 {continue;}
            let at=vec3(raw.x.clamp(s.x[0]+inset,s.x[1]-inset),s.y,raw.z.clamp(s.z[0]+inset,s.z[1]-inset));
            let d=at-raw;
            if d.length_squared()>0.095*0.095 || self.eye.distance(at)>self.settings.reach_m-0.035 {continue;}
            let near=Landing{surface:s.object,at};
            if self.free_clear(near,foot) && self.destination_visible120(at+Vec3::Y*0.055,s.object){return Some(near);}
        }
        None
    }
    // One representative real, clear footprint per already supported region.
    // We do not draw the entire rectangular worktop as valid when an object
    // occupies it. At most four marks, sampled only while a dish/drink is held.
    pub(super) fn free_destinations120(&self,h:Held)->[Option<Landing>;5]{
        let foot=match h{Held::Drink(i)=>self.kitchen.beverages.foot(i),Held::Dish(_)=>h.foot()};
        let zone=home::zone(self.eye);
        if self.seat.is_some() || self.kitchen.stock.held.is_some() ||
            self.kitchen.beverages.flavor_hand.is_some(){return [None;5];}
        SURFACES.map(|s|{
            if s.object==Object::CoffeeTable && matches!(h,Held::Drink(_)){return None;}
            if self.apartment.reserved(s.object){return None;}
            let g=foot.radius+0.024;
            let [x0,x1]=[s.x[0]+g,s.x[1]-g];
            let [z0,z1]=[s.z[0]+g,s.z[1]-g];
            if x0>x1 || z0>z1{return None;}
            [(0.5,0.5),(0.76,0.20),(0.76,0.80),(0.22,0.23),(0.22,0.77)]
                .into_iter().filter_map(|(x,z)|{
                    let at=vec3(x0+(x1-x0)*x,s.y,z0+(z1-z0)*z);
                    let p=Landing{surface:s.object,at};
                    let dx=at-self.eye;
                    let distance=dx.length();
                    if zone!=home::zone(at) || !(0.18..6.6).contains(&distance)
                        || !self.free_clear(p,foot) || !self.destination_visible120(at+Vec3::Y*0.087,s.object){return None;}
                    Some(p)
                }).next()
        })
    }

    pub(super) fn free_clear(&self,p:Landing,foot:Foot)->bool{
        if !p.at.is_finite() || !SURFACES.iter().any(|s|s.object==p.surface && s.fits(p.at,foot.radius+0.018)){
            return false;
        }
        // Static props really baked into the GLB (fixed worktop accessories
        // and the dining runner/centre pieces) have no CPU interaction AABB.
        // These padded keep-outs were measured from vertical mesh rays.
        let keepouts=[
            (Object::Kitchen,vec3(-3.4675,0.979,6.440),vec3(0.1325,0.081,0.090)),
            (Object::Kitchen,vec3(-3.563,0.979,8.307),vec3(0.102,0.095,0.117)),
            (Object::Kitchen,vec3(-3.694,0.941,8.1245),vec3(0.064,0.016,0.064)),
            (Object::DiningTable,super::furniture::dining_at(-1.495,0.831,6.530),vec3(0.105,0.090,0.380)),
        ];
        if keepouts.into_iter().any(|(s,at,half)|s==p.surface && overlap(p.at,foot,at,half)){
            return false;
        }
        // Leave all earlier guest/support sockets usable as a separate affordance.
        if beverages::named_bases().any(|v|v.distance_squared(p.at)<(foot.radius+0.050).powi(2)){
            return false;
        }
        let (at,half)=self.phone.hit_box();
        if !self.phone.held && overlap(p.at,foot,at,half){return false;}
        if !self.remote.held && overlap(p.at,foot,self.remote.home(),vec3(0.089,0.027,0.089)){return false;}
        if !self.drink.held && overlap(p.at,foot,self.surface_cup239(self.drink.place),vec3(0.105,0.078,0.090)){return false;}
        !self.volumes().any(|(obj,at,half)|obj!=p.surface && overlap(p.at,foot,at,half))
    }
    pub(super) fn free_choices(&self)->Vec<Action>{
        match self.free_click(){
            Some((_,Held::Drink(_)))=>vec![Action::SetCup],
            Some((_,Held::Dish(_)))=>vec![Action::PutMeal],
            _=>vec![],
        }
    }
    pub(super) fn free_marker(&self)->Option<Vec3>{
        if self.wheel.is_some(){return None;}
        let h=self.free_hand()?;
        let (hit,t)=self.aim(true);
        if matches!(h,Held::Drink(_)) && self.aimed_bar_spot(hit,t).is_some(){return None;}
        if matches!(h,Held::Dish(_)) && hit.is_some_and(|o|self.may_put_meal(o)){return None;}
        Some(self.free_aim(hit,t,h)?.at)
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify()->String{
    use super::{actions,galley,kitchen};
    fn aim(r:&mut Room,to:Vec3){
        let d=(to-r.eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    }
    fn do_it(r:&mut Room,o:Object,a:Action){
        assert!(r.available(o).contains(&a),"free placement action unavailable");
        r.act(o,actions::Step::plain(a),r.settings.gesture);
        assert!(r.motion.is_some());
        for _ in 0..110{r.tick(0.016);}
        assert!(r.motion.is_none());
    }
    let mut r=Room::default();
    let mut breakfast=Room::default();
    breakfast.eye=vec3(1.59,1.54,-1.1);
    breakfast.kitchen.fry.plated=true;
    breakfast.kitchen.galley.held_meal=Some(Meal::Breakfast);
    aim(&mut breakfast,vec3(2.18,0.476,-1.10));
    assert!(breakfast.target()==Some(Object::FreePlacement));
    do_it(&mut breakfast,Object::FreePlacement,Action::PutMeal);
    let plate=breakfast.kitchen.galley.free_meals[2].unwrap();
    assert!(plate.surface==Object::CoffeeTable);
    aim(&mut breakfast,plate.at+Vec3::Y*0.04);
    assert!(breakfast.target()==Some(Object::LooseMeal(2)));
    do_it(&mut breakfast,Object::LooseMeal(2),Action::TakeMeal);
    assert_eq!(breakfast.kitchen.galley.held_meal,Some(Meal::Breakfast));
    eprintln!("BEDROOM152_BREAKFAST_OK");
    let dish=Meal::Soup;
    let at=super::furniture::dining_at(-1.835,0.7785,6.785);
    let to=Landing{surface:Object::DiningTable,at};
    let cup=Held::Drink(0).foot();
    let foot=dish.foot();
    assert!(r.free_clear(to,foot));
    assert!(!r.free_clear(Landing{at:super::furniture::dining_at(-2.033,0.7785,6.785),..to},foot));
    assert!(!r.free_clear(Landing{surface:Object::Solid,at},cup));
    assert!(!r.free_clear(Landing{at:super::furniture::dining_at(-1.59,0.780,6.942),..to},cup)); // guest socket
    assert!(!r.free_clear(Landing{surface:Object::Kitchen,at:vec3(-3.36,0.928,5.615)},cup)); // sink
    r.kitchen.phase=kitchen::Phase::Served;
    r.kitchen.galley.held_meal=Some(dish);
    r.eye=super::furniture::dining_at(-2.52,1.58,6.75);
    aim(&mut r,at);
    assert!(r.free_aim(Some(Object::Solid),0.5,Held::Dish(dish)).is_none());
    assert!(r.free_aim(Some(Object::DiningTable),0.5,Held::Dish(dish)).is_none());
    assert!(r.target()==Some(Object::FreePlacement),"verified dining target");
    do_it(&mut r,Object::FreePlacement,Action::PutMeal);
    let placed=r.kitchen.galley.free_meals[dish.code() as usize].expect("free bowl location");
    assert!((placed.at-at).length()<0.003 && r.kitchen.galley.held_meal.is_none());
    assert!(!r.available(Object::Soup).contains(&Action::TakeMeal));
    assert!(!r.free_clear(to,cup),"an existing bowl blocks new placement");
    aim(&mut r,at+Vec3::Y*0.04);
    assert!(r.target()==Some(Object::LooseMeal(dish.code())));
    do_it(&mut r,Object::LooseMeal(dish.code()),Action::TakeMeal);
    assert!(r.kitchen.galley.free_meals[dish.code() as usize].is_none()
        && r.kitchen.galley.held_meal==Some(dish));

    r.kitchen.galley.held_meal=None;
    r.kitchen.phase=kitchen::Phase::Empty;
    r.kitchen.beverages.held=Some(0);
    aim(&mut r,at);
    assert!(r.target()==Some(Object::FreePlacement));
    do_it(&mut r,Object::FreePlacement,Action::SetCup);
    assert_eq!(r.kitchen.beverages.held,None);
    assert!(!r.free_clear(to,foot));
    aim(&mut r,at+Vec3::Y*0.070);
    assert!(r.target()==Some(Object::Beverage(0)),"placed drink remains visible with fridge closed");
    do_it(&mut r,Object::Beverage(0),Action::TakeCup);
    assert_eq!(r.kitchen.beverages.held,Some(0));
    assert_eq!(r.kitchen.galley.meal,0);
    assert_eq!(galley::TABLE,7);
    // A support under the same current ray produces the exact real
    // footprint, never a preview through the wrong wall or on a rim.
    aim(&mut r,at);
    let (hit,t)=r.aim(true);
    let mark=r.placement_preview109(Object::FreePlacement,Action::SetCup,hit,t)
        .expect("same free drink target and preview");
    assert!((mark.at-at).length()<0.003);
    assert!(r.placement_preview109(Object::FreePlacement,Action::SetCup,Some(Object::Solid),t).is_none());
    let mut phone=Room::default();
    phone.phone.held=true;
    let (target,base)=super::phone::SPOTS[3];
    let aim_data=[vec3(-0.72,1.58,base.z+0.20),vec3(-0.84,1.58,base.z-0.28),vec3(-1.02,1.58,base.z+0.22)]
        .into_iter().find_map(|eye|{
            phone.eye=eye;aim(&mut phone,base);
            let (hit,t)=phone.aim(true);
            (phone.pointed_socket_action109(target,hit,t)==Some(Action::SetPhone)).then_some((hit,t))
        });
    let (hit,t)=aim_data.expect("dining phone placement is physically reachable");
    assert!(phone.placement_preview109(target,Action::SetPhone,hit,t).is_some());
    phone.kitchen.galley.free_meals[Meal::Soup.code() as usize]=Some(Landing{
        at:base-Vec3::Y*super::phone::BASE,surface:target,
    });
    assert!(!phone.socket_commit109(target,Action::SetPhone));
    assert!(phone.placement_preview109(target,Action::SetPhone,hit,t).is_none());
    super::beverages::placement_qa109();
    "Free tabletop ray and return for real soup bowl and drink; shared occupancy, walls, rim, sink and named guest spot rejected; default serving remains separate.\n".into()
}
