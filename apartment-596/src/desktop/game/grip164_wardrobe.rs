//! Wardrobe-specific physical LMB slide adapter. Ordinary E/interlock stays in Room::act.
use super::{Object,Room,Vec3,egui};
use super::super::{vec3,wardrobe_doors::{Part,Positions,SETTLED}};

const EPS:f32=0.0001;

fn jamb(obj:Object)->Option<Vec3>{
    match obj{
        Object::Closet=>Some(vec3(2.235,1.16,0.709)),
        Object::ClosetRight=>Some(vec3(2.235,1.16,2.620)),
        _=>None,
    }
}

fn axis(part:Part)->Vec3{
    match part{Part::Left=>Vec3::Z,Part::Right=>Vec3::NEG_Z,Part::Shoe|Part::Valet=>Vec3::NEG_X}
}

fn envelope(part:Part,p:f32)->(Vec3,Vec3){
    // Match moving-pick leaf boxes from aim_along plus the protruding hardware.
    // Tray envelope is the measured physical wood, full z width and mounted handles.
    match part{
        Part::Left=>(vec3(1.971,0.088,0.655+p),vec3(2.106,2.228,1.669+p)),
        Part::Right=>(vec3(2.085,0.090,1.663-p),vec3(2.194,2.226,2.677-p)),
        Part::Shoe=>(vec3(2.263-0.20*p,0.216,1.732),vec3(2.742-0.20*p,0.520,2.644)),
        Part::Valet=>(vec3(2.334-0.213*p,0.913,1.194),vec3(2.747-0.213*p,1.027,1.626)),
    }
}

fn overlap_depth(lo:Vec3,hi:Vec3,alo:Vec3,ahi:Vec3)->f32{
    let d=(hi.min(ahi)-lo.max(alo)).min_element();
    d.max(0.)
}

fn clear_actor(part:Part,from:f32,to:f32,alo:Vec3,ahi:Vec3)->bool{
    let (a,b)=envelope(part,from);
    let (c,d)=envelope(part,to);
    if overlap_depth(a.min(c),b.max(d),alo,ahi)<=EPS{return true;}
    // A pre-existing overlap can be moved away from, never deepened or crossed.
    let old=overlap_depth(a,b,alo,ahi);
    let new=overlap_depth(c,d,alo,ahi);
    old>EPS && new+EPS<old
}

fn ready(state:&Positions,part:Part,opening:bool,left:bool,right:bool)->bool{
    // Small machine-rounding noise should not block a hand. Never move another
    // object in response to LMB. E still performs its ordinary multi-step sequence.
    let pos=Positions{left:if state.left<=EPS{0.}else{state.left},right:if state.right<=EPS{0.}else{state.right},
        shoe:if state.shoe<=EPS{0.}else{state.shoe},valet:if state.valet<=EPS{0.}else{state.valet}};
    if pos.prerequisite(part,opening).is_some(){return false;}
    match part{
        Part::Shoe=>right && pos.right>=SETTLED && pos.left<=EPS,
        Part::Valet=>left && pos.left>=SETTLED && pos.right<=EPS,
        _=>true,
    }
}

impl Room {
    pub(super) fn wardrobe_is_jamb164(&self,obj:Object,picked:Vec3)->bool{
        jamb(obj).is_some_and(|point| picked.x>2.200 && (picked.z-point.z).abs()<=0.065)
    }

    pub(super) fn wardrobe_grip164(&self,obj:Object,picked:Vec3)->Vec3{
        if self.wardrobe_is_jamb164(obj,picked){
            let point=jamb(obj).expect("wardrobe jamb");
            // The original position recorded at mouse down keeps the anchor
            // stable while the moving grip comes out from behind the front track.
            point
        }else{self.wardrobe_grip(obj)}
    }

    pub(super) fn wardrobe_value164(&self,obj:Object)->f32{
        match Room::wardrobe_part(obj).expect("wardrobe drag"){
            Part::Left=>self.slide,
            Part::Right=>self.closet_right_slide,
            Part::Shoe=>self.wardrobe_shoe_slide,
            Part::Valet=>self.wardrobe_valet_slide,
        }
    }

