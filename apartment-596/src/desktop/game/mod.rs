pub(super) mod audio;
mod lounge;
mod dining;
mod furniture;
mod home;
#[cfg(all(target_os="windows",feature="room-dev"))] mod doortrace565;
mod bathprivacy203;
mod curtain_motion;
mod curtain_control;
mod panels110;
mod drag109;
mod primary181;
mod kitchen;
mod kitchen_fx;
mod fridge_stock;
mod beverages;
mod galley;
mod kitchen_heat88;
mod cookflow91;
mod kitchen_cold88;
mod recipe_hud;
mod prep101;
mod kitchen_cabinets;
mod fridge_note;
mod microwave;
mod dinner;
mod guest;
mod snacks;
mod appliances;
mod wardrobe_doors;
mod wardrobe_controls155;
mod rest;
mod bath;
mod bath_mixer254;
mod bath_focus265;
mod bathhandset205;
mod bathwater203_state;
mod bathwater_final49;
mod bathcomfort2;
mod bath_access192;
mod bath_bridge203;
mod bath_book204;
mod bathdaily203;
mod bathmakeup205;
mod bathkit204;
mod bathservice229;
mod bathliner204;
mod bathair203;
mod bathscreen2;
mod toilet202;
mod bath_towel204;
#[cfg(feature="room-dev")]
mod bath_walk2;
#[cfg(feature="room-dev")]
mod bath_final49_qa;
mod bath_warmer222;
mod bath_flow203;
mod bathlight192;
pub(in crate::ui) mod interactions;
mod decor;
mod tv;
mod chess;
mod drink;
mod placement;
mod free_placement;
mod kit;
mod lighting;
mod music;
mod render;
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) fn room_only547_allowed()->bool{render::room_only547_allowed()}
pub(crate) use render::frame_tail_app_update360;
#[cfg(feature="room-dev")]
pub(in crate::ui) fn diagnostic489_mode()->u8{render::timing486_mode()}
#[cfg(feature="room-dev")]
pub(in crate::ui) fn pack494_mode()->u8{render::pack494_mode()}
#[cfg(feature="room-dev")]
pub(in crate::ui) fn pack494_proof_leg()->Option<usize>{dynamic418::pack494_proof_leg()}
#[cfg(all(feature="room-dev",target_os="windows"))]
pub(super) fn small_qa_render_ready352()->bool {
    super::small346() && render::capture_stable_material()
}
mod liquid_cap127;
mod interior;
mod wheel;
mod screens;
#[cfg(target_os="windows")]
mod portal129;
mod openani_os;
mod phone;
mod phone_hand150;
mod walk;
mod navigation;
mod carry;
mod touch;
mod control;
mod flight;
mod entry_level;
mod actions;
mod apartment;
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
const FLOOR_PLANT: Vec3 = vec3(-2.073+furniture::FLOOR_PLANT_DX,0.38,-2.351+furniture::FLOOR_PLANT_DZ);
const BAGS: [Vec3;2] = [vec3(2.244,0.,-2.222),vec3(2.210,0.,-0.045)];
const TABLE: Vec3 = vec3(2.225,0.476,-1.105);
const SPEAKER: Vec3 = vec3(-1.088,0.886,-2.747);
const TOWER: Vec3 = vec3(-0.503,0.275,-2.389);
const POWER_BUTTON: Vec3 = vec3(TOWER.x-0.063,0.496,-2.123);

#[derive(Clone, Copy, PartialEq)]
enum Object {
    Chair, Mug, Curtain, Lamp, CeilingSwitch, Closet, ClosetRight, WardrobeShoe, WardrobeValet, Bed, Drawer(usize), Monitor(usize), Resident, Solid,
    Window(usize), Beanbag(usize), Desk, CoffeeTable, Game(usize), Book(usize), Speaker, Kit(usize), Cigarette, Tower,
    BedCabinet, BedsideLamp, Remote, Phone, MediaUnit,
    Door(usize), Light(usize), Entrance, Sofa, Kitchen, DiningTable, DiningChair(usize), Workbench, Television, Console,
    Fridge(usize), FridgeFood, Microwave(usize), Beverage(usize), BeverageSpot(usize), FreePlacement, LooseMeal(u8), Stove, Prep, Soup, Snack, Appliance(appliances::Tool), Tea(usize), Pan, Plate, Station(usize),
    Bath, Shower, BathHandset205, Toilet, VanityDrawer192(usize), BathDaily203(usize), BathMakeup205, BathService229, BathKit204(usize), BathLiner204, VanityTap192, BathCurtain192, BathTowel204, BathBridge203, BathGlass203, BathFan203, BathWarmer222, HallCurtain, KitchenCabinet(usize), FridgeNote(usize),
    StockFood(usize), FreezerTray(usize), StockLanding, BarFlavor(usize), Cookbook,
    WardrobeRail164, WardrobeBasket164,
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
    #[serde(skip)] TakeMeal, #[serde(skip)] PutMeal,
    #[serde(skip)] LatteArt(u8),
    #[serde(skip)] BlanketLap, #[serde(skip)] BlanketShoulders, #[serde(skip)] BlanketTent,
    #[serde(skip)] Uncover, #[serde(skip)] SwapThrow,
    #[serde(skip)] CoverGuest, #[serde(skip)] UncoverGuest,
    #[serde(skip)] OnShoulder, #[serde(skip)] AtFeet,
    #[serde(skip)] SitRim, #[serde(skip)] Soak, #[serde(skip)] InviteBath,
    #[serde(skip)] InviteDinner, #[serde(skip)] EndDinner, #[serde(skip)] OfferMeal, #[serde(skip)] OfferDrink,
    #[serde(skip)] FaceBath, #[serde(skip)] FrontBath,
    #[serde(skip)] ShowDucks, #[serde(skip)] HideDucks,
    #[serde(skip)] BathOutlet254(u8), #[serde(skip)] BathTemp258(bool), #[serde(skip)] BathRoute203, #[serde(skip)] BathFlow203, #[serde(skip)] BathHeat203, #[serde(skip)] BathDrain203, #[serde(skip)] BathEvening251,
    #[serde(skip)] BathDose258(u8),
    #[serde(skip)] BathHalf254, #[serde(skip)] BathFull254, #[serde(skip)] BathFillStop254, #[serde(skip)] BathAutoDrain254,
    #[serde(skip)] AskTowel204, #[serde(skip)] AcceptTowel204, #[serde(skip)] ReturnTowel204,
    #[serde(skip)] UseTowel225, #[serde(skip)] HangTowel225, #[serde(skip)] BasketTowel225, #[serde(skip)] LineBasketTowel254, #[serde(skip)] RecoverTowel225, #[serde(skip)] BathWait226, #[serde(skip)] BathDismiss226, #[serde(skip)] BathLeave226,
    #[serde(skip)] BathTask192(bool), #[serde(skip)] BathNight192(bool),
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
            LatteArt(_)=>galley::latte_art_label(self),
            TakeMeal => ("Взять посуду","Pick up dish"),
            PutMeal => ("Поставить посуду","Set down dish"),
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
            OnShoulder => ("Голова на плече","Head on shoulder"),
            AtFeet => ("Лечь в ногах","Lie at my feet"),
            SitRim => ("Сесть на край","Sit on rim"),
            Soak => ("Лечь в пену","Take a bubble bath"),
            InviteBath => ("Позвать в ванну","Invite to bathe"),
            InviteDinner => ("Позвать за стол","Invite to dinner"),
            EndDinner => ("Завершить ужин","End dinner"),
            OfferMeal => ("Предложить блюдо","Offer meal"),
            OfferDrink => ("Предложить напиток","Offer drink"),
            FaceBath => ("Вдвоём напротив","Face each other"),
            ShowDucks => ("Добавить уточек","Add ducks"),
            HideDucks => ("Убрать уточек","Remove ducks"),
            TakeDuck(0) => ("Взять утку","Pick up duck"),
            TakeDuck(_) => ("Взять утёнка","Pick up duckling"),
            BathOutlet254(_) | BathRoute203 => ("Источник воды","Water outlet"),
            BathTemp258(true)=>("Теплее на 1 °C","Warmer by 1 °C"),
            BathTemp258(false)=>("Холоднее на 1 °C","Cooler by 1 °C"),
            BathFlow203 => ("Напор воды","Water pressure"),
            BathHeat203 => ("Температура","Temperature"),
            BathDrain203 => ("Слив","Drain"),
            BathEvening251 => ("Вечерняя ванна","Evening bath"),
            BathDose258(0) => ("Добавить морскую соль","Add sea salt"),
            BathDose258(_) => ("Добавить пену юдзу","Add yuzu bubble bath"),
            BathHalf254 => ("Набрать половину","Fill halfway"),
            BathFull254 => ("Набрать полную","Fill tub"),
            BathFillStop254 => ("Остановить набор","Stop filling"),
            BathAutoDrain254 => ("Автослив после выхода","Auto drain on exit"),
            AskTowel204=>("Попросить полотенце","Ask for a towel"),
            UseTowel225=>("Вытереться банным полотенцем","Dry off with bath towel"),
            HangTowel225=>("Повесить полотенце","Hang towel to dry"),
            BasketTowel225=>("Положить в корзину","Put towel in hamper"),
            LineBasketTowel254=>("Вернуть мешок и положить","Line hamper and put towel in"),
            RecoverTowel225=>("Забрать полотенце","Take towel back"),
            AcceptTowel204=>("Взять полотенце","Take towel"),
            BathWait226=>("Попросить подождать","Ask to wait"),
    BathDismiss226=>("Сказать: позову позже","Tell them to go"),
    BathLeave226=>("Оставь полотенце на полке","Leave the towel on the shelf"),
    ReturnTowel204=>("Вернуть полотенце","Return towel"),
            BathTask192(true) => ("Свет зеркала вкл.","Mirror light on"),
            BathTask192(false) => ("Свет зеркала выкл.","Mirror light off"),
            BathNight192(true) => ("Ночник вкл.","Night light on"),
            BathNight192(false) => ("Ночник выкл.","Night light off"),
            TossDuck(_) => ("Бросить в ванну","Toss into tub"),
        };
        if russian() { ru } else { en }
    }
}

pub(super) fn russian() -> bool { super::i18n::language() == crate::profile::UiLanguage::Ru }

pub(super) struct RoomView {
    rect: egui::Rect,
    view_eye: Vec3,
    matrix: Mat4,
    visible: bool,
    pub(super) animate: bool,
    pub(super) distant: bool,
    active: bool,
    grip_enabled163: bool,
    tv_input: bool,
    overlay: bool,
    panel: bool,
    menu: bool,
}

pub(super) struct Room {
    pub(super) desktop_options:crate::profile::DesktopTransition,
    #[cfg(target_os="windows")]
    portal:portal129::Portal,
    settings: settings::Settings,
    scripts: Vec<actions::Script>,
    interactions: interactions::Controller,
    steps: std::collections::VecDeque<actions::Step>,
    // The navigation state exists before the user imports a character.
    pub(super) has_resident: bool,
    resident: walk::Resident,
    apartment: apartment::Life,
    home: home::Home,
    kitchen: kitchen::Kitchen,
    water: bath::Water,
    pub(super) bath_memory2:bool,
    pub(super) bath_preset251:bool,
    pub(super) bath_quiet2:bool,
    pub(super) bath_textiles2:u8,
    bath_access192: bath_access192::State,
    bath_bridge203:bool,
    book_204:bath_book204::Site,
    book_read258:bool,
    book_spread258:u8,
    book_dest204:bath_book204::Site,
    bath_daily203: bathdaily203::State,
    bath_makeup205: bathmakeup205::State,
    bath_kit204: bathkit204::State,
    bath_service229:bathservice229::Service,
    bath_liner204: bathliner204::Liner,
    bath_air203: bathair203::Air,
    toilet202:toilet202::State,
    bath_towel204:bath_towel204::State,
    bath_warmer222:bath_warmer222::Warmer222,
    bath_flow203:bath_flow203::State,
    decor: decor::Decor,
    pub(super) time: crate::profile::RoomTime,
    pub(super) rain: bool,
    pub(super) auto_eye: bool,
    pub(super) indirect_mode:u16,
    visual_rain: Option<f32>,
    // Displayed light transitions independently of logical clock and audio.
    visual_time: Option<(f32,f32,f32)>,
    visual_levels: Option<[f32;6]>,
    pub(super) show_crosshair: bool,
    pub(super) show_interaction_hints: bool,
    pub(super) hint_theme113:u8,
    pub(super) guide_mode112:u8, pub(super) hint_scale112:u8, pub(super) hint_alpha112:u8,
    pub(super) show_interaction_keys: bool,
    pub(super) show_interaction_objectives: bool,
    pub(super) msaa: u16,
    pub(super) anisotropy: u16,
    pub(super) texture_quality: u16,
    pub(super) shadow_quality: u16,
    pub(super) contact_shadows158: u16,
    pub(super) kitchen_effects: u16,
    pub(super) render_scale: u16,
    pub(super) vsync: bool,
    pub(super) fullscreen: bool,
    tv: tv::Tv,
    carry: Option<carry::Carry>,
    can_lift: bool,
    can_serve: bool,
    hand: Option<touch::Hand>,
    hammer: Option<(Vec3, f32, f32)>,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    flight: Option<flight::Flight>,
    seat: Option<Object>,
    standing: Vec3,
    footfall: f32,
    airtime: f32,
    jump_book: Option<usize>,
    step_side: f32,
    hips: Vec3,
    sitting: f32,
    recline: f32,
    bed_turn:f32, bed_goal:f32, duvet:f32, covered:bool, sleep_fade:f32, sleep_from:f32, waking:bool,
    invite: bool,
    on_bed: bool,
    wheel: Option<Object>,
    captured: bool,
    pulled: bool,
    chair: f32,
    dining: [f32;2],
    closed: bool,
    curtain: f32,
    curtain_from:f32,
    bedroom_curtain_follow:curtain_motion::Follow,
    bedroom_curtain_air:f32,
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
    closet_right_open: bool,
    closet_right_slide: f32,
    wardrobe_shoe_open: bool,
    wardrobe_shoe_slide: f32,
    wardrobe_valet_open: bool,
    wardrobe_valet_slide: f32,
    browse_goal: f32, browse_amount: f32,
    wardrobe_pending: Option<(Object,bool)>,
    slide: f32,
    drawers: [f32;3],
    rumpled152:f32,
    tidy152:bool,
    evening152: Option<(bool,bool,bool,[f32;2])>,
    lamp: bool,
    bedside_on115: bool,
    bedside_level115: f32,
    task_lamp: lighting::TaskLamp,
    drag109: drag109::Drag,
    #[cfg(target_os="windows")]
    input_primary181: primary181::NativePrimary,
    pub(super) interaction_camera_assist:bool,
    ceiling: bool,
    moved: bool,
    mug: f32,
    motion: Option<Motion>,
    stand_requested: bool,
    selection: wheel::Selection,
    bath_kit_aim258: Option<Object>,
    displays: screens::Displays,
    pointer: control::Mode,
    desk_view138: Option<(f32,f32)>,
    desk_zoom138: bool,
    desk_rig141: [[f32;2];2],
    desk_wait_release138: bool,
    audio: Option<audio::Audio>,
    foley: touch::Foley,
    renderer: render::Renderer,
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
            has_resident: false,
            resident: Default::default(),
            interactions: Default::default(),
            apartment: Default::default(),
            home: Default::default(), decor: Default::default(), tv: Default::default(),
            desktop_options:Default::default(),
            #[cfg(target_os="windows")]
            portal:Default::default(),
            time: Default::default(), rain:false, auto_eye:false, indirect_mode:1, visual_rain:None, visual_time:None, visual_levels:None, show_crosshair:true, show_interaction_hints:true, hint_theme113:crate::profile::default_hint_theme(),guide_mode112:1,hint_scale112:100,hint_alpha112:100,show_interaction_keys:false, show_interaction_objectives:true, msaa:2, anisotropy:16, texture_quality:100, shadow_quality:2048, contact_shadows158:1, kitchen_effects:2, render_scale:100, vsync:true, fullscreen:false,
            water:Default::default(),
            bath_memory2:true,bath_preset251:false,bath_quiet2:false,bath_textiles2:0,
            bath_access192: Default::default(), bath_bridge203:false, book_204:Default::default(), book_read258:false,book_spread258:0, book_dest204:Default::default(), bath_daily203:Default::default(), bath_makeup205:Default::default(), bath_kit204:Default::default(), bath_service229:Default::default(), bath_liner204:Default::default(), bath_air203: Default::default(), toilet202:Default::default(), bath_towel204:Default::default(), bath_warmer222:Default::default(), bath_flow203:Default::default(), kitchen:Default::default(),
            carry: None, can_lift: false, can_serve:false,
            hand: None,
            hammer: None,
            eye: flight::SPAWN, yaw: 0., pitch: -0.21, flight: None,
            seat: None, standing: Vec3::ZERO, wheel: None, captured: false,
            footfall: 0.61, step_side: 1., airtime: 0., jump_book:None,
            hips: Vec3::ZERO, sitting: 0., recline: 0.,bed_turn:0.,bed_goal:0.,duvet:0.,covered:true,sleep_fade:0.,sleep_from:2.,waking:false, invite: false, on_bed: false, drawers: [0.;3],
            pulled: false, chair: 0., dining:[0.;2], closed: false, curtain: 0.,
            curtain_from:0., bedroom_curtain_follow:Default::default(), bedroom_curtain_air:0.,
            sash: 0., latch: 0., clock: 0., game_box: None,
            chess: Default::default(),
            drink: Default::default(), kit: Default::default(), speaker: Default::default(),
            body_space:Default::default(),
            remote: Default::default(),
            phone: Default::default(),
            closet_open: false, closet_right_open: false, closet_right_slide: 0.,
            wardrobe_shoe_open: false, wardrobe_shoe_slide: 0., wardrobe_valet_open:false, wardrobe_valet_slide:0., browse_goal:0., browse_amount:0., wardrobe_pending: None,
            slide: 0., rumpled152:0., tidy152:true, evening152:None, lamp: false, bedside_on115:false, bedside_level115:0., ceiling: false, moved: false, mug: 0.,
            task_lamp: Default::default(),
            drag109: Default::default(),
            #[cfg(target_os="windows")]
            input_primary181: Default::default(),
            interaction_camera_assist:true,
            motion: None, stand_requested: false, selection: Default::default(), bath_kit_aim258: None,
            pointer: Default::default(), desk_view138:None, desk_zoom138:false, desk_rig141:[[0.;2];2], desk_wait_release138:false,
            #[cfg(feature = "room-dev")]
            reload: Default::default(),
            displays: Default::default(), audio: None, foley:Default::default(),
            renderer: Default::default(), menu_cursor: None, previous_pointer: None,
        }
    }
}

// Exact idle axis elision: collision predicate has no mutations; if proposed eye
// has identical bits, accepting or rejecting it cannot change player position.
// Preserve signed-zero/NaN behavior and existing order for every changed eye.
#[inline]
fn walk_axis376(eye:Vec3, delta:Vec3, walkable:impl FnOnce(Vec3)->bool)->Vec3 {
    let proposed=eye+delta;
    if proposed.to_array().map(f32::to_bits)==eye.to_array().map(f32::to_bits) {return eye;}
    if walkable(proposed){proposed}else{eye}
}

pub(super) use render::BenchmarkStatus;
impl Room {
    pub(super) fn benchmark_start(&self){self.renderer.benchmark_start();}
    pub(super) fn benchmark_status(&self)->BenchmarkStatus{self.renderer.benchmark_status()}
    pub(super) fn effective_hour(&self) -> f32 {
        if self.sleep_fade>=1. && !self.waking {
            let hours=(12.-self.sleep_from).rem_euclid(24.);
            return (self.sleep_from+hours*smooth(((self.sleep_fade-1.)/1.6).clamp(0.,1.))).rem_euclid(24.);
        }
        self.time.resolve(self.settings.hour, render::hour)
    }

    pub(super) fn visual_hour(&self)->f32 {
        let target=self.effective_hour();
        if self.sleep_fade>=1. && !self.waking {return target;}
        self.visual_time.map_or(target,|(from,to,progress)| {
            if progress>=1. {to} else {
                let delta=(to-from+12.).rem_euclid(24.)-12.;
                (from+delta*smooth(progress)).rem_euclid(24.)
            }
        })
    }
    const BEDSIDE_SWITCH115:Vec3=vec3(-2.70029,1.340,1.90482);
    fn lamp_targets(&self)->[f32;6] {
        [self.lamp,self.ceiling,self.home.lights[0],self.home.lights[1],self.home.lights[2],self.home.lights[3]].map(|on|if on {1.}else{0.})
    }
    pub(super) fn visual_light_levels(&self)->[f32;6] {
        self.visual_levels.unwrap_or_else(||self.lamp_targets())
    }
    fn visual_rain(&self)->f32 {self.visual_rain.unwrap_or(if self.rain{1.}else{0.})}
    fn tick_visual_lighting(&mut self,dt:f32) {
        let rain=if self.rain{1.}else{0.};
        let current=self.visual_rain();
        self.visual_rain=Some(current+(rain-current)*(dt.max(0.)*1.65).min(1.));
        let goal=self.effective_hour();
        if self.sleep_fade>=1. && !self.waking {self.visual_time=Some((goal,goal,1.));}
        else if let Some((from,to,progress))=self.visual_time {
            if (to-goal).abs()>0.00005 {
                let now=self.visual_hour();
                self.visual_time=Some((now,goal,0.));
            } else {self.visual_time=Some((from,to,(progress+dt.max(0.)/0.85).min(1.)));}
        } else {self.visual_time=Some((goal,goal,1.));}
        let bedside=if self.bedside_on115 {1.}else{0.};
        self.bedside_level115+=(bedside-self.bedside_level115).clamp(-dt.max(0.)/0.2,dt.max(0.)/0.2);
        let goal=self.lamp_targets();
        if let Some(levels)=&mut self.visual_levels {
            for (v,g) in levels.iter_mut().zip(goal) {
                *v+=(g-*v).clamp(-dt.max(0.)/0.12,dt.max(0.)/0.12);
            }
        } else {self.visual_levels=Some(goal);}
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

    fn resting_solo(&self)->bool {
        self.seat==Some(Object::Bed) && self.recline>=0.999 && !self.invite && !self.interactions.reserved()
            && self.motion.is_none() && self.resident.bed<=0.
    }

    fn bed_update(&mut self,dt:f32) {
        let solo=self.resting_solo();
        if !solo {
            self.bed_goal=0.;
            self.waking=false;
            self.sleep_fade=0.;
            self.covered=true;
        }
        if solo {self.tidy152=false;}
        let folds=if self.tidy152 || self.seat==Some(Object::Bed) || self.resident.resting {0.}else{1.};
        self.rumpled152+=(folds-self.rumpled152).clamp(-dt,dt);
        let amount=if solo && self.covered {1.} else {0.};
        let rate=if solo {1.1} else {2.4};
        self.duvet+=(amount-self.duvet).clamp(-dt*rate,dt*rate);
        let old=self.bed_turn;
        let step=if solo {dt*1.28} else {dt*3.};
        self.bed_turn+=(self.bed_goal-old).clamp(-step,step);
        if solo {
            let bias=|q:f32| (q*std::f32::consts::FRAC_PI_2).sin();
            self.yaw-=(bias(self.bed_turn)-bias(old))*1.24;
            self.pitch-=0.39*((self.bed_turn*std::f32::consts::PI).cos()-(old*std::f32::consts::PI).cos())*-0.5;
            self.eye=self.bed_eye();
        }
        if self.sleep_fade>0. {
            if self.waking {
                self.sleep_fade=(self.sleep_fade-dt*0.58).max(0.);
                if self.sleep_fade==0. {self.waking=false;}
            }else{
                self.sleep_fade+=dt*0.67;
                if self.sleep_fade>=2.6 {
                    self.time=crate::profile::RoomTime::Day;
                    self.waking=true;
                    self.sleep_fade=1.;
                }
            }
        }
    }

    fn bed_eye(&self) -> Vec3 {
        let tilt = smooth(((self.recline-0.44)/0.56).clamp(0.,1.))*1.48
            -0.115*lean_pulse((self.recline/0.58).min(1.));
        let (height,offset)=if self.on_sofa() {(0.583,vec3(0.,0.622,-0.022))}
            else {(0.72,vec3(0.,0.624,-0.092))};
        let angle=self.bed_turn*std::f32::consts::FRAC_PI_2;
        let eye=self.body_pose().transform_point3(Vec3::Y*height+Quat::from_rotation_x(tilt)*offset);
        if self.on_sofa() || self.invite {return eye;}
        // The mattress/pillow support the head, not the hip pivot. Keep the
        // eyes above the pillow and the neckline, even when turning prone.
        let settle=smooth(((self.recline-0.70)/0.30).clamp(0.,1.));
        eye+settle*vec3(0.082*angle.sin(),0.126+0.032*angle.sin().abs()+0.012*(1.-angle.cos()),0.075-0.016*(1.-angle.cos()))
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
            (Monitor(0), vec3(-0.42,0.905,-2.716),vec3(0.062,0.107,0.044)),
            (Monitor(1), vec3(0.42,0.905,-2.716),vec3(0.062,0.107,0.044)),
            (Mug, self.surface_cup239(self.drink.place), vec3(0.105,0.078,0.09)),
            (Lamp, vec3(-0.91,0.804,-2.39), vec3(0.128,0.034,0.124)),
            (Shower, self.shower_grip202(),if self.shower_inside202(){vec3(0.023,0.043,0.043)}else{vec3(0.048,0.083,0.112)}),
            (Toilet, Self::TOILET_FLUSH192-Vec3::Y*0.003, vec3(0.050,0.006,0.052)),
            (CeilingSwitch, WALL_SWITCH, vec3(0.105,0.135,0.035)),
            (Curtain, vec3(-2.732,1.69,-2.75+drape), vec3(0.118,0.99,drape)),
            (Curtain, vec3(-2.732,1.69,-0.45-drape), vec3(0.118,0.99,drape)),
            (Window(0),self.window_panel(0),vec3(0.027,0.84,0.498)),
            (Window(1),self.window_panel(1),vec3(0.027,0.84,0.498)),
            (Speaker, SPEAKER,vec3(0.112,0.106,0.112)),
            (Tower, TOWER,vec3(0.132,0.275,0.266)),
            (Solid, FLOOR_PLANT, vec3(0.227,0.38,0.227)),
            (Solid, vec3(-0.863,0.489,-2.45), vec3(0.211,0.21,0.325)),
            (Cookbook, recipe_hud::BOOK_CENTRE, recipe_hud::BOOK_HALF),
            (Solid, vec3(4.202,0.169,6.203), vec3(0.119,0.169,0.137)),  // dry-nook hamper; walk envelope
            drawer(0), drawer(1), drawer(2),
        ].into_iter()
            .chain(self.has_resident.then(|| self.resident.volume(self.interactions.frame.as_deref())))
            .chain(furniture::SLOTS.iter().map(move |slot|slot.volume(self)))
            .chain(self.home.volumes())
            .chain(self.bath192_volumes())
            .chain(self.kitchen.volumes()).chain(self.kitchen.galley.loose_volumes())
    }

    fn wardrobe_part(obj:Object) -> Option<wardrobe_doors::Part> {
        use wardrobe_doors::Part::*;
        match obj { Object::Closet=>Some(Left),Object::ClosetRight=>Some(Right),
            Object::WardrobeShoe=>Some(Shoe),Object::WardrobeValet=>Some(Valet), _=>None }
    }

    fn wardrobe_object(part:wardrobe_doors::Part) -> Object {
        use wardrobe_doors::Part::*;
        match part {Left=>Object::Closet,Right=>Object::ClosetRight,Shoe=>Object::WardrobeShoe,Valet=>Object::WardrobeValet}
    }

    fn wardrobe_grip(&self,obj:Object) -> Vec3 {
        match obj {
            Object::ClosetRight=>vec3(2.115,1.14,2.508-self.closet_right_slide),
            Object::WardrobeValet=>vec3(2.351-0.213*self.wardrobe_valet_slide,0.971,1.409),
            Object::WardrobeShoe=>vec3(2.266-0.20*self.wardrobe_shoe_slide,0.287,2.205),
            _=>vec3(2.011,1.14,0.832+self.slide),
        }
    }

    pub(in crate::ui) fn desk_rig141(&self)->[[f32;2];2]{self.desk_rig141}
    pub(in crate::ui) fn set_desk_rig141(&mut self,rig:[[f32;2];2]){
        self.desk_rig141=rig.map(|[height,tilt]|[
            if height.is_finite(){height.clamp(0.,0.075)}else{0.},
            if tilt.is_finite(){tilt.clamp(-9.,9.)}else{0.},
        ]);
    }
    pub(super) fn desk_matrix141(&self,i:usize,blend:f32)->Mat4{
        let [height,tilt]=self.desk_rig141[i];
        if height==0. && tilt==0. {return Mat4::IDENTITY;}
        let pivot=vec3(control::center_x(i),1.22,-2.68);
        Mat4::from_translation(pivot+Vec3::Y*height*blend)
            *Mat4::from_rotation_x(tilt.to_radians()*blend)
            *Mat4::from_translation(-pivot)
    }
    pub(in crate::ui) fn desk_brightness140(&self)->[f32;2]{self.displays.brightness}
    pub(in crate::ui) fn set_desk_brightness140(&mut self,v:[f32;2]){
        self.displays.brightness=v.map(|x|if x.is_finite(){x.clamp(0.25,1.)}else{1.});
    }
    fn toggle_evening152(&mut self){
            if let Some((lamp,ceiling,bedside,brightness))=self.evening152.take(){
                self.lamp=lamp;
                self.ceiling=ceiling;
                self.bedside_on115=bedside;
                self.displays.brightness=brightness;
            }else{
                self.evening152=Some((self.lamp,self.ceiling,self.bedside_on115,self.displays.brightness));
                self.lamp=false;
                self.ceiling=false;
                self.bedside_on115=true;
                self.displays.brightness=self.displays.brightness.map(|v|v.min(0.38));
            }
    }
    pub(in crate::ui) fn desk_display_settings140(&mut self, ui:&mut egui::Ui) {
        ui.label(if russian() {"Наведи на стойку: Alt + колесо — высота, Alt + Shift + колесо — наклон."}
            else{"Aim at the stand: Alt + wheel adjusts height; Alt + Shift + wheel tilts."});
        ui.horizontal_wrapped(|ui|{
            let mut private=self.displays.private();
            if ui.checkbox(&mut private,if russian() {"Не показывать рабочий стол"}else{"Pause desktop sharing"}).changed(){
                self.exit_monitor(ui.ctx());
                self.displays.set_private(private);
            }
            if ui.button(if russian() {"Поменять экраны местами"}else{"Swap displays"}).clicked(){
                self.exit_monitor(ui.ctx());
                self.displays.swap_roles();
                #[cfg(target_os="windows")]
                {self.swap_portal_side140();}
            }
        });
        let evening=self.evening152.is_some();
        if ui.selectable_label(evening,if russian() {"Вечер"}else{"Evening"}).clicked(){
            self.toggle_evening152();
        }
        for i in 0..2{
            ui.horizontal_wrapped(|ui|{
                let mut role=self.displays.role(i);
                let names=if russian(){["Выкл.","OpenANI OS","Рабочий стол","Часы"]}
                    else{["Off","OpenANI OS","Desktop","Clock"]};
                egui::ComboBox::from_id_salt(("desk-role140",i))
                    .selected_text(names[role as usize])
                    .show_ui(ui,|ui|{
                        for (n,label) in names.into_iter().enumerate(){
                            ui.add_enabled_ui(n!=2 || !self.displays.private(),|ui|{
                                ui.selectable_value(&mut role,n as u8,label);
                            });
                        }
                    });
                if role!=self.displays.role(i){
                    self.exit_monitor(ui.ctx());
                    self.displays.set_role(i,role);
                }
                ui.label(if i==0 {if russian() {"Слева"}else{"Left"}}else if russian() {"Справа"}else{"Right"});
                ui.add(egui::Slider::new(&mut self.displays.brightness[i],0.25..=1.0)
                    .text(if russian() {"Яркость"}else{"Brightness"}));
                if ui.button(if russian() {"Сброс"}else{"Reset"}).clicked(){self.desk_rig141[i]=[0.;2];}
            });
            ui.horizontal_wrapped(|ui|{
                ui.add(egui::Slider::new(&mut self.desk_rig141[i][0],0.0..=0.075)
                    .text(if russian() {"Высота"}else{"Height"}).fixed_decimals(3));
                ui.add(egui::Slider::new(&mut self.desk_rig141[i][1],-9.0..=9.0)
                    .text(if russian() {"Наклон"}else{"Tilt"}).suffix("°"));
            });
        }
    }

    fn aim(&self, include_resident: bool) -> (Option<Object>,f32) {
        let ray=self.rotation()*Vec3::NEG_Z;
        let (hit,t)=self.aim_along(self.eye,ray,include_resident,self.settings.reach_m);
        if let (Some(Object::BathKit204(new @ 2..=4)),Some(Object::BathKit204(old @ 2..=4)))=(hit,self.bath_kit_aim258) {
            if old!=new && !self.bath_kit204_busy() && self.bath_kit204_can(old) && self.bath_kit204_can(new) {
                let (p,half)=self.bath_kit204_anchor(old);
                // A nearer physical target blocks; a tiny fringe merely bridges
                // genuine aim jitter, never a separate target or an occluder.
                if let Some(d)=bath_focus265::sleeve(self.eye,ray,p,half,t,self.settings.reach_m){
                    return (Some(Object::BathKit204(old)),d);
                }
            }
        }
        (hit,t)
    }

