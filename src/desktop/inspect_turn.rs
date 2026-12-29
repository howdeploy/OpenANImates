//! A camera-only inspection offset. Never changes the avatar's pose, physical state or profile.
use eframe::egui::{Event, MouseWheelUnit};
use std::f32::consts::{PI, TAU};

/// Sample only when a local Alt-wheel event exists; no global hotkey or mouse hook.
pub(super) fn left_alt_only() -> bool {
    #[cfg(all(feature = "desktop", target_os = "windows"))]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_LMENU, VK_RMENU};
        unsafe { GetKeyState(i32::from(VK_LMENU)) < 0 && GetKeyState(i32::from(VK_RMENU)) >= 0 }
    }
    #[cfg(not(all(feature = "desktop", target_os = "windows")))]
    { false } // egui's Alt alone does not distinguish AltGr or right Alt.
}

#[derive(Debug, Clone, Copy)]
enum Input { Ticks(f32), Lock }

#[derive(Default)]
pub(super) struct Wheel {
    pub points: f32, // egui's raw_scroll_delta share, only subtracted on a mesh hit
    events: Vec<Input>, // preserve the order of e.g. spin, lock and reverse in the same frame
}

/// Alt is reserved even when rotation cannot start or the pointer leaves
/// the silhouette. Never reinterpret an unhandled Alt impulse as zoom.
pub(super) fn zoom_points(hit:bool, alt_down:bool, events:&[Event], raw:f32)->f32{
    if !hit || alt_down || events.iter().any(|e|matches!(e,Event::MouseWheel{modifiers,..} if modifiers.alt)){0.}else{raw}
}

impl Wheel {
    pub(super) fn from_events(events: &[Event], line: f32, page: f32, check_side: impl FnOnce() -> bool) -> Self {
        use eframe::egui::PointerButton;
        let mut wheel = Self::default();
        for event in events {
            let mods = match event {
                Event::MouseWheel { modifiers, .. } |
                Event::PointerButton { button: PointerButton::Middle, pressed: true, modifiers, .. } => modifiers,
                _ => continue,
            };
            if !mods.alt || mods.ctrl || mods.shift || mods.command { continue; }
            match event {
                Event::MouseWheel { unit, delta, .. } if delta.y.is_finite() && delta.y != 0. => {
                    let (points, ticks) = match unit {
                        MouseWheelUnit::Line => (delta.y * line, delta.y),
                        MouseWheelUnit::Point => (delta.y, delta.y / 40.),
                        MouseWheelUnit::Page => (delta.y * page, delta.y),
                    };
                    wheel.points += points;
                    wheel.events.push(Input::Ticks(ticks));
                }
                Event::PointerButton { .. } => wheel.events.push(Input::Lock),
                _ => {}
            }
        }
        if !wheel.events.is_empty() && check_side() { wheel } else { Self::default() }
    }
}

#[derive(Default)]
pub(super) struct Turntable {
    pub yaw: f32,
    omega: f32,       // radians per second, signed
    returning: bool,  // new seat: tween to neutral along the shortest arc
}

fn signed_angle(a: f32) -> f32 {
    if (-PI..PI).contains(&a) { a } else { (a + PI).rem_euclid(TAU) - PI }
}

impl Turntable {
    // At rest, one notch travels ~15 degrees in ~0.40s. Quick ticks build up
    // because they arrive before friction has consumed the preceding impulse.
    const IMPULSE: f32 = 1.46;
    const MAX_SPEED: f32 = 12.0 * PI; // six revolutions per second
    const PRECISION_BAND: f32 = 4.0; // rad/s: no boost for slow inspection
    const BOOST: f32 = 0.075;
    const DRAG: f32 = 1.5;
    const FRICTION: f32 = 2.7;
    const COUNTER_BRAKE: f32 = 2.0;
    const SEAT_RATE: f32 = 18.0;

    // Deltas add in drive-space, so one coalesced +4 notch event matches four
    // +1 events at the same instant, including when braking through zero.
    // Quadratic above the precision band: continued fast wheel input builds
    // speed without making the first notch or a gentle turn any coarser.
    fn speed_from_drive(d: f32) -> f32 {
        d + Self::BOOST * (d - Self::PRECISION_BAND).max(0.).powi(2)
    }
    fn drive_from_speed(v: f32) -> f32 {
        let x = v - Self::PRECISION_BAND;
        if x <= 0. { v } else {
            Self::PRECISION_BAND + 2. * x / (1. + (1. + 4. * Self::BOOST * x).sqrt())
        }
    }

    pub(super) fn lock(&mut self) {
        self.omega = 0.;
        self.returning = false;
    }