    pub(super) fn wardrobe_axis164(&self,obj:Object)->egui::Vec2{
        let part=Room::wardrobe_part(obj).expect("wardrobe drag");
        let world=axis(part);
        let r=self.rotation();
        let p=egui::vec2(world.dot(r*Vec3::X),-world.dot(r*Vec3::Y));
        match part{
            // Pull towards you = down, as in all of the PC and kitchen drawers.
            Part::Shoe|Part::Valet=>egui::vec2(0.,1.),
            _ if p.length_sq()>0.025=>p.normalized(),
            _=>egui::vec2(if world.dot(r*Vec3::X)<0. {-1.}else{1.},0.),
        }
    }

    pub(super) fn wardrobe_allow164(&self,obj:Object,from:f32,to:f32)->bool{
        if !from.is_finite() || !to.is_finite() || !(0.0..=1.0).contains(&from) || !(0. ..=1.).contains(&to){return false;}
        if (to-from).abs()<=f32::EPSILON{return true;}
        let Some(part)=Room::wardrobe_part(obj) else{return false;};
        if self.wardrobe_pending.is_some(){return false;}
        let positions=Positions{left:self.slide,right:self.closet_right_slide,
            shoe:self.wardrobe_shoe_slide,valet:self.wardrobe_valet_slide};
        if !ready(&positions,part,to>from,self.closet_open,self.closet_right_open){return false;}
        let eye=self.eye;
        // Body column reaches down to the floor, even when the screen ray is high.
        if !clear_actor(part,from,to,vec3(eye.x-0.20,0.,eye.z-0.20),vec3(eye.x+0.20,eye.y+0.12,eye.z+0.20)){
            return false;
        }
        if self.has_resident {
            let (_,p,h)=self.resident.volume(self.interactions.frame.as_deref());
            let h=vec3(h.x.max(0.22),h.y,h.z.max(0.22));
            if !clear_actor(part,from,to,p-h,p+h){return false;}
        }
        true
    }

    pub(super) fn wardrobe_write164(&mut self,obj:Object,next:f32,settled:bool){
        let next=next.clamp(0.,1.);
        let (place,open)=match Room::wardrobe_part(obj).expect("wardrobe drag"){
            Part::Left=>(&mut self.slide,&mut self.closet_open),
            Part::Right=>(&mut self.closet_right_slide,&mut self.closet_right_open),
            Part::Shoe=>(&mut self.wardrobe_shoe_slide,&mut self.wardrobe_shoe_open),
            Part::Valet=>(&mut self.wardrobe_valet_slide,&mut self.wardrobe_valet_open),
        };
        *place=next;
        if settled{*open=next>=0.5;}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn opposite_track_and_drawers_keep_their_prerequisites(){
        let p=Positions{left:0.,right:1.,shoe:1.,valet:0.};
        assert!(!ready(&p,Part::Right,false,false,true));
        assert!(!ready(&p,Part::Left,true,false,true));
        assert!(ready(&p,Part::Shoe,false,false,true));
        assert!(!ready(&p,Part::Valet,true,false,true));
        let p=Positions{left:1.,right:0.,shoe:0.,valet:1.};
        assert!(!ready(&p,Part::Left,false,true,false));
        assert!(!ready(&p,Part::Right,true,true,false));
        assert!(ready(&p,Part::Valet,false,true,false));
    }
    #[test]
    fn swept_volume_detects_body_between_endpoints_and_allows_safe_aisle(){
        let a=vec3(1.93,0.,1.775);let b=vec3(2.055,1.7,1.84);
        assert!(!clear_actor(Part::Left,0.,1.,a,b));
        assert!(clear_actor(Part::Left,0.,1.,a-Vec3::X*0.2,b-Vec3::X*0.2));
        let a=vec3(2.07,0.,1.90);let b=vec3(2.17,1.7,2.25);
        assert!(!clear_actor(Part::Shoe,0.,1.,a,b));
        assert!(clear_actor(Part::Shoe,1.,0.,a,b));
    }
}
