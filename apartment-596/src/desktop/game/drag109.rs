//! Optional deliberate left-button manipulation of existing room fixtures.
use super::{Action,Object,Room,Vec3,Quat,smooth,DRAWER_TRAVEL};
use super::HandSide;
use eframe::egui::{self,Key,InputState};
#[path="grip164_kitchen.rs"] mod grip164_kitchen;
#[path="grip164_wardrobe.rs"] mod grip164_wardrobe;
#[path="grip164_appliances.rs"] mod grip164_appliances;
#[path="grip164_aux.rs"] mod grip164_aux;
#[cfg(feature="room-dev")]
#[path="verify164.rs"] mod verify164;
#[cfg(feature="room-dev")]
#[path="verify165.rs"] mod verify165;

fn kitchen164(obj:Object)->bool{matches!(obj,Object::KitchenCabinet(0..=4)|Object::FreezerTray(0..=2))}
fn wardrobe164(obj:Object)->bool{matches!(obj,Object::Closet|Object::ClosetRight|Object::WardrobeShoe|Object::WardrobeValet)}
fn appliance164(obj:Object)->bool{matches!(obj,Object::Microwave(0)|Object::Station(4))}
fn aux164(obj:Object)->bool{matches!(obj,Object::WardrobeRail164|Object::WardrobeBasket164)}
fn bath_curtain196(obj:Object)->bool{matches!(obj,Object::BathCurtain192)}
fn vanity_drawer197(obj:Object)->bool{matches!(obj,Object::VanityDrawer192(0..=1))}
fn bathroom_manual197(obj:Object)->bool{bath_curtain196(obj)||vanity_drawer197(obj)}
fn expanded164(obj:Object)->bool{kitchen164(obj)||wardrobe164(obj)||appliance164(obj)||aux164(obj)||bathroom_manual197(obj)}

const SLOP:f32=4.;
const GIVE165:f64=0.46;
const COMMIT165:f32=0.14;
const SETTLED_EPS:f32=0.002;
const START_REACH:f32=1.34;
const KEEP_REACH:f32=1.54;

// Only authored position controls accept a directional fixture gesture.
pub(super) fn fixture_grip163(obj:Object)->bool {
    matches!(obj,Object::Fridge(0..=1)|Object::Door(0..=1)|Object::Drawer(0..=2)|
        Object::Station(0..=3)|Object::Window(0..=1)|Object::Curtain|Object::HallCurtain) || expanded164(obj)
}

#[derive(Clone, Copy)]
struct Grab {
    object:Object,
    picked:Vec3,
    axis:egui::Vec2,
    span:f32,
    original:f32,
    desired:f32,
    displacement:f32,
    hand:HandSide,
    moved:bool,
    held:bool,
}
#[derive(Clone, Copy)]
struct AwaitGrip165 { object:Object, until:f64 }
#[derive(Default)]
pub(super) struct Drag { grab:Option<Grab>, amount:f32, await165:Option<AwaitGrip165> }

fn egui_primary181(input:&InputState)->super::primary181::Primary {
    super::primary181::Primary::events(input.pointer.primary_pressed(),
        input.pointer.primary_down(),input.pointer.primary_released())
}

#[cfg(target_os="windows")]
fn physical_primary181(frame:&eframe::Frame)->Option<bool>{
    use raw_window_handle::{HasWindowHandle,RawWindowHandle};
    use windows_sys::Win32::UI::{
        WindowsAndMessaging::{GetForegroundWindow,GetSystemMetrics,SM_SWAPBUTTON},
        Input::KeyboardAndMouse::{GetAsyncKeyState,VK_LBUTTON,VK_RBUTTON},
    };
    let RawWindowHandle::Win32(w)=frame.window_handle().ok()?.as_raw() else{return None;};
    // No window activation, grabs, global hooks, keystrokes or injected clicks.
    // Sample the primary button only while our exact game window is foreground.
    unsafe {
        if GetForegroundWindow() as isize != w.hwnd.get(){return None;}
        let key=if GetSystemMetrics(SM_SWAPBUTTON)!=0{VK_RBUTTON}else{VK_LBUTTON};
        Some(GetAsyncKeyState(i32::from(key))<0)
    }
}

fn gesture_modifier(input:&InputState)->bool {
    input.modifiers.shift || input.modifiers.alt || input.modifiers.mac_cmd
        || (input.modifiers.command && !input.modifiers.ctrl)
}

fn goal(g:Grab,cancel:bool,current:f32)->f32 {
    if cancel || !g.moved {return g.original;}
    if matches!(g.object,Object::Curtain|Object::HallCurtain|Object::BathCurtain192|Object::Door(1)|Object::VanityDrawer192(0..=1)) {return current;}
    let delta=current-g.original;
    if delta.abs()>=COMMIT165 {if delta>0. {1.}else{0.}}else{g.original}
}

