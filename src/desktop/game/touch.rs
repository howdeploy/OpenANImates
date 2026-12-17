//! The reticle is a ray through the centre of the perspective camera. In the
//! rig's camera-aligned plane all points along that ray share a single pixel.
//! This lets the usual alpha masks, cloth picking and grab solver work here.
use super::{Mat4, Model, Room, Vec3, Quat, vec3, interior::palm_frame};
use super::super::{App, BathLook, Resource, View, input_mask, nylon};
use crate::Target;
use eframe::egui::{self, Pos2, Rect, Vec2};
use std::time::{Duration,Instant};

// Only room contacts have foley. A stroke needs actual travel across the surface.
#[derive(Default)]
pub(super) struct Foley {
    last: Option<Instant>,
    last_move: Option<Instant>,
    travel: f32,
    pulled: bool,
    reaction: bool,
    last_voice: Option<Instant>,
}

impl Foley {
    pub fn begin(&mut self, target: Target) -> Option<&'static str> {
        self.travel=0.;
        self.last_move=None;
        self.pulled=false;
        self.reaction=target.is_limb();
        let cue=match target {
            Target::Stocking{..}=>"NylonPinch",
            Target::Hem(_)=>"ClothGrip",
            t if t.is_limb()=>"HumanGrip",
            _=>return None,
        };
        if self.last.is_some_and(|t| t.elapsed()<Duration::from_millis(330)) {
            return None;
        }
        self.last=Some(Instant::now());
        Some(cue)
    }

    fn motion(&mut self, hand: &Hand, metres: f32) -> Option<&'static str> {
        let (cue,travel,delay)=match hand.target {
            Target::Head=>("StrokeHair",0.045,760),
            t if t.is_limb() && hand.last_brush.is_some()=>("StrokeHair",0.045,760),
            Target::Torso|Target::Backside|Target::Breast{..}=>(hand.stroke,0.053,810),
            Target::Hem(_)|Target::Stocking{..} if !self.pulled=>("StrokeCloth",0.085,290),
            _=>return None,
        };
        if metres<0.00012 { return None; }
        let now=Instant::now();
        if self.last_move.replace(now).is_some_and(|t| now.duration_since(t)>Duration::from_millis(190)) {
            self.travel=0.;
        }
        self.travel+=metres;
        if self.travel<travel || self.last.is_some_and(|t| now.duration_since(t)<Duration::from_millis(delay)) {
            return None;
        }
        self.last=Some(now);
        self.travel=0.;
        self.pulled=hand.pinch();
        Some(cue)
    }
}

impl Room {
    pub(in crate::ui) fn puzzled_voice(&mut self, speech_busy:bool) {
        if !std::mem::take(&mut self.foley.reaction) || speech_busy ||
            self.foley.last_voice.is_some_and(|at| at.elapsed()<Duration::from_secs(40)) { return; }
        let Some(audio)=&self.audio else { return };
        let mut source=self.resident.centre()+Vec3::Y*1.48;
        if self.resident.bed>0. { source=vec3(super::COMPANION_HIPS.x,0.84,1.305); }
        self.foley.last_voice=Some(Instant::now());
        audio.play("Murmur",source);
    }
}

fn joint_axes(model: &Model, target: Target) -> Quat {
    match target {
        Target::LeftHand => model.limb_axes[0],
        Target::RightHand => model.limb_axes[1],
        Target::LeftFoot => model.limb_axes[2],
        Target::RightFoot => model.limb_axes[3],
        Target::Head => model.head_axes.unwrap_or_default(),
        _ => Quat::IDENTITY,
    }
}

const HEAD_CENTER: f32 = 0.059;
const CROWN_MIN: f32 = 0.57;

// A tangent plane at the picked point, transported with the head. Measuring
// the sweep here excludes the avatar's own nod and the player's camera angle.
struct Crown {
    start: Vec3,
    tangent: Quat,
    radius: f32,
    direction: Vec3,
    sampled: Vec3,
}

impl Crown {
    fn new(model: &Model, view: View, hit: Vec3, metres: f32) -> Option<Self> {
        let basis = joint_axes(model, Target::Head);
        let offset = basis.inverse() * (hit - model.anchor(Target::Head)?) - Vec3::Y * (HEAD_CENTER * metres);
        let mut start = offset.try_normalize()?;
        // Face materials can share the head bone with every hair strand.
        // A click below the brow or on a long ponytail is not a crown hit.
        if start.y<0.24 || offset.length()>0.235*metres { return None; }
        start=Self::cap(start);
        let camera = basis.inverse() * view.rot().inverse();
        let tangent = Quat::from_rotation_arc(camera * Vec3::Z, start) * basis.inverse();
        let radius=offset.length().clamp(0.086*metres,0.184*metres);
        Some(Self { start, tangent, radius, direction: start, sampled: start })
    }

