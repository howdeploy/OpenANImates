//! A carry belongs to the room, never to the desktop drag controller. Keep a
//! grounded recovery position for changing model or leaving the room mid-lift.
use super::{Action, Mat4, Model, Object, Quat, Room, Vec3, interior::palm_frame, render, russian, smooth, vec3};
use super::super::rig::{CarryKind, RoomMotion};

#[derive(Clone,Copy)]
pub(super) struct Carry {
    kind: CarryKind,
    progress: f32,
    lowering: Option<Action>,
    tap: Option<f32>,
    gaze_from: [f32;2],
    gaze_to: [f32;2],
    eye_height: f32,
}

impl Carry {
    fn lift(self) -> f32 { smooth(((self.progress-0.14)/0.86).clamp(0.,1.)) }

    fn offset(self) -> Vec3 {
        match self.kind {
            CarryKind::Cradle => vec3(0.178,-0.554,-0.342),
            CarryKind::Shoulder => vec3(0.243,-0.113,-0.193),
        }
    }

    fn orientation(self) -> Quat {
        match self.kind {
            CarryKind::Cradle => Quat::from_rotation_z(1.056)*Quat::from_rotation_y(1.04),
            CarryKind::Shoulder => Quat::from_rotation_y(0.134)*Quat::from_rotation_x(1.525),
        }
    }

    fn glance(kind:CarryKind) -> [f32;2] {
        match kind {
            CarryKind::Cradle => [0.111,-0.411],
            CarryKind::Shoulder => [-0.304,-0.435],
        }
    }

    fn frame(self,yaw:f32) -> Quat {
        let yaw=if self.lowering==Some(Action::PutToBed) { self.gaze_from[0] } else { yaw };
        Quat::from_rotation_y(yaw-Self::glance(self.kind)[0])
    }
}

impl Room {
    pub(super) fn on_shoulder(&self)->bool {
        self.carry.is_some_and(|c|c.kind==CarryKind::Shoulder && c.progress>=1. && c.lowering.is_none())
    }

    // A held button never repeats. Crossing the contact frame triggers both the response and foley.
    pub(super) fn shoulder_tap(&mut self,available:bool,press:bool,dt:f32)->bool {
        let Some(c)=&mut self.carry else {return false;};
        if !available || c.lowering.is_some() || c.progress<1. || c.kind!=CarryKind::Shoulder {
            c.tap=None;
            return false;
        }
        if press && c.tap.is_none() { c.tap=Some(0.); }
        let Some(prev)=c.tap else {return false;};
        let now=prev+dt.min(0.05);
        c.tap=(now<0.59).then_some(now);
        prev<0.24 && now>=0.24
    }

    pub(super) fn lifting(&self) -> bool {
        self.carry.is_some_and(|c| c.lowering.is_some() || c.progress<1.)
    }

    pub(super) fn lift_ready(&self) -> bool {
        self.can_lift && self.resident.guest.is_none() && self.resident.bag.is_none() && self.resident.rest.is_none() && !self.apartment.reserved(Object::Resident) && !self.busy_hand()
            && self.drink.service.is_none() && self.resident.bed==0. && self.seat.is_none() && self.airtime==0.
            && self.motion.is_none() && self.carry.is_none() && self.eye.y>1.47
            && (self.resident.position-vec3(self.eye.x,0.,self.eye.z)).length_squared()<1.45*1.45
    }

    pub(super) fn clear_volume(&self, point: Vec3, radius: Vec3) -> bool {
        super::home::inside(point.x,point.z) &&
            self.volumes().all(|(object,centre,half)| {
                if matches!(object,Object::Resident|Object::CeilingSwitch|Object::Light(_)) { return true; }
                ((point-centre).abs()-half-radius).max_element()>0.
            })
    }