impl Room {
    pub(super) fn grip_context163(&self,desk_seat:bool)->bool {
        self.pointer.looking() && self.flight.is_none() && self.wheel.is_none()
            && (self.seat.is_none() || desk_seat && self.seat==Some(Object::Chair))
            && self.motion.is_none() && self.airtime==0. && !self.holding() && !self.lifting()
            && !self.busy_hand() && self.held_item().is_none() && self.carry.is_none()
            && self.water.held.is_none() && !self.remote.held && self.hand.is_none() && self.hammer.is_none()
            && !self.interactions.reserved()
            && !self.spatial_prep_owns_primary()
            && self.free_hand().is_none() && !self.tv.visible && !self.speaker.visible
            && !self.decor.visible && !self.chess.viewing()
    }
    fn drag109_allowed(&self)->bool {
        self.grip_context163(false) && !self.task_lamp.dragging
    }
    fn drag109_anchor(&self,obj:Object,picked:Vec3)->Vec3 {
        match obj {
            Object::FreezerTray(i @ 0..=2)=>self.kitchen.stock.tray_grab_anchor171(i,picked),
            o if kitchen164(o)=>self.kitchen_grip164(o),
            o if wardrobe164(o)=>self.wardrobe_grip164(o,picked),
            o if appliance164(o)=>self.appliance_grip164(o),
            o if aux164(o)=>self.aux_anchor164(o,picked),
            Object::Fridge(i)=>self.kitchen.grip(i),
            Object::Door(i)=>self.home.handle(i,self.eye),
            Object::Drawer(i)=>self.drawer(i)+Vec3::Z*0.058,
            Object::Station(i @ 0..=3)=>self.kitchen.galley.point(i),
            Object::Window(i)=>self.window_grip(i),
            Object::Curtain=>self.curtain_grip(picked),
            Object::HallCurtain=>self.home.curtain_grip(picked.x),
            Object::VanityDrawer192(0..=1)=>self.bath192_anchor(obj),
            Object::BathCurtain192=>{
                let mut p=self.bath192_anchor(obj);
                p.y=picked.y.clamp(0.990,1.575);
                p
            },
            _=>unreachable!("drag fixture"),
        }
    }
    fn drag109_value(&self,obj:Object)->f32 {
        match obj {
            o if kitchen164(o)=>self.kitchen_value164(o),
            o if wardrobe164(o)=>self.wardrobe_value164(o),
            o if appliance164(o)=>self.appliance_value164(o),
            o if aux164(o)=>self.aux_value164(o),
            Object::Fridge(i)=>self.kitchen.doors[i],
            Object::Door(i)=>self.home.slide[i],
            Object::Drawer(i)=>self.drawers[i]/DRAWER_TRAVEL,
            Object::Station(i @ 0..=3)=>self.kitchen.galley.slide[i],
            Object::Window(_)=>self.sash.abs(),
            Object::Curtain=>self.curtain,
            Object::HallCurtain=>self.home.curtain,
            Object::BathCurtain192=>self.bath_access192.curtain_position196(),
            Object::VanityDrawer192(i @ 0..=1)=>self.bath_access192.drawer_position197(i),
            _=>unreachable!("drag fixture"),
        }
    }
    pub(super) fn grip_input_ready154(&self,input:&InputState)->bool {
        !gesture_modifier(input) && ![Key::W,Key::A,Key::S,Key::D,Key::Space,Key::ArrowLeft,
            Key::ArrowRight,Key::ArrowUp,Key::ArrowDown,Key::V].into_iter().any(|key|input.key_down(key))
            && !super::pressed(input,Key::E)
    }
    fn drag109_candidate(&self)->Option<Grab> {
        if !self.drag109_allowed() {return None;}
        if let Some((kind,at))=self.wardrobe_target155(){
            if let Some(g)=self.aux_probe164(kind,at){return Some(g);}
        }
        let (raw,depth)=self.aim(true);
        let obj=raw?;
        if !fixture_grip163(obj) || self.target_from_aim(raw,depth)!=raw {return None;}
        let grab=self.drag109_probe118(obj,depth);
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_QA_GRIP154").is_some() && fixture_grip163(obj) {
            let ray=self.rotation()*Vec3::NEG_Z;
            let hit=self.eye+ray*depth;
            let at=self.drag109_anchor(obj,hit);let arm=at-self.eye;
            eprintln!("GRIP154_CLICK target={:?} eye={:?} rayhit={hit:?} handle={at:?} depth={depth:.4} lateral={:.4} depth_error={:.4} reach={:.4} visible={} captured={}",std::mem::discriminant(&obj),self.eye,arm.cross(ray).length(),arm.dot(ray)-depth,arm.length(),self.world_prompt_visible108(at,obj),grab.is_some());
        }
        grab
    }
    /// Uses the gaze that the HUD has already cast. Matching the same handle
    /// and depth gate as the actual gesture avoids advertising a false LMB.
    pub(super) fn drag_hint118(&self,object:Object,depth:f32)->Option<Vec3>{
        self.drag_hint155(object,depth).map(|(point,_)|point)
    }
    pub(super) fn drag_hint155(&self,object:Object,depth:f32)->Option<(Vec3,egui::Vec2)>{
        if self.drag109_held() || !self.drag109_allowed(){return None;}
        self.drag109_probe118(object,depth).and_then(|g|{
            if matches!(object,Object::Door(1)|Object::VanityDrawer192(0..=1)|Object::BathCurtain192){
                let test=|delta:f32|{
                    let to=(g.original+delta).clamp(0.,1.);
                    to!=g.original && self.drag_can_step163(object,g.original,to)
                };
                if !test(-0.018) && !test(0.018){return None;}
            }
            Some((self.drag109_anchor(g.object,g.picked),g.axis*if g.original>=0.5 {-1.}else{1.}))
        })
    }
    fn fridge_clear155(&self,i:usize,opening:bool)->bool{
        (i!=0 || self.kitchen.stock.lower_clear())
            && self.kitchen.clear_swing(i,self.eye,opening)
            && (!self.has_resident || self.kitchen.clear_swing(i,self.resident.position,opening))
    }
    fn drag_can_step163(&self,obj:Object,from:f32,to:f32)->bool {
        if (to-from).abs()<=f32::EPSILON{return true;}
        match obj {
            o if kitchen164(o)=>self.kitchen_allow164(o,from,to),
            o if wardrobe164(o)=>self.wardrobe_allow164(o,from,to),
            o if appliance164(o)=>self.appliance_allow164(o,from,to),
            o if aux164(o)=>self.aux_allow164(o),
            Object::Fridge(i)=>self.fridge_clear155(i,to>from),
            Object::Door(i)=>(i!=1 || !self.home.privacy203.locked) && (to>from || self.doorway_clear109(i)),
            Object::BathCurtain192=>self.bridge_curtain203(from,to),
            Object::VanityDrawer192(0..=1)=>self.bath192_drawer_clear(from,to),
            Object::Drawer(_)=>{
                let safe=|p:Vec3,r:f32| (p.x+0.863).abs()>0.199+r
                    || p.z> -2.097+DRAWER_TRAVEL*to+r || p.z< -2.78;
                to<from || safe(self.eye,0.20) && (!self.has_resident || safe(self.resident.position,0.25))
            }
            Object::Station(i @ 0..=3)=>{
                let z=self.kitchen.galley.point(i).z;
                let safe=|p:Vec3,r:f32| (p.z-z).abs()>0.29+r
                    || p.x> -3.16+0.385*to+r || p.x< -3.90;
                to<from || safe(self.eye,0.20) && (!self.has_resident || safe(self.resident.position,0.25))
            }
            _=>true,
        }
    }
    fn fridge_axis155(&self,i:usize)->egui::Vec2 {
        // The derivative of the authored positive Y hinge rotation, projected
        // from the same moving grip as the shelves and the drawn door.
        let arm=self.kitchen.grip(i)-super::kitchen::HINGE;
        let t=Vec3::Y.cross(arm).normalize_or_zero();
        let camera=self.rotation();
        let v=egui::vec2(t.dot(camera*Vec3::X),-t.dot(camera*Vec3::Y));
        if v.length_sq()>0.04 {v.normalized()} else {
            // Straight towards the camera: pull down, push up.
            egui::vec2(0.,if t.dot(camera*Vec3::Z)>=0. {1.}else{-1.})
        }
    }
    fn drag109_probe118(&self,obj:Object,depth:f32)->Option<Grab>{
        if !fixture_grip163(obj) || self.apartment.reserved(obj) || bathroom_manual197(obj) && !self.around_bath() {return None;}
        if let Object::Window(i)=obj {
            if self.sash.abs()>SETTLED_EPS && i!=usize::from(self.sash<0.) {return None;}
        }
        let original=self.drag109_value(obj);
        if !self.drag_can_step163(obj,original,if original<0.5 {(original+0.018).min(1.)}else{(original-0.018).max(0.)}) {return None;}
        let own_settling=self.drag109.grab.is_some_and(|g| !g.held && g.object==obj);
        if !own_settling && !expanded164(obj) && !matches!(obj,Object::Fridge(_)|Object::Curtain|Object::HallCurtain)
            && original>SETTLED_EPS && original<1.-SETTLED_EPS {return None;}
        let rotation=self.rotation();
        let ray=rotation*Vec3::NEG_Z;
        let picked=self.eye+ray*depth;
        let at=self.drag109_anchor(obj,picked);
        // A hit on the panel is not a hit on its handle. Both the distance
        // along the ray and the independent view from eye to handle must agree.
        let arm=at-self.eye;
        let radius=match obj {Object::Curtain|Object::HallCurtain=>0.16,Object::Door(_)|Object::Closet|Object::ClosetRight=>0.105,_=>0.095};
        let reach=if matches!(obj,Object::FreezerTray(_)){1.85}else if matches!(obj,Object::WardrobeShoe){1.52}else{START_REACH};
        if !depth.is_finite() || arm.length()>self.settings.reach_m.min(reach) || arm.dot(ray)<=0.
            || arm.cross(ray).length()>radius || (arm.dot(ray)-depth).abs()>0.22
            || !self.world_prompt_visible108(at,obj) {return None;}
        if !bathroom_manual197(obj) && !self.available(obj).iter().any(|a| matches!(a,Action::Open|Action::Close)
            || matches!(obj,Object::Station(0..=4)) && *a==Action::Inspect) {return None;}
        let axis_world=match obj {
            Object::BathCurtain192=>Vec3::NEG_Z,
            o if expanded164(o)=>Vec3::ZERO, // adapter projects the real mechanism
            Object::Fridge(_)=>Vec3::ZERO, // projected hinge tangent below
            Object::Door(0)=>-Vec3::X,
            Object::Door(_)=>Vec3::Z,
            Object::Window(i)=>Vec3::Z*if i==0 {1.}else{-1.},
            Object::Curtain=>Vec3::Z*if picked.z< -1.60 {1.}else{-1.},
            Object::HallCurtain=>Vec3::X*if picked.x<1.23 {1.}else{-1.},
            Object::Drawer(_)=>Vec3::Z,
            Object::Station(0..=3)=>Vec3::X,
            _=>unreachable!("drag fixture"),
        };
        let projected=egui::vec2(axis_world.dot(rotation*Vec3::X),-axis_world.dot(rotation*Vec3::Y));
        // Toward-camera travel projects to a point if viewed straight on:
        // downward means pulling a drawer out; sideways motions follow the rails.
        let axis=if kitchen164(obj){self.kitchen_axis164(obj)}
            else if wardrobe164(obj){self.wardrobe_axis164(obj)}
            else if appliance164(obj){self.appliance_axis164(obj)}
            else if let Object::Fridge(i)=obj {self.fridge_axis155(i)} else if matches!(obj,Object::Drawer(_)|Object::Station(0..=3)|Object::VanityDrawer192(0..=1)){egui::vec2(0.,1.)}
            else if projected.length_sq()>0.045 {projected.normalized()}
            else {egui::vec2(if axis_world.dot(rotation*Vec3::X)<0. {-1.}else{1.},0.)};
        let span=match obj {
            Object::FreezerTray(_)|Object::WardrobeValet|Object::WardrobeShoe=>78.,
            Object::KitchenCabinet(_)|Object::Microwave(0)|Object::Station(4)=>100.,
            Object::Closet|Object::ClosetRight=>132.,
            Object::Drawer(_)|Object::Station(0..=3)|Object::VanityDrawer192(0..=1)=>78.,Object::Window(_)=>106.,Object::Door(_)=>132.,Object::Fridge(_)=>124.,
            Object::Curtain=>155.,Object::HallCurtain=>180.,Object::BathCurtain192=>155.,_=>unreachable!()
        };
        let hand=self.action_hand(obj,if original>=0.5 {Action::Close}else{Action::Open});
        Some(Grab{object:obj,picked,axis,span,original,desired:original,
            displacement:0.,hand,moved:false,held:true})
    }
    pub(super) fn grip_closing163(&self,obj:Object)->bool{self.drag109_value(obj)>=0.5}
    pub(super) fn manual_station164(&self)->Option<usize>{
        self.drag109.grab.filter(|g|g.moved).and_then(|g|match g.object{
            Object::Station(i @ 0..=4)=>Some(i),_=>None,
        })
    }
    pub(super) fn drag109_door(&self)->Option<usize> {
        match self.drag109.grab.filter(|g| g.moved && (g.held || g.object==Object::Door(1))).map(|g|g.object) {
            Some(Object::Door(i))=>Some(i),_=>None,
        }
    }
    pub(super) fn bathroom_grab49(&self)->bool{
        self.drag109.grab.is_some_and(|g| matches!(g.object,Object::Door(1)|Object::VanityDrawer192(0..=1)|Object::BathCurtain192) && (g.held || g.moved))
    }
    pub(super) fn drag109_held(&self)->bool {self.drag109.grab.is_some_and(|g|g.held)}
    pub(super) fn drag109_moving(&self)->bool {self.drag109.grab.is_some_and(|g|g.held && g.moved)}

    pub(super) fn drag_cue110(&self)->Option<(Object,Vec3,egui::Vec2)> {
        let g=self.drag109.grab.filter(|g|g.held && g.moved)?;
        let value=self.drag109_value(g.object);
        let remaining=g.desired-value;
        // No cue at rest/at an end stop, including a held but parked hand.
        // Until then the sign follows the requested physical travel.
        if !remaining.is_finite() || remaining.abs()<=SETTLED_EPS
            || !self.drag_can_step163(g.object,value,value+remaining.signum()*remaining.abs().min(0.018)){return None;}
        let at=self.drag109_anchor(g.object,g.picked);
        let axis=g.axis*remaining.signum();
        (at.is_finite() && axis.x.is_finite() && axis.y.is_finite() && axis.length_sq()>0.05)
            .then_some((g.object,at,axis))
    }
    pub(super) fn drag109_finish(&mut self,cancel:bool) {
        self.drag109.await165=None;
        let Some(mut g)=self.drag109.grab.filter(|g| g.held) else {return;};
        let current=self.drag109_value(g.object);
        // Input can precede the next animation frame (e.g. motion + release
        // arrive together). Commit intent only along a free swept path.
        let target=if !cancel && self.drag_can_step163(g.object,current,g.desired){g.desired}else{current};
        g.desired=goal(g,cancel,target);
        if bath_curtain196(g.object) && self.bath_bridge203 {g.desired=g.desired.min(0.30);}
        if let Object::Door(i)=g.object {
            if g.moved && i!=1 {
                // Retain the real doorway collision check for both release and
                // abort. If someone stepped into the opening, let them pass.
                let open=g.desired>=0.5 || !self.doorway_clear109(i);
                self.set_door(i,open);
            }
        }
        if !g.moved {
            if bath_curtain196(g.object) {self.bath_access192.curtain_release_idle196();}
            if let Object::VanityDrawer192(i @ 0..=1)=g.object{self.bath_access192.drawer_release_idle197(i);}
        }
        g.held=false;
        self.drag109.grab=if g.moved {Some(g)}else{None};
    }
    fn press_target165(&self)->Option<Object>{
        if let Some((kind,at))=self.wardrobe_target155(){
            if let Some(g)=self.aux_probe164(kind,at){return Some(g.object);}
        }
        let (raw,depth)=self.aim(true);
        raw.filter(|&obj|fixture_grip163(obj) && self.target_from_aim(raw,depth)==raw)
    }
    fn pre_press_look165(&mut self,input:&InputState)->egui::Vec2{
        let mut pre=egui::Vec2::ZERO;
        for event in &input.events {
            match event {
                egui::Event::PointerButton{button:egui::PointerButton::Primary,pressed:true,..}=>break,
                egui::Event::MouseMoved(d) if d.x.is_finite() && d.y.is_finite()=>pre+=*d,
                _=>(),
            }
        }
        if pre.length_sq()>0. {
            // Raw samples ordered before pressing still belong to looking.
            // Winit backends that aggregate motion later leave this at zero.
            let scale=self.settings.mouse_sensitivity;
            self.yaw-=pre.x*scale;
            self.pitch=(self.pitch-pre.y*scale).clamp(-1.42,1.42);
        }
        pre
    }
    pub(super) fn room_primary181(&mut self,input:&InputState,frame:&eframe::Frame,active:bool)->super::primary181::Primary {
        let events=egui_primary181(input);
        #[cfg(target_os="windows")]
        {
            let lost=input.events.iter().any(|e|matches!(e,egui::Event::WindowFocused(false)));
            let seen=if active && input.focused && !lost {physical_primary181(frame)}else{None};
            self.input_primary181.reconcile(events,seen)
        }
        #[cfg(not(target_os="windows"))]
        {
            let _=(frame,active);
            events
        }
    }

    #[allow(dead_code)] // direct egui input exercises the legacy/native-event route in room-dev QA
    pub(super) fn drag109_input(&mut self,input:&InputState,mouse:egui::Vec2)->egui::Vec2 {
        self.drag_input181(input,mouse,egui_primary181(input))
    }

    pub(super) fn drag_input181(&mut self,input:&InputState,mut mouse:egui::Vec2,primary:super::primary181::Primary)->egui::Vec2 {
        if primary.cancel {
            self.drag109_finish(true);
            return egui::Vec2::ZERO;
        }
        let click=primary.pressed;
        let down=primary.down;
        let e=super::pressed(input,Key::E);
        if e && !self.drag109_held() && self.drag109.grab.is_some(){ self.drag109_reset(); }
        let walk=[Key::W,Key::A,Key::S,Key::D,Key::Space,Key::ArrowLeft,Key::ArrowRight,
                  Key::ArrowUp,Key::ArrowDown,Key::V].into_iter().any(|key|input.key_down(key));
        if gesture_modifier(input) || !self.drag109_allowed()
            || self.drag109.grab.is_some_and(|g|g.held && self.apartment.reserved(g.object))
            || walk && self.drag109_held() {
            self.drag109_finish(true);
            return mouse;
        }
        if e {
            self.drag109_finish(false);
            return mouse;
        }
        if primary.unordered_release && self.drag109_held(){
            self.drag109_finish(false);
            return mouse;
        }
        if click && down && primary.released && self.drag109_held(){
            // A release+press can be batched at high polling rates. The old
            // capture must not own the new click. Do not reuse ambiguous motion.
            self.drag109_finish(false);
            mouse=egui::Vec2::ZERO;
        }
        // No walk or flight inputs can reach this branch. The player has
        // deliberately captured this handle from an authorized position;
        // a door/drawer moving farther away need not stay inside hover range.
        // Per-step collision and post-gesture actor reach still apply.
        if !self.drag109_held(){
            if click {
                // Only egui button events can order motion preceding a press.
                // A recovered hardware edge starts at the last visible reticle.
                if primary.ordered_press {mouse-=self.pre_press_look165(input);}
                let candidate=self.drag109_candidate();
                let after=self.drag109.grab.filter(|g|!g.held);
                if let Some(g)=candidate.filter(|g|!walk && after.is_none_or(|old|old.object==g.object)){
                    self.bathroom_catch197(g.object);
                    self.drag109.grab=Some(g);
                    self.drag109.await165=None;
                }else if down{
                    // One short, same-target buffer only. Moving to a new
                    // object with the old button already held never grabs it.
                    let target=candidate.map(|g|g.object).or_else(||{
                        let old=after?;
                        self.press_target165().filter(|&o|o==old.object)
                    });
                    self.drag109.await165=target.map(|object|AwaitGrip165{object,until:input.time+GIVE165});
                }
            }else if let Some(pending)=self.drag109.await165{
                if !down || input.time>pending.until || self.press_target165()!=Some(pending.object){
                    self.drag109.await165=None;
                }else if !walk && self.drag109.grab.is_none_or(|g|g.object==pending.object){
                    if let Some(g)=self.drag109_candidate().filter(|g|g.object==pending.object){
                        self.bathroom_catch197(g.object);
                        self.drag109.grab=Some(g);
                        self.drag109.await165=None;
                    }
                }
            }
        }
        let Some(mut g)=self.drag109.grab.filter(|g|g.held) else {return mouse;};
        let mouse=if mouse.x.is_finite() && mouse.y.is_finite(){mouse}else{egui::Vec2::ZERO};
        // The cue the user grabbed defines the input axis until release. A
        // rotating hinge's projected tangent can flip mid-swing near head-on.
        let stride=mouse.dot(g.axis);
        // Keep excess input bounded so reversing at the end reacts at once.
        g.displacement=(g.displacement+stride).clamp(-g.original*g.span-SLOP,(1.-g.original)*g.span+SLOP);
        let net=g.displacement.signum()*(g.displacement.abs()-SLOP).max(0.);
        if !g.moved && net.abs()>0.01 {
            g.moved=true;
            let at=self.drag109_anchor(g.object,g.picked);
            match g.object {
                Object::Drawer(_)|Object::Station(0..=3)|Object::FreezerTray(_)|Object::WardrobeValet|Object::WardrobeShoe|Object::VanityDrawer192(0..=1)=>self.sound(if net>0. {"DrawerOpen"}else{"DrawerClose"},at),
                Object::Closet|Object::ClosetRight|Object::KitchenCabinet(_)=>self.sound(if net>0. {"ClosetOpen"}else{"ClosetClose"},at),
                Object::WardrobeBasket164|Object::WardrobeRail164=>self.sound(if net>0. {"DrawerOpen"}else{"DrawerClose"},at),
                Object::Curtain|Object::HallCurtain|Object::BathCurtain192=>self.sound(if net>0. {"CurtainClose"}else{"CurtainOpen"},at),
                Object::Fridge(_)=>self.sound(if net>0. {"FridgeOpen"}else{"FridgeClose"},at),
                Object::Window(_)=>self.sound("Latch",at),
                _=>(),
            }
        }
        g.desired=(g.original+net/g.span).clamp(0.,1.);
        self.drag109.grab=Some(g);
        if !down {self.drag109_finish(false);}
        // Leaving perpendicular motion alone lets the player still glance.
        mouse-g.axis*stride
    }
    pub(super) fn drag109_update(&mut self,dt:f32) {
        let Some(g)=self.drag109.grab else {return;};
        let dt=dt.clamp(0.,0.05);
        let value=self.drag109_value(g.object);
        let error=g.desired-value;
        let cap=if g.held {3.7}else{4.4};
        let next=if error.abs()<SETTLED_EPS {g.desired}
            else {(value+(error*(1.-(-24.*dt).exp())).clamp(-cap*dt,cap*dt)).clamp(0.,1.)};
        if g.moved {
            match g.object {
                o if expanded164(o)=>{
                    if self.drag_can_step163(o,value,next){
                        self.write164(o,next,!g.held && (next-g.desired).abs()<SETTLED_EPS);
                    }else if !g.held {
                        // Do not spring a door through a character. A partly
                        // open part remains selectable for the next gesture.
                        self.write164(o,value,true);
                        if let Some(live)=self.drag109.grab.as_mut(){live.desired=value;}
                    }
                }
                Object::Fridge(i)=>{
                    if self.drag_can_step163(g.object,value,next) {
                        self.kitchen.doors[i]=next;
                    } else if !g.held {
                        // Never spring through a newly occupied sweep, nor spin
                        // indefinitely waiting for it. Partial doors can re-grab.
                        if let Some(grab)=&mut self.drag109.grab {grab.desired=value;}
                    }
                }
                Object::Door(1)=>{
                    if self.drag_can_step163(g.object,value,next){
                        self.home.slide[1]=next;
                        if !g.held && (next-g.desired).abs()<SETTLED_EPS{
                            self.home.bath_detent49=((0.001..0.999).contains(&next)).then_some(next);
                            self.home.open[1]=next>=0.5;
                        }
                    }else if !g.held {
                        self.home.bath_detent49=((0.001..0.999).contains(&value)).then_some(value);
                        self.home.open[1]=value>=0.5;
                        if let Some(live)=self.drag109.grab.as_mut(){live.desired=value;}
                    }
                }
                Object::Door(i) if g.held => {
                    if self.drag_can_step163(g.object,value,next) {self.home.slide[i]=next;}
                }
                Object::Drawer(i) => {
                    if self.drag_can_step163(g.object,value,next) {
                        self.drawers[i]=next*DRAWER_TRAVEL;
                    } else if !g.held {
                        // A body in the way wins over the spring: close the
                        // drawer instead of allowing a partial obstruction.
                        if let Some(grab)=&mut self.drag109.grab {grab.desired=0.;}
                    }
                }
                Object::Station(i @ 0..=3)=>{
                    if self.drag_can_step163(g.object,value,next) {
                        self.kitchen.galley.slide[i]=next;
                        if !g.held && (next-g.desired).abs()<SETTLED_EPS {
                            self.kitchen.galley.open[i]=g.desired>=0.5;
                        }
                    } else if !g.held {
                        if let Some(grab)=&mut self.drag109.grab {grab.desired=0.;}
                    }
                }
                Object::Window(i)=>self.drag_sash109(i,next),
                Object::Curtain=>{self.curtain=next;self.closed=next>=0.5;}
                Object::HallCurtain=>self.home.curtain=next,
                _=>(),
            }
        }
        let lifting=g.held && g.moved;
        let target=if lifting {1.}else{0.};
        self.drag109.amount+=(target-self.drag109.amount)*(1.-(-22.*dt).exp());
        let settled=matches!(g.object,Object::Door(0)) || error.abs()<SETTLED_EPS;
        if !g.held && (!g.moved || settled && self.drag109.amount<0.013) {
            let await165=self.drag109.await165;
            self.drag109=Drag{await165,..Drag::default()};
        }
    }
    fn bathroom_catch197(&mut self,obj:Object){
        if obj==Object::Door(1){self.home.bath_detent49=None;}
        if bath_curtain196(obj){self.bath_access192.curtain_catch196();}
        if let Object::VanityDrawer192(i @ 0..=1)=obj{self.bath_access192.drawer_catch197(i);}
    }
    fn write164(&mut self,obj:Object,next:f32,settled:bool){
        if kitchen164(obj){self.kitchen_write164(obj,next,settled);}
        else if wardrobe164(obj){self.wardrobe_write164(obj,next,settled);}
        else if appliance164(obj){self.appliance_write164(obj,next,settled);}
        else if aux164(obj){self.aux_write164(obj,next);}
        else if bath_curtain196(obj){
            let next=if self.bath_bridge203 {next.min(0.30)} else {next};
            self.bath_access192.curtain_write196(next,settled);
        }
        else if let Object::VanityDrawer192(i @ 0..=1)=obj{self.bath_access192.drawer_write197(i,next,settled);}
    }
    pub(super) fn drag109_reset(&mut self) {
        self.drag109_finish(true);
        if let Some(g)=self.drag109.grab {
            match g.object {
                Object::Door(1)=>{
                    let at=self.home.slide[1];
                    self.home.bath_detent49=((0.001..0.999).contains(&at)).then_some(at);
                    self.home.open[1]=at>=0.5;
                }
                o @ (Object::VanityDrawer192(0..=1)|Object::BathCurtain192)=>{
                    let at=self.drag109_value(o);
                    self.write164(o,at,true);
                }
                o if expanded164(o)=>{
                    let value=self.drag109_value(o);
                    let next=if self.drag_can_step163(o,value,g.desired){g.desired}else{value};
                    self.write164(o,next,true);
                },
                Object::Fridge(i)=>{if self.fridge_clear155(i,g.desired>self.kitchen.doors[i]) {self.kitchen.doors[i]=g.desired;}},
                Object::Drawer(i)=>self.drawers[i]=g.desired*DRAWER_TRAVEL,
                Object::Station(i @ 0..=3)=>{
                    self.kitchen.galley.slide[i]=g.desired;self.kitchen.galley.open[i]=g.desired>=0.5;
                }
                Object::Window(i)=>self.drag_sash109(i,g.desired),
                Object::Curtain=>{self.curtain=g.desired;self.closed=g.desired>=0.5;}
                Object::HallCurtain=>self.home.curtain=g.desired,
                _=>(),
            }
        }
        self.drag109=Drag::default();
    }
    pub(super) fn drag109_has_pose(&self)->bool {self.drag109.amount>=0.013}
    pub(super) fn drag109_hand(&self)->Option<(Object,Vec3,HandSide,f32)> {
        let g=self.drag109.grab.filter(|g|g.moved)?;
        if self.drag109.amount<0.013 || self.motion.is_some() || self.hand.is_some() || self.hands_full(){return None;}
        let at=self.drag109_anchor(g.object,g.picked);
        (self.eye.distance(at)<KEEP_REACH).then_some((g.object,at,g.hand,smooth(self.drag109.amount)))
    }
    pub(super) fn drag109_camera(&self,base:Quat)->Quat {
        if !self.interaction_camera_assist{return base;}
        let Some((_,at,_,weight))=self.drag109_hand() else {return base;};
        let dir=(at-self.eye).normalize_or_zero();
        let local=base.conjugate()*dir;
        if local.z>=-0.25 {return base;}
        // Additive presentation only: the real look, ray, FOV and controls
        // never move on their own. Let go and the bias eases to zero.
        let yaw=(-local.x).atan2(-local.z).clamp(-0.035,0.035)*weight*0.60;
        let pitch=local.y.clamp(-1.,1.).asin().clamp(-0.035,0.035)*weight*0.60;
        base*Quat::from_rotation_y(yaw)*Quat::from_rotation_x(pitch)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    fn fixture(object:Object,original:f32)->Grab{
        Grab{object,picked:Vec3::ZERO,axis:egui::vec2(1.,0.),span:100.,
            original,desired:original,displacement:0.,hand:HandSide::Right,moved:true,held:true}
    }
    #[test]
    fn snap_cancel_and_partial_curtains() {
        let g=fixture(Object::Door(0),0.);
        assert_eq!(goal(g,false,0.12),0.);
        assert_eq!(goal(g,false,0.46),1.);
        assert_eq!(goal(g,true,0.69),0.);
        let g=fixture(Object::Window(1),1.);
        assert_eq!(goal(g,false,0.55),0.);
        assert_eq!(goal(g,true,0.55),1.);
        let g=fixture(Object::HallCurtain,0.5);
        assert_eq!(goal(g,false,0.31),0.31);
        assert_eq!(goal(g,true,0.31),0.5);
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify109(){
    use egui::{Event,Modifiers,PointerButton,RawInput};
    let mut r=Room::default();
    r.home.open[0]=false;
    r.home.slide[0]=0.;
    r.eye=Vec3::new(0.,1.58,3.78);
    let handle=r.home.handle(0,r.eye);
    let d=(handle-r.eye).normalize();
    r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    assert!(r.aim(true).0==Some(Object::Door(0)),"drag109 actual exposed door handle ray");
    let ctx=egui::Context::default();
    let mouse_at=egui::pos2(500.,320.);
    let make=|pressed|Event::PointerButton{pos:mouse_at,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
    let _=ctx.run(RawInput{events:vec![make(true)],..Default::default()},|ctx|{
        ctx.input(|i|{r.drag109_input(i,egui::Vec2::ZERO);});
    });
    assert!(r.drag109_held(),"actual LMB near handle captures gesture");
    assert!(!r.drag109_moving(),"plain click does not move fixture");
    assert!(r.drag_cue110().is_none(),"idle held button has no movement cue");
    let g=r.drag109.grab.unwrap();
    let mouse=g.axis*(g.span*0.88);
    let _=ctx.run(RawInput::default(),|ctx|{ctx.input(|i|{r.drag109_input(i,mouse);});});
    assert!(r.drag109_moving());
    let (object,at,axis)=r.drag_cue110().expect("active door has an anchored cue");
    assert!(object==Object::Door(0) && at.distance(r.home.handle(0,r.eye))<0.0001);
    assert!(axis.dot(g.axis)>0.999,"opening cue follows the physical gesture");
    for _ in 0..15{r.drag109_update(0.016);}
    assert!(r.home.slide[0]>0.45);
    assert!(r.drag109_hand().is_some(),"gesture uses actual hand at moving handle");
    let base=r.rotation();
    r.interaction_camera_assist=false;
    assert_eq!(r.drag109_camera(base),base,"accessibility toggle disables camera bias");
    let old=r.drag109.grab.expect("active fixture");
    let mut reversal=old;reversal.desired=0.;
    r.drag109.grab=Some(reversal);
    let (_,_,direction)=r.drag_cue110().expect("reverse cue");
    assert!(direction.dot(g.axis)< -0.999,"reverse movement flips the cue");
    r.drag109.grab=Some(old);
    for _ in 0..120{r.drag109_update(0.016);}
    assert!(r.drag_cue110().is_none(),"at target while held, cue disappears");
    r.drag109_finish(false);
    assert!(r.home.open[0],"released door settles open");
    assert!(r.drag_cue110().is_none(),"release never retains an arrow");
    eprintln!("DRAG_CUE110_OK held threshold, real anchor, reverse, completed, released");
    let g=Grab{object:Object::HallCurtain,picked:Vec3::ZERO,axis:egui::vec2(1.,0.),span:100.,original:0.5,desired:0.3,displacement:0.,hand:HandSide::Right,moved:true,held:true};
    assert_eq!(goal(g,false,0.31),0.31);
    assert_eq!(goal(g,true,0.31),0.5);
    eprintln!("DRAG109_OK actual handle ray, LMB capture, threshold, partial travel, physical grip, camera toggle and release");
}
#[cfg(feature="room-dev")]
pub(super) fn verify181()->String {
    use egui::{Event,RawInput};
    use std::fmt::Write;
    let mut out=String::new();
    for (obj,name) in [(Object::Door(0),"door"),(Object::Curtain,"curtain"),
                       (Object::Station(0),"kitchen-drawer"),(Object::Closet,"wardrobe")] {
        let mut r=Room::default();
        r.has_resident=false;
        if obj==Object::Closet {r.closet_open=false;r.slide=0.;}
        else{qa_seed118(&mut r,obj,0.);}
        let mut found=None;
        'pose: for side in [-1.,1.] {
            for dist in [0.68,0.82,0.96,0.48,1.08,0.56,0.40] {
                for shift in [0.,0.2,-0.2,0.36,-0.36] {
                    for height in [1.58,1.06] {
                        if obj==Object::Closet {
                            let p=r.wardrobe_grip164(obj,Vec3::ZERO);
                            r.eye=Vec3::new(p.x-dist,height,p.z+shift);
                            if !r.walkable(r.eye){continue;}
                            let dir=(p-r.eye).normalize();
                            r.yaw=(-dir.x).atan2(-dir.z);r.pitch=dir.y.asin();
                        }else if qa_pose118(&mut r,obj,side,dist,shift,height).is_none(){continue;}
                        if let Some(g)=r.drag109_candidate().filter(|g|g.object==obj){found=Some(g);break 'pose;}
                    }
                }
            }
        }
        let grip=found.unwrap_or_else(||panic!("LMB181 actual ray missing {name}"));
        let ctx=egui::Context::default();
        let mut native=super::primary181::NativePrimary::default();
        let mut frame=|r:&mut Room,physical,events| {
            let _=ctx.run(RawInput{events,..Default::default()},|c|c.input(|i|{
                let edge=native.reconcile(egui_primary181(i),physical);
                let delta=i.pointer.motion().unwrap_or_else(||i.pointer.delta());
                r.drag_input181(i,delta,edge);
            }));
        };
        frame(&mut r,Some(false),vec![Event::PointerGone]);
        // Sample held at app boundary with no egui PointerButton or position.
        // Include first raw motion *on* that frame; it belongs to the fixture.
        frame(&mut r,Some(true),vec![Event::MouseMoved(grip.axis*(grip.span*0.33))]);
        assert!(r.drag109_held()&&r.drag109_moving(),"LMB181 dropped initial press {name}");
        frame(&mut r,Some(true),vec![Event::MouseMoved(grip.axis*(grip.span+0.10))]);
        for _ in 0..48{r.drag109_update(0.016);r.tick(0.016);}
        assert!(r.drag109_value(obj)>0.20,"LMB181 no physical travel {name}");
        // A raw opposite sample after a lost release cannot reverse the result.
        frame(&mut r,Some(false),vec![Event::MouseMoved(-grip.axis*grip.span*2.)]);
        assert!(!r.drag109_held(),"LMB181 latched after missed release {name}");
        for _ in 0..100{r.drag109_update(0.016);r.tick(0.016);}
        assert!(r.drag109_value(obj)>0.20,"LMB181 post-release raw changed intent {name}");
        writeln!(out,"LMB181 {name}: actual fixture ray, no egui position/edges, raw motion and graceful release PASS").unwrap();
    }
    // Common overlay/focus takeover: even with a held hardware button and raw
    // motion on return, the new lane must wait for a real release/new press.
    let mut r=Room::default();
    let obj=Object::Door(0);
    qa_seed118(&mut r,obj,0.);
    r.has_resident=false;
    r.eye=Vec3::new(0.,1.58,3.78);
    let handle=r.home.handle(0,r.eye);
    let d=(handle-r.eye).normalize();
    r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    let grip=r.drag109_candidate().expect("LMB181 overlay fixture real door ray");
    let c=egui::Context::default();
    let mut state=super::primary181::NativePrimary::default();
    for (hardware,events,expected) in [
        (Some(false),vec![],false),(Some(true),vec![Event::MouseMoved(grip.axis*15.)],true),
        (None,vec![Event::WindowFocused(false),Event::PointerGone],false),
        (Some(true),vec![Event::WindowFocused(true),Event::MouseMoved(grip.axis*90.)],false),
        (Some(false),vec![],false),(Some(true),vec![],true),
    ] {
        let _=c.run(RawInput{events,..Default::default()},|cx|cx.input(|i|{
            let p=state.reconcile(egui_primary181(i),hardware);
            r.drag_input181(i,egui::Vec2::ZERO,p);
        }));
        assert_eq!(r.drag109_held(),expected,"LMB181 overlay/focus reacquisition epoch");
    }
    out.push_str("LMB181 overlay/focus loss cancels; return while held cannot acquire; new down acquires PASS
");
    eprintln!("LMB181_NATIVE_MATRIX_OK {}",out.lines().count());
    out
}

#[cfg(feature="room-dev")]
pub(super) fn verify_bath_repeat196()->String {
    use egui::{Event,RawInput,Modifiers,Rect,Pos2};
    fn look(r:&mut Room,p:Vec3,a:Vec3){
        r.eye=p;let d=(a-p).normalize();
        r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
    }
    let shutter=Object::BathCurtain192;
    let mut r=Room::default();
    r.has_resident=false;
    let aisle=Vec3::new(5.305,1.58,5.239);
    let faucet=super::bath::SHOWER_CONTROL;
    for (pos,expected) in [(0.,Object::Shower),(1.,Object::Solid)]{
        r.bath_access192.curtain_write196(pos,true);
        look(&mut r,aisle,faucet);
        assert!(r.aim(true).0==Some(expected),"opaque curtain must not leak shower target");
        assert_eq!(r.world_prompt_visible108(faucet,Object::Shower),pos==0.);
    }
    // At both intermediate poses, check the real moving edge from either side.
    for pose in [0.,0.32,0.64,1.]{
        r.bath_access192.curtain_write196(pose,true);
        let a=r.bath192_anchor(shutter);
        for side in [-1.,1.]{
            look(&mut r,a+Vec3::new(side*0.47,0.21,-0.09),a);
            assert!(r.aim(true).0==Some(shutter),"moving edge hidden: {pose} {side}");
            assert!(r.drag109_candidate().is_some(),"moving edge not graspable: {pose} {side}");
        }
    }
    r.bath_access192.curtain_write196(0.32,true);
    let p=r.bath192_anchor(shutter);
    look(&mut r,p+Vec3::new(-0.62,0.19,-0.08),p);
    let grip=r.drag109_candidate().expect("curtain grab real ray");
    let c=egui::Context::default();
    let mut native=super::primary181::NativePrimary::default();
    for (hardware,events,expected) in [
        (Some(false),vec![Event::PointerGone],false),
        (Some(true),vec![Event::MouseMoved(grip.axis*22.)],true),
        (None,vec![Event::WindowFocused(false),Event::PointerGone],false),
        (Some(true),vec![Event::WindowFocused(true),Event::MouseMoved(grip.axis*91.)],false),
        (Some(false),vec![],false),(Some(true),vec![Event::MouseMoved(grip.axis*27.)],true),
    ] {
        let _=c.run(RawInput{events,..Default::default()},|cx|cx.input(|i|{
            let e=native.reconcile(egui_primary181(i),hardware);
            r.drag_input181(i,i.pointer.motion().unwrap_or_else(||i.pointer.delta()),e);
        }));
        assert_eq!(r.drag109_held(),expected);
        for _ in 0..12{r.drag109_update(0.016);r.tick(0.016);}
    }
    let moved=r.bath_access192.curtain_position196();
    assert!(moved>0.34,"curtain did not move via recovered LMB");
    let _=c.run(RawInput::default(),|cx|cx.input(|i|{
        let e=native.reconcile(egui_primary181(i),Some(false));
        r.drag_input181(i,egui::Vec2::ZERO,e);
    }));
    for _ in 0..60{r.drag109_update(0.016);r.tick(0.016);}
    assert!(r.bath_access192.curtain_position196()>0.34 && !r.drag109_held());
    let pos=r.bath_access192.curtain_position196();
    for _ in 0..60{r.drag109_update(0.016);r.tick(0.016);}
    assert_eq!(r.bath_access192.curtain_position196(),pos);
    // Native E routing rather than calling act directly.
    let mut r=Room::default();
    r.has_resident=false;
    let tank=Room::TOILET_FLUSH192;
    look(&mut r,Vec3::new(5.17,1.58,5.65),tank);
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(1100.,710.));
    let eg=egui::Context::default();
    let _=eg.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,
        repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    assert!(r.motion.as_ref().is_some_and(|m|m.object==Object::Toilet && m.action==Action::On)
        && r.wheel.is_none(),"exact cistern aim E should flush directly");
    for opened in [false,true]{
        for x in [3.35,4.60]{
            let mut door=Room::default();
            door.has_resident=false;
            door.home.slide[1]=if opened {1.} else {0.};
            door.home.open[1]=opened;
            let eye=Vec3::new(x,1.58,5.48);
            let grip=door.home.handle(1,eye);
            look(&mut door,Vec3::new(x,eye.y,grip.z),grip);
            assert!(door.aim(true).0==Some(Object::Door(1)));
            assert!(door.drag109_candidate().is_some(),"bath door LMB grip {opened} {x}");
            let eg=egui::Context::default();
            let _=eg.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,
                repeat:false,modifiers:Modifiers::NONE}],..Default::default()},|cx|cx.input(|i|door.compact_interaction_input(i,rect)));
            for _ in 0..85{door.tick(0.016);}
            assert!(door.home.open[1]!=opened && door.wheel.is_none(),"bath door E state {opened} {x}");
        }
    }
    for i in 0..2{
        let mut room=Room::default();room.has_resident=false;
        let fixture=Object::VanityDrawer192(i);
        let grip=room.bath192_anchor(fixture);
        look(&mut room,Vec3::new(4.88,1.44,5.73),grip);
        assert!(room.aim(true).0==Some(fixture));
        let sensible=room.drag109_candidate().expect("vanity drawable from free aisle");
        let eg=egui::Context::default();
        let mut hardware=super::primary181::NativePrimary::default();
        for (held,events) in [(false,vec![Event::PointerGone]),(true,vec![Event::MouseMoved(sensible.axis*(sensible.span+7.))]),(false,vec![])]{
            let _=eg.run(RawInput{events,..Default::default()},|cx|cx.input(|inp|{
                let e=hardware.reconcile(egui_primary181(inp),Some(held));
                room.drag_input181(inp,inp.pointer.motion().unwrap_or_else(||inp.pointer.delta()),e);
            }));
            for _ in 0..45{room.drag109_update(0.016);room.tick(0.016);}
        }
        assert!(room.drag109_value(fixture)>0.995 && !room.drag109_held(),"vanity LMB cycle {i}");
        let grip=room.bath192_anchor(fixture);
        look(&mut room,Vec3::new(4.88,1.44,5.73),grip);
        assert!(room.drag109_candidate().is_some(),"moving vanity handle was lost {i}");
    }
    "PASS vanity drawers: recovered LMB on actual moving handles.\nPASS: opaque curtain blocks hidden shower and HUD ray; open cloth restores aim. Edge grips from both sides at four poses; LMB focus cancellation/reacquisition and partial hold; exact cistern E flush; both door faces and endpoints acquire LMB and toggle via E.\n".into()
}

