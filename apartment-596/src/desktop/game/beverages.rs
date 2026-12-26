//! Individual fridge drinks. UI, state and mesh agree on one physical slot per kind.
use super::{Action,Object,Room,Motion,Vec3,Mat4,Quat,HandSide,vec3,smooth,russian};
use super::{actions,settings,interior,free_placement::Foot};
pub(super) const COUNT:usize=crate::profile::ROOM_DRINK_COUNT;
const LAST_PACKAGE:usize=COUNT-1;
// Leave the Kitchen102 slots unchanged for the five Monster cans.
const CRUSHABLE:[usize;9]=[0,1,2,9,10,3,11,12,13];
const CRUSH_HEIGHT:f32=0.54;
const CRUSH_WIDTH:f32=1.08;
fn crush_bit(id:usize)->Option<u32>{
    CRUSHABLE.iter().position(|&n|n==id).map(|slot|1u32<<(COUNT+slot))
}
fn inspection(u:f32)->[f32;3]{
    let front=super::smooth((u/0.16).clamp(0.,1.))*(1.-super::smooth(((u-0.86)/0.14).clamp(0.,1.)));
    let turn=((u-0.17)/0.66).clamp(0.,1.);
    // Keep the front stable at each end, face the side/back, then roll the
    // top rim toward the camera before lowering the can.
    let heading=std::f32::consts::TAU*super::smooth(turn);
    let tilt=0.21*front+0.37*super::smooth(((u-0.59)/0.16).clamp(0.,1.))*front;
    [front,heading,tilt]
}
fn press(u:f32)->f32{super::smooth(((u-0.26)/0.48).clamp(0.,1.))}
// One reusable glass, not an inventory. Only the packaged beverages are
// serialized; a reload never creates a second glass or refills a held bottle.
pub(super) const MIXED:usize=COUNT;
pub(super) const TOTAL:usize=COUNT+1;
// UI-only aim target for the held item's real empty door socket.
pub(super) const RACK_HOME108:usize=usize::MAX;
pub(super) const GLASS_HOME108:usize=usize::MAX-1;
const GLASS_HOME:Vec3=vec3(-3.510,0.928,8.140);
const DOSE_ML:u16=60;
// Carbonation of poured ingredients. Plain herbal drink does not add gas.
const FIZZ:[f32;COUNT]=[0.82,0.82,0.77,0.91,0.72,0.,0.,1.,0.94,0.78,0.76,0.88,0.94,0.86];
const INK:[Vec3;COUNT]=[
    vec3(0.61,0.80,0.27),vec3(0.24,0.61,0.90),vec3(0.66,0.74,0.52),
    vec3(0.99,0.66,0.30),vec3(0.70,0.85,0.54),vec3(0.84,0.91,0.92),
    vec3(0.48,0.37,0.23),vec3(0.38,0.16,0.08),vec3(0.96,0.48,0.17),vec3(0.98,0.42,0.45),vec3(1.,0.63,0.75),vec3(0.95,0.72,0.22),
    vec3(0.96,0.48,0.17),vec3(0.99,0.55,0.36),
];

impl Room {
    fn bar_reachable(&self)->bool {
        self.eye.x> -3.24 && self.flight.is_none() && self.airtime==0. && self.seat.is_none()
            && self.eye.distance(GLASS_HOME+Vec3::Y*0.065)<self.settings.reach_m-0.055
            && super::home::zone(self.eye)=="living_room"
    }
    pub(super) fn can_mix_from(&self,i:usize)->bool {
        let d=&self.kitchen.beverages;
        i<COUNT && d.held==Some(i) && d.fillable(i)>0
            && d.items[MIXED].spot.is_none() && d.items[MIXED].free.is_none() && self.bar_reachable()
            && !self.interactions.reserved() && self.carry.is_none()
    }
    pub(super) fn source_fill_pose(&self)->[[f32;4];3]{
        let d=&self.kitchen.beverages;
        let transfer=self.motion.as_ref().filter(|m|matches!(m.action,Action::On|Action::Move))
            .and_then(|m|if let Object::Beverage(i @ 0..=11)=m.object{
                let u=m.time/m.duration;
                (u<0.74).then_some((i,smooth(((u-0.52)/0.22).clamp(0.,1.))*f32::from(d.pour_units)))
            }else{None});
        // The three rows are the old material slots. Only IDs 4..8
        // have separate bottle liquid meshes; the new cans use barState only.
        let mut levels=[[0.;4];3];
        for i in 0..levels.len()*4{
            let out=transfer.filter(|t|t.0==i).map_or(0.,|t|t.1);
            levels[i/4][i%4]=(f32::from(d.items[i].sips)-out).max(0.)/f32::from(SERVES[i]);
        }
        levels
    }
    pub(super) fn bar_fill_pose(&self)->([f32;4],[f32;4],Option<[f32;3]>) {
        let d=&self.kitchen.beverages;
        let mut fill=d.items[MIXED].sips as f32;
        let mut color=d.mix_ink;
        let mut fizz=d.mix_fizz;
        let mut flow=0.;
        let mut stream_ink=None;
        if let Some(m)=self.motion.as_ref().filter(|m|matches!(m.action,Action::On|Action::Move)) {
            if let Object::Beverage(i @ 0..=LAST_PACKAGE)=m.object {
                let u=m.time/m.duration;
                flow=smooth(((u-0.52)/0.07).clamp(0.,1.))*(1.-smooth(((u-0.74)/0.08).clamp(0.,1.)));
                if flow>=0.002 {stream_ink=Some(INK[i].to_array());}
                if u<0.74 {
                    let portion=f32::from(d.pour_units)*smooth(((u-0.52)/0.22).clamp(0.,1.));
                    let sum=fill+portion;
                    if sum>0.001 {
                        color=(color*fill+INK[i]*portion)/sum;
                        fizz=(fizz*fill+FIZZ[i]*portion)/sum;
                    }
                    fill=sum;
                }
            }
        }
        ([fill/SERVES[MIXED] as f32,d.garnish as f32,flow,1.],color.extend(fizz).to_array(),stream_ink)
    }
}


const CANONICAL:Vec3=vec3(-3.53,1.410,4.22);
pub(super) const HEIGHT:[f32;TOTAL]=[0.145,0.145,0.145,0.108,0.154,0.148,0.151,0.188,0.188,0.145,0.145,0.134,0.115,0.134,0.125];
pub(super) const WIDTH:[f32;TOTAL]=[0.061,0.061,0.061,0.055,0.052,0.054,0.063,0.054,0.058,0.061,0.061,0.050,0.066,0.050,0.075];
const SERVES:[u8;TOTAL]=[3,3,3,2,2,2,3,4,4,3,3,3,4,3,3];
const NAMES:[(&str,&str);COUNT]=[
    ("Monster Original","Monster Original"),
    ("Monster Mango Loco","Monster Mango Loco"),
    ("Monster Zero Ultra","Monster Zero Ultra"),
    ("Citrus Fizz","Citrus Fizz"),
    ("Schweppes Indian Tonic","Schweppes Indian Tonic"),
    ("Bombay Sapphire","Bombay Sapphire"),
    ("Jägermeister","Jägermeister"),
    ("Coca-Cola","Coca-Cola"),
    ("Fanta Orange · бутылка","Fanta Orange · PET bottle"),
    ("Monster Pipeline Punch","Monster Pipeline Punch"),
    ("Monster Strawberry Dreams","Monster Strawberry Dreams"),
    ("Red Bull","Red Bull"),
    ("Fanta Orange · банка","Fanta Orange · can"),
    ("Red Bull Peach Edition","Red Bull Peach Edition"),
];
pub(super) fn name(i:usize)->(&'static str,&'static str) {if i==MIXED {("Барный стакан","Mixer glass")}else{NAMES.get(i).copied().unwrap_or(("Напиток","Drink"))}}

fn door_drink(i:usize)->bool{i<COUNT}
fn shelf_yaw(i:usize,door:f32)->f32{
    if door_drink(i){std::f32::consts::PI+1.78*door}else{0.}
}
fn transfer_yaw(i:usize,door:f32,from_shelf:bool,facing:Quat,progress:f32)->Quat{
    let shelf=if from_shelf{Quat::from_rotation_y(shelf_yaw(i,door))}else{Quat::IDENTITY};
    shelf.slerp(facing,progress)
}
fn opening_grip(i:usize,cap:f32)->(Vec3,Quat){
    // Mirrors the actual cap mesh local transform in room.vert. The point
    // is on top of a screw/crown closure, or on the metal rear of a pull tab.
    let cap=cap.clamp(0.,1.);
    let h=HEIGHT[i];
    if crush_bit(i).is_some(){
        let (sy,sz)=match i{
            3=>(0.108/0.145,0.0275/0.0305),
            11|13=>(0.134/0.145,0.0241/0.0271),
            12=>(0.115/0.145,0.0274/0.0271),
            _=>(1.,1.),
        };
        let pivot=vec3(0.,0.1413*sy,-0.0008*sz);
        let tab=vec3(0.,0.14319*sy,-0.0170*sz);
        let spin=Quat::from_rotation_x(0.92*(std::f32::consts::PI*cap).sin()+0.10*cap);
        (pivot+spin*(tab-pivot),spin)
    }else if matches!(i,4|7){
        let t=smooth(((cap-0.08)/0.74).clamp(0.,1.));
        let pivot=vec3(0.,h-0.007,-0.010);
        let pry=Quat::from_rotation_x(0.74*t);
        (pivot+pry*(vec3(0.,h,0.)-pivot)+vec3(0.025*t*t,0.044*t,0.012*t),pry)
    }else{
        // The cap itself rotates 4.4 radians while the fingers regrip; its
        // central point slides off the neck and the wrist follows that path.
        (vec3(0.032*cap*cap,h+0.047*cap,0.005*cap),Quat::IDENTITY)
    }
}
fn home_at(i:usize,door:f32)->Vec3{
    if i==MIXED{return GLASS_HOME;}
    const SITES:[Vec3;COUNT]=[
        vec3(-3.243,1.7365,4.000), // upper: five Monster finishes
        vec3(-3.243,1.7365,4.105),
        vec3(-3.243,1.7365,4.210),
        vec3(-3.243,1.4045,4.000), // middle: compact cans
        vec3(-3.243,1.0375,3.990), // lower: heavy glass and PET
        vec3(-3.243,1.0375,4.105),
        vec3(-3.243,1.0375,4.220),
        vec3(-3.243,1.0375,4.335),
        vec3(-3.243,1.0375,4.455),
        vec3(-3.243,1.7365,4.315),
        vec3(-3.243,1.7365,4.420),
        vec3(-3.243,1.4045,4.265),
        vec3(-3.243,1.4045,4.135),
        vec3(-3.243,1.4045,4.400),
    ];
    if door_drink(i){super::kitchen::moved(SITES[i],door)}else{super::kitchen::fridge(SITES[i])}
}
pub(super) fn shelf(i:usize)->Vec3 {home_at(i,1.)}
pub(super) fn centre(i:usize)->Vec3 { shelf(i)+Vec3::Y*(HEIGHT[i]*0.52) }

// Low-profile sockets are on the authored horizontal support surfaces.
// Each entry has a separate position, so a placed drink never duplicates stock.
#[derive(Clone,Copy)]
struct BarSocket {
    at:Vec3,
    surface:Object,
    from:Vec3,
    guest:bool,
    labels:(&'static str,&'static str),
}
const NICHE_FIRST:usize=9;
const SOCKETS:[BarSocket;11]=[
    BarSocket{at:vec3(-3.280,0.928,6.340),surface:Object::Kitchen,from:vec3(-2.55,1.58,6.34),guest:false,labels:("Столешница","Counter")},
    BarSocket{at:vec3(-3.370,0.928,8.160),surface:Object::Kitchen,from:vec3(-2.55,1.58,8.16),guest:false,labels:("Рядом со стаканом","By the glass")},
    BarSocket{at:super::furniture::dining_at(-1.250,0.7785,6.035),surface:Object::DiningTable,from:super::furniture::dining_at(-0.52,1.58,6.035),guest:false,labels:("Обеденный стол","Dining table")},
    BarSocket{at:super::furniture::dining_at(-1.230,0.7785,6.810),surface:Object::DiningTable,from:super::furniture::dining_at(-0.52,1.58,6.81),guest:false,labels:("Обеденный стол","Dining table")},
    BarSocket{at:super::furniture::dining_at(-1.590,0.780,6.942),surface:Object::DiningTable,from:super::furniture::dining_at(-0.52,1.58,6.92),guest:true,labels:("Место для гостя","Guest place")},
    BarSocket{at:vec3(3.570,0.589,8.220),surface:Object::MediaUnit,from:vec3(2.70,1.58,8.22),guest:false,labels:("Тумба под ТВ","TV sideboard")},
    BarSocket{at:vec3(-2.530,1.3185,2.590),surface:Object::BedCabinet,from:vec3(-1.80,1.58,2.59),guest:false,labels:("Тумба у кровати","Bedside cabinet")},
    BarSocket{at:vec3(-0.986,0.780,-2.100),surface:Object::Desk,from:vec3(-1.03,1.58,-1.41),guest:false,labels:("Рабочий стол","Desk")},
    BarSocket{at:vec3(2.533,0.476,-1.274),surface:Object::CoffeeTable,from:vec3(1.57,1.58,-1.274),guest:false,labels:("Журнальный столик","Low table")},
    // Verified Kitchen99 mesh. Avoid the bowls, rear jar and textile basket.
    BarSocket{at:vec3(-3.378,0.484,4.407),surface:Object::Kitchen,from:vec3(-2.56,1.58,4.407),guest:false,
        labels:("Полка ниши, справа","Niche shelf, right")},
    BarSocket{at:vec3(-3.378,0.484,4.607),surface:Object::Kitchen,from:vec3(-2.56,1.58,4.607),guest:false,
        labels:("Полка ниши, слева","Niche shelf, left")},
];

