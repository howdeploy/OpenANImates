//! Native egui action wheel. Matte keyboard navigation and easing, immediate sector focus.
use super::{Action, Object, Room, actions::Choice, russian};
use super::super::{icons::Icon, theme};
use eframe::egui::{self, Align2, Color32 as Color, FontId, Key, Pos2, Rect, Stroke, Vec2, vec2};
use std::f32::consts::{PI, TAU};

const WHITE: Color = Color::from_rgb(248,248,245);
const DIM: Color = Color::from_rgb(186,190,196);
const INK: Color = Color::from_rgb(22,24,28);

impl Object {
    fn title(self) -> &'static str {
        let (ru,en) = match self {
            Self::Chair => ("Кресло","Chair"), Self::Bed => ("Кровать","Bed"),
            Self::Curtain => ("Шторы","Curtains"), Self::Lamp => ("Настольная лампа","Desk lamp"),
            Self::HallCurtain => ("Шторы в зале","Living room curtains"),
            Self::CeilingSwitch => ("Верхний свет","Ceiling light"),
            Self::Light(0) => ("Свет в зале","Living room light"),
            Self::Light(1) => ("Свет на кухне","Kitchen light"),
            Self::Light(2) => ("Свет в прихожей","Entry light"),
            Self::Light(_) => ("Свет в ванной","Bathroom light"),
            Self::Tower => ("Системный блок","Computer"),
            Self::BedCabinet => ("Тумба у кровати","Bedside cabinet"),
            Self::Remote => ("Подсветка RGB","RGB lighting"),
            Self::Phone => ("Смартфон","Phone"),
            Self::MediaUnit => ("Тумба под телевизором","TV cabinet"),
            Self::Mug => ("Кружка","Mug"), Self::Closet => ("Шкаф","Wardrobe"),
            Self::Monitor(0) => ("Монитор 1","Display 1"), Self::Monitor(_) => ("Монитор 2","Display 2"),
            Self::Drawer(2) => ("Верхний ящик","Top drawer"),
            Self::Drawer(1) => ("Средний ящик","Middle drawer"),
            Self::Drawer(_) => ("Нижний ящик","Bottom drawer"),
            Self::Resident => ("Персонаж","Companion"),
            Self::Beanbag(_) => ("Кресло-мешок","Beanbag"),
            Self::Desk => ("Рабочий стол","Desk"), Self::CoffeeTable => ("Столик","Coffee table"),
            Self::Window(_) => ("Окно","Window"), Self::Speaker => ("Колонка","Speaker"),
            Self::Game(0) => ("Карты","Cards"), Self::Game(1) => ("Цветные карты","Colour cards"),
            Self::Game(_) => ("Шахматы","Chess"), Self::Book(_) => ("Книга","Book"),
            Self::Kit(0) => ("Пепельница","Ashtray"), Self::Kit(1) => ("Зажигалка","Lighter"),
            Self::Kit(_) => ("Пачка","Pack"), Self::Cigarette => ("Сигарета","Cigarette"),
            Self::Solid => ("",""),
            Self::Door(0) => ("Дверь спальни","Bedroom door"), Self::Door(_) => ("Санузел","Bathroom"),
            Self::Sofa => ("Диван","Sofa"), Self::Workbench => ("Верстак","Workbench"),
            Self::Entrance => ("Входная дверь","Front door"), Self::Television => ("Телевизор","Television"),
            Self::Kitchen => ("Столешница","Kitchen counter"), Self::DiningTable => ("Обеденный стол","Dining table"),
            Self::DiningChair(_) => ("Кухонный стул","Dining chair"),
            Self::Console => ("Игровая консоль","Game console"),
            Self::Bath => ("Ванна","Bathtub"), Self::Toilet => ("Туалет","Toilet"),
        };
        if russian() { ru } else { en }
    }
}

