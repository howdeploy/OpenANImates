//! Local heat state for inexpensive kitchen vapour. No gameplay timer,
//! ingredient amount, audio cue or lighting source is changed by this module.
use super::{dinner::Meal,kitchen::{Kitchen,Phase},snacks::RecipeId,vec3,Mat4,Object,Room,Vec3};

#[derive(Default)]
pub(super) struct Heat {
    pub(super) pot:f32,
    pub(super) coffee:f32,
    soup:f32,
    pan:f32,
    pizza:f32,
    ramen:f32,
    previous_phase:Phase,
    pizza_done:bool,
    last_hot_snack:Option<RecipeId>,
}

#[derive(Clone,Copy)]
pub(super) struct Inputs {
    pub phase:Phase,
    pub power:bool,
    pub hob:f32,
    pub coffee:f32,
    pub fry_hot:bool,
    pub pan_temp:f32,
    pub pizza_done:bool,
    pub hot_snack:Option<RecipeId>,
}
fn smooth(t:f32)->f32{let a=t.clamp(0.,1.);a*a*(3.-2.*a)}
fn toward(x:f32,target:f32,dt:f32,speed:f32)->f32{x+(target-x)*(1.-(-dt*speed).exp())}
fn cool(x:f32,dt:f32,speed:f32)->f32{let a=x*(-dt*speed).exp();if a<0.012{0.}else{a}}
impl Heat {
    pub(super) fn step(&mut self,dt:f32,input:Inputs){
        let dt=dt.clamp(0.,0.25);
        if input.phase==Phase::Served && self.previous_phase!=Phase::Served{
            self.soup=self.pot*0.89;
        }else if input.phase==Phase::Served {self.soup=cool(self.soup,dt,0.084);}
        else {self.soup=0.;}
        self.pot=match input.phase {
            Phase::Loaded if input.power=>toward(self.pot,smooth((input.hob-0.24)/0.71),dt,1.45),
            Phase::Loaded|Phase::Ready=>cool(self.pot,dt,0.104),
            _=>0.,
        };
        self.coffee=if input.coffee<=0.5{0.}else if input.coffee<5.{
            toward(self.coffee,0.73,dt,2.8)
        }else{cool(self.coffee,dt,0.155)};
        self.pan=if input.fry_hot{toward(self.pan,0.68*smooth((input.pan_temp-0.22)/0.61),dt,1.65)}else{cool(self.pan,dt,0.205)};
        self.pizza=if input.pizza_done && !self.pizza_done{0.74}else{cool(self.pizza,dt,0.112)};
        self.ramen=if input.hot_snack.is_some() && self.last_hot_snack!=input.hot_snack{
            if input.hot_snack==Some(RecipeId::Farfalle){0.65}else{0.78}
        }else{cool(self.ramen,dt,0.097)};
        self.previous_phase=input.phase;
        self.pizza_done=input.pizza_done;
        self.last_hot_snack=input.hot_snack;
    }
    pub(super) fn pot_vapour(&self)->f32{smooth((self.pot-0.18)/0.70)}
}

fn plume(at:Vec3,temp:f32,nudge:f32)->[f32;4]{
    [at.x,at.y,at.z,smooth((temp-0.19)/0.64)*nudge]
}
fn reach(at:Vec3,kind:Meal,k:&Kitchen,tray:Mat4)->Vec3{
    if k.galley.held_meal==Some(kind){return tray.transform_point3(at);}
    if k.galley.meal==kind.code(){
        return match kind{
            Meal::Soup=>at+vec3(1.539,-0.147,-1.52),
            Meal::Breakfast=>at+vec3(1.598,-0.146,0.20),
            Meal::Snack(_)=>at+vec3(1.478,-0.151,0.384),
        };
    }
    at
}
pub(super) fn emitters(k:&Kitchen,tray:Mat4)->[[f32;4];3]{
    let fx=&k.heat_effects;
    let soup=if k.phase==Phase::Served{
        plume(reach(vec3(-3.401,0.993,7.920),Meal::Soup,k,tray),fx.soup,0.80)
    }else{[0.;4]};
    let mut strongest=[0.;4];
    let mut candidate=|p:[f32;4]|{if p[3]>strongest[3]{strongest=p;}};
    // Single extra ribbon for whichever remaining hot dish currently gives
    // most vapour. No steam from ice cream, a cold plate, or idle cookware.
    if k.fry.cooking{
        let at=if k.fry.plated {reach(vec3(-3.46,0.976,6.200),Meal::Breakfast,k,tray)}
            else{vec3(-3.63,0.993,7.30)};
        candidate(plume(at,fx.pan,if k.fry.pancake{0.38}else{0.57}));
    }
    if k.galley.meal==3{
        candidate(plume(super::furniture::dining_at(-1.862,0.832,6.40),fx.pizza,0.47));
    }else if k.galley.oven>=12. && k.galley.open[super::galley::OVEN]{
        candidate(plume(vec3(-3.29,0.633,7.447),fx.pizza,0.29));
    }
    if let Some(r)=k.galley.snacks.ready.filter(|r|matches!(r.recipe,RecipeId::Ramen|RecipeId::Farfalle)){
        let y=if r.recipe==RecipeId::Farfalle{0.966}else{0.982};
        candidate(plume(reach(vec3(-3.34,y,6.016),Meal::Snack(r.recipe),k,tray),fx.ramen,0.83));
    }
    [[smooth((fx.coffee-0.18)/0.49)*0.53,0.,0.,0.],soup,strongest]
}