    // Authored room occluders shared with the interaction ray. The second
    // ray is needed only when a semantic handle lies off the original ray.
    fn aim_along(&self,origin:Vec3,ray:Vec3,include_resident:bool,limit:f32)->(Option<Object>,f32){
        let mut nearest = limit;
        let mut hit = None;
        let mut probe = |obj,center:Vec3,half:Vec3| {
                        let (origin,ray)=if let Some(i)=(match obj{Object::Monitor(i) if center.y>1.=>Some(i),_=>None}) {
                let inv=self.desk_matrix141(i,1.).inverse();
                (inv.transform_point3(origin),inv.transform_vector3(ray))
            }else{(origin,ray)};
            let a = (center - half - origin) / ray;
            let b = (center + half - origin) / ray;
            let t = a.min(b).max_element().max(0.);
            if t < nearest && t <= a.max(b).min_element() {
                nearest = t;
                hit = Some(obj);
            }
        };
        for (obj, center, half) in self.volumes() {
            if obj==Object::Shower && !self.shower_inside202(){
                if self.handset_sight205(origin,ray){for (p,h) in bath_mixer254::PARTS {probe(obj,p,h);}}
                continue;
            }
            if obj==Object::Solid && (center-vec3(4.881,0.472,6.658)).length_squared()<1.0e-8
                && (self.bath_kit204_can(5) || self.cotton_wipe254() && self.bath_kit204_can(1)) && ray.y< -0.02
            {
                let (pin,h)=self.bath_kit204_anchor(if self.cotton_wipe254(){1}else{5});
                let t=(pin.y-origin.y)/ray.y;
                let at=origin+ray*t;
                // The authored broad vanity solid stands 56 mm above the
                // real countertop in this front-left spot. Only this exact
                // tube ray uses the actual slab, all other probes stay intact.
                if t>0. && t<limit && (at.x-pin.x).abs()<=h.x && (at.z-pin.z).abs()<=h.z {
                    probe(obj,vec3(4.881,0.850,6.658),vec3(0.481,0.038,0.269));
                    probe(obj,vec3(4.881,0.457,6.658),vec3(0.481,0.355,0.269));
                    continue;
                }
            }
            if bathservice229::debug_action254() && obj==Object::Solid && (center-vec3(4.881,0.472,6.658)).length_squared()<1.0e-8 && ray.x< -0.015 {
                let h=(bathservice229::PIN.x-origin.x)/ray.x;
                let p=origin+ray*h;
                if h>0. && (p.y-bathservice229::PIN.y).abs()<0.053 && (p.z-bathservice229::PIN.z).abs()<0.025 {
                    // In this narrow sightline only, use the real cabinet and
                    // slab skin; the full vanity volume remains a walk obstacle.
                    probe(obj,vec3(4.881,0.889,6.658),vec3(0.481,0.077,0.269));
                    probe(obj,vec3(4.870,0.520,6.677),vec3(0.471,0.293,0.249));
                    continue;
                }
            }
            if obj==Object::Solid && (center-vec3(4.202,0.169,6.203)).length_squared()<1.0e-8 {
                // Walk with the full obstacle; only the real walls/base block aim.
                for x in [4.089,4.315]{probe(obj,vec3(x,0.169,6.203),vec3(0.006,0.169,0.137));}
                for z in [6.072,6.334]{probe(obj,vec3(4.202,0.169,z),vec3(0.119,0.169,0.006));}
                probe(obj,vec3(4.202,0.012,6.203),vec3(0.119,0.012,0.137));
                continue;
            }
            if obj==Object::Prep && (self.kitchen.stock.held.is_some() || self.kitchen.stock.board_busy()){continue;}
            if Some(obj)==self.seat || (!include_resident && obj==Object::Resident)
                || (obj==Object::Mug && self.drink.held) { continue; }
            // The open drawer is hollow. Its front still occludes the contents from below.
            if obj==Object::Toilet {
                if let Some(found)=toilet202::pick254(origin,ray,limit,self.toilet202.pose()){
                    probe(obj,origin+ray*found.t,Vec3::splat(0.00002));
                }
            } else if obj==Object::Closet {
                // Preserve the body collision, but aim at the real leaves and their handles.
                probe(Object::Closet,vec3(2.06,1.158,1.162+self.slide),vec3(0.046,1.070,0.507));
                probe(Object::Closet,self.wardrobe_grip(Object::Closet),vec3(0.040,0.105,0.057));
                probe(Object::ClosetRight,vec3(2.147,1.158,2.170-self.closet_right_slide),vec3(0.047,1.068,0.507));
                probe(Object::ClosetRight,self.wardrobe_grip(Object::ClosetRight),vec3(0.030,0.105,0.057));
                // A recessed jamb in the exposed bay stays selectable if the
                // back-track grip is hidden behind the other leaf.
                if self.closet_right_open && self.closet_right_slide>=wardrobe_doors::SETTLED {
                    probe(Object::ClosetRight,vec3(2.235,1.16,2.62),vec3(0.024,0.86,0.055));
                    probe(Object::WardrobeShoe,self.wardrobe_grip(Object::WardrobeShoe),vec3(0.050,0.086,0.23));
                }
                if self.closet_open && self.slide>=wardrobe_doors::SETTLED {
                    probe(Object::WardrobeValet,self.wardrobe_grip(Object::WardrobeValet),vec3(0.033,0.039,0.181));
                    probe(Object::Closet,vec3(2.235,1.16,0.709),vec3(0.024,0.86,0.051));
                }
            } else if obj==Object::Solid && (center-kitchen::FRIDGE_BODY).length_squared()<0.000001 {
                // The refrigerator collision stays solid for walking, but an open
                // door exposes actual shelves. Aim at the case walls instead of
                // the entire invisible collision box.
                probe(Object::Solid,kitchen::fridge(vec3(-3.855,1.055,4.217)),vec3(0.032,0.96,0.37));
                for z in [3.846,4.589] {
                    probe(Object::Solid,kitchen::fridge(vec3(-3.524,1.056,z)),vec3(0.323,0.959,0.014));
                }
                for y in [0.117,2.000] {
                    probe(Object::Solid,kitchen::fridge(vec3(-3.50,y,4.217)),vec3(0.327,0.01,0.373));
                }
                // Tighten the freezer/upper separator to the baked
                // Kitchen meshes 99/100; no phantom 18 mm ledge in front.
                probe(Object::Solid,vec3(-3.5085,0.788,3.868),vec3(0.3175,0.017,0.376));
            } else if obj==Object::Solid && (center-microwave::BODY).length_squared()<0.000001 {
                // Narrow casing walls and bezel, rather than a solid target
                // intercepting rays aimed through the open microwave aperture.
                probe(obj,vec3(-3.803,1.3485,4.585),vec3(0.033,0.1795,0.195));
                for z in [4.414,4.755] {
                    probe(obj,vec3(-3.668,1.388,z),vec3(0.171,0.140,0.025));
                }
                probe(obj,vec3(-3.668,1.513,4.585),vec3(0.171,0.015,0.146));
                probe(obj,vec3(-3.674,1.211,4.585),vec3(0.158,0.042,0.195));
            } else if obj==Object::Kitchen {
                // Keep the kitchen body for walking/navigation, while the
                // ray sees the real opening under the sink and not an invisible door.
                let lo=center-half;
                let hi=center+half;
                let faces=[
                    // The real cabinet cavity is open. Retain its collision
                    // for walking, but use the jambs, shelf and back for aim.
                    (lo,vec3(hi.x,hi.y,4.341)),
                    (vec3(lo.x,lo.y,4.674),vec3(hi.x,hi.y,5.313)),
                    (vec3(lo.x,lo.y,4.341),vec3(hi.x,0.148,4.674)),
                    (vec3(lo.x,0.843,4.341),vec3(hi.x,hi.y,4.674)),
                    (vec3(lo.x,0.462,4.341),vec3(-3.330,0.483,4.674)),
                    (vec3(lo.x,0.148,4.341),vec3(-3.867,0.843,4.674)),
                    (vec3(lo.x,lo.y,5.915),vec3(hi.x,hi.y,7.757)),
                    (vec3(lo.x,lo.y,8.359),hi),
                    (vec3(lo.x,0.86,7.757),vec3(hi.x,hi.y,8.359)),
                    (vec3(lo.x,lo.y,7.757),vec3(hi.x,0.121,8.359)),
                    (vec3(lo.x,0.121,7.757),vec3(-3.831,0.86,8.359)),
                    (vec3(lo.x,0.86,5.313),vec3(hi.x,hi.y,5.915)),
                    (vec3(lo.x,lo.y,5.313),vec3(hi.x,0.121,5.915)),
                    (vec3(lo.x,0.121,5.313),vec3(-3.831,0.86,5.915)),
                ];
                for (a,b) in faces{probe(obj,(a+b)*0.5,(b-a)*0.5);}
            } else if let Object::Drawer(i)=obj {
                probe(obj,self.drawer(i),vec3(0.199,0.062,0.027));
            } else if let Object::VanityDrawer192(_)=obj {
                probe(obj,self.bath192_anchor(obj),vec3(0.165,0.047,0.034));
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

        for i in 0..kitchen_cabinets::COUNT {
            let p=self.kitchen.cabinets.grip(i);
            probe(Object::KitchenCabinet(i),p,vec3(0.038,0.088,0.037));
        }

        if self.bath_bridge203 {probe(Object::BathBridge203,self.bridge_anchor239(),bath_bridge203::HALF);}
        if self.tub_dose_candidate258() {
            for (p,h) in bath::DOSE258 {probe(Object::Bath,p,h);}
        }
        if let Some(p)=self.towel_probe204(){probe(Object::BathTowel204,p,vec3(0.09,0.046,0.082));}
        if !self.service_choices229().is_empty(){probe(Object::BathService229,bathservice229::PIN,bathservice229::HALF);}
        probe(Object::VanityTap192,self.bath192_anchor(Object::VanityTap192),vec3(0.062,0.072,0.094));
        probe(Object::BathFan203,bathair203::FAN,vec3(0.014,0.063,0.057));
        if self.warmer_allowed222(){
            for p in [bath_warmer222::END_CAP,bath_warmer222::TOP_CAP258]{
                probe(Object::BathWarmer222,p,vec3(0.026,0.034,0.029));
            }
        }
        if self.bath_air203.uniforms().0[1]>0.12 {
            if let Some(p)=bathair203::glass_hit(origin,ray,limit) {
                probe(Object::BathGlass203,p,Vec3::splat(0.001));
            }
        }
        // Opaque cloth is a sightline blocker, not a walking wall.
        // The shared nearest-hit ray also feeds E, HUD prompts and LMB.
        if self.bath_screen_enabled2() {
            // Same volume as the pane; standing path already blocked by the tub.
            probe(Object::Solid,bathscreen2::CENTER,bathscreen2::HALF);
        }else{
            let (cloth,half)=self.bath_access192.curtain_blocker196();
            probe(Object::Solid,cloth,half);
            probe(Object::BathCurtain192,self.bath192_anchor(Object::BathCurtain192),vec3(0.044,0.320,0.063));
        }
        if self.handset_sight205(origin,ray) {
            // Match the grip plus its cradle, respecting the pane and curtain.
            probe(Object::BathHandset205,bathhandset205::DOCK,vec3(0.038,0.114,0.041));
            if self.seat.is_none() && origin.distance(bath::SHOWER_CONTROL)<self.settings.reach_m {
                probe(Object::Shower,vec3(6.436,1.15,5.22),vec3(0.037,0.205,0.036));
            }
        }
        if self.bath_liner204_can(){
            let (p,h)=self.bath_liner204_anchor();probe(Object::BathLiner204,p,h);
        }
        for i in 0..7{
            if self.bath_kit204_can(i) || self.kit_hint251(i).is_some(){let (p,h)=self.bath_kit204_anchor(i);probe(Object::BathKit204(i),p,h);}
        }
        for (i,(p,h)) in bathdaily203::TARGET.into_iter().enumerate(){
            if self.bath_daily203_can(i){
                // Expand picking only. Keep the physical pump and palm contact anchors.
                let hit=match i {
                    0=>vec3(0.145,0.035,0.094),
                    1=>vec3(0.043,0.057,0.043),
                    _=>h,
                };
                probe(Object::BathDaily203(i),p,hit);
            }
        }
        for (o,p,h) in self.kitchen.stock.targets(self.kitchen.doors){probe(o,p,h);}
        for (o,p,h) in self.flavor_targets(){probe(o,p,h);}

        // The handle sits in front of the thin pane's box, especially on
        // the rear sash. Pick the real moving hardware as well as the pane.
        // Keep ordinary nearest-hit ordering so closed cloth still occludes it.
        if self.eye.x> -2.97 {
            for i in 0..2 {
                let p=self.window_grip(i);
                probe(Object::Window(i),p,vec3(0.036,0.090,0.055));
                let z=self.window_panel(i).z+if i==0 {-0.334} else {0.334};
                probe(Object::Window(i),vec3(p.x,1.425,z),vec3(0.031,0.109,0.049));
            }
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
        probe(Object::BedsideLamp,Self::BEDSIDE_SWITCH115,vec3(0.023,0.018,0.024));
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
        if !self.book_held204(){let (at,half)=self.book_target_half204();probe(Object::Book(0),at,half);}
        probe(Object::Book(1),Self::book_at(1),vec3(0.106,0.132,0.059));
        if !self.remote.held {
            let half=if self.remote.place==placement::Surface::Cabinet { vec3(0.089,0.027,0.049) } else { vec3(0.049,0.027,0.089) };
            probe(Object::Remote,self.remote.home(),half);
        }
        if !self.phone.held {
            let (at,half)=self.phone.hit_box();
            probe(Object::Phone,at,half);
        }
        if let Some(t)=self.cooking108_oven_ray(origin,ray,hit,nearest,limit){
            hit=Some(Object::Station(galley::OVEN));nearest=t;
        }
        // Door collision is a conservative set of boxes. Override only its
        // own proxy with the exact paper plane; other nearer objects still win.
        if let Some((i,t))=fridge_note::hit(origin,ray,self.kitchen.doors[1]) {
            if t<limit && (t<nearest || hit==Some(Object::Fridge(1))) {
                hit=Some(Object::FridgeNote(i));nearest=t;
            }
        }
        (hit,nearest)
    }

    fn target_override(&self) -> Option<Option<Object>> {
        use Object::*;
        if self.flight.is_some() { return Some(None); }
        if self.has_resident && (self.interactions.reserved() || self.carry.is_some()) { return Some(Some(Resident)); }
        if let control::Mode::Browse(i,_) = self.pointer { return Some(Some(Monitor(i))); }
        None
    }

    fn target(&self) -> Option<Object> {
        self.target_override().unwrap_or_else(||{
            let (aimed,distance)=self.aim(true);
            self.target_from_aim(aimed,distance)
        })
    }

    // Keep HUD and interaction identical without tracing the same ray twice.
    fn target_from_aim(&self, aimed:Option<Object>, distance:f32) -> Option<Object> {
        use Object::*;
        if self.water.handset205.active(){
            return (aimed==Some(BathHandset205) && self.handset_can205()).then_some(BathHandset205);
        }
        if aimed==Some(BathHandset205) && self.handset_can205(){return aimed;}
        if aimed==Some(BathTowel204){return aimed;}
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
        if aimed==Some(Shower) && self.can_stop251(){return aimed;}
        if self.book_held204(){return self.book_target204(aimed,distance);}
        if aimed==Some(Book(0)) && self.book_on_bridge204() &&
            self.book_choices204(Book(0)).contains(&Action::PlaceGame){
            return aimed; // only the reachable tray copy, never the static bedroom shelf
        }
        if self.seat.is_none() && matches!(aimed,Some(Door(_))) { return aimed; }
        if aimed.is_some_and(|o|self.guest_context_action109(o).is_some()){return aimed;}
        if self.kitchen.beverages.flavor_hand.is_some(){
            return aimed.filter(|o|matches!(o,BarFlavor(_)|Beverage(beverages::MIXED)|FreezerTray(_)|Fridge(_)));
        }
        if self.kitchen.stock.held.is_some(){
            return aimed.filter(|o|matches!(o,StockFood(_)|StockLanding|FreezerTray(_)|Fridge(_)));
        }
        if self.meal_hands_busy(){
            return aimed.filter(|&o| self.may_put_meal(o) || o==Object::Microwave(0)
                && self.kitchen.galley.held_meal==Some(dinner::Meal::Soup))
                .or_else(||self.free_hand().and_then(|h|self.free_aim(aimed,distance,h)).map(|_|FreePlacement));
        }
        if let Some(i)=self.kitchen.beverages.held {
            if self.beverage_home_target108(aimed,distance){
                return Some(BeverageSpot(beverages::RACK_HOME108));
            }
            if self.glass_home_target108(aimed,distance){
                return Some(BeverageSpot(beverages::GLASS_HOME108));
            }
            return match aimed {
                Some(Beverage(j)) if j==beverages::MIXED && self.can_mix_from(i)=>aimed,
                Some(Fridge(_)|Door(_)) if self.seat.is_none()=>aimed,
                _=>self.aimed_bar_spot(aimed,distance).map(Object::BeverageSpot)
                    .or_else(||self.free_aim(aimed,distance,free_placement::Held::Drink(i)).map(|_|FreePlacement))
                    .or(Some(Beverage(i))),
            };
        }
        if self.kitchen.carrying(){
            return aimed.filter(|o|matches!(o,Door(_)|Fridge(_)|FridgeFood|Station(5)|Prep|Soup|Stove));
        }
        if self.water.held.is_some() {
            return (self.seat==Some(Bath) || (self.around_bath() && (aimed==Some(Bath) ||
                aimed==Some(Resident) && self.resident.rest.is_some_and(|s|s.bath())))).then_some(Bath);
        }
        if aimed==Some(Shower) && self.shower_inside202() && self.shower_allowed202(){return aimed;}
        if self.seat.is_none() && aimed==Some(Bath) && self.around_bath() && self.bath_mug_carry49(){return aimed;}
        if self.seat==Some(Bath) {
            if aimed==Some(Bath) && self.bridge_deploy203(){return aimed;}
            if aimed==Some(BathBridge203) && self.drink.held && self.can_place(BathBridge203){return aimed;}
            if self.drink.held && self.can_sip(){return Some(Mug);}
            if aimed==Some(Mug) && self.drink.place==placement::Surface::BathBridge203 &&
                !self.busy_hand() && self.held_item().is_none() && !self.remote.held {
                return aimed;
            }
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
        // The one supported use of a held empty mug on the tea tray must
        // beat a nearby surface marker, without changing any other target.
        if let Some(Tea(i @ 4..=5))=aimed{
            if self.can_transfer_tea115(i){return aimed;}
        }
        if let Some(obj)=aimed{
            if self.mug_source120(obj).is_some(){return aimed;}
        }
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
                Some(Chair | Beanbag(_) | DiningChair(_)) if self.seat.is_none()=>aimed,
                Some(Bed) if self.bed_access()=>aimed,
                _=>None,
            };
        }
        if let Some(item)=self.held_item() {
            if item==Mug && self.drink.service.is_some() { return Some(Mug); }
            return match aimed {
                Some(Kit(0)) if item==Cigarette => aimed,
                Some(Kit(1)) if item==Cigarette && self.kit.needs_flame() => aimed,
                Some(Window(_)) if !self.hands_full() && self.sash!=0. => Some(Window(usize::from(self.sash<0.))),
                Some(Window(_) | Curtain | HallCurtain | Closet | ClosetRight | WardrobeShoe | WardrobeValet | Speaker | Tower |
                    Lamp | BedsideLamp | CeilingSwitch | Light(_)) if !self.hands_full() => aimed,
                Some(Drawer(i)) if !self.hands_full() && self.eye.z>=self.drawer(i).z => aimed,
                Some(Television) if self.seat!=Some(Sofa) => aimed,
                Some(Chair | Beanbag(_) | DiningChair(_)) if self.seat.is_none() => aimed,
                Some(Bed) if self.bed_access() => aimed,
                Some(Bath | Toilet) if self.seat.is_none() && self.around_bath() => aimed,
                _ => self.seat.or((item!=Phone).then_some(item)),
            };
        }
        match aimed {
            Some(DiningChair(i)) if self.guest_chair()==Some(i) || self.guest_candidate(i)=>aimed,
            Some(Resident) if self.guest_seated()=>self.guest_chair().map(DiningChair),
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
        if self.water.handset205.active(){return true;}
        self.bath_towel204.player_owns() || self.kitchen.carrying() || self.meal_hands_busy() || !self.kitchen_hands_ready()
    }

    fn hands_full(&self) -> bool {
        if self.bath_kit204_busy(){return true;}
        self.phone.held && self.drink.held
    }

    fn clamp_seated_view(&mut self) {
        let forward = if self.resting_solo() {-0.18-1.24*(self.bed_turn*std::f32::consts::FRAC_PI_2).sin()} else if self.recline>0. { -0.56 } else { self.seat_yaw() };
        let delta = self.yaw-forward;
        // The supported tub rim lets you turn toward its real cushion;
        // retain the established limits for other seats and once lowered.
        let upper=if self.seat==Some(Object::Bath) && self.water.soak<=0.02 {2.34}else{1.53};
        self.yaw = forward+delta.sin().atan2(delta.cos()).clamp(-1.53,upper);
        if self.recline>0. { self.pitch = self.pitch.max(-0.48); }
    }

    fn walkable(&self, p: Vec3) -> bool {
        if !self.carry_fits(p,self.yaw) { return false; }
        for i in 0..3 {
            if let Some((c,h))=self.kitchen.stock.drawer_box(i){
                let delta=(p-c).abs()-h;
                if delta.x<=0.19 && delta.z<=0.19 {
                    let prev=(self.eye-c).abs()-h;
                    if delta.x.max(delta.z)<=prev.x.max(prev.z){return false;}
                }
            }
        }
        home::inside(p.x,p.z) && self.volumes().all(|(obj,c,h)| {
            if obj==Object::Resident && self.carry.is_some() { return true; }
            if matches!(obj, Object::Lamp | Object::Speaker | Object::CeilingSwitch | Object::Light(_) | Object::Shower | Object::Mug | Object::Monitor(_)) { return true; }
            if let Object::Station(i @ 0..=4)=obj{
                return self.kitchen.galley.slide[i]<0.1 || p.x>c.x+0.17 || (p.z-c.z).abs()>0.415;
            }
            if matches!(obj,Object::Stove|Object::Prep|Object::Tea(_)|Object::Station(_)|Object::Pan|Object::Plate|Object::Soup|Object::Snack|Object::FridgeFood|Object::Beverage(_)|Object::Appliance(_)|Object::Microwave(_)|Object::LooseMeal(_)){return true;}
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

    // Pending source selection remains modal and is cancelled by Esc.
    // A live feed and the local OS share the same screen-off endpoint, so
    // their wheels must offer only the operation meaningful for that source.
    fn monitor_choices169(powered:bool,active:bool,local:bool,cursor:Option<(bool,bool)>)->Vec<Action> {
        use Action::*;
        if !powered {return vec![];}
        if !active {return vec![OpenAniOs,Mirror,On];}
        if local {return vec![OpenAniOs,Mirror,Off];}
        let mut actions=Vec::new();
        if let Some((may_browse,desktop))=cursor {
            if may_browse {actions.push(Browse);}
            if desktop {actions.push(Control);}
        }
        actions.push(Stop);
        actions
    }

    const TOILET_FLUSH192:Vec3=vec3(5.1657,0.8823,4.773);
    fn toilet_flush_access192(&self)->bool{
        self.seat.is_none() && self.around_bath() && self.eye.z>5.36
            && self.motion.is_none() && !self.busy_hand()
            && self.eye.distance(Self::TOILET_FLUSH192)<self.settings.reach_m
    }
    fn aiming_toilet_flush192(&self)->bool{self.aimed_toilet_pad202().is_some()}
    fn aimed_toilet_pad202(&self)->Option<Action>{
        match self.wc_hit254()?.surface {
            toilet202::Surface254::Half=>Some(Action::Off),
            toilet202::Surface254::Full=>Some(Action::On),
            _=>None,
        }
    }

    fn available(&self, obj: Object) -> Vec<Action> {
        use Action::*;
        if obj==Object::Bath {if let Some(i)=self.tub_dose258(){return vec![BathDose258(i)];}}
        if obj==Object::BathTowel204{return self.towel_choices204();}
        if obj==Object::Resident && !self.has_resident { return Vec::new(); }
        if self.apartment.reserved(obj) { return Vec::new(); }
        if let Some(a)=self.guest_context_action109(obj){return vec![a];}
        if obj==Object::Shower && self.can_stop251(){return vec![Off];}
        if self.book_held204() && !matches!(obj,Object::Door(_)){
            if obj==Object::Bath && (self.seat==Some(Object::Bath) || self.seat.is_none() && self.around_bath()){
                return self.bath_choices(false).into_iter().filter(|a|matches!(a,Soak|SitRim|Stand|Open)).collect();
            }
            return self.book_choices204(obj);
        }
        if obj==Object::BathBridge203{return self.bridge_choices203();}
        if obj==Object::BathLiner204{
            return if self.bath_liner204_can(){vec![if self.bath_liner204.stowed(){Close}else{Open}]}else{vec![]};
        }
        if let Object::Microwave(i)=obj {return self.microwave_choices(i);}
        if obj==Object::FreePlacement {return self.free_choices();}
        if bath_warmer222::member222(obj){return self.warmer_choices222();}
        if bathair203::member(obj){return self.bath_air_choices203(obj);}
        if matches!(obj,Object::LooseMeal(_)) {
            return if self.valid_meal_action(obj,TakeMeal) {vec![TakeMeal]}else{vec![]};
        }
        if let Object::BarFlavor(i)=obj{return self.flavor_choices(i);}
        if obj==Object::Cookbook {
            return if self.recipe_hud_context() && self.motion.is_none() && !self.busy_hand() {vec![Inspect]}else{vec![]};
        }
        if self.kitchen.beverages.flavor_hand.is_some(){
            return match obj {
                Object::Beverage(beverages::MIXED)=>self.beverage_choices(beverages::MIXED),
                Object::Fridge(0) if !self.kitchen.stock.lower_clear()=>vec![],
                Object::Fridge(i) if self.seat.is_none()=>self.kitchen.choices(Object::Fridge(i)),
                Object::Door(i) if self.seat.is_none()=>vec![if self.home.open[i]{Close}else{Open}],
                Object::FreezerTray(_) => self.stock_choices(obj),
                _=>vec![],
            };
        }
        if self.meal_hands_busy() && !matches!(obj,Object::Door(_)) {
            return if self.may_put_meal(obj){vec![PutMeal]}else{vec![]};
        }
        if matches!(obj,Object::StockFood(_)|Object::FreezerTray(_)|Object::StockLanding){
            return self.stock_choices(obj);
        }
        if obj==Object::Fridge(0) && !self.kitchen.stock.lower_clear(){return vec![];}
        if self.kitchen.stock.held.is_some(){
            return match obj {
                Object::Fridge(i) if self.seat.is_none()=>self.kitchen.choices(Object::Fridge(i)),
                Object::Door(i) if self.seat.is_none()=>vec![if self.home.open[i]{Close}else{Open}],
                _=>vec![],
            };
        }
        if obj==Object::Prep && self.kitchen.stock.board_busy(){return vec![];}
        let meal_filter=|a:&Action| *a!=TakeMeal || self.valid_meal_action(obj,TakeMeal);
        match obj {
            Object::Resident if self.carry.is_some() => vec![if self.aiming_at_bed() { PutToBed } else { PutDown }],
            Object::Resident if self.lift_ready() => vec![Cradle,Shoulder],
            Object::Door(1) if self.seat.is_none() && !self.busy_hand()=>self.bath_choices(true),
            Object::Door(i) if self.seat.is_none() => vec![if self.home.open[i] { Close } else { Open }],
            Object::FridgeNote(i) if i<3 && self.seat.is_none() && self.motion.is_none()
                && self.kitchen_hands_ready() && !self.kitchen.carrying()=>vec![Inspect],
            Object::KitchenCabinet(i) if self.seat.is_none() && self.motion.is_none()
                && self.kitchen_hands_ready() && !self.kitchen.carrying() && self.kitchen.beverages.held.is_none()
                =>vec![self.kitchen.cabinets.choice(i)],
            Object::BathHandset205 if self.handset_can205()=>vec![Inspect],
            Object::Shower if self.shower_allowed202() =>{
                let mut c=vec![if self.water.shower{Off}else{On},BathRoute203,BathFlow203,BathHeat203,BathOutlet254(0),BathOutlet254(1),BathOutlet254(2)];
                if !self.water.shower && !self.water.filling && !self.water.evening251{c.push(Inspect);}
                c.extend([BathTemp258(false),BathTemp258(true)]);
                if self.can_evening251(){c.push(BathEvening251);}
                c
            },
            Object::Beverage(i)=>self.beverage_choices(i),
            Object::BeverageSpot(i)=>self.beverage_spot_choices(i),
            Object::Snack if self.seat.is_none() && !self.busy_hand() && !self.kitchen.galley.snack_placed()=>self.kitchen.snack_choices().into_iter().filter(meal_filter).collect(),
            Object::Appliance(tool)=>self.appliance_choices(tool),
            Object::Fridge(i) if self.kitchen.beverages.held.is_some() && self.seat.is_none()=>
                vec![if self.kitchen.doors[i]>0.5 {Close}else{Open}],
            Object::Station(galley::MACHINE) if self.mug_source120(obj).is_some()=>vec![Inspect],
            Object::Station(i) if (self.seat.is_none() || i==galley::TABLE && matches!(self.seat,Some(Object::DiningChair(_)))) && self.kitchen_hands_ready()=>self.kitchen.choices(obj).into_iter().filter(meal_filter).collect(),
            Object::Stove if self.has_resident && self.can_serve && self.drink.service.is_none() && self.kitchen.phase==kitchen::Phase::Loaded && !self.kitchen.powered && self.seat.is_none() && self.kitchen_hands_ready()=>vec![On,Inspect],
            Object::Tea(i @ 4..=5) if self.can_transfer_tea115(i)=>vec![Inspect],
            Object::Fridge(_) | Object::FridgeFood | Object::Prep | Object::Tea(_) | Object::Pan | Object::Plate | Object::Soup | Object::Stove if self.seat.is_none() && self.kitchen_hands_ready()=>self.kitchen.choices(obj).into_iter().filter(meal_filter).collect(),
            Object::VanityDrawer192(_)|Object::VanityTap192|Object::BathCurtain192=>self.bath192_choices(obj),
            Object::BathDaily203(i) if self.bath_daily203_can(i)=>vec![Inspect],
            Object::BathService229=>self.service_choices229(),
            Object::BathKit204(i) if self.bath_kit204_can(i)=>vec![Inspect],
             Object::Bath if self.water.held.is_some()=>{
                let mut actions=self.water.held.map(TossDuck).into_iter().collect::<Vec<_>>();
                if self.seat==Some(obj) {actions.push(Stand);}
                actions
            }
            Object::Bath if (!self.busy_hand() || self.held_item().is_some())
                && (self.seat==Some(obj) || (self.seat.is_none() && self.around_bath()))=>self.bath_choices(false),
            Object::Toilet if self.seat.is_none() && self.around_bath() && self.eye.z>5.36
                && (!self.busy_hand() || self.held_item().is_some())
                && !self.resident.rest.is_some_and(|s|s.bath() && s.progress<1.)=>{
                    if self.toilet_flush_access192(){self.toilet202.choices()}else{vec![Sit]}
                },
            Object::Workbench if self.seat.is_none() => vec![Decorate],
            Object::Entrance | Object::Console => vec![Inspect],
            Object::Television => vec![WatchTv],
            Object::Sofa if self.sofa_access() || self.seat==Some(obj) => self.sofa_choices(),
            Object::DiningChair(i) if self.seat==Some(obj) =>
                vec![if self.dining[i]>0.5 {ScootIn} else {ScootOut},Stand],
            Object::DiningChair(i)=>self.guest_choices(i),
            Object::Chair if self.seat.is_none() && (self.remote.held || self.hands_full()) => vec![Sit],
            Object::Chair if self.seat.is_none() => {
                let mut options = vec![Sit];
                let delta = (self.eye - CHAIR).abs();
                if self.pulled { options.push(Push); }
                else if delta.x > 0.551 || delta.z > 1.09 { options.push(Pull); }
                options
            }
            Object::Chair if self.seat==Some(obj) => vec![if self.pulled { ScootIn } else { ScootOut }, Stand],
            Object::Bed if self.phone.held && !self.drink.held && self.bed_access()=>vec![Rest,LieAlone],
            Object::Bed if self.phone.held && !self.drink.held && self.seat==Some(obj)=>
                vec![if self.recline>0. {Rest} else {LieAlone},Stand],
            Object::Bed if self.bed_access() && self.busy_hand() => vec![Rest],
            Object::Bed if self.seat==Some(obj) && self.busy_hand() => vec![Stand],
            Object::Bed if (!self.has_resident || self.resident.rest.is_some()) && self.bed_access() => vec![Rest,LieAlone],
            Object::Bed if (!self.has_resident || self.resident.rest.is_some()) && self.seat==Some(obj) =>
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
            Object::Remote if !self.busy_hand() => vec![TakeRemote],
            Object::Phone if !self.phone.held && (!self.busy_hand() || self.drink.held) => vec![TakePhone],
            Object::Desk | Object::CoffeeTable | Object::DiningTable | Object::Kitchen |
                Object::BedCabinet | Object::MediaUnit => self.placements(obj).collect(),
            Object::Beanbag(i) if self.seat.is_none() && self.resident.bag!=Some(i) => vec![Sit],
            Object::Window(_) => vec![if self.sash==0. { Open } else { Close }],
            Object::Speaker => vec![SwitchMusic],
            Object::Book(0) => self.book_choices204(obj),
            Object::Book(_) => vec![ReadBook],
            Object::Game(2) if self.resident.bag.is_some() || self.resident.rest.is_some() => Vec::new(),
            Object::Game(2) if self.game_box==Some(2) => self.chess.choices(),
            Object::Game(i) if self.game_box==Some(i) => vec![StoreGame],
            Object::Game(_) if self.game_box.is_none() => vec![PlaceGame],
            Object::Kit(_) | Object::Cigarette => self.kit_actions(obj),
            Object::Tower => vec![if self.displays.powered() { Off } else { On }],
            Object::Monitor(i) => {
                let cursor=(self.seat==Some(Object::Chair) && self.displays.ready(i))
                    .then(||(!matches!(self.pointer,control::Mode::Browse(..)),self.displays.desktop(i)));
                Self::monitor_choices169(self.displays.powered(),self.displays.active(i),self.displays.local(i),cursor)
            }
            Object::Lamp => vec![if self.lamp { Off } else { On }],
            Object::BedsideLamp => vec![if self.bedside_on115 { Off } else { On }],
            Object::CeilingSwitch => vec![if self.ceiling { Off } else { On }],
            Object::Light(3) => vec![if self.home.lights[3] { Off } else { On },
                BathTask192(!self.home.bath_task192),BathNight192(!self.home.bath_night192)],
            Object::Light(i) => vec![if self.home.lights[i] { Off } else { On }],
            Object::Curtain | Object::HallCurtain => vec![self.curtain_quick_action(obj)],
            Object::Closet => vec![if self.closet_open { Close } else { Open }],
            Object::ClosetRight => vec![if self.closet_right_open { Close } else { Open }],
            Object::WardrobeValet if self.closet_open && self.slide>=wardrobe_doors::SETTLED => vec![if self.wardrobe_valet_open { Close } else { Open }],
            Object::WardrobeShoe if self.closet_right_open
                && self.closet_right_slide>=wardrobe_doors::SETTLED =>
                vec![if self.wardrobe_shoe_open { Close } else { Open }],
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

    fn act(&mut self, mut obj: Object, step: actions::Step, gesture: settings::Gesture) {
        use Action::*;
        let action = step.motion;
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if let Object::Door(i)=obj {if matches!(action,Open|Close){doortrace565::event("doortrace565-game.tsv","action",[i as u64,(action==Open) as u64,self.home.slide[i].to_bits() as u64,self.home.open[i] as u64,0,0,0,0]);}}
        if let BathDose258(i)=action {if obj!=Object::Bath || self.tub_dose258()!=Some(i){return;}}
        if obj==Object::Bath {
            if matches!(action,BathHalf254|BathFull254|BathFillStop254){
                self.tub_fill_act254(action);return;
            }
            if action==BathAutoDrain254 && self.available(obj).contains(&action){
                self.water.mixer203.drain=bathwater203_state::Drain203::Auto;
                self.notice(if russian(){"Автослив после выхода"}else{"Auto drain on exit"}.into());
                return;
            }
            if matches!(action,BathDrain203|BathAutoDrain254) {
                if let Some(reason)=self.tub_reason254(){self.notice(reason.into());return;}
            }
        }
        if obj==Object::Shower && self.motion.is_none(){
            if let BathOutlet254(id)=action{self.mixer_outlet254(id);return;}
            if let BathTemp258(up)=action {
                if self.shower_allowed202() && self.target()==Some(obj){
                    let old=self.bath_thermometer232().0;
                    let c=(i16::from(old)+if up{1}else{-1}).clamp(20,42) as u8;
                    self.water.fine_c258=Some(c);
                }
                return;
            }
            if action==BathEvening251 {
                if self.shower_allowed202() && self.can_evening251() && self.target()==Some(obj){
                    self.start_evening251();
                }
                return;
            }
            if action==Off && self.can_stop251() && self.target()==Some(obj){
                self.stop_water251();
                return;
            }
        }
        if obj==Object::BathHandset205{
            if action==Inspect {self.handset_action205();}
            return;
        }
        if self.water.handset205.active(){return;}
        if matches!(action,AskTowel204|AcceptTowel204|ReturnTowel204|UseTowel225|HangTowel225|BasketTowel225|LineBasketTowel254|RecoverTowel225){self.towel_action204(obj,action);return;}
        if matches!(action,BathWait226|BathDismiss226|BathLeave226){
            if obj==Object::Door(1){
                if action==BathLeave226{self.towel_leave226();}
                else{self.bath_door_reply226(action==BathWait226);}
            }
            return;
        }
        let original=obj;
        if matches!(original,Object::Book(0)|Object::BathBridge203) && matches!(action,PlaceGame|StoreGame) {
            if !self.book_choices204(original).contains(&action){return;}
            self.book_dest204=if action==PlaceGame {bath_book204::Site::Held}
                else if original==Object::BathBridge203 {bath_book204::Site::Bridge}
                else {bath_book204::Site::Home};
            obj=Object::Book(0);
        }else if self.book_held204()
            && !matches!(obj,Object::Door(_))
            && !(obj==Object::Bath && matches!(action,Stand|SitRim|Soak|Open) &&
                (self.seat==Some(Object::Bath) || self.seat.is_none() && self.around_bath()))
            && !(obj==Object::Book(0) && action==ReadBook && self.seat==Some(Object::Bath)){return;}
        if obj==Object::Book(0) && action==ReadBook {
            if self.seat==Some(Object::Bath) && self.book_held204() && self.motion.is_none(){
                self.book_read258=true;return;
            }
            if self.book_on_bridge204(){return;}
        }
        if matches!(action,BathRoute203|BathFlow203|BathHeat203|BathDrain203) {
            if self.motion.is_none() && self.available(obj).contains(&action) {
                if action==BathRoute203 && self.water.shower{self.remember_shower258();}
                let m=&mut self.water.mixer203;
                match action{
                    BathRoute203=>m.outlet.cycle(),
                    BathFlow203=>m.strength.cycle(),
                    BathHeat203=>{m.heat.cycle();self.water.fine_c258=None;},
                    BathDrain203=>m.drain=if m.drain==bathwater203_state::Drain203::Open{bathwater203_state::Drain203::Shut}else{bathwater203_state::Drain203::Open},
                    _=>unreachable!(),
                }
                if action==BathRoute203 && !self.quick_shower_outlet203(){self.stop_quick_shower203();}
                if action==BathDrain203 {
                    let open=self.water.mixer203.drain==bathwater203_state::Drain203::Open;
                    self.notice(match (russian(),open){
                        (true,true)=>"Слив открыт", (true,false)=>"Слив закрыт",
                        (false,true)=>"Drain open", (false,false)=>"Drain closed",
                    }.into());
                }else if let Some(s)=self.water_label203(action){self.notice(s.into());}
            }
            return;
        }
        if obj==Object::Door(1) {
            if matches!(action,On|Off) {
                if self.motion.is_none() {self.set_bath_latch203(action==On);}
                return;
            }
            if self.home.privacy203.locked && action==Open {
                if self.motion.is_none() && self.bath_latch203() && self.target()==Some(obj){
                    self.set_bath_latch203(false);
                    if !self.home.privacy203.locked {self.set_door(1,true);}
                }
                return;
            }
        }
        if matches!(action,BathTask192(_)|BathNight192(_)) {
            if obj==Object::Light(3) && self.available(obj).contains(&action) {
                let on=match action{BathTask192(on)=>{self.home.bath_task192=on;on},BathNight192(on)=>{self.home.bath_night192=on;on},_=>unreachable!()};
                self.sound(home::switch_cue(obj,on),home::SWITCHES[3].0);
            }
            return;
        }
        if let Object::Microwave(i)=obj {self.start_microwave(i,step,gesture);return;}

        if let Object::BarFlavor(i)=obj{self.flavor_start(i,action,gesture);return;}
        if self.kitchen.beverages.flavor_hand.is_some() && !matches!(obj,Object::Fridge(_)|Object::Door(_)
            |Object::Beverage(beverages::MIXED)|Object::FreezerTray(_)){return;}
        let stock=matches!(obj,Object::StockFood(_)|Object::StockLanding|Object::FreezerTray(_));
        if stock && !self.stock_begin(obj,action){return;}
        if self.kitchen.stock.held.is_some() && !stock
            && !(matches!(obj,Object::Fridge(_)|Object::Door(_)) && matches!(action,Open|Close)){return;}
        if matches!(action,InviteDinner|EndDinner|OfferMeal|OfferDrink){
            if self.dispatch_guest_context109(obj,action,gesture){return;}
            if let Object::DiningChair(i)=obj{self.dining_guest_action(i,action);}
            return;
        }
        if self.guest_chair().is_some() && obj==Object::Bed && action==Lie{
            self.end_guest();
            return;
        }
        if let LatteArt(_) = action {
            if obj==Object::Station(galley::MACHINE) && self.available(obj).contains(&action) {
                let _ = self.kitchen.station_use(galley::MACHINE,action);
            }
            return;
        }
        if obj==Object::FreePlacement {
            if let Some((p,h))=self.free_click(){
                match h{
                    free_placement::Held::Drink(i) if action==SetCup=>self.start_free_drink(i,p,gesture),
                    free_placement::Held::Dish(_) if action==PutMeal=>self.start_free_meal(p,gesture),
                    _=>{},
                }
            }
            return;
        }
        if let Object::BeverageSpot(i)=obj {self.start_beverage_spot(i,action,gesture);return;}
        if let Object::Beverage(i)=obj {self.start_beverage(i,action,gesture);return;}
        if self.kitchen.beverages.held.is_some() && !matches!(obj,Object::Fridge(_)|Object::Door(_)){return;}

        if self.meal_hands_busy() && !matches!((obj,action),(Object::Door(_),Open|Close)|(_,PutMeal)) {return;}
        if matches!(action,TakeMeal|PutMeal) && !self.valid_meal_action(obj,action) {return;}
        if matches!(action,SetPhone|SetRemote|SetCup) && !self.socket_commit109(obj,action){return;}
        if obj==Object::BathLiner204{
            if action==if self.bath_liner204.stowed(){Close}else{Open}{self.bath_liner204_do();}
            return;
        }
        if obj==Object::BathService229{self.service_act229(action);return;}
        if let Object::BathKit204(i)=obj {self.bath_kit204_act(i,action);return;}
        if let Object::BathDaily203(i)=obj {if action==Inspect{self.bath_daily203_do(i);}return;}
        if self.bath_bridge203 && obj==Object::Bath && self.seat.is_none()
            && matches!(action,Soak|SitRim|InviteBath|FaceBath|FrontBath) {return;}
        if (obj==Object::Bath && action==Open) || (obj==Object::BathBridge203 && action==Close) {
            self.bridge_act203(action);return;
        }
        if bath_access192::member(obj){self.bath192_act(obj,action);return;}
        if bath_warmer222::member222(obj){self.warmer_act222(action);return;}
        if bathair203::member(obj){self.bath_air_act203(obj,action);return;}
        if obj==Object::Snack && !self.available(obj).contains(&action){return;}
        if matches!(obj,Object::Appliance(_)) && !self.available(obj).contains(&action){return;}
        if self.kitchen.carrying() && !matches!(obj,Object::Door(_)|Object::Fridge(_)|Object::FridgeFood|Object::Prep|Object::Tea(_)|Object::Station(_)|Object::Pan|Object::Plate|Object::Soup|Object::Stove){return;}
        if matches!(obj,Object::Fridge(_)|Object::FridgeFood|Object::Prep|Object::Tea(_)|Object::Station(_)|Object::Pan|Object::Plate|Object::Soup|Object::Stove) {
            if !self.available(obj).contains(&action){return;}
            // Cancel at input, not at a delayed animation marker: completing
            // the pour in between would briefly switch on the stove.
            if obj==Object::Stove && action==Off && self.kitchen.galley.help{
                self.cancel_service();
                return;
            }
            if obj==Object::Stove && action==Inspect && self.kitchen.phase==kitchen::Phase::Loaded{
                if let Err(msg)=self.ask_broth(){self.notice(msg.into());}
                return;
            }
            if let Object::Station(i @ 0..=4)=obj{
                if !self.kitchen.galley.open[i] && self.eye.x< -2.62 && (self.eye.z-self.kitchen.galley.point(i).z).abs()<0.43{
                    self.notice(if russian(){"Отступи на шаг"}else{"Step back a little"}.into());return;
                }
            }
            if obj==Object::Prep && self.kitchen.phase==kitchen::Phase::Board && self.kitchen.cuts<kitchen::CUTS {
                self.kitchen.chop();
                return;
            }
            if let Object::Fridge(i)=obj {
                if !self.kitchen.clear_swing(i,self.eye,action==Open) {
                    self.notice(wheel::fridge_swing_notice125().into());
                    return;
                }
            }
        }
        if obj==Object::Toilet {
            if matches!(action,On|Off|Open|Close|Pull|Push|Sit) && !self.available(obj).contains(&action){return;}
            if matches!(action,Open|Close|Pull|Push){self.toilet202.toggle(action);return;}
            if action==Sit {self.toilet202.prepare_sit();}
        }
        if obj==Object::Shower && (!matches!(action,On|Off|Inspect) || !self.shower_allowed202() || !self.available(obj).contains(&action)) { return; }
        if let Some(part)=Self::wardrobe_part(obj).filter(|_|matches!(action,Open|Close)) {
            let opening=action==Open;
            let state=wardrobe_doors::Positions {
                left:self.slide, right:self.closet_right_slide, shoe:self.wardrobe_shoe_slide, valet:self.wardrobe_valet_slide,
            };
            if opening && part==wardrobe_doors::Part::Shoe
                && (!self.closet_right_open || state.right<wardrobe_doors::SETTLED) {return;}
            if opening && part==wardrobe_doors::Part::Valet && (!self.closet_open || state.left<wardrobe_doors::SETTLED) {return;}
            if let Some(prerequisite)=state.prerequisite(part,opening) {
                self.wardrobe_pending=Some((obj,opening));
                self.act(Self::wardrobe_object(prerequisite),actions::Step::plain(Close),gesture);
                return;
            }
        }
        if let Object::FridgeNote(i)=obj {
            if action==Inspect && self.available(obj).contains(&action) {
                self.kitchen.shopping_note^=1<<i;
            }
            return;
        }
        if let Object::KitchenCabinet(i)=obj {
            if !self.available(obj).contains(&action){return;}
            if !self.cabinet_can_move(i,if action==Open{1.}else{0.}) {
                self.notice(if russian(){"Освободи место у дверцы."}else{"Clear the space in front of the door."}.into());
                return;
            }
            self.kitchen.cabinets.begin(i);
        }
        if !stock && action==Inspect && obj!=Object::Shower && !matches!(obj,Object::Appliance(_)) && !matches!(obj,Object::FridgeFood|Object::Prep|Object::Tea(_)|Object::Station(_)|Object::Pan|Object::Plate|Object::Soup|Object::Snack|Object::Stove) {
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
        if obj==Object::Sofa && matches!(action,Lie|OnShoulder|AtFeet) {
            if let Some(reason)=self.sofa_blocker() {
                self.notice(reason.into());
                return;
            }
            if self.seat.is_none() && action!=Lie {
                self.act(obj,actions::Step::plain(Sit),gesture);
            }
        }
        if matches!(action,OnShoulder|AtFeet|InviteBath) {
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
                On | Off => {
                    self.displays.select_system(i,action==On);
                    self.sound("MonitorSwitch",source);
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
            TakeMeal | PutMeal => 1.10,
            TakeRemote | SetRemote => 1.06,
            TakePhone | SetPhone => 0.94,
            PlaceGame | StoreGame => 1.92,
            Unfold | Fold => 1.62,
            Scene(_) | PlayChess | NewChess | WatchTv | Decorate | OnShoulder | AtFeet | InviteBath => return,
            FaceBath | FrontBath | CoverGuest | UncoverGuest | InviteDinner | EndDinner | OfferMeal | OfferDrink => return,
            BathDose258(_) => 2.35,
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
            Inspect if self.mug_source120(obj).is_some()=>1.65,
            Inspect if obj==Object::Station(galley::SINK) && (self.kitchen.carrying() || self.kitchen.galley.dirty>0)=>1.84,
            Inspect if matches!(obj,Object::Stove|Object::Prep|Object::Tea(_)|Object::Station(_)|Object::Pan|Object::Plate|Object::Soup|Object::FridgeFood)=>1.02,
            Inspect if obj==Object::Snack=>1.02,
            Inspect if stock=>if obj==Object::StockLanding {1.22}else{1.12},
            Move if stock=>1.14,
            Inspect|On|Off if matches!(obj,Object::Appliance(_))=>{
                let Object::Appliance(tool)=obj else{unreachable!();};
                self.appliance_duration(tool,action)
            },
            Inspect if obj==Object::Shower=>0.56,
            Inspect=>return,
            ReadBook => 3.48,
            TakeKit | StowKit => 1.26,
            TakeStick => 2.60, Ignite => 2.46, Inhale => 2.52, Snuff => 1.34,
            PourTea | PourCoffee | CancelPour | SwitchMusic | LatteArt(_) => return,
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
            Stand if obj==Object::Bath => {
                let Some(to)=self.tub_exit258() else {
                    self.notice(if russian(){"Освободи место у ванны"}else{"Clear the area beside the bath"}.into());
                    return;
                };
                self.standing=to;
                1.51
            },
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
                Object::KitchenCabinet(_) => 1.22,
                Object::Curtain | Object::HallCurtain => {
                let from=if obj==Object::Curtain {self.curtain}else{self.home.curtain};
                let goal=if action==Open {0.0}else{1.0};
                0.60+1.23*(goal-from).abs()
            }, Object::Window(_) => 1.79, Object::Drawer(_) => 1.1,
                Object::WardrobeShoe | Object::WardrobeValet => 0.98, _ => 1.56,
            },
            On | Off => 0.56,
            BathTask192(_) | BathNight192(_) | BathRoute203 | BathFlow203 | BathHeat203 | BathDrain203 | BathEvening251 | BathHalf254 | BathFull254 | BathFillStop254 | BathAutoDrain254 => return,
            Wait => 1.,
            BathOutlet254(_) | BathTemp258(_) | OpenAniOs | Mirror | Stop | Browse | Control | Shoulder | Cradle | PutDown | PutToBed | AskUp | AskTowel204 | AcceptTowel204 | ReturnTowel204 | UseTowel225 | HangTowel225 | BasketTowel225 | LineBasketTowel254 | RecoverTowel225 | BathWait226 | BathDismiss226 | BathLeave226 => return,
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
            Move if stock=>{},
            TakeCup | Drink | Move => self.grasp_cup(hand),
            TakeStick => self.kit.hand=hand,
            TakeRemote => self.remote.hand=hand,
            TakePhone => self.phone.hand=hand,
            _ => {}
        }
        if matches!(action,Open|Close) && matches!(obj,Object::Curtain|Object::HallCurtain) {
            self.curtain_from=if obj==Object::Curtain {self.curtain}else{self.home.curtain};
        }
        self.motion = Some(Motion { action, object: obj, hand, time: 0., duration, speed, sounds: step.sounds,
            gesture, start: self.eye, angles: [self.yaw,self.pitch] });
    }

    fn at_wardrobe(&self)->bool {
        let ray=self.rotation()* -Vec3::Z;
        let distance=(2.28-self.eye.x)/ray.x.max(0.001);
        let z=self.eye.z+distance*ray.z;
        self.flight.is_none() && self.closet_open && self.slide>0.985 && ray.x>0.25
            && distance>0.0 && distance<2.4 && (0.51..1.86).contains(&z)
    }

    fn tick(&mut self, dt: f32) {
        if self.toilet202.tick(dt) {
            if let Some(a)=&self.audio {a.play("BathToiletRefill49",toilet202::TANK49);}
        }
        self.tick_towel204(dt);
        self.tick_quick_shower203(dt);
        self.handset_tick205(dt);
        self.water.tick_shower(dt);
        self.bath192_tick(dt);
        self.shower_hands251();
        self.bath_daily203_tick(dt);
        self.bath_makeup205.step(dt);
        self.bath_kit204_tick(dt);
        self.bath_service229.tick(dt);
        self.bath_liner204_tick(dt);
        if self.kitchen.microwave.step(dt){
            self.notice(if russian(){"Суп подогрелся"}else{"Soup is warm"}.into());
        }
        // One signed control: browse the rail or unfold the basket cover.
        if self.slide<0.985 { self.browse_goal=0.; }
        let delta=dt.max(0.)*2.35;
        self.browse_amount+=(self.browse_goal-self.browse_amount).clamp(-delta,delta);
        use Action::*;
        if self.motion.is_none() && self.stand_requested {
            self.stand_requested = false;
            self.steps.clear();
            if let Some(seat) = self.seat { self.act(seat, actions::Step::plain(Stand), self.settings.gesture); }
        }
        let pouring=self.kitchen.brew>1.5;
        let cutting=self.kitchen.stroke>0.;
        let before=self.kitchen.fry.time;
        let baking=self.kitchen.galley.oven<12.;
        let kettle_before=self.kitchen.galley.kettle;
        let coffee_before=self.kitchen.galley.coffee;
        self.kitchen.beverages.restock_hidden(self.kitchen.doors[1]);
        self.kitchen.beverages.restock_ice_hidden(self.kitchen.doors[0]);
        let appliance_was_running=appliances::Tool::ALL.map(|tool|self.kitchen.galley.appliances.running(tool));
        let snack_was_busy=self.kitchen.galley.snacks.busy();
        self.kitchen.galley.manual_station164=self.manual_station164();
        let ready=self.kitchen.step(dt);
        self.kitchen.stock.step(self.kitchen.doors);
        if appliances::Tool::ALL.into_iter().any(|tool|appliance_was_running[tool.index()] && self.kitchen.galley.appliances.ready(tool)){
            self.notice(if russian(){"Готово · можно забрать"}else{"Ready whenever you are"}.into());
        }
        if snack_was_busy && !self.kitchen.galley.snacks.busy(){
            self.notice(if russian(){"Перекус готов"}else{"Snack is ready"}.into());
            self.sound("SoftTouch",snacks::ANCHOR);
        }
        if baking && self.kitchen.galley.oven>=12.{self.notice(if russian(){"Пицца готова"}else{"Pizza ready"}.into());}
        if kettle_before>0. && kettle_before<4. && self.kitchen.galley.kettle>=4. {
            self.sound("KettleDone",self.kitchen.galley.point(galley::KETTLE));
        }
        if coffee_before>0. && coffee_before<5. && self.kitchen.galley.coffee>=5. {
            self.sound("CoffeeDone",self.kitchen.galley.point(galley::MACHINE));
        }
        if baking && self.kitchen.galley.oven>=12. {self.sound("KitchenDone",self.kitchen.galley.point(galley::OVEN));}
        let f=&self.kitchen.fry;
        if f.time>before && (f.time==4. && f.pancake || f.time>=6. && !f.pancake || f.time==8.){
            let labels=if f.time==4.{("Пора перевернуть блин","Time to flip")}else{("Завтрак готов","Breakfast is ready")};
            self.notice(if russian(){labels.0}else{labels.1}.into());
        }
        if pouring && self.kitchen.brew<=1.5{self.sound("Pour",kitchen::tea_point(3));}
        if cutting && self.kitchen.stroke==0.{
            self.sound("KitchenChop",kitchen::BOARD);
            if self.kitchen.cuts==kitchen::CUTS{self.notice(if russian(){"E · Взять нарезку"}else{"E · Collect slices"}.into());}
        }
        if ready{self.notice(if russian(){"Суп готов. Можно налить в миску."}else{"The soup is ready to serve."}.into());}
        self.tick_kit(dt);
        if self.tick_bath_reverse203(dt){return;}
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
        if action==Inspect && self.drink.held && Self::mug_transfer_target120(obj){
            if at_end{self.finish_mug_transfer120(obj);}
        }else if let Object::Microwave(i)=obj {
            self.microwave_action(i,action,t,end,at_end);
        }else if let Object::BarFlavor(i)=obj {
            if at_end{self.flavor_commit(i);}
        }else if let Object::Beverage(i)=obj {
            self.beverage_step(i,action,prev,t,end);
        } else if let Object::DiningChair(i)=obj {
            if action==SetCup {self.cup_step(obj,action,prev,t,end,travel);} else {self.dining_step(i,prev);}
        } else {match action {
            Inspect if matches!(obj,Object::Stove|Object::Prep|Object::Tea(_)|Object::Station(_)|Object::Pan|Object::Plate|Object::Soup|Object::FridgeFood) && crossed(if matches!(obj,Object::Soup|Object::Tea(4..=5)|Object::Station(6)){0.93}else{0.48})=>self.do_kitchen_action(obj,action),
            Inspect|Move|Close if matches!(obj,Object::StockFood(_)|Object::StockLanding)=>{if at_end{self.stock_commit(obj,action);}},
            Inspect|On if obj==Object::Snack && crossed(if action==Inspect{0.48}else{0.27})=>self.do_snack(action),
            Inspect|On|Off if matches!(obj,Object::Appliance(_)) && (if action==Inspect && end>1.2{at_end}else{crossed(0.36)})=>{
                if let Object::Appliance(tool)=obj {self.do_appliance(tool,action);}
            },
            TakeMeal | PutMeal if at_end => self.commit_meal_action(obj,action),
            TakeRemote | SetRemote => self.remote_step(obj,action,prev,t,end),
            TakePhone | SetPhone => self.phone_step(obj,action,prev,t,end),
            TakeDuck(_) | TossDuck(_)=>self.duck_step(action,prev,t),
            BathDose258(i) if crossed(1.01)=>self.tub_dose_event258(i),
            Unfold | Fold => self.fold_board(action==Unfold,prev,t,end),
            ShowDucks | HideDucks if crossed(0.19)=>self.show_ducks(action==ShowDucks),
            Soak | SitRim if self.seat==Some(Object::Bath)=>{
                let down=action==Soak;
                let old=self.water.soak;
                self.water.soak=if down { t/end } else { 1.-t/end };
                self.eye=self.soak_eye();
                let gaze=if down { -0.19 } else { -0.34 };
                // The companion can change the actual seat yaw. Always start from
                // the captured camera yaw, never from a guessed quarter-turn.
                let facing=self.seat_yaw();
                let offset=facing-yaw;
                self.yaw=yaw+offset.sin().atan2(offset.cos())*progress(0.,end*0.54);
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
                let seat = if chair { self.hips+vec3(0.,1.22,-0.095) }
                    else if bag { self.hips+Quat::from_rotation_y(self.seat_yaw())*vec3(0.,1.025,0.041) }
                    else if obj==Object::Sofa { self.hips+vec3(0.022,1.205,0.) }
                    else if obj==Object::Toilet { self.hips+vec3(0.,1.161,0.047) }
                    else { self.bed_eye() };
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
                if obj==Object::Book(0) && action!=ReadBook && at_end {
                    self.book_204=self.book_dest204;
                }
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
                    self.eye = self.hips+vec3(0.,1.22-0.044*lean,-0.095-0.065*lean);
                    self.pitch = pitch-0.052*lean;
                }
                if at_end { self.pulled = out; }
            }
            Open | Close => {
                let open = matches!(action,Open);
                if let Object::KitchenCabinet(i)=obj {
                    if i<3 && crossed(0.25){self.sound(if open{"DrawerOpen"}else{"DrawerClose"},self.kitchen.cabinets.grip(i));}
                    self.advance_cabinet(i,open,travel);
                } else if let Object::FreezerTray(i)=obj {
                    self.kitchen.stock.slide[i]=if open{travel}else{1.-travel};
                } else if let Object::Fridge(i)=obj {
                    if crossed(0.25){self.sound(if open{"FridgeOpen"}else{"FridgeClose"},self.kitchen.grip(i));}
                    self.kitchen.doors[i]=if open{travel}else{1.-travel};
                } else if let Object::Door(i)=obj {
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
                    self.home.curtain=self.curtain_from+((if open {0.}else{1.})-self.curtain_from)*travel;
                } else if obj == Object::Curtain {
                    if crossed(0.25) { self.sound(if open { "CurtainOpen" } else { "CurtainClose" },WINDOW); }
                    self.curtain=self.curtain_from+((if open {0.}else{1.})-self.curtain_from)*travel;
                    if at_end { self.closed = !open; }
                } else if let Some(part)=Self::wardrobe_part(obj) {
                    if crossed(0.25) {
                        let cue=match (part,open) {
                            (wardrobe_doors::Part::Shoe,true)=>"DrawerOpen",
                            (wardrobe_doors::Part::Shoe,false)=>"DrawerClose",
                            (_,true)=>"ClosetOpen", (_,false)=>"ClosetClose",
                        };
                        self.sound(cue,self.wardrobe_grip(obj));
                    }
                    let slide=wardrobe_doors::position(open,t,end);
                    match part {
                        wardrobe_doors::Part::Left=>{self.slide=slide; if at_end {self.closet_open=open;}},
                        wardrobe_doors::Part::Right=>{self.closet_right_slide=slide; if at_end {self.closet_right_open=open;}},
                        wardrobe_doors::Part::Shoe=>{self.wardrobe_shoe_slide=slide; if at_end {self.wardrobe_shoe_open=open;}},
                        wardrobe_doors::Part::Valet=>{self.wardrobe_valet_slide=slide; if at_end {self.wardrobe_valet_open=open;}},
                    }
                }
            }
            On | Off if obj==Object::Toilet && crossed(0.27) => {
                self.toilet202.flush(action==On);
                if let Some(audio)=&self.audio {
                    let pad=if action==On{Self::TOILET_FLUSH192}else{toilet202::HALF};
                    audio.play("BathToiletPad49",pad);
                    audio.play(if action==On{"BathToiletFlush192"}else{"BathToiletHalf202"},toilet202::BOWL49);
                }
            }
            On | Off | Inspect if obj==Object::Shower && crossed(0.27) => {
                if action==Inspect {self.quick_shower203();}
                else{if action==Off && self.water.shower {self.remember_shower258();}self.clear_quick_timer203();self.water.shower=action==On;self.sound("BathValve248",self.shower_grip202());}
            }
            On | Off if matches!(obj,Object::Stove|Object::Pan|Object::Plate|Object::Soup|Object::Station(_)) && crossed(0.27)=>self.do_kitchen_action(obj,action),
            On | Off if obj==Object::Tower && crossed(0.27) => {
                self.displays.set_power(action==On);
                self.sound("PowerButton",POWER_BUTTON);
            }
            On | Off if obj==Object::BedsideLamp && crossed(0.27) => {self.bedside_on115=action==On;}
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
            if Self::wardrobe_part(obj).is_some() {
                if let Some((next,open))=self.wardrobe_pending.take() {
                    if !self.stand_requested {self.act(next,actions::Step::plain(if open {Open} else {Close}),gesture);}
                    return;
                }
            }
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
        self.stop_quick_shower203();
        // Leaving the room discards the camera; the player never left the entry pose.
        self.flight = None;
        self.wardrobe_pending = None;
        self.kitchen.beverages.stash();
        self.kitchen.microwave.stash();
        self.kitchen.stock.reset_hold();
        if let Some(m)=self.motion.as_ref().filter(|m|matches!(m.object,Object::StockFood(_)|Object::StockLanding|Object::FreezerTray(_))){
            if let Object::FreezerTray(i)=m.object{
                self.kitchen.stock.slide[i]=if m.action==Action::Open {1.}else{0.};
            }
            self.motion=None;
        }
        self.bedroom_curtain_follow=Default::default();
        self.bedroom_curtain_air=0.;
        self.home.clear_curtain_motion();
        self.cancel_preparation115();
        let tea_focus=self.kitchen.tea_camera.take().is_some();
        let tea_pending=self.kitchen.tea_strength.take().is_some();
        // Before the pour marker, leaving cancels a manual action rather
        // than resuming it later as a quick brew without its selected dose.
        if (tea_pending || tea_focus) && self.kitchen.brew==0.
            && self.motion.as_ref().is_some_and(|m|m.object==Object::Tea(3) && m.action==Action::Inspect){
            self.motion=None;
        }
        self.kitchen.galley.recipe_hud.picking=false;
        self.kitchen.galley.held_meal=None;
        self.kitchen.galley.pending_free=None;
        self.clear_guest();
        if self.motion.as_ref().is_some_and(|m|matches!(m.action,Action::TakeMeal|Action::PutMeal)){self.motion=None;}
        if self.motion.as_ref().is_some_and(|m|matches!(m.object,Object::Beverage(_)|Object::Microwave(_)|Object::BarFlavor(_))){self.motion=None;}

        self.stop_scene();
        self.chess.exit();
        self.apartment.suspend();
        self.exit_monitor(ctx);
        self.phone.focus=0.;
        self.phone.turn=0.;
        self.phone.zoom_ease147=0.;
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
        self.drag109_reset();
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

    pub(super) fn destroy(&self, gl: &eframe::glow::Context) { self.renderer.destroy(gl); }

    pub(super) fn notice(&mut self, message: String) { self.displays.notice(message); }

    /// The original PC task-lamp gesture is deliberately not a wheel action.
    /// Share the input gate with the visible hover hint.
    fn desk_lamp_drag_available117(&self,target:Option<Object>)->bool{
        target==Some(Object::Lamp) && self.grip_context163(true)
            && !self.apartment.reserved(Object::Lamp) && !self.drag109_held()
            && self.world_prompt_visible108(self.task_lamp.grip163(),Object::Lamp)
    }
    fn desk_lamp_release117(&mut self,controls:bool,primary_down:bool){
        if !controls || !primary_down {
            self.task_lamp.dragging=false;
            self.task_lamp.cue163=egui::Vec2::ZERO;
            self.task_lamp.cue_until163=0.;
        }
    }
    #[allow(dead_code)]
    fn desk_lamp_input117(&mut self,input:&egui::InputState,mouse:egui::Vec2)->bool{
        self.desk_lamp_input181(input,mouse,input.pointer.primary_pressed())
    }
    fn desk_lamp_input181(&mut self,input:&egui::InputState,mouse:egui::Vec2,pressed:bool)->bool{
        if pressed && self.grip_input_ready154(input)
            && self.desk_lamp_drag_available117(self.target()){
            self.task_lamp.hand=self.action_hand(Object::Lamp,Action::On);
            self.task_lamp.dragging=true;
        }
        if !self.task_lamp.dragging{return false;}
        if !input.modifiers.shift {
            let moved=self.task_lamp.adjust(mouse*(self.settings.mouse_sensitivity*2.35));
            if mouse.length_sq()>0.001 {
                self.task_lamp.cue163=moved;
                self.task_lamp.cue_until163=input.time+0.11;
            }
        }else{
            self.task_lamp.cue163=egui::Vec2::ZERO;
        }
        true
    }


    pub(super) fn dance_on_floor(&self) -> bool {
        self.carry.is_none() && self.resident.rest.is_none() && self.resident.bed == 0.
            && self.resident.guest.is_none()
            && self.resident.bag.is_none()
    }

    pub(super) fn stand_for_dance(&mut self) {
        // A held companion and an active chess game stay under player control.
        if self.carry.is_some() || self.chess.active { return; }
        if self.guest_chair().is_some(){self.end_guest();return;}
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
        self.guard_bathdoor200(dt);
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
        let transform=render::avatar_transform(model,&self.resident,0.);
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

    fn toggle_flight385(&mut self, modifiers:egui::Modifiers)->bool {
        if let Some(flight)=self.flight.take() {
            self.eye=flight.landing(|p|self.walkable(p));
            self.yaw=flight.yaw;
            self.pitch=flight.pitch.clamp(-1.42,1.42);
            self.footfall=0.25;
            return true;
        }
        if !modifiers.ctrl && !modifiers.alt && !modifiers.command
            && self.seat.is_none() && self.airtime==0.
            && self.carry.is_none() && !self.busy_hand()
            && !self.interactions.reserved() && !self.task_lamp.dragging
            && self.hand.is_none() && self.hammer.is_none()
            && self.steps.is_empty() && self.walkable(self.eye)
        {
            self.flight=Some(flight::Flight::new(self.eye,self.yaw,self.pitch));
            return true;
        }
        false
    }

    pub(super) fn prepare_view(&mut self, ctx: &egui::Context, rect: egui::Rect, blocked: bool, menu_open: bool,
        bridge: Option<egui::Pos2>, dt: f32, reference: &listening::Reference, frame: &eframe::Frame,
        outputs: &[egui::Rect], window: Option<egui::Rect>) -> RoomView {
        #[cfg(feature="room-dev")]
        let (blocked,dt)=if self.renderer.static_warm382_status().is_some(){(true,0.)}else{(blocked,dt)};
        self.audio.get_or_insert_with(|| audio::Audio::start(reference.clone()));
        self.clock=(self.clock+dt)%6283.185;
        self.displays.tick_fans(dt);
        #[cfg(feature="room-dev")] if std::env::var_os("OPENANI_ROUTE147").is_some(){self.accept_route147();}
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_ACCEPT_WAKE_F8").is_some(){
            use std::sync::{OnceLock,atomic::{AtomicU8,Ordering}};
            static SEEDED:OnceLock<()>=OnceLock::new();static S:AtomicU8=AtomicU8::new(0);
            SEEDED.get_or_init(||{self.seat=Some(Object::Bed);self.hips=PILLOW_HIPS;self.recline=1.;self.on_bed=true;self.sitting=1.;self.bed_turn=0.;self.bed_goal=0.;self.duvet=1.;self.covered=true;self.bedside_on115=true;self.phone.held=std::env::var_os("OPENANI_ACCEPT_EMPTY_WAKE").is_none();self.eye=self.bed_eye();eprintln!("ACCEPT_WAKE seed bed phone={}",self.phone.held);});
            if self.pointer.phone(){static A:OnceLock<()>=OnceLock::new();A.get_or_init(||eprintln!("ACCEPT_WAKE phone opened"));}
            if self.bed_goal>0.5{static A:OnceLock<()>=OnceLock::new();A.get_or_init(||eprintln!("ACCEPT_WAKE turn right"));}
            if !self.covered{static A:OnceLock<()>=OnceLock::new();A.get_or_init(||eprintln!("ACCEPT_WAKE uncovered"));}
            if !self.bedside_on115{static A:OnceLock<()>=OnceLock::new();A.get_or_init(||eprintln!("ACCEPT_WAKE night lamp off"));}
            if S.load(Ordering::Relaxed)==2 && self.seat.is_none() && self.motion.is_none() {
              if self.phone.held {let point=phone::SPOTS[0].1+Vec3::Y*(0.087-phone::BASE); let mut saw=false; for offset in [vec3(0.,0.73,0.68),vec3(-0.25,0.74,0.49),vec3(0.28,0.70,0.44),vec3(0.,0.53,0.27),vec3(-0.18,0.6,0.39)] {self.eye=point+offset;let v=(point-self.eye).normalize();self.yaw=(-v.x).atan2(-v.z);self.pitch=v.y.asin();if self.target()==Some(Object::Desk){saw=true;break;}} static DIAG:OnceLock<()>=OnceLock::new();DIAG.get_or_init(||eprintln!("ACCEPT_WAKE slot ray={} clear={} standing={}",saw,self.socket_commit109(Object::Desk,Action::SetPhone),self.seat.is_none()));
               if self.target()==Some(Object::Desk) && self.socket_commit109(Object::Desk,Action::SetPhone) {
                static OK:OnceLock<()>=OnceLock::new();OK.get_or_init(||eprintln!("ACCEPT_WAKE standing aimed at free phone desk slot"));}
              }else{static DONE:OnceLock<()>=OnceLock::new();DONE.get_or_init(||eprintln!("ACCEPT_WAKE standing empty hands placement complete"));}
            }if self.sleep_fade>0. && S.load(Ordering::Relaxed)==0{S.store(1,Ordering::Relaxed);eprintln!("ACCEPT_WAKE asleep");}
            if self.sleep_fade==0. && S.load(Ordering::Relaxed)==1{S.store(2,Ordering::Relaxed);eprintln!("ACCEPT_WAKE woke day={}",matches!(self.time,crate::profile::RoomTime::Day));}
        }
let focused = ctx.input(|i| i.focused);
        if !focused || menu_open || !self.pointer.looking() || !self.around_bath() {
            self.bath_kit_aim258=None;
        }
        let panel=self.panel_open();
        let head_yaw=self.yaw-self.seat_yaw();
        let manual_door=self.drag109_door().map(|i|(i,self.home.slide[i]));
        if !manual_door.is_some_and(|(i,_)|i==1){self.guard_bathdoor200(dt);}
        self.home.tick(dt,head_yaw,self.pitch);
        if let Some((i,at))=manual_door {self.home.slide[i]=at;}
        self.water_tick(dt);
        self.bath_air_tick203(dt);
        self.warmer_tick222(dt);
        let [door,bath,_,_]=self.home.pose();
        if let Some(error)=self.tv.tick(self.eye,self.rotation()*Vec3::NEG_Z,door>0.,bath>0.) { self.notice(error); }
        let choosing=self.displays.choosing();
        if choosing {
            ctx.set_cursor_icon(egui::CursorIcon::Default);
            if focused && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE,Key::Escape)) {
                self.displays.cancel_choice();
            } else if !self.captured {
                self.displays.open_requested(frame);
            }
        }
        #[cfg(target_os="windows")]
        let blocked=blocked || self.portal.travel.is_some();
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
        let cooking_before181=self.world_cooking_capture181();
        let prep_modal=self.prep_input(ctx,focused&&!blocked&&!menu_open&&!monitoring);
        let reading258=self.book_input258(ctx,focused&&!blocked&&!menu_open&&!monitoring);
        let recipe_modal=reading258 || prep_modal || self.recipe_hud_input(ctx,focused&&!blocked&&!menu_open&&!monitoring
            && rect.width()>=185. && rect.height()>=245.);
        #[cfg(feature = "room-dev")]
        {
            let force = focused && !native && !system && !blocked
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F5));
            if force {
                if let Some(audio) = &mut self.audio { audio.refresh(reference); }
            }
            self.reload_room(frame, force);
        }
        let mut cancel = !blocked && !recipe_modal && ctx.input_mut(|i| (!system || !i.modifiers.shift)
            && pressed(i,Key::Escape) && i.consume_key(egui::Modifiers::NONE, Key::Escape)
            || (!native && !system && (bridge.is_some() || i.pointer.button_pressed(egui::PointerButton::Secondary))));
        if cancel && self.drag109_held() {
            self.drag109_finish(true);
            // RMB/Escape release the grip first rather than opening a menu.
            cancel=false;
        }
        if cancel && self.around_bath(){self.displays.clear_notice258();}
        if cancel && self.consume_bath_cancel216(focused,monitoring){
            cancel=false;
        }
        let return_click = native && ctx.input(|i| i.pointer.primary_clicked()
            && i.pointer.interact_pos().is_some_and(|p| Self::return_button(rect).contains(p)));
        let fallback_menu = cfg!(target_os = "windows") && focused && !blocked && !menu_open && !recipe_modal && self.wheel.is_none() && !monitoring
            && ctx.input_mut(|i| pressed(i,Key::F10) && i.consume_key(egui::Modifiers::NONE,Key::F10));
        let menu = focused && !blocked && (cancel || fallback_menu) && self.wheel.is_none() && !monitoring;
        if menu {
            let click = ctx.input(|i| i.pointer.interact_pos());
            let origin = if self.captured { rect.center() }
                else { rect.clamp(bridge.or(click).unwrap_or(rect.center())) };
            self.menu_cursor = Some(origin);
            self.previous_pointer = click;
        }
        let taking_seat = self.motion.as_ref().is_some_and(|m| matches!(m.action,Action::Sit|Action::Rest|Action::SitRim|Action::Soak));
        let space = self.flight.is_none() && focused && !blocked && !system && !recipe_modal
            && ctx.input(|i| pressed(i,Key::Space));
        let stopped=space && self.interactions.reserved();
        if stopped {self.stop_scene();}
        if space && !stopped && !monitoring && self.seat==Some(Object::Bath) && self.wheel.is_some(){
            self.wheel=None;
            self.selection=Default::default();
        }
        let bath_exit=space && !stopped && self.bath_cancel_owns_input203();
        let stand = space && !stopped && !bath_exit && (self.seat.is_some() || taking_seat);
        if stand { self.stand_requested = true; if std::env::var_os("OPENANI_ACCEPT_WAKE_F8").is_some(){eprintln!("ACCEPT_WAKE Space accepted");} }
        if stand || cancel {
            self.steps.clear();
            if self.motion.as_ref().is_some_and(|m| m.action == Action::Wait) {
                self.motion = None;
            }
        }
        let exiting = monitoring && (blocked || stand || return_click || (cancel && self.wheel.is_none())
            || (!native && !focused && !(cfg!(feature="room-dev") && self.pointer.phone() && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var("OPENANI_QA_ROOM63").as_deref()==Ok("phone-video"))) || (native && self.displays.escape()));
        if exiting && self.pointer.phone() && std::env::var("OPENANI_QA_ROOM63").as_deref()==Ok("phone-video"){eprintln!("ACCEPT147 exit_phone focused={focused} blocked={blocked} stand={stand} return_click={return_click} cancel={cancel}");} if exiting {
            self.exit_monitor(ctx);
            if native && !blocked { ctx.send_viewport_cmd(Cmd::Focus); }
        } else if native {
            self.transfer_pointer(ctx,outputs,window);
        }
        if blocked || cancel || !focused || stand { self.wheel = None;self.interactions.reset_menu(); }
        let active = focused && !blocked && !cancel && !native && !exiting && !stand && !self.holding() && !recipe_modal
            && self.wheel.is_none();
        let controls=active && (self.captured || self.pointer.phone()) && self.motion.is_none() && !self.lifting();
        if !controls || system || menu || menu_open || overlay || panel {
            self.drag109_finish(true);
        }
        let drag_lane181=controls && !system && !menu && !menu_open && !overlay && !panel
            && self.pointer.looking() && self.flight.is_none();
        let primary181=ctx.input(|i|self.room_primary181(i,frame,drag_lane181));
        if !drag_lane181 || primary181.cancel || !primary181.down {
            self.bath_finger_input258(false,false);
        }
        self.desk_lamp_release117(drag_lane181 && !primary181.cancel
            && self.grip_context163(true),primary181.down);
        let inspect=controls && !system && self.remote.held && ctx.input(|i| i.key_down(Key::R));
        let inspect=inspect || cfg!(feature="room-dev") && self.remote.held
            && std::env::var_os("OPENANI_QA_REMOTE110_VIEW").is_some();
        self.remote.tick(dt,inspect);
        if focused && self.captured && !blocked && !cancel && !monitoring && !stand && self.wheel.is_none() && !recipe_modal
            && self.flight.is_none() && (self.holding() || self.motion.is_some() || self.task_lamp.dragging) {
            ctx.input(|i| self.gesture_camera(i,dt));
        }
        if focused && !blocked && !menu_open && !recipe_modal && !self.pointer.phone()
            && (self.pointer.panel().is_some() || matches!(self.target(),Some(Object::Monitor(_))))
            && ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::P)) {
            self.exit_monitor(ctx);
            let private=!self.displays.private();
            self.displays.set_private(private);
            self.notice(if private {
                if russian() {"Трансляция экрана отключена"} else {"Desktop sharing paused"}
            }else if russian() {"Можно включить трансляцию вручную"} else {"Sharing can now be started manually"}.into());
        }
        if focused && !blocked && monitoring && !self.pointer.phone()
            && ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Z)) {
            self.desk_zoom138=!self.desk_zoom138;
        }
        if controls && system {
            if self.desk_wait_release138 {
                if !ctx.input(|i|i.pointer.primary_down()) { self.desk_wait_release138=false; }
            } else if ctx.input(|i|self.system_input(i,rect,bridge.is_some())) { self.exit_monitor(ctx); }
        } else if controls {
            ctx.input(|i| {
                let axis = |a,b| i.key_down(a) as i32 as f32 - i.key_down(b) as i32 as f32;
                let mouse = i.pointer.motion().unwrap_or_else(|| i.pointer.delta());
                if matches!(self.pointer,control::Mode::Browse(..)) {
                    self.move_cursor(mouse);
                    if pressed(i,Key::E) { self.open_wheel(i.time); }
                    return;
                }
                if self.pointer.looking() && !menu_open {
                    if !overlay && !panel && !menu && self.at_wardrobe() && self.wardrobe_controls155()
                        && !i.modifiers.any() && (pressed(i,Key::G) || pressed(i,Key::B)) {
                        use wardrobe_controls155::Target;
                        self.wardrobe_toggle155(if pressed(i,Key::G) {Target::Rail} else {Target::Basket});
                        return;
                    }
                    if pressed(i,Key::V) {
                        if self.toggle_flight385(i.modifiers) {return;}
                    }
                    if let Some(flight)=&mut self.flight {
                        let s=self.settings.mouse_sensitivity;
                        flight.look(axis(Key::ArrowLeft,Key::ArrowRight)*dt*1.9-mouse.x*s,
                                    axis(Key::ArrowUp,Key::ArrowDown)*dt*1.9-mouse.y*s);
                        let speed=if i.modifiers.shift { self.settings.sprint_mps*2. }
                            else { self.settings.walk_mps };
                        let lift=i.key_down(Key::Space) as i32-i.modifiers.ctrl as i32;
                        flight.advance(axis(Key::D,Key::A),axis(Key::W,Key::S),lift as f32,speed,dt);
                        return;
                    }
                }
                if self.flight.is_some() { return; }
                let mouse=if !menu_open && !overlay && !panel {
                    let holding=self.drag109_moving() || self.bathroom_grab49();
                    let adjusted=self.drag_input181(i,mouse,primary181);
                    if holding && pressed(i,Key::E) {return;}
                    adjusted
                }else{mouse};
                if self.resting_solo() && self.pointer.looking() {
                    if self.sleep_fade>0. {return;}
                    if pressed(i,Key::A) || pressed(i,Key::D) {
                        if self.bed_turn==self.bed_goal {
                            if self.bed_goal.abs()>=2. {
                                self.bed_turn=if pressed(i,Key::D) {-2.} else {2.};
                                self.bed_goal=self.bed_turn;
                            }
                            self.bed_goal+=if pressed(i,Key::D) {1.} else {-1.};
                            self.sound("BedRollOver",self.eye);
                        }
                        return;
                    }
                    if pressed(i,Key::B) {self.covered=!self.covered;return;}
                    if pressed(i,Key::L) {self.bedside_on115=!self.bedside_on115;return;}
                    if pressed(i,Key::Z) {self.covered=true;self.sleep_from=self.effective_hour();self.sleep_fade=0.001;return;}
                }
                if pressed(i,Key::B) && self.pointer.looking() && self.seat.is_none() && self.motion.is_none()
                    && !self.resident.resting && self.target()==Some(Object::Bed) && self.bed_access() {
                    self.tidy152=true;
                    return;
                }
                if self.phone.held && pressed(i,Key::R) {
                    self.open_phone();
                    return;
                }
                if self.remote.held {
                    self.remote_input(i,rect,inspect);
                    if inspect { return; }
                }

                if drag_lane181 && !primary181.cancel && primary181.pressed && self.handset_water230(){return;}
                if self.pointer.looking() && self.held_drink_primary119(i){return;}
                if !self.spatial_prep_owns_primary() && (i.pointer.primary_down() || i.pointer.primary_pressed()) && self.motion.is_none()
                    && self.kitchen.phase==kitchen::Phase::Board && self.seat.is_none() && self.kitchen_hands_ready()
                    && !self.interactions.reserved() && self.target()==Some(Object::Prep){self.kitchen.chop();}
                if self.water.held.is_some() && i.pointer.primary_pressed() {self.squeeze_duck();}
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
                if drag_lane181 && !primary181.cancel && self.desk_lamp_input181(i,mouse,primary181.pressed){return;}
                let yaw = self.yaw + axis(Key::ArrowLeft,Key::ArrowRight)*dt*1.9 - mouse.x*sensitivity;
                if self.carry_fits(self.eye,yaw) { self.yaw=yaw; }
                self.pitch = (self.pitch + axis(Key::ArrowUp,Key::ArrowDown)*dt*1.9 - mouse.y*sensitivity).clamp(-1.42,1.42);
                if drag_lane181 && !primary181.cancel &&
                    self.bath_finger_input258(primary181.down,primary181.pressed){return;}
                if self.seat.is_some() {
                    self.clamp_seated_view();
                    if drag_lane181 && !primary181.cancel && primary181.pressed && self.hand_water_start208(){return;}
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
                        self.eye=walk_axis376(self.eye,d,|p|self.walkable(p));
                    }
                    // Integrate actual travel so a blocked player stays quiet.
                    let stride = if self.carry.is_some() { 0.475 } else if i.modifiers.shift { 0.769 } else { 0.606 };
                    if self.airtime==0. { self.footfall+=self.eye.distance(before)/stride; }
                    if self.footfall>=1. {
                        self.footfall-=1.;
                        self.step_side = -self.step_side;
                        let source = vec3(self.eye.x,0.02,self.eye.z)
                            +Quat::from_rotation_y(self.yaw)*(Vec3::X*self.step_side*0.105+dir*0.17);
                        let source=source+Vec3::Y*entry_level::surface(source.x,source.z);
                        self.sound(if walk::rug(source)>0.5 || entry_level::on_mat(source.x,source.z) { "RugStep" } else { "Footstep" },source);
                    }
                    let height = if i.modifiers.ctrl && self.carry.is_none() { 1.06 } else { 1.58 };
                    self.eye.y += (height + entry_level::eye_offset(self.eye.x,self.eye.z) + self.jump_height() - self.eye.y) * (dt * 10.).min(1.);
                    if space && !stopped && self.airtime==0. && self.carry.is_none() {
                        self.jump_book=match self.aim(true).0 { Some(Object::Book(i))=>Some(i), _=>None };
                        self.airtime = f32::EPSILON;
                        self.sound("Jump",vec3(self.eye.x,0.02+entry_level::surface(self.eye.x,self.eye.z),self.eye.z));
                    }
                }
                if !menu_open && self.pointer.looking() {
                    if self.desk_adjust141(i) || self.desk_click138(i) {return;}
                    if !overlay && !panel && !menu && !i.modifiers.any() && pressed(i,Key::E) {
                        if let Some((kind,_))=self.wardrobe_target155() {
                            self.wardrobe_toggle155(kind);
                            return;
                        }
                    }
                    self.bath_kit_aim258=if self.around_bath(){
                        self.aim(true).0.filter(|x|matches!(x,Object::BathKit204(2..=4)))
                    }else{None};
                    self.compact_interaction_input(i,rect);
                }
            });
        }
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
                let floor=vec3(self.eye.x,0.02+entry_level::surface(self.eye.x,self.eye.z),self.eye.z);
                self.sound(if walk::rug(floor)>0.5 || entry_level::on_mat(floor.x,floor.z) { "RugLand" } else { "Land" },floor);
            }
        }
        self.capture(ctx, focused && !self.cooking_cursor_modal181(recipe_modal,cooking_before181) && !self.panel_open() && !self.chess.viewing() && (if cfg!(target_os = "windows") { !blocked && !menu && !menu_open } else { !blocked || menu_open })
            && !self.displays.choosing() && !self.pointer.native() && !self.pointer.phone());
        // Make room for the cup without leaving the launcher or the active app.
        let sipping=self.motion.as_ref().is_some_and(|m|m.action==Action::Drink);
        self.phone.video.phone_layer154(self.pointer.phone() && self.phone.held);
        self.phone.tick(self.pointer.phone() && !sipping,self.phone.video.visible || self.displays.os.on(openani_os::Display::Phone),dt);
        // Continue a sound-linked gesture even if a menu opens during it.
        let previous_curtains=[self.curtain,self.home.curtain];
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let doortrace565_drag=doortrace565::scope("doortrace565-game.tsv","drag_begin","drag_end",[ctx.cumulative_pass_nr() as u64,doortrace565::opt(self.drag109_door()),0,0,0,0,0,0]);
        self.drag109_update(dt);
        #[cfg(all(target_os="windows",feature="room-dev"))] drop(doortrace565_drag);
        #[cfg(all(target_os="windows",feature="room-dev"))] doortrace565::pose(self.home.slide,self.home.open,self.motion.as_ref().and_then(|m|match m.object{Object::Door(i)=>Some(i),_=>None}),self.drag109_door(),ctx.cumulative_pass_nr() as u64);
        static FLOW152:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let flow152=cfg!(feature="room-dev") && *FLOW152.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_FLOW152").is_some());
        let towel_qa=cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_TOWEL_LIVE210").is_some();
        #[cfg(feature="room-dev")]
        let dynamic418_active=dynamic418::enabled() && self.renderer.static_warm382_done();
        #[cfg(not(feature="room-dev"))]
        let dynamic418_active=false;
        if self.motion.is_some() || self.kit.in_hand() || (!blocked && focused) || flow152 || towel_qa || dynamic418_active {
            #[cfg(all(target_os="windows",feature="room-dev"))]
            let doortrace565_tick=doortrace565::scope("doortrace565-game.tsv","tick_begin","tick_end",[ctx.cumulative_pass_nr() as u64,self.home.slide[0].to_bits() as u64,self.home.slide[1].to_bits() as u64,self.home.open[0] as u64,self.home.open[1] as u64,0,0,0]);
            self.tick(dt);
            #[cfg(all(target_os="windows",feature="room-dev"))] drop(doortrace565_tick);
            self.bed_update(dt.max(0.));
        }
        self.update_curtain_motion(previous_curtains,dt);
        if focused && !overlay {
            if let Some(at)=self.chess.tick(dt,self.apartment.awaiting_move()) { self.sound("BookSetDownDeskSoft",at); }
        }
        #[cfg(feature="room-dev")]
        if preview_flight385() && self.renderer.static_warm382_done(){flight_probe385(ctx,self);}
        #[cfg(feature="room-dev")]
        if render::overview390_enabled() && (self.renderer.static_warm382_done() || render::overview390_state()>=2){overview_probe390(ctx,self);}
        let aspect = if render::overview390_enabled(){16./9.}else{rect.aspect_ratio().max(0.1)};
        let fov = if render::overview390_enabled() && self.flight.is_some(){65.89f32.to_radians()}else if self.pointer.panel().is_some() {
            2.*((0.89/aspect).max(0.34)/(self.eye.z+2.596)).atan()
        } else { self.phone.fov(self.settings.fov_degrees.to_radians(),aspect,self.bed_phone147()) };
        self.sync_bath_screen_block258();
        let editing=self.decor.visible;
        let tea_focus=self.tea_focus(dt,fov,aspect);
        let (view_eye,matrix)=if editing { self.decor.camera(rect) }
            else if let Some(i)=self.pointer.panel().filter(|_|self.desk_zoom138 || self.system_cursor()) {
                let (eye,view)=openani_os::camera(i,aspect,self.desk_zoom138);
                let rig=self.desk_matrix141(i,1.);
                (rig.transform_point3(eye),view*rig.inverse())
            }
            else if self.tv.visible && self.tv.lampa() { tv::camera(aspect) }
            else if let Some(flight)=self.flight {
                let eye=flight.eye;
                let dir=flight.rotation()*Vec3::NEG_Z;
                (eye,Mat4::perspective_rh_gl(fov,aspect,0.035,96.)*Mat4::look_to_rh(eye,dir,Vec3::Y))
            }
            else if let Some(view)=tea_focus { view }
            else { self.chess.camera(self.eye+self.bath_daily248_camera_offset(),self.drag109_camera(self.rotation()),fov,aspect) };
        #[cfg(target_os="windows")]
        let (view_eye,matrix)=self.portal_camera(fov,aspect).unwrap_or((view_eye,matrix));
        let (view_eye, matrix) = walk_qa(ctx, aspect, self, dt).unwrap_or((view_eye, matrix));
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let (view_eye,matrix)=if std::env::var_os("OPENANI_QA_CINEMA130").is_some(){
            self.portal_fixture();
            self.portal_camera(fov,aspect).unwrap_or((view_eye,matrix))
        }else{(view_eye,matrix)};
        if table_view && focused && !overlay { self.chess.input(ctx,rect,matrix); }
        let screens_visible=editing || self.home.sightline(view_eye,vec3(0.,1.23,-2.59),vec3(0.82,0.23,0.04));
        // The native CanvasTTY permission dialog temporarily owns keyboard focus.
        let cursor=if focused && (!self.pointer.phone() || self.phone.focus>=1.) {self.pointer.app()} else {None};
        #[cfg(target_os="windows")]
        self.displays.near_monitor(self.close_monitor().or(self.pointer.panel().filter(|_|self.desk_zoom138)));
        self.displays.update(ctx,rect,matrix,(focused && screens_visible) || self.pointer.native(),cursor);
        #[cfg(target_os="windows")]
        if self.portal.leaving || ctx.input(|i|i.viewport().minimized==Some(true)){self.displays.pause_portal();}
        if self.pointer.panel().is_some_and(|i| if self.system_cursor() {
            !self.displays.local(i) || self.seat!=Some(Object::Chair)
        } else {!self.displays.ready(i)}) {
            self.exit_monitor(ctx);
            self.wheel = None;
        }
        let (_,centre,half)=self.resident.volume(self.interactions.frame.as_deref());
        let agent=matrix*centre.extend(1.);
        let outside_knock_qa=cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_KNOCK_LIVE217").is_some();
        let visible=self.has_resident && !editing && (outside_knock_qa || self.carry.is_some() || (agent.w > -0.75 && agent.x.abs()<agent.w+1.85
            && agent.y.abs()<agent.w+2.55 && self.home.sightline(view_eye,centre,half)));
        // Hands, held props and staged actions can still depend on off-camera anchors.
        let animate = visible || self.hand.is_some() || self.carry.is_some() || self.drink.service.is_some()
            || self.towel_actor_arm204().is_some()
            || self.interactions.reserved() || self.busy_hand() || self.hammer.is_some() || self.drag109_has_pose();
        // Picking uses the previous pose. Include the reach of an outstretched
        // arm and a sprint step before switching to the exact CPU surface.
        let distance = ((self.eye - centre).abs() - half).max(Vec3::ZERO);
        let distant = distance.length_squared() > (self.settings.reach_m + 1.05).powi(2)
            && self.hand.is_none() && self.carry.is_none() && self.hammer.is_none();
        self.tick_visual_lighting(dt);
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_QA_LIGHT_TRANSITION").is_some() {
            eprintln!("QA light transition: target={:.4} visual={:.4} ceiling={:.4}",self.effective_hour(),self.visual_hour(),self.visual_light_levels()[1]);
        }
        #[cfg(all(target_os="windows",feature="room-dev"))]
        doortrace565::pose(self.home.slide,self.home.open,self.motion.as_ref().and_then(|m|match m.object{Object::Door(i)=>Some(i),_=>None}),self.drag109_door(),ctx.cumulative_pass_nr() as u64);
        let grip_enabled163=controls && !system && !menu && !menu_open && !overlay && !panel;
        #[cfg(feature="room-dev")]
        super::frame::slow376::door_context380(self.home.slide,self.home.open,
            self.motion.as_ref().and_then(|m|match m.object{Object::Door(i)=>Some(i),_=>None}),
            self.drag109_door(),visible,animate,distant,self.resident.walking());
        RoomView { rect, view_eye, matrix, visible, animate, distant, active, grip_enabled163, tv_input, overlay, panel, menu }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, view: RoomView, model: &Model,
        surface: Option<render::Surface<'_>>, turn: f32, dt: f32, change: Option<&mut super::avatar_change::Change>)
        -> Option<egui::Pos2> {
        #[cfg(feature="room-dev")]
        let dt=if self.renderer.static_warm382_status().is_some(){0.}else{dt};
        let RoomView { rect, view_eye, matrix, visible, active, grip_enabled163, tv_input, overlay, panel, menu, .. } = view;
        let ctx = ui.ctx();
        let editing = self.decor.visible;
        wheel::set_style112(ctx,self.hint_scale112,self.hint_alpha112,self.hint_theme113);
        #[cfg(feature="room-dev")]
        if let Some(failed)=self.reload.startup356_status(){
            if failed && render::static_warm382_play_enabled(){ctx.data_mut(|d|d.insert_temp(egui::Id::new("openani.static_prewarm382.play_done"),true));}
            let painter=ui.painter();
            painter.rect_filled(rect,0.,egui::Color32::from_rgb(22,25,31));
            let title=match (russian(),failed){
                (true,false)=>"\u{41f}\u{43e}\u{434}\u{433}\u{43e}\u{442}\u{43e}\u{432}\u{43a}\u{430} \u{43a}\u{432}\u{430}\u{440}\u{442}\u{438}\u{440}\u{44b}\u{2026}",
                (true,true)=>"\u{41d}\u{435} \u{443}\u{434}\u{430}\u{43b}\u{43e}\u{441}\u{44c} \u{437}\u{430}\u{433}\u{440}\u{443}\u{437}\u{438}\u{442}\u{44c} \u{43a}\u{432}\u{430}\u{440}\u{442}\u{438}\u{440}\u{443}",
                (false,false)=>"Preparing the apartment...",
                (false,true)=>"The apartment could not be loaded",
            };
            painter.text(rect.center(),egui::Align2::CENTER_CENTER,title,egui::FontId::proportional(19.),egui::Color32::WHITE);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(if failed{250}else{50}));
            return None;
        }
        let transform = self.avatar_transform(model,turn);
        self.body_space.update(model,transform,self.eye);
        self.slosh(dt);
        let lifted=self.motion.as_ref().and_then(|m|{
            if m.action!=Action::Inspect{return None;}
            let origin=match m.object{
                Object::Station(6) if self.kitchen.galley.coffee>=5.=>vec3(-3.405,1.01,4.94),
                Object::Tea(i @ 4..=5)=>kitchen::tea_point(i),
                Object::Soup=>kitchen::BOWL,
                _=>return None
            };
            Some(origin.lerp(self.eye+self.rotation()*vec3(0.,-0.1,-0.16),smooth((m.time.min(m.duration-m.time)/0.45).clamp(0.,1.))))
        });
        let slosh_source=self.dinner_pose().map(|p|p.at).or(lifted);
        self.kitchen.galley.slosh(slosh_source,dt);
        self.tick_smoke(dt);
        let right=self.rotation()*Vec3::X;
        self.drink.aligned=self.drink.service.is_some() && self.pour_aligned(model,transform);
        self.see_towel_wrist204(model,transform);
        #[cfg(feature="room-dev")]
        let (view_eye,matrix)=self.live_broth127(ctx,model,transform,rect).unwrap_or((view_eye,matrix));
        #[cfg(feature="room-dev")]
        let (view_eye,matrix)=self.towel_live210(ctx,model,rect).unwrap_or((view_eye,matrix));
        #[cfg(feature="room-dev")]
        let (view_eye,matrix)=self.knock_live217(ctx,model,transform,rect).unwrap_or((view_eye,matrix));
        let pouring=self.drink.service.filter(|s| self.drink.aligned && (0.81..2.53).contains(&s.pour)).map(|_| self.pour_target());
        let hour = self.effective_hour();
        if let Some(a)=&mut self.audio {
            a.listener_bath2(self.eye,right,self.bath_quiet2);
            a.ambience(hour,self.sash.abs(),self.curtain,&self.home,pouring,&self.water,self.bath_access192.pose()[2]);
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
        // Continue simulation, but skip the GL scene while Windows owns the desktop.
        if !ctx.input(|i|i.viewport().minimized==Some(true)) {
            self.renderer.paint(ui.painter(),rect,self,view_eye,matrix,model,transform,visible,surface,false,shutter);
        }
        #[cfg(feature="room-dev")]
        if let Some((step,total,failed))=self.renderer.static_warm382_status(){
            // This is drawn *after* the actual warm scene callback on the same target.
            // It prevents scratch camera snapshots from reaching the player, not a fake ready screen.
            ui.painter().rect_filled(rect,0.,egui::Color32::from_rgb(22,25,31));
            let text=if failed{"Static scene prewarm failed; diagnostic not ready".to_owned()}else if russian(){format!("\u{41f}\u{43e}\u{434}\u{433}\u{43e}\u{442}\u{43e}\u{432}\u{43a}\u{430} \u{441}\u{446}\u{435}\u{43d}\u{44b} ({step}/{total})...")}else{format!("Preparing static scene ({step}/{total})...")};
            ui.painter().text(rect.center(),egui::Align2::CENTER_CENTER,text,egui::FontId::proportional(19.),egui::Color32::WHITE);
            ctx.request_repaint_after(std::time::Duration::from_millis(if failed{250}else{16}));
            return None;
        }
        if visible { render::censor(ui.painter(),rect,model,matrix*transform); }
        if (active || (cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_PLACEMENT111_VIEW").is_some())) && !editing && !overlay && !menu && !panel && self.flight.is_none() && self.wheel.is_none() { self.placement_hud(ui.painter(),rect,matrix); }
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
        } else if self.book_visible258() && !overlay && !menu && !panel {
            self.book_ui258(ui.painter(),rect);
        } else if self.flight.is_some() {
            if !overlay && !panel && !menu {
                self.draw_crosshair(ui.painter(),rect,false);
                let label=if russian() { "ПОЛЁТ  |  V: выйти  ·  WASD: лететь  ·  Пробел/Ctrl: вверх/вниз  ·  Shift: быстрее" }
                    else { "NOCLIP  |  V: exit  ·  WASD: fly  ·  Space/Ctrl: up/down  ·  Shift: boost" };
                let _=wheel::command_strip121(ui.painter(),rect,rect.center_top()+egui::vec2(0.,21.),
                    label,13.,700.,40.,1.);
            }
        } else {
            let objectives=self.show_interaction_objectives && !overlay && !menu && !panel
                && self.wheel.is_none() && !self.kitchen.galley.recipe_hud.picking;
            let reserve=objectives && (self.kitchen.session.is_some() || self.recipe_pin_visible110(rect));
            wheel::begin_objective115(ui.painter(),rect,reserve);
            if self.kitchen.session.is_none() || self.cooking108_spatial()
                || (self.spatial_prep_active() && !self.spatial_prep_hint()){self.hud(ui,rect,active,grip_enabled163,view_eye,matrix);}
            if !overlay && !menu && !panel {
                if self.kitchen.session.is_some() && !self.kitchen.galley.recipe_hud.picking{self.prep_view(ui,rect,matrix);}else{self.recipe_hud_view(ui,rect,matrix);}
            }
            wheel::end_objective115(ui.painter(),rect,objectives && self.wheel.is_none());
            if active && self.show_interaction_keys && self.resting_solo() && self.wheel.is_none() && !overlay && !menu && !panel {
                let text=if russian() {"A/D Поза · B Одеяло · L Свет · Z Сон"} else {"A/D Pose · B Blanket · L Light · Z Sleep"};
                let _=wheel::command_strip121(ui.painter(),rect,rect.center_top()+egui::vec2(0.,23.),
                    text,13.,540.,36.,1.);
            }
            if self.sleep_fade>0. {ui.painter().rect_filled(rect,0.,egui::Color32::from_black_alpha((self.sleep_fade.min(1.)*255.) as u8));}
            if active && self.show_interaction_hints && !overlay && !menu && !panel && !editing
                && self.wardrobe_controls155() {
                if let Some((kind,at))=self.wardrobe_target155() {
                    let caption=kind.caption(russian(),self.browse_goal==kind.goal(),true);
                    let grip_ok=(grip_enabled163 || cfg!(feature="room-dev") &&
                        std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_AIM").is_some())
                        && ui.input(|i|!i.pointer.primary_down() && self.grip_input_ready154(i));
                    let grip=if grip_ok { self.aux_hover164(kind,at) } else {None};
                    let mut caption=caption.to_owned();
                    if let Some((anchor,axis))=grip {
                        caption.push_str(if russian(){"\nЛКМ · Сдвинуть"}else{"\nLMB · Slide"});
                        wheel::grip_marker155(ui.painter(),rect,matrix,anchor,axis,1.,self.show_crosshair);
                    }
                    let _=wheel::world_hint108(ui.painter(),rect,matrix,at,&caption,1.);
                } else if self.show_interaction_keys && self.at_wardrobe() {
                let s=if russian() {"G · Раздвинуть / вернуть одежду     B · Открыть / закрыть корзину"}
                      else {"G · Spread / reset hangers     B · Open / close basket"};
                let _=wheel::command_strip121(ui.painter(),rect,rect.center_top()+egui::vec2(0.,28.),
                    s,14.,600.,36.,1.);
                }
            }
        }
        // Status is painted after all world actions and the single recipe
        // directive, so its layout knows the actual occupied screen regions.
        // Keep blocked-action feedback even if contextual hints are hidden.
        if !overlay && !panel && !menu && !editing && !self.kitchen.galley.recipe_hud.picking && self.sleep_fade<0.35 {
            if let Some(text)=self.displays.status_notice116(){
                let top=if self.resting_solo() || self.at_wardrobe() || self.flight.is_some(){48.}else{36.};
                if wheel::status_notice116(ui.painter(),rect,text,top).is_some(){
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                }
            }
        }
        #[cfg(target_os="windows")]
        {
            let shade=self.transition_shade();
            if shade>0. {ui.painter().rect_filled(rect,0.,egui::Color32::from_black_alpha((255.*shade) as u8));}
        }
        if menu { self.menu_cursor } else { None }
    }

    #[cfg(feature="room-dev")]
    fn blocked_fridge_notice116()->Vec3 {
        kitchen::moved(vec3(-3.08,1.58,4.39),0.45)
    }

    #[cfg(feature="room-dev")]
    fn seed_status_notice116(&mut self,mode:&str){
        let previous_eye=self.eye;
        match mode{
            "fridge"=>{
                let closed=self.kitchen.doors[1];
                self.eye=Self::blocked_fridge_notice116();
                self.kitchen.doors[1]=0.;
                assert!(!self.kitchen.clear_swing(1,self.eye,true),"fixture must actually block fridge swing");
                self.act(Object::Fridge(1),actions::Step::plain(Action::Open),self.settings.gesture);
                assert_eq!(self.kitchen.doors[1],0.);
                assert!(self.motion.is_none(),"blocked fridge cannot start moving");
                let expect=if russian(){"Отойди от дверцы холодильника."}else{"Step away from the refrigerator door."};
                assert_eq!(self.displays.status_notice116(),Some(expect));
                self.kitchen.doors[1]=closed;
            }
            "door"=>{
                let was_open=self.home.open[0];
                let (_,jamb,_)=home::door(0,0.);
                self.eye=vec3(jamb.x,1.58,jamb.z);
                self.home.open[0]=true;
                assert!(!self.doorway_clear109(0),"fixture must actually occupy doorway");
                self.set_door(0,false);
                assert!(self.home.open[0],"occupied door stays open");
                let expect=if russian(){"Освободи дверной проём"}else{"Clear the doorway first"};
                assert_eq!(self.displays.status_notice116(),Some(expect));
                self.home.open[0]=was_open;
            }
            _=>return,
        }
        self.eye=previous_eye;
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

#[cfg(feature="room-dev")]
fn overview_probe390(ctx:&egui::Context,room:&mut Room){
    use std::{sync::{Mutex,OnceLock},time::Instant};
    struct S{seen:u32,park:Option<Vec3>,start:Instant,done:bool}
    static STATE:OnceLock<Mutex<S>>=OnceLock::new();
    let mut s=STATE.get_or_init(||Mutex::new(S{seen:0,park:None,start:Instant::now(),done:false})).lock().unwrap();
    if s.done{return;}
    let phase=render::overview390_state();
    if phase>=2 {
        if phase==2 && (!room.toggle_flight385(egui::Modifiers::NONE) || room.flight.is_some() || !room.walkable(room.eye)){eprintln!("OVERVIEW390 FAIL landing");}
        s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;
    }
    if s.start.elapsed().as_secs()>60 {eprintln!("OVERVIEW390 FAIL timeout");s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;}
    ctx.request_repaint();let paint=route_perf115::take_painted380();if paint==0{return;}
    if s.park.is_none(){s.seen+=1;if s.seen<8 || paint!=2{return;}let entry=room.eye;
        if !room.toggle_flight385(egui::Modifiers::NONE){eprintln!("OVERVIEW390 FAIL V enter");s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;}
        s.park=Some(entry);eprintln!("OVERVIEW390 enter V actual_restored=true parked={entry:?}");return;}
    if Some(room.eye)!=s.park || room.flight.is_none(){eprintln!("OVERVIEW390 FAIL parked player changed");s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;}
    if phase==1{return;}
    let target=vec3(3.99,14.0,3.0);let gaze=vec3(0.,0.6,4.0);let f=room.flight.as_mut().unwrap();
    let delta=target-f.eye;let distance=delta.length();if distance>0.0001{let ray=delta/distance;f.yaw=(-ray.x).atan2(-ray.z);f.pitch=ray.y.asin();f.advance(0.,1.,0.,12.0,(distance/12.).min(0.05));return;}
    let ray=(gaze-f.eye).normalize();f.yaw=(-ray.x).atan2(-ray.z);f.pitch=ray.y.asin();render::overview390_parked();
    eprintln!("OVERVIEW390 parked cutaway=true eye={:?} target={gaze:?}",f.eye);
}

#[cfg(feature="room-dev")]
fn preview_flight385()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||cfg!(target_os="windows")
        && std::env::var("OPENANI_PERF_FLIGHT_POSTWARM388").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_PERF_STATIC_PREWARM382_PLAY").is_none()
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::args_os().any(|a|a=="--game-room")
        && std::env::current_exe().ok().is_some_and(|e|
            e.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe") &&
            e.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356")))
}

#[cfg(feature="room-dev")]
fn flight_probe385(ctx:&egui::Context,room:&mut Room){
    use std::{sync::{Mutex,OnceLock},time::Instant};
    const TARGETS:[(&str,[f32;3],[f32;3]);11]=[
        ("desk",[-0.58,1.49,-0.02],[1.142,1.02,-1.34]),
        ("wardrobe",[1.12,1.58,2.13],[2.115,1.14,2.508]),
        ("entry",[4.57,2.15,3.84],[3.32,1.58,3.84]),
        ("bath",[5.11,1.60,5.94],[5.428,1.37,6.81]),
        ("hall",[3.02,1.58,4.93],[0.55,1.27,7.92]),
        ("sofa",[-0.32,1.55,5.58],[0.23,0.76,6.42]),
        ("atelier",[-1.74,1.69,8.39],[-3.11,0.88,7.78]),
        ("kitchen",[-1.80,1.58,5.60],[-3.47,1.30,6.85]),
        ("roof",[3.1,5.6,6.2],[0.9,0.8,4.6]),
        ("outside",[9.4,4.1,7.7],[2.1,1.5,5.2]),
        ("return",[0.12,1.58,1.24],[0.12,1.55,0.]),
    ];
    struct S{boot:Instant,prev:Instant,leg:usize,seen:u32,hold:u32,actor:u32,travel:u32,max:f64,park:Option<Vec3>,done:bool}
    static STATE:OnceLock<Mutex<S>>=OnceLock::new();
    let now=Instant::now();
    let mut s=STATE.get_or_init(||Mutex::new(S{boot:now,prev:now,leg:0,seen:0,hold:0,actor:0,travel:0,max:0.,park:None,done:false})).lock().unwrap();
    if s.done{return;}
    let paint=route_perf115::take_painted380();
    let elapsed=now.duration_since(s.prev).as_secs_f64()*1000.;s.prev=now;
    if s.boot.elapsed().as_secs()>300{
        eprintln!("FLIGHT385 FAIL timeout leg={} seen={}",s.leg,s.seen);
        s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;
    }
    ctx.request_repaint();
    if paint==0{return;}
    s.seen+=1;
    if s.park.is_none(){
        if s.seen<8 || paint!=2{return;}
        let entry=room.eye;
        if !room.toggle_flight385(egui::Modifiers::NONE){
            eprintln!("FLIGHT385 FAIL V entry refused eye={entry:?}");s.done=true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;
        }
        s.park=Some(entry);
        eprintln!("FLIGHT385 enter parked={entry:?} actor=true restored_ack=true");
        return;
    }
    if Some(room.eye)!=s.park || room.flight.is_none(){
        eprintln!("FLIGHT385 FAIL parked player moved or flight lost leg={}",s.leg);
        s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;
    }
    let (name,target,gaze)=TARGETS[s.leg];
    let (target,gaze)=(Vec3::from_array(target),Vec3::from_array(gaze));
    let f=room.flight.as_mut().unwrap();
    let delta=target-f.eye;let distance=delta.length();
    s.max=s.max.max(elapsed);
    if distance>0.0001{
        let ray=delta/distance;
        f.yaw=(-ray.x).atan2(-ray.z);f.pitch=ray.y.asin();
        f.advance(0.,1.,0.,8.0,(distance/8.).min(1./30.));
        s.travel+=1;
        if (f.eye-target).length()<=0.0001 {
            let ray=(gaze-f.eye).normalize();
            f.yaw=(-ray.x).atan2(-ray.z);f.pitch=ray.y.asin();
        }
        return;
    }
    s.hold+=1;s.actor+=u32::from(paint==2);
    if s.hold<24{return;}
    eprintln!("FLIGHT385 leg={} name={name} travel={} paints={} actor={} high_ms={:.3} eye={:?}",s.leg,s.travel,s.hold,s.actor,s.max,f.eye);
    s.leg+=1;s.hold=0;s.actor=0;s.travel=0;s.max=0.;
    if s.leg==TARGETS.len(){
        let exited=room.toggle_flight385(egui::Modifiers::NONE) && room.flight.is_none() && room.walkable(room.eye);
        if exited{eprintln!("FLIGHT385 DONE legs=11 walkable_landing=true eye={:?}",room.eye);}
        else{eprintln!("FLIGHT385 FAIL unsafe V landing eye={:?}",room.eye);}
        s.done=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

// DoorFreeze380 diagnostic draft, paste before walk_qa (room-dev).
#[cfg(feature="room-dev")]
fn preview_door380()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||cfg!(target_os="windows")
        && std::env::var("OPENANI_PERF_DOOR_FREEZE380").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::args_os().any(|a|a=="--game-room")
        && std::env::current_exe().ok().is_some_and(|e|
            e.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe") &&
            e.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356")))
}

#[cfg(feature="room-dev")]
fn postwarm_door382()->bool{
    std::env::var("OPENANI_PERF_STATIC_PREWARM382_POSTDOOR").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var_os("OPENANI_PERF_DOOR_FREEZE380").is_none()
}
#[cfg(feature="room-dev")]
fn door_freeze380(ctx:&egui::Context, aspect:f32, room:&mut Room)->(Vec3,Mat4){
    use std::{sync::{Mutex,OnceLock},time::Instant};
    struct S{boot:Instant,prev:Instant,phase:Instant,next:usize,issued:bool,painted:u32,actor:u32,gt50:u32,gt100:u32,max:f64,eye:Vec3,heading:Vec3,done:bool,initialized:bool}
    static STATE:OnceLock<Mutex<S>>=OnceLock::new();
    let now=Instant::now();
    let mut s=STATE.get_or_init(||Mutex::new(S{boot:now,prev:now,phase:now,next:0,issued:false,
        painted:0,actor:0,gt50:0,gt100:0,max:0.,eye:vec3(0.15,1.58,3.92),heading:-Vec3::Z,done:false,initialized:false})).lock().unwrap();
    if !s.initialized{if postwarm_door382(){eprintln!("POSTREADY_DOOR382 begin static_warm_ack=true owned_private_probe=true");}room.home.open=[false;2];room.home.slide=[0.;2];room.eye=s.eye;room.yaw=(-s.heading.x).atan2(-s.heading.z);room.pitch=s.heading.y.asin();s.initialized=true;}
    // Add `pub(super) fn take_painted380()->u8 { ACTOR281.swap(0, Ordering::Relaxed) }`
    // to route_perf115.rs. Existing render callback sets this with heavy day/night QA.
    let paint=route_perf115::take_painted380();
    let ms=now.duration_since(s.prev).as_secs_f64()*1000.; s.prev=now;
    if paint!=0 {s.painted+=1;s.actor+=u32::from(paint==2);}
    if s.issued {s.gt50+=u32::from(ms>50.);s.gt100+=u32::from(ms>100.);s.max=s.max.max(ms);}
    if !s.done && s.boot.elapsed().as_secs()>(if preview_door380()||postwarm_door382(){300}else{75}) {
        eprintln!("DOOR380 FAIL watchdog step={} painted={} actor={}",s.next,s.painted,s.actor);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);s.done=true;
    }
    if !s.done && (preview_door380() || postwarm_door382() || s.boot.elapsed().as_secs_f32()>=3.) && s.painted>=8 && s.next<8{
        let step=s.next;
        // Independent exact-order opt-in; normal passive probe never sees the QA selector.
        let prewarm381=if postwarm_door382(){true}else if preview_door380(){
            std::env::var("OPENANI_PERF_DOOR_PREWARM381").as_deref()==Ok("1")
                && std::env::var_os("OPENANI_QA_DOOR_PREWARM381").is_none()
        }else{
            std::env::var("OPENANI_QA_DOOR_PREWARM381").as_deref()==Ok("1")
                && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var("OPENANI_QA_DOOR_FREEZE380").as_deref()==Ok("1")
                && std::env::var_os("OPENANI_PERF_DOOR_PREWARM381").is_none()
        };
        let (door,open)=if prewarm381{[(0,true),(1,true),(0,false),(1,false)][step%4]}else{(step/4,step%2==0)};
        if !s.issued {
            // One eye per door; find the same validated station for both directions.
            let eyes=if door==0{[vec3(0.15,1.58,3.92),vec3(0.30,1.58,3.75),vec3(0.10,1.58,4.07)]}
                    else{[vec3(3.15,1.58,5.36),vec3(3.16,1.58,5.58),vec3(3.28,1.58,5.28)]};
            let range=room.settings.reach_m;
            if let Some((eye,ray))=eyes.into_iter().find_map(|eye|{
                let ray=(room.home.handle(door,eye)-eye).try_normalize()?;
                (room.aim_along(eye,ray,false,range).0==Some(Object::Door(door))).then_some((eye,ray))
            }){
                s.eye=eye;s.heading=ray;room.eye=eye;room.yaw=(-ray.x).atan2(-ray.z);room.pitch=ray.y.asin();
                let action=if open{Action::Open}else{Action::Close};
                if room.available(Object::Door(door)).contains(&action){
                    let at=Instant::now();
                    room.act(Object::Door(door),actions::Step::plain(action),room.settings.gesture);
                    eprintln!("DOOR380 issue step={step} door={door} open={open} slide={:.4} act_ms={:.3} eye={:?}",room.home.slide[door],at.elapsed().as_secs_f64()*1000.,eye);
                    s.issued=true;s.phase=now;s.painted=0;s.actor=0;s.max=0.;s.gt50=0;s.gt100=0;
                } else {
                    eprintln!("DOOR380 FAIL unavailable step={step} door={door} open={open}");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);s.done=true;
                }
            } else {
                eprintln!("DOOR380 FAIL aim step={step} door={door}");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);s.done=true;
            }
        }else{
            let slide=room.home.slide[door];
            let at_end=room.home.open[door]==open && if open {slide>0.95}else{slide<0.05};
            let elapsed=now.duration_since(s.phase).as_secs_f64();
            if at_end && elapsed>1. && s.painted>=8 {
                eprintln!("DOOR380 settled step={step} door={door} open={open} slide={slide:.4} painted={} actor={} over50={} over100={} max_ms={:.3} seconds={elapsed:.3}",s.painted,s.actor,s.gt50,s.gt100,s.max);
                s.next+=1;s.issued=false;
                if postwarm_door382(){
                    eprintln!("POSTREADY_DOOR382 actual step={step} phase={} actor_frames={} painted={} state={}{}",if step<4{"first"}else{"repeat"},s.actor,s.painted,u8::from(room.home.open[0]),u8::from(room.home.open[1]));
                }else if prewarm381{
                    eprintln!("DOOR_PREWARM381 actual step={step} phase={} actor_frames={} painted={} state={}{} normal_preview={}",if step<4{"warm"}else{"repeat"},s.actor,s.painted,u8::from(room.home.open[0]),u8::from(room.home.open[1]),preview_door380());
                    if s.next==4{eprintln!("DOOR_PREWARM381 warm_sequence_complete=true same_context=true actual_actuated=true (not app-ready)");}
                }
                if s.next==8 {eprintln!("DOOR380 DONE completed=8 stationary=1");ctx.send_viewport_cmd(egui::ViewportCommand::Close);s.done=true;}
            } else if elapsed>8. {
                eprintln!("DOOR380 FAIL not_settled step={step} door={door} slide={slide:.4} painted={}",s.painted);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);s.done=true;
            }
        }
    }
    room.eye=s.eye;
    ctx.request_repaint();
    let vp=Mat4::perspective_rh_gl(65.89f32.to_radians(),aspect,0.035,96.)*Mat4::look_to_rh(s.eye,s.heading,Vec3::Y);
    (s.eye,vp)
}

#[cfg(feature = "room-dev")]
fn walk_qa(ctx: &egui::Context, aspect: f32, room: &mut Room, dt: f32) -> Option<(Vec3, Mat4)> {
    if render::timing486_mode()!=0 && room.renderer.static_warm382_done(){return dynamic418::timing486_probe(ctx,aspect,room);}
    if render::scripted484_enabled() && room.renderer.static_warm382_done(){return dynamic418::scripted484_probe(ctx,aspect,room,dt);}
    if dynamic418::enabled() && room.renderer.static_warm382_done(){return dynamic418::probe(ctx,aspect,room,dt);}
    if postwarm_door382() && room.renderer.static_warm382_done(){return Some(door_freeze380(ctx,aspect,room));}
    if preview_door380(){return Some(door_freeze380(ctx,aspect,room));}
    if std::env::var("OPENANI_QA_DOOR_FREEZE380").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some(){
        return Some(door_freeze380(ctx,aspect,room));
    }
    if let (Some(out),Ok(mode))=(std::env::var_os("OPENANI_VISUAL_QA_OUT"),std::env::var("OPENANI_QA_BATH_WALK2")){
        return Some(bath_walk2::view(ctx,aspect,room,dt,std::path::Path::new(&out),&mode));
    }
    if let (Some(out),Ok(mode))=(std::env::var_os("OPENANI_VISUAL_QA_OUT"),std::env::var("OPENANI_FLOW152")){
        flow152(ctx,room,std::path::Path::new(&out),mode=="sleep");
        return None;
    }
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_ACCEPT_ANIM").is_some(){return Some(accept_phone_anim::view(ctx,aspect,room));}
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_ROUTE115").is_some() {
        return Some(route_perf115::view(ctx,aspect,room,dt));
    }
    use std::{sync::{Mutex, OnceLock}, time::{Duration, Instant}};
    const SHOTS: &[(&str,[f32;3],[f32;3])] = &[
        ("01-seat-front-low",[2.34,0.66,7.45],[0.95,0.44,7.45]),
        ("02-back-near-underside",[-0.35,0.82,5.45],[0.23,0.53,5.92]),
        ("03-back-far-underside",[-0.32,0.83,9.43],[0.22,0.55,8.98]),
        ("04-arm-near-top",[0.76,1.67,5.38],[0.95,0.66,5.91]),
        ("05-arm-far-top",[0.73,1.66,9.41],[0.92,0.67,8.98]),
        ("06-back-upper",[0.02,1.54,8.85],[0.53,0.72,7.72]),
        ("07-media-low",[2.28,0.74,7.45],[3.53,0.45,7.45]),
        ("08-media-end",[2.83,0.56,5.69],[3.46,0.26,6.60]),
        ("09-rug-binding",[2.90,0.66,9.03],[2.63,0.06,8.73]),
        ("10-atelier-detail",[-1.60,1.38,8.37],[-2.53,0.94,9.39]),
        ("11-window-close",[1.23,2.32,8.72],[1.23,2.72,9.55]),
        ("12-living-overview",[3.12,1.58,4.91],[0.81,0.86,7.55]),
        ("13-ceiling-pendant",[2.92,1.81,7.13],[1.25,2.70,7.35]),
        ("14-living-walls",[-2.31,1.75,7.62],[-3.92,2.90,9.70]),
        ("15-doortrim",[-0.03,1.62,4.10],[0.0,2.15,3.0]),
        ("16-atelier-ledge",[-3.56,1.43,8.77],[-3.29,0.94,9.61]),
        ("17-seat-piping",[1.97,1.53,7.45],[1.34,0.46,7.45]),
    ];
    let custom_shots = std::env::var("OPENANI_SOFA_CAMERA").ok().map(|value| {
        value.split(';').enumerate().map(|(i,s)| {
            let v: Vec<f32> = s.split(',').map(|x| x.parse().expect("QA camera number")).collect();
            let label = ["01-user-corner","02-side-rake","03-rear-rake","04-opposite-corner","05-resume-a","06-resume-b"][i];
            (label,[v[0],v[1],v[2]],[v[3],v[4],v[5]])
        }).collect::<Vec<_>>()
    });
    let shots = custom_shots.as_deref().unwrap_or(SHOTS);
    #[derive(Clone)]
    struct Run { index:usize, at:Instant, pending:bool, path:Vec<Vec3>, ready:bool,
        stable_at:Option<Instant>, first_ready352:Option<Instant>, capture_deadline:Option<Instant>, rejected:u8 }
    static RUN:OnceLock<Mutex<Run>>=OnceLock::new();
    let out=std::env::var_os("OPENANI_VISUAL_QA_OUT").map(std::path::PathBuf::from)?;
    if std::env::var_os("OPENANI_QA_NOTICE116_NARROW").is_some(){
        static NARROW_NOTICE:OnceLock<()>=OnceLock::new();
        NARROW_NOTICE.get_or_init(||{
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(570.,630.)));
            ctx.set_zoom_factor(1.35);
            room.hint_scale112=135;
            room.hint_alpha112=65;
        });
    }
    if std::env::var_os("OPENANI_QA_PROFILE114").is_some(){
        static THEME_PROFILES:OnceLock<()>=OnceLock::new();
        THEME_PROFILES.get_or_init(||{
            assert_eq!(Room::default().hint_theme113,1);
            crate::profile::verify_hint_theme114();
            eprintln!("PROFILE114_OK new Room and profile Mint; absent theme, 0/1/2 and invalid values round-trip");
        });
    }
    if std::env::var_os("OPENANI_QA_DESK_RIG141").is_some(){
        static DESK:OnceLock<()>=OnceLock::new();
        DESK.get_or_init(||{
            room.set_desk_rig141([[0.073,9.],[0.024,-9.]]);
            room.displays.set_role(0,3);
            room.displays.set_role(1,1);
            room.displays.brightness=[0.7,1.];
            for i in 0..2{
                let c=vec3(control::center_x(i),1.2295,-2.596);
                let rig=room.desk_matrix141(i,1.);
                let moved=rig.transform_point3(c);
                let eye=rig.transform_point3(c+Vec3::Z*0.65);
                let ray=(moved-eye).normalize();
                assert!(room.aim_along(eye,ray,false,1.).0==Some(Object::Monitor(i)));
                assert!((rig.inverse().transform_point3(moved)-c).length()<0.0001);
            }
            eprintln!("DESKRIG141_OK both tilted screens acquired by their actual transformed ray");
        });
    }
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_BOOK_CHECK204").is_some(){bath_book204::verify(&out);}
    if std::env::var_os("OPENANI_QA_BATH_BOOK204").is_some() && room.bridge_clear239() {
        room.bath_bridge203=true;room.book_204=bath_book204::Site::Bridge;
    }
    if std::env::var_os("OPENANI_QA_BATH_BRIDGE_CHECK203").is_some(){bath_bridge203::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_FINAL49").is_some(){bath_final49_qa::verify(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_FRONT248").is_some(){bath_walk2::verify_front248(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_CROSS239").is_some(){
        bath_bridge203::verify_screen239(&out);
        bath::verify_cloth239(&out);
        bathhandset205::verify_screen_handset240(&out);
    }
    if std::env::var_os("OPENANI_QA_BATH_BRIDGE203").is_some() && room.bridge_clear239(){room.bath_bridge203=true;}
    if std::env::var_os("OPENANI_QA_BATH_ACCESS_CHECK192").is_some(){bath_access192::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_SCREEN2_CHECK").is_some(){bathscreen2::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_DAILY_203").is_some(){bathdaily203::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_ERGO229").is_some(){bathdaily203::ergonomics229(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_MAKEUP_205").is_some()
        || std::env::var_os("OPENANI_QA_BATH_NO_MINI269").is_some(){bathmakeup205::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_SERVICE_CHECK229").is_some(){bathservice229::verify(&out);}
    if std::env::var_os("OPENANI_QA_SERVICE_OPEN229").is_some(){room.bath_service229.visual();}
    if std::env::var_os("OPENANI_QA_BATH_KIT_204").is_some(){bathkit204::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_LINER_204").is_some(){bathliner204::native_check(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_FINAL49_RITUAL").is_some(){bath_book204::verify_bath_final49_ritual(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_FINAL49_CONTROLS").is_some(){drag109::verify_bath_final49(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_AIR_CHECK203").is_some(){bathair203::native_check203(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_WARMER222").is_some(){bath_warmer222::native_check222(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_PRIVACY204").is_some(){
        static PRIVACY204:OnceLock<()> = OnceLock::new();
        PRIVACY204.get_or_init(||{
            let mut r=Room::default();r.has_resident=false;
            let door=Object::Door(1);let at=vec3(4.053,0.886,5.002);
            let look=|r:&mut Room,eye:Vec3|{
                r.eye=eye;let d=(at-eye).normalize();r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
            };
            let inside=vec3(4.58,1.42,5.004);let outside=vec3(3.28,1.42,5.004);
            look(&mut r,inside);
            assert!(r.target()==Some(door) && r.bath_latch203(),"inside latch aim");
            assert!(r.available(door).contains(&Action::On),"inside lock action");
            r.act(door,actions::Step::plain(Action::On),r.settings.gesture);
            assert!(r.home.privacy203.locked);
            look(&mut r,outside);
            assert!(!r.bath_latch203() && !r.available(door).contains(&Action::Off),"outside cannot unlock");
            r.set_door(1,true);
            assert!(!r.home.open[1],"outside opening must be blocked");
            let before=vec3(3.61,0.,5.46);let goal=vec3(4.62,0.,5.46);
            assert!(r.wait_for_door(before,goal) && r.home.privacy203.arm()>0.80,"real path waits and arms knock");
            let mut cues=0;
            for _ in 0..80{cues+=usize::from(r.home.privacy203.tick_arm(0.016));}
            assert_eq!(cues,1);
            assert!(r.wait_for_door(before,goal) && r.home.privacy203.arm()==0.,"still waits without a repeat");
            assert!(r.home.privacy203.pending226());
            assert!(r.home.privacy203.reply226(true),"wait can extend a real knock");
            for _ in 0..150{r.home.privacy203.tick_arm(0.1);}
            assert!(r.home.privacy203.pending226());
            assert!(r.home.privacy203.reply226(false) && r.home.privacy203.expired226());
            assert!(!r.home.privacy203.reply226(true),"dismissed knock does not reopen");
            look(&mut r,inside);
            assert!(r.available(door).contains(&Action::Off));
            assert!(r.available(door).contains(&Action::Open));
            r.act(door,actions::Step::plain(Action::Open),r.settings.gesture);
            assert!(!r.home.privacy203.locked && r.home.open[1],"single inside action unlocks and opens");
            std::fs::write(out.join("bath-privacy204.txt"),"PASS inside ray lock/unlock, outside unlock and open rejected, one companion knock per locked cycle.").expect("bath privacy log");
        });
    }
    if let Ok(x)=std::env::var("OPENANI_QA_SHOWER"){room.water.shower=x=="1";room.water.shower_flow=if room.water.shower{1.}else{0.};}
    if std::env::var_os("OPENANI_QA_BATH_FLOW203").is_some(){bath_flow203::verify203(&out);}
    if std::env::var_os("OPENANI_QA_TOWEL_ROUTE204").is_some(){bath_towel204::probe_routes204(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_LAUNDRY225").is_some(){bath_towel204::native_laundry225(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_TOWEL_CANCEL223").is_some(){bath_towel204::verify_cancel223(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_HAND208").is_some(){bath::hand_water_probe208(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_PATH206").is_some() {
        static BATH_PATH206:OnceLock<()> = OnceLock::new();
        BATH_PATH206.get_or_init(||{
            use std::collections::VecDeque;
            let mut r=Room::default();
            r.has_resident=false;r.home.open[1]=true;r.home.slide[1]=1.;
            r.bath_access192.visual("drawers");
            let pos=|x:i32,z:i32|vec3(3.25+0.03*x as f32,1.58,4.945+0.03*z as f32);
            let mut reached=[[false;41];83];
            let mut q=VecDeque::from([(1_i32,25_i32)]);
            reached[1][25]=true;
            let (mut vanity,mut rim)=(false,false);
            let mut tested=0;
            while let Some((x,z))=q.pop_front(){
                let at=pos(x,z);
                vanity|=(4.67..5.16).contains(&at.x)&&(5.73..5.90).contains(&at.z);
                rim|=(5.29..5.38).contains(&at.x)&&(5.65..5.88).contains(&at.z);
                for (dx,dz) in [(-1,0),(1,0),(0,-1),(0,1)]{
                    let nx=x+dx;let nz=z+dz;
                    if !(0..83).contains(&nx)||!(0..41).contains(&nz)||reached[nx as usize][nz as usize]{continue;}
                    r.eye=at;let n=pos(nx,nz);
                    tested+=1;
                    if !r.walkable(at.lerp(n,0.5))||!r.walkable(n){continue;}
                    reached[nx as usize][nz as usize]=true;q.push_back((nx,nz));
                }
            }
            assert!(vanity&&rim,"actual player collider cannot reach vanity={vanity} rim={rim} with both drawers open");
            std::fs::write(out.join("bath-path206.txt"),format!("PASS: live player collision, both drawers open; hall to sink and bathtub rim via 30mm adjacent movement samples; {tested} checked edges.")).expect("bath path report");
        });
    }
    if std::env::var_os("OPENANI_QA_BATH_FIXTURES49").is_some(){bath_access192::verify_basin_wc49(&out);}
    if std::env::var_os("OPENANI_QA_WC254").is_some(){toilet202::verify254(&out);}
    if std::env::var_os("OPENANI_QA_TOILET202").is_some(){toilet202::verify(&out);}
    if std::env::var_os("OPENANI_QA_TOILET192").is_some(){
        static TOILET192:OnceLock<()>=OnceLock::new();
        TOILET192.get_or_init(||{
            let mut r=Room::default();
            let fixture=Object::Toilet;
            let look=|r:&mut Room, eye:Vec3, at:Vec3|{
                r.eye=eye;
                let d=(at-eye).normalize();
                r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
            };
            look(&mut r,vec3(5.17,1.58,5.65),Room::TOILET_FLUSH192);
            assert!(r.target()==Some(fixture));
            assert!(r.aiming_toilet_flush192() && r.toilet_flush_access192());
            assert!(r.available(fixture).contains(&Action::Sit) && r.available(fixture).contains(&Action::On));
            let ceiling=r.ceiling; let before_lights=r.home.lights; r.lamp=true;
            r.act(fixture,actions::Step::plain(Action::On),r.settings.gesture);
            assert!(r.motion.as_ref().is_some_and(|m|m.action==Action::On && m.object==fixture));
            for _ in 0..56{r.tick(0.016);}
            assert!(r.motion.is_none() && r.lamp && r.ceiling==ceiling && r.home.lights==before_lights && r.seat.is_none());
            r.act(fixture,actions::Step::plain(Action::Sit),r.settings.gesture);
            for _ in 0..85{r.tick(0.016);}
            assert!(r.seat==Some(fixture) && !r.available(fixture).contains(&Action::On));
            r.act(fixture,actions::Step::plain(Action::Stand),r.settings.gesture);
            for _ in 0..78{r.tick(0.016);}
            assert!(r.seat.is_none());
            let mut door=Room::default();
            let fixture=Object::Door(1);
            for opened in [false,true]{
                door.home.open[1]=opened;
                door.home.slide[1]=if opened {1.} else {0.};
                for x in [3.35,4.60]{
                    let h=door.home.handle(1,vec3(x,1.58,5.));
                    look(&mut door,vec3(x,1.58,h.z),h);
                    assert!(door.target()==Some(fixture));
                    assert!(door.available(fixture).contains(&if opened{Action::Close}else{Action::Open}));
                }
            }
            door.eye=vec3(4.,1.58,5.42);
            assert!(!door.doorway_clear109(1));
            door.set_door(1,false);
            assert!(door.home.open[1]);
            std::fs::write(out.join("bath-toilet192-action.txt"),"Current Room flush ray, motion and Sit/Rise, both bath door faces open/closed and blocked closing check passed.\n").expect("toilet and door QA report");
        });
    }
    static SHOWER_CHECK:OnceLock<()> = OnceLock::new();
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_SHOWER_INSIDE202").is_some(){bath::verify_shower_inside202(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_WATER_CONTROLS203").is_some(){bath::verify_mix203(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_TUB254").is_some(){bath::verify_tub254(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BOOK258").is_some(){bath_book204::verify_book258(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_TUB258").is_some(){bath::verify_tub258(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_DOSE258").is_some(){bath::verify_dose258(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_COMFORT2").is_some(){bath::verify_comfort2(&out);bath::verify_thermo232(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_HANDSET205").is_some(){bathhandset205::verify_native205(&out);}
    if std::env::var_os("OPENANI_QA_BATH_MIXER254").is_some(){bath_mixer254::verify(&out);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_FOCUS265").is_some(){bath_focus265::verify(&out);}
    if std::env::var_os("OPENANI_QA_SHOWER_ACTION").is_some(){
        SHOWER_CHECK.get_or_init(||{
            let mut r=Room::default();
            r.eye=vec3(5.305,1.58,5.239);
            let ray=(bath::SHOWER_CONTROL-r.eye).normalize();
            r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
            assert!(r.target()==Some(Object::Shower));
            let old=r.water_pose();
            for (action,on) in [(Action::On,true),(Action::Off,false)] {
                assert!(r.available(Object::Shower).contains(&action));
                r.act(Object::Shower,actions::Step::plain(action),r.settings.gesture);
                let mut last=r.water.shower_flow;
                for _ in 0..115 {r.tick(0.016);let x=r.water.shower_flow;
                    assert!((0.0..=1.0).contains(&x) && if on{x>=last}else{x<=last});
                    last=x;}
                assert!(r.water.shower==on && r.water.shower_flow==if on{1.}else{0.});
                assert!(!r.water.filling && r.water_pose()==old && !r.lamp);
            }
            std::fs::write(out.join("shower-action.txt"),"Shower diverter aim hit, actual On/Off and monotonic spray ramp; bath level/fill/lamp unchanged.\n").expect("shower action report");
        });
    }

    if std::env::var_os("OPENANI_QA_PLACEMENT95").is_some(){
        static PLACE95:OnceLock<()>=OnceLock::new();
        PLACE95.get_or_init(||std::fs::write(out.join("placement95-action.txt"),free_placement::verify())
            .expect("free placement report"));
    }
    if std::env::var_os("OPENANI_QA_APPLIANCE89").is_some(){
        static SMALL89:OnceLock<()>=OnceLock::new();
        SMALL89.get_or_init(||{
            std::fs::write(out.join("appliance89-action.txt"),appliances::verify()).expect("Appliance89 report");
        });
    }
    if std::env::var_os("OPENANI_QA_MICROWAVE87").is_some(){
        static MICRO87:OnceLock<()>=OnceLock::new();
        MICRO87.get_or_init(||{
            std::fs::write(out.join("microwave87-action.txt"),microwave::verify()).expect("Kitchen87 microwave report");
        });
    }
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_COUNTER182").is_some(){
        static CHECK_COUNTER182:OnceLock<()>=OnceLock::new();
        CHECK_COUNTER182.get_or_init(||prep101::verify_swap182());
    }
    if std::env::var_os("OPENANI_QA_FRIDGE86").is_some(){
        static CHECK86:OnceLock<()>=OnceLock::new();
        CHECK86.get_or_init(||{
            std::fs::write(out.join("fridge86-layout.txt"),kitchen::verify_layout86())
                .expect("Kitchen86 layout report");
        });
    }
    if std::env::var_os("OPENANI_QA_FRIDGE_NOTE").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(||{
            let mut r=Room::default();
            for f in [0.,0.50] {
                r.kitchen.doors[1]=f;
                for i in 0..3 {
                    let p=fridge_note::point(i,f);
                    let n=fridge_note::normal(f);
                    r.eye=vec3(-2.18,1.58,3.65); assert!(r.walkable(r.eye),"fridge note QA eye is not standing-clear");
                    let ray=(p-r.eye).normalize();
                    r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
                    let obj=Object::FridgeNote(i);
                    assert!(r.aim(true).0==Some(obj),"note row not aimed: {i} at {f}");
                    let initial=r.kitchen.shopping_note;
                    for goal in [initial^(1<<i),initial] {
                        r.act(obj,actions::Step::plain(Action::Inspect),r.settings.gesture);
                        assert!(r.kitchen.shopping_note==goal && r.motion.is_none());
                    }
                    assert!(fridge_note::hit(p-n*0.60,n,f).is_none());
                }
            }
            std::fs::write(out.join("fridge-note-actions.txt"),"Three real note ray targets and both toggles checked on closed and half-open door; back side rejected.\n").expect("fridge note report");
        });
    }

    if std::env::var_os("OPENANI_QA_LAYOUT184").is_some(){
        static LAYOUT184:OnceLock<()> = OnceLock::new();
        LAYOUT184.get_or_init(dining::verify_layout184);
    }
    if std::env::var_os("OPENANI_QA_BATH_DOOR_SWEEP200").is_some() {
        static BATH_DOOR200:OnceLock<()>=OnceLock::new();
        BATH_DOOR200.get_or_init(||std::fs::write(out.join("bath-door-sweep200.txt"),home::verify_bathdoor200())
            .expect("bath door sweep report"));
    }
    if std::env::var_os("OPENANI_QA_BATH_REPEAT196").is_some() {
        static BATH196:OnceLock<()>=OnceLock::new();
        BATH196.get_or_init(||std::fs::write(out.join("bath-repeat196.txt"),drag109::verify_bath_repeat196())
            .expect("bath repeat report"));
    }
    if std::env::var_os("OPENANI_QA_LMB181").is_some(){
        static LMB181:OnceLock<()> = OnceLock::new();
        LMB181.get_or_init(||{
            let report=drag109::verify181();
            std::fs::write(out.join("lmb181-matrix.txt"),report).expect("LMB181 regression report");
        });
    }

    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_KITCHEN_CORRIDOR264").is_some(){drag109::verify_kitchen_corridor264(&out);}
    if std::env::var_os("OPENANI_QA_CABINETS").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(||{
            let mut r=Room::default();
            for (i,z) in [5.825,5.180,5.389,7.935,7.971].into_iter().enumerate() {
                let obj=Object::KitchenCabinet(i);
                r.eye=vec3(-2.46,1.58,z);
                let previous=r.kitchen.cabinets.position;
                for (a,goal) in [(Action::Open,1.),(Action::Close,0.)]{
                    let point=r.kitchen.cabinets.grip(i);
                    let v=(point-r.eye).normalize();
                    r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
                    assert!(r.aim(true).0==Some(obj),"cabinet handle not aimed: {i}");
                    assert!(r.available(obj).contains(&a),"cabinet action unavailable: {i}");
                    r.act(obj,actions::Step::plain(a),r.settings.gesture);
                    assert!(r.motion.is_some(),"cabinet motion did not start: {i}");
                    for _ in 0..96{r.tick(0.016);}
                    assert!(r.motion.is_none());
                    assert!((r.kitchen.cabinets.position[i]-goal).abs()<0.002,"cabinet incomplete: {i}");
                    for j in 0..kitchen_cabinets::COUNT {
                        if i!=j { assert!(r.kitchen.cabinets.position[j]==previous[j]); }
                    }
                }
            }
            for i in 0..kitchen_cabinets::COUNT {
                r.eye=r.kitchen.cabinets.grip(i)+vec3(0.05,0.8,0.);
                assert!(!r.cabinet_can_move(i,1.),"cabinet should block near occupant: {i}");
            }
            std::fs::write(out.join("cabinet-actions.txt"),"Five kitchen doors: real aim/Open/Close, independent state and close-range blocker passed.\n").expect("cabinet QA report");
        });
    }

    if std::env::var_os("OPENANI_QA_GUEST126").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(prep101::verify_guest126);
    }
    if std::env::var_os("OPENANI_QA_FLOW125").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(prep101::verify_flow125);
    }
    if std::env::var_os("OPENANI_QA_COOK_CURSOR181").is_some(){
        static CURSOR181:OnceLock<()> = OnceLock::new();
        CURSOR181.get_or_init(prep101::verify_cooking_cursor181);
    }
    if std::env::var_os("OPENANI_QA_MEDIA179").is_some(){
        static MEDIA179:OnceLock<()> = OnceLock::new();
        MEDIA179.get_or_init(qa118_digital::verify_media179);
    }
    if std::env::var_os("OPENANI_QA_FOOD178").is_some(){
        static FOOD178:OnceLock<()> = OnceLock::new();
        FOOD178.get_or_init(prep101::verify_food178);
    }
    if std::env::var_os("OPENANI_QA_COOK123").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(qa123_cook::verify);
    }
    if std::env::var_os("OPENANI_QA_RECIPE122").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(snacks::verify122);
    }
    if std::env::var_os("OPENANI_QA_KITCHEN").is_some(){
        static TEST:OnceLock<()> = OnceLock::new();
        TEST.get_or_init(||{
            use Action::*;
            use Object::*;
            std::fs::write(out.join("kitchen-profile.txt"),kitchen::qa_settings())
                .expect("kitchen profile QA report");
            let mut r=Room::default();
            fn run(r:&mut Room,obj:Object,action:Action){
                assert!(r.available(obj).contains(&action),"kitchen action unavailable");
                r.act(obj,actions::Step::plain(action),r.settings.gesture);
                assert!(r.motion.is_some(),"kitchen motion did not start");
                for _ in 0..120{r.tick(0.016);}
                assert!(r.motion.is_none());
            }
            fn aim(r:&mut Room,point:Vec3,obj:Object){
                let v=(point-r.eye).normalize();r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
                let code=|o:Option<Object>|match o {Some(Fridge(i))=>format!("fridge {i}"),Some(Station(i))=>format!("station {i}"),Some(Tea(i))=>format!("tea {i}"),Some(FridgeFood)=>"food".into(),Some(Stove)=>"hob".into(),Some(Solid)=>"solid".into(),Some(Kitchen)=>"counter".into(),None=>"none".into(),_=>"other".into()};
                assert!(r.target()==Some(obj),"kitchen reticle: expected {}, got {}, raw aim {}",code(Some(obj)),code(r.target()),code(r.aim(true).0));
            }
            // True station path: neither dirty nor clean counts are changed
            // at the moment of pressing E. Each rinse settles exactly once.
            let mut sink=Room::default();
            sink.eye=vec3(-2.66,1.58,5.615);
            let station=Station(galley::SINK);
            let sink_point=sink.kitchen.galley.point(galley::SINK);
            aim(&mut sink,sink_point,station);
            sink.kitchen.galley.dirty=2;
            sink.act(station,actions::Step::plain(Inspect),sink.settings.gesture);
            for _ in 0..45{sink.tick(0.016);}
            assert_eq!(sink.kitchen.galley.sink_job,galley::SinkJob::Plate);
            assert_eq!(sink.kitchen.galley.dirty,2);
            assert_eq!(sink.kitchen.galley.drying,0);
            assert!(sink.kitchen.galley.wash_plate_grip().is_some_and(|p|p.is_finite()));
            assert!(!sink.available(station).contains(&Inspect));
            for _ in 45..125{sink.tick(0.016);}
            assert_eq!(sink.kitchen.galley.dirty,1);
            assert_eq!(sink.kitchen.galley.drying,1);
            assert_eq!(sink.kitchen.galley.wash,0.);
            run(&mut sink,station,Inspect);
            assert_eq!(sink.kitchen.galley.dirty,0);
            assert_eq!(sink.kitchen.galley.drying,2);
            run(&mut sink,station,Inspect); // plain faucet rinse
            assert_eq!(sink.kitchen.galley.drying,2);
            sink.kitchen.phase=kitchen::Phase::Carried;
            sink.act(station,actions::Step::plain(Inspect),sink.settings.gesture);
            for _ in 0..45{sink.tick(0.016);}
            assert!(!sink.kitchen.galley.clean && sink.kitchen.galley.wash>0.);
            for _ in 45..125{sink.tick(0.016);}
            assert!(sink.kitchen.galley.clean && sink.kitchen.carrying());
            assert_eq!(sink.kitchen.galley.drying,2);
            std::fs::write(out.join("sink96-actions.txt"),"True aim, two voluntary plate rinses, completion-only wash, clean rack preservation, plain faucet rinse, and separate carry-produce rinse passed.\n").expect("sink QA report");
            fridge_stock::qa_cycle(&out);
            r.eye=kitchen::ROOM_FRIDGE_PROBE;
            for i in 0..2 {
                let obj=Fridge(i);
                let p=r.kitchen.grip(i);aim(&mut r,p,obj);run(&mut r,obj,Open);assert!(r.kitchen.doors[i]>0.999);
                run(&mut r,obj,Close);assert!(r.kitchen.doors[i]<0.001);
            }
            run(&mut r,Fridge(1),Open);
            aim(&mut r,kitchen::PRODUCE,FridgeFood);run(&mut r,FridgeFood,Inspect);assert_eq!(r.kitchen.phase,kitchen::Phase::Carried);run(&mut r,FridgeFood,Inspect);assert_eq!(r.kitchen.phase,kitchen::Phase::Empty);run(&mut r,FridgeFood,Inspect);assert_eq!(r.kitchen.phase,kitchen::Phase::Carried);
            run(&mut r,Fridge(1),Close);
            r.eye=vec3(-2.69,1.58,7.447);
            for pass in 0..2 {
            if pass==0{
                r.eye=vec3(-2.66,1.58,5.615);
                aim(&mut r,vec3(-3.55,0.99,5.615),Station(5));run(&mut r,Station(5),Inspect);assert!(r.kitchen.galley.clean);
                r.eye=vec3(-2.72,1.58,6.58);
                aim(&mut r,kitchen::BOARD,Prep);run(&mut r,Prep,Inspect);
                for cut in 1..=kitchen::CUTS{
                    aim(&mut r,kitchen::BOARD,Prep);
                    r.act(Prep,actions::Step::plain(Inspect),r.settings.gesture);
                    assert!(!r.kitchen.chop());
                    for _ in 0..30{r.tick(0.016);}
                    assert_eq!(r.kitchen.cuts,cut);
                }
                run(&mut r,Prep,Inspect);assert!(r.kitchen.carrying());
            }
            r.eye=vec3(-2.69,1.58,7.447);
            aim(&mut r,kitchen::CONTROL,Stove);run(&mut r,Stove,Inspect);assert_eq!(r.kitchen.phase,kitchen::Phase::Loaded);
            run(&mut r,Stove,On);assert!(r.kitchen.powered);
            run(&mut r,Stove,Off);assert!(!r.kitchen.powered);
            run(&mut r,Stove,On);
            for _ in 0..950{r.tick(0.016);}
            assert_eq!(r.kitchen.phase,kitchen::Phase::Ready);assert!(!r.kitchen.powered);
            run(&mut r,Stove,Inspect);assert_eq!(r.kitchen.phase,kitchen::Phase::Served);
            r.eye=vec3(-2.68,1.58,7.9);
            if pass==1{run(&mut r,Soup,On);assert_eq!(r.kitchen.galley.meal,1);run(&mut r,Station(7),Inspect);}
            else{for _ in 0..3{aim(&mut r,kitchen::BOWL,Soup);run(&mut r,Soup,Inspect);}}
            assert_eq!(r.kitchen.phase,kitchen::Phase::Empty);
            if pass==0{r.eye=kitchen::ROOM_FRIDGE_PROBE;run(&mut r,Fridge(1),Open);run(&mut r,FridgeFood,Inspect);run(&mut r,Fridge(1),Close);}
            }
            let mut helper=Room::default();
            helper.kitchen.phase=kitchen::Phase::Loaded;
            helper.has_resident=true;helper.can_serve=true;
            helper.ask_broth().expect("help request");
            assert!(helper.kitchen.galley.help && helper.pour_target().distance(kitchen::POT)<0.05);
            helper.cancel_service();
            assert!(!helper.kitchen.galley.help && !helper.kitchen.powered);
            helper.ask_broth().expect("second request");
            helper.qa_broth();
            // Optional physical dinner: the same soup stays in one dish,
            // with a reversible return and precisely one dirty dish on eating.
            let mut dinner=Room::default();
            dinner.kitchen.phase=kitchen::Phase::Served;
            dinner.eye=vec3(-2.68,1.58,7.9);
            aim(&mut dinner,kitchen::BOWL,Soup);
            run(&mut dinner,Soup,TakeMeal);
            assert_eq!(dinner.kitchen.galley.held_meal,Some(dinner::Meal::Soup));
            let pose=dinner.dinner_pose().expect("player-held soup pose");
            assert!(pose.matrix.transform_point3(kitchen::BOWL).distance(pose.at)<0.001);
            assert!(dinner.busy_hand() && dinner.available(Phone).is_empty(),"meal hand exclusivity");
            aim(&mut dinner,kitchen::BOWL,Soup);
            run(&mut dinner,Soup,PutMeal);
            assert!(!dinner.meal_hands_busy() && dinner.kitchen.phase==kitchen::Phase::Served);
            assert_eq!(dinner.kitchen.galley.dirty,0);

            dinner.kitchen.galley.meal=3;
            run(&mut dinner,Soup,TakeMeal);
            assert!(dinner.available(Station(galley::TABLE)).is_empty(),"cannot overwrite existing pizza");
            run(&mut dinner,Soup,PutMeal);
            assert_eq!(dinner.kitchen.galley.meal,3);
            dinner.kitchen.galley.meal=0;

            run(&mut dinner,Soup,TakeMeal);
            dinner.eye=vec3(-2.55,1.58,6.41);
            aim(&mut dinner,galley::DISH,Station(galley::TABLE));
            run(&mut dinner,Station(galley::TABLE),PutMeal);
            assert_eq!(dinner.kitchen.galley.meal,1);
            assert!(!dinner.meal_hands_busy());
            run(&mut dinner,Station(galley::TABLE),TakeMeal);
            assert_eq!(dinner.kitchen.galley.meal,0);
            assert_eq!(dinner.kitchen.galley.held_meal,Some(dinner::Meal::Soup));
            run(&mut dinner,Station(galley::TABLE),PutMeal);
            run(&mut dinner,Station(galley::TABLE),Inspect);
            assert_eq!(dinner.kitchen.phase,kitchen::Phase::Empty);
            assert_eq!(dinner.kitchen.galley.dirty,1);
            dinner.eye=vec3(-2.66,1.58,5.615);
            aim(&mut dinner,vec3(-3.55,0.99,5.615),Station(galley::SINK));
            run(&mut dinner,Station(galley::SINK),Inspect);
            assert_eq!(dinner.kitchen.galley.dirty,0);

            dinner.kitchen.fry.plated=true;
            dinner.eye=vec3(-2.72,1.58,6.2);
            aim(&mut dinner,kitchen::PLATE,Plate);
            run(&mut dinner,Plate,TakeMeal);
            assert_eq!(dinner.kitchen.galley.held_meal,Some(dinner::Meal::Breakfast));
            dinner.eye=vec3(-2.55,1.58,6.41);
            aim(&mut dinner,galley::DISH,Station(galley::TABLE));
            run(&mut dinner,Station(galley::TABLE),PutMeal);
            assert_eq!(dinner.kitchen.galley.meal,2);
            run(&mut dinner,Station(galley::TABLE),Inspect);
            assert!(!dinner.kitchen.fry.plated && dinner.kitchen.galley.dirty==1);
            snacks::Snacks::qa_catalog();
            {
                let mut pasta=Room::default();
                pasta.eye=vec3(-2.59,1.58,6.02);
                pasta.set_snack_preferences([6,2,1]);
                aim(&mut pasta,snacks::GRIP_POINT,Snack);
                run(&mut pasta,Snack,Inspect);
                assert!(pasta.kitchen.galley.snacks.busy());
                for _ in 0..330{pasta.tick(0.016);}
                assert!(pasta.kitchen.galley.snacks.ready.is_some_and(|s|s.recipe==snacks::RecipeId::Farfalle));
                run(&mut pasta,Snack,TakeMeal);
                assert_eq!(pasta.kitchen.galley.held_meal,Some(dinner::Meal::Snack(snacks::RecipeId::Farfalle)));
                pasta.eye=vec3(-2.55,1.58,6.41);
                aim(&mut pasta,galley::DISH,Station(galley::TABLE));
                run(&mut pasta,Station(galley::TABLE),PutMeal);
                assert_eq!(pasta.kitchen.galley.meal,10);
                run(&mut pasta,Station(galley::TABLE),Inspect);
                assert_eq!(pasta.kitchen.galley.meal,10);
                run(&mut pasta,Station(galley::TABLE),Inspect);
                assert!(pasta.kitchen.galley.snacks.ready.is_none());
                assert_eq!(pasta.kitchen.galley.meal,0);
                eprintln!("FARFALLE95_RAY_OK pick=1 table=1 servings=2");
            }
            let mut snack=Room::default();
            snack.set_snack_preferences([0,2,1]);
            snack.eye=vec3(-2.59,1.58,6.02);
            aim(&mut snack,snacks::GRIP_POINT,Snack);
            run(&mut snack,Snack,Inspect);
            assert!(snack.kitchen.galley.snacks.busy());
            assert!(snack.available(Snack).is_empty());
            for _ in 0..350{snack.tick(0.016);}
            assert_eq!(snack.kitchen.galley.snacks.visual() as u8,1|8|16);
            run(&mut snack,Snack,TakeMeal);
            assert_eq!(snack.kitchen.galley.held_meal,Some(dinner::Meal::Snack(snacks::RecipeId::Ramen)));
            assert!(!snack.kitchen_hands_ready() && snack.available(Beverage(0)).is_empty());
            run(&mut snack,Snack,PutMeal);
            assert!(snack.kitchen.galley.held_meal.is_none());
            run(&mut snack,Snack,TakeMeal);
            snack.eye=vec3(-2.55,1.58,6.41);
            aim(&mut snack,galley::DISH,Station(galley::TABLE));
            run(&mut snack,Station(galley::TABLE),PutMeal);
            assert_eq!(snack.kitchen.galley.meal,4);
            run(&mut snack,Station(galley::TABLE),Inspect);
            assert_eq!(snack.kitchen.galley.meal,4);
            assert_eq!(snack.kitchen.galley.snacks.visual() as u8,1|16);
            assert_eq!(snack.kitchen.galley.dirty,0);
            run(&mut snack,Station(galley::TABLE),Inspect);
            assert_eq!(snack.kitchen.galley.meal,0);
            assert_eq!(snack.kitchen.galley.dirty,1);
            assert!(snack.kitchen.galley.snacks.ready.is_none());
            snack.eye=vec3(-2.59,1.58,6.02);
            aim(&mut snack,snacks::GRIP_POINT,Snack);
            run(&mut snack,Snack,On);
            assert_eq!(snack.snack_preferences(),[1,2,1]);
            for [recipe,table] in [[1,5],[2,6],[3,7],[4,8],[5,9]]{
                snack.set_snack_preferences([recipe,1,2]);
                run(&mut snack,Snack,Inspect);
                for _ in 0..240{snack.tick(0.016);}
                run(&mut snack,Snack,On);
                assert_eq!(snack.kitchen.galley.meal,table);
                run(&mut snack,Station(galley::TABLE),Inspect);
                assert!(snack.kitchen.galley.snacks.ready.is_none() && snack.kitchen.galley.meal==0);
            }
            let _=appliances::verify();
            let mut art=Room::default();
            art.eye=vec3(-2.66,1.58,4.94);
            let mug=Station(galley::MACHINE);
            assert!(!art.available(mug).contains(&LatteArt(1)));
            run(&mut art,mug,On);
            assert!(!art.available(mug).contains(&LatteArt(1)));
            for _ in 0..350{art.tick(0.016);}
            for i in 1..=3 {
                let selected=LatteArt(i);
                assert!(art.available(mug).contains(&selected));
                art.act(mug,actions::Step::plain(selected),art.settings.gesture);
                assert_eq!(art.kitchen.galley.latte_art,i);
                assert_eq!(art.kitchen.galley.latte_trace,0.);
                for _ in 0..50{art.tick(0.016);}
                assert!((art.kitchen.galley.pose()[5][3]-i as f32-0.125).abs()<1.0e-5);
                assert_eq!(art.kitchen.galley.coffee,5.);
            }
            run(&mut art,mug,Inspect);
            assert_eq!(art.kitchen.galley.latte_art,0);
            run(&mut art,mug,Inspect);
            for _ in 0..350{art.tick(0.016);}
            assert!(!art.available(mug).contains(&LatteArt(1)),"espresso never gets art");
            eprintln!("LATTE_ART_OK artwork=3 reset=1 espresso_guard=1");
            // Synthetic resident; the real floor planner/walk and chair
            // actions run, but live avatar fit and IK are not claimed here.
            let mut visit=Room::default();
            visit.eye=vec3(-0.10,1.58,5.75);
            visit.resident.position=vec3(-0.50,0.,4.52);
            let guest_seat=DiningChair(0);
            assert!(!visit.available(guest_seat).contains(&InviteDinner));
            visit.has_resident=true;visit.can_lift=true;
            assert!(visit.available(guest_seat).contains(&InviteDinner));
            let start=visit.resident.position;
            visit.act(guest_seat,actions::Step::plain(InviteDinner),visit.settings.gesture);
            assert_eq!(visit.guest_chair(),Some(0));
            assert!(!visit.available(guest_seat).contains(&Sit));
            assert!(visit.available(DiningChair(1)).contains(&Sit));
            let mut walked=false;
            for _ in 0..950{
                visit.advance_resident(0.016,true,true,true,true,0.);
                walked|=visit.resident.position.distance(start)>0.23;
                if visit.guest_seated(){break;}
            }
            assert!(walked && visit.guest_seated(),"guest actually walks to the chair");
            assert!((visit.resident.centre()-guest::floor_seat(0)).length()<0.02);
            assert_eq!(visit.dining[0],0.);
            visit.seat=Some(DiningChair(1));
            visit.eye=crate::ui::game::furniture::dining_at(-1.523,1.175,7.31);
            visit.kitchen.galley.meal=1;
            visit.kitchen.phase=kitchen::Phase::Served;
            visit.act(guest_seat,actions::Step::plain(OfferMeal),visit.settings.gesture);
            assert!(visit.resident.guest.is_some_and(|g|g.offer.is_some()));
            assert_eq!(visit.kitchen.galley.meal,1,"offering does not consume player food");
            for _ in 0..170{visit.advance_resident(0.016,true,true,true,true,0.);}
            visit.kitchen.beverages.qa_guest_drink(0);
            assert!(visit.available(guest_seat).contains(&OfferDrink));
            visit.act(guest_seat,actions::Step::plain(OfferDrink),visit.settings.gesture);
            assert!(visit.resident.guest.is_some_and(|g|g.offer.is_some()));
            assert!(visit.kitchen.beverages.guest_drink(0).is_some(),"offering does not consume the drink");
            let seat=visit.resident.guest.expect("seated guest");
            visit.eye=seat.aisle.lerp(seat.pulled(),0.50)+Vec3::Y*1.58;
            visit.act(guest_seat,actions::Step::plain(EndDinner),visit.settings.gesture);
            for _ in 0..48{visit.advance_resident(0.016,true,true,true,true,0.);}
            assert!(visit.resident.guest.is_some_and(|g|g.time==1. && g.leaving),"blocked exit must wait");
            visit.eye=crate::ui::game::furniture::dining_at(-1.523,1.175,7.31);
            for _ in 0..220{visit.advance_resident(0.016,true,true,true,true,0.);}
            assert!(visit.guest_chair().is_none());
            assert_eq!(visit.dining[0],0.);
            assert_eq!(visit.dining_seat(),Some(1),"never changes player seating");
            recipe_hud::qa();recipe_hud::verify_cookbook119();prep101::verify();wheel::reticle_qa107();wheel::compact_qa108();qa118_digital::verify();qa118_home::verify();
        placement::verify_markers111();guest::qa109();drag109::verify109();
            Room::verify_reseal144(); kitchen_heat88::check();
            {
                let mut hood=Room::default();
                let i=galley::HOOD;
                let at=hood.kitchen.galley.point(i);
                hood.eye=vec3(-2.54,1.58,at.z);
                aim(&mut hood,at,Station(i));
                let room_lights=hood.home.lights;
                run(&mut hood,Station(i),On);
                assert!(hood.kitchen.galley.hood_lamp);
                assert_eq!(hood.kitchen.galley.fan_speed,0);
                run(&mut hood,Station(i),Inspect);
                run(&mut hood,Station(i),Inspect);
                assert_eq!(hood.kitchen.galley.fan_speed,2);
                run(&mut hood,Station(i),On);
                assert!(!hood.kitchen.galley.hood_lamp);
                assert_eq!(hood.kitchen.galley.fan_speed,2);
                run(&mut hood,Station(i),On);
                run(&mut hood,Station(i),Off);
                assert!(hood.kitchen.galley.hood_lamp);
                assert_eq!(hood.kitchen.galley.fan_speed,0);
                for _ in 0..80{hood.tick(0.016);}
                assert!(hood.kitchen.galley.hood_light>0.99);
                assert_eq!(hood.home.lights,room_lights);
                eprintln!("HOOD_LAMP100_OK independent_lamp=1 fan_levels=3 localized_ramp=1 global_light_untouched=1");
            }
            cookflow91::checks();
            {
                let mut tea=kitchen::Kitchen::default();
                let _=tea.station_use(galley::KETTLE,Inspect);
                for _ in 0..275{tea.step(0.016);}
                assert_eq!(tea.galley.kettle,4.);
                tea.blend=2;
                let _=tea.control_action(Object::Tea(3),Inspect);
                assert!((tea.brew_total-2.75).abs()<0.001,"preheated water skips boil");
                for _ in 0..185{tea.step(0.016);}
                assert_eq!(tea.cups,[true;2]);
                assert_eq!(tea.galley.kettle,0.);
                let _=tea.station_use(galley::MACHINE,Inspect);
                for _ in 0..240{tea.step(0.016);}
                assert_eq!(tea.galley.coffee,5.,"espresso has a shorter extraction");
                let _=tea.station_use(galley::MACHINE,Inspect);
                let _=tea.station_use(galley::MACHINE,On);
                for _ in 0..240{tea.step(0.016);}
                assert!(tea.galley.coffee<5. && tea.galley.latte);
                eprintln!("BREWFLOW91_OK preheat=1 hot_water_consumed=1 tea_stages=3 only_latte_foam=1");
            }
            let mut knobs=Room::default();
            for id in [cookflow91::PAN_HOB,cookflow91::SOUP_HOB,cookflow91::OVEN_MODE]{
                let at=knobs.kitchen.galley.point(id);
                knobs.eye=vec3(-2.46,1.58,at.z);
                aim(&mut knobs,at,Station(id));run(&mut knobs,Station(id),Inspect);
            }
            assert_eq!(knobs.kitchen.hobs.pan,1);
            assert!(knobs.kitchen.powered);
            assert_eq!(knobs.kitchen.galley.oven_program,cookflow91::Oven::Fan);
            eprintln!("COOKFLOW91_RAY_OK exact physical controls");
            kitchen_cold88::check();
            let mut liquid=galley::Galley::default();
            liquid.slosh(Some(Vec3::ZERO),0.016);
            liquid.slosh(Some(Vec3::X),0.016);
            assert!(liquid.tilt.x<0. && liquid.tilt.length()<=0.161);
            for _ in 0..200{liquid.slosh(None,0.016);}
            assert!(liquid.tilt.length()<0.001);
            for i in 0..=9{
                if i==7{continue;}
                let point=r.kitchen.galley.point(i);
                r.eye=vec3(-2.54,1.58,point.z);
                aim(&mut r,point,Station(i));run(&mut r,Station(i),Inspect);
                if i<=4{
                    let p=r.kitchen.galley.point(i);aim(&mut r,p,Station(i));run(&mut r,Station(i),On);
                    if i<4{run(&mut r,Station(i),Inspect);}
                    else{
                        for _ in 0..900{r.tick(0.016);}
                        run(&mut r,Station(4),Inspect);run(&mut r,Station(4),On);
                        assert_eq!(r.kitchen.galley.meal,3);
                        r.eye=vec3(-2.55,1.58,6.41);aim(&mut r,galley::DISH,Station(7));run(&mut r,Station(7),Inspect);
                    }
                }
                if i==6{for _ in 0..350{r.tick(0.016);}run(&mut r,Station(6),Inspect);}
            }
            assert_eq!(r.kitchen.galley.toppings,15);
            for recipe in [Inspect,On]{
                r.eye=vec3(-2.72,1.58,7.3);
                aim(&mut r,kitchen::PAN,Pan);run(&mut r,Pan,recipe);
                assert!(r.available(Pan).is_empty());
                for _ in 0..550{r.tick(0.016);}
                if recipe==On{assert_eq!(r.kitchen.fry.time,4.);run(&mut r,Pan,Inspect);for _ in 0..300{r.tick(0.016);}}
                run(&mut r,Pan,Inspect);assert!(r.kitchen.fry.plated);
                r.eye=vec3(-2.72,1.58,6.2);
                aim(&mut r,kitchen::PLATE,Plate);
                if recipe==On{run(&mut r,Plate,On);assert_eq!(r.kitchen.galley.meal,2);run(&mut r,Station(7),Inspect);}
                else{run(&mut r,Plate,Inspect);}
                assert!(!r.kitchen.fry.cooking);
            }
            if std::env::var_os("OPENANI_QA_TEA_VIDEO").is_some(){
                r.tv.qa_tea_video();
                assert!(!r.tv.idle());
                for _ in 0..330{
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    if let Some(err)=r.tv.tick(r.eye,Vec3::X,true,true){panic!("Tea video: {err}");}
                    if r.tv.idle(){break;}
                }
                assert!(r.tv.idle(),"Tea player failed to stop");
            }
            for blend in 0..3{
                r.eye=vec3(-2.78,1.58,6.62);
                aim(&mut r,kitchen::tea_point(blend),Tea(blend));run(&mut r,Tea(blend),Inspect);
                assert_eq!(r.kitchen.blend,blend);
                aim(&mut r,kitchen::tea_point(3),Tea(3));run(&mut r,Tea(3),Inspect);
                assert!(r.kitchen.choices(Tea(3)).is_empty());
                let total=r.kitchen.brew_total;
                assert!(total>=6. && total<=6.8,"cold starts heat and steep");
                for _ in 0..445{r.tick(0.016);}
                assert_eq!(r.kitchen.cups,[true;2]);
                r.eye=vec3(-2.74,1.58,6.98);
                for cup in [4,5]{aim(&mut r,kitchen::tea_point(cup),Tea(cup));run(&mut r,Tea(cup),Inspect);}
                assert_eq!(r.kitchen.cups,[false;2]);
            }
            beverages::qa::check();
            std::fs::write(out.join("mini-bar-action.txt"),
                "Two distinct in-game sources, stock decrements, blended fill, ice and citrus, pickup, sip, place, retrieve and return.\n").expect("mini-bar QA report");
            std::fs::write(out.join("fridge-beverage-action.txt"),
                format!("{} ray-targeted fridge drinks, cap/tab opening, direct open-and-sip, remaining counts, return, re-grab, depletion, closed-door restock, door actions while carried, vegetables unchanged.\n",beverages::COUNT)).expect("beverage QA report");
            std::fs::write(out.join("kitchen-action.txt"),"Cabinet, drawers, oven, pizza, sink, coffee, kettle, hood, dining. Eggs, pancake, flip, plate and eat. 3 teas, two cups each. Sliced and quick meals, 3 tastes each. Both fridge leaves open and close; produce pickup; add to pot; start, pause, resume, auto-stop; serve meal: all native actions passed.
").expect("kitchen QA report");
        });
    }
    if let Ok(mode)=std::env::var("OPENANI_QA_KITCHEN_VIEW"){
        room.kitchen.doors=match mode.as_str(){"open"=>[1.,1.],"fridge"=>[0.,1.],_=>[0.;2]};
        room.kitchen.phase=match mode.as_str(){"serve"=>kitchen::Phase::Served,"carry"=>kitchen::Phase::Carried,"simmer"=>kitchen::Phase::Loaded,_=>kitchen::Phase::Empty};
        if mode=="table"{room.kitchen.phase=kitchen::Phase::Served;room.kitchen.galley.meal=1;room.kitchen.galley.soup_mix=15;}
        if mode=="carry-soup"{
            room.kitchen.phase=kitchen::Phase::Served;
            room.kitchen.galley.held_meal=Some(dinner::Meal::Soup);
            room.kitchen.galley.soup_mix=15;
        }
        if mode=="carry-breakfast"{
            room.kitchen.fry=kitchen::Fry{cooking:true,pancake:false,time:6.,flipped:false,plated:true};
            room.kitchen.galley.held_meal=Some(dinner::Meal::Breakfast);
        }
        if let Some(style)=mode.strip_prefix("latte-"){
            let g=&mut room.kitchen.galley;
            g.coffee=5.;g.latte=style!="espresso";g.latte_trace=1.;
            g.latte_art=match style{"heart"=>1,"rosetta"=>2,"tulip"=>3,_=>0};
        }
        if mode=="pour"{room.kitchen.brew=1.32;}
        if mode=="wash" {
            room.kitchen.galley.wash=galley::SINK_RINSE*0.51;
            room.kitchen.galley.sink_job=galley::SinkJob::Plate;
            room.kitchen.galley.dirty=2;
        }
        if matches!(mode.as_str(),"ovenrun"|"ovenpause"|"ovendone"){
            let g=&mut room.kitchen.galley;
            g.oven=if mode=="ovendone"{12.}else{6.25};
            g.open[4]=mode=="ovenpause";
            g.slide[4]=if g.open[4]{1.}else{0.};
            g.baked=15;
        }
        if mode=="bake"{let g=&mut room.kitchen.galley;g.slide[4]=1.;g.open[4]=true;g.oven=12.;g.baked=15;}
        if mode=="cabinet"{room.kitchen.cabinets.position=[1.;kitchen_cabinets::COUNT];}
    if mode=="pantry"{let g=&mut room.kitchen.galley;g.slide[2]=1.;g.open[2]=true;g.slide[3]=1.;g.open[3]=true;g.coffee=5.;g.meal=3;g.baked=15;g.latte=true;}
        if matches!(mode.as_str(),"eggs"|"pancake"|"plate"){
            room.kitchen.fry=kitchen::Fry{cooking:true,pancake:mode!="eggs",time:if mode=="eggs"{6.}else{8.},flipped:mode!="eggs",plated:mode=="plate"};
        }
        if mode.starts_with("tea"){room.kitchen.blend=mode[3..].parse::<usize>().unwrap_or(0).min(2);room.kitchen.cups=[true;2];}
        if mode=="board"{room.kitchen.cups=[true;2];room.kitchen.blend=2;room.kitchen.phase=kitchen::Phase::Board;room.kitchen.cuts=3;room.kitchen.stroke=0.55;}
        if mode=="simmer"{room.kitchen.heat=0.98;room.kitchen.powered=true;room.kitchen.heat_effects.pot=0.92;}
        if mode.starts_with("heat-"){let _=kitchen_heat88::screenshot(room,&mode);}
        if mode.starts_with("flow-"){cookflow91::view(room,&mode);}
        if mode=="hood-lamp-on"{room.kitchen.galley.hood_lamp=true;room.kitchen.galley.hood_light=1.;}
        if mode=="hood-lamp-off"{room.kitchen.galley.hood_lamp=false;room.kitchen.galley.hood_light=0.;}
        // Same camera can compare lid, cold, simmer, and fry. QA-only poses.
        if matches!(mode.as_str(),"boil98"|"boil98-cold"|"boil98-covered"){
            room.kitchen.phase=kitchen::Phase::Ready;
            room.kitchen.lid=if mode=="boil98-covered"{0.}else{1.};
            room.kitchen.heat=if mode=="boil98-cold"{0.}else{0.91};
            room.kitchen.heat_effects.pot=if mode=="boil98-cold"{0.}else{0.97};
        }
        if matches!(mode.as_str(),"fry98"|"fry98-cold"|"fry98-egg"){
            let cold=mode=="fry98-cold";
            room.kitchen.fry=kitchen::Fry{cooking:true,pancake:mode!="fry98-egg",time:3.35,flipped:false,plated:false};
            room.kitchen.hobs.pan=if cold{0}else{3};
            room.kitchen.hobs.pan_heat=if cold{0.}else{0.92};
        }
        if mode=="freezer-fog"{room.kitchen.doors[0]=1.;room.kitchen.cold_fog.preview();}
        if mode=="freezer-clear"{room.kitchen.doors[0]=1.;}
        beverages::qa::view(room,&mode);
        room.prep_preview(&mode);
        room.drag109_preview(&mode);
        fridge_stock::qa_view(room,&mode);
        if let Some(state)=mode.strip_prefix("microwave-"){microwave::preview(room,state);}
        if let Some((tool,state))=mode.strip_prefix("appliance-").and_then(|s|s.split_once('-')){
            if let Some(tool)=tool.parse::<u8>().ok().and_then(appliances::Tool::from_index){
                appliances::preview(room,tool,state);
            }
        }
        if mode=="kitchen-stress145" {
            room.kitchen.doors=[1.;2];
            room.kitchen.cold_fog.preview();
            room.kitchen.heat=0.98;
            room.kitchen.powered=true;
            room.kitchen.heat_effects.pot=0.92;
            room.kitchen.lid=1.;
            room.kitchen.galley.hood_light=1.;
        }
        if mode=="appliance-all-run" || mode=="kitchen-stress145" {
            for tool in appliances::Tool::ALL{appliances::preview(room,tool,"run");}
        }
        if let Some(id)=mode.strip_prefix("snack-").and_then(|s|s.trim_start_matches("carry-").parse::<u8>().ok()).filter(|&i|snacks::RecipeId::from_idx(i).is_some()){
            room.set_snack_preferences([id,2,1]);
            room.kitchen.galley.snacks.start();
            room.kitchen.galley.snacks.step(10.);
            if mode.starts_with("snack-carry-"){
                room.kitchen.galley.held_meal=snacks::RecipeId::from_idx(id).map(dinner::Meal::Snack);
            }
        }
    }
    if std::env::var_os("OPENANI_QA_WHEEL167_MATRIX").is_some(){
        wheel::qa_action_wheel167();
    }
    if std::env::var_os("OPENANI_QA_CONTROL118").is_some(){
        static CONTROL118:OnceLock<()> = OnceLock::new();
        CONTROL118.get_or_init(||{
            let report=drag109::verify118();
            wheel::desk_lamp_qa117();
            std::fs::write(out.join("control118-matrix.txt"),report).expect("control118 matrix report");
        });
    }
    if std::env::var_os("OPENANI_QA_CURTAIN82").is_some(){
        static TEST82:OnceLock<()>=OnceLock::new();
        TEST82.get_or_init(||{
            std::fs::write(out.join("curtain82-motion.txt"),curtain_motion::verify()).expect("Curtain82 motion report");
        });
    }
    if std::env::var_os("OPENANI_QA_CURTAIN85").is_some(){
        static TEST85:OnceLock<()>=OnceLock::new();
        TEST85.get_or_init(||{
            panels110::verify();
            std::fs::write(out.join("curtain85-control.txt"),curtain_control::verify()).expect("Curtain85 live adjustment report");
        });
    }
    static CURTAIN_CHECK:OnceLock<()> = OnceLock::new();
    if std::env::var_os("OPENANI_QA_CURTAIN_ACTION").is_some() {
        CURTAIN_CHECK.get_or_init(|| {
            let mut report=String::new();
            let object=Object::HallCurtain;
            for (action,goal) in [(Action::Close,1.0_f32),(Action::Open,0.0_f32)] {
                room.eye=vec3(-0.94,1.58,8.80);
                room.act(object,actions::Step::plain(action),room.settings.gesture);
                let mut peak=0.0_f32;
                for _ in 0..360 {
                    let prev=room.home.curtain;
                    if room.motion.is_some() {room.tick(0.016);}
                    room.home.tick_curtain_follow(prev,0.016);
                    let lag=room.home.curtain_lag;
                    if lag.abs()>peak.abs(){peak=lag;}
                }
                assert!((room.home.curtain-goal).abs()<0.002 && room.home.curtain_lag==0.);
                assert!(peak.abs()<0.073 && if goal>0.5 {peak< -0.012} else {peak>0.012});
                report.push_str(&format!("rail_goal={goal:.3}, peak_lag_m={peak:.5}, settled={:.5}\n",room.home.curtain_lag));
            }
            std::fs::write(out.join("curtain-action.txt"),report).expect("curtain action report");
        });
    }
    static BEDROOM_CURTAIN_CHECK:OnceLock<()> = OnceLock::new();
    if std::env::var_os("OPENANI_QA_BEDROOM_CURTAIN_ACTION").is_some(){
        BEDROOM_CURTAIN_CHECK.get_or_init(||{
            let mut r=Room::default();
            let mut report=String::new();
            for i in 0..2 {
                for (action,goal) in [(Action::Open,1.0_f32),(Action::Close,0.0_f32)] {
                    r.eye=vec3(-1.92,1.58,-1.57);
                    r.act(Object::Window(i),actions::Step::plain(action),r.settings.gesture);
                    for _ in 0..180 {r.tick(0.016);}
                    assert!((r.sash.abs()-goal).abs()<0.002);
                    report.push_str(&format!("window {i} goal={goal}: sash={:.4}\n",r.sash));
                }
            }
            for (action,goal) in [(Action::Close,1.0_f32),(Action::Open,0.0_f32)] {
                r.eye=vec3(-1.92,1.58,-1.57);
                r.act(Object::Curtain,actions::Step::plain(action),r.settings.gesture);
                for _ in 0..180 {r.tick(0.016);}
                assert!((r.curtain-goal).abs()<0.002);
                report.push_str(&format!("curtain goal={goal}: travel={:.4}\n",r.curtain));
            }
            std::fs::write(out.join("bedroom-curtain-actions.txt"),report).expect("bedroom curtain action report");
        });
    }
    static ROOM63_CHECK:OnceLock<()> = OnceLock::new();
    if std::env::var_os("OPENANI_QA_63_ACTIONS").is_some() {
        ROOM63_CHECK.get_or_init(|| {
            rest::qa_bed_phone115();
            rest::qa_phone147();
            phone::Phone::verify_charge152();
            let mut suite=Room::default();
            suite.displays.brightness=[0.25,0.94];
            suite.lamp=true;
            suite.ceiling=true;
            suite.toggle_evening152();
            assert!(!suite.lamp && !suite.ceiling && suite.bedside_on115 && suite.displays.brightness==[0.25,0.38]);
            suite.toggle_evening152();
            assert!(suite.lamp && suite.ceiling && !suite.bedside_on115 && suite.displays.brightness==[0.25,0.94]);
            suite.eye=vec3(-1.92,1.6,2.28);
            suite.phone.held=true;
            assert!(suite.available(Object::BedCabinet).contains(&Action::SetPhone));
            suite.act(Object::BedCabinet,actions::Step::plain(Action::SetPhone),suite.settings.gesture);
            for _ in 0..100{suite.tick(0.016);}
            assert!(!suite.phone.held && suite.phone.hit_box().0==phone::SPOTS[4].1);
            suite.act(Object::Phone,actions::Step::plain(Action::TakePhone),suite.settings.gesture);
            for _ in 0..100{suite.tick(0.016);}
            assert!(suite.phone.held);
            suite.seat=Some(Object::Beanbag(0));
            suite.sitting=1.;
            suite.open_phone();
            assert!(suite.pointer.phone());
            eprintln!("BEDROOM152_EVENING_CHARGER_BEANBAG_OK");
        let mut report=decor::qa_validate();
            let mut r=Room::default();
            let run=|r:&mut Room, frames:usize| {
                for _ in 0..frames {r.tick(0.016);r.bed_update(0.016);assert!(r.eye.is_finite());}
            };
            r.eye=vec3(BED.x+1.07,1.58,BED.z);
            r.yaw=1.570796;
            r.phone.held=true;
            assert!(r.available(Object::Bed).contains(&Action::LieAlone));
            r.act(Object::Bed,actions::Step::plain(Action::LieAlone),r.settings.gesture);
            run(&mut r,500);
            assert!(r.resting_solo() && r.recline>=0.999 && r.duvet>=0.99);
            report.push_str(&format!("LieAlone from aisle with phone: PASS; eye {:?}\n",r.eye));
            for goal in [1.,2.,1.,0.,-1.,0.] {
                r.bed_goal=goal;
                run(&mut r,65);
                assert!((r.bed_turn-goal).abs()<0.001);
            }
            r.covered=false;run(&mut r,85);assert!(r.duvet<0.001);
            r.covered=true;run(&mut r,85);assert!(r.duvet>0.999);
            r.open_phone();assert!(r.pointer.phone());
            r.phone.tick(true,false,1.);assert!(r.phone.focus>=0.999);
            r.pointer=control::Mode::Look;
            r.phone.tick(false,false,1.);
            r.sleep_from=2.;r.time=crate::profile::RoomTime::Night;r.sleep_fade=0.001;
            run(&mut r,375);
            assert!(r.time==crate::profile::RoomTime::Day && r.sleep_fade==0.);
            r.stand_requested=true;
            run(&mut r,500);
            assert!(r.seat.is_none() && r.recline<0.001 && r.duvet<0.001);
            assert!(r.rumpled152>0.99);
            r.tidy152=true;
            run(&mut r,75);
            assert!(r.rumpled152<0.01);
            report.push_str("Six rolls, blanket open/closed, phone focus, sleep, Space chain stand: PASS.\n");
            r.phone.held=false;
            r.eye=vec3(1.15,1.58,1.0); r.yaw=-1.570796; r.pitch=0.;
            r.act(Object::Closet,actions::Step::plain(Action::Open),r.settings.gesture);
            run(&mut r,200);
            assert!(r.closet_open && r.slide>=0.985 && r.at_wardrobe());
            for goal in [1.,-1.,0.] {
                r.browse_goal=goal;
                run(&mut r,90);
                assert!((r.browse_amount-goal).abs()<0.001);
            }
            r.act(Object::Closet,actions::Step::plain(Action::Close),r.settings.gesture);
            run(&mut r,200);
            assert!(!r.closet_open && r.slide<0.001 && r.browse_amount.abs()<0.001);
            report.push_str("Wardrobe actual left open/close, rail and basket transitions: PASS.\n");
            r.eye=vec3(-0.05,1.58,-1.98);
            for on in [true,false,true] {
                let action=if on{Action::On}else{Action::Off};
                if r.displays.powered()!=on {
                    assert!(r.available(Object::Tower).contains(&action));
                    r.act(Object::Tower,actions::Step::plain(action),r.settings.gesture);
                    run(&mut r,110);
                    assert!(r.displays.powered()==on);
                }
            }
            use Action::{Browse,Control,Mirror,Off,On,OpenAniOs,Stop};
            assert!(Room::monitor_choices169(false,false,false,None).is_empty());
            for (powered,active,local,cursor,expected) in [
                (true,false,false,None,vec![OpenAniOs,Mirror,On]),
                (true,true,true,None,vec![OpenAniOs,Mirror,Off]),
                (true,true,false,None,vec![Stop]),
                (true,true,false,Some((true,true)),vec![Browse,Control,Stop]),
                (true,true,false,Some((false,true)),vec![Control,Stop]),
                (true,true,false,Some((true,false)),vec![Browse,Stop]),
                (true,true,false,Some((false,false)),vec![Stop]),
            ] {
                assert!(Room::monitor_choices169(powered,active,local,cursor)==expected);
            }
            for i in 0..2 {
                let target=Object::Monitor(i);
                r.act(target,actions::Step::plain(OpenAniOs),r.settings.gesture);
                assert!(r.displays.local(i));
                assert!(r.available(target)==vec![OpenAniOs,Mirror,Off]);
                let other=r.displays.role(1-i);
                r.act(target,actions::Step::plain(Off),r.settings.gesture);
                assert!(r.displays.role(i)==0 && r.displays.role(1-i)==other && r.displays.powered());
                assert!(r.available(target)==vec![OpenAniOs,Mirror,On]);
                r.act(target,actions::Step::plain(OpenAniOs),r.settings.gesture);
                assert!(r.displays.local(i));
            }
            report.push_str("PC power switch, both local screens off/reopen, source-specific monitor choices: PASS (no desktop capture).\n");
            std::fs::write(out.join("room63-actions.txt"),report).expect("room63 action report");
        });
    }
    static LIGHTS_CHECK:OnceLock<()> = OnceLock::new();
    if std::env::var_os("OPENANI_QA_SWITCH_MATRIX").is_some(){
        LIGHTS_CHECK.get_or_init(|| {
            use crate::profile::RoomTime;
            let mut total=0usize;
            let mut report=String::new();
            for when in [RoomTime::Dawn,RoomTime::Day,RoomTime::Evening,RoomTime::Night] {
                for bits in 0u8..64 {
                    let mut r=Room::default();
                    r.time=when;
                    r.lamp=bits&1!=0;r.ceiling=bits&2!=0;
                    r.home.lights=[0,1,2,3].map(|j|bits&(4<<j)!=0);
                    r.tick_visual_lighting(1.);
                    let original=r.lamp_targets();
                    let targets=[Object::Lamp,Object::CeilingSwitch,Object::Light(0),Object::Light(1),Object::Light(2),Object::Light(3)];
                    for (i,obj) in targets.into_iter().enumerate() {
                        let on=original[i]>0.5;
                        let switch=if on{Action::Off}else{Action::On};
                        let undo=if on{Action::On}else{Action::Off};
                        r.eye=match obj {Object::Lamp=>LAMP+Vec3::X*0.45,Object::CeilingSwitch=>WALL_SWITCH-Vec3::Z*0.45,Object::Light(j)=>home::SWITCHES[j].0+home::SWITCHES[j].1*0.45,_=>unreachable!()};
                        r.eye.y=1.58;
                        for (action,expected) in [(switch,if on{0.}else{1.}),(undo,original[i])] {
                            assert!(r.available(obj).contains(&action));
                            r.act(obj,actions::Step::plain(action),r.settings.gesture);
                            for _ in 0..95 {
                                r.tick(0.016);r.tick_visual_lighting(0.016);
                                let levels=r.visual_light_levels();
                                assert!(levels.into_iter().all(|x|x.is_finite()&&(0.0..=1.0).contains(&x)));
                            }
                            let mut desired=original;desired[i]=expected;
                            assert_eq!(r.lamp_targets(),desired,"switch {i}, mask {bits}");
                            for (a,b) in r.visual_light_levels().into_iter().zip(desired){assert!((a-b).abs()<0.001);}
                            total+=1;
                        }
                    }
                }
                report.push_str(&format!("Time {:?}: 64 initial switch combinations and 768 real On/Off action calls passed.\n",when));
            }
            report.push_str(&format!("Total {total} calls; unchanged other circuits; all levels finite and reach target.\n"));
            std::fs::write(out.join("switch-matrix.txt"),report).expect("switch report");
        });
    }

    let walking=std::env::var_os("OPENANI_WALK_REPLAY").is_some();
    let mut r=RUN.get_or_init(|| Mutex::new(Run{index:0,at:Instant::now(),pending:false,path:Vec::new(),ready:false,
        stable_at:None,first_ready352:None,capture_deadline:None,rejected:0})).lock().ok()?;
    let require_exact_size=super::regress_full_size276();
    if require_exact_size {
        let gl_ready352=render::capture_stable_material();
        if super::small346() && gl_ready352 && r.first_ready352.is_none(){
            r.first_ready352=Some(Instant::now());
            let (minimized,positive,inner_px)=ctx.input(|i|{
                let ppp=i.pixels_per_point();
                (i.viewport().minimized,i.screen_rect().is_positive(),
                    i.viewport().inner_rect.map(|r|[(r.width()*ppp).round(),(r.height()*ppp).round()]))
            });
            eprintln!("REGRESS352 ready: shot={} minimized={:?} screen_positive={} inner_px={:?}",r.index,minimized,positive,inner_px);
        }
        let exact=gl_ready352 && ctx.input(|i|{
            let ppp=i.pixels_per_point();
            // Small346 captures a separate, asserted 1920x1080 FBO. The
            // actual GL callback already certifies 640x360 for >=12 frames.
            // Winit occasionally withholds inner_rect in unfocused windows.
            // Do not wait forever on optional OS metadata when GL agrees.
            i.viewport().minimized!=Some(true) && if super::small346(){
                i.screen_rect().is_positive() && i.viewport().inner_rect.map_or(true,|r|
                    [(r.width()*ppp).round(),(r.height()*ppp).round()]==[640.,360.])
            }else{
                i.viewport().inner_rect.is_some_and(|r|
                    [(r.width()*ppp).round(),(r.height()*ppp).round()]==[1920.,1080.])
            }
        });
        if exact {r.stable_at.get_or_insert_with(Instant::now);}
        else {r.stable_at=None;}
        let cold_link327=cfg!(feature="room-dev")
            && std::env::var("OPENANI_QA_COLD_LINK327").as_deref()==Ok("1")
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some();
        // Longer startup budget for cold, diagnostic-only shader linking.
        // Stable viewport and screenshot gates remain exactly as before.
        let limit=if cold_link327{720}else{205};
        let ready_timeout352=super::small346() && r.first_ready352.is_some_and(|t|t.elapsed()>=Duration::from_secs(90));
        if r.at.elapsed()>=Duration::from_secs(limit) || r.rejected>=4 || ready_timeout352 {
            let msg=if ready_timeout352 {
                let (minimized,positive,inner_px)=ctx.input(|i|{
                    let ppp=i.pixels_per_point();
                    (i.viewport().minimized,i.screen_rect().is_positive(),
                        i.viewport().inner_rect.map(|r|[(r.width()*ppp).round(),(r.height()*ppp).round()]))
                });
                format!("REGRESS276 capture timeout: shot={} size_retries={} REGRESS352 post-ready 90s gl_ready={} exact={} minimized={:?} screen_positive={} inner_px={:?} stable_ms={:?} pending={}",
                    r.index,r.rejected,gl_ready352,exact,minimized,positive,inner_px,
                    r.stable_at.map(|t|t.elapsed().as_millis()),r.pending)
            }else{
                format!("REGRESS276 capture timeout: shot={} size_retries={}",r.index,r.rejected)
            };
            eprintln!("{msg}");
            let _=std::fs::write(out.join("error.txt"),&msg);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return None;
        }
        if r.pending && r.capture_deadline.is_some_and(|t|Instant::now()>=t){
            eprintln!("REGRESS276 screenshot event did not arrive");
            r.pending=false;
            r.capture_deadline=None;
            r.stable_at=None;
            r.rejected+=1;
        }
    }
    if r.pending {
        let captured=if super::small346(){render::IMAGE346.lock().unwrap().take()}else{ctx.input(|i|i.events.iter().find_map(|ev| {
            if let egui::Event::Screenshot {image,..}=ev {Some(image.clone())} else {None}
        }))};
        if let Some(png)=captured {
            if require_exact_size && (png.size!=[1920,1080] || r.stable_at.is_none()) {
                eprintln!("REGRESS276 screenshot rejected size={:?} stable={}",png.size,r.stable_at.is_some());
                r.pending=false;
                r.capture_deadline=None;
                r.stable_at=None;
                r.rejected+=1;
                ctx.request_repaint_after(Duration::from_millis(12));
                return None;
            }
            if require_exact_size {eprintln!("REGRESS276 screenshot accepted size=1920x1080");}
            let rgba:Vec<_>=png.pixels.iter().flat_map(|p|p.to_array()).collect();
            let f=out.join(format!("{}.png",shots[r.index].0));
            if let Err(e)=image::save_buffer(f,&rgba,png.size[0] as u32,png.size[1] as u32,image::ColorType::Rgba8) {
                let _=std::fs::write(out.join("error.txt"),e.to_string());
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return None;
            }
            r.index+=1; r.at=Instant::now(); r.pending=false; r.ready=false;
            r.stable_at=None; r.first_ready352=None; r.capture_deadline=None; r.rejected=0;
        }
    }
    if r.index==shots.len() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        return None;
    }
    if let Ok(series)=std::env::var("OPENANI_QA_FRIDGE_SPILL_STATES186") {
        if let Some((l,u))=series.split(';').nth(r.index).and_then(|s|s.split_once(':')) {
            if let (Ok(l),Ok(u))=(l.parse::<f32>(),u.parse::<f32>()) {
                if l.is_finite() && u.is_finite() {room.kitchen.doors=[l.clamp(0.,1.),u.clamp(0.,1.)];}
            }
        }
    }
    if let (Ok(mode),Ok(progress))=(std::env::var("OPENANI_QA_KITCHEN_VIEW"),std::env::var("OPENANI_QA_KITCHEN_PROGRESS")) {
        if let Some(t)=progress.split(',').nth(r.index).and_then(|n|n.parse::<f32>().ok()).filter(|n|n.is_finite()) {
            let t=t.clamp(0.,1.);
            match mode.as_str(){
                "wash"=>{
                    let done=t>=1.;
                    room.kitchen.galley.sink_job=if done{galley::SinkJob::None}else{galley::SinkJob::Plate};
                    room.kitchen.galley.wash=galley::SINK_RINSE*(1.-t);
                    room.kitchen.galley.dirty=if done{1}else{2};
                    room.kitchen.galley.drying=if done{1}else{0};
                },
                "board"=>{room.kitchen.stroke=(1.-t).clamp(0.001,0.999);},
                "pour"=>{room.kitchen.brew=(1.95*(1.-t)).clamp(0.001,1.949);},
                "coffee"=>{room.kitchen.galley.coffee=5.*t;room.kitchen.galley.latte=true;},
                "pantry"=>{room.kitchen.galley.slide[2]=t;room.kitchen.galley.slide[3]=t;},
                "bake"=>{room.kitchen.galley.slide[4]=t;},
                "open"=>{room.kitchen.doors=[t,t];},
                _=>{}
            }
        }
    }
    // Dev screenshot harness only. Exercise the real sequential motion handlers
    // independently of native input, then stage the five mounted poses on camera.
    if std::env::var_os("OPENANI_QA_PHONE154").is_some() {
        static MATRIX154:OnceLock<()>=OnceLock::new();
        MATRIX154.get_or_init(||{
            for side in [HandSide::Left,HandSide::Right] {
                for (j,(obj,at)) in phone::SPOTS.into_iter().enumerate(){
                    let mut test=Room::default();
                    test.phone.held=true; test.phone.hand=side;
                    test.eye=at+vec3(0.18,0.26,0.25);
                    assert!(test.socket_commit109(obj,Action::SetPhone),"154 contested slot {j}");
                    test.act(obj,actions::Step::plain(Action::SetPhone),test.settings.gesture);
                    let mut contact=false;
                    for _ in 0..180 {
                        test.tick(0.01);let (m,_,lift)=test.phone_pose();
                        if lift==0.{assert!(m.w_axis.truncate().distance(at)<0.0001);contact=true;}
                    }
                    assert!(contact && !test.phone.held && test.phone.hit_box().0==at);
                    test.act(Object::Phone,actions::Step::plain(Action::TakePhone),test.settings.gesture);
                    let mut swung=false;
                    for _ in 0..180 {test.tick(0.01);let lift=test.phone_pose().2;swung|=lift>0.&&lift<1.;}
                    assert!(swung && test.phone.held && test.phone_pose().2==1.);
                }
            }
            phone::Phone::verify_charge152();
            eprintln!("PHONE154_POSE_MATRIX_OK five slots x both hands; actual act/tick/pose set and retrieve; charger charge tick");
        });
        static FRAME154:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(usize::MAX);
        if FRAME154.swap(r.index,std::sync::atomic::Ordering::Relaxed)!=r.index{
            if let Some(&(obj,at))=phone::SPOTS.get(r.index) {
                room.eye=at+vec3(0.18,0.26,0.25);
                room.phone.held=true;
                room.act(obj,actions::Step::plain(Action::SetPhone),room.settings.gesture);
                for _ in 0..140 {room.tick(0.016);}
                assert!(!room.phone.held && room.phone.hit_box().0==at && room.phone_pose().2==0.);
            }else if r.index==5{
                let at=phone::SPOTS[4].1;room.eye=at+vec3(0.18,0.26,0.25);
                room.act(Object::Phone,actions::Step::plain(Action::TakePhone),room.settings.gesture);
                for _ in 0..140{room.tick(0.016);}
                assert!(room.phone.held && room.phone_pose().2==1.);
            }
            eprintln!("PHONE154_CAMERA index={} held={} lift={:?}",r.index,room.phone.held,room.phone_pose().2);
        }
    }
    let (label,eye,target)=shots[r.index];
    let eye=Vec3::from_array(eye); let target=Vec3::from_array(target);
    room.home.lights=[true,false,false,false];
    if let Ok(flags)=std::env::var("OPENANI_TEST_MATRIX") {
        if let Ok(mask)=flags.parse::<u16>(){
            for i in 0..4 {room.home.lights[i]=mask & (1<<i)!=0;}
            room.ceiling=mask & 16!=0;
            room.lamp=mask & 32!=0;
        }
    }
    if std::env::var_os("OPENANI_QA_LIGHT_TRANSITION").is_some() {
        let day=r.at.elapsed()>=Duration::from_millis(1700) && r.at.elapsed()<Duration::from_millis(4400);
        room.time=if day {crate::profile::RoomTime::Day} else {crate::profile::RoomTime::Night};
        room.ceiling=day;
        room.home.lights=[day;4];
    }
    if std::env::var_os("OPENANI_QA_PORTALS").is_some() {
        room.home.open=[true,true];
        room.home.tick_doors(10.);
    }
    // Freeze the exact eased visual/physical pose for paired floor captures.
    #[cfg(feature="room-dev")]
    if let Ok(value)=std::env::var("OPENANI_QA_BATH_APERTURE204") {
        if let Ok(goal)=value.parse::<f32>() {
            if goal.is_finite() && (0. ..=1.).contains(&goal) {
                let mut lo=0.0;let mut hi=1.0;
                for _ in 0..20 {let t=(lo+hi)*0.5;if smooth(t)<goal{lo=t;}else{hi=t;}}
                room.home.slide[1]=if goal==0. || goal==1. {goal}else{(lo+hi)*0.5};
            }
        }
    }
    if std::env::var_os("OPENANI_QA_CHAIR_SHADOW").is_some() && r.at.elapsed()>=Duration::from_millis(1650) && r.index==0
        && render::shadow_rect372_action_ready() {
        static ACTION:OnceLock<()> = OnceLock::new();
        ACTION.get_or_init(||{
            room.eye=vec3(1.03,1.58,-0.35);
            room.act(Object::Chair,actions::Step::plain(Action::Pull),room.settings.gesture);
        });
    }
    if let Ok(v)=std::env::var("OPENANI_QA_HINT_STYLE"){
        room.hint_theme113=v.parse::<i64>().map(crate::profile::normalize_hint_theme).unwrap_or_else(|_|crate::profile::default_hint_theme());
        room.show_interaction_keys=true;
        room.show_interaction_hints=true;
        room.show_interaction_objectives=true;
    }
    if std::env::var_os("OPENANI_QA_NO_EXTRA_KEYS156").is_some(){
        room.show_interaction_keys=false;
    }
    if std::env::var_os("OPENANI_QA_AIM").is_some() {
        room.eye=eye;
        let d=(target-eye).normalize();
        room.pitch=d.y.asin();
        room.yaw=(-d.x).atan2(-d.z);
    }
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_WHEEL197").is_some(){
        let eye=vec3(3.30,1.52,4.74);
        let at=home::SWITCHES[3].0;
        room.eye=eye;let d=(at-eye).normalize();room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
        assert!(room.target()==Some(Object::Light(3)),"bathroom switch aim");
        let choices=room.available(Object::Light(3));
        assert!(choices.len()==3 && choices.contains(&Action::BathTask192(true)) &&
            choices.contains(&Action::BathNight192(true)),"bathroom three light circuits");
        if room.wheel.is_none(){
            let eg=egui::Context::default();
            let shift=egui::Modifiers::SHIFT;
            let raw=egui::RawInput{time:Some(-10.),modifiers:shift,events:vec![egui::Event::Key{
                key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:shift,
            }],..Default::default()};
            let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
            let _=eg.run(raw,|cx|cx.input(|input|room.compact_interaction_input(input,rect)));

        }
        assert!(room.wheel==Some(Object::Light(3)),"bathroom radial actual switch");
    }
    if let Ok(mode)=std::env::var("OPENANI_QA_WHEEL167"){
        assert!(room.native_wheel167(&mode),"unknown or blocked wheel167 fixture: {mode}");
    }
    if let Ok(key)=std::env::var("OPENANI_QA_WHEEL") {
        room.preview_wheel(key.parse().unwrap_or(0));
    }
    #[cfg(feature="room-dev")]
    if let Ok(mode)=std::env::var("OPENANI_QA_BATH_ACCESS192") {room.bath_access192.visual(&mode);}
    #[cfg(feature="room-dev")]
    if let Ok(mode)=std::env::var("OPENANI_QA_BATH_AIR203") {room.bath_air203.visual203(&mode);}
    #[cfg(feature="room-dev")]
    if let Ok(mode)=std::env::var("OPENANI_QA_BATH_WEAR215") {let _=bathliner204::visual_wear215(room,&mode);}
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_QA_BATH_WEAR_TEST215").is_some(){bathliner204::verify_wear215(&out);}
    if let Ok(mode)=std::env::var("OPENANI_QA_TOILET_VISUAL202") {room.toilet202.visual(&mode);}
    #[cfg(feature="room-dev")]
    if let Ok(mode)=std::env::var("OPENANI_QA_MIRROR_WET202") {room.water.visual_wet202(&mode);}
    if let Ok(mode)=std::env::var("OPENANI_QA_CLOSET") {
        room.slide=if matches!(mode.as_str(),"left"|"rail"|"basket"|"valet") {1.} else {0.};
        room.closet_right_slide=if mode=="right" || mode=="shoes" {1.} else {0.};
        room.wardrobe_valet_slide=if mode=="valet" {1.} else {0.};
        room.wardrobe_shoe_slide=if mode=="shoes" {1.} else {0.};
        room.browse_amount=match mode.as_str() {"rail"=>1.,"basket"=>-1.,_=>0.};
    }
    if let Ok(v)=std::env::var("OPENANI_QA_HAMPER154"){
        if let Ok(percent)=v.parse::<f32>(){
            room.slide=1.; room.browse_amount= -percent.clamp(0.,1.); room.browse_goal=room.browse_amount;
        }
    }
    #[cfg(feature="room-dev")]
    if let Some(mode)=std::env::var("OPENANI_QA_WARDROBE155").ok().filter(|v|!v.is_empty()) {
        wardrobe_controls155::visual_fixture(room,&mode);
    }
    if std::env::var_os("OPENANI_QA_STUDIO_OPEN154").is_some(){
        room.home.open[0]=true; room.home.slide[0]=1.;
    }
    room.home.curtain=if r.index==10 {0.99137} else {0.};
    if let Ok(c)=std::env::var("OPENANI_QA_HALL_CURTAIN"){if let Ok(v)=c.parse::<f32>(){room.home.curtain=v.clamp(0.,1.);}}
        if std::env::var_os("OPENANI_QA_BEDSIDE115").is_some(){room.bedside_on115=true;room.bedside_level115=1.;}
    if let Ok(c)=std::env::var("OPENANI_QA_BEDROOM_CURTAIN"){if let Ok(v)=c.parse::<f32>(){room.curtain=v.clamp(0.,1.);room.closed=v>=0.99;}}
    if let Ok(v)=std::env::var("OPENANI_QA_BEDROOM_SASH"){if let Ok(v)=v.parse::<f32>(){
        room.sash=v.clamp(-1.,1.);
        room.bedroom_curtain_air=smooth(((room.sash.abs()-0.015)/0.94).clamp(0.,1.));
    }}
    if let Ok(v)=std::env::var("OPENANI_QA_PLACEMENT111_VIEW"){room.placement_preview_mode111(&v);}
    if let Ok(value)=std::env::var("OPENANI_QA_REMOTE110_VIEW"){
        lighting::preview_remote110(room,&value);
    }
    if let Ok(value)=std::env::var("OPENANI_QA_CURTAIN85_VIEW"){
        curtain_control::preview(room,&value);
    }
    if let Ok(v)=std::env::var("OPENANI_QA_CURTAIN82_LAG"){
        let mut amount=v.split(',').filter_map(|v|v.parse::<f32>().ok());
        if let Some(a)=amount.next(){room.bedroom_curtain_follow.lag=a.clamp(-0.056,0.056);}
        if let Some(a)=amount.next(){room.bedroom_curtain_follow.roll=a.clamp(-0.034,0.034);}
        if let Some(a)=amount.next(){room.home.curtain_lag=a.clamp(-0.068,0.068);}
        if let Some(a)=amount.next(){room.home.curtain_roll=a.clamp(-0.041,0.041);}
    }
    if let Ok(v)=std::env::var("OPENANI_QA_KITCHEN_EFFECTS"){if let Ok(n)=v.parse::<u16>(){room.kitchen_effects=n.min(2);}}
    if let Ok(v)=std::env::var("OPENANI_QA_INDIRECT"){if let Ok(n)=v.parse::<u16>(){room.indirect_mode=n.min(2);}}
    if let Ok(v)=std::env::var("OPENANI_QA_AUTO_EYE"){room.auto_eye=v=="1";}
    if let Ok(v)=std::env::var("OPENANI_QA_RAIN"){room.rain=v=="1";room.visual_rain=Some(if room.rain{1.}else{0.});}
    if let Ok(v)=std::env::var("OPENANI_QA_BEDROOM_WIND_TIME"){if let Ok(v)=v.parse::<f32>(){room.clock=v;}}
    if walking && !r.ready {
        if r.index==0 && !home::inside(room.eye.x,room.eye.z) || (r.index==0 && room.eye.z<3.) {
            room.eye=vec3(2.45,1.58,4.86);
        }
        r.path=walk_qa_path(room,eye);
        if let Some(end)=r.path.first(){
            if let Ok(mut log)=std::fs::OpenOptions::new().append(true).create(true).open(out.join("route.txt")){
                use std::io::Write;
                let _=writeln!(log,"{}: {} collision-checked waypoints, end {:?}",label,r.path.len(),end);
            }
        }
        r.ready=true;
    }
    if walking {
        if let Some(to)=r.path.last().copied(){
            let d=Vec3::new(to.x-room.eye.x,0.,to.z-room.eye.z);
            if d.length()<0.017 {r.path.pop();}
            else {
                let step=d.normalize_or_zero()*(1.95*dt.clamp(0.002,0.040)).min(d.length());
                for delta in [Vec3::X*step.x,Vec3::Z*step.z]{
                    if room.walkable(room.eye+delta){room.eye+=delta;}
                }
            }
            if r.at.elapsed()>Duration::from_secs(22){r.path.clear();}
        }
        let y=if eye.y<1.24 {1.06} else {1.58};
        room.eye.y+=(y+entry_level::eye_offset(room.eye.x,room.eye.z)-room.eye.y)*(dt*10.).min(1.);
    }
    let delay=if std::env::var_os("OPENANI_QUICK152").is_some(){if r.index==0 {5}else{1}}else if r.index==0 {if std::env::var_os("OPENANI_ACCEPT_AFTER_VIDEO").is_some(){24}else{30}} else if std::env::var_os("OPENANI_ACCEPT_AFTER_VIDEO").is_some(){12}else{2};
    let delay=if !walking && r.index==0 && std::env::var_os("OPENANI_QA_PERF").is_some(){
        match std::env::var("OPENANI_QA_CAPTURE_SECONDS280").as_deref(){Ok("42")=>42,Ok("18") if cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()=>18,Ok("24") if cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()=>24,_=>delay}
    }else{delay};
    if r.index==0 && !r.pending && r.at.elapsed()>=Duration::from_secs(2)
        && std::env::var("OPENANI_QA_KITCHEN_VIEW").as_deref()==Ok("kitchen-stress145"){
        static TIMINGS:OnceLock<std::sync::Mutex<(Instant,Vec<f32>)>>=OnceLock::new();
        let mut t=TIMINGS.get_or_init(||std::sync::Mutex::new((Instant::now(),Vec::new()))).lock().unwrap();
        let now=Instant::now();
        let dt=(now-t.0).as_secs_f32()*1000.;
        t.0=now;
        if dt>0.1{t.1.push(dt);}
        if r.at.elapsed()>=Duration::from_secs(delay) && !t.1.is_empty(){
            let times=&mut t.1;
            times.sort_by(f32::total_cmp);
            eprintln!("STRESS145 frames={} average_fps={:.1} median_ms={:.2} p95_ms={:.2}",times.len(),
                times.len() as f32*1000./times.iter().sum::<f32>(),times[times.len()/2],times[times.len()*95/100]);
        }
    }
    if !r.pending && r.path.is_empty() && r.at.elapsed()>=Duration::from_secs(delay)
        && (!require_exact_size || r.stable_at.is_some_and(|t|t.elapsed()>=Duration::from_secs(delay)))
        && ctx.input(|i|i.viewport().minimized!=Some(true) && i.screen_rect().is_positive()){
        if walking {
            if let Ok(mut log)=std::fs::OpenOptions::new().append(true).create(true).open(out.join("landed.txt")){
                use std::io::Write;
                let _=writeln!(log,"{} eye {:.5} {:.5} {:.5} target {:.5} {:.5}",label,room.eye.x,room.eye.y,room.eye.z,eye.x,eye.z);
            }
        }
        if let Ok(mode)=std::env::var("OPENANI_QA_NOTICE116"){
            if std::env::var_os("OPENANI_QA_NOTICE116_HIDE_HINTS").is_some(){room.show_interaction_hints=false;}
            room.seed_status_notice116(&mode);
            eprintln!("NOTICE116_VIEW {mode} theme={} hints={}",room.hint_theme113,room.show_interaction_hints);
        }
        if let Ok(mode)=std::env::var("OPENANI_QA_LAMP117"){
            if mode=="drag"{
                room.task_lamp.adjust(egui::vec2(0.30,-0.08));
                room.task_lamp.dragging=true;
                room.task_lamp.reach=1.;
            }
            eprintln!("DESK_LAMP117_VIEW {mode} hit={}",room.target()==Some(Object::Lamp));
        }
        if super::small346(){
            eprintln!("REGRESS352 screenshot requested: shot={} ready_ms={:?} stable_ms={:?}",r.index,
                r.first_ready352.map(|t|t.elapsed().as_millis()),r.stable_at.map(|t|t.elapsed().as_millis()));
            render::REQUEST346.store(true,std::sync::atomic::Ordering::Relaxed);
        }
        else{ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));}
        r.pending=true;
        if require_exact_size {r.capture_deadline=Some(Instant::now()+Duration::from_secs(4));}
    }
    ctx.request_repaint_after(Duration::from_millis(12));
    if let Ok(values)=std::env::var("OPENANI_QA_CURTAIN_FABRIC"){
        let pair=values.split(',').nth(r.index).or_else(||values.split(',').next());
        if let Some(pair)=pair {
            if let Some((bed,hall))=pair.split_once(':'){
                if let (Ok(bed),Ok(hall))=(bed.parse::<u8>(),hall.parse::<u8>()){
                    room.decor.preview_curtain_fabrics(bed,hall);
                }
            }else if let Ok(id)=pair.parse::<u8>() {room.decor.preview_curtain_fabrics(id,id);}
        }
    }
    if let Ok(value)=std::env::var("OPENANI_QA_APPLIANCE_ENAMEL"){
        if value=="panel"{room.decor.preview_appliance_enamel(r.index,true);return Some(room.decor.camera(ctx.screen_rect()));}
        else if let Ok(id)=value.parse::<usize>(){room.decor.preview_appliance_enamel(id,false);}
    }
    if let Ok(value)=std::env::var("OPENANI_QA_KITCHEN_PALETTE"){
        if value=="panel" {
            room.decor.preview_kitchen(r.index,true);
            return Some(room.decor.camera(ctx.screen_rect()));
        }
        if let Ok(id)=value.parse::<usize>() {room.decor.preview_kitchen(id,false);}
    }
    let after_video147=r.index>0 && std::env::var_os("OPENANI_ACCEPT_AFTER_VIDEO").is_some();
    if after_video147 {
        static CLOSE147:OnceLock<()>=OnceLock::new(); static REBENCH147:OnceLock<()>=OnceLock::new();
        CLOSE147.get_or_init(||{room.phone.video.leave();room.phone.held=false;room.pointer=control::Mode::Look;
          room.seat=None;room.on_bed=false;room.sitting=0.;room.recline=0.;eprintln!("ACCEPT147 closed video same process");});
        if r.at.elapsed()>Duration::from_secs(3){REBENCH147.get_or_init(||{room.benchmark_start();eprintln!("ACCEPT147 started same-process recovery sample");});}
    }
    if let Some(preview)=std::env::var("OPENANI_QA_ROOM63").ok().filter(|_|!after_video147){
        if preview=="atelier" {
            room.decor.preview(r.index);
            return Some(room.decor.camera(ctx.screen_rect()));
        }
        if preview=="rest" || preview=="phone" || preview=="phone-video" {
            room.seat=Some(Object::Bed);room.hips=PILLOW_HIPS;room.recline=1.;room.on_bed=true;room.sitting=1.;
            room.duvet=1.;room.bed_turn=if preview=="rest" {[0.,1.,-1.,2.][r.index]}else{std::env::var("OPENANI_QA_PHONE147_POSE").ok().and_then(|s|s.parse::<f32>().ok()).unwrap_or(0.).clamp(-2.,2.)};
            room.bed_goal=room.bed_turn;
            room.eye=room.bed_eye();
            room.pitch= -0.31;
            room.yaw= -0.18-1.24*(room.bed_turn*std::f32::consts::FRAC_PI_2).sin();
            if preview=="phone" || preview=="phone-video" {
                if let Ok(mode)=std::env::var("OPENANI_RECIPES"){room.kitchen.galley.recipes=true;if mode=="snacks"{room.kitchen.galley.page=4;}}
                room.phone.held=true;room.phone.focus=1.;room.pointer=control::Mode::Phone;
                if std::env::var_os("OPENANI_QA_PHONE147_LEFT").is_some(){room.phone.hand=HandSide::Left;}
                if std::env::var_os("OPENANI_QA_PHONE147_UNCOVERED").is_some(){room.duvet=0.;room.covered=false;}
                if let Some(f)=std::env::var("OPENANI_QA_PHONE147_FOCUS").ok().and_then(|s|s.parse::<f32>().ok()){
                    room.phone.focus=f.clamp(0.,1.);
                }
                let video=preview=="phone-video" || r.index>0;
                room.phone.video.visible=video;room.phone.turn=if video {1.}else{0.};
                room.phone.zoom=if preview=="phone-video" {r.index>0}else{r.index==2};
                room.phone.zoom_ease147=if video && !room.phone.zoom {1.}else{0.};
                #[cfg(feature="room-dev")]
                if std::env::var("OPENANI_QA_PHONE_BOUNCE146_FROZEN").as_deref()==Ok("1") {
                    // One persistent pose and one fixed texture per four-shot native62 process.
                    // per-color: OFF, ON, OFF repeat, live receiver-ID debug mask.
                    render::phone_bounce_live146::set_case(r.index);
                    room.clock=0.; room.home.lights=[false;4]; room.ceiling=false;
                    room.phone.video.visible=std::env::var_os("OPENANI_QA_PROOF_REAL_LATCH").is_some(); room.phone.turn=1.;
                    room.phone.focus=0.92; room.phone.zoom=false; room.phone.zoom_ease147=0.;
                    if r.pending {
                        let mat=room.phone_pose().0.to_cols_array();
                        eprintln!("PHONE_BOUNCE146_FROZEN frame={} pose={} cover={} eye={:?} model={:?}",r.index,room.bed_turn,room.duvet,room.eye,mat);
                    }
                }
                if preview=="phone-video" {room.phone.video.qa_start_video();} if preview=="phone-video" && r.pending { eprintln!("ACCEPT147 phone glass picture={} focus={} zoom={}", room.phone.video.picture().is_some(),room.phone.focus,room.phone.zoom); }
            }
            return Some(room.chess.camera(room.eye,room.rotation(),room.phone.fov(65.89f32.to_radians(),aspect,room.bed_phone147()),aspect));
        }
    }
    if let Ok(mode)=std::env::var("OPENANI_QA_COOKBOOK119"){
        if let Some(camera)=recipe_hud::cookbook_camera119(room,&mode,aspect){return Some(camera);}
    }
    let eye=if walking { room.eye } else { eye };
    let (eye,target)=if !walking {
        if let Ok(mode)=std::env::var("OPENANI_QA_RECIPE_HUD"){
            if recipe_hud::screenshot(room,&mode){
                let (eye,target)=if recipe_hud::kitchen_bounds(eye){(eye,target)}
                    else{recipe_hud::qa_camera(&mode)};
                room.eye=eye;
                (eye,target)
            }else{(eye,target)}
        }else{(eye,target)}
    }else{(eye,target)};
    let (eye,target)=if !walking{
        std::env::var("OPENANI_QA_KITCHEN_VIEW").ok().and_then(|mode|fridge_stock::qa_camera(&mode)).unwrap_or((eye,target))
    }else{(eye,target)};
    if let Some(mode)=std::env::var("OPENANI_QA_KITCHEN_VIEW").ok().filter(|_|!walking) {
        room.eye=eye;
        if mode.starts_with("board178-held:") || mode.starts_with("drink-") || mode.starts_with("carry-") || mode.starts_with("snack-carry-") || mode.ends_with("-sip") && mode.starts_with("appliance-") {
            let ray=(target-eye).normalize_or_zero();room.yaw=(-ray.x).atan2(-ray.z);room.pitch=ray.y.asin();
        }
    }
    let (eye,target)=if !walking{
        std::env::var("OPENANI_QA_KITCHEN_VIEW").ok()
            .and_then(|mode|guest::screenshot109(room,&mode,r.index)).unwrap_or((eye,target))
    }else{(eye,target)};
    if let Ok(mode)=std::env::var("OPENANI_QA_CONTROL118_VIEW"){
        if let Some(camera)=drag109::camera118(room,&mode,aspect){return Some(camera);}
    }
    if std::env::var("OPENANI_QA_FLIGHT329").as_deref()==Ok("1") &&
        std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some() {
        let direction=(target-eye).normalize_or_zero();
        let f=flight::Flight::new(eye,(-direction.x).atan2(-direction.z),direction.y.asin().clamp(-1.55,1.55));
        room.flight=Some(f);
        static WITNESS:OnceLock<()>=OnceLock::new();
        WITNESS.get_or_init(||eprintln!("FLIGHT329 fixture eye={:?} yaw={} pitch={}",f.eye.to_array(),f.yaw,f.pitch));
        return Some((f.eye,Mat4::perspective_rh_gl(65.89f32.to_radians(),aspect,0.035,96.)*Mat4::look_to_rh(f.eye,f.rotation()*Vec3::NEG_Z,Vec3::Y)));
    }
    Some((eye,Mat4::perspective_rh_gl(65.89f32.to_radians(),aspect,0.035,96.) * Mat4::look_at_rh(eye,target,Vec3::Y)))
}
#[cfg(feature = "room-dev")]
fn walk_qa_path(room:&Room, wanted:Vec3)->Vec<Vec3>{
    use std::collections::VecDeque;
    const NX:usize=101;
    const NZ:usize=68;
    const STEP:f32=0.09;
    let point=|i:usize|vec3(-3.8+(i%NX) as f32*STEP,room.eye.y,3.19+(i/NX) as f32*STEP);
    let mut open=vec![false;NX*NZ];
    for (i,allowed) in open.iter_mut().enumerate(){*allowed=room.walkable(point(i));}
    let pick=|pos:Vec3, pred:&dyn Fn(usize)->bool|{
        (0..open.len()).filter(|i|pred(*i)).min_by(|a,b|point(*a).distance_squared(pos).total_cmp(&point(*b).distance_squared(pos)))
    };
    let Some(start)=pick(room.eye,&|i|open[i]) else{return Vec::new()};
    let mut prev=vec![usize::MAX;open.len()]; prev[start]=start;
    let mut frontier=VecDeque::from([start]);
    while let Some(i)=frontier.pop_front(){
        let x=(i%NX) as isize; let z=(i/NX) as isize;
        for (a,b) in [(x+1,z),(x-1,z),(x,z+1),(x,z-1)]{
            if a<0 || a>=NX as isize || b<0 || b>=NZ as isize{continue;}
            let j=b as usize*NX+a as usize;
            if open[j] && prev[j]==usize::MAX { prev[j]=i; frontier.push_back(j); }
        }
    }
    let Some(mut i)=pick(wanted,&|i|prev[i]!=usize::MAX) else{return Vec::new()};
    let mut out=vec![point(i)];
    while i!=start {i=prev[i];out.push(point(i));}
    out
}


