use super::{russian,smooth,vec3,Action,Object,Room,Vec3};


// Paired with the baked static translation in Kitchen86. Dynamic meshes stay canonical.
pub(super) const FRIDGE_SHIFT_Z:f32=-0.350;
pub(super) const COUNTER_START:f32=4.310;
pub(super) const COUNTER_FAR:f32=8.402;
pub(super) const fn fridge(p:Vec3)->Vec3{vec3(p.x,p.y,p.z+FRIDGE_SHIFT_Z)}
pub(super) const FRIDGE_BODY:Vec3=fridge(vec3(-3.555,1.035,4.217));
const HINGE_AUTHORED:Vec3=vec3(-3.155,0.,3.825);
pub(super) const HINGE:Vec3=fridge(HINGE_AUTHORED);
#[cfg(feature="room-dev")]
pub(super) const ROOM_FRIDGE_PROBE:Vec3=fridge(vec3(-2.18,1.58,4.48));
pub(super) const CONTROL:Vec3=vec3(-3.387,0.951,7.447);
pub(super) const POT:Vec3=vec3(-3.63,1.10,7.591);
pub(super) const PRODUCE:Vec3=fridge(vec3(-3.355,1.155,4.22));
pub(super) const BOARD:Vec3=vec3(-3.49,0.96,6.58);
pub(super) const BOWL:Vec3=vec3(-3.401,0.976,7.92);
pub(super) const CUTS:u8=6;
pub(super) const PAN:Vec3=vec3(-3.63,0.99,7.30);
pub(super) const PLATE:Vec3=vec3(-3.46,0.965,6.20);
#[derive(Default)]
pub(super) struct Fry {
    pub pancake:bool,
    pub cooking:bool,
    pub time:f32,
    pub flipped:bool,
    pub plated:bool,
}
impl Fry{
    fn turn(&self)->bool{self.pancake && !self.flipped && self.time>=4.}
    fn done(&self)->bool{self.cooking && self.time>=if self.pancake{8.}else{6.}}
    pub fn pose(&self)->[f32;4]{
        [if self.cooking{if self.pancake{2.}else{1.}}else{0.},self.time,self.flipped as u8 as f32,self.plated as u8 as f32]
    }
}
const OPEN_ARC:f32=1.78;
fn mix115(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}