fn niche_transfer(endpoint:Vec3,hand:Vec3,progress:f32)->Vec3{
    // Through the opening, keep the package down and upright until its
    // outside edge clears the cabinet. Lift only in the aisle.
    let throat=vec3(-3.130,endpoint.y+0.018,endpoint.z);
    if progress<=0.53{endpoint.lerp(throat,smooth(progress/0.53))}
    else{
        let t=smooth((progress-0.53)/0.47);
        throat.lerp(hand,t)+Vec3::Y*(0.045*(std::f32::consts::PI*t).sin())
    }
}
pub(super) fn named_bases()->impl Iterator<Item=Vec3>{SOCKETS.into_iter().map(|p|p.at)}
pub(super) fn spot_name(i:usize)->(&'static str,&'static str) {
    if i==GLASS_HOME108{return ("Подставка для стакана","Glass coaster");}
    if i==RACK_HOME108{return ("Полка холодильника","Fridge rack");}
    SOCKETS.get(i).map_or(("Свободное место","Free spot"),|s|s.labels)
}
pub(super) fn spot_label(i:usize,a:Action)->Option<&'static str> {
    if i==GLASS_HOME108 && a==Action::SetCup {
        return Some(if russian(){"Поставить стакан"}else{"Set glass down"});
    }
    if i==RACK_HOME108 && a==Action::SetCup {
        return Some(if russian(){"Вернуть на полку"}else{"Return to rack"});
    }
    let (ru,en)=match a {
        Action::SetCup=>("Поставить","Set down"),
        Action::On=>("Поставить и предложить","Set down and offer"),
        _=>return None,
    };
    Some(if russian(){ru}else{en})
}


#[derive(Clone,Copy)]
struct Item { open:bool,sips:u8,spot:Option<usize>,free:Option<Vec3>,crushed:bool,discarded:bool }
impl Item {
    fn fresh(i:usize)->Self{
        Self{open:i==MIXED,sips:if i==MIXED{0}else{SERVES[i]},spot:None,free:None,crushed:false,discarded:false}
    }
    fn foot(self,i:usize)->Foot{
        Foot{radius:WIDTH[i]*0.5*if self.crushed{CRUSH_WIDTH}else{1.},
            height:HEIGHT[i]*if self.crushed{CRUSH_HEIGHT}else{1.}}
    }
}
#[cfg_attr(feature="room-dev",derive(Clone))]
pub(super) struct Drinks {
    items:[Item;TOTAL],
    garnish:u8,
    mix_ice:bool,
    blend:u16,
    flavor_spent:u8,
    pub(super) flavor_hand:Option<usize>,
    pour_units:u8,
    mix_ink:Vec3,
    mix_fizz:f32,
    chill:[f32;COUNT],
    pub held:Option<usize>,
    opening:bool,
    destination:Option<usize>,
    free_destination:Option<super::free_placement::Landing>,
    landing_blocked109:bool,
    offering:bool,
}
impl Default for Drinks {
    fn default()->Self {
        Self {items:std::array::from_fn(Item::fresh),garnish:0,blend:0,mix_ice:false,flavor_spent:0,flavor_hand:None,pour_units:0,mix_ink:Vec3::ONE,mix_fizz:0.,chill:[1.;COUNT],held:None,opening:false,destination:None,free_destination:None,landing_blocked109:false,offering:false}
    }
}
impl Drinks {
    fn fillable(&self,i:usize)->u8{
        self.items[i].sips.min(SERVES[MIXED].saturating_sub(self.items[MIXED].sips))
    }
    pub(super) fn restock_ice_hidden(&mut self,door:f32){
        if door<0.001{self.flavor_spent&=!1;}
    }
    pub(super) fn step_cold(&mut self,dt:f32){
        let dt=dt.clamp(0.,0.25);
        for (i,temp) in self.chill.iter_mut().enumerate(){
            if self.held==Some(i) || self.items[i].spot.is_some() || self.items[i].free.is_some(){*temp=(*temp-dt/96.).max(0.);}
            else {*temp=(*temp+dt/25.).min(1.);}
        }
        self.mix_fizz=if self.items[MIXED].sips>0{(self.mix_fizz-dt*0.016).max(0.)}else{0.};
    }

    pub(super) fn chill_pose(&self)->[[f32;4];4]{
        let mut state=[[0.;4];4];
        for (i,&v) in self.chill.iter().enumerate(){state[i/4][i%4]=v;}
        state[3][2]=if self.mix_ice{0.85}else{0.};
        state
    }

    pub(super) fn foot(&self,i:usize)->Foot{self.items[i].foot(i)}
    pub(super) fn volumes(&self,door:f32)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_ {
        (0..TOTAL).filter(move |&i| !self.items[i].discarded
            && (i==MIXED || door>0.66 || self.items[i].spot.is_some() || self.items[i].free.is_some()) && self.held!=Some(i))
            .map(move |i|{
                let Foot{radius,height}=self.foot(i);
                (Object::Beverage(i),self.origin_at(i,door)+Vec3::Y*(height*0.52),vec3(radius*1.04,height*0.53,radius*1.04))
            })
    }
    pub(super) fn guest_servable109(&self,i:usize)->bool{
        self.items.get(i).is_some_and(|p|!p.discarded && p.open && p.sips>0)
    }
    pub(super) fn guest_placed109(&self,i:usize)->Option<Vec3>{
        if self.held==Some(i) || !self.guest_servable109(i){return None;}
        let item=self.items[i];
        let at=item.free.or_else(||item.spot.and_then(|j|SOCKETS.get(j)).map(|s|s.at))?;
        Some(at+Vec3::Y*(HEIGHT[i]*0.55))
    }
    #[cfg(feature="room-dev")]
    pub(super) fn qa_hold_guest109(&mut self,open:bool){
        self.held=Some(0);
        self.items[0]=Item::fresh(0);
        self.items[0].open=open;
    }
    pub(super) fn guest_drink(&self,chair:usize)->Option<(usize,Vec3)>{
        let locations=if chair==0{[2,2]}else{[4,3]};
        for slot in locations{
            if let Some((i,_))=self.items.iter().enumerate().find(|(i,d)|d.spot==Some(slot)
                && self.held!=Some(*i) && d.open && d.sips>0){
                return Some((i,SOCKETS[slot].at+Vec3::Y*(HEIGHT[i]*0.55)));
            }
        }
        None
    }
    #[cfg(feature="room-dev")]
    pub(super) fn qa_guest_drink(&mut self,chair:usize){
        self.items[0].open=true;
        self.items[0].spot=Some(if chair==0{2}else{4});
    }
    fn origin(&self,i:usize)->Vec3 {self.origin_at(i,1.)}
    fn origin_at(&self,i:usize,door:f32)->Vec3 {
        self.items[i].free.or_else(||self.items[i].spot.map(|s|SOCKETS[s].at)).unwrap_or_else(||home_at(i,door))
    }
    pub(super) fn restock_hidden(&mut self,door:f32) {
        if door>0.001{return;}
        for i in 0..COUNT {
            if self.held!=Some(i) && self.items[i].spot.is_none() && self.items[i].free.is_none() && self.items[i].sips==0 {self.items[i]=Item::fresh(i);}
        }
    }
    pub(super) fn stash(&mut self) {
        // Leaving while holding an item returns it to the shelf/bar, not
        // to its previous placement or to a held state in the profile.
        if let Some(i)=self.held.take(){self.items[i].spot=None;self.items[i].free=None;}
        self.flavor_hand=None;self.pour_units=0;self.opening=false;self.destination=None;self.free_destination=None;self.landing_blocked109=false;self.offering=false;}

    pub(super) fn needs_ice112(&self)->bool{!self.mix_ice}
    pub(super) fn gin_recipe(&self)->(usize,bool,bool) {
        let bits=if self.items[MIXED].sips==0{0}else{self.blend};
        let wrong=bits & !0x30!=0 || bits!=0x30 && self.items[MIXED].sips==SERVES[MIXED];
        let missing=(bits&32==0 && self.items[5].sips==0)||(bits&16==0 && self.items[4].sips==0);
        (if wrong{0}else if bits==0x30{if self.garnish==1 && self.mix_ice{3}else{2}}else if bits>0{1}else{0},wrong,missing)
    }
    pub(super) fn has_gin(&self)->bool{self.items[MIXED].sips>0 && self.blend&32!=0}
    // State for the read-only cookbook ingredient checklist.
    pub(super) fn cookbook_drink_stock(&self)->[u8;7]{
        let mix=self.items[MIXED].sips;
        [self.items[5].sips,self.items[4].sips,mix,
            (mix>0 && self.blend&32!=0) as u8,
            (mix>0 && self.blend&16!=0) as u8,
            (self.mix_ice || self.flavor_spent&1==0) as u8,
            (self.garnish==1 || self.flavor_spent&2==0) as u8]
    }
    pub(super) fn cookbook_mix_stock115(&self)->u16{
        self.items[..COUNT].iter().map(|item|u16::from(item.sips)*DOSE_ML).sum()
    }
    pub(super) fn cookbook_mix_status(&self)->(bool,u8,bool){
        (self.held.is_some_and(|i|i<COUNT && self.items[i].sips>0),self.items[MIXED].sips,self.garnish>0 || self.mix_ice)
    }
    pub(super) fn shelf_snapshot(&self)->[Option<u8>;COUNT] {
        // An unfinished drink returns to its original slot. Empty packages
        // restock on the next session; reopening the game never creates a chore.
        std::array::from_fn(|i| (self.items[i].open && self.items[i].sips>0).then_some(self.items[i].sips))
    }
    pub(super) fn restore_shelf(&mut self,slots:[Option<u8>;COUNT]) {
        self.stash();
        self.garnish=0;self.blend=0;self.mix_ice=false;self.flavor_spent=0;
        self.mix_ink=Vec3::ONE;
        self.mix_fizz=0.;self.chill=[1.;COUNT];
        self.items=std::array::from_fn(|i| match slots.get(i).copied().flatten() {
            Some(sips) if sips>0=>Item{open:true,sips:sips.min(SERVES[i]),..Item::fresh(i)},
            _=>Item::fresh(i),
        });
    }
    pub(super) fn held_view119(&self,i:usize)->(String,bool) {
        let d=self.items[i];
        let title=self.held_title108(i);
        let title=if i==MIXED && d.sips>0 {
            format!("{title} / 180 {}",if russian(){"мл"}else{"mL"})
                .replace(" мл /"," /").replace(" mL /"," /")
        }else if i<COUNT && !d.open && d.sips>0{
            format!("{title} · {}",if russian(){"закрыто"}else{"sealed"})
        }else if i<COUNT && d.open && d.sips>0{
            format!("{title} · {}/{}",d.sips,SERVES[i])
        }else{title};
        (title,d.open)
    }

    fn held_title108(&self,i:usize)->String {
        let (ru,en)=name(i);
        let title=if russian(){ru}else{en};
        if i>=TOTAL{return title.into();}
        let d=self.items[i];
        if i==MIXED {
            if d.sips==0 {return if russian(){"Пустой стакан"}else{"Empty glass"}.into();}
            let liq=if self.blend==0x30 {if russian(){"Джин-тоник"}else{"Gin & tonic"}}else{title};
            let unit=if russian(){"мл"}else{"mL"};
            return format!("{liq} · {} {unit}",DOSE_ML*u16::from(d.sips));
        }
        let state=if d.crushed{
            Some(if russian(){"смятая"}else{"crushed"})
        }else if d.sips==0{
            Some(if russian(){"пусто"}else{"empty"})
        }else{None};
        match state {Some(state)=>format!("{title} · {state}"),None=>title.into()}
    }
    // For isolated staging until the shared compact wheel/HUD patch is applied.
    #[allow(dead_code)]
    pub(super) fn hud(&self,i:usize,can_return:bool)->String {
        let (ru,en)=name(i);let n=self.items[i].sips;
        if i==MIXED && n>0 {
            let (ru,en)=if self.blend==0x30{("Джин-тоник","Gin & tonic")}else{(ru,en)};
            let volume=DOSE_ML*u16::from(n);
            return if russian(){format!("{ru} · {volume} / 180 мл    ЛКМ: отпить    E: действия")}
                else{format!("{en} · {volume} / 180 mL    LMB: sip    E: actions")};
        }
        if i==MIXED && n==0 {
            return if russian(){"Барный стакан · пусто    Поставь или верни к мини-бару"}
                else{"Mixer glass · empty    Set down or return to the mini-bar"}.into();
        }

        if i<COUNT {
            let state=if n==0 {
                if self.items[i].crushed {
                    if russian(){"смятая банка    E: действия"}else{"crushed can    E: actions"}
                }else if crush_bit(i).is_some(){
                    if russian(){"пустая банка    E: действия"}else{"empty can    E: actions"}
                }else if russian(){"пустая бутылка    E: действия"}
                else{"empty bottle    E: actions"}
            }else if russian(){if self.items[i].open{"ЛКМ: отпить    E: действия"}else{"ЛКМ: открыть и отпить    E: действия"}}
            else if self.items[i].open{"LMB: sip    E: actions"}else{"LMB: open and sip    E: actions"};
            return if russian(){format!("{ru} · {state}")}else{format!("{en} · {state}")};
        }

        if russian() {
            if n==0 {format!("{ru} · пусто{}",if can_return{"    E: на полку"}else{"    Поставь или верни на полку"})}
            else {format!("{ru} · {n}/{}    ЛКМ: {}{}",SERVES[i],if self.items[i].open{"отпить"}else{"открыть и отпить"},
                if can_return{"    E: действия"}else{""})}
        }else{
            if n==0 {format!("{en} · empty{}",if can_return{"    E: return"}else{"    Set down or return to the fridge"})}
            else {format!("{en} · {n}/{}    LMB: {}{}",SERVES[i],if self.items[i].open{"sip"}else{"open and sip"},
                if can_return{"    E: actions"}else{""})}
        }
    }

}

impl Room {
    pub(super) fn placed_drink_settings(&self)->[Option<crate::profile::RoomPlacedDrink>;COUNT]{
        use crate::profile::{RoomDrinkSite,RoomPlacedDrink};
        let d=&self.kitchen.beverages;
        std::array::from_fn(|i|{
            if d.held==Some(i) || self.motion.as_ref().is_some_and(|m|m.object==Object::Beverage(i)) {return None;}
            let item=d.items[i];
            if item.discarded{return None;}
            let site=if let Some(slot)=item.spot{
                if slot>=SOCKETS.len(){return None;}
                RoomDrinkSite::Socket{slot:slot as u8}
            }else if let Some(p)=item.free{
                if !p.is_finite(){return None;}
                let (surface,x_mm,z_mm)=super::free_placement::saved_coords(p);
                RoomDrinkSite::Free{surface,x_mm,z_mm}
            }else{return None;};
            Some(RoomPlacedDrink{open:item.open,sips:item.sips,site,crushed:item.crushed})
        })
    }

