//! Shared exact source target classifier. Extracted verbatim from the
//! original rig per-face loop, with explicit current-pose inputs so a
//! certified lazy source can reconstruct its own frame without resimulation.
use super::{Role,Target,Vec3};
#[derive(Clone,Copy)]
pub(crate) struct Context{
    pub anatomy:Option<super::super::stance::Body>,
    pub torso_box:Option<(Vec3,f32,f32,f32,f32,f32)>,
    pub chest:Option<Vec3>,
    pub seat:bool,
    pub permits_breast:bool,
    pub scale:f32,
    pub center:Vec3,
}
#[inline(always)]
pub(crate) fn resolve(ctx:Context,role:Role,target:Option<Target>,cloth:Option<Target>,
    posed:[Vec3;3],vertices:[Vec3;3],permits:impl Fn(Target)->bool)->Option<Target>{
    let Context{anatomy,torso_box,chest,seat,permits_breast,scale,center}=ctx;
    let cloth_below_waist = cloth.filter(|t| {
        if !matches!(t, Target::Hem(_)) {
            return true;
        }
        match (anatomy, torso_box) {
            (Some(body), Some((hips_p, bottom_y, _, span, ..))) => {
                let p = (posed[0] + posed[1] + posed[2]) / (3. * scale) + center;
                (p - hips_p).dot(body.up) < bottom_y + 0.10 * span
            }
            _ => true,
        }
    });
    // A garment can cover the seat. Keep the hanging hem
    // grabbable below that region and don't hit through hair.
    let back_tap = seat && !matches!(role, Role::Hair)
        && !target.is_some_and(|t| t.is_limb() || t==Target::Head)
        && anatomy.is_some_and(|body| {
            let p=(vertices[0]+vertices[1]+vertices[2])/(3.*scale)+center;
            body.seat(p)
        });
    back_tap.then_some(Target::Backside).or(cloth_below_waist).or_else(|| {
        if let Some(t) = target {
            if t != Target::Torso {
                if matches!(t, Target::Breast { .. }) && !permits_breast {
                    return Some(Target::Torso);
                }
                return permits(t).then_some(t);
            }
        }
        if matches!(role, Role::Hair | Role::Stockings) { return None; }
        let Some(body) = anatomy else { return target; };
        let p = (posed[0] + posed[1] + posed[2]) / (3. * scale) + center;
        if permits_breast {
            if let (Some(center), Some((_, _, _, span, half_w, _))) = (chest, torso_box) {
                let d = p - center;
                let x = d.dot(body.side);
                let y = d.dot(body.up);
                if d.dot(body.front) > 0.06 * span
                    && (x.abs() / (0.78 * half_w)).powi(2) + (y / (0.18 * span)).powi(2) < 1.
                {
                    return Some(Target::Breast { left: x >= 0. });
                }
            }
        }
        if let Some((hips_p, bottom_y, neck_y, _span, half_w, half_d)) = torso_box {
            let d = p - hips_p;
            let y = d.dot(body.up);
            if target == Some(Target::Torso) {
                return (y >= bottom_y).then_some(Target::Torso);
            }
            if target.is_none()
                && y >= bottom_y
                && y <= neck_y
                && d.dot(body.side).abs() <= half_w
                && d.dot(body.front).abs() <= half_d
            {
                return Some(Target::Torso);
            }
            return None;
        }
        let height = (p - body.center).dot(body.up) / body.length;
        target.filter(|_| height >= 0.06)
    })
}