    fn cap(ray:Vec3)->Vec3 {
        // Leave extra space for the thumb and heel of the palm above the face.
        let floor=CROWN_MIN+0.19*ray.z.max(0.);
        if ray.y>=floor { return ray; }
        let flat=vec3(ray.x,0.,ray.z).try_normalize().unwrap_or(Vec3::X);
        flat*(1.-floor*floor).sqrt()+Vec3::Y*floor
    }

    fn move_to(&mut self, delta: Vec3) -> f32 {
        let arc = self.tangent * delta;
        let angle = (arc.length() / self.radius).min(1.19);
        let ray = Self::cap(self.start * angle.cos() + arc.normalize_or_zero() * angle.sin());
        let distance = self.direction.distance(ray) * self.radius;
        self.direction = ray;
        distance
    }
}

// A bath touch follows the visible skin or hair without dragging the skeleton.
struct Brush {
    face:usize,
    weights:[f32;3],
    nearby:Vec<usize>,
}

impl Brush {
    fn new(model:&Model,face:usize,hit:Vec3,metres:f32)->Option<Self> {
        let [a,b,c]=model.faces.get(face)?.vertices;
        let (_,weights)=super::super::rig::closest_point_on_triangle(hit,a,b,c);
        let radius=(0.16*metres).powi(2);
        let nearby=model.faces.iter().enumerate().filter_map(|(i,f)|
            (f.color.a()!=0 && f.vertices.iter().any(|v|v.distance_squared(hit)<radius)).then_some(i)).collect();
        Some(Self {face,weights,nearby})
    }

    fn origin(&self,model:&Model)->Option<Vec3> {
        let [a,b,c]=model.faces.get(self.face)?.vertices;
        let [x,y,z]=self.weights;
        Some(a*x+b*y+c*z)
    }
}

fn stroke_sound(model:&Model, face:Option<usize>, bath:bool)->&'static str {
    let tag=face.and_then(|i|model.fragment_faces.get(i));
    if tag.is_some_and(|f|f.hair) {"StrokeHair"}
    else if tag.is_some_and(|f|f.skin) {"StrokeSkin"}
    else if face.and_then(|i|model.faces.get(i)).is_some_and(|f|f.target==Some(Target::Head)) {"StrokeHair"}
    else if bath && tag.is_none() {"StrokeSkin"}
    else {"StrokeCloth"}
}

pub(super) struct Hand {
    side: super::HandSide,
    target: Target,
    stroke: &'static str,
    hit: Vec3,
    hit_normal: Vec3,
    normal: Vec3,
    start_axes: Quat,
    crown: Option<Crown>,
    brush: Option<Brush>,
    last_brush: Option<(Vec3, f32, u64)>,
    tangent: Vec3,
    release_pending: bool,
    fabric: Option<Vec3>,
    stress: f32,
    pub(super) stroking: bool,
    anchor: Option<Vec3>,
    delta: Vec3,
    grab_view: View,
    look_origin: Vec2,
    look_offset: Vec2,
    screen_start: Pos2,
    metres: f32,
    pub point: Vec3,
    pub held: bool,
    pub amount: f32,
    reached: bool,
}

impl Hand {
    pub fn pinch(&self) -> bool {
        matches!(self.target,Target::Hem(_)|Target::Stocking{..})
    }

    pub fn target(&self) -> Target {
        self.target
    }

    pub fn brushing(&self)->bool { self.brush.is_some() }

    fn limb_contact(&self, model: &Model) -> Option<(Vec3, Vec3)> {
        let turn = joint_axes(model, self.target) * self.start_axes.inverse();
        let point = model.anchor(self.target)? + turn * (self.hit - self.anchor?);
        Some((point, turn * self.hit_normal))
    }

    fn surface_contact(&self,model:&Model,origin:Vec3,faces:&[usize])->(Vec3,Vec3,Option<usize>) {
        let n=self.hit_normal;
        let drag=self.delta-n*n.dot(self.delta);
        let aim=origin+drag.clamp_length_max(0.103*self.metres);
        let mut best=(0.088*self.metres).powi(2);
        let mut contact=(origin,n,None);
        for &i in faces {
            let Some(face)=model.faces.get(i) else {continue;};
            let [a,b,c]=face.vertices;
            let Some(mut normal)=(b-a).cross(c-a).try_normalize() else {continue};
            if normal.dot(n)<0. { normal = -normal; }
            if normal.dot(n)<0.32 { continue; }
            let (point,_)=super::super::rig::closest_point_on_triangle(aim,a,b,c);
            let d=point.distance_squared(aim);
            if d<best {
                best=d;
                contact=(point,n.lerp(normal,0.65).normalize_or_zero(),Some(i));
            }
        }
        contact
    }

