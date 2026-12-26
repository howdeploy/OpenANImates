//! Bedroom speaker acoustics in the apartment's metre-space.
#[derive(Debug)]
pub(super) struct Route {
    pub pan_at: [f32; 3],
    pub gain: f32,
    pub muffle: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t*t*(3.-2.*t)
}
fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()
}
fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i]+(b[i]-a[i])*t)
}

pub(super) fn route(eye: [f32; 3], speaker: [f32; 3], open: [f32; 2]) -> Route {
    // A listener on the speaker side retains the original direct sound.
    let bedroom = ease((eye[2]-3.)/0.42);
    let bath = ease((eye[0]-4.).min(eye[2]-4.6)/0.42);
    // Apparent source follows the audible side of each sliding aperture.
    let portal = [0.49-0.46*open[0], 1.26, 3.];
    let bath_portal = [4., 1.26, 5.46-(0.49-0.46*open[1])];
    let path = distance(speaker,portal)+distance(portal,eye);
    let detour = distance(speaker,portal)+distance(portal,bath_portal)+distance(bath_portal,eye);
    let d = distance(speaker,eye)*(1.-bedroom)+bedroom*(path*(1.-bath)+detour*bath);
    let closed = bedroom*(1.-open[0]);
    let second = bath*(1.-open[1]);
    Route {
        pan_at: lerp(lerp(speaker,portal,bedroom),bath_portal,bath),
        gain: (1.-0.13*bedroom)*(1.-0.72*closed)*(1.-0.70*second)/(1.+0.102*d*d),
        muffle: 1.-(1.-0.94*closed)*(1.-0.9*second),
    }
}

pub(super) fn smoothing(hz: f32, rate: u32) -> f32 {
    1.-(-std::f32::consts::TAU*hz/rate as f32).exp()
}

#[derive(Default)]
pub(super) struct Filter {
    low: [f32; 2],
    wet: f32,
}
impl Filter {
    pub fn sample(&mut self, input: [f32; 2], wet: f32, alpha: f32, follow: f32) -> [f32; 2] {
        self.wet += follow*(wet-self.wet);
        std::array::from_fn(|i| {
            self.low[i] += alpha*(input[i]-self.low[i]);
            input[i]+self.wet*(self.low[i]-input[i])
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: [f32;3] = [-1.088,0.886,-2.747];
    #[test] fn bedroom_is_unchanged_even_near_closed_door() {
        for z in [-2.5, 0., 2.99, 3.] {
            let eye = [0.15,1.65,z];
            let r = route(eye,SOURCE,[0.,0.]);
            assert_eq!(r.pan_at,SOURCE);
            assert_eq!(r.muffle,0.);
            assert!((r.gain-1./(1.+0.102*distance(eye,SOURCE).powi(2))).abs()<1e-6);
        }
    }
    #[test] fn closing_muffles_monotonically_and_open_door_bath_is_not_entry() {
        let eye = [0.9,1.65,4.];
        let mut g=0.;
        let mut last_m=1.;
        for i in 0..=20 {
            let r=route(eye,SOURCE,[i as f32/20.,1.]);
            assert!(r.gain > g && r.muffle <= last_m);
            g=r.gain; last_m=r.muffle;
        }
        let a=route(eye,SOURCE,[1.,0.]);
        assert_eq!(a.muffle,0.);
        assert!(distance(a.pan_at,[0.49-0.46,1.26,3.])<1e-6);
        let c=route(eye,SOURCE,[0.,0.]);
        assert!(c.gain/a.gain<0.30 && c.gain/a.gain>0.26);
        assert!(route([5.,1.65,6.],SOURCE,[1.,0.]).muffle>0.8);
        assert_eq!(route([5.,1.65,3.8],SOURCE,[1.,0.]).muffle,0.);
        assert!((route([0.2,1.6,3.001],SOURCE,[0.,0.]).gain
            -route([0.2,1.6,2.999],SOURCE,[0.,0.]).gain).abs()<0.00025);
    }
    fn tone(hz: f32, wet: f32, rate: u32) -> f32 {
        let (mut eq,mut energy)=(Filter::default(),0.);
        let alpha=smoothing(720.,rate);
        let follow=smoothing(9.,rate);
        for i in 0..rate {
            let x=(std::f32::consts::TAU*hz*i as f32/rate as f32).sin();
            let y=eq.sample([x,-x],wet,alpha,follow);
            assert!((y[0]+y[1]).abs()<1e-6);
            if i>rate/2 {energy+=y[0]*y[0];}
        }
        (energy/rate as f32).sqrt()
    }
    #[test] fn closed_door_passes_bass_and_reduces_highs_on_common_output_rates() {
        for rate in [44100,48000,96000] {
            assert!(tone(120.,0.94,rate)/tone(120.,0.,rate)>0.95);
            assert!(tone(6500.,0.94,rate)/tone(6500.,0.,rate)<0.19);
        }
        let mut eq=Filter::default();
        let (alpha,follow)=(smoothing(720.,48000),smoothing(9.,48000));
        for _ in 0..4800 { eq.sample([0.;2],0.94,alpha,follow); }
        assert!(eq.wet>0.93);
        eq.sample([1.,-1.],0.,alpha,follow);
        assert!(eq.wet>0.92);
        for _ in 0..4800 { eq.sample([0.;2],0.,alpha,follow); }
        assert!(eq.wet<0.004);
    }
}