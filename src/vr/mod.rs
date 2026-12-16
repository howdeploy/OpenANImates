//! Windows PC VR, opt-in with F9 or OPENANIMATES_VR=1 in Game mode.
mod accessories;
mod affection;
mod bath;
mod balance;
mod body;
mod clip;
mod cast_mirror;
mod comfort;
mod companion;
mod devices;
mod direct;
mod frame;
mod gestures;
mod eye_guard;
mod sofa_visit;
mod hand_collision;
mod overlay;
mod routing;
mod soft_contact;
use overlay::Overlay;
mod hands;
mod handset;
mod locomotion;
mod menu;
mod mirror;
mod ownership;
mod panels;
mod pointer;
mod response;

mod pickups;
mod props;
mod settings;
mod station;
mod ui;
mod voice;
pub(super) use mirror::Mirror;
mod runtime;
pub(super) mod tableware;
mod targeting;
mod tv_pointer;
mod tail;
mod gratitude;
use super::leisure::{transition,gesture_library};
mod performance;
pub(super) mod reactions;
#[cfg(test)]
mod tests;
use super::{
    egui, interior, phone, placement, vec3, HandSide, Mat4, Model, Object, Quat, Room, Vec3,
};
use crate::ui::speech::Mic;
use eframe::glow;
use glam::Vec4;
use openxr as xr;
use runtime::Runtime;
use std::cell::RefCell;

const PROP_PITCH: f32 = 0.65;
const SIDES: [HandSide; 2] = [HandSide::Left, HandSide::Right];

fn pose(p: xr::Posef) -> Mat4 {
    let q = p.orientation;
    Mat4::from_rotation_translation(
        Quat::from_xyzw(q.x, q.y, q.z, q.w),
        vec3(p.position.x, p.position.y, p.position.z),
    )
}

// OpenXR supplies independent angles for each side of each eye. OpenGL depth is [-1,1].
fn projection(f: xr::Fovf) -> Mat4 {
    let (l, r, b, t) = (
        f.angle_left.tan(),
        f.angle_right.tan(),
        f.angle_down.tan(),
        f.angle_up.tan(),
    );
    let (n, z) = (0.025, 80.);
    Mat4::from_cols(
        Vec4::X * (2. / (r - l)),
        Vec4::Y * (2. / (t - b)),
        Vec4::new(
            (r + l) / (r - l),
            (t + b) / (t - b),
            -(z + n) / (z - n),
            -1.,
        ),
        Vec4::Z * (-2. * z * n / (z - n)),
    )
}

mod input;
use input::{Input, Pad};

#[derive(Default)]
pub(super) struct Vr {
    cast_mirror: cast_mirror::CastMirror,
    thanks:gratitude::Thanks,
    eyes:eye_guard::Guard,
    visit:sofa_visit::Visit,
    gestures: gestures::Gestures,
    tail:tail::Tail,
    angry:Option<&'static crate::ui::dance::Motion>,
    contact_pause: f32,
    soft: soft_contact::Motion,
    comfort: comfort::Comfort,
    items: props::Props,
    bath: bath::BathInput,
    runtime: RefCell<Option<Runtime>>,
    attempted: bool,
    origin: Option<Vec3>,
    yaw: f32,
    world: Mat4,
    head: Mat4,
    input: Input,
    curls: [Vec3; 2],
    previous: Option<Input>,
    snapped: bool,
    button_down: bool,
    left_pointer: bool,
    tv_hand: Option<usize>,
    tv_hit: bool,
    quick: bool,
    hand_menu: menu::Menu,
    menu_stick: menu::Stick,
    locomotion: locomotion::Locomotion,
    station: Option<station::Station>,
    drag: Option<direct::Drag>,
    switch: Option<Object>,
    phone_down: bool,
    phone_uv: Option<egui::Pos2>,
    remote_down: bool,
    loose: [Option<Object>; 2],
    baked_in_hand: [Option<usize>; 2],
    last_joints: [Option<hands::Joints>; 2],
    tracking: ownership::Tracking,
    sipping: bool,
    drawing: bool,
    voice: voice::Voice,
    mic: Mic,
    panels: panels::Panels,
    settings: settings::Settings,
    companion: companion::Contact,
    balance: balance::Balance,
    body: body::Body,
    raw_grip: [Option<Vec3>; 2],
    sector: Option<usize>,
    pointer: Option<Vec3>,
    touching: [bool; 2],
    pub contact: Option<(crate::Target, Vec3)>,
    error: RefCell<Option<String>>,
}

