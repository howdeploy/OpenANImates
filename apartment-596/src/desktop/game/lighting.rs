//! Physical lights. Picking, meshes and lighting use the same moving joints.
use super::{Action, HandSide, Mat4, Object, Quat, Room, Vec3, placement::Surface, russian, smooth, vec3};
use eframe::egui::{self, Align2, Color32, FontId, Key, Rect, Stroke, Vec2, vec2};

pub(super) const ELBOW: Vec3 = vec3(-0.12,1.099,-0.145);
pub(super) const NECK: Vec3 = vec3(0.08,1.27,0.094);

pub(super) struct TaskLamp {
    yaw: f32,
    tilt: f32,
    pub dragging: bool,
    pub hand: HandSide,
    pub reach: f32,
    pub(super) cue163: Vec2,
    pub(super) cue_until163: f64,
}

impl Default for TaskLamp {
    fn default() -> Self {
        Self { yaw:0., tilt:0.44, dragging:false, hand:HandSide::Right, reach:0., cue163:Vec2::ZERO, cue_until163:0. }
    }
}

impl TaskLamp {
    pub fn arm(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw),vec3(super::LAMP.x,0.,super::LAMP.z))
    }

    // The local origin is the bulb, -Y is the cone axis.
    pub fn shade(&self) -> Mat4 {
        self.arm()*Mat4::from_translation(NECK)*Mat4::from_rotation_y(0.70)
            *Mat4::from_rotation_x(-self.tilt)*Mat4::from_translation(-Vec3::Y*0.122)
    }

    pub(super) fn adjust(&mut self, delta: Vec2)->Vec2 {
        if !delta.x.is_finite() || !delta.y.is_finite(){return Vec2::ZERO;}
        let (yaw,tilt)=(self.yaw,self.tilt);
        self.yaw=(self.yaw+delta.x).clamp(-1.55,0.86);
        self.tilt=(self.tilt-delta.y).clamp(0.04,0.71);
        vec2(self.yaw-yaw,tilt-self.tilt)
    }
    pub(super) fn grip163(&self)->Vec3{self.shade().transform_point3(Vec3::Y*0.033)}
}

const COLORS:[[u8;3];8]=[
    [255,104,105],[255,172,98],[255,222,158],[107,216,151],
    [94,229,230],[97,133,255],[181,123,255],[255,124,175],
];
const COLOR_KEYS:[Key;8]=[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8];
// The raised remote faces the camera. The button plane spans this many
// metres vertically, independently of the configured field of view.
const CLOSEUP_HEIGHT:f32=0.30;

#[derive(Clone,Copy)]
enum Button { Power, Color(usize), Brightness(i32) }

impl Button {
    // Local X/Z on the remote in tools/apartment/lighting.py.
    fn center(self)->Vec2 {
        match self {
            Self::Power=>vec2(0.,0.002),
            Self::Color(i)=>vec2((i%4) as f32*0.0132-0.0198,(i/4) as f32*0.014-0.041),
            Self::Brightness(step)=>vec2(0.014*step.signum() as f32,0.033),
        }
    }

    fn at(point:Vec2)->Option<Self> {
        (0..COLORS.len()).map(Self::Color)
            .chain([Self::Power,Self::Brightness(-1),Self::Brightness(1)])
            .find(|key| {
                let d=(point-key.center()).abs();
                match key {
                    Self::Power=>d.length()<=0.016,
                    Self::Color(_)=>d.x<=0.0066 && d.y<=0.007,
                    Self::Brightness(_)=>d.x<=0.013 && d.y<=0.010,
                }
            })
    }
}

pub(super) struct Remote {
    pub held:bool,
    pub place:Surface,
    pub hand:HandSide,
    on:bool,
    color:usize,
    level:u8,
    light:Vec3,
    press:[f32;2],
    timer:f32,
    pub(super) focus:f32,
    cursor:Vec2,
    last_wheel:Option<(f64,i32,bool)>,
}

