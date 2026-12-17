use super::{Action, Object, Quat, Room, Vec3, navigation::Floor, smooth, vec3};
use std::collections::VecDeque;
use super::super::rig::{BeanbagPose,RoomMotion};
use std::f32::consts::PI;

// Clear floor positions, in metres. Only search on departure, never per frame.
const GATE: Vec3 = vec3(super::BED.x+1.16,0.,super::BED.z-1.64);
pub(super) const FOOT: Vec3 = vec3(super::COMPANION_HIPS.x,0.,super::BED.z-1.616);
const LOAD_TIME:f32=0.31;
const SPOTS: [Vec3;11] = [
    vec3(1.142,0.,-1.34), vec3(0.61,0.,-0.18), vec3(1.36,0.,1.24),
    vec3(-0.74,0.,1.97), vec3(-0.91,0.,-0.16), vec3(0.59,0.,1.92),
    vec3(1.286,0.,0.07), vec3(0.,0.,4.18), vec3(2.42,0.,5.14),
    vec3(2.36,0.,7.63), vec3(-2.635,0.,6.48),
];

pub(super) struct Resident {
    pub position: Vec3,
    pub dimensions:[f32;2],
    pub yaw: f32,
    pub bed: f32,
    pub bag: Option<usize>,
    pub sit: f32,
    pub resting: bool,
    pub rest: Option<super::rest::Rest>,
    destination: usize,
    departures: u32,
    attention_delay: f32,
    goal: Option<Vec3>,
    path: VecDeque<Vec3>,
    retry: Option<(Vec3,u8)>,
    cup_target: Option<Vec3>,
    focus: Option<Vec3>,
    joining: bool,
    pause: f32,
    settled: f32,
    windup: f32,
    gaze: Vec3,
    gaze_velocity: Vec3,
    turn_rate: f32,
    formal: f32,
    weight: f32,
    phase: f32,
    travel: Vec3,
    stride: f32,
    plant: Option<(Vec3,f32)>,
    pivot: Option<(f32,f32)>,
}

impl Default for Resident {
    fn default() -> Self {
        Self { position: SPOTS[0], dimensions:[0.9,0.635], yaw: -0.5, bed: 0., resting:false, destination: 0, departures: 0, attention_delay: 0., goal: None, joining: false,
               path:VecDeque::new(), retry:None, cup_target:None, focus:None, bag:None, sit:0., rest:None,
               pause: 1.65, settled: 0., windup:0., gaze:Vec3::ZERO, gaze_velocity:Vec3::ZERO,
               turn_rate:0., formal:0., weight: 0., phase: 0.25, travel:Vec3::Z, stride: 1.01, plant:None, pivot: None }
    }
}

fn flat(v: Vec3) -> Vec3 { vec3(v.x,0.,v.z) }

pub(super) fn rug(p: Vec3) -> f32 {
    let edge = (1.60-(p.x+0.20).abs()).min(1.215-(p.z-0.42).abs());
    let living=(1.161-(p.x-2.196).abs()).min(1.764-(p.z-7.45).abs());
    smooth(((edge.max(living)+0.045)/0.09).clamp(0.,1.))
}

impl Resident {
    fn step_to(&mut self,next:Vec3,step:f32,dt:f32,audio:Option<&super::audio::Audio>){
        let from=self.position;
        self.position=next;
        if step>0. {
            let local=Quat::from_rotation_y(-self.yaw)*(next-from).normalize_or_zero();
            self.travel=self.travel.lerp(local,1.-(-dt*17.).exp()).try_normalize().unwrap_or(Vec3::Z);
        }
        let phase=self.phase+step/self.stride;
        if (self.phase*2.).floor() != (phase*2.).floor() {
            let side = if phase.fract()<0.5 { 1. } else { -1. };
            let facing=Quat::from_rotation_y(self.yaw);
            // Store the strike in room space. Each rig adds its own stance width.
            let over=(phase*2.).fract()*0.5;
            let at=next+facing*self.travel*(self.stride*(RoomMotion::HEEL-over));
            self.plant=Some((at,self.yaw));
            let sole=at+facing*vec3(side*0.09,0.015,0.);
            if let Some(a) = audio { a.play(if rug(sole)>0.5 { "RugStep" } else { "Footstep" },sole); }
        }
        self.phase=phase.fract();
    }

