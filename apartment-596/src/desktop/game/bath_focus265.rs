
use super::{Room,Vec3};

pub(super) fn slab(o:Vec3,v:Vec3,p:Vec3,h:Vec3,limit:f32)->Option<f32>{
    if !limit.is_finite() || limit<=0. {return None;}
    let (mut lo,mut hi)=(0.0f32,limit);
    for i in 0..3{
        let d=o[i]-p[i];
        if v[i].abs()<1.0e-7{
            if d.abs()>h[i]{return None;}
        }else{
            let a=(-h[i]-d)/v[i];let b=(h[i]-d)/v[i];
            lo=lo.max(a.min(b));hi=hi.min(a.max(b));
            if hi<lo{return None;}
        }
    }
    (lo>0.001).then_some(lo)
}

pub(super) fn sleeve(o:Vec3,v:Vec3,p:Vec3,h:Vec3,depth:f32,reach:f32)->Option<f32>{
    let at=slab(o,v,p,h+Vec3::splat(0.0045),reach)?;
    // The held target's fringe can be at most slightly forward of the real
    // nearest live selection. A real surface in front always gets the click.
    (at<=depth && at>=depth-0.021).then_some(at)
}

#[cfg(feature="room-dev")]
pub(super) fn verify(out:&std::path::Path){
    use super::{Object,Vec3,vec3,bathwater203_state::{Outlet203,Drain203},bath_book204::Site,placement::Surface};
    let mut r=Room::default();
    assert_eq!(r.water.fill_caption265(),None);
    r.water.mixer203.outlet=Outlet203::Spout;
    r.water.mixer203.drain=Drain203::Shut;
    r.water.shower=true;
    for _ in 0..120 {r.water_tick(0.016);r.tick(0.016);}
    assert!(r.water.fill_caption265().is_some_and(|p|p>0 && p<100));
    r.water.mixer203.drain=Drain203::Open;
    assert_eq!(r.water.fill_caption265(),None);
    r.water.mixer203.drain=Drain203::Shut;r.water.shower=false;
    assert_eq!(r.water.fill_caption265(),None);
    r.water.shower=true;r.water.mixer203.outlet=Outlet203::Rain;
    assert_eq!(r.water.fill_caption265(),None);
    let o=Vec3::ZERO;let v=Vec3::X;let p=vec3(1.0,0.,0.);let h=Vec3::splat(0.020);
    assert!(sleeve(o,v,p,h,0.983,1.2).is_some());
    assert!(sleeve(o,v,p,h,0.940,1.2).is_none());
    assert!(sleeve(o+Vec3::Y*0.03,v,p,h,0.983,1.2).is_none());
    assert!(sleeve(o,v,p,h,0.983,0.95).is_none());
    r=Room::default();r.has_resident=false;r.bath_bridge203=true;
    let mut found=None;
    for x in [5.24,5.35,5.44,5.51] {for z in [5.43,5.56,5.67,5.79]{
        r.eye=vec3(x,1.58,z);
        let q=r.bridge_anchor239()-r.eye;
        let d=q.normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        if r.aim(true).0==Some(Object::BathBridge203) && r.bridge_free_cues265(r.eye).iter().all(Option::is_some){
            found=Some(r.eye);break;
        }
    }}
    assert!(found.is_some(),"both free sockets are visible from at least one actual tray ray");
    r.eye=found.unwrap();
    r.book_204=Site::Bridge;
    assert!(r.bridge_free_cues265(r.eye)[0].is_none());
    r.book_204=Site::Home;r.drink.held=false;r.drink.place=Surface::BathBridge203;
    assert!(r.bridge_free_cues265(r.eye)[1].is_none());
    r.bath_bridge203=false;
    assert_eq!(r.bridge_free_cues265(r.eye),[None;2]);
    std::fs::write(out.join("bath-focus265.txt"),"PASS strict brush fringe and no retention through nearer occluder or past reach; manual spout level progress only while rising; concurrent independent real tray socket cues hide when occupied or tray stowed.").unwrap();
}