#[cfg(test)]
mod empty_room_tests {
    use super::*;

    // This is not a GPU benchmark. It proves the sole skipped collision query
    // cannot affect either eye bits or sequential X/Z resolution.
    #[test]
    fn walk_axis376_unchanged_bits_and_query_elision() {
        use std::cell::Cell;
        let bits=|v:Vec3|v.to_array().map(f32::to_bits);
        let eye=vec3(1.,1.58,2.);
        let calls=Cell::new(0);
        assert_eq!(bits(walk_axis376(eye,Vec3::ZERO,|_|{calls.set(calls.get()+1);false})),bits(eye));
        assert_eq!(calls.get(),0);
        // Nonzero sub-ULP increments may also round to an identical eye.
        assert_eq!(bits(walk_axis376(eye,vec3(f32::EPSILON*0.125,0.,0.),|_|panic!("identical bits queried"))),bits(eye));
        for eye in [vec3(-0.,1.58,0.),vec3(0.,-0.,-0.),vec3(1.,1.58,2.)] {
            for d in [Vec3::ZERO,vec3(-0.,0.,-0.),vec3(0.02,0.,0.),vec3(0.,0.,-0.02)] {
                for accept in [false,true] {
                    let expected=if accept{eye+d}else{eye};
                    let seen=Cell::new(0);
                    let result=walk_axis376(eye,d,|_|{seen.set(seen.get()+1);accept});
                    assert_eq!(bits(result),bits(expected));
                    assert_eq!(seen.get(),usize::from(bits(eye+d)!=bits(eye)));
                }
            }
        }
    }