    // Dragging a held hand across the hair uses the solved contact in the
    // head's frame. Overlapping silhouettes do not establish contact in 3D.
    fn brush_point(&self, model: &Model) -> Option<Vec3> {
        let (point, _) = self.limb_contact(model)?;
        let axes = joint_axes(model, Target::Head);
        let relative = axes.inverse() * (point - model.anchor(Target::Head)?) / self.metres;
        let offset = relative - Vec3::Y * HEAD_CENTER;
        (offset.y >= CROWN_MIN*offset.length() && offset.length()>=0.064 && offset.length()<=0.19)
            .then(|| offset.normalize())
    }

    pub fn pose(&self,room:&Room) -> (Mat4,[f32;4]) {
        let slap=self.target==Target::Backside && !self.stroking;
        let amount=super::smooth(self.amount);
        let camera=room.rotation();
        let side=self.side.sign();
        let palm=room.eye+camera*vec3(0.23*side,-0.36,-0.25);
        let toward=(palm-self.point).try_normalize().unwrap_or(camera*Vec3::Z);
        let n=self.normal.try_normalize().unwrap_or(camera*Vec3::Z);
        let pinch=self.pinch();
        let head=self.target==Target::Head;
        let chest=matches!(self.target,Target::Breast{..});
        let (rotation,pad,gesture) = if pinch {
            let axis=(0.60*n+0.40*toward).normalize_or_zero();
            let axis=axis.try_normalize().unwrap_or(n);
            let wrist=Quat::from_rotation_arc(camera*Vec3::Z,axis)*camera
                *Quat::from_rotation_z((-0.49-0.18*self.stress)*side);
            (wrist,Vec3::ZERO,0.56+0.44*self.stress)
        } else {
            let rot=palm_frame(n,self.tangent);
            let (pad, style) = match self.target {
                Target::LeftHand | Target::RightHand => (vec3(0.021,-0.034,0.061), 5.),
                Target::LeftFoot | Target::RightFoot => (vec3(0.020,-0.033,0.058), 6.),
                _ if head => (vec3(0.021,-0.019,0.077), 3.),
                _ if chest => (vec3(0.021,-0.024,0.071), 2.),
                _ => (vec3(0.021,-0.018,0.071), if slap { 4. } else { 0. }),
            };
            (rot,pad*vec3(side,1.,1.),style)
        };
        let arc=4.*amount*(1.-amount);
        let wrist=camera.slerp(rotation,amount);
        let place=self.point-wrist*pad+if pinch {n*0.003} else {Vec3::ZERO};
        let mut position=place+(palm-place).clamp_length_max(0.21)*(1.-amount);
        if slap && !self.held {
            position+=arc*(camera*Vec3::X*(0.21*side)+n*0.125);
        } else if head {
            position+=(Vec3::Y*0.071+n*0.050+camera*Vec3::X*(side*0.046))*arc;
        } else if self.target.is_limb() {
            position+=(n*0.071+camera*Vec3::X*(side*0.041))*arc;
        } else {
            position+=n*0.047*arc;
        }
        (Mat4::from_rotation_translation(wrist,position)*self.side.mirror(),
            [if pinch { 22. } else { 21. },amount,gesture,side])
    }

