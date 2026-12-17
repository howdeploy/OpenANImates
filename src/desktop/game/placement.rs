//! A prop's rest, grip, targeting and projected footprint share the same socket.
use super::{Action, Mat4, Object, Room, TABLE, Vec3, russian, smooth, vec3};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke, vec2};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Surface { Desk, Table, Cabinet, Dining, Kitchen }

pub(super) const PLACES: [Surface; 5] = [Surface::Desk, Surface::Table, Surface::Cabinet,Surface::Dining,Surface::Kitchen];
pub(super) const LANDINGS:usize=super::phone::SPOTS.len()+PLACES.len();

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
pub(super) struct BodySpace(Vec<(Vec3,f32)>,#[cfg(all(windows,feature="vr"))] pub(super) Vec<(Vec3,f32)>);

impl BodySpace {
    // PC props use generous clearance. For VR the joint itself supplies the padding.
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_spheres(&self)->impl Iterator<Item=(Vec3,f32)> + '_ {
        let detailed=!self.1.is_empty();
        let spheres=if detailed {&self.1} else {&self.0};
        spheres.iter().map(move |&(p,r)| (p,r*if detailed {1.} else if r>0.14 {0.72} else if r>=0.13 {1.0} else {0.82}))
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_step(&self,eye:Vec3,next:Vec3)->Option<bool>{
        if self.0.is_empty() && self.1.is_empty(){return None;}
        let clearance=|p:Vec3| self.vr_spheres().map(|(c,r)|{
            let d=p-c;
            d.x.hypot(d.z)-r
        }).fold(f32::INFINITY,f32::min);
        let gap=clearance(next);
        Some(gap>=0.105 || gap>clearance(eye))
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_surface_point(&self,point:Vec3,radius:f32)->Option<(Vec3,f32)> {
        self.vr_spheres().filter_map(|(centre,r)|{
            let d=point-centre;
            let gap=d.length()-r-radius;
            (gap<=0.009).then(|| (centre+d.normalize_or_zero()*r,gap.abs()))
        }).min_by(|a,b|a.1.total_cmp(&b.1))
    }

    pub fn update(&mut self,model:&super::Model,transform:Mat4,eye:Vec3) {
        use crate::Target::*;
        self.0.clear();
        #[cfg(all(windows,feature="vr"))]
        self.1.clear();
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
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self { Self::Desk => "desk", Self::Table => "coffee_table", Self::Cabinet => "bed_cabinet",
            Self::Dining=>"dining_table",Self::Kitchen=>"kitchen" }
    }

    pub fn remote(self) -> Vec3 {
        match self {
            Self::Desk => vec3(0.984,0.7925,-2.16),
            Self::Table => TABLE+vec3(-0.297,0.0125,0.184),
            Self::Cabinet => vec3(-2.569,1.331,2.104),
            Self::Dining => vec3(-1.217,0.791,6.035),
            Self::Kitchen => vec3(-3.39,0.9405,6.815),
        }
    }

    pub fn cup(self, slide: f32) -> Vec3 {
        match self {
            Self::Desk => vec3(0.45+0.29*slide,0.845-0.006*slide,-2.21),
            Self::Table => TABLE+vec3(-0.283,0.059,-0.109),
            Self::Cabinet => vec3(-2.548,1.3775,2.44),
            Self::Dining => vec3(-1.201,0.8375,6.437),
            Self::Kitchen => vec3(-3.388,0.987,6.244),
        }
    }

    pub fn facing(self, eye: Vec3, desk: Vec3) -> Vec3 {
        match self { Self::Desk => desk, Self::Table => TABLE, Self::Cabinet | Self::Kitchen => eye-Vec3::X,
            Self::Dining=>vec3(-1.568,0.78,6.252) }
    }

    pub fn object(self) -> Object {
        match self { Self::Desk => Object::Desk, Self::Table => Object::CoffeeTable, Self::Cabinet => Object::BedCabinet,
            Self::Dining=>Object::DiningTable, Self::Kitchen=>Object::Kitchen }
    }
}

impl Room {
    fn sockets(&self) -> impl Iterator<Item=Socket> + '_ {
        // Phone footprints come first, followed by any mug held in the other hand.
        let phone=super::phone::SPOTS.into_iter().take(if self.phone.held {super::phone::SPOTS.len()} else {0})
            .map(|(object,at)|Socket{object,at,action:Action::SetPhone});
        let props=PLACES.into_iter().filter_map(move |place| {
            let (at,action)=if self.remote.held {(place.remote(),Action::SetRemote)}
                else if self.drink.held && self.drink.service.is_none() {(place.cup(self.mug),Action::SetCup)}
                else {return None;};
            Some(Socket{object:place.object(),at,action})
        });
        phone.chain(props)
    }

    pub(super) fn placements(&self, object:Object) -> impl Iterator<Item=Action> + '_ {
        self.sockets().filter_map(move |s|
            (s.object==object && self.eye.distance(s.at)<=self.settings.reach_m).then_some(s.action))
    }

    pub(super) fn can_place(&self, object: Object) -> bool {
        self.placements(object).next().is_some()
    }

    // The projected chevron sits above the real surface. A ray aimed at
    // its centre can pass just above the cabinet or hit something behind it.
    pub(super) fn aimed_marker(&self, hit:Option<Object>, distance:f32)->Option<(Object,Action)> {
        if !(self.remote.held || self.drink.held || self.phone.held) { return None; }
        let ray=self.rotation()*-Vec3::Z;
        let mut closest=6.6;
        let mut result=None;
        for socket in self.sockets() {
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

    // Preview the whole room, but only the near, targeted socket accepts E.
    pub(super) fn landings(&self) -> [[f32;4];LANDINGS] {
        if !(self.remote.held || self.drink.held || self.phone.held) || self.phone.focus>0.
            || self.remote.inspecting() || self.airtime>0. || self.motion.is_some()
            || self.panel_open() || self.wheel.is_some() || !self.pointer.looking() {
            return [[0.;4];LANDINGS];
        }
        let (hit,distance)=self.aim(true);
        let aimed=self.aimed_marker(hit,distance);
        let mut slots=[[0.;4];LANDINGS];
        for (slot,socket) in slots.iter_mut().zip(self.sockets()) {
            if super::home::zone(socket.at)!=super::home::zone(self.eye) { continue; }
            let d=self.eye.distance(socket.at);
            let near=d<=self.settings.reach_m;
            let selected=aimed.map_or(hit==Some(socket.object),|pair|pair==(socket.object,socket.action));
            let intensity=if near && selected { 1. }
                else if near { 0.72 } else { 0.48*smooth(((6.6-d)/1.8).clamp(0.,1.)) };
            *slot=socket.base().extend(intensity).to_array();
        }
        slots
    }

    pub(super) fn placement_hud(&self, p: &egui::Painter, rect: Rect, matrix: Mat4) {
        for [x,y,z,alpha] in self.landings() {
            if alpha<=0.01 { continue; }
            let clip=matrix*vec3(x,y+0.087+0.008*(self.clock*3.6).sin(),z).extend(1.);
            if clip.w<0.15 || clip.x.abs()>clip.w || clip.y.abs()>clip.w { continue; }
            let pos=rect.center()+vec2(clip.x*rect.width(),-clip.y*rect.height())*(0.5/clip.w);
            let near=alpha>0.5;
            let r=if near { 9. } else { 6.5 };
            let ink=if near { Color32::from_rgb(146,255,225) } else { Color32::from_rgb(205,228,235) };
            let ink=ink.gamma_multiply((alpha*1.95).min(1.));
            p.circle_filled(pos,r+2.,Color32::from_black_alpha((alpha*240.).min(188.) as u8));
            p.circle_stroke(pos,r,Stroke::new(1.1_f32,ink));
            let arrow=|x: f32,y: f32| pos+vec2(x,y)*r;
            for x in [-0.46,0.46] {
                p.line_segment([arrow(x,-0.13),arrow(0.,0.31)],Stroke::new(1.7_f32,ink));
            }
            if !near && pos.distance(rect.center())<60. {
                let text=if russian() { "Подойди ближе" } else { "Move closer" };
                let at=pos-vec2(0.,25.);
                p.rect_filled(Rect::from_center_size(at,vec2(132.,23.)),6.,Color32::from_black_alpha(167));
                p.text(at,Align2::CENTER_CENTER,text,FontId::proportional(13.),ink);
            }
        }
    }
}