    // Test the swept width of the shoulders and knees, not just the camera.
    pub(super) fn carry_fits(&self, eye: Vec3, yaw: f32) -> bool {
        let Some(c) = self.carry else { return true; };
        let rotation=c.frame(if c.progress==0. { c.gaze_to[0] } else { yaw });
        let offsets = match c.kind {
            CarryKind::Cradle => [
                vec3(-0.279,-0.186,-0.385), vec3(-0.102,-0.356,-0.357),
                c.offset(), vec3(0.532,-0.534,-0.259), vec3(0.56,-0.861,-0.382),
            ],
            CarryKind::Shoulder => [
                vec3(0.329,-0.298,0.442), vec3(0.289,-0.127,0.141),
                c.offset(), vec3(0.219,-0.502,-0.313), vec3(0.172,-0.819,-0.576),
            ],
        };
        offsets.iter().all(|&d| self.clear_volume(eye+rotation*d,vec3(0.19,0.24,0.19)))
    }

    fn drop_site(&self) -> Option<Vec3> {
        let base = vec3(self.eye.x,0.,self.eye.z);
        for yaw in [0.,0.39,-0.39,0.78,-0.78,1.15,-1.15] {
            let forward = Quat::from_rotation_y(self.yaw+yaw)*-Vec3::Z;
            let at = base+forward*0.86;
            if self.clear_volume(at+Vec3::Y*0.89,vec3(0.33,0.89,0.33))
                && self.clear_volume(base+forward*0.43+Vec3::Y*0.89,vec3(0.21,0.75,0.21)) {
                return Some(at);
            }
        }
        None
    }

    pub(super) fn aiming_at_bed(&self) -> bool {
        if self.lifting() { return false; }
        let hit=self.aim(false).0;
        // A carried body can cover the mattress under the reticle. At the
        // open side also accept a shallow look toward the bed past the arms.
        hit==Some(Object::Bed) || (hit.is_none() && self.bed_access() &&
            self.pitch< -0.12 && self.yaw.sin()>0.78 &&
            self.eye.distance(super::COMPANION_HIPS+Vec3::Y*0.65)<=self.settings.reach_m)
    }

    pub(super) fn bed_contact(&self) -> f32 {
        match self.carry {
            Some(c) if c.lowering==Some(Action::PutToBed) => 1.-smooth((c.progress/0.41).min(1.)),
            _ => self.resident.bed,
        }
    }

    pub(super) fn handle_carry(&mut self, action: Action) {
        if action==Action::PutToBed {
            if !self.aiming_at_bed() { return; }
            let Some(c)=&mut self.carry else { return };
            let toward=super::COMPANION_HIPS+Vec3::Y*0.81-self.eye;
            c.lowering=Some(action);
            c.gaze_from=[self.yaw,self.pitch];
            c.gaze_to=[(-toward.x).atan2(-toward.z),toward.y.atan2(toward.x.hypot(toward.z))];
            // Use the ordinary fully reclined pose as the landing transform.
            // The carry blend owns the body until the hands have withdrawn.
            self.resident.lay_on_bed();
            if let Some(a)=&self.audio { a.prepare_name("BedLieDown"); }
            self.sound("CarryShift",self.eye-Vec3::Y*0.38);
            return;
        }
        if action==Action::PutDown {
            if self.carry.is_none() || self.lifting() { return; }
            if let Some(at)=self.drop_site() {
                let d=self.eye-at;
                self.resident.position=at;
                self.resident.yaw=d.x.atan2(d.z);
                if let Some(c)=&mut self.carry {
                    c.lowering=Some(action);
                    c.gaze_from=[self.yaw,self.pitch];
                    c.gaze_to=[self.resident.yaw,-0.25];
                }
                self.sound("CarryShift",self.eye-Vec3::Y*0.38);
                return;
            }
        } else if self.lift_ready() {
            let kind = match action {
                Action::Cradle => CarryKind::Cradle,
                Action::Shoulder => CarryKind::Shoulder,
                _ => return,
            };
            let [glance,pitch]=Carry::glance(kind);
            self.carry = Some(Carry { kind,progress:0.,lowering:None,tap:None,
                gaze_from:[self.yaw,self.pitch],gaze_to:[self.yaw+glance,pitch],eye_height:self.eye.y });
            if self.carry_fits(self.eye,self.yaw) {
                self.resident.stop_walking();
                self.hand=None;
                if let Some(a)=&self.audio { a.prepare_name("CarryShift"); }
                return;
            }
            self.carry=None;
        } else { return; }
        self.notice(if russian() { "Здесь тесно. Повернись к свободному месту." }
            else { "Too little space. Face an open part of the room." }.into());
    }

