use super::{control::Mode, exit, half_height, home, launcher, other, point, task, Desktop, Display, APP_HEIGHT, WIDTH};
use super::super::{Room,phone};
use eframe::egui::{self,Event,Key,Modifiers,PointerButton,Rect,pos2,vec2};
use serde_json::{json,Value};

fn modifiers(m:Modifiers)->Vec<&'static str> {
    [(m.ctrl,"control"),(m.mac_cmd,"meta"),(m.alt,"alt"),(m.shift,"shift")]
        .into_iter().filter_map(|(on,name)|on.then_some(name)).collect()
}

fn key_name(key:Key,m:Modifiers)->Option<String> {
    let name=match key {
        Key::ArrowUp=>"ArrowUp",Key::ArrowDown=>"ArrowDown",Key::ArrowLeft=>"ArrowLeft",Key::ArrowRight=>"ArrowRight",
        Key::Enter|Key::Tab|Key::Backspace|Key::Delete|Key::Insert|Key::Home|Key::End|Key::PageUp|Key::PageDown
            |Key::Escape=>key.name(),
        Key::Space=>" ",
        _ if key.name().strip_prefix('F').and_then(|v|v.parse::<u8>().ok())
            .is_some_and(|n|(1..=24).contains(&n))=>key.name(),
        _ if m.ctrl || m.mac_cmd || m.alt=>{
            let value=match key {Key::Minus=>"-",Key::Quote=>"'",_=>key.symbol_or_name()};
            if value.len()!=1 {return None;}
            return Some(value.to_ascii_lowercase());
        }
        // Text and IME commits already include the layout and shift state.
        _=>return None,
    };
    Some(name.into())
}

impl Room {
    #[cfg(all(windows,feature="vr"))]
    pub(in crate::ui::game) fn vr_phone_tap(&mut self,uv:egui::Pos2){
        let os=&mut self.displays.os;
        if !os.on(Display::Phone) {return;}
        let at=point(uv);
        if home().contains(at) || exit().contains(at){os.hide(Display::Phone);return;}
        if os.picture(Display::Phone).is_none(){return;}
        let mut tap=egui::InputState::default();
        tap.events=[true,false].map(|pressed|Event::PointerButton{pos:at,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}).into();
        os.forward(&tap,at,true,None,false);
    }

    pub(in crate::ui::game) fn system_input(&mut self,input:&egui::InputState,rect:Rect,bridge_right:bool)->bool {
        let (display,uv,moved,glass)=match self.pointer {
            Mode::Phone=>{
                if !self.phone.ready(input) || self.phone.turn<1. || !self.displays.os.on(Display::Phone) {
                    return false;
                }
                let glass=phone::screen(rect,true);
                let uv=input.pointer.hover_pos().map_or(pos2(-1.,-1.),|p|phone::uv(glass,p));
                (Display::Phone,uv,input.pointer.delta()!=egui::Vec2::ZERO,Some(glass))
            }
            Mode::System(i,mut uv)=>{
                let pixels=rect.height()/(2.*half_height(rect.aspect_ratio().max(0.1)));
                let delta=input.pointer.motion().unwrap_or_else(||input.pointer.delta());
                uv+=delta/(vec2(0.784,0.441)*pixels.max(1.));
                uv=pos2(uv.x.clamp(0.,0.99999),uv.y.clamp(0.,0.99999));
                self.pointer=Mode::System(i,uv);
                (Display::Monitor(i),uv,delta!=egui::Vec2::ZERO,None)
            }
            _=>return false,
        };
        let at=point(uv);
        let showing=self.displays.os.picture(display).is_some();
        if input.pointer.primary_pressed() && self.displays.os.buttons==0 {
            if exit().contains(at) {return true;}
            if home().contains(at) {
                self.displays.os.hide(display);
                return false;
            }
            if let Display::Monitor(i)=display {
                if other().contains(at) && self.displays.local(1-i) {
                    self.displays.os.release();
                    self.pointer=Mode::System(1-i,uv);
                    return false;
                }
            }
            if display!=Display::Phone && (task().contains(at) || (!showing && launcher().contains(at))) {
                if showing {self.displays.os.hide(display);} else {self.displays.os.launch(display);}
                return false;
            }
        }
        let os=&mut self.displays.os;
        if !showing {
            if display!=Display::Phone && super::super::pressed(input,Key::Enter) {os.launch(display);}
            return false;
        }
        os.forward(input,at,moved,glass,bridge_right);
        false
    }
}

