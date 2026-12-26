//! Optional physical transport for the existing soup and breakfast loops.
//! There is always one dish: placement changes ownership, never clones food.
use super::{galley, kitchen, snacks, smooth, vec3, Action, Mat4, Object, Quat, Room, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Meal {
    Soup,
    Breakfast,
    Snack(snacks::RecipeId),
}

impl Meal {
    pub(super) const fn code(self) -> u8 {
        match self { Self::Soup => 1, Self::Breakfast => 2, Self::Snack(r) => r.table_code() }
    }
    pub(super) fn at_table(code: u8) -> Option<Self> {
        match code { 1 => Some(Self::Soup), 2 => Some(Self::Breakfast), _ => snacks::RecipeId::from_table(code).map(Self::Snack) }
    }
    fn counter(self) -> Object {
        match self { Self::Soup => Object::Soup, Self::Breakfast => Object::Plate, Self::Snack(_) => Object::Snack }
    }
    pub(super) fn origin(self) -> Vec3 {
        match self { Self::Soup => kitchen::BOWL, Self::Breakfast => kitchen::PLATE, Self::Snack(_) => snacks::ANCHOR }
    }
    pub(super) fn foot(self)->super::free_placement::Foot{
        let (radius,height)=match self{Self::Soup=>(0.106,0.095),Self::Breakfast=>(0.132,0.104),
            Self::Snack(_)=>(0.156,0.174)};
        super::free_placement::Foot{radius,height}
    }
    pub(super) fn landing_origin(self,at:Vec3)->Vec3{
        at+Vec3::Y*match self{Self::Soup=>0.046,Self::Breakfast=>0.036,
            Self::Snack(_)=>0.001}
    }
    fn rest(self, place: Object) -> Vec3 {
        if place==Object::Microwave(0){return super::microwave::DISH;}
        // Match the authored offsets in the shared room/shadow vertex shader.
        let p = self.origin();
        if place == Object::Station(galley::TABLE) {
            if matches!(self,Self::Snack(_)){return snacks::TABLE_AT;}
            p + match self { Self::Soup => vec3(1.539,-0.147,-1.52), Self::Breakfast => vec3(1.598,-0.146,0.20), Self::Snack(_) => Vec3::ZERO }
        } else { p }
    }
}

pub(super) struct MealPose {
    pub kind: Meal,
    pub at: Vec3,
    pub rotation: Quat,
    pub matrix: Mat4,
    pub grip: f32,
}

impl super::galley::Galley {
    pub(super) fn snack_placed(&self)->bool {self.free_meals[4..].iter().any(Option::is_some)}
    pub(super) fn loose_volumes(&self)->impl Iterator<Item=(Object,Vec3,Vec3)>+'_ {
        self.free_meals.iter().enumerate().filter_map(|(i,p)|{
            let at=p.as_ref()?.at;
            let m=Meal::at_table(i as u8)?;
            let f=m.foot();
            Some((Object::LooseMeal(i as u8),at+Vec3::Y*(f.height*0.5),vec3(f.radius,f.height*0.5,f.radius)))
        })
    }
    pub(super) fn loose_pose(&self)->[[f32;4];16]{
        std::array::from_fn(|i| match (self.free_meals[i],Meal::at_table(i as u8)){
            (Some(p),Some(m))=>(m.landing_origin(p.at)-m.origin()).extend(1.).to_array(),
            _=>[0.;4],
        })
    }
}
impl Room {
    pub(super) fn start_free_meal(&mut self,at:super::free_placement::Landing,gesture:super::settings::Gesture){
        let Some(m)=self.kitchen.galley.held_meal else{return;};
        if self.motion.is_some() || !self.free_clear(at,m.foot()){return;}
        self.kitchen.galley.pending_free=Some(at);
        self.motion=Some(super::Motion{action:Action::PutMeal,object:Object::FreePlacement,hand:super::HandSide::Left,
            time:0.,duration:1.10,speed:1.,sounds:None,gesture,start:self.eye,angles:[self.yaw,self.pitch]});
    }
    pub(super) fn meal_hands_busy(&self) -> bool {
        self.kitchen.galley.held_meal.is_some()
    }

    pub(super) fn may_put_meal(&self, object: Object) -> bool {
        let Some(meal) = self.kitchen.galley.held_meal else {return false;};
        if self.seat.is_some() { return false; }
        matches!(meal,Meal::Soup) && object==Object::Microwave(0) && self.kitchen.microwave.open()
            && !self.kitchen.microwave.loaded()
            || (object == meal.counter()
                || object == Object::Station(galley::TABLE) && self.kitchen.galley.meal == 0)
                && self.meal_preview109(object).is_some_and(|(at,_)|
                    !self.loose_blocks_placement109(at,meal.foot(),None))
    }

    pub(super) fn meal_preview109(&self,object:Object)->Option<(Vec3,f32)>{
        let meal=self.kitchen.galley.held_meal?;
        if object!=meal.counter() && object!=Object::Station(galley::TABLE){return None;}
        let pos=meal.rest(object);
        // Authored origin heights differ between plate, bowl and snacks.
        let y=if object==Object::Station(galley::TABLE){0.7785}else{0.928};
        Some((vec3(pos.x,y,pos.z),meal.foot().radius))
    }