    #[test]
    fn walk_axis376_actual_room_old_new_bit_exact() {
        let bits=|v:Vec3|v.to_array().map(f32::to_bits);
        let points=[vec3(4.57,1.58,3.84),vec3(3.02,1.58,4.93),vec3(-1.80,1.58,5.60),
            vec3(-1.87,1.58,4.14),vec3(1.12,1.58,2.13),vec3(-1.13,1.06,0.32),
            vec3(5.34,1.58,5.65),vec3(3.55,1.58,5.46),vec3(0.,1.58,3.)];
        let steps=[Vec3::ZERO,vec3(0.03,0.,0.),vec3(-0.03,0.,0.),vec3(0.,0.,0.03),
            vec3(0.,0.,-0.03),vec3(0.03,0.,-0.03),vec3(-0.07,0.,0.07),vec3(0.1,0.,0.1)];
        for (opened,resident) in [(false,false),(true,false),(true,true),(false,true)] {
            let fixture=|| { let mut r=Room::default(); r.has_resident=resident; r.home.open=[opened;2];
                r.home.tick_doors(10.);r.kitchen.doors=if opened{[1.;2]}else{[0.;2]};r.closet_right_slide=if opened{1.}else{0.};r };
            let mut old=fixture();let mut new=fixture();
            for point in points { for step in steps {
                old.eye=point;new.eye=point;
                for delta in [Vec3::X*step.x,Vec3::Z*step.z] {
                    if old.walkable(old.eye+delta){old.eye+=delta;}
                    new.eye=walk_axis376(new.eye,delta,|p|new.walkable(p));
                    assert_eq!(bits(old.eye),bits(new.eye),"point={point:?} step={step:?} delta={delta:?} opened={opened} resident={resident}");
                }
                assert_eq!(old.eye.distance(point).to_bits(),new.eye.distance(point).to_bits());
            }}
        }
    }