#[cfg(feature="room-dev")]
fn qa_seed118(room:&mut Room,obj:Object,value:f32){
    match obj{
        Object::Fridge(i)=>room.kitchen.doors[i]=value,
        Object::Door(i)=>{room.home.slide[i]=value;room.home.open[i]=value>=0.5;},
        Object::Drawer(i)=>room.drawers[i]=value*DRAWER_TRAVEL,
        Object::Station(i)=>{room.kitchen.galley.slide[i]=value;room.kitchen.galley.open[i]=value>=0.5;},
        Object::Window(i)=>room.drag_sash109(i,value),
        Object::Curtain=>{room.curtain=value;room.closed=value>=0.5;},
        Object::HallCurtain=>room.home.curtain=value,
        _=>unreachable!("physical control QA"),
    }
}
#[cfg(feature="room-dev")]
fn qa_pose118(room:&mut Room,obj:Object,side:f32,distance:f32,stride:f32,height:f32)->Option<(Option<Object>,f32)>{
    let normal=match obj{
        Object::Door(0)=>Vec3::Z*side,Object::Door(_)=>Vec3::X*side,
        Object::Drawer(_)=>Vec3::Z,
        Object::HallCurtain=>-Vec3::Z,
        _=>Vec3::X,
    };
    let across=Vec3::Y.cross(normal);
    let point=match obj{
        Object::Door(i)=>{
            let (_,base,_)=super::home::door(i,0.);
            room.home.handle(i,base+normal)
        },
        Object::Curtain=>room.curtain_grip(Vec3::new(-2.,height,-1.6+side)),
        Object::HallCurtain=>room.home.curtain_grip(if side<0.{-1.05}else{3.55}),
        _=>room.drag109_anchor(obj,Vec3::ZERO),
    };
    let eye=point+normal*distance+across*stride;
    room.eye=Vec3::new(eye.x,height,eye.z);
    if !room.walkable(room.eye){return None;}
    if let Object::Door(i)=obj {if !room.doorway_clear109(i){return None;}}
    let d=(point-room.eye).normalize_or_zero();
    room.yaw=(-d.x).atan2(-d.z);room.pitch=d.y.asin();
    let (raw,depth)=room.aim(true);
    if raw!=Some(obj) || room.target()!=Some(obj){return None;}
    let picked=room.eye+d*depth;
    let leaf_ok=match obj{
        Object::Curtain=>(picked.z< -1.60)==(side<0.),
        Object::HallCurtain=>(picked.x<1.23)==(side<0.),
        _=>true,
    };
    leaf_ok.then_some((raw,depth))
}

