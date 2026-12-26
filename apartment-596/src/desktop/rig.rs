use super::scene::{Face, Model, Surface};
use super::wardrobe::{self, Cloth, Expression, Role, Tags};
use crate::{Activity, Companion, Reaction, Target};
use base64::Engine;
use eframe::egui::{self, Color32, Pos2};
use glam::{Mat4, Quat, Vec3, Vec4};
use gltf::{animation::util::ReadOutputs, animation::Interpolation, buffer::Source, mesh::Mode};
use std::io::Read;
use std::path::{Component, Path};
use std::sync::Arc;
#[path = "hands.rs"]
mod hands;
#[path = "arm_stance.rs"]
mod arm_stance;
#[path = "skin_normals.rs"]
mod skin_normals;
use skin_normals::inverse_normal;
#[path = "gpu_skin.rs"]
pub(super) mod gpu_skin;
#[path = "leg.rs"]
mod leg;
#[path = "walk_cycle.rs"]
mod gait;
#[path = "seat_motion.rs"]
mod seat_motion;
#[cfg(feature="desktop")]
#[path = "interaction_pose.rs"]
mod interaction_pose;
#[path = "grab.rs"]
pub(super) mod grab;
#[path = "touch_pose.rs"]
mod touch_pose;
#[path = "act.rs"]
pub(super) mod act;
#[path = "task_anim.rs"]
pub(super) mod task_anim;
#[path = "back_turn.rs"]
pub(super) mod back_turn;
#[path = "notebook.rs"]
pub(super) mod notebook;
#[path = "correctives.rs"]
mod correctives;
#[path = "intro.rs"]
pub(super) mod intro;
#[path = "garment_fit.rs"]
mod garment_fit;
#[cfg(all(not(test),feature="room-dev"))]
pub(in crate::ui) fn approve_garment495(mode:u8){garment_fit::approve495(mode);}
#[cfg(all(not(test),feature="room-dev"))]
pub(in crate::ui) fn approve_nearest496(mode:u8){garment_fit::memo496::approve(mode);}
#[cfg(feature="desktop")]
pub(super) use garment_fit::closest_point_on_triangle;

const LIMIT: usize = 128 * 1024 * 1024;
const LIMIT_FACES: usize = 250_000;

pub(super) fn read(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    f.take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err(format!("Файл больше установленного лимита ({max} байт)"));
    }
    Ok(bytes)
}

#[derive(Clone, Copy)]
struct Trs {
    t: Vec3,
    r: Quat,
    s: Vec3,
}
impl Trs {
    fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.s, self.r, self.t)
    }
}

struct Skin {
    joints: Vec<usize>,
    inverse: Vec<Mat4>,
}

type Influence = ([u16; 4], [f32; 4]);

// Immutable across frames and shared with the normal worker.
#[derive(Clone)]
struct Weights(Arc<[Influence]>);

impl std::ops::Deref for Weights {
    type Target = [Influence];
    fn deref(&self) -> &[Influence] { &self.0 }
}

impl<'a> IntoIterator for &'a Weights {
    type Item = &'a Influence;
    type IntoIter = std::slice::Iter<'a, Influence>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

struct Primitive {
    grip_passthrough: bool,
    lighting: Arc<[super::material::Sample]>,
    normals: Arc<[Vec3]>,
    normal_morphs: Vec<Arc<[Vec3]>>,
    normal_group: usize,
    gloss_mask: Option<usize>,
    gloss_atlas: Arc<[Option<Surface>]>,
    atlas: Vec<Option<Surface>>,
    vertex_group: usize,
    tags: Tags,
    skin_material_rank: u8,
    cloth: Cloth,
    skirt_faces: Vec<bool>,
    // Only the skirt panel of an automatically bound VRM, in neutral pelvis axes.
    seat_panel: Vec<(usize, Vec3)>,
    nylon: Option<super::nylon::Mesh>,
    leg_bound: bool,
    node: usize,
    skin: Option<usize>,
    positions: Arc<[Vec3]>,
    indices: Vec<u32>,
    influences: Weights,
    extra_influences: Weights,
    color: Color32,
    morphs: Vec<Arc<[Vec3]>>,
    texture: Option<usize>,
    uv: Vec<Pos2>,
}
impl Primitive {
    // Combined meshes share a material across the skirt and other body parts.
    fn mark_skirt_faces(&mut self, paint: &[bool]) {
        self.skirt_faces = self.indices.chunks_exact(3)
            .map(|tri| tri.iter().any(|&i| paint[i as usize]))
            .collect();
    }

    fn joint_weights(&self, vi: usize) -> impl Iterator<Item = (u16, f32)> + '_ {
        std::iter::once(&self.influences[vi])
            .chain(self.extra_influences.get(vi))
            .flat_map(|&(j, w)| j.into_iter().zip(w))
    }

    fn skin_point(&self, i: usize, p: Vec3, palette: &[Mat4]) -> Vec3 {
        let (j, w) = self.influences[i];
        if self.extra_influences.is_empty() && w[0] == 1. {
            return palette[j[0] as usize].transform_point3(p);
        }
        let mut q = Vec4::ZERO;
        for &(j, w) in std::iter::once(&self.influences[i]).chain(self.extra_influences.get(i)) {
            for k in 0..4 {
                if w[k] > 0. {
                    q += palette[j[k] as usize] * p.extend(1.) * w[k];
                }
            }
        }
        q.truncate()
    }
}
fn triangle_target([a, b, c]: [Option<Target>; 3]) -> Option<Target> {
    if a == b || a == c { a }
    else if b == c { b }
    else { [a, b, c].into_iter().flatten().find(|t| matches!(t, Target::Hem(_))) }
}
enum Values {
    Translation(Vec<Vec3>),
    Rotation(Vec<Quat>),
    Scale(Vec<Vec3>),
    Weights(Vec<f32>),
}
struct Track {
    node: usize,
    times: Vec<f32>,
    values: Values,
    step: bool,
}
pub struct Clip {
    pub name: String,
    duration: f32,
    tracks: Vec<Track>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CarryKind { Shoulder, Cradle }

#[derive(Clone, Copy)]
pub(super) struct KettleGrip {
    // Handle centre and orientation relative to the companion's standing frame.
    pub centre: Vec3,
    pub rotation: Quat,
    pub radius: f32,
    pub spout_from_grip: Vec3,
    pub clearance: f32,
    pub load: f32,
    pub weight: f32,
    pub reach: f32,
}

#[derive(Clone, Copy)]
pub(super) struct BeanbagPose {
    pub time: f32,
    pub drop: f32,
    pub height: f32,
    pub table_edge:f32,
    pub dining:bool,
    // Both endpoints are relative to the moving pelvis, in its facing frame.
    pub aisle: Vec3,
    pub seat: Vec3,
}

#[derive(Clone, Copy)]
pub(super) struct RelaxPose {
    pub time:f32,
    pub bed:bool,
    pub together:bool,
    pub feet_down:bool,
    pub pivot:Vec3,
    pub yaw:f32,
    pub aisle:Vec3,
    pub check:f32,
    pub ground:f32,
    pub blanket:f32,
    pub sit:f32,
    pub swing:f32,
    pub tilt:f32,
    pub roll:f32,
    pub bath:bool,
    pub bath_turn:f32,
    pub transfer:f32,
    pub rim:Vec3,
    pub feet:f32,
}

impl RelaxPose {
    pub fn rotation(self)->Quat {
        Quat::from_rotation_y(self.yaw)*Quat::from_rotation_z(self.roll)*Quat::from_rotation_x(self.tilt)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct RoomMotion {
    pub relax: Option<RelaxPose>,
    pub perch: Option<BeanbagPose>,
    pub chess_reach: Option<(Vec3,f32,f32)>,
    pub carry: Option<(CarryKind,f32)>,
    pub serving: Option<KettleGrip>,
    pub fixture: Option<(Vec3,f32,bool)>,
    pub idle: f32,
    pub preload: f32,
    pub rear: bool,
    pub phase: f32,
    pub travel:Vec3,
    pub stride: f32,
    pub plant: Option<(Vec3,f32)>,
    pub formal: f32,
    pub bend: f32,
    pub weight: f32,
    pub bed: f32,
    pub pivot: Option<(f32,f32)>,
}

impl RoomMotion {
    // Forward ankle offset at heel strike, as a fraction of the full stride.
    pub(super) const HEEL: f32=0.303/1.30;

    // Let the eyes and shoulders lead. The same turn must be subtracted
    // from a planted ankle as the apartment applies to the whole rig.
    pub(super) fn turn_progress(t:f32)->f32 {
        let u=((t-0.09)/0.82).clamp(0.,1.);
        u*u*(3.-2.*u)
    }

    fn prop_weight(self)->f32 {
        self.carry.map_or(0.,|(_,w)|w).max(self.serving.map_or(0.,|g|g.weight))
            .max(self.fixture.map_or(0.,|(_,w,_)|w)).clamp(0.,1.)
    }
}

pub(super) const BONE_ALIASES:&[(&str,&[&str])]=&[
    ("hips", &["hips", "def-spine", "mixamorig:hips", "j_bip_c_hips", "pelvis", "センター", "下半身"]),
    ("spine", &["spine", "def-spine.001", "mixamorig:spine", "j_bip_c_spine", "上半身"]),
    ("chest", &["chest", "def-spine.002", "mixamorig:spine1", "j_bip_c_chest", "上半身2"]),
    ("upperChest", &["upperchest", "def-spine.003", "mixamorig:spine2", "j_bip_c_upperchest"]),
    ("neck", &["neck", "def-spine.004", "mixamorig:neck", "j_bip_c_neck", "首"]),
    ("head", &["head", "def-spine.006", "mixamorig:head", "j_bip_c_head", "頭"]),
    ("leftEye", &["lefteye", "eye.l", "j_adj_l_faceeye", "左目"]),
    ("rightEye", &["righteye", "eye.r", "j_adj_r_faceeye", "右目"]),
    ("leftShoulder", &["leftshoulder", "def-shoulder.l", "mixamorig:leftshoulder", "j_bip_l_shoulder", "左肩"]),
    ("rightShoulder", &["rightshoulder", "def-shoulder.r", "mixamorig:rightshoulder", "j_bip_r_shoulder", "右肩"]),
    ("leftUpperArm", &["leftupperarm", "def-upper_arm.l", "mixamorig:leftarm", "j_bip_l_upperarm", "左腕"]),
    ("rightUpperArm", &["rightupperarm", "def-upper_arm.r", "mixamorig:rightarm", "j_bip_r_upperarm", "右腕"]),
    ("leftLowerArm", &["leftlowerarm", "def-forearm.l", "mixamorig:leftforearm", "j_bip_l_lowerarm", "左ひじ"]),
    ("rightLowerArm", &["rightlowerarm", "def-forearm.r", "mixamorig:rightforearm", "j_bip_r_lowerarm", "右ひじ"]),
    ("leftHand", &["lefthand", "def-hand.l", "mixamorig:lefthand", "j_bip_l_hand", "左手首"]),
    ("rightHand", &["righthand", "def-hand.r", "mixamorig:righthand", "j_bip_r_hand", "右手首"]),
    ("leftUpperLeg", &["leftupperleg", "def-thigh.l", "mixamorig:leftupleg", "j_bip_l_upperleg", "左足"]),
    ("rightUpperLeg", &["rightupperleg", "def-thigh.r", "mixamorig:rightupleg", "j_bip_r_upperleg", "右足"]),
    ("leftLowerLeg", &["leftlowerleg", "def-shin.l", "mixamorig:leftleg", "j_bip_l_lowerleg", "左ひざ"]),
    ("rightLowerLeg", &["rightlowerleg", "def-shin.r", "mixamorig:rightleg", "j_bip_r_lowerleg", "右ひざ"]),
    ("leftFoot", &["leftfoot", "def-foot.l", "mixamorig:leftfoot", "j_bip_l_foot", "左足首"]),
    ("rightFoot", &["rightfoot", "def-foot.r", "mixamorig:rightfoot", "j_bip_r_foot", "右足首"]),
    ("leftToes", &["lefttoes", "def-toe.l", "mixamorig:lefttoebase", "j_bip_l_toebase", "左つま先"]),
    ("rightToes", &["righttoes", "def-toe.r", "mixamorig:righttoebase", "j_bip_r_toebase", "右つま先"]),
];

// Private proof-only resident render path. No paid activation until native
// full-actor RGB/D24 comparison has been performed on actual RTX.
static RESIDENT502_APPROVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
#[cfg(all(not(test),feature="room-dev"))]
pub(in crate::ui) fn approve_resident502(on:bool){RESIDENT502_APPROVED.store(on,std::sync::atomic::Ordering::Release);}
pub(super) fn resident502_enabled()->bool{RESIDENT502_APPROVED.load(std::sync::atomic::Ordering::Acquire)}
static RESIDENT510_APPROVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
#[cfg(all(not(test),feature="room-dev"))]
pub(in crate::ui) fn approve_resident510(on:bool){RESIDENT510_APPROVED.store(on,std::sync::atomic::Ordering::Release);}
pub(super) fn resident510_enabled()->bool{RESIDENT510_APPROVED.load(std::sync::atomic::Ordering::Acquire)}
static RESIDENT_REAR_STANDING_APPROVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(in crate::ui) fn approve_rear_standing(on:bool){RESIDENT_REAR_STANDING_APPROVED.store(on,std::sync::atomic::Ordering::Release);}
fn rear_standing_enabled()->bool{RESIDENT_REAR_STANDING_APPROVED.load(std::sync::atomic::Ordering::Acquire)}
static RESIDENT526_APPROVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(in crate::ui) fn approve_resident526(on:bool){RESIDENT526_APPROVED.store(on,std::sync::atomic::Ordering::Release);}
pub(super) fn resident526_enabled()->bool{RESIDENT526_APPROVED.load(std::sync::atomic::Ordering::Acquire)}
static RESIDENT531_APPROVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(in crate::ui) fn approve_resident531(on:bool){RESIDENT531_APPROVED.store(on,std::sync::atomic::Ordering::Release);}
fn resident531_enabled()->bool{RESIDENT531_APPROVED.load(std::sync::atomic::Ordering::Acquire)}
static GARMENT532_APPROVED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(in crate::ui) fn approve_garment532(on:bool){GARMENT532_APPROVED.store(on,std::sync::atomic::Ordering::Release);}
fn garment532_enabled()->bool{GARMENT532_APPROVED.load(std::sync::atomic::Ordering::Acquire)}
#[cfg(test)]
thread_local!{static CPU532_PAID:std::cell::Cell<[u64;8]>=const{std::cell::Cell::new([0;8])};}
#[cfg(test)]
pub(super) fn cpu532_take()->[u64;8]{CPU532_PAID.with(|v|v.replace([0;8]))}
pub struct Rig {
    pub(super) resident502_near:bool,
    pub(super) resident510_defer:bool,
    pub(super) resident526_ready:bool,
    contact359_route_mode:u8,
    #[cfg(all(not(test),feature="room-dev"))]
    normal_face_emit386:u8,
    #[cfg(any(test,feature="room-dev"))]
    partpack370_mode:u8,
    #[cfg(any(test,feature="room-dev"))]
    partpack370_generation:u64,
    pub(super) fragments:Option<Arc<super::surface_gl::Assets>>,
    pub(super) gpu_skin: Option<gpu_skin::Plan>,
    hit_groups: Vec<std::sync::OnceLock<Box<[Option<Target>]>>>,
    pub(super) live_pose:Option<Arc<crate::openani::Pose>>,
    /// Smooth fade-in weight (0..1) when OpenANI-1 starts delivering frames.
    pub(super) live_blend: f32,
    /// Smooth blend weight (0..1) for the procedural standing weight-shift layer.
    pub(super) live_weight_shift: f32,
    pub(super) live_step_mix: f32,
    pub(super) live_support: f32,
    pub(super) room_pose: Option<RoomMotion>,
    #[cfg(feature="desktop")]
    pub(super) interaction:Option<Arc<super::interactions::Pose>>,
    rest_ankles: [Option<Mat4>;2],
    /// Welcome mini-dance with spin followed by calm neutral
    /// idle sway `(elapsed_sec, weight)`, fading smoothly into OpenANI-1 live motion when ready.
    pub(super) warmup: Option<(f32, f32)>,
    /// Per-bone world-space corrections bringing A-pose/lowered limbs to canonical T-pose.
    pub(super) to_tpose: std::collections::HashMap<String, Quat>,
    rest_rotations:Vec<Quat>,
    /// The model as a Unity Humanoid, and the node of each of its bones.
    humanoid: Option<(super::dance::humanoid::Solver, [Option<usize>; super::dance::humanoid::BONES])>,
    pub(super) single_page: Option<egui::TextureId>,
    pub(super) speech: super::SpeechPose,
    speech_bindings: [Vec<(usize, usize, f32)>; 6],
    pages: Vec<egui::TextureHandle>,
    pub(super) headless_texture_ids: bool,
    hands: Vec<hands::Hand>,
    /// `(expression_name, node_index, morph_index, weight_factor, is_binary)`
    vrm_face: Vec<(String, usize, usize, f32, bool)>,
    /// Max eye bone rotation radians: `[yaw_max, pitch_up_max, pitch_down_max]`.
    eye_limits: [f32; 3],
    pub(super) standing: bool,
    arm_garments: Vec<(usize, arm_stance::Bands)>,
    bound: bool,
    expressions: Vec<(usize, Vec<Expression>)>,
    unique_positions: usize,
    unique_morph_positions: usize,
    name: Option<String>,
    version: Option<&'static str>,
    basis: Mat4,
    rest: Vec<Trs>,
    parents: Vec<Option<usize>>,
    order: Vec<usize>,
    subtree: Vec<std::ops::Range<usize>>,
    skins: Vec<Skin>,
    parts: Vec<Primitive>,
    weights: Vec<Vec<f32>>,
    textures: Vec<Texture>,
    pub clips: Vec<Clip>,
    bones: std::collections::HashMap<String, usize>,
    #[cfg(feature="packages")]
    motion_paths:std::collections::HashMap<u32,usize>,
    hit_nodes: Vec<Option<Target>>,
    center: Vec3,
    rest_hips: Vec3,
    rest_torso:f32,
    rest_head: Option<Vec3>,
    pub(super) selfie: Option<(Quat, f32)>,
    turn_pivots: [Vec3; 2],
    scale: f32,
    ground_y: f32,
    correctives: Vec<correctives::Corrective>,
    twists: Vec<correctives::Twist>,
    skirts: std::collections::HashMap<usize, super::skirt::Mesh>,
    /// Cloth colliders: bone node, capsule ends in that bone's space, radii. Metres.
    bodies: Vec<(usize, Vec3, Vec3, [f32; 2])>,
    /// Preserved original author physics colliders (VRM springBone / rig-dynamics `original`).
    original_bodies: Vec<(usize, Vec3, Vec3, [f32; 2])>,
    /// Skirt cloth settings and the indices of the colliders it rests on.
    fabric: (super::skirt::Fabric, Vec<usize>),
    /// The same for the meshes that have settings of their own, by vertex group.
    fabrics: std::collections::HashMap<usize, (super::skirt::Fabric, Vec<usize>)>,
    chains: Vec<super::skirt::Chain>,
    /// Preserved original author bone chains (VRM springBone / rig-dynamics `original`).
    original_chains: Vec<super::skirt::Chain>,
    garment_fit: garment_fit::GarmentFit,
    panel_edges: std::collections::HashMap<usize, garment_fit::PanelEdges>,
    /// The package's authored motions by name, and the one being played with its time in seconds.
    pub(super) acts: std::collections::HashMap<String, act::Act>,
    pub(super) act: Option<(String, f32)>,
    /// Elapsed seconds of the universal humanoid screen-knock clip (for VRM/GLB models
    /// without an authored `clips/knock.json`).
    pub(super) knock_time: Option<f32>,
    /// Hide floor/wall shadow catcher (e.g. during close-up knock).
    pub(super) hide_shadow: bool,
    pub(super) ledge_window: Option<(super::scene::View, egui::Rect)>,
    /// Active external dance index (for smooth Dance A -> Dance B crossfades in `Grab::transition`).
    pub(super) dance_index: Option<usize>,
    /// What her eyes follow when nothing holds her attention: a point of the view's space and how
    /// much of her gaze it has, 0..1.
    pub(super) look: Option<(Vec3, f32)>,
    pub(super) launch_left: Option<bool>,
    /// Live MustardUI body/breast sliders synchronized across Body and all clothing meshes.
    body_sliders: Vec<BodySlider>,
    body_slider_values: std::collections::HashMap<String, f32>,
}

#[derive(Clone, Debug)]
pub(super) struct BodySlider {
    pub name: String,
    pub label: String,
    pub default: f32,
    pub min: f32,
    pub max: f32,
    pub binds: Vec<(usize, usize)>,
}

struct Texture {
    size: [usize; 2],
    coverage: Option<super::input_mask::Coverage>,
    wrap_t: egui::TextureWrapMode,
    pixels: Option<egui::ColorImage>,
    options: egui::TextureOptions,
    handle: Option<egui::TextureHandle>,
}
#[path = "atlas.rs"]
mod atlas;

pub(super) fn uri_bytes(dir: &Path, uri: &str, available: usize) -> Result<Vec<u8>, String> {
    if uri.starts_with("data:") {
        let (header, data) = uri.split_once(',').ok_or("Некорректный data URI")?;
        if !header.ends_with(";base64") || data.len() > available.div_ceil(3) * 4 {
            return Err("Неподдерживаемый data URI".into());
        }
        return base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|_| "Ошибка base64".into());
    }
    if uri.contains([':', '%', '\\'])
        || Path::new(uri)
            .components()
            .any(|v| !matches!(v, Component::Normal(_) | Component::CurDir))
    {
        return Err("Укажите локальный относительный URI".into());
    }
    let base = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    }
    .canonicalize()
    .map_err(|e| e.to_string())?;
    let path = base.join(uri).canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(base) {
        return Err("Ресурс выходит за каталог модели".into());
    }
    read(&path, available)
}

pub(super) fn decode_image(
    image: gltf::Image,
    dir: &Path,
    buffers: &[Vec<u8>],
    budget: &mut usize,
) -> Result<image::RgbaImage, String> {
    let owned;
    let bytes = match image.source() {
        gltf::image::Source::View { view, .. } => {
            &buffers[view.buffer().index()][view.offset()..view.offset() + view.length()]
        }
        gltf::image::Source::Uri { uri, .. } => {
            owned = uri_bytes(dir, uri, LIMIT)?;
            &owned
        }
    };
    decode_pixels(bytes, budget)
}

fn avatar_start357_probe()->bool {
    static ENABLED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ENABLED.get_or_init(||std::env::var("OPENANI_QA_AVATAR_START357").as_deref()==Ok("1"))
}

fn avatar_start357_mark(stage:&str, at:Option<std::time::Instant>, bytes:usize){
    if let Some(t)=at {
        eprintln!("AVATAR_START357 stage={stage} ms={:.3} bytes={bytes}",t.elapsed().as_secs_f64()*1000.);
    }
}

pub(super) fn decode_pixels(bytes: &[u8], budget: &mut usize) -> Result<image::RgbaImage, String> {
    let clock=avatar_start357_probe().then(std::time::Instant::now);
    let kind = image::guess_format(bytes).map_err(|_| "Неизвестный формат текстуры")?;
    if !matches!(kind, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
        return Err("Текстуры должны быть PNG или JPEG".into());
    }
    let (w, h) = image::ImageReader::with_format(std::io::Cursor::new(bytes), kind)
        .into_dimensions()
        .map_err(|e| e.to_string())?;
    if w == 0 || h == 0 || w > 4096 || h > 4096 || w as usize * h as usize > *budget {
        return Err("Превышен лимит размера текстур".into());
    }
    *budget -= w as usize * h as usize;
    let rgba=image::load_from_memory_with_format(bytes, kind)
        .map_err(|e| e.to_string())?
        .into_rgba8();
    avatar_start357_mark("image_decode",clock,bytes.len());
    Ok(rgba)
}
fn decode_texture(
    source: gltf::texture::Info,
    mat: &gltf::Material,
    dir: &Path,
    buffers: &[Vec<u8>],
    budget: &mut usize,
    hair: bool,
    fragment_images: Option<&mut std::collections::HashMap<usize,image::RgbaImage>>,
) -> Result<Texture, String> {
    let tex = source.texture();
    let gpu=fragment_images.is_some();
    let mut rgba=if let Some(images)=fragment_images{
        match images.entry(tex.source().index()){
            std::collections::hash_map::Entry::Occupied(e)=>e.get().clone(),
            std::collections::hash_map::Entry::Vacant(e)=>e.insert(decode_image(tex.source(),dir,buffers,budget)?).clone(),
        }
    }else{decode_image(tex.source(),dir,buffers,budget)?};
    let (w, h) = rgba.dimensions();
    let factor = mat.pbr_metallic_roughness().base_color_factor()[3];
    if !gpu {for p in rgba.pixels_mut() {
        if hair {
            let l =
                ((u32::from(p[0]) * 54 + u32::from(p[1]) * 183 + u32::from(p[2]) * 19) / 256) as u8;
            p[0] = l;
            p[1] = l;
            p[2] = l;
        }
        p[3] = match mat.alpha_mode() {
            gltf::material::AlphaMode::Opaque => 255,
            gltf::material::AlphaMode::Mask => {
                if p[3] as f32 * factor >= mat.alpha_cutoff().unwrap_or(0.5) * 255. {
                    255
                } else {
                    0
                }
            }
            gltf::material::AlphaMode::Blend => (p[3] as f32 * factor) as u8,
        };
    }
    }
    let sampler = tex.sampler();
    let wrap = |w| match w {
        gltf::texture::WrappingMode::ClampToEdge => egui::TextureWrapMode::ClampToEdge,
        gltf::texture::WrappingMode::Repeat => egui::TextureWrapMode::Repeat,
        gltf::texture::WrappingMode::MirroredRepeat => egui::TextureWrapMode::MirroredRepeat,
    };
    let options = egui::TextureOptions {
        wrap_mode: wrap(sampler.wrap_s()),
        ..if sampler.mag_filter() == Some(gltf::texture::MagFilter::Nearest) {
            egui::TextureOptions::NEAREST
        } else {
            egui::TextureOptions::LINEAR
        }
    };
    Ok(Texture {
        size: [w as usize,h as usize],
        coverage: if gpu{
            super::input_mask::Coverage::fragment([w as usize,h as usize],&rgba,[options.wrap_mode,wrap(sampler.wrap_t())],options.magnification,mat.alpha_mode(),factor,mat.alpha_cutoff().unwrap_or(0.5))
        }else{super::input_mask::Coverage::new(
            [w as usize, h as usize],
            &rgba,
            [options.wrap_mode, wrap(sampler.wrap_t())],
            options.magnification,
        )},
        wrap_t: wrap(sampler.wrap_t()),
        pixels: (!gpu).then(||egui::ColorImage::from_rgba_unmultiplied(
            [w as usize, h as usize],
            &rgba,
        )),
        options,
        handle: None,
    })
}

fn breast_side_from_name(raw: &str) -> Option<bool> {
    let lo = raw.to_ascii_lowercase();
    if lo.contains("left") {
        return Some(true);
    }
    if lo.contains("right") {
        return Some(false);
    }
    let has_token = |ch: u8| {
        lo.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|tok| tok.len() == 1 && tok.as_bytes()[0] == ch)
    };
    if has_token(b'l') {
        Some(true)
    } else if has_token(b'r') {
        Some(false)
    } else {
        None
    }
}

fn detect_breast_bone(raw: &str) -> Option<Target> {
    let lo = raw.to_ascii_lowercase();
    let is_breast = ["breast", "bust", "oppai", "mune", "boob"]
        .iter()
        .any(|kw| lo.contains(kw))
        || lo.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|tok| tok.starts_with("tit") && !tok.starts_with("title"));
    if !is_breast {
        return None;
    }
    let is_garment = ["cloth", "shirt", "dress", "bra", "top", "skirt", "coat", "sweater", "mesh"]
        .iter()
        .any(|kw| lo.contains(kw));
    if is_garment {
        return None;
    }
    let left = breast_side_from_name(raw).unwrap_or(true);
    Some(Target::Breast { left })
}

fn infer_hair_role(mat_name: Option<&str>, mesh_name: Option<&str>) -> bool {
    let check = |raw: &str| -> bool {
        let lo = raw.to_ascii_lowercase();
        let has_hair = [
            "hair", "bang", "ponytail", "twintail", "ahoge", "волос",
            "髪", "髮", "头发", "頭髮", "发丝", "劉海", "刘海", "前髪", "横髪", "後髪",
        ]
        .iter()
        .any(|kw| lo.contains(kw) || raw.contains(kw));
        if !has_hair {
            return false;
        }
        let excluded = [
            "pin", "clip", "band", "ribbon", "bow", "tie", "acc", "ornament",
            "hat", "cap", "ear", "horn", "brow", "lash", "eye", "face", "skin",
            "body", "cloth", "饰", "飾", "飾り", "眉", "睫",
        ]
        .iter()
        .any(|kw| lo.contains(kw) || raw.contains(kw));
        !excluded
    };
    mat_name.is_some_and(check) || mesh_name.is_some_and(check)
}

fn infer_stockings_role(mat_name: Option<&str>, mesh_name: Option<&str>) -> bool {
    let check = |raw: &str| -> bool {
        let lo = raw.to_ascii_lowercase();
        let has_stocking = [
            "pantyhose", "stocking", "tights", "nylon", "thighhigh", "socks", "legging",
            "чул", "колгот", "タイツ", "ストッキング", "袜", "襪",
        ]
        .iter()
        .any(|kw| lo.contains(kw) || raw.contains(kw));
        if !has_stocking {
            return false;
        }
        let excluded = [
            "shoe", "boot", "heel", "sandal", "skirt", "dress", "hair", "face", "eye",
            "garter", "strap", "belt", "ribbon", "bow", "clip", "ring",
        ]
        .iter()
        .any(|kw| lo.contains(kw) || raw.contains(kw));
        !excluded
    };
    mat_name.is_some_and(check) || mesh_name.is_some_and(check)
}

fn name_tokens(name: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for ch in name.chars() {
        if !ch.is_alphabetic() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            prev_lower = false;
            continue;
        }
        if ch.is_uppercase() && prev_lower && !cur.is_empty() {
            tokens.push(std::mem::take(&mut cur));
        }
        for lc in ch.to_lowercase() {
            cur.push(lc);
        }
        prev_lower = ch.is_lowercase();
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

fn is_ear_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if [
        "earring", "earphone", "earpiece", "earcuff", "earmuff", "headphone", "耳饰", "耳飾", "耳環",
        "耳环",
    ]
    .iter()
    .any(|k| lower.contains(k) || name.contains(k))
    {
        return false;
    }
    if ["nekomimi", "kitsunemimi", "usamimi", "inumimi", "kemonomimi", "耳"]
        .iter()
        .any(|k| lower.contains(k) || name.contains(k))
    {
        return true;
    }
    name_tokens(name)
        .iter()
        .any(|t| matches!(t.as_str(), "ear" | "ears" | "mimi" | "ухо" | "уши" | "ушко" | "ушки"))
}

fn is_tail_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if [
        "twintail", "ponytail", "pigtail", "coattail", "hairtail", "hair_tail", "hair-tail",
        "detail", "馬尾", "马尾",
    ]
    .iter()
    .any(|k| lower.contains(k) || name.contains(k))
    {
        return false;
    }
    if ["尻尾", "尾巴", "しっぽ"].iter().any(|k| name.contains(k)) {
        return true;
    }
    name_tokens(name)
        .iter()
        .any(|t| matches!(t.as_str(), "tail" | "tails" | "shippo" | "хвост" | "хвостик" | "хвоста"))
}

fn is_hair_bone_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if ["hair", "heir", "bang", "ponytail", "twintail", "pigtail", "ahoge", "braid", "волос", "челк", "чёлк"]
        .iter()
        .any(|k| lower.contains(k))
    {
        return true;
    }
    name_tokens(name)
        .iter()
        .any(|t| matches!(t.as_str(), "hair" | "heir" | "bang" | "bangs" | "fringe"))
}

fn is_head_accessory_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    ["hairpin", "ribbon", "glasses", "headband"]
        .iter()
        .any(|k| lower.contains(k))
        || name_tokens(name).iter().any(|t| {
            matches!(
                t.as_str(),
                "pin" | "clip" | "bow" | "ribbon" | "hat" | "cap" | "crown" | "tiara" | "horn" | "halo" | "flower"
            )
        })
}

fn is_lower_garment_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        "skirt", "dress", "hem", "apron", "hakama", "pleat", "юбк", "подол",
        "裙", "スカート", "袴", "裾", "流蘇", "流苏",
    ]
    .iter()
    .any(|k| lower.contains(k) || name.contains(k))
}

fn is_garment_bone_name(name: &str) -> bool {
    if is_hair_bone_name(name) || is_head_accessory_name(name) || is_lower_garment_name(name) {
        return true;
    }
    let lower = name.to_lowercase();
    [
        "sweater", "shirt", "cloth", "coat", "jacket", "vest", "top", "blouse", "cardigan",
        "hoodie", "cape", "cloak", "sleeve", "furisode", "collar", "tie", "scarf", "belt",
        "strap", "frill", "ruffle", "lace", "cuff", "свитер", "кофт", "рубаш", "одежд",
        "плащ", "рукав", "ворот", "галстук", "шарф", "лент", "бант",
    ]
    .iter()
    .any(|k| lower.contains(k))
}

fn infer_skin_hint(mat_name: Option<&str>, mesh_name: Option<&str>) -> bool {
    let has_non_skin = |raw: &str| -> bool {
        let lo = raw.to_ascii_lowercase();
        [
            "cloth", "shirt", "sweater", "coat", "jacket", "top", "vest", "dress", "skirt",
            "bra", "underwear", "pant", "short", "sock", "stocking", "shoe", "boot", "glove",
            "ribbon", "bow", "tie", "collar", "cuff", "button", "belt", "strap", "cape",
            "hair", "lash", "brow", "eye", "iris", "highlight", "outline", "mouth", "teeth",
            "tongue", "blush", "服", "衣", "裙", "髪",
        ]
        .iter()
        .any(|kw| lo.contains(kw) || raw.contains(kw))
    };
    let has_skin = |raw: &str| -> bool {
        let lo = raw.to_ascii_lowercase();
        ["body", "skin", "torso", "體", "体", "肌", "身体", "тело", "кожа"]
            .iter()
            .any(|kw| lo.contains(kw) || raw.contains(kw))
    };
    if mat_name.is_some_and(has_non_skin) {
        return false;
    }
    if mat_name.is_some_and(has_skin) {
        return true;
    }
    mesh_name.is_some_and(|m| !has_non_skin(m) && has_skin(m))
}

fn true_skin_material_rank(mat_name: Option<&str>) -> u8 {
    let Some(raw) = mat_name else { return 0 };
    let lo = raw.to_ascii_lowercase();
    let bad = [
        "cloth", "shirt", "coat", "jacket", "dress", "skirt", "pant", "short", "sock", "stocking",
        "shoe", "boot", "glove", "hair", "lash", "brow", "eye", "iris", "mouth", "teeth", "tongue",
        "blush", "highlight", "outline", "服", "衣", "裙", "髪", "鞋", "深色", "袖", "目", "眉", "睫", "齿", "口",
    ]
    .iter()
    .any(|kw| lo.contains(kw) || raw.contains(kw));
    if bad {
        return 0;
    }
    if ["肌", "skin", "кожа"].iter().any(|kw| lo.contains(kw) || raw.contains(kw)) {
        return 3;
    }
    if ["颜", "顔", "face"].iter().any(|kw| lo.contains(kw) || raw.contains(kw)) {
        return 2;
    }
    if ["body", "torso", "тело"].iter().any(|kw| lo.contains(kw) || raw.contains(kw)) {
        return 1;
    }
    0
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VrmChainKind {
    Skirt,
    Drape,
    Hair,
    Ear,
    Tail,
    Soft,
}

fn vrm_spring_fabric(
    kind: VrmChainKind,
    stiffness: f32,
    drag: f32,
    gravity_power: f32,
    gdir: Vec3,
    hit_radius: f32,
    max_drop: f32,
    upright: bool,
) -> super::skirt::Fabric {
    let s = (stiffness / 4.0).clamp(0.0, 1.0);
    let g_len = if gdir.is_finite() { gdir.length() } else { 0.0 };
    let base_grav = if g_len > 1e-4 {
        (gravity_power.max(0.0) * g_len * 4.5).clamp(0.0, 6.0)
    } else {
        0.0
    };
    let mut fabric = super::skirt::Fabric::default();
    fabric.gravity_dir = if g_len > 1e-4 {
        (gdir / g_len).normalize_or_zero()
    } else {
        Vec3::NEG_Y
    };
    let explicit_zero_radius = hit_radius.is_finite() && hit_radius <= 1e-5;
    let explicit_zero_gravity = gravity_power.is_finite() && gravity_power <= 1e-4;
    let r_pair = |lo: f32, hi: f32, tip_lo: f32, tip_hi: f32| -> [f32; 2] {
        if explicit_zero_radius {
            [0.0, 0.0]
        } else {
            [hit_radius.clamp(lo, hi), hit_radius.clamp(tip_lo, tip_hi)]
        }
    };
    match kind {
        VrmChainKind::Skirt => {
            fabric.gravity = if explicit_zero_gravity { 0.0 } else { base_grav.clamp(2.4, 4.2).max(2.6) };
            fabric.damping = (drag * 0.44).clamp(0.26, 0.38);
            fabric.radius = r_pair(0.014, 0.028, 0.016, 0.032);
            fabric.restoration = [
                (0.16 + 0.08 * s).clamp(0.16, 0.24),
                (0.06 + 0.05 * s).clamp(0.06, 0.11),
            ];
            fabric.attenuation = 0.85;
            fabric.limit = Some([32.0, 72.0]);
            fabric.compression = 0.25;
            fabric.friction = 0.45;
            fabric.wind = [0.22, 0.0];
        }
        VrmChainKind::Drape => {
            fabric.gravity = if explicit_zero_gravity { 0.0 } else { base_grav.clamp(3.2, 5.0).max(3.4) };
            fabric.damping = (drag * 0.46).clamp(0.28, 0.40);
            fabric.radius = r_pair(0.012, 0.028, 0.014, 0.032);
            fabric.restoration = [
                (0.10 + 0.05 * s).clamp(0.10, 0.16),
                (0.04 + 0.03 * s).clamp(0.04, 0.08),
            ];
            fabric.attenuation = 0.85;
            fabric.limit = Some([35.0, 80.0]);
            fabric.compression = 0.22;
            fabric.friction = 0.45;
            fabric.wind = [0.20, 0.0];
        }
        VrmChainKind::Hair => {
            let long = max_drop >= 0.22;
            fabric.gravity = if explicit_zero_gravity {
                0.0
            } else if long {
                7.2
            } else {
                3.2
            };
            fabric.damping = (drag * if long { 0.22 } else { 0.28 })
                .clamp(if long { 0.16 } else { 0.20 }, if long { 0.26 } else { 0.30 });
            fabric.radius = if long {
                r_pair(0.006, 0.025, 0.008, 0.030)
            } else {
                r_pair(0.005, 0.009, 0.006, 0.011)
            };
            fabric.restoration = if long {
                [(0.08 + 0.03 * s).clamp(0.08, 0.11), (0.008 + 0.008 * s).clamp(0.008, 0.016)]
            } else {
                [(0.10 + 0.04 * s).clamp(0.10, 0.14), (0.020 + 0.015 * s).clamp(0.020, 0.035)]
            };
            fabric.attenuation = 0.84;
            fabric.limit = Some(if long { [35.0, 85.0] } else { [22.0, 58.0] });
            fabric.compression = if long { 0.30 } else { 0.25 };
            fabric.friction = 0.65;
            fabric.wind = if long { [1.5, 0.60] } else { [1.3, 0.40] };
        }
        VrmChainKind::Ear => {
            if upright {
                fabric.gravity = 0.0;
                fabric.damping = (drag * 0.42).clamp(0.28, 0.42);
                fabric.radius = r_pair(0.012, 0.040, 0.012, 0.040);
                fabric.restoration = [
                    (0.13 + 0.05 * s).clamp(0.13, 0.18),
                    (0.045 + 0.025 * s).clamp(0.045, 0.070),
                ];
                fabric.attenuation = 0.84;
                fabric.limit = Some([16.0, 34.0]);
                fabric.compression = 0.20;
                fabric.friction = 0.50;
                fabric.wind = [1.2, 0.45];
            } else {
                fabric.gravity = if explicit_zero_gravity { 0.0 } else { base_grav.clamp(0.3, 1.4) };
                fabric.damping = (drag * 0.40).clamp(0.26, 0.40);
                fabric.radius = r_pair(0.012, 0.040, 0.014, 0.042);
                fabric.restoration = [
                    (0.10 + 0.04 * s).clamp(0.10, 0.14),
                    (0.035 + 0.020 * s).clamp(0.035, 0.055),
                ];
                fabric.attenuation = 0.84;
                fabric.limit = Some([20.0, 46.0]);
                fabric.compression = 0.22;
                fabric.friction = 0.50;
                fabric.wind = [1.25, 0.45];
            }
        }
        VrmChainKind::Tail => {
            fabric.gravity = if explicit_zero_gravity {
                0.0
            } else if base_grav > 0.05 {
                base_grav.clamp(0.4, 2.0)
            } else {
                0.85
            };
            fabric.damping = (drag * 0.36).clamp(0.24, 0.38);
            fabric.radius = r_pair(0.016, 0.045, 0.018, 0.050);
            fabric.restoration = [
                (0.09 + 0.04 * s).clamp(0.09, 0.13),
                (0.025 + 0.020 * s).clamp(0.025, 0.045),
            ];
            fabric.attenuation = 0.82;
            fabric.limit = Some([24.0, 62.0]);
            fabric.compression = 0.25;
            fabric.friction = 0.50;
            fabric.wind = [1.3, 0.50];
        }
        VrmChainKind::Soft => {
            if upright {
                fabric.gravity = 0.0;
                fabric.damping = (drag * 0.42).clamp(0.18, 0.30);
                fabric.radius = r_pair(0.012, 0.045, 0.012, 0.045);
                fabric.restoration = [0.36, 0.18];
                fabric.attenuation = 0.75;
                fabric.limit = Some([15.0, 38.0]);
                fabric.compression = 0.20;
                fabric.friction = 0.45;
                fabric.wind = [0.18, 0.5];
            } else {
                fabric.gravity = if explicit_zero_gravity {
                    0.0
                } else {
                    (gravity_power.max(0.0) * g_len * 2.2).clamp(0.0, 2.0)
                };
                fabric.damping = (drag * 0.46).clamp(0.30, 0.42);
                fabric.radius = r_pair(0.012, 0.045, 0.014, 0.045);
                fabric.restoration = [
                    (0.24 + 0.46 * s).clamp(0.24, 0.70),
                    (0.12 + 0.30 * s).clamp(0.12, 0.42),
                ];
                fabric.attenuation = 0.80;
                fabric.limit = Some([18.0, 55.0]);
                fabric.compression = 0.25;
                fabric.friction = 0.55;
                fabric.wind = [0.12, 0.3];
            }
        }
    }
    fabric.distance = [1.0, 0.8];
    fabric.inertia = super::skirt::Inertia {
        world: 1.0,
        local: 1.0,
        movement: Some(5.0),
        local_movement: Some(3.0),
        depth: 0.0,
        particle: Some(4.0),
    };
    fabric.blend = 1.0;
    fabric.settle = 0.1;
    fabric
}

struct VrmSpringResult {
    skirt_nodes: std::collections::HashSet<usize>,
    skirt_colliders: Vec<usize>,
}

fn bind_vrm_spring_bones(
    doc: &gltf::Document,
    v0: Option<&serde_json::Value>,
    bones: &std::collections::HashMap<String, usize>,
    parents: &[Option<usize>],
    order: &[usize],
    neutral: &[Mat4],
    hit_nodes: &[Option<Target>],
    authored_skirt_bones: &std::collections::HashSet<usize>,
    bodies: &mut Vec<(usize, Vec3, Vec3, [f32; 2])>,
    chains: &mut Vec<super::skirt::Chain>,
) -> VrmSpringResult {
    let mut vrm_skirt_nodes = std::collections::HashSet::<usize>::new();
    let n_nodes = parents.len();
    let mut node_names = vec![String::new(); n_nodes];
    for node in doc.nodes() {
        if node.index() < n_nodes {
            if let Some(name) = node.name() {
                node_names[node.index()] = name.to_owned();
            }
        }
    }
    let mut covered: std::collections::HashSet<usize> =
        chains.iter().flat_map(|c| c.nodes()).collect();
    let has_ancestor = |mut node: usize, set: &std::collections::HashSet<usize>| -> bool {
        while let Some(p) = parents[node] {
            if set.contains(&p) {
                return true;
            }
            node = p;
        }
        false
    };
    let collect_ancestors = |names: &[&str]| -> std::collections::HashSet<usize> {
        names.iter().filter_map(|name| bones.get(*name).copied()).collect()
    };
    let left_arm_ancestors = collect_ancestors(&["leftUpperArm", "leftLowerArm", "leftHand"]);
    let right_arm_ancestors = collect_ancestors(&["rightUpperArm", "rightLowerArm", "rightHand"]);
    let head_ancestors = collect_ancestors(&["head", "neck"]);
    let lower_body_ancestors = collect_ancestors(&["hips", "spine"]);
    let torso_ancestors = collect_ancestors(&["hips", "spine", "chest", "upperChest"]);

    let mut min_sub_y: Vec<f32> = neutral.iter().map(|m| m.w_axis.y).collect();
    let mut max_sub_y: Vec<f32> = neutral.iter().map(|m| m.w_axis.y).collect();
    let mut children = vec![Vec::new(); n_nodes];
    for (node, p) in parents.iter().enumerate() {
        if let Some(p) = *p {
            children[p].push(node);
        }
    }
    let has_child: Vec<bool> = children.iter().map(|c| !c.is_empty()).collect();
    for &node in order.iter().rev() {
        if let Some(p) = parents[node] {
            min_sub_y[p] = min_sub_y[p].min(min_sub_y[node]);
            max_sub_y[p] = max_sub_y[p].max(max_sub_y[node]);
        }
    }
    let subtree_reach = |root: usize| -> f32 {
        let origin = neutral[root].w_axis.truncate();
        let mut max_d = 0.0f32;
        let mut stack = vec![root];
        while let Some(u) = stack.pop() {
            max_d = max_d.max(neutral[u].w_axis.truncate().distance(origin));
            stack.extend_from_slice(&children[u]);
        }
        max_d
    };
    let hips_pos = bones.get("hips").map(|&i| neutral[i].w_axis.truncate());
    let chest_pos = bones
        .get("chest")
        .or_else(|| bones.get("upperChest"))
        .map(|&i| neutral[i].w_axis.truncate());
    let waist_ceiling = hips_pos
        .zip(chest_pos)
        .map(|(h, c)| h.y + 0.45 * (c.y - h.y).max(0.15));

    let is_upright_root = |r: usize| -> bool {
        let ry = neutral[r].w_axis.y;
        let drop = ry - min_sub_y[r];
        let rise = max_sub_y[r] - ry;
        rise > 0.025 && rise > drop
    };
    let is_head_node = |r: usize| -> bool {
        matches!(hit_nodes[r], Some(Target::Head))
            || (!head_ancestors.is_empty() && has_ancestor(r, &head_ancestors))
    };
    let classify_root = |r: usize, grav: f32, stiff: f32, group_hint: &str| -> VrmChainKind {
        let s = (stiff / 4.0).clamp(0.0, 1.0);
        let name = node_names[r].as_str();
        if has_child[r]
            && (has_ancestor(r, &left_arm_ancestors) || has_ancestor(r, &right_arm_ancestors))
        {
            return VrmChainKind::Drape;
        }
        let ry = neutral[r].w_axis.y;
        let tip_y = min_sub_y[r];
        let drop = ry - tip_y;
        let is_head = is_head_node(r);
        if is_head {
            if is_head_accessory_name(name) {
                return VrmChainKind::Soft;
            }
            if is_ear_name(name)
                || (is_ear_name(group_hint) && !is_hair_bone_name(name) && !is_head_accessory_name(name))
            {
                return VrmChainKind::Ear;
            }
            if is_upright_root(r) && !is_hair_bone_name(name) && !is_head_accessory_name(name) {
                return VrmChainKind::Ear;
            }
            if drop >= 0.02 || is_hair_bone_name(name) || is_hair_bone_name(group_hint) {
                return VrmChainKind::Hair;
            }
            return VrmChainKind::Soft;
        }
        if is_upright_root(r) {
            if has_ancestor(r, &torso_ancestors)
                && (is_tail_name(name) || (is_tail_name(group_hint) && !is_hair_bone_name(group_hint)))
            {
                return VrmChainKind::Tail;
            }
            return VrmChainKind::Soft;
        }
        if matches!(hit_nodes[r], Some(Target::Breast { .. })) {
            return VrmChainKind::Soft;
        }
        if has_ancestor(r, &torso_ancestors)
            && (is_tail_name(name) || (is_tail_name(group_hint) && !is_hair_bone_name(group_hint)))
        {
            return VrmChainKind::Tail;
        }
        if let (Some(h), Some(ceiling)) = (hips_pos, waist_ceiling) {
            if ry <= ceiling
                && drop > 0.05
                && tip_y < h.y + 0.02
                && (has_ancestor(r, &lower_body_ancestors)
                    || is_lower_garment_name(name)
                    || is_lower_garment_name(group_hint))
            {
                return VrmChainKind::Skirt;
            }
        }
        if has_child[r]
            && has_ancestor(r, &torso_ancestors)
            && subtree_reach(r) >= 0.12
            && grav >= 0.45
            && s < 0.65
        {
            return VrmChainKind::Drape;
        }
        VrmChainKind::Soft
    };

    // Synthesize anatomical torso/pelvis and thigh+shin capsules from humanoid bones so
    // long hair/capes clear the torso and legs never pass through skirts.
    let mut auto_torso_ids: Vec<usize> = Vec::new();
    let mut auto_leg_capsules: Vec<(usize, usize)> = Vec::new();
    let mut push_capsule = |owner: usize, world_a: Vec3, world_b: Vec3, r_a: f32, r_b: f32| -> Option<usize> {
        if !world_a.is_finite() || !world_b.is_finite() || r_a <= 0. || r_b <= 0. {
            return None;
        }
        let inv = neutral[owner].inverse();
        let a = inv.transform_point3(world_a);
        let b = inv.transform_point3(world_b);
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        let id = bodies.len();
        bodies.push((owner, a, b, [r_a, r_b]));
        Some(id)
    };
    let hip_half = bones
        .get("leftUpperLeg")
        .zip(bones.get("rightUpperLeg"))
        .map(|(&l, &r)| 0.5 * neutral[l].w_axis.truncate().distance(neutral[r].w_axis.truncate()))
        .filter(|d| d.is_finite() && *d > 0.02)
        .unwrap_or(0.09);
    let shoulder_half = bones
        .get("leftUpperArm")
        .zip(bones.get("rightUpperArm"))
        .map(|(&l, &r)| 0.5 * neutral[l].w_axis.truncate().distance(neutral[r].w_axis.truncate()))
        .filter(|d| d.is_finite() && *d > 0.04)
        .unwrap_or(0.11);
    if let Some(&hips) = bones.get("hips") {
        let hp = neutral[hips].w_axis.truncate();
        let spine_node = bones.get("spine").copied();
        let chest_node = bones.get("chest").or_else(|| bones.get("upperChest")).copied();
        let neck_node = bones.get("neck").or_else(|| bones.get("head")).copied();
        let sp = spine_node.map(|i| neutral[i].w_axis.truncate());
        let cp = chest_node.map(|i| neutral[i].w_axis.truncate());
        let np = neck_node.map(|i| neutral[i].w_axis.truncate());
        let pelvis_top = sp.or(cp).unwrap_or(hp + Vec3::Y * 0.12);
        if let Some(id) = push_capsule(
            hips,
            hp - Vec3::Y * 0.05,
            pelvis_top,
            (hip_half * 0.85).clamp(0.054, 0.080),
            (hip_half * 0.75).clamp(0.048, 0.074),
        ) {
            auto_torso_ids.push(id);
        }
        if let (Some(sn), Some(s_pos), Some(c_pos)) = (spine_node, sp, cp) {
            if let Some(id) = push_capsule(
                sn,
                s_pos,
                c_pos,
                (shoulder_half * 0.50).clamp(0.050, 0.074),
                (shoulder_half * 0.54).clamp(0.054, 0.078),
            ) {
                auto_torso_ids.push(id);
            }
        }
        if let (Some(cn), Some(c_pos), Some(n_pos)) = (chest_node, cp, np) {
            if let Some(id) = push_capsule(
                cn,
                c_pos,
                c_pos.lerp(n_pos, 0.68),
                (shoulder_half * 0.52).clamp(0.050, 0.076),
                (shoulder_half * 0.46).clamp(0.046, 0.070),
            ) {
                auto_torso_ids.push(id);
            }
        }
    }
    for [upper_name, lower_name, foot_name] in [
        ["leftUpperLeg", "leftLowerLeg", "leftFoot"],
        ["rightUpperLeg", "rightLowerLeg", "rightFoot"],
    ] {
        if let (Some(&u), Some(&l)) = (bones.get(upper_name), bones.get(lower_name)) {
            let up = neutral[u].w_axis.truncate();
            let lp = neutral[l].w_axis.truncate();
            let thigh_len = up.distance(lp);
            if thigh_len > 0.05 {
                if let Some(id) = push_capsule(
                    u,
                    up.lerp(lp, 0.08),
                    lp,
                    (thigh_len * 0.19).clamp(0.055, 0.092),
                    (thigh_len * 0.145).clamp(0.044, 0.068),
                ) {
                    auto_leg_capsules.push((u, id));
                }
            }
            if let Some(&f) = bones.get(foot_name) {
                let fp = neutral[f].w_axis.truncate();
                let shin_len = lp.distance(fp);
                if shin_len > 0.05 {
                    if let Some(id) = push_capsule(
                        l,
                        lp,
                        fp,
                        (shin_len * 0.14).clamp(0.044, 0.068),
                        (shin_len * 0.095).clamp(0.030, 0.050),
                    ) {
                        auto_leg_capsules.push((l, id));
                    }
                }
            }
        }
    }

    let collect_subtree = |roots: &[usize],
                           exclude: &std::collections::HashSet<usize>,
                           out: &mut std::collections::HashSet<usize>| {
        let mut owned = std::collections::HashSet::<usize>::new();
        for &node in order {
            let is_root = roots.contains(&node);
            if !is_root && exclude.contains(&node) {
                continue;
            }
            if is_root || parents[node].is_some_and(|p| owned.contains(&p)) {
                owned.insert(node);
                out.insert(node);
            }
        }
    };
    let build_colliders = |kind: VrmChainKind,
                           need_torso: bool,
                           base_cols: &[usize],
                           all_bodies: &[(usize, Vec3, Vec3, [f32; 2])]|
     -> Vec<usize> {
        let mut out: Vec<usize> = base_cols.to_vec();
        if need_torso && matches!(kind, VrmChainKind::Hair | VrmChainKind::Drape | VrmChainKind::Tail) {
            let has_torso_col = base_cols
                .iter()
                .filter_map(|&id| all_bodies.get(id).map(|b| b.0))
                .any(|owner| torso_ancestors.contains(&owner));
            if !has_torso_col {
                out.extend_from_slice(&auto_torso_ids);
            }
        }
        if kind == VrmChainKind::Skirt {
            out.extend(auto_leg_capsules.iter().map(|&(_, id)| id));
            if let Some(&pelvis_id) = auto_torso_ids.first() {
                out.push(pelvis_id);
            }
        }
        if kind == VrmChainKind::Tail {
            out.extend(auto_leg_capsules.iter().map(|&(_, id)| id));
        }
        out.sort_unstable();
        out.dedup();
        out
    };
    let mat_scale = |m: &Mat4| -> f32 {
        m.x_axis
            .truncate()
            .length()
            .max(m.y_axis.truncate().length())
            .max(m.z_axis.truncate().length())
            .max(1e-5)
    };
    let rest_bodies_from = |bodies: &[(usize, Vec3, Vec3, [f32; 2])]| -> Vec<wardrobe::LegContact> {
        bodies
            .iter()
            .map(|&(node, a, b, [start_radius, end_radius])| {
                let s = mat_scale(&neutral[node]);
                wardrobe::LegContact {
                    start: neutral[node].transform_point3(a),
                    end: neutral[node].transform_point3(b),
                    start_radius: start_radius * s,
                    end_radius: end_radius * s,
                }
            })
            .collect()
    };
    let empty_tips = std::collections::HashMap::new();
    let bind_part = |kind: VrmChainKind,
                         drape_zone: u8,
                         part_roots: &[usize],
                         all_roots: &std::collections::HashSet<usize>,
                         extra_exclude: &std::collections::HashSet<usize>,
                         center: Option<usize>,
                         stiff: f32,
                         drag: f32,
                         grav: f32,
                         gdir: Vec3,
                         rad: f32,
                         base_cols: &[usize],
                         bodies: &[(usize, Vec3, Vec3, [f32; 2])],
                         rest_bodies: &[wardrobe::LegContact],
                         covered: &mut std::collections::HashSet<usize>,
                         vrm_skirt_nodes: &mut std::collections::HashSet<usize>,
                         chains: &mut Vec<super::skirt::Chain>| {
        if part_roots.is_empty() {
            return;
        }
        let mut effective_roots: Vec<usize> = if kind == VrmChainKind::Drape {
            let mut promoted = Vec::with_capacity(part_roots.len());
            for &r in part_roots {
                let candidate = parents[r].filter(|&p| {
                    !covered.contains(&p)
                        && !bones.values().any(|&b| b == p)
                        && {
                            let lo = node_names[p].to_ascii_lowercase();
                            lo.contains("sleeve") || lo.contains("furisode") || lo.contains("xiu")
                        }
                });
                let root = candidate.unwrap_or(r);
                if !promoted.contains(&root) {
                    promoted.push(root);
                }
            }
            promoted
        } else {
            part_roots.to_vec()
        };
        effective_roots.retain(|r| !covered.contains(r));
        if effective_roots.is_empty() {
            return;
        }
        let mut exclude = covered.clone();
        exclude.extend(all_roots.iter().copied());
        exclude.extend(extra_exclude.iter().copied());
        for &r in &effective_roots {
            exclude.remove(&r);
        }
        for &r in part_roots {
            exclude.remove(&r);
        }
        let mut is_skirt_fallback = false;
        if kind == VrmChainKind::Skirt {
            collect_subtree(part_roots, &exclude, vrm_skirt_nodes);
            // Include non-humanoid direct parent waist bones (e.g. Miyabi.vrm Q_0_0..Q_0_11
            // above Q_1_0..Q_1_11 spring roots) so waist vertices join auto_vrm_skirts cleanly.
            for &r in part_roots {
                if let Some(p) = parents[r] {
                    if !bones.values().any(|&b| b == p) {
                        vrm_skirt_nodes.insert(p);
                    }
                }
            }
            // Also bind the native VRM SpringBone chain as a fallback that activates automatically
            // whenever the user disables the forced mesh-skirt solver (`lower_cloth == false`).
            is_skirt_fallback = true;
        }
        // When an authored Role::Skirt mesh already drives these bones (e.g. Miyabi-OpenANI),
        // keep the VRM boneGroup as a fallback chain instead of discarding it.
        if !is_skirt_fallback && !authored_skirt_bones.is_empty() {
            let mut probe = std::collections::HashSet::new();
            collect_subtree(part_roots, &exclude, &mut probe);
            if probe.iter().any(|n| authored_skirt_bones.contains(n)) {
                is_skirt_fallback = true;
            }
        }
        let is_breast_chain = kind == VrmChainKind::Soft
            && !part_roots.is_empty()
            && part_roots.iter().all(|&r| {
                matches!(hit_nodes[r], Some(Target::Breast { .. }))
                    && !is_garment_bone_name(&node_names[r])
            });
        let max_drop = part_roots
            .iter()
            .map(|&r| neutral[r].w_axis.y - min_sub_y[r])
            .fold(0.0f32, f32::max);
        let upright = matches!(kind, VrmChainKind::Soft | VrmChainKind::Ear)
            && part_roots.iter().all(|&r| is_upright_root(r));
        let need_torso = !is_breast_chain
            && ((kind == VrmChainKind::Hair && max_drop >= 0.22)
                || matches!(kind, VrmChainKind::Drape | VrmChainKind::Tail)
                || (kind == VrmChainKind::Soft && !upright));
        let col_ids = if is_breast_chain {
            Vec::new()
        } else {
            build_colliders(kind, need_torso, base_cols, bodies)
        };
        let mut fabric = vrm_spring_fabric(kind, stiff, drag, grav, gdir, rad, max_drop, upright);
        if (kind == VrmChainKind::Skirt || (kind == VrmChainKind::Drape && drape_zone < 2))
            && part_roots.len() >= 3
        {
            fabric.connection_mode = Some(1);
        }
        if is_breast_chain {
            fabric.gravity = fabric.gravity.min(0.06);
            fabric.restoration = [fabric.restoration[0].max(0.55), fabric.restoration[1].max(0.45)];
            fabric.damping = fabric.damping.max(0.36);
            fabric.limit = Some([3.0, 6.0]);
        }
        if let Some(mut chain) = super::skirt::Chain::bind_excluding(
            &effective_roots,
            &exclude,
            &empty_tips,
            parents,
            order,
            neutral,
            fabric,
            col_ids,
            rest_bodies,
        ) {
            chain.drape = kind == VrmChainKind::Drape && !is_skirt_fallback;
            if chain.drape {
                let mut arm_segments = Vec::new();
                for (a, b) in [
                    ("leftUpperArm", "leftLowerArm"),
                    ("leftLowerArm", "leftHand"),
                    ("rightUpperArm", "rightLowerArm"),
                    ("rightLowerArm", "rightHand"),
                ] {
                    if let (Some(&an), Some(&bn)) = (bones.get(a), bones.get(b)) {
                        arm_segments.push((an, bn));
                    }
                }
                chain.attach_arm_pivots(parents, neutral, &arm_segments);
            }
            chain.kind = if is_skirt_fallback {
                super::skirt::PhysicsKind::LowerCloth
            } else if is_breast_chain
                || effective_roots.iter().all(|&r| {
                    (matches!(hit_nodes[r], Some(Target::Breast { .. }))
                        || detect_breast_bone(&node_names[r]).is_some())
                        && !is_garment_bone_name(&node_names[r])
                })
            {
                super::skirt::PhysicsKind::Breasts
            } else {
                match kind {
                    VrmChainKind::Skirt => super::skirt::PhysicsKind::LowerCloth,
                    VrmChainKind::Drape | VrmChainKind::Soft => super::skirt::PhysicsKind::UpperCloth,
                    VrmChainKind::Ear | VrmChainKind::Tail => super::skirt::PhysicsKind::EarsTails,
                    VrmChainKind::Hair => super::skirt::PhysicsKind::Hair,
                }
            };
            chain.center = center;
            chain.skirt_fallback = is_skirt_fallback;
            collect_subtree(&effective_roots, &exclude, covered);
            chains.push(chain);
        }
    };

    // 1. VRM 0.x: extensions.VRM.secondaryAnimation
    if let Some(sec) = v0.and_then(|v| v.get("secondaryAnimation")) {
        let mut group_bodies: Vec<Vec<usize>> = Vec::new();
        if let Some(cgroups) = sec.get("colliderGroups").and_then(|v| v.as_array()) {
            for cg in cgroups {
                let mut ids = Vec::new();
                if let Some(node) = cg.get("node").and_then(|v| v.as_u64()).map(|n| n as usize).filter(|&n| n < n_nodes) {
                    if let Some(list) = cg.get("colliders").and_then(|v| v.as_array()) {
                        for col in list {
                            let r = col.get("radius").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                            if !r.is_finite() || r <= 0.0 {
                                continue;
                            }
                            let off = col.get("offset");
                            let x = off.and_then(|o| o.get("x")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                            let y = off.and_then(|o| o.get("y")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                            let z = off.and_then(|o| o.get("z")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                            let p = Vec3::new(x, y, -z);
                            if p.is_finite() {
                                ids.push(bodies.len());
                                bodies.push((node, p, p, [r, r]));
                            }
                        }
                    }
                }
                group_bodies.push(ids);
            }
        }
        let rest_bodies = rest_bodies_from(bodies);
        if let Some(bgroups) = sec.get("boneGroups").and_then(|v| v.as_array()) {
            let mut all_v0_roots = std::collections::HashSet::<usize>::new();
            for bg in bgroups {
                let raw_bones: Vec<usize> = bg
                    .get("bones")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_u64().map(|n| n as usize))
                            .filter(|&n| n < n_nodes)
                            .collect()
                    })
                    .unwrap_or_default();
                let bset: std::collections::HashSet<usize> = raw_bones.iter().copied().collect();
                for b in raw_bones {
                    if !parents[b].is_some_and(|p| bset.contains(&p)) {
                        all_v0_roots.insert(b);
                    }
                }
            }
            for bg in bgroups {
                let raw_bones: Vec<usize> = bg
                    .get("bones")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_u64().map(|n| n as usize))
                            .filter(|&n| n < n_nodes)
                            .collect()
                    })
                    .unwrap_or_default();
                if raw_bones.is_empty() {
                    continue;
                }
                let bset: std::collections::HashSet<usize> = raw_bones.iter().copied().collect();
                let mut roots: Vec<usize> = raw_bones
                    .into_iter()
                    .filter(|&b| !parents[b].is_some_and(|p| bset.contains(&p)))
                    .collect();
                roots.sort_unstable();
                roots.dedup();
                if roots.is_empty() {
                    continue;
                }
                let stiff = bg
                    .get("stiffiness")
                    .or_else(|| bg.get("stiffness"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0) as f32;
                let drag = bg.get("dragForce").and_then(|v| v.as_f64()).unwrap_or(0.4) as f32;
                let grav = bg.get("gravityPower").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let gdir = bg.get("gravityDir").map_or(Vec3::NEG_Y, |g| {
                    Vec3::new(
                        g.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        g.get("y").and_then(|v| v.as_f64()).unwrap_or(-1.0) as f32,
                        g.get("z").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    )
                });
                let rad = bg.get("hitRadius").and_then(|v| v.as_f64()).unwrap_or(0.02) as f32;
                let center = bg
                    .get("center")
                    .and_then(|v| v.as_i64())
                    .filter(|&n| n >= 0 && (n as usize) < n_nodes)
                    .map(|n| n as usize);
                let no_extra = std::collections::HashSet::new();
                let base_cols: Vec<usize> = bg
                    .get("colliderGroups")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_u64().and_then(|i| group_bodies.get(i as usize)))
                            .flat_map(|ids| ids.iter().copied())
                            .collect()
                    })
                    .unwrap_or_default();
                let group_hint = bg.get("comment").and_then(|v| v.as_str()).unwrap_or("");
                for kind in [
                    VrmChainKind::Skirt,
                    VrmChainKind::Drape,
                    VrmChainKind::Hair,
                    VrmChainKind::Ear,
                    VrmChainKind::Tail,
                    VrmChainKind::Soft,
                ] {
                    let matching: Vec<usize> = roots
                        .iter()
                        .copied()
                        .filter(|&r| !covered.contains(&r) && classify_root(r, grav, stiff, group_hint) == kind)
                        .collect();
                    if matching.is_empty() {
                        continue;
                    }
                    if kind == VrmChainKind::Drape {
                        for zone in 0u8..3 {
                            let part: Vec<usize> = matching
                                .iter()
                                .copied()
                                .filter(|&r| {
                                    let z = if has_ancestor(r, &left_arm_ancestors) {
                                        0
                                    } else if has_ancestor(r, &right_arm_ancestors) {
                                        1
                                    } else {
                                        2
                                    };
                                    z == zone
                                })
                                .collect();
                            bind_part(kind, zone, &part, &all_v0_roots, &no_extra, center, stiff, drag, grav, gdir, rad, &base_cols, bodies, &rest_bodies, &mut covered, &mut vrm_skirt_nodes, chains);
                        }
                    } else if kind == VrmChainKind::Hair {
                        for long in [true, false] {
                            let part: Vec<usize> = matching
                                .iter()
                                .copied()
                                .filter(|&r| (neutral[r].w_axis.y - min_sub_y[r] >= 0.22) == long)
                                .collect();
                            bind_part(kind, 2, &part, &all_v0_roots, &no_extra, center, stiff, drag, grav, gdir, rad, &base_cols, bodies, &rest_bodies, &mut covered, &mut vrm_skirt_nodes, chains);
                        }
                    } else if matches!(kind, VrmChainKind::Soft | VrmChainKind::Ear) {
                        for up in [true, false] {
                            let part: Vec<usize> = matching
                                .iter()
                                .copied()
                                .filter(|&r| is_upright_root(r) == up)
                                .collect();
                            bind_part(kind, 2, &part, &all_v0_roots, &no_extra, center, stiff, drag, grav, gdir, rad, &base_cols, bodies, &rest_bodies, &mut covered, &mut vrm_skirt_nodes, chains);
                        }
                    } else {
                        bind_part(kind, 2, &matching, &all_v0_roots, &no_extra, center, stiff, drag, grav, gdir, rad, &base_cols, bodies, &rest_bodies, &mut covered, &mut vrm_skirt_nodes, chains);
                    }
                }
            }
        }
    }

    // 2. VRM 1.0: extensions.VRMC_springBone
    if chains.is_empty() && vrm_skirt_nodes.is_empty() {
        if let Some(sb) = doc.extension_value("VRMC_springBone") {
            let mut col_map: Vec<Option<usize>> = Vec::new();
            if let Some(cols) = sb.get("colliders").and_then(|v| v.as_array()) {
                for col in cols {
                    let Some(node) = col.get("node").and_then(|v| v.as_u64()).map(|n| n as usize).filter(|&n| n < n_nodes) else {
                        col_map.push(None);
                        continue;
                    };
                    let shape = col.get("shape");
                    let vec3 = |v: Option<&serde_json::Value>| -> Vec3 {
                        v.and_then(|a| a.as_array())
                            .filter(|a| a.len() == 3)
                            .map_or(Vec3::ZERO, |a| {
                                Vec3::new(
                                    a[0].as_f64().unwrap_or(0.0) as f32,
                                    a[1].as_f64().unwrap_or(0.0) as f32,
                                    a[2].as_f64().unwrap_or(0.0) as f32,
                                )
                            })
                    };
                    let parsed = if let Some(sp) = shape.and_then(|s| s.get("sphere")) {
                        let p = vec3(sp.get("offset"));
                        let r = sp.get("radius").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        (p.is_finite() && r.is_finite() && r > 0.0).then_some((p, p, r))
                    } else if let Some(cap) = shape.and_then(|s| s.get("capsule")) {
                        let a = vec3(cap.get("offset"));
                        let b = vec3(cap.get("tail"));
                        let r = cap.get("radius").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        (a.is_finite() && b.is_finite() && r.is_finite() && r > 0.0).then_some((a, b, r))
                    } else {
                        None
                    };
                    if let Some((a, b, r)) = parsed {
                        col_map.push(Some(bodies.len()));
                        bodies.push((node, a, b, [r, r]));
                    } else {
                        col_map.push(None);
                    }
                }
            }
            let mut group_bodies: Vec<Vec<usize>> = Vec::new();
            if let Some(cgroups) = sb.get("colliderGroups").and_then(|v| v.as_array()) {
                for cg in cgroups {
                    let ids = cg
                        .get("colliders")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_u64().and_then(|i| col_map.get(i as usize)).copied().flatten())
                                .collect()
                        })
                        .unwrap_or_default();
                    group_bodies.push(ids);
                }
            }
            let rest_bodies = rest_bodies_from(bodies);
            if let Some(springs) = sb.get("springs").and_then(|v| v.as_array()) {
                let all_v1_roots: std::collections::HashSet<usize> = springs
                    .iter()
                    .filter_map(|sp| {
                        sp.get("joints")
                            .and_then(|v| v.as_array())
                            .and_then(|a| a.first())
                            .and_then(|j| j.get("node"))
                            .and_then(|v| v.as_u64())
                            .map(|n| n as usize)
                            .filter(|&n| n < n_nodes)
                    })
                    .collect();
                for sp in springs {
                    let Some(joints) = sp.get("joints").and_then(|v| v.as_array()).filter(|a| !a.is_empty()) else {
                        continue;
                    };
                    let Some(root) = joints[0].get("node").and_then(|v| v.as_u64()).map(|n| n as usize).filter(|&n| n < n_nodes) else {
                        continue;
                    };
                    if covered.contains(&root) {
                        continue;
                    }
                    // VRM 1.0 spec defaults: stiffness=1.0, dragForce=0.5, gravityPower=0.0, hitRadius=0.0.
                    // Aggregate across all listed joints and exclude children outside `joints[]`.
                    let mut joint_set = std::collections::HashSet::new();
                    let (mut stiff_sum, mut drag_sum, mut grav_sum, mut rad_sum) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                    let mut gdir_sum = Vec3::ZERO;
                    let mut jcount = 0usize;
                    for j in joints {
                        if let Some(n) = j.get("node").and_then(|v| v.as_u64()).map(|n| n as usize).filter(|&n| n < n_nodes) {
                            joint_set.insert(n);
                        }
                        stiff_sum += j.get("stiffness").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                        drag_sum += j.get("dragForce").and_then(|v| v.as_f64()).unwrap_or(0.5) as f32;
                        grav_sum += j.get("gravityPower").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        rad_sum += j.get("hitRadius").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let gd = j
                            .get("gravityDir")
                            .and_then(|a| a.as_array())
                            .filter(|a| a.len() == 3)
                            .map_or(Vec3::NEG_Y, |a| {
                                Vec3::new(
                                    a[0].as_f64().unwrap_or(0.0) as f32,
                                    a[1].as_f64().unwrap_or(-1.0) as f32,
                                    a[2].as_f64().unwrap_or(0.0) as f32,
                                )
                            });
                        if gd.is_finite() {
                            gdir_sum += gd;
                        }
                        jcount += 1;
                    }
                    let inv_j = 1.0 / (jcount.max(1) as f32);
                    let stiff = stiff_sum * inv_j;
                    let drag = drag_sum * inv_j;
                    let grav = grav_sum * inv_j;
                    let gdir = (gdir_sum * inv_j).try_normalize().unwrap_or(Vec3::NEG_Y);
                    let rad = rad_sum * inv_j;
                    let center = sp
                        .get("center")
                        .and_then(|v| v.as_u64())
                        .map(|n| n as usize)
                        .filter(|&n| n < n_nodes);
                    let mut extra_exclude = std::collections::HashSet::new();
                    for &jn in &joint_set {
                        for &ch in &children[jn] {
                            if !joint_set.contains(&ch) {
                                extra_exclude.insert(ch);
                            }
                        }
                    }
                    let base_cols: Vec<usize> = sp
                        .get("colliderGroups")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_u64().and_then(|i| group_bodies.get(i as usize)))
                                .flat_map(|ids| ids.iter().copied())
                                .collect()
                        })
                        .unwrap_or_default();
                    let group_hint = sp.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let kind = classify_root(root, grav, stiff, group_hint);
                    let zone = if has_ancestor(root, &left_arm_ancestors) {
                        0
                    } else if has_ancestor(root, &right_arm_ancestors) {
                        1
                    } else {
                        2
                    };
                    bind_part(kind, zone, &[root], &all_v1_roots, &extra_exclude, center, stiff, drag, grav, gdir, rad, &base_cols, bodies, &rest_bodies, &mut covered, &mut vrm_skirt_nodes, chains);
                }
            }
        }
    }

    // 3. Auto-detect uncovered ear & tail bone chains (e.g. non-VRM GLB or VRM without spring groups for them).
    let humanoid_nodes: std::collections::HashSet<usize> = bones.values().copied().collect();
    let is_auto_ear = |n: usize| -> bool {
        !humanoid_nodes.contains(&n)
            && !covered.contains(&n)
            && has_child[n]
            && is_head_node(n)
            && is_ear_name(&node_names[n])
    };
    let is_auto_tail = |n: usize| -> bool {
        !humanoid_nodes.contains(&n)
            && !covered.contains(&n)
            && has_child[n]
            && !is_head_node(n)
            && has_ancestor(n, &torso_ancestors)
            && is_tail_name(&node_names[n])
    };
    let auto_ears: Vec<usize> = (0..n_nodes)
        .filter(|&n| is_auto_ear(n) && !parents[n].is_some_and(is_auto_ear))
        .collect();
    let auto_tails: Vec<usize> = (0..n_nodes)
        .filter(|&n| is_auto_tail(n) && !parents[n].is_some_and(is_auto_tail))
        .collect();
    if !auto_ears.is_empty() || !auto_tails.is_empty() {
        let rest_bodies = rest_bodies_from(bodies);
        let auto_all: std::collections::HashSet<usize> = auto_ears.iter().chain(&auto_tails).copied().collect();
        let no_extra = std::collections::HashSet::new();
        for up in [true, false] {
            let part: Vec<usize> = auto_ears
                .iter()
                .copied()
                .filter(|&r| !covered.contains(&r) && is_upright_root(r) == up)
                .collect();
            if !part.is_empty() {
                bind_part(
                    VrmChainKind::Ear,
                    2,
                    &part,
                    &auto_all,
                    &no_extra,
                    None,
                    0.8,
                    0.35,
                    0.0,
                    Vec3::NEG_Y,
                    0.025,
                    &[],
                    bodies,
                    &rest_bodies,
                    &mut covered,
                    &mut vrm_skirt_nodes,
                    chains,
                );
            }
        }
        let tail_part: Vec<usize> = auto_tails
            .iter()
            .copied()
            .filter(|&r| !covered.contains(&r))
            .collect();
        if !tail_part.is_empty() {
            bind_part(
                VrmChainKind::Tail,
                2,
                &tail_part,
                &auto_all,
                &no_extra,
                None,
                0.7,
                0.35,
                0.35,
                Vec3::NEG_Y,
                0.03,
                &[],
                bodies,
                &rest_bodies,
                &mut covered,
                &mut vrm_skirt_nodes,
                chains,
            );
        }
    }

    let mut skirt_colliders: Vec<usize> = auto_leg_capsules.iter().map(|&(_, id)| id).collect();
    if let Some(&pelvis_id) = auto_torso_ids.first() {
        skirt_colliders.push(pelvis_id);
    }
    VrmSpringResult {
        skirt_nodes: vrm_skirt_nodes,
        skirt_colliders,
    }
}

fn accumulate_arkit_into_vrm(
    face: &std::collections::BTreeMap<String, f32>,
    out: &mut std::collections::HashMap<String, f32>,
) {
    let mut put = |k: &str, v: f32| {
        let v = v.clamp(0., 1.);
        if v > 0.002 {
            let e = out.entry(k.to_owned()).or_insert(0.);
            *e = e.max(v);
        }
    };
    for (k, &v) in face {
        put(k, v);
    }
    let get = |k: &str| face.get(k).copied().unwrap_or(0.0);
    let bl = get("eyeBlinkLeft");
    let br = get("eyeBlinkRight");
    let sym = bl.min(br);
    put("blink", sym);
    put("blinkLeft", bl);
    put("blinkRight", br);
    let jaw = get("jawOpen");
    let funnel = get("mouthFunnel");
    let pucker = get("mouthPucker");
    let stretch = get("mouthStretchLeft").max(get("mouthStretchRight"));
    let smile = 0.5 * (get("mouthSmileLeft") + get("mouthSmileRight"));
    let cheek = 0.5 * (get("cheekSquintLeft") + get("cheekSquintRight"));
    let frown = 0.5 * (get("mouthFrownLeft") + get("mouthFrownRight"));
    let brow_down = 0.5 * (get("browDownLeft") + get("browDownRight"));
    let brow_inner = get("browInnerUp");
    let brow_outer = 0.5 * (get("browOuterUpLeft") + get("browOuterUpRight"));
    let eye_wide = 0.5 * (get("eyeWideLeft") + get("eyeWideRight"));
    let nose_sneer = 0.5 * (get("noseSneerLeft") + get("noseSneerRight"));
    // VRM mouth visemes (aa/ih/ou/ee/oh) are full mouth poses rather than additive ARKit muscles:
    // keep at most the top 2 active visemes and cap their sum <= 1.0 so lips never stack and distort.
    let mut visemes = [
        ("aa", (jaw * 1.15).clamp(0., 1.)),
        ("ou", (funnel.max(pucker) * 1.10).clamp(0., 1.)),
        ("ih", (stretch * 1.10).clamp(0., 1.)),
        (
            "oh",
            if funnel > 0.08 {
                (jaw * 0.55 + funnel * 0.65).clamp(0., 1.)
            } else {
                0.0
            },
        ),
        (
            "ee",
            if jaw > 0.08 && smile > 0.08 {
                (smile * 0.55 + jaw * 0.35).clamp(0., 1.)
            } else {
                0.0
            },
        ),
    ];
    visemes.sort_by(|a, b| b.1.total_cmp(&a.1));
    let top_sum = visemes[0].1 + visemes[1].1;
    let norm = if top_sum > 1.0 { 1.0 / top_sum } else { 1.0 };
    for &(k, v) in &visemes[..2] {
        put(k, v * norm);
    }
    put("happy", (smile * 1.15 + cheek * 0.25).clamp(0., 1.));
    put("angry", (brow_down * 1.25 + nose_sneer * 0.35).clamp(0., 1.));
    put("sad", (brow_inner * 1.20).max(frown * 1.20).clamp(0., 1.));
    put("surprised", (eye_wide * 1.25).max(brow_outer * 1.05).clamp(0., 1.));
    put("lookUp", 0.5 * (get("eyeLookUpLeft") + get("eyeLookUpRight")));
    put("lookDown", 0.5 * (get("eyeLookDownLeft") + get("eyeLookDownRight")));
    put("lookLeft", 0.5 * (get("eyeLookOutLeft") + get("eyeLookInRight")));
    put("lookRight", 0.5 * (get("eyeLookInLeft") + get("eyeLookOutRight")));
}

fn is_distorted_viseme_target(raw: &str) -> bool {
    let lo = raw.to_ascii_lowercase();
    [
        "scary", "horror", "crazy", "yandere", "terror", "creepy",
        "びっくり", "驚", "怒り", "悲し", "困る", "ジト", "じと",
    ]
    .iter()
    .any(|kw| lo.contains(kw) || raw.contains(kw))
}

fn strip_numeric_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some((head, tail)) = trimmed.split_once('.') {
        if !head.is_empty() && head.chars().all(|c| c.is_ascii_digit()) {
            return tail.trim();
        }
    }
    trimmed
}

fn strip_morph_prefixes(raw: &str) -> &str {
    let mut s = strip_numeric_prefix(raw);
    for prefix in [
        "Fcl_ALL_", "Fcl_EYE_", "Fcl_MTH_", "Fcl_BRW_", "Fcl_HA_",
        "fcl_all_", "fcl_eye_", "fcl_mth_", "fcl_brw_", "fcl_ha_",
        "vrc.v_", "vrc.", "blendShape1.", "Basis_",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
        }
    }
    s.trim()
}

fn find_fallback_morphs(
    named: &[(String, usize, usize, f32, bool)],
    aliases: &[&str],
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut seen_nodes = std::collections::HashSet::new();
    for &alias in aliases {
        for (raw, node, idx, _, _) in named {
            let norm = strip_morph_prefixes(raw);
            if (strip_numeric_prefix(raw).eq_ignore_ascii_case(alias)
                || norm.eq_ignore_ascii_case(alias))
                && seen_nodes.insert(*node)
            {
                out.push((*node, *idx));
            }
        }
        if !out.is_empty() {
            break;
        }
    }
    out
}

impl Rig {
    pub(super) fn coverage(&self, index: usize) -> Option<&super::input_mask::Coverage> {
        self.textures.get(index)?.coverage.as_ref()
    }
    pub fn open(path: &Path) -> Result<Self, String> {
        Self::open_for_window(path,false)
    }
    pub(super) fn open_for_window(path:&Path,fragments:bool)->Result<Self,String>{
        let clock=avatar_start357_probe().then(std::time::Instant::now);
        let bytes=read(path,LIMIT)?;
        avatar_start357_mark("read",clock,bytes.len());
        let clock=avatar_start357_probe().then(std::time::Instant::now);
        let rig=Self::decode_for_window(&bytes,path.parent().unwrap_or(Path::new(".")),fragments)?;
        avatar_start357_mark("total_decode",clock,bytes.len());
        Ok(rig)
    }
    #[cfg(test)]
    fn decode(bytes: &[u8], dir: &Path) -> Result<Self, String> {
        Self::decode_for_window(bytes,dir,false)
    }
    fn decode_for_window(bytes:&[u8],dir:&Path,fragments:bool)->Result<Self,String>{
        let probe=avatar_start357_probe();
        let clock=probe.then(std::time::Instant::now);
        let mut doc = crate::avatar::gltf(bytes)?;
        avatar_start357_mark("parse",clock,bytes.len());
        let setup_clock=probe.then(std::time::Instant::now);
        let mut dynamics = correctives::Dynamics::load(dir)?;
        let correctives = dynamics.bind(&doc)?;
        let twists = dynamics.bind_twists(&doc);
        // Retain original clone and validation path for zero/multiple BIN
        // declarations or absent blobs. Only opt in for audit on one BIN.
        let option_bin357=probe && std::env::var("OPENANI_QA_AVATAR_BIN357").as_deref()==Ok("1");
        #[cfg(test)] let option_bin357=START357_ARM.with(|flag|flag.get()).unwrap_or(option_bin357);
        let bin_move=probe && option_bin357
            && doc.buffers().filter(|b|matches!(b.source(),Source::Bin)).count()==1;
        let mut single_bin=if bin_move {doc.blob.take()}else{None};
        let moved_bytes=single_bin.as_ref().map_or(0,Vec::len);
        let v1 = doc.extension_value("VRMC_vrm");
        let v0 = doc.extension_value("VRM");
        let version = if v1.is_some() {
            Some("1.0")
        } else if v0.is_some() {
            Some("0.x")
        } else {
            None
        };
        let name = v1
            .and_then(|v| v.pointer("/meta/name"))
            .or_else(|| v0.and_then(|v| v.pointer("/meta/title")))
            .and_then(|v| v.as_str())
            .or_else(|| doc.default_scene().and_then(|s| s.name()))
            .map(str::to_owned);
        if doc.nodes().len() > 4096 || doc.animations().len() > 256 {
            return Err("Слишком много узлов или клипов glTF".into());
        }
        let mut buffers = Vec::new();
        let mut total = 0;
        let buffer_clock=probe.then(std::time::Instant::now);
        for buf in doc.buffers() {
            let available = LIMIT - total;
            if buf.length() > available {
                return Err("Превышен лимит буферов glTF".into());
            }
            let bytes = match buf.source() {
                Source::Bin => match single_bin.take() { Some(data)=>data,None=>doc.blob.as_ref().ok_or("В GLB отсутствует BIN")?.clone() },
                Source::Uri(uri) => uri_bytes(dir, uri, available)?,
            };
            if bytes.len() < buf.length() || bytes.len() > available {
                return Err("Размер буфера glTF не совпадает".into());
            }
            total += bytes.len();
            buffers.push(bytes);
        }
        if probe {eprintln!("AVATAR_START357 bin_move={bin_move} moved_bytes={moved_bytes}");}
        avatar_start357_mark("buffers",buffer_clock,total);
        #[cfg(test)]
        START357_WITNESS.with(|slot| {
            if let Some(trace)=slot.borrow_mut().as_mut(){
                use sha2::{Digest,Sha256};
                trace.0=moved_bytes;
                trace.1=buffers.iter().map(|buf|(buf.len(),Sha256::digest(buf).into())).collect();
            }
        });
        for v in doc.views() {
            if v.offset()
                .checked_add(v.length())
                .is_none_or(|n| n > buffers[v.buffer().index()].len())
            {
                return Err("bufferView вне буфера".into());
            }
        }
        for a in doc.accessors() {
            if a.count() > 1_000_000 {
                return Err("Слишком большой accessor".into());
            }
            if let Some(s) = a.sparse() {
                let idx = s.indices();
                let values = s.values();
                let w = idx.index_type().size();
                if s.count() > a.count()
                    || idx.offset().saturating_add(s.count() * w) > idx.view().length()
                    || values.offset().saturating_add(s.count() * a.size()) > values.view().length()
                {
                    return Err("Некорректный sparse accessor".into());
                }
                let v = idx.view();
                let begin = v.offset() + idx.offset();
                let mut last = None;
                for bytes in
                    buffers[v.buffer().index()][begin..begin + s.count() * w].chunks_exact(w)
                {
                    let mut n = [0; 4];
                    n[..w].copy_from_slice(bytes);
                    let n = u32::from_le_bytes(n) as usize;
                    if n >= a.count() || last.is_some_and(|prev| prev >= n) {
                        return Err("Некорректный sparse index".into());
                    }
                    last = Some(n);
                }
                if a.view().is_none() {
                    continue;
                }
            }
            let view = a.view().ok_or("Нет bufferView")?;
            let stride = view.stride().unwrap_or(a.size());
            let end = a
                .offset()
                .checked_add(stride.saturating_mul(a.count().saturating_sub(1)))
                .and_then(|n| n.checked_add(a.size()));
            if stride < a.size() || end.is_none_or(|v| v > view.length()) {
                return Err("Accessor вне bufferView".into());
            }
        }
        let data = |buf: gltf::Buffer<'_>| buffers.get(buf.index()).map(Vec::as_slice);
        let mut rest = vec![];
        let mut parents = vec![None; doc.nodes().len()];
        for n in doc.nodes() {
            let (t, r, s) = n.transform().decomposed();
            let (t, r, s) = (Vec3::from(t), Quat::from_array(r), Vec3::from(s));
            if !t.is_finite() || !r.is_finite() || r.length() < 1e-8 || !s.is_finite() {
                return Err("Некорректный transform".into());
            }
            rest.push(Trs {
                t,
                r: r.normalize(),
                s,
            });
            for child in n.children() {
                if parents[child.index()].replace(n.index()).is_some() {
                    return Err("У узла несколько родителей".into());
                }
            }
        }
        let mut order = Vec::with_capacity(rest.len());
        let mut stack = doc
            .nodes()
            .filter(|n| parents[n.index()].is_none())
            .collect::<Vec<_>>();
        while let Some(n) = stack.pop() {
            order.push(n.index());
            stack.extend(n.children());
        }
        if order.len() != rest.len() {
            return Err("Цикл в дереве узлов".into());
        }
        // The stack above visits each subtree in one contiguous depth-first run.
        let mut subtree = vec![0..0; order.len()];
        for (start, &node) in order.iter().enumerate() {
            subtree[node] = start..start + 1;
        }
        for &node in order.iter().rev() {
            if let Some(parent) = parents[node] {
                let end = subtree[node].end;
                subtree[parent].end = subtree[parent].end.max(end);
            }
        }
        let scene = doc
            .default_scene()
            .or_else(|| doc.scenes().next())
            .ok_or("Сцена glTF пуста")?;
        let mut visible = vec![false; rest.len()];
        let mut stack = scene.nodes().collect::<Vec<_>>();
        while let Some(n) = stack.pop() {
            if !visible[n.index()] {
                visible[n.index()] = true;
                stack.extend(n.children());
            }
        }
        let mut skins = vec![];
        for skin in doc.skins() {
            let joints = skin.joints().map(|n| n.index()).collect::<Vec<_>>();
            let inverse = skin
                .reader(data)
                .read_inverse_bind_matrices()
                .map(|m| m.map(|a| Mat4::from_cols_array_2d(&a)).collect())
                .unwrap_or_else(|| vec![Mat4::IDENTITY; joints.len()]);
            if inverse.len() != joints.len() || inverse.iter().any(|m| !m.is_finite()) {
                return Err("Некорректные inverse bind matrices".into());
            }
            skins.push(Skin { joints, inverse });
        }
        let mut parts = vec![];
        let mut weights = vec![vec![]; rest.len()];
        let mut position_cache = std::collections::HashMap::new();
        let mut normal_cache = std::collections::HashMap::new();
        let mut normal_count = 0;
        let mut normal_morph_cache = std::collections::HashMap::new();
        let mut normal_delta_count = 0;
        let mut normal_groups = std::collections::HashMap::new();
        let mut morph_cache = std::collections::HashMap::new();
        let mut delta_count = 0usize;
        let decode_vec3 = |acc: gltf::Accessor,
                           cache: &mut std::collections::HashMap<usize, Arc<[Vec3]>>,
                           used: &mut usize,
                           limit: usize|
         -> Result<Arc<[Vec3]>, String> {
            if let Some(values) = cache.get(&acc.index()) {
                return Ok(values.clone());
            }
            if acc.count() > limit - *used {
                return Err("Превышен лимит уникальных координат".into());
            }
            let id = acc.index();
            let values: Arc<[Vec3]> = gltf::accessor::Iter::<[f32; 3]>::new(acc, data)
                .ok_or("Некорректный VEC3 accessor")?
                .map(Vec3::from)
                .collect();
            if values.iter().any(|p| !p.is_finite()) {
                return Err("Нечисловые координаты glTF".into());
            }
            *used += values.len();
            cache.insert(id, values.clone());
            Ok(values)
        };
        let mut textures = vec![];
        let mut mat_textures = std::collections::HashMap::new();
        let mut lighting_maps = std::collections::HashMap::new();
        let mut fragment_materials=vec![];
        avatar_start357_mark("prepare_import",setup_clock,0);
        let mesh_clock=probe.then(std::time::Instant::now);
        let surface_profile = if fragments { super::surface_gl::surface_profile(dir)? } else { Default::default() };
        let mut alpha_masks = std::collections::HashMap::new();
        let mut pixel_budget = 64 * 1024 * 1024;
        let mut faces = 0;
        let mut vertices = 0;
        let mut groups = std::collections::HashMap::new();
        let mut skirt_paints = std::collections::HashMap::new();
        let mut arm_garment_parts = std::collections::HashSet::new();
        let mut skirt_settings = std::collections::HashMap::new();
        // Meshes the package gives cloth settings of their own, whatever their role.
        let mut own_cloths = std::collections::HashMap::new();
        let mut part_skin_hints = Vec::new();
        let mut expressions = vec![];
        let mut vrm_face = vec![];
        for n in doc.nodes().filter(|n| visible[n.index()]) {
            let Some(mesh) = n.mesh() else { continue };
            let count = mesh
                .primitives()
                .next()
                .map_or(0, |p| p.morph_targets().len());
            if count > 512 {
                return Err("Более 512 morph targets".into());
            }
            let mesh_tags = wardrobe::extras(mesh.extras())?;
            for name in Expression::named(&mesh_tags, count) {
                vrm_face.push((name.name, n.index(), name.channels[0], 1., false));
            }
            let mapped = Expression::parse(&mesh_tags, count)?;
            if !mapped.is_empty() {
                expressions.push((n.index(), mapped));
            }
            weights[n.index()] = n
                .weights()
                .or(mesh.weights())
                .map(<[f32]>::to_vec)
                .unwrap_or_else(|| vec![0.; count]);
            if weights[n.index()].len() != count
                || weights[n.index()].iter().any(|w| !w.is_finite())
            {
                return Err("Неверные начальные веса morph".into());
            }
            for p in mesh.primitives() {
                if p.mode() != Mode::Triangles {
                    return Err("Поддерживаются только треугольные примитивы glTF".into());
                }
                let r = p.reader(data);
                let positions = decode_vec3(
                    p.get(&gltf::Semantic::Positions).ok_or("Нет POSITION")?,
                    &mut position_cache,
                    &mut vertices,
                    750_000,
                )?;
                let indices: Vec<u32> = r
                    .read_indices()
                    .map(|i| i.into_u32().collect())
                    .unwrap_or_else(|| (0..positions.len() as u32).collect());
                faces += indices.len() / 3;
                if faces > LIMIT_FACES
                    || indices.len() % 3 != 0
                    || indices.iter().any(|i| *i as usize >= positions.len())
                {
                    return Err("Некорректный индекс или более 250 000 треугольников".into());
                }
                let skin = n.skin().map(|s| s.index());
                let mut influences = vec![];
                let mut extra_influences = vec![];
                if let Some(s) = skin {
                    let joints = r.read_joints(0).ok_or("Нет JOINTS_0")?.into_u16();
                    let weights = r.read_weights(0).ok_or("Нет WEIGHTS_0")?.into_f32();
                    if joints.len() != positions.len() || weights.len() != positions.len() {
                        return Err("Число skin weights не совпадает".into());
                    }
                    let extra_j: Option<Vec<[u16; 4]>> = r.read_joints(1).map(|i| i.into_u16().collect());
                    let extra_w: Option<Vec<[f32; 4]>> = r.read_weights(1).map(|i| i.into_f32().collect());
                    let has_extra = match (&extra_j, &extra_w) {
                        (None, None) => false,
                        (Some(j), Some(w)) if j.len() == positions.len() && w.len() == positions.len() => true,
                        _ => return Err("JOINTS_1 и WEIGHTS_1 должны покрывать все вершины".into()),
                    };
                    let n_joints = skins[s].joints.len();
                    for (vi, (mut j, mut w)) in joints.zip(weights).enumerate() {
                        if w.iter().any(|a| !a.is_finite() || *a < 0.)
                            || j.iter().any(|i| *i as usize >= n_joints)
                        {
                            return Err("Некорректные веса или joint".into());
                        }
                        if has_extra {
                            let j1 = extra_j.as_ref().unwrap()[vi];
                            let mut w1 = extra_w.as_ref().unwrap()[vi];
                            if w1.iter().any(|a| !a.is_finite() || *a < 0.)
                                || j1.iter().any(|i| *i as usize >= n_joints)
                            {
                                return Err("Некорректные веса или joint (set 1)".into());
                            }
                            let sum = w.iter().sum::<f32>() + w1.iter().sum::<f32>();
                            if !sum.is_finite() { return Err("Переполнение суммы весов".into()); }
                            if sum <= 0. {
                                j = [0; 4];
                                w = [1., 0., 0., 0.];
                                w1 = [0.; 4];
                            } else {
                                for v in &mut w { *v /= sum; }
                                for v in &mut w1 { *v /= sum; }
                            }
                            influences.push((j, w));
                            extra_influences.push((j1, w1));
                        } else {
                            let sum = w.iter().sum::<f32>();
                            if !sum.is_finite() { return Err("Переполнение суммы весов".into()); }
                            if sum <= 0. {
                                j = [0; 4];
                                w = [1., 0., 0., 0.];
                            } else {
                                for v in &mut w { *v /= sum; }
                            }
                            influences.push((j, w));
                        }
                    }
                }
                let mut morphs = vec![];
                if p.morph_targets().len() != count {
                    return Err("Число morph targets примитива не совпадает".into());
                }
                for target in p.morph_targets() {
                    let offsets = match target.positions() {
                        Some(acc) => {
                            decode_vec3(acc, &mut morph_cache, &mut delta_count, 12_000_000)?
                        }
                        None => Arc::default(),
                    };
                    if !offsets.is_empty() && offsets.len() != positions.len() {
                        return Err("Некорректные morph deltas".into());
                    }
                    morphs.push(offsets);
                }
                let mat = p.material();
                let mut tags = Tags::parse([
                    &wardrobe::extras(mat.extras())?,
                    &mesh_tags,
                    &wardrobe::extras(p.extras())?,
                ])?;
                if tags.role == Role::Plain && infer_hair_role(mat.name(), mesh.name()) {
                    tags.role = Role::Hair;
                } else if tags.role == Role::Plain && infer_stockings_role(mat.name(), mesh.name()) {
                    tags.role = Role::Stockings;
                }
                if tags.role == Role::Skirt && mesh.name().is_some_and(|name| {
                    let name = name.to_ascii_lowercase();
                    ["strap", "suspend", "holster", "pouch", "harness", "belt", "corset", "waistband"]
                        .iter()
                        .any(|keyword| name.contains(keyword))
                }) {
                    tags.role = Role::Garment;
                }
                let pbr = mat.pbr_metallic_roughness();
                let mut uv = vec![];
                let texture = if let Some(info) = pbr.base_color_texture() {
                    let transform = info.texture_transform();
                    let texcoord = transform
                        .as_ref()
                        .and_then(|v| v.tex_coord())
                        .unwrap_or(info.tex_coord());
                    uv = r
                        .read_tex_coords(texcoord)
                        .ok_or("Нет UV для baseColorTexture")?
                        .into_f32()
                        .map(|p| {
                            if let Some(v) = &transform {
                                let [x, y] = v.scale();
                                let [tx, ty] = v.offset();
                                let (sin, cos) = v.rotation().sin_cos();
                                egui::pos2(
                                    tx + x * p[0] * cos - y * p[1] * sin,
                                    ty + x * p[0] * sin + y * p[1] * cos,
                                )
                            } else {
                                egui::pos2(p[0], p[1])
                            }
                        })
                        .collect();
                    if uv.len() != positions.len() || uv.iter().any(|v| !v.is_finite()) {
                        return Err("Некорректные UV".into());
                    }
                    let tex = info.texture();
                    let (mode, cutoff, factor) = match mat.alpha_mode() {
                        gltf::material::AlphaMode::Opaque => (0, 0, 0),
                        gltf::material::AlphaMode::Mask => (
                            1,
                            mat.alpha_cutoff().unwrap_or(0.5).to_bits(),
                            pbr.base_color_factor()[3].to_bits(),
                        ),
                        gltf::material::AlphaMode::Blend => {
                            (2, 0, pbr.base_color_factor()[3].to_bits())
                        }
                    };
                    let key = (
                        tags.role == Role::Hair,
                        tex.source().index(),
                        tex.sampler().index(),
                        mode,
                        cutoff,
                        factor,
                    );
                    let index = if let Some(&idx) = mat_textures.get(&key) {
                        idx
                    } else {
                        let idx = textures.len();
                        textures.push(decode_texture(
                            info,
                            &mat,
                            dir,
                            &buffers,
                            &mut pixel_budget,
                            tags.role == Role::Hair,
                            fragments.then_some(&mut lighting_maps),
                        )?);
                        mat_textures.insert(key, idx);
                        idx
                    };
                    Some(index)
                } else {
                    if tags.role == Role::Stockings {
                        if let Some(coords) = r.read_tex_coords(0) {
                            let parsed: Vec<egui::Pos2> = coords
                                .into_f32()
                                .map(|p| egui::pos2(p[0], p[1]))
                                .collect();
                            if parsed.len() == positions.len() && parsed.iter().all(|v| v.is_finite()) {
                                uv = parsed;
                            }
                        }
                    }
                    None
                };
                let lighting = if fragments{
                    fragment_materials.push(super::surface_gl::load(&doc,&p,&buffers,dir,&mut lighting_maps,&mut pixel_budget,tags.role==Role::Hair,tags.role==Role::Stockings,tags.role==Role::Skirt,positions.len(), &surface_profile)?);
                    Vec::new()
                }else{super::material::load(
                    &doc,
                    &p,
                    &indices,
                    &buffers,
                    dir,
                    &mut lighting_maps,
                    &mut pixel_budget,
                )?};
                let normals = if fragments || tags.role == Role::Stockings || (!lighting.is_empty() && !mat.unlit()) {
                    let normals = p
                        .get(&gltf::Semantic::Normals)
                        .map(|acc| decode_vec3(acc, &mut normal_cache, &mut normal_count, 750_000))
                        .transpose()?
                        .unwrap_or_default();
                    if !normals.is_empty() && normals.len() != positions.len() {
                        return Err("Некорректные NORMAL".into());
                    }
                    normals
                } else {
                    Arc::default()
                };
                let mut gloss_mask = None;
                if lighting.iter().any(|s| s.spec.max_element() > 0.) {
                    if let Some(i) = texture.filter(|i| {
                        textures[*i]
                            .pixels
                            .as_ref()
                            .is_some_and(|p| p.pixels.iter().any(|c| c.a() < 255))
                    }) {
                        let mask = if let Some(&j) = alpha_masks.get(&i) {
                            j
                        } else {
                            let src = &textures[i];
                            let img = src.pixels.as_ref().unwrap();
                            if img.pixels.len() > pixel_budget {
                                return Err("Превышен лимит масок материала".into());
                            }
                            pixel_budget -= img.pixels.len();
                            let pixels = img
                                .pixels
                                .iter()
                                .map(|p| {
                                    let a = p.a();
                                    Color32::from_rgba_premultiplied(a, a, a, a)
                                })
                                .collect();
                            let tex = Texture {
                                size: [1, 1],
                                coverage: None,
                                wrap_t: src.wrap_t,
                                options: src.options,
                                handle: None,
                                pixels: Some(egui::ColorImage {
                                    size: img.size,
                                    pixels,
                                }),
                            };
                            let j = textures.len();
                            textures.push(tex);
                            alpha_masks.insert(i, j);
                            j
                        };
                        gloss_mask = Some(mask);
                    }
                }
                let [raw_r, raw_g, raw_b, alpha] = pbr.base_color_factor();
                // Fragment shading operates in sRGB space; glTF baseColorFactor is linear, so convert
                // VRM material factors (or use VRM 0.x MToon's authored sRGB _Color directly).
                let [r, g, b] = if version.is_some() {
                    let v0_srgb = v0
                        .and_then(|v| v.get("materialProperties"))
                        .and_then(|v| v.as_array())
                        .and_then(|arr| mat.index().and_then(|i| arr.get(i)))
                        .and_then(|mp| mp.pointer("/vectorProperties/_Color"))
                        .and_then(|a| a.as_array())
                        .filter(|a| a.len() >= 3)
                        .map(|a| [
                            a[0].as_f64().unwrap_or(1.0).clamp(0.0, 1.0) as f32,
                            a[1].as_f64().unwrap_or(1.0).clamp(0.0, 1.0) as f32,
                            a[2].as_f64().unwrap_or(1.0).clamp(0.0, 1.0) as f32,
                        ]);
                    v0_srgb.unwrap_or_else(|| [
                        super::surface_gl::linear_to_srgb(raw_r),
                        super::surface_gl::linear_to_srgb(raw_g),
                        super::surface_gl::linear_to_srgb(raw_b),
                    ])
                } else {
                    [raw_r, raw_g, raw_b]
                };
                let alpha =
                    if texture.is_some() || mat.alpha_mode() == gltf::material::AlphaMode::Opaque {
                        255
                    } else if mat.alpha_mode() == gltf::material::AlphaMode::Mask {
                        if alpha >= mat.alpha_cutoff().unwrap_or(0.5) {
                            255
                        } else {
                            0
                        }
                    } else {
                        (alpha * 255.) as u8
                    };
                let group_key = (
                    n.index(),
                    skin,
                    [
                        gltf::Semantic::Positions,
                        gltf::Semantic::Joints(0),
                        gltf::Semantic::Weights(0),
                        gltf::Semantic::Joints(1),
                        gltf::Semantic::Weights(1),
                    ]
                    .map(|s| p.get(&s).map(|a| a.index())),
                    p.morph_targets()
                        .map(|t| t.positions().map(|a| a.index()))
                        .collect::<Vec<_>>(),
                );
                let next = groups.len();
                let vertex_group = *groups.entry(group_key).or_insert(next);
                if tags.role == Role::Skirt {
                    if let Some((name, paint)) = mesh.name().and_then(|name| dynamics.skirts.get_key_value(name)) {
                        if paint.len() != positions.len() {
                            return Err("Разметка подвижности юбки не совпадает с мешем".into());
                        }
                        skirt_paints.insert(vertex_group, paint);
                        if let Some(settings) = dynamics.skirt_settings.get(name) {
                            if settings.anchors.as_ref().is_some_and(|a| a.is_empty() || a.iter().any(|&i| paint.get(i) != Some(&false)))
                                || settings.swing.is_some_and(|s| !s.valid()) {
                                return Err("Некорректные параметры юбки в rig-dynamics.json".into());
                            }
                            skirt_settings.insert(vertex_group, settings);
                        }
                    }
                }
                if let Some((name, shape)) = mesh.name().and_then(|name| dynamics.cloths.get_key_value(name)) {
                    if shape.paint.len() != positions.len() || !shape.fabric.valid() {
                        return Err("Разметка ткани не совпадает с мешем".into());
                    }
                    skirt_paints.insert(vertex_group, &shape.paint);
                    own_cloths.insert(vertex_group, name.as_str());
                }
                let mut normal_morphs = vec![];
                if !normals.is_empty() {
                    for target in p.morph_targets() {
                        let delta = target
                            .normals()
                            .map(|acc| {
                                decode_vec3(
                                    acc,
                                    &mut normal_morph_cache,
                                    &mut normal_delta_count,
                                    12_000_000,
                                )
                            })
                            .transpose()?
                            .unwrap_or_default();
                        if !delta.is_empty() && delta.len() != normals.len() {
                            return Err("Число morph NORMAL не совпадает с вершинами".into());
                        }
                        normal_morphs.push(delta);
                    }
                }
                let key = (
                    vertex_group,
                    normals.as_ptr() as usize,
                    normal_morphs
                        .iter()
                        .map(|v| v.as_ptr() as usize)
                        .collect::<Vec<_>>(),
                );
                let next = normal_groups.len();
                let normal_group = *normal_groups.entry(key).or_insert(next);
                if arm_stance::skirt_surface(tags.role, mesh.name()) {
                    arm_garment_parts.insert(parts.len());
                }
                part_skin_hints.push(
                    tags.role == Role::Skin
                        || (tags.role == Role::Plain && infer_skin_hint(mat.name(), mesh.name())),
                );
                parts.push(Primitive {
                    grip_passthrough: n.name().is_some_and(|name| {
                        let lo = name.to_ascii_lowercase();
                        lo.contains("bow") || lo.contains("ribbon")
                    }),
                    lighting: lighting.into(),
                    normals,
                    normal_morphs,
                    normal_group,
                    gloss_mask,
                    gloss_atlas: Arc::default(),
                    atlas: vec![],
                    vertex_group,
                    tags,
                    skin_material_rank: true_skin_material_rank(mat.name()),
                    cloth: Cloth::default(),
                    skirt_faces: Vec::new(),
                    seat_panel: Vec::new(),
                    nylon: None,
                    leg_bound: false,
                    node: n.index(),
                    skin,
                    positions,
                    indices,
                    influences: Weights(influences.into()),
                    extra_influences: Weights(extra_influences.into()),
                    color: Color32::from_rgba_unmultiplied(
                        (r * 255.) as u8,
                        (g * 255.) as u8,
                        (b * 255.) as u8,
                        alpha,
                    ),
                    texture,
                    uv,
                    morphs,
                });
            }
        }
        if fragments {
            // If a VRM/GLB has a `Role::Stockings` leg mesh with NO underlying `Role::Skin` leg mesh
            // (e.g. Miyabi.vrm where the author deleted the inner leg geometry), synthesize a real
            // stationary inner `Role::Skin` primitive using the model's actual skin material/shader
            // and offset the outer nylon shell outward by 1.2 mm so ONLY the nylon stretches & tears.
            let mut synthesized: Vec<(Primitive, super::surface_gl::Material)> = Vec::new();
            let mut next_vg = parts.iter().map(|p| p.vertex_group).max().map_or(0, |m| m + 1);
            let skin_donor = parts
                .iter()
                .enumerate()
                .filter(|&(_, sp)| sp.skin_material_rank > 0 && !sp.indices.is_empty())
                .max_by_key(|(_, sp)| (sp.skin_material_rank, sp.indices.len()))
                .map(|(si, _)| si);
            let sampled_skin = skin_donor
                .and_then(|si| {
                    fragment_materials
                        .get(si)
                        .and_then(|m| m.sample_skin_color(&lighting_maps, &parts[si].uv, &parts[si].indices))
                })
                .unwrap_or([0.97, 0.87, 0.82]);

            for pi in 0..parts.len() {
                if parts[pi].tags.role != Role::Stockings || parts[pi].indices.is_empty() {
                    continue;
                }
                let (mut y_lo, mut y_hi, mut x_lo, mut x_hi) =
                    (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
                for &idx in &parts[pi].indices {
                    if let Some(&p) = parts[pi].positions.get(idx as usize) {
                        y_lo = y_lo.min(p.y);
                        y_hi = y_hi.max(p.y);
                        x_lo = x_lo.min(p.x);
                        x_hi = x_hi.max(p.x);
                    }
                }
                let span = (y_hi - y_lo).max(1e-4);
                let band_lo = y_lo + 0.15 * span;
                let band_hi = y_lo + 0.85 * span;
                let mid_x = 0.5 * (x_lo + x_hi);
                let mut left_skin = 0usize;
                let mut right_skin = 0usize;
                for (si, sp) in parts.iter().enumerate() {
                    if si == pi || sp.tags.role != Role::Skin {
                        continue;
                    }
                    for &idx in &sp.indices {
                        if let Some(&p) = sp.positions.get(idx as usize) {
                            if p.y >= band_lo && p.y <= band_hi && p.x >= x_lo - 0.03 && p.x <= x_hi + 0.03 {
                                if p.x >= mid_x {
                                    left_skin += 1;
                                } else {
                                    right_skin += 1;
                                }
                            }
                        }
                    }
                }
                if left_skin < 90 || right_skin < 90 {
                    let Some(donor_mat) = skin_donor
                        .and_then(|si| fragment_materials.get(si))
                        .or_else(|| fragment_materials.get(pi))
                    else {
                        continue;
                    };
                    let inner_mat = donor_mat.clone_as_inner_skin(sampled_skin, parts[pi].positions.len());
                    let mut inner_tags = parts[pi].tags.clone();
                    inner_tags.role = Role::Skin;
                    let skin_c32 = Color32::from_rgb(
                        (sampled_skin[0].clamp(0., 1.) * 255.).round() as u8,
                        (sampled_skin[1].clamp(0., 1.) * 255.).round() as u8,
                        (sampled_skin[2].clamp(0., 1.) * 255.).round() as u8,
                    );
                    let inner_part = Primitive {
                        grip_passthrough: false,
                        lighting: Arc::default(),
                        normals: parts[pi].normals.clone(),
                        normal_morphs: parts[pi].normal_morphs.clone(),
                        normal_group: parts[pi].normal_group,
                        gloss_mask: None,
                        gloss_atlas: Arc::default(),
                        atlas: Vec::new(),
                        vertex_group: next_vg,
                        tags: inner_tags,
                        skin_material_rank: 3,
                        cloth: Cloth::default(),
                        skirt_faces: Vec::new(),
                        seat_panel: Vec::new(),
                        nylon: None,
                        leg_bound: true,
                        node: parts[pi].node,
                        skin: parts[pi].skin,
                        positions: parts[pi].positions.clone(),
                        indices: parts[pi].indices.clone(),
                        influences: parts[pi].influences.clone(),
                        extra_influences: parts[pi].extra_influences.clone(),
                        color: skin_c32,
                        morphs: parts[pi].morphs.clone(),
                        texture: None,
                        uv: Vec::new(),
                    };
                    next_vg += 1;
                    // Push the outer stocking shell 1.2 mm outward along its normals so it sits cleanly
                    // over the stationary inner skin leg without z-fighting.
                    if parts[pi].normals.len() == parts[pi].positions.len() {
                        let offset = 0.0012_f32;
                        let new_pos: Vec<Vec3> = parts[pi]
                            .positions
                            .iter()
                            .zip(parts[pi].normals.iter())
                            .map(|(&p, &n)| p + n.normalize_or_zero() * offset)
                            .collect();
                        parts[pi].positions = Arc::from(new_pos);
                        let shared_vg = parts
                            .iter()
                            .enumerate()
                            .any(|(j, other)| j != pi && other.vertex_group == parts[pi].vertex_group);
                        if shared_vg {
                            parts[pi].vertex_group = next_vg;
                            next_vg += 1;
                        }
                    }
                    synthesized.push((inner_part, inner_mat));
                }
            }
            for (inner_part, inner_mat) in synthesized {
                parts.push(inner_part);
                fragment_materials.push(inner_mat);
            }
        }
        let fragment_assets=if fragments{
            Some(Arc::new(super::surface_gl::Assets::new(fragment_materials,lighting_maps,super::surface_gl::Light::from_document(&doc)?)))
        }else{None};
        if faces == 0 {
            return Err("Сцена glTF не содержит треугольников".into());
        }
        avatar_start357_mark("meshes_and_materials",mesh_clock,0);
        let rig_clock=probe.then(std::time::Instant::now);
        let mut clips = vec![];
        let mut key_count = 0usize;
        for animation in doc.animations() {
            let mut tracks = vec![];
            let mut duration = 0f32;
            for ch in animation.channels() {
                if ch.sampler().interpolation() == Interpolation::CubicSpline {
                    return Err("Канал CUBICSPLINE пока не поддерживается".into());
                }
                let r = ch.reader(data);
                key_count = key_count.saturating_add(ch.sampler().input().count());
                if key_count > 500_000 {
                    return Err("Более 500 000 ключей анимации".into());
                }
                let times: Vec<_> = r.read_inputs().ok_or("Нет времени канала")?.collect();
                if times.is_empty()
                    || times.iter().any(|t| !t.is_finite() || *t < 0.)
                    || times.windows(2).any(|p| p[0] >= p[1])
                {
                    return Err("Неверное время ключа".into());
                }
                let values = match r.read_outputs().ok_or("Нет данных канала")? {
                    ReadOutputs::Translations(v) => {
                        Values::Translation(v.map(Vec3::from).collect())
                    }
                    ReadOutputs::Scales(v) => Values::Scale(v.map(Vec3::from).collect()),
                    ReadOutputs::Rotations(v) => Values::Rotation(
                        v.into_f32()
                            .map(|q| Quat::from_array(q).normalize())
                            .collect(),
                    ),
                    ReadOutputs::MorphTargetWeights(v) => {
                        if !visible[ch.target().node().index()] {
                            continue;
                        }
                        Values::Weights(v.into_f32().collect())
                    }
                };
                let valid = match &values {
                    Values::Translation(v) | Values::Scale(v) => {
                        v.len() == times.len() && v.iter().all(|v| v.is_finite())
                    }
                    Values::Rotation(v) => {
                        v.len() == times.len() && v.iter().all(|v| v.is_finite())
                    }
                    Values::Weights(v) => {
                        let width = weights[ch.target().node().index()].len();
                        width > 0
                            && v.len() == width * times.len()
                            && v.iter().all(|w| w.is_finite())
                    }
                };
                if !valid {
                    return Err("Некорректные ключи анимации".into());
                }
                duration = duration.max(*times.last().unwrap());
                tracks.push(Track {
                    node: ch.target().node().index(),
                    times,
                    values,
                    step: ch.sampler().interpolation() == Interpolation::Step,
                });
            }
            if !tracks.is_empty() {
                clips.push(Clip {
                    name: animation
                        .name()
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("Клип {}", animation.index() + 1)),
                    duration,
                    tracks,
                });
            }
        }
        let mut bones = std::collections::HashMap::new();
        let meta = wardrobe::extras(&doc.as_json().extras)?;
        let standing = meta
            .pointer("/openanimates/restingPose")
            .and_then(|v| v.as_str())
            == Some("standing");
        if version.is_none() {
            if let Some(raw) = doc.as_json().extras.as_ref() {
                let extras: serde_json::Value =
                    serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
                if let Some(map) = extras.pointer("/openanimates/humanoid") {
                    let entries = map
                        .as_object()
                        .ok_or("extras.openanimates.humanoid должен быть объектом")?;
                    for (bone, index) in entries {
                        let index = index
                            .as_u64()
                            .filter(|n| *n < rest.len() as u64)
                            .ok_or_else(|| format!("Некорректный индекс узла humanoid: {bone}"))?;
                        bones.insert(bone.clone(), index as usize);
                    }
                }
            }
        }
        if let Some(v) = doc
            .extension_value("VRMC_vrm")
            .and_then(|v| v.pointer("/humanoid/humanBones"))
            .and_then(|v| v.as_object())
        {
            for (name, bone) in v {
                if let Some(n) = bone["node"].as_u64().filter(|n| *n < rest.len() as u64) {
                    bones.insert(name.clone(), n as usize);
                }
            }
        }
        if let Some(list) = doc
            .extension_value("VRM")
            .and_then(|v| v.pointer("/humanoid/humanBones"))
            .and_then(|v| v.as_array())
        {
            for bone in list {
                if let (Some(name), Some(n)) = (
                    bone["bone"].as_str(),
                    bone["node"].as_u64().filter(|n| *n < rest.len() as u64),
                ) {
                    bones.entry(name.to_owned()).or_insert(n as usize);
                }
            }
        }
        // Name-based humanoid fallback for plain GLBs without VRM or extras.openanimates.humanoid.
        if bones.is_empty() {
            let by_low: std::collections::HashMap<String, usize> = doc
                .nodes()
                .filter_map(|n| Some((n.name()?.to_ascii_lowercase(), n.index())))
                .collect();
            for &(canon, aliases) in BONE_ALIASES {
                for &alias in aliases {
                    if let Some(&idx) = by_low.get(alias) {
                        bones.insert(canon.to_owned(), idx);
                        break;
                    }
                }
            }
        }
        let mut hit_nodes = vec![None; rest.len()];
        let n_named = vrm_face.len();
        for (node, mapped) in &expressions {
            for expr in mapped {
                for &index in &expr.channels {
                    vrm_face.push((expr.name.clone(), *node, index, 1., false));
                }
            }
        }
        let mesh_target_names: Vec<Vec<String>> = doc
            .as_json()
            .meshes
            .iter()
            .map(|m| {
                m.extras
                    .as_ref()
                    .and_then(|e| serde_json::from_str::<serde_json::Value>(e.get()).ok())
                    .and_then(|v| v["targetNames"].as_array().cloned())
                    .map(|arr| {
                        arr.into_iter()
                            .map(|v| v.as_str().unwrap_or("").to_owned())
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .collect();
        let mut bind = |name: &str, node: usize, index: usize, weight: f32, binary: bool| {
            if weights.get(node).is_some_and(|w| index < w.len()) && weight.is_finite() {
                vrm_face.push((name.to_owned(), node, index, weight.clamp(0., 1.), binary));
            }
        };
        // Parse live MustardUI body/breast sliders from `extras.openanimates.bodySliders`
        // and bind each slider synchronously across Body AND every clothing mesh that carries it.
        let mut body_sliders: Vec<BodySlider> = Vec::new();
        let mut body_slider_values: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
        if let Some(list) = meta.pointer("/openanimates/bodySliders").and_then(|v| v.as_array()) {
            for item in list {
                let Some(name) = item.get("name").and_then(|v| v.as_str()) else { continue };
                let label = item.get("label").and_then(|v| v.as_str()).unwrap_or(name).to_owned();
                let min = item.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let max = item.get("max").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                let default = (item.get("default").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32).clamp(min, max);
                let mut binds = Vec::new();
                for n in doc.nodes() {
                    let Some(mesh) = n.mesh() else { continue };
                    let Some(names) = mesh_target_names.get(mesh.index()) else { continue };
                    if let Some(idx) = names.iter().position(|tn| tn.eq_ignore_ascii_case(name)) {
                        if weights.get(n.index()).is_some_and(|w| idx < w.len()) {
                            binds.push((n.index(), idx));
                        }
                    }
                }
                if !binds.is_empty() {
                    body_slider_values.insert(name.to_owned(), default);
                    body_sliders.push(BodySlider {
                        name: name.to_owned(),
                        label,
                        default,
                        min,
                        max,
                        binds,
                    });
                }
            }
        }
        if let Some(table) = v1.and_then(|v| v.get("expressions")) {
            for group in ["preset", "custom"] {
                if let Some(expr) = table[group].as_object() {
                    for (name, map) in expr {
                        let binary = map["isBinary"].as_bool().unwrap_or(false);
                        if let Some(list) = map["morphTargetBinds"].as_array() {
                            for b in list {
                                if let (Some(n), Some(i), Some(w)) = (
                                    b["node"].as_u64(),
                                    b["index"].as_u64(),
                                    b["weight"].as_f64(),
                                ) {
                                    bind(name, n as usize, i as usize, w as f32, binary);
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(groups) = v0
            .and_then(|v| v.pointer("/blendShapeMaster/blendShapeGroups"))
            .and_then(|v| v.as_array())
        {
            for group in groups {
                let preset = group["presetName"].as_str().unwrap_or("");
                let preset_low = preset.to_ascii_lowercase();
                let binary = group["isBinary"].as_bool().unwrap_or(false);
                let name = match preset_low.as_str() {
                    "joy" => "happy",
                    "sorrow" => "sad",
                    "fun" => "relaxed",
                    "blink_l" => "blinkLeft",
                    "blink_r" => "blinkRight",
                    "lookup" => "lookUp",
                    "lookdown" => "lookDown",
                    "lookleft" => "lookLeft",
                    "lookright" => "lookRight",
                    "a" => "aa",
                    "i" => "ih",
                    "u" => "ou",
                    "e" => "ee",
                    "o" => "oh",
                    "unknown" | "" => group["name"].as_str().unwrap_or(""),
                    _ => preset,
                };
                let is_viseme = matches!(name, "aa" | "ih" | "ou" | "ee" | "oh");
                if let Some(list) = group["binds"].as_array() {
                    for b in list {
                        if let (Some(m), Some(i), Some(w)) = (
                            b["mesh"].as_u64(),
                            b["index"].as_u64(),
                            b["weight"].as_f64(),
                        ) {
                            let target_name = mesh_target_names
                                .get(m as usize)
                                .and_then(|names| names.get(i as usize))
                                .map(String::as_str)
                                .unwrap_or("");
                            if is_viseme && is_distorted_viseme_target(target_name) {
                                continue;
                            }
                            for n in doc
                                .nodes()
                                .filter(|n| n.mesh().is_some_and(|mesh| mesh.index() == m as usize))
                            {
                                bind(name, n.index(), i as usize, (w / 100.) as f32, binary);
                            }
                        }
                    }
                }
            }
        }
        // Complete missing standard expressions from multilingual MMD/VRM/Blender targetNames
        // for ALL models (VRM, converted .blend, and raw .glb), binding across all matching meshes
        // so face, eyelashes, eyebrows, and teeth animate together without detaching.
        {
            let named_snapshot: Vec<_> = vrm_face[..n_named].to_vec();
            let fallbacks: &[(&str, &[&str])] = &[
                ("blink", &["まばたき", "blink", "eye_close", "close", "eyes_closed"]),
                ("blinkLeft", &["ウィンク２", "ウィンク", "wink_l", "blink_l", "close_l", "eyeblinkleft"]),
                ("blinkRight", &["ウィンク２右", "ウィンク右", "wink_r", "blink_r", "close_r", "eyeblinkright"]),
                ("happy", &["にこり", "にこり口", "笑い口", "にっこり", "笑い", "smile", "joy", "happy", "fun"]),
                ("angry", &["怒り", "怒り目", "angry", "anger"]),
                ("sad", &["困る", "悲しむ", "sad", "sorrow"]),
                ("surprised", &["びっくり", "驚き", "surprised", "surprise"]),
                ("blush", &["照れ", "赤面", "blush", "shy"]),
                ("aa", &["viseme_a", "あ", "aa", "a"]),
                ("ih", &["viseme_i", "い", "ih", "i"]),
                ("ou", &["viseme_u", "う", "ou", "u"]),
                ("ee", &["viseme_e", "え", "ee", "e"]),
                ("oh", &["viseme_o", "お", "oh", "o"]),
            ];
            for &(preset, aliases) in fallbacks {
                let already = vrm_face[n_named..].iter().any(|(n, ..)| n.eq_ignore_ascii_case(preset));
                if !already {
                    for (node, idx) in find_fallback_morphs(&named_snapshot, aliases) {
                        if weights.get(node).is_some_and(|w| idx < w.len()) {
                            vrm_face.push((preset.to_owned(), node, idx, 1.0, false));
                        }
                    }
                }
            }
        }
        // Read VRM eye bone rotation limits (firstPerson / VRMC_vrm.lookAt) so anime eyes never
        // over-rotate behind the face mesh.
        let eye_limits = if let Some(v) = v1.and_then(|v| v.get("lookAt")) {
            let deg = |ptr: &str, fallback: f32| {
                v.pointer(ptr)
                    .and_then(|x| x.as_f64())
                    .map(|d| (d as f32).clamp(3.0, 22.0).to_radians())
                    .unwrap_or(fallback.to_radians())
            };
            let yaw = deg("/rangeMapHorizontalOuter/outputScale", 10.0)
                .min(deg("/rangeMapHorizontalInner/outputScale", 10.0));
            [
                yaw,
                deg("/rangeMapVerticalUp/outputScale", 8.0),
                deg("/rangeMapVerticalDown/outputScale", 10.0),
            ]
        } else if let Some(fp) = v0.and_then(|v| v.get("firstPerson")) {
            let deg = |key: &str, fallback: f32| {
                fp.get(key)
                    .and_then(|m| m.get("yRange"))
                    .and_then(|x| x.as_f64())
                    .map(|d| (d as f32).clamp(3.0, 22.0).to_radians())
                    .unwrap_or(fallback.to_radians())
            };
            let yaw = deg("lookAtHorizontalOuter", 10.0).min(deg("lookAtHorizontalInner", 10.0));
            [
                yaw,
                deg("lookAtVerticalUp", 8.0),
                deg("lookAtVerticalDown", 10.0),
            ]
        } else {
            [0.42, 0.26, 0.34]
        };
        let speech_bindings = std::array::from_fn(|slot| {
            let explicit: Vec<_> = expressions
                .iter()
                .flat_map(|(n, list)| {
                    list.iter()
                        .filter(move |e| super::articulation::channel(&e.name) == Some(slot))
                        .flat_map(move |e| e.channels.iter().map(move |&i| (*n, i, 1.)))
                })
                .collect();
            if !explicit.is_empty() {
                return explicit;
            }
            let from = |entries: &[(String, usize, usize, f32, bool)]| {
                entries
                    .iter()
                    .filter(|(name, ..)| super::articulation::channel(name) == Some(slot))
                    .map(|(_, n, i, w, _)| (*n, *i, *w))
                    .collect::<Vec<_>>()
            };
            let preset = from(&vrm_face[n_named..]);
            if preset.is_empty() {
                from(&vrm_face[..n_named])
            } else {
                preset
            }
        });
        // If explicit VRM presets were loaded, drop raw targetNames that collide with a preset name
        // so one logical expression never double-drives two different morph targets.
        if vrm_face.len() > n_named {
            let preset_names: std::collections::HashSet<String> = vrm_face[n_named..]
                .iter()
                .map(|(name, ..)| name.clone())
                .collect();
            let mut idx = 0usize;
            vrm_face.retain(|(name, ..)| {
                let keep = idx >= n_named || !preset_names.contains(name);
                idx += 1;
                keep
            });
        }
        let node_names: Vec<_> = doc.nodes().map(|n| n.name().unwrap_or("")).collect();
        #[cfg(feature="packages")]
        let motion_paths={
            // Unity bindings are relative to the Animator. Index unambiguous
            // suffixes as well as the full path, suppressing collisions.
            let mut paths=std::collections::HashMap::new();
            let mut budget=8*1024*1024;
            for (i,&leaf) in node_names.iter().enumerate() {
                if leaf.is_empty() || leaf.len()>512 {continue;}
                let mut key=leaf.to_owned();
                let mut parent=parents[i];
                for _ in 0..64 {
                    if key.len()>1024 || key.len()>budget {break;}
                    budget-=key.len();
                    paths.entry(super::dance::path_hash(&key))
                        .and_modify(|v|if *v!=i {*v=usize::MAX}).or_insert(i);
                    let Some(p)=parent else {break;};
                    if node_names[p].len()>512 {break;}
                    if !node_names[p].is_empty() {key=format!("{}/{}",node_names[p],key);}
                    parent=parents[p];
                }
                if budget==0 {break;}
            }
            paths.retain(|_,i|*i!=usize::MAX);
            paths
        };
        let mut torso = std::collections::HashSet::new();
        if let Some(&hips) = bones.get("hips") {
            let mut spine = bones.get("upperChest").or_else(|| bones.get("chest")).or_else(|| bones.get("spine")).copied();
            while let Some(node) = spine {
                if !torso.insert(node) || node == hips { break; }
                spine = parents[node];
            }
        }
        for name in ["leftShoulder", "rightShoulder"] {
            if let Some(&idx) = bones.get(name) {
                torso.insert(idx);
            }
        }
        let humanoid_core: std::collections::HashSet<usize> = bones.values().copied().collect();
        let mut non_torso_subtree = vec![false; order.len().max(node_names.len())];
        for name in [
            "leftUpperArm", "leftLowerArm", "leftHand",
            "rightUpperArm", "rightLowerArm", "rightHand",
            "leftUpperLeg", "leftLowerLeg", "leftFoot", "leftToes",
            "rightUpperLeg", "rightLowerLeg", "rightFoot", "rightToes",
            "neck", "head", "jaw", "leftEye", "rightEye",
        ] {
            if let Some(&idx) = bones.get(name) {
                if idx < non_torso_subtree.len() {
                    non_torso_subtree[idx] = true;
                }
            }
        }
        for &n in &order {
            if !humanoid_core.contains(&n) && is_lower_garment_name(node_names[n]) {
                non_torso_subtree[n] = true;
            }
            if let Some(p) = parents[n] {
                if non_torso_subtree[p] && !torso.contains(&n) {
                    non_torso_subtree[n] = true;
                }
            }
        }
        for &n in &order {
            let primary = [
                ("head", Target::Head),
                ("leftHand", Target::LeftHand),
                ("rightHand", Target::RightHand),
                ("leftFoot", Target::LeftFoot),
                ("rightFoot", Target::RightFoot),
            ]
            .into_iter()
            .find_map(|(name, target)| (bones.get(name) == Some(&n)).then_some(target));
            let is_humanoid_core = humanoid_core.contains(&n);
            let chest = (!is_humanoid_core)
                .then(|| detect_breast_bone(node_names[n]))
                .flatten();
            // Inherit fingers, toes, secondary chest bones, and torso/upper-garment chains
            // (excluding limbs, neck/head, and lower-skirt chains), without tagging garment chains
            // parented under chest/breast bones (e.g. Mita.vrm Sweater f 3 L/R) as Breast.
            let inherited = parents[n]
                .and_then(|p| hit_nodes[p])
                .and_then(|t| match t {
                    Target::Torso if non_torso_subtree[n] => None,
                    Target::Breast { .. } if is_garment_bone_name(node_names[n]) => {
                        (!non_torso_subtree[n]).then_some(Target::Torso)
                    }
                    other => Some(other),
                });
            hit_nodes[n] = primary.or(chest).or(inherited).or_else(|| torso.contains(&n).then_some(Target::Torso));
        }
        // Leg attachments follow the legs over a ledge. Only plain ones also block nylon.
        let leg_nodes: std::collections::HashSet<usize> = [
            "leftUpperLeg",
            "rightUpperLeg",
            "leftLowerLeg",
            "rightLowerLeg",
        ]
        .into_iter()
        .filter_map(|name| bones.get(name).copied())
        .collect();
        if !leg_nodes.is_empty() {
            for part in &mut parts {
                if !matches!(part.tags.role, Role::Plain | Role::Garment) {
                    continue;
                }
                let Some(s) = part.skin else { continue };
                let leg_slots: std::collections::HashSet<u16> = skins[s]
                    .joints
                    .iter()
                    .enumerate()
                    .filter_map(|(slot, joint)| {
                        let mut cur = Some(*joint);
                        while let Some(node) = cur {
                            if leg_nodes.contains(&node) {
                                return u16::try_from(slot).ok();
                            }
                            cur = parents[node];
                        }
                        None
                    })
                    .collect();
                // VRM primitives can share the entire mesh's JOINTS/WEIGHTS buffers.
                if !leg_slots.is_empty() && !part.influences.is_empty()
                    && part.indices.iter().any(|&i| part.joint_weights(i as usize)
                        .any(|(slot,wt)| wt>0.2 && leg_slots.contains(&slot)))
                {
                    part.leg_bound = true;
                }
            }
        }
        let contact359_route_mode=if cfg!(feature="room-dev") && fragments
            && std::env::var("OPENANI_QA_ROUTE115").as_deref()==Ok("1")
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var_os("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Some(std::ffi::OsStr::new("1920x1080")){
            let requested=match std::env::var("OPENANI_QA_CONTACT359").as_deref(){Ok("control")=>1,Ok("fast")=>2,_=>0};
            if requested!=0 {
                use sha2::{Digest,Sha256};
                let sha=format!("{:x}",Sha256::digest(bytes));
                if sha=="2beda71e96e97e4bc146d9dd5cd7c5c09f7ab8dc50c9b3b0212982754c320fc8" {
                    eprintln!("CONTACT359_ROUTE accepted mode={requested} sha256={sha}");
                    requested
                } else {
                    eprintln!("CONTACT359_ROUTE unmatched actor sha256={sha}");
                    0
                }
            } else {0}
        } else {0};
        // The immutable source lease is issued only for the accepted Miyabi
        // asset and actual private 1080p passive route. No profile modification,
        // no other avatar, no ordinary operation when off.
        #[cfg(any(test,feature="room-dev"))]
        let (partpack370_mode,partpack370_generation)=if cfg!(feature="room-dev") && fragments
            && std::env::var("OPENANI_QA_ROUTE115").as_deref()==Ok("1")
            && std::env::var("OPENANI_QA_ROUTE_PASSIVE360").as_deref()==Ok("1")
            && std::env::var("OPENANI_QA_TOOLWINDOW362").as_deref()==Ok("1")
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var("OPENANI_QA_PACKFAST281").as_deref()==Ok("1")
            && std::env::var("OPENANI_QA_AVATAR_CPU271").as_deref()==Ok("1")
            && std::env::var_os("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Some(std::ffi::OsStr::new("1920x1080"))
        {
            let requested=match std::env::var("OPENANI_QA_PARTPACK370").as_deref(){
                Ok("control")=>1,Ok("fast")=>2,Ok("verify")=>3,Ok("legacy_verify")=>4,_=>0
            };
            if requested!=0{
                use sha2::{Digest,Sha256};
                let sha=format!("{:x}",Sha256::digest(bytes));
                if sha=="2beda71e96e97e4bc146d9dd5cd7c5c09f7ab8dc50c9b3b0212982754c320fc8"{
                    static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
                    let gen=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                    assert_ne!(gen,0,"PartPack370 generation exhausted");
                    eprintln!("PARTPACK370_ROUTE mode={requested} generation={gen} sha256={sha}");
                    (requested,gen)
                }else{
                    eprintln!("PARTPACK370_ROUTE unmatched actor sha256={sha}");
                    (0,0)
                }
            }else{(0,0)}
        }else if cfg!(feature="room-dev") && fragments && pack494_actor_mode()!=0 {
            // Exact same pinned immutable Miyabi source; no change whatsoever
            // to FaceEmit386, skinning, animation cadence or profile.
            use sha2::{Digest,Sha256};
            let sha=format!("{:x}",Sha256::digest(bytes));
            if sha=="2beda71e96e97e4bc146d9dd5cd7c5c09f7ab8dc50c9b3b0212982754c320fc8"{
                static NEXT494:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
                let generation=NEXT494.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                let mode=pack494_actor_mode();if generation==0{(0,0)}else{
                    eprintln!("PACK494 actor pinned mode={mode} generation={generation} sha256={sha}");(mode,generation)
                }
            }else{eprintln!("PACK494 actor fallback unmatched immutable source");(0,0)}
        }else if cfg!(feature="room-dev") && fragments && partpack_normal_mode385()!=0 {
            let requested=partpack_normal_mode385();
            use sha2::{Digest,Sha256};
            let sha=format!("{:x}",Sha256::digest(bytes));
            if sha=="2beda71e96e97e4bc146d9dd5cd7c5c09f7ab8dc50c9b3b0212982754c320fc8"{
                static NEXT_NORMAL385:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
                let gen=NEXT_NORMAL385.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                assert_ne!(gen,0,"PartPack385 generation exhausted");
                eprintln!("PARTPACK385_PREVIEW mode={requested} generation={gen} sha256={sha} legacy_reference=0");
                (requested,gen)
            }else{(0,0)}
        }else{(0,0)};
        #[cfg(all(not(test),feature="room-dev"))]
        let normal_face_emit386=if fragments {
            let requested=normal_face_request386();
            if requested!=0 {
                use sha2::{Digest,Sha256};
                let sha=format!("{:x}",Sha256::digest(bytes));
                if sha=="2beda71e96e97e4bc146d9dd5cd7c5c09f7ab8dc50c9b3b0212982754c320fc8" {
                    eprintln!("FACE_EMIT386_PREVIEW asset_match mode={requested} sha256={sha}");
                    requested
                }else{0}
            }else{0}
        }else{0};
        let mut rig = Self {
            resident502_near:false,
            resident510_defer:false,
            resident526_ready:false,
            contact359_route_mode,
            #[cfg(all(not(test),feature="room-dev"))] normal_face_emit386,
            #[cfg(any(test,feature="room-dev"))] partpack370_mode,
            #[cfg(any(test,feature="room-dev"))] partpack370_generation,
            fragments:fragment_assets,
            gpu_skin: None,
            hit_groups: (0..parts.iter().map(|p| p.vertex_group + 1).max().unwrap_or(0))
                .map(|_| std::sync::OnceLock::new()).collect(),
            live_pose:None,
            live_blend: 1.0,
            live_weight_shift: 0.0,
            live_step_mix: 0.0,
            live_support: 0.0,
            room_pose: None,
            #[cfg(feature="desktop")]
            interaction:None,
            rest_ankles: [None;2],
            warmup: None,
            to_tpose: Default::default(),
            rest_rotations:vec![],
            humanoid: None,
            single_page: None,
            speech: Default::default(),
            speech_bindings,
            pages: vec![],
            headless_texture_ids: false,
            hands: vec![],
            vrm_face,
            eye_limits,
            standing,
            arm_garments: Vec::new(),
            bound: false,
            expressions,
            unique_positions: vertices,
            unique_morph_positions: delta_count,
            name,
            version,
            basis: if version == Some("0.x") {
                Mat4::from_rotation_y(std::f32::consts::PI)
            } else {
                Mat4::IDENTITY
            },
            rest,
            parents,
            order,
            subtree,
            skins,
            parts,
            weights,
            textures,
            clips,
            bones,
            #[cfg(feature="packages")]
            motion_paths,
            hit_nodes,
            center: Vec3::ZERO,
            rest_hips: Vec3::ZERO,
            rest_torso:0.635,
            rest_head:None,
            selfie:None,
            turn_pivots: [Vec3::ZERO; 2],
            scale: 1.,
            ground_y: 0.,
            correctives,
            twists,
            skirts: Default::default(),
            bodies: Vec::new(),
            original_bodies: Vec::new(),
            fabric: Default::default(),
            fabrics: Default::default(),
            chains: Vec::new(),
            original_chains: Vec::new(),
            garment_fit: Default::default(),
            panel_edges: Default::default(),
            acts: Default::default(),
            act: None,
            knock_time: None,
            hide_shadow: false,
            ledge_window: None,
            dance_index: None,
            look: None,
            launch_left: None,
            body_sliders,
            body_slider_values,
        };
        rig.rest_rotations = vec![Quat::IDENTITY; rig.rest.len()];
        let root_rotation = rig.basis.to_scale_rotation_translation().1;
        for &n in &rig.order {
            rig.rest_rotations[n] = rig.parents[n].map_or(root_rotation, |p| rig.rest_rotations[p]) * rig.rest[n].r;
        }
        let model = rig.frame(None, &Companion::default(), None);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for p in model.faces.iter().flat_map(|f| f.vertices) {
            if !p.is_finite() {
                return Err("Некорректная геометрия после skinning".into());
            }
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let extent = (hi - lo).max_element();
        if !extent.is_finite() || extent < 1e-8 {
            return Err("Нулевой размер модели".into());
        }
        // Normalize screen scale against anatomical head-to-feet height so models without tall
        // animal ears/headgear (e.g. Ryuko) don't launch 15–17% larger than models with ears (Miyabi).
        let neutral_pre = rig.world(&rig.rest);
        rig.rest_ankles = ["leftFoot","rightFoot"].map(|name| rig.bones.get(name).map(|&i| neutral_pre[i]));
        let anatomical = rig
            .bones
            .get("head")
            .map(|&n| (neutral_pre[n].w_axis.y - lo.y) * 1.26)
            .filter(|v| v.is_finite() && *v > 0.2)
            .unwrap_or(extent);
        let norm_extent = extent.max(anatomical);
        rig.center = (hi + lo) * 0.5;
        rig.rest_hips = rig
            .bones
            .get("hips")
            .map_or(rig.center, |&hips| neutral_pre[hips].w_axis.truncate());
        rig.scale = 2. / norm_extent;
        if let Some(&head)=rig.bones.get("head") {
            rig.rest_head=Some(neutral_pre[head].w_axis.truncate());
            rig.rest_torso=(neutral_pre[head].w_axis.y-rig.rest_hips.y).clamp(0.38,0.92);
        }
        rig.turn_pivots = [("leftToes", "leftFoot"), ("rightToes", "rightFoot")].map(|(toe, foot)| {
            rig.bones.get(toe).or_else(|| rig.bones.get(foot))
                .map_or(Vec3::ZERO, |&i| rig.scaled(neutral_pre[i].w_axis.truncate()) * 0.45)
        });
        rig.ground_y = model.soles.into_iter().flatten().reduce(f32::min).unwrap_or(lo.y);
        rig.humanoid = rig.as_humanoid();
        if let Some(a)=rig.fragments.as_mut().and_then(Arc::get_mut){
            a.normalize_light(rig.basis,rig.center,rig.scale);
        }
        let neutral = rig.world(&rig.rest);
        rig.to_tpose = intro::compute_to_tpose(&rig, &neutral);
        correctives::Dynamics::prepare_twists(
            &mut rig.twists,
            &rig.bones,
            &node_names,
            &rig.parents,
            &neutral,
        );
        // A sleeve can follow either the proximal arm joint or its `.001` split segment.
        // Keep those joints from rolling differentially at the biceps and cuff seams.
        rig.twists.retain(|tw| {
            let source = Some(tw.source());
            let proximal = if rig.bones.get("leftUpperArm").copied() == source
                || rig.bones.get("rightUpperArm").copied() == source
            {
                source
            } else if rig.bones.get("leftHand").copied() == source {
                rig.bones.get("leftLowerArm").copied()
            } else if rig.bones.get("rightHand").copied() == source {
                rig.bones.get("rightLowerArm").copied()
            } else {
                return true;
            };
            let targets: Vec<usize> = tw.target_nodes().collect();
            let has_arm_covering = rig.parts.iter().any(|part| {
                if part.tags.role == Role::Skin {
                    return false;
                }
                let Some(s) = part.skin else { return false };
                let skin = &rig.skins[s];
                let mut hits = 0;
                for vi in 0..part.influences.len() {
                    if part.joint_weights(vi).any(|(slot, wt)| {
                        wt > 0.
                            && skin.joints.get(slot as usize).is_some_and(|&joint| {
                                Some(joint) == proximal || targets.contains(&joint)
                            })
                    }) {
                        // Count each vertex once, even when it blends the two segments.
                        hits += 1;
                        if hits >= 10 {
                            return true;
                        }
                    }
                }
                false
            });
            if has_arm_covering {
                return false;
            }
            true
        });
        // Refine breast side geometrically when a breast bone had no explicit L/R token in its name,
        // and auto-enable relaxed standing arms for VRM models authored in T-pose.
        for &n in &rig.order {
            if matches!(rig.hit_nodes[n], Some(Target::Breast { .. }))
                && !rig.parents[n].is_some_and(|p| matches!(rig.hit_nodes[p], Some(Target::Breast { .. })))
                && breast_side_from_name(node_names[n]).is_none()
            {
                let left = neutral[n].w_axis.x >= 0.;
                rig.hit_nodes[n] = Some(Target::Breast { left });
            } else if let Some(parent_breast) = rig.parents[n]
                .and_then(|p| rig.hit_nodes[p])
                .filter(|t| matches!(t, Target::Breast { .. }))
            {
                if matches!(rig.hit_nodes[n], Some(Target::Breast { .. })) {
                    rig.hit_nodes[n] = Some(parent_breast);
                }
            }
        }
        // The import bounds probe ran before the final left/right hit mapping.
        for targets in &mut rig.hit_groups { targets.take(); }
        if rig.version.is_some() && meta.pointer("/openanimates/restingPose").is_none() {
            let tpose_arm = |upper: &str, lower: &str| {
                let (&u, &l) = (rig.bones.get(upper)?, rig.bones.get(lower)?);
                let dir = (neutral[l].w_axis.truncate() - neutral[u].w_axis.truncate()).try_normalize()?;
                Some(dir.dot(Vec3::NEG_Y) < 0.5)
            };
            if tpose_arm("leftUpperArm", "leftLowerArm") == Some(true)
                && tpose_arm("rightUpperArm", "rightLowerArm") == Some(true)
            {
                rig.standing = true;
            }
        }
        let by_name: std::collections::HashMap<&str, usize> = doc
            .nodes()
            .filter_map(|n| Some((n.name()?, n.index())))
            .collect();
        {
            let nodes = by_name.iter().map(|(name, node)| ((*name).to_owned(), *node)).collect();
            // A morph target answers to its own name and to the part after the last dot.
            let mut morphs = std::collections::HashMap::<String, Vec<(usize, usize)>>::new();
            for node in doc.nodes() {
                let Some(mesh) = node.mesh() else { continue };
                let Some(names) = doc.as_json().meshes[mesh.index()].extras.as_ref()
                    .and_then(|extras| serde_json::from_str::<serde_json::Value>(extras.get()).ok())
                    .and_then(|extras| extras["targetNames"].as_array().cloned())
                else { continue };
                for (index, name) in names.iter().filter_map(|name| name.as_str()).enumerate() {
                    morphs.entry(name.rsplit('.').next().unwrap_or(name).to_owned()).or_default().push((node.index(), index));
                }
            }
            rig.acts = act::Act::load(dir, &nodes, &morphs);
        }
        let mut body_ids = std::collections::HashMap::new();
        for (name, shape) in &dynamics.colliders {
            let Some(&node) = by_name.get(shape.bone.as_str()) else {
                continue;
            };
            let (a, b) = (Vec3::from_array(shape.a), Vec3::from_array(shape.b));
            if !a.is_finite()
                || !b.is_finite()
                || shape.radius.iter().any(|r| !r.is_finite() || *r < 0.)
            {
                return Err(format!("Некорректный коллайдер ткани {name}"));
            }
            body_ids.insert(name.as_str(), rig.bodies.len());
            rig.bodies.push((node, a, b, shape.radius));
        }
        let listed = |names: &[String]| -> Vec<usize> {
            names
                .iter()
                .filter_map(|name| body_ids.get(name.as_str()).copied())
                .collect()
        };
        let fabric = dynamics.cloth.clone().unwrap_or_default();
        if !fabric.valid() || dynamics.chains.iter().any(|chain| !chain.fabric.valid()) {
            return Err("Некорректные параметры ткани в rig-dynamics.json".into());
        }
        let rest_bodies = rig.posed_bodies(&neutral);
        let fabric_bodies = listed(&fabric.colliders);
        // The skirt is bound in the normalized space the model is drawn in.
        let skirt_bodies: Vec<wardrobe::LegContact> = fabric_bodies
            .iter()
            .map(|&i| rig.normalized_body(rest_bodies[i]))
            .collect();
        rig.fabric = (fabric, fabric_bodies);
        let had_authored_chains = !dynamics.chains.is_empty();
        let filter_dead_chains = rig.parts.iter().any(|p| p.skin.is_some());
        let active_chain_ancestors = if filter_dead_chains {
            let mut used = std::collections::HashSet::new();
            for part in &rig.parts {
                if let Some(s) = part.skin {
                    let skin = &rig.skins[s];
                    for &(joints, weights) in part.influences.iter().chain(&part.extra_influences) {
                        for (slot, wt) in joints.into_iter().zip(weights) {
                            if wt > 1e-4 {
                                if let Some(&joint) = skin.joints.get(slot as usize) {
                                    used.insert(joint);
                                }
                            }
                        }
                    }
                } else {
                    used.insert(part.node);
                }
            }
            let mut ancestors = std::collections::HashSet::new();
            for node in used {
                for anc in std::iter::successors(Some(node), |&n| rig.parents[n]) {
                    if !ancestors.insert(anc) {
                        break;
                    }
                }
            }
            ancestors
        } else {
            std::collections::HashSet::new()
        };
        for shape in &dynamics.chains {
            let mut tips = std::collections::HashMap::new();
            for (name, &local) in &shape.tips {
                let local = Vec3::from_array(local);
                if !local.is_finite() || local.length_squared() < 1e-12 {
                    return Err(format!("Некорректный конец кости {name} в rig-dynamics.json"));
                }
                if let Some(&node) = by_name.get(name.as_str()) {
                    tips.insert(node, local);
                }
            }
            let roots: Vec<usize> = shape
                .roots
                .iter()
                .filter_map(|name| by_name.get(name.as_str()).copied())
                .filter(|r| !filter_dead_chains || active_chain_ancestors.contains(r))
                .collect();
            if let Some(mut chain) = super::skirt::Chain::bind(
                &roots,
                &tips,
                &rig.parents,
                &rig.order,
                &neutral,
                shape.fabric.clone(),
                listed(&shape.fabric.colliders),
                &rest_bodies,
            ) {
                let has_head_root = roots.iter().any(|&r| {
                    matches!(rig.hit_nodes[r], Some(Target::Head))
                        || std::iter::successors(rig.parents[r], |&p| rig.parents[p]).any(|p| {
                            rig.bones.get("head") == Some(&p) || rig.bones.get("neck") == Some(&p)
                        })
                });
                let has_lower_ancestor = roots.iter().any(|&r| {
                    std::iter::successors(Some(r), |&p| rig.parents[p])
                        .any(|p| is_lower_garment_name(node_names[p]))
                });
                let explicit_kind = shape.kind.as_deref().and_then(|k| {
                    match k.trim().to_ascii_lowercase().as_str() {
                        "hair" => Some(super::skirt::PhysicsKind::Hair),
                        "upper_cloth" | "uppercloth" => Some(super::skirt::PhysicsKind::UpperCloth),
                        "lower_cloth" | "lowercloth" | "skirt" => Some(super::skirt::PhysicsKind::LowerCloth),
                        "breast" | "breasts" => Some(super::skirt::PhysicsKind::Breasts),
                        "ears_tails" | "earstails" | "ear" | "tail" => Some(super::skirt::PhysicsKind::EarsTails),
                        _ => None,
                    }
                });
                chain.kind = explicit_kind.unwrap_or_else(|| if roots.iter().any(|&r| {
                    matches!(rig.hit_nodes[r], Some(Target::Breast { .. }))
                        || detect_breast_bone(&node_names[r]).is_some()
                }) {
                    super::skirt::PhysicsKind::Breasts
                } else if roots.iter().any(|&r| is_ear_name(node_names[r]))
                    || (!has_head_root && roots.iter().any(|&r| is_tail_name(node_names[r])))
                {
                    super::skirt::PhysicsKind::EarsTails
                } else if has_head_root || roots.iter().any(|&r| is_hair_bone_name(node_names[r])) {
                    super::skirt::PhysicsKind::Hair
                } else if has_lower_ancestor
                    || roots.iter().any(|&r| is_lower_garment_name(node_names[r]))
                {
                    super::skirt::PhysicsKind::LowerCloth
                } else {
                    super::skirt::PhysicsKind::UpperCloth
                });
                if chain.kind == super::skirt::PhysicsKind::UpperCloth
                    && shape.fabric.restoration[0] < 0.78
                    && roots.iter().any(|&r| {
                        let n = node_names[r];
                        let lo = n.to_lowercase();
                        [
                            "cape", "cloak", "haori", "coat", "jacket", "sleeve", "cuff", "majia",
                            "披", "振袖", "袖", "馬甲", "马甲", "плащ", "накидк", "рукав",
                        ]
                        .iter()
                        .any(|k| lo.contains(k) || n.contains(k))
                    })
                {
                    chain.drape = true;
                    let mut arm_segments = Vec::new();
                    for (a, b) in [
                        ("leftUpperArm", "leftLowerArm"),
                        ("leftLowerArm", "leftHand"),
                        ("rightUpperArm", "rightLowerArm"),
                        ("rightLowerArm", "rightHand"),
                    ] {
                        if let (Some(&an), Some(&bn)) = (rig.bones.get(a), rig.bones.get(b)) {
                            arm_segments.push((an, bn));
                        }
                    }
                    chain.attach_arm_pivots(&rig.parents, &neutral, &arm_segments);
                }
                rig.chains.push(chain);
            }
        }
        let mut authored_skirt_bones = std::collections::HashSet::<usize>::new();
        if !had_authored_chains && rig.chains.is_empty() {
            let humanoid: std::collections::HashSet<usize> = rig.bones.values().copied().collect();
            for part in &rig.parts {
                if part.tags.role != Role::Skirt {
                    continue;
                }
                let Some(s) = part.skin else { continue };
                let skin = &rig.skins[s];
                for vi in 0..part.positions.len() {
                    for (slot, wt) in part.joint_weights(vi) {
                        if wt > 0.15 {
                            if let Some(&joint) = skin.joints.get(slot as usize) {
                                if !humanoid.contains(&joint) {
                                    authored_skirt_bones.insert(joint);
                                }
                            }
                        }
                    }
                }
            }
        }
        // Bind preserved original author physics from `rig-dynamics.json` (`original`) if present.
        if let Some(orig) = &dynamics.original {
            let mut orig_body_ids = std::collections::HashMap::new();
            for (name, shape) in &orig.colliders {
                let Some(&node) = by_name.get(shape.bone.as_str()) else { continue };
                let (a, b) = (Vec3::from_array(shape.a), Vec3::from_array(shape.b));
                if !a.is_finite()
                    || !b.is_finite()
                    || !shape.radius.iter().all(|&r| r.is_finite() && r > 0.)
                {
                    continue;
                }
                orig_body_ids.insert(name.as_str(), rig.original_bodies.len());
                rig.original_bodies.push((node, a, b, shape.radius));
            }
            let orig_rest_bodies = rig.posed_bodies_from(&rig.original_bodies, &neutral);
            for shape in &orig.chains {
                if !shape.fabric.valid() {
                    continue;
                }
                let mut tips = std::collections::HashMap::new();
                for (name, &local) in &shape.tips {
                    let local = Vec3::from_array(local);
                    if local.is_finite() && local.length_squared() >= 1e-12 {
                        if let Some(&node) = by_name.get(name.as_str()) {
                            tips.insert(node, local);
                        }
                    }
                }
                let roots: Vec<usize> = shape
                    .roots
                    .iter()
                    .filter_map(|name| by_name.get(name.as_str()).copied())
                    .filter(|r| !filter_dead_chains || active_chain_ancestors.contains(r))
                    .collect();
                let col_ids: Vec<usize> = shape
                    .fabric
                    .colliders
                    .iter()
                    .filter_map(|name| orig_body_ids.get(name.as_str()).copied())
                    .collect();
                if let Some(mut chain) = super::skirt::Chain::bind(
                    &roots,
                    &tips,
                    &rig.parents,
                    &rig.order,
                    &neutral,
                    shape.fabric.clone(),
                    col_ids,
                    &orig_rest_bodies,
                ) {
                    let has_head_root = roots.iter().any(|&r| {
                        matches!(rig.hit_nodes[r], Some(Target::Head))
                            || std::iter::successors(rig.parents[r], |&p| rig.parents[p]).any(|p| {
                                rig.bones.get("head") == Some(&p) || rig.bones.get("neck") == Some(&p)
                            })
                    });
                    let has_lower_ancestor = roots.iter().any(|&r| {
                        std::iter::successors(Some(r), |&p| rig.parents[p])
                            .any(|p| is_lower_garment_name(node_names[p]))
                    });
                    let explicit_kind = shape.kind.as_deref().and_then(|k| {
                        match k.trim().to_ascii_lowercase().as_str() {
                            "hair" => Some(super::skirt::PhysicsKind::Hair),
                            "upper_cloth" | "uppercloth" => Some(super::skirt::PhysicsKind::UpperCloth),
                            "lower_cloth" | "lowercloth" | "skirt" => Some(super::skirt::PhysicsKind::LowerCloth),
                            "breast" | "breasts" => Some(super::skirt::PhysicsKind::Breasts),
                            "ears_tails" | "earstails" | "ear" | "tail" => Some(super::skirt::PhysicsKind::EarsTails),
                            _ => None,
                        }
                    });
                    chain.kind = explicit_kind.unwrap_or_else(|| if roots.iter().any(|&r| {
                        matches!(rig.hit_nodes[r], Some(Target::Breast { .. }))
                            || detect_breast_bone(&node_names[r]).is_some()
                    }) {
                        super::skirt::PhysicsKind::Breasts
                    } else if roots.iter().any(|&r| is_ear_name(node_names[r]))
                        || (!has_head_root && roots.iter().any(|&r| is_tail_name(node_names[r])))
                    {
                        super::skirt::PhysicsKind::EarsTails
                    } else if has_head_root || roots.iter().any(|&r| is_hair_bone_name(node_names[r])) {
                        super::skirt::PhysicsKind::Hair
                    } else if has_lower_ancestor
                        || roots.iter().any(|&r| is_lower_garment_name(node_names[r]))
                    {
                        super::skirt::PhysicsKind::LowerCloth
                    } else {
                        super::skirt::PhysicsKind::UpperCloth
                    });
                    rig.original_chains.push(chain);
                }
            }
        }
        // Always capture native VRM / VRMC_springBone into `original_chains`/`original_bodies`
        // (merging any uncovered chains such as breasts or upper garments when authored sets are partial).
        let has_vrm_spring =
            doc.extension_value("VRM").is_some() || doc.extension_value("VRMC_springBone").is_some();
        if has_vrm_spring {
            let empty_authored = std::collections::HashSet::new();
            let _ = bind_vrm_spring_bones(
                &doc,
                v0,
                &rig.bones,
                &rig.parents,
                &rig.order,
                &neutral,
                &rig.hit_nodes,
                &empty_authored,
                &mut rig.original_bodies,
                &mut rig.original_chains,
            );
        }
        let mut vrm_spring = if has_vrm_spring {
            bind_vrm_spring_bones(
                &doc,
                v0,
                &rig.bones,
                &rig.parents,
                &rig.order,
                &neutral,
                &rig.hit_nodes,
                &authored_skirt_bones,
                &mut rig.bodies,
                &mut rig.chains,
            )
        } else {
            VrmSpringResult {
                skirt_nodes: std::collections::HashSet::new(),
                skirt_colliders: Vec::new(),
            }
        };
        // Fit auto-generated VRM pelvis/buttocks and leg colliders directly to actual body skin
        // (with buttocks parented to `hips` like Ani, and left/right leg capsules clamped to
        // never cross the sagittal midline). `skirt::margins_with_sag()` already guarantees
        // 0.000 mm rest-pose inflation without shrinking colliders inside body skin.
        if !vrm_spring.skirt_colliders.is_empty() {
            let upper_leg_bones: std::collections::HashSet<usize> = [
                "leftUpperLeg",
                "rightUpperLeg",
            ]
            .into_iter()
            .filter_map(|name| rig.bones.get(name).copied())
            .collect();
            let leg_bones: std::collections::HashSet<usize> = [
                "leftUpperLeg",
                "rightUpperLeg",
                "leftLowerLeg",
                "rightLowerLeg",
            ]
            .into_iter()
            .filter_map(|name| rig.bones.get(name).copied())
            .collect();
            let pelvis_bones: std::collections::HashSet<usize> = [
                "hips",
                "spine",
                "leftUpperLeg",
                "rightUpperLeg",
            ]
            .into_iter()
            .filter_map(|name| rig.bones.get(name).copied())
            .collect();
            let mid_x = match (rig.bones.get("leftUpperLeg"), rig.bones.get("rightUpperLeg")) {
                (Some(&lu), Some(&ru)) => 0.5 * (neutral[lu].w_axis.x + neutral[ru].w_axis.x),
                _ => 0.0,
            };
            let percentile = |vals: &mut Vec<f32>, p: f32, fallback: f32| -> f32 {
                if vals.len() < 6 {
                    return fallback;
                }
                vals.sort_by(|a, b| a.total_cmp(b));
                let idx = ((vals.len() - 1) as f32 * p).round() as usize;
                vals[idx]
            };
            let mut extra_cols: Vec<usize> = Vec::new();
            let base_col_ids = vrm_spring.skirt_colliders.clone();
            for (slot, &col_id) in base_col_ids.iter().enumerate() {
                let Some(&(bone_idx, local_a, local_b, [orig_top, orig_bot])) = rig.bodies.get(col_id) else {
                    continue;
                };
                if !leg_bones.contains(&bone_idx) {
                    // Fit a clean Ani-style pelvis capsule + hip-parented left/right buttocks
                    // spheres directly to pelvic skin vertices (no thigh-attached buttock spheres
                    // and no overlapping cluster of arbitrary hip/pelvis spheres).
                    // Allocate a dedicated skirt pelvis collider instead of mutating `auto_torso_ids[0]`
                    // in place so sleeve/vest/cape `Chain` strands keep their original torso collider
                    // and bind-pose margins.
                    if Some(&bone_idx) == rig.bones.get("hips") {
                        if let (Some(&lu), Some(&ru)) = (rig.bones.get("leftUpperLeg"), rig.bones.get("rightUpperLeg")) {
                            let lp = neutral[lu].w_axis.truncate();
                            let rp = neutral[ru].w_axis.truncate();
                            let hip_mid = (lp + rp) * 0.5;
                            let hip_half = 0.5 * lp.distance(rp);
                            let side_axis = (lp - rp).try_normalize().unwrap_or(Vec3::X);
                            let inv = neutral[bone_idx].inverse();

                            let mut pelv_front = Vec::new();
                            let mut pelv_back = Vec::new();
                            let mut pelv_side = Vec::new();
                            let mut butt_back = Vec::new();
                            let mut butt_side = Vec::new();
                            for part in &rig.parts {
                                if part.tags.role == Role::Skirt {
                                    continue;
                                }
                                let Some(s) = part.skin else { continue };
                                let skin = &rig.skins[s];
                                let body_slots: std::collections::HashSet<u16> = skin
                                    .joints
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(slot, j)| pelvis_bones.contains(j).then(|| u16::try_from(slot).ok()).flatten())
                                    .collect();
                                if body_slots.is_empty() {
                                    continue;
                                }
                                let skirt_slots: std::collections::HashSet<u16> = skin
                                    .joints
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(slot, j)| {
                                        vrm_spring.skirt_nodes.contains(j).then(|| u16::try_from(slot).ok()).flatten()
                                    })
                                    .collect();
                                for vi in 0..part.positions.len() {
                                    let bw: f32 = part.joint_weights(vi).filter(|(sl, _)| body_slots.contains(sl)).map(|(_, wt)| wt).sum();
                                    if bw <= 0.30 {
                                        continue;
                                    }
                                    if !skirt_slots.is_empty() {
                                        let sw: f32 = part.joint_weights(vi).filter(|(sl, _)| skirt_slots.contains(sl)).map(|(_, wt)| wt).sum();
                                        if sw > 0.15 {
                                            continue;
                                        }
                                    }
                                    let pt = rig.basis.transform_point3(part.positions[vi]);
                                    let dy = pt.y - hip_mid.y;
                                    if !(-0.075..=0.085).contains(&dy) || (pt - hip_mid).length() > hip_half * 3.5 {
                                        continue;
                                    }
                                    let sx = (pt - hip_mid).dot(side_axis).abs();
                                    let dz = pt.z - hip_mid.z;
                                    if (-0.062..=0.075).contains(&dy) {
                                        if dz >= 0.0 {
                                            pelv_front.push(pt.z);
                                        } else if dy >= -0.025 {
                                            pelv_back.push(-pt.z);
                                        }
                                        if dy >= -0.025 {
                                            pelv_side.push(sx);
                                        }
                                    }
                                    if (-0.075..=0.025).contains(&dy) && dz < 0.0 {
                                        butt_back.push(-pt.z);
                                        butt_side.push(sx);
                                    }
                                }
                            }
                            let z_front = percentile(&mut pelv_front, 0.98, hip_mid.z + 0.078);
                            let z_back = -percentile(&mut pelv_back, 0.95, -(hip_mid.z - 0.082));
                            let x_half = percentile(&mut pelv_side, 0.95, hip_half + 0.055);
                            let cz = (z_front + z_back) * 0.5;
                            let pr = ((z_front - z_back) * 0.5).clamp(0.062, 0.108);
                            let span = (x_half - pr).clamp(hip_half * 0.42, hip_half * 0.72);
                            let pa = Vec3::new(hip_mid.x, hip_mid.y + 0.014, cz) - side_axis * span;
                            let pb = Vec3::new(hip_mid.x, hip_mid.y + 0.014, cz) + side_axis * span;
                            let lpa = inv.transform_point3(pa);
                            let lpb = inv.transform_point3(pb);
                            if lpa.is_finite() && lpb.is_finite() {
                                let new_pelvis_id = rig.bodies.len();
                                rig.bodies.push((bone_idx, lpa, lpb, [pr, pr]));
                                vrm_spring.skirt_colliders[slot] = new_pelvis_id;
                            }

                            let z_rear = -percentile(&mut butt_back, 0.95, -(hip_mid.z - 0.105));
                            let bx_half = percentile(&mut butt_side, 0.95, hip_half + 0.060);
                            let br = ((cz - z_rear) * 0.68).clamp(0.064, 0.090);
                            let b_span = (bx_half - br).clamp(hip_half * 0.48, hip_half * 0.76);
                            let b_cz = z_rear + br;
                            let b_cy = hip_mid.y - 0.032;
                            for sign in [1.0_f32, -1.0_f32] {
                                let ba = Vec3::new(hip_mid.x, b_cy, b_cz) + side_axis * (sign * b_span);
                                let lba = inv.transform_point3(ba);
                                if lba.is_finite() {
                                    extra_cols.push(rig.bodies.len());
                                    rig.bodies.push((bone_idx, lba, lba, [br, br]));
                                }
                            }
                        }
                    }
                    continue;
                }
                let p0 = neutral[bone_idx].transform_point3(local_a);
                let p1 = neutral[bone_idx].transform_point3(local_b);
                let axis = p1 - p0;
                let seg_len = axis.length();
                if seg_len < 1e-4 {
                    continue;
                }
                let u = axis / seg_len;
                let mut leg_pts: Vec<Vec3> = Vec::new();
                for part in &rig.parts {
                    if part.tags.role == Role::Skirt {
                        continue;
                    }
                    let Some(s) = part.skin else { continue };
                    let skin = &rig.skins[s];
                    let leg_slots: Vec<u16> = skin
                        .joints
                        .iter()
                        .enumerate()
                        .filter_map(|(slot, &j)| (j == bone_idx).then(|| u16::try_from(slot).ok()).flatten())
                        .collect();
                    if leg_slots.is_empty() {
                        continue;
                    }
                    let skirt_slots: std::collections::HashSet<u16> = skin
                        .joints
                        .iter()
                        .enumerate()
                        .filter_map(|(slot, j)| {
                            vrm_spring
                                .skirt_nodes
                                .contains(j)
                                .then(|| u16::try_from(slot).ok())
                                .flatten()
                        })
                        .collect();
                    for vi in 0..part.positions.len() {
                        let lw: f32 = part.joint_weights(vi).filter(|(sl, _)| leg_slots.contains(sl)).map(|(_, wt)| wt).sum();
                        if lw <= 0.4 {
                            continue;
                        }
                        if !skirt_slots.is_empty() {
                            let sw: f32 = part.joint_weights(vi).filter(|(sl, _)| skirt_slots.contains(sl)).map(|(_, wt)| wt).sum();
                            if sw > 0.15 {
                                continue;
                            }
                        }
                        let pt = rig.basis.transform_point3(part.positions[vi]);
                        let t = (pt - p0).dot(u) / seg_len;
                        let rad = (pt - (p0 + axis * t.clamp(0., 1.))).length();
                        if rad.is_finite() && rad < seg_len * 0.65 && (-0.15..=1.10).contains(&t) {
                            leg_pts.push(pt);
                        }
                    }
                }
                if leg_pts.len() < 8 {
                    continue;
                }
                let recenter = |target_p: Vec3, t_lo: f32, t_hi: f32| -> Vec3 {
                    let mut lo = Vec3::splat(f32::INFINITY);
                    let mut hi = Vec3::splat(f32::NEG_INFINITY);
                    let mut n = 0usize;
                    for &pt in &leg_pts {
                        let t = (pt - p0).dot(u) / seg_len;
                        if t >= t_lo && t <= t_hi {
                            lo = lo.min(pt);
                            hi = hi.max(pt);
                            n += 1;
                        }
                    }
                    if n >= 6 {
                        let mid = (lo + hi) * 0.5;
                        let shift = mid - target_p;
                        let lateral = shift - u * shift.dot(u);
                        target_p + lateral.clamp_length_max(0.045)
                    } else {
                        target_p
                    }
                };
                let c0 = recenter(p0, -0.08, 0.25);
                let c1 = recenter(p1, 0.75, 1.05);
                let ab = c1 - c0;
                let ab_len = ab.length().max(1e-4);
                let ab_u = ab / ab_len;
                let mut top_r = Vec::new();
                let mut bot_r = Vec::new();
                for &pt in &leg_pts {
                    let t = ((pt - c0).dot(ab_u) / ab_len).clamp(0., 1.);
                    let rad = (pt - (c0 + ab * t)).length();
                    if t < 0.42 {
                        top_r.push(rad);
                    } else if t > 0.58 {
                        bot_r.push(rad);
                    }
                }
                let c0_max_r = (c0.x - mid_x).abs();
                let c1_max_r = (c1.x - mid_x).abs();
                let want_top = percentile(&mut top_r, 0.96, orig_top).clamp(orig_top * 0.65, orig_top * 1.45);
                let new_bot = percentile(&mut bot_r, 0.96, orig_bot)
                    .clamp(orig_bot * 0.65, orig_bot * 1.35)
                    .min(c1_max_r);
                let new_top = want_top.min(c0_max_r);
                let inv = neutral[bone_idx].inverse();
                // If an upper thigh is oval in depth (front/back skin extends > 6 mm past side
                // width), split it into a front/back capsule pair fitted directly to front & back
                // skin while clamping lateral width so left and right thighs never interpenetrate.
                let mut oval_split = false;
                if upper_leg_bones.contains(&bone_idx) {
                    let mut side_vals = Vec::new();
                    let mut front_vals = Vec::new();
                    let mut back_vals = Vec::new();
                    let mut mid_r_vals = Vec::new();
                    for &pt in &leg_pts {
                        let t = ((pt - c0).dot(ab_u) / ab_len).clamp(0., 1.);
                        let c = c0 + ab * t;
                        if t < 0.65 {
                            side_vals.push((pt.x - c.x).abs());
                            let dz = pt.z - c.z;
                            if dz >= 0.0 {
                                front_vals.push(dz);
                            } else {
                                back_vals.push(-dz);
                            }
                            if t > 0.25 && t < 0.65 {
                                mid_r_vals.push((pt - c).length());
                            }
                        }
                    }
                    let side_ext = percentile(&mut side_vals, 0.96, new_top);
                    let front_ext = percentile(&mut front_vals, 0.96, side_ext);
                    let back_ext = percentile(&mut back_vals, 0.96, side_ext);
                    let mid_ext = percentile(&mut mid_r_vals, 0.96, new_top * 0.85);
                    if front_ext > side_ext + 0.005 || back_ext > side_ext + 0.005 || mid_ext > (new_top + new_bot) * 0.5 + 0.005 {
                        let r_oval_top = side_ext.max(new_top).min(c0_max_r);
                        let r_oval_bot = new_bot.max(mid_ext * 0.82).min(c1_max_r);
                        let f_shift = (front_ext - r_oval_top * 0.88).clamp(0.012, 0.040);
                        let b_shift = (back_ext - r_oval_top * 0.88).clamp(0.012, 0.040);
                        let f0 = c0 + Vec3::Z * f_shift;
                        let f1 = c1 + Vec3::Z * (f_shift * 0.70);
                        let b0 = c0 - Vec3::Z * b_shift;
                        let b1 = c1 - Vec3::Z * (b_shift * 0.55);
                        let (lfa, lfb) = (inv.transform_point3(f0), inv.transform_point3(f1));
                        let (lba, lbb) = (inv.transform_point3(b0), inv.transform_point3(b1));
                        if lfa.is_finite() && lfb.is_finite() && lba.is_finite() && lbb.is_finite() {
                            rig.bodies[col_id] = (bone_idx, lfa, lfb, [r_oval_top, r_oval_bot]);
                            extra_cols.push(rig.bodies.len());
                            rig.bodies.push((bone_idx, lba, lbb, [r_oval_top, r_oval_bot]));
                            oval_split = true;
                        }
                    }
                }
                if !oval_split {
                    let la = inv.transform_point3(c0);
                    let lb = inv.transform_point3(c1);
                    if la.is_finite() && lb.is_finite() {
                        rig.bodies[col_id] = (bone_idx, la, lb, [new_top, new_bot]);
                    } else {
                        rig.bodies[col_id].3 = [new_top, new_bot];
                    }
                }
            }
            vrm_spring.skirt_colliders.extend(extra_cols);
        }
        let mut rest_bodies = rig.posed_bodies(&neutral);
        let skirt_bodies: Vec<wardrobe::LegContact> = if rig.fabric.1.is_empty() && !vrm_spring.skirt_colliders.is_empty() {
            rig.fabric.1 = vrm_spring.skirt_colliders.clone();
            rig.fabric
                .1
                .iter()
                .filter_map(|&i| rest_bodies.get(i))
                .map(|&b| rig.normalized_body(b))
                .collect()
        } else {
            // Ensure authored OpenANI skirt pelvis capsules reach the avatar's actual front groin/pelvis
            // skin when body skin is present in the same asset (e.g. Miyabi-OpenANI, where the exported
            // pelvis capsule stopped 16 mm behind her front groin skin). `skirt::margins_with_sag()`
            // caps bind-pose clearance so rest-pose inflation remains identically 0.000 mm.
            if !rig.fabric.1.is_empty() {
                if let (Some(&hips_idx), Some(&lu), Some(&ru)) = (
                    rig.bones.get("hips"),
                    rig.bones.get("leftUpperLeg"),
                    rig.bones.get("rightUpperLeg"),
                ) {
                    let hip_mid = 0.5 * (neutral[lu].w_axis.truncate() + neutral[ru].w_axis.truncate());
                    let hip_half = 0.5 * neutral[lu].w_axis.truncate().distance(neutral[ru].w_axis.truncate());
                    let pelvis_bones: std::collections::HashSet<usize> = ["hips", "spine", "leftUpperLeg", "rightUpperLeg"]
                        .into_iter()
                        .filter_map(|n| rig.bones.get(n).copied())
                        .collect();
                    let mut skin_front_z: Vec<f32> = Vec::new();
                    for (pi, part) in rig.parts.iter().enumerate() {
                        let is_skin = (part.tags.role == Role::Skin
                            || part_skin_hints.get(pi).copied().unwrap_or(false))
                            && part.nylon.is_none();
                        if !is_skin {
                            continue;
                        }
                        let Some(s) = part.skin else { continue };
                        let skin = &rig.skins[s];
                        let body_slots: std::collections::HashSet<u16> = skin
                            .joints
                            .iter()
                            .enumerate()
                            .filter_map(|(sl, j)| pelvis_bones.contains(j).then(|| u16::try_from(sl).ok()).flatten())
                            .collect();
                        if body_slots.is_empty() {
                            continue;
                        }
                        for vi in 0..part.positions.len() {
                            let bw: f32 = part.joint_weights(vi).filter(|(sl, _)| body_slots.contains(sl)).map(|(_, wt)| wt).sum();
                            if bw <= 0.30 {
                                continue;
                            }
                            let pt = rig.basis.transform_point3(part.positions[vi]);
                            let dy = pt.y - hip_mid.y;
                            if (-0.062..=0.075).contains(&dy)
                                && (pt.x - hip_mid.x).abs() <= hip_half * 1.15
                                && pt.z > hip_mid.z
                            {
                                skin_front_z.push(pt.z);
                            }
                        }
                    }
                    if skin_front_z.len() >= 8 {
                        skin_front_z.sort_by(|a, b| a.total_cmp(b));
                        let idx = ((skin_front_z.len() - 1) as f32 * 0.98).round() as usize;
                        let z_skin = skin_front_z[idx];
                        let inv_hips = neutral[hips_idx].inverse();
                        let mut updated = false;
                        for slot in 0..rig.fabric.1.len() {
                            let cid = rig.fabric.1[slot];
                            let Some(&(b_node, _, _, _)) = rig.bodies.get(cid) else { continue };
                            if b_node != hips_idx {
                                continue;
                            }
                            let wb = rest_bodies[cid];
                            let span = wb.start.distance(wb.end);
                            let dy_ends = (wb.start.y - wb.end.y).abs();
                            let r = wb.start_radius.max(wb.end_radius);
                            let cur_front = wb.start.z.max(wb.end.z) + r;
                            if span > 0.015 && dy_ends < 0.035 && z_skin > cur_front + 0.001 {
                                let cur_back = wb.start.z.min(wb.end.z) - r;
                                let new_pr = ((z_skin - cur_back) * 0.5).clamp(r, 0.108);
                                let new_cz = z_skin - new_pr;
                                let shift_z = new_cz - 0.5 * (wb.start.z + wb.end.z);
                                let na = inv_hips.transform_point3(wb.start + Vec3::Z * shift_z);
                                let nb = inv_hips.transform_point3(wb.end + Vec3::Z * shift_z);
                                if na.is_finite() && nb.is_finite() {
                                    let new_id = rig.bodies.len();
                                    rig.bodies.push((hips_idx, na, nb, [new_pr, new_pr]));
                                    rig.fabric.1[slot] = new_id;
                                    updated = true;
                                }
                            }
                        }
                        if updated {
                            rest_bodies = rig.posed_bodies(&neutral);
                        }
                    }
                }
            }
            if !rig.fabric.1.is_empty() {
                rig.fabric
                    .1
                    .iter()
                    .filter_map(|&i| rest_bodies.get(i))
                    .map(|&b| rig.normalized_body(b))
                    .collect()
            } else {
                skirt_bodies
            }
        };
        let has_authored_skirt = rig.parts.iter().any(|p| p.tags.role == Role::Skirt);
        rig.hands = [("left", 1.), ("right", -1.)]
            .into_iter()
            .filter_map(|(side, sign)| hands::Hand::bind(&rig, &neutral, side, sign))
            .collect();
        let feet = [(Target::LeftFoot, 0.15), (Target::RightFoot, -0.15)].map(|(t, x)| {
            model
                .anchor(t)
                .map(|p| (p - rig.center) * rig.scale)
                .unwrap_or(Vec3::new(x, -0.85, 0.))
        });
        let mut start = 0;
        let mut skirt_data = std::collections::HashMap::<usize, (Vec<Vec3>, Vec<u32>)>::new();
        let mut auto_vrm_skirts = std::collections::HashMap::<usize, (Vec<Vec3>, Vec<u32>, Vec<bool>)>::new();
        let garment_frame = rig.body(&neutral).zip(rig.bones.get("hips").map(|&i| neutral[i].w_axis.truncate()));
        let lower_chain_nodes: std::collections::HashSet<usize> = rig.chains
            .iter()
            .filter(|c| c.kind == super::skirt::PhysicsKind::LowerCloth)
            .flat_map(|c| c.nodes())
            .collect();
        for (index, part) in rig.parts.iter_mut().enumerate() {
            let end = start + part.indices.len() / 3;
            if let Some((body, hip)) = garment_frame.filter(|_| arm_garment_parts.contains(&index)) {
                rig.arm_garments.push((index, arm_stance::measure(&model.faces[start..end], hip, body)));
            }
            let own = own_cloths.contains_key(&part.vertex_group);
            if own || matches!(part.tags.role, Role::Skirt | Role::Stockings) {
                let mut rest = vec![Vec3::ZERO; part.positions.len()];
                for (tri, face) in part.indices.chunks_exact(3).zip(&model.faces[start..end]) {
                    for (&idx, p) in tri.iter().zip(face.vertices) {
                        rest[idx as usize] = (p - rig.center) * rig.scale;
                    }
                }
                let paint = skirt_paints.get(&part.vertex_group).map(|p| p.as_slice());
                if matches!(part.tags.role, Role::Skirt | Role::Stockings) {
                    part.cloth = Cloth::bind(part.tags.role, &rest, &part.indices, feet, paint, rig.scale);
                } else if let Some(paint) = paint.filter(|_| {
                    own_cloths.get(&part.vertex_group).is_some_and(|name| is_lower_garment_name(name))
                }) {
                    part.mark_skirt_faces(paint);
                }
                // Keep hem lift, but don't add automatic mesh simulation over lower-cloth chains.
                let chain_driven = part.tags.role == Role::Skirt
                    && !own
                    && paint.is_none()
                    && !lower_chain_nodes.is_empty()
                    && part.skin.is_some_and(|s| {
                        let joints = &rig.skins[s].joints;
                        (0..part.influences.len())
                            .filter(|&vi| {
                                part.joint_weights(vi)
                                    .filter(|&(slot, _)| lower_chain_nodes.contains(&joints[slot as usize]))
                                    .map(|(_, weight)| weight)
                                    .sum::<f32>() > 0.2
                            })
                            .take(24)
                            .count() == 24
                    });
                if own || (part.tags.role == Role::Skirt && !chain_driven) {
                    let (points, indices) = skirt_data.entry(part.vertex_group).or_insert_with(|| {
                        (vec![Vec3::ZERO; rest.len()], Vec::new())
                    });
                    for &i in &part.indices { points[i as usize] = rest[i as usize]; }
                    indices.extend_from_slice(&part.indices);
                }
                if part.tags.role == Role::Stockings {
                    let size = part.texture.map_or([512, 512], |i| rig.textures[i].size.map(|n| n.min(1024)));
                    // Measure fabric in the assembled neutral pose, just like the hit targets.
                    part.nylon = super::nylon::Mesh::bind(&rest, &part.uv,
                        &part.indices, rig.scale, size, feet);
                }
            } else if !has_authored_skirt && !vrm_spring.skirt_nodes.is_empty() {
                // Upgrade raw VRM spring-bone skirts directly to the vertex-level XPBD cloth simulator
                // (`skirt::Mesh` + `wardrobe::Cloth`, matching Ani) so hems lift cleanly all the way
                // to the waist and legs never invert or penetrate the skirt.
                if let Some(s) = part.skin {
                    let skirt_slots: std::collections::HashSet<u16> = rig.skins[s]
                        .joints
                        .iter()
                        .enumerate()
                        .filter_map(|(slot, joint)| {
                            vrm_spring
                                .skirt_nodes
                                .contains(joint)
                                .then(|| u16::try_from(slot).ok())
                                .flatten()
                        })
                        .collect();
                    if !skirt_slots.is_empty() {
                        let mut rest = vec![Vec3::ZERO; part.positions.len()];
                        let mut used = vec![false; part.positions.len()];
                        for (tri, face) in part.indices.chunks_exact(3).zip(&model.faces[start..end]) {
                            for (&idx, p) in tri.iter().zip(face.vertices) {
                                let vi = idx as usize;
                                rest[vi] = (p - rig.center) * rig.scale;
                                used[vi] = true;
                            }
                        }
                        let mut skirt_w = vec![0f32; part.positions.len()];
                        let mut y_min = f32::INFINITY;
                        let mut y_max = f32::NEG_INFINITY;
                        let mut sk_count = 0usize;
                        for vi in 0..part.positions.len() {
                            if !used[vi] {
                                continue;
                            }
                            let sw: f32 = part.joint_weights(vi)
                                .filter(|(slot, _)| skirt_slots.contains(slot))
                                .map(|(_, wt)| wt)
                                .sum();
                            skirt_w[vi] = sw;
                            if sw > 0.25 {
                                sk_count += 1;
                                y_min = y_min.min(rest[vi].y);
                                y_max = y_max.max(rest[vi].y);
                            }
                        }
                        if sk_count >= 24 && y_max - y_min > 0.05 * rig.scale {
                            let hip_y = ["leftUpperLeg", "rightUpperLeg"]
                                .into_iter()
                                .filter_map(|name| rig.bones.get(name).map(|&n| (neutral[n].w_axis.y - rig.center.y) * rig.scale))
                                .fold(f32::NEG_INFINITY, f32::max);
                            let pin_y = if hip_y.is_finite() {
                                (y_max - 0.04 * (y_max - y_min)).max(hip_y + 0.05 * rig.scale)
                            } else {
                                y_max - 0.04 * (y_max - y_min)
                            };
                            let paint: Vec<bool> = (0..part.positions.len())
                                .map(|vi| skirt_w[vi] > 0.25 && rest[vi].y < pin_y)
                                .collect();
                            part.mark_skirt_faces(&paint);
                            if let Some((body, _)) = garment_frame {
                                let center = (body.center - rig.center) * rig.scale;
                                part.seat_panel = paint.iter().enumerate().filter_map(|(i, &movable)| {
                                    if !movable { return None; }
                                    let d = rest[i] - center;
                                    Some((i, Vec3::new(d.dot(body.side), d.dot(body.up), d.dot(body.front))))
                                }).collect();
                            }
                            let skirt_tris: Vec<u32> = part
                                .indices
                                .chunks_exact(3)
                                .zip(&part.skirt_faces)
                                .filter_map(|(tri, &skirt)| skirt.then_some(tri))
                                .flatten()
                                .copied()
                                .collect();
                            if !skirt_tris.is_empty() {
                                part.cloth = Cloth::bind(
                                    Role::Skirt,
                                    &rest,
                                    &part.indices,
                                    feet,
                                    Some(&paint),
                                    rig.scale,
                                );
                                let (points, indices, merged_paint) = auto_vrm_skirts
                                    .entry(part.vertex_group)
                                    .or_insert_with(|| {
                                        (
                                            vec![Vec3::ZERO; rest.len()],
                                            Vec::new(),
                                            vec![false; rest.len()],
                                        )
                                    });
                                for &vi in &skirt_tris {
                                    let i = vi as usize;
                                    points[i] = rest[i];
                                    merged_paint[i] |= paint[i];
                                }
                                indices.extend_from_slice(&skirt_tris);
                            }
                        }
                    }
                }
            }
            start = end;
        }
        // For external VRM/GLB avatars whose skirt shares a combined mesh without explicit `Role::Skirt`,
        // derive arm-clearance garment bands from faces skinned to skirt bones so relaxed standing arms
        // and OpenANI-1 clear wide skirts/coats just like Ani.
        if rig.arm_garments.is_empty() && !vrm_spring.skirt_nodes.is_empty() {
            if let Some((body, hip)) = garment_frame {
                let skirt_nodes = &vrm_spring.skirt_nodes;
                let mut face_start = 0usize;
                for (index, part) in rig.parts.iter().enumerate() {
                    let face_end = face_start + part.indices.len() / 3;
                    if let Some(s) = part.skin {
                        let skirt_slots: std::collections::HashSet<u16> = rig.skins[s]
                            .joints
                            .iter()
                            .enumerate()
                            .filter_map(|(slot, joint)| {
                                skirt_nodes
                                    .contains(joint)
                                    .then(|| u16::try_from(slot).ok())
                                    .flatten()
                            })
                            .collect();
                        if !skirt_slots.is_empty() {
                            let skirt_faces: Vec<Face> = part
                                .indices
                                .chunks_exact(3)
                                .zip(&model.faces[face_start..face_end])
                                .filter(|(tri, _)| {
                                    tri.iter().any(|&vi| {
                                        part.joint_weights(vi as usize)
                                            .any(|(slot, wt)| wt > 0.25 && skirt_slots.contains(&slot))
                                    })
                                })
                                .map(|(_, f)| *f)
                                .collect();
                            if !skirt_faces.is_empty() {
                                rig.arm_garments
                                    .push((index, arm_stance::measure(&skirt_faces, hip, body)));
                            }
                        }
                    }
                    face_start = face_end;
                }
            }
        }
        for (&id, name) in &own_cloths {
            let fabric = dynamics.cloths[*name].fabric.clone();
            let ids = listed(&fabric.colliders);
            rig.fabrics.insert(id, (fabric, ids));
        }
        rig.skirts = skirt_data.into_iter().filter_map(|(id, (rest, indices))| {
            let paint = skirt_paints.get(&id).map(|p| p.as_slice());
            let mut mesh = match rig.fabrics.get(&id) {
                Some((fabric, ids)) => {
                    let bodies: Vec<wardrobe::LegContact> = ids.iter().map(|&i| rig.normalized_body(rest_bodies[i])).collect();
                    super::skirt::Mesh::bind(&rest, &indices, paint, None, rig.scale, fabric, &bodies)
                }
                None => super::skirt::Mesh::bind(&rest, &indices, paint, skirt_settings.get(&id).copied(),
                    rig.scale, &rig.fabric.0, &skirt_bodies),
            }?;
            if let Some(&name) = own_cloths.get(&id) {
                mesh.kind = if infer_hair_role(None, Some(name)) || is_hair_bone_name(name) {
                    super::skirt::PhysicsKind::Hair
                } else if is_lower_garment_name(name) {
                    super::skirt::PhysicsKind::LowerCloth
                } else {
                    super::skirt::PhysicsKind::UpperCloth
                };
            }
            Some((id, mesh))
        }).collect();
        if !auto_vrm_skirts.is_empty() {
            let mut vrm_fabric = super::skirt::Fabric::default();
            vrm_fabric.gravity = 1.3;
            vrm_fabric.damping = 0.12;
            vrm_fabric.radius = [0.008, 0.018];
            vrm_fabric.restoration = [0.55, 0.14];
            vrm_fabric.attenuation = 0.70;
            vrm_fabric.limit = Some([25.0, 75.0]);
            vrm_fabric.compression = 0.30;
            vrm_fabric.distance = [1.0, 0.5];
            vrm_fabric.friction = 0.12;
            vrm_fabric.bending = 0.90;
            vrm_fabric.reduction = Some(0.045);
            vrm_fabric.wind = [0.2, 0.0];
            vrm_fabric.blend = 1.0;
            vrm_fabric.settle = 0.1;
            vrm_fabric.lift = None;
            vrm_fabric.inertia = super::skirt::Inertia {
                world: 1.0,
                local: 1.0,
                movement: Some(5.0),
                local_movement: Some(3.0),
                depth: 0.7,
                particle: Some(4.0),
            };
            let vrm_bodies: Vec<wardrobe::LegContact> = vrm_spring
                .skirt_colliders
                .iter()
                .filter_map(|&i| rest_bodies.get(i))
                .map(|&b| rig.normalized_body(b))
                .collect();
            for (id, (rest, indices, paint)) in auto_vrm_skirts {
                if rig.skirts.contains_key(&id) {
                    continue;
                }
                if let Some(mesh) = super::skirt::Mesh::bind(
                    &rest,
                    &indices,
                    Some(&paint),
                    None,
                    rig.scale,
                    &vrm_fabric,
                    &vrm_bodies,
                ) {
                    rig.fabrics.insert(id, (vrm_fabric.clone(), vrm_spring.skirt_colliders.clone()));
                    rig.skirts.insert(id, mesh);
                }
            }
        }
        let panel_nodes: std::collections::HashSet<_> = rig.chains.iter()
            .flat_map(|c| c.sewn_panel_nodes()).collect();
        if !panel_nodes.is_empty() {
            let palettes: Vec<Vec<Mat4>> = rig.skins.iter().map(|s| s.joints.iter().zip(&s.inverse)
                .map(|(&j, inv)| neutral[j] * *inv).collect()).collect();
            for (id, part) in rig.parts.iter().enumerate() {
                let Some(skin) = part.skin else { continue; };
                if part.tags.role != Role::Garment { continue; }
                let joints = &rig.skins[skin].joints;
                let mobility: Vec<f32> = (0..part.influences.len()).map(|vi| part.joint_weights(vi)
                    .filter(|(j, _)| panel_nodes.contains(&joints[*j as usize])).map(|(_, w)| w).sum()).collect();
                if mobility.iter().any(|&w| w > 0.) {
                    let points = rig.posed_part(part, &rig.weights, &palettes, &neutral).0;
                    if let Some(panel) = garment_fit::PanelEdges::bind(&points, &part.indices, &mobility, rig.scale) {
                        rig.panel_edges.insert(id, panel);
                    }
                }
            }
        }
        rig.bound = true;
        avatar_start357_mark("rig_construction",rig_clock,0);
        let fit_clock=probe.then(std::time::Instant::now);
        rig.garment_fit = rig.build_garment_fit(
            &neutral,
            &node_names,
            &part_skin_hints,
            &vrm_spring.skirt_nodes,
            &authored_skirt_bones,
        );
        avatar_start357_mark("garment_fit",fit_clock,0);
        Ok(rig)
    }

    fn build_garment_fit(
        &self,
        neutral: &[Mat4],
        node_names: &[&str],
        part_skin_hints: &[bool],
        vrm_skirt_nodes: &std::collections::HashSet<usize>,
        authored_skirt_bones: &std::collections::HashSet<usize>,
    ) -> garment_fit::GarmentFit {
        let Some(&hips_node) = self.bones.get("hips") else {
            return garment_fit::GarmentFit::default();
        };
        let neck_world = if let Some(&nn) = self.bones.get("neck") {
            neutral[nn].w_axis.truncate()
        } else if let Some(&hn) = self.bones.get("head") {
            let hp = neutral[hn].w_axis.truncate();
            self.bones
                .get("chest")
                .or_else(|| self.bones.get("spine"))
                .map_or(hp, |&cn| neutral[cn].w_axis.truncate().lerp(hp, 0.65))
        } else {
            return garment_fit::GarmentFit::default();
        };
        let hips_sc = self.scaled(neutral[hips_node].w_axis.truncate());
        let leg_hip_y = self
            .bones
            .get("leftUpperLeg")
            .into_iter()
            .chain(self.bones.get("rightUpperLeg"))
            .map(|&idx| self.scaled(neutral[idx].w_axis.truncate()).y)
            .reduce(f32::max);
        // Some VRMs (e.g. Mita) place `hips` (`HipMaster`) ~13.6 cm above `UpperLeg` at navel
        // height; anchor the lower torso boundary to the actual hip-joint level so lower-belly
        // and waist triangles are never excluded from `GarmentFit`.
        let torso_hips_y = leg_hip_y.map_or(hips_sc.y, |ly| hips_sc.y.min(ly + 0.018 * self.scale));
        let neck_sc = self.scaled(neck_world);
        if neck_sc.y <= torso_hips_y + 0.06 * self.scale {
            return garment_fit::GarmentFit::default();
        }
        let shoulder_half = self
            .bones
            .get("leftUpperArm")
            .zip(self.bones.get("rightUpperArm"))
            .map(|(&l, &r)| {
                0.5 * self
                    .scaled(neutral[l].w_axis.truncate())
                    .distance(self.scaled(neutral[r].w_axis.truncate()))
            })
            .filter(|d| d.is_finite() && *d > 0.03 * self.scale)
            .unwrap_or(0.14 * self.scale);

        let mut spine_yz: Vec<(f32, f32)> = ["hips", "spine", "chest", "upperChest", "neck"]
            .into_iter()
            .filter_map(|name| {
                self.bones.get(name).map(|&idx| {
                    let p = self.scaled(neutral[idx].w_axis.truncate());
                    (p.y, p.z)
                })
            })
            .collect();
        if torso_hips_y < hips_sc.y - 1e-4 {
            spine_yz.push((torso_hips_y, hips_sc.z));
        }
        if !self.bones.contains_key("neck") {
            spine_yz.push((neck_sc.y, neck_sc.z));
        }
        spine_yz.sort_by(|a, b| a.0.total_cmp(&b.0));

        let n_nodes = self.rest.len();
        let humanoid_set: std::collections::HashSet<usize> = self.bones.values().copied().collect();
        let mut limb_head_node = vec![false; n_nodes];
        for name in [
            "leftUpperArm", "leftLowerArm", "leftHand",
            "rightUpperArm", "rightLowerArm", "rightHand",
            "leftUpperLeg", "leftLowerLeg", "leftFoot", "leftToes",
            "rightUpperLeg", "rightLowerLeg", "rightFoot", "rightToes",
            "neck", "head", "jaw", "leftEye", "rightEye",
        ] {
            if let Some(&idx) = self.bones.get(name) {
                limb_head_node[idx] = true;
            }
        }
        let mut skirt_node = vec![false; n_nodes];
        for n in 0..n_nodes {
            if vrm_skirt_nodes.contains(&n)
                || authored_skirt_bones.contains(&n)
                || (!humanoid_set.contains(&n) && is_lower_garment_name(node_names.get(n).copied().unwrap_or("")))
            {
                skirt_node[n] = true;
            }
        }
        for &n in &self.order {
            if let Some(p) = self.parents[n] {
                if limb_head_node[p] {
                    limb_head_node[n] = true;
                }
                if skirt_node[p] && !humanoid_set.contains(&n) {
                    skirt_node[n] = true;
                }
            }
        }
        let mut torso_upper_node = vec![false; n_nodes];
        for name in ["hips", "spine", "chest", "upperChest", "leftShoulder", "rightShoulder"] {
            if let Some(&idx) = self.bones.get(name) {
                torso_upper_node[idx] = true;
            }
        }
        for &n in &self.order {
            if let Some(p) = self.parents[n] {
                if torso_upper_node[p] && !limb_head_node[n] && !skirt_node[n] {
                    torso_upper_node[n] = true;
                }
            }
        }

        // Compute the exact standing rest world matching `evaluate_inner(None, &Companion::default(), ...)`
        // plus `neutral` (`alt_world`) whenever standing arm relaxation or rest correctives apply.
        // Only use whole-body T-pose rest when all garments are `fit_to_skin` (no non-`fit_to_skin` outer garments),
        // so a single underwear/bikini primitive cannot overwrite `stand_world` for unrelated outer garments.
        let has_fit_to_skin = self.parts.iter().any(|p| p.tags.fit_to_skin);
        let has_outer_garment = self.parts.iter().any(|p| {
            !p.tags.fit_to_skin
                && p.nylon.is_none()
                && matches!(p.tags.role, Role::Skirt | Role::Garment)
        });
        let whole_body = has_fit_to_skin && !has_outer_garment;
        let mut stand_local = self.rest.clone();
        let mut stand_world = self.world(&stand_local);
        let has_alt_pose = !whole_body && (self.standing || !self.correctives.is_empty() || !self.twists.is_empty());
        if self.standing && !whole_body {
            let bands = self.garment(&Companion::default());
            self.stand_arms(&mut stand_local, &mut stand_world, &bands, None);
            self.clear_arms(&mut stand_local, &mut stand_world, &bands);
        }
        if !self.correctives.is_empty() || !self.twists.is_empty() {
            for twist in &self.twists {
                twist.apply(&self.rest, &mut stand_local);
            }
            for solver in &self.correctives {
                solver.apply(&mut stand_local);
            }
            stand_world = self.world(&stand_local);
        }
        if whole_body { stand_world.clone_from_slice(neutral); }
        let make_palettes = |w: &[Mat4]| -> Vec<Vec<Mat4>> {
            self.skins
                .iter()
                .map(|s| s.joints.iter().zip(&s.inverse).map(|(&j, inv)| w[j] * *inv).collect())
                .collect()
        };
        let stand_palettes = make_palettes(&stand_world);
        let alt_palettes = has_alt_pose.then(|| make_palettes(neutral));

        let skin_rest_normals = |part: &Primitive| -> Option<Vec<Vec3>> {
            if part.normals.is_empty() {
                return None;
            }
            if let Some(s) = part.skin {
                let mats: Vec<glam::Mat3> = stand_palettes[s]
                    .iter()
                    .map(|&m| glam::Mat3::from_mat4(m))
                    .collect();
                let nmats: Vec<glam::Mat3> = mats.iter().copied().map(inverse_normal).collect();
                Some(
                    part.normals
                        .iter()
                        .enumerate()
                        .map(|(vi, &nrm)| {
                            let (j, w) = part.influences[vi];
                            if w[0] == 1.0 {
                                return (nmats[j[0] as usize] * nrm).normalize_or_zero();
                            }
                            let mut m = glam::Mat3::ZERO;
                            for (slot, weight) in part.joint_weights(vi) {
                                if weight > 0.0 {
                                    m += mats[slot as usize] * weight;
                                }
                            }
                            (inverse_normal(m) * nrm).normalize_or_zero()
                        })
                        .collect(),
                )
            } else {
                let m = inverse_normal(glam::Mat3::from_mat4(stand_world[part.node]));
                Some(part.normals.iter().map(|&n| (m * n).normalize_or_zero()).collect())
            }
        };

        let is_body_skin: Vec<bool> = self
            .parts
            .iter()
            .enumerate()
            .map(|(pi, part)| {
                let asset_skin = self.fragments.as_ref().is_some_and(|a| a.skin_bias(pi));
                let hint = part_skin_hints.get(pi).copied().unwrap_or(false);
                (part.tags.role == Role::Skin || asset_skin || hint) && part.nylon.is_none()
            })
            .collect();
        if !is_body_skin.iter().any(|&b| b) {
            return garment_fit::GarmentFit::default();
        }

        struct OwnedBody {
            part_index: usize,
            vertex_group: usize,
            rest_pts: Vec<Vec3>,
            alt_pts: Option<Vec<Vec3>>,
            limb_w: Vec<f32>,
        }
        struct OwnedGarment {
            part_index: usize,
            rest_pts: Vec<Vec3>,
            alt_pts: Option<Vec<Vec3>>,
            rest_nrms: Option<Vec<Vec3>>,
            torso_w: Vec<f32>,
            limb_w: Vec<f32>,
            skirt_w: Vec<f32>,
            skirt_mov: Vec<bool>,
        }

        // Snapshot body limb/head flags before admitting arm sleeves into `torso_upper_node`
        // so forearm skin stays marked as limbs and out of `hip_tris`; only unmark upper-leg,
        // pelvis and glute skin for the torso collision mesh.
        let mut body_limb_head_node = limb_head_node.clone();
        let upper_leg_nodes = ["leftUpperLeg", "rightUpperLeg"].map(|name| self.bones.get(name).copied());
        for (jn, is_limb) in body_limb_head_node.iter_mut().enumerate() {
            if !*is_limb {
                continue;
            }
            let name = node_names.get(jn).copied().unwrap_or("").to_ascii_lowercase().replace(['_', '-', ' '], "");
            if ["lowerleg", "shin", "foot", "toe"].iter().any(|k| name.contains(k)) {
                continue;
            }
            if upper_leg_nodes.contains(&Some(jn))
                || ["upperleg", "upleg", "thigh", "butt", "glute", "pelvis"]
                    .iter()
                    .any(|k| name.contains(k))
            {
                *is_limb = false;
            }
        }

        // Protect sleeves on humanoid arm bones (upper/lower arm + direct non-hand twist/`.001`
        // children) without admitting the hand and finger joints farther down the chain.
        let mut torso_upper_node = torso_upper_node;
        let mut limb_head_node = limb_head_node;
        let arm_roots = ["leftUpperArm", "rightUpperArm", "leftLowerArm", "rightLowerArm"]
            .map(|name| self.bones.get(name).copied());
        let hand_roots = ["leftHand", "rightHand"].map(|name| self.bones.get(name).copied());
        let is_arm_helper = |jn: usize| -> bool {
            if hand_roots.contains(&Some(jn)) || arm_roots.contains(&Some(jn)) {
                return false;
            }
            let raw = node_names.get(jn).copied().unwrap_or("");
            let lo = raw.to_ascii_lowercase();
            lo.contains("twist")
                || lo.contains("roll")
                || raw.contains("腕捩")
                || raw.contains("手捩")
                || lo.ends_with(".001")
                || lo.contains(".001.")
                || (lo.starts_with("def-")
                    && lo.rsplit('.').next().is_some_and(|n| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit())))
        };
        for jn in 0..n_nodes {
            let is_arm_sleeve = arm_roots.contains(&Some(jn))
                || (self.parents[jn].is_some_and(|p| arm_roots.contains(&Some(p))) && is_arm_helper(jn));
            if is_arm_sleeve {
                torso_upper_node[jn] = true;
                limb_head_node[jn] = false;
            }
        }

        let rest_weights = self.rest_weights();
        let mut owned_bodies: Vec<OwnedBody> = Vec::new();
        let mut owned_garments: Vec<OwnedGarment> = Vec::new();

        for (pi, part) in self.parts.iter().enumerate() {
            let n_verts = part.positions.len();
            if n_verts == 0 || part.indices.len() < 3 {
                continue;
            }
            let tagged_garment = matches!(part.tags.role, Role::Skirt | Role::Garment);
            let compute_weights = |limb_head_node: &[bool]| -> (Vec<f32>, Vec<f32>, Vec<f32>) {
                let mut tw = vec![0.0f32; n_verts];
                let mut lw = vec![0.0f32; n_verts];
                let mut sw = vec![0.0f32; n_verts];
                if let Some(s) = part.skin {
                    let joints = &self.skins[s].joints;
                    for vi in 0..n_verts {
                        let (js, ws) = part.influences[vi];
                        for (slot, wt) in js.into_iter().zip(ws) {
                            if wt <= 0.0 {
                                continue;
                            }
                            let jn = joints[slot as usize];
                            if torso_upper_node[jn] {
                                tw[vi] += wt;
                            }
                            if limb_head_node[jn] {
                                lw[vi] += wt;
                            }
                            if skirt_node[jn] {
                                sw[vi] += wt;
                            }
                        }
                        if let Some(&(js1, ws1)) = part.extra_influences.get(vi) {
                            for (slot, wt) in js1.into_iter().zip(ws1) {
                                if wt <= 0.0 {
                                    continue;
                                }
                                let jn = joints[slot as usize];
                                if torso_upper_node[jn] {
                                    tw[vi] += wt;
                                }
                                if limb_head_node[jn] {
                                    lw[vi] += wt;
                                }
                                if skirt_node[jn] {
                                    sw[vi] += wt;
                                }
                            }
                        }
                    }
                } else {
                    let jn = part.node;
                    if torso_upper_node[jn] {
                        tw.fill(1.0);
                    }
                    if limb_head_node[jn] {
                        lw.fill(1.0);
                    }
                    if skirt_node[jn] {
                        sw.fill(1.0);
                    }
                }
                (tw, lw, sw)
            };

            if is_body_skin[pi] {
                let (_, lw, _) = compute_weights(&body_limb_head_node);
                let rest_pts = self.posed_part(part, &rest_weights, &stand_palettes, &stand_world).0;
                let alt_pts = alt_palettes
                    .as_ref()
                    .map(|ap| self.posed_part(part, &rest_weights, ap, neutral).0);
                owned_bodies.push(OwnedBody {
                    part_index: pi,
                    vertex_group: part.vertex_group,
                    rest_pts,
                    alt_pts,
                    limb_w: lw,
                });
            } else if part.tags.fit_to_skin
                || (part.nylon.is_none()
                    && (tagged_garment
                        || (!whole_body && !matches!(part.tags.role, Role::Skin | Role::Hair | Role::Stockings))))
            {
                let (tw, lw, sw) = compute_weights(&limb_head_node);
                if !part.tags.fit_to_skin && !tagged_garment && !tw.iter().any(|&w| w >= 0.55) {
                    continue;
                }
                let skirt_mesh = self.skirts.get(&part.vertex_group);
                let skirt_mov: Vec<bool> = (0..n_verts)
                    .map(|vi| {
                        skirt_mesh.is_some_and(|m| m.is_movable(vi) || m.can_grab(vi))
                    })
                    .collect();
                let rest_pts = self.posed_part(part, &rest_weights, &stand_palettes, &stand_world).0;
                let alt_pts = alt_palettes
                    .as_ref()
                    .map(|ap| self.posed_part(part, &rest_weights, ap, neutral).0);
                let rest_nrms = skin_rest_normals(part);
                owned_garments.push(OwnedGarment {
                    part_index: pi,
                    rest_pts,
                    alt_pts,
                    rest_nrms,
                    torso_w: tw,
                    limb_w: lw,
                    skirt_w: sw,
                    skirt_mov,
                });
            }
        }

        if owned_bodies.is_empty() || owned_garments.is_empty() {
            return garment_fit::GarmentFit::default();
        }

        let body_descs: Vec<garment_fit::BodyPartDesc<'_>> = owned_bodies
            .iter()
            .map(|b| garment_fit::BodyPartDesc {
                part_index: b.part_index,
                vertex_group: b.vertex_group,
                rest_points: &b.rest_pts,
                alt_rest_points: b.alt_pts.as_deref(),
                indices: &self.parts[b.part_index].indices,
                limb_head_weights: &b.limb_w,
            })
            .collect();
        let garment_descs: Vec<garment_fit::GarmentPartDesc<'_>> = owned_garments
            .iter()
            .map(|g| garment_fit::GarmentPartDesc {
                part_index: g.part_index,
                rest_points: &g.rest_pts,
                alt_rest_points: g.alt_pts.as_deref(),
                rest_normals: g.rest_nrms.as_deref(),
                indices: &self.parts[g.part_index].indices,
                torso_weights: &g.torso_w,
                limb_head_weights: &g.limb_w,
                skirt_weights: &g.skirt_w,
                skirt_movable: &g.skirt_mov,
            })
            .collect();

        let torso_frame = garment_fit::TorsoFrame {
            whole_body,
            metre: self.scale,
            hips_x: hips_sc.x,
            hips_y: torso_hips_y,
            neck_y: neck_sc.y,
            shoulder_half,
            spine_yz,
        };
        garment_fit::GarmentFit::build(&torso_frame, &body_descs, &garment_descs)
    }

    pub fn upload(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.fragments.is_some() {
            return Ok(());
        }
        self.prepare_atlas(Some(ctx), ctx.input(|i| i.max_texture_side), false);
        for (i, tex) in self.textures.iter_mut().enumerate() {
            if self.parts.iter().all(|p| {
                let packed = |a: &[Option<Surface>]| {
                    a.len() == p.indices.len() / 3 && a.iter().all(Option::is_some)
                };
                (p.texture != Some(i) || packed(&p.atlas))
                    && (p.gloss_mask != Some(i) || packed(&p.gloss_atlas))
            }) {
                tex.pixels = None;
                continue;
            }
            if let Some(image) = tex.pixels.take() {
                if image
                    .size
                    .iter()
                    .any(|d| *d > ctx.input(|i| i.max_texture_side))
                {
                    return Err("Текстура превышает лимит видеоустройства".into());
                }
                tex.handle = Some(ctx.load_texture(format!("glTF {i}"), image, tex.options));
            }
        }
        Ok(())
    }
    pub(super) fn rgb(&self, state: &Companion, side: u16) -> Vec<u8> {
        let clip = (state.activity() == Activity::Dance && !self.clips.is_empty())
            .then_some((0, state.now() as f32 / 1000.));
        let model = self.frame(clip, state, None);
        super::scene::model_rgb(&model, state, side, |index, uv| {
            let tex = &self.textures[index];
            let Some(img) = &tex.pixels else {
                return Color32::WHITE;
            };
            let coords =
                [(uv.x, tex.options.wrap_mode), (uv.y, tex.wrap_t)].map(|(v, wrap)| match wrap {
                    egui::TextureWrapMode::ClampToEdge => v.clamp(0., 1.),
                    egui::TextureWrapMode::Repeat => v.rem_euclid(1.),
                    egui::TextureWrapMode::MirroredRepeat => 1. - (v.rem_euclid(2.) - 1.).abs(),
                });
            let [x, y] =
                [0, 1].map(|i| ((coords[i] * img.size[i] as f32) as usize).min(img.size[i] - 1));
            img.pixels[y * img.size[0] + x]
        })
    }

    pub(super) fn speech_report(&self) -> serde_json::Value {
        serde_json::json!({"channels":super::articulation::VOWELS.into_iter().chain(["jawOpen"]).zip(&self.speech_bindings)
            .collect::<std::collections::BTreeMap<_,_>>(),"jaw_bone":self.bones.get("jaw")})
    }
    pub(super) fn report(
        &self,
        path: &Path,
        clip: Option<usize>,
        ms: u64,
        reach: Option<(Target, Vec3)>,
        state: &Companion,
    ) -> Result<serde_json::Value, String> {
        if clip.is_some_and(|i| i >= self.clips.len()) {
            return Err("Неверный индекс клипа".into());
        }
        let frame = clip.map(|i| (i, ms as f32 / 1000.));
        if let Some((target, _)) = reach {
            let base = self.frame(frame, state, None);
            if base.anchor(target).is_none() {
                return Err("Для выбранной конечности нет humanoid bone".into());
            }
        }
        let mut metrics = serde_json::Value::Null;
        let pose = self.evaluate(frame, state, reach, None, Some(&mut metrics));
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        let mut hash = 0xcbf29ce484222325u64;
        for p in pose.faces.iter().flat_map(|f| f.vertices) {
            if !p.is_finite() {
                return Err("Нечисловая координата в рассчитанной позе".into());
            }
            lo = lo.min(p);
            hi = hi.max(p);
            for byte in p.to_array().into_iter().flat_map(f32::to_le_bytes) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        let anchors = pose
            .anchors
            .iter()
            .map(|(t, p)| (format!("{t:?}"), p.to_array()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let bones = self
            .bones
            .iter()
            .collect::<std::collections::BTreeMap<_, _>>();
        Ok(serde_json::json!({
            "name":self.name.as_deref().or_else(||path.file_stem().and_then(|v|v.to_str())),
            "vrm_version":self.version,"triangles":pose.faces.len(),"primitives":self.parts.len(),"nodes":self.rest.len(),"skins":self.skins.len(),
            "unique_positions":self.unique_positions,"unique_morph_positions":self.unique_morph_positions,
            "textures":self.textures.len(),"texture_pixels":self.textures.iter().filter_map(|t|t.pixels.as_ref()).map(|p|p.pixels.len()).sum::<usize>(),
            "morph_channels":self.weights.iter().map(Vec::len).sum::<usize>(),"clips":self.clips.iter().map(|c|&c.name).collect::<Vec<_>>(),
            "humanoid":bones,"clip":clip,"time_ms":ms,"anchors":anchors,"bounds":[lo.to_array(),hi.to_array()],
            "bindings":self.parts.iter().map(|p|serde_json::json!({"role":format!("{:?}",p.tags.role),"handles":p.cloth.targets().count(),"outfits":p.tags.outfits,"hairstyles":p.tags.hairstyles,"visible":p.tags.visible(state)})).collect::<Vec<_>>(),
            "expressions":self.expressions.iter().map(|(n,exp)|serde_json::json!({"node":n,"channels":exp.iter().map(|e|(&e.name,&e.channels)).collect::<std::collections::BTreeMap<_,_>>()})).collect::<Vec<_>>(),
            "resting_pose":if self.standing{"standing"}else{"authored"},
            "censor_anchors":pose.censor.map(|a|a.map(|p|p.to_array())),
            "color_fnv64":format!("{:016x}",pose.faces.iter().flat_map(|f|f.color.to_array()).fold(0xcbf29ce484222325u64,|h,c|(h^u64::from(c)).wrapping_mul(0x100000001b3))),
            "geometry_fnv64":format!("{hash:016x}"),"pose_metrics":metrics,
            "stance":{"pose":format!("{:?}",state.pose),"turn":state.turn_fraction(),"lean":if clip.is_none(){state.back_stance()}else{0.},"recoil":state.back_recoil(),"reaction":format!("{:?}",state.reaction()),"backside_faces":pose.faces.iter().filter(|f|f.target==Some(Target::Backside)).count()}
        }))
    }

    /// Cloth colliders in the given pose, in metres.
    pub(super) fn body_sliders(&self) -> &[BodySlider] {
        &self.body_sliders
    }
    pub(super) fn body_slider_value(&self, name: &str) -> f32 {
        self.body_slider_values.get(name).copied().unwrap_or_else(|| {
            self.body_sliders.iter().find(|s| s.name == name).map_or(0.0, |s| s.default)
        })
    }
    fn rest_weights(&self) -> Vec<Vec<f32>> {
        let mut weights = self.weights.clone();
        for slider in &self.body_sliders {
            let val = self.body_slider_values.get(&slider.name).copied().unwrap_or(slider.default);
            for &(node, idx) in &slider.binds {
                weights[node][idx] = val;
            }
        }
        weights
    }

    fn refresh_garment_fit_for_sliders(&mut self) {
        if self.garment_fit.body_groups().is_empty() || self.body_sliders.is_empty() {
            return;
        }
        let rest_weights = self.rest_weights();
        let stand_world = self.world(&self.rest);
        let stand_palettes: Vec<Vec<Mat4>> = self
            .skins
            .iter()
            .map(|s| s.joints.iter().zip(&s.inverse).map(|(&j, inv)| stand_world[j] * *inv).collect())
            .collect();
        let mut body_cache: std::collections::HashMap<usize, Vec<Vec3>> = std::collections::HashMap::new();
        for &(vg, rep_part) in self.garment_fit.body_groups() {
            body_cache.entry(vg).or_insert_with(|| {
                self.posed_part(&self.parts[rep_part], &rest_weights, &stand_palettes, &stand_world).0
            });
        }
        let mut garment_cache: std::collections::HashMap<usize, Vec<Vec3>> = std::collections::HashMap::new();
        for (pi, part) in self.parts.iter().enumerate() {
            if self.garment_fit.has_part(pi) {
                garment_cache.insert(
                    pi,
                    self.posed_part(part, &rest_weights, &stand_palettes, &stand_world).0,
                );
            }
        }
        self.garment_fit.refresh_rest_clearances(
            |vg| body_cache.get(&vg).map_or(&[], Vec::as_slice),
            |pi| garment_cache.get(&pi).map_or(&[], Vec::as_slice),
        );
    }

    pub(super) fn apply_body_sliders(&mut self, saved: &std::collections::BTreeMap<String, f32>) {
        let mut changed = false;
        for s in &self.body_sliders {
            let v = saved.get(&s.name).copied().unwrap_or(s.default).clamp(s.min, s.max);
            let prev = self.body_slider_values.insert(s.name.clone(), v);
            if prev.map_or(true, |p| (p - v).abs() > 1e-4) {
                changed = true;
            }
        }
        if changed {
            self.refresh_garment_fit_for_sliders();
        }
    }
    pub fn has_original_physics(&self) -> bool {
        !self.original_chains.is_empty()
    }

    fn posed_bodies(&self, world: &[Mat4]) -> Vec<wardrobe::LegContact> {
        self.posed_bodies_from(&self.bodies, world)
    }

    fn body_slider_collider_scale(&self, node: usize) -> f32 {
        if self.body_sliders.is_empty() {
            return 1.0;
        }
        let is_chest = self.bones.get("chest").copied() == Some(node)
            || self.bones.get("upperChest").copied() == Some(node);
        let is_hips = self.bones.get("hips").copied() == Some(node);
        let is_upper_leg = self.bones.get("leftUpperLeg").copied() == Some(node)
            || self.bones.get("rightUpperLeg").copied() == Some(node);
        if !is_chest && !is_hips && !is_upper_leg {
            return 1.0;
        }
        let mut delta = 0.0f32;
        for s in &self.body_sliders {
            let val = self.body_slider_values.get(&s.name).copied().unwrap_or(s.default);
            let d = val - s.default;
            if d.abs() < 1e-4 {
                continue;
            }
            let lo = s.name.to_lowercase();
            if is_chest && (lo.contains("breast") || lo.contains("bust") || lo.contains("chest") || lo.contains("implant")) {
                delta += d * 0.12;
            } else if is_hips && (lo.contains("hip") || lo.contains("glute") || lo.contains("butt") || lo.contains("waist")) {
                delta += d * 0.14;
            } else if is_upper_leg && (lo.contains("thigh") || lo.contains("leg")) {
                delta += d * 0.12;
            }
        }
        (1.0 + delta).clamp(0.75, 1.45)
    }

    fn posed_bodies_from(
        &self,
        src: &[(usize, Vec3, Vec3, [f32; 2])],
        world: &[Mat4],
    ) -> Vec<wardrobe::LegContact> {
        src
            .iter()
            .map(|&(node, a, b, [start_radius, end_radius])| {
                let m = &world[node];
                let s = m
                    .x_axis
                    .truncate()
                    .length()
                    .max(m.y_axis.truncate().length())
                    .max(m.z_axis.truncate().length())
                    .max(1e-5);
                let slider_scale = self.body_slider_collider_scale(node);
                wardrobe::LegContact {
                    start: m.transform_point3(a),
                    end: m.transform_point3(b),
                    start_radius: start_radius * s * slider_scale,
                    end_radius: end_radius * s * slider_scale,
                }
            })
            .collect()
    }
    fn normalized_body(&self, body: wardrobe::LegContact) -> wardrobe::LegContact {
        wardrobe::LegContact {
            start: (body.start - self.center) * self.scale,
            end: (body.end - self.center) * self.scale,
            start_radius: body.start_radius * self.scale,
            end_radius: body.end_radius * self.scale,
        }
    }
    /// Unity Humanoid clips speak of a body whose left side is at negative X.
    fn as_humanoid(&self) -> Option<(super::dance::humanoid::Solver, [Option<usize>; super::dance::humanoid::BONES])> {
        use super::dance::humanoid::{names, Solver};
        let neutral = self.world(&self.rest);
        let thumb = ["leftThumbMetacarpal", "rightThumbMetacarpal"].iter().any(|name| self.bones.contains_key(*name));
        let nodes = names(thumb).map(|name| self.bones.get(&name).copied());
        let at = |name: &str| self.bones.get(name).map(|&i| neutral[i].w_axis.truncate());
        let hips = at("hips")?.y;
        let sole = ["leftFoot", "rightFoot", "leftToes", "rightToes"].into_iter().filter_map(at).map(|p| p.y).reduce(f32::min)?;
        // Use the measured rest-pose sole floor `self.ground_y` when available; fallback to foot clearance.
        let ground = if self.ground_y.is_finite() && self.ground_y <= sole + 0.02 && self.ground_y < hips {
            self.ground_y
        } else {
            sole - (hips - sole) * 0.09
        };
        let rest = nodes.map(|node| node.map(|i| neutral[i].w_axis.truncate() * Vec3::new(-1., 1., 1.)));
        Some((Solver::new(rest, ground)?, nodes))
    }
    pub(super) fn supports_humanoid(&self)->bool {self.humanoid.is_some()}

    pub(super) fn motion_node(&self,key:&str)->Option<usize> {
        #[cfg(feature="packages")]
        if let Some(hash)=key.strip_prefix('@') {
            return self.motion_paths.get(&hash.parse::<u32>().ok()?).copied();
        }
        self.bones.get(key).copied()
    }

    fn turn_root(&self,local:&mut [Trs],hips:usize,turn:Quat) {
        if turn==Quat::IDENTITY {return;}
        let parent=self.rest_rotations[hips]*self.rest[hips].r.inverse();
        local[hips].r=(parent.inverse()*turn*parent*local[hips].r).normalize();
    }

    fn translation_layer(&self,local:&mut [Trs],neutral:&[Mat4],
                         offsets:&std::collections::BTreeMap<String,[Vec3;2]>) {
        let height=(self.middle().y-self.ground_y).abs().max(0.001);
        for (bone,[joint,root]) in offsets {
            let Some(i)=self.motion_node(bone) else {continue;};
            let offset=if self.bones.get("hips")==Some(&i) {root} else {joint};
            let parent=self.parents[i].map_or(self.basis,|p|neutral[p]);
            let delta=parent.inverse().transform_vector3(*offset*height);
            if !delta.is_finite() {continue;}
            let before=local[i].t;
            let next=before+delta;
            // Preserve a physical limb's lengths. Helpers and slide joints
            // still retain their authored local translation.
            let limb=["leftLowerArm","rightLowerArm","leftHand","rightHand","leftLowerLeg",
                "rightLowerLeg","leftFoot","rightFoot"].iter().any(|k|self.bones.get(*k)==Some(&i));
            local[i].t=if limb {next.try_normalize().map_or(before,|v|v*before.length())} else {next};
        }
    }

    fn world_into(&self, local: &[Trs], world: &mut Vec<Mat4>) {
        world.resize(local.len(), Mat4::IDENTITY);
        self.update_nodes(local, world, &self.order);
    }
    fn update_branch(&self, local: &[Trs], world: &mut [Mat4], root: usize) {
        let nodes = &self.order[self.subtree[root].clone()];
        debug_assert_eq!(nodes[0], root);
        self.update_nodes(local, world, nodes);
    }
    fn update_chain(&self, local: &[Trs], world: &mut Vec<Mat4>, [a, b, c]: [usize; 3]) {
        if [b, c].into_iter().all(|i| self.subtree[a].contains(&self.subtree[i].start)) {
            self.update_branch(local, world, a);
        } else {
            self.world_into(local, world);
        }
    }
    fn update_nodes(&self, local: &[Trs], world: &mut [Mat4], nodes: &[usize]) {
        for &n in nodes {
            world[n] = self.parents[n].map_or(self.basis, |p| world[p]) * local[n].matrix();
        }
    }
    fn world(&self, local: &[Trs]) -> Vec<Mat4> {
        let mut world = Vec::with_capacity(local.len());
        self.world_into(local, &mut world);
        world
    }
    fn body(&self, world: &[Mat4]) -> Option<super::stance::Body> {
        super::stance::Body::measure(|name| {
            self.bones.get(name).map(|&i| world[i].w_axis.truncate())
        })
    }
    pub(super) fn turn_pivot(&self, state: &Companion) -> Vec3 {
        self.turn_pivots[state.turn_style.support()]
    }
    fn back_pose(&self, local: &mut [Trs], world: &mut Vec<Mat4>, state: &Companion, turn: &back_turn::Frame) {
        let blend = state.back_stance();
        let recoil = state.back_recoil();
        let sway=state.back_sway;
        if blend <= 0. && recoil<=0. && sway==0. && !turn.active() && turn.attention == 0. {
            return;
        }
        let (Some(body), Some(&hips)) = (self.body(world), self.bones.get("hips")) else {
            return;
        };
        let legs = [
            ["leftUpperLeg", "leftLowerLeg", "leftFoot"],
            ["rightUpperLeg", "rightLowerLeg", "rightFoot"],
        ].map(|chain| chain.map(|n| self.bones[n]));
        let feet = legs.map(|[_, _, i]| world[i]);
        let toe_nodes = ["leftToes", "rightToes"].map(|n| self.bones.get(n).copied());
        let toes = std::array::from_fn(|i| toe_nodes[i].map_or(
            feet[i].w_axis.truncate() + body.front * (0.13 * body.length),
            |n| world[n].w_axis.truncate(),
        ));
        let toe_rotations = toe_nodes.map(|node| node.map(|n| hands::rotation(world[n])));
        let marks = turn.marks(self.unscaled(self.turn_pivot(state)), toes);
        let targets = [0, 1].map(|i| turn.foot(i, body, feet[i].w_axis.truncate(), toes[i], marks[i]));
        let (away,twist,dip)=match state.back_variant {
            1=>(0.018,0.27,0.008),
            2=>(0.052,0.13,0.037),
            _=>(0.033,0.19,0.019),
        };
        let impulse=state.back_side*recoil;
        let mut shift = body.shift(blend, recoil) + turn.shift(body, toes, marks)
            +body.length*(body.side*(0.024*sway-away*impulse)-body.up*(dip*recoil+0.006*sway.abs()));
        if turn.active() || recoil>0. || sway!=0. {
            // Sink only as far as the longer reach requires, so IK can keep the toe planted.
            for (i, leg) in legs.iter().enumerate() {
                let [hip, knee, ankle] = leg.map(|j| world[j].w_axis.truncate());
                let reach = 0.998 * (hip.distance(knee) + knee.distance(ankle));
                let d = hip + shift - targets[i].0;
                let height = (reach * reach - d.x * d.x - d.z * d.z).max(0.).sqrt();
                shift.y -= (d.y - height).max(0.) * turn.plant.max(recoil).max(sway.abs());
            }
        }
        let parent = self.parents[hips].map_or(self.basis, |n| world[n]);
        local[hips].t += parent.inverse().transform_vector3(shift);
        self.world_into(local, world);
        turn.upper_body(self, local, world, body);
        if blend <= 0. && recoil<=0. && sway==0. && !turn.active() {
            return;
        }
        for (bone, pitch,yaw,roll) in [
            ("hips", 0.061 * blend + 0.059 * recoil, -0.08*impulse, 0.066*impulse-0.037*sway),
            ("spine", 0.045 * blend - 0.047 * recoil, twist*impulse+0.065*sway, -0.087*impulse),
            ("neck", -0.045 * blend - 0.056 * recoil, 0.13*impulse+0.081*sway, 0.075*impulse+0.038*sway),
        ] {
            if let Some(&i) = self.bones.get(bone).filter(|_| pitch!=0. || yaw!=0. || roll!=0.) {
                let delta=Quat::from_axis_angle(body.up,yaw)*Quat::from_axis_angle(body.front,roll)*body.pitch(pitch);
                hands::world_delta(self, local, world, i, delta);
                self.world_into(local, world);
            }
        }
        for (side, (chain, planted)) in legs.into_iter().zip(feet).enumerate() {
            let rest = chain.map(|i| local[i].r);
            let (goal, foot_rotation) = targets[side];
            let [root, knee, foot] = chain.map(|i| world[i].w_axis.truncate());
            let relative = |p: Vec3| (p - root) / body.length;
            let (knee, foot) = super::ik::solve_leg(
                Vec3::ZERO,
                relative(knee),
                relative(foot),
                relative(goal),
                turn.toe_yaw(side) * body.front,
            );
            self.align_chain(
                local,
                world,
                chain,
                root + knee * body.length,
                root + foot * body.length,
            );
            let ankle = chain[2];
            let delta = foot_rotation * hands::rotation(planted) * hands::rotation(world[ankle]).inverse();
            hands::world_delta(self, local, world, ankle, delta);
            let weight = turn.plant.max(blend).max((recoil*5.).min(1.)).max((sway.abs()*8.).min(1.));
            if weight < 1. {
                for (i, start) in chain.into_iter().zip(rest) {
                    local[i].r = start.slerp(local[i].r, weight).normalize();
                }
            }
            self.world_into(local, world);
            if turn.active() {
                if let (Some(toe), Some(start)) = (toe_nodes[side], toe_rotations[side]) {
                    let delta = turn.toe_yaw(side) * start * hands::rotation(world[toe]).inverse();
                    hands::world_delta(self, local, world, toe, Quat::IDENTITY.slerp(delta, weight));
                    self.world_into(local, world);
                }
            }
        }
    }
    pub(super) fn has_skirt(&self) -> bool {
        self.parts.iter().any(|p| p.cloth.targets().any(|t| matches!(t, Target::Hem(_))))
    }
    pub(super) fn has_hair(&self) -> bool {
        self.parts.iter().any(|p| p.tags.role == Role::Hair)
    }
    pub(super) fn has_outfits(&self) -> bool {
        self.parts.iter().any(|p| p.tags.outfits.is_some())
    }
    /// Apply logical VRM expression intensities without double-stacking symmetric `blink` with
    /// `blinkLeft`/`blinkRight` or stacking closed-eye smiles (`happy`/`relaxed`) on top of `blink`.
    fn apply_vrm_face(
        &self,
        weights: &mut [Vec<f32>],
        channels: &std::collections::HashMap<String, f32>,
        speech_mouth_open: f32,
    ) {
        if self.vrm_face.is_empty() || channels.is_empty() {
            return;
        }
        let has_blink = self.vrm_face.iter().any(|(name, ..)| name == "blink");
        let raw_sym = channels.get("blink").copied().unwrap_or(0.).clamp(0., 1.);
        let side = |wink: &str, arkit: &str| channels.get(wink).copied().unwrap_or(0.)
            .max(channels.get(arkit).copied().unwrap_or(0.)).clamp(0., 1.);
        let raw_l = side("blinkLeft", "eyeBlinkLeft");
        let raw_r = side("blinkRight", "eyeBlinkRight");
        let common_lr = raw_l.min(raw_r);
        let (sym_blink, wink_l, wink_r) = if has_blink {
            let sym = raw_sym.max(common_lr).clamp(0., 1.);
            let wl = (raw_l - sym).max(0.);
            let wr = (raw_r - sym).max(0.);
            (sym, wl, wr)
        } else {
            (0., raw_sym.max(raw_l).clamp(0., 1.), raw_sym.max(raw_r).clamp(0., 1.))
        };
        let eye_close = (sym_blink + wink_l.max(wink_r)).clamp(0., 1.);
        let mouth_open = ["aa", "ih", "ou", "ee", "oh"]
            .iter()
            .map(|k| channels.get(*k).copied().unwrap_or(0.))
            .sum::<f32>()
            .max(speech_mouth_open)
            .clamp(0., 1.);
        for &(ref name, n, i, factor, binary) in &self.vrm_face {
            let mut v = match name.as_str() {
                "blink" => sym_blink,
                "blinkLeft" | "eyeBlinkLeft" => wink_l,
                "blinkRight" | "eyeBlinkRight" => wink_r,
                "happy" | "relaxed" => {
                    channels.get(name.as_str()).copied().unwrap_or(0.)
                        * (1. - eye_close)
                        * (1. - 0.65 * mouth_open)
                }
                "sad" | "angry" => {
                    channels.get(name.as_str()).copied().unwrap_or(0.) * (1. - 0.50 * mouth_open)
                }
                "surprised" => {
                    channels.get(name.as_str()).copied().unwrap_or(0.) * (1. - eye_close)
                }
                other => channels.get(other).copied().unwrap_or(0.),
            };
            if binary {
                v = if v >= 0.5 { 1. } else { 0. };
            }
            let w = (v * factor).clamp(0., 1.);
            if w > 0.001 {
                weights[n][i] = weights[n][i].max(w).clamp(0., 1.);
            }
        }
    }
    fn hem_goal(
        &self,
        s: &Companion,
        zone: crate::Zone,
        side: f32,
        amount: f32,
        world: &[Mat4],
        weights: &[Vec<f32>],
        miss: impl Fn(Vec3) -> f32,
    ) -> Option<Vec3> {
        self.parts
            .iter()
            .filter(|p| p.tags.visible(s))
            .flat_map(|p| {
                p.cloth
                    .lift_grips(zone, side, amount)
                    .map(move |(score, i, delta)| {
                        let mut vertex = p.positions[i];
                        for (d, &w) in p.morphs.iter().zip(&weights[p.node]) {
                            if w != 0. && !d.is_empty() {
                                vertex += d[i] * w;
                            }
                        }
                        let point = if let Some(skin) = p.skin {
                            let skin = &self.skins[skin];
                            p.joint_weights(i)
                                .map(|(slot, weight)| {
                                    let idx = slot as usize;
                                    (world[skin.joints[idx]] * skin.inverse[idx])
                                        .transform_point3(vertex)
                                        * weight
                                })
                                .sum()
                        } else {
                            world[p.node].transform_point3(vertex)
                        };
                        (score, (point - self.center) * self.scale + delta)
                    })
            })
            .map(|(score, p)| ((miss(p) - 0.0002).max(0.), score, p))
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)))
            .map(|(_, _, p)| p)
    }
    pub(super) fn solve_leg_end(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        chain: [usize; 3],
        goal: Vec3,
        forward: Vec3,
    ) {
        let [a, b, c] = chain.map(|i| world[i].w_axis.truncate());
        let (b, c) = super::ik::solve_leg(a, b, c, goal, forward);
        self.align_chain(local, world, chain, b, c);
    }
    fn solve_end(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        chain: [usize; 3],
        goal: Vec3,
        pole: Vec3,
    ) {
        self.solve_end_pole(local, world, chain, goal, pole, 0.0);
    }
    fn solve_end_pole(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        chain: [usize; 3],
        goal: Vec3,
        pole: Vec3,
        pole_weight: f32,
    ) {
        let [a, b, c] = chain.map(|i| world[i].w_axis.truncate());
        let (b, c) = super::ik::solve_pole(a, b, c, goal, pole, pole_weight);
        self.align_chain(local, world, chain, b, c);
    }
    fn align_chain(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        [upper, lower, end]: [usize; 3],
        b: Vec3,
        c: Vec3,
    ) {
        for (joint, child, target) in [(upper, lower, b), (lower, end, c)] {
            let inv = self.parents[joint]
                .map_or(self.basis, |p| world[p])
                .inverse();
            let pivot = world[joint].w_axis.truncate();
            let current = inv
                .transform_vector3(world[child].w_axis.truncate() - pivot)
                .normalize_or_zero();
            let desired = inv.transform_vector3(target - pivot).normalize_or_zero();
            if current.length_squared() > 0.9 && desired.length_squared() > 0.9 {
                local[joint].r = Quat::from_rotation_arc(current, desired) * local[joint].r;
                self.update_branch(local, world, joint);
            }
        }
    }

    pub fn frame(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
    ) -> Model {
        self.frame_motion(clip, state, reach, None)
    }
    pub(super) fn frame_motion(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
    ) -> Model {
        self.evaluate(clip, state, reach, motion, None)
    }
    pub(super) fn frame_nylon(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
        nylon: Option<&mut super::nylon::Simulator>,
    ) -> Model {
        self.evaluate_inner(clip, state, reach, motion, None, false, nylon, None, None)
    }
    pub(super) fn frame_interactive(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
        nylon: &mut super::nylon::Simulator,
        skirt: &mut super::skirt::Simulation,
        grab: &mut grab::Grab,
        gpu: bool,
    ) -> Model {
        self.frame_interactive_recycled339(clip,state,reach,motion,nylon,skirt,grab,gpu,None)
    }
    pub(super) fn frame_interactive_recycled339(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
        nylon: &mut super::nylon::Simulator,
        skirt: &mut super::skirt::Simulation,
        grab: &mut grab::Grab,
        gpu: bool,
        seed: Option<Model>,
    ) -> Model {
        skirt.begin(state.now());
        self.evaluate_mesh(clip, state, reach, motion, None, false, Some(nylon), Some(skirt), Some(grab), gpu,seed)
    }
    #[cfg(feature = "desktop")]
    pub(super) fn room_dimensions(&self)->[f32;2] {
        [(self.rest_hips.y-self.ground_y).clamp(0.4,1.42),self.rest_torso]
    }

    #[cfg(feature = "desktop")]
    pub(super) fn can_recline(&self) -> bool {
        self.bones.contains_key("hips") && self.rest_ankles.iter().all(Option::is_some)
    }

    #[cfg(feature = "desktop")]
    pub(super) fn can_carry(&self) -> bool {
        self.can_recline() && ["leftUpperArm","rightUpperArm","leftHand","rightHand"].iter()
            .all(|&name| self.bones.contains_key(name))
    }

    #[cfg(feature = "desktop")]
    pub(super) fn can_reach_prop(&self) -> bool {
        ["rightUpperArm","rightLowerArm","rightHand"].iter()
            .all(|&name| self.bones.contains_key(name))
    }

    pub(super) fn room_look(&self, (point,weight): (Vec3,f32)) -> (Vec3,f32) {
        let mut origin = self.middle();
        origin.y = self.ground_y;
        (self.scaled(origin+point),weight)
    }

    // Frame the neutral face so live nods and weight shifts remain visible.
    pub(super) fn selfie_anchor(&self) -> Option<(Vec3,f32)> {
        Some((self.scaled(self.rest_head?+Vec3::Y*0.08),self.scale))
    }

    /// The middle of her body at rest, in the rig's own space.
    pub(super) fn middle(&self) -> Vec3 {
        self.rest_hips
    }
    /// The middle of her body during an active authored act or universal knock clip (or rest hips when idle), in rig space.
    pub(super) fn act_middle(&self) -> Vec3 {
        let rest = self.middle();
        if let Some((name, time)) = &self.act {
            let Some(act) = self.acts.get(name) else { return rest };
            let Some((node, pos, weight)) = act.root_at(*time) else { return rest };
            let mut local = self.rest.clone();
            local[node].t = local[node].t.lerp(pos, weight);
            return self.bones.get("hips").map_or(rest, |&hips| self.world(&local)[hips].w_axis.truncate());
        }
        if let Some(time) = self.knock_time {
            return self.knock_middle(time);
        }
        rest
    }
    /// A point of the rig's own space in the view's.
    pub(super) fn scaled(&self, point: Vec3) -> Vec3 {
        (point - self.center) * self.scale
    }
    /// A point of the view's space in the rig's own.
    pub(super) fn unscaled(&self, point: Vec3) -> Vec3 {
        point / self.scale + self.center
    }
    /// Screen pixels per unit of the rig's own space at this scale of the view.
    pub(super) fn pixels(&self, view_scale: f32) -> f32 {
        view_scale * self.scale
    }
    pub(super) fn nylon(&self, part:usize) -> Option<&super::nylon::Mesh> {
        self.parts.get(part)?.nylon.as_ref()
    }
    pub(super) fn has_nylon(&self) -> bool {
        self.parts.iter().any(|part| part.nylon.is_some())
    }
    pub(super) fn damage_nylon(&self, state: &Companion, simulator: &mut super::nylon::Simulator, target: Target) {
        let Target::Stocking { left, row, col } = target else { return; };
        let closest = self.parts.iter().enumerate()
            .filter_map(|(part, primitive)| primitive.nylon.as_ref().filter(|_| primitive.tags.visible(state))
                .map(|mesh| (part, primitive, mesh)))
            .flat_map(|(part, primitive, mesh)| (0..primitive.indices.len() / 3)
                .filter_map(move |face| match primitive.cloth.target(face) {
                    Some(Target::Stocking { left: side, row: y, col: x }) => {
                        let around = col.abs_diff(x);
                        let side_penalty = if side == left { 0u32 } else { 1000 };
                        Some((side_penalty + 4 * u32::from(row.abs_diff(y)) + u32::from(around.min(16 - around)), part, face, mesh))
                    }
                    _ => None,
                }))
            .min_by_key(|&(distance, _, _, _)| distance);
        if let Some((_, part, face, mesh)) = closest {
            simulator.damage(part, mesh, face);
        }
    }
    // Joint weights and the hit skeleton are fixed after import. A morph or a new
    // pose changes the point but never its dominant joint.
    fn hit_targets(&self, part: &Primitive) -> &[Option<Target>] {
        self.hit_groups[part.vertex_group].get_or_init(|| {
            let Some(skin) = part.skin else {
                return vec![self.hit_nodes[part.node]; part.positions.len()].into_boxed_slice();
            };
            (0..part.positions.len()).map(|i| {
                let (joint, _) = part.joint_weights(i).fold((0, -1.0), |best, next| {
                    if next.1 > best.1 { next } else { best }
                });
                self.hit_nodes[self.skins[skin].joints[joint as usize]]
            }).collect()
        })
    }

    fn posed_part(&self, part: &Primitive, weights: &[Vec<f32>], palettes: &[Vec<Mat4>], world: &[Mat4])
        -> (Vec<Vec3>, &[Option<Target>])
    {
        let active = part.morphs.iter().zip(&weights[part.node])
            .filter(|(delta, w)| w.abs() > 1e-4 && !delta.is_empty()).collect::<Vec<_>>();
        let points = part.positions.iter().enumerate().map(|(i, &p)| {
            let p = active.iter().fold(p, |p, (delta, w)| p + delta[i] * **w);
            let point = match part.skin {
                Some(s) => part.skin_point(i, p, &palettes[s]),
                None => world[part.node].transform_point3(p),
            };
            (point - self.center) * self.scale
        }).collect();
        (points, self.hit_targets(part))
    }
    pub(super) fn rest_anchor(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        motion: Option<&super::dance::Sample>,
        target: Target,
    ) -> Option<Vec3> {
        if target.is_limb() || target == Target::Head {
            self.evaluate_inner(clip, state, None, motion, None, true, None, None, None)
                .anchor(target)
        } else {
            self.frame_motion(clip, state, None, motion).anchor(target)
        }
    }
    pub(super) fn evaluate(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
        metrics: Option<&mut serde_json::Value>,
    ) -> Model {
        self.evaluate_inner(clip, state, reach, motion, metrics, false, None, None, None)
    }
    fn evaluate_inner(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
        metrics: Option<&mut serde_json::Value>,
        skeletal_anchors_only: bool,
        nylon: Option<&mut super::nylon::Simulator>,
        skirt: Option<&mut super::skirt::Simulation>,
        grab: Option<&mut grab::Grab>,
    ) -> Model {
        self.evaluate_mesh(clip, state, reach, motion, metrics, skeletal_anchors_only, nylon, skirt, grab, false,None)
    }
    fn evaluate_mesh(
        &self,
        clip: Option<(usize, f32)>,
        state: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::dance::Sample>,
        metrics: Option<&mut serde_json::Value>,
        skeletal_anchors_only: bool,
        mut nylon: Option<&mut super::nylon::Simulator>,
        mut skirt: Option<&mut super::skirt::Simulation>,
        mut grab: Option<&mut grab::Grab>,
        gpu: bool,
        seed: Option<Model>,
    ) -> Model {
        // Runtime census only for the already hash-pinned private QA actor.
        // No ordinary timer, lock, scan or allocation; no timing claim for
        // this diagnostic run (it deliberately gathers per-part metadata).
        #[cfg(all(not(test),feature="room-dev"))]
        let diag491=!skeletal_anchors_only&&self.room_pose.is_some()&&rig491_enabled();
        #[cfg(all(not(test),feature="room-dev"))]
        let nested491=std::cell::Cell::new([0u64;5]);
        #[cfg(all(not(test),feature="room-dev"))]
        let mut face374=(!skeletal_anchors_only && self.room_pose.is_some()
            && (face_stage374_enabled(self.partpack370_mode)||diag491)).then(||face_stage374::Probe::new(diag491));
        // Also reject residual release targets and direct motion requests that bypass picking.
        let reach = reach.filter(|(target, _)| !target.is_limb() || !state.on_ledge());
        let mut local = self.rest.clone();
        let mut weights = self.weights.clone();
        for slider in &self.body_sliders {
            let val = self.body_slider_values.get(&slider.name).copied().unwrap_or(slider.default);
            for &(node, idx) in &slider.binds {
                weights[node][idx] = val;
            }
        }
        if let Some((clip, sec)) = clip.and_then(|(i, t)| self.clips.get(i).map(|c| (c, t))) {
            let time = if clip.duration > 0. {
                sec.rem_euclid(clip.duration)
            } else {
                0.
            };
            for tr in &clip.tracks {
                let next = tr
                    .times
                    .partition_point(|t| *t <= time)
                    .min(tr.times.len() - 1);
                let prev = if time >= tr.times[next] {
                    next
                } else {
                    next.saturating_sub(1)
                };
                let mix = if prev == next || tr.step {
                    0.
                } else {
                    ((time - tr.times[prev]) / (tr.times[next] - tr.times[prev])).clamp(0., 1.)
                };
                let v = &mut local[tr.node];
                match &tr.values {
                    Values::Translation(k) => v.t = k[prev].lerp(k[next], mix),
                    Values::Scale(k) => v.s = k[prev].lerp(k[next], mix),
                    Values::Rotation(k) => v.r = k[prev].slerp(k[next], mix),
                    Values::Weights(k) => {
                        let width = weights[tr.node].len();
                        for (j, w) in weights[tr.node].iter_mut().enumerate() {
                            *w = k[prev * width + j] * (1. - mix) + k[next * width + j] * mix;
                        }
                    }
                }
            }
        }
        if let Some(sample) = motion {
            let neutral = self.world(&self.rest);
            for (name, &delta) in &sample.rotations {
                if let Some(i) = self.motion_node(name) {
                    let basis = self.rest_rotations[i];
                    local[i].r = (self.rest[i].r * basis.inverse() * delta * basis).normalize();
                }
            }
            if let (Some([now, first]), Some((solver, nodes))) = (&sample.human, &self.humanoid) {
                let (pose, start) = (solver.solve(now), solver.solve(first));
                for (turn, node) in pose.turns.iter().zip(nodes) {
                    if let (Some(turn), Some(i)) = (turn, *node) {
                        let basis = self.rest_rotations[i];
                        let delta = Quat::from_xyzw(turn.x, -turn.y, -turn.z, turn.w);
                        local[i].r = (self.rest[i].r * basis.inverse() * delta * basis).normalize();
                    }
                }
                if let Some(hips) = nodes[0] {
                    let stood = neutral[hips].w_axis.truncate();
                    // The solver already measures Y from the target floor. Only the
                    // horizontal origin follows frame zero, which can be a crouch.
                    let origin = Vec3::new(start.hips.x, stood.y, start.hips.z);
                    let moved = sample.root_motion.filter(pose.hips - origin);
                    let mut place = Vec3::new(stood.x - moved.x, stood.y + moved.y, stood.z + moved.z);
                    let parent_inv = self.parents[hips].map_or(self.basis, |i| neutral[i]).inverse();
                    local[hips].t = parent_inv.transform_point3(place);
                    let posed = self.world(&local);
                    let min_sole = ["leftFoot", "rightFoot", "leftToes", "rightToes"]
                        .into_iter()
                        .filter_map(|name| self.bones.get(name).copied())
                        .map(|b| {
                            let rest_clear = (neutral[b].w_axis.y - self.ground_y).max(0.);
                            posed[b].w_axis.y - rest_clear
                        })
                        .fold(f32::INFINITY, f32::min);
                    let hip_h = (stood.y - self.ground_y).max(1e-3);
                    if min_sole.is_finite() {
                        let gap = min_sole - self.ground_y;
                        let lift = if sample.root_motion == super::dance::RootMotion::Locked {
                            gap.max(0.)
                        } else if let Some(clearance) = now.clearance {
                            // Source feet tell us when to leave the floor. The
                            // target skeleton determines where its shoes are.
                            (clearance * hip_h).min(gap.max(0.))
                        } else {
                            let t = ((gap / hip_h - 0.035) / 0.10).clamp(0., 1.);
                            gap * t * t * (3. - 2. * t)
                        };
                        place.y += lift - gap;
                        local[hips].t = parent_inv.transform_point3(place);
                    }
                }
                // Small authored turns of the neck and the head stay; excessive ones ease off:
                // first each joint against its rest, then the head against the chest.
                let ease = |neutral: Quat, pose: Quat, free: f32, most: f32| {
                    let angle = neutral.angle_between(pose).to_degrees();
                    if angle <= free {
                        return pose;
                    }
                    let band = most - free;
                    neutral.slerp(pose, (free + band * (1. - (-(angle - free) / band).exp())) / angle)
                };
                for (name, free, most) in [("neck", 20., 34.), ("head", 32., 54.)] {
                    if let Some(&i) = self.bones.get(name) {
                        local[i].r = ease(self.rest[i].r, local[i].r, free, most);
                    }
                }
                let chest = ["upperChest", "chest", "spine"].iter().find_map(|name| self.bones.get(*name));
                if let (Some(&head), Some(&chest)) = (self.bones.get("head"), chest) {
                    if let Some(parent) = self.parents[head] {
                        let posed = self.world(&local);
                        let relaxed = hands::rotation(posed[chest]) * hands::rotation(neutral[chest]).inverse() * hands::rotation(neutral[head]);
                        let eased = ease(relaxed, hands::rotation(posed[head]), 53., 72.);
                        local[head].r = (hands::rotation(posed[parent]).inverse() * eased).normalize();
                    }
                }
            }
            if let Some(&hips) = self.bones.get("hips") {
                self.turn_root(&mut local,hips,sample.root_turn);
                let feet = ["leftFoot", "rightFoot"]
                    .into_iter()
                    .filter_map(|k| self.bones.get(k).map(|&i| neutral[i].w_axis.y))
                    .collect::<Vec<_>>();
                let h = if feet.is_empty() {
                    1. / self.scale
                } else {
                    (neutral[hips].w_axis.y - feet.iter().sum::<f32>() / feet.len() as f32).abs()
                };
                local[hips].t += self.parents[hips]
                    .map_or(self.basis, |i| neutral[i])
                    .inverse()
                    .transform_vector3(sample.hips * h);
            }
            self.translation_layer(&mut local,&neutral,&sample.translations);
            let mut channels: std::collections::HashMap<String, f32> = sample.expressions.iter()
                .map(|(name, &value)| (name.clone(), value)).collect();
            for (name, value) in [("lookLeft", sample.look.x), ("lookRight", -sample.look.x),
                                  ("lookUp", sample.look.y), ("lookDown", -sample.look.y)] {
                channels.entry(name.to_owned()).or_insert(value.max(0.));
            }
            let blink = |name: &str| matches!(name, "blink" | "blinkLeft" | "blinkRight" | "eyeBlinkLeft" | "eyeBlinkRight");
            let replaces_blink = channels.keys().any(|name| blink(name));
            for (name, node, index, ..) in &self.vrm_face {
                if channels.contains_key(name) || (replaces_blink && blink(name)) {
                    weights[*node][*index] = 0.;
                }
            }
            self.apply_vrm_face(&mut weights, &channels, 0.);
            if sample.look.length_squared() > 0. {
                for key in ["leftEye", "rightEye"] {
                    if !sample.rotations.contains_key(key) {
                        if let Some(&i) = self.bones.get(key) {
                            let yaw = (sample.look.x.clamp(-0.6, 0.6) * 0.30)
                                .clamp(-self.eye_limits[0], self.eye_limits[0]);
                            let pitch = (sample.look.y.clamp(-0.5, 0.5) * 0.22)
                                .clamp(-self.eye_limits[2], self.eye_limits[1]);
                            let dir = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
                            let basis = self.rest_rotations[i];
                            local[i].r *= basis.inverse() * dir * basis;
                        }
                    }
                }
            }
        }
        let live = self.live_pose.as_deref().filter(|_| {
            motion.is_none()
                && clip.is_none()
                && state.activity() != Activity::Dance
                && self.act.is_none()
                && self.knock_time.is_none()
        });
        let ledge_motion = self.room_pose.is_none() && state.ledge_seat_blend > 0.
            && motion.is_none() && clip.is_none() && self.act.is_none()
            && self.knock_time.is_none() && state.activity() != Activity::Dance;
        let live_mix = if live.is_some() {
            let t = self.live_blend.clamp(0., 1.);
            t * t * (3. - 2. * t)
        } else {
            0.
        };
        let task_frame = task_anim::frame();
        let turn = if motion.is_none() && clip.is_none() && state.activity() == Activity::Idle
            && self.act.is_none() && self.knock_time.is_none() && task_frame.is_none()
            && reach.is_none() && state.contact.is_none() && !grab.as_deref().is_some_and(|g| g.active())
            && state.effect().is_none()
        {
            back_turn::Frame::sample(state)
        } else {
            back_turn::Frame::default()
        };
        let warmup_active = self.warmup.filter(|&(_, w)| {
            w > 1e-3
                && motion.is_none()
                && clip.is_none()
                && state.activity() == Activity::Idle
                && self.act.is_none()
                && self.knock_time.is_none()
                && state.back_stance() <= 0.01 && !turn.active() && turn.attention == 0.
        });
        let mut world = self.world(&local);
        let room_live = self.room_pose.is_some() && live.is_some();
        let garment = ((self.bound && (self.standing || live.is_some()) || room_live)
            && motion.is_none() && clip.is_none())
            .then(|| self.garment(state));
        // Fade standing weight shifts out of the support pose while keeping the live face.
        let body_mix = live_mix * (1. - turn.turning)
            * if ledge_motion { 1. - state.ledge_seat_blend } else { 1. };
        if let Some(bands) = garment.as_ref().filter(|_| self.bound && self.standing) {
            let stand_live = live.filter(|_| body_mix >= 0.999 && warmup_active.is_none());
            self.stand_arms(&mut local, &mut world, bands, stand_live);
        }
        let base_standing_local = (body_mix > 0. && (body_mix < 0.999 || warmup_active.is_some()))
            .then(|| local.clone());
        let mut vrm_channels = std::collections::HashMap::<String, f32>::new();
        let intro_spin = warmup_active.is_some_and(|(t, _)| t < intro::duration());
        if let Some((t, w)) = warmup_active {
            self.apply_intro(&mut local, &mut world, &mut vrm_channels, t, w);
        }
        let room_motion=self.room_pose.or_else(||self.selfie.map(|_|RoomMotion::default()))
            .filter(|_|state.activity()==Activity::Idle
            && motion.is_none() && clip.is_none() && self.act.is_none() && self.knock_time.is_none()
            && state.avatar_swap_time.is_none() && warmup_active.is_none() && task_frame.is_none());
        let room_rest = room_motion.map_or(0., |r| {
            body_mix * (1. - turn.plant) * (1. - r.prop_weight()) * live.map_or(0., |p| p.room_idle.unwrap_or(1.))
        });
        let room_motion = room_motion.filter(|_| !turn.active());
        if let Some(pose) = live {
            if let Some(mut live_local) = base_standing_local {
                self.apply_live(pose, &mut live_local);
                for (dst, src) in local.iter_mut().zip(&live_local) {
                    dst.r = dst.r.slerp(src.r, body_mix).normalize();
                    dst.t = dst.t.lerp(src.t, body_mix);
                }
            } else if body_mix > 0. {
                self.apply_live(pose, &mut local);
            }
            self.world_into(&local, &mut world);
            // Measure low arms in the source torso frame. The procedural hip
            // roll changes the thigh axis, not the intended shoulder angle.
            if let Some(bands) = garment.as_ref().filter(|_| room_rest > 0.001 && !pose.hem_contact) {
                self.relax_room_arms(&mut local, &mut world, bands, room_rest);
            }
            let room_pat = self.room_pose.is_some() && !state.hammer
                && state.contact.as_ref().is_some_and(|c| c.target == Target::Head);
            // Soft contacts fade the stance in tick_live. Limb IK still owns its support.
            let settling = self.live_step_mix > 0.
                && !reach.is_some_and(|(t, _)| t.is_limb())
                && !state.contact.as_ref().is_some_and(|c| c.target.is_limb());
            if (self.live_weight_shift > 1e-4 || self.live_support.abs() > 1e-4)
                && state.activity() == Activity::Idle
                && self.room_pose.is_none_or(|r| r.idle>0.001 && r.carry.is_none())
                && (settling || room_pat || (reach.is_none() && state.contact.is_none()))
                && state.avatar_swap_time.is_none()
                && !grab.as_deref().is_some_and(|g| g.active())
                && warmup_active.is_none()
                && task_frame.is_none()
            {
                let standing = (1. - turn.plant) * self.room_pose.map_or(1., |r| {
                    r.idle * (1. - r.preload.abs()) * (1. - r.prop_weight()) * (1. - r.weight)
                });
                let ws = self.live_weight_shift * body_mix * standing;
                self.weight_shift(&mut local, &mut world, pose.time_ms as f32 * 0.001, ws, self.live_support * body_mix * standing);
            }
            if !pose.face.is_empty() && live_mix > 1e-3 {
                let gaze_override = self
                    .look
                    .map_or(0., |(_, w)| w)
                    .max(turn.turning)
                    .max(turn.attention)
                    .max(if reach.is_some_and(|(t, _)| t.is_limb()) { 1. } else { 0. })
                    .clamp(0., 1.);
                let mut scaled_face = std::collections::BTreeMap::new();
                for (name, &val) in &pose.face {
                    let is_eye_look = name.starts_with("eyeLook") || name.starts_with("look");
                    let factor = if is_eye_look {
                        live_mix * (1.0 - gaze_override)
                    } else {
                        live_mix
                    };
                    if factor > 1e-4 {
                        scaled_face.insert(name.clone(), val * factor);
                    }
                }
                accumulate_arkit_into_vrm(&scaled_face, &mut vrm_channels);
            }
        }
        self.step(&mut local, &mut world, state);
        let mut reported_gaze = Vec3::ZERO;
        let mut can = None;
        let mut hem_targets = [None; 2];
        let live_mouth = live.is_some_and(|p| {
            p.face.iter().any(|(k, &v)| {
                v > 0.02
                    && (k.starts_with("jaw")
                        || k.starts_with("mouth")
                        || matches!(k.as_str(), "aa" | "ih" | "ou" | "ee" | "oh"))
            })
        });
        // The silent layer uses expression shapes only, so it cannot invent lip sync.
        let quiet_room=room_motion.filter(|_|state.contact.is_none() && reach.is_none()
            && !grab.as_deref().is_some_and(|g|g.active()) && state.reaction()==Reaction::Neutral
            && self.speech==super::SpeechPose::default() && !live_mouth);
        if let Some(action)=quiet_room {
            let time = state.now() as f32 * 0.001;
            let pulse = |period:f32, offset:f32, span:f32| {
                let t = (time+offset).rem_euclid(period)/span;
                let x = (1.-(2.*t-1.).abs()).clamp(0.,1.);
                x*x*(3.-2.*x)
            };
            let free=(1.-state.affection).clamp(0.,1.);
            let strength = free*room_rest*(self.live_weight_shift*1.12).clamp(0.,1.);
            let beat=|t:f32| (std::f32::consts::PI*t).sin().powi(2);
            let glance=action.preload.abs()+action.pivot.map_or(0.,|(_,t)|beat((t*1.66).min(1.)));
            let settle=action.relax.map_or(0.,|s|beat(s.sit)+beat(((s.time-0.60)/0.40).clamp(0.,1.))
                +0.74*beat(s.blanket))
                +action.perch.map_or(0.,|s|beat(s.drop));
            let warmth = (0.32*pulse(10.73,0.6,3.8)+0.15*pulse(16.16,7.2,3.2))*strength+0.086*settle*free;
            let interest = 0.21*pulse(12.37,7.3,1.93)*strength+0.105*glance*free;
            let relax = 0.16*pulse(8.31,5.6,2.4)*strength+0.178*settle*free;
            for (name,value) in [("happy",warmth),("surprised",interest),("relaxed",relax),
                ("mouthSmileLeft",warmth),("mouthSmileRight",warmth*0.91),
                ("browOuterUpLeft",interest),("browOuterUpRight",interest*0.75),
                ("eyeSquintLeft",relax),("eyeSquintRight",relax)] {
                if value>0.002 {
                    let channel=vrm_channels.entry(name.to_owned()).or_default();
                    *channel=(*channel).max(value);
                }
            }
        }
        let touch = if motion.is_none() && clip.is_none() && self.act.is_none()
            && self.knock_time.is_none() && warmup_active.is_none()
            && state.activity() == Activity::Idle && state.avatar_swap_time.is_none()
            && state.effect().is_none() && !turn.active()
            && self.room_pose.is_none_or(|p| p.carry.is_none() && p.serving.is_none() && p.fixture.is_none())
        {
            grab.as_deref_mut().map(|g| g.response(state, self.room_pose.is_some()))
        } else { None };
        let mut speech_mouth_open = 0f32;
        if motion.is_none() {
            if clip.is_none() && !live_mouth && self.speech != super::SpeechPose::default() {
                let speech = self.speech;
                speech_mouth_open = speech
                    .vowels
                    .iter()
                    .copied()
                    .fold(0.0f32, f32::max)
                    .max(speech.opening())
                    .clamp(0., 1.);
                let mut missing = [0.; 5];
                for (slot, (&v, binds)) in speech
                    .vowels
                    .iter()
                    .zip(&self.speech_bindings[..5])
                    .enumerate()
                {
                    if binds.is_empty() {
                        missing[slot] = v;
                    }
                    for &(n, i, w) in binds {
                        weights[n][i] = weights[n][i].max(v * w);
                    }
                }
                let open = super::SpeechPose {
                    vowels: missing,
                    ..speech
                }
                .opening();
                if self.speech_bindings[5].is_empty() {
                    if let Some(&i) = self.bones.get("jaw") {
                        hands::world_delta(
                            self,
                            &mut local,
                            &world,
                            i,
                            Quat::from_rotation_x(open * 0.28),
                        );
                    }
                } else {
                    for &(n, i, w) in &self.speech_bindings[5] {
                        weights[n][i] = weights[n][i].max(open * w);
                    }
                }
                for (bone, tilt, sway) in [
                    ("head", speech.nod, speech.sway),
                    ("chest", speech.nod * 0.2, speech.sway * 0.25),
                ] {
                    if let Some(&i) = self.bones.get(bone) {
                        hands::world_delta(
                            self,
                            &mut local,
                            &world,
                            i,
                            Quat::from_rotation_x(tilt) * Quat::from_rotation_z(sway),
                        );
                    }
                }
            }
            if let Some(&n) = self.bones.get("head") {
                let tilt = match state.reaction() {
                    Reaction::Puzzled if touch.as_ref().is_some_and(|r| r.held_side != 0.)
                        || (state.contact.is_none() && grab.as_deref().is_some_and(|g| g.active())) => 0.,
                    Reaction::Puzzled => {
                        let side = match state.contact.as_ref().map(|c| c.target) {
                            Some(Target::LeftHand | Target::LeftFoot) => -1.,
                            _ => 1.,
                        };
                        let t = (state.reaction_age_ms() as f32 / 330.).min(1.);
                        side * 0.16 * t * t * (3. - 2. * t)
                    }
                    Reaction::Embarrassed => -0.095 * state.back_recoil(),
                    _ => 0.,
                };
                if tilt.abs() > 1e-5 {
                    let front = self.body(&world).map_or(Vec3::Z, |b| b.front);
                    hands::world_delta(self, &mut local, &world, n, Quat::from_axis_angle(front, tilt));
                }
            }
            if let Some(response) = &touch {
                for (key, v) in [("blink", response.blink), ("browInnerUp", response.brow)] {
                    if v > 0.001 {
                        let channel = vrm_channels.entry(key.to_owned()).or_default();
                        *channel = (*channel).max(v);
                    }
                }
                response.apply(self, &mut local, &mut world);
            } else if state.affection > 0. {
                for (name, share) in [("spine", 0.28), ("chest", 0.26), ("neck", 0.26), ("head", 0.20)] {
                    if let Some(&bone) = self.bones.get(name) {
                        let amount = state.affection * share * std::f32::consts::PI / 180.;
                        let turn = Quat::from_rotation_x(-5. * amount)
                            * Quat::from_rotation_z(-13. * state.head_lean * amount);
                        hands::world_delta(self, &mut local, &world, bone, turn);
                        self.world_into(&local, &mut world);
                    }
                }
            }
            if state.activity() == Activity::Dance
                && clip.is_none_or(|(i, _)| i >= self.clips.len())
            {
                if let Some(&hips) = self.bones.get("hips") {
                    let wave = (state.now() as f32 * 0.0048).sin();
                    let front = self.body(&world).map_or(Vec3::Z, |b| b.front);
                    hands::world_delta(self, &mut local, &world, hips, Quat::from_axis_angle(front, 0.075 * wave));
                }
            }
            self.world_into(&local, &mut world);
            if clip.is_none() && self.room_pose.is_none_or(|p|p.carry.is_none()) {
                self.back_pose(&mut local, &mut world, state, &turn);
                if let Some(pose) = live.filter(|_| turn.turning > 0. && live_mix > 0.) {
                    turn.apply_live_sway(self, &mut local, &mut world, pose, live_mix);
                }
            }
            // Both absolute and standing-relative rotations need clearance before contact IK.
            if let Some(mut bands) = garment.filter(|_| warmup_active.is_none()
                && !matches!(state.activity(), Activity::Lift(_))
                && !live.is_some_and(|pose| pose.hem_contact)) {
                if let Some(simulation) = skirt.as_deref().filter(|_| live.is_some() && !turn.active()) {
                    self.include_skirt_motion(&mut bands, &world, state, simulation);
                }
                self.clear_arms(&mut local, &mut world, &bands);
            }
            // Preserve only the five pre-IK transforms used for aiming and balance.
            let head = self.bones.get("head").map(|&i| self.scaled(world[i].w_axis.truncate()));
            let limbs = [
                (
                    Target::LeftHand,
                    "leftHand",
                    "leftLowerArm",
                    "leftUpperArm",
                    1.,
                ),
                (
                    Target::RightHand,
                    "rightHand",
                    "rightLowerArm",
                    "rightUpperArm",
                    -1.,
                ),
                (
                    Target::LeftFoot,
                    "leftFoot",
                    "leftLowerLeg",
                    "leftUpperLeg",
                    1.,
                ),
                (
                    Target::RightFoot,
                    "rightFoot",
                    "rightLowerLeg",
                    "rightUpperLeg",
                    -1.,
                ),
            ].map(|(part, end, mid, arm, sign)| {
                let initial = self.bones.get(end).map(|&i| (i, world[i]));
                (part, initial, mid, arm, sign)
            });
            let foot_grab = state.foot_grip.zip(reach)
                .filter(|(grip, (target, _))| grip.target == *target);
            let mut balance = 0.;
            for &(ref name, ..) in &self.vrm_face {
                if name.starts_with("look") {
                    continue;
                }
                let strength = Expression::strength_for(name, state, Vec3::ZERO,
                    touch.as_ref().map_or(0., |r| r.ease_eyes));
                if strength > 0. {
                    let e = vrm_channels.entry(name.clone()).or_insert(0.);
                    *e = e.max(strength);
                }
            }
            if let Some((target, p)) =
                reach.filter(|(t, _)| foot_grab.is_none() && grab.is_none() && matches!(t, Target::LeftFoot | Target::RightFoot))
            {
                let (bone, sign) = if target == Target::LeftFoot {
                    ("leftFoot", 1.)
                } else {
                    ("rightFoot", -1.)
                };
                if let (Some(&foot), Some(&hips)) = (self.bones.get(bone), self.bones.get("hips")) {
                    let initial =
                        (world[foot].transform_point3(Vec3::ZERO) - self.center) * self.scale;
                    balance = -sign
                        * ((p.y - initial.y).max(0.) + (p.x - initial.x).abs() * 0.4)
                            .clamp(0., 0.65)
                        * 0.23;
                    let delta = Vec3::new(balance * 0.7, -balance.abs() * 0.2, 0.) / self.scale;
                    let inv = self.parents[hips]
                        .map_or(self.basis, |p| world[p])
                        .inverse();
                    local[hips].t += inv.transform_vector3(delta);
                    self.update_branch(&local, &mut world, hips);
                    for (name, amount) in [
                        ("spine", -0.55),
                        ("chest", -0.28),
                        ("leftShoulder", 0.48),
                        ("rightShoulder", -0.48),
                    ] {
                        if let Some(&i) = self.bones.get(name) {
                            hands::world_delta(
                                self,
                                &mut local,
                                &world,
                                i,
                                Quat::from_rotation_z(balance * amount),
                            );
                            self.update_branch(&local, &mut world, i);
                        }
                    }
                }
            }
            for (part, initial, mid, arm, sign) in limbs {
                let foot = matches!(part, Target::LeftFoot | Target::RightFoot);
                if foot && foot_grab.is_some() { continue; }
                let hand0 = initial.map(|(_, pose)| self.scaled(pose.w_axis.truncate()));
                let mut pole_override: Option<(Vec3, f32)> = None;
                let to = if let Some((_, p)) = reach.filter(|(t, _)| *t == part && grab.is_none()) {
                    Some(p)
                } else if !foot && self.room_pose.is_none()
                    && state.pet_joy() > 0.
                    && self.knock_time.is_none()
                    && !matches!(state.activity(), Activity::Lift(_))
                    && !matches!(state.effect(), Some((crate::Effect::Spray, _)))
                    && reach.is_none_or(|(t, _)| t != part)
                    && !state.contact.as_ref().is_some_and(|c| c.target == part)
                    && !grab.as_deref().is_some_and(|g| g.holding_hand(part == Target::LeftHand))
                {
                    let t = state.pet_joy();
                    let body = self.body(&world);
                    let up = body.map_or(Vec3::Y, |b| b.up);
                    let front = body.map_or(Vec3::Z, |b| b.front);
                    let side_out = up.cross(front).try_normalize().unwrap_or(Vec3::X) * sign;
                    // Actively swing elbows wide outward to the sides so arms clear the chest
                    // and clothing on EVERY skeleton (Ani, Mita, Miyabi, any VRM).
                    pole_override = Some((side_out * 1.25 - up * 0.28 + front * 0.14, t));
                    let arc = 4. * t * (1. - t);
                    head.zip(hand0).map(|(h, from)| {
                        let goal = h + side_out * 0.125 - up * 0.020 + front * 0.210;
                        from.lerp(goal, t) + side_out * (0.18 * arc) + up * (0.02 * arc) + front * (0.16 * arc)
                    })
                } else if part == Target::LeftHand
                    && self.act.is_none()
                    && self.knock_time.is_none()
                    && matches!(
                        state.effect(),
                        Some((crate::Effect::Spray, _)) if grab.is_none()
                    )
                {
                    pole_override = Some((Vec3::new(sign * 0.65, -0.50, -0.35), 0.0));
                    head.zip(hand0).map(|(h, hand)| {
                        let (_, p) = state.effect().unwrap();
                        let amount = (p * 5.).min(1.).min((1. - p) * 5.);
                        let offset = Vec3::new(0.24, -0.03, 0.14);
                        hand.lerp(h + offset, amount)
                    })
                } else if balance != 0. {
                    hand0.map(|p| {
                        p + if foot {
                            Vec3::ZERO
                        } else {
                            Vec3::new(sign * balance.abs(), balance.abs(), 0.)
                        }
                    })
                } else if let Activity::Lift(zone) = state.activity() {
                    if !foot && wardrobe::lift_uses_hand(zone, sign) {
                        pole_override = Some((Vec3::new(sign * 0.90, -0.15, -0.35), 0.0));
                        let (reach_w, lift_w) = state.lift_phase();
                        let arc = 4. * reach_w * (1. - reach_w);
                        hand0.map(|h| {
                            let goal = self
                                .hem_goal(state, zone, sign, lift_w, &world, &weights, |_| 0.)
                                .unwrap_or(Vec3::new(sign * 0.17, -0.08 + 0.20 * lift_w, 0.17));
                            let palm = self
                                .hands
                                .iter()
                                .find(|hand| hand.side == if sign > 0. { "left" } else { "right" })
                                .map_or(Vec3::ZERO, |hand| {
                                    Vec3::new(sign * 0.14 * hand.length, hand.length * 1.05, 0.025)
                                });
                            h.lerp(goal + palm, reach_w)
                                + Vec3::new(sign * 0.03 * arc, 0., 0.06 * arc)
                        })
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let (Some(to), Some((hand, authored)), Some(&mid), Some(&arm)) = (
                    to,
                    initial,
                    self.bones.get(mid),
                    self.bones.get(arm),
                ) {
                    if foot {
                        let leg_fwd = self.body(&world).map_or_else(
                            || {
                                Quat::from_rotation_y(
                                    -state.turn_yaw(),
                                ) * Vec3::Z
                            },
                            |b| b.front,
                        );
                        self.solve_leg_end(
                            &mut local,
                            &mut world,
                            [arm, mid, hand],
                            to / self.scale + self.center,
                            leg_fwd,
                        );
                    } else {
                        let (pole, pole_weight) = pole_override.unwrap_or((-Vec3::Z, 0.0));
                        self.solve_end_pole(
                            &mut local,
                            &mut world,
                            [arm, mid, hand],
                            to / self.scale + self.center,
                            pole,
                            pole_weight,
                        );
                    }
                    if foot && reach.is_some_and(|(p, _)| p == part) {
                        let base = (authored.w_axis.truncate() - self.center) * self.scale;
                        let strength = ((to - base).length() / 0.43).clamp(0., 1.);
                        let desired = Quat::from_rotation_z(-sign * 0.14 * strength)
                            * Quat::from_rotation_x(-0.34 * strength)
                            * hands::rotation(authored);
                        let delta =
                            hands::limit(desired * hands::rotation(world[hand]).inverse(), 1.30);
                        hands::world_delta(
                            self,
                            &mut local,
                            &world,
                            hand,
                            Quat::IDENTITY.slerp(delta, strength),
                        );
                        self.update_branch(&local, &mut world, hand);
                    } else if foot && balance != 0. {
                        let delta = hands::limit(
                            hands::rotation(authored)
                                * hands::rotation(world[hand]).inverse(),
                            1.1,
                        );
                        hands::world_delta(self, &mut local, &world, hand, delta);
                        self.update_branch(&local, &mut world, hand);
                    }
                }
            }
            if let Some((grip, (_, target))) = foot_grab {
                self.lift_foot(&mut local, &mut world, grip, target);
            }
            let spraying = grab.is_some() && matches!(state.effect(), Some((crate::Effect::Spray, _)));
            for (h, edge) in self.hands.iter().zip(&mut hem_targets) {
                let held_part = if h.side == "left" {
                    Target::LeftHand
                } else {
                    Target::RightHand
                };
                // The can is held by the right hand, posed after these; never twist a hand held by the user.
                if (spraying && h.side == "left")
                    || reach.is_some_and(|(t, _)| t == held_part)
                    || state.contact.as_ref().is_some_and(|c| c.target == held_part)
                    || grab.as_deref().is_some_and(|g| g.holding_hand(h.side == "left"))
                {
                    continue;
                }
                h.apply(
                    self,
                    &mut local,
                    &mut world,
                    state,
                    balance,
                    &weights,
                    reach.is_none(),
                    edge,
                );
            }
            if let Some(grab) = grab.as_deref() {
                grab.snap(self, &mut local, &mut world);
                // The can comes in the view's space, its sizes with it.
                can = grab.paint(self, &mut local, &mut world).map(|mut can| {
                    can.position = self.scaled(can.position);
                    for drop in &mut can.drops {
                        *drop = self.scaled(*drop);
                    }
                    (can, self.scale)
                });
            }
        }
        let act = self.act.as_ref().and_then(|(name, time)| Some((self.acts.get(name)?, *time)));
        if let Some(time) = self.knock_time.filter(|_| act.is_none()) {
            self.apply_knock(&mut local, &mut world, &mut vrm_channels, time);
        }
        #[cfg(feature="desktop")]
        if let Some(frame)=&self.interaction {
            for (name,&value) in &frame.expressions {
                let channel=vrm_channels.entry(name.clone()).or_default();
                *channel=channel.max(value);
            }
            if frame.look.length_squared()>0. {
                for (key,value) in [("lookLeft",frame.look.x),("lookRight",-frame.look.x),
                        ("lookUp",frame.look.y),("lookDown",-frame.look.y)] {
                    vrm_channels.insert(key.to_owned(),value.max(0.));
                }
            }
        }
        self.apply_vrm_face(&mut weights, &vrm_channels, speech_mouth_open);
        let mut launch_window = None;
        let mut notebook = None;
        if let Some((act, time)) = act {
            act.apply(self, &mut local, &mut weights, time);
            self.world_into(&local, &mut world);
        } else if self.knock_time.is_none() && state.activity() == Activity::Idle
            && reach.is_none() && state.contact.is_none() && !grab.as_deref().is_some_and(|g| g.active())
        {
            match task_frame {
                Some(task_anim::TaskFrame::Launch(time, variant)) if state.avatar_swap_time.is_none() => {
                    launch_window = task_anim::apply_pose(self, &mut local, &mut world, &mut weights, time, variant);
                }
                Some(task_anim::TaskFrame::Notebook(t)) if motion.is_none() && clip.is_none()
                    && !intro_spin && state.effect().is_none() => {
                    notebook = notebook::pose(self, &mut local, &mut world, t);
                }
                _ => {}
            }
        }
        let carry = state.torso_hold;
        let lean = state.torso_lean;
        let recoil = state.head_impact.angle;
        let roll = state.head_impact.roll;
        if carry > 0. || recoil != 0. || roll != 0. {
            // Turn into a readable ~3/4 silhouette first when held by the torso so subsequent
            // spine, arm and leg bends happen cleanly in her turned anatomical sagittal plane.
            if carry > 0. {
                let up0 = self.body(&world).map_or(Vec3::Y, |b| b.up);
                if let Some(&hips) = self.bones.get("hips") {
                    let carry_yaw = (0.58 + 0.16 * lean) * carry;
                    hands::world_delta(
                        self,
                        &mut local,
                        &world,
                        hips,
                        Quat::from_axis_angle(up0, carry_yaw),
                    );
                    self.world_into(&local, &mut world);
                    let body_turned = self.body(&world);
                    let up_t = body_turned.map_or(Vec3::Y, |b| b.up);
                    let fwd_t = body_turned.map_or(Vec3::Z, |b| b.front);
                    let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
                    local[hips].t += parent
                        .inverse()
                        .transform_vector3((up_t * 0.08 - fwd_t * 0.025) * (carry / self.scale));
                    self.update_branch(&local, &mut world, hips);
                }
            }
            let body = self.body(&world);
            let pitch = body.map_or(Vec3::X, |b| b.up.cross(b.front).normalize());
            let forward = body.map_or(Vec3::Z, |b| b.front);
            let up = body.map_or(Vec3::Y, |b| b.up);
            let dangle = (state.now() as f32 * 0.0042).sin() * 0.045 * carry;
            for (name, bend, sway, twist) in [
                ("hips", 0.64 * carry, 0.20 * lean, 0.),
                ("spine", 0.15 * carry, 0.13 * lean, -0.04 * carry),
                ("chest", -0.12 * recoil + 0.09 * carry, 0.12 * roll + 0.10 * lean, -0.08 * carry),
                ("neck", 0.42 * recoil - 0.30 * carry, 0.4 * roll, -0.12 * carry),
                ("head", 0.78 * recoil - 0.40 * carry, 0.66 * roll - 0.08 * lean, -0.18 * carry),
                ("leftUpperArm", -0.92 * carry, 0.12 * carry + 0.24 * lean, 0.),
                ("rightUpperArm", -0.84 * carry, -0.12 * carry + 0.24 * lean, 0.),
                ("leftLowerArm", -0.24 * carry, -0.05 * carry, 0.),
                ("rightLowerArm", -0.24 * carry, 0.05 * carry, 0.),
                ("leftUpperLeg", -0.60 * carry - dangle, 0.05 * carry + 0.26 * lean, 0.),
                ("rightUpperLeg", -0.48 * carry + dangle, -0.05 * carry + 0.26 * lean, 0.),
                ("leftLowerLeg", 0.30 * carry + 0.5 * dangle, 0., 0.),
                ("rightLowerLeg", 0.42 * carry - 0.5 * dangle, 0., 0.),
                ("leftFoot", 0.36 * carry, 0., 0.),
                ("rightFoot", 0.40 * carry, 0., 0.),
            ] {
                if bend == 0. && sway == 0. && twist == 0. { continue; }
                if let Some(&bone) = self.bones.get(name) {
                    let delta = Quat::from_axis_angle(up, twist)
                        * Quat::from_axis_angle(pitch, bend)
                        * Quat::from_axis_angle(forward, sway);
                    hands::world_delta(self, &mut local, &world, bone, delta);
                    self.update_branch(&local, &mut world, bone);
                }
            }
        }
        // Solve direct contacts on the pose the player actually picked. The
        // previous frame and the release blend must share this same space.
        if let Some(pose) = self.room_pose.filter(|p| motion.is_none() && clip.is_none()
            && p.carry.is_none() && state.avatar_swap_time.is_none()) {
            if pose.preload.abs()>0.001 {
                self.weight_shift(&mut local,&mut world,0.,0.,0.54*pose.preload);
            }
            if let Some(relax)=pose.relax {
                self.relax_pose(&mut local,&mut world,relax);
            } else if let Some(perch)=pose.perch {
                self.beanbag_pose(&mut local,&mut world,perch);
            } else if let Some((angle, t)) = pose.pivot {
                self.turn_step(&mut local, &mut world, angle, t);
            } else if pose.weight > 0.001 {
                self.walk_cycle(&mut local, &mut world, pose);
            }
        }
        if let Some(sample) = motion {
            self.clip_ground(&mut local, &mut world, sample.foot_ik);
        } else if ledge_motion {
            self.sit_on_ledge(&mut local, &mut world, state, reach.map(|(target, _)| target));
        }
        #[cfg(feature="desktop")]
        if let Some(frame)=self.interaction.as_deref().filter(|_|motion.is_none()
            && clip.is_none() && self.act.is_none() && state.avatar_swap_time.is_none()) {
            self.apply_interaction(&mut local,&mut world,frame);
        }
        let used_grab = grab.is_some();
        if let Some(grab) = grab.as_deref_mut() {
            let pointer = if motion.is_none() {
                reach.filter(|(target, _)| target.is_limb())
                    .map(|(target, point)| (target, self.unscaled(point)))
            } else {
                None
            };
            grab.transition(
                self,
                &mut local,
                &mut world,
                &mut weights,
                state,
                motion.map(|_| self.dance_index.unwrap_or(0)),
                clip.map(|(idx, _)| idx),
                self.act.is_some() || self.knock_time.is_some(),
                live.map(|p| p.time_ms),
                warmup_active.is_some(),
                pointer.map(|v| v.0),
            );
            if motion.is_none() {
                grab.update(self, &mut local, &mut world, pointer);
            }
        }
        // Apply head, neck and eye gaze tracking after grab.update() so she tracks the actual
        // posed hand/foot in 3D (and after torso rotation), and always rotates eye bones too.
        if motion.is_none() && self.act.is_none() && self.knock_time.is_none() {
            if let Some(&head) = self.bones.get("head") {
                let body = self.body(&world);
                let up = body.map_or(Vec3::Y, |b| b.up);
                let front = body.map_or(Vec3::Z, |b| b.front);
                let side = up.cross(front).try_normalize().unwrap_or(Vec3::X);
                let head_pos = self.scaled(world[head].w_axis.truncate());
                let limb_w = state.gaze_to_limb();
                let (limb_yaw, limb_pitch) = reach
                    .filter(|(part, _)| part.is_limb() && limb_w > 0.)
                    .map_or((0., 0.), |(part, p)| {
                        let actual = if used_grab {
                            let bone = match part {
                                Target::LeftHand => "leftHand",
                                Target::RightHand => "rightHand",
                                Target::LeftFoot => "leftFoot",
                                Target::RightFoot => "rightFoot",
                                _ => "",
                            };
                            self.bones.get(bone).map_or(p, |&b| self.scaled(world[b].w_axis.truncate()))
                        } else {
                            p
                        };
                        let d = actual - head_pos;
                        let (dx, dy, dz) = (d.dot(side), d.dot(up), d.dot(front));
                        let yaw = dx.atan2(dz.max(0.18)).clamp(-0.95, 0.95) * limb_w;
                        let pitch = dy.atan2(dx.hypot(dz).max(0.18)).clamp(-0.95, 0.60) * limb_w;
                        (yaw, pitch)
                    });
                let free = if intro_spin {
                    0.
                } else {
                    (1. - limb_w).clamp(0., 1.) * (1. - 0.55 * carry).clamp(0., 1.)
                        * (1. - touch.as_ref().map_or(0., |r| r.quiet_gaze))
                        * (1. - notebook.as_ref().map_or(0., |n| n.attention))
                        * (1. - launch_window.as_ref().map_or(0., |w| w.attention))
                        * (1. - turn.attention.max(turn.lead.abs()))
                };
                #[cfg(feature="desktop")]
                let free=free*self.interaction.as_ref().map_or(1.,|p|p.gaze);
                let (look_yaw, look_pitch) = self.look
                    .filter(|(_, w)| *w > 0. && free > 0.)
                    .map_or((0., 0.), |(point, weight)| {
                        let d = point - head_pos;
                        let (dx, dy, dz) = (d.dot(side), d.dot(up), d.dot(front));
                        let w = weight * free;
                        let yaw = dx.atan2(dz.max(0.25)).clamp(-0.75, 0.75) * w;
                        let pitch = dy.atan2(dx.hypot(dz).max(0.25)).clamp(-0.70, 0.50) * w;
                        (yaw, pitch)
                    });
                let incoming = grab.as_deref().map_or(1., |g| g.gaze_mix(state.now()));
                let total_yaw = (limb_yaw + look_yaw + 0.29 * state.back_side * state.back_recoil()
                    +0.15*state.back_sway).clamp(-1.0, 1.0) * incoming;
                let total_pitch = (limb_pitch + look_pitch - 0.27 * state.back_recoil()).clamp(-1.0, 0.65) * incoming;
                reported_gaze = Vec3::new(
                    (total_yaw / 0.95).clamp(-1., 1.),
                    (total_pitch / 0.95).clamp(-1., 1.),
                    0.,
                );
                if total_yaw.abs() > 1e-4 || total_pitch.abs() > 1e-4 {
                    let neck_yaw = (total_yaw * 0.28).clamp(-0.26, 0.26);
                    let neck_pitch = (total_pitch * 0.24).clamp(-0.24, 0.18);
                    if let Some(&neck) = self.bones.get("neck") {
                        let delta = Quat::from_axis_angle(up, neck_yaw)
                            * Quat::from_axis_angle(side, -neck_pitch);
                        hands::world_delta(self, &mut local, &world, neck, delta);
                        self.update_branch(&local, &mut world, neck);
                    }
                    let head_yaw = (total_yaw * 0.48).clamp(-0.50, 0.50);
                    let head_pitch = (total_pitch * 0.50).clamp(-0.52, 0.34);
                    let head_delta = Quat::from_axis_angle(up, head_yaw)
                        * Quat::from_axis_angle(side, -head_pitch);
                    hands::world_delta(self, &mut local, &world, head, head_delta);
                    self.update_branch(&local, &mut world, head);

                    let eye_yaw = (total_yaw - neck_yaw - head_yaw)
                        .clamp(-self.eye_limits[0], self.eye_limits[0]);
                    let eye_pitch = (total_pitch - neck_pitch - head_pitch)
                        .clamp(-self.eye_limits[2], self.eye_limits[1]);
                    let eye_delta = Quat::from_axis_angle(up, eye_yaw)
                        * Quat::from_axis_angle(side, -eye_pitch);
                    let mut rotated_eye = false;
                    for name in ["leftEye", "rightEye"] {
                        if let Some(&eye) = self.bones.get(name) {
                            hands::world_delta(self, &mut local, &world, eye, eye_delta);
                            self.update_branch(&local, &mut world, eye);
                            rotated_eye = true;
                        }
                    }
                    if !rotated_eye {
                        let eye_gaze = Vec3::new(
                            (eye_yaw / self.eye_limits[0].max(0.05)).clamp(-1., 1.),
                            (eye_pitch / self.eye_limits[1].max(0.05)).clamp(-1., 1.),
                            0.,
                        );
                        for &(ref name, n, i, factor, binary) in &self.vrm_face {
                            let low = name.to_ascii_lowercase();
                            if !low.starts_with("look") && !low.starts_with("eyelook") {
                                continue;
                            }
                            let mut strength = Expression::strength_for(name, state, eye_gaze, 0.);
                            if binary {
                                strength = if strength >= 0.5 { 1. } else { 0. };
                            }
                            let w = (strength * factor).clamp(0., 1.);
                            if w > 0. {
                                weights[n][i] = weights[n][i].max(w);
                            }
                        }
                    }
                }
            }
        }
        if let Some(grab) = grab.as_deref_mut() {
            #[cfg(feature="desktop")]
            let room_motion=room_motion.filter(|_|self.interaction.is_none());
            grab.settle_room(self,room_motion.filter(|_|self.selfie.is_none() && reach.is_none() && state.contact.is_none()),
                state.now(),&mut local,&mut world);
            if motion.is_some() {
                grab.remember_pose(&local, &weights);
            } else {
                grab.remember(self, &local, &weights, &world);
            }
        }
        if let Some(time) = state.avatar_swap_time {
            self.curtain_pose(&mut local, &mut world, time);
        } else if let Some(pose) = self.room_pose {
            if let Some((kind,amount)) = pose.carry {
                if let Some(bed)=pose.relax.filter(|s|s.bed) {
                    // Both poses start from the same live skeleton. Blend joint
                    // rotations, never the positions of two skinned meshes.
                    if amount>0. {
                        let mut held=local.clone();
                        self.carry_pose(&mut held,&mut world,kind,1.);
                        self.world_into(&local,&mut world);
                        self.relax_pose(&mut local,&mut world,bed);
                        for (dst,src) in local.iter_mut().zip(held) {
                            dst.r=dst.r.slerp(src.r,amount).normalize();
                            dst.t=dst.t.lerp(src.t,amount);
                        }
                        self.world_into(&local,&mut world);
                    } else {
                        self.relax_pose(&mut local,&mut world,bed);
                    }
                } else {
                    self.carry_pose(&mut local,&mut world,kind,amount);
                }
                // A shoulder carry has no planted feet. Apply the recoil after
                // the carry pose has settled the spine, preserving both supports.
                let recoil=state.back_recoil()*amount;
                if kind==CarryKind::Shoulder && recoil>0. {
                    if let Some(body)=self.body(&world) {
                        let twist=[0.14,0.19,0.10][state.back_variant as usize]*state.back_side;
                        for (bone,pitch,yaw) in [("spine",-0.088,twist),("neck",0.106,-0.47*twist)] {
                            if let Some(&n)=self.bones.get(bone) {
                                let q=Quat::from_axis_angle(body.up,yaw*recoil)*body.pitch(pitch*recoil);
                                hands::world_delta(self,&mut local,&world,n,q);
                                self.update_branch(&local, &mut world, n);
                            }
                        }
                    }
                }
            }
            if let Some((point,weight,pinch))=pose.chess_reach {
                self.move_chess_piece(&mut local,&mut world,point,weight,pinch);
            } else if let Some(grip)=pose.serving {
                self.hold_kettle(&mut local,&mut world,grip);
            } else if let Some((point,weight,press))=pose.fixture {
                self.reach_fixture(&mut local,&mut world,point,weight,press);
            }
        }
        if let Some((camera,weight))=self.selfie.filter(|_| self.room_pose.is_none()
            && motion.is_none() && clip.is_none() && !intro_spin && task_frame.is_none()
            && self.act.is_none() && self.knock_time.is_none() && state.avatar_swap_time.is_none()
            && state.effect().is_none() && state.activity()!=Activity::Dance
            && !state.contact.as_ref().is_some_and(|c|c.target==Target::RightHand)) {
            self.selfie_arm(&mut local,&mut world,camera,weight);
        }
        if !self.correctives.is_empty() || !self.twists.is_empty() {
            // The limbs wind along their length first; the corrective bones then shape the joints.
            for twist in &self.twists { twist.apply(&self.rest, &mut local); }
            for solver in &self.correctives { solver.apply(&mut local); }
            self.world_into(&local, &mut world);
        }
        #[cfg(test)] pose313_probe::mark(0);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(0);}
        // Bows and ribbons hang from bones the pose above leaves rigid.
        let bodies = if skirt.is_some() && !self.bodies.is_empty() {
            let mut bodies = self.posed_bodies(&world);
            if matches!(state.effect(), Some((crate::Effect::Spray, _))) {
                // Lifting the right arm with the spray can must not shove or kink her hair.
                let right_arm = [
                    self.bones.get("rightUpperArm").copied(),
                    self.bones.get("rightLowerArm").copied(),
                ];
                for ((node, _, _, _), body) in self.bodies.iter().zip(&mut bodies) {
                    if right_arm.contains(&Some(*node)) {
                        body.start_radius = 0.;
                        body.end_radius = 0.;
                    }
                }
            }
            bodies
        } else {
            Vec::new()
        };
        if let Some(simulation) = skirt.as_deref_mut().filter(|s| s.physics().enabled) {
            if simulation.is_original_mode() && self.has_original_physics() {
                let orig_bodies = if !self.original_bodies.is_empty() {
                    self.posed_bodies_from(&self.original_bodies, &world)
                } else {
                    bodies.clone()
                };
                for (id, chain) in self.original_chains.iter().enumerate() {
                    simulation.sway(10_000 + id, chain, &mut world, &orig_bodies, &self.hit_nodes);
                }
            } else {
                let mesh_skirt_on =
                    !self.skirts.is_empty() && simulation.enabled_for(super::skirt::PhysicsKind::LowerCloth);
                for (id, chain) in self.chains.iter().enumerate() {
                    let run = if chain.skirt_fallback {
                        !mesh_skirt_on
                    } else {
                        simulation.enabled_for(chain.kind)
                    };
                    if run {
                        simulation.sway(id, chain, &mut world, &bodies, &self.hit_nodes);
                    }
                }
            }
        }
        #[cfg(test)] pose313_probe::mark(1);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(1);}
        let mut model = seed.unwrap_or_default();
        #[cfg(any(test,feature="room-dev"))]
        {model.partpack370_mode=if self.room_pose.is_some(){self.partpack370_mode}else{0};}
        model.feet = self.foot_segments(&world);
        if self.room_pose.is_some() {
            let point=|name:&str|self.bones.get(name).map(|&i|self.scaled(world[i].w_axis.truncate()));
            model.blanket_joints=[("leftUpperArm","rightUpperArm"),("leftLowerArm","rightLowerArm"),
                ("leftLowerLeg","rightLowerLeg")].map(|(l,r)|Some([point(l)?,point(r)?]));
        }
        if let Some((kind,_))=self.room_pose.and_then(|r| r.carry) {
            model.carry_points=self.carry_points(&world,kind);
        }
        if let Some(grip)=self.room_pose.and_then(|r| r.serving) {
            model.kettle_grip=self.kettle_contact(&world,grip);
        }
        model.launch_window = launch_window;
        model.notebook = notebook.and_then(|n| n.attach(self, &world));
        model.metre = self.scale;
        model.turn_pivot = self.turn_pivot(state);
        let embarrassed_blush = if state.reaction() == crate::Reaction::Embarrassed {
            0.65 * (state.reaction_age_ms() as f32 / 180.).clamp(0., 1.)
        } else {
            0.
        };
        model.blush = (0.68 * state.affection).max(embarrassed_blush);
        let dye_rgb = |c: crate::HairColor| match c {
            crate::HairColor::Default => None,
            crate::HairColor::Blond => Some([1.19, 0.935, 0.56]),
            crate::HairColor::DarkGreen => Some([0.055, 0.32, 0.15]),
            crate::HairColor::AcidGreen => Some([0.46, 1.32, 0.035]),
            crate::HairColor::Purple => Some([0.54, 0.16, 1.05]),
            crate::HairColor::Pink => Some([1.2, 0.32, 0.66]),
        };
        let (from_c, to_c, dye_mix) = state.hair_color_blend();
        model.hair_dye_from = dye_rgb(from_c);
        model.hair_dye = dye_rgb(to_c);
        model.hair_dye_mix = dye_mix;
        model.hide_shadow = self.hide_shadow || ledge_motion;
        model.ground = self.bones.get("hips").map(|_| {
            (
                (self.middle() - self.center) * self.scale,
                (self.ground_y - self.center.y) * self.scale,
            )
        });
        model.single_page = self.single_page;
        for (name, target) in [
            ("head", Target::Head),
            ("hips", Target::Backside),
            ("leftHand", Target::LeftHand),
            ("rightHand", Target::RightHand),
            ("leftFoot", Target::LeftFoot),
            ("rightFoot", Target::RightFoot),
        ] {
            if let Some(&n) = self.bones.get(name) {
                model.anchors.push((
                    target,
                    (world[n].transform_point3(Vec3::ZERO) - self.center) * self.scale,
                ));
            }
        }
        model.can = can;
        if skeletal_anchors_only {
            if motion.is_none() {
                model.animate_props(state);
            }
            return model;
        }
        #[cfg(test)] pose313_probe::mark(2);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(2);}
        let palettes: Vec<Vec<Mat4>> = self
            .skins
            .iter()
            .map(|s| {
                s.joints
                    .iter()
                    .zip(&s.inverse)
                    .map(|(&j, inv)| world[j] * *inv)
                    .collect()
            })
            .collect();
        model.spray_base = self
            .hands
            .iter()
            .find(|h| h.side == "left")
            .map(|h| h.spray_base(self, &world));
        if let Some(out) = metrics {
            let bone_pose=self.bones.iter().map(|(k,&i)|(k,serde_json::json!({"position":((world[i].w_axis.truncate()-self.center)*self.scale).to_array(),"rotation":hands::rotation(world[i]).to_array(),"local_rotation":local[i].r.to_array()}))).collect::<std::collections::BTreeMap<_,_>>();
            let hand_pose = self
                .hands
                .iter()
                .zip(hem_targets)
                .map(|(h, edge)| {
                    (
                        h.side,
                        h.metrics(self, &world, &weights, &palettes, state, edge),
                    )
                })
                .collect::<std::collections::BTreeMap<_, _>>();
            *out = serde_json::json!({"bones":bone_pose,"hands":hand_pose,"gaze":reported_gaze.to_array(),"spray":model.spray_base.filter(|_|motion.is_none()&&matches!(state.effect(),Some((crate::Effect::Spray,_)))).map(|p|serde_json::json!({"base":p.to_array(),"axis":[0,1,0],"height":0.10,"radius":0.028})),"morph_weights":weights.iter().enumerate().filter(|(_,w)|!w.is_empty()).collect::<std::collections::BTreeMap<_,_>>()});
        }
        let group_count = self.hit_groups.len();
        let mut groups: Vec<Option<(Vec<Vec3>, &[Option<Target>], Option<u32>)>> =
            (0..group_count).map(|_| None).collect();
        let anatomy = self.body(&world);
        let pelvis = anatomy.filter(|_| ledge_motion && state.ledge_seat_blend > 0.5)
            .map(|body| (self.scaled(body.center), body.length * self.scale, body.front));
        let seat_joints = pelvis.map(|_| ["hips","leftUpperLeg","rightUpperLeg"]
            .map(|name|self.bones.get(name).copied()));
        let lying = state.ledge_style.is_some_and(super::LedgeStyle::lying);
        let lap = anatomy.filter(|_| ledge_motion && !lying)
            .and_then(|body| self.seated_lap(body, &world, state, reach.map(|(t, _)| t)));
        let mut seat_samples = Vec::new();
        let mut window_clip = pelvis.zip(self.ledge_window)
            .map(|((center, _, _), (view, window))| super::ledge::WindowClip::new(view, window, center));
        let chest = self.bones.get("upperChest").or_else(|| self.bones.get("chest"))
            .map(|&n| world[n].w_axis.truncate());
        let permits_breast = state.permits_target(Target::Breast { left: true });
        let torso_box = anatomy.and_then(|body| {
            let bone_pos = |name: &str| self.bones.get(name).map(|&i| world[i].w_axis.truncate());
            let hips_p = bone_pos("hips")?;
            let neck_p = bone_pos("neck").or_else(|| bone_pos("head"))?;
            let leg_top_y = [bone_pos("leftUpperLeg"), bone_pos("rightUpperLeg")]
                .into_iter()
                .flatten()
                .map(|p| (p - hips_p).dot(body.up))
                .reduce(f32::max)
                .unwrap_or(0.);
            let base_y = 0.0f32.max(leg_top_y);
            let neck_y = (neck_p - hips_p).dot(body.up);
            let raw_span = (neck_y - base_y).max(0.15);
            // Keep torso drag strictly above hip sockets / groin (starting at natural waist).
            let bottom_y = bone_pos("spine")
                .map(|sp| (sp - hips_p).dot(body.up) - 0.03 * raw_span)
                .unwrap_or(base_y + 0.08 * raw_span)
                .max(base_y + 0.04 * raw_span);
            let span = (neck_y - bottom_y).max(0.15);
            let shoulder_half = match (
                bone_pos("leftUpperArm").or_else(|| bone_pos("leftShoulder")),
                bone_pos("rightUpperArm").or_else(|| bone_pos("rightShoulder")),
            ) {
                (Some(l), Some(r)) => ((l - r).dot(body.side).abs() * 0.5).max(0.14 * span),
                _ => 0.34 * span,
            };
            let half_w = 1.15 * shoulder_half;
            let half_d = (0.48 * span).max(0.75 * shoulder_half);
            Some((hips_p, bottom_y, neck_y, span, half_w, half_d))
        });
        let shoulder_tap=self.room_pose.is_some_and(|p|p.rear && matches!(p.carry,Some((CarryKind::Shoulder,_))));
        let seat = self.room_pose.map_or(state.ledge_seat_blend > 0.55 && state.torso_hold < 0.25
            || state.pose == crate::Pose::Back && state.turn_fraction() > 0.75, |p| p.rear && (p.carry.is_none() || shoulder_tap))
            && motion.is_none()
            && clip.is_none()
            && state.activity() != Activity::Dance;
        let track_rear=seat && self.room_pose.is_some()
            && (shoulder_tap || state.contact.as_ref().is_some_and(|c|c.target==Target::Backside));
        let mut remaining = vec![0usize; group_count];
        let visible = |part: &Primitive| !self.bound || part.tags.visible(state);
        let auto_seat = lap.is_some() && self.parts.iter().any(|p| !p.seat_panel.is_empty() && visible(p));
        let normal_matrices = skin_normals::palettes(&palettes);
        #[cfg(all(not(test),feature="room-dev"))]
        if let Some(p)=face374.as_mut(){p.mark(3);}
        #[cfg(all(not(test),feature="room-dev"))]
        let full_cpu502=self.resident502_near&&resident502_enabled()&&self.room_pose.is_some()
            &&self.normal_face_emit386!=0&&NORMAL_FACE_SCENE386.load(std::sync::atomic::Ordering::Acquire);
        #[cfg(not(all(not(test),feature="room-dev")))] let full_cpu502=false;
        let mut gpu_pose = self.gpu_skin.as_ref().filter(|_| {
            gpu && (!resident526_enabled()||(full_cpu502&&self.resident526_ready)) && (!self.resident502_near||full_cpu502) && model.ground.is_some() && (model.hide_shadow || self.fragments.as_ref().is_some_and(|a| a.lit()))
                && !state.censor() && !ledge_motion && !track_rear && model.notebook.is_none()
                && reach.is_none() && state.contact.is_none() && !grab.as_deref().is_some_and(|g| g.active())
                && !nylon.as_deref().is_some_and(super::nylon::Simulator::active)
        }).and_then(|plan| {
            if full_cpu502{
                // Plan::pose only adds sole candidates to supplied model.
                // Scratch keeps authoritative full CPU soles untouched.
                let mut scratch=Model::default();
                plan.pose(self,&mut scratch,&weights,&palettes,&normal_matrices,visible)
            }else{plan.pose(self,&mut model,&weights,&palettes,&normal_matrices,visible)}
        });
        #[cfg(all(not(test),feature="room-dev"))]
        if let Some(p)=face374.as_mut(){p.mark(13);}
        let cpu = |i| full_cpu502||!gpu_pose.as_ref().is_some_and(|pose| pose.contains(i));
        let rear_classification=rear_standing_enabled()&&resident526_enabled()&&seat
            &&self.room_pose.is_some_and(|p|p.rear&&p.bed==0.&&p.relax.is_none()&&p.perch.is_none()
                &&p.carry.is_none()&&p.serving.is_none()&&p.fixture.is_none()&&p.chess_reach.is_none()&&p.pivot.is_none())
            &&!track_rear;
        let context510=(full_cpu502&&self.resident510_defer&&resident510_enabled()&&gpu_pose.is_some()
            &&(!seat||rear_classification)&&!auto_seat&&!track_rear&&pelvis.is_none()&&lap.is_none()&&window_clip.is_none()
            &&reach.is_none()&&state.contact.is_none()&&state.effect().is_none()
            &&model.notebook.is_none()&&model.can.is_none()&&!grab.as_deref().is_some_and(|g|g.active()))
            .then(||Arc::new(ResidentContext510{anatomy,torso_box,chest,permits_breast,seat:rear_classification,scale:self.scale,center:self.center,state:state.clone()}));
        let cpu_parts = || self.parts.iter().enumerate().filter(|(i, part)| visible(part) && cpu(*i));
        let mut capacity = 0;
        for (_, part) in cpu_parts() {
            remaining[part.vertex_group] += 1;
            capacity += part.indices.len() / 3;
        }
        model.faces.reserve(capacity);
        model.head_axes = self.bones.get("head").map(|&id|
            (hands::rotation(world[id]) * self.rest_rotations[id].inverse()).normalize());
        if self.room_pose.is_some() {
            model.limb_axes = ["leftHand", "rightHand", "leftFoot", "rightFoot"].map(|name|
                self.bones.get(name).map_or(Quat::IDENTITY, |&id| hands::rotation(world[id])));
        }
        if self.fragments.is_some(){
            model.fragment_faces.reserve(capacity);
        }
        let source_lighting343=self.parts.iter().any(|p|!p.lighting.is_empty());
        // Room uses fragment GL or the unlit CPU fallback and unlit picking.
        // Only drop the obsolete desktop software-lighting payload, not
        // skin normals, fragment faces, UVs, surfaces or input geometry.
        let skip_lighting343=cfg!(feature="room-dev") && self.room_pose.is_some() && self.fragments.is_some()
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var("OPENANI_QA_LIGHTPAYLOAD343").as_deref()==Ok("1");
        let has_lighting=source_lighting343 && !skip_lighting343;
        if skip_lighting343 {
            static LOG343:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            LOG343.get_or_init(||eprintln!("LIGHTPAYLOAD343 source_nonempty={} parts={} samples={}",source_lighting343,
                self.parts.iter().filter(|p|!p.lighting.is_empty()).count(),self.parts.iter().map(|p|p.lighting.len()).sum::<usize>()));
        }
        if has_lighting {
            model.lighting.reserve(capacity);
            model.materials = self
                .parts
                .iter()
                .map(|p| super::material::MaterialSet {
                    samples: p.lighting.clone(),
                    masks: p.gloss_atlas.clone(),
                    mask_texture: p.gloss_mask.map(|idx| {
                        (
                            idx,
                            self.textures[idx]
                                .handle
                                .as_ref()
                                .map(|h| h.id())
                                .or_else(|| {
                                    self.headless_texture_ids
                                        .then_some(egui::TextureId::Managed(idx as u64 + 1))
                                }),
                        )
                    }),
                })
                .collect();
        }
        let mut skinned_normals = skin_normals::Frame::start(
            cpu_parts().map(|(_, p)| p), &normal_matrices, &weights, &world,
        );
        let mut leg_colliders = Vec::new();
        if (skirt.is_some() && !self.skirts.is_empty())
            || reach.is_some_and(|(target, _)| matches!(target, Target::Hem(_) | Target::Stocking { .. }))
            || matches!(state.activity(), Activity::Lift(_))
        {
            for names in [["leftUpperLeg", "leftLowerLeg", "leftFoot"], ["rightUpperLeg", "rightLowerLeg", "rightFoot"]] {
                let joints = names.map(|n| self.bones.get(n)
                    .map(|&id| (world[id].w_axis.truncate() - self.center) * self.scale));
                if let [Some(hip), Some(knee), Some(ankle)] = joints {
                    let thigh = hip.distance(knee);
                    let shin = knee.distance(ankle);
                    if thigh > 0.01 && shin > 0.01 {
                        let thigh_radius = if self.correctives.is_empty() { thigh * 0.28 } else { 0.089 * self.scale };
                        let knee_radius = if self.correctives.is_empty() { shin * 0.20 } else { 0.056 * self.scale };
                        leg_colliders.push(wardrobe::LegContact {
                            start: hip, end: knee, start_radius: thigh_radius, end_radius: knee_radius,
                        });
                        leg_colliders.push(wardrobe::LegContact {
                            start: knee, end: ankle, start_radius: shin * 0.19, end_radius: shin * 0.12,
                        });
                    }
                }
            }
            // Add a pelvis capsule when no authored cloth colliders are listed so lifting a skirt
            // up to the waist drapes smoothly over the hips without clipping into the torso.
            if self.fabric.1.is_empty() {
                if let Some(&hips_id) = self.bones.get("hips") {
                    let hp = (world[hips_id].w_axis.truncate() - self.center) * self.scale;
                    let top = self
                        .bones
                        .get("spine")
                        .or_else(|| self.bones.get("chest"))
                        .map(|&id| (world[id].w_axis.truncate() - self.center) * self.scale)
                        .unwrap_or(hp + Vec3::Y * 0.11 * self.scale);
                    let r = 0.085 * self.scale;
                    leg_colliders.push(wardrobe::LegContact {
                        start: hp - Vec3::Y * 0.04 * self.scale,
                        end: top,
                        start_radius: r,
                        end_radius: r * 0.88,
                    });
                }
            }
        }
        model.surfaces.reserve(capacity);
        let use_atlas = self.parts.iter().any(|p| !p.atlas.is_empty());
        if use_atlas {
            model.draw_faces.reserve(capacity);
        }
        model.indexed.reserve(capacity);
        // The skirt rests on the colliders its settings list; a package without them keeps the leg capsules.
        let skirt_bodies = if skirt.is_none() || self.fabric.1.is_empty() {
            std::borrow::Cow::Borrowed(leg_colliders.as_slice())
        } else {
            std::borrow::Cow::Owned(
                self.fabric
                    .1
                    .iter()
                    .filter_map(|&i| bodies.get(i))
                    .map(|&body| self.normalized_body(body))
                    .collect(),
            )
        };
        // The frame cache also tracks where a group's points were written to model.unique.
        let pose_group = |part: &Primitive| {
            #[cfg(all(not(test),feature="room-dev"))]
            let at491=diag491.then(std::time::Instant::now);
            let (points, targets) = self.posed_part(part, &weights, &palettes, &world);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(at)=at491{let mut n=nested491.get();n[0]+=at.elapsed().as_micros() as u64;n[4]+=1;nested491.set(n);}
            (points, targets, None)
        };
        let mut skirt_points = std::collections::HashMap::new();
        let nylon_allowed = skirt.as_deref().is_none_or(|s| s.physics().stockings_tear)
            || state.stockings_damaged()
            || nylon.as_deref().is_some_and(super::nylon::Simulator::active);
        let active_nylon = if nylon_allowed {
            nylon.as_deref().and_then(|nylon| {
                self.parts.iter().enumerate().find_map(|(i, p)| {
                    let mesh = p.nylon.as_ref().filter(|_| visible(p) && nylon.affects(i))?;
                    Some(nylon.active_leg_side(i, mesh).map(|sign| (mesh.mid_x(), mesh.side_dir(), sign)))
                })
            })
        } else {
            None
        };
        let nylon_contact = if let Some(active_leg) = active_nylon {
            let obstacles = self.parts.iter().filter(|p| {
                visible(p) && (p.tags.role == Role::Skin || (p.tags.role == Role::Plain && p.leg_bound))
            });
            let mut faces = Vec::with_capacity(obstacles.clone().map(|p| p.indices.len() / 3).sum());
            for part in obstacles {
                let (points, _, _) = groups[part.vertex_group].get_or_insert_with(|| pose_group(part));
                faces.extend(part.indices.chunks_exact(3).map(|t| {
                    let [i0, i1, i2] = [t[0] as usize, t[1] as usize, t[2] as usize];
                    let other_leg = active_leg.is_some_and(|(mid_x, side_dir, sign)| {
                        let rest_c = (part.positions[i0] + part.positions[i1] + part.positions[i2]) / 3.0;
                        let cx = ((self.basis.transform_point3(rest_c) - self.center) * self.scale).x;
                        (cx - mid_x) * side_dir * sign < -0.01 * self.scale
                    });
                    ([points[i0], points[i1], points[i2]], other_leg)
                }));
            }
            super::nylon::Collision::new(faces)
        } else {
            super::nylon::Collision::default()
        };
        let original_mode = skirt
            .as_deref()
            .is_some_and(super::skirt::Simulation::is_original_mode)
            && self.has_original_physics();
        let fit_upper = !original_mode
            && skirt.as_deref().is_none_or(|s| s.enabled_for(super::skirt::PhysicsKind::UpperCloth));
        let fit_lower = !original_mode
            && skirt.as_deref().is_none_or(|s| s.enabled_for(super::skirt::PhysicsKind::LowerCloth));
        let fit_enabled = |p: &Primitive| match p.tags.role {
            Role::Skirt | Role::Stockings => fit_lower,
            _ => fit_upper,
        };
        let has_hip_tris = self.garment_fit.has_hip_tris();
        #[cfg(all(not(test),feature="room-dev"))]
        let _repeat377=garment_fit::repeat377::begin(&self.garment_fit,
            self.room_pose.is_some(),gpu_pose.is_some());
        #[cfg(all(not(test),feature="room-dev"))]
        if let Some(p)=face374.as_mut(){p.mark(3);}
        #[cfg(all(not(test),feature="room-dev"))]
        let _fit495=garment_fit::scope495(if self.room_pose.is_some() && self.normal_face_emit386!=0
            && NORMAL_FACE_SCENE386.load(std::sync::atomic::Ordering::Acquire) && self.contact359_route_mode==0 {
            garment_fit::approved495()
        }else{0});
        #[cfg(all(not(test),feature="room-dev"))]
        let _memo496=garment_fit::memo496::begin(if self.room_pose.is_some() && self.normal_face_emit386!=0
            && NORMAL_FACE_SCENE386.load(std::sync::atomic::Ordering::Acquire) && self.contact359_route_mode==0 {
            garment_fit::memo496::approved()
        }else{0});
        let torso_pose = if self.parts.iter().enumerate().any(|(pi, p)| {
            visible(p) && fit_enabled(p)
                && ((p.tags.role == Role::Skirt
                    && has_hip_tris
                    && garment_fit::GarmentFit::wants_skirt_skin_guard(&p.indices))
                    || self.garment_fit.has_part(pi))
        }) {
            for &(bg, rep_part) in self.garment_fit.body_groups() {
                if groups[bg].is_none() {
                    groups[bg] = Some(pose_group(&self.parts[rep_part]));
                }
            }
            let tp = self
                .garment_fit
                .prepare(|bg| groups[bg].as_ref().map_or(&[], |g| g.0.as_slice()));
            for &(bg, _) in self.garment_fit.body_groups() {
                if remaining[bg] == 0 {
                    groups[bg] = None;
                }
            }
            tp
        } else {
            None
        };
        #[cfg(test)] pose313_probe::mark(3);
        #[cfg(all(not(test),feature="room-dev"))]
        if let Some(p)=face374.as_mut(){p.mark(14);}
        #[cfg(any(test,feature="room-dev"))]
        let partpack370_cert= {
            #[cfg(test)]
            let native=super::surface_gl::meta368_enabled();
            #[cfg(not(test))]
            let native=false;
            (native || model.partpack370_mode>=2) && gpu_pose.is_none()
        };
        // Real same-frame pure upper-fit jobs overlap earlier original
        // emission instead of the 498 barrier before all part emission.
        // A bounded two-sibling cohort; no borrowed mutable groups/physics
        // or GL state on workers. Same-current input is certified at merge.
        type Fit532=(Vec<Vec3>,Option<Vec<Vec3>>,Option<Vec<Vec3>>,u64);
        type Receiver532=std::sync::mpsc::Receiver<Fit532>;
        let allow532=garment532_enabled()&&resident526_enabled()&&context510.is_some()
            &&self.contact359_route_mode==0&&reach.is_none()&&state.contact.is_none()
            &&!grab.as_deref().is_some_and(|g|g.active())
            &&torso_pose.is_some()&&std::thread::available_parallelism().is_ok_and(|n|n.get()>=6);
        #[cfg(all(not(test),feature="room-dev"))]
        let allow532=allow532&&garment_fit::approved495()==0&&garment_fit::memo496::approved()==0;
        let mut work532=Vec::new();
        if allow532{
            let wanted=cpu_parts().filter(|(pi,p)|{
                matches!(*pi,15|16|18|19)&&p.tags.role!=Role::Skirt&&fit_enabled(p)
                    &&self.garment_fit.has_part(*pi)
                    &&!(self.skirts.contains_key(&p.vertex_group)&&!original_mode&&skirt.is_some())
                    &&!p.cloth.targets().any(|t|state.permits_target(t))
                    &&!(lap.is_some()&&!p.seat_panel.is_empty())
            }).map(|(pi,p)|(pi,p.vertex_group)).collect::<Vec<_>>();
            if wanted.iter().map(|p|p.0).eq([15,16,18,19]){
                for (_,p) in cpu_parts(){
                    if wanted.iter().any(|(_,g)|*g==p.vertex_group)&&groups[p.vertex_group].is_none(){
                        groups[p.vertex_group]=Some(pose_group(p));
                    }
                }
                for &(pi,g) in &wanted{
                    let points=groups[g].as_ref().expect("532 exact current source group").0.clone();
                    work532.push((pi,points,self.panel_edges.get(&pi).filter(|_|fit_upper)));
                }
                #[cfg(test)]
                CPU532_PAID.with(|v|{let mut n=v.get();n[0]+=1;v.set(n);});
            }
        }
        let mut run532=|jobs532:&mut std::collections::HashMap<usize,Receiver532>|{
        self.garment_fit.with_contact_worker359(torso_pose.as_ref(),self.contact359_route_mode==2 && self.room_pose.is_some(),|worker359|{
        for (part_index, part) in cpu_parts() {
            #[cfg(all(not(test),feature="room-dev"))]
            if garment_fit::memo496::approved()!=0{garment_fit::memo496::part(part_index);}
            let (base, targets, offset) = groups[part.vertex_group].get_or_insert_with(|| pose_group(part));
            let dynamic = self.skirts.get(&part.vertex_group).filter(|_| !original_mode && skirt.is_some());
            let cloth = dynamic.is_some() || part.cloth.targets().any(|t| state.permits_target(t));
            let smooth_cloth_normals = cloth
                && !part.normals.is_empty()
                && (dynamic.is_some()
                    || matches!(state.activity(), Activity::Lift(_))
                    || reach.is_some_and(|(t, _)| {
                        matches!(t, Target::Hem(_) | Target::Stocking { .. })
                    }));
            let cloth_normals = if has_lighting && smooth_cloth_normals {
                Some(
                    part.indices
                        .chunks_exact(3)
                        .map(|tri| {
                            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| base[i as usize]);
                            (b - a).cross(c - a).normalize_or_zero()
                        })
                        .collect::<Vec<_>>(),
                )
            } else {
                None
            };
            let mut deformed;
            let cloth_enabled = dynamic
                .map(|m| skirt.as_deref().map_or(true, |s| s.enabled_for(m.kind)))
                .unwrap_or_else(|| fit_enabled(part));
            let anchor_start = model.anchors.len();
#[cfg(all(not(test),feature="room-dev"))]
            let cloth491=diag491.then(std::time::Instant::now);
            let skirt_posed = if let (Some(mesh), Some(simulation)) = (
                dynamic,
                skirt.as_deref_mut().filter(|_| cloth_enabled),
            ) {
                let points = skirt_points.entry(part.vertex_group).or_insert_with(|| {
                    let mut controls = Vec::new();
                    let members = || self.parts.iter().filter(|p| p.vertex_group == part.vertex_group && visible(p));
                    let hem_grab = reach.filter(|(target, _)| matches!(target, Target::Hem(_))
                        && state.contact.as_ref().is_some_and(|c| c.target == *target));
                    if hem_grab.is_none() { simulation.end_hem_grab(part.vertex_group); }
                    if let Some((target, goal)) = hem_grab {
                        let fabric = self.fabrics.get(&part.vertex_group).map_or(&self.fabric.0, |f| &f.0);
                        if let Some((grip_part, grip_idx)) = members()
                            .find_map(|p| p.cloth.anchor_index(target).filter(|&i| mesh.can_grab(i)).map(|i| (p, i)))
                        {
                            controls = simulation.grab_hem(part.vertex_group, mesh, fabric, self.scale,
                                grip_idx, goal, grip_part.cloth.hem_grab_targets(target));
                        } else {
                            simulation.end_hem_grab(part.vertex_group);
                        }
                    } else if let Activity::Lift(zone) = state.activity() {
                        for side in [1., -1.] {
                            if !wardrobe::lift_uses_hand(zone, side) {
                                continue;
                            }
                            if let Some((_, i, delta)) = members()
                                .flat_map(|p| p.cloth.lift_grips(zone, side, state.lift_amount()))
                                .filter(|&(_, i, _)| mesh.can_grab(i))
                                .max_by(|a, b| a.0.total_cmp(&b.0))
                            {
                                controls.push((i, base[i] + delta));
                            }
                        }
                    }
                    match self.fabrics.get(&part.vertex_group) {
                        Some((fabric, ids)) => {
                            let own: Vec<wardrobe::LegContact> =
                                ids.iter().filter_map(|&i| bodies.get(i)).map(|&body| self.normalized_body(body)).collect();
                            simulation.pose(part.vertex_group, mesh, fabric, base, &controls, &own, self.scale)
                        }
                        None => simulation.pose(part.vertex_group, mesh, &self.fabric.0, base, &controls, &skirt_bodies, self.scale),
                    }
                });
                part.cloth.append_anchors(points, state, &mut model.anchors);
                &*points
            } else if cloth && cloth_enabled && remaining[part.vertex_group] == 1 {
                part.cloth.animate(base, state, reach, &mut model.anchors, &leg_colliders);
                &*base
            } else if cloth && cloth_enabled {
                deformed = base.clone();
                part.cloth
                    .animate(&mut deformed, state, reach, &mut model.anchors, &leg_colliders);
                &deformed
            } else {
                &*base
            };
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(at)=cloth491{let mut n=nested491.get();n[1]+=at.elapsed().as_micros() as u64;nested491.set(n);}
            #[cfg(test)] pose313_probe::mark(4);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(4);}
            #[cfg(all(not(test),feature="room-dev"))]
            let garment491=diag491.then(std::time::Instant::now);
            let panel_enabled = if part.tags.role == Role::Skirt { fit_lower } else { fit_upper };
            let mut prepared532=jobs532.remove(&part_index).and_then(|rx|{
                let at=std::time::Instant::now();let result=rx.recv().ok();
                let wait=at.elapsed().as_micros() as u64;
                let exact=result.as_ref().is_some_and(|(input,_,_,_)|input.len()==skirt_posed.len()
                    &&input.iter().zip(skirt_posed).all(|(x,y)|x.to_array().map(f32::to_bits)==y.to_array().map(f32::to_bits)));
                if exact{
                    let us=result.as_ref().unwrap().3;
                    #[cfg(test)] CPU532_PAID.with(|v|{
                        let mut n=v.get();let i=[15,16,18,19].iter().position(|&p|p==part_index).unwrap();
                        n[i+1]+=1;n[5]+=wait;n[6]+=us;v.set(n);
                    });
                    static FIRST532:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    FIRST532.get_or_init(||eprintln!("GARMENT532 PAID part={part_index} worker_us={us} join_wait_us={wait} exact_current_input=true original_merge=true"));
                    result
                }else{
                    #[cfg(test)] CPU532_PAID.with(|v|{let mut n=v.get();n[7]+=1;v.set(n);});
                    None // never use stale/corrupted output; original solver
                }
            });
            let use532=prepared532.is_some();
            let panel=if use532{prepared532.as_mut().unwrap().1.take()}
                else{self.panel_edges.get(&part_index).filter(|_|panel_enabled).and_then(|edges|edges.fit(skirt_posed))};
            let fabric_points=panel.as_deref().unwrap_or(skirt_posed);
            let mut fitted_garment=if use532{prepared532.as_mut().unwrap().2.take()}
                else if part.tags.role==Role::Skirt&&fit_lower {
                let run_skin = torso_pose.is_some()
                    && has_hip_tris
                    && garment_fit::GarmentFit::wants_skirt_skin_guard(&part.indices);
                let run_shell = self.garment_fit.has_shell_guard(part_index);
                if run_skin || run_shell {
                    let mut pts = fabric_points.to_vec();
                    let mut changed = false;
                    if run_skin {
                        if let Some(tp) = torso_pose.as_ref() {
                            self.garment_fit.apply_skirt_skin_guard(
                                tp, &mut pts, &part.indices, 0.0025 * self.scale,
                            );
                            changed = pts.as_slice() != fabric_points;
                        }
                    }
                    let shell_changed = run_shell
                        && self.garment_fit.apply_shell_guard(part_index, &mut pts);
                    (shell_changed || changed).then_some(pts)
                } else {
                    None
                }
            } else {
                torso_pose.as_ref().filter(|_| fit_enabled(part))
                    .and_then(|tp| self.garment_fit.apply_with_contact_worker359(part_index, tp, fabric_points,worker359))
            };
            if let Some(lap) = lap.as_ref().filter(|_| !part.seat_panel.is_empty()) {
                let points = fitted_garment.get_or_insert_with(|| fabric_points.to_vec());
                lap.drape(&part.seat_panel, points);
                model.anchors.truncate(anchor_start);
                part.cloth.append_anchors(points, state, &mut model.anchors);
            }
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(at)=garment491{let mut n=nested491.get();n[2]+=at.elapsed().as_micros() as u64;nested491.set(n);}
            let garment_deformed = fitted_garment.is_some() || panel.is_some();
            let points: &[Vec3] = fitted_garment.as_deref().unwrap_or(fabric_points);
            if let Some(book) = model.notebook.as_mut() {
                book.clear_hand_surface(points, targets);
            }
            #[cfg(all(not(test),feature="room-dev"))]
            let nylon491=diag491.then(std::time::Instant::now);
            let allow_nylon = skirt.as_deref().is_none_or(|s| s.physics().stockings_tear)
                || state.stockings_damaged()
                || nylon.as_deref().is_some_and(super::nylon::Simulator::active);
            let ((nylon_points, nylon_mask), nylon_reached)=match (nylon.as_deref_mut(), part.nylon.as_ref()) {
                (Some(simulator),Some(mesh)) if state.has_stockings() && allow_nylon => {
                    let posed = simulator.frame(part_index,mesh,points,&nylon_contact);
                    let reached = posed.0.as_ref().and_then(|_| simulator.reached(part_index, mesh));
                    (posed, reached)
                }
                _ => ((None,None),None),
            };
            if let Some(mask) = &nylon_mask {
                model.nylon_masks.insert(part_index, mask.clone());
                model.nylon_pose.insert(part_index, points.to_vec());
            }
            let nylon_normals = part.nylon.as_ref().zip(nylon_points.as_deref()).map(|(mesh, points)| mesh.normals(points));
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(at)=nylon491{let mut n=nested491.get();n[3]+=at.elapsed().as_micros() as u64;nested491.set(n);}
            let mut own_offset = None;
            let offset = if cloth || garment_deformed { &mut own_offset } else { offset };
            let start = if points.len() < part.indices.len()
                && model.unique.len() + points.len() <= 1_000_000
            {
                Some(*offset.get_or_insert_with(|| {
                    let start = model.unique.len() as u32;
                    model.unique.extend_from_slice(points);
                    start
                }))
            } else {
                None
            };
            let color = if part.tags.role == Role::Hair {
                if self.fragments.is_some() || state.visible_hair_color() == crate::HairColor::Default {
                    part.color
                } else {
                    wardrobe::hair_tint(state.visible_hair_color(), part.color.a())
                }
            } else {
                part.color
            };
            #[cfg(test)] pose313_probe::mark(5);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(5);}
            let normals = skinned_normals.get(part);
            #[cfg(test)] pose313_probe::mark(6);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(6);}
            let normal_eps_sq = (1e-5 * self.scale).powi(2);
            let rotate_vertex_normals = |ref_pts: &[Vec3]| -> Vec<Vec3> {
                let mut before_acc = vec![Vec3::ZERO; points.len()];
                let mut after_acc = vec![Vec3::ZERO; points.len()];
                let mut changed = vec![false; points.len()];
                for tri in part.indices.chunks_exact(3) {
                    let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                    let max_shift_sq = points[a]
                        .distance_squared(ref_pts[a])
                        .max(points[b].distance_squared(ref_pts[b]))
                        .max(points[c].distance_squared(ref_pts[c]));
                    let nb = (ref_pts[b] - ref_pts[a]).cross(ref_pts[c] - ref_pts[a]);
                    let na = (points[b] - points[a]).cross(points[c] - points[a]);
                    for v in [a, b, c] {
                        before_acc[v] += nb;
                        after_acc[v] += na;
                        if max_shift_sq > normal_eps_sq {
                            changed[v] = true;
                        }
                    }
                }
                normals
                    .iter()
                    .enumerate()
                    .map(|(v, &n)| {
                        if !changed[v] {
                            return n;
                        }
                        match (before_acc[v].try_normalize(), after_acc[v].try_normalize()) {
                            (Some(sb), Some(sa)) => (Quat::from_rotation_arc(sb, sa) * n).normalize_or_zero(),
                            _ => n,
                        }
                    })
                    .collect()
            };
            let cloth_vertex_normals: Option<Vec<Vec3>> = if !normals.is_empty() && normals.len() == points.len() {
                if smooth_cloth_normals && !garment_deformed && base.len() == points.len() {
                    Some(rotate_vertex_normals(base.as_slice()))
                } else if garment_deformed {
                    let ref_pts: &[Vec3] = if smooth_cloth_normals && base.len() == points.len() {
                        base.as_slice()
                    } else {
                        skirt_posed
                    };
                    Some(rotate_vertex_normals(ref_pts))
                } else {
                    None
                }
            } else {
                None
            };
            #[cfg(test)] pose313_probe::mark(7);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(7);}
            let part_surface_tex = part.texture.map(|idx| {
                (
                    idx,
                    self.textures[idx]
                        .handle
                        .as_ref()
                        .map(|h| h.id())
                        .or_else(|| {
                            self.headless_texture_ids
                                .then_some(egui::TextureId::Managed(idx as u64 + 1))
                        }),
                )
            });
            let part_double_sided = self
                .fragments
                .as_ref()
                .is_some_and(|assets| assets.double_sided(part_index));
            let part_skin_bias = part.tags.role == Role::Skin
                || self
                    .fragments
                    .as_ref()
                    .is_some_and(|assets| assets.skin_bias(part_index));
            let support = pelvis.filter(|_| part_skin_bias ||
                matches!(part.tags.role, Role::Plain | Role::Garment | Role::Stockings));
            if auto_seat && (part_skin_bias || part.leg_bound || part.tags.role == Role::Stockings) {
                if let (Some(lap), Some(joints), Some(skin)) = (&lap, seat_joints, part.skin) {
                    if !part.influences.is_empty() {
                        for &vi in &part.indices {
                            let i = vi as usize;
                            let p = points[i];
                            if !lap.supports(p) { continue; }
                            let attached = part.joint_weights(i)
                                .filter(|&(slot, _)| self.skins[skin].joints.get(slot as usize)
                                    .is_some_and(|&bone| joints.contains(&Some(bone))))
                                .map(|(_, weight)| weight).sum::<f32>();
                            if attached >= 0.6 { seat_samples.push(p); }
                        }
                    }
                }
            }
            // Bows and cords are often separate, untagged meshes attached to the spine.
            let trim = matches!(part.tags.role, Role::Plain | Role::Garment)
                && !part_skin_bias && part.skin_material_rank == 0 && !part.leg_bound;
            #[cfg(test)] pose313_probe::mark(8);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(8);}
            // Derive this certificate from current source provenance, never from
            // the last frame or a prior packet's positions/normals.
            #[cfg(any(test,feature="room-dev"))]
            let partpack368=if partpack370_cert &&
                self.room_pose.is_some() && self.fragments.is_some()
                && part.indices.len()/3>=1024
                && (!matches!(model.partpack370_mode,6|7)||(support.is_none()&&!track_rear&&!use_atlas&&!has_lighting&&!part.grip_passthrough))
            {
                #[cfg(test)]
                let at=std::time::Instant::now();
                let source_normals=cloth_vertex_normals.as_deref().unwrap_or(normals);
                let run=start.filter(|_|window_clip.is_none()
                    && part.nylon.is_none() && nylon_points.is_none() && nylon_mask.is_none()
                    && source_normals.len()==points.len() && !source_normals.is_empty()
                    && source_normals.iter().all(|n| n.is_finite() && n.length_squared()>0.))
                    .map(|base|super::surface_gl::PackRun368{
                        material:part_index, first:model.faces.len(), triangles:part.indices.len()/3,
                        base, vertices:points.len(), generation:self.partpack370_generation,
                        index_addr:part.indices.as_ptr() as usize,
                        uv_addr:part.uv.as_ptr() as usize, textured:part_surface_tex.is_some(),
                        color,skin:part_skin_bias,
                    });
                #[cfg(test)]
                super::surface_gl::meta368_record(at.elapsed());
                run
            }else{None};
            #[cfg(test)]
            let emit_census362=if EMIT362.with(|v|v.borrow().is_some()){
                Some((std::time::Instant::now(),model.faces.len(),
                    self.room_pose.is_some() && self.fragments.is_some() && window_clip.is_none()
                    && part.nylon.is_none() && nylon_points.is_none() && nylon_mask.is_none()
                    && support.is_none() && !track_rear))
            } else {None};
            #[cfg(all(not(test),feature="room-dev"))]
            let face374_part=face374.as_mut().map(|p|{
                p.mark(11); // certificate preparation only
                let ordinary=window_clip.is_none() && part.nylon.is_none()
                    && nylon_points.is_none() && nylon_mask.is_none()
                    && support.is_none() && !track_rear;
                let source_normals=cloth_vertex_normals.as_deref().unwrap_or(normals);
                let direct=start.is_some() && source_normals.len()==points.len() && !source_normals.is_empty();
                let simple=ordinary && direct && !has_lighting && !use_atlas && !part.grip_passthrough;
                let meta=face_stage374::PartStart{
                    part:part_index,input:part.indices.len()/3,first:model.faces.len(),
                    points:points.len(),ordinary,direct,simple,textured:part_surface_tex.is_some(),
                    lighting:has_lighting,atlas:use_atlas,grip:part.grip_passthrough,
                };
                p.probe_overhead();meta
            });

            // 510 retains immutable current source for later exact picking.
            // Preserve original unique vertex-group allocation and sole order;
            // only omit the redundant CPU face payload already resident on GPU.
            let mut deferred510=false;
            if let (Some(context),Some(pose),Some(direct_start))=(context510.as_ref(),gpu_pose.as_ref(),start){
                if !cloth&&!garment_deformed&&part.cloth.targets().next().is_none()
                    &&part.nylon.is_none()&&nylon_points.is_none()&&nylon_mask.is_none()
                    &&!has_lighting&&!use_atlas&&!part.grip_passthrough&&support.is_none()
                    &&model.faces.len()==model.fragment_faces.len()&&model.faces.len()==model.indexed.len()
                    &&model.faces.len()==model.surfaces.len()&&model.lighting.is_empty()&&model.draw_faces.is_empty()
                {
                    let source_normals=cloth_vertex_normals.as_deref().unwrap_or(normals);
                    if let Some(source)=pose.source510(part_index).filter(|s|s.matches(part,targets)){
                        if source_normals.len()==points.len()&&!source_normals.is_empty()
                            &&source.indices.iter().all(|&i|(i as usize)<points.len())
                            &&(direct_start as usize).checked_add(points.len()).is_some_and(|end|end<=model.unique.len())
                            &&points.iter().zip(&model.unique[direct_start as usize..direct_start as usize+points.len()])
                                .all(|(a,b)|a.to_array().map(f32::to_bits)==b.to_array().map(f32::to_bits))
                            &&(if part_surface_tex.is_some(){part.uv.len()>=points.len()}else{source.indices.iter().all(|&i|part.uv.get(i as usize).map_or(true,|uv|uv.x.to_bits()==0&&uv.y.to_bits()==0))})
                        {
                            for (side,ids) in source.soles.iter().enumerate(){
                                for &i in ids{model.include_sole(side,points[i as usize]);}
                            }
                            model.resident510.push(ResidentDeferred510{first:model.faces.len(),direct_start,
                                points_len:points.len(),source:source.clone(),context:context.clone(),
                                normals:Arc::from(source_normals),color,texture:part_surface_tex,
                                double_sided:part_double_sided,skin:part_skin_bias,role:part.tags.role});
                            deferred510=true;
                        }
                    }
                }
            }
            // FaceEmit378 certified same-current direct subset. No source vertex,
            // triangle, target, sole or material is removed or quantized.
            #[cfg(all(not(test),feature="room-dev"))]
            let mode378=if self.normal_face_emit386!=0
                && NORMAL_FACE_SCENE386.load(std::sync::atomic::Ordering::Acquire) {
                self.normal_face_emit386
            }else{face_emit378_mode(self.partpack370_mode)};
            #[cfg(all(not(test),feature="room-dev"))]
            let eligible378=!deferred510 && mode378!=0 && self.room_pose.is_some() && self.fragments.is_some()
                && window_clip.is_none() && part.nylon.is_none() && nylon_points.is_none()
                && nylon_mask.is_none() && support.is_none() && !track_rear
                && !has_lighting && !use_atlas && !part.grip_passthrough
                && model.faces.len()==model.fragment_faces.len()
                && model.faces.len()==model.indexed.len() && model.faces.len()==model.surfaces.len()
                && start.is_some() && cloth_vertex_normals.as_deref().unwrap_or(normals).len()==points.len()
                && !cloth_vertex_normals.as_deref().unwrap_or(normals).is_empty();
            #[cfg(all(not(test),feature="room-dev"))]
            let first378=model.faces.len();
            #[cfg(all(not(test),feature="room-dev"))]
            let mut witness378=None;
            #[cfg(all(not(test),feature="room-dev"))]
            if eligible378 && mode378>=2 {
                let source_normals=cloth_vertex_normals.as_deref().unwrap_or(normals);
                let direct_start=start.expect("certified direct index");
                let emit378=|out:&mut Model| {
                    for (fi,t) in part.indices.chunks_exact(3).enumerate(){
                        let [a,b,c]=[t[0] as usize,t[1] as usize,t[2] as usize];
                        let target=triangle_target([targets[a],targets[b],targets[c]]);
                        let cloth=part.cloth.target(fi).filter(|t|state.permits_target(*t));
                        if cloth.is_some_and(|target|state.torn(target)){continue;}
                        let vertices=[points[a],points[b],points[c]];
                        if let Some(foot @ (Target::LeftFoot | Target::RightFoot))=target{
                            let side=usize::from(foot==Target::RightFoot);
                            for p in vertices{out.include_sole(side,p);}
                        }
                        out.fragment_faces.push(super::surface_gl::Face{part:part_index,ids:[a,b,c],blend:None,
                            normals:[source_normals[a],source_normals[b],source_normals[c]],
                            double_sided:part_double_sided,skin:part_skin_bias,hair:part.tags.role==Role::Hair});
                    let cloth_below_waist = cloth.filter(|t| {
                        if !matches!(t, Target::Hem(_)) {
                            return true;
                        }
                        match (anatomy, torso_box) {
                            (Some(body), Some((hips_p, bottom_y, _, span, ..))) => {
                                let p = (points[a] + points[b] + points[c]) / (3. * self.scale) + self.center;
                                (p - hips_p).dot(body.up) < bottom_y + 0.10 * span
                            }
                            _ => true,
                        }
                    });
                    // A garment can cover the seat. Keep the hanging hem
                    // grabbable below that region and don't hit through hair.
                    let back_tap = seat && !matches!(part.tags.role, Role::Hair)
                        && !target.is_some_and(|t| t.is_limb() || t==Target::Head)
                        && anatomy.is_some_and(|body| {
                            let p=(vertices[0]+vertices[1]+vertices[2])/(3.*self.scale)+self.center;
                            body.seat(p)
                        });
                    let target = back_tap.then_some(Target::Backside).or(cloth_below_waist).or_else(|| {
                        if let Some(t) = target {
                            if t != Target::Torso {
                                if matches!(t, Target::Breast { .. }) && !permits_breast {
                                    return Some(Target::Torso);
                                }
                                return state.permits_target(t).then_some(t);
                            }
                        }
                        if matches!(part.tags.role, Role::Hair | Role::Stockings) { return None; }
                        let Some(body) = anatomy else { return target; };
                        let p = (points[a] + points[b] + points[c]) / (3. * self.scale) + self.center;
                        if permits_breast {
                            if let (Some(center), Some((_, _, _, span, half_w, _))) = (chest, torso_box) {
                                let d = p - center;
                                let x = d.dot(body.side);
                                let y = d.dot(body.up);
                                if d.dot(body.front) > 0.06 * span
                                    && (x.abs() / (0.78 * half_w)).powi(2) + (y / (0.18 * span)).powi(2) < 1.
                                {
                                    return Some(Target::Breast { left: x >= 0. });
                                }
                            }
                        }
                        if let Some((hips_p, bottom_y, neck_y, _span, half_w, half_d)) = torso_box {
                            let d = p - hips_p;
                            let y = d.dot(body.up);
                            if target == Some(Target::Torso) {
                                return (y >= bottom_y).then_some(Target::Torso);
                            }
                            if target.is_none()
                                && y >= bottom_y
                                && y <= neck_y
                                && d.dot(body.side).abs() <= half_w
                                && d.dot(body.front).abs() <= half_d
                            {
                                return Some(Target::Torso);
                            }
                            return None;
                        }
                        let height = (p - body.center).dot(body.up) / body.length;
                        target.filter(|_| height >= 0.06)
                    });
                        out.indexed.push([direct_start+t[0],direct_start+t[1],direct_start+t[2]]);
                        out.faces.push(Face{vertices,color,target});
                        out.surfaces.push(part_surface_tex.map(|(idx,texture)|Surface{
                            gloss:[0;3],source:idx,texture,uv:[part.uv[a],part.uv[b],part.uv[c]],
                        }));
                    }
                };
                if mode378==2{emit378(&mut model);}
                else{
                    let mut check=Model{feet:model.feet,soles:model.soles,..Model::default()};
                    emit378(&mut check);witness378=Some(check);
                }
            }
            #[cfg(all(not(test),feature="room-dev"))]
            let stock378=!deferred510&&!(eligible378 && mode378==2);
            #[cfg(not(all(not(test),feature="room-dev")))]
            let stock378=!deferred510;
            if stock378 {
            for (fi, t) in part.indices.chunks_exact(3).enumerate() {
                let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
                let target = triangle_target([targets[a], targets[b], targets[c]]);
                let cloth = part.cloth.target(fi).filter(|t| state.permits_target(*t));
                if (nylon.is_none() || part.nylon.is_none()) && cloth.is_some_and(|target| state.torn(target)) {
                    continue;
                }
                let interpolate = |ps: [Vec3; 3], w: Vec3| ps[0] * w.x + ps[1] * w.y + ps[2] * w.z;
                let pulled = nylon_points.is_some() && nylon_reached.as_ref().is_none_or(|reached| reached.get(fi).copied().unwrap_or(false));
                let refine=part.nylon.as_ref().filter(|_|pulled || (nylon_mask.is_some() && self.fragments.is_none()));
                let fine = refine.map(|mesh| {
                    let stride = mesh.fine_per_face();
                    &mesh.fine[fi * stride..(fi + 1) * stride]
                });
                let hanging = window_clip.as_mut().filter(|_| {
                    part.nylon.is_none()
                        && (part.tags.role == Role::Skirt
                            || part.skirt_faces.get(fi) == Some(&true)
                            || (trim && matches!(target, None | Some(Target::Torso))))
                });
                // Hanging geometry must not lower its own clipping edge.
                let seat_support = support.filter(|_| hanging.is_none());
                let clipped = hanging.and_then(|clip| clip.clip([points[a], points[b], points[c]]));
                let count = clipped.map_or_else(|| fine.map_or(1, |faces| faces.len()), |faces| faces.len());
                for i in 0..count {
                    let child=fine.map(|faces|faces[i]);
                    let bary = clipped.map(|faces| faces[i])
                        .or_else(|| child.map(|face| face.bary))
                        .unwrap_or([Vec3::X, Vec3::Y, Vec3::Z]);
                    let split = child.is_some() || clipped.is_some();
                    let vertices = if let (Some(child),Some(posed))=(child,&nylon_points) {
                        child.ids.map(|i|posed[i])
                    } else if split {
                        bary.map(|w| interpolate([points[a], points[b], points[c]], w))
                    } else {
                        [points[a], points[b], points[c]]
                    };
                    let uv = |[a, b, c]: [egui::Pos2; 3]| {
                        if split {
                            bary.map(|w| a + (b - a) * w.y + (c - a) * w.z)
                        } else {
                            [a, b, c]
                        }
                    };
                    let mut face_color=color;
                    let mask_uv = part.nylon.as_ref().map(|mesh| mesh.face_mask_uv(fi, bary));
                    if let Some(mask)=nylon_mask.as_ref().filter(|_|self.fragments.is_none()) {
                        let center = if let Some([ma, mb, mc]) = mask_uv {
                            (ma + mb + mc) / 3.
                        } else {
                            let [a,b,c]=uv([part.uv[a],part.uv[b],part.uv[c]]);
                            glam::Vec2::new((a.x+b.x+c.x)/3.,(a.y+b.y+c.y)/3.)
                        };
                        let cover=mask.cover(center);
                        if cover==0 {continue;}
                        let [r,g,b,a]=color.to_srgba_unmultiplied();
                        face_color=Color32::from_rgba_unmultiplied(r,g,b,(u16::from(a)*u16::from(cover)/255) as u8);
                    }
                    // Measure only rendered foot triangles, including rigid boot attachments.
                    if let Some(foot @ (Target::LeftFoot | Target::RightFoot)) = target {
                        let side = usize::from(foot == Target::RightFoot);
                        for p in vertices { model.include_sole(side, p); }
                    }
                    if let Some(mask_uv) = mask_uv {
                        model.nylon_faces.insert(model.faces.len(),super::nylon::Face {part:part_index,source:fi,bary,mask_uv});
                    }
                    if part.grip_passthrough {
                        model.grip_passthrough.insert(model.faces.len());
                    }
                    if self.fragments.is_some() {
                        let mut corners = if let Some(smooth) = cloth_vertex_normals.as_deref() {
                            [smooth[a], smooth[b], smooth[c]]
                        } else if normals.is_empty() {
                            let geometric = (points[b] - points[a])
                                .cross(points[c] - points[a])
                                .normalize_or_zero();
                            [geometric; 3]
                        } else {
                            [normals[a], normals[b], normals[c]]
                        };
                        if split {
                            corners = bary.map(|w| interpolate(corners, w).normalize_or_zero());
                        }
                        if let Some((child, normals)) = child.zip(nylon_normals.as_deref()) {
                            corners = child.ids.map(|i| normals[i]);
                        }
                        model.fragment_faces.push(super::surface_gl::Face{part:part_index,ids:[a,b,c],blend:split.then_some(bary),
                            normals:corners,double_sided:part_double_sided,skin:part_skin_bias,hair:part.tags.role==Role::Hair});
                    }
                    if has_lighting {
                        model.lighting.push((!part.lighting.is_empty()).then(|| {
                            let mut normal = if normals.is_empty() {
                                Vec3::ZERO
                            } else {
                                (normals[a] + normals[b] + normals[c]).normalize_or_zero()
                            };
                            if let Some(before) = cloth_normals.as_ref().map(|v| v[fi]) {
                                let after = (points[b] - points[a])
                                    .cross(points[c] - points[a])
                                    .normalize_or_zero();
                                if before != Vec3::ZERO && after != Vec3::ZERO && before != after {
                                    normal = Quat::from_rotation_arc(before, after) * normal;
                                }
                            } else if garment_deformed {
                                let max_shift_sq = points[a]
                                    .distance_squared(skirt_posed[a])
                                    .max(points[b].distance_squared(skirt_posed[b]))
                                    .max(points[c].distance_squared(skirt_posed[c]));
                                if max_shift_sq > normal_eps_sq {
                                    let before = (skirt_posed[b] - skirt_posed[a])
                                        .cross(skirt_posed[c] - skirt_posed[a])
                                        .normalize_or_zero();
                                    let after = (points[b] - points[a])
                                        .cross(points[c] - points[a])
                                        .normalize_or_zero();
                                    if before != Vec3::ZERO && after != Vec3::ZERO && before != after {
                                        normal = Quat::from_rotation_arc(before, after) * normal;
                                    }
                                }
                            }
                            super::material::FacePaint {
                                part: part_index as u32,
                                triangle: fi as u32,
                                normal,
                                blend: split.then_some(bary),
                            }
                        }));
                    }
                    if let Some((center, length, front)) = seat_support {
                        // Hanging shins, hems and hair must never define the seat height.
                        for p in vertices {
                            if p.y >= model.ledge_support.map_or(center.y, |low| low.y) { continue; }
                            let d = p - center;
                            if d.length_squared() > (0.29 * length).powi(2)
                                || (!lying && d.dot(front) > 0.08 * length) {continue;}
                            // A mixed material can contain both the seat and loose panels.
                            // Use the original triangle's skinning even after UV/cloth subdivision.
                            if !lying {
                                let (Some(joints),Some(skin))=(seat_joints,part.skin) else {continue};
                                if part.influences.is_empty() || d.y < -0.19*length {continue;}
                                let attached = [a,b,c].map(|vi|part.joint_weights(vi)
                                    .filter(|&(slot,_)| self.skins[skin].joints.get(slot as usize)
                                        .is_some_and(|&bone|joints.contains(&Some(bone))))
                                    .map(|(_,weight)|weight).sum::<f32>());
                                if attached.iter().sum::<f32>() < 1.8 {continue;}
                            }
                            model.ledge_support = Some(p);
                        }
                    }
                    let cloth_below_waist = cloth.filter(|t| {
                        if !matches!(t, Target::Hem(_)) {
                            return true;
                        }
                        match (anatomy, torso_box) {
                            (Some(body), Some((hips_p, bottom_y, _, span, ..))) => {
                                let p = (points[a] + points[b] + points[c]) / (3. * self.scale) + self.center;
                                (p - hips_p).dot(body.up) < bottom_y + 0.10 * span
                            }
                            _ => true,
                        }
                    });
                    // A garment can cover the seat. Keep the hanging hem
                    // grabbable below that region and don't hit through hair.
                    let back_tap = seat && !matches!(part.tags.role, Role::Hair)
                        && !target.is_some_and(|t| t.is_limb() || t==Target::Head)
                        && anatomy.is_some_and(|body| {
                            let p=(vertices[0]+vertices[1]+vertices[2])/(3.*self.scale)+self.center;
                            body.seat(p)
                        });
                    let target = back_tap.then_some(Target::Backside).or(cloth_below_waist).or_else(|| {
                        if let Some(t) = target {
                            if t != Target::Torso {
                                if matches!(t, Target::Breast { .. }) && !permits_breast {
                                    return Some(Target::Torso);
                                }
                                return state.permits_target(t).then_some(t);
                            }
                        }
                        if matches!(part.tags.role, Role::Hair | Role::Stockings) { return None; }
                        let Some(body) = anatomy else { return target; };
                        let p = (points[a] + points[b] + points[c]) / (3. * self.scale) + self.center;
                        if permits_breast {
                            if let (Some(center), Some((_, _, _, span, half_w, _))) = (chest, torso_box) {
                                let d = p - center;
                                let x = d.dot(body.side);
                                let y = d.dot(body.up);
                                if d.dot(body.front) > 0.06 * span
                                    && (x.abs() / (0.78 * half_w)).powi(2) + (y / (0.18 * span)).powi(2) < 1.
                                {
                                    return Some(Target::Breast { left: x >= 0. });
                                }
                            }
                        }
                        if let Some((hips_p, bottom_y, neck_y, _span, half_w, half_d)) = torso_box {
                            let d = p - hips_p;
                            let y = d.dot(body.up);
                            if target == Some(Target::Torso) {
                                return (y >= bottom_y).then_some(Target::Torso);
                            }
                            if target.is_none()
                                && y >= bottom_y
                                && y <= neck_y
                                && d.dot(body.side).abs() <= half_w
                                && d.dot(body.front).abs() <= half_d
                            {
                                return Some(Target::Torso);
                            }
                            return None;
                        }
                        let height = (p - body.center).dot(body.up) / body.length;
                        target.filter(|_| height >= 0.06)
                    });
                    if use_atlas {
                        model.draw_faces.push(part.atlas.get(fi).copied().flatten().map(|mut surface| {
                            surface.uv = uv(surface.uv);
                            surface
                        }));
                    }
                    model
                        .indexed
                        .push(start.filter(|_| !split).map_or([u32::MAX; 3], |s| [s + t[0], s + t[1], s + t[2]]));
                    if back_tap && track_rear {
                        model.rear_faces.push(model.faces.len());
                    }
                    model.faces.push(Face {
                        vertices,
                        color: face_color,
                        target,
                    });
                    model.surfaces.push(part_surface_tex.map(|(idx, texture)| {
                        Surface {
                            gloss: [0; 3],
                            source: idx,
                            texture,
                            uv: uv([part.uv[a], part.uv[b], part.uv[c]]),
                        }
                    }));
                }
            }
            } // stock378: complete ORIGINAL loop
            #[cfg(all(not(test),feature="room-dev"))]
            if eligible378{
                let count=model.faces.len()-first378;
                if let Some(check)=witness378.as_ref(){
                    face_emit378_witness(&model,first378,check);
                }
                if self.normal_face_emit386==2 {
                    // Normal fast activation witnessed once, no per-part atomics/logging.
                    static FIRST:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    if count>0 {FIRST.get_or_init(||{
                        eprintln!("FACE_EMIT386_PREVIEW active=true faces={count} hybrid={}",gpu_pose.is_some());
                    });}
                }else{
                    face_emit378_record(mode378,gpu_pose.is_some(),count,witness378.is_some());
                }
            }
            #[cfg(all(not(test),feature="room-dev"))]
            if let (Some(p),Some(meta))=(face374.as_mut(),face374_part){
                p.finish_face(meta,&model);
            }
            #[cfg(any(test,feature="room-dev"))]
            if let Some(run)=partpack368 {
                #[cfg(test)]
                let at=std::time::Instant::now();
                // With no nylon and no window clip, there is no subdivision.
                // Exactly source.len()/3 faces proves no torn/hidden face skipped.
                let end=run.first+run.triangles;
                if model.faces.len()==end && model.fragment_faces.len()==end
                    && model.indexed.len()==end && model.surfaces.len()==end
                {
                    model.pack_runs368.push(run);
                }
                #[cfg(test)]
                super::surface_gl::meta368_record(at.elapsed());
            }
            #[cfg(test)] pose313_probe::mark(9);
            #[cfg(all(not(test),feature="room-dev"))]
            if let Some(p)=face374.as_mut(){p.mark(12);}
            #[cfg(test)] if let Some((at,before,eligible))=emit_census362 {
                let elapsed=at.elapsed().as_secs_f64()*1000.;
                EMIT362.with(|v|v.borrow_mut().as_mut().expect("active emit census").push(
                    (part_index,part.indices.len()/3,model.faces.len()-before,eligible,elapsed)));
            }
            remaining[part.vertex_group] -= 1;
            if remaining[part.vertex_group] == 0 {
                groups[part.vertex_group] = None;
            }
        }
        });
        };
        if work532.is_empty(){
            run532(&mut std::collections::HashMap::new());
        }else{
            let tp=torso_pose.as_ref().expect("532 current torso");
            let fit=&self.garment_fit;
            type Job532<'a>=(usize,Vec<Vec3>,Option<&'a garment_fit::PanelEdges>,std::sync::mpsc::Sender<Fit532>);
                let solve=|jobs:Vec<Job532<'_>>|{
                    for (pi,points,panel,tx) in jobs{
                        let at=std::time::Instant::now();
                        let panel=panel.and_then(|p|p.fit(&points));
                        let fitted=fit.apply(pi,tp,panel.as_deref().unwrap_or(&points));
                        let us=at.elapsed().as_micros() as u64;
                        let _=tx.send((points,panel,fitted,us));
                    }
                };
            std::thread::scope(|scope|{
                let mut left=Vec::<Job532<'_>>::new();let mut right=Vec::<Job532<'_>>::new();
                let mut jobs=std::collections::HashMap::new();
                for (pi,points,panel) in work532{
                    let (tx,rx)=std::sync::mpsc::channel();
                    jobs.insert(pi,rx);
                    if pi==15{left.push((pi,points,panel,tx));}else{right.push((pi,points,panel,tx));}
                }
                let solve=&solve;
                let a=scope.spawn(move||solve(left));
                let b=scope.spawn(move||solve(right));
                run532(&mut jobs);
                debug_assert!(jobs.is_empty());
                drop(jobs);
                // On a worker panic, exact fallback above already used the
                // original solver for every result not delivered.
                let _=a.join();let _=b.join();
            });
        }
        drop(run532);
        if full_cpu502{
            // CPU model contains all original faces incl picking/source IDs.
            // Verify exact ordered resident source coverage before any draw skip.
            let keep=gpu_pose.as_ref().is_some_and(|pose|pose.certify_full_cpu502(self,&model));
            if keep{
                if let Some(p)=gpu_pose.as_mut().and_then(Arc::get_mut){p.full_cpu502=true;}
                else{gpu_pose=None;}
            }else{gpu_pose=None;}
        }
        if resident526_enabled()&&full_cpu502&&gpu_pose.as_ref().is_some_and(|p|p.full_cpu502){
            let complete=self.resident526_ready&&gpu_pose.as_ref().is_some_and(|p|p.bind_vertices==21782&&p.draws.len()==16&&p.draws.iter().map(|d|d.count as usize).sum::<usize>()==80760&&p.draws.len()==model.resident510.len()
                &&p.draws.iter().zip(&model.resident510).all(|(d,s)|d.part==s.source.part
                    &&d.bind_count==s.source.first_vertices.len()
                    &&d.bind_first.checked_add(d.bind_count).is_some_and(|end|end<=p.bind_vertices)
                    &&s.source.first_vertices.iter().all(|&i|(i as usize)<s.points_len&&s.normals.get(i as usize).is_some_and(|n|n.is_finite()&&n.length_squared()>0.))
                    &&s.source.indices.len()==d.count as usize
                    &&s.normals.len()==s.points_len));
            if !complete{gpu_pose=None; eprintln!("RESIDENT526 FALLBACK incomplete current spans; stock CPU");}
        }
        if !model.resident510.is_empty(){
            if !gpu_pose.as_ref().is_some_and(|p|p.full_cpu502){
                // Actual source/renderer candidate rejected; recover original
                // full Model from same immutable pose, no simulation rerun.
                model.materialize_resident510();
            }else{
                static FIRST510:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                FIRST510.get_or_init(||eprintln!("RESIDENT510 OMIT triangles={} spans={} full_cpu_bounds=true same_current_snapshot=true",model.resident510.iter().map(|s|s.source.indices.len()/3).sum::<usize>(),model.resident510.len()));
            }
        }
        model.gpu_skin = gpu_pose;
        // Fit the invisible receiver to the supporting shoe only in a grounded stance.
        // Authored motion and airborne grabs keep the fixed rest floor.
        if motion.is_none() && clip.is_none() && act.is_none() && self.knock_time.is_none()
            && state.activity() == Activity::Idle && state.torso_hold <= 0.
            && !grab.as_deref().is_some_and(|g| g.active())
        {
            if let (Some((_, floor)), Some(sole)) = (&mut model.ground, model.soles.into_iter().flatten().reduce(f32::min)) {
                if (sole - *floor).abs() <= 0.04 * model.metre {
                    *floor = sole;
                }
            }
        }
        if state.censor() {
            let scaled_bone = |name: &str| {
                self.bones
                    .get(name)
                    .map(|&n| (world[n].transform_point3(Vec3::ZERO) - self.center) * self.scale)
            };
            let hips = scaled_bone("hips").unwrap_or(Vec3::new(0., -0.19, 0.));
            let chest_bone = scaled_bone("chest")
                .or_else(|| scaled_bone("spine"))
                .unwrap_or(Vec3::new(0., 0.22, 0.));
            let neck = scaled_bone("neck")
                .or_else(|| scaled_bone("head"))
                .unwrap_or(chest_bone + Vec3::Y * 0.14 * self.scale);
            let torso_h = (neck.y - hips.y).max(0.28 * self.scale);

            // Tier 1: exact posed breast geometry (authored breast mesh, VRM bust bones, or anatomical ellipsoid).
            let mut bmin = Vec3::splat(f32::INFINITY);
            let mut bmax = Vec3::splat(f32::NEG_INFINITY);
            let mut has_breast = false;
            for face in &model.faces {
                if matches!(face.target, Some(Target::Breast { .. })) {
                    for &p in &face.vertices {
                        bmin = bmin.min(p);
                        bmax = bmax.max(p);
                        has_breast = true;
                    }
                }
            }
            let shoulder_span = scaled_bone("leftUpperArm")
                .zip(scaled_bone("rightUpperArm"))
                .map(|(l, r)| (l - r).length())
                .unwrap_or(0.32 * self.scale);
            let (upper_anchor, upper_size) = if has_breast {
                let mut center = (bmin + bmax) * 0.5;
                // Lower slightly so the bar covers the full underbust & hollow torso seam cleanly.
                center.y -= 0.030 * self.scale;
                let w = ((bmax.x - bmin.x) + 0.22 * self.scale)
                    .max(shoulder_span * 0.95)
                    .clamp(0.40 * self.scale, 0.68 * self.scale);
                let h = ((bmax.y - bmin.y) + 0.11 * self.scale)
                    .clamp(0.21 * self.scale, 0.30 * self.scale);
                (center, [w, h])
            } else {
                // Tier 2: generic humanoid proportion fallback (works on any GLB/VRM without breast bones).
                let forward = anatomy.map_or(Vec3::Z, |b| b.front);
                let center = Vec3::new(chest_bone.x, hips.y + 0.54 * torso_h, chest_bone.z)
                    + forward * (0.055 * self.scale);
                let w = (shoulder_span * 1.05).clamp(0.40 * self.scale, 0.66 * self.scale);
                let h = (torso_h * 0.46).clamp(0.21 * self.scale, 0.29 * self.scale);
                (center, [w, h])
            };

            let hip_span = scaled_bone("leftUpperLeg")
                .zip(scaled_bone("rightUpperLeg"))
                .map(|(l, r)| (l - r).length())
                .unwrap_or(0.20 * self.scale);
            let lower_anchor = hips - Vec3::Y * (0.045 * self.scale);
            let lower_size = [
                (hip_span * 2.3).clamp(0.44 * self.scale, 0.62 * self.scale),
                (0.24 * self.scale).clamp(0.20, 0.32),
            ];
            model.censor = Some([upper_anchor, lower_anchor]);
            model.censor_sizes = Some([upper_size, lower_size]);
        }
        if !seat_samples.is_empty() {
            // A stray weighted vertex must not lift the entire seated avatar.
            let low = seat_samples.len() / 25;
            let (_, support, _) = seat_samples.select_nth_unstable_by(low, |a,b| a.y.total_cmp(&b.y));
            model.ledge_support = Some(*support);
        }
        if motion.is_none() {
            model.animate_props(state);
        }
        #[cfg(test)] pose313_probe::mark(10);
        #[cfg(all(not(test),feature="room-dev"))]
        if let Some(p)=face374.take(){p.commit(&model,nested491.get());}
        model
    }
    #[cfg(all(feature = "desktop", not(target_os = "android")))]
    pub(super) fn stream_bones(&self) -> Vec<String> {
        let mut names = self.bones.keys().filter(|n| crate::openani::supported(n)).cloned().collect::<Vec<_>>();
        names.sort();
        names
    }
    fn apply_live(&self, input: &crate::openani::Pose, local: &mut [Trs]) {
        for (name, &q) in &input.rotations {
            let Some(&i) = self.bones.get(name) else { continue };
            if name == "hips" || ["Leg", "Foot", "Toes"].iter().any(|suffix| name.ends_with(suffix)) {
                continue;
            }
            let basis = self.rest_rotations[i];
            let delta = Quat::from_array(q);
            if self.standing && input.standing_arms && crate::openani::standing_arm(name) {
                let parent_rest = basis * self.rest[i].r.inverse();
                local[i].r = (parent_rest.inverse() * delta * parent_rest * local[i].r).normalize();
            } else {
                local[i].r = (self.rest[i].r * basis.inverse() * delta * basis).normalize();
            }
        }
    }
}

pub fn inspect_model(args: &[String], use_profile: bool) -> Result<String, String> {
    fn target(s: &str) -> Result<Target, String> {
        match s {
            "left-hand" => Ok(Target::LeftHand),
            "right-hand" => Ok(Target::RightHand),
            "left-foot" => Ok(Target::LeftFoot),
            "right-foot" => Ok(Target::RightFoot),
            "head" => Ok(Target::Head),
            "backside" => Ok(Target::Backside),
            _ => match s.split(':').collect::<Vec<_>>().as_slice() {
                ["hem", n] => n
                    .parse::<u8>()
                    .ok()
                    .filter(|n| *n < 24)
                    .map(Target::Hem)
                    .ok_or_else(|| "Некорректный hem".into()),
                ["stocking", leg @ ("left" | "right"), r, c] => Ok(Target::Stocking {
                    left: *leg == "left",
                    row: r
                        .parse::<u8>()
                        .ok()
                        .filter(|n| *n < 8)
                        .ok_or("Некорректный ряд")?,
                    col: c
                        .parse::<u8>()
                        .ok()
                        .filter(|n| *n < 16)
                        .ok_or("Некорректный сектор")?,
                }),
                _ => Err("Неизвестная цель".into()),
            },
        }
    }
    let (path, mut args) = args
        .split_first()
        .ok_or("inspect-model FILE [--clip INDEX] [--time-ms MS] [--hold PART X Y Z]")?;
    let path = Path::new(path);
    let mut clip = None;
    let mut time = 0;
    let mut reach = None;
    let mut state = Companion::default();
    let mut materials = false;
    let mut material_faces = std::collections::BTreeSet::<usize>::new();
    let profile = if use_profile {
        let p = crate::profile::Profile::load(path)?;
        p.apply(&mut state, &mut crate::chat::Chat::default());
        Some(p)
    } else {
        None
    };
    while !args.is_empty() {
        match args {
            [flag, rest @ ..] if flag == "--materials" => {
                materials = true;
                args = rest;
            }
            [flag, ids, rest @ ..] if flag == "--material-faces" => {
                for v in ids.split(',') {
                    material_faces.insert(v.parse().map_err(|_| "Неверный индекс грани")?);
                }
                materials = true;
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--pose" => {
                state.pose = match v.as_str() {
                    "front" => crate::Pose::Front,
                    "back" => crate::Pose::Back,
                    _ => return Err("Выберите front или back".into()),
                };
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--outfit" => {
                state.wear(state.select(v).ok_or("Неверный наряд")?);
                state.advance(650);
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--action" => {
                state.act(state.action_for(v)?.ok_or("Неизвестное действие")?)?;
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--advance" => {
                state.advance(v.parse().map_err(|_| "Некорректная длительность")?);
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--tear" => {
                state.tear(target(v)?)?;
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--press" => {
                state.press(target(v)?)?;
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--move" => {
                state.move_by(v.parse().map_err(|_| "Некорректное смещение")?)?;
                args = rest;
            }
            [flag, rest @ ..] if flag == "--release" => {
                if state.contact.is_some() || reach.is_none() {
                    state.release()?;
                }
                reach = None;
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--clip" => {
                clip = Some(v.parse().map_err(|_| "Неверный индекс клипа")?);
                args = rest;
            }
            [flag, v, rest @ ..] if flag == "--time-ms" => {
                time = v.parse().map_err(|_| "Неверное время")?;
                args = rest;
            }
            [flag, part, x, y, z, rest @ ..] if flag == "--hold" => {
                let target = target(part)?;
                let f = |s: &str| {
                    s.parse::<f32>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or("Неверная координата")
                };
                reach = Some((target, Vec3::new(f(x)?, f(y)?, f(z)?)));
                args = rest;
            }
            _ => return Err("Неизвестный аргумент inspect-model".into()),
        }
    }
    let path = match &profile {
        Some(p) => p
            .selected_asset(&state)
            .ok_or("Профиль выбрал встроенный манекен")?,
        None => path,
    };
    let rig = Rig::open(path)?;
    let mut report = rig.report(path, clip, time, reach, &state)?;
    report["outfit"] = state.outfit_id().into();
    report["hairstyle"] = state.hairstyle.clone().into();
    if materials {
        let model = rig.frame(clip.map(|id| (id, time as f32 / 1000.)), &state, reach);
        if material_faces
            .last()
            .is_some_and(|&i| i >= model.faces.len())
        {
            return Err("Индекс грани вне модели".into());
        }
        let view = super::scene::View::for_state(
            egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(440., 610.)),
            1.,
            &state,
            model.turn_pivot,
        );
        let projected = view.project(&model);
        let colors = projected
            .iter()
            .filter_map(|f| f.4.map(|s| (s.source, (f.2.to_array(), s.gloss))))
            .collect::<std::collections::HashMap<_, _>>();
        let mut groups = std::collections::BTreeMap::<usize, (usize, usize, usize, usize)>::new();
        let mut samples = vec![];
        for (i, m) in model.lighting.iter().enumerate() {
            let Some(m) = m else { continue };
            let s = model.materials[m.part as usize].samples[m.triangle as usize];
            let entry = groups.entry(s.index).or_insert((0, 0, 0, 0));
            let first = entry.0 == 0;
            entry.0 += 1;
            entry.1 += usize::from(m.normal != Vec3::ZERO);
            entry.2 += usize::from(s.ao < 1.);
            entry.3 += usize::from(colors.get(&i).is_some_and(|v| v.1 != [0; 3]));
            if first || material_faces.contains(&i) {
                let [a, b, c] = model.faces[i].vertices;
                let geom = (b - a).cross(c - a).normalize_or_zero();
                let mut normal = view.rot()
                    * if m.normal == Vec3::ZERO {
                        geom
                    } else {
                        m.normal
                    };
                if (view.rot() * geom).z < 0. {
                    normal = -normal;
                }
                samples.push(serde_json::json!({"face":i,"material":s.index,"normal_world":m.normal.to_array(),"geometric_world":geom.to_array(),"normal_camera":normal.to_array(),"toon":s.toon.is_some(),"unlit":s.unlit,"ao":s.ao,"specular_rgb":s.spec.to_array(),"exponent":s.power,"base":model.faces[i].color.to_array(),"diffuse_rgba":colors.get(&i).map(|v|v.0),"highlight_rgb":colors.get(&i).map(|v|v.1)}));
            }
        }
        report["material_lighting"] = serde_json::json!({"counts":groups.iter().map(|(&id,&(faces,normals,occluded,highlights))|
            serde_json::json!({"material":id,"faces":faces,"smooth_normals":normals,"occluded_faces":occluded,"highlight_faces":highlights})).collect::<Vec<_>>(),"samples":samples});
    }
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Zone;
    use serde_json::{json, Value};
    fn articulated() -> Rig {
        let (mut doc, data) = authored_wardrobe();
        let mut nodes = doc["nodes"].as_array().unwrap().clone();
        let mut bones = serde_json::Map::new();
        let mut add = |name: String, parent: Option<usize>, p: [f32; 3]| {
            let i = nodes.len();
            nodes.push(json!({"translation":p,"children":[]}));
            if let Some(n) = parent {
                nodes[n]["children"].as_array_mut().unwrap().push(i.into());
            }
            if !name.is_empty() {
                bones.insert(name, json!(i));
            }
            i
        };
        let hips = add("hips".into(), None, [0., -0.20, 0.]);
        let torso = add("spine".into(), Some(hips), [0., 0.21, 0.]);
        let chest = add("chest".into(), Some(torso), [0., 0.22, 0.]);
        let head = add("head".into(), Some(chest), [0., 0.43, 0.]);
        for (side, s) in [("left", 1.), ("right", -1.)] {
            add(format!("{side}Eye"), Some(head), [s * 0.05, 0.03, 0.11]);
            let sh = add(format!("{side}Shoulder"), Some(chest), [s * 0.08, 0.08, 0.]);
            let arm = add(format!("{side}UpperArm"), Some(sh), [s * 0.11, 0., 0.]);
            let elbow = add(
                format!("{side}LowerArm"),
                Some(arm),
                [s * 0.34, -0.055, -0.045],
            );
            let hand = add(format!("{side}Hand"), Some(elbow), [s * 0.31, -0.055, 0.09]);
            for (f, z) in [
                ("Thumb", 0.047),
                ("Index", 0.027),
                ("Middle", 0.007),
                ("Ring", -0.013),
                ("Little", -0.033),
            ] {
                let names = if f == "Thumb" {
                    ["Metacarpal", "Proximal", "Distal"]
                } else {
                    ["Proximal", "Intermediate", "Distal"]
                };
                let mut n = hand;
                for (k, name) in names.into_iter().enumerate() {
                    let t = if k == 0 {
                        [s * if f == "Thumb" { 0.024 } else { 0.055 }, 0., z]
                    } else {
                        [s * 0.024, 0., if f == "Thumb" { 0.009 } else { 0. }]
                    };
                    n = add(format!("{side}{f}{name}"), Some(n), t);
                }
                add(String::new(), Some(n), [s * 0.015, 0., 0.]);
            }
            let thigh = add(format!("{side}UpperLeg"), Some(hips), [s * 0.12, 0., 0.]);
            let knee = add(
                format!("{side}LowerLeg"),
                Some(thigh),
                [s * 0.01, -0.31, 0.04],
            );
            let ankle = add(format!("{side}Foot"), Some(knee), [0., -0.31, -0.05]);
            add(format!("{side}Toes"), Some(ankle), [0., -0.035, 0.13]);
        }
        for n in &mut nodes {
            if n["children"].as_array().is_some_and(|a| a.is_empty()) {
                n.as_object_mut().unwrap().remove("children");
            }
        }
        doc["nodes"] = nodes.into();
        doc["scenes"][0]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(hips.into());
        doc["extras"] = json!({"openanimates":{"humanoid":bones,"restingPose":"standing"}});
        Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap()
    }
    fn metrics(
        r: &Rig,
        s: &Companion,
        reach: Option<(Target, Vec3)>,
        motion: Option<&super::super::dance::Sample>,
    ) -> Value {
        let mut v = Value::Null;
        r.evaluate(None, s, reach, motion, Some(&mut v));
        v
    }
    fn vec(v: &Value) -> Vec3 {
        Vec3::from_array(serde_json::from_value(v.clone()).unwrap())
    }
    fn check_ledge_rigs(check: impl Fn(&Rig)) {
        check(&articulated());
        if let Some(path) = std::env::var_os("OPENANIMATES_TEST_SEAT_MODEL") {
            let path = std::path::PathBuf::from(path);
            let rig = Rig::decode(&read(&path, LIMIT).unwrap(), path.parent().unwrap()).unwrap();
            check(&rig);
        }
    }

    #[test]
    fn procedural_ledge_seat_bends_and_releases_the_humanoid() {
        check_ledge_rigs(|rig| {
            let mut state = Companion::default();
            let rest = metrics(rig, &state, None, None);
            let bone = |pose: &Value, name| vec(&pose["bones"][name]["position"]);
            let hips = bone(&rest, "hips");

            state.ledge_seated = true;
            state.advance(155);
            let preparing = metrics(rig, &state, None, None);
            assert!(bone(&preparing, "hips").y > hips.y);
            state.advance(605);
            let seated = metrics(rig, &state, None, None);
            for [thigh, knee, ankle, wrist] in [
                ["leftUpperLeg", "leftLowerLeg", "leftFoot", "leftHand"],
                ["rightUpperLeg", "rightLowerLeg", "rightFoot", "rightHand"],
            ] {
                let thigh_length = bone(&rest, thigh).distance(bone(&rest, knee));
                let shin_length = bone(&rest, knee).distance(bone(&rest, ankle));
                let thigh_delta = bone(&seated, knee) - bone(&seated, thigh);
                let shin_delta = bone(&seated, ankle) - bone(&seated, knee);
                assert!(thigh_delta.y > -0.50 * thigh_length, "{thigh} should rise towards horizontal: {thigh_delta:?}");
                assert!(shin_delta.y < -0.70 * shin_length, "{knee} should let the shin hang: {shin_delta:?}");
                assert!((thigh_delta.length() - thigh_length).abs() < 1e-4);
                assert!((shin_delta.length() - shin_length).abs() < 1e-4);
                assert!(bone(&seated, wrist).distance(bone(&seated, knee)) < 0.82 * thigh_length);
            }

            state.ledge_seated = false;
            state.advance(240);
            let lifting = metrics(rig, &state, None, None);
            let ankle = "leftFoot";
            assert!(bone(&lifting, ankle).distance(bone(&seated, ankle)) > 0.01);
            assert!(bone(&lifting, ankle).distance(bone(&rest, ankle)) > 0.01);
            state.advance(240);
            let lifted = metrics(rig, &state, None, None);
            assert!(bone(&lifted, ankle).distance(bone(&rest, ankle)) < 1e-5);

            state.press(Target::Torso).unwrap();
            state.advance(350);
            state.release().unwrap();
            state.ledge_seated = true;
            state.advance(155);
            let from_carry = metrics(rig, &state, None, None);
            assert!(bone(&from_carry, "leftFoot").y > bone(&rest, "leftFoot").y + 0.01);
        });
    }

    #[test]
    fn procedural_ledge_forearms_clear_the_face() {
        use crate::ui::ledge::{LedgePose::*, LedgeStyle};
        check_ledge_rigs(|rig| {
            let body = rig.body(&rig.world(&rig.rest)).unwrap();
            let length = body.length * rig.scale;
            for pose in [Prone, Side] {
                for mirrored in [false, true] {
                    let mut state = Companion::default();
                    state.advance(7500);
                    state.ledge_style = Some(LedgeStyle { pose, mirrored, started_at: state.now() });
                    state.ledge_seated = true;
                    for dt in [1200, 1000, 1000, 1000] {
                        state.advance(dt);
                        let frame = metrics(rig, &state, None, None);
                        let head = vec(&frame["bones"]["head"]["position"]);
                        for side in ["left", "right"] {
                            if pose == Side && (side == "right") != mirrored { continue; }
                            let hand = &frame["hands"][side];
                            let wrist = vec(&hand["wrist"]);
                            let palm = vec(&hand["palm_normal"]);
                            let fingers = hand["digits"].as_object().unwrap().values().flat_map(|d| {
                                d["joints"].as_array().unwrap().iter().map(vec).chain([vec(&d["tip"])])
                            });
                            if pose == Prone {
                                assert!(palm.y < -0.75);
                                assert!((wrist.y - rig.scaled(rig.ledge_anchor()).y).abs() < 0.07 * length);
                                assert!(std::iter::once(wrist).chain(fingers).all(|p| p.y < head.y - 0.12 * length));
                            } else {
                                // The wrist can come forward under the jaw. Fingers at cheek
                                // height must stay behind the face as the palm supports the head.
                                assert!(wrist.y < head.y - 0.07 * length && palm.y > 0.4,
                                    "{side} wrist {wrist:?}, head {head:?}, palm {palm:?}");
                                for p in fingers {
                                    assert!(p.y < head.y - 0.07 * length || (p - head).dot(body.front) < 0.02 * length,
                                        "{side} finger {p:?}, head {head:?}");
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    #[test]
    fn procedural_ledge_idle_moves_free_hands_and_keeps_support() {
        use crate::ui::ledge::{LedgePose::*, LedgeStyle};
        check_ledge_rigs(|rig| {
            let length = rig.body(&rig.world(&rig.rest)).unwrap().length * rig.scale;
            let wrists = |state: &Companion| {
                let frame = metrics(rig, state, None, None);
                ["left", "right"].map(|side| {
                    let wrist = vec(&frame["bones"][format!("{side}Hand")]["position"]);
                    if state.ledge_style.is_some_and(|s| s.pose == Brace && s.mirrored == (side == "left")) {
                        let hip = vec(&frame["bones"][format!("{side}UpperLeg")]["position"]);
                        let knee = vec(&frame["bones"][format!("{side}LowerLeg")]["position"]);
                        assert!(wrist.distance(hip.lerp(knee, 0.4)) < length * 0.22, "{side} hand left the thigh");
                    }
                    if let Some(hand) = frame["hands"].get(side) {
                        let elbow = vec(&frame["bones"][format!("{side}LowerArm")]["position"]);
                        let flex = (wrist - elbow).angle_between(vec(&hand["finger_direction"]));
                        assert!(flex < 1.50, "{side} wrist bent by {} degrees", flex.to_degrees());
                    }
                    wrist / length
                })
            };
            for pose in [Dangle, CrossAnkles, Brace, Tuck] {
                for mirrored in [false, true] {
                    let mut state = Companion::default();
                    state.advance(7_500);
                    state.ledge_style = Some(LedgeStyle { pose, mirrored, started_at: state.now() });
                    state.ledge_seated = true;
                    state.advance(800);
                    let rest = wrists(&state);
                    let mut travel = [0_f32; 2];
                    let mut held = rest;
                    for _ in 0..4 {
                        // Sample both the lap and the alternate supports through a full rest.
                        for _ in 0..5 {
                            state.advance(5_000);
                            for (i, p) in wrists(&state).into_iter().enumerate() {
                                assert!(held[i].distance(p) < 0.02, "{pose:?}, wrist {i} shifted too soon");
                            }
                        }
                        for _ in 0..18 {
                            state.advance(500);
                            held = wrists(&state);
                            for (i, p) in held.into_iter().enumerate() {
                                assert!(p.is_finite());
                                travel[i] = travel[i].max(rest[i].distance(p));
                            }
                        }
                    }
                    for (i, moved) in travel.into_iter().enumerate() {
                        let ok = match pose {
                            Brace if i == usize::from(mirrored) => moved < 0.02,
                            // The free hand only shifts on the thigh, never sweeps up to the face.
                            Brace => (0.02..0.10).contains(&moved),
                            _ => moved > 0.07,
                        };
                        assert!(ok, "{pose:?}, mirror={mirrored}, wrist {i} moved {moved} leg lengths");
                    }
                }
            }
        });
    }

    #[test]
    fn imported_hands_fold_at_each_joint_and_hold_both_hem_edges() {
        let rig = articulated();
        let mut s = Companion::default();
        let rest = metrics(&rig, &s, None, None);
        s.act(crate::Action::Knock).unwrap();
        s.advance(400);
        let knock = metrics(&rig, &s, None, None);
        let left = &knock["hands"]["left"];
        let reference = &rest["hands"]["left"];
        for f in ["Index", "Middle", "Ring", "Little"] {
            assert!(
                left["digits"][f]["tip_to_wrist"].as_f64().unwrap()
                    < reference["digits"][f]["tip_to_wrist"].as_f64().unwrap() * 0.83
            );
        }
        assert!(
            left["min_digit_axis_distance"].as_f64().unwrap()
                >= left["clearance_radius"].as_f64().unwrap() * 1.99
        );
        assert_eq!(
            knock["hands"]["right"]["digits"],
            rest["hands"]["right"]["digits"]
        );
        s.advance(700);
        // The side zones are screen-relative in the front pose; only center uses both hands.
        for (z, gripping_hands) in [
            (Zone::Left, &["right"][..]),
            (Zone::Center, &["left", "right"][..]),
            (Zone::Right, &["left"][..]),
        ] {
            s.lift(z).unwrap();
            // Check the held pose after the cloth finishes rising, not just after the reach.
            s.advance(1050);
            let mut lift = Value::Null;
            let lifted_model = rig.evaluate(None, &s, None, None, Some(&mut lift));
            for side in ["left", "right"] {
                let h = &lift["hands"][side];
                if !gripping_hands.contains(&side) {
                    assert!(h["pinch"]["hem_target"].is_null(), "{z:?} {side}");
                    assert_eq!(h["wrist"], rest["hands"][side]["wrist"], "{z:?} {side}");
                    continue;
                }
                assert!(
                    vec(&h["palm_normal"]).z < -0.5,
                    "{z:?} {side} {}",
                    h["palm_normal"]
                );
                assert!(vec(&h["wrist"]).distance(vec(&rest["hands"][side]["wrist"])) > 0.06);
                let miss = h["pinch"]["hem_distance"].as_f64().unwrap();
                assert!(miss < 0.012, "{z:?} {side} missed hem by {miss}");
                let center = vec(&h["pinch"]["center"]);
                assert!(
                    lifted_model.anchors.iter().any(|&(target, anchor)| {
                        matches!(target, Target::Hem(_)) && anchor.distance(center) < 0.012
                    }),
                    "{z:?} {side} missed the posed hem"
                );
                let gap = h["pinch"]["gap"].as_f64().unwrap();
                assert!(gap < 0.029, "{z:?} {side} pinch gap {gap}");
            }
            s.stop_lift().unwrap();
        }
        s.act(crate::Action::Color(crate::HairColor::Pink)).unwrap();
        s.advance(550);
        let spray = metrics(&rig, &s, None, None);
        assert!(
            spray["hands"]["left"]["digits"]["Middle"]["tip_to_wrist"]
                .as_f64()
                .unwrap()
                < reference["digits"]["Middle"]["tip_to_wrist"]
                    .as_f64()
                    .unwrap()
                    * 0.92
        );
        s.advance(900);
        s.press(Target::Head).unwrap();
        s.advance(500);
        s.move_by(12).unwrap();
        let cheeks = metrics(&rig, &s, None, None);
        let head = vec(&cheeks["bones"]["head"]["position"]);
        for side in ["left", "right"] {
            assert!(vec(&cheeks["hands"][side]["digits"]["Middle"]["tip"]).distance(head) < 0.32);
        }
        assert!(cheeks["morph_weights"]["3"][0].as_f64().unwrap() > 0.8);
        let dance = super::super::dance::Sample::default();
        let pure = metrics(&rig, &Companion::default(), None, Some(&dance));
        assert_eq!(
            pure,
            metrics(&rig, &s, Some((Target::LeftHand, Vec3::Y)), Some(&dance))
        );
    }
    #[test]
    fn both_ankles_keep_forward_toes_and_gaze_settles_on_the_viewer() {
        let rig = articulated();
        for (side, other, target, sign) in [
            ("left", "right", Target::LeftFoot, 1.),
            ("right", "left", Target::RightFoot, -1.),
        ] {
            let mut s = Companion::default();
            let rest = metrics(&rig, &s, None, None);
            s.press(target).unwrap();
            let pos = |v: &Value, n: &str| vec(&v["bones"][n]["position"]);
            let thigh = pos(&rest, &format!("{side}UpperLeg"));
            let goal = thigh + Vec3::new(sign * 0.44, -0.03, 0.10);
            let reach = Some((target, goal));
            let mut gaze = vec![];
            for ms in [0, 90, 90, 620, 150, 110, 200] {
                s.advance(ms);
                gaze.push(vec(&metrics(&rig, &s, reach, None)["gaze"]).length());
            }
            assert!(
                gaze[0] == 0.
                    && gaze[1] > 0.1
                    && gaze[1] < gaze[2]
                    && gaze[3] > gaze[4]
                    && gaze[4] > gaze[5]
                    && gaze[6] < 0.01
            );
            let raised = metrics(&rig, &s, reach, None);
            let ankle = pos(&raised, &format!("{side}Foot"));
            assert!(ankle.distance(goal) < 0.002);
            let toe = pos(&raised, &format!("{side}Toes")) - ankle;
            assert!(toe.normalize().z > 0.60);
            let support = format!("{other}Foot");
            assert!(pos(&raised, &support).distance(pos(&rest, &support)) < 0.002);
            assert!(pos(&raised, "head").distance(pos(&rest, "head")) > 0.035);
            s.advance(3100);
            assert_eq!(s.reaction(), Reaction::Puzzled);
            s.release().unwrap();
            s.advance(300);
            assert_eq!(s.reaction(), Reaction::Neutral);
        }
    }

    fn authored_wardrobe() -> (Value, Vec<u8>) {
        let mut doc = json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0,1,2,3]}],"nodes":[{"mesh":0},{"mesh":1},{"mesh":2},{"mesh":3}],"meshes":[],"buffers":[],"bufferViews":[],"accessors":[]});
        let mut data = Vec::new();
        fn accessor(doc: &mut Value, data: &mut Vec<u8>, p: &[Vec3]) -> usize {
            let idx = doc["accessors"].as_array().unwrap().len();
            let offset = data.len();
            for q in p {
                for v in q.to_array() {
                    data.extend(v.to_le_bytes());
                }
            }
            let lo = p
                .iter()
                .copied()
                .fold(Vec3::splat(f32::INFINITY), Vec3::min);
            let hi = p
                .iter()
                .copied()
                .fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
            doc["bufferViews"]
                .as_array_mut()
                .unwrap()
                .push(json!({"buffer":0,"byteOffset":offset,"byteLength":data.len()-offset}));
            doc["accessors"].as_array_mut().unwrap().push(json!({"bufferView":idx,"componentType":5126,"count":p.len(),"type":"VEC3","min":lo.to_array(),"max":hi.to_array()}));
            idx
        }
        let tube = |x: f32, r: f32, bottom: f32, height: f32| {
            let p = |col: usize, row: usize| {
                let a = (col % 32) as f32 * std::f32::consts::TAU / 32.;
                Vec3::new(
                    x + r * a.cos(),
                    bottom + row as f32 * height / 8.,
                    r * a.sin(),
                )
            };
            let mut result = vec![];
            for row in 0..8 {
                for col in 0..32 {
                    let [a, b, c, d] = [
                        p(col, row),
                        p(col + 1, row),
                        p(col + 1, row + 1),
                        p(col, row + 1),
                    ];
                    result.extend([a, b, c, a, c, d]);
                }
            }
            result
        };
        let mut skirt = tube(0., 0.31, -0.4, 0.42);
        skirt.extend([
            Vec3::new(0.4, -0.87, 0.),
            Vec3::new(0.405, -0.87, 0.),
            Vec3::new(0.4, -0.865, 0.),
        ]);
        let mut socks = tube(-0.15, 0.055, -0.86, 0.45);
        socks.extend(tube(0.15, 0.055, -0.86, 0.45));
        let triangle = vec![
            Vec3::new(-0.1, 0.55, 0.1),
            Vec3::new(0.1, 0.55, 0.1),
            Vec3::new(0., 0.83, 0.),
        ];
        for (part, positions) in [skirt, socks, triangle.clone(), triangle]
            .into_iter()
            .enumerate()
        {
            let pos = accessor(&mut doc, &mut data, &positions);
            let mut mesh = json!({"primitives":[{"attributes":{"POSITION":pos}}]});
            if part < 3 {
                mesh["extras"] =
                    json!({"openanimates":{"role":(["skirt","stockings","hair"][part])}});
                if part == 0 {
                    mesh["primitives"][0]["extras"] =
                        json!({"openanimates":{"outfits":["01","02"]}});
                }
            } else {
                mesh["extras"] = json!({"targetNames":["left","right"],"openanimates":{"expressions":{"blink":["left",1]}}});
                let l = accessor(
                    &mut doc,
                    &mut data,
                    &[Vec3::Y * 0.05, Vec3::ZERO, Vec3::ZERO],
                );
                let r = accessor(
                    &mut doc,
                    &mut data,
                    &[Vec3::ZERO, -Vec3::Y * 0.07, Vec3::ZERO],
                );
                mesh["primitives"][0]["targets"] = json!([{"POSITION":l},{"POSITION":r}]);
            }
            doc["meshes"].as_array_mut().unwrap().push(mesh);
        }
        doc["buffers"] = json!([{"byteLength":data.len()}]);
        (doc, data)
    }

    #[test]
    fn avatar_package_switch_is_atomic_preserves_live_chat_and_stops_old_contacts() {
        use super::super::App;
        let tmp = tempfile::tempdir().unwrap();
        let model = tmp.path().join("body.glb");
        let (doc, buf) = fixture();
        std::fs::write(&model, glb(&doc, &buf)).unwrap();
        let package = tmp.path().join("avatar.json");
        let other = tmp.path().join("other.glb");
        let (doc2, buf2) = authored_wardrobe();
        std::fs::write(&other, glb(&doc2, &buf2)).unwrap();
        let mut manifest = json!({"format":"openanimates-avatar/1","asset":"body.glb","wardrobe":{"name":"Лист","default":"rain","outfits":[{"id":"rain","name":"Накидка","hem":["right"],"hair_assets":{"waves":"other.glb"}},{"id":"dry","name":"Куртка","asset":"other.glb"}]}});
        std::fs::write(&package, manifest.to_string()).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::default();
        app.saved.apply(&mut app.state, &mut app.chat);
        app.state.pose = crate::Pose::Back;
        app.chat.history.push(crate::chat::Message {
            role: "user".into(),
            content: "Синий фонарь".into(),
        });
        let id = app.chat.dsh_directory.clone();
        // Package assets are returned as canonical paths, but the temp root may be an alias.
        let assert_loaded = |app: &App, path: &Path| {
            assert_eq!(Path::new(&app.loaded_path), path.canonicalize().unwrap());
        };
        app.request_avatar_change(&ctx, super::super::AvatarSelection::Package(package.clone()));
        let _ = ctx.run(egui::RawInput { time: Some(1.), ..Default::default() }, |ctx| {
            app.tick_avatar_change(ctx, f32::MAX);
            assert_ne!(Path::new(&app.loaded_path), model.canonicalize().unwrap());
            app.avatar_change.as_mut().unwrap().paint(&ctx.debug_painter(), ctx.screen_rect());
            app.tick_avatar_change(ctx, 0.1);
            assert_ne!(Path::new(&app.loaded_path), model.canonicalize().unwrap());
        });
        let _ = ctx.run(egui::RawInput { time: Some(2.), ..Default::default() }, |ctx| {
            app.tick_avatar_change(ctx, 0.1);
        });
        assert_eq!(app.state.outfit_id(), "rain");
        assert_loaded(&app, &model);
        let previous = app.state.clone();
        app.state.set_hairstyle("waves".into());
        assert_eq!(app.state.style, previous.style);
        assert_eq!(app.state.outfit, previous.outfit);
        app.commit_outfit(&ctx, previous);
        assert_loaded(&app, &other);
        let previous = app.state.clone();
        app.choose(&ctx, 1, 1);
        // She changes with a snap of her fingers: the outfit is on after the first one.
        assert_eq!(app.state.outfit_id(), "rain");
        app.state.advance(800);
        app.tick_switch(&ctx);
        app.commit_outfit(&ctx, previous);
        assert_eq!(app.state.outfit_id(), "dry");
        let previous = app.state.clone();
        app.state.set_hairstyle("plain".into());
        app.chat
            .handle_phrase(&mut app.state, "Лист, надень накидку")
            .unwrap_err();
        app.chat
            .handle_phrase(&mut app.state, "Лист, надень rain")
            .unwrap();
        app.commit_outfit(&ctx, previous);
        assert_loaded(&app, &model);
        app.contact = Some((Target::LeftHand, Vec3::Y));
        #[cfg(not(target_os="android"))]
        {
            let (client,owner)=crate::dsh::avatar::connect(&app.state);
            let active=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
            for (id,path) in [("dry",&other),("rain",&model)] {
                let request=json!({"action":"outfit","value":id,"request_id":id});
                std::thread::scope(|scope|{
                    let worker=scope.spawn(||client.call("avatar_apply",&request,active.clone()));
                    let call=owner.queue.recv_timeout(std::time::Duration::from_secs(1)).unwrap();
                    app.apply_avatar_call(&ctx,call);
                    assert_eq!(worker.join().unwrap().unwrap()["state"]["outfit"],id);
                });
                assert_loaded(&app, path);
                assert_eq!(app.state.outfit_id(),id);
            }
            app.contact=Some((Target::LeftHand,Vec3::Y));
        }
        app.state.press(Target::LeftHand).unwrap();
        std::fs::write(tmp.path().join("bad.glb"), b"invalid").unwrap();
        manifest["asset"] = "bad.glb".into();
        std::fs::write(&package, manifest.to_string()).unwrap();
        assert!(app.switch_avatar(&ctx, Some(&package)).is_err());
        assert_eq!(app.contact, Some((Target::LeftHand, Vec3::Y)));
        assert_loaded(&app, &model);
        assert!(app.state.release().is_ok());
        app.switch_avatar(&ctx, None).unwrap();
        assert!(app.contact.is_none());
        assert_eq!(app.state.outfit_id(), "default");
        assert_eq!(app.state.pose, crate::Pose::Back);
        assert_eq!(app.chat.dsh_directory, id);
        assert_eq!(app.chat.history[0].content, "Синий фонарь");
    }
    #[test]
    fn custom_catalog_selects_sixth_row_and_filters_hair_and_grabbable_faces() {
        use super::super::App;
        let (mut doc, data) = authored_wardrobe();
        let last = doc["meshes"].as_array().unwrap().len();
        doc["meshes"][last - 4]["primitives"][0]["extras"]["openanimates"]["outfits"] =
            json!(["wind"]);
        doc["meshes"][last - 2]["extras"]["openanimates"]["hairstyles"] = json!(["braid"]);
        let rig = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
        let mut outfits = (1..=4)
            .map(|n| json!({"id":format!("item-{n}"),"name":format!("Образ {n}")}))
            .collect::<Vec<_>>();
        outfits.push(json!({"id":"wind","name":"Плащ","hairstyle":"braid","hem":["right"]}));
        outfits.push(json!({"id":"walk","name":"Гольфы","stockings":true,"censor":true}));
        let wardrobe: crate::wardrobe::Wardrobe =
            serde_json::from_value(json!({"name":"Ива","default":"wind","outfits":outfits}))
                .unwrap();
        let mut app = App::default();
        app.state.install_wardrobe(wardrobe, false);
        let cloak = rig.frame(None, &app.state, None);
        assert!(cloak.censor.is_none());
        assert!(cloak.anchor(Target::Hem(0)).is_some());
        assert!(cloak.anchor(Target::Hem(12)).is_none());
        assert!(!cloak
            .anchors
            .iter()
            .any(|(t, _)| matches!(t, Target::Stocking { .. })));
        app.choose(&egui::Context::default(), 1, 5);
        assert_eq!(app.state.outfit_id(), "walk");
        assert_eq!(app.state.hairstyle, "braid");
        let socks = rig.frame(None, &app.state, None);
        assert!(socks.censor.is_some());
        assert!(Model::mannequin(&app.state, None).censor.is_some());
        assert!(matches!(
            app.state.effect(),
            Some((crate::Effect::Change, _))
        ));
        assert_eq!(socks.faces.len() + 513, cloak.faces.len());
        assert!(!socks
            .anchors
            .iter()
            .any(|(t, _)| matches!(t, Target::Hem(_))));
        let hole = socks
            .anchors
            .iter()
            .find(|(t, _)| matches!(t, Target::Stocking { .. }))
            .unwrap()
            .0;
        app.state.tear(hole).unwrap();
        assert!(rig.frame(None, &app.state, None).faces.len() < socks.faces.len());
        app.state.hairstyle = "short".into();
        app.state.reset_stockings();
        assert_eq!(
            rig.frame(None, &app.state, None).faces.len() + 1,
            socks.faces.len()
        );
    }
    #[test]
    fn tagged_glb_uses_the_authored_vertices_for_cloth_hair_and_paired_expressions() {
        let (doc, data) = authored_wardrobe();
        let rig = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
        let mut s = Companion::default();
        let base = rig.frame(None, &s, None);
        let hem = Target::Hem(6);
        let origin = base.anchor(hem).unwrap();
        let held = rig.frame(None, &s, Some((hem, origin + Vec3::Y * 0.18)));
        assert!(held.anchor(hem).unwrap().y > origin.y + 0.16);
        assert_eq!(held.faces[512].vertices, base.faces[512].vertices);
        assert!(base.faces[512].target.is_none());
        s.advance(1000);
        assert_eq!(
            held.anchor(hem),
            rig.frame(None, &s, Some((hem, origin + Vec3::Y * 0.18)))
                .anchor(hem)
        );
        s.lift(Zone::Center).unwrap();
        s.advance(600);
        let rising = rig.frame(None, &s, None).anchor(hem).unwrap();
        // The hands reach first; the cloth lift reaches full amplitude after 1050 ms.
        s.advance(450);
        let lifted = rig.frame(None, &s, None).anchor(hem).unwrap();
        assert!(origin.y < rising.y && rising.y < lifted.y);
        assert!(lifted.y > origin.y + 0.17);
        s.stop_lift().unwrap();
        let patches = |left| {
            base.anchors.iter().filter_map(move |&(t, p)| {
                matches!(t,Target::Stocking{left:v,..}if v==left).then_some((t, p))
            })
        };
        let (hole, _) = patches(true).nth(24).unwrap();
        s.tear(hole).unwrap();
        let torn = rig.frame(None, &s, None);
        assert!(torn.faces.len() < base.faces.len());
        assert!(torn.faces.iter().all(|f| f.target != Some(hole)));
        let edge=patches(true).find(|(t,_)|matches!((hole,t),(Target::Stocking{row:a,col:b,..},Target::Stocking{row:c,col:d,..}) if a==*c&&(b+1)%16==*d)).unwrap();
        let reach = Some((edge.0, edge.1 - Vec3::X * 0.4));
        let pulled = rig.frame(None, &s, reach);
        let displaced = pulled.anchor(edge.0).unwrap();
        assert!(displaced.distance(edge.1) > 0.015 && displaced.distance(edge.1) <= 0.096);
        for (t, p) in patches(false) {
            assert_eq!(pulled.anchor(t), Some(p));
        }
        s.tear(patches(false).next().unwrap().0).unwrap();
        assert_eq!(rig.frame(None, &s, reach).anchor(edge.0), Some(displaced));
        s.reset_stockings();
        assert_eq!(rig.frame(None, &s, None).faces.len(), base.faces.len());
        s.act(crate::Action::Color(crate::HairColor::Pink)).unwrap();
        s.advance(1400);
        let pink = rig.frame(None, &s, None);
        assert_ne!(
            pink.faces[pink.faces.len() - 2].color,
            base.faces[base.faces.len() - 2].color
        );
        s.press(Target::Head).unwrap();
        s.advance(500);
        s.move_by(20).unwrap();
        let expression = rig.frame(None, &s, None);
        let a = pink.faces.last().unwrap();
        let b = expression.faces.last().unwrap();
        assert!(b.vertices[0].y > a.vertices[0].y && b.vertices[1].y < a.vertices[1].y);
        s.wear(crate::Outfit::Top);
        s.advance(650);
        assert_eq!(
            rig.frame(None, &s, None).faces.len() + 513,
            base.faces.len()
        );
    }
    #[test]
    fn outfit_manifest_switches_atomically_and_cpu_video_covers_bare_avatar() {
        use super::super::{App, VideoAvatar};
        let dir = tempfile::tempdir().unwrap();
        let (doc, data) = authored_wardrobe();
        for name in ["base.glb", "kimono.glb", "bun.glb", "pony.glb"] {
            std::fs::write(dir.path().join(name), glb(&doc, &data)).unwrap();
        }
        let profile = dir.path().join("profile.json");
        std::fs::write(&profile,r#"{"asset":"base.glb","outfit_assets":{"outfit_04":"kimono.glb","00":{"ponytail":"pony.glb","bun":"bun.glb"},"02":"broken.glb"}}"#).unwrap();
        let mut app = App::default();
        let ctx = egui::Context::default();
        app.saved = crate::profile::Profile::load(&profile).unwrap();
        app.sync_asset(&ctx, Some(&dir.path().join("base.glb")))
            .unwrap();
        // A newly loaded avatar is animated. Check cache reuse once it is idle.
        let Some(super::super::Resource::Animated(rig)) = &mut app.mesh else {
            panic!("expected a rigged avatar");
        };
        assert!(rig.warmup.take().is_some());
        let render = |app: &mut App| {
            let Some(super::super::Resource::Animated(r)) = app.mesh.as_ref() else {
                panic!()
            };
            let view = super::super::View::new(
                egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(440., 610.)),
                1.,
                app.state.pose,
            );
            let (frame, _, times) = app
                .frame
                .prepare(r, &app.state, None, None, None, view, None);
            (frame.model.faces.len(), times)
        };
        let (count, _) = render(&mut app);
        assert_eq!(render(&mut app).1, [std::time::Duration::ZERO; 4]);
        let (simple, buf) = fixture();
        let other = dir.path().join("other.glb");
        std::fs::write(&other, glb(&simple, &buf)).unwrap();
        app.sync_asset(&ctx, Some(&other)).unwrap();
        assert_ne!(count, render(&mut app).0);
        app.sync_asset(&ctx, Some(&dir.path().join("base.glb")))
            .unwrap();
        assert_eq!(count, render(&mut app).0);
        let wear = |app: &mut App, o: crate::Outfit| {
            let before = app.state.clone();
            app.state.wear(o);
            app.commit_outfit(&ctx, before);
        };
        wear(&mut app, crate::Outfit::Kimono);
        assert!(app.loaded_path.ends_with("kimono.glb"));
        wear(&mut app, crate::Outfit::Bare);
        assert!(app.loaded_path.ends_with("bun.glb"));
        let video = VideoAvatar::open(Some(&profile), &app.state).unwrap();
        let rgb = video.rgb(&app.state, 120);
        assert_eq!(rgb.len(), 120 * 120 * 3);
        assert!(rgb.chunks_exact(3).filter(|p| *p == [0, 0, 0]).count() > 500);
        std::fs::rename(dir.path().join("bun.glb"), dir.path().join("renamed.glb")).unwrap();
        app.sync_asset(&ctx, Some(&dir.path().join("bun.glb")))
            .unwrap();
        wear(&mut app, crate::Outfit::Lace);
        assert_eq!(app.state.outfit, crate::Outfit::Bare);
        assert!(app.loaded_path.ends_with("bun.glb"));
        assert!(!app.notice.is_empty());
        wear(&mut app, crate::Outfit::Top);
        wear(&mut app, crate::Outfit::Bare);
        assert!(app.loaded_path.ends_with("pony.glb"));
        app.saved.manual_override = true;
        app.saved.manual_asset = Some(dir.path().join("kimono.glb"));
        assert_eq!(
            app.saved.selected_asset(&app.state),
            Some(dir.path().join("kimono.glb").as_path())
        );
        let args = [
            profile.to_string_lossy().into_owned(),
            "--outfit".into(),
            "03".into(),
            "--outfit".into(),
            "00".into(),
        ];
        let report: Value = serde_json::from_str(&inspect_model(&args, true).unwrap()).unwrap();
        assert_eq!(report["name"], "pony");
        assert!(report["censor_anchors"].is_array());
    }

    fn fixture() -> (Value, Vec<u8>) {
        let mut data = vec![];
        let mut views = vec![];
        let mut append = |bytes: &[u8]| {
            views.push(json!({"buffer":0,"byteOffset":data.len(),"byteLength":bytes.len()}));
            data.extend_from_slice(bytes);
        };
        let floats = |values: &[f32]| {
            values
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<_>>()
        };
        append(&floats(&[0., 0., 0., 1., 0., 0., 0., 1., 0.]));
        append(&[0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]);
        append(&floats(&[0.5, 0.5, 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.]));
        append(&floats(&[0., 1.]));
        append(&floats(&[0., 0., 0., 1., 0., 0.]));
        let doc = json!({
            "asset":{"version":"2.0"}, "scene":0, "scenes":[{"nodes":[0,1]}],
            "nodes":[{"mesh":0,"skin":0},{"children":[2]},{}],
            "skins":[{"joints":[1,2]}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0,"JOINTS_0":1,"WEIGHTS_0":2}}]}],
            "buffers":[{"byteLength":data.len()}], "bufferViews":views,
            "accessors":[
                {"bufferView":0,"componentType":5126,"type":"VEC3","count":3,"min":[0,0,0],"max":[1,1,0]},
                {"bufferView":1,"componentType":5121,"type":"VEC4","count":3},
                {"bufferView":2,"componentType":5126,"type":"VEC4","count":3},
                {"bufferView":3,"componentType":5126,"type":"SCALAR","count":2,"min":[0],"max":[1]},
                {"bufferView":4,"componentType":5126,"type":"VEC3","count":2}
            ],
            "animations":[{"name":"Сдвиг","samplers":[{"input":3,"output":4}],
                "channels":[{"sampler":0,"target":{"node":2,"path":"translation"}}]}],
            "extensionsRequired":["VRMC_vrm"],"extensionsUsed":["VRMC_vrm"],
            "extensions":{"VRMC_vrm":{"humanoid":{"humanBones":{"leftHand":{"node":2}}}}}
        });
        (doc, data)
    }

    fn glb(doc: &Value, data: &[u8]) -> Vec<u8> {
        let mut json = serde_json::to_vec(doc).unwrap();
        while json.len() % 4 != 0 {
            json.push(b' ');
        }
        let mut result = b"glTF".to_vec();
        for n in [
            2,
            (28 + json.len() + data.len()) as u32,
            json.len() as u32,
            0x4e4f534a,
        ] {
            result.extend(n.to_le_bytes());
        }
        result.extend(json);
        result.extend((data.len() as u32).to_le_bytes());
        result.extend(*b"BIN\0");
        result.extend(data);
        result
    }

    fn material_card() -> (Value, Vec<u8>) {
        use image::ImageEncoder;
        let (mut doc, mut bytes) = fixture();
        let mut attr = |values: &[f32], kind: &str, count: usize| {
            let view = doc["bufferViews"].as_array().unwrap().len();
            doc["bufferViews"]
                .as_array_mut()
                .unwrap()
                .push(json!({"buffer":0,"byteOffset":bytes.len(),"byteLength":values.len()*4}));
            bytes.extend(values.iter().flat_map(|x| x.to_le_bytes()));
            let idx = doc["accessors"].as_array().unwrap().len();
            doc["accessors"]
                .as_array_mut()
                .unwrap()
                .push(json!({"bufferView":view,"type":kind,"count":count,"componentType":5126}));
            idx
        };
        let n = attr(&[0.4, 0.3, 1.].repeat(3), "VEC3", 3);
        let dn = attr(&[0., 0.3, 0.].repeat(3), "VEC3", 3);
        let uv0 = attr(&[0.25, 0.5].repeat(3), "VEC2", 3);
        let uv1 = attr(&[0.75, 0.5].repeat(3), "VEC2", 3);
        let weights = attr(&[0., 1.], "SCALAR", 2);
        let prim = &mut doc["meshes"][0]["primitives"][0];
        prim["attributes"]["NORMAL"] = n.into();
        prim["attributes"]["TEXCOORD_0"] = uv0.into();
        prim["attributes"]["TEXCOORD_1"] = uv1.into();
        prim["targets"] = json!([{"NORMAL":dn}]);
        prim["material"] = 0.into();
        doc["nodes"][1]["scale"] = json!([2, 1, 1]);
        doc["nodes"][0]["weights"] = json!([0]);
        doc["animations"][0]["samplers"]
            .as_array_mut()
            .unwrap()
            .push(json!({"input":3,"output":weights}));
        doc["animations"][0]["channels"]
            .as_array_mut()
            .unwrap()
            .push(json!({"sampler":1,"target":{"node":0,"path":"weights"}}));
        let mut png = vec![];
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(
                &[40, 80, 120, 128, 80, 160, 240, 0],
                2,
                1,
                image::ExtendedColorType::Rgba8,
            )
            .unwrap();
        let v = doc["bufferViews"].as_array().unwrap().len();
        doc["bufferViews"]
            .as_array_mut()
            .unwrap()
            .push(json!({"buffer":0,"byteOffset":bytes.len(),"byteLength":png.len()}));
        bytes.extend(png);
        while bytes.len() % 4 != 0 {
            bytes.push(0);
        }
        doc["buffers"][0]["byteLength"] = bytes.len().into();
        doc["images"] = json!([{"bufferView":v,"mimeType":"image/png"}]);
        doc["samplers"] = json!([{"magFilter":9728,"wrapS":10497,"wrapT":33071}]);
        doc["textures"] = json!([{"source":0,"sampler":0}]);
        doc["extensionsUsed"] = json!([
            "VRMC_vrm",
            "KHR_texture_transform",
            "KHR_materials_specular"
        ]);
        doc["extensionsRequired"] = json!(["VRMC_vrm", "KHR_materials_specular"]);
        doc["materials"] = json!([{"alphaMode":"BLEND","pbrMetallicRoughness":{"baseColorFactor":[0,0,0,1],"roughnessFactor":0.8,"baseColorTexture":{"index":0}},
            "occlusionTexture":{"index":0,"strength":0.5,"extensions":{"KHR_texture_transform":{"texCoord":1,"offset":[1.0,0.0]}}},
            "extensions":{"KHR_materials_specular":{"specularFactor":0.8,"specularTexture":{"index":0},"specularColorFactor":[0.7,0.8,1],"specularColorTexture":{"index":0,"texCoord":1}}},
            "extras":{"openanimates":{"toon":{"shadowColor":[0.1,0.2,0.3],"threshold":0,"softness":0.05}}}}]);
        (doc, bytes)
    }

    #[test]
    fn material_maps_normals_and_separate_highlight_follow_the_render_path() {
        let (doc, bytes) = material_card();
        let mut rig = Rig::decode(&glb(&doc, &bytes), Path::new(".")).unwrap();
        let s = rig.parts[0].lighting[0];
        assert!((s.ao - (0.5 + 0.5 * 80. / 255.)).abs() < 1e-6);
        let linear = |n: f32| ((n / 255. + 0.055) / 1.055).powf(2.4);
        let want =
            Vec3::new(0.7 * linear(80.), 0.8 * linear(160.), linear(240.)) * (0.8 * 128. / 255.);
        assert!(s.spec.distance(want) < 1e-6);
        assert!((s.power - 7.04).abs() < 1e-4);
        let mask = rig.parts[0].gloss_mask.unwrap();
        let pix = &rig.textures[mask].pixels.as_ref().unwrap().pixels;
        assert_eq!(pix[0].to_array(), [128; 4]);
        assert_eq!(pix[1].to_array(), [0; 4]);
        rig.headless_texture_ids = true;
        rig.prepare_atlas(None, 8192, false);
        let state = Companion::default();
        let model = rig.frame(None, &state, None);
        assert!(
            model.lighting[0]
                .unwrap()
                .normal
                .distance(Vec3::new(0.2, 0.3, 1.).normalize())
                < 1e-6
        );
        let anim = rig.frame(Some((0, 0.5)), &state, None);
        assert!(
            anim.lighting[0]
                .unwrap()
                .normal
                .distance(Vec3::new(0.2, 0.45, 1.).normalize())
                < 1e-6
        );
        let view = super::super::scene::View::new(
            egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(100., 100.)),
            1.,
            crate::Pose::Front,
        );
        let f = view.project(&model);
        let face = f.iter().find(|f| f.4.unwrap().source == 0).unwrap();
        assert_eq!(face.2, Color32::BLACK);
        let highlight = face.4.unwrap().gloss;
        assert!(highlight[2] > 0);
        let mesh = super::super::scene::View::meshes(&[*face], &model, true, vec![]);
        assert_eq!(mesh.len(), 1);
        assert_eq!(mesh[0].indices.len(), 6);
        assert_eq!(
            mesh[0].vertices[3].color.to_array(),
            [highlight[0], highlight[1], highlight[2], 0]
        );
        assert_ne!(mesh[0].vertices[0].uv, mesh[0].vertices[3].uv);
        let back = super::super::scene::View::new(
            egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(100., 100.)),
            1.,
            crate::Pose::Back,
        );
        let back = back.project(&model);
        assert_ne!(
            back.iter()
                .find(|f| f.4.unwrap().source == 0)
                .unwrap()
                .4
                .unwrap()
                .gloss,
            highlight
        );
    }

    #[test]
    fn material_toon_signed_terminator_and_unlit_ignore_view_dependent_terms() {
        let (mut doc, bytes) = material_card();
        for width in [0., 0.05] {
            doc["materials"][0]["extras"]["openanimates"]["toon"]["softness"] = width.into();
            let rig = Rig::decode(&glb(&doc, &bytes), Path::new(".")).unwrap();
            let sample = rig.parts[0].lighting[0];
            let (color, shine) = sample.shade(Color32::WHITE, -Vec3::X, Vec3::X, Vec3::X);
            assert_eq!(color.r(), (255. * sample.ao * 0.1) as u8);
            assert_eq!(shine, [0; 3]);
        }
        doc["materials"][0]["extensions"]["KHR_materials_unlit"] = json!({});
        let rig = Rig::decode(&glb(&doc, &bytes), Path::new(".")).unwrap();
        let sample = rig.parts[0].lighting[0];
        assert!(sample.unlit);
        let color = Color32::from_rgba_premultiplied(11, 32, 63, 127);
        assert_eq!(
            sample.shade(color, -Vec3::X, Vec3::X, Vec3::X),
            (color, [0; 3])
        );
    }

    #[test]
    fn back_stance_step_width_moves_both_feet_symmetrically_without_drift() {
        let rig = articulated();
        let feet = |s: &Companion| {
            [rig.frame(None, s, None), Model::mannequin(s, None)].map(|model| {
                [Target::LeftFoot, Target::RightFoot].map(|t| model.anchor(t).unwrap())
            })
        };
        let front = feet(&Companion::default());
        for mirrored in [false, true] {
            for step_width in [-1., 1.] {
                let mut s = Companion::default();
                s.turn_to(crate::Pose::Back);
                s.turn_style = crate::TurnStyle {
                    mirrored,
                    step_width,
                    torso_tilt: 0.,
                };
                s.advance(Companion::TURN_MS);
                let back = feet(&s);
                s.advance(400);
                let settled = feet(&s);
                for ((start, end), later) in front.into_iter().zip(back).zip(settled) {
                    // Both fixtures have parallel feet with the same toe offset on each side.
                    let side = (start[0] - start[1]).normalize();
                    let left = end[0] - start[0];
                    let right = end[1] - start[1];
                    assert!(left.dot(side) * step_width > 0.);
                    assert!(left.cross(side).length() < 1e-5);
                    assert!((left + right).length() < 1e-5);
                    for (planted, idle) in end.into_iter().zip(later) {
                        assert!(planted.distance(idle) < 1e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn back_stance_plants_both_feet_and_preserves_clip_and_reach() {
        let rig = articulated();
        let mut s = Companion::default();
        let mut base = Value::Null;
        let front = rig.evaluate(None, &s, None, None, Some(&mut base));
        s.turn_to(crate::Pose::Back);
        // Compare identical floor marks; step-width variation is tested separately.
        s.turn_style = crate::TurnStyle::default();
        s.advance(Companion::TURN_MS);
        let mut back = Value::Null;
        let idle = rig.evaluate(None, &s, None, None, Some(&mut back));
        let p = |v: &Value, n: &str| {
            Vec3::from_array(serde_json::from_value(v["bones"][n]["position"].clone()).unwrap())
        };
        assert!(p(&back, "hips").z < p(&base, "hips").z - 0.015);
        for n in ["leftFoot", "rightFoot"] {
            assert!(p(&base, n).distance(p(&back, n)) < 0.0001);
            let q = |v: &Value| {
                Quat::from_array(serde_json::from_value(v["bones"][n]["rotation"].clone()).unwrap())
            };
            assert!(q(&base).dot(q(&back)).abs() > 0.99999);
        }
        for t in [
            Target::LeftFoot,
            Target::RightFoot,
            Target::LeftHand,
            Target::RightHand,
        ] {
            let goal = idle.anchor(t).unwrap() + Vec3::new(0.015, 0.07, 0.055);
            let held = rig.frame(None, &s, Some((t, goal)));
            assert!(held.anchor(t).unwrap().distance(goal) < 0.002);
        }
        s.press(Target::Backside).unwrap();
        s.release().unwrap();
        s.advance(100);
        let mut emotion = Value::Null;
        let _ = rig.evaluate(None, &s, None, None, Some(&mut emotion));
        assert_ne!(back["morph_weights"], emotion["morph_weights"]);
        assert_ne!(back["gaze"], emotion["gaze"]);
        s.advance(550);
        let mut settled = Value::Null;
        let restored = rig.evaluate(None, &s, None, None, Some(&mut settled));
        assert_eq!(back, settled);
        assert_eq!(idle.faces[0].vertices, restored.faces[0].vertices);
        let sample = super::super::dance::Sample::default();
        let back_authored = rig.frame_motion(None, &s, None, Some(&sample));
        s.turn_to(crate::Pose::Front);
        s.advance(Companion::TURN_MS);
        let front_authored = rig.frame_motion(None, &s, None, Some(&sample));
        assert_eq!(
            back_authored.faces[0].vertices,
            front_authored.faces[0].vertices
        );
        assert_eq!(rig.frame(None, &s, None).anchors, front.anchors);
    }
    #[test]
    fn articulation_preserves_preset_weights_and_falls_back_to_the_jaw_bone() {
        for version in [0, 1, 2] {
            let (mut doc, data) = fixture();
            if version < 2 {
                doc["meshes"][0]["primitives"][0]["targets"] =
                    json!([{"POSITION":0},{"POSITION":0}]);
                doc["meshes"][0]["weights"] = json!([0.0, 0.12]);
                doc["meshes"][0]["extras"] = json!({"targetNames":["aa","blink"]});
                if version == 1 {
                    doc["extensions"]["VRMC_vrm"]["expressions"] = json!({"preset":{"aa":{"morphTargetBinds":[{"node":0,"index":0,"weight":0.5}]}}});
                } else {
                    doc["extensionsUsed"] = json!(["VRM"]);
                    doc["extensionsRequired"] = json!(["VRM"]);
                    doc["extensions"] = json!({"VRM":{"blendShapeMaster":{"blendShapeGroups":[{"presetName":"a","binds":[{"mesh":0,"index":0,"weight":50}]}]}}});
                }
            } else {
                doc["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"]["jaw"] = json!({"node":2});
            }
            let mut r = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
            let state = Companion::default();
            let rest = r.frame(None, &state, None);
            r.speech = super::super::SpeechPose {
                vowels: [0.8, 0., 0., 0., 0.],
                ..Default::default()
            };
            let mut metrics = Value::Null;
            let talk = r.evaluate(None, &state, None, None, Some(&mut metrics));
            assert!(
                rest.faces
                    .iter()
                    .zip(&talk.faces)
                    .any(|(a, b)| a.vertices != b.vertices),
                "{version}"
            );
            if version < 2 {
                let weights = &metrics["morph_weights"]["0"];
                assert!((weights[0].as_f64().unwrap() - 0.4).abs() < 1e-6);
                assert!((weights[1].as_f64().unwrap() - 0.12).abs() < 1e-6);
            }
            let external = super::super::dance::Sample::default();
            let authored = r.frame_motion(None, &state, None, Some(&external));
            assert_eq!(rest.faces[0].vertices, authored.faces[0].vertices);
            r.speech = Default::default();
            assert_eq!(
                rest.faces[0].vertices,
                r.frame(None, &state, None).faces[0].vertices
            );
        }
    }
    #[test]
    fn canonical_dance_rotation_retargets_different_parent_and_joint_bind_axes() {
        let (mut doc, data) = fixture();
        let delta = Quat::from_rotation_x(0.7);
        let mut sample = super::super::dance::Sample::default();
        sample.rotations.insert("leftUpperArm".into(), delta);
        for (parent, bind) in [
            (Quat::IDENTITY, Quat::IDENTITY),
            (Quat::from_rotation_z(0.73), Quat::from_rotation_y(-0.41)),
        ] {
            doc["nodes"] = json!([{"mesh":0,"skin":0},{"children":[2],"rotation":parent.to_array()},{"children":[3],"translation":[0.1,0.2,0.0],"rotation":bind.to_array()},{"translation":[0.02,-0.35,0.12]}]);
            doc["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"] =
                json!({"hips":{"node":1},"leftUpperArm":{"node":2},"leftHand":{"node":3}});
            let mut rig = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
            let state = Companion::default();
            let neutral = rig.frame(None, &state, None);
            let source = neutral.anchor(Target::LeftHand).unwrap();
            let pivot = (rig.world(&rig.rest)[2].w_axis.truncate() - rig.center) * rig.scale;
            let animated = rig.frame_motion(None, &state, None, Some(&sample));
            let actual = animated.anchor(Target::LeftHand).unwrap();
            assert!(actual.distance(pivot + delta * (source - pivot)) < 1e-5);
            assert!((actual.distance(pivot) - source.distance(pivot)).abs() < 1e-5);
            assert!(actual.distance(source) > 0.08);
            let wire=json!({"type":"pose","time_ms":10,"rotations":{"leftUpperArm":delta.to_array()}});
            rig.live_pose=Some(Arc::new(crate::openani::Pose::decode(&serde_json::to_vec(&wire).unwrap(),10).unwrap()));
            let live=rig.frame(None,&state,None);
            assert!(live.anchor(Target::LeftHand).unwrap().distance(actual)<1e-5);
            assert_eq!(live.faces[0].vertices,animated.faces[0].vertices);
            assert_eq!(rig.frame_motion(None,&state,None,Some(&sample)).faces[0].vertices,animated.faces[0].vertices);
            rig.live_pose=None;
            assert_eq!(rig.frame(None,&state,None).faces[0].vertices,neutral.faces[0].vertices);
        }
    }

    #[test]
    fn openani_protects_held_chain_and_support_foot_while_free_arm_moves(){
        let mut rig=articulated();
        let state=Companion::default();
        let idle=rig.frame(None,&state,None);
        let delta=Quat::from_rotation_y(0.48).to_array();
        let wire=json!({"type":"pose","time_ms":0,"rotations":{"hips":delta,"chest":delta,"leftUpperArm":delta,"rightUpperArm":delta,"leftUpperLeg":delta,"rightUpperLeg":delta}});
        let pose=Arc::new(crate::openani::Pose::decode(&serde_json::to_vec(&wire).unwrap(),0).unwrap());
        for held in [Target::LeftHand,Target::LeftFoot]{
            let target=idle.anchor(held).unwrap()+Vec3::new(0.02,0.06,0.02);
            let reach=Some((held,target));
            rig.live_pose=None;
            let ordinary=rig.frame(None,&state,reach);
            rig.live_pose=Some(pose.clone());
            let streamed=rig.frame(None,&state,reach);
            assert!(streamed.anchor(held).unwrap().distance(target)<0.015);
            assert!(streamed.anchor(Target::RightHand).unwrap().distance(ordinary.anchor(Target::RightHand).unwrap())>0.02);
            if held==Target::LeftFoot{
                assert!(streamed.anchor(Target::RightFoot).unwrap().distance(ordinary.anchor(Target::RightFoot).unwrap())<1e-6);
            }
        }
    }

    #[test]
    fn welcome_turn_pivots_on_the_right_toe_while_the_left_foot_is_free() {
        let rig = articulated();
        let support = rig.bones["rightToes"];
        let free = rig.bones["leftFoot"];
        let floor_mark = rig.world(&rig.rest)[support].w_axis.truncate();
        let sample = |t| {
            let mut local = rig.rest.clone();
            let mut world = rig.world(&local);
            rig.apply_intro(&mut local, &mut world, &mut Default::default(), t, 1.);
            world
        };
        for t in [0.72, 1.31, 1.73] {
            let pose = sample(t);
            assert!(pose[support].w_axis.truncate().distance(floor_mark) < 1e-4);
            // The same phase of the 2.5-second idle loop after the entrance.
            assert!(pose[free].w_axis.y > sample(t + 2.5)[free].w_axis.y + 0.01);
        }
    }

    #[test]
    fn back_turn_limits_live_spine_tilt_and_keeps_gaze_and_foot_contacts() {
        let mut rig = articulated();
        let mut state = Companion::default();
        state.turn_to(crate::Pose::Back);
        state.advance(Companion::TURN_MS / 2);
        let mut before = json!({});
        let base = rig.evaluate(None, &state, None, None, Some(&mut before));
        let roll = Quat::from_rotation_z(0.7).to_array();
        let yaw = Quat::from_rotation_y(0.9).to_array();
        let wire = json!({"type":"pose", "time_ms":0, "rotations":{
            "spine":roll, "chest":yaw, "head":yaw, "leftUpperLeg":roll, "rightFoot":roll
        }});
        rig.live_pose = Some(Arc::new(crate::openani::Pose::decode(&serde_json::to_vec(&wire).unwrap(), 0).unwrap()));
        let mut after = json!({});
        let live = rig.evaluate(None, &state, None, None, Some(&mut after));
        for foot in [Target::LeftFoot, Target::RightFoot] {
            assert!(live.anchor(foot).unwrap().distance(base.anchor(foot).unwrap()) < 1e-5);
        }
        let rotation = |frame: &serde_json::Value, bone: &str, key: &str| {
            Quat::from_array(serde_json::from_value(frame["bones"][bone][key].clone()).unwrap())
        };
        let change = |bone, key| rotation(&before, bone, key).angle_between(rotation(&after, bone, key));
        assert!((1.9..2.1).contains(&change("spine", "local_rotation").to_degrees()));
        assert!(change("chest", "local_rotation") < 0.001);
        assert!(change("head", "rotation") < 0.001);
    }

    #[test]
    fn live_release_starts_from_the_displayed_pose() {
        let mut rig = articulated();
        let wire = json!({"type":"pose","time_ms":0,"rotations":{
            "leftUpperArm":Quat::from_rotation_z(-0.8).to_array(),
            "rightUpperArm":Quat::from_rotation_z(0.8).to_array()
        }});
        rig.live_pose = Some(Arc::new(crate::openani::Pose::decode(&serde_json::to_vec(&wire).unwrap(), 0).unwrap()));
        let mut state = Companion::default();
        let mut grab = grab::Grab::default();
        let rotation = Quat::from_rotation_x(0.14) * Quat::from_rotation_y(0.08);
        let mut show = |s: &Companion, reach| {
            grab.set(grab::Input { rotation, pixels: rig.pixels(270.), now_ms: s.now() });
            rig.evaluate_inner(None, s, reach, None, None, true, None, None, Some(&mut grab))
        };
        for held in [Target::LeftHand, Target::LeftFoot] {
            let rest = show(&state, None);
            let start = rest.anchor(held).unwrap();
            state.press(held).unwrap();
            let goal = start + rotation.inverse() * Vec3::new(0.07, 0.20, 0.);
            for i in 0..=24 {
                state.advance(16);
                let point = start.lerp(goal, (i as f32 / 12.).min(1.));
                show(&state, Some((held, point)));
            }
            let last = show(&state, Some((held, goal)));
            let error = (rotation * (last.anchor(held).unwrap() - goal)).truncate().length();
            assert!(error < 0.025, "{held:?} screen error {error}");
            assert!(rest.anchor(Target::RightFoot).unwrap().distance(last.anchor(Target::RightFoot).unwrap()) < 0.002);
            state.release().unwrap();
            state.advance(16);
            let release = show(&state, None);
            let from = last.anchor(held).unwrap();
            let to = release.anchor(held).unwrap();
            assert!(to.distance(from) < 1e-5, "{held:?} release jumped: {from:?} -> {to:?}");
            let support = Target::RightFoot;
            assert!(release.anchor(support).unwrap().distance(last.anchor(support).unwrap()) < 1e-5);
            state.advance(160);
            let easing = show(&state, None).anchor(held).unwrap();
            assert!(easing.distance(from) > 0.01);
            assert!(easing.distance(start) < from.distance(start));
            state.press(Target::Head).unwrap();
            state.advance(16);
            show(&state, Some((Target::Head, rest.anchor(Target::Head).unwrap())));
            state.release().unwrap();
            state.advance(250);
            show(&state, None);
            state.advance(750);
        }
    }


    fn foot_frame(rig: &Rig, state: &Companion, grab: &mut grab::Grab, reach: Option<(Target, Vec3)>) -> Model {
        grab.set(grab::Input { rotation: Quat::IDENTITY, pixels: rig.pixels(270.), now_ms: state.now() });
        rig.evaluate_inner(None, state, reach, None, None, true, None, None, Some(grab))
    }

    fn lifted_foot(held: Target) -> (Rig, Companion, grab::Grab, Model, Model) {
        let rig = articulated();
        let mut state = Companion::default();
        let mut grab = grab::Grab::default();
        let rest = foot_frame(&rig, &state, &mut grab, None);
        let start = rest.anchor(held).unwrap();
        let side = if held == Target::LeftFoot { 1. } else { -1. };
        let goal = start + Vec3::new(side * 0.22, 0.28, 0.);
        state.press(held).unwrap();
        for i in 0..24 {
            state.advance(16);
            let point = start.lerp(goal, (i as f32 / 12.).min(1.));
            foot_frame(&rig, &state, &mut grab, Some((held, point)));
        }
        state.advance(16);
        let last = foot_frame(&rig, &state, &mut grab, Some((held, goal)));
        assert!(last.anchor(held).unwrap().y > start.y + 0.15);
        (rig, state, grab, rest, last)
    }

    fn assert_support_stays_planted_on_release(held: Target, support: Target) {
        let (rig, mut state, mut grab, rest, last) = lifted_foot(held);
        let start = rest.anchor(held).unwrap();
        let raised = last.anchor(held).unwrap();
        let planted = last.anchor(support).unwrap();
        assert!(planted.distance(rest.anchor(support).unwrap()) < 0.002);

        state.release().unwrap();
        for tick in 0..=20 {
            state.advance(16);
            let frame = foot_frame(&rig, &state, &mut grab, None);
            let ankle = frame.anchor(held).unwrap();
            let support_error = frame.anchor(support).unwrap().distance(planted);
            if tick == 0 {
                assert!(ankle.distance(raised) < 1e-5, "{held:?} jumped on release");
                assert!(support_error < 1e-5, "{support:?} jumped on release");
            } else if tick == 10 {
                assert!(ankle.distance(raised) > 0.01 && ankle.distance(start) < raised.distance(start));
            } else if tick == 20 {
                assert!(ankle.distance(start) < 1e-5, "{held:?} did not return to idle");
            }
            assert!(support_error < 0.002, "{support:?} drifted {support_error} after {} ms", tick * 16);
        }
    }

    #[test]
    fn foot_release_keeps_right_support_planted() {
        assert_support_stays_planted_on_release(Target::LeftFoot, Target::RightFoot);
    }

    #[test]
    fn foot_release_keeps_left_support_planted() {
        assert_support_stays_planted_on_release(Target::RightFoot, Target::LeftFoot);
    }

    #[test]
    fn foot_release_follows_the_current_unheld_step_and_live_pose() {
        let held = Target::RightFoot;
        let support = Target::LeftFoot;
        let (mut rig, mut state, mut grab, _, last) = lifted_foot(held);
        let planted = last.anchor(support).unwrap();
        let live_pose = |time_ms, angle| {
            let wire = json!({"type":"pose","time_ms":time_ms,"rotations":{
                "rightUpperArm":Quat::from_rotation_z(angle).to_array(),
            }});
            Arc::new(crate::openani::Pose::decode(&serde_json::to_vec(&wire).unwrap(), time_ms).unwrap())
        };
        rig.live_pose = Some(live_pose(state.now(), 0.));
        state.release().unwrap();
        state.act(crate::Action::StepBack(true)).unwrap();
        for tick in 0..=24 {
            state.advance(16);
            let raw = rig.evaluate_inner(None, &state, None, None, None, true, None, None, None);
            let shown = foot_frame(&rig, &state, &mut grab, None);
            let moving = raw.anchor(support).unwrap();
            // Same easing as the local pose, but interpolated in world space at the ankle.
            let t = (tick as f32 / 20.).min(1.);
            let weight = t * t * t * (t * (t * 6. - 15.) + 10.);
            let expected = planted.lerp(moving, weight);
            let error = shown.anchor(support).unwrap().distance(expected);
            assert!(error < 0.002, "support missed moving target by {error} at tick {tick}");
            if tick == 10 {
                // A new sample at the same blend age must move the upper body immediately.
                let before = shown.anchor(Target::RightHand).unwrap();
                rig.live_pose = Some(live_pose(state.now(), 0.8));
                let after = foot_frame(&rig, &state, &mut grab, None).anchor(Target::RightHand).unwrap();
                assert!(after.distance(before) > 0.05, "release froze the live pose");
            }
            if tick == 16 {
                assert!(expected.distance(planted) > 0.015, "step did not move the blend target");
            }
            if tick >= 20 {
                for target in [held, support, Target::RightHand] {
                    assert!(shown.anchor(target).unwrap().distance(raw.anchor(target).unwrap()) < 1e-5);
                }
            }
        }
    }

    #[test]
    fn foot_release_can_be_interrupted_by_grabbing_the_other_foot() {
        let (rig, mut state, mut grab, _, _) = lifted_foot(Target::LeftFoot);
        state.release().unwrap();
        state.advance(16);
        foot_frame(&rig, &state, &mut grab, None);
        state.advance(64);
        let before = foot_frame(&rig, &state, &mut grab, None);
        let held = Target::RightFoot;
        let support = Target::LeftFoot;
        let start = before.anchor(held).unwrap();
        state.press(held).unwrap();
        state.advance(16);
        let began = foot_frame(&rig, &state, &mut grab, Some((held, start)));
        let plant = before.anchor(support).unwrap();
        assert!(began.anchor(held).unwrap().distance(start) < 1e-5);
        assert!(began.anchor(support).unwrap().distance(plant) < 1e-5);
        for i in 1..=24 {
            state.advance(16);
            let point = start + Vec3::Y * (0.18 * (i as f32 / 12.).min(1.));
            let frame = foot_frame(&rig, &state, &mut grab, Some((held, point)));
            if i == 24 {
                assert!(frame.anchor(held).unwrap().y > start.y + 0.1, "old support pin held the new dragged foot");
                assert!(frame.anchor(support).unwrap().distance(plant) < 0.002, "new support was not planted");
            }
        }
        state.release().unwrap();
        state.advance(16);
        foot_frame(&rig, &state, &mut grab, None);
        state.advance(320);
        let settled = foot_frame(&rig, &state, &mut grab, None);
        let raw = rig.evaluate_inner(None, &state, None, None, None, true, None, None, None);
        for target in [held, support] {
            assert!(settled.anchor(target).unwrap().distance(raw.anchor(target).unwrap()) < 1e-5);
        }
    }

    #[test]
    fn foot_grab_resumes_after_external_dance_without_another_press() {
        for held in [Target::LeftFoot, Target::RightFoot] {
            let (rig, mut state, mut grab, _, last) = lifted_foot(held);
            let point = last.anchor(held).unwrap();
            let sample = super::super::dance::Sample::default();
            for _ in 0..32 {
                state.advance(16);
                grab.set(grab::Input {
                    rotation: Quat::IDENTITY,
                    pixels: rig.pixels(270.),
                    now_ms: state.now(),
                });
                // The caller still has a pointer, but external motion owns the pose.
                rig.evaluate_inner(None, &state, Some((held, point)), Some(&sample), None, true, None, None, Some(&mut grab));
            }
            state.advance(16);
            let resumed = foot_frame(&rig, &state, &mut grab, Some((held, point)));
            let mut shown = resumed.anchor(held).unwrap();
            for tick in 1..=32 {
                state.advance(16);
                let raised = point + Vec3::Y * (0.25 * (tick as f32 / 16.).min(1.));
                shown = foot_frame(&rig, &state, &mut grab, Some((held, raised))).anchor(held).unwrap();
            }
            assert!(shown.y > resumed.anchor(held).unwrap().y + 0.1, "{held:?} did not resume tracking: {shown:?}");
        }
    }

    #[test]
    fn animated_glb_and_embedded_gltf_skin_interpolation_and_rest_pose() {
        let (mut doc, data) = fixture();
        let glb = glb(&doc, &data);
        doc["buffers"][0]["uri"] = format!(
            "data:application/octet-stream;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&data)
        )
        .into();
        for bytes in [glb, serde_json::to_vec(&doc).unwrap()] {
            let rig = Rig::decode(&bytes, Path::new(".")).unwrap();
            assert_eq!(rig.clips[0].name, "Сдвиг");
            let state = Companion::default();
            let rest = &rig.frame(None, &state, None).faces[0];
            let moved = &rig.frame(Some((0, 0.5)), &state, None).faces[0];
            assert_eq!(moved.target, Some(Target::LeftHand));
            assert!((moved.vertices[0].x - rest.vertices[0].x - 0.5).abs() < 0.0001);
            assert!((moved.vertices[1].x - rest.vertices[1].x - 1.).abs() < 0.0001);
            assert_eq!(
                rig.frame(None, &state, None).faces[0].vertices,
                rest.vertices
            );
        }
        doc["buffers"][0]["uri"] = "../outside.bin".into();
        assert!(Rig::decode(&serde_json::to_vec(&doc).unwrap(), Path::new(".")).is_err());
    }

    #[test]
    fn textured_morph_clip_uses_uvs_and_restores_node_weights() {
        use image::ImageEncoder;
        let (mut doc, mut data) = fixture();
        let mut add = |floats: &[f32], kind: &str, count: usize| {
            let view = doc["bufferViews"].as_array().unwrap().len();
            doc["bufferViews"]
                .as_array_mut()
                .unwrap()
                .push(json!({"buffer":0,"byteOffset":data.len(),"byteLength":floats.len()*4}));
            data.extend(floats.iter().flat_map(|f| f.to_le_bytes()));
            let acc = doc["accessors"].as_array().unwrap().len();
            doc["accessors"]
                .as_array_mut()
                .unwrap()
                .push(json!({"bufferView":view,"componentType":5126,"type":kind,"count":count}));
            acc
        };
        let uv = add(&[0., 0., 1., 0., 0., 1.], "VEC2", 3);
        let target = add(&[0., 0., 0., 0., 0., 0., 0., -0.4, 0.], "VEC3", 3);
        let values = add(&[0., 1.], "SCALAR", 2);
        doc["accessors"][target]["min"] = json!([0, -0.4, 0]);
        doc["accessors"][target]["max"] = json!([0, 0, 0]);
        doc["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = uv.into();
        doc["meshes"][0]["primitives"][0]["targets"] = json!([{"POSITION":target}]);
        doc["meshes"][0]["primitives"][0]["material"] = 0.into();
        doc["nodes"][0]["weights"] = json!([0.25]);
        doc["animations"][0]["samplers"]
            .as_array_mut()
            .unwrap()
            .push(json!({"input":3,"output":values}));
        doc["animations"][0]["channels"]
            .as_array_mut()
            .unwrap()
            .push(json!({"sampler":1,"target":{"node":0,"path":"weights"}}));
        let mut png = vec![];
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(
                &[255, 0, 0, 255, 0, 255, 0, 255],
                2,
                1,
                image::ExtendedColorType::Rgba8,
            )
            .unwrap();
        let view = doc["bufferViews"].as_array().unwrap().len();
        doc["bufferViews"]
            .as_array_mut()
            .unwrap()
            .push(json!({"buffer":0,"byteOffset":data.len(),"byteLength":png.len()}));
        data.extend(png);
        while data.len() % 4 != 0 {
            data.push(0);
        }
        doc["buffers"][0]["byteLength"] = data.len().into();
        doc["images"] = json!([{"bufferView":view,"mimeType":"image/png"}]);
        doc["textures"] = json!([{"source":0}]);
        doc["materials"] = json!([{"pbrMetallicRoughness":{"baseColorTexture":{"index":0}}}]);
        let rig = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
        let pixels = rig.textures[0].pixels.as_ref().unwrap();
        assert_eq!(pixels.size, [2, 1]);
        assert_eq!(pixels.pixels, [Color32::RED, Color32::GREEN]);
        let state = Companion::default();
        let rest = rig.frame(None, &state, None);
        let animated = rig.frame(Some((0, 0.5)), &state, None);
        assert_eq!(
            animated.surfaces[0].unwrap().uv,
            [egui::pos2(0., 0.), egui::pos2(1., 0.), egui::pos2(0., 1.)]
        );
        assert!(
            (rest.faces[0].vertices[2].y - animated.faces[0].vertices[2].y - 0.2).abs() < 0.0001
        );
        assert_eq!(
            rest.faces[0].vertices,
            rig.frame(None, &state, None).faces[0].vertices
        );
    }

    #[test]
    fn mapped_vrm_hands_and_feet_follow_goals_and_deform_vertices() {
        let (mut doc, data) = fixture();
        let mut nodes = vec![json!({"mesh":0,"skin":0}), json!({"children":[2,5,8,11]})];
        let mut bones = serde_json::Map::new();
        bones.insert("hips".into(), json!({"node":1}));
        for (side, sign, foot) in [
            ("left", 1., false),
            ("right", -1., false),
            ("left", 1., true),
            ("right", -1., true),
        ] {
            let i = nodes.len();
            let (names, offsets) = if foot {
                (
                    ["UpperLeg", "LowerLeg", "Foot"],
                    [
                        [sign * 0.12, -0.1, 0.],
                        [0., -0.31, 0.065],
                        [0., -0.30, -0.07],
                    ],
                )
            } else {
                (
                    ["UpperArm", "LowerArm", "Hand"],
                    [
                        [sign * 0.2, 0.32, 0.],
                        [sign * 0.07, -0.22, -0.075],
                        [sign * 0.05, -0.21, 0.13],
                    ],
                )
            };
            for j in 0..3 {
                let mut node = json!({"translation":offsets[j]});
                if j < 2 {
                    node["children"] = json!([i + j + 1]);
                }
                nodes.push(node);
                bones.insert(format!("{side}{}", names[j]), json!({"node":i+j}));
            }
        }
        doc["nodes"] = nodes.into();
        doc["skins"][0]["joints"] = json!([4, 7]);
        doc["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"] = bones.into();
        let rig = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
        let s = Companion::default();
        let rest = rig.frame(None, &s, None);
        for (part, sign, foot) in [
            (Target::LeftHand, 1., false),
            (Target::RightHand, -1., false),
            (Target::LeftFoot, 1., true),
            (Target::RightFoot, -1., true),
        ] {
            let start = rest.anchor(part).unwrap();
            let goal = start + Vec3::new(sign * 0.13, 0.12, 0.);
            let pose = rig.frame(None, &s, Some((part, goal)));
            assert!(
                pose.anchor(part).unwrap().distance(goal) < 0.001,
                "{part:?}"
            );
            if !foot {
                assert_ne!(pose.faces[0].vertices, rest.faces[0].vertices);
            } else {
                let support = if sign > 0. {
                    Target::RightFoot
                } else {
                    Target::LeftFoot
                };
                assert!(
                    pose.anchor(support)
                        .unwrap()
                        .distance(rest.anchor(support).unwrap())
                        < 0.001
                );
            }
        }
        doc["extras"] = json!({"openanimates":{"restingPose":"standing"}});
        let standing = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
        let idle = standing.frame(None, &s, None);
        for t in [Target::LeftHand, Target::RightHand] {
            let before = rest.anchor(t).unwrap();
            let after = idle.anchor(t).unwrap();
            assert!(after.distance(before) > 0.01);
            assert!(
                standing
                    .frame(Some((0, 0.)), &s, None)
                    .anchor(t)
                    .unwrap()
                    .distance(rig.frame(Some((0, 0.)), &s, None).anchor(t).unwrap())
                    < 1e-5
            );
            let goal = after + Vec3::new(0.02, 0.07, 0.);
            assert!(
                standing
                    .frame(None, &s, Some((t, goal)))
                    .anchor(t)
                    .unwrap()
                    .distance(goal)
                    < 0.001
            );
        }
    }

    #[test]
    fn repeated_submesh_accessors_share_geometry_and_morph_arrays() {
        let (mut doc, data) = fixture();
        let mut primitive = doc["meshes"][0]["primitives"][0].clone();
        primitive["targets"] = json!([{"POSITION":0}]);
        doc["meshes"][0]["primitives"] = vec![primitive; 9].into();
        let rig = Rig::decode(&glb(&doc, &data), Path::new(".")).unwrap();
        assert_eq!(rig.unique_positions, 3);
        assert_eq!(rig.unique_morph_positions, 3);
        for p in &rig.parts[1..] {
            assert!(Arc::ptr_eq(&p.positions, &rig.parts[0].positions));
            assert_eq!(p.vertex_group, rig.parts[0].vertex_group);
            assert!(Arc::ptr_eq(&p.morphs[0], &rig.parts[0].morphs[0]));
        }
        let report = rig
            .report(
                Path::new("synthetic.glb"),
                None,
                0,
                None,
                &Companion::default(),
            )
            .unwrap();
        assert_eq!(report["triangles"], 9);
        assert_eq!(report["unique_morph_positions"], 3);
    }

    #[test]
    fn authors_can_map_plain_glb_nodes_without_vrm_metadata() {
        let (mut doc, data) = fixture();
        doc["extras"] = json!({"openanimates":{"humanoid":{"rightHand":2}}});
        let report = |doc: &serde_json::Value| {
            Rig::decode(&glb(doc, &data), Path::new("."))?.report(
                Path::new("custom.glb"),
                None,
                0,
                None,
                &Companion::default(),
            )
        };
        assert!(report(&doc).unwrap()["humanoid"].get("rightHand").is_none());
        for key in ["extensions", "extensionsUsed", "extensionsRequired"] {
            doc.as_object_mut().unwrap().remove(key);
        }
        let out = report(&doc).unwrap();
        assert!(out["vrm_version"].is_null());
        assert_eq!(out["humanoid"]["rightHand"], 2);
        assert!(out["anchors"]["RightHand"].is_array());
        for bad in [json!(-1), json!(99), json!("2")] {
            doc["extras"]["openanimates"]["humanoid"]["rightHand"] = bad;
            assert!(report(&doc).unwrap_err().contains("rightHand"));
        }
    }

    #[test]
    fn dance_entry_and_exit_blend_smoothly_from_current_pose() {
        let rig = articulated();
        let mut state = Companion::default();
        let mut grab = grab::Grab::default();
        let rest = rig.evaluate_inner(None, &state, None, None, None, true, None, None, Some(&mut grab));
        let rest_hand = rest.anchor(Target::LeftHand).unwrap();

        let mut sample = crate::ui::dance::Sample::default();
        sample.rotations.insert("leftUpperArm".into(), Quat::from_rotation_z(1.1));

        // Frame 0 of dance starts smoothly from the current idle pose (no snap into dance).
        state.advance(16);
        let enter_0 = rig.evaluate_inner(None, &state, None, Some(&sample), None, true, None, None, Some(&mut grab));
        assert!(enter_0.anchor(Target::LeftHand).unwrap().distance(rest_hand) < 1e-4);

        // Midway through dance entry (210ms / 420ms) it is smoothly between rest and full dance.
        state.advance(210);
        let enter_mid = rig.evaluate_inner(None, &state, None, Some(&sample), None, true, None, None, Some(&mut grab));
        let enter_mid_hand = enter_mid.anchor(Target::LeftHand).unwrap();
        assert!(enter_mid_hand.distance(rest_hand) > 0.03);

        // After 420ms transition completes, it reaches the full dance pose.
        state.advance(250);
        let danced = rig.evaluate_inner(None, &state, None, Some(&sample), None, true, None, None, Some(&mut grab));
        let dance_hand = danced.anchor(Target::LeftHand).unwrap();
        assert!(dance_hand.distance(rest_hand) > 0.15);
        assert!(enter_mid_hand.distance(dance_hand) > 0.03);

        // Immediately after dance ends, transition starts from the last dance pose instead of teleporting.
        state.advance(16);
        let after_0 = rig.evaluate_inner(None, &state, None, None, None, true, None, None, Some(&mut grab));
        assert!(after_0.anchor(Target::LeftHand).unwrap().distance(dance_hand) < 1e-4);

        // Midway through the 420ms exit transition it should be strictly between dance and rest.
        state.advance(210);
        let mid = rig.evaluate_inner(None, &state, None, None, None, true, None, None, Some(&mut grab));
        let mid_hand = mid.anchor(Target::LeftHand).unwrap();
        assert!(mid_hand.distance(dance_hand) > 0.03 && mid_hand.distance(rest_hand) > 0.03);

        // After transition completes, it reaches rest.
        state.advance(250);
        let settled = rig.evaluate_inner(None, &state, None, None, None, true, None, None, Some(&mut grab));
        assert!(settled.anchor(Target::LeftHand).unwrap().distance(rest_hand) < 1e-4);
    }

    #[test]
    fn cross_body_hand_drag_clears_chest_and_keeps_shoulder_untwisted() {
        let rig = articulated();
        let mut state = Companion::default();
        let mut grab = grab::Grab::default();
        let rotation = Quat::IDENTITY;
        let mut show = |s: &Companion, reach| {
            grab.set(grab::Input { rotation, pixels: rig.pixels(270.), now_ms: s.now() });
            rig.evaluate_inner(None, s, reach, None, None, true, None, None, Some(&mut grab))
        };
        let rest = show(&state, None);
        let start = rest.anchor(Target::LeftHand).unwrap();
        let right_hand = rest.anchor(Target::RightHand).unwrap();
        state.press(Target::LeftHand).unwrap();
        // Drag the left hand far across the chest and up past the opposite shoulder (the screenshot case).
        let goal = Vec3::new(right_hand.x - 0.55, start.y + 0.65, start.z);
        let mut last = rest;
        for i in 0..=45 {
            state.advance(16);
            let point = start.lerp(goal, (i as f32 / 20.).min(1.));
            last = show(&state, Some((Target::LeftHand, point)));
        }
        let posed_hand = last.anchor(Target::LeftHand).unwrap();
        // The hand must stay well in front of the torso/neck plane instead of cutting through at Z ~ 0.
        assert!(
            posed_hand.z > start.z + 0.08,
            "cross-body drag flattened into torso plane: start={start:?} posed={posed_hand:?}"
        );
        // The hand must not dislocate all the way to the extreme far-right goal.
        assert!(
            posed_hand.x > goal.x + 0.15,
            "cross-body drag over-extended past anatomical shoulder limit: goal={goal:?} posed={posed_hand:?}"
        );
    }

    #[test]
    #[ignore]
    fn universal_vrm_full_audit() {
        let assets = std::env::var_os("OPENANIMATES_LOCAL_ASSETS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../openanimates-local-assets"));
        let models = [
            assets.join("ani-runtime-light/ani-03.glb"),
            assets.join("characters/Mita.vrm"),
            assets.join("characters/Miyabi.vrm"),
        ];
        for p in &models {
            let path = p.to_string_lossy();
            if !p.is_file() {
                continue;
            }
            let rig = Rig::open_for_window(p, true).unwrap();
            let is_vrm = rig.version.is_some();
            let hair_parts = rig.parts.iter().filter(|part| part.tags.role == Role::Hair).count();
            let drape_chains = rig.chains.iter().filter(|c| c.drape).count();
            println!(
                "\n=== AUDIT {} (vrm={:?}, standing={}, hair_parts={}, skirts={}, chains={}, drape_chains={}, bodies={}, eye_limits_deg={:?}) ===",
                p.file_name().unwrap().to_string_lossy(),
                rig.version,
                rig.standing,
                hair_parts,
                rig.skirts.len(),
                rig.chains.len(),
                drape_chains,
                rig.bodies.len(),
                rig.eye_limits.map(f32::to_degrees),
            );
            assert!(hair_parts >= 1, "{path}: expected >= 1 Role::Hair primitive");
            if is_vrm {
                assert!(rig.has_skirt(), "{path}: expected skirt cloth");
                assert!(rig.eye_limits[0] <= 12.0_f32.to_radians(), "{path}: eye yaw limit too wide");
                assert!(rig.stream_bones().iter().any(|b| b == "leftThumbIntermediate" || b == "leftThumbMetacarpal"));
            }

            // 1. Idle 90 frames: check sleeves, hair, skirts settle cleanly with zero NaN & no forward belly popout
            let mut state = Companion::default();
            state.runtime_hem = rig.has_skirt();
            let mut nylon = super::super::nylon::Simulator::default();
            let mut sim = super::super::skirt::Simulation::default();
            let mut grab = grab::Grab::default();
            let mut last_metrics = serde_json::Value::Null;
            for _ in 0..90 {
                state.advance(16);
                grab.set(grab::Input { rotation: Quat::IDENTITY, pixels: rig.pixels(270.), now_ms: state.now() });
                let m = rig.evaluate_inner(None, &state, None, None, Some(&mut last_metrics), false, Some(&mut nylon), Some(&mut sim), Some(&mut grab));
                assert!(m.faces.iter().flat_map(|f| f.vertices).all(|v| v.is_finite()), "{path}: non-finite vertex in idle");
            }
            let rest_right_hand = rig.frame_interactive(None, &state, None, None, &mut nylon, &mut sim, &mut grab, false).anchor(Target::RightHand).unwrap();
            let head_pos = rig.frame_interactive(None, &state, None, None, &mut nylon, &mut sim, &mut grab, false).anchor(Target::Head).unwrap();

            // 2. Hair Spray test (t = 0.65s): verify right hand lifts AND spray can is rendered with drops
            grab.painting(Some(0.65));
            state.advance(16);
            let spray_model = rig.frame_interactive(None, &state, None, None, &mut nylon, &mut sim, &mut grab, false);
            let spray_hand = spray_model.anchor(Target::RightHand).unwrap();
            let can = spray_model.can.as_ref().expect("spray can missing");
            println!(
                "  SPRAY: can_ok=true drops={} hand_dy={:+.3} dist_to_head={:.3}",
                can.0.drops.len(),
                spray_hand.y - rest_right_hand.y,
                spray_hand.distance(head_pos),
            );
            assert!(spray_hand.y - rest_right_hand.y > 0.25, "{path}: spray hand did not lift!");
            assert!(!can.0.drops.is_empty(), "{path}: spray drops missing!");
            grab.painting(None);

            // 3. Finger Snap test (t = 0.75s): verify right hand lifts
            grab.snapping(Some((0.75, 2.23)));
            state.advance(16);
            let snap_model = rig.frame_interactive(None, &state, None, None, &mut nylon, &mut sim, &mut grab, false);
            let snap_hand = snap_model.anchor(Target::RightHand).unwrap();
            println!("  SNAP:  hand_dy={:+.3}", snap_hand.y - rest_right_hand.y);
            assert!(snap_hand.y - rest_right_hand.y > 0.15, "{path}: snap hand did not lift!");
            grab.snapping(None);

            // 4. Hem Lift test (Activity::Lift(Zone::Center))
            let mut lift_state = Companion::default();
            lift_state.runtime_hem = rig.has_skirt();
            let before_hem: Vec<(Target, Vec3)> = rig
                .frame_interactive(None, &lift_state, None, None, &mut nylon, &mut sim, &mut grab, false)
                .anchors
                .into_iter()
                .filter(|(t, _)| matches!(t, Target::Hem(_)))
                .collect();
            lift_state.lift(crate::Zone::Center).unwrap();
            let mut after_model = Model::default();
            for _ in 0..75 {
                lift_state.advance(16);
                after_model = rig.frame_interactive(None, &lift_state, None, None, &mut nylon, &mut sim, &mut grab, false);
            }
            let max_hem_dy = before_hem
                .iter()
                .filter_map(|&(t, p0)| after_model.anchor(t).map(|p1| p1.y - p0.y))
                .fold(0.0f32, f32::max);
            println!("  LIFT:  hem_anchors={} max_hem_dy={:+.3}", before_hem.len(), max_hem_dy);
            if is_vrm {
                assert!(before_hem.len() >= 6, "{path}: expected >= 6 hem anchors");
                assert!(max_hem_dy > 0.08, "{path}: skirt hem did not lift (max_hem_dy={max_hem_dy})");
            }
            if is_vrm {
                let mut idle_state = Companion::default();
                idle_state.runtime_hem = rig.has_skirt();
                let mut idle_sim = super::super::skirt::Simulation::default();
                let mut local = rig.rest.clone();
                let mut world = rig.world(&local);
                let bands = rig.garment(&idle_state);
                if rig.standing {
                    rig.stand_arms(&mut local, &mut world, &bands, None);
                }
                let posed_bodies = rig.posed_bodies(&world);
                for _ in 0..90 {
                    idle_state.advance(16);
                    idle_sim.begin(idle_state.now());
                    let mut w = world.clone();
                    for (cid, chain) in rig.chains.iter().enumerate() {
                        idle_sim.sway(cid, chain, &mut w, &posed_bodies, &rig.hit_nodes);
                    }
                }
            }

            // 5. Petting + Expressions + Speech test (check NO double blink, NO ScaryFace!)
            let mut expr_state = Companion::default();
            expr_state.affection = 1.0;
            let mut pet_metrics = serde_json::Value::Null;
            rig.evaluate_inner(None, &expr_state, None, None, Some(&mut pet_metrics), false, None, None, None);
            let mw = pet_metrics["morph_weights"].as_object().unwrap();
            let active_pet: Vec<(String, usize, f64)> = mw
                .iter()
                .flat_map(|(node, arr)| {
                    arr.as_array().into_iter().flatten().enumerate().filter_map(move |(i, v)| {
                        let val = v.as_f64().unwrap_or(0.);
                        (val > 0.01).then(|| (node.clone(), i, (val * 100.).round() / 100.))
                    })
                })
                .collect();
            println!("  PET morphs: {:?}", active_pet);
            if is_vrm {
                // Verify blinkLeft and blinkRight are NOT firing simultaneously with blink
                let has_blink_m = active_pet.iter().any(|&(_, i, _)| i == 0 || i == 1);
                assert!(has_blink_m, "{path}: expected blink active during petting");
                // Count active eye-closing morphs (on Mita: 1,2,3,4; on Miyabi: 0,1,2,3)
                let eye_morph_sum: f64 = active_pet
                    .iter()
                    .filter(|&&(_, i, _)| i <= 4)
                    .map(|&(_, _, v)| v)
                    .sum();
                println!("  PET eye_morph_sum={:.2}", eye_morph_sum);
                assert!(eye_morph_sum <= 1.25, "{path}: double-blink stacking detected! sum={eye_morph_sum}");
            }

            // Speech "oh" test: ensure Mita never fires 39.ScaryFace
            let mut rig_speech = Rig::open_for_window(p, true).unwrap();
            rig_speech.speech.vowels[4] = 1.0; // "oh"
            let mut speech_metrics = serde_json::Value::Null;
            rig_speech.evaluate_inner(None, &Companion::default(), None, None, Some(&mut speech_metrics), false, None, None, None);
            let oh_mw = speech_metrics["morph_weights"].as_object().unwrap();
            let active_oh: Vec<(String, usize, f64)> = oh_mw
                .iter()
                .flat_map(|(node, arr)| {
                    arr.as_array().into_iter().flatten().enumerate().filter_map(move |(i, v)| {
                        let val = v.as_f64().unwrap_or(0.);
                        (val > 0.01).then(|| (node.clone(), i, (val * 100.).round() / 100.))
                    })
                })
                .collect();
            println!("  OH speech morphs: {:?}", active_oh);
            if path.contains("Mita") {
                assert!(!active_oh.iter().any(|&(_, i, _)| i == 39), "Mita fired ScaryFace on 'oh'!");
                assert!(active_oh.iter().any(|&(_, i, _)| i == 31), "Mita did not bind 31.お for 'oh'!");
            }

            // 6. Foot lift test: lift left foot 0.45m forward+up and simulate 60 frames
            let mut foot_state = Companion::default();
            foot_state.runtime_hem = rig.has_skirt();
            let mut foot_sim = super::super::skirt::Simulation::default();
            let mut foot_grab = grab::Grab::default();
            foot_grab.set(grab::Input { rotation: Quat::IDENTITY, pixels: rig.pixels(270.), now_ms: 0 });
            let f0 = rig.frame_interactive(None, &foot_state, None, None, &mut nylon, &mut foot_sim, &mut foot_grab, false);
            let lfoot0 = f0.anchor(Target::LeftFoot).unwrap();
            let lfoot_goal = lfoot0 + Vec3::new(0.05, 0.50, 0.35);
            foot_state.press(Target::LeftFoot).unwrap();
            let mut lfoot_end = lfoot0;
            for step in 0..60 {
                foot_state.advance(16);
                let frac = (step as f32 / 25.).min(1.);
                let pt = lfoot0.lerp(lfoot_goal, frac);
                foot_grab.set(grab::Input { rotation: Quat::IDENTITY, pixels: rig.pixels(270.), now_ms: foot_state.now() });
                let mf = rig.frame_interactive(None, &foot_state, Some((Target::LeftFoot, pt)), None, &mut nylon, &mut foot_sim, &mut foot_grab, false);
                lfoot_end = mf.anchor(Target::LeftFoot).unwrap();
            }
            println!("  FOOT LIFT: dy={:+.3} dz={:+.3}", lfoot_end.y - lfoot0.y, lfoot_end.z - lfoot0.z);
            assert!(lfoot_end.y - lfoot0.y > 0.25, "{path}: foot lift failed!");
        }
    }
}

#[cfg(test)]
#[path = "rig_cloth_acceptance.rs"]
mod cloth_acceptance;

#[cfg(test)]
#[test]
#[ignore = "requires real local Miyabi fixture"]
fn pose310_miyabi_cpu_bench() {
    use std::{hint::black_box,time::Instant};
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit model");
    let rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode real rig");
    let mut seen=std::collections::HashSet::new();
    let groups:Vec<_>=rig.parts.iter().filter(|p|seen.insert(p.vertex_group)).collect();
    let total:usize=groups.iter().map(|p|p.positions.len()).sum();
    assert!(total>10000);
    let center=rig.center; let scale=rig.scale;
    let weights=&rig.weights;
    fn matrices(rig:&Rig,angle:f32)->(Vec<Mat4>,Vec<Vec<Mat4>>){
        let mut local=rig.rest.clone();
        if let Some(&i)=rig.bones.get("head"){local[i].r=(local[i].r*Quat::from_rotation_y(angle)).normalize();}
        let world=rig.world(&local);
        let palettes=rig.skins.iter().map(|s|s.joints.iter().zip(&s.inverse)
            .map(|(&joint,&inverse)|world[joint]*inverse).collect()).collect();
        (world,palettes)
    }
    let cases:Vec<_>=[0.,0.18,-0.30].into_iter().map(|angle|matrices(&rig,angle)).collect();
    let parallel=|part:&Primitive,world:&[Mat4],palettes:&[Vec<Mat4>]|{
        let active=part.morphs.iter().zip(&weights[part.node])
            .filter(|(delta,w)|w.abs()>1e-4 && !delta.is_empty()).collect::<Vec<_>>();
        let point=|i:usize,p:Vec3| {
            let p=active.iter().fold(p,|p,(delta,w)|p+delta[i]***w);
            let q=match part.skin{Some(s)=>part.skin_point(i,p,&palettes[s]),None=>world[part.node].transform_point3(p)};
            (q-center)*scale
        };
        let mut out=vec![Vec3::ZERO;part.positions.len()];
        let fill=|offset:usize,output:&mut [Vec3]| {
            for (j,q) in output.iter_mut().enumerate(){let i=offset+j;*q=point(i,part.positions[i]);}
        };
        if out.len()>=4096 {
            let mid=out.len()/2; let (a,b)=out.split_at_mut(mid);
            std::thread::scope(|scope|{scope.spawn(||fill(0,a));fill(mid,b);});
        }else{fill(0,&mut out);}
        out
    };
    for (world,palettes) in &cases{
        for p in &groups{
            let a=rig.posed_part(p,weights,palettes,world).0;
            let b=parallel(p,world,palettes);
            assert_eq!(a.len(),b.len());
            for (x,y) in a.iter().zip(b.iter()){
                assert_eq!(x.to_array().map(f32::to_bits),y.to_array().map(f32::to_bits));
            }
        }
    }
    let mut times=[Vec::with_capacity(120),Vec::with_capacity(120)];
    for i in 0..140{
        let (world,palettes)=&cases[i%cases.len()];
        for mode in [i%2,1-i%2]{
            let start=Instant::now();
            for p in &groups {
                if mode==0{black_box(rig.posed_part(p,weights,palettes,world));}
                else{black_box(parallel(p,world,palettes));black_box(rig.hit_targets(p));}
            }
            if i>=20{times[mode].push(start.elapsed().as_secs_f64()*1000.);}
        }
    }
    for t in &mut times{t.sort_by(f64::total_cmp);}
    let p=|i:f64|((120.*i).ceil() as usize-1).min(119);
    eprintln!("POSE310 groups={} vertices={} large={} samples=120 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6} exact=1",
        groups.len(),total,groups.iter().filter(|p|p.positions.len()>=4096).count(),
        times[0][p(0.5)],times[1][p(0.5)],times[0][p(0.9)],times[1][p(0.9)],times[0][p(0.99)],times[1][p(0.99)]);
}
#[cfg(test)]
mod pose313_probe{
    use std::{cell::RefCell,time::Instant};
    struct Span{last:Instant,ms:[f64;11]}
    thread_local!{static ACTIVE:RefCell<Option<Span>>=const{RefCell::new(None)};}
    pub(super) fn begin(){ACTIVE.with(|x|*x.borrow_mut()=Some(Span{last:Instant::now(),ms:[0.;11]}));}
    pub(super) fn mark(k:usize){ACTIVE.with(|x|{
        if let Some(s)=x.borrow_mut().as_mut(){
           let now=Instant::now();s.ms[k]+=(now-s.last).as_secs_f64()*1000.;s.last=now;
        }
    });}
    pub(super) fn finish()->[f64;11]{ACTIVE.with(|x|x.borrow_mut().take().expect("probe started").ms)}
}
#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose314_detail_cpu_bench(){
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;
    rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default(); state.runtime_hem=rig.has_skirt();
    let mut cloth=super::skirt::Simulation::default();
    let mut nylon=super::nylon::Simulator::default();
    let mut grab=grab::Grab::default();
    let mut rows:[Vec<f64>;11]=std::array::from_fn(|_|Vec::with_capacity(120));
    let mut total=Vec::with_capacity(120);
    for i in 0..140{
        state.advance(16);
        rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        grab.set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
        pose313_probe::begin();
        let model=rig.frame_interactive(None,&state,None,None,&mut nylon,&mut cloth,&mut grab,false);
        let ms=pose313_probe::finish();
        assert_eq!(model.faces.len(),35334,"wrong actual model fixture");
        assert!(model.unique.iter().all(|p|p.is_finite()));
        if i>=20{for(k,t)in ms.into_iter().enumerate(){rows[k].push(t);}total.push(ms.iter().sum::<f64>());}
    }
    for t in rows.iter_mut().chain(std::iter::once(&mut total)){t.sort_by(f64::total_cmp);}
    for(name,t)in ["skeletal","chains","model_meta","mesh_setup","base_cloth","garment_nylon","normal_wait","rotation_normals","part_misc","face_emit","final","total"].into_iter().zip(rows.iter().chain(std::iter::once(&total))){
        eprintln!("POSE314 stage={name} samples=120 p50_ms={:.6} p90_ms={:.6} p99_ms={:.6}",t[59],t[107],t[118]);
    }
}
#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose315_cached_garment_cpu_bench(){
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit315_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit315_test(false);
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE315 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}
#[cfg(test)]
#[test]
#[ignore="requires real local Miyabi fixture"]
fn pose316_garment_detail_bench(){
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=super::skirt::Simulation::default();let mut nylon=super::nylon::Simulator::default();let mut grab=grab::Grab::default();
    let mut rows:[Vec<f64>;8]=std::array::from_fn(|_|Vec::with_capacity(120));let mut counts=[0usize;8];
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        grab.set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
        garment_fit::profile316::begin();
        let m=rig.frame_interactive(None,&state,None,None,&mut nylon,&mut cloth,&mut grab,false);
        let (ms,calls)=garment_fit::profile316::finish();assert_eq!(m.faces.len(),35334);
        if i>=20{for k in 0..8{rows[k].push(ms[k]);counts[k]+=calls[k];}}
    }
    for (k,t)in rows.iter_mut().enumerate(){
        t.sort_by(f64::total_cmp);
        eprintln!("POSE316 stage={} samples=120 calls_per_frame={:.1} p50_ms={:.6} p90_ms={:.6} p99_ms={:.6} sampled={}",
            ["surface_resolve","skirt_guard","apply_total","fit_vertices","closest_query","contact","build_torso","shell_guard"][k],
            counts[k] as f64/120.,t[59],t[107],t[118],matches!(k,4|5));
    }
}
#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose317_cached_candidates_cpu_bench(){
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit317_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit317_test(false); let (h,m)=garment_fit::fit317_counts(); assert!(h>0 && m>0); eprintln!("FIT317 cache hits={h} misses={m}");
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE317 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose318_cached_contacts_cpu_bench(){
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); let reused=garment_fit::fit318_reused(); eprintln!("FIT318 previous queries avoided={reused}");
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE318 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose319_combined_fit_cpu_bench(){
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(mode==1); garment_fit::fit317_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); let (h,m)=garment_fit::fit317_counts(); assert!(h>0 && m>0); eprintln!("FIT319 cache hits={h} misses={m}"); let reused=garment_fit::fit318_reused(); eprintln!("FIT318 previous queries avoided={reused}");
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE319 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose320_simd_bounds_cpu_bench(){
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(true); garment_fit::fit317_test(true); garment_fit::fit320_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); garment_fit::fit320_test(false); let (h,m)=garment_fit::fit317_counts(); assert!(h>0 && m>0); eprintln!("FIT319 cache hits={h} misses={m}"); let reused=garment_fit::fit318_reused(); eprintln!("FIT318 previous queries avoided={reused}");
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE320 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose322_ordered_blocks_cpu_bench(){
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(true); garment_fit::fit317_test(true); garment_fit::fit322_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); garment_fit::fit322_test(false); let (h,m)=garment_fit::fit317_counts(); assert!(h>0 && m>0); eprintln!("FIT319 cache hits={h} misses={m}"); let reused=garment_fit::fit318_reused(); eprintln!("FIT318 previous queries avoided={reused}");
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE322 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[cfg(test)]
#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose331_parallel_contacts_cpu_bench(){
    let batches_before=garment_fit::fit331_batches();
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){eprintln!("FIT331 unsupported: fewer than four CPU threads");return;}
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(true); garment_fit::fit317_test(false); garment_fit::fit331_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); garment_fit::fit331_test(false); let batches=garment_fit::fit331_batches();assert!(batches>batches_before);assert!(garment_fit::fit318_reused()>0);eprintln!("FIT331 parallel batches={}",batches-batches_before);
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE331 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose354_final_contacts_cpu_bench(){
    let _=garment_fit::fit354_census();
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){eprintln!("FIT354 unsupported: fewer than four CPU threads");return;}
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(true); garment_fit::fit317_test(false); garment_fit::fit331_test(true); garment_fit::fit354_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); garment_fit::fit331_test(false); garment_fit::fit354_test(false);
    let [queries,grid,parallel,fallback]=garment_fit::fit354_census();
    eprintln!("FIT354 queries={queries} grid={grid} parallel_parts={parallel} fallback_parts={fallback}");
    if parallel==0 {eprintln!("POSE354 applicability=none exact=1");return;}
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE354 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose359_contact_worker_cpu_bench(){
    let _=garment_fit::fit354_census();
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){eprintln!("FIT354 unsupported: fewer than four CPU threads");return;}
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(true); garment_fit::fit317_test(false); garment_fit::fit331_test(true); garment_fit::fit359_test(mode==1);
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); garment_fit::fit331_test(false); garment_fit::fit359_test(false);
    let [queries,grid,parallel,fallback]=garment_fit::fit354_census();
    eprintln!("FIT359 queries={queries} grid={grid} parallel_parts={parallel} fallback_parts={fallback}");
    if parallel==0 {eprintln!("POSE359 applicability=none exact=1");return;}
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE359 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose361_weld_seed_cpu_bench(){
    let _=garment_fit::fit354_census();
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){eprintln!("FIT354 unsupported: fewer than four CPU threads");return;}
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert_eq!(a.faces.len(),35334);assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
    let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
    let mut grab=[grab::Grab::default(),grab::Grab::default()];
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(120));
    for i in 0..140{
        state.advance(16);rig.room_pose=Some(RoomMotion{idle:i as f32*0.016,phase:i as f32*0.016,..Default::default()});
        let mut models:[Option<Model>;2]=[None,None];
        for mode in [i%2,1-i%2]{
            garment_fit::fit318_test(true); garment_fit::fit317_test(false); garment_fit::fit331_test(false); garment_fit::fit359_test(false); garment_fit::fit361_mode(if mode==0{0}else if i<3{2}else{1});
            grab[mode].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let start=std::time::Instant::now();
            let m=rig.frame_interactive(None,&state,None,None,&mut nylon[mode],&mut cloth[mode],&mut grab[mode],false);
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=20{times[mode].push(ms);}
            models[mode]=Some(m);
        }
        exact(models[0].as_ref().unwrap(),models[1].as_ref().unwrap());
    }
    garment_fit::fit318_test(false); garment_fit::fit317_test(false); garment_fit::fit331_test(false); garment_fit::fit359_test(false);
    garment_fit::fit361_mode(0);
    let [boundary_checks,seeded,accepted,skipped]=garment_fit::fit361_counts();
    eprintln!("FIT361 boundary_checks={boundary_checks} seeded={seeded} accepted={accepted} skipped={skipped}");
    assert!(boundary_checks>0 && seeded>0);
    if skipped==0 {eprintln!("POSE361 applicability=none exact=1");return;}
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("POSE361 frames=120 faces=35334 exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
       times[0][59],times[1][59],times[0][107],times[1][107],times[0][118],times[1][118]);
}

#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose354_miyabi_interaction_matrix(){
    let _=garment_fit::fit354_census();
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){eprintln!("FIT354 unsupported: fewer than four CPU threads");return;}
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert!(!a.faces.is_empty());assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let _=garment_fit::fit354_census();
    for stage in ["touch","reach-release","shoulder-carry","seated","speech","cloth-wind"] {
        let mut state=Companion::default();
        state.runtime_hem=rig.has_skirt();
        let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
        let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
        let mut grab=[grab::Grab::default(),grab::Grab::default()];
        rig.room_pose=Some(RoomMotion::default());
        rig.speech=Default::default();
        let hand=rig.frame(None,&state,None).anchor(Target::RightHand).expect("Miyabi right hand");
        let mut paired=0usize;
        let mut face_min=usize::MAX;
        let mut carry_frames=0usize;
        for i in 0..48 {
            let step=i as f32*0.016;
            let mut rp=RoomMotion{idle:step,phase:step,..Default::default()};
            let mut reach=None;
            if stage=="touch" {
                if i==8 {state.press(Target::Head).expect("Miyabi head touch");}
                if i==34 {state.release().expect("release head");}
            }
            if stage=="reach-release" {
                if i==8 {state.press(Target::RightHand).expect("start hand reach");}
                if (8..34).contains(&i) {reach=Some((Target::RightHand,hand+Vec3::new(0.1,0.09,0.06)*(((i-8) as f32)/20.).min(1.)));}
                if i==34 {state.release().expect("release hand");}
            }
            if stage=="shoulder-carry" && (8..40).contains(&i) {
                rp.carry=Some((CarryKind::Shoulder,(((i-8) as f32)/18.).min(1.)));
            }
            if stage=="seated" {
                if i==6 {state.ledge_seated=true;}
                if i==40 {state.ledge_seated=false;}
            }
            if stage=="speech" {
                rig.speech=super::SpeechPose{vowels:[0.8*((i%12) as f32/11.),0.1,0.,0.,0.],..Default::default()};
            }
            if stage=="cloth-wind" {
                rp.bend=0.25*(step*6.).sin();
                for sim in &mut cloth {
                    sim.blow(super::skirt::Wind{place:Vec3::ZERO,direction:Vec3::X,forward:Vec3::Z,radius:3.,strength:2.5,turbulence:0.},Vec3::ZERO);
                }
            }
            rig.room_pose=Some(rp);
            state.advance(16);
            let mut models:[Option<Model>;2]=[None,None];
            for arm in [i%2,1-i%2] {
                garment_fit::fit318_test(true);
                garment_fit::fit317_test(false);
                garment_fit::fit331_test(true);
                garment_fit::fit354_test(arm==1);
                grab[arm].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
                models[arm]=Some(rig.frame_interactive(None,&state,reach,None,&mut nylon[arm],&mut cloth[arm],&mut grab[arm],false));
            }
            let a=models[0].as_ref().unwrap(); let b=models[1].as_ref().unwrap();
            exact(a,b);
            assert_eq!(a.carry_points.map(|v|v.map(bits)),b.carry_points.map(|v|v.map(bits)));
            assert_eq!(a.ledge_support.map(bits),b.ledge_support.map(bits));
            assert_eq!(a.blanket_joints.map(|v|v.map(|p|p.map(bits))),b.blanket_joints.map(|v|v.map(|p|p.map(bits))));
            face_min=face_min.min(a.faces.len());
            carry_frames+=usize::from(a.carry_points.is_some());
            paired+=1;
        }
        if stage=="shoulder-carry" { assert!(carry_frames>0,"carry did not activate"); }
        let [queries,grid,parallel,fallback]=garment_fit::fit354_census();
        eprintln!("FIT354_MATRIX stage={stage} paired={paired} face_min={face_min} carry_frames={carry_frames} queries={queries} grid={grid} parallel_parts={parallel} fallback_parts={fallback} exact=1");
    }
    garment_fit::fit318_test(false);garment_fit::fit317_test(false);garment_fit::fit331_test(false);garment_fit::fit354_test(false);
    eprintln!("FIT354_MATRIX_DONE stages=6 pairs=288 exact=1");
}

#[test]
#[ignore="requires explicit local Miyabi fixture"]
fn pose359_miyabi_interaction_matrix(){
    let _=garment_fit::fit354_census();
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){eprintln!("FIT354 unsupported: fewer than four CPU threads");return;}
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert!(!a.faces.is_empty());assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    let _=garment_fit::fit354_census();
    for stage in ["touch","reach-release","shoulder-carry","seated","speech","cloth-wind"] {
        let mut state=Companion::default();
        state.runtime_hem=rig.has_skirt();
        let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
        let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
        let mut grab=[grab::Grab::default(),grab::Grab::default()];
        rig.room_pose=Some(RoomMotion::default());
        rig.speech=Default::default();
        let hand=rig.frame(None,&state,None).anchor(Target::RightHand).expect("Miyabi right hand");
        let mut paired=0usize;
        let mut face_min=usize::MAX;
        let mut carry_frames=0usize;
        for i in 0..48 {
            let step=i as f32*0.016;
            let mut rp=RoomMotion{idle:step,phase:step,..Default::default()};
            let mut reach=None;
            if stage=="touch" {
                if i==8 {state.press(Target::Head).expect("Miyabi head touch");}
                if i==34 {state.release().expect("release head");}
            }
            if stage=="reach-release" {
                if i==8 {state.press(Target::RightHand).expect("start hand reach");}
                if (8..34).contains(&i) {reach=Some((Target::RightHand,hand+Vec3::new(0.1,0.09,0.06)*(((i-8) as f32)/20.).min(1.)));}
                if i==34 {state.release().expect("release hand");}
            }
            if stage=="shoulder-carry" && (8..40).contains(&i) {
                rp.carry=Some((CarryKind::Shoulder,(((i-8) as f32)/18.).min(1.)));
            }
            if stage=="seated" {
                if i==6 {state.ledge_seated=true;}
                if i==40 {state.ledge_seated=false;}
            }
            if stage=="speech" {
                rig.speech=super::SpeechPose{vowels:[0.8*((i%12) as f32/11.),0.1,0.,0.,0.],..Default::default()};
            }
            if stage=="cloth-wind" {
                rp.bend=0.25*(step*6.).sin();
                for sim in &mut cloth {
                    sim.blow(super::skirt::Wind{place:Vec3::ZERO,direction:Vec3::X,forward:Vec3::Z,radius:3.,strength:2.5,turbulence:0.},Vec3::ZERO);
                }
            }
            rig.room_pose=Some(rp);
            state.advance(16);
            let mut models:[Option<Model>;2]=[None,None];
            for arm in [i%2,1-i%2] {
                garment_fit::fit318_test(true);
                garment_fit::fit317_test(false);
                garment_fit::fit331_test(true);
                garment_fit::fit359_test(arm==1);
                grab[arm].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
                models[arm]=Some(rig.frame_interactive(None,&state,reach,None,&mut nylon[arm],&mut cloth[arm],&mut grab[arm],false));
            }
            let a=models[0].as_ref().unwrap(); let b=models[1].as_ref().unwrap();
            exact(a,b);
            assert_eq!(a.carry_points.map(|v|v.map(bits)),b.carry_points.map(|v|v.map(bits)));
            assert_eq!(a.ledge_support.map(bits),b.ledge_support.map(bits));
            assert_eq!(a.blanket_joints.map(|v|v.map(|p|p.map(bits))),b.blanket_joints.map(|v|v.map(|p|p.map(bits))));
            face_min=face_min.min(a.faces.len());
            carry_frames+=usize::from(a.carry_points.is_some());
            paired+=1;
        }
        if stage=="shoulder-carry" { assert!(carry_frames>0,"carry did not activate"); }
        let [queries,grid,parallel,fallback]=garment_fit::fit354_census();
        eprintln!("FIT359_MATRIX stage={stage} paired={paired} face_min={face_min} carry_frames={carry_frames} queries={queries} grid={grid} parallel_parts={parallel} fallback_parts={fallback} exact=1");
    }
    garment_fit::fit318_test(false);garment_fit::fit317_test(false);garment_fit::fit331_test(false);garment_fit::fit359_test(false);
    eprintln!("FIT359_MATRIX_DONE stages=6 pairs=288 exact=1");
}


#[cfg(test)]
thread_local! {
    static START357_ARM:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};
    static START357_WITNESS:std::cell::RefCell<Option<(usize,Vec<(usize,[u8;32])>)>>=const{std::cell::RefCell::new(None)};
}

#[cfg(test)]
#[test]
#[ignore="CPU-only native startup check for explicit local Miyabi"]
fn avatar_start357_miyabi_decode_cpu_bench(){
    use std::{hint::black_box,time::Instant};
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn vectors(a:&[Vec3],b:&[Vec3]){
        assert_eq!(a.len(),b.len());
        for (&x,&y) in a.iter().zip(b){assert_eq!(bits(x),bits(y));}
    }
    let raw=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit pinned Miyabi");
    let path=std::path::Path::new(&raw);
    let open=|arm:bool|{
        START357_ARM.with(|flag|flag.set(Some(arm)));
        Rig::open_for_window(path,true).expect("native fragment rig")
    };
    assert!(avatar_start357_probe(),"set OPENANI_QA_AVATAR_START357=1");
    let measured=|arm:bool|{
        START357_WITNESS.with(|slot|*slot.borrow_mut()=Some((0,Vec::new())));
        let rig=open(arm);
        let trace=START357_WITNESS.with(|slot|slot.borrow_mut().take().expect("buffer witness"));
        (rig,trace)
    };
    {
        let (a,(a_moved,a_buffers))=measured(false);
        let (b,(b_moved,b_buffers))=measured(true);
        assert_eq!(a_moved,0);assert_eq!(b_moved,9_607_340);
        assert_eq!(a_buffers.len(),1);assert_eq!(a_buffers,b_buffers);
        assert_eq!(a.parts.len(),b.parts.len());assert!(!a.parts.is_empty());
        for (x,y) in a.parts.iter().zip(&b.parts) {
            assert_eq!((x.node,x.skin,x.vertex_group,x.normal_group,x.texture,x.color),
                       (y.node,y.skin,y.vertex_group,y.normal_group,y.texture,y.color));
            assert_eq!(x.indices,y.indices);
            assert_eq!(x.uv.len(),y.uv.len());
            for (u,v) in x.uv.iter().zip(&y.uv){
                assert_eq!([u.x.to_bits(),u.y.to_bits()],[v.x.to_bits(),v.y.to_bits()]);
            }
            vectors(&x.positions,&y.positions);vectors(&x.normals,&y.normals);
            assert_eq!(x.morphs.len(),y.morphs.len());assert_eq!(x.normal_morphs.len(),y.normal_morphs.len());
            for (u,v) in x.morphs.iter().zip(&y.morphs){vectors(u,v);}
            for (u,v) in x.normal_morphs.iter().zip(&y.normal_morphs){vectors(u,v);}
            for (u,v) in [(&x.influences,&y.influences),(&x.extra_influences,&y.extra_influences)]{
                assert_eq!(u.len(),v.len());
                for ((j,w),(k,t)) in u.iter().zip(v.iter()){
                    assert_eq!(j,k);assert_eq!(w.map(f32::to_bits),t.map(f32::to_bits));
                }
            }
        }
        let first=|mut rig:Rig|{
            rig.room_pose=Some(RoomMotion::default());
            rig.headless_texture_ids=true;
            let state=Companion::default();
            let mut cloth=super::skirt::Simulation::default();
            let mut nylon=super::nylon::Simulator::default();
            let mut grab=grab::Grab::default();
            grab.set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            rig.frame_interactive(None,&state,None,None,&mut nylon,&mut cloth,&mut grab,false)
        };
        let (a,b)=(first(a),first(b));
        assert_eq!(a.faces.len(),b.faces.len());assert!(!a.faces.is_empty());
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for (x,y) in a.faces.iter().zip(&b.faces){
            assert_eq!(x.vertices.map(bits),y.vertices.map(bits));
            assert_eq!((x.color,x.target),(y.color,y.target));
        }
        for (x,y) in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!((x.normals.map(bits),x.blend.map(|v|v.map(bits))),
                       (y.normals.map(bits),y.blend.map(|v|v.map(bits))));
        }
        vectors(&a.unique,&b.unique);assert_eq!(a.indexed,b.indexed);
        assert_eq!(a.anchors.len(),b.anchors.len());
        for (x,y) in a.anchors.iter().zip(&b.anchors){assert_eq!((x.0,bits(x.1)),(y.0,bits(y.1)));}
        let surface=|s:&Option<super::scene::Surface>|s.as_ref().map(|v|(v.gloss,v.source,v.texture,v.uv.map(|u|[u.x.to_bits(),u.y.to_bits()])));
        assert_eq!(a.surfaces.iter().map(surface).collect::<Vec<_>>(),b.surfaces.iter().map(surface).collect::<Vec<_>>());
    }
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(12));
    for i in 0..14 {
        for arm in [i%2,1-i%2] {
            let start=Instant::now();
            let rig=black_box(open(arm==1));
            let ms=start.elapsed().as_secs_f64()*1000.;
            if i>=2 {times[arm].push(ms);}
            drop(rig);
        }
    }
    START357_ARM.with(|flag|flag.set(None));
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("AVATAR357_NATIVE exact=1 moved_bytes=9607340 samples=12 warm_decode p50_ms={:.3}->{:.3} p90_ms={:.3}->{:.3}",times[0][5],times[1][5],times[0][10],times[1][10]);
}

#[cfg(test)]
thread_local! {
    static EMIT362:std::cell::RefCell<Option<Vec<(usize,usize,usize,bool,f64)>>>=const{std::cell::RefCell::new(None)};
}

#[cfg(test)]
#[test]
#[ignore="explicit local Miyabi, CPU face-emission census only, not an optimization"]
fn faceemit362_miyabi_census(){
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit Miyabi fixture");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;
    let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
    let mut cloth=super::skirt::Simulation::default();
    let mut nylon=super::nylon::Simulator::default();
    let mut grab=grab::Grab::default();
    let mut by_part=std::collections::BTreeMap::<usize,(usize,usize,usize,usize,Vec<f64>)>::new();
    let mut frames=Vec::with_capacity(120);
    let mut eligible_frames=Vec::with_capacity(120);
    let mut eligible_parts=Vec::with_capacity(120);
    for i in 0..140 {
        state.advance(16);
        let step=i as f32*0.016;
        rig.room_pose=Some(RoomMotion{idle:step,phase:step,..Default::default()});
        grab.set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
        if i>=20{EMIT362.with(|v|*v.borrow_mut()=Some(Vec::with_capacity(rig.parts.len())));}
        let model=rig.frame_interactive(None,&state,None,None,&mut nylon,&mut cloth,&mut grab,false);
        assert_eq!(model.faces.len(),35_334);
        let Some(rows)=EMIT362.with(|v|v.borrow_mut().take())else{continue;};
        assert_eq!(rows.iter().map(|x|x.2).sum::<usize>(),model.faces.len());
        let (mut total,mut time_eligible,mut n_eligible)=(0.,0.,0);
        for (part,input,output,eligible,ms) in rows{
            let p=by_part.entry(part).or_default();
            p.0+=1; p.1=input; p.2=p.2.max(output);
            total+=ms;
            // Input threshold for worker experiments, not a guarantee of a win.
            if eligible && input>=2048{p.3+=1;time_eligible+=ms;n_eligible+=1;}
            p.4.push(ms);
        }
        frames.push(total);
        eligible_frames.push(time_eligible);
        eligible_parts.push(n_eligible);
    }
    assert_eq!(frames.len(),120);
    let summary=|v:&mut [f64]|{v.sort_by(f64::total_cmp);[v[(v.len()-1)/2],v[(v.len()*90/100).saturating_sub(1)],v[(v.len()*99/100).saturating_sub(1)]]};
    let all=summary(&mut frames);let e=summary(&mut eligible_frames);
    for (part,(n,input,max_output,eligible,mut samples)) in by_part{
        eprintln!("FACEEMIT362 part={part} samples={n} input={input} max_output={max_output} eligible={eligible} p50_p90_p99={:?}",summary(&mut samples));
    }
    eprintln!("FACEEMIT362_SUM frames=120 faces=35334 all_ms={all:?} eligible_ms={e:?} eligible_parts_min={} eligible_parts_max={}",
       eligible_parts.iter().min().unwrap(),eligible_parts.iter().max().unwrap());
}

#[cfg(test)]
#[test]
#[ignore="CPU-only real pinned Miyabi; conservative cell-block CSR broadphase"]
fn garment_cell372_miyabi_cpu_bench(){
    use std::time::Instant;
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert!(!a.faces.is_empty());assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
        assert_eq!(a.carry_points.map(|v|v.map(bits)),b.carry_points.map(|v|v.map(bits)));
        assert_eq!(a.ledge_support.map(bits),b.ledge_support.map(bits));
        assert_eq!(a.blanket_joints.map(|v|v.map(|p|p.map(bits))),b.blanket_joints.map(|v|v.map(|p|p.map(bits))));
        assert_eq!(a.surfaces.len(),b.surfaces.len());
        for(x,y)in a.surfaces.iter().zip(&b.surfaces){
            let w=|v:&Option<Surface>|v.as_ref().map(|s|(s.source,s.texture,s.gloss,s.uv.map(|p|[p.x.to_bits(),p.y.to_bits()])));
            assert_eq!(w(x),w(y));
        }
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit pinned Miyabi");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    // Same single-worker controls both arms. No persisted/contact seed
    // candidate, no candidate-box cache, no SIMD bound replacement.
    garment_fit::fit318_test(true);garment_fit::fit317_test(false);garment_fit::fit320_test(false);
    garment_fit::fit322_test(false);garment_fit::fit331_test(false);garment_fit::fit359_test(false);garment_fit::fit361_mode(0);
    let stages=["idle","walk","touch","reach-release","shoulder-carry","seated","speech","cloth-wind"];
    let quant=|t:&mut [f64]|{t.sort_by(f64::total_cmp);[t[(t.len()-1)/2],t[(t.len()*90/100).saturating_sub(1)],t[(t.len()*99/100).saturating_sub(1)]]};
    let mut totals=[0u64;12];let mut witnesses=[0u64;12];
    let mut all=[Vec::with_capacity(256),Vec::with_capacity(256)];
    let mut builds=[Vec::with_capacity(256),Vec::with_capacity(256)];
    // Witness prefix uses real states and validates the exact winning query
    // on SAME torso; then separate timing matrix does not double queries.
    for verify in [true,false]{
        for stage in stages{
            garment_fit::fit372_mode(0);
            let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
            let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
            let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
            let mut grab=[grab::Grab::default(),grab::Grab::default()];
            rig.room_pose=Some(RoomMotion::default());rig.speech=Default::default();
            let hand=rig.frame(None,&state,None).anchor(Target::RightHand).expect("right hand");
            let mut t=[Vec::with_capacity(32),Vec::with_capacity(32)];
            let mut bt=[Vec::with_capacity(32),Vec::with_capacity(32)];
            let mut stats=[0u64;12];let mut face_min=usize::MAX;let mut carry=0usize;
            let mut cloth_active=0usize;
            let n=if verify{24}else{40};
            for i in 0..n{
                let step=i as f32*0.016;
                let mut rp=RoomMotion{idle:step,phase:step,..Default::default()};
                let mut reach=None;let release=n-6;
                if stage=="walk"{rp.travel=Vec3::Z*0.5;rp.stride=0.65;rp.phase=i as f32*0.18;}
                if stage=="touch"{
                    if i==4{state.press(Target::Head).expect("head touch");}
                    if i==release{state.release().expect("release head");}
                }
                if stage=="reach-release"{
                    if i==4{state.press(Target::RightHand).expect("hand reach");}
                    if (4..release).contains(&i){reach=Some((Target::RightHand,hand+Vec3::new(0.1,0.09,0.06)*(((i-4) as f32)/12.).min(1.)));}
                    if i==release{state.release().expect("release hand");}
                }
                if stage=="shoulder-carry" && (4..release).contains(&i){rp.carry=Some((CarryKind::Shoulder,(((i-4) as f32)/8.).min(1.)));}
                if stage=="seated"{if i==4{state.ledge_seated=true;state.advance(650);}if i==release{state.ledge_seated=false;}}
                if stage=="speech"{rig.speech=super::SpeechPose{vowels:[0.8*((i%12) as f32/11.),0.1,0.,0.,0.],..Default::default()};}
                if stage=="cloth-wind"{
                    rp.bend=0.25*(step*6.).sin();
                    for sim in &mut cloth{sim.blow(super::skirt::Wind{place:Vec3::ZERO,direction:Vec3::X,forward:Vec3::Z,radius:3.,strength:2.5,turbulence:0.},Vec3::ZERO);}
                }
                rig.room_pose=Some(rp);state.advance(16);
                let mut models:[Option<Model>;2]=[None,None];
                for arm in [i%2,1-i%2]{
                    garment_fit::fit372_mode(if arm==0{1}else if verify{3}else{2});let _=garment_fit::fit372_stats();
                    grab[arm].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
                    let at=Instant::now();
                    let m=rig.frame_interactive(None,&state,reach,None,&mut nylon[arm],&mut cloth[arm],&mut grab[arm],false);
                    let elapsed=at.elapsed().as_secs_f64()*1000.;
                    let c=garment_fit::fit372_stats();
                    assert!(c[0]>0,"actual torso must be built");
                    if arm==0{assert_eq!(c[2..], [0;10]);}
                    if arm==1 && (verify || i>=8){for k in 0..12{stats[k]+=c[k];}}
                    if !verify && i>=8{
                        t[arm].push(elapsed);all[arm].push(elapsed);
                        let b=c[1] as f64/1e6;bt[arm].push(b);builds[arm].push(b);
                    }
                    models[arm]=Some(m);
                }
                let a=models[0].as_ref().unwrap();let b=models[1].as_ref().unwrap();exact(a,b);
                face_min=face_min.min(a.faces.len());carry+=usize::from(a.carry_points.is_some());
                assert_eq!(cloth[0].active(),cloth[1].active());
                cloth_active+=usize::from(cloth[0].active());
            }
            if stage=="shoulder-carry"{assert!(carry>0);}
            if verify{
                for k in 0..12{witnesses[k]+=stats[k];}
                eprintln!("GARMENTCELL372_WITNESS stage={stage} pairs=24 face_min={face_min} carry={carry} cloth_active={cloth_active} stats={stats:?} exact=1");
            }else{
                for k in 0..12{totals[k]+=stats[k];}
                let a=quant(&mut t[0]);let b=quant(&mut t[1]);let ac=quant(&mut bt[0]);let bc=quant(&mut bt[1]);
                eprintln!("GARMENTCELL372_STAGE stage={stage} pairs=32 face_min={face_min} carry={carry} cloth_active={cloth_active} stats={stats:?} pose_control={a:?} pose_candidate={b:?} build_control={ac:?} build_candidate={bc:?} exact=1");
            }
        }
    }
    garment_fit::fit372_mode(0);garment_fit::fit318_test(false);
    assert_eq!(all[0].len(),256);assert_eq!(all[1].len(),256);
    assert!(witnesses[10]>0 && witnesses[7]>0,"actual direct exact query witness must skip proven blocks");
    assert!(totals[2]>0 && totals[4]>0 && totals[7]>0 && totals[8]>0,"actual timed skip workload must execute");
    let a=quant(&mut all[0]);let b=quant(&mut all[1]);let ac=quant(&mut builds[0]);let bc=quant(&mut builds[1]);
    eprintln!("GARMENTCELL372_RESULT pairs=256 stages=8 witness_pairs=192 exact=1 verified_queries={} skipped_blocks={} skipped_csr_refs={} fallback_cells={} guard_fallbacks={} dense_cells={} built_blocks={} candidate_queries={} pose_control={a:?} pose_candidate={b:?} torso_build_control={ac:?} torso_build_candidate={bc:?}",
        witnesses[10],totals[7],totals[8],totals[9],totals[11],totals[2],totals[3],totals[4]);
}

#[cfg(test)]
#[test]
#[ignore="CPU-only pinned Miyabi SparseRow373, distinct stock/block/census/verify timing modes"]
fn sparse_row373_miyabi_cpu_bench(){
    use std::time::Instant;
    fn bits(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn exact(a:&Model,b:&Model){
        assert!(!a.faces.is_empty());assert_eq!(b.faces.len(),a.faces.len());
        for(x,y)in a.faces.iter().zip(&b.faces){assert_eq!(x.vertices.map(bits),y.vertices.map(bits));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
        assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
        for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
            assert_eq!((x.part,x.ids,x.double_sided,x.skin,x.hair),(y.part,y.ids,y.double_sided,y.skin,y.hair));
            assert_eq!(x.normals.map(bits),y.normals.map(bits));assert_eq!(x.blend.map(|v|v.map(bits)),y.blend.map(|v|v.map(bits)));
        }
        assert_eq!(a.unique.len(),b.unique.len());for(x,y)in a.unique.iter().zip(&b.unique){assert_eq!(bits(*x),bits(*y));}
        assert_eq!(a.indexed,b.indexed);assert_eq!(a.anchors.len(),b.anchors.len());
        for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(bits(x.1),bits(y.1));}
        assert_eq!(a.lighting.len(),b.lighting.len());
        for(x,y)in a.lighting.iter().zip(&b.lighting){
            assert_eq!(x.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))),y.as_ref().map(|v|(v.part,v.triangle,bits(v.normal),v.blend.map(|b|b.map(bits)))));
        }
        assert_eq!(a.soles.map(|v|v.map(f32::to_bits)),b.soles.map(|v|v.map(f32::to_bits)));
        assert_eq!(a.carry_points.map(|v|v.map(bits)),b.carry_points.map(|v|v.map(bits)));
        assert_eq!(a.ledge_support.map(bits),b.ledge_support.map(bits));
        assert_eq!(a.blanket_joints.map(|v|v.map(|p|p.map(bits))),b.blanket_joints.map(|v|v.map(|p|p.map(bits))));
        assert_eq!(a.surfaces.len(),b.surfaces.len());
        for(x,y)in a.surfaces.iter().zip(&b.surfaces){
            let w=|v:&Option<Surface>|v.as_ref().map(|s|(s.source,s.texture,s.gloss,s.uv.map(|p|[p.x.to_bits(),p.y.to_bits()])));
            assert_eq!(w(x),w(y));
        }
    }

    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit pinned Miyabi");
    let mut rig=Rig::open_for_window(std::path::Path::new(&file),true).expect("decode");
    rig.headless_texture_ids=true;rig.hide_shadow=true;rig.room_pose=Some(RoomMotion::default());
    garment_fit::fit318_test(true);garment_fit::fit317_test(false);garment_fit::fit320_test(false);
    garment_fit::fit322_test(false);garment_fit::fit331_test(false);garment_fit::fit359_test(false);garment_fit::fit361_mode(0);
    let stages=["idle","walk","touch","reach-release","shoulder-carry","seated","speech","cloth-wind"];
    let quant=|t:&mut [f64]|{t.sort_by(f64::total_cmp);[t[(t.len()-1)/2],t[(t.len()*90/100).saturating_sub(1)],t[(t.len()*99/100).saturating_sub(1)]]};
    // Pure census, stock→row exact witness, block→block+row exact witness,
    // then INDEPENDENT timing arms for each base. No witness/census timings
    // mixed with performance. The earlier GarmentCell372 stock/block result
    // remains independent, not combined arithmetically.
    for (kind,block,witness,census) in [
        ("census",false,false,true),("verify-row",false,true,false),
        ("verify-combined",true,true,false),("row-only",false,false,false),("combined",true,false,false)
    ]{
        let timed=!witness && !census;
        let n=if timed{40}else{16};
        let mut all=[Vec::with_capacity(256),Vec::with_capacity(256)];
        let mut builds=[Vec::with_capacity(256),Vec::with_capacity(256)];
        let mut totals=[0u64;13];
        let mut block_stats=[[0u64;12];2];
        for stage in stages{
            garment_fit::fit372_mode(0);garment_fit::fit373_mode(0);
            let mut state=Companion::default();state.runtime_hem=rig.has_skirt();
            let mut cloth=[super::skirt::Simulation::default(),super::skirt::Simulation::default()];
            let mut nylon=[super::nylon::Simulator::default(),super::nylon::Simulator::default()];
            let mut grab=[grab::Grab::default(),grab::Grab::default()];
            rig.room_pose=Some(RoomMotion::default());rig.speech=Default::default();
            let hand=rig.frame(None,&state,None).anchor(Target::RightHand).expect("right hand");
            let mut t=[Vec::with_capacity(32),Vec::with_capacity(32)];
            let mut bt=[Vec::with_capacity(32),Vec::with_capacity(32)];
            let mut stats=[0u64;13];let mut face_min=usize::MAX;
            let mut carry=0usize;let mut cloth_active=0usize;
            for i in 0..n{
                let step=i as f32*0.016;
                let mut rp=RoomMotion{idle:step,phase:step,..Default::default()};
                let mut reach=None;let release=n-4;
                if stage=="walk"{rp.travel=Vec3::Z*0.5;rp.stride=0.65;rp.phase=i as f32*0.18;}
                if stage=="touch"{if i==3{state.press(Target::Head).expect("touch");}if i==release{state.release().expect("release");}}
                if stage=="reach-release"{
                    if i==3{state.press(Target::RightHand).expect("reach");}
                    if (3..release).contains(&i){reach=Some((Target::RightHand,hand+Vec3::new(0.1,0.09,0.06)*(((i-3) as f32)/8.).min(1.)));}
                    if i==release{state.release().expect("release");}
                }
                if stage=="shoulder-carry" && (3..release).contains(&i){rp.carry=Some((CarryKind::Shoulder,(((i-3)as f32)/6.).min(1.)));}
                if stage=="seated"{if i==3{state.ledge_seated=true;state.advance(650);}if i==release{state.ledge_seated=false;}}
                if stage=="speech"{rig.speech=super::SpeechPose{vowels:[0.8*((i%12) as f32/11.),0.1,0.,0.,0.],..Default::default()};}
                if stage=="cloth-wind"{
                    rp.bend=0.25*(step*6.).sin();
                    for sim in &mut cloth{sim.blow(super::skirt::Wind{place:Vec3::ZERO,direction:Vec3::X,forward:Vec3::Z,radius:3.,strength:2.5,turbulence:0.},Vec3::ZERO);}
                }
                rig.room_pose=Some(rp);state.advance(16);
                let mut models:[Option<Model>;2]=[None,None];
                for arm in [i%2,1-i%2]{
                    // FIT372 mode remains identical across A/B explicitly.
                    garment_fit::fit372_mode(if block{2}else{1});
                    garment_fit::fit373_mode(if arm==0{0}else if census{1}else if witness{3}else{2});
                    let _=garment_fit::fit372_stats();let _=garment_fit::fit373_stats();
                    grab[arm].set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
                    let at=Instant::now();
                    let m=rig.frame_interactive(None,&state,reach,None,&mut nylon[arm],&mut cloth[arm],&mut grab[arm],false);
                    let ms=at.elapsed().as_secs_f64()*1000.;
                    let b=garment_fit::fit372_stats();let c=garment_fit::fit373_stats();
                    assert!(b[0]>0,"real torso build");
                    if arm==0{assert_eq!(c,[0;13]);}
                    if arm==1 && (!timed || i>=8){for k in 0..13{stats[k]+=c[k];}}
                    if timed && i>=8{
                        t[arm].push(ms);all[arm].push(ms);
                        let build=b[1] as f64/1e6;bt[arm].push(build);builds[arm].push(build);
                        for k in 0..12{block_stats[arm][k]+=b[k];}
                    }
                    models[arm]=Some(m);
                }
                let a=models[0].as_ref().unwrap();let b=models[1].as_ref().unwrap();exact(a,b);
                face_min=face_min.min(a.faces.len());carry+=usize::from(a.carry_points.is_some());
                assert_eq!(cloth[0].active(),cloth[1].active());cloth_active+=usize::from(cloth[0].active());
            }
            if stage=="shoulder-carry"{assert!(carry>0);}
            for k in 0..13{totals[k]+=stats[k];}
            if timed{
                let a=quant(&mut t[0]);let b=quant(&mut t[1]);let ac=quant(&mut bt[0]);let bc=quant(&mut bt[1]);
                eprintln!("SPARSEROW373_STAGE kind={kind} stage={stage} pairs=32 face_min={face_min} carry_frames={carry} cloth_active={cloth_active} stats={stats:?} pose_control={a:?} pose_candidate={b:?} build_control={ac:?} build_candidate={bc:?} exact=1");
            }else{
                eprintln!("SPARSEROW373_WITNESS kind={kind} stage={stage} pairs=16 face_min={face_min} carry_frames={carry} cloth_active={cloth_active} stats={stats:?} exact=1");
            }
        }
        assert_eq!(totals[6],totals[7]+totals[8]+totals[9]);
        assert!(totals[0]>0 && totals[4]>0 && totals[7]>0 && totals[8]>0 && totals[9]>0,"actual CSR occupancy census");
        if census{
            assert_eq!(totals[10],0);assert_eq!(totals[11],0);
            eprintln!("SPARSEROW373_CENSUS pairs=128 stages=8 exact=1 stats={totals:?}");
        }else if witness{
            assert!(totals[11]>0 && totals[10]>0);assert_eq!(totals[10],totals[7]);
            eprintln!("SPARSEROW373_VERIFY kind={kind} pairs=128 stages=8 exact=1 stats={totals:?}");
        }else{
            assert_eq!(all[0].len(),256);assert_eq!(all[1].len(),256);
            assert_eq!(totals[10],totals[7]);assert!(totals[10]>0);assert_eq!(totals[11],0);
            if block{assert!(block_stats[0][7]>0 && block_stats[1][7]>0);assert_eq!(block_stats[0][7],block_stats[1][7]);assert_eq!(block_stats[0][8],block_stats[1][8]);}else{assert_eq!(block_stats[0][7],0);assert_eq!(block_stats[1][7],0);}
            let a=quant(&mut all[0]);let b=quant(&mut all[1]);let ac=quant(&mut builds[0]);let bc=quant(&mut builds[1]);
            eprintln!("SPARSEROW373_RESULT kind={kind} pairs=256 stages=8 exact=1 stats={totals:?} control_block_skips={} candidate_block_skips={} pose_control={a:?} pose_candidate={b:?} torso_build_control={ac:?} torso_build_candidate={bc:?}",block_stats[0][7],block_stats[1][7]);
        }
    }
    garment_fit::fit372_mode(0);garment_fit::fit373_mode(0);garment_fit::fit318_test(false);
}

// Runtime route diagnostic only. The materialization, input, pose,
// shadow/clip and all renderer commands remain untouched.
#[cfg(all(not(test),feature="room-dev"))]
fn rig491_enabled()->bool{super::game::diagnostic489_mode()!=0}
#[cfg(all(not(test),feature="room-dev"))]
pub(super) fn face_stage374_enabled(mode:u8)->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    (mode==1 || mode==2) && *ON.get_or_init(||std::env::var("OPENANI_QA_FACE_STAGE374").as_deref()==Ok("1"))
}
#[cfg(all(not(test),feature="room-dev"))]
pub(super) fn face_stage374_pack(model:&Model,time:std::time::Duration,gather:[usize;8]){
    face_stage374::record_pack(model,time,gather);
}
#[cfg(all(not(test),feature="room-dev"))]
mod face_stage374 {
    use super::Model;
    use std::{collections::BTreeMap,sync::{Mutex,OnceLock},time::{Instant,Duration}};
    const N:usize=20;
    const NAMES:[&str;N]=[
        "skeletal","chains","model_meta","mesh_setup_other","base_cloth","garment_nylon",
        "normal_wait","rotation_normals","part_misc","face_emit","final","cert_before",
        "cert_after","gpu_plan","torso_prepare","mesh_setup_total","pose_sum",
        "ordinary_face_emit","simple_face_emit","probe_scan"
    ];
    fn classify(model:&Model)->(usize,&'static str,usize,usize){
        let faces=model.faces.len();
        let gpu=model.gpu_skin.as_ref().map_or(0,|p|p.draws.iter().map(|d|d.count as usize/3).sum());
        match (faces,gpu){
            (35334,0)=>(0,"full_cpu",faces,gpu),
            (8414,26920)=>(1,"hybrid",faces,gpu),
            _=>(2,"other",faces,gpu),
        }
    }
    fn percent(mut t:Vec<f64>)->[f64;3]{
        t.sort_by(f64::total_cmp);
        [t[(t.len()-1)/2],t[(t.len()*90/100).saturating_sub(1)],t[(t.len()*99/100).saturating_sub(1)]]
    }
    pub(super) struct PartStart{
        pub part:usize,pub input:usize,pub first:usize,pub points:usize,
        pub ordinary:bool,pub direct:bool,pub simple:bool,pub textured:bool,
        pub lighting:bool,pub atlas:bool,pub grip:bool,
    }
    struct Part{
        meta:PartStart,ms:f64,output:usize,indexed:usize,targets:usize,
        surfaces:usize,aligned:bool,split:usize,
    }
    #[derive(Default)]
    struct PartAgg{
        times:Vec<f64>,input:usize,output:usize,points:usize,indexed:usize,targets:usize,
        surfaces:usize,ordinary:usize,direct:usize,simple:usize,textured:usize,lighting:usize,
        atlas:usize,grip:usize,unaligned:usize,split:usize,
    }
    #[derive(Default)]
    struct Batch{
        frames:Vec<[f64;N]>,parts:BTreeMap<usize,PartAgg>,total:[usize;12],calls:usize,
    }
    pub(super) struct Probe{last:Instant,ms:[f64;N],parts:Vec<Part>,diag491:bool,counts491:[u64;3]}
    impl Probe{
        pub(super) fn new(diag491:bool)->Self{Self{last:Instant::now(),ms:[0.;N],parts:if diag491{Vec::new()}else{Vec::with_capacity(32)},diag491,counts491:[0;3]}}
        pub(super) fn mark(&mut self,k:usize){
            let now=Instant::now();self.ms[k]+=(now-self.last).as_secs_f64()*1e3;self.last=now;
        }
        pub(super) fn probe_overhead(&mut self){self.mark(19);}
        pub(super) fn finish_face(&mut self,meta:PartStart,model:&Model){
            let now=Instant::now();
            let ms=(now-self.last).as_secs_f64()*1e3;
            self.ms[9]+=ms;
            if meta.ordinary{self.ms[17]+=ms;}
            if meta.simple{self.ms[18]+=ms;}
            self.last=now;
            let end=model.faces.len();
            let output=end-meta.first;
            if self.diag491{self.counts491[0]+=1;self.counts491[1]+=meta.input as u64;self.counts491[2]+=output as u64;self.probe_overhead();return;}
            let face=&model.faces[meta.first..end];
            let indices=model.indexed.get(meta.first..end);
            let sf=model.surfaces.get(meta.first..end);
            let frag=model.fragment_faces.get(meta.first..end);
            let indexed=indices.map_or(0,|v|v.iter().filter(|t|t[0]!=u32::MAX).count());
            let split=frag.map_or(0,|v|v.iter().filter(|f|f.blend.is_some()).count());
            let targets=face.iter().filter(|f|f.target.is_some()).count();
            let surfaces=sf.map_or(0,|v|v.iter().filter(|s|s.is_some()).count());
            self.parts.push(Part{meta,ms,output,indexed,targets,surfaces,
                aligned:indices.is_some()&&sf.is_some()&&frag.is_some(),split});
            // The extra scan is diagnostic overhead, NOT face emit time.
            self.probe_overhead();
        }
        pub(super) fn commit(mut self,model:&Model,nested491:[u64;5]){
            self.mark(10);
            self.ms[15]=self.ms[3]+self.ms[13]+self.ms[14];
            self.ms[16]=self.ms[..15].iter().sum();
            let (class,label,cpu,gpu)=classify(model);
            if self.diag491{
                let counts=[1,cpu as u64,gpu as u64,model.unique.len() as u64,self.counts491[0],self.counts491[1],self.counts491[2],nested491[4],
                    model.faces.capacity() as u64*std::mem::size_of::<super::super::scene::Face>() as u64,
                    model.fragment_faces.capacity() as u64*std::mem::size_of::<super::super::surface_gl::Face>() as u64];
                super::super::frame::slow376::rig491_record(self.ms,nested491,counts);return;
            }
            static LOG:OnceLock<Mutex<[Batch;3]>>=OnceLock::new();
            let mut logs=LOG.get_or_init(||Mutex::new(std::array::from_fn(|_|Batch::default()))).lock().unwrap();
            let b=&mut logs[class];b.calls+=1;
            if b.calls==1{
                eprintln!("FACESTAGE374_FIRST class={label} cpu={cpu} gpu={gpu}");
                eprintln!("FACESTAGE374_LAYOUT class={label} face={} fragment={} surface_option={} indexed={} unique={}",
                    std::mem::size_of::<super::super::scene::Face>(),std::mem::size_of::<super::super::surface_gl::Face>(),
                    std::mem::size_of::<Option<super::super::scene::Surface>>(),std::mem::size_of::<[u32;3]>(),std::mem::size_of::<glam::Vec3>());
            }
            b.frames.push(self.ms);
            let counts=[cpu,gpu,model.unique.len(),model.indexed.len(),model.fragment_faces.len(),model.surfaces.len(),
                model.draw_faces.len(),model.lighting.len(),model.nylon_faces.len(),model.anchors.len(),
                self.parts.len(),model.grip_passthrough.len()];
            for i in 0..counts.len(){b.total[i]+=counts[i];}
            for p in self.parts{
                let m=p.meta;let a=b.parts.entry(m.part).or_default();
                a.times.push(p.ms);a.input+=m.input;a.output+=p.output;a.points+=m.points;
                a.indexed+=p.indexed;a.targets+=p.targets;a.surfaces+=p.surfaces;
                a.ordinary+=usize::from(m.ordinary);a.direct+=usize::from(m.direct);
                a.simple+=usize::from(m.simple);a.textured+=usize::from(m.textured);
                a.lighting+=usize::from(m.lighting);a.atlas+=usize::from(m.atlas);
                a.grip+=usize::from(m.grip);a.unaligned+=usize::from(!p.aligned);a.split+=p.split;
            }
            if b.frames.len()==120{
                let calls=b.calls;
                eprintln!("FACESTAGE374_MODEL class={label} calls={calls} samples=120 cpu_faces={} gpu_faces={} unique={} indexed={} fragment={} surfaces={} draw_faces={} lighting={} nylon={} anchors={} parts={} passthrough={}",
                    b.total[0],b.total[1],b.total[2],b.total[3],b.total[4],b.total[5],
                    b.total[6],b.total[7],b.total[8],b.total[9],b.total[10],b.total[11]);
                for (i,name) in NAMES.iter().enumerate(){
                    let q=percent(b.frames.iter().map(|r|r[i]).collect());
                    eprintln!("FACESTAGE374_STAGE class={label} calls={calls} samples=120 stage={name} p50_ms={:.6} p90_ms={:.6} p99_ms={:.6}",q[0],q[1],q[2]);
                }
                for (&part,a) in &b.parts{
                    let n=a.times.len();let q=percent(a.times.clone());
                    eprintln!("FACESTAGE374_PART class={label} calls={calls} part={part} frames={n} input={} output={} points={} indexed={} targets={} surfaces={} ordinary={} direct={} simple={} textured={} lighting={} atlas={} grip={} unaligned={} split={} p50_ms={:.6} p90_ms={:.6} p99_ms={:.6}",
                        a.input,a.output,a.points,a.indexed,a.targets,a.surfaces,a.ordinary,a.direct,a.simple,
                        a.textured,a.lighting,a.atlas,a.grip,a.unaligned,a.split,q[0],q[1],q[2]);
                }
                b.frames.clear();b.parts.clear();b.total=[0;12];
            }
        }
    }
    #[derive(Default)]
    struct PackBatch{times:Vec<f64>,counts:[usize;8],calls:usize}
    pub(super) fn record_pack(model:&Model,t:Duration,gather:[usize;8]){
        let (class,label,_,_)=classify(model);
        static LOG:OnceLock<Mutex<[PackBatch;3]>>=OnceLock::new();
        let mut logs=LOG.get_or_init(||Mutex::new(std::array::from_fn(|_|PackBatch::default()))).lock().unwrap();
        let b=&mut logs[class];b.calls+=1;b.times.push(t.as_secs_f64()*1e3);
        for i in 0..gather.len(){b.counts[i]+=gather[i];}
        if b.calls==1{eprintln!("FACESTAGE374_PACK_FIRST class={label}");}
        if b.times.len()==120{
            let q=percent(std::mem::take(&mut b.times));
            eprintln!("FACESTAGE374_PACK class={label} calls={} samples=120 vertices={} indices={} cpu_opaque={} transparent={} skinned={} bounds_points={} rotated_unique={} reused={} p50_ms={:.6} p90_ms={:.6} p99_ms={:.6}",
                b.calls,b.counts[0],b.counts[1],b.counts[2],b.counts[3],b.counts[4],b.counts[5],
                b.counts[6],b.counts[7],q[0],q[1],q[2]);
            b.counts=[0;8];
        }
    }
}

#[cfg(all(not(test),feature="room-dev"))]
static NORMAL_FACE_SCENE386:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);

#[cfg(all(not(test),feature="room-dev"))]
pub(super) fn normal_face_scene386(exact:bool) {
    if normal_face_request386()!=0 {
        NORMAL_FACE_SCENE386.store(exact,std::sync::atomic::Ordering::Release);
        eprintln!("FACE_EMIT386_PREVIEW scene_match={exact}");
    }
}
#[cfg(all(not(test),feature="room-dev"))]
fn normal_face_request386()->u8 {
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(target_os="windows")
            || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
            || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            || !std::env::args_os().any(|a|a=="--game-room")
            || !std::env::current_exe().ok().is_some_and(|e|e.parent()
                .and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356"))
            || std::env::vars_os().any(|(k,_)|k.to_str().is_some_and(|k|
                k.starts_with("OPENANI_QA_") && k!="OPENANI_QA_AVATAR_REUSE271"))
            || !matches!(std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref(),Ok("control"|"compact"|"kind"|"both"))
            || std::env::var_os("OPENANI_PERF_PARTPACK385").is_some()
        {return 0;}
        match std::env::var("OPENANI_PERF_FACE_EMIT386").as_deref(){
            Ok("verify")=>3,
            Ok("fast") if std::env::var("OPENANI_PERF_FACE_EMIT386_PROMOTE").as_deref()==Ok("1")=>2,
            _=>0,
        }
    })
}

#[cfg(all(not(test),feature="room-dev"))]
fn face_emit378_mode(partpack:u8)->u8 {
    if partpack!=1{return 0;}
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        let mode=match std::env::var("OPENANI_QA_FACE_EMIT378").as_deref(){
            Ok("control")=>1,Ok("fast")=>2,Ok("verify")=>3,_=>0,
        };
        if mode!=0{
            assert!(std::env::var("OPENANI_QA_FIT_REPEAT377").as_deref()!=Ok("1")
                && std::env::var("OPENANI_QA_FIT_CONTACTS318").as_deref()!=Ok("1"),
                "ActorBundle379: FaceEmit378 incompatible with Repeat377/Fit318");
        }
        mode
    })
}
#[cfg(all(not(test),feature="room-dev"))]
fn face_emit378_witness(model:&Model,first:usize,check:&Model){
    let n=check.faces.len();let limit=first+n;
    assert_eq!(model.faces.len(),limit,"FACE_EMIT378 face count");
    assert_eq!(model.fragment_faces.len(),limit,"FACE_EMIT378 fragment count");
    assert_eq!(model.indexed.len(),limit,"FACE_EMIT378 index count");
    assert_eq!(model.surfaces.len(),limit,"FACE_EMIT378 surface count");
    let bits=|v:Vec3|v.to_array().map(f32::to_bits);
    for i in 0..n {
        let a=&model.faces[first+i];let b=&check.faces[i];
        assert_eq!(a.vertices.map(bits),b.vertices.map(bits),"FACE_EMIT378 position bits");
        assert!(a.color==b.color && a.target==b.target,"FACE_EMIT378 color/target");
        let a=&model.fragment_faces[first+i];let b=&check.fragment_faces[i];
        assert!(a.part==b.part && a.ids==b.ids && a.blend.is_none() && b.blend.is_none()
            && a.double_sided==b.double_sided && a.skin==b.skin && a.hair==b.hair,
            "FACE_EMIT378 material/slot/flags");
        assert_eq!(a.normals.map(bits),b.normals.map(bits),"FACE_EMIT378 normal bits");
        assert_eq!(model.indexed[first+i],check.indexed[i],"FACE_EMIT378 indices/order");
        match (model.surfaces[first+i],check.surfaces[i]){
            (None,None)=>(),
            (Some(a),Some(b))=>{
                assert!(a.gloss==b.gloss && a.source==b.source && a.texture==b.texture,
                    "FACE_EMIT378 texture");
                assert_eq!(a.uv.map(|p|[p.x.to_bits(),p.y.to_bits()]),
                    b.uv.map(|p|[p.x.to_bits(),p.y.to_bits()]),"FACE_EMIT378 UV bits");
            },
            _=>panic!("FACE_EMIT378 surface mismatch"),
        }
    }
    assert_eq!(model.soles.map(|v|v.map(f32::to_bits)),check.soles.map(|v|v.map(f32::to_bits)),
        "FACE_EMIT378 sole support");
}
#[cfg(all(not(test),feature="room-dev"))]
fn face_emit378_record(mode:u8,hybrid:bool,faces:usize,verified:bool){
    use std::sync::atomic::{AtomicU64,Ordering::Relaxed};
    static CALLS:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
    static FACES:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
    static VERIFIED:[AtomicU64;2]=[const{AtomicU64::new(0)};2];
    let k=usize::from(hybrid);
    let total=FACES[k].fetch_add(faces as u64,Relaxed)+faces as u64;
    let v=VERIFIED[k].fetch_add(if verified{faces as u64}else{0},Relaxed)
        + if verified{faces as u64}else{0};
    let c=CALLS[k].fetch_add(1,Relaxed)+1;
    if c==1 || c%120==0 {
        eprintln!("FACE_EMIT378 mode={mode} class={} eligible_runs={c} faces={total} verified={v}",
            ["full","hybrid"][k]);
    }
}

#[cfg(any(test,feature="room-dev"))]
fn pack494_actor_mode()->u8{
    #[cfg(not(test))]
    {match super::game::pack494_mode(){1=>6,3=>7,_=>0}}
    #[cfg(test)]
    {0}
}
#[cfg(any(test,feature="room-dev"))]
fn partpack_normal_mode385()->u8{
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    *MODE.get_or_init(||{
        if !cfg!(all(feature="room-dev",target_os="windows")) ||
            std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1") ||
            std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none() ||
            std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() ||
            !std::env::args_os().any(|v|v=="--game-room") ||
            !std::env::current_exe().ok().is_some_and(|e|e.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356")) ||
            std::env::vars_os().any(|(key,_)|key.to_str().is_some_and(|k|k.starts_with("OPENANI_QA_")&&k!="OPENANI_QA_AVATAR_REUSE271")) ||
            !matches!(std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref(),Ok("control"|"compact"|"kind"|"both"))
        {return 0;}
        // Verify mode=4 uses legacy0 as exact same-current reference. Fast
        // mode=5 is reserved for a later positive proof/paired candidate.
        match std::env::var("OPENANI_PERF_PARTPACK385").as_deref(){Ok("verify")=>4,Ok("fast") if std::env::var("OPENANI_PERF_PARTPACK385_PROMOTE").as_deref()==Ok("1")=>5,_=>0}
    })
}

// Resident source plan belongs to the immutable GPU resident asset generation;
// no raw references into mutable Rig survive a published pose.
pub(super) struct ResidentSource510{
    pub part:usize,pub indices:Arc<[u32]>,pub uv:Arc<[Pos2]>,targets:Arc<[Option<Target>]>,
    pub first_vertices:Arc<[u32]>,soles:[Vec<u32>;2],triangle_targets531:Option<Arc<[Option<Target>]>>,
}
impl ResidentSource510{
    fn new(part:usize,p:&Primitive,targets:&[Option<Target>])->Self{
        let mut seen=vec![false;p.positions.len()];let mut first=Vec::new();let mut soles=[Vec::new(),Vec::new()];
        let mut triangle_targets531=resident531_enabled().then(||Vec::with_capacity(p.indices.len()/3));
        for t in p.indices.chunks_exact(3){
            let target=triangle_target([t[0],t[1],t[2]].map(|i|targets[i as usize]));
            if let Some(v)=triangle_targets531.as_mut(){v.push(target);}
            if let Some(foot @ (Target::LeftFoot|Target::RightFoot))=target{
                soles[usize::from(foot==Target::RightFoot)].extend_from_slice(t);
            }
            for &i in t{if !seen[i as usize]{seen[i as usize]=true;first.push(i);}}
        }
        Self{part,indices:Arc::from(p.indices.as_slice()),uv:Arc::from(p.uv.as_slice()),
            targets:Arc::from(targets),first_vertices:Arc::from(first),soles,triangle_targets531:triangle_targets531.map(Arc::from)}
    }
    fn matches(&self,p:&Primitive,targets:&[Option<Target>])->bool{
        self.indices.as_ref()==p.indices.as_slice()&&self.targets.as_ref()==targets&&
            self.uv.len()==p.uv.len()&&self.uv.iter().zip(&p.uv).all(|(a,b)|a.x.to_bits()==b.x.to_bits()&&a.y.to_bits()==b.y.to_bits())
    }
}
struct ResidentContext510{
    anatomy:Option<super::stance::Body>,torso_box:Option<(Vec3,f32,f32,f32,f32,f32)>,
    chest:Option<Vec3>,permits_breast:bool,seat:bool,scale:f32,center:Vec3,state:Companion,
}
pub(super) struct ResidentDeferred510{
    pub first:usize,pub direct_start:u32,pub points_len:usize,pub source:Arc<ResidentSource510>,
    context:Arc<ResidentContext510>,pub(super) normals:Arc<[Vec3]>,color:Color32,
    texture:Option<(usize,Option<egui::TextureId>)>,double_sided:bool,pub(super) skin:bool,role:Role,
}
impl ResidentDeferred510{
    // Exact pure certified506 static-domain emitter. No Rig or live state;
    // current pose's original unique positions and captured classification.
    fn emit(&self,unique:&[Vec3])->Model{
        let points=&unique[self.direct_start as usize..self.direct_start as usize+self.points_len];
        let c=&self.context;let mut out=Model::default();
        for t in self.source.indices.chunks_exact(3){
            let [a,b,d]=[t[0] as usize,t[1] as usize,t[2] as usize];
            let target=triangle_target([self.source.targets[a],self.source.targets[b],self.source.targets[d]]);
            let vertices=[points[a],points[b],points[d]];
            out.fragment_faces.push(super::surface_gl::Face{part:self.source.part,ids:[a,b,d],blend:None,
                normals:[self.normals[a],self.normals[b],self.normals[d]],double_sided:self.double_sided,
                skin:self.skin,hair:self.role==Role::Hair});
            let back_tap=c.seat&&!matches!(self.role,Role::Hair)
                &&!target.is_some_and(|t|t.is_limb()||t==Target::Head)
                &&c.anatomy.is_some_and(|body|{
                    let p=(vertices[0]+vertices[1]+vertices[2])/(3.*c.scale)+c.center;
                    body.seat(p)
                });
            let target=back_tap.then_some(Target::Backside).or_else(||{
                if let Some(t)=target{
                    if t!=Target::Torso{
                        if matches!(t,Target::Breast{..})&&!c.permits_breast{return Some(Target::Torso);}
                        return c.state.permits_target(t).then_some(t);
                    }
                }
                if matches!(self.role,Role::Hair|Role::Stockings){return None;}
                let Some(body)=c.anatomy else{return target;};
                let p=(points[a]+points[b]+points[d])/(3.*c.scale)+c.center;
                if c.permits_breast{
                    if let (Some(center),Some((_,_,_,span,half_w,_)))=(c.chest,c.torso_box){
                        let d=p-center;let x=d.dot(body.side);let y=d.dot(body.up);
                        if d.dot(body.front)>0.06*span
                            &&(x/(0.78*half_w)).powi(2)+(y/(0.18*span)).powi(2)<1.
                        {return Some(Target::Breast{left:x>=0.});}
                    }
                }
                if let Some((hips_p,bottom_y,neck_y,_span,half_w,half_d))=c.torso_box{
                    let d=p-hips_p;let y=d.dot(body.up);
                    if target==Some(Target::Torso){return (y>=bottom_y).then_some(Target::Torso);}
                    if target.is_none()&&y>=bottom_y&&y<=neck_y&&d.dot(body.side).abs()<=half_w&&d.dot(body.front).abs()<=half_d{
                        return Some(Target::Torso);
                    }
                    return None;
                }
                let height=(p-body.center).dot(body.up)/body.length;
                target.filter(|_|height>=0.06)
            });
            out.indexed.push([self.direct_start+t[0],self.direct_start+t[1],self.direct_start+t[2]]);
            out.faces.push(Face{vertices,color:self.color,target});
            out.surfaces.push(self.texture.map(|(idx,texture)|Surface{
                gloss:[0;3],source:idx,texture,uv:[self.source.uv[a],self.source.uv[b],self.source.uv[d]],
            }));
        }
        out
    }
    fn emit_into531(&self,unique:&[Vec3],faces:&mut Vec<Face>,tags:&mut Vec<super::surface_gl::Face>,indexed:&mut Vec<[u32;3]>,surfaces:&mut Vec<Option<Surface>>){
        let points=&unique[self.direct_start as usize..self.direct_start as usize+self.points_len];
        let c=&self.context;let targets=self.source.triangle_targets531.as_ref().expect("531 immutable source targets");
        for (t,&source_target) in self.source.indices.chunks_exact(3).zip(targets.iter()){
            let [a,b,d]=[t[0] as usize,t[1] as usize,t[2] as usize];
            let target=source_target;
            let vertices=[points[a],points[b],points[d]];
            tags.push(super::surface_gl::Face{part:self.source.part,ids:[a,b,d],blend:None,
                normals:[self.normals[a],self.normals[b],self.normals[d]],double_sided:self.double_sided,
                skin:self.skin,hair:self.role==Role::Hair});
            let back_tap=c.seat&&!matches!(self.role,Role::Hair)
                &&!target.is_some_and(|t|t.is_limb()||t==Target::Head)
                &&c.anatomy.is_some_and(|body|{
                    let p=(vertices[0]+vertices[1]+vertices[2])/(3.*c.scale)+c.center;
                    body.seat(p)
                });
            let target=back_tap.then_some(Target::Backside).or_else(||{
                if let Some(t)=target{
                    if t!=Target::Torso{
                        if matches!(t,Target::Breast{..})&&!c.permits_breast{return Some(Target::Torso);}
                        return c.state.permits_target(t).then_some(t);
                    }
                }
                if matches!(self.role,Role::Hair|Role::Stockings){return None;}
                let Some(body)=c.anatomy else{return target;};
                let p=(points[a]+points[b]+points[d])/(3.*c.scale)+c.center;
                if c.permits_breast{
                    if let (Some(center),Some((_,_,_,span,half_w,_)))=(c.chest,c.torso_box){
                        let d=p-center;let x=d.dot(body.side);let y=d.dot(body.up);
                        if d.dot(body.front)>0.06*span
                            &&(x/(0.78*half_w)).powi(2)+(y/(0.18*span)).powi(2)<1.
                        {return Some(Target::Breast{left:x>=0.});}
                    }
                }
                if let Some((hips_p,bottom_y,neck_y,_span,half_w,half_d))=c.torso_box{
                    let d=p-hips_p;let y=d.dot(body.up);
                    if target==Some(Target::Torso){return (y>=bottom_y).then_some(Target::Torso);}
                    if target.is_none()&&y>=bottom_y&&y<=neck_y&&d.dot(body.side).abs()<=half_w&&d.dot(body.front).abs()<=half_d{
                        return Some(Target::Torso);
                    }
                    return None;
                }
                let height=(p-body.center).dot(body.up)/body.length;
                target.filter(|_|height>=0.06)
            });
            indexed.push([self.direct_start+t[0],self.direct_start+t[1],self.direct_start+t[2]]);
            faces.push(Face{vertices,color:self.color,target});
            surfaces.push(self.texture.map(|(idx,texture)|Surface{
                gloss:[0;3],source:idx,texture,uv:[self.source.uv[a],self.source.uv[b],self.source.uv[d]],
            }));
        }
    }
    pub(super) fn certified(&self,rig:&Rig)->bool{
        let Some(p)=rig.parts.get(self.source.part) else{return false;};
        let Some(assets)=rig.fragments.as_ref() else{return false;};
        self.source.matches(p,rig.hit_targets(p))&&self.color==p.color
            &&self.skin==(p.tags.role==Role::Skin||assets.skin_bias(self.source.part))
            &&self.normals.len()==self.points_len
    }
}
impl Model{
    // Populate full published pick model in ORIGINAL virtual source order.
    // Existing dynamic lanes aren't recomputed. All face-indexed ancillary
    // records are translated to the same source indices as stock.
    pub(super) fn materialize_resident510(&mut self)->bool{
        if self.resident510.is_empty(){return false;}
        let spans=std::mem::take(&mut self.resident510);
        let old_faces=std::mem::take(&mut self.faces);
        let old_tags=std::mem::take(&mut self.fragment_faces);
        let old_idx=std::mem::take(&mut self.indexed);
        let old_surfaces=std::mem::take(&mut self.surfaces);
        let n=old_faces.len();
        // The ordinary direct source guard maintains aligned arrays; props,
        // software lighting, atlas and dynamic/split resident parts excluded.
        assert_eq!(n,old_tags.len(),"RESIDENT510 source tags");
        assert_eq!(n,old_idx.len(),"RESIDENT510 source indices");
        assert_eq!(n,old_surfaces.len(),"RESIDENT510 source surfaces");
        assert!(self.lighting.is_empty()&&self.draw_faces.is_empty(),"RESIDENT510 unsupported legacy lanes");
        let total=n+spans.iter().map(|s|s.source.indices.len()/3).sum::<usize>();
        self.faces.reserve(total);self.fragment_faces.reserve(total);self.indexed.reserve(total);self.surfaces.reserve(total);
        let direct531=resident531_enabled()&&spans.iter().all(|s|s.source.triangle_targets531.as_ref()
            .is_some_and(|t|t.len()==s.source.indices.len()/3));
        let map_needed=!direct531||!self.nylon_faces.is_empty()||!self.grip_passthrough.is_empty()||!self.rear_faces.is_empty();
        let mut map=Vec::with_capacity(if map_needed{n}else{0});let mut next=spans.iter().peekable();
        for i in 0..=n{
            while next.peek().is_some_and(|s|s.first==i){
                let s=next.next().unwrap();
                if direct531{
                    s.emit_into531(&self.unique,&mut self.faces,&mut self.fragment_faces,&mut self.indexed,&mut self.surfaces);
                }else{
                    let emitted=s.emit(&self.unique);
                    self.faces.extend(emitted.faces);self.fragment_faces.extend(emitted.fragment_faces);
                    self.indexed.extend(emitted.indexed);self.surfaces.extend(emitted.surfaces);
                }
            }
            if i<n{if map_needed{map.push(self.faces.len());}self.faces.push(old_faces[i]);self.fragment_faces.push(old_tags[i]);
                self.indexed.push(old_idx[i]);self.surfaces.push(old_surfaces[i]);}
        }
        assert!(next.next().is_none()&&self.faces.len()==total,"RESIDENT510 invalid virtual span");
        if direct531{static FIRST531:std::sync::OnceLock<()>=std::sync::OnceLock::new();FIRST531.get_or_init(||eprintln!("RESIDENT531 MATERIALIZED direct_into=true faces={total} omitted={} original_order=true static_targets=true map_needed={map_needed}",total-n));}
        self.nylon_faces=std::mem::take(&mut self.nylon_faces).into_iter().map(|(i,v)|(map[i],v)).collect();
        self.grip_passthrough=std::mem::take(&mut self.grip_passthrough).into_iter().map(|i|map[i]).collect();
        for i in &mut self.rear_faces{*i=map[*i];}
        static FIRST:std::sync::OnceLock<()>=std::sync::OnceLock::new();
        FIRST.get_or_init(||eprintln!("RESIDENT510 MATERIALIZED faces={} omitted={} same_published_pose=true no_physics=true",total,total-n));
        true
    }
    pub(super) fn fallback_faces510(&self)->Option<Vec<Face>>{
        if self.resident510.is_empty(){return None;}
        let mut all=Vec::with_capacity(self.faces.len()+self.resident510.iter().map(|s|s.source.indices.len()/3).sum::<usize>());
        let mut next=self.resident510.iter().peekable();
        for i in 0..=self.faces.len(){
            while next.peek().is_some_and(|s|s.first==i){all.extend(next.next().unwrap().emit(&self.unique).faces);}
            if i<self.faces.len(){all.push(self.faces[i]);}
        }
        assert!(next.next().is_none());Some(all)
    }
}
