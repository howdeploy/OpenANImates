//! Hold the launcher upright. Turn the same glass sideways for a desktop app.
use super::{actions::Step, control::Mode, openani_os::Display, smooth, Action, HandSide, Mat4, Object, Quat, Room, Vec3, vec3};
use super::super::icons::Icon;
use super::furniture::DINING;
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, pos2, vec2};
use std::f32::consts::{FRAC_PI_2,PI};

mod mesh;
pub(super) use mesh::append;

pub(super) const BASE:f32=0.005;
// Metres: top of existing cabinet and lathed silicone contact face.
pub(super) const PAD_DECK154:f32=1.3185;
pub(super) const PAD_RISE154:f32=0.010;
const GLASS:f32=0.0053;
const WIDTH:f32=0.1344;
const HEIGHT:f32=WIDTH*9./16.;
const DEPTH:f32=0.145;
const REACH:f32=0.19;

// Keep the third footprint crosswise, like the RGB remote on its cabinet.
pub(super) const SPOTS:[(Object,Vec3);5]=[
    (Object::Desk,vec3(-0.716,0.780+BASE,-2.195)),
    (Object::CoffeeTable,vec3(2.545,0.476+BASE,-0.967)),
    (Object::MediaUnit,vec3(3.556,0.589+BASE,6.638)),
    (Object::DiningTable,vec3(DINING.x+0.349,0.7785+BASE,DINING.z-0.014)),
    (Object::BedCabinet,vec3(-2.773,PAD_DECK154+PAD_RISE154+BASE,2.285)),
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
    pub video:super::tv::Tv,
    pub zoom:bool,
    pub held:bool,
    pub hand:HandSide,
    pub focus:f32,
    pub turn:f32,
    pub zoom_ease147:f32,
    armed:bool,
    spot:usize,
    used:f32,
}

impl Phone {
    #[cfg(feature="room-dev")]
    pub(super) fn verify_charge152(){
        let mut p=Phone::default();
        p.held=true;
        p.tick(true,true,60.);
        assert!(p.used>2.);
        p.held=false;
        p.spot=SPOTS.iter().position(|s|s.0==Object::BedCabinet).unwrap();
        p.tick(false,false,3.);
        assert_eq!(p.used,0.);
    }
    pub fn hit_box(&self)->(Vec3,Vec3) {
        let (obj,at)=SPOTS[self.spot];
        let half=if obj==Object::MediaUnit {vec3(0.099,0.026,0.059)} else {vec3(0.059,0.026,0.099)};
        (at,half)
    }

