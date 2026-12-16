use super::{
    dance::Sample,
    rig::Rig,
    scene::{Model, Projected, View},
};
use crate::{Companion, HairColor, Reaction, Target};
use eframe::egui::{self, Pos2, Rect};
use glam::Vec3;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(PartialEq)]
struct IdleKey {
    view: View,
    event: Option<u64>,
    outfit: String,
    censor: bool,
    hair: (String, HairColor),
    reaction: Reaction,
}
impl IdleKey {
    fn new(state: &Companion, view: View, moving: bool) -> Option<Self> {
        (!moving && !state.animated()).then(|| Self {
            view,
            event: state.events().back().map(|e| e.seq),
            outfit: state.outfit_id().to_owned(),
            censor: state.censor(),
            hair: (state.hairstyle.clone(), state.color),
            reaction: state.reaction(),
        })
    }
}

pub(super) struct Prepared {
    geometry: std::cell::RefCell<Option<(crate::profile::LightingSettings, Rect, View, Arc<super::surface_gl::Geometry>)>>,
    pub input: std::cell::OnceCell<std::sync::Arc<[Rect]>>,
    pub model: Model,
    pub shadow: Arc<egui::Mesh>,
    pub meshes: Vec<Arc<egui::Mesh>>,
    pub masks: Vec<Rect>,
    pub(super) faces: Vec<Projected>,
    last_hit: (Option<Pos2>, Option<Option<Target>>),
}
impl Prepared {
    pub fn geometry(
        &self,
        assets: &super::surface_gl::Assets,
        view: View,
        rect: Rect,
        lighting: crate::profile::LightingSettings,
        room: Option<super::surface_gl::RoomView>,
    ) -> Arc<super::surface_gl::Geometry> {
        let mut slot = self.geometry.borrow_mut();
        if let Some((l, r, v, g)) = slot.as_ref() {
            if *l == lighting && *r == rect && *v == view && g.room == room {
                return g.clone();
            }
        }
        let geometry = Arc::new(match room {
            None => super::surface_gl::Geometry::new(&self.model, &self.faces, assets, view, rect, lighting),
            Some(room) => super::surface_gl::Geometry::with_room(
                &self.model, &[], assets, view, rect, lighting, Some(room),
            ),
        });
        *slot = Some((lighting, rect, view, geometry.clone()));
        geometry
    }

    pub fn paint_gl(
        &self,
        painter: &egui::Painter,
        renderer: &Arc<super::surface_gl::Renderer>,
        assets: &Arc<super::surface_gl::Assets>,
        view: View,
        rect: Rect,
        corner_radius: f32,
        lighting: crate::profile::LightingSettings,
    ) {
        if !self.shadow.is_empty(){painter.add(egui::Shape::Mesh(self.shadow.clone()));}
        let geometry = self.geometry(assets, view, rect, lighting, None);
        painter.add(egui::Shape::Callback(renderer.callback(rect,corner_radius,geometry,assets.clone())));
        for mask in &self.masks{super::scene::censor_bar(painter,*mask);}
    }
    pub fn input_region(&self, rect: Rect, rig: &Rig) -> &Arc<[Rect]> {
        self.input.get_or_init(|| {
            super::input_mask::silhouette(rect, &self.faces, &self.model, Some(rig), &self.masks)
        })
    }
    pub fn paint(&self, painter: &egui::Painter) {
        painter.add(egui::Shape::Mesh(self.shadow.clone()));
        painter.extend(self.meshes.iter().cloned().map(egui::Shape::Mesh));
        for rect in &self.masks {
            super::scene::censor_bar(painter, *rect);
        }
    }
}
// egui subtracts predicted_dt from delays. Here the deadline already accounts for
// time spent in the frame, so asking for 16 ms directly would wake immediately.
pub(super) fn wake_after(ctx: &egui::Context, wait: Duration) {
    let prediction = ctx.input(|i| Duration::try_from_secs_f32(i.predicted_dt).unwrap_or_default());
    ctx.request_repaint_after(wait.saturating_add(prediction));
}

#[derive(Default)]
pub(super) struct FrameCache {
    deadline: Option<Instant>,
    early: bool,
    pub gpu_allowed: bool,
    last_pose: Option<(Option<View>, Option<u64>, crate::Outfit, bool, usize)>,
    #[cfg(feature = "desktop")]
    last_pose_ms: u64,
    #[cfg(feature = "desktop")]
    hidden: bool,
    skirt: super::skirt::Simulation,
    grab: super::rig::grab::Grab,
    stir: super::skirt::Stir,
    #[cfg(feature = "desktop")]
    static_input: Option<(IdleKey, Arc<[Rect]>)>,
    key: Option<IdleKey>,
    prev: Option<Prepared>,
}
impl FrameCache {
    pub fn begin_tick(&mut self, now: Instant, hz: u32) {
        let period = Duration::from_secs_f64(1. / f64::from(hz));
        self.early = self.deadline.is_some_and(|t| t > now + Duration::from_micros(500) && t <= now + period);
        if !self.early {
            // Maintain cadence across small wakeup delays, never catch up a backlog.
            let base = self.deadline.filter(|&t| t <= now + Duration::from_micros(500)
                && now.saturating_duration_since(t) < period / 2).unwrap_or(now);
            self.deadline = Some(base + period);
        }
    }