impl Action {
    fn glyph(self, obj: Object, room: &Room) -> (Icon, u8) {
        use Action::*;
        let icon = match self {
            Scene(cmd) => return room.interactions.menu_glyph(cmd),
            Sit if obj == Object::Sofa => Icon::Sofa,
            Sit if matches!(obj,Object::Toilet|Object::DiningChair(_)) => Icon::Sitting,
            Sit | Beside => Icon::Armchair,
            Rest | SitRim => Icon::Sitting,
            Stand => Icon::GetUp,
            Lie if obj == Object::Sofa => Icon::SharedSofa,
            Lie => Icon::DoubleBed,
            LieAlone => Icon::Bed,
            PutToBed => Icon::LayDown,
            AskUp => Icon::Rise,
            Pull | ScootOut => Icon::RollOut,
            Push | ScootIn => Icon::RollIn,
            Open | Close => match (obj, self == Open) {
                (Object::Drawer(_), true) => Icon::Drawer,
                (Object::Drawer(_), false) => Icon::ClosedDrawer,
                (Object::Curtain | Object::HallCurtain, true) => Icon::Curtain,
                (Object::Curtain | Object::HallCurtain, false) => Icon::ClosedCurtain,
                (Object::Window(_), true) => Icon::Casement,
                (Object::Window(_), false) => Icon::ClosedWindow,
                (Object::Closet, true) => Icon::OpenWardrobe,
                (Object::Closet, false) => Icon::Wardrobe,
                (_, true) => Icon::DoorOpen,
                (_, false) => Icon::DoorClosed,
            },
            TakeCup => Icon::TakeMug,
            SetCup => Icon::SetMug,
            Drink => Icon::Mug,
            Move => Icon::Slide,
            PourTea => Icon::Tea,
            PourCoffee => Icon::Coffee,
            CancelPour => Icon::Close,
            SwitchMusic => Icon::Music,
            PlaceGame | TakeKit => Icon::Table,
            StoreGame => Icon::Shelf,
            ReadBook | Inspect => Icon::Inspect,
            Unfold => Icon::UnfoldBoard,
            Fold => Icon::FoldBoard,
            PlayChess => Icon::Chess,
            NewChess => Icon::NewChess,
            TakeStick => Icon::Cigarette,
            StowKit => Icon::Drawer,
            TakeRemote => Icon::TakeRemote,
            SetRemote => Icon::SetRemote,
            TakePhone | SetPhone => Icon::Phone,
            Ignite => Icon::Flame,
            Inhale => Icon::Inhale,
            Snuff => Icon::Ashtray,
            Wait => Icon::Clock,
            On => Icon::Sun,
            Off | Stop => Icon::Power,
            Cradle => Icon::Cradle,
            Shoulder => Icon::CarryShoulder,
            PutDown => return (Icon::GetUp, 2),
            OpenAniOs => Icon::Cursor,
            Mirror => Icon::Display,
            Browse => Icon::Cursor,
            Control => Icon::Mouse,
            WatchTv => Icon::Tv,
            Decorate => Icon::Palette,
            BlanketLap => Icon::BlanketLap,
            BlanketShoulders => Icon::BlanketShoulders,
            BlanketTent => Icon::Cocoon,
            Uncover => Icon::Uncover,
            SwapThrow => Icon::Swap,
            CoverGuest => Icon::CoverGuest,
            UncoverGuest => Icon::UncoverGuest,
            OnShoulder => Icon::Lean,
            AtFeet => Icon::Feet,
            Soak => Icon::Bath,
            InviteBath => Icon::InviteBath,
            FaceBath => Icon::FaceBath,
            FrontBath => Icon::TandemBath,
            TakeDuck(_) => Icon::Duck,
            TossDuck(_) => Icon::Splash,
            ShowDucks => Icon::AddDuck,
            HideDucks => Icon::RemoveDuck,
        };
        (icon, 0)
    }
}

fn direction(angle: f32) -> Vec2 { vec2(angle.sin(),-angle.cos()) }

// Keep even a dark custom accent legible against the other buttons and the glyph.
fn wheel_accent([r, g, b]: [u8; 3]) -> Color {
    let accent = Color::from_rgb(r, g, b);
    let linear = egui::Rgba::from(accent);
    let luminance = 0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b();
    if luminance >= 0.38 { return accent; }
    let lift = (0.38 - luminance) / (1. - luminance);
    (linear * (1. - lift) + egui::Rgba::WHITE * lift).into()
}

fn caption(p: &egui::Painter, at: Pos2, align: egui::Align, text: &str, size: f32,
           width: f32, ink: Color, shadow: bool) {
    let mut job = egui::text::LayoutJob::simple(text.into(), FontId::proportional(size), WHITE, width);
    job.wrap.max_rows = 2;
    job.halign = align;
    let label = p.layout_job(job);
    let pos = at - vec2(0., label.size().y * 0.5);
    if shadow {
        let bounds = label.rect.translate(pos.to_vec2()).expand2(vec2(size * 0.66, size * 0.34));
        let shade = Color::from_black_alpha((ink.a() as f32 * 0.82) as u8);
        p.add(egui::epaint::RectShape::filled(bounds, size * 0.45, shade).with_blur_width(size * 0.9));
    }
    p.galley_with_override_text_color(pos, label, ink);
}