    pub fn tick(&mut self,open:bool,app:bool,dt:f32) {
        if !self.held && SPOTS[self.spot].0==Object::BedCabinet {
            self.used=(self.used-dt*1.5).max(0.);
        }else if open {
            self.used=(self.used+dt*if app {0.045}else{0.018}).min(100.);
        }
        if !open {self.armed=false;}
        self.focus=(self.focus+if open {dt/0.32} else {-dt/0.25}).clamp(0.,1.);
        self.turn=(self.turn+if open && app {dt/0.32} else {-dt/0.25}).clamp(0.,1.);
        if self.turn>0. && self.turn<1. {self.armed=false;}
        let zoom=if self.video.visible && !self.zoom {1.} else {0.};
        let dz=(dt/0.20).max(0.);
        self.zoom_ease147+=(zoom-self.zoom_ease147).clamp(-dz,dz);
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

    pub fn fov(&self,normal:f32,aspect:f32,bed:bool)->f32 {
        if self.focus==0. {return normal;}
        let zoom=if bed { 1.+0.42*self.turn*smooth(self.zoom_ease147) }
            else if self.video.visible && !self.zoom {1.+0.42*self.turn} else {1.};
        let end=2.*(zoom*view_height(aspect,self.turn)/(2.*DEPTH)).atan();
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

    pub(super) fn bed_phone147(&self)->bool {
        self.seat==Some(Object::Bed) && self.recline>0.70 && !self.invite
    }

    // The controls and the glass use the same projected bounds. At the two
    // interactive endpoints the display is parallel to the camera plane.
    pub(super) fn phone_panel147(&self,rect:Rect,landscape:bool)->Rect {
        if !self.bed_phone147(){return screen(rect,landscape);}
        let (model,_,_)=self.phone_pose();
        let aspect=rect.aspect_ratio().max(0.1);
        let normal=self.settings.fov_degrees.to_radians();
        let fov=self.phone.fov(normal,aspect,true);
        let inv=self.rotation().inverse();
        let project=|x,z| {
            let p=inv*(model.transform_point3(vec3(x,GLASS,z))-self.eye);
            let k=rect.height()/(2.*(fov*0.5).tan()*(-p.z).max(0.04));
            rect.center()+vec2(p.x,-p.y)*k
        };
        let a=project(-HEIGHT*0.5,-WIDTH*0.5);
        let b=project(HEIGHT*0.5,WIDTH*0.5);
        Rect::from_two_pos(a,b)
    }

    pub(super) fn phone_hud(&mut self,ui:&mut egui::Ui,rect:Rect) {
        if self.phone.focus<1. || (self.phone.turn>0. && self.phone.turn<1.) {return;}
        let landscape=self.phone.turn>=1.;
        let glass=self.phone_panel147(rect,landscape);
        if self.phone.video.visible {
            if landscape {
                let glass=if self.bed_phone147() || self.phone.zoom {glass} else {Rect::from_center_size(glass.center(),glass.size()/1.42)};
                self.phone.video.video_screen(ui,glass,&mut self.phone.zoom);
            }
            return;
        }
        if !landscape {
            let k=glass.width()/720.;
            let g=&mut self.kitchen.galley;
            let ru=super::russian();
            let at=|x,y|glass.min+vec2(x,y)*k;
            let painter=ui.painter().with_clip_rect(glass);
            let mint=Color32::from_rgb(167,235,201);
            let ink=Color32::from_rgb(23,39,43);
            let key=Rect::from_center_size(at(360.,650.),vec2(410.,108.)*k);
            let label=|x,y,t:&str,size,color|{painter.text(at(x,y),Align2::CENTER_CENTER,t,FontId::proportional(size*k),color);};
            if g.recipes{
                painter.rect_filled(glass,24.*k,ink);
                label(360.,97.,if ru{"Книга рецептов"}else{"Recipe book"},51.,Color32::from_rgb(255,244,219));
                let names=if ru{["Пицца","Суп","Завтрак","Напитки","Перекусы"]}else{["Pizza","Soup","Breakfast","Drinks","Snacks"]};
                for (i,name) in names.iter().enumerate(){
                    let (x,y,w)=if i<3{(144.+216.*i as f32,216.,206.)}else{(198.+324.*(i-3) as f32,324.,314.)};
                    let r=Rect::from_center_size(at(x,y),vec2(w,92.)*k);
                    if ui.interact(r,ui.id().with(("recipe",i)),egui::Sense::click()).clicked(){g.page=i;}
                    let active=g.page==i;
                    painter.rect_filled(r,25.*k,if active{mint}else{Color32::from_white_alpha(21)});
                    label(x,y,name,35.,if active{ink}else{Color32::WHITE});
                }
                if g.page==4{g.snacks.phone_book(ui,glass,ru,k);}else{
                let steps=if ru{[
                    ["Открой ящики под доской","Добавь любую начинку","Открой духовку и запекай","Достань и подай на стол"],
                    ["Возьми овощи в холодильнике","Промой и нарежь по желанию","Переложи в кастрюлю","Включи плиту или зови на помощь"],
                    ["Выбери яйца или блин","Блин переверни один раз","Готовое подай на тарелке","Ешь сразу или накрой стол"],
                    ["Кофемашина у холодильника","Эспрессо или латте","Выбери чай на верхней полке","Кипяток ускорит заваривание"]]}else{[
                    ["Open drawers below the board","Choose any toppings","Open oven and bake","Serve at the dining table"],
                    ["Get vegetables from the fridge","Rinse and slice if you like","Add to pot","Start hob or ask for help"],
                    ["Choose eggs or pancake","Flip pancake once","Plate breakfast","Eat now or set the table"],
                    ["Machine beside the fridge","Choose espresso or latte","Select tea on the top shelf","Hot water speeds up brewing"]]};
                for (j,t) in steps[g.page.min(3)].iter().enumerate(){
                    let y=458.+117.*j as f32;
                    let row=Rect::from_center_size(at(360.,y),vec2(648.,105.)*k);
                    painter.rect_filled(row,18.*k,Color32::from_white_alpha(14));
                    painter.circle_filled(at(86.,y),28.*k,mint);
                    label(86.,y,&(j+1).to_string(),32.,ink);
                    let galley=painter.layout(t.to_string(),FontId::proportional(33.*k),Color32::WHITE,533.*k);
                    painter.galley(at(132.,y)-vec2(0.,galley.size().y*0.5),galley,Color32::WHITE);
                }
                if g.page==0{
                    let names=if ru{["Томаты","Сыр","Базилик","Грибы"]}else{["Tomato","Cheese","Basil","Mushroom"]};
                    for (j,t) in names.iter().enumerate(){label(188.+342.*(j%2) as f32,956.+74.*(j/2) as f32,t,36.,if g.toppings&(1<<j)!=0{mint}else{Color32::from_gray(199)});}
                }
                }
                let back=Rect::from_center_size(at(360.,1165.),vec2(340.,104.)*k);
                painter.rect_filled(back,30.*k,mint);
                label(360.,1165.,if ru{"На главную"}else{"Home"},36.,ink);
                if ui.interact(back,ui.id().with("recipe-back"),egui::Sense::click()).clicked(){g.recipes=false;}
                return;
            }
            painter.rect_filled(key,36.*k,mint);
            label(360.,650.,if ru{"Рецепты"}else{"Recipes"},42.,ink);
            if ui.interact(key,ui.id().with("recipe-book"),egui::Sense::click()).clicked() && self.phone.armed{g.recipes=true;return;}
            let center=glass.min+vec2(510.,950.)*k;
            let hit=Rect::from_center_size(center+vec2(0.,30.*k),vec2(228.,223.)*k);
            let b=ui.interact(hit,ui.id().with("phone-youtube"),egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let p=ui.painter().with_clip_rect(glass);
            let side=if b.hovered(){154.}else{144.};
            p.rect_filled(Rect::from_center_size(center,vec2(side,side)*k),33.*k,Color32::WHITE);
            p.rect_filled(Rect::from_center_size(center,vec2(112.,78.)*k),19.*k,Color32::from_rgb(240,14,30));
            p.add(egui::Shape::convex_polygon(vec![center+vec2(-12.,-18.)*k,center+vec2(20.,0.)*k,center+vec2(-12.,18.)*k],Color32::WHITE,egui::Stroke::NONE));
            p.text(center+vec2(0.,113.)*k,Align2::CENTER_CENTER,"YouTube",FontId::proportional(34.*k),Color32::WHITE);
            if self.phone.armed && b.clicked(){self.phone.video.visible=true;self.phone.armed=false;return;}
            label(610.,95.,&format!("{:.0}%",100.-self.phone.used),29.,Color32::WHITE);
            let hour=self.effective_hour();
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
        let clear=taking || self.socket_commit109(obj,action);
        if clear && prev<mark && time>=mark {
            self.sound(if taking {"Grip"} else {"RemoteSetDown"},SPOTS[spot].1);
        }
        if clear && time>=end {
            self.phone.held=taking;
            self.phone.spot=spot;
            if !taking && obj==Object::BedCabinet {
                self.notice(format!("{} · {:.0}%",if super::russian(){"Зарядка"}else{"Charging"},100.-self.phone.used));
            }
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
        let bed=self.bed_phone147();
        let settled=if bed {(1.-(self.bed_goal-self.bed_turn).abs()).clamp(0.,1.)}else{1.};
        let moving=if bed {(PI*(self.bed_goal-self.bed_turn).abs().min(1.)).sin().max(0.)}else{0.};
        let covered=if bed {smooth(self.duvet)}else{0.};
        let cloth=if bed {(std::f32::consts::PI*self.duvet).sin().max(0.)}else{0.};
        let prone=if bed {smooth(((self.bed_turn.abs()-1.)).clamp(0.,1.))}else{0.};
        let breath=if bed {0.001*(self.clock*2.35).sin()*settled*(1.-focus)}else{0.002*(self.clock*2.35).sin()};
        let idle=vec3((0.159+0.043*moving)*side,
            -0.137+breath+0.068*moving+0.071*cloth+0.027*covered-0.043*prone,
            -0.395+0.039*prone-0.057*moving);
        let low=self.above_throw(self.clear_grip(self.eye+camera*idle));
        let high=self.eye-camera*Vec3::Z*(DEPTH+GLASS);
        let mut at=from.lerp(low,lift);
        at.y+=0.148*(PI*lift).sin()+(from.y-low.y).max(0.)*(lift-smooth(((lift-0.6)/0.4).clamp(0.,1.)));
        at=at.lerp(high,focus);
        let safe=self.body_space.grip(self.eye,at,0.095);
        // Correct the final blend too, not just the low endpoint.
        at=at.lerp(safe,smooth((lift*2.).min(1.))*if bed{1.}else{1.-focus});
        let portrait=Quat::from_rotation_x(1.09)*Quat::from_rotation_y(-0.17*side)
            *Quat::from_rotation_z((0.13+0.12*moving)*side);
        let raised=Quat::from_rotation_x(FRAC_PI_2)*Quat::from_rotation_y(FRAC_PI_2*side*smooth(phone.turn));
        let angle=flat.slerp(camera*portrait.slerp(raised,focus),lift);
        if bed {
            // Detour around the gripping edge during the wrist rotation.
            // The visual panel returns to its exact endpoint mapping.
            let arc=(PI*phone.turn).sin().max(0.)*focus;
            at+=camera*vec3(0.021*side,0.018,-0.044)*arc;
            // Conservative envelope for the mattress, pillow and lifted hem.
            // Sample the case corners and the wrist behind the case rather
            // than moving the wrist independently of the phone.
            let support=|q:Vec3|{
                let bed_weight=1.-smooth((((q.x+2.20).abs()-0.56)/0.20).clamp(0.,1.));
                let length=1.-smooth((((q.z-0.53).abs()-0.98)/0.20).clamp(0.,1.));
                let pillow=smooth(((q.z-0.99)/0.28).clamp(0.,1.));
                let quilt=covered*(1.-pillow)*0.15+0.033*cloth;
                0.18+bed_weight.max(0.)*length.max(0.)*(0.482+0.115*pillow+quilt)
            };
            let mut raise=0.0_f32;
            for x in [-0.059_f32,0.059] {
                for z in [-0.096_f32,0.096] {
                    let q=at+angle*vec3(x,-0.013,z);
                    raise=raise.max(support(q)+0.012-q.y);
                }
            }
            let wrist=at+angle*vec3(0.055*side,-0.016,0.103);
            raise=raise.max(support(wrist)+0.023-wrist.y);
            at.y+=raise*smooth((lift*3.).min(1.));
        }
        debug_assert!(at.is_finite() && angle.is_finite());
        (Mat4::from_rotation_translation(angle,at),grip,lift)
    }
}