    #[cfg(all(windows,feature="vr"))]
    pub(super) fn guided_step(&mut self,next:Vec3,dt:f32,audio:Option<&super::audio::Audio>)->RoomMotion{
        let step=self.position.distance(next);
        self.stop_walking();
        self.settled=0.;
        let target=(step/dt.max(0.001)).min(1.);
        self.weight+=(target-self.weight)*(1.-(-dt*12.).exp());
        self.step_to(next,step,dt,audio);
        self.pose()
    }

    // Cancel the route, but let the gait and idle weights run down in the
    // normal animation step. This also applies to a touch mid-stride.
    pub fn stop_walking(&mut self) {
        self.redirect();
        self.pause = 1.65;
    }

    pub fn redirect(&mut self) {
        self.goal = None;
        self.path.clear();
        self.retry=None;
        self.cup_target=None;
        self.focus=None;
        self.pivot = None;
        if self.weight<0.03 {self.turn_rate=0.;}
        self.windup=0.;
        self.pause = 0.;
        self.attention_delay = 0.;
    }

    fn start_route(&mut self, mut path: VecDeque<Vec3>, stride: f32) {
        let mut last=self.position;
        let mut length=0.;
        for &p in &path {
            length+=last.distance(p);
            last=p;
        }
        // A redirect mid-stride must not move either ankle to a new phase or reach.
        if self.weight<0.03 {
            let limit=self.dimensions[0]*1.36;
            let steps=(length*2./stride).round().max((length*2./limit).ceil()).max(1.);
            self.stride=(length*2./steps).clamp(0.10,limit);
            self.plant=None;
            self.travel=Vec3::Z;
            self.phase=if self.departures%2==0 {0.25} else {0.75};
            self.windup=if length>0.09 {LOAD_TIME} else {0.};
        }
        self.goal=path.pop_front();
        self.path=path;
        self.departures=self.departures.wrapping_add(1);
    }

    pub fn walking(&self) -> bool { self.goal.is_some() || self.retry.is_some() }
    #[cfg(windows)]
    pub(super) fn vr_visit_target(&self,eye:Vec3)->bool { self.focus==Some(eye) }

    pub fn focused(&self) -> bool { self.focus.is_some() }

    // Sample by arc length. Small pieces of a bend must not cost a frame each.
    fn ahead(&self, distance:f32)->(Vec3,f32,usize) {
        let mut at=self.position;
        let mut travel=0.;
        let mut crossed=0;
        for &p in self.goal.iter().chain(&self.path) {
            let length=at.distance(p);
            if length>0.00001 && travel+length>distance {
                return (at.lerp(p,(distance-travel)/length),distance,crossed);
            }
            travel+=length;
            crossed+=1;
            at=p;
        }
        (at,travel,crossed)
    }

    pub fn watch(&mut self, at:Option<Vec3>, pause:f32) {
        self.redirect();
        self.focus=at;
        self.pause=pause;
    }

    pub fn approach(&mut self, at:Vec3, path:VecDeque<Vec3>, stride:f32) {
        self.watch(Some(at),5.);
        self.start_route(path,stride);
    }

    pub fn facing_target(&self) -> bool {
        let Some(p)=self.focus else { return false; };
        let turn=(p.x-self.position.x).atan2(p.z-self.position.z)-self.yaw;
        !self.walking() && self.pivot.is_none() && self.weight<0.01 && turn.cos()>0.999
    }

    pub fn align(&mut self,delta:f32,rate:f32,dt:f32) {
        let turn=delta.sin().atan2(delta.cos());
        let target=(turn*7.5).clamp(-rate,rate);
        self.turn_rate+=(target-self.turn_rate)*(1.-(-dt*14.).exp());
        let step=self.turn_rate*dt;
        if step*turn>=0. && step.abs()>=turn.abs() {
            self.yaw+=turn;
            self.turn_rate=0.;
        } else {
            self.yaw+=step;
        }
    }

    fn pose(&self) -> RoomMotion {
        let perch=self.bag.filter(|_|self.sit>0.).map(|i| {
            let inverse=Quat::from_rotation_y(-self.yaw);
            let at=self.centre();
            BeanbagPose { time:self.sit, drop:self.bag_drop(), height:self.bag_height(),
                table_edge:(super::TABLE.z-at.z).abs()-super::furniture::TABLE_HALF.z,
                aisle:inverse*(self.position-at), seat:inverse*(Self::bag_anchor(i)-at) }
        });
        RoomMotion {
            phase:self.phase, travel:self.travel, stride:self.stride, weight:self.weight, bed:self.bed, pivot:self.pivot, perch,
            formal:self.formal, bend:(self.turn_rate/3.6).clamp(-1.,1.),
            plant:self.plant.map(|(at,yaw)|(Quat::from_rotation_y(-self.yaw)*(at-self.position),yaw-self.yaw)),
            preload:if self.windup>0. && self.pivot.is_none() {
                let foot=if self.departures%2==1 {1.} else {-1.};
                foot*(PI*self.windup/LOAD_TIME).sin().powi(2)
            } else {0.},
            relax:self.support(),
            ..Default::default()
        }
    }

