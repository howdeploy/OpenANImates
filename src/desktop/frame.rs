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

// The only production deferred path is certified current-frame hardware
// geometry with no pointer, or a conservative outside-pointer proof.
// Inside/uncertain pointers always use the original eager exact picker.
#[cfg(all(test,ani_dx12))]
thread_local! { static DEFER_TEST:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)}; }
#[cfg(all(test,ani_dx12))]
pub(super) fn set_deferred_projection_test_flag(value:Option<bool>){
    DEFER_TEST.with(|v|v.set(value));
}
#[cfg(ani_dx12)]
fn deferred_projection_enabled()->bool{
    #[cfg(test)]
    if let Some(v)=DEFER_TEST.with(|v|v.get()){return v;}
    static ENABLED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ENABLED.get_or_init(||crate::ui::perf_enabled("ANI_LAZY_GPU_PROJECTION"))
}
#[cfg(ani_dx12)]
fn projection_trace(event:&str){
    static TRACE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *TRACE.get_or_init(||std::env::var("ANI_LAZY_PROJECTION_TRACE").as_deref()==Ok("1")){
        eprintln!("ANI_LAZY_PROJECTION event={event}");
    }
}
#[cfg(ani_dx12)]
fn strictly_outside(rect:Rect,p:Pos2)->bool{
    p.x<rect.min.x||p.y<rect.min.y||p.x>rect.max.x||p.y>rect.max.y
}
#[cfg(ani_dx12)]
fn outside_bounds(model:&Model,view:View,p:Pos2)->Option<Rect>{
    if !p.x.is_finite()||!p.y.is_finite() || model.indexed.len()!=model.face_count() {return None;}
    let rotation=view.rot();
    let rotated=model.view_vertices(rotation);
    let mut bounds=Rect::NOTHING;
    let include=|bounds:&mut Rect,p:Vec3|{
        // Exact same projection arithmetic as View::project_into.
        let point=view.center+egui::vec2(p.x,-p.y)*view.scale;
        if !point.x.is_finite()||!point.y.is_finite(){false}else{bounds.extend_with(point);true}
    };
    for &q in rotated.iter(){if !include(&mut bounds,q){return None;}}
    // Unique vertices alone may already prove this pointer is uncertain.
    // Avoid walking unindexed rows in that case, and retain the eager path.
    if !strictly_outside(bounds,p){return None;}
    for (i,ids) in model.indexed.iter().enumerate(){
        if ids[0]==u32::MAX{
            for v in model.face_vertices_at(i){if !include(&mut bounds,rotation*v){return None;}}
        }
    }
    strictly_outside(bounds,p).then_some(bounds)
}
#[cfg(ani_dx12)]
enum Projection {
    Eager(Vec<Projected>),
    Deferred {view:View,bounds:Option<Rect>,spare:std::cell::RefCell<Option<Vec<Projected>>>,
        expanded:std::cell::OnceCell<Vec<Projected>>},
}
#[cfg(ani_dx12)]
impl Projection{
    fn faces<'a>(&'a self,model:&Model)->&'a [Projected]{
        match self {
            Self::Eager(faces)=>faces,
            Self::Deferred{view,spare,expanded,..}=>expanded.get_or_init(||{
                projection_trace("materialize");
                view.project_into(model,false,false,spare.borrow_mut().take().unwrap_or_default())
            }),
        }
    }
    fn pick(&self,model:&Model,rig:&Rig,cursor:Option<Pos2>,view:View)->Option<Option<Target>>{
        let p=cursor?;
        if let Self::Deferred{bounds:Some(b),..}=self{
            if strictly_outside(*b,p){return None;}
        }
        // A newly moving cursor can enter an otherwise cached pose; always
        // materialize THIS pose before using existing exact picking.
        super::input_mask::pick(self.faces(model),model,rig,Some(p),view)
    }
    fn recycle(self)->Vec<Projected>{
        match self {
            Self::Eager(faces)=>faces,
            Self::Deferred{spare,expanded,..}=>expanded.into_inner().or_else(||spare.into_inner()).unwrap_or_default(),
        }
    }
}