impl Default for Remote {
    fn default()->Self {
        Self { held:false,place:Surface::Cabinet,hand:HandSide::Right,on:false,color:6,level:4,
            light:Vec3::ZERO,press:[0.;2],timer:0.,focus:0.,cursor:Button::Power.center(),last_wheel:None }
    }
}

impl Remote {
    pub fn home(&self)->Vec3 { self.place.remote() }

    pub fn strip_state(&self)->serde_json::Value {
        serde_json::json!({"on":self.on,"rgb":COLORS[self.color],"brightness_percent":self.level*20})
    }

    pub fn buttons(&self)->[f32;4] {
        let depth=smooth(((0.18-self.timer)/0.052).clamp(0.,1.))*smooth((self.timer/0.115).min(1.));
        [self.press[0],self.press[1],depth,self.level as f32]
    }

    pub fn emission(&self)->[f32;4] {
        self.light.extend(self.light.max_element()).to_array()
    }

    pub fn inspecting(&self)->bool { self.focus>0. }

    pub fn tick(&mut self,dt:f32,inspect:bool) {
        self.focus=(self.focus+if inspect {dt/0.18} else {-dt/0.15}).clamp(0.,1.);
        self.timer=(self.timer-dt).max(0.);
        let rgb=Vec3::from_array(COLORS[self.color].map(|c| c as f32/255.));
        let target=if self.on { rgb*rgb*(self.level as f32*0.2) } else { Vec3::ZERO };
        self.light=self.light.lerp(target,1.-(-12.*dt).exp());
        if !self.on && self.light.max_element()<0.001 { self.light=Vec3::ZERO; }
    }

    fn press(&mut self,key:Button) {
        match key {
            Button::Power=>self.on=!self.on,
            Button::Color(i)=>{ self.color=i; self.on=true; }
            Button::Brightness(step)=>{
                self.level=(self.level as i32+step).clamp(1,5) as u8;
                self.on=true;
            }
        }
        let at=key.center();
        self.press=[at.x,at.y];
        self.timer=0.18;
    }

    fn wheel(&mut self,input:&egui::InputState)->Option<Button> {
        // egui translates Shift+wheel to horizontal scrolling.
        let raw=input.raw_scroll_delta;
        let delta=if raw.y.abs()>0.01 {raw.y} else {raw.x};
        if delta.abs()<=0.01 {return None;}
        let steps=super::wheel::notches(input,delta).clamp(-4,4);
        let shift=input.modifiers.shift || input.events.iter().any(|e|
            matches!(e,egui::Event::MouseWheel {modifiers,..} if modifiers.shift));
        if let Some((at,dir,brightness))=self.last_wheel {
            let same=dir==steps.signum() && brightness==shift;
            // A continuous trackpad gesture can emit on every frame.
            if same && input.time-at<0.095 && input.events.iter().any(|e|
                matches!(e,egui::Event::MouseWheel {unit:egui::MouseWheelUnit::Point,..})) {
                return None;
            }
        }
        self.last_wheel=Some((input.time,steps.signum(),shift));
        if shift { Some(Button::Brightness(steps)) }
        else { Some(Button::Color((self.color as i32+steps).rem_euclid(COLORS.len() as i32) as usize)) }
    }