    pub fn centre(&self) -> Vec3 {
        if let Some(s)=self.support() {return flat(s.pivot);}
        if let Some(i)=self.bag.filter(|_| self.sit>0.) {
            return self.position.lerp(Self::bag_anchor(i),smooth((self.sit/0.85).min(1.)));
        }
        self.position
    }

    pub fn volume(&self,frame:Option<&crate::ui::interactions::Pose>)->(Object,Vec3,Vec3) {
        let centre=self.centre();
        let drop=frame.map_or(0.,|p|self.dimensions[0]*(0.317*p.crouch+0.23*p.kneel));
        let mut y=0.84-drop;
        let mut half=vec3(0.28,y-0.64*self.bed,0.25+0.68*self.bed+0.5*drop);
        if let Some(slot)=self.rest {
            let (height,extent)=match slot.kind {
                Action::AtFeet|Action::Lie=>(0.748,vec3(0.32,0.22,0.87)),
                Action::InviteBath=>(0.579,vec3(0.29,0.422,0.716)),
                Action::Beside|Action::OnShoulder=>(0.849,vec3(0.34,0.546,0.34)),
                _=>(y,half),
            };
            let t=smooth(slot.progress);
            y+=(height-y)*t;
            half=half.lerp(extent,t);
        }
        (Object::Resident,centre+Vec3::Y*y,half)
    }

    pub fn bag_anchor(i:usize) -> Vec3 {
        let p=super::BAGS[i];
        // The near rail needs a full thigh, knee and shoe ahead of the hip.
        // The two sacks are not equidistant from the board.
        let edge=super::furniture::TABLE_HALF.z+0.594;
        p+flat(super::TABLE-p).normalize()*((super::TABLE.z-p.z).abs()-edge).clamp(0.,0.19)
    }

    pub fn bag_height(&self) -> f32 {
        0.411-0.027*(PI*((self.sit-0.72)/0.28).clamp(0.,1.)).sin()
    }

    pub fn bag_drop(&self) -> f32 { smooth(((self.sit-0.085)/0.805).clamp(0.,1.)) }

    pub fn lay_on_bed(&mut self) {
        self.stop_walking();
        self.position=FOOT;
        self.yaw=PI;
        self.bed=1.;
        self.resting=true;
        self.joining=true;
    }
}

impl Room {
    pub(in crate::ui) fn size_resident(&mut self,dimensions:[f32;2]) {
        self.resident.dimensions=dimensions;
    }

    pub(super) fn start_chess(&mut self, fresh:bool) {
        if self.apartment.reserved(Object::Resident) || self.drink.service.is_some()
            || self.resident.bag.is_some() || self.resident.rest.is_some() || !self.can_lift {
            self.notice(if super::russian() { "Дай агенту закончить действие" }
                else { "Wait for your companion to finish" }.into());
            return;
        }
        let floor=Floor::new(self);
        for i in [0,1] {
            if self.seat==Some(Object::Beanbag(i)) { continue; }
            let z=Resident::bag_anchor(i).z;
            // The desk blocks the aisle next to the window-side cushion.
            let stops=if i==0 {
                [vec3(1.268,0.,-1.645),vec3(1.272,0.,-1.59),vec3(1.245,0.,-1.65)]
            } else { [0.,-0.22,0.22].map(|dz| vec3(1.251,0.,z+dz)) };
            let Some(path)=floor.route(self.resident.position,&stops) else { continue; };
            let r=&mut self.resident;
            r.resting=false;
            r.joining=false;
            r.bag=Some(i);
            r.approach(super::TABLE,path,self.settings.agent_stride_m);
            self.chess.enter(fresh,i);
            if let Some(a)=&self.audio { a.prepare(Object::Beanbag(i)); }
            return;
        }
        self.notice(if super::russian() { "Освободи проход к пуфику или сядь напротив" }
            else { "Leave a path to the beanbag or sit opposite" }.into());
    }

