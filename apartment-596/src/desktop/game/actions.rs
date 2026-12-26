//! Data-only interactions. A running sequence owns its steps, so edits affect the next use.
use super::{Action, Object, Room, russian};
use super::super::icons::Icon;
use serde::Deserialize;

#[derive(Clone,Copy,PartialEq,Deserialize)]
#[serde(rename_all="snake_case")]
enum Target {
    Chair, Bed, Mug, Lamp, Ceiling, Curtain, Closet, Drawer, Window, Beanbag,
    Game, Book, Desk, CoffeeTable, Kit, Cigarette, Tower, Remote, BedCabinet,
}

impl Target {
    fn matches(self, obj: Object) -> bool {
        matches!((self,obj), (Self::Chair,Object::Chair) | (Self::Bed,Object::Bed)
            | (Self::Mug,Object::Mug) | (Self::Lamp,Object::Lamp)
            | (Self::Ceiling,Object::CeilingSwitch) | (Self::Tower,Object::Tower)
            | (Self::Remote,Object::Remote) | (Self::BedCabinet,Object::BedCabinet)
            | (Self::Curtain,Object::Curtain|Object::HallCurtain) | (Self::Closet,Object::Closet|Object::ClosetRight)
            | (Self::Drawer,Object::Drawer(_)) | (Self::Window,Object::Window(_))
            | (Self::Beanbag,Object::Beanbag(_)) | (Self::Game,Object::Game(_))
            | (Self::Book,Object::Book(_)) | (Self::Desk,Object::Desk)
            | (Self::CoffeeTable,Object::CoffeeTable) | (Self::Kit,Object::Kit(_))
            | (Self::Cigarette,Object::Cigarette))
    }

    fn accepts(self, motion: Action) -> bool {
        use Action::*;
        motion==Wait || match self {
            Self::Chair => matches!(motion,Sit|Stand|Pull|Push|ScootIn|ScootOut),
            Self::Bed => matches!(motion,Rest|Stand|Lie|LieAlone),
            Self::Mug => matches!(motion,Drink|Move|TakeCup),
            Self::Desk | Self::CoffeeTable | Self::BedCabinet => matches!(motion,SetCup|SetRemote),
            Self::Remote => motion==TakeRemote,
            Self::Beanbag => matches!(motion,Sit|Stand),
            Self::Game => matches!(motion,PlaceGame|StoreGame),
            Self::Book => motion==ReadBook,
            Self::Kit => matches!(motion,TakeKit|StowKit|TakeStick|Ignite|Snuff),
            Self::Cigarette => matches!(motion,Ignite|Inhale|Snuff),
            Self::Lamp | Self::Ceiling | Self::Tower => matches!(motion,On|Off),
            Self::Curtain | Self::Window | Self::Closet | Self::Drawer => matches!(motion,Open|Close),
        }
    }
}

#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Step {
    pub motion: Action,
    pub seconds: Option<f32>,
    pub sounds: Option<Vec<(f32,String)>>,
}

impl Step {
    pub fn plain(motion: Action) -> Self { Self { motion, seconds: None, sounds: None } }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    target: Target,
    actions: Vec<Definition>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    ru: String,
    en: String,
    icon: Option<Icon>,
    steps: Vec<Step>,
}

