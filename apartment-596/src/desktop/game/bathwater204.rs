//! Deterministic generated flow, no sample files or allocations in the mixer.
pub(super) struct WaterSound{
    seed:u32,lp:f32,sub:f32,smoothed:f32,gurgle:f32,
}
impl WaterSound {
    pub fn new(seed:u32)->Self{Self{seed,lp:0.,sub:0.,smoothed:0.,gurgle:0.}}
    pub fn active(&self)->bool{self.smoothed>0.0001}
    pub fn tick(&mut self,target:f32,rate:f32,shower:bool)->f32{
        self.smoothed+=(target.clamp(0.,1.)-self.smoothed).clamp(-3.1/rate,2.2/rate);
        self.seed=self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n=((self.seed>>8) as f32)*(1./8_388_608.)-1.;
        self.lp+=(n-self.lp)*((if shower{4300.}else{1700.})/rate).min(1.);
        self.sub+=(self.lp-self.sub)*(210./rate).min(1.);
        self.gurgle+=(self.sub.abs()-self.gurgle)*(31./rate).min(1.);
        let rough=self.lp-self.sub;
        let s=if shower {
            // Long spray: broad soft hiss and fine ceramic impacts.
            0.62*rough+0.24*(n-self.lp)*self.gurgle.sqrt()+0.12*self.sub
        }else{
            // Aerated basin jet: lower band plus uneven small water pulses.
            (0.42+0.40*(12.*self.gurgle).min(1.))*rough+0.55*self.sub
        };
        s*self.smoothed
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn tap_and_shower_shape_and_release(){
        let mut a=WaterSound::new(0x789f1e);
        let mut b=WaterSound::new(0x789f1e);
        let (mut aa,mut bb,mut ab)=(0f32,0f32,0f32);
        for i in 0..48_000 {
            let x=a.tick(1.,48_000.,false);let y=b.tick(1.,48_000.,true);
            assert!(x.is_finite() && y.is_finite() && x.abs()<1. && y.abs()<1.);
            if i>25_000{aa+=x*x;bb+=y*y;ab+=x*y;}
        }
        assert!(aa>1. && bb>1. && ab/(aa*bb).sqrt()<0.96);
        for _ in 0..19_000 {a.tick(0.,48_000.,false);b.tick(0.,48_000.,true);}
        assert!(!a.active() && !b.active());
    }
}