    #[test]
    fn no_phantom_resident_before_avatar_import() {
        let mut room = Room::default();
        let residents = |r: &Room| r.volumes().filter(|(obj, _, _)| *obj == Object::Resident).count();
        let empty_count = room.volumes().count();
        assert_eq!(residents(&room), 0);
        assert!(room.available(Object::Resident).is_empty());
        assert!(!room.resident_available());
        assert!(room.sofa_choices().contains(&Action::Sit));
        assert!(!room.sofa_choices().contains(&Action::Lie));
        room.seat = Some(Object::Sofa);
        assert!(room.sofa_choices().contains(&Action::WatchTv));
        room.seat = Some(Object::Bed);
        assert!(room.available(Object::Bed).contains(&Action::LieAlone));
        assert!(!room.available(Object::Bed).contains(&Action::Lie));

        room.seat = None;
        room.has_resident = true;
        assert_eq!(residents(&room), 1);
        assert_eq!(room.volumes().count(), empty_count + 1);
        assert!(room.sofa_choices().contains(&Action::Lie));
    }
}

#[cfg(feature = "room-dev")]
mod route_perf115;
#[cfg(feature = "room-dev")]
mod dynamic418;

#[cfg(feature="room-dev")]
mod qa118_digital;

#[cfg(feature="room-dev")]
mod qa118_home;