#[cfg(feature="room-dev")]
pub(super) fn verify118()->String{
    use egui::{Event,Modifiers,PointerButton,RawInput};
    fn event(pressed:bool)->Event{
        Event::PointerButton{pos:egui::pos2(400.,300.),button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}
    }
    fn turn(room:&mut Room,g:Grab,finish:f32)->bool{
        let ctx=egui::Context::default();
        let _=ctx.run(RawInput{events:vec![event(true)],..Default::default()},|ctx|ctx.input(|i|{
            room.drag109_input(i,egui::Vec2::ZERO);
        }));
        if !room.drag109_held()||room.drag109_moving(){return false;}
        let mouse=g.axis*(if finish>g.original{1.}else{-1.})*(g.span+SLOP+2.);
        let _=ctx.run(RawInput{events:vec![Event::MouseMoved(mouse)],..Default::default()},|ctx|ctx.input(|i|{
            room.drag109_input(i,i.pointer.motion().unwrap_or(mouse));
        }));
        if !room.drag109_moving(){return false;}
        for _ in 0..110{room.drag109_update(0.016);}
        let _=ctx.run(RawInput{events:vec![event(false)],..Default::default()},|ctx|ctx.input(|i|{
            room.drag109_input(i,egui::Vec2::ZERO);
        }));
        for _ in 0..120{room.drag109_update(0.016);room.home.tick_doors(0.016);}
        !room.drag109_held() && (room.drag109_value(g.object)-finish).abs()<0.005
    }
    // The narrow legal spot at the back sash must pick its real latch when
    // curtains are retracted, but must never reach through drawn cloth.
    let mut sash_probe=Room::default();
    sash_probe.has_resident=false;
    let window=Object::Window(0);
    if let Some((_,depth))=qa_pose118(&mut sash_probe,window,1.,0.40,0.,1.58){
        assert!(sash_probe.drag_hint118(window,depth).is_some());
        sash_probe.curtain=1.;sash_probe.closed=true;
        assert!(!sash_probe.world_prompt_visible108(sash_probe.window_grip(0),window));
        assert!(sash_probe.aim(true).0!=Some(window));
        eprintln!("SASH118_NARROW_STRIP_OK open curtain latch, drawn curtain occlusion");
    }
    let mut report=String::new();
    // All other Object families keep their own input. None can become a
    // directional capture simply because its option is called Open/Pull/Move.
    use Object::*;
    let mut inert=Room::default();inert.has_resident=false;
    let negative=[
        Chair,Mug,Lamp,CeilingSwitch,Bed,
        Monitor(0),Resident,Solid,Beanbag(0),Desk,CoffeeTable,Game(0),Book(0),Speaker,Kit(0),
        Cigarette,Tower,BedCabinet,BedsideLamp,Remote,Phone,MediaUnit,Light(0),Entrance,Sofa,
        Kitchen,DiningTable,DiningChair(0),Workbench,Television,Console,FridgeFood,
        Microwave(1),Beverage(0),BeverageSpot(0),FreePlacement,LooseMeal(0),
        Stove,Prep,Soup,Snack,Appliance(super::appliances::Tool::Blender),Tea(0),Pan,Plate,
        Station(5),Bath,Shower,Toilet,
        FridgeNote(0),StockFood(0),StockLanding,BarFlavor(0),Cookbook,
    ];
    for obj in negative {
        assert!(!fixture_grip163(obj) && inert.drag_hint118(obj,0.72).is_none(),"false generic grip");
    }
    report.push_str(&format!("GRIP163_NO_FALSE_GENERIC_DRAG {} negative object cases\n",negative.len()));
    let mut blocked=Room::default();blocked.has_resident=false;
    blocked.eye=Vec3::new(-0.863,1.58,-1.94);
    assert!(!blocked.drag_can_step163(Drawer(1),0.,0.018));
    assert!(blocked.drag_can_step163(Drawer(1),1.,0.98));
    blocked.eye=blocked.kitchen.galley.point(0)+Vec3::X*0.05;
    assert!(!blocked.drag_can_step163(Station(0),0.,0.018));
    assert!(blocked.drag_can_step163(Station(0),1.,0.98));
    blocked.eye=super::home::door(0,0.).1;
    assert!(!blocked.drag_can_step163(Door(0),1.,0.98));
    assert!(blocked.drag_can_step163(Door(0),0.,0.018));
    blocked.seat=Some(Chair);assert!(!blocked.drag109_allowed());
    blocked.seat=None;blocked.phone.held=true;assert!(!blocked.drag109_allowed());
    blocked.phone.held=false;blocked.wheel=Some(Door(0));assert!(!blocked.drag109_allowed());
    report.push_str("GRIP163_CLEARANCE_AND_MODE_OK blocked doorway/drawers, seated, occupied hand, radial\n");
    for i in 0..2 {
        let obj=Object::Door(i);
        for side in [-1.,1.] {
            let mut edge=Room::default();edge.has_resident=false;
            qa_seed118(&mut edge,obj,0.);
            let mut valid=false;
            'poses: for h in [1.06,1.58] {for sep in [0.65,0.7,0.8,0.9,1.0] {
                let Some((_,depth))=qa_pose118(&mut edge,obj,side,sep,0.,h) else{continue};
                if edge.drag_hint118(obj,depth).is_none(){continue;}
                let at=edge.home.handle(i,edge.eye);
                let arm=at-edge.eye;let to=arm.normalize();
                let across=(Vec3::Y-to*to.dot(Vec3::Y)).normalize_or_zero();
                let mut pair=true;
                for (offset,expect) in [(0.102f32,true),(0.108f32,false)] {
                    let sine=offset/arm.length();let d=to*(1.-sine*sine).sqrt()+across*sine;
                    edge.yaw=(-d.x).atan2(-d.z);edge.pitch=d.y.asin();
                    let (hit,dep)=edge.aim(true);let take=hit==Some(obj)&&edge.drag_hint118(obj,dep).is_some();
                    pair &= take==expect;
                }
                if pair {valid=true;break 'poses;}
            }}
            use std::fmt::Write;
            let _=writeln!(report,"GRIP154_EDGE door={i} side={side:+.0} real-ray offsets=0.102/0.108 {}",if valid{"PASS"}else{"UNVERIFIED"});
        }
    }
    // Freezer drawers must win over a generic door gesture, for the
    // original E path and for both drag capture and spring resolution.
    inert.kitchen.doors[0]=1.;inert.kitchen.stock.slide[1]=1.;
    assert!(inert.available(Object::Fridge(0)).is_empty() && !inert.fridge_clear155(0,false));
    inert.kitchen.stock.slide[1]=0.;
    let mut guarded=Room::default();guarded.has_resident=false;
    guarded.eye=super::kitchen::moved(Vec3::new(-3.08,1.2,4.2),0.48);
    for i in 0..2 {assert!(!guarded.fridge_clear155(i,true));}
    report.push_str("FRIDGE155_TRAY_AND_SWEEP_INTERLOCK PASS\n");
    let cases=[
        ("fridge-upper",Object::Fridge(1),false),("freezer-lower",Object::Fridge(0),false),
        ("hall-slider",Object::Door(0),true),("bath-slider",Object::Door(1),true),
        ("pc-drawer-1",Object::Drawer(0),false),("pc-drawer-2",Object::Drawer(1),false),
        ("pc-drawer-3",Object::Drawer(2),false),
        ("galley-drawer-1",Object::Station(0),false),("galley-drawer-2",Object::Station(1),false),
        ("galley-drawer-3",Object::Station(2),false),("galley-drawer-4",Object::Station(3),false),
        ("near-sash",Object::Window(0),false),("far-sash",Object::Window(1),false),
        ("bedroom-curtains",Object::Curtain,true),("living-curtains",Object::HallCurtain,true),
    ];
    let mut passed=0;
    let mut total=0;
    for (name,obj,two_sides) in cases{
        for &side in if two_sides{&[-1.,1.][..]}else{&[1.][..]}{
            for original in [0.,1.]{
                total+=1;
                let mut room=Room::default();
                room.has_resident=false;
                qa_seed118(&mut room,obj,original);
                let finish=1.-original;
                let mut ok=false;
                let mut attempted=0;
                let mut camera=None;
                'poses: for height in [1.58,1.06]{
                    // The closed back-sash latch is beside the floor plant.
                    // 0.40m samples the actual walkable strip, not the plant body.
                    for separation in [0.65,0.78,0.92,0.47,1.08,0.55,0.40]{
                        for stride in [0.,0.2,-0.2,0.36,-0.36]{
                            let Some((raw,depth))=qa_pose118(&mut room,obj,side,separation,stride,height) else{continue;};
                            let Some(grab)=raw.and_then(|o|room.drag109_probe118(o,depth)) else{continue;};
                            assert!(room.drag_hint118(obj,depth).is_some(),"shared HUD must announce available grab");
                            attempted+=1;
                            let eye=room.eye;
                            let at=grab.picked;
                            let grip=room.drag109_anchor(obj,at);
                            let ray=room.rotation()*Vec3::NEG_Z;
                            let lateral=(grip-eye).cross(ray).length();
                            let depth_error=(grip-eye).dot(ray)-depth;
                            if turn(&mut room,grab,finish){
                                ok=true;camera=Some((eye,at,grip,lateral,depth_error));break 'poses;
                            }
                            room.drag109_reset();
                            qa_seed118(&mut room,obj,original);
                        }
                    }
                }
                if ok{passed+=1;}
                let message=format!("{name} side={side:+.0} {original:.0}->{finish:.0}: {} ({attempted} handle rays)\n",
                    if ok{"PASS"}else{"UNVERIFIED"});
                report.push_str(&message);
                if let Some((e,a,grip,lateral,depth_error))=camera{
                    use std::fmt::Write;
                    let _=writeln!(report,"  camera={:.4},{:.4},{:.4},{:.4},{:.4},{:.4}",e.x,e.y,e.z,a.x,a.y,a.z);let _=writeln!(report,"  GRIP154 handle={grip:?} rayhit={a:?} lateral={lateral:.5} depth_error={depth_error:.5} captured/released=true");
                }
            }
        }
    }
    let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
    for (obj,other,name) in [(Object::Curtain,Object::HallCurtain,"bedroom"),(Object::HallCurtain,Object::Curtain,"living")]{
        let mut room=Room::default();room.has_resident=false;
        qa_seed118(&mut room,obj,0.);qa_seed118(&mut room,other,0.22);
        let mut found=false;
        'seek: for &side in &[-1.,1.]{
            for sep in [0.72,0.55,0.95]{
                for stride in [0.,-0.2,0.2]{
                    if qa_pose118(&mut room,obj,side,sep,stride,1.58).is_some(){found=true;break 'seek;}
                }
            }
        }
        if !found{report.push_str(&format!("{name} Shift+E: UNVERIFIED (no ray)\n"));continue;}
        let ctx=egui::Context::default();
        let key=|mods|Event::Key{key:Key::E,physical_key:Some(Key::E),pressed:true,repeat:false,modifiers:mods};
        let _=ctx.run(RawInput{screen_rect:Some(screen),modifiers:Modifiers::SHIFT,
            events:vec![key(Modifiers::SHIFT)],..Default::default()},|ctx|ctx.input(|i|{
            room.compact_interaction_input(i,screen);
        }));
        assert!(room.wheel.is_none() && room.motion.is_none(),"curtain Shift+E is a no-op");
        assert!(room.drag109_value(obj)==0. && (room.drag109_value(other)-0.22).abs()<0.001);
        let fresh=egui::Context::default();
        let _=fresh.run(RawInput{screen_rect:Some(screen),events:vec![key(Modifiers::NONE)],
            ..Default::default()},|ctx|ctx.input(|i|room.compact_interaction_input(i,screen)));
        assert!(room.motion.is_some(),"curtain ordinary E still starts its existing gesture");
        for _ in 0..180{room.tick(0.016);}
        assert!(room.drag109_value(obj)>0.99 && (room.drag109_value(other)-0.22).abs()<0.001);
        report.push_str(&format!("CURTAIN155_NO_PANEL {name} Shift+E no-op; E closes; other rail unchanged: PASS\n"));
    }
    verify164::expanded(&mut report);
    verify165::intermittent(&mut report);
    eprintln!("GESTURE118_MATRIX {passed}/{total} actual LMB endpoint cases");
    eprint!("{report}");
    report
}

