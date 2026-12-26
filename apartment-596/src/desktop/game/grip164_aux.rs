//! The basket cover and hangers use the same positions that E/G/B animate.
use super::{Grab,SETTLED_EPS};
use super::super::{Action,Object,Room,Vec3,smooth,vec3,wardrobe_controls155::Target};
use eframe::egui;

impl Room {
    fn aux_object164(kind:Target)->Object{
        match kind {Target::Rail=>Object::WardrobeRail164,Target::Basket=>Object::WardrobeBasket164}
    }
    fn aux_sign164(obj:Object)->f32 {
        if obj==Object::WardrobeBasket164 {-1.}else{1.}
    }
    pub(super) fn aux_value164(&self,obj:Object)->f32{
        (self.browse_amount*Self::aux_sign164(obj)).clamp(0.,1.)
    }
    pub(super) fn aux_allow164(&self,obj:Object)->bool{
        self.closet_open && self.slide>=super::super::wardrobe_doors::SETTLED
            && self.browse_amount*Self::aux_sign164(obj)>=-SETTLED_EPS
            && self.browse_goal*Self::aux_sign164(obj)>=-SETTLED_EPS
    }
    pub(super) fn aux_write164(&mut self,obj:Object,value:f32){
        self.browse_amount=Self::aux_sign164(obj)*value;
        self.browse_goal=self.browse_amount;
    }
    pub(super) fn aux_anchor164(&self,obj:Object,picked:Vec3)->Vec3{
        let pose=smooth(self.aux_value164(obj));
        if obj==Object::WardrobeBasket164 {
            // This is the visible leading lip, using the same concertina
            // displacement as room.vert; never point at the empty shelf.
            let mut at=vec3(2.306,0.312,picked.z.clamp(0.835,1.055));
            let d=2.671-at.x;
            at.x+=0.83*pose*d;
            at.y+=pose*0.021*(1.-(d*101.3417).cos());
            at
        }else{
            let rest=picked.z;
            let slip=if rest<0.90 {-0.022}else if rest<1.08 {-0.065}
                else if rest<1.27 {0.086}else if rest<1.443 {0.045}else{0.016};
            vec3(2.489,picked.y.clamp(1.99,2.125),rest+slip*pose)
        }
    }
    pub(super) fn aux_probe164(&self,kind:Target,hit:Vec3)->Option<Grab>{
        let obj=Self::aux_object164(kind);
        if !self.drag109_allowed() || !self.aux_allow164(obj) || !self.wardrobe_controls155(){return None;}
        let original=self.aux_value164(obj);
        let mut picked=hit;
        if kind==Target::Rail {
            // Freeze the point on the rod selected when pressed, not a later
            // ray following actively animated hooks.
            let d=picked.z;
            let slip=if d<0.90 {-0.022}else if d<1.08 {-0.065}
                else if d<1.27 {0.086}else if d<1.443 {0.045}else{0.016};
            picked.z-=slip*smooth(original);
        }
        let at=self.aux_anchor164(obj,picked);
        let ray=self.rotation()*Vec3::NEG_Z;
        let arm=at-self.eye;
        if arm.length()>self.settings.reach_m.min(1.52) || arm.cross(ray).length()>0.12
            || !self.world_prompt_visible108(at,obj) {return None;}
        let r=self.rotation();
        let axis=if kind==Target::Basket{egui::vec2(0.,-1.)}else{
            let dz=if picked.z<1.08{-1.}else{1.};
            let world=Vec3::Z*dz;
            let v=egui::vec2(world.dot(r*Vec3::X),-world.dot(r*Vec3::Y));
            if v.length_sq()>0.045{v.normalized()}else{egui::vec2(dz,0.)}
        };
        let hand=self.action_hand(obj,if original>=0.5{Action::Close}else{Action::Open});
        Some(Grab{object:obj,picked,axis,span:90.,original,desired:original,
            displacement:0.,hand,moved:false,held:true})
    }
    pub(in super::super) fn aux_hover164(&self,kind:Target,hit:Vec3)->Option<(Vec3,egui::Vec2)>{
        let g=self.aux_probe164(kind,hit)?;
        Some((self.aux_anchor164(g.object,g.picked),g.axis*if g.original>=0.5{-1.}else{1.}))
    }
}