#[cfg(feature="room-dev")]
mod qa123_cook;

#[cfg(feature="room-dev")]
impl Room {
    fn accept_route147(&mut self){ use std::sync::OnceLock;
        static SEED:OnceLock<()>=OnceLock::new();
        SEED.get_or_init(||{self.seat=Some(Object::Chair);self.sitting=1.;self.hips=self.chair_hips();self.eye=vec3(0.,1.27,self.chair_pos().z);});
        let path=std::env::var("OPENANI_ROUTE147").unwrap();let phase=std::fs::read_to_string(&path).unwrap_or_default();
        let phase=phase.trim();let aiming=!self.pointer.phone()&&self.seat.is_none()&&self.motion.is_none()&&self.recline<0.015;
        let target=match phase{"phone"=>Some((Object::Phone,Action::TakePhone)),"bed"=>Some((Object::Bed,Action::LieAlone)),"slot"=>Some((Object::Desk,Action::SetPhone)),"chair"=>Some((Object::Chair,Action::Sit)),_=>None};
        if aiming && self.wheel.is_none() {if let Some((obj,_))=target {
            let at=match obj{Object::Phone=>self.phone.hit_box().0,Object::Desk=>phone::SPOTS[0].1+Vec3::Y*(0.087-phone::BASE),Object::Bed=>BED+vec3(0.18,0.24,-0.21),_=>self.chair_pos()+Vec3::Y*0.07};
            let points=if obj==Object::Bed{[BED+vec3(1.07,1.30,-0.10),BED+vec3(1.15,1.30,-0.21),BED+vec3(0.95,1.30,0.19),BED+vec3(1.11,1.30,-0.44)]}
            else{[at+vec3(0.,0.73,0.65),at+vec3(0.5,0.69,0.24),at+vec3(-0.32,0.64,0.47),at+vec3(0.18,0.52,0.31)]};
            for pos in points{self.eye=pos;let v=(at-pos).normalize();self.yaw=(-v.x).atan2(-v.z);self.pitch=v.y.asin();if self.target()==Some(obj){break;}}
        }}
        if phase=="video"&&self.pointer.phone(){static VID:OnceLock<()>=OnceLock::new();VID.get_or_init(||{self.phone.video.visible=true;self.phone.video.qa_start_video();});}
        let (aim,num,wheel)=target.map_or((false,0,false),|(obj,act)|(self.target()==Some(obj),self.actions(obj).iter().position(|a|a.action==act).map_or(0,|v|v+1),self.wheel==Some(obj)));
        let s=format!("phase={phase} chair={} bed={} stand={} held={} focus={} moving={} aimed={aim} num={num} wheel={wheel} captured={} covered={} turned={} lamp={} sleeping={} day={} frame={}",self.seat==Some(Object::Chair),self.seat==Some(Object::Bed)&&self.recline>0.98,self.seat.is_none()&&self.recline<0.015,self.phone.held,self.pointer.phone(),self.motion.is_some(),self.captured,self.covered,self.bed_goal>0.5,self.bedside_on115,self.sleep_fade>0.,matches!(self.time,crate::profile::RoomTime::Day),self.phone.video.picture().is_some());
        static LAST:OnceLock<std::sync::Mutex<String>>=OnceLock::new();let mut l=LAST.get_or_init(||std::sync::Mutex::new(String::new())).lock().unwrap();if *l!=s{eprintln!("ACCEPT_ROUTE {s}");let _=std::fs::write(format!("{path}.state"),&s);*l=s;}
    }
}
#[cfg(feature="room-dev")]
mod accept_phone_anim;