    fn chess_seat(&mut self,dt:f32) -> Option<RoomMotion> {
        let r=&mut self.resident;
        let i=r.bag?;
        let moving_piece=self.chess.hand_target();
        let playing=self.chess.active || moving_piece.is_some();
        if !playing && r.sit==0. {
            r.bag=None;
            r.stop_walking();
            return None;
        }
        if r.walking() || r.bed>0. || r.pivot.is_some() { return None; }
        let seat=Resident::bag_anchor(i);
        if r.position.distance(seat)>1.12 {
            r.bag=None;
            r.stop_walking();
            self.chess.exit();
            self.notice(if super::russian() { "Не получается подойти к пуфику" }
                else { "The beanbag is out of reach" }.into());
            return None;
        }
        let facing=super::TABLE-seat;
        let delta=facing.x.atan2(facing.z)-r.yaw;
        let turn=delta.sin().atan2(delta.cos());
        r.weight=(r.weight-dt*6.4).max(0.);
        if r.sit==0. && turn.abs()>1.18 {
            if r.weight<0.01 { r.pivot=Some((turn.clamp(-1.98,1.98),0.)); }
            return Some(r.pose());
        }
        r.align(turn,3.1,dt);
        if r.sit==0. && (r.weight>0.001 || turn.abs()>0.02) {return Some(r.pose());}
        let prev=r.sit;
        r.sit=(r.sit+if playing { dt/1.65 } else { -dt/1.46 }).clamp(0.,1.);
        for contact in [0.235,0.44] {
            if (prev<contact)!=(r.sit<contact) {
                if let Some(a)=&self.audio { a.play("Shuffle",r.centre()); }
            }
        }
        if (prev<0.67 && r.sit>=0.67) || (prev>0.84 && r.sit<=0.84) {
            if let Some(a)=&self.audio { a.play(if playing { "BagSit" } else { "BagRise" },seat+Vec3::Y*0.32); }
        }
        self.chess.seated=self.chess.active && r.sit>=1.;
        let mut pose=r.pose();
        if let Some((point,weight,pinch))=moving_piece {
            let local=Quat::from_rotation_y(-r.yaw)*(point-seat-Vec3::Y*r.bag_height());
            pose.chess_reach=Some((local,weight,pinch));
        }
        Some(pose)
    }

    fn service_route(&self, floor: &Floor) -> Option<VecDeque<Vec3>> {
        let start=self.resident.position;
        let cup=flat(self.cup());
        // Try the comfortable reach first. Keep stops on the aisle side
        // of a desk or bed even when the player's chair is pulled out.
        for radius in [0.628,0.527,0.728,0.448] {
            let stops:[Vec3;24]=std::array::from_fn(|i| {
                let a=i as f32*PI/12.;
                cup+vec3(a.cos(),0.,a.sin())*radius
            });
            if let Some(path)=floor.route(start,&stops) { return Some(path); }
        }
        None
    }
    fn serve(&mut self, dt:f32, pose:&mut RoomMotion) {
        let Some(mut order)=self.drink.service else { return; };
        let r=&self.resident;
        let offset=flat(self.cup()-r.position);
        let turn=offset.x.atan2(offset.z)+0.23-r.yaw;
        let facing=turn.sin().atan2(turn.cos()).abs()<0.12;
        let nearby=(0.405..0.761).contains(&offset.length());
        let reached=nearby && facing && r.bed==0.
            && r.pivot.is_none() && r.goal.is_none() && r.weight<0.015 && self.airtime==0.;
        order.age+=dt;
        if order.age-dt<3.2 && order.age>=3.2 && !nearby && r.goal.is_none() && r.pivot.is_none() {
            self.displays.notice(if super::russian() { "Оставь место рядом с кружкой, чтобы я могла подойти" }
                else { "Leave some room next to the mug so I can reach it" }.into());
        }
        if order.age>28. && order.pour<2.51 {
            self.cancel_service();
            self.notice(if super::russian() { "Нет прохода к кружке. Освободи место рядом." }
                        else { "The mug is out of reach. Make some room nearby." }.into());
            return;
        }
        if reached && order.age>=0.5 {
            if order.pour<0.82 || self.drink.aligned || order.pour>=2.51 { order.pour+=dt; }
            if order.pour>=0.89 {
                self.drink.tea=order.tea;
                let fill=smooth(((order.pour-0.89)/1.62).clamp(0.,1.));
                self.drink.level=order.start+(1.-order.start)*fill;
            }
        } else if order.pour>0. {
            // Moving away with the cup interrupts the pour, never refills at a distance.
            if order.pour>=2.51 { order.pour+=dt; }
            else {
                order.start=self.drink.level;
                order.pour=(order.pour-dt*3.).min(0.73).max(0.);
            }
        }
        if order.pour>=3.32 {
            self.cancel_service();
            return;
        }
        if r.bed==0. { pose.serving=Some(self.serving_arm(order)); }
        self.drink.service=Some(order);
    }

