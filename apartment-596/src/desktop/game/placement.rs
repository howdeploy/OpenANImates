//! A prop's rest, grip, targeting and projected footprint share the same socket.
use super::{Action, Mat4, Object, Room, TABLE, Vec3, furniture::DINING, smooth, vec3};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke, vec2};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Surface { Desk, Table, Cabinet, Dining, GuestDining(usize), Kitchen, BathBridge203 }

const PLACES: [Surface; 5] = [Surface::Desk, Surface::Table, Surface::Cabinet,Surface::Dining,Surface::Kitchen];
pub(super) const LANDINGS:usize=super::phone::SPOTS.len()+PLACES.len();
// At most four free areas, a precise aim point, 11 named drink
// sockets and two special returns. Two vec4 give each decal its shape.
pub(super) const EXTRA_DECALS124:usize=18;
pub(super) struct Footprints124 {
    pub count:i32,
    pub rows:[[f32;4];EXTRA_DECALS124*2],
}
impl Default for Footprints124 {
    fn default()->Self{Self{count:0,rows:[[0.;4];EXTRA_DECALS124*2]}}
}

#[derive(Clone,Copy)]
struct Socket {
    object:Object,
    at:Vec3,
    action:Action,
}

impl Socket {
    fn base(self)->Vec3 {
        let height=match self.action {
            Action::SetPhone=>super::phone::BASE,
            Action::SetRemote=>0.0125,
            _=>0.059,
        };
        self.at-Vec3::Y*height
    }
}

/// Short chains of overlapping spheres follow the final pose, including on the sofa.
/// Only hand-held objects use these clearances. Furniture sockets stay fixed.
#[derive(Default)]
pub(super) struct BodySpace(Vec<(Vec3,f32)>);

impl BodySpace {
    pub fn update(&mut self,model:&super::Model,transform:Mat4,eye:Vec3) {
        use crate::Target::*;
        self.0.clear();
        let at=|p|transform.transform_point3(p);
        let Some(hips)=model.anchor(Backside).or_else(||model.ground.map(|g|g.0)).map(at) else {return;};
        let Some(head)=model.anchor(Head).map(at) else {return;};
        if !hips.is_finite() || !head.is_finite() || hips.distance_squared(eye)>6.25 {return;}
        let [shoulders,elbows,knees]=model.blanket_joints.map(|pair|pair.map(|p|p.map(at)));
        let width=shoulders.map_or(0.35,|[l,r]|l.distance(r)).clamp(0.24,0.49);
        let chest=shoulders.map_or(hips.lerp(head,0.75),|[l,r]|(l+r)*0.5);
        let up=model.head_axes.map_or(Vec3::Y,|q|q*Vec3::Y);
        let crown=head+transform.transform_vector3(up).normalize_or_zero()*0.087;
        let mut chain=|a:Vec3,b:Vec3,r:f32| {
            if !a.is_finite() || !b.is_finite() {return;}
            let count=(a.distance(b)/r).ceil().clamp(1.,10.) as usize;
            for i in 0..=count {self.0.push((a.lerp(b,i as f32/count as f32),r));}
        };
        chain(head,crown,0.134);
        chain(chest,head,0.101);
        chain(hips,chest,(width*0.49).clamp(0.147,0.21));
        for i in 0..2 {
            if let (Some(s),Some(e))=(shoulders,elbows) {
                chain(s[i],e[i],0.067);
                if let Some(wrist)=model.anchor([LeftHand,RightHand][i]).map(at) {
                    chain(e[i],wrist,0.06);
                }
            }
            if let Some(k)=knees {
                chain(hips,k[i],0.107);
                if let Some((heel,_,_))=model.feet[i] {chain(k[i],at(heel),0.073);}
            }
        }
    }

    // Retract on the same eye ray so a nearby body cannot flip the grip to its far side.
    pub fn grip(&self,eye:Vec3,to:Vec3,r:f32)->Vec3 {
        let travel=to-eye;
        let length=travel.length();
        if length<=0.112 || self.0.is_empty() {return to;}
        let axis=travel/length;
        let mut stop=length;
        for &(centre,radius) in &self.0 {
            let v=centre-eye;
            let depth=v.dot(axis);
            let reach=radius+r;
            if depth<=0. || depth>length+reach {continue;}
            let distance=(v-axis*depth).length();
            if distance>=reach+0.048 {continue;}
            let front=depth-(reach*reach-distance*distance).max(0.).sqrt();
            let ease=smooth(((reach+0.048-distance)/0.048).min(1.));
            stop=stop.min(length-(length-front).max(0.)*ease);
        }
        eye+axis*stop.max(0.112)
    }