#[cfg(feature="room-dev")]
fn flow152(ctx:&egui::Context,r:&mut Room,out:&std::path::Path,sleep:bool){
    use std::{sync::{Mutex,OnceLock},time::Instant};
    static STATE:OnceLock<Mutex<(u8,Instant)>>=OnceLock::new();
    let mut state=STATE.get_or_init(||Mutex::new((0,Instant::now()))).lock().unwrap();
    let elapsed=state.1.elapsed().as_secs_f32();
    ctx.request_repaint();
    assert!(elapsed<18. || state.0==0,"Bedroom flow stalled at {} recline={} duvet={} focus={} seated={}",state.0,r.recline,r.duvet,r.phone.focus,r.seat.is_some());
    if r.motion.is_some() || (state.0!=9 && elapsed<0.15) {return;}
    match state.0 {
        0 if elapsed>1. => {
            r.seat=Some(Object::Chair);r.sitting=1.;r.hips=r.chair_hips();
            r.eye=vec3(0.,1.27,r.chair_pos().z);
            r.stand_requested=true;
        }
        1 if r.seat.is_none()=> {
            r.eye=vec3(-0.72,1.58,-1.48);
            r.act(Object::Phone,actions::Step::plain(Action::TakePhone),r.settings.gesture);
        }
        2 if r.phone.held=>{
            r.eye=vec3(BED.x+1.07,1.58,BED.z);r.yaw=1.570796;
            assert!(r.available(Object::Bed).contains(&Action::LieAlone));
            r.act(Object::Bed,actions::Step::plain(Action::LieAlone),r.settings.gesture);
        }
        3 if r.resting_solo() && r.duvet>0.99=>{r.covered=false;r.bed_goal=1.;}
        4 if r.duvet<0.01 && r.bed_turn==1.=>{r.covered=true;}
        5 if r.duvet>0.99=>r.open_phone(),
        6 if r.phone.focus>=1.=>{r.phone.video.visible=true;r.phone.video.qa_start_video();}
        7 if r.phone.video.playing() && r.phone.video.picture().is_some() && r.phone.zoom_ease147>0.99=>{
            r.phone.zoom=true;
        }
        8 if r.phone.zoom_ease147<0.01 && r.phone.turn>=1.=>{
            ctx.send_viewport_cmd(Cmd::Screenshot(egui::UserData::default()));
        }
        9=>{
            let Some(img)=ctx.input(|i|i.events.iter().find_map(|ev|if let egui::Event::Screenshot{image,..}=ev{Some(image.clone())}else{None})) else{return};
            let px=img.pixels.iter().flat_map(|x|x.to_array()).collect::<Vec<_>>();
            image::save_buffer(out.join("01-zoom.png"),&px,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8).unwrap();
            r.phone.zoom=false;
        }
        10 if r.phone.zoom_ease147>0.99=>{r.exit_monitor(ctx);r.bedside_on115=!r.bedside_on115;}
        11 if r.phone.focus==0. && !r.phone.video.visible=>{
            assert_eq!(r.sleep_fade,0.);
            if sleep{r.sleep_from=2.;r.time=crate::profile::RoomTime::Night;r.sleep_fade=0.001;}
        }
        12 if r.sleep_fade==0.=>{
            if sleep{assert!(r.time==crate::profile::RoomTime::Day);}
            r.stand_requested=true;
        }
        13 if r.seat.is_none() && r.recline<0.01=>{
            r.eye=vec3(-0.72,1.58,-1.48);
            r.act(Object::Desk,actions::Step::plain(Action::SetPhone),r.settings.gesture);
        }
        14 if !r.phone.held=>{
            r.eye=r.chair_pos()+vec3(0.46,1.58,0.31);
            r.act(Object::Chair,actions::Step::plain(Action::Sit),r.settings.gesture);
        }
        15 if r.seat==Some(Object::Chair)=>{
            eprintln!("BEDROOM152_FLOW_OK sleep={sleep}");
            ctx.send_viewport_cmd(Cmd::Close);
        }
        _=>return,
    }
    eprintln!("FLOW152 step={} elapsed={elapsed:.2}",state.0);
    state.0+=1;state.1=Instant::now();
}