pub(super) fn sector(p: &egui::Painter, origin: Pos2, angle: f32, span: f32,
          radius: [f32;2], colors:[Color;2]) {
    let mut mesh = egui::Mesh::default();
    let steps = (span*28.).ceil() as u32;
    mesh.reserve_vertices(2 * (steps as usize + 1));
    mesh.reserve_triangles(2 * steps as usize);
    for i in 0..=steps {
        let d = direction(angle+span*(i as f32/steps as f32-0.5));
        for j in 0..2 { mesh.colored_vertex(origin+d*radius[j],colors[j]); }
        if i>0 {
            let k = 2*i;
            mesh.add_triangle(k-2,k-1,k);
            mesh.add_triangle(k,k-1,k+1);
        }
    }
    let rim = (span < TAU).then(|| {
        let inner = mesh.vertices.iter().step_by(2);
        let outer = mesh.vertices.iter().rev().step_by(2);
        let outline = inner.chain(outer).map(|v| v.pos).collect();
        let edge = Color::from_white_alpha(54).gamma_multiply_u8(colors[0].a());
        egui::Shape::closed_line(outline, Stroke::new(1_f32, edge))
    });
    p.add(egui::Shape::mesh(mesh));
    if let Some(rim) = rim { p.add(rim); }
}

fn keycap(p: &egui::Painter, center: Pos2, text: &str, size: f32, ink: Color, fill: Color) {
    let label = p.layout_no_wrap(text.into(),FontId::proportional(size),ink);
    let bounds = Rect::from_center_size(center,vec2((label.size().x+size*0.85).max(size*1.6),size*1.6));
    p.rect_filled(bounds,4.,fill);
    p.rect_stroke(bounds,4.,Stroke::new(1_f32,Color::from_white_alpha(55)),egui::StrokeKind::Inside);
    p.galley(center-label.size()*0.5,label,ink);
}

// Drawing and pointer selection share the same sectors and the same cancel gap below.
fn pitch(count: usize) -> f32 {
    match count {
        1 => PI,
        2 => 2.46,
        _ => TAU / (count + 1) as f32,
    }
}

fn gutter(step: f32) -> f32 { 0.036_f32.min(step * 0.14) }

fn angle(count: usize, i: usize) -> f32 {
    (i as f32 - (count - 1) as f32 * 0.5) * pitch(count)
}

pub(super) fn notches(input:&egui::InputState,delta:f32)->i32 {
    let lines=input.events.iter().filter_map(|e|match e {
        egui::Event::MouseWheel{unit:egui::MouseWheelUnit::Line,delta,..}=>
            Some(if delta.y!=0. {delta.y} else {delta.x}),
        _=>None,
    }).sum::<f32>();
    if lines.abs()>=1. {lines.round().clamp(-24.,24.) as i32} else {delta.signum() as i32}
}

#[derive(Default)]
pub(super) struct Selection {
    opened: f64,
    cursor: Vec2,
    index: Option<usize>,
    changed: f64,
}

impl Selection {
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn clear_vr_hover(&mut self,now:f64){self.select(None,now);}
    fn select(&mut self, next: Option<usize>, now: f64) {
        if next==self.index { return; }
        self.changed = now;
        self.index = next;
    }

