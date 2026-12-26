//! Geometry/state adapter for the existing kitchen cabinet and freezer-tray actions.
use super::super::{kitchen_cabinets::Cabinets,fridge_stock::Stock,Object,Room,Vec3};
use eframe::egui;

impl Room {
    pub(super) fn kitchen_grip164(&self,obj:Object)->Vec3 {
        match obj {
            Object::KitchenCabinet(i @ 0..=4)=>self.kitchen.cabinets.grip(i),
            Object::FreezerTray(i @ 0..=2)=>self.kitchen.stock.grip(i),
            _=>unreachable!("not a kitchen grip164 fixture"),
        }
    }
    pub(super) fn kitchen_value164(&self,obj:Object)->f32 {
        match obj {
            Object::KitchenCabinet(i @ 0..=4)=>self.kitchen.cabinets.position[i],
            Object::FreezerTray(i @ 0..=2)=>self.kitchen.stock.slide[i],
            _=>unreachable!("not a kitchen grip164 fixture"),
        }
    }
    pub(super) fn kitchen_axis164(&self,obj:Object)->egui::Vec2 {
        let Object::KitchenCabinet(i @ 0..=4)=obj else {
            // Pull down and push up, like the room's other linear drawers.
            return egui::vec2(0.,1.);
        };
        // Derive the opening direction from the exact authored grip path for
        // each hinge. Temporary state avoids duplicating angles or pivots.
        let mut pose=Cabinets::default();
        let at=self.kitchen.cabinets.position[i];
        pose.position[i]=(at-0.006).max(0.);
        let first=pose.grip(i);
        pose.position[i]=(at+0.006).min(1.);
        let world=(pose.grip(i)-first).normalize_or_zero();
        let camera=self.rotation();
        let screen=egui::vec2(world.dot(camera*Vec3::X),-world.dot(camera*Vec3::Y));
        if screen.length_sq()>0.04 {screen.normalized()} else {
            egui::vec2(0.,if world.dot(camera*Vec3::Z)>=0. {1.}else{-1.})
        }
    }
    pub(super) fn kitchen_allow164(&self,obj:Object,from:f32,to:f32)->bool {
        if !from.is_finite() || !(0. ..=1.).contains(&to){return false;}
        match obj {
            Object::KitchenCabinet(i @ 0..=4)=>{
                // Shared with discrete E. A single sampled sweep gates both
                // capture and movement; it checks the player and resident.
                self.cabinet_can_move(i,to)
            }
            Object::FreezerTray(i @ 0..=2)=>{
                let stock=&self.kitchen.stock;
                // Reuse the authored lower-door threshold and one-open-tray
                // rule instead of duplicating either constant. A tray graph
                // cannot be grabbed through a partially open outer door.
                if self.decor.visible || !stock.targets(self.kitchen.doors).any(|(hit,_,_)|hit==obj) {
                    return false;
                }
                if to<=from {return true;} // Retracting shrinks the swept volume.
                let mut next=Stock::default();
                next.slide[i]=to;
                let Some((c,h))=next.drawer_box(i) else{return true;};
                let clear=|p:Vec3,r:f32|(p.x-c.x).abs()>h.x+r || (p.z-c.z).abs()>h.z+r;
                clear(self.eye,0.19) && (!self.has_resident || clear(self.resident.position,0.25))
            }
            _=>false,
        }
    }
    pub(super) fn kitchen_write164(&mut self,obj:Object,next:f32,_settled:bool) {
        // Both receivers use the same travel scalar for rendering, collision,
        // and hit targets; neither has a second boolean to synchronize.
        if !next.is_finite() {return;}
        let next=next.clamp(0.,1.);
        match obj {
            Object::KitchenCabinet(i @ 0..=4)=>self.kitchen.cabinets.position[i]=next,
            Object::FreezerTray(i @ 0..=2)=>self.kitchen.stock.slide[i]=next,
            _=>unreachable!("not a kitchen grip164 fixture"),
        }
    }
}