pub(super) struct Script {
    target: Target,
    first: Action,
    definition: Definition,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Choice {
    object: Object,
    pub action: Action,
    index: Option<usize>,
}

impl Choice {
    pub(super) fn target167(self)->Object{self.object}
    pub fn label(self, room: &Room) -> &str {
        if self.object==Object::BathFan203 {
            match (russian(),self.action){
                (true,Action::On)=>return "Включить вытяжку",
                (true,Action::Off)=>return "Выключить вытяжку",
                (false,Action::On)=>return "Turn on exhaust fan",
                (false,Action::Off)=>return "Turn off exhaust fan",
                _=>{},
            }
        }
        if self.object==Object::BathTowel204 && self.action==Action::RecoverTowel225{
            if let Some(s)=room.towel_hook_status258(){return s;}
        }
        if self.object==Object::BathWarmer222 {
            if let Some(s)=room.warmer_title222(self.action){return s;}
        }
        if self.object==Object::BathGlass203 && self.action==Action::Inspect{return if russian(){"Протереть"}else{"Wipe"};}
        if let Action::Scene(c)=self.action {return room.interactions.label(c);}
        if let Some(s)=room.water_label203(self.action){return s;}
        if let Object::BathKit204(i @ 0..=6)=self.object {
            let (ru,en)=room.bath_kit204_label(i);return if russian(){ru}else{en};
        }
        if let Object::BathDaily203(i @ 0..=2)=self.object {
            let (ru,en)=super::bathdaily203::LABEL[i];
            return if russian(){ru}else{en};
        }
        if self.object==Object::BathTowel204 && self.action==Action::AcceptTowel204{
            return if russian(){"Взять чистое банное полотенце"}else{"Take clean bath towel"};
        }
        if self.object==Object::BathLiner204 {
            return match (russian(),self.action){(true,Action::Open)=>"Сложить мешок",(true,_)=>"Вернуть мешок",
                (false,Action::Open)=>"Remove and fold liner",(false,_)=>"Return liner"};
        }
        if self.object==Object::BathHandset205 {
            return if room.water.handset205.holding(){
                if russian(){"Вернуть лейку"}else{"Return handset"}
            }else{
                if russian(){"Взять лейку"}else{"Take handset"}
            };
        }
        if self.object==Object::VanityTap192 {
            match self.action {
                Action::On=>return if russian(){"Открыть кран"}else{"Turn on basin tap"},
                Action::Off=>return if russian(){"Закрыть кран"}else{"Turn off basin tap"},
                _=>{}
            }
        }
        if self.object==Object::Shower && self.action==Action::Inspect {
            return if russian(){"Быстрый душ (7 с)"}else{"Quick rinse (7s)"};
        }
        if self.object==Object::Toilet {
            let labels=match self.action {
                Action::On=>Some(("Полный смыв","Full flush")),Action::Off=>Some(("Малый смыв","Half flush")),
                Action::Open=>Some(("Поднять крышку","Raise lid")),Action::Close=>Some(("Опустить крышку","Lower lid")),
                Action::Pull=>Some(("Поднять сиденье","Raise seat")),Action::Push=>Some(("Опустить сиденье","Lower seat")),
                _=>None,
            };
            if let Some((ru,en))=labels{return if russian(){ru}else{en};}
        }
        if matches!(self.object,Object::Monitor(_)) {
            match self.action {
                Action::Stop=>return if russian(){"Остановить трансляцию"}else{"Stop sharing"},
                Action::Off=>return if russian(){"Выключить экран"}else{"Turn off screen"},
                _=>{}
            }
        }
        if self.action==Action::Lie && room.seat==Some(Object::Sofa) && room.recline>=1. {
            return room.interactions.label(super::interactions::Command::SofaInvite);
        }
        if self.action==Action::Soak && room.resident.rest.is_some_and(|s|s.bath()) {
            return if russian() {"Присоединиться"} else {"Join in"};
        }
        if let Object::BarFlavor(i)=self.object{return room.flavor_label(i);}
        if let Object::FridgeNote(i)=self.object {
            let checked=room.kitchen.shopping_note & (1<<i)!=0;
            return match (russian(),checked) {
                (true,false)=>"Отметить",(true,true)=>"Снять отметку",
                (false,false)=>"Check off",(false,true)=>"Uncheck",
            };
        }
        if room.guest_context_action109(self.object)==Some(self.action) {
            match self.action {
                Action::OfferMeal=>return if russian(){"Подать блюдо"}else{"Serve dish"},
                Action::OfferDrink=>return if russian(){"Подать напиток"}else{"Serve drink"},
                _=>{}
            }
        }
        if let Some(label)=room.kitchen_label(self.object,self.action){return label;}
        let Some(i) = self.index else { return self.action.label() };
        let text = &room.scripts[i].definition;
        if russian() { &text.ru } else { &text.en }
    }

    pub fn icon(self, room: &Room) -> Option<Icon> {
        self.index.and_then(|i| room.scripts[i].definition.icon)
    }
}

pub(super) fn append(scripts: &mut Vec<Script>, bytes: &[u8]) -> Result<(),String> {
    let File { target,actions } = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    for definition in actions {
        let name = &definition.en;
        if definition.ru.trim().is_empty() || name.trim().is_empty() || definition.steps.is_empty() {
            return Err("actions require ru, en and nonempty steps".into());
        }
        for step in &definition.steps {
            if !target.accepts(step.motion) { return Err(format!("{name}: incompatible motion")); }
            if step.seconds.is_some_and(|s| !s.is_finite() || s<0.01) {
                return Err(format!("{name}: invalid seconds"));
            }
            if let Some(cues) = &step.sounds {
                let seconds = step.seconds.ok_or_else(|| format!("{name}: specify seconds with sounds"))?;
                if cues.iter().any(|(t,key)| !(0.0..=seconds).contains(t) || key.trim().is_empty()) {
                    return Err(format!("{name}: sound outside step or missing cue name"));
                }
            }
        }
        let first = definition.steps.iter().map(|s| s.motion).find(|a| *a!=Action::Wait).unwrap_or(Action::Wait);
        if scripts.iter().any(|s| s.target==target && s.definition.en==*name) {
            return Err(format!("{name}: duplicate action for this target"));
        }
        scripts.push(Script { target,first,definition });
    }
    Ok(())
}

#[cfg(not(feature="room-dev"))]
pub(super) fn initial() -> Vec<Script> {
    let files: &[(&str,&[u8])] = include!(concat!(env!("OUT_DIR"),"/room_actions.rs"));
    let mut scripts = Vec::new();
    for (name,data) in files {
        if let Err(e) = append(&mut scripts,data) { eprintln!("Room action {name}: {e}"); }
    }
    scripts
}

#[cfg(feature="room-dev")]
pub(super) fn initial() -> Vec<Script> { Vec::new() }

impl Room {
    pub(super) fn actions(&self, obj: Object) -> Vec<Choice> {
        if obj==Object::Toilet && self.seat.is_none(){
            return self.wc_actions254().into_iter().map(|action|Choice{object:obj,action,index:None}).collect();
        }
        let (exclusive,scene)=self.scene_actions(obj);
        let scene=scene.into_iter().map(|action|Choice{object:obj,action,index:None});
        if exclusive {return scene.collect();}
        let allowed = self.available(obj);
        let mut choices = Vec::new();
        for (i,s) in self.scripts.iter().enumerate() {
            if obj==Object::Mug && (self.drink.held || self.drink.place!=super::placement::Surface::Desk || self.drink.service.is_some()) {
                continue;
            }
            if s.target.matches(obj) && (s.first==Action::Wait || allowed.contains(&s.first)) {
                choices.push(Choice { object:obj,action:s.first,index:Some(i) });
            }
        }
        // Native controls (including all monitor operations) stay available when
        // a pack has no definition for them. Space always has a safe stand-up.
        for action in allowed {
            if !choices.iter().any(|c| c.action==action) {
                choices.push(Choice { object:obj,action,index:None });
            }
        }
        choices.extend(scene);
        // A seat and the item in the player's hand share one wheel, but
        // each motion still targets its own object and uses its own hand.
        if self.seat==Some(obj) {
            if let Some(item)=self.held_item() {
                choices.extend(self.available(item).into_iter().map(|action|
                    Choice {object:item,action,index:None}));
            }
        }
        choices
    }

