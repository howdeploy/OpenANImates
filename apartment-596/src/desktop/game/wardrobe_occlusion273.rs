
pub(crate) fn hidden(eye:[f32;3],lo:[f32;3],hi:[f32;3],near:[f32;4])->bool{
    if !eye.iter().chain(lo.iter()).chain(hi.iter()).chain(near.iter()).all(|v|v.is_finite()) ||
        (0..3).any(|i|lo[i]>hi[i]){return false;}
    // Exact leaf faces certified by the stock GLB plane topology. Both opaque
    // panels close the same compartment, but perspective is tested per leaf.
    [(2.0395,0.669,1.671),(2.1405,1.669,2.671)].into_iter().any(|(x,z0,z1)|{
        if eye[0]>=x-0.018 || lo[0]<=x+0.018{return false;}
        for vx in [lo[0],hi[0]]{
            let t=(x-eye[0])/(vx-eye[0]);
            if !(0. ..1.).contains(&t){return false;}
            for vy in [lo[1],hi[1]]{
                let y=eye[1]+t*(vy-eye[1]);
                if !(0.105..2.211).contains(&y){return false;}
                for vz in [lo[2],hi[2]]{
                    let z=eye[2]+t*(vz-eye[2]);
                    if !(z0+0.009..z1-0.009).contains(&z){return false;}
                    // If the opaque door itself could have been near-clipped,
                    // keep the interior. This handles wall/camera stress edges.
                    if near[0]*x+near[1]*y+near[2]*z+near[3]<=0.005{return false;}
                }
            }
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn behind_leaf_not_outside() {
        let e=[1.45,1.58,0.96];let near=[0.,0.,0.,1.];
        assert!(hidden(e,[2.30,0.42,0.91],[2.54,1.48,1.43],near));
        assert!(!hidden(e,[2.30,0.42,0.42],[2.54,1.48,1.70],near));
        assert!(!hidden(e,[2.02,0.42,0.91],[2.54,1.48,1.43],near));
    }
    #[test] fn rejects_near_clipped_or_wrong_eye() {
        let lo=[2.30,0.42,0.91];let hi=[2.54,1.48,1.43];
        assert!(!hidden([1.45,1.58,0.96],lo,hi,[1.,0.,0.,-2.10]));
        assert!(!hidden([2.25,1.58,0.96],lo,hi,[0.,0.,0.,1.]));
        assert!(!hidden([f32::NAN,1.58,0.96],lo,hi,[0.,0.,0.,1.]));
    }
}


