use super::{Action,Anchor,Controller,Object,Room,Offer,russian};
use crate::ui::icons::Icon;

#[derive(Default,Copy,Clone,PartialEq)]
pub(super) enum Page { #[default] Root, SofaInvite, Scenes(usize), Confirm(usize), Phases(usize) }

#[derive(Copy,Clone,PartialEq)]
pub(in crate::ui::game) enum Command {
    Catalog, Select(usize), Start(usize), Ask(usize), Accept, Decline,
    Phases, Change(usize), Faster, Slower, Finish, Stop, Next, Previous, Back, Tv, SofaInvite,
}

fn tr(ru:&'static str,en:&'static str)->&'static str {if russian() {ru} else {en}}
const PER_PAGE:usize=5;

impl Controller {
    pub(in crate::ui::game) fn menu_glyph(&self, command: Command) -> (Icon, u8) {
        use Command::*;
        let icon = match command {
            Catalog => Icon::Scenes,
            Select(i) => {
                let Some(scene) = self.library.entries.get(i) else { return (Icon::Scenes, 0) };
                match scene.id.as_str() {
                    "standing_hug" | "bed_hug" | "sofa_hug" => Icon::Hug,
                    "back_hug" | "bath_hug" => Icon::BackHug,
                    "crouch" => Icon::Crouch,
                    "wash_back" => Icon::Soap,
                    _ => match scene.anchor {
                        Anchor::Bed => Icon::Bed,
                        Anchor::Sofa | Anchor::SofaLap => Icon::Sofa,
                        Anchor::Chair => Icon::Armchair,
                        Anchor::Bath => Icon::Bath,
                        Anchor::Player | Anchor::Floor | Anchor::Touch => Icon::Pose,
                    },
                }
            }
            Start(_) => Icon::Play,
            Ask(_) => Icon::Comment,
            Accept => Icon::Check,
            Decline => Icon::Close,
            Phases => Icon::Phases,
            Change(_) => Icon::Swap,
            Faster => Icon::FastForward,
            Slower => return (Icon::FastForward, 2),
            Finish => Icon::Finish,
            Stop => Icon::Stop,
            Next => return (Icon::Chevron, 3),
            Previous => return (Icon::Chevron, 1),
            Back => Icon::Return,
            Tv => Icon::Tv,
            SofaInvite => Icon::Lean,
        };
        (icon, 0)
    }

    pub(in crate::ui::game) fn title(&self)->Option<String> {
        if let Some(offer)=&self.offer {
            let name=self.library.entries.get(offer.index)?.name.text(russian());
            let prefix=if offer.from_player {tr("Ожидаем ответ","Awaiting reply")} else {tr("Предложение","Invitation")};
            return Some(format!("{prefix} · {name}"));
        }
        if let Some(a)=&self.active {
            let name=a.time.scene.name.text(russian());
            let state=if !a.started {tr("Подход","Approach")} else if a.time.closing {tr("Выход","Leaving")}
                else {a.time.state().name.as_ref().map_or(a.time.key.as_str(),|v|v.text(russian()))};
            return Some(if a.time.scene.tempo { format!("{name} · {state} · {:.2}×",a.time.speed) }
                else { format!("{name} · {state}") });
        }
        if let Page::Confirm(i)=self.menu {return Some(self.library.entries.get(i)?.name.text(russian()).into());}
        if matches!(self.menu,Page::Scenes(_)) {return Some(tr("Сцены","Scenes").into());}
        if self.menu==Page::SofaInvite {return Some(self.label(Command::SofaInvite).into());}
        None
    }

    pub(in crate::ui::game) fn label(&self,command:Command)->&str {
        use Command::*;
        match command {
            Catalog=>tr("Сцены","Scenes"),
            Select(i)=>self.library.entries.get(i).map_or("…",|s|s.name.text(russian())),
            Start(i) if self.library.entries.get(i).is_some_and(|s|s.adults)=>tr("Оба 18+ · начать","Both 18+ · start"),
            Start(_)=>tr("Начать","Start"),
            Ask(_)=>tr("Предложить","Offer"),
            Accept=>tr("Принять","Accept"), Decline=>tr("Отказаться","Decline"),
            Phases=>tr("Сменить фазу","Change phase"),
            Change(i)=>self.active.as_ref().and_then(|a|{
                let key=a.time.state().links.get(i)?;
                Some(a.time.scene.states[key].name.as_ref().map_or(key.as_str(),|n|n.text(russian())))
            }).unwrap_or("…"),
            Faster=>tr("Быстрее","Faster"),Slower=>tr("Медленнее","Slower"),
            Finish=>tr("Завершить","Finish"),Stop=>tr("Прервать","Stop now"),
            Next=>tr("Ещё","More"),Previous=>tr("Предыдущие","Previous"),Back=>tr("Назад","Back"),
            Tv=>tr("Телевизор","Television"),
            SofaInvite=>tr("Позвать полежать","Invite to relax"),
        }
    }
}

impl Room {
    fn at_scene(&self,obj:Object,i:usize)->bool {
        let scene=&self.interactions.library.entries[i];
        let anchor=scene.anchor;
        if scene.paired && matches!(obj,Object::Resident|Object::Door(_)) {return false;}
        let here=match anchor {
            Anchor::Player|Anchor::Floor=>obj==Object::Resident,
            Anchor::Chair=>obj==Object::Chair || obj==Object::Resident,
            Anchor::Sofa|Anchor::SofaLap=>obj==Object::Sofa || obj==Object::Resident,
            Anchor::Bed=>obj==Object::Bed || obj==Object::Resident,
            Anchor::Bath=>matches!(obj,Object::Bath|Object::Door(1)),
            Anchor::Touch=>false,
        };
        here && self.eligible(i)
    }