    pub fn due(&self) -> bool { !self.early }

    #[cfg(feature = "desktop")]
    pub fn room_budget(&mut self, hidden: bool, now: u64) {
        // Keep cloth and anchors ticking out of view. Never show an old pose
        // on the first frame back, even if a mouse event woke the window early.
        if hidden {
            self.early |= now.saturating_sub(self.last_pose_ms) < 100;
        } else if self.hidden {
            self.early = false;
        }
        self.hidden = hidden;
    }

    pub fn schedule(&self, ctx: &egui::Context) {
        let wait = self.deadline.map_or(Duration::ZERO, |t| t.saturating_duration_since(Instant::now()));
        wake_after(ctx, wait);
    }

    pub fn last_model(&self) -> Option<&Model> { self.prev.as_ref().map(|frame| &frame.model) }

    pub fn skirt_active(&self) -> bool { self.skirt.enabled() && self.skirt.active() }
    pub fn set_physics(&mut self, physics: crate::profile::PhysicsSettings) {
        if self.skirt.physics() != physics {
            let toggles_changed = !self.skirt.physics().toggles_eq(physics);
            self.skirt.set_physics(physics);
            if toggles_changed {
                self.stir.reset();
            }
            self.key = None;
            self.prev = None;
        }
    }
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn secondary_contacts(&mut self)->&mut super::skirt::hand_field::Field {
        &mut self.skirt.hand_field
    }
    pub fn reset_physics(&mut self) {
        self.skirt.reset();
        self.stir.reset();
    }
    pub fn invalidate(&mut self) {
        self.key = None;
        self.prev = None;
    }
    pub fn pause_stir(&mut self, rig: &Rig) {
        self.stir.reset();
        self.skirt.blow(super::skirt::Wind::default(), rig.unscaled(Vec3::ZERO));
    }
    pub fn hold_chest(
        &mut self,
        rig: &Rig,
        view: View,
        grab: Option<(Target, Pos2)>,
        pointer: Option<Pos2>,
    ) {
        if let (Some((target, start)), Some(p)) = (grab, pointer) {
            let drag_px = p - start;
            let px_per_m = rig.pixels(view.scale).max(1.);
            let pull = (Vec3::new(drag_px.x, -drag_px.y, 0.) * 0.45 / px_per_m).clamp_length_max(0.011);
            let press = Vec3::new(0., -0.001, -0.002);
            self.skirt
                .touch_chest(Some(target), view.rot().inverse() * (pull + press));
        } else {
            self.skirt.touch_chest(None, Vec3::ZERO);
        }
    }
    /// The pointer moving in front of her stirs the air: hair and cloth near it follow.
    pub fn stir(&mut self, rig: &Rig, view: View, pointer: Option<Pos2>, ms: u64) {
        let back = view.rot().inverse();
        let physics = self.skirt.physics();
        let wind = self.stir.update(
            pointer.map(|p| rig.unscaled(view.world(p))),
            rig.middle(),
            [back * Vec3::X, back * Vec3::Y, back * Vec3::NEG_Z],
            ms as f32 / 1000.,
            physics.cursor_radius,
            physics.cursor_turbulence,
        );
        self.skirt.blow(wind, rig.unscaled(Vec3::ZERO));
    }
    /// The snap of the fingers that changes an outfit, see `Grab::snapping`.
    pub fn snapping(&mut self, time: Option<(f32, f32)>) { self.grab.snapping(time) }
    pub fn painting(&mut self, time: Option<f32>) { self.grab.painting(time) }
    /// A hand is held or being let go.
    pub fn grab_active(&self) -> bool { self.grab.active() }
    /// The hand or the foot of the last posed frame that lies under the pointer.
    pub fn pick_limb(&self, rig: &Rig, view: View, pointer: Pos2) -> Option<Target> {
        self.grab.pick(rig.unscaled(view.world(pointer)), view.rot(), rig.pixels(view.scale))
    }
    pub fn grab_events(&mut self) -> std::vec::Drain<'_, super::rig::grab::Event> { self.grab.events() }
    #[cfg(feature = "desktop")]
    pub fn static_region(
        &mut self,
        state: &Companion,
        view: View,
        moving: bool,
        rect: Rect,
        faces: &[Projected],
        model: &Model,
    ) -> Arc<[Rect]> {
        let key = IdleKey::new(state, view, moving);
        if let Some((old, region)) = &self.static_input {
            if key.as_ref() == Some(old) {
                return region.clone();
            }
        }
        let region =
            super::input_mask::silhouette(rect, faces, model, None, &view.censor_rects(model));
        self.static_input = key.map(|k| (k, region.clone()));
        region
    }
    pub fn prepare(
        &mut self,
        rig: &Rig,
        state: &Companion,
        clip: Option<(usize, f32)>,
        reach: Option<(Target, Vec3)>,
        sample: Option<&Sample>,
        view: View,
        cursor: Option<Pos2>,
    ) -> (&Prepared, Option<Option<Target>>, [Duration; 4]) {
        self.prepare_nylon(rig,state,clip,reach,sample,view,cursor,None)
    }
    pub fn prepare_nylon(
        &mut self,
        rig: &Rig,
        state: &Companion,
        clip: Option<(usize, f32)>,
        reach: Option<(Target, Vec3)>,
        sample: Option<&Sample>,
        view: View,
        cursor: Option<Pos2>,
        nylon: Option<&mut super::nylon::Simulator>,
    ) -> (&Prepared, Option<Option<Target>>, [Duration; 4]) {
        #[cfg(all(windows,feature="vr"))]
        if !rig.room_pose.is_some_and(|p|p.vr_contact_enabled) {self.skirt.hand_field.clear();}
        let start = Instant::now();
        #[cfg(feature="desktop")]
        let staged=rig.interaction.is_some();
        #[cfg(not(feature="desktop"))]
        let staged=false;
        let key = IdleKey::new(
            state,
            view,
            staged || clip.is_some()
                || reach.is_some()
                || sample.is_some()
                || rig.live_pose.is_some()
                || rig.selfie.is_some()
                || rig.room_pose.is_some()
                || rig.warmup.is_some()
                || nylon.as_deref().is_some_and(super::nylon::Simulator::active)
                || self.skirt.active()
                || self.grab.active()
                || rig.act.is_some()
                || rig.knock_time.is_some()
                || super::rig::task_anim::frame().is_some()
                || rig.look.is_some_and(|(_, weight)| weight > 0.)
                || rig.speech != super::SpeechPose::default(),
        );
        let mut times = [Duration::ZERO; 4];
        // A room camera moves independently from the avatar. Desktop projections
        // on the other hand must be refreshed when the view changes.
        let stamp = (rig.room_pose.is_none().then_some(view), state.events().back().map(|e| e.seq),
            state.outfit, state.censor(), rig as *const Rig as usize);
        let direct = self.gpu_allowed && rig.fragments.is_some() && cursor.is_none();
        let gpu = direct && rig.gpu_skin.is_some() && nylon.is_some();
        let need_cpu = !gpu && self.prev.as_ref().is_some_and(|p| p.model.gpu_skin.is_some());
        if self.prev.is_none() || need_cpu || self.key != key || self.last_pose != Some(stamp)
            || (key.is_none() && self.due())
        {
            self.last_pose = Some(stamp);
            #[cfg(feature = "desktop")]
            { self.last_pose_ms = state.now(); }
            let batches = self.prev.take().map(|p| p.meshes).unwrap_or_default();
            let mut model = if let Some(nylon) = nylon {
                self.grab.set(super::rig::grab::Input {
                    rotation: view.rot(),
                    pixels: rig.pixels(view.scale),
                    now_ms: state.now(),
                });
                rig.frame_interactive(clip, state, reach, sample, nylon, &mut self.skirt, &mut self.grab, gpu)
            } else {
                rig.frame_motion(clip, state, reach, sample)
            };
            model.dancing = state.activity() == crate::Activity::Dance;
            let posed = Instant::now();
            // A lit package casts its shadow in the surface pass, on a floor and a wall.
            let cast = model.ground.is_some() && rig.fragments.as_ref().is_some_and(|assets| assets.lit());
            let shadow = if cast || model.hide_shadow { Arc::default() } else { Arc::new(view.shadow_mesh(&model)) };
            let shaded = Instant::now();
            // The apartment builds camera geometry only for visible actors. Its
            // picking path reprojects the current model on the press itself.
            let room=rig.room_pose.is_some();
            let faces = if room || direct {
                Vec::new()
            } else if rig.fragments.is_some() {
                view.project_gl(&model)
            } else {
                view.project_lit(&model, true)
            };
            let projected = Instant::now();
            let meshes = if room || rig.fragments.is_some(){Vec::new()}else{View::meshes(&faces, &model, true, batches)};
            let masks = if room {Vec::new()} else {view.censor_rects(&model)};
            let hit = if room {None} else {super::input_mask::pick(&faces, &model, rig, cursor,view)};
            self.prev = Some(Prepared {
                geometry:Default::default(),
                input: Default::default(),
                model,
                shadow,
                meshes,
                masks,
                faces,
                last_hit: (cursor, hit),
            });
            self.key = key;
            times = [
                posed - start,
                shaded - posed,
                projected - shaded,
                projected.elapsed(),
            ];
        }
        let frame = self.prev.as_mut().unwrap();
        if !direct && rig.room_pose.is_none() && rig.fragments.is_some()
            && frame.faces.is_empty() && !frame.model.faces.is_empty()
        {
            frame.faces = view.project_gl(&frame.model);
        }
        if frame.last_hit.0 != cursor {
            frame.last_hit = (
                cursor,
                super::input_mask::pick(&frame.faces, &frame.model, rig, cursor,view),
            );
        }
        (frame, frame.last_hit.1, times)
    }
}