    fn input(&mut self, input: &egui::InputState, actions: &[Choice], radius: f32) -> Option<Option<Choice>> {
        let now = input.time;
        let elapsed = now-self.opened;
        if elapsed<=0.001 { return None; }
        let count = actions.len();
        let delta = input.pointer.motion().unwrap_or_else(|| input.pointer.delta());
        if delta.length_sq()>0.01 {
            self.cursor += delta;
            if self.cursor.length()>radius { self.cursor = self.cursor.normalized()*radius; }
            let distance = self.cursor.length()/radius;
            if distance>0.18 {
                let a = self.cursor.x.atan2(-self.cursor.y);
                let step = pitch(count);
                let limit = step * count as f32 * 0.5;
                // Avoid flicker in the narrow gap between two buttons.
                let keep = self.index.is_some_and(|i| i < count
                    && (a - angle(count, i)).abs() < (step + gutter(step)) * 0.5);
                if a.abs() >= limit {
                    self.select(None, now);
                } else if !keep {
                    let index = (((a + limit) / step) as usize).min(count - 1);
                    self.select(Some(index), now);
                }
            } else if distance<0.11 && count>1 {
                self.select(None,now);
            }
        }
        let pressed = |k| input.key_pressed(k);
        let digit = [Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9]
            .iter().take(count).position(|k| pressed(*k));
        let next = if digit.is_some() { digit }
            else if pressed(Key::Home) { Some(0) }
            else if pressed(Key::End) { Some(count-1) }
            else if pressed(Key::ArrowLeft) || pressed(Key::ArrowUp) {
                Some((self.index.unwrap_or(0)+count-1)%count)
            } else if pressed(Key::ArrowRight) || pressed(Key::ArrowDown) {
                Some((self.index.map_or(0,|i| i+1))%count)
            } else if input.raw_scroll_delta.y.abs()>0.1 {
                let steps = -notches(input,input.raw_scroll_delta.y);
                let from = self.index.map_or(if steps>0 {-1} else {0},|i|i as i32);
                Some((from+steps).rem_euclid(count as i32) as usize)
            } else { None };
        if let Some(i) = next {
            self.select(Some(i),now);
            self.cursor = direction(angle(count,i))*radius*0.64;
        }
        let selected = self.index.and_then(|i| actions.get(i)).copied();
        let click = input.pointer.primary_pressed() || pressed(Key::Enter);
        let release = elapsed>=0.21 && input.key_released(Key::E);
        let toggle = super::pressed(input,Key::E);
        // Only a deliberate click or Enter can hand the pointer over to the OS.
        if click { return Some(selected); }
        if selected.is_some_and(|c| c.action == Action::Control) { return None; }
        (digit.is_some() || release || toggle).then_some(selected)
    }
}

impl Room {
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_wheel(&mut self,stick:Vec2,now:f64,confirm:bool,cancel:bool) {
        let Some(obj)=self.wheel else{return;};
        let actions=self.actions(obj);
        let count=actions.len();
        if count>0 && stick.length()>0.45 {
            let a=stick.x.atan2(stick.y);
            let step=pitch(count);
            let index=(a/step+count as f32*0.5).floor() as isize;
            self.selection.select((0..count as isize).contains(&index).then_some(index as usize),now);
        }
        if cancel || count==0 {
            self.wheel=None;
        }else if confirm {
            if let Some(&choice)=self.selection.index.and_then(|i|actions.get(i)) {
                self.wheel=None;
                self.sound("WheelChoose",self.eye);
                self.choose(choice);
                self.selection=Selection{opened:now,changed:now,..Default::default()};
            }
        }
        if self.wheel.is_none(){self.interactions.reset_menu();}
    }

    pub(super) fn open_wheel(&mut self, now: f64) {
        self.interactions.reset_menu();
        let Some(obj) = self.target() else { return };
        let actions = self.actions(obj);
        let count = actions.len();
        if count == 0 { return; }
        if self.vr_active() {
            self.wheel=Some(obj);
            self.selection=Selection{opened:now,changed:now,index:(count==1).then_some(0),..Default::default()};
            self.sound("WheelOpen",self.eye);
            return;
        }
        if obj==Object::Bath && !self.interactions.reserved() {
            let quick=self.water.held.map(Action::TossDuck).or_else(||self.aimed_duck().map(Action::TakeDuck));
            if let Some(choice)=actions.iter().find(|c|Some(c.action)==quick) {
                self.choose(*choice);
                return;
            }
        }
        if count==1 && !matches!(actions[0].action,Action::Scene(_)) && (matches!(obj,Object::Beanbag(_)|Object::Speaker|Object::Window(_)|
            Object::HallCurtain|Object::Door(_)|Object::Entrance|Object::Workbench|Object::Television|Object::Console|
            Object::Sofa|Object::Kitchen|Object::DiningTable|Object::DiningChair(_)|Object::Toilet|
            Object::Game(_)|Object::Book(_)|Object::Desk|Object::CoffeeTable|
            Object::Kit(_)|Object::Cigarette|Object::BedCabinet|Object::Remote|Object::Phone|Object::MediaUnit)) {
            self.choose(actions[0]);
            return;
        }
        if matches!(obj,Object::CeilingSwitch|Object::Light(_)|Object::Lamp|Object::Tower) {
            if let Some(toggle) = actions.into_iter().find(|c| matches!(c.action,Action::On|Action::Off)) {
                self.choose(toggle);
            }
            return;
        }
        if obj==Object::Resident && !self.interactions.reserved() {
            if self.carry.is_some() {
                self.choose(actions[0]);
                return;
            }
            self.resident.stop_walking();
        }
        self.sound("WheelOpen",self.eye);
        self.wheel = Some(obj);
        self.selection = Selection { opened: now, changed: now, index: (count==1).then_some(0),
                                     ..Default::default() };
    }

