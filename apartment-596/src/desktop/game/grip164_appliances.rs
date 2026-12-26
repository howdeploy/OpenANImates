//! Actual hinged appliance doors only; E routes and controls remain independent.
use super::{egui, Object, Room, Vec3};
use super::super::galley::OVEN;
pub(super) fn fixture_appliance164(obj:Object)->bool {
    matches!(obj,Object::Microwave(0)|Object::Station(OVEN))
}
impl Room {
    pub(super) fn appliance_grip164(&self,obj:Object)->Vec3 {
        match obj {Object::Microwave(0)=>self.kitchen.microwave.grip(0),
            Object::Station(OVEN)=>self.kitchen.galley.point(OVEN),_=>unreachable!()}
    }
    pub(super) fn appliance_value164(&self,obj:Object)->f32 {
        match obj {Object::Microwave(0)=>self.kitchen.microwave.pose()[0],
            Object::Station(OVEN)=>self.kitchen.galley.slide[OVEN],_=>unreachable!()}
    }
    pub(super) fn appliance_axis164(&self,obj:Object)->egui::Vec2 {
        let tangent=match obj{
            Object::Microwave(0)=>-Vec3::Y.cross(self.appliance_grip164(obj)-Vec3::new(-3.511,1.359,4.752)),
            Object::Station(OVEN)=>{
                let (s,c)=(self.appliance_value164(obj)*1.39).sin_cos();
                Vec3::new(-0.10*s+0.49*c,-0.49*s-0.10*c,0.)
            },
            _=>unreachable!(),
        }.normalize_or_zero();
        let q=self.rotation();
        let screen=egui::vec2(tangent.dot(q*Vec3::X),-tangent.dot(q*Vec3::Y));
        if screen.length_sq()>0.04{screen.normalized()}
        else{egui::vec2(0.,if tangent.dot(q*Vec3::Z)>=0.{1.}else{-1.})}
    }
    pub(super) fn appliance_allow164(&self,obj:Object,from:f32,to:f32)->bool {
        if !(0.0..=1.0).contains(&from)||!(0.0..=1.0).contains(&to){return false;}
        if (to-from).abs()<=f32::EPSILON{return true;}
        if self.kitchen.session.is_some()||self.kitchen.galley.held_meal.is_some(){return false;}
        match obj {
            Object::Microwave(0)=>{
                let m=&self.kitchen.microwave;
                m.grip_clear164(self.eye,to>from)
                    && (!self.has_resident||m.grip_clear164(self.resident.centre(),to>from))
            },
            Object::Station(OVEN)=>{
                // Keep running baking on its original E pause/check path.
                let g=&self.kitchen.galley;
                if g.oven>0.&&g.oven<12.{return false;}
                let (lo,hi)=if to>from{(from,1.)}else{(0.,from)};
                let front=(0..=20).map(|i|{
                    let a=(lo+(hi-lo)*i as f32/20.)*1.39;
                    -3.27+0.10*a.cos()+0.49*a.sin()+0.035
                }).fold(-3.27,f32::max);
                let safe=|p:Vec3,r:f32| (p.z-7.447).abs()>0.25+r || p.x< -3.27-r || p.x>front+r;
                safe(self.eye,0.20)&&(!self.has_resident||safe(self.resident.position,0.25))
            },
            _=>false,
        }
    }
    pub(super) fn appliance_write164(&mut self,obj:Object,next:f32,settled:bool) {
        if !next.is_finite(){return;}
        let next=next.clamp(0.,1.);
        match obj{
            Object::Microwave(0)=>self.kitchen.microwave.grip_write164(next),
            Object::Station(OVEN)=>{
                self.kitchen.galley.slide[OVEN]=next;
                if settled{self.kitchen.galley.open[OVEN]=next>=0.5;}
            },
            _=>unreachable!(),
        }
    }
    pub(in super::super) fn manual_oven164_active(&self)->bool {
        self.drag109.grab.is_some_and(|g|g.moved&&g.object==Object::Station(OVEN))
    }
}