    pub fn follow(&mut self, model: &Model, transform: Mat4, eye: Vec3, camera: Quat, dt: f32) -> bool {
        let slap=self.target==Target::Backside;
        if self.reached && !self.held {
            self.amount = (self.amount-dt/if slap { 0.23 } else { 0.22 }).max(0.);
        } else {
            let duration = if slap { 0.132 } else if self.target.is_limb() { 0.15 } else { 0.116 };
            self.amount = (self.amount+dt/duration).min(1.);
        }
        let anchor = model.anchor(self.target);
        let shift = self.anchor.zip(anchor).map(|(a,b)| b-a);
        let mut normal=self.hit_normal;
        let local = match self.target {
            Target::Head => {
                if let (Some(surface), Some(pivot)) = (&self.crown, anchor) {
                    let axes = joint_axes(model, Target::Head);
                    normal = axes * surface.direction;
                    pivot + axes * (Vec3::Y * (HEAD_CENTER*self.metres) + surface.direction * surface.radius)
                } else { self.hit + shift.unwrap_or_default() + self.delta }
            }
            t if t.is_limb() => {
                let (point, n) = self.limb_contact(model).unwrap_or((self.hit + self.delta, normal));
                normal = n;
                point
            }
            Target::Breast{..} => self.hit+shift.unwrap_or_default()+self.delta*0.37
                -normal*(0.006*self.metres*self.amount),
            Target::Backside|Target::Torso=>{
                let (origin,faces)=if let Some(brush)=&self.brush {
                    (brush.origin(model).unwrap_or(self.hit),&brush.nearby)
                } else {
                    (self.hit+shift.unwrap_or_default(),&model.rear_faces)
                };
                let (point,n,face)=self.surface_contact(model,origin,faces);
                if face.is_some() {self.stroke=stroke_sound(model,face,self.brushing());}
                normal=n;
                point
            }
            Target::Stocking{..} => self.fabric.unwrap_or(self.hit+shift.unwrap_or(self.delta)),
            _ => self.hit+shift.unwrap_or(self.delta),
        };
        let goal = transform.transform_point3(local);
        let k=(1.-(-58.*dt).exp())*if self.reached && !self.held { super::smooth(self.amount) } else { 1. };
        let next = transform.transform_vector3(normal).try_normalize().unwrap_or(self.normal);
        self.normal = self.normal.lerp(next, k).try_normalize().unwrap_or(next);
        self.point=self.point.lerp(goal,k);
        // Carry the wrist direction over the surface normal. At a head-on
        // angle the projected forearm collapses and cannot define a roll.
        let side = self.side.sign();
        let n = self.normal;
        let plane = |v: Vec3| v - n * n.dot(v);
        let old = plane(self.tangent).try_normalize().unwrap_or_else(|| n.any_orthonormal_vector());
        let bias = camera * vec3(0.31 * side, -0.22, 0.);
        let reach = (eye + camera * vec3(0.23*side,-0.36,-0.25) - self.point).normalize_or_zero();
        let preferred = if self.target==Target::Head {
            let axes=joint_axes(model,Target::Head);
            let up=transform.transform_vector3(axes*Vec3::Y).normalize_or_zero();
            let lateral=camera*Vec3::X;
            lateral*side*0.55+reach*0.81+up*0.12
        } else if matches!(self.target,Target::Torso|Target::Backside|Target::Breast{..}) {
            // Keep the wrist below and outside the contact, including when
            // looking down at the hip or leaning over the bath.
            let up=body_up(model,transform);
            let outward=up.cross(n)*side;
            let sweep=if slap && !self.stroking {0.72} else {0.38};
            outward*sweep-up+reach*0.22
        } else { reach + bias };
        let arm = plane(preferred);
        let roll = n.dot(old.cross(arm)).atan2(old.dot(arm));
        let limit = dt * 10. * (arm.length() * 4.).min(1.);
        self.tangent = Quat::from_axis_angle(n, roll.clamp(-limit,limit)) * old;
        let contact = !self.reached && self.amount>=1.;
        self.reached |= contact;
        contact
    }
}

fn pixel(view: View, local: Vec3) -> Pos2 {
    let v = view.rot()*local;
    view.center+egui::vec2(v.x,-v.y)*view.scale
}

fn crown(model: &Model, view: View) -> Option<(Pos2,f32)> {
    let head = model.anchor(Target::Head)?;
    let up = model.head_axes.unwrap_or_default()*Vec3::Y;
    Some((pixel(view,head+up*(0.08*model.metre)),(0.13*model.metre*view.scale).max(1.)))
}

impl Room {
    #[cfg(windows)]
    pub(super) fn mouse_head_contact(&self) -> bool {
        !self.vr_active() && self.hand.as_ref().is_some_and(|h| h.held && h.target == Target::Head)
    }

    pub(in crate::ui) fn holding(&self) -> bool {
        self.hand.as_ref().is_some_and(|h| h.held)
    }

    pub(in crate::ui) fn brushing(&self)->bool {
        self.hand.as_ref().is_some_and(|h|h.held && h.brushing())
    }

    pub(in crate::ui) fn scene_contact(&self)->Option<(Target,Vec3)> {
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active() {return self.vr.contact;}
        let h=self.hand.as_ref().filter(|h|h.held && h.reached)?;
        Some((h.target,h.fabric.unwrap_or(h.hit+h.delta)))
    }