    pub fn hud(&self,p:&egui::Painter,rect:Rect,seated:bool,view_height:f32) {
        let ru=russian();
        let state=if self.on { format!("{}%",self.level*20) }
            else if ru { "Выкл".into() } else { "Off".into() };
        let guide=match (ru,self.inspecting()) {
            (true,false)=>"ЛКМ  Питание     Колесо  Цвет     Shift + колесо  Яркость     Зажми R  Пульт",
            (false,false)=>"LMB  Power     Wheel  Color     Shift + wheel  Brightness     Hold R  Remote",
            (true,true)=>"ЛКМ  Нажать кнопку пульта     Отпусти R, чтобы осмотреться",
            (false,true)=>"LMB  Press a button     Release R to look around",
        };
        let s=(rect.width()/600.).clamp(0.5,1.);
        let label=p.layout_no_wrap(guide.into(),FontId::proportional(14.*s),Color32::WHITE);
        let anchor=rect.center_bottom()-vec2(0.,if seated {95.} else {54.});
        let plate=Rect::from_center_size(anchor,vec2(label.size().x.max(415.*s)+32.*s,73.*s));
        p.rect_filled(plate,11.,Color32::from_rgba_unmultiplied(18,21,30,225));
        let row=anchor-vec2(0.,13.*s);
        for (i,[r,g,b]) in COLORS.into_iter().enumerate() {
            let at=row+vec2(-196.+30.*i as f32,0.)*s;
            if i==self.color {
                p.circle_stroke(at,13.*s,Stroke::new(1.7*s,Color32::WHITE));
            }
            p.circle_filled(at,10.3*s,Color32::from_rgb(r,g,b));
            p.text(at,Align2::CENTER_CENTER,(i+1).to_string(),FontId::proportional(13.*s),Color32::from_rgb(12,16,24));
        }
        for (x,sign) in [(49.,"−"),(139.,"+")] {
            p.text(row+vec2(x,0.)*s,Align2::CENTER_CENTER,sign,FontId::proportional(18.*s),Color32::WHITE);
        }
        for i in 0..5 {
            let at=row+vec2(68.+13.*i as f32,0.)*s;
            let lit=self.on && i<self.level;
            p.rect_filled(Rect::from_center_size(at,vec2(10.,5.+2.*i as f32)*s),2.,
                if lit {Color32::WHITE} else {Color32::from_white_alpha(64)});
        }
        p.text(row+vec2(158.,0.)*s,Align2::LEFT_CENTER,state,FontId::proportional(14.*s),Color32::WHITE);
        p.galley(anchor+vec2(-0.5*label.size().x,7.*s),label,Color32::WHITE);
        if self.focus==1. {
            let scale=rect.height()/view_height;
            if let Some(key)=Button::at(self.cursor) {
                let at=rect.center()+key.center()*scale;
                let (size,radius)=match key {
                    Button::Power=>(Vec2::splat(0.033),0.0165),
                    Button::Color(_)=>(Vec2::splat(0.013),0.0065),
                    Button::Brightness(_)=>(vec2(0.026,0.018),0.003),
                };
                let bounds=Rect::from_center_size(at,size*scale);
                p.rect_stroke(bounds,radius*scale,Stroke::new(2_f32,Color32::WHITE),egui::StrokeKind::Middle);
            }
            let cursor=rect.center()+self.cursor*scale;
            p.circle_filled(cursor,4.7,Color32::BLACK);
            p.circle_filled(cursor,3.2,Color32::WHITE);
        }
    }
}

impl Room {
    pub(super) fn remote_input(&mut self,input:&egui::InputState,rect:Rect,inspect:bool) {
        let view_height=self.remote_view_height();
        let r=&mut self.remote;
        if inspect {
            let mouse=input.pointer.motion().map(|d| d/input.pixels_per_point())
                .unwrap_or_else(||input.pointer.delta());
            r.cursor=(r.cursor+mouse*(view_height/rect.height().max(1.)))
                .clamp(vec2(-0.031,-0.051),vec2(0.031,0.046));
        }
        let key=if input.pointer.primary_pressed() {
            if inspect && r.focus==1. { Button::at(r.cursor) }
            else if !r.inspecting() { Some(Button::Power) }
            else { None }
        } else if let Some(i)=COLOR_KEYS.iter().position(|&k|super::pressed(input,k)) {
            Some(Button::Color(i))
        } else if input.key_pressed(Key::Minus) {
            Some(Button::Brightness(-1))
        } else if input.key_pressed(Key::Plus) || input.key_pressed(Key::Equals) {
            Some(Button::Brightness(1))
        } else { r.wheel(input) };
        let Some(key)=key else { return; };
        r.press(key);
        self.sound("RemoteButton",self.remote_pose().w_axis.truncate());
    }

