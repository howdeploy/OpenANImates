//! Visibility graph of the current furniture footprint and the player's space.
//! Only build waypoints if no straight approach to the target is open.
use super::{Object, Quat, Room, Vec3, vec3};
use glam::{Vec2, Vec3Swizzles};
use std::collections::VecDeque;

pub(super) struct Floor {
    obstacles: Vec<(Object,Vec3,Vec3)>,
    people: [(Vec2,f32);3],
}

fn obstacle(obj: Object) -> bool {
    !matches!(obj,Object::Station(_)|Object::Tea(_)|Object::Stove|Object::Prep|Object::Soup|Object::Pan|Object::Plate|Object::FridgeFood|Object::Snack|Object::Appliance(_)|Object::Microwave(_)|Object::Beverage(_)|Object::LooseMeal(_)|Object::Resident|Object::Speaker|Object::Lamp|Object::CeilingSwitch|Object::Light(_)|Object::Mug|Object::Monitor(_)|Object::Door(_))
}

fn outside_box(from: Vec2, to: Vec2, half: Vec2) -> bool {
    // When a drawer opens into a stationary companion, allow a step out.
    if from.abs().cmple(half).all() {
        return (to.abs()-half).max_element()>(from.abs()-half).max_element() && from.dot(to)>=0.;
    }
    let (mut enter,mut exit)=(0_f32,1_f32);
    for axis in 0..2 {
        let v=to[axis]-from[axis];
        if v.abs()<0.00001 {
            if from[axis].abs()>half[axis] { return true; }
        } else {
            let a=(-half[axis]-from[axis])/v;
            let b=(half[axis]-from[axis])/v;
            enter=enter.max(a.min(b));
            exit=exit.min(a.max(b));
        }
    }
    enter>exit
}

impl Floor {
    pub fn new(room: &Room) -> Self {Self::excluding(room,None)}
    pub(super) fn excluding_dining_chair(room:&Room,i:usize)->Self{Self::excluding(room,Some(i))}
    fn excluding(room: &Room,chair:Option<usize>) -> Self {
        let mut people=[(Vec2::ZERO,0.);3];
        people[0]=(room.eye.xz(),if room.drink.service.is_some() { 0.48 } else { room.interactions.player_radius() });
        // Once both feet are in the tub the shared aisle is free again.
        if room.recline<0.25 && room.water.soak<0.78 && (room.seat.is_some() || room.sitting>0. ||
            room.motion.as_ref().is_some_and(|m| matches!(m.object,Object::Bed|Object::Chair|Object::DiningChair(_)|Object::Beanbag(_)|Object::Sofa))) {
            // The player has already vacated the aisle. Reserving the old
            // standing point can block every stop beside the chosen cushion.
            if !room.resident.rest.is_some_and(|s|s.sofa() && !s.leaving) {
                people[1]=(room.standing.xz(),0.55);
            }
            // Dining feet are under the table. Reserve the player's side
            // step instead so the companion can use the opposite aisle.
            let clearance=if let Some(i)=room.dining_seat() {
                super::dining::entry(i,room.standing).1
            } else {
                room.hips-Quat::from_rotation_y(room.seat_yaw())*Vec3::Z*0.47
            };
            people[2]=(clearance.xz(),0.51);
        }
        // Even when retracted, the handle side of a sliding leaf occupies
        // a few centimetres of the opening. Use that limit on planned paths.
        let mut obstacles:Vec<_>=room.volumes().filter(|(o,_,_)|!matches!(*o,Object::DiningChair(i) if chair==Some(i)))
            .filter(|(o,_,_)|obstacle(*o) || matches!(*o,Object::Station(i @ 0..=4) if room.kitchen.galley.slide[i]>0.1))
            .chain([super::home::door(0,1.),super::home::door(1,1.)]).collect();
        for (obj,centre,half) in &mut obstacles {
            if let Object::DiningChair(i)=*obj {
                if room.dining_seat()==Some(i) {
                    // Keep the full slide clear for Space even after scooting in.
                    let extra=super::dining::TRAVEL*0.5*(1.-room.dining[i]);
                    *centre+=super::dining::back(i)*extra;
                    half.z+=extra;
                }
            }
            let margin=if matches!(obj,Object::Chair|Object::Beanbag(_)) { 0.275 } else { 0.30 };
            *half+=Vec3::splat(margin);
        }
        Self { obstacles, people }
    }

