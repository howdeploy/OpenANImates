//! Optional grocery checkmarks on the existing upper fridge door.
use super::{Vec3,vec3,kitchen};

pub(super) const ROW_Y:[f32;3]=[1.504,1.457,1.410];
const SURFACE_X:f32=-3.01258;
const WIDTH:(f32,f32)=(3.994,4.146);
const Z_MARK:f32=4.119;

pub(super) fn name(i:usize)->(&'static str,&'static str) {
    match i {
        0=>("Молоко","Milk"),
        1=>("Чай","Tea"),
        _=>("Юдзу","Yuzu"),
    }
}
pub(super) fn point(i:usize,door:f32)->Vec3 {
    kitchen::moved(vec3(SURFACE_X,ROW_Y[i],Z_MARK),door)
}
pub(super) fn normal(door:f32)->Vec3 {
    let (s,c)=(1.78*door).sin_cos();
    vec3(c,0.,-s)
}
pub(super) fn hit(eye:Vec3,ray:Vec3,door:f32)->Option<(usize,f32)> {
    let n=normal(door);
    let denom=n.dot(ray);
    if denom>= -0.08{return None;}
    let depth=n.dot(point(0,door)-eye)/denom;
    if !depth.is_finite() || depth<=0.{return None;}
    let at=eye+ray*depth;
    // The tangent contains the original +Z direction after the same swing.
    let z=Z_MARK+(at-point(0,door)).dot(vec3(-n.z,0.,n.x));
    if !(WIDTH.0..=WIDTH.1).contains(&z){return None;}
    ROW_Y.iter().position(|&y|(at.y-y).abs()<=0.0175).map(|i|(i,depth))
}