    pub(super) fn remote_view_height(&self)->f32 {
        if self.remote.focus<1. {return CLOSEUP_HEIGHT;}
        let depth=self.eye.distance(self.remote_pose().w_axis.truncate())-0.015;
        (2.*depth*(0.5*self.settings.fov_degrees.to_radians()).tan()).max(0.05)
    }

    pub(super) fn remote_pose(&self)->Mat4 {
        let remote=&self.remote;
        let mut place=remote.place;
        let mut lift=if remote.held {1.} else {0.};
        if let Some(m)=&self.motion {
            if matches!(m.action,Action::TakeRemote|Action::SetRemote) {
                let taking=m.action==Action::TakeRemote;
                if !taking { place=Surface::from_object(m.object).unwrap_or(place); }
                let t=if taking {m.time} else {m.duration-m.time};
                lift=smooth(((t-0.225)/(m.duration-0.45)).clamp(0.,1.));
            }
        }
        let from=place.remote();
        let start=if place==Surface::Cabinet { Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
        if lift<=0. { return Mat4::from_rotation_translation(start,from); }
        let camera=self.rotation();
        let side=remote.hand.sign();
        let click=remote.buttons()[2];
        let mut to=self.eye+camera*vec3(0.157*side,-0.133-0.005*click,-0.40);
        // Tuck the grip above a nearby surface. Below the cabinet top the
        // wrist instead stays on the aisle side, even when crouching.
        to=self.clear_grip(to);
        let mut end=camera*Quat::from_rotation_x(0.83-0.069*click)*Quat::from_rotation_y(-0.15*side)
            *Quat::from_rotation_z(0.087*side);
        if remote.inspecting() {
            let focus=smooth(remote.focus);
            let distance=0.015+0.5*CLOSEUP_HEIGHT/(0.5*self.settings.fov_degrees.to_radians()).tan();
            to=to.lerp(self.eye-camera*Vec3::Z*distance,focus);
            end=end.slerp(camera*Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),focus);
        }
        let lower=smooth(((lift-0.63)/0.37).clamp(0.,1.));
        let up=0.142*(std::f32::consts::PI*lift).sin()+(from.y-to.y).max(0.)*(lift-lower);
        let p=from.lerp(to,lift)+Vec3::Y*up;
        let clear=self.body_space.grip(self.eye,p,0.097);
        Mat4::from_rotation_translation(start.slerp(end,lift),p.lerp(clear,smooth((lift*3.).min(1.))))
    }

    pub(super) fn remote_step(&mut self,obj:Object,action:Action,prev:f32,time:f32,end:f32) {
        let taking=action==Action::TakeRemote;
        let mark=if taking {0.225} else {end-0.225};
        let clear=taking || self.socket_commit109(obj,action);
        if clear && prev<mark && time>=mark {
            self.sound(if taking { "Grip" } else { "RemoteSetDown" },self.remote_pose().w_axis.truncate());
        }
        if clear && time>=end {
            self.remote.held=taking;
            if !taking {
                self.remote.place=Surface::from_object(obj).unwrap_or(self.remote.place);
                self.remote.cursor=Button::Power.center();
            }
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn preview_remote110(room:&mut Room,mode:&str){
    let r=&mut room.remote;
    r.held=true;
    r.focus=1.;
    r.on=mode!="off";
    r.color=if mode=="amber"{1}else{6};
    r.level=if mode=="amber"{3}else{4};
    r.cursor=match mode{
        "amber"=>Button::Color(1).center(),
        "off"=>Button::Power.center(),
        _=>Button::Brightness(1).center(),
    };
}
