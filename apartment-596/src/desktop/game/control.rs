//! The local cursor stays in the room. Only Control PC transfers the physical pointer.
use super::{Room, Object, Mat4, Vec3, vec3, russian, openani_os::Display};
use eframe::egui::{self, pos2, vec2, Color32, Key, Pos2, Rect, ViewportCommand as Cmd};

#[derive(Default,Copy,Clone)]
pub(super) enum Mode {
    #[default]
    Look,
    Phone,
    System(usize,Pos2),
    Browse(usize,Pos2),
    Releasing(usize,Pos2),
    Desktop(usize),
}

impl Mode {
    pub fn looking(self) -> bool { matches!(self,Self::Look) }
    pub fn native(self) -> bool { matches!(self,Self::Releasing(..)|Self::Desktop(_)) }
    pub fn app(self) -> Option<Display> {
        match self {
            Self::System(i,_)=>Some(Display::Monitor(i)),
            Self::Phone=>Some(Display::Phone),
            _=>None,
        }
    }
    pub fn phone(self) -> bool {matches!(self,Self::Phone)}
    pub fn panel(self) -> Option<usize> {
        match self {
            Self::Look | Self::Phone => None,
            Self::System(i,_) | Self::Browse(i,_) | Self::Releasing(i,_) | Self::Desktop(i) => Some(i),
        }
    }
}

pub(super) fn center_x(i: usize) -> f32 { if i==0 { -0.42 } else { 0.42 } }

impl Room {
    pub(in crate::ui) fn system_cursor(&self)->bool { self.pointer.app().is_some() }

    fn monitor_aim_uv141(&self,i:usize)->Pos2{
        let inverse=self.desk_matrix141(i,1.).inverse();
        let eye=inverse.transform_point3(self.eye);
        let ray=inverse.transform_vector3(self.rotation()*Vec3::NEG_Z);
        let hit=eye+ray*((-2.596-eye.z)/ray.z.min(-0.001));
        pos2((hit.x-center_x(i))/0.784+0.5,(1.45-hit.y)/0.441)
    }
    fn remember_desk_view138(&mut self) {
        self.desk_view138.get_or_insert((self.yaw,self.pitch));
    }

    pub(super) fn desk_adjust141(&mut self,input:&egui::InputState)->bool{
        if !input.modifiers.alt || input.raw_scroll_delta.y.abs()<0.1{return false;}
        let Some(Object::Monitor(i))=self.target() else{return false;};
        let [mut height,mut tilt]=self.desk_rig141[i];
        let step=input.raw_scroll_delta.y.signum();
        if input.modifiers.shift {tilt=(tilt+step*1.5).clamp(-9.,9.);}
        else {height=(height+step*0.0125).clamp(0.,0.075);}
        self.desk_rig141[i]=[height,tilt];
        self.notice(if russian(){format!("Стойка · +{:.0} мм · {:.0}°",height*1000.,tilt)}
            else{format!("Stand · +{:.0} mm · {:.0}°",height*1000.,tilt)});
        true
    }

    pub(super) fn desk_click138(&mut self,input:&egui::InputState)->bool {
        if !input.pointer.primary_pressed() || self.seat!=Some(Object::Chair)
            || !self.displays.powered() || self.carry.is_some() || self.busy_hand()
            || self.phone.held || self.remote.held || self.drink.held {return false;}
        let Some(Object::Monitor(i))=self.target() else{return false;};
        let anchor=self.monitor_aim_uv141(i);
        if !(0.0..1.0).contains(&anchor.x) || !(0.0..1.0).contains(&anchor.y){return false;}
        if self.displays.local(i) {
            let uv=Rect::from_min_max(Pos2::ZERO,pos2(0.99999,0.99999)).clamp(self.monitor_aim_uv141(i));
            self.remember_desk_view138();
            self.pointer=Mode::System(i,uv);
            self.desk_wait_release138=true;
        } else if self.displays.ready(i) {
            // No click is synthesized: the OS pointer is handed off only after release.
            self.enter_monitor(i,true);
        } else {
            return false;
        }
        true
    }

    pub(super) fn enter_monitor(&mut self, i: usize, control: bool) {
        self.remember_desk_view138();
        let uv = if let Mode::Browse(current,uv) = self.pointer {
            if current==i { uv } else { pos2(0.5,0.5) }
        } else {
            self.monitor_aim_uv141(i)
        };
        let uv = self.displays.content(i).clamp(uv);
        self.yaw = 0.;
        self.pitch = 0.;
        self.pointer = if control && self.displays.desktop(i) { Mode::Releasing(i,uv) }
            else { Mode::Browse(i,uv) };
    }

    pub(super) fn move_cursor(&mut self, delta: egui::Vec2) {
        let Mode::Browse(mut i,mut uv) = self.pointer else { return };
        uv += delta / vec2(1280.,720.);
        let content = self.displays.content(i);
        if self.displays.ready(1-i) {
            if i==0 && uv.x>content.right() {
                uv.x = self.displays.content(1).left()+uv.x-content.right();
                i = 1;
            } else if i==1 && uv.x<content.left() {
                uv.x = self.displays.content(0).right()+uv.x-content.left();
                i = 0;
            }
        }
        self.pointer = Mode::Browse(i,self.displays.content(i).clamp(uv));
    }