impl Vr {
    fn reset_contact(&mut self) {
        self.remote_down = false;
        self.phone_down = false;
        self.phone_uv = None;
        self.switch = None;
        self.companion = Default::default();
        self.balance = Default::default();
        self.body = Default::default();
        self.eyes=Default::default();
        self.gestures = Default::default();
        self.tail=Default::default();
        self.contact_pause = 0.;
        self.soft = Default::default();
        self.raw_grip = [None; 2];
        self.items.clear_motion();
        self.last_joints = [None; 2];
        self.menu_stick = Default::default();
        self.touching = [false; 2];
        self.contact = None;
    }
    pub(super) fn hand_menu_open(&self) -> bool {
        self.hand_menu.anchor.is_some() && self.input.pads.iter().any(|pad| pad.joints.is_some())
    }
    pub fn active(&self) -> bool {
        self.runtime.borrow().is_some()
    }
    pub fn stop(&mut self) {
        *self = Self {
            cast_mirror: std::mem::take(&mut self.cast_mirror),
            attempted: true,
            ..Default::default()
        };
    }

    pub fn render(&self, mirror: &mut Mirror, draw: impl FnMut(&glow::Context, Mat4, Vec3)) {
        mirror.ready = false;
        if let Some(runtime) = self.runtime.borrow_mut().as_mut() {
            if let Err(e) = runtime.render(
                self.world,
                &[self.display_bones(0), self.display_bones(1)],
                self.input
                    .pads
                    .map(|p| self.comfort.prefs.solid_controllers && p.joints.is_none()),
                mirror,
                draw,
            ) {
                *self.error.borrow_mut() = Some(e.to_string());
            }
        }
    }

    pub fn ray(&self) -> Option<(Vec3, Vec3)> {
        let aim = self.input.pads[self.pointing_hand()].aim?;
        Some((aim.w_axis.truncate(), -aim.z_axis.truncate()))
    }

    // Grip origin is the centre of the rendered palm for both input sources.
    // The inward normal points away from the nails, towards curled fingers.
    fn palm_offset(side: HandSide) -> Vec3 {
        vec3(-0.04 * side.sign(), 0., 0.)
    }

    fn prop(&self, side: HandSide) -> Option<Mat4> {
        let grip = self.input.pads[usize::from(side == HandSide::Right)].grip?;
        Some(
            grip * Mat4::from_translation(Self::palm_offset(side))
                * Mat4::from_rotation_x(PROP_PITCH),
        )
    }

    pub fn props(&self, room: &Room, p: &mut interior::Pose) {
        if !self.active() {
            return;
        }
        // Suppress authored interaction hands only during an active VR session.
        p.contact = [0.; 4];
        p.free_contact = [0.; 4];
        room.vr_loose_poses(p);
        self.items.apply(p);
        if self.loose.contains(&Some(Object::Game(2))) || room.vr_displaced(Object::Game(2)) {
            p.chess = room.chess.layout(p.games[2]);
        }
        for (key, m) in self.tableware_pose() {
            if key >= 95 {
                p.kitchen[(key - 95) as usize] = m;
            }
        }
        if room.remote.held {
            if let Some(m) = self.displayed(room.remote.hand) {
                p.remote = m;
            }
        }
        if room.phone.held {
            if let Some(m) = room.vr_phone_model() {
                p.phone = m;
            }
        }
        if room.drink.held {
            if let Some(m) = self.displayed(room.drink.hand) {
                p.cup = m * Mat4::from_rotation_x(-PROP_PITCH);
            }
        }
    }

    fn pulse(&self, i: usize) {
        if let Some(runtime) = self.runtime.borrow().as_ref() {
            runtime.pulse(i);
        }
    }

    fn panel(&self) -> Mat4 {
        if let Some(panel) = self.hand_menu.anchor {
            return panel;
        }
        menu::Menu::controller(
            self.head,
            self.input.pads[0].grip,
            self.comfort.prefs.menu_depth(),
        )
    }

    fn menu_input(&mut self, stick: egui::Vec2, ring: super::radial::Ring) -> (egui::Vec2, bool) {
        let panel = self.panel();
        let finger = self
            .fingertip(self.pointing_hand())
            .map(|p| panel.inverse().transform_point3(p));
        let down = finger.is_some_and(|p| {
            (-0.02..0.015).contains(&p.z) && ring.touch_hit(p.truncate().length())
        });
        let tap = down && !self.button_down;
        self.button_down = down;
        if let Some(point) = finger.filter(|_| down) {
            return (egui::vec2(point.x, point.y).normalized(), tap);
        }
        if stick.length() > 0.45 {
            return (stick, false);
        }
        if let Some(point) = self.input.pads[self.pointing_hand()]
            .aim
            .and_then(|m| intersect(m, panel))
        {
            let radius = point.truncate().length();
            if ring.ray_hit(radius) {
                self.pointer = Some(panel.transform_point3(point));
                return (egui::vec2(point.x, point.y).normalized(), false);
            }
        }
        (stick, false)
    }