    pub(super) fn input(&mut self, wheel: Wheel, over_model: bool) -> bool {
        if !over_model || wheel.events.is_empty() { return false; }
        for event in wheel.events {
            match event {
                Input::Lock => self.lock(),
                Input::Ticks(ticks) => {
                    self.returning = false;
                    let sign = ticks.signum();
                    let mut impulse = ticks.abs() * Self::IMPULSE;
                    let mut drive = Self::drive_from_speed(self.omega.abs());
                    if self.omega * sign < 0. {
                        let to_zero = drive / Self::COUNTER_BRAKE;
                        if impulse <= to_zero {
                            self.omega = -sign * Self::speed_from_drive((drive - impulse * Self::COUNTER_BRAKE).max(0.));
                            continue;
                        }
                        drive = 0.;
                        impulse -= to_zero;
                    }
                    self.omega = sign * Self::speed_from_drive(drive + impulse).min(Self::MAX_SPEED);
                }
            }
        }
        true
    }

    pub(super) fn step(&mut self, seconds: f32) -> bool {
        let dt = if seconds.is_finite() { seconds.max(0.) } else { 0. };
        if self.returning {
            self.yaw *= (-Self::SEAT_RATE * dt).exp();
            if self.yaw.abs() < 0.0002 { self.yaw = 0.; self.returning = false; }
            return self.returning;
        }
        let v = self.omega.abs();
        if v == 0. { return false; }
        // Exact solution of |v|' = -k|v|-a, integrated only until the actual stop.
        // exp_m1/ln_1p avoid cancellation for tiny high-resolution wheel deltas.
        let bias = Self::FRICTION / Self::DRAG;
        let stop = (v / bias).ln_1p() / Self::DRAG;
        let t = dt.min(stop);
        let lost = -(v + bias) * (-Self::DRAG * t).exp_m1();
        let delta = (lost / Self::DRAG - bias * t).max(0.);
        let sign = self.omega.signum();
        self.yaw = signed_angle(self.yaw + sign * delta);
        self.omega = if dt >= stop { 0. } else { sign * (v - lost).max(0.) };
        self.omega != 0.
    }

