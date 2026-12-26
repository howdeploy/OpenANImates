//! Bounded spatial tub impact. No recordings, queue events or heap use.
#[derive(Default)]
pub(super) struct Impact {
    rng:u32, fast:f32, middle:f32, body:f32, flow:f32, wet:f32,
    running:bool, powered:bool, remaining:u8, wait:f32,
    dd:f32,dx:f32,dy:f32, ds:f32, dc:f32,
}
impl Impact {
    pub fn active(&self)->bool {self.flow>0.0001 || self.remaining>0 || self.dd>0.00008}
    pub fn tick(&mut self,rate:f32,spout:f32,shower:f32,depth:f32)->f32 {
        let inv=1./rate.max(8000.);
        let open=spout>0.025 || shower>0.025;
        if open {
            self.powered|=spout.max(shower)>0.14;
            self.remaining=0;
        }else if self.running && self.powered {
            self.remaining=2+((self.rng>>29)&1) as u8;
            self.wait=0.17+((self.rng>>23)&15) as f32*0.007;
            self.powered=false;
        }
        self.running=open;
        let input=(spout.clamp(0.,1.).sqrt()+0.66*shower.clamp(0.,1.).sqrt()).min(1.);
        self.flow+=(input-self.flow).clamp(-7.7*inv,4.6*inv);
        let level=((depth-0.018)/0.53).clamp(0.,1.);
        let target=level*level*(3.-2.*level);
        self.wet+=(target-self.wet)*(inv*14.).min(1.);
        self.rng=self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=(self.rng>>8) as f32*(1./8388608.)-1.;
        self.fast+=(n-self.fast)*(4800.*inv).min(1.);
        self.middle+=(self.fast-self.middle)*(1800.*inv).min(1.);
        self.body+=(self.middle-self.body)*(380.*inv).min(1.);
        let clicks=if self.rng&127==23 {(n.signum())*0.24}else{0.};
        let dry=(self.fast-self.middle)*0.99+0.36*(self.middle-self.body)+clicks;
        let wet=(self.middle-self.body)*0.83+0.67*self.body+0.11*(self.fast-self.middle);
        let flow=(dry*0.80+(wet*1.30-dry*0.80)*self.wet)*self.flow;
        if self.remaining>0 {
            self.wait-=inv;
            if self.wait<=0.{
                self.remaining-=1;
                self.wait=0.29+((self.rng>>24)&31) as f32*0.011+0.13*(3-self.remaining) as f32;
                self.dd=0.37*(0.82+(self.rng>>28) as f32*0.019);
                let hz=1740.-1040.*self.wet+(self.rng>>27) as f32*9.;
                (self.ds,self.dc)=(std::f32::consts::TAU*hz*inv).sin_cos();
                (self.dx,self.dy)=(1.,0.);
            }
        }
        let mut drop=0.;
        if self.dd>0.00008 {
            let x=self.dx*self.dc-self.dy*self.ds;
            self.dy=self.dx*self.ds+self.dy*self.dc;
            self.dx=x;
            drop=self.dd*(0.57*self.dy+0.29*(self.fast-self.middle));
            self.dd*=(1.-(51.+60.*(1.-self.wet))*inv).max(0.);
        }else{self.dd=0.;}
        flow+drop
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn three_regimes_distinct_and_bounded(){
        let (mut dry,mut wet)=(Impact::default(),Impact::default());
        let (mut ad,mut aw,mut pd,mut pw,mut ed,mut ew)=(0f32,0f32,0f32,0f32,0f32,0f32);
        for i in 0..45_000{
            let d=dry.tick(48000.,0.8,0.,0.);
            let w=wet.tick(48000.,0.8,0.,0.9);
            assert!(d.is_finite() && w.is_finite() && d.abs()<1. && w.abs()<1.);
            if i>20_000 {ad+=(d-pd).abs();aw+=(w-pw).abs();ed+=d*d;ew+=w*w;}
            pd=d;pw=w;
        }
        assert!(ad>aw*1.30, "dry porcelain retains more HF transient energy {ad} {aw}");
        assert!((0.55..1.60).contains(&(ed/ew).sqrt()),"matched perceived scale {ed} {ew}");
        let mut burst=0;let mut was=false;let mut tailpeak=0f32;
        for i in 0..96_000{
            let y=dry.tick(48_000.,0.,0.,0.);
            if i>7500{
                tailpeak=tailpeak.max(y.abs());
                if dry.dd>0.02 && !was {burst+=1;}
                was=dry.dd>0.02;
            }
        }
        assert!((2..=3).contains(&burst) && tailpeak>0.12);
        assert!(!dry.active() && dry.tick(48000.,0.,0.,0.)==0.);
        let mut shower=Impact::default();for _ in 0..40_000{shower.tick(48_000.,0.,0.85,0.5);}
        assert!(shower.active() && shower.flow>0.5);
    }
}
