//! A collision-free camera; the physical player remains parked until a safe exit.
use glam::{vec3, Quat, Vec3};

pub(super) const SPAWN: Vec3=vec3(0.12,1.58,1.24);
const EYE_LEVEL: f32=1.58;
const FLIGHT_LIMIT: f32=48.;
fn ground_eye(x:f32,z:f32)->Vec3 { vec3(x,EYE_LEVEL+super::entry_level::eye_offset(x,z),z) }

#[derive(Clone, Copy)]
pub(super) struct Flight {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    entry: Vec3,
}

impl Flight {
    pub fn new(eye:Vec3,yaw:f32,pitch:f32)->Self { Self {eye,yaw,pitch,entry:eye} }
    pub fn rotation(self)->Quat { Quat::from_rotation_y(self.yaw)*Quat::from_rotation_x(self.pitch) }

    pub fn look(&mut self,yaw:f32,pitch:f32) {
        use std::f32::consts::{PI,TAU};
        self.yaw=(self.yaw+yaw+PI).rem_euclid(TAU)-PI;
        self.pitch=(self.pitch+pitch).clamp(-1.55,1.55);
    }

    pub fn advance(&mut self,strafe:f32,forward:f32,lift:f32,speed:f32,dt:f32) {
        let delta=self.rotation()*vec3(strafe,0.,-forward)+Vec3::Y*lift;
        // Keep a full travel speed when keys combine; a long stalled frame
        // cannot send the camera several metres ahead on the next event.
        self.eye=(self.eye+delta.normalize_or_zero()*speed*dt.clamp(0.,0.05))
            .clamp(Vec3::splat(-FLIGHT_LIMIT),Vec3::splat(FLIGHT_LIMIT));
    }

    pub fn landing(self,mut walkable:impl FnMut(Vec3)->bool)->Vec3 {
        let here=ground_eye(self.eye.x,self.eye.z);
        if (0.2..=2.85).contains(&self.eye.y) && walkable(here) { return here; }
        let entry=ground_eye(self.entry.x,self.entry.z);
        if walkable(entry) { return entry; }
        // A character or a moving door may occupy the parked spot now.
        // Search only near the last known good place, not across walls.
        for radius in [0.22,0.44,0.66,0.88,1.1,1.32] {
            for direction in [Vec3::X,-Vec3::X,Vec3::Z,-Vec3::Z,
                vec3(0.7071,0.,0.7071),vec3(-0.7071,0.,0.7071),
                vec3(0.7071,0.,-0.7071),vec3(-0.7071,0.,-0.7071)]
            {
                let p=entry+direction*radius; let candidate=ground_eye(p.x,p.z);
                if walkable(candidate) { return candidate; }
            }
        }
        if walkable(SPAWN) { return SPAWN; }
        // We never moved the physical player while flying. If all
        // slots became blocked, leave them at their original location.
        self.entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_follows_camera_and_lift_is_world_vertical() {
        let mut f=Flight::new(SPAWN,0.,0.);
        f.advance(0.,1.,0.,2.,0.05);
        assert!((f.eye-(SPAWN-Vec3::Z*0.1)).length()<1e-5);
        f.look(0.,0.6);
        let before=f.eye;
        f.advance(0.,0.,1.,2.,0.05);
        assert!((f.eye-(before+Vec3::Y*0.1)).length()<1e-5);
        f.advance(0.,0.,-1.,2.,0.05);
        assert!((f.eye-before).length()<1e-5);
        f.advance(0.,1.,0.,2.,0.05);
        assert!(f.eye.y>before.y);
    }
    #[test]
    fn diagonal_stall_and_flight_bound() {
        let mut f=Flight::new(Vec3::ZERO,0.,0.);
        f.advance(1.,1.,1.,2.,1.);
        assert!((f.eye.length()-0.1).abs()<1e-5);
        f.eye=Vec3::splat(47.99);
        f.advance(1.,0.,1.,20.,0.05);
        assert!(f.eye.max_element()<=48.);
    }
    #[test]
    fn landing_valid_position_and_reject_wall_or_roof() {
        let entry=vec3(1.,1.58,1.);
        let mut f=Flight::new(entry,0.,0.);
        f.eye=vec3(2.,2.2,2.);
        assert_eq!(f.landing(|_|true),vec3(2.,1.58,2.));
        assert_eq!(f.landing(|v|v.x<1.5),entry);
        f.eye.y=4.;
        assert_eq!(f.landing(|_|true),entry);
        let near=entry+Vec3::X*0.22;
        assert_eq!(f.landing(|v|v==near),near);
        assert_eq!(f.landing(|v|v==SPAWN),SPAWN);
        assert_eq!(f.landing(|_|false),entry);
    }
}