#[cfg(feature="room-dev")]
pub(super) fn camera118(room:&mut Room,mode:&str,aspect:f32)->Option<(Vec3,super::Mat4)>{
    use egui::{Event,Modifiers,PointerButton,RawInput};
    if mode.starts_with("164-"){return verify164::camera164(room,mode,aspect);}
    struct Fixture{ object:Object, eye:Vec3, direction:Vec3, travel:f32, grab:Option<Grab> }
    static VIEW:std::sync::OnceLock<Option<Fixture>>=std::sync::OnceLock::new();
    let fixture=VIEW.get_or_init(||{
        let (object,side)=match mode{
            "bedroom-left"|"bedroom-drag"=>(Object::Curtain,-1.),
            "bedroom-right"=>(Object::Curtain,1.),
            "hall-left"|"hall-drag"=>(Object::HallCurtain,-1.),
            "hall-right"=>(Object::HallCurtain,1.),
            "window-a"=>(Object::Window(0),1.),
            "window-b"=>(Object::Window(1),1.),
            "drawer"=>(Object::Drawer(1),1.),
            "kitchen-drawer"=>(Object::Station(0),1.),
            "door"|"door-drag"=>(Object::Door(0),1.),
            "hallway-inner"=>(Object::Door(0),-1.),
            "bath-door"|"bath-door-drag"=>(Object::Door(1),1.),
            "bath-inner"=>(Object::Door(1),-1.),
            "fridge"|"fridge-drag"=>(Object::Fridge(1),1.),
            "freezer"=>(Object::Fridge(0),1.),
            "drawer-low"=>(Object::Drawer(0),1.),
            "drawer-high"=>(Object::Drawer(2),1.),
            "kitchen-drawer2"=>(Object::Station(1),1.),
            "kitchen-drawer3"=>(Object::Station(2),1.),
            "kitchen-drawer4"=>(Object::Station(3),1.),
            _=>return None,
        };
        let mut demo=Room::default();
        demo.has_resident=false;
        let active=mode.ends_with("-drag");
        let travel=if active && matches!(object,Object::Curtain|Object::HallCurtain){0.38}else{0.};
        qa_seed118(&mut demo,object,travel);
        for height in [1.58,1.06]{
            for distance in [0.68,0.82,0.96,0.48,1.08,0.56,0.40]{
                for stride in [0.,0.2,-0.2,0.36,-0.36]{
                    let Some((_,d))=qa_pose118(&mut demo,object,side,distance,stride,height) else{continue;};
                    let Some(target)=demo.drag_hint118(object,d) else{continue;};
                    let mut grab=None;
                    if active{
                        let g=demo.drag109_probe118(object,d)?;
                        let ctx=egui::Context::default();
                        let press=Event::PointerButton{
                            pos:egui::pos2(500.,320.),button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE,
                        };
                        let _=ctx.run(RawInput{events:vec![press],..Default::default()},|ctx|ctx.input(|i|{
                            demo.drag109_input(i,egui::Vec2::ZERO);
                        }));
                        let stroke=g.axis*g.span*0.36;
                        let _=ctx.run(RawInput{events:vec![Event::MouseMoved(stroke)],..Default::default()},|ctx|ctx.input(|i|{
                            demo.drag109_input(i,i.pointer.motion().unwrap_or(stroke));
                        }));
                        grab=demo.drag109.grab.filter(|g|g.held && g.moved);
                        if grab.is_none(){continue;}
                        eprintln!("CONTROL118_VIEW {mode} real held input at {:.3?}",target.to_array());
                    }else{
                        eprintln!("CONTROL118_VIEW {mode} real hover at {:.3?}",target.to_array());
                    }
                    let direction=demo.rotation()*Vec3::NEG_Z;
                    return Some(Fixture{object,eye:demo.eye,direction,travel,grab});
                }
            }
        }
        eprintln!("CONTROL118_VIEW {mode} no real ray; do not count screenshot");
        None
    }).as_ref()?;
    qa_seed118(room,fixture.object,fixture.travel);
    room.eye=fixture.eye;
    room.yaw=(-fixture.direction.x).atan2(-fixture.direction.z);
    room.pitch=fixture.direction.y.asin();
    if let Some(grab)=fixture.grab{
        room.drag109=Drag{grab:Some(grab),amount:1.,..Drag::default()};
    }
    let m=super::Mat4::perspective_rh_gl(65.89_f32.to_radians(),aspect,0.035,96.)
        *super::Mat4::look_to_rh(fixture.eye,fixture.direction,Vec3::Y);
    Some((fixture.eye,m))
}