#[cfg(feature="room-dev")]
pub(super) fn check(){
    let mut k=Kitchen::default();
    assert!(k.station_actions(super::galley::HOOD).contains(&super::Action::Inspect));
    for speed in 1..=3 {
        let _=k.station_use(super::galley::HOOD,super::Action::Inspect);
        assert_eq!(k.galley.fan_speed,speed);
        let prior=k.galley.vent;
        for _ in 0..40{k.step(0.016);}
        assert!(k.galley.vent>prior);
    }
    assert!(k.station_actions(super::galley::HOOD).contains(&super::Action::Off));
    let previous=k.galley.vent;
    let _=k.station_use(super::galley::HOOD,super::Action::Off);
    k.step(0.016);assert!(k.galley.vent>0.0 && k.galley.vent<previous,"smooth stop");
    assert_eq!(emitters(&k,Mat4::IDENTITY),[[0.;4];3]);
    k.phase=Phase::Loaded;
    let _=k.control_action(Object::Stove,super::Action::On);
    assert!(k.powered);
    for _ in 0..470{k.step(0.016);}
    let warm=k.heat_effects.pot_vapour();
    assert!(warm>0.55);
    let raw=k.heat_effects.pot; let _=k.control_action(Object::Stove,super::Action::Off);
    k.step(0.016);assert!(k.heat_effects.pot<raw); for _ in 0..96{k.step(0.016);} assert!(k.heat_effects.pot_vapour()>0.3 && k.heat_effects.pot_vapour()<warm);
    k.phase=Phase::Served;k.step(0.016);
    let a=emitters(&k,Mat4::IDENTITY);
    assert!(a[1][3]>0.3 && a[1][2]>7.8 && k.heat_effects.pot_vapour()==0.);
    k.galley.meal=1;let b=emitters(&k,Mat4::IDENTITY);
    assert!((b[1][0]+1.862).abs()<0.001 && b[1][3]==a[1][3]);
    k.galley.meal=0;k.galley.held_meal=Some(Meal::Soup);
    assert!(emitters(&k,Mat4::from_translation(Vec3::X))[1][0]>-2.41);
    k.galley.coffee=0.9;
    for _ in 0..170{k.step(0.016);}
    assert!(emitters(&k,Mat4::IDENTITY)[0][0]>0.25);
    for _ in 0..1850{k.step(0.016);}
    assert!(emitters(&k,Mat4::IDENTITY)[0][0]<0.01 && emitters(&k,Mat4::IDENTITY)[1][3]==0.);
    eprintln!("HEAT88_OK hood=3 smooth_off=1 pot_and_cup=1 dish_transport=1 cool_idle=1");
}
#[cfg(feature="room-dev")]
pub(super) fn screenshot(room:&mut Room,mode:&str)->bool{
    let k=&mut room.kitchen;
    match mode{
        "heat-off"|"heat-low"|"heat-med"|"heat-high"=>{
            let s=match mode{"heat-low"=>1,"heat-med"=>2,"heat-high"=>3,_=>0};
            k.phase=Phase::Loaded;k.powered=false;k.heat=0.96;k.heat_effects.pot=0.94;
            k.galley.fan_speed=s;k.galley.vent=[0.,0.32,0.64,1.][s as usize];
        }
        "heat-coffee"=>{k.galley.coffee=5.;k.galley.latte=true;k.heat_effects.coffee=0.73;}
        "heat-bowl"=>{k.phase=Phase::Served;k.galley.meal=1;k.heat_effects.soup=0.81;}
        "heat-cold"=>{k.phase=Phase::Empty;k.powered=false;k.heat=0.;k.galley.coffee=0.;k.galley.meal=0;k.heat_effects=Heat::default();}
        _=>return false,
    }
    true
}
