#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Outlet203 { #[default] Rain, Hand, Spout }
impl Outlet203 {
    pub(super) fn cycle(&mut self) { *self=match self{Self::Rain=>Self::Hand,Self::Hand=>Self::Spout,Self::Spout=>Self::Rain}; }
    pub(super) fn id(self)->f32 { match self{Self::Rain=>0.,Self::Hand=>1.,Self::Spout=>2.} }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Strength203 { Gentle, #[default] Normal, Strong }
impl Strength203 {
    pub(super) fn cycle(&mut self) { *self=match self{Self::Gentle=>Self::Normal,Self::Normal=>Self::Strong,Self::Strong=>Self::Gentle}; }
    pub(super) fn value(self)->f32 { match self{Self::Gentle=>0.44,Self::Normal=>0.72,Self::Strong=>1.} }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Heat203 { Cold, #[default] Warm, Hot }
impl Heat203 {
    pub(super) fn cycle(&mut self) { *self=match self{Self::Cold=>Self::Warm,Self::Warm=>Self::Hot,Self::Hot=>Self::Cold}; }
    pub(super) fn value(self)->f32 { match self{Self::Cold=>0.,Self::Warm=>0.54,Self::Hot=>1.} }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Drain203 { #[default] Auto, Shut, Open }
#[derive(Default)]
pub(super) struct Mixer203 {
    pub(super) outlet:Outlet203, pub(super) strength:Strength203, pub(super) heat:Heat203,
    pub(super) drain:Drain203, pub(super) requested: bool,
    pub(super) overflow227:f32,
    occupied254:bool,
}
impl Mixer203 {
    pub(super) fn drain_rate(&self,auto:bool,valve:bool)->f32 {
        match self.drain {
            Drain203::Open=>1./2.15,
            Drain203::Auto if !auto && !self.occupied254 && (self.outlet!=Outlet203::Spout || !valve)=>1./2.62,
            _=>0.,
        }
    }
    pub(super) fn tick(&mut self,level:&mut f32,dt:f32,auto:bool,occupied:bool,valve:bool,flow:f32)->(bool,f32){
        self.occupied254=occupied;
        if occupied && self.drain==Drain203::Open { self.drain=Drain203::Auto; }
        if auto && !self.requested && self.drain==Drain203::Open { self.drain=Drain203::Auto; }
        self.requested=auto;
        let supply=if auto {1./1.76} else if valve {
            match self.outlet{Outlet203::Spout=>self.strength.value()*flow/2.38,
                Outlet203::Rain|Outlet203::Hand if self.drain==Drain203::Shut=>self.strength.value()*flow/7.1,
                _=>0.}
        } else {0.};
        let drain=self.drain_rate(auto,valve);
        let dt=dt.max(0.);
        let proposed=*level+dt*(supply-drain);
        // Normalized full level is the safe overflow opening just below the lip.
        // Only actual excess volume reaching that opening drives the outlet.
        let excess=if dt>0. {(proposed-1.).max(0.)/dt}else{0.};
        self.overflow227=excess.min((supply-drain).max(0.));
        *level=proposed.clamp(0.,1.);
        (auto,if !auto && self.outlet==Outlet203::Spout {flow}else{0.})
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn three_rates_and_temperatures(){
        let mut m=Mixer203::default();
        assert_eq!(m.strength.value(),0.72_f32); m.strength.cycle();
        assert_eq!(m.strength.value(),1.);m.strength.cycle();
        assert_eq!(m.strength.value(),0.44_f32);
        assert_eq!(m.heat.value(),0.54_f32);m.heat.cycle();assert_eq!(m.heat.value(),1.);
        m.heat.cycle();assert_eq!(m.heat.value(),0.);
    }
    #[test] fn routing_keeps_default_and_changes_actual_supply(){
        let mut m=Mixer203::default(); let mut l=0.;
        assert_eq!(m.tick(&mut l,0.50,false,false,true,1.),(false,0.));assert_eq!(l,0.);
        m.outlet.cycle();
        m.tick(&mut l,0.50,false,false,true,1.);assert_eq!(l,0.);
        m.outlet.cycle();
        assert_eq!(m.tick(&mut l,0.50,false,false,true,1.),(false,1.));assert!(l>0.14);
        m.outlet.cycle();assert_eq!(m.outlet,Outlet203::Rain);
        l=0.;m.tick(&mut l,1.76,true,true,false,0.);assert_eq!(l,1.);
        m.tick(&mut l,2.62,false,false,false,0.);assert_eq!(l,0.);
    }
    #[test] fn shut_retains_open_drains_and_auto_restores_for_soak(){
        let mut m=Mixer203::default();let mut l=0.65_f32;
        m.drain=Drain203::Shut;
        m.tick(&mut l,3.,false,false,false,0.);assert_eq!(l,0.65_f32);
        m.drain=Drain203::Open;
        m.tick(&mut l,2.15,false,false,false,0.);assert_eq!(l,0.);
        m.tick(&mut l,1.76,true,true,false,0.);assert_eq!(l,1.);
        assert_eq!(m.drain,Drain203::Auto);
    }
}

#[cfg(test)]
#[test]
fn occupied254_retains_partial_without_a_water_feed(){
    let mut m=Mixer203::default();
    let mut level=0.37;
    for _ in 0..120 {
        assert_eq!(m.tick(&mut level,0.016,false,true,false,0.),(false,0.));
        assert_eq!(level,0.37);
        assert_eq!(m.drain_rate(false,false),0.);
    }
    m.drain=Drain203::Open;
    m.tick(&mut level,0.016,false,true,false,0.);
    assert_eq!(m.drain,Drain203::Auto);
    assert_eq!(level,0.37);
    m.tick(&mut level,0.016,false,false,false,0.);
    assert!(level<0.37 && m.drain_rate(false,false)>0.);
}