#[cfg(feature="room-dev")]
impl Room {
    pub(super) fn drag109_preview(&mut self,mode:&str){
        if mode!="drag109-door"{return;}
        let obj=Object::Door(0);
        self.home.open[0]=false;self.home.slide[0]=0.42;
        self.drag109=Drag{amount:1.,grab:Some(Grab{object:obj,picked:Vec3::ZERO,axis:egui::vec2(1.,0.),span:132.,original:0.,desired:0.64,displacement:89.,hand:HandSide::Right,moved:true,held:true}),..Drag::default()};
    }
}
#[cfg(feature="room-dev")]
pub(super) fn verify_bath_final49(out:&std::path::Path){
    let mut r=Room::default();
    r.has_resident=false;
    r.eye=super::vec3(5.50,1.58,5.69);
    for v in [0.25_f32,0.50,0.75]{
        r.home.slide[1]=v;r.home.bath_detent49=Some(v);
        r.home.tick_doors(1.9);assert_eq!(r.home.slide[1],v);
        r.bath_access192.drawer_write197(0,v,true);r.bath_access192.tick(1.9);
        assert_eq!(r.bath_access192.drawer_position197(0),v);
        r.bath_access192.curtain_write196(v,true);r.bath_access192.tick(1.9);
        assert_eq!(r.bath_access192.curtain_position196(),v);
        r.set_door(1,false);r.home.tick_doors(1.5);assert_eq!(r.home.slide[1],0.);
    }
    r.bath_bridge203=true;
    assert!(r.bridge_block_hint49().is_none());
    r.drink.held=false;r.drink.place=super::placement::Surface::BathBridge203;
    assert!(r.bridge_block_hint49().is_some() && !r.bridge_choices203().contains(&Action::Close));
    r.bridge_act203(Action::Close);assert!(r.bath_bridge203 && r.drink.place==super::placement::Surface::BathBridge203);
    r.drink.place=super::placement::Surface::Desk;r.book_204=super::bath_book204::Site::Bridge;
    assert!(r.bridge_block_hint49().is_some() && !r.bridge_choices203().contains(&Action::Close));
    r.bridge_act203(Action::Close);assert!(r.bath_bridge203 && r.book_on_bridge204());
    std::fs::write(out.join("bath-final49-controls.txt"),"PASS: exact 25/50/75% parking for door, drawer and cloth; explicit door close; loaded tray distinguishes book and mug and never steals either.").unwrap();
}