    pub(in crate::ui::game) fn scene_actions(&self,obj:Object)->(bool,Vec<Action>) {
        use Command::*;
        let c=&self.interactions;
        let mut choices=Vec::new();
        let page=|choices:&mut Vec<Command>,items:Vec<Command>,n:usize|{
            let first=n*PER_PAGE;
            choices.extend(items.iter().copied().skip(first).take(PER_PAGE));
            if n>0 {choices.push(Previous);}
            if first+PER_PAGE<items.len() {choices.push(Next);}
            choices.push(Back);
        };
        let exclusive=if let Some(offer)=&c.offer {
            if !offer.from_player {choices.push(Accept);}
            choices.push(Decline);
            true
        } else if let Some(a)=&c.active {
            if let Page::Phases(n)=c.menu {
                page(&mut choices,(0..a.time.state().links.len()).map(Change).collect(),n);
            } else {
                if a.started && !a.time.closing {
                    if !a.time.state().links.is_empty() {choices.push(Phases);}
                    if a.time.scene.tempo {
                        if a.time.speed<2. {choices.push(Faster);}
                        if a.time.speed>0.5 {choices.push(Slower);}
                    }
                    if self.seat==Some(Object::Sofa) {choices.push(Tv);}
                    choices.push(Finish);
                }
                choices.push(Stop);
            }
            true
        } else if c.menu==Page::SofaInvite && obj==Object::Sofa {
            return (true,vec![Action::OnShoulder,Action::AtFeet,Action::Scene(Back)]);
        } else if let Page::Confirm(i)=c.menu {
            if c.library.entries.get(i).is_some_and(|s|self.at_scene(obj,i) && s.shared)
                && self.apartment.can_ask() {choices.push(Ask(i));}
            choices.extend([Start(i),Back]);
            true
        } else if let Page::Scenes(n)=c.menu {
            page(&mut choices,(0..c.library.entries.len()).filter(|&i|self.at_scene(obj,i)).map(Select).collect(),n);
            true
        } else {
            if matches!(obj,Object::Resident|Object::Sofa|Object::Bed|Object::Chair|Object::Bath|Object::Door(1))
                && (0..c.library.entries.len()).any(|i|self.at_scene(obj,i)) {choices.push(Catalog);}
            false
        };
        let mut actions:Vec<_>=choices.into_iter().map(Action::Scene).collect();
        if let Some(i)=actions.iter().position(|a|*a==Action::Scene(Tv)) {
            if let Some(action)=self.guest_action() {actions.insert(i+1,action);}
        }
        (exclusive,actions)
    }

    pub(in crate::ui::game) fn scene_command(&mut self,obj:Object,command:Command) {
        use Command::*;
        let page=self.interactions.menu;
        let next=match command {
            SofaInvite=>Some(Page::SofaInvite),
            Catalog=>Some(Page::Scenes(0)),Phases=>Some(Page::Phases(0)),
            Next|Previous=>{
                let shift=|n:usize|if command==Next {n+1} else {n.saturating_sub(1)};
                match page {
                    Page::Scenes(n)=>Some(Page::Scenes(shift(n))),
                    Page::Phases(n)=>Some(Page::Phases(shift(n))),
                    _=>None,
                }
            }
            Back=>Some(if matches!(page,Page::Confirm(_)) {Page::Scenes(0)} else {Page::Root}),
            Select(i)=>Some(Page::Confirm(i)),
            _=>None,
        };
        if let Some(page)=next {
            self.interactions.menu=page;
            self.wheel=Some(obj);
            return;
        }
        self.interactions.reset_menu();
        let mut start=None;
        match command {
            Start(i)=>start=Some(i),
            Ask(i) if self.eligible(i) && self.interactions.library.entries[i].shared=>{
                self.apartment.suspend();
                self.interactions.offer=Some(Offer {index:i,from_player:true,remaining:30.});
            }
            Accept=>start=self.interactions.offer.take().filter(|o|!o.from_player).map(|o|o.index),
            Stop|Decline=>self.stop_scene(),
            Tv=>self.tv.visible=true,
            _=>if let Some(a)=&mut self.interactions.active {
                match command {
                    Finish=>a.time.end(),
                    Faster|Slower if a.time.scene.tempo=>{
                        a.time.speed=(a.time.speed+if command==Faster {0.25} else {-0.25}).clamp(0.5,2.);
                    }
                    Change(i)=>if let Some(k)=a.time.state().links.get(i).cloned() {a.time.switch(&k);},
                    _=>{}
                }
            }
        }
        if let Some(i)=start {
            if self.begin_scene(i).is_err() {
                self.notice(tr("Нужно свободное место и проход","Clear the space and approach").into());
            }
        }
    }
}
