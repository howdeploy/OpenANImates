pub(super) mod audio;
mod lounge;
mod dining;
mod furniture;
mod seating;
mod home;
mod rest;
mod bath;
pub(in crate::ui) mod interactions;
mod decor;
mod tv;
mod chess;
mod drink;
mod placement;
mod portable;
mod kit;
mod lighting;
mod music;
mod render;
mod interior;
mod wheel;
#[cfg(windows)]
mod desktop_buttons;
mod radial;
#[cfg(all(windows,feature="vr"))]
#[path="../../vr/mod.rs"]
mod vr;
mod screens;
mod openani_os;
mod phone;
mod walk;
mod navigation;
mod carry;
mod touch;
mod control;
mod actions;
mod apartment;
#[cfg(windows)]
mod leisure;
mod companion;
mod settings;
#[cfg(feature = "room-dev")]
mod reload;

use super::{listening, scene::Model};
use eframe::egui::{self, Key, ViewportCommand as Cmd};
use glam::{vec3, Mat4, Quat, Vec3};

const DESK: Vec3 = vec3(0., 0.736, -2.47);
const DRAWER_TRAVEL: f32 = 0.365;
const BED: Vec3 = vec3(furniture::BED_FRAME.x, 0.28, furniture::BED_FRAME.z);
const CLOSET: Vec3 = vec3(2.54, 1.14, 1.67);
const WINDOW: Vec3 = vec3(-2.86, 1.62, -1.6);
const LAMP: Vec3 = vec3(-0.91, 1., -2.39);
const WALL_SWITCH: Vec3 = vec3(0.835, 1.175, 2.904);
const CHAIR: Vec3 = vec3(0., 0.61, -1.65);
const PILLOW_HIPS: Vec3 = vec3(BED.x-0.30, 0., BED.z+0.097);
const COMPANION_HIPS: Vec3 = vec3(BED.x+0.297, 0., PILLOW_HIPS.z);
const FOOT_SEAT: Vec3 = vec3(PILLOW_HIPS.x, 0., BED.z-0.95);
const FLOOR_PLANT: Vec3 = vec3(-2.073, 0.38, -2.351);
const BAGS: [Vec3;2] = [vec3(2.244,0.,-2.222),vec3(2.210,0.,-0.045)];
const TABLE: Vec3 = vec3(2.225,0.476,-1.105);
const SPEAKER: Vec3 = vec3(-1.088,0.886,-2.747);
const TOWER: Vec3 = vec3(-0.503,0.275,-2.389);
const POWER_BUTTON: Vec3 = vec3(TOWER.x-0.063,0.496,-2.123);

#[derive(Clone, Copy, PartialEq)]
enum Object {
    Chair, Mug, Curtain, Lamp, CeilingSwitch, Closet, Bed, Drawer(usize), Monitor(usize), Resident, Solid,
    Window(usize), Beanbag(usize), Desk, CoffeeTable, Game(usize), Book(usize), Speaker, Kit(usize), Cigarette, Tower,
    BedCabinet, Remote, Phone, MediaUnit,
    Door(usize), Light(usize), Entrance, Sofa, Kitchen, DiningTable, DiningChair(usize), Workbench, Television, Console,
    Bath, Toilet, HallCurtain,
}

#[derive(Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    #[serde(skip)] Scene(interactions::Command),
    Sit, Stand, Pull, Push, ScootIn, ScootOut, Drink, Move, Open, Close, On, Off, Rest, Lie, LieAlone, Wait,
    TakeCup, SetCup, PourTea, PourCoffee, CancelPour, SwitchMusic, PlaceGame, StoreGame, ReadBook,
    TakeKit, StowKit, TakeStick, Ignite, Inhale, Snuff,
    TakeRemote, SetRemote,
    #[serde(skip)] TakePhone, #[serde(skip)] SetPhone,
    #[serde(skip)] Unfold, #[serde(skip)] Fold, #[serde(skip)] PlayChess, #[serde(skip)] NewChess,
    #[serde(skip)] Shoulder, #[serde(skip)] Cradle, #[serde(skip)] PutDown,
    #[serde(skip)] PutToBed, #[serde(skip)] AskUp,
    #[serde(skip)] Mirror, #[serde(skip)] Stop, #[serde(skip)] Browse, #[serde(skip)] Control,
    #[serde(skip)] OpenAniOs,
    #[serde(skip)] WatchTv, #[serde(skip)] Decorate, #[serde(skip)] Inspect,
    #[serde(skip)] BlanketLap, #[serde(skip)] BlanketShoulders, #[serde(skip)] BlanketTent,
    #[serde(skip)] Uncover, #[serde(skip)] SwapThrow,
    #[serde(skip)] CoverGuest, #[serde(skip)] UncoverGuest,
    #[serde(skip)] Beside, #[serde(skip)] OnShoulder, #[serde(skip)] AtFeet,
    #[serde(skip)] SitRim, #[serde(skip)] Soak, #[serde(skip)] InviteBath,
    #[serde(skip)] FaceBath, #[serde(skip)] FrontBath,
    #[serde(skip)] ShowDucks, #[serde(skip)] HideDucks,
    #[serde(skip)] TakeDuck(usize), #[serde(skip)] TossDuck(usize),
}

#[derive(Clone,Copy,PartialEq,Default)]
enum HandSide {
    Left,
    #[default]
    Right,
}

impl HandSide {
    fn opposite(self) -> Self { if self==Self::Left { Self::Right } else { Self::Left } }
    fn sign(self) -> f32 { if self==Self::Left { -1. } else { 1. } }
    fn mirror(self) -> Mat4 { Mat4::from_scale(vec3(self.sign(),1.,1.)) }
}

struct Motion {
    action: Action,
    object: Object,
    hand: HandSide,
    time: f32,
    duration: f32,
    speed: f32,
    gesture: settings::Gesture,
    sounds: Option<Vec<(f32, String)>>,
    start: Vec3,
    angles: [f32;2],
}

impl Action {
    fn label(self) -> &'static str {
        use Action::*;
        let (ru, en) = match self {
            Scene(_) => ("Сцены","Scenes"),
            Sit => ("Сесть", "Sit"), Stand => ("Встать", "Stand"),
            Pull => ("Выдвинуть", "Pull out"), Push => ("Задвинуть", "Push in"),
            ScootIn => ("К столу", "Roll in"), ScootOut => ("Отодвинуться", "Roll back"),
            Drink => ("Отпить", "Sip"), Move => ("Подвинуть", "Move"),
            TakeCup => ("Взять кружку","Take mug"), SetCup => ("Поставить кружку","Set down mug"),
            PourTea => ("Попросить чай","Ask for tea"), PourCoffee => ("Попросить кофе","Ask for coffee"),
            CancelPour => ("Отменить заказ","Cancel order"),
            SwitchMusic => ("Музыка","Music"), PlaceGame => ("На столик","Set on table"),
            StoreGame => ("На полку","Put back"), ReadBook => ("Рассмотреть","Examine"),
            Unfold => ("Раскрыть доску","Unfold board"), Fold => ("Сложить доску","Fold board"),
            PlayChess => ("Играть","Play"), NewChess => ("Новая партия","New game"),
            TakeKit => ("На стол","Take out"), StowKit => ("Убрать в ящик","Put away"),
            TakeStick => ("Достать сигарету","Take one"), Ignite => ("Прикурить","Light"),
            Inhale => ("Затяжка","Take a drag"), Snuff => ("Затушить","Put out"),
            TakeRemote => ("Взять пульт","Pick up remote"), SetRemote => ("Положить пульт","Put down remote"),
            TakePhone => ("Взять смартфон","Pick up phone"), SetPhone => ("Положить смартфон","Put down phone"),
            Open => ("Открыть", "Open"), Close => ("Закрыть", "Close"),
            On => ("Включить", "Turn on"), Off => ("Выключить", "Turn off"),
            Rest => ("Присесть", "Sit down"),
            Lie | FrontBath => ("Лечь вдвоём", "Lie down together"),
            LieAlone => ("Лечь одному", "Lie down alone"),
            AskUp => ("Попросить встать", "Ask to get up"),
            Wait => ("Подождать", "Wait"),
            Shoulder => ("На плечо", "Over shoulder"),
            Cradle => ("На руки", "Bridal carry"),
            PutDown => ("Поставить на пол", "Put down"),
            PutToBed => ("Уложить на кровать", "Lay on the bed"),
            OpenAniOs => ("Курсор · OpenANI OS", "OpenANI OS cursor"),
            Mirror => ("Трансляция с ПК", "Mirror display"),
            Stop => ("Отключить", "Disconnect"),
            Browse => ("Курсор", "Cursor"),
            Control => ("Управлять ПК (альфа)", "Control PC (alpha)"),
            WatchTv => ("Телевизор","Television"), Decorate => ("Оформить дом","Decorate"),
            Inspect => ("Осмотреть","Inspect"),
            BlanketLap => ("Укрыть ноги","Cover legs"), BlanketShoulders => ("До плеч","To shoulders"),
            BlanketTent => ("Домик","Cocoon"), Uncover => ("Снять плед","Uncover"),
            SwapThrow => ("Другой плед","Switch blanket"),
            CoverGuest => ("Укрыть компаньона","Cover companion"),
            UncoverGuest => ("Раскрыть компаньона","Uncover companion"),
            Beside => ("Сесть рядом","Sit beside me"),
            OnShoulder => ("Голова на плече","Head on shoulder"),
            AtFeet => ("Лечь в ногах","Lie at my feet"),
            SitRim => ("Сесть на край","Sit on rim"),
            Soak => ("Лечь в пену","Take a bubble bath"),
            InviteBath => ("Позвать в ванну","Invite to bathe"),
            FaceBath => ("Вдвоём напротив","Face each other"),
            ShowDucks => ("Добавить уточек","Add ducks"),
            HideDucks => ("Убрать уточек","Remove ducks"),
            TakeDuck(0) => ("Взять утку","Pick up duck"),
            TakeDuck(_) => ("Взять утёнка","Pick up duckling"),
            TossDuck(_) => ("Бросить в ванну","Toss into tub"),
        };
        if russian() { ru } else { en }
    }
}

fn russian() -> bool { super::i18n::language() == crate::profile::UiLanguage::Ru }

pub(super) struct RoomView {
    rect: egui::Rect,
    view_eye: Vec3,
    matrix: Mat4,
    visible: bool,
    pub(super) animate: bool,
    pub(super) allow_skinning: bool,
    active: bool,
    tv_input: bool,
    overlay: bool,
    panel: bool,
    menu: bool,
}

