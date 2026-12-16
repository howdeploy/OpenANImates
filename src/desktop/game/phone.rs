//! Hold the launcher upright. Turn the same glass sideways for a desktop app.
use super::{actions::Step, control::Mode, openani_os::Display, smooth, Action, HandSide, Mat4, Object, Quat, Room, Vec3, vec3};
use super::super::icons::Icon;
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, pos2, vec2};
use std::f32::consts::{FRAC_PI_2,PI};

mod mesh;
pub(super) use mesh::append;

pub(super) const BASE:f32=0.005;
const GLASS:f32=0.0053;
const WIDTH:f32=0.1344;
const HEIGHT:f32=WIDTH*9./16.;
const DEPTH:f32=0.145;
const REACH:f32=0.19;

// Keep the third footprint crosswise, like the RGB remote on its cabinet.
pub(super) const SPOTS:[(Object,Vec3);4]=[
    (Object::Desk,vec3(-0.716,0.780+BASE,-2.195)),
    (Object::CoffeeTable,vec3(2.545,0.476+BASE,-0.967)),
    (Object::MediaUnit,vec3(3.556,0.589+BASE,6.638)),
    (Object::DiningTable,vec3(-1.219,0.7785+BASE,6.238)),
];

fn view_height(aspect:f32,turn:f32)->f32 {
    // Fit the diagonal as the wrist turns, including the bezel.
    let (s,c)=(FRAC_PI_2*smooth(turn)).sin_cos();
    (0.184*c+0.106*s).max((0.106*c+0.184*s)/aspect.max(0.1))
}

pub(super) fn screen(rect:Rect,landscape:bool)->Rect {
    let scale=rect.height()/view_height(rect.aspect_ratio(),if landscape {1.} else {0.});
    let size=if landscape {vec2(WIDTH,HEIGHT)} else {vec2(HEIGHT,WIDTH)};
    Rect::from_center_size(rect.center(),size*scale)
}

pub(super) fn uv(rect:Rect,pos:Pos2)->Pos2 {
    let v=(pos-rect.min)/rect.size();
    pos2(v.x,v.y)
}