    // Measure drag in the original tangent plane. Rotating the camera must
    // never register as another stroke or pull the held bone towards the eye.
    pub(super) fn gesture_camera(&mut self, input: &egui::InputState, dt: f32) {
        let mouse=input.pointer.motion().unwrap_or_else(|| input.pointer.delta());
        let delta=-mouse*self.settings.mouse_sensitivity;
        let current=egui::vec2(self.yaw,self.pitch);
        let next=if let Some(h)=self.hand.as_mut().filter(|h| h.held) {
            let travel=h.grab_view.rot()*h.delta/h.metres;
            let dead_zone=|v: f32| v.signum()*(v.abs()-0.026).max(0.);
            let follow=egui::vec2(-dead_zone(travel.x),dead_zone(travel.y))*0.72;
            let limit=egui::vec2(1.14,0.82);
            if input.modifiers.shift {
                h.look_offset=(current+delta-h.look_origin).clamp(-limit,limit)-follow;
                h.look_origin+follow+h.look_offset
            } else {
                let goal=h.look_origin+(follow+h.look_offset).clamp(-limit,limit);
                current+(goal-current)*(1.-(-12.*dt).exp())
            }
        } else if let Some(m)=self.motion.as_ref() {
            if matches!(m.action,super::Action::Sit|super::Action::SitRim|super::Action::Soak|super::Action::Rest|super::Action::Lie|
                super::Action::LieAlone|super::Action::Stand|super::Action::ScootIn|super::Action::ScootOut) { return; }
            let start=egui::vec2(m.angles[0],m.angles[1]);
            let limit=egui::vec2(1.02,0.69);
            start+(current+delta-start).clamp(-limit,limit)
        } else if self.task_lamp.dragging && input.modifiers.shift {
            current+delta
        } else { return; };
        self.yaw=next.x;
        self.pitch=next.y.clamp(-1.42,1.42);
        if self.seat.is_some() { self.clamp_seated_view(); }
    }

    pub(in crate::ui) fn follow_fabric(&mut self, grip:Option<(Vec3,f32)>) {
        if let Some(h)=self.hand.as_mut().filter(|h| h.held) {
            h.fabric=grip.map(|g| g.0);
            h.stress=grip.map_or(0.,|g| g.1);
        }
    }

}

fn body_up(model:&Model,transform:Mat4)->Vec3 {
    let up=model.anchor(Target::Head).zip(model.anchor(Target::Backside))
        .and_then(|(head,hips)|(head-hips).try_normalize()).unwrap_or(Vec3::Y);
    transform.transform_vector3(up).normalize_or_zero()
}

impl App {
    fn room_pick(&self, view: View, dpi: f32) -> Option<(Hand,Option<nylon::Hit>)> {
        let room = &self.game;
        let bath=room.bath_touch();
        let fallback;
        let (model,rig) = match &self.mesh {
            Some(Resource::Animated(r)) => {
                let active=match &self.bath_look {
                    Some(BathLook::Ready(_,Some(other))) if bath=>other.as_ref(),
                    _=>r,
                };
                (self.frame.last_model()?,Some(active))
            }
            Some(Resource::Static(m)) => (m,None),
            None => {
                fallback = Model::room_mannequin(&self.state,None);
                (&fallback,None)
            }
        };
        let transform = room.avatar_transform(model,self.state.turn_yaw());
        let local_eye = transform.inverse().transform_point3(room.eye);
        let at = pixel(view,local_eye);
        let normal = view.rot().inverse()*Vec3::Z;
        // Only project on a fresh press. The previous frame may have been
        // prepared before the last mouse-look delta changed the camera.
        let faces = view.project_gl(model);
        let (face,depth) = input_mask::nearest_face(&faces,model,|i| rig?.coverage(i),at,normal)?;
        let hit = local_eye-normal*(local_eye.dot(normal)-depth);
        let point = transform.transform_point3(hit);
        let distance = (point-room.eye).dot(room.rotation()*-Vec3::Z);
        if distance<0.035 || distance>room.aim(false).1 { return None; }
        let metres = transform.x_axis.truncate().length().recip();
        let limb = rig.filter(|_|!bath).and_then(|r| self.frame.pick_limb(r,view,at))
            .filter(|t| face.3.is_none_or(|tag|tag==*t || tag==Target::Torso)
                && model.anchor(*t).is_some_and(|p| {
                    let delta=(p-hit)/metres;
                    delta.length()<0.156 && delta.dot(normal)>-0.058
                }));
        let nylon = if !bath && self.physics.stockings_tear && limb.is_none()
            && matches!(face.3,None|Some(Target::Stocking{..})) {
            rig.and_then(|r| input_mask::nylon_hit(&faces,model,r,at,view,dpi,&self.nylon))
        } else { None };
        let target = bath.then_some(Target::Torso).or(limb).or_else(|| nylon.map(|(t,_)| t)).or(face.3).or_else(|| {
            // Some packages leave the outer hair cards untagged.
            crown(model,view).and_then(|(p,r)| (at.distance(p)<1.36*r).then_some(Target::Head))
        })?;
        if (!bath && target==Target::Torso) || !self.state.permits_target(target) || (self.state.hammer && target!=Target::Head) { return None; }
        if matches!(target,Target::Stocking{..})
            && (!self.physics.stockings_tear || (rig.is_some() && nylon.is_none())) { return None; }
        if target==Target::Backside && self.state.back_tap.is_some() { return None; }
        let hit_normal=face.4.and_then(|s| model.faces.get(s.source)).and_then(|f| {
            let [a,b,c]=f.vertices;
            (b-a).cross(c-a).try_normalize()
        }).map_or(normal,|n| if n.dot(normal)<0. { -n } else { n });
        let side = room.hand_near(point,room.resident.centre());
        let brush=if bath {Some(Brush::new(model,face.4?.source,hit,metres)?)} else {None};
        let surface = if target == Target::Head { Crown::new(model,view,hit,metres) } else { None };
        if target==Target::Head && !self.state.hammer && surface.is_none() { return None; }
        let start_axes = joint_axes(model,target);
        let normal = transform.transform_vector3(surface.as_ref()
            .map_or(hit_normal, |h| start_axes*h.start)).try_normalize()?;
        let tangent = if matches!(target,Target::Torso|Target::Backside|Target::Breast{..}) {
            let up=body_up(model,transform);
            up.cross(normal)*side.sign()*0.52-up+room.rotation()*Vec3::Z*0.22
        } else {
            room.rotation() * vec3(0.64*side.sign(),-0.44,0.76)
        };
        let hand = Hand {
            stroke:stroke_sound(model,face.4.map(|s|s.source),bath),
            side, hit_normal, normal, start_axes, crown:surface, brush, last_brush:None, tangent, release_pending:false,
            fabric:None,stress:0.,stroking:false,
            grab_view:view,look_origin:egui::vec2(room.yaw,room.pitch),look_offset:Vec2::ZERO,
            target, hit, point, metres, anchor:model.anchor(target), screen_start:at,
            held:true, amount:0., reached:false, delta:Vec3::ZERO,
        };
        Some((hand,nylon.map(|(_,h)| h)))
    }

