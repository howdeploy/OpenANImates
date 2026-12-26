#[derive(Default)]
struct Drying {
    relay: bool,
    metal: f32,
    cotton: f32,
    damp: f32,
}
impl Drying {
    fn use_towel(&mut self) { self.damp=(self.damp+0.31*(1.-self.damp)).clamp(0.,1.); }
    fn set(&mut self,v:bool) {self.relay=v;}
    fn advance(&mut self,dt:f32,steam:f32,fan:f32) {
        let dt=dt.clamp(0.,0.15);
        let power=if self.relay{1.}else{0.};
        self.metal+=(power-self.metal)*(1.-(-dt/5.8).exp());
        self.cotton+=(self.metal-self.cotton)*(1.-(-dt/7.2).exp());
        // Only this cloth receives contact heat. Humidity suppresses evaporation,
        // and mild extraction increases drying from the cloth without changing room air.
        let steam=steam.clamp(0.,1.);
        let fan=fan.clamp(0.,1.);
        let rate=(0.017+0.026*fan+0.107*self.cotton)*(1.-0.53*steam);
        let uptake=0.009*((steam-0.55)/0.45).clamp(0.,1.)*(1.-self.damp);
        self.damp=(self.damp*(-dt*rate).exp()+uptake*dt).clamp(0.,1.);
    }
    fn uniforms(&self,fan:f32)->[f32;4]{[self.metal,self.damp,self.cotton,fan.clamp(0.,1.)]}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rail_heats_before_cloth_gets_drier(){
        let(mut on,mut off)=(Drying::default(),Drying::default());
        on.use_towel();off.use_towel();on.set(true);
        on.advance(0.1,0.1,0.);assert!(on.metal>on.cotton && on.cotton<0.001);
        for _ in 0..200 { on.advance(0.1,0.1,0.);off.advance(0.1,0.1,0.); }
        assert!(on.damp<0.48*off.damp && on.damp>0.);
        assert!(off.metal==0. && off.cotton==0.);
        on.set(false);let start=on.metal;on.advance(0.10,0.,0.);
        assert!(start>on.metal && on.metal>0.20);
    }
    #[test] fn dabs_put_moisture_into_only_local_towel() {
        let mut a=Drying::default();let b=Drying::default();
        for _ in 0..3{a.use_towel();}
        assert!(a.damp>0.60 && a.damp<0.80 && b.damp==0.);
        let start=a.damp;
        for _ in 0..100{a.advance(0.1,0.0,1.);}
        assert!(a.damp<start*0.75);
        assert_eq!(a.uniforms(1.)[3],1.);
    }
}

use super::{Action,Object,Room,Vec3,vec3};
pub(super) const END_CAP:Vec3=vec3(4.353,0.758,6.800);
pub(super) const TOP_CAP258:Vec3=vec3(4.353,1.416,6.800);
#[derive(Default)]
pub(super) struct Warmer222 { dry:Drying }
pub(super) fn member222(o:Object)->bool{o==Object::BathWarmer222}
impl Room{
    pub(super) fn warmer_allowed222(&self)->bool{
        self.around_bath() && self.eye.x>4.11 && self.eye.x<5.16 && self.eye.z>5.82 && self.eye.z<6.80
            && self.eye.distance(END_CAP).min(self.eye.distance(TOP_CAP258))<self.settings.reach_m.min(1.34) && self.seat.is_none()
            && self.flight.is_none() && self.motion.is_none() && !self.busy_hand() && !self.hands_full()
            && self.held_item().is_none() && !self.interactions.reserved() && !self.bath_daily203.occupied204()
    }
    pub(super) fn warmer_choices222(&self)->Vec<Action>{
        if self.warmer_allowed222(){vec![if self.bath_warmer222.dry.relay {Action::Off}else{Action::On}]}else{vec![]}
    }
    pub(super) fn warmer_focus258(&self)->Vec3 {
        let d=self.rotation()*Vec3::NEG_Z;
        [END_CAP,TOP_CAP258].into_iter().max_by(|a,b|
            d.dot((*a-self.eye).normalize_or_zero()).total_cmp(&d.dot((*b-self.eye).normalize_or_zero()))
        ).unwrap_or(TOP_CAP258)
    }
    pub(super) fn warmer_title222(&self,a:Action)->Option<&'static str>{
        let (ru,en)=match a {
            Action::On=>("Включить сушилку","Turn towel warmer on"),
            Action::Off if self.bath_warmer222.dry.cotton>0.42=>("Полотенце тёплое · выключить","Towel warm · turn off"),
            Action::Off=>("Сушилка греется · выключить","Warmer heating · turn off"),
            _=>return None,
        };
        Some(if super::russian(){ru}else{en})
    }
    pub(super) fn warmer_act222(&mut self,a:Action){
        if self.warmer_choices222().contains(&a) && self.aim(true).0==Some(Object::BathWarmer222){
            self.bath_warmer222.dry.set(a==Action::On);
        }
    }
    pub(super) fn warm_towel251(&mut self){self.bath_warmer222.dry.set(true);}
    pub(super) fn warmer_tick222(&mut self,dt:f32){
        let [steam,_,fan,_]=self.bath_air203.uniforms().0;
        self.bath_warmer222.dry.advance(dt,steam,fan);
    }
    pub(super) fn warmer_towel_dab222(&mut self){self.bath_warmer222.dry.use_towel();}
    pub(super) fn warmer_pose222(&self)->[f32;4]{
        self.bath_warmer222.dry.uniforms(self.bath_air203.uniforms().0[2])
    }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check222(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    let mut r=Room::default();r.has_resident=false;
    for eye in [vec3(4.31,1.50,6.06),vec3(4.34,1.40,5.97),vec3(4.405,1.43,6.065)]{
        r.eye=eye;
        let d=(END_CAP-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        if r.target()==Some(Object::BathWarmer222){break;}
    }
    assert!(r.target()==Some(Object::BathWarmer222),"exact real warmer valve ray missed");
    let mut upper_hits=0;
    for eye in [vec3(4.49,1.58,6.09),vec3(4.63,1.58,6.08),vec3(4.78,1.58,5.98)] {
        r.eye=eye;
        let d=(TOP_CAP258-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        if r.target()==Some(Object::BathWarmer222){upper_hits+=1;break;}
    }
    assert!(upper_hits>0 && r.warmer_focus258()==TOP_CAP258,"visible upper end cap ray from basin side");
    let before=r.bath_air203.uniforms();let bath=r.water_pose();
    let e=|r:&mut Room|{
        let ctx=egui::Context::default();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        let input=RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()};
        let _=ctx.run(input,|cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    };
    r.warmer_towel_dab222();
    e(&mut r);assert!(r.bath_warmer222.dry.relay);
    for _ in 0..400 {r.warmer_tick222(0.0625);}
    assert!(r.warmer_pose222()[0]>0.9 && r.warmer_pose222()[1]<0.08);
    assert!(r.bath_air203.uniforms()==before && r.water_pose()==bath,"warmer leaked beyond its towel state");
    e(&mut r);assert!(!r.bath_warmer222.dry.relay);
    r.eye=vec3(3.8,1.58,6.0);assert!(r.warmer_choices222().is_empty());
    std::fs::write(out.join("bath-warmer222-native.txt"),"PASS: real ladder end cap ray + E power, contact towel drying, independent bath/air/floor, unavailable in hall.").unwrap();
}