// Keep the control in the phone dock, outside the terminal's input rectangle.
fn sip_button(ui:&egui::Ui,glass:Rect,landscape:bool)->bool {
    let (at,h)=if landscape {
        let s=glass.width()/1280.;
        (glass.min+vec2(1005.,698.)*s,36.*s)
    } else {
        let s=glass.width()/720.;
        (glass.min+vec2(360.,398.)*s,88.*s)
    };
    let bounds=Rect::from_center_size(at,vec2(3.9*h,h));
    let tap=ui.interact(bounds,ui.id().with("phone-sip"),egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let p=ui.painter().with_clip_rect(glass);
    let mint=Color32::from_rgb(141,236,206);
    let dark=Color32::from_rgb(20,36,51);
    let ink=if tap.hovered() {dark} else {mint};
    p.rect_filled(bounds,h*0.48,if tap.hovered() {mint} else {Color32::from_rgb(34,53,68)});
    Icon::Mug.paint(&p,Rect::from_center_size(at-vec2(h*1.22,0.),vec2(h,h)*0.63),ink,0);
    p.text(at+vec2(h*0.33,0.),Align2::CENTER_CENTER,Action::Drink.label(),FontId::proportional(h*0.46),ink);
    // Enter and Space still belong to the focused terminal.
    if landscape {tap.clicked_by(egui::PointerButton::Primary)} else {tap.clicked()}
}

#[derive(Default)]
pub(super) struct Phone {
    pub held:bool,
    pub hand:HandSide,
    pub focus:f32,
    pub turn:f32,
    armed:bool,
    pub(super) spot:usize,
}

impl Phone {
    pub fn hit_box(&self)->(Vec3,Vec3) {
        let (obj,at)=SPOTS[self.spot];
        let half=if obj==Object::MediaUnit {vec3(0.099,0.026,0.059)} else {vec3(0.059,0.026,0.099)};
        (at,half)
    }

    pub fn tick(&mut self,open:bool,app:bool,dt:f32) {
        if !open {self.armed=false;}
        self.focus=(self.focus+if open {dt/0.32} else {-dt/0.25}).clamp(0.,1.);
        self.turn=(self.turn+if open && app {dt/0.32} else {-dt/0.25}).clamp(0.,1.);
        if self.turn>0. && self.turn<1. {self.armed=false;}
    }

    pub fn ready(&mut self,input:&egui::InputState)->bool {
        // Never send the launcher click or a held activation key to the terminal.
        if self.turn>0. && self.turn<1. {return false;}
        if !self.armed && self.focus>=1. && !input.pointer.any_down()
            && ![Key::R,Key::E,Key::Enter].iter().any(|&key|input.key_down(key)) {
            self.armed=true;
            return false;
        }
        self.armed
    }

    pub fn fov(&self,normal:f32,aspect:f32)->f32 {
        if self.focus==0. {return normal;}
        let end=2.*(view_height(aspect,self.turn)/(2.*DEPTH)).atan();
        normal+(end-normal)*smooth(self.focus)
    }
}

impl Room {
    pub(super) fn open_phone(&mut self) {
        if !self.phone.held || self.interactions.reserved() || self.airtime>0. || self.motion.is_some() {return;}
        self.pointer=Mode::Phone;
        self.phone.armed=false;
        self.sound("PhoneTap",self.eye);
    }

    pub(super) fn phone_hud(&mut self,ui:&egui::Ui,rect:Rect) {
        if self.phone.focus<1. || (self.phone.turn>0. && self.phone.turn<1.) {return;}
        let landscape=self.phone.turn>=1.;
        let glass=screen(rect,landscape);
        if !landscape {
            let hour=self.settings.hour.unwrap_or_else(super::render::hour);
            if self.displays.os.phone_home(ui,glass,hour) && self.phone.armed {
                self.phone.armed=false;
                self.displays.os.launch(Display::Phone);
                self.sound("PhoneTap",self.eye);
            }
        } else {
            let pointer=ui.input(|i|i.pointer.hover_pos()).map_or(pos2(-1.,-1.),|p|uv(glass,p));
            self.displays.os.paint(&ui.painter().with_clip_rect(glass),glass,Display::Phone,pointer,false);
        }
        if self.phone.armed && self.drink.held && self.can_sip() && self.motion.is_none()
            && sip_button(ui,glass,landscape) {
            self.displays.os.release();
            self.phone.armed=false;
            self.act(Object::Mug,Step::plain(Action::Drink),self.settings.gesture);
        }
    }

    pub(super) fn phone_step(&mut self,obj:Object,action:Action,prev:f32,time:f32,end:f32) {
        let taking=action==Action::TakePhone;
        let spot=SPOTS.iter().position(|&(o,_)|o==obj).unwrap_or(self.phone.spot);
        let mark=if taking {REACH} else {end-REACH};
        if prev<mark && time>=mark {
            self.sound(if taking {"Grip"} else {"RemoteSetDown"},SPOTS[spot].1);
        }
        if time>=end {
            self.phone.held=taking;
            self.phone.spot=spot;
        }
    }

    // Approach the edge, lift clear of the surface, then roll the wrist.
    // On placement the same path plays in reverse, including the release.
    pub(super) fn phone_pose(&self)->(Mat4,f32,f32) {
        let phone=&self.phone;
        let mut spot=phone.spot;
        let mut lift=if phone.held {1.} else {0.};
        let mut grip=lift;
        if let Some(m)=self.motion.as_ref().filter(|m|matches!(m.action,Action::TakePhone|Action::SetPhone)) {
            let t=if m.action==Action::TakePhone {m.time} else {
                spot=SPOTS.iter().position(|&(o,_)|o==m.object).unwrap_or(spot);
                m.duration-m.time
            };
            grip=smooth((t/REACH).clamp(0.,1.));
            lift=smooth(((t-REACH)/(m.duration-REACH)).clamp(0.,1.));
        }
        let (obj,from)=SPOTS[spot];
        let flat=if obj==Object::MediaUnit {Quat::from_rotation_y(-FRAC_PI_2)} else {Quat::IDENTITY};
        if lift==0. {return (Mat4::from_rotation_translation(flat,from),grip,lift);}
        let side=phone.hand.sign();
        let camera=self.rotation();
        let focus=smooth(phone.focus);
        let idle=vec3(0.159*side,-0.137+0.002*(self.clock*2.35).sin(),-0.395);
        let low=self.above_throw(self.clear_grip(self.eye+camera*idle));
        let high=self.eye-camera*Vec3::Z*(DEPTH+GLASS);
        let mut at=from.lerp(low,lift);
        at.y+=0.148*(PI*lift).sin()+(from.y-low.y).max(0.)*(lift-smooth(((lift-0.6)/0.4).clamp(0.,1.)));
        let safe=self.body_space.grip(self.eye,at,0.095);
        at=at.lerp(safe,smooth((lift*2.).min(1.))).lerp(high,focus);
        let portrait=Quat::from_rotation_x(1.09)*Quat::from_rotation_y(-0.17*side)
            *Quat::from_rotation_z(0.13*side);
        let raised=Quat::from_rotation_x(FRAC_PI_2)*Quat::from_rotation_y(FRAC_PI_2*side*smooth(phone.turn));
        let angle=flat.slerp(camera*portrait.slerp(raised,focus),lift);
        debug_assert!(at.is_finite() && angle.is_finite());
        (Mat4::from_rotation_translation(angle,at),grip,lift)
    }
}
