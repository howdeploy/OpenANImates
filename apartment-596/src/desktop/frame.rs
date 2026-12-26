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

// QA only: quiet except an aggregate every 120 samples per stage.
pub(super) fn avatar_probe() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(|| std::env::var_os("OPENANI_QA_AVATAR_CPU271").is_some())
}
pub(super) fn avatar_metric(stage: usize, ns: std::time::Duration, work: usize, aux: usize) {
    #[derive(Default)]
    struct Samples { us: Vec<f64>, work:usize, aux:usize, hi:usize }
    static DATA: std::sync::OnceLock<std::sync::Mutex<[Samples;4]>>=std::sync::OnceLock::new();
    let mut data=DATA.get_or_init(|| std::sync::Mutex::new(std::array::from_fn(|_|Samples::default()))).lock().unwrap();
    let d=&mut data[stage]; let t=ns.as_secs_f64()*1e3;
    d.us.push(t);d.work+=work;d.aux+=aux;d.hi=d.hi.max(work);
    if d.us.len()==120 {
        d.us.sort_by(f64::total_cmp);
        eprintln!("AVATAR_CPU271 stage={} samples=120 p50_ms={:.3} p90_ms={:.3} p99_ms={:.3} work_total={} work_max={} aux_total={}",
                 ["prepare","pose","pack","upload"][stage],d.us[60],d.us[107],d.us[118],d.work,d.hi,d.aux);
        d.us.clear();d.work=0;d.aux=0;d.hi=0;
    }
}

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
                #[cfg(feature="room-dev")] slow376::geometry489(false);
                return g.clone();
            }
        }
        let probe = room.is_some() && avatar_probe();
        let started = probe.then(Instant::now);
        #[cfg(feature="room-dev")] slow376::geometry489(true);
        #[cfg(feature="room-dev")] let _nested489=slow376::nested489_span(1);
        let geometry = Arc::new(match room {
            None => super::surface_gl::Geometry::new(&self.model, &self.faces, assets, view, rect, lighting),
            Some(room) => {
                // This Prepared owns one immutable pose. Rotation and clip
                // packing inputs must match exactly; projection and all light
                // values are refreshed every paint. Never reuse across poses.
                let previous = slot.as_ref().filter(|(_, old_rect, old_view, g)|
                    *old_rect == rect && *old_view == view && g.room.is_some()
                ).map(|(_,_,_,g)|g.as_ref());
                super::surface_gl::Geometry::with_room_reuse(
                    &self.model, &[], assets, view, rect, lighting, Some(room), previous,
                )
            },
        });
        #[cfg(feature="room-dev")] drop(_nested489);
        if let Some(at)=started {
            let elapsed=at.elapsed();
            avatar_metric(2, elapsed, geometry.floats271(), 0);
            #[cfg(all(not(test),feature="room-dev"))]
            if super::rig::face_stage374_enabled(self.model.partpack370_mode){
                let previous=slot.as_ref().map(|(_,_,_,g)|g.as_ref());
                super::rig::face_stage374_pack(&self.model,elapsed,geometry.face_stage374_counts(previous));
            }
        }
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
    // Before an actual press on the prior published pose, recover only its
    // deferred source faces, not a second live rig/cloth/nylon evaluation.
    pub(super) fn materialize_resident510(&mut self){
        if let Some(p)=self.prev.as_mut(){
            if p.model.materialize_resident510(){
                if super::rig::resident526_enabled(){p.model.gpu_skin=None;} // exact current full CPU pick model after first consumer
                p.geometry.get_mut().take();
                p.input.take();
            }
        }
    }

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
        let start = Instant::now();
        let probe = rig.room_pose.is_some() && avatar_probe();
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
        let need_cpu = self.prev.as_ref().is_some_and(|p| p.model.gpu_skin.as_ref().is_some_and(|skin| !gpu || (rig.resident502_near && !skin.full_cpu502))
            ||(!rig.resident510_defer&&!p.model.resident510.is_empty()));
        #[cfg(feature="room-dev")] slow376::pose489(self.early);
        if self.prev.is_none() || need_cpu || self.key != key || self.last_pose != Some(stamp)
            || (key.is_none() && self.due())
        {
            #[cfg(feature="room-dev")] slow376::recompute489(self.early);
            let same_rig339=self.last_pose.as_ref().is_some_and(|old|old.4==stamp.4);
            self.last_pose = Some(stamp);
            #[cfg(feature = "desktop")]
            { self.last_pose_ms = state.now(); }
            let recycle339=cfg!(feature="room-dev") && rig.room_pose.is_some() && nylon.is_some() && same_rig339
                && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                && std::env::var("OPENANI_QA_RECYCLE339").as_deref()==Ok("1");
            let (batches,seed339)=match self.prev.take() {
                Some(p)=>(p.meshes, if recycle339 {Some(p.model.recycle_room_storage339())} else {None}),
                None=>(Vec::new(),None),
            };
            #[cfg(feature="room-dev")] let _rig489=slow376::nested489_span(0);
            let mut model = if let Some(nylon) = nylon {
                self.grab.set(super::rig::grab::Input {
                    rotation: view.rot(),
                    pixels: rig.pixels(view.scale),
                    now_ms: state.now(),
                });
                rig.frame_interactive_recycled339(clip, state, reach, sample, nylon, &mut self.skirt, &mut self.grab, gpu,seed339)
            } else {
                rig.frame_motion(clip, state, reach, sample)
            };
            #[cfg(feature="room-dev")] drop(_rig489);
            model.dancing = state.activity() == crate::Activity::Dance;
            let posed = Instant::now();
            if probe {
                let gpu_tri = model.gpu_skin.as_ref().map_or(0, |skin| skin.draws.iter().map(|k| k.count as usize / 3).sum());
                avatar_metric(1, posed-start, model.faces.len(), gpu_tri);
            }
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
        if probe { avatar_metric(0, start.elapsed(), usize::from(times[0] != Duration::ZERO), usize::from(self.early)); }
        (frame, frame.last_hit.1, times)
    }
}

