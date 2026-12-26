use super::{Action,Object,Room,Vec3,vec3};
pub(super) const HALF:Vec3=Vec3::new(5.1316,0.8811,4.773);
#[derive(Default)]
pub(super) struct State{
    seat:f32,
    lid:f32,
    seat_up:bool,
    lid_up:bool,
    cycle:Option<(f32,bool)>,
}
fn eased(t:f32)->f32{let x=t.clamp(0.,1.);x*x*(3.-2.*x)}
fn approach(v:&mut f32,target:f32,speed:f32,dt:f32){*v+=(target-*v).clamp(-speed*dt,speed*dt);}
pub(super) const BOWL49:Vec3=Vec3::new(5.148,0.313,5.091);
pub(super) const TANK49:Vec3=Vec3::new(5.148,0.770,4.787);
pub(super) fn pad49(at:Vec3,direction:Vec3,reach:f32)->Option<bool> {
    if direction.y>=-0.05{return None;}
    // Face planes / insert ellipses measured on both actual Room233 moving pads.
    for (full,p,rx,rz) in [(false,HALF,0.0135,0.029),(true,vec3(5.1657,0.8823,4.773),0.0182,0.0325)]{
        let t=(p.y-at.y)/direction.y;
        let q=at+direction*t-p;
        let v=(q.x/rx).powi(2)+(q.z/rz).powi(2);
        if t>0. && t<reach && v<=1. {return Some(full);}
    }
    None
}
fn duration(full:bool)->f32{if full{2.65}else{1.83}}
impl State{
    pub(super) fn ready(&self)->bool{self.cycle.is_none()}
    pub(super) fn flush(&mut self,full:bool){if self.ready(){self.cycle=Some((0.,full));}}
    pub(super) fn tick(&mut self,dt:f32)->bool{
        let dt=dt.clamp(0.,0.10);
        let seat_goal=if self.seat_up && self.lid>=0.999{1.}else{0.};
        let seat_speed=if seat_goal>self.seat{2.75}else{3.85};
        approach(&mut self.seat,seat_goal,seat_speed,dt);
        let lid_goal=if self.lid_up || self.seat>0.0001{1.}else{0.};
        let lid_speed=if lid_goal>self.lid{3.45}else{2.15};
        approach(&mut self.lid,lid_goal,lid_speed,dt);
        if let Some((elapsed,full))=self.cycle{
            let next=elapsed+dt;
            self.cycle=(next<duration(full)).then_some((next,full));
            return elapsed<duration(full)*0.31 && next>=duration(full)*0.31;
        }
        false
    }
    pub(super) fn flow258(&self)->[f32;3]{
        let Some((time,full))=self.cycle else{return [0.;3];};
        let t=(time/duration(full)).clamp(0.,1.);
        let energy=if full {1.} else {0.58};
        let rim=energy*eased(t/0.075)*(1.-eased((t-0.27)/0.26));
        let spiral=energy*eased(t/0.13)*(1.-eased((t-0.32)/0.63));
        let tail=energy*eased((t-0.56)/0.20)*(1.-eased((t-0.78)/0.22))*0.095;
        [rim,(spiral+tail).clamp(0.,1.),tail]
    }
    pub(super) fn pose(&self)->[f32;4]{
        let (level,motion)=if let Some((elapsed,full))=self.cycle{
            let t=elapsed/duration(full);
            let fall=eased(t/0.24);
            let recovery=eased((t-0.29)/0.71);
            let level=1.-(if full{0.98}else{0.65})*fall*(1.-recovery);
            let agitation=(if full{1.}else{0.62})*eased(t/0.12)*(1.-eased((t-0.32)/0.68));
            (level,agitation)
        }else{(1.,0.)};
        [eased(self.seat),eased(self.lid),level,motion]
    }
    pub(super) fn prepare_sit(&mut self){self.seat_up=false;self.lid_up=true;}
    pub(super) fn toggle(&mut self,action:Action){
        use Action::*;
        match action{
            Open=>self.lid_up=true,
            Close=>{self.seat_up=false;self.lid_up=false;}
            Pull=>{self.lid_up=true;self.seat_up=true;}
            Push=>self.seat_up=false,
            _=>{},
        }
    }
    pub(super) fn choices(&self)->Vec<Action>{
        use Action::*;
        let mut a=vec![Sit];
        if self.ready(){a.extend([On,Off]);}
        a.push(if self.lid_up{Close}else{Open});
        a.push(if self.seat_up{Push}else{Pull});
        a
    }
    #[cfg(feature="room-dev")]
    pub(super) fn visual(&mut self,mode:&str){
        for flag in mode.split(','){
            match flag{
                "lid"=>{self.lid_up=true;self.lid=1.;}
                "seat"=>{self.seat_up=true;self.lid_up=true;self.seat=1.;self.lid=1.;}
                "full"=>self.cycle=Some((0.57,true)),
                "half"=>self.cycle=Some((0.42,false)),
                "refill"=>self.cycle=Some((1.40,true)),
                "fullStart"=>self.cycle=Some((0.22,true)),
                _=>{},
            }
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    static DONE:std::sync::OnceLock<()>=std::sync::OnceLock::new();
    DONE.get_or_init(||{
        let mut r=Room::default();
        let q=Object::Toilet;
        let eye=vec3(5.17,1.58,5.65);
        r.eye=eye;
        let step=|r:&mut Room,action|r.act(q,super::actions::Step::plain(action),r.settings.gesture);
        let settle=|r:&mut Room,n|{
            for _ in 0..n{
                r.tick(0.016);
                let pose=r.toilet202.pose();
                assert!(pose[0]<=0.00001 || pose[1]>0.9995,"seat raised into lid");
            }
        };
        step(&mut r,Action::Open);settle(&mut r,50);
        assert_eq!(r.toilet202.pose(),[0.,1.,1.,0.]);
        step(&mut r,Action::Pull);settle(&mut r,50);
        assert_eq!(r.toilet202.pose(),[1.,1.,1.,0.]);
        step(&mut r,Action::Push);settle(&mut r,50);
        assert_eq!(r.toilet202.pose(),[0.,1.,1.,0.]);
        step(&mut r,Action::Close);settle(&mut r,60);
        assert_eq!(r.toilet202.pose(),[0.,0.,1.,0.]);
        step(&mut r,Action::Pull);settle(&mut r,75);
        step(&mut r,Action::Sit);settle(&mut r,95);
        assert!(r.seat==Some(q) && r.toilet202.pose()[0]==0. && r.toilet202.pose()[1]==1.);
        assert!(!r.available(q).contains(&Action::Close));
        step(&mut r,Action::Stand);settle(&mut r,86);
        assert!(r.seat.is_none());
        let mut mins=[1.;2];
        for (i,(button,action)) in [(HALF,Action::Off),(Room::TOILET_FLUSH192,Action::On)].into_iter().enumerate(){
            let mut r=Room::default();
            r.eye=eye;
            let d=(button-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
            assert!(r.target()==Some(q) && r.aimed_toilet_pad202()==Some(action));
            let ctx=egui::Context::default();
            let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
            let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),
                pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|cx|
                    cx.input(|input|r.compact_interaction_input(input,rect)));
            assert!(r.motion.as_ref().is_some_and(|m|m.action==action && m.object==q)
                && r.wheel.is_none() && r.seat.is_none());
            for k in 0..191{
                r.tick(0.016);let w=r.toilet202.pose();
                if k==47{assert!(!r.available(q).contains(&action),"flush can start during refill");}
                if w[2]<mins[i]{mins[i]=w[2];}
                assert!((0.0..=1.0).contains(&w[2]) && !r.lamp);
            }
            assert_eq!(r.toilet202.pose()[2],1.);
        }
        assert!(mins[0]>0.32 && mins[0]<0.37 && mins[1]<0.03);
        std::fs::write(out.join("bath-toilet202.txt"),format!(
            "PASS independent lid/seat and safe Sit/Rise sequencing; actual E on both cistern pads, interlock during refill, distinct half/full levels {:.3}/{:.3}, both recover to rest.\\n",mins[0],mins[1]))
            .expect("toilet202 report");
    });
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Surface254 {Half,Full,Lid,Ring,RingRear}
#[derive(Clone,Copy)]
pub(super) struct Hit254 {pub surface:Surface254,pub t:f32}
const WC254_MESH:&[u8]=include_bytes!("wc254_mesh.bin");
fn float254(at:usize)->f32{
    f32::from_le_bytes(WC254_MESH[at..at+4].try_into().unwrap())
}
fn word254(at:usize)->usize{
    u16::from_le_bytes([WC254_MESH[at],WC254_MESH[at+1]]) as usize
}
fn tri254(o:Vec3,d:Vec3,a:Vec3,b:Vec3,c:Vec3)->Option<f32>{
    let e=b-a;let f=c-a;
    let h=d.cross(f);let det=e.dot(h);
    if det.abs()<0.00000001{return None;}
    let s=o-a;let u=s.dot(h)/det;
    if !(-0.00001..=1.00001).contains(&u){return None;}
    let q=s.cross(e);let v=d.dot(q)/det;
    if v< -0.00001 || u+v>1.00001{return None;}
    let t=f.dot(q)/det;
    (t>0.).then_some(t)
}
fn pad_hit254(at:Vec3,d:Vec3,limit:f32)->Option<Hit254>{
    if d.y>= -0.05{return None;}
    // Separate top inserts; deliberately exclude the 5mm seam and bezel.
    for (surface,p,rx,rz) in [
        (Surface254::Half,HALF,0.0131,0.0280),
        (Surface254::Full,vec3(5.1657,0.8823,4.773),0.0178,0.0320)] {
        let t=(p.y-at.y)/d.y;
        let q=at+d*t-p;
        if t>0. && t<limit && (q.x/rx).powi(2)+(q.z/rz).powi(2)<=1.{return Some(Hit254{surface,t});}
    }
    None
}
pub(super) fn pick254(at:Vec3,d:Vec3,limit:f32,pose:[f32;4])->Option<Hit254>{
    // Conservative early bounds for both closed and raised leaves and the cistern;
    // actual interactions below use the original, tagged triangles and pad faces.
    let aa=(vec3(4.945,0.407,4.724)-at)/d;
    let bb=(vec3(5.352,0.929,5.346)-at)/d;
    if aa.min(bb).max_element().max(0.)>aa.max(bb).min_element().min(limit){return None;}
    let mut best=pad_hit254(at,d,limit);
    let mut start=0;
    for (which,pivot,angle) in [
        (Surface254::Ring,vec3(0.,0.435,4.934),74.0_f32*pose[0]),
        (Surface254::Lid,vec3(0.,0.459,4.902),88.5_f32*pose[1])] {
        let nv=word254(start);let nt=word254(start+2);
        let verts=start+4;let is=verts+12*nv;
        start=is+6*nt;
        let (s,c)=angle.to_radians().sin_cos();
        // Invert the exact same local YZ hinge rotation used by room.vert.
        let inv=|p:Vec3|vec3(p.x,c*p.y-s*p.z,s*p.y+c*p.z);
        let o=pivot+inv(at-pivot);
        let dir=inv(d);
        let pos=|n|{let k=verts+12*word254(n);vec3(float254(k),float254(k+4),float254(k+8))};
        for i in 0..nt{
            let off=is+6*i;
            if let Some(t)=tri254(o,dir,pos(off),pos(off+2),pos(off+4)){
                if t<best.map_or(limit,|h|h.t){
                    let rear=which==Surface254::Ring && (o+dir*t).z<5.010;
                    let surface=if rear{Surface254::RingRear}else{which};
                    best=Some(Hit254{surface,t});
                }
            }
        }
    }
    best
}
impl Room {
    pub(super) fn wc_hit254(&self)->Option<Hit254>{
        pick254(self.eye,self.rotation()*-Vec3::Z,self.settings.reach_m,self.toilet202.pose())
    }
    pub(super) fn wc_actions254(&self)->Vec<Action>{
        use Action::*;
        use Surface254::*;
        if self.seat==Some(Object::Toilet) {return self.available(Object::Toilet);}
        let base=self.available(Object::Toilet);
        let Some(h)=self.wc_hit254()else{return Vec::new();};
        let cand=match h.surface{
            Half=>vec![Off],Full=>vec![On],
            Lid=>vec![if self.toilet202.lid_up{Close}else{Open}],
            Ring if self.toilet202.seat_up || self.toilet202.seat>0.06=>vec![Push],
            Ring=>vec![Sit,Pull],
            RingRear=>vec![if self.toilet202.seat_up{Push}else{Pull}],
        };
        cand.into_iter().filter(|a|base.contains(a)).collect()
    }
    pub(super) fn wc_refill254(&self)->bool{
        self.seat.is_none() && !self.toilet202.ready() && self.around_bath()
            && self.target()==Some(Object::Toilet)
            && self.aimed_toilet_pad202().is_some()
    }
}




#[cfg(feature="room-dev")]
pub(super) fn verify254(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    fn look(r:&mut Room,at:Vec3){
        r.eye=vec3(5.17,1.58,5.65);
        let d=(at-r.eye).normalize();
        r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    }
    fn key(r:&mut Room){
        let ctx=egui::Context::default();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,
            modifiers:Modifiers::NONE}],..Default::default()},|cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    }
    let mut r=Room::default();
    r.has_resident=false;
    let actions=|r:&Room|r.actions(Object::Toilet).into_iter().map(|c|c.action).collect::<Vec<_>>();
    look(&mut r,vec3(5.149,0.461,5.125));
    assert!(r.target()==Some(Object::Toilet));
    assert!(actions(&r)==[Action::Open]);
    key(&mut r);
    for _ in 0..38{r.tick(0.016);}
    assert_eq!(r.toilet202.pose()[1],1.);
    look(&mut r,vec3(5.148,0.313,5.091));
    assert!(r.target()!=Some(Object::Toilet));
    assert!(actions(&r).is_empty());
    look(&mut r,vec3(5.29,0.435,5.10));
    assert!(actions(&r)==[Action::Sit,Action::Pull]);
    look(&mut r,vec3(5.29,0.435,4.98));
    assert!(actions(&r)==[Action::Pull]);
    key(&mut r); for _ in 0..45{r.tick(0.016);}
    assert_eq!(r.toilet202.pose()[0],1.);
    let mut r=Room::default();
    look(&mut r,vec3(5.147,0.882,4.773));
    assert!(r.target()!=Some(Object::Toilet));
    assert!(actions(&r).is_empty());
    look(&mut r,HALF);
    assert!(actions(&r)==[Action::Off]);
    key(&mut r);for _ in 0..48{r.tick(0.016);}
    assert!(!r.toilet202.ready());
    let level=r.toilet202.pose()[2];
    key(&mut r);
    assert_eq!(r.toilet202.pose()[2],level);
    assert!(r.displays.status_notice116().is_some_and(|t|t=="Tank refilling"||
        t=="\u{411}\u{430}\u{447}\u{43e}\u{43a} \u{43d}\u{430}\u{43f}\u{43e}\u{43b}\u{43d}\u{44f}\u{435}\u{442}\u{441}\u{44f}"));
    std::fs::write(out.join("wc254-native.txt"),"PASS native E: actual lid/ring/WC pad targets; no water/slot action; repeated flush blocked and displays Tank refilling.").unwrap();
}

