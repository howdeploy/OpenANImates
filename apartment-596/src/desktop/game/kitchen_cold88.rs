//! Separate cold presentation state; not a simulated refrigerator or a chore.
pub(super) struct Fog{
    age:f32,
    recharge:f32,
    last:f32,
    cold_start:f32,
}
impl Default for Fog {
    fn default()->Self{Self{age:3.,recharge:1.,last:0.,cold_start:0.}}
}
impl Fog{
    pub(super) fn step(&mut self,door:f32,dt:f32){
        let dt=dt.clamp(0.,0.25);
        self.age=(self.age+dt).min(3.);
        if self.last<0.16 && door>=0.16 && self.recharge>0.13{
            self.age=0.;
            self.cold_start=self.recharge;
            self.recharge=0.;
        }
        if door<0.02{self.recharge=(self.recharge+dt*0.65).min(1.);}
        self.last=door;
    }
    pub(super) fn pose(&self)->[f32;2]{
        let rise=super::smooth((self.age/0.24).clamp(0.,1.));
        let fade=1.-super::smooth(((self.age-0.28)/1.74).clamp(0.,1.));
        [rise*fade*self.cold_start*super::smooth((self.last/0.32).clamp(0.,1.)),self.age]
    }
    #[cfg(feature="room-dev")]
    pub(super) fn preview(&mut self){self.step(1.,0.);self.step(1.,0.25);self.step(1.,0.22);}
}
#[cfg(feature="room-dev")]
pub(super) fn check(){
    let mut f=Fog::default();
    assert_eq!(f.pose()[0],0.);
    f.preview();
    assert!(f.pose()[0]>0.85);
    for _ in 0..9{f.step(1.,0.25);}
    assert_eq!(f.pose()[0],0.,"no fog on a door left open");
    f.step(0.,0.01);f.step(1.,0.01);f.step(1.,0.24);
    assert_eq!(f.pose()[0],0.,"no new plume on immediate reopen");
    for _ in 0..7{f.step(0.,0.25);}
    f.preview();assert!(f.pose()[0]>0.85);
    eprintln!("COLD88_OK start=1 decay=1 cold_recharge=1");
}
