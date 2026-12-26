use super::{Action, Mat4, Object, Quat, Room, Vec3, BAGS, TABLE, smooth, vec3};
use std::f32::consts::{FRAC_PI_2,PI};

// Local -Z points out of the seat. The corner bag opens toward the aisle.
const BAG_YAW: [f32;2]=[PI-0.235,0.];
// The two panels share a travel limit, never the same rail or the other panel's grip.
const TRAVEL:f32=0.69;
const TRACKS:[f32;2]=[-2.988,-2.899];
const CENTRES:[f32;2]=[-2.084,-1.116];

fn direction(i:usize)->f32 { if i==0 {1.} else {-1.} }

impl Room {
    pub(super) fn bag(&self) -> Option<usize> {
        match self.seat.or_else(|| self.motion.as_ref().map(|m| m.object)) {
            Some(Object::Beanbag(i)) => Some(i),
            _ => None,
        }
    }

    pub(super) fn seat_yaw(&self) -> f32 {
        if let Some(i)=self.bag() { BAG_YAW[i] }
        else if let Some(i)=self.dining_seat() { if i==0 { PI } else { 0. } }
        else if self.at_fixture(Object::Toilet) { PI }
        else if self.at_fixture(Object::Bath) { FRAC_PI_2*(1.-self.tub_turn()) }
        else if self.on_sofa() || (self.on_bed && !self.foot_seat()) { -FRAC_PI_2 } else { 0. }
    }

    pub(super) fn bag_hips(i:usize) -> Vec3 {
        BAGS[i]-Self::bag_back(i)*0.142
    }

    pub(super) fn bag_back(i:usize) -> Vec3 { Quat::from_rotation_y(BAG_YAW[i])*Vec3::Z }

    pub(super) fn game_at(i:usize, table:bool) -> Vec3 {
        if i==2 {
            return if table { TABLE+vec3(0.052,0.0265,0.096) } else { vec3(2.694,2.014,-0.675) };
        }
        if table { TABLE+vec3(0.048,0.037,0.) }
        else { vec3(2.694,1.979,-1.535+0.43*i as f32) }
    }

    pub(super) fn book_at(i:usize) -> Vec3 {
        [vec3(-2.688,2.0165,0.893),vec3(-2.688,2.5445,0.618)][i]
    }

    pub(super) fn game_pose(&self, i:usize) -> Mat4 {
        let shelf=Self::game_at(i,false);
        let table=Self::game_at(i,true);
        let flat=Quat::from_rotation_z(-FRAC_PI_2);
        let Some(m)=self.motion.as_ref().filter(|m| m.object==Object::Game(i)
            && matches!(m.action,Action::PlaceGame|Action::StoreGame)) else {
            return if self.game_box==Some(i) { Mat4::from_rotation_translation(flat,table) }
                else { Mat4::from_translation(shelf) };
        };
        let time=if m.action==Action::StoreGame { m.duration-m.time } else { m.time };
        let t=smooth(((time-0.25)/(m.duration-0.50)).clamp(0.,1.));
        // Pull clear of the shelf edge before lowering the lid past the brackets.
        let mut p=shelf.lerp(table,smooth(((t-0.27)/0.73).clamp(0.,1.)));
        p.x-=0.5*smooth((t/0.28).min(1.))*(1.-smooth(((t-0.37)/0.63).clamp(0.,1.)));
        p.y+=0.083*(std::f32::consts::PI*t).sin();
        let free=smooth((t.min(1.-t)*5.).min(1.));
        p=p.lerp(self.body_space.grip(self.eye,p,0.17),free);
        let rot=Quat::IDENTITY.slerp(flat,smooth(((t-0.32)/0.58).clamp(0.,1.)));
        Mat4::from_rotation_translation(rot,p)
    }

    pub(super) fn book_pose(&self, i:usize) -> Mat4 {
        if i==0 && (self.book_held204() || self.book_on_bridge204()
            || self.motion.as_ref().is_some_and(|m|m.object==Object::Book(0) && matches!(m.action,Action::PlaceGame|Action::StoreGame))){
            return self.book_transform204();
        }
        let home=Self::book_at(i);
        let Some(m)=self.motion.as_ref().filter(|m| m.object==Object::Book(i) && m.action==Action::ReadBook) else {
            return Mat4::from_translation(home);
        };
        let hold=m.time.min(m.duration-m.time);
        let lift=smooth(((hold-0.20)/0.68).clamp(0.,1.));
        let turn=smooth(((m.time-1.42)/0.82).clamp(0.,1.))*2.94;
        let rot=self.rotation()*Quat::from_rotation_y(-0.18+turn);
        let mut p=home.lerp(self.eye+self.rotation()*vec3(-0.024,-0.047,-0.396),lift);
        p.y+=0.123*(1.-lift)*lift;
        p=p.lerp(self.body_space.grip(self.eye,p,0.136),lift);
        Mat4::from_rotation_translation(Quat::IDENTITY.slerp(rot,lift),p)
    }

    pub(super) fn handle_window(&mut self, i:usize, opening:bool, prev:f32, t:f32, end:f32) {
        let u=if opening { t } else { end-t };
        self.latch=direction(i)*smooth(((u-0.24)/0.21).clamp(0.,1.));
        self.sash=direction(i)*smooth(((u-0.50)/(end-0.79)).clamp(0.,1.));
        let latch=if opening { 0.30 } else { end-0.4 };
        let slide=if opening { 0.50 } else { 0.29 };
        if prev<latch && t>=latch { self.sound("Latch",self.window_grip(i)); }
        if prev<slide && t>=slide {
            self.sound(if opening { "WindowSashOpen" } else { "WindowSashClose" },self.window_grip(i));
        }
    }

    pub(super) fn drag_sash109(&mut self,i:usize,travel:f32) {
        let travel=travel.clamp(0.,1.);
        self.sash=direction(i)*travel;
        self.latch=direction(i)*smooth((travel/0.095).clamp(0.,1.));
    }

    pub(super) fn sash_offset(&self)->f32 { self.sash*TRAVEL }

    pub(super) fn window_panel(&self,i:usize)->Vec3 {
        let shift=(direction(i)*self.sash_offset()).max(0.)*direction(i);
        vec3(TRACKS[i],1.64,CENTRES[i]+shift)
    }

    pub(super) fn window_grip(&self,i:usize)->Vec3 {
        let d=direction(i);
        let base=self.window_panel(i)+vec3(0.,-0.09,-0.334*d);
        let unlocked=(d*self.latch).max(0.);
        let angle=1.5*unlocked;
        let latch=base+vec3(0.068,-0.036*angle.sin(),0.036*d*angle.cos());
        latch.lerp(base+vec3(0.069,-0.145,0.),smooth(unlocked))
    }

    pub(super) fn window_midpoint(i:usize)->Vec3 {
        vec3(TRACKS[i]+0.069,1.42,CENTRES[i]+direction(i)*(0.5*TRAVEL-0.334))
    }
}
