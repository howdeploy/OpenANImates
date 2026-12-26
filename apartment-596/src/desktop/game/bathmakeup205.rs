
use super::{Room,Vec3};
pub(super) const PIVOT:Vec3=Vec3::new(5.430,1.788,6.806);
pub(super) const FACE:Vec3=Vec3::new(5.430,1.788,6.794);
#[derive(Default)]
pub(super) struct State;
impl State {
    pub(super) fn angle(&self)->f32{0.}
    pub(super) fn step(&mut self,_dt:f32){}
}
impl Room {
    pub(super) fn makeup205_anchor(&self)->Vec3{FACE}
}
pub(super) fn removed_mount269(tag:&str,count:usize,lo:[f32;3],hi:[f32;3])->bool{
    // Shared BathShell has a separate slotted backplate plus two screws.
    // Exact bounded matching also works after unrelated primitive reordering.
    let close=|a:[f32;3],b:[f32;3]|(0..3).all(|i|(a[i]-b[i]).abs()<0.00008);
    match (tag,count){
        ("metal.d6a361",324)=>close(lo,[5.387,1.750,6.9245])&&close(hi,[5.473,1.826,6.9318]),
        ("metal.c79a61",180)=>[5.392,5.460].into_iter().any(|x|
            close(lo,[x,1.783,6.9224])&&close(hi,[x+0.008,1.793,6.9256])),
        _=>false,
    }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
    use super::{Action,Object,vec3};
    let mut r=Room::default();r.has_resident=false;r.eye=vec3(5.27,1.59,6.04);
    let p=(FACE-r.eye).normalize();
    r.yaw=(-p.x).atan2(-p.z);r.pitch=p.y.asin();
    assert!(r.aim(true).0!=Some(Object::BathMakeup205));
    assert!(r.target()!=Some(Object::BathMakeup205));
    assert!(!r.available(Object::BathMakeup205).contains(&Action::Inspect));
    assert!(removed_mount269("metal.d6a361",324,[5.387,1.750,6.9245],[5.473,1.826,6.9318]));
    assert!(removed_mount269("metal.c79a61",180,[5.392,1.783,6.9224],[5.400,1.793,6.9256]));
    assert!(removed_mount269("metal.c79a61",180,[5.460,1.783,6.9224],[5.468,1.793,6.9256]));
    assert!(!removed_mount269("metal.d6a361",324,[5.413,1.568,6.846],[5.483,1.64,6.931]));
    // The main mirror stays interactive and on its independent plane.
    r.eye=vec3(4.88,1.62,6.06);
    let p=(vec3(4.881,1.6215,6.859)-r.eye).normalize();
    r.yaw=(-p.x).atan2(-p.z);r.pitch=p.y.asin();
    r.bath_air203.visual203("steam");
    assert!(r.target()==Some(Object::BathGlass203) && r.bath_air_wipe_hit203().is_some());
    std::fs::write(out.join("bath-no-mini269.txt"),"PASS: old mini-mirror ray and actions absent, precise mount only, main mirror still accepts native wipe target.").unwrap();
}