pub(super) struct Room {
    settings: settings::Settings,
    scripts: Vec<actions::Script>,
    interactions: interactions::Controller,
    steps: std::collections::VecDeque<actions::Step>,
    resident: walk::Resident,
    apartment: apartment::Life,
    senses: companion::Senses,
    home: home::Home,
    water: bath::Water,
    decor: decor::Decor,
    tv: tv::Tv,
    carry: Option<carry::Carry>,
    can_lift: bool,
    can_serve: bool,
    hand: Option<touch::Hand>,
    hammer: Option<(Vec3, f32, f32)>,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    seat: Option<Object>,
    standing: Vec3,
    footfall: f32,
    airtime: f32,
    jump_book: Option<usize>,
    step_side: f32,
    hips: Vec3,
    sitting: f32,
    recline: f32,
    invite: bool,
    on_bed: bool,
    wheel: Option<Object>,
    captured: bool,
    #[cfg(windows)]
    native_buttons: Option<[bool;2]>,
    pulled: bool,
    chair: f32,
    dining: [f32;2],
    closed: bool,
    curtain: f32,
    sash: f32,
    latch: f32,
    clock: f32,
    game_box: Option<usize>,
    chess: chess::Chess,
    drink: drink::Mug,
    kit: kit::Kit,
    body_space: placement::BodySpace,
    remote: lighting::Remote,
    phone: phone::Phone,
    speaker: music::Speaker,
    closet_open: bool,
    slide: f32,
    drawers: [f32;3],
    lamp: bool,
    task_lamp: lighting::TaskLamp,
    ceiling: bool,
    moved: bool,
    mug: f32,
    motion: Option<Motion>,
    stand_requested: bool,
    selection: wheel::Selection,
    displays: screens::Displays,
    pointer: control::Mode,
    audio: Option<audio::Audio>,
    foley: touch::Foley,
    renderer: render::Renderer,
    #[cfg(all(windows,feature="vr"))]
    vr: vr::Vr,
    #[cfg(windows)]
    leisure: leisure::Leisure,
    #[cfg(feature = "room-dev")]
    reload: reload::Watcher,
    menu_cursor: Option<egui::Pos2>,
    previous_pointer: Option<egui::Pos2>,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            settings: settings::Settings::initial(),
            scripts: actions::initial(),
            steps: Default::default(),
            resident: Default::default(),
            interactions: Default::default(),
            apartment: Default::default(),
            senses: Default::default(),
            home: Default::default(), decor: Default::default(), tv: Default::default(),
            water:Default::default(),
            carry: None, can_lift: false, can_serve:false,
            hand: None,
            hammer: None,
            eye: vec3(0.12, 1.58, 1.24), yaw: 0., pitch: -0.21,
            seat: None, standing: Vec3::ZERO, wheel: None, captured: false,
            #[cfg(windows)] native_buttons: None,
            footfall: 0.61, step_side: 1., airtime: 0., jump_book:None,
            hips: Vec3::ZERO, sitting: 0., recline: 0., invite: false, on_bed: false, drawers: [0.;3],
            pulled: false, chair: 0., dining:[0.;2], closed: false, curtain: 0.,
            sash: 0., latch: 0., clock: 0., game_box: None,
            chess: Default::default(),
            drink: Default::default(), kit: Default::default(), speaker: Default::default(),
            body_space:Default::default(),
            remote: Default::default(),
            phone: Default::default(),
            closet_open: false, slide: 0., lamp: false, ceiling: false, moved: false, mug: 0.,
            task_lamp: Default::default(),
            motion: None, stand_requested: false, selection: Default::default(),
            pointer: Default::default(),
            #[cfg(feature = "room-dev")]
            reload: Default::default(),
            displays: Default::default(), audio: None, foley:Default::default(),
            renderer: Default::default(), menu_cursor: None, previous_pointer: None,
            #[cfg(all(windows,feature="vr"))]
            vr: Default::default(),
            #[cfg(windows)]
            leisure: Default::default(),
        }
    }
}

impl Room {
    pub(super) fn vr_active(&self)->bool {
        #[cfg(all(windows,feature="vr"))]
        {self.vr.active()}
        #[cfg(not(all(windows,feature="vr")))]
        {false}
    }

    fn jump_height(&self) -> f32 {
        (self.airtime*(2.85-4.905*self.airtime)).max(0.)
    }

    fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }

    fn chair_pos(&self) -> Vec3 { CHAIR + Vec3::Z * (0.5 * self.chair) }
    fn chair_hips(&self) -> Vec3 { vec3(0.,0.,self.chair_pos().z+0.035) }

    fn body_pose(&self) -> Mat4 {
        if self.at_fixture(Object::Bath) {
            return Mat4::from_rotation_translation(Quat::from_rotation_y(self.seat_yaw()),self.tub_pivot());
        }
        let sofa=self.on_sofa();
        let swing = smooth(((self.recline-0.22)/0.57).clamp(0.,1.));
        let yaw = self.seat_yaw()*(1.-swing);
        let shift=smooth(((self.recline-0.16)/0.67).clamp(0.,1.));
        let target=if sofa { rest::SOFA_HIPS } else { PILLOW_HIPS };
        let mut pivot=self.hips.lerp(target,shift)+Vec3::Y*(0.024*(std::f32::consts::PI*shift).sin());
        if sofa {
            // Move away from the armrest before turning lengthwise.
            pivot.z=self.hips.z+(target.z-self.hips.z)*smooth((self.recline/0.49).min(1.));
        }
        Mat4::from_rotation_translation(Quat::from_rotation_y(yaw),pivot)
    }

    fn bed_eye(&self) -> Vec3 {
        let tilt = smooth(((self.recline-0.44)/0.56).clamp(0.,1.))*1.48
            -0.115*lean_pulse((self.recline/0.58).min(1.));
        let (height,offset)=if self.on_sofa() {(seating::SOFA_HIP,seating::SOFA_EYE)}
            else {(0.72,vec3(0.,0.624,-0.092))};
        self.body_pose().transform_point3(Vec3::Y*height+Quat::from_rotation_x(tilt)*offset)
    }
    fn drawer(&self, i: usize) -> Vec3 {
        vec3(-0.863,0.355+i as f32*0.134,-2.097+self.drawers[i])
    }

    fn bed_access(&self) -> bool {
        // The aisle is on the +X side. Keep the whole lap off the pillow and footboard.
        let delta=self.eye-BED;
        self.seat.is_none() && (0.86..=1.44).contains(&delta.x)
            && (-0.86..=0.40).contains(&delta.z)
            && self.yaw.sin()>0.52
    }

    fn foot_seat(&self) -> bool { self.on_bed && self.hips.x<BED.x }

    // Walk around the end of an occupied bed before sitting on the wall half.
    // Use this same path in reverse on the way out.
    fn bed_approach(&self, u:f32) -> Vec3 {
        let corner=vec3(BED.x+1.036,1.58,BED.z-1.568);
        let foot=vec3(PILLOW_HIPS.x+0.095,1.58,corner.z);
        let split=self.standing.distance(corner)/(self.standing.distance(corner)+corner.distance(foot));
        if u<split { self.standing.lerp(corner,smooth(u/split)) }
        else { corner.lerp(foot,smooth((u-split)/(1.-split))) }
    }


    // The same volumes govern walking and the first visible object under the reticle.
    fn volumes(&self) -> impl Iterator<Item=(Object,Vec3,Vec3)> + '_ {
        use Object::*;
        let drawer = |i| (Drawer(i), self.drawer(i)-Vec3::Z*0.276, vec3(0.199,0.062,0.337));
        let drape = 0.58*(0.22+0.78*self.curtain);
        [
            (Monitor(0), vec3(-0.42,1.225,-2.63),vec3(0.41,0.24,0.035)),
            (Monitor(1), vec3(0.42,1.225,-2.63),vec3(0.41,0.24,0.035)),
            (Mug, self.drink.place.cup(self.mug), vec3(0.105,0.078,0.09)),
            (Lamp, vec3(-0.91,0.804,-2.39), vec3(0.128,0.034,0.124)),
            (CeilingSwitch, WALL_SWITCH, vec3(0.105,0.135,0.035)),
            (Curtain, vec3(-2.732,1.69,-2.75+drape), vec3(0.118,0.99,drape)),
            (Curtain, vec3(-2.732,1.69,-0.45-drape), vec3(0.118,0.99,drape)),
            (Window(0),self.window_panel(0),vec3(0.027,0.84,0.498)),
            (Window(1),self.window_panel(1),vec3(0.027,0.84,0.498)),
            (Speaker, SPEAKER,vec3(0.112,0.106,0.112)),
            (Tower, TOWER,vec3(0.132,0.275,0.266)),
            (Solid, FLOOR_PLANT, vec3(0.227,0.38,0.227)),
            (Solid, vec3(-0.863,0.489,-2.45), vec3(0.211,0.21,0.325)),
            drawer(0), drawer(1), drawer(2),
            self.resident.volume(self.interactions.frame.as_deref()),
        ].into_iter().chain(furniture::SLOTS.iter().map(move |slot|slot.volume(self)))
            .chain(self.home.volumes())
    }

    fn aim(&self, include_resident: bool) -> (Option<Object>,f32) {
        let (origin,ray)=(self.eye,self.rotation() * -Vec3::Z);
        #[cfg(all(windows,feature="vr"))]
        let (origin,ray)=self.vr.ray().unwrap_or((origin,ray));
        self.aim_from(include_resident,origin,ray)
    }

    fn aim_from(&self,include_resident:bool,origin:Vec3,ray:Vec3)->(Option<Object>,f32) {
        self.aim_with_limit(include_resident,origin,ray,self.settings.reach_m)
    }

    fn aim_with_limit(&self,include_resident:bool,origin:Vec3,ray:Vec3,mut nearest:f32)->(Option<Object>,f32) {
        let mut hit = None;
        let mut probe = |obj,center:Vec3,half:Vec3| {
            #[cfg(all(windows,feature="vr"))]
            if self.vr_displaced(obj){return;}
            let a = (center - half - origin) / ray;
            let b = (center + half - origin) / ray;
            let t = a.min(b).max_element().max(0.);
            if t < nearest && t <= a.max(b).min_element() {
                nearest = t;
                hit = Some(obj);
            }
        };
        for (obj, center, half) in self.volumes() {
            if Some(obj)==self.seat || (!include_resident && obj==Object::Resident)
                || (obj==Object::Mug && self.drink.held) { continue; }
            // The open drawer is hollow. Its front still occludes the contents from below.
            if let Object::Drawer(i)=obj {
                probe(obj,self.drawer(i),vec3(0.199,0.062,0.027));
            } else if let Object::DiningChair(i)=obj {
                // Leave the opening above the cushion clear for the table.
                let back=dining::back(i);
                probe(obj,center-Vec3::Y*0.205,vec3(0.241,0.245,0.237));
                probe(obj,center+back*0.171+Vec3::Y*0.334,vec3(0.271,0.116,0.098));
                probe(obj,center+back*0.205+Vec3::Y*0.136,vec3(0.078,0.11,0.038));
                for side in [-1.,1.] {
                    probe(obj,center+vec3(0.226*side,0.159,0.)+back*0.12,vec3(0.042,0.132,0.068));
                }
            } else if let Object::Beanbag(i)=obj {
                let back=Self::bag_back(i);
                probe(obj,center-Vec3::Y*0.06,vec3(0.611,0.22,0.58));
                probe(obj,BAGS[i]+back*0.23+Vec3::Y*0.604,vec3(0.427,0.214,0.319));
                probe(obj,BAGS[i]+back*0.345+Vec3::Y*0.934,vec3(0.246,0.166,0.161));
            } else { probe(obj,center,half); }
        }
        // The last few cm of a retracted leaf are a small target. Extend the
        // selectable area to its jamb, without blocking the actual passage.
        for i in 0..2 {
            if self.home.open[i] {
                let half=if i==0 { vec3(0.14,0.94,0.075) } else { vec3(0.075,0.94,0.14) };
                probe(Object::Door(i),self.home.handle(i,self.eye),half);
            }
        }
        // Leave the opening between the base and shade available to the speaker.
        let shade=self.task_lamp.shade();
        probe(Object::Lamp,shade.transform_point3(Vec3::Y*0.033),vec3(0.149,0.115,0.149));
        let arm=self.task_lamp.arm();
        let elbow=arm.transform_point3(lighting::ELBOW);
        for (start,end) in [(arm.transform_point3(Vec3::Y*0.815),elbow),(elbow,arm.transform_point3(lighting::NECK))] {
            for j in 0..=6 { probe(Object::Lamp,start.lerp(end,j as f32/6.),Vec3::splat(0.029)); }
        }
        for i in 0..3 {
            if self.kit.out[i] || self.drawers[0]>0.31 {
                let half=[vec3(0.067,0.026,0.067),vec3(0.032,0.02,0.045),vec3(0.041,0.022,0.056)][i];
                probe(Object::Kit(i),self.kit_at(i,self.kit.out[i])+Vec3::Y*0.01,half);
            }
            let on_table=self.game_box==Some(i);
            if i==2 {
                let (centre,half)=self.chess.hit_box(on_table);
                probe(Object::Game(2),centre,half);
                continue;
            }
            let half=if on_table { vec3(0.158,0.045,0.138) } else { vec3(0.052,0.158,0.138) };
            probe(Object::Game(i),Self::game_at(i,on_table),half);
        }
        for i in 0..2 {
            probe(Object::Book(i),Self::book_at(i),vec3(0.106,0.132,0.059));
        }
        if !self.remote.held {
            let half=if self.remote.place==placement::Surface::Cabinet { vec3(0.089,0.027,0.049) } else { vec3(0.049,0.027,0.089) };
            probe(Object::Remote,self.remote.home(),half);
        }
        if !self.phone.held {
            let (at,half)=self.phone.hit_box();
            probe(Object::Phone,at,half);
        }
        #[cfg(all(windows,feature="vr"))]
        if let Some(result)=self.vr_physics_aim(origin,ray,nearest){return result;}
        (hit,nearest)
    }

    fn target(&self) -> Option<Object> {
        use Object::*;
        if self.interactions.reserved() || self.carry.is_some() { return Some(Resident); }
        if let control::Mode::Browse(i,_) = self.pointer { return Some(Monitor(i)); }
        #[cfg(any(windows,target_os="linux"))]
        if self.desktop_screen().is_some() { return Some(Television); }
        let (aimed,distance)=self.aim(true);
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active() {
            if let Some(obj)=self.vr_direct_target(){return Some(obj);}
        }
        if self.airtime>0. {
            if self.eye.y<=1.735 || self.busy_hand() { return None; }
            if matches!(aimed,Some(Book(_))) { return aimed; }
            // Keep the spine under the original sight line as the camera rises.
            let i=self.jump_book?;
            let delta=Self::book_at(i)-self.eye;
            let original=delta+Vec3::Y*self.jump_height();
            return (aimed.is_none() && delta.length()<self.settings.reach_m+0.1
                && original.normalize_or_zero().dot(self.rotation()*-Vec3::Z)>0.993)
                .then_some(Book(i));
        }
        if self.seat.is_none() && matches!(aimed,Some(Door(_))) { return aimed; }
        if self.water.held.is_some() {
            return (self.seat==Some(Bath) || (self.around_bath() && (aimed==Some(Bath) ||
                aimed==Some(Resident) && self.resident.rest.is_some_and(|s|s.bath())))).then_some(Bath);
        }
        if matches!(self.seat,Some(Bath|Toilet)) { return self.seat; }
        if self.around_bath() && aimed==Some(Resident) && self.resident.rest.is_some_and(|s|s.bath()) {
            return Some(Bath);
        }
        if self.seat==Some(Sofa) && !self.busy_hand() { return self.seat; }
        if self.seat==Some(Sofa) && self.remote.held && aimed.is_none() {
            // From the couch the TV is outside normal hand reach.
            let ray=self.rotation()*-Vec3::Z;
            if ray.x>0.1 {
                let at=self.eye+ray*((3.729-self.eye.x)/ray.x);
                if (at.z-7.45).abs()<1.12 && (at.y-1.515).abs()<0.63 { return Some(Television); }
            }
        }
        if aimed==Some(Sofa) && self.sofa_access() { return aimed; }
        // A prop under the reticle takes priority over a nearby landing marker.
        if matches!((self.held_item(),aimed),(Some(Phone),Some(Mug))|(Some(Mug),Some(Phone))) {
            return aimed;
        }
        if let Some((place,action))=self.aimed_marker(aimed,distance) {
            if self.placements(place).any(|a|a==action) { return Some(place); }
            return self.held_item().and_then(|item|self.seat.or((item!=Phone).then_some(item)));
        }
        if self.remote.held {
            return match aimed {
                Some(obj) if self.can_place(obj)=>aimed,
                Some(Chair | Beanbag(_) | DiningChair(_)) if self.seat.is_none()=>aimed,
                Some(Bed) if self.bed_access()=>aimed,
                _=>None,
            };
        }
        if let Some(item)=self.held_item() {
            if aimed.is_some_and(|obj|self.can_place(obj)) {return aimed;}
            if item==Mug && self.drink.service.is_some() { return Some(Mug); }
            return match aimed {
                Some(Kit(0)) if item==Cigarette => aimed,
                Some(Kit(1)) if item==Cigarette && self.kit.needs_flame() => aimed,
                Some(Window(_)) if !self.hands_full() && self.sash!=0. => Some(Window(usize::from(self.sash<0.))),
                Some(Window(_) | Curtain | HallCurtain | Closet | Speaker | Tower |
                    Lamp | CeilingSwitch | Light(_)) if !self.hands_full() => aimed,
                Some(Drawer(i)) if !self.hands_full() && self.eye.z>=self.drawer(i).z => aimed,
                Some(Television) if self.seat!=Some(Sofa) => aimed,
                Some(Chair | Beanbag(_) | DiningChair(_)) if self.seat.is_none() => aimed,
                Some(Bed) if self.bed_access() => aimed,
                Some(Bath | Toilet) if self.seat.is_none() && self.around_bath() => aimed,
                _ => self.seat.or((item!=Phone).then_some(item)),
            };
        }
        match aimed {
            Some(Chair | Beanbag(_) | DiningChair(_)) if self.seat.is_some() => self.seat,
            Some(Bed) if !self.bed_access() => self.seat,
            Some(Drawer(i)) if self.eye.z < self.drawer(i).z => self.seat,
            Some(Resident) if self.resident.bed>0. && self.bed_access() => Some(Bed),
            Some(Resident) if !self.lift_ready() && !self.standing_scene() => self.seat,
            Some(Window(_)) if self.sash!=0. => Some(Window(usize::from(self.sash<0.))),
            Some(Game(i)) if self.game_box.is_some_and(|j| i!=j) => self.seat,
            Some(Desk | CoffeeTable | BedCabinet | Kitchen | DiningTable | MediaUnit | Sofa | Book(_) | Solid) | None => self.seat,
            other => other,
        }
    }

    // The mug owns the E wheel when paired. R still belongs to the phone.
    fn held_item(&self) -> Option<Object> {
        if self.drink.held { Some(Object::Mug) }
        else if self.kit.in_hand() { Some(Object::Cigarette) }
        else if self.phone.held { Some(Object::Phone) }
        else { None }
    }

    fn busy_hand(&self) -> bool {
        self.held_item().is_some() || self.remote.held || self.water.held.is_some()
    }

    fn hands_full(&self) -> bool {
        self.phone.held && self.drink.held
    }

    fn clamp_seated_view(&mut self) {
        let forward = if self.recline>0. { -0.56 } else { self.seat_yaw() };
        let delta = self.yaw-forward;
        self.yaw = forward+delta.sin().atan2(delta.cos()).clamp(-1.53,1.53);
        if self.recline>0. { self.pitch = self.pitch.max(-0.48); }
    }

    fn walkable(&self, p: Vec3) -> bool {
        if !self.carry_fits(p,self.yaw) { return false; }
        home::inside(p.x,p.z) && self.volumes().all(|(obj,c,h)| {
            if obj==Object::Resident && self.carry.is_some() { return true; }
            #[cfg(all(windows,feature="vr"))]
            if obj==Object::Resident && self.vr_active() {
                if let Some(clear)=self.body_space.vr_step(self.eye,p) {return clear;}
            }
            if matches!(obj, Object::Lamp | Object::Speaker | Object::CeilingSwitch | Object::Light(_) | Object::Mug | Object::Monitor(_)) { return true; }
            // Keep the near plane on the room side of the pleats even while the panels move.
            if obj == Object::Curtain { return p.x > -2.56 || (p.z-WINDOW.z).abs() > 1.24; }
            if obj == Object::HallCurtain { return p.z<9.26 || (p.x-1.23).abs()>2.69; }
            let d = (p - c).abs() - h;
            if obj==Object::Resident {
                // A crouch or close interaction can end inside the normal
                // walking clearance. Only allow steps that reduce overlap.
                let prev=(self.eye-c).abs()-h;
                if prev.x<=0.2 && prev.z<=0.2 && d.x.max(d.z)>prev.x.max(prev.z) {return true;}
            }
            d.x > 0.2 || d.z > 0.2
        })
    }

    fn available(&self, obj: Object) -> Vec<Action> {
        use Action::*;
        if self.apartment.reserved(obj) { return Vec::new(); }
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active() {
            if let Some(actions)=self.vr_portable_actions(obj){return actions;}
        }
        match obj {
            Object::Resident if self.carry.is_some() => vec![if self.aiming_at_bed() { PutToBed } else { PutDown }],
            Object::Resident if self.lift_ready() => vec![Cradle,Shoulder],
            Object::Door(1) if self.seat.is_none() && !self.busy_hand()=>self.bath_choices(true),
            Object::Door(i) if self.seat.is_none() => vec![if self.home.open[i] { Close } else { Open }],
            Object::Bath if self.water.held.is_some()=>{
                let mut actions=self.water.held.map(TossDuck).into_iter().collect::<Vec<_>>();
                if self.seat==Some(obj) {actions.push(Stand);}
                actions
            }
            Object::Bath if (!self.busy_hand() || self.held_item().is_some())
                && (self.seat==Some(obj) || (self.seat.is_none() && self.around_bath()))=>self.bath_choices(false),
            Object::Toilet if self.seat.is_none() && self.around_bath() && self.eye.z>5.36
                && (!self.busy_hand() || self.held_item().is_some())
                && !self.resident.rest.is_some_and(|s|s.bath() && s.progress<1.)=>vec![Sit],
            Object::Workbench if self.seat.is_none() => vec![Decorate],
            Object::Entrance | Object::Console => vec![Inspect],
            Object::Television => vec![WatchTv],
            Object::Sofa if self.sofa_access() || self.seat==Some(obj) => self.sofa_choices(),
            Object::DiningChair(_) if self.seat.is_none() => vec![Sit],
            Object::DiningChair(i) if self.seat==Some(obj) =>
                vec![if self.dining[i]>0.5 {ScootIn} else {ScootOut},Stand],
            Object::Chair if self.seat.is_none() && (self.remote.held || self.hands_full()) => vec![Sit],
            Object::Chair if self.seat.is_none() => {
                let mut options = vec![Sit];
                let delta = (self.eye - CHAIR).abs();
                if self.pulled { options.push(Push); }
                else if delta.x > 0.551 || delta.z > 1.09 { options.push(Pull); }
                options
            }
            Object::Chair if self.seat==Some(obj) => vec![if self.pulled { ScootIn } else { ScootOut }, Stand],
            Object::Bed if self.bed_access() && self.busy_hand() => vec![Rest],
            Object::Bed if self.seat==Some(obj) && self.busy_hand() => vec![Stand],
            Object::Bed if self.resident.rest.is_some() && self.bed_access() => vec![Rest,LieAlone],
            Object::Bed if self.resident.rest.is_some() && self.seat==Some(obj) =>
                vec![if self.recline>0. { Rest } else { LieAlone },Stand],
            Object::Bed if self.bed_access() && self.resident.resting => vec![Rest,Lie,AskUp],
            Object::Bed if self.bed_access() => vec![Rest,Lie,LieAlone],
            Object::Bed if self.seat==Some(obj) && self.recline>0. => {
                if !self.invite && self.can_invite() {vec![Lie,Rest,Stand]} else {vec![Rest,Stand]}
            }
            Object::Bed if self.seat==Some(obj) && self.resident.resting => vec![Lie,Stand],
            Object::Bed if self.seat==Some(obj) => vec![Lie,LieAlone,Stand],
            Object::Drawer(i) => vec![if self.drawers[i]>0. { Close } else { Open }],
            Object::Mug => self.cup_actions(),
            Object::Remote | Object::Phone if !self.busy_hand() || (obj==Object::Phone && self.drink.held) =>
                self.portable_pickup(obj).map(|(a,_)|a).into_iter().collect(),
            Object::Desk | Object::CoffeeTable | Object::DiningTable | Object::Kitchen |
                Object::BedCabinet | Object::MediaUnit => self.placements(obj).collect(),
            Object::Beanbag(i) if self.seat.is_none() && self.resident.bag!=Some(i) => vec![Sit],
            Object::Window(_) => vec![if self.sash==0. { Open } else { Close }],
            Object::Speaker => vec![SwitchMusic],
            Object::Book(_) => vec![ReadBook],
            Object::Game(2) if self.resident.bag.is_some() || self.resident.rest.is_some() => Vec::new(),
            Object::Game(2) if self.game_box==Some(2) => self.chess.choices(),
            Object::Game(i) if self.game_box==Some(i) => vec![StoreGame],
            Object::Game(_) if self.game_box.is_none() => vec![PlaceGame],
            Object::Kit(_) | Object::Cigarette => self.kit_actions(obj),
            Object::Tower => vec![if self.displays.powered() { Off } else { On }],
            Object::Monitor(_) if !self.displays.powered() => Vec::new(),
            Object::Monitor(i) if !self.displays.active(i) => vec![OpenAniOs,Mirror],
            Object::Monitor(i) if self.displays.local(i) => vec![OpenAniOs,Mirror,Stop],
            Object::Monitor(i) if self.seat==Some(Object::Chair) && self.displays.ready(i) => {
                let mut actions = Vec::new();
                if !matches!(self.pointer,control::Mode::Browse(..)) { actions.push(Browse); }
                if self.displays.desktop(i) { actions.push(Control); }
                actions.push(Stop);
                actions
            }
            Object::Monitor(_) => vec![Stop],
            Object::Lamp => vec![if self.lamp { Off } else { On }],
            Object::CeilingSwitch => vec![if self.ceiling { Off } else { On }],
            Object::Light(i) => vec![if self.home.lights[i] { Off } else { On }],
            Object::Curtain => vec![if self.closed { Open } else { Close }],
            Object::HallCurtain => vec![if self.home.curtain>=0.5 { Open } else { Close }],
            Object::Closet => vec![if self.closet_open { Close } else { Open }],
            _ if self.seat == Some(obj) => vec![Stand],
            _ => Vec::new(),
        }
    }

    fn sound(&self, name: &str, source: Vec3) {
        if self.motion.as_ref().is_some_and(|m| m.sounds.is_some()) { return; }
        if let Some(audio) = &self.audio {
            audio.play(name, source);
        }
    }

    fn act(&mut self, obj: Object, step: actions::Step, gesture: settings::Gesture) {
        use Action::*;
        let action = step.motion;
        if action==Inspect {
            let (ru,en)=if obj==Object::Entrance {
                ("Выход на улицу пока закрыт","The outside door is locked for now")
            } else { ("Игровая консоль · игр пока нет","Game console · no games installed") };
            self.notice(if russian() { ru } else { en }.into());
            return;
        }
        if action==WatchTv {
            self.tv.visible=true;
            self.sound("PhoneTap",self.eye);
            return;
        }
        if action==Decorate {
            self.decor.open();
            self.sound("PhoneTap",self.eye);
            return;
        }
        if matches!(action,PlayChess|NewChess) {
            self.start_chess(action==NewChess);
            return;
        }
        if action==TakeStick {
            if let Some(message)=self.missing_kit() { self.notice(message.into()); return; }
        }
        if action==StowKit && self.drawers[0]<0.31 {
            self.notice(if russian() { "Сначала открой нижний ящик" } else { "Open the bottom drawer first" }.into());
            return;
        }
        if action==SwitchMusic {
            self.speaker.open();
            self.sound("PhoneTap",SPEAKER);
            return;
        }
        if action==CancelPour { self.cancel_service(); return; }
        if matches!(action,PourTea|PourCoffee) {
            if let Err(message)=self.request_drink(action==PourTea) { self.notice(message.into()); }
            return;
        }
        if obj==Object::Sofa && matches!(action,Lie|Beside|OnShoulder|AtFeet) {
            if let Some(reason)=self.sofa_blocker() {
                self.notice(reason.into());
                return;
            }
            if self.seat.is_none() && action!=Lie {
                self.act(obj,actions::Step::plain(Sit),gesture);
            }
        }
        if matches!(action,Beside|OnShoulder|AtFeet|InviteBath) {
            self.invite_rest(action);
            return;
        }
        if matches!(action,FaceBath|FrontBath) {
            if self.water.soak<1. {
                if !(action==FrontBath && self.resident.rest.is_some_and(|s|s.tandem())) {
                    self.steps.push_front(step);
                }
                self.act(obj,actions::Step::plain(Soak),gesture);
            } else {
                self.share_bath(action);
            }
            return;
        }
        if action==AskUp {
            self.release_rest();
            self.resident.resting=false;
            return;
        }
        if matches!(action,CoverGuest|UncoverGuest) {
            if self.guest_action()==Some(action) {
                if let Some(slot)=&mut self.resident.rest {slot.covered=action==CoverGuest;}
                self.sound("BedRollOver",self.resident.centre()+Vec3::Y*0.75);
            }
            return;
        }
        if obj==Object::Resident {
            self.handle_carry(action);
            return;
        }
        if action==Lie && self.recline>=1. {
            if obj==Object::Sofa {self.invite_rest(Lie);} else {self.invite=true;}
            return;
        }
        if matches!(action,Stand|Rest) && obj==Object::Sofa && self.resident.rest.is_some_and(|s|s.sofa()) {
            self.release_rest();
        }
        // Chain the same edge / aisle transitions for the wheel, Space and scripts.
        let first = match (obj,action) {
            (Object::Bath,Soak) if self.seat.is_none()=>Some(SitRim),
            (Object::Bath,Stand) if self.water.soak>0.=>Some(SitRim),
            (Object::Bed,Lie | LieAlone) if self.seat.is_none() => Some(Rest),
            (Object::Bed | Object::Sofa,Stand) if self.recline>0. => Some(Rest),
            (Object::Sofa,Lie) if self.seat.is_none() => Some(Sit),
            (Object::Chair,Stand) if !self.pulled => Some(ScootOut),
            (Object::DiningChair(i),Stand) if self.dining[i]<0.5 => Some(ScootOut),
            (Object::Sofa,Stand | Lie) if self.home.level>0 => Some(Uncover),
            _ => None,
        };
        if let Some(first) = first {
            self.steps.push_front(step);
            self.act(obj,actions::Step::plain(first),gesture);
            return;
        }
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active() && self.vr_station(obj,action) {
            self.continue_action(obj,gesture);
            return;
        }
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active() && self.vr_prop_action(obj,action) {
            self.continue_action(obj,gesture);
            return;
        }
        if let Object::Monitor(i) = obj {
            if !self.displays.powered() { return; }
            let source = vec3(if i==0 { -0.42 } else { 0.42 },1.0,-2.59);
            match action {
                Browse | Control if self.seat==Some(Object::Chair) && self.displays.ready(i) => {
                    self.sound("MonitorCursor",source);
                    self.enter_monitor(i,matches!(action,Control));
                }
                OpenAniOs => {
                    self.displays.select_system(i,true);
                    self.sound("MonitorCursor",source);
                    if self.seat==Some(Object::Chair) {
                        self.pointer=control::Mode::System(i,egui::pos2(0.5,0.5));
                    } else {
                        self.notice(if russian() {"Для управления сядь в кресло"} else {"Sit at the desk to use the cursor"}.into());
                    }
                }
                Mirror | Stop => {
                    self.sound("MonitorSwitch",source);
                    self.pointer = control::Mode::Look;
                    if action==Mirror {self.displays.mirror(i);}
                    else {self.displays.select_system(i,false);}
                }
                _ => {}
            }
            return;
        }
        if let Some(audio) = &self.audio {
            if let Some(cues) = &step.sounds {
                for (_,name) in cues { audio.prepare_name(name); }
            } else if action!=Wait { audio.prepare(obj); }
        }
        let duration = if let Object::DiningChair(i)=obj {
            let Some(duration)=self.start_dining(i,action) else {return;};
            duration
        } else {match action {
            Rest if self.seat==Some(Object::Bed) => {
                if self.resident.bed>0. { self.hips=FOOT_SEAT; }
                2.08
            }
            Rest if self.seat==Some(Object::Sofa) => 2.66,
            Lie | LieAlone => {
                self.invite=obj==Object::Bed && action==Lie;
                if obj==Object::Sofa && action==Lie {self.invite_rest(Lie);}
                2.62
            }
            TakeCup | SetCup => 1.21,
            TakeRemote | SetRemote => 1.06,
            TakePhone | SetPhone => 0.94,
            PlaceGame | StoreGame => 1.92,
            Unfold | Fold => 1.62,
            Scene(_) | PlayChess | NewChess | WatchTv | Decorate | Inspect | Beside | OnShoulder | AtFeet | InviteBath => return,
            FaceBath | FrontBath | CoverGuest | UncoverGuest => return,
            TakeDuck(_) => 0.79,
            TossDuck(_) => 0.57,
            ShowDucks | HideDucks=>0.71,
            Soak=>3.65,
            SitRim if self.seat==Some(Object::Bath)=>3.32,
            BlanketLap | BlanketShoulders | BlanketTent | Uncover | SwapThrow => {
                if action==SwapThrow && self.guest_uses_throw() {return;}
                let level=self.home.level;
                self.cover(action);
                if action==SwapThrow { 0.25+level as f32*0.73 }
                else { 0.24+level.abs_diff(self.home.level) as f32*0.44 }
            }
            ReadBook => 3.48,
            TakeKit | StowKit => 1.26,
            TakeStick => 2.60, Ignite => 2.46, Inhale => 2.52, Snuff => 1.34,
            PourTea | PourCoffee | CancelPour | SwitchMusic => return,
            Sit | Rest | SitRim => {
                self.standing = vec3(self.eye.x,1.58,self.eye.z);
                self.on_bed = obj==Object::Bed;
                self.hips = if self.on_bed && self.resident.bed>0. { FOOT_SEAT }
                            else if self.on_bed { vec3(BED.x+0.507,0.,self.eye.z) }
                            else if let Object::Beanbag(i)=obj { Self::bag_hips(i) }
                            else if obj==Object::Sofa { self.home.sit(self.eye) }
                            else if obj==Object::Bath { rest::RIM }
                            else if obj==Object::Toilet { rest::TOILET }
                            else { self.chair_hips() };
                if obj==Object::Chair && self.standing.x.abs()<0.58 {
                    self.standing.z = self.standing.z.max(-0.455);
                }
                if obj==Object::Bath {1.70} else {1.15}
            }
            Stand if obj==Object::Bath => 1.51,
            Stand => 0.96,
            Drink => {
                self.drink.before_sip=self.drink.level;
                2.45
            }
            Move => 1.24,
            Pull | Push => 1.33,
            ScootIn | ScootOut => 1.08,
            Open | Close => match obj {
                Object::Door(_) => 1.35,
                Object::Curtain | Object::HallCurtain => 1.83, Object::Window(_) => 1.79, Object::Drawer(_) => 1.1, _ => 1.56,
            },
            On | Off => 0.56,
            Wait => 1.,
            OpenAniOs | Mirror | Stop | Browse | Control | Shoulder | Cradle | PutDown | PutToBed | AskUp => return,
        }};
        let around_bed=self.foot_seat() && obj==Object::Bed &&
            (action==Stand || (action==Rest && self.seat.is_none()));
        let walk=if around_bed { 1.34+(self.standing.z+0.33)*0.43 } else { 0. };
        let speed = (duration+walk) / (step.seconds.unwrap_or(duration)+walk);
        let duration=duration+walk;
        let hand=self.action_hand(obj,action);
        // The near hand picks up the pack. Keep the cigarette in the free one.
        let hand=if action==TakeStick { hand.opposite() } else { hand };
        match action {
            TakeCup | Drink | Move => self.grasp_cup(hand),
            TakeStick => self.kit.hand=hand,
            TakeRemote => self.remote.hand=hand,
            TakePhone => self.phone.hand=hand,
            _ => {}
        }
        self.motion = Some(Motion { action, object: obj, hand, time: 0., duration, speed, sounds: step.sounds,
            gesture, start: self.eye, angles: [self.yaw,self.pitch] });
    }

    fn tick(&mut self, dt: f32) {
        use Action::*;
        if self.motion.is_none() && self.stand_requested {
            self.stand_requested = false;
            self.steps.clear();
            if let Some(seat) = self.seat { self.act(seat, actions::Step::plain(Stand), self.settings.gesture); }
        }
        self.tick_kit(dt);
        if self.seat==Some(Object::Bath) && self.water.soak>=1. {
            self.eye=self.soak_eye();
            if self.motion.as_ref().is_some_and(|m|m.action==SitRim)
                && self.resident.rest.is_some_and(|s|s.recline>0.) && self.can_lift {return;}
        }
        // The player lies by the backrest and needs the outer cushion to sit up.
        if self.motion.as_ref().is_some_and(|m|m.object==Object::Sofa && m.action==Rest)
            && self.resident.rest.is_some_and(|s|s.kind==Lie && s.leaving && s.progress>0.32)
            && self.interactions.sofa_ready() {return;}
        let Some(m) = &mut self.motion else { return };
        let prev = m.time;
        m.time = (prev + dt*m.speed).min(m.duration);
        let (obj,action,t,end,from,[yaw,pitch]) = (m.object,m.action,m.time,m.duration,m.start,m.angles);
        let gesture = m.gesture;
        if m.sounds.is_some() {
            let speed = m.speed;
            self.play_cues(obj,prev/speed,if t>=end { f32::INFINITY } else { t/speed });
        }
        let crossed = |at| prev < at && t >= at;
        let progress = |start: f32, stop: f32| smooth(((t-start)/(stop-start)).clamp(0.,1.));
        let travel = progress(0.25,end-0.25);
        let at_end = t >= end;
        if let Object::DiningChair(i)=obj {
            self.dining_step(i,prev);
        } else {match action {
            TakeRemote | SetRemote => self.remote_step(obj,action,prev,t,end),
            TakePhone | SetPhone => self.phone_step(obj,action,prev,t,end),
            TakeDuck(_) | TossDuck(_)=>self.duck_step(action,prev,t),
            Unfold | Fold => self.fold_board(action==Unfold,prev,t,end),
            ShowDucks | HideDucks if crossed(0.19)=>self.show_ducks(action==ShowDucks),
            Soak | SitRim if self.seat==Some(Object::Bath)=>{
                let down=action==Soak;
                let old=self.water.soak;
                self.water.soak=if down { t/end } else { 1.-t/end };
                self.eye=self.soak_eye();
                let gaze=if down { -0.19 } else { -0.34 };
                let offset=yaw-if down {std::f32::consts::FRAC_PI_2} else {0.};
                self.yaw=self.seat_yaw()+offset.sin().atan2(offset.cos())*(1.-progress(0.,end*0.54));
                self.pitch=pitch+(gaze-pitch)*smooth(t/end)-0.18*lean_pulse(t/end);
                self.bath_transfer(old,self.water.soak,self.tub_pivot(),-1.);
            }
            SitRim | Stand if obj==Object::Bath => {
                let up=action==Stand;
                let u=if up {1.-t/end} else {t/end};
                let approach=smooth((u/0.46).min(1.));
                let sit=smooth(((u-0.42)/0.58).clamp(0.,1.));
                let aisle=rest::RIM+vec3(-0.43,1.58,-0.12);
                let step=if up {self.standing} else {from};
                self.eye=step.lerp(aisle,approach).lerp(self.soak_eye(),sit);
                self.eye.x-=0.075*(std::f32::consts::PI*sit).sin();
                let delta=self.seat_yaw()-yaw;
                self.yaw=yaw+delta.sin().atan2(delta.cos())*progress(0.,end*0.68);
                let gaze=if up {-0.16} else {-0.34};
                self.pitch=pitch+(gaze-pitch)*smooth(t/end)-0.15*(std::f32::consts::PI*sit).sin();
                self.sitting=smooth(((u-0.61)/0.30).clamp(0.,1.));
                if crossed(end*if up {0.16} else {0.84}) {
                    self.sound(if up {"BathRimRise"} else {"BathRimSit"},rest::RIM+Vec3::Y*0.604);
                }
                if at_end {self.seat=(!up).then_some(obj);}
            }
            Lie | LieAlone | Rest if matches!(self.seat,Some(Object::Bed|Object::Sofa)) => {
                let down = action!=Rest;
                let f = smooth(t/end);
                self.recline = if down { t/end } else { 1.-t/end };
                self.eye = self.bed_eye();
                let look = if !down { self.seat_yaw() } else if action==Lie { -1.32 } else { -0.21 };
                let gaze = if !down && obj==Object::Sofa {0.09} else if !down { gesture.bed_pitch_degrees.to_radians() }
                    else if action==Lie { 0.07 } else { 0.48 };
                self.yaw = yaw + (look-yaw).sin().atan2((look-yaw).cos())*f;
                self.pitch = pitch + (gaze-pitch)*f + 0.17*(std::f32::consts::PI*f).sin();
                if crossed(end*if down {0.68} else {0.23}) {
                    self.sound(if down { "BedLieDown" } else { "BedRollOver" }, self.eye-Vec3::Y*0.21);
                }
            }
            Sit | Rest | Stand => {
                let up = matches!(action,Stand);
                let chair = obj == Object::Chair;
                let foot=obj==Object::Bed && self.foot_seat();
                let seat_time=if up { 0.96 } else { 1.15 };
                let walk=if foot { end-seat_time } else { 0. };
                let walk_in=if up { 0. } else { walk };
                let walk_progress=if !foot { 0. } else if up { (end-t)/walk } else { t/walk };
                let path=if foot { self.bed_approach(walk_progress.clamp(0.,1.)) } else { self.standing };
                if foot && walk_progress<1. {
                    let elapsed=if up { (t-seat_time).max(0.) } else { t };
                    if (elapsed/0.43).floor()>((elapsed-(t-prev)).max(0.)/0.43).floor() {
                        self.sound("Footstep",vec3(path.x,0.,path.z));
                    }
                }
                let from=if foot && !up { path } else { from };
                let end=end-walk;
                let crossed=|at| crossed(at+walk_in);
                let t=(t-walk_in).clamp(0.,end);
                let progress=|a:f32,b:f32| smooth(((t-a)/(b-a)).clamp(0.,1.));
                if chair && !up && !self.pulled {
                    if crossed(0.07) { self.sound("OfficeChairPull", self.chair_pos()); }
                    self.chair = progress(0.07,0.62);
                    self.hips = self.chair_hips();
                    if at_end { self.pulled = true; }
                }
                let bag=matches!(obj,Object::Beanbag(_));
                let seat = self.seated_eye(obj);
                let goal = if up { path } else { seat };
                let u = t/end;
                let stride = if up { progress(0.29,end) } else { progress(0.,end*0.68) };
                self.eye = from.lerp(goal,stride);
                let drop = if up { progress(end*0.11,end*0.61) } else { progress(end*0.39,end*0.9) };
                let raised = if up { from.y } else { from.y+(1.58-from.y)*progress(0.,0.26) };
                // Load the feet before rising. Cushion compression belongs at
                // contact, never at the end of the walk away from the seat.
                let compression=if up {0.016*lean_pulse((u/0.22).min(1.))}
                    else {
                        let depth=if bag {0.037} else if obj==Object::Toilet {0.009} else {0.024};
                        depth*lean_pulse(((u-0.77)/0.22).clamp(0.,1.))
                    };
                self.eye.y = raised + (goal.y-raised)*drop - compression;
                let look = if up { yaw } else if obj==Object::Sofa {
                    (seat.x-3.729).atan2(seat.z-7.45)
                } else { self.seat_yaw() };
                let delta = look-yaw;
                self.yaw = yaw + delta.sin().atan2(delta.cos()) * progress(0.,end*0.85);
                let gaze = if up { -0.16 } else if bag { -0.29 } else if chair { gesture.chair_pitch_degrees.to_radians() }
                           else if obj==Object::Sofa { 0.09 }
                           else if obj==Object::Toilet { -0.34 }
                           else { gesture.bed_pitch_degrees.to_radians() };
                self.pitch = pitch + (gaze-pitch)*smooth(u) - 0.13*lean_pulse(if up {(u/0.71).min(1.)} else {u});
                self.sitting = if up { 1.-progress(0.,0.42) } else { progress(end*0.44,end*0.81) };
                if crossed(if up { 0.09 } else { end*0.62 }) {
                    if chair { self.sound(if up { "OfficeChairStandUp" } else { "OfficeChairSitDown" }, seat); }
                    else if bag { self.sound(if up { "BagRise" } else { "BagSit" },self.hips+Vec3::Y*0.32); }
                    else if obj==Object::Toilet { self.sound(if up {"BathSeatRise"} else {"BathSeatSit"},self.hips+Vec3::Y*0.55); }
                    else { self.sound(if up { "BedRise" } else { "BedSitDown" },self.hips+Vec3::Y*0.64); }
                }
                if at_end {
                    self.seat = (!up).then_some(obj);
                    if up && obj==Object::Bed { self.invite=false; }
                }
            }
            Drink | Move | TakeCup | SetCup => {
                self.cup_step(obj,action,prev,t,end,travel);
            }
            TakeKit | StowKit | TakeStick | Ignite | Inhale | Snuff => {
                self.kit_step(obj,action,prev,t,end);
            }
            PlaceGame | StoreGame | ReadBook => {
                if crossed(0.23) || crossed(end-0.24) {
                    let p=match obj {
                        Object::Game(i) => self.game_pose(i).w_axis.truncate(),
                        Object::Book(i) => self.book_pose(i).w_axis.truncate(),
                        _ => TABLE,
                    };
                    self.sound(if t<0.5 { "GameBox" } else { "BookSetDownDeskSoft" },p);
                }
                if let Object::Game(i)=obj {
                    if at_end { self.game_box=(action==PlaceGame).then_some(i); }
                }
            }
            Pull | Push | ScootIn | ScootOut => {
                let out = matches!(action,Pull|ScootOut);
                let riding = matches!(action,ScootIn|ScootOut);
                let begin = if riding { 0.13 } else { 0.25 };
                let roll = progress(begin,end-begin);
                if crossed(begin) { self.sound(if out { "OfficeChairPull" } else { "OfficeChairPush" }, self.chair_pos()); }
                self.chair = if out { roll } else { 1.-roll };
                if riding {
                    self.hips = self.chair_hips();
                    let lean = lean_pulse(t/end);
                    self.eye = self.hips+(seating::OFFICE_EYE-vec3(0.,0.044,0.065)*lean);
                    self.pitch = pitch-0.052*lean;
                }
                if at_end { self.pulled = out; }
            }
            Open | Close => {
                let open = matches!(action,Open);
                if let Object::Door(i)=obj {
                    if crossed(0.25) { self.set_door(i,open); }
                } else if let Object::Drawer(i) = obj {
                    if crossed(0.25) {
                        self.sound(if open { "DrawerOpen" } else { "DrawerClose" },self.drawer(i));
                    }
                    self.drawers[i] = DRAWER_TRAVEL * if open { travel } else { 1.-travel };
                    if open {
                        if self.seat.is_none() && (from.x+0.863).abs()<0.405 {
                            self.eye.z = from.z + (-1.46-from.z).max(0.)*progress(0.,0.66);
                        } else if self.seat.is_some() && (self.standing.x+0.863).abs()<0.405 {
                            self.standing.z = self.standing.z.max(-1.46);
                        }
                    }
                } else if let Object::Window(i)=obj {
                    self.handle_window(i,open,prev,t,end);
                } else if obj == Object::HallCurtain {
                    if crossed(0.25) { self.sound(if open { "CurtainOpen" } else { "CurtainClose" },self.home.curtain_grip(from.x)); }
                    self.home.curtain=if open { 1.-travel } else { travel };
                } else if obj == Object::Curtain {
                    if crossed(0.25) { self.sound(if open { "CurtainOpen" } else { "CurtainClose" },WINDOW); }
                    self.curtain = if open { 1.-travel } else { travel };
                    if at_end { self.closed = !open; }
                } else {
                    if crossed(0.25) { self.sound(if open { "ClosetOpen" } else { "ClosetClose" },CLOSET); }
                    self.slide = if open { travel } else { 1.-travel };
                    if at_end { self.closet_open = open; }
                }
            }
            On | Off if obj==Object::Tower && crossed(0.27) => {
                self.displays.set_power(action==On);
                self.sound("PowerButton",POWER_BUTTON);
            }
            On | Off if crossed(0.27) => {
                let on = action == On;
                let source = if let Object::Light(i)=obj {
                    self.home.lights[i]=on;
                    home::SWITCHES[i].0
                } else if obj == Object::CeilingSwitch {
                    self.ceiling = on;
                    WALL_SWITCH
                } else {
                    self.lamp = on;
                    LAMP
                };
                self.sound(home::switch_cue(obj,on),source);
            }
            _ => {}
        }}
        if at_end {
            self.motion = None;
            if !self.stand_requested { self.continue_action(obj, gesture); }
        }
    }

    fn capture(&mut self, ctx: &egui::Context, active: bool) {
        if active { ctx.set_cursor_icon(egui::CursorIcon::None); }
        if active == self.captured { return; }
        self.captured = active;
        let grab = if cfg!(target_os = "windows") ||
            (cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_none()) {
            egui::CursorGrab::Confined
        } else { egui::CursorGrab::Locked };
        ctx.send_viewport_cmd(Cmd::CursorGrab(if active { grab } else { egui::CursorGrab::None }));
        ctx.send_viewport_cmd(Cmd::CursorVisible(!active));

    }

    pub(super) fn leave(&mut self, ctx: &egui::Context) {
        #[cfg(all(windows,feature="vr"))]
        {self.vr=Default::default();}
        self.stop_scene();
        self.chess.exit();
        self.apartment.suspend();
        self.senses=Default::default();
        self.exit_monitor(ctx);
        self.phone.focus=0.;
        self.phone.turn=0.;
        self.finish_carry();
        self.can_serve=false;
        self.kit.mist=Default::default();
        self.speaker.leave();
        self.tv.leave();
        self.decor.visible=false;
        self.cancel_service();
        self.eye.y -= self.jump_height();
        self.airtime = 0.;
        self.jump_book=None;
        self.hand = None;
        self.hammer = None;
        self.task_lamp.dragging=false;
        self.task_lamp.reach=0.;
        self.capture(ctx, false);
        self.wheel = None;
        self.audio = None;
        self.displays.disconnect();
        self.stand_requested = false;
        self.menu_cursor = None;
    }

    pub(super) fn torn_sound(&self) {
        if let Some(h)=&self.hand { self.sound("NylonTear",h.point); }
    }

    pub(super) fn destroy(&mut self, gl: &eframe::glow::Context) {
        #[cfg(all(windows,feature="vr"))]
        self.vr.stop();
        self.renderer.destroy(gl);
    }

    pub(super) fn notice(&mut self, message: String) { self.displays.notice(message); }

    pub(super) fn dance_on_floor(&self) -> bool {
        self.carry.is_none() && self.resident.rest.is_none() && self.resident.bed == 0.
            && self.resident.bag.is_none()
    }

    pub(super) fn stand_for_dance(&mut self) {
        // A held companion and an active chess game stay under player control.
        if self.carry.is_some() || self.chess.active { return; }
        if self.interactions.running() { self.stop_scene(); }
        self.invite = false;
        self.resident.resting = false;
        self.release_rest();
    }

    pub(super) fn portrait_camera(&mut self, frame:&eframe::Frame, dt:f32,
        view:&mut super::scene::View, rect:egui::Rect, face:Option<Vec3>) -> (Vec3,Mat4) {
        #[cfg(feature="room-dev")]
        self.reload_room(frame,false);
        #[cfg(not(feature="room-dev"))]
        let _=frame;
        self.clock=(self.clock+dt)%6283.185;
        self.home.tick_doors(dt);
        let gait=self.portrait_walk(dt);
        let phase=gait.phase*std::f32::consts::TAU;
        let sway=gait.weight*phase.sin();
        let lift=gait.weight*(2.*phase).cos();
        let angle=0.15*(self.clock*0.31).sin()+0.024*sway;
        view.add_yaw(angle);
        view.set_pitch(view.pitch()+0.055*(self.clock*0.47).sin());
        if let Some(head)=face {
            let projected=view.rot()*head;
            view.center-=egui::vec2(projected.x,-projected.y)*view.scale;
        }
        view.center+=egui::vec2(0.009*sway,0.008*lift)*view.scale;

        let r=&self.resident;
        let height=if let Some(s)=r.support() {s.pivot.y+0.38}
            else {r.dimensions[0]+r.dimensions[1]-0.12-r.bag_drop()*0.48-r.bed*0.63};
        let focus=r.centre()+Vec3::Y*(height.clamp(0.76,2.1)+0.01*lift);
        let rotation=Quat::from_rotation_y(r.yaw)*view.rot().inverse();
        let eye=focus+rotation*Vec3::Z*0.46;
        let fov=(rect.height()/view.scale.max(1.)*0.96).clamp(0.46,1.35);
        let projection=Mat4::perspective_rh_gl(fov,rect.aspect_ratio(),0.05,80.);
        (eye,projection*Mat4::look_at_rh(eye,focus,Vec3::Y))
    }

    pub(super) fn paint_portrait(&self,p:&egui::Painter,rect:egui::Rect,
        (eye,matrix):(Vec3,Mat4),model:&Model) {
        // The portrait pass owns the avatar, including its hit mask and facial reactions.
        let transform=render::avatar_transform(model,&self.resident,0.,1.);
        self.renderer.paint(p,rect,self,eye,matrix,model,transform,false,None,true,None);
    }

    pub(super) fn avatar_view(&self, rect: egui::Rect, turn: f32) -> super::scene::View {
        let mut v = super::scene::View::new(rect, 1., crate::Pose::Front);
        v.add_yaw(-self.yaw - 0.08);
        v.set_pitch(-self.pitch);
        v.body_rotation = self.avatar_rotation(turn);
        v
    }

    // A locked Wayland pointer may be nowhere near the reticle. Give egui the
    // same local pointer that is drawn over the menu, including button events.
    pub(super) fn menu_input(&mut self, input: &mut egui::RawInput, rect: egui::Rect) {
        use egui::Event;
        let Some(cursor) = &mut self.menu_cursor else { return };
        let raw = input.events.iter().any(|e| matches!(e,Event::MouseMoved(_)));
        let pixels = input.viewports.get(&input.viewport_id).and_then(|v| v.native_pixels_per_point)
            .unwrap_or(1.).max(0.1);
        for event in &mut input.events {
            match event {
                Event::MouseMoved(delta) => {
                    *cursor = rect.clamp(*cursor + *delta/pixels);
                }
                Event::PointerMoved(pos) => {
                    if let Some(last) = self.previous_pointer.replace(*pos) {
                        if !raw { *cursor = rect.clamp(*cursor + (*pos-last)); }
                    }
                    *pos = *cursor;
                }
                Event::PointerButton { pos,.. } => *pos = *cursor,
                _ => {}
            }
        }
        input.events.push(Event::PointerMoved(*cursor));
    }

    pub(super) fn paint_pointer(&self,ctx: &egui::Context) {
        let Some(p) = self.menu_cursor else { return };
        ctx.set_cursor_icon(egui::CursorIcon::None);
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip,egui::Id::new("room pointer")));
        painter.add(egui::Shape::convex_polygon(vec![p,p+egui::vec2(2.,19.),p+egui::vec2(14.,13.)],
            egui::Color32::WHITE,egui::Stroke::new(1.7f32,egui::Color32::BLACK)));
    }

    pub(super) fn background_hz(&self) -> u32 {
        if self.pointer.native() { 30 } else { 20 }
    }

    pub(super) fn prepare_view(&mut self, ctx: &egui::Context, rect: egui::Rect, blocked: bool, menu_open: bool,
        bridge: Option<egui::Pos2>, dt: f32, reference: &listening::Reference, frame: &eframe::Frame,
        outputs: &[egui::Rect], window: Option<egui::Rect>) -> RoomView {
        self.audio.get_or_insert_with(|| audio::Audio::start(reference.clone()));
        self.clock=(self.clock+dt)%6283.185;
        self.displays.tick_fans(dt);
        let focused = self.vr_active() || ctx.input(|i| i.focused);
        let panel=self.panel_open();
        let head_yaw=self.yaw-self.seat_yaw();
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active() {self.vr_tick_doors(dt);} else {self.home.tick_doors(dt);}
        #[cfg(not(all(windows,feature="vr")))]
        self.home.tick_doors(dt);
        self.home.tick(dt,head_yaw,self.pitch);
        self.water_tick(dt);
        let [door,bath,_,_]=self.home.pose();
        #[cfg(any(windows,target_os="linux"))]
        self.tv.cast_request(frame,&mut self.displays);
        if let Some(error)=self.tv.tick(self.eye,self.rotation()*Vec3::NEG_Z,door>0.,bath>0.,self.vr_active().then(|| self.rotation()*Vec3::X)) { self.notice(error); }
        #[cfg(all(windows,feature="vr"))]
        self.vr.sync_cast_mirror(ctx,self.tv.sharing());
        let choosing=self.displays.choosing();
        if choosing {
            ctx.set_cursor_icon(egui::CursorIcon::Default);
            if focused && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE,Key::Escape)) {
                self.displays.cancel_choice();
            } else if !self.captured {
                self.displays.open_requested(frame);
            }
        }
        let tv_input=focused && !blocked && !choosing;
        if tv_input && self.tv.visible && self.tv.lampa() && bridge.is_some() {
            self.tv.back();
        }
        let overlay=blocked || panel || choosing;
        let table_view=self.chess.viewing();
        if table_view && focused && !overlay && ctx.input_mut(|i|
            i.consume_key(egui::Modifiers::NONE,Key::Escape) || i.consume_key(egui::Modifiers::NONE,Key::Space)
        ) {
            self.chess.back();
        }
        if table_view && focused && !overlay { self.chess.orbit_input(ctx,dt); }
        let blocked=overlay || table_view;
        if !menu_open { self.menu_cursor = None; }
        let monitoring = !self.pointer.looking();
        let native = self.pointer.native();
        let system = self.system_cursor();
        #[cfg(feature = "room-dev")]
        {
            let force = focused && !native && !system && !blocked
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F5));
            if force {
                if let Some(audio) = &mut self.audio { audio.refresh(reference); }
            }
            self.reload_room(frame, force);
        }
        #[cfg(any(windows,target_os="linux"))]
        let tv_aim = focused && !blocked && !menu_open && (self.tv.watching || self.desktop_screen().is_some());
        #[cfg(not(any(windows,target_os="linux")))]
        let tv_aim = false;
        let cancel = !blocked && ctx.input_mut(|i| (!system || !i.modifiers.shift)
            && i.consume_key(egui::Modifiers::NONE, Key::Escape)
            || (!tv_aim && !native && !system && (bridge.is_some() || i.pointer.button_pressed(egui::PointerButton::Secondary))));
        let return_click = native && ctx.input(|i| i.pointer.primary_clicked()
            && i.pointer.interact_pos().is_some_and(|p| Self::return_button(rect).contains(p)));
        let menu = focused && !blocked && cancel && self.wheel.is_none() && !monitoring;
        if menu {
            let click = ctx.input(|i| i.pointer.interact_pos());
            let origin = if self.captured { rect.center() }
                else { rect.clamp(bridge.or(click).unwrap_or(rect.center())) };
            self.menu_cursor = Some(origin);
            self.previous_pointer = click;
        }
        let taking_seat = self.motion.as_ref().is_some_and(|m| matches!(m.action,Action::Sit|Action::Rest|Action::SitRim|Action::Soak));
        let space = focused && !blocked && !system && ctx.input(|i| pressed(i,Key::Space));
        let stopped=space && self.interactions.reserved();
        if stopped {self.stop_scene();}
        let stand = space && !stopped && (self.seat.is_some() || taking_seat);
        if stand { self.stand_requested = true; }
        if stand || cancel {
            self.steps.clear();
            if self.motion.as_ref().is_some_and(|m| m.action == Action::Wait) {
                self.motion = None;
            }
        }
        let exiting = monitoring && (blocked || stand || return_click || (cancel && self.wheel.is_none())
            || (!native && !system && !focused) || (native && self.displays.escape()));
        if exiting {
            self.exit_monitor(ctx);
            if native && !blocked { ctx.send_viewport_cmd(Cmd::Focus); }
        } else if native {
            self.transfer_pointer(ctx,outputs,window);
        }
        if blocked || cancel || !focused || stand { self.wheel = None;self.interactions.reset_menu(); }
        let active = focused && !blocked && !cancel && !native && !exiting && !stand && !self.holding()
            && self.wheel.is_none();
        let controls=active && (self.captured || self.pointer.phone()) && self.motion.is_none() && !self.lifting();
        if !controls || !ctx.input(|i| i.pointer.primary_down()) {
            self.task_lamp.dragging=false;
        }
        let inspect=controls && !system && self.remote.held && ctx.input(|i| i.key_down(Key::R));
        self.remote.tick(dt,inspect);
        if focused && self.captured && !blocked && !cancel && !monitoring && !stand && self.wheel.is_none()
            && (self.holding() || self.motion.is_some() || self.task_lamp.dragging) {
            ctx.input(|i| self.gesture_camera(i,dt));
        }
        if controls && system {
            if ctx.input(|i|self.system_input(i,rect,bridge.is_some())) { self.exit_monitor(ctx); }
        } else if controls {
            ctx.input(|i| {
                let axis = |a,b| i.key_down(a) as i32 as f32 - i.key_down(b) as i32 as f32;
                let mouse = i.pointer.motion().unwrap_or_else(|| i.pointer.delta());
                if matches!(self.pointer,control::Mode::Browse(..)) {
                    self.move_cursor(mouse);
                    if pressed(i,Key::E) { self.open_wheel(i.time); }
                    return;
                }
                if self.phone.held && pressed(i,Key::R) {
                    self.open_phone();
                    return;
                }
                if self.remote.held && (!tv_aim || inspect) {
                    self.remote_input(i,rect,inspect);
                    if inspect { return; }
                }
                if !tv_aim && self.water.held.is_some() && i.pointer.primary_pressed() {self.squeeze_duck();}
                let sensitivity = self.settings.mouse_sensitivity;
                // A proposal can be dismissed by walking away. Only an
                // accepted scene owns the player's stance.
                if self.interactions.reserved() && !self.interactions.running()
                    && [Key::W,Key::A,Key::S,Key::D].into_iter().any(|key|i.key_down(key)) {
                    self.stop_scene();
                }
                if self.interactions.reserved() {
                    if pressed(i,Key::E) { self.open_wheel(i.time); }
                    self.yaw-=mouse.x*sensitivity;
                    self.pitch=(self.pitch-mouse.y*sensitivity).clamp(-1.42,1.42);
                    return;
                }
                if i.pointer.primary_pressed() && self.target()==Some(Object::Lamp) && !self.apartment.reserved(Object::Lamp) {
                    self.task_lamp.hand=self.action_hand(Object::Lamp,Action::On);
                    self.task_lamp.dragging=true;
                }
                if self.task_lamp.dragging {
                    if !i.modifiers.shift { self.task_lamp.adjust(mouse*(sensitivity*2.35)); }
                    return;
                }
                let yaw = self.yaw + axis(Key::ArrowLeft,Key::ArrowRight)*dt*1.9 - mouse.x*sensitivity;
                if self.carry_fits(self.eye,yaw) { self.yaw=yaw; }
                self.pitch = (self.pitch + axis(Key::ArrowUp,Key::ArrowDown)*dt*1.9 - mouse.y*sensitivity).clamp(-1.42,1.42);
                if self.seat.is_some() {
                    self.clamp_seated_view();
                    if let Some((seat,out))=self.sliding_seat() {
                        if i.key_pressed(if out { Key::W } else { Key::S }) {
                            let action = if out { Action::ScootIn } else { Action::ScootOut };
                            if let Some(choice) = self.actions(seat).into_iter().find(|c| c.action==action) {
                                self.choose(choice);
                            }
                            return;
                        }
                    }
                } else {
                    let speed = if self.carry.is_some() { 0.72*self.settings.walk_mps }
                        else if i.modifiers.shift { self.settings.sprint_mps } else { self.settings.walk_mps };
                    let dir = vec3(axis(Key::D,Key::A),0.,axis(Key::S,Key::W)).normalize_or_zero();
                    let before=self.eye;
                    let step = Quat::from_rotation_y(self.yaw) * dir * speed * dt;
                    for d in [Vec3::X * step.x, Vec3::Z * step.z] {
                        if self.walkable(self.eye + d) { self.eye += d; }
                    }
                    // Integrate actual travel so a blocked player stays quiet.
                    let stride = if self.carry.is_some() { 0.475 } else if i.modifiers.shift { 0.769 } else { 0.606 };
                    if self.airtime==0. { self.footfall+=self.eye.distance(before)/stride; }
                    if self.footfall>=1. {
                        self.footfall-=1.;
                        self.step_side = -self.step_side;
                        let source = vec3(self.eye.x,0.02,self.eye.z)
                            +Quat::from_rotation_y(self.yaw)*(Vec3::X*self.step_side*0.105+dir*0.17);
                        self.sound(if walk::rug(source)>0.5 { "RugStep" } else { "Footstep" },source);
                    }
                    let height = if i.modifiers.ctrl && self.carry.is_none() { 1.06 } else { 1.58 };
                    self.eye.y += (height + self.jump_height() - self.eye.y) * (dt * 10.).min(1.);
                    if space && !stopped && self.airtime==0. && self.carry.is_none() {
                        self.jump_book=match self.aim(true).0 { Some(Object::Book(i))=>Some(i), _=>None };
                        self.airtime = f32::EPSILON;
                        self.sound("Jump",vec3(self.eye.x,0.02,self.eye.z));
                    }
                }
                if pressed(i,Key::E) { self.open_wheel(i.time); }
            });
        }
        // Project after applying the current frame's camera motion.
        #[cfg(any(windows,target_os="linux"))]
        self.desktop_tv_input(ctx, focused && !blocked && !menu_open && !cancel);
        self.task_lamp.reach=(self.task_lamp.reach+if self.task_lamp.dragging { dt*6. } else { -dt*8. }).clamp(0.,1.);
        if self.airtime>0. {
            let previous = self.jump_height();
            self.airtime += dt;
            let next = self.jump_height();
            self.eye.y += next-previous;
            if next<=0. {
                self.airtime=0.;
                self.jump_book=None;
                self.footfall=0.25;
                let floor=vec3(self.eye.x,0.02,self.eye.z);
                self.sound(if walk::rug(floor)>0.5 { "RugLand" } else { "Land" },floor);
            }
        }
        self.capture(ctx, !self.vr_active() && focused && !self.panel_open() && !self.chess.viewing() && (!blocked || menu_open)
            && !self.displays.choosing() && !self.pointer.native() && !self.pointer.phone());
        // Make room for the cup without leaving the launcher or the active app.
        let sipping=self.motion.as_ref().is_some_and(|m|m.action==Action::Drink);
        self.phone.tick(self.pointer.phone() && !sipping,self.displays.os.on(openani_os::Display::Phone),dt);
        // Continue a sound-linked gesture even if a menu opens during it.
        if self.motion.is_some() || self.kit.in_hand() || (!blocked && focused) { self.tick(dt); }
        if focused && !overlay {
            if let Some(at)=self.chess.tick(dt,self.apartment.awaiting_move()) { self.sound("BookSetDownDeskSoft",at); }
        }
        let aspect = rect.aspect_ratio().max(0.1);
        let fov = if self.pointer.panel().is_some() {
            2.*((0.89/aspect).max(0.34)/(self.eye.z+2.596)).atan()
        } else { self.phone.fov(self.settings.fov_degrees.to_radians(),aspect) };
        let editing=self.decor.visible && !self.vr_active();
        let (view_eye,matrix)=if editing { self.decor.camera(rect) }
            else if let control::Mode::System(i,_)=self.pointer {openani_os::camera(i,aspect)}
            else if self.tv.visible && self.tv.lampa() { tv::camera(aspect) }
            else { self.chess.camera(self.eye,self.rotation(),fov,aspect) };
        if table_view && focused && !overlay && !self.vr_active() { self.chess.input(ctx,rect,matrix); }
        let screens_visible=editing || self.home.sightline(view_eye,vec3(0.,1.23,-2.59),vec3(0.82,0.23,0.04));
        // The native CanvasTTY permission dialog temporarily owns keyboard focus.
        let cursor=if focused && (!self.pointer.phone() || self.phone.focus>=1.) {self.pointer.app()} else {None};
        #[cfg(all(windows,feature="vr"))]
        let cursor=if self.vr_active() && self.phone.held && self.displays.os.on(openani_os::Display::Phone) {
            Some(openani_os::Display::Phone)
        }else{cursor};
        self.displays.update(ctx,rect,matrix,(focused && screens_visible) || self.pointer.native(),cursor);
        if self.pointer.panel().is_some_and(|i| if self.system_cursor() {
            !self.displays.local(i) || self.seat!=Some(Object::Chair)
        } else {!self.displays.ready(i)}) {
            self.exit_monitor(ctx);
            self.wheel = None;
        }
        let (_,centre,half)=self.resident.volume(self.interactions.frame.as_deref());
        let agent=matrix*centre.extend(1.);
        let visible=(!editing || self.vr_active()) && (self.vr_active() || self.carry.is_some() || (agent.w > -0.75 && agent.x.abs()<agent.w+1.85
            && agent.y.abs()<agent.w+2.55 && self.home.sightline(view_eye,centre,half)));
        // Hands, held props and staged actions can still depend on off-camera anchors.
        let animate = visible || self.hand.is_some() || self.carry.is_some() || self.drink.service.is_some()
            || self.interactions.reserved() || self.busy_hand() || self.hammer.is_some();
        // Picking uses the previous pose. Include the reach of an outstretched
        // arm and a sprint step before switching to the exact CPU surface.
        let distance = ((self.eye - centre).abs() - half).max(Vec3::ZERO);
        let distant = distance.length_squared() > (self.settings.reach_m + 1.05).powi(2);
        // VR uses Rig::vr_skin_samples even at arm's length. Keep exact picking
        // for desktop input and any interaction carried across the mode switch.
        #[cfg(all(windows,feature="vr"))]
        let allow_skinning = distant || self.vr_near_skinning();
        #[cfg(not(all(windows,feature="vr")))]
        let allow_skinning = distant;
        let allow_skinning = allow_skinning && self.hand.is_none() && self.carry.is_none() && self.hammer.is_none();
        RoomView { rect, view_eye, matrix, visible, animate, allow_skinning, active, tv_input, overlay, panel, menu }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, view: RoomView, model: &Model,
        surface: Option<render::Surface<'_>>, turn: f32, dt: f32, change: Option<&mut super::avatar_change::Change>)
        -> Option<egui::Pos2> {
        let RoomView { rect, view_eye, matrix, visible, active, tv_input, overlay, panel, menu, .. } = view;
        let ctx = ui.ctx();
        let editing = self.decor.visible;
        let transform = self.avatar_transform(model,turn);
        self.body_space.update(model,transform,self.eye);
        self.slosh(dt);
        self.tick_smoke(dt);
        let right=self.rotation()*Vec3::X;
        self.drink.aligned=self.drink.service.is_some() && self.pour_aligned(model,transform);
        let pouring=self.drink.service.filter(|s| self.drink.aligned && (0.81..2.53).contains(&s.pour)).map(|_| self.cup());
        if let Some(a)=&mut self.audio {
            a.listener(self.eye,right);
            a.ambience(self.settings.hour.unwrap_or_else(render::hour),self.sash.abs(),self.curtain,&self.home,pouring,&self.water);
            self.speaker.update(&a.music);
        }
        let camera = self.rotation();
        if let Some(hand) = &mut self.hand {
            if hand.follow(model,transform,self.eye,camera,dt) {
                let cue=self.foley.begin(hand.target());
                if let (Some(a),Some(cue))=(&self.audio,cue) {
                    a.play(cue,hand.point);
                }
            }
        }
        if self.hand.as_ref().is_some_and(|h| !h.held && h.amount<=0.) { self.hand=None; }
        let backdrop=if editing { egui::Color32::from_rgb(33,38,47) } else { egui::Color32::from_rgb(112,160,197) };
        ui.painter().rect_filled(rect,0.,backdrop);
        let shutter=change.and_then(|c|c.room_shutter(ctx,model,transform,view_eye,self.resident.centre()))
            .filter(|_|visible);
        self.observe_room(model,transform,dt);
        #[cfg(all(windows,feature="vr"))]
        self.vr_contacted();
        #[cfg(all(windows,feature="vr"))]
        if self.vr_active(){
            self.vr_overlay(model,transform,ctx.input(|i|i.time));
        }
        let mirrored=self.renderer.paint(ui.painter(),rect,self,view_eye,matrix,model,transform,visible,surface,false,shutter);
        // The XR frame already includes its own overlays and projected censor.
        if mirrored { return None; }
        if visible { render::censor(ui.painter(),rect,model,matrix*transform); }
        if active && !editing { self.placement_hud(ui.painter(),rect,matrix); }
        if editing {
            self.decor.panel(ui,rect,panel);
        } else if self.tv.visible {
            if tv_input { self.tv.panel(ui,rect,panel,matrix); }
            else { self.tv.release_mouse(); }
        } else if self.chess.viewing() {
            if !overlay { self.chess.hud(ui,rect); }
        } else if self.speaker.visible {
            if let Some(a)=&self.audio { self.speaker.panel(ui,rect,&a.music, panel); }
        } else if self.pointer.phone() {
            self.phone_hud(ui,rect);
        } else if self.pointer.panel().is_some() && self.wheel.is_none() {
            self.monitor_hud(ui,rect,matrix);
        } else { self.hud(ui, rect, active); }
        if menu { self.menu_cursor } else { None }
    }
}

fn smooth(t: f32) -> f32 { t*t*(3.-2.*t) }

fn lean_pulse(t:f32)->f32 { (std::f32::consts::PI*smooth(t)).sin() }

// Exact critically damped step, independent of the frame interval.
fn follow(value:&mut Vec3,velocity:&mut Vec3,target:Vec3,rate:f32,dt:f32) {
    let offset=*value-target;
    let decay=(-rate*dt).exp();
    let speed=*velocity+rate*offset;
    *value=target+(offset+speed*dt)*decay;
    *velocity=(*velocity-speed*(rate*dt))*decay;
    debug_assert!(value.is_finite() && velocity.is_finite());
}

fn pressed(input: &egui::InputState, code: Key) -> bool {
    input.events.iter().any(|e| matches!(e,egui::Event::Key {
        key, pressed: true, repeat: false, ..
    } if *key==code))
}