    fn track(
        &mut self,
        raw: Mat4,
        eye: Vec3,
        yaw: f32,
        floor: bool,
        input: Option<Input>,
    ) -> (Vec3, Quat) {
        let first = self.origin.is_none();
        let pos = raw.w_axis.truncate();
        let mut origin = *self.origin.get_or_insert_with(|| {
            self.yaw = yaw;
            vec3(eye.x, if floor { 0. } else { eye.y - pos.y }, eye.z)
                - Quat::from_rotation_y(yaw) * vec3(pos.x, 0., pos.z)
        });
        let mut input = input.unwrap_or_default();
        let turn = input.pads[1].stick.x;
        if let Some(station) = &mut self.station {
            if let Some(y) = station.origin_y(pos.y, first) {
                origin.y = y;
            }
        } else {
            let offset = self.comfort.prefs.offset_cm as f32 * 0.01;
            let change = offset
                - if first && floor {
                    0.
                } else {
                    self.comfort.applied
                };
            origin.y += change;
            // Keep the slider under the ray while editing the tracking origin.
            if !first && change != 0. {
                if let Some(panel) = self.settings.pose.as_mut() {
                    panel.w_axis.y += change;
                }
                self.last_joints = [None; 2];
                self.items.clear_motion();
            }
            self.comfort.applied = offset;
        }
        let angle = self.comfort.angle(turn, &mut self.snapped);
        if !first && angle != 0. {
            // Keep the pivot under the headset even after physical room-scale movement.
            origin = eye + Quat::from_rotation_y(angle) * (origin - eye);
            self.yaw += angle;
        }
        self.origin = Some(origin);
        self.world = Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw), origin);
        self.head = self.world * raw;
        for pad in &mut input.pads {
            pad.grip = pad.grip.map(|p| self.world * p);
            pad.aim = pad.aim.map(|p| self.world * p);
            if let Some(points) = &mut pad.joints {
                for p in points {
                    *p = self.world.transform_point3(*p);
                }
            }
        }
        self.input = input;
        (self.head.w_axis.truncate(), Quat::from_mat4(&self.head))
    }
}

impl Room {
    fn vr_translate(&mut self, step: Vec3) {
        self.vr.comfort.moved |= step.length_squared() > 0.;
        self.eye += step;
        self.vr.world.w_axis += step.extend(0.);
        self.vr.head.w_axis += step.extend(0.);
        self.vr.origin = Some(self.vr.world.w_axis.truncate());
        // Keep contact targets in the same room space as the visible hand.
        for p in self.vr.raw_grip.iter_mut().flatten() {
            *p += step;
        }
        for pad in &mut self.vr.input.pads {
            if let Some(points) = &mut pad.joints {
                for p in points {
                    *p += step;
                }
            }
            for m in [&mut pad.aim, &mut pad.grip].into_iter().flatten() {
                m.w_axis += step.extend(0.);
            }
        }
    }
    pub(super) fn vr_contact(&mut self, model: &Model, transform: Mat4) {
        self.vr_wrists(model, transform);
        self.vr.constrain(&self.body_space, self.eye);
        use crate::Target::*;
        self.vr.contact = None;
        for i in 0..2 {
            let busy =
                self.vr_prop_busy(i) || self.vr.settings.pose.is_some() || self.vr_ui_active();
            let touch = self
                .vr
                .hand(i)
                .filter(|_| {
                    !busy && self.wheel.is_none() && !self.vr.quick && !self.vr.hand_menu.preview
                })
                .and_then(|hand| {
                    if let Some(point) = self.vr.skin_contact(i, &self.body_space) {
                        let near = |t, r: f32| {
                            model
                                .anchor(t)
                                .is_some_and(|p| transform.transform_point3(p).distance(point) < r)
                        };
                        let target = if near(LeftHand, 0.12) {
                            LeftHand
                        } else if near(RightHand, 0.12) {
                            RightHand
                        } else if near(Head, 0.225) {
                            Head
                        } else if near(LeftFoot, 0.14) {
                            LeftFoot
                        } else if near(RightFoot, 0.14) {
                            RightFoot
                        } else {
                            Torso
                        };
                        return Some((target, transform.inverse().transform_point3(point)));
                    }
                    let palm = hand.transform_point3(vec3(0., -0.01, 0.));
                    let tip = self.vr.fingertip(i)?;
                    [
                        (Head, 0.15),
                        (LeftHand, 0.085),
                        (RightHand, 0.085),
                        (Torso, 0.18),
                    ]
                    .into_iter()
                    .find_map(|(target, r)| {
                        let p = model.anchor(target)?;
                        let at = transform.transform_point3(p);
                        [tip, palm]
                            .into_iter()
                            .find(|point| point.distance_squared(at) < r * r)
                            .map(|point| (target, transform.inverse().transform_point3(point)))
                    })
                });
            if touch.is_some() && !self.vr.touching[i] {
                self.vr.pulse(i);
                self.sound("HumanTouch", self.eye);
            }
            self.vr.touching[i] = touch.is_some();
            self.vr.contact = self.vr.contact.or(touch);
        }
    }
}

// Coordinates on the front face of a panel, in metres.
fn intersect(aim: Mat4, panel: Mat4) -> Option<Vec3> {
    let local = panel.inverse() * aim;
    let origin = local.w_axis.truncate();
    let ray = -local.z_axis.truncate();
    if ray.z >= -0.001 || origin.z <= 0. {
        return None;
    }
    let t = -origin.z / ray.z;
    (t < 5.).then_some(origin + ray * t)
}