    pub(super) fn seat_transition(&mut self, was_seated: bool, seated: bool) {
        if seated && !was_seated {
            self.omega = 0.;
            self.returning = self.yaw != 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Modifiers, vec2};

    fn event(y: f32, alt: bool) -> Event {
        Event::MouseWheel { unit: MouseWheelUnit::Line, delta: vec2(0., y), modifiers: Modifiers { alt, ..Default::default() } }
    }
    #[test] fn wheel_miss_and_alt_never_zoom(){
        for hit in [false,true] {
            assert_eq!(zoom_points(hit,false,&[event(1.,true)],40.),0.);
            assert_eq!(zoom_points(hit,true,&[event(-1.,false)],-40.),0.);
        }
        assert_eq!(zoom_points(false,false,&[event(1.,false)],40.),0.);
        assert_eq!(zoom_points(true,false,&[event(1.,false)],40.),40.);
    }
    fn ticks(t: &mut Turntable, n: f32) -> bool {
        t.input(Wheel{ points: 0., events: vec![Input::Ticks(n)] }, true)
    }
    fn settle(t: &mut Turntable) { for _ in 0..720 { t.step(1./120.); } }
    fn lock_event() -> Event {
        Event::PointerButton{ pos: egui::pos2(5.,5.), button: egui::PointerButton::Middle,
            pressed: true, modifiers: Modifiers::ALT }
    }
    #[test] fn routes_real_egui_wheel_without_stealing_zoom_or_altgr() {
        let ctx = egui::Context::default();
        let raw = egui::RawInput { events: vec![event(1., false), event(2., true)], ..Default::default() };
        let _ = ctx.run(raw, |ctx| {
            let line = ctx.options(|o| o.line_scroll_speed);
            ctx.input(|i| {
                let w = Wheel::from_events(&i.events, line, 500., || true);
                assert!(matches!(w.events[..], [Input::Ticks(2.)]));
                assert_eq!(i.raw_scroll_delta.y - w.points, line);
                assert!(Wheel::from_events(&i.events, line, 500., || false).events.is_empty());
            });
        });
        let mut gr = event(1., true);
        if let Event::MouseWheel { modifiers, .. } = &mut gr { modifiers.ctrl = true; }
        assert!(Wheel::from_events(&[gr, event(1.,false)], 40.,500.,|| panic!("not Alt-wheel")).events.is_empty());
        let pixel = Event::MouseWheel {unit:MouseWheelUnit::Point, delta:vec2(0.,-10.), modifiers:Modifiers::ALT};
        let w = Wheel::from_events(&[pixel], 40.,500.,|| true);
        assert!(matches!(w.events[..], [Input::Ticks(-0.25)]));
        assert_eq!(w.points,-10.);
        let mut t = Turntable::default();
        assert!(!t.input(w, false)); assert!(!t.step(1.));
        assert!(Wheel::from_events(&[lock_event()],40.,500.,||false).events.is_empty());
    }
    #[test] fn rotation_accelerates_brakes_reverses_and_respects_lock_order() {
        let mut t = Turntable::default();
        ticks(&mut t, 1.); settle(&mut t);
        assert!((t.yaw.to_degrees() - 15.).abs()<0.4);
        for _ in 0..10 { ticks(&mut t, 1.); t.step(1./60.); }
        assert!(t.omega > 500_f32.to_radians());
        let fast=t.omega;
        ticks(&mut t, -1.); assert!(t.omega > 0. && t.omega < fast);
        for _ in 0..8 { ticks(&mut t, -1.); }
        assert!(t.omega < 0.);
        let events=vec![event(1.,true),lock_event(),event(-1.,true)];
        t.input(Wheel::from_events(&events,40.,500.,||true),true);
        assert_eq!(t.omega,-Turntable::IMPULSE);
        t.input(Wheel::from_events(&[lock_event()],40.,500.,||true),true);
        let held=t.yaw;
        assert!(!t.step(3.)); assert_eq!(t.yaw,held);
        ticks(&mut t, 999.); assert_eq!(t.omega,Turntable::MAX_SPEED);
    }
    #[test] fn rapid_normal_notches_reach_six_revolutions_without_losing_precise_control() {
        for hz in [30,60,120,240] {
            let mut t=Turntable::default();
            let mut hit=None;
            for frame in 0..3*hz {
                if frame%(hz/15)==0 {
                    ticks(&mut t,1.);
                    if t.omega==Turntable::MAX_SPEED && hit.is_none(){ hit=Some(1+frame/(hz/15)); }
                }
                t.step(1./hz as f32);
            }
            assert_eq!(hit,Some(31), "15 real notches/s, {hz} Hz rendering");
            assert!((Turntable::MAX_SPEED.to_degrees()-2160.).abs()<0.01);
            let mut precise=Turntable::default();ticks(&mut precise,1.);precise.step(1.);
            assert!((precise.yaw.to_degrees()-14.9316).abs()<0.001);
        }
    }
    #[test] fn wheel_batching_does_not_change_boost_braking_or_reversal() {
        let mut a=Turntable::default();let mut b=Turntable::default();
        for n in [12,-3,-9,6] {
            ticks(&mut a,n as f32);
            for _ in 0..i32::abs(n){ticks(&mut b,i32::signum(n) as f32);}
            assert!((a.omega-b.omega).abs()<0.00005);
        }
    }
    #[test] fn frame_rate_independence_release_drag_and_seating() {
        // Seven wheel impulses with identical wall-clock timestamps; then coast
        // with no further input (also what happens on Alt release).
        fn run(hz: usize) -> Turntable {
            let mut t = Turntable::default();
            for frame in 0..hz*2 {
                if frame < hz && frame % (hz/10)==0 { ticks(&mut t, if frame >= 7*hz/10 {-1.}else{1.}); }
                t.step(1./hz as f32);
            }
            t
        }
        let a=run(30); let b=run(240);
        assert!(signed_angle(a.yaw-b.yaw).abs()<0.00006);
        assert!((a.omega-b.omega).abs()<0.00006);
        let mut t=Turntable::default();
        ticks(&mut t, -7.); t.step(0.12);
        // Picking up the torso fixes the currently displayed angle, not zero.
        t.lock(); let carried=t.yaw;
        t.seat_transition(false,false); t.step(1.); assert_eq!(t.yaw,carried);
        assert!(carried<0.);
        ticks(&mut t, -3.); t.seat_transition(false,true); assert_eq!(t.omega,0.);
        assert!(t.step(1./60.) && t.yaw > carried && t.yaw < 0.);
        settle(&mut t); assert_eq!(t.yaw,0.);
        ticks(&mut t, 1.); settle(&mut t); let seated=t.yaw;
        t.seat_transition(true,true); t.seat_transition(true,false);
        assert_eq!(t.yaw,seated);
    }
    #[test] fn side_view_keeps_pivot_and_changes_real_mesh_projection_and_picking() {
        use super::super::scene::{hit_test, Model, View};
        use crate::{Companion, Pose};
        let model = Model::mannequin(&Companion::default(),None);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO,vec2(440.,610.));
        let mut view = View::new(rect,1.,Pose::Front);
        let screen = |v: View, p| { let q: glam::Vec3 = v.rot()*p; v.center+vec2(q.x,-q.y)*v.scale };
        let root = screen(view,model.turn_pivot);
        let point = model.turn_pivot + glam::Vec3::X*0.25;
        let front = screen(view,point);
        let before = view.project_gl(&model);
        view.turn_about(PI/2.,model.turn_pivot);
        assert!(root.distance(screen(view,model.turn_pivot))<0.0001);
        assert!(front.distance(screen(view,point)) > 20.);
        let faces = view.project_gl(&model);
        assert_ne!(before[0].1,faces[0].1);
        let [a,b,c] = faces[0].1;
        let hit = a + ((b-a)+(c-a))/3.;
        assert!(hit_test(&faces, Some(hit)).is_some());
        assert!(hit_test(&faces,Some(egui::pos2(-100.,-100.))).is_none());
        view.turn_about(-PI/2.,model.turn_pivot);
        assert!(front.distance(screen(view,point))<0.001);
    }

}