    fn depart(&mut self, join: bool) {
        let from=self.resident.position;
        if self.drink.service.is_some() && (0.405..0.761).contains(&from.distance(flat(self.cup()))) {
            self.resident.pause=0.16;
            return;
        }
        let floor=Floor::new(self);
        let path=if self.drink.service.is_some() {
            self.resident.cup_target=Some(flat(self.cup()));
            self.service_route(&floor)
        } else if join {
            floor.route(from,&[FOOT])
        } else if from.distance(FOOT)<0.12 {
            floor.route(from,&[GATE])
        } else if (from.z>3.)!=(self.eye.z>3.) {
            let choices=if self.eye.z>3. { &SPOTS[7..] } else { &SPOTS[..7] };
            floor.route(from,choices)
        } else {
            let short=(self.resident.departures%3==1).then(|| {
                let sign=if self.resident.departures%2==0 { 1. } else { -1. };
                [0.58,-0.67,1.42,-1.34].into_iter().map(|angle|
                    from+Quat::from_rotation_y(self.resident.yaw+angle*sign)*Vec3::Z*0.83)
                    .find(|&to| floor.clear(from,to))
            }).flatten();
            if let Some(p)=short { Some(VecDeque::from([p])) } else {
                (1..=SPOTS.len()).map(|i| (self.resident.destination+i)%SPOTS.len())
                    .find(|&i| (from.z>3.)==(SPOTS[i].z>3.) && from.distance(SPOTS[i])>0.48 && floor.clear(from,SPOTS[i]))
                    .map(|i| { self.resident.destination=i; VecDeque::from([SPOTS[i]]) })
            }
        };
        let Some(path)=path else { self.resident.pause=0.32; return; };
        self.resident.focus=None;
        self.resident.start_route(path,self.settings.agent_stride_m);
    }
    pub(in crate::ui) fn needs_approach(&self)->bool {
        self.interactions.running() || self.resident.rest.is_some() || self.resident.bag.is_some()
            || self.invite || self.resident.resting || self.resident.bed>0.
    }

    pub(in crate::ui) fn advance_resident(&mut self, dt:f32, free:bool, ready:bool, can_lift:bool,
        can_reach:bool, turn:f32) -> RoomMotion {
        self.can_lift = can_lift;
        self.can_serve=can_reach && turn.abs()<0.001;
        if self.drink.service.is_some() && (!can_reach || turn.abs()>0.05) {
            self.cancel_service();
            self.notice(if super::russian() { "Подача прервана. Агент занят." }
                        else { "Service interrupted. The companion is busy." }.into());
        }
        if !can_lift && self.carry.is_some() { self.finish_carry(); }
        if let Some(pose) = self.advance_carry(dt) {
            self.resident.weight=0.;
            self.resident.settled=0.;
            self.follow_gaze(dt,pose);
            return pose;
        }
        // Paired scenes can own the pose while the other throw is moving.
        if let Some(slot)=&mut self.resident.rest {
            if slot.leaving {slot.covered=false;}
            slot.blanket=(slot.blanket+if slot.covered {dt/1.16} else {-dt/0.82}).clamp(0.,1.);
        }
        let free = free && !self.decor.visible && self.wheel!=Some(Object::Resident);
        self.chess.suspended=!(free && can_lift);
        #[cfg(all(windows,feature="vr"))]
        if let Some(pose)=self.vr_balance_step(dt,free){
            self.follow_gaze(dt,pose);
            return pose;
        }
        #[cfg(all(windows,feature="vr"))]
        let free=free && !self.vr_pauses_autonomy() && !self.vr_visit_holds() && !self.vr_thanking();
        #[cfg(windows)]
        let free=free && !self.room_wall_holds() && !self.room_texting() && !self.room_meditating();
        let mut pose = if self.interactions.settled() {self.resident.pose()} else {self.step_resident(dt,free)};
        self.advance_scene(if free {dt} else {0.},ready);
        self.serve(if free {dt} else {0.},&mut pose);
        self.use_fixture(if free {dt} else {0.},&mut pose);
        let r = &mut self.resident;
        let stationary = free && !self.interactions.reserved() && r.goal.is_none() && r.pivot.is_none() && r.bed==0. && r.bag.is_none() && r.rest.is_none() && r.weight<0.03;
        r.settled = (r.settled + if stationary { dt*1.65 } else { -dt*5. }).clamp(0.,1.);
        pose.idle = smooth(r.settled);
        let ray = flat(self.eye-r.position).normalize_or_zero();
        pose.rear = (Quat::from_rotation_y(r.yaw+turn)*Vec3::Z).dot(ray) < -0.45
            && r.bed==0. && r.bag.is_none() && r.rest.is_none() && r.pivot.is_none();
        self.follow_gaze(dt,pose);
        pose
    }