    fn take_meal_at(&self, object: Object) -> Option<Meal> {
        if self.seat.is_some() || self.kitchen.carrying() || !self.kitchen_hands_ready()
            || self.drink.service.is_some() { return None; }
        let g = &self.kitchen.galley;
        match object {
            Object::LooseMeal(i) if g.free_meals.get(i as usize).is_some_and(Option::is_some)=>Meal::at_table(i),
            Object::Soup if self.kitchen.phase == kitchen::Phase::Served && g.meal != 1 && g.free_meals[1].is_none()
                && !self.kitchen.microwave.loaded() => Some(Meal::Soup),
            Object::Microwave(0) if self.kitchen.microwave.open() && self.kitchen.microwave.loaded()=>Some(Meal::Soup),
            Object::Plate if self.kitchen.fry.plated && g.meal != 2 && g.free_meals[2].is_none() => Some(Meal::Breakfast),
            Object::Snack if !g.snack_placed()=>g.snacks.ready.filter(|s|g.meal!=s.recipe.table_code()).map(|s|Meal::Snack(s.recipe)),
            Object::Station(galley::TABLE) => Meal::at_table(g.meal),
            _ => None,
        }
    }

    pub(super) fn valid_meal_action(&self, object: Object, action: Action) -> bool {
        match action {
            Action::TakeMeal => self.take_meal_at(object).is_some(),
            Action::PutMeal => self.may_put_meal(object),
            _ => false,
        }
    }

    pub(super) fn commit_meal_action(&mut self, object: Object, action: Action) {
        if object==Object::FreePlacement && action==Action::PutMeal{
            let g=&mut self.kitchen.galley;
            let Some(p)=g.pending_free.take() else{return;};
            let Some(m)=g.held_meal else{return;};
            if self.free_clear(p,m.foot()){
                self.kitchen.galley.held_meal=None;
                self.kitchen.galley.free_meals[m.code() as usize]=Some(p);
                self.sound("PlateClink",p.at);
                if p.surface==Object::DiningTable{
                    self.guest_landed109(super::guest::OfferKind::Meal(m.code()),p.at+Vec3::Y*0.07);
                }
            }
            return;
        }
        if !self.valid_meal_action(object,action){return;}
        let table=object == Object::Station(galley::TABLE);
        let (meal, text) = if action == Action::TakeMeal {
            let meal=self.take_meal_at(object).expect("validated meal");
            if table {self.kitchen.galley.meal=0;}
            if let Object::LooseMeal(i)=object{self.kitchen.galley.free_meals[i as usize]=None;}
            self.kitchen.galley.held_meal=Some(meal);
            let text=if self.kitchen.galley.meal==0 {
                ("Поставь на стол или верни на столешницу","Set it on the table or return it to the counter")
            } else {
                ("Стол занят. Можно вернуть на столешницу","The table is occupied. You can return it to the counter")
            };
            (meal,text)
        } else {
            let Some(meal)=self.kitchen.galley.held_meal.take() else {return;};
            if table {self.kitchen.galley.meal=meal.code();}
            (meal,if table {("Приятного аппетита!","Enjoy your meal!")}
                else {("На столешнице","Back on the counter")})
        };
        self.notice(if super::russian(){text.0}else{text.1}.into());
        self.sound("PlateClink",meal.rest(object));
    }

    pub(super) fn dinner_pose(&self) -> Option<MealPose> {
        let carry_rotation=Quat::from_rotation_y(self.yaw);
        // Below the reticle so the dish doesn't hide the path or landing.
        let carry=self.eye+carry_rotation*vec3(-0.16,-0.42,-0.40);
        let mut at=carry;
        let mut rotation=carry_rotation;
        let mut grip=1.;
        let kind=if let Some(m)=self.motion.as_ref().filter(|m|matches!(m.action,Action::TakeMeal|Action::PutMeal)) {
            let taking=m.action == Action::TakeMeal;
            let kind=if taking {self.take_meal_at(m.object)?} else {self.kitchen.galley.held_meal?};
            let g=&self.kitchen.galley;
            let rest=match m.object{
                Object::FreePlacement=>kind.landing_origin(g.pending_free?.at),
                Object::LooseMeal(i)=>kind.landing_origin(g.free_meals[i as usize]?.at),
                _=>kind.rest(m.object),
            };
            let t=(m.time/m.duration).clamp(0.,1.);
            let travel=if taking {smooth(((t-0.29)/0.71).clamp(0.,1.))}
                        else {1.-smooth((t/0.73).clamp(0.,1.))};
            grip=if taking {smooth((t/0.29).clamp(0.,1.))}
                 else {1.-smooth(((t-0.73)/0.27).clamp(0.,1.))};
            at=rest.lerp(carry,travel)+Vec3::Y*(0.10*(std::f32::consts::PI*travel).sin());
            rotation=Quat::IDENTITY.slerp(carry_rotation,travel);
            if m.object==Object::Microwave(0){
                let start=self.kitchen.microwave.dish_rotation();
                // No vertical arc until the actual ceramic rim has cleared
                // the aperture. Then the hand can lift normally in the aisle.
                if travel<=0.51{
                    at=rest.lerp(super::microwave::THROAT,smooth(travel/0.51));
                    rotation=start;
                }else{
                    let u=smooth((travel-0.51)/0.49);
                    at=super::microwave::THROAT.lerp(carry,u)+Vec3::Y*(0.055*(std::f32::consts::PI*u).sin());
                    rotation=start.slerp(carry_rotation,u);
                }
            }
            kind
        } else { self.kitchen.galley.held_meal? };
        let matrix=Mat4::from_rotation_translation(rotation,at)*Mat4::from_translation(-kind.origin());
        Some(MealPose {kind,at,rotation,matrix,grip})
    }
}
