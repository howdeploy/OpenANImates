//! Bounded, pose-driven secondary response, independent of meshes or input picking.
//! Exact solution of x'' + 2*zeta*omega*x' + omega^2*(x-target) = 0
//! for one interval with constant target. It is not a mesh or volume solver.
use glam::Vec3;

const OMEGA:f32=3.0*std::f32::consts::TAU;
const DAMPING:f32=0.85;
const MAX_DT:f32=0.15;

#[derive(Default)]
pub(super) struct Response {
    offset:Vec3,
    velocity:Vec3,
}
impl Response {
    pub(super) fn value(&self)->Vec3 {self.offset}
    #[cfg(all(test,ani_dx12))]
    pub(super) fn proof_exact(&self,b:&Self)->bool{
        let Self{offset,velocity}=self;
        offset.to_array().map(f32::to_bits)==b.offset.to_array().map(f32::to_bits)
            &&velocity.to_array().map(f32::to_bits)==b.velocity.to_array().map(f32::to_bits)
    }
    pub(super) fn advance(&mut self, dt:f32, target:Vec3)->Vec3 {
        if !dt.is_finite() || !(0.0..=MAX_DT).contains(&dt) || !target.is_finite()
            || !self.offset.is_finite() || !self.velocity.is_finite(){
            *self=Self::default(); return Vec3::ZERO;
        }
        if dt==0. {return self.offset;}
        let target=target.clamp_length_max(1.);
        if target==Vec3::ZERO && self.offset==Vec3::ZERO && self.velocity==Vec3::ZERO{return Vec3::ZERO;}
        let decay=DAMPING*OMEGA;
        let wd=OMEGA*(1.-DAMPING*DAMPING).sqrt();
        let (s,c)=(wd*dt).sin_cos(); let s=s/wd;
        let e=(-decay*dt).exp(); let x=self.offset-target;
        let v=self.velocity;
        self.offset=target+e*(x*c+(v+decay*x)*s);
        self.velocity=(e*(v*c-(decay*v+OMEGA*OMEGA*x)*s)).clamp_length_max(2.*OMEGA);
        // Bound stored state, not just displayed motion, so limiting cannot accumulate energy.
        if self.offset.length_squared()>1. {
            self.offset=self.offset.normalize_or_zero();
            self.velocity-=self.offset*self.velocity.dot(self.offset).max(0.);
        }
        if target==Vec3::ZERO && self.offset.length_squared()<1e-7 && self.velocity.length_squared()<1e-5 {
            *self=Self::default();
        }
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_passive_response_at_30_60_120_240_hz() {
        fn end(hz:u32)->(Vec3,Vec3){
            let mut s=Response::default(); let target=Vec3::new(0.35,-0.2,0.1);
            for _ in 0..hz/2 { s.advance(1./hz as f32,target); }
            for _ in 0..hz/6 { s.advance(1./hz as f32,Vec3::ZERO); }
            (s.offset,s.velocity)
        }
        let (p,v)=end(240);
        for hz in [30,60,120]{let (q,w)=end(hz);assert!(p.distance(q)<1e-6 && v.distance(w)<1e-5);}
    }
    #[test]
    fn neutral_sphere_impulse_dissipates_and_rests_without_unbounded_energy(){
        let mut s=Response::default();
        // Rest centre of an abstract gel-like sphere; only passive translation is modelled.
        for _ in 0..5{s.advance(1./60.,Vec3::new(0.4,0.3,0.1));}
        let energy=|r:&Response|r.velocity.length_squared()+OMEGA*OMEGA*r.offset.length_squared();
        let mut last=energy(&s); assert!(last>0.1);
        for _ in 0..240{s.advance(1./120.,Vec3::ZERO);let n=energy(&s);assert!(n<=last+1e-5);last=n;}
        assert_eq!(s.value(),Vec3::ZERO);assert_eq!(s.velocity,Vec3::ZERO);
    }
    #[test]
    fn normalized_bound_and_no_hidden_velocity_after_clipping_even_under_stress(){
        let mut s=Response::default();
        for i in 0..2000{let t=i as f32*0.17;let dir=Vec3::new(t.sin(),(t*3.).cos(),(t*0.7).sin()).normalize();
            let dt=if i%3==0{0.15}else{1./240.};
            let p=s.advance(dt,dir*100.);assert!(p.is_finite() && s.velocity.is_finite());
            assert!(p.length_squared()<=1.000001 && s.velocity.length()<=2.*OMEGA+1e-5);
            if p.length_squared()>0.999999 {assert!(p.dot(s.velocity)<=1e-5);}
        }
        assert_eq!(s.advance(0.2,Vec3::X),Vec3::ZERO);assert_eq!(s.velocity,Vec3::ZERO);
        s.advance(0.033,Vec3::Y);assert_eq!(s.advance(f32::NAN,Vec3::Y),Vec3::ZERO);
        assert_eq!(s.advance(0.01,Vec3::splat(f32::NAN)),Vec3::ZERO);
    }
}