    pub(super) fn exit_monitor(&mut self, ctx: &egui::Context) {
        if let Some(i)=self.pointer.app() {self.displays.os.leave_display(i);}
        if let Some(i)=self.pointer.panel() {
            self.sound("MonitorCursor",vec3(center_x(i),1.0,-2.59));
        }
        if self.pointer.native() {
            ctx.send_viewport_cmd(Cmd::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(Cmd::MousePassthrough(false));
        }
        self.pointer = Mode::Look;
        self.desk_zoom138=false;
        self.desk_wait_release138=false;
        if let Some((yaw,pitch))=self.desk_view138.take() {
            self.yaw=yaw;
            self.pitch=pitch;
            self.previous_pointer=None;
        }
    }

    // Wait for the window's cursor grab and the selection click to be released
    // before moving the OS cursor. No input event is forwarded by the game.
    pub(super) fn transfer_pointer(&mut self, ctx: &egui::Context, outputs: &[Rect], window: Option<Rect>) {
        let Mode::Releasing(i,uv) = self.pointer else { return };
        if self.captured || ctx.input(|s| s.pointer.any_down() || s.key_down(Key::Enter) || s.key_down(Key::E)) {
            return;
        }
        if !self.displays.ready(i) || self.seat!=Some(Object::Chair) || !ctx.input(|s| s.focused) {
            self.exit_monitor(ctx);
            return;
        }
        let placed = self.displays.handoff(i,uv,outputs,window);
        if !placed {
            #[cfg(target_os="linux")]
            self.notice(if russian() { "Мышь свободна. Переведи её на выбранный дисплей." }
                else { "Mouse released. Move it onto the shared display." }.into());
            #[cfg(not(target_os="linux"))]
            {
                self.notice(if russian() { "Не удалось передать управление дисплею" }
                    else { "Could not transfer display control" }.into());
                self.exit_monitor(ctx);
                return;
            }
        }
        ctx.send_viewport_cmd(Cmd::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        self.pointer = Mode::Desktop(i);
    }

    pub(in crate::ui) fn needs_layout(&self) -> bool { matches!(self.pointer,Mode::Releasing(..)) }

    // On Linux the game is excluded by selecting another output. The other
    // platforms exclude this window from capture and can show its own output.
    pub(in crate::ui) fn passthrough(&self) -> bool {
        #[cfg(any(target_os="windows",target_os="macos"))]
        { matches!(self.pointer,Mode::Desktop(i) if self.displays.native_pointer(i).is_some()) }
        #[cfg(target_os="linux")]
        { false }
    }

    pub(in crate::ui) fn return_button(rect: Rect) -> Rect {
        Rect::from_center_size(rect.center_top()+vec2(0.,27.),vec2(292.,34.))
    }

    pub(super) fn monitor_hud(&self, ui: &egui::Ui, rect: Rect, matrix: Mat4) {
        let p = ui.painter();
        let pointer = match self.pointer {
            Mode::System(i,uv) | Mode::Browse(i,uv) => Some((i,uv)),
            #[cfg(any(target_os="windows",target_os="macos"))]
            Mode::Desktop(i) => self.displays.native_pointer(i),
            _ => None,
        };
        if let Some((i,uv)) = pointer {
            let project = |u,v| {
                let local=vec3(center_x(i)+0.784*(u-0.5),1.45-0.441*v,-2.596);
                let clip=matrix*self.desk_matrix141(i,1.).transform_point3(local).extend(1.);
                rect.center()+vec2(clip.x*rect.width(),-clip.y*rect.height())*(0.5/clip.w.max(0.001))
            };
            let view = Rect::from_two_pos(project(0.,0.),project(1.,1.)).intersect(rect);
            let at = project(uv.x,uv.y);
            let nib=project(0.93,0.018);
            if rect.contains(nib) && view.width()>20. {
                p.circle_filled(nib,2.6,Color32::from_rgb(128,218,197));
            }
            let p = p.with_clip_rect(view);
            if self.system_cursor() {self.displays.os.paint(&p,view,Display::Monitor(i),uv,self.displays.local(1-i));}
            let d = [vec2(0.,0.),vec2(1.,19.),vec2(5.,14.),vec2(9.,21.),vec2(12.,19.),
                     vec2(8.,12.),vec2(15.,12.)];
            let points = d.map(|v| at+v*(view.height()/235.).clamp(0.68,1.3));
            let mut mesh = egui::Mesh::default();
            for point in points { mesh.colored_vertex(point,Color32::WHITE); }
            for [a,b,c] in [[0,1,2],[0,2,5],[0,5,6],[2,3,4],[2,4,5]] { mesh.add_triangle(a,b,c); }
            p.add(egui::Shape::mesh(mesh));
            p.add(egui::Shape::closed_line(points.to_vec(),egui::Stroke::new(1.45_f32,Color32::BLACK)));
        }
        if self.system_cursor() {return;}
        let button = Self::return_button(rect);
        let text = if self.pointer.native() {
            if russian() { "ПК (альфа)    •    Вернуться в комнату" } else { "PC (alpha)    •    Return to room" }
        } else if self.pointer.panel().is_some_and(|i| self.displays.desktop(i)) {
            if russian() { "Просмотр    •    E  Действия    Esc  Назад" } else { "View    •    E  Actions    Esc  Back" }
        } else if russian() { "Окно    •    Только просмотр    Esc  Назад" } else { "Window    •    View only    Esc  Back" };
        p.rect_filled(button,7.,Color32::from_black_alpha(209));
        p.text(button.center(),egui::Align2::CENTER_CENTER,text,egui::FontId::proportional(14.),Color32::WHITE);
    }
}
