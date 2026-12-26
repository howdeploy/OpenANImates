//! The three objects live in the bottom drawer or on fixed desk pads.
//! The cigarette keeps its pickup hand. The other hand operates the lighter.
use super::{Action, Mat4, Object, Quat, Room, Vec3, smooth, vec3};
use std::f32::consts::{FRAC_PI_2,PI};

const BURN:f32=146.;
const TRAY:usize=0;
const LIGHTER:usize=1;
const PACK:usize=2;
pub(super) const STUB_SLOTS:usize=24;
const PADS:[Vec3;3]=[
    vec3(-0.586,0.78,-2.208),vec3(-0.456,0.795,-2.232),vec3(-0.393,0.799,-2.206)
];

#[derive(Default)]
pub(super) struct Kit {
    pub hand: super::HandSide,
    pub out:[bool;3],
    pub stubs:usize,
    remaining:Option<f32>,
    lit:bool,
    pub mist:[glam::Vec4;13],
}

impl Kit {
    pub fn in_hand(&self)->bool { self.remaining.is_some() }
    pub fn smoking(&self)->bool { self.lit || self.mist.iter().any(|point|point.w>0.005) }
    pub fn needs_flame(&self)->bool { !self.lit && self.remaining.is_some_and(|s| s>0.) }

    pub fn title(&self,ru:bool)->String {
        match self.remaining {
            Some(s) if s<=0. => if ru {"Окурок"} else {"Butt"}.into(),
            Some(s) if self.lit => format!("{} · {}:{:02}",if ru {"Тлеет"} else {"Burning"},
                (s.ceil() as u32)/60,(s.ceil() as u32)%60),
            _=>if ru {"Сигарета"} else {"Cigarette"}.into(),
        }
    }
}

fn arc(t:f32,a:f32,b:f32)->f32 { smooth(((t-a)/(b-a)).clamp(0.,1.)) }

// Six tangential filters and two across the centre per layer. Positions
// are relative to the dish, so stowing it also moves all the contents.
pub(super) fn stub_slot(i:usize)->Mat4 {
    let layer=(i/8) as f32;
    let slot=i%8;
    let angle=layer*0.49;
    let (rad,yaw)=match slot {
        6=>(-0.006,angle),
        7=>(0.006,angle),
        _=>(0.028,angle+slot as f32*PI/3.),
    };
    let rot=Quat::from_rotation_y(yaw);
    Mat4::from_rotation_translation(rot,rot*vec3(rad,0.014+layer*0.009,0.013))
}

impl Room {
    pub(super) fn kit_at(&self,i:usize,out:bool)->Vec3 {
        if out { return PADS[i]; }
        vec3([-0.954,-0.839,-0.758][i],[0.3195,0.328,0.333][i],-2.214+self.drawers[0])
    }

    pub(super) fn kit_actions(&self,obj:Object)->Vec<Action> {
        use Action::*;
        let k=&self.kit;
        if k.in_hand() {
            let close=|i:usize| self.eye.distance(PADS[i])<=self.settings.reach_m;
            let can_light=k.needs_flame() && close(LIGHTER);
            if obj==Object::Kit(TRAY) { return vec![Snuff]; }
            if obj==Object::Kit(LIGHTER) && k.needs_flame() { return vec![Ignite]; }
            let mut choices=Vec::new();
            if k.lit { choices.push(Inhale); }
            else if can_light { choices.push(Ignite); }
            if close(TRAY) { choices.push(Snuff); }
            return choices;
        }
        let Object::Kit(i)=obj else { return vec![] };
        if !k.out[i] { return vec![TakeKit]; }
        let mut choices=Vec::new();
        if i==PACK { choices.push(TakeStick); }
        choices.push(StowKit);
        choices
    }

