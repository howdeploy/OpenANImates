//! Frame-rate stable follow-through for the fabric below the rigid heading.
use super::{Room,smooth};

#[derive(Default)]
pub(super) struct Follow {
    pub lag:f32,
    pub roll:f32,
    lag_speed:f32,
    roll_speed:f32,
}

fn damped(position:&mut f32,speed:&mut f32,target:f32,dt:f32,omega:f32,limit:f32){
    // Exact response of a lightly underdamped oscillator to a constant
    // force over the frame. Near critical damping keeps heavy cloth quiet.
    let decay=omega*0.82;
    let frequency=omega*0.572_363_5;
    let delta=*position-target;
    let b=(*speed+decay*delta)/frequency;
    let (sin,cos)=(frequency*dt).sin_cos();
    let exp=(-decay*dt).exp();
    let p=target+exp*(delta*cos+b*sin);
    let v=exp*((b*frequency-decay*delta)*cos+(-delta*frequency-decay*b)*sin);
    let stalled=(p>limit && v>0.) || (p< -limit && v<0.);
    *position=p.clamp(-limit,limit);
    *speed=if stalled {0.}else{v};
    if target==0. && position.abs()<0.00008 && speed.abs()<0.001 {
        *position=0.;*speed=0.;
    }
}

impl Follow {
    pub(super) fn step(&mut self,previous:f32,current:f32,dt:f32,range:f32){
        if !dt.is_finite() || dt<=0. {return;}
        let v=(current-previous)/dt.max(0.004);
        let target=(-0.050*v).clamp(-range,range);
        let wake=(-0.028*v).clamp(-range*0.60,range*0.60);
        let h=dt.min(0.25);
        damped(&mut self.lag,&mut self.lag_speed,target,h,17.,range);
        damped(&mut self.roll,&mut self.roll_speed,wake,h,11.,range*0.60);
    }
}

impl Room {
    pub(super) fn update_curtain_motion(&mut self,previous:[f32;2],dt:f32) {
        self.bedroom_curtain_follow.step(previous[0],self.curtain,dt,0.056);
        self.home.tick_curtain_follow(previous[1],dt);
        // Match the actual slider opening. An easing pressure reservoir
        // avoids acting like a switch when a few centimetres first open.
        if self.sash.abs()<=0.008 {self.bedroom_curtain_air=0.;}
        else if dt.is_finite() && dt>0. {
            let pressure=smooth(((self.sash.abs()-0.015)/0.94).clamp(0.,1.));
            self.bedroom_curtain_air=pressure+(self.bedroom_curtain_air-pressure)*(-8.3*dt.min(0.25)).exp();
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify()->String {
    use super::{Action,Object,actions,vec3};
    fn advance(r:&mut Room,dt:f32,seconds:f32)->([f32;2],[f32;2]) {
        let mut lo=[0.0_f32;2];let mut hi=[0.0_f32;2];
        for _ in 0..(seconds/dt).ceil() as usize {
            let before=[r.curtain,r.home.curtain];
            r.tick(dt);
            r.update_curtain_motion(before,dt);
            let v=[r.bedroom_curtain_follow.lag,r.home.curtain_lag];
            for i in 0..2{lo[i]=lo[i].min(v[i]);hi[i]=hi[i].max(v[i]);}
        }
        (lo,hi)
    }
    let mut report=String::new();
    for hz in [30,60,144]{
        let dt=1./hz as f32;
        let mut r=Room::default();
        for (room,obj) in [Object::Curtain,Object::HallCurtain].into_iter().enumerate(){
            r.eye=if room==0 {vec3(-1.92,1.58,-1.57)} else {vec3(-0.94,1.58,8.80)};
            r.act(obj,actions::Step::plain(Action::Close),r.settings.gesture);
            let close=advance(&mut r,dt,0.94).0[room];
            let p=if room==0{r.curtain}else{r.home.curtain};
            assert!(p>0.35 && p<0.75 && close< -0.022,"curtain82 rail/load");
            // Inject a reversal during the traverse, then confirm the rail
            // starts at its current pose rather than teleporting to an end.
            r.act(obj,actions::Step::plain(Action::Open),r.settings.gesture);
            advance(&mut r,dt,dt);
            let q=if room==0{r.curtain}else{r.home.curtain};
            assert!((p-q).abs()<0.00001,"curtain82 reversal discontinuity");
            let open=advance(&mut r,dt,4.).1[room];
            let end=if room==0{r.curtain}else{r.home.curtain};
            assert!(open>0.015 && end.abs()<0.00001,"curtain82 reverse followthrough");
            assert_eq!(r.bedroom_curtain_follow.lag,0.);
            assert_eq!(r.bedroom_curtain_follow.roll,0.);
            assert_eq!(r.home.curtain_lag,0.);
            assert_eq!(r.home.curtain_roll,0.);
            report.push_str(&format!("{hz} Hz panel={room} closure={p:.4} close_lag={close:.4} reverse_lag={open:.4} settled=true\n"));
        }
        for i in 0..2{
            r.eye=vec3(-1.92,1.58,-1.57);
            r.act(Object::Window(i),actions::Step::plain(Action::Open),r.settings.gesture);
            advance(&mut r,dt,3.);
            assert!((r.sash.abs()-1.).abs()<0.0001 && r.bedroom_curtain_air>0.97);
            let opening=r.sash;
            r.act(Object::Window(i),actions::Step::plain(Action::Close),r.settings.gesture);
            advance(&mut r,dt,3.);
            assert_eq!(r.sash.abs(),0.);
            assert_eq!(r.bedroom_curtain_air,0.);
            report.push_str(&format!("{hz} Hz sash={i} signed_gap={opening:.3} pressure returns exactly to zero\n"));
        }
    }
    report
}