    pub(super) fn restore_placed_drinks(&mut self,items:[Option<crate::profile::RoomPlacedDrink>;COUNT]){
        use crate::profile::RoomDrinkSite;
        use super::free_placement;
        for (i,item) in items.into_iter().enumerate(){
            let Some(item)=item else{continue;};
            if item.sips>SERVES[i] || !item.open && item.sips!=SERVES[i]
                || item.crushed && (crush_bit(i).is_none() || !item.open || item.sips!=0){continue;}
            let restored=Item{open:item.open,sips:item.sips,crushed:item.crushed,..Item::fresh(i)};
            let foot=restored.foot(i);
            let (spot,free)=match item.site{
                RoomDrinkSite::Socket{slot}=>{
                    let slot=usize::from(slot);
                    let Some(s)=SOCKETS.get(slot) else{continue;};
                    if !self.bar_spot_open(slot,i) || self.volumes().any(|(o,at,h)|o!=s.surface &&
                        free_placement::overlap(s.at,foot,at,h)){continue;}
                    (Some(slot),None)
                }
                RoomDrinkSite::Free{surface,x_mm,z_mm}=>{
                    let Some(p)=free_placement::saved_landing(surface,x_mm,z_mm) else{continue;};
                    if !self.free_clear(p,foot){continue;}
                    (None,Some(p.at))
                }
            };
            // Overwrite the original item's location without adding a second object.
            let d=&mut self.kitchen.beverages;
            d.items[i]=Item{spot,free,..restored};
            d.chill[i]=0.;
        }
    }

    pub(super) fn beverage_returnable(&self,i:usize)->bool {
        if i==MIXED{return self.bar_reachable();}
        i<COUNT && self.kitchen.doors[1]>0.73 && self.eye.x> -3.16
            && self.eye.distance(home_at(i,self.kitchen.doors[1])+Vec3::Y*(HEIGHT[i]*0.52))<self.settings.reach_m-0.06
    }

    pub(super) fn beverage_hint108(&self,i:usize)->(String,Option<&'static str>){
        let d=&self.kitchen.beverages;
        let title=d.held_title108(i);
        if i>=TOTAL || d.held!=Some(i) || self.motion.is_some() || self.interactions.reserved()
            || d.items[i].sips==0 || self.flight.is_some() || self.carry.is_some() {
            return (title,None);
        }
        let sip=match (d.items[i].open,russian()){
            (true,true)=>"ЛКМ · Отпить",(true,false)=>"LMB · Sip",
            (false,true)=>"ЛКМ · Открыть и отпить",(false,false)=>"LMB · Open & sip",
        };
        (title,Some(sip))
    }

    // Uses the returned hit and depth from the existing center ray; never recasts
    // inside the per-frame HUD. A tight socket target leaves the handle usable.
    pub(super) fn beverage_home_target108(&self,aimed:Option<Object>,nearest:f32)->bool{
        let Some(i)=self.kitchen.beverages.held else{return false;};
        if i>=COUNT || !self.beverage_returnable(i) || self.motion.is_some() || self.seat.is_some()
            || self.airtime>0. || self.flight.is_some() || !self.pointer.looking()
            || self.apartment.reserved(Object::Fridge(1)) || self.interactions.reserved()
            || matches!(aimed,Some(Object::Beverage(_)|Object::Door(_)|Object::Fridge(0))) {
            return false;
        }
        let flow=self.kitchen.doors[1];
        let at=home_at(i,flow)+Vec3::Y*(HEIGHT[i]*0.43);
        let ray=self.rotation()*Vec3::NEG_Z;
        let delta=at-self.eye;
        let t=delta.dot(ray);
        let inward=-super::fridge_note::normal(flow);
        // Refuse placement through the outside of the door. Its own broad
        // proxy may protrude slightly into the real art, but another object
        // retains its nearest-hit priority.
        let proxy_margin=if aimed==Some(Object::Fridge(1)){0.075}else{0.023};
        // Larger than the tiny former 5 cm spot but still tighter than
        // adjacent rack centers; preserve the handle/other-object priority.
        let envelope=(0.055+t*0.023).clamp(0.057,0.085);
        (0.14..self.settings.reach_m-0.045).contains(&t)
            && (delta-ray*t).length_squared()<envelope*envelope
            && delta.dot(inward)< -0.08 && nearest+proxy_margin>=t
    }

    fn glass_home_clear108(&self)->bool{
        let foot=self.kitchen.beverages.foot(MIXED);
        !self.volumes().any(|(o,p,h)| o!=Object::Kitchen && o!=Object::Beverage(MIXED)
            && super::free_placement::overlap(GLASS_HOME,foot,p,h))
    }

    pub(super) fn glass_home_target108(&self,hit:Option<Object>,nearest:f32)->bool{
        if self.kitchen.beverages.held!=Some(MIXED) || !self.bar_reachable()
            || self.motion.is_some() || self.interactions.reserved() || !self.pointer.looking()
            || self.apartment.reserved(Object::Kitchen)
            || !matches!(hit,None|Some(Object::Kitchen)){return false;}
        let ray=self.rotation()*Vec3::NEG_Z;
        let delta=GLASS_HOME+Vec3::Y*0.040-self.eye;
        let depth=delta.dot(ray);
        (0.15..self.settings.reach_m-0.045).contains(&depth)
            && (delta-ray*depth).length_squared()<0.065*0.065
            && nearest+0.072>=depth && self.glass_home_clear108()
    }

    // A physically held item remains available through Alt+E inspection and
    // LMB drinking. Looking at thin air is never an ordinary world E target.
    pub(super) fn held_drink_fallback108(&self,obj:Object)->bool{
        self.kitchen.beverages.held.is_some_and(|i|obj==Object::Beverage(i))
    }

    pub(super) fn drink_prompt_anchor108(&self,obj:Object)->Option<Vec3>{
        let d=&self.kitchen.beverages;
        match obj {
            Object::Beverage(i) if i<TOTAL && d.held!=Some(i) && !d.items[i].discarded=>{
                let at=d.origin_at(i,self.kitchen.doors[1]);
                Some(at+Vec3::Y*(d.foot(i).height*0.72))
            }
            Object::BeverageSpot(i) if i==RACK_HOME108=>{
                let i=d.held.filter(|&i|i<COUNT)?;
                Some(home_at(i,self.kitchen.doors[1])+Vec3::Y*(HEIGHT[i]*0.43))
            }
            Object::BeverageSpot(i) if i==GLASS_HOME108=>Some(GLASS_HOME+Vec3::Y*0.04),
            Object::BeverageSpot(i)=>SOCKETS.get(i).map(|s|s.at+Vec3::Y*0.045),
            Object::BarFlavor(i) if i<FLAVOR_COUNT=>Some(self.flavor_origin(i)+Vec3::Y*0.025),
            Object::Fridge(i) if i<2=>Some(self.kitchen.grip(i)),
            Object::FridgeFood=>Some(super::kitchen::PRODUCE),
            Object::Mug if !self.drink.held=>Some(self.surface_cup239(self.drink.place)+Vec3::Y*0.035),
            Object::StockFood(_)|Object::StockLanding|Object::FreezerTray(_)=>self.stock_prompt_anchor108(obj),
            _=>None,
        }
    }