    pub(super) fn finish_carry(&mut self) {
        let Some(c)=self.carry.take() else { return; };
        self.eye.y=c.eye_height;
        self.resident.stop_walking();
    }

    pub(super) fn advance_carry(&mut self, dt: f32) -> Option<RoomMotion> {
        let mut c = self.carry?;
        let previous = c.progress;
        let bedding=c.lowering==Some(Action::PutToBed);
        let lowering=c.lowering.is_some();
        let rate=if bedding { -1./1.73 } else if lowering { -1./1.03 } else { 1./1.18 };
        c.progress=(previous+dt*rate).clamp(0.,1.);
        // The viewpoint stays at the player's eyes. Only guide the head
        // during the two transitions. Mouse look is free once settled.
        if lowering || previous<1. {
            let time=if lowering { 1.-c.progress } else { c.progress };
            let focus=smooth((time/0.93).min(1.));
            let dyaw=c.gaze_to[0]-c.gaze_from[0];
            self.yaw=c.gaze_from[0]+dyaw.sin().atan2(dyaw.cos())*focus;
            let bend=(1.-((c.progress-0.254)/0.31).abs()).max(0.);
            self.pitch=c.gaze_from[1]+(c.gaze_to[1]-c.gaze_from[1])*focus-0.109*smooth(bend);
            self.eye.y=c.eye_height-(if bedding { 0.235 } else { 0.117 })*smooth(bend);
        }
        if previous<0.145 && c.progress>=0.145 {
            self.sound("CarryShift",self.resident.position+Vec3::Y*1.12);
        }
        if bedding && previous>0.27 && c.progress<=0.27 {
            self.sound("BedLieDown",super::COMPANION_HIPS+Vec3::Y*0.65);
        } else if !bedding && lowering && previous>0.17 && c.progress<=0.17 {
            let floor=self.resident.position;
            self.sound(if super::walk::rug(floor)>0.5 { "RugLand" } else { "Land" },floor);
        }
        if lowering && c.progress<=0. {
            self.finish_carry();
            return None;
        }
        if c.progress==1. {
            if let Some(p) = self.drop_site() {
                self.resident.position=p;
                let d = self.eye-p;
                self.resident.yaw=d.x.atan2(d.z);
            }
        }
        self.carry=Some(c);
        Some(RoomMotion { carry:Some((c.kind,c.lift())), rear:c.tap.is_some() && !lowering, bed:self.resident.bed,
            relax:self.resident.support(), ..Default::default() })
    }

    pub(super) fn avatar_rotation(&self,turn:f32)->Quat {
        let start=Quat::from_rotation_y(turn)*self.resident.support()
            .map_or_else(||Quat::from_rotation_y(self.resident.yaw),|s|s.rotation());
        let Some(c)=self.carry else { return start; };
        let finish=c.frame(self.yaw)*c.orientation();
        if c.lowering==Some(Action::PutToBed) && c.kind==CarryKind::Shoulder {
            // Roll forward off the shoulder before settling face up on the pillow.
            let side=Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                *Quat::from_rotation_z(1.29)*Quat::from_rotation_y(0.88);
            let t=c.lift();
            return start.slerp(side,t).slerp(side.slerp(finish,t),t);
        }
        start.slerp(finish,smooth(c.lift()))
    }