    pub fn player_radius(&mut self,metres:f32) {self.people[0].1=metres.clamp(0.30,0.60);}

    pub fn clear(&self, from: Vec3, to: Vec3) -> bool {
        let (from,to)=(from.xz(),to.xz());
        if !super::home::inside(to.x,to.y) { return false; }
        let dp=to-from;
        for (p,r) in self.people {
            if r==0. { continue; }
            let start=from-p;
            let progress=start.dot(dp);
            if start.length_squared()<r*r && progress>=0. && dp.length_squared()>0. { continue; }
            let t=(-progress/dp.length_squared().max(1e-10)).clamp(0.,1.);
            if (start+dp*t).length_squared()<r*r { return false; }
        }
        self.obstacles.iter().all(|&(_,c,h)| outside_box(from-c.xz(),to-c.xz(),h.xz()))
    }

    fn corners(&self, start: Vec3) -> Vec<Vec3> {
        let mut points=vec![start];
        let mut add=|p: Vec2| {
            let p=vec3(p.x,0.,p.y);
            if self.clear(p,p) && points.iter().all(|v| v.distance_squared(p)>0.0004) { points.push(p); }
        };
        for &(_,c,h) in &self.obstacles {
            for x in [-1.,1.] {
                for z in [-1.,1.] { add(c.xz()+Vec2::new(x,z)*(h.xz()+Vec2::splat(0.034))); }
            }
        }
        for (p,r) in self.people {
            if r>0. {
                for i in 0..10 { add(p+Vec2::from_angle(i as f32*std::f32::consts::TAU/10.)*(r+0.048)); }
            }
        }
        points
    }

    pub fn route(&self, start: Vec3, targets: &[Vec3]) -> Option<VecDeque<Vec3>> {
        let stops:Vec<_>=targets.iter().copied().filter(|&p| self.clear(p,p)).collect();
        if stops.is_empty() { return None; }
        if let Some(to)=stops.iter().copied().filter(|&p| self.clear(start,p))
            .min_by(|a,b| start.distance_squared(*a).total_cmp(&start.distance_squared(*b))) {
            return Some(VecDeque::from([to]));
        }
        let points=self.corners(start);
        let mut costs=vec![f32::INFINITY;points.len()];
        let mut parent=vec![0;points.len()];
        let mut visited=vec![false;points.len()];
        let mut best=f32::INFINITY;
        let mut result=None;
        costs[0]=0.;
        while let Some(i)=(0..points.len()).filter(|&i| !visited[i] && costs[i]<best)
            .min_by(|&a,&b| costs[a].total_cmp(&costs[b])) {
            visited[i]=true;
            let from=points[i];
            for &stop in &stops {
                let score=costs[i]+from.distance(stop);
                if score<best && self.clear(from,stop) { best=score; result=Some((i,stop)); }
            }
            for (j,&to) in points.iter().enumerate() {
                let score=costs[i]+from.distance(to)+0.06;
                if !visited[j] && score<best && score<costs[j] && self.clear(from,to) {
                    parent[j]=i;
                    costs[j]=score;
                }
            }
        }
        let (mut i,last)=result?;
        let mut path=VecDeque::from([last]);
        while i!=0 {
            path.push_front(points[i]);
            i=parent[i];
        }
        // Cut a bend only if the full swept path clears the same inflated
        // furniture and player bounds as the original visibility graph.
        let mut rounded=VecDeque::new();
        let mut from=start;
        while let Some(corner)=path.pop_front() {
            let Some(&next)=path.front() else { rounded.push_back(corner); break; };
            let incoming=corner-from;
            let outgoing=next-corner;
            let mut radius=0.46_f32.min(0.43*incoming.length().min(outgoing.length()));
            let mut arc=None;
            while radius>=0.05 {
                let a=corner-incoming.normalize()*radius;
                let b=corner+outgoing.normalize()*radius;
                let samples=[0.,0.25,0.5,0.75,1.].map(|u|a.lerp(corner,u).lerp(corner.lerp(b,u),u));
                if samples.windows(2).all(|s|self.clear(s[0],s[1])) {
                    arc=Some(samples);
                    break;
                }
                radius*=0.5;
            }
            if let Some(points)=arc {rounded.extend(points);} else {rounded.push_back(corner);}
            from=corner;
        }
        Some(rounded)
    }
}