// Runtime tail diagnostic only; no scheduling or simulation changes.
#[cfg(feature="room-dev")]
pub(super) mod slow376 {
    use std::{cell::RefCell, sync::OnceLock, time::Instant};
    const N:usize=12;
    const NAMES:[&str;N]=["reload_scan","profile_capture","profile_save","room_touch","plan","resident","prepare_view","pose","room_show","desktop_tick","native_input","room_budget"];
    thread_local!{static ST:RefCell<State>=RefCell::new(State::default());}
    fn enabled()->bool{
        static ON:OnceLock<bool>=OnceLock::new();
        *ON.get_or_init(||std::env::var("OPENANI_QA_SLOW376").as_deref()==Ok("1")
            && std::env::args_os().any(|v|v=="--game-room"))
    }
    #[derive(Clone,Copy)]
    struct Door380{
        slide:[f32;2],open:[bool;2],motion:Option<usize>,drag:Option<usize>,
        visible:bool,animate:bool,distant:bool,walking:bool,
    }
    fn door_on380()->bool{
        static ON:OnceLock<bool>=OnceLock::new();
        *ON.get_or_init(||std::env::var("OPENANI_QA_DOOR_SLOW380").as_deref()==Ok("1") && enabled())
    }
    pub(in crate::ui) fn door_context380(slide:[f32;2],open:[bool;2],motion:Option<usize>,
        drag:Option<usize>,visible:bool,animate:bool,distant:bool,walking:bool){
        if !door_on380(){return;}
        ST.with(|s|{if let Some(r)=s.borrow_mut().current.as_mut(){
            r.door=Some(Door380{slide,open,motion,drag,visible,animate,distant,walking});
        }});
    }
    #[derive(Clone)]
    struct Record{
        seq:u64,start:Instant,focused:bool,minimized:bool,app_us:u64,
        phase:[u64;N],calls:[u32;N],door:Option<Door380>,nested489:[u64;2],counts489:[u64;6],rig491:[u64;24],pack491:[u64;10],counts491:[u64;22],counts494:[u64;8],
    }
    #[derive(Default)]
    struct State{
        current:Option<Record>,prev:Option<Record>,seq:u64,slow50:u64,slow100:u64,
        eligible_frames:u64,focused_frames:u64,passive_frames:u64,slow_logged50:u64,slow_logged100:u64,summaries:u64,
        max_interval:u64,max_app:u64,max_phase:[u64;N],calls:[u64;N],
        last_door:Option<Door380>,door_frames:u64,door_moving:u64,door_reveal:u64,
        door_gt50:u64,door_gt100:u64,door_max_interval:u64,door_max_pose:u64,
        door_logs:u64,door_high_logs:u64,clock0:Option<Instant>,door_episode_start:Option<Instant>,door_episode:u64,door_was_moving:bool,
    }
    fn passive()->bool{static ON:OnceLock<bool>=OnceLock::new();*ON.get_or_init(||std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some())}
    fn us(t:Instant)->u64{t.elapsed().as_micros().min(u128::from(u64::MAX)) as u64}
    fn diagnostic489()->bool{super::super::game::diagnostic489_mode()!=0}
    // Only the explicit validated timing route publishes per-App-update spans.
    // Existing SLOW376 QA logs and normal frame/simulation behavior are unchanged.
    pub(in crate::ui) struct Scope{ctx489:Option<eframe::egui::Context>}
    impl Drop for Scope{
        fn drop(&mut self){ST.with(|s|{
            let mut s=s.borrow_mut();
            if let Some(mut r)=s.current.take(){
                r.app_us=us(r.start);
                if let Some(ctx)=&self.ctx489{
                    let id=eframe::egui::Id::new("openani.timing489.app_spans");
                    ctx.data_mut(|d|{
                        let mut v=d.get_temp::<[u64;22]>(id).unwrap_or([0;22]);
                        v[0]+=r.app_us;v[1]+=1;
                        for i in 0..N{v[2+i]+=r.phase[i];}
                        for i in 0..2{v[14+i]+=r.nested489[i];}
                        for i in 0..6{v[16+i]+=r.counts489[i];}
                        d.insert_temp(id,v);
                        let id491=eframe::egui::Id::new("openani.timing491.rig_pack");
                        let mut v491=d.get_temp::<([u64;24],[u64;10],[u64;22])>(id491).unwrap_or(([0;24],[0;10],[0;22]));
                        for i in 0..24{v491.0[i]+=r.rig491[i];}
                        for i in 0..10{v491.1[i]+=r.pack491[i];}
                        for i in 0..22{v491.2[i]+=r.counts491[i];}
                        d.insert_temp(id491,v491);
                        let id494=eframe::egui::Id::new("openani.timing494.pack");
                        let mut v494=d.get_temp::<[u64;8]>(id494).unwrap_or([0;8]);
                        for i in 0..8{v494[i]+=r.counts494[i];}
                        d.insert_temp(id494,v494);
                    });
                }else{s.prev=Some(r);}
            }
        });}
    }
    pub(in crate::ui) fn begin(ctx:&eframe::egui::Context,room:bool)->Option<Scope>{
        let diag489=room&&diagnostic489();if !room || (!enabled()&&!diag489){return None;}
        let t=Instant::now();
        let (focused,minimized)=ctx.input(|i|(i.focused,i.viewport().minimized==Some(true)));
        ST.with(|s|{
            let mut s=s.borrow_mut();
            if diag489{s.prev=None;}
            if let Some(r)=s.prev.take(){
                let interval=t.saturating_duration_since(r.start).as_micros().min(u128::from(u64::MAX)) as u64;
                let focused_pair=r.focused && focused && !r.minimized && !minimized;
                let passive_pair=passive() && !r.minimized && !minimized && !focused_pair;
                let eligible=focused_pair || passive_pair;
                if eligible{
                    s.eligible_frames+=1;
                    if passive_pair{s.passive_frames+=1;}else{s.focused_frames+=1;}
                    if interval>50_000{s.slow50+=1;}
                    if interval>100_000{s.slow100+=1;}
                    s.max_interval=s.max_interval.max(interval);
                    s.max_app=s.max_app.max(r.app_us);
                    for i in 0..N{s.max_phase[i]=s.max_phase[i].max(r.phase[i]);s.calls[i]+=u64::from(r.calls[i]);}
                }
                if let Some(d)=r.door{
                    let origin=*s.clock0.get_or_insert(r.start);
                    let prior=s.last_door.replace(d);
                    let moved=prior.is_some_and(|p|p.slide.map(f32::to_bits)!=d.slide.map(f32::to_bits));
                    let started=prior.is_some_and(|p|p.open!=d.open);
                    let reveal=prior.is_some_and(|p|!p.visible && d.visible);
                    let changed=prior.is_some_and(|p|p.visible!=d.visible || p.distant!=d.distant
                        || p.motion!=d.motion || p.drag!=d.drag);
                    let moving=moved || started || d.motion.is_some() || d.drag.is_some();
                    let settled=s.door_was_moving && !moving;
                    if moving && !s.door_was_moving{
                        s.door_episode+=1;s.door_episode_start=Some(r.start);
                    }
                    s.door_was_moving=moving;
                    let since=|t:Instant|r.start.saturating_duration_since(t).as_micros().min(u128::from(u64::MAX)) as u64;
                    let episode_elapsed=s.door_episode_start.map_or(0,since);
                    let session_elapsed=since(origin);
                    if eligible{
                        s.door_frames+=1;
                        s.door_moving+=u64::from(moving);
                        s.door_reveal+=u64::from(reveal);
                        if moving || reveal{
                            s.door_gt50+=u64::from(interval>50_000);
                            s.door_gt100+=u64::from(interval>100_000);
                            s.door_max_interval=s.door_max_interval.max(interval);
                            s.door_max_pose=s.door_max_pose.max(r.phase[7]);
                        }
                        if (moving || reveal || started || changed || settled) &&
                            ((interval>100_000 && s.door_high_logs<24) ||
                             (interval<=100_000 && (interval>50_000 || started || reveal || changed || settled) && s.door_logs<48)){
                            if interval>100_000{s.door_high_logs+=1;}else{s.door_logs+=1;}
                            eprintln!("DOOR380 frame={} episode={} episode_elapsed_us={} session_elapsed_us={} focused={} passive={} moving={} settled={} reveal={} open={:?} slide={:?} motion={:?} drag={:?} visible={} animate={} distant={} resident_walking={} interval_us={} app_us={} outside_us={} resident_us={} prepare_view_us={} pose_us={} show_us={}",
                                r.seq,s.door_episode,episode_elapsed,session_elapsed,focused_pair,passive_pair,moving,settled,reveal,d.open,d.slide,d.motion,d.drag,
                                d.visible,d.animate,d.distant,d.walking,interval,r.app_us,
                                interval.saturating_sub(r.app_us),r.phase[5],r.phase[6],r.phase[7],r.phase[8]);
                        }
                    }
                }
                if eligible && ((interval>100_000 && s.slow_logged100<32) || (interval>50_000 && interval<=100_000 && s.slow_logged50<24)) {
                    if interval>100_000{s.slow_logged100+=1;}else{s.slow_logged50+=1;}
                    let phases=NAMES.iter().enumerate().filter(|(i,_)|r.calls[*i]!=0)
                        .map(|(i,name)|format!("{name}={}us/{}",r.phase[i],r.calls[i]))
                        .collect::<Vec<_>>().join(" ");
                    eprintln!("SLOW376 frame={} next_focused={} passive={} interval_us={} app_us={} outside_app_us={} {phases}",
                        r.seq,focused_pair,passive_pair,interval,r.app_us,interval.saturating_sub(r.app_us));
                }
                if s.eligible_frames!=0 && s.eligible_frames%120==0 && s.summaries<40 && eligible{
                    s.summaries+=1;
                    let phases=NAMES.iter().enumerate().map(|(i,name)|format!("{name}={}us/{}",s.max_phase[i],s.calls[i]))
                        .collect::<Vec<_>>().join(" ");
                    eprintln!("SLOW376 summary eligible={} focused={} passive={} gt50={} gt100={} max_interval_us={} max_app_us={} maxima_and_calls {phases}",
                        s.eligible_frames,s.focused_frames,s.passive_frames,s.slow50,s.slow100,s.max_interval,s.max_app);
                }
            }
            s.seq+=1;let seq=s.seq;
            s.current=Some(Record{seq,start:t,focused,minimized,app_us:0,phase:[0;N],calls:[0;N],door:None,nested489:[0;2],counts489:[0;6],rig491:[0;24],pack491:[0;10],counts491:[0;22],counts494:[0;8]});
        });
        Some(Scope{ctx489:diag489.then(||ctx.clone())})
    }
    pub(in crate::ui) fn finish(){
        if !enabled(){return;}
        ST.with(|s|{
            let s=s.borrow();
            if s.eligible_frames==0{return;}
            if s.door_frames!=0{
                eprintln!("DOOR380 final frames={} moving={} reveal={} gt50={} gt100={} max_interval_us={} max_pose_us={}",
                    s.door_frames,s.door_moving,s.door_reveal,s.door_gt50,s.door_gt100,s.door_max_interval,s.door_max_pose);
            }
            let phases=NAMES.iter().enumerate().map(|(i,name)|format!("{name}={}us/{}",s.max_phase[i],s.calls[i]))
                .collect::<Vec<_>>().join(" ");
            eprintln!("SLOW376 final eligible={} focused={} passive={} gt50={} gt100={} max_interval_us={} max_app_us={} maxima_and_calls {phases}",
                s.eligible_frames,s.focused_frames,s.passive_frames,s.slow50,s.slow100,s.max_interval,s.max_app);
        });
    }
    pub(in crate::ui) struct Span{idx:usize,seq:u64,start:Instant}
    impl Drop for Span{
        fn drop(&mut self){ST.with(|s|{if let Some(r)=s.borrow_mut().current.as_mut(){
            if r.seq==self.seq {r.phase[self.idx]+=us(self.start);r.calls[self.idx]+=1;}
        }});}
    }
    pub(in crate::ui) fn span(idx:usize)->Option<Span>{
        if !enabled()&&!diagnostic489(){return None;}
        ST.with(|s|s.borrow().current.as_ref().map(|r|Span{idx,seq:r.seq,start:Instant::now()}))
    }
    // Nested actual work counters: early, recomputed, prepare calls,
    // recomputed while early, geometry recomputed, geometry calls.
    pub(in crate::ui) fn pose489(early:bool){
        if diagnostic489(){ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){r.counts489[0]+=u64::from(early);r.counts489[2]+=1;});}
    }
    pub(in crate::ui) fn recompute489(early:bool){
        if diagnostic489(){ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){r.counts489[1]+=1;r.counts489[3]+=u64::from(early);});}
    }
    pub(in crate::ui) fn geometry489(recompute:bool){
        if diagnostic489(){ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){r.counts489[4]+=u64::from(recompute);r.counts489[5]+=1;});}
    }
    // Inclusive nested timings and capacity/work witnesses, actual calls only.
    pub(in crate::ui) fn pack494_record(counts:[u64;8]){
        if !diagnostic489(){return;}
        ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){for i in 0..8{r.counts494[i]+=counts[i];}});
    }
    pub(in crate::ui) fn rig491_record(ms:[f64;20],nested:[u64;5],counts:[u64;10]){
        if !diagnostic489(){return;}
        ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){
            for i in 0..20{r.rig491[i]+=(ms[i]*1000.) as u64;}
            for i in 0..4{r.rig491[20+i]+=nested[i];}
            for i in 0..10{r.counts491[i]+=counts[i];}
        });
    }
    pub(in crate::ui) fn pack491_record(us:[u64;10],counts:[u64;12]){
        if !diagnostic489(){return;}
        ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){
            for i in 0..10{r.pack491[i]+=us[i];}
            for i in 0..12{r.counts491[10+i]+=counts[i];}
        });
    }
    pub(in crate::ui) struct Nested489{idx:usize,seq:u64,start:Instant}
    impl Drop for Nested489{
        fn drop(&mut self){ST.with(|s|if let Some(r)=s.borrow_mut().current.as_mut(){if r.seq==self.seq{r.nested489[self.idx]+=us(self.start);}});}
    }
    pub(in crate::ui) fn nested489_span(idx:usize)->Option<Nested489>{
        if !diagnostic489(){return None;}
        ST.with(|s|s.borrow().current.as_ref().map(|r|Nested489{idx,seq:r.seq,start:Instant::now()}))
    }
}