    pub(super) fn missing_kit(&self)->Option<&'static str> {
        match (self.kit.out[TRAY],self.kit.out[LIGHTER],super::russian()) {
            (false,false,true)=>Some("Достань из ящика пепельницу и зажигалку"),
            (false,false,false)=>Some("Take the ashtray and lighter out of the drawer"),
            (false,_,true)=>Some("Сначала поставь на стол пепельницу"),
            (false,_,false)=>Some("Put the ashtray on the desk first"),
            (_,false,true)=>Some("Достань зажигалку из нижнего ящика"),
            (_,false,false)=>Some("Take the lighter out of the bottom drawer"),
            _=>None,
        }
    }

    pub(super) fn tick_kit(&mut self,dt:f32) {
        if self.kit.lit {
            if let Some(seconds)=&mut self.kit.remaining {
                let drag=self.motion.as_ref().is_some_and(|m| m.action==Action::Inhale && (0.66..1.78).contains(&m.time));
                *seconds=(*seconds-dt*if drag { 6.4 } else { 1. }).max(0.);
                if *seconds==0. { self.kit.lit=false; }
            }
        }
    }

    // Transport density up the trail. Old smoke lags a moving ember and
    // disperses after snuffing instead of rotating with the camera.
    pub(super) fn tick_smoke(&mut self,dt:f32) {
        if !self.kit.smoking() {return;}
        let (_,stick,burn,_)=self.smoking_pose();
        let trail=&mut self.kit.mist;
        if burn[0]>0. && burn[1]>0. {
            let tip=stick.transform_point3(-Vec3::Z*(burn[0]+0.004));
            if trail[0].w<=0. || trail[0].truncate().distance_squared(tip)>0.42 {
                trail.fill(tip.extend(0.));
            }
            trail[0]=tip.extend((burn[1]+0.35).min(1.));
        } else {trail[0].w=0.;}
        let step=(dt*12.).clamp(0.,1.);
        let breeze=self.sash.abs()*(1.-self.curtain)*if self.eye.z<3. {1.} else {0.};
        for i in (1..trail.len()).rev() {
            let age=i as f32/12.;
            let phase=self.clock*2.7-5.8*age;
            let drift=vec3(0.007*phase.sin()+breeze*0.012,0.026,0.004*(phase*1.23).cos());
            let row=trail[i].lerp(trail[i-1]+drift.extend(0.),step);
            let air=self.body_space.deflect(row.truncate(),0.009+0.029*age);
            trail[i]=air.extend(row.w);
        }
    }

    pub(super) fn kit_step(&mut self, obj:Object, a:Action, prev:f32, t:f32, end:f32) {
        use Action::*;
        let crossed=|v| prev<v && t>=v;
        match a {
            TakeKit | StowKit=>{
                let Object::Kit(i)=obj else { return; };
                if crossed(0.21) { self.sound("Grip",self.kit_at(i,a==StowKit)); }
                if crossed(end-0.21) {
                    self.sound(["Ashtray","Grip","Pack"][i],self.kit_at(i,a==TakeKit));
                }
                if t>=end { self.kit.out[i]=a==TakeKit; }
            }
            TakeStick=>{
                if crossed(0.23) || crossed(2.35) { self.sound("Pack",PADS[PACK]); }
                if crossed(0.78) { self.sound("Pack",self.eye+self.rotation()*vec3(0.,-0.15,-0.38)); }
                if t>=end { self.kit.remaining=Some(BURN); self.kit.lit=false; }
            }
            Ignite=>{
                if crossed(0.19) { self.sound("Grip",PADS[LIGHTER]); }
                let near=self.eye+self.rotation()*vec3(0.,-0.16,-0.26);
                if crossed(0.65) { self.sound("LighterFlip",near); }
                if crossed(1.85) { self.sound("LighterShut",near); }
                if crossed(0.93) { self.sound("Spark",near); }
                if crossed(1.33) { self.kit.lit=true; }
                if crossed(2.22) { self.sound("Grip",PADS[LIGHTER]); }
            }
            Inhale=>{
                if crossed(0.63) { self.sound("Draw",self.eye); }
            }
            Snuff=>{
                if crossed(0.71) {
                    self.kit.lit=false;
                    self.sound("Snuff",PADS[TRAY]);
                }
                if crossed(1.03) { self.kit.stubs=self.kit.stubs.saturating_add(1); }
                if t>=end { self.kit.remaining=None; }
            }
            _=>{}
        }
    }

    pub(super) fn pack_fold(&self)->f32 {
        let Some(m)=self.motion.as_ref().filter(|m| m.action==Action::TakeStick) else { return 0.; };
        2.18*arc(m.time,0.66,0.94)*(1.-arc(m.time,1.63,1.89))
    }

    // x is remaining length, y ember intensity, z lid angle, w flame height.
    pub(super) fn smoking_pose(&self)->([Mat4;3],Mat4,[f32;4],f32) {
        use Action::*;
        let m=self.motion.as_ref();
        let phase=|action| m.filter(|m| m.action==action).map_or(0.,|m| m.time);
        let light=phase(Ignite);
        let spark=arc(light,0.91,1.015)*(1.-arc(light,1.49,1.68));
        let lid=arc(light,0.61,0.83)*(1.-arc(light,1.71,1.89));
        let inhale=phase(Inhale);
        let draw=arc(inhale,0.55,0.86)*(1.-arc(inhale,1.58,2.1));
        let lit=if self.kit.lit { 0.53+0.38*draw+0.08*(self.clock*12.).sin() } else { 0. };
        let remaining=self.kit.remaining.unwrap_or(BURN)/BURN;
        let mut length=0.024+0.062*remaining;
        let mut items=[TRAY,LIGHTER,PACK].map(|i|{
            let mut p=self.kit_at(i,self.kit.out[i]);
            if let Some(m)=m.filter(|m| m.object==Object::Kit(i) && matches!(m.action,TakeKit|StowKit)) {
                let t=if m.action==TakeKit {m.time} else {m.duration-m.time};
                let start=self.kit_at(i,false);
                // Raise past the drawer lip, then clear the front edge of the desktop.
                let rim=vec3(start.x,0.512,-1.815);
                let high=vec3(start.x,0.912,-1.823);
                p=start.lerp(rim,arc(t,0.21,0.46)).lerp(high,arc(t,0.41,0.78))
                    .lerp(PADS[i]+Vec3::Y*0.127,arc(t,0.72,0.97))
                    .lerp(PADS[i],arc(t,0.94,m.duration-0.21));
            }
            Mat4::from_rotation_translation(if i==TRAY { Quat::IDENTITY }
                else { Quat::from_rotation_x(-FRAC_PI_2) },p)
        });
        let camera=self.rotation();
        let bring=(arc(light,0.29,0.91)*(1.-arc(light,1.56,2.21)))
            .max(arc(inhale,0.,0.61)*(1.-arc(inhale,1.78,2.52)));
        let side=self.kit.hand.sign();
        let rest=vec3(0.144*side,-0.123+0.004*(2.*self.clock).sin(),-0.357);
        let lip=if light>0. { vec3(0.026*side,-0.112,-0.212) } else { vec3(0.008*side,-0.083,-0.121) };
        let lowered=self.clear_grip(self.above_throw(self.eye+camera*rest));
        let mut stick=lowered.lerp(self.eye+camera*lip,bring);
        stick=self.body_space.grip(self.eye,stick,0.107);
        let mut rot=camera*Quat::from_rotation_y(0.47*side)*Quat::from_rotation_x(-0.12-0.13*bring)
            *Quat::from_rotation_z(-0.19*side);
        let taking=phase(TakeStick);
        let snuff=phase(Snuff);
        if taking>0. {
            let lift=arc(taking,0.24,0.86)*(1.-arc(taking,1.82,2.35));
            let flick=arc(taking,0.84,0.98)*(1.-arc(taking,0.98,1.11));
            let front=self.body_space.grip(self.eye,self.eye+camera*vec3(-0.086*side,-0.137+0.015*flick,-0.383),0.103);
            let at=PADS[PACK].lerp(front,lift)+Vec3::Y*(0.105*(PI*lift).sin());
            let upright=camera*Quat::from_rotation_z(-0.18*side)*Quat::from_rotation_x(0.23+0.08*flick);
            let pack=Quat::from_rotation_x(-FRAC_PI_2).slerp(upright,lift);
            items[PACK]=Mat4::from_rotation_translation(pack,at);
            // First expose one filter in the vacant front-row slot. The
            // fingers pull straight up until the full tip has cleared the lid.
            let expose=arc(taking,0.94,1.1);
            let extract=arc(taking,1.17,1.58);
            let u=arc(taking,1.56,2.18);
            let start=items[PACK].transform_point3(vec3(0.,0.041+0.023*expose+0.094*extract,0.005));
            length-=0.006*(1.-expose);
            stick=start.lerp(stick,u)+camera*Vec3::Y*(0.042*(PI*u).sin());
            rot=(pack*Quat::from_rotation_x(-FRAC_PI_2)).slerp(rot,u);
        } else if snuff>0. {
            let u=arc(snuff,0.,0.73);
            let slot=self.kit.stubs.saturating_sub(usize::from(snuff>=1.03)).min(STUB_SLOTS-1);
            let landing=items[TRAY]*stub_slot(slot);
            let settle=arc(snuff,0.87,1.03);
            let press=Quat::from_rotation_x(-1.39)*Quat::from_rotation_z(0.4*arc(snuff,0.71,0.86));
            rot=rot.slerp(press,u).slerp(Quat::from_mat4(&landing),settle);
            length+=(0.026-length)*settle;
            let tip=landing.transform_point3(-Vec3::Z*0.026);
            stick=stick.lerp(tip+rot*Vec3::Z*length,u)+Vec3::Y*(0.11*(PI*u).sin());
        }
        if light>0. {
            let u=arc(light,0.21,0.89)*(1.-arc(light,1.72,2.24));
            let spot=stick-rot*Vec3::Z*length-camera*vec3(0.007,0.051,0.);
            let p=PADS[LIGHTER].lerp(spot,u)+Vec3::Y*(0.091*(u*PI).sin());
            items[LIGHTER]=Mat4::from_rotation_translation(Quat::from_rotation_x(-FRAC_PI_2).slerp(camera,u),p);
        }
        let present=(self.kit.in_hand() || taking>0.) && snuff<1.03;
        (items,Mat4::from_rotation_translation(rot,stick),[if present { length } else { 0. },lit,2.57*lid,spark],draw)
    }
}