    fn object_title(&self,obj:Object)->String {
        if let Some(title)=self.interactions.title() {return title;}
        if self.seat==Some(obj) {
            if let Some(item)=self.held_item() {
                let name=match item {
                    Object::Mug=>self.mug_title(), Object::Cigarette=>self.kit.title(russian()),
                    _=>item.title().into(),
                };
                return format!("{} · {name}",obj.title());
            }
        }
        match obj {
            Object::Mug=>self.mug_title(),
            Object::Cigarette=>self.kit.title(russian()),
            Object::Kit(0) if self.kit.stubs>0 => format!("{} · {} {}",obj.title(),
                if russian() { "Окурков" } else { "Butts" },self.kit.stubs),
            _=>obj.title().into(),
        }
    }

    fn prompt(&self, p: &egui::Painter, rect: Rect) {
        let center = rect.center();
        if let Some(title)=self.interactions.title().filter(|_|self.interactions.reserved()) {
            let hint=match (self.bath_touch(),russian()) {
                (true,true)=>"ЛКМ   Погладить       Пробел   Прервать",
                (true,false)=>"LMB   Stroke       Space   Cancel",
                (false,true)=>"Пробел   Прервать",
                (false,false)=>"Space   Cancel",
            };
            let caption=format!("E    {title}       {hint}");
            let label=p.layout_no_wrap(caption,FontId::proportional(14.),WHITE);
            let plate=Rect::from_center_size(rect.center_bottom()-vec2(0.,39.),label.size()+vec2(32.,14.));
            p.rect_filled(plate,7.,Color::from_black_alpha(169));
            p.galley(plate.center()-label.size()*0.5,label,WHITE);
            return;
        }
        if self.task_lamp.dragging {
            let at=rect.center_bottom()-vec2(0.,39.);
            p.rect_filled(Rect::from_center_size(at,vec2(375.,32.)),8.,Color::from_black_alpha(169));
            p.text(at,Align2::CENTER_CENTER,if russian() { "Мышь   Поворот лампы       Shift + мышь   Обзор" }
                else { "Mouse   Adjust lamp       Shift + mouse   Look around" },FontId::proportional(14.),WHITE);
            return;
        }
        if self.carry.is_some() {
            if !self.lifting() {
                let at=rect.center_bottom()-vec2(0.,39.);
                let action=if self.aiming_at_bed() { Action::PutToBed } else { Action::PutDown };
                let tap=if !self.on_shoulder() {""} else if russian() {"ЛКМ    Шлёпнуть       "} else {"LMB    Slap       "};
                p.rect_filled(Rect::from_center_size(at,vec2(if tap.is_empty() {220.} else {385.},32.)),8.,Color::from_black_alpha(169));
                p.text(at,Align2::CENTER_CENTER,format!("{tap}E    {}",action.label()),
                       FontId::proportional(14.),WHITE);
            }
            return;
        }
        if self.remote.held {
            self.remote.hud(p,rect,self.seat.is_some(),self.remote_view_height());
            if self.remote.inspecting() { return; }
        }
        if self.phone.held {
            let hint=if russian() {"R    Поднять смартфон"} else {"R    Raise phone"};
            let at=rect.center_bottom()-vec2(0.,if self.seat.is_some() {76.} else {38.});
            let text=p.layout_no_wrap(hint.into(),FontId::proportional(14.),WHITE);
            p.rect_filled(Rect::from_center_size(at,text.size()+vec2(28.,15.)),8.,Color::from_black_alpha(167));
            p.galley(at-text.size()*0.5,text,WHITE);
        }
        let target=self.target();
        if self.water.held.is_some() || (self.water.ducks && target==Some(Object::Bath)
            && self.aimed_duck().is_some() && !self.apartment.reserved(Object::Bath)) {
            let (ru,en)=if self.water.held.is_none() {
                ("E    Взять уточку","E    Pick up duck")
            } else if target==Some(Object::Bath) {
                ("ЛКМ    Крякнуть      E    Бросить в ванну","LMB    Quack      E    Toss into bath")
            } else if matches!(target,Some(Object::Door(_))) {
                ("ЛКМ    Крякнуть      E    Дверь","LMB    Quack      E    Door")
            } else {
                ("ЛКМ    Крякнуть      Наведи на ванну для броска","LMB    Quack      Aim at the bath to throw")
            };
            p.circle_filled(center,2.,WHITE);
            let label=p.layout_no_wrap(if russian(){ru}else{en}.into(),FontId::proportional(14.),WHITE);
            let plate=Rect::from_center_size(rect.center_bottom()-vec2(0.,39.),label.size()+vec2(32.,14.));
            p.rect_filled(plate,7.,Color::from_black_alpha(169));
            p.galley(plate.center()-label.size()*0.5,label,WHITE);
            return;
        }
        let target = target.filter(|o| Some(*o)!=self.seat || self.held_item().is_some());
        p.circle_filled(center,2.,WHITE);
        p.circle_stroke(center,2.4,Stroke::new(1_f32,Color::from_black_alpha(148)));
        let aim=self.aim(true).0;
        if aim.is_some_and(|obj| self.apartment.reserved(obj)) { return; }
        if matches!(aim,Some(Object::Book(_))) && self.airtime==0. && self.seat.is_none() && !self.busy_hand() {
            let at=center+vec2(0.,38.);
            p.rect_filled(Rect::from_center_size(at,vec2(228.,30.)),7.,Color::from_black_alpha(177));
            p.text(at,Align2::CENTER_CENTER,if russian() {"Прыжок + E    Рассмотреть"} else {"Jump + E    Examine"},
                FontId::proportional(14.),WHITE);
            return;
        }
        if self.airtime>0. && target.is_none() { return; }
        if aim==Some(Object::Resident) && !matches!(target,Some(Object::Bed|Object::Bath|Object::Sofa))
            && self.resident.rest.is_none_or(|s|!s.bath()) && !self.busy_hand() && self.drink.service.is_none() {
            let (ru,en) = if target==Some(Object::Resident) {
                ("ЛКМ    Коснуться       E    Действия","LMB    Touch       E    Actions")
            } else { ("ЛКМ    Коснуться","LMB    Touch") };
            let text = if russian() { ru } else { en };
            let at = center+vec2(0.,38.);
            p.circle_stroke(center,6.,Stroke::new(1.25_f32,WHITE));
            p.rect_filled(Rect::from_center_size(at,vec2(if target==Some(Object::Resident) { 258. } else { 162. },30.)),7.,Color::from_black_alpha(177));
            p.text(at,Align2::CENTER_CENTER,text,FontId::proportional(14.),WHITE);
        } else if let Some(obj) = target {
            p.circle_stroke(center,6.,Stroke::new(1.25_f32,WHITE));
            let actions=self.actions(obj);
            let name=self.object_title(obj);
            let title = if actions.len()==1 && obj!=Object::Mug {
                format!("{} · {}",name,actions[0].label(self))
            } else { name };
            let title=if matches!(obj,Object::Monitor(_)) && !self.displays.powered() {
                if russian() { "Включи ПК под столом у ящиков" } else { "Turn on the PC under the desk by the drawers" }.into()
            } else if obj==Object::Lamp {
                format!("{}     {}",title,if russian() { "ЛКМ + мышь   Повернуть" } else { "LMB + drag   Adjust" })
            } else if actions.is_empty() {
                if russian() { "Подойди к столу" } else { "Move closer to the desk" }.into()
            } else { title };
            let label = p.layout_no_wrap(title,FontId::proportional(15.),WHITE);
            let at = center+vec2(0.,38.);
            let plate = Rect::from_center_size(at,vec2(label.size().x+48.,32.));
            p.rect_filled(plate,7.,Color::from_black_alpha(177));
            if !actions.is_empty() { keycap(p,plate.left_center()+vec2(16.,0.),"E",13.,INK,WHITE); }
            p.galley(plate.left_center()+vec2(33.,-label.size().y*0.5),label,WHITE);
        }
        if self.seat.is_some() {
            let at = rect.center_bottom()-vec2(0.,35.);
            let (ru,en) = match (self.seat,self.sliding_seat()) {
                (_,Some((_,true))) => ("W   К столу       Пробел   Встать","W   Move in       Space   Stand up"),
                (_,Some((_,false))) => ("S   Отодвинуться       Пробел   Встать","S   Move back       Space   Stand up"),
                (Some(Object::Sofa),_) if self.recline>0. => ("E   Отдых и ТВ       Пробел   Встать","E   Rest and TV       Space   Stand up"),
                (Some(Object::Sofa),_) if !self.remote.held => ("E   Отдых, плед и ТВ       Пробел   Встать","E   Rest, blanket and TV       Space   Stand up"),
                (Some(Object::Bath),_) if self.bath_touch() && !self.busy_hand() =>
                    ("ЛКМ   Погладить       E   Ванна       Пробел   Встать","LMB   Stroke       E   Bath       Space   Stand up"),
                (Some(Object::Bath),_) => ("E   Ванна       Пробел   Встать","E   Bath       Space   Stand up"),
                (Some(Object::Bed),_) if target.is_none() && !self.busy_hand() => ("E   Кровать       Пробел   Встать","E   Bed       Space   Stand up"),
                _ => ("Пробел   Встать","Space   Stand up"),
            };
            let label = p.layout_no_wrap(if russian() { ru } else { en }.into(),FontId::proportional(14.),WHITE);
            p.rect_filled(Rect::from_center_size(at,vec2(label.size().x+32.,30.)),6.,Color::from_black_alpha(158));
            p.galley(at-label.size()*0.5,label,WHITE);
        }
    }