    pub(super) fn avatar_transform(&self, m:&Model, turn:f32)->Mat4 {
        let floor=render::avatar_transform(m,&self.resident,turn);
        let (Some(c),Some((hips,_)))=(self.carry,m.ground) else { return floor; };
        let t=c.lift();
        if t==0. { return floor; }
        let scale=m.metre.max(0.001).recip();
        let mut offset=c.offset();
        // Keep the head in the upper left of the first-person view across
        // different torso lengths, without scaling or pinning the head.
        if c.kind==CarryKind::Cradle {
            if let Some(head)=m.anchor(crate::Target::Head) {
                let span=c.orientation()*((head-hips)*scale);
                let correction=vec3(-0.267,-0.193,-0.394)-offset-span;
                let bound=vec3(0.078,0.072,0.048);
                offset+=correction.clamp(-bound,bound)*(0.83*smooth(t));
            }
        }
        let sway=(self.footfall*std::f32::consts::TAU).cos();
        offset.y-=0.009*sway;
        let load=self.eye+c.frame(self.yaw)*offset;
        let arc=if c.lowering==Some(Action::PutToBed) && c.kind==CarryKind::Shoulder { 0.18 } else { 0.092 };
        let at=floor.transform_point3(hips).lerp(load,t)+Vec3::Y*(arc*(std::f32::consts::PI*t).sin());
        Mat4::from_scale_rotation_translation(Vec3::splat(scale),self.avatar_rotation(turn),at)
            *Mat4::from_translation(-hips)
    }

    pub(super) fn support_hands(&self,m:&Model,transform:Mat4) -> Option<([Mat4;2],f32)> {
        let c=self.carry?;
        let frame=c.frame(self.yaw);
        let t=c.lift();
        let grip=smooth((c.progress/0.18).min(1.));
        let points=m.carry_points.unwrap_or_else(|| {
            let hips=m.ground.map_or(Vec3::ZERO,|g|g.0);
            let back=m.anchor(crate::Target::Head).map_or(hips,|h|hips.lerp(h,0.52));
            [hips,back]
        }).map(|p|transform.transform_point3(p));
        let mut hands=[0,1].map(|i| {
            let side=if i==0 {1.} else {-1.};
            let under=match (c.kind,i) {
                (CarryKind::Cradle,0)=>vec3(0.014,-0.073,0.02),
                (CarryKind::Cradle,_)=>vec3(-0.026,-0.097,0.038),
                (CarryKind::Shoulder,_)=>vec3(side*0.058,-0.02,0.026),
            };
            let take=vec3(side*0.085,0.,0.092);
            let normal=frame*take.lerp(under,t);
            let pad=points[i]+normal;
            let rot=palm_frame(normal,frame*vec3(0.21*side,-0.42+0.31*t,1.));
            let target=pad-rot*vec3(0.022*side,-0.019,0.078);
            let rest=self.eye+frame*vec3(0.222*side,-0.445,-0.226);
            let at=target+(rest-target).clamp_length_max(0.212)*(1.-grip);
            Mat4::from_scale_rotation_translation(vec3(side,1.,1.),rot,at)
        });
        if let Some(time)=c.tap.filter(|_|self.on_shoulder()) {
            // The left palm stays under the thigh. Find the outer garment on
            // the posed rig, then swing the supporting right palm around it.
            let normal=transform.transform_vector3(-Vec3::Z).normalize_or_zero();
            let side=frame*Vec3::X;
            let hips=m.anchor(crate::Target::Backside).or_else(||m.ground.map(|g|g.0))
                .map_or(self.eye+frame*c.offset(),|h|transform.transform_point3(h));
            let aim=hips+side*0.072-frame*Vec3::Z*0.035;
            let probe=aim+normal*0.205;
            let local=transform.inverse().transform_point3(probe);
            let mut best=0.16_f32.powi(2);
            let mut hit=aim+normal*0.12;
            for &i in &m.rear_faces {
                let [a,b,d]=m.faces[i].vertices;
                let (p,_)=super::super::rig::closest_point_on_triangle(local,a,b,d);
                let p=transform.transform_point3(p);
                let error=p.distance_squared(probe);
                if error<best { best=error; hit=p; }
            }
            let reach=smooth((time/0.24).min(1.))*(1.-smooth(((time-0.29)/0.30).clamp(0.,1.)));
            let sweep=4.*reach*(1.-reach);
            let pad=vec3(0.021,-0.018,0.071);
            let resting=hands[0].transform_point3(pad);
            let turn=Quat::from_mat4(&hands[0]).slerp(palm_frame(normal,side-frame*Vec3::Z*0.72),reach);
            let contact=resting.lerp(hit+normal*0.004,reach)+sweep*(side*0.153+normal*0.174);
            hands[0]=Mat4::from_rotation_translation(turn,contact-turn*pad);
        }
        Some((hands,grip))
    }
}