    pub(super) fn choose(&mut self, choice: Choice) {
        let obj=choice.object;
        if obj==Object::Toilet && self.seat.is_none()
            && (self.target()!=Some(obj) || !self.wc_actions254().contains(&choice.action)){return;}
        if obj==Object::BathLiner204{
            if choice.action==(if self.bath_liner204.stowed(){Action::Close}else{Action::Open}){self.bath_liner204_do();}
            return;
        }
        if let Object::BathKit204(i)=obj {self.bath_kit204_act(i,choice.action);return;}
        if let Object::BathDaily203(i)=obj {
            if choice.action==Action::Inspect {self.bath_daily203_do(i);}
            return;
        }
        if let Action::Scene(c)=choice.action {self.scene_command(obj,c);return;}
        self.steps.clear();
        if let Some(i) = choice.index {
            self.steps.extend(self.scripts[i].definition.steps.iter().cloned());
            self.continue_action(obj, self.settings.gesture);
        } else {
            self.kitchen_choice(obj,choice.action);
        }
    }

    pub(super) fn continue_action(&mut self, obj: Object, gesture: super::settings::Gesture) {
        let Some(step) = self.steps.pop_front() else { return };
        if step.motion!=Action::Wait && !self.available(obj).contains(&step.motion) {
            self.steps.clear();
            self.notice(if russian() { "Действие прервано. Проверь положение предмета." }
                        else { "Action interrupted. Check the object position." }.into());
            return;
        }
        self.act(obj, step, gesture);
    }

    pub(super) fn play_cues(&self, obj: Object, prev: f32, now: f32) {
        let Some(audio) = &self.audio else { return };
        let Some(cues) = self.motion.as_ref().and_then(|m| m.sounds.as_ref()) else { return };
        let position = match obj {
            Object::Mug => self.cup(), Object::Chair => self.chair_pos(),
            Object::Bed => self.hips+super::Vec3::Y*0.62, Object::Drawer(i) => self.drawer(i),
            Object::Lamp => super::LAMP, Object::CeilingSwitch => super::WALL_SWITCH,
            Object::Light(i) => super::home::SWITCHES[i].0,
            Object::Tower => super::POWER_BUTTON,
            Object::Closet | Object::ClosetRight | Object::WardrobeShoe | Object::WardrobeValet => self.wardrobe_grip(obj),
            Object::Curtain => super::WINDOW, Object::Window(i) => self.window_grip(i),
            Object::HallCurtain => self.home.curtain_grip(self.eye.x),
            Object::Beanbag(i) => super::BAGS[i]+super::Vec3::Y*0.32,
            Object::Game(i) => self.game_pose(i).w_axis.truncate(),
            Object::Book(i) => self.book_pose(i).w_axis.truncate(),
            Object::Remote => self.remote_pose().w_axis.truncate(),
            Object::Desk | Object::CoffeeTable | Object::BedCabinet => {
                if self.remote.held { self.remote_pose().w_axis.truncate() } else { self.cup() }
            }
            Object::Kit(i) => self.smoking_pose().0[i].w_axis.truncate(),
            Object::Cigarette => self.smoking_pose().1.w_axis.truncate(),
            _ => return,
        };
        for (t,name) in cues {
            if (*t>prev || (*t==0. && prev==0.)) && *t<=now && now>prev {
                audio.play(name,position);
            }
        }
    }
}