    fn begin_room_touch(&mut self, view: View, dpi: f32) {
        let Some((hand,nylon)) = self.room_pick(view,dpi) else { return };
        if hand.brushing() {
            self.game.hand=Some(hand);
            return;
        }
        let target = hand.target;
        let at = hand.screen_start;
        let head = self.frame.last_model().and_then(|m| crown(m,view));
        if target==Target::Backside {
            let side=hand.hit.x-hand.anchor.unwrap_or_default().x;
            if self.state.begin_contact(target,true,Some(side)).is_err() { return; }
            self.contact=Some((target,hand.hit));
        } else if matches!(target,Target::Breast{..}) {
            self.breast_grab = Some((target,at));
        } else {
            let fabric = if let (Some(Resource::Animated(r)),Some(hit)) = (&self.mesh,nylon) {
                if let Some(mesh) = r.nylon(hit.part) {
                    if !self.nylon.grab(mesh,hit,hand.hit) { return; }
                    true
                } else { false }
            } else { false };
            if target==Target::Head {
                self.state.head_impact.side = hand.crown.as_ref().map_or_else(
                    || head.map_or(0., |(c,r)| ((at.x-c.x)/r).clamp(-1.,1.)),
                    |surface| surface.start.x,
                );
            }
            if self.state.press(target).is_err() {
                if fabric { self.nylon.release(); }
                return;
            }
            if target==Target::Head && self.state.hammer {
                self.game.hammer=Some((hand.point,1.,0.));
                self.game.sound("ToyHammer",hand.point);
                self.game.resident.stop_walking();
                let _=self.state.release();
                return;
            }
            self.nylon_contact = fabric;
            self.grab_origin = if target.is_limb() { hand.hit } else { hand.anchor.unwrap_or(hand.hit) };
            self.contact = Some((target,self.grab_origin));
            self.grab_velocity = Vec3::ZERO;
            self.state.foot_grip = None;
            self.stroke_sample = (target==Target::Head && !self.state.hammer).then_some(at);
            self.head_press_origin = self.stroke_sample;
        }
        self.releasing = None;
        self.game.resident.stop_walking();
        self.game.hand=Some(hand);
    }