pub(super) struct Prepared {
    #[cfg(ani_dx12)]
    reusable: std::cell::RefCell<Option<super::surface_gl::Geometry>>,
    geometry: std::cell::RefCell<Option<(crate::profile::LightingSettings, Rect, Arc<super::surface_gl::Geometry>)>>,
    pub input: std::cell::OnceCell<std::sync::Arc<[Rect]>>,
    pub model: Model,
    pub shadow: Arc<egui::Mesh>,
    pub meshes: Vec<Arc<egui::Mesh>>,
    pub masks: Vec<Rect>,
    #[cfg(ani_dx12)]
    projection:Projection,
    #[cfg(not(ani_dx12))]
    faces: Vec<Projected>,
    #[cfg(all(test,ani_dx12))]
    used_warm_without_projection:std::cell::Cell<bool>,
    last_hit: (Option<Pos2>, Option<Option<Target>>),
}
impl Prepared {
    pub(super) fn faces(&self)->&[Projected]{
        #[cfg(ani_dx12)] { self.projection.faces(&self.model) }
        #[cfg(not(ani_dx12))] { &self.faces }
    }
    fn pick(&self,rig:&Rig,cursor:Option<Pos2>,view:View)->Option<Option<Target>>{
        #[cfg(ani_dx12)] { self.projection.pick(&self.model,rig,cursor,view) }
        #[cfg(not(ani_dx12))] { super::input_mask::pick(&self.faces,&self.model,rig,cursor,view) }
    }
    #[cfg(all(test,ani_dx12))]
    pub(super) fn deferred_test_state(&self)->(bool,bool,bool){
        match &self.projection{
            Projection::Eager(_)=>(false,true,false),
            Projection::Deferred{expanded,..}=>(true,expanded.get().is_some(),self.used_warm_without_projection.get())
        }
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
        let geometry = {
            let mut slot = self.geometry.borrow_mut();
            let reuse = slot
                .as_ref()
                .filter(|(l, r, _)| *l == lighting && *r == rect)
                .map(|(_, _, g)| g.clone());
            match reuse {
                Some(g) => g,
                None => {
                    #[cfg(ani_dx12)]
                    let g = {
                        let previous=self.reusable.take();
                        let g=if matches!(&self.projection,Projection::Deferred{view:original,..} if *original==view){
                            match super::surface_gl::Geometry::try_warm_gpu_without_projection(
                                &self.model,assets,view,rect,lighting,previous){
                                Ok(g)=>{
                                    projection_trace("warm_gpu_no_array");
                                    #[cfg(test)]
                                    self.used_warm_without_projection.set(true);
                                    g
                                }
                                Err(previous)=>{
                                    projection_trace("warm_fallback");
                                    super::surface_gl::Geometry::with_buffers(&self.model,self.faces(),assets,view,rect,lighting,previous)
                                }
                            }
                        }else{
                            super::surface_gl::Geometry::with_buffers(&self.model,self.faces(),assets,view,rect,lighting,previous)
                        };
                        Arc::new(g)
                    };
                    #[cfg(not(ani_dx12))]
                    let g = Arc::new(super::surface_gl::Geometry::new(
                        &self.model, self.faces(), assets, view, rect, lighting,
                    ));
                    *slot = Some((lighting, rect, g.clone()));
                    g
                }
            }
        };
        painter.add(egui::Shape::Callback(renderer.callback(rect,corner_radius,geometry,assets.clone())));
        for mask in &self.masks{super::scene::censor_bar(painter,*mask);}
    }
    pub fn input_region(&self, rect: Rect, rig: &Rig) -> &Arc<[Rect]> {
        self.input.get_or_init(|| {
            #[cfg(ani_dx12)]
            if let Projection::Deferred{view,expanded,..}=&self.projection{
                if expanded.get().is_none(){
                    if let Some(region)=super::input_mask::direct_silhouette(rect,*view,&self.model,Some(rig),&self.masks){
                        return region;
                    }
                }
            }
            super::input_mask::silhouette(rect, self.faces(), &self.model, Some(rig), &self.masks)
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
#[derive(Default)]
pub(super) struct FrameCache {
    skirt: super::skirt::Simulation,
    grab: super::rig::grab::Grab,
    stir: super::skirt::Stir,
    #[cfg(feature = "desktop")]
    static_input: Option<(IdleKey, Arc<[Rect]>)>,
    key: Option<IdleKey>,
    prev: Option<Prepared>,
}
impl FrameCache {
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
        let key = IdleKey::new(
            state,
            view,
            clip.is_some()
                || reach.is_some()
                || sample.is_some()
                || rig.live_pose.is_some()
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
        if key.is_none() || self.key != key || self.prev.is_none() {
            #[cfg(ani_dx12)]
            let (batches,recycled,projected_faces,previous_gpu)=self.prev.take()
                .map(|p|{
                    // Reuse only after the renderer releases the previous paint callback.
                    let geometry=p.geometry.into_inner().and_then(|(_,_,g)|Arc::try_unwrap(g).ok());
                    (p.meshes,p.model.recycle(),p.projection.recycle(),geometry)
                }).unwrap_or_default();
            #[cfg(not(ani_dx12))]
            let batches = self.prev.take().map(|p| p.meshes).unwrap_or_default();
            #[cfg(not(ani_dx12))]
            let recycled = Model::default();
            // Previous warm layout is only a request to capture current
            // source runs; rig and current-frame R25 proofs still decide.
            #[cfg(ani_dx12)]
            let lazy_source_request=cursor.is_none() && deferred_projection_enabled()
                && super::scene::lazy_source::enabled()
                && previous_gpu.as_ref().zip(rig.fragments.as_ref()).is_some_and(|(g,a)|g.can_begin_lazy_source(&recycled,a));
            #[cfg(not(ani_dx12))]
            let lazy_source_request=false;
            let mut model = if let Some(nylon) = nylon {
                self.grab.set(super::rig::grab::Input {
                    rotation: view.rot(),
                    pixels: rig.pixels(view.scale),
                    now_ms: state.now(),
                });
                self.skirt.begin(state.now());
                rig.evaluate_into_with_source(clip,state,reach,sample,None,false,Some(nylon),Some(&mut self.skirt),Some(&mut self.grab),recycled,lazy_source_request)
            } else {
                rig.evaluate_into_with_source(clip,state,reach,sample,None,false,None,None,None,recycled,lazy_source_request)
            };
            model.dancing = state.activity() == crate::Activity::Dance;
            let posed = Instant::now();
            // A lit package casts its shadow in the surface pass, on a floor and a wall.
            let cast = model.ground.is_some() && rig.fragments.as_ref().is_some_and(|assets| assets.lit());
            let shadow = if cast || model.hide_shadow { Arc::default() } else { Arc::new(view.shadow_mesh(&model)) };
            let shaded = Instant::now();
            #[cfg(ani_dx12)]
            let faces = {
            let software=rig.fragments.is_none();
            if !software {
                let rotation=view.rot();
                model.rotated.clear();
                model.rotated.extend(model.unique.iter().map(|&p|rotation*p));
                model.projected_rotation=Some(rotation);
            }
            let may_defer=deferred_projection_enabled() && !software && previous_gpu.is_some()
                && model.fragment_faces.len()==model.face_count();
            let outside=if may_defer {
                if let Some(p)=cursor {outside_bounds(&model,view,p).map(Some)}else{Some(None)}
            }else{None};
            if let Some(bounds)=outside.filter(|_|previous_gpu.as_ref().zip(rig.fragments.as_ref())
                .is_some_and(|(g,a)|g.can_warm_gpu_without_projection(&model,a))){
                projection_trace("deferred_create");
                Projection::Deferred{view,bounds,spare:std::cell::RefCell::new(Some(projected_faces)),
                    expanded:std::cell::OnceCell::new()}
            } else {
                if may_defer{projection_trace("eager_fallback");}
                Projection::Eager(view.project_into(&model,software,software,projected_faces))
            }
            };
            #[cfg(not(ani_dx12))]
            let faces = if rig.fragments.is_some() {
                view.project_gl(&model)
            } else {
                view.project_lit(&model, true)
            };
            let projected = Instant::now();
            #[cfg(ani_dx12)]
            let meshes = if rig.fragments.is_some(){Vec::new()}else{View::meshes(faces.faces(&model),&model,true,batches)};
            #[cfg(not(ani_dx12))]
            let meshes = if rig.fragments.is_some(){Vec::new()}else{View::meshes(&faces, &model, true, batches)};
            let masks = view.censor_rects(&model);
            #[cfg(ani_dx12)]
            let hit=faces.pick(&model,rig,cursor,view);
            #[cfg(not(ani_dx12))]
            let hit = super::input_mask::pick(&faces, &model, rig, cursor,view);
            self.prev = Some(Prepared {
                #[cfg(ani_dx12)]
                reusable:std::cell::RefCell::new(previous_gpu),
                geometry:Default::default(),
                input: Default::default(),
                model,
                shadow,
                meshes,
                masks,
                #[cfg(ani_dx12)]
                projection:faces,
                #[cfg(not(ani_dx12))]
                faces,
                #[cfg(all(test,ani_dx12))]
                used_warm_without_projection:std::cell::Cell::new(false),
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
        if frame.last_hit.0 != cursor {
            frame.last_hit = (
                cursor,
                frame.pick(rig,cursor,view),
            );
        }
        (frame, frame.last_hit.1, times)
    }
}

#[cfg(all(test,ani_dx12))]
#[path="deferred_projection_probe.rs"]
mod deferred_projection_probe;