    // Optional tiny objective, only while actively working at the actual bar.
    // The context labels are independent and always name the current action.
    pub(super) fn bar_objective108(&self)->Option<&'static str>{
        if !self.bar_reachable() || self.motion.is_some() || self.interactions.reserved()
            || self.kitchen.session.is_some(){return None;}
        let d=&self.kitchen.beverages;
        if d.flavor_hand.is_some() && self.can_add_flavor(){
            Some(if russian(){"Добавь в стакан"}else{"Add to the glass"})
        } else if d.held.is_some_and(|i|matches!(i,4|5) && self.can_mix_from(i)){
            Some(if russian(){"Налей в стакан"}else{"Pour into the glass"})
        } else {None}
    }

    pub(super) fn kitchen_direct_action108(&self,obj:Object,actions:&[Action])->Option<Action>{
        use Action::*;
        use Object::{Beverage,BeverageSpot,BarFlavor,Fridge,FridgeFood,FreezerTray,StockFood,StockLanding};
        if self.motion.is_some() || self.interactions.reserved(){return None;}
        let first=match obj {
            Fridge(_)|FreezerTray(_)=>if actions.contains(&Close){Close}else{Open},
            FridgeFood|StockFood(_)|StockLanding=>Inspect,
            BeverageSpot(_)=>SetCup,
            Beverage(i) if i==MIXED && self.kitchen.beverages.flavor_hand.is_some()=>Inspect,
            Beverage(i) if i==MIXED && self.kitchen.beverages.held.is_some_and(|h|h!=MIXED)=>On,
            Beverage(i) if self.kitchen.beverages.held==Some(i)=>return None,
            Beverage(_)=>TakeCup,
            BarFlavor(_) if actions.len()==1=>actions[0],
            Object::Mug=>return self.mug_direct_action108(actions),
            _=>return None,
        };
        actions.contains(&first).then_some(first)
    }

    fn accessible_surface(&self,i:usize)->bool {
        let Some(s)=SOCKETS.get(i) else {return false;};
        self.flight.is_none() && self.airtime==0. && self.eye.distance(s.at)<self.settings.reach_m-0.05
            && super::home::zone(self.eye)==super::home::zone(s.at)
    }

    pub(super) fn beverage_base109(&self,i:usize)->Option<Vec3>{
        if i==RACK_HOME108{
            let id=self.kitchen.beverages.held.filter(|&id|id<COUNT)?;
            return Some(home_at(id,self.kitchen.doors[1]));
        }
        if i==GLASS_HOME108{return Some(GLASS_HOME);}
        SOCKETS.get(i).map(|s|s.at)
    }

    // This is destination availability, not a permission to interact at
    // distance. E continues through beverage_spot_choices / target().
    pub(super) fn beverage_destination120(&self,i:usize)->Option<(Vec3,Object,bool)>{
        let drink=self.kitchen.beverages.held?;
        if self.interactions.reserved() || self.flight.is_some() || self.airtime>0. || self.motion.is_some(){return None;}
        if i==RACK_HOME108{
            let flow=self.kitchen.doors[1];
            if drink>=COUNT || flow<=0.73 || self.seat.is_some() || self.apartment.reserved(Object::Fridge(1)){return None;}
            let at=home_at(drink,flow);
            // Do not advertise the pocket through the reverse of the door.
            if (at-self.eye).dot(-super::fridge_note::normal(flow))>= -0.08{return None;}
            return Some((at,Object::Fridge(1),self.beverage_returnable(drink)));
        }
        if i==GLASS_HOME108{
            if drink!=MIXED || self.seat.is_some() || self.apartment.reserved(Object::Kitchen) ||
                !self.glass_home_clear108(){return None;}
            return Some((GLASS_HOME,Object::Kitchen,self.bar_reachable()));
        }
        let s=SOCKETS.get(i)?;
        if self.apartment.reserved(s.surface) || !self.bar_spot_open(i,drink){return None;}
        Some((s.at,s.surface,self.accessible_surface(i)))
    }

    fn bar_spot_open(&self,i:usize,drink:usize)->bool {
        let Some(s)=SOCKETS.get(i) else {return false;};
        if i>=NICHE_FIRST && (drink>=COUNT || WIDTH[drink]>0.066 || HEIGHT[drink]>0.195){return false;}
        let d=&self.kitchen.beverages;
        if self.kitchen.galley.loose_volumes().any(|(_,p,h)|super::free_placement::overlap(s.at,d.foot(drink),p,h)){
            return false;
        }
        if d.items.iter().enumerate().any(|(j,item)|j!=drink && d.held!=Some(j) && item.spot==Some(i)){return false;}
        // Reserve the actual footprint of any phone, remote or mug already
        // on a surface. These sockets also remain away from kitchen/meal rigs.
        let Foot{radius,height:h}=d.foot(drink);let r=radius+0.016;
        let at=s.at+Vec3::Y*(h*0.5);
        let overlaps=|p:Vec3,half:Vec3| {
            let v=(p-at).abs()-half-vec3(r,h*0.5,r);
            v.max_element()<0.
        };
        let (p,half)=self.phone.hit_box();
        if !self.phone.held && overlaps(p,half){return false;}
        if !self.remote.held && overlaps(self.remote.home(),vec3(0.089,0.027,0.089)){return false;}
        if !self.drink.held && overlaps(self.surface_cup239(self.drink.place),vec3(0.105,0.078,0.090)){return false;}
        true
    }

    fn can_offer_drink(&self,i:usize)->bool {
        let Some(s)=SOCKETS.get(i) else {return false;};
        s.guest && self.has_resident && self.drink.service.is_none() && !self.interactions.reserved()
            && !self.resident.walking() && !self.resident.resting && self.resident.rest.is_none()
            && !self.apartment.holds_position() && vec3(self.resident.position.x-s.at.x,0.,self.resident.position.z-s.at.z).length()<2.35
            && super::home::zone(self.resident.position)==super::home::zone(s.at)
    }

    pub(super) fn beverage_spot_choices(&self,i:usize)->Vec<Action> {
        let Some(drink)=self.kitchen.beverages.held else{return Vec::new();};
        if i==GLASS_HOME108 {
            return if drink==MIXED && self.bar_reachable() && self.motion.is_none()
                && !self.apartment.reserved(Object::Kitchen) && self.glass_home_clear108(){
                vec![Action::SetCup]
            }else{Vec::new()};
        }
        if i==RACK_HOME108 {
            return if drink<COUNT && self.beverage_returnable(drink) && !self.interactions.reserved()
                && !self.apartment.reserved(Object::Fridge(1)) && self.seat.is_none() && self.motion.is_none(){
                vec![Action::SetCup]
            }else{Vec::new()};
        }
        if self.interactions.reserved() || !self.accessible_surface(i) || !self.bar_spot_open(i,drink){return Vec::new();}
        let mut choices=vec![Action::SetCup];
        if self.kitchen.beverages.items[drink].sips>0 && self.can_offer_drink(i) {choices.push(Action::On);}
        choices
    }

    pub(super) fn aimed_bar_spot(&self,hit:Option<Object>,distance:f32)->Option<usize> {
        let drink=self.kitchen.beverages.held?;
        let ray=self.rotation()*Vec3::NEG_Z;
        SOCKETS.iter().enumerate().filter_map(|(i,s)| {
            if !self.accessible_surface(i) || !self.bar_spot_open(i,drink){return None;}
            let delta=s.at+Vec3::Y*0.045-self.eye;
            let depth=delta.dot(ray);
            let miss=(delta-ray*depth).length();
            let same=hit==Some(s.surface) || (s.surface==Object::DiningTable && hit==Some(Object::Station(super::galley::TABLE)));
            if depth<0.14 || depth>self.settings.reach_m || (distance+0.035<depth && !same) {return None;}
            if miss>if same{0.156}else{0.073} {return None;}
            Some((i,miss))
        }).min_by(|(_,a),(_,b)|a.total_cmp(b)).map(|(i,_)|i)
    }

    pub(super) fn bar_marker(&self)->Option<Vec3> {
        if self.motion.is_some() || self.wheel.is_some() || !self.pointer.looking() || self.panel_open(){return None;}
        let (hit,d)=self.aim(true);
        self.aimed_bar_spot(hit,d).map(|i|SOCKETS[i].at)
    }

    pub(super) fn start_beverage_spot(&mut self,i:usize,a:Action,gesture:settings::Gesture) {
        if self.motion.is_some() || !self.beverage_spot_choices(i).contains(&a)
            || self.target()!=Some(Object::BeverageSpot(i)){return;}
        let Some(drink)=self.kitchen.beverages.held else{return;};
        let socket=(i!=RACK_HOME108 && i!=GLASS_HOME108).then_some(i);
        self.animate_beverage(drink,Action::SetCup,gesture,socket,a==Action::On);
    }


    pub(super) fn beverage_choices(&self,i:usize)->Vec<Action> {
        use Action::*;
        if i>=TOTAL || self.flight.is_some() || self.interactions.reserved() || self.carry.is_some(){return Vec::new();}
        let d=&self.kitchen.beverages;
        if d.items[i].discarded{return vec![];}
        if i==MIXED && d.held!=Some(i) {
            if d.flavor_hand.is_some(){return if self.can_add_flavor(){vec![Inspect]}else{vec![]};}
            if let Some(src)=d.held {
                return if !self.can_mix_from(src){vec![]}else if d.fillable(src)>1{vec![On,Move]}else{vec![On]};
            }
            let site=d.items[i].spot;
            if let Some(p)=d.items[i].free {
                return if !self.busy_hand() && self.seat.is_none() && self.airtime==0. &&
                    self.eye.distance(p)<=self.settings.reach_m{vec![TakeCup]}else{vec![]};
            }
            if !self.busy_hand() && site.map_or_else(||self.bar_reachable(),|s|self.accessible_surface(s)) {
                let mut choices=vec![TakeCup];
                if (d.garnish>0 || d.mix_ice) && d.items[i].sips==0 && site.is_none(){choices.push(Off);}
                return choices;
            }
            return Vec::new();
        }
        if d.held==Some(i) {
            let mut a=Vec::new();
            if d.items[i].sips>0 {
                a.push(Drink);
                if !d.items[i].open {a.push(Open);}
            }
            if i<COUNT {
                a.push(Inspect);
                if d.items[i].open && d.items[i].sips==0{
                    if crush_bit(i).is_some() && !d.items[i].crushed{a.push(Push);}
                    a.push(Off);
                }
            }
            if self.beverage_returnable(i){a.push(SetCup);}
            return a;
        }
        if let Some(p)=d.items[i].free{
            return if d.held.is_none() && self.seat.is_none() && !self.busy_hand() && self.airtime==0.
                && self.eye.distance(p)<=self.settings.reach_m{vec![TakeCup]}else{vec![]};
        }
        if d.held.is_none() && self.seat.is_none() && !self.busy_hand()
            && self.airtime==0. && d.items[i].spot.map_or_else(
                ||self.beverage_returnable(i) && (d.items[i].sips>0 || i<COUNT && d.items[i].open),
                |site|self.accessible_surface(site)) {
            vec![TakeCup]
        } else {vec![]}
    }
    pub(super) fn beverage_label(&self,i:usize,a:Action)->Option<&'static str> {
        if i>=TOTAL{return None;}
        use Action::*;
        let (ru,en)=match a {
            TakeCup=>("Взять","Take"),
            SetCup if i==MIXED=>("Вернуть к мини-бару","Return to mini-bar"),
            On if i==MIXED=>("Добавить 60 мл","Pour 60 mL"),
            Move if i==MIXED=>("Долить ещё","Add more"),
            Inspect if i==MIXED=>match self.kitchen.beverages.flavor_hand {
                Some(0)=>("Добавить лёд","Add ice"),Some(1)=>("Добавить лайм","Add lime"),
                _=>("Добавить лимон","Add lemon"),
            },
            Off if i==MIXED=>("Очистить пустой стакан","Clear empty glass"),
            Inspect if crush_bit(i).is_some()=>("Осмотреть банку","Inspect can"),
            Inspect if i<COUNT=>("Осмотреть бутылку","Inspect bottle"),
            Push if crush_bit(i).is_some()=>("Смять пустую банку","Crush empty can"),
            Off if crush_bit(i).is_some()=>("Утилизировать банку","Recycle can"),
            Off if i<COUNT=>("Утилизировать бутылку","Recycle bottle"),
            SetCup=>("Вернуть на полку","Return to shelf"),
            Open=>("Открыть","Open"),
            Drink if !self.kitchen.beverages.items[i].open=>("Открыть и отпить","Open and sip"),
            Drink=>("Отпить","Sip"),
            _=>return None,
        };
        Some(if russian(){ru}else{en})
    }
    pub(super) fn start_beverage(&mut self,i:usize,a:Action,gesture:settings::Gesture){
        if self.motion.is_some() || !self.beverage_choices(i).contains(&a){return;}
        if i==MIXED && matches!(a,Action::On|Action::Move) {
            let Some(src)=self.kitchen.beverages.held.filter(|&s|self.can_mix_from(s))else{return;};
            if self.target()!=Some(Object::Beverage(MIXED)){return;}
            self.animate_beverage(src,a,gesture,None,false);
            return;
        }
        if i==MIXED && a==Action::Inspect && self.aim(true).0!=Some(Object::Beverage(MIXED)){return;}
        if a==Action::TakeCup && self.aim(true).0!=Some(Object::Beverage(i)){return;}
        self.animate_beverage(i,a,gesture,None,false);
    }
    pub(super) fn start_free_drink(&mut self,i:usize,p:super::free_placement::Landing,gesture:settings::Gesture){
        if self.motion.is_some() || self.kitchen.beverages.held!=Some(i)
            || !self.free_clear(p,self.kitchen.beverages.foot(i)){return;}
        self.animate_beverage(i,Action::SetCup,gesture,None,false);
        self.kitchen.beverages.free_destination=Some(p);
    }
    fn animate_beverage(&mut self,i:usize,a:Action,gesture:settings::Gesture,destination:Option<usize>,offering:bool){
        self.kitchen.beverages.destination=destination;
        self.kitchen.beverages.free_destination=None;
        self.kitchen.beverages.landing_blocked109=false;
        self.kitchen.beverages.offering=offering;
        self.kitchen.beverages.opening=matches!(a,Action::Open|Action::Drink|Action::On|Action::Move) && !self.kitchen.beverages.items[i].open;
        let units=if a==Action::Move && i<COUNT{self.kitchen.beverages.fillable(i)}
            else if a==Action::On && i<COUNT{1}else{0};
        self.kitchen.beverages.pour_units=units;
        let duration=match a { Action::TakeCup|Action::SetCup=>0.82,Action::Open=>0.64,
            Action::On|Action::Move=>1.82+0.44*f32::from(units.saturating_sub(1)),
            Action::Inspect if i<COUNT=>3.25,
            Action::Push if crush_bit(i).is_some()=>0.94,
            Action::Off if i<COUNT=>0.78,
            Action::Inspect=>1.12,Action::Off=>0.60,
            Action::Drink if self.kitchen.beverages.opening=>1.68,Action::Drink=>1.18,_=>return };
        self.motion=Some(Motion{action:a,object:Object::Beverage(i),hand:HandSide::Left,time:0.,duration,
            speed:1.,sounds:None,gesture,start:self.eye,angles:[self.yaw,self.pitch]});
    }
    pub(super) fn beverage_step(&mut self,i:usize,a:Action,prev:f32,t:f32,end:f32) {
        let crossed=|f:f32|prev<end*f && t>=end*f;
        let contact=a==Action::SetCup && crossed(0.72);
        let blocked=contact && {
            let d=&self.kitchen.beverages;
            if let Some(p)=d.free_destination{!self.free_clear(p,d.foot(i))}
            else if let Some(slot)=d.destination{!self.bar_spot_open(slot,i)}
            else if i==MIXED{!self.glass_home_clear108()}
            else{self.kitchen.doors[1]<0.72}
        };
        let d=&mut self.kitchen.beverages;
        if blocked{d.landing_blocked109=true;}
        let mut offered=None;
        let mut dining_contact=None;
        let mut cue=match a {
            Action::TakeCup if crossed(0.38)=>{d.held=Some(i);Some(("DrinkSetDown",d.origin(i)))},
            Action::SetCup if contact && !blocked=>{
                d.held=None;d.items[i].spot=d.destination;d.items[i].free=d.free_destination.map(|p|p.at);
                if d.offering {offered=d.destination;}
                let dining=d.free_destination.is_some_and(|p|p.surface==Object::DiningTable)
                    || d.destination.and_then(|j|SOCKETS.get(j)).is_some_and(|p|p.surface==Object::DiningTable);
                if dining {dining_contact=d.guest_placed109(i);}
                Some(("DrinkSetDown",d.origin(i)))
            },
            Action::Open|Action::Drink if d.opening && crossed(if a==Action::Open{0.52}else{0.29})=>{
                d.items[i].open=true;Some((if i<4 || (9..COUNT).contains(&i){"CanOpen"}else{"CapOpen"},self.eye))
            }
            _=>None,
        };
        // Only the opened empty package may be compressed or removed.
        // Keep the single item identity through placement; recycling removes
        // its old site first, then hidden restock may create the next can.
        if i<COUNT && d.held==Some(i) && d.items[i].open && d.items[i].sips==0 {
            if a==Action::Push && t>=end && crush_bit(i).is_some() {d.items[i].crushed=true;}
            if a==Action::Off && t>=end {
                d.held=None;
                d.items[i].discarded=true;
                d.items[i].spot=None;
                d.items[i].free=None;
            }
        }
        if i==MIXED && a==Action::Inspect && crossed(0.89){
            if let Some(f)=d.flavor_hand.take(){
                d.flavor_spent|=1<<f;
                if f==0 {d.mix_ice=true;} else {d.garnish=f as u8;}
            }
        }
        if i==MIXED && a==Action::Off && crossed(0.55) && d.items[MIXED].sips==0 {
            d.garnish=0;d.blend=0;d.mix_ice=false;d.flavor_spent&=1;
        }
        if i<COUNT && matches!(a,Action::On|Action::Move) {
            if d.opening && crossed(0.31){d.items[i].open=true;}
            if crossed(0.74) && d.items[i].open && d.items[i].sips>0 && d.items[MIXED].sips<SERVES[MIXED] {
                let units=d.pour_units.min(d.fillable(i));
                if units>0 {
                    if d.items[MIXED].sips==0{d.blend=0;}
                    d.blend|=1<<i;
                    let old=f32::from(d.items[MIXED].sips);
                    let added=f32::from(units);
                    d.mix_ink=(d.mix_ink*old+INK[i]*added)/(old+added);
                    d.mix_fizz=(d.mix_fizz*old+FIZZ[i]*added)/(old+added);
                    d.items[i].sips-=units;
                    d.items[MIXED].sips+=units;
                }
            }
        }
        if a==Action::Drink && crossed(if d.opening{0.72}else{0.54}) && d.items[i].open {
            d.items[i].sips=d.items[i].sips.saturating_sub(1);
            if cue.is_none(){cue=Some(("DrinkSip",self.eye));}
        }
        if t>=end {d.pour_units=0;d.opening=false;d.destination=None;d.free_destination=None;d.landing_blocked109=false;d.offering=false;}
        if let Some((sound,at))=cue{self.sound(sound,at);}
        if let Some(at)=dining_contact {
            if self.guest_landed109(super::guest::OfferKind::Drink(i),at){return;}
        }
        if let Some(site)=offered.filter(|&s|self.can_offer_drink(s)) {
            if let Some(chair)=self.guest_chair(){
                if let Some((id,at))=self.kitchen.beverages.guest_drink(chair){
                    if id==i && self.offer_to_guest(super::guest::OfferKind::Drink(id),at){return;}
                }
            }else{
                self.resident.watch(Some(SOCKETS[site].at+Vec3::Y*0.09),1.25);
            }
            self.notice(if russian(){"Напиток для гостя на столе"}else{"The guest's drink is on the table"}.into());
        }
    }

    pub(super) fn beverage_stock_pose(&self)->([f32;4],[[f32;4];TOTAL]) {
        let d=&self.kitchen.beverages;
        // Fourteen stock open bits, then nine compact crushed bits.
        // MIXED has no flag (its shader path is separate); all bits fit f32.
        let flags=d.items[..COUNT].iter().enumerate().fold(0u32,|v,(i,item)|v | ((item.open as u32)<<i)
            | if item.crushed && !item.discarded{crush_bit(i).unwrap_or(0)}else{0});
        let sites=std::array::from_fn(|i|{
            let item=d.items[i];
            if item.discarded{return home_at(i,self.kitchen.doors[1]).extend(-1.).to_array();}
            let Some(p)=item.free.or_else(||item.spot.map(|slot|SOCKETS[slot].at)).or_else(||(i==MIXED).then_some(GLASS_HOME))else{return home_at(i,self.kitchen.doors[1]).extend(0.).to_array()};

            let wing=if p.z<3.{interior::BEDROOM}else{interior::LIVING};
            p.extend(wing as f32).to_array()
        });
        ([0.,self.kitchen.doors[1],0.,flags as f32],sites)
    }

    pub(super) fn beverage_pose(&self,pose:&mut interior::Pose){
        let d=&self.kitchen.beverages;
        if self.motion.as_ref().is_some_and(|m|m.object==Object::Beverage(MIXED)
            && matches!(m.action,Action::Inspect|Action::Off)){return;}
        let motion=self.motion.as_ref().and_then(|m|match m.object{Object::Beverage(i)=>Some((i,m)),_=>None});
        let Some(i)=motion.map(|(i,_)|i).or(d.held) else{return};
        if d.items[i].discarded || i<COUNT && d.held!=Some(i)
            && motion.is_some_and(|(_,m)|m.action==Action::Off){return;}
        let (h,radius)=(HEIGHT[i],WIDTH[i]*0.5);
        let yaw=Quat::from_rotation_y(self.yaw);
        let view=self.rotation();
        let mut rest=self.eye+view*vec3(-0.235,-0.235,-0.455)-Vec3::Y*(0.45*h);
        // One small camera-relative breathing offset; shelf/transfer endpoints don't drift.
        rest+=Vec3::Y*(0.0022*(self.clock*2.3).sin());
        let easing=|v:f32|smooth(v.clamp(0.,1.));
        let mut move_to_hand=1.;let mut grasp=1.;let mut tip=0.;
        let mut cap=if d.items[i].open{1.}else{0.};
        let mut opening_hand=0.;
        let mut pour=0.;
        let mut closeup=[0.;3];
        let mut crush=if d.items[i].crushed{1.}else{0.};
        let mut press_hand=0.;
        let mut recycle=0.;
        if let Some((_,m))=motion {
            let u=(m.time/m.duration).clamp(0.,1.);
            match m.action {
                Action::TakeCup=>{move_to_hand=easing((u-0.38)/0.62);grasp=easing(u/0.38);}
                Action::SetCup if d.landing_blocked109=>{
                    // Same hand, reversed smooth contact path; nothing is
                    // released or snapped to a different shelf if space closes.
                    move_to_hand=easing((u-0.72)/0.28);grasp=1.;
                }
                Action::SetCup=>{move_to_hand=1.-easing(u/0.72);grasp=1.-easing((u-0.72)/0.28);}
                Action::Inspect if i==MIXED=>{
                    move_to_hand=0.;
                    grasp=easing(u/0.31)*(1.-easing((u-0.66)/0.34));
                }
                Action::Inspect if i<COUNT=>{closeup=inspection(u);}
                Action::Push if crush_bit(i).is_some()=>{
                    crush=press(u).max(crush);
                    press_hand=easing((u-0.10)/0.19)*(1.-easing((u-0.74)/0.26));
                }
                Action::Off if i<COUNT=>{
                    recycle=easing((u-0.08)/0.90);
                    grasp=1.-easing((u-0.83)/0.17);
                }
                Action::On|Action::Move if i<COUNT=>{
                    pour=easing((u-0.38)/0.16)*(1.-easing((u-0.78)/0.22));
                    if d.opening {
                        cap=easing((u-0.15)/0.22);
                        opening_hand=easing(u/0.15)*(1.-easing((u-0.38)/0.10));
                    }
                }
                Action::Open|Action::Drink=>{
                    if d.opening {
                        let (start,finish)=if m.action==Action::Open{(0.25,0.79)}else{(0.15,0.39)};
                        cap=easing((u-start)/(finish-start));
                        opening_hand=easing(u/start)*(1.-easing((u-finish)/0.15));
                    }
                    if m.action==Action::Drink {
                        let (a,b,c,e)=if d.opening{(0.46,0.65,0.79,1.)}else{(0.,0.34,0.65,1.)};
                        tip=easing((u-a)/(b-a))*(1.-easing((u-c)/(e-c)));
                    }
                }
                _=>{}
            }
        }
        let [inspection_close,heading,show_top]=closeup;
        let height=h*(1.-(1.-CRUSH_HEIGHT)*crush);
        let inspection_base=self.eye+view*vec3(-0.015,-0.102,-0.36)-Vec3::Y*(0.48*height);
        rest+=Vec3::Y*((h-height)*0.33);
        rest=rest.lerp(inspection_base,inspection_close);
        rest+=view*vec3(-0.04,-0.42,0.06)*recycle;
        let put=motion.is_some_and(|(_,m)|m.action==Action::SetCup);
        let transferring=put || motion.is_some_and(|(_,m)|m.action==Action::TakeCup);
        let unplaced=if put {d.destination.is_none() && d.free_destination.is_none()}else{d.items[i].spot.is_none() && d.items[i].free.is_none()};
        let inspect_heading=heading-std::f32::consts::FRAC_PI_2*inspection_close;
        let drink_up=transfer_yaw(i,self.kitchen.doors[1],transferring && unplaced,yaw,move_to_hand)
            *Quat::from_rotation_y(inspect_heading);
        let preview=if i<COUNT && motion.is_none(){
            self.kitchen.session.map_or(0.,|s|s.bar_tilt_preview108())
        }else{0.};
        let rotation=drink_up*Quat::from_rotation_x(0.98*tip-1.91*pour+show_top-0.24*recycle-0.24*preview);
        let lip=if i==MIXED{vec3(0.,h-0.002,0.033)}else{vec3(0.,h-if crush_bit(i).is_some(){0.003}else{0.006},match i{3=>0.009016,11|13=>0.008893,12=>0.010111,_ if crush_bit(i).is_some()=>0.010,_=>0.})};
        let endpoint=if put {d.free_destination.map(|p|p.at).unwrap_or_else(||d.destination.map_or_else(||home_at(i,self.kitchen.doors[1]),|s|SOCKETS[s].at))}else{d.origin_at(i,self.kitchen.doors[1])};
        let arc=if transferring && (d.destination.is_some() || d.items[i].spot.is_some() || d.free_destination.is_some() || d.items[i].free.is_some()) {
            0.116*(std::f32::consts::PI*move_to_hand).sin()
        }else{0.};
        let niche=if put{d.destination}else{d.items[i].spot};
        let path=if transferring && unplaced && door_drink(i){
            // Clear the retaining lip (largest lip .095 above the item
            // floor) before travelling sideways towards the held pose.
            let above=endpoint+Vec3::Y*0.105;
            if move_to_hand<0.35{endpoint.lerp(above,smooth(move_to_hand/0.35))}else{above.lerp(rest,smooth((move_to_hand-0.35)/0.65))}
        }else if transferring && niche.is_some_and(|s|s>=NICHE_FIRST){
            niche_transfer(endpoint,rest,move_to_hand)
        }else{endpoint.lerp(rest,move_to_hand)+Vec3::Y*arc};
        let base=path
            .lerp(self.eye+view*vec3(-0.013,-0.098,-0.145)-rotation*lip,tip)
            .lerp(GLASS_HOME+Vec3::Y*0.174-rotation*lip,pour);
        pose.beverage=Mat4::from_rotation_translation(rotation,base)*Mat4::from_translation(-CANONICAL);
        pose.beverage_state[0]=(i+1) as f32;
        pose.beverage_state[2]=if crush>0. {1.+crush}else{cap};
        let left=HandSide::Left;
        let grip_radius=radius*(1.+(CRUSH_WIDTH-1.)*crush);
        let anchor=base+rotation*vec3(-grip_radius*0.82,height*0.50,grip_radius*0.33);
        let wrist=interior::palm_frame(rotation*vec3(-1.,0.24,0.6),yaw*Vec3::Z);
        let p=anchor-wrist*vec3(-0.023,-0.024,0.049)+(yaw*vec3(-0.05,0.02,0.072))*(1.-grasp);
        pose.reach(Mat4::from_rotation_translation(wrist,p)*left.mirror(),[21.,grasp,5.,left.sign()]);
        if press_hand>0.005 {
            let right=HandSide::Right;
            let rot=interior::palm_frame(rotation*Vec3::Y,yaw*Vec3::Z);
            let top=base+rotation*vec3(0.006,height+0.007,0.);
            let p=top-rot*vec3(0.023,-0.025,0.049)+yaw*vec3(0.06,0.08,0.022)*(1.-press_hand);
            pose.reach(Mat4::from_rotation_translation(rot,p)*right.mirror(),[21.,press_hand,5.,right.sign()]);
        }else if opening_hand>0.005 {
            let right=HandSide::Right;
            let (local,closure)=opening_grip(i,cap);
            let rot=interior::palm_frame(rotation*closure*Vec3::Y,yaw*Vec3::Z);
            let top=base+rotation*local;
            let p=top-rot*vec3(0.023,-0.025,0.049)+yaw*vec3(0.05,0.04,0.03)*(1.-opening_hand);
            pose.reach(Mat4::from_rotation_translation(rot,p)*right.mirror(),[21.,opening_hand,5.,right.sign()]);
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) mod qa {
    use super::*;

    /// Deterministic capture assembled with the same rays, actions and volume
    /// accounting as player use, not the Fanta blend mock-up.
    fn gin101(mut r:Room)->Room {
        use Action::*;
        use Object::*;
        let aim=|r:&mut Room,at:Vec3|{
            let v=(at-r.eye).normalize();r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
        };
        fn run(r:&mut Room,o:Object,a:Action){
            assert!(r.available(o).contains(&a),"gin101 step unavailable: object={:?}, action={:?}",std::mem::discriminant(&o),std::mem::discriminant(&a));
            r.act(o,actions::Step::plain(a),r.settings.gesture);
            assert!(r.motion.is_some(),"gin101 step not started: object={:?}, action={:?}",std::mem::discriminant(&o),std::mem::discriminant(&a));
            for _ in 0..180 {r.tick(0.016);if r.motion.is_none(){break;}}
            assert!(r.motion.is_none(),"gin101 step did not finish");
        }
        let fridge=super::super::kitchen::ROOM_FRIDGE_PROBE;
        let bar=vec3(-2.63,1.58,8.31);
        r.eye=fridge;r.kitchen.doors[1]=0.;
        run(&mut r,Fridge(1),Open);
        for (id,pour,units) in [(5,On,1u8),(4,Move,2u8)]{
            r.eye=fridge;aim(&mut r,centre(id));
            assert!(r.target()==Some(Beverage(id)),"gin101 source ray ID {id}");
            run(&mut r,Beverage(id),TakeCup);
            r.eye=bar;aim(&mut r,centre(MIXED));
            assert!(r.target()==Some(Beverage(MIXED)),"gin101 glass ray");
            run(&mut r,Beverage(MIXED),pour);
            assert_eq!(r.kitchen.beverages.items[id].sips,SERVES[id]-units);
            r.eye=fridge;run(&mut r,Beverage(id),SetCup);
        }
        r.kitchen.doors[0]=1.;r.kitchen.stock.slide[FR_DRAWER]=1.;
        for i in 0..2 {
            r.eye=if i==0 {vec3(-2.50,1.58,4.00)} else {vec3(-2.63,1.58,8.28)};
            let origin=r.flavor_origin(i)+Vec3::Y*0.006;aim(&mut r,origin);
            run(&mut r,BarFlavor(i),Inspect);
            r.eye=bar;aim(&mut r,centre(MIXED));
            run(&mut r,Beverage(MIXED),Inspect);
        }
        let d=&r.kitchen.beverages;
        assert_eq!(d.items[MIXED].sips,3);
        assert_eq!(d.gin_recipe(),(3,false,false));
        assert!(d.mix_ink.distance((INK[5]+INK[4]*2.)/3.)<0.0002);
        assert!(d.mix_fizz>0.22 && d.mix_fizz<0.50);
        r.kitchen.doors=[0.;2];
        eprintln!("GIN101_OK actual 60ml gin + 120ml tonic + ice + lime; state and tint verified");
        r
    }
    // Visual regression helper: half bottle, previously filled bar glass,
    // real offer/activity gates, and normal transfer ticks. No live route
    // overrides and no manually credited post-contact content.
    fn partial125(r:&mut Room,id:usize) -> bool {
        r.kitchen.doors=[0.;2];
        let d=&mut r.kitchen.beverages;
        d.held=Some(id);
        d.items[id]=Item{open:true,sips:(SERVES[id]+1)/2,..Item::fresh(id)};
        d.items[MIXED]=Item{open:true,sips:1,..Item::fresh(MIXED)};
        d.mix_ink=INK[5];
        d.mix_fizz=FIZZ[5];
        d.blend=1<<5;
        r.eye=vec3(-2.63,1.58,8.31);
        let ray=(centre(MIXED)-r.eye).normalize();
        r.yaw=(-ray.x).atan2(-ray.z);
        r.pitch=ray.y.asin();
        r.start_beverage(MIXED,Action::On,r.settings.gesture);
        r.motion.as_ref().is_some_and(|m|m.object==Object::Beverage(id) && m.action==Action::On)
    }

    fn partial_tick125(r:&mut Room,fraction:f32) {
        let mut span=r.motion.as_ref().expect("partial bottle pour motion").duration*fraction;
        while span>0.00001 { let dt=span.min(0.016);r.tick(dt);span-=dt; }
    }

    fn partial_stock125() {
        for id in [4,5,7,8] {
            let mut r=Room::default();
            assert!(partial125(&mut r,id),"partial visual fixture failed to start ID {id}");
            let from=r.kitchen.beverages.items[id].sips;
            let s=|r:&Room|r.source_fill_pose()[id/4][id%4];
            let dst=|r:&Room|r.bar_fill_pose().0[0];
            partial_tick125(&mut r,0.636);
            assert!((s(&r)*f32::from(SERVES[id])+dst(&r)*f32::from(SERVES[MIXED])-f32::from(from+1)).abs()<0.001);
            assert!(dst(&r)>1./3. && dst(&r)<2./3.);
            assert_eq!(r.kitchen.beverages.items[id].sips,from);
            assert_eq!(r.kitchen.beverages.items[MIXED].sips,1);
            for _ in 0..175{r.tick(0.016);}
            assert_eq!(r.kitchen.beverages.items[id].sips,from-1);
            assert_eq!(r.kitchen.beverages.items[MIXED].sips,2);
            assert_eq!(r.bar_fill_pose().0[2],0.);
            assert_eq!(r.kitchen.beverages.held,Some(id));
        }
        eprintln!("LIQUID125_STOCK_OK 4 partial sources, existing glass, continuous dose conservation, stopped flow and single commit");
    }

    pub(in super::super) fn view(r:&mut Room,mode:&str) {
        if !mode.starts_with("drink-"){return;}
        let specific=mode.contains(':');
        let (mode,id)=mode.rsplit_once(':').map_or((mode,0),|(m,i)|(m,i.parse::<usize>().unwrap_or(0).min(COUNT-1)));
        if matches!(mode,"drink-held119-closed"|"drink-held119-open"|"drink-held119-empty"){
            let peach=COUNT-1;
            let d=&mut r.kitchen.beverages;
            d.held=Some(peach);
            let open=mode!="drink-held119-closed";
            let sips=if mode=="drink-held119-empty"{0}else if open{SERVES[peach]-1}else{SERVES[peach]};
            d.items[peach]=Item{open,sips,..Item::fresh(peach)};
            r.kitchen.doors=[0.;2];
            r.motion=None;
            return;
        }
        let phase=match mode {
            "drink-liquid-partial-pour-a"=>Some(0.461),
            "drink-liquid-partial-pour-b"=>Some(0.464),
            "drink-liquid-partial-pour-flow"=>Some(0.636),
            "drink-liquid-partial-pour-settled"=>Some(0.985),
            _=>None,
        };
        if let Some(phase)=phase {
            if !matches!(id,4|5|7|8){return;}
            let camera=(r.eye,r.yaw,r.pitch);
            r.motion=None;
            assert!(partial125(r,id),"partial visual fixture has no real bar landing ray for ID {id}");
            partial_tick125(r,phase);
            (r.eye,r.yaw,r.pitch)=camera;
            return;
        }
        if mode=="drink-mix-gin" {
            let portrait=(r.eye,r.yaw,r.pitch);
            static SAMPLE:std::sync::OnceLock<Drinks>=std::sync::OnceLock::new();
            r.kitchen.beverages=SAMPLE.get_or_init(||gin101(Room::default()).kitchen.beverages).clone();
            (r.eye,r.yaw,r.pitch)=portrait;
            r.kitchen.doors=[0.;2];
            return;
        }
        r.kitchen.doors[1]=1.;
        if mode=="drink-stock"{return;}
        if let Some(f)=mode.strip_prefix("drink-return181-"){
            r.kitchen.doors[1]=f.parse::<u8>().ok().map_or(1.,|n|(n as f32/100.).clamp(0.,1.));
            r.kitchen.beverages.held=Some(id);
            r.motion=None;
            return;
        }

        let shelf_liquid=mode.ends_with("-shelf");
        let liquid_mode=mode.strip_suffix("-shelf").unwrap_or(mode);
        if matches!(liquid_mode,"drink-liquid-full"|"drink-liquid-half"|"drink-liquid-empty"){
            if specific && !(4..=8).contains(&id){return;}
            let d=&mut r.kitchen.beverages;
            let smoke_id=if specific{id}else{4};
            let targeted=if shelf_liquid && !specific{4..=8}else{smoke_id..=smoke_id};
            d.held=if shelf_liquid{None}else{Some(smoke_id)};
            for i in targeted{
                // Use real whole-serving states. Jaeger (3 servings) is 2/3, all others exactly 1/2.
                let sips=match liquid_mode{"drink-liquid-full"=>SERVES[i],
                    "drink-liquid-half"=>(SERVES[i]+1)/2,_=>0};
                d.items[i]=Item{open:!shelf_liquid || sips<SERVES[i],sips,..Item::fresh(i)};
            }
            if shelf_liquid{r.motion=None;}
            else{
                r.start_beverage(smoke_id,Action::Inspect,r.settings.gesture);
                if let Some(m)=&mut r.motion{m.time=m.duration*0.18;}
            }
            return;
        }
        if mode=="drink-ice"{r.kitchen.beverages.flavor_hand=Some(0);r.kitchen.doors[1]=0.;return;}
        if mode.starts_with("drink-mix") {
            r.kitchen.doors[1]=0.;
            r.kitchen.beverages.items[MIXED].sips=2;
            r.kitchen.beverages.mix_ink=INK[5].lerp(INK[8],0.68);
            if mode=="drink-mix-fizz"{r.kitchen.beverages.mix_fizz=0.91;}
            r.kitchen.beverages.garnish=1;
            r.kitchen.beverages.mix_ice=true;
            if mode=="drink-mix-held" {r.kitchen.beverages.held=Some(MIXED);}
            if mode=="drink-mix-pour" {
                let source=if specific{id}else{8};
                r.kitchen.beverages.held=Some(source);
                r.kitchen.beverages.items[source].open=true;
                r.animate_beverage(source,Action::On,r.settings.gesture,None,false);
                if let Some(m)=&mut r.motion{m.time=m.duration*0.68;}
            }
            return;
        }
        if mode=="drink-niche" {
            r.kitchen.doors=[0.;2];
            r.kitchen.beverages.items[0].spot=Some(NICHE_FIRST);
            r.kitchen.beverages.items[8].spot=Some(NICHE_FIRST+1);
            return;
        }
        if mode=="drink-bar" {
            r.kitchen.doors[1]=0.;
            for i in 0..COUNT.min(SOCKETS.len()){r.kitchen.beverages.items[i].spot=Some(i);}
            return;
        }

        if mode.starts_with("drink-inspect") {
            r.kitchen.beverages.held=Some(id);
            r.start_beverage(id,Action::Inspect,r.settings.gesture);
            let u=match mode{"drink-inspect-side"=>0.39,"drink-inspect-back"=>0.50,
                "drink-inspect-top"=>0.76,_=>0.18};
            if let Some(m)=&mut r.motion{m.time=m.duration*u;}
            return;
        }
        if matches!(mode,"drink-crushed"|"drink-crush"|"drink-crushed-shelf") && crush_bit(id).is_some(){
            let d=&mut r.kitchen.beverages;
            d.items[id].open=true;
            d.items[id].sips=0;
            d.items[id].crushed=mode!="drink-crush";
            if mode=="drink-crushed-shelf"{
                d.items[id].spot=Some(0);
                r.kitchen.doors[1]=0.;
            }else{
                d.held=Some(id);
                if mode=="drink-crush"{
                    r.start_beverage(id,Action::Push,r.settings.gesture);
                    if let Some(m)=&mut r.motion{m.time=m.duration*0.6;}
                }
            }
            return;
        }
        if matches!(mode,"drink-opening"|"drink-cap-release") {
            r.kitchen.beverages.held=Some(id);
            r.animate_beverage(id,Action::Open,r.settings.gesture,None,false);
            // Freeze while the cap is still visible but separated/twisting.
            if let Some(m)=&mut r.motion {m.time=m.duration*if mode=="drink-cap-release"{0.71}else{0.60};}
            return;
        }
        let d=&mut r.kitchen.beverages;
        d.held=Some(id);
        d.items[id].open=matches!(mode,"drink-open"|"drink-sip");
        if mode=="drink-sip" {
            r.start_beverage(id,Action::Drink,r.settings.gesture);
            if let Some(m)=&mut r.motion {m.time=m.duration*0.47;}
        }
    }
    fn gripped_packages105(){
        // The render branch uses these same transforms on the active motion.
        // Verify closed, mid-swing and open door entries without needing GPU.
        let facing=Quat::from_rotation_y(-0.83);
        for i in 0..COUNT{
            assert!(door_drink(i));
            for door in [0.,0.36,1.]{
                let angle=std::f32::consts::PI+1.78*door;
                let expect=vec3(angle.sin(),0.,angle.cos());
                let take=transfer_yaw(i,door,true,facing,0.);
                let returned=transfer_yaw(i,door,true,facing,0.);
                assert!((take*Vec3::Z-expect).length()<0.00001);
                assert!((returned*Vec3::Z-expect).length()<0.00001);
                assert!(transfer_yaw(i,door,true,facing,1.).dot(facing).abs()>0.99999);
                assert!(transfer_yaw(i,door,false,facing,0.).dot(Quat::IDENTITY).abs()>0.99999);
            }
            for c in [0.,0.31,0.62,0.9]{
                let (actual,wrist)=opening_grip(i,c);
                let (sx,sz)=match i{
                    3=>(0.108/0.145,0.0275/0.0305),
                    11|13=>(0.134/0.145,0.0241/0.0271),
                    12=>(0.115/0.145,0.0274/0.0271),
                    _=>(1.,1.),
                };
                let shader=if crush_bit(i).is_some(){
                    let (s,a)=(0.92*(std::f32::consts::PI*c).sin()+0.10*c).sin_cos();
                    let y=(0.14319-0.1413)*sx;let z=(-0.0170+0.0008)*sz;
                    vec3(0.,0.1413*sx+a*y-s*z,-0.0008*sz+s*y+a*z)
                }else if matches!(i,4|7){
                    let h=HEIGHT[i];
                    let r=((c-0.08)/0.74).clamp(0.,1.);
                    let t=r*r*(3.-2.*r);
                    let (s,a)=(0.74*t).sin_cos();
                    vec3(0.025*t*t,h-0.007+a*0.007-s*0.010+0.044*t,-0.010+s*0.007+a*0.010+0.012*t)
                }else{vec3(0.032*c*c,HEIGHT[i]+0.047*c,0.005*c)};
                assert!((actual-shader).length()<0.00001 && wrist.is_finite(),"cap contact {i}/{c}");
            }
        }
        let rows=[(&[0usize,1,2,9,10][..],1.7365,1.999),
            (&[3usize,12,11,13][..],1.4045,1.7365),
            (&[4usize,5,6,7,8][..],1.0375,1.4045)];
        for (ids,floor,next) in rows{
            let mut last=-f32::INFINITY;
            for &i in ids {
                let p=home_at(i,0.);
                assert!((p.y-floor).abs()<0.0001);
                assert!(p.y+HEIGHT[i]+0.105<next,"package clears both rails during pickup");
                assert!(p.z-WIDTH[i]*0.5-last>=0.038,"door parking slots have gripping clearance");
                last=p.z+WIDTH[i]*0.5;
                assert!(home_at(i,1.).distance_squared(p)>0.03,"each package moves with the actual door");
            }
        }
        eprintln!("DRINK105_POSE_OK 14 door slots in 3 measured rows; transfer yaw and exact tab/crown/screw contact");
    }
    fn packages104(){
        use Action::*;
        use Object::*;
        use std::f32::consts::{PI,TAU};
        fn aim(r:&mut Room,at:Vec3){
            let dir=(at-r.eye).normalize();r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
        }
        fn run(r:&mut Room,o:Object,a:Action){
            assert!(r.available(o).contains(&a),"drink104 action unavailable");
            r.act(o,actions::Step::plain(a),r.settings.gesture);
            assert!(r.motion.is_some(),"drink104 motion missing");
            for _ in 0..240{r.tick(0.016);if r.motion.is_none(){break;}}
            assert!(r.motion.is_none(),"drink104 motion did not finish");
        }
        assert!((inspection(0.50)[1]-PI).abs()<0.001,"geometric back view");
        assert!(inspection(0.76)[2]>0.50,"tilt reveals lid/top");
        assert_eq!(inspection(0.)[1],0.);
        assert!((inspection(1.)[1]-TAU).abs()<0.001,"complete turn");
        assert!(press(0.6)>0. && press(0.6)<1.,"progressive crush");
        let probe=super::super::kitchen::ROOM_FRIDGE_PROBE;
        let mut r=Room::default();r.eye=probe;
        run(&mut r,Fridge(1),Open);
        for i in 0..COUNT {
            r.eye=probe;
            aim(&mut r,centre(i));
            assert!(r.target()==Some(Beverage(i)),"Drink104 ray {i}");
            run(&mut r,Beverage(i),TakeCup);
            assert!(!r.available(Beverage(i)).contains(&Push));
            assert!(!r.available(Beverage(i)).contains(&Off));
            run(&mut r,Beverage(i),Inspect);
            assert_eq!(r.kitchen.beverages.held,Some(i));
            assert_eq!(r.kitchen.beverages.items[i].sips,SERVES[i]);
            assert!(!r.kitchen.beverages.items[i].open,"inspect is not opening");
            run(&mut r,Beverage(i),Open);
            assert!(r.kitchen.beverages.items[i].open);
            assert_eq!(r.kitchen.beverages.items[i].sips,SERVES[i],"opening is not sipping");
            for _ in 0..SERVES[i]{run(&mut r,Beverage(i),Drink);}
            let can=crush_bit(i).is_some();
            assert_eq!(r.available(Beverage(i)).contains(&Push),can,"only empty metal cans can be crushed");
            if can{run(&mut r,Beverage(i),Push);}
            assert_eq!(r.kitchen.beverages.items[i].crushed,can);
            assert!(!r.available(Beverage(i)).contains(&Push),"crush can happen once, glass cannot be crushed");
            assert!(!r.available(Beverage(i)).contains(&Drink));
            let mut at=crate::ui::game::furniture::dining_at(-1.835,0.7785,6.785);
            if matches!(i,0|3|4|8|11|12|13) {
                r.eye=crate::ui::game::furniture::dining_at(-2.52,1.58,6.75);
                aim(&mut r,at);
                assert!(r.target()==Some(FreePlacement));
                run(&mut r,FreePlacement,SetCup);
                at=r.kitchen.beverages.items[i].free.expect("placed crushed can");
                assert_eq!(r.kitchen.beverages.volumes(1.).filter(|v|v.0==Beverage(i)).count(),1);
                let (state,_)=r.beverage_stock_pose();
                if let Some(bit)=crush_bit(i){
                    assert_ne!(state[3] as u32&bit,0,"stationary crushed flag");
                }else{
                    assert_eq!(state[3] as u32 >> COUNT,0,"rigid bottles cannot set a crush bit");
                }
                let profile=r.kitchen_settings();
                let encoded=serde_json::to_string(&profile).unwrap();
                let decoded=serde_json::from_str(&encoded).unwrap();
                let mut next=Room::default();next.set_kitchen_settings(decoded);
                assert_eq!(next.placed_drink_settings()[i],profile.placed_drinks[i]);
                assert_eq!(next.kitchen.beverages.items[i].crushed,can);
                assert_eq!(next.kitchen.beverages.volumes(0.).filter(|v|v.0==Beverage(i)).count(),1);
                if !can{
                    let mut forged=profile;
                    forged.placed_drinks[i].as_mut().unwrap().crushed=true;
                    let mut bad=Room::default();bad.set_kitchen_settings(forged);
                    assert!(bad.placed_drink_settings()[i].is_none(),"old or tampered profile cannot crush glass");
                }
                let height=r.kitchen.beverages.foot(i).height;
                aim(&mut r,at+Vec3::Y*(height*0.52));
                assert!(r.target()==Some(Beverage(i)),"the settled package is picked at its actual height");
                run(&mut r,Beverage(i),TakeCup);
            }
            run(&mut r,Beverage(i),Off);
            assert_eq!(r.kitchen.beverages.held,None);
            assert!(!r.kitchen.beverages.volumes(1.).any(|v|v.0==Beverage(i)));
            assert!(r.available(Beverage(i)).is_empty());
            assert!(r.placed_drink_settings()[i].is_none());
            let (state,sites)=r.beverage_stock_pose();
            assert_eq!(sites[i][3],-1.);
            assert_eq!(state[3] as u32&crush_bit(i).unwrap_or(0),0,"hidden package has no crush bit");
        }
        r.eye=probe;run(&mut r,Fridge(1),Close);
        for i in 0..COUNT{
            let d=&r.kitchen.beverages.items[i];
            assert!(!d.open && !d.crushed && !d.discarded && d.sips==SERVES[i]);
        }
        run(&mut r,Fridge(1),Open);
        for i in 0..COUNT{aim(&mut r,centre(i));assert!(r.target()==Some(Beverage(i)));}
        for (id,slot) in [(0,0),(1,1),(2,2),(9,3),(10,4),(3,5),(11,6),(12,7),(13,8)]{
            assert_eq!(crush_bit(id),Some(1<<(COUNT+slot)),"existing logical and new crush slots");
        }
        let all=(1u32 << (COUNT+CRUSHABLE.len()))-1;
        assert_eq!(all as f32 as u32,all,"GL packed flags retain all bits");
        for id in [12,13]{
            r.eye=probe;aim(&mut r,centre(id));run(&mut r,Beverage(id),TakeCup);
            r.eye=vec3(-2.63,1.58,8.31);aim(&mut r,centre(MIXED));
            assert!(r.target()==Some(Beverage(MIXED)));
            r.act(Beverage(MIXED),actions::Step::plain(On),r.settings.gesture);
            assert!(r.motion.is_some());
            for _ in 0..80{r.tick(0.016);}
            assert!(r.bar_fill_pose().0[2]>0. && r.bar_fill_pose().0[0]>0.,"new SKU interpolates visible stream");
            let _=r.source_fill_pose(); // three legacy rows must not index 12/13
            for _ in 0..90{r.tick(0.016);}
            assert_eq!(r.kitchen.beverages.items[id].sips,SERVES[id]-1);
            assert_eq!(r.kitchen.beverages.items[MIXED].sips,1);
            assert!(r.kitchen.beverages.mix_ink.distance(INK[id])<0.0002);
            assert_eq!(r.kitchen.beverages.gin_recipe().0,0,"a soda or energy drink is not a gin ingredient");
            r.kitchen.beverages.items[MIXED]=Item::fresh(MIXED);
            r.eye=probe;run(&mut r,Beverage(id),SetCup);
        }
        let legacy:crate::profile::RoomKitchenSettings=serde_json::from_value(serde_json::json!({
            "open_drinks":[null,null,null,null,null,null,null,null,2,null,null,1],
            "placed_drinks":[{"open":true,"sips":0,"crushed":true,"site":{"kind":"free","surface":1,"x_mm":-1835,"z_mm":6785}}]
        })).unwrap();
        let mut old=Room::default();old.set_kitchen_settings(legacy);
        assert!(old.kitchen.beverages.items[0].crushed);
        assert_eq!(old.kitchen.beverages.items[8].sips,2);
        assert_eq!(old.kitchen.beverages.items[11].sips,1);
        for id in [12,13]{
            assert!(!old.kitchen.beverages.items[id].open);
            assert_eq!(old.kitchen.beverages.items[id].sips,SERVES[id]);
        }
        eprintln!("MONSTER102_OK original logical can slots and settled profile remain compatible");
        eprintln!("DRINK103_OK existing inspectors, empty cans, rigid bottles and hidden restock");
        eprintln!("DRINK104_OK 14 inspect/open/recycle, nine empty cans crush, PET remains rigid, old profiles load; real Fanta can/Peach pours");
    }
    pub(in super::super) fn check() {
        partial_stock125();
        let _=gin101(Room::default());
        packages104();
        gripped_packages105();
        use Action::*;
        use Object::*;
        let mut r=Room::default();
        r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;
        fn aim(r:&mut Room,i:usize){
            let dir=(centre(i)-r.eye).normalize();r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
        }
        fn run(r:&mut Room,obj:Object,a:Action){
            assert!(r.available(obj).contains(&a),"beverage action unavailable");
            r.act(obj,actions::Step::plain(a),r.settings.gesture);
            assert!(r.motion.is_some(),"beverage motion: flavor={:?}, object={:?}, action={:?}",match obj {BarFlavor(i)=>Some(i),_=>None},std::mem::discriminant(&obj),std::mem::discriminant(&a));
            r.tick(0.016);
            for _ in 0..120{r.tick(0.016);}
            assert!(r.motion.is_none());
        }
        aim(&mut r,0);
        assert_ne!(r.target()==Some(Beverage(0)),true);
        assert!(r.available(Beverage(0)).is_empty());
        run(&mut r,Fridge(1),Open);
        for i in 0..COUNT {
            aim(&mut r,i);
            assert!(r.target()==Some(Beverage(i)),"Wrong fridge slot {i}");
            run(&mut r,Beverage(i),TakeCup);
            assert_eq!(r.kitchen.beverages.held,Some(i));
            assert!(!r.kitchen_hands_ready());
            assert!(r.available(Beverage((i+1)%COUNT)).is_empty());
            if i%2==0 {run(&mut r,Beverage(i),Open);}
            run(&mut r,Beverage(i),Drink);
            assert!(r.kitchen.beverages.items[i].open);
            assert_eq!(r.kitchen.beverages.items[i].sips,SERVES[i]-1);
            run(&mut r,Beverage(i),SetCup);
            aim(&mut r,i);
            run(&mut r,Beverage(i),TakeCup);
            for _ in 1..SERVES[i]{run(&mut r,Beverage(i),Drink);}
            assert!(!r.available(Beverage(i)).contains(&Drink));
            run(&mut r,Beverage(i),SetCup);
        }
        run(&mut r,Fridge(1),Close);
        assert!(r.kitchen.beverages.items[..COUNT].iter().all(|i|!i.open && i.sips>0));
        run(&mut r,Fridge(1),Open);
        aim(&mut r,COUNT-1);
        run(&mut r,Beverage(COUNT-1),TakeCup);
        run(&mut r,Fridge(1),Close);
        assert!(!r.available(Beverage(COUNT-1)).contains(&SetCup));
        assert!(r.available(Beverage(COUNT-1)).contains(&Drink));
        run(&mut r,Fridge(1),Open);
        run(&mut r,Beverage(COUNT-1),SetCup);
        assert!(r.available(FridgeFood).contains(&Inspect));
        assert!(r.kitchen_hands_ready());
        for q in SOCKETS[NICHE_FIRST..].iter(){
            assert!(q.at.y>0.483 && q.at.y+HEIGHT[8]<0.843);
            assert!(!r.bar_spot_open(NICHE_FIRST,MIXED),"niche must not accept mixer glass");
            for i in 0..=100 {
                let t=i as f32/100.;
                let p=niche_transfer(q.at,vec3(-2.68,1.24,q.at.z),t);
                if p.x< -3.19{assert!(p.y+HEIGHT[8]<0.843 && (p.z-q.at.z).abs()<0.001);}
            }
        }
        // All eleven authored sockets: aim, place without shelf duplication,
        // pick up the same partially consumed item without opening the fridge.
        for (site,s) in SOCKETS.iter().enumerate() {
            r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;
            r.kitchen.doors[1]=1.;
            aim(&mut r,0);
            run(&mut r,Beverage(0),TakeCup);
            if site==0 {run(&mut r,Beverage(0),Drink);}
            r.kitchen.doors[1]=0.;
            r.eye=s.from;
            let dir=(s.at+Vec3::Y*0.045-r.eye).normalize();
            r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
            assert!(r.target()==Some(BeverageSpot(site)),"bar socket not targeted: {site}");
            assert!(!r.available(BeverageSpot(site)).contains(&On));
            run(&mut r,BeverageSpot(site),SetCup);
            assert_eq!(r.kitchen.beverages.items[0].spot,Some(site));
            assert_eq!(r.kitchen.beverages.volumes(0.).filter(|(o,_,_)|*o!=Beverage(MIXED)).count(),1);
            assert!(!r.bar_spot_open(site,1),"occupied socket accepted a second drink");
            assert_eq!(r.kitchen.beverages.items[0].sips,SERVES[0]-1);
            let dir=(s.at+Vec3::Y*(HEIGHT[0]*0.52)-r.eye).normalize();
            r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
            assert!(r.target()==Some(Beverage(0)),"placed drink not targeted: {site}");
            run(&mut r,Beverage(0),TakeCup);
            r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;r.kitchen.doors[1]=1.;
            run(&mut r,Beverage(0),SetCup);
            assert_eq!(r.kitchen.beverages.items[0].spot,None);
        }
        // With an idle resident the offer is explicit, consumes nothing, and
        // leaves one physical drink at the guest place.
        r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;aim(&mut r,0);run(&mut r,Beverage(0),TakeCup);
        let guest=4; let s=SOCKETS[guest];
        r.eye=s.from;r.has_resident=true;r.resident.position=vec3(-2.10,0.,7.21);
        let dir=(s.at+Vec3::Y*0.045-r.eye).normalize();
        r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
        assert!(r.available(BeverageSpot(guest)).contains(&On));
        run(&mut r,BeverageSpot(guest),On);
        assert_eq!(r.kitchen.beverages.items[0].spot,Some(guest));
        let mut test=Drinks::default();
        test.items[MIXED].sips=2;
        test.blend=0x30;assert_eq!(test.gin_recipe(),(2,false,false));
        test.mix_ice=true;test.garnish=1;assert_eq!(test.gin_recipe().0,3);
        test.blend|=1;assert!(test.gin_recipe().1);
        let checkpoint=r.kitchen.beverages.shelf_snapshot();
        let mut restored=Drinks::default();
        restored.restore_shelf(checkpoint);
        assert!(restored.items.iter().all(|i|i.spot.is_none()));
        assert_eq!(restored.items[0].sips,SERVES[0]-1);
        assert_eq!(restored.volumes(1.).count(),TOTAL);

        assert_eq!(r.kitchen.beverages.items[0].sips,SERVES[0]-1);
        // Mix from two visible packages. No fake inventory pour, no duplicate
        // glass, independent ice/garnish, and the same placed glass is retrievable.
        let mut r=Room::default();
        let qa=|r:&mut Room,at:Vec3| {
            let dir=(at-r.eye).normalize();r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
        };
        r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;
        run(&mut r,Fridge(1),Open);
        for (pass,i) in [4,8].into_iter().enumerate(){
            r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;aim(&mut r,i);
            run(&mut r,Beverage(i),TakeCup);
            r.eye=vec3(-2.63,1.58,8.31);qa(&mut r,centre(MIXED));
            assert!(r.target()==Some(Beverage(MIXED)),"mini-bar glass not visible");
            run(&mut r,Beverage(MIXED),On);
            assert_eq!(r.kitchen.beverages.items[i].sips,SERVES[i]-1);
            assert_eq!(r.kitchen.beverages.items[MIXED].sips,(pass+1) as u8);
            r.eye=super::super::kitchen::ROOM_FRIDGE_PROBE;run(&mut r,Beverage(i),SetCup);
        }
        assert!(r.kitchen.beverages.mix_ink.distance((INK[4]+INK[8])*0.5)<0.0002);
        assert!(r.kitchen.beverages.mix_fizz>0.42,"carbonated ingredients add visible carbonation");
        let mut cold=Drinks::default();cold.held=Some(0);
        for _ in 0..440{cold.step_cold(0.25);}
        assert_eq!(cold.chill_pose()[0][0],0.);
        assert_eq!(cold.chill_pose()[0][1],1.);
        cold.held=None;
        for _ in 0..105{cold.step_cold(0.25);}
        assert_eq!(cold.chill_pose()[0][0],1.);
        cold.items[MIXED].sips=1;cold.mix_fizz=FIZZ[8];
        for _ in 0..245{cold.step_cold(0.25);}
        assert_eq!(cold.mix_fizz,0.);
        assert_eq!(FIZZ[6],0.);
        assert_eq!(FIZZ[5],0.);
        assert!(FIZZ[4]>0.);
        r.eye=vec3(-2.63,1.58,8.31);qa(&mut r,centre(MIXED));
        assert_eq!(r.kitchen.beverages.garnish,0);
        r.eye=vec3(-2.50,1.58,4.00);
        assert!(r.flavor_choices(0).is_empty());
        r.kitchen.doors[0]=1.;
        assert!(r.flavor_choices(0).is_empty());
        r.kitchen.stock.slide[1]=1.;
        r.eye=vec3(-2.50,1.58,4.00);
        let ice=r.flavor_origin(0);qa(&mut r,ice+Vec3::Y*0.006);
        run(&mut r,BarFlavor(0),Inspect);
        assert_eq!(r.kitchen.beverages.flavor_hand,Some(0));
        r.eye=vec3(-2.63,1.58,8.31);qa(&mut r,centre(MIXED));
        run(&mut r,Beverage(MIXED),Inspect);
        assert!(r.kitchen.beverages.mix_ice);
        assert_eq!(r.kitchen.beverages.garnish,0);
        r.eye=vec3(-2.63,1.58,8.56); let lemon=r.flavor_origin(2);qa(&mut r,lemon+Vec3::Y*0.006);
        run(&mut r,BarFlavor(2),Inspect);
        r.eye=vec3(-2.63,1.58,8.31);qa(&mut r,centre(MIXED));run(&mut r,Beverage(MIXED),Inspect);
        assert_eq!(r.kitchen.beverages.garnish,2);
        assert_eq!(r.kitchen.beverages.flavor_spent,5);
        run(&mut r,Beverage(MIXED),TakeCup);
        run(&mut r,Beverage(MIXED),Drink);
        let site=1;let socket=SOCKETS[site];
        r.eye=socket.from;qa(&mut r,socket.at+Vec3::Y*0.045);
        run(&mut r,BeverageSpot(site),SetCup);
        assert_eq!(r.kitchen.beverages.items[MIXED].spot,Some(site));
        qa(&mut r,socket.at+Vec3::Y*(HEIGHT[MIXED]*0.52));
        run(&mut r,Beverage(MIXED),TakeCup);
        r.eye=vec3(-2.63,1.58,8.31);run(&mut r,Beverage(MIXED),SetCup);
        assert_eq!(r.kitchen.beverages.items[MIXED].spot,None);
        assert_eq!(r.kitchen.beverages.items[MIXED].sips,1);
        assert!(r.kitchen.beverages.mix_ice && r.kitchen.beverages.garnish==2);
        assert!(!r.beverage_choices(MIXED).contains(&Off));
        qa(&mut r,centre(MIXED));run(&mut r,Beverage(MIXED),TakeCup);
        run(&mut r,Beverage(MIXED),Drink);run(&mut r,Beverage(MIXED),SetCup);
        qa(&mut r,centre(MIXED));run(&mut r,Beverage(MIXED),Off);
        assert!(!r.kitchen.beverages.mix_ice && r.kitchen.beverages.garnish==0);
        assert_eq!(r.kitchen.beverages.flavor_spent,1); // freezer source still withdrawn

        let mut full=Room::default();
        full.eye=vec3(-2.63,1.58,8.31);qa(&mut full,centre(MIXED));
        full.kitchen.beverages.held=Some(7);full.kitchen.beverages.items[7].open=true;
        assert!(full.beverage_choices(MIXED).contains(&Move));
        full.start_beverage(MIXED,Move,full.settings.gesture);
        assert!(full.motion.is_some());
        let dt=full.motion.as_ref().unwrap().duration;
        for _ in 0..((0.63*dt/0.016).round() as usize){full.tick(0.016);}
        let partial=full.bar_fill_pose().0[0];
        assert_eq!(full.bar_fill_pose().2,Some(INK[7].to_array()));
        let mut refill=Room::default();
        refill.eye=full.eye;
        qa(&mut refill,centre(MIXED));
        let d=&mut refill.kitchen.beverages;
        d.held=Some(8);d.items[8].open=true;
        d.items[MIXED].sips=1;d.mix_ink=INK[5];
        assert!(refill.bar_fill_pose().2.is_none());
        refill.start_beverage(MIXED,On,refill.settings.gesture);
        assert!(refill.motion.is_some());
        for _ in 0..74 {refill.tick(0.016);}
        let (_,mixed,stream)=refill.bar_fill_pose();
        assert_eq!(stream,Some(INK[8].to_array()),"flow uses the Fanta source, not the gin in the glass");
        assert_ne!(&mixed[..3],&INK[8].to_array()[..]);
        for _ in 0..100 {refill.tick(0.016);}
        assert!(refill.bar_fill_pose().2.is_none());
        eprintln!("BAR_STREAM126_OK source tint independent of mixed vessel, no idle stream");
        assert!((0.20..0.80).contains(&partial));
        let source=full.source_fill_pose()[1][3];
        assert!((1.-partial*0.75-source).abs()<0.002);
        assert_eq!(full.kitchen.beverages.items[MIXED].sips,0); // no premature credit
        for _ in 0..160{full.tick(0.016);}
        assert_eq!(full.kitchen.beverages.items[7].sips,1);
        assert_eq!(full.kitchen.beverages.items[MIXED].sips,3);
        assert!(!full.can_mix_from(7));


    }
}


pub(super) const FLAVOR_COUNT:usize=3;
const ICE_LOCAL:Vec3=vec3(-3.445,0.372,4.438);
const FLAVOR:[Vec3;3]=[ICE_LOCAL,vec3(-3.694,0.944,8.097),vec3(-3.694,0.944,8.152)];
const FR_DRAWER:usize=1;

pub(super) fn flavor_name(i:usize)->(&'static str,&'static str){
    [("Лёд","Freezer ice"),("Лайм","Lime"),("Лимон","Lemon")][i]
}
fn flavor_rebased(i:usize)->Vec3{
    if i==0 {super::kitchen::fridge(FLAVOR[i])}else{FLAVOR[i]}
}
impl Room {
    pub(super) fn flavor_origin(&self,i:usize)->Vec3{
        flavor_rebased(i)+if i==0 {Vec3::X*(0.36*self.kitchen.stock.slide[FR_DRAWER])}else{Vec3::ZERO}
    }
    pub(super) fn flavor_destination120(&self,i:usize)->Option<(Vec3,bool)>{
        let d=&self.kitchen.beverages;
        if i>=FLAVOR_COUNT || d.flavor_hand!=Some(i) || self.motion.is_some() ||
            self.flight.is_some() || self.seat.is_some() || self.airtime>0. || self.interactions.reserved()
            || self.carry.is_some() || d.flavor_spent&(1<<i)!=0 {return None;}
        if i==0 && !(self.kitchen.doors[0]>0.93 && self.kitchen.stock.slide[FR_DRAWER]>0.99){return None;}
        Some((self.flavor_origin(i),self.flavor_access(i)))
    }
    pub(super) fn flavor_glass_destination120(&self)->Option<(Vec3,bool)>{
        let d=&self.kitchen.beverages;
        let i=d.flavor_hand?;
        if d.items[MIXED].spot.is_some() || d.items[MIXED].free.is_some() ||
           d.held.is_some() || self.seat.is_some() || self.motion.is_some() ||
           self.interactions.reserved() || (if i==0 {d.mix_ice}else{d.garnish!=0}) {return None;}
        let ready=self.available(Object::Beverage(MIXED)).contains(&Action::Inspect);
        Some((GLASS_HOME,ready))
    }

    fn flavor_access(&self,i:usize)->bool{
        if i>=FLAVOR_COUNT || self.flight.is_some() || self.seat.is_some() || self.airtime>0.
            || self.interactions.reserved() || self.carry.is_some(){return false;}
        if i==0 && !(self.kitchen.doors[0]>0.93 && self.kitchen.stock.slide[FR_DRAWER]>0.99){return false;}
        self.eye.distance(self.flavor_origin(i))<self.settings.reach_m
    }
    pub(super) fn flavor_targets(&self)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_{
        let flavor=self.kitchen.beverages.flavor_hand;
        let consumed=self.kitchen.beverages.flavor_spent;
        (0..FLAVOR_COUNT).filter(move|&i| self.flavor_access(i) &&
            flavor.is_none_or(|h|h==i) && consumed&(1<<i)==0).map(|i|
              (Object::BarFlavor(i),self.flavor_origin(i)+Vec3::Y*0.006,
                if i==0{vec3(0.066,0.021,0.064)}else{vec3(0.025,0.023,0.024)}))
    }
    pub(super) fn flavor_choices(&self,i:usize)->Vec<Action>{
        let d=&self.kitchen.beverages;
        if self.motion.is_some() || !self.flavor_access(i) || d.flavor_spent&(1<<i)!=0{return vec![];}
        if d.flavor_hand==Some(i) || d.flavor_hand.is_none() && !self.busy_hand(){vec![Action::Inspect]}else{vec![]}
    }
    pub(super) fn flavor_start(&mut self,i:usize,a:Action,gesture:settings::Gesture){
        if !self.flavor_choices(i).contains(&a) || self.target()!=Some(Object::BarFlavor(i)){return;}
        self.motion=Some(Motion{action:a,object:Object::BarFlavor(i),hand:HandSide::Left,time:0.,duration:0.95,
            speed:1.,sounds:None,gesture,start:self.eye,angles:[self.yaw,self.pitch]});
    }
    pub(super) fn flavor_commit(&mut self,i:usize){
        let d=&mut self.kitchen.beverages;
        d.flavor_hand=if d.flavor_hand==Some(i){None}else{Some(i)};
    }
    fn can_add_flavor(&self)->bool{
        let d=&self.kitchen.beverages;
        d.flavor_hand.is_some_and(|i|if i==0 {!d.mix_ice}else{d.garnish==0}) &&
        d.items[MIXED].spot.is_none() && d.items[MIXED].free.is_none() && self.bar_reachable() && d.held.is_none()
    }
    pub(super) fn flavor_label(&self,i:usize)->&'static str {
        if self.kitchen.beverages.flavor_hand==Some(i){
            if russian(){"Вернуть на место"}else{"Put back"}
        }else if russian(){["Взять лёд","Взять дольку лайма","Взять дольку лимона"][i]}
        else{["Take ice","Take lime wedge","Take lemon wedge"][i]}
    }
    pub(super) fn flavor_pose(&self)->([f32;4],[f32;4],Option<Vec3>){
        let d=&self.kitchen.beverages;
        let anim=self.motion.as_ref().filter(|m|m.action==Action::Inspect).and_then(|m|
            match m.object {Object::BarFlavor(i)=>Some((i,m)),Object::Beverage(MIXED)=>d.flavor_hand.map(|i|(i,m)),_=>None});
        let target=anim.map(|(i,_)|i).or(d.flavor_hand);
        let mut state=[0.,d.mix_ice as u8 as f32,d.garnish as f32,d.flavor_spent as f32];
        let mut shift=[0.;4];
        let mut hand=None;
        if let Some(i)=target{
            let base=self.flavor_origin(i);
            let rest=self.eye+Quat::from_rotation_y(self.yaw)*vec3(-0.20,-0.39,-0.39);
            let (at,grip)=if let Some((_,m))=anim{
                let u=(m.time/m.duration).clamp(0.,1.);
                let s=|x:f32|smooth(x.clamp(0.,1.));
                if m.object==Object::Beverage(MIXED){
                    let approach=s(u/0.60);
                    let release=s((u-0.61)/0.39);
                    let rim=GLASS_HOME+vec3(0.013,0.158,0.);
                    let point=if i==0{rim.lerp(GLASS_HOME+Vec3::Y*0.073,release)}else{
                         rim.lerp(GLASS_HOME+vec3(0.019,0.113,0.016),release)};
                    (rest.lerp(point,approach),1.-release)
                }else if d.flavor_hand.is_some(){
                    (rest.lerp(base,s(u/0.83)),1.-s((u-0.8)/0.20))
                }else{
                    (base.lerp(rest,s((u-0.30)/0.70)),s(u/0.30))
                }
            }else{(rest,1.)};
            state[0]=(i+1) as f32;
            shift=(at-flavor_rebased(i)).extend(grip).to_array();
            hand=Some(at+vec3(-0.020,-0.029,0.005));
        }
        (state,shift,hand)
    }
    pub(super) fn flavor_hand_pose(&self,pose:&mut interior::Pose){
        let (_,delta,hand)=self.flavor_pose();
        let Some(at)=hand else{return;};
        let yaw=Quat::from_rotation_y(self.yaw);
        let rot=interior::palm_frame(Vec3::Y,yaw*Vec3::Z);
        let relaxed=self.eye+yaw*vec3(-0.25,-0.44,-0.16);
        let h=HandSide::Left;
        let grip=delta[3];
        pose.reach(Mat4::from_rotation_translation(rot,relaxed.lerp(at,grip))*h.mirror(),[21.,grip,5.,h.sign()]);
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify_placed_settings(){
    use crate::profile::{RoomDrinkSite as Site,RoomPlacedDrink as Saved,RoomKitchenSettings};
    let data=|open,sips,site|Some(Saved{open,sips,site,crushed:false});
    let free=Site::Free{surface:1,x_mm:-1835,z_mm:6785};
    let mut p=RoomKitchenSettings::default();
    p.placed_drinks[0]=data(true,2,free);
    p.placed_drinks[1]=data(true,1,free); // overlap: index 0 wins
    p.placed_drinks[2]=data(false,3,Site::Socket{slot:5});
    p.placed_drinks[3]=data(true,3,Site::Socket{slot:6}); // over capacity
    p.placed_drinks[4]=data(true,1,Site::Free{surface:0,x_mm:-3350,z_mm:5615}); // sink
    p.placed_drinks[5]=data(true,0,Site::Socket{slot:5}); // duplicate named socket
    p.placed_drinks[6]=data(true,1,Site::Free{surface:1,x_mm:-200,z_mm:6800}); // outside worktops
    p.placed_drinks[7]=data(true,0,Site::Free{surface:1,x_mm:-1810,z_mm:6000}); // empty package
    p.placed_drinks[8]=data(false,4,Site::Socket{slot:10});
    let json=serde_json::to_string(&p).expect("serialize settled packages");
    let mut r=Room::default();
    let restored:RoomKitchenSettings=serde_json::from_str(&json).expect("parse settled packages");
    r.set_kitchen_settings(restored);
    let accepted=r.placed_drink_settings();
    assert_eq!(accepted[0],p.placed_drinks[0]);
    assert_eq!(accepted[2],p.placed_drinks[2]);
    assert_eq!(accepted[7],p.placed_drinks[7]);
    assert_eq!(accepted[8],p.placed_drinks[8]);
    for i in [1,3,4,5,6]{assert_eq!(accepted[i],None,"reject misplaced package {i}");}
    assert_eq!(r.kitchen.beverages.items[0].sips,2);
    assert_eq!(r.kitchen.beverages.items[7].sips,0);
    for i in [0,2,7]{
        let d=&r.kitchen.beverages;
        let n=d.volumes(1.).filter(|x|x.0==Object::Beverage(i)).count();
        assert_eq!(n,1);
        assert_ne!(d.origin(i),shelf(i));
    }
    let d=&r.kitchen.beverages;
    assert_eq!(d.held,None);
    assert_eq!(d.items[MIXED].free,None);
    assert!(r.kitchen.galley.free_meals.iter().all(Option::is_none));
    r.kitchen.beverages.held=Some(0);
    assert!(r.placed_drink_settings()[0].is_none());
    let malformed:RoomKitchenSettings=serde_json::from_value(serde_json::json!({
        "placed_drinks":[{"open":true,"sips":2,"site":{"kind":"free","surface":1,"x_mm":"bad","z_mm":6745}},
            {"open":true,"sips":1,"site":{"kind":"socket","slot":42}},
            {"open":false,"sips":3,"site":{"kind":"socket","slot":5}}]
    })).unwrap();
    assert_eq!(malformed.placed_drinks[0],None);
    assert_eq!(malformed.placed_drinks[1],None);
    assert!(malformed.placed_drinks[2].is_some());
    eprintln!("PLACED_DRINKS98_OK unique identities; named/free surface; duplicate and invalid sites rejected; active props excluded");
}

#[cfg(feature="room-dev")]
pub(super) fn placement_qa109(){
    use super::{dinner::Meal,free_placement::Landing};
    let mut r=Room::default();
    let at=super::furniture::dining_at(-1.835,0.7785,6.785);
    let p=Landing{surface:Object::DiningTable,at};
    r.kitchen.beverages.held=Some(0);
    assert!(r.beverage_destination120(0).is_some());
    r.kitchen.beverages.items[1].spot=Some(0);
    assert!(r.beverage_destination120(0).is_none(),"occupied named slot not advertised");
    r.kitchen.beverages.items[1].spot=None;
    let sips=r.kitchen.beverages.items[0].sips;
    assert!(r.free_clear(p,r.kitchen.beverages.foot(0)));
    r.start_free_drink(0,p,r.settings.gesture);
    assert!(r.motion.is_some());
    r.kitchen.galley.free_meals[Meal::Soup.code() as usize]=Some(p);
    for _ in 0..53{r.tick(0.016);}
    let bc=&r.kitchen.beverages;
    assert!(r.motion.is_none() && bc.held==Some(0));
    assert!(bc.items[0].spot.is_none() && bc.items[0].free.is_none());
    assert_eq!(bc.items[0].sips,sips);
    assert!(!bc.landing_blocked109);
    eprintln!("PLACEMENT109_CONTACT_OK late occupied surface returns held drink, no identity or stock loss");
}


pub(super) fn wheel_can167(i:usize)->bool{crush_bit(i).is_some()}