    pub(in crate::ui) fn end_room_touch(&mut self) {
        let Some(hand) = self.game.hand.as_mut().filter(|h| h.held) else { return };
        hand.held=false;
        if hand.brushing() {return;}
        if hand.pinch() && hand.reached && self.game.foley.pulled && !self.nylon.ruptured {
            if let Some(a)=&self.game.audio { a.play("ClothRelease",hand.point); }
        }
        if self.nylon_contact { self.nylon.release(); }
        if let Some(c) = self.state.contact.as_mut().filter(|c| c.target == hand.target) {
            // Losing focus during the approach must not turn a cancelled pat into a tap.
            c.tap_possible &= hand.reached && (hand.target!=Target::Backside || hand.release_pending);
            if c.deferred_back && c.tap_possible {
                if let Some(a)=&self.game.audio { a.play("Slap",hand.point); }
            }
            let _ = self.state.release();
        }
        if hand.last_brush.is_some() {
            self.state.stop_head_stroke();
        }
        if self.contact.is_some() {
            if hand.target.is_limb() || hand.target==Target::Backside { self.contact=None; }
            else { self.end_contact(); }
        }
        self.breast_grab=None;
        self.nylon_contact=false;
        self.head_press_origin=None;
        self.stroke_sample=None;
        self.hover_stroke=None;
        self.grab_velocity=Vec3::ZERO;
    }

    fn stroke_crown(&mut self, crown: &mut Crown, delta: Vec3, metres: f32) -> f32 {
        let travel = crown.move_to(delta) / metres;
        let now = self.state.now();
        let Some(c) = self.state.contact.as_mut().filter(|c| c.target == Target::Head) else { return 0. };
        let step = crown.direction.distance(crown.sampled);
        // Accumulate small deltas before crossing the noise threshold. A
        // diagonal sweep and a sideways one use the same physical distance.
        if step >= 0.032 {
            crown.sampled = crown.direction;
            c.tap_possible = false;
            if now.saturating_sub(c.last_motion) > 450 { c.stroke_travel = 0.; }
            if crown.direction.y >= 0.12 && crown.radius <= 0.29 * metres {
                c.stroke_travel += step;
                c.stroke_side = (1.32 * crown.direction.x).clamp(-1., 1.);
                c.last_motion = now;
            } else {
                c.stroke_travel = 0.;
            }
        }
        if crown.direction.y >= 0.12 { travel } else { 0. }
    }

    fn brush_with_hand(&mut self, hand: &mut Hand) -> f32 {
        let Some(ray) = self.frame.last_model().and_then(|m| hand.brush_point(m)) else {
            if hand.last_brush.take().is_some() { self.state.stop_head_stroke(); }
            return 0.;
        };
        let now = self.state.now();
        let Some((last, travel, _)) = hand.last_brush.filter(|&(_, _, at)| now.saturating_sub(at) <= 450) else {
            hand.last_brush = Some((ray, 0., now));
            return 0.;
        };
        let step = ray.distance(last);
        if step >= 0.032 {
            hand.last_brush = Some((ray, travel + step, now));
            self.state.stroke_head(travel + step, ray.x);
            return step*0.105;
        }
        0.
    }