    // Keep the game player's camera, seat and controls parked during a call.
    pub(super) fn portrait_walk(&mut self, dt:f32) -> RoomMotion {
        if !self.dance_on_floor() || self.invite || self.resident.resting
            || self.resident.focused() || self.apartment.holds_position()
            || self.interactions.reserved() || self.motion.is_some() {
            return RoomMotion::default();
        }
        let r=&mut self.resident;
        if dt<=0. {return r.pose();}
        if !r.walking() {
            r.weight=(r.weight-dt*5.).max(0.);
            r.pause-=dt;
            if r.pause>0. {return r.pose();}
            // Walk between existing photo spots, including the living room.
            let from=r.position;
            let next=(r.destination+1)%SPOTS.len();
            let floor=Floor::new(self);
            let path=floor.route(from,&[SPOTS[next]]);
            let r=&mut self.resident;
            r.destination=next;
            if let Some(path)=path {
                r.start_route(path,self.settings.agent_stride_m);
            } else {
                r.pause=1.;
                return r.pose();
            }
        }
        self.step_resident(dt,true)
    }

    fn step_resident(&mut self, dt: f32, free: bool) -> RoomMotion {
        if !free {
            self.resident.weight = (self.resident.weight-dt*4.8).max(0.);
            if self.resident.sit>0. {
                if let Some(pose)=self.chess_seat(0.) { return pose; }
            }
            return self.resident.pose();
        }
        if let Some(pose)=self.chess_seat(dt) { return pose; }
        if self.rest_step(dt) {
            self.resident.weight=(self.resident.weight-dt*5.6).max(0.);
            return self.resident.pose();
        }
        let on_order=self.drink.service.is_some();
        if on_order {
            self.resident.resting=false;
            if self.resident.cup_target.is_some_and(|p| p.distance(flat(self.cup()))>0.185) {
                self.resident.redirect();
            }
        }
        let clearing_foot=self.invite && self.foot_seat() && self.seat==Some(Object::Bed) && self.resident.bed>0.;
        let join = self.drink.service.is_none() && (self.resident.resting || clearing_foot ||
            (self.invite && self.recline>0.6 && !self.stand_requested &&
            !self.motion.as_ref().is_some_and(|m| m.action==Action::Rest)));
        let r = &mut self.resident;
        if join!=r.joining {
            r.joining=join;
            r.redirect();
        }
        let directed=on_order || join || r.focus.is_some();
        if let Some((angle,t)) = r.pivot {
            r.turn_rate=0.;
            let duration=if directed || r.goal.is_some() { 0.27+0.165*angle.abs() }
                else { 0.34+0.198*angle.abs() };
            let next = (t+dt/duration).min(1.);
            r.yaw += angle*(RoomMotion::turn_progress(next)-RoomMotion::turn_progress(t));
            for (contact,sign) in [(0.465,1.),(0.965,-1.)] {
                if t<contact && next>=contact {
                    let foot = r.position+Quat::from_rotation_y(r.yaw)*Vec3::X*(angle.signum()*sign*0.097);
                    if let Some(a)=&self.audio { a.play("Shuffle",foot); }
                }
            }
            r.pivot=(next<1.).then_some((angle,next));
            return r.pose();
        }
        let arrived = join && r.position.distance(FOOT)<0.021;
        if r.bed>0. || arrived {
            let turn = PI-r.yaw;
            let turn = turn.sin().atan2(turn.cos());
            r.weight = (r.weight-dt*5.).max(0.);
            if turn.abs()>1.08 && r.bed==0. {
                if r.weight<0.001 { r.pivot=Some((turn.clamp(-2.10,2.10),0.)); }
                return r.pose();
            }
            r.align(turn,2.,dt);
            if turn.abs()<0.018 && r.weight<0.001 {
                let old = r.bed;
                r.bed = (old+if arrived { dt/3.92 } else { -dt/3.46 }).clamp(0.,1.);
                let source = r.centre()+Vec3::Y*0.68;
                let cue = if old<0.28 && r.bed>=0.28 { Some("BedSitDown") }
                    else if old<0.76 && r.bed>=0.76 { Some("BedLieDown") }
                    else if old>0.88 && r.bed<=0.88 { Some("BedRollOver") }
                    else if old>0.27 && r.bed<=0.27 { Some("BedRise") } else { None };
                if let (Some(a),Some(name)) = (&self.audio,cue) { a.play(name,source); }
            }
            return r.pose();
        }
        r.pause -= dt;
        if let Some((end,attempts))=r.retry {
            r.weight=(r.weight-dt*7.8).max(0.);
            if r.pause>0. { return r.pose(); }
            let from=r.position;
            let path=Floor::new(self).route(from,&[end]);
            let r=&mut self.resident;
            if let Some(path)=path {
                r.retry=None;
                r.start_route(path,self.settings.agent_stride_m);
            } else if attempts>1 {
                r.retry=Some((end,attempts-1));
                r.pause=0.27;
            } else {
                r.stop_walking();
                self.apartment.blocked();
            }
            return r.pose();
        }
        if r.goal.is_none() && r.pause<=0. && (directed || r.weight<0.001) {
            if on_order || join {
                self.depart(join);
            } else if !self.apartment.holds_position() && !self.interactions.reserved() {
                // Between model choices keep natural idle motion and gaze,
                // without dispatching the companion to a random destination.
                if self.apartment.local_routine() { self.depart(false); }
                else { r.focus=None; }
            }
        }
        if self.resident.goal.is_some() {
            let goal=self.resident.ahead(1.4).0;
            if self.wait_for_door(self.resident.position,goal) {
                self.resident.weight=(self.resident.weight-dt*7.8).max(0.);
                return self.resident.pose();
            }
        }
        let r = &self.resident;
        let moving=r.goal.is_some();
        let preview=(0.68*r.stride).clamp(0.42,0.84);
        let (ahead,distance,_)=r.ahead(preview);
        let finish=r.path.back().copied().or(r.goal).unwrap_or(r.position);
        let facing=if join { -Vec3::Z }
            else if on_order { Quat::from_rotation_y(0.23)*flat(self.cup()-finish) }
            else if let Some(i)=r.bag { flat(super::TABLE-Resident::bag_anchor(i)) }
            else { flat(r.focus.unwrap_or(self.eye)-finish) };
        let wrap=|a:f32|a.sin().atan2(a.cos());
        let end_yaw=if facing.length_squared()>0.0001 {facing.x.atan2(facing.z)} else {r.yaw};
        let path=ahead-r.position;
        let heading=if path.length_squared()>0.00001 {path.x.atan2(path.z)} else {r.yaw};
        let arrival=smooth(1.-(distance/preview).min(1.));
        let desired=if !moving {end_yaw} else if directed {
            heading+wrap(end_yaw-heading).clamp(-1.03,1.03)*arrival
        } else {heading};
        let turn=wrap(desired-r.yaw);
        let r=&mut self.resident;
        // Leave small changes of attention to the eyes and neck. Only a
        // genuine about-face needs a planted turn before the first step.
        let threshold=if moving {1.86} else if directed {1.16} else {1.72};
        if moving || directed || turn.abs()<=threshold { r.attention_delay=0.; }
        else { r.attention_delay+=dt; }
        if r.weight<0.01 && turn.abs()>threshold && (moving || directed || r.attention_delay>2.2) {
            r.attention_delay=0.;
            r.weight=0.;
            let residual=if moving {0.72} else if directed {0.16} else {0.57};
            r.pivot=Some((turn.signum()*(turn.abs()-residual).min(2.06),0.));
            return r.pose();
        }
        if moving || directed {r.align(turn,if moving {3.85} else {2.65},dt);}
        else {r.turn_rate=0.;}
        if moving && r.windup>0. {
            r.windup=(r.windup-dt).max(0.);
            if r.windup>LOAD_TIME-0.12 || turn.abs()>1.14 {return r.pose();}
        }
        let brake=if moving {(distance/(0.27*r.stride).max(0.07)).sqrt().clamp(0.24,1.)} else {0.};
        r.weight+=(brake-r.weight).clamp(-dt*4.8,dt*4.6);
        if moving {
            let bend=smooth(((turn.abs()-0.38)/1.07).clamp(0.,1.));
            let formal=if on_order {0.82} else if directed {0.18+0.57*arrival} else {0.08};
            r.formal+=(formal-r.formal)*(1.-(-dt*5.2).exp());
            let speed=(self.settings.agent_mps*if directed {1.105} else {0.90})
                .min((1.35*r.stride).max(0.32))*(1.-0.72*bend);
            let (mut next,mut step,mut crossed)=r.ahead(dt*speed*r.weight);
            let from=r.position;
            let floor=Floor::new(self);
            let r=&mut self.resident;
            let mut clear=step==0. || floor.clear(from,next);
            // A long frame can span two arc segments. Don't cut across their obstacle.
            if !clear && crossed>0 {
                if let Some(corner)=r.goal {
                    next=corner;
                    step=from.distance(next);
                    crossed=1;
                    clear=step==0. || floor.clear(from,next);
                }
            }
            if clear {
                r.step_to(next,step,dt,self.audio.as_ref());
            }
            if !clear {
                // Keep the requested stop when a player cuts across a route.
                // Bed and drink orders already recalculate their own goals.
                if r.focus.is_some() {
                    r.retry=r.path.back().copied().or(r.goal).map(|p| (p,7));
                    r.goal=None;
                    r.path.clear();
                } else {
                    r.redirect();
                }
                r.pause=0.16;
            } else if crossed>0 {
                for _ in 0..crossed {r.goal=r.path.pop_front();}
                if r.goal.is_none() {
                    r.windup=0.;
                    r.pause=if on_order || join || next.distance(GATE)<0.02 { 0. }
                        else if r.focus.is_some() { 5. }
                        else { self.settings.agent_pause_seconds+(r.destination%4) as f32*1.35 };
                }
            }
        }
        self.resident.pose()
    }

