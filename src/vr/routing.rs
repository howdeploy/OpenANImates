//! Dispatch one frame. A modal action consumes the edge before world interaction.
use super::super::openani_os::Display;
use super::{egui, menu, vec3, Input, Quat, Room, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Route {
    ClosePanel,
    StopScene,
    HidePhone,
    Radial,
    Busy,
    Stand,
    Panel,
    OpenQuick,
    World,
}

impl Room {
    fn vr_route(&self, current: &Input, old: &Input, moving: bool) -> Route {
        let menu = current.menu && !old.menu;
        let cancel = current.cancel && !old.cancel;
        let stick_edge = current.pads[0].moving() && !old.pads[0].moving();
        let panel = self.vr_ui_active();
        if panel && (menu || cancel) {
            return Route::ClosePanel;
        }
        if self.wheel.is_some() || self.vr.quick {
            return Route::Radial;
        }
        if self.interactions.reserved() && (cancel || (!self.interactions.running() && stick_edge))
        {
            return Route::StopScene;
        }
        if !self.vr.hand_menu.preview && self.phone.held && self.vr_phone_app() && cancel {
            return Route::HidePhone;
        }
        if self.motion.is_some() {
            return Route::Busy;
        }
        if self.seat.is_some() && moving && stick_edge {
            return Route::Stand;
        }
        if panel {
            return Route::Panel;
        }
        if menu {
            return Route::OpenQuick;
        }
        Route::World
    }

    pub(super) fn vr_dispatch(
        &mut self,
        now: f64,
        dt: f32,
        moving: bool,
        stick: egui::Vec2,
        choice: Option<(egui::Vec2, bool)>,
    ) {
        self.vr.tv_hit=false;
        self.vr_dispatch_frame(now,dt,moving,stick,choice);
        if !self.vr.tv_hit { self.vr_end_tv_pointer(); }
    }

    fn vr_dispatch_frame(&mut self, now:f64,dt:f32,moving:bool,stick:egui::Vec2,choice:Option<(egui::Vec2,bool)>) {
        let current = self.vr.input;
        let Some(mut old) = self.vr.previous.replace(current) else {
            return;
        };
        for (i, pad) in current.pads.iter().enumerate() {
            if pad.source_changed(&old.pads[i]) {
                if self.vr.tv_hand==Some(i) { self.vr_end_tv_pointer(); }
                self.vr.items.reset_sample(i);
                old.pads[i] = *pad;
            }
        }
        // The XR pose is predicted for display time. App update deltas include
        // scheduling jitter and may be clamped by the desktop simulation.
        let interval = if current.sample_ns != 0 && old.sample_ns != 0 {
            current.sample_ns.saturating_sub(old.sample_ns) as f32 * 1e-9
        } else { dt };
        self.vr_throw_input(interval);
        if self.vr_settings_input(current, old, dt) {
            return;
        }

        let select = self.vr_select_hand(old);
        let route = self.vr_route(&current, &old, moving);
        if route != Route::Radial && !self.vr.hand_menu.preview {
            self.vr.hand_menu = Default::default();
        }
        match route {
            Route::ClosePanel => self.vr_ui_close(),
            Route::StopScene => self.stop_scene(),
            Route::HidePhone => {
                self.displays.os.hide(Display::Phone);
            }
            Route::Busy => {}
            _ if self.vr_place_menu(current, dt) => {}
            Route::Radial => self.vr_radial(old, now, dt, stick, choice, select),
            Route::Stand => {
                self.stand_requested = true;
                if self.vr_ui_active() {
                    self.vr_ui_close();
                }
            }
            Route::OpenQuick => {
                self.vr.quick = true;
                self.vr.sector = None;
                self.sound("WheelOpen", self.eye);
            }
            Route::Panel => {
                self.vr_walk(dt);
                self.vr.panels.navigate(current, old, dt);
                if current.pads[0].moving() {
                    self.vr_ui_close();
                }
            }
            Route::World => {
                self.vr_walk(dt);
                self.vr_world_input(old, select, now);
            }
        }
    }

    fn vr_place_menu(&mut self, current: Input, dt: f32) -> bool {
        if self.motion.is_none() && self.vr.drag.is_none() {
            use menu::Placement;
            match self.vr.hand_menu.placement(
                self.vr.head,
                current.pads[1],
                dt,
                self.vr.comfort.prefs.menu_depth(),
            ) {
                Placement::Moving => return true,
                Placement::Dropped => {
                    eprintln!("OpenXR: menu placed");
                    if self.wheel.is_none() {
                        self.vr.quick = true;
                    }
                    self.vr.sector = None;
                    self.sound("WheelOpen", self.eye);
                    return true;
                }
                Placement::Lost => return true,
                Placement::None => {}
            }
        }

        false
    }

    fn vr_radial(
        &mut self,
        old: Input,
        now: f64,
        dt: f32,
        stick: egui::Vec2,
        choice: Option<(egui::Vec2, bool)>,
        select: bool,
    ) {
        let current = self.vr.input;
        let menu = current.menu && !old.menu;
        let optical = current.pads.iter().any(|pad| pad.joints.is_some());
        if (optical || self.wheel.is_some()) && self.vr.hand_menu.anchor.is_none() {
            self.vr
                .hand_menu
                .in_front(self.vr.head, self.vr.comfort.prefs.menu_depth());
        }
        let (dir, confirm, close) = if optical && stick.length() < 0.45 {
            let radius = self.vr_ring().outer;
            let (dir, confirm, close, pointer) =
                self.vr
                    .hand_menu
                    .point(current, old, dt, radius * menu::SCALE);
            self.vr.pointer = pointer;
            self.vr.sector = None;
            if dir == egui::Vec2::ZERO {
                self.selection.clear_vr_hover(now);
            }
            (dir, confirm, close)
        } else {
            if self.vr.quick {
                self.vr.hand_menu = Default::default();
            }
            let (dir, tap) = if choice.is_some() {
                (stick, false)
            } else {
                self.vr.menu_input(stick, self.vr_ring())
            };
            (
                dir,
                select || tap || choice.is_some_and(|(_, released)| released),
                false,
            )
        };
        let cancel = current.cancel && !old.cancel || menu || close;
        if self.vr.quick {
            self.quick_input(dir, confirm, cancel);
        } else {
            self.vr_wheel(dir, now, confirm, cancel);
        }
        if self.wheel.is_none() && !self.vr.quick {
            self.vr.hand_menu = Default::default();
            self.vr.button_down = false;
        }
        if stick.x.abs() > 0.35 {
            self.vr.snapped = true;
        }
    }
    pub(super) fn vr_walk(&mut self, dt: f32) {
        let current = self.vr.input;
        if self.seat.is_none() && !self.interactions.reserved() {
            let v = current.pads[0].stick;
            let speed =
                ((v.length() - 0.18) / 0.82).clamp(0., 1.) * self.settings.walk_mps.min(1.7);
            let d = Quat::from_rotation_y(self.yaw)
                * vec3(v.x, 0., -v.y).normalize_or_zero()
                * speed
                * dt.min(0.05);
            if self.vr.companion.pair.is_some()
                && dt > 0.
                && d.length_squared() > 0.
                && self.can_guide()
                && (self.body_space.vr_step(self.eye, self.eye + d) == Some(false)
                    || self.walkable(self.eye + d))
            {
                self.vr
                    .balance
                    .make_room(d / dt.min(0.05), self.resident.position - self.eye);
            }
            for step in [d * Vec3::X, d * Vec3::Z] {
                if self.walkable(self.eye + step) {
                    self.vr_translate(step);
                }
            }
        }
    }
    fn vr_world_input(&mut self, old: Input, select: bool, now: f64) {
        let current = self.vr.input;
        for i in 0..2 {
            let pad = current.pads[i];
            if pad.grab_started(&old.pads[i]) {
                self.vr_grab(i);
            }
        }
        if self.vr.drag.is_some()
            || self.vr_accessory_input(old)
            || self.vr_use(old)
            || self.vr_switches()
            || self.vr_phone_input(old)
        {
            return;
        }
        if self.vr_remote_input(old) {
            return;
        }
        if let Some((origin, dir)) = self.vr.ray() {
            let (obj, d) = self.vr_aim();
            if self.vr_tv_pointer(obj,origin,dir,select) {return;}
            self.vr.pointer = Some(origin + dir * if obj.is_some() { d.max(0.08) } else { 1.25 });
        }

        if select {
            self.open_wheel(now);
            if self.wheel.is_some() {
                self.vr.hand_menu.pin_object(
                    self.vr.head,
                    self.vr.pointer.take(),
                    self.vr.comfort.prefs.menu_depth(),
                );
            }
        }
    }

    pub(super) fn quick_input(&mut self, dir: egui::Vec2, confirm: bool, cancel: bool) {
        if dir.length() > 0.45 {
            self.vr.sector = Some(
                ((dir.x.atan2(dir.y) / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4)
                    as usize,
            );
        }
        if cancel {
            self.vr.quick = false;
            return;
        }
        if !confirm {
            return;
        }
        match self.vr.sector {
            Some(0) if self.interactions.reserved() => self.stop_scene(),
            Some(0) if self.seat.is_some() => self.stand_requested = true,
            Some(0) => self.ceiling = !self.ceiling,
            Some(1) => self.lamp = !self.lamp,
            Some(2) => {
                self.vr_leave();
                return;
            }
            Some(3) => {
                self.vr.origin = None;
                self.yaw = self.vr.yaw - self.yaw;
            }
            _ => return,
        }
        self.vr.quick = false;
        self.vr.pulse(1);
        self.sound("WheelChoose", self.eye);
    }
}