#[derive(Clone,Copy,Default,PartialEq,Eq,Debug)]
pub(super) enum Phase { #[default] Empty, Carried, Loaded, Ready, Served, Board }

#[derive(Default)]
pub(super) struct Kitchen {
    pub(super) session:Option<super::prep101::Session>,
    pub(super) quick:bool,
    pub(super) infusions:u8,
    pub(super) tea_strength:Option<f32>,
    pub(super) tea_camera:Option<(Vec3,f32)>,
    pub(super) served_strength:f32,
    pub(super) toast_level:u8,
    // Pending choices belong to these vegetables, not the pizza or its drawers.
    pub(super) soup_season:u8,
    pub doors:[f32;2],
    pub(super) cold_fog:super::kitchen_cold88::Fog,
    pub shopping_note:u8,
    pub cabinets:super::kitchen_cabinets::Cabinets,
    pub beverages:super::beverages::Drinks,
    pub microwave:super::microwave::Microwave,
    pub stock:super::fridge_stock::Stock,
    pub phase:Phase,
    pub(super) heat_effects:super::kitchen_heat88::Heat,
    pub powered:bool,
    pub heat:f32,
    pub galley:super::galley::Galley,
    pub fry:Fry,
    pub(super) hobs:super::cookflow91::Hobs,
    pub music_used:bool,
    pub blend:usize,
    pub brew:f32,
    pub(super) brew_total:f32,
    pub cups:[bool;2],
    pub cuts:u8,
    pub stroke:f32,
    pub bites:u8,
    elapsed:f32,
    pub(super) lid:f32,
    stir_phase115:f32,
    stir_speed115:f32,
    flip_visual115:f32,
    utensil_kind115:u8,
    utensil_travel115:f32,
    #[cfg(feature="room-dev")]
    freeze_pan116:bool,
}
pub(super) fn moved(p:Vec3,f:f32)->Vec3 {
    // All input door coordinates are original local authored coordinates.
    let q=p-HINGE_AUTHORED;
    let (s,c)=(OPEN_ARC*f).sin_cos();
    HINGE+vec3(c*q.x+s*q.z,q.y,-s*q.x+c*q.z)
}
pub(super) fn tea_point(i:usize)->Vec3{
    match i{
        0..=2=>vec3(-3.586,2.109,6.17+0.256*i as f32),
        3=>vec3(-3.531,1.01,6.983),
        _=>vec3(-3.394,0.98,if i==4{6.927}else{7.04}),
    }
}
impl Kitchen {
    pub fn carrying(&self)->bool{self.phase==Phase::Carried}
    pub(super) fn recipe_soup_elapsed(&self)->f32{self.elapsed}
    pub fn grip(&self,i:usize)->Vec3{
        moved(vec3(-2.977,if i==0{0.579}else{1.184},4.522),self.doors[i])
    }
    pub fn volumes(&self)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_ {
        let body=(Object::Solid,FRIDGE_BODY,vec3(0.37,1.02,0.423));
        let controls=(Object::Stove,vec3(-3.54,0.978,7.447),vec3(0.255,0.043,0.081));
        let pot=(Object::Stove,POT,vec3(0.103,0.092,0.099));
        let produce=(Object::FridgeFood,PRODUCE,vec3(0.076,0.045,0.109));
        [body,controls,pot].into_iter().chain(self.galley.volumes()).chain(self.cabinets.volumes())
                .chain((!self.galley.snack_placed()).then_some((Object::Snack,super::snacks::GRIP_POINT,vec3(0.091,0.060,0.084))))
        .chain(super::appliances::Tool::volumes())
        .chain(self.beverages.volumes(self.doors[1])).chain(self.microwave.volumes())
        .chain((!self.carrying()).then_some((Object::Pan,PAN,vec3(0.126,0.055,0.122))))
        .chain((self.fry.plated && self.galley.meal!=2 && self.galley.free_meals[2].is_none()).then_some((Object::Plate,PLATE,vec3(0.128,0.05,0.128))))
        .chain((0..6).map(|i|(Object::Tea(i),tea_point(i),match i{
            0..=2=>vec3(0.029,0.099,0.102),3=>vec3(0.078,0.07,0.12),_=>vec3(0.05,0.041,0.05)
        })))
        .chain((self.phase==Phase::Board || self.carrying() && self.cuts==0).then_some((Object::Prep,BOARD,vec3(0.154,0.058,0.215))))
        .chain((self.phase==Phase::Served && self.galley.meal!=1 && self.galley.free_meals[1].is_none() && !self.microwave.loaded()).then_some((Object::Soup,BOWL,vec3(0.108,0.055,0.108)))).into_iter().chain(
            (self.doors[1]>0.66 && matches!(self.phase,Phase::Empty|Phase::Carried)).then_some(produce)
        ).chain((0..2).flat_map(move|i|{
            let grip=self.grip(i);
            let (y,h)=if i==0{(0.443,0.342)}else{(1.414,0.615)};
            let (s,c)=(OPEN_ARC*self.doors[i]).sin_cos();
            let half=vec3(0.077*c.abs()+0.075*s.abs(),h,0.077*s.abs()+0.075*c.abs());
            (0..6).map(move|j|(Object::Fridge(i),moved(vec3(-3.092,y,3.868+0.139*j as f32),self.doors[i]),half))
                .chain([(Object::Fridge(i),grip,vec3(0.048,0.164,0.048))])
        }))
    }
    pub fn clear_swing(&self,i:usize,eye:Vec3,open:bool)->bool {
        let from=self.doors[i];let to=if open{1.}else{0.};
        (0..=16).all(|j|{
            let t=from+(to-from)*j as f32/16.;
            let a=moved(vec3(-3.08,eye.y,3.825),t);
            let b=moved(vec3(-3.08,eye.y,4.632),t);
            let d=b-a;let k=((eye-a).dot(d)/d.length_squared()).clamp(0.,1.);
            (eye-a-d*k).length_squared()>0.238*0.238
        })
    }
    pub fn choices(&self,obj:Object)->Vec<Action> {
        use Action::*;
        match obj {
            Object::Pan if !self.carrying() && !self.fry.cooking=>vec![Inspect,On],
            Object::Pan if !self.carrying() && !self.fry.plated && (self.fry.turn() || self.fry.done())=>vec![Inspect],
            Object::Station(i)=>self.station_actions(i),
            Object::Plate if self.fry.plated && !self.carrying() && self.galley.meal!=2=>if self.galley.meal==0{vec![Inspect,On,TakeMeal]}else{vec![Inspect,TakeMeal]},
            Object::Tea(i) if !self.carrying() && self.brew==0. && match i{
                0..=3=>!self.cups.contains(&true),4..=5=>self.cups[i-4],_=>false
            }=>vec![Inspect],
            Object::Fridge(i)=>vec![if self.doors[i]>0.5{Close}else{Open}],
            Object::FridgeFood if self.doors[1]>0.66 && matches!(self.phase,Phase::Empty|Phase::Carried)=>vec![Inspect],
            Object::Prep if self.carrying() && self.cuts==0 || self.phase==Phase::Board && self.stroke==0.=>vec![Inspect],
            Object::Soup if self.phase==Phase::Served && self.galley.meal!=1 && self.galley.free_meals[1].is_none() && !self.microwave.loaded()=>if self.galley.meal==0{vec![Inspect,On,TakeMeal]}else{vec![Inspect,TakeMeal]},
            Object::Stove if self.galley.help=>vec![Off],
            Object::Stove if matches!(self.phase,Phase::Carried|Phase::Ready)=>vec![Inspect],
            Object::Stove if self.powered=>vec![Off],
            Object::Stove if self.phase==Phase::Loaded=>vec![On],
            _=>vec![],
        }
    }
    pub fn chop(&mut self)->bool{
        if self.phase!=Phase::Board || self.stroke>0. || self.cuts>=CUTS{return false;}
        self.stroke=1.;
        true
    }
    pub fn prep(&self)->[f32;4]{
        let cut_z=|i:u8| 0.10-0.10*(i/2) as f32+if i%2==0{0.012}else{-0.012};
        // Move to the next cut only after lifting. Keep the blade in that
        // plane during the downstroke and make contact before slices settle.
        let prev=cut_z(self.cuts.saturating_sub(1).min(CUTS-1));
        let next=cut_z(self.cuts.min(CUTS-1));
        let active=self.phase==Phase::Board && self.stroke>0.;
        let t=if active{1.-self.stroke}else{0.};
        let travel=if active{smooth(((t-0.18)/0.30).clamp(0.,1.))}else{0.};
        let z=prev+(next-prev)*travel;
        let lift=0.072*(smooth((t/0.28).clamp(0.,1.))-smooth(((t-0.47)/0.45).clamp(0.,1.)));
        [self.cuts as f32,z,lift,if active{self.stroke}else{self.bites as f32}]
    }
    pub(super) fn stir_soup115(&mut self,angle:f32){
        if self.phase==Phase::Loaded && angle.is_finite(){
            self.stir_phase115=angle;self.stir_speed115=1.;
        }
    }
    /// (tool ID, rigid authored-world transform, grip position, grip rotation, travel)
    pub(super) fn utensil_motion115(&self)->Option<(u8,super::Mat4,Vec3,super::Quat,f32)>{
        use super::{Mat4,Quat};
        use std::f32::consts::{FRAC_PI_2,PI};
        let id=self.utensil_kind115;
        let amount=smooth(self.utensil_travel115);
        if id==0 || amount<0.001{return None;}
        let z=if id==1{6.602}else{6.753};
        let grip=vec3(-3.811,1.365,z);
        let head=if id==1{vec3(-3.805,1.175,z)}else{vec3(-3.797,1.170,z)};
        let (site,orientation)=if id==1{
            let a=self.stir_phase115;
            let r=mix115(0.018,0.041,self.stir_speed115);
            let tip=vec3(-3.63+r*a.cos(),1.058,7.665+r*a.sin());
            (tip,Quat::from_rotation_y(-a+FRAC_PI_2)*Quat::from_rotation_z(-0.54))
        }else{
            // Enter from the near-right rim rather than behind the pan's
            // handle. Keep the palm above the hob and skim the blade below
            // the pancake, then lift along the initial part of its flip.
            let ready=smooth(((self.utensil_travel115-0.70)/0.30).clamp(0.,1.));
            let slide=ready*smooth(((self.flip_visual115-0.02)/0.10).clamp(0.,1.));
            let turn=smooth(((self.flip_visual115-0.16)/0.84).clamp(0.,1.));
            let follow=(PI*turn).sin().max(0.)*(1.-smooth(((turn-0.28)/0.66).clamp(0.,1.)));
            // The pan floor is ~.959 and the flat pancake begins at .962.
            // First clear the near rim, then enter below the pre-lifted edge.
            let tip=vec3(mix115(-3.534,-3.617,slide),0.9652+0.029*(1.-slide)+0.055*follow,mix115(7.239,7.306,slide));
            let orientation=Quat::from_rotation_y(0.62)*
                Quat::from_rotation_z(-FRAC_PI_2+0.21+0.11*follow)*Quat::from_rotation_y(PI);
            (tip,orientation)
        };
        let target_grip=site-orientation*(head-grip);
        let grip_site=grip.lerp(target_grip,amount)
            +vec3(0.106,0.045,0.)*(PI*amount).sin().max(0.);
        let rotation=Quat::IDENTITY.slerp(orientation,amount);
        let matrix=Mat4::from_rotation_translation(rotation,grip_site-rotation*grip);
        Some((id,matrix,grip_site,rotation,amount))
    }
    pub(super) fn prep_pose115(&self)->[f32;4]{
        if matches!(self.phase,Phase::Loaded|Phase::Ready){
            [(self.elapsed/14.).clamp(0.,1.),self.stir_phase115,self.stir_speed115,0.]
        }else{self.prep()}
    }
    #[cfg(feature="room-dev")]
    pub(super) fn freeze_pan_contact116(&mut self,progress:f32){
        self.freeze_pan116=true;
        self.utensil_kind115=2;
        self.utensil_travel115=1.;
        self.flip_visual115=progress;
    }
    pub(super) fn fry_pose115(&self)->[f32;4]{
        let mut pose=self.fry.pose();
        if self.fry.flipped{pose[2]=1.+self.flip_visual115;}
        pose
    }
    pub(super) fn start_tea_heat(&mut self){
        if self.galley.kettle==0.{self.galley.kettle=0.01;}
    }
    pub fn step(&mut self,dt:f32)->bool {
        let dt=dt.max(0.);
        let reserve=self.tea_strength.is_some() || self.session.is_some_and(|s|s.reserve_hot_water());
        self.galley.step(dt,reserve);
        if let Some(s)=&mut self.session{s.tick_tea(dt,self.galley.kettle>=4.);}
        self.cold_fog.step(self.doors[0],dt);
        self.beverages.step_cold(dt);
        self.hobs.step(dt);
        if self.stir_speed115>0.{
            self.stir_phase115+=dt*2.6*self.stir_speed115;
            self.stir_speed115=(self.stir_speed115-dt*1.8).max(0.);
        }
        #[cfg(feature="room-dev")]
        let hand_dt=if self.freeze_pan116{0.}else{dt};
        #[cfg(not(feature="room-dev"))]
        let hand_dt=dt;
        let stir=self.phase==Phase::Loaded && self.session.is_some_and(|s|s.stirring115());
        let flip=self.fry.cooking && self.fry.pancake && !self.fry.plated &&
            (self.session.is_some_and(|s|s.flipping115()) || self.fry.flipped && self.flip_visual115<1.);
        let request=if stir{1}else if flip{2}else{0};
        if self.utensil_travel115<=0.001{self.utensil_kind115=request;}
        if request!=0 && request==self.utensil_kind115{
            self.utensil_travel115=(self.utensil_travel115+hand_dt*3.3).min(1.);
        }else{
            self.utensil_travel115=(self.utensil_travel115-hand_dt*2.8).max(0.);
        }
        if self.fry.flipped && (self.utensil_kind115==2 && self.utensil_travel115>=0.98 || self.flip_visual115>=1.){
            self.flip_visual115=(self.flip_visual115+hand_dt/0.65).min(1.);
        }
        let f=&mut self.fry;
        if f.cooking && !f.done() && !f.turn(){
            let limit=if !f.pancake{6.}else if f.flipped{8.}else{4.};
            f.time=(f.time+dt*super::cookflow91::Hobs::energy(self.hobs.pan)).min(limit);
            if f.done(){self.hobs.pan=0;}
        }
        if self.brew>0.{
            let before=self.brew;
            self.brew=(self.brew-dt).max(0.);
            if before>=1.95 && self.brew<1.95{
                self.galley.kettle=0.;
                self.galley.kettle_hold=0.;
            }
            if self.brew==0.{self.cups=[true;2];}
        }
        if self.stroke>0.{
            self.stroke=(self.stroke-dt/0.36).max(0.);
            if self.stroke==0.{self.cuts+=1;}
        } let target=if self.powered{super::cookflow91::Hobs::energy(self.hobs.soup)}else{0.};
        self.heat+=(target-self.heat).clamp(-dt*0.118,dt*0.35);
        self.heat_effects.step(dt,super::kitchen_heat88::Inputs{
            phase:self.phase,power:self.powered,hob:self.heat,coffee:self.galley.coffee,
            fry_hot:self.fry.cooking && self.fry.time>0. && !self.fry.plated && self.hobs.pan>0,
            pan_temp:self.hobs.pan_heat,
            pizza_done:self.galley.oven>=12.,
            hot_snack:self.galley.snacks.ready.map(|r|r.recipe).filter(|r|matches!(*r,super::snacks::RecipeId::Ramen|super::snacks::RecipeId::Farfalle)),
        });
        if self.powered && self.phase==Phase::Loaded {
            self.elapsed+=dt*super::cookflow91::Hobs::energy(self.hobs.soup)*(if self.cuts==CUTS{1.6}else{1.})*(if self.galley.clean{1.1}else{1.});
            if self.elapsed>=14. {
                self.phase=Phase::Ready; self.powered=false; return true;
            }
        }
        let stirring=self.phase==Phase::Loaded && self.session.is_some_and(|s|s.stirring115());
        let lift=if self.galley.help || self.phase==Phase::Ready || stirring{1.}else{0.};
        self.lid+=(lift-self.lid).clamp(-dt*2.8,dt*2.6);
        false
    }
    pub fn pose(&self)->[f32;4]{
        [self.heat,self.heat_effects.pot_vapour(),smooth(self.lid),self.phase as u8 as f32]
    }
    pub fn control_action(&mut self,obj:Object,a:Action)->Option<(&'static str,&'static str)>{
        if let Object::Station(i)=obj{return self.station_use(i,a);}
        if a==Action::On && matches!(obj,Object::Plate|Object::Soup) && self.choices(obj).contains(&a){
            self.galley.meal=if obj==Object::Soup{1}else{2};
            return Some(("Подано на стол","Served at the table"));
        }
        if matches!(obj,Object::Pan|Object::Plate){
            if !self.choices(obj).contains(&a){return None;}
            let f=&mut self.fry;
            if obj==Object::Plate{*f=Fry::default();self.galley.dirty=(self.galley.dirty+1).min(3);return Some(("Приятного дня!","Enjoy your day!"));}
            if !f.cooking{
                self.galley.egg_mix=self.galley.toppings;f.cooking=true;f.pancake=a==Action::On;
                if self.hobs.pan==0{self.hobs.pan=3;}
                return Some(if f.pancake{("Когда появятся пузырьки, переверни блин","Flip when bubbles appear")}else{("Яичница на сковороде","Eggs sizzling")});
            }
            if f.turn(){f.flipped=true;self.flip_visual115=0.;return Some(("Ещё немного…","Almost there…"));}
            f.plated=true;self.hobs.pan=0;return Some(("Завтрак у доски","Breakfast beside the cutting board"));
        }
        if let (Object::Tea(i),Action::Inspect)=(obj,a){
            if !self.choices(obj).contains(&a){return None;}
            match i{
                0..=2=>{self.blend=i;self.infusions=0;self.tea_strength=None;return Some([
                    ("Шу пуэр · Завари в чайнике","Shu · Use the teapot"),
                    ("Шэн пуэр · Завари в чайнике","Sheng · Use the teapot"),
                    ("Да Хун Пао · Завари в чайнике","Da Hong Pao · Use the teapot")][i]);}
                3=>{
                    if let Some(strength)=self.tea_strength.take(){
                        self.served_strength=strength;
                        self.infusions=self.infusions.saturating_add(1);
                        self.brew=1.95;self.brew_total=1.95;
                        return Some(if strength<0.35{("Лёгкий настой","Light infusion")}else if strength<0.7{("Мягкий настой","Smooth infusion")}else{("Крепкий настой","Strong infusion")});
                    }
                    self.served_strength=0.55;
                    let steep=[2.16,2.44,2.75][self.blend.min(2)];
                    let water=(4.-self.galley.kettle).clamp(0.,4.);
                    if self.galley.kettle==0.{self.galley.kettle=0.01;}
                    self.brew=steep+water;self.brew_total=self.brew;
                    return Some(if water>0.1{("Грею воду для чая","Heating water for tea")}
                        else{("Чай заваривается","Tea is steeping")});
                }
                _=>{self.cups[i-4]=false;return None;}
            }
        }
        match (obj,a,self.phase) {
            (Object::Prep,Action::Inspect,Phase::Carried) if self.cuts==0=>{
                self.phase=Phase::Board;
                Some(("ЛКМ — нарезать · Зажми для серии","Click to slice · Hold for a series"))
            }
            (Object::Prep,Action::Inspect,Phase::Board) if self.cuts==CUTS && self.stroke==0.=>{
                self.phase=Phase::Carried;
                Some(("Теперь в кастрюлю","Ready for the pot"))
            }
            (Object::Soup,Action::Inspect,Phase::Served)=>{
                self.bites+=1;
                if self.bites>=3{self.galley.dirty=(self.galley.dirty+1).min(3);
                    self.phase=Phase::Empty;self.bites=0;self.cuts=0;
                    self.soup_season=0;self.galley.soup_mix=0;
                    Some(("Спасибо за ужин!","That hit the spot!"))
                }else{None}
            }
            (Object::FridgeFood,Action::Inspect,Phase::Empty) if self.doors[1]>0.66=>{
                self.galley.clean=false;self.phase=Phase::Carried;self.cuts=0;self.bites=0;
                self.soup_season=0;self.galley.soup_mix=0;
                Some(("На доску или сразу в кастрюлю","Slice on the board or go straight to the pot"))
            }
            (Object::FridgeFood,Action::Inspect,Phase::Carried) if self.doors[1]>0.66=>{
                self.phase=Phase::Empty;
                self.soup_season=0;self.galley.soup_mix=0;
                Some(("Овощи убраны обратно.","Vegetables returned to the shelf."))
            }
            (Object::Stove,Action::Inspect,Phase::Carried)=>{
                self.galley.soup_mix=std::mem::take(&mut self.soup_season)&0xF;
                self.phase=Phase::Loaded;self.elapsed=0.;
                Some(("Овощи в кастрюле. Включи плиту.","Vegetables in the pot. Turn on the hob."))
            }
            (Object::Stove,Action::On,Phase::Loaded)=>{
                self.powered=true;self.hobs.soup=3;
                Some(("Суп варится…","Soup is cooking…"))
            }
            (Object::Stove,Action::Off,_)=>{
                self.powered=false;
                Some(("Готовка приостановлена.","Cooking paused."))
            }
            (Object::Stove,Action::Inspect,Phase::Ready)=>{
                self.phase=Phase::Served;self.elapsed=0.;
                Some(("Суп в миске на столешнице.","Soup is served in a bowl on the counter."))
            }
            _=>None,
        }
    }
}
impl Room {
    pub(super) fn kitchen_block_hint118(&self,obj:Object)->Option<&'static str>{
        use super::galley::{KETTLE,MACHINE,SINK};
        let k=&self.kitchen;
        let words=match obj{
            Object::Fridge(0) if k.doors[0]>0.50 && !k.stock.lower_clear()=>
                ("Сначала задвинь ящик морозилки","Close the freezer drawer first"),
            Object::Station(SINK) if k.galley.wash>0.=>
                ("Мойка в процессе","Washing in progress"),
            Object::Station(MACHINE) if (0.<k.galley.coffee) && k.galley.coffee<5.=>
                ("Готовится кофе","Coffee is brewing"),
            Object::Station(KETTLE) if (0.<k.galley.kettle) && k.galley.kettle<4.=>
                ("Вода нагревается","Water is heating"),
            Object::Pan if k.fry.cooking && !k.fry.turn() && !k.fry.done()=>
                if k.hobs.pan==0{("Конфорка выключена","Pan zone is off")}else{("Готовится","Cooking")},
            Object::StockLanding if k.stock.held.is_some_and(|id|!self.stock_board_clear109(id))=>
                ("Освободи доску","Clear the prep board"),
            _=>return None,
        };
        Some(if russian(){words.0}else{words.1})
    }
    pub(super) fn kitchen_label(&self,obj:Object,a:Action)->Option<&'static str>{
        if a==Action::Inspect && self.mug_source120(obj).is_some(){
            return Some(if russian(){"Налить в кружку"}else{"Pour into mug"});
        }
        let stock=match (obj,a){
            (Object::StockFood(_),Action::Inspect) if self.kitchen.stock.held.is_some()=>Some(("Вернуть на место","Put back")),
            (Object::StockFood(10),Action::Inspect)=>Some(("Взять яблоко","Take apple")),
            (Object::StockFood(11),Action::Inspect)=>Some(("Взять апельсин","Take orange")),
            (Object::StockFood(2),Action::Inspect)=>Some(("Взять йогурт","Take yogurt")),
            (Object::StockFood(5),Action::Inspect)=>Some(("Взять ягоды","Take berries")),
            (Object::StockFood(_),Action::Inspect)=>Some(("Взять упаковку","Pick up package")),
            (Object::StockLanding,Action::Inspect|Action::Move)=>Some(self.stock_label(a)),
            (Object::FreezerTray(_),Action::Open)=>Some(("Выдвинуть ящик","Slide out tray")),
            (Object::FreezerTray(_),Action::Close)=>Some(("Задвинуть ящик","Slide in tray")),
            _=>None,
        };
        if let Some((ru,en))=stock{return Some(if russian(){ru}else{en});}
        if let Object::Beverage(i)=obj{return self.beverage_label(i,a);}
        if let Object::BeverageSpot(i)=obj{return super::beverages::spot_label(i,a);}
        if obj==Object::Snack{return self.snack_label(a);}
        if let Object::Appliance(tool)=obj{return self.appliance_label(tool,a);}
        if let Object::Microwave(i)=obj{return self.microwave_label(i,a);}
        if let Object::Tea(i)=obj{
            if i>=4 && a==Action::Inspect && self.can_transfer_tea115(i){
                return Some(if russian(){"В кружку"}else{"Pour into mug"});
            }
            if i==3 && self.kitchen.infusions>0 && !self.kitchen.quick{return Some(if russian(){"Следующий пролив"}else{"Steep again"});}
            let names=if russian(){["Шу пуэр","Шэн пуэр","Да Хун Пао","Заварить шу","Заварить шэн","Заварить Да Хун Пао","Выпить шу","Выпить шэн","Выпить Да Хун Пао"]}
                else{["Shu pu-erh","Sheng pu-erh","Da Hong Pao","Brew shu","Brew sheng","Brew Da Hong Pao","Sip shu","Sip sheng","Sip Da Hong Pao"]};
            return Some(names[match i{0..=2=>i,3=>3+self.kitchen.blend,_=>6+self.kitchen.blend}]);
        }
        let dinner=match (obj,a) {
            (Object::Soup,Action::TakeMeal)=>Some(("Взять миску","Pick up bowl")),
            (Object::Plate,Action::TakeMeal)=>Some(("Взять тарелку","Pick up plate")),
            (Object::Soup|Object::Plate,Action::PutMeal)=>Some(("Вернуть на столешницу","Return to the counter")),
            (Object::Station(super::galley::TABLE),Action::PutMeal)=>Some(("Поставить на стол","Set at the table")),
            (Object::Station(super::galley::TABLE),Action::TakeMeal)=>Some(("Забрать со стола","Pick up from the table")),
            _=>None,
        };
        if let Some((ru,en))=dinner{return Some(if russian(){ru}else{en});}
        if let Object::Station(i)=obj{return Some(self.kitchen.station_label(i,a));}
        let labels=match (obj,a,self.kitchen.phase){
            (Object::Plate|Object::Soup,Action::On,_)=>("Накрыть на стол","Serve at table"),
            (Object::Stove,Action::Inspect,Phase::Loaded)=>("Попросить долить воду","Ask for help"),
            (Object::Stove,Action::Off,_) if self.kitchen.galley.help=>("Отменить помощь","Cancel help"),
            (Object::Pan,Action::On,_)=>("Испечь блин","Make pancake"),
            (Object::Pan,_,_) if self.kitchen.fry.turn()=>("Перевернуть","Flip"),
            (Object::Pan,_,_) if self.kitchen.fry.done()=>("Подать на тарелке","Plate breakfast"),
            (Object::Pan,_,_)=>("Разбить яйца","Crack eggs"),
            (Object::Plate,_,_)=>("Позавтракать","Eat breakfast"),
            (Object::Prep,_,Phase::Carried)=>("Выложить на доску","Set on board"),
            (Object::Prep,_,_) if self.kitchen.cuts==CUTS=>("Взять нарезку","Collect slices"),
            (Object::Prep,_,_)=>("Нарезать · держи ЛКМ","Slice · hold LMB"),
            (Object::Soup,_,_)=>("Попробовать суп","Taste soup"),
            (Object::FridgeFood,Action::Inspect,Phase::Carried)=>("Поставить овощи обратно","Return vegetables"),
            (Object::FridgeFood,Action::Inspect,_)=>("Взять овощи","Take vegetables"),
            (Object::Stove,Action::Inspect,Phase::Carried)=>("Добавить овощи","Add vegetables"),
            (Object::Stove,Action::Inspect,Phase::Ready)=>("Налить суп в миску","Serve soup"),
            (Object::Stove,Action::On,_)=>("Начать готовку","Start cooking"),
            (Object::Stove,Action::Off,_)=>("Приостановить готовку","Pause cooking"),
            _=>return None,
        };
        Some(if russian(){labels.0}else{labels.1})
    }

    pub(in crate::ui) fn kitchen_settings(&self)->crate::profile::RoomKitchenSettings {
        let snack=self.snack_preferences();
        crate::profile::RoomKitchenSettings {
            tea_blend:self.kitchen.blend.min(2) as u8,
            quick:self.kitchen.quick,
            coffee_latte:self.kitchen.galley.last_latte,
            open_drinks:self.kitchen.beverages.shelf_snapshot(),
            placed_drinks:self.placed_drink_settings(),
            snack:(snack!=[0,1,0]).then_some(snack),
            favorites:self.kitchen.galley.recipe_hud.favorites,
            last_recipe:self.kitchen.galley.recipe_hud.recent,
            shopping_note:self.kitchen.shopping_note & 7,
        }
    }
    pub(in crate::ui) fn set_kitchen_settings(&mut self,p:crate::profile::RoomKitchenSettings) {
        self.kitchen.blend=usize::from(p.tea_blend.min(2));
        self.kitchen.quick=p.quick;
        self.kitchen.galley.last_latte=p.coffee_latte;
        self.kitchen.beverages.restore_shelf(p.open_drinks);
        self.restore_placed_drinks(p.placed_drinks);
        self.set_snack_preferences(p.snack.unwrap_or([0,1,0]));
        self.kitchen.galley.recipe_hud.favorites=p.favorites;
        self.kitchen.galley.recipe_hud.recent=p.last_recipe;
        self.kitchen.shopping_note=p.shopping_note & 7;
    }
    pub(super) fn kitchen_hands_ready(&self)->bool{
        self.held_item().is_none() && !self.remote.held && self.water.held.is_none()
            && self.kitchen.beverages.flavor_hand.is_none() && self.kitchen.beverages.held.is_none() && self.kitchen.stock.held.is_none() && !self.meal_hands_busy()
    }
    pub(super) fn do_kitchen_action(&mut self,obj:Object,a:Action){
        if let (Object::Tea(i @ 4..=5),Action::Inspect)=(obj,a){
            if self.drink.held{self.transfer_tea115(i);return;}
        }
        if obj==Object::Stove && self.kitchen.galley.help{self.cancel_service();return;}
        if let Object::Station(i)=obj{
            let cue=match i{0..=4 if self.kitchen.galley.open[i]=>"DrawerClose",0..=4=>"DrawerOpen",5=>"Pour",6 if self.kitchen.galley.coffee>=5.=>"DrinkGulp",6=>"Pour",_=>"SoftTouch"};
            if i<=super::galley::KETTLE && !(i==super::galley::HOOD && a==Action::On){self.sound(cue,self.kitchen.galley.point(i));}
        }
        if let Some((ru,en))=self.kitchen.control_action(obj,a){
            self.notice(if russian(){ru}else{en}.into());
            if obj==Object::Tea(3) && self.kitchen.blend<2 && !self.kitchen.music_used
                && !self.speaker.playing() && self.phone.video.idle() && self.tv.idle()
                && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
                && std::env::var_os("OPENANI_NO_TEA_MUSIC").is_none(){
                self.kitchen.music_used=self.tv.tea_song();
            }
            if obj==Object::Pan{self.sound(if a==Action::On{"Pour"}else{"SoftTouch"},PAN);}
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn qa_settings()->String {
    use crate::profile::Profile;
    use super::galley::MACHINE;
    let mut old:Profile=serde_json::from_value(serde_json::json!({"room_crosshair":false}))
        .expect("legacy profile should load");
    assert!(old.room_kitchen.is_default() && !old.room_crosshair);
    assert_eq!(old.room_kitchen_effects,2);
    for value in [serde_json::json!(99),serde_json::json!(-1),serde_json::json!("bad"),serde_json::Value::Null] {
        let malformed:Profile=serde_json::from_value(serde_json::json!({"room_crosshair":false,"room_kitchen_effects":value})).unwrap();
        assert!(!malformed.room_crosshair);
        assert_eq!(malformed.room_kitchen_effects,2);
    }
    for quality in 0..=2 {
        old.room_kitchen_effects=quality;
        let roundtrip:Profile=serde_json::from_value(serde_json::to_value(&old).unwrap()).unwrap();
        assert_eq!(roundtrip.room_kitchen_effects,quality);
    }
    super::kitchen_fx::verify();
    let malformed:Profile=serde_json::from_value(serde_json::json!({
        "room_crosshair":false,
        "room_kitchen":{"tea_blend":-5,"coffee_latte":true,
                         "open_drinks":[null,"broken",3,0,99],"snack":[2,99,1]}
    })).expect("optional kitchen fields should not block profile");
    assert!(!malformed.room_crosshair);
    assert_eq!(malformed.room_kitchen.tea_blend,0);
    assert_eq!(malformed.room_kitchen.coffee_latte,Some(true));
    assert_eq!(malformed.room_kitchen.open_drinks[..5],[None,None,Some(3),None,None]);
    assert_eq!(malformed.room_kitchen.snack,None);
    assert_eq!(malformed.room_kitchen.shopping_note,0);

    let mut room=Room::default();
    room.kitchen.control_action(Object::Tea(2),Action::Inspect);
    room.kitchen.station_use(MACHINE,Action::On);
    room.set_snack_preferences([2,2,1]);
    room.kitchen.shopping_note=0b101;
    let mut shelf=[None;super::beverages::COUNT];
    shelf[0]=Some(2);
    shelf[8]=Some(4);
    room.kitchen.beverages.restore_shelf(shelf);
    room.kitchen.beverages.held=Some(0);
    room.kitchen.doors=[1.;2];
    room.kitchen.phase=Phase::Loaded;
    room.kitchen.powered=true;
    room.kitchen.heat=1.;
    room.kitchen.brew=2.;
    room.kitchen.galley.oven=3.;
    room.kitchen.galley.open=[true;5];
    room.kitchen.galley.slide=[1.;5];
    old.room_kitchen=room.kitchen_settings();
    let json=serde_json::to_value(&old).expect("serialize profile");
    let keys=json["room_kitchen"].as_object().expect("kitchen object");
    assert_eq!(keys.len(),5);
    assert_eq!(keys["shopping_note"],serde_json::json!(5));
    let restored:Profile=serde_json::from_value(json).expect("round-trip profile");
    let mut next=Room::default();
    next.set_kitchen_settings(restored.room_kitchen);
    assert_eq!(next.kitchen_settings(),old.room_kitchen);
    assert!(next.kitchen.station_actions(MACHINE)==vec![Action::Inspect,Action::On]);
    assert_eq!(next.kitchen.phase,Phase::Empty);
    assert!(!next.kitchen.powered && next.kitchen.heat==0. && next.kitchen.brew==0.);
    super::beverages::verify_placed_settings();
    assert_eq!(next.kitchen.galley.oven,0.);
    assert_eq!(next.kitchen.galley.coffee,0.);
    assert_eq!(next.kitchen.galley.slide,[0.;5]);
    assert_eq!(next.kitchen.doors,[0.;2]);
    assert_eq!(next.kitchen.beverages.held,None);
    "Kitchen profile: legacy and damaged-field fallback; tea/coffee and snack preference; opened drinks restored to shelves; hot equipment, movement and held objects never persisted. Kitchen effects: three quality levels, legacy/malformed fallback, masked only visual inputs, inactive ribbons skipped.\r\n".into()
}


// Executed from the native staged build with OPENANI_QA_FRIDGE86=1.
#[cfg(feature="room-dev")]
pub(super) fn verify_layout86()->String {
    use super::{actions,fridge_note,beverages};
    let mut room=Room::default();
    let aim=|r:&mut Room,point:Vec3,expect:Object| {
        let dir=(point-r.eye).normalize();
        r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
        let target=if expect==Object::Kitchen{r.aim(true).0}else{r.target()};
        assert!(target==Some(expect),"Kitchen86 moved interaction {point:?} did not ray-target {:?}",
            match expect {Object::Fridge(_)=>"leaf",Object::Beverage(_)=>"drink",Object::FridgeFood=>"produce",_=>"worktop"});
    };
    let begin=|r:&mut Room,o:Object,a:Action| {
        assert!(r.available(o).contains(&a),"Kitchen86 expected action unavailable");
        r.act(o,actions::Step::plain(a),r.settings.gesture);
        assert!(r.motion.is_some(),"Kitchen86 expected motion did not start");
        for _ in 0..128 {r.tick(0.016);}
        assert!(r.motion.is_none(),"Kitchen86 door/stock motion did not complete");
    };
    // The glass, board, hob and sink remain in their original stations.
    assert!((beverages::shelf(beverages::MIXED).z-8.140).abs()<1.0e-6);
    assert!((BOARD.z-6.58).abs()<1.0e-6 && (CONTROL.z-7.447).abs()<1.0e-6);
    assert!((room.kitchen.galley.point(5).z-5.615).abs()<0.02);
    assert_eq!(ROOM_FRIDGE_PROBE,fridge(vec3(-2.18,1.58,4.48)));
    room.eye=ROOM_FRIDGE_PROBE;
    for i in 0..2 {
        let o=Object::Fridge(i);
        let handle=room.kitchen.grip(i);
        assert!((handle.z-(4.522+FRIDGE_SHIFT_Z)).abs()<1.0e-5);
        aim(&mut room,handle,o);
        assert!(room.kitchen.clear_swing(i,room.eye,true));
        let in_swing=moved(vec3(-3.08,1.58,4.39),0.45);
        assert!(!room.kitchen.clear_swing(i,in_swing,true),"Kitchen86 occupied sweep unsafe");
        begin(&mut room,o,Action::Open);
        assert!((room.kitchen.doors[i]-1.).abs()<0.001);
        begin(&mut room,o,Action::Close);
        assert!(room.kitchen.doors[i].abs()<0.001);
    }
    assert!(room.available(Object::FridgeFood).is_empty());
    assert!(room.available(Object::Beverage(0)).is_empty());
    begin(&mut room,Object::Fridge(1),Action::Open);
    for i in 0..beverages::COUNT {
        aim(&mut room,beverages::centre(i),Object::Beverage(i));
    }
    // Keep the strict centre-ray check above. A second walkable stance also
    // has to see every drink, allowing a player to aim at an exposed edge
    // where a neighbouring bottle partially overlaps the centre.
    let second=[vec3(0.06,0.,-0.065),vec3(0.06,0.,0.065),
        vec3(0.025,0.,-0.035),vec3(0.025,0.,0.035)]
        .into_iter().map(|d|ROOM_FRIDGE_PROBE+d).find(|&eye|{
        room.eye=ROOM_FRIDGE_PROBE;
        if !room.walkable(eye){return false;}
        room.eye=eye;
        (0..beverages::COUNT).all(|i|{
            let centre=beverages::centre(i);
            let h=beverages::HEIGHT[i];
            let w=beverages::WIDTH[i];
            [Vec3::ZERO,vec3(0.,0.14*h,0.),vec3(0.,-0.14*h,0.),
                vec3(0.,0.,-0.23*w),vec3(0.,0.,0.23*w)]
                .into_iter().any(|offset|{
                let dir=(centre+offset-eye).normalize();
                room.yaw=(-dir.x).atan2(-dir.z);
                room.pitch=dir.y.asin();
                room.target()==Some(Object::Beverage(i))
            })
        })
    }).expect("Kitchen101 all bottle slots require two reachable open-door viewpoints");
    room.eye=ROOM_FRIDGE_PROBE;
    aim(&mut room,PRODUCE,Object::FridgeFood);
    begin(&mut room,Object::FridgeFood,Action::Inspect);
    assert!(room.kitchen.carrying());
    begin(&mut room,Object::FridgeFood,Action::Inspect);
    assert!(!room.kitchen.carrying());
    aim(&mut room,beverages::centre(0),Object::Beverage(0));
    begin(&mut room,Object::Beverage(0),Action::TakeCup);
    assert_eq!(room.kitchen.beverages.held,Some(0));
    begin(&mut room,Object::Beverage(0),Action::SetCup);
    assert_eq!(room.kitchen.beverages.held,None);
    begin(&mut room,Object::Fridge(1),Action::Close);
    for f in [0.,0.5,1.]{
        for i in 0..3{
            let p=fridge_note::point(i,f);
            let n=fridge_note::normal(f);
            assert!(fridge_note::hit(p+n*0.6,-n,f).is_some_and(|(j,t)|j==i && (t-0.6).abs()<0.001));
            assert!(fridge_note::hit(p-n*0.6,n,f).is_none());
        }
    }
    let p=vec3(-3.34,0.924,(COUNTER_START+4.660)*0.5);
    room.eye=vec3(-2.48,1.61,p.z);
    aim(&mut room,p,Object::Kitchen);
    assert!(!room.walkable(vec3(-3.43,1.58,p.z)),"Kitchen86 new base walk blocker absent");
    assert!(room.walkable(room.eye),"Kitchen86 counter aisle is obstructed");
    for door in [0.,1.]{
        room.kitchen.doors=[door;2];
        let mut best=0;
        let mut width=0;
        for i in 0..=115 {
            let x=-3.2+0.02*i as f32;
            let free=(0..=80).all(|j|room.walkable(vec3(x,1.58,3.32+0.02*j as f32)));
            width=if free{width+1}else{0};
            best=best.max(width);
        }
        eprintln!("AISLE145 doors={door} continuous centre path width {:.2} m (2 cm grid)",best as f32*0.02);
    }
    format!("Shift Z={FRIDGE_SHIFT_Z:0.3} m; hinge ({:0.3}, {:0.3}, {:0.3}), worktop start {:0.3} m. Both leaves, occupied/clear sweep, {} visible slots from two stances (second {:0.3}, {:0.3}, {:0.3}), beverage pickup & return, produce pickup & return, both note surfaces and extended worktop ray/walking: PASS.\n",HINGE.x,HINGE.y,HINGE.z,COUNTER_START,beverages::COUNT,second.x,second.y,second.z)
}