#[cfg(feature="room-dev")]
pub(super) fn verify_kitchen_corridor264(out:&std::path::Path){
    use egui::{Event,Key,Modifiers,PointerButton,RawInput};
    use super::{vec3,Vec3};
    let sink_door=Object::KitchenCabinet(0);
    let sink=Object::Station(super::galley::SINK);
    let eye=vec3(-2.477,1.58,5.83);
    let look=|r:&mut Room,eye:Vec3,at:Vec3|{
        r.eye=eye;
        let ray=(at-eye).normalize();r.yaw=(-ray.x).atan2(-ray.z);r.pitch=ray.y.asin();
    };
    let new=||{
        let mut r=Room::default();
        r.has_resident=false;
        // Adjacent doors may already be at different real slide progress.
        r.kitchen.cabinets.position[1]=0.35;
        r.kitchen.cabinets.position[2]=0.67;
        let at=r.kitchen_grip164(sink_door);
        look(&mut r,eye,at);
        r
    };
    let btn=|pressed|Event::PointerButton{pos:egui::pos2(550.,355.),button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
    let key=|key,pressed|Event::Key{key,physical_key:Some(key),pressed,repeat:false,modifiers:Modifiers::NONE};
    let input=|c:&egui::Context,r:&mut Room,events|{
        let _=c.run(RawInput{events,..Default::default()},|ctx|ctx.input(|i|{
            r.drag109_input(i,i.pointer.motion().unwrap_or(egui::Vec2::ZERO));
        }));
    };
    let ticks=|r:&mut Room,n|for _ in 0..n {r.drag109_update(0.016);r.tick(0.016);};
    for p in [0.25_f32,0.50,0.75]{
        let mut r=new();
        assert!(r.aim(true).0==Some(sink_door) && r.target()==Some(sink_door));
        let g=r.drag109_candidate().expect("real under-sink grip");
        let c=egui::Context::default();
        input(&c,&mut r,vec![btn(true)]);
        input(&c,&mut r,vec![Event::MouseMoved(g.axis*(g.span*p+SLOP))]);
        ticks(&mut r,56);
        assert!(r.drag109_held() && (r.drag109_value(sink_door)-p).abs()<0.006);
        assert_eq!(&r.kitchen.cabinets.position[1..3],&[0.35,0.67]);
        input(&c,&mut r,vec![btn(false)]);
        ticks(&mut r,90);
        let endpoint=if p>=COMMIT165{1.}else{0.};
        assert!(!r.drag109_held() && (r.drag109_value(sink_door)-endpoint).abs()<0.006);
        assert_eq!(&r.kitchen.cabinets.position[1..3],&[0.35,0.67]);
    }
    // Focus cancellation plus E fallback, using a real target.
    let mut r=new();
    let g=r.drag109_candidate().expect("under-sink grip still narrow");
    let c=egui::Context::default();
    let mut native=super::primary181::NativePrimary::default();
    for (physical,events,held) in [
        (Some(false),vec![Event::PointerGone],false),
        (Some(true),vec![Event::MouseMoved(g.axis*53.)],true),
        (None,vec![Event::WindowFocused(false),Event::PointerGone],false),
        (Some(true),vec![Event::WindowFocused(true)],false),
        (Some(false),vec![],false),
    ]{
        let _=c.run(RawInput{events,..Default::default()},|cx|cx.input(|i|{
            let edge=native.reconcile(egui_primary181(i),physical);
            r.drag_input181(i,i.pointer.motion().unwrap_or(egui::Vec2::ZERO),edge);
        }));
        assert_eq!(r.drag109_held(),held);
        ticks(&mut r,8);
    }
    ticks(&mut r,80);
    assert!(r.drag109_value(sink_door)<0.002);
    let at=r.kitchen_grip164(sink_door);look(&mut r,eye,at);
    let c=egui::Context::default();
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
    let _=c.run(RawInput{events:vec![key(Key::E,true)],screen_rect:Some(rect),..Default::default()},
        |cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    ticks(&mut r,110);
    assert!(r.drag109_value(sink_door)>0.99);
    assert_eq!(&r.kitchen.cabinets.position[1..3],&[0.35,0.67]);
    // Carrying a cup is allowed through the same aisle; its hold disallows
    // cabinet/sink commands rather than consuming or dropping the object.
    r.drink.held=true;r.drink.level=0.43;
    assert!(r.available(sink_door).is_empty() && r.available(sink).is_empty());
    assert!(r.drag109_candidate().is_none());
    r.kitchen.cabinets.position=[1.;super::kitchen_cabinets::COUNT];
    let aisle=[-2.35_f32,-2.20,-2.05,-1.90].into_iter().find(|&x|{
        (0..=108).all(|i|r.walkable(vec3(x,1.58,4.90+i as f32*0.030)))
    }).expect("continuous standing through-route with all five doors open");
    for i in 0..=108 {
        let p=vec3(aisle,1.58,4.90+i as f32*0.030);
        assert!(r.walkable(p));r.eye=p;ticks(&mut r,1);
    }
    for i in (0..=108).rev(){
        let p=vec3(aisle,1.58,4.90+i as f32*0.030);
        assert!(r.walkable(p));r.eye=p;ticks(&mut r,1);
    }
    assert!(r.drink.held && r.drink.level==0.43 && r.kitchen.cabinets.position==[1.;super::kitchen_cabinets::COUNT]);
    // A supported occupied-hand operation: a carried kitchen bottle and
    // the real top fridge leaf. Do not imply this applies to sink controls.
    let mut fridge=Room::default();fridge.has_resident=false;
    let leaf=Object::Fridge(1);
    fridge.kitchen.beverages.held=Some(7);
    let at=fridge.kitchen.grip(1);
    look(&mut fridge,super::kitchen::ROOM_FRIDGE_PROBE,at);
    assert!(fridge.target()==Some(leaf));
    assert!(fridge.available(leaf).contains(&super::Action::Open));
    let c=egui::Context::default();
    let _=c.run(RawInput{events:vec![key(Key::E,true)],screen_rect:Some(rect),..Default::default()},
        |cx|cx.input(|i|fridge.compact_interaction_input(i,rect)));
    ticks(&mut fridge,115);
    assert!(fridge.kitchen.doors[1]>0.99 && fridge.kitchen.beverages.held==Some(7));
    std::fs::write(out.join("kitchen-corridor264.txt"),format!(
        "PASS: actual cabinet 1/4, 1/2, 3/4 held, original release policy, neighbor values unchanged, synthetic focus rollback and actual E, one carried mug unchanged across 218 checked samples; aisle x={aisle:.2}; native fridge E keeps the existing carried bottle.")).unwrap();
}