    pub fn deflect(&self,mut point:Vec3,margin:f32)->Vec3 {
        for &(centre,radius) in &self.0 {
            let away=point-centre;
            if away.length_squared()<(radius+margin).powi(2) {
                point=centre+away.try_normalize().unwrap_or(Vec3::Y)*(radius+margin);
            }
        }
        point
    }
}

impl Surface {
    pub fn from_object(object: Object) -> Option<Self> {
        match object {
            Object::Desk => Some(Self::Desk),
            Object::CoffeeTable => Some(Self::Table),
            Object::BedCabinet => Some(Self::Cabinet),
            Object::DiningTable => Some(Self::Dining),
            Object::Kitchen => Some(Self::Kitchen),
            Object::BathBridge203 => Some(Self::BathBridge203),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self { Self::Desk => "desk", Self::Table => "coffee_table", Self::Cabinet => "bed_cabinet",
            Self::Dining|Self::GuestDining(_)=>"dining_table",Self::Kitchen=>"kitchen",Self::BathBridge203=>"bath_bridge" }
    }

    pub fn remote(self) -> Vec3 {
        match self {
            Self::Desk => vec3(0.984,0.7925,-2.16),
            Self::Table => TABLE+vec3(-0.297,0.0125,0.184),
            Self::Cabinet => vec3(-2.569,1.331,2.104),
            Self::Dining|Self::GuestDining(_) => vec3(DINING.x+0.351,0.791,DINING.z-0.217),
            Self::Kitchen => vec3(-3.39,0.9405,6.815),
            Self::BathBridge203=>super::bath_bridge203::CUP,
        }
    }

    pub fn cup(self, slide: f32) -> Vec3 {
        match self {
            Self::Desk => vec3(0.45+0.29*slide,0.845-0.006*slide,-2.21),
            Self::Table => TABLE+vec3(-0.283,0.059,-0.109),
            Self::Cabinet => vec3(-2.548,1.3775,2.44),
            Self::Dining => vec3(DINING.x+0.367,0.8375,DINING.z+0.185),
            Self::GuestDining(i)=>super::guest::guest_mug_landing109(i).at+Vec3::Y*0.059,
            Self::Kitchen => vec3(-3.388,0.987,6.244),
            Self::BathBridge203=>super::bath_bridge203::CUP,
        }
    }

    pub fn facing(self, eye: Vec3, desk: Vec3) -> Vec3 {
        match self { Self::Desk => desk, Self::Table => TABLE, Self::Cabinet | Self::Kitchen => eye-Vec3::X,
            Self::BathBridge203=>super::bath_bridge203::ANCHOR,
            Self::Dining|Self::GuestDining(_)=>vec3(DINING.x,0.78,DINING.z) }
    }

    pub fn object(self) -> Object {
        match self { Self::Desk => Object::Desk, Self::Table => Object::CoffeeTable, Self::Cabinet => Object::BedCabinet,
            Self::Dining|Self::GuestDining(_)=>Object::DiningTable, Self::Kitchen=>Object::Kitchen, Self::BathBridge203=>Object::BathBridge203 }
    }
}


#[derive(Clone,Copy)]
pub(super) struct Preview109 {
    pub at:Vec3,
    _x:f32,_z:f32,_round:bool,
}

impl Room {
    pub(super) fn surface_cup239(&self,place:Surface)->Vec3 {
        if place==Surface::BathBridge203 {self.bridge_cup239()} else {place.cup(self.mug)}
    }
    fn sockets(&self) -> impl Iterator<Item=Socket> + '_ {
        // Phone footprints come first, followed by any mug held in the other hand.
        let phone=super::phone::SPOTS.into_iter().take(if self.phone.held {super::phone::SPOTS.len()} else {0})
            .map(|(object,at)|Socket{object,at,action:Action::SetPhone});
        let props=PLACES.into_iter().filter_map(move |place| {
            let (at,action)=if self.remote.held {(place.remote(),Action::SetRemote)}
                else if self.drink.held && self.drink.service.is_none() {(self.surface_cup239(place),Action::SetCup)}
                else {return None;};
            Some(Socket{object:place.object(),at,action})
        });
        let bridge=(self.bath_bridge203 && self.drink.held && self.drink.service.is_none() && super::home::zone(self.eye)=="bathroom").then_some(
            Socket{object:Object::BathBridge203,at:self.bridge_cup239(),action:Action::SetCup});
        phone.chain(bridge).chain(props)
    }

