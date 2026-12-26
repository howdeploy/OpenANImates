//! Explicit QA entrypoint, excluded from ordinary room updates.
use super::{Room,vec3};
use super::bathwater203_state::{Drain203,Heat203,Outlet203,Strength203};
use std::{fmt::Write,path::Path,sync::OnceLock};

fn run(r:&mut Room,seconds:f32,pattern:&[f32]) {
    let mut t=0.0;
    let mut i=0usize;
    while t+0.00001<seconds {
        let step=pattern[i%pattern.len()].min(seconds-t);
        i+=1;
        t+=step;
        r.water_tick(step);
        r.bath_air_tick203(step);
        r.tick(step);
        let air=r.bath_air203.uniforms().0;
        let water=r.water_pose()[0];
        for x in [water,air[0],air[1],air[2],air[3],r.water.shower_flow,r.water.overflow227(),r.water.outlet_heat232()] {
            assert!(x.is_finite() && (0.0..=1.0001).contains(&x),"bath lifecycle invalid {x} at {t}");
        }
    }
}

pub(super) fn verify(out:&Path) {
    static ONCE:OnceLock<()>=OnceLock::new();
    ONCE.get_or_init(||{
        let mut report=String::from("PASS BathFinal49 lifecycle / same ordered room water/air and action steps as production, isolated fresh state\n");
        let a=[1./30.];let b=[1./60.];let c=[1./120.];let d=[1./30.,1./120.,0.0625,1./60.];
        for (label,pattern) in [("30 fps",&a[..]),("60 fps",&b[..]),("120 fps",&c[..]),("jitter",&d[..])] {
            let mut r=Room::default();
            r.has_resident=false;
            r.eye=vec3(5.38,1.58,5.43);
            r.home.open[1]=true;r.home.slide[1]=1.;
            let mut max_fog=0_f32;
            for j in 0..3 {
                r.water.mixer203.drain=Drain203::Shut;
                r.water.mixer203.outlet=Outlet203::Spout;
                r.water.mixer203.strength=Strength203::Strong;
                r.water.mixer203.heat=Heat203::Hot;
                r.home.bath_vent203=false;
                r.water.shower=true;
                run(&mut r,3.5,pattern);
                assert!(r.water_pose()[0]>0.99 && r.water.overflow227()>0.10,"{label} cycle {j}: spout or overflow");
                r.water.mixer203.outlet=Outlet203::Rain;
                run(&mut r,9.,pattern);
                let fog=r.bath_air203.uniforms().0[1];
                max_fog=max_fog.max(fog);
                assert!(fog>0.13,"{label} cycle {j}: hot spray no condensate {fog}");
                r.water.shower=false;
                r.water.mixer203.drain=Drain203::Open;
                r.home.bath_vent203=true;
                r.eye=vec3(3.20,1.58,5.46);
                run(&mut r,5.,pattern);
                assert!(r.water_pose()[0]<0.00001 && !r.water.shower && r.water.shower_flow<0.00001 &&
                    r.water.overflow227()<0.00001 && r.water.drain_sound223().is_none(),
                    "{label} cycle {j}: residual drain or water outside bath");
                run(&mut r,55.,pattern);
                let dry=r.bath_air203.uniforms().0;
                assert!(dry[0]<0.01 && dry[1]<0.015 && dry[2]>0.99,
                    "{label} cycle {j}: exhaust fails to dry room {dry:?}");
                assert!(r.water.ripples.iter().all(|rip| rip[3]<=0.001),"persistent ripple");
                r.eye=vec3(5.38,1.58,5.43);
            }
            writeln!(&mut report,"{label}: 3 hot fill, overflow, overhead shower, drain, exit and vent cycles; peak condensate {max_fog:.4}").unwrap();
        }
        std::fs::write(out.join("bath-final49-lifecycle.txt"),report).expect("write release acceptance");
    });
}