    fn follow_gaze(&mut self,dt:f32,pose:RoomMotion) {
        let r=&self.resident;
        let head=r.dimensions[1]+r.dimensions[0]+(r.bag_height()-r.dimensions[0])*r.bag_drop();
        #[cfg(all(windows,feature="vr"))]
        let head=head-0.634*0.68*r.dimensions[0]*self.vr_visit_weight();
        let to_local=|point:Vec3|Quat::from_rotation_y(-r.yaw)*(point-r.centre());
        let mut aim=if r.goal.is_some() {
                let (point,remaining,_)=r.ahead(0.96);
                let mut along=to_local(point);
                let focus=if self.drink.service.is_some() {Some(self.cup())} else {r.focus};
                if let Some(target)=focus {
                    let at=to_local(target);
                    if at.y>0.08 {along.y=head-0.11*remaining;}
                    along=along.lerp(at,smooth(((0.96-remaining)/0.82).clamp(0.,1.)));
                }
                along
            }
            else if let Some((grip,_,_))=pose.fixture {grip}
            else if self.drink.service.is_some() {to_local(self.cup())}
            else if let Some((at,_,_))=self.chess.hand_target() {to_local(at)}
            else if self.interactions.running() {to_local(self.eye)}
            else {to_local(r.focus.or_else(||self.senses.gaze()).unwrap_or(self.eye))};
        // A floor marker indicates direction, not a request to stare at the shoes.
        let distance=aim.x.hypot(aim.z).max(0.25);
        if aim.y<0.08 && (r.goal.is_some() || r.focus.is_some()) {aim.y=head-0.11*distance;}
        let mut yaw=aim.x.atan2(aim.z.max(0.18));
        if let Some((angle,t))=r.pivot {
            // A wide turn can span two planted steps. Keep looking ahead
            // through the foot change instead of recentring between steps.
            let ahead=if r.goal.is_some() || r.focus.is_some() {
                aim.x.atan2(aim.z)*angle.signum()
            } else {0.};
            let remaining=angle.abs()*(1.-RoomMotion::turn_progress(t));
            yaw=angle.signum()*remaining.max(ahead);
        }
        let pitch=(aim.y-head).atan2(distance);
        let rest=pose.relax.map_or(0.,|s|smooth((s.time/0.28).min(1.)));
        let gain=(0.68+0.12*pose.preload.abs())*(1.-rest)*(1.-pose.carry.map_or(0.,|(_,w)|w));
        let target=vec3(yaw.clamp(-0.75,0.75),pitch.clamp(-0.70,0.50),gain);
        let r=&mut self.resident;
        super::follow(&mut r.gaze,&mut r.gaze_velocity,target,if r.pivot.is_some(){22.}else{14.},dt);
    }

    pub(in crate::ui) fn look_at_player(&self) -> (Vec3,f32) {
        let r=&self.resident;
        let (yaw,pitch)=(r.gaze.x,r.gaze.y);
        let eye=r.dimensions[0]+r.dimensions[1];
        (Vec3::Y*eye+2.*vec3(yaw.sin(),pitch.tan(),yaw.cos()),r.gaze.z.clamp(0.,1.))
    }
}