    pub(super) fn placements(&self, object:Object) -> impl Iterator<Item=Action> + '_ {
        self.sockets().filter_map(move |s|
            (s.object==object && self.eye.distance(s.at)<=self.settings.reach_m && self.socket_clear109(s)).then_some(s.action))
    }

    pub(super) fn can_place(&self, object: Object) -> bool {
        self.placements(object).next().is_some()
    }

    // Only the real socket and its support can accept placement. Keep a
    // small vertical aim envelope so the rim/handle remains an easy target.
    pub(super) fn aimed_marker(&self, hit:Option<Object>, distance:f32)->Option<(Object,Action)> {
        // Legacy 107 aim follows the actual floating chevron (0.087 m
        // above the surface), not the lower preview footprint. Preserve
        // modern occupancy and reach checks; selecting far never commits.
        if !(self.remote.held || self.drink.held || self.phone.held) || !self.pointer.looking(){return None;}
        let ray=self.rotation()*-Vec3::Z;
        let mut closest=6.6;
        let mut result=None;
        for socket in self.sockets() {
            if super::home::zone(socket.at)!=super::home::zone(self.eye) || !self.socket_clear109(socket){continue;}
            let offset=socket.base()+Vec3::Y*0.087-self.eye;
            let depth=offset.dot(ray);
            if depth<0.15 || depth>=closest { continue; }
            if hit.is_some() && hit!=Some(socket.object) && distance<depth-0.032 { continue; }
            if (offset-ray*depth).length()<(0.021+depth*0.025).min(0.135) {
                closest=depth;
                result=Some((socket.object,socket.action));
            }
        }
        result
    }

    pub(super) fn clear_grip(&self, mut to:Vec3)->Vec3 {
        for (object,centre,half) in self.volumes() {
            if matches!(object,Object::Door(_)|Object::Solid|Object::Entrance|Object::MediaUnit) {
                let delta=to-self.eye;
                let bounds=half+Vec3::splat(0.116);
                let a=(centre-bounds-self.eye)/delta;
                let b=(centre+bounds-self.eye)/delta;
                let t=a.min(b).max_element();
                if t>0. && t<1. && t<a.max(b).min_element() { to=self.eye+t*delta; }
                continue;
            }
            if Surface::from_object(object).is_none() { continue; }
            let edge=(to-centre).abs()-half;
            let near=smooth(((0.16-edge.x.max(edge.z))/0.09).clamp(0.,1.));
            let height=centre.y+half.y+0.094;
            let above=smooth(((self.eye.y-height+0.074)/0.12).clamp(0.,1.));
            to.y+=(height-to.y).max(0.)*near*above;
            if object==Object::BedCabinet {
                to.x+=(centre.x+half.x+0.097-to.x).max(0.)*near*(1.-above);
            }
        }
        to
    }

    pub(super) fn loose_blocks_placement109(&self,at:Vec3,foot:super::free_placement::Foot,skip:Option<Object>)->bool{
        use super::free_placement::overlap;
        let blockers=self.kitchen.galley.loose_volumes()
            .chain(self.kitchen.beverages.volumes(self.kitchen.doors[1]));
        if blockers.into_iter().any(|(obj,p,h)|Some(obj)!=skip && overlap(at,foot,p,h)){return true;}
        let (p,h)=self.phone.hit_box();
        if !self.phone.held && skip!=Some(Object::Phone) && overlap(at,foot,p,h){return true;}
        if !self.remote.held && skip!=Some(Object::Remote)
            && overlap(at,foot,self.remote.home(),vec3(0.105,0.028,0.090)){return true;}
        if !self.drink.held && skip!=Some(Object::Mug)
            && overlap(at,foot,self.surface_cup239(self.drink.place),vec3(0.105,0.078,0.090)){return true;}
        false
    }

    fn socket_foot109(socket:Socket)->super::free_placement::Foot{
        use super::free_placement::Foot;
        match socket.action {
            Action::SetPhone=>Foot{radius:0.078,height:0.025},
            Action::SetRemote=>Foot{radius:0.082,height:0.030},
            _=>Foot{radius:0.061,height:0.105},
        }
    }

    fn socket_clear109(&self,s:Socket)->bool{
        !self.apartment.reserved(s.object) && !self.loose_blocks_placement109(s.base(),Self::socket_foot109(s),None)
    }

    pub(super) fn socket_commit109(&self,obj:Object,action:Action)->bool{
        self.sockets().any(|s|s.object==obj && s.action==action && self.socket_clear109(s))
    }

    // Ordinary interaction uses exactly the socket under the eye ray. A phone
    // and mug can share one table while still selecting different addresses.
    pub(super) fn pointed_socket_action109(&self,obj:Object,hit:Option<Object>,distance:f32)->Option<Action>{
        self.aimed_marker(hit,distance).filter(|&(o,_)|o==obj).map(|(_,a)|a)
    }

    pub(super) fn placement_preview109(&self,obj:Object,action:Action,hit:Option<Object>,distance:f32)->Option<Preview109>{
        use Action::*;
        if self.motion.is_some() || self.wheel.is_some() || self.panel_open(){return None;}
        let round=|at,r:f32|Preview109{at,_x:r,_z:r,_round:true};
        match (obj,action){
            (Object::FreePlacement,SetCup|PutMeal)=>{
                let held=self.free_hand()?;
                let p=self.free_aim(hit,distance,held)?;
                let foot=match held{
                    super::free_placement::Held::Drink(i)=>self.kitchen.beverages.foot(i),
                    super::free_placement::Held::Dish(_)=>held.foot(),
                };
                Some(round(p.at,foot.radius))
            }
            (Object::BeverageSpot(i),SetCup)=>{
                let held=self.kitchen.beverages.held?;
                Some(round(self.beverage_base109(i)?,self.kitchen.beverages.foot(held).radius))
            }
            (Object::StockLanding,Inspect)=>self.stock_board_preview109().map(|(p,r)|round(p,r)),
            (Object::Microwave(0),PutMeal)=>None, // The physical door opening is already the affordance.
            (_,PutMeal)=>self.meal_preview109(obj).map(|(p,r)|round(p,r)),
            (_,SetPhone|SetRemote|SetCup)=>{
                let s=self.sockets().find(|s|s.object==obj && s.action==action && self.socket_clear109(*s))?;
                Some(match action {
                    SetPhone if obj==Object::MediaUnit=>Preview109{at:s.base(),_x:0.077,_z:0.038,_round:false},
                    SetPhone=>Preview109{at:s.base(),_x:0.038,_z:0.077,_round:false},
                    SetRemote if obj==Object::BedCabinet=>Preview109{at:s.base(),_x:0.079,_z:0.037,_round:false},
                    SetRemote=>Preview109{at:s.base(),_x:0.037,_z:0.079,_round:false},
                    _=>round(s.base(),0.061),
                })
            }
            _=>None,
        }
    }

    fn placement_highlights_enabled111(&self)->bool{
        self.show_interaction_hints && self.motion.is_none() && self.wheel.is_none()
            && self.airtime==0. && self.flight.is_none() && self.pointer.looking()
            && !self.panel_open() && !self.remote.inspecting() && self.phone.focus<=0.
            && !self.drag109_moving() && !self.interactions.reserved()
    }

    // Restore the 107 surface-decal ABI, including full same-room preview.
    // Keep every original slot index (phone/crosswise orientation is encoded
    // by index in the existing shader). An occupied socket leaves a zero.
    pub(super) fn landings(&self)->[[f32;4];LANDINGS]{
        let mut slots=[[0.;4];LANDINGS];
        if !self.placement_highlights_enabled111() || !(self.phone.held||self.remote.held||self.drink.held){
            return slots;
        }
        let (hit,depth)=self.aim(true);
        let aimed=self.aimed_marker(hit,depth);
        for (slot,socket) in slots.iter_mut().zip(self.sockets()) {
            let intensity=self.socket_marker_opacity111(socket,hit,aimed);
            if intensity>0.01{*slot=socket.base().extend(intensity).to_array();}
        }
        slots
    }

    fn socket_marker_opacity111(&self,socket:Socket,hit:Option<Object>,aimed:Option<(Object,Action)>)->f32{
        if super::home::zone(socket.at)!=super::home::zone(self.eye) || !self.socket_clear109(socket){return 0.;}
        let distance=self.eye.distance(socket.at);
        if distance<=self.settings.reach_m{
            if aimed.map_or(hit==Some(socket.object),|pair|pair==(socket.object,socket.action)){1.}else{0.72}
        }else{0.48*smooth(((6.6-distance)/1.8).clamp(0.,1.))}
    }

    // The same aim/obstruction geometry used by gameplay. Only points whose
    // adjacent physical support is the terminal hit may tolerate its proxy.
    pub(super) fn destination_visible120(&self,at:Vec3,support:Object)->bool {
        let delta=at-self.eye;
        let length=delta.length();
        if !length.is_finite() || !(0.085..=6.6).contains(&length){return false;}
        let (hit,depth)=self.aim_along(self.eye,delta/length,true,length+0.015);
        hit.is_none() || depth+(if hit==Some(support){0.095}else{0.033})>=length
    }

    fn carried_markers111(&self,hit:Option<Object>,depth:f32)->Vec<(Object,Object,Vec3,f32)>{
        use Object::*;
        let target=self.target_from_aim(hit,depth);
        let mut result=Vec::new();
        let zone=super::home::zone(self.eye);
        let mut marker=|object:Object,support:Object,at:Vec3,valid:bool,ready:bool|{
            // A distant preview is an orientation aid, never a promise that
            // E commits from there. Support geometry and occupancy stay real.
            let d=self.eye.distance(at);
            if valid && d<6.6 && super::home::zone(at)==zone{
                let a=if ready && d<=self.settings.reach_m{if target==Some(object){1.}else{0.72}}
                    else{0.48*smooth(((6.6-d)/1.8).clamp(0.,1.))};
                if a>0.01{result.push((object,support,at,a));}
            }
        };
        if let Some(h)=self.free_hand(){
            let precise=if target==Some(FreePlacement){self.free_aim(hit,depth,h)}else{None};
            if let Some(p)=precise{marker(FreePlacement,p.surface,p.at,true,true);}
            for p in self.free_destinations120(h).into_iter().flatten(){
                if precise.is_some_and(|q|q.at.distance_squared(p.at)<0.25*0.25){continue;}
                marker(FreePlacement,p.surface,p.at,true,self.eye.distance(p.at)<self.settings.reach_m-0.035);
            }
            if matches!(h,super::free_placement::Held::Drink(_)){
                // These are the actual named socket table, not invented
                // throw spots. Carry/free labels and commits are unchanged.
                for i in (0..super::beverages::named_bases().count())
                    .chain([super::beverages::RACK_HOME108,super::beverages::GLASS_HOME108]){
                    if let Some((at,support,ready))=self.beverage_destination120(i){
                        marker(BeverageSpot(i),support,at,true,ready);
                    }
                }
                let glass=Beverage(super::beverages::MIXED);
                if let Some(at)=self.drink_prompt_anchor108(glass){
                    marker(glass,glass,at-Vec3::Y*0.055,self.beverage_choices(super::beverages::MIXED).contains(&Action::On),true);
                }
            }else{
                for obj in [Soup,Plate,Snack,Station(super::galley::TABLE),Microwave(0)]{
                    if self.may_put_meal(obj){
                        if let Some((at,_))=self.meal_preview109(obj){marker(obj,obj,at,true,true);}
                        else if obj==Microwave(0){marker(obj,obj,super::microwave::DISH-Vec3::Y*0.046,true,true);}
                    }
                }
            }
        }
        if let Some(id)=self.kitchen.stock.held{
            if let Some((at,_))=self.stock_board_preview109(){marker(StockLanding,StockLanding,at,true,true);}
            if let Some(at)=self.stock_prompt_anchor108(StockFood(id)){
                marker(StockFood(id),StockFood(id),at-Vec3::Y*0.055,self.stock_choices(StockFood(id)).contains(&Action::Inspect),true);
            }
        }
        if let Some(i)=self.kitchen.beverages.flavor_hand{
            if let Some((at,ready))=self.flavor_destination120(i){
                marker(BarFlavor(i),if i==0{Fridge(0)}else{Kitchen},at,true,ready);
            }
            if let Some((at,ready))=self.flavor_glass_destination120(){
                marker(Beverage(super::beverages::MIXED),Kitchen,at,true,ready);
            }
        }
        if self.water.held.is_some(){
            marker(Bath,Bath,super::rest::TUB+Vec3::Y*0.55,true,self.around_bath());
        }
        if self.kitchen.carrying(){
            // Vegetable preparation's separate tray is not a free-placement
            // dish; indicate returning it or setting it at its actual board.
            for (obj,at) in [(FridgeFood,super::kitchen::PRODUCE-Vec3::Y*0.030),(Prep,super::kitchen::BOARD)]{
                marker(obj,obj,at,self.available(obj).iter().any(|a| matches!(a,Action::Inspect|Action::PutMeal)),true);
            }
        }
        result
    }

    pub(super) fn footprints124(&self)->Footprints124{
        use Object::*;
        let mut result=Footprints124::default();
        if !self.placement_highlights_enabled111() || (self.free_hand().is_none()
            && self.kitchen.stock.held.is_none() && !self.kitchen.carrying()){return result;}
        let (hit,depth)=self.aim(true);
        // Named placement and prospective free areas share the actual
        // validity/occupancy tests already used by the pin and action.
        for (obj,support,mut at,alpha) in self.carried_markers111(hit,depth){
            let (rx,rz,rounded,min_visual)=match obj{
                FreePlacement|BeverageSpot(_)=>{
                    let Some(h)=self.free_hand() else{continue;};
                    let radius=match h{
                        super::free_placement::Held::Drink(i)=>self.kitchen.beverages.foot(i).radius,
                        super::free_placement::Held::Dish(_)=>h.foot().radius,
                    };
                    // A small can needs a legible target, but the mark must
                    // not overrun the narrow fridge pocket or niche shelf.
                    let constrained=matches!(obj,BeverageSpot(9|10|super::beverages::RACK_HOME108));
                    (radius,radius,false,if constrained{0.}else{0.058})
                }
                Soup|Plate|Snack|Station(super::galley::TABLE)|Microwave(0)=>{
                    let Some(m)=self.kitchen.galley.held_meal else{continue;};
                    let r=m.foot().radius;
                    (r,r,false,0.)
                }
                StockLanding|StockFood(_)=>{
                    let Some((x,z,half_y,round))=self.stock_dimensions124() else{continue;};
                    if let StockFood(i)=obj{
                        let Some(center)=self.stock_prompt_anchor108(StockFood(i)) else{continue;};
                        at=center-Vec3::Y*half_y;
                    }
                    (x,z,!round,if obj==StockLanding{0.054}else{0.})
                }
                FridgeFood|Prep if self.kitchen.carrying()=>(0.082,0.105,true,0.),
                // Garnish/mixer/pet handoffs are actions, not surface placement.
                _=>continue,
            };
            if !self.destination_visible120(at+Vec3::Y*0.025,support){continue;}
            let pos=result.count as usize;
            if pos>=EXTRA_DECALS124{break;}
            result.rows[pos*2]=at.extend(alpha).to_array();
            // The placement itself uses LAND (965 mm); the board's visible
            // top is the four coplanar plank panels at 954 mm.
            let board_visual=matches!(obj,StockLanding|Prep);
            let rack181=matches!(obj,BeverageSpot(super::beverages::RACK_HOME108)) &&
                (!cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() ||
                 std::env::var_os("OPENANI_QA_NO_DRINK_RACK181").is_none());
            let receiver=if board_visual{1.}else if rack181{2.}else{0.};
            result.rows[pos*2+1]=[rx.max(min_visual),rz.max(min_visual),if rounded{1.}else{0.},receiver];
            result.count+=1;
        }
        result
    }

    pub(super) fn placement_hud(&self,p:&egui::Painter,rect:Rect,matrix:Mat4){
        if !self.placement_highlights_enabled111(){return;}
        let generic=self.phone.held||self.remote.held||self.drink.held;
        if !generic && self.free_hand().is_none() && self.kitchen.stock.held.is_none()
            && self.kitchen.beverages.flavor_hand.is_none() && !self.kitchen.carrying() && self.water.held.is_none(){return;}
        let (hit,depth)=self.aim(true);
        let extras=self.carried_markers111(hit,depth);
        let fixtures=self.landings().into_iter().zip(self.sockets()).map(|([x,y,z,a],s)|(s.object,s.object,vec3(x,y,z),a));
        for (_obj,support,at,alpha) in fixtures.chain(extras){
            if alpha<=0.01{continue;}
            let pin=at+Vec3::Y*(0.087+0.008*(self.clock*3.6).sin());
            let clip=matrix*pin.extend(1.);
            if !clip.is_finite() || clip.w<0.15 || clip.x.abs()>clip.w
                || clip.y.abs()>clip.w || clip.z.abs()>clip.w{continue;}
            if !self.destination_visible120(pin,support){continue;}
            let pos=rect.center()+vec2(clip.x*rect.width(),-clip.y*rect.height())*(0.5/clip.w);
            let near=alpha>0.5;
            let r=if near{9.}else{6.5};
            let (back,bright,muted)=super::wheel::placement_tints122(p);let ink=if near{bright}else{muted};
            let ink=ink.gamma_multiply((alpha*1.95).min(1.));
            p.circle_filled(pos,r+2.,back.gamma_multiply((alpha*1.75).min(0.94)));
            p.circle_stroke(pos,r,Stroke::new(1.1,ink));
            let arrow=|x:f32,y:f32|pos+vec2(x,y)*r;
            for x in [-0.46,0.46]{p.line_segment([arrow(x,-0.13),arrow(0.,0.31)],Stroke::new(1.7,ink));}
            if !near && self.show_interaction_keys && pos.distance(rect.center())<60.{
                let text=if super::russian(){"Подойди ближе"}else{"Move closer"};
                let at=pos-vec2(0.,25.);
                let _=super::wheel::command_strip121(p,rect,at,text,13.,132.,34.,(alpha*2.).min(1.));
                
            }
        }
    }

    #[cfg(feature="room-dev")]
    pub(super) fn placement_preview_mode111(&mut self,value:&str){
        match value {
            "remote"=>self.remote.held=true,
            "can"=>{
                super::beverages::qa::view(self,"drink-held119-closed");
                self.drink.held=false;
            },
            "bottle"=>{
                super::beverages::qa::view(self,"drink-closed:7");
                self.kitchen.doors=[0.;2];self.drink.held=false;
            },
            "dish"=>{
                self.kitchen.galley.held_meal=Some(super::dinner::Meal::Soup);
                self.kitchen.phase=super::kitchen::Phase::Served;
            },
            "mug"=>self.drink.held=true,
            "mug-wheel"=>{self.drink.held=true;self.wheel=Some(Object::Mug);},
            "phone"=>self.phone.held=true,
            "package"=>{self.kitchen.stock.held=Some(8);self.kitchen.doors[1]=1.;}
            _=>{}
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify_markers111(){
    use super::{dinner::Meal,free_placement::Landing};
    let mut r=Room::default();
    r.eye=vec3(0.3,1.58,-1.51);
    r.remote.held=true;
    assert!(r.landings().iter().any(|p|p[3]>0.),"held remote shows a real support");
    assert_eq!(r.footprints124().count,0,"legacy shader alone for remote");
    let mut can=Room::default();
    can.eye=vec3(-0.99,1.58,-1.37);
    super::beverages::qa::view(&mut can,"drink-held119-closed");
    let desk=vec3(-0.986,0.780,-2.100);
    // Neutral aim: decals must exist before the interaction ray selects one.
    can.pitch=0.;
    let decal=can.footprints124();
    let i=(0..decal.count as usize).find(|&i|Vec3::from_slice(&decal.rows[i*2][..3]).distance(desk)<0.01)
        .expect("held Red Bull uploads its actual named PC desk decal before aim");
    assert!(decal.rows[i*2][3]>=0.48 && decal.rows[i*2+1][0]>=0.057);
    assert!(can.landings().iter().all(|p|p[3]==0.),"old slot ABI not reused");
    for id in 0..super::beverages::COUNT {
        let mut drink=Room::default();drink.eye=vec3(-0.99,1.58,-1.37);drink.pitch=0.;
        super::beverages::qa::view(&mut drink,&format!("drink-closed:{id}"));drink.kitchen.doors=[0.;2];
        let d=drink.footprints124();
        assert!((0..d.count as usize).any(|i|Vec3::from_slice(&d.rows[i*2][..3]).distance(desk)<0.01&&d.rows[i*2+1][0]>=0.057),"drink {id} must show its real desk mark before aim");
    }
    eprintln!("FOOTPRINT_ALL_DRINKS123_OK all 14 can/bottle IDs share real PC desk mark");
    can.show_interaction_hints=false;
    assert_eq!(can.footprints124().count,0);
    eprintln!("FOOTPRINT124_OK actual desk destination, neutral aim, material decal width and visibility toggle");
    r.remote.held=false;r.drink.held=true;
    assert!(r.landings().iter().any(|p|p[3]>0.),"held mug shows a real support");
    r.drink.held=false;r.phone.held=true;
    let markers=r.landings();
    assert!(markers[..super::phone::SPOTS.len()].iter().any(|p|p[3]>0.),"phone keep its first indexed slots");
    r.show_interaction_hints=false;
    assert!(r.landings().iter().all(|p|p[3]==0.));
    r.show_interaction_hints=true;
    r.eye=vec3(-1.05,1.58,6.7);
    let (support,at)=super::phone::SPOTS[3];
    r.kitchen.galley.free_meals[Meal::Soup.code() as usize]=Some(
        Landing{surface:support,at:at-Vec3::Y*super::phone::BASE});
    assert_eq!(r.landings()[3][3],0.,"occupied socket cannot advertise placement");
    r.phone.held=false;
    r.kitchen.stock.held=Some(8);
    r.eye=vec3(-2.56,1.58,6.55);
    assert!(r.carried_markers111(None,r.settings.reach_m).iter().any(|p|p.0==Object::StockLanding),
        "held parcel marks the actual prep board");
    // Same fixture entry retains the old remote/mug/phone tests, then
    // verifies off-aim previews are advisory, not interaction privilege.
    let mut far=Room::default();
    far.eye=vec3(0.55,1.58,6.30);
    far.kitchen.beverages.held=Some(0);
    assert!(far.carried_markers111(None,f32::INFINITY).iter().any(|m|
        m.0==Object::BeverageSpot(0) && m.3>0. && m.3<0.5),"far counter drink affordance");
    assert!(far.beverage_spot_choices(0).is_empty(),"far ghost must never let E place");
    assert!(far.beverage_destination120(super::beverages::RACK_HOME108).is_none(),"closed rack hidden");

    far.kitchen.beverages.held=None;
    far.kitchen.stock.held=Some(4); // ice cream, actual lower freezer drawer
    let stock=Object::StockFood(4);
    assert!(far.carried_markers111(None,f32::INFINITY).iter().any(|m|
        m.0==Object::StockLanding && m.3<0.5),"off-aim distant stock board");
    assert!(!far.carried_markers111(None,f32::INFINITY).iter().any(|m|m.0==stock),"closed freezer return hidden");
    far.kitchen.doors[0]=1.;far.kitchen.stock.slide[0]=1.;
    assert!(far.carried_markers111(None,f32::INFINITY).iter().any(|m|m.0==stock && m.3<0.5),"open freezer return");
    far.kitchen.stock.held=None;

    far.kitchen.beverages.flavor_hand=Some(0);
    assert!(far.flavor_destination120(0).is_none(),"ice drawer not opened just because door is open");
    far.kitchen.stock.slide[0]=0.;far.kitchen.stock.slide[1]=1.;
    assert!(far.flavor_destination120(0).is_some_and(|(_,ready)|!ready),"distant open ice drawer, not ready");
    assert!(far.flavor_glass_destination120().is_some_and(|(_,ready)|!ready),"distant real garnish glass");
    far.kitchen.beverages.flavor_hand=None;

    far.kitchen.galley.held_meal=Some(Meal::Soup);
    let serving=Object::Station(super::galley::TABLE);
    assert!(far.carried_markers111(None,f32::INFINITY).iter().any(|m|m.0==serving && m.3<0.5),"distant meal support");
    far.eye=super::furniture::dining_at(-2.52,1.58,6.75);
    let h=super::free_placement::Held::Dish(Meal::Soup);
    let free=far.free_destinations120(h);
    assert!(free.into_iter().flatten().any(|p|p.surface==Object::DiningTable
        && far.free_clear(p,h.foot())),"off-aim free tabletop footprint");
    // Same previously verified doorway obstruction as INTERACTION108.
    far.eye=vec3(0.,1.58,3.68);
    assert!(!far.destination_visible120(vec3(0.,1.11,2.71),Object::Light(0)));
    eprintln!("DESTINATIONS120_OK distant drink and dish; stock board/freezer; ice/glass; closed and obstructed destinations rejected");
    eprintln!("PLACEMENT111_MARKERS_OK remote, mug, phone, package, hidden and occupied cases");
}

