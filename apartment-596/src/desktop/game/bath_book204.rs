//! The original lower book has exactly one home/carry/bridge state.
use eframe::egui;
use super::{Action,Mat4,Object,Quat,Room,Vec3,vec3,smooth};
use std::f32::consts::{FRAC_PI_2,PI};
const BOOK:Object=Object::Book(0);
pub(super) const ON_BRIDGE:Vec3=vec3(5.967,0.668,5.529);
#[derive(Clone,Copy,PartialEq,Eq,Default)]
pub(super) enum Site { #[default] Home, Held, Bridge }
impl Room {
    pub(super) fn bridge_book_anchor239(&self)->Vec3 {ON_BRIDGE+self.bridge_offset239()}
    pub(super) fn book_held204(&self)->bool {self.book_204==Site::Held}
    pub(super) fn book_on_bridge204(&self)->bool {self.book_204==Site::Bridge}
    fn book_hands204(&self)->bool {
        (self.seat.is_none() || self.seat==Some(Object::Bath) && self.book_on_bridge204()) &&
            self.flight.is_none() && self.airtime==0. &&
            !self.busy_hand() && self.held_item().is_none() && !self.remote.held &&
            self.water.held.is_none() && self.kitchen.beverages.held.is_none()
    }
    pub(super) fn book_target204(&self,aim:Option<Object>,depth:f32)->Option<Object> {
        if !self.book_held204(){return None;}
        if self.seat.is_none() && matches!(aim,Some(Object::Door(0)|Object::Door(1))){return aim;}
        if aim==Some(Object::Bath) && (self.seat==Some(Object::Bath) || self.seat.is_none() && self.around_bath()){return aim;}
        if aim==Some(Object::BathBridge203) && self.book_bridge_ready204(){return aim;}
        if self.seat==Some(Object::Bath) && matches!(aim,None|Some(Object::Solid)){return Some(BOOK);}
        let delta=Self::book_at(0)-self.eye;
        let ray=self.rotation()*-Vec3::Z;
        let t=delta.dot(ray);
        if super::home::zone(self.eye)=="bedroom" && t>0.1 && t<self.settings.reach_m
            && delta.distance(t*ray)<0.14 && (aim.is_none() || depth+0.16>=t) {
            return Some(BOOK);
        }
        None
    }
    fn book_bridge_ready204(&self)->bool {
        self.bath_bridge203 && super::home::zone(self.eye)=="bathroom" &&
            self.eye.distance(self.bridge_book_anchor239())<self.settings.reach_m && self.flight.is_none()
    }
    pub(super) fn book_choices204(&self,obj:Object)->Vec<Action>{
        if self.motion.is_some(){return vec![];}
        if self.book_held204() {
            return match obj {
                Object::BathBridge203 if self.book_bridge_ready204()=>vec![Action::StoreGame],
                Object::Book(0) if self.seat==Some(Object::Bath)=>vec![Action::ReadBook],
                Object::Book(0) if super::home::zone(self.eye)=="bedroom" &&
                    self.eye.distance(Self::book_at(0))<self.settings.reach_m=>vec![Action::StoreGame],
                _=>vec![],
            };
        }
        if obj==BOOK {
            if !self.book_on_bridge204() && !self.book_hands204(){return vec![Action::ReadBook];}
            let at=if self.book_on_bridge204(){self.bridge_book_anchor239()}else{Self::book_at(0)};
            if self.eye.distance(at)<self.settings.reach_m && self.book_hands204() {
                return if self.book_on_bridge204(){vec![Action::PlaceGame]}else{vec![Action::ReadBook,Action::PlaceGame]};
            }
        }
        vec![]
    }
    pub(super) fn book_transform204(&self)->Mat4 {
        let trans=|s:Site|match s {
            Site::Home=>(Self::book_at(0),Quat::IDENTITY),
            Site::Held=>{
                let view=self.rotation();
                let examine=self.motion.as_ref().filter(|m|m.object==BOOK && m.action==Action::ReadBook)
                    .map_or(0.,|m|{let v=(m.time/m.duration).clamp(0.,1.);smooth((v/0.18).min(1.))*(1.-smooth(((v-0.75)/0.25).max(0.)))});
                let examine=if self.book_visible258(){1.}else{examine};
                let p=self.eye+view*vec3(0.205-0.082*examine,-0.245+0.073*examine,-0.375);
                (self.body_space.grip(self.eye,p,0.12),view*Quat::from_rotation_x(-0.23-0.27*examine)*Quat::from_rotation_y(0.20))
            },
            Site::Bridge=>(self.bridge_book_anchor239(),Quat::from_rotation_y(-FRAC_PI_2)*Quat::from_rotation_x(-FRAC_PI_2)),
        };
        let (from,a)=trans(self.book_204);
        if let Some(m)=self.motion.as_ref().filter(|m|m.object==BOOK && matches!(m.action,Action::PlaceGame|Action::StoreGame)){
            let (to,b)=trans(self.book_dest204);
            let k=smooth(((m.time-0.17)/(m.duration-0.34)).clamp(0.,1.));
            let p=from.lerp(to,k)+Vec3::Y*(0.08*(PI*k).sin());
            return Mat4::from_rotation_translation(a.slerp(b,k),p);
        }
        Mat4::from_rotation_translation(a,from)
    }
    pub(super) fn book_target_half204(&self)->(Vec3,Vec3){
        if self.book_on_bridge204(){(self.bridge_book_anchor239()-Vec3::Y*0.001,vec3(0.134,0.033,0.100))}
        else{(Self::book_at(0),vec3(0.106,0.132,0.059))}
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify(out:&std::path::Path){
    static ONCE:std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ONCE.get_or_init(||{
        let mut r=Room::default();r.eye=vec3(-2.06,1.63,0.90);
        let old=r.book_pose(1);
        assert!(r.book_choices204(BOOK).contains(&Action::ReadBook));
        assert!(r.book_choices204(BOOK).contains(&Action::PlaceGame));
        r.act(BOOK,super::actions::Step::plain(Action::PlaceGame),r.settings.gesture);
        for _ in 0..165{r.tick(0.016);}
        assert!(r.book_held204());
        r.eye=vec3(5.41,1.43,5.55);r.bath_bridge203=true;
        assert!(r.book_choices204(Object::BathBridge203).contains(&Action::StoreGame));
        r.act(Object::BathBridge203,super::actions::Step::plain(Action::StoreGame),r.settings.gesture);
        for _ in 0..26{r.tick(0.016);}
        assert!(r.motion.is_some() && r.consume_bath_cancel216(true,false));
        for _ in 0..75{r.tick(0.016);}
        assert!(r.motion.is_none() && r.book_held204() && !r.book_on_bridge204());
        r.act(Object::BathBridge203,super::actions::Step::plain(Action::StoreGame),r.settings.gesture);
        for _ in 0..165{r.tick(0.016);}
        assert!(r.book_on_bridge204() && r.book_pose(0).w_axis.truncate().distance(ON_BRIDGE)<0.0001);
        assert!(!r.bridge_choices203().contains(&Action::Close));
        r.eye=vec3(2.05,1.48,5.45);
        assert!(r.book_on_bridge204());r.eye=vec3(5.41,1.43,5.55);
        r.act(BOOK,super::actions::Step::plain(Action::PlaceGame),r.settings.gesture);
        for _ in 0..165{r.tick(0.016);}
        assert!(r.book_held204());r.eye=vec3(-2.06,1.63,0.90);
        r.act(BOOK,super::actions::Step::plain(Action::StoreGame),r.settings.gesture);
        for _ in 0..165{r.tick(0.016);}
        assert!(!r.book_held204() && !r.book_on_bridge204() && r.book_pose(1)==old);
        std::fs::write(out.join("bath-book204.txt"),"BATH_BOOK204_OK original Book0, pickup / place / leave-return / pick up / original shelf, loaded tray cannot stow, Book1 unchanged, Esc reverses transfer into held state\n").unwrap();
    });
}

#[cfg(feature="room-dev")]
pub(super) fn verify_bath_final49_ritual(out:&std::path::Path){
    use super::placement::Surface;
    let mut r=Room::default();
    r.has_resident=false;r.bath_bridge203=true;r.seat=Some(Object::Bath);r.water.soak=1.;
    r.standing=vec3(5.37,1.58,5.79);
    r.eye=r.soak_eye();
    let book=r.bridge_book_anchor239();
    r.book_204=Site::Bridge;
    assert!((r.eye-book).length()<r.settings.reach_m && r.book_choices204(BOOK)==vec![Action::PlaceGame]);
    let look=|r:&mut Room,at:Vec3|{
        let ray=(at-r.eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
    };
    look(&mut r,book);
    assert!(r.target()==Some(BOOK));
    r.act(BOOK,super::actions::Step::plain(Action::PlaceGame),r.settings.gesture);
    for _ in 0..155{r.tick(0.016);}
    assert!(r.book_held204());
    r.act(Object::Bath,super::actions::Step::plain(Action::Stand),r.settings.gesture);
    assert!(r.motion.as_ref().is_some_and(|m|m.action==Action::Stand || m.action==Action::SitRim));
    for _ in 0..400{r.tick(0.016);}
    assert!(r.seat.is_none() && r.book_held204(),"stand may not take the book");
    r.seat=Some(Object::Bath);r.water.soak=1.;r.eye=r.soak_eye();
    assert!(r.consume_bath_cancel216(true,false));
    for _ in 0..400{r.tick(0.016);}
    assert!(r.seat.is_none() && r.book_held204(),"Escape may not take the book");
    // Independent mug route: the previous route still owns its book.
    let mut r=Room::default();
    r.has_resident=false;
    r.eye=vec3(5.37,1.58,5.79);r.standing=r.eye;
    r.drink.held=true;r.drink.level=0.4;
    assert!(r.available(Object::Bath).contains(&Action::Soak));
    r.act(Object::Bath,super::actions::Step::plain(Action::Soak),r.settings.gesture);
    for _ in 0..400{r.tick(0.016);}
    assert!(r.seat==Some(Object::Bath) && r.water.soak>=0.99 && r.drink.held);
    assert!(r.available(Object::Bath).contains(&Action::Open));
    r.act(Object::Bath,super::actions::Step::plain(Action::Open),r.settings.gesture);
    assert!(r.bath_bridge203,"seated tray must deploy after ingress, not across the entering body");
    let deck=r.bridge_anchor239();look(&mut r,deck);
    assert!(r.can_place(Object::BathBridge203));
    r.act(Object::BathBridge203,super::actions::Step::plain(Action::SetCup),r.settings.gesture);
    for _ in 0..100{r.tick(0.016);}
    assert!(!r.drink.held && r.drink.place==Surface::BathBridge203);
    let mug=r.cup();look(&mut r,mug);
    assert!(r.target()==Some(Object::Mug) && r.cup_actions()==vec![Action::TakeCup]);
    r.act(Object::Mug,super::actions::Step::plain(Action::TakeCup),r.settings.gesture);
    assert!(r.motion.as_ref().is_some_and(|m|m.action==Action::TakeCup),"mug action dispatch refused");
    for _ in 0..240{r.tick(0.016);}
    assert!(r.drink.held,"mug ownership did not commit");
    assert!(r.cup_actions()==vec![Action::Drink],"mug sip unavailable: level={} ready={} still_seated={}",r.drink.level,r.can_sip(),r.seat==Some(Object::Bath));
    assert!(r.target()==Some(Object::Mug));
    r.act(Object::Mug,super::actions::Step::plain(Action::Drink),r.settings.gesture);
    for _ in 0..180{r.tick(0.016);}
    assert!((r.drink.level-0.2).abs()<0.002 && r.drink.held,"sip must use only one cup and reduce its contents");
    assert!(r.consume_bath_cancel216(true,false));for _ in 0..400{r.tick(0.016);}
    assert!(r.seat.is_none() && r.drink.held,"exit may not take the mug");
    std::fs::write(out.join("bath-final49-ritual.txt"),"PASS: seated real book and mug rays, single item ownership, straight native exits with either item.").unwrap();
}

// This file owns the only reader and bookmark for the already-authored Book0.
impl Room {
    pub(super) fn book_visible258(&self)->bool{
        self.book_read258 && self.book_held204() && self.seat==Some(Object::Bath)
            && self.motion.is_none() && self.wheel.is_none()
    }
    pub(super) fn book_input258(&mut self,ctx:&egui::Context,live:bool)->bool{
        use egui::{Key,Modifiers};
        if !self.book_visible258(){self.book_read258=false;return false;}
        if !live{return true;}
        if ctx.input(|i|i.key_pressed(Key::Space)){
            // The exiting key still belongs to the original bath controller.
            self.book_read258=false;return false;
        }
        ctx.input_mut(|i|{
            let exit=i.consume_key(Modifiers::NONE,Key::Escape) || i.consume_key(Modifiers::NONE,Key::E);
            if exit{self.book_read258=false;}
            else if i.consume_key(Modifiers::NONE,Key::ArrowRight) || i.consume_key(Modifiers::NONE,Key::D) {
                self.book_spread258=(self.book_spread258+1).min(2);
            }else if i.consume_key(Modifiers::NONE,Key::ArrowLeft) || i.consume_key(Modifiers::NONE,Key::A) {
                self.book_spread258=self.book_spread258.saturating_sub(1);
            }
        });
        // Consume this interaction frame even if it just closed, to avoid
        // forwarding the same E/Escape to the object below the reader.
        true
    }
    pub(super) fn book_ui258(&self,p:&egui::Painter,rect:egui::Rect){
        use egui::{Align2,Color32,FontId,Rect,Stroke,vec2};
        let ru=super::russian();
        let width=(rect.width()-24.).clamp(100.,520.);
        let height=(rect.height()-56.).clamp(100.,237.);
        let desk=Rect::from_center_size(rect.center(),vec2(width,height));
        let leaf=width*0.5;
        let ink=Color32::from_rgb(63,53,43);
        let small=Color32::from_rgb(101,79,61);
        p.rect_filled(desk.expand(6.),8.,Color32::from_rgb(59,82,80));
        for (i,tone) in [Color32::from_rgb(242,232,206),Color32::from_rgb(237,225,195)].into_iter().enumerate(){
            let x=desk.left()+leaf*i as f32;
            p.rect_filled(Rect::from_min_size(egui::pos2(x,desk.top()),vec2(leaf,height)),3.,tone);
        }
        p.line_segment([desk.center_top(),desk.center_bottom()],Stroke::new(2.,Color32::from_rgb(168,150,118)));
        let heads=[("Маяк","The lighthouse"),("Пирс","The pier"),("Окно","The window")];
        let body=[
            [("К вечеру ветер стих. На берегу остался запах соли и мокрых досок.","By evening the wind faded. The shore smelled of salt and wet boards."),
             ("В стекле маяка дрожал огонёк. Издали он казался тёплым квадратом в холодном небе.","A lamp trembled in the glass. Far away, it was a warm square in the cold sky.")],
            [("С пирса вернулась последняя лодка. Старые канаты потемнели от брызг.","The last boat returned to the pier. Spray darkened the old ropes."),
             ("На лестнице лежала одна ракушка. Кто-то оставил её там вместо записки.","A shell lay on the stair. Someone had left it in place of a note.")],
            [("Дома было тихо. На подоконнике остывала кружка, а в саду шумел дождь.","The house was quiet. A mug cooled on the sill, and rain rustled in the garden."),
             ("Утром море снова будет видно. На сегодня хватит света из окна.","The sea would be visible again in the morning. For tonight, the light in the window was enough.")],
        ];
        let j=usize::from(self.book_spread258.min(2));
        let body_size=(leaf*0.088).clamp(9.,17.);
        let line_height=(height*0.17).clamp(16.,37.);
        for i in 0..2 {
            let x=desk.left()+i as f32*leaf+(leaf*0.085).max(6.);
            if i==0{
                let (r,e)=heads[j];
                p.text(egui::pos2(x,desk.top()+10.),Align2::LEFT_TOP,if ru{r}else{e},FontId::proportional(body_size+2.),ink);
            }
            let (r,e)=body[j][i];
            let galley=p.layout((if ru{r}else{e}).into(),FontId::proportional(body_size),ink,(leaf-2.*(leaf*0.085).max(6.)).max(28.));
            p.with_clip_rect(desk.shrink2(vec2(2.,8.))).galley(egui::pos2(x,desk.top()+line_height+10.),galley,ink);
            p.text(egui::pos2(x,desk.bottom()-6.),Align2::LEFT_BOTTOM,(j*2+i+1).to_string(),FontId::monospace(11.),small);
        }
        let footer=if ru{"← →  Листать    E / Esc  Закрыть"}else{"← →  Turn page    E / Esc  Close"};
        p.text(desk.center_bottom()+vec2(0.,15.),Align2::CENTER_TOP,footer,FontId::proportional((width*0.026).clamp(9.,14.)),Color32::from_rgb(236,224,198));
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify_book258(out:&std::path::Path){
    let mut r=Room::default();r.seat=Some(Object::Bath);r.book_204=Site::Held;
    r.act(BOOK,super::actions::Step::plain(Action::ReadBook),r.settings.gesture);
    assert!(r.book_visible258());
    let key=|r:&mut Room,k|{
        let c=egui::Context::default();let mods=egui::Modifiers::NONE;
        let events=vec![egui::Event::Key{key:k,physical_key:Some(k),pressed:true,repeat:false,modifiers:mods}];
        let _=c.run(egui::RawInput{events,modifiers:mods,..Default::default()},|ctx|{r.book_input258(ctx,true);});
    };
    key(&mut r,egui::Key::ArrowRight);key(&mut r,egui::Key::ArrowRight);
    assert_eq!(r.book_spread258,2);
    key(&mut r,egui::Key::Escape);assert!(!r.book_visible258() && r.book_held204());
    let mut fresh=Room::default();
    let stored=serde_json::to_vec(&r.bath_comfort2()).unwrap();
    fresh.load_bath_comfort2(serde_json::from_slice(&stored).unwrap());
    assert!(!fresh.book_visible258() && !fresh.book_held204());
    fresh.book_204=Site::Held;fresh.seat=Some(Object::Bath);
    fresh.act(BOOK,super::actions::Step::plain(Action::ReadBook),fresh.settings.gesture);
    assert!(fresh.book_visible258() && fresh.book_spread258==2);
    std::fs::write(out.join("bath-book258.txt"),"PASS: Book0 opens three actual reader spreads, egui page keys update only its bookmark; profile restore does not spawn, open, or take a book.").unwrap();
}