    pub(in crate::ui) fn room_touch_input(&mut self, ctx: &egui::Context, rect: Rect, blocked: bool, ms: u64) {
        let mut view = self.game.avatar_view(rect,self.state.turn_yaw());
        let (clear,pressed,down,mouse) = ctx.input(|i| (
            i.focused && !i.key_pressed(egui::Key::Escape) && !i.key_pressed(egui::Key::Space)
                && !i.pointer.secondary_pressed(),
            i.pointer.primary_pressed(), i.pointer.primary_down(),
            i.pointer.motion().unwrap_or_else(|| i.pointer.delta())
        ));
        let bath=self.game.bath_touch();
        let allowed = !blocked && clear && self.game.captured && self.game.motion.is_none()
            && !self.game.chess.viewing() && self.game.resident.bag.is_none()
            && (bath || (!self.game.interactions.reserved()
                && self.game.resident.rest.is_none_or(|s|!s.bath() && s.progress>=1. && !s.leaving)))
            && !self.game.apartment.reserved(super::Object::Resident)
            && self.game.airtime==0. && !self.game.busy_hand()
            && !self.game.panel_open() && self.game.drink.service.is_none()
            && self.game.wheel.is_none() && self.game.pointer.looking()
            && !self.game.displays.choosing() && self.avatar_change.is_none() && self.switching.is_none()
            && !(0.001..0.999).contains(&self.game.resident.bed);
        let tap=allowed && self.contact.is_none() && self.state.contact.is_none();
        if self.game.shoulder_tap(tap,pressed && self.state.back_tap.is_none(),ms as f32*0.001)
            && self.state.begin_contact(Target::Backside,true,Some(1.)).is_ok() {
            let _=self.state.release();
            let source=self.frame.last_model().and_then(|m| {
                let hips=m.anchor(Target::Backside)?;
                Some(self.game.avatar_transform(m,self.state.turn_yaw()).transform_point3(hips))
            }).unwrap_or(self.game.eye);
            self.game.sound("Slap",source);
        }
        let allowed=allowed && self.game.carry.is_none();
        if self.game.holding() {
            let cancel = !allowed || if self.game.brushing() {!bath}
                else {self.contact.is_none() && self.breast_grab.is_none()};
            let released = self.game.hand.as_mut().is_some_and(|h| {
                if !h.held { return false; }
                if cancel { h.release_pending=false; return false; }
                // A quick click must still make contact before the hand retreats.
                if !down { h.release_pending = true; }
                let needs_contact = matches!(h.target,Target::Head|Target::Backside|Target::Torso) || h.target.is_limb();
                h.release_pending && (h.reached || !needs_contact || pressed)
            });
            if cancel || released { self.end_room_touch(); }
        }
        if !allowed { self.game.hand=None; }
        #[cfg(any(windows,target_os="linux"))]
        let tv_press = pressed && self.game.desktop_screen().is_some();
        #[cfg(not(any(windows,target_os="linux")))]
        let tv_press = false;
        if allowed && pressed && !tv_press && !self.game.holding() && self.contact.is_none() {
            self.begin_room_touch(view,ctx.pixels_per_point());
        }
        self.game.hammer=if allowed && self.state.hammer && !bath && !self.game.holding() {
            self.game.hand=None;
            let (amount,compression)=super::super::hammer::bounce(self.state.effect());
            Some(match self.game.hammer {
                Some((at,reach,_)) if reach>0. => (at,amount,compression),
                _ => (Vec3::ZERO,0.,0.),
            })
        } else {None};
        let mut pointer=None;
        let mut nylon_pointer=None;
        if let Some(mut hand)=self.game.hand.take() {
            if hand.held {
                let t=hand.target;
                view=hand.grab_view;
                let d=if pressed || hand.release_pending || ctx.input(|i| i.modifiers.shift) { Vec2::ZERO } else { mouse };
                let limit = if t==Target::Torso { 0.103 } else if t==Target::Head { 0.17 } else if t.is_limb() { 0.87 }
                    else if hand.pinch() { 0.34 } else { 0.135 };
                let old=hand.delta;
                let factor = hand.metres*self.game.settings.mouse_sensitivity*0.56;
                hand.delta=(old+view.rot().inverse()*vec3(d.x,-d.y,0.)*factor).clamp_length_max(limit*hand.metres);
                let mut movement=hand.delta.distance(old)/hand.metres;
                let at=pixel(view,hand.hit+hand.delta);
                if !hand.brushing() { pointer=Some(at); }
                if t==Target::Head && !self.state.hammer {
                    if let Some(surface) = &mut hand.crown {
                        movement = self.stroke_crown(surface, hand.delta, hand.metres);
                    } else {
                        let head=self.frame.last_model().and_then(|m| crown(m,view));
                        self.head_motion(view,at,head,Some(hand.screen_start));
                    }
                } else if t==Target::Backside && !hand.release_pending {
                    if self.state.back_motion(movement,hand.delta.x/hand.metres) {
                        hand.stroking=true;
                    }
                } else if t.is_limb() && movement>0.0004 {
                    self.state.hand_moved();
                    if hand.reached && matches!(t,Target::LeftHand|Target::RightHand) {
                        movement=self.brush_with_hand(&mut hand);
                    }
                }
                if self.nylon_contact {
                    // Keep the grab alive during approach, then feed in the buffered gesture.
                    nylon_pointer = Some(hand.hit + if hand.reached { hand.delta } else { Vec3::ZERO });
                } else if let Some((_,point))=self.contact.as_mut().filter(|(t,_)|*t!=Target::Backside) {
                    // Keep the first drag delta, but transfer it to the limb
                    // gradually as the player's palm reaches the grip.
                    let grip = if t.is_limb() { super::smooth(hand.amount) } else { 1. };
                    *point=if t==Target::Head { self.grab_origin } else { self.grab_origin+hand.delta*grip };
                    if matches!(t,Target::Stocking{..}) { input_mask::pull_stocking(&mut self.state,t,hand.delta.length()); }
                }
                if hand.reached && (t!=Target::Backside || hand.stroking) {
                    if let Some(cue)=self.game.foley.motion(&hand,movement) { self.game.sound(cue,hand.point); }
                }
            }
            self.game.hand=Some(hand);
        }
        self.nylon.input(nylon_pointer,ms);
        if let Some(Resource::Animated(r))=&self.mesh {
            self.frame.hold_chest(r,view,self.breast_grab,pointer);
            if pointer.is_some() { self.frame.stir(r,view,pointer,ms); }
            else { self.frame.pause_stir(r); }
        }
    }
}
