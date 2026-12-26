//! Presentation-only controls. Never change clocks, ingredients, poses or lamps.
pub(super) struct Visuals {
    pub cook:[f32;4],
    pub vapour:[[f32;4];3],
    pub fog:[f32;2],
    pub chill:[[f32;4];4],
    pub bar_ink:[f32;4],
    pub ribbons:bool,
}

impl Visuals {
    pub(super) fn new(quality:u16,mut cook:[f32;4],mut vapour:[[f32;4];3],
                      mut fog:[f32;2],mut chill:[[f32;4];4],mut bar_ink:[f32;4])->Self {
        // Cook.y and the vapour weights are only visual emitter strengths.
        // Retain heat in cook.x, lid pose in cook.z, and recipe phase in cook.w.
        if quality==0 {
            cook[1]=0.;
            vapour[0][0]=0.;
            vapour[1][3]=0.;
            vapour[2][3]=0.;
        }
        if quality<2 {
            fog=[0.;2];chill=[[0.;4];4];bar_ink[3]=0.;
        }
        let ribbons=cook[1]>=0.004 || vapour[0][0]>=0.004 || vapour[1][3]>=0.004 ||
            vapour[2][3]>=0.004 || fog[0]>=0.005;
        Self {cook,vapour,fog,chill,bar_ink,ribbons}
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify(){
    let cook=[1.,0.7,0.3,3.];
    let vapour=[[0.4,0.,0.,0.],[1.,2.,3.,0.7],[4.,5.,6.,0.8]];
    let fog=[0.6,1.4]; let chill=[[0.8;4];4]; let ink=[0.35,0.65,0.82,0.9];
    for mode in 0..=2 {
        let v=Visuals::new(mode,cook,vapour,fog,chill,ink);
        assert_eq!([v.cook[0],v.cook[2],v.cook[3]],[1.,0.3,3.]);
        assert_eq!(v.vapour[1][..3],vapour[1][..3]);
        assert_eq!(v.vapour[2][..3],vapour[2][..3]);
        assert_eq!(v.bar_ink[..3],ink[..3]);
        assert_eq!(v.ribbons,mode>0);
        assert_eq!(v.vapour[0][0],if mode==0{0.}else{0.4});
        assert_eq!(v.cook[1],if mode==0{0.}else{0.7});
        assert_eq!(v.fog,if mode<2{[0.;2]}else{fog});
        assert_eq!(v.chill,if mode<2{[[0.;4];4]}else{chill});
        assert_eq!(v.bar_ink[3],if mode<2{0.}else{0.9});
    }
    let room_fog=Visuals::new(2,[0.;4],[[0.;4];3],[0.1,1.],[[0.;4];4],[0.;4]);
    assert!(room_fog.ribbons);
    let idle=Visuals::new(2,[0.;4],[[0.;4];3],[0.;2],[[0.;4];4],[0.;4]);
    assert!(!idle.ribbons);
}

