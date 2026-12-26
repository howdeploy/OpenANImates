#[path="render/fridge178.rs"]
mod fridge178;
use super::{interior, screens, walk, smooth, Model, Mat4, Vec3, vec3, Room};

static CAPTURE_STABLE_MATERIAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(super) fn capture_stable_material() -> bool {
    CAPTURE_STABLE_MATERIAL.load(std::sync::atomic::Ordering::Relaxed)
}
use super::super::{surface_gl, scene};
use eframe::{egui, glow::{self, HasContext}};
use std::sync::{Arc, Mutex};

mod shadows;
#[cfg(all(target_os="windows",feature="room-dev"))] mod domain521;
#[cfg(all(target_os="windows",feature="room-dev"))] mod assembly541;
mod shadow_rect372;
pub(super) fn shadow_rect372_action_ready()->bool{shadow_rect372::action_ready()}
mod hall_bounds298;
#[path="static_diag280.rs"] pub(super) mod static_diag280;
mod bath_mirror;
mod shadow_gather272;
mod bath_final49;
mod bath_optics2;
#[path = "phone_bounce_live146.rs"] pub(super) mod phone_bounce_live146;
mod scaled;
// Only the QA screenshot request performs a synchronous readback.
pub(super) static REQUEST346:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(super) static IMAGE346:std::sync::Mutex<Option<std::sync::Arc<eframe::egui::ColorImage>>>=std::sync::Mutex::new(None);
mod perf;
#[cfg(all(target_os="windows",feature="room-dev"))]
mod manual_perf508;
mod phase277;
#[cfg(all(target_os="windows",feature="room-dev"))] mod bath577;
#[cfg(all(target_os="windows",feature="room-dev"))]
mod uniform_depth367_sample;
#[cfg(all(target_os="windows",feature="room-dev"))]
mod coverage466;
mod coverage467;
#[cfg(all(target_os="windows",feature="room-dev"))]
mod ordinary478_guard;
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) fn room_only547_allowed()->bool{ordinary478_guard::room_only547_allowed()}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod replay_samples371;
mod draw306;
#[path="wardrobe_occlusion273.rs"] mod wardrobe_occlusion273;
mod contact158;
mod preshader324;
mod cost327;
mod program_cache335;
mod renderdoc336;
mod vertex_fetch337;
mod geometry_weld377;


pub(super) type Surface<'a> = (
    &'a Arc<surface_gl::Renderer>, &'a Arc<surface_gl::Assets>,
    scene::View, crate::profile::LightingSettings, &'a super::super::frame::Prepared,
);

#[derive(Clone, Copy)]
pub(super) struct Lighting {
    sources: [f32; 4],
    sky: f32,
    rain: f32,
    slope: [f32;2],
    lamp_arm: Mat4,
    desk_lamp: Mat4,
    bedside_level115:f32,
    strip: [f32;4],
    zones: [f32;4],
    hall_curtain:f32,
    hall_curtain_lag:f32,
    curtain_dynamics:[f32;4],
    ceiling: f32,
    sash: f32,
    feet: [[f32;4];2],
    sole_lengths: [f32;2],
    resident: [f32;4],
}

impl Lighting {
    pub fn new(room: &Room, model: &Model, transform: Mat4) -> Self {
        let hour = room.visual_hour();
        let rain=room.visual_rain();
        let phase=((hour-6.)/13.).clamp(0.,1.)*std::f32::consts::PI;
        let sun=phase.sin().max(0.).sqrt();
        // Diffuse atmospheric light starts before sunrise and lingers after
        // sunset. Direct sun retains the established moving aperture.
        let sky=smooth(((hour-5.0)/2.8).clamp(0.,1.))*
            (1.-smooth(((hour-17.0)/3.5).clamp(0.,1.)))*room.settings.daylight;
        // Ease the night sky back to the eastern side without a midnight jump.
        let night=((hour-19.).rem_euclid(24.)/11.).min(1.);
        let drift=if (6.0..=19.0).contains(&hour) { phase.cos() } else { 2.*smooth(night)-1. };
        let slope=[0.28+0.65*phase.sin(),0.26+0.53*drift];
        let levels=room.visual_light_levels();
        let lamp=levels[0]*room.settings.lamp_strength;
        let ceiling=levels[1]*room.settings.ceiling_strength.unwrap_or(1.);
        let centre = room.resident.centre();
        let mut sole_lengths = [0.;2];
        let feet = [0,1].map(|i| {
            let Some((heel,toe,leg)) = model.feet[i] else { return [0.;4] };
            let Some(bottom) = model.soles[i] else { return [0.;4] };
            let dir = transform.transform_vector3(toe-heel);
            let span=dir.x.hypot(dir.z)+0.113*leg*transform.x_axis.truncate().length();
            sole_lengths[i]=span.clamp(0.145,0.304);
            let mut centre = heel.lerp(toe,0.55);
            centre.y = bottom;
            let sole = transform.transform_point3(centre);
            let lift = (sole.y-super::entry_level::surface(sole.x,sole.z)-0.018*walk::rug(sole)).max(0.);
            [sole.x,sole.z,dir.x.atan2(dir.z),1.-smooth((lift/0.071).min(1.))]
        });
        Self { sources: [sun*room.settings.daylight*(1.-0.78*rain), lamp, hour, room.curtain], sky:sky*(1.-0.22*rain), rain, slope, ceiling, sash:room.sash_offset(),
            lamp_arm:room.task_lamp.arm(), desk_lamp:room.task_lamp.shade(), bedside_level115:room.bedside_level115,
            zones:[levels[2],levels[3],levels[4],levels[5]].map(|v| v*room.settings.ceiling_strength.unwrap_or(1.)),
            hall_curtain:room.home.curtain,
            hall_curtain_lag:room.home.curtain_lag,
            curtain_dynamics:[room.bedroom_curtain_follow.lag,room.bedroom_curtain_follow.roll,room.bedroom_curtain_air,room.home.curtain_roll],
            feet, sole_lengths, strip:room.remote.emission(), resident:[centre.x,centre.z,room.bed_contact(),0.] }
    }
}

pub(super) fn avatar_transform(m: &Model, r: &walk::Resident, turn: f32) -> Mat4 {
    let position = r.position;
    let turn = r.yaw+turn;
    let (origin, scale) = if let Some((hips, floor)) = m.ground.filter(|_| m.metre > 0.) {
        (vec3(hips.x, floor, hips.z), m.metre.recip())
    } else {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for v in m.faces.iter().flat_map(|f| f.vertices) {
            lo = lo.min(v);
            hi = hi.max(v);
        }
        if !lo.is_finite() || !hi.is_finite() { return Mat4::from_translation(position); }
        let mid = (lo + hi) * 0.5;
        (vec3(mid.x, lo.y, mid.z), 1.65 / (hi.y-lo.y).max(0.01))
    };
    let facing = Mat4::from_rotation_y(turn)*Mat4::from_scale(Vec3::splat(scale));
    let (base,standing)=if let Some(s)=r.support() {
        let hips=m.ground.map_or(origin+Vec3::Y*(0.89/scale),|g|g.0);
        let rotation=glam::Quat::from_rotation_y(turn-r.yaw)*s.rotation();
        let placed=Mat4::from_scale_rotation_translation(Vec3::splat(scale),rotation,s.pivot)
            *Mat4::from_translation(-hips);
        (placed,1.-smooth((s.time/0.15).min(1.)))
    } else if let Some((drop,seat_height))=r.seat_support() {
        let hips=m.ground.map_or(origin+Vec3::Y*(0.89/scale),|g| g.0);
        let height=(hips.y-origin.y)*scale;
        let at=r.centre()+Vec3::Y*(height+(seat_height-height)*drop);
        (Mat4::from_translation(at)*facing*Mat4::from_translation(-hips),1.-drop)
    } else {
        (Mat4::from_translation(position)*facing*Mat4::from_translation(-origin),1.)
    };
    if standing<=0. {return base;}
    // Measure rendered boot soles in world space. Keep the highest support
    // under either foot when straddling the rug, without cancelling jumps.
    let floor = (0..2).filter_map(|i| {
        let (heel,toe,_) = m.feet[i]?;
        let mut sample = heel.lerp(toe,0.46);
        sample.y = m.soles[i]?;
        let p = base.transform_point3(sample);
        Some(super::entry_level::surface(p.x,p.z)+0.018*walk::rug(p)-p.y)
    }).reduce(f32::max);
    let base_floor = super::entry_level::surface(position.x,position.z)+0.018*walk::rug(position);
    let floor = match floor {
        Some(dy) if m.dancing => {
            // Fade only the residual sole error, after choosing the supporting
            // foot. A hard cutoff used to add a second jump on takeoff.
            let weight = 1. - smooth(((base_floor - dy - 0.012) / 0.04).clamp(0., 1.));
            base_floor + (dy - base_floor).min(0.095)*weight
        }
        Some(dy) => {
            let error=dy-base_floor;
            base_floor+error*(1.-smooth(((error.abs()-0.068)/0.043).clamp(0.,1.)))
        }
        _ => base_floor,
    };
    Mat4::from_translation(Vec3::Y*(floor*standing))*base
}

pub(super) fn censor(p: &egui::Painter, rect: egui::Rect, m: &Model, matrix: Mat4) {
    if let Some(anchors) = m.censor {
        let sizes = m.censor_sizes.unwrap_or([[0.58,0.2],[0.54,0.24]]);
        for (anchor, [w,h]) in anchors.into_iter().zip(sizes) {
            let clip = matrix * anchor.extend(1.);
            if clip.w <= 0.035 { continue; }
            let at = rect.center() + egui::vec2(clip.x * rect.width(),-clip.y * rect.height()) * (0.5 / clip.w);
            let scale = matrix.row(1).truncate().length() * rect.height() / (2. * clip.w);
            scene::censor_bar(p, egui::Rect::from_center_size(at, egui::vec2(w,h)*scale));
        }
    }
}


#[derive(Default)]
pub(super) struct Renderer(Arc<Mutex<Pipeline>>);

// QA transport only; static texture sampling/storage and mip math remain RGBA8.
pub(super) enum AtlasPixels {
    Rgba(image::RgbaImage),
    Rgb(image::RgbImage,String),
}
// Normal transport is opt-in only for the same proven interactive/prewarm preview.
const ATLAS_NORMAL384_PINS:[&str;7]=[
    "bdb3de832a71faee460e279fe45a9821e6063d53d274c099f1a8f178832bf2ec",
    "46d3b5dd5392c1d2aa9870b4bb52df83ee8ec2c7bcf15cb9aae87d1ae974d8bb",
    "a7dcd879207e593ec20cc78d5c21bb0a2fe3c5f1197771d3f37b1a6455884d6e",
    "3e7cdb1a8a070b0edf69a05385187bd77d4eb55eb805ef84bdca9df87cad4ed0",
    "6323ff4a8093fea29db88122946c85e99d0a5392306dd16b0217e813079329b4",
    "9c1c079d29fff53894840d2bc137467cea5dc34c79cb5319279c1a6595cbc1bb",
    "10567cfaf5a1cb51afaad380765072743f74d9196c9cd5803959fa4585b2c7b2",
];
fn atlas_rgb8_normal384()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(all(feature="room-dev",target_os="windows"))
            || !static_warm382_enabled()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            || std::env::var_os("OPENANI_QA_ATLAS_RGB8").is_some()
            || std::env::var_os("OPENANI_QA_ATLAS_RGB8_INTERNAL").is_some()
            || std::env::var_os("OPENANI_PERF_STATIC_PREWARM382_POSTDOOR").is_some()
            || std::env::vars_os().any(|(k,_)|k.to_str().is_some_and(|n|n.starts_with("OPENANI_QA_") && n!="OPENANI_QA_AVATAR_REUSE271")){
            return 0;
        }
        let wanted=std::path::Path::new(r"X:\OfflineQA\Performance280-Lab\Room233").canonicalize().ok();
        let room=std::env::var_os("OPENANIMATES_ROOM_DIR").and_then(|p|std::path::PathBuf::from(p).canonicalize().ok());
        if wanted.is_none() || wanted!=room{return 0;}
        match std::env::var("OPENANI_PERF_ATLAS_RGB8_TRANSPORT384").as_deref(){Ok("control")=>1,Ok("on")=>2,_=>0}
    })
}
fn atlas_rgb8_mode()->u8{
    if cfg!(feature="room-dev") && cfg!(target_os="windows")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && !matches!(std::env::var("OPENANI_ROOM_TEXTURE_QUALITY").as_deref(),Ok("25"|"50")){
        match std::env::var("OPENANI_QA_ATLAS_RGB8").as_deref(){Ok("verify")=>2,Ok("on")=>1,_=>0}
    }else if atlas_rgb8_normal384()==2 && !matches!(std::env::var("OPENANI_ROOM_TEXTURE_QUALITY").as_deref(),Ok("25"|"50")){1}else{0}
}
// Decoding happens outside the GL context. A shader edit needs no mesh or image upload.
#[derive(Default)]
pub(super) struct Update {
    pub scene: Option<interior::Scene>,
    pub atlases: [Option<AtlasPixels>;7],
    pub shaders: Option<(String,String)>,
    startup356:Option<(Vec<(i32,i32,(i32,i32))>,KindMasks351)>,
}

impl Update {
    pub fn texture(bytes: &[u8]) -> Result<AtlasPixels,String> {
        let mode=atlas_rgb8_mode();
        if mode==0{return image::load_from_memory(bytes).map_err(|e|e.to_string()).map(|img|AtlasPixels::Rgba(img.into_rgba8()));}
        use sha2::{Digest,Sha256};
        let digest=format!("{:x}",Sha256::digest(bytes));
        let pinned=matches!(digest.as_str(),
            "bdb3de832a71faee460e279fe45a9821e6063d53d274c099f1a8f178832bf2ec"|
            "46d3b5dd5392c1d2aa9870b4bb52df83ee8ec2c7bcf15cb9aae87d1ae974d8bb"|
            "a7dcd879207e593ec20cc78d5c21bb0a2fe3c5f1197771d3f37b1a6455884d6e"|
            "3e7cdb1a8a070b0edf69a05385187bd77d4eb55eb805ef84bdca9df87cad4ed0"|
            "6323ff4a8093fea29db88122946c85e99d0a5392306dd16b0217e813079329b4"|
            "9c1c079d29fff53894840d2bc137467cea5dc34c79cb5319279c1a6595cbc1bb"|
            "10567cfaf5a1cb51afaad380765072743f74d9196c9cd5803959fa4585b2c7b2"
        );
        let decoded=image::load_from_memory(bytes).map_err(|e|e.to_string())?;
        if pinned {
            match decoded{image::DynamicImage::ImageRgb8(img)=>{
                if mode==2{
                    let reference=image::load_from_memory(bytes).map_err(|e|e.to_string())?.into_rgba8();
                    if reference.dimensions()!=img.dimensions() || !reference.as_raw().chunks_exact(4).zip(img.as_raw().chunks_exact(3))
                        .all(|(a,b)|a[..3]==b[..] && a[3]==255){return Err("ATLAS_RGB8 decoded RGBA mismatch".into());}
                    eprintln!("ATLAS_RGB8 decode sha={digest} pixels={} rgba_bytes={} rgb_bytes={} equal=true",img.width() as u64*img.height() as u64,reference.as_raw().len(),img.as_raw().len());
                }
                return Ok(AtlasPixels::Rgb(img,digest));
            }
            other=>if atlas_rgb8_normal384()==2{return Ok(AtlasPixels::Rgba(other.into_rgba8()));}
                else{return Err("ATLAS_RGB8 pinned source no longer decodes as RGB8".into());}
            }
        }
        Ok(AtlasPixels::Rgba(decoded.into_rgba8()))
    }

    #[cfg(feature="room-dev")]
    pub(super) fn prepare_startup356(&mut self){
        if let Some(scene)=self.scene.as_ref(){
            let begin=std::time::Instant::now();
            let spans=Mesh::plan_solid_spans(scene);
            let masks=masks351(scene,&spans);
            eprintln!("STARTUP356 cpu_scene_plan spans={} ms={:.3}",spans.len(),begin.elapsed().as_secs_f64()*1000.);
            self.startup356=Some((spans,masks));
        }
    }
    #[cfg(not(feature = "room-dev"))]
    fn embedded() -> Result<Self,String> {
        Ok(Self {
            scene: Some(interior::Scene::load(include_bytes!("assets/studio.glb"),include_bytes!("furniture.json"))?),
            atlases: [
                Some(Self::texture(include_bytes!("assets/studio.png"))?),
                Some(Self::texture(include_bytes!("assets/finishes.png"))?),
                Some(Self::texture(include_bytes!("assets/editions.png"))?),
                Some(Self::texture(include_bytes!("assets/kitchen.png"))?),
                Some(Self::texture(include_bytes!("assets/bedroom-rug.png"))?),
                Some(Self::texture(include_bytes!("assets/labels101.png"))?),
                Some(Self::texture(include_bytes!("assets/food107.png"))?),
            ],
            shaders: Some((include_str!("room.vert").into(),include_str!("room.frag").into())),
            startup356:None,
        })
    }
}

fn install377_passive_route()->bool{
    #[cfg(all(feature="room-dev",target_os="windows"))]
    {
        use std::{path::{Path,PathBuf},os::windows::fs::MetadataExt};
        if std::env::var("OPENANI_QA_ROUTE_PASSIVE360").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_ROUTE115").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_SMALL346").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_NO_ACTIVATE154").as_deref()!=Ok("1")
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
            || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
            || !std::env::args_os().any(|a|a=="--game-room"){return false;}
        let Some(lighting)=std::env::var("OPENANI_QA_ROUTE_HEAVY281").ok().filter(|s|matches!(s.as_str(),"day"|"night"))else{return false;};
        let real=|p:&Path,dir:bool|std::fs::symlink_metadata(p).ok()
            .is_some_and(|m|(if dir {m.is_dir()}else{m.is_file()}) && !m.file_type().is_symlink() && m.file_attributes()&0x400==0);
        let Some(exe)=std::env::current_exe().ok()else{return false;};
        let Some(slot)=exe.parent()else{return false;};
        let Some(run)=slot.parent()else{return false;};
        let Some(runs)=run.parent()else{return false;};
        if exe.file_name().is_none_or(|n|n!="OpenANImates-59.exe")
            || !real(&exe,false) || !real(slot,true) || !real(run,true) || !real(runs,true){return false;}
        let root=Path::new(r"X:\OfflineQA\RouteBenchmarkWork\runs");
        let Some(root_real)=std::fs::canonicalize(root).ok().filter(|_|real(root,true))else{return false;};
        if std::fs::canonicalize(runs).ok()!=Some(root_real){return false;}
        let Some(run_name)=run.file_name().and_then(|n|n.to_str())else{return false;};
        let prefix=format!("integrated359-{lighting}-");
        let Some(tag)=run_name.strip_prefix(&prefix)else{return false;};
        if tag.len()!=32 || !tag.bytes().all(|c|c.is_ascii_hexdigit()){return false;}
        let Some(slot_name)=slot.file_name().and_then(|n|n.to_str())else{return false;};
        let Some((pair,arm))=slot_name.split_once('-')else{return false;};
        if !matches!(pair,"0"|"1"|"2") || !matches!(arm,"a"|"b"){return false;}
        let expected_profile=slot.join("openanimates-profile.json");
        let expected_scene=slot.join("scene");
        let same=|env:&str,expected:&Path|std::env::var_os(env).map(PathBuf::from)
            .and_then(|p|std::fs::canonicalize(p).ok()).is_some_and(|p|std::fs::canonicalize(expected).ok()==Some(p));
        real(&expected_profile,false) && real(&expected_scene,true)
            && same("OPENANIMATES_PROFILE",&expected_profile)
            && same("OPENANIMATES_ROOM_DIR",&expected_scene)
            && same("OPENANI_VISUAL_QA_OUT",slot)
    }
    #[cfg(not(all(feature="room-dev",target_os="windows")))]
    {false}
}
struct InstallTrace377 { stage:&'static str, slot:Option<usize>, started:Option<std::time::Instant> }
impl InstallTrace377 {
    fn begin(stage:&'static str,slot:Option<usize>)->Self {
        static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let on=*ON.get_or_init(||std::env::var("OPENANI_QA_INSTALL377").as_deref()==Ok("1") && install377_passive_route());
        Self{stage,slot,started:on.then(std::time::Instant::now)}
    }
}
impl Drop for InstallTrace377 {
    fn drop(&mut self) {
        if let Some(start)=self.started{
            eprintln!("INSTALL377 stage={} slot={:?} wall_us={}",self.stage,self.slot,start.elapsed().as_micros());
        }
    }
}
#[derive(Default)]
struct UniformCache(std::cell::RefCell<std::collections::HashMap<&'static str,Option<glow::UniformLocation>>>,std::cell::Cell<u8>,std::cell::Cell<bool>);
fn stagger_first_use360_on()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||startup_observe358()
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STAGGER_FIRST_USE360").as_deref()==Ok("1"))
}
fn first_use360_on()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||startup_observe358() && (stagger_first_use360_on() || static_warm382_enabled() || std::env::var("OPENANI_PERF_FIRST_USE360").as_deref()==Ok("1")))
}
fn begin_first360(kind:&str,key:(i32,i32),program:glow::Program)->std::time::Instant{
    eprintln!("FIRSTUSE360 begin op={kind} key={key:?} program={program:?}");
    std::time::Instant::now()
}
fn end_first360(start:std::time::Instant,kind:&str,key:(i32,i32),program:glow::Program){
    eprintln!("FIRSTUSE360 end op={kind} key={key:?} program={program:?} wall_ms={:.3}",start.elapsed().as_secs_f64()*1000.);
}
impl UniformCache {
    unsafe fn get(&self,gl:&glow::Context,program:glow::Program,key:&'static str)->Option<glow::UniformLocation>{
        if self.2.get(){return self.0.borrow().get(key).cloned().flatten();}
        #[cfg(feature="room-dev")]
        {
            static LEGACY:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
            if *LEGACY.get_or_init(||std::env::var_os("OPENANI_QA_PERF_LEGACY_UNIFORMS").is_some()){
                return gl.get_uniform_location(program,key);
            }
        }
        if let Some(value)=self.0.borrow().get(key){return value.clone();}
        let value=gl.get_uniform_location(program,key);
        self.0.borrow_mut().insert(key,value.clone());
        value
    }
    fn clear(&self){self.0.borrow_mut().clear();self.1.set(0);self.2.set(false);}
}

#[derive(Default)]
struct Pipeline {
    photo152: Option<glow::Texture>,
    height152: Option<glow::Texture>,
    uniforms:UniformCache,
    #[cfg(not(feature = "room-dev"))]
    initialized: bool,
    program: Option<glow::Program>,
    depth_only: Option<glow::UniformLocation>,
    slice_pair269: bool,
    wardrobe_pair273: bool,
    mesh: Option<Mesh>,
    atlases: [Option<glow::Texture>;7],
    applied_anisotropy: Option<u16>,
    scaling: scaled::Cache,
    performance: perf::Probe,
    #[cfg(all(target_os="windows",feature="room-dev"))]
    manual_perf508:manual_perf508::Probe,
    gpu_phase277:phase277::Probe,
    #[cfg(all(target_os="windows",feature="room-dev"))]
    bath577:bath577::Probe,
    exact_view276: u8,
    shadows: shadows::Cache,
    exact_shadow269: bool,
    static_diag280: Option<static_diag280::Mode>,
    kitchen_assembly281: Option<bool>,
    night282:Option<Night282>,
    kitchen_main_qa:Vec<KitchenMainQa>,
    room_link362:u64,
    mirror364:Option<glow::Program>,
    mirror_uniforms364:UniformCache,
    uniform_depth367_source_ok:bool,
    shadow_rect372_source_ok:bool,
    depth_family374_link:Option<DepthFamily374Link>,
    light_support369_linked:u8,
    async357:Option<Async357>,
    first_complete357:bool,
    callback_trace360:u8,
    stagger_cursor360:usize,
    stagger_after_publish360:bool,
    // Startup observation only; reset after successful resource install.
    startup_generation358:u64,
    first_world358:bool,
    world_submitted358:bool,
    startup_used358:std::collections::HashSet<(i32,i32)>,
    static_warm382:StaticWarm382,
    night_last282:Option<bool>,
    bath_mirror:bath_mirror::Mirror,
    liquid_cut127: super::liquid_cap127::CutCache127,
    liquid_gpu127: Option<LiquidGpu127>,
    liquid_uniform_id127: Option<i32>,
    exact_samplers269: bool,
    base_samplers269: bool,
    monitors: [Option<(glow::Texture, std::sync::Weak<Vec<u8>>, [usize;2])>;4],
}

// Linked-program-local values; no FBO, pose, geometry or textures are copied.
// The first three entries also serve as fallback for mixed-material triangles.
const SOLID_KEYS:&[(i32,i32)]=&[
    (0,-1),(75,-1),(89,-1),(0,51),(0,47),(0,14),(0,1),(0,46),(0,12),(75,48),(89,1),(0,53),(86,-1),(86,2),(86,49),(86,46),(86,5),(0,3),(88,-1),(92,-1),(93,-1),(94,-1),(95,-1),(72,-1),(89,1001),(89,2001),(0,2012),(24,29),(25,29),(2,-1),(2,48),(2,13),(0,49),(0,57),(0,5),(0,2),(9999,-1),(82,3),(70,-1),(71,-1),(86,-2),(168,-1),BATH_ASSEMBLY57_KEY,STAGE355_KEY,BATH_LATE359_KEY,DESK_SCREEN363_KEY,SEAT_ROOM363_KEY,HALL_ZONE361_KEY,BATH_ZONE364_KEY,LATE_STOCK367_KEY,LATE_GENERIC367_KEY,GENERIC_NK373_KEY,BATH425_KEY,SOFA432_KEY,LIVING435_KEY,
];
const BATH_ASSEMBLY57_KEY:(i32,i32)=(0,-57);
const BATH_LATE359_KEY:(i32,i32)=(0,-359);
const STAGE355_KEY:(i32,i32)=(74,-1);
const STAGE355_LO:i32=4_272_297;
const STAGE355_HI:i32=4_372_785;
const BATH_ZONE364_KEY:(i32,i32)=(9995,-364);
const BATH_ZONE364_RANGES:[(i32,i32,i32);4]=[(7767783,7770087,183),(7770087,7837623,154),(7837623,7893015,151),(7893015,7944387,152)];
const HALL_ZONE361_KEY:(i32,i32)=(9998,-361);
const HALL_ZONE361_RANGES:[(i32,i32,i32);4]=[
    (1_579_413,1_617_717,84),
    (1_617_717,1_656_021,85),
    (1_656_021,1_801_023,87),
    (2_123_823,2_252_343,82),
];
const DESK_SCREEN363_KEY:(i32,i32)=(9997,-363);
const SEAT_ROOM363_KEY:(i32,i32)=(9996,-363);
const DESK_SCREEN363_RANGES:[(i32,i32,i32,i32);2]=[(1529364,1529370,240,7),(1530546,1530552,241,8)];
const SEAT_ROOM363_RANGES:[(i32,i32,i32,i32);2]=[(3581865,3597489,2,48),(3611697,3616449,2,48)];

// Private source-level A/B. Reject nonfinite data, integral-part aliases,
// unknown raw finish packing, water, and all ambiguous/mixed triangle domains.
const H425_VERT:&[(&str,&str)]=&[
(r####"uniform vec3 toiletFlow258;
"####,r####""####),
(r####"uniform float bathPlug258;
uniform mat4 bathDoseSea258,bathDoseYuzu258;
uniform vec4 bathAdditive258;
uniform vec4 bathFoamHand258;
"####,r####""####),
(r####"uniform vec4 bathHit258;
uniform vec4 bathGlass258;
"####,r####""####),
(r####"float bathShower202Landing(vec2 p);
float bathPressure258(){
    return smoothstep(.44,1.,bathWater49.y);
}
vec2 bathSpoutSpot258(){
    vec2 reach=mix(vec2(-.027,.027),vec2(-.070,.067),bathPressure258());
    reach*=mix(1.,.46,smoothstep(.03,.86,water.x));
    return bathShower202Footprint(vec2(6.221,5.22)+reach);
}
"####,r####""####),
(r####"    return bathShower202Footprint(nozzle.xz+jet.xz*reach*mix(.73,1.18,bathPressure258())+vec2(.012,.027));
"####,r####"    return bathShower202Footprint(nozzle.xz+jet.xz*reach+vec2(0.,.040));
"####),
(r####"        vec2 hit=bathSpoutSpot258();
"####,r####"        vec2 hit=vec2(6.221,5.22)+mix(vec2(-.053,.055),vec2(-.01,.009),smoothstep(.04,.24,water.x));
"####),
(r####"        if(hand){if(bathHit258.w<1.5)wave+=bathRing49(p-(bathHit258.w>.5?bathHit258.xz:bathHandSpot49()),.00395*power,16.3,72.,5.25);}
"####,r####"        if(hand)wave+=bathRing49(p-bathHandSpot49(),.00395*power,16.3,72.,5.25);
"####),
(r####"    // Exact authored bottle, cap, and label locations; no neighbouring jar moves.
    if(part==0 && bindingIds.y>.10){
        bool sea=abs(bindingIds.y-.125)<.002;
        bool yuzu=abs(bindingIds.y-.25)<.002;
        if(sea || yuzu){
            mat4 d=sea?bathDoseSea258:bathDoseYuzu258;
            p=(d*vec4(point,1.)).xyz;
            N=mat3(d)*normal;
        }
    }
    // The authored Bath has a separate raised cap and centre stud. The
    // stationary flange and black socket are deliberately outside this mask.
    if(part==0 && kind==2 && point.y>.1179 && point.y<.1251){
        float r=length(point.xz-vec2(6.052,5.289));
        if(r<.02612 && (r>.001 || point.y>.1187)) p.y+=.012*bathPlug258;
    }
"####,r####""####),
(r####"        }else if(uv0.y>=235.999 && uv0.y<236.101 && point.y>.312 && point.y<.314){
"####,r####"        }else if(abs(uv0.y-236.)<.01 && point.y>.312 && point.y<.314){
"####),
(r####"            float rfrac=clamp((uv0.y-236.)*10.,0.,1.);
            float t=roomTime;
            float interior=max(0.,1.-rfrac*rfrac);
            float smallPhase=dot(p.xz-center,vec2(94.,33.))-t*2.2;
            float swirl=length(p.xz-center)*115.+atan(p.z-center.y,p.x-center.x+.00001)*1.8+t*15.;
            float wave=.000075*sin(smallPhase)+.00145*toiletFlow258.y*sin(swirl)*interior;
            p.y=mix(.268,.313,level)+wave*interior;
            uv.x=rfrac;
"####,r####"            float t=roomTime*8.0;
            float gate=(1.-smoothstep(.045,.078,length(p.xz-center)))*toilet202.w;
            float wave=sin(length(p.xz-center)*171.-t)*gate*.0016;
            p.y=mix(.268,.313,level)+wave;
            uv.x=level;
"####),
(r####"            float soakedHem258=clamp(towelLaundry225.x,0.,1.)*loose*loose;
"####,r####""####),
(r####"            p.y-=.0048*towelLaundry225.y*soakedHem258;
"####,r####""####),
(r####"        vec2 handLanding=bathHandSpot49();
        float pressure258=bathPressure258();
"####,r####"        vec2 handLanding=bathShower202Footprint(head205.xz+stream205.xz*nozzleTravel+vec2(0.,.040));
"####),
(r####"            if(handShower && bathHit258.w>2.5){
                gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
            }
"####,r####""####),
(r####"            vec2 home=bathShower202Footprint(handShower ? (bathHit258.w>.5?bathHit258.xz:handLanding)+handRing*mix(1.26,1.51,pressure258) : origin+spread*mix(1.12,1.50,pressure258)+vec2(.016,-.012)*(1.-pressure258));
"####,r####"            vec2 home=bathShower202Footprint(handShower ? handLanding+handRing*1.70 : origin+spread*1.32);
"####),
(r####"            float launch=(handShower && bathHit258.w>1.5 && bathHit258.w<2.5)?max(bathHit258.y,bathShower202Landing(home)):bathShower202Landing(home);
"####,r####"            float launch=bathShower202Landing(home);
"####),
(r####"            float fringe=length(spread)/.136;
            vec2 gust=.0060*vec2(sin(point.x*81.+point.z*29.+roomTime*.63),cos(point.z*59.-point.x*19.-roomTime*.67));
            p.xz=origin+spread*(1.+mix(.12,.50,pressure258)*s*s)+vec2(.016,-.012)*(1.-pressure258)*s*s
                 +gust*(.40+.60*min(fringe,1.))*s*s;
"####,r####"            p.xz=origin+spread*(1.+.32*s)+.0013*s*s*vec2(sin(roomTime*4.1+point.x*187.+s*8.),cos(roomTime*3.7+point.z*179.+s*9.));
"####),
(r####"                p.xz=mix(start,handLanding+handRing*mix(1.26,1.51,pressure258),s*(1.30-.30*s));
"####,r####"                p.xz=mix(start,handLanding+handRing*1.70,s*(1.23-.23*s));
"####),
(r####"                if(bathHit258.w>.5){
                    vec3 impact258=bathHit258.xyz;
                    vec3 drift=nozzle205-head205;
                    drift*=1.+.18*s;
                    if(bathHit258.w>2.5&&bathHit258.w<3.5) {
                        drift.x=0.;
                        impact258.x+=.002;
                    }
                    if(bathHit258.w<1.5) drift.y=0.;
                    p=mix(nozzle205,impact258+drift,s);
                    float speed=1.44+.64*clamp((bathWater49.y-.44)/.56,0.,1.);
                    float hitTime=clamp(dot(impact258-head205,vec3(stream205.x,0.,stream205.z))
                             /max(.001,speed*dot(stream205.xz,stream205.xz)),.01,.85);
                    p.y+=4.905*hitTime*hitTime*s*(1.-s);
                }
"####,r####""####),
(r####"        float weightedHem258=bathWarmer222.y*edge222*edge222;
        p.y-=.0036*weightedHem258;
        p.z-=.0013*weightedHem258;
"####,r####""####),
(r####"            // Uneven internal pleats; untouched 11% grip edge and top hooks.
            float inner258=smoothstep(.11,.25,u)*(1.-smoothstep(.83,.97,u));
"####,r####""####),
(r####"            a+=.16*inner258*v*(sin(19.*u+1.13)+.34*sin(43.*u-.37));
"####,r####""####),
(r####"            p.y-=.0022*inner258*hem49*(.55+.45*sin(32.*u+2.3));
"####,r####""####),
(r####"            vec2 target=bathSpoutSpot258();
            vec2 footprint=mix(outlet,target,a*a);
            // Gravity accelerates the continuous core, reducing its section.
            float impact=bathShower202Landing(target);
            p.y=mix(.7444,impact-.001,a);
            float feed=tubFilling?1.:mix(.47,1.12,bathPressure258())*mix(.24,1.,bathWater49.z);
            float neck=mix(1.,.58,smoothstep(.04,.95,a));
            p.xz=footprint+(p.xz-outlet)*neck*feed;
            p.x+=.00052*sin(23.*t-10.*a)*a;
"####,r####"            vec2 footprint=outlet+mix(vec2(-.053,.055),vec2(-.01,.009),smoothstep(.04,.24,level))*a*a;
            float impact=tubWave(footprint,pouring).x;
            p.y=mix(.7444,h+impact-.001,a);
            float flow203=tubFilling?1.:mix(.43,1.15,bathWater49.y)*mix(.37,1.,bathWater49.z);
            p.xz=footprint+(p.xz-outlet)*mix(.98,1.12,a)*flow203;
            p.x+=.0017*sin(28.*t-10.*a)*a;
"####),
(r####"                if(bathAdditive258.w>1.5){
                    float age=bathAdditive258.z;
                    vec2 dose=p.xz-bathAdditive258.xy;
                    float radius=length(dose/vec2(.83,1.35));
                    float m=smoothstep(.0,.65,age)*(1.-smoothstep(6.,10.,age))
                        *(1.-smoothstep(.038+.010*age,.151+.019*age,radius));
                    p.y+=.033*m;
                }
                if(bathFoamHand258.w>.5){
                    vec2 stroke=p.xz-bathFoamHand258.xy;
                    vec2 tip=vec2(.087,.018)*smoothstep(0.,.23,bathFoamHand258.z);
                    float at=clamp(dot(stroke,tip)/max(dot(tip,tip),.00001),0.,1.);
                    float d=length(stroke-tip*at);
                    float fresh=1.-smoothstep(.18,.94,bathFoamHand258.z);
                    p.y-=.037*fresh*(1.-smoothstep(.023,.061,d));
                }
"####,r####""####),
];
const H425_FRAG:&[(&str,&str)]=&[
(r####"uniform vec4 bathFoamHand258;
uniform vec4 bathAdditive258;
"####,r####""####),
(r####"uniform vec4 bathHit258;
"####,r####""####),
(r####"uniform vec3 toiletFlow258;
"####,r####""####),
(r####"    float side=smoothstep(.76,.965,radius);
    float wall=exp2(-82.*abs(radius-.958))*smoothstep(.68,.92,radius);
    float farDepth=side*smoothstep(-.15,.76,st.y)*smoothstep(.04,.30,water.x);
"####,r####"    float wall=smoothstep(.884,.969,radius);
"####),
(r####"    float lamp=zones.w*(.72*smoothstep(.928,.984,shine)+.28*smoothstep(.976,.998,shine));
"####,r####"    float lamp=zones.w*(.42*smoothstep(.957,.969,shine)+.58*smoothstep(.988,.994,shine));
"####),
(r####"    tintWater=mix(tintWater,vec3(.67,.84,.973),clamp(fresnel+.11*smoothstep(.11,.18,band),0.,1.));
    tintWater*=mix(vec3(1.),vec3(.74,.88,.91),.49*farDepth);
    float foamEdge=.64*wall+streak*.22+crest*.57;
    if(bathAdditive258.w>.5 && bathAdditive258.w<1.5){
        float t=bathAdditive258.z;
        vec2 drift=world.xz-bathAdditive258.xy+vec2(.018*t,-.021*t);
        float r=length(drift/vec2(1.,1.38));
        float fade=1.-smoothstep(.85,3.15,t);
        float plume=fade*(1.-smoothstep(.022+.027*t,.065+.095*t,r));
        vec2 cells=fract(drift*240.+vec2(.0,.82*t))-.5;
        float grain=1.-smoothstep(.048,.17+min(.28,length(fwidth(drift))*125.),length(cells));
        tintWater=mix(tintWater,vec3(.751,.877,.861),.43*plume);
        foamEdge+=.66*grain*plume*(1.-smoothstep(.25,1.25,t));
    }
"####,r####"    tintWater=mix(tintWater,vec3(.67,.84,.973),fresnel+.13*smoothstep(.11,.18,band));
    float foamEdge=.79*wall+streak*.32+crest*.69;
"####),
(r####"    }
    if(bathHit258.w>.5 && bathHit258.w<1.5){
        float hole=1.-smoothstep(.026,.118,length(world.xz-bathHit258.xz));
        foamEdge*=1.-.66*hole*bathWater49.z*bathWater49.y;
"####,r####""####),
(r####"uniform vec4 bathHands258;

// Radial sections measured from the inner porcelain triangles of RoomFinal.
const float wcHeight258[8]=float[8](0.2680, 0.2900, 0.3130, 0.3330, 0.3520, 0.3740, 0.3950, 0.4120);
const float wcRadius258[256]=float[256](0.070254, 0.071437, 0.074778, 0.080165, 0.087034, 0.094248, 0.099506, 0.101318, 0.101074, 0.101309, 0.099489, 0.094229, 0.087018, 0.080159, 0.074771, 0.071436, 0.070254, 0.071425, 0.074683, 0.079966, 0.086701, 0.093720, 0.098810, 0.100524, 0.100259, 0.100515, 0.098793, 0.093700, 0.086685, 0.079955, 0.074676, 0.071425, 0.088844, 0.090647, 0.095620, 0.103751, 0.114606, 0.126770, 0.136725, 0.140927, 0.141000, 0.140927, 0.136725, 0.126770, 0.114606, 0.103751, 0.095620, 0.090647, 0.088844, 0.089896, 0.093358, 0.098978, 0.105999, 0.113225, 0.118174, 0.119500, 0.119000, 0.119500, 0.118174, 0.113225, 0.105999, 0.098978, 0.093358, 0.089896, 0.104687, 0.106860, 0.112763, 0.122406, 0.135098, 0.149149, 0.160460, 0.164997, 0.165015, 0.165036, 0.160482, 0.149236, 0.135169, 0.122420, 0.112781, 0.106864, 0.104683, 0.105806, 0.109521, 0.115615, 0.123139, 0.130525, 0.135282, 0.136319, 0.135574, 0.136322, 0.135309, 0.130573, 0.123223, 0.115655, 0.109560, 0.105812, 0.118459, 0.120961, 0.127687, 0.138642, 0.152970, 0.168670, 0.181099, 0.185955, 0.185897, 0.185985, 0.181119, 0.168738, 0.153022, 0.138653, 0.127701, 0.120965, 0.118455, 0.119641, 0.123591, 0.130084, 0.138044, 0.145543, 0.150138, 0.150906, 0.149985, 0.150908, 0.150188, 0.145609, 0.138105, 0.130132, 0.123622, 0.119643, 0.131543, 0.134358, 0.141864, 0.154067, 0.169950, 0.187215, 0.200708, 0.205865, 0.205735, 0.205872, 0.200723, 0.187231, 0.169962, 0.154075, 0.141867, 0.134359, 0.131542, 0.132749, 0.136956, 0.143830, 0.152223, 0.159810, 0.164250, 0.164733, 0.163677, 0.164737, 0.164262, 0.159826, 0.152238, 0.143841, 0.136964, 0.132752, 0.141021, 0.144000, 0.152001, 0.164988, 0.182001, 0.200540, 0.215100, 0.220742, 0.220615, 0.220714, 0.215091, 0.200476, 0.181952, 0.164980, 0.151990, 0.143998, 0.141024, 0.142436, 0.147166, 0.154890, 0.164337, 0.173178, 0.178533, 0.179361, 0.178257, 0.179360, 0.178500, 0.173119, 0.164300, 0.154844, 0.147136, 0.142434, 0.148042, 0.151101, 0.159418, 0.172924, 0.190725, 0.210265, 0.225841, 0.231980, 0.231923, 0.231977, 0.225834, 0.210258, 0.190720, 0.172920, 0.159417, 0.151101, 0.148043, 0.149656, 0.154983, 0.163630, 0.174299, 0.184707, 0.191372, 0.192784, 0.191718, 0.192782, 0.191367, 0.184700, 0.174292, 0.163625, 0.154979, 0.149655, 0.161114, 0.164283, 0.173059, 0.187047, 0.205497, 0.225284, 0.240662, 0.246459, 0.246000, 0.246461, 0.240665, 0.225287, 0.205500, 0.187049, 0.173060, 0.164284, 0.161114, 0.163108, 0.169488, 0.179580, 0.191960, 0.204379, 0.212482, 0.214340, 0.213294, 0.214341, 0.212483, 0.204380, 0.191963, 0.179580, 0.169490, 0.163109);
float wcRim258(float y,float a){
    float u=fract(a*.159154943+1.)*32.;
    int i=int(floor(u));int j=(i+1)%32;
    int k=0;
    for(int z=1;z<7;++z) if(y>=wcHeight258[z]) k=z;
    float w=clamp((y-wcHeight258[k])/(wcHeight258[k+1]-wcHeight258[k]),0.,1.);
    return mix(mix(wcRadius258[k*32+i],wcRadius258[k*32+j],fract(u)),
               mix(wcRadius258[(k+1)*32+i],wcRadius258[(k+1)*32+j],fract(u)),w);
}

"####,r####""####),
(r####"        float radius=length(d);
        float rfrac=clamp(uv.x,0.,1.);
        float az=atan(d.y,d.x+1.e-6);
        float current=toiletFlow258.y;
        float pulses=radius*112.+1.8*az+roomTime*14.;
        float weak=dot(d,vec2(94.,33.))-roomTime*2.2;
        vec2 slope=vec2(.007,.0025)*cos(weak)
            +current*.105*cos(pulses)*d/max(radius,.018)*(1.-rfrac);
        vec3 surf=normalize(vec3(-slope.x,1.,-slope.y));
        vec3 refView=refract(-view,surf,1./1.333);
        float level=clamp(toilet202.z,0.,1.);
        float depth=(.017+.044*level)*(1.-.77*pow(rfrac,2.6));
        // Optical projection through that water column onto the same ivory porcelain;
        // only the narrow trap throat absorbs appreciable light, never a large dark blob.
        vec2 bottom=d+refView.xz*depth/max(-refView.y,.47);
        float drain=length((bottom-vec2(.001,-.017))/vec2(.021,.027));
        float throat=1.-smoothstep(.48,1.10,drain);
        float slopeLight=clamp(.79+.18*rfrac+dot(bottom,vec2(.43,-.38)),.71,1.);
        vec3 ceramic=vec3(.74,.753,.774)*slopeLight;
        vec3 soaked=mix(ceramic,vec3(.58,.623,.664),depth*1.03);
        soaked*=1.-.33*throat;
        float fres= .0204+.9796*pow(1.-clamp(dot(surf,view),0.,1.),5.);
        vec3 lightDir=normalize(vec3(5.218,2.69,5.84)-world);
        float glossy=pow(max(dot(surf,normalize(view+lightDir)),0.),91.);
        float meniscus=smoothstep(.917,.985,rfrac)*(1.-.23*smoothstep(.998,1.,rfrac));
        float travelling=pow(.5+.5*cos(pulses),5.)*current*(.25+.75*rfrac);
        float light=.17+.20*day+.33*ceiling;
        vec3 roomReflection=mix(vec3(.44,.49,.56),vec3(.86,.87,.81),clamp(.6*day+.45*ceiling,0.,1.));
        vec3 field=mix(soaked,roomReflection,min(.72,fres))*light;
        field+=vec3(.80,.89,.97)*(glossy*(.037*day+.125*ceiling)
            +meniscus*(.016+.026*ceiling)+travelling*(.019+.051*ceiling));
        result=vec4(clamp(field,0.,1.),1.);return;
"####,r####"        float r=length(d);
        float a=atan(d.y,d.x);
        float agitation=toilet202.w;
        float tide=roomTime*8.0;
        float ripple=.5+.5*sin(161.*r-2.8*a-tide);
        float interference=.5+.5*sin(125.*r+4.4*a-tide*.83);
        float glints=agitation*pow(ripple*interference,3.)*.32;
        float fresnel=pow(1.-clamp(abs(dot(n,view)),0.,1.),4.5);
        float lit=clamp(.12+.34*day+.48*ceiling+.16*roomPower(world),.1,1.);
        vec3 deep=mix(vec3(.15,.24,.29),vec3(.36,.53,.57),smoothstep(.010,.115,r));
        vec3 field=deep+vec3(.23,.27,.27)*fresnel+vec3(.74,.87,.87)*glints;
        result=vec4(clamp(field*lit,0.,1.),1.);return;
"####),
(r####"        spray*=mix(vec3(.91,.97,1.06),vec3(1.035,.982,.925),bathGlass258.w);
"####,r####"        spray*=mix(vec3(.87,.96,1.08),vec3(1.08,.972,.87),bathMixer203.z);
"####),
(r####"        float pressure258=smoothstep(.44,1.,bathWater49.y);
        float gauge=mix(.53,1.12,pressure258)*(hand49?1.26:.83);
"####,r####"        float gauge=mix(.68,1.18,bathWater49.y)*(hand49?1.19:.77);
"####),
(r####"            // Separate moving clusters. The low-pass integral restores
            // mass at player distance without turning them into white rods.
            float breakup=smoothstep(hand49?.50:.24,hand49?.95:.77,s);
            float group=.5+.5*cos(tau*phase)*filter;
            float coarse=.5+.5*cos(tau*(phase*.41+seed*3.))*filter;
            float beads=mix(.20,1.,smoothstep(.25,.70,group))*(.64+.36*coarse);
            float density=mix(smoothstep(.08,.72,seed),1.,pressure258);
            float shimmer=mix(.86,beads,breakup*(hand49?.63:.98));
            shimmer*=mix(.72,1.10,smoothstep(.08,.94,seed))*mix(.48,1.,density);
"####,r####"            float breakup=smoothstep(.26,.78,s);
            float beads=.58+.42*cos(tau*phase)*filter;
            float shimmer=mix(.90,beads,breakup*(hand49?.53:.94));
            shimmer*=mix(.72,1.14,smoothstep(.08,.94,seed));
"####),
(r####"            color*=.98+.045*waves49+.075*smoothstep(.56,.99,fall49);
"####,r####"            color*=.87+.17*waves49+.09*smoothstep(.44,.98,fall49);
"####),
(r####"        if(bathAdditive258.w>1.5){
            float t=bathAdditive258.z;
            vec2 offset=world.xz-bathAdditive258.xy;
            float r=length(offset/vec2(.83,1.35))+.017*sin(offset.y*38.);
            float foamDose=smoothstep(.0,.65,t)*(1.-smoothstep(6.,10.,t))
                *(1.-smoothstep(.065+.011*t,.143+.020*t,r));
            color=mix(color,vec3(1.07,1.019,.905),.60*foamDose*(.73+.27*band));
            film+=vec2(0.03,.21)*foamDose;
        }
        if(bathFoamHand258.w>.5){
            vec2 stroke=world.xz-bathFoamHand258.xy;
            vec2 tip=vec2(.087,.018)*smoothstep(0.,.23,bathFoamHand258.z);
            float at=clamp(dot(stroke,tip)/max(dot(tip,tip),.00001),0.,1.);
            float r=length(stroke-tip*at);
            float fresh=1.-smoothstep(.18,.94,bathFoamHand258.z);
            color=mix(color,vec3(.479,.699,.752),.58*fresh*(1.-smoothstep(.018,.051,r)));
            film*=1.-.52*fresh*(1.-smoothstep(.022,.055,r));
        }
"####,r####""####),
(r####"        color*=1.-.25*bathWarmer222.y*pile222;
"####,r####"        color*=1.-.18*bathWarmer222.y*pile222;
"####),
(r####"    float end258=min(distance(localPoint,vec3(4.353,.758,6.800)),distance(localPoint,vec3(4.353,1.416,6.800)));
    if(assembly==0 && kind==2 && end258<.029){
        float side222=1.-smoothstep(.015,.029,end258);
"####,r####"    if(assembly==0 && kind==2 && distance(localPoint,vec3(4.353,.758,6.800))<.029){
        float side222=1.-smoothstep(.015,.029,distance(localPoint,vec3(4.353,.758,6.800)));
"####),
(r####"    if(assembly==169){
        float lower258=1.-smoothstep(6.065,6.182,localPoint.z);
        float wet258=towelLaundry225.x*(.10+.16*lower258*towelLaundry225.y);
        color*=1.-wet258;
    }
"####,r####"    if(assembly==169) color*=1.-.17*towelLaundry225.x;
"####),
(r####"    // Attached to the original reach-palm mesh in original vertex coordinates.
    // No new blend layer; preserve stock alpha, fingers, nails and silhouettes.
    if((assembly==21 || assembly==23) && (bathHands258.x+bathHands258.y+bathHands258.z)>.005 &&
       world.x>4.06 && world.x<5.50 && world.z>5.45 && world.z<6.87){
        float foam=assembly==21?bathHands258.x:bathHands258.y;
        vec2 palm=vec2(localPoint.x,localPoint.z);
        float spread=max(foam,bathHands258.z);
        float clothEdge=1.-smoothstep(.052,.079,abs(palm.x));
        if(spread>.01 && clothEdge>.001){
            vec2 grid=palm*230.+vec2(6.53,1.79);
            vec2 cell=floor(grid);
            float seed=fract(sin(dot(cell,vec2(27.17,57.91)))*13857.413);
            vec2 c=vec2(.30+.39*seed,.32+.38*fract(seed*7.79));
            vec2 q=(fract(grid)-c)*vec2(1.,1.17);
            float rad=.13+.19*seed;
            float d=length(q);
            float edge=max(.028,max(fwidth(d),.02));
            float bubble=1.-smoothstep(rad-edge,rad+edge,d);
            float body=.27+.21*smoothstep(-.70,.64,sin(palm.x*74.+palm.y*93.)*cos(palm.y*125.));
            float coat=foam*clothEdge*(body+.41*bubble);
            color=mix(color,vec3(.77,.87,.84),clamp(coat,0.,.66));
            float drop=1.-smoothstep(rad*.65-edge,rad*.65+edge,length(q+vec2(-.058,.041)));
            float dryScatter=smoothstep(.74,.84,seed);
            float wet=bathHands258.z*clothEdge*(1.-foam*.81);
            coating+=wet*(.080+.29*drop*dryScatter);
            color=mix(color,color*.95+vec3(.07,.11,.12),wet*drop*dryScatter*.56);
        }
    }
"####,r####""####),
(r####"    // This only tints the actual inward-facing porcelain, not the outer WC or the seat.
    if(toiletFlow258.x>.001 && assembly==0 && kind==49 && world.y>.269 && world.y<.411
       && world.x>4.97 && world.x<5.326 && world.z>4.845 && world.z<5.341){
        vec2 d=world.xz-vec2(5.148,5.091);
        float r=length(d), angle=atan(d.y,d.x+1.e-6);
        float wall=wcRim258(world.y,angle);
        bool inward=dot(n.xz,d)<-.13*r;
        if(inward && abs(r-wall)<.0068 && world.y>mix(.268,.313,toilet202.z)-.001){
            float arc=angle*.159154943;
            float h=clamp((.412-world.y)/.146,0.,1.);
            float bent=arc+(0.023+toiletFlow258.y*.046)*h*h;
            float band=abs(fract(bent*21.+.18)-.5);
            float stripe=1.-smoothstep(.053,.15,band);
            float adv=fract(h*2.65-roomTime*(2.3+toiletFlow258.x*2.4)+.25);
            float runner=.26+.74*smoothstep(.18,.82,adv);
            float masking=smoothstep(.002,.031,.411-world.y)*(1.-smoothstep(.71,1.,h));
            float wt=toiletFlow258.x*stripe*runner*masking;
            vec3 reflected=painted*vec3(.86,.94,.97)+vec3(.12,.126,.124)*(.36+.64*ceiling);
            painted=mix(painted,reflected,wt*.64);
        }
    }
"####,r####""####),
];
fn rewrite425(stage:&str,s:&str,pairs:&[(&str,&str)])->Option<String>{
    use sha2::{Digest,Sha256};
    let mut s=s.replace("\r\n","\n");
    for (i,&(a,b)) in pairs.iter().enumerate(){
        let n=s.matches(a).count();
        if n!=1{
            eprintln!("BATH425B reject stage={stage} run={i} expected=1 actual={n} first_line={:?} old_sha={:x}",a.lines().next(),Sha256::digest(a.as_bytes()));return None;
        }
        s=s.replacen(a,b,1);
    }
    eprintln!("BATH425B rewrite stage={stage} runs={} final_sha={:x}",pairs.len(),Sha256::digest(s.as_bytes()));
    Some(s)
}
#[cfg(all(target_os="windows",feature="room-dev"))]
unsafe fn radical504_warm_pair(gl:&glow::Context,v:&str,f:&str)->Result<(),String>{
    // All three substituted specialist routes must already have their exact
    // native linked binary AND coverage-depth binary in this immutable
    // ordinary proof cache. No source compilation or cache writes here.
    if !ordinary478_guard::radical501_proof_allowed()||!ordinary478_guard::warm_requested(){return Err("not validated warm combined proof".into());}
    if gl.get_error()!=glow::NO_ERROR{return Err("preexisting GL error".into());}
    let profile=ordinary478_guard::profile_pin_sha().ok_or("missing immutable profile pin")?;
    let generic=format!("// EARLY304\nlayout(early_fragment_tests) in;\n{}",compact347(f,false));
    let sofa_v=v.replacen("int part=int(bindingIds.y+0.5);","int part=75;",1);
    let sofa_f=f.replacen("flat in int assembly;","const int assembly=75;",1);
    let living_v=v.replacen("int part=int(bindingIds.y+0.5);","int part=0;",1);
    let living_f=f.replacen("flat in int assembly;","const int assembly=0;",1);
    for (route,vs,fs) in [("generic",v,generic.as_str()),("sofa",sofa_v.as_str(),sofa_f.as_str()),("living",living_v.as_str(),living_f.as_str())]{
        let stages=Pipeline::assemble354(gl,vs,fs)?;
        let [(vk,vs),(fk,fs)]=stages.as_slice()else{return Err("wrong final stage roster".into());};
        if *vk!=glow::VERTEX_SHADER||*fk!=glow::FRAGMENT_SHADER{return Err("wrong stage types".into());}
        let transformed=coverage466::coverage_source466(fs)?;
        let stock=cache_key358(gl,vs,fs).ok_or_else(||format!("{route} stock key unavailable"))?;
        let depth=program_cache335::key(gl,&["OpenANImates coverage466c exact-depth-schema-v1",profile,vs,fs,&transformed])
            .ok_or_else(||format!("{route} coverage key unavailable"))?;
        for (kind,key) in [("stock",stock),("coverage",depth)]{
            let p=program_cache335::load(gl,&key).ok_or_else(||format!("{route} {kind} warm cache missing/invalid"))?;
            gl.delete_program(p);
            if gl.get_error()!=glow::NO_ERROR{return Err(format!("{route} {kind} cache GL error"));}
        }
    }
    Ok(())
}
#[cfg(all(target_os="windows",feature="room-dev"))]
static RADICAL508_LEGACY_SELECTED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn bath425_pair(gl:&glow::Context,v:&str,f:&str)->Option<(String,String)>{
    use sha2::{Digest,Sha256};
    let vh=format!("{:x}",Sha256::digest(v.as_bytes()));
    let fh=format!("{:x}",Sha256::digest(f.as_bytes()));
    if vh!="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef"
        || fh!="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a"{
        eprintln!("BATH425B runtime pin rejected vs={vh} fs={fh}");return None;
    }
    // RADICAL501: private diagnostic counterfactual; never globally replace the
    // shaders or widen the already-certified geometry spans. The old source is
    // the measured 257 twin with only the single bathGlass258 declaration.
    #[cfg(all(target_os="windows",feature="room-dev"))]
    if std::env::var("OPENANI_PERF_RADICAL501").as_deref()==Ok("legacy257")
        && (ordinary478_guard::radical501_proof_allowed() || ordinary478_guard::radical501_manual_allowed() || (super::dynamic418::enabled() && !static_warm382_play_enabled()
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_PERF_STATIC_PREWARM382_PLAY").is_none()
        && normal_wc391_mode()!=0 && std::env::current_exe().ok().is_some_and(|exe|{
            let Some(slot)=exe.parent()else{return false};let Some(run)=slot.parent()else{return false};
            let Some(proof)=run.parent()else{return false};
            let tag=run.file_name().and_then(|n|n.to_str()).and_then(|n|n.strip_prefix("StaticPrewarm382-"));
            exe.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe")
                && slot.file_name().is_some_and(|n|n=="Preview356")
                && tag.is_some_and(|n|n.len()==32&&n.bytes().all(|b|b.is_ascii_hexdigit()))
                && proof.canonicalize().ok()==std::path::Path::new(r"X:\OfflineQA\Performance280-Lab\Proof").canonicalize().ok()
        })))
    {
        const OLD_V:&str=include_str!("radical501_257.vert");
        const OLD_F:&str=include_str!("radical501_257.frag");
        let ov=format!("{:x}",Sha256::digest(OLD_V.as_bytes()));let of=format!("{:x}",Sha256::digest(OLD_F.as_bytes()));
        if ov=="c2a2ffdf84f4d174131e664770249e8b79877f31f620f6ba6e20542e0983a81c"
            && of=="9a7dc490aa678e3b26866a4744d2f653dd8de2ed5e9401507ed0e8d1dd9b9d3b"
            && format!("{:x}",Sha256::digest(include_str!("living.glsl").as_bytes()))=="b0b9329a9ee22154cf1a38c61e10f38ba7085b4f155403f737dbc01c5ee64551"
            && OLD_V.matches("int part=int(bindingIds.y+0.5);").count()==1
            && OLD_F.matches("flat in int assembly;").count()==1
            && OLD_F.matches("uniform vec4 bathGlass258;").count()==1 {
            if ordinary478_guard::radical501_proof_allowed(){
                match unsafe{radical504_warm_pair(gl,OLD_V,OLD_F)}{
                    Ok(())=>eprintln!("RADICAL504 legacy501 warm_cache_all_six=true actor502_visual_parity_pending=true"),
                    Err(e)=>{
                        eprintln!("RADICAL504 legacy501 deferred: {e}; current specialist retained; no_source_compile=true");
                        return Some((rewrite425("vs",v,H425_VERT)?,rewrite425("fs",f,H425_FRAG)?));
                    }
                }
            }
            if ordinary478_guard::radical501_manual_allowed(){
                if !RADICAL508_LEGACY_SELECTED.swap(true,std::sync::atomic::Ordering::AcqRel){
                    eprintln!("RADICAL508 legacy501 source_selected=true current_stock_fallback=true cold_source_compile_allowed=true native_quality_pending=true");
                }
            }
            eprintln!("RADICAL501 legacy257 exact old_vs={ov} old_fs={of} certified_existing_routes_only=true native_quality_pending=true");
            return Some((OLD_V.to_owned(),OLD_F.to_owned()));
        }
        eprintln!("RADICAL501 fallback old source guards; existing specialist");
    }
    Some((rewrite425("vs",v,H425_VERT)?,rewrite425("fs",f,H425_FRAG)?))
}

const BATH425_KEY:(i32,i32)=(9991,-425);
const SOFA432_KEY:(i32,i32)=(9992,-426);
const LIVING435_KEY:(i32,i32)=(9993,-435);
// Isolated 509 manual experiment: one additional material-specialized nonbath
// alias. Never route unspecialized or unclassified geometry through it.
const NONBATH509_KIND3:(i32,i32)=(9993,-5093);
fn bath432_alias(key:Option<(i32,i32)>)->bool{matches!(key,Some(BATH425_KEY|SOFA432_KEY|LIVING435_KEY|NONBATH509_KIND3))}
fn nonbath509_manual()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {false /* Native 530b RGB mismatch; NEVER admit legacy (0,3) in runtime. */}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {false}
}
fn depth442_mode()->u8{
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||if cfg!(all(feature="room-dev",target_os="windows")){
        let q=super::dynamic418::enabled();
        match std::env::var("OPENANI_PERF_DEPTH442").as_deref(){
            Ok("off") if q=>1,Ok("on") if q || (static_warm382_play_enabled() && std::env::var_os("OPENANI_PERF_DYNAMIC418").is_none() && std::env::var_os("OPENANI_PERF_DYNAMIC418_LEG").is_none() && std::env::var_os("OPENANI_PERF_DYNAMIC418_SIZE").is_none())=>2,Ok("proof") if q=>3,_=>0
        }
    }else{0})
}
fn living435_mode()->u8{
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||{
        // Explicit user-launched manual mode only. Do not enable the dynamic
        // benchmark, its camera route, proof assertions or auto-close.
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if bath425_mode()==2&&ordinary478_guard::radical501_manual_allowed(){return 2;}
        if bath425_mode()!=0 && super::dynamic418::enabled(){
            match std::env::var("OPENANI_PERF_LIVING435").as_deref(){Ok("on") if bath425_mode()==2=>2,Ok("proof") if bath425_mode()==3=>3,_=>0}
        }else{0}
    })
}
fn bath425_mode()->u8 {
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||if cfg!(all(feature="room-dev",target_os="windows")){
        let q=super::dynamic418::enabled();
        match std::env::var("OPENANI_PERF_BATH425").as_deref(){
            Ok("on") if q || static_warm382_play_enabled()=>2,
            Ok("proof") if q=>3,_=>0
        }
    }else{0})
}
fn bath425_cert(scene:&interior::Scene)->Vec<(i32,i32)>{
    let mut result=Vec::new();
    if !scene.exact_static280 || bath425_mode()==0{return result;}
    let mut lo=0i32;
    for sec in &scene.sections{
        let hi=sec.end;
        if hi<lo || lo<0 || hi%3!=0{return Vec::new();}
        let part=match sec.soc361{7=>75,11=>87,14=>86,_=>-1};
        if part>=0 && hi<=scene.opaque && sec.wing==interior::LIVING && sec.piece.is_none() && !sec.panorama && !sec.stock && !sec.bath_mirror && sec.monster_lod.is_none() && sec.snack_recipe.is_none(){
            let Some(idx)=scene.indices.get(lo as usize..hi as usize)else{return Vec::new();};
            let mut start=None;let mut count=0;
            for (i,t) in idx.chunks_exact(3).enumerate(){
                let a=lo+3*i as i32;
                let mut kinds=[-1;3];
                let good=t.iter().enumerate().all(|(k,&j)|{
                    let Some(v)=scene.vertices.get(j as usize)else{return false};
                    if !v.iter().all(|f|f.is_finite()) || v[12]!=part as f32 {return false;}
                    let kind=(v[11]+0.5) as i32; let frac=(v[11]-kind as f32)*256.;
                    kinds[k]=kind;
                    matches!(kind,0|1|2|3|5|12|29|32|42|44|46|47|48|55|56|57|61)
                    && (0.0..128.0).contains(&frac) && frac==frac.trunc()
                }) && kinds[0]==kinds[1] && kinds[1]==kinds[2];
                if good{if start.is_none(){start=Some(a);}}
                else if let Some(begin)=start.take(){if a-begin>=288{result.push((begin,a));count+=a-begin;}}
            }
            if let Some(begin)=start{if hi-begin>=288{result.push((begin,hi));count+=hi-begin;}}
            eprintln!("BATH425 geometry named_class={} raw_part={part} certified_indices={count} span=[{lo},{hi})",sec.soc361);
        }
        lo=hi;
    }
    result
}

fn nonbath435_name(id:u8)->&'static str{
    match id{1=>"HallShell",2=>"Shell",4=>"EntryShell",5=>"Roof",6=>"WardrobeShared",8=>"HallRug",12=>"MediaUnit",13=>"Workbench",17=>"Library",18=>"Planters",19=>"DadoPanels",20=>"DadoTrim",_=>"none"}
}
fn living435_cert(scene:&interior::Scene)->Vec<(i32,i32)>{
    let mut result=Vec::new();
    if !scene.exact_static280 || (living435_mode()==0 && depth442_mode()==0){return result;}
    let mut lo=0i32;
    for sec in &scene.sections{
        let hi=sec.end;
        if hi<lo || lo<0 || hi%3!=0{return Vec::new();}
        let part=if sec.nonbath435!=0{0}else{-1};
        if part>=0 && hi<=scene.opaque && sec.wing&(interior::BEDROOM|interior::LIVING)!=0 && sec.piece.is_none() && !sec.panorama && !sec.stock && !sec.bath_mirror && sec.monster_lod.is_none() && sec.snack_recipe.is_none(){
            let Some(idx)=scene.indices.get(lo as usize..hi as usize)else{return Vec::new();};
            let mut start=None;let mut count=0;
            for (i,t) in idx.chunks_exact(3).enumerate(){
                let a=lo+3*i as i32;
                let mut kinds=[-1;3];let mut ymin=f32::INFINITY;let mut ymax=f32::NEG_INFINITY;
                let good=t.iter().enumerate().all(|(k,&j)|{
                    let Some(v)=scene.vertices.get(j as usize)else{return false};
                    if !v.iter().all(|f|f.is_finite()) || v[12].to_bits()!=0 || !(v[0]<4.30)
                        || (64.0..68.0).contains(&v[6]) || (80.0..85.0).contains(&v[6]) || (90.0..91.0).contains(&v[6]){return false;}
                    ymin=ymin.min(v[7]);ymax=ymax.max(v[7]);
                    let kind=(v[11]+0.5) as i32; let frac=(v[11]-kind as f32)*256.;
                    kinds[k]=kind;
                    matches!(kind,0|1|2|3|5|12|14|29|32|42|44|46|47|48|51|52|55|56|57|61)
                    && (0.0..128.0).contains(&frac) && frac==frac.trunc()
                }) && kinds[0]==kinds[1] && kinds[1]==kinds[2] && (ymax<235.98 || ymin>236.02);
                if good{if start.is_none(){start=Some(a);}}
                else if let Some(begin)=start.take(){if a-begin>=288{result.push((begin,a));count+=a-begin;}}
            }
            if let Some(begin)=start{if hi-begin>=288{result.push((begin,hi));count+=hi-begin;}}
            eprintln!("LIVING435 geometry name={} raw_part={part} certified_indices={count} span=[{lo},{hi})",nonbath435_name(sec.nonbath435));
        }
        lo=hi;
    }
    result
}

const LATE_STOCK367_KEY:(i32,i32)=(9994,-367);
const LATE_GENERIC367_KEY:(i32,i32)=(9993,-367);
const SOLID_COUNT:usize=SOLID_KEYS.len();
fn late_domains367_mode()->u8{
    if !cfg!(feature="room-dev") || !super::super::small346()
        || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
        || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
        || ["OPENANI_QA_TILE_REGION365","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_ROOM_CLASS362",
            "OPENANI_QA_WARDROBE_PRIMITIVE362","OPENANI_QA_SOC361","OPENANI_QA_HALL_ZONE361","OPENANI_QA_DESK_LOCAL363",
            "OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_SPEC_SUPPORT353",
            "OPENANI_QA_MASK351","OPENANI_QA_KIND_MASK351","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_CURTAIN340",
            "OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_BATH_LATE359",
            "OPENANI_QA_COST327","OPENANI_QA_STAGE348","OPENANI_QA_PRESHADER324","OPENANI_QA_PARALLEL354",
            "OPENANI_QA_PROGRAM_CACHE335","OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_QA_SHADOW_STREAM362",
            "OPENANI_WC_RADIUS_PACKED"].iter().any(|k|std::env::var_os(*k).is_some())
        || !matches!(std::env::var("OPENANI_QA_BATH_ZONE364").as_deref(),Ok("dynamic-hall")|Err(_)){return 0;}
    match std::env::var("OPENANI_QA_LATE_DOMAINS367").as_deref(){Ok("stock")=>1,Ok("generic")=>2,Ok("both")=>3,_=>0}
}
#[derive(Default)]
struct LateDomains367{stock:Vec<(i32,i32)>,generic:Vec<(i32,i32)>}
fn late_domains367_proof(scene:&interior::Scene)->LateDomains367{
    let mut out=LateDomains367::default();if late_domains367_mode()==0 || !scene.exact_static280{return out;}
    fn add(v:&mut Vec<(i32,i32)>,a:i32,b:i32){if let Some(last)=v.last_mut(){if last.1==a{last.1=b;return;}}v.push((a,b));}
    let mut lo=0;
    for sec in &scene.sections{
        let hi=sec.end;
        if lo>=0 && lo<hi && hi<=scene.opaque && lo%3==0 && hi%3==0 && sec.piece.is_none() && !sec.panorama && !sec.stock{
            if let Some(indices)=scene.indices.get(lo as usize..hi as usize){
                let mut gen=true;let non_kitchen=indices.iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|{
                    if !v.iter().all(|f|f.is_finite()) || v[12]<0. || v[12]>300.{return false;}
                    let a=(v[12]+0.5) as i32;
                    gen&=matches!(a,24|25|70|71|82|84|85|87);
                    // Role178 is initialized to zero. All five mutations are
                    // strictly inside original part86/108/103/102 paths.
                    !matches!(a,86|98..=108)
                }));
                if non_kitchen{add(&mut out.stock,lo,hi);if gen{add(&mut out.generic,lo,hi);}}
            }
        }
        lo=hi;
    }
    eprintln!("LATE_DOMAINS367 certified stock_sections={} stock_indices={} generic_sections={} generic_indices={}",out.stock.len(),out.stock.iter().map(|(a,b)|b-a).sum::<i32>(),out.generic.len(),out.generic.iter().map(|(a,b)|b-a).sum::<i32>());
    out
}
fn late_domains367_vert(vert:&str)->bool{
    vertex_ok351(vert) && vert.matches("int part=int(bindingIds.y+0.5);").count()==1
        && vert.matches("fridgeRole178=").count()==6
        && ["fridgeRole178=0;","fridgeRole178=carried?0:drawer>=0?2:1;","if(!carried)fridgeRole178=2;",
            "fridgeRole178=4;","if(!carrying)fridgeRole178=1;"].iter().all(|a|vert.matches(*a).count()==1)
        && vert.matches("fridgeRole178=2;").count()==2
}
fn late_domains367_source(frag:&str,generic:bool)->Option<String>{
    use sha2::{Digest,Sha256};
    let mut out=frag.replace("\r\n","\n");
    let ranges=[
      ("    if(assembly==86 && localPoint.y>.942 && localPoint.y<.952","    float rawPeak=max(painted.r,max(painted.g,painted.b));","e22e988eee9d9b0ce40d9983bfea1305f8ee9f6d74a8bee5df681a26b2b4a950"),
      ("    if(cookFx98 && assembly==102 && cameraClose98(world,eye)){","    if(fabric) {","d234e7d000688196a69b0fb9f99f5f140716f126ce7b8813b5afa0e1c56ab6ed"),
      ("    bool boardHalf=assembly==43 || assembly==61;","    if(kind==10) painted=","10cdfb771b38a50c3853f0c43834b120c66bd58b4f5b8b202863d83a75f8b323")];
    let mut removed=0;
    for &(start,end,hash) in &ranges[..if generic{3}else{2}]{
        if out.matches(start).count()!=1 || out.matches(end).count()!=1{eprintln!("LATE_DOMAINS367 source anchor mismatch {start:?}");return None;}
        let a=out.find(start)?;let b=out.find(end)?;
        if b<=a || format!("{:x}",Sha256::digest(out[a..b].as_bytes()))!=hash{eprintln!("LATE_DOMAINS367 actual final domain hash mismatch {start:?}");return None;}
        removed+=b-a;out.replace_range(a..b,"");
    }
    eprintln!("LATE_DOMAINS367 source generic={generic} bytes_removed={removed} dynamic_kind_assembly=true");
    Some(out)
}
fn desk_local363_on(key:(i32,i32))->bool{
    cfg!(feature="room-dev") && super::super::small346()
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
        && std::env::var("OPENANI_QA_DESK_LOCAL363").as_deref()==Ok(if key==DESK_SCREEN363_KEY{"screen"}else{"seat"})
        && ["OPENANI_QA_BATH_ZONE364","OPENANI_QA_TILE_REGION365","OPENANI_QA_MIRROR_PASS364",
            "OPENANI_QA_ROOM_CLASS362","OPENANI_QA_WARDROBE_PRIMITIVE362","OPENANI_QA_SOC361",
            "OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_SHADOW_STREAM362","OPENANI_QA_HALL_ZONE361","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_MASK351",
            "OPENANI_QA_KIND_MASK351","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_CURTAIN340",
            "OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_BATH_ASSEMBLY351",
            "OPENANI_QA_BATH_LATE359","OPENANI_QA_COST327","OPENANI_QA_STAGE348",
            "OPENANI_QA_PRESHADER324","OPENANI_QA_SLICE269","OPENANI_WC_RADIUS_PACKED"]
            .iter().all(|k|std::env::var_os(*k).is_none())
}
fn desk_local363_certified(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],key:(i32,i32))->bool{
    if !scene.exact_static280{return false;}
    let ranges=if key==DESK_SCREEN363_KEY{&DESK_SCREEN363_RANGES}else{&SEAT_ROOM363_RANGES};
    let section=if key==DESK_SCREEN363_KEY{(1474458,1564911)}else{(3551157,3616845)};
    let mut first=0;let mut found=false;
    for sec in &scene.sections{
        if (first,sec.end)==section && sec.piece.is_none() && !sec.panorama && !sec.stock{
            found=true;break;
        }
        first=sec.end;
    }
    if !found{return false;}
    ranges.iter().all(|&(lo,hi,part,kind)|{
        hi<=scene.opaque && hi as usize<=scene.indices.len()
            && !spans.iter().any(|&(a,b,_)|a<hi && b>lo)
            && scene.indices[lo as usize..hi as usize].iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|{
                v.iter().all(|f|f.is_finite()) && v[12]==part as f32 && (v[11]+0.5) as i32==kind
                    && (key==DESK_SCREEN363_KEY || (v[2]< -1.25 && v[2]> -2.0 && v[6].abs()<20. && v[7].abs()<20.))
            }))
    })
}
fn hall_zone361_on()->bool{
    cfg!(feature="room-dev") && super::super::small346()
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
        && std::env::var("OPENANI_QA_HALL_ZONE361").as_deref()==Ok("1")
        && std::env::var("OPENANI_QA_COMPACT347").as_deref()==Ok("1")
        && std::env::var("OPENANI_QA_COMPACT349").as_deref()==Ok("1")
        && ["OPENANI_QA_BATH_ZONE364","OPENANI_QA_TILE_REGION365","OPENANI_QA_MIRROR_PASS364",
            "OPENANI_QA_ROOM_CLASS362","OPENANI_QA_WARDROBE_PRIMITIVE362","OPENANI_QA_SOC361",
            "OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_SHADOW_STREAM362","OPENANI_QA_DESK_LOCAL363","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_MASK351",
            "OPENANI_QA_KIND_MASK351","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_CURTAIN340",
            "OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_BATH_ASSEMBLY351",
            "OPENANI_QA_BATH_LATE359","OPENANI_QA_COST327","OPENANI_QA_STAGE348",
            "OPENANI_QA_PRESHADER324","OPENANI_QA_SLICE269","OPENANI_WC_RADIUS_PACKED"]
            .iter().all(|k|std::env::var_os(*k).is_none())
}
// Draw337 prior exact HallCurtains/table/chairs; all are whole existing
// generic9999 sections. No kitchen or throws: arbitrary carried/moving pose.
fn hall_zone361_certified(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))])->bool{
    if !scene.exact_static280{return false;}
    HALL_ZONE361_RANGES.iter().all(|&(lo,hi,part)|{
        if hi>scene.opaque || hi as usize>scene.indices.len()
            || spans.iter().filter(|&&s|s==(lo,hi,(9999,-1))).count()!=1{return false;}
        let mut first=0;let mut found=false;
        for sec in &scene.sections{
            if first==lo && sec.end==hi && sec.early_generic321
                && sec.wing==interior::LIVING && sec.piece.is_none() && !sec.panorama && !sec.stock{
                found=true;break;
            }
            first=sec.end;
        }
        if !found{return false;}
        scene.indices[lo as usize..hi as usize].iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|{
            if !early_vertex321(v) || v[12]!=part as f32{return false;}
            if part==82{
                // Pinned GLB: raw curtain Z min 9.4118, u in [0,1], v [-1,5],
                // nonfabric rest offsets <.0020m and hem normal.x <=1.
                // Hardware adds X only. Closure [0,1], |roll|<=1 bound panel
                // Z below by >9.20m; rest off-rotation adds <.008m. Keep margin.
                v[2]>9.30 && v[2]<9.60 && (0.0..=1.0).contains(&v[6])
                    && (-1.0..=5.0).contains(&v[7]) && v[3].abs()<=1.001
            }else{
                // Loaded chair/table coordinates include dining_at +.68 Z.
                // Pinned raw UV ranges [-1.82,5.42], [-11.37,4.68] exclude
                // the only unguarded global carried tea transforms (-183,-181).
                // Table static; chair changes Z only by runtime dining.x/y.
                v[2]>5.5 && (-2.0..=6.0).contains(&v[6]) && (-12.0..=6.0).contains(&v[7])
            }
        }))
    })
}
fn hall_zone361_allowed(frame:&Frame)->bool{
    // Guard the exact values uploaded to the vertex shader this frame.
    // Reject abnormal/out-of-contract state to original generic9999.
    frame.pose.dining.iter().all(|v|v.is_finite())
        && frame.pose.dining[..2].iter().all(|v|v.abs()<=0.5)
        && frame.pose.dining[2..].iter().all(|v|(0.0..=1.0).contains(v))
        && (0.0..=1.0).contains(&frame.light.hall_curtain)
        && frame.light.hall_curtain_lag.is_finite() && frame.light.hall_curtain_lag.abs()<=1.
        && frame.light.curtain_dynamics[3].is_finite() && frame.light.curtain_dynamics[3].abs()<=1.
        && frame.pose.clock.is_finite()
}
fn bath_zone364_mode()->u8{
    if !cfg!(feature="room-dev") || !super::super::small346()
        || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
        || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
        || ["OPENANI_QA_TILE_REGION365","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_MASK351",
            "OPENANI_QA_KIND_MASK351","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_CURTAIN340",
            "OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_BATH_ASSEMBLY351",
            "OPENANI_QA_BATH_LATE359","OPENANI_QA_COST327","OPENANI_QA_STAGE348",
            "OPENANI_QA_PRESHADER324","OPENANI_QA_SLICE269","OPENANI_WC_RADIUS_PACKED"]
            .iter().any(|k|std::env::var_os(*k).is_some()){return 0;}
    match std::env::var("OPENANI_QA_BATH_ZONE364").as_deref(){
        Ok("tile-hall")=>1,Ok("tile-right")=>2,Ok("dynamic-hall")=>3,Ok("dynamic-right")=>4,Ok("dynamic-right-only")=>5,Ok("dynamic-right-branch-only")=>6,_=>0,
    }
}
fn bath_zone364_tile(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))])->bool{
    bath_assembly351_certified(scene) && spans.iter().filter(|&&s|s==(385428,397836,(0,-1))).count()==1
        && scene.indices[385428..397836].iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|
            v[0]>4.04 && v[2]>4.58 && v[6]>2.90 && v[6]<5.05 && v[7]> -9.16 && v[7]<=1.))
}
fn bath_zone364_dynamic(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))])->bool{
    if !scene.exact_static280{return false;}
    BATH_ZONE364_RANGES.iter().all(|&(lo,hi,part)|{
        if hi>scene.opaque || hi as usize>scene.indices.len() || spans.iter().any(|&(a,b,_)|a<hi && b>lo){return false;}
        let mut first=0;let mut found=false;
        for sec in &scene.sections{
            if first==lo && sec.end==hi && sec.wing==interior::BATH && sec.bath_mirror
                && sec.piece.is_none() && !sec.panorama && !sec.stock{found=true;break;}
            first=sec.end;
        }
        if !found{return false;}
        scene.indices[lo as usize..hi as usize].iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|{
            if !v.iter().all(|f|f.is_finite()) || v[12]!=part as f32{return false;}
            let k=(v[11]+0.5) as i32;
            match part{
                183=>k==2 && v[0]>5.73 && v[2]>4.65 && v[6].abs()<=1. && v[7].abs()<=1.,
                154=>matches!(k,2|3) && v[0]>5.73 && v[2]>=4.825 && v[2]<6.806
                    && (0.0..=1.0).contains(&v[6]) && (0.0..=2.91).contains(&v[7])
                    && (v[2]-(4.826*(1.-v[6])+6.805*v[6])).abs()<0.0040,
                151|152=>matches!(k,0|1|2|3|46|49) && v[0]>4.45 && v[2]>6.34
                    && v[6].abs()<5.30 && v[7].abs()<8.34,
                _=>false,
            }
        }))
    })
}
fn bath_zone364_allowed(frame:&Frame)->bool{
    // Drawer z travel nominal .27; abs<=.50 leaves z>5.84. Cloth z
    // lerp in [4.826,6.805] +/- .004 offset and x excursion <.05m.
    frame.pose.bath_access192.iter().all(|v|v.is_finite())
        && frame.pose.bath_access192[..2].iter().all(|v|v.abs()<=0.50)
        && frame.pose.bath_water49.iter().chain(frame.pose.bath_wet204.iter()).all(|v|v.is_finite() && v.abs()<=100.)
}
fn bath_zone364_source(frag:&str,mode:u8)->Option<String>{
    let hall="bool hall=world.z>=3.;";
    let counts=[frag.matches(hall).count(),frag.matches("flat in int assembly;").count(),frag.matches("flat in int kind;").count()];
    if counts!=[1,1,1]{eprintln!("BATH_ZONE364 final main anchors rejected counts={counts:?}");return None;}
    let mut source=if mode==5{frag.to_owned()}else{frag.replacen(hall,"const bool hall=true;",1)};
    if matches!(mode,2|4|5|6){
        let start="vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){";
        let right="    if(p.x>4.){";
        let adapt="    float adapt=p.x>4.?1.:1.-.33*day*opening;";
        // Match only the callee and invariant first five arguments; preserve
        // the complete actual injected receiver expression (Atelier180 etc).
        let call="fill=localLivingLight(world,n,ray,day,shaft,";
        let counts=[source.matches(start).count(),source.matches(call).count()];
        if counts!=[1,1]{eprintln!("BATH_ZONE364 final signature/receiver anchors rejected counts={counts:?}");return None;}
        let a=source.find(start)?;let open=a+start.len()-1;
        let bytes=source.as_bytes();
        let(mut at,mut nesting,mut comment)=(open,0_i32,0_u8);
        let mut last=None;
        while at<bytes.len(){
            let c=bytes[at];let n=bytes.get(at+1).copied();
            if comment==1{if c==b'\n'{comment=0;}at+=1;continue;}
            if comment==2{if c==b'*' && n==Some(b'/'){comment=0;at+=2;}else{at+=1;}continue;}
            if c==b'/' && n==Some(b'/'){comment=1;at+=2;continue;}
            if c==b'/' && n==Some(b'*'){comment=2;at+=2;continue;}
            if c==b'{'{nesting+=1;}
            else if c==b'}'{nesting-=1;if nesting==0{last=Some(at+1);break;}if nesting<0{return None;}}
            at+=1;
        }
        let Some(b)=last else{eprintln!("BATH_ZONE364 final helper unbalanced");return None;};
        if b<=a || b-a>16000{eprintln!("BATH_ZONE364 unexpected helper length {}",b.saturating_sub(a));return None;}
        let body=&source[a..b];
        let counts=[body.matches(right).count(),body.matches(adapt).count(),body.matches("bathAuxBounce192(p,n,ao)").count()];
        if counts!=[1,1,1]{eprintln!("BATH_ZONE364 final helper anchors right/adapt/aux={counts:?}");return None;}
        // Keep original helper and every injected arithmetic operation. Only
        // certified x>4 receivers call the clone; reveal samples remain stock.
        let clone=body.replacen("localLivingLight(","localLivingRight364(",1)
            .replacen(right,"    if(true){",1);
        // Mode6 retains the original adapt ternary and multiply expression;
        // only remove the certified unreachable left-room helper branch.
        let clone=if mode==6{clone}else{clone.replacen(adapt,"    const float adapt=1.;",1)};
        if clone.matches("bathAuxBounce192(p,n,ao)").count()!=1{return None;}
        source.insert_str(b,&format!("\n{clone}"));
        source=source.replacen(call,"fill=localLivingRight364(world,n,ray,day,shaft,",1);
        eprintln!("BATH_ZONE364 final helper balanced bytes={} aux_retained=true receiver_preserved=true",b-a);
    }
    Some(source)
}
fn stage355_on()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_STAGE355").as_deref()==Ok("1"))
}
fn stage355_control()->bool{
    static CONTROL:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *CONTROL.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_STAGE355").as_deref()==Ok("control"))
}
fn material_shaders()->bool {
    std::env::var("OPENANI_MATERIAL_SHADER").as_deref()==Ok("1")
}

// Opt-in isolated playable candidate. Original code path remains default.
// Mesh/scene identity, exact span predicates, portrait/edit/alpha guards
// and fallback remain mandatory. Not a blanket activation of QA modes.
fn candidate329_on()->bool {
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1"))
}
// Isolated opt-in real gameplay path, separate from visual QA fixture flags.
// Existing exact-shadow, audited depth ranges, edit, portrait and A2C gates
// below remain authoritative. Original and 329 preview are unchanged.
fn flight_depth338_on()->bool {
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    candidate329_on() && *ON.get_or_init(||std::env::var("OPENANI_PERF_FLIGHT338").as_deref()==Ok("1"))
}
fn flight_material329_on()->bool {
    candidate329_on() || (cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_FLIGHT_MATERIAL329").as_deref()==Ok("1"))
}
fn desk_solid307()->bool {
    if candidate329_on(){return true;}
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_DESK_SOLID307").as_deref()==Ok("1")
}
fn desk_key307(part:i32,kind:i32)->bool{
    matches!((part,kind),(24,29)|(25,29)|(2,-1)|(2,48)|(2,13))
}
fn bath_solid309()->bool {
    if candidate329_on(){return true;}
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_BATH_SOLID309").as_deref()==Ok("1")
}
fn bath_key309(part:i32,kind:i32)->bool{
    part==0 && matches!(kind,49|57|5|2)
}
fn bath_tile_color288()->bool {
    if candidate329_on(){return true;}
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_BATH_TILE_COLOR288").as_deref()==Ok("1")
}

fn kitchen_solid290()->bool {
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_KITCHEN_SOLID290").as_deref()==Ok("1")
}

fn bedroom_solid293()->bool {
    if candidate329_on(){return true;}
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_BEDROOM_SOLID293").as_deref()==Ok("1")
}
fn early304()->bool{
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_EARLY304").as_deref()==Ok("1")
}
fn early_key304(key:(i32,i32))->bool{matches!(key,(89,2001)|(0,2012))}
// Exact, discard-free material programs only. Main room QA rejects edit,
// portrait and alpha-to-coverage. Depth writes remain stock, unlike early304.
fn early328_on()->bool {
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_EARLY328").as_deref()==Ok("1"))
}
fn early328_key(key:(i32,i32))->bool {
    matches!(key, (0,51|47|14|1|46|12|53|3|49|57|5|2)
        |(75,48)|(89,1)|(24|25,29)|(2,48)|(86,2|49|46|5))
}
fn bath_wethook343_on()->bool {
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_BATH_WETHOOK343").as_deref()==Ok("1"))
}
fn bath_wethook343_span(scene:&interior::Scene)->Option<(i32,i32,(i32,i32))>{
    // Certified current GLB (exact_static280 checked by caller).
    // Draw337 main eye exact WetHook section, mesh180.
    let (lo,hi)=(8195805_i32,8214975_i32);
    let mut start=0;let mut found=false;
    for sec in &scene.sections {
        if start==lo && sec.end==hi && sec.wing==interior::BATH
            && sec.piece.is_none() && !sec.panorama && sec.bath_mirror {found=true;break;}
        start=sec.end;
    }
    if !found || hi>scene.opaque || hi as usize>scene.indices.len(){return None;}
    if !scene.indices[lo as usize..hi as usize].iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|
        v[12]==168. && matches!((v[11]+0.5) as i32,0|2|3) && v.iter().all(|x|x.is_finite())))
    {return None;}
    Some((lo,hi,(168,-1)))
}
fn bath_assembly351_on()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_BATH_ASSEMBLY351").as_deref()==Ok("1"))
}

// One explicit QA composite. Standalone selectors retain original exclusions.
// Only actor-free, dry day hold; old depth flag stays on in both matched arms
// for the existing GPU p99 and independent per-sample witness.
// Generic373 is a separate two-arm QA-only material experiment. Never mix DepthFamily374.
const GENERIC_NK373_KEY:(i32,i32)=(9992,-373);
const GENERIC_NK373_BASE_FS:&str="09ae4e61132be11e20ba57591c7cceff5b5e002fca4add97a10f8eba638077c9";
const GENERIC_NK373_ON_FS:&str="0a593e1c37bc62ea29b00c1f4f24fa6411c5536b3350d9125a40b5bc6486f5d9";
fn generic_nk373_mode()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        let request=match std::env::var("OPENANI_QA_GENERIC_NK373").as_deref(){
            Ok("control")=>1,Ok("on")=>2,_=>return 0
        };
        if !cfg!(all(target_os="windows",feature="room-dev")) || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return 0;}
        const REQUIRED:&[(&str,&str)]=&[
            ("OPENANI_QA_SMALL346","1"),("OPENANI_QA_PASSIVE361","1"),("OPENANI_QA_TOOLWINDOW362","1"),
            ("OPENANI_QA_NO_ACTIVATE154","1"),("OPENANI_REGRESS_FULL_SIZE272","1920x1080"),
            ("OPENANI_LARGE_DEPTH","1"),("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),
            ("OPENANI_PERF_CANDIDATE329","1"),("OPENANI_QA_COMPACT347","1"),("OPENANI_QA_COMPACT349","1"),
            ("OPENANI_QA_GPU_PHASES277","1"),("OPENANI_QA_OPAQUE_FRAGS277","1"),
            ("OPENANIMATES_ROOM_MSAA","2"),("OPENANI_ROOM_DEPTH_PREPASS","audited271"),
        ];
        const OPTIONAL:&[&str]=&[
            "OPENANI_QA_GENERIC_NK373","OPENANI_QA_HOUR101","OPENANI_TEST_MATRIX",
            "OPENANI_VISUAL_QA_OUT","OPENANI_QA_COLD_LINK327","OPENANI_QA_PERF",
            "OPENANI_QA_CAPTURE_SECONDS280","OPENANI_SOFA_CAMERA","OPENANI_QA_HALL_CURTAIN",
            "OPENANI_QA_BEDROOM_CURTAIN","OPENANIMATES_ROOM_DIR","OPENANIMATES_OPAQUE_ROOM",
            "OPENANIMATES_START_IN_ROOM","OPENANIMATES_PROFILE","OPENANI_ROOM_TEXTURE_QUALITY",
        ];
        for (k,v) in REQUIRED{
            if std::env::var(k).as_deref()!=Ok(*v){eprintln!("GENERIC_NK373 fallback required={k}");return 0;}
        }
        // Explicit day/night mask; all unknown OPENANI knobs rejected (includes DEPTH_FAMILY374/WC/stack/old family).
        if !matches!((std::env::var("OPENANI_QA_HOUR101").as_deref(),std::env::var("OPENANI_TEST_MATRIX").as_deref()),
            (Ok("14"),Ok("15"))|(Ok("2"),Ok("0"))){eprintln!("GENERIC_NK373 fallback hour/mask");return 0;}
        for (k,_) in std::env::vars_os(){
            let key=k.to_string_lossy().to_ascii_uppercase();
            if key.starts_with("OPENANI") && !REQUIRED.iter().any(|&(n,_)|n==key) && !OPTIONAL.contains(&key.as_str()){
                eprintln!("GENERIC_NK373 fallback incompatible={key}");return 0;
            }
        }
        eprintln!("GENERIC_NK373 selector mode={request} exclusive=true separate_depth_family=true");
        request
    })
}
// Every physical index must be covered by an original generic span in one eligible section.
// Integer exact raw IDs and final pinned VS proof yield role178=0 and no assembly/kind remaps.
#[derive(Clone,Copy)]
struct GenericNk373Span{lo:i32,hi:i32,parts:u128,kinds:u128}
fn generic_nk373_proof(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))])->Vec<GenericNk373Span>{
    let mut out=Vec::new();
    if generic_nk373_mode()==0 || !scene.exact_static280 || spans.windows(2).any(|w|w[0].1>w[1].0){return out;}
    let mut section_lo=0i32;
    for sec in &scene.sections{
        let section_hi=sec.end;
        if section_lo>=0 && section_hi>section_lo && section_hi<=scene.opaque
            && section_lo%3==0 && section_hi%3==0 && sec.early_generic321 && sec.piece.is_none() && !sec.panorama && !sec.stock{
            for &(lo,hi,key) in &spans[spans.partition_point(|s|s.1<=section_lo)..]{
                if lo>=section_hi{break;}
                if key!=(9999,-1) || lo<section_lo || hi>section_hi || lo>=hi || lo%3!=0 || hi%3!=0{continue;}
                let Some(indices)=scene.indices.get(lo as usize..hi as usize)else{continue;};
                let (mut parts,mut kinds)=(0u128,0u128);
                let (mut valid,mut fractional,mut finish_codes)=(0usize,0usize,0u32);
                let mut rejected=[0usize;5]; // missing index, nonfinite, raw part/domain, rounded kind/domain, finish encoding
                for &j in indices{
                    let Some(v)=scene.vertices.get(j as usize)else{rejected[0]+=1;continue;};
                    if !v.iter().all(|x|x.is_finite()){rejected[1]+=1;continue;}
                    let a=(v[12]+0.5) as i32;
                    // Room vertex source kind=int(bindingIds.x+0.5); finishSlot reads fract(bindingIds.x) independently.
                    // Loader packs material+finish/256 intentionally. Require precise integer raw part, and exactly
                    // zero or this non-kitchen part's authored finish code. Do NOT round/canonicalize uploaded values.
                    let expected=match a{24=>13,25=>14,70|71=>19,82=>21,84|85=>24,87=>23,_=>-1};
                    if expected<0 || v[12]!=a as f32{rejected[2]+=1;continue;}
                    let k=(v[11]+0.5) as i32;
                    if !matches!(k,0|1|2|3|5|29|32|42|44|46|48|49|55|56|57|61){rejected[3]+=1;continue;}
                    let fraction=(v[11]-k as f32)*256.;
                    let code=fraction as i32;
                    if !matches!(code,0) && code!=expected || fraction!=code as f32
                        || (k as f32+code as f32/256.).to_bits()!=v[11].to_bits(){
                        rejected[4]+=1;continue;
                    }
                    if code!=0{fractional+=1;}
                    valid+=1;finish_codes|=1u32<<(code as u32);
                    parts|=1u128<<(a as u32);kinds|=1u128<<(k as u32);
                }
                let exact=valid==indices.len() && rejected.iter().all(|&n|n==0);
                eprintln!("GENERIC_NK373 census lo={lo} hi={hi} total={} valid={valid} old_integer_rejected={fractional} finish_codes={finish_codes:08x} invalid_missing={} invalid_nonfinite={} invalid_part={} invalid_kind={} invalid_finish={}",indices.len(),rejected[0],rejected[1],rejected[2],rejected[3],rejected[4]);
                if exact && parts!=0 && kinds!=0{
                    out.push(GenericNk373Span{lo,hi,parts,kinds});
                    eprintln!("GENERIC_NK373 certified lo={lo} hi={hi} indices={} parts={parts:032x} kinds={kinds:032x} role=0 all_vertices=true",hi-lo);
                }
            }
        }
        section_lo=section_hi;
    }
    eprintln!("GENERIC_NK373 proof spans={} indices={} exact_scene=true",out.len(),out.iter().map(|s|s.hi-s.lo).sum::<i32>());
    out
}
// Source-only draft; call after the same COMPACT347/349 + EARLY304 as 9999.
// Must independently certify every candidate draw's complete triangle range.
fn generic_non_kitchen373_source(raw:&str,source:&str,vert:&str)->Option<String>{
    use sha2::{Digest,Sha256};
    if !uniform_depth367_source(raw,vert) || !late_domains367_vert(vert)
        || format!("{:x}",Sha256::digest(source.as_bytes()))!="712ed124038ee23af900a874cd21ad433da496df6c4bf9d65542869b6a45d5b2"{return None;}
    const RANGES:&[(usize,usize)]=&[
    (78777,79538), // final compacted line 1613
    (79846,80493), // final compacted line 1631
    (80660,81442), // final compacted line 1643
    (81458,81567), // final compacted line 1659
    (81919,82071), // final compacted line 1669
    (82087,82590), // final compacted line 1674
    (82606,83796), // final compacted line 1684
    (83832,83984), // final compacted line 1704
    (84607,86610), // final compacted line 1717
    (87016,87086), // final compacted line 1756
    (87875,90453), // final compacted line 1776
    (90492,90859), // final compacted line 1822
    (90875,90909), // final compacted line 1831
    (91349,91671), // final compacted line 1839
    (91729,93455), // final compacted line 1846
    (93498,93536), // final compacted line 1873
    (93584,93776), // final compacted line 1876
    (93849,93906), // final compacted line 1881
    (94036,94650), // final compacted line 1885
    (94806,95500), // final compacted line 1900
    (95576,95922), // final compacted line 1916
    (95979,96338), // final compacted line 1924
    (96464,96660), // final compacted line 1934
    (97222,97393), // final compacted line 1945
    (97954,98112), // final compacted line 1963
    (98151,98339), // final compacted line 1968
    (98370,98536), // final compacted line 1973
    (98555,98637), // final compacted line 1978
    (98653,99968), // final compacted line 1982
    (99984,103234), // final compacted line 2008
    (103261,105497), // final compacted line 2067
    (105513,105725), // final compacted line 2111
    (105741,105877), // final compacted line 2117
    (105893,106288), // final compacted line 2122
    (106304,106453), // final compacted line 2130
    (106480,106803), // final compacted line 2134
    (106851,108856), // final compacted line 2140
    (108872,128022), // final compacted line 2171
    (128956,129135), // final compacted line 2485
    (129151,129573), // final compacted line 2491
    (130100,130190), // final compacted line 2510
    (130206,130435), // final compacted line 2514
    (130454,130526), // final compacted line 2519
    (130545,130626), // final compacted line 2523
    (133948,134264), // final compacted line 2583
    (134280,134760), // final compacted line 2590
    (134776,135759), // final compacted line 2601
    (135775,135812), // final compacted line 2620
    (135838,135905), // final compacted line 2622
    (135921,136078), // final compacted line 2624
    (136094,136330), // final compacted line 2628
    (137850,138343), // final compacted line 2656
    (138359,140225), // final compacted line 2665
    (140241,141336), // final compacted line 2698
    (141374,142735), // final compacted line 2717
    (143746,144967), // final compacted line 2759
    (144983,145631), // final compacted line 2785
    (145647,145837), // final compacted line 2796
    (145864,146030), // final compacted line 2800
    (146153,146245), // final compacted line 2806
    (146608,146651), // final compacted line 2815
    (146679,147364), // final compacted line 2817
    (149591,151501), // final compacted line 2873
    (151548,151690), // final compacted line 2912
    (151919,152635), // final compacted line 2921
    (152741,152892), // final compacted line 2940
    (153147,153290), // final compacted line 2948
    (158407,158621), // final compacted line 3030
    (158777,158917), // final compacted line 3036
    (158946,159252), // final compacted line 3040
    (159268,159440), // final compacted line 3047
    (162664,162941), // final compacted line 3104
    (166523,166808), // final compacted line 3161
    (167984,168371), // final compacted line 3187
    (173399,173629), // final compacted line 3282
    (186683,187214), // final compacted line 3501
    (198144,198636), // final compacted line 3703
    (201302,201617), // final compacted line 3755
    (202325,202485), // final compacted line 3773
    (203165,203654), // final compacted line 3785
    (203990,204404), // final compacted line 3799
    (204733,205046), // final compacted line 3813
    (205120,205507), // final compacted line 3819
    (205552,206521), // final compacted line 3826
    (207691,208095), // final compacted line 3860
    (208273,209689), // final compacted line 3872
    (209896,210084), // final compacted line 3902
    (212867,213204), // final compacted line 3945
    (214016,215314), // final compacted line 3962
    (215436,217956), // final compacted line 3989
    (227446,227719), // final compacted line 4199
    (227738,227883), // final compacted line 4205
    (228036,229131), // final compacted line 4209
    (229466,230113), // final compacted line 4234
    (230265,230418), // final compacted line 4249
    (230718,231047), // final compacted line 4256
    (231098,231529), // final compacted line 4265
    (231573,232320), // final compacted line 4273
    (232730,233348), // final compacted line 4291
    (233396,233820), // final compacted line 4303
    (233909,234260), // final compacted line 4312
    (234276,234544), // final compacted line 4320
    (234718,234963), // final compacted line 4326
    (235275,237518), // final compacted line 4337
    (237657,237994), // final compacted line 4375
    (240371,241338), // final compacted line 4420
    ];
    let mut out=source.to_owned();
    for &(a,b) in RANGES.iter().rev(){
        if a>=b || !out.is_char_boundary(a) || !out.is_char_boundary(b){return None;}
        out.replace_range(a..b,"");
    }
    if format!("{:x}",Sha256::digest(out.as_bytes()))!="a4ec254ce5ba6971cef4b69542e3fde842879af7037ac05c8db0e1bf62d20ff2"{return None;}
    eprintln!("GENERIC_NK373 source parts=8 kinds=16 cases=128 bodies={} removed_bytes={} actual_compact=true dynamic_ids=true",RANGES.len(),source.len()-out.len());
    Some(out)
}

#[cfg(target_os="windows")]
unsafe fn generic_nk373_stage_cert(gl:&glow::Context,p:glow::Program,vs_expected:&str,fs_expected:&str)->bool{
    use sha2::{Digest,Sha256};
    use std::ffi::c_void;
    #[link(name="opengl32")]
    unsafe extern "system"{fn wglGetProcAddress(name:*const u8)->*const c_void;}
    unsafe fn proc(name:&[u8])->Option<*const c_void>{
        if name.last()!=Some(&0){return None;}
        let p=wglGetProcAddress(name.as_ptr());
        (p as usize>3 && p as usize!=usize::MAX).then_some(p)
    }
    let check=||->Option<(String,String)>{
        if !gl.get_program_link_status(p) || gl.get_error()!=glow::NO_ERROR{return None;}
        let attach:unsafe extern "system" fn(u32,i32,*mut i32,*mut u32)=std::mem::transmute(proc(b"glGetAttachedShaders\0")?);
        let param:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetShaderiv\0")?);
        let source:unsafe extern "system" fn(u32,i32,*mut i32,*mut u8)=std::mem::transmute(proc(b"glGetShaderSource\0")?);
        let mut ids=[0u32;4];let mut count=0;attach(p.0.get(),4,&mut count,ids.as_mut_ptr());
        if count!=2{return None;}
        let (mut vs,mut fs)=(None,None);
        for id in &ids[..2]{
            let (mut kind,mut len)=(0,0);
            param(*id,glow::SHADER_TYPE,&mut kind);param(*id,glow::SHADER_SOURCE_LENGTH,&mut len);
            if len<=1 || len>2_000_000{return None;}
            let mut bytes=vec![0u8;len as usize];let mut got=0;
            source(*id,len,&mut got,bytes.as_mut_ptr());
            if got<=0 || got>=len{return None;}
            bytes.truncate(got as usize);
            let sha=format!("{:x}",Sha256::digest(&bytes));
            match kind as u32{glow::VERTEX_SHADER if vs.is_none()=>vs=Some(sha),
                glow::FRAGMENT_SHADER if fs.is_none()=>fs=Some(sha),_=>return None}
        }
        if gl.get_error()!=glow::NO_ERROR{return None;}
        Some((vs?,fs?))
    };
    let Some((vs,fs))=check()else{eprintln!("GENERIC_NK373 linked-stage readback rejected program={p:?}");return false;};
    let exact=vs==vs_expected && fs==fs_expected;
    eprintln!("GENERIC_NK373 linked-stage program={p:?} vs={vs} fs={fs} expected_vs={vs_expected} expected_fs={fs_expected} exact={exact}");
    exact
}
#[cfg(not(target_os="windows"))]
unsafe fn generic_nk373_stage_cert(_: &glow::Context,_:glow::Program,_:&str,_:&str)->bool{false}

fn depth_family374_requested()->bool{
    static REQUESTED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *REQUESTED.get_or_init(||std::env::var_os("OPENANI_QA_DEPTH_FAMILY374").is_some())
}
fn depth_family374_mode()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        let request=match std::env::var("OPENANI_QA_DEPTH_FAMILY374").as_deref(){
            Ok("depth")=>1,Ok("depth-family")=>2,_=>return 0
        };
        if !cfg!(all(target_os="windows",feature="room-dev")) || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return 0;}
        // Exact allowlist: refuses every old conflicting experiment, including
        // tile/WC/light/Kind/replay, and every unknown OPENANI knob.
        const REQUIRED:&[(&str,&str)]=&[
            ("OPENANI_QA_UNIFORM_DEPTH367","on"),("OPENANI_QA_SMALL346","1"),
            ("OPENANI_QA_PASSIVE361","1"),("OPENANI_QA_TOOLWINDOW362","1"),
            ("OPENANI_QA_NO_ACTIVATE154","1"),("OPENANI_REGRESS_FULL_SIZE272","1920x1080"),
            ("OPENANI_LARGE_DEPTH","1"),("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),
            ("OPENANI_PERF_CANDIDATE329","1"),("OPENANI_QA_COMPACT347","1"),("OPENANI_QA_COMPACT349","1"),
            ("OPENANI_QA_GPU_PHASES277","1"),("OPENANI_QA_OPAQUE_FRAGS277","1"),
            ("OPENANIMATES_ROOM_MSAA","2"),("OPENANI_ROOM_DEPTH_PREPASS","audited271"),
            ("OPENANI_QA_HOUR101","14"),("OPENANI_TEST_MATRIX","15"),
        ];
        const OPTIONAL:&[&str]=&[
            "OPENANI_QA_DEPTH_FAMILY374","OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF",
            "OPENANI_VISUAL_QA_OUT","OPENANI_QA_COLD_LINK327","OPENANI_QA_PERF",
            "OPENANI_QA_CAPTURE_SECONDS280","OPENANI_SOFA_CAMERA","OPENANI_QA_HALL_CURTAIN",
            "OPENANI_QA_BEDROOM_CURTAIN","OPENANIMATES_ROOM_DIR","OPENANIMATES_OPAQUE_ROOM",
            "OPENANIMATES_START_IN_ROOM","OPENANIMATES_PROFILE","OPENANI_ROOM_TEXTURE_QUALITY"
        ];
        for (k,v) in REQUIRED{
            if std::env::var(k).as_deref()!=Ok(*v){eprintln!("DEPTH_FAMILY374 selector reject required={k}");return 0;}
        }
        for (k,_) in std::env::vars_os(){
            let key=k.to_string_lossy().to_ascii_uppercase();
            if key.starts_with("OPENANI") && !REQUIRED.iter().any(|&(n,_)|n==key)
                && !OPTIONAL.contains(&key.as_str()){
                eprintln!("DEPTH_FAMILY374 selector reject unexpected={key}");return 0;
            }
        }
        if std::env::var_os("OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF").is_some()
            && std::env::var("OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF").as_deref()!=Ok("1"){
            return 0;
        }
        eprintln!("DEPTH_FAMILY374 selector mode={request} day_actor_free=true");
        request
    })
}
fn depth_family374_hold(eye:[f32;3],vp:[f32;16],access:[f32;4])->bool{
    const EYE:[u32;3]=[1084437300,1070218609,1086261822];
    const VP:[u32;16]=[3209624749,1040341814,1052082756,1052074085,0,1069571779,3194514323,3194503220,
        1050781081,1051126648,1063807882,1063796779,1074743181,3231648559,3235778691,3235621336];
    eye.map(f32::to_bits)==EYE && vp.map(f32::to_bits)==VP && access.iter().all(|v|v.to_bits()==0)
}
const DEPTH_FAMILY374_TILE_LO:i32=385428;
const DEPTH_FAMILY374_TILE_HI:i32=397836;
const DEPTH_FAMILY374_BASE_FS:&str="dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0";
const DEPTH_FAMILY374_TILE_FS:&str="fc954126ec213481fc753f94826b84ddf66de31765aad802634e9c0dabe90ff8";
#[derive(Clone,Copy)]
struct DepthFamily374Link {base:glow::Program, tile:Option<glow::Program>}
#[cfg(target_os="windows")]
unsafe fn depth_family374_stage_cert(gl:&glow::Context,p:glow::Program,vs_expected:&str,fs_expected:&str)->bool{
    use sha2::{Digest,Sha256};
    use std::ffi::c_void;
    #[link(name="opengl32")]
    unsafe extern "system"{fn wglGetProcAddress(name:*const u8)->*const c_void;}
    unsafe fn proc(name:&[u8])->Option<*const c_void>{
        if name.last()!=Some(&0){return None;}
        let p=wglGetProcAddress(name.as_ptr());
        (p as usize>3 && p as usize!=usize::MAX).then_some(p)
    }
    let check=||->Option<(String,String)>{
        if !gl.get_program_link_status(p) || gl.get_error()!=glow::NO_ERROR{return None;}
        let attach:unsafe extern "system" fn(u32,i32,*mut i32,*mut u32)=std::mem::transmute(proc(b"glGetAttachedShaders\0")?);
        let param:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetShaderiv\0")?);
        let source:unsafe extern "system" fn(u32,i32,*mut i32,*mut u8)=std::mem::transmute(proc(b"glGetShaderSource\0")?);
        let mut ids=[0u32;4];let mut count=0;attach(p.0.get(),4,&mut count,ids.as_mut_ptr());
        if count!=2{return None;}
        let (mut vs,mut fs)=(None,None);
        for id in &ids[..2]{
            let (mut kind,mut len)=(0,0);
            param(*id,glow::SHADER_TYPE,&mut kind);param(*id,glow::SHADER_SOURCE_LENGTH,&mut len);
            if len<=1 || len>2_000_000{return None;}
            let mut bytes=vec![0u8;len as usize];let mut got=0;
            source(*id,len,&mut got,bytes.as_mut_ptr());
            if got<=0 || got>=len{return None;}
            bytes.truncate(got as usize);
            let sha=format!("{:x}",Sha256::digest(&bytes));
            match kind as u32{glow::VERTEX_SHADER if vs.is_none()=>vs=Some(sha),
                glow::FRAGMENT_SHADER if fs.is_none()=>fs=Some(sha),_=>return None}
        }
        if gl.get_error()!=glow::NO_ERROR{return None;}
        Some((vs?,fs?))
    };
    let Some((vs,fs))=check()else{eprintln!("DEPTH_FAMILY374 linked-stage readback rejected program={p:?}");return false;};
    let exact=vs==vs_expected && fs==fs_expected;
    eprintln!("DEPTH_FAMILY374 linked-stage program={p:?} vs={vs} fs={fs} expected_vs={vs_expected} expected_fs={fs_expected} exact={exact}");
    exact
}
#[cfg(not(target_os="windows"))]
unsafe fn depth_family374_stage_cert(_: &glow::Context,_:glow::Program,_:&str,_:&str)->bool{false}
#[derive(Clone,Copy)]
struct DepthFamily374Shot{link:DepthFamily374Link,mode:u8,tile:u32,dynamic:u32,tile_draws:u32,dynamic_draws:u32,bad:bool}
thread_local!{static DEPTH_FAMILY374_SHOT:std::cell::Cell<Option<DepthFamily374Shot>>=const{std::cell::Cell::new(None)};}
fn depth_family374_shot_begin(link:DepthFamily374Link,mode:u8){
    DEPTH_FAMILY374_SHOT.with(|q|q.set(Some(DepthFamily374Shot{
        link,mode,tile:0,dynamic:0,tile_draws:0,dynamic_draws:0,bad:false})));
}
unsafe fn depth_family374_issue(gl:&glow::Context,lo:i32,hi:i32,key:(i32,i32),instances:i32){
    DEPTH_FAMILY374_SHOT.with(|q|{
        let Some(mut t)=q.get()else{return;};
        let tile=(hi.min(DEPTH_FAMILY374_TILE_HI)-lo.max(DEPTH_FAMILY374_TILE_LO)).max(0) as u32;
        let dynamic=(hi.min(UNIFORM_DEPTH367_HI)-lo.max(UNIFORM_DEPTH367_LO)).max(0) as u32;
        if tile==0 && dynamic==0{return;}
        let current=gl.get_parameter_program(glow::CURRENT_PROGRAM);
        if tile!=0{
            t.tile+=tile;t.tile_draws+=1;
            t.bad|=instances!=1 || if t.mode==2{
                key!=BATH_LATE359_KEY || current!=t.link.tile
                || (lo,hi)!=(DEPTH_FAMILY374_TILE_LO,DEPTH_FAMILY374_TILE_HI)
            }else{key!=(-1,-1) || current!=Some(t.link.base)};
        }
        if dynamic!=0{
            t.dynamic+=dynamic;t.dynamic_draws+=1;
            t.bad|=instances!=1 || key!=(-1,-1) || current!=Some(t.link.base);
        }
        q.set(Some(t));
    });
}
fn depth_family374_shot_finish(count:(u32,u32)){
    DEPTH_FAMILY374_SHOT.with(|q|{
        if let Some(t)=q.replace(None){
            let exact=!t.bad && t.tile==12408 && t.dynamic==176604 && count.0>0 && count.1==176604
                && t.tile_draws>0 && t.dynamic_draws>0 && (t.mode!=2 || t.tile_draws==1);
            eprintln!("DEPTH_FAMILY374 screenshot mode={} base={:?} family={:?} prefix_draws={} prefix_indices={} stock_dynamic_indices={} stock_dynamic_draws={} tile_lo=385428 tile_hi=397836 tile_indices={} tile_draws={} family_indices={} overlap=false ordered=true exact={exact}",
                t.mode,t.link.base,t.link.tile,count.0,count.1,t.dynamic,t.dynamic_draws,t.tile,t.tile_draws,if t.mode==2{t.tile}else{0});
        }
    });
}

fn tile_region365_mode()->u8{
    if depth_family374_requested(){return if depth_family374_mode()==2{5}else{0};}
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(feature="room-dev") || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || ["OPENANI_QA_LIGHT_SUPPORT369","OPENANI_QA_BATH_ZONE364","OPENANI_QA_BATH_LATE359","OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_ROOM_CLASS362",
                "OPENANI_QA_MIRROR_PASS364","OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_SPEC_SUPPORT353",
                "OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_WARDROBE_ZERO355",
                "OPENANI_QA_MASK351","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_PRESHADER324",
                "OPENANI_QA_COST327","OPENANI_QA_KIND_MASK351","OPENANI_QA_SHADOW_GATHER272",
                "OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_PARALLEL354","OPENANI_PERF_ASYNC_SPECIALISTS357",
                "OPENANI_QA_PROGRAM_CACHE335"].iter().any(|k|std::env::var_os(k).is_some()){return 0;}
        let request=std::env::var("OPENANI_QA_TILE_REGION365");
        // Family369 uses raw same-program control mode1 and exact family mode5.
        // No independent renderer QA route/readback/geometry knobs permitted.
        if matches!(request.as_deref(),Ok("control")|Ok("family369")) &&
            [
                "OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_ASSEMBLY_GROUP","OPENANI_QA_ASSEMBLY_KIND",
                "OPENANI_QA_AVATAR_REUSE271","OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_BATH_CULL122","OPENANI_QA_BATH_LATE359",
                "OPENANI_QA_BATH_SKIP323","OPENANI_QA_BATH_SOLID309","OPENANI_QA_BATH_TEXTILES2","OPENANI_QA_BATH_TILE_COLOR288",
                "OPENANI_QA_BATH_WETHOOK343","OPENANI_QA_BATH_ZONE364","OPENANI_QA_BEDROOM_SOLID293","OPENANI_QA_CEILING183",
                "OPENANI_QA_CINEMA130","OPENANI_QA_COMBINED_KITCHEN","OPENANI_QA_CONTACT_STRENGTH","OPENANI_QA_COST327",
                "OPENANI_QA_COVERAGE366","OPENANI_QA_CURTAIN340","OPENANI_QA_DEPTH268","OPENANI_QA_DESK_LOCAL363",
                "OPENANI_QA_DESK_SKIP308","OPENANI_QA_DESK_SOLID307","OPENANI_QA_DRAW306","OPENANI_QA_DRAW_STATS367",
                "OPENANI_QA_EARLY304","OPENANI_QA_EARLY328","OPENANI_QA_EARLY_DENSE305","OPENANI_QA_ENTRY_COVERAGE287",
                "OPENANI_QA_ENTRY_CULL284","OPENANI_QA_ENTRY_WALL_COLOR286","OPENANI_QA_EXACT_LIQUID127","OPENANI_QA_FLIGHT329",
                "OPENANI_QA_FLIGHT_CULL334","OPENANI_QA_FLIGHT_DEPTH330","OPENANI_QA_FLIGHT_MATERIAL329","OPENANI_QA_GENERIC_EARLY321",
                "OPENANI_QA_HALLWOOD303","OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_HALL_ZONE361","OPENANI_QA_IDLE_PLACEMENT353",
                "OPENANI_QA_KIND_MASK351","OPENANI_QA_KITCHEN_ASSEMBLY281","OPENANI_QA_KITCHEN_COLOR_SKIP_P23","OPENANI_QA_KITCHEN_DEPTH280",
                "OPENANI_QA_KITCHEN_MAIN","OPENANI_QA_KITCHEN_SKIP292","OPENANI_QA_KITCHEN_SOLID290","OPENANI_QA_LATE_DOMAINS367",
                "OPENANI_QA_LIGHTPAYLOAD343","OPENANI_QA_LOCK203","OPENANI_QA_MASK351","OPENANI_QA_MIRROR_CULL301",
                "OPENANI_QA_MIRROR_DEPTH332","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_NO_FRIDGE_LIGHT178","OPENANI_QA_NO_FRIDGE_SPILL186",
                "OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_PARALLEL354","OPENANI_QA_PARALLEL354_STANDALONE","OPENANI_QA_PERF_LEGACY_UNIFORMS",
                "OPENANI_QA_PERF_LIVE_PHONE","OPENANI_QA_PERF_LIVING_DEPTH","OPENANI_QA_PORTAL350","OPENANI_QA_PORTALS",
                "OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_PORTAL_LEGACY","OPENANI_QA_PRESHADER324","OPENANI_QA_PROGRAM_CACHE335",
                "OPENANI_QA_PROG_CACHE335","OPENANI_QA_PROOF_REAL_LATCH","OPENANI_QA_ROOF352","OPENANI_QA_ROOF_SOLID299",
                "OPENANI_QA_ROOM_CLASS362","OPENANI_QA_RUNTIME_FLAVOR282","OPENANI_QA_RUNTIME_FULL297","OPENANI_QA_RUNTIME_NIGHT282",
                "OPENANI_QA_SAMPLERS269","OPENANI_QA_SCREEN_UPLOAD","OPENANI_QA_SHADOW_BOUNDS298","OPENANI_QA_SHADOW_GATHER272",
                "OPENANI_QA_SHADOW_STREAM362","OPENANI_QA_SLICE269","OPENANI_QA_SOC361","OPENANI_QA_SOC361_SHA256",
                "OPENANI_QA_SOFA_DEPTH277","OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_STAGE348","OPENANI_QA_STAGE355",
                "OPENANI_QA_STATIC_DIAG280","OPENANI_QA_TV_DEPTH120","OPENANI_QA_UNIFORM_DEPTH367","OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF",
                "OPENANI_QA_UVCACHE344","OPENANI_QA_VERTEX325","OPENANI_QA_WARDROBE_OCCLUSION273","OPENANI_QA_WARDROBE_PRIMITIVE362",
                "OPENANI_QA_WARDROBE_ZERO355","OPENANI_WC_RADIUS_PACKED","OPENANI_QA_WC_TABLE371"
            ].iter().any(|k|std::env::var_os(*k).is_some()){return 0;}
        match request.as_deref(){
            Ok("control")=>1,Ok("portal")=>2,Ok("upper")=>3,Ok("both")=>4,Ok("family369")=>5,_=>0}
    })
}
fn tile_region365_certified(scene:&interior::Scene)->bool{
    if !bath_assembly351_certified(scene){return false;}
    // Actual raw GLB primitive: x=4.047..6.600, y=0..1.318,
    // z=4.5889997..7.000; uv.x=2.91384..5.04, uv.y=-9.15..1.
    // Pinned VS part0: reject every UV/world tag capable of moving it.
    // Keep the near z=4.59 and z=4.60 thresholds dynamic.
    scene.indices[385428..397836].iter().all(|&j|
        scene.vertices.get(j as usize).is_some_and(|v|
            v.iter().all(|f|f.is_finite()) && v[12]==0. && (v[11]+0.5) as i32==57
                && v[0]>4.04 && v[0]<6.61 && v[1]>-0.01 && v[1]<1.33
                && v[2]>4.58 && v[2]<7.01 && v[6]>2.90 && v[6]<5.06
                && v[7] > -9.16 && v[7]<1.02))
}
fn tile_region365_source(frag:&str,mode:u8)->Option<String>{
    use sha2::{Sha256,Digest};
    eprintln!("TILE_REGION365_ANCHOR_DEBUG input_sha={:x} mode={mode} len={}",Sha256::digest(frag.as_bytes()),frag.len());
    let counts=(frag.matches("flat in int assembly;").count(),frag.matches("flat in int kind;").count());
    if counts!=(1,1){eprintln!("TILE_REGION365_ANCHOR_DEBUG failed dynamic_ids counts={counts:?}");return None;}
    if mode==1{return Some(frag.to_owned());}
    if !matches!(mode,2|3|4){return None;}
    let portal_transport=matches!(mode,2|4);let upper=matches!(mode,3|4);
    let edit=|s:&mut String,a:&str,b:&str|->Option<()>{
        let count=s.matches(a).count();
        let label:String=a.chars().take(156).collect();
        eprintln!("TILE_REGION365_ANCHOR_DEBUG edit count={count} bytes={} anchor={label:?}",a.len());
        if count!=1{return None;}
        *s=s.replacen(a,b,1);Some(())
    };
    let fun=|s:&str,start:&str|->Option<String>{
        let count=s.matches(start).count();
        eprintln!("TILE_REGION365_ANCHOR_DEBUG function count={count} signature={start:?}");
        if count!=1 || !start.ends_with('{'){return None;}
        let i=s.find(start)?;let open=i+start.len()-1;
        // Match actual braces through all final injections, ignoring line and
        // block comments. No whitespace or source-numeric normalization.
        let bytes=s.as_bytes();
        let(mut at,mut nesting,mut comment)=(open,0_i32,0_u8);
        let mut last=None;
        while at<bytes.len(){
            let c=bytes[at];let n=bytes.get(at+1).copied();
            if comment==1{if c==b'\n'{comment=0;}at+=1;continue;}
            if comment==2{if c==b'*' && n==Some(b'/'){comment=0;at+=2;}else{at+=1;}continue;}
            if c==b'/' && n==Some(b'/'){comment=1;at+=2;continue;}
            if c==b'/' && n==Some(b'*'){comment=2;at+=2;continue;}
            if c==b'{'{nesting+=1;}
            else if c==b'}'{
                nesting-=1;
                if nesting==0{last=Some(at+1);break;}
                if nesting<0{return None;}
            }
            at+=1;
        }
        let Some(end)=last else{eprintln!("TILE_REGION365_ANCHOR_DEBUG failed unbalanced signature={start:?}");return None;};
        let old_end=s[i..].find("\n}").map(|e|i+e+2);
        let tail:String=s[i..end].chars().rev().take(96).collect::<Vec<_>>().into_iter().rev().collect();
        eprintln!("TILE_REGION365_ANCHOR_DEBUG extracted signature={start:?} bytes={} old_end_matches={} tail={tail:?}",end-i,old_end==Some(end));
        Some(s[i..end].to_owned())
    };
    let mut out=frag.to_owned();
    if upper{
        let signature="vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){";
        let original=fun(frag,signature)?;let mut local=original.clone();
        edit(&mut local,signature,"vec3 tileLiving365(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){")?;
        // y<1.33 makes smoothstep(2.31,2.68,y) exactly zero.
        // Old soft lobe operands are bounded, denominator >=1.46.
        // Keep original mix arithmetic. No x/right branch specialization.
        edit(&mut local,"float upper=(1.-smoothstep(.015,.055,wallDist))*(1.-smoothstep(.09,.18,abs(n.y)))*smoothstep(2.31,2.68,p.y);","float upper=0.;")?;
        edit(&mut out,&original,&format!("{original}\n{local}"))?;
        // ATELIER180 contact158 may change the final receiver argument.
        // Verify the known complete call form, then change ONLY its callee
        // prefix. Preserve every injected argument and arithmetic expression.
        let call="fill=localLivingLight(world,n,ray,day,shaft,";
        let old_args="mix(visibility.y,1.,receiver));";
        let contact_args="mix(workbenchTop180?max(visibility.y,mix(.88,1.,removedCup180)):visibility.y,1.,receiver));";
        let plain=out.matches(format!("{call}{old_args}").as_str()).count();
        let contact=out.matches(format!("{call}{contact_args}").as_str()).count();
        let prefix_count=out.matches(call).count();
        eprintln!("TILE_REGION365_CALLEE_WITNESS plain={plain} contact180={contact} prefix={prefix_count}");
        if plain+contact!=1 || prefix_count!=1{return None;}
        edit(&mut out,call,"fill=tileLiving365(world,n,ray,day,shaft,")?;
    }
    if portal_transport{
        let signature="vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){";
        let original=fun(frag,signature)?;let mut portal=original.clone();
        edit(&mut portal,signature,"vec3 tilePortals365(vec3 p,vec3 n,float day,float ao){")?;
        // Actual x>4.04, z>4.58. Preserve z>=4.60 threshold and both real
        // bath/entry incoming hall light paths, their falloff and normals.
        edit(&mut portal,"if(p.z<3.){","if(false){")?;
        edit(&mut portal,"if(p.x<4.){","if(false){")?;
        edit(&mut out,&original,&format!("{original}\n{portal}"))?;
        edit(&mut out,"vec3 spillThrough=diffusePortals(world,n,day,visibility.y);",
            "vec3 spillThrough=tilePortals365(world,n,day,visibility.y);")?;
        // transportZone uses a distinct authored seam threshold, preserve it.
        edit(&mut out,"int transportRoom=transportZone(world);","int transportRoom=world.z<4.59?2:3;")?;
        let signature="vec3 transportBounceLite(vec3 p,vec3 n,int zone,float ceiling,float lamp,float ao,vec3 portal){";
        let original=fun(frag,signature)?;let mut bounce=original.clone();
        edit(&mut bounce,signature,"vec3 tileBounceLite365(vec3 p,vec3 n,int zone,float ceiling,float lamp,float ao,vec3 portal){")?;
        // Both rooms2/3 use exact literal +0 opening in original helper.
        // Keep sky multiply, warm/portal terms and arithmetic order.
        edit(&mut bounce,"float opening=zone==0?1.-lights.w:(zone==1?1.-hallCurtain:0.);","float opening=0.;")?;
        edit(&mut out,&original,&format!("{original}\n{bounce}"))?;
        edit(&mut out,"else fill+=transportBounceLite(world,n,transportRoom,ceiling,lamp,visibility.y,spillThrough);",
            "else fill+=tileBounceLite365(world,n,transportRoom,ceiling,lamp,visibility.y,spillThrough);")?;
    }
    Some(out)
}
// Independent draft: static proof only, not linked.
fn family369_tile_source(frag:&str,vert:&str)->Option<String>{
    use sha2::{Digest,Sha256};
    let fsha=format!("{:x}",Sha256::digest(frag.as_bytes()));
    let vsha=format!("{:x}",Sha256::digest(vert.as_bytes()));
    // uniform_depth367_source independently certifies every final kind
    // remap in excluded original part scopes. For raw part0 none match;
    // part183 rail remap does not apply. This family needs no const input.
    if fsha!="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a"
        || vsha!="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef"
        || !uniform_depth367_source(frag,vert)
        || !late_domains367_vert(vert){return None;}
    const RANGES:&[(usize,usize)]=&[
    (78740,79501), // final line 1611
    (79824,80471), // final line 1629
    (80639,81421), // final line 1641
    (81445,81554), // final line 1657
    (81929,82081), // final line 1667
    (82105,82608), // final line 1672
    (82632,83822), // final line 1682
    (83863,84015), // final line 1702
    (87069,87139), // final line 1754
    (87438,87540), // final line 1764
    (87953,90531), // final line 1774
    (90576,90943), // final line 1820
    (90966,91000), // final line 1829
    (91446,91768), // final line 1837
    (91834,93560), // final line 1844
    (93609,93647), // final line 1871
    (93701,93893), // final line 1874
    (93972,94029), // final line 1879
    (94165,94779), // final line 1883
    (94941,95635), // final line 1898
    (95717,96063), // final line 1914
    (96120,96479), // final line 1922
    (96616,96812), // final line 1932
    (97374,97545), // final line 1943
    (97674,97971), // final line 1949
    (98007,98087), // final line 1957
    (98106,98264), // final line 1961
    (98303,98491), // final line 1966
    (98522,98688), // final line 1971
    (98707,98789), // final line 1976
    (98808,100123), // final line 1980
    (100142,103392), // final line 2006
    (103421,105665), // final line 2065
    (105684,105896), // final line 2109
    (105915,106051), // final line 2115
    (106070,106465), // final line 2120
    (106484,106633), // final line 2128
    (106668,106991), // final line 2132
    (107045,109050), // final line 2138
    (109069,128287), // final line 2169
    (128306,129205), // final line 2467
    (129224,129403), // final line 2483
    (129422,129844), // final line 2489
    (129863,130355), // final line 2498
    (130374,130464), // final line 2508
    (130483,130712), // final line 2512
    (130731,130803), // final line 2517
    (130822,130903), // final line 2521
    (131453,131650), // final line 2533
    (131669,131776), // final line 2538
    (131821,132028), // final line 2541
    (132056,132134), // final line 2545
    (132202,132840), // final line 2547
    (132869,132935), // final line 2560
    (132969,134184), // final line 2562
    (134269,134587), // final line 2581
    (134605,135092), // final line 2588
    (135110,136103), // final line 2599
    (136122,136159), // final line 2618
    (136186,136253), // final line 2620
    (136272,136429), // final line 2622
    (136448,136684), // final line 2626
    (138207,138707), // final line 2654
    (138726,140592), // final line 2663
    (140611,141706), // final line 2696
    (141751,143112), // final line 2715
    (144140,145366), // final line 2757
    (145385,146033), // final line 2783
    (146052,146242), // final line 2794
    (146273,146442), // final line 2798
    (146461,146549), // final line 2802
    (146568,146660), // final line 2804
    (146679,147007), // final line 2807
    (147026,147069), // final line 2813
    (147104,147789), // final line 2815
    (147808,147852), // final line 2830
    (148155,148434), // final line 2836
    (149710,149822), // final line 2864
    (150046,151956), // final line 2871
    (152008,152150), // final line 2910
    (152383,153099), // final line 2919
    (153208,153366), // final line 2938
    (153631,153774), // final line 2946
    (158921,159135), // final line 3028
    (159295,159435), // final line 3034
    (159470,159776), // final line 3038
    (159800,159972), // final line 3045
    (160083,160388), // final line 3052
    (163231,163510), // final line 3102
    (167102,167387), // final line 3159
    (168568,168955), // final line 3185
    (173990,174220), // final line 3280
    (187296,187827), // final line 3499
    (198776,199268), // final line 3701
    (201935,202250), // final line 3753
    (202961,203121), // final line 3771
    (203801,204290), // final line 3783
    (204626,205040), // final line 3797
    (205369,205682), // final line 3811
    (205756,206143), // final line 3817
    (206188,207157), // final line 3824
    (208332,208736), // final line 3858
    (208914,210330), // final line 3870
    (210538,210726), // final line 3900
    (213563,213900), // final line 3943
    (214724,216022), // final line 3960
    (216150,218670), // final line 3987
    (228195,228468), // final line 4197
    (228487,228632), // final line 4203
    (228785,229880), // final line 4207
    (230229,230876), // final line 4232
    (231028,231181), // final line 4247
    (231481,231810), // final line 4254
    (231867,232298), // final line 4263
    (232350,233097), // final line 4271
    (233517,234135), // final line 4289
    (234189,234613), // final line 4301
    (234708,235059), // final line 4310
    (235083,235351), // final line 4318
    (235539,235784), // final line 4324
    (236102,238345), // final line 4335
    (238490,238827), // final line 4373
    (241232,242199), // final line 4418
    ];
    let mut out=frag.to_owned();
    for &(lo,hi) in RANGES.iter().rev(){
        if !out.is_char_boundary(lo)||!out.is_char_boundary(hi)||lo>=hi{return None;}
        out.replace_range(lo..hi,"");
    }
    if format!("{:x}",Sha256::digest(out.as_bytes()))!="44c2d0a57e9d3ca5bc4b7e83f2984b17bb04e9970cc6f11c6df9fd9acf3e6402"{return None;}
    eprintln!("FAMILY369 source tile=0/57 bodies={} removed_bytes={} dynamic_ids=true exact_final=true",RANGES.len(),frag.len()-out.len());
    Some(out)
}

// QA-only, exact WC table prologue elimination. No ordinary path changes.
const WC_TABLE371_BITS:[u32;264]=[
    0x3e89374c,0x3e947ae1,0x3ea04189,0x3eaa7efa,0x3eb43958,0x3ebf7cee,0x3eca3d71,0x3ed2f1aa,
    0x3d8fe154,0x3d924d90,0x3d992535,0x3da42d8c,0x3db23ee2,0x3dc10518,0x3dcbc9cd,0x3dcf7fd0,
    0x3dceffe3,0x3dcf7b18,0x3dcbc0e4,0x3dc0fb22,0x3db2367e,0x3da42a67,0x3d99218a,0x3d924d0a,
    0x3d8fe154,0x3d924745,0x3d98f367,0x3da3c537,0x3db1904b,0x3dbff045,0x3dca5ce6,0x3dcddf87,
    0x3dcd5497,0x3dcddacf,0x3dca53fc,0x3dbfe5c9,0x3db187e8,0x3da3bf72,0x3d98efbb,0x3d924745,
    0x3db5f3d8,0x3db9a522,0x3dc3d46b,0x3dd47b67,0x3deab68d,0x3e01cfff,0x3e0c01a3,0x3e104f2b,
    0x3e10624e,0x3e104f2b,0x3e0c01a3,0x3e01cfff,0x3deab68d,0x3dd47b67,0x3dc3d46b,0x3db9a522,
    0x3db5f3d8,0x3db81b65,0x3dbf327b,0x3dcab4fa,0x3dd91601,0x3de7e282,0x3df20536,0x3df4bc6a,
    0x3df3b646,0x3df4bc6a,0x3df20536,0x3de7e282,0x3dd91601,0x3dcab4fa,0x3dbf327b,0x3db81b65,
    0x3dd66623,0x3ddad96a,0x3de6f04a,0x3dfaafff,0x3e0a5721,0x3e18ba84,0x3e244fa0,0x3e28f4f9,
    0x3e28f9b1,0x3e28ff32,0x3e245565,0x3e18d152,0x3e0a69be,0x3dfab756,0x3de6f9ba,0x3ddadb83,
    0x3dd6640a,0x3dd8b0d1,0x3de04c8c,0x3decc78f,0x3dfc304d,0x3e05a858,0x3e0a875d,0x3e0b9735,
    0x3e0ad3e9,0x3e0b97ff,0x3e0a8e71,0x3e05b4ee,0x3dfc5c57,0x3decdc87,0x3de060fe,0x3dd8b3f6,
    0x3df29aa2,0x3df7ba67,0x3e02c062,0x3e0df82b,0x3e1ca42b,0x3e2cb7d4,0x3e397204,0x3e3e6afd,
    0x3e3e5bc8,0x3e3e72da,0x3e397742,0x3e2cc9a7,0x3e1cb1cd,0x3e0dfb0d,0x3e02c40d,0x3df7bc7f,
    0x3df29889,0x3df50657,0x3dfd1d47,0x3e0534bd,0x3e0d5b68,0x3e150939,0x3e19bdc7,0x3e1a871a,
    0x3e1995ab,0x3e1a87a0,0x3e19cae2,0x3e151a87,0x3e0d6b66,0x3e054153,0x3dfd2d88,0x3df50764,
    0x3e06b335,0x3e099525,0x3e1144cc,0x3e1dc3bd,0x3e2e075f,0x3e3fb54a,0x3e4d8666,0x3e52ce46,
    0x3e52ac32,0x3e52d01c,0x3e4d8a55,0x3e3fb97c,0x3e2e0a85,0x3e1dc5d6,0x3e114595,0x3e099568,
    0x3e06b2f2,0x3e07ef5b,0x3e0c3e32,0x3e13482c,0x3e1be059,0x3e23a53c,0x3e283127,0x3e28afc4,
    0x3e279af2,0x3e28b0d1,0x3e28344c,0x3e23a96d,0x3e1be447,0x3e134b0e,0x3e0c404a,0x3e07f024,
    0x3e1067cf,0x3e1374bc,0x3e1ba626,0x3e28f29d,0x3e3a5e78,0x3e4d5a5c,0x3e5c432d,0x3e620a31,
    0x3e61e8e6,0x3e6202da,0x3e5c40d1,0x3e4d4995,0x3e3a51a0,0x3e28f084,0x3e1ba344,0x3e137436,
    0x3e106898,0x3e11dabe,0x3e16b2af,0x3e1e9b7c,0x3e2847f5,0x3e315593,0x3e36d15b,0x3e37aa69,
    0x3e368901,0x3e37aa26,0x3e36c8b4,0x3e31461b,0x3e283e42,0x3e1e8f6d,0x3e16aad2,0x3e11da38,
    0x3e179852,0x3e1aba38,0x3e233e79,0x3e3112fd,0x3e434d6a,0x3e574fb5,0x3e6742dd,0x3e6d8c2a,
    0x3e6d7d39,0x3e6d8b61,0x3e674107,0x3e574de0,0x3e434c1b,0x3e3111f1,0x3e233e36,0x3e1aba38,
    0x3e179896,0x3e193f6c,0x3e1eb3dd,0x3e278e9f,0x3e327b70,0x3e3d23d5,0x3e43f706,0x3e45692b,
    0x3e4451b9,0x3e4568a5,0x3e43f5b6,0x3e3d21ff,0x3e32799a,0x3e278d50,0x3e1eb2d1,0x3e193f29,
    0x3e24fb12,0x3e2839ce,0x3e313661,0x3e3f8940,0x3e526dce,0x3e66b0d9,0x3e767019,0x3e7c5fc0,
    0x3e7be76d,0x3e7c6046,0x3e7670e3,0x3e66b1a3,0x3e526e98,0x3e3f89c6,0x3e3136a4,0x3e283a11,
    0x3e24fb12,0x3e2705c9,0x3e2d8e43,0x3e37e3d2,0x3e44912a,0x3e5148bb,0x3e5994e2,0x3e5b7bf2,
    0x3e5a69be,0x3e5b7c35,0x3e599525,0x3e5148fe,0x3e4491f3,0x3e37e3d2,0x3e2d8ec9,0x3e27060c
];
// WC391 is restricted to the already-audited private normal overview
// fixture. The ordinary renderer, specialist count, and legacy flags remain
// untouched. Only the exact paid base raw pair may use the WC table rewrite.
// Separate private 387-bundle proof; exact WC raw/final source and IL guards
// stay unchanged below. Do not use the cutaway or enable unrelated experiments.
fn normal_wc391_mode()->u8{
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||{
        let mode=match std::env::var("OPENANI_PERF_NORMAL_WC391").as_deref(){
            Ok("control")=>1,Ok("on")=>2,_=>0,
        };
        if mode==0 || !cfg!(all(feature="room-dev",target_os="windows"))
            || !static_warm382_enabled() || overview390_enabled() || !async_cache358_on()
            || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
            || std::env::var("OPENANI_SOLID_SHADER").as_deref()!=Ok("1")
            || std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()!=Ok("audited271")
            || std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()!=Ok("control")
            || std::env::var("OPENANI_PERF_FACE_EMIT386").as_deref()!=Ok("fast")
            || std::env::var("OPENANI_PERF_FACE_EMIT386_PROMOTE").as_deref()!=Ok("1")
            || std::env::var("OPENANI_PERF_PARALLEL_ASSETS377").as_deref()!=Ok("3")
            || std::env::var("OPENANI_PERF_ATLAS_RGB8_TRANSPORT384").as_deref()!=Ok("on")
            || std::env::vars_os().any(|(k,_)|k.to_str().is_some_and(|k|
                k.starts_with("OPENANI_QA_") && !["OPENANI_QA_AVATAR_REUSE271","OPENANI_QA_AVATAR_CPU271"].contains(&k)))
            || ["OPENANI_WC_RADIUS_PACKED","OPENANI_PERF_PARTPACK385",
                "OPENANI_PERF_ASYNC_CACHE_BATCH385","OPENANI_PERF_OVERVIEW_WC391",
                "OPENANI_PERF_FIRST_USE360","OPENANI_PERF_STAGGER_FIRST_USE360"].iter().any(|k|std::env::var_os(k).is_some())
        {return 0;}
        // Only the already-authorized normal private play path or isolated
        // passive proof slots in the lab. No canonical active edits here.
        let private_proof=std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
            && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
            && std::env::current_exe().ok().is_some_and(|e|{
                let Some(slot)=e.parent()else{return false};let Some(run)=slot.parent()else{return false};
                let Some(parent)=run.parent()else{return false};
                let tag=run.file_name().and_then(|n|n.to_str()).and_then(|n|n.strip_prefix("StaticPrewarm382-"));
                e.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe")
                    && slot.file_name().is_some_and(|n|n=="Preview356")
                    && tag.is_some_and(|n|n.len()==32&&n.bytes().all(|b|b.is_ascii_hexdigit()))
                    && parent.canonicalize().ok()==std::path::Path::new(r"X:\OfflineQA\Performance280-Lab\Proof").canonicalize().ok()
            });
        if !private_proof && !static_warm382_play_enabled(){return 0;}
        eprintln!("NORMAL_WC391 gate mode={mode} passive={private_proof} exact_bundle_requested=true");
        mode
    })
}
static NORMAL_WC391_DRAW:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn overview_wc391_mode()->u8{
    let normal=normal_wc391_mode();
    if normal!=0{return normal;}
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||{
        let mode=match std::env::var("OPENANI_PERF_OVERVIEW_WC391").as_deref(){
            Ok("control")=>1,Ok("on")=>2,_=>0,
        };
        if mode==0 || !overview390_enabled() || !async_cache358_on()
            || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
            || std::env::var("OPENANI_SOLID_SHADER").as_deref()!=Ok("1")
            || std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()!=Ok("audited271")
            || std::env::vars_os().any(|(k,_)|k.to_str().is_some_and(|k|
                k.starts_with("OPENANI_QA_") && !["OPENANI_QA_AVATAR_REUSE271","OPENANI_QA_AVATAR_CPU271"].contains(&k)))
            || ["OPENANI_WC_RADIUS_PACKED","OPENANI_PERF_FACE_EMIT386","OPENANI_PERF_PARTPACK385",
                "OPENANI_PERF_PARALLEL_ASSETS377","OPENANI_PERF_ATLAS_RGB8_TRANSPORT384",
                "OPENANI_PERF_ASYNC_CACHE_BATCH385","OPENANI_PERF_STATIC_PREWARM382_PLAY"].iter().any(|k|std::env::var_os(k).is_some())
        {return 0;}
        eprintln!("OVERVIEW_WC391 gate mode={mode} private=true stock_async_routes=26");
        mode
    })
}
const WC391_BASE_RAW:&str="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a";
const WC391_ON_RAW:&str="31490efa1772cd10593caf104a291cd8efd4b1c8a46452e497faf8da40a9d301";
const WC391_VERTEX_RAW:&str="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef";
fn overview_wc391_pair(vertex:&str,fragment:&str)->Option<bool>{
    use sha2::{Digest,Sha256};
    if overview_wc391_mode()==0 || format!("{:x}",Sha256::digest(vertex.as_bytes()))!=WC391_VERTEX_RAW{return None;}
    let raw=format!("{:x}",Sha256::digest(fragment.as_bytes()));
    if raw==WC391_BASE_RAW {Some(false)} else if raw==WC391_ON_RAW {Some(true)} else {None}
}
fn wc_table371_mode()->u8{
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||{
        if !cfg!(all(feature="room-dev",target_os="windows")) || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || [
            "OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_PERF_PREVIEW_CACHE356","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_ASSEMBLY_GROUP",
            "OPENANI_QA_ASSEMBLY_KIND","OPENANI_QA_AVATAR_REUSE271","OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_BATH_CULL122",
            "OPENANI_QA_BATH_LATE359","OPENANI_QA_BATH_SKIP323","OPENANI_QA_BATH_SOLID309","OPENANI_QA_BATH_TEXTILES2",
            "OPENANI_QA_BATH_TILE_COLOR288","OPENANI_QA_BATH_WETHOOK343","OPENANI_QA_BATH_ZONE364","OPENANI_QA_BEDROOM_SOLID293",
            "OPENANI_QA_CEILING183","OPENANI_QA_CINEMA130","OPENANI_QA_COMBINED_KITCHEN","OPENANI_QA_CONTACT_STRENGTH",
            "OPENANI_QA_COST327","OPENANI_QA_COVERAGE366","OPENANI_QA_CURTAIN340","OPENANI_QA_DEPTH268",
            "OPENANI_QA_DESK_LOCAL363","OPENANI_QA_DESK_SKIP308","OPENANI_QA_DESK_SOLID307","OPENANI_QA_DRAW306",
            "OPENANI_QA_DRAW_STATS367","OPENANI_QA_EARLY304","OPENANI_QA_EARLY328","OPENANI_QA_EARLY_DENSE305",
            "OPENANI_QA_ENTRY_COVERAGE287","OPENANI_QA_ENTRY_CULL284","OPENANI_QA_ENTRY_WALL_COLOR286","OPENANI_QA_EXACT_LIQUID127",
            "OPENANI_QA_FLIGHT329","OPENANI_QA_FLIGHT_CULL334","OPENANI_QA_FLIGHT_DEPTH330","OPENANI_QA_FLIGHT_MATERIAL329",
            "OPENANI_QA_GENERIC_EARLY321","OPENANI_QA_HALLWOOD303","OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_HALL_ZONE361",
            "OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_KIND_MASK351","OPENANI_QA_KITCHEN_ASSEMBLY281","OPENANI_QA_KITCHEN_COLOR_SKIP_P23",
            "OPENANI_QA_KITCHEN_DEPTH280","OPENANI_QA_KITCHEN_MAIN","OPENANI_QA_KITCHEN_SKIP292","OPENANI_QA_KITCHEN_SOLID290",
            "OPENANI_QA_LATE_DOMAINS367","OPENANI_QA_LIGHTPAYLOAD343","OPENANI_QA_LIGHT_SUPPORT369","OPENANI_QA_LOCK203","OPENANI_QA_MASK351",
            "OPENANI_QA_MIRROR_CULL301","OPENANI_QA_MIRROR_DEPTH332","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_NO_FRIDGE_LIGHT178",
            "OPENANI_QA_NO_FRIDGE_SPILL186","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_PARALLEL354","OPENANI_QA_PARALLEL354_STANDALONE",
            "OPENANI_QA_PERF_LEGACY_UNIFORMS","OPENANI_QA_PERF_LIVE_PHONE","OPENANI_QA_PERF_LIVING_DEPTH","OPENANI_QA_PORTAL350",
            "OPENANI_QA_PORTALS","OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_PORTAL_LEGACY","OPENANI_QA_PRESHADER324",
            "OPENANI_QA_PROGRAM_CACHE335","OPENANI_QA_PROG_CACHE335","OPENANI_QA_PROOF_REAL_LATCH","OPENANI_QA_ROOF352",
            "OPENANI_QA_ROOF_SOLID299","OPENANI_QA_ROOM_CLASS362","OPENANI_QA_RUNTIME_FLAVOR282","OPENANI_QA_RUNTIME_FULL297",
            "OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_SAMPLERS269","OPENANI_QA_SCREEN_UPLOAD","OPENANI_QA_SHADOW_BOUNDS298",
            "OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_SHADOW_STREAM362","OPENANI_QA_SLICE269","OPENANI_QA_SOC361",
            "OPENANI_QA_SOC361_SHA256","OPENANI_QA_SOFA_DEPTH277","OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_STAGE348",
            "OPENANI_QA_STAGE355","OPENANI_QA_STATIC_DIAG280","OPENANI_QA_TILE_REGION365","OPENANI_QA_TV_DEPTH120",
            "OPENANI_QA_UNIFORM_DEPTH367","OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF","OPENANI_QA_UVCACHE344","OPENANI_QA_VERTEX325",
            "OPENANI_QA_WARDROBE_OCCLUSION273","OPENANI_QA_WARDROBE_PRIMITIVE362","OPENANI_QA_WARDROBE_ZERO355","OPENANI_WC_RADIUS_PACKED"
            ].iter().any(|k|std::env::var_os(*k).is_some()){return 0;}
        match std::env::var("OPENANI_QA_WC_TABLE371").as_deref(){Ok("control")=>1,Ok("on")=>2,_=>0}
    })
}
fn wc_table371_source(fragment:&str)->Option<String>{
    const OLD:&str=r###"const float wcHeight258[8]=float[8](0.2680, 0.2900, 0.3130, 0.3330, 0.3520, 0.3740, 0.3950, 0.4120);
const float wcRadius258[256]=float[256](0.070254, 0.071437, 0.074778, 0.080165, 0.087034, 0.094248, 0.099506, 0.101318, 0.101074, 0.101309, 0.099489, 0.094229, 0.087018, 0.080159, 0.074771, 0.071436, 0.070254, 0.071425, 0.074683, 0.079966, 0.086701, 0.093720, 0.098810, 0.100524, 0.100259, 0.100515, 0.098793, 0.093700, 0.086685, 0.079955, 0.074676, 0.071425, 0.088844, 0.090647, 0.095620, 0.103751, 0.114606, 0.126770, 0.136725, 0.140927, 0.141000, 0.140927, 0.136725, 0.126770, 0.114606, 0.103751, 0.095620, 0.090647, 0.088844, 0.089896, 0.093358, 0.098978, 0.105999, 0.113225, 0.118174, 0.119500, 0.119000, 0.119500, 0.118174, 0.113225, 0.105999, 0.098978, 0.093358, 0.089896, 0.104687, 0.106860, 0.112763, 0.122406, 0.135098, 0.149149, 0.160460, 0.164997, 0.165015, 0.165036, 0.160482, 0.149236, 0.135169, 0.122420, 0.112781, 0.106864, 0.104683, 0.105806, 0.109521, 0.115615, 0.123139, 0.130525, 0.135282, 0.136319, 0.135574, 0.136322, 0.135309, 0.130573, 0.123223, 0.115655, 0.109560, 0.105812, 0.118459, 0.120961, 0.127687, 0.138642, 0.152970, 0.168670, 0.181099, 0.185955, 0.185897, 0.185985, 0.181119, 0.168738, 0.153022, 0.138653, 0.127701, 0.120965, 0.118455, 0.119641, 0.123591, 0.130084, 0.138044, 0.145543, 0.150138, 0.150906, 0.149985, 0.150908, 0.150188, 0.145609, 0.138105, 0.130132, 0.123622, 0.119643, 0.131543, 0.134358, 0.141864, 0.154067, 0.169950, 0.187215, 0.200708, 0.205865, 0.205735, 0.205872, 0.200723, 0.187231, 0.169962, 0.154075, 0.141867, 0.134359, 0.131542, 0.132749, 0.136956, 0.143830, 0.152223, 0.159810, 0.164250, 0.164733, 0.163677, 0.164737, 0.164262, 0.159826, 0.152238, 0.143841, 0.136964, 0.132752, 0.141021, 0.144000, 0.152001, 0.164988, 0.182001, 0.200540, 0.215100, 0.220742, 0.220615, 0.220714, 0.215091, 0.200476, 0.181952, 0.164980, 0.151990, 0.143998, 0.141024, 0.142436, 0.147166, 0.154890, 0.164337, 0.173178, 0.178533, 0.179361, 0.178257, 0.179360, 0.178500, 0.173119, 0.164300, 0.154844, 0.147136, 0.142434, 0.148042, 0.151101, 0.159418, 0.172924, 0.190725, 0.210265, 0.225841, 0.231980, 0.231923, 0.231977, 0.225834, 0.210258, 0.190720, 0.172920, 0.159417, 0.151101, 0.148043, 0.149656, 0.154983, 0.163630, 0.174299, 0.184707, 0.191372, 0.192784, 0.191718, 0.192782, 0.191367, 0.184700, 0.174292, 0.163625, 0.154979, 0.149655, 0.161114, 0.164283, 0.173059, 0.187047, 0.205497, 0.225284, 0.240662, 0.246459, 0.246000, 0.246461, 0.240665, 0.225287, 0.205500, 0.187049, 0.173060, 0.164284, 0.161114, 0.163108, 0.169488, 0.179580, 0.191960, 0.204379, 0.212482, 0.214340, 0.213294, 0.214341, 0.212483, 0.204380, 0.191963, 0.179580, 0.169490, 0.163109);
float wcRim258(float y,float a){
    float u=fract(a*.159154943+1.)*32.;
    int i=int(floor(u));int j=(i+1)%32;
    int k=0;
    for(int z=1;z<7;++z) if(y>=wcHeight258[z]) k=z;
    float w=clamp((y-wcHeight258[k])/(wcHeight258[k+1]-wcHeight258[k]),0.,1.);
    return mix(mix(wcRadius258[k*32+i],wcRadius258[k*32+j],fract(u)),
               mix(wcRadius258[(k+1)*32+i],wcRadius258[(k+1)*32+j],fract(u)),w);
}"###;
    const NEW:&str=r###"uniform vec4 wcTable371[66];
float wcHeightFetch371(int index){
    return wcTable371[index / 4][index % 4];
}
float wcRadiusFetch371(int index){
    int k=index+8;
    return wcTable371[k / 4][k % 4];
}
float wcRim258(float y,float a){
    float u=fract(a*.159154943+1.)*32.;
    int i=int(floor(u));int j=(i+1)%32;
    int k=0;
    for(int z=1;z<7;++z) if(y>=wcHeightFetch371(z)) k=z;
    float w=clamp((y-wcHeightFetch371(k))/(wcHeightFetch371(k+1)-wcHeightFetch371(k)),0.,1.);
    return mix(mix(wcRadiusFetch371(k*32+i),wcRadiusFetch371(k*32+j),fract(u)),
               mix(wcRadiusFetch371((k+1)*32+i),wcRadiusFetch371((k+1)*32+j),fract(u)),w);
}"###;
    if fragment.matches(OLD).count()!=1
        || fragment.contains("wcTable371")
        || fragment.matches("wcHeight258").count()!=OLD.matches("wcHeight258").count()
        || fragment.matches("wcRadius258").count()!=OLD.matches("wcRadius258").count(){return None;}
    Some(fragment.replacen(OLD,NEW,1))
}
// Read only driver-returned program binary. ASCII NVIDIA internal IR
// is vendor-specific diagnostic, not hardware SASS or register allocation.
unsafe fn wc_table371_il(gl:&glow::Context,program:glow::Program)->Option<(usize,usize)>{
    use sha2::{Digest,Sha256};
    let bin=gl.get_program_binary(program)?;
    if bin.format!=0x8e21||bin.buffer.is_empty()||bin.buffer.len()>16*1024*1024{return None;}
    let magic=b"!!NVfp5.0";
    let mut hits=bin.buffer.windows(magic.len()).enumerate().filter(|(_,w)|*w==magic);
    let lo=hits.next()?.0;
    if hits.next().is_some(){return None;}
    let bytes=&bin.buffer[lo..];
    let marker=b"\nEND\n";
    let hi=bytes.windows(marker.len()).position(|w|w==marker)?+marker.len();
    let il=std::str::from_utf8(&bytes[..hi]).ok()?;
    let mut stores=Vec::new();
    let mut prefix=0;
    for line in il.lines(){
        if ["IF","BRA","CAL","LOOP","REP","KIL"].iter().any(|x|line.starts_with(*x)){break;}
        if !line.starts_with("MOV.F lmem"){continue;}
        prefix+=1;
        let (_,rhs)=line.split_once(", {")?;
        let (val,_)=rhs.split_once(',')?;
        let v=val.parse::<f32>().ok()?;
        stores.push(v.to_bits());
    }
    let wc=stores.windows(264).filter(|w|*w==WC_TABLE371_BITS.as_slice()).count();
    eprintln!("WC_TABLE371 il program={program:?} format=0x8e21 bytes={} binary_sha={:x} preflow_lmem_mov={} exact_wc264_sequences={wc} intermediate_only=true",
        bin.buffer.len(),Sha256::digest(&bin.buffer),prefix);
    Some((prefix,wc))
}
unsafe fn wc_table371_uniforms(gl:&glow::Context,program:glow::Program)->Option<usize>{
    // Preserve current program and verify every vector lane read back.
    // If linker eliminated the entire WC path, all 66 array locations
    // are absent; no active table need be written.
    let slots:Vec<_>=(0..66).map(|i|gl.get_uniform_location(program,&format!("wcTable371[{i}]"))).collect();
    let present=slots.iter().filter(|x|x.is_some()).count();
    if present==0 && gl.get_uniform_location(program,"wcTable371").is_none(){return Some(0);}
    if present!=66{return None;}
    let prev=gl.get_parameter_program(glow::CURRENT_PROGRAM);
    let data:Vec<f32>=WC_TABLE371_BITS.iter().map(|&x|f32::from_bits(x)).collect();
    gl.use_program(Some(program));
    coverage467::uniform_4_f32_slice(gl,program,slots[0].as_ref(),&data);
    let exact=slots.iter().zip(WC_TABLE371_BITS.chunks_exact(4)).all(|(loc,want)|{
        let mut got=[0.0;4];
        let Some(loc)=loc.as_ref()else{return false;};
        gl.get_uniform_f32(program,loc,&mut got);
        got.iter().zip(want.iter()).all(|(a,b)|a.to_bits()==*b)
    });
    gl.use_program(prev);
    if !exact || gl.get_error()!=glow::NO_ERROR{return None;}
    Some(264)
}

fn bath_late359_on()->bool{
    cfg!(feature="room-dev") && super::super::small346()
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
        && (std::env::var("OPENANI_QA_BATH_LATE359").as_deref()==Ok("1") || tile_region365_mode()!=0)
        && !bath_assembly351_on()
}
fn bath_late359_source(frag:&str)->Option<String>{
    // This branch only describes assembly 103 beverage cans, never part 0 tiles.
    // Keep every pre-lighting/tile arithmetic instruction and both flat varyings.
    let old="    if(assembly==103 && uv.x>.5 && uv.x<14.5 && uv.y>=13.99 && uv.y<15.30){";
    if frag.matches(old).count()!=1
        || frag.matches("flat in int assembly;").count()!=1
        || frag.matches("flat in int kind;").count()!=1
        || frag.find(old)?<=frag.find("}else if(kind==57){")? {return None;}
    Some(frag.replacen(old,"    if(false){ // BATH_LATE359 certified unrelated can finish",1))
}
fn bath_assembly351_certified(scene:&interior::Scene)->bool{
    // Draw337 exact main-eye BathShell primitive 0 (tile), 12,408 ordered indices.
    // Preserve the original vertex shader and all dynamic kind / texture gradients.
    let (lo,hi)=(385428_i32,397836_i32);
    if !scene.exact_static280 || hi>scene.opaque || hi as usize>scene.indices.len(){return false;}
    let mut start=0; let mut found=false;
    for sec in &scene.sections {
        if start==lo && sec.end==448248 && sec.bath_solid309
            && sec.bath_mirror && sec.wing==interior::BATH
            && sec.piece.is_none() && !sec.panorama && !sec.stock {
            found=true;break;
        }
        start=sec.end;
    }
    found && scene.indices[lo as usize..hi as usize].iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|
        v[12]==0. && (v[11]+0.5) as i32==57 && v.iter().all(|x|x.is_finite())))
}
fn actor_loop360_on()->bool{
    cfg!(feature="room-dev") && super::super::small346()
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
        && std::env::var("OPENANI_QA_ACTOR_LOOP360").as_deref()==Ok("1")
        && std::env::var("OPENANI_QA_COMPACT347").as_deref()==Ok("1")
        && std::env::var("OPENANI_QA_COMPACT349").as_deref()==Ok("1")
        && ["OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_MASK351","OPENANI_QA_KIND_MASK351",
            "OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_BATH_LATE359",
            "OPENANI_QA_COST327","OPENANI_QA_STAGE348","OPENANI_QA_PRESHADER324",
            "OPENANI_QA_RUNTIME_NIGHT282","OPENANI_WC_RADIUS_PACKED"]
            .iter().all(|k|std::env::var_os(*k).is_none())
}
fn actor_loop360_source(source:&str)->Option<String>{
    let header="float actorShadow(vec3 at,vec3 normal){";
    let old="    for(int y=-1;y<=1;++y){\n        for(int x=-1;x<=1;++x){\n            float d=textureLod(actorDepth,q.xy+vec2(x,y)*spread,0.).r;\n            float gap=(q.z-d)*span;\n            if(d<.99999) shadow+=smoothstep(.001,.012,gap)*(1.-smoothstep(.38,3.1,gap));\n        }\n    }";
    if source.matches(header).count()!=1 || source.matches(old).count()!=1 || source.contains("actorKernelRadius360") {return None;}
    let lo=source.find(header)?;let at=source.find(old)?;let hi=source[lo..].find("\n}")?+lo;
    if !(lo<at && at+old.len()<hi){return None;}
    // Uniform is always exactly one at main-eye route upload. The loop keeps
    // y/x iteration order, all nine original textureLod taps and additions.
    let adjusted=old.replacen("y=-1;y<=1","y=-actorKernelRadius360;y<=actorKernelRadius360",1)
                    .replacen("x=-1;x<=1","x=-actorKernelRadius360;x<=actorKernelRadius360",1);
    Some(source.replacen(header,&format!("uniform int actorKernelRadius360;\n{header}"),1).replacen(old,&adjusted,1))
}
const PAIRED353_TAG:&str="// PAIRED353 HALL";
fn paired353_on()->bool{
    cfg!(feature="room-dev") && super::super::small346()
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_PAIRED_LIGHT353").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_QA_IDLE_PLACEMENT353").is_none() 
         && std::env::var_os("OPENANI_QA_SPEC_SUPPORT353").is_none()
        && std::env::var_os("OPENANI_QA_COST327").is_none()
        && std::env::var_os("OPENANI_QA_STAGE348").is_none()
        && std::env::var_os("OPENANI_QA_PRESHADER324").is_none()
        && std::env::var_os("OPENANI_QA_SHADOW_BOUNDS298").is_none()
        && std::env::var_os("OPENANI_WC_RADIUS_PACKED").is_none()
        && mask351_mode()==0
}
fn paired353_rewrite(src:&str,shared:&str)->Result<String,String>{
    const PENDANT:&str=r#"float pendant(vec3 d,vec3 n){
    float r2=dot(d,d);
    float nd=dot(n,d)*inversesqrt(max(r2,.0001));
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    return band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
}"#;
    const FIXTURE:&str=r#"float fixtureGlint(vec3 n,vec3 view,vec3 d){
    float r2=dot(d,d);
    return glint(n,view,d*inversesqrt(max(r2,.0001)))/(1.+.22*r2);
}"#;
    const HEADER:&str="vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){";
    const END:&str=r#"    return ambient+warm*(.184*power+pool*(.70+.30*ao))*adapt;
}"#;
    const DIRECT:&str=r#"        if(zones.x>0.) pool+=zones.x*(1.34*pendant(loungeKey-p,n)+.81*pendant(loungeDoor-p,n));
        if(zones.y>0.){
            pool+=zones.y*(1.08*pendant(kitchenTable-p,n)+.76*pendant(kitchenEnd-p,n));
            pool+=zones.y*.53*counterLight(p,n);
        }"#;
    const DIRECT_NEW:&str=r#"        if(zones.x>0.){
            float sa353,sb353;
            float a353=pairedPendant353(loungeKey-p,n,view353,reflect353,sa353);
            float b353=pairedPendant353(loungeDoor-p,n,view353,reflect353,sb353);
            pool+=zones.x*(1.34*a353+.81*b353);
            if(reflect353) shine353+=zones.x*(sa353+.72*sb353);
        }
        if(zones.y>0.){
            float sa353,sb353;
            float a353=pairedPendant353(kitchenTable-p,n,view353,reflect353,sa353);
            float b353=pairedPendant353(kitchenEnd-p,n,view353,reflect353,sb353);
            pool+=zones.y*(1.08*a353+.76*b353);
            if(reflect353) shine353+=zones.y*(sa353+.77*sb353);
            pool+=zones.y*.53*counterLight(p,n);
        }"#;
    const HELPER:&str=r#"float pairedPendant353(vec3 d,vec3 n,vec3 v,bool reflect353,out float shine353){
    float r2=dot(d,d);
    float inv353=inversesqrt(max(r2,.0001));
    // Keep diffuse dot before scaling, specular dot after vector scaling.
    float nd=dot(n,d)*inv353;
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    float diffuse353=band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
    shine353=0.;
    if(reflect353) shine353=glint(n,v,d*inv353)/(1.+.22*r2);
    return diffuse353;
}"#;
    const HEADER_NEW:&str=r#"vec3 localLivingLight353(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao,vec3 view353,bool reflect353,out float shine353){
    shine353=0.;"#;
    const FILL:&str="        fill=localLivingLight(world,n,ray,day,shaft,mix(visibility.y,1.,receiver));";
    const FILL_NEW:&str=r#"        float pairedShine353=0.;
        if(world.x>4.) fill=localLivingLight(world,n,ray,day,shaft,mix(visibility.y,1.,receiver));
        else fill=localLivingLight353(world,n,ray,day,shaft,mix(visibility.y,1.,receiver),view,polished,pairedShine353);"#;
    const SPEC:&str=r#"                if(zones.x>0.) shine+=zones.x*(fixtureGlint(n,view,loungeKey-world)
                    +.72*fixtureGlint(n,view,loungeDoor-world));
                if(zones.y>0.) shine+=zones.y*(fixtureGlint(n,view,kitchenTable-world)
                    +.77*fixtureGlint(n,view,kitchenEnd-world));"#;
    let shared_lf=shared.replace("\r\n","\n");
    if shared_lf.matches(PENDANT).count()!=1
        || [FIXTURE,HEADER,END,DIRECT,FILL,SPEC].iter().any(|&a|src.matches(a).count()!=1){
        return Err("PAIRED353 exact source anchor changed".into());
    }
    let lo=src.find(HEADER).ok_or("PAIRED353 header missing")?;
    let hi=src.find(END).ok_or("PAIRED353 end missing")?+END.len();
    if hi<=lo || hi-lo>7000 || src[lo..hi].matches(DIRECT).count()!=1{
        return Err("PAIRED353 unexpected function scope".into());
    }
    let clone=src[lo..hi].replacen(HEADER,HEADER_NEW,1).replacen(DIRECT,DIRECT_NEW,1);
    // Original localLivingLight is retained verbatim for entry, bath, reveal,
    // actor overlays and all other callsites. No cross-frame intermediates.
    let expanded=src.replacen(END,&format!("{END}\n{HELPER}\n{clone}"),1);
    let transformed=expanded.replacen(FILL,FILL_NEW,1).replacen(SPEC,"                shine=pairedShine353;",1);
    if transformed.matches("pairedShine353").count()!=3{
        return Err("PAIRED353 unexpected main consumption".into());
    }
    Ok(transformed)
}
fn generic_early321()->bool{
    if candidate329_on(){return true;}
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_GENERIC_EARLY321").as_deref()==Ok("1"))
}
fn specialize340_mode()->u8 {
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    if !cfg!(feature="room-dev") {return 0;}
    *MODE.get_or_init(|| {
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none(){return 0;}
        match std::env::var("OPENANI_QA_CURTAIN340").as_deref(){Ok("1")=>1,Ok("throw")=>2,Ok("kitchen")=>3,_=>0}
    })
}
fn curtain340_on()->bool {specialize340_mode()!=0}
fn specialize340_key(key:(i32,i32))->bool{matches!(key,(82,3)|(70,-1)|(71,-1)|(86,-2))}
// Replace only already-certified generic early spans. All original indices
// and ordering retained, including small remainder ranges.
fn curtain340_spans(scene:&interior::Scene,old:Vec<(i32,i32,(i32,i32))>)->Vec<(i32,i32,(i32,i32))> {
    let mode=specialize340_mode();let mut out=Vec::with_capacity(old.len());let mut moved=0_i32;
    let vertex_key=|v:&interior::Vertex|->Option<(i32,i32)>{
        if !early_vertex321(v){return None;}
        if mode==1 && v[12]==82. && (v[11]+0.5) as i32==3 {Some((82,3))}
        else if mode==2 && matches!((v[11]+0.5) as i32,55|61) {
            if v[12]==70. {Some((70,-1))}else if v[12]==71.{Some((71,-1))}else{None}
        }else if mode==3 && v[12]==86. {Some((86,-2))}else{None}
    };
    for (a,b,key) in old {
        if key!=(9999,-1){out.push((a,b,key));continue;}
        let mut cursor=a;let mut start=a;let mut run=None;
        for i in (a..=b).step_by(3) {
            let next=if i<b {
                let ids=&scene.indices[i as usize..i as usize+3];let k=vertex_key(&scene.vertices[ids[0] as usize]);
                if k.is_some() && ids[1..].iter().all(|&j|vertex_key(&scene.vertices[j as usize])==k){k}else{None}
            }else{None};
            if next!=run {
                if let Some(k)=run {
                    if i-start>=288 {
                        if cursor<start{out.push((cursor,start,key));}
                        out.push((start,i,k));moved+=i-start;cursor=i;
                    }
                }
                start=i;run=next;
            }
        }
        if cursor<b{out.push((cursor,b,key));}
    }
    if moved>0 {eprintln!("CURTAIN340 planned exact indices={moved} mode={mode}");}
    out
}
// QA only, for the pinned Room233 shaders. The 9999 span predicate checks all
// three vertices. Account for generated kinds in room.vert, including food.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum PreviewMaterial359{Off,Control,Compact,Kind,Both}
static REBASE551_COMPACT_SOURCE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static REBASE551_STAGE_CERT:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
fn rebase551_stage_ok(job:&ParallelJob354)->bool{
    if !rebase551_allowed(){return true;}
    // Exact linked stage SHA pairs from real corrected B E5A782... receipt.
    let (bit,vs,fs)=match (job.part,job.kind){
        (75,-1)=>(1,"28ffea9ef457134d1aafe8a0bbb819a0c03da88a7936a4ae3510f52d2d461f17","db92762977994a8a1049eaf94f64f140dd9a6c3277f2149979c56c3f3e1c7c93"),
        (88,-1)=>(2,"3779c8ab10bc8cf83fe08a0e88aa2c2bf703c9e3a541bdd049de5ea5f91a4b02","acdda3a0c21f15a9026487744f1398540464b50e3c583080de11d38ac855cd28"),
        (89,-1)=>(4,"b894f0b73dd4322f82c1eeda6fdd0e732e69735ec8d0a88c6bd3cf6b7f5f61bb","a22099160e7ea559f7b7165a4286dabfab05336ed406fddcf4ddaf4da8943cef"),
        (9999,-1)=>(8,"22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95","09ae4e61132be11e20ba57591c7cceff5b5e002fca4add97a10f8eba638077c9"),
        _=>return true,
    };
    let [(vk,v),(fk,f)]=job.stages.as_slice()else{return false;};
    use sha2::{Digest,Sha256};
    let vh=format!("{:x}",Sha256::digest(v.as_bytes()));let fh=format!("{:x}",Sha256::digest(f.as_bytes()));
    let exact=*vk==glow::VERTEX_SHADER&&*fk==glow::FRAGMENT_SHADER&&vh==vs&&fh==fs;
    eprintln!("REBASE551 FINAL_STAGE part={} kind={} exact={exact} vs={vh} fs={fh} native_b_receipt_pinned=true",job.part,job.kind);
    if exact{REBASE551_STAGE_CERT.fetch_or(bit,std::sync::atomic::Ordering::AcqRel);}
    exact
}
fn rebase551_links_exact(pipe:&Pipeline)->bool{
    if !rebase551_allowed(){return true;}
    let expected=[((75,-1),0x0000000000000001000043f80780000fu128),((88,-1),0x0000000000000001000043f807800003u128),((89,-1),0x0000000000000001000043f807800001u128)];
    let compact=REBASE551_COMPACT_SOURCE.load(std::sync::atomic::Ordering::Acquire);
    let masks=pipe.kitchen_main_qa.iter().filter(|q|q.kind_mask351.is_some()).count();
    let ok=compact&&REBASE551_STAGE_CERT.load(std::sync::atomic::Ordering::Acquire)==15&&masks==3&&pipe.kitchen_main_qa.len()==26&&pipe.kitchen_main_qa.iter().any(|q|q.solid_part==Some((9999,-1)))&&expected.iter().all(|(key,mask)|pipe.kitchen_main_qa.iter().any(|q|q.solid_part==Some(*key)&&q.kind_mask351==Some(*mask)));
    if !ok{eprintln!("REBASE551 WARM_REJECT compact_source={compact} linked={} masks={masks} exact_three_required=true stock_fallback=true",pipe.kitchen_main_qa.len());}
    ok
}
fn rebase551_allowed()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))] {ordinary478_guard::rebase551_allowed()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))] {false}
}
impl PreviewMaterial359{
    fn compact(self)->bool{matches!(self,Self::Compact|Self::Both)}
    fn kind(self)->bool{matches!(self,Self::Kind|Self::Both)}
}
fn preview_material359()->PreviewMaterial359{
    static MODE:std::sync::OnceLock<PreviewMaterial359>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        use PreviewMaterial359::*;
        if !cfg!(all(feature="room-dev",target_os="windows")) || !candidate329_on()
            || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            || !std::env::args_os().any(|a|a=="--game-room")
            || !std::env::current_exe().ok().is_some_and(|e|e.parent()
                .and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356"))
            || std::env::vars_os().any(|(key,_)|key.to_str().is_some_and(|k|
                k.starts_with("OPENANI_QA_") && k!="OPENANI_QA_AVATAR_REUSE271"))
        {return Off;}
        match std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref(){
            Ok("control")=>Control,Ok("compact")=>Compact,Ok("kind")=>Kind,Ok("both") if std::env::var_os("OPENANI_PERF_STATIC_PREWARM382_PLAY").is_none()||rebase551_allowed()=>Both,_=>Off,
        }
    })
}
// Real Room233 VS has only the initial assembly/part assignments. Accept
// the one existing Vertex325 constant replacement, not arbitrary edits.
fn preview_vertex359(vert:&str,expected_part:Option<i32>)->bool{
    if !vertex_ok351(vert){return false;}
    // Room233 bathscreen2 has one exact injected rail remap. Validate the
    // original transformed source (or exact Vertex325 specialization) first;
    // ignore that one statement only for the assignment census, never alter
    // shader source. Generic EARLY321 spans certify part24/25/70/71/82/84/85/86/87
    // exclusively; rail183 is excluded. Mask351 specializes only 75/88/89,
    // where a constant part cannot reach this remap.
    const RAIL359:&str="if(part==183) part=0; // Original rail retains its original material/assembly.";
    const TRANSFORMED359:&str="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef";
    let rail_count=vert.matches(RAIL359).count();
    let normalized=if rail_count!=0{
        if rail_count!=1{eprintln!("PREVIEW359 RAIL_CERT reject=multiple_remap");return false;}
        let original=if let Some(p)=expected_part{
            if !matches!(p,75|88|89){eprintln!("PREVIEW359 RAIL_CERT reject=unexpected_constant part={p}");return false;}
            let anchor=format!("int part={p};");
            if vert.matches(&anchor).count()!=1{eprintln!("PREVIEW359 RAIL_CERT reject=constant_anchor part={p}");return false;}
            vert.replacen(&anchor,"int part=int(bindingIds.y+0.5);",1)
        }else{vert.to_owned()};
        use sha2::{Digest,Sha256};
        let actual=format!("{:x}",Sha256::digest(original.as_bytes()));
        if actual!=TRANSFORMED359{eprintln!("PREVIEW359 RAIL_CERT reject=transformed_source_sha actual={actual}");return false;}
        eprintln!("PREVIEW359 RAIL_CERT exact_transformed=true expected_part={expected_part:?} remap_only_in_verifier=true actual_shader_unchanged=true");
        Some(vert.replacen(RAIL359,"",1))
    }else{None};
    let vert=normalized.as_deref().unwrap_or(vert);
    let v:String=vert.chars().filter(|c|!c.is_ascii_whitespace()).collect();
    let ident=|b:u8|b.is_ascii_alphanumeric() || b==b'_';
    let assigns=|name:&str|vert.match_indices(name).filter(|&(i,_)|{
        let end=i+name.len();
        let lhs=i==0 || !ident(vert.as_bytes()[i-1]);
        let rhs=vert.as_bytes().get(end).is_none_or(|&b|!ident(b));
        let after=vert[end..].trim_start();
        let prior=vert[..i].trim_end();
        lhs && rhs && ((after.starts_with('=') && !after.starts_with("=="))
            || ["+=","-=","*=","/=","%=","&=","|=","^=","<<=",">>=","++","--"].iter().any(|op|after.starts_with(*op))
            || prior.ends_with("++") || prior.ends_with("--"))
    }).count();
    let expected=expected_part.map_or_else(||"intpart=int(bindingIds.y+0.5);".to_owned(),
        |p|format!("intpart={p};"));
    v.matches(&expected).count()==1
        && assigns("part")==1 && assigns("assembly")==1
        && v.matches("assembly=part;").count()==1
}
fn compact347(frag:&str,preview_compact359:bool)->String {
    if !preview_compact359 && (!super::super::small346() || std::env::var("OPENANI_QA_COMPACT347").as_deref()!=Ok("1")) {
        return frag.to_owned();
    }
    let mut source=frag.to_owned();
    let mut removed=0usize;
    for key in ["assembly==","kind=="] {
        let mut next=String::with_capacity(source.len());
        let mut pos=0;
        for (i,_) in source.match_indices(key) {
            if i==0 || !matches!(source.as_bytes()[i-1], b'('|b' '|b'&'|b'|') {continue;}
            let start=i+key.len();
            let end=start+source.as_bytes()[start..].iter().take_while(|b|b.is_ascii_digit()).count();
            if !matches!(source.as_bytes().get(end),Some(b')'|b'&'|b'|'|b'?')) {continue;}
            let Ok(id)=source[start..end].parse::<i32>() else {continue};
            let possible=if key=="assembly==" {early_part347(id)} else {
                early_kind347(id) || matches!(id,23|24|25|26|35|36|37|38|39|40|41|64)
            };
            if !possible {
                next.push_str(&source[pos..i]);
                next.push_str("false");
                pos=end;
                removed+=1;
            }
        }
        next.push_str(&source[pos..]);
        source=next;
    }
    eprintln!("COMPACT347 part=9999 comparisons_removed={removed} bytes_before={} bytes_after={}",frag.len(),source.len());
    compact349(source,None,preview_compact359)
}
// QA only: conservatively simplify complete condition atoms and audited ranges,
// in the same pinned 9999 program. Preserve all live kinds, including VS remaps.
type KindMasks351=[Option<u128>;3];
fn slot351(key:(i32,i32))->Option<usize>{
    match key{(75,-1)=>Some(0),(88,-1)=>Some(1),(89,-1)=>Some(2),_=>None}
}
fn masks351(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))])->KindMasks351{
    let mut out=[None;3];let mut bad=[false;3];
    if !scene.exact_static280{return out;}
    for &(a,b,key) in spans{
        let Some(i)=slot351(key)else{continue;};
        let mask=(||->Option<u128>{
            if a<0 || b<=a || b>scene.opaque || a%3!=0 || b%3!=0{return None;}
            let mut m=0u128;
            for &j in scene.indices.get(a as usize..b as usize)?{
                let v=scene.vertices.get(j as usize)?;
                let k=(v[11]+0.5) as i32;
                if !v[11].is_finite() || v[11]<0. || v[12]!=key.0 as f32 || !(0..128).contains(&k){return None;}
                m|=1u128<<k;
            }
            Some(m)
        })();
        if let Some(m)=mask{out[i]=Some(out[i].unwrap_or(0)|m);}else{bad[i]=true;}
    }
    for (i,m) in out.iter_mut().enumerate(){
        if bad[i]{*m=None;}
        else if let Some(bits)=m.as_mut(){for k in [23,24,25,26,35,36,37,38,39,40,41,64]{*bits|=1u128<<k;}}
    }
    out
}
fn vertex_ok351(vert:&str)->bool{
    if vert.matches("assembly=part;").count()!=1 || vert.matches("kind=int(bindingIds.x+0.5);").count()!=1{return false;}
    let v:String=vert.chars().filter(|c|!c.is_ascii_whitespace()).collect();
    let allowed=["int(bindingIds.x+0.5);","64;","25;","23;","24;","26;","36;","35;","37;","39;","41;","40;","38;"];
    v.match_indices("kind=").all(|(i,_)|{
        let tail=&v[i+5..];tail.starts_with('=') || allowed.iter().any(|&x|tail.starts_with(x))
    })
}
fn compact349(mut source:String, mask351:Option<u128>,preview_compact359:bool)->String{
    if mask351.is_none() && !preview_compact359 && std::env::var("OPENANI_QA_COMPACT349").as_deref()!=Ok("1"){return source;}
    let body=if let Some(i)=source.find("void bathScene49(){"){
        if source.matches("void bathScene49(){").count()!=1 || source.matches("void main(){").count()!=1{return source;}
        i
    }else if source.matches("void main(){").count()==1 {source.find("void main(){").unwrap()}else{return source;};
    let raw=&source[body..];
    // Scan complete tokens. Ignore comments; never touch identifiers, RHS arithmetic,
    // declarations, preprocessor directives, or incomplete numeric literals.
    let bytes=raw.as_bytes();
    let mut tok:Vec<(usize,usize)>=Vec::new();
    let mut i=0;
    while i<bytes.len(){
        if bytes[i].is_ascii_whitespace(){i+=1;continue;}
        if bytes[i..].starts_with(b"//"){while i<bytes.len() && bytes[i]!=b'\n'{i+=1;}continue;}
        if bytes[i..].starts_with(b"/*"){
            i+=2;while i+1<bytes.len() && !bytes[i..].starts_with(b"*/"){i+=1;}
            if i+1>=bytes.len(){return source;} i+=2;continue;
        }
        if bytes[i]==b'#'{while i<bytes.len() && bytes[i]!=b'\n'{i+=1;}continue;}
        let a=i; i+=1;
        if bytes[a].is_ascii_alphabetic() || bytes[a]==b'_'{
            while i<bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i]==b'_'){i+=1;}
        }else if bytes[a].is_ascii_digit(){
            while i<bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i]==b'.' || bytes[i]==b'_'){i+=1;}
        }else if i<bytes.len() && matches!(&bytes[a..=i], b"=="|b"!="|b"&&"|b"||"|b">="|b"<="){i+=1;}
        if !raw.is_char_boundary(a) || !raw.is_char_boundary(i){return source;}
        tok.push((a,i));
    }
    if mask351.is_some(){
        let Some(first)=tok.iter().position(|&(a,b)|&raw[a..b]=="{")else{return source;};
        let mut depth=0i32;let mut end=None;
        for (n,&(a,b)) in tok.iter().enumerate().skip(first){
            match &raw[a..b]{"{"=>depth+=1,"}"=>{depth-=1;if depth==0{end=Some(n+1);break;}},_=>{}}
        }
        let Some(end)=end else{return source;};tok.truncate(end);
    }
    let t=|n:usize|{let (a,b)=tok[n];&raw[a..b]};
    let possible_kind=|id| early_kind347(id) || matches!(id,23|24|25|26|35|36|37|38|39|40|41|64);
    let mut changes:Vec<(usize,usize,&str)>=Vec::new();
    for n in 1..tok.len().saturating_sub(3){
        if !matches!(t(n-1),"("|"&&"|"||") || !matches!(t(n),"assembly"|"kind") || !matches!(t(n+1),"=="|"!=")
            || !matches!(t(n+3),")"|"&&"|"||"|"?"){continue;}
        if !t(n+2).bytes().all(|b|b.is_ascii_digit()){continue;}
        let Ok(id)=t(n+2).parse::<i32>() else{continue};
        if let Some(mask)=mask351{
            if t(n)!="kind" || !(0..128).contains(&id) || mask&(1u128<<id)!=0{continue;}
        }else if (if t(n)=="assembly"{early_part347(id)}else{possible_kind(id)}){continue;}
        changes.push((body+tok[n].0,body+tok[n+2].1,if t(n+1)=="=="{"(false)"}else{"(true)"}));
    }
    let atoms=changes.len();
    for (a,b,value) in changes.into_iter().rev(){source.replace_range(a..b,value);}
    if let Some(mask)=mask351{eprintln!("KIND_MASK351 mask={mask:032x} atoms={atoms}");return source;}
    let mut ranges=0;
    for expr in ["assembly>=88 && assembly<=91","assembly>=62 && assembly<=67","kind>=51 && kind<=53"] {
        let count=source.matches(expr).count();
        if count>0 { source=source.replace(expr,"false");ranges+=count; }
    }
    eprintln!("COMPACT349 part=9999 atoms={atoms} ranges={ranges}");
    source
}
fn mirror_pass364_mode()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(feature="room-dev") || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || ["OPENANI_QA_BATH_ZONE364","OPENANI_QA_TILE_REGION365","OPENANI_QA_ROOM_CLASS362","OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_SPEC_SUPPORT353",
                "OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_WARDROBE_ZERO355",
                "OPENANI_QA_MASK351","OPENANI_QA_STAGE355","OPENANI_QA_STAGE348","OPENANI_QA_RUNTIME_NIGHT282",
                "OPENANI_QA_PRESHADER324","OPENANI_QA_COST327","OPENANI_QA_KIND_MASK351",
                "OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_MIRROR_DEPTH332",
                "OPENANI_QA_MIRROR_CULL301","OPENANI_QA_BATH_CULL122","OPENANI_QA_PARALLEL354",
                "OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_QA_PROGRAM_CACHE335"]
                .iter().any(|k|std::env::var_os(k).is_some()){return 0;}
        match std::env::var("OPENANI_QA_MIRROR_PASS364").as_deref(){
            Ok("control")=>1,Ok("on")=>2,Ok("verify")=>3,_=>0}
    })
}

const UNIFORM_DEPTH367_LO:i32=7767783;
const UNIFORM_DEPTH367_HI:i32=7944387;
fn uniform_depth367_mode()->u8{
    if depth_family374_requested(){return if depth_family374_mode()!=0{2}else{0};}
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||{
        if !cfg!(feature="room-dev") || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || ["OPENANI_QA_LATE_DOMAINS367","OPENANI_QA_DRAW_STATS367","OPENANI_QA_COVERAGE366","OPENANI_QA_BATH_ZONE364","OPENANI_QA_TILE_REGION365","OPENANI_QA_BATH_LATE359",
                "OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_ROOM_CLASS362",
                "OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_MASK351","OPENANI_QA_KIND_MASK351",
                "OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_COST327",
                "OPENANI_QA_STAGE348","OPENANI_QA_STAGE355","OPENANI_QA_PRESHADER324","OPENANI_WC_RADIUS_PACKED",
                "OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_SHADOW_BOUNDS298",
                "OPENANI_QA_PROGRAM_CACHE335","OPENANI_QA_PROG_CACHE335","OPENANI_QA_PARALLEL354","OPENANI_PERF_ASYNC_SPECIALISTS357",
                "OPENANI_QA_SOC361","OPENANI_QA_WARDROBE_PRIMITIVE362","OPENANI_QA_WARDROBE_OCCLUSION273","OPENANI_QA_SLICE269"]
                .iter().any(|k|std::env::var_os(*k).is_some()){return 0;}
        match std::env::var("OPENANI_QA_UNIFORM_DEPTH367").as_deref(){Ok("control")=>1,Ok("on")=>2,_=>0}
    })
}
fn uniform_depth367_source(frag:&str,vert:&str)->bool{
    use sha2::{Digest,Sha256};
    let sha=format!("{:x}",Sha256::digest(frag.as_bytes()));
    let vsha=format!("{:x}",Sha256::digest(vert.as_bytes()));
    // Source pin is the actual fully injected base fragment, not the raw fixture.
    let f_ok=sha=="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a"
        && frag.matches("if(shadowPass!=0 || livingDepthOnly!=0){ result=vec4(0.); return; }").count()==1
        && frag.matches("discard").count()==19
        && !["gl_FragDepth","gl_SampleMask","imageStore","imageAtomic","atomicCounter","early_fragment_tests"].iter().any(|x|frag.contains(x))
        && format!("{:x}",Sha256::digest(include_str!("living.glsl").as_bytes()))=="b0b9329a9ee22154cf1a38c61e10f38ba7085b4f155403f737dbc01c5ee64551";
    // In addition to raw pair gate, verify every final linked vertex kind remap
    // remains inside an excluded part's lexical brace scope. Exact target parts
    // are 183/154/151/152, allowed original kinds 0/1/2/3/46/49.
    let code:String=vert.lines().map(|l|l.split("//").next().unwrap_or(""))
        .flat_map(|l|l.chars().filter(|c|!c.is_ascii_whitespace())).collect();
    let mut scopes=Vec::<bool>::new();
    let mut remaps=0usize;
    let excluded=["else if(part==108)","else if(part==17)","else if(part==18)","else if(part==19||part==56||part==57)",
                  "else if(part==30||part==31)","else if(part==40)","else if(part==49||part==50)","else if(part==52)","else if(part==55)"];
    let headers=excluded.map(|s|s.replace(' ',""));
    // BathScreen2 exact authored rail remap before effective assembly assignment.
    // Raw part183 is certified kind2 and becomes assembly0.
    let part_init="part=int(bindingIds.y+0.5);";
    let rail_remap="if(part==183)part=0;";
    let assembly_init="assembly=part;";
    let ordered=matches!((code.find(part_init),code.find(rail_remap),code.find(assembly_init)),
        (Some(a),Some(b),Some(c)) if a<b && b<c);
    let mut v_ok=vsha=="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef"
        && vertex_ok351(vert) && !vert.contains("livingDepthOnly") && !code.contains("/*")
        && ordered && code.matches(part_init).count()==1 && code.matches(rail_remap).count()==1
        && code.matches(assembly_init).count()==1
        && code.match_indices("assembly=").filter(|(i,_)|!code[*i..].starts_with("assembly==")).count()==1
        && code.match_indices("part=").filter(|(i,_)|!code[*i..].starts_with("part==")).count()==2;
    for (i,c) in code.char_indices(){
        if c=='{'{scopes.push(headers.iter().any(|h|code[..i].ends_with(h)));}
        else if c=='}'{if scopes.pop().is_none(){v_ok=false;break;}}
        else if code[i..].starts_with("kind=") && !code[i..].starts_with("kind=="){
            if !code[i..].starts_with("kind=int(bindingIds.x+0.5);"){
                remaps+=1;
                if !scopes.iter().any(|&ok|ok){v_ok=false;break;}
            }
        }
    }
    let ok=f_ok && v_ok && scopes.is_empty() && remaps==12;
    eprintln!("UNIFORM_DEPTH367 source frag_sha={sha} vertex_sha={vsha} final_v_remaps={remaps} proof={ok} same_linked_main=true");
    ok
}
// DRAFT ONLY: insert in render.rs after proof-first review. Not applied/compiled.
fn light_support369_mode()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(feature="room-dev") || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || [
                "OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_PERF_PREVIEW_CACHE356","OPENANI_QA_ACTOR_LOOP360",
                "OPENANI_QA_ASSEMBLY_GROUP","OPENANI_QA_ASSEMBLY_KIND","OPENANI_QA_BATH_ASSEMBLY351",
                "OPENANI_QA_BATH_CULL122","OPENANI_QA_BATH_LATE359","OPENANI_QA_BATH_SKIP323",
                "OPENANI_QA_BATH_SOLID309","OPENANI_QA_BATH_TEXTILES2","OPENANI_QA_BATH_TILE_COLOR288",
                "OPENANI_QA_BATH_WETHOOK343","OPENANI_QA_BATH_ZONE364","OPENANI_QA_BEDROOM_SOLID293",
                "OPENANI_QA_CEILING183","OPENANI_QA_CHAIR_SHADOW","OPENANI_QA_CINEMA130",
                "OPENANI_QA_COMBINED_KITCHEN","OPENANI_QA_CONTACT_STRENGTH","OPENANI_QA_COST327",
                "OPENANI_QA_COVERAGE366","OPENANI_QA_CURTAIN340","OPENANI_QA_DEPTH268",
                "OPENANI_QA_DESK_LOCAL363","OPENANI_QA_DESK_SKIP308","OPENANI_QA_DESK_SOLID307",
                "OPENANI_QA_DRAW306","OPENANI_QA_DRAW_STATS367","OPENANI_QA_EARLY304",
                "OPENANI_QA_EARLY328","OPENANI_QA_EARLY_DENSE305","OPENANI_QA_ENTRY_COVERAGE287",
                "OPENANI_QA_ENTRY_CULL284","OPENANI_QA_ENTRY_WALL_COLOR286","OPENANI_QA_EXACT_LIQUID127",
                "OPENANI_QA_FAMILY369","OPENANI_QA_FLIGHT329","OPENANI_QA_FLIGHT_CULL334",
                "OPENANI_QA_FLIGHT_DEPTH330","OPENANI_QA_FLIGHT_MATERIAL329","OPENANI_QA_GENERIC_EARLY321",
                "OPENANI_QA_HALLWOOD303","OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_HALL_ZONE361",
                "OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_KIND_MASK351","OPENANI_QA_KITCHEN_ASSEMBLY281",
                "OPENANI_QA_KITCHEN_COLOR_SKIP_P23","OPENANI_QA_KITCHEN_DEPTH280","OPENANI_QA_KITCHEN_MAIN",
                "OPENANI_QA_KITCHEN_SKIP292","OPENANI_QA_KITCHEN_SOLID290","OPENANI_QA_LATE_DOMAINS367",
                "OPENANI_QA_LIGHTPAYLOAD343","OPENANI_QA_LIGHT_FAMILY369","OPENANI_QA_LOCK203",
                "OPENANI_QA_MASK351","OPENANI_QA_MIRROR_CULL301","OPENANI_QA_MIRROR_DEPTH332",
                "OPENANI_QA_MIRROR_PASS364","OPENANI_QA_NO_FRIDGE_LIGHT178","OPENANI_QA_NO_FRIDGE_SPILL186",
                "OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_PARALLEL354","OPENANI_QA_PARALLEL354_STANDALONE",
                "OPENANI_QA_PERF_LEGACY_UNIFORMS","OPENANI_QA_PERF_LIVE_PHONE","OPENANI_QA_PERF_LIVING_DEPTH",
                "OPENANI_QA_PORTAL350","OPENANI_QA_PORTALS","OPENANI_QA_PORTAL_ENERGY361",
                "OPENANI_QA_PORTAL_LEGACY","OPENANI_QA_PRESHADER324","OPENANI_QA_PROGRAM_CACHE335",
                "OPENANI_QA_PROG_CACHE335","OPENANI_QA_PROOF_REAL_LATCH","OPENANI_QA_RECEIVER_FAMILY369","OPENANI_QA_REPLAY371",
                "OPENANI_QA_ROOF352","OPENANI_QA_ROOF_SOLID299","OPENANI_QA_ROOM_CLASS362",
                "OPENANI_QA_RUNTIME_FLAVOR282","OPENANI_QA_RUNTIME_FULL297","OPENANI_QA_RUNTIME_NIGHT282",
                "OPENANI_QA_SAMPLERS269","OPENANI_QA_SCREEN_UPLOAD","OPENANI_QA_SHADOW_BOUNDS298",
                "OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_SHADOW_STREAM362","OPENANI_QA_SLICE269",
                "OPENANI_QA_SOC361","OPENANI_QA_SOC361_SHA256","OPENANI_QA_SOFA_DEPTH277",
                "OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_STAGE348","OPENANI_QA_STAGE355",
                "OPENANI_QA_STATIC_DIAG280","OPENANI_QA_TILE_REGION365","OPENANI_QA_TV_DEPTH120",
                "OPENANI_QA_UNIFORM_DEPTH367","OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF","OPENANI_QA_UVCACHE344",
                "OPENANI_QA_VERTEX325","OPENANI_QA_WARDROBE_OCCLUSION273","OPENANI_QA_WARDROBE_PRIMITIVE362",
                "OPENANI_QA_WARDROBE_ZERO355","OPENANI_QA_WC_TABLE371","OPENANI_WC_RADIUS_PACKED",
            ]
                .iter().any(|k|std::env::var_os(*k).is_some()){return 0;}
        match std::env::var("OPENANI_QA_LIGHT_SUPPORT369").as_deref(){Ok("control")=>1,Ok("on")=>2,_=>0}
    })
}
fn light_support369_source(frag:&str,vert:&str)->Option<String>{
    use sha2::{Digest,Sha256};
    let fsha=format!("{:x}",Sha256::digest(frag.as_bytes()));
    let vsha=format!("{:x}",Sha256::digest(vert.as_bytes()));
    if fsha!="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a"
        || vsha!="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef"{
        eprintln!("LIGHT_SUPPORT369 source mismatch fsha={fsha} vsha={vsha}");return None;
    }
    let pairs:&[(&str,&str,&str)]=&[
        ("float softContact158(vec2 delta, vec2 core, float radius, float falloff) {\r\n    vec2 d=abs(delta)-max(core-vec2(radius),vec2(.002));\r\n    float dist=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.)-radius;\r\n    return 1.-smoothstep(-.007,falloff,dist);\r\n}",
         "float softContact158(vec2 delta, vec2 core, float radius, float falloff) {\r\n    vec2 d=abs(delta)-max(core-vec2(radius),vec2(.002));\r\n    if(max(d.x,d.y)>radius+falloff+.0625 &&\n       radius>=0. && radius<=4. && falloff>=0. && falloff<=4. &&\n       all(lessThanEqual(abs(delta),vec2(64.))) && all(lessThanEqual(abs(core),vec2(8.))))\n        return 0.; // LIGHT_SUPPORT369 contact exact outside support\n    float dist=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.)-radius;\r\n    return 1.-smoothstep(-.007,falloff,dist);\r\n}", "contact-support"),
        ("float bathOpticalDisc2(vec3 n,vec3 view,vec3 d,float polish){\n    // Single continuously fading response to the actual 468 mm opal fitting.\n    // The apparent light radius, not two hand-cut brightness plateaus, sets the edge.\n    float r2=max(dot(d,d),.035);\n    vec3 l=d*inversesqrt(r2);\n    vec3 h=l+view;\n    float nh=max(0.,dot(n,h)*inversesqrt(max(dot(h,h),.0001)));\n    float facing=max(dot(n,l),0.);\n    float spread=polish*polish+.234*.234/r2;\n    float response=exp(-2.05*(1.-nh)/max(.012,spread));\n    return .245*response*smoothstep(0.,.26,facing)/(1.+.22*r2);\n}",
         "bool opticalFinite369(vec3 n,vec3 view,vec3 d,float polish){\n    return dot(n,n)<=1.02 && dot(view,view)<=1.02 &&\n           all(lessThanEqual(abs(d),vec3(64.))) && polish>=0. && polish<=2.;\n}\nfloat bathOpticalDisc2(vec3 n,vec3 view,vec3 d,float polish){\n    // Single continuously fading response to the actual 468 mm opal fitting.\n    // The apparent light radius, not two hand-cut brightness plateaus, sets the edge.\n    float r2=max(dot(d,d),.035);\n    vec3 l=d*inversesqrt(r2);\n    float facing=max(dot(n,l),0.);\n    if(floatBitsToUint(facing)==0u && opticalFinite369(n,view,d,polish))\n        return 0.; // LIGHT_SUPPORT369 exact zero incident side\n    vec3 h=l+view;\n    float nh=max(0.,dot(n,h)*inversesqrt(max(dot(h,h),.0001)));\n    float spread=polish*polish+.234*.234/r2;\n    float response=exp(-2.05*(1.-nh)/max(.012,spread));\n    return .245*response*smoothstep(0.,.26,facing)/(1.+.22*r2);\n}\nfloat weightedOptical369(float power,vec3 n,vec3 view,vec3 d,float polish){\n    if(floatBitsToUint(power)==0u && opticalFinite369(n,view,d,polish))\n        return 0.; // LIGHT_SUPPORT369 source exactly +0, all operands finite\n    return power*bathOpticalDisc2(n,view,d,polish);\n}\n", "bath-optical-kernel"),
        ("float diffused=ceiling*bathOpticalDisc2(n,view,emitter-world,opticalBowl2?.154:.197);",
         "float diffused=weightedOptical369(ceiling,n,view,emitter-world,opticalBowl2?.154:.197);", "bath-optical-ceiling"),
        ("float direct49=zones.w*bathOpticalDisc2(n,view,vec3(5.218,2.717,5.84)-world,rr)",
         "float direct49=weightedOptical369(zones.w,n,view,vec3(5.218,2.717,5.84)-world,rr)", "bath-optical-direct"),
        ("float task49=bathAux192.x*bathOpticalDisc2(n,view,strip,rr+.045)*.39;",
         "float task49=weightedOptical369(bathAux192.x,n,view,strip,rr+.045)*.39;", "bath-optical-task"),
        ("float closetStrip(vec3 P,vec3 N,float lampY,float shelf,float z0,float z1,float outside){\n    vec2 delta=vec2(2.261-P.x,lampY-P.y);\n    float r2=dot(delta,delta);\n    float spread=.012+.39*r2;\n    vec2 ends=vec2(P.z-z0,z1-P.z);\n    float lineIntegral=.5*dot(ends,inversesqrt(ends*ends+vec2(spread)));\n    vec3 dir=vec3(delta,clamp(P.z,z0+.09,z1-.09)-P.z);\n    float cosTerm=max(dot(N,dir)*inversesqrt(dot(dir,dir)+.038),0.);\n    float hood=1.-smoothstep(-.12,.052,P.y-lampY);\n    float through=mix(smoothstep(shelf-.098,shelf+.027,P.y),.73,outside);\n    return lineIntegral*through*hood*(.33+.82*cosTerm)/(1.+1.12*r2);\n}",
         "float closetStrip(vec3 P,vec3 N,float lampY,float shelf,float z0,float z1,float outside){\n    float hood=1.-smoothstep(-.12,.052,P.y-lampY);\n    if(floatBitsToUint(hood)==0u && P.z>=z0 && P.z<=z1 &&\n       all(lessThanEqual(abs(P),vec3(64.))) && all(lessThanEqual(abs(N),vec3(2.))) &&\n       abs(lampY)<=4. && abs(shelf)<=4. && abs(z0)<=8. && abs(z1)<=8. &&\n       outside>=0. && outside<=1.)\n        return 0.; // LIGHT_SUPPORT369 above actual hood, no illumination\n    vec2 delta=vec2(2.261-P.x,lampY-P.y);\n    float r2=dot(delta,delta);\n    float spread=.012+.39*r2;\n    vec2 ends=vec2(P.z-z0,z1-P.z);\n    float lineIntegral=.5*dot(ends,inversesqrt(ends*ends+vec2(spread)));\n    vec3 dir=vec3(delta,clamp(P.z,z0+.09,z1-.09)-P.z);\n    float cosTerm=max(dot(N,dir)*inversesqrt(dot(dir,dir)+.038),0.);\n    float through=mix(smoothstep(shelf-.098,shelf+.027,P.y),.73,outside);\n    return lineIntegral*through*hood*(.33+.82*cosTerm)/(1.+1.12*r2);\n}", "wardrobe-hood-support"),
        ("float fridgeSpill186(vec3 p,float open,bool low){\r\n    const float front=-3.205;\r\n    const float hingeZ=3.825+fridgeShiftZ;\r\n    float on=smoothstep(.047,.38,open);\r\n    if(on<=0.) return 0.;\r\n    vec3 source=vec3(low?-3.505:-3.54,low?.635:1.715,hingeZ+.373);\r\n    vec3 delta=p-source;\r\n    float t=(front-source.x)/max(delta.x,.01);\r\n    vec3 through=mix(source,p,t);\r\n    float fromNear=p.x-front;\r\n    float edge=.042+.11*fromNear;\r\n    float lo=low?.105:.809, hi=low?.778:1.975;\r\n    float zgate=smoothstep(hingeZ+.025-edge,hingeZ+.025+edge,through.z)\r\n               *(1.-smoothstep(hingeZ+.711-edge,hingeZ+.711+edge,through.z));\r\n    float ygate=smoothstep(lo-edge,lo+edge,through.y)*(1.-smoothstep(hi-edge,hi+edge,through.y));\r\n    float a=1.78*open;\r\n    vec2 panel=vec2(sin(a),cos(a)), ray=delta.xz;\r\n    vec2 off=vec2(-3.155,hingeZ)-source.xz;\r\n    float det=fridgeCross186(ray,panel);\r\n    float visible=1.;\r\n    if(abs(det)>.003){\r\n        float u=fridgeCross186(off,ray)/det;\r\n        float at=fridgeCross186(off,panel)/det;\r\n        float y=mix(source.y,p.y,at);\r\n        float shadow=smoothstep(.008,.078,at)*(1.-smoothstep(.90,1.,at))*\r\n                     smoothstep(-.018,.052,u)*(1.-smoothstep(.656,.754,u))*\r\n                     smoothstep(lo-.075,lo+.034,y)*(1.-smoothstep(hi-.030,hi+.065,y));\r\n        visible=1.-.90*shadow;\r\n    }\r\n    float fade=(1.-smoothstep(.60,1.57,fromNear))*smoothstep(.0,.061,fromNear)*(1.-smoothstep(.51,.78,abs(p.z-source.z)));\r\n    float spread=1./(1.+1.90*fromNear*fromNear+2.2*(p.z-source.z)*(p.z-source.z));\r\n    return on*zgate*ygate*visible*fade*spread*(low?.44:.62);\r\n}",
         "float fridgeSpill186(vec3 p,float open,bool low){\r\n    const float front=-3.205;\r\n    const float hingeZ=3.825+fridgeShiftZ;\r\n    float on=smoothstep(.047,.38,open);\r\n    if(on<=0.) return 0.;\r\n    vec3 source=vec3(low?-3.505:-3.54,low?.635:1.715,hingeZ+.373);\r\n    vec3 delta=p-source;\r\n    float t=(front-source.x)/max(delta.x,.01);\r\n    vec3 through=mix(source,p,t);\r\n    float fromNear=p.x-front;\r\n    float edge=.042+.11*fromNear;\r\n    float lo=low?.105:.809, hi=low?.778:1.975;\r\n    float zgate=smoothstep(hingeZ+.025-edge,hingeZ+.025+edge,through.z)\r\n               *(1.-smoothstep(hingeZ+.711-edge,hingeZ+.711+edge,through.z));\r\n    float ygate=smoothstep(lo-edge,lo+edge,through.y)*(1.-smoothstep(hi-edge,hi+edge,through.y));\r\n    if((floatBitsToUint(zgate)==0u || floatBitsToUint(ygate)==0u) &&\n       open>=0. && open<=1. && all(lessThanEqual(abs(p),vec3(64.))))\n        return 0.; // LIGHT_SUPPORT369 outside real aperture\n    float a=1.78*open;\r\n    vec2 panel=vec2(sin(a),cos(a)), ray=delta.xz;\r\n    vec2 off=vec2(-3.155,hingeZ)-source.xz;\r\n    float det=fridgeCross186(ray,panel);\r\n    float visible=1.;\r\n    if(abs(det)>.003){\r\n        float u=fridgeCross186(off,ray)/det;\r\n        float at=fridgeCross186(off,panel)/det;\r\n        float y=mix(source.y,p.y,at);\r\n        float shadow=smoothstep(.008,.078,at)*(1.-smoothstep(.90,1.,at))*\r\n                     smoothstep(-.018,.052,u)*(1.-smoothstep(.656,.754,u))*\r\n                     smoothstep(lo-.075,lo+.034,y)*(1.-smoothstep(hi-.030,hi+.065,y));\r\n        visible=1.-.90*shadow;\r\n    }\r\n    float fade=(1.-smoothstep(.60,1.57,fromNear))*smoothstep(.0,.061,fromNear)*(1.-smoothstep(.51,.78,abs(p.z-source.z)));\r\n    float spread=1./(1.+1.90*fromNear*fromNear+2.2*(p.z-source.z)*(p.z-source.z));\r\n    return on*zgate*ygate*visible*fade*spread*(low?.44:.62);\r\n}", "fridge-aperture-support"),
        ("vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){\n    vec3 result=vec3(0.);\n    if(p.z<3.){\n        if(p.z>1.12 && home.x>0.){\n            float t=pocketWindow(3.-p.z,p.x,p.y,home.x);\n            if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(.53-.49*home.x,1.28,3.01),p,n,ao);\n        }\n        return result;\n    }\n    if(p.x<4.){\n        if(p.z<4.88 && home.x>0.){\n            float t=pocketWindow(p.z-3.,p.x,p.y,home.x);\n            if(t>0.) result+=studioEnergy(day)*t*portalSurface(vec3(.53-.49*home.x,1.28,2.99),p,n,ao);\n        }\n        if(p.x>2.12 && p.z>4.58 && home.y>0. && max(max(zones.w,bathAux192.x),bathAux192.y)>0.){\n            float t=pocketWindow(4.-p.x,5.46-p.z,p.y,home.y);\n            if(t>0.) {\n                vec3 entrance=vec3(4.01,1.28,4.93+.49*home.y);\n                result+=bathEnergy()*t*portalSurface(entrance,p,n,ao);\n                float stepLight=(1.-smoothstep(.038,.19,p.y))*pow(max(n.y,0.),2.)*\n                   (1.-smoothstep(.15,.61,4.-p.x));\n                result+=vec3(.039,.027,.015)*t*stepLight*bathAux192.y;\n            }\n        }\n        if(p.x>2.12 && p.z<4.59 && zones.z>0.){\n            float t=portalWindow(4.-p.x,p.z,p.y,3.83,.71);\n            if(t>0.) result+=entryEnergy()*t*portalSurface(vec3(4.01,1.28,3.83),p,n,ao);\n        }\n        return result;\n    }\n    if(p.z>=4.60){\n        if(home.y>0.){\n            float t=pocketWindow(p.x-4.,5.46-p.z,p.y,home.y);\n            if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(3.99,1.28,4.93+.49*home.y),p,n,ao);\n        }\n    }else{\n        float t=portalWindow(p.x-4.,p.z,p.y,3.83,.71);\n        if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(3.99,1.28,3.83),p,n,ao);\n    }\n    return result;\n}",
         "vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){\n    vec3 result=vec3(0.);\n    bool finite369=all(lessThanEqual(abs(p),vec3(64.))) &&\n        all(lessThanEqual(abs(n),vec3(2.))) && ao>=0. && ao<=2. &&\n        all(greaterThanEqual(home.xy,vec2(0.))) && all(lessThanEqual(home.xy,vec2(1.))) &&\n        skyAmount>=0. && skyAmount<=1. && hallCurtain>=0. && hallCurtain<=1. &&\n        lights.w>=0. && lights.w<=1.;\n    bool hallOff369=finite369 && all(equal(floatBitsToUint(zones.xy),uvec2(0u))) &&\n        (floatBitsToUint(skyAmount)==0u || hallCurtain==1.);\n    bool studioOff369=finite369 && floatBitsToUint(overhead.x)==0u &&\n        floatBitsToUint(lights.y)==0u && all(equal(floatBitsToUint(roomStrip.rgb),uvec3(0u))) &&\n        (floatBitsToUint(skyAmount)==0u || lights.w==1.);\n    if(p.z<3.){\n        if(p.z>1.12 && home.x>0. && !hallOff369){\n            float t=pocketWindow(3.-p.z,p.x,p.y,home.x);\n            if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(.53-.49*home.x,1.28,3.01),p,n,ao);\n        }\n        return result;\n    }\n    if(p.x<4.){\n        if(p.z<4.88 && home.x>0. && !studioOff369){\n            float t=pocketWindow(p.z-3.,p.x,p.y,home.x);\n            if(t>0.) result+=studioEnergy(day)*t*portalSurface(vec3(.53-.49*home.x,1.28,2.99),p,n,ao);\n        }\n        if(p.x>2.12 && p.z>4.58 && home.y>0. && max(max(zones.w,bathAux192.x),bathAux192.y)>0.){\n            float t=pocketWindow(4.-p.x,5.46-p.z,p.y,home.y);\n            if(t>0.) {\n                vec3 entrance=vec3(4.01,1.28,4.93+.49*home.y);\n                result+=bathEnergy()*t*portalSurface(entrance,p,n,ao);\n                float stepLight=(1.-smoothstep(.038,.19,p.y))*pow(max(n.y,0.),2.)*\n                   (1.-smoothstep(.15,.61,4.-p.x));\n                result+=vec3(.039,.027,.015)*t*stepLight*bathAux192.y;\n            }\n        }\n        if(p.x>2.12 && p.z<4.59 && zones.z>0.){\n            float t=portalWindow(4.-p.x,p.z,p.y,3.83,.71);\n            if(t>0.) result+=entryEnergy()*t*portalSurface(vec3(4.01,1.28,3.83),p,n,ao);\n        }\n        return result;\n    }\n    if(p.z>=4.60){\n        if(home.y>0. && !hallOff369){\n            float t=pocketWindow(p.x-4.,5.46-p.z,p.y,home.y);\n            if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(3.99,1.28,4.93+.49*home.y),p,n,ao);\n        }\n    }else if(!hallOff369){\n        float t=portalWindow(p.x-4.,p.z,p.y,3.83,.71);\n        if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(3.99,1.28,3.83),p,n,ao);\n    }\n    return result;\n}", "per-emitter-portal-support"),
    ];
    let mut s=frag.to_owned();
    for &(a,b,name) in pairs{
        if s.matches(a).count()!=1{eprintln!("LIGHT_SUPPORT369 anchor mismatch {name}");return None;}
        s=s.replacen(a,b,1);
    }
    let h=format!("{:x}",Sha256::digest(s.as_bytes()));
    if h!="5b457645fa4a6b637b09423f204af97a5a073a29765ea3d9e99ff903e65896d8"{
        eprintln!("LIGHT_SUPPORT369 candidate mismatch {h}");return None;
    }
    eprintln!("LIGHT_SUPPORT369 source active SHA={h} families=5 anchors=8");
    Some(s)
}

fn mirror_source364(fragment:&str)->Option<String>{
    let a="uniform int bathMirrorMode;";
    let b="uniform bool actorPresent;";
    let clip="if(bathMirrorMode==1 && (world.z>=6.857 || kind==60)) discard;";
    if [a,b,clip].iter().any(|s|fragment.matches(*s).count()!=1){return None;}
    // Keep the clip, same color and all materials; no early fragment tests.
    let out=fragment.replacen(a,"const int bathMirrorMode=1;",1)
        .replacen(b,"const bool actorPresent=false;",1);
    (out.matches(clip).count()==1 && !out.contains("layout(early_fragment_tests)")).then_some(out)
}

// MirrorPack375: opt-in proof of the two actually expensive reflected packets only.
// No main material, shadow, depth, post-use, runtime or mirror stats composition.
fn mirror558_allowed()->bool{
 #[cfg(all(target_os="windows",feature="room-dev"))] {ordinary478_guard::mirror558_allowed()}
 #[cfg(not(all(target_os="windows",feature="room-dev")))] {false}
}
fn mirror558_main_scope(gl:&glow::Context)->bool{
 #[cfg(all(target_os="windows",feature="room-dev"))] {if mirror558_allowed(){let mut viewport=[0;4];unsafe{gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);return viewport==[0,0,1920,1080]&&gl.get_parameter_i32(glow::SAMPLES)==2;}}}
 let _=gl;true
}
fn mirror_pack375_mode()->u8{
    if mirror558_allowed(){return 2;}
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        let mode=match std::env::var("OPENANI_QA_MIRROR_PACK375").as_deref(){
            Ok("control")=>1,Ok("on")=>2,Ok("verify")=>3,Ok("verify-control")=>4,_=>return 0};
        if !cfg!(all(target_os="windows",feature="room-dev")) || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return 0;}
        const REQUIRED:&[(&str,&str)]=&[
            ("OPENANI_QA_SMALL346","1"),("OPENANI_QA_PASSIVE361","1"),("OPENANI_QA_TOOLWINDOW362","1"),
            ("OPENANI_QA_NO_ACTIVATE154","1"),("OPENANI_REGRESS_FULL_SIZE272","1920x1080"),
            ("OPENANI_LARGE_DEPTH","1"),("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),
            ("OPENANI_PERF_CANDIDATE329","1"),("OPENANI_QA_COMPACT347","1"),("OPENANI_QA_COMPACT349","1"),
            ("OPENANI_QA_GPU_PHASES277","1"),("OPENANIMATES_ROOM_MSAA","2"),
            ("OPENANI_ROOM_DEPTH_PREPASS","audited271"),
        ];
        const OPTIONAL:&[&str]=&[
            "OPENANI_QA_MIRROR_PACK375","OPENANI_QA_HOUR101","OPENANI_TEST_MATRIX",
            "OPENANI_VISUAL_QA_OUT","OPENANI_QA_COLD_LINK327","OPENANI_QA_PERF",
            "OPENANI_QA_CAPTURE_SECONDS280","OPENANI_SOFA_CAMERA","OPENANI_QA_HALL_CURTAIN",
            "OPENANI_QA_BEDROOM_CURTAIN","OPENANIMATES_ROOM_DIR","OPENANIMATES_OPAQUE_ROOM",
            "OPENANIMATES_START_IN_ROOM","OPENANIMATES_PROFILE","OPENANI_ROOM_TEXTURE_QUALITY",
        ];
        if !matches!((std::env::var("OPENANI_QA_HOUR101").as_deref(),std::env::var("OPENANI_TEST_MATRIX").as_deref()),
            (Ok("14"),Ok("15"))|(Ok("2"),Ok("0"))){eprintln!("MIRROR_PACK375 fallback hour/mask");return 0;}
        for &(k,v) in REQUIRED{if std::env::var(k).as_deref()!=Ok(v){eprintln!("MIRROR_PACK375 fallback required={k}");return 0;}}
        for (k,_) in std::env::vars_os(){
            let key=k.to_string_lossy().to_ascii_uppercase();
            if key.starts_with("OPENANI") && !REQUIRED.iter().any(|&(n,_)|n==key) && !OPTIONAL.contains(&key.as_str()){
                eprintln!("MIRROR_PACK375 fallback incompatible={key}");return 0;}
        }
        eprintln!("MIRROR_PACK375 selector mode={mode} isolated_reflection=true");
        mode
    })
}
fn mirror_pack375_scene(scene:&interior::Scene)->bool{
    if mirror_pack375_mode()==0{return false;}
    let check=||->Option<()>{
        if !scene.exact_static280 || scene.sections.len()<=7{return None;}
        const DOOR:&[(usize,usize)]=&[(0,63540),(1,8304),(2,4716),(46,13536)];
        const SHELL:&[(usize,usize)]=&[(0,576),(2,1932),(3,11772),(49,21690),(53,14424),(57,12426)];
        for (section,lo,hi,part,wing,wanted) in [
            (3usize,187623i32,277719i32,69i32,6u8,DOOR),
            (7usize,385428i32,448248i32,0i32,4u8,SHELL),
        ] {
            let sec=scene.sections.get(section)?;
            if scene.sections[section-1].end!=lo || sec.end!=hi || hi>scene.opaque || sec.wing!=wing
                || !sec.bath_mirror || sec.piece.is_some() || sec.panorama || sec.stock{return None;}
            let mut counts=[0usize;65];
            for &idx in scene.indices.get(lo as usize..hi as usize)?{
                let v=scene.vertices.get(idx as usize)?;
                if !v.iter().all(|f|f.is_finite()) || v[12]!=part as f32{return None;}
                let k=(v[11]+0.5) as i32;
                let Some(&(kind,_))=wanted.iter().find(|&&(w,_)|w as i32==k)else{return None;};
                // Same exact fractional finish encoding as pinned decor.rs: preserve finishSlot.
                let finish=match (part,k){(69,1|46)=>54.,(0,3)=>51.,(0,57)=>55.,_=>0.};
                if v[11]!=k as f32+finish/256.{return None;}
                counts[kind]+=1;
            }
            if wanted.iter().any(|&(k,n)|counts[k]!=n) || counts.iter().sum::<usize>()!=(hi-lo) as usize{return None;}
            eprintln!("MIRROR_PACK375 certified section={section} part={part} wing={wing} range={lo}..{hi} vertices=all exact_finish=true counts={wanted:?}");
        }
        Some(())
    };
    let ok=check().is_some();
    eprintln!("MIRROR_PACK375 proof packets={} indices={} exact_scene_all_indices={ok}",if ok{2}else{0},if ok{152916}else{0});
    ok
}
fn mirror_pack375_source(raw:&str,vert:&str,mode:u8)->Option<(String,&'static str)>{
    use sha2::{Digest,Sha256};
    if format!("{:x}",Sha256::digest(raw.as_bytes()))!="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a"
       || format!("{:x}",Sha256::digest(vert.as_bytes()))!="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef" {
        eprintln!("MIRROR_PACK375 fallback final source pair");return None;}
    const RANGES:&[(usize,usize)]=&[
        (78740,79501), // line 1611
        (79824,80471), // line 1629
        (80639,81421), // line 1641
        (81445,81554), // line 1657
        (81929,82081), // line 1667
        (82105,82608), // line 1672
        (82632,83822), // line 1682
        (83863,84015), // line 1702
        (87069,87139), // line 1754
        (87438,87540), // line 1764
        (87953,90531), // line 1774
        (90576,90943), // line 1820
        (90966,91000), // line 1829
        (91446,91768), // line 1837
        (91834,93560), // line 1844
        (93609,93647), // line 1871
        (93701,93893), // line 1874
        (93972,94029), // line 1879
        (94165,94779), // line 1883
        (94941,95635), // line 1898
        (95717,96063), // line 1914
        (96120,96479), // line 1922
        (96616,96812), // line 1932
        (97374,97545), // line 1943
        (97674,97971), // line 1949
        (98007,98087), // line 1957
        (98106,98264), // line 1961
        (98303,98491), // line 1966
        (98522,98688), // line 1971
        (98707,98789), // line 1976
        (98808,100123), // line 1980
        (100142,103392), // line 2006
        (103421,105665), // line 2065
        (105684,105896), // line 2109
        (105915,106051), // line 2115
        (106070,106465), // line 2120
        (106484,106633), // line 2128
        (106668,106991), // line 2132
        (107045,109050), // line 2138
        (109069,128287), // line 2169
        (128306,129205), // line 2467
        (129224,129403), // line 2483
        (129422,129844), // line 2489
        (129863,130355), // line 2498
        (130374,130464), // line 2508
        (130483,130712), // line 2512
        (130731,130803), // line 2517
        (130822,130903), // line 2521
        (131821,132028), // line 2541
        (132202,132840), // line 2547
        (134269,134587), // line 2581
        (134605,135092), // line 2588
        (135110,136103), // line 2599
        (136122,136159), // line 2618
        (136186,136253), // line 2620
        (136272,136429), // line 2622
        (136448,136684), // line 2626
        (138207,138707), // line 2654
        (138726,140592), // line 2663
        (140611,141706), // line 2696
        (141751,143112), // line 2715
        (144871,145360), // line 2772
        (145385,146033), // line 2783
        (146052,146242), // line 2794
        (146273,146442), // line 2798
        (146461,146549), // line 2802
        (146568,146660), // line 2804
        (146679,147007), // line 2807
        (147026,147069), // line 2813
        (147104,147789), // line 2815
        (147808,147852), // line 2830
        (152008,152150), // line 2910
        (153208,153366), // line 2938
        (153631,153774), // line 2946
        (158921,159135), // line 3028
        (159470,159776), // line 3038
        (159800,159972), // line 3045
        (163231,163510), // line 3102
        (167102,167387), // line 3159
        (168568,168955), // line 3185
        (173990,174220), // line 3280
        (187296,187827), // line 3499
        (198776,199268), // line 3701
        (201935,202250), // line 3753
        (202961,203121), // line 3771
        (203801,204290), // line 3783
        (204626,205040), // line 3797
        (205369,205682), // line 3811
        (205756,206143), // line 3817
        (206188,207157), // line 3824
        (208332,208736), // line 3858
        (208914,210330), // line 3870
        (210538,210726), // line 3900
        (213563,213900), // line 3943
        (214724,216022), // line 3960
        (216150,218670), // line 3987
        (228195,228468), // line 4197
        (228487,228632), // line 4203
        (228785,229880), // line 4207
        (230229,230876), // line 4232
        (231028,231181), // line 4247
        (231481,231810), // line 4254
        (231867,232298), // line 4263
        (232350,233097), // line 4271
        (234189,234613), // line 4301
        (234708,235059), // line 4310
        (235083,235351), // line 4318
        (235539,235784), // line 4324
        (236102,238345), // line 4335
        (238490,238827), // line 4373
    ];
    let mut out=raw.to_owned();
    if mode>=2{
        for &(a,b) in RANGES.iter().rev(){if a>=b || !out.is_char_boundary(a) || !out.is_char_boundary(b){return None;}out.replace_range(a..b,"");}
        if format!("{:x}",Sha256::digest(out.as_bytes()))!="b1f7c2c0d767e8fd938f6cbd6c2068b0d24e2e770ed08f374c32e70ed902bfbc"{return None;}
    }
    let source=mirror_source364(&out)?;
    let (want_raw,want_stage)=if mode==1{("7fc850abfacdf6130ddd28961c2f171527c851f9a582010dc643c2dc5b11ebdb","7b23b87fa8e82463432eddf26b70b3cc869bdb788bb924767088344b3b0c9889")}
        else{("4f5cb7ad232acfa7c4eadedade5d2f52a208f96dd47ef3ffcbf4dd5b6747b077","fb11cbd1424883ae8e70d5188bfd5b375d9a1fa51eff3af828e3854e39bb85df")};
    if format!("{:x}",Sha256::digest(source.as_bytes()))!=want_raw{return None;}
    eprintln!("MIRROR_PACK375 source mode={mode} bodies={} removed_bytes={} pairs=10 clip=true role_finish_unknown=true raw_sha={want_raw}",if mode==1{0}else{RANGES.len()},raw.len()-out.len());
    Some((source,want_stage))
}
#[cfg(target_os="windows")]
unsafe fn mirror_pack375_stage_cert(gl:&glow::Context,p:glow::Program,vs_expected:&str,fs_expected:&str)->bool{
    use sha2::{Digest,Sha256};
    use std::ffi::c_void;
    #[link(name="opengl32")]
    unsafe extern "system"{fn wglGetProcAddress(name:*const u8)->*const c_void;}
    unsafe fn proc(name:&[u8])->Option<*const c_void>{
        if name.last()!=Some(&0){return None;}
        let p=wglGetProcAddress(name.as_ptr());
        (p as usize>3 && p as usize!=usize::MAX).then_some(p)
    }
    let check=||->Option<(String,String)>{
        if !gl.get_program_link_status(p) || gl.get_error()!=glow::NO_ERROR{return None;}
        let attach:unsafe extern "system" fn(u32,i32,*mut i32,*mut u32)=std::mem::transmute(proc(b"glGetAttachedShaders\0")?);
        let param:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetShaderiv\0")?);
        let source:unsafe extern "system" fn(u32,i32,*mut i32,*mut u8)=std::mem::transmute(proc(b"glGetShaderSource\0")?);
        let mut ids=[0u32;4];let mut count=0;attach(p.0.get(),4,&mut count,ids.as_mut_ptr());
        if count!=2{return None;}
        let (mut vs,mut fs)=(None,None);
        for id in &ids[..2]{
            let (mut kind,mut len)=(0,0);
            param(*id,glow::SHADER_TYPE,&mut kind);param(*id,glow::SHADER_SOURCE_LENGTH,&mut len);
            if len<=1 || len>2_000_000{return None;}
            let mut bytes=vec![0u8;len as usize];let mut got=0;
            source(*id,len,&mut got,bytes.as_mut_ptr());
            if got<=0 || got>=len{return None;}
            bytes.truncate(got as usize);
            let sha=format!("{:x}",Sha256::digest(&bytes));
            match kind as u32{glow::VERTEX_SHADER if vs.is_none()=>vs=Some(sha),
                glow::FRAGMENT_SHADER if fs.is_none()=>fs=Some(sha),_=>return None}
        }
        if gl.get_error()!=glow::NO_ERROR{return None;}
        Some((vs?,fs?))
    };
    let Some((vs,fs))=check()else{eprintln!("MIRROR_PACK375 linked-stage readback rejected program={p:?}");return false;};
    let exact=vs==vs_expected && fs==fs_expected;
    eprintln!("MIRROR_PACK375 linked-stage program={p:?} vs={vs} fs={fs} expected_vs={vs_expected} expected_fs={fs_expected} exact={exact}");
    exact
}
#[cfg(not(target_os="windows"))]
unsafe fn mirror_pack375_stage_cert(_: &glow::Context,_:glow::Program,_:&str,_:&str)->bool{false}

fn room_class362_mode()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(feature="room-dev") || !super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || ["OPENANI_QA_BATH_ZONE364","OPENANI_QA_TILE_REGION365","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_WARDROBE_PRIMITIVE362","OPENANI_QA_SOC361","OPENANI_QA_ACTOR_LOOP360",
                "OPENANI_QA_PORTAL_ENERGY361","OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_PAIRED_LIGHT353",
                "OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_WARDROBE_ZERO355","OPENANI_QA_MASK351",
                "OPENANI_QA_STAGE355","OPENANI_QA_STAGE348","OPENANI_QA_RUNTIME_NIGHT282",
                "OPENANI_QA_PRESHADER324","OPENANI_QA_COST327","OPENANI_QA_KIND_MASK351",
                "OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_HALL_SUN_DIAG","OPENANI_QA_HALLWOOD303",
                "OPENANI_QA_PARALLEL354","OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_QA_PROGRAM_CACHE335"]
                .iter().any(|k|std::env::var_os(k).is_some()){return 0;}
        match std::env::var("OPENANI_QA_ROOM_CLASS362").as_deref(){Ok("control")=>1,Ok("on")=>2,_=>0}
    })
}
fn room_class362_target(key:(i32,i32))->Option<bool>{
    // Sofa75 deforms only X/Y; floors88/89 immutable; quilt92 moves
    // z nonpositively; desk93 and shelf95 have no z transform.
    // Phone94, beanbag, roof and generic groups excluded.
    match key.0{75|89=>Some(true),88|92|93|95=>Some(false),_=>None}
}
fn room_class362_bit(key:(i32,i32))->u64{
    SOLID_KEYS.iter().position(|&k|k==key).and_then(|i|1u64.checked_shl(i as u32)).unwrap_or(0)
}
fn room_class362_proof(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))])->u64{
    if room_class362_mode()==0 || !scene.exact_static280 || SOLID_COUNT>64{return 0;}
    let mut good=0u64;let mut bad=0u64;
    let mut counts=[0u32;SOLID_COUNT];
    for &(lo,hi,key) in spans{
        let Some(hall)=room_class362_target(key)else{continue;};
        let bit=room_class362_bit(key);if bit==0{continue;}
        let valid=lo>=0 && hi>lo && hi<=scene.opaque && lo%3==0 && hi%3==0
            && scene.indices.get(lo as usize..hi as usize).is_some_and(|ids|ids.iter().all(|&j|
                scene.vertices.get(j as usize).is_some_and(|v|{
                    // Pinned VS globally tagged packet can be translated
                    // anywhere. Exclude tag and actual seam via strict margin.
                    v.iter().all(|f|f.is_finite()) && v[12]==key.0 as f32
                        && (v[6] < -183.011 || v[6] > -180.989)
                        && (if hall{v[2]>3.01}else{v[2]<2.99})
                })));
        if valid{good|=bit;counts[bit.trailing_zeros() as usize]+=(hi-lo) as u32;}else{bad|=bit;}
    }
    let proof=good&!bad;
    for (i,&key) in SOLID_KEYS.iter().enumerate(){
        let bit=1u64<<i;
        if proof&bit!=0{eprintln!("ROOM_CLASS362 certified key={key:?} hall={} indices={}",room_class362_target(key).unwrap(),counts[i]);}
        else if bad&bit!=0{eprintln!("ROOM_CLASS362 uncertified key={key:?} retained_stock=true");}
    }
    proof
}
fn early_part347(part:i32)->bool {matches!(part,24|25|70|71|82|84|85|86|87)}
fn early_kind347(kind:i32)->bool {matches!(kind,0|1|2|3|5|29|32|42|44|46|48|49|55|56|57|61)}
fn early_vertex321(v:&interior::Vertex)->bool{
    let part=(v[12]+0.5) as i32;
    let kind=(v[11]+0.5) as i32;
    v.iter().all(|f|f.is_finite())
        && early_part347(part)
        && early_kind347(kind)
}
fn depth_section304(section:&interior::Section)->bool{
    section.piece.is_none() && !section.panorama && !section.stock &&
    section.snack_recipe.is_none() && section.monster_lod.is_none() &&
    !section.entry_hidden284 && section.main_slices269.is_empty() &&
    section.wardrobe_slices273.is_empty()
}
fn scene_prep357_enabled()->bool{
    cfg!(feature="room-dev") && (candidate329_on() || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some())
        && std::env::var("OPENANI_PERF_SCENE_PREP357").as_deref()==Ok("1")
}
fn dense305_requested357()->bool{
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_EARLY_DENSE305").as_deref()==Ok("1")
}
fn depth_triangle304(a:&interior::Vertex,b:&interior::Vertex,c:&interior::Vertex,dense_snapshot357:Option<bool>)->bool{
    let pos=|v:&interior::Vertex|vec3(v[0],v[1],v[2]);
    let twice_area=(pos(b)-pos(a)).cross(pos(c)-pos(a));
    // Preserve the legacy predicate exactly. Both appended depth and early
    // color plans use this same function.
    let dense305=dense_snapshot357.unwrap_or_else(dense305_requested357)
        && matches!(((a[12]+0.5) as i32,(a[11]+0.5) as i32),(89,1)|(0,12))
        && [a,b,c].iter().all(|v|v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
            && v[2]>3.0001 && (v[12]+0.5) as i32==(a[12]+0.5) as i32
            && (v[11]+0.5) as i32==(a[11]+0.5) as i32);
    !((!dense305 && twice_area.length_squared()<0.000004) || [a,b,c].iter().any(|v|
       matches!((v[11]+0.5) as i32,13|21|22|27|34) ||
       matches!((v[12]+0.5) as i32,30|74|103|107|153|181)))
}
fn hallwood303()->bool{
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_HALLWOOD303").as_deref()==Ok("1")
}
fn roof_solid299()->bool {
    if candidate329_on(){return true;}
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var("OPENANI_QA_ROOF_SOLID299").as_deref()==Ok("1")
}
fn bedroom_key293(part:i32,kind:i32)->bool {
    (part==0 && kind==3) || matches!(part,88|92|93|94|95)
}

struct KitchenMainQa {
    masked351:Option<(u8,Box<KitchenMainQa>)>,
    idle353:Option<Box<KitchenMainQa>>,
    solid_part:Option<(i32,i32)>,
    group:Option<interior::AssemblyMainQa>,
    entry_coverage287:Option<bool>,
    kind_mask351:Option<u128>,
    program:glow::Program,
    uniforms:UniformCache,
    on:bool,
}
// QA-only. A mask bit means that exact uploaded +0.0 channel may be
// compiled out. Do not infer this from the light target or time of day.
fn mask351_mode()->u8 {
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || !super::super::small346() {return 0;}
        match std::env::var("OPENANI_QA_MASK351").as_deref(){
            Ok("control")=>128, Ok("14")=>14, Ok("15")=>15, _=>0,
        }
    })
}
fn mask351_ok(mask:u8,zones:[f32;4])->bool {
    matches!(mask,14|15) && zones.iter().enumerate()
        .all(|(i,v)|v.is_finite() && (mask & (1u8<<i)==0 || v.to_bits()==0))
}
// All audited room fragment and shared prelude references are individual
// xyzw components. Refuse a swizzle, an ambiguous identifier, or an lvalue
// instead of silently changing a different expression.
fn mask351_rewrite(src:&str,mask:u8)->Result<(String,usize),String>{
    if !matches!(mask,14|15){return Err("MASK351 unrecognized mask".into());}
    let bytes=src.as_bytes();
    let ident=|b:u8|b.is_ascii_alphanumeric()||b==b'_';
    let mut out=String::with_capacity(src.len());
    let (mut pos,mut count)=(0usize,0usize);
    for (i,_) in src.match_indices("zones."){
        if i>0 && ident(bytes[i-1]){continue;}
        let j=i+"zones.".len();
        let lane=match bytes.get(j).copied(){
            Some(b'x')=>0,Some(b'y')=>1,Some(b'z')=>2,Some(b'w')=>3,
            _=>return Err("MASK351 unknown component".into()),
        };
        if bytes.get(j+1).is_some_and(|&b|ident(b)){
            return Err("MASK351 non-scalar swizzle".into());
        }
        let tail=src[j+1..].trim_start();
        if (tail.starts_with('=') && !tail.starts_with("=="))
            || ["+=","-=","*=","/=","++","--"].iter().any(|op|tail.starts_with(*op)){
            return Err("MASK351 unexpected lvalue".into());
        }
        if mask&(1u8<<lane)==0 {continue;}
        out.push_str(&src[pos..i]);
        out.push_str("(0.0)");
        pos=j+1;
        count+=1;
    }
    out.push_str(&src[pos..]);
    if count==0{return Err("MASK351 no selected channels".into());}
    Ok((out,count))
}
fn idle353_mode()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(feature="room-dev") || !super::super::small346()
            || std::env::var("OPENANI_QA_COMPACT347").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_COMPACT349").as_deref()!=Ok("1")
            || std::env::var_os("OPENANI_QA_PAIRED_LIGHT353").is_some() 
             || std::env::var_os("OPENANI_QA_SPEC_SUPPORT353").is_some() 
             || mask351_mode()!=0{return 0;}
        match std::env::var("OPENANI_QA_IDLE_PLACEMENT353").as_deref(){
            Ok("control")=>1,Ok("on")=>2,_=>0,
        }
    })
}
fn idle353_allowed(frame:&Frame)->bool{
    !frame.carried[0] && !frame.carried[1] && frame.phone[0].is_finite()
        && frame.phone[0]<=0.5 && frame.pose.footprints124.count<=0
}
fn idle353_source(source:&str)->Option<String>{
    // Keep exact shader math and code for all live effects. Specialize only
    // the two audited independent placement predicates in the linked 9999.
    let a="if((carried.x>.5 || carried.y>.5 || phoneState.x>.5) && n.y>.91){";
    let b="if(extraLandingCount124>0 && n.y>.91){";
    let end="bool boardHalf=";
    let ai=source.find(a)?;let bi=source.find(b)?;
    let ei=source.find(end).or_else(||source.find("bool boardHalf ="))?;
    if ai>=bi || bi>=ei || source.matches(a).count()!=1 || source.matches(b).count()!=1{return None;}
    let mut out=source.to_owned();
    out.insert_str(bi+3,"false && ");
    out.insert_str(ai+3,"false && ");
    Some(out)
}
impl KitchenMainQa {
    fn select353(&self,frame:&Frame)->&Self{
        if let Some(variant)=self.idle353.as_ref(){
            if idle353_allowed(frame){return variant.as_ref();}
        }
        self.select351(frame.light.zones)
    }
    fn select351(&self,zones:[f32;4])->&Self{
        match self.masked351.as_ref(){
            Some((mask,variant)) if mask351_ok(*mask,zones)=>variant.as_ref(),
            _=>self,
        }
    }
}
#[cfg(test)]
mod mask351_tests{
    use super::*;
    #[test] fn exact_mask_and_fallback(){
        assert!(mask351_ok(14,[1.,0.,0.,0.]));
        assert!(mask351_ok(14,[0.;4]));
        assert!(mask351_ok(15,[0.;4]));
        assert!(!mask351_ok(15,[1.,0.,0.,0.]));
        for v in [0.00001,-0.,f32::NAN,f32::INFINITY]{
            for i in 1..4{
                let mut z=[1.,0.,0.,0.];z[i]=v;
                assert!(!mask351_ok(14,z));
            }
        }
        assert!(!mask351_ok(14,[f32::NAN,0.,0.,0.]));
        let (s,n)=mask351_rewrite("uniform vec4 zones; float x=zones.x+zones.y+zones.w;",14).unwrap();
        assert_eq!(n,2);
        assert_eq!(s,"uniform vec4 zones; float x=zones.x+(0.0)+(0.0);");
        assert!(mask351_rewrite("zones.yx",14).is_err());
        assert!(mask351_rewrite("zones.y = 1.;",14).is_err());
    }
}
struct Night282 {
    program:Option<glow::Program>,
    uniforms:UniformCache,
    depth_only:Option<glow::UniformLocation>,
    samplers:bool,
    liquid:Option<i32>,
    allow:bool,
    flavor:&'static str,
}
struct LiquidGpu127 {
    vao:glow::VertexArray,
    buffer:glow::Buffer,
    stamp:Option<(usize,i16,u16)>,
    count:i32,
}
struct Mesh {
    #[cfg(all(target_os="windows",feature="room-dev"))] domain521_cert:bool,
    #[cfg(all(target_os="windows",feature="room-dev"))] assembly541_cert:[bool;2],
    #[cfg(all(target_os="windows",feature="room-dev"))] corridor553_cert:bool,
    #[cfg(all(target_os="windows",feature="room-dev"))] bath555_cert:bool,
    #[cfg(all(target_os="windows",feature="room-dev"))] kitchen556_cert:bool,
    uniform_depth367_mesh:bool,
    shadow_rect372_chair:Option<shadow_rect372::Chair>,
    door_partition381:Option<shadows::DoorPartition381>,
    door_mode381:std::cell::Cell<u8>,
    door_stats381:std::cell::Cell<(u32,u32,bool)>,
    draw_probe306:std::cell::RefCell<draw306::Probe>,
    large_depth:Vec<(i32,i32)>,extra_depth442:Vec<(i32,i32)>,
    solid_spans:Vec<(i32,i32,(i32,i32))>,
    late_domains367:LateDomains367,
    bath425:Vec<(i32,i32)>,
    living435:Vec<(i32,i32)>,
    generic_nk373:Vec<GenericNk373Span>,
    mirror_pack375:bool,
    #[cfg(all(target_os="windows",feature="room-dev"))] mirror598_cert:bool,
    kind_masks351:KindMasks351,
    room_proof362:u64,
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    index: glow::Buffer,
    fallback: (glow::VertexArray, glow::Buffer),
    sections: Vec<interior::Section>,
    mirror_batches: Vec<Vec<bath_mirror::Batch>>,
    known_liquid_cavity127:bool,
    exact_static280:bool,
    assembly_main_qa:[Vec<(i32,i32)>;2],
    phone_hand_indices150:i32,
    transparent: Vec<(i32,u32,u16,Option<usize>)>,
    opaque: i32,
    body_start: i32,
    water_start: i32,
    mist_start: i32,
    total: i32,
}

// Private diagnostic: actual renderer frame snapshots, not Room/player state edits.
// Known benchmark camera/ray targets; full open-door static holds plus doorway states.
const STATIC_WARM382:[([f32;3],[f32;3],[f32;2]);13]=[
    ([0.,1.58,4.50],[0.,1.35,3.0],[0.,0.]),
    ([0.,1.58,4.50],[0.,1.35,3.0],[1.,0.]),
    ([4.54,1.471,3.81],[3.32,1.58,3.84],[1.,1.]),
    ([3.02,1.58,4.93],[0.55,1.27,7.92],[0.,1.]),
    ([3.02,1.58,4.93],[0.55,1.27,7.92],[1.,1.]),
    ([-0.32,1.55,5.58],[0.23,0.76,6.42],[1.,1.]),
    ([-1.74,1.69,8.39],[-3.11,0.88,7.78],[1.,1.]),
    ([-1.78,1.58,5.57],[-3.47,1.30,6.85],[1.,1.]),
    ([1.10,1.58,2.13],[2.115,1.14,2.508],[1.,1.]),
    ([-0.58,1.49,-0.02],[1.142,1.02,-1.34],[1.,1.]),
    ([5.1000004,1.58,5.9700003],[5.428,1.37,6.81],[1.,1.]),
    ([5.1000004,1.58,5.9700003],[5.428,1.37,6.81],[0.,1.]),
    ([5.1000004,1.58,5.9700003],[4.881,0.98,6.659],[1.,1.]),
];
fn static_warm382_tub_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::bath583_prevalidated()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn static_warm382_mirror589_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::mirror589_prevalidated()&&static_warm382_tub_enabled()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn static_warm382_mirror589_index(step:usize)->Option<usize>{
    if static_warm382_mirror589_enabled()&&(matches!(step,14|15)||step==16&&bath592_enabled()){Some(step-14)}else{None}
}
const MIRROR589_RASTERS:[[i32;2];3]=[[384,384],[384,512],[256,512]];
// 586 exact ordinary camera bits for roots 1831 and 1679. The target field is only a fallback for non-FHD viewport; the real warm uses the recorded matrix at FHD aspect.
const MIRROR589_EYES:[[u32;3];2]=[[1083036664,1070108100,1084076459],[1083311499,1070218609,1084329674]];
const MIRROR589_MATRICES:[[u32;16];2]=[
 [3210534579,1021610981,1037922096,1037911518,819868937,1069731605,3190366270,3190358191,1036172311,1048681497,1065035554,1065023556,1079426548,3228589629,3231973561,3231818980],
 [3210600066,1023202652,1028824861,1028814800,819868937,1069027500,3199851257,3199842379,1027869063,1057952545,1064198161,1064186774,1080927355,3232203065,3230520527,3230367005]
];
// Combined proof exact recorded roots 1723 and 611, only preACK.
const BATH590_EYES:[[u32;3];2]=[[1083023225,1070218609,1083954514],[1082220169,1070218609,1085047543]];
const BATH590_MATRICES:[[u32;16];2]=[
 [3210621716,995965174,1006919475,1006913152,2942186773,1069458613,3196452714,3196446313,1005447361,1053728092,1064780572,1064768760,1081316817,3230313207,3230444230,3230290763],
 [3192631193,1053494632,1064338726,1064327236,2975741201,1069449770,3196536938,3196530476,1062751041,1035941713,1046642676,1046631856,3228568340,3230575094,3230963217,3230809372]
];
fn bath590_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::bath590_entry_prevalidated()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn bath597_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::bath597_prevalidated()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn bath595_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::bath595_prevalidated()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn bath593_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::bath593_prevalidated()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn bath592_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]{ordinary478_guard::bath592_prevalidated()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
const BATH592_EYE:[u32;3]=[1082689630,1070218609,1085161818];
const BATH592_MATRIX:[u32;16]=[3193514071,1055073095,1064124680,1064113346,853423374,1069327139,3197626359,3197619102,1062697255,1038412234,1047469004,1047457582,3228266022,3231354633,3231348448,3231194322];
fn warm589_eye(idx:usize)->[u32;3]{if idx==2{BATH592_EYE}else if bath590_enabled(){BATH590_EYES[idx]}else{MIRROR589_EYES[idx]}}
fn warm589_matrix(idx:usize)->[u32;16]{if idx==2{BATH592_MATRIX}else if bath590_enabled(){BATH590_MATRICES[idx]}else{MIRROR589_MATRICES[idx]}}

fn mirror598_enabled()->bool{
 #[cfg(all(target_os="windows",feature="room-dev"))]{static_warm382_mirror589_enabled()&&bath592_enabled()&&ordinary478_guard::mirror598_prevalidated()}
 #[cfg(not(all(target_os="windows",feature="room-dev")))]{false}
}
fn warm598_index(step:usize)->Option<usize>{if mirror598_enabled()&&matches!(step,17|18){Some(step-17)}else{None}}
const MIRROR598_EYE:[[u32;3];2]=[[1084665188,1070218609,1085700629],[1082395199,1070218609,1085422532]];
const MIRROR598_MATRIX:[[u32;16];2]=[[3201557436,3192903467,3210651768,3210641132,836646163,1069763379,3189331643,3189324318,3208860454,1038186359,1056017016,1056005478,1087386844,3221068122,1073769875,1074057234],[3186042690,1058135367,1064025497,1064014236,2984129809,1068978020,3200176023,3200166908,1063014936,1033439556,1039619296,1039607481,3230301524,3231774150,3229419259,3229113678]];
const MIRROR598_WORK:[[u64;8];2]=[[1,27564,1,100482,1,200724,1,104727],[0,0,0,0,1,200724,1,104727]];
fn static_warm382_len()->usize{STATIC_WARM382.len()+usize::from(static_warm382_tub_enabled())+2*usize::from(static_warm382_mirror589_enabled())+usize::from(static_warm382_mirror589_enabled()&&bath592_enabled())+2*usize::from(mirror598_enabled())}
fn static_warm382_view(step:usize)->Option<([f32;3],[f32;3],[f32;2])>{
    if let Some(idx)=warm598_index(step){let eye=MIRROR598_EYE[idx].map(f32::from_bits);let m=MIRROR598_MATRIX[idx].map(f32::from_bits);Some((eye,[eye[0]+m[3],eye[1]+m[7],eye[2]+m[11]],[1.,1.]))}
    else if let Some(idx)=static_warm382_mirror589_index(step){
        let eye=warm589_eye(idx).map(f32::from_bits);let m=warm589_matrix(idx).map(f32::from_bits);
        Some((eye,[eye[0]+m[3],eye[1]+m[7],eye[2]+m[11]],[1.,1.]))
    }else if step==13&&static_warm382_tub_enabled(){Some(([5.1000004,1.58,5.9700003],[6.055,0.43,5.81],[1.,1.]))}
    else{STATIC_WARM382.get(step).copied()}
}
#[derive(Default)]
struct StaticWarm382 {generation:u64,stage:usize,awaiting:bool,finished:bool,failed:bool,started:Option<std::time::Instant>,stock_fallback:std::collections::HashSet<(i32,i32)>,direct567_pending:Option<(usize,usize)>,direct567_ctx:Option<usize>,bath574_pending:Option<(usize,usize)>,bath574_ctx:Option<usize>,mirror581_pending:Option<(usize,usize,glow::Program)>,mirror581_ctx:Option<(usize,glow::Program)>,bath583_pending:Option<(usize,usize)>,bath583_ctx:Option<usize>,mirror589_pending:Option<(usize,usize,glow::Program)>,mirror589_ctx:[Option<(usize,glow::Program)>;3],bath590_pending:Option<(usize,usize)>,bath590_ctx:[Option<usize>;3],wall595_pending:Option<(usize,usize,glow::Program)>,wall595_ctx:Option<(usize,glow::Program)>,tile597_pending:Option<(usize,usize)>,tile597_ctx:[Option<usize>;3],mirror598_pending:Option<(usize,usize,glow::Program)>,mirror598_ctx:[Option<(usize,glow::Program)>;2]}
#[inline] pub(super) fn ordinary478_slot()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {ordinary478_guard::slot_valid()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {false}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
fn ordinary478_region(eye:Vec3)->usize{
    if !(1.48..=1.68).contains(&eye.y){return usize::MAX;}
    if (-1.99..=-1.68).contains(&eye.x)&&(4.04..=5.70).contains(&eye.z){0}
    else if (-0.44..=-0.20).contains(&eye.x)&&(5.48..=6.82).contains(&eye.z){1}
    else if (0.05..=1.40).contains(&eye.x)&&(3.82..=4.02).contains(&eye.z){2}
    else{usize::MAX}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
fn ordinary478_foreground()->bool{
    #[link(name="user32")]
    extern "system" {
        fn GetForegroundWindow()->*mut std::ffi::c_void;
        fn GetWindowThreadProcessId(hwnd:*mut std::ffi::c_void,pid:*mut u32)->u32;
    }
    unsafe{let hwnd=GetForegroundWindow();let mut pid=0u32;!hwnd.is_null()&&GetWindowThreadProcessId(hwnd,&mut pid)!=0&&pid==std::process::id()}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
fn ordinary478_scope_sha(frame:&Frame)->Option<String>{
    use sha2::{Digest,Sha256};
    let mut hash=Sha256::new();
    hash.update(b"ordinary478-light-material-scope-v1");
    // Pin actual rendered values for lights, curtains, color/material choices
    // and the opened furniture state; do not pin view or moving actor position.
    hash.update(frame.pose.variants.to_le_bytes());hash.update([frame.pose.bed_style,frame.pose.desk_style,frame.pose.fridge_note]);
    hash.update(frame.bath_textiles2.to_le_bytes());
    let l=&frame.light;
    let mut push=|x:f32|->Option<()>{
        if !x.is_finite(){return None;}
        hash.update(x.to_bits().to_le_bytes());Some(())
    };
    for x in l.sources.into_iter().chain([l.sky,l.rain,l.ceiling,l.sash,l.bedside_level115,l.hall_curtain,l.hall_curtain_lag])
        .chain(l.slope).chain(l.zones).chain(l.strip).chain(l.curtain_dynamics)
        .chain(l.lamp_arm.to_cols_array()).chain(l.desk_lamp.to_cols_array())
        .chain(frame.pose.home).chain(frame.pose.fridge_doors).chain(frame.pose.joints)
        .chain(frame.pose.drawers).chain(frame.pose.wardrobe_motion).chain(frame.pose.cabinet_doors)
        .chain([frame.contact_strength158,frame.bath_privacy203]){
        push(x)?;
    }
    for x in frame.pose.accents.iter().flatten().chain(frame.pose.papers.iter().flatten()).chain(frame.pose.floors.iter().flatten()){push(*x)?;}
    Some(format!("{:x}",hash.finalize()))
}
pub(super) fn pack494_mode()->u8{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {ordinary478_guard::pack494_mode()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {0}
}
pub(super) fn timing486_mode()->u8{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {ordinary478_guard::timing_mode()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {0}
}
pub(super) fn scripted484_enabled()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {ordinary478_guard::scripted()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {false}
}
pub(super) fn scripted484_foreground()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {ordinary478_foreground()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {false}
}
pub(super) fn scripted484_region(eye:Vec3)->usize{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {ordinary478_region(eye)}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {let _=eye;usize::MAX}
}
pub(super) fn scripted484_count(leg:usize)->usize{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {uniform_depth367_sample::scripted484_count(leg)}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {let _=leg;0}
}
pub(super) fn scripted484_failed()->bool{
    #[cfg(all(target_os="windows",feature="room-dev"))]
    {uniform_depth367_sample::scripted484_failed()}
    #[cfg(not(all(target_os="windows",feature="room-dev")))]
    {true}
}
pub(super) fn static_warm382_play_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||cfg!(target_os="windows")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382_PLAY").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STARTUP356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_ASYNC_SPECIALISTS357").as_deref()==Ok("1")
        && std::env::var("OPENANI_SOLID_SHADER").as_deref()==Ok("1")
        && (std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("control")||(std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("both")&&rebase551_allowed()))
        && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::args_os().any(|a|a=="--game-room")
        && ["OPENANI_VISUAL_QA_OUT","OPENANI_PERF_PREVIEW_PASSIVE359","OPENANI_PERF_PREVIEW_NO_ACTIVATE356",
            "OPENANI_PERF_STATIC_PREWARM382_POSTDOOR","OPENANI_PERF_DOOR_FREEZE380"].iter().all(|k|std::env::var_os(k).is_none())
        && (ordinary478_slot() || std::env::current_exe().ok().and_then(|p|p.canonicalize().ok()).is_some_and(|actual|
            std::path::Path::new("X:\\OfflineQA\\Performance280-Lab\\Preview356\\OpenANImates-dev356.exe")
                .canonicalize().ok()==Some(actual))))
}

// Private normal-context QA only; never a shipped graphics setting.
pub(super) fn overview390_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||cfg!(all(feature="room-dev",target_os="windows"))
        && std::env::var("OPENANI_PERF_OVERVIEW_POSTWARM390").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_ASYNC_SPECIALISTS357").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("control")
        && ["OPENANI_VISUAL_QA_OUT","OPENANI_QA_PERF","OPENANI_PERF_STATIC_PREWARM382_PLAY","OPENANI_PERF_FLIGHT_POSTWARM388","OPENANI_PERF_STATIC_PREWARM382_POSTDOOR"].iter().all(|k|std::env::var_os(k).is_none())
        && std::env::args_os().any(|a|a=="--game-room")
        && std::env::current_exe().ok().is_some_and(|e|{
            let Some(slot)=e.parent()else{return false};let Some(run)=slot.parent()else{return false};let Some(parent)=run.parent()else{return false};
            let tag=run.file_name().and_then(|n|n.to_str()).and_then(|n|n.strip_prefix("StaticPrewarm382-"));
            e.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe") && slot.file_name().is_some_and(|n|n=="Preview356")
                && tag.is_some_and(|n|n.len()==32 && n.bytes().all(|b|b.is_ascii_hexdigit()))
                && parent.canonicalize().ok()==std::path::Path::new("X:\\OfflineQA\\Performance280-Lab\\Proof").canonicalize().ok()
        }))
}
static OVERVIEW390_STATE:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
static OVERVIEW390_PAINTS:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
pub(super) fn overview390_parked(){OVERVIEW390_STATE.store(1,std::sync::atomic::Ordering::SeqCst);}
pub(super) fn overview390_state()->u8{OVERVIEW390_STATE.load(std::sync::atomic::Ordering::SeqCst)}
fn overview390_cutaway()->bool{overview390_enabled() && overview390_state()==1}
fn overview390_fail(reason:&str){eprintln!("OVERVIEW390 FAIL {reason}");OVERVIEW390_STATE.store(3,std::sync::atomic::Ordering::SeqCst);}
fn static_warm382_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||startup_observe358()
        && (static_warm382_play_enabled() || (std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_EFRAME_VIEWPORT369").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_ASYNC_SPECIALISTS357").as_deref()==Ok("1")
        && std::env::var("OPENANI_SOLID_SHADER").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("control")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var_os("OPENANI_PERF_DOOR_FREEZE380").is_none()
        && std::env::current_exe().ok().is_some_and(|exe|exe.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe") &&
            exe.parent().and_then(|p|p.parent()).and_then(|p|p.file_name()).and_then(|n|n.to_str())
                .and_then(|n|n.strip_prefix("StaticPrewarm382-")).is_some_and(|s|s.len()==32&&s.bytes().all(|c|c.is_ascii_hexdigit()))))))
}
struct Frame {
    ordinary478_scope:bool,
    anisotropy: u16,
    render_scale: u16,
    auto_eye:bool,
    indirect_mode:u16,
    kitchen_effects:u16,
    shadow_quality: u16,
    contact_strength158:f32,
    depth_prepass: bool,
    large_depth_allowed:bool,
    flight_material329:bool,
    entry_depth283:bool,
    bath_depth285:bool,
    entry_cull284:Option<bool>,
    portal350:Option<bool>,
    roof352:Option<bool>,
    wardrobe_primitive362:Option<bool>,
    slice_camera269: bool,
    wardrobe_camera273: bool,
    bath_mirror_enabled:bool,
    bath_aux192:[f32;2],
    bath_air203:([f32;4],[f32;4],[f32;4]),
    bath_trace258:([[f32;4];12],[[f32;4];3],[f32;4]),
    towel_laundry225:[f32;4],
    bath_warmer222:[f32;4],
    bath_textiles2:i32,
    bath_privacy203:f32,
    pose: interior::Pose,
    matrix: Mat4,
    eye: Vec3,
    light: Lighting,
    carried: [bool;2],
    screens: [Option<screens::Snapshot>;4],
    screen_visibility:[bool;4],
    phone: [f32;3],
    desk_glow:[[f32;4];4],
    desk_display140:[f32;4],
    desk_rig141:[f32;4],
    focus:[f32;4],
    finger_release:[f32;2],
    system: [bool;2],
    tv_bgra:bool,
    visible_wings:u8,
    avatar: Vec<interior::Vertex>,
}

mod soc361 {
// SOC361 telemetry-only draft. No draw filtering, source geometry edits or GL calls.
use super::*;
const W:usize=64;const H:usize=36;const N:usize=W*H;
const DEPTH_BIAS:f64=0.0005;
const XY_MARGIN:f64=0.004; // >=2 px at 1920x1080, conservative on both axes.
#[derive(Clone,Copy)]
struct Patch{role:u8,axis:usize,plane:f32,lo:[f32;2],hi:[f32;2]}
pub(super) fn enabled()->bool {
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_SOC361").as_deref()==Ok("telemetry")
}
fn patches()->Option<&'static [Patch]> {
    static P:std::sync::OnceLock<Option<Vec<Patch>>>=std::sync::OnceLock::new();
    P.get_or_init(|| {
        use sha2::{Digest,Sha256};use std::io::Read;
        let expected=std::env::var("OPENANI_QA_SOC361_SHA256").ok()?;
        if expected.len()!=64 || !expected.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
        let mut data=Vec::new();
        std::fs::File::open(r#"X:\OfflineQA\Performance280-Lab\Proof\Materials\SOC361-planar-proof.json"#).ok()?.take(512*1024+1).read_to_end(&mut data).ok()?;
        if data.len()>512*1024 || !format!("{:x}",Sha256::digest(&data)).eq_ignore_ascii_case(&expected){return None;}
        let v:serde_json::Value=serde_json::from_slice(&data).ok()?;
        if v["schema"].as_str()!=Some("SOC361-planar-proof-v1") || v["runtime_approval"].as_bool()!=Some(false)
           || v["assets"]["assets/studio.glb"].as_str()!=Some("f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd")
           || v["assets"]["furniture.json"].as_str()!=Some("e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f")
           || v["assets"]["room.vert"].as_str()!=Some("f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f")
           || v["assets"]["room.frag"].as_str()!=Some("2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5"){return None;}
        let mut out=Vec::new();
        for p in v["planes"].as_array()? {
            let role=match p["name"].as_str()?{"HallShell"=>1,"Shell"=>2,"BathShell"=>3,"EntryShell"=>4,"Roof"=>5,_=>return None};
            let axis=usize::try_from(p["axis"].as_u64()?).ok()?;if axis>=3{return None;}
            let plane=p["plane"].as_f64()? as f32;if !plane.is_finite(){return None;}
            for quad in p["quads"].as_array()?{
                let lo=[quad["lo"][0].as_f64()? as f32,quad["lo"][1].as_f64()? as f32];
                let hi=[quad["hi"][0].as_f64()? as f32,quad["hi"][1].as_f64()? as f32];
                if !(lo[0].is_finite() && lo[1].is_finite() && hi[0].is_finite() && hi[1].is_finite() && lo[0]<hi[0] && lo[1]<hi[1]){return None;}
                out.push(Patch{role,axis,plane,lo,hi});
                if out.len()>34{return None;}
            }
        }
        if out.len()!=34{return None;}
        eprintln!("SOC361 proof loaded quads={} telemetry_only=true",out.len());Some(out)
    }).as_deref()
}
fn point(p:Patch,x:f32,y:f32)->Vec3 { match p.axis{0=>vec3(p.plane,x,y),1=>vec3(x,p.plane,y),_=>vec3(x,y,p.plane)} }
fn project(vp:Mat4,p:Vec3)->Option<[f64;3]> {
    let q=vp*p.extend(1.);
    if !q.is_finite() || q.w<=0.10 || q.z+q.w<=0.01 || q.w-q.z<=0.01{return None;}
    let q=q/q.w;Some([q.x as f64,q.y as f64,q.z as f64])
}
fn cross(a:[f64;3],b:[f64;3],x:f64,y:f64)->f64 {(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0])}
fn span(lo:f64,hi:f64,n:usize)->Option<(usize,usize)> {
    if !lo.is_finite() || !hi.is_finite() || lo>hi || hi< -1. || lo>1.{return None;}
    let a=((lo.clamp(-1.,1.)+1.)*0.5*n as f64).floor() as usize;
    let b=((hi.clamp(-1.,1.)+1.)*0.5*n as f64).floor() as usize;
    Some((a.min(n-1),b.min(n-1)))
}
struct Map { z:[f64;N],quads:u32,covered:u32 }
impl Map {
    fn new()->Self {Self{z:[f64::INFINITY;N],quads:0,covered:0}}
    fn add(&mut self,vp:Mat4,p:Patch){
        let Some(q0)=project(vp,point(p,p.lo[0],p.lo[1]))else{return;};
        let Some(q1)=project(vp,point(p,p.hi[0],p.lo[1]))else{return;};
        let Some(q2)=project(vp,point(p,p.hi[0],p.hi[1]))else{return;};
        let Some(q3)=project(vp,point(p,p.lo[0],p.hi[1]))else{return;};
        let q=[q0,q1,q2,q3];let mut sign=0.;
        // Strict convex screen projection. Degenerate/sliver quads fail open.
        for i in 0..4{
            let a=q[i];let b=q[(i+1)%4];let c=q[(i+2)%4];let s=cross(a,b,c[0],c[1]);
            if !s.is_finite() || s.abs()<1e-10 || (i>0 && s*sign<=0.){return;}
            if i==0{sign=s.signum();}
        }
        let xlo=q.iter().map(|p|p[0]).fold(f64::INFINITY,f64::min);
        let xhi=q.iter().map(|p|p[0]).fold(f64::NEG_INFINITY,f64::max);
        let ylo=q.iter().map(|p|p[1]).fold(f64::INFINITY,f64::min);
        let yhi=q.iter().map(|p|p[1]).fold(f64::NEG_INFINITY,f64::max);
        let Some((xa,xb))=span(xlo,xhi,W)else{return;};let Some((ya,yb))=span(ylo,yhi,H)else{return;};
        let far=q.iter().map(|p|p[2]).fold(f64::NEG_INFINITY,f64::max)+DEPTH_BIAS;
        self.quads+=1;
        for y in ya..=yb{for x in xa..=xb{
            let xs=[2.*x as f64/W as f64-1.,2.*(x+1) as f64/W as f64-1.];
            let ys=[2.*y as f64/H as f64-1.,2.*(y+1) as f64/H as f64-1.];
            let inside=xs.into_iter().all(|px|ys.into_iter().all(|py|(0..4).all(|i|{
                let a=q[i];let b=q[(i+1)%4];let len=((b[0]-a[0]).powi(2)+(b[1]-a[1]).powi(2)).sqrt();
                len>1e-9 && sign*cross(a,b,px,py)>XY_MARGIN*len
            })));
            if inside{let z=&mut self.z[y*W+x];if z.is_infinite(){self.covered+=1;}*z=(*z).min(far);}
        }}
    }
    fn hides(&self,vp:Mat4,c:Vec3,h:Vec3)->bool {
        let lo=c-h-Vec3::splat(0.035);let hi=c+h+Vec3::splat(0.035);
        if !lo.is_finite() || !hi.is_finite(){return false;}
        let(mut xmin,mut xmax,mut ymin,mut ymax,mut nearest)=(f64::INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::INFINITY);
        for x in [lo.x,hi.x]{for y in [lo.y,hi.y]{for z in [lo.z,hi.z]{
            let Some(p)=project(vp,vec3(x,y,z))else{return false;};
            xmin=xmin.min(p[0]);xmax=xmax.max(p[0]);ymin=ymin.min(p[1]);ymax=ymax.max(p[1]);nearest=nearest.min(p[2]);
        }}}
        let Some((xa,xb))=span(xmin-XY_MARGIN,xmax+XY_MARGIN,W)else{return false;};
        let Some((ya,yb))=span(ymin-XY_MARGIN,ymax+XY_MARGIN,H)else{return false;};
        (ya..=yb).all(|y|(xa..=xb).all(|x|self.z[y*W+x]+DEPTH_BIAS<nearest))
    }
}
const ROLE_COUNT:[u32;17]=[0,66908,21122,21168,33494,16132,336015,182784,37048,40756,30151,48334,41580,35332,108845,53413,34909];
fn whole(s:&interior::Section,n:u32,wing:u8,variants:u32,vp:Mat4)->bool{
    let role=s.soc361 as usize;
    role>0 && role<ROLE_COUNT.len() && n==ROLE_COUNT[role] && s.wing&wing!=0 && s.variants&variants!=0
        && !s.stock && s.piece.is_none() && !s.panorama && s.monster_lod.is_none() && s.snack_recipe.is_none()
        && s.main_slices269.is_empty() && s.wardrobe_slices273.is_empty()
        && s.bounds.map_or(true,|(c,h)|portal_visible(vp,c,h))
}
pub(super) struct Trace{map:Map,begin:std::time::Instant,triangles:[u32;17],tested:u32,cpu_ms:f64}
impl Trace{
    pub(super) fn prepare(mesh:&Mesh,frame:&Frame)->Option<Self>{
        if !enabled(){return None;}let begin=std::time::Instant::now();let mut m=Map::new();let mut present=[false;6];let mut first=0;
        for s in &mesh.sections{
            let n=((s.end-first)/3).max(0) as u32;first=s.end;
            if (1..=5).contains(&s.soc361) && whole(s,n,frame.visible_wings,frame.pose.variants,frame.matrix){present[s.soc361 as usize]=true;}
        }
        for &p in patches()?{if present[p.role as usize]{m.add(frame.matrix,p);}}
        let cpu_ms=begin.elapsed().as_secs_f64()*1000.;
        Some(Self{map:m,begin,triangles:[0;17],tested:0,cpu_ms})
    }
    pub(super) fn candidate(&mut self,s:&interior::Section,n:u32,vp:Mat4,wing:u8,variants:u32){
        let role=s.soc361 as usize;
        if role<6 || !whole(s,n,wing,variants,vp){return;}
        let Some((c,h))=s.bounds else{return;};
        let start=std::time::Instant::now();self.tested+=1;
        if self.map.hides(vp,c,h){self.triangles[role]+=n;}
        self.cpu_ms+=start.elapsed().as_secs_f64()*1000.;
    }
    pub(super) fn report(self){
        static COUNT:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
        let n=COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        if n%60==0{
            eprintln!("SOC361 telemetry frame={n} projected_quads={} tiles={} tested={} candidate_triangles={} roles={:?} cpu_ms={:.4} elapsed_ms={:.3} removed=0",self.map.quads,self.map.covered,self.tested,self.triangles.iter().sum::<u32>(),self.triangles,self.cpu_ms,self.begin.elapsed().as_secs_f64()*1000.);
        }
    }
}

}
// Portal350: all rays to the expanded AABB must hit the certified positive-side
// HallShell wall plane at z=3.06, away from the studio doorway and wall edges.
// Corner extrema are conservative because every projection denominator is positive.
fn portal350_hidden(s:&interior::Section,eye:Vec3,vp:Mat4)->bool {
    if !s.portal350_wardrobe || s.wing!=interior::BEDROOM || s.piece.is_some(){return false;}
    let Some((c,e))=s.bounds else{return false};
    let e=e+Vec3::splat(0.035);
    let lo=c-e; let hi=c+e;
    if !lo.is_finite() || !hi.is_finite() || !eye.is_finite()
        || lo.x<2.15 || hi.x>2.83 || lo.y<0.06 || hi.y>2.29
        || lo.z<0.58 || hi.z>2.73 || eye.z<3.35 {return false;}
    for x in [lo.x,hi.x] {
        for y in [lo.y,hi.y] {
            for z in [lo.z,hi.z] {
                let t=(eye.z-3.06)/(eye.z-z);
                let hit=eye+(vec3(x,y,z)-eye)*t;
                let clip=vp*hit.extend(1.);
                if !clip.is_finite() || !(0.<t && t<1.
                    && (0.72..=3.90).contains(&hit.x) && (0.08..=2.90).contains(&hit.y)
                    && clip.w>0.10 && clip.z+clip.w>0.01) {return false;}
            }
        }
    }
    true
}

// Roof352: only two pinned, motion-gated AABBs. Every ray to the box must
// hit the y=3.08 plaster roof in one conservative convex covered rectangle.
// The denominator is positive everywhere, so projected extrema occur at the
// corners. In particular, never approximate the roof by its whole bounding box.
fn roof352_hidden(s:&interior::Section,eye:Vec3,vp:Mat4)->Option<usize> {
    let role=if s.portal350_wardrobe && s.wing==interior::BEDROOM {0}
        else if s.roof352_sofa && s.wing==interior::LIVING {1} else{return None};
    if s.piece.is_some() || s.panorama{return None;}
    let (c,e)=s.bounds?;
    let e=e+Vec3::splat(0.035);
    let lo=c-e; let hi=c+e;
    if !lo.is_finite() || !hi.is_finite() || !eye.is_finite() || eye.y<3.35 || hi.y>=3.02 {return None;}
    // Bound gates retain the source-verified static boxes and original motion margins.
    let valid=if role==0 {lo.x>=2.15 && hi.x<=2.83 && lo.y>=0.06 && hi.y<=2.29 && lo.z>=0.58 && hi.z<=2.73}
        else {lo.x>=0.0 && hi.x<=1.52 && lo.y>=-0.12 && hi.y<=1.32 && lo.z>=5.64 && hi.z<=9.25};
    if !valid{return None;}
    let mut central=true;
    let mut hall=true;
    for x in [lo.x,hi.x] {
        for y in [lo.y,hi.y] {
            for z in [lo.z,hi.z] {
                let t=(eye.y-3.08)/(eye.y-y);
                let hit=eye+(vec3(x,y,z)-eye)*t;
                let clip=vp*hit.extend(1.);
                if !clip.is_finite() || !(0.<t && t<1. && clip.w>0.10 && clip.z+clip.w>0.01){return None;}
                central &= (-2.97..=2.97).contains(&hit.x) && (-2.90..=9.70).contains(&hit.z);
                hall &= (-3.90..=3.90).contains(&hit.x) && (3.10..=9.70).contains(&hit.z);
            }
        }
    }
    (central || hall).then_some(role)
}

fn roof352_witness(pass:&str,on:bool,counts:[u32;2],last:&[std::sync::atomic::AtomicU64;2]) {
    use std::sync::atomic::Ordering;
    for (role,name) in ["WardrobeShared","Sofa"].into_iter().enumerate(){
        let count=counts[role];
        let state=((on as u64)<<32)|count as u64;
        if last[role].swap(state,Ordering::Relaxed)!=state {
            eprintln!("ROOF352 {pass} mesh={name} on={on} eligible_triangles={} removed_triangles={}",count/3,if on {count/3}else{0});
        }
    }
}

fn portal_visible(vp:Mat4, centre:Vec3, extent:Vec3)->bool {
    let w=vp.row(3);
    let planes=[w+vp.row(0),w-vp.row(0),w+vp.row(1),w-vp.row(1),w+vp.row(2),w-vp.row(2)];
    !planes.iter().any(|plane|{
        let n=plane.truncate();
        n.dot(centre)+plane.w+n.abs().dot(extent) < -0.002
    })
}

pub(in crate::ui) use perf::Status as BenchmarkStatus;
impl Renderer {
    pub(super) fn benchmark_start(&self){self.0.lock().unwrap().performance.start();}
    pub(super) fn benchmark_status(&self)->BenchmarkStatus{self.0.lock().unwrap().performance.status()}
    pub(super) fn benchmark_start486(&self,leg:usize,mode:u8,samples:usize)->bool{self.0.lock().unwrap().performance.start486(leg,mode,samples)}
    pub fn paint(&self, p: &egui::Painter, rect: egui::Rect, room: &Room, view_eye:Vec3, matrix: Mat4,
                 model: &Model, transform: Mat4, visible: bool, surface: Option<Surface<'_>>, portrait:bool,
                 shutter:Option<Mat4>) {
        let state = self.0.clone();
        let warm382_ctx=p.ctx().clone();
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let room_only547=room_only547_allowed() && !room.has_resident && surface.is_none() && !visible && !portrait;
        #[cfg(not(all(target_os="windows",feature="room-dev")))] let room_only547=false;
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mut warm558_ack=false;
        let warm382_stage=if static_warm382_enabled() && !portrait {
            let ack=warm382_ctx.data_mut(|d|d.remove_temp::<[u64;3]>(egui::Id::new("openani.static_prewarm382.completed_submission")));
            let mut pipe=state.lock().unwrap();
            let play382=static_warm382_play_enabled();
            if play382{
                let expired=pipe.static_warm382.started.get_or_insert_with(std::time::Instant::now).elapsed()>std::time::Duration::from_secs(120);
                let cancel=warm382_ctx.data_mut(|d|d.remove_temp::<bool>(egui::Id::new("openani.static_prewarm382.play_abort"))).unwrap_or(false);
                if !pipe.static_warm382.finished && !pipe.static_warm382.failed && (cancel || expired){
                    pipe.static_warm382.failed=true;pipe.static_warm382.awaiting=false;
                    pipe.shadows.invalidate();
                    eprintln!("STATIC_WARM382 interactive fallback original_view=true all_specialists_stock=true");
                }
            }
            if let Some(ack)=ack.filter(|_|!play382 || !pipe.static_warm382.failed){
                if !pipe.static_warm382.awaiting || ack[0]!=pipe.static_warm382.generation || ack[1]!=pipe.static_warm382.stage as u64+1 {
                    pipe.static_warm382.failed=true;eprintln!("STATIC_WARM382 rejected unexpected completion {ack:?}");
                }else{
                    pipe.static_warm382.awaiting=false;
                    if matches!(pipe.static_warm382.stage,4|5){
                        let step=pipe.static_warm382.stage;
                        if let Some((ctx,actual_step))=pipe.static_warm382.direct567_pending.take(){
                            if actual_step==step && ctx!=0{pipe.static_warm382.direct567_ctx=Some(ctx);#[cfg(all(target_os="windows",feature="room-dev"))] super::doortrace565::event("doortrace565-game.tsv","direct_warm_fence_ack",[ack[0],step as u64,1,0,0,0,0,0]);eprintln!("DIRECT567 WARM_FENCE_ACK generation={} stage={step} all_four_paid=true native_default_backup=true",ack[0]);}
                        }
                    }
                    if pipe.static_warm382.stage==12{if let Some((ctx,step))=pipe.static_warm382.bath574_pending.take(){if ctx!=0&&step==12{pipe.static_warm382.bath574_ctx=Some(ctx);eprintln!("BATH574 WARM_FENCE_ACK actual_default=true stage=12");}}}
                    if pipe.static_warm382.stage==12{
                        if let Some((ctx,step,program))=pipe.static_warm382.mirror581_pending.take(){
                            if ctx!=0&&step==12&&pipe.mirror364==Some(program){
                                pipe.static_warm382.mirror581_ctx=Some((ctx,program));
                                eprintln!("MIRROR581 WARM_FENCE_ACK actual_default=true stage=12 exact_rect_two_packets=true");
                            }
                        }
                    }
                    if pipe.static_warm382.stage==13&&static_warm382_tub_enabled(){
                        if let Some((ctx,step))=pipe.static_warm382.bath583_pending.take(){
                            if step==13&&ctx!=0{pipe.static_warm382.bath583_ctx=Some(ctx);eprintln!("BATH583 WARM_FENCE_ACK actual_default=true stage=13 exact_four_paid=true");}
                        }
                    }
                    if let Some(idx)=static_warm382_mirror589_index(pipe.static_warm382.stage){
                        if let Some((ctx,step,program))=pipe.static_warm382.mirror589_pending.take(){
                            if Some(idx)==static_warm382_mirror589_index(step)&&ctx!=0&&pipe.mirror364==Some(program){
                                pipe.static_warm382.mirror589_ctx[idx]=Some((ctx,program));
                                eprintln!("MIRROR589 WARM_FENCE_ACK actual_default=true stage={step} raster={:?} exact_two_packets=true",MIRROR589_RASTERS[idx]);
                            }
                        }
                    }
                if let Some(idx)=static_warm382_mirror589_index(pipe.static_warm382.stage){
                        if let Some((ctx,step))=pipe.static_warm382.bath590_pending.take(){
                            if ctx!=0&&Some(idx)==static_warm382_mirror589_index(step)&&pipe.static_warm382.mirror589_ctx[idx].is_some_and(|(c,_)|c==ctx){
                                pipe.static_warm382.bath590_ctx[idx]=Some(ctx);eprintln!("BATH590 WARM_FENCE_ACK actual_default=true stage={step} exact_main_plan=true independent_mirror_ack=true");
                            }
                        }
                    }
                    if let Some((ctx,step,program))=pipe.static_warm382.wall595_pending.take(){
                        if ctx!=0&&step==13&&pipe.static_warm382.stage==step&&pipe.kitchen_main_qa.iter().any(|q|q.solid_part==Some((0,53))&&q.program==program){
                            pipe.static_warm382.wall595_ctx=Some((ctx,program));eprintln!("BATH595 WARM_FENCE_ACK actual_default=true stage=13 exact_p2=true nonmirror=true");
                        }
                    }
                    if let Some((ctx,step))=pipe.static_warm382.tile597_pending.take(){
                        if ctx!=0&&step==pipe.static_warm382.stage&&matches!(step,13|14|15){
                            pipe.static_warm382.tile597_ctx[step-13]=Some(ctx);eprintln!("BATH597 WARM_FENCE_ACK actual_default=true stage={step} exact_color_p0=true");
                        }
                    }
                    if let Some((ctx,step,stock))=pipe.static_warm382.mirror598_pending.take(){if ctx!=0&&step==pipe.static_warm382.stage&&pipe.program==Some(stock){if let Some(idx)=warm598_index(step){pipe.static_warm382.mirror598_ctx[idx]=Some((ctx,stock));eprintln!("MIRROR598 WARM_FENCE_ACK actual_default=true stage={step} exact_reflected_paid=true");}}}
                    pipe.static_warm382.stage+=1;
                    if pipe.static_warm382.stage==static_warm382_len()+1{
                        if pipe.kitchen_main_qa.iter().filter(|q|!bath432_alias(q.solid_part)).count()==26 && !pipe.startup_used358.is_empty()&&rebase551_links_exact(&pipe)&&(!rebase551_allowed()||pipe.startup_used358.contains(&(9999,-1))){
                            let mut used:Vec<_>=pipe.startup_used358.iter().copied().collect();used.sort_unstable();
                            // Unused specialist programs never execute during gameplay.
                            // Their exact original spans remain stock-base draws; no omission or delayed first-use.
                            pipe.static_warm382.finished=true;
                    eprintln!("BATH574 WARM_RESTORED bath_ready={} original569_fallback={}",pipe.static_warm382.bath574_ctx.is_some(),pipe.static_warm382.bath574_ctx.is_none());
                    eprintln!("MIRROR581 WARM_RESTORED rect_ready={} original_square_only_fallback={}",pipe.static_warm382.mirror581_ctx.is_some(),pipe.static_warm382.mirror581_ctx.is_none());
                    eprintln!("BATH583 WARM_RESTORED tub_ready={} original_nonmirror_fallback={}",pipe.static_warm382.bath583_ctx.is_some(),pipe.static_warm382.bath583_ctx.is_none());
                    if static_warm382_mirror589_enabled(){
                        eprintln!("MIRROR589 WARM_RESTORED raster384x384_ready={} raster384x512_ready={} unacknowledged_stock_fallback=true",pipe.static_warm382.mirror589_ctx[0].is_some(),pipe.static_warm382.mirror589_ctx[1].is_some());
                        if bath590_enabled(){eprintln!("BATH590 WARM_RESTORED entry_valid_ready={} entry_empty_ready={} unacknowledged_stock_fallback=true",pipe.static_warm382.bath590_ctx[0].is_some(),pipe.static_warm382.bath590_ctx[1].is_some());}
                        if bath592_enabled(){eprintln!("BATH592 WARM_RESTORED transition_ready={} mirror256x512_ready={} unacknowledged_stock_fallback=true",pipe.static_warm382.bath590_ctx[2].is_some(),pipe.static_warm382.mirror589_ctx[2].is_some());}
                        if bath593_enabled(){let c=pipe.static_warm382.bath583_ctx;let ready=c.is_some()&&pipe.static_warm382.bath590_ctx[0]==c&&pipe.static_warm382.bath590_ctx[1]==c&&pipe.static_warm382.direct567_ctx==c; eprintln!("BATH593 WARM_RESTORED union15_ready={ready} stages13_14_15_exact=true shared_family_sync=true");}
                        if bath595_enabled(){eprintln!("BATH595 WARM_RESTORED wall53_ready={} nonmirror_default_ack=true",pipe.static_warm382.wall595_ctx.is_some());}
                        if bath597_enabled(){let c=pipe.static_warm382.tile597_ctx[0];eprintln!("BATH597 WARM_RESTORED tile_both_ready={} all_three_actual_fences=true",c.is_some()&&pipe.static_warm382.tile597_ctx.iter().all(|x|*x==c));}
                        if mirror598_enabled(){let a=pipe.static_warm382.mirror598_ctx;eprintln!("MIRROR598 WARM_RESTORED family_ready={} both_real_fences=true stock_fallback_on_false=true",a[0].is_some()&&a[0]==a[1]);}
                    }
                            #[cfg(all(target_os="windows",feature="room-dev"))]
                            if ordinary478_guard::direct563_allowed(){super::doortrace565::event("doortrace565-game.tsv","direct_warm_restored",[pipe.static_warm382.generation,pipe.static_warm382.direct567_ctx.is_some() as u64,0,0,0,0,0,0]);eprintln!("DIRECT567 WARM_RESTORED direct_ready={} original559_fallback={} restore_fence_ack=true",pipe.static_warm382.direct567_ctx.is_some(),pipe.static_warm382.direct567_ctx.is_none());}
                            if rebase551_allowed(){eprintln!("REBASE551 WARM_ACK linked26=true compact_source=true exact_masks3=true actual_final_stages4=true actual_generic_paid=true original_fence_ack=true");}
                            #[cfg(all(target_os="windows",feature="room-dev"))]
                            {warm558_ack=true;}
                            eprintln!("STATIC_WARM382 restored_ack linked={} actual_routes={} unused_specialists={} keys={used:?} fallback_stock=true",pipe.kitchen_main_qa.len(),used.len(),pipe.kitchen_main_qa.len().saturating_sub(used.len()));
                        }else{
                            pipe.static_warm382.failed=true;eprintln!("STATIC_WARM382 rejected no real coverage linked={} actual_routes={}",pipe.kitchen_main_qa.len(),pipe.startup_used358.len());
                        }
                    }
                }
            }

            if play382 && (pipe.static_warm382.finished || pipe.static_warm382.failed){
                if pipe.static_warm382.failed && !warm382_ctx.data(|d|d.get_temp::<bool>(egui::Id::new("openani.static_prewarm382.play_done")).unwrap_or(false)){pipe.static_warm382.awaiting=false;pipe.shadows.invalidate();}
                warm382_ctx.data_mut(|d|d.insert_temp(egui::Id::new("openani.static_prewarm382.play_done"),true));
            }
            if pipe.first_world358 && pipe.first_complete357 && pipe.async357.is_none() && (surface.is_some()||room_only547||pipe.static_warm382.stage==static_warm382_len()) && !pipe.static_warm382.finished && !pipe.static_warm382.failed{
                if pipe.kitchen_main_qa.iter().filter(|q|!bath432_alias(q.solid_part)).count()!=26||!rebase551_links_exact(&pipe){
                    pipe.static_warm382.failed=true;eprintln!("STATIC_WARM382 rejected linked count={}",pipe.kitchen_main_qa.len());
                    None
                }else if pipe.static_warm382.awaiting{
                    // A new UI paint while an actual fence is pending violates the event-loop handshake.
                    pipe.static_warm382.failed=true;eprintln!("STATIC_WARM382 rejected redraw before completion");
                    None
                }else{
                    let step=pipe.static_warm382.stage;
                    if step==static_warm382_len(){pipe.shadows.invalidate();eprintln!("STATIC_WARM382 restore original view invalidate_shadows=true");}
                    Some((pipe.static_warm382.generation,step))
                }
            }else{None}
        }else{None};
        let warm382_view=warm382_stage.and_then(|(_,n)|static_warm382_view(n));
        let (view_eye,matrix)=if let Some((eye,target,_))=warm382_view{
            let eye=Vec3::from_array(eye);let target=Vec3::from_array(target);
            let aspect=if overview390_enabled(){16./9.}else{(rect.width()/rect.height().max(1.)).max(0.1)};
            let recorded=warm382_stage.and_then(|(_,step)|static_warm382_mirror589_index(step)).filter(|_|(aspect-16./9.).abs()<0.00001);
            let rec598=warm382_stage.and_then(|(_,step)|warm598_index(step)).filter(|_|(aspect-16./9.).abs()<0.00001);
            let matrix=if let Some(idx)=rec598{Mat4::from_cols_array(&MIRROR598_MATRIX[idx].map(f32::from_bits))}else if let Some(idx)=recorded{Mat4::from_cols_array(&warm589_matrix(idx).map(f32::from_bits))}else{Mat4::perspective_rh_gl(65.89f32.to_radians(),aspect,0.035,96.)*Mat4::look_at_rh(eye,target,Vec3::Y)};
            (eye,matrix)
        }else{(view_eye,matrix)};
        let visible=visible || (warm382_view.is_some() && surface.is_some());
        let light=Lighting::new(room,model,transform);
        let actor=surface.filter(|_|visible).map(|(renderer,assets,view,lighting,prepared)| {
            let world=transform*Mat4::from_quat(view.rot().inverse());
            let [sun,lamp,_,curtain]=light.sources;
            let geometry=prepared.geometry(assets,view,rect,lighting,Some(surface_gl::RoomView {
                projection:matrix*world,world,desk_lamp:light.desk_lamp,slope:light.slope,
                sources:[sun,lamp,light.ceiling,curtain],sash:light.sash,strip:light.strip,zones:light.zones,
                hall_curtain:light.hall_curtain,
            }));
            (renderer.clone(),assets.clone(),geometry)
        });
        let mut avatar=if visible && actor.is_none() { interior::fallback_avatar(model,transform) } else { Vec::new() };
        if let Some(panel)=shutter {interior::shutter(&mut avatar,panel);}
        let preparing=room.kitchen.stroke>0. || room.kitchen.brew>0. && room.kitchen.brew<1.95;
        let preparing=preparing || room.kitchen.beverages.held.is_some()
            || room.motion.as_ref().is_some_and(|m|matches!(m.object,super::Object::Beverage(_)));

        let player=!portrait && room.flight.is_none() && !room.decor.visible && (!room.system_cursor() || room.pointer.phone() || preparing) && !room.chess.viewing()
            && !(room.tv.visible && room.tv.lampa()) && (room.interactions.settled() || room.sitting>0.
                || room.motion.is_some() || room.hand.is_some() || room.carry.is_some()
                || preparing || room.hammer.is_some() || room.task_lamp.reach>0. || room.busy_hand() || room.drag109_has_pose() || room.bath_air203.finger_contact258().is_some());

        let portable=if player && room.pointer.phone() && (room.phone.turn>=1. || (room.bed_phone147() && room.phone.turn>0.)) {
            if room.phone.video.visible {room.phone.video.picture().map(Into::into)}
            else {room.displays.os.picture(super::openani_os::Display::Phone)}
        } else {None};
        #[cfg(feature="room-dev")]
        let proof=std::env::var_os("OPENANI_QA_PROOF_REAL_LATCH").is_some();
        #[cfg(not(feature="room-dev"))]
        let proof=false;
        let portable=if proof {
            use sha2::{Digest, Sha256};
            let stage=phone_bounce_live146::qa_case();
            static LATCH:std::sync::OnceLock<screens::Snapshot>=std::sync::OnceLock::new();
            static STAMPS:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
            if stage==u8::MAX {portable}
            else if stage<=3 {
                if room.phone.video.playing(){if let Some(ref source)=portable{let _=LATCH.set(source.clone());}}
                if let Some(img)=LATCH.get(){
                    let mark=1u8<<stage;
                    if STAMPS.fetch_or(mark,std::sync::atomic::Ordering::Relaxed)&mark==0 {
                        let stamp=Sha256::digest(img.pixels.as_slice());
                        eprintln!("PHONE_REAL_LATCH stage={stage} decoder_image_bytes={} hash={stamp:x}",img.pixels.len());
                    }
                    Some(img.clone())
                }else{None}
            } else {
                if let Some(ref img)=portable {
                    let distinct=LATCH.get().is_some_and(|old|!Arc::ptr_eq(&img.pixels,&old.pixels));
                    let mark=1u8<<stage;
                    if distinct && STAMPS.fetch_or(mark,std::sync::atomic::Ordering::Relaxed)&mark==0{
                        let stamp=Sha256::digest(img.pixels.as_slice());
                        eprintln!("PHONE_REAL_RESUMED stage={stage} hash={stamp:x}");
                    }
                }
                portable
            }
        } else {portable};
        #[cfg(feature="room-dev")]
        let phone_perf=std::env::var_os("OPENANI_QA_PERF_LIVE_PHONE").is_some();
        #[cfg(not(feature="room-dev"))]
        let phone_perf=false;
        let phone_perf_live=phone_perf && !proof && player && !portrait && room.bed_phone147()
            && room.phone.held && room.pointer.phone() && room.phone.turn>0.99
            && room.phone.video.visible && room.phone.video.playing();
        let [door,bath,_,_]=room.home.pose();
        let (door,bath)=warm382_view.map_or((door,bath),|(_,_,d)|(d[0],d[1]));
        // Restrict portal acceleration to camera positions separated from every
        // exterior and partition by a conservative margin. Exterior flight is
        // never culled. Exact A/B only, not activated by playable candidate.
        let x=view_eye.x;let z=view_eye.z;
        let safe_interior334=(0.35..=2.65).contains(&view_eye.y) &&
            (((-2.70..=2.70).contains(&x) && (-2.70..=2.70).contains(&z)) ||
             ((-3.65..=3.65).contains(&x) && (3.35..=9.45).contains(&z)) ||
             ((4.30..=6.30).contains(&x) && (4.90..=6.60).contains(&z)));
        let flight_cull334=cfg!(feature="room-dev") && room.flight.is_some() && !portrait && !room.decor.visible
            && safe_interior334 && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FLIGHT_CULL334").as_deref()==Ok("1");
        let mut visible_wings=interior::BEDROOM|interior::LIVING|interior::BATH;
        if !room.decor.visible && (room.flight.is_none() || flight_cull334) {
            if door==0. && view_eye.z<2.94 { visible_wings=interior::BEDROOM; }
            if door==0. && view_eye.z>3.06 { visible_wings &= !interior::BEDROOM; }
            if bath==0. && view_eye.x>4.06 && view_eye.z>4.6 { visible_wings=interior::BATH; }
            else if bath==0. && view_eye.x<3.94 { visible_wings &= !interior::BATH; }
        }
        // A closed wall can only reveal its adjacent room through the doorway.
        // Use generously expanded portal boxes and keep the old path for flight,
        // editing, portrait views and positions near a partition.
        if !portrait && !room.decor.visible && (room.flight.is_none() || flight_cull334) &&
            super::home::inside(view_eye.x,view_eye.z) {
            #[cfg(feature="room-dev")]
            let bypass=std::env::var_os("OPENANI_QA_PORTALS").is_some() &&
                std::env::var_os("OPENANI_QA_PORTAL_LEGACY").is_some();
            #[cfg(not(feature="room-dev"))]
            let bypass=false;
            let before=visible_wings;
            if !bypass {
                let studio=portal_visible(matrix,vec3(0.,1.3,3.),vec3(0.70,1.45,0.22));
                let bath_portal=portal_visible(matrix,vec3(4.,1.3,5.46),vec3(0.22,1.45,0.72));
                if view_eye.z<2.75 {
                    if !studio {visible_wings &= interior::BEDROOM;}
                    else if !bath_portal {visible_wings &= !interior::BATH;}
                } else if view_eye.x>4.25 && view_eye.z>4.85 {
                    if !bath_portal {visible_wings &= interior::BATH;}
                    else if !studio {visible_wings &= !interior::BEDROOM;}
                } else if view_eye.z>3.25 && view_eye.x<3.75 {
                    if !studio {visible_wings &= !interior::BEDROOM;}
                    if !bath_portal {visible_wings &= !interior::BATH;}
                }
            }
            #[cfg(feature="room-dev")]
            if std::env::var_os("OPENANI_QA_PORTALS").is_some() {
                use std::sync::atomic::{AtomicU16,Ordering};
                static LAST:AtomicU16=AtomicU16::new(0xffff);
                let pair=(u16::from(before)<<8)|u16::from(visible_wings);
                if LAST.swap(pair,Ordering::Relaxed)!=pair {
                    eprintln!("QA portal wings: before={before} after={visible_wings}");
                }
            }
        }
        if flight_cull334 {static LOG334:std::sync::OnceLock<()>=std::sync::OnceLock::new();LOG334.get_or_init(||eprintln!("FLIGHT_CULL334 active visible_wings={visible_wings}"));}
        let bedroom_screens=visible_wings & interior::BEDROOM!=0;
        let living_screen=visible_wings & interior::LIVING!=0;
        let [mut left,mut right]=if bedroom_screens {room.displays.textures()}else{[None,None]};
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_QA_SCREEN_UPLOAD").is_some() && bedroom_screens {
            use std::sync::atomic::{AtomicUsize,Ordering};
            static N:AtomicUsize=AtomicUsize::new(0);
            static IMAGES:std::sync::OnceLock<[screens::Snapshot;2]>=std::sync::OnceLock::new();
            let images=IMAGES.get_or_init(|| [0,1].map(|i|screens::Snapshot{
                pixels:Arc::new((0..256*144).flat_map(|j|[if i==0{30}else{130},(j%256) as u8,110,255]).collect()),
                size:[256,144],patch:None}));
            let i=N.fetch_add(1,Ordering::Relaxed)%2;
            left=Some(images[i].clone());right=Some(images[1-i].clone());
        }
        let tv=if living_screen { room.tv.picture() } else { None };
        let mut pose=interior::Pose::new(room,model,transform);
        if warm382_view.is_some(){pose.home[0]=door;pose.home[1]=bath;}
        let brew_hands109=pose.brew_hands109 && !portrait && !room.decor.visible
            && room.flight.is_none() && room.pointer.looking() && !room.chess.viewing()
            && !(room.tv.visible && room.tv.lampa());
        let mist=!portrait && (room.kit.smoking() || pose.smoking[3]>0.);
        let wet=visible_wings & interior::BATH!=0 && pose.water[0]>=0.001;
        let screen2=visible_wings&interior::BATH!=0 && pose.bath_screen2[0]>0.5 &&
            portal_visible(matrix,super::bathscreen2::CENTER,super::bathscreen2::HALF);
        if wet {visible_wings|=interior::SUDS;}
        if visible_wings & interior::LIVING!=0 && (room.decor.visible || room.flight.is_some() || pose.fridge_doors.iter().any(|&x|x>0.001)) {
            visible_wings|=interior::FRIDGE_CONTENT;
        }
        if pose.beverage_state[0]>0. || pose.bar_flavor[0]>0. || (visible_wings & interior::LIVING!=0 && pose.beverage_state[1]>0.005)
            || pose.beverage_sites.iter().any(|p|(p[3] as u8)&visible_wings!=0) {
            visible_wings|=interior::BEVERAGES;
        }
        if pose.galley[4][3]>0. && (pose.galley[5][2]>=4. || visible_wings & interior::LIVING!=0) {
            visible_wings|=interior::SNACKS;
        }
        if pose.water[1]>=0.001 && (wet || room.water.held.is_some()) {visible_wings|=interior::TOYS;}
        static BEDROOM_DEPTH_MODE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let bedroom_depth_mode=*BEDROOM_DEPTH_MODE.get_or_init(||matches!(std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref(),Ok("bedroom"|"audited271")));
        #[cfg(feature="room-dev")]
        let living_depth_test=std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_some();
        #[cfg(not(feature="room-dev"))]
        let living_depth_test=false;
        #[allow(unused_mut)]
        let mut desk_glow=room.displays.desk_glow();
        #[cfg(target_os="windows")]
        let zoom=room.cinema_zoom().filter(|_| !portrait);
        #[cfg(not(target_os="windows"))]
        let zoom:Option<f32>=None;
        let side=room.desktop_options.right as usize;
        #[cfg(all(feature="room-dev",target_os="windows"))]
        if zoom.is_some() && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_CINEMA130").is_some(){
            // Synthetic LCD only, never a desktop capture in visual QA.
            static TEST:std::sync::OnceLock<screens::Snapshot>=std::sync::OnceLock::new();
            let panel=TEST.get_or_init(||screens::Snapshot{
                pixels:Arc::new((0..640*360).flat_map(|p|{
                    let (x,y)=(p%640,p/640);
                    if x<4 || y<4 || x>=636 || y>=356 {[255,242,209,255]}
                    else if (x-320i32).pow(2)+(y-180i32).pow(2)<52*52 {[255,193,94,255]}
                    else if x%40<2 || y%40<2 {[48,139,194,255]}
                    else {[19,48,100,255]}
                }).collect()),size:[640,360],patch:None});
            if side==0{left=Some(panel.clone())}else{right=Some(panel.clone())}
            desk_glow[2*side]=[0.06,0.22,0.95,1.];
            desk_glow[2*side+1]=[1.,0.17,0.03,1.];
        }
        let focus=zoom.map_or([0.;4],|t|{
            let c=matrix.project_point3(vec3(super::control::center_x(side),1.2295,-2.596));
            let blur=if room.desktop_options.no_focus_blur {0.}else{smooth((t*2.6).min(1.))};
            [0.5+c.x*0.5,0.5+c.y*0.5,blur,smooth(((t-0.54)/0.46).clamp(0.,1.))]
        });
        let entry_cull284=if cfg!(feature="room-dev") && !portrait && !room.decor.visible
                && room.flight.is_none() && bath.to_bits()==0 && pose.bath_access192[..2].iter().all(|&x|x.to_bits()==0)
                && pose.toilet202[..2].iter().all(|&x|x.to_bits()==0)
                && pose.toilet_press202.iter().all(|&x|x.to_bits()==0) && pose.toilet_flow258[0].to_bits()==0
                && (4.24..=5.12).contains(&view_eye.x) && (0.55..=2.10).contains(&view_eye.y)
                && (3.35..=4.40).contains(&view_eye.z)
                && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var_os("OPENANI_QA_PORTAL_LEGACY").is_none()
            {
                match std::env::var("OPENANI_QA_ENTRY_CULL284").as_deref(){
                    Ok("control")=>Some(false),Ok("on")=>Some(true),_=>None,
                }
            }else{None};
        let portal350=if cfg!(feature="room-dev") && !portrait && !room.decor.visible && room.flight.is_none()
            && door==1. && (-3.65..=3.65).contains(&view_eye.x)
            && (3.35..=9.45).contains(&view_eye.z) && (0.35..=2.65).contains(&view_eye.y)
            && pose.wardrobe_motion.iter().all(|&v|v==0.)
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var_os("OPENANI_QA_PORTAL_LEGACY").is_none()
        {
            match std::env::var("OPENANI_QA_PORTAL350").as_deref(){
                Ok("control")=>Some(false),Ok("on")=>Some(true),_=>None,
            }
        }else{None};
        // The only Sofa vertex deformation is seated.x>0 (room.vert:2621-2626).
        // WardrobeShared part0 tagged motion is guarded by all wardrobe lanes.
        // This first certificate deliberately disables both on any active motion.
        let roof352=if cfg!(feature="room-dev") && !portrait && !room.decor.visible
            && room.flight.is_some() && view_eye.y>=3.35 && pose.seated[0]==0.
            && pose.wardrobe_motion.iter().all(|&v|v==0.)
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        {
            match std::env::var("OPENANI_QA_ROOF352").as_deref(){
                Ok("control")=>Some(false),Ok("on")=>Some(true),_=>None,
            }
        }else{None};
        // First experiment restricted to exact desk hold, not all walking.
        // Pinned raw vertex program movements of part0 WardrobeShared are
        // gated by wardrobeMotion lanes. All four must be zero.
        let wardrobe_primitive362=if cfg!(feature="room-dev") && !portrait && !room.decor.visible && room.flight.is_none()
            && (-0.75..=-0.40).contains(&view_eye.x) && (1.40..=1.70).contains(&view_eye.y)
            && (-0.20..=0.18).contains(&view_eye.z) && pose.wardrobe_motion.iter().all(|&x|x==0.)
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var_os("OPENANI_QA_WARDROBE_OCCLUSION273").is_none()
            && std::env::var_os("OPENANI_QA_SLICE269").is_none()
            && {let q=matrix*vec3(1.142,1.02,-1.34).extend(1.);q.is_finite() && q.w>0.1 && q.x.abs()<0.15*q.w && q.y.abs()<0.15*q.w}
        {match std::env::var("OPENANI_QA_WARDROBE_PRIMITIVE362").as_deref(){Ok("control")=>Some(false),Ok("on")=>Some(true),_=>None}}
        else{None};
        let ordinary478_scope=ordinary478_slot() && warm382_view.is_none() && !portrait && !room.decor.visible
            && room.flight.is_none() && room.has_resident && room.seat.is_none() && room.carry.is_none()
            && room.motion.is_none() && room.hand.is_none() && !room.phone.held && !room.drink.held && !room.remote.held
            && room.home.open[0] && room.home.open[1] && room.home.slide[0]>=0.95 && room.home.slide[1]>=0.95
            && pose.fridge_doors[0]==0. && pose.fridge_doors[1]>=0.95
            && pose.drawers.iter().all(|&x|x==0.) && pose.wardrobe_motion.iter().all(|&x|x==0.)
            && pose.cabinet_doors.iter().all(|&x|x==0.) && pose.joints[2]==0.
            && room.visual_rain()==0. && room.visual_light_levels().iter().all(|&x|x==0.||x==1.) && (room.visual_hour()-12.).abs()<0.01
            && (room.settings.fov_degrees-65.89).abs()<0.01
            && room.render_scale==100 && room.anisotropy==16 && room.shadow_quality==2048
            && room.indirect_mode==1 && room.kitchen_effects==2 && room.contact_shadows158==1 && !room.auto_eye
            && focus[2]<=0. && pose.edit_bounds[2]<=pose.edit_bounds[0];
        let frame = Frame {
            ordinary478_scope,
            focus,desk_glow,
            desk_rig141:std::array::from_fn(|i| if i%2==0{room.desk_rig141[i/2][0]}else{room.desk_rig141[i/2][1].to_radians()}),
            desk_display140:[if zoom.is_some(){1.}else{room.displays.brightness[0]},
                if zoom.is_some(){1.}else{room.displays.brightness[1]},
                room.displays.clock(0) as u8 as f32,room.displays.clock(1) as u8 as f32],
            finger_release:zoom.filter(|_|!room.desktop_options.no_desk_hands).map_or([0.;2],|t|
                [smooth(((t-0.20)/0.16).clamp(0.,1.)),smooth(((t-0.26)/0.16).clamp(0.,1.))]),
            anisotropy: room.anisotropy,
            render_scale: if portrait {100} else {room.render_scale},
            auto_eye:!portrait && !room.decor.visible && room.auto_eye,
            indirect_mode:room.indirect_mode,
            kitchen_effects:room.kitchen_effects,
            shadow_quality: room.shadow_quality,
            contact_strength158:contact_strength158(room.contact_shadows158),
            // Free flight can view normally occluded shell interiors; keep its original draw order.
            bath_aux192:super::bathlight192::levels(room),
            bath_air203:room.bath_air203.uniforms(),
            bath_trace258:room.bath_air203.trace_uniform258(),
            towel_laundry225:room.towel_laundry_pose225(),
            bath_warmer222:room.warmer_pose222(),
            bath_textiles2:{
                let kit=crate::profile::normalize_bath_textiles2(room.bath_textiles2);
                #[cfg(feature="room-dev")]
                let kit=match std::env::var("OPENANI_QA_BATH_TEXTILES2").ok().as_deref(){
                    Some("original")=>0,Some("morning")=>1,Some("evening")=>2,_=>kit,
                };
                i32::from(kit)
            },
            bath_privacy203:if room.home.privacy203.locked || cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_LOCK203").is_some(){1.}else{0.},
            bath_mirror_enabled:!portrait && !room.decor.visible && room.flight.is_none(),
            entry_cull284,
            portal350,
            roof352,
            wardrobe_primitive362,
            bath_depth285: !portrait && !room.decor.visible && room.flight.is_none()
                && interior::bath_depth_qa285() && (4.25..=6.38).contains(&view_eye.x)
                && (4.85..=6.80).contains(&view_eye.z) && (0.44..=2.40).contains(&view_eye.y),
            entry_depth283: !portrait && !room.decor.visible && room.flight.is_none()
                && interior::wall_qa283()&2!=0 && (4.03..=5.27).contains(&view_eye.x)
                && (3.15..=4.55).contains(&view_eye.z) && (0.36..=2.48).contains(&view_eye.y),
            large_depth_allowed:!portrait && !room.decor.visible && (room.flight.is_none() || flight_depth338_on() || (cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && (std::env::var("OPENANI_QA_FLIGHT_DEPTH330").as_deref()==Ok("2") || (std::env::var("OPENANI_QA_FLIGHT_DEPTH330").as_deref()==Ok("1") && (0.35..=2.65).contains(&view_eye.y) && super::home::inside(view_eye.x,view_eye.z))))),
            flight_material329:!portrait && !room.decor.visible && room.flight.is_some() && flight_material329_on(),
            depth_prepass: !portrait && !room.decor.visible && room.flight.is_none() && (if living_depth_test {view_eye.z>3.06 && view_eye.x<3.94} else if bedroom_depth_mode { view_eye.z<2.94 || (view_eye.z>3.06 && view_eye.x<3.94) } else { view_eye.z>3.06 && view_eye.x<3.94 }),
            slice_camera269:!portrait && !room.decor.visible && room.flight.is_none()
                && view_eye.y>0.30 && view_eye.y<2.65 && view_eye.z>3.32 && view_eye.x<3.72
                && super::home::inside(view_eye.x,view_eye.z),
            wardrobe_camera273:!portrait && !room.decor.visible && room.flight.is_none()
                && (-2.95..1.98).contains(&view_eye.x) && (-2.98..2.94).contains(&view_eye.z)
                && (0.48..2.05).contains(&view_eye.y)
                && pose.joints[2]==0. && pose.wardrobe_motion.iter().all(|x|*x==0.),
            pose, matrix, eye: view_eye,
            screens: [left,right,tv.map(screens::Snapshot::from),portable],screen_visibility:[bedroom_screens,bedroom_screens,living_screen,true],visible_wings,tv_bgra:room.tv.lampa(),
            phone:[if !room.phone.held {0.} else if player {1.} else {-1.},
                room.phone.hand.sign(),room.phone.turn],
            system:[0,1].map(|i| room.displays.local(i)),
            light, avatar, carried:[room.drink.held,room.remote.held],
        };
        p.add(egui::PaintCallback {
            rect,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| unsafe {
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let _doortrace565_callback=super::doortrace565::scope("doortrace565-game.tsv","callback_begin","callback_end",[warm382_ctx.cumulative_pass_nr() as u64,warm382_ctx.data(|d|d.get_temp::<u64>(egui::Id::new("openani.direct563.root_frame"))).unwrap_or(0),0,0,0,0,0,0]);
                let gl = painter.gl();
                let mut pipe = state.lock().unwrap();
                #[cfg(all(target_os="windows",feature="room-dev"))] super::doortrace565::event("doortrace565-game.tsv","callback_lock_acquired",[warm382_ctx.cumulative_pass_nr() as u64,0,0,0,0,0,0,0]);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                if warm558_ack && pipe.static_warm382.finished {
                    corridor553::warm_status(gl);
                    bath555::warm_status(gl);
                    kitchen556::warm_status(gl);
                    mirror558::warm_status(gl,&pipe);depthcache561::warm_status(gl);
                }
                #[cfg(not(feature = "room-dev"))]
                if !pipe.initialized {
                    pipe.initialized = true;
                    if let Err(e) = Update::embedded().and_then(|assets| pipe.install(gl,assets)) {
                        eprintln!("Room GL: {e}");
                    }
                }
                let ready=pipe.program.is_some() && pipe.mesh.is_some() && pipe.atlases[..4].iter().all(|a|a.is_some());
                if ready && pipe.first_complete357 && !portrait {
                    if let Some(mut q)=pipe.async357.take(){
                        if q.tick(gl){
                            let success=q.done.len();
                            let planned=q.planned;let failed=q.failed;
                            pipe.kitchen_main_qa=std::mem::take(&mut q.done);
                            #[cfg(all(target_os="windows",feature="room-dev"))] super::doortrace565::event("doortrace565-game.tsv","routes_publish",[success as u64,planned as u64,failed as u64,0,0,0,0,0]);
                            pipe.stagger_after_publish360=stagger_first_use360_on();
                            if pipe.stagger_after_publish360 {
                                eprintln!("FIRSTUSE360 stagger published_routes={success} defer_current_callback=true");
                            }
                            q.destroy(gl);
                            if planned>0 && failed==0 && success==planned{
                                eprintln!("ASYNC357 all_specialists_ready linked={success}");
                            }else{
                                eprintln!("ASYNC357 optional_specialists_finished linked={success} failed={failed} planned={planned}");
                            }
                        }else{pipe.async357=Some(q);}
                    }
                }
                let callback360=if first_use360_on() && !portrait && ready
                    && (!pipe.first_world358 || (!pipe.kitchen_main_qa.is_empty() && pipe.callback_trace360<32)){
                    if !pipe.kitchen_main_qa.is_empty(){pipe.callback_trace360+=1;}
                    eprintln!("FIRSTUSE360 callback_begin generation={} trace={} routes={}",pipe.startup_generation358,pipe.callback_trace360,pipe.kitchen_main_qa.len());
                    Some(std::time::Instant::now())
                }else{None};
                let live_image=if phone_perf_live {frame.screens[3].as_ref().map(|s| &s.pixels)}else{None};
                let ready=ready && (!phone_perf || pipe.performance.active_phone_gate(live_image));
                // Observe at most six consecutive eligible post-specialist callbacks, without GL waits.
                let _frame_tail360=frame_tail_begin360(ready && !portrait && pipe.first_complete357 && !pipe.kitchen_main_qa.is_empty());
                let v=info.viewport_in_pixels();
                let viewport=[v.left_px,v.from_bottom_px,v.width_px,v.height_px];
                let sample_ok=if super::super::regress_full_size276() && !portrait {
                    let exact=if super::super::small346(){v.width_px==640 && v.height_px==360}else{v.width_px==1920 && v.height_px==1080};
                    if exact {
                        pipe.exact_view276=pipe.exact_view276.saturating_add(1);
                        if pipe.exact_view276==12{
                            eprintln!("REGRESS276 actual GL renderer={:?} vendor={:?} version={:?} viewport={}x{} GL_SAMPLES={} render_scale={} eye={:?} vp={:?}",
                                gl.get_parameter_string(glow::RENDERER),gl.get_parameter_string(glow::VENDOR),
                                gl.get_parameter_string(glow::VERSION),v.width_px,v.height_px,
                                gl.get_parameter_i32(glow::SAMPLES),frame.render_scale,frame.eye.to_array(),frame.matrix.to_cols_array());
                        }
                    }else{
                        pipe.exact_view276=0;
                        pipe.performance.reset_bad_size276(gl);
                    }
                    exact && pipe.exact_view276>=12
                }else{true};
                if super::super::regress_full_size276() && !portrait {
                    CAPTURE_STABLE_MATERIAL.store(sample_ok && ready,std::sync::atomic::Ordering::Relaxed);
                }
                #[cfg(feature="room-dev")]
                if ready && !portrait && sample_ok {
                    super::route_perf115::mark_painted281(actor.is_some());
                }
                if ready && !portrait && sample_ok && frame.render_scale==100 && super::super::regress_full_size276(){renderdoc336::observe();}
                let overview390=overview390_cutaway() && !portrait;
                if overview390 && ready && sample_ok && pipe.static_warm382.finished{
                    let n=OVERVIEW390_PAINTS.fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;
                    if n==13{
                        pipe.performance.start();
                        eprintln!("OVERVIEW390 sample_start postwarm=true settle_callbacks=12 eye={:?}",frame.eye);
                    }
                }
                #[cfg(all(target_os="windows",feature="room-dev"))]
                if timing486_mode()!=0&&!portrait{uniform_depth367_sample::timing486_reset();}
                // Manual experiment only; native callback statistics, not swap/display FPS.
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let manual509=if ordinary478_guard::radical501_manual_allowed()&&!portrait{
                    let eligible=ready&&sample_ok&&pipe.static_warm382.finished
                        &&v.width_px==1920&&v.height_px==1080&&frame.render_scale==100;
                    let region=ordinary478_region(frame.eye);
                    pipe.manual_perf508.begin(gl,eligible,region)
                }else{None};
                let ticket=if sample_ok{pipe.performance.begin(gl,ready,portrait)}else{None};
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let timed486=ticket.is_some();
                let overview390_capture=overview390 && matches!(pipe.performance.status(),perf::Status::Done(_));
                let dynamic_phase440=phase277::dynamic440();
                let phase_leg440=(ticket.is_some() && pipe.static_warm382.finished).then(super::dynamic418::leg);
                let phase_done440=matches!(pipe.performance.status(),perf::Status::Done(_));
                let native_phase440=v.width_px==1920 && v.height_px==1080;
                if dynamic_phase440 && phase_leg440.is_some() && native_phase440 && ready && !portrait && frame.render_scale==100{
                    static PHASE_ARMED440:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    PHASE_ARMED440.get_or_init(||eprintln!("PHASE440 armed actual_px=1920x1080 render_scale=100 leg={} gl_samples={} gl_renderer={:?} postwarm=true",phase_leg440.unwrap(),gl.get_parameter_i32(glow::SAMPLES),gl.get_parameter_string(glow::RENDERER)));
                }
                let phase_size440=if dynamic_phase440{native_phase440}else{super::super::regress_full_size276()};
                let mut trace277=pipe.gpu_phase277.begin(gl,ready && !portrait && sample_ok && phase_size440 && frame.render_scale==100,phase_leg440,phase_done440);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let bath577_active=ready&&!portrait&&pipe.static_warm382.finished;
                #[cfg(all(target_os="windows",feature="room-dev"))]
                pipe.bath577.begin(gl,bath577_active,
                    warm382_ctx.data(|d|d.get_temp::<u64>(egui::Id::new("openani.direct563.root_frame"))),
                    warm382_ctx.cumulative_pass_nr() as u64,&frame,v.width_px,v.height_px);
                // Same native target as bath425/depth442 proof. Do not change the
                // accepted432 bath/sofa shader route just to obtain a scratch FBO.
                let private_spirv458=component454::mode()==1 && std::env::var_os("OPENANI_PERF_SPIRV458_PROOF").is_some() && std::env::var_os("OPENANI_PERF_SPIRV460_TIMING").is_some() && !portrait;
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let private_oracle462=uniform_depth367_sample::main469_mode()==0 && component454::mode()==1 && uniform_depth367_sample::oracle462_mode()!=0 && !portrait && std::env::var_os("OPENANI_PERF_SPIRV458_PROOF").is_none() && std::env::var_os("OPENANI_PERF_SPIRV460_TIMING").is_none();
                #[cfg(not(all(target_os="windows",feature="room-dev")))]
                let private_oracle462=false;
                let scaled=pipe.scaling.begin(gl,viewport,frame.render_scale,frame.auto_eye,frame.focus[2]>0.,(overview390_enabled() || bath425_mode()==3 || ((private_spirv458||private_oracle462) && native_phase440)) && !portrait);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                if uniform_depth367_sample::main469_mode()!=0&&native_phase440&&ready&&pipe.static_warm382.finished&&super::dynamic418::leg()>=3
                    && (!ordinary478_slot()||(!portrait&&scaled.is_none()&&frame.render_scale==100&&!frame.auto_eye&&frame.focus[2]<=0.&&ordinary478_foreground()&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none())){
                    uniform_depth367_sample::main469_prepare(gl);
                }
                if private_spirv458 {component454::set_fbo459(false);}
                #[cfg(all(target_os="windows",feature="room-dev"))]
                if private_oracle462{
                    uniform_depth367_sample::set_fbo462(false);
                    if native_phase440 && ready && pipe.static_warm382.finished{
                        let mut actual=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut actual);
                        let draw=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);let read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
                        let samples=gl.get_parameter_i32(glow::SAMPLES);let complete=gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE;
                        let ok=native_phase440 && frame.render_scale==100 && frame.anisotropy==16 && frame.shadow_quality==2048 && frame.indirect_mode==1 && frame.kitchen_effects==2 && !frame.auto_eye && frame.focus[2]<=0. && bath425_mode()==2 && scaled.as_ref().map(|s|s.local_viewport())==Some([0,0,1920,1080]) && actual==[0,0,1920,1080] && draw.is_some() && draw==read && samples==2 && complete && gl.is_enabled(glow::MULTISAMPLE);
                        uniform_depth367_sample::set_fbo462(ok);
                        static RECEIPT462:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                        RECEIPT462.get_or_init(||eprintln!("ORACLE462 native_target ok={ok} actual={actual:?} samples={samples} fbo={draw:?} read_equal={} complete={complete} msaa={} scale={} af={} shadow={} indirect={} kitchen={} auto_eye={} cinema={} bath={} local={:?}",draw==read,gl.is_enabled(glow::MULTISAMPLE),frame.render_scale,frame.anisotropy,frame.shadow_quality,frame.indirect_mode,frame.kitchen_effects,frame.auto_eye,frame.focus[2]>0.,bath425_mode(),scaled.as_ref().map(|s|s.local_viewport())));
                    }
                }
                if private_spirv458 && native_phase440 && ready && pipe.static_warm382.finished{
                    static FBO458D:std::sync::OnceLock<()> = std::sync::OnceLock::new();
                    {
                        let mut actual=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut actual);
                        let draw=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
                        let read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
                        let samples=gl.get_parameter_i32(glow::SAMPLES);
                        let complete=gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE;
                        let ok=native_phase440 && frame.render_scale==100 && frame.anisotropy==16 && frame.shadow_quality==2048
                            && frame.indirect_mode==1 && frame.kitchen_effects==2 && !frame.auto_eye && frame.focus[2]<=0.
                            && bath425_mode()==2 && scaled.as_ref().map(|s|s.local_viewport())==Some([0,0,1920,1080])
                            && actual==[0,0,1920,1080] && draw.is_some() && draw==read && samples==2 && complete && gl.is_enabled(glow::MULTISAMPLE);
                        component454::set_fbo459(ok);
                        FBO458D.get_or_init(||{
                            eprintln!("SPIRV460 fbo predicates native={native_phase440} scale={} af16={} shadow={} indirect={} kitchen={} no_auto_eye={} no_cinema={} bath_mode2={} scaled_viewport={} actual_viewport={} draw_some={} draw_read_equal={} samples2={} complete={complete} msaa_enabled={} bath_mode={} actual_scaled={:?}",
                                frame.render_scale==100,frame.anisotropy==16,frame.shadow_quality==2048,frame.indirect_mode==1,frame.kitchen_effects==2,
                                !frame.auto_eye,frame.focus[2]<=0.,bath425_mode()==2,scaled.as_ref().map(|s|s.local_viewport())==Some([0,0,1920,1080]),
                                actual==[0,0,1920,1080],draw.is_some(),draw==read,samples==2,gl.is_enabled(glow::MULTISAMPLE),bath425_mode(),scaled.as_ref().map(|s|s.local_viewport()));
                            if ok{eprintln!("SPIRV458D native_target actual_px=1920x1080 viewport={actual:?} samples={samples} complete={complete} fbo={draw:?} render_scale=100 AF=16 shadow=2048 indirect=1 kitchen=2 accepted432_route=true proof_only=true");}
                        else{eprintln!("SPIRV458D REJECT native target actual={actual:?} physical={native_phase440} draw={draw:?} read={read:?} samples={samples} complete={complete} scale={} anisotropy={} shadow={} indirect={} kitchen={} auto_eye={} cinema={}",frame.render_scale,frame.anisotropy,frame.shadow_quality,frame.indirect_mode,frame.kitchen_effects,frame.auto_eye,frame.focus[2]>0.);}});
                    }
                }
                if overview390_enabled() && !portrait && ready {
                    let mut actual=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut actual);
                    if frame.render_scale!=100 || frame.anisotropy!=4 || frame.shadow_quality!=2048 || frame.indirect_mode!=1 || frame.kitchen_effects!=2 || frame.auto_eye || frame.focus[2]>0. || scaled.as_ref().map(|s|s.local_viewport())!=Some([0,0,1920,1080]) || actual!=[0,0,1920,1080] || gl.get_parameter_i32(glow::SAMPLES)!=2{
                        overview390_fail("native FBO/quality mismatch");
                    }
                    if overview390 {
                        let mut roof_count=0;let mut roof_indices=0;let mut prev=0;
                        if let Some(mesh)=pipe.mesh.as_ref(){for sec in &mesh.sections{if sec.roof352_roof{roof_count+=1;roof_indices+=sec.end-prev;}prev=sec.end;}}
                        let all=(interior::BEDROOM|interior::LIVING|interior::BATH);
                        if roof_count!=1 || roof_indices!=48_396 || frame.visible_wings&all!=all{
                            overview390_fail("roof/wing certificate mismatch");
                        }else if OVERVIEW390_PAINTS.load(std::sync::atomic::Ordering::Relaxed)==1{
                            eprintln!("OVERVIEW390 native gl={:?} viewport={actual:?} samples=2 scale=100 wings={} all_room_wings={} roof_indices={} eye={:?} actor={}",gl.get_parameter_string(glow::RENDERER),frame.visible_wings,all,roof_indices,frame.eye,actor.is_some());
                        }
                    }
                }
                // Capture actual draw target once, before world/actor passes temporarily bind other FBOs.
                // No glFinish, readback, explicit synchronization or render-state mutation added.
                let observe358=startup_observe358() && ready && sample_ok && !portrait
                    && viewport[2]>0 && viewport[3]>0 && !pipe.first_world358;
                let draw_target358=if observe358 {
                    pipe.world_submitted358=false;
                    let expected=scaled.as_ref().map_or(viewport,|s|s.local_viewport());
                    let mut actual=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut actual);
                    let samples=gl.get_parameter_i32(glow::SAMPLES);
                    let fbo=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
                    Some((expected,actual,samples,fbo,scaled.is_some()))
                }else{None};
                if super::super::small346() && !portrait {
                    assert_eq!(scaled.as_ref().map(|s|s.local_viewport()),Some([0,0,1920,1080]));
                    if pipe.exact_view276==12 {
                        let mut actual=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut actual);
                        eprintln!("OFFSCREEN346 actual={actual:?} samples={} preview={}x{}",gl.get_parameter_i32(glow::SAMPLES),v.width_px,v.height_px);
                    }
                }
                let night282=pipe.night_eligible282(&frame,portrait,actor.is_some());
                if pipe.night282.is_some() && pipe.night_last282!=Some(night282) {
                    eprintln!("NIGHT282 active={night282}");
                    pipe.night_last282=Some(night282);
                }
                if night282 {pipe.swap_night282();}
                if let Some(program)=pipe.program {
                    gl.use_program(Some(program));
                    let vp=scaled.as_ref().map_or(viewport,|s|s.local_viewport());
                    let radius=if portrait {super::super::backdrop::FRAME_RADIUS as f32*info.pixels_per_point} else {0.};
                    coverage467::uniform_4_f32(gl,program,pipe.uniforms.get(gl,program,"cardViewport").as_ref(),
                        vp[0] as f32,vp[1] as f32,vp[2] as f32,vp[3] as f32);
                    coverage467::uniform_1_f32(gl,program,pipe.uniforms.get(gl,program,"cardRadius").as_ref(),radius);
                    gl.use_program(None);
                }
                if let Some(t)=&mut trace277{if scaled.is_some(){t.flags|=64;}}
                phase277::mark(gl,&mut trace277,1);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let direct563_token=warm382_ctx.data(|d|d.get_temp::<u64>(egui::Id::new("openani.direct563.root_frame")));
                #[cfg(all(target_os="windows",feature="room-dev"))] {
                    direct563::set_frame(direct563_token);
                    let step=warm382_stage.and_then(|(_,step)|(matches!(step,4|5)&&pipe.static_warm382.direct567_ctx.is_none()&&!pipe.static_warm382.failed).then_some(step));
                    direct563::set_warm567(step);
                }
                #[cfg(all(target_os="windows",feature="room-dev"))] let doortrace565_world=super::doortrace565::scope("doortrace565-game.tsv","renderer_begin","renderer_end",[warm382_ctx.cumulative_pass_nr() as u64,direct563_token.unwrap_or(0),0,0,0,0,0,0]);
                let actor_tail360=frame_tail_span360("actor_and_world");
                if let Some((renderer,assets,geometry))=&actor {
                    renderer.draw(gl,geometry,assets,rect,0.,Some(&mut |depth| pipe.draw(gl,&frame,depth,&mut trace277,portrait)));
                } else {
                    pipe.draw(gl,&frame,None,&mut trace277,portrait);
                }
                drop(actor_tail360);
                #[cfg(all(target_os="windows",feature="room-dev"))] drop(doortrace565_world);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                {
                    direct563::set_frame(None);direct563::set_warm567(None);
                    if direct563::take_fatal(){
                        // Always close outstanding timing/query owners, never mark the
                        // failed frame complete and never continue room overlay work.
                        pipe.gpu_phase277.end(gl,trace277);
                        pipe.bath577.end(gl,false);
                        if let Some(ticket)=ticket{pipe.performance.end(gl,ticket);}
                        if let Some(ticket)=manual509{pipe.manual_perf508.end(gl,ticket);}
                        if night282{pipe.swap_night282();}
                        if let Some(generation)=direct563_token{
                            warm382_ctx.data_mut(|d|d.insert_temp(egui::Id::new("openani.direct563.fault"),generation));
                        }
                        eprintln!("DIRECT563 FATAL_FRAME renderer_returned=true suppress_swap_required=true");
                        return;
                    }
                }
                if ready && sample_ok && !portrait && !pipe.first_complete357 && requested357(){
                    pipe.first_complete357=true;
                    eprintln!("ASYNC357 first_complete_scene submitted=true deferred={}",pipe.async357.as_ref().map_or(0,|q|q.planned));
                }
                phase277::mark(gl,&mut trace277,12);
                let player_tail360=frame_tail_span360("player_overlays");
                // Preserve one camera depth attachment through the entire room.
                // UI callbacks and the portrait avatar must not intervene here.
                if !portrait && (player || brew_hands109 || wet || mist || screen2 || bath_final49::spray_visible(&frame)) {
                    if let Some(t)=&mut trace277{t.flags|=32;}
                    pipe.draw_player(gl,player,brew_hands109,wet,mist,screen2,&frame);
                }
                drop(player_tail360);
                if night282 {pipe.swap_night282();}
                phase277::mark(gl,&mut trace277,13);
                let scaling_tail360=frame_tail_span360("scaled_finish");
                if let Some(state)=scaled { pipe.scaling.finish(gl,state,frame.focus,overview390_capture); }
                drop(scaling_tail360);
                let query_tail360=frame_tail_span360("existing_query_end");
                #[cfg(all(target_os="windows",feature="room-dev"))] pipe.bath577.end(gl,true);
                pipe.gpu_phase277.end(gl,trace277);
                if let Some(ticket)=ticket{pipe.performance.end(gl,ticket);}
                #[cfg(all(target_os="windows",feature="room-dev"))]
                if let Some(ticket)=manual509{pipe.manual_perf508.end(gl,ticket);}
                #[cfg(all(target_os="windows",feature="room-dev"))]
                if timing486_mode()!=0&&!portrait&&pipe.static_warm382.finished{
                    if let Some(token)=super::dynamic418::timing486_painted(frame.eye,frame.matrix,viewport,ready&&sample_ok&&frame.render_scale==100,timed486,uniform_depth367_sample::timing486_result()){
                        let id=egui::Id::new("openani.timing488.actual_callback");
                        let inserted=warm382_ctx.data_mut(|d|if d.get_temp::<[u64;3]>(id).is_none(){d.insert_temp(id,token);true}else{false});
                        if !inserted{eprintln!("MAIN488 PACE REJECT duplicate renderer callback token");}
                    }
                }
                drop(query_tail360);
                // A freshly linked set is not eligible before one full base-only frame
                // has finished. Later callbacks may admit one never-used route each.
                if ready && sample_ok && !portrait{pipe.stagger_after_publish360=false;}
                if let Some(start)=callback360{
                    eprintln!("FIRSTUSE360 callback_end generation={} trace={} elapsed_ms={:.3}",
                        pipe.startup_generation358,pipe.callback_trace360,start.elapsed().as_secs_f64()*1000.);
                }
                #[cfg(feature="room-dev")]
                if ready && sample_ok && !portrait && (super::preview_door380() || (static_warm382_enabled() && pipe.static_warm382.finished && (super::postwarm_door382() || super::preview_flight385() || overview390_enabled()))){
                    super::route_perf115::mark_preview_painted380(actor.is_some());
                }
                #[cfg(feature="room-dev")]
                if ready && !portrait && pipe.static_warm382.finished && super::dynamic418::enabled(){super::dynamic418::painted(frame.eye,actor.is_some(),[v.width_px,v.height_px]);}
                // End of complete CPU submission callback, including player overlays and scale resolve.
                // This is explicitly NOT a GPU completion, swap/present, screenshot, or visible-pixel promise.
                if let Some((expected,actual,samples,draw_fbo,scaled_on))=draw_target358 {
                    if pipe.world_submitted358 {
                        let mut output=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut output);
                        let output_fbo=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
                        let output_samples=gl.get_parameter_i32(glow::SAMPLES);
                        let generation=pipe.startup_generation358;
                        pipe.first_world358=true;
                        eprintln!("STARTUP358 draw_target generation={generation} expected={expected:?} actual={actual:?} samples={samples} fbo={draw_fbo:?} scaled={scaled_on} output_viewport={output:?} output_samples={output_samples} output_fbo={output_fbo:?}");
                        if actual==expected && actual[2]>0 && actual[3]>0 && samples>=0 {
                            eprintln!("STARTUP356 first_world_draw_complete ready=true viewport={}x{} samples={} scale={} actor={}",actual[2],actual[3],samples,frame.render_scale,actor.is_some());
                            if room_only547 { eprintln!("ROOM_ONLY547 native submitted actor={} fallback_vertices={} native_viewport={}x{} no_avatar_exact={}",actor.is_some(),frame.avatar.len(),actual[2],actual[3],actor.is_none()&&frame.avatar.is_empty()); }
                        }else{
                            // Fail closed; do not manufacture the strict marker from a requested viewport.
                            eprintln!("STARTUP358 first_world_target_mismatch generation={generation}");
                        }
                    }
                }
                if let Some((generation,step))=warm382_stage{
                    if ready && sample_ok && (actor.is_some()||(room_only547&&actor.is_none()&&frame.avatar.is_empty())||step==static_warm382_len()) && pipe.static_warm382.generation==generation
                        && pipe.static_warm382.stage==step && !pipe.static_warm382.awaiting && !pipe.static_warm382.failed{
                        let token=[generation,step as u64+1,pipe.startup_used358.len() as u64];
                        let id=egui::Id::new("openani.static_prewarm382.actual_submission");
                        let inserted=warm382_ctx.data_mut(|d|if d.get_temp::<[u64;3]>(id).is_none(){d.insert_temp(id,token);true}else{false});
                        if inserted{
                            pipe.static_warm382.awaiting=true;eprintln!("STATIC_WARM382 actual_submission stage={} generation={} actual_routes={} eye={:?} doors={:?} actor={}",step,generation,token[2],frame.eye,&frame.pose.home[..2],actor.is_some());
                        }else{pipe.static_warm382.failed=true;eprintln!("STATIC_WARM382 rejected duplicate actual token");}
                    }else{pipe.static_warm382.failed=true;eprintln!("STATIC_WARM382 rejected incomplete actual warm callback");}
                }
            })),
        });
    }

    #[cfg(feature="room-dev")]
    pub(super) fn static_warm382_done(&self)->bool{
        static_warm382_enabled() && self.0.lock().unwrap().static_warm382.finished
    }
    #[cfg(feature="room-dev")]
    pub(super) fn static_warm382_status(&self)->Option<(usize,usize,bool)>{
        if !static_warm382_enabled(){return None;}
        let pipe=self.0.lock().unwrap();
        (!pipe.static_warm382.finished && !(static_warm382_play_enabled() && pipe.static_warm382.failed)).then_some((pipe.static_warm382.stage,static_warm382_len()+1,pipe.static_warm382.failed))
    }
    #[cfg(feature = "room-dev")]
    pub fn install(&self, gl: &glow::Context, update: Update) -> Result<(),String> {
        // Called from App::update with the current eframe GL context, as for avatar uploads.
        unsafe { self.0.lock().unwrap().install(gl,update) }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe { std::mem::take(&mut *self.0.lock().unwrap()).destroy(gl); }
    }
}

pub(super) fn hour() -> f32 {
    // Native screenshot/test-only clock. Player Auto and configured time remain unchanged.
    #[cfg(feature = "room-dev")]
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() {
        if let Ok(value)=std::env::var("OPENANI_QA_HOUR101") {
            if let Ok(hour)=value.parse::<f32>() {
                if hour.is_finite() && (0.0..24.0).contains(&hour) {return hour;}
            }
        }
    }
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default().as_secs() as libc::time_t;
    let mut local: libc::tm = unsafe { std::mem::zeroed() };
    #[cfg(unix)]
    unsafe { libc::localtime_r(&time,&mut local); }
    #[cfg(windows)]
    unsafe { libc::localtime_s(&mut local,&time); }
    local.tm_hour as f32 + local.tm_min as f32 / 60.
}


unsafe fn layout(gl: &glow::Context) -> Result<(glow::VertexArray,glow::Buffer), String> {
    let vao = gl.create_vertex_array()?;
    let buffer = gl.create_buffer().map_err(|e| { gl.delete_vertex_array(vao); e })?;
    gl.bind_vertex_array(Some(vao));
    gl.bind_buffer(glow::ARRAY_BUFFER,Some(buffer));
    let stride=std::mem::size_of::<interior::Vertex>() as i32;
    for (i,n,offset) in [(0,3,0),(1,3,12),(2,2,24),(3,3,32),(4,2,44),(5,2,52)] {
        gl.enable_vertex_attrib_array(i);
        gl.vertex_attrib_pointer_f32(i,n,glow::FLOAT,false,stride,offset);
    }
    Ok((vao,buffer))
}

// Called only for packed f32 arrays and u32 indices.
unsafe fn bytes<T>(values: &[T]) -> &[u8] {
    std::slice::from_raw_parts(values.as_ptr().cast(),std::mem::size_of_val(values))
}

impl Mesh {
    // Append only original triangle triples. The main, mirror and shadow index
    // offsets and vertex program are unchanged, including animation uniforms.
    fn append_large_depth(scene:&mut interior::Scene)->Vec<(i32,i32)>{
        if !scene.exact_static280 || std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()!=Ok("audited271")
            || std::env::var("OPENANI_LARGE_DEPTH").as_deref()!=Ok("1"){
            return Vec::new();
        }
        let dense_snapshot357=scene_prep357_enabled().then(dense305_requested357);
        if let Some(dense)=dense_snapshot357{eprintln!("SCENE_PREP357 depth snapshot dense={dense}");}
        let mut ranges=Vec::with_capacity(scene.sections.len());
        let first=scene.indices.len();
        let mut from=0;
        for section in &scene.sections{
            let start=scene.indices.len();
            // Never claim depth for masks, procedural holes, alternate draws
            // or sections whose color submission has additional visibility rules.
            if depth_section304(section) {
                for i in (from..section.end as usize).step_by(3){
                    let tri=[scene.indices[i],scene.indices[i+1],scene.indices[i+2]];
                    let [a,b,c]=tri.map(|j|&scene.vertices[j as usize]);
                    if !depth_triangle304(a,b,c,dense_snapshot357){continue;}
                    scene.indices.extend_from_slice(&tri);
                }
            }
            ranges.push((start as i32,scene.indices.len() as i32));
            from=section.end as usize;
        }
        debug_assert_eq!(from,scene.opaque as usize);
        debug_assert!(ranges.iter().all(|&(a,b)|a>=first as i32 && a<=b && (b-a)%3==0 && b as usize<=scene.indices.len()));
        eprintln!("LARGE_DEPTH triangles={}",(scene.indices.len()-first)/3);
        ranges
    }
    fn append_extra_depth442(scene:&mut interior::Scene,bath:&[(i32,i32)],living:&[(i32,i32)])->Vec<(i32,i32)>{
        if depth442_mode()==0 || !scene.exact_static280{return Vec::new();}
        let mut ranges=Vec::with_capacity(scene.sections.len());let first=scene.indices.len();let mut lo=0i32;
        for sec in &scene.sections{
            let start=scene.indices.len();let hi=sec.end;
            if depth_section304(sec) && sec.wing==interior::LIVING && !sec.bath_mirror && !sec.entry_wall283 && sec.wardrobe_primitives362.is_empty(){
                for i in (lo..hi).step_by(3){
                    let certified=bath.get(bath.partition_point(|s|s.1<=i)).is_some_and(|s|s.0<=i && i+3<=s.1)
                        || living.get(living.partition_point(|s|s.1<=i)).is_some_and(|s|s.0<=i && i+3<=s.1);
                    if !certified{continue;}
                    let tri=[scene.indices[i as usize],scene.indices[i as usize+1],scene.indices[i as usize+2]];
                    let [a,b,c]=tri.map(|j|&scene.vertices[j as usize]);
                    if depth_triangle304(a,b,c,Some(false)){continue;}
                    if ![a,b,c].iter().all(|v|v.iter().all(|f|f.is_finite()) && !matches!((v[11]+0.5) as i32,13|21|22|27|34) && !matches!((v[12]+0.5) as i32,30|74|103|107|153|181)){continue;}
                    let p=|v:&interior::Vertex|vec3(v[0],v[1],v[2]);
                    let area=(p(b)-p(a)).cross(p(c)-p(a)).length_squared();
                    if !(area.is_finite() && area>0. && area<0.000004){continue;}
                    scene.indices.extend_from_slice(&tri);
                }
            }
            ranges.push((start as i32,scene.indices.len() as i32));
            if scene.indices.len()>start{eprintln!("DEPTH442 coverage section={} soc={} source=[{lo},{hi}) extra_indices={}",nonbath435_name(sec.nonbath435),sec.soc361,scene.indices.len()-start);}
            lo=hi;
        }
        debug_assert_eq!(lo,scene.opaque);
        eprintln!("DEPTH442 coverage total_extra_indices={} original_color_order=true",scene.indices.len()-first);
        ranges
    }
    fn plan_solid_spans(scene:&interior::Scene)->Vec<(i32,i32,(i32,i32))> {
        // Group only consecutive triangles. Preserve the original order, including depth ties.
        let dense_snapshot357=scene_prep357_enabled().then(dense305_requested357);
        if let Some(dense)=dense_snapshot357{eprintln!("SCENE_PREP357 plan snapshot dense={dense}");}
        let mut solid_spans=Vec::new();
        if scene.exact_static280 && std::env::var("OPENANI_SOLID_SHADER").as_deref()==Ok("1"){
            let materials=material_shaders(); let bath_tile=bath_tile_color288(); let bath309=materials && bath_solid309(); let bath_skip323=if bath309 {if candidate329_on(){Some(57)}else{std::env::var("OPENANI_QA_BATH_SKIP323").ok().and_then(|v|v.parse::<i32>().ok())}}else{None}; let kitchen=materials && kitchen_solid290(); let bedroom=materials && bedroom_solid293();
            let early321=generic_early321(); let desk307=materials && desk_solid307(); let desk_skip308=if desk307 {if candidate329_on(){Some(48)}else{std::env::var("OPENANI_QA_DESK_SKIP308").ok().and_then(|v|v.parse::<i32>().ok())}}else{None}; let roof=materials && roof_solid299(); let hw303=materials && hallwood303(); let e304=materials && early304(); let kitchen_skip=if kitchen {std::env::var("OPENANI_QA_KITCHEN_SKIP292").ok().and_then(|v|v.parse::<i32>().ok())}else{None};
            let mut first=0;
            for section in &scene.sections {
                let end=section.end as usize;
                if section.piece.is_none() && !section.panorama {
                    let mut run=first;
                    let mut part=(-1,-1);
                    for i in (first..=end).step_by(3) {
                        let next=if i==end {(-1,-1)} else {
                            let ids=&scene.indices[i..i+3];
                            let p=|j:u32| (scene.vertices[j as usize][12]+0.5) as i32;
                            let a=p(ids[0]);
                            if (matches!(a,0|75|89) || (roof && a==72) || (kitchen && a==86) || (bedroom && bedroom_key293(a,-1)) || (desk307 && matches!(a,2|24|25))) && p(ids[1])==a && p(ids[2])==a {
                                let kind=|j:u32| (scene.vertices[j as usize][11]+0.5) as i32;
                                let k=kind(ids[0]);
                                // Force the selected suspect material through the unchanged
                                // original program, including any mixed-material triangle.
                                if a==2 && desk_skip308.is_some_and(|skip|skip==-1 || ids.iter().any(|&j|kind(j)==skip)) {(-1,-1)} else if e304 && matches!((a,k),(89,1)|(0,12)) && depth_section304(section)
                                    && ids.iter().all(|&j|kind(j)==k && scene.vertices[j as usize][2]>3.0001)
                                    && depth_triangle304(&scene.vertices[ids[0] as usize],&scene.vertices[ids[1] as usize],&scene.vertices[ids[2] as usize],dense_snapshot357) {
                                    (a,k+2000)
                                } else if hw303 && a==89 && k==1 && ids.iter().all(|&j|kind(j)==1 && scene.vertices[j as usize][2].is_finite() && scene.vertices[j as usize][2]>3.0001) {(89,1001)} else if a==72 && (k!=47 || kind(ids[1])!=47 || kind(ids[2])!=47) {(-1,-1)} else if a==86 && kitchen_skip.is_some_and(|skip|ids.iter().any(|&j|kind(j)==skip)) {(-1,-1)}
                                else if desk307 && matches!(a,24|25) {if k==29 && kind(ids[1])==29 && kind(ids[2])==29 {(a,29)}else{(-1,-1)}} else if materials && SOLID_KEYS[3..].contains(&(a,k)) && ((a,k)!=(0,53) || bath_tile) && (!bedroom_key293(a,k) || bedroom) && (!desk_key307(a,k) || desk307) && (!bath_key309(a,k) || (bath309 && section.bath_solid309 && !bath_skip323.is_some_and(|skip|ids.iter().any(|&j|kind(j)==skip)))) &&
                                    kind(ids[1])==k && kind(ids[2])==k {(a,k)}else{(a,-1)}
                            }else{(-1,-1)}
                        };
                        // Only substitute otherwise generic colors, preserving previously verified shaders.
                        let next=if early321 && next==(-1,-1) && i<end && section.early_generic321
                            && scene.indices[i..i+3].iter().all(|&j|early_vertex321(&scene.vertices[j as usize])){
                            (9999,-1)
                        }else{next};
                        if next!=part {
                            if part.0>=0 && i-run>=288 {solid_spans.push((run as i32,i as i32,part));}
                            run=i;
                            part=next;
                        }
                    }
                }
                if materials && stage355_on() && section.panorama && (first as i32,end as i32)==(STAGE355_LO,STAGE355_HI)
                    && scene.indices.get(first..end).is_some_and(|indices|indices.len()==100_488
                        && indices.iter().all(|&j|scene.vertices.get(j as usize).is_some_and(|v|
                            v.iter().all(|x|x.is_finite()) && (v[12]+0.5) as i32==74
                            && matches!((v[11]+0.5) as i32,15|16|17|18|19|46))))
                {
                    solid_spans.push((STAGE355_LO,STAGE355_HI,STAGE355_KEY));
                    eprintln!("STAGE355 planned exact opaque indices=100488");
                }
                first=end;
            }
            if materials && early321 && curtain340_on(){solid_spans=curtain340_spans(scene,solid_spans);}
            if materials && bath_wethook343_on(){
                if let Some((lo,hi,key))=bath_wethook343_span(scene){
                    if !solid_spans.iter().any(|&(a,b,_)|a<hi && b>lo){
                        solid_spans.push((lo,hi,key));solid_spans.sort_unstable_by_key(|x|x.0);
                        eprintln!("WETHOOK343 planned exact indices={}",hi-lo);
                    }
                }
            }
            if materials && bath_assembly351_on() && bath_assembly351_certified(scene){
                // Only remap the exact original 0/-1 plan. No overlap, split, or new draw.
                if let Some(span)=solid_spans.iter_mut().find(|s|**s==(385428,397836,(0,-1))){
                    span.2=BATH_ASSEMBLY57_KEY;
                    eprintln!("BATH_ASSEMBLY351 planned exact indices=12408");
                }
            }
            if materials && bath_late359_on() && bath_assembly351_certified(scene)
                && (tile_region365_mode()==0 || tile_region365_certified(scene)){
                if let Some(span)=solid_spans.iter_mut().find(|s|**s==(385428,397836,(0,-1))){
                    span.2=BATH_LATE359_KEY;
                    eprintln!("BATH_LATE359 planned exact indices=12408");
                    if tile_region365_mode()!=0{eprintln!("TILE_REGION365 exact emitted indices=12408 domain=true");}
                }
            }
            let mode364=bath_zone364_mode();
            if materials && matches!(mode364,1|2) && bath_zone364_tile(scene,&solid_spans){
                if let Some(span)=solid_spans.iter_mut().find(|s|**s==(385428,397836,(0,-1))){
                    span.2=BATH_ZONE364_KEY;
                    eprintln!("BATH_ZONE364 planned mode={mode364} draws=1 indices=12408");
                }
            }else if materials && matches!(mode364,3|4|5|6) && bath_zone364_dynamic(scene,&solid_spans){
                // Preserve the original aggregate range and order; native draw batching
                // may clip at active section/variant boundaries exactly as before.
                solid_spans.push((7767783,7944387,BATH_ZONE364_KEY));
                solid_spans.sort_unstable_by_key(|s|s.0);
                eprintln!("BATH_ZONE364 planned mode={mode364} ranges=4 indices=176604");
            }
            if materials && early321 && hall_zone361_on() && hall_zone361_certified(scene,&solid_spans){
                let mut moved=0;
                for span in &mut solid_spans{
                    if span.2==(9999,-1) && HALL_ZONE361_RANGES.iter().any(|&(a,b,_)|a==span.0&&b==span.1){
                        span.2=HALL_ZONE361_KEY;moved+=span.1-span.0;
                    }
                }
                eprintln!("HALL_ZONE361 planned draws=4 indices={moved}");
            }
            for key in [DESK_SCREEN363_KEY,SEAT_ROOM363_KEY]{
                if materials && desk_local363_on(key) && desk_local363_certified(scene,&solid_spans,key){
                    let ranges=if key==DESK_SCREEN363_KEY{&DESK_SCREEN363_RANGES}else{&SEAT_ROOM363_RANGES};
                    let mut count=0;
                    for &(lo,hi,_,_) in ranges{solid_spans.push((lo,hi,key));count+=hi-lo;}
                    solid_spans.sort_unstable_by_key(|s|s.0);
                    eprintln!("DESK_LOCAL363 planned key={key:?} draws=2 indices={count}");
                }
            }
            debug_assert!(solid_spans.windows(2).all(|w|w[0].1<=w[1].0));
            debug_assert!(solid_spans.iter().all(|&(a,b,_)|a>=0 && b<=scene.opaque && a%3==0 && b%3==0));
        }
        solid_spans
    }

    unsafe fn create(gl: &glow::Context, mut scene: interior::Scene,
                     solid_spans:Vec<(i32,i32,(i32,i32))>,fetch337:bool,reuse_masks357:Option<KindMasks351>,weld377:u8) -> Result<Self,String> {
        let meshprep377=InstallTrace377::begin("mesh_cpu_cert_and_depth",None);
        let total=scene.indices.len() as i32;
        let kind_masks351=reuse_masks357.unwrap_or_else(||masks351(&scene,&solid_spans));
        let room_proof362=room_class362_proof(&scene,&solid_spans);
        let bath425=bath425_cert(&scene);
        let living435=living435_cert(&scene);
        if living435_mode()!=0{
            let mut stats=std::collections::BTreeMap::<(u8,(i32,i32)),(u64,u64)>::new();let mut section_lo=0;
            for sec in &scene.sections{
                let hi=sec.end;
                if sec.nonbath435!=0{
                    for &(lo,end,key) in &solid_spans[solid_spans.partition_point(|x|x.1<=section_lo)..]{
                        if lo>=hi{break;}if key.0!=0{continue;}
                        let a=lo.max(section_lo);let b=end.min(hi);if a>=b{continue;}
                        let eligible=living435[living435.partition_point(|s|s.1<=a)..].iter().take_while(|s|s.0<b)
                            .map(|&(x,y)|(b.min(y)-a.max(x)).max(0) as u64).sum::<u64>();
                        let v=stats.entry((sec.nonbath435,key)).or_default();v.0+=(b-a) as u64;v.1+=eligible;
                    }
                }
                section_lo=hi;
            }
            for ((id,key),(total,eligible)) in stats{eprintln!("LIVING435 named census name={} key={key:?} total_indices={total} eligible_indices={eligible}",nonbath435_name(id));}
        }
        let late_domains367=late_domains367_proof(&scene);
        if reuse_masks357.is_some(){eprintln!("SCENE_PREP357 mesh reused masks");}
        let uniform_depth367_mesh=uniform_depth367_mode()!=0 && bath_zone364_dynamic(&scene,&[]);
        let large_depth=Self::append_large_depth(&mut scene);
        let extra_depth442=Self::append_extra_depth442(&mut scene,&bath425,&living435);
        if fetch337 {vertex_fetch337::reorder(&mut scene,total as usize)?;}
        let shadow_rect372_chair=shadow_rect372::certify(&scene);
        let door_partition381=shadows::DoorPartition381::certify(&scene);
        let generic_nk373=generic_nk373_proof(&scene,&solid_spans);
        let mut mirror_pack375=!fetch337 && mirror_pack375_scene(&scene);
        // Preserve CPU canonical scene throughout certification and mirror planning.
        let weld_upload377=geometry_weld377::prepare(&scene,total as usize,&large_depth,weld377)?;
        drop(meshprep377);
        let meshgl377=InstallTrace377::begin("mesh_gl_layout_and_upload",None);
        let index = gl.create_buffer()?;
        let fallback = layout(gl).map_err(|e| { gl.delete_buffer(index); e })?;
        let (vao,buffer) = layout(gl).map_err(|e| {
            gl.delete_buffer(index);
            gl.delete_buffer(fallback.1);
            gl.delete_vertex_array(fallback.0);
            e
        })?;

        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER,Some(index));
        let (gpu_v377,gpu_i377)=weld_upload377.as_ref().map_or((scene.vertices.as_slice(),scene.indices.as_slice()),|x|(x.vertices.as_slice(),x.indices.as_slice()));
        #[cfg(all(target_os="windows",feature="room-dev"))] let domain521_cert=domain521::mesh_cert(&scene,&solid_spans,gpu_v377,gpu_i377,fetch337,weld377);
        #[cfg(all(target_os="windows",feature="room-dev"))] let assembly541_cert=assembly541::cert(&scene,&solid_spans,gpu_v377,gpu_i377,fetch337,weld377);
        #[cfg(all(target_os="windows",feature="room-dev"))] let corridor553_cert=corridor553::physical(&scene,&solid_spans,gpu_v377,gpu_i377,fetch337,weld377);
        #[cfg(all(target_os="windows",feature="room-dev"))] let bath555_cert=bath555::physical(&scene,&solid_spans,gpu_v377,gpu_i377,fetch337,weld377);
        #[cfg(all(target_os="windows",feature="room-dev"))] let kitchen556_cert=kitchen556::physical(&scene,&solid_spans,gpu_v377,gpu_i377,fetch337,weld377);
        #[cfg(all(target_os="windows",feature="room-dev"))] if mirror558_allowed(){mirror_pack375 &= mirror558::physical(&scene,gpu_v377,gpu_i377,fetch337,weld377);}
        #[cfg(all(target_os="windows",feature="room-dev"))] let mirror598_cert=mirror598::certify(&scene,gpu_v377,gpu_i377,fetch337,weld377);
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER,bytes(gpu_v377),glow::STATIC_DRAW);
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER,bytes(gpu_i377),glow::STATIC_DRAW);
        if weld377!=0{eprintln!("WELD377 gpu upload complete vertex_bytes={} index_bytes={} canonical_mirror=true",std::mem::size_of_val(gpu_v377),std::mem::size_of_val(gpu_i377));}
        gl.bind_vertex_array(None);
        drop(meshgl377);
        let _mirrorprep377=InstallTrace377::begin("mesh_cpu_mirror_batches",None);
        let mirror_batches=bath_mirror::batches(&scene);
        Ok(Self { #[cfg(all(target_os="windows",feature="room-dev"))] mirror598_cert, #[cfg(all(target_os="windows",feature="room-dev"))] domain521_cert, #[cfg(all(target_os="windows",feature="room-dev"))] assembly541_cert, #[cfg(all(target_os="windows",feature="room-dev"))] corridor553_cert, #[cfg(all(target_os="windows",feature="room-dev"))] bath555_cert, #[cfg(all(target_os="windows",feature="room-dev"))] kitchen556_cert, uniform_depth367_mesh,shadow_rect372_chair,door_partition381,door_mode381:std::cell::Cell::new(0),door_stats381:std::cell::Cell::new((0,0,false)),vao,buffer,index,fallback,sections:scene.sections,mirror_batches,known_liquid_cavity127:scene.known_liquid_cavity127,exact_static280:scene.exact_static280,assembly_main_qa:scene.assembly_main_qa,phone_hand_indices150:scene.phone_hand_indices150,transparent:scene.transparent,
                  opaque:scene.opaque,body_start:scene.body_start,
                  water_start:scene.water_start,mist_start:scene.mist_start,total,large_depth,extra_depth442,solid_spans,kind_masks351,room_proof362,late_domains367,bath425,living435,generic_nk373,mirror_pack375,draw_probe306:Default::default() })
    }

    unsafe fn draw_opaque(&self,gl:&glow::Context,vp:Mat4,visible_wings:Option<(u8,bool,Option<Vec3>,Option<bool>)>,
                         program:glow::Program,uniforms:&UniformCache,chess:&super::chess::Layout,variants:u32,stock_visible:bool,snack_recipe:Option<u8>,monster_active:[Option<bool>;14],
                         kitchen:&[(i32,i32,&KitchenMainQa,usize)],portal350:Option<(Vec3,bool)>,roof352:Option<(Vec3,bool)>,wardrobe_primitive362:Option<bool>,mut soc361:Option<soc361::Trace>,uniform_depth367:Option<&std::cell::Cell<(u32,u32)>>) -> [(u32,u32);SOLID_COUNT] {
        let w=vp.row(3);
        let planes=[w+vp.row(0),w-vp.row(0),w+vp.row(1),w-vp.row(1),w+vp.row(2),w-vp.row(2)];
        let profile=uniform_depth367.is_none() && visible_wings.is_some() && self.exact_static280 && draw306::enabled(gl);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if uniform_depth367_sample::oracle462_active() && (profile||self.door_mode381.get()!=0||uniform_depth367.is_some()||soc361.is_some()||std::env::var_os("OPENANI_QA_REPLAY371").is_some()){
            uniform_depth367_sample::oracle462_reject("unsupported draw/profile/replay/SOC/door partition");return [(0,0);SOLID_COUNT];
        }
        let sampled=profile && self.draw_probe306.borrow_mut().begin(gl);
        let normal_wc_trace=normal_wc391_mode()!=0
            && !NORMAL_WC391_DRAW.load(std::sync::atomic::Ordering::Relaxed);
        let wc391_trace=overview_wc391_mode()!=0 && (overview390_cutaway() || normal_wc_trace)
            && uniform_depth367.is_none() && visible_wings.is_some();
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let oracle_scratch462=uniform_depth367_sample::oracle462_active()&&!uniform_depth367_sample::main469_present_color();
        #[cfg(not(all(target_os="windows",feature="room-dev")))]
        let oracle_scratch462=false;
        let wc_trace371=(wc_table371_mode()!=0 || wc391_trace) && uniform_depth367.is_none() && visible_wings.is_some() && !oracle_scratch462;
        let wc_base371=std::cell::Cell::new((0u32,0u32));
        let trace374=depth_family374_mode()!=0 && uniform_depth367.is_none()
            && REQUEST346.load(std::sync::atomic::Ordering::Relaxed);
        let trace373=generic_nk373_mode()!=0 && uniform_depth367.is_none() && visible_wings.is_some()
            && REQUEST346.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if uniform_depth367_sample::oracle462_active() && (trace374||trace373){uniform_depth367_sample::oracle462_reject("unsupported trace path");return [(0,0);SOLID_COUNT];}
        let generic_shot373=std::cell::Cell::new((0u32,0u32,false));
        if trace373{eprintln!("GENERIC_NK373 shot_begin mode={}",generic_nk373_mode());}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let default_write472=!uniform_depth367_sample::oracle462_equal();
        #[cfg(not(all(target_os="windows",feature="room-dev")))]
        let default_write472=true;
        let issue=|lo:i32,hi:i32,key:(i32,i32),count:i32,expected_program:glow::Program,expected_write:bool|{
            #[cfg(all(target_os="windows",feature="room-dev"))]
            if uniform_depth367_sample::oracle462_active()&&!uniform_depth367_sample::oracle462_issue(gl,lo,hi,key,count,expected_program,expected_write){return;}
            #[cfg(all(target_os="windows",feature="room-dev"))]
            if uniform_depth367_sample::coverage466_depth_arm(){uniform_depth367_sample::coverage466_issue(gl,lo,hi,key,count,expected_program,expected_write);return;}
            let part381=self.door_mode381.get();
            if part381!=0{
                if let Some(cert)=self.door_partition381.as_ref(){
                    cert.issue(gl,lo,hi,count,part381,&self.door_stats381);
                }else{self.door_stats381.set((0,0,true));}
                return;
            }
            if wc_trace371 && key==(-1,-1) && count==1 && hi>lo{
                let (d,n)=wc_base371.get();wc_base371.set((d+1,n+(hi-lo) as u32));
            }
            if let Some(t)=uniform_depth367{
                // Same ordinary batching/visibility. No redundant shader
                // link, no material program, no reflection or shadow draw.
                if count!=1 || key==(-3,-3) || key==(-4,-4){return;}
                let x=lo.max(UNIFORM_DEPTH367_LO);let y=hi.min(UNIFORM_DEPTH367_HI);
                if y>x{
                    debug_assert!(x%3==0 && y%3==0);
                    gl.draw_elements(glow::TRIANGLES,y-x,glow::UNSIGNED_INT,x*4);
                    let (d,n)=t.get();t.set((d+1,n+(y-x) as u32));
                }
                return;
            }
            if trace374{depth_family374_issue(gl,lo,hi,key,count);}
            #[cfg(all(target_os="windows",feature="room-dev"))]
            let replay371_ticket=replay_samples371::before_issue(gl,lo,hi,key,count);
            #[cfg(all(target_os="windows",feature="room-dev"))] if domain521::issue(gl,self.domain521_cert,lo,hi,key,count,expected_program,expected_write){return;}
            #[cfg(all(target_os="windows",feature="room-dev"))] if assembly541::issue(gl,self.assembly541_cert,lo,hi,key,count,expected_program,expected_write){return;}
            #[cfg(all(target_os="windows",feature="room-dev"))] if direct563::issue(gl,lo,hi,key,count,expected_program,expected_write){return;}
            #[cfg(all(target_os="windows",feature="room-dev"))] if corridor553::issue(gl,self.corridor553_cert,lo,hi,key,count,expected_program,expected_write){return;}
            #[cfg(all(target_os="windows",feature="room-dev"))] if bath555::issue(gl,self.bath555_cert,lo,hi,key,count,expected_program,expected_write){return;}
            #[cfg(all(target_os="windows",feature="room-dev"))] if kitchen556::issue(gl,self.kitchen556_cert,lo,hi,key,count,expected_program,expected_write){return;}
            if sampled {
                self.draw_probe306.borrow_mut().draw(gl,lo,hi,key,count);
            }else if count==1 {
                gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);
            }else{
                gl.draw_elements_instanced(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4,count);
            }
            #[cfg(all(target_os="windows",feature="room-dev"))]
            replay_samples371::after_issue(gl,replay371_ticket);
        };
        let mut start=0;
        let mut end=0;
        let (mut draws,mut indices)=(0_u32,0_u32); // Profile actual submitted opaque work.
        let mut eligible=[(0_u32,0_u32);SOLID_COUNT];
        let mut south355_usage:Option<(usize,u32)>=None;
        let entry_mode284=visible_wings.and_then(|(_,_,_,mode)|mode);
        let mut cuts284=Vec::<(i32,i32)>::new();
        if entry_mode284==Some(true) {
            let mut start=0;
            for section in &self.sections {
                if section.entry_hidden284 && section.end>start {
                    if let Some((_,end))=cuts284.last_mut().filter(|(_,end)|*end==start){
                        *end=section.end;
                    }else{cuts284.push((start,section.end));}
                }
                start=section.end;
            }
        }
        let mut removed284=0_u32;
        let mut portal_indices350=0_u32;
        let mut roof_indices352=[0_u32;2];
        let mut stock284=|start:i32,end:i32| ->u32 {
            if stage355_control() && (start,end)==(STAGE355_LO,STAGE355_HI){
                static STOCK_WEST355:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                STOCK_WEST355.get_or_init(||eprintln!("STAGE355 west stock indices={}",end-start));
            }
            if kitchen.is_empty(){
                issue(start,end,(-1,-1),1,program,default_write472);
                return 1;
            }
            let mut cursor=start;
            let mut calls=0;
            // The caller sorts and overlap-checks qa_spans. Binary-search the
            // first span that could intersect this batch; later starts are
            // monotonically increasing, so stop at the end of this batch.
            let suffix=&kitchen[kitchen.partition_point(|&(_,hi,_,_)|hi<=start)..];
            for &(lo,hi,route,slot) in suffix{
                if lo>=end {break;}
                if route.solid_part==Some(STAGE355_KEY) && (start,end)!=(STAGE355_LO,STAGE355_HI){continue;}
                let lo=lo.max(start);
                let hi=hi.min(end);
                if hi<=lo {continue;}
                if cursor<lo {
                    issue(cursor,lo,(-1,-1),1,program,default_write472);
                    calls+=1;
                }
                let key360=route.solid_part.unwrap_or((-2,-2));
                let trace360=first_use360_on() && route.uniforms.1.get()&2==0;
                let bind360=trace360.then(||begin_first360("first_draw_bind",key360,route.program));
                gl.use_program(Some(route.program));
                component454::first_draw(gl,route.program,key360);
                if let Some(start)=bind360{end_first360(start,"first_draw_bind",key360,route.program);}
                if route.solid_part==Some(STAGE355_KEY) {
                    // Same fragment math, dynamic kind and same original vertex program.
                    let south=route.uniforms.get(gl,route.program,"southStage");
                    coverage467::uniform_1_i32(gl,route.program,south.as_ref(),0);
                    static WEST355:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    WEST355.get_or_init(||eprintln!("STAGE355 west active indices={}",hi-lo));
                }
                // All early spans have been submitted by the exact same large-depth
                // predicate; no early depth writes even if the fragment discards.
                let early=route.solid_part.is_some_and(early_key304);
                if early{gl.depth_mask(false);}
                let draw360=trace360.then(||begin_first360("first_draw_dispatch",key360,route.program));
                if trace373 && key360==GENERIC_NK373_KEY{
                    let cert=self.generic_nk373.iter().find(|s|s.lo<=lo && hi<=s.hi);
                    let current=gl.get_parameter_program(glow::CURRENT_PROGRAM);
                    let exact=cert.is_some() && current==Some(route.program) && lo<hi && lo%3==0 && hi%3==0;
                    let (d,n,bad)=generic_shot373.get();generic_shot373.set((d+1,n+(hi-lo) as u32,bad||!exact));
                    if let Some(s)=cert{
                        eprintln!("GENERIC_NK373 issued mode={} lo={lo} hi={hi} indices={} cert_lo={} cert_hi={} parts={:032x} kinds={:032x} role=0 program={:?} current={current:?} exact={exact}",generic_nk373_mode(),hi-lo,s.lo,s.hi,s.parts,s.kinds,route.program);
                    }else{eprintln!("GENERIC_NK373 fallback uncertified issued range lo={lo} hi={hi}");}
                }
                issue(lo,hi,key360,1,route.program,default_write472&&!early);
                if let Some(start)=draw360{
                    route.uniforms.1.set(route.uniforms.1.get()|2);
                    end_first360(start,"first_draw_dispatch",key360,route.program);
                }
                if early{
                    #[cfg(all(target_os="windows",feature="room-dev"))]
                    let write=!uniform_depth367_sample::oracle462_equal();
                    #[cfg(not(all(target_os="windows",feature="room-dev")))]
                    let write=true;
                    gl.depth_mask(write);
                }
                gl.use_program(Some(program));
                calls+=1;
                eligible[slot].0+=1;eligible[slot].1+=(hi-lo) as u32;
                cursor=hi;
            }
            if cursor<end{
                issue(cursor,end,(-1,-1),1,program,default_write472);
                calls+=1;
            }
            calls
        };
        let mut regular=|start:i32,end:i32| ->u32 {
            // Split only when stock would issue the original batch: the
            // special panorama/instanced ordering stays unchanged.
            let mut cursor=start;
            let mut calls=0;
            for &(lo,hi) in &cuts284 {
                let a=lo.max(start);let b=hi.min(end);
                if a>=b {continue;}
                if a>cursor {calls+=stock284(cursor,a);}
                removed284+=(b-a) as u32;
                cursor=b;
            }
            if end>cursor {calls+=stock284(cursor,end);}
            calls
        };
        for section in &self.sections {
            // Reuse the printed scenery through the second aperture without a
            // duplicate mesh or another indoor shadow pass.
            if section.panorama && visible_wings.is_some_and(|(w,_,_,_)|w & interior::LIVING!=0)
                && !planes.iter().any(|plane| {
                    let n=plane.truncate();
                    n.dot(vec3(1.23,1.44,9.74))+plane.w+n.abs().dot(vec3(2.28,1.29,0.12))<0.
                }) {
                // South has always been a distinct existing draw. Route the same
                // 100,488 indices only when the exact Stage program linked and
                // its own southStage uniform is active, then restore both states.
                let stage=if (end,section.end)==(STAGE355_LO,STAGE355_HI) {
                    kitchen.iter().find_map(|&(a,b,route,slot)|{
                        if (a,b)==(STAGE355_LO,STAGE355_HI) && route.solid_part==Some(STAGE355_KEY) {
                            route.uniforms.get(gl,route.program,"southStage").map(|south|(route,slot,south))
                        }else{None}
                    })
                }else{None};
                if let Some((route,slot,south))=stage {
                    let trace360=first_use360_on() && route.uniforms.1.get()&2==0;
                    let bind=trace360.then(||begin_first360("first_draw_bind",STAGE355_KEY,route.program));
                    gl.use_program(Some(route.program));
                    if let Some(start)=bind{end_first360(start,"first_draw_bind",STAGE355_KEY,route.program);}
                    coverage467::uniform_1_i32(gl,route.program,Some(&south),1);
                    let draw=trace360.then(||begin_first360("first_draw_dispatch",STAGE355_KEY,route.program));
                    draws+=1;indices+=(section.end-end) as u32;issue(end,section.end,(-3,-3),1,route.program,default_write472);
                    if let Some(start)=draw{
                        route.uniforms.1.set(route.uniforms.1.get()|2);
                        end_first360(start,"first_draw_dispatch",STAGE355_KEY,route.program);
                    }
                    coverage467::uniform_1_i32(gl,route.program,Some(&south),0);
                    gl.use_program(Some(program));
                    south355_usage=Some((slot,(section.end-end) as u32));
                    static SOUTH355:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    SOUTH355.get_or_init(||eprintln!("STAGE355 south active indices={}",section.end-end));
                }else{
                    if stage355_control() && (end,section.end)==(STAGE355_LO,STAGE355_HI){
                        static STOCK_SOUTH355:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                        STOCK_SOUTH355.get_or_init(||eprintln!("STAGE355 south stock indices={}",section.end-end));
                    }
                    let south=uniforms.get(gl,program,"southStage");
                    if uniform_depth367.is_none(){coverage467::uniform_1_i32(gl,program,south.as_ref(),1);}
                    draws+=1;indices+=(section.end-end) as u32;issue(end,section.end,(-3,-3),1,program,default_write472);
                    if uniform_depth367.is_none(){coverage467::uniform_1_i32(gl,program,south.as_ref(),0);}
                }
            }
            let inactive_snack=snack_recipe.zip(section.snack_recipe).is_some_and(|(a,b)|a!=b);
            let inactive_monster=section.monster_lod.is_some_and(|(slot,high)|monster_active[slot]!=Some(high));
            let roof_hidden390=overview390_cutaway() && visible_wings.is_some() && section.roof352_roof;
            if roof_hidden390{static HIT:std::sync::OnceLock<()>=std::sync::OnceLock::new();HIT.get_or_init(||eprintln!("OVERVIEW390 roof_main omitted_indices={}",section.end-end));}
            let skip=roof_hidden390 || inactive_monster || inactive_snack || (section.stock && !stock_visible) ||
                visible_wings.map_or(!section.casts,|(wings,_,_,_)| section.wing & wings==0);
            let hidden=skip || section.variants & variants==0 || section.bounds.is_some_and(|(centre,extent)|
                planes.iter().any(|plane| {
                    let n=plane.truncate();
                    n.dot(centre)+plane.w+n.abs().dot(extent)< -0.002
                }));
            let candidate350=!hidden && portal350.is_some_and(|(eye,_)|portal350_hidden(section,eye,vp));
            if candidate350 {portal_indices350+=(section.end-end) as u32;}
            let hidden=hidden || candidate350 && portal350.is_some_and(|(_,on)|on);
            let candidate352=if !hidden {roof352.and_then(|(eye,_)|roof352_hidden(section,eye,vp))}else{None};
            if let Some(role)=candidate352 {roof_indices352[role]+=(section.end-end) as u32;}
            let hidden=hidden || candidate352.is_some() && roof352.is_some_and(|(_,on)|on);
            // Telemetry only: stock visibility and batches remain unchanged.
            if !hidden {
                if let (Some(t),Some((w,_,_,_)))=(soc361.as_mut(),visible_wings){
                    t.candidate(section,((section.end-end)/3).max(0) as u32,vp,w,variants);
                }
            }
            // Main-only, exact packed primitive intervals. Depth, shadow and
            // reflection paths keep stock. Never reorder original triangles.
            if let Some(on)=wardrobe_primitive362.filter(|_|!hidden && section.portal350_wardrobe
                && section.wing==interior::BEDROOM && section.piece.is_none() && !section.panorama
                && section.main_slices269.is_empty() && section.wardrobe_slices273.is_empty()
                && section.wardrobe_primitives362.len()==91 && section.end-end==1_008_045){
                let mut from=end;let mut skip=0u32;let mut outside=0u32;
                for &(finish,c,h) in &section.wardrobe_primitives362{
                    let out=planes.iter().any(|p|{let n=p.truncate();n.dot(c)+p.w+n.abs().dot(h)< -0.002});
                    if out{skip+=(finish-from) as u32;outside+=1;}
                    from=finish;
                }
                if on{
                    for &(finish,c,h) in &section.wardrobe_primitives362{
                        let out=planes.iter().any(|p|{let n=p.truncate();n.dot(c)+p.w+n.abs().dot(h)< -0.002});
                        if out {
                            if end>start{draws+=regular(start,end);indices+=(end-start) as u32;}
                            start=finish;
                        }
                        end=finish;
                    }
                    debug_assert_eq!(end,section.end);
                }
                let state=((on as u64)<<63)|u64::from(skip);
                static LAST362:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);
                if LAST362.swap(state,std::sync::atomic::Ordering::Relaxed)!=state {
                    eprintln!("WARDPRIM362 main on={on} primitives=91 outside={outside} eligible_indices={skip} removed_indices={}",if on{skip}else{0});
                }
                if on{continue;}
            }
            if let Some(eye)=visible_wings.and_then(|(_,_,eye,_)|eye).filter(|_|!hidden && !section.wardrobe_slices273.is_empty()){
                let near=planes[4].to_array();
                for &(finish,lo,hi) in &section.wardrobe_slices273{
                    if wardrobe_occlusion273::hidden(eye.to_array(),lo.to_array(),hi.to_array(),near){
                        if end>start {draws+=regular(start,end);indices+=(end-start) as u32;}
                        start=finish;
                    }
                    end=finish;
                }
                debug_assert_eq!(end,section.end);
                continue;
            }
            if !hidden && visible_wings.is_some_and(|(_,on,_,_)|on) && !section.main_slices269.is_empty(){
                for &(finish,bb) in &section.main_slices269 {
                    let out=bb.is_some_and(|(c,h)| planes.iter().any(|plane| {
                        let n=plane.truncate();n.dot(c)+plane.w+n.abs().dot(h)< -0.002
                    }));
                    if out{
                        if end>start {draws+=regular(start,end);indices+=(end-start) as u32;}
                        start=finish;
                    }
                    end=finish;
                }
                debug_assert_eq!(end,section.end);
                continue;
            }
            if hidden || section.piece.is_some() {
                if end>start { draws+=regular(start,end);indices+=(end-start) as u32; }
                if let Some(piece)=section.piece.filter(|_| !hidden) {
                    let (first,count)=chess.pieces.batches[piece];
                    if count>0 {
                        if uniform_depth367.is_none(){coverage467::uniform_1_i32(gl,program,uniforms.get(gl,program,"pieceBase").as_ref(),first);}
                        draws+=1;indices+=(section.end-end) as u32*count as u32;issue(end,section.end,(-4,-4),count,program,default_write472);
                    }
                }
                start=section.end;
            }
            end=section.end;
        }
        if end>start { draws+=regular(start,end);indices+=(end-start) as u32; }
        if let Some((slot,n))=south355_usage{
            eligible[slot].0+=1;
            eligible[slot].1+=n;
        }
        if let Some(on)=entry_mode284 {
            use std::sync::atomic::{AtomicU64,Ordering};
            static LAST284:AtomicU64=AtomicU64::new(u64::MAX);
            let actual=indices-removed284;
            let state=(u64::from(on)<<63)|(u64::from(removed284)<<32)|u64::from(actual);
            if LAST284.swap(state,Ordering::Relaxed)!=state {
                eprintln!("ENTRY_CULL284 on={on} removed_triangles={} actual_triangles={} actual_draws={draws}",removed284/3,actual/3);
            }
        }
        if let Some((_,on))=portal350 {
            static LAST350:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);
            let state=((on as u64)<<32)|portal_indices350 as u64;
            if LAST350.swap(state,std::sync::atomic::Ordering::Relaxed)!=state {
                eprintln!("PORTAL350 main on={on} eligible_triangles={} removed_triangles={}",portal_indices350/3,if on {portal_indices350/3}else{0});
            }
        }
        if let Some((_,on))=roof352 {
            static LAST352:[std::sync::atomic::AtomicU64;2]=[const {std::sync::atomic::AtomicU64::new(u64::MAX)};2];
            roof352_witness("main",on,roof_indices352,&LAST352);
        }
        if wc_trace371{
            let (draws371,indices371)=wc_base371.get();
            if normal_wc_trace && draws371>0 && indices371>0 {
                if !NORMAL_WC391_DRAW.swap(true,std::sync::atomic::Ordering::Relaxed){
                    eprintln!("NORMAL_WC391 actual program={program:?} draws={draws371} indices={indices371} ordinary_main=true");
                }
            }
            if wc391_trace && !normal_wc_trace{
                static WC391_DRAW:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                WC391_DRAW.get_or_init(||eprintln!("OVERVIEW_WC391 actual program={program:?} draws={draws371} indices={indices371} ordinary_main=true"));
            }
            let state371=((draws371 as u64)<<32)|u64::from(indices371);
            static LAST_WC371:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);
            if LAST_WC371.swap(state371,std::sync::atomic::Ordering::Relaxed)!=state371{
                eprintln!("WC_TABLE371 actual base program={program:?} draws={draws371} indices={indices371} ordinary_main=true");
            }
        }
        if sampled {self.draw_probe306.borrow_mut().end(gl);}
        if trace373{
            let (d,n,bad)=generic_shot373.get();
            let usage373=kitchen.iter().find(|(_,_,r,_)|r.solid_part==Some(GENERIC_NK373_KEY))
                .map(|(_,_,_,slot)|eligible[*slot]).unwrap_or((0,0));
            let exact=!bad && d>0 && n>0 && usage373==(d,n);
            eprintln!("GENERIC_NK373 shot_end mode={} draws={d} indices={n} usage_draws={} usage_indices={} exact={exact}",generic_nk373_mode(),usage373.0,usage373.1);
        }
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let geometry_469=uniform_depth367_sample::main469_mode()==0||!oracle_scratch462;
        #[cfg(not(all(target_os="windows",feature="room-dev")))]
        let geometry_469=true;
        if geometry_469&&uniform_depth367.is_none() && self.door_mode381.get()==0{
 let phase=if visible_wings.is_some(){0}else{1};
 #[cfg(all(target_os="windows",feature="room-dev"))] let deferred=direct563::defer_geometry(phase,draws,indices-removed284);
 #[cfg(not(all(target_os="windows",feature="room-dev")))] let deferred=false;
 if !deferred{perf::geometry(phase,draws,indices-removed284);}
}
        if let Some(t)=soc361{t.report();}
        eligible
    }

    fn depth445_selected(&self,vp:Mat4,visible:u8,variants:u32,portal350:Option<(Vec3,bool)>,roof352:Option<(Vec3,bool)>)->u32{
        let w=vp.row(3);let planes=[w+vp.row(0),w-vp.row(0),w+vp.row(1),w-vp.row(1),w+vp.row(2),w-vp.row(2)];
        let mut count=0u32;
        for (i,section) in self.sections.iter().enumerate(){
            let Some(&(a,b))=self.extra_depth442.get(i).filter(|r|r.0!=r.1) else{continue;};
            if (overview390_cutaway() && section.roof352_roof) || section.wing&visible==0 || section.variants&variants==0 || section.piece.is_some() || section.panorama ||
                section.bounds.is_some_and(|(centre,extent)|planes.iter().any(|plane|{let n=plane.truncate();n.dot(centre)+plane.w+n.abs().dot(extent)< -0.002})) {continue;}
            if portal350.is_some_and(|(eye,on)|on && portal350_hidden(section,eye,vp)) || roof352.is_some_and(|(eye,on)|on && roof352_hidden(section,eye,vp).is_some()){continue;}
            count+=(b-a) as u32;
        }
        count
    }
    unsafe fn draw_depth(&self,gl:&glow::Context,vp:Mat4,visible:u8,variants:u32,entry_only283:bool,bath_only285:bool,large:bool,portal350:Option<(Vec3,bool)>,roof352:Option<(Vec3,bool)>,extra442:bool)->(u32,u32) {
        let w=vp.row(3);
        let planes=[w+vp.row(0),w-vp.row(0),w+vp.row(1),w-vp.row(1),w+vp.row(2),w-vp.row(2)];
        let (mut draws,mut indices)=(0_u32,0_u32);
        let mut portal_indices350=0_u32;
        let mut roof_indices352=[0_u32;2];
        let mut pending:Option<(i32,i32)>=None;
        for (i,section) in self.sections.iter().enumerate() {
            if overview390_cutaway() && section.roof352_roof{static HIT:std::sync::OnceLock<()>=std::sync::OnceLock::new();HIT.get_or_init(||eprintln!("OVERVIEW390 roof_depth omitted_exact_part72=true"));continue;}
            if section.wing & visible==0 ||
                section.variants & variants==0 || section.piece.is_some() || section.panorama ||
                section.bounds.is_some_and(|(centre,extent)| planes.iter().any(|plane| {
                    let n=plane.truncate();
                    n.dot(centre)+plane.w+n.abs().dot(extent)< -0.002
                }))
            { continue; }
            if !large && entry_only283 && !section.entry_wall283 {continue;}
            let existing=if large || entry_only283 || bath_only285{&[][..]}else{section.depth_ranges.as_slice()};
            let selected=if large {
                let r=if extra442{self.extra_depth442.get(i)}else{self.large_depth.get(i)};
                let Some(r)=r.filter(|r|r.0!=r.1) else{continue;};
                std::slice::from_ref(r)
            }else if bath_only285{&section.bath_ranges285}else{&section.wall_ranges283};
            if portal350.is_some_and(|(eye,_)|portal350_hidden(section,eye,vp)) {
                portal_indices350+=existing.iter().chain(selected).map(|&(a,b)|(b-a) as u32).sum::<u32>();
                if portal350.is_some_and(|(_,on)|on){continue;}
            }
            if let Some(role)=roof352.and_then(|(eye,_)|roof352_hidden(section,eye,vp)) {
                roof_indices352[role]+=existing.iter().chain(selected).map(|&(a,b)|(b-a) as u32).sum::<u32>();
                if roof352.is_some_and(|(_,on)|on){continue;}
            }
            for &(start,end) in existing.iter().chain(selected) {
                if let Some((first,last))=pending {
                    if last==start {
                        pending=Some((first,end));
                        continue;
                    }
                    draws+=1;indices+=(last-first) as u32;gl.draw_elements(glow::TRIANGLES,last-first,glow::UNSIGNED_INT,first*4);
                }
                pending=Some((start,end));
            }
        }
        if let Some((first,last))=pending {
            draws+=1;indices+=(last-first) as u32;gl.draw_elements(glow::TRIANGLES,last-first,glow::UNSIGNED_INT,first*4);
        }
        if let Some((_,on))=portal350 {
            static LAST350:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);
            let state=((on as u64)<<32)|portal_indices350 as u64;
            if LAST350.swap(state,std::sync::atomic::Ordering::Relaxed)!=state {
                eprintln!("PORTAL350 depth on={on} eligible_triangles={} removed_triangles={}",portal_indices350/3,if on {portal_indices350/3}else{0});
            }
        }
        if let Some((_,on))=roof352 {
            static LAST352:[std::sync::atomic::AtomicU64;2]=[const {std::sync::atomic::AtomicU64::new(u64::MAX)};2];
            roof352_witness("depth",on,roof_indices352,&LAST352);
        }
        perf::geometry(2,draws,indices);
        (draws,indices)
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        self.draw_probe306.into_inner().destroy(gl);
        gl.delete_buffer(self.buffer);
        gl.delete_buffer(self.index);
        gl.delete_vertex_array(self.vao);
        gl.delete_vertex_array(self.fallback.0);
        gl.delete_buffer(self.fallback.1);
    }
}

// PRIVATE counterfactual group cost for the actual accepted432 (0,-1) route.
// Different RGB expected. Never install into ordinary play; no geometry changes.
mod component454 {
use super::*;
pub(super) fn mode()->u8{
    static M:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *M.get_or_init(||if cfg!(all(feature="room-dev",target_os="windows")) && super::super::dynamic418::enabled()
        && std::env::var("OPENANI_PERF_DYNAMIC_PHASE440").as_deref()==Ok("1") && bath425_mode()==2 && living435_mode()==0{
        match std::env::var("OPENANI_PERF_COMPONENT454").as_deref(){Ok("off")=>1,Ok("tail")=>2,Ok("material")=>3,_=>0}
    }else{0})
}
pub(super) fn name()->&'static str{match mode(){1=>"off",2=>"tail",3=>"material",_=>"disabled"}}
fn sha(s:&str)->String{use sha2::{Digest,Sha256};format!("{:x}",Sha256::digest(s.as_bytes()))}
fn line(src:&mut String,old:&str,new:&str)->Result<(),String>{if src.matches(old).count()!=1{return Err(format!("unique contribution {old}"));}*src=src.replacen(old,new,1);Ok(())}
fn edit(f:&str)->Result<(String,u32),String>{
    let mut out=f.to_owned();let final_rgb="result=vec4(painted*alpha,alpha);";let snapshot_rgb="result=vec4(stage454*alpha,alpha);";
    if f.matches(final_rgb).count()!=1 || f.contains("stage454"){return Err("unexpected source tail".into());}
    let count=match mode(){
        1=>0,
        // Retain every statement and alpha/discard path. The late RGB consumers
        // are counterfactually replaced by the earlier painted snapshot only.
        2=>{line(&mut out,"vec3 painted=color*fill+reflection*coating*(1.-.72*cavity);","vec3 painted=color*fill+reflection*coating*(1.-.72*cavity); vec3 stage454=painted;")?;
            line(&mut out,final_rgb,snapshot_rgb)?;2},
        // Reset only material RGB at the last pre-lighting anchor, after the
        // original early exits and material branches. Normals, alpha, and
        // all lighting/craft/reflections remain original.
        3=>{let anchor="vec3 fill=mix(vec3(.135,.149,.192),vec3(.204,.238,.323),adaptation);";
            line(&mut out,anchor,"color=vec3(.5); vec3 fill=mix(vec3(.135,.149,.192),vec3(.204,.238,.323),adaptation);")?;1},
        _=>return Err("unknown group".into())};
    if ["discard","gl_FragDepth","gl_SampleMask","imageStore","imageAtomic","atomicCounter"].iter().any(|p|f.matches(p).count()!=out.matches(p).count()){return Err("coverage anchor drift".into());}
    if mode()==2{if out.matches(final_rgb).count()!=0 || out.matches(snapshot_rgb).count()!=1 || out.matches("vec3 stage454=painted;").count()!=1{return Err("snapshot alpha/output drift".into());}}
    else if out.matches(final_rgb).count()!=1{return Err("original alpha/output anchor drift".into());}
    if (count==0)!=(f==out){return Err("group no-op drift".into());}Ok((out,count))
}
// Read-only capability census in the exact live GL context. No shader-binary
// or specialization call is made; WGL pointers are inspected, never invoked.
unsafe fn caps(gl:&glow::Context){
    static ONCE:std::sync::OnceLock<()>=std::sync::OnceLock::new();ONCE.get_or_init(||{
        let v=gl.version();let ext=gl.supported_extensions();let arb=ext.contains("GL_ARB_gl_spirv");let es2=ext.contains("GL_ARB_ES2_compatibility");
        let legal=arb || es2 || v.major>4 || (v.major==4 && v.minor>=1);
        let n=if legal{gl.get_parameter_i32(glow::NUM_SHADER_BINARY_FORMATS)}else{-1};
        let mut formats=Vec::<i32>::new();if n>0 && n<=64{formats.resize(n as usize,0);gl.get_parameter_i32_slice(glow::SHADER_BINARY_FORMATS,&mut formats);}
        #[cfg(target_os="windows")]
        let (shader_binary,specialize_core,specialize_arb,resource_iv,interface_iv)={
            use std::ffi::c_void;#[link(name="opengl32")] unsafe extern "system"{fn wglGetProcAddress(name:*const u8)->*const c_void;}
            let present=|name:&[u8]|{if name.last()!=Some(&0){return false;}let p=wglGetProcAddress(name.as_ptr()) as usize;p>3 && p!=usize::MAX};
            (present(b"glShaderBinary\0"),present(b"glSpecializeShader\0"),present(b"glSpecializeShaderARB\0"),present(b"glGetProgramResourceiv\0"),present(b"glGetProgramInterfaceiv\0"))
        };
        #[cfg(not(target_os="windows"))] let (shader_binary,specialize_core,specialize_arb,resource_iv,interface_iv)=(false,false,false,false,false);
        let query_ext=ext.contains("GL_ARB_program_interface_query");let query_core=v.major>4 || (v.major==4 && v.minor>=3);
        eprintln!("SPIRV455 interface arb_program_interface_query={query_ext} core43={query_core} resource_iv_ptr={resource_iv} interface_iv_ptr={interface_iv} no_query_calls=true");
        eprintln!("SPIRV454 caps mode={} gl_major={} gl_minor={} arb_gl_spirv={arb} arb_es2={es2} formats_query_legal={legal} format_count={n} format_spirv={} shader_binary_ptr={shader_binary} specialize_core_ptr={specialize_core} specialize_arb_ptr={specialize_arb} formats={formats:?} renderer={:?} driver={:?} glsl={:?} no_binary_calls=true",name(),v.major,v.minor,formats.contains(&(glow::SHADER_BINARY_FORMAT_SPIR_V as i32)),gl.get_parameter_string(glow::RENDERER),gl.get_parameter_string(glow::VERSION),gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION));
    });
}
// Export exact final injected stock bytes for offline SPIR-V analysis only.
// Explicit private proof directory, create_new, no runtime compiler change.
fn export455(v:&str,f:&str,vs:&str,fs:&str,key:&str)->Result<(),String>{
    let Some(raw)=std::env::var_os("OPENANI_PERF_EXPORT455")else{return Ok(());};
    if mode()!=1 || vs!="c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30" || fs!="4fb968fda23675d5faa40a558dee1cbc9c65608afb0d71b409b7ce5cc43fc807" || key!="ea9f601d52c0acc02929efcf5c3a9af4402706545f34ae40ffb458b81ec02566"{return Err("export exact OFF source/key pin drift".into());}
    if v.is_empty() || f.is_empty() || v.len()>2_000_000 || f.len()>2_000_000{return Err("export source size".into());}
    use std::{path::PathBuf,io::Write};
    fn clean_dir(p:&std::path::Path)->bool{
        let Ok(m)=std::fs::symlink_metadata(p)else{return false;};if !m.is_dir() || m.file_type().is_symlink(){return false;}
        #[cfg(target_os="windows")] {use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return false;}} true
    }
    let exe=std::env::current_exe().and_then(|p|p.canonicalize()).map_err(|e|e.to_string())?;
    let slot=exe.parent().ok_or("no private preview slot")?;let out=slot.parent().ok_or("no private proof parent")?;let proof=out.parent().ok_or("no proof root")?;
    let want_root=PathBuf::from(r"X:\OfflineQA\Performance280-Lab\Proof").canonicalize().map_err(|e|e.to_string())?;
    let valid_name=out.file_name().and_then(|x|x.to_str()).and_then(|x|x.strip_prefix("StaticPrewarm382-")).is_some_and(|x|x.len()==32 && x.bytes().all(|b|b.is_ascii_hexdigit()));
    if proof!=want_root || slot.file_name().and_then(|x|x.to_str())!=Some("Preview356") || !valid_name || !clean_dir(proof) || !clean_dir(out) || !clean_dir(slot){return Err("unsafe private proof path".into());}
    let dir=PathBuf::from(raw);if !dir.is_absolute() || !clean_dir(&dir){return Err("unsafe explicit export directory".into());}
    let dir=dir.canonicalize().map_err(|e|e.to_string())?;if dir!=out.join("spirv455-export"){return Err("export directory not owned proof child".into());}
    for (name,src) in [("route455-final.vert",v),("route455-final.frag",f)]{
        let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(name)).map_err(|e|e.to_string())?;
        file.write_all(src.as_bytes()).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
    }
    eprintln!("SPIRV455 export part=0 kind=-1 mode=off vs={vs} fs={fs} key={key} vs_bytes={} fs_bytes={} create_new=true no_render_change=true",v.len(),f.len());Ok(())
}


type Row458=(&'static str,i32,u32,i32,i32);
struct Spirv458{route:KitchenMainQa,rows:Vec<Row458>}
thread_local!{
    static SPIRV458:std::cell::RefCell<Option<Spirv458>>=const{std::cell::RefCell::new(None)};
    static SCRATCH458:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
fn scratch_active458()->bool{SCRATCH458.with(|s|s.get())}
static FBO459:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(super) fn set_fbo459(ok:bool){FBO459.store(ok,std::sync::atomic::Ordering::Relaxed);}
pub(super) fn fbo459()->bool{FBO459.load(std::sync::atomic::Ordering::Relaxed)}
#[cfg(all(target_os="windows",feature="room-dev"))]
struct Triplet460{queries:Vec<glow::Query>,leg:usize,seq:usize,draws:u32,indices:u32,created:std::time::Instant}
#[cfg(all(target_os="windows",feature="room-dev"))]
thread_local!{static PENDING460:std::cell::RefCell<Vec<Triplet460>>=const{std::cell::RefCell::new(Vec::new())};}
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) unsafe fn poll460(gl:&glow::Context){
    if std::env::var_os("OPENANI_PERF_SPIRV460_TIMING").is_none(){return;}
    PENDING460.with(|pending|{
        let mut p=pending.borrow_mut();let mut i=0;
        while i<p.len(){
            if p[i].created.elapsed()>std::time::Duration::from_secs(5){
                let t=p.remove(i);for q in t.queries{gl.delete_query(q);}
                eprintln!("SPIRV460 REJECT leg={} seq={} stale_query",t.leg,t.seq);continue;
            }
            if !p[i].queries.iter().all(|&q|gl.get_query_parameter_u32(q,glow::QUERY_RESULT_AVAILABLE)!=0){i+=1;continue;}
            let t=p.remove(i);let mut ns=[0u64;6];
            for (q,v) in t.queries.into_iter().zip(ns.iter_mut()){gl.get_query_parameter_u64_with_offset(q,glow::QUERY_RESULT,v as *mut u64 as usize);gl.delete_query(q);}
            if gl.get_error()!=glow::NO_ERROR||!(ns[0]<=ns[1]&&ns[1]<=ns[2]&&ns[2]<=ns[3]&&ns[3]<=ns[4]&&ns[4]<=ns[5]){eprintln!("SPIRV460 REJECT leg={} seq={} invalid_query_order",t.leg,t.seq);continue;}
            let dt=[(ns[1]-ns[0]) as f64*1e-6,(ns[3]-ns[2]) as f64*1e-6,(ns[5]-ns[4]) as f64*1e-6];
            if dt.iter().any(|&v|v<=0.||v>=500.){eprintln!("SPIRV460 REJECT leg={} seq={} invalid_duration",t.leg,t.seq);continue;}
            let mean=(dt[0]+dt[2])*0.5;
            eprintln!("SPIRV460 timing leg={} seq={} warmup={} stock_a_ms={:.6} spirv_b_ms={:.6} stock_c_ms={:.6} delta_ms={:.6} aa_drift_ms={:.6} draws={} indices={} same_state=true scratch_only=true visual_mismatch_known=true",t.leg,t.seq,t.seq==1,dt[0],dt[1],dt[2],mean-dt[1],(dt[0]-dt[2]).abs(),t.draws,t.indices);
        }
    });
}
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) unsafe fn time460<F>(gl:&glow::Context,stock:&KitchenMainQa,slot:usize,leg:usize,bath_screen2:[f32;2],bed_motion:[f32;4],mut draw:F)
->Option<(Vec<glow::Query>,[(u32,u32);SOLID_COUNT],usize,usize,usize)>
where F:FnMut(&KitchenMainQa,bool)->[(u32,u32);SOLID_COUNT]{
    use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
    static FRAMES:AtomicUsize=AtomicUsize::new(0);static ISSUED:AtomicUsize=AtomicUsize::new(0);
    if std::env::var_os("OPENANI_PERF_SPIRV460_TIMING").is_none()||leg>=3||ISSUED.load(Relaxed)>=6{return None;}
    let frame=FRAMES.fetch_add(1,Relaxed);if frame%8!=0{return None;}
    if PENDING460.with(|p|p.borrow().len())>=2{return None;}
    SPIRV458.with(|state|{
        let state=state.borrow();let Some(c)=state.as_ref()else{return None;};
        if stock.solid_part!=Some((0,-1))||stock.program==c.route.program||stock.kind_mask351!=c.route.kind_mask351||stock.group.is_some()||stock.entry_coverage287.is_some(){eprintln!("SPIRV460 REJECT leg={leg} route identity");return None;}
        let res=(||->Result<_,String>{
            let (elements,samplers)=copy458(gl,stock,c,bath_screen2,bed_motion)?;
            SCRATCH458.with(|x|x.set(true));
            let result=uniform_depth367_sample::triplet460(gl,|arm|if arm==1{draw(&c.route,true)}else{draw(stock,false)});
            SCRATCH458.with(|x|x.set(false));let (q,us)=result?;
            if us.len()!=3||us[0]!=us[1]||us[1]!=us[2]{for query in q{gl.delete_query(query);}return Err("scratch A/B/A usage arrays differ".into());}
            let (d,n)=us[0][slot];if d==0||n==0{for query in q{gl.delete_query(query);}return Ok(None);}
            let seq=ISSUED.fetch_add(1,Relaxed)+1;
            eprintln!("SPIRV460 submitted leg={leg} seq={seq} elements={elements} samplers={samplers} draws={d} indices={n} equal_usage=true no_wait=true");
            Ok(Some((q,us[0],slot,leg,seq)))
        })();
        match res{Ok(v)=>v,Err(e)=>{eprintln!("SPIRV460 REJECT leg={leg} {e}");None}}
    })
}
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) unsafe fn register460(gl:&glow::Context,t:(Vec<glow::Query>,[(u32,u32);SOLID_COUNT],usize,usize,usize),actual:&[(u32,u32);SOLID_COUNT]){
    let (queries,expected,slot,leg,seq)=t;let (draws,indices)=actual[slot];
    if &expected!=actual||draws==0||indices==0{for q in queries{gl.delete_query(q);}eprintln!("SPIRV460 REJECT leg={leg} seq={seq} displayed_stock_usage_mismatch");return;}
    PENDING460.with(|p|p.borrow_mut().push(Triplet460{queries,leg,seq,draws,indices,created:std::time::Instant::now()}));
}

fn retain458(program:glow::Program,rows:Vec<Row458>,kind_mask351:Option<u128>)->Result<(),String>{
    let uniforms=UniformCache::default();
    uniforms.2.set(true);
    {
        let mut vals=uniforms.0.borrow_mut();
        for &(name,loc,_,size,_) in &rows{
            vals.insert(name,Some(glow::NativeUniformLocation(loc as u32)));
            const ALIASES:&[(&str,&str,i32)]=&[
                ("accents","accents[0]",0),
                ("accents","accents[1]",1),
                ("accents","accents[2]",2),
                ("accents","accents[3]",3),
                ("accents","accents[4]",4),
                ("accents","accents[5]",5),
                ("accents","accents[6]",6),
                ("accents","accents[7]",7),
                ("accents","accents[8]",8),
                ("accents","accents[9]",9),
                ("accents","accents[10]",10),
                ("accents","accents[11]",11),
                ("accents","accents[12]",12),
                ("accents","accents[13]",13),
                ("accents","accents[14]",14),
                ("accents","accents[15]",15),
                ("accents","accents[16]",16),
                ("accents","accents[17]",17),
                ("accents","accents[18]",18),
                ("accents","accents[19]",19),
                ("accents","accents[20]",20),
                ("accents","accents[21]",21),
                ("accents","accents[22]",22),
                ("accents","accents[23]",23),
                ("accents","accents[24]",24),
                ("accents","accents[25]",25),
                ("accents","accents[26]",26),
                ("accents","accents[27]",27),
                ("accents","accents[28]",28),
                ("accents","accents[29]",29),
                ("accents","accents[30]",30),
                ("accents","accents[31]",31),
                ("accents","accents[32]",32),
                ("accents","accents[33]",33),
                ("accents","accents[34]",34),
                ("accents","accents[35]",35),
                ("accents","accents[36]",36),
                ("accents","accents[37]",37),
                ("accents","accents[38]",38),
                ("accents","accents[39]",39),
                ("accents","accents[40]",40),
                ("accents","accents[41]",41),
                ("accents","accents[42]",42),
                ("accents","accents[43]",43),
                ("accents","accents[44]",44),
                ("accents","accents[45]",45),
                ("accents","accents[46]",46),
                ("accents","accents[47]",47),
                ("accents","accents[48]",48),
                ("accents","accents[49]",49),
                ("accents","accents[50]",50),
                ("accents","accents[51]",51),
                ("accents","accents[52]",52),
                ("accents","accents[53]",53),
                ("accents","accents[54]",54),
                ("accents","accents[55]",55),
                ("accents","accents[56]",56),
                ("accents","accents[57]",57),
                ("accents","accents[58]",58),
                ("accents","accents[59]",59),
                ("accents","accents[60]",60),
                ("accents","accents[61]",61),
                ("accents","accents[62]",62),
                ("accents","accents[63]",63),
                ("applianceState","applianceState[0]",0),
                ("applianceState","applianceState[1]",1),
                ("applianceState","applianceState[2]",2),
                ("bathKit204","bathKit204[0]",0),
                ("bathKit204","bathKit204[1]",1),
                ("bathKit204","bathKit204[2]",2),
                ("bathKit204","bathKit204[3]",3),
                ("bathKit204","bathKit204[4]",4),
                ("bathKit204","bathKit204[5]",5),
                ("bathKit204","bathKit204[6]",6),
                ("bathToys","bathToys[0]",0),
                ("bathToys","bathToys[1]",1),
                ("bathTrace258","bathTrace258[0]",0),
                ("bathTrace258","bathTrace258[1]",1),
                ("bathTrace258","bathTrace258[2]",2),
                ("bathTrace258","bathTrace258[3]",3),
                ("bathTrace258","bathTrace258[4]",4),
                ("bathTrace258","bathTrace258[5]",5),
                ("bathTrace258","bathTrace258[6]",6),
                ("bathTrace258","bathTrace258[7]",7),
                ("bathTrace258","bathTrace258[8]",8),
                ("bathTrace258","bathTrace258[9]",9),
                ("bathTrace258","bathTrace258[10]",10),
                ("bathTrace258","bathTrace258[11]",11),
                ("bathTraceLife258","bathTraceLife258[0]",0),
                ("bathTraceLife258","bathTraceLife258[1]",1),
                ("bathTraceLife258","bathTraceLife258[2]",2),
                ("bevChill","bevChill[0]",0),
                ("bevChill","bevChill[1]",1),
                ("bevChill","bevChill[2]",2),
                ("bevChill","bevChill[3]",3),
                ("bevSites","bevSites[0]",0),
                ("bevSites","bevSites[1]",1),
                ("bevSites","bevSites[2]",2),
                ("bevSites","bevSites[3]",3),
                ("bevSites","bevSites[4]",4),
                ("bevSites","bevSites[5]",5),
                ("bevSites","bevSites[6]",6),
                ("bevSites","bevSites[7]",7),
                ("bevSites","bevSites[8]",8),
                ("bevSites","bevSites[9]",9),
                ("bevSites","bevSites[10]",10),
                ("bevSites","bevSites[11]",11),
                ("bevSites","bevSites[12]",12),
                ("bevSites","bevSites[13]",13),
                ("bevSites","bevSites[14]",14),
                ("books","books[0]",0),
                ("books","books[1]",1),
                ("chessTargets","chessTargets[0]",0),
                ("chessTargets","chessTargets[1]",1),
                ("chessTargets","chessTargets[2]",2),
                ("chessTargets","chessTargets[3]",3),
                ("chessTargets","chessTargets[4]",4),
                ("chessTargets","chessTargets[5]",5),
                ("chessTargets","chessTargets[6]",6),
                ("chessTargets","chessTargets[7]",7),
                ("deskGlow130","deskGlow130[0]",0),
                ("deskGlow130","deskGlow130[1]",1),
                ("deskGlow130","deskGlow130[2]",2),
                ("deskGlow130","deskGlow130[3]",3),
                ("extraLanding124","extraLanding124[0]",0),
                ("extraLanding124","extraLanding124[1]",1),
                ("extraLanding124","extraLanding124[2]",2),
                ("extraLanding124","extraLanding124[3]",3),
                ("extraLanding124","extraLanding124[4]",4),
                ("extraLanding124","extraLanding124[5]",5),
                ("extraLanding124","extraLanding124[6]",6),
                ("extraLanding124","extraLanding124[7]",7),
                ("extraLanding124","extraLanding124[8]",8),
                ("extraLanding124","extraLanding124[9]",9),
                ("extraLanding124","extraLanding124[10]",10),
                ("extraLanding124","extraLanding124[11]",11),
                ("extraLanding124","extraLanding124[12]",12),
                ("extraLanding124","extraLanding124[13]",13),
                ("extraLanding124","extraLanding124[14]",14),
                ("extraLanding124","extraLanding124[15]",15),
                ("extraLanding124","extraLanding124[16]",16),
                ("extraLanding124","extraLanding124[17]",17),
                ("extraLanding124","extraLanding124[18]",18),
                ("extraLanding124","extraLanding124[19]",19),
                ("extraLanding124","extraLanding124[20]",20),
                ("extraLanding124","extraLanding124[21]",21),
                ("extraLanding124","extraLanding124[22]",22),
                ("extraLanding124","extraLanding124[23]",23),
                ("extraLanding124","extraLanding124[24]",24),
                ("extraLanding124","extraLanding124[25]",25),
                ("extraLanding124","extraLanding124[26]",26),
                ("extraLanding124","extraLanding124[27]",27),
                ("extraLanding124","extraLanding124[28]",28),
                ("extraLanding124","extraLanding124[29]",29),
                ("extraLanding124","extraLanding124[30]",30),
                ("extraLanding124","extraLanding124[31]",31),
                ("extraLanding124","extraLanding124[32]",32),
                ("extraLanding124","extraLanding124[33]",33),
                ("extraLanding124","extraLanding124[34]",34),
                ("extraLanding124","extraLanding124[35]",35),
                ("floors","floors[0]",0),
                ("floors","floors[1]",1),
                ("floors","floors[2]",2),
                ("floors","floors[3]",3),
                ("games","games[0]",0),
                ("games","games[1]",1),
                ("games","games[2]",2),
                ("guestRows","guestRows[0]",0),
                ("guestRows","guestRows[1]",1),
                ("guestRows","guestRows[2]",2),
                ("guestRows","guestRows[3]",3),
                ("guestRows","guestRows[4]",4),
                ("guestRows","guestRows[5]",5),
                ("guestRows","guestRows[6]",6),
                ("guestRows","guestRows[7]",7),
                ("guestRows","guestRows[8]",8),
                ("guestRows","guestRows[9]",9),
                ("guestRows","guestRows[10]",10),
                ("guestRows","guestRows[11]",11),
                ("guestRows","guestRows[12]",12),
                ("guestRows","guestRows[13]",13),
                ("guestRows","guestRows[14]",14),
                ("guestRows","guestRows[15]",15),
                ("guestRows","guestRows[16]",16),
                ("guestRows","guestRows[17]",17),
                ("guestRows","guestRows[18]",18),
                ("guestRows","guestRows[19]",19),
                ("guestRows","guestRows[20]",20),
                ("landing","landing[0]",0),
                ("landing","landing[1]",1),
                ("landing","landing[2]",2),
                ("landing","landing[3]",3),
                ("landing","landing[4]",4),
                ("landing","landing[5]",5),
                ("landing","landing[6]",6),
                ("landing","landing[7]",7),
                ("landing","landing[8]",8),
                ("landing","landing[9]",9),
                ("mealLanding","mealLanding[0]",0),
                ("mealLanding","mealLanding[1]",1),
                ("mealLanding","mealLanding[2]",2),
                ("mealLanding","mealLanding[3]",3),
                ("mealLanding","mealLanding[4]",4),
                ("mealLanding","mealLanding[5]",5),
                ("mealLanding","mealLanding[6]",6),
                ("mealLanding","mealLanding[7]",7),
                ("mealLanding","mealLanding[8]",8),
                ("mealLanding","mealLanding[9]",9),
                ("mealLanding","mealLanding[10]",10),
                ("mealLanding","mealLanding[11]",11),
                ("mealLanding","mealLanding[12]",12),
                ("mealLanding","mealLanding[13]",13),
                ("mealLanding","mealLanding[14]",14),
                ("mealLanding","mealLanding[15]",15),
                ("men","men[0]",0),
                ("men","men[1]",1),
                ("men","men[2]",2),
                ("men","men[3]",3),
                ("men","men[4]",4),
                ("men","men[5]",5),
                ("men","men[6]",6),
                ("men","men[7]",7),
                ("men","men[8]",8),
                ("men","men[9]",9),
                ("men","men[10]",10),
                ("men","men[11]",11),
                ("men","men[12]",12),
                ("men","men[13]",13),
                ("men","men[14]",14),
                ("men","men[15]",15),
                ("men","men[16]",16),
                ("men","men[17]",17),
                ("men","men[18]",18),
                ("men","men[19]",19),
                ("men","men[20]",20),
                ("men","men[21]",21),
                ("men","men[22]",22),
                ("men","men[23]",23),
                ("men","men[24]",24),
                ("men","men[25]",25),
                ("men","men[26]",26),
                ("men","men[27]",27),
                ("men","men[28]",28),
                ("men","men[29]",29),
                ("men","men[30]",30),
                ("men","men[31]",31),
                ("papers","papers[0]",0),
                ("papers","papers[1]",1),
                ("papers","papers[2]",2),
                ("papers","papers[3]",3),
                ("smokeTrail","smokeTrail[0]",0),
                ("smokeTrail","smokeTrail[1]",1),
                ("smokeTrail","smokeTrail[2]",2),
                ("smokeTrail","smokeTrail[3]",3),
                ("smokeTrail","smokeTrail[4]",4),
                ("smokeTrail","smokeTrail[5]",5),
                ("smokeTrail","smokeTrail[6]",6),
                ("smokeTrail","smokeTrail[7]",7),
                ("smokeTrail","smokeTrail[8]",8),
                ("smokeTrail","smokeTrail[9]",9),
                ("smokeTrail","smokeTrail[10]",10),
                ("smokeTrail","smokeTrail[11]",11),
                ("smokeTrail","smokeTrail[12]",12),
                ("sourceFill","sourceFill[0]",0),
                ("sourceFill","sourceFill[1]",1),
                ("sourceFill","sourceFill[2]",2),
                ("splashes","splashes[0]",0),
                ("splashes","splashes[1]",1),
            ];
            for &(base,key,offset) in ALIASES{
                if base==name&&offset<size{vals.insert(key,Some(glow::NativeUniformLocation((loc+offset) as u32)));}
            }
        }
    }
    SPIRV458.with(|slot|{let mut b=slot.borrow_mut();if b.is_some(){return Err("duplicate private SPIRV458 program".into());}
        *b=Some(Spirv458{route:KitchenMainQa{masked351:None,idle353:None,solid_part:Some((0,-1)),group:None,entry_coverage287:None,
            kind_mask351,program,uniforms,on:true},rows});Ok(())})
}
unsafe fn copy458(gl:&glow::Context,stock:&KitchenMainQa,c:&Spirv458,bath_screen2:[f32;2],bed_motion:[f32;4])->Result<(usize,usize),String>{
    let active=gl.get_active_uniforms(stock.program);let mut names=std::collections::HashMap::new();
    for i in 0..active{
        let u=gl.get_active_uniform(stock.program,i).ok_or("stock active uniform missing")?;
        let name=u.name.strip_suffix("[0]").unwrap_or(&u.name).to_owned();
        if names.insert(name,(u.utype,u.size)).is_some(){return Err("stock duplicate active name".into());}
    }
    // Exact driver schema census 458b: original 113, SPIRV 115, zero stock-only
    // or shape differences. Two live pose uniforms are eliminated only by the
    // stock compiler. Restore *the exact same frame values* used by upload_main_qa,
    // not guessed zero or a quality approximation. No other mismatch is accepted.
    if names.len()!=113||c.rows.len()!=115{return Err(format!("stock/SPIRV active count {}/{}",names.len(),c.rows.len()));}
    let mut extra=0;
    for &(name,loc,ty,size,binding) in &c.rows{
        if let Some(shape)=names.get(name){
            if *shape!=(ty,size){return Err(format!("stock/SPIRV active shape {name}: {shape:?} != {ty}/{size}"));}
        }else{
            if !matches!((name,loc,ty,size,binding),("bathScreen2",113,0x8b50,1,-1)|("bedMotion",144,0x8b52,1,-1))
                || gl.get_uniform_location(stock.program,name).is_some(){return Err(format!("unapproved SPIRV-only uniform {name}"));}
            extra+=1;
        }
    }
    if extra!=2||names.contains_key("bathScreen2")||names.contains_key("bedMotion")
        || !bath_screen2.iter().chain(bed_motion.iter()).all(|v|v.is_finite()){return Err("exact extra pose census or nonfinite values".into());}

    if gl.get_error()!=glow::NO_ERROR{return Err("stock active query error".into());}
    let prev=gl.get_parameter_program(glow::CURRENT_PROGRAM);
    let res=(||->Result<(usize,usize),String>{
        gl.use_program(Some(c.route.program));let mut samples=0;let mut samplers=0;
        for &(name,loc,ty,size,binding) in &c.rows {
            for i in 0..size{
                let key=if size>1{format!("{name}[{i}]")}else{name.to_owned()};
                let dst=glow::NativeUniformLocation((loc+i) as u32);
                if !names.contains_key(name){
                    let (vals,n)=match name{"bathScreen2"=>(bath_screen2.as_slice(),2usize),"bedMotion"=>(bed_motion.as_slice(),4usize),_=>return Err("unapproved extra value".into())};
                    if i!=0||size!=1{return Err("extra array drift".into());}
                    if n==2{gl.uniform_2_f32_slice(Some(&dst),vals);}else{gl.uniform_4_f32_slice(Some(&dst),vals);}
                    let mut got=[0.0f32;4];gl.get_uniform_f32(c.route.program,&dst,&mut got[..n]);
                    if vals.iter().zip(&got[..n]).any(|(a,b)|a.to_bits()!=b.to_bits())||gl.get_error()!=glow::NO_ERROR{return Err(format!("extra frame value drift {name}"));}
                    eprintln!("SPIRV458C supplied name={name} location={loc} values={vals:?} actual_frame_pose=true stock_location_none=true bitwise_readback=true");samples+=1;continue;
                }
                let src=gl.get_uniform_location(stock.program,&key).ok_or_else(||format!("stock location {key}"))?;

                if ty==0x8b5e||ty==0x1404||ty==0x8b56{
                    let mut val=[0i32];gl.get_uniform_i32(stock.program,&src,&mut val);
                    if ty==0x8b5e{if binding<0||(name!="bathMirrorColor"&&val[0]!=binding)||(name=="bathMirrorColor"&&val[0]!=0&&val[0]!=14){return Err(format!("stock sampler {name} {} != expected {binding}",val[0]));}eprintln!("SPIRV458 sampler leg={} name={name} stock_unit={} copied=true",super::super::dynamic418::leg(),val[0]);samplers+=1;}
                    gl.uniform_1_i32(Some(&dst),val[0]);let mut got=[-999];gl.get_uniform_i32(c.route.program,&dst,&mut got);
                    if got!=val{return Err(format!("integer value drift {key}"));}
                }else{
                    let n=match ty{0x1406=>1,0x8b50=>2,0x8b51=>3,0x8b52=>4,0x8b5c=>16,_=>return Err(format!("unknown type {key}"))};
                    let mut val=[0.0f32;16];gl.get_uniform_f32(stock.program,&src,&mut val[..n]);
                    match n{1=>gl.uniform_1_f32(Some(&dst),val[0]),2=>gl.uniform_2_f32_slice(Some(&dst),&val[..2]),3=>gl.uniform_3_f32_slice(Some(&dst),&val[..3]),
                        4=>gl.uniform_4_f32_slice(Some(&dst),&val[..4]),16=>gl.uniform_matrix_4_f32_slice(Some(&dst),false,&val),_=>unreachable!()}
                    let mut got=[0.0f32;16];gl.get_uniform_f32(c.route.program,&dst,&mut got[..n]);
                    if val[..n].iter().zip(&got[..n]).any(|(a,b)|a.to_bits()!=b.to_bits()){return Err(format!("float value drift {key}"));}
                }
                if gl.get_error()!=glow::NO_ERROR{return Err(format!("copy uniform GL error {key}"));}
                samples+=1;
            }
        }
        Ok((samples,samplers))
    })();
    gl.use_program(prev);if gl.get_error()!=glow::NO_ERROR||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=prev{return Err("copy program restore".into());}res
}
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) unsafe fn proof458<F>(gl:&glow::Context,stock:&KitchenMainQa,slot:usize,leg:usize,bath_screen2:[f32;2],bed_motion:[f32;4],draw:F)
    ->Option<(uniform_depth367_sample::Snap423,[(u32,u32);SOLID_COUNT],usize,usize,&'static std::sync::atomic::AtomicUsize)>
where F:FnOnce(&KitchenMainQa)->Result<(uniform_depth367_sample::Snap423,[(u32,u32);SOLID_COUNT]),String>{
    use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
    static DONE:AtomicUsize=AtomicUsize::new(0);
    if std::env::var_os("OPENANI_PERF_SPIRV458_PROOF").is_none()||leg>=3||DONE.load(Relaxed)&(1<<leg)!=0{return None;}
    SPIRV458.with(|state|{
        let mut state=state.borrow_mut();let Some(c)=state.as_ref()else{return None;};
        if stock.solid_part!=Some((0,-1))||stock.program==c.route.program||stock.kind_mask351!=c.route.kind_mask351||stock.group.is_some()||stock.entry_coverage287.is_some(){
            eprintln!("SPIRV458 PROOF REJECT leg={leg} stock route identity");DONE.fetch_or(1<<leg,Relaxed);if let Some(c)=state.take(){gl.delete_program(c.route.program);}return None;
        }
        let result=(||->Result<_,String>{
            let (samples,samplers)=copy458(gl,stock,c,bath_screen2,bed_motion)?;
            eprintln!("SPIRV458 copied leg={leg} stock={:?} candidate={:?} uniforms={} elements={samples} samplers={samplers} exact=true",stock.program,c.route.program,c.rows.len());
            SCRATCH458.with(|s|s.set(true));let x=draw(&c.route);SCRATCH458.with(|s|s.set(false));let (snap,usage)=x?;
            Ok((snap,usage,samples,samplers))
        })();
        match result{
            Ok((snap,usage,samples,samplers))=>{if usage[slot].0==0||usage[slot].1==0{return None;}
                DONE.fetch_or(1<<leg,Relaxed);if let Some(c)=state.take(){gl.delete_program(c.route.program);}
                eprintln!("SPIRV458 scratch paid leg={leg} slot={slot} draws={} indices={} copied={samples} samplers={samplers} candidate_deleted=true",usage[slot].0,usage[slot].1);
                Some((snap,usage,slot,leg,&DONE))
            },
            Err(e)=>{DONE.fetch_or(1<<leg,Relaxed);if let Some(c)=state.take(){gl.delete_program(c.route.program);}eprintln!("SPIRV458 PROOF REJECT leg={leg} {e}");None}
        }
    })
}
#[cfg(target_os="windows")]
unsafe fn link457(gl:&glow::Context,vs:&str,fs:&str,key:&str,kind_mask351:Option<u128>)->Result<(),String>{
    use std::{ffi::c_void,path::{Path,PathBuf}};
    use sha2::{Digest,Sha256};
    let Some(raw)=std::env::var_os("OPENANI_PERF_SPIRV458_PROOF")else{return Ok(());};
    if mode()!=1 || vs!="c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30" || fs!="4fb968fda23675d5faa40a558dee1cbc9c65608afb0d71b409b7ce5cc43fc807" || key!="ea9f601d52c0acc02929efcf5c3a9af4402706545f34ae40ffb458b81ec02566"{return Err("route source pin".into());}
    fn clean(p:&Path,dir:bool)->bool{use std::os::windows::fs::MetadataExt;let Ok(m)=std::fs::symlink_metadata(p)else{return false;};m.is_dir()==dir && (dir||m.is_file()) && !m.file_type().is_symlink() && m.file_attributes()&0x400==0}
    let exe=std::env::current_exe().and_then(|p|p.canonicalize()).map_err(|e|e.to_string())?;
    let slot=exe.parent().ok_or("no slot")?;let proof=slot.parent().ok_or("no proof")?;let root=proof.parent().ok_or("no root")?;
    let want_root=PathBuf::from(r"X:\OfflineQA\Performance280-Lab\Proof").canonicalize().map_err(|e|e.to_string())?;
    let valid_name=proof.file_name().and_then(|x|x.to_str()).and_then(|x|x.strip_prefix("StaticPrewarm382-")).is_some_and(|x|x.len()==32 && x.bytes().all(|b|b.is_ascii_hexdigit()));
    if root!=want_root || !valid_name || slot.file_name().and_then(|x|x.to_str())!=Some("Preview356") || ![root,proof,slot].iter().all(|p|clean(p,true)){return Err("private context path".into());}
    let dir=PathBuf::from(raw);if !dir.is_absolute()||!clean(&dir,true){return Err("private data dir".into());}
    let dir=dir.canonicalize().map_err(|e|e.to_string())?;if dir!=proof.join("spirv457-input"){return Err("private data path".into());}
    let read=|n:&str,size:usize,pin:&str|->Result<Vec<u8>,String>{let p=dir.join(n);if !clean(&p,false){return Err(format!("unsafe {n}"));}let b=std::fs::read(p).map_err(|e|e.to_string())?;if b.len()!=size||format!("{:x}",Sha256::digest(&b))!=pin{return Err(format!("bytes {n}"));}Ok(b)};
    let vertex=read("mapped456.vert.spv",488512,"0e3699b4e7e304f589467a8c6b26b0860d1d329bd5bdffa307dc3e14d5e1a4e8")?;
    let fragment=read("mapped456.frag.spv",794148,"d01e979a1edcab7f3602725a2da15d859b3d5e8607d115202cb08e16906de2ce")?;
    let _map=read("map456.json",104247,"665f18787a4193fe0b4a2b9b86742925de270aaaf7bff867b1a3104a7de80195")?;
    if [vertex.as_slice(),fragment.as_slice()].iter().any(|b|b.get(..8)!=Some(&[3,2,35,7,0,0,1,0][..])){return Err("SPIRV1.0 header".into());}
    let ext=gl.supported_extensions();let v=gl.version();if !ext.contains("GL_ARB_gl_spirv") || !(ext.contains("GL_ARB_program_interface_query") || v.major>4 || (v.major==4 && v.minor>=3)){return Err("live extensions".into());}
    if gl.get_error()!=glow::NO_ERROR{return Err("pre-existing GL error".into());}
    let n=gl.get_parameter_i32(glow::NUM_SHADER_BINARY_FORMATS);if !(1..=64).contains(&n){return Err("format count".into());}
    let mut formats=vec![0;n as usize];gl.get_parameter_i32_slice(glow::SHADER_BINARY_FORMATS,&mut formats);if !formats.contains(&0x9551)||gl.get_error()!=glow::NO_ERROR{return Err("format SPIRV".into());}
    #[link(name="opengl32")] unsafe extern "system"{fn wglGetProcAddress(name:*const u8)->*const c_void;}
    let proc=|name:&[u8]|->Result<*const c_void,String>{let p=wglGetProcAddress(name.as_ptr());if p as usize<=3||p as usize==usize::MAX{return Err(format!("missing WGL {}",String::from_utf8_lossy(name)));}Ok(p)};
    let binary:unsafe extern "system" fn(i32,*const u32,u32,*const c_void,i32)=std::mem::transmute(proc(b"glShaderBinary\0")?);
    let specialize:unsafe extern "system" fn(u32,*const u8,u32,*const u32,*const u32)=std::mem::transmute(proc(b"glSpecializeShaderARB\0").or_else(|_|proc(b"glSpecializeShader\0"))?);
    let getiv:unsafe extern "system" fn(u32,u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetProgramInterfaceiv\0")?);
    let getresource:unsafe extern "system" fn(u32,u32,u32,i32,*const u32,i32,*mut i32,*mut i32)=std::mem::transmute(proc(b"glGetProgramResourceiv\0")?);
    let getshader:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetShaderiv\0")?);
    let prior=gl.get_parameter_program(glow::CURRENT_PROGRAM);let program=gl.create_program().map_err(|e|e.to_string())?;let mut shaders=Vec::new();
    eprintln!("SPIRV457 begin part=0 kind=-1 private_link_only=true");
    let result=(||->Result<Vec<Row458>,String>{
        for (stage,bytes) in [(glow::VERTEX_SHADER,&vertex),(glow::FRAGMENT_SHADER,&fragment)]{
            let shader=gl.create_shader(stage).map_err(|e|e.to_string())?;shaders.push(shader);let id=shader.0.get();
            // Driver receives naturally aligned host words, never an unaligned u8 slice.
            let words:Vec<u32>=bytes.chunks_exact(4).map(|c|u32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect();
            binary(1,&id,0x9551,words.as_ptr().cast(),bytes.len() as i32);
            if gl.get_error()!=glow::NO_ERROR{return Err(format!("shader binary {stage}"));}
            let mut is_spirv=0;getshader(id,0x9552,&mut is_spirv);if is_spirv!=1||gl.get_error()!=glow::NO_ERROR{return Err(format!("shader binary flag {stage}"));}
            specialize(id,b"main\0".as_ptr(),0,std::ptr::null(),std::ptr::null());
            if gl.get_error()!=glow::NO_ERROR||!gl.get_shader_compile_status(shader){return Err(format!("specialize {stage}: {}",gl.get_shader_info_log(shader)));}
            gl.attach_shader(program,shader);
            if gl.get_error()!=glow::NO_ERROR{return Err(format!("attach {stage}"));}
            eprintln!("SPIRV457 stage type={stage} bytes={} spirv=true specialized=true",bytes.len());
        }
        gl.link_program(program);
        if gl.get_error()!=glow::NO_ERROR||!gl.get_program_link_status(program){return Err(format!("link {}",gl.get_program_info_log(program)));}
        let id=program.0.get();let mut active=-1;getiv(id,0x92e1,0x92f5,&mut active);
        if !(1..=216).contains(&active)||gl.get_error()!=glow::NO_ERROR{return Err(format!("GL_UNIFORM count {active}"));}
        // Table generated exactly from pinned offline map. (name, numeric location, GL type, declared array length, sampler unit/-1)
        const EXPECTED:&[(&str,i32,u32,i32,i32)]=&[
            ("accents",0,0x8b52,64,-1),
            ("activeScreen",64,0x8b50,1,-1),
            ("actorDepth",65,0x8b5e,1,9),
            ("actorPresent",66,0x8b56,1,-1),
            ("actorView",67,0x8b5c,1,-1),
            ("applianceState",68,0x8b52,3,-1),
            ("applianceTransfer",71,0x8b5c,1,-1),
            ("ashtray",72,0x8b5c,1,-1),
            ("atlas",73,0x8b5e,1,0),
            ("baking",74,0x8b52,1,-1),
            ("barFlavor",75,0x8b52,1,-1),
            ("barInk",76,0x8b52,1,-1),
            ("barMix",77,0x8b52,1,-1),
            ("barMove",78,0x8b52,1,-1),
            ("barStreamInk",79,0x8b51,1,-1),
            ("basinTail49",80,0x1406,1,-1),
            ("bathAccess192",81,0x8b52,1,-1),
            ("bathAdditive258",82,0x8b52,1,-1),
            ("bathAir203",83,0x8b52,1,-1),
            ("bathAux192",84,0x8b50,1,-1),
            ("bathBridge203",85,0x1406,1,-1),
            ("bathDaily203",86,0x8b52,1,-1),
            ("bathDoseSea258",87,0x8b5c,1,-1),
            ("bathDoseYuzu258",88,0x8b5c,1,-1),
            ("bathFoamHand258",89,0x8b52,1,-1),
            ("bathGlass258",90,0x8b52,1,-1),
            ("bathHands258",91,0x8b52,1,-1),
            ("bathHit258",92,0x8b52,1,-1),
            ("bathKit204",93,0x8b5c,7,-1),
            ("bathKitState204",100,0x8b52,1,-1),
            ("bathLargeRect2",101,0x8b52,1,-1),
            ("bathLiner204",102,0x8b52,1,-1),
            ("bathMakeup205",103,0x1406,1,-1),
            ("bathMiniPlane205",104,0x8b52,1,-1),
            ("bathMirrorColor",105,0x8b5e,1,14),
            ("bathMirrorMode",106,0x1404,1,-1),
            ("bathMirrorTrust49",107,0x8b50,1,-1),
            ("bathMirrorUse2",108,0x1404,1,-1),
            ("bathMirrorVp",109,0x8b5c,1,-1),
            ("bathMixer203",110,0x8b52,1,-1),
            ("bathPlug258",111,0x1406,1,-1),
            ("bathPrivacy203",112,0x1406,1,-1),
            ("bathScreen2",113,0x8b50,1,-1),
            ("bathService229",114,0x1406,1,-1),
            ("bathServiceTowel204",115,0x8b5c,1,-1),
            ("bathSmallRect2",116,0x8b52,1,-1),
            ("bathSmallVp2",117,0x8b5c,1,-1),
            ("bathSoap241",118,0x8b52,1,-1),
            ("bathTextiles2",119,0x1404,1,-1),
            ("bathToys",120,0x8b5c,2,-1),
            ("bathTrace258",122,0x8b52,12,-1),
            ("bathTraceLife258",134,0x8b52,3,-1),
            ("bathTraceLive258",137,0x8b52,1,-1),
            ("bathTube205",138,0x8b52,1,-1),
            ("bathWarmer222",139,0x8b52,1,-1),
            ("bathWater49",140,0x8b52,1,-1),
            ("bathWet204",141,0x8b51,1,-1),
            ("bathWipeA203",142,0x8b52,1,-1),
            ("bathWipeB203",143,0x8b52,1,-1),
            ("bedMotion",144,0x8b52,1,-1),
            ("bedStyle",145,0x1404,1,-1),
            ("bedroomRugArt",146,0x8b5e,1,10),
            ("bedsideLevel115",147,0x1406,1,-1),
            ("bevChill",148,0x8b52,4,-1),
            ("bevMatrix",152,0x8b5c,1,-1),
            ("bevSites",153,0x8b52,15,-1),
            ("bevState",168,0x8b52,1,-1),
            ("body",169,0x8b5c,1,-1),
            ("books",170,0x8b5c,2,-1),
            ("brewHandsOnly109",172,0x8b56,1,-1),
            ("buttons",173,0x8b52,1,-1),
            ("cardRadius",174,0x1406,1,-1),
            ("cardViewport",175,0x8b52,1,-1),
            ("carried",176,0x8b50,1,-1),
            ("chessBoard",177,0x8b5c,1,-1),
            ("chessCheck",178,0x1404,1,-1),
            ("chessLid",179,0x8b5c,1,-1),
            ("chessMarks",180,0x8b52,1,-1),
            ("chessTargets",181,0x1404,8,-1),
            ("cigarette",189,0x8b5c,1,-1),
            ("coldFog",190,0x8b50,1,-1),
            ("computer",191,0x8b52,1,-1),
            ("contact",192,0x8b52,1,-1),
            ("contactStrength158",193,0x1406,1,-1),
            ("cookFlow91",194,0x8b52,1,-1),
            ("cookFx98",195,0x8b56,1,-1),
            ("cup",196,0x8b5c,1,-1),
            ("curtainDynamics",197,0x8b52,1,-1),
            ("deskDisplay140",198,0x8b52,1,-1),
            ("deskGlow130",199,0x8b52,4,-1),
            ("deskLamp",203,0x8b5c,1,-1),
            ("deskRig141",204,0x8b52,1,-1),
            ("deskStyle",205,0x1404,1,-1),
            ("dining",206,0x8b52,1,-1),
            ("displayA",207,0x8b5e,1,4),
            ("displayB",208,0x8b5e,1,5),
            ("drawers",209,0x8b52,1,-1),
            ("drinkLabels",210,0x8b5e,1,11),
            ("drinks",211,0x8b52,1,-1),
            ("editBounds",212,0x8b52,1,-1),
            ("editions",213,0x8b5e,1,2),
            ("exactLiquidId127",214,0x1404,1,-1),
            ("exactLiquidPlane127",215,0x8b52,1,-1),
            ("extraLanding124",216,0x8b52,36,-1),
            ("extraLandingCount124",252,0x1404,1,-1),
            ("eye",253,0x8b51,1,-1),
            ("finishes",254,0x8b5e,1,1),
            ("floors",255,0x8b52,4,-1),
            ("food107Atlas",259,0x8b5e,1,12),
            ("foodDrawers",260,0x8b52,1,-1),
            ("foodLidPivot",261,0x8b51,1,-1),
            ("foodState",262,0x8b52,1,-1),
            ("foodTransform",263,0x8b5c,1,-1),
            ("foodUnpack",264,0x8b52,1,-1),
            ("footA",265,0x8b52,1,-1),
            ("footB",266,0x8b52,1,-1),
            ("freeContact",267,0x8b52,1,-1),
            ("fridgeDoors",268,0x8b50,1,-1),
            ("fridgeNoteMask",269,0x1404,1,-1),
            ("fronts",270,0x8b52,1,-1),
            ("fryState",271,0x8b52,1,-1),
            ("games",272,0x8b5c,3,-1),
            ("guestRows",275,0x8b52,21,-1),
            ("hallCurtain",296,0x1406,1,-1),
            ("hallCurtainLag",297,0x1406,1,-1),
            ("hallView",298,0x8b5c,1,-1),
            ("hand",299,0x8b5c,1,-1),
            ("handset205",300,0x8b5c,1,-1),
            ("heldPour120",301,0x8b52,1,-1),
            ("heldSource120",302,0x8b5c,1,-1),
            ("home",303,0x8b52,1,-1),
            ("hoodLamp100",304,0x1406,1,-1),
            ("indirectMode",305,0x1404,1,-1),
            ("joints",306,0x8b52,1,-1),
            ("kitchenAtlas",307,0x8b5e,1,3),
            ("kitchenBowlVapor",308,0x8b52,1,-1),
            ("kitchenCabinetDoors",309,0x8b52,1,-1),
            ("kitchenCabinetEnd",310,0x1406,1,-1),
            ("kitchenCook",311,0x8b52,1,-1),
            ("kitchenDishVapor",312,0x8b52,1,-1),
            ("kitchenTray",313,0x8b5c,1,-1),
            ("kitchenVapor",314,0x8b52,1,-1),
            ("lampArm",315,0x8b5c,1,-1),
            ("landing",316,0x8b52,10,-1),
            ("lighter",326,0x8b5c,1,-1),
            ("lights",327,0x8b52,1,-1),
            ("liquid",328,0x8b52,1,-1),
            ("livingDepthOnly",329,0x1404,1,-1),
            ("lounge",330,0x8b52,1,-1),
            ("mealLanding",331,0x8b52,16,-1),
            ("men",347,0x8b52,32,-1),
            ("microwaveHasDish",379,0x1406,1,-1),
            ("microwaveState",380,0x8b52,1,-1),
            ("mixes",381,0x8b52,1,-1),
            ("occluders",382,0x8b5e,1,8),
            ("opponent",383,0x8b52,1,-1),
            ("osScreen",384,0x8b50,1,-1),
            ("overhead",385,0x8b50,1,-1),
            ("packBox",386,0x8b5c,1,-1),
            ("packFold",387,0x1406,1,-1),
            ("pantry",388,0x8b52,1,-1),
            ("papers",389,0x8b52,4,-1),
            ("pendantView",393,0x8b5c,1,-1),
            ("phoneLift154",394,0x1406,1,-1),
            ("phoneModel",395,0x8b5c,1,-1),
            ("phoneScreen",396,0x8b5e,1,7),
            ("phoneState",397,0x8b52,1,-1),
            ("pieceBase",398,0x1404,1,-1),
            ("pot",399,0x8b5c,1,-1),
            ("prep101",400,0x8b50,1,-1),
            ("prepState",401,0x8b52,1,-1),
            ("props",402,0x8b52,1,-1),
            ("remoteModel",403,0x8b5c,1,-1),
            ("resident",404,0x8b52,1,-1),
            ("roomSash",405,0x1406,1,-1),
            ("roomStrip",406,0x8b52,1,-1),
            ("roomTime",407,0x1406,1,-1),
            ("rugArtReady",408,0x8b56,1,-1),
            ("rumpled152",409,0x1406,1,-1),
            ("seated",410,0x8b52,1,-1),
            ("serving",411,0x8b52,1,-1),
            ("shadowMask",412,0x8b52,1,-1),
            ("shadowPass",413,0x1404,1,-1),
            ("showerFlow",414,0x1406,1,-1),
            ("skyAmount",415,0x1406,1,-1),
            ("smokeTrail",416,0x8b52,13,-1),
            ("smoking",429,0x8b52,1,-1),
            ("soleLengths",430,0x8b50,1,-1),
            ("sourceFill",431,0x8b52,3,-1),
            ("southStage",434,0x8b56,1,-1),
            ("splashes",435,0x8b52,2,-1),
            ("sunView",437,0x8b5c,1,-1),
            ("support",438,0x8b5c,1,-1),
            ("surfaceTilt",439,0x8b52,1,-1),
            ("taskView",440,0x8b5c,1,-1),
            ("teaCargo108",441,0x8b52,1,-1),
            ("teaPacket108",442,0x8b52,1,-1),
            ("teaPrep108",443,0x8b52,1,-1),
            ("teaSip",444,0x8b52,1,-1),
            ("teaState",445,0x8b52,1,-1),
            ("television",446,0x8b5e,1,6),
            ("throwMotion",447,0x8b52,1,-1),
            ("toilet202",448,0x8b52,1,-1),
            ("toiletFlow258",449,0x8b51,1,-1),
            ("toiletPress202",450,0x8b50,1,-1),
            ("towelLaundry225",451,0x8b52,1,-1),
            ("tubFilling",452,0x8b56,1,-1),
            ("tvBgra",453,0x8b56,1,-1),
            ("tvOn",454,0x8b56,1,-1),
            ("utensil115",455,0x8b5c,1,-1),
            ("vp",456,0x8b5c,1,-1),
            ("wardrobeMotion",457,0x8b52,1,-1),
            ("water",458,0x8b52,1,-1),
            ("weatherRain",459,0x1406,1,-1),
            ("windowSlope",460,0x8b50,1,-1),
            ("zones",461,0x8b52,1,-1),
        ];
        let props=[0x930e,0x92fa,0x92fb,0x92fd];let mut used=std::collections::BTreeSet::new();let mut rows=Vec::new();
        for index in 0..active as u32{
            let mut got=[-999;4];let mut written=0;getresource(id,0x92e1,index,4,props.as_ptr(),4,&mut written,got.as_mut_ptr());
            if written!=4||gl.get_error()!=glow::NO_ERROR{return Err(format!("GL_UNIFORM query index={index} written={written}"));}
            let [loc,ty,size,block]=got;
            let Some(&(name,_,want_ty,len,binding))=EXPECTED.iter().find(|r|r.1==loc)else{return Err(format!("unknown active location {loc} type={ty} size={size} block={block}"));};
            if block!=-1||ty as u32!=want_ty||size<1||size>len||!used.insert(loc){return Err(format!("active uniform {name} loc={loc} type={ty} size={size}/{len} block={block}"));}
            rows.push((name,loc,want_ty,size,binding));
            eprintln!("SPIRV457 uniform name={name} location={loc} type={ty} active_size={size} declared_size={len} block={block} binding={binding}");
        }
        gl.use_program(Some(program));if gl.get_error()!=glow::NO_ERROR{return Err("candidate use".into());}
        let mut sampled=0;let mut samplers=0;
        for &(name,loc,ty,size,binding) in &rows {
            let count=if size>1{2}else{1};
            for i in 0..count{
                let l=glow::NativeUniformLocation((loc+if i==0{0}else{size-1}) as u32);
                if ty==0x8b5e||ty==0x1404||ty==0x8b56{
                    let mut got=[-999];let want=if binding>=0{binding}else{1};
                    if binding>=0{gl.get_uniform_i32(program,&l,&mut got);if got[0]!=binding{return Err(format!("initial sampler {name} {} expected {binding}",got[0]));}samplers+=1;}
                    gl.uniform_1_i32(Some(&l),want);gl.get_uniform_i32(program,&l,&mut got);if got[0]!=want{return Err(format!("integer readback {name}"));}
                }else{
                    let data=[0.25,0.5,0.75,1.0,1.25,1.5,1.75,2.0,2.25,2.5,2.75,3.0,3.25,3.5,3.75,4.0];
                    let n=match ty{0x1406=>{gl.uniform_1_f32(Some(&l),data[0]);1},0x8b50=>{gl.uniform_2_f32_slice(Some(&l),&data[..2]);2},0x8b51=>{gl.uniform_3_f32_slice(Some(&l),&data[..3]);3},0x8b52=>{gl.uniform_4_f32_slice(Some(&l),&data[..4]);4},0x8b5c=>{gl.uniform_matrix_4_f32_slice(Some(&l),false,&data);16},_=>return Err(format!("unhandled type {name} {ty}"))};
                    let mut got=[0.0f32;16];gl.get_uniform_f32(program,&l,&mut got[..n]);if got[..n]!=data[..n]{return Err(format!("float readback {name}"));}
                }
                if gl.get_error()!=glow::NO_ERROR{return Err(format!("uniform upload/read error {name}"));}sampled+=1;
            }
        }
        eprintln!("SPIRV457 numeric_interface active={active} mapped={} sampled={sampled} samplers={samplers} source_pinned=true",rows.len());Ok(rows)
    })();
    gl.use_program(prior);for shader in shaders{gl.delete_shader(shader);}
    if gl.get_error()!=glow::NO_ERROR||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=prior{gl.delete_program(program);return Err("restore GL state".into());}
    let rows=match result{Ok(rows)=>rows,Err(e)=>{gl.delete_program(program);return Err(e);}};
    if let Err(e)=retain458(program,rows,kind_mask351){gl.delete_program(program);return Err(e);}
    eprintln!("SPIRV458 LINK PASS linked=true stage_count=2 interface=true uniforms_readback=true candidate_private=true prior_restored=true draw_calls=0 cache_writes=0 stock_untouched=true");Ok(())
}
#[cfg(not(target_os="windows"))]
unsafe fn link457(_gl:&glow::Context,_vs:&str,_fs:&str,_key:&str,_kind_mask351:Option<u128>)->Result<(),String>{if std::env::var_os("OPENANI_PERF_SPIRV458_PROOF").is_some(){Err("Windows GL only".into())}else{Ok(())}}
pub(super) unsafe fn prepare(gl:&glow::Context,job:&mut ParallelJob354){
    if mode()==0 || (job.part,job.kind)!=(0,-1){return;}
    caps(gl);
    let res=(||->Result<(),String>{
        let [(vk,v),(fk,f)]=job.stages.as_mut_slice() else{return Err("stage count".into());};
        if *vk!=glow::VERTEX_SHADER || *fk!=glow::FRAGMENT_SHADER{return Err("stage types".into());}
        let vs=sha(v);let fs=sha(f);let old_key=cache_key358(gl,v,f).ok_or("no exact native cache key")?;let old=program_cache335::digest391(&old_key);
        export455(v,f,&vs,&fs,&old)?;
        if let Err(e)=link457(gl,&vs,&fs,&old,job.kind_mask351){eprintln!("SPIRV457 REJECT reason={e} stock_route_unchanged=true");}
        if mode()!=1{for (env,actual) in [("OPENANI_PERF_COMP454_BASE_VS",&vs),("OPENANI_PERF_COMP454_BASE_FS",&fs),("OPENANI_PERF_COMP454_BASE_KEY",&old)]{
            let expected=std::env::var(env).map_err(|_|format!("missing control {env}"))?;if expected.len()!=64 || !expected.eq_ignore_ascii_case(actual){return Err(format!("control source/key drift {env}"));}
        }}
        let(new,count)=edit(f)?;let new_sha=sha(&new);let new_key=cache_key358(gl,v,&new).ok_or("no candidate cache key")?;let key=program_cache335::digest391(&new_key);
        if (mode()==1)!=(key==old){return Err("candidate cache key not isolated".into());}
        eprintln!("COMP454 source mode={} part=0 kind=-1 base_vs={vs} base_fs={fs} base_key={old} final_fs={new_sha} candidate_key={key} edits={count} private_only=true",name());
        *f=new;Ok(())
    })();if let Err(e)=res{eprintln!("COMP454 REJECT preparation mode={} reason={e}",name());}
}
pub(super) fn program(job:&ParallelJob354,p:glow::Program,hit:bool){if mode()!=0&&(job.part,job.kind)==(0,-1){
    let key=job.cache358.as_ref().map(program_cache335::digest391).unwrap_or_default();eprintln!("COMP454 program mode={} part=0 kind=-1 program={p:?} cache_hit={hit} cache_key={key}",name());
}}
pub(super) unsafe fn first_draw(gl:&glow::Context,p:glow::Program,key:(i32,i32)){
    #[cfg(all(target_os="windows",feature="room-dev"))]
    if super::uniform_depth367_sample::oracle462_active()&&!super::uniform_depth367_sample::main469_present_color(){return;}
    if scratch_active458() || mode()==0 || key!=(0,-1){return;}let leg=super::super::dynamic418::leg();if leg>=3{return;}
    static DONE:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
    if DONE.fetch_or(1usize<<leg,std::sync::atomic::Ordering::Relaxed)&(1usize<<leg)==0{let same=gl.get_parameter_program(glow::CURRENT_PROGRAM)==Some(p);eprintln!("COMP454 draw mode={} leg={leg} part=0 kind=-1 program={p:?} current_ok={same}",name());}
}
pub(super) fn paid(routes:&[KitchenMainQa],usage:&[(u32,u32);SOLID_COUNT]){
    if mode()==0{return;}let leg=super::super::dynamic418::leg();if leg>=3{return;}
    let (d,n)=routes.iter().position(|q|q.solid_part==Some((0,-1))).and_then(|i|usage.get(i).copied()).unwrap_or((0,0));
    static TOTAL:std::sync::Mutex<[(u32,u64,u64);3]>=std::sync::Mutex::new([(0,0,0);3]);let mut a=TOTAL.lock().unwrap();let x=&mut a[leg];x.0+=1;x.1+=d as u64;x.2+=n as u64;
    if x.0==1 || x.0%60==0 || (n>0 && x.2==n as u64){eprintln!("COMP454 paid mode={} leg={leg} frames={} draws={} indices={} current_draws={d} current_indices={n}",name(),x.0,x.1,x.2);}
}
}
struct ParallelJob354 {
    part:i32, kind:i32, safe328:bool, kind_mask351:Option<u128>,
    started:std::time::Instant, stages:Vec<(u32,String)>, cache358:Option<program_cache335::Key>,
}
struct ParallelPending354 {
    job:ParallelJob354, program:Option<glow::Program>,
    shaders:Vec<glow::Shader>, error:Option<String>,
}
#[derive(Default)]
struct Async357{
    todo:std::collections::VecDeque<ParallelJob354>,
    pending:Option<(ParallelPending354,bool,std::time::Instant)>,
    done:Vec<KitchenMainQa>,failed:usize,planned:usize,old_hint:Option<u32>,
}
thread_local! {
    static FRAME_TAIL_CONTEXT360:std::cell::Cell<u32>=const {std::cell::Cell::new(0)};
}
static FRAME_TAIL_COUNT360:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
static FRAME_TAIL_LAST360:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
static FRAME_TAIL_APP_COUNT360:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
fn frame_tail360_on()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||startup_observe358() && std::env::var("OPENANI_PERF_FRAME_TAIL360").as_deref()==Ok("1"))
}
pub(crate) struct FrameTailSpan360{frame:u32,op:&'static str,start:std::time::Instant}
impl FrameTailSpan360{
    fn new(frame:u32,op:&'static str)->Self{
        eprintln!("FRAME_TAIL360 begin frame={frame} op={op}");
        Self{frame,op,start:std::time::Instant::now()}
    }
}
impl Drop for FrameTailSpan360{
    fn drop(&mut self){eprintln!("FRAME_TAIL360 end frame={} op={} wall_ms={:.3}",self.frame,self.op,self.start.elapsed().as_secs_f64()*1000.);}
}
struct FrameTailScope360{span:Option<FrameTailSpan360>}
impl Drop for FrameTailScope360{
    fn drop(&mut self){
        drop(self.span.take());
        FRAME_TAIL_CONTEXT360.with(|v|v.set(0));
    }
}
fn frame_tail_begin360(eligible:bool)->Option<FrameTailScope360>{
    use std::sync::atomic::Ordering::Relaxed;
    if !eligible || !frame_tail360_on(){return None;}
    if FRAME_TAIL_COUNT360.load(Relaxed)>=6{return None;}
    let frame=FRAME_TAIL_COUNT360.fetch_add(1,Relaxed)+1;
    if frame>6{return None;}
    FRAME_TAIL_CONTEXT360.with(|v|v.set(frame));
    FRAME_TAIL_LAST360.store(frame,Relaxed);
    Some(FrameTailScope360{span:Some(FrameTailSpan360::new(frame,"room_paint_callback"))})
}
fn frame_tail_span360(op:&'static str)->Option<FrameTailSpan360>{
    if !frame_tail360_on(){return None;}
    FRAME_TAIL_CONTEXT360.with(|v|match v.get(){0=>None,frame=>Some(FrameTailSpan360::new(frame,op))})
}
pub(crate) fn frame_tail_app_update360()->Option<FrameTailSpan360>{
    use std::sync::atomic::Ordering::Relaxed;
    if !frame_tail360_on(){return None;}
    let frame=FRAME_TAIL_LAST360.load(Relaxed);
    if frame==0 || FRAME_TAIL_APP_COUNT360.load(Relaxed)>=8{return None;}
    FRAME_TAIL_APP_COUNT360.fetch_add(1,Relaxed);
    Some(FrameTailSpan360::new(frame,"next_app_update_not_swap"))
}
fn startup_observe358()->bool{
    #[cfg(feature="room-dev")]
    {
        static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        return *ON.get_or_init(||super::reload::Watcher::startup356_enabled()
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            && std::env::args_os().any(|a|a=="--game-room")
            && std::env::current_exe().ok().is_some_and(|exe|exe.parent()
                .and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356")));
    }
    #[cfg(not(feature="room-dev"))]
    false
}
fn requested357()->bool{
    cfg!(all(feature="room-dev",target_os="windows"))
        && candidate329_on() && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::var("OPENANI_PERF_STARTUP356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_ASYNC_SPECIALISTS357").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && (std::env::var_os("OPENANI_PERF_PREVIEW_CACHE356").is_none() || async_cache358_on())
        && std::env::args_os().any(|a|a=="--game-room")
        && std::env::current_exe().ok().is_some_and(|exe|
            exe.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356"))
}
fn async_cache358_on()->bool{
    cfg!(all(feature="room-dev",target_os="windows"))
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var("OPENANI_PERF_ASYNC_CACHE358").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_PERF_PREVIEW_CACHE356").is_some()
}
const STREAM362_TAG:&str="\n// OPENANI_GATHER_STREAM362=";
fn stream362_fragment(fragment:&str)->Option<(String,u8)>{
    let (plain,mode)=fragment.rsplit_once(STREAM362_TAG)?;
    let mode=match mode.trim(){"scalar"=>0,"stream"=>1,"legacy"=>2,"verify"=>3,_=>return None};
    if mode==0{return Some((plain.to_owned(),mode));}
    if mode==2{
        let tagged=shadow_gather272::inject(plain,3)?;
        return Some((tagged.strip_prefix(shadow_gather272::EXT)?.to_owned(),mode));
    }
    const HALL_OLD:&str=r#"    for(int y=-2;y<=2;++y){
        for(int x=-2;x<=2;++x){
            vec2 offset=vec2(x,y)-phase;
            ivec2 t=clamp(center+ivec2(x,y),ivec2(0),ivec2(int(tileSize)-1));
            float d=texelFetch(occluders,t+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;
            float gap=depth+dot(slope,offset)-d;
            sumDistance+=max(gap,0.);
            blockerCount+=gap>0.?1.:0.;
            bits|=gap>=0.?bit:0u;
            bit<<=1u;
        }
    }"#;
    const HALL_NEW:&str=r#"    ivec2 atlas362=textureSize(occluders,0);
    ivec2 lo362=ivec2(0,int(1280.*float(atlas362.x)/2048.));
    ivec2 hi362=lo362+ivec2(int(tileSize)-1);
    ivec2 c362=center+lo362;
    if(atlas362.x==atlas362.y && (atlas362.x==1024 || atlas362.x==2048 || atlas362.x==4096)
        && all(greaterThanEqual(c362-ivec2(2),lo362)) && all(lessThanEqual(c362+ivec2(2),hi362))){
        vec2 inv362=1./vec2(atlas362);
#ifdef STREAM362_VERIFY
        stream362_used=true;
#endif
        {
            vec4 a=textureGather(occluders,vec2(c362+ivec2(-1,-1))*inv362);
            vec4 b=textureGather(occluders,vec2(c362+ivec2(1,-1))*inv362);
            vec4 c=textureGather(occluders,vec2(c362+ivec2(2,-1))*inv362);
            { float d=a.w;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-2,-2),0).r);
#endif
              float gap=depth+dot(slope,vec2(-2,-2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-1,-2),0).r);
#endif
              float gap=depth+dot(slope,vec2(-1,-2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.w;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(0,-2),0).r);
#endif
              float gap=depth+dot(slope,vec2(0,-2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(1,-2),0).r);
#endif
              float gap=depth+dot(slope,vec2(1,-2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=c.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(2,-2),0).r);
#endif
              float gap=depth+dot(slope,vec2(2,-2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-2,-1),0).r);
#endif
              float gap=depth+dot(slope,vec2(-2,-1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-1,-1),0).r);
#endif
              float gap=depth+dot(slope,vec2(-1,-1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(0,-1),0).r);
#endif
              float gap=depth+dot(slope,vec2(0,-1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(1,-1),0).r);
#endif
              float gap=depth+dot(slope,vec2(1,-1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=c.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(2,-1),0).r);
#endif
              float gap=depth+dot(slope,vec2(2,-1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
        }
        {
            vec4 a=textureGather(occluders,vec2(c362+ivec2(-1,1))*inv362);
            vec4 b=textureGather(occluders,vec2(c362+ivec2(1,1))*inv362);
            vec4 c=textureGather(occluders,vec2(c362+ivec2(2,1))*inv362);
            { float d=a.w;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-2,0),0).r);
#endif
              float gap=depth+dot(slope,vec2(-2,0)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-1,0),0).r);
#endif
              float gap=depth+dot(slope,vec2(-1,0)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.w;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(0,0),0).r);
#endif
              float gap=depth+dot(slope,vec2(0,0)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(1,0),0).r);
#endif
              float gap=depth+dot(slope,vec2(1,0)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=c.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(2,0),0).r);
#endif
              float gap=depth+dot(slope,vec2(2,0)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-2,1),0).r);
#endif
              float gap=depth+dot(slope,vec2(-2,1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-1,1),0).r);
#endif
              float gap=depth+dot(slope,vec2(-1,1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(0,1),0).r);
#endif
              float gap=depth+dot(slope,vec2(0,1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(1,1),0).r);
#endif
              float gap=depth+dot(slope,vec2(1,1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=c.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(2,1),0).r);
#endif
              float gap=depth+dot(slope,vec2(2,1)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
        }
        {
            vec4 a=textureGather(occluders,vec2(c362+ivec2(-1,2))*inv362);
            vec4 b=textureGather(occluders,vec2(c362+ivec2(1,2))*inv362);
            vec4 c=textureGather(occluders,vec2(c362+ivec2(2,2))*inv362);
            { float d=a.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-2,2),0).r);
#endif
              float gap=depth+dot(slope,vec2(-2,2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=a.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(-1,2),0).r);
#endif
              float gap=depth+dot(slope,vec2(-1,2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(0,2),0).r);
#endif
              float gap=depth+dot(slope,vec2(0,2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=b.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(1,2),0).r);
#endif
              float gap=depth+dot(slope,vec2(1,2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
            { float d=c.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(d)!=floatBitsToUint(texelFetch(occluders,c362+ivec2(2,2),0).r);
#endif
              float gap=depth+dot(slope,vec2(2,2)-phase)-d;
              sumDistance+=max(gap,0.); blockerCount+=gap>0.?1.:0.; bits|=gap>=0.?bit:0u; bit<<=1u; }
        }
    }else{
    for(int y=-2;y<=2;++y){
        for(int x=-2;x<=2;++x){
            vec2 offset=vec2(x,y)-phase;
            ivec2 t=clamp(center+ivec2(x,y),ivec2(0),ivec2(int(tileSize)-1));
            float d=texelFetch(occluders,t+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;
            float gap=depth+dot(slope,offset)-d;
            sumDistance+=max(gap,0.);
            blockerCount+=gap>0.?1.:0.;
            bits|=gap>=0.?bit:0u;
            bit<<=1u;
        }
    }
    }"#;
    const LOCAL_OLD:&str=r#"    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){
            ivec2 tap=ivec2(x-1,y-1);
            float depth=texelFetch(occluders,clamp(centre+tap,loTile,hiTile),0).r;
            float gap=z+dot(slope,vec2(tap)-d)-depth;
            blocked+=wx[x]*wy[y]*smoothstep(-.00004,.00005,gap);
        }
    }"#;
    const LOCAL_NEW:&str=r#"    ivec2 atlas362=textureSize(occluders,0);
    if(atlas362.x==atlas362.y && (atlas362.x==1024 || atlas362.x==2048 || atlas362.x==4096)
        && all(greaterThanEqual(centre-ivec2(1),loTile)) && all(lessThanEqual(centre+ivec2(1),hiTile))){
        vec2 inv362=1./vec2(atlas362);
#ifdef STREAM362_VERIFY
        stream362_used=true;
#endif
        {
            vec4 a=textureGather(occluders,vec2(centre+ivec2(0,0))*inv362);
            vec4 b=textureGather(occluders,vec2(centre+ivec2(1,0))*inv362);
            { ivec2 tap=ivec2(-1,-1); float depth=a.w;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[0]*wy[0]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(0,-1); float depth=a.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[1]*wy[0]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(1,-1); float depth=b.z;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[2]*wy[0]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(-1,0); float depth=a.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[0]*wy[1]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(0,0); float depth=a.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[1]*wy[1]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(1,0); float depth=b.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[2]*wy[1]*smoothstep(-.00004,.00005,gap); }
        }
        {
            vec4 a=textureGather(occluders,vec2(centre+ivec2(0,1))*inv362);
            vec4 b=textureGather(occluders,vec2(centre+ivec2(1,1))*inv362);
            { ivec2 tap=ivec2(-1,1); float depth=a.x;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[0]*wy[2]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(0,1); float depth=a.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[1]*wy[2]*smoothstep(-.00004,.00005,gap); }
            { ivec2 tap=ivec2(1,1); float depth=b.y;
#ifdef STREAM362_VERIFY
              stream362_mismatch=stream362_mismatch || floatBitsToUint(depth)!=floatBitsToUint(texelFetch(occluders,centre+tap,0).r);
#endif
              float gap=z+dot(slope,vec2(tap)-d)-depth; blocked+=wx[2]*wy[2]*smoothstep(-.00004,.00005,gap); }
        }
    }else{
    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){
            ivec2 tap=ivec2(x-1,y-1);
            float depth=texelFetch(occluders,clamp(centre+tap,loTile,hiTile),0).r;
            float gap=z+dot(slope,vec2(tap)-d)-depth;
            blocked+=wx[x]*wy[y]*smoothstep(-.00004,.00005,gap);
        }
    }
    }"#;
    const HDR:&str="float shadowTile(mat4 matrix,vec3 tileRect,vec3 point,vec3 n,float bias){";
    const END:&str="    result=vec4(painted*alpha,alpha);";
    if [HALL_OLD,LOCAL_OLD,HDR,END].iter().any(|a|plain.matches(*a).count()!=1){return None;}
    let mut src=plain.replacen(HALL_OLD,HALL_NEW,1).replacen(LOCAL_OLD,LOCAL_NEW,1);
    if mode==3{
        src=src.replacen(HDR,&format!("bool stream362_used=false;\nbool stream362_mismatch=false;\n{HDR}"),1)
            .replacen(END,&format!("{END}\n    if(stream362_mismatch) result=vec4(1.,0.,1.,1.);\n    else if(stream362_used) result=vec4(0.,1.,0.,1.);"),1);
    }
    Some((src,mode))
}
fn final_stage358(header:&str,kind:u32,src:&str,shared:&str)->String{
    let stream362=if kind==glow::FRAGMENT_SHADER && src.contains(STREAM362_TAG){
        let out=stream362_fragment(src);
        if let Some((_,mode))=out.as_ref(){eprintln!("STREAM362 final mode={mode}");}
        else{eprintln!("STREAM362 fallback: final shader anchor changed");}
        out
    }else{None};
    let stream_ext=match stream362.as_ref().map(|s|s.1){
        Some(1|2)=>shadow_gather272::EXT,
        Some(3)=>"#extension GL_ARB_texture_gather : require\n#define STREAM362_VERIFY 1\n",
        _=>"",
    };
    let src=stream362.as_ref().map_or(src,|s|s.0.as_str());
    let living=if kind==glow::FRAGMENT_SHADER{shared}else{""};
    let (ext,src)=if kind==glow::FRAGMENT_SHADER{
        src.strip_prefix(shadow_gather272::EXT).map_or(("",src),|body|(shadow_gather272::EXT,body))
    }else{("",src)};
    let early_ext=if kind==glow::FRAGMENT_SHADER && src.starts_with("// EARLY304\n"){
        "#extension GL_ARB_shader_image_load_store : require\n"
    }else{""};
    format!("{header}{ext}{early_ext}{stream_ext}{living}\n{src}")
}
unsafe fn cache_key358(gl:&glow::Context,vertex:&str,fragment:&str)->Option<program_cache335::Key>{
    if !async_cache358_on(){return None;}
    // Same exact stage bytes for serial, async and fallback, with existing
    // driver identity, length-delimited source hash, and preview path checks.
    // Keep prior ProgramCache335/PreviewCache356 namespace intact.
    program_cache335::key(gl,&["OpenANImates final linked stages 358",vertex,fragment])
}
fn startup_timing358()->bool{
    static TIMING:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *TIMING.get_or_init(||requested357() && std::env::var("OPENANI_PERF_ASYNC_TIMING358").as_deref()==Ok("1"))
}
fn time_call358<T>(job:Option<(i32,i32)>,op:&str,announce:bool,f:impl FnOnce()->T)->T{
    #[cfg(all(target_os="windows",feature="room-dev"))] let _doortrace565_shader=super::doortrace565::shader_scope(job,op);
    if !startup_timing358(){return f();}
    // Submission begin survives even when the driver call does not return.
    // Polls print only if >=1ms, keeping diagnostics out of the usual fast path.
    if announce{eprintln!("ASYNC_TIMING358 begin job={job:?} op={op}");}
    let start=std::time::Instant::now();
    let answer=f();
    let ms=start.elapsed().as_secs_f64()*1000.;
    if announce || ms>=1.{eprintln!("ASYNC_TIMING358 end job={job:?} op={op} wall_ms={ms:.3}");}
    answer
}
impl Async357{
    unsafe fn tick(&mut self,gl:&glow::Context)->bool{
        use std::time::{Duration,Instant};
        if self.planned==0{return true;}
        if self.old_hint.is_none(){
            self.old_hint=Some(gl.get_parameter_i32(glow::MAX_SHADER_COMPILER_THREADS) as u32);
            time_call358(None,"threads_hint_set_2",true,||gl.max_shader_compiler_threads(2));
        }
        // Warm binary hits only: avoid a full redraw/scene callback between cheap
        // verified cached jobs. At most three; stop after a 4ms cumulative wall budget.
        // Driver calls can themselves block; this is not a hard scheduling deadline.
        let batch385=static_warm382_enabled() && async_cache358_on()
            && std::env::var("OPENANI_PERF_ASYNC_CACHE_BATCH385").as_deref()==Ok("1");
        let start385=Instant::now();
        let mut hits385=0u8;
        loop{
        if let Some((mut p,linked,began))=self.pending.take(){
            if began.elapsed()>Duration::from_secs(120){p.error=Some("completion timeout".into());}
            let program=p.program.unwrap();
            let job=Some((p.job.part,p.job.kind));
            if p.error.is_none() && !linked{
                if p.shaders.iter().any(|&s|!time_call358(job,"shader_completion_poll",false,||gl.get_shader_completion_status(s))){
                    self.pending=Some((p,linked,began));return false;
                }
                if let Some(&s)=p.shaders.iter().find(|&&s|!time_call358(job,"shader_final_status",true,||gl.get_shader_compile_status(s))){
                    p.error=Some(gl.get_shader_info_log(s));
                }else{
                    time_call358(job,"link_submit",true,||gl.link_program(program));
                    self.pending=Some((p,true,began));return false;
                }
            }
            if p.error.is_none() && !time_call358(job,"program_completion_poll",false,||gl.get_program_completion_status(program)){
                self.pending=Some((p,linked,began));return false;
            }
            if p.error.is_none() && !time_call358(job,"link_final_status",true,||gl.get_program_link_status(program)){p.error=Some(gl.get_program_info_log(program));}
            for s in p.shaders.drain(..){gl.delete_shader(s);}
            if let Some(e)=p.error{
                self.failed+=1;gl.delete_program(program);
                eprintln!("ASYNC357 specialist_fallback part={} kind={} {e}",p.job.part,p.job.kind);
            }else{
                if let Some(key)=p.job.cache358.as_ref(){time_call358(job,"cache_save",true,||program_cache335::save(gl,key,program));if rebase551_allowed(){eprintln!("REBASE551 CACHE_ROUTE part={} kind={} key={} linked_source=true hit=false",p.job.part,p.job.kind,program_cache335::digest391(key));}}
                component454::program(&p.job,program,false);
                #[cfg(all(target_os="windows",feature="room-dev"))] if (p.job.part,p.job.kind)==(9999,-1)&&p.job.stages.len()==2{assembly541::install_cached(gl,program,&p.job.stages[0].1,&p.job.stages[1].1);}
                #[cfg(all(target_os="windows",feature="room-dev"))] if (p.job.part,p.job.kind)==(9999,-1){kitchen556::install(gl,program,&p.job.stages,false);}
                #[cfg(all(target_os="windows",feature="room-dev"))] if (p.job.part,p.job.kind)==(0,-1){corridor553::install(gl,program,&p.job.stages,false);}
                #[cfg(all(target_os="windows",feature="room-dev"))] depthcache561::observe(gl,(p.job.part,p.job.kind),program,&p.job.stages,false);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                {uniform_depth367_sample::certify462(program,uniform_depth367_sample::source_ok462(&p.job.stages));uniform_depth367_sample::certify466(gl,program,&p.job.stages);}
                self.done.push(KitchenMainQa{masked351:None,idle353:None,solid_part:Some((p.job.part,p.job.kind)),group:None,
                    program,uniforms:UniformCache::default(),on:true,entry_coverage287:None,kind_mask351:p.job.kind_mask351});
            }
        }else if let Some(mut job)=self.todo.pop_front(){
            component454::prepare(gl,&mut job);
            if !rebase551_stage_ok(&job){self.failed+=1;eprintln!("REBASE551 FINAL_STAGE_REJECT part={} kind={} stock_fallback=true",job.part,job.kind);return self.todo.is_empty();}
            if let [(vk,v),(fk,f)]=job.stages.as_slice(){
                if *vk==glow::VERTEX_SHADER && *fk==glow::FRAGMENT_SHADER{
                    job.cache358=cache_key358(gl,v,f);
                }
            }
            let id=Some((job.part,job.kind));
            if let Some(program)=job.cache358.as_ref().and_then(|key|time_call358(id,"cache_load",true,||{#[cfg(all(target_os="windows",feature="room-dev"))] {depthcache561::load_stock_or_559(gl,(job.part,job.kind),key)} #[cfg(not(all(target_os="windows",feature="room-dev")))] {program_cache335::load(gl,key)}})){
                #[cfg(all(target_os="windows",feature="room-dev"))] super::doortrace565::event("doortrace565-game.tsv","route_cache_hit",[job.part as u32 as u64,job.kind as u32 as u64,0,0,0,0,0,0]);eprintln!("ASYNC_CACHE358 hit part={} kind={}",job.part,job.kind);if rebase551_allowed(){if let Some(key)=job.cache358.as_ref(){eprintln!("REBASE551 CACHE_ROUTE part={} kind={} key={} linked_source=true hit=true",job.part,job.kind,program_cache335::digest391(key));}}
                component454::program(&job,program,true);
                #[cfg(all(target_os="windows",feature="room-dev"))] if (job.part,job.kind)==(0,53){wall595_link::observe(gl,program,job.cache358.as_ref().is_some_and(|key|program_cache335::digest391(key)=="601cf7cdfe8dd836e3bf4c10fcfe0c5974ec27a899818482ee21d947699bed91"));}
                #[cfg(all(target_os="windows",feature="room-dev"))] if (job.part,job.kind)==(9999,-1)&&job.stages.len()==2{assembly541::install_cached(gl,program,&job.stages[0].1,&job.stages[1].1);}
                #[cfg(all(target_os="windows",feature="room-dev"))] if (job.part,job.kind)==(9999,-1){kitchen556::install(gl,program,&job.stages,true);}
                #[cfg(all(target_os="windows",feature="room-dev"))] if (job.part,job.kind)==(0,-1){corridor553::install(gl,program,&job.stages,true);}
                #[cfg(all(target_os="windows",feature="room-dev"))] depthcache561::observe(gl,(job.part,job.kind),program,&job.stages,true);
                #[cfg(all(target_os="windows",feature="room-dev"))]
                {uniform_depth367_sample::certify462(program,uniform_depth367_sample::source_ok462(&job.stages));uniform_depth367_sample::certify466(gl,program,&job.stages);}
                self.done.push(KitchenMainQa{masked351:None,idle353:None,solid_part:Some((job.part,job.kind)),group:None,
                    program,uniforms:UniformCache::default(),on:true,entry_coverage287:None,kind_mask351:job.kind_mask351});
                hits385+=1;
                if batch385 && hits385<3 && start385.elapsed()<Duration::from_millis(4) && !self.todo.is_empty(){
                    continue;
                }
                if batch385{eprintln!("ASYNC_CACHE_BATCH385 hits={} wall_us={} remaining={}",hits385,start385.elapsed().as_micros(),self.todo.len());}
                return self.todo.is_empty();
            }
            #[cfg(all(target_os="windows",feature="room-dev"))]
            if ordinary478_guard::radical501_proof_allowed(){
                self.failed+=1;
                eprintln!("RADICAL504 specialist warm cache miss part={} kind={}; stock fallback; no_source_compile=true",job.part,job.kind);
                return self.todo.is_empty();
            }
            match gl.create_program(){
                Ok(program)=>{
                    if job.cache358.is_some(){gl.program_binary_retrievable_hint(program,true);}
                    let mut p=ParallelPending354{job,program:Some(program),shaders:Vec::with_capacity(2),error:None};
                    for (kind,src) in &p.job.stages{
                        match gl.create_shader(*kind){
                            Ok(s)=>{
                                let source_op=if *kind==glow::VERTEX_SHADER{"vertex_source"}else{"fragment_source"};
                                let compile_op=if *kind==glow::VERTEX_SHADER{"vertex_compile_submit"}else{"fragment_compile_submit"};
                                time_call358(id,source_op,true,||gl.shader_source(s,src));
                                time_call358(id,compile_op,true,||gl.compile_shader(s));
                                gl.attach_shader(program,s);p.shaders.push(s);
                            }
                            Err(e)=>{p.error=Some(e);break;}
                        }
                    }
                    self.pending=Some((p,false,Instant::now()));
                }
                Err(e)=>{self.failed+=1;eprintln!("ASYNC357 create_program fallback: {e}");}
            }
        }
        if batch385 && hits385>0{eprintln!("ASYNC_CACHE_BATCH385 hits={} wall_us={} remaining={} cold_pending={}",hits385,start385.elapsed().as_micros(),self.todo.len(),self.pending.is_some());}
        return self.pending.is_none() && self.todo.is_empty();
        }
    }
    unsafe fn destroy(mut self,gl:&glow::Context){
        if let Some(old)=self.old_hint.take(){time_call358(None,"threads_hint_restore",true,||gl.max_shader_compiler_threads(old));}
        if let Some((p,_,_))=self.pending.take(){
            if let Some(program)=p.program{gl.delete_program(program);}
            for s in p.shaders{gl.delete_shader(s);}
        }
        for k in self.done{#[cfg(all(target_os="windows",feature="room-dev"))] {assembly541::detach(gl,k.program);corridor553::detach(gl,k.program);bath555::detach(gl,k.program);kitchen556::detach(gl,k.program);depthcache561::detach(gl,k.program);wall595_link::detach(gl,k.program);tile597::detach(gl,k.program);}gl.delete_program(k.program);}
    }
}
fn witness354()->bool {
    cfg!(feature="room-dev") && super::super::small346()
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_PARALLEL354_STANDALONE").as_deref()==Ok("1")
        && matches!(std::env::var("OPENANI_QA_PARALLEL354").as_deref(),Ok("1")|Ok("control"))
}
fn source354(kind:u32,s:&str) {
    if witness354(){ use sha2::{Sha256,Digest}; eprintln!("PARALLEL354 source stage={kind} sha256={:x}",Sha256::digest(s.as_bytes())); }
}
fn parallel354(gl:&glow::Context)->bool {
    if !witness354() || std::env::var("OPENANI_QA_PARALLEL354").as_deref()!=Ok("1"){return false;}
    // 353 integrated alternatives must link in their own sequential QA arm.
    // Explicit standalone gate and clean fixture isolate scheduler A/A.
    if mask351_mode()!=0 || paired353_on() || idle353_mode()!=0 ||
        std::env::var("OPENANI_QA_COMPACT347").as_deref()!=Ok("1")
        || std::env::var("OPENANI_QA_COMPACT349").as_deref()!=Ok("1")
        || ["OPENANI_WC_RADIUS_PACKED","OPENANI_QA_PROGRAM_CACHE335","OPENANI_QA_KIND_MASK351",
        "OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_ACTOR_LOOP360","OPENANI_QA_HALL_ZONE361",
        "OPENANI_QA_STATIC_DIAG280","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_EARLY328",
        "OPENANI_QA_PORTAL350","OPENANI_QA_ROOF352","OPENANI_QA_FLIGHT329",
        "OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_BATH_LATE359","OPENANI_QA_BATH_WETHOOK343","OPENANI_QA_CURTAIN340",
        "OPENANI_QA_LIGHTPAYLOAD343","OPENANI_QA_UVCACHE344",
        "OPENANI_QA_MASK351","OPENANI_QA_COST327","OPENANI_QA_STAGE348","OPENANI_QA_PRESHADER324","OPENANI_QA_SHADOW_BOUNDS298"]
        .iter().any(|k|std::env::var_os(*k).is_some()){
        eprintln!("PARALLEL354 unsupported fixture flags; synchronous");return false;
    }
    let ok=gl.supported_extensions().contains("GL_ARB_parallel_shader_compile")
        || gl.supported_extensions().contains("GL_KHR_parallel_shader_compile");
    if !ok {eprintln!("PARALLEL354 unsupported extension; synchronous");}
    ok
}
impl Pipeline {
    fn night_eligible282(&self,frame:&Frame,portrait:bool,actor:bool)->bool {
        let Some(route)=self.night282.as_ref() else{return false};
        if !route.allow || !self.mesh.as_ref().is_some_and(|m|m.exact_static280)
            || portrait || !frame.bath_mirror_enabled
            || (frame.indirect_mode!=0 && !(route.flavor=="indirect1" && frame.indirect_mode==1) && !(cfg!(feature="room-dev")
                && std::env::var("OPENANI_QA_RUNTIME_FULL297").as_deref()==Ok("1")
                && matches!(route.flavor,"nightlive"|"circuitzero")))
            || !(frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]) {return false;}
        let no_actor_tv=!actor && frame.avatar.is_empty() && frame.screens[2].is_none();
        match route.flavor {
            "indirect"=>true, "indirect1"=>frame.indirect_mode==1,
            "visibility"=>no_actor_tv,
            "circuitzero"=>static_diag280::circuitzero_ok(frame.light.zones),
            "nightlive"=>frame.light.sources[0].to_bits()==0 && frame.light.sky.to_bits()==0,
            "night"=>no_actor_tv && frame.light.sources[2].to_bits()==2.0_f32.to_bits()
                && frame.light.sources[0].to_bits()==0 && frame.light.sky.to_bits()==0,
            _=>false,
        }
    }

    unsafe fn compile_main_qa_set(gl:&glow::Context,vert:&str,frag:&str,exact:bool,
        solid_plan:Option<&[(i32,i32,(i32,i32))]>,masks351:KindMasks351,pinned351:bool,preview359:PreviewMaterial359,room_link362:u64,deferred357:&mut Option<Async357>)->Vec<KitchenMainQa>{
        if rebase551_allowed(){REBASE551_COMPACT_SOURCE.store(false,std::sync::atomic::Ordering::Release);REBASE551_STAGE_CERT.store(0,std::sync::atomic::Ordering::Release);}
        use interior::AssemblyMainQa as Group;
        // Compile once at load. A constant assembly lets GLSL remove unrelated appliance,
        // clothing and water paths while keeping the same vertex program and lighting.
        if exact && std::env::var("OPENANI_SOLID_SHADER").as_deref()==Ok("1")
            && vert.matches("assembly=part;").count()==1
            && frag.matches("flat in int assembly;").count()==1 {
            #[cfg(all(target_os="windows",feature="room-dev"))] if ordinary478_guard::bath597_capture_requested(){tile597::capture(gl,vert,frag);}
            let mut programs=Vec::new();
            let parallel=parallel354(gl);
            let async357=requested357() && pinned351 && solid_plan.is_some() && !parallel
                && (gl.supported_extensions().contains("GL_ARB_parallel_shader_compile")
                    || gl.supported_extensions().contains("GL_KHR_parallel_shader_compile"));
            if async357{*deferred357=Some(Async357::default());}
            let mut jobs354=Vec::with_capacity(3);
            let old_threads354=if parallel{
                let old=gl.get_parameter_i32(glow::MAX_SHADER_COMPILER_THREADS) as u32;
                gl.max_shader_compiler_threads(3);
                eprintln!("PARALLEL354 active batch=3 compiler_threads_hint=3 previous_hint={old}");
                Some(old)
            }else{None};
            let count=if material_shaders() && frag.matches("flat in int kind;").count()==1 {SOLID_COUNT}else{3};
            let mut present=[false;SOLID_COUNT];
            if let Some(plan)=solid_plan {
                for &(_,_,key) in plan {
                    if let Some(i)=SOLID_KEYS.iter().position(|&v|v==key){present[i]=true;}
                    // Still link the old 0/-1 program for the old route outside the bath gate.
                    if key==BATH_ASSEMBLY57_KEY || key==BATH_LATE359_KEY || (key==BATH_ZONE364_KEY && matches!(bath_zone364_mode(),1|2)){present[0]=true;}
                    if key==HALL_ZONE361_KEY{
                        if let Some(base)=SOLID_KEYS.iter().position(|&k|k==(9999,-1)){present[base]=true;}
                    }
                }
            }
            let mode367=late_domains367_mode();
            if solid_plan.is_some() && count==SOLID_COUNT && mode367!=0{
                for (i,&k) in SOLID_KEYS.iter().enumerate(){
                    if k==LATE_STOCK367_KEY && mode367&1!=0 || k==LATE_GENERIC367_KEY && mode367&2!=0{present[i]=true;}
                }
            }
            let mode373=generic_nk373_mode();
            let mut generic_base373_ok=false;
            if mode373!=0 && count==SOLID_COUNT && solid_plan.is_some_and(|plan|plan.iter().any(|s|s.2==(9999,-1))){
                if let Some(i)=SOLID_KEYS.iter().position(|&k|k==GENERIC_NK373_KEY){present[i]=true;}
            }
            for (slot,&(part,kind)) in SOLID_KEYS[..count].iter().enumerate() {
                if bath432_alias(Some((part,kind))){continue;}
                if (part,kind)==GENERIC_NK373_KEY && (mode373==0 || !generic_base373_ok || !pinned351
                    || !present[slot] || !generic_early321() || !gl.supported_extensions().contains("GL_ARB_shader_image_load_store")
                    || parallel || async357 || preview359!=PreviewMaterial359::Off){continue;}
                if matches!((part,kind),LATE_STOCK367_KEY|LATE_GENERIC367_KEY) && (!pinned351 || mode367==0 || !present[slot]
                    || solid_plan.is_none() || !late_domains367_vert(vert) || ((part,kind)==LATE_GENERIC367_KEY &&
                    (!generic_early321() || !gl.supported_extensions().contains("GL_ARB_shader_image_load_store")))){continue;}
                if (part,kind)==STAGE355_KEY && (!stage355_on() || !present[slot]) {continue;}
                if matches!((part,kind),DESK_SCREEN363_KEY|SEAT_ROOM363_KEY) && (!desk_local363_on((part,kind)) || !pinned351
                    || !vertex_ok351(vert) || solid_plan.is_none() || !present[slot]){continue;}
                if (part,kind)==HALL_ZONE361_KEY && (!hall_zone361_on() || !pinned351
                    || !vertex_ok351(vert) || !generic_early321() || solid_plan.is_none()
                    || !present[slot] || !gl.supported_extensions().contains("GL_ARB_shader_image_load_store")){continue;}
                if (part,kind)==BATH_ZONE364_KEY && (bath_zone364_mode()==0 || !pinned351 || !vertex_ok351(vert)
                    || solid_plan.is_none() || !present[slot]){continue;}
                if (early_key304((part,kind)) && (!early304() || !gl.supported_extensions().contains("GL_ARB_shader_image_load_store"))) || ((part,kind)==(89,1001) && !hallwood303()) || ((part,kind)==(72,-1) && !roof_solid299()) || ((part,kind)==(0,53) && !bath_tile_color288()) || (part==86 && kind!=-2 && !kitchen_solid290()) || (bedroom_key293(part,kind) && !bedroom_solid293()) || (desk_key307(part,kind) && !desk_solid307()) || (bath_key309(part,kind) && !bath_solid309()) || ((part,kind)==(9999,-1) && (!generic_early321() || !gl.supported_extensions().contains("GL_ARB_shader_image_load_store"))) || (specialize340_key((part,kind)) && (!curtain340_on() || !gl.supported_extensions().contains("GL_ARB_shader_image_load_store"))) || ((part,kind)==(168,-1) && !bath_wethook343_on()) || ((part,kind)==BATH_ASSEMBLY57_KEY && (!bath_assembly351_on() || solid_plan.is_none())) || ((part,kind)==BATH_LATE359_KEY && (!bath_late359_on() || !pinned351 || !vertex_ok351(vert) || solid_plan.is_none())) || (solid_plan.is_some() && !present[slot]) {
                    eprintln!("SOLID_SHADER skip part={part} kind={kind}: no eligible span in loaded scene");
                    continue;
                }
                let preview_compact359=(part,kind)==(9999,-1) && preview359.compact()
                    && present[slot] && preview_vertex359(vert,None);
                let source=if (part,kind)==GENERIC_NK373_KEY{compact347(frag,false)}else if matches!((part,kind),LATE_STOCK367_KEY|LATE_GENERIC367_KEY){
                    let generic=(part,kind)==LATE_GENERIC367_KEY;
                    let Some(s)=late_domains367_source(frag,generic)else{eprintln!("LATE_DOMAINS367 fallback source key={part},{kind}");continue;};
                    if generic{compact347(&s,preview_compact359)}else{s}
                }else if matches!((part,kind),DESK_SCREEN363_KEY|SEAT_ROOM363_KEY){
                    let (anchor,replacement)=if (part,kind)==DESK_SCREEN363_KEY{
                        ("if(kind==7 || kind==8){","if(true){")
                    }else{("bool hall=world.z>=3.;","const bool hall=false;")};
                    if frag.matches(anchor).count()!=1 || frag.matches("flat in int assembly;").count()!=1
                        || frag.matches("flat in int kind;").count()!=1 || vert.matches("int part=int(bindingIds.y+0.5);").count()!=1{
                        eprintln!("DESK_LOCAL363 fallback exact source anchor");continue;
                    }
                    eprintln!("DESK_LOCAL363 source part={part} kind={kind} dynamic assembly/kind");
                    frag.replacen(anchor,replacement,1)
                }else if (part,kind)==HALL_ZONE361_KEY{
                    let s=compact347(frag,false);
                    if s.matches("bool hall=world.z>=3.;").count()!=1
                        || s.matches("flat in int assembly;").count()!=1
                        || s.matches("flat in int kind;").count()!=1
                        || vert.matches("int part=int(bindingIds.y+0.5);").count()!=1{
                        eprintln!("HALL_ZONE361 fallback exact source anchor");continue;
                    }
                    eprintln!("HALL_ZONE361 source hall=true dynamic assembly/kind");
                    s.replacen("bool hall=world.z>=3.;","const bool hall=true;",1)
                }else if (part,kind)==BATH_ZONE364_KEY{
                    let mode=bath_zone364_mode();
                    let Some(s)=bath_zone364_source(frag,mode)else{
                        eprintln!("BATH_ZONE364 fallback source");
                        if let Some(dir)=std::env::var_os("OPENANI_VISUAL_QA_OUT"){
                            let path=std::path::PathBuf::from(dir).join("bath364-final-injected.frag");
                            match std::fs::write(&path,frag){Ok(())=>eprintln!("BATH_ZONE364 final shader dumped for rejected anchor"),Err(e)=>eprintln!("BATH_ZONE364 dump failed: {e}")}
                        }
                        continue;
                    };
                    if mode==5{eprintln!("BATH_ZONE364 source mode=5 hall=dynamic right_helper=true dynamic assembly/kind");}else if mode==6{eprintln!("BATH_ZONE364 source mode=6 hall=true right_branch_only=true adapt=dynamic dynamic assembly/kind");}else{eprintln!("BATH_ZONE364 source mode={mode} hall=true dynamic assembly/kind");}s
                }else if (part,kind)==BATH_LATE359_KEY{
                    if vert.matches("int part=int(bindingIds.y+0.5);").count()!=1
                        || vert.matches("assembly=part;").count()!=1{
                        eprintln!("BATH_LATE359 fallback vertex witness");continue;
                    }
                    let mode365=tile_region365_mode();
                    let Some(s)=(if mode365==5{family369_tile_source(frag,vert)}else if mode365!=0{tile_region365_source(frag,mode365)}else{bath_late359_source(frag)})
                        else{
                            eprintln!("TILE_REGION365/BATH_LATE359 fallback branch anchor");
                            if mode365!=0{
                                if let Some(dir)=std::env::var_os("OPENANI_VISUAL_QA_OUT"){
                                    let path=std::path::PathBuf::from(dir).join("tile365-final-injected.frag");
                                    use std::io::Write;
                                    if let Ok(mut file)=std::fs::OpenOptions::new().write(true).create_new(true).open(&path){
                                        if file.write_all(frag.as_bytes()).is_ok(){
                                            eprintln!("TILE_REGION365_ANCHOR_DEBUG dumped failed final input {path:?}");
                                        }
                                    }
                                }
                            }
                            continue;
                        };
                    if mode365!=0{eprintln!("TILE_REGION365 source mode={mode365} dynamic_ids=true");}
                    if mode365==0{eprintln!("BATH_LATE359 dynamic assembly/kind, pruned_postpaint_blocks=1");}
                    s
                }else if (part,kind)==(9999,-1){compact347(frag,preview_compact359)}else{frag.replacen("flat in int assembly;",&format!("const int assembly={part};"),1)};
                if preview359.compact() && (part,kind)==(9999,-1){
                    eprintln!("PREVIEW359 compact plan active={preview_compact359} changed={}",source!=frag);
                    if rebase551_allowed(){REBASE551_COMPACT_SOURCE.store(preview_compact359&&source!=frag,std::sync::atomic::Ordering::Release);}
                }
                let source=if kind<0 {source}else{
                    source.replacen("flat in int kind;",&format!("const int kind={};",if kind==1001{1}else if kind>=2000{kind-2000}else{kind}),1)
                };
                let source=if (part,kind)==(89,1001) {
                    if source.matches("bool hall=world.z>=3.;").count()!=1 {
                        eprintln!("HALLWOOD303 fallback: missing unique hall condition");
                        continue;
                    }
                    source.replacen("bool hall=world.z>=3.;","const bool hall=true;",1)
                }else{source};
                let source=if room_link362 & room_class362_bit((part,kind))!=0{
                    if let Some(hall)=room_class362_target((part,kind)){
                        if source.matches("bool hall=world.z>=3.;").count()==1{
                            eprintln!("ROOM_CLASS362 source key=({part},{kind}) hall={hall}");
                            source.replacen("bool hall=world.z>=3.;",&format!("const bool hall={hall};"),1)
                        }else{eprintln!("ROOM_CLASS362 fallback source anchor");source}
                    }else{source}
                }else{source};
                let qa_kind351=std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                    && std::env::var("OPENANI_QA_KIND_MASK351").as_deref()==Ok("1");
                let mask_offer351=if pinned351 && cfg!(feature="room-dev") && vertex_ok351(vert)
                    && (qa_kind351 || (preview359.kind() && present[slot] && preview_vertex359(vert,None))){
                    slot351((part,kind)).and_then(|i|masks351[i])
                }else{None};
                let paired353=(part,kind)==(9999,-1) && pinned351 && paired353_on()
                    && solid_plan.is_some() && present[slot] && mask_offer351.is_none();
                let source=if paired353{format!("{source}\n{PAIRED353_TAG}")}else{source};
                let safe328=early328_on() && early328_key((part,kind)) && gl.supported_extensions().contains("GL_ARB_shader_image_load_store");
                let source=if early_key304((part,kind)) || (part,kind)==(9999,-1) || (part,kind)==HALL_ZONE361_KEY || (part,kind)==LATE_GENERIC367_KEY || (part,kind)==GENERIC_NK373_KEY || specialize340_key((part,kind)) || safe328 {
                    if source.contains("gl_FragDepth") {
                        eprintln!("EARLY304 fallback: depth-writing shader");
                        continue;
                    }
                    eprintln!("EARLY304 compile part={part} kind_key={kind} extension=true");
                    format!("// EARLY304\nlayout(early_fragment_tests) in;\n{source}")
                }else{source};
                let start=std::time::Instant::now();
let vertex325=if (candidate329_on() || (cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var("OPENANI_QA_VERTEX325").as_deref()==Ok("1")))
                    && solid_plan.is_some() && present[slot] && part!=9999 && !specialize340_key((part,kind)) && (part,kind)!=(168,-1) && (part,kind)!=BATH_ASSEMBLY57_KEY && (part,kind)!=STAGE355_KEY && (part,kind)!=BATH_LATE359_KEY && (part,kind)!=BATH_ZONE364_KEY && !matches!((part,kind),DESK_SCREEN363_KEY|SEAT_ROOM363_KEY) && (part,kind)!=HALL_ZONE361_KEY && !matches!((part,kind),LATE_STOCK367_KEY|LATE_GENERIC367_KEY|GENERIC_NK373_KEY)
                    && vert.matches("int part=int(bindingIds.y+0.5);").count()==1 {
                    eprintln!("VERT325 specialized vertex part={part} kind={kind}");
                    Some(vert.replacen("int part=int(bindingIds.y+0.5);",&format!("int part={part};"),1))
                }else{None};
                let actual_vert359=vertex325.as_deref().unwrap_or(vert);
                let kind_mask351=if !qa_kind351 && preview359.kind() && mask_offer351.is_some()
                    && !preview_vertex359(actual_vert359,vertex325.as_ref().map(|_|part)){None}else{mask_offer351};
                let source=if kind_mask351.is_some(){
                    let src=compact349(source,kind_mask351,false);
                    if !qa_kind351 && preview359.kind(){
                        eprintln!("PREVIEW359 kind plan part={part} mask={:032x}",kind_mask351.unwrap());
                    }
                    src
                }else{source};
                #[cfg(all(target_os="windows",feature="room-dev"))]
        if rebase551_allowed()&&(preview_compact359||kind_mask351.is_some()){
            use sha2::{Digest,Sha256};
            eprintln!("REBASE551 SOURCE part={part} kind={kind} compact={preview_compact359} mask={kind_mask351:?} vs_sha={:x} fs_sha={:x} actual_link_input=true",Sha256::digest(actual_vert359.as_bytes()),Sha256::digest(source.as_bytes()));
        }
        let (source,actor_loop360)=if (part,kind)==(9999,-1) && pinned351
                    && actor_loop360_on() && !parallel && !async357 && present[slot]
                    && kind_mask351.is_none() && !paired353 && vertex325.is_none() {
                    if let Some(s)=actor_loop360_source(&source){
                        eprintln!("ACTOR_LOOP360 source part=9999 dynamic_radius=1 taps=9");
                        (s,true)
                    }else{eprintln!("ACTOR_LOOP360 fallback loop anchor");(source,false)}
                }else{(source,false)};
                let source=if (part,kind)==GENERIC_NK373_KEY{
                    use sha2::{Digest,Sha256};
                    if vertex325.is_some() || !uniform_depth367_source(frag,vert) || !late_domains367_vert(vert)
                        || format!("{:x}",Sha256::digest(source.as_bytes()))!="712ed124038ee23af900a874cd21ad433da496df6c4bf9d65542869b6a45d5b2"{
                        eprintln!("GENERIC_NK373 fallback actual base source or VS");continue;
                    }
                    if mode373==2{
                        let Some(candidate)=generic_non_kitchen373_source(frag,&source,vert)else{
                            eprintln!("GENERIC_NK373 fallback static certificate");continue;
                        };
                        candidate
                    }else{
                        eprintln!("GENERIC_NK373 source control actual_compact=true dynamic_ids=true bytes={}",source.len());
                        source
                    }
                }else{source};
                if let Some(queue)=deferred357.as_mut(){
                    queue.planned+=1;
                    match Self::assemble354(gl,vertex325.as_deref().unwrap_or(vert),&source){
                        Ok(stages)=>queue.todo.push_back(ParallelJob354{part,kind,safe328,kind_mask351,started:start,stages,cache358:None}),
                        Err(e)=>{queue.failed+=1;eprintln!("ASYNC357 assembly fallback part={part} kind={kind}: {e}");}
                    }
                    continue;
                }
                if parallel {
                    match Self::assemble354(gl,vertex325.as_deref().unwrap_or(vert),&source) {
                        Ok(stages)=>jobs354.push(ParallelJob354{part,kind,safe328,kind_mask351,started:start,stages,cache358:None}),
                        Err(err)=>{
                            Self::flush354(gl,&mut jobs354,&mut programs);
                            eprintln!("SOLID_SHADER fallback part={part} kind={kind}: {err}");
                        }
                    }
                    if jobs354.len()>=3{Self::flush354(gl,&mut jobs354,&mut programs);}
                    continue;
                }
                match Self::program(gl,vertex325.as_deref().unwrap_or(vert),&source){
                    Ok(program)=>{
                        eprintln!("SOLID_SHADER part={part} kind={kind} link_ms={:.2}",start.elapsed().as_secs_f32()*1000.);
                        if mode373!=0 && matches!((part,kind),(9999,-1)|GENERIC_NK373_KEY){
                            use sha2::{Digest,Sha256};
                            let alias=(part,kind)==GENERIC_NK373_KEY;
                            let want=if alias && mode373==2{GENERIC_NK373_ON_FS}else{GENERIC_NK373_BASE_FS};
                            let expected_vs=format!("{:x}",Sha256::digest(format!("#version 330 core\n\n{vert}").as_bytes()));
                            let expected_raw=if alias && mode373==2{"a4ec254ce5ba6971cef4b69542e3fde842879af7037ac05c8db0e1bf62d20ff2"}else{"712ed124038ee23af900a874cd21ad433da496df6c4bf9d65542869b6a45d5b2"};
                            let raw_ok=vertex325.is_none() && uniform_depth367_source(frag,vert)
                                && format!("{:x}",Sha256::digest(source.as_bytes()))==expected_raw;
                            let exact=raw_ok && generic_nk373_stage_cert(gl,program,&expected_vs,want);
                            if alias{
                                if !exact{gl.delete_program(program);eprintln!("GENERIC_NK373 fallback actual linked source");continue;}
                                eprintln!("GENERIC_NK373 linked mode={mode373} key=9992,-373 program={program:?} raw_sha={expected_raw} stage_sha={want} exact=true");
                            }else{
                                generic_base373_ok=exact;
                                eprintln!("GENERIC_NK373 original key=9999,-1 program={program:?} stage_sha={want} exact={exact}");
                            }
                        }
                        if wc_table371_mode()!=0{eprintln!("WC_TABLE371 route part={part} kind={kind} program={program:?}");}
                        if safe328 {eprintln!("EARLY328 linked part={part} kind={kind}");}
                        if paired353{eprintln!("PAIRED353 linked part=9999 kind=-1");}
                        if actor_loop360{
                            if gl.get_uniform_location(program,"actorKernelRadius360").is_none(){
                                gl.delete_program(program);
                                eprintln!("ACTOR_LOOP360 fallback inactive dynamic uniform");continue;
                            }
                            eprintln!("ACTOR_LOOP360 linked part=9999 kind=-1 radius_uniform=active");
                        }
                        if (part,kind)==BATH_LATE359_KEY{eprintln!("BATH_LATE359 linked part=0 kind=-359");}
                        if matches!((part,kind),DESK_SCREEN363_KEY|SEAT_ROOM363_KEY){eprintln!("DESK_LOCAL363 linked part={part} kind={kind}");}
                        if (part,kind)==HALL_ZONE361_KEY{eprintln!("HALL_ZONE361 linked part=9998 kind=-361");}
                        if (part,kind)==BATH_ZONE364_KEY{eprintln!("BATH_ZONE364 linked part=9995 kind=-364");}
                        let mode351=mask351_mode();
                        let masked351=if (part,kind)==(9999,-1) && matches!(mode351,14|15){
                            let tagged=format!("{source}\n// MASK351 ZERO={mode351}");
                            match Self::program(gl,vertex325.as_deref().unwrap_or(vert),&tagged){
                                Ok(alt)=>{
                                    eprintln!("MASK351 linked part=9999 zero_mask={mode351}");
                                    Some((mode351,Box::new(KitchenMainQa{masked351:None,idle353:None,solid_part:Some((part,kind)),group:None,program:alt,uniforms:UniformCache::default(),on:true,entry_coverage287:None,kind_mask351:None})))
                                }
                                Err(e)=>{eprintln!("MASK351 fallback part=9999: {e}");None}
                            }
                        }else{None};
                        let idle353=if pinned351 && (part,kind)==(9999,-1) && idle353_mode()==2 {
                            if let Some(tagged)=idle353_source(&source){
                                match Self::program(gl,vertex325.as_deref().unwrap_or(vert),&tagged){
                                    Ok(alt)=>{
                                        eprintln!("IDLE353 linked part=9999 disabled_blocks=2");
                                        Some(Box::new(KitchenMainQa{masked351:None,idle353:None,solid_part:Some((part,kind)),group:None,program:alt,uniforms:UniformCache::default(),on:true,entry_coverage287:None,kind_mask351:None}))
                                    }
                                    Err(e)=>{eprintln!("IDLE353 fallback link: {e}");None}
                                }
                            }else{eprintln!("IDLE353 fallback anchors");None}
                        }else{None};
                        programs.push(KitchenMainQa{masked351,idle353,solid_part:Some((part,kind)),group:None,program,uniforms:UniformCache::default(),on:true,entry_coverage287:None,kind_mask351});
                    }
                    Err(e)=>eprintln!("SOLID_SHADER fallback part={part} kind={kind}: {e}")
                }
            }
            if bath425_mode()!=0 && pinned351 && count==SOLID_COUNT && solid_plan.is_some()
                && candidate329_on() && room_link362==0 && !preview359.kind() && !preview359.compact()
                && !actor_loop360_on() && !paired353_on() && generic_early321()
                && gl.supported_extensions().contains("GL_ARB_shader_image_load_store")
                && compact347(frag,false)==frag
                && solid_plan.is_some_and(|p|p.iter().any(|s|s.2==(9999,-1))){
                if let Some((v,f))=bath425_pair(gl,vert,frag){
                    assert_eq!(v.matches("int part=int(bindingIds.y+0.5);").count(),1);
                    assert_eq!(f.matches("flat in int assembly;").count(),1);
                    // Same dynamic IDs and early-fragment testing as the stock 9999 route;
                    // never substitute its vertex remapping or remove its depth tests.
                    let f=compact347(&f,false);
                    let f=format!("// EARLY304\nlayout(early_fragment_tests) in;\n{f}");
                    if let Some(queue)=deferred357.as_mut(){
                        match Self::assemble354(gl,&v,&f){
                            Ok(stages)=>{queue.planned+=1;queue.todo.push_back(ParallelJob354{part:BATH425_KEY.0,kind:BATH425_KEY.1,safe328:false,kind_mask351:None,started:std::time::Instant::now(),stages,cache358:None});eprintln!("BATH425 queued after stock routes");}
                            Err(e)=>eprintln!("BATH425 rejected assembly {e}"),
                        }
                    }
                }else{eprintln!("BATH425 rejected incompatible runtime shader, stock only");}
            }
            if bath425_mode()!=0 && pinned351 && count==SOLID_COUNT && solid_plan.is_some()
                && candidate329_on() && room_link362==0 && !preview359.kind()
                && solid_plan.is_some_and(|p|p.iter().any(|s|s.2==(75,-1))){
                if let Some((v,f))=bath425_pair(gl,vert,frag){
                    if v.matches("int part=int(bindingIds.y+0.5);").count()==1 && f.matches("flat in int assembly;").count()==1{
                        let v=v.replacen("int part=int(bindingIds.y+0.5);","int part=75;",1);
                        let f=f.replacen("flat in int assembly;","const int assembly=75;",1);
                        if let Some(queue)=deferred357.as_mut(){
                            match Self::assemble354(gl,&v,&f){
                                Ok(stages)=>{queue.planned+=1;queue.todo.push_back(ParallelJob354{part:SOFA432_KEY.0,kind:SOFA432_KEY.1,safe328:false,kind_mask351:None,started:std::time::Instant::now(),stages,cache358:None});eprintln!("BATH432 sofa queued after stock routes");}
                                Err(e)=>eprintln!("BATH432 sofa rejected assembly {e}"),
                            }
                        }
                    }
                }
            }
            if living435_mode()!=0 && pinned351 && count==SOLID_COUNT && solid_plan.is_some()
                && candidate329_on() && room_link362==0 && !preview359.kind() && !preview359.compact()
                && !actor_loop360_on() && !paired353_on() && !early328_on()
                && solid_plan.is_some_and(|p|p.iter().any(|s|s.2==(0,-1))){
                if let Some((v,f))=bath425_pair(gl,vert,frag){
                    if v.matches("int part=int(bindingIds.y+0.5);").count()==1 && f.matches("flat in int assembly;").count()==1{
                        let v=v.replacen("int part=int(bindingIds.y+0.5);","int part=0;",1);
                        let f=f.replacen("flat in int assembly;","const int assembly=0;",1);
                        if let Some(queue)=deferred357.as_mut(){
                            match Self::assemble354(gl,&v,&f){
                                Ok(stages)=>{queue.planned+=1;queue.todo.push_back(ParallelJob354{part:LIVING435_KEY.0,kind:LIVING435_KEY.1,safe328:false,kind_mask351:None,started:std::time::Instant::now(),stages,cache358:None});eprintln!("LIVING435 queued dedicated part0");
                                }
                                Err(e)=>eprintln!("LIVING435 rejected assembly {e}"),
                            }
                        }
                    }
                }
            }
            if nonbath509_manual()&&living435_mode()==2&&pinned351&&count==SOLID_COUNT
                &&candidate329_on()&&room_link362==0&&!preview359.kind()&&!preview359.compact()
                &&!actor_loop360_on()&&!paired353_on()&&!early328_on()
                &&solid_plan.is_some_and(|p|p.iter().any(|s|s.2==(0,3))){
                // Preserve stock (0,3) constant assembly AND constant fragment
                // material, with identical vertex part specialization. The
                // exact hashed H425/257 source differs only in bath258 branches.
                if let Some((v,f))=bath425_pair(gl,vert,frag){
                    use sha2::{Digest,Sha256};
                    if format!("{:x}",Sha256::digest(v.as_bytes()))=="c2a2ffdf84f4d174131e664770249e8b79877f31f620f6ba6e20542e0983a81c"
                        &&format!("{:x}",Sha256::digest(f.as_bytes()))=="9a7dc490aa678e3b26866a4744d2f653dd8de2ed5e9401507ed0e8d1dd9b9d3b"
                        &&v.matches("int part=int(bindingIds.y+0.5);").count()==1
                        &&f.matches("flat in int assembly;").count()==1&&f.matches("flat in int kind;").count()==1{
                        let v=v.replacen("int part=int(bindingIds.y+0.5);","int part=0;",1);
                        let f=f.replacen("flat in int assembly;","const int assembly=0;",1).replacen("flat in int kind;","const int kind=3;",1);
                        if let Some(queue)=deferred357.as_mut(){
                            match Self::assemble354(gl,&v,&f){
                                Ok(stages)=>{queue.planned+=1;queue.todo.push_back(ParallelJob354{part:NONBATH509_KIND3.0,kind:NONBATH509_KIND3.1,safe328:false,kind_mask351:None,started:std::time::Instant::now(),stages,cache358:None});eprintln!("NONBATH509 queued material=(0,3) exact_current_H425=true native_quality_pending=true");}
                                Err(e)=>eprintln!("NONBATH509 stock material fallback assembly: {e}"),
                            }
                        }
                    }
                }
            }
            if parallel {
                Self::flush354(gl,&mut jobs354,&mut programs);
                if let Some(old)=old_threads354{gl.max_shader_compiler_threads(old);}
            }
            return programs;
        }
        if Group::combined(){
            let include_kitchen=std::env::var("OPENANI_QA_COMBINED_KITCHEN").as_deref()==Ok("on");
            let requested=[Some(Group::Sofa),Some(Group::HallFloor),None];
            let mut programs=Vec::new();
            for group in requested.into_iter().take(if include_kitchen{3}else{2}){
                if let Some(p)=Self::compile_kitchen_main_qa(gl,vert,frag,exact,group,true){
                    programs.push(p);
                }else{
                    for p in programs.drain(..){gl.delete_program(p.program);}
                    eprintln!("ASSEMBLY_COMBINED_QA fallback: expected program set did not link");
                    break;
                }
            }
            return programs;
        }
        Self::compile_kitchen_main_qa(gl,vert,frag,exact,Group::requested(),false).into_iter().collect()
    }

    unsafe fn compile_kitchen_main_qa(gl:&glow::Context,vert:&str,frag:&str,exact:bool,group:Option<interior::AssemblyMainQa>,combined:bool)->Option<KitchenMainQa>{
        if !cfg!(feature="room-dev"){return None;}
        let mode=std::env::var("OPENANI_QA_KITCHEN_MAIN").ok()?;
        if !combined && group.is_none() && std::env::var_os("OPENANI_QA_ASSEMBLY_GROUP").is_some(){
            eprintln!("ASSEMBLY_MAIN_QA fallback: unknown range group");
            return None;
        }
        let assembly=group.map_or(86,|g|g.assembly());
        if !matches!(mode.as_str(),"control"|"on") || !exact
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || (group.is_none() && std::env::var("OPENANI_QA_KITCHEN_DEPTH280").as_deref()!=Ok("on"))
            || std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()!=Ok("audited271")
            || ["OPENANI_QA_KITCHEN_ASSEMBLY281","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_STATIC_DIAG280",
                "OPENANI_QA_SHADOW_GATHER272","OPENANI_WC_RADIUS_PACKED"].iter().any(|k|std::env::var_os(k).is_some())
            || frag.matches("flat in int assembly;").count()!=1 {
            eprintln!("KITCHEN_MAIN_QA fallback: incompatible QA flags or GLSL pair");
            return None;
        }
        let on=mode=="on";
        let mut source=if on{frag.replacen("flat in int assembly;",&format!("const int assembly={assembly};"),1)}else{frag.to_owned()};
        let expected_kind=group.and_then(|g|g.kind());
        let kind=match std::env::var("OPENANI_QA_ASSEMBLY_KIND").as_deref(){
            Ok("both") if expected_kind.is_some() && source.matches("flat in int kind;").count()==1=>{
                if on { expected_kind }else{None}
            }
            Ok("assembly")|Err(_)=>None,
            _=>{eprintln!("ASSEMBLY_MAIN_QA fallback: kind flag needs exact single-kind group and shader anchor");return None;}
        };
        if let Some(k)=kind {
            source=source.replacen("flat in int kind;",&format!("const int kind={k};"),1);
        }
        let entry_coverage287=match std::env::var("OPENANI_QA_ENTRY_COVERAGE287").as_deref(){
            Err(_)=>None,
            Ok(arm @ ("control"|"fast")) if !combined && group==Some(interior::AssemblyMainQa::HallWall)
                && on && assembly==0 && kind==Some(51)
                && std::env::var("OPENANI_QA_ENTRY_WALL_COLOR286").as_deref()==Ok("on")
                && ["uniform float cardRadius;","uniform int bathMirrorMode;","bool editing=editBounds.z>editBounds.x;"]
                    .iter().all(|&anchor|source.matches(anchor).count()==1)=>{
                    // Do not delete discard instructions. Retain every shader branch,
                    // and specialize only three values already proven at draw time.
                    let fast=arm=="fast";
                    if fast {
                        source=source.replacen("uniform float cardRadius;","const float cardRadius=0.;",1)
                            .replacen("uniform int bathMirrorMode;","const int bathMirrorMode=0;",1)
                            .replacen("bool editing=editBounds.z>editBounds.x;","bool editing=false;",1);
                    }
                    eprintln!("ENTRY_COVERAGE287 source fast={fast} assembly=0 kind=51");
                    Some(fast)
                }
            _=>{eprintln!("ENTRY_COVERAGE287 fallback: uncertain fragment source or mode");return None;}
        };
        let link_start=std::time::Instant::now();
        match Self::program(gl,vert,&source){
            Ok(program)=>{
                if group.is_some(){eprintln!("ASSEMBLY_MAIN_QA linked part={assembly} literal={on} kind={kind:?} link_ms={:.3} source_bytes={}",link_start.elapsed().as_secs_f32()*1000.,source.len());}
                else{eprintln!("KITCHEN_MAIN_QA linked literal86={on}");}
                Some(KitchenMainQa{masked351:None,idle353:None,solid_part:None,group,program,uniforms:UniformCache::default(),on,entry_coverage287,kind_mask351:None})
            }
            Err(e)=>{eprintln!("KITCHEN_MAIN_QA fallback: {e}");None}
        }
    }

    fn swap_night282(&mut self) {
        if let Some(night)=self.night282.as_mut() {
            std::mem::swap(&mut self.program,&mut night.program);
            std::mem::swap(&mut self.uniforms,&mut night.uniforms);
            std::mem::swap(&mut self.depth_only,&mut night.depth_only);
            std::mem::swap(&mut self.base_samplers269,&mut night.samplers);
            std::mem::swap(&mut self.liquid_uniform_id127,&mut night.liquid);
        }
    }

    unsafe fn compile_night282(gl:&glow::Context,vert:&str,frag:&str,allow:bool,flavor:&'static str,depth_on:bool)->Option<Night282> {
        let (target,source_flavor)=if flavor=="indirect1"{(1,"indirect")}else{(0,flavor)}; match static_diag280::inject_target(frag,static_diag280::Mode::On,target,source_flavor)
            .and_then(|f|Self::program(gl,vert,&f))
        {
            Ok(program)=>{
                let depth_only=if depth_on {gl.get_uniform_location(program,"livingDepthOnly")}else{None};
                if depth_on && depth_only.is_none(){
                    gl.delete_program(program);
                    eprintln!("NIGHT282 fallback: candidate lacks exact depth control");
                    return None;
                }
                eprintln!("NIGHT282 cached candidate flavor={flavor} allow={allow}");
                Some(Night282{program:Some(program),uniforms:UniformCache::default(),depth_only,
                    samplers:false,liquid:None,allow,flavor})
            }
            Err(err)=>{eprintln!("NIGHT282 fallback: {err}");None}
        }
    }

    unsafe fn program(gl: &glow::Context, vertex: &str, fragment: &str) -> Result<glow::Program,String> {
        if overview_wc391_pair(vertex,fragment)==Some(false){
            use sha2::{Digest,Sha256};
            let requested=overview_wc391_mode();
            let supported=!gl.version().is_embedded
                && (gl.version().major>=4 && (gl.version().major>4 || gl.version().minor>=1)
                    || gl.supported_extensions().contains("GL_ARB_get_program_binary"))
                && gl.get_parameter_i32(glow::NUM_PROGRAM_BINARY_FORMATS)>0;
            if requested==2 && supported{
                if let Some(candidate)=wc_table371_source(fragment).filter(|s|
                    format!("{:x}",Sha256::digest(s.as_bytes()))==WC391_ON_RAW){
                    match Self::program_wc_raw(gl,vertex,&candidate){
                        Ok(p)=>{
                            let bits=wc_table371_uniforms(gl,p);
                            let il=wc_table371_il(gl,p);
                            if bits==Some(264) && il==Some((0,0)){
                                eprintln!("OVERVIEW_WC391 linked mode=2 program={p:?} raw={WC391_BASE_RAW} candidate={WC391_ON_RAW} exact_uniform_bits=264 preflow_lmem_mov=0 wc264_sequences=0");
                                return Ok(p);
                            }
                            #[cfg(all(target_os="windows",feature="room-dev"))] {domain521::detach(gl,p);assembly541::detach(gl,p);corridor553::detach(gl,p);bath555::detach(gl,p);bath574::detach(gl,p);wall595_link::detach(gl,p);tile597::detach(gl,p);kitchen556::detach(gl,p);}gl.delete_program(p);
                            eprintln!("OVERVIEW_WC391 fallback uniform/IL bits={bits:?} il={il:?}");
                        }
                        Err(e)=>eprintln!("OVERVIEW_WC391 fallback candidate link {e}"),
                    }
                }else{eprintln!("OVERVIEW_WC391 fallback changed exact WC anchors");}
            }else if requested==2{eprintln!("OVERVIEW_WC391 fallback unsupported binary IL");}
            let p=Self::program_wc_raw(gl,vertex,fragment)?;
            if requested==1 && wc_table371_il(gl,p)==Some((264,1)){
                eprintln!("OVERVIEW_WC391 linked mode=1 program={p:?} raw={WC391_BASE_RAW} exact_uniform_bits=0 preflow_lmem_mov=264 wc264_sequences=1");
            }else if requested==1{eprintln!("OVERVIEW_WC391 fallback control not actually paid");}
            return Ok(p);
        }
        let wcmode=wc_table371_mode();
        if wcmode!=0 && fragment.contains("wcRim258("){
            use sha2::{Digest,Sha256};
            let identity=format!("{:x}",Sha256::digest(fragment.as_bytes()));
            let supported=!gl.version().is_embedded
                && (gl.version().major>=4 && (gl.version().major>4 || gl.version().minor>=1)
                    || gl.supported_extensions().contains("GL_ARB_get_program_binary"))
                && gl.get_parameter_i32(glow::NUM_PROGRAM_BINARY_FORMATS)>0;
            if !supported{
                eprintln!("WC_TABLE371 fallback unsupported program binary source_sha={identity}");
                return Self::program_wc_raw(gl,vertex,fragment);
            }
            if wcmode==2{
                if let Some(candidate)=wc_table371_source(fragment){
                    match Self::program_wc_raw(gl,vertex,&candidate){
                        Ok(program)=>{
                            let readback=wc_table371_uniforms(gl,program);
                            let il=wc_table371_il(gl,program);
                            if let (Some(bits),Some((prefix,0)))=(readback,il){
                                eprintln!("WC_TABLE371 linked mode=on program={program:?} source_sha={identity} candidate_sha={:x} exact_uniform_bits={bits} table_inactive={} preflow_lmem_mov={prefix} wc264_sequences=0",
                                    Sha256::digest(candidate.as_bytes()),bits==0);
                                return Ok(program);
                            }
                            #[cfg(all(target_os="windows",feature="room-dev"))] {domain521::detach(gl,program);assembly541::detach(gl,program);corridor553::detach(gl,program);bath555::detach(gl,program);bath574::detach(gl,program);wall595_link::detach(gl,program);tile597::detach(gl,program);mirror598::detach(gl,program);kitchen556::detach(gl,program);}gl.delete_program(program);
                            eprintln!("WC_TABLE371 fallback uniform or IL proof missing source_sha={identity} readback={readback:?} il={il:?}");
                        }
                        Err(e)=>eprintln!("WC_TABLE371 fallback candidate link source_sha={identity}: {e}"),
                    }
                }else{eprintln!("WC_TABLE371 fallback changed source anchors source_sha={identity}");}
            }
            let program=Self::program_wc_raw(gl,vertex,fragment)?;
            if let Some((prefix,wc))=wc_table371_il(gl,program){
                eprintln!("WC_TABLE371 linked mode=control_or_fallback program={program:?} source_sha={identity} preflow_lmem_mov={prefix} wc264_sequences={wc}");
            }else{eprintln!("WC_TABLE371 fallback missing driver IL source_sha={identity}");}
            return Ok(program);
        }
        // Late/local: never participate in raw shader hash gates or move an extension.
        // Unless specifically enabled, use the identical legacy source and linker.
        const OLD:&str=r###"const float wcRadius258[256]=float[256](0.070254, 0.071437, 0.074778, 0.080165, 0.087034, 0.094248, 0.099506, 0.101318, 0.101074, 0.101309, 0.099489, 0.094229, 0.087018, 0.080159, 0.074771, 0.071436, 0.070254, 0.071425, 0.074683, 0.079966, 0.086701, 0.093720, 0.098810, 0.100524, 0.100259, 0.100515, 0.098793, 0.093700, 0.086685, 0.079955, 0.074676, 0.071425, 0.088844, 0.090647, 0.095620, 0.103751, 0.114606, 0.126770, 0.136725, 0.140927, 0.141000, 0.140927, 0.136725, 0.126770, 0.114606, 0.103751, 0.095620, 0.090647, 0.088844, 0.089896, 0.093358, 0.098978, 0.105999, 0.113225, 0.118174, 0.119500, 0.119000, 0.119500, 0.118174, 0.113225, 0.105999, 0.098978, 0.093358, 0.089896, 0.104687, 0.106860, 0.112763, 0.122406, 0.135098, 0.149149, 0.160460, 0.164997, 0.165015, 0.165036, 0.160482, 0.149236, 0.135169, 0.122420, 0.112781, 0.106864, 0.104683, 0.105806, 0.109521, 0.115615, 0.123139, 0.130525, 0.135282, 0.136319, 0.135574, 0.136322, 0.135309, 0.130573, 0.123223, 0.115655, 0.109560, 0.105812, 0.118459, 0.120961, 0.127687, 0.138642, 0.152970, 0.168670, 0.181099, 0.185955, 0.185897, 0.185985, 0.181119, 0.168738, 0.153022, 0.138653, 0.127701, 0.120965, 0.118455, 0.119641, 0.123591, 0.130084, 0.138044, 0.145543, 0.150138, 0.150906, 0.149985, 0.150908, 0.150188, 0.145609, 0.138105, 0.130132, 0.123622, 0.119643, 0.131543, 0.134358, 0.141864, 0.154067, 0.169950, 0.187215, 0.200708, 0.205865, 0.205735, 0.205872, 0.200723, 0.187231, 0.169962, 0.154075, 0.141867, 0.134359, 0.131542, 0.132749, 0.136956, 0.143830, 0.152223, 0.159810, 0.164250, 0.164733, 0.163677, 0.164737, 0.164262, 0.159826, 0.152238, 0.143841, 0.136964, 0.132752, 0.141021, 0.144000, 0.152001, 0.164988, 0.182001, 0.200540, 0.215100, 0.220742, 0.220615, 0.220714, 0.215091, 0.200476, 0.181952, 0.164980, 0.151990, 0.143998, 0.141024, 0.142436, 0.147166, 0.154890, 0.164337, 0.173178, 0.178533, 0.179361, 0.178257, 0.179360, 0.178500, 0.173119, 0.164300, 0.154844, 0.147136, 0.142434, 0.148042, 0.151101, 0.159418, 0.172924, 0.190725, 0.210265, 0.225841, 0.231980, 0.231923, 0.231977, 0.225834, 0.210258, 0.190720, 0.172920, 0.159417, 0.151101, 0.148043, 0.149656, 0.154983, 0.163630, 0.174299, 0.184707, 0.191372, 0.192784, 0.191718, 0.192782, 0.191367, 0.184700, 0.174292, 0.163625, 0.154979, 0.149655, 0.161114, 0.164283, 0.173059, 0.187047, 0.205497, 0.225284, 0.240662, 0.246459, 0.246000, 0.246461, 0.240665, 0.225287, 0.205500, 0.187049, 0.173060, 0.164284, 0.161114, 0.163108, 0.169488, 0.179580, 0.191960, 0.204379, 0.212482, 0.214340, 0.213294, 0.214341, 0.212483, 0.204380, 0.191963, 0.179580, 0.169490, 0.163109);
float wcRim258(float y,float a){
    float u=fract(a*.159154943+1.)*32.;
    int i=int(floor(u));int j=(i+1)%32;
    int k=0;
    for(int z=1;z<7;++z) if(y>=wcHeight258[z]) k=z;
    float w=clamp((y-wcHeight258[k])/(wcHeight258[k+1]-wcHeight258[k]),0.,1.);
    return mix(mix(wcRadius258[k*32+i],wcRadius258[k*32+j],fract(u)),
               mix(wcRadius258[(k+1)*32+i],wcRadius258[(k+1)*32+j],fract(u)),w);
}"###;
        const NEW:&str=r###"uniform vec4 wcRadiusPacked258[64];
float wcRadiusFetch258(int index){
    return wcRadiusPacked258[index / 4][index % 4];
}
float wcRim258(float y,float a){
    float u=fract(a*.159154943+1.)*32.;
    int i=int(floor(u));int j=(i+1)%32;
    int k=0;
    for(int z=1;z<7;++z) if(y>=wcHeight258[z]) k=z;
    float w=clamp((y-wcHeight258[k])/(wcHeight258[k+1]-wcHeight258[k]),0.,1.);
    return mix(mix(wcRadiusFetch258(k*32+i),wcRadiusFetch258(k*32+j),fract(u)),
               mix(wcRadiusFetch258((k+1)*32+i),wcRadiusFetch258((k+1)*32+j),fract(u)),w);
}"###;
        const DATA:[f32;256]=[
            0.070254, 0.071437, 0.074778, 0.080165, 0.087034, 0.094248, 0.099506, 0.101318,
            0.101074, 0.101309, 0.099489, 0.094229, 0.087018, 0.080159, 0.074771, 0.071436,
            0.070254, 0.071425, 0.074683, 0.079966, 0.086701, 0.093720, 0.098810, 0.100524,
            0.100259, 0.100515, 0.098793, 0.093700, 0.086685, 0.079955, 0.074676, 0.071425,
            0.088844, 0.090647, 0.095620, 0.103751, 0.114606, 0.126770, 0.136725, 0.140927,
            0.141000, 0.140927, 0.136725, 0.126770, 0.114606, 0.103751, 0.095620, 0.090647,
            0.088844, 0.089896, 0.093358, 0.098978, 0.105999, 0.113225, 0.118174, 0.119500,
            0.119000, 0.119500, 0.118174, 0.113225, 0.105999, 0.098978, 0.093358, 0.089896,
            0.104687, 0.106860, 0.112763, 0.122406, 0.135098, 0.149149, 0.160460, 0.164997,
            0.165015, 0.165036, 0.160482, 0.149236, 0.135169, 0.122420, 0.112781, 0.106864,
            0.104683, 0.105806, 0.109521, 0.115615, 0.123139, 0.130525, 0.135282, 0.136319,
            0.135574, 0.136322, 0.135309, 0.130573, 0.123223, 0.115655, 0.109560, 0.105812,
            0.118459, 0.120961, 0.127687, 0.138642, 0.152970, 0.168670, 0.181099, 0.185955,
            0.185897, 0.185985, 0.181119, 0.168738, 0.153022, 0.138653, 0.127701, 0.120965,
            0.118455, 0.119641, 0.123591, 0.130084, 0.138044, 0.145543, 0.150138, 0.150906,
            0.149985, 0.150908, 0.150188, 0.145609, 0.138105, 0.130132, 0.123622, 0.119643,
            0.131543, 0.134358, 0.141864, 0.154067, 0.169950, 0.187215, 0.200708, 0.205865,
            0.205735, 0.205872, 0.200723, 0.187231, 0.169962, 0.154075, 0.141867, 0.134359,
            0.131542, 0.132749, 0.136956, 0.143830, 0.152223, 0.159810, 0.164250, 0.164733,
            0.163677, 0.164737, 0.164262, 0.159826, 0.152238, 0.143841, 0.136964, 0.132752,
            0.141021, 0.144000, 0.152001, 0.164988, 0.182001, 0.200540, 0.215100, 0.220742,
            0.220615, 0.220714, 0.215091, 0.200476, 0.181952, 0.164980, 0.151990, 0.143998,
            0.141024, 0.142436, 0.147166, 0.154890, 0.164337, 0.173178, 0.178533, 0.179361,
            0.178257, 0.179360, 0.178500, 0.173119, 0.164300, 0.154844, 0.147136, 0.142434,
            0.148042, 0.151101, 0.159418, 0.172924, 0.190725, 0.210265, 0.225841, 0.231980,
            0.231923, 0.231977, 0.225834, 0.210258, 0.190720, 0.172920, 0.159417, 0.151101,
            0.148043, 0.149656, 0.154983, 0.163630, 0.174299, 0.184707, 0.191372, 0.192784,
            0.191718, 0.192782, 0.191367, 0.184700, 0.174292, 0.163625, 0.154979, 0.149655,
            0.161114, 0.164283, 0.173059, 0.187047, 0.205497, 0.225284, 0.240662, 0.246459,
            0.246000, 0.246461, 0.240665, 0.225287, 0.205500, 0.187049, 0.173060, 0.164284,
            0.161114, 0.163108, 0.169488, 0.179580, 0.191960, 0.204379, 0.212482, 0.214340,
            0.213294, 0.214341, 0.212483, 0.204380, 0.191963, 0.179580, 0.169490, 0.163109,
        ];
        if std::env::var("OPENANI_WC_RADIUS_PACKED").as_deref()==Ok("1")
            && fragment.match_indices(OLD).count()==1 && !fragment.contains("wcRadiusPacked258")
        {
            let candidate=fragment.replacen(OLD,NEW,1);
            match Self::program_wc_raw(gl,vertex,&candidate) {
                Ok(program)=>{
                    let mut locations=Vec::with_capacity(64);
                    for i in 0..64 {
                        if let Some(loc)=gl.get_uniform_location(program,&format!("wcRadiusPacked258[{i}]")) {
                            locations.push(loc);
                        } else {break;}
                    }
                    if locations.len()==64 {
                        let previous=gl.get_parameter_program(glow::CURRENT_PROGRAM);
                        gl.use_program(Some(program));
                        coverage467::uniform_4_f32_slice(gl,program,locations.first(),&DATA);
                        gl.use_program(previous);
                        let uploaded=locations.iter().zip(DATA.chunks_exact(4)).all(|(loc,want)|{
                            let mut got=[0.0;4];
                            gl.get_uniform_f32(program,loc,&mut got);
                            got.iter().zip(want).all(|(a,b)|a.to_bits()==b.to_bits())
                        });
                        if uploaded {
                            eprintln!("WC_RADIUS_PACKED exact 256 fp32 radii");
                            return Ok(program);
                        }
                    }
                    #[cfg(all(target_os="windows",feature="room-dev"))] {domain521::detach(gl,program);assembly541::detach(gl,program);corridor553::detach(gl,program);bath555::detach(gl,program);bath574::detach(gl,program);wall595_link::detach(gl,program);tile597::detach(gl,program);mirror598::detach(gl,program);kitchen556::detach(gl,program);}gl.delete_program(program);
                    eprintln!("WC_RADIUS_PACKED fallback: incomplete or mismatched uniform upload");
                }
                Err(err)=>eprintln!("WC_RADIUS_PACKED fallback: {err}"),
            }
        }
        Self::program_wc_raw(gl,vertex,fragment)
    }

    unsafe fn assemble354(gl:&glow::Context,vertex:&str,fragment:&str)->Result<Vec<(u32,String)>,String> {
        let header = if gl.version().is_embedded {
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
        } else { "#version 330 core\n" };
        let injected298=if hall_bounds298::supported(gl){hall_bounds298::inject(fragment)}else{None};
        let fragment=injected298.as_deref().unwrap_or(fragment);
        let injected324=preshader324::inject(fragment);
        let fragment=injected324.as_deref().unwrap_or(fragment);
        let injected327=cost327::inject(fragment);
        let fragment=injected327.as_ref().map(|(src,_)|src.as_str()).unwrap_or(fragment);
        let shared=include_str!("living.glsl");
        let mut p_circuit=if fragment.contains(static_diag280::CIRCUITZERO_TAG) {
            Some(static_diag280::circuitzero_prelude(shared)?)
        }else{None};
        let masked_fragment351=if let Some(tag)=fragment.lines().last().and_then(|line|line.strip_prefix("// MASK351 ZERO=")){
            let mask=tag.parse::<u8>().map_err(|_|"MASK351 malformed tag".to_owned())?;
            if mask351_mode()!=mask || !matches!(mask,14|15) || p_circuit.is_some()
                || injected327.is_some() || injected324.is_some() || injected298.is_some(){
                return Err("MASK351 incompatible flags or shader tag".into());
            }
            let (f,nf)=mask351_rewrite(fragment,mask)?;
            let (p,np)=mask351_rewrite(shared,mask)?;
            p_circuit=Some(p);
            eprintln!("MASK351 source zero_mask={mask} fragment_refs={nf} prelude_refs={np}");
            Some(f)
        }else{None};
        // Consume the 9999-only marker on the last source, before program cache.
        let paired_fragment353=if fragment.lines().last()==Some(PAIRED353_TAG){
            if !paired353_on() || gl.version().is_embedded || p_circuit.is_some()
                || injected327.is_some() || injected324.is_some() || injected298.is_some()
                || masked_fragment351.is_some(){
                return Err("PAIRED353 conflicting late shader injection".into());
            }
            let result=paired353_rewrite(fragment,shared)?;
            eprintln!("PAIRED353 source main hall paired diffuse/spec exact four fixtures");
            Some(result)
        }else{None};
        let fragment=paired_fragment353.as_deref().unwrap_or(fragment);
        let fragment=masked_fragment351.as_deref().unwrap_or(fragment);
        let support_fragment353=if fragment.matches("// OPENANI_SUPPORT353 spec").count()==1
            && std::env::var("OPENANI_QA_SPEC_SUPPORT353").as_deref()==Ok("spec"){
            const OLD:&str=r#"    vec3 halfVector=viewDir+lightDir;
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));"#;
            const NEW:&str=r#"    vec3 halfVector=viewDir+lightDir;
    // The original first specular smoothstep starts at .952.
    // sqrt(.90)=.948683..., so this conservative squared test has
    // substantial FP32 slack. All old operations must remain finite.
    float halfSq353=dot(halfVector,halfVector);
    float halfDot353=dot(normal,halfVector);
    if(halfSq353>=0. && halfSq353<=16. && abs(halfDot353)<=8. && abs(facing)<=2.
       && (halfDot353<=0. || halfDot353*halfDot353<.90*max(halfSq353,1.e-6))) return 0.;
    // Original arithmetic, including operation order, for every non-rejected fragment.
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));"#;
            if fragment.matches("float glint(vec3 normal,vec3 viewDir,vec3 lightDir){").count()==1
                && fragment.matches(OLD).count()==1
                && fragment.matches("return (.24*smoothstep(.952,.965,shine)+.26*smoothstep(.99,.996,shine))*smoothstep(-.03,.12,facing);").count()==1
            {
                eprintln!("SUPPORT353 source mode=spec anchors=3");
                Some(fragment.replacen(OLD,NEW,1))
            }else{
                eprintln!("SUPPORT353 fallback: glint source changed");None
            }
        }else{None};
        let fragment=support_fragment353.as_deref().unwrap_or(fragment);
        if fragment.matches("// OPENANI_SUPPORT353 pendant").count()==1
            && std::env::var("OPENANI_QA_SPEC_SUPPORT353").as_deref()==Ok("pendant"){
            use sha2::{Digest,Sha256};
            // Verify the exact, unmodified shared prelude too. This shader
            // never changes the separate actor-lighting source file on disk.
            const SHARED_SHA:&str="b0b9329a9ee22154cf1a38c61e10f38ba7085b4f155403f737dbc01c5ee64551";
            const OLD:&str=r#"float pendant(vec3 d,vec3 n){
    float r2=dot(d,d);
    float nd=dot(n,d)*inversesqrt(max(r2,.0001));
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    return band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
}"#;
            const NEW:&str=r#"float pendant(vec3 d,vec3 n){
    // Authored vertical support is exactly zero below -.36.
    // Finite bounded inputs guarantee the old numerator and divisor
    // were finite and the divisor strictly positive. NaN/Inf/unknown
    // inputs fail the guard and use the original function.
    if(d.y<-.361 && all(lessThanEqual(abs(d),vec3(64.))) && all(lessThanEqual(abs(n),vec3(2.)))) return 0.;
    float r2=dot(d,d);
    float nd=dot(n,d)*inversesqrt(max(r2,.0001));
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    return band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
}"#;
            if p_circuit.is_none() && format!("{:x}",Sha256::digest(shared.as_bytes()))==SHARED_SHA
                && shared.matches(OLD).count()==1{
                p_circuit=Some(shared.replacen(OLD,NEW,1));
                eprintln!("SUPPORT353 source mode=pendant anchors=1");
            }else{eprintln!("SUPPORT353 fallback: shared lighting prelude changed or mixed mode");}
        }
        if injected298.is_some() || injected324.is_some() || injected327.is_some()
            || masked_fragment351.is_some() || paired_fragment353.is_some()
            || support_fragment353.is_some() || p_circuit.is_some() {
            return Err("PARALLEL354 incompatible assembled source".into());
        }
        let mut stages=Vec::with_capacity(2);
        for (kind,src) in [(glow::VERTEX_SHADER,vertex),(glow::FRAGMENT_SHADER,fragment)] {
            let final_source=final_stage358(header,kind,src,p_circuit.as_deref().unwrap_or(shared));
            source354(kind,&final_source);
            stages.push((kind,final_source));
        }
        Ok(stages)
    }
    unsafe fn flush354(gl:&glow::Context,jobs:&mut Vec<ParallelJob354>,programs:&mut Vec<KitchenMainQa>){
        if jobs.is_empty(){return;}
        use std::time::{Instant,Duration};
        let begin=Instant::now();
        let mut pending=Vec::with_capacity(jobs.len());
        for job in jobs.drain(..){
            let mut p=ParallelPending354{job,program:None,shaders:Vec::with_capacity(2),error:None};
            match gl.create_program(){
                Ok(program)=>{
                    p.program=Some(program);
                    for (kind,src) in &p.job.stages{
                        match gl.create_shader(*kind){
                            Ok(s)=>{gl.shader_source(s,src);gl.compile_shader(s);gl.attach_shader(program,s);p.shaders.push(s);}
                            Err(e)=>{p.error=Some(e);break;}
                        }
                    }
                }
                Err(e)=>p.error=Some(e),
            }
            pending.push(p);
        }
        let deadline=Instant::now()+Duration::from_secs(120);
        while pending.iter().filter(|p|p.error.is_none()).any(|p|p.shaders.iter().any(|&s|!gl.get_shader_completion_status(s))){
            if Instant::now()>=deadline{break;}
            std::thread::sleep(Duration::from_millis(2));
        }
        for p in pending.iter_mut().filter(|p|p.error.is_none()){
            for &s in &p.shaders{
                if !gl.get_shader_completion_status(s){p.error=Some("PARALLEL354 shader completion timeout".into());break;}
                if !gl.get_shader_compile_status(s){p.error=Some(gl.get_shader_info_log(s));break;}
            }
        }
        let compile_ms=begin.elapsed().as_secs_f32()*1000.;
        let link_begin=Instant::now();
        for p in pending.iter().filter(|p|p.error.is_none()){gl.link_program(p.program.unwrap());}
        let deadline=Instant::now()+Duration::from_secs(120);
        while pending.iter().filter(|p|p.error.is_none()).any(|p|!gl.get_program_completion_status(p.program.unwrap())){
            if Instant::now()>=deadline{break;}
            std::thread::sleep(Duration::from_millis(2));
        }
        for p in pending.iter_mut().filter(|p|p.error.is_none()){
            let program=p.program.unwrap();
            if !gl.get_program_completion_status(program){p.error=Some("PARALLEL354 program completion timeout".into());}
            else if !gl.get_program_link_status(program){p.error=Some(gl.get_program_info_log(program));}
        }
        let link_ms=link_begin.elapsed().as_secs_f32()*1000.;
        eprintln!("PARALLEL354 batch jobs={} compile_ms={compile_ms:.2} link_ms={link_ms:.2} elapsed_ms={:.2}",
            pending.len(),begin.elapsed().as_secs_f32()*1000.);
        for mut p in pending{
            let part=p.job.part;let kind=p.job.kind;
            if let Some(program)=p.program{
                // Keep attachments as stock: mark stage delete, actual free on program deletion.
                for shader in p.shaders.drain(..){gl.delete_shader(shader);}
                if let Some(err)=p.error{
                    eprintln!("SOLID_SHADER fallback part={part} kind={kind}: {err}");#[cfg(all(target_os="windows",feature="room-dev"))] {domain521::detach(gl,program);assembly541::detach(gl,program);corridor553::detach(gl,program);bath555::detach(gl,program);bath574::detach(gl,program);wall595_link::detach(gl,program);tile597::detach(gl,program);mirror598::detach(gl,program);kitchen556::detach(gl,program);}gl.delete_program(program);
                }else{
                    eprintln!("SOLID_SHADER part={part} kind={kind} link_ms={:.2} PARALLEL354 shared_batch=true",p.job.started.elapsed().as_secs_f32()*1000.);
                    if p.job.safe328{eprintln!("EARLY328 linked part={part} kind={kind}");}
                    programs.push(KitchenMainQa{masked351:None,idle353:None,solid_part:Some((part,kind)),group:None,
                        program,uniforms:UniformCache::default(),on:true,entry_coverage287:None,kind_mask351:p.job.kind_mask351});
                }
            }else{eprintln!("SOLID_SHADER fallback part={part} kind={kind}: {}",p.error.as_deref().unwrap_or("PARALLEL354 no program"));}
        }
    }
    unsafe fn program_wc_raw(gl: &glow::Context, vertex: &str, fragment: &str) -> Result<glow::Program,String> {
        let wc391=overview_wc391_pair(vertex,fragment);
        let header = if gl.version().is_embedded {
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
        } else { "#version 330 core\n" };
        let injected298=if hall_bounds298::supported(gl){hall_bounds298::inject(fragment)}else{None};
        let fragment=injected298.as_deref().unwrap_or(fragment);
        let injected324=preshader324::inject(fragment);
        let fragment=injected324.as_deref().unwrap_or(fragment);
        let injected327=cost327::inject(fragment);
        let fragment=injected327.as_ref().map(|(src,_)|src.as_str()).unwrap_or(fragment);
        let shared=include_str!("living.glsl");
        let mut p_circuit=if fragment.contains(static_diag280::CIRCUITZERO_TAG) {
            Some(static_diag280::circuitzero_prelude(shared)?)
        }else{None};
        let masked_fragment351=if let Some(tag)=fragment.lines().last().and_then(|line|line.strip_prefix("// MASK351 ZERO=")){
            let mask=tag.parse::<u8>().map_err(|_|"MASK351 malformed tag".to_owned())?;
            if mask351_mode()!=mask || !matches!(mask,14|15) || p_circuit.is_some()
                || injected327.is_some() || injected324.is_some() || injected298.is_some(){
                return Err("MASK351 incompatible flags or shader tag".into());
            }
            let (f,nf)=mask351_rewrite(fragment,mask)?;
            let (p,np)=mask351_rewrite(shared,mask)?;
            p_circuit=Some(p);
            eprintln!("MASK351 source zero_mask={mask} fragment_refs={nf} prelude_refs={np}");
            Some(f)
        }else{None};
        // Consume the 9999-only marker on the last source, before program cache.
        let paired_fragment353=if fragment.lines().last()==Some(PAIRED353_TAG){
            if !paired353_on() || gl.version().is_embedded || p_circuit.is_some()
                || injected327.is_some() || injected324.is_some() || injected298.is_some()
                || masked_fragment351.is_some(){
                return Err("PAIRED353 conflicting late shader injection".into());
            }
            let result=paired353_rewrite(fragment,shared)?;
            eprintln!("PAIRED353 source main hall paired diffuse/spec exact four fixtures");
            Some(result)
        }else{None};
        let fragment=paired_fragment353.as_deref().unwrap_or(fragment);
        let fragment=masked_fragment351.as_deref().unwrap_or(fragment);
        let support_fragment353=if fragment.matches("// OPENANI_SUPPORT353 spec").count()==1
            && std::env::var("OPENANI_QA_SPEC_SUPPORT353").as_deref()==Ok("spec"){
            const OLD:&str=r#"    vec3 halfVector=viewDir+lightDir;
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));"#;
            const NEW:&str=r#"    vec3 halfVector=viewDir+lightDir;
    // The original first specular smoothstep starts at .952.
    // sqrt(.90)=.948683..., so this conservative squared test has
    // substantial FP32 slack. All old operations must remain finite.
    float halfSq353=dot(halfVector,halfVector);
    float halfDot353=dot(normal,halfVector);
    if(halfSq353>=0. && halfSq353<=16. && abs(halfDot353)<=8. && abs(facing)<=2.
       && (halfDot353<=0. || halfDot353*halfDot353<.90*max(halfSq353,1.e-6))) return 0.;
    // Original arithmetic, including operation order, for every non-rejected fragment.
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));"#;
            if fragment.matches("float glint(vec3 normal,vec3 viewDir,vec3 lightDir){").count()==1
                && fragment.matches(OLD).count()==1
                && fragment.matches("return (.24*smoothstep(.952,.965,shine)+.26*smoothstep(.99,.996,shine))*smoothstep(-.03,.12,facing);").count()==1
            {
                eprintln!("SUPPORT353 source mode=spec anchors=3");
                Some(fragment.replacen(OLD,NEW,1))
            }else{
                eprintln!("SUPPORT353 fallback: glint source changed");None
            }
        }else{None};
        let fragment=support_fragment353.as_deref().unwrap_or(fragment);
        if fragment.matches("// OPENANI_SUPPORT353 pendant").count()==1
            && std::env::var("OPENANI_QA_SPEC_SUPPORT353").as_deref()==Ok("pendant"){
            use sha2::{Digest,Sha256};
            // Verify the exact, unmodified shared prelude too. This shader
            // never changes the separate actor-lighting source file on disk.
            const SHARED_SHA:&str="b0b9329a9ee22154cf1a38c61e10f38ba7085b4f155403f737dbc01c5ee64551";
            const OLD:&str=r#"float pendant(vec3 d,vec3 n){
    float r2=dot(d,d);
    float nd=dot(n,d)*inversesqrt(max(r2,.0001));
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    return band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
}"#;
            const NEW:&str=r#"float pendant(vec3 d,vec3 n){
    // Authored vertical support is exactly zero below -.36.
    // Finite bounded inputs guarantee the old numerator and divisor
    // were finite and the divisor strictly positive. NaN/Inf/unknown
    // inputs fail the guard and use the original function.
    if(d.y<-.361 && all(lessThanEqual(abs(d),vec3(64.))) && all(lessThanEqual(abs(n),vec3(2.)))) return 0.;
    float r2=dot(d,d);
    float nd=dot(n,d)*inversesqrt(max(r2,.0001));
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    return band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
}"#;
            if p_circuit.is_none() && format!("{:x}",Sha256::digest(shared.as_bytes()))==SHARED_SHA
                && shared.matches(OLD).count()==1{
                p_circuit=Some(shared.replacen(OLD,NEW,1));
                eprintln!("SUPPORT353 source mode=pendant anchors=1");
            }else{eprintln!("SUPPORT353 fallback: shared lighting prelude changed or mixed mode");}
        }
        let shared_final358=p_circuit.as_deref().unwrap_or(shared);
        let stages358=[(glow::VERTEX_SHADER,final_stage358(header,glow::VERTEX_SHADER,vertex,shared_final358)),
            (glow::FRAGMENT_SHADER,final_stage358(header,glow::FRAGMENT_SHADER,fragment,shared_final358))];
        let wc391_final=if let Some(on)=wc391{
            use sha2::{Digest,Sha256};
            let raw=if on{WC391_ON_RAW}else{WC391_BASE_RAW};
            let valid=header=="#version 330 core\n"
                && format!("{:x}",Sha256::digest(fragment.as_bytes()))==raw
                && format!("{:x}",Sha256::digest(shared_final358.as_bytes()))=="b0b9329a9ee22154cf1a38c61e10f38ba7085b4f155403f737dbc01c5ee64551";
            if valid{
                Some((on,format!("{:x}",Sha256::digest(stages358[0].1.as_bytes())),
                         format!("{:x}",Sha256::digest(stages358[1].1.as_bytes()))))
            }else{
                eprintln!("OVERVIEW_WC391 fallback final source/injection mismatch");
                if on{return Err("WC391 candidate final-source gate".into());}
                None
            }
        }else{None};
        geometry_weld377::check_final(&stages358[0].1,&stages358[1].1)?;
        #[cfg(all(target_os="windows",feature="room-dev"))] let bath555_capture=bath555::capture(&stages358,header,vertex,fragment,shared_final358);
        #[cfg(all(target_os="windows",feature="room-dev"))] let mirror558_capture=mirror558::capture(&stages358);
        #[cfg(all(target_os="windows",feature="room-dev"))] let mirror598_capture=mirror598::capture(&stages358);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let oracle_source_ok462=uniform_depth367_sample::source_ok462(&stages358);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let coverage_stages466=if uniform_depth367_sample::coverage466_enabled(){Some(stages358.clone())}else{None};
        #[cfg(all(target_os="windows",feature="room-dev"))] let domain521_stages=if domain521::enabled()||assembly541::enabled(){Some(stages358.clone())}else{None};
        let cache335=if geometry_weld377::mode()?!=0{None}else if async_cache358_on(){
            cache_key358(gl,&stages358[0].1,&stages358[1].1)
        }else{
            program_cache335::key(gl,&[header,vertex,fragment,shared_final358])
        };
        if wc391_final.as_ref().is_some_and(|(on,_,_)|*on) && cache335.is_none(){
            return Err("WC391 candidate requires exact final source cache key".into());
        }
        if let Some(k)=cache335.as_ref(){if let Some(program)=time_call358(None,"sync_cache_load",true,||{#[cfg(all(target_os="windows",feature="room-dev"))] {bath574::stock_or_original(gl,k,&stages358)} #[cfg(not(all(target_os="windows",feature="room-dev")))] {program_cache335::load(gl,k)}}){
            #[cfg(all(target_os="windows",feature="room-dev"))] if bath555_capture{bath555::stock_link(gl,program,true);}
            #[cfg(all(target_os="windows",feature="room-dev"))] if mirror558_capture{mirror558::stock_link(gl,program,true);}
        #[cfg(all(target_os="windows",feature="room-dev"))] mirror598::install(gl,program,mirror598_capture);
            if let Some((on,vs,fs))=wc391_final.as_ref(){let key=program_cache335::digest391(k);eprintln!("OVERVIEW_WC391 final program={program:?} candidate={on} cache_hit=true key={key} vs={vs} fs={fs}");}
            #[cfg(all(target_os="windows",feature="room-dev"))]
            {uniform_depth367_sample::certify462(program,oracle_source_ok462);if let Some(ref stages)=coverage_stages466{uniform_depth367_sample::certify466(gl,program,stages);}}
            #[cfg(all(target_os="windows",feature="room-dev"))] if let Some(ref stages)=domain521_stages{let _=domain521::install_exact(gl,program,&stages[0].1,&stages[1].1);assembly541::install_cached(gl,program,&stages[0].1,&stages[1].1);}
            return Ok(program);
        }}

        #[cfg(all(target_os="windows",feature="room-dev"))]
        if ordinary478_guard::radical501_proof_allowed(){
            eprintln!("RADICAL504 synchronous warm cache miss; no_source_compile=true");
            return Err("RADICAL504 required exact warm program cache; no source compile".into());
        }
        let program = gl.create_program()?;
        if cache335.is_some() || wc_table371_mode()!=0{gl.program_binary_retrievable_hint(program,true);}
        for (kind,final_source354) in stages358 {
            let shader = gl.create_shader(kind).map_err(|e| { gl.delete_program(program); e })?;
            source354(kind,&final_source354);
            gl.shader_source(shader,&final_source354);
            let op=if kind==glow::VERTEX_SHADER{"sync_vertex_compile_submit"}else{"sync_fragment_compile_submit"};
            time_call358(None,op,true,||gl.compile_shader(shader));
            if !time_call358(None,"sync_shader_final_status",true,||gl.get_shader_compile_status(shader)) {
                let err = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                let file = if kind==glow::VERTEX_SHADER { "room.vert" } else { "room.frag" };
                return Err(format!("{file}: {err}"));
            }
            gl.attach_shader(program,shader);
            gl.delete_shader(shader);
        }
        time_call358(None,"sync_link_submit",true,||gl.link_program(program));
        if !time_call358(None,"sync_link_final_status",true,||gl.get_program_link_status(program)) {
            let err = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(err);
        }

        if let Some(k)=cache335.as_ref(){time_call358(None,"sync_cache_save",true,||program_cache335::save(gl,k,program));}
        #[cfg(all(target_os="windows",feature="room-dev"))] if bath555_capture{bath555::stock_link(gl,program,false);}
        #[cfg(all(target_os="windows",feature="room-dev"))] if mirror558_capture{mirror558::stock_link(gl,program,false);}
        #[cfg(all(target_os="windows",feature="room-dev"))] mirror598::install(gl,program,mirror598_capture);
        if let (Some((on,vs,fs)),Some(k))=(wc391_final.as_ref(),cache335.as_ref()){let key=program_cache335::digest391(k);eprintln!("OVERVIEW_WC391 final program={program:?} candidate={on} cache_hit=false key={key} vs={vs} fs={fs}");}
        if let Some((_,name))=injected327.as_ref(){eprintln!("COST327 linked counterfactual {name}");}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        {uniform_depth367_sample::certify462(program,oracle_source_ok462);if let Some(ref stages)=coverage_stages466{uniform_depth367_sample::certify466(gl,program,stages);}}
        #[cfg(all(target_os="windows",feature="room-dev"))] if let Some(ref stages)=domain521_stages{let _=domain521::install_exact(gl,program,&stages[0].1,&stages[1].1);assembly541::install_cached(gl,program,&stages[0].1,&stages[1].1);}
        Ok(program)
    }

    unsafe fn texture(gl: &glow::Context, image: image::RgbaImage, rug: bool, food_art: bool) -> Result<glow::Texture,String> {
        let resize377=InstallTrace377::begin("atlas_cpu_resize",None);
        let quality=match std::env::var("OPENANI_ROOM_TEXTURE_QUALITY").as_deref(){Ok("25")=>4, Ok("50")=>2, _=>1};
        let image=if quality>1 {image::imageops::resize(&image,(image.width()/quality).max(1),(image.height()/quality).max(1),image::imageops::FilterType::Triangle)} else {image};
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() {
            eprintln!("QA texture: {}x{}, divisor={quality}", image.width(),image.height());
        }
        drop(resize377);
        let texsetup377=InstallTrace377::begin("atlas_gl_setup_and_upload",None);
        let limit = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as u32;
        if image.width().max(image.height())>limit { return Err("Room texture exceeds the GPU limit".into()); }
        let atlas = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D,Some(atlas));
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,image.width() as i32,
            image.height() as i32,0,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(image.as_raw())));
        // Avoid averaging neighbouring print panels into the last mip levels.
        let levels=image.width().min(image.height()).max(1).ilog2();
        let last=if rug { levels } else if food_art { 4u32.saturating_sub((quality as u32).ilog2()).min(levels) } else { levels.saturating_sub(6) };
        if rug || food_art {
            gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE as i32);
        }
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAX_LEVEL,last as i32);
        drop(texsetup377);
        let mip377=InstallTrace377::begin("atlas_gl_mipmap",None);
        gl.generate_mipmap(glow::TEXTURE_2D);
        drop(mip377);
        let _after377=InstallTrace377::begin("atlas_gl_finish",None);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MIN_FILTER,glow::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAG_FILTER,glow::LINEAR as i32);
        if gl.supported_extensions().iter().any(|e| e.contains("texture_filter_anisotropic")) {
            let aniso=gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).clamp(1.,if food_art {1.} else if rug {8.} else {4.});
            gl.tex_parameter_f32(glow::TEXTURE_2D,glow::TEXTURE_MAX_ANISOTROPY_EXT,aniso);
        }
        gl.bind_texture(glow::TEXTURE_2D,None);
        Ok(atlas)
    }

    unsafe fn texture_rgb8(gl: &glow::Context, image: image::RgbImage, rug: bool, food_art: bool, digest:&str) -> Result<glow::Texture,String> {
        let resize377=InstallTrace377::begin("atlas_cpu_resize",None);
        let quality=match std::env::var("OPENANI_ROOM_TEXTURE_QUALITY").as_deref(){Ok("25")=>4, Ok("50")=>2, _=>1};
        if quality>1 {return Self::texture(gl,image::DynamicImage::ImageRgb8(image).into_rgba8(),rug,food_art);}
        if gl.get_parameter_i32(glow::PIXEL_UNPACK_BUFFER_BINDING)!=0 || gl.get_parameter_i32(glow::UNPACK_ROW_LENGTH)!=0
            || gl.get_parameter_i32(glow::UNPACK_SKIP_ROWS)!=0 || gl.get_parameter_i32(glow::UNPACK_SKIP_PIXELS)!=0{
            if atlas_rgb8_normal384()==2{
                eprintln!("ATLAS_NORMAL384 fallback late_unpack_state");
                return Self::texture(gl,image::DynamicImage::ImageRgb8(image).into_rgba8(),rug,food_art);
            }
            return Err("ATLAS_RGB8 unexpected GL unpack state".into());
        }
        let reference=if atlas_rgb8_mode()==2{Some(image::DynamicImage::ImageRgb8(image.clone()).into_rgba8())}else{None};
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() {
            eprintln!("QA texture: {}x{}, divisor={quality}", image.width(),image.height());
        }
        drop(resize377);
        let texsetup377=InstallTrace377::begin("atlas_gl_setup_and_upload",None);
        let limit = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as u32;
        if image.width().max(image.height())>limit { return Err("Room texture exceeds the GPU limit".into()); }
        let atlas = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D,Some(atlas));
        let alignment=gl.get_parameter_i32(glow::UNPACK_ALIGNMENT);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT,1);
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,image.width() as i32,
            image.height() as i32,0,glow::RGB,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(image.as_raw())));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT,alignment);
        // Avoid averaging neighbouring print panels into the last mip levels.
        let levels=image.width().min(image.height()).max(1).ilog2();
        let last=if rug { levels } else if food_art { 4u32.saturating_sub((quality as u32).ilog2()).min(levels) } else { levels.saturating_sub(6) };
        if rug || food_art {
            gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE as i32);
        }
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAX_LEVEL,last as i32);
        drop(texsetup377);
        let mip377=InstallTrace377::begin("atlas_gl_mipmap",None);
        gl.generate_mipmap(glow::TEXTURE_2D);
        drop(mip377);
        let _after377=InstallTrace377::begin("atlas_gl_finish",None);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MIN_FILTER,glow::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAG_FILTER,glow::LINEAR as i32);
        if gl.supported_extensions().iter().any(|e| e.contains("texture_filter_anisotropic")) {
            let aniso=gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).clamp(1.,if food_art {1.} else if rug {8.} else {4.});
            gl.tex_parameter_f32(glow::TEXTURE_2D,glow::TEXTURE_MAX_ANISOTROPY_EXT,aniso);
        }
        gl.bind_texture(glow::TEXTURE_2D,None);
        eprintln!("ATLAS_RGB8 upload sha={digest} format=RGBA8 width={} height={} client_bytes={} last_mip={last} unpack_restored={alignment}",image.width(),image.height(),image.as_raw().len());
        drop(_after377);
        if let Some(reference)=reference{
            use sha2::{Digest,Sha256};
            let expected=Sha256::digest(reference.as_raw());
            let w=reference.width();let h=reference.height();
            let old=match Self::texture(gl,reference,rug,food_art){Ok(old)=>old,Err(e)=>{gl.delete_texture(atlas);return Err(e);}};
            let result=Self::verify_atlas_rgb8_mips(gl,old,atlas,w,h,last,expected.as_slice(),digest);
            gl.delete_texture(old);
            if let Err(e)=result{gl.delete_texture(atlas);return Err(e);}
        }
        Ok(atlas)
    }

    // Verification only: compare every actual generated RGBA mip byte from the original
    // and candidate GL objects, plus level-zero CPU decoded reference hash.
    unsafe fn verify_atlas_rgb8_mips(gl:&glow::Context, old:glow::Texture, new:glow::Texture,
        w:u32,h:u32,last:u32,base_hash:&[u8],digest:&str)->Result<(),String>{
        use sha2::{Digest,Sha256};
        if gl.get_parameter_i32(glow::PIXEL_PACK_BUFFER_BINDING)!=0 || gl.get_parameter_i32(glow::PACK_ROW_LENGTH)!=0
            || gl.get_parameter_i32(glow::PACK_SKIP_ROWS)!=0 || gl.get_parameter_i32(glow::PACK_SKIP_PIXELS)!=0{
            return Err("ATLAS_RGB8 unexpected GL pack state".into());
        }
        if gl.get_error()!=glow::NO_ERROR{return Err("ATLAS_RGB8 unexpected pre-read GL error".into());}
        let old_alignment=gl.get_parameter_i32(glow::PACK_ALIGNMENT);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT,1);
        let result=(||{
            for level in 0..=last{
                let x=(w>>level).max(1);let y=(h>>level).max(1);
                let n=(x as usize).checked_mul(y as usize).and_then(|v|v.checked_mul(4)).ok_or("ATLAS_RGB8 size overflow")?;
                let mut a=vec![0xA5u8;n];let mut b=vec![0x5Au8;n];
                gl.bind_texture(glow::TEXTURE_2D,Some(old));
                gl.get_tex_image(glow::TEXTURE_2D,level as i32,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelPackData::Slice(Some(&mut a)));
                if gl.get_error()!=glow::NO_ERROR{return Err("ATLAS_RGB8 reference GL readback failure");}
                gl.bind_texture(glow::TEXTURE_2D,Some(new));
                gl.get_tex_image(glow::TEXTURE_2D,level as i32,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelPackData::Slice(Some(&mut b)));
                if gl.get_error()!=glow::NO_ERROR{return Err("ATLAS_RGB8 candidate GL readback failure");}
                if a!=b || a.chunks_exact(4).any(|p|p[3]!=255){return Err("ATLAS_RGB8 actual mip mismatch");}
                let hash=Sha256::digest(&a);
                if level==0 && hash.as_slice()!=base_hash{return Err("ATLAS_RGB8 decoded base vs GL readback mismatch");}
                eprintln!("ATLAS_RGB8 mip sha={digest} level={level} width={x} height={y} bytes={n} rgba_hash={hash:x} equal=true");
            }
            Ok(())
        })();
        gl.bind_texture(glow::TEXTURE_2D,None);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT,old_alignment);
        result.map_err(str::to_string)
    }

    unsafe fn install(&mut self, gl: &glow::Context, update: Update) -> Result<(),String> {
        let _install377=InstallTrace377::begin("total",None);
        let prep377=InstallTrace377::begin("cpu_plan",None);
        let shader_update357=update.shaders.is_some();
        // Stage every modified GL object before retiring any of the current frame's resources.
        let mut next = Self::default();
        let (mut new_solid_spans,prep_masks356)=if let Some((spans,masks))=update.startup356{
            (Some(spans),Some(masks))
        }else{(update.scene.as_ref().map(Mesh::plan_solid_spans),None)};
        let reuse_masks357=if scene_prep357_enabled(){
            update.scene.as_ref().zip(new_solid_spans.as_deref()).map(|(scene,spans)|
                prep_masks356.unwrap_or_else(||masks351(scene,spans)))
        }else{None};
        let weld377=geometry_weld377::mode()?;
        // Do not permit a mixed/reload pair to use an already welded VBO.
        if weld377!=0 && (update.shaders.is_some()||update.scene.is_some()){
            if !update.scene.as_ref().is_some_and(|s|s.exact_static280)
                || !update.shaders.as_ref().is_some_and(|(v,f)|geometry_weld377::raw_pair_ok(v,f)){
                return Err("WELD377 requires fresh exact scene and raw shader pair together".into());
            }
        }
        let fetch337=vertex_fetch337::requested();
        if fetch337 && update.shaders.as_ref().is_some_and(|(v,f)|!vertex_fetch337::shader_ok(v,f)){return Err("VERTEX_FETCH337 unexpected shader pair".into());}
        let remap337=fetch337 && update.shaders.as_ref().is_some_and(|(v,f)|vertex_fetch337::shader_ok(v,f));
        #[cfg(all(target_os="windows",feature="room-dev"))] if let Some((scene,spans))=update.scene.as_ref().zip(new_solid_spans.as_deref()){corridor553::raw(scene,spans,fetch337,weld377);}
        #[cfg(all(target_os="windows",feature="room-dev"))] if let Some((scene,spans))=update.scene.as_ref().zip(new_solid_spans.as_deref()){bath555::raw(scene,spans,fetch337,weld377);}
        #[cfg(all(target_os="windows",feature="room-dev"))] if let Some((scene,spans))=update.scene.as_ref().zip(new_solid_spans.as_deref()){kitchen556::raw(scene,spans,fetch337,weld377);}
        #[cfg(all(target_os="windows",feature="room-dev"))] if let Some(scene)=update.scene.as_ref(){mirror558::raw(scene,fetch337,weld377);}
        drop(prep377);
        let result = (|| {
            if let Some((vert,frag)) = update.shaders {
                let _shader377=InstallTrace377::begin("shader_setup_total",None);
                let link_solid_spans=new_solid_spans.as_deref().or_else(||self.mesh.as_ref().map(|m|m.solid_spans.as_slice()));
        let proof362=update.scene.as_ref().zip(new_solid_spans.as_deref())
            .map_or_else(||self.mesh.as_ref().map_or(0,|m|m.room_proof362),|(s,spans)|room_class362_proof(s,spans));
        let link_masks351=reuse_masks357.or(prep_masks356).unwrap_or_else(||update.scene.as_ref().zip(new_solid_spans.as_deref())
            .map_or([None;3],|(s,spans)|masks351(s,spans)));
                use sha2::{Digest,Sha256};
                let mode=std::env::var("OPENANI_ROOM_DEPTH_PREPASS").unwrap_or_default();
                let frag_id=format!("{:x}",Sha256::digest(frag.as_bytes()));
                #[cfg(feature="room-dev")]
                if let Ok(mode)=std::env::var("OPENANI_QA_STATIC_DIAG280"){
                    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
                        || frag_id!=static_diag280::FRAG
                        || format!("{:x}",Sha256::digest(vert.as_bytes()))!=static_diag280::VERT
                    {return Err("STATIC280 rejected non-QA run or raw shader pair mismatch".into());}
                    next.static_diag280=Some(match mode.as_str(){
                        "control"=>static_diag280::Mode::Control,
                        "on"=>static_diag280::Mode::On,
                        _=>return Err("STATIC280 args must be control or on".into()),
                    });
                }
                let gather272=if frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5" &&
                    format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f" {
                    shadow_gather272::mode(gl)
                }else{0};
                next.exact_samplers269=frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5" &&
                    format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f";
                next.wardrobe_pair273=next.exact_samplers269 && cfg!(feature="room-dev")
                    && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && std::env::var("OPENANI_QA_WARDROBE_OCCLUSION273").as_deref()==Ok("on");
                #[cfg(feature="room-dev")]
                {
                    next.slice_pair269=std::env::var("OPENANI_QA_SLICE269").as_deref()==Ok("on")
                        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                        && frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5"
                        && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f";
                    if next.slice_pair269{eprintln!("SLICE269 exact shader pair, main opaque only");}
                }
                next.exact_shadow269=frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5" &&
                    format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f";
                // Candidate SHA is an isolated dev-test override, never a blanket
                // depth approval. Remove the flag only after normal-depth A/B proof.
                let tv_depth_qa=cfg!(feature="room-dev")
                    && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && std::env::var_os("OPENANI_QA_TV_DEPTH120").is_some()
                    && matches!(frag_id.as_str(),"399ca89e756f6fa38a0074b3db7ca97daa27d17f41ee1dd6586c84dd9c8070dd" | "a3bd01f5f8524c8382acc7c77d86b1df6434d99a58418f5f7e05304d7be70330" | "94f7915e3f868989ad304f57efb350e599f51f6f60c28855eec277e5d62ae02f" | "7f1ee095e9e37bb0ebd1587b6373b6551f3c1ba2d56a70e50f2812cf46394ba5");
                let integrated122=frag_id=="a3bd01f5f8524c8382acc7c77d86b1df6434d99a58418f5f7e05304d7be70330" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="88f3556d1d965c3044de73ad087873e4eeab6b0630a9c25c12a6bbc69a16f4e8";
                let integrated123=matches!(frag_id.as_str(),"94f7915e3f868989ad304f57efb350e599f51f6f60c28855eec277e5d62ae02f" | "7f1ee095e9e37bb0ebd1587b6373b6551f3c1ba2d56a70e50f2812cf46394ba5") && format!("{:x}",Sha256::digest(vert.as_bytes()))=="88f3556d1d965c3044de73ad087873e4eeab6b0630a9c25c12a6bbc69a16f4e8";
                let integrated126=frag_id=="7f1ee095e9e37bb0ebd1587b6373b6551f3c1ba2d56a70e50f2812cf46394ba5" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f5c423fcbe4c594e78fff05843932941e833e9f793e400b1ef05139d4cdd7601";
                let integrated127=frag_id=="e380f6dc6ab55675fbf8a9d0796f24c7f8ad20c88ca8ae4e32d1ec38dcb7157f" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="3b7b2c52007d00c10ffe5065fef1c1e8e25131625cfbd8680984141d6ef5fad5";
                // 141 desk shaders need the same mirror/depth/hand features as the 132 scene.
                let integrated141=matches!((frag_id.as_str(),format!("{:x}",Sha256::digest(vert.as_bytes())).as_str()),
                    ("baf36fcc4f5b02c8a8e1be5187c36a75767fff62c3f0f6d452e79ffc31c95223","e4b8e3f5b350c2cd5fa43480d7b9662528028c0584eef90a5d8781127efbca72") |
                    ("671005acb185e916af78d2403e0697c4c98cd9d61692d0cb4b0a9ea11c4fa3b1","fd10f722b088c0db56c2f22fe1c2dacea3c8fe2d38f017cd6e2080cdfc0eac8e"));
                let pinned351=frag_id==static_diag280::FRAG
                    && format!("{:x}",Sha256::digest(vert.as_bytes()))==static_diag280::VERT;
                let requested359=preview_material359();
                let preview359=if pinned351 && next.exact_shadow269 && gather272==0
                    && update.scene.as_ref().is_some_and(|s|s.exact_static280)
                    && new_solid_spans.as_ref().is_some_and(|spans|!spans.is_empty()){
                    requested359
                }else{PreviewMaterial359::Off};
                if requested359!=PreviewMaterial359::Off{
                    eprintln!("PREVIEW359 request={requested359:?} approved={preview359:?} raw_pair={pinned351} fresh_exact_scene={}",
                        update.scene.as_ref().is_some_and(|s|s.exact_static280));
                }
                let bedroom_depth=mode=="bedroom" && (integrated127 || integrated141 || integrated126 || integrated123 || integrated122 || tv_depth_qa || matches!(frag_id.as_str(),"e07702c761fc9fdbbacb6329f26dbabedda707313e510c125bdd3854a272062f" | "2a3304e8925ca3426595ff31f74b2582231e6cb9dd7a608f3886c12e54c59962" | "ed718d5f2ffeb0ae93ad10a3927b40762ccb8f4c52b6bdfef5c939a679f20b6c" | "480ab725c7287ab14de52a17314260ac51242af3061d5abbaabbe5233bb58815" | "28796ecb9c07a60bebca49c11b28ad3926580bc8be7101f80e50b306e7d24495" | "b8c11ce7af7a557c85f2eee5b079f80ec503f329a8506350f1225aec3bf6cf01" | "937d89320332e8640229b47a2ac6eae029d8e34bad88a37358ea4691ced33edc" | "b2bb0f63784a04688c310ea3f8ef11a979df37d9f37ffc0b98dd2c55dcbbff4a" | "6142bf40b2a372ef656f2e612b6bffb4382a81f27e6b24894b5f4941826267ae" | "602bf668f9ba5e4d87dee85cd8098a74694d8e5512a9c6e2e7e2ba71e31dac49" | "8226bf46eb02a7ba65e409346eca0be4dc90ac121f1d6b43ba1b739e369e0d0c" | "2b51d0f48ca2be7e2faaf848fc947a3ef4bcc75df056e6439a04c8324856d6b8" | "35d7ac381ab90d3672efdf38097bc250da035c34e96793fb98ad181884642df9" | "2b486baf83f474eab83e45ecc07fd355fba7a7c87b90b49a4c573e16f40f1d5a" | "be8c1e5c64c4a270dd55c27e10472f7ee3857e787d8b0752414aa05f5c5a43dd" | "2133de6f8aded62c98a57bb82d364db01b71885e9e1df2c3adaf41a6cb67c882" | "7feab930bf591310a01d65a1da6d5bd57e97126183d46d1c1b33f70396e07733" | "bca76e8dc2f1d2b754712c270e94ba4201c6bfc65bcd6a174a7e0cf0109f59ee" | "8d3c10d514e87c3aa41755c62bfbc9c420cbfa59be77735aca544be473bfa909" | "ee0fff52c4a7c8fe1a81e68ea9d88d53fe6ce63ea0aaf5ca369318effd4488e0" | "97129aa04272fced0d5d2b05c0a8e91215e3de3d32b527efdefc73aa75ae0445" | "ccbe058580afcef18e38458edf5c5beef107c3e467c80eff95dcbf482b12349e" | "c066d96cde12fff0d1c3189f833b66c16476561516e6531ba7d81be8ca3bbf26" | "44ac3f01f9981314ec90a5ca871a6fe0241d06731140a535fbe1f5efa634a1e4" | "46538a64f150bbfec170aa4d393becda3b9ad7a29deface10768aa8f257a2526" | "1450e3039e244a8b9939a521cede6f1fde1d2fe4da1ee6d40799219b1c78f516" | "bfd101ae4a5d292541bff1aa552d384f29d77d98ff763cbc1ee143c8272eb208" | "d687e4cbb4d1bd829adf9e295418dcb5a178da3c81c3034585071e200e953096" | "c2d16a0e1b0254fa7bb0a9fe82ab9b9a26a9711cede81ad7441c8eaf6810484f" | "b0e94543e1822370678a9ec7e393ee6b04567d9c4009b1bcf1367e56ce9e68dd"));
                // Exact published 268 pair, opt-in only. Compile the same
                // shader for control and candidate; change only submissions.
                #[cfg(feature="room-dev")]
                let depth268=match std::env::var("OPENANI_QA_DEPTH268").as_deref() {
                    _ if mode=="audited271" && next.exact_shadow269 => Some(true),
                    Ok("control")|Ok("on")
                        if mode=="bedroom"
                        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                        && frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5"
                        && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f" => {
                            let on=std::env::var("OPENANI_QA_DEPTH268").as_deref()==Ok("on");
                            eprintln!("DEPTH268_QA exact shader pair on={on}");
                            Some(on)
                        }
                    _=>None,
                };
                #[cfg(not(feature="room-dev"))]
                let depth268:Option<bool>=(mode=="audited271" && next.exact_shadow269).then_some(true);
                let sofa_mode277=std::env::var("OPENANI_QA_SOFA_DEPTH277").unwrap_or_default();
                let sofa_pair277=next.exact_samplers269 && cfg!(feature="room-dev")
                    && mode.is_empty() && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_none()
                    && matches!(sofa_mode277.as_str(),"control"|"on");
                let audited=sofa_pair277 || depth268.is_some() || bedroom_depth || matches!(mode.as_str(),"1"|"shell"|"control") && matches!(frag_id.as_str(),
                    "f70d4966a0bcb81bb9d5feb3ab5502bf6cc8dd1779154ed952f5d715f210cf29" |
                    "14d16ba67a24d7bb870007afb14f9d16d5a3d7d802d76c959a81620863e99960" |
                    "bd7d944bcc98e0a88d270c28653ff7cd2710746121713f9c15ac0d1958e239af" | "dc48d1e3a30fb230bedfa3e562ad214b0b3ae86e9745201e6e5b06adf15e67af" | "18258068bc3162b563affdb94f7059514a9422700439bae71cb301f1809333a3" | "7c876fb0cff18a705b0f3b6ff06ab91b1974699f9d0ec976e0a4f91d5fbd1373" | "15f070295317e0bccbd275a31f437609aa2db88cb240589758ad9147f2409bf5" | "715cef6cb9a5283f8f06c0ab43cbd3634afced184111490f651038e7b8654ee3" | "2c2a3ee4d9510e3fe7c9a4a6b873e5a674f6e67b500929b22fe80168354e6212" | "a656d3b0bdf1608021cefa82339d1fbaadae9d7c612dda71c0d3a184250cd5e9" | "687063f1880ba2c222246cc4fd28644f2f2c9f82baaf1204ce02fac2cfe7e1fb" | "2458140f42f285d352155f0dad2d775f442c224e02dca86136b5670bf5fcf9f8" | "3b4cb1467f7379c7e8725a5868cf7cadb43a43ebdb67395e131915984c1821f1");
                // Hash external bytes before GLSL injection. Keep unsupported
                // custom scenes unchanged, even if they happen to share the markers.
                let bath202=frag_id=="63a8cb882573de09b788e1a596ca3ae15f78701c81828f74a987c1190311512e" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f9e4b29857f749dec1c0ef5143f026a06bbad95f68fc73344c32dcc020e70a7d";
                let bath203=frag_id=="27261a5dece3546cc27a69608149465ae62c4be7f506f828377b13b7f73a0dcb" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="69b0413255a0efa5bb85ea54440c2008d918ed5633628fdd0a64a812a0a705d7";
                let bath204=frag_id=="6c17aecd25d8e4688f6e2184d25432e9ff3301b455a529883da688a00f440a33" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="273c3e454bca44ecac0182246ad238a30407765811a28e3f8a15bc538972891a";
                let bath205=frag_id=="26e1aad9706e6a3a6c6cbf915f6bb38c288458aa8f46977e9557a0842ddcbfc7" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f3f89d0ea50b56a810d7a4644537b3aebc2a9bc8be29757903804160c1f57be3";
                let bath209=frag_id=="abd1d512e259823c2c6903e240da2a38470bcd40956a2479689f68fad6b4db64" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="1d64b3014ad6d0f7da52ba20d389d1ffbaf2d068db19ecef3b532ef6ea5d5b25";
                let bath219=frag_id=="4c6a080539a0b515e9ddba504e57e1ba99882b4e4761888ce733c00c10a43100" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="1d64b3014ad6d0f7da52ba20d389d1ffbaf2d068db19ecef3b532ef6ea5d5b25";
                let bath225=frag_id=="7d1b9181db97c57ffc400ae3bd463738e7e2ef3ac9d3bdc5cf7daaca06798e94" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="61d2c247b081bdd8f6af121c00e3f77884c6942af052b8a55bc2fd02bbe4cc9d";
                let bath228=frag_id=="7d1b9181db97c57ffc400ae3bd463738e7e2ef3ac9d3bdc5cf7daaca06798e94" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="ac52fc963c28dc3b3f349ca7026dc8c922ee2fe17a034c8f83e5071bb9c420c0";
                let bath229=frag_id=="23cfd8abc70578c53eaab53b0efa145d27d319845468408ce093efa518e1835c" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="80025e108c78dd444c632d57ddbdcabdef643fa73abe59b641a8357fdec9cae1";
                let bath230=frag_id=="2193ac213865b79057ba72125132e7037963021de64a2024ea7f97e4a314e5e7" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="80025e108c78dd444c632d57ddbdcabdef643fa73abe59b641a8357fdec9cae1";
                let freezer_exact_vert264=format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f";
                let bath49_pair=frag_id=="6ca39a496b62ca66ca468eca99a476d6b688dedcb4451602309077486f3ade1e" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="8557bbe5eb446eed622b0b29b7d87f4e5144f6b2fe0052b48d385b0278ef0a8f" || frag_id=="bcd74add9e83a295c856c268f99a9345c7274f6ecffe166b0168d73fe1c3a63d" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="c2a2ffdf84f4d174131e664770249e8b79877f31f620f6ba6e20542e0983a81c" || frag_id=="10259c1c8e8048a0a1beb0a8af918871704e5d9ae63e5738e6cb90452138af5d" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f2f2c1e3463e21105a65b54830ce7af182e78a5c7a5c49ea46d3581882d33150" || frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f";
                let bath231=bath49_pair || frag_id=="2193ac213865b79057ba72125132e7037963021de64a2024ea7f97e4a314e5e7" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="c24b1ce58684eaea26facba67fa7975ca301640833e7e23ac226b3390f85e28d";
                let bath195=bath231 || bath230 || bath229 || bath228 || bath225 || bath219 || bath209 || bath205 || bath204 || bath203 || bath202 || frag_id=="344ce735f9ca6afad29bb6ad8b1a7f0accb39fb3497a3e62cd7c1df706101e2e" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="e7056bd6d245e441c656de020129e080f32449c6273752eb4d175c4f3b872788";
                let mirror173=bath195 || frag_id=="e61f614ca8f9b13be855bd055f7e80ab1d0fa42899b9f63f4a5280317ba95d71" && format!("{:x}",Sha256::digest(vert.as_bytes()))=="fd10f722b088c0db56c2f22fe1c2dacea3c8fe2d38f017cd6e2080cdfc0eac8e";
                // Hash the original bytes above, then share a normalized source for multiline patch anchors.
                let frag=if bath230 || bath231 {frag.replace("\r\n","\n")} else {frag};
                let frag=if mirror173 || frag_id=="b0e94543e1822370678a9ec7e393ee6b04567d9c4009b1bcf1367e56ce9e68dd" || integrated141 || integrated127 || integrated126 || integrated123 || integrated122 || tv_depth_qa {
                    bath_mirror::fragment(&frag)
                } else {frag};
                let frag=if bath195 {
                    let f=super::bathlight192::fragment(&frag);
                    if !f.contains("uniform vec2 bathAux192;"){return Err("Bath195: light shader anchors".into());}
                    if cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
                        eprintln!("BATH195_LIGHT_AND_MIRROR");
                    }
                    f.replacen("result=vec4(mix(vec3(.30,.57,.66),vec3(.79,.94,1.),.25+.48*ripple),a);",
                        "float bathExposure195=clamp(.14+.47*zones.w+.44*bathAux192.x+.10*bathAux192.y,.14,.94); a*=.72; result=vec4(mix(vec3(.24,.45,.56),vec3(.74,.90,.97),.18+.34*ripple)*bathExposure195*a,a);",1)
                }else{frag};
                let frag=if bath203 || bath204 || bath205 || bath209 || bath219 || bath225 || bath228 || bath229 || bath230 || bath231 {
                    super::bathair203::fragment(&frag).ok_or_else(||"Bath203: air shader anchors".to_owned())?
                }else{frag};
                let frag=if bath225 || bath228 || bath229 || bath230 || bath231 {
                    bath_optics2::fragment(&frag).ok_or_else(||"Bath2: optics shader anchors".to_owned())?
                }else{frag};
                // Only modify the exact, previously audited material. No change to depth or alpha.
                let vert=if integrated127 || integrated141 {
                    vert.replacen("uniform mat4 vp, cup, hand, body, support, pot;","uniform mat4 vp, cup, hand, body, support, pot; uniform vec2 fingerRelease132;",1)
                        .replacen("mat4 grip=(part==23 || assisting || reaching)?support:hand;",r#"if(carrying && contact.w==0. && uv0.y>1.5 && uv0.x!=5.){
                            float amount=part==21?fingerRelease132.x:fingerRelease132.y;
                            float tip=1.-smoothstep(.018,.073,point.z);
                            float curl=-amount*tip*(.125+.04*cos(uv0.x*2.));
                            p.yz=vec2(0.,.07)+bend(curl)*(p.yz-vec2(0.,.07));
                            N.yz=bend(curl)*N.yz;
                        }
                        mat4 grip=(part==23 || assisting || reaching)?support:hand;"#,1)
                }else{vert};
                // 148 contact fix: only the exact stock vertex/fragment pair audited with this hand mesh.
                // The finger edge in low phone grip used to cross the glass by up to 0.8 mm.
                // This keeps a 1 mm outward margin at glass height and fades before reading.
                let vert=if frag_id=="671005acb185e916af78d2403e0697c4c98cd9d61692d0cb4b0a9ea11c4fa3b1" && integrated141 {
                    let old="p.x-=(.003+.012*closeup)*smoothstep(.010,.022,-point.x);";
                    let patched=vert.replacen(old,"float lowLip=.001*(1.-smoothstep(.008,.10,closeup))*smoothstep(.000,.004,p.y); p.x-=(.003+.012*closeup+lowLip)*smoothstep(.010,.022,-point.x);",1);
                    if patched!=vert && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("PHONE148_CONTACT_SHADER_OK exact base pair; max shift=1.0mm");}
                    // Keep the authored hand mesh; phone-only posing rotates/compresses
                    // its distal pads behind the live rail and tapers the wrist.
                    let joint="N=normalize(N/vec3(1.22,.71,1.));";
                    let shaped=patched.replacen(joint,r#"
                        float gather=smoothstep(.20,.90,opacity);
                        vec3 q=p; vec3 ratio=vec3(1.);
                        if(thumb){
                            float hinge=smoothstep(.033,.075,p.z);
                            float squeeze=.33+.10*hinge;
                            q.x=.042+(p.x-.042)*squeeze;
                            q.y=.001+(p.y-.001)*.48;
                            q.z=p.z+.007-.009*hinge;
                            ratio=vec3(squeeze,.48,.86);
                        }else{
                            float tier=smoothstep(.009,.065,p.z);
                            float tip=smoothstep(.023,.047,-p.x);
                            float pinky=exp(-pow((p.z-.063)/.010,2.)); float reach=.53-.29*tier+.11*pinky;
                            q.x+=max(0.,-p.x-.032)*(1.-reach);
                            q.y-=tip*(.011+.002*tier+.002*pinky);
                            q.z+=tip*(.003-.006*tier);
                            float wrist=smoothstep(.052,.126,p.z); float web=smoothstep(.021,.075,p.z);
                            q.x-=max(0.,p.x-.048)*.42*web; q.x=.047+(q.x-.047)*(1.-.56*wrist); q.x-=.005*sin(3.141593*wrist)*smoothstep(.051,.074,p.x);
                            q.y=-.016+(q.y+.016)*(1.-.16*wrist);
                            q.z-=.026*wrist;
                            ratio=vec3(mix(1.,reach,tip)*(1.-.56*wrist),1.-.16*wrist,mix(1.,.70,wrist));
                        }
                        p=mix(p,q,gather);
                        N=normalize(N/(vec3(1.22,.71,1.)*mix(vec3(1.),ratio,gather)));
                    "#,1);
                    if shaped!=patched && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
                        eprintln!("PHONE149_GRASP_SHADER_OK refinement=2 exact stock pair; phone-only adapted vertices, unchanged opacity");
                    }
                    shaped
                }else{vert};
                let hand150=frag_id=="671005acb185e916af78d2403e0697c4c98cd9d61692d0cb4b0a9ea11c4fa3b1" && integrated141 && super::phone_hand150::enabled();
                let vert=if hand150 {super::phone_hand150::inject(vert)} else {vert};
                let frag=if hand150 {super::phone_hand150::fragment(frag)} else {frag};
                let frag=if integrated127 {
                    frag.replacen("uniform vec2 activeScreen,osScreen;","uniform vec2 activeScreen,osScreen; uniform vec4 deskGlow130[4];",1)
                        .replacen("if(world.z < -1.32){",r#"if(world.z < -1.32 && max(deskGlow130[0].w,deskGlow130[2].w)>.5){
                            for(int i=0;i<2;i++){
                                float center=i==0?-.42:.42;
                                vec4 g=mix(deskGlow130[2*i],deskGlow130[2*i+1],smoothstep(center-.39,center+.39,world.x));
                                if(g.w<.5 && osScreen[i]<.5)continue;
                                vec3 d=vec3(center,1.2295,-2.59)-world;
                                if(g.w>.5 && world.y>.76 && world.y<1.02 && world.z>-2.59){
                                    // Broad reflection of the lit panel on desk-height surfaces.
                                    vec3 ray=reflect(-view,n);
                                    vec2 hit=world.xy+ray.xy*(d.z/min(-.025,ray.z))-vec2(center,1.2295);
                                    vec2 mask=1.-smoothstep(vec2(.24,.105),vec2(.49,.32),abs(hit));
                                    vec3 tint=mix(deskGlow130[2*i].rgb,deskGlow130[2*i+1].rgb,smoothstep(-.36,.36,hit.x));
                                    fill+=tint*mask.x*mask.y*.17*smoothstep(.02,.24,-ray.z);
                                }
                                vec3 light=g.w>.5 ? vec3(.012,.018,.03)+.44*g.rgb : vec3(.029,.056,.09);
                                float falloff=(.24+.76*max(dot(n,normalize(d)),0.))/(.40+dot(d,d)*1.7);
                                fill+=light*falloff*smoothstep(-.12,.14,-d.z)*(1.-smoothstep(.95,1.27,-d.z));
                            }
                        }else if(world.z < -1.32){"#,1)
                }else{frag};
                let bedroom152=(integrated141 && frag_id=="671005acb185e916af78d2403e0697c4c98cd9d61692d0cb4b0a9ea11c4fa3b1") || mirror173;
                let vert=if bedroom152 {
                    vert.replacen("uniform vec4 bedMotion;","uniform vec4 bedMotion; uniform float rumpled152;",1)
                        .replacen("if(part==92 && bedMotion.y>0.",r#"if(part==92 && rumpled152>0. && (kind==4 || (kind==3 && pigment.b<.81))){
                            vec2 q=point.xz-vec2(-2.38,.24);
                            float a=rumpled152*exp(-5.*q.x*q.x-2.8*q.y*q.y);
                            float wave=26.*q.x+8.*q.y+sin(9.*q.y);
                            p.y+=a*(.035+.016*sin(wave));
                            N=normalize(N-vec3(.416,0.,.128+.144*cos(9.*q.y))*a*cos(wave)*N.y);
                        }
                        if(part==92 && bedMotion.y>0."#,1)
                }else{vert};
                let frag=if bedroom152 {
                    let mut f=frag.replacen("landing[9]","landing[10]",1)
                        .replacen("carried.x>.5?9:4","carried.x>.5?10:5",1)
                        .replacen("phoneState.x>.5 && i<4","phoneState.x>.5 && i<5",1);
                    if mirror173 && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("BEDROOM174_FEATURE_PAIR phone-off wardrobe textiles contacts rumpled bed");}
                    // Inject only inside the approved bedroom shader pair above;
                    // do not change the hashes used for mirror, wardrobe, hands or photo.
                    f=f.replacen("uniform vec4 phoneState;","uniform vec4 phoneState; uniform float phoneLift154;",1)
                        .replacen("if(kind==63){",include_str!("phone_off154.glsl"),1);
                    let anchor="    // The diorama stays outdoors.";
                    if let Some(pos)=f.find(anchor) {
                        f.insert_str(pos,include_str!("wardrobe153.glsl"));
                        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("WARDROBE153_TEXTILES");}
                    }
                    if let Some(img)=photo152(){
                        next.photo152=Some(Self::texture(gl,img,true,false)?);
                        f=f.replacen("uniform vec4 computer,","uniform sampler2D picture152; uniform vec4 computer,",1)
                           .replacen("vec3 painted=color*fill",r#"if(abs(localPoint.z-2.900)<.006 && abs(localPoint.x+2.21)<.3711 && abs(localPoint.y-1.93)<.1691){
                               vec2 st=vec2(-2.21-localPoint.x,2.099-localPoint.y)/vec2(.742,.338)+vec2(.5,0.);
                               color=texture(picture152,st).rgb;
                           }
                           vec3 painted=color*fill"#,1);
                    }
                    contact158::fragment(f)
                }else{frag};
                let (vert,frag)=if mirror173 &&
                    !(cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                       && std::env::var_os("OPENANI_QA_NO_FRIDGE_LIGHT178").is_some()){
                    fridge178::inject(vert,frag).ok_or_else(||"Fridge178: unexpected shader".to_owned())?
                }else{(vert,frag)};
                // Exact Room233/263 pair only; keep all external shader hashes.
                let freezer264=frag_id=="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5" &&
                    freezer_exact_vert264;
                let frag=if freezer264 && frag.contains("flat in int fridgeRole178;") {
                    fridge178::day_freezer264(frag).ok_or_else(||"Room233 freezer glass anchors".to_owned())?
                }else{frag};
                let glow186=mirror173 && !(cfg!(feature="room-dev") &&
                    std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
                    std::env::var_os("OPENANI_QA_NO_FRIDGE_SPILL186").is_some());
                let frag=if glow186{
                    let head="void main(){";
                    let floor="    if(floorSurface){\n        vec2 f=world.xz;";
                    if frag.matches(head).count()!=1 || frag.matches(floor).count()!=1 {
                        return Err("FridgeSpill186: shader anchors".into());
                    }
                    let hdr=format!("{}\n{head}",include_str!("render/fridge_spill186.glsl"));
                    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("FRIDGE186_APERTURE_SPILL");}
                    frag.replacen(head,&hdr,1).replacen(floor,r#"    if(floorSurface){
        if(hall && world.x> -3.213 && world.x< -1.62 && world.z>3.055 && world.z<4.72 &&
           max(fridgeDoors.x,fridgeDoors.y)>.047){
            float dose=fridgeSpill186(world,fridgeDoors.y,false)+fridgeSpill186(world,fridgeDoors.x,true);
            float daylight=mix(1.,.42,smoothstep(.02,.80,day));
            fill+=vec3(.86,.94,1.)*(.91*dose*daylight*clamp(n.y,0.,1.));
        }
        vec2 f=world.xz;"#,1)
                }else{frag};
                let live_phone_bounce=bedroom152 &&
                    std::env::var("OPENANI_EXPERIMENT_PHONE_BOUNCE").as_deref()==Ok("1");
                let frag=if live_phone_bounce{
                    eprintln!("PHONE_BOUNCE_V3_RG8UI");
                    let tex=gl.create_texture()?;
                    next.height152=Some(tex);
                    gl.bind_texture(glow::TEXTURE_2D,Some(tex));
                    for filter in [glow::TEXTURE_MIN_FILTER,glow::TEXTURE_MAG_FILTER] {
                        gl.tex_parameter_i32(glow::TEXTURE_2D,filter,glow::NEAREST as i32);
                    }
                    gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RG8UI as i32,32,40,0,glow::RG_INTEGER,
                        glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(include_bytes!("bed152.rg"))));
                    gl.bind_texture(glow::TEXTURE_2D,None);
                    phone_bounce_live146::inject(&frag).ok_or_else(||"Phone bounce live: unexpected fragment".to_owned())?
                }else{frag};
                let (vert,frag)=if bath195 {
                    super::bathscreen2::inject(vert,frag).ok_or_else(||"Bath2: screen shader anchors".to_owned())?
                }else{(vert,frag)};
                let final49=bath49_pair && frag.contains("float bathOpticalDisc2(") && bath_final49::baseline();
                let frag=if final49{
                    bath_final49::fragment(&frag).ok_or_else(||"BathFinal49: scoped shader anchors".to_owned())?
                }else{frag};
                // 183: audited bedroom shader pair only. Remove a diagonal
                // discontinuity in the ceiling's strip wash and separate hidden
                // upward wall caps from the coplanar underside of the roof.
                let qa183=cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some();
                let mode183=if qa183 {std::env::var("OPENANI_QA_CEILING183").unwrap_or_default()} else {String::new()};
                let vert=if mirror173 && !matches!(mode183.as_str(),"off"|"wash") {
                    let needle="    vec3 p=point;\n    N=normal;";
                    if !vert.contains(needle){return Err("Ceiling183: missing vertex anchor".into());}
                    vert.replacen(needle,r#"    vec3 p=point;
    if(kind==14 && normal.y>.99 && abs(point.y-3.)<.0001 &&
       max(abs(point.x),abs(point.z))<=3.0001) p.y+=.002;
    N=normal;"#,1)
                }else{vert};
                let frag=if mirror173 && !matches!(mode183.as_str(),"off"|"cap") {
                    let needle="        float r2=dot(band,band);\n        float wash=1./(1.+.97*r2);";
                    if !frag.contains(needle){return Err("Ceiling183: missing wash anchor".into());}
                    if qa183 {eprintln!("CEILING183_RGB_CONTINUOUS mode={mode183}");}
                    frag.replacen(needle,r#"        float r2=dot(band,band);
        if (bedroomCeiling172) {
            // The nearest of two runs has a hard normal derivative along the
            // diagonal. Smooth-min only where both are within 40 cm in distance.
            // Straight runs keep their original light curve and chroma.
            vec2 d=abs(vec2(2.876)-abs(world.xz));
            float h=max(0.,1.-abs(d.x-d.y)/.40);
            float rim=max(0.,min(d.x,d.y)-.10*h*h);
            r2=rim*rim+band.y*band.y;
        }
        float wash=1./(1.+.97*r2);"#,1)
                }else{frag};
                // Keep procedural floor contact and served food attached to the physical table.
                let shift=super::furniture::DINING;
                let plant=super::FLOOR_PLANT;
                let frag=frag.replacen("vec2 table=p-vec2(-1.523,6.427);",
                    &format!("vec2 table=p-vec2({:.4},{:.4});",shift.x,shift.z),1)
                    .replacen("vec2(-2.073,-2.351)",&format!("vec2({:.4},{:.4})",plant.x,plant.z),1);
                let dish=super::galley::DISH;
                let vert=vert.replace("vec3(1.539,-.147,-1.52)",
                    &format!("vec3({:.4},-.147,{:.4})",1.539+super::furniture::DINING_DX,-1.52+super::furniture::DINING_DZ))
                    .replacen("vec3(-1.862,.784,6.40)",&format!("vec3({:.4},.784,{:.4})",dish.x,dish.z),1);
                let vert=if frag.contains("uniform vec4 bathAir203,"){
                    vert.replacen("uniform float bathMakeup205;","uniform float bathMakeup205;\nuniform vec4 bathAir203;",1)
                        .replacen("    world=p;",r#"    if(p.x>4.096 && p.x<4.107 && abs(p.z-6.395)<.034 && abs(p.y-1.240)<.041){
        float tilt=mix(.145,-.145,smoothstep(.0,.75,bathAir203.z));
        p.x+=(p.y-1.240)*tilt;
        N.y-=N.x*tilt;
    }
    world=p;"#,1)
                }else{vert};
                let hall_diag=match std::env::var("OPENANI_QA_HALL_SUN_DIAG").as_deref(){
                    Ok(mode @ ("control"|"center"|"bypass"))
                        if cfg!(feature="room-dev") && next.exact_samplers269
                        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
                        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                        && ["OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_KITCHEN_MAIN","OPENANI_QA_KITCHEN_ASSEMBLY281",
                            "OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_STATIC_DIAG280","OPENANI_WC_RADIUS_PACKED"]
                            .iter().all(|k|std::env::var_os(k).is_none())=>Some(mode.to_owned()),
                    Ok(_)=>{eprintln!("HALL_SUN_DIAG inactive: incompatible QA flags, mode or scene");None}
                    Err(_)=>None,
                };
                let link272=|f:&str|{
                    if let Some(mode)=hall_diag.as_deref(){
                        let start="float hallSunTile(vec3 point, vec3 receiverNormal){";
                        let anchor="    float sumDistance=0.;";
                        let fetch="            float d=texelFetch(occluders,t+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;";
                        let replacement="    float centerDiag=texelFetch(occluders,clamp(center,ivec2(0),ivec2(int(tileSize)-1))+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;\n    float sumDistance=0.;";
                        let ends=f.split_once(start).and_then(|(head, tail)|{
                            let (body,rest)=tail.split_once("\n}")?;
                            (body.matches(anchor).count()==1 && body.matches(fetch).count()==1)
                                .then_some((head,body,rest))
                        });
                        if let Some((head,body,rest))=ends{
                            let diagnostic=match mode{
                                "center"=>Some(body.replacen(anchor,replacement,1)
                                    .replacen(fetch,"            float d=centerDiag;",1)),
                                "bypass"=>Some("\n    return 0.;".to_owned()),
                                _=>None,
                            };
                            let source=diagnostic.map(|b|format!("{head}{start}{b}\n}}{rest}"));
                            match Self::program(gl,&vert,source.as_deref().unwrap_or(f)){
                                Ok(program)=>{
                                    eprintln!("HALL_SUN_DIAG linked mode={mode} counterfactual={}",mode!="control");
                                    return Ok(program);
                                }
                                Err(e)=>eprintln!("HALL_SUN_DIAG compile fallback: {e}"),
                            }
                        }else{eprintln!("HALL_SUN_DIAG fallback: changed hall anchors");}
                    }
                    if gather272!=0 {
                        if let Some(g)=shadow_gather272::inject(f,gather272){
                            match Self::program(gl,&vert,&g){
                                Ok(program)=>{eprintln!("SHADOW272 gather mode={gather272}");return Ok(program);}
                                Err(e)=>eprintln!("SHADOW272 gather shader fallback: {e}"),
                            }
                        }else{eprintln!("SHADOW272 gather shader fallback: migrated anchors");}
                    }
                    Self::program(gl,&vert,f)
                };
                // Deliberately after every raw hash route and feature injection.
                // Experimental arithmetic has no control over discovery gates.
                let frag=if next.exact_shadow269
                    && std::env::var("OPENANI_EXACT_ZERO271").as_deref()==Ok("1")
                    && !frag.contains("#define OPENANI_EXACT_ZERO271")
                {
                    let edits=[
                        (r###"            float weave=dot(weights,vec3(linenGrad(p.zy,px.zy,py.zy),
                                         linenGrad(p.xz,px.xz,py.xz),
                                         linenGrad(p.xy,px.xy,py.xy)));"###,r###"#ifdef OPENANI_EXACT_ZERO271
            // Preserve tap domains, explicit derivatives, vector dot, and accumulation order.
            // The signed value of any zero weight is +0 (fourth power).
            vec3 channels=vec3(0.);
            bool preserve271=false;
            if(any(equal(weights,vec3(0.)))){
                float range271=dot(p,p)+dot(px,px)+dot(py,py);
                preserve271=isnan(range271)||isinf(range271);
            }
            if(preserve271 || weights.x!=0.) channels.x=linenGrad(p.zy,px.zy,py.zy);
            if(preserve271 || weights.y!=0.) channels.y=linenGrad(p.xz,px.xz,py.xz);
            if(preserve271 || weights.z!=0.) channels.z=linenGrad(p.xy,px.xy,py.xy);
            float weave=dot(weights,channels);
#else
            float weave=dot(weights,vec3(linenGrad(p.zy,px.zy,py.zy),
                                         linenGrad(p.xz,px.xz,py.xz),
                                         linenGrad(p.xy,px.xy,py.xy)));
#endif"###),
                        (r###"        float texelSpan=.468*float(textureSize(finishes,0).x)*
            max(length(dFdx(weave)),length(dFdy(weave)));
        // Keep one weave instead of superimposing two frequencies. Fade the yarn
        // to its tile average when its period is smaller than a pixel footprint.
        color*=.9985+.32*(linen(weave)-.9315)*(1.-smoothstep(4.,14.,texelSpan));"###,r###"#ifdef OPENANI_EXACT_ZERO271
        // Compute derivatives in the same control-flow scope as before.
        vec2 gx271=dFdx(weave), gy271=dFdy(weave);
        float texelSpan=.468*float(textureSize(finishes,0).x)*
            max(length(gx271),length(gy271));
        float fade271=1.-smoothstep(4.,14.,texelSpan);
        float delta271=0.;
        // Nonfinite derivatives/coordinates retain the original evaluation.
        if(fade271!=0. || any(isnan(weave)) || any(isinf(weave))
           || any(isnan(gx271)) || any(isinf(gx271))
           || any(isnan(gy271)) || any(isinf(gy271))) {
            delta271=.32*(linenGrad(weave,gx271,gy271)-.9315)*fade271;
        }
        color*=.9985+delta271;
#else
        float texelSpan=.468*float(textureSize(finishes,0).x)*
            max(length(dFdx(weave)),length(dFdy(weave)));
        // Keep one weave instead of superimposing two frequencies. Fade the yarn
        // to its tile average when its period is smaller than a pixel footprint.
        color*=.9985+.32*(linen(weave)-.9315)*(1.-smoothstep(4.,14.,texelSpan));
#endif"###),
                        (r###"        if(tvOn && world.x>0. && world.x<3.73 && world.z>5.3){
            vec3 delta=vec3(3.729,1.515,7.45)-world;
            vec2 sampleAt=clamp(vec2(.5)+vec2(-.37*delta.z,.61*delta.y),vec2(.13),vec2(.87));
            vec3 spill=tvColor(sampleAt);
            fill+=spill*.26*max(n.x,0.)/(1.+.87*dot(delta,delta));
        }"###,r###"        if(tvOn && world.x>0. && world.x<3.73 && world.z>5.3
#ifdef OPENANI_EXACT_ZERO271
           && (!(n.x<=0.) || isnan(world.y) || isinf(world.y))
#endif
        ){
            vec3 delta=vec3(3.729,1.515,7.45)-world;
            vec2 sampleAt=clamp(vec2(.5)+vec2(-.37*delta.z,.61*delta.y),vec2(.13),vec2(.87));
#ifdef OPENANI_EXACT_ZERO271
            // tvOn guarantees a live screen slot; slot 2 only has mip 0,
            // min/mag GL_LINEAR, no AF. Explicit level is divergence-safe.
            vec3 pixel271=textureLod(television,sampleAt,0.).rgb;
            vec3 spill=tvBgra?pixel271.bgr:pixel271;
#else
            vec3 spill=tvColor(sampleAt);
#endif
            fill+=spill*.26*max(n.x,0.)/(1.+.87*dot(delta,delta));
        }"###),
                    ];
                    if edits.iter().all(|(old,_)|frag.match_indices(*old).count()==1) {
                        let f=edits.into_iter().fold(frag,|s,(old,new)|s.replacen(old,new,1));
                        eprintln!("OPENANI_EXACT_ZERO271 exact raw pair + 3 source anchors");
                        format!("#define OPENANI_EXACT_ZERO271 1\n{f}")
                    } else {
                        eprintln!("OPENANI_EXACT_ZERO271 safely skipped: preceding shader injection changed an anchor");
                        frag
                    }
                }else{frag};
                let frag=if let Some(m)=next.static_diag280{static_diag280::inject(&frag,m)?}else{frag};
                let frag=if let Ok(mode)=std::env::var("OPENANI_QA_KITCHEN_ASSEMBLY281"){
                    let on=match mode.as_str(){"control"=>false,"on"=>true,_=>return Err("ASSEMBLY281 expected control|on".into())};
                    if !cfg!(feature="room-dev") || !next.exact_shadow269
                        || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
                        || next.static_diag280.is_some()
                        || std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()!=Ok("audited271")
                        || std::env::var("OPENANI_QA_KITCHEN_DEPTH280").as_deref()!=Ok("on")
                        || !(frag.contains("void main(){\n    if(shadowPass!=0){ result=vec4(0.); return; }")
                            || (frag.contains("void bathScene49(){\n    if(shadowPass!=0){ result=vec4(0.); return; }")
                                && frag.contains("void main(){\n    bathScene49();\n    if((assembly==77 || assembly==96 || assembly==181) && result.a>.0001")))
                        || frag.matches("flat in int assembly;").count()!=1
                    {
                        return Err("ASSEMBLY281 requires exact Room233 pair, audited271, KITCHEN_DEPTH280=on, diagnostic output, and no STATIC_DIAG280".into());
                    }
                    next.kitchen_assembly281=Some(on);
                    eprintln!("ASSEMBLY281 isolated kitchen mode={mode}");
                    if on { frag.replacen("flat in int assembly;","const int assembly=86;",1) }else{frag}
                }else{frag};
                let frag=if let Ok(support353)=std::env::var("OPENANI_QA_SPEC_SUPPORT353"){
                    let gate353=cfg!(feature="room-dev") && pinned351 && next.exact_shadow269
                        && super::super::small346()
                        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
                        && gather272==0 && hall_diag.is_none()
                        && next.static_diag280.is_none() && next.kitchen_assembly281.is_none()
                        && ["OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_MASK351","OPENANI_QA_COST327",
                            "OPENANI_QA_STAGE348","OPENANI_QA_PRESHADER324","OPENANI_QA_SHADOW_BOUNDS298",
                            "OPENANI_QA_RUNTIME_NIGHT282","OPENANI_WC_RADIUS_PACKED"]
                            .iter().all(|k|std::env::var_os(k).is_none());
                    if gate353 && matches!(support353.as_str(),"control"|"spec"|"pendant"){
                        eprintln!("SUPPORT353 raw pair pinned mode={support353}");
                        if support353=="control"{frag}else{
                            format!("{frag}\n// OPENANI_SUPPORT353 {support353}\n")
                        }
                    }else{
                        eprintln!("SUPPORT353 fallback: incompatible mode, flags, or raw pair");
                        frag
                    }
                }else{frag};
                let frag=if let Ok(mode361)=std::env::var("OPENANI_QA_PORTAL_ENERGY361"){
                    let gate361=cfg!(feature="room-dev") && pinned351 && next.exact_shadow269
                        && super::super::small346()
                        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
                        && gather272==0 && hall_diag.is_none()
                        && next.static_diag280.is_none() && next.kitchen_assembly281.is_none()
                        && ["OPENANI_QA_SPEC_SUPPORT353","OPENANI_QA_PAIRED_LIGHT353","OPENANI_QA_IDLE_PLACEMENT353",
                            "OPENANI_QA_WARDROBE_ZERO355","OPENANI_QA_MASK351","OPENANI_QA_COST327",
                            "OPENANI_QA_PRESHADER324","OPENANI_QA_RUNTIME_NIGHT282","OPENANI_QA_SHADOW_BOUNDS298",
                            "OPENANI_QA_STAGE348","OPENANI_QA_STAGE355","OPENANI_QA_PORTAL350",
                            "OPENANI_WC_RADIUS_PACKED","OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_QA_PARALLEL354"]
                            .iter().all(|k|std::env::var_os(k).is_none());
                    const ANCHOR361:&str="vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){";
                    const NEW361:&str=r#"vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){
    // Exact positive-zero incident source; preserve local lights and all
    // receiver calculations when any incoming source can emit.
    bool finite361=floatBitsToUint(skyAmount)==0u && all(lessThanEqual(abs(p),vec3(64.))) &&
        all(lessThanEqual(abs(n),vec3(2.))) && ao>=0. && ao<=2. &&
        all(greaterThanEqual(home.xy,vec2(0.))) && all(lessThanEqual(home.xy,vec2(1.))) &&
        hallCurtain>=0. && hallCurtain<=1. && lights.w>=0. && lights.w<=1.;
    if(finite361){
        bool hallZero361=all(equal(floatBitsToUint(zones.xy),uvec2(0u)));
        bool studioZero361=floatBitsToUint(overhead.x)==0u &&
            floatBitsToUint(lights.y)==0u &&
            all(equal(floatBitsToUint(roomStrip.rgb),uvec3(0u)));
        if(p.z<3. || p.x>=4.){
            if(hallZero361) return vec3(0.);
        }else if(studioZero361 && all(equal(floatBitsToUint(zones.zw),uvec2(0u))) &&
                   all(equal(floatBitsToUint(bathAux192),uvec2(0u)))){
            return vec3(0.);
        }
    }"#;
                    let aux_guard361=["uniform vec2 bathAux192;",
                        "return vec3(.243,.236,.217)*zones.w+vec3(.047,.040,.028)*bathAux192.x;",
                        "result+=vec3(.039,.027,.015)*t*stepLight*bathAux192.y;"]
                        .iter().all(|a|frag.matches(*a).count()==1);
                    if gate361 && aux_guard361 && frag.matches(ANCHOR361).count()==1 && matches!(mode361.as_str(),"control"|"on"){
                        eprintln!("PORTAL_ENERGY361 aux_guard=true final_bath49=true");
                        eprintln!("PORTAL_ENERGY361 raw pair pinned mode={mode361}");
                        if mode361=="on"{
                            eprintln!("PORTAL_ENERGY361 source mode=on exact_incoming_zero=true");
                            frag.replacen(ANCHOR361,NEW361,1)
                        }else{frag}
                    }else{eprintln!("PORTAL_ENERGY361 fallback: incompatible flags or raw source");frag}
                }else{frag};
                let night_requested282=if cfg!(feature="room-dev") && next.exact_shadow269
                    && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && gather272==0 && std::env::var_os("OPENANI_WC_RADIUS_PACKED").is_none()
                    && next.static_diag280.is_none() && next.kitchen_assembly281.is_none()
                {
                    let allow=match std::env::var("OPENANI_QA_RUNTIME_NIGHT282").as_deref(){
                        Ok("control")=>Some(false), Ok("on")=>Some(true), _=>None,
                    };
                    let flavor=match std::env::var("OPENANI_QA_RUNTIME_FLAVOR282").as_deref(){
                        Ok("indirect")=>Some("indirect"), Ok("indirect1")=>Some("indirect1"), Ok("visibility")=>Some("visibility"),
                        Ok("circuitzero")=>Some("circuitzero"),
                        Ok("nightlive")=>Some("nightlive"),
                        Ok("night")|Err(_)=>Some("night"),
                        _=>{if allow.is_some(){eprintln!("NIGHT282 fallback: unknown runtime flavor");}None}
                    };
                    allow.zip(flavor)
                }else{None};
                let frag=if let Ok(mode362)=std::env::var("OPENANI_QA_SHADOW_STREAM362"){
                    let allowed=cfg!(feature="room-dev") && pinned351 && next.exact_shadow269 && gather272==0
                        && update.scene.as_ref().is_some_and(|scene|scene.exact_static280)
                        && super::super::small346() && !gl.version().is_embedded
                        && gl.supported_extensions().contains("GL_ARB_texture_gather")
                        && hall_diag.is_none() && night_requested282.is_none()
                        && ["OPENANI_QA_SHADOW_GATHER272","OPENANI_QA_SHADOW_BOUNDS298","OPENANI_QA_COST327",
                            "OPENANI_QA_STAGE348","OPENANI_QA_PROG_CACHE335","OPENANI_QA_PROGRAM_CACHE335",
                            "OPENANI_QA_PARALLEL354","OPENANI_QA_MASK351","OPENANI_QA_PAIRED_LIGHT353",
                            "OPENANI_QA_IDLE_PLACEMENT353","OPENANI_QA_PRESHADER324","OPENANI_QA_SPEC_SUPPORT353",
                            "OPENANI_WC_RADIUS_PACKED"].iter().all(|k|std::env::var_os(k).is_none());
                    if !allowed || !matches!(mode362.as_str(),"scalar"|"stream"|"legacy"|"verify"){
                        return Err("STREAM362 wrong fixture/extension/flags".into());
                    }
                    let tagged=format!("{frag}{STREAM362_TAG}{mode362}");
                    if stream362_fragment(&tagged).is_none(){return Err("STREAM362 migrated raw anchors".into());}
                    eprintln!("STREAM362 pinned fixture mode={mode362}");
                    tagged
                }else{frag};
                if audited {
                    // Same linked vertex shader, uniforms, rasterization and depth function
                    // as color. The branch is reached only by audited, solid receiver kinds.
                    let f=frag.replacen("uniform int shadowPass;","uniform int shadowPass;\nuniform int livingDepthOnly;",1)
                        .replacen("if(shadowPass!=0){ result=vec4(0.); return; }",
                                  "if(shadowPass!=0 || livingDepthOnly!=0){ result=vec4(0.); return; }",1);
                    let mut support369=light_support369_mode();
                    if std::env::var_os("OPENANI_QA_LIGHT_SUPPORT369").is_some() && support369==0{
                        eprintln!("LIGHT_SUPPORT369 fallback stock mode=0: competing experiment or invalid fixture/flag");
                    }
                    let candidate369=if support369!=0{
                        if pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none()
                            && next.static_diag280.is_none() && next.kitchen_assembly281.is_none()
                            && night_requested282.is_none() && preview359==PreviewMaterial359::Off && link_solid_spans.is_some_and(|spans|!spans.is_empty())
                            && wc_table371_mode()==0 && tile_region365_mode()==0{
                            light_support369_source(&f,&vert)
                        }else{
                            eprintln!("LIGHT_SUPPORT369 fallback stock mode=0: incompatible actual pair/flags");
                            None
                        }
                    }else{None};
                    if support369!=0 && candidate369.is_none(){
                        eprintln!("LIGHT_SUPPORT369 fallback stock mode=0: candidate source not witnessed");
                        support369=0;
                    }
                    let (f,program)=match (support369,candidate369){
                        (2,Some(candidate))=>match link272(&candidate){
                            Ok(program)=>(candidate,program),
                            Err(e)=>{
                                eprintln!("LIGHT_SUPPORT369 fallback stock mode=0: candidate link {e}");
                                support369=0;
                                let program=link272(&f)?;
                                (f,program)
                            }
                        },
                        _=>{
                            let program=link272(&f)?;
                            (f,program)
                        }
                    };
                    next.light_support369_linked=support369;
                    if (shadow_rect372::active() || shadows::door_union381_active()) && pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none()
                        && next.static_diag280.is_none() && next.kitchen_assembly281.is_none() && night_requested282.is_none(){
                        next.shadow_rect372_source_ok=shadow_rect372::source_proof(&f,&vert);
                    }
                    if (uniform_depth367_mode()!=0 || depth442_mode()!=0) && pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none(){
                        next.uniform_depth367_source_ok=uniform_depth367_source(&f,&vert);
                    }
                    if (sofa_pair277 && sofa_mode277=="on")
                        || (!sofa_pair277 && mode!="control" && depth268!=Some(false))
                    {
                        next.depth_only=gl.get_uniform_location(program,"livingDepthOnly");
                    }
                    if sofa_pair277{eprintln!("SOFA_DEPTH277 shader exact mode={sofa_mode277}");}
                    next.program=Some(program);
                    if wc_table371_mode()!=0{eprintln!("WC_TABLE371 route base program={program:?}");}
                    if mirror_pass364_mode()!=0{
                        let eligible364=pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none()
                            && next.static_diag280.is_none() && next.kitchen_assembly281.is_none();
                        eprintln!("MIRROR_PASS364 raw pair={pinned351} mode={} eligible={eligible364}",mirror_pass364_mode());
                        if eligible364 && mirror_pass364_mode()>1{
                            if let Some(source)=mirror_source364(&f){
                                match link272(&source){
                                    Ok(p)=>{next.mirror364=Some(p);eprintln!("MIRROR_PASS364 linked mode1 actor=false clip_retained=true");}
                                    Err(e)=>eprintln!("MIRROR_PASS364 fallback link: {e}"),
                                }
                            }else{eprintln!("MIRROR_PASS364 fallback injected anchors");}
                        }
                    }

                    let pack375=mirror_pack375_mode();
                    if pack375!=0{
                        let allowed375=pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none()
                            && next.static_diag280.is_none() && next.kitchen_assembly281.is_none() && night_requested282.is_none();
                        if allowed375 && !mirror558_allowed(){
                            if let Some((source,wanted_fs))=mirror_pack375_source(&f,&vert,if pack375==4{1}else{pack375}){
                                let vs_expected=format!("{:x}",Sha256::digest(format!("#version 330 core\n\n{vert}").as_bytes()));
                                let base_ok=next.program.is_some_and(|p|mirror_pack375_stage_cert(gl,p,&vs_expected,
                                    "dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0"));
                                if base_ok{
                                    match link272(&source){
                                        Ok(p)=>{
                                            if mirror_pack375_stage_cert(gl,p,&vs_expected,wanted_fs){
                                                next.mirror364=Some(p);
                                                eprintln!("MIRROR_PACK375 linked mode={pack375} alias={p:?} actual_source=true");
                                            }else{gl.delete_program(p);}
                                        },Err(e)=>eprintln!("MIRROR_PACK375 fallback alias link: {e}"),
                                    }
                                }
                            }
                        }
                        if !mirror558_allowed() && next.mirror364.is_none(){eprintln!("MIRROR_PACK375 fallback linked pair");}
                    }
                    next.room_link362=if room_class362_mode()==2 && pinned351{proof362}else{0};
                    if room_class362_mode()!=0{eprintln!("ROOM_CLASS362 raw pair={pinned351} mode={} proof={proof362:016x} linked={:016x}",room_class362_mode(),next.room_link362);}
                    #[cfg(all(target_os="windows",feature="room-dev"))] if mirror558_allowed()&&pinned351&&final49&&next.exact_shadow269&&gather272==0&&hall_diag.is_none()&&next.static_diag280.is_none()&&next.kitchen_assembly281.is_none()&&night_requested282.is_none(){
                        next.mirror364=next.program.and_then(|p|mirror558::install(gl,p,&vert,&f));
                    }
                    next.kitchen_main_qa=Self::compile_main_qa_set(gl,&vert,&f,next.exact_shadow269 && gather272==0,link_solid_spans,link_masks351,pinned351,preview359,next.room_link362,&mut next.async357);
                    let composition374=depth_family374_mode();
                    if composition374!=0{
                        let raw_vs=format!("{:x}",Sha256::digest(vert.as_bytes()));
                        let vs_expected=format!("{:x}",Sha256::digest(format!("#version 330 core\n\n{vert}").as_bytes()));
                        let mut tiles=next.kitchen_main_qa.iter().filter(|r|r.solid_part==Some(BATH_LATE359_KEY));
                        let tile=tiles.next().map(|r|r.program);
                        let one_or_zero=tiles.next().is_none();
                        let wanted=if composition374==2{tile.is_some()}else{tile.is_none()};
                        let base_ok=next.uniform_depth367_source_ok && next.depth_only.is_some()
                            && raw_vs=="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef"
                            && depth_family374_stage_cert(gl,program,&vs_expected,DEPTH_FAMILY374_BASE_FS);
                        let tile_ok=tile.is_none_or(|q|q!=program && depth_family374_stage_cert(gl,q,&vs_expected,DEPTH_FAMILY374_TILE_FS));
                        if one_or_zero && wanted && base_ok && tile_ok{
                            next.depth_family374_link=Some(DepthFamily374Link{base:program,tile});
                        }
                        eprintln!("DEPTH_FAMILY374 link mode={composition374} base={program:?} family={tile:?} exact={}",
                            next.depth_family374_link.is_some());
                    }
                    if support369!=0{
                        use sha2::{Digest,Sha256};
                        eprintln!("LIGHT_SUPPORT369 linked mode={support369} base_sha={:x} specialists={} same_draw_program_count=true",Sha256::digest(f.as_bytes()),next.kitchen_main_qa.len());
                    }
                    if let Some((allow,flavor))=night_requested282 {
                        next.night282=Self::compile_night282(gl,&vert,&f,allow,flavor,next.depth_only.is_some());
                    }
                } else {
                    if std::env::var_os("OPENANI_QA_LIGHT_SUPPORT369").is_some(){eprintln!("LIGHT_SUPPORT369 fallback stock mode=0: expected audited pair");}
                    next.program=Some(link272(&frag)?);
                    if wc_table371_mode()!=0{eprintln!("WC_TABLE371 route base program={:?}",next.program);}
                    if mirror_pass364_mode()!=0{
                        let eligible364=pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none()
                            && next.static_diag280.is_none() && next.kitchen_assembly281.is_none();
                        eprintln!("MIRROR_PASS364 raw pair={pinned351} mode={} eligible={eligible364}",mirror_pass364_mode());
                        if eligible364 && mirror_pass364_mode()>1{
                            if let Some(source)=mirror_source364(&frag){
                                match link272(&source){
                                    Ok(p)=>{next.mirror364=Some(p);eprintln!("MIRROR_PASS364 linked mode1 actor=false clip_retained=true");}
                                    Err(e)=>eprintln!("MIRROR_PASS364 fallback link: {e}"),
                                }
                            }else{eprintln!("MIRROR_PASS364 fallback injected anchors");}
                        }
                    }

                    let pack375=mirror_pack375_mode();
                    if pack375!=0{
                        let allowed375=pinned351 && final49 && next.exact_shadow269 && gather272==0 && hall_diag.is_none()
                            && next.static_diag280.is_none() && next.kitchen_assembly281.is_none() && night_requested282.is_none();
                        if allowed375 && !mirror558_allowed(){
                            if let Some((source,wanted_fs))=mirror_pack375_source(&frag,&vert,if pack375==4{1}else{pack375}){
                                let vs_expected=format!("{:x}",Sha256::digest(format!("#version 330 core\n\n{vert}").as_bytes()));
                                let base_ok=next.program.is_some_and(|p|mirror_pack375_stage_cert(gl,p,&vs_expected,
                                    "dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0"));
                                if base_ok{
                                    match link272(&source){
                                        Ok(p)=>{
                                            if mirror_pack375_stage_cert(gl,p,&vs_expected,wanted_fs){
                                                next.mirror364=Some(p);
                                                eprintln!("MIRROR_PACK375 linked mode={pack375} alias={p:?} actual_source=true");
                                            }else{gl.delete_program(p);}
                                        },Err(e)=>eprintln!("MIRROR_PACK375 fallback alias link: {e}"),
                                    }
                                }
                            }
                        }
                        if !mirror558_allowed() && next.mirror364.is_none(){eprintln!("MIRROR_PACK375 fallback linked pair");}
                    }
                    next.room_link362=if room_class362_mode()==2 && pinned351{proof362}else{0};
                    if room_class362_mode()!=0{eprintln!("ROOM_CLASS362 raw pair={pinned351} mode={} proof={proof362:016x} linked={:016x}",room_class362_mode(),next.room_link362);}
                    next.kitchen_main_qa=Self::compile_main_qa_set(gl,&vert,&frag,next.exact_shadow269 && gather272==0,link_solid_spans,link_masks351,pinned351,preview359,next.room_link362,&mut next.async357);
                    if let Some((allow,flavor))=night_requested282 {
                        next.night282=Self::compile_night282(gl,&vert,&frag,allow,flavor,false);
                    }
                }
            }
            let normal384=atlas_rgb8_normal384();
            let atlas_begin384=(normal384!=0 && update.atlases.iter().any(Option::is_some)).then(std::time::Instant::now);
            let scene_exact384=normal384!=0 && update.scene.as_ref().is_some_and(|s|s.exact_static280);
            let slots_exact384=normal384==2 && update.atlases.iter().zip(ATLAS_NORMAL384_PINS.iter())
                .all(|(entry,want)|matches!(entry,Some(AtlasPixels::Rgb(_,sha)) if sha.as_str()==*want));
            let rgb384=scene_exact384 && slots_exact384 &&
                gl.get_parameter_i32(glow::PIXEL_UNPACK_BUFFER_BINDING)==0
                && gl.get_parameter_i32(glow::UNPACK_ROW_LENGTH)==0
                && gl.get_parameter_i32(glow::UNPACK_SKIP_ROWS)==0
                && gl.get_parameter_i32(glow::UNPACK_SKIP_PIXELS)==0;
            if atlas_begin384.is_some(){eprintln!("ATLAS_NORMAL384 mode={normal384} exact_scene={scene_exact384} ordered_slots={slots_exact384} rgb_selected={rgb384}");}
            for (i,(slot,image)) in next.atlases.iter_mut().zip(update.atlases).enumerate() {
                if let Some(image)=image {
                    let _atlas377=InstallTrace377::begin("atlas_total",Some(i));
                    *slot=Some(match image{
                        AtlasPixels::Rgba(img)=>Self::texture(gl,img,i==4,i==6)?,
                        AtlasPixels::Rgb(img,digest)=>if normal384==2 && !rgb384{
                            Self::texture(gl,image::DynamicImage::ImageRgb8(img).into_rgba8(),i==4,i==6)?
                        }else{Self::texture_rgb8(gl,img,i==4,i==6,&digest)?},
                    });
                }
            }
            if let Some(begin)=atlas_begin384{eprintln!("ATLAS_NORMAL384 complete mode={normal384} rgb_selected={rgb384} slots={} wall_us={}",next.atlases.iter().filter(|s|s.is_some()).count(),begin.elapsed().as_micros());}
            if let Some(scene) = update.scene { let _mesh377=InstallTrace377::begin("mesh_total",None); next.mesh = Some(Mesh::create(gl,scene,new_solid_spans.take().unwrap_or_default(),remap337,reuse_masks357,weld377)?); }
            #[cfg(all(target_os="windows",feature="room-dev"))] if next.program.is_some()||next.mesh.is_some(){if let (Some(stock),Some(mesh))=(next.program.or(self.program),next.mesh.as_ref().or(self.mesh.as_ref())){bath555::install(gl,stock,mesh.bath555_cert);}}
            Ok(())
        })();
        let commit377=InstallTrace377::begin("commit",None);
        if result.is_ok() {
            if startup_observe358() && (next.program.is_some() || next.mesh.is_some() || next.atlases.iter().any(|a|a.is_some())) {
                self.startup_generation358=self.startup_generation358.saturating_add(1);
                self.first_world358=false;
                self.world_submitted358=false;
                self.startup_used358.clear();
                let ended=static_warm382_play_enabled() && (self.static_warm382.finished || self.static_warm382.failed);
                let started=self.static_warm382.started;
                self.static_warm382=StaticWarm382{generation:self.startup_generation358,failed:ended,started,..Default::default()};
                eprintln!("STARTUP358 resource_generation={} program={} mesh={} atlases={}",self.startup_generation358,next.program.is_some(),next.mesh.is_some(),next.atlases.iter().filter(|a|a.is_some()).count());
            }
            if next.program.is_some() || next.mesh.is_some() { self.shadows.invalidate(); }
            if next.program.is_some() {
                self.uniforms.clear();
                std::mem::swap(&mut self.photo152,&mut next.photo152);
                std::mem::swap(&mut self.height152,&mut next.height152);
                self.liquid_uniform_id127=None;
                self.exact_samplers269=next.exact_samplers269;
                self.base_samplers269=false;
                self.exact_shadow269=next.exact_shadow269;
                self.static_diag280=next.static_diag280;
                self.kitchen_assembly281=next.kitchen_assembly281;
                std::mem::swap(&mut self.program,&mut next.program);
                std::mem::swap(&mut self.depth_only,&mut next.depth_only);
                std::mem::swap(&mut self.night282,&mut next.night282);
                std::mem::swap(&mut self.kitchen_main_qa,&mut next.kitchen_main_qa);
                std::mem::swap(&mut self.room_link362,&mut next.room_link362);
                std::mem::swap(&mut self.mirror364,&mut next.mirror364);
                self.mirror_uniforms364.clear();
                std::mem::swap(&mut self.uniform_depth367_source_ok,&mut next.uniform_depth367_source_ok);
                std::mem::swap(&mut self.depth_family374_link,&mut next.depth_family374_link);
                std::mem::swap(&mut self.light_support369_linked,&mut next.light_support369_linked);
                std::mem::swap(&mut self.shadow_rect372_source_ok,&mut next.shadow_rect372_source_ok);
                std::mem::swap(&mut self.async357,&mut next.async357);
                self.first_complete357=false;
                self.callback_trace360=0;
                self.stagger_cursor360=0;
                self.stagger_after_publish360=false;
                self.night_last282=None;
                self.slice_pair269=next.slice_pair269;
                self.wardrobe_pair273=next.wardrobe_pair273;
            }
            for (current,replacement) in self.atlases.iter_mut().zip(&mut next.atlases) {
                if replacement.is_some() { std::mem::swap(current,replacement); self.applied_anisotropy=None; }
            }
            if next.mesh.is_some() {
                if next.program.is_none() && !shader_update357{
                    if let Some(q)=self.async357.take(){q.destroy(gl);}
                }
                std::mem::swap(&mut self.mesh,&mut next.mesh);
            }
        }
        drop(commit377);
        let _retire377=InstallTrace377::begin("retire_previous",None);
        next.destroy(gl);
        result
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        if let Some(q)=self.async357{q.destroy(gl);}
        self.gpu_phase277.destroy(gl);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.destroy(gl);
        self.shadows.destroy(gl);
        self.bath_mirror.destroy(gl);
        self.scaling.destroy(gl);
        self.performance.destroy(gl);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        self.manual_perf508.destroy(gl);
        if let Some(buffer)=self.liquid_gpu127 {
            gl.delete_vertex_array(buffer.vao);
            gl.delete_buffer(buffer.buffer);
        }
        if let Some(program) = self.program { #[cfg(all(target_os="windows",feature="room-dev"))] {domain521::detach(gl,program);assembly541::detach(gl,program);corridor553::detach(gl,program);bath555::detach(gl,program);bath574::detach(gl,program);wall595_link::detach(gl,program);tile597::detach(gl,program);mirror598::detach(gl,program);kitchen556::detach(gl,program);}gl.delete_program(program); }
        if let Some(program)=self.mirror364{gl.delete_program(program);}
        if let Some(program)=self.night282.and_then(|night|night.program){gl.delete_program(program);}
        for k in self.kitchen_main_qa{
            if let Some((_,variant))=k.masked351{gl.delete_program(variant.program);}
            if let Some(variant)=k.idle353{gl.delete_program(variant.program);}
            #[cfg(all(target_os="windows",feature="room-dev"))] {assembly541::detach(gl,k.program);corridor553::detach(gl,k.program);bath555::detach(gl,k.program);kitchen556::detach(gl,k.program);depthcache561::detach(gl,k.program);wall595_link::detach(gl,k.program);tile597::detach(gl,k.program);}gl.delete_program(k.program);
        }
        if let Some(tex)=self.photo152 {gl.delete_texture(tex);}
        if let Some(tex)=self.height152 {gl.delete_texture(tex);}
        for atlas in self.atlases.into_iter().flatten() { gl.delete_texture(atlas); }
        if let Some(mesh) = self.mesh { mesh.destroy(gl); }
        for (id,..) in self.monitors.into_iter().flatten() { gl.delete_texture(id); }
    }

    unsafe fn apply_anisotropy(&mut self, gl:&glow::Context, requested:u16) {
        if self.applied_anisotropy == Some(requested) { return; }
        self.applied_anisotropy=Some(requested);
        if !gl.supported_extensions().iter().any(|e|e.contains("texture_filter_anisotropic")) { return; }
        let limit=gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).max(1.);
        gl.active_texture(glow::TEXTURE0);
        let mut values=[0.;7];
        for (i,slot) in self.atlases.iter().enumerate() {
            if let Some(atlas)=slot {
                let quality=if i==6 {1.} else if requested==0 {if i==4 {8.} else {4.}} else {requested as f32};
                gl.bind_texture(glow::TEXTURE_2D,Some(*atlas));
                gl.tex_parameter_f32(glow::TEXTURE_2D,glow::TEXTURE_MAX_ANISOTROPY_EXT,quality.clamp(1.,limit));
                #[cfg(feature="room-dev")]
                if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() || overview390_enabled() {
                    values[i]=gl.get_tex_parameter_f32(glow::TEXTURE_2D,glow::TEXTURE_MAX_ANISOTROPY_EXT);
                }
            }
        }
        gl.bind_texture(glow::TEXTURE_2D,None);
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() || overview390_enabled() {
            eprintln!("QA AF: requested={requested}, max={limit}, atlas={values:?}");
        }
    }

    unsafe fn upload(&mut self, gl: &glow::Context, frame: &Frame) {
        gl.active_texture(glow::TEXTURE0);
        for (index,(slot,source)) in self.monitors.iter_mut().zip(&frame.screens).enumerate() {
            // Hidden screens retain their last GPU allocation, but never upload
            // pixels or signal an active screen until their room is visible again.
            if !frame.screen_visibility[index]{continue;}
            if slot.as_ref().map(|s|s.2)!=source.as_ref().map(|image|image.size) {
                if let Some((id,..)) = slot.take() { gl.delete_texture(id); }
            }
            let Some(image) = source else {continue;};
            let [w,h]=image.size.map(|dim|dim as i32);
            if slot.is_none() {
                let Ok(id) = gl.create_texture() else { continue };
                gl.bind_texture(glow::TEXTURE_2D,Some(id));
                gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,w,h,0,glow::RGBA,
                    glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(None));
                for param in [glow::TEXTURE_MIN_FILTER,glow::TEXTURE_MAG_FILTER] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D,param,glow::LINEAR as i32);
                }
                if index<2{
                    gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAX_LEVEL,
                        (w.min(h) as u32).max(1).ilog2().min(4) as i32);
                    gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MIN_FILTER,glow::LINEAR_MIPMAP_LINEAR as i32);
                }
                *slot = Some((id,Default::default(),image.size));
            }
            if let Some((id,previous,_)) = slot {
                let data=&image.pixels;
                if previous.as_ptr() == Arc::as_ptr(data) { continue; }
                gl.bind_texture(glow::TEXTURE_2D,Some(*id));
                if let Some((_,[x,y,width,height]))=image.patch.as_ref().filter(|(base,_)|base.ptr_eq(previous)) {
                    let start=(*y*image.size[0]+*x)*4;
                    let stride=gl.get_parameter_i32(glow::UNPACK_ROW_LENGTH);
                    gl.pixel_store_i32(glow::UNPACK_ROW_LENGTH,w);
                    gl.tex_sub_image_2d(glow::TEXTURE_2D,0,*x as i32,*y as i32,*width as i32,*height as i32,
                        glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(&data[start..])));
                    gl.pixel_store_i32(glow::UNPACK_ROW_LENGTH,stride);
                } else {
                    gl.tex_sub_image_2d(glow::TEXTURE_2D,0,0,0,w,h,glow::RGBA,glow::UNSIGNED_BYTE,
                        glow::PixelUnpackData::Slice(Some(data.as_slice())));
                }
                if index<2 {gl.generate_mipmap(glow::TEXTURE_2D);}
                *previous = Arc::downgrade(data);
                #[cfg(feature="room-dev")]
                if std::env::var_os("OPENANI_QA_SCREEN_UPLOAD").is_some(){eprintln!("QA screen upload: slot={index} wings={}",frame.visible_wings);}
            }
        }
    }

    unsafe fn draw(&mut self, gl: &glow::Context, frame: &Frame,
                   actor: Option<(glow::Texture,Mat4)>, trace277:&mut Option<phase277::Trace>,portrait:bool) -> Option<surface_gl::RoomAtlas> {
        if let Some(t)=&mut *trace277{if actor.is_some() {t.flags|=1;}}
        phase277::mark(gl,trace277,2);
        self.upload(gl,frame);
        self.apply_anisotropy(gl,frame.anisotropy);
        let (program,mesh)=(self.program?,self.mesh.as_ref()?);
        if cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_PORTAL_ENERGY361").is_some()
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
            static LAST361:std::sync::Mutex<Option<([u32;11],[u32;2])>>=std::sync::Mutex::new(None);
            let l=&frame.light;
            let bits=[l.sky.to_bits(),l.zones[0].to_bits(),l.zones[1].to_bits(),
                l.zones[2].to_bits(),l.zones[3].to_bits(),l.ceiling.to_bits(),l.sources[1].to_bits(),
                l.strip[0].to_bits(),l.strip[1].to_bits(),l.strip[2].to_bits(),u32::from(frame.visible_wings)];
            let aux=frame.bath_aux192.map(f32::to_bits);
            if let Ok(mut last)=LAST361.lock(){if *last!=Some((bits,aux)){
                *last=Some((bits,aux));
                eprintln!("PORTAL_ENERGY361 inputs={bits:?}");
                eprintln!("PORTAL_ENERGY361 aux_bits={aux:?}");
            }}
        }
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
            static QA_LIGHT:std::sync::OnceLock<()> = std::sync::OnceLock::new();
            QA_LIGHT.get_or_init(||{
                let samples=gl.get_parameter_i32(glow::SAMPLES);
                eprintln!("QA Light64: GL_SAMPLES={samples}, hour={:.3}, sun={:.4}, sky={:.4}",
                    frame.light.sources[2],frame.light.sources[0],frame.light.sky);
            });
        }
        let [Some(atlas),Some(finishes),Some(editions),Some(kitchen),rug_art,labels,food_art]=self.atlases else { return None };
        let screens = std::array::from_fn::<_,4,_>(|i|if frame.screens[i].is_some(){self.monitors[i].as_ref().map(|t|t.0)}else{None});
        if let Some(mode)=self.static_diag280{
            assert!(static_diag280::eligibility(mesh.exact_static280,actor.is_some(),screens[2].is_some(),
                frame.indirect_mode,frame.light.sources[2],frame.light.sources[0],frame.light.sky),
                "STATIC280 rejected live state: exact_scene={} actor={} tv={} indirect={} hour={} sun={} sky={}",
                mesh.exact_static280,actor.is_some(),screens[2].is_some(),frame.indirect_mode,
                frame.light.sources[2],frame.light.sources[0],frame.light.sky);
            static ONCE:std::sync::OnceLock<()> = std::sync::OnceLock::new();
            ONCE.get_or_init(||eprintln!("STATIC280 valid exact snapshot mode={mode:?} flavor={} actor={} tv={} indirect={} hour={} sun={} sky={}",static_diag280::flavor(),actor.is_some(),screens[2].is_some(),frame.indirect_mode,frame.light.sources[2],frame.light.sources[0],frame.light.sky));
        }
        gl.use_program(Some(program));
        let uniform = |key| self.uniforms.get(gl,program,key);
        let chess=&frame.pose.chess;
        let fog=if frame.visible_wings & interior::LIVING!=0 {frame.pose.cold_fog}else{[0.;2]};
        let kitchen_fx=super::kitchen_fx::Visuals::new(frame.kitchen_effects,frame.pose.kitchen_cook,
            frame.pose.kitchen_vapour,fog,frame.pose.chill,frame.pose.bar_ink);
        let pre324=preshader324::enabled().then(||preshader324::packet(frame.light.sources,frame.light.sky,frame.light.hall_curtain,frame.light.ceiling,frame.light.zones,frame.light.strip,frame.light.rain));
        let upload_main_qa=|target:glow::Program,cache:&UniformCache| {
            let uniform=|key|cache.get(gl,target,key);
            if let Some(values)=pre324.as_ref(){
                let mut active=0;
                for (name,v) in preshader324::NAMES.iter().zip(values){
                    if let Some(loc)=uniform(*name){coverage467::uniform_3_f32_slice(gl,target,Some(&loc),v);active+=1;}
                }
                if active>0 {static PRE324_ONCE:std::sync::Once=std::sync::Once::new();PRE324_ONCE.call_once(||eprintln!("PRE324 packet active uniforms={active}"));}
            }
            for (name,m) in [("vp",frame.matrix),("cup",frame.pose.cup),("hand",frame.pose.hand),
                            ("support",frame.pose.support),("body",frame.pose.body),("pot",frame.pose.service.0),
                            ("bathToys[0]",frame.pose.ducks[0]),("bathToys[1]",frame.pose.ducks[1]),
                            ("remoteModel",frame.pose.remote),("chessBoard",frame.pose.chess.base),("chessLid",frame.pose.chess.lid),
                            ("phoneModel",frame.pose.phone),
                            ("lampArm",frame.light.lamp_arm),("deskLamp",frame.light.desk_lamp),
                            ("ashtray",frame.pose.accessories[0]),("lighter",frame.pose.accessories[1]),
                            ("packBox",frame.pose.accessories[2]),("cigarette",frame.pose.cigarette),
                            ("games[0]",frame.pose.games[0]),("games[1]",frame.pose.games[1]),("games[2]",frame.pose.games[2]),
                            ("books[0]",frame.pose.books[0]),("books[1]",frame.pose.books[1])] {
                coverage467::uniform_matrix_4_f32_slice(gl,target,uniform(name).as_ref(),false,&m.to_cols_array());
            }
            coverage467::uniform_1_f32(gl,target,uniform("roomTime").as_ref(),frame.pose.clock);
            coverage467::uniform_1_f32(gl,target,uniform("bedsideLevel115").as_ref(),frame.light.bedside_level115);
            coverage467::uniform_1_f32(gl,target,uniform("weatherRain").as_ref(),frame.light.rain);
            if cfg!(feature="room-dev") {
                static QUALITY:std::sync::Once=std::sync::Once::new();
                QUALITY.call_once(||eprintln!("ROOM_QUALITY indirect={} kitchen={} scale={}",frame.indirect_mode,frame.kitchen_effects,frame.render_scale));
            }
            coverage467::uniform_1_i32(gl,target,uniform("indirectMode").as_ref(),i32::from(frame.indirect_mode));
            coverage467::uniform_1_f32(gl,target,uniform("contactStrength158").as_ref(),frame.contact_strength158);
            coverage467::uniform_1_i32(gl,target,uniform("tubFilling").as_ref(),i32::from(frame.pose.filling));
            coverage467::uniform_1_f32(gl,target,uniform("hallCurtain").as_ref(),frame.light.hall_curtain);
            coverage467::uniform_1_f32(gl,target,uniform("hallCurtainLag").as_ref(),frame.light.hall_curtain_lag);
            coverage467::uniform_4_f32_slice(gl,target,uniform("curtainDynamics").as_ref(),&frame.light.curtain_dynamics);
            coverage467::uniform_1_f32(gl,target,uniform("roomSash").as_ref(),frame.light.sash);
            coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("handset205").as_ref(),false,&frame.pose.handset_205.to_cols_array());
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathTube205").as_ref(),&frame.pose.bath_tube205);
            coverage467::uniform_1_f32(gl,target,uniform("showerFlow").as_ref(),if frame.visible_wings & interior::BATH!=0 {frame.pose.shower_flow}else{0.});
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathMixer203").as_ref(),&frame.pose.bath_mixer203);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathWater49").as_ref(),&frame.pose.bath_water49);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathHit258").as_ref(),&frame.pose.bath_hit258);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathGlass258").as_ref(),&frame.pose.bath_glass258);
            coverage467::uniform_1_f32(gl,target,uniform("bathPlug258").as_ref(),frame.pose.bath_plug258);
            for (i,m) in frame.pose.bath_dose258.iter().enumerate(){
                let name=if i==0{"bathDoseSea258"}else{"bathDoseYuzu258"};
                coverage467::uniform_matrix_4_f32_slice(gl,target,uniform(name).as_ref(),false,&m.to_cols_array());
            }
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathAdditive258").as_ref(),&frame.pose.bath_additive258);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathFoamHand258").as_ref(),&frame.pose.bath_foam_hand258);
            coverage467::uniform_3_f32_slice(gl,target,uniform("bathWet204").as_ref(),&frame.pose.bath_wet204);
            coverage467::uniform_1_f32(gl,target,uniform("bathService229").as_ref(),frame.pose.bath_service229);
            if chess.pieces.batches.iter().any(|b| b.1>0) {
                coverage467::uniform_4_f32_slice(gl,target,uniform("men[0]").as_ref(),&chess.pieces.data);
            }
            coverage467::uniform_1_i32_slice(gl,target,uniform("chessTargets[0]").as_ref(),&chess.targets);
            coverage467::uniform_4_f32_slice(gl,target,uniform("chessMarks").as_ref(),&chess.marks);
            coverage467::uniform_4_f32_slice(gl,target,uniform("accents[0]").as_ref(),frame.pose.accents.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("papers[0]").as_ref(),frame.pose.papers.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("floors[0]").as_ref(),frame.pose.floors.as_flattened());
            coverage467::uniform_1_i32(gl,target,uniform("bedStyle").as_ref(),frame.pose.bed_style as i32);
            coverage467::uniform_1_i32(gl,target,uniform("deskStyle").as_ref(),frame.pose.desk_style as i32);
            coverage467::uniform_1_f32(gl,target,uniform("rumpled152").as_ref(),frame.pose.rumpled152);
            let count=if uniform("landing[9]").is_some(){10}else{9};
            coverage467::uniform_4_f32_slice(gl,target,uniform("landing[0]").as_ref(),frame.pose.landing[..count].as_flattened());
            let decal=&frame.pose.footprints124;
            coverage467::uniform_1_i32(gl,target,uniform("extraLandingCount124").as_ref(),decal.count);
            if decal.count>0{
                coverage467::uniform_4_f32_slice(gl,target,uniform("extraLanding124[0]").as_ref(),
                    decal.rows[..decal.count as usize*2].as_flattened());
            }
            coverage467::uniform_4_f32_slice(gl,target,uniform("splashes[0]").as_ref(),frame.pose.ripples.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("guestRows[0]").as_ref(),frame.pose.guest_drape.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("smokeTrail[0]").as_ref(),frame.pose.mist.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("editBounds").as_ref(),&frame.pose.edit_bounds);
            coverage467::uniform_1_i32(gl,target,uniform("chessCheck").as_ref(),chess.check);
            coverage467::uniform_2_f32(gl,target,uniform("carried").as_ref(),frame.carried[0] as u8 as f32,frame.carried[1] as u8 as f32);
            coverage467::uniform_1_f32(gl,target,uniform("packFold").as_ref(),frame.pose.pack_fold);
            coverage467::uniform_2_f32(gl,target,uniform("overhead").as_ref(),frame.light.ceiling,frame.pose.rocker);
            coverage467::uniform_2_f32_slice(gl,target,uniform("soleLengths").as_ref(),&frame.light.sole_lengths);
            coverage467::uniform_2_f32_slice(gl,target,uniform("windowSlope").as_ref(),&frame.light.slope);
            coverage467::uniform_1_f32(gl,target,uniform("skyAmount").as_ref(),frame.light.sky);
            coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("kitchenTray").as_ref(),false,&frame.pose.kitchen_tray.to_cols_array());
            coverage467::uniform_4_f32_slice(gl,target,uniform("heldPour120").as_ref(),&frame.pose.held_pour120);
            if frame.pose.held_pour120[0]>0.{
                coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("heldSource120").as_ref(),false,&frame.pose.held_source120.to_cols_array());
            }
            coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("utensil115").as_ref(),false,&frame.pose.utensil115.to_cols_array());
            coverage467::uniform_4_f32_slice(gl,target,uniform("mealLanding[0]").as_ref(),frame.pose.loose_meals.as_flattened());
            if frame.visible_wings & interior::LIVING!=0{
                coverage467::uniform_4_f32_slice(gl,target,uniform("applianceState[0]").as_ref(),frame.pose.appliance.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("microwaveState").as_ref(),&frame.pose.microwave);
            coverage467::uniform_1_f32(gl,target,uniform("microwaveHasDish").as_ref(),frame.pose.microwave_food);
                coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("applianceTransfer").as_ref(),false,&frame.pose.appliance_transfer.to_cols_array());
            }
            let mut bar_mix=frame.pose.bar_mix;
            if frame.visible_wings & interior::BEVERAGES==0 {bar_mix[3]=0.;}
            coverage467::uniform_4_f32_slice(gl,target,uniform("barMix").as_ref(),&bar_mix);
            coverage467::uniform_4_f32_slice(gl,target,uniform("barInk").as_ref(),&kitchen_fx.bar_ink);
            if bar_mix[3]>0.5 {
                if let Some(ink)=frame.pose.bar_stream_ink {
                    coverage467::uniform_3_f32_slice(gl,target,uniform("barStreamInk").as_ref(),&ink);
                }
            }
            coverage467::uniform_4_f32_slice(gl,target,uniform("barFlavor").as_ref(),&frame.pose.bar_flavor);
            coverage467::uniform_4_f32_slice(gl,target,uniform("barMove").as_ref(),&frame.pose.bar_move);
            coverage467::uniform_4_f32_slice(gl,target,uniform("sourceFill[0]").as_ref(),frame.pose.source_fill.as_flattened());
            if frame.visible_wings & interior::BEVERAGES!=0 {
                coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("bevMatrix").as_ref(),false,&frame.pose.beverage.to_cols_array());
                let mut beverage_state=frame.pose.beverage_state;
                if frame.visible_wings & interior::LIVING==0 {beverage_state[1]=0.;}
                coverage467::uniform_4_f32_slice(gl,target,uniform("bevState").as_ref(),&beverage_state);
                let mut sites=frame.pose.beverage_sites;
                for point in &mut sites {
                    if point[3]>0. && (point[3] as u8)&frame.visible_wings==0 {point[3]= -1.;}
                }
                coverage467::uniform_4_f32_slice(gl,target,uniform("bevSites[0]").as_ref(),sites.as_flattened());
                coverage467::uniform_4_f32_slice(gl,target,uniform("bevChill[0]").as_ref(),kitchen_fx.chill.as_flattened());
    
            }
    
            coverage467::uniform_2_f32_slice(gl,target,uniform("prep101").as_ref(),&frame.pose.prep101);
            coverage467::uniform_1_i32(gl,target,uniform("cookFx98").as_ref(),i32::from(frame.kitchen_effects>=2));
            coverage467::uniform_1_f32(gl,target,uniform("hoodLamp100").as_ref(),frame.pose.hood_lamp);
            coverage467::uniform_2_f32_slice(gl,target,uniform("coldFog").as_ref(),&kitchen_fx.fog);
            coverage467::uniform_2_f32_slice(gl,target,uniform("fridgeDoors").as_ref(),&frame.pose.fridge_doors);
            coverage467::uniform_4_f32_slice(gl,target,uniform("foodState").as_ref(),&frame.pose.food_state);
            coverage467::uniform_4_f32_slice(gl,target,uniform("foodDrawers").as_ref(),&frame.pose.food_drawers);
            coverage467::uniform_4_f32_slice(gl,target,uniform("foodUnpack").as_ref(),&frame.pose.food_unpack);
            coverage467::uniform_3_f32_slice(gl,target,uniform("foodLidPivot").as_ref(),&frame.pose.food_lid_pivot.to_array());
            coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("foodTransform").as_ref(),false,&frame.pose.food_transform.to_cols_array());
            coverage467::uniform_1_i32(gl,target,uniform("fridgeNoteMask").as_ref(),i32::from(frame.pose.fridge_note));
            coverage467::uniform_4_f32_slice(gl,target,uniform("kitchenCabinetDoors").as_ref(),&frame.pose.cabinet_doors[..4]);
            coverage467::uniform_1_f32(gl,target,uniform("kitchenCabinetEnd").as_ref(),frame.pose.cabinet_doors[4]);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathAccess192").as_ref(),&frame.pose.bath_access192);
            coverage467::uniform_1_f32(gl,target,uniform("basinTail49").as_ref(),frame.pose.basin_tail49);
            coverage467::uniform_2_f32_slice(gl,target,uniform("bathScreen2").as_ref(),&frame.pose.bath_screen2);
            coverage467::uniform_matrix_4_f32_slice(gl,target,uniform("bathServiceTowel204").as_ref(),false,&frame.pose.bath_towel204.to_cols_array());
            coverage467::uniform_1_f32(gl,target,uniform("bathBridge203").as_ref(),frame.pose.bath_bridge203);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathDaily203").as_ref(),&frame.pose.bath_daily203);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathHands258").as_ref(),&frame.pose.bath_hands258);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathSoap241").as_ref(),&frame.pose.bath_soap241);
            coverage467::uniform_1_f32(gl,target,uniform("bathMakeup205").as_ref(),frame.pose.bath_makeup205);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathKitState204").as_ref(),&frame.pose.bath_kit_state204);
            for (name,m) in ["bathKit204[0]","bathKit204[1]","bathKit204[2]","bathKit204[3]","bathKit204[4]","bathKit204[5]","bathKit204[6]"].into_iter().zip(frame.pose.bath_kit204.iter()){
                coverage467::uniform_matrix_4_f32_slice(gl,target,uniform(name).as_ref(),false,&m.to_cols_array());
            }
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathLiner204").as_ref(),&frame.pose.bath_liner204);
            coverage467::uniform_4_f32_slice(gl,target,uniform("toilet202").as_ref(),&frame.pose.toilet202);
            coverage467::uniform_3_f32_slice(gl,target,uniform("toiletFlow258").as_ref(),&frame.pose.toilet_flow258);
            coverage467::uniform_2_f32_slice(gl,target,uniform("toiletPress202").as_ref(),&frame.pose.toilet_press202);
            for (name,v) in [("lights",frame.light.sources),("joints",frame.pose.joints),("wardrobeMotion",frame.pose.wardrobe_motion),("contact",frame.pose.contact),
                             ("freeContact",frame.pose.free_contact),
                             ("drawers",frame.pose.drawers),("seated",frame.pose.seated),("bedMotion",frame.pose.bed_motion),
                             ("lounge",frame.pose.lounge),("opponent",frame.pose.opponent),("home",frame.pose.home),
                             ("throwMotion",frame.pose.throw_motion),
                             ("dining",frame.pose.dining),
                             ("water",frame.pose.water),
                             ("kitchenCook",kitchen_fx.cook),("cookFlow91",frame.pose.cook_flow),
                             ("kitchenVapor",kitchen_fx.vapour[0]),("kitchenBowlVapor",kitchen_fx.vapour[1]),("kitchenDishVapor",kitchen_fx.vapour[2]),("prepState",frame.pose.prep),("fryState",frame.pose.fry),("fronts",frame.pose.galley[0]),("baking",frame.pose.galley[1]),("drinks",frame.pose.galley[2]),("pantry",frame.pose.galley[3]),("mixes",frame.pose.galley[4]),("surfaceTilt",frame.pose.galley[5]),("teaState",frame.pose.tea),("teaPrep108",frame.pose.tea_prep108),("teaCargo108",frame.pose.tea_cargo108),("teaPacket108",frame.pose.tea_packet108),("teaSip",frame.pose.sip),
                             ("liquid",frame.pose.liquid),("serving",frame.pose.service.1),
                             ("smoking",frame.pose.smoking),("props",frame.pose.props),
                             ("computer",frame.pose.computer),("roomStrip",frame.light.strip),("zones",frame.light.zones),
                             ("buttons",frame.pose.buttons),
                             ("footA",frame.light.feet[0]),("footB",frame.light.feet[1]),("resident",frame.light.resident)] {
                coverage467::uniform_4_f32_slice(gl,target,uniform(name).as_ref(),&v);
            }
            coverage467::uniform_2_f32_slice(gl,target,uniform("bathAux192").as_ref(),&frame.bath_aux192);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathAir203").as_ref(),&frame.bath_air203.0);
            coverage467::uniform_4_f32_slice(gl,target,uniform("towelLaundry225").as_ref(),&frame.towel_laundry225);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathWarmer222").as_ref(),&frame.bath_warmer222);
            coverage467::uniform_1_i32(gl,target,uniform("bathTextiles2").as_ref(),frame.bath_textiles2);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathWipeA203").as_ref(),&frame.bath_air203.1);
            coverage467::uniform_4_f32_slice(gl,target,uniform("bathWipeB203").as_ref(),&frame.bath_air203.2);
            if let Some(trail)=uniform("bathTrace258[0]"){
                coverage467::uniform_4_f32_slice(gl,target,Some(&trail),frame.bath_trace258.0.as_flattened());
                coverage467::uniform_4_f32_slice(gl,target,uniform("bathTraceLife258[0]").as_ref(),frame.bath_trace258.1.as_flattened());
                coverage467::uniform_4_f32_slice(gl,target,uniform("bathTraceLive258").as_ref(),&frame.bath_trace258.2);
            }
            coverage467::uniform_1_f32(gl,target,uniform("bathPrivacy203").as_ref(),frame.bath_privacy203);
            coverage467::uniform_3_f32_slice(gl,target,uniform("eye").as_ref(),&frame.eye.to_array());
            coverage467::uniform_2_f32(gl,target,uniform("activeScreen").as_ref(),screens[0].is_some() as u8 as f32,
                screens[1].is_some() as u8 as f32);
            coverage467::uniform_2_f32_slice(gl,target,uniform("fingerRelease132").as_ref(),&frame.finger_release);
            coverage467::uniform_4_f32_slice(gl,target,uniform("deskGlow130[0]").as_ref(),frame.desk_glow.as_flattened());
            coverage467::uniform_4_f32_slice(gl,target,uniform("deskDisplay140").as_ref(),&frame.desk_display140);
            coverage467::uniform_4_f32_slice(gl,target,uniform("deskRig141").as_ref(),&frame.desk_rig141);
            coverage467::uniform_2_f32(gl,target,uniform("osScreen").as_ref(),frame.system[0] as u8 as f32,frame.system[1] as u8 as f32);
            coverage467::uniform_1_i32(gl,target,uniform("tvOn").as_ref(),i32::from(screens[2].is_some()));
            coverage467::uniform_1_i32(gl,target,uniform("tvBgra").as_ref(),i32::from(frame.tv_bgra));
            coverage467::uniform_1_f32(gl,target,uniform("phoneLift154").as_ref(),frame.pose.phone_lift154);
            coverage467::uniform_4_f32(gl,target,uniform("phoneState").as_ref(),frame.phone[0],frame.phone[1],frame.phone[2],
                (screens[3].is_some() && frame.pose.phone_lift154>0.) as u8 as f32);
        };
        upload_main_qa(program,&self.uniforms);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_mask(true);
        gl.depth_func(glow::LEQUAL);
        gl.clear_depth_f32(1.);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::BLEND);
        gl.bind_vertex_array(Some(mesh.vao));
        let exact_uniform=uniform("exactLiquidId127");
        let mut draw_liquid127=false;
        if let Some(exact_uniform)=exact_uniform.as_ref() {
            let id=(frame.pose.beverage_state[0] as usize).wrapping_sub(1);
            let model=frame.pose.beverage;
            let visible=mesh.known_liquid_cavity127 && matches!(id,4|5)
                && frame.visible_wings & interior::BEVERAGES!=0
                && portal_visible(frame.matrix,model.transform_point3(super::liquid_cap127::PIVOT127+Vec3::Y*0.075),Vec3::splat(0.14));
            let mut desired_id=-1;
            if visible {
                let fraction=frame.pose.source_fill[id/4][id%4];
                if let Some(cut)=self.liquid_cut127.update(id,model,fraction,true) {
                    if self.liquid_gpu127.is_none() {
                        if let Ok((vao,buffer))=layout(gl) {
                            self.liquid_gpu127=Some(LiquidGpu127{vao,buffer,stamp:None,count:0});
                            // Only layout() changed the mesh VAO binding.
                            gl.bind_vertex_array(Some(mesh.vao));
                        }
                    }
                    if let Some(gpu)=self.liquid_gpu127.as_mut() {
                        if Some(cut.stamp)!=gpu.stamp {
                            // Clear liquid's side borders glass, not air. Its
                            // visible side is the wet authored glass shader;
                            // avoid blending a duplicate clear side wall.
                            let cap=cut.vertices[cut.side_count..].iter().map(|v|{
                                let p=super::liquid_cap127::PIVOT127+vec3(v[0],v[1],v[2]);
                                [p.x,p.y,p.z,v[3],v[4],v[5],-20.-cut.id as f32,1.,0.8,0.9,0.89,28.,103.,1.,1.]
                            }).collect::<Vec<interior::Vertex>>();
                            gl.bind_buffer(glow::ARRAY_BUFFER,Some(gpu.buffer));
                            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER,bytes(&cap),glow::STREAM_DRAW);
                            gpu.count=cap.len() as i32;
                            gpu.stamp=Some(cut.stamp);
                        }
                        coverage467::uniform_4_f32_slice(gl,program,uniform("exactLiquidPlane127").as_ref(),&cut.plane_local);
                        desired_id=id as i32;
                        draw_liquid127=gpu.count>0;
                        #[cfg(feature="room-dev")]
                        if draw_liquid127 && std::env::var_os("OPENANI_QA_EXACT_LIQUID127").is_some(){
                            static ONCE:std::sync::OnceLock<()> = std::sync::OnceLock::new();
                            ONCE.get_or_init(||eprintln!("LIQUID127_EXACT_DRAW id={id} vertices={} plane={:?}",gpu.count,cut.plane_local));
                        }
                    }
                }
            }
            // Program reload invalidates this cache. Idle does not repeat
            // the upload; leaving a held pour resets the shader to legacy.
            if self.liquid_uniform_id127!=Some(desired_id){
                coverage467::uniform_1_i32(gl,program,Some(exact_uniform),desired_id);
                self.liquid_uniform_id127=Some(desired_id);
            }
        }
        phase277::mark(gl,trace277,3);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,1);
        #[cfg(all(target_os="windows",feature="room-dev"))] let doortrace565_shadow=super::doortrace565::scope("doortrace565-game.tsv","shadow_begin","shadow_end",[0;8]);
        let depth=self.shadows.prepare(gl,program,&self.uniforms,mesh,frame,self.exact_shadow269,
            self.shadow_rect372_source_ok,actor.is_none());
        #[cfg(all(target_os="windows",feature="room-dev"))] drop(doortrace565_shadow);
        #[cfg(all(target_os="windows",feature="room-dev"))] super::doortrace565::event("doortrace565-game.tsv","shadow_tiles",[self.shadows.tiles277 as u64,0,0,0,0,0,0,0]);
        // Atlas reuse leaves cached transforms on the old program. Both
        // program routes read the same resulting depth textures and matrices
        // without rebuilding or timing another shadow pass.
        if self.night282.is_some() {
            if let Some(atlas)=depth.as_ref() {
                for (name,(view,enabled)) in ["sunView","pendantView","taskView","hallView"].into_iter()
                    .zip(atlas.views.iter().zip(atlas.enabled))
                {
                    if enabled>0.5 {
                        coverage467::uniform_matrix_4_f32_slice(gl,program,uniform(name).as_ref(),false,&view.to_cols_array());
                    }
                }
            }
        }
        phase277::mark(gl,trace277,4);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,2);
        if let Some(t)=&mut *trace277{
            t.tiles=self.shadows.tiles277;
            if t.tiles>0{t.flags|=2;}
        }
        coverage467::uniform_1_i32(gl,program,uniform("actorPresent").as_ref(),i32::from(actor.is_some()));
        if let Some((_,view))=actor {
            coverage467::uniform_matrix_4_f32_slice(gl,program,uniform("actorView").as_ref(),false,&view.to_cols_array());
        }
        coverage467::uniform_1_i32(gl,program,uniform("rugArtReady").as_ref(),i32::from(rug_art.is_some()));
        let textures=[("atlas",atlas),("finishes",finishes),("editions",editions),("kitchenAtlas",kitchen),
            ("displayA",screens[0].unwrap_or(atlas)),("displayB",screens[1].unwrap_or(atlas)),
            ("television",screens[2].unwrap_or(atlas)),
            ("phoneScreen",screens[3].unwrap_or(atlas)),
            ("occluders",depth.as_ref().map_or(atlas,|d|d.depth)),
            ("actorDepth",actor.map_or(atlas,|a|a.0)),
            ("bedroomRugArt",rug_art.unwrap_or(finishes)),("drinkLabels",labels.unwrap_or(finishes)),
            ("food107Atlas",food_art.unwrap_or(finishes))];
        let photo=self.photo152.map(|tex|("picture152",tex));
        if self.height152.is_some(){
            coverage467::uniform_2_f32_slice(gl,program,uniform("phoneBounce146Test").as_ref(),&phone_bounce_live146::controls());
        }
        let extra=self.height152.map(|tex|("bedHeight152",tex));
        // QA opt-in until matched picture/performance tests approve it.
        #[cfg(feature="room-dev")]
        let fixed_samplers=self.exact_samplers269 && {
            static QA:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
            *QA.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
                std::env::var_os("OPENANI_QA_SAMPLERS269").is_some())
        };
        #[cfg(not(feature="room-dev"))]
        let fixed_samplers=false;
        for (i,(name,texture)) in textures.into_iter().chain(extra).chain(photo).enumerate() {
            let i=if i==14 {15}else{i}; // Unit 14 belongs to the bathroom reflection.
            gl.active_texture(glow::TEXTURE0+i as u32);
            gl.bind_sampler(i as u32,None);
            gl.bind_texture(glow::TEXTURE_2D,Some(texture));
            // Sampler uniform values live on the linked program. Dynamic
            // texture names still bind here; optional texture slots retain
            // their baseline uploads, as does every unrecognized program.
            if !fixed_samplers || !self.base_samplers269 || i>=13 {
                coverage467::uniform_1_i32(gl,program,uniform(name).as_ref(),i as i32);
            }
        }
        self.base_samplers269=fixed_samplers;
        let bounds_unit298=hall_bounds298::supported(gl);
        let bounds_texture298=depth.as_ref().and_then(|a|a.hall_bounds298);
        if bounds_unit298 {
            gl.active_texture(glow::TEXTURE0+16);gl.bind_sampler(16,None);
            gl.bind_texture(glow::TEXTURE_2D,Some(bounds_texture298.unwrap_or(atlas)));
            coverage467::uniform_1_i32(gl,program,uniform("hallBounds298").as_ref(),16);
            coverage467::uniform_1_i32(gl,program,uniform("hallBoundsReady298").as_ref(),i32::from(bounds_texture298.is_some()));
            if bounds_texture298.is_some() && uniform("hallBoundsReady298").is_some() {
                static LOG298:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                LOG298.get_or_init(||eprintln!("SHADOW_BOUNDS298 active exact atlas"));
            }
            gl.active_texture(glow::TEXTURE0);
        }
        phase277::mark(gl,trace277,5);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,3);
        let iso281=self.kitchen_assembly281.is_some();
        // Same live material and sampler inputs as base. A mirror-only
        // variant does not own any textures, atlas, camera or depth state.
        let alt364=if !iso281 && !portrait && mesh.exact_static280 && mirror558_main_scope(gl)
            && (mirror_pack375_mode()==0 || (mesh.mirror_pack375 && actor.is_none() && frame.render_scale==100 && frame.anisotropy==16 && frame.indirect_mode==1 && frame.kitchen_effects==2 && frame.shadow_quality==2048))
            && !draw_liquid127 && self.liquid_uniform_id127.is_none_or(|v|v<0)
            && frame.bath_mirror_enabled && frame.visible_wings&interior::BATH!=0
            && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && frame.eye.x>=3.88 && frame.eye.z>=4.28
            && portal_visible(frame.matrix,vec3(4.881,1.622,6.859),vec3(0.33,0.398,0.002)){
            self.mirror364.map(|p|{
                let cache=&self.mirror_uniforms364;
                gl.use_program(Some(p));
                upload_main_qa(p,cache);
                let target=|name|cache.get(gl,p,name);
                for (name,v) in [("exactLiquidId127",-1),("shadowPass",0),("livingDepthOnly",0),
                    ("southStage",0),("brewHandsOnly109",0),("actorPresent",0),("mirrorDepth332",0)]{
                    coverage467::uniform_1_i32(gl,p,target(name).as_ref(),v);
                }
                coverage467::uniform_1_f32(gl,p,target("cardRadius").as_ref(),0.);
                coverage467::uniform_1_i32(gl,p,target("rugArtReady").as_ref(),i32::from(rug_art.is_some()));
                let mask=depth.as_ref().map_or([0.;4],|d|d.enabled);
                coverage467::uniform_4_f32_slice(gl,p,target("shadowMask").as_ref(),&mask);
                if let Some(d)=depth.as_ref(){
                    for (i,name) in ["sunView","pendantView","taskView","hallView"].into_iter().enumerate(){
                        if mask[i]>0.5{coverage467::uniform_matrix_4_f32_slice(gl,p,target(name).as_ref(),false,&d.views[i].to_cols_array());}
                    }
                }
                if self.height152.is_some(){
                    coverage467::uniform_2_f32_slice(gl,p,target("phoneBounce146Test").as_ref(),&phone_bounce_live146::controls());
                }
                for (i,(name,_)) in textures.into_iter().chain(extra).chain(photo).enumerate(){
                    coverage467::uniform_1_i32(gl,p,target(name).as_ref(),if i==14{15}else{i as i32});
                }
                if bounds_unit298{
                    coverage467::uniform_1_i32(gl,p,target("hallBounds298").as_ref(),16);
                    coverage467::uniform_1_i32(gl,p,target("hallBoundsReady298").as_ref(),i32::from(bounds_texture298.is_some()));
                }
                gl.use_program(Some(program));
                (p,cache)
            })
        }else{None};
        // Attempt the new raster only in the existing stage-12 real callback, then require its real fence.
        // The old square path and all existing alt364/raster/GL-state tests are unaffected.
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mirror581_stamp=alt364.map(|(p,_)|(gl as *const _ as usize,p));
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mirror581_warming=ordinary478_guard::mirror581_prevalidated()&&!self.static_warm382.finished
            && !self.static_warm382.failed&&self.static_warm382.stage==12&&!self.static_warm382.awaiting
            && self.static_warm382.mirror581_ctx.is_none()&&mirror581_stamp.is_some()
            && gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()
            && gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none();
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mirror581_on=ordinary478_guard::mirror581_prevalidated()&&!self.static_warm382.failed
            && (mirror581_warming||self.static_warm382.finished&&mirror581_stamp.is_some()&&self.static_warm382.mirror581_ctx==mirror581_stamp);
        #[cfg(not(all(target_os="windows",feature="room-dev")))]
        let mirror581_on=false;
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mirror589_warming=static_warm382_mirror589_index(self.static_warm382.stage).filter(|&idx|{
            if self.static_warm382.finished||self.static_warm382.failed||self.static_warm382.awaiting||self.static_warm382.mirror589_ctx[idx].is_some()||mirror581_stamp.is_none(){return false;}
            let mut vp=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut vp);
            frame.eye.to_array().map(f32::to_bits)==warm589_eye(idx)&&frame.matrix.to_cols_array().map(f32::to_bits)==warm589_matrix(idx)
                && vp[2..]==[1920,1080]&&frame.render_scale==100&&frame.anisotropy==16&&frame.shadow_quality==2048
                && frame.pose.home[..2]==[1.,1.]&&frame.visible_wings==(if bath590_enabled()&&idx==1{71}else{70})&&frame.pose.variants==1206857
                && gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none()
        });
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mirror589_on:[bool;3]=std::array::from_fn(|idx|static_warm382_mirror589_enabled()&&!self.static_warm382.failed&& (idx!=2||bath592_enabled()&&frame.eye.to_array().map(f32::to_bits)==BATH592_EYE&&frame.matrix.to_cols_array().map(f32::to_bits)==BATH592_MATRIX)
            &&(mirror589_warming==Some(idx)||self.static_warm382.finished&&mirror581_stamp.is_some()&&self.static_warm382.mirror589_ctx[idx]==mirror581_stamp));
        #[cfg(not(all(target_os="windows",feature="room-dev")))]
        let mirror589_on=[false;3];
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let (allow598,warming598,stamp598)={let stamp=(gl as *const _ as usize,program);let profile=alt364.is_some()&&mesh.mirror598_cert&&mirror598_enabled()&&mirror598::ready(gl,program)&&!self.static_warm382.failed;
            let warm=warm598_index(self.static_warm382.stage).filter(|_|profile&&!self.static_warm382.finished&&!self.static_warm382.awaiting&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none());
            let live=profile&&self.static_warm382.finished&&self.static_warm382.mirror598_ctx==[Some(stamp);2]&&mirror598::synced(gl,program);mirror598::begin();(if warm.is_some(){Some(true)}else if live{Some(false)}else{None},warm,stamp)};
        #[cfg(not(all(target_os="windows",feature="room-dev")))] let allow598:Option<bool>=None;
        let bath_mirror=!iso281 && if (mirror_pass364_mode()==3 || matches!(mirror_pack375_mode(),3|4)) && alt364.is_some(){
            // Diagnostic only: same Frame/camera/pose/clock, full stock then
            // specialized render. No readbacks in timed control/on.
            if self.bath_mirror.draw(gl,frame,mesh,program,&self.uniforms,None,false,[false;3],None){
                let a=self.bath_mirror.pixels364(gl);
                let rendered=self.bath_mirror.draw(gl,frame,mesh,program,&self.uniforms,alt364,false,[false;3],None);
                let b=self.bath_mirror.pixels364(gl);
                let actual375=mirror_pack375_mode()==0 || self.bath_mirror.packet375_exact(); let exact=rendered && actual375 && a.as_ref().zip(b.as_ref()).is_some_and(|(x,y)|x==y);
                if matches!(mirror_pack375_mode(),3|4){eprintln!("MIRROR_PACK375 verify mode={} actual_two_packets={actual375} exact_rgba8_depth24={exact}",mirror_pack375_mode());}else{eprintln!("MIRROR_PASS364 verify exact_rgba_depth={exact}");}
                if exact{true}else{
                    // Reject and return original visible reflection even on a mismatch.
                    self.bath_mirror.draw(gl,frame,mesh,program,&self.uniforms,None,false,[false;3],None)
                }
            }else{false}
        }else{self.bath_mirror.draw(gl,frame,mesh,program,&self.uniforms,alt364,mirror581_on,mirror589_on,allow598)};
        phase277::mark(gl,trace277,6);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,4);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        {
            let (raster,packets,rect_alias)=if bath_mirror{self.bath_mirror.snapshot581()}else{([0;2],[0;2],false)};
            if mirror581_warming{
                if bath_mirror&&rect_alias&&raster==[512,384]&&packets==[90096,62820]{
                    if let Some((ctx,program))=mirror581_stamp{
                        self.static_warm382.mirror581_pending=Some((ctx,12,program));
                        eprintln!("MIRROR581 WARM_ACTUAL raster=512x384 exact_two_packets=true awaiting_real_fence=true");
                    }
                }else{
                    self.static_warm382.mirror581_pending=None;
                    eprintln!("MIRROR581 WARM_NOT_PROVEN original_square_only_fallback=true raster={raster:?} packets={packets:?}");
                }
            }
            if let Some(idx)=static_warm382_mirror589_index(self.static_warm382.stage).filter(|_|!self.static_warm382.finished&&!self.static_warm382.failed&&!self.static_warm382.awaiting){
                if mirror589_warming==Some(idx)&&bath_mirror&&mirror589_on[idx]&&raster==MIRROR589_RASTERS[idx]&&packets==[90096,62820]
                    &&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none(){
                    if let Some((ctx,program))=mirror581_stamp{
                        self.static_warm382.mirror589_pending=Some((ctx,self.static_warm382.stage,program));
                        eprintln!("MIRROR589 WARM_ACTUAL stage={} raster={raster:?} exact_two_packets=true awaiting_real_fence=true",self.static_warm382.stage);
                    }
                }else{
                    self.static_warm382.mirror589_pending=None;
                    eprintln!("MIRROR589 WARM_NOT_PROVEN stage={} raster={raster:?} packets={packets:?} this_shape_stock_fallback=true",self.static_warm382.stage);
                }
            }
            self.bath577.mirror581(mirror581_on,bath_mirror,raster,packets,rect_alias);
            self.bath577.mirror589(mirror589_on,bath_mirror,raster,packets);
            let paid598=mirror598::work();if let Some(i)=warming598{if bath_mirror&&paid598==MIRROR598_WORK[i]&&mirror598::synced(gl,program)&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none(){self.static_warm382.mirror598_pending=Some((stamp598.0,self.static_warm382.stage,program));eprintln!("MIRROR598 WARM_ACTUAL actual_default=true stage={} raster={raster:?} paid={paid598:?} awaiting_real_fence=true",self.static_warm382.stage);}else{self.static_warm382.mirror598_pending=None;eprintln!("MIRROR598 WARM_NOT_PROVEN stage={} paid={paid598:?} stock_fallback=true",self.static_warm382.stage);}}
            self.bath577.mirror598(allow598.is_some(),paid598);
        }
        if let Some(t)=&mut *trace277{if bath_mirror{t.flags|=4;}}
        if bath_mirror{coverage467::uniform_1_i32(gl,program,uniform("actorPresent").as_ref(),i32::from(actor.is_some()));}
        gl.clear(glow::DEPTH_BUFFER_BIT);
        if iso281 {
            // Both modes shade the identical six GLB ranges in the same
            // original order, using the usual viewport, samplers and LEQUAL.
            assert!(frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && frame.depth_prepass
                && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE),
                "ASSEMBLY281 outside ordinary opaque QA view");
            let mut exact=mesh.sections.iter().filter(|s|s.kitchen_assembly281);
            let s=exact.next().expect("ASSEMBLY281 missing exact Kitchen geometry");
            assert!(exact.next().is_none() && s.depth_ranges.len()==6);
            phase277::mark(gl,trace277,7);
            phase277::mark(gl,trace277,8);
            // The QA capture runner restores its camera after the screenshot.
            // A hidden section at that point is not invalid authored geometry.
            if s.wing & frame.visible_wings!=0 && s.variants & frame.pose.variants!=0 {
                phase277::opaque_begin(gl,trace277);
                for &(start,end) in &s.depth_ranges {
                    gl.draw_elements(glow::TRIANGLES,end-start,glow::UNSIGNED_INT,start*4);
                }
                phase277::opaque_end(gl,trace277);
                let total=s.depth_ranges.iter().map(|&(start,end)|(end-start) as u32).sum::<u32>();
                perf::geometry(0,6,total);
            }
            phase277::mark(gl,trace277,9);
        } else {

        // Only main-eye color/depth use this route. Reflections and shadows keep the original geometry.
        let portal350=frame.portal350.filter(|_|mesh.exact_static280 && self.exact_shadow269
            && !bath_mirror && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
            && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)
            && !(self.slice_pair269 && frame.slice_camera269)
            && frame.visible_wings&interior::LIVING!=0 && frame.visible_wings&interior::BEDROOM!=0
            && mesh.sections.iter().any(|s|s.portal350_wall && s.wing&frame.visible_wings!=0
                && s.variants&frame.pose.variants!=0
                && s.bounds.is_some_and(|(c,e)|portal_visible(frame.matrix,c,e))))
            .map(|on|(frame.eye,on));
        // Roof is part72 and may have no Section.bounds; in that case the
        // unchanged ordinary main loop submits the entire shared roof section.
        // Never alter shadows, reflections, exterior stage, or transparent geometry.
        let roof352=frame.roof352.filter(|_|mesh.exact_static280 && self.exact_shadow269
            && frame.flight_material329 && frame.large_depth_allowed && !bath_mirror
            && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
            && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)
            && !(self.slice_pair269 && frame.slice_camera269)
            && mesh.sections.iter().any(|s|s.roof352_roof && s.wing&frame.visible_wings!=0
                && s.variants&frame.pose.variants!=0
                && s.bounds.map_or(true,|(c,e)|portal_visible(frame.matrix,c,e))))
            .map(|on|(frame.eye,on));
        let bath_only285=frame.bath_depth285 && !frame.depth_prepass && !frame.entry_depth283
            && (frame.visible_wings & interior::BATH)!=0
            && mesh.sections.iter().flat_map(|s|&s.bath_ranges285).map(|(a,b)|(b-a)/3).sum::<i32>()==13_003;
        let large=self.exact_shadow269 && frame.large_depth_allowed && !mesh.large_depth.is_empty();
        if large && frame.flight_material329 {static F330:std::sync::OnceLock<()>=std::sync::OnceLock::new();F330.get_or_init(||eprintln!("FLIGHT330 depth active; all wing geometry retained"));}
        if (frame.depth_prepass || frame.entry_depth283 || bath_only285 || large) && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
            && self.depth_only.is_some() && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)
        {
            if let Some(depth_only)=self.depth_only.as_ref() {
                if let Some(t)=&mut *trace277{t.flags|=8;}
                let color=gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
                gl.color_mask(false,false,false,false);
                coverage467::uniform_1_i32(gl,program,Some(depth_only),1);
                if bath_only285 {
                    static BATH285:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    BATH285.get_or_init(||eprintln!("BATH_DEPTH285 main activated eye={:?} eligible_triangles=13003",frame.eye.to_array()));
                }
                mesh.draw_depth(gl,frame.matrix,frame.visible_wings,frame.pose.variants,!frame.depth_prepass && !bath_only285,bath_only285,large,portal350,roof352,false);
                coverage467::uniform_1_i32(gl,program,Some(depth_only),0);
                gl.color_mask(color[0],color[1],color[2],color[3]);
            }
        }
        phase277::mark(gl,trace277,7);
        // Keep original LEQUAL, material order and depth-writing. An equal-depth
        // primitive must be eligible to pass in its original color order.
        let stock_visible=frame.pose.food_state[0]>0. ||
            (frame.visible_wings & interior::LIVING!=0 && frame.pose.fridge_doors.iter().any(|&x|x>0.001));
        let snack_state=(frame.pose.galley[4][3]+0.5) as i32;
        let snack_recipe=((snack_state&7)-1) as u8;
        let drink_visible:[bool;14]=std::array::from_fn(|id|{
            let site=frame.pose.beverage_sites[id];
            let held=(frame.pose.beverage_state[0]-((id+1) as f32)).abs()<0.01;
            held || (site[3]>=0. && (if site[3]==0. {
                frame.pose.beverage_state[1]>=0.005 && frame.visible_wings & interior::LIVING!=0
            }else{(site[3] as u8)&frame.visible_wings!=0}))
        });
        let monster_active=[0usize,1,2,9,10,3,11,12,13,4,5,6,7,8].map(|id|{
            let site=frame.pose.beverage_sites[id];
            let held=(frame.pose.beverage_state[0]-((id+1) as f32)).abs()<0.01;
            let close=(id<4 || id>=9) && (held || frame.eye.distance_squared(vec3(site[0],site[1]+0.07,site[2]))<0.96*0.96);
            drink_visible[id].then_some(close)
        });
        if !phase277::dynamic440(){phase277::mark(gl,trace277,8);}
        // Render shadow, mirror, prepass, and transparent only on the base program.
        let combined=self.kitchen_main_qa.len()>1;
        // Compare the same five color intervals in both QA arms, keeping
        // p23 and every other interval in the original depth prepass list.
        let no_tile_qa=cfg!(feature="room-dev") && !self.kitchen_main_qa.is_empty() && {
            static NO_TILE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
            *NO_TILE.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var("OPENANI_QA_KITCHEN_COLOR_SKIP_P23").as_deref()==Ok("on"))
        };
        let kitchen_color_max=if no_tile_qa{68_619}else{74_211};
        let mut qa_spans=Vec::<(i32,i32,&KitchenMainQa,usize)>::new();
        // Diagnostic only: the hall material is visible through the entry cutout,
        // although the ordinary full hall prepass cannot run from outside the hall.
        // Keep exactly the certified entry-wall depth with either color program.
        let entry_wall_color286=cfg!(feature="room-dev") && !frame.depth_prepass
            && frame.entry_depth283 && self.depth_only.is_some()
            && (frame.visible_wings & interior::LIVING)!=0
            && self.kitchen_main_qa.len()==1
            && self.kitchen_main_qa[0].group==Some(interior::AssemblyMainQa::HallWall)
            && (4.45..=4.65).contains(&frame.eye.x) && (1.42..=1.64).contains(&frame.eye.y)
            && (3.70..=3.94).contains(&frame.eye.z)
            && frame.pose.home[..2].iter().all(|&door|door==0. || door==1.)
            && {
                let aim=frame.matrix*vec3(3.32,1.58,3.84).extend(1.);
                aim.w>0.1 && aim.x.abs()<=0.15*aim.w && aim.y.abs()<=0.15*aim.w
            }
            && {
                static OPT_IN:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
                *OPT_IN.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && std::env::var("OPENANI_QA_ENTRY_WALL_COLOR286").as_deref()==Ok("on"))
            }
            && mesh.sections.iter().filter(|s|s.entry_wall283)
                .flat_map(|s|&s.wall_ranges283).map(|(a,b)|b-a).sum::<i32>()==14_250;
        // This opt-in tile program is used only for certified non-mirror
        // triangles in the main pass. Reflections and kind 60 stay on the
        // original program with its atlas, projected coordinates and state.
        let bath_tile_view288=bath_tile_color288() && bath_mirror && large
            && (4.25..=6.38).contains(&frame.eye.x) && (4.85..=6.80).contains(&frame.eye.z)
            && self.kitchen_main_qa.iter().any(|q|q.solid_part==Some((0,53)));
        let qa_common590=!self.kitchen_main_qa.is_empty() && mesh.exact_static280
            && (frame.depth_prepass || entry_wall_color286 || ((large || frame.flight_material329) && self.kitchen_main_qa[0].solid_part.is_some()))
            && !draw_liquid127 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
            && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)
            && (entry_wall_color286 || self.kitchen_main_qa.iter().all(|q|q.entry_coverage287.is_none()));
        let qa_initial590=qa_common590&&(!bath_mirror||bath_tile_view288);let mut qa_valid=qa_initial590;
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if bath597_enabled()&&!self.static_warm382.finished&&!self.static_warm382.failed&&bath574::ready(gl)&&depthcache561::ready(gl){
            if let Some(q)=self.kitchen_main_qa.iter().find(|q|q.solid_part==Some((0,-1))){tile597::install(gl,program,q.program);}
        }

        #[cfg(all(target_os="windows",feature="room-dev"))]
        let wall595_scope={
            let mut routes=self.kitchen_main_qa.iter().filter(|q|q.solid_part==Some((0,53)));
            let route=routes.next().filter(|q|q.on&&q.select353(frame).program==q.program&&wall595_link::ready(gl,q.program)).filter(|_|routes.next().is_none());
            let ctx=gl as *const _ as usize;
            let warm=bath595_enabled()&&!self.static_warm382.finished&&!self.static_warm382.failed&&!self.static_warm382.awaiting
                &&self.static_warm382.stage==13&&self.startup_used358.contains(&(0,53))&&self.static_warm382.wall595_ctx.is_none();
            let ready=route.is_some_and(|q|self.static_warm382.finished&&self.static_warm382.wall595_ctx==Some((ctx,q.program)));
            let state=frame.light.sources[2].to_bits()==1094713344&&frame.light.sources[1]==0.&&frame.light.zones[3]==0.&&frame.light.ceiling==0.&&frame.light.sky==1.
                &&frame.bath_aux192==[0.,0.]&&frame.bath_privacy203==0.&&frame.pose.shower_flow==0.&&frame.pose.bath_access192[..3]==[0.,0.,0.]&&frame.pose.variants==1206857
                &&matches!(frame.pose.home[0],0.|1.)&&frame.pose.home[1]==1.;
            let common=bath595_enabled()&&qa_initial590&&qa_valid&&qa_common590&&!bath_mirror&&!portrait&&!frame.flight_material329&&!draw_liquid127&&actor.is_none()&&frame.avatar.is_empty()
                &&large&&frame.large_depth_allowed&&mesh.exact_static280&&mesh.total==8655615&&mesh.opaque==8346141&&mesh.corridor553_cert&&mesh.bath555_cert&&mesh.kitchen556_cert
                &&frame.visible_wings&interior::BATH!=0&&frame.eye.is_finite()&&frame.matrix.is_finite()&&state&&frame.render_scale==100&&frame.anisotropy==16&&frame.shadow_quality==2048
                &&frame.indirect_mode==1&&frame.kitchen_effects==2&&!frame.auto_eye&&frame.light.rain==0.&&frame.focus[2]<=0.&&mesh.door_mode381.get()==0&&!soc361::enabled()
                &&!gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none()
                &&mesh.solid_spans.iter().filter(|&&(lo,hi,key)|(lo,hi,key)==(401838,416262,(0,53))).count()==1&&route.is_some();
            let scoped=common&&(warm||ready);
            (scoped,warm&&scoped,route.map(|q|q.program))
        };
        #[cfg(all(target_os="windows",feature="room-dev"))] let wall595=wall595_scope.0;
        #[cfg(not(all(target_os="windows",feature="room-dev")))] let wall595=false;

        let use_hall_zone361=qa_valid && hall_zone361_on() && !portrait && !bath_mirror
            && !frame.flight_material329 && hall_zone361_allowed(&frame)
            && self.kitchen_main_qa.iter().any(|q|q.solid_part==Some(HALL_ZONE361_KEY));
        if qa_valid{
            for (slot,base_route) in self.kitchen_main_qa.iter().enumerate(){
                let route=base_route.select353(&frame);
                let bath_tile_route=route.solid_part==Some((0,53));
                let bath309_route=route.solid_part.is_some_and(|(p,k)|bath_key309(p,k));
                let wet_hook343=route.solid_part==Some((168,-1));
                let bath_assembly351=route.solid_part==Some(BATH_ASSEMBLY57_KEY);
                if bath_assembly351 && (!bath_tile_view288 || !bath_assembly351_on() || portrait || frame.flight_material329){continue;}
                let bath_late359=route.solid_part==Some(BATH_LATE359_KEY);
                if bath_late359 && (!bath_tile_view288 || !bath_late359_on() || portrait || frame.flight_material329){continue;}
                if wet_hook343 && (!bath_tile_view288 || !bath_wethook343_on() || portrait || frame.flight_material329){continue;}
                let bath_zone364=route.solid_part==Some(BATH_ZONE364_KEY);
                if bath_zone364 && (!bath_tile_view288 || bath_zone364_mode()==0 || portrait || frame.flight_material329 || !bath_zone364_allowed(&frame)){continue;}
                if (bath_tile_view288 && !(bath_tile_route || bath309_route || wet_hook343 || bath_assembly351 || bath_late359 || bath_zone364))
                    || (!bath_tile_view288 && bath_tile_route && !wall595) {continue;}
                if let Some(part)=route.solid_part {
                    let bit362=room_class362_bit(part);
                    if self.room_link362&bit362!=0 && mesh.room_proof362&bit362==0{
                        // Geometry-only reload: an unproven class never
                        // uses the old specialized room program.
                        continue;
                    }
                    if matches!(part,DESK_SCREEN363_KEY|SEAT_ROOM363_KEY) && (!desk_local363_on(part) || portrait || bath_mirror || frame.flight_material329
                        || (part==SEAT_ROOM363_KEY && (!frame.pose.joints.iter().all(|v|v.is_finite()) || frame.pose.joints[0].abs()>2.))){continue;}
                    if bath432_alias(Some(part)){continue;}
                    if part==GENERIC_NK373_KEY{continue;} // Only dispatched by whole certified original generic remap below.
                    if let Some(mask)=route.kind_mask351{
                        let current=slot351(part).and_then(|i|mesh.kind_masks351[i]);
                        if !current.is_some_and(|bits|bits & !mask == 0){continue;}
                    }
                    if part==HALL_ZONE361_KEY && !use_hall_zone361{continue;}
                    if (part==(9999,-1) || part==HALL_ZONE361_KEY || specialize340_key(part)) && portrait {continue;}
                    if early328_on() && early328_key(part) && portrait {continue;}
                    if !frame.large_depth_allowed && !frame.flight_material329 {qa_valid=false;break;}
                    if frame.flight_material329 && (part==(9999,-1) || part==HALL_ZONE361_KEY || specialize340_key(part) || early_key304(part)) {continue;}
                    if early_key304(part) && (!large || self.depth_only.is_none() || bath_mirror ||
                        !gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]){continue;}
                    qa_spans.extend(mesh.solid_spans.iter().filter(|&&(lo,hi,p)|(p==part&&(!wall595||!bath_tile_route||(lo,hi)==(401838,416262))) ||
                        (part==(0,-1) && (p==BATH_ASSEMBLY57_KEY || p==BATH_LATE359_KEY || (p==BATH_ZONE364_KEY && matches!(bath_zone364_mode(),1|2))) && !bath_tile_view288) ||
                        (part==(9999,-1) && p==HALL_ZONE361_KEY && !use_hall_zone361)).map(|&(lo,hi,_)|(lo,hi,route,slot)));
                    continue;
                }
                let (ranges,spans,indices)=if let Some(group)=route.group{
                    (mesh.assembly_main_qa[if combined && group==interior::AssemblyMainQa::HallFloor {1}else{0}].as_slice(),
                        group.spans(),group.triangles()*3)
                }else{
                    let mut candidates=mesh.sections.iter().filter(|s|s.kitchen_assembly281);
                    let Some(section)=candidates.next() else{qa_valid=false;break;};
                    if candidates.next().is_some(){qa_valid=false;break;}
                    (section.depth_ranges.as_slice(),6,24_737*3)
                };
                if ranges.len()!=spans
                    || ranges.iter().any(|&(a,b)| a<0 || a>=b || b>mesh.opaque || a%3!=0 || b%3!=0)
                    || ranges.iter().map(|(a,b)|b-a).sum::<i32>()!=indices {
                    qa_valid=false;break;
                }
                if no_tile_qa && route.group.is_none(){
                    // Parser has checked each exact primitive/material, GLB/furniture
                    // hashes, opacity and total. Verify its raw primitive order too
                    // before omitting the p23 tile. Actual color will use base.
                    let expected=[6336,9368,3308,2088,1864,1773];
                    if ranges.iter().zip(expected).any(|(&(lo,hi),n)|hi-lo!=n*3)
                        || ranges.windows(2).any(|w|w[0].1>w[1].0){
                        qa_valid=false;break;
                    }
                    qa_spans.extend(ranges.iter().enumerate().filter(|(i,_)|*i!=4)
                        .map(|(_,&(lo,hi))|(lo,hi,route,slot)));
                }else{
                    qa_spans.extend(ranges.iter().map(|&(lo,hi)|(lo,hi,route,slot)));
                }
            }
        }
        qa_spans.sort_unstable_by_key(|x|x.0);
        // No existing accepted route is replaced except GENERIC9999 by its
        // same compact/early variant on the provably non-kitchen subset.
        // Fill stock gaps only after the actual frame-specific route list is
        // assembled, not from stale planned spans (notably bath main view).
        if qa_valid && late_domains367_mode()!=0 && !portrait && !frame.flight_material329
            && (!bath_mirror || bath_tile_view288)
            && !qa_spans.windows(2).any(|w|w[0].1>w[1].0){
            let mode=late_domains367_mode();let mut generic_count=0_i32;let mut stock_count=0_i32;
            if mode&2!=0{
                if let Some((slot,route))=self.kitchen_main_qa.iter().enumerate().find(|(_,q)|q.solid_part==Some(LATE_GENERIC367_KEY)){
                    for (a,b,current,current_slot) in &mut qa_spans{
                        if current.solid_part==Some((9999,-1)) && mesh.late_domains367.generic.iter().any(|&(lo,hi)|lo<=*a && *b<=hi){
                            *current=route;*current_slot=slot;generic_count+=*b-*a;
                        }
                    }
                }
            }
            if mode&1!=0{
                if let Some((slot,route))=self.kitchen_main_qa.iter().enumerate().find(|(_,q)|q.solid_part==Some(LATE_STOCK367_KEY)){
                    let mut additions=Vec::new();
                    for &(lo,hi) in &mesh.late_domains367.stock{
                        let mut cursor=lo;
                        for &(a,b,_,_) in &qa_spans[qa_spans.partition_point(|x|x.1<=lo)..]{
                            if a>=hi{break;}
                            if cursor<a{let end=a.min(hi);additions.push((cursor,end,route,slot));stock_count+=end-cursor;}
                            cursor=cursor.max(b.min(hi));if cursor>=hi{break;}
                        }
                        if cursor<hi{additions.push((cursor,hi,route,slot));stock_count+=hi-cursor;}
                    }
                    qa_spans.extend(additions);qa_spans.sort_unstable_by_key(|x|x.0);
                }
            }
            let state=((stock_count as u64)<<32)|(generic_count as u64);
            static LAST367:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);
            if LAST367.swap(state,std::sync::atomic::Ordering::Relaxed)!=state{
                eprintln!("LATE_DOMAINS367 dispatch stock_indices={stock_count} generic_indices={generic_count}");
            }
        }
        let mode373=generic_nk373_mode();
        if mode373!=0 && qa_valid && !portrait && !bath_mirror && !frame.flight_material329 && actor.is_none()
            && frame.depth_prepass && large && !qa_spans.windows(2).any(|w|w[0].1>w[1].0){
            let mut remapped=0i32;let mut ranges=0u32;
            if let Some((slot,route))=self.kitchen_main_qa.iter().enumerate().find(|(_,r)|r.solid_part==Some(GENERIC_NK373_KEY)){
                for (lo,hi,current,current_slot) in &mut qa_spans{
                    if current.solid_part==Some((9999,-1)) && mesh.generic_nk373.iter().any(|s|s.lo==*lo && s.hi==*hi){
                        *current=route;*current_slot=slot;remapped+=*hi-*lo;ranges+=1;
                    }
                }
            }
            static LAST_NK373:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(u64::MAX);
            let state=(u64::from(ranges)<<32)|(remapped as u64);
            if LAST_NK373.swap(state,std::sync::atomic::Ordering::Relaxed)!=state{
                eprintln!("GENERIC_NK373 dispatch mode={mode373} ranges={ranges} planned_indices={remapped} unchanged_draw_ranges=true");
            }
        }
        let mut original_qa428=None;
        if bath425_mode()!=0 && qa_valid && !portrait && !bath_mirror && !frame.flight_material329
            && !mesh.bath425.is_empty() && !qa_spans.windows(2).any(|w|w[0].1>w[1].0)
            && mesh.bath425.windows(2).all(|w|w[0].1<=w[1].0){
            let generic=self.kitchen_main_qa.iter().enumerate().find(|(_,q)|q.solid_part==Some(BATH425_KEY));
            let sofa=self.kitchen_main_qa.iter().enumerate().find(|(_,q)|q.solid_part==Some(SOFA432_KEY));
            if let (Some(generic),Some(sofa))=(generic,sofa){
                let mut next=Vec::with_capacity(qa_spans.len()+mesh.bath425.len()*2);
                let mut count=0i32;let mut valid=true;
                for &(lo,hi,q,current_slot) in &qa_spans{
                    let (slot,alias)=match q.solid_part{Some((9999,-1)) if q.kind_mask351.is_none()=>generic,
                        Some((75,-1)) if q.kind_mask351.is_none()=>sofa,
                        _=>{next.push((lo,hi,q,current_slot));continue;}};
                    let begin=next.len();let mut cursor=lo;
                    for &(a,b) in &mesh.bath425[mesh.bath425.partition_point(|x|x.1<=lo)..]{
                        if a>=hi{break;}
                        let x=a.max(lo);let y=b.min(hi);
                        if y<=x || (alias.solid_part==Some(SOFA432_KEY) && (x!=lo || y!=hi)){continue;}
                        if cursor<x{next.push((cursor,x,q,current_slot));}
                        next.push((x,y,alias,slot));count+=y-x;cursor=y;
                    }
                    if cursor<hi{next.push((cursor,hi,q,current_slot));}
                    let segment=&next[begin..];
                    valid &= !segment.is_empty() && segment[0].0==lo && segment.last().unwrap().1==hi
                        && segment.iter().all(|s|s.0>=0 && s.0%3==0 && s.1%3==0 && s.0<s.1)
                        && segment.windows(2).all(|w|w[0].1==w[1].0);
                }
                if valid && next.windows(2).all(|w|w[0].1<=w[1].0){
                    if bath425_mode()==3 && self.static_warm382.finished{original_qa428=Some(qa_spans.clone());}
                    static LOG:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    LOG.get_or_init(||eprintln!("BATH428 split original_spans={} new_spans={} candidate_indices={count} tris={} order_exact=true",qa_spans.len(),next.len(),count/3));
                    qa_spans=next;
                }else{eprintln!("BATH428 split rejected index partition; original routes unchanged");}
            }
        }
        if living435_mode()!=0 && qa_valid && !portrait && !bath_mirror && !frame.flight_material329
            && !mesh.living435.is_empty() && !qa_spans.windows(2).any(|w|w[0].1>w[1].0)
            && mesh.living435.windows(2).all(|w|w[0].1<=w[1].0){
            if let Some((slot,alias))=self.kitchen_main_qa.iter().enumerate().find(|(_,q)|q.solid_part==Some(LIVING435_KEY)){
                let mut next=Vec::with_capacity(qa_spans.len()+mesh.living435.len()*2);
                let mut count=0i32;let mut valid=true;
                for &(lo,hi,q,current_slot) in &qa_spans{
                    if q.solid_part!=Some((0,-1)) || q.kind_mask351.is_some(){next.push((lo,hi,q,current_slot));continue;}
                    let begin=next.len();let mut cursor=lo;
                    for &(a,b) in &mesh.living435[mesh.living435.partition_point(|x|x.1<=lo)..]{
                        if a>=hi{break;}
                        let x=a.max(lo);let y=b.min(hi);
                        if y<=x{continue;}
                        if cursor<x{next.push((cursor,x,q,current_slot));}
                        next.push((x,y,alias,slot));count+=y-x;cursor=y;
                    }
                    if cursor<hi{next.push((cursor,hi,q,current_slot));}
                    let segment=&next[begin..];
                    valid &= !segment.is_empty() && segment[0].0==lo && segment.last().unwrap().1==hi
                        && segment.iter().all(|s|s.0>=0 && s.0%3==0 && s.1%3==0 && s.0<s.1)
                        && segment.windows(2).all(|w|w[0].1==w[1].0);
                }
                if valid && next.windows(2).all(|w|w[0].1<=w[1].0){
                    if living435_mode()==3 && self.static_warm382.finished{original_qa428=Some(qa_spans.clone());}
                    static LOG:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    LOG.get_or_init(||eprintln!("LIVING435 split accepted432 spans={} new_spans={} candidate_indices={count} tris={} order_exact=true",qa_spans.len(),next.len(),count/3));
                    qa_spans=next;
                }else{eprintln!("LIVING435 split rejected index partition; accepted432 routes unchanged");}
            }
        }
        // New dispatch scope is exclusively the intersection of the existing
        // exact LIVING435 geometry proof and original material-specific (0,3)
        // route. No new material/part or transform assumptions, no early depth
        // semantics changes. Preserve precise original ranges/gaps and warm
        // fallback. A dedicated program retains constant kind optimization.
        if nonbath509_manual()&&living435_mode()==2&&qa_valid&&!portrait&&!bath_mirror&&!frame.flight_material329
            &&!mesh.living435.is_empty()&&qa_spans.windows(2).all(|w|w[0].1<=w[1].0)&&mesh.living435.windows(2).all(|w|w[0].1<=w[1].0){
            if let Some((slot,alias))=self.kitchen_main_qa.iter().enumerate().find(|(_,q)|q.solid_part==Some(NONBATH509_KIND3)
                &&(self.static_warm382.stage<static_warm382_len()||q.uniforms.1.get()&2!=0)){
                let mut next=Vec::with_capacity(qa_spans.len()+mesh.living435.len()*2);let mut valid=true;let mut count=0i32;
                for &(lo,hi,q,current_slot) in &qa_spans{
                    if q.solid_part!=Some((0,3))||q.kind_mask351.is_some(){next.push((lo,hi,q,current_slot));continue;}
                    let begin=next.len();let mut cursor=lo;
                    for &(a,b) in &mesh.living435[mesh.living435.partition_point(|x|x.1<=lo)..]{
                        if a>=hi{break;}let x=a.max(lo);let y=b.min(hi);if y<=x{continue;}
                        if cursor<x{next.push((cursor,x,q,current_slot));}next.push((x,y,alias,slot));count+=y-x;cursor=y;
                    }
                    if cursor<hi{next.push((cursor,hi,q,current_slot));}
                    let segment=&next[begin..];valid&=!segment.is_empty()&&segment[0].0==lo&&segment.last().unwrap().1==hi
                        &&segment.iter().all(|s|s.0>=0&&s.0%3==0&&s.1%3==0&&s.0<s.1)&&segment.windows(2).all(|w|w[0].1==w[1].0);
                }
                if valid&&count>0&&next.windows(2).all(|w|w[0].1<=w[1].0){
                    static FIRST509:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    FIRST509.get_or_init(||eprintln!("NONBATH509 partition material=(0,3) candidate_indices={count} order_exact=true native_quality_pending=true"));qa_spans=next;
                }else if !valid{eprintln!("NONBATH509 stock material fallback partition");}
            }
        }
        if qa_spans.windows(2).any(|w|w[0].1>w[1].0){qa_valid=false;}
        if !qa_valid{qa_spans.clear();}
        // The prewarm cohort is frozen before the original-view restore frame.
        // Same exact ordered index gaps fall back to the stock shader (as in the existing stagger path).
        // Test-only normal private preview: no never-dispatched specialist admitted mid-action.
        if static_warm382_play_enabled() && !portrait && self.static_warm382.failed {qa_spans.clear();qa_valid=false;}
        if static_warm382_enabled() && !portrait && qa_valid
            && self.static_warm382.stage>=static_warm382_len() && !self.static_warm382.failed{
            let logged=&mut self.static_warm382.stock_fallback;
            qa_spans.retain(|&(lo,hi,route,_slot)|{
                let dispatched=route.uniforms.1.get()&2!=0;
                if !dispatched{
                    let key=route.solid_part.unwrap_or((-2,-2));
                    if logged.insert(key){eprintln!("STATIC_WARM382 unused_route key={key:?} first_planned_indices={} fallback_stock=true",hi-lo);}
                }
                dispatched
            });
        }
        let stagger360=stagger_first_use360_on();
        let mut admitted360=[false;SOLID_COUNT];
        if stagger360 && qa_valid{
            let mut unseen360=[false;SOLID_COUNT];
            for &(_,_,route,slot) in &qa_spans{
                if route.uniforms.1.get()&2==0{unseen360[slot]=true;}
                else{admitted360[slot]=true;}
            }
            if !self.stagger_after_publish360{
                let start=self.stagger_cursor360;
                if let Some(slot)=(0..SOLID_COUNT).map(|i|(i+start)%SOLID_COUNT).find(|&i|unseen360[i]){
                    admitted360[slot]=true;
                    self.stagger_cursor360=(slot+1)%SOLID_COUNT;
                }
            }
            // The full plan was overlap-checked above. Filtering preserves
            // its original ordered spans; omitted indices go through the
            // existing base program, never through an extra warm-up draw.
            qa_spans.retain(|&(_,_,_,slot)|admitted360[slot]);
        }
        if frame.flight_material329 && !qa_spans.is_empty(){static FLIGHT329:std::sync::OnceLock<()>=std::sync::OnceLock::new();FLIGHT329.get_or_init(||eprintln!("FLIGHT329 material route active; full wing visibility, base depth"));}
        if entry_wall_color286 && qa_valid {
            static ENTRY_WALL_COLOR286:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            ENTRY_WALL_COLOR286.get_or_init(||eprintln!("ENTRY_WALL_COLOR286 active depth_triangles=4750 eye={:?} doors={:?}",
                frame.eye.to_array(),&frame.pose.home[..2]));
        }
        for (slot360,base_route) in self.kitchen_main_qa.iter().enumerate().filter(|_|qa_valid){
            if stagger360 && !admitted360[slot360] && !(bath425_mode()==3 && matches!(base_route.solid_part,Some((9999,-1)|(75,-1)|(0,-1))) && qa_spans.iter().any(|q|bath432_alias(q.2.solid_part))){continue;}
            let route=base_route.select353(&frame);
            let key360=route.solid_part.unwrap_or((-2,-2));
            let start360=if first_use360_on() && route.uniforms.1.get()&1==0{
                route.uniforms.1.set(route.uniforms.1.get()|1);
                Some(begin_first360("first_bind_upload",key360,route.program))
            }else{None};
            gl.use_program(Some(route.program));
            upload_main_qa(route.program,&route.uniforms);
            let target=|name|route.uniforms.get(gl,route.program,name);
            if bounds_unit298 {
                coverage467::uniform_1_i32(gl,route.program,target("hallBounds298").as_ref(),16);
                coverage467::uniform_1_i32(gl,route.program,target("hallBoundsReady298").as_ref(),i32::from(bounds_texture298.is_some()));
            }
            if let Some(fast)=route.entry_coverage287 {
                coverage467::uniform_1_f32(gl,route.program,target("cardRadius").as_ref(),0.);
                static ENTRY_COVERAGE287:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                ENTRY_COVERAGE287.get_or_init(||eprintln!("ENTRY_COVERAGE287 active fast={fast}"));
            }
            coverage467::uniform_1_i32(gl,route.program,target("actorPresent").as_ref(),i32::from(actor.is_some()));
            if route.solid_part==Some((9999,-1)) && actor_loop360_on(){
                if let Some(loc)=target("actorKernelRadius360"){
                    coverage467::uniform_1_i32(gl,route.program,Some(&loc),1);
                }
            }
            if let Some((_,view))=actor {
                coverage467::uniform_matrix_4_f32_slice(gl,route.program,target("actorView").as_ref(),false,&view.to_cols_array());
            }
            coverage467::uniform_1_i32(gl,route.program,target("rugArtReady").as_ref(),i32::from(rug_art.is_some()));
            for (key,value) in [("exactLiquidId127",-1),("shadowPass",0),("livingDepthOnly",0),("southStage",0),("bathMirrorMode",0)]{
                coverage467::uniform_1_i32(gl,route.program,target(key).as_ref(),value);
            }
            let mask=depth.as_ref().map_or([0.;4],|d|d.enabled);
            coverage467::uniform_4_f32_slice(gl,route.program,target("shadowMask").as_ref(),&mask);
            if let Some(d)=depth.as_ref(){
                for (i,name) in ["sunView","pendantView","taskView","hallView"].into_iter().enumerate(){
                    if mask[i]>0.5{
                        coverage467::uniform_matrix_4_f32_slice(gl,route.program,target(name).as_ref(),false,&d.views[i].to_cols_array());
                    }
                }
            }
            if self.height152.is_some(){
                coverage467::uniform_2_f32_slice(gl,route.program,target("phoneBounce146Test").as_ref(),&phone_bounce_live146::controls());
            }
            for (i,(name,_)) in textures.into_iter().chain(extra).chain(photo).enumerate(){
                coverage467::uniform_1_i32(gl,route.program,target(name).as_ref(),if i==14{15}else{i as i32});
            }
            gl.use_program(Some(program));
            if let Some(start)=start360{end_first360(start,"first_bind_upload",key360,route.program);}
        }
        let wardrobe_primitive362=frame.wardrobe_primitive362.filter(|_|mesh.exact_static280 && self.exact_shadow269
            && !portrait && !bath_mirror && !draw_liquid127
            && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
            && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)
            && !(self.slice_pair269 && frame.slice_camera269) && !(self.wardrobe_pair273 && frame.wardrobe_camera273)
            && frame.entry_cull284.is_none() && frame.visible_wings&interior::BEDROOM!=0);
        // No comparison mode changes draw output. All old dynamic/geometry
        // guards remain; only compute a provisional same-frame coverage census.
        let soc361=if soc361::enabled() && mesh.exact_static280 && self.exact_shadow269
            && !portrait && !bath_mirror && !draw_liquid127
            && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
            && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE) && !gl.is_enabled(glow::CULL_FACE)
            && !(self.slice_pair269 && frame.slice_camera269)
            && !(self.wardrobe_pair273 && frame.wardrobe_camera273) && frame.entry_cull284.is_none()
            && frame.pose.home[..2].iter().all(|&d|d==0. || d==1.)
            && frame.pose.wardrobe_motion.iter().all(|&x|x==0.) && frame.pose.seated[0]==0.
        {soc361::Trace::prepare(mesh,frame)}else{None};
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let mut depth367_sample_state=(false,(0u32,0u32));
        let composition374=depth_family374_mode();
        let mut composition_shot374=None;
        let mut composition_count374=(0u32,0u32);
        if uniform_depth367_mode()!=0 {
            let dry=frame.pose.bath_wet204.iter().all(|v|v.to_bits()==0)
                && frame.pose.bath_water49[2..].iter().all(|v|v.to_bits()==0)
                && frame.bath_air203.0.iter().all(|v|v.to_bits()==0)
                && frame.pose.bath_access192[2].to_bits()==0
                && frame.pose.bath_screen2[0].to_bits()==0
                && frame.pose.bath_screen2[1].to_bits()==0;
            let parked=bath_zone364_allowed(&frame)
                && frame.pose.clock.is_finite()
                && frame.pose.bath_access192[..2].iter().all(|&v|v==0. || v==super::bath_access192::DRAWER_TRAVEL)
                && (frame.pose.bath_access192[3]==0. || frame.pose.bath_access192[3]==1.)
                && frame.pose.home[..2].iter().all(|&v|v==0. || v==1.);
            // Critical: actual color route must be the exact same linked program.
            // Tile57 is deliberately EXCLUDED because baseline (0,-1) can route it.
            let overlap=qa_spans.iter().any(|&(a,b,_,_)|a<UNIFORM_DEPTH367_HI && b>UNIFORM_DEPTH367_LO);
            let composite_link=if composition374!=0{
                self.depth_family374_link.filter(|l|{
                    let mut aliases=qa_spans.iter().filter(|x|x.2.solid_part==Some(BATH_LATE359_KEY));
                    let matched=if composition374==2{
                        aliases.next().is_some_and(|x| (x.0,x.1)==(DEPTH_FAMILY374_TILE_LO,DEPTH_FAMILY374_TILE_HI)
                            && Some(x.2.program)==l.tile) && aliases.next().is_none()
                    }else{l.tile.is_none() && aliases.next().is_none()};
                    let tile_overlaps=qa_spans.iter().filter(|x|x.0<DEPTH_FAMILY374_TILE_HI && x.1>DEPTH_FAMILY374_TILE_LO).count();
                    l.base==program && matched && tile_overlaps==usize::from(composition374==2)
                        && qa_spans.windows(2).all(|w|w[0].1<=w[1].0)
                        && !overlap && DEPTH_FAMILY374_TILE_HI<=UNIFORM_DEPTH367_LO
                        && depth_family374_hold(frame.eye.to_array(),frame.matrix.to_cols_array(),frame.pose.bath_access192)
                })
            }else{None};
            let allowed=(composition374==0 || composite_link.is_some())
                && mesh.uniform_depth367_mesh && self.uniform_depth367_source_ok && self.depth_only.is_some() && mesh.exact_static280
                && !portrait && actor.is_none() && !draw_liquid127 && !frame.flight_material329 && dry && parked && !overlap
                && bath_mirror && frame.visible_wings & interior::BATH!=0
                && (4.25..=6.38).contains(&frame.eye.x) && (4.85..=6.80).contains(&frame.eye.z)
                && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]
                && frame.entry_cull284.is_none() && portal350.is_none() && roof352.is_none() && wardrobe_primitive362.is_none()
                && !(self.slice_pair269 && frame.slice_camera269) && !(self.wardrobe_pair273 && frame.wardrobe_camera273)
                && gl.get_parameter_i32(glow::SAMPLES)==2 && gl.is_enabled(glow::MULTISAMPLE)
                && gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::LEQUAL as i32
                && gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]
                && gl.is_enabled(glow::DEPTH_TEST)
                && ![glow::SAMPLE_ALPHA_TO_COVERAGE,glow::SAMPLE_COVERAGE,glow::SAMPLE_MASK,
                    glow::BLEND,glow::CULL_FACE,glow::STENCIL_TEST,glow::POLYGON_OFFSET_FILL].iter().any(|&cap|gl.is_enabled(cap));
            if composition374==2 && !allowed{
                qa_spans.retain(|x|x.2.solid_part!=Some(BATH_LATE359_KEY));
            }
            let mut count=(0u32,0u32);
            if uniform_depth367_mode()==2 && allowed {
                if let Some(depth_only)=self.depth_only.as_ref(){
                    // Nonportrait callback already set this exact 0. No changes
                    // to original eye, VS, uniforms, material, mirror or atlas.
                    gl.use_program(Some(program));
                    coverage467::uniform_1_f32(gl,program,uniform("cardRadius").as_ref(),0.);
                    let color=gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
                    gl.color_mask(false,false,false,false);
                    coverage467::uniform_1_i32(gl,program,Some(depth_only),1);
                    let counts=std::cell::Cell::new((0u32,0u32));
                    mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,false,None,None)),program,&self.uniforms,chess,
                        frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&[],None,None,None,None,Some(&counts));
                    count=counts.get();
                    coverage467::uniform_1_i32(gl,program,Some(depth_only),0);
                    gl.color_mask(color[0],color[1],color[2],color[3]);
                }
            }
            if composition374!=0 && REQUEST346.load(std::sync::atomic::Ordering::Relaxed){
                if allowed && count.1==176604 && count.0>0{
                    composition_shot374=composite_link;
                    composition_count374=count;
                }else{eprintln!("DEPTH_FAMILY374 screenshot reject mode={composition374} allowed={allowed} prefix={count:?}");}
            }
            #[cfg(all(target_os="windows",feature="room-dev"))]
            {depth367_sample_state=(allowed,count);}
            static LAST367:std::sync::OnceLock<std::sync::Mutex<Option<(bool,bool,bool,bool,u32,u32)>>>=std::sync::OnceLock::new();
            let mut last=LAST367.get_or_init(||std::sync::Mutex::new(None)).lock().unwrap();
            let state=(dry,parked,overlap,allowed,count.0,count.1);
            if *last!=Some(state){
                eprintln!("UNIFORM_DEPTH367 mode={} dry={dry} parked={parked} overlap={overlap} allowed={allowed} actual_draws={} actual_indices={} samples={} stock_mirror={bath_mirror} access={:?}",uniform_depth367_mode(),count.0,count.1,gl.get_parameter_i32(glow::SAMPLES),frame.pose.bath_access192);
                *last=Some(state);
            }
        }
        #[cfg(all(target_os="windows",feature="room-dev"))]
        replay_samples371::begin_frame(gl,depth367_sample_state.0,depth367_sample_state.1,uniform_depth367_mode(),frame.eye.to_array(),frame.matrix.to_cols_array(),frame.pose.bath_access192);
        if let Some(link)=composition_shot374{depth_family374_shot_begin(link,composition374);}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let shot425={
            static DONE:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
            let leg=super::dynamic418::leg();
            if bath425_mode()==3 && self.static_warm382.finished && leg<3 && soc361.is_none()
                && qa_spans.iter().any(|q|if living435_mode()==3{q.2.solid_part==Some(LIVING435_KEY)}else{bath432_alias(q.2.solid_part)})
                && DONE.load(std::sync::atomic::Ordering::Relaxed)&(1<<leg)==0{
                let reference_spans425=original_qa428.as_ref().expect("BATH428 stock route snapshot required");
                let same=if living435_mode()==3{
                    let mut offset=0usize;
                    reference_spans425.iter().all(|&(lo,hi,orig,slot)|{
                        let mut cursor=lo;
                        while cursor<hi{
                            let Some(q)=qa_spans.get(offset)else{return false};
                            let alias=q.2.solid_part==Some(LIVING435_KEY);
                            if q.0!=cursor || q.1<=q.0 || q.1>hi
                                || (alias && (orig.solid_part!=Some((0,-1)) || !mesh.living435.iter().any(|&(a,b)|a<=q.0 && q.1<=b)))
                                || (!alias && (q.2.program!=orig.program || q.3!=slot)){return false;}
                            cursor=q.1;offset+=1;
                        }
                        true
                    }) && offset==qa_spans.len()
                }else{reference_spans425.iter().map(|x|x.1-x.0).sum::<i32>()==qa_spans.iter().map(|x|x.1-x.0).sum::<i32>()};
                if !same{
                    DONE.fetch_or(1<<leg,std::sync::atomic::Ordering::Relaxed);eprintln!("BATH426B PROOF REJECT leg={leg} postwarm routes changed size");
                    None
                }else{
                match uniform_depth367_sample::scratch423(gl,||mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
            frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,
                         frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,reference_spans425,portal350,roof352,wardrobe_primitive362,None,None)){
                    Ok((snap,_))=>Some((snap,leg,&DONE)),
                    Err(e)=>{DONE.fetch_or(1<<leg,std::sync::atomic::Ordering::Relaxed);eprintln!("BATH426B PROOF REJECT leg={leg} native seed {e}");None}
                }
                }
            }else{None}
        };

        #[cfg(all(target_os="windows",feature="room-dev"))]
        let shot460={
            component454::poll460(gl);
            let leg=super::dynamic418::leg();
            if bath425_mode()==2 && component454::mode()==1 && component454::fbo459() && self.static_warm382.finished && leg<3 && soc361.is_none()
                && !portrait && !bath_mirror && !draw_liquid127 && std::env::var_os("OPENANI_PERF_SPIRV460_TIMING").is_some()
            {
                let stock=qa_spans.iter().find(|q|q.2.solid_part==Some((0,-1)));
                if let Some(&(_,_,stock,slot))=stock{
                    if qa_spans.iter().all(|q|q.2.solid_part!=Some((0,-1)) || (q.2.program==stock.program && q.3==slot)){
                        component454::time460(gl,stock,slot,leg,frame.pose.bath_screen2,frame.pose.bed_motion,|route,candidate|{
                            let alternate=qa_spans.iter().map(|&(lo,hi,q,s)|(lo,hi,if candidate&&q.solid_part==Some((0,-1)){route}else{q},s)).collect::<Vec<_>>();
                            mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
                             frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,
                             frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&alternate,portal350,roof352,wardrobe_primitive362,None,None)
                        })
                    }else{eprintln!("SPIRV460 REJECT leg={leg} mixed stock route");None}
                }else{None}
            }else{None}
        };
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let shot462={
            uniform_depth367_sample::poll462(gl);
            let leg=super::dynamic418::leg();
            if bath425_mode()==2 && component454::mode()==1 && uniform_depth367_sample::fbo462() && self.static_warm382.finished && leg<3 && soc361.is_none() && !portrait && !bath_mirror && !draw_liquid127 && uniform_depth367_sample::main469_mode()==0 && uniform_depth367_sample::oracle462_due(){
                if !uniform_depth367_sample::program_ok462(program)||qa_spans.iter().any(|q|!uniform_depth367_sample::program_ok462(q.2.program)){
                    eprintln!("ORACLE462 REJECT leg={leg} unverified stock opaque route program");None
                }else{
                    eprintln!("ORACLE462 issue_view leg={leg} eye={:?}",frame.eye);
                    match uniform_depth367_sample::oracle462(gl,leg,||mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
                        frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&qa_spans,portal350,roof352,wardrobe_primitive362,None,None)){
                        Ok(s)=>Some(s),Err(e)=>{eprintln!("ORACLE462 REJECT leg={leg} {e}");None}
                    }
                }
            }else{None}
        };
        // 442: proof scratch contains the ordinary accepted432 prepass and color.
        // Only the actual candidate gets the additional certified depth prefix.
        // Actual ordinary camera region only. Kitchen/corridor can see the living EBO
        // when turning, but keep their independently accepted432 depth route.
        let depth445_region=frame.slice_camera269 && (-0.70..3.72).contains(&frame.eye.x) && (5.30..9.30).contains(&frame.eye.z);
        let depth447_private=super::dynamic418::enabled();
        let depth445_basic=depth445_region && depth442_mode()==2 && !depth447_private && self.static_warm382.finished && self.uniform_depth367_source_ok
            && large && mesh.exact_static280 && !mesh.extra_depth442.is_empty() && !portrait && !bath_mirror
            && !draw_liquid127 && frame.slice_camera269 && !frame.flight_material329 && qa_valid
            && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && self.depth_only.is_some()
            && frame.entry_cull284.is_none() && soc361.is_none();
        const DEPTH445_MIN_INDICES:u32=600_000;
        let selected445=if depth445_basic{mesh.depth445_selected(frame.matrix,frame.visible_wings,frame.pose.variants,portal350,roof352)}else{0};
        let depth442_allowed=depth442_mode()>=2 && depth445_basic && depth445_region && selected445>=DEPTH445_MIN_INDICES
            && gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::LEQUAL as i32
            && gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0] && gl.is_enabled(glow::DEPTH_TEST)
            && ![glow::SAMPLE_ALPHA_TO_COVERAGE,glow::SAMPLE_COVERAGE,glow::SAMPLE_MASK,glow::BLEND,glow::CULL_FACE,glow::STENCIL_TEST,glow::POLYGON_OFFSET_FILL].iter().any(|&cap|gl.is_enabled(cap));
        let before_stock478=||{
        let mut extra442=(0u32,0u32);
        if depth442_allowed{
            if let Some(depth_only)=self.depth_only.as_ref(){
                gl.use_program(Some(program));
                let color=gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
                gl.color_mask(false,false,false,false);coverage467::uniform_1_i32(gl,program,Some(depth_only),1);
                extra442=mesh.draw_depth(gl,frame.matrix,frame.visible_wings,frame.pose.variants,false,false,true,portal350,roof352,true);
                coverage467::uniform_1_i32(gl,program,Some(depth_only),0);gl.color_mask(color[0],color[1],color[2],color[3]);
            }
        }
        if depth442_mode()==2 && !depth447_private && static_warm382_play_enabled() && self.static_warm382.finished && large && !portrait && !bath_mirror{
            static PLAY_DEPTH447:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
            let hour=frame.light.sources[2];
            let (bit,light)=if (6.0..18.0).contains(&hour){(1u8,"day")}else{(2u8,"night")};
            if depth442_allowed && extra442.0>0 && extra442.1==selected445 && selected445>=DEPTH445_MIN_INDICES{
                if PLAY_DEPTH447.fetch_or(bit,std::sync::atomic::Ordering::Relaxed)&bit==0{
                    eprintln!("DEPTH447B ordinary actual draws={} extra_indices={} selected_indices={selected445} region=true color_order_unchanged=true lighting={light} hour={hour}",extra442.0,extra442.1);
                }
            }else if !depth445_region && extra442==(0,0){
                let fallback_bit=bit<<2;
                if PLAY_DEPTH447.fetch_or(fallback_bit,std::sync::atomic::Ordering::Relaxed)&fallback_bit==0{
                    eprintln!("DEPTH447B ordinary fallback region=false selection_skipped=true selected_indices={selected445} extra_indices=0 lighting={light} hour={hour}");
                }
            }else if (depth442_allowed && extra442.1!=selected445) || (!depth442_allowed && extra442!=(0,0)){
                eprintln!("DEPTH447B ordinary REJECT coverage drift selected={selected445} active={depth442_allowed} actual={}",extra442.1);
            }
        }
            if ordinary478_slot(){
                static STOCK478:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
                let n=STOCK478.fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;
                #[cfg(all(target_os="windows",feature="room-dev"))]
                let proof478=ordinary478_guard::mode()==1;
                #[cfg(not(all(target_os="windows",feature="room-dev")))]
                let proof478=false;
                if timing486_mode()==0&&(proof478||n<=8||n%120==0){eprintln!("MAIN478 stock447b seq={n} extra_draws={} extra_indices={} selected_indices={selected445} region={depth445_region}",extra442.0,extra442.1);}
            }
            extra442
        };
        if phase277::dynamic440(){phase277::mark(gl,trace277,8);}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let domain521_arm=domain521::begin(mesh.domain521_cert,(qa_valid||qa_spans.is_empty())&&!gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)&&!portrait&&!bath_mirror&&!draw_liquid127&&!frame.flight_material329&&(if domain521::manual(){surface_gl::actor529_admitted(actor)}else{actor.is_none()})
            &&frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0]&&soc361.is_none()&&mesh.door_mode381.get()==0
            &&((!ordinary478_slot()&&uniform_depth367_sample::main469_mode()==0)||(domain521::manual()&&ordinary478_slot()&&uniform_depth367_sample::main469_mode()==2&&ordinary478_foreground()))&&!uniform_depth367_sample::oracle462_active()
            &&!qa_spans.iter().any(|&(lo,hi,_,_)|domain521::overlaps(lo,hi)));
        #[cfg(all(target_os="windows",feature="room-dev"))] let assembly541_arm={
            let mut common=0u32;
            if !room_only547_allowed()||actor.is_some()||!frame.avatar.is_empty(){common|=1;}
            if !(qa_valid||qa_spans.is_empty())||portrait||bath_mirror||draw_liquid127||frame.flight_material329||frame.pose.edit_bounds[2]>frame.pose.edit_bounds[0]||soc361.is_some(){common|=1<<4;}
            if frame.render_scale!=100||frame.auto_eye||mesh.door_mode381.get()!=0||depth445_region||selected445!=0||depth442_allowed||!large||gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE){common|=1<<5;}
            if !ordinary478_slot()||!ordinary478_foreground()||uniform_depth367_sample::main469_mode()!=2||uniform_depth367_sample::oracle462_active(){common|=1<<6;}
            let hour=frame.light.sources[2];let day=(6.0..18.0).contains(&hour);
            let dry=frame.light.rain==0.;
            let dark_lights=frame.light.sources[1]==0.&&frame.light.ceiling==0.&&frame.light.zones.iter().all(|&v|v==0.);
            let actual_night_class=(0.0..24.0).contains(&hour)&&!day&&frame.light.sources[1]>0.&&frame.light.ceiling==0.&&frame.light.zones[0]>0.&&frame.light.zones[1..].iter().all(|&v|v==0.);
            let mut kitchen=common;let mut bedroom=common;
            if frame.visible_wings&interior::LIVING==0{kitchen|=1<<1;}
            if frame.visible_wings&interior::BEDROOM==0{bedroom|=1<<1;}
            // Kitchen night was rejected by exact full-frame proof. Do not admit it.
            if !day||!dry||!dark_lights{kitchen|=1<<2;}
            if !dry||!(day&&dark_lights||actual_night_class){bedroom|=1<<2;}
            if !matches!(frame.pose.fridge_doors[1],0.|1.){kitchen|=1<<3;}
            // Same stock VS transforms the certified full Slider issue. Actual
            // native endpoint/day and midpoint/night witnesses, no camera box.
            if !(0.0..=1.0).contains(&frame.pose.joints[2]){bedroom|=1<<3;}
            assembly541::begin([kitchen,bedroom])
        };
        phase277::opaque_begin(gl,trace277);
        #[cfg(all(target_os="windows",feature="room-dev"))] let corridor553_arm=corridor553::main((qa_valid||qa_spans.is_empty())&&!portrait&&!draw_liquid127&&actor.is_none()&&mesh.door_mode381.get()==0&&soc361.is_none()&&!depth442_allowed&&!uniform_depth367_sample::oracle462_active());
        #[cfg(all(target_os="windows",feature="room-dev"))] let kitchen556_arm=kitchen556::main((qa_valid||qa_spans.is_empty())&&!portrait&&!draw_liquid127&&actor.is_none()&&mesh.door_mode381.get()==0&&soc361.is_none()&&!depth442_allowed&&!uniform_depth367_sample::oracle462_active());
        #[cfg(all(target_os="windows",feature="room-dev"))] let bath555_arm=bath555::main((qa_valid||qa_spans.is_empty())&&!portrait&&!draw_liquid127&&actor.is_none()&&mesh.door_mode381.get()==0&&soc361.is_none()&&!depth442_allowed&&!uniform_depth367_sample::oracle462_active()&&bath_zone364_allowed(frame));
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let bath574_warm= !self.static_warm382.finished&&self.static_warm382.stage==12&&!self.static_warm382.awaiting&&self.static_warm382.bath574_ctx.is_none();
        // 576c scope expansion is optional and only available after the untouched stage-12 warm ACK.
        // The exact mirror/eye/world gates and direct563 five-range plan remain mandatory.
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let bath580_scope=self.static_warm382.finished&&ordinary478_guard::bath580_prevalidated();
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let bath580_state=if bath580_scope{
            [(0.0..=1.0).contains(&frame.pose.home[0]),(0.0..=1.0).contains(&frame.pose.home[1]),(0.0..=24.0).contains(&frame.light.sources[2])]
        }else{[frame.pose.home[0]==1.,frame.pose.home[1]==1.,(6.0..18.0).contains(&frame.light.sources[2])]};
        #[cfg(all(target_os="windows",feature="room-dev"))] let bath574_on= bath574::ready(gl)&&bath_mirror&& (bath574_warm||self.static_warm382.finished&&!bath574::first()&&self.static_warm382.bath574_ctx==Some(gl as *const _ as usize))&&(4.30..=6.30).contains(&frame.eye.x)&&(4.90..=6.60).contains(&frame.eye.z)&&(0.35..=2.65).contains(&frame.eye.y)&&bath580_state.into_iter().all(|ok|ok)&&frame.visible_wings&interior::BATH!=0;
        // Independent nonmirror mode: optional stage13 real native warm, exact existing two depth families.
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let bath583_warm=ordinary478_guard::bath583_prevalidated()&&!self.static_warm382.finished&&!self.static_warm382.failed
            &&self.static_warm382.stage==13&&!self.static_warm382.awaiting&&self.static_warm382.bath583_ctx.is_none()
            &&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none();
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let bath583_checks=if ordinary478_guard::bath583_prevalidated(){[true,!bath_mirror,bath574::ready(gl),depthcache561::ready(gl),
            bath583_warm||self.static_warm382.finished&&!bath574::first()&&self.static_warm382.bath583_ctx==Some(gl as *const _ as usize),
            (4.30..=6.30).contains(&frame.eye.x),(4.90..=6.60).contains(&frame.eye.z),(0.35..=2.65).contains(&frame.eye.y),
            (0.0..=1.0).contains(&frame.pose.home[0]),(0.0..=1.0).contains(&frame.pose.home[1]),(0.0..=24.0).contains(&frame.light.sources[2]),frame.visible_wings&interior::BATH!=0]}else{let mut checks=[true;12];checks[0]=false;checks};
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let bath583_on=bath583_checks.into_iter().all(|ok|ok);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let entry590_scope={
            let ctx=gl as *const _ as usize;
            let (raster,packets,_)=if bath_mirror{self.bath_mirror.snapshot581()}else{([0;2],[0;2],false)};
            let shape=match raster{[384,384]=>Some(0),[384,512]=>Some(1),[256,512]=>Some(2),_=>None};
            let tile_box=(4.25..=6.38).contains(&frame.eye.x)&&(4.85..=6.80).contains(&frame.eye.z);
            let inside574=(4.30..=6.30).contains(&frame.eye.x)&&(4.90..=6.60).contains(&frame.eye.z)&&(0.35..=2.65).contains(&frame.eye.y);
            let dark_state=frame.light.sources[2].to_bits()==1094713344&&frame.light.sources[1]==0.&&frame.light.zones[3]==0.
                &&frame.light.ceiling==0.&&frame.light.sky==1.&&frame.bath_aux192==[0.,0.]&&frame.bath_privacy203==0.
                &&frame.pose.shower_flow==0.&&frame.pose.bath_access192[..3]==[0.,0.,0.];
            let vp=frame.matrix.to_cols_array();let look=[vp[3],vp[7],vp[11]];
            let valid_aim=(0.0..=0.16).contains(&look[0])&&(-0.43..=-0.18).contains(&look[1])&&(0.89..=0.99).contains(&look[2]);
            let empty_aim=(0.93..=0.95).contains(&look[0])&&(-0.28..=-0.25).contains(&look[1])&&(0.21..=0.23).contains(&look[2]);
            let subset592=bath592_enabled()&&matches!(raster,[384,384]|[384,512])&&(4.42..=4.54).contains(&frame.eye.x)&&(4.86..=4.88).contains(&frame.eye.z)
                &&(0.29..=0.44).contains(&look[0])&&(-0.31..=-0.22).contains(&look[1])&&(0.86..=0.93).contains(&look[2]);
            let transition592=bath592_enabled()&&raster==[256,512]&&frame.eye.to_array().map(f32::to_bits)==BATH592_EYE
                &&frame.matrix.to_cols_array().map(f32::to_bits)==BATH592_MATRIX&&!frame.depth_prepass;
            let mode:u8=if qa_initial590&&qa_valid&&bath_tile_view288&&!inside574&&frame.visible_wings==70&&qa_spans.len()==37
                &&qa_spans.iter().map(|s|s.1-s.0).sum::<i32>()==207780&&(((4.42..=4.48).contains(&frame.eye.x)&&(4.86..=4.88).contains(&frame.eye.z)&&raster==[384,384]&&valid_aim)||subset592){1}
            else if transition592&&qa_initial590&&qa_valid&&bath_tile_view288&&!inside574&&frame.visible_wings==70&&qa_spans.len()==37&&qa_spans.iter().map(|s|s.1-s.0).sum::<i32>()==207780{3}
            else if qa_common590&&!qa_initial590&&!qa_valid&&qa_spans.is_empty()&&bath_tile_color288()&&!tile_box
                &&self.kitchen_main_qa.iter().any(|q|q.solid_part==Some((0,53)))&&frame.visible_wings==71
                &&(3.88..=4.17).contains(&frame.eye.x)&&(5.35..=5.43).contains(&frame.eye.z)&&raster==[384,512]&&empty_aim{2}else{0};
            let mode_index=if mode!=0{Some((mode-1)as usize)}else{None};
            let warming=mode_index.is_some_and(|idx|!self.static_warm382.finished&&!self.static_warm382.awaiting
                 &&static_warm382_mirror589_index(self.static_warm382.stage)==Some(idx)&&mirror589_warming==Some(idx)
                 &&self.static_warm382.mirror589_pending.is_some_and(|(c,st,_)|c==ctx&&st==self.static_warm382.stage));
            let ready=mode_index.is_some_and(|idx|self.static_warm382.finished&&!bath574::first()&&self.static_warm382.bath590_ctx[idx]==Some(ctx)
                 &&shape.is_some_and(|s|mirror589_on[s]));
            let common=bath590_enabled()&&bath_mirror&&large&&frame.large_depth_allowed&&qa_common590&&bath574::ready(gl)&&dark_state
                 &&frame.eye.y.to_bits()==1070218609&&frame.eye.is_finite()&&frame.matrix.is_finite()&&frame.pose.variants==1206857&&frame.pose.home[..2]==[1.,1.]
                 &&shape.is_some()&&packets==[90096,62820]&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()
                 &&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none()&&!gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE);
            if mode!=0&&self.bath577.active(){super::doortrace565::event("bathtrace577-game.tsv","bath590_scope",[direct563::entry_frame590(),mode as u64,common as u64,warming as u64,ready as u64,qa_valid as u64,qa_spans.len() as u64,qa_spans.iter().map(|s|(s.1-s.0) as u64).sum()]);}
            if common&&(warming||ready){(mode,warming,mode==1&&subset592)}else{(0,false,false)}
        };
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let broad593_empty=qa_common590&&!qa_initial590&&!qa_valid&&bath_mirror&&large&&qa_spans.is_empty()&&bath_tile_color288()
            && !((4.25..=6.38).contains(&frame.eye.x)&&(4.85..=6.80).contains(&frame.eye.z))
            &&self.kitchen_main_qa.iter().any(|q|q.solid_part==Some((0,53)));
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let broad593_checks={
            let ctx=Some(gl as *const _ as usize);
            // Exact real main warm ledgers union: stage13 four, stage14 eight, stage15 four.
            // Mirror crop never gates the actual broad gameplay path.
            let warm=self.static_warm382.finished&&self.static_warm382.bath583_ctx==ctx&&self.static_warm382.bath590_ctx[..2].iter().all(|&x|x==ctx)
                &&self.static_warm382.direct567_ctx==ctx&&direct563::broad_families_warm593(gl);
            let endpoint=matches!(frame.pose.home[0],0.|1.)&&frame.pose.home[1]==1.;
            let state=frame.light.sources[2].to_bits()==1094713344&&frame.light.sources[1]==0.&&frame.light.zones[3]==0.&&frame.light.ceiling==0.&&frame.light.sky==1.
                &&frame.bath_aux192==[0.,0.]&&frame.bath_privacy203==0.&&frame.pose.shower_flow==0.&&frame.pose.bath_access192[..3]==[0.,0.,0.]
                &&frame.pose.variants==1206857;
            [bath593_enabled(),warm,frame.visible_wings&interior::BATH!=0,large,frame.large_depth_allowed,qa_common590,qa_valid||broad593_empty,
             frame.eye.is_finite()&&frame.matrix.is_finite(),endpoint,state,!frame.flight_material329,!gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE),
             gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none()]
        };
        #[cfg(all(target_os="windows",feature="room-dev"))] let broad593_on=broad593_checks.into_iter().all(|ok|ok);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let tile597_scope={
            let ctx=Some(gl as *const _ as usize);
            let warm=bath597_enabled()&&!self.static_warm382.finished&&!self.static_warm382.failed&&!self.static_warm382.awaiting
                &&match self.static_warm382.stage{13=>bath583_on&&bath583_warm,14|15=>entry590_scope.1,_=>false};
            let ready=bath597_enabled()&&broad593_on&&self.static_warm382.tile597_ctx.iter().all(|&x|x==ctx)&&tile597::synced(gl);
            (tile597::ready(gl)&&(warm||ready),warm&&tile597::ready(gl))
        };
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let direct577_legacy= (entry590_scope.0!=0 || bath583_on || bath574_warm&&bath574_on || self.static_warm382.finished && self.static_warm382.direct567_ctx==Some(gl as *const _ as usize)
                || !self.static_warm382.finished && direct563::warm567()==Some(self.static_warm382.stage)
                    && !self.static_warm382.awaiting && self.static_warm382.direct567_ctx.is_none())
            && (qa_valid||entry590_scope.0==2) && (entry590_scope.0!=0||bath574_on||!bath_mirror);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let direct577_on=direct563::admitted() && depthcache561::ready(gl) && !self.static_warm382.failed
            && (direct577_legacy||broad593_on) && mesh.exact_static280 && mesh.total==8655615 && mesh.opaque==8346141
            && mesh.corridor553_cert && mesh.bath555_cert && mesh.kitchen556_cert
            && !portrait && !draw_liquid127 && actor.is_none() && frame.avatar.is_empty()
            && !frame.flight_material329 && frame.render_scale==100 && frame.anisotropy==16 && frame.shadow_quality==2048
            && frame.indirect_mode==1 && frame.kitchen_effects==2 && !frame.auto_eye && frame.light.rain==0. && frame.focus[2]<=0.
            && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && soc361.is_none() && mesh.door_mode381.get()==0
            && !depth442_allowed && !uniform_depth367_sample::oracle462_active();
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if self.bath577.active(){
            let b=bath577::reject_mask([bath574::ready(gl),bath_mirror,
                bath574_warm||self.static_warm382.finished&&!bath574::first()&&self.static_warm382.bath574_ctx==Some(gl as *const _ as usize),
                (4.30..=6.30).contains(&frame.eye.x),(4.90..=6.60).contains(&frame.eye.z),(0.35..=2.65).contains(&frame.eye.y),
                bath580_state[0],bath580_state[1],bath580_state[2],frame.visible_wings&interior::BATH!=0]);
            let d=bath577::reject_mask([direct563::admitted(),depthcache561::ready(gl),!self.static_warm382.failed,
                direct577_legacy||broad593_on,
                qa_valid||entry590_scope.0==2||broad593_empty,mesh.exact_static280,mesh.total==8655615,mesh.opaque==8346141,mesh.corridor553_cert,mesh.bath555_cert,mesh.kitchen556_cert,
                !portrait,broad593_on||entry590_scope.0!=0||bath574_on||!bath_mirror,!draw_liquid127,actor.is_none(),frame.avatar.is_empty(),!frame.flight_material329,
                frame.render_scale==100,frame.anisotropy==16,frame.shadow_quality==2048,frame.indirect_mode==1,frame.kitchen_effects==2,!frame.auto_eye,
                frame.light.rain==0.,frame.focus[2]<=0.,frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0],soc361.is_none(),mesh.door_mode381.get()==0,
                !depth442_allowed,!uniform_depth367_sample::oracle462_active()]);
            self.bath577.gate(b,d,bath574_on,direct577_on,bath_mirror,alt364.is_some());
            self.bath577.scope580(bath580_scope,bath580_state);
            self.bath577.scope583(bath583_on,bath583_warm,bath577::reject_mask(bath583_checks),direct577_on);
            if frame.visible_wings&interior::BATH!=0{self.bath577.scope593(bath577::reject_mask(broad593_checks),broad593_on,direct577_on,direct577_legacy,broad593_empty,qa_valid);}
        }
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if static_warm382_tub_enabled()&&!self.static_warm382.finished&&self.static_warm382.stage==13&&!(bath583_on&&direct577_on){
            eprintln!("BATH583 WARM_NOT_PROVEN original_nonmirror_fallback=true outer_admitted={direct577_on} tub_gate={bath583_on}");
        }
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,5);
        #[cfg(all(target_os="windows",feature="room-dev"))]
        let usage=if direct577_on{
            bath574::set_mode(bath574_on);direct563::set_tub583(bath583_on,bath583_warm);direct563::set_entry590(entry590_scope.0,entry590_scope.2);direct563::set_broad593(broad593_on,direct577_legacy,entry590_scope.0,entry590_scope.2,wall595&&qa_valid);tile597::arm(tile597_scope.0);let warming567=direct563::warm567();if warming567.is_some(){direct563::reset_warm567();} let result=direct563::draw(gl,program,||mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
            frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,
                         frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&qa_spans,portal350,roof352,wardrobe_primitive362,None,None));
            let entry_paid=direct563::entry_commit590();let tile_work=tile597::work();let tile_committed=direct563::committed597();tile597::arm(false);
            if tile597_scope.1&&tile_committed{
                let stage=self.static_warm382.stage;let expect=match stage{13=>[1,12408,0,1,0],14=>[1,12408,1,0,0],15=>[1,12408,1,0,1],_=>[0;5]};
                if tile_work==expect{self.static_warm382.tile597_pending=Some((gl as *const _ as usize,stage));eprintln!("BATH597 WARM_ACTUAL stage={stage} exact_color_p0=true work={tile_work:?} awaiting_real_fence=true");}
            }
            if tile597_scope.0&&self.bath577.active(){super::doortrace565::event("bathtrace577-game.tsv","bath597_outcome",[direct563::entry_frame590(),u64::from(tile_committed),tile_work[0]as u64,tile_work[1]as u64,tile_work[2]as u64,tile_work[3]as u64,tile_work[4]as u64,0]);}
            direct563::clear_broad593();direct563::set_entry590(0,false);bath574::set_mode(false);direct563::set_tub583(false,false);match result{Ok(v)=>{
                if entry590_scope.1{
                    if entry_paid{self.static_warm382.bath590_pending=Some((gl as *const _ as usize,self.static_warm382.stage));eprintln!("BATH590 WARM_ACTUAL stage={} mode={} exact_main_plan=true backup=1 awaiting_real_fence=true",self.static_warm382.stage,entry590_scope.0);}
                    else{self.static_warm382.bath590_pending=None;eprintln!("BATH590 WARM_NOT_PROVEN stage={} mode={} stock_fallback=true",self.static_warm382.stage,entry590_scope.0);}
                }
                if bath583_warm&&bath583_on{if direct563::bath_commit583(){self.static_warm382.bath583_pending=Some((gl as *const _ as usize,13));eprintln!("BATH583 WARM_ACTUAL exact_four_paid=true indices=262308 backup=1 awaiting_real_fence=true");}else{self.static_warm382.bath583_pending=None;eprintln!("BATH583 WARM_NOT_PROVEN original_nonmirror_fallback=true");}}
                if bath574_warm&&bath574_on{if direct563::bath_commit574(){self.static_warm382.bath574_pending=Some((gl as *const _ as usize,12));eprintln!("BATH574 WARM_ACTUAL exact_five_paid=true backup=1 awaiting_real_fence=true");}else{self.static_warm382.bath574_pending=None;eprintln!("BATH574 WARM_NOT_PROVEN fallback569=true");}}
                if let Some(step)=warming567{
                    if direct563::warm_commit567(){
                        self.static_warm382.direct567_pending=Some((gl as *const _ as usize,step));super::doortrace565::event("doortrace565-game.tsv","direct_warm_actual",[self.static_warm382.generation,step as u64,1,0,0,0,0,0]);
                        eprintln!("DIRECT567 WARM_ACTUAL generation={} stage={step} all_four_first_sync=true all_four_paid=true exact_plan=true backup=1 awaiting_real_fence=true",self.static_warm382.generation);
                    }else{self.static_warm382.direct567_pending=None;eprintln!("DIRECT567 WARM_NOT_PROVEN stage={step} original559_fallback_until_fence=true");}
                } v
            },Err(e)=>{direct563::fatal(&e);return None;}}
        }else if ordinary478_slot() && soc361.is_none(){
            let leg=ordinary478_region(frame.eye);
            let scope=if leg<3 && frame.ordinary478_scope && (ordinary478_guard::mode()!=2||timing486_mode()!=0){ordinary478_scope_sha(frame)}else{None};
            let eligible=leg<3 && scope.is_some() && frame.ordinary478_scope && ordinary478_foreground() && (!scripted484_enabled()||super::dynamic418::scripted484_ready(leg,frame.eye)) && frame.slice_camera269 && frame.eye.is_finite() && frame.matrix.is_finite()
                && bath425_mode()==2 && self.static_warm382.finished && qa_valid && mesh.exact_static280
                && !portrait && !bath_mirror && !draw_liquid127 && !frame.flight_material329
                && frame.entry_cull284.is_none() && portal350.is_none() && roof352.is_none() && wardrobe_primitive362.is_none()
                && mesh.door_mode381.get()==0 && gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()
                && gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none()
                && uniform_depth367_sample::main469_programs_ok(gl,std::iter::once(program).chain(qa_spans.iter().map(|q|q.2.program)));
            uniform_depth367_sample::main478(gl,leg,frame.eye.to_array(),frame.matrix.to_cols_array(),scope.as_deref(),eligible,before_stock478,||mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
                frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&qa_spans,portal350,roof352,wardrobe_primitive362,None,None))
        }else if uniform_depth367_sample::main469_mode()!=0&&soc361.is_none(){
            let leg=super::dynamic418::leg();
            let eligible=bath425_mode()==2&&component454::mode()==1&&self.static_warm382.finished&&!portrait&&!bath_mirror&&!draw_liquid127&&mesh.door_mode381.get()==0&&uniform_depth367_sample::main469_programs_ok(gl,std::iter::once(program).chain(qa_spans.iter().map(|q|q.2.program)));
            uniform_depth367_sample::main469(gl,leg,frame.eye.to_array(),eligible,||mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
                frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&qa_spans,portal350,roof352,wardrobe_primitive362,None,None))
        }else{before_stock478();mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
            frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,
                         frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&qa_spans,portal350,roof352,wardrobe_primitive362,soc361,None)};
        #[cfg(not(all(target_os="windows",feature="room-dev")))]
        let usage=mesh.draw_opaque(gl,frame.matrix,Some((frame.visible_wings,self.slice_pair269 && frame.slice_camera269,(self.wardrobe_pair273 && frame.wardrobe_camera273).then_some(frame.eye),
            frame.entry_cull284.filter(|_|self.exact_shadow269 && mesh.exact_static280 && frame.pose.edit_bounds[2]<=frame.pose.edit_bounds[0] && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)))),program,&self.uniforms,chess,
                         frame.pose.variants,stock_visible,Some(snack_recipe),monster_active,&qa_spans,portal350,roof352,wardrobe_primitive362,soc361,None);
        phase277::opaque_end(gl,trace277);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,6);
        #[cfg(all(target_os="windows",feature="room-dev"))] {drop(kitchen556_arm);drop(bath555_arm);drop(corridor553_arm);drop(domain521_arm);drop(assembly541_arm);}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if let Some(t)=shot460{component454::register460(gl,t,&usage);}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if let Some(s)=shot462{uniform_depth367_sample::finish462(gl,s,&usage);}
        if self.static_warm382.finished{component454::paid(&self.kitchen_main_qa,&usage);}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if rebase551_allowed()&&self.static_warm382.finished&&!portrait&&!bath_mirror&&actor.is_none()&&frame.avatar.is_empty(){
            use std::collections::BTreeMap;
            type Count=(u64,u64);
            static TOTAL:std::sync::OnceLock<std::sync::Mutex<(u64,BTreeMap<(u8,i32,i32,bool),Count>)>>=std::sync::OnceLock::new();
            let mut t=TOTAL.get_or_init(||std::sync::Mutex::new((0,BTreeMap::new()))).lock().unwrap();
            t.0=t.0.saturating_add(1);
            for (slot,route) in self.kitchen_main_qa.iter().enumerate(){
                let Some((part,kind))=route.solid_part else{continue;};
                let (draws,indices)=usage[slot];if draws==0||indices==0{continue;}
                if (part,kind)==(9999,-1)||route.kind_mask351.is_some(){
                    let x=t.1.entry((frame.visible_wings,part,kind,route.kind_mask351.is_some())).or_default();
                    x.0=x.0.saturating_add(draws as u64);x.1=x.1.saturating_add(indices as u64);
                }
            }
            if t.0==1||t.0%120==0{for (&(wing,part,kind,masked),&(draws,indices)) in &t.1{
                eprintln!("REBASE551 ACTUAL wing_mask={wing} part={part} kind={kind} masked={masked} frames={} actual_draws={draws} actual_indices={indices} ordinary_noactor=true",t.0);
            }}
        }
        if phase277::dynamic440(){phase277::mark(gl,trace277,9);}
        if composition_shot374.is_some(){depth_family374_shot_finish(composition_count374);}
        #[cfg(all(target_os="windows",feature="room-dev"))]
        if bath425_mode()!=0 && self.static_warm382.finished{
            let get=|key|self.kitchen_main_qa.iter().position(|q|q.solid_part==Some(key)).and_then(|i|usage.get(i).copied()).unwrap_or((0,0));
            let (gd,gi)=get(BATH425_KEY);let (sd,si)=get(SOFA432_KEY);let (ld,li)=get(LIVING435_KEY);
            if nonbath509_manual(){let (draws,indices)=get(NONBATH509_KIND3);if draws>0&&indices>0{
                self.manual_perf508.alias_kind3(draws as u64,indices as u64);
                static PAID509:std::sync::OnceLock<()>=std::sync::OnceLock::new();PAID509.get_or_init(||eprintln!("NONBATH509 actual material=(0,3) draws={draws} indices={indices} native_quality_pending=true"));
            }}
            let (draws,indices)=(gd+sd+ld,gi+si+li);
            if ordinary478_guard::radical501_manual_allowed()&&RADICAL508_LEGACY_SELECTED.load(std::sync::atomic::Ordering::Acquire)&&draws>0&&indices>0{
                self.manual_perf508.alias([gd as u64,sd as u64,ld as u64],[gi as u64,si as u64,li as u64]);
                static ACTIVE508:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                ACTIVE508.get_or_init(||eprintln!("RADICAL508 legacy501 active=true draws={draws} indices={indices} generic={gi} sofa={si} living={li} native_quality_pending=true manual=true"));
            }
            let leg=super::dynamic418::leg();
            if leg<3{
                static TOTAL:std::sync::Mutex<[(u64,u64,u64,u64,u64,u64);3]>=std::sync::Mutex::new([(0,0,0,0,0,0);3]);
                let mut a=TOTAL.lock().unwrap();let x=&mut a[leg];x.0+=1;x.1+=draws as u64;x.2+=indices as u64;
                x.3+=gi as u64;x.4+=si as u64;x.5+=li as u64;
                if li!=0 && (x.5==li as u64 || x.0%60==0){eprintln!("LIVING435 actual leg={leg} frames={} indices={} dedicated_draws={ld}",x.0,x.5);}
                if (gi!=0 && x.3==gi as u64)||(si!=0 && x.4==si as u64){eprintln!("BATH432 paid leg={leg} generic_indices={} sofa_indices={}",x.3,x.4);}
                if x.0==1 || x.0%60==0 || (draws!=0 && x.1==draws as u64){eprintln!("BATH425 census leg={leg} frames={} draws={} tris={}",x.0,x.1,x.2/3);}
            }
            if let Some((snap,leg,done))=shot425{
                if (if living435_mode()==3{ld!=0 && li!=0}else{draws!=0 && indices!=0}){
                    done.fetch_or(1<<leg,std::sync::atomic::Ordering::Relaxed);
                    match uniform_depth367_sample::compare423(gl,snap,leg,draws as u64,indices as u64){
                        Ok(())=>{
                            eprintln!("BATH425 PROOF PASS leg={leg} draws={draws} tris={}",indices/3);
                            eprintln!("BATH432 native families leg={leg} generic_indices={gi} sofa_indices={si}");
                            if living435_mode()==3{eprintln!("LIVING435 PROOF PASS leg={leg} draws={ld} indices={li} reference=accepted432");}
                        },
                        Err(e)=>eprintln!("BATH426B PROOF REJECT leg={leg} compare {e}"),
                    }
                }
            }
        }

        #[cfg(all(target_os="windows",feature="room-dev"))]
        replay_samples371::finish_frame(gl);
        // Witness the actual screenshot frame after the unchanged opaque draw.
        // This proves source use and dynamic state, not skipped kernel counts.
        if self.light_support369_linked!=0 && REQUEST346.load(std::sync::atomic::Ordering::Relaxed){
            static SHOT369:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            SHOT369.get_or_init(||eprintln!(
                "LIGHT_SUPPORT369 rendered mode={} exact_mesh={} actor={} stock_mirror={} zones={:?} aux={:?} sky={} hour={} sun={} lamp={} ceiling={} strip={:?} hall_curtain={} bedroom_curtain={} home={:?} fridge={:?} joints={:?} wardrobe={:?} screen={:?} wet={:?} air={:?} indirect={}",
                self.light_support369_linked,mesh.exact_static280,actor.is_some(),bath_mirror,frame.light.zones,
                frame.bath_aux192,frame.light.sky,frame.light.sources[2],frame.light.sources[0],frame.light.sources[1],frame.light.ceiling,frame.light.strip,frame.light.hall_curtain,frame.light.sources[3],
                frame.pose.home,frame.pose.fridge_doors,frame.pose.joints,frame.pose.wardrobe_motion,frame.pose.bath_screen2,
                frame.pose.bath_wet204,frame.bath_air203.0,frame.indirect_mode));
        }
        #[cfg(all(target_os="windows",feature="room-dev"))]
        uniform_depth367_sample::observe(gl,depth367_sample_state.0,depth367_sample_state.1,uniform_depth367_mode(),frame.eye.to_array(),frame.matrix.to_cols_array());
        for (slot,route) in self.kitchen_main_qa.iter().enumerate(){
            use std::sync::atomic::{AtomicU32,Ordering::Relaxed};
            static LAST:[AtomicU32;SOLID_COUNT]=[const {AtomicU32::new(u32::MAX)};SOLID_COUNT];
            let (eligible_draws,eligible_indices)=usage[slot];
            #[cfg(all(target_os="windows",feature="room-dev"))]
            if route.solid_part==Some((0,53))&&wall595{
                let actual=eligible_draws==1&&eligible_indices==14424&&qa_valid&&wall595_scope.2==Some(route.program)&&wall595_link::ready(gl,route.program);
                if wall595_scope.1&&actual&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING).is_none()&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING).is_none(){
                    self.static_warm382.wall595_pending=Some((gl as *const _ as usize,13,route.program));eprintln!("BATH595 WARM_ACTUAL stage=13 exact_p2=true indices=14424 nonmirror=true awaiting_real_fence=true");
                }
                if self.bath577.active(){super::doortrace565::event("bathtrace577-game.tsv","bath595_outcome",[direct563::entry_frame590(),u64::from(actual),eligible_draws as u64,eligible_indices as u64,0,0,0,0]);}
            }
            if actor_loop360_on() && route.solid_part==Some((9999,-1))
                && actor.is_some() && eligible_indices>0
                && route.uniforms.get(gl,route.program,"actorKernelRadius360").is_some(){
                static LOOP360_SEEN:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                LOOP360_SEEN.get_or_init(||eprintln!("ACTOR_LOOP360 actual actor=true radius=1 taps=9 draws={eligible_draws} indices={eligible_indices}"));
            }
            if startup_observe358() && !portrait && eligible_draws>0 && eligible_indices>0 {
                if let Some((part,kind))=route.solid_part {
                    if self.startup_used358.insert((part,kind)) {
                        eprintln!("STARTUP358 first_route generation={} part={part} kind={kind} draws={eligible_draws} indices={eligible_indices} after_world={}",self.startup_generation358,self.first_world358);
                    }
                }
            }
            if idle353_mode()!=0 && route.solid_part==Some((9999,-1)){
                static IDLE353_LAST:AtomicU32=AtomicU32::new(u32::MAX);
                let allowed=idle353_allowed(&frame);
                let selected=route.idle353.is_some() && allowed;
                let used=selected && eligible_indices>0;
                let state=(u32::from(idle353_mode())<<4)|(u32::from(allowed)<<2)|(u32::from(selected)<<1)|u32::from(used);
                if IDLE353_LAST.swap(state,Relaxed)!=state{
                    eprintln!("IDLE353 route mode={} allowed={allowed} selected={selected} used={used} draws={} indices={} carried={:?} phone_bits={} count={}",
                        idle353_mode(),eligible_draws,eligible_indices,frame.carried,frame.phone[0].to_bits(),frame.pose.footprints124.count);
                }
            }
            if mask351_mode()!=0 && route.solid_part==Some((9999,-1)){
                static MASK351_LAST:AtomicU32=AtomicU32::new(u32::MAX);
                let selected=!std::ptr::eq(route,route.select351(frame.light.zones));
                let used=selected && eligible_indices>0;
                let state=(u32::from(mask351_mode())<<4) | (u32::from(selected)<<1) | u32::from(used);
                if MASK351_LAST.swap(state,Relaxed)!=state{
                    eprintln!("MASK351 route mode={} selected={selected} used={used} zones_bits={:?} draws={} indices={}",
                        mask351_mode(),frame.light.zones.map(f32::to_bits),eligible_draws,eligible_indices);
                }
            }
            if LAST[slot].swap(eligible_indices,Relaxed)!=eligible_indices {
                if let Some(part)=route.solid_part {
                    static SEEN:[AtomicU32;SOLID_COUNT]=[const {AtomicU32::new(0)};SOLID_COUNT];
                    if eligible_indices>0 && SEEN[slot].swap(1,Relaxed)==0 {
                        eprintln!("SOLID_SHADER active part={part:?} draws={eligible_draws} indices={eligible_indices}");
                    }
                    continue;
                }
                if no_tile_qa && route.group.is_none(){
                    eprintln!("KITCHEN_COLOR_QA skip=p23 specialized_indices={} expected_max={} unchanged_depth_max=74211",
                        eligible_indices,kitchen_color_max);
                }
                if combined{
                    eprintln!("ASSEMBLY_COMBINED_QA part={} literal={} active={} eligible_draws={} eligible_indices={} expected_max={}",
                        route.group.map_or(86,|g|g.assembly()),route.on,qa_valid,eligible_draws,eligible_indices,
                        route.group.map_or(kitchen_color_max,|g|g.triangles()*3));
                }else if let Some(group)=route.group{
                    eprintln!("ASSEMBLY_MAIN_QA part={} literal={} active={} eligible_draws={} eligible_indices={} expected_max={}",
                        group.assembly(),route.on,qa_valid,eligible_draws,eligible_indices,group.triangles()*3);
                }else{
                    eprintln!("KITCHEN_MAIN_QA literal86={} active={} eligible_draws={} eligible_indices={} expected_max={}",
                        route.on,qa_valid,eligible_draws,eligible_indices,kitchen_color_max);
                }
            }
        }
        let fallback_tail360=frame_tail_span360("world_fallback_avatar");
        if !frame.avatar.is_empty() {
            gl.bind_vertex_array(Some(mesh.fallback.0));
            gl.bind_buffer(glow::ARRAY_BUFFER,Some(mesh.fallback.1));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER,bytes(&frame.avatar),glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLES,0,frame.avatar.len() as i32);
            gl.bind_vertex_array(Some(mesh.vao));
        }
        drop(fallback_tail360);
        let alpha_tail360=frame_tail_span360("world_transparent_liquid");
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,7);
        phase277::mark(gl,trace277,9);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE,glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(false);
        if draw_liquid127 {
            if let Some(t)=&mut *trace277{t.flags|=16;}
            if let Some(gpu)=self.liquid_gpu127.as_ref() {
                gl.bind_vertex_array(Some(gpu.vao));
                gl.draw_arrays(glow::TRIANGLES,0,gpu.count);
                gl.bind_vertex_array(Some(mesh.vao));
            }
        }
        let mut first=0;
        let mut pending:Option<(i32,i32)>=None;
        let bath_visible=frame.visible_wings&interior::BATH!=0;
        let spray=if bath_visible && frame.pose.shower_flow>0.001 {interior::BATH_SPRAY202}else{0};
        let tap=if bath_visible && (frame.pose.bath_access192[2]>=0.02 || frame.pose.basin_tail49<0.65) {interior::BATH_VANITY_GLASS202}else{0};
        let transparent_wings=u16::from(frame.visible_wings)|(if uniform("bathMirrorTrust49").is_some(){0}else{spray})|tap|
            if kitchen_fx.ribbons {interior::KITCHEN_RIBBONS}else{0};
        for &(end,mask,wing,item) in &mesh.transparent {
            if mask & frame.pose.variants!=0 && (wing==0 || transparent_wings & wing!=0)
                && item.map_or(true,|id|drink_visible[id]) {
                if let Some(t)=&mut *trace277{t.flags|=16;}
                // Preserve authored transparency order and coalesce the new
                // section boundaries whenever no actual visibility gap exists.
                if let Some((lo,hi))=pending {
                    if hi==first {pending=Some((lo,end));}
                    else {
                        gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,(mesh.opaque+lo)*4);
                        pending=Some((first,end));
                    }
                } else {pending=Some((first,end));}
            }
            first=end;
        }
        if let Some((lo,hi))=pending {
            gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,(mesh.opaque+lo)*4);
        }
        drop(alpha_tail360);
        }
        let cleanup_tail360=frame_tail_span360("world_gl_cleanup");
        phase277::mark(gl,trace277,10);
        #[cfg(all(target_os="windows",feature="room-dev"))] self.bath577.mark(gl,8);
        gl.depth_mask(true);
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER,None);
        for i in (0..textures.len() as u32+u32::from(extra.is_some())+u32::from(photo.is_some())).rev() {
            gl.active_texture(glow::TEXTURE0+if i==14 {15}else{i});
            gl.bind_texture(glow::TEXTURE_2D,None);
        }
        if bath_mirror{
            coverage467::uniform_1_i32(gl,program,uniform("bathMirrorMode").as_ref(),0);
            self.bath_mirror.unbind(gl);
            gl.active_texture(glow::TEXTURE0);
        }
        if bounds_unit298 {
            coverage467::uniform_1_i32(gl,program,uniform("hallBoundsReady298").as_ref(),0);
            gl.active_texture(glow::TEXTURE0+16);gl.bind_texture(glow::TEXTURE_2D,None);
            gl.active_texture(glow::TEXTURE0);
        }
        gl.use_program(None);
        phase277::mark(gl,trace277,11);
        drop(cleanup_tail360);
        // The inner world pass actually reached its end (also when depth atlas is None).
        // In the actor path this confirms its supplied world callback was really invoked.
        if startup_observe358() && !portrait && !self.first_world358 {
            self.world_submitted358=true;
        }
        depth
    }

    unsafe fn draw_player(&self, gl: &glow::Context,player:bool,brew_hands109:bool,water:bool,mist:bool,screen2:bool,frame:&Frame) {
        let (Some(program),Some(mesh)) = (self.program,self.mesh.as_ref()) else { return };
        if self.kitchen_assembly281.is_some(){return;}
        // Uniforms on this program still hold the pose and camera from draw().
        gl.use_program(Some(program));
        gl.bind_vertex_array(Some(mesh.vao));
        gl.disable(glow::CULL_FACE);
        gl.enable(glow::DEPTH_TEST);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE,glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(true);
        gl.depth_func(glow::LEQUAL);
        if player || brew_hands109 {
            let hands=self.uniforms.get(gl,program,"brewHandsOnly109");
            coverage467::uniform_1_i32(gl,program,hands.as_ref(),brew_hands109 as i32);
            let phone_uniform=self.uniforms.get(gl,program,"phoneMesh150");
            let phone_available=mesh.phone_hand_indices150>0 && phone_uniform.is_some();
            coverage467::uniform_1_i32(gl,program,phone_uniform.as_ref(),i32::from(phone_available));
            // A custom shader or GLB retains the legacy hand: the extra index
            // tail is submitted only to the exact shader pair that supports it.
            let count=mesh.water_start-mesh.body_start-if phone_available {0} else {mesh.phone_hand_indices150};
            gl.color_mask(false,false,false,false);
            gl.draw_elements(glow::TRIANGLES,count,glow::UNSIGNED_INT,mesh.body_start*4);
            gl.color_mask(true,true,true,true);
            gl.depth_func(glow::EQUAL);
            gl.draw_elements(glow::TRIANGLES,count,glow::UNSIGNED_INT,mesh.body_start*4);
            gl.depth_func(glow::LEQUAL);
            coverage467::uniform_1_i32(gl,program,hands.as_ref(),0);
        }
        // Blend the surface once, over the submerged portions of both bodies.
        // Foam, exposed skin and toys already own their depth.
        if self.uniforms.get(gl,program,"bathMirrorTrust49").is_some(){
            if mist {
                gl.depth_mask(false);
                gl.draw_elements(glow::TRIANGLES,mesh.total-mesh.mist_start,glow::UNSIGNED_INT,mesh.mist_start*4);
                gl.depth_mask(true);
            }
            if water || screen2 || bath_final49::spray_visible(frame) {
                gl.depth_mask(false);
                bath_final49::layers(gl,mesh,frame.eye,frame.pose.variants,water,bath_final49::spray_visible(frame),screen2,false);
                gl.depth_mask(true);
            }
        } else {
        if water || mist {
            gl.depth_mask(false);
            let start=if water {mesh.water_start} else {mesh.mist_start};
            let end=if mist {mesh.total} else {mesh.mist_start};
            gl.draw_elements(glow::TRIANGLES,end-start,glow::UNSIGNED_INT,start*4);
            gl.depth_mask(true);
        }
        if screen2{
            gl.depth_mask(false);
            draw_bath_screen2(gl,mesh);
            gl.depth_mask(true);
        }
        }
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }
}

unsafe fn draw_bath_screen2(gl:&glow::Context,mesh:&Mesh){
    let mut first=0;
    for &(end,_,wing,_) in &mesh.transparent{
        if wing==interior::BATH_SCREEN2 {
            gl.draw_elements(glow::TRIANGLES,end-first,glow::UNSIGNED_INT,(mesh.opaque+first)*4);
        }
        first=end;
    }
}

fn photo152()->Option<image::RgbaImage>{
    let exe=std::env::current_exe().ok()?;
    let dir=exe.parent()?;
    let path=["Bedroom.png","Bedroom.jpg"].map(|name|dir.join(name)).into_iter().find(|p|p.is_file())?;
    let mut reader=image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits=image::Limits::default();
    limits.max_image_width=Some(4096);
    limits.max_image_height=Some(4096);
    limits.max_alloc=Some(96*1024*1024);
    reader.limits(limits);
    let img=reader.decode().ok()?;
    if img.width()<32 || img.height()<32 {return None;}
    Some(img.resize_to_fill(1113,507,image::imageops::FilterType::Triangle).into_rgba8())
}

fn contact_strength158(setting:u16)->f32{
    #[cfg(feature="room-dev")]
    {
        static QA:std::sync::OnceLock<Option<f32>>=std::sync::OnceLock::new();
        let qa=*QA.get_or_init(||{
            std::env::var_os("OPENANI_VISUAL_QA_OUT")?;
            let value=std::env::var("OPENANI_QA_CONTACT_STRENGTH").ok()?.parse::<f32>().ok()?;
            if !(0. ..=1.).contains(&value){return None;}
            eprintln!("QA contactStrength158: {value:.3}");
            Some(value)
        });
        if let Some(value)=qa{return value;}
    }
    crate::profile::room_contact_strength158(setting)
}

#[cfg(all(target_os="windows",feature="room-dev"))]
mod corridor553 {
use super::*;use sha2::{Sha256,Digest};use std::cell::{Cell,RefCell};
const VS:&str="c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30";
const FS:&str="4fb968fda23675d5faa40a558dee1cbc9c65608afb0d71b409b7ce5cc43fc807";
const CAND:&str="05657be45cb11e173e4b9f838be0060bf762a86c9e6a8e93780bfd29580e88c2";
const R:&[(usize,i32,i32,&str,&str)]=&[
(57,1958061,1985013,"6153f9d90e54a1f111a5d274124d3218df4a8ca10bd28ac6d08c9e1956550dca","e879abbfa324e0283cdb61241072a146fb4f0c150e97112f006cccee4a059725"),
(59,1994079,2010033,"6eb394c15dc38bb5ab1fb3d8e5efd772ec0e5833b3f5e3b1c37884a7db70e348","d8470b2dde7624ac2d4e63533b200a06c2452233360a6ff923181976ef56f7b3"),
(70,2630265,2638149,"0c1143c8661f191e063d426096e61d2cfcd9256d66e176bda8a6740fa1b87213","5e3bdf1baf088300b6a2a88a80b185b95213119d211f6655c518e1aaee28b5e4"),
(70,2689245,2750745,"9ae4ad19ebe57c1a129b6e491bf5e41162d5bd7c0a950693a86e0c44073fa8b3","3e157d96168db661e4af0414c89dccb2d594a9dc3f72be567ccbf6ece27472b1"),
(90,3626085,3630705,"3e6f2afa297167871618e85e816be13b992ae719269ff24d758eb7028230998e","52d23e1f2e6b326f44d2e3cfece8de968bbacd7c4f548b721c4417c13a4e42d0"),
(121,6068004,6080514,"7316011786b241eaf848b644f431466f489d0bad6d5853f907f7978a86d0db28","887858aab4bc9d2823bd2a6cf06c9ec19c1066d2e13ffd4828efd44a14c81c1c"),
];const COUNTS:[[u32;3];6]=[[9480,17472,0],[1380,324,14250],[7884,0,0],[56148,5352,0],[4620,0,0],[12510,0,0]];

#[derive(Default,Clone,Copy,PartialEq,Eq)]struct Stats{eligible:u64,indices:u64,paid:u64,paid_indices:u64,rejected:u64,reason:u32,seen:u8}
struct Pair{stock:glow::Program,alias:glow::Program,ctx:usize,first:bool,disabled:bool}
const ELEMS:usize=207;const SCHEMA:&str="47c3b6f615ea3d7926d82545fee893900ebfbe47bc30b56f60263371305f8de3";
thread_local!{static RAW:Cell<bool>=const{Cell::new(false)};static PHYSICAL:Cell<bool>=const{Cell::new(false)};static PAIR:RefCell<Option<Pair>>=const{RefCell::new(None)};static ACTIVE:Cell<bool>=const{Cell::new(false)};static STATS:Cell<Stats>=Cell::new(Stats::default());static LAST:Cell<Option<Stats>>=const{Cell::new(None)};static SEQ:Cell<u64>=const{Cell::new(0)};}
pub(super) fn requested()->bool{ordinary478_guard::corridor553_allowed()}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn geometry(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],len:usize)->Result<(),String>{
if !scene.exact_static280||scene.opaque!=8346141||v.len()!=2460392||i.len()!=len||spans.windows(2).any(|w|w[0].1>w[1].0){return Err(format!("553 mesh shape {} {} {} expected {len}",scene.opaque,v.len(),i.len()));}let mut union=Sha256::new();
for (n,&(section,lo,hi,eh,vh)) in R.iter().enumerate(){let s=scene.sections.get(section).ok_or("553 section")?;let overlaps:Vec<_>=spans.iter().filter(|p|p.0<hi&&p.1>lo).copied().collect();if scene.sections[section-1].end>lo||s.end<hi||lo%3!=0||hi%3!=0||overlaps.as_slice()!=[(lo,hi,(0,-1))]{return Err(format!("553 parent range {lo}..{hi} actual={overlaps:?}"));}
let(mut e,mut h,mut old)=(Sha256::new(),Sha256::new(),Sha256::new());for x in [section as i32,lo,hi]{old.update(x.to_le_bytes());}let mut counts=[0u32;3];let mut prev=None;
for (corner,&id) in i.get(lo as usize..hi as usize).ok_or("553 range")?.iter().enumerate(){let z=v.get(id as usize).ok_or("553 index")?;if !z.iter().all(|x|x.is_finite())||z[11]<0.||z[11]>=127.5||z[12].to_bits()!=0{return Err("553 invalid binding".into());}let k=(z[11]+0.5) as i32;let code=(z[11]-k as f32)*256.;if code<0.||code>=128.||code.fract()!=0.||(k as f32+code/256.).to_bits()!=z[11].to_bits(){return Err("553 finish".into());}if corner%3==0{prev=Some(z[11].to_bits());}else if prev!=Some(z[11].to_bits()){return Err("553 heterogeneous triangle".into());}counts[match k{0=>0,2=>1,52=>2,_=>return Err("553 kind".into())}]+=1;e.update(id.to_le_bytes());old.update(id.to_le_bytes());for x in z{h.update(x.to_bits().to_le_bytes());old.update(x.to_bits().to_le_bytes());}}
if counts!=COUNTS[n]||format!("{:x}",e.finalize())!=eh||format!("{:x}",h.finalize())!=vh{return Err(format!("553 ordered hash/count {section} {lo}..{hi} {counts:?}"));}union.update(old.finalize());eprintln!("CORRIDOR553 CERT section={section} lo={lo} hi={hi} counts={counts:?} ordered_exact=true physical_len={len}");}
if format!("{:x}",union.finalize())!="c6d721073ad2d20eac9cd833a1e50d4f5e31a4a6969285f43823a03237046c7f"{return Err("553 union digest".into());}Ok(())}
pub(super) fn raw(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],fetch:bool,weld:u8){if !requested(){return;}PHYSICAL.with(|x|x.set(false));let ok=if fetch||weld!=0{Err("fetch/weld forbidden".into())}else{geometry(scene,spans,&scene.vertices,&scene.indices,8655615)};RAW.with(|x|x.set(ok.is_ok()));match ok{Ok(())=>eprintln!("CORRIDOR553 RAW_CERT exact=true before_shader_links=true indices=8655615"),Err(e)=>eprintln!("CORRIDOR553 RAW_REJECT reason={e} original_551_fallback=true")}}
pub(super) fn physical(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{if !requested(){return false;}let ok=if !RAW.with(|x|x.get())||fetch||weld!=0{Err("raw/fetch/weld guard".into())}else{geometry(scene,spans,v,i,9710217)};PHYSICAL.with(|x|x.set(ok.is_ok()));match ok{Ok(())=>{eprintln!("CORRIDOR553 PHYSICAL_CERT exact=true indices=9710217 domains=6 corners=129420");true},Err(e)=>{eprintln!("CORRIDOR553 PHYSICAL_REJECT reason={e} original_551_fallback=true");false}}}
pub(super) unsafe fn install(gl:&glow::Context,stock:glow::Program,stages:&[(u32,String)],stock_cache:bool){if !requested(){return;}let res=(||->Result<(),String>{if !PHYSICAL.with(|x|x.get())||stages.len()!=2||stages[0].0!=glow::VERTEX_SHADER||stages[1].0!=glow::FRAGMENT_SHADER{return Err("physical/stage guard".into());}let(v,f)=(&stages[0].1,&stages[1].1);if hash(v.as_bytes())!=VS||hash(f.as_bytes())!=FS||!gl.get_program_link_status(stock)||(!stock_cache&&!generic_nk373_stage_cert(gl,stock,VS,FS)){return Err("actual stock source/link guard".into());}if PAIR.with(|x|x.borrow().is_some()){return Err("duplicate alias context".into());}let renderer=gl.get_parameter_string(glow::RENDERER);if !matches!(renderer.as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||gl.get_parameter_string(glow::VENDOR)!="NVIDIA Corporation"{return Err("actual RTX driver".into());}
let c=compact349(f.clone(),Some((1u128<<0)|(1<<2)|(1<<52)),false);if hash(c.as_bytes())!=CAND||c.len()!=247087||["discard","gl_FragDepth","gl_SampleMask","imageStore","atomicCounter","result="].iter().any(|p|f.matches(p).count()!=c.matches(p).count()){return Err("candidate source transform".into());}let key=cache_key358(gl,v,&c).ok_or("exact private cache key unavailable")?;let key_s=program_cache335::digest391(&key);
let alias=family559::load(gl,&key,"corridor553")?;let cache_hit=true;
if let Err(e)=coverage467::register_family(gl,stock,alias,ELEMS,SCHEMA){gl.delete_program(alias);return Err(e);}PAIR.with(|x|*x.borrow_mut()=Some(Pair{stock,alias,ctx:gl as *const _ as usize,first:true,disabled:false}));eprintln!("CORRIDOR553 LINK stock={stock:?} alias={alias:?} schema={SCHEMA} elements={ELEMS} vs={VS} fs_stock={FS} fs_candidate={CAND} cache_key={key_s} stock_cache={stock_cache} alias_cache_hit={cache_hit} exact_source=true separate_roster=true");Ok(())})();if let Err(e)=res{eprintln!("CORRIDOR553 LINK_REJECT reason={e} original_551_fallback=true");}}
pub(super) fn warm_status(gl:&glow::Context){if requested(){let ready=PAIR.with(|x|x.borrow().as_ref().is_some_and(|p|p.ctx==gl as *const _ as usize&&!p.disabled&&coverage467::ready_family(gl,p.stock,p.alias)));eprintln!("CORRIDOR553 WARM_STATUS separate_roster=true alias_ready={ready} original_551_fallback={} actual_paid_pending=true",!ready);}}
pub(super) struct Main;impl Drop for Main{fn drop(&mut self){ACTIVE.with(|a|a.set(false));if !requested(){return;}let s=STATS.with(|x|x.get());let seq=SEQ.with(|x|{let n=x.get()+1;x.set(n);n});let changed=LAST.with(|x|{let c=x.get()!=Some(s);x.set(Some(s));c});if changed||seq%120==0{eprintln!("CORRIDOR553 FRAME seq={seq} eligible={} indices={} paid={} paid_indices={} rejected={} reason={} seen={:02x}",s.eligible,s.indices,s.paid,s.paid_indices,s.rejected,s.reason,s.seen);}}}
pub(super) fn reset_speculative(){STATS.with(|x|x.set(Stats::default()));}
pub(super) fn main(ok:bool)->Main{STATS.with(|x|x.set(Stats::default()));ACTIVE.with(|a|a.set(requested()&&ok));Main}fn change(f:impl FnOnce(&mut Stats)){STATS.with(|x|{let mut s=x.get();f(&mut s);x.set(s);});}fn reject(bit:u32)->bool{change(|s|{s.rejected+=1;s.reason|=bit;});false}
pub(super) unsafe fn issue(gl:&glow::Context,cert:bool,lo:i32,hi:i32,key:(i32,i32),count:i32,stock:glow::Program,write:bool)->bool{if !ACTIVE.with(|x|x.get()){return false;}let Some(n)=R.iter().position(|r|r.1<hi&&lo<r.2)else{return false;};let r=R[n];if !cert||(lo,hi,key,count,write)!=(r.1,r.2,(0,-1),1,true){return reject(1);}change(|s|{s.eligible+=1;s.indices+=(hi-lo) as u64;s.seen|=1<<n;});PAIR.with(|x|{let mut x=x.borrow_mut();let Some(p)=x.as_mut()else{return reject(2);};if p.disabled||p.ctx!=gl as *const _ as usize||p.stock!=stock||!coverage467::ready_family(gl,stock,p.alias){return reject(4);}let mut vp=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut vp);if vp!=[0,0,1920,1080]||gl.get_parameter_i32(glow::SAMPLES)!=2||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock)||gl.get_parameter_i32(glow::DEPTH_FUNC)!=glow::LEQUAL as i32||!gl.is_enabled(glow::DEPTH_TEST)||gl.is_enabled(glow::BLEND)||gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)||gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)!=[true;4]||!gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]{return reject(8);}let first=p.first;let writes=match coverage467::flush_family(gl,stock,p.alias,first){Ok(n)=>n,Err(e)=>{p.disabled=true;eprintln!("CORRIDOR553 UNIFORM_REJECT {e}");return reject(16);}};if first{if writes!=ELEMS{p.disabled=true;return reject(32);}p.first=false;}gl.use_program(Some(p.alias));gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);gl.use_program(Some(stock));change(|s|{s.paid+=1;s.paid_indices+=(hi-lo) as u64;});if first{eprintln!("CORRIDOR553 PAID first=true range={lo}..{hi} typed_elements={writes} original_draw_order=true");}if gl.get_error()!=glow::NO_ERROR{p.disabled=true;reject(64);}true})}
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){PAIR.with(|x|{let mut x=x.borrow_mut();if x.as_ref().is_some_and(|p|p.ctx==gl as *const _ as usize&&p.stock==stock){let p=x.take().unwrap();coverage467::unregister_family_alias(gl,p.stock,p.alias);gl.delete_program(p.alias);}});}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod bath555 {
use super::*;use sha2::{Digest,Sha256};use std::cell::{Cell,RefCell};
const VS:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
const FS:&str="dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0";
const CAND:&str="59a388a80119bd3e7538b3f529cfb2b474a1973e775066cf578a52a17cdd8eab";
const LO:i32=7767783;const HI:i32=7944387;

#[derive(Default,Clone,Copy,PartialEq,Eq)]struct Stats{eligible:u64,indices:u64,paid:u64,paid_indices:u64,rejected:u64,reason:u32}
struct Pair{stock:glow::Program,alias:glow::Program,ctx:usize,first:bool,disabled:bool}
const ELEMS:usize=439;const SCHEMA:&str="b7d34d31e41db77fff5e57998c0b59f300bf5f63b8c3bcbce018efd502b028c9";
thread_local!{static RAW:Cell<bool>=const{Cell::new(false)};static PHYSICAL:Cell<bool>=const{Cell::new(false)};static STAGES:RefCell<Option<(String,String)>>=const{RefCell::new(None)};static STOCK:Cell<Option<glow::Program>>=const{Cell::new(None)};static PAIR:RefCell<Option<Pair>>=const{RefCell::new(None)};static ACTIVE:Cell<bool>=const{Cell::new(false)};static STATS:Cell<Stats>=Cell::new(Stats::default());static LAST:Cell<Option<Stats>>=const{Cell::new(None)};static SEQ:Cell<u64>=const{Cell::new(0)};}
pub(super) fn requested()->bool{ordinary478_guard::bath555_allowed()}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}fn bath_family390_mesh(scene:&interior::Scene)->bool {
    // Every native EBO corner; effective assembly0 is only the raw rail183/kind2 after exact VS remap.
    let mut seen=0usize;let mut counts=[0usize;4];let mut pairs=[[0usize;64];4];let mut slots=[0usize;3];
    for (row,&(lo,hi,part)) in BATH_ZONE364_RANGES.iter().enumerate(){
        let Some(ix)=scene.indices.get(lo as usize..hi as usize)else{return false;};
        for &j in ix{
            let Some(v)=scene.vertices.get(j as usize)else{return false;};
            if !v.iter().all(|x|x.is_finite()) || v[12]!=part as f32{return false;}
            let k=(v[11]+0.5) as i32;
            if !match part{183=>k==2,154=>matches!(k,2|3),151|152=>matches!(k,0|1|2|3|46|49),_=>false}{return false;}
            let code=if matches!(part,151|152){match k{3=>51,2=>52,_=>0}}else{0};
            if (k as f32+code as f32/256.).to_bits()!=v[11].to_bits(){eprintln!("BATH_FAMILY390 fallback encoded part={part} kind={k} raw={}",v[11]);return false;}
            counts[row]+=1;pairs[row][k as usize]+=1;slots[match code{0=>0,51=>1,52=>2,_=>return false}]+=1;seen+=1;
        }
    }
    let expected=[[(2,2304)].as_slice(),[(2,13776),(3,53760)].as_slice(),[(0,192),(1,2172),(2,7632),(3,12048),(46,672),(49,32676)].as_slice(),[(0,7728),(1,9228),(2,4692),(3,12048),(46,672),(49,17004)].as_slice()];
    if seen!=176604 || slots!=[140184,24096,12324] || counts!=[2304,67536,55392,51372] || expected.iter().enumerate().any(|(r,e)|e.iter().any(|&(k,n)|pairs[r][k]!=n)){return false;}
    eprintln!("BATH_FAMILY390 native indices={seen} sections={counts:?} slots={slots:?} effective_pairs=15 rail_remap=183_to_0 exact=true");true
}
fn bath_family390_source(frag:&str,vert:&str,mode:u8)->Option<String>{
    use sha2::{Digest,Sha256};
    if !uniform_depth367_source(frag,vert) || !late_domains367_vert(vert){return None;}
    if mode==7{eprintln!("BATH_FAMILY390 source mode=7 raw_bytes={} removed=0 dynamic_ids=true",frag.len());return Some(frag.to_owned());}
    if mode!=8{return None;}
    const RANGES:&[(usize,usize)]=&[
        (78740,79501),
        (79824,80471),
        (80639,81421),
        (81445,81554),
        (81929,82081),
        (82105,82608),
        (82632,83822),
        (83863,84015),
        (87069,87139),
        (87438,87540),
        (87953,90531),
        (90576,90943),
        (90966,91000),
        (91446,91768),
        (91834,93560),
        (93609,93647),
        (93701,93893),
        (93972,94029),
        (94165,94779),
        (94941,95635),
        (95717,96063),
        (96120,96479),
        (96616,96812),
        (97374,97545),
        (97674,97971),
        (98007,98087),
        (98106,98264),
        (98303,98491),
        (98522,98688),
        (98707,98789),
        (98808,100123),
        (100142,103392),
        (103421,105665),
        (105684,105896),
        (105915,106051),
        (106070,106465),
        (106484,106633),
        (106668,106991),
        (107045,109050),
        (109069,128287),
        (128306,129205),
        (129224,129403),
        (129422,129844),
        (129863,130355),
        (130374,130464),
        (130483,130712),
        (130731,130803),
        (130822,130903),
        (131821,132028),
        (132202,132840),
        (134269,134587),
        (134605,135092),
        (135110,136103),
        (136122,136159),
        (136186,136253),
        (136272,136429),
        (136448,136684),
        (138207,138707),
        (138726,140592),
        (140611,141706),
        (141725,144083),
        (144140,145366),
        (145385,146033),
        (146052,146242),
        (146273,146442),
        (146461,146549),
        (146568,146660),
        (146679,147007),
        (147026,147069),
        (147104,147789),
        (147808,147852),
        (150046,151956),
        (152008,152150),
        (152383,153099),
        (153208,153366),
        (153631,153774),
        (158921,159135),
        (159800,159972),
        (163231,163510),
        (167102,167387),
        (168568,168955),
        (169083,169434),
        (173990,174220),
        (187296,187827),
        (198776,199268),
        (201935,202250),
        (202961,203121),
        (203801,204290),
        (204626,205040),
        (205369,205682),
        (205756,206143),
        (206188,207157),
        (208332,208736),
        (208914,210330),
        (210538,210726),
        (213563,213900),
        (214724,216022),
        (216150,218670),
        (228195,228468),
        (228487,228632),
        (228785,229880),
        (230229,230876),
        (231028,231181),
        (231481,231810),
        (231867,232298),
        (232350,233097),
        (233517,234135),
        (234189,234613),
        (234708,235059),
        (235083,235351),
        (235539,235784),
        (236102,238345),
        (238490,238827),
        (241232,242199),
    ];
    let mut out=frag.to_owned();
    for &(a,b) in RANGES.iter().rev(){if a>=b || !out.is_char_boundary(a) || !out.is_char_boundary(b){return None;}out.replace_range(a..b,"");}
    if format!("{:x}",Sha256::digest(out.as_bytes()))!="4a33b37222bbe2d4973b0b295d94b74dfd36b1ac311204abc22e3eef0f17dea7"{return None;}
    eprintln!("BATH_FAMILY390 source mode=8 raw_bytes={} bodies={} removed={} dynamic_ids=true",frag.len(),RANGES.len(),frag.len()-out.len());Some(out)
}

pub(super) fn raw(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],fetch:bool,weld:u8){if !requested(){return;}PHYSICAL.with(|x|x.set(false));let ok=!fetch&&weld==0&&scene.exact_static280&&scene.opaque==8346141&&scene.indices.len()==8655615&&scene.vertices.len()==2460392&&bath_zone364_dynamic(scene,spans)&&bath_family390_mesh(scene);RAW.with(|x|x.set(ok));eprintln!("BATH555 RAW_CERT exact={ok} before_links=true corners=176604 effective_pairs=15 finish_buckets=140184,24096,12324 original_fallback={}",!ok);}
pub(super) fn physical(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{if !requested(){return false;}let ok=RAW.with(|x|x.get())&&!fetch&&weld==0&&i.len()==9710217&&v.len()==2460392&&i.as_ptr()==scene.indices.as_ptr()&&v.as_ptr()==scene.vertices.as_ptr()&&bath_zone364_dynamic(scene,spans)&&bath_family390_mesh(scene);PHYSICAL.with(|x|x.set(ok));eprintln!("BATH555 PHYSICAL_CERT exact={ok} actual_upload_arrays=true physical_ebo={} corners=176604 original_fallback={}",i.len(),!ok);ok}
pub(super) fn capture(stages:&[(u32,String)],header:&str,vertex:&str,fragment:&str,shared:&str)->bool{if !requested()||stages.len()!=2||stages[0].0!=glow::VERTEX_SHADER||stages[1].0!=glow::FRAGMENT_SHADER||hash(stages[0].1.as_bytes())!=VS||hash(stages[1].1.as_bytes())!=FS{return false;}let Some(raw)=bath_family390_source(fragment,vertex,8)else{eprintln!("BATH555 SOURCE_REJECT injected raw original_fallback=true");return false;};let c=final_stage358(header,glow::FRAGMENT_SHADER,&raw,shared);if hash(c.as_bytes())!=CAND{eprintln!("BATH555 SOURCE_REJECT candidate_final={} original_fallback=true",hash(c.as_bytes()));return false;}STAGES.with(|x|*x.borrow_mut()=Some((stages[0].1.clone(),c)));true}
pub(super) unsafe fn stock_link(gl:&glow::Context,stock:glow::Program,cached:bool){if !requested(){return;}let ok=gl.get_program_link_status(stock)&&(cached||generic_nk373_stage_cert(gl,stock,VS,FS));STOCK.with(|x|x.set(ok.then_some(stock)));if !ok{STAGES.with(|x|x.borrow_mut().take());}eprintln!("BATH555 STOCK_LINK exact={ok} stock={stock:?} stock_cache={cached} original_fallback={}",!ok);}
pub(super) unsafe fn install(gl:&glow::Context,stock:glow::Program,cert:bool){if !requested(){return;}let res=(||->Result<(),String>{if !cert||!PHYSICAL.with(|x|x.get())||STOCK.with(|x|x.get())!=Some(stock){return Err("actual physical/main stock pair guard".into());}if PAIR.with(|x|x.borrow().as_ref().is_some_and(|p|p.stock==stock&&p.ctx==gl as *const _ as usize&&!p.disabled)){return Ok(());}if PAIR.with(|x|x.borrow().is_some()){return Err("duplicate alias context".into());}let(v,f)=STAGES.with(|x|x.borrow_mut().take()).ok_or("exact linked source missing")?;if hash(v.as_bytes())!=VS||hash(f.as_bytes())!=CAND||!gl.get_program_link_status(stock){return Err("candidate source/link guard".into());}let renderer=gl.get_parameter_string(glow::RENDERER);if !matches!(renderer.as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||gl.get_parameter_string(glow::VENDOR)!="NVIDIA Corporation"{return Err("actual RTX guard".into());}let key=cache_key358(gl,&v,&f).ok_or("exact private cache unavailable")?;let key_s=program_cache335::digest391(&key);
let alias=family559::load(gl,&key,"bath555")?;let hit=true;if let Err(e)=coverage467::register_family(gl,stock,alias,ELEMS,SCHEMA){gl.delete_program(alias);return Err(e);}PAIR.with(|x|*x.borrow_mut()=Some(Pair{stock,alias,ctx:gl as *const _ as usize,first:true,disabled:false}));eprintln!("BATH555 LINK stock={stock:?} alias={alias:?} schema={SCHEMA} elements={ELEMS} vs={VS} fs_stock={FS} fs_candidate={CAND} cache_key={key_s} alias_cache_hit={hit} exact_source=true separate_roster=true");Ok(())})();if let Err(e)=res{eprintln!("BATH555 LINK_REJECT reason={e} original_fallback=true");}}
pub(super) fn warm_status(gl:&glow::Context){if requested(){let ready=PAIR.with(|x|x.borrow().as_ref().is_some_and(|p|p.ctx==gl as *const _ as usize&&!p.disabled&&coverage467::ready_family(gl,p.stock,p.alias)));eprintln!("BATH555 WARM_STATUS separate_roster=true alias_ready={ready} original_fallback={} actual_paid_pending=true",!ready);}}
pub(super) struct Main;impl Drop for Main{fn drop(&mut self){ACTIVE.with(|a|a.set(false));if !requested(){return;}let s=STATS.with(|x|x.get());let seq=SEQ.with(|x|{let n=x.get()+1;x.set(n);n});let changed=LAST.with(|x|{let c=x.get()!=Some(s);x.set(Some(s));c});if changed||seq%120==0{eprintln!("BATH555 FRAME seq={seq} eligible={} indices={} paid={} paid_indices={} rejected={} reason={}",s.eligible,s.indices,s.paid,s.paid_indices,s.rejected,s.reason);}}}
pub(super) fn reset_speculative(){STATS.with(|x|x.set(Stats::default()));}
pub(super) fn main(ok:bool)->Main{STATS.with(|x|x.set(Stats::default()));ACTIVE.with(|a|a.set(requested()&&ok));Main}fn change(f:impl FnOnce(&mut Stats)){STATS.with(|x|{let mut s=x.get();f(&mut s);x.set(s);});}fn reject(bit:u32)->bool{change(|s|{s.rejected+=1;s.reason|=bit;});false}
pub(super) unsafe fn issue(gl:&glow::Context,cert:bool,lo:i32,hi:i32,key:(i32,i32),count:i32,stock:glow::Program,write:bool)->bool{if !ACTIVE.with(|x|x.get())||lo>=HI||hi<=LO{return false;}if !cert||(lo,hi,key,count,write)!=(LO,HI,(-1,-1),1,true){return reject(1);}change(|s|{s.eligible+=1;s.indices+=(HI-LO) as u64;});PAIR.with(|x|{let mut x=x.borrow_mut();let Some(p)=x.as_mut()else{return reject(2);};if p.disabled||p.ctx!=gl as *const _ as usize||p.stock!=stock||!coverage467::ready_family(gl,stock,p.alias){return reject(4);}let mut vp=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut vp);if vp!=[0,0,1920,1080]||gl.get_parameter_i32(glow::SAMPLES)!=2||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock)||gl.get_parameter_i32(glow::DEPTH_FUNC)!=glow::LEQUAL as i32||!gl.is_enabled(glow::DEPTH_TEST)||gl.is_enabled(glow::BLEND)||gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)||gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)!=[true;4]||!gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]{return reject(8);}let first=p.first;let writes=match coverage467::flush_family(gl,stock,p.alias,first){Ok(n)=>n,Err(e)=>{p.disabled=true;eprintln!("BATH555 UNIFORM_REJECT {e}");return reject(16);}};if first{if writes!=ELEMS{p.disabled=true;return reject(32);}p.first=false;}gl.use_program(Some(p.alias));gl.draw_elements(glow::TRIANGLES,HI-LO,glow::UNSIGNED_INT,LO*4);gl.use_program(Some(stock));change(|s|{s.paid+=1;s.paid_indices+=(HI-LO) as u64;});if first{eprintln!("BATH555 PAID first=true range={LO}..{HI} typed_elements={writes} original_draw_order=true no_split=true");}if gl.get_error()!=glow::NO_ERROR{p.disabled=true;reject(64);}true})}
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){PAIR.with(|x|{let mut x=x.borrow_mut();if x.as_ref().is_some_and(|p|p.ctx==gl as *const _ as usize&&p.stock==stock){let p=x.take().unwrap();coverage467::unregister_family_alias(gl,p.stock,p.alias);gl.delete_program(p.alias);}});}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod kitchen556 {
use super::*;use sha2::{Sha256,Digest};use std::cell::{Cell,RefCell};
const VS:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
const FS:&str="09ae4e61132be11e20ba57591c7cceff5b5e002fca4add97a10f8eba638077c9";
const CAND:&str="5dba110678a1696e70133e0ac81feee68e8449ac3223556f94d7dec3670a3968";
const LO:i32=2750745;const HI:i32=3077280;const KEY:(i32,i32)=(9999,-1);
const EH:&str="ec2a9a3f64a559bd335a058b0783191b5d62c7817fecadede2bb8a7a8d4374a5";
const VH:&str="5d6358592b66dfffa5294dfcf4ccec303fb393d7bea60652278916588b07191e";
const R:&[(usize,i32,i32,&str,&str)]=&[(71,LO,HI,EH,VH)];
#[derive(Default,Clone,Copy,PartialEq,Eq)]struct Stats{eligible:u64,indices:u64,paid:u64,paid_indices:u64,rejected:u64,reason:u32,seen:u8}
struct Pair{stock:glow::Program,alias:glow::Program,ctx:usize,first:bool,disabled:bool}
const ELEMS:usize=410;const SCHEMA:&str="c22c4036e522fd43eb6d46b00fc915163d2c91bfc36b907ded32c2f94f5c63d4";
thread_local!{static RAW:Cell<bool>=const{Cell::new(false)};static PHYSICAL:Cell<bool>=const{Cell::new(false)};static PAIR:RefCell<Option<Pair>>=const{RefCell::new(None)};static ACTIVE:Cell<bool>=const{Cell::new(false)};static STATS:Cell<Stats>=Cell::new(Stats::default());static LAST:Cell<Option<Stats>>=const{Cell::new(None)};static SEQ:Cell<u64>=const{Cell::new(0)};}
pub(super) fn requested()->bool{ordinary478_guard::kitchen556_allowed()}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn geometry(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],len:usize)->Result<(),String>{
 if !scene.exact_static280||scene.opaque!=8346141||v.len()!=2460392||i.len()!=len||spans.windows(2).any(|w|w[0].1>w[1].0){return Err(format!("556 mesh shape {} {} {} expected {len}",scene.opaque,v.len(),i.len()));}
 let s=scene.sections.get(71).ok_or("556 section")?;
 let overlaps:Vec<_>=spans.iter().filter(|p|p.0<HI&&p.1>LO).copied().collect();
 if scene.sections[70].end!=LO||s.end!=HI||s.wing!=2||s.nonbath435!=0||s.stock||overlaps.as_slice()!=[(LO,HI,KEY)]{return Err(format!("556 exact whole route {overlaps:?}"));}
 let(mut e,mut h)=(Sha256::new(),Sha256::new());
 for &id in i.get(LO as usize..HI as usize).ok_or("556 EBO range")?{let z=v.get(id as usize).ok_or("556 VBO index")?;if !z.iter().all(|x|x.is_finite())||z[12]!=86.{return Err("556 raw part finite".into());}e.update(id.to_le_bytes());for x in z{h.update(x.to_bits().to_le_bytes());}}
 if format!("{:x}",e.finalize())!=EH||format!("{:x}",h.finalize())!=VH{return Err("556 exact ordered target arrays changed".into());}
 eprintln!("KITCHEN556 TARGET_CERT section=71 range={LO}..{HI} key={KEY:?} physical_len={len} raw86=true ebo_sha={EH} vbo_sha={VH} exact=true");Ok(())
}
pub(super) fn raw(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],fetch:bool,weld:u8){if !requested(){return;}PHYSICAL.with(|x|x.set(false));let ok=if fetch||weld!=0{Err("fetch/weld forbidden".into())}else{geometry(scene,spans,&scene.vertices,&scene.indices,8655615)};RAW.with(|x|x.set(ok.is_ok()));match ok{Ok(())=>eprintln!("KITCHEN556 RAW_CERT exact=true before_shader_links=true indices=8655615"),Err(e)=>eprintln!("KITCHEN556 RAW_REJECT reason={e} original_551_fallback=true")}}
pub(super) fn physical(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{if !requested(){return false;}let ok=if !RAW.with(|x|x.get())||fetch||weld!=0{Err("raw/fetch/weld guard".into())}else{geometry(scene,spans,v,i,9710217)};PHYSICAL.with(|x|x.set(ok.is_ok()));match ok{Ok(())=>{eprintln!("KITCHEN556 PHYSICAL_CERT exact=true indices=9710217 domains=1 corners=326535");true},Err(e)=>{eprintln!("KITCHEN556 PHYSICAL_REJECT reason={e} original_551_fallback=true");false}}}
pub(super) unsafe fn install(gl:&glow::Context,stock:glow::Program,stages:&[(u32,String)],stock_cache:bool){if !requested(){return;}let res=(||->Result<(),String>{if !PHYSICAL.with(|x|x.get())||stages.len()!=2||stages[0].0!=glow::VERTEX_SHADER||stages[1].0!=glow::FRAGMENT_SHADER{return Err("physical/stage guard".into());}let(v,f)=(&stages[0].1,&stages[1].1);if hash(v.as_bytes())!=VS||hash(f.as_bytes())!=FS||!gl.get_program_link_status(stock)||(!stock_cache&&!generic_nk373_stage_cert(gl,stock,VS,FS)){return Err("actual stock source/link guard".into());}if PAIR.with(|x|x.borrow().is_some()){return Err("duplicate alias context".into());}let renderer=gl.get_parameter_string(glow::RENDERER);if !matches!(renderer.as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||gl.get_parameter_string(glow::VENDOR)!="NVIDIA Corporation"{return Err("actual RTX driver".into());}
if f.matches("flat in int assembly;").count()!=1||f.contains("const int assembly=86;")||!f.contains("layout(early_fragment_tests) in;")||v.matches("assembly=part;").count()!=1||v.matches("int part=int(bindingIds.y+0.5);").count()!=1{return Err("actual assembly/early gate".into());}
let compact:String=v.chars().filter(|x|!x.is_ascii_whitespace()).collect();if compact.match_indices("assembly=").filter(|(i,_)|!compact[*i+9..].starts_with('=')).count()!=1{return Err("actual assembly assignment changed".into());}
let c=f.replacen("flat in int assembly;","const int assembly=86;",1);if hash(c.as_bytes())!=CAND||c.matches("const int assembly=86;").count()!=1||c.replacen("const int assembly=86;","flat in int assembly;",1)!=*f||["discard","gl_FragDepth","gl_SampleMask","imageStore","atomicCounter","result="].iter().any(|p|f.matches(p).count()!=c.matches(p).count()){return Err("exact reversible one-literal source transform".into());}let key=cache_key358(gl,v,&c).ok_or("exact private cache key unavailable")?;let key_s=program_cache335::digest391(&key);
let alias=family559::load(gl,&key,"kitchen556")?;let cache_hit=true;
if let Err(e)=coverage467::register_family(gl,stock,alias,ELEMS,SCHEMA){gl.delete_program(alias);return Err(e);}PAIR.with(|x|*x.borrow_mut()=Some(Pair{stock,alias,ctx:gl as *const _ as usize,first:true,disabled:false}));eprintln!("KITCHEN556 LINK stock={stock:?} alias={alias:?} schema={SCHEMA} elements={ELEMS} vs={VS} fs_stock={FS} fs_candidate={CAND} cache_key={key_s} stock_cache={stock_cache} alias_cache_hit={cache_hit} exact_source=true separate_roster=true");Ok(())})();if let Err(e)=res{eprintln!("KITCHEN556 LINK_REJECT reason={e} original_551_fallback=true");}}
pub(super) fn warm_status(gl:&glow::Context){if requested(){let ready=PAIR.with(|x|x.borrow().as_ref().is_some_and(|p|p.ctx==gl as *const _ as usize&&!p.disabled&&coverage467::ready_family(gl,p.stock,p.alias)));eprintln!("KITCHEN556 WARM_STATUS separate_roster=true alias_ready={ready} original_551_fallback={} actual_paid_pending=true",!ready);}}
pub(super) struct Main;impl Drop for Main{fn drop(&mut self){ACTIVE.with(|a|a.set(false));if !requested(){return;}let s=STATS.with(|x|x.get());let seq=SEQ.with(|x|{let n=x.get()+1;x.set(n);n});let changed=LAST.with(|x|{let c=x.get()!=Some(s);x.set(Some(s));c});if changed||seq%120==0{eprintln!("KITCHEN556 FRAME seq={seq} eligible={} indices={} paid={} paid_indices={} rejected={} reason={} seen={:02x}",s.eligible,s.indices,s.paid,s.paid_indices,s.rejected,s.reason,s.seen);}}}
pub(super) fn reset_speculative(){STATS.with(|x|x.set(Stats::default()));}
pub(super) fn main(ok:bool)->Main{STATS.with(|x|x.set(Stats::default()));ACTIVE.with(|a|a.set(requested()&&ok));Main}fn change(f:impl FnOnce(&mut Stats)){STATS.with(|x|{let mut s=x.get();f(&mut s);x.set(s);});}fn reject(bit:u32)->bool{change(|s|{s.rejected+=1;s.reason|=bit;});false}
pub(super) unsafe fn issue(gl:&glow::Context,cert:bool,lo:i32,hi:i32,key:(i32,i32),count:i32,stock:glow::Program,write:bool)->bool{if !ACTIVE.with(|x|x.get()){return false;}let Some(n)=R.iter().position(|r|r.1<hi&&lo<r.2)else{return false;};let r=R[n];if !cert||(lo,hi,key,count,write)!=(r.1,r.2,KEY,1,true){return reject(1);}change(|s|{s.eligible+=1;s.indices+=(hi-lo) as u64;s.seen|=1<<n;});PAIR.with(|x|{let mut x=x.borrow_mut();let Some(p)=x.as_mut()else{return reject(2);};if p.disabled||p.ctx!=gl as *const _ as usize||p.stock!=stock||!coverage467::ready_family(gl,stock,p.alias){return reject(4);}let mut vp=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut vp);if vp!=[0,0,1920,1080]||gl.get_parameter_i32(glow::SAMPLES)!=2||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock)||gl.get_parameter_i32(glow::DEPTH_FUNC)!=glow::LEQUAL as i32||!gl.is_enabled(glow::DEPTH_TEST)||gl.is_enabled(glow::BLEND)||gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)||gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)!=[true;4]||!gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]{return reject(8);}let first=p.first;let writes=match coverage467::flush_family(gl,stock,p.alias,first){Ok(n)=>n,Err(e)=>{p.disabled=true;eprintln!("KITCHEN556 UNIFORM_REJECT {e}");return reject(16);}};if first{if writes!=ELEMS{p.disabled=true;return reject(32);}p.first=false;}gl.use_program(Some(p.alias));gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);gl.use_program(Some(stock));change(|s|{s.paid+=1;s.paid_indices+=(hi-lo) as u64;});if first{eprintln!("KITCHEN556 PAID first=true range={lo}..{hi} typed_elements={writes} original_draw_order=true");}if gl.get_error()!=glow::NO_ERROR{p.disabled=true;reject(64);}true})}
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){PAIR.with(|x|{let mut x=x.borrow_mut();if x.as_ref().is_some_and(|p|p.ctx==gl as *const _ as usize&&p.stock==stock){let p=x.take().unwrap();coverage467::unregister_family_alias(gl,p.stock,p.alias);gl.delete_program(p.alias);}});}
}


#[cfg(all(target_os="windows",feature="room-dev"))]
mod mirror598 {
 use super::*;use sha2::{Digest,Sha256};use std::cell::{Cell,RefCell};
 const VS:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
 const FS:&str="dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0";
 const TARGETS:[(usize,i32,i32,u128,&str,usize,&str,&str,&str,usize);4]=[(44,1807845,1835409,0x0000000000000001000043f807800007u128,"abf4f1d95b69976e8261e8b402e0901dd50a3b82f7ef23e2217e5a009ad00e26",403,"2e1ac63ff7669f9e4356f30e85c23411bc5fcc5ecfc8683f40efc11ed1ec407e","3980b65b9709bb3b8ed4c274e5e197ae02e598d734c2fbe87a75456cb9141652","fab9775c8370ca18e75d54e96b9f713360e7653ab7829026acc2bc1ff50051eb",143),
(59,1994079,2094561,0x0000000000000001001003f80780000fu128,"8ebf6e2499a423b4c7fdcdb8a863a7487f96a840c69adc20a90e2f5c1a14f198",403,"2e1ac63ff7669f9e4356f30e85c23411bc5fcc5ecfc8683f40efc11ed1ec407e","62a3c0b4941a29c97a341b4fe4ec57cc40058ec0a89541e14d0c4eb26e9161fb","aaca284fe3184f4efc78dd2b2cd8c29b47c25a1bfb45cb80abcf914c1ba1112c",139),
(70,2550021,2750745,0x0000000000000001000843f80780000fu128,"97c37652d4f2edca9a356c0c13bea72a3f6a2c9df9651642d277b59c53b96bb1",403,"2e1ac63ff7669f9e4356f30e85c23411bc5fcc5ecfc8683f40efc11ed1ec407e","ab7a9c461d953ffebbb4ec4ad40c4b7a765c1081c25337d87c4289332c38e089","a8978c7e4d37a942fd6446b46b6c11b53a862d43090d7b60b18882b5663e7a58",137),
(113,4798404,4903131,0x0000000000000001108243f80780002fu128,"b957f605c7000a2b6aa9dbde325f62fb296c76c356a31fa4b3a6e64be8e40b14",422,"ac20b9949860958a3aff1c49f8d5a7ee6c158655e74851b0d72a2b6423d07e32","6e1bf3cea3ef2ac656ae2629df8468402e69a5df0abae1a309c7693ad9467644","7b9acbec13357e3876dad07d8ff29779e808a0c4642cd2e4c45af5d9c11594b7",119),];
 struct Pair{ctx:usize,stock:glow::Program,alias:glow::Program,i:usize,elements:usize,first:bool,failed:bool}
 thread_local!{static PAIRS:RefCell<Vec<Pair>>=const{RefCell::new(Vec::new())};static WORK:Cell<[u64;8]>=const{Cell::new([0;8])};}
 fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))} fn cx(gl:&glow::Context)->usize{gl as *const _ as usize}
 pub(super) fn capture(stages:&[(u32,String)])->Option<(String,String)>{if !ordinary478_guard::mirror598_capture_requested()||stages.len()!=2||stages[0].0!=glow::VERTEX_SHADER||stages[1].0!=glow::FRAGMENT_SHADER||sha(stages[0].1.as_bytes())!=VS||sha(stages[1].1.as_bytes())!=FS||!vertex_ok351(&stages[0].1){return None;}Some((stages[0].1.clone(),stages[1].1.clone()))}
 pub(super) fn certify(scene:&interior::Scene,vertices:&[interior::Vertex],indices:&[u32],fetch:bool,weld:u8)->bool{
  if !ordinary478_guard::mirror598_capture_requested()||fetch||weld!=0||!scene.exact_static280||scene.opaque!=8346141||vertices.len()!=2460392{return false;}
  let check=||->Option<()>{for &(section,lo,hi,want,_,_,_,want_i,want_v,_) in &TARGETS{let q=scene.sections.get(section)?;if scene.sections[section-1].end!=lo||q.end!=hi||!(q.bath_mirror||q.hall_mirror)||q.panorama||q.stock||q.piece.is_some()||lo%3!=0||hi%3!=0{return None;}let raw=scene.indices.get(lo as usize..hi as usize)?;let gpu=indices.get(lo as usize..hi as usize)?;if raw!=gpu{return None;}
   let mut mask=0u128;let(mut ih,mut vh)=(Sha256::new(),Sha256::new());for &id in raw{let v=scene.vertices.get(id as usize)?;let g=vertices.get(id as usize)?;if !v.iter().all(|x|x.is_finite())||!v.iter().zip(g).all(|(a,b)|a.to_bits()==b.to_bits())||v[11]<0.||v[12]<0.||(v[12]+0.5)as i32!=0{return None;}let k=(v[11]+0.5)as i32;if !(0..128).contains(&k){return None;}mask|=1u128<<k;ih.update(id.to_le_bytes());for x in v{vh.update(x.to_bits().to_le_bytes());}}
   for k in [23,24,25,26,35,36,37,38,39,40,41,64]{mask|=1u128<<k;}if mask!=want||format!("{:x}",ih.finalize())!=want_i||format!("{:x}",vh.finalize())!=want_v{return None;}}Some(())};let ok=check().is_some();eprintln!("MIRROR598 PHYSICAL_CERT exact_four={ok} actual_upload_arrays=true");ok
 }
 pub(super) unsafe fn install(gl:&glow::Context,stock:glow::Program,source:Option<(String,String)>){let Some((v,f))=source else{return;};if !ordinary478_guard::mirror598_prevalidated()||!gl.get_program_link_status(stock){return;}
  let result=(||->Option<Vec<Pair>>{let mut pairs=Vec::new();for(i,&(section,_,_,mask,fs,n,schema,_,_,removed))in TARGETS.iter().enumerate(){let candidate=(||->Option<Pair>{let mut af=mirror_source364(&f)?;if af.matches("flat in int assembly;").count()!=1{return None;}af=af.replacen("flat in int assembly;","const int assembly=0;",1);let before=af.len();af=compact349(af,Some(mask),false);if before.checked_sub(af.len())!=Some(removed)||sha(af.as_bytes())!=fs{return None;}
   let(key,bin)=ordinary478_guard::mirror598_cache_pin(i)?;let k=cache_key358(gl,&v,&af)?;if program_cache335::digest391(&k)!=key{return None;}let alias=program_cache335::load_pinned541(gl,&k,bin)?;
   if coverage467::family_schema(gl,stock,alias).ok()!=Some((n,schema.to_owned()))||coverage467::register_family(gl,stock,alias,n,schema).is_err(){gl.delete_program(alias);return None;}
   eprintln!("MIRROR598 CACHE_RELOAD section={section} key={key} binary={bin} elements={n} schema={schema} no_cold_link=true");Some(Pair{ctx:cx(gl),stock,alias,i,elements:n,first:true,failed:false})})();
   if let Some(p)=candidate{pairs.push(p);}else{for p in pairs{coverage467::unregister_family_alias(gl,p.stock,p.alias);gl.delete_program(p.alias);}return None;}}Some(pairs)})();
  if let Some(p)=result{PAIRS.with(|x|x.borrow_mut().extend(p));}else{eprintln!("MIRROR598 CACHE_REJECT original_stock=true no_cold_link=true");}
 }
 pub(super) fn ready(gl:&glow::Context,stock:glow::Program)->bool{PAIRS.with(|x|{let x=x.borrow();let p=x.iter().filter(|p|p.ctx==cx(gl)&&p.stock==stock).collect::<Vec<_>>();p.len()==4&&p.iter().all(|p|!p.failed&&coverage467::ready_family(gl,stock,p.alias))})}
 pub(super) fn synced(gl:&glow::Context,stock:glow::Program)->bool{ready(gl,stock)&&PAIRS.with(|x|x.borrow().iter().filter(|p|p.ctx==cx(gl)&&p.stock==stock).all(|p|!p.first))}
 pub(super) fn begin(){WORK.with(|x|x.set([0;8]));}pub(super) fn work()->[u64;8]{WORK.with(|x|x.get())}
 pub(super) unsafe fn issue(gl:&glow::Context,stock:glow::Program,section:usize,lo:i32,hi:i32,warm:bool)->bool{if !ready(gl,stock)||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock){return false;}let Some(i)=TARGETS.iter().position(|&(s,a,b,_,_,_,_,_,_,_)|(s,a,b)==(section,lo,hi))else{return false;};PAIRS.with(|x|{let mut x=x.borrow_mut();let Some(p)=x.iter_mut().find(|p|p.ctx==cx(gl)&&p.stock==stock&&p.i==i)else{return false;};if p.first&&!warm{return false;}let Ok(n)=coverage467::flush_family(gl,stock,p.alias,warm)else{p.failed=true;eprintln!("MIRROR598 SYNC_REJECT section={section} stock_fallback=true");return false;};if p.first{if n!=p.elements{p.failed=true;return false;}p.first=false;eprintln!("MIRROR598 FIRST_SYNC section={section} elements={n} preack_only=true");}gl.use_program(Some(p.alias));gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);gl.use_program(Some(stock));WORK.with(|x|{let mut a=x.get();a[2*i]+=1;a[2*i+1]+=(hi-lo)as u64;x.set(a);});true})}
 pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){PAIRS.with(|x|{let mut x=x.borrow_mut();let mut i=0;while i<x.len(){if x[i].ctx==cx(gl)&&x[i].stock==stock{let p=x.swap_remove(i);coverage467::unregister_family_alias(gl,p.stock,p.alias);gl.delete_program(p.alias);}else{i+=1;}}});}
}

#[cfg(all(target_os="windows",feature="room-dev"))]
mod mirror558 {
use super::*;use sha2::{Sha256,Digest};use std::cell::Cell;
const VS:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
const BASE:&str="dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0";
const ALIAS:&str="fb11cbd1424883ae8e70d5188bfd5b375d9a1fa51eff3af828e3854e39bb85df";
const PACKETS:[(usize,usize,&str,&str);2]=[
 (187623,277719,"72653b8ac8734ac7dde0dba9113f24ea36101fd413336cf12993b5b5722465ca","30bd7c823ee4708d3d99557041885e4d10fff9483e482ec31692d87e50eb8bbf"),
 (385428,448248,"9714396b2ada312493e2f75cc34e580802b48f39589f8c2a3608edfb71b168c7","5de84ffd883d2735da0300d119cf088dde95ccbb1a13c4f68ef2d2af78824a3b")];
thread_local!{static RAW:Cell<bool>=const{Cell::new(false)};static PHYSICAL:Cell<bool>=const{Cell::new(false)};static STOCK:Cell<Option<(usize,glow::Program)>>=const{Cell::new(None)};static LAST:Cell<[i32;2]>=const{Cell::new([-1;2])};static SEQ:Cell<u64>=const{Cell::new(0)};}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn geometry(scene:&interior::Scene,v:&[interior::Vertex],i:&[u32],len:usize)->bool{
 if !scene.exact_static280||scene.opaque!=8346141||v.len()!=2460392||i.len()!=len||!mirror_pack375_scene(scene){return false;}
 for (lo,hi,eh,vh) in PACKETS{let Some(corners)=i.get(lo..hi)else{return false;};let(mut e,mut h)=(Sha256::new(),Sha256::new());for &id in corners{let Some(z)=v.get(id as usize)else{return false;};e.update(id.to_le_bytes());for x in z{h.update(x.to_bits().to_le_bytes());}}if format!("{:x}",e.finalize())!=eh||format!("{:x}",h.finalize())!=vh{return false;}}true
}
pub(super) fn raw(scene:&interior::Scene,fetch:bool,weld:u8){if !mirror558_allowed(){return;}PHYSICAL.with(|x|x.set(false));let ok=!fetch&&weld==0&&geometry(scene,&scene.vertices,&scene.indices,8655615);RAW.with(|x|x.set(ok));eprintln!("MIRROR558 RAW_CERT exact={ok} before_shader_links=true original_fallback={}",!ok);}
pub(super) fn physical(scene:&interior::Scene,v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{let ok=RAW.with(|x|x.get())&&!fetch&&weld==0&&geometry(scene,v,i,9710217);PHYSICAL.with(|x|x.set(ok));eprintln!("MIRROR558 PHYSICAL_CERT exact={ok} actual_upload_arrays=true original_fallback={}",!ok);ok}
pub(super) fn capture(stages:&[(u32,String)])->bool{mirror558_allowed()&&stages.len()==2&&stages[0].0==glow::VERTEX_SHADER&&stages[1].0==glow::FRAGMENT_SHADER&&sha(stages[0].1.as_bytes())==VS&&sha(stages[1].1.as_bytes())==BASE}
pub(super) unsafe fn stock_link(gl:&glow::Context,stock:glow::Program,cached:bool){if !mirror558_allowed(){return;}let ok=gl.get_program_link_status(stock)&&(cached||mirror_pack375_stage_cert(gl,stock,VS,BASE));STOCK.with(|x|x.set(ok.then_some((gl as *const _ as usize,stock))));eprintln!("MIRROR558 STOCK_LINK exact={ok} source_key_cache={cached} original_fallback={}",!ok);}
unsafe fn schema(gl:&glow::Context,p:glow::Program)->Option<(usize,String)>{let mut rows=Vec::new();for i in 0..gl.get_active_uniforms(p){let u=gl.get_active_uniform(p,i)?;rows.push((u.name,u.utype,u.size));}rows.sort();let mut h=Sha256::new();for(n,t,s) in &rows{h.update((n.len() as u64).to_le_bytes());h.update(n.as_bytes());h.update(t.to_le_bytes());h.update(s.to_le_bytes());}Some((rows.len(),format!("{:x}",h.finalize())))}
pub(super) unsafe fn install(gl:&glow::Context,stock:glow::Program,vert:&str,frag:&str)->Option<glow::Program>{
 let result=(||->Option<glow::Program>{
 if !RAW.with(|x|x.get())||STOCK.with(|x|x.get())!=Some((gl as *const _ as usize,stock)){return None;}
 if !matches!(gl.get_parameter_string(glow::RENDERER).as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||gl.get_parameter_string(glow::VENDOR)!="NVIDIA Corporation"||gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK)!=1||gl.get_parameter_i32(glow::CONTEXT_FLAGS)!=0{return None;}
 let _=ordinary478_guard::mirror581_validate_startup();
 let _=ordinary478_guard::mirror589_validate_startup();
 let (source,want)=mirror_pack375_source(frag,vert,2)?;if want!=ALIAS{return None;}
 let stages=Pipeline::assemble354(gl,vert,&source).ok()?;if stages.len()!=2||stages[0].0!=glow::VERTEX_SHADER||stages[1].0!=glow::FRAGMENT_SHADER||sha(stages[0].1.as_bytes())!=VS||sha(stages[1].1.as_bytes())!=ALIAS{return None;}
 let (expected_key,expected_sha,expected_elements,expected_schema)=ordinary478_guard::mirror558_cache_pin()?;
 let key=cache_key358(gl,&stages[0].1,&stages[1].1)?;if program_cache335::digest391(&key)!=expected_key{return None;}
 let alias=program_cache335::load_pinned541(gl,&key,expected_sha)?;
 if !gl.get_program_link_status(alias)||schema(gl,alias).is_none_or(|(n,h)|n!=expected_elements||h!=expected_schema){gl.delete_program(alias);return None;}
 eprintln!("MIRROR558 LINK stock={stock:?} alias={alias:?} vs={VS} fs={ALIAS} native_pinned_cache=true schema_exact=true separate_roster=true no_cold_link=true");Some(alias)
 })();if result.is_none(){eprintln!("MIRROR558 LINK_REJECT original_stock_reflection=true no_cold_link=true");}result
}
pub(super) fn warm_status(gl:&glow::Context,p:&Pipeline){if mirror558_allowed(){let ready=PHYSICAL.with(|x|x.get())&&p.mesh.as_ref().is_some_and(|m|m.mirror_pack375)&&p.mirror364.is_some_and(|q|unsafe{gl.get_program_link_status(q)});eprintln!("MIRROR558 WARM_STATUS alias_ready={ready} original_stock_reflection={} separate_roster=true actual_paid_pending=true",!ready);}}
pub(super) fn paid(rows:[i32;2]){if !mirror558_allowed(){return;}let seq=SEQ.with(|x|{let n=x.get()+1;x.set(n);n});let changed=LAST.with(|x|{let c=x.get()!=rows;x.set(rows);c});if changed||seq%120==0{eprintln!("MIRROR558 PAID frame={seq} door_indices={} shell_indices={} original_draw_order=true separate_roster=true",rows[0],rows[1]);}}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod family559 {
use super::*;use sha2::{Digest,Sha256};
unsafe fn schema(gl:&glow::Context,p:glow::Program)->Option<(usize,String)>{let mut rows=Vec::new();for i in 0..gl.get_active_uniforms(p){let u=gl.get_active_uniform(p,i)?;rows.push((u.name,u.utype,u.size));}rows.sort();let mut h=Sha256::new();for(n,t,s) in &rows{h.update((n.len() as u64).to_le_bytes());h.update(n.as_bytes());h.update(t.to_le_bytes());h.update(s.to_le_bytes());}Some((rows.len(),format!("{:x}",h.finalize())))}
pub(super) unsafe fn load(gl:&glow::Context,key:&program_cache335::Key,name:&str)->Result<glow::Program,String>{
 if gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK)!=1||gl.get_parameter_i32(glow::CONTEXT_FLAGS)!=0{return Err("559 exact native context mismatch; no cold link".into());}
 let (want,sha,n,schema_sha)=ordinary478_guard::family559_cache_pin(name).ok_or("559 exact private native seed receipt absent; no cold link")?;
 if program_cache335::digest391(key)!=want{return Err("559 source-key mismatch; no cold link".into());}
 let p=program_cache335::load_pinned541(gl,key,sha).ok_or("559 pinned binary absent or invalid; no cold link")?;
 if !gl.get_program_link_status(p)||schema(gl,p).is_none_or(|(count,h)|count!=n||h!=schema_sha){gl.delete_program(p);return Err("559 pinned native cache typed schema mismatch; no cold link".into());}
 eprintln!("FAMILY559 NATIVE_CACHE family={name} exact_key=true exact_sha=true typed_schema=true no_cold_link=true");Ok(p)
}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod depthcache561 {
use super::*;use sha2::{Digest,Sha256};use std::cell::{Cell,RefCell};
use ordinary478_guard::{Depth561Pin,DEPTH561_PINS};
struct Source{pin:Depth561Pin,stock:glow::Program,vs:String,depth:String}
#[derive(Clone,Copy)]pub(super) struct Pair{pub key:(i32,i32),pub stock:glow::Program,pub depth:glow::Program,pub elements:usize}
thread_local!{static SOURCES:RefCell<Vec<Source>>=RefCell::new(Vec::new());static ATTEST:RefCell<Vec<((i32,i32),glow::Program)>>=RefCell::new(Vec::new());static PAIRS:RefCell<Vec<Pair>>=RefCell::new(Vec::new());static CONTEXT:Cell<usize>=const{Cell::new(0)};static FAILED:Cell<bool>=const{Cell::new(false)};}
fn hash(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn pin(route:(i32,i32))->Option<Depth561Pin>{DEPTH561_PINS.iter().find(|p|p.route==route).copied()}
unsafe fn schema(gl:&glow::Context,p:glow::Program)->Option<(usize,String)>{let mut rows=Vec::new();for i in 0..gl.get_active_uniforms(p){let u=gl.get_active_uniform(p,i)?;rows.push((u.name,u.utype,u.size));}rows.sort();let mut h=Sha256::new();for(n,t,s) in &rows{h.update((n.len() as u64).to_le_bytes());h.update(n.as_bytes());h.update(t.to_le_bytes());h.update(s.to_le_bytes());}Some((rows.len(),format!("{:x}",h.finalize())))}
fn ctx(gl:&glow::Context)->usize{gl as *const _ as usize}
fn requested()->bool{ordinary478_guard::depth561_seed_admitted()&&!FAILED.with(|x|x.get())}
unsafe fn clear(gl:&glow::Context){if CONTEXT.with(|x|x.get())==ctx(gl){PAIRS.with(|x|for p in x.borrow_mut().drain(..){coverage467::unregister_family_alias(gl,p.stock,p.depth);gl.delete_program(p.depth);});}SOURCES.with(|x|x.borrow_mut().clear());ATTEST.with(|x|x.borrow_mut().clear());CONTEXT.with(|x|x.set(0));}
unsafe fn reject(gl:&glow::Context,why:&str){clear(gl);FAILED.with(|x|x.set(true));eprintln!("DEPTH561 SEED_REJECT reason={why} fallback559=true draw_activation=false no_cold_link=true");}
pub(super) unsafe fn load_stock_or_559(gl:&glow::Context,route:(i32,i32),key:&program_cache335::Key)->Option<glow::Program>{
 if requested(){if let Some(p)=pin(route){let previous=CONTEXT.with(|x|x.get());if previous!=0&&previous!=ctx(gl){reject(gl,"stock context changed");}else if program_cache335::digest391(key)==p.stock_key{if let Some(stock)=program_cache335::load_pinned541(gl,key,p.stock_sha){CONTEXT.with(|x|x.set(ctx(gl)));ATTEST.with(|x|x.borrow_mut().push((route,stock)));return Some(stock);}else{reject(gl,"stock pinned binary miss");}}else{reject(gl,"stock source-key mismatch");}}}
 program_cache335::load(gl,key)
}
unsafe fn install_all(gl:&glow::Context,sources:Vec<Source>)->Result<Vec<Pair>,String>{
 if sources.len()!=4||sources.iter().any(|s|sources.iter().filter(|x|x.pin.route==s.pin.route).count()!=1){return Err("exact source roster absent".into());}
 let mut pairs:Vec<Pair>=Vec::new();let result=(||->Result<(),String>{
 for s in sources{
  let key=cache_key358(gl,&s.vs,&s.depth).ok_or("exact depth private source key unavailable")?;if program_cache335::digest391(&key)!=s.pin.key{return Err("exact depth source key changed".into());}
  let depth=program_cache335::load_pinned541(gl,&key,s.pin.sha).ok_or("exact pinned depth cache unavailable")?;
  if !gl.get_program_link_status(depth)||schema(gl,depth).is_none_or(|(n,h)|n!=s.pin.n||h!=s.pin.schema){gl.delete_program(depth);return Err("depth native schema mismatch".into());}
  match coverage467::family_schema(gl,s.stock,depth){Ok((n,h)) if n==s.pin.family_n&&h==s.pin.family_schema=>{},_=>{gl.delete_program(depth);return Err("stock/depth typed canonical schema mismatch".into());}}
  pairs.push(Pair{key:s.pin.route,stock:s.stock,depth,elements:s.pin.family_n});
 }
 // All four binary reloads and typed schema inspections succeeded before any registration.
 for p in &pairs{let want=pin(p.key).ok_or("depth route changed")?;coverage467::register_family(gl,p.stock,p.depth,want.family_n,want.family_schema)?;}
 Ok(())
 })();
 if let Err(e)=result{for p in pairs{coverage467::unregister_family_alias(gl,p.stock,p.depth);gl.delete_program(p.depth);}return Err(e);}Ok(pairs)
}
pub(super) unsafe fn observe(gl:&glow::Context,route:(i32,i32),stock:glow::Program,stages:&[(u32,String)],cached:bool){
 if !requested(){return;}let Some(p)=pin(route)else{return;};
 let result=(||->Result<(),String>{
 if !cached||CONTEXT.with(|x|x.get())!=ctx(gl)||!ATTEST.with(|x|x.borrow().iter().filter(|&&q|q==(route,stock)).count()==1)||!gl.get_program_link_status(stock){return Err("actual pinned stock handle not attested".into());}
 if !matches!(gl.get_parameter_string(glow::RENDERER).as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||gl.get_parameter_string(glow::VENDOR)!="NVIDIA Corporation"||gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK)!=1||gl.get_parameter_i32(glow::CONTEXT_FLAGS)!=0{return Err("actual context/driver mismatch".into());}
 if stages.len()!=2||stages[0].0!=glow::VERTEX_SHADER||stages[1].0!=glow::FRAGMENT_SHADER||hash(&stages[0].1)!=p.vs||hash(&stages[1].1)!=p.stock_fs{return Err("actual stock final stage mismatch".into());}
 let vs=stages[0].1.clone();let old=&stages[1].1;let depth=coverage466::coverage_source466(old)?;if hash(&depth)!=p.depth_fs||depth==*old||depth.matches("discard").count()!=old.matches("discard").count(){return Err("exact depth final source transform mismatch".into());}
 if PAIRS.with(|x|!x.borrow().is_empty()){return Err("second stock roster; no late relink".into());}
 let count=SOURCES.with(|x|->Result<usize,String>{let mut x=x.borrow_mut();if x.iter().any(|s|s.pin.route==route){return Err("duplicate depth route source".into());}x.push(Source{pin:p,stock,vs,depth});Ok(x.len())})?;
 if count==4{let sources=SOURCES.with(|x|std::mem::take(&mut *x.borrow_mut()));let pairs=install_all(gl,sources)?;PAIRS.with(|x|*x.borrow_mut()=pairs);eprintln!("DEPTH561 SEED_LOADED four=true exact_stock_cache=true exact_native_depth_cache=true typed_schema=true transactional=true draw_activation=false no_cold_link=true");}
 Ok(())
 })();if let Err(e)=result{reject(gl,&e);}
}
pub(super) fn ready(gl:&glow::Context)->bool{requested()&&CONTEXT.with(|x|x.get())==ctx(gl)&&PAIRS.with(|x|{let x=x.borrow();x.len()==4&&x.iter().all(|p|coverage467::ready_family(gl,p.stock,p.depth))})}
pub(super) fn warm_status(gl:&glow::Context){if ordinary478_guard::depth561_seed_admitted(){eprintln!("DEPTH561 WARM_STATUS four_loaded={} typed_ready={} draw_activation=false",PAIRS.with(|x|x.borrow().len()==4),ready(gl));}}
// Ordinary execution uses the already-loaded exact four pairs, independently admitted.
pub(super) fn pair_for(gl:&glow::Context,key:(i32,i32),stock:glow::Program)->Option<Pair>{if !requested()||CONTEXT.with(|x|x.get())!=ctx(gl){return None;}PAIRS.with(|x|x.borrow().iter().find(|p|p.key==key&&p.stock==stock&&coverage467::ready_family(gl,p.stock,p.depth)).copied())}
// No draw entrypoint is provided by this seed-only module.
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){if CONTEXT.with(|x|x.get())==ctx(gl)&&(ATTEST.with(|x|x.borrow().iter().any(|q|q.1==stock))||PAIRS.with(|x|x.borrow().iter().any(|q|q.stock==stock))){reject(gl,"stock retired; no late reload");}}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod direct563 {
use super::*;use std::cell::{Cell,RefCell};
const KEYS:[(i32,i32);5]=[(0,-1),(75,-1),(75,48),(9999,-1),(-1,-1)];
const EXCLUDED:&[(i32,i32)]=&[(1958061,1985013),(1994079,2010033),(2630265,2638149),(2689245,2750745),(3626085,3630705),(6068004,6080514),(2750745,3077280),(7767783,7944387)];
#[derive(Clone,Copy,PartialEq,Eq,Debug)]struct Issue{lo:i32,hi:i32,key:(i32,i32),stock:glow::Program}
#[derive(Default,Clone,Copy)]struct Stats{frames:u64,depth:u64,color:u64,indices:u64,color_indices:u64,eligible:u64,eligible_indices:u64,excluded:u64,excluded_indices:u64,planned:u64,planned_indices:u64,by_key:[u64;5],by_indices:[u64;5]}
thread_local!{
 static FRAME:Cell<Option<u64>>=const{Cell::new(None)};static FATAL:Cell<bool>=const{Cell::new(false)};
 static TUB583:Cell<bool>=const{Cell::new(false)};static TUB583_WARM:Cell<bool>=const{Cell::new(false)};static ENTRY590:Cell<u8>=const{Cell::new(0)};static ENTRY592_SUBSET:Cell<bool>=const{Cell::new(false)};static BROAD593:Cell<bool>=const{Cell::new(false)};
 static BROAD593_LEGACY:Cell<Option<(u8,bool)>>=const{Cell::new(None)};static BROAD593_FALLBACK:Cell<u8>=const{Cell::new(0)};static BROAD593_MASK:Cell<u64>=const{Cell::new(0)};static BROAD595_WALL:Cell<bool>=const{Cell::new(false)};
 static WARM567:Cell<Option<usize>>=const{Cell::new(None)};static COMMIT567:Cell<bool>=const{Cell::new(false)};
 static PHASE:Cell<u8>=const{Cell::new(0)};static FAULT:Cell<bool>=const{Cell::new(false)};
 static FIRST:Cell<[bool;4]>=const{Cell::new([true;4])};
 static PLAN:RefCell<Vec<Issue>>=RefCell::new(Vec::new());static LEDGER:RefCell<Vec<Issue>>=RefCell::new(Vec::new());static CURSOR:Cell<usize>=const{Cell::new(0)};
 static STATS:Cell<Stats>=Cell::new(Stats::default());static GEOM:Cell<Option<(usize,u32,u32)>>=const{Cell::new(None)};
 static SEQ:Cell<u64>=const{Cell::new(0)};static LAST:Cell<Option<(u64,u64,u64,&'static str)>>=const{Cell::new(None)};
}
pub(super) fn set_frame(v:Option<u64>){FRAME.with(|x|x.set(v));}
// Ordered whole stock issue keys; same union used in native593, not a camera whitelist.
const BROAD593_RANGES:[((i32,i32),i32,i32);15]=[
 ((-1,-1),27384,289908),((-1,-1),385428,397836),((-1,-1),1807845,1835409),((-1,-1),2123823,2340627),((-1,-1),3193803,3318543),((-1,-1),3720147,4268499),
 ((-1,-1),4798404,4811016),((-1,-1),8155611,8331231),((-1,-1),385428,448248),((-1,-1),4521837,4743411),((-1,-1),4798404,4903131),
 ((-1,-1),187623,289908),((0,-1),27384,125217),((0,-1),385428,397836),((0,-1),4693629,4743411)];
fn broad_idx593(key:(i32,i32),lo:i32,hi:i32)->Option<usize>{BROAD593_RANGES.iter().position(|&x|x==(key,lo,hi))}
fn own593(plan:&[Issue])->bool{
 !plan.is_empty()&&plan.iter().enumerate().all(|(k,i)|broad_idx593(i.key,i.lo,i.hi).is_some()&&!EXCLUDED.iter().any(|&(a,b)|a<i.hi&&i.lo<b)
 &&i.lo>=0&&i.hi>i.lo&&i.lo%3==0&&i.hi%3==0&&!plan[..k].iter().any(|j|j.lo<i.hi&&i.lo<j.hi))
}
pub(super) fn set_broad593(on:bool,legacy:bool,mode:u8,subset:bool,wall:bool){BROAD595_WALL.with(|x|x.set(wall));
 BROAD593.with(|x|x.set(on));BROAD593_LEGACY.with(|x|x.set(if legacy{Some((mode,subset))}else{None}));BROAD593_FALLBACK.with(|x|x.set(0));BROAD593_MASK.with(|x|x.set(0));
 if on{set_entry590(4,false);}
}
pub(super) fn clear_broad593(){BROAD595_WALL.with(|x|x.set(false));BROAD593.with(|x|x.set(false));BROAD593_LEGACY.with(|x|x.set(None));BROAD593_FALLBACK.with(|x|x.set(0));BROAD593_MASK.with(|x|x.set(0));}
pub(super) fn broad_families_warm593(gl:&glow::Context)->bool{!bath574::first()&&FIRST.with(|x|!x.get()[0])&&bath574::ready(gl)&&depthcache561::ready(gl)}
fn broad_event593(why:u64,n:u64,indices:u64,backup:u64){
 if BROAD593.with(|x|x.get()){super::super::doortrace565::event("bathtrace577-game.tsv","bath593_outcome",[FRAME.with(|x|x.get().unwrap_or(0)),why,n,indices,backup,BROAD593_MASK.with(|x|x.get()),BROAD593_FALLBACK.with(|x|x.get())as u64,0]);}
}
pub(super) fn committed597()->bool{COMMIT567.with(|x|x.get())}
pub(super) fn entry_frame590()->u64{FRAME.with(|x|x.get().unwrap_or(0))}
pub(super) fn set_entry590(mode:u8,subset:bool){ENTRY590.with(|x|x.set(mode));ENTRY592_SUBSET.with(|x|x.set(mode==1&&subset));}
fn entry590()->u8{ENTRY590.with(|x|x.get())}
const ENTRY590_VALID:[(i32,i32);8]=[(27384,289908),(385428,397836),(1807845,1835409),(2123823,2340627),(3193803,3318543),(3720147,4268499),(4798404,4811016),(8155611,8331231)];
const ENTRY590_EMPTY:[(i32,i32);4]=[(27384,289908),(385428,448248),(4521837,4743411),(4798404,4903131)];
const ENTRY592_SUBSET_RANGES:[(i32,i32);7]=[(27384,289908),(385428,397836),(1807845,1835409),(2123823,2340627),(3193803,3318543),(4798404,4811016),(8155611,8331231)];
const ENTRY592_TRANSITION:[(i32,i32);4]=[(27384,289908),(385428,397836),(1807845,1835409),(4798404,4811016)];
fn entry590_ranges()->&'static [(i32,i32)]{match entry590(){1=>&ENTRY590_VALID,2=>&ENTRY590_EMPTY,_=>&ENTRY592_TRANSITION}}
fn entry_expected592()->&'static [(i32,i32)]{if ENTRY592_SUBSET.with(|x|x.get()){&ENTRY592_SUBSET_RANGES}else{entry590_ranges()}}

pub(super) fn entry_commit590()->bool{entry590()!=0&&COMMIT567.with(|x|x.get())&&!bath574::first()&&STATS.with(|x|{
 let s=x.get();let (n,c)=match entry590(){1=>(8,1380624),2=>(4,651645),_ =>(4,315108)};s.depth==n&&s.color==n&&s.indices==c&&s.color_indices==c&&s.by_key[4]==n&&s.by_indices[4]==c
})}
pub(super) fn set_tub583(v:bool,warm:bool){TUB583.with(|x|x.set(v));TUB583_WARM.with(|x|x.set(v&&warm));}fn tub583()->bool{TUB583.with(|x|x.get())}fn tub583_warming()->bool{TUB583_WARM.with(|x|x.get())}
pub(super) fn bath_commit583()->bool{COMMIT567.with(|x|x.get())&&!bath574::first()&&FIRST.with(|x|!x.get()[0])&&STATS.with(|x|{let s=x.get();
 s.depth==4&&s.color==4&&s.indices==262308&&s.color_indices==262308&&s.by_key[0]==3&&s.by_indices[0]==160023&&s.by_key[4]==1&&s.by_indices[4]==102285
})}
pub(super) fn set_warm567(v:Option<usize>){WARM567.with(|x|x.set(v));}
pub(super) fn warm567()->Option<usize>{WARM567.with(|x|x.get())}
pub(super) fn reset_warm567(){FIRST.with(|x|x.set([true;4]));COMMIT567.with(|x|x.set(false));}
pub(super) fn warm_commit567()->bool{
 COMMIT567.with(|x|x.get())&&FIRST.with(|x|x.get()==[false;4])&&STATS.with(|x|{let s=x.get();
 s.depth>0&&s.depth==s.planned&&s.color==s.planned&&s.indices==s.planned_indices&&s.color_indices==s.planned_indices
 &&s.by_key[..4].iter().all(|&n|n>0)&&s.by_key[1]==3&&s.by_key[2]==3&&s.by_indices[1]==257112&&s.by_indices[2]==291240
 })
}
pub(super) fn bath_commit574()->bool{COMMIT567.with(|x|x.get())&&!bath574::first()&&STATS.with(|x|{let s=x.get();s.depth==5&&s.color==5&&s.indices==490728&&s.color_indices==490728&&s.by_key[4]==5})} pub(super) fn admitted()->bool{FRAME.with(|x|x.get().is_some())&&ordinary478_guard::direct563_allowed()&&!uniform_depth367_sample::direct563::disabled()}
pub(super) fn fatal(why:&str){uniform_depth367_sample::direct563::disable();PHASE.with(|x|x.set(0));FATAL.with(|x|x.set(true));corridor553::reset_speculative();bath555::reset_speculative();kitchen556::reset_speculative();eprintln!("DIRECT563 FATAL {why} no_present_required=true");}
pub(super) fn take_fatal()->bool{FATAL.with(|x|x.replace(false))}
fn change(f:impl FnOnce(&mut Stats)){STATS.with(|x|{let mut s=x.get();f(&mut s);x.set(s);});}
fn failed()->bool{FAULT.with(|x|x.get())}fn fail(){FAULT.with(|x|x.set(true));}
pub(super) fn defer_geometry(phase:usize,draws:u32,indices:u32)->bool{match PHASE.with(|x|x.get()){1|4=>true,2=>{GEOM.with(|x|x.set(Some((phase,draws,indices))));true},_=>false}}
pub(super) unsafe fn issue(gl:&glow::Context,lo:i32,hi:i32,key:(i32,i32),count:i32,stock:glow::Program,write:bool)->bool{
 let phase=PHASE.with(|x|x.get());if phase==0{return false;}if failed()&&matches!(phase,1|2|4){return true;}let n=KEYS.iter().position(|x|*x==key);
 let selected=if entry590()==4{broad_idx593(key,lo,hi).is_some()}else if entry590()!=0{key==(-1,-1)&&entry590_ranges().contains(&(lo,hi))}else if tub583(){matches!((key,lo,hi),((-1,-1),187623,289908)|((0,-1),27384,125217)|((0,-1),385428,397836)|((0,-1),4693629,4743411))}
 else if bath574::mode(){key==(-1,-1)&&matches!((lo,hi),(385428,397836)|(4798404,4811016)|(27384,289908)|(8155611,8331231)|(1807845,1835409))}else{key!=(-1,-1)};let eligible=selected&&write&&count==1&&lo>=0&&hi>lo&&lo%3==0&&hi%3==0&&n.is_some();
 if !eligible{return matches!(phase,1|4);}if EXCLUDED.iter().any(|&(a,b)|a<hi&&lo<b){if !matches!(phase,1|4){let len=(hi-lo)as u64;change(|s|{s.excluded+=1;s.excluded_indices+=len;});}return matches!(phase,1|4);}
 let n=n.unwrap();let issue=Issue{lo,hi,key,stock};let len=(hi-lo)as u64;
 if phase==4{
  let ready=if key==(-1,-1){bath574::pair_for(gl,stock).is_some()}else{depthcache561::pair_for(gl,key,stock).is_some()};
  if !ready{fail();return true;}PLAN.with(|x|x.borrow_mut().push(issue));return true;
 }
 if phase==3{change(|s|{s.eligible+=1;s.eligible_indices+=len;s.by_key[n]+=1;s.by_indices[n]+=len;});return false;}
 if phase==1{
  let k=LEDGER.with(|x|x.borrow().len());if PLAN.with(|x|x.borrow().get(k).copied())!=Some(issue){fail();return true;}
  let done=(||->Result<(),String>{let p=if key==(-1,-1){bath574::pair_for(gl,stock)}else{depthcache561::pair_for(gl,key,stock)}.ok_or("563 cached actual stock/depth pair")?;
   let first=if n==4{bath574::first()}else{FIRST.with(|x|x.get()[n])};let writes=coverage467::flush_family(gl,stock,p.depth,first)?;
   if first{if writes!=p.elements{return Err("563 first typed sync mismatch".into());}if n==4{bath574::synced();}else{FIRST.with(|x|{let mut v=x.get();v[n]=false;x.set(v);});}super::super::doortrace565::event("doortrace565-game.tsv","direct_first_sync",[key.0 as u32 as u64,key.1 as u32 as u64,writes as u64,FRAME.with(|x|x.get().unwrap_or(0)),0,0,0,0]);eprintln!("DIRECT563 FIRST_SYNC key={key:?} elements={writes} exact=true");}
   gl.use_program(Some(p.depth));gl.color_mask(false,false,false,false);gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);gl.color_mask(true,true,true,true);gl.use_program(Some(stock));Ok(())
  })();
  if done.is_err(){fail();return true;}
  LEDGER.with(|x|x.borrow_mut().push(issue));change(|s|{s.depth+=1;s.indices+=len;});
  return true;
 }
 if phase!=2{fail();return true;}
 let cursor=CURSOR.with(|x|{let n=x.get();x.set(n+1);n});let observed=issue;
 if LEDGER.with(|x|x.borrow().get(cursor).copied())!=Some(observed){fail();return true;}
 gl.depth_func(glow::EQUAL);gl.depth_mask(false);
 match tile597::color(gl,key,lo,hi,stock){Ok(false)=>gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4),Ok(true)=>(),Err(e)=>{eprintln!("TILE597 COLOR_REJECT {e}");fail();gl.depth_func(glow::LEQUAL);gl.depth_mask(true);return true;}}
 gl.depth_func(glow::LEQUAL);gl.depth_mask(true);
 change(|s|{s.color+=1;s.color_indices+=len;s.eligible+=1;s.eligible_indices+=len;s.by_key[n]+=1;s.by_indices[n]+=len;});

 true
}
pub(super) unsafe fn draw<T:PartialEq>(gl:&glow::Context,base:glow::Program,mut draw:impl FnMut()->T)->Result<T,String>{
 use uniform_depth367_sample::direct563::{self as native,Outcome}; COMMIT567.with(|x|x.set(false));
 STATS.with(|x|x.set(Stats::default()));
 if !native::prepare(gl){
     bath577::actual_outcome(FRAME.with(|x|x.get().unwrap_or(0)),bath574::mode(),7,0,0,0,0,0);
     if tub583(){bath577::actual_tub583(FRAME.with(|x|x.get().unwrap_or(0)),7,0,0,0,0,0,0);}
     broad_event593(7,0,0,0);return Ok(draw());}
 let result=native::run(gl,|mode|{
  if mode==2{
   let mut dry=||{FAULT.with(|x|x.set(false));PLAN.with(|x|x.borrow_mut().clear());PHASE.with(|x|x.set(4));let v={let _trace=super::super::doortrace565::scope("doortrace565-game.tsv","dry_begin","dry_end",[FRAME.with(|x|x.get().unwrap_or(0)),0,0,0,0,0,0,0]);draw()};PHASE.with(|x|x.set(0));v};
   let mut v=dry();
   if entry590()==4&&!failed(){
     let (count,owned,mask)=PLAN.with(|x|{let p=x.borrow();(p.len(),own593(&p),p.iter().filter_map(|i|broad_idx593(i.key,i.lo,i.hi)).fold(0u64,|m,i|m|(1u64<<i)))});
     BROAD593_MASK.with(|x|x.set(mask));
     let combined2014=BROAD595_WALL.with(|x|x.get())&&PLAN.with(|x|{let p=x.borrow();p.len()==2&&p[0].key==(0,-1)&&p[0].lo==27384&&p[0].hi==125217&&p[1].key==(0,-1)&&p[1].lo==385428&&p[1].hi==397836});
     let combined1870=tile597::armed()&&PLAN.with(|x|{let p=x.borrow();p.len()==3&&p.iter().zip([(385428,397836),(1807845,1835409),(4798404,4811016)]).all(|(i,(lo,hi))|i.key==(-1,-1)&&i.lo==lo&&i.hi==hi)});
     let reason=if count==0{1}else if !owned{3}else if count<4&&!combined2014&&!combined1870{2}else{0};
     if reason!=0{
       BROAD593_FALLBACK.with(|x|x.set(reason));
       // Current 593 native 2- and 3-draw routes did not improve. If the independent legacy gate
       // passed, reuse its selector before any native backup or draw, not after stock rendering.
       if reason!=3{if let Some((mode,subset))=BROAD593_LEGACY.with(|x|x.get()){set_entry590(mode,subset);v=dry();}
        else{return Err(if reason==1{"563 broad empty plan"}else{"563 broad low work"}.into());}}
       else{return Err("563 broad ownership reject".into());}
     }
   }

   if failed(){return Err("563 no-write plan fault".into());}
   let (counts,corners)=PLAN.with(|x|{let x=x.borrow();let mut n=[0u64;5];let mut c=[0u64;5];for i in x.iter(){if let Some(k)=KEYS.iter().position(|k|*k==i.key){n[k]+=1;c[k]+=(i.hi-i.lo)as u64;}}(n,c)});
   if if entry590()==4{!PLAN.with(|x|own593(&x.borrow()))}else if entry590()!=0{
      !PLAN.with(|x|{let p=x.borrow();let want=entry_expected592();p.len()==want.len()&&p.iter().zip(want).all(|(i,&(lo,hi))|i.lo==lo&&i.hi==hi&&i.key==(-1,-1))})
    }else if tub583(){
     let full=counts==[3,0,0,0,1]&&corners==[160023,0,0,0,102285];
     let other=(counts==[2,0,0,0,1]&&corners==[110241,0,0,0,102285])
       ||(counts==[3,0,0,0,0]&&corners==[160023,0,0,0,0]);
     !(full||!tub583_warming()&&other)
   }else if bath574::mode(){counts[4]==0}else{counts[1]!=3||counts[2]!=3||corners[1]!=257112||corners[2]!=291240}{return Err("563 unprofitable route".into());}
   change(|s|{s.planned=counts.iter().sum();s.planned_indices=corners.iter().sum();});return Ok(v);
  }
  if mode==0{PHASE.with(|x|x.set(0));FAULT.with(|x|x.set(false));GEOM.with(|x|x.set(None));STATS.with(|x|x.set(Stats::default()));corridor553::reset_speculative();bath555::reset_speculative();kitchen556::reset_speculative();let _trace=super::super::doortrace565::scope("doortrace565-game.tsv","stock_begin","stock_end",[FRAME.with(|x|x.get().unwrap_or(0)),0,0,0,0,0,0,0]);return Ok(draw());}
  FAULT.with(|x|x.set(false));GEOM.with(|x|x.set(None));LEDGER.with(|x|x.borrow_mut().clear());CURSOR.with(|x|x.set(0));
  PHASE.with(|x|x.set(1));let depth={let _trace=super::super::doortrace565::scope("doortrace565-game.tsv","depth_begin","depth_end",[FRAME.with(|x|x.get().unwrap_or(0)),0,0,0,0,0,0,0]);draw()};PHASE.with(|x|x.set(0));
  gl.use_program(Some(base));gl.color_mask(true,true,true,true);gl.depth_mask(true);gl.depth_func(glow::LEQUAL);
  if failed()||PLAN.with(|x|x.borrow().len())!=LEDGER.with(|x|x.borrow().len())||gl.get_error()!=glow::NO_ERROR{return Err("563 planned depth rejected".into());}
  PHASE.with(|x|x.set(2));let color={let _trace=super::super::doortrace565::scope("doortrace565-game.tsv","color_begin","color_end",[FRAME.with(|x|x.get().unwrap_or(0)),0,0,0,0,0,0,0]);draw()};PHASE.with(|x|x.set(0));
  let s=STATS.with(|x|x.get());if failed()||depth!=color||CURSOR.with(|x|x.get())!=LEDGER.with(|x|x.borrow().len())||s.depth!=s.planned||s.color!=s.planned||s.indices!=s.planned_indices||s.color_indices!=s.planned_indices||gl.get_error()!=glow::NO_ERROR{return Err("563 planned color rejected".into());}Ok(color)
 });
 match result{
  Ok((v,Outcome::Committed))=>{COMMIT567.with(|x|x.set(true));if let Some((phase,d,n))=GEOM.with(|x|x.take()){perf::geometry(phase,d,n);}let s=STATS.with(|x|x.get());if bath574::mode(){bath574::paid(s.depth,s.indices);}log(s.depth,s.indices,1,"paid");Ok(v)}
  Ok((v,Outcome::OriginalFallback(why)))=>{log(0,0,0,why);Ok(v)}
  Err(e)=>{broad_event593(257,0,0,0);bath577::actual_outcome(FRAME.with(|x|x.get().unwrap_or(0)),bath574::mode(),257,0,0,0,0,0);if tub583(){bath577::actual_tub583(FRAME.with(|x|x.get().unwrap_or(0)),257,0,0,0,0,0,0);}Err(e)}
 }
}
fn log(n:u64,indices:u64,backup:u64,why:&'static str){
 let s=STATS.with(|x|x.get());
 let paid=why=="paid";
 broad_event593(super::super::doortrace565::outcome(why),n,indices,backup);
  if entry590()!=0{super::super::doortrace565::event("bathtrace577-game.tsv","bath590_outcome",[FRAME.with(|x|x.get().unwrap_or(0)),entry590() as u64,super::super::doortrace565::outcome(why),n,indices,backup,0,0]);}
 if tub583(){
    bath577::actual_tub583(FRAME.with(|x|x.get().unwrap_or(0)),super::super::doortrace565::outcome(why),n,indices,
        if paid{s.by_key[0]}else{0},if paid{s.by_indices[0]}else{0},if paid{s.by_key[4]}else{0},if paid{s.by_indices[4]}else{0});
    if paid{static TUB583_PAID:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);let seq=TUB583_PAID.fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;
        if seq==1||seq%120==0{eprintln!("BATH583 PAID seq={seq} draws={n} indices={indices} special={} generic={}",s.by_key[0],s.by_key[4]);}}
 }
 bath577::actual_outcome(FRAME.with(|x|x.get().unwrap_or(0)),bath574::mode(),super::super::doortrace565::outcome(why),n,indices,backup,if paid{s.by_key[4]}else{0},if paid{s.by_indices[4]}else{0});
 let seq=SEQ.with(|x|{let n=x.get()+1;x.set(n);n});super::super::doortrace565::event("doortrace565-game.tsv","direct_outcome",[FRAME.with(|x|x.get().unwrap_or(0)),seq,n,indices,backup,super::super::doortrace565::outcome(why),0,0]);let row=(n,indices,backup,why);let changed=LAST.with(|x|{let c=x.get()!=Some(row);x.set(Some(row));c});if changed||seq%120==0{eprintln!("DIRECT563 FRAME seq={seq} paid={n} indices={indices} backups={backup} fallback={why} native_default=true original559=true");}}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod tile597{
 use super::*;use std::cell::{Cell,RefCell};use sha2::{Sha256,Digest};
 struct Pair{key:(i32,i32),ctx:usize,stock:glow::Program,color:glow::Program,elements:usize,first:bool}
 thread_local!{static SOURCES:RefCell<Vec<((i32,i32),Vec<(u32,String)>)>>=RefCell::new(Vec::new());static PAIRS:RefCell<Vec<Pair>>=RefCell::new(Vec::new());static ARM:Cell<bool>=const{Cell::new(false)};static WORK:Cell<[u32;5]>=const{Cell::new([0;5])};static ATTEMPT:Cell<Option<usize>>=const{Cell::new(None)};}
 fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
 pub(super) fn arm(on:bool){ARM.with(|x|x.set(on));WORK.with(|x|x.set([0;5]));}
 pub(super) fn armed()->bool{ARM.with(|x|x.get())}pub(super) fn work()->[u32;5]{WORK.with(|x|x.get())}
 pub(super) unsafe fn capture(gl:&glow::Context,vert:&str,frag:&str){
  let result=(||->Option<Vec<((i32,i32),Vec<(u32,String)>)>>{
   let old=family369_tile_source(frag,vert)?;
   if old.matches("flat in int kind;").count()!=1||old.matches("flat in int assembly;").count()!=1||vert.matches("int part=int(bindingIds.y+0.5);").count()!=1{return None;}
   let base=Pipeline::assemble354(gl,vert,frag).ok()?;let family=Pipeline::assemble354(gl,vert,&old).ok()?;
   if hash(base[0].1.as_bytes())!="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95"||hash(base[1].1.as_bytes())!="dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0"||family[0].1!=base[0].1||hash(family[1].1.as_bytes())!="fc954126ec213481fc753f94826b84ddf66de31765aad802634e9c0dabe90ff8"{return None;}
   let v0=vert.replacen("int part=int(bindingIds.y+0.5);","int part=0;",1);let f0=frag.replacen("flat in int assembly;","const int assembly=0;",1);let c0=old.replacen("flat in int assembly;","const int assembly=0;",1);
   let base0=Pipeline::assemble354(gl,&v0,&f0).ok()?;let family0=Pipeline::assemble354(gl,&v0,&c0).ok()?;
   if hash(base0[0].1.as_bytes())!="c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30"||hash(base0[1].1.as_bytes())!="4fb968fda23675d5faa40a558dee1cbc9c65608afb0d71b409b7ce5cc43fc807"||family0[0].1!=base0[0].1||hash(family0[1].1.as_bytes())!="8a11134d895876497ac1bfa529461ced76257dddd2998fc05485dae8c0d7682d"||!family0[1].1.contains("flat in int kind;"){return None;}
   Some(vec![((-1,-1),family),((0,-1),family0)])
  })();
  SOURCES.with(|x|*x.borrow_mut()=result.unwrap_or_default());
 }
 pub(super) fn ready(gl:&glow::Context)->bool{PAIRS.with(|x|{let p=x.borrow();p.len()==2&&p.iter().all(|a|a.ctx==gl as *const _ as usize&&coverage467::ready_family(gl,a.stock,a.color))})}
 pub(super) fn synced(gl:&glow::Context)->bool{ready(gl)&&PAIRS.with(|x|x.borrow().iter().all(|p|!p.first))}
 pub(super) unsafe fn install(gl:&glow::Context,generic:glow::Program,part0:glow::Program){
  let ctx=gl as *const _ as usize;if ATTEMPT.with(|x|x.get()==Some(ctx)){return;}ATTEMPT.with(|x|x.set(Some(ctx)));
  // Existing depth families attest exact actual current stock programs; no source-link fallback.
  if bath574::pair_for(gl,generic).is_none()||depthcache561::pair_for(gl,(0,-1),part0).is_none(){return;}
  let result=(||->Result<(),String>{
   let rows=SOURCES.with(|x|std::mem::take(&mut *x.borrow_mut()));if rows.len()!=2{return Err("597 cache source capture missing".into());}
   for(key,stages)in rows{
    let stock=if key==(-1,-1){generic}else{part0};let (expected_key,sha)=ordinary478_guard::bath597_cache_pin(key).ok_or("597 pinned exported binary proof unavailable")?;
    let k=cache_key358(gl,&stages[0].1,&stages[1].1).ok_or("597 exact ordinary cache key unavailable")?;if program_cache335::digest391(&k)!=expected_key{return Err("597 source key differs".into());}
    let color=program_cache335::load_pinned541(gl,&k,sha).ok_or("597 exact pinned binary unavailable; no cold link")?;
    let expected=if key==(-1,-1){(439,"b7d34d31e41db77fff5e57998c0b59f300bf5f63b8c3bcbce018efd502b028c9")}else{(225,"29b5a223ecdc3626eff1493fc3b8ba3dc09d1ecb949df4e5a60261c573f36ec7")};
    let check=(||->Result<usize,String>{let(n,schema)=coverage467::family_schema(gl,stock,color)?;if(n,schema.as_str())!=expected{return Err("597 cached typed schema differs".into());}coverage467::register_family(gl,stock,color,n,&schema)?;Ok(n)})();
    let n=match check{Ok(n)=>n,Err(e)=>{gl.delete_program(color);return Err(e);}};
    PAIRS.with(|x|x.borrow_mut().push(Pair{key,ctx,stock,color,elements:n,first:true}));eprintln!("TILE597 CACHE_LINK key={key:?} actual_source_key=true typed={n} pinned_reload=true no_cold_link=true");
   }Ok(())
  })();
  if let Err(e)=result{clear(gl);eprintln!("TILE597 CACHE_REJECT {e} stock_fallback=true");}
 }
 fn selected(key:(i32,i32),lo:i32,hi:i32)->bool{matches!((key,lo,hi),((-1,-1),385428,397836)|((-1,-1),385428,448248)|((0,-1),385428,397836))}
 pub(super) unsafe fn color(gl:&glow::Context,key:(i32,i32),lo:i32,hi:i32,stock:glow::Program)->Result<bool,String>{
  if !armed()||!selected(key,lo,hi){return Ok(false);}
  PAIRS.with(|x|->Result<bool,String>{let mut a=x.borrow_mut();let p=a.iter_mut().find(|p|p.key==key&&p.ctx==gl as *const _ as usize&&p.stock==stock).ok_or("597 current stock pair missing")?;
   if !coverage467::ready_family(gl,stock,p.color){return Err("597 actual typed family missing".into());}
   let writes=coverage467::flush_family(gl,stock,p.color,p.first)?;if p.first{if writes!=p.elements{return Err("597 first complete typed sync mismatch".into());}p.first=false;eprintln!("TILE597 FIRST_SYNC key={key:?} elements={writes} exact=true");}
   gl.use_program(Some(p.color));gl.draw_elements(glow::TRIANGLES,12408,glow::UNSIGNED_INT,385428*4);
   gl.use_program(Some(stock));if hi>397836{gl.draw_elements(glow::TRIANGLES,hi-397836,glow::UNSIGNED_INT,397836*4);}
   WORK.with(|x|{let mut w=x.get();w[0]+=1;w[1]+=12408;w[if key==(-1,-1){2}else{3}]+=1;w[4]+=u32::from(hi>397836);x.set(w);});Ok(true)
  })
 }
 unsafe fn clear(gl:&glow::Context){PAIRS.with(|x|{let mut p=x.borrow_mut();for a in p.drain(..){if a.ctx==gl as *const _ as usize{coverage467::unregister_family_alias(gl,a.stock,a.color);gl.delete_program(a.color);}}});}
 pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){if PAIRS.with(|x|x.borrow().iter().any(|p|p.stock==stock&&p.ctx==gl as *const _ as usize)){clear(gl);ATTEMPT.with(|x|x.set(None));}}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod wall595_link{
 use super::*;use std::cell::Cell;
 thread_local!{static PIN:Cell<Option<(usize,glow::Program)>>=const{Cell::new(None)};}
 pub(super) fn observe(gl:&glow::Context,program:glow::Program,exact:bool){PIN.with(|x|x.set(exact.then_some((gl as *const _ as usize,program))));}
 pub(super) fn ready(gl:&glow::Context,program:glow::Program)->bool{PIN.with(|x|x.get()==Some((gl as *const _ as usize,program)))}
 pub(super) fn detach(gl:&glow::Context,program:glow::Program){if ready(gl,program){PIN.with(|x|x.set(None));}}
}
#[cfg(all(target_os="windows",feature="room-dev"))]
mod bath574 {
use super::*;use sha2::{Sha256,Digest};use std::cell::{Cell,RefCell};
const STOCK_KEY:&str="93cd2abb649ed930beae7a492b2cac2cca1839c2a80d37d81f414113abf88426";
const STOCK_SHA:&str="67DADC32575DC6FEDEC94F049D162CD1301F450EB5A1F93118774B58ABD94FB9";
const KEY:&str="af57f33b99d0bbba4fa14ff71e4bd39c223b3a7d2d67f12f4d00493d772c8b39";
const SHA:&str="590F9E32854B4DE85830E9713540F5065A7942336F35A1A16499F0681E3FDA14";
const VS:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
const FS:&str="dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0";
const DEPTH:&str="3ad7432ee8d801a893faf0d29389a03902f0da4d69281c2bad811cf2fc12b833";
const SCHEMA:&str="84fd947811c0a7b9a08099299b216142ffc400e7c1e49b448f43acfafa811b1d";
const FAMILY:&str="a0b7941ebb835055e2f54604fd8ff075f3b3eb7b5298ef175e1bd711eac7b24b";
thread_local!{static PAIR:RefCell<Option<(usize,depthcache561::Pair)>>=const{RefCell::new(None)};static MODE:Cell<bool>=const{Cell::new(false)};static FIRST:Cell<bool>=const{Cell::new(true)};}
fn hash(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
pub(super) fn mode()->bool{MODE.with(|x|x.get())}pub(super) fn set_mode(v:bool){MODE.with(|x|x.set(v));}
thread_local!{static LAST_PAID:Cell<Option<(u64,u64)>>=const{Cell::new(None)};} pub(super) fn paid(n:u64,c:u64){let changed=LAST_PAID.with(|x|{let v=x.get()!=Some((n,c));x.set(Some((n,c)));v});if changed{eprintln!("BATH574 PAID draws={n} indices={c} native_default=true");}} pub(super) fn first()->bool{FIRST.with(|x|x.get())}pub(super) fn synced(){FIRST.with(|x|x.set(false));}
pub(super) fn ready(gl:&glow::Context)->bool{ordinary478_guard::bath574_allowed()&&PAIR.with(|x|x.borrow().as_ref().is_some_and(|(ctx,p)|*ctx==gl as *const _ as usize&&coverage467::ready_family(gl,p.stock,p.depth)))}
pub(super) fn pair_for(gl:&glow::Context,stock:glow::Program)->Option<depthcache561::Pair>{if !ready(gl){return None;}PAIR.with(|x|x.borrow().as_ref().filter(|(_,p)|p.stock==stock).map(|(_,p)|*p))}
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){PAIR.with(|x|{let mut x=x.borrow_mut();if x.as_ref().is_some_and(|(ctx,p)|*ctx==gl as *const _ as usize&&p.stock==stock){let (_,p)=x.take().unwrap();coverage467::unregister_family_alias(gl,p.stock,p.depth);gl.delete_program(p.depth);FIRST.with(|x|x.set(true));}});}
pub(super) unsafe fn stock_or_original(gl:&glow::Context,k:&program_cache335::Key,stages:&[(u32,String)])->Option<glow::Program>{
 if !ordinary478_guard::bath574_allowed()||program_cache335::digest391(k)!=STOCK_KEY||stages.len()!=2||hash(&stages[0].1)!=VS||hash(&stages[1].1)!=FS{return program_cache335::load(gl,k);}
 // Validate the extra receipt while loading pinned shaders, never in a post-ACK camera callback.
 let _=ordinary478_guard::bath580_validate_startup();
 let _=ordinary478_guard::bath583_validate_startup();
 let Some(stock)=program_cache335::load_pinned541(gl,k,STOCK_SHA)else{eprintln!("BATH574 STOCK_REJECT fallback569=true");return program_cache335::load(gl,k);};
 let result=(||->Result<(),String>{
 if PAIR.with(|x|x.borrow().is_some()){return Err("duplicate bath depth context".into());}
 let source=coverage466::coverage_source466(&stages[1].1)?;if hash(&source)!=DEPTH{return Err("exact coverage transform".into());}
 let key=cache_key358(gl,&stages[0].1,&source).ok_or("depth cache key unavailable")?;if program_cache335::digest391(&key)!=KEY{return Err("depth source key mismatch".into());}
 let depth=program_cache335::load_pinned541(gl,&key,SHA).ok_or("pinned depth binary missing")?;
 let proof=(||->Result<(),String>{let mut rows=Vec::new();for i in 0..gl.get_active_uniforms(depth){let u=gl.get_active_uniform(depth,i).ok_or("active uniform missing")?;rows.push((u.name,u.utype,u.size));}rows.sort();let mut h=Sha256::new();for(n,t,s)in &rows{h.update((n.len()as u64).to_le_bytes());h.update(n.as_bytes());h.update(t.to_le_bytes());h.update(s.to_le_bytes());}if rows.len()!=210||format!("{:x}",h.finalize())!=SCHEMA{return Err("native depth schema changed".into());}
 let (n,s)=coverage467::family_schema(gl,stock,depth)?;if n!=445||s!=FAMILY{return Err("typed family changed".into());}coverage467::register_family(gl,stock,depth,n,FAMILY)?;Ok(())})();
 if let Err(e)=proof{gl.delete_program(depth);return Err(e);}
 PAIR.with(|x|*x.borrow_mut()=Some((gl as *const _ as usize,depthcache561::Pair{key:(-1,-1),stock,depth,elements:445})));FIRST.with(|x|x.set(true));
 eprintln!("BATH574 SEED_LOADED exact_stock=true exact_depth=true native_schema=true typed445=true no_cold_link=true");Ok(())
 })();if let Err(e)=result{eprintln!("BATH574 SEED_REJECT {e} fallback569=true");}Some(stock)
}
}