impl Desktop {
    fn forward(&mut self,input:&egui::InputState,at:egui::Pos2,moved:bool,glass:Option<Rect>,bridge_right:bool) {
        let Some(client)=&self.client else {return;};
        let Some([w,h])=client.picture().map(|p|p.size) else {return;};
        // Same centered viewport as appColor in room.frag. Ignore the letterbox.
        let frame=vec2(WIDTH as f32,APP_HEIGHT as f32);
        let size=vec2(w as f32,h as f32);
        let extent=size*(frame.x/size.x).min(frame.y/size.y);
        let offset=(frame-extent)*0.5;
        let coords=|p:egui::Pos2| {
            let uv=(p-offset).to_vec2()/extent;
            (uv.x.clamp(0.,1.),uv.y.clamp(0.,1.),(0.0..1.).contains(&uv.x) && (0.0..1.).contains(&uv.y))
        };
        let (x,y,inside)=coords(at);
        let mut events=Vec::<Value>::new();
        if moved && (inside || self.buttons!=0) {
            let button=if self.buttons&4!=0 {"middle"} else if self.buttons&2!=0 {"right"} else {"left"};
            events.push(json!({"type":"mouseMove","x":x,"y":y,"button":button,"modifiers":modifiers(input.modifiers)}));
        }
        for e in &input.events {
            match e {
                Event::PointerButton{pos,button,pressed,modifiers:m,..}=>{
                    let (x,y,inside)=coords(glass.map_or(at,|r|point(phone::uv(r,*pos))));
                    let (name,bit)=match button {
                        PointerButton::Primary=>("left",1),PointerButton::Secondary=>("right",2),
                        PointerButton::Middle=>("middle",4),_=>continue,
                    };
                    if *pressed {
                        if !inside {continue;}
                        self.buttons|=bit;
                    } else {
                        if self.buttons&bit==0 {continue;}
                        self.buttons&=!bit;
                    }
                    let clicks=if input.pointer.button_triple_clicked(*button) {3}
                        else if input.pointer.button_double_clicked(*button) {2} else {1};
                    events.push(json!({"type":if *pressed {"mouseDown"} else {"mouseUp"},
                        "x":x,"y":y,"button":name,"clickCount":clicks,"modifiers":modifiers(*m)}));
                }
                Event::Key{key,pressed,modifiers:m,..}=>{
                    if let Some(name)=key_name(*key,*m) {
                        let mods=if *key==Key::Escape {Vec::new()} else {modifiers(*m)};
                        events.push(json!({"type":if *pressed {"keyDown"} else {"keyUp"},"key":name,"modifiers":mods}));
                    }
                }
                Event::Text(text) if text==" "=>{} // The physical Space key already supplies the space.
                Event::Paste(_) => {
                    // The focused terminal must apply its own bracketed paste mode.
                    client.input(&events);
                    events.clear();
                    client.paste();
                }
                Event::Text(text)|Event::Ime(egui::ImeEvent::Commit(text)) if !text.is_empty()=>{
                    if text.len()>16384 {continue;}
                    if text.len()<=1024 {
                        events.push(json!({"type":"text","text":text}));
                        continue;
                    }
                    client.input(&events);
                    events.clear();
                    let mut chars=text.chars().peekable();
                    while chars.peek().is_some() {
                        let chunk:String=chars.by_ref().take(2048).collect();
                        client.input(&[json!({"type":"text","text":chunk})]);
                    }
                }
                Event::Copy|Event::Cut=>{
                    let key=if matches!(e,Event::Copy) {"c"} else {"x"};
                    for event in ["keyDown","keyUp"] {
                        events.push(json!({"type":event,"key":key,"modifiers":modifiers(input.modifiers)}));
                    }
                }
                _=>{}
            }
        }
        if inside && bridge_right && self.buttons&2==0 && !input.events.iter().any(|e|
            matches!(e,Event::PointerButton{button:PointerButton::Secondary,..})) {
            for kind in ["mouseDown","mouseUp"] {
                events.push(json!({"type":kind,"x":x,"y":y,"button":"right","clickCount":1,
                    "modifiers":modifiers(input.modifiers)}));
            }
        }
        let scroll=input.raw_scroll_delta;
        if inside && scroll!=egui::Vec2::ZERO {
            events.push(json!({"type":"mouseWheel","x":x,"y":y,"deltaX":-scroll.x.clamp(-1200.,1200.),
                "deltaY":-scroll.y.clamp(-1200.,1200.),"modifiers":modifiers(input.modifiers)}));
        }
        client.input(&events);
    }
}