    pub(super) fn hud(&mut self, ui: &egui::Ui, rect: Rect, active: bool) {
        let p = ui.painter();
        let Some(obj) = self.wheel else {
            #[cfg(any(windows,target_os="linux"))]
            if !self.vr_active() {
                if self.tv.watching { return; }
                if active && self.desktop_screen().is_some() {
                    let center=rect.center();
                    p.circle_filled(center,2.,WHITE);
                    p.circle_stroke(center,5.,Stroke::new(1.2_f32,WHITE));
                    let hint = match (russian(), self.tv.can_fullscreen()) {
                        (true, true) => "E    Телевизор       F    Полный экран       Q    Скрыть UI",
                        (true, false) => "E    Телевизор       Q    Скрыть UI",
                        (false, true) => "E    TV       F    Fullscreen       Q    Hide UI",
                        (false, false) => "E    TV       Q    Hide UI",
                    };
                    let text=p.layout_no_wrap(hint.into(),FontId::proportional(14.),WHITE);
                    let plate=Rect::from_center_size(rect.center_bottom()-vec2(0.,38.),text.size()+vec2(28.,14.));
                    p.rect_filled(plate,8.,Color::from_black_alpha(167));
                    p.galley(plate.center()-text.size()*0.5,text,WHITE);
                    return;
                }
            }
            if self.holding() && ui.input(|i| i.focused) {
                let at=rect.center_bottom()-vec2(0.,39.);
                p.rect_filled(Rect::from_center_size(at,vec2(214.,28.)),7.,Color::from_black_alpha(150));
                p.text(at,Align2::CENTER_CENTER,if russian() { "Shift + мышь    Обзор" }
                    else { "Shift + mouse    Look around" },FontId::proportional(14.),WHITE);
            }
            if active && self.motion.is_none() { self.prompt(p,rect); }
            return;
        };
        let actions = self.actions(obj);
        let count = actions.len();
        if count == 0 { self.wheel = None; self.interactions.reset_menu(); return; }
        let now = ui.input(|i| i.time);
        let motion = ui.style().animation_time>0.;
        let style = &self.settings.wheel;
        let accent = wheel_accent(style.accent);
        let open = if motion && style.open_ms>0 {
            theme::ease((now-self.selection.opened) as f32*1000./f32::from(style.open_ms))
        } else { 1. };
        let vr=self.vr_active();
        // Keep the interactive ring aligned from the first stereo frame.
        let super::radial::Ring{inner,outer,scale}=
            super::radial::Ring::actions(rect.size(),style.scale,if vr {1.} else {open});
        let c = rect.center();
        let event = if vr {None} else {ui.input(|input| self.selection.input(input,&actions,outer))};
        if let Some(result) = event {
            self.wheel = None;
            if let Some(action) = result {
                self.sound("WheelChoose",self.eye);
                self.choose(action);
                if self.wheel.is_some() {
                    self.selection=Selection {opened:now,changed:now,..Default::default()};
                }
            }
            if self.wheel.is_none() {self.interactions.reset_menu();}
            return;
        }
        let selected = self.selection.index.filter(|&i| i < count);
        let lift = if motion && style.slide_ms > 0 && selected.is_some() {
            theme::ease((now - self.selection.changed) as f32 * 1000. / f32::from(style.slide_ms))
        } else { 1. };
        let faded = |color: Color| color.gamma_multiply(open);
        let step = pitch(count);
        let span = step - gutter(step);
        let mid = (outer + inner) * 0.5;
        let label_radius = outer + 32. * scale;
        if !vr {p.rect_filled(rect, 0., faded(Color::from_black_alpha(88)));}
        sector(p, c, 0., TAU, [outer, outer + 132. * scale],
            [faded(Color::from_black_alpha(160)), Color::TRANSPARENT]);
        p.circle_filled(c, outer + 4. * scale, faded(Color::from_rgba_unmultiplied(10, 13, 19, 248)));
        p.circle_stroke(c, inner - 5. * scale, Stroke::new(1_f32, faded(Color::from_white_alpha(48))));

        for (i, &action) in actions.iter().enumerate() {
            let hot = selected == Some(i);
            let a = angle(count, i);
            let d = direction(a);
            // Change the whole button immediately. Only its size eases into place.
            let grow = if hot { 5. * scale * lift } else { 0. };
            let fill = if hot {
                [accent, accent.lerp_to_gamma(Color::WHITE, 0.12)]
            } else {
                [Color::from_rgb(43, 51, 64), Color::from_rgb(62, 74, 90)]
            };
            sector(p, c, a, span, [inner, outer + grow], fill.map(faded));
            let ink = faded(if hot { INK } else { WHITE });
            let pos = c + d * (mid + grow * 0.5);
            let size = (36. * scale + grow * 0.6).min(mid * span * 0.80);
            let (icon, turn) = action.icon(self).map(|i| (i, 0))
                .unwrap_or_else(|| action.action.glyph(obj, self));
            icon.paint_stroked(p, Rect::from_center_size(pos, Vec2::splat(size)),
                Stroke::new((size * 0.068).max(1.3), ink), turn);

            let at = c + d * label_radius;
            let (align, width) = if a.abs() < 0.001 {
                let width = if count == 1 { 300. * scale } else { 2. * label_radius * step.sin() - 24. * scale };
                (egui::Align::Center, width)
            } else {
                let side = if a < 0. { egui::Align::Max } else { egui::Align::Min };
                (side, rect.width() * 0.5 - (at.x - c.x).abs() - 16. * scale)
            };
            caption(p, at, align, action.label(self), 16. * scale, width.clamp(1., 300. * scale),
                faded(if hot { accent } else { WHITE }), true);
        }

        #[cfg(all(windows,feature="vr"))]
        if self.vr.hand_menu_open(){return;}
        let center = |y: f32, text: &str, size: f32, width: f32, ink: Color| {
            caption(p, c + vec2(0., y * scale), egui::Align::Center, text,
                size * scale, width * scale, faded(ink), false);
        };
        let title = self.object_title(obj);
        if let Some(i) = selected {
            center(-45., &title, 14., 138., DIM);
            center(0., actions[i].label(self), 21., 168., WHITE);
            center(45., if vr {"RT"} else if russian() { "ЛКМ  /  Enter" } else { "Click  /  Enter" }, 14., 142., DIM);
        } else {
            center(-16., &title, 21., 160., WHITE);
            center(26., if russian() { "Выбери действие" } else { "Choose action" }, 15., 154., DIM);
        }
        if vr {
            center(132., "B", 14., 48., DIM);
        } else if count <= 8 {
            center(132., if russian() { "Esc  Отмена" } else { "Esc  Cancel" }, 13., 112., DIM);
        } else {
            center(132., "Esc", 14., 48., DIM);
        }
    }
}

#[test]
fn desktop_wheel_accepts_press_before_release() {
    let actions = Room::default().actions(Object::Television);
    assert!(!actions.is_empty());
    let mut wheel = Selection { index: Some(0), ..Default::default() };
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        time: Some(1.0),
        events: vec![egui::Event::PointerButton {
            pos: Pos2::ZERO, button: egui::PointerButton::Primary, pressed: true,
            modifiers: Default::default(),
        }],
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| ctx.input(|i| {
        assert!(matches!(wheel.input(i, &actions, 100.), Some(Some(_))));
    }));
}
