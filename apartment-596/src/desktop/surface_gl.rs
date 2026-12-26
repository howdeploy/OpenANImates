//! Shading data for the desktop GL pass. All images use glTF's upper-left UV origin.
use eframe::{egui,glow::{self,HasContext}};
use glam::{Mat4,Quat,Vec2,Vec3};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashMap,path::Path,sync::{Arc,Mutex,Weak}};
use super::{scene::{Model,Projected,View},rig::{decode_image, gpu_skin, Rig}};
#[path = "surface_skin.rs"]
mod skin;
#[path="surface_post.rs"]
mod post;

#[derive(Clone,Copy,Deserialize)]
struct TextureRef { index:usize }
#[derive(Clone,Deserialize)]
#[serde(default,rename_all="camelCase")]
struct Layer {
    texture:Option<TextureRef>,mask:Option<TextureRef>,intensity:f32,tint:[f32;3],
    base_mix:f32,bright_cutoff:f32,mask_range:[f32;2],invert_mask:bool,
}
impl Default for Layer {fn default()->Self{Self{texture:None,mask:None,intensity:1.,tint:[1.;3],base_mix:0.,bright_cutoff:0.,mask_range:[0.,1.],invert_mask:false}}}
#[derive(Default,Clone,Deserialize)]
#[serde(default)]
struct Outline {width:f32,color:[f32;3]}
#[derive(Clone,Deserialize)]
#[serde(default,rename_all="camelCase")]
struct FaceShadow {texture:Option<TextureRef>,mask:Option<TextureRef>,offset:f32,threshold:f32,softness:f32,strength:f32,replace_geometry:bool}
impl Default for FaceShadow {fn default()->Self{Self{texture:None,mask:None,offset:0.,threshold:0.,softness:0.05,strength:1.,replace_geometry:false}}}
#[derive(Clone,Deserialize)]
#[serde(default,rename_all="camelCase")]
struct Skin {scatter_color:[f32;3],diffusion:f32,rim_color:[f32;3],rim_intensity:f32,rim_threshold:f32,rim_softness:f32,rim_base_mix:f32,outline_color:Option<[f32;3]>,face_shadow:FaceShadow}
impl Default for Skin {fn default()->Self{Self{scatter_color:[1.;3],diffusion:0.,rim_color:[1.;3],rim_intensity:0.,rim_threshold:0.65,rim_softness:0.1,rim_base_mix:0.,outline_color:None,face_shadow:FaceShadow::default()}}}
#[derive(Clone,Deserialize)]
#[serde(default,rename_all="camelCase")]
struct Toon {
    shadow_color:[f32;3],threshold:f32,softness:f32,additive_matcap:Layer,shadow_matcap:Layer,alpha_matcap:Layer,outline:Outline,skin:Option<Skin>,
    self_shadow_strength: f32,
    shadow_value: f32,
    /// How much of the surface's own colour its highlight takes, 0..1.
    specular_base_mix: Option<f32>,
}
impl Default for Toon {fn default()->Self{Self{shadow_color:[0.68,0.7,0.76],threshold:0.42,softness:0.16,additive_matcap:Default::default(),shadow_matcap:Default::default(),alpha_matcap:Default::default(),outline:Default::default(),skin:None,self_shadow_strength:1.,shadow_value:1.,specular_base_mix:None}}}

#[derive(Clone,Copy)]
struct MapRef {image:usize,sampler:usize}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum MaterialArchetype {
    Highlight,
    FaceSkin,
    BodySkin,
    Hair,
    Eye,
    SheerNylon,
    #[default]
    Cloth,
}

fn classify_material_archetype(
    name: Option<&str>,
    hair: bool,
    nylon: bool,
    skirt: bool,
    cheeks: bool,
    unlit: bool,
    is_blend: bool,
    has_skin_diffusion: bool,
) -> MaterialArchetype {
    if nylon {
        return MaterialArchetype::SheerNylon;
    }
    let raw = name.unwrap_or("");
    let low = raw.to_ascii_lowercase();
    let has_any = |kws: &[&str]| kws.iter().any(|kw| low.contains(kw) || raw.contains(kw));
    if unlit || has_any(&["highlight", "目光", "目影", "shine", "glint", "glass", "lens"]) {
        return MaterialArchetype::Highlight;
    }
    if has_any(&[
        "eye", "iris", "pupil", "sclera", "lash", "brow", "cornea", "tear",
        "mouth", "tongue", "teeth", "tooth", "teetrh", "lip", "blush", "cheek",
        "目", "瞳", "睫", "眉", "口", "舌", "齿", "歯", "白目", "颜2", "顔2",
    ]) {
        return MaterialArchetype::Eye;
    }
    if cheeks || (!hair && has_any(&["face", "head", "颜", "顔"])) {
        return MaterialArchetype::FaceSkin;
    }
    if hair || has_any(&["hair", "bang", "fringe", "ponytail", "twintail", "ear", "髮", "髪", "耳"]) {
        return MaterialArchetype::Hair;
    }
    if is_blend {
        return MaterialArchetype::Highlight;
    }
    if has_any(&["pantyhose", "stocking", "tights", "nylon", "sheer", "タイツ", "ストッキング", "袜"]) {
        return MaterialArchetype::SheerNylon;
    }
    if skirt
        || raw == "体2"
        || has_any(&[
            "metal", "mecha", "armor", "plate", "spike", "skirt", "coat", "shirt",
            "shoe", "boot", "glove", "cloth", "dress", "jacket", "vest", "sweater",
            "ribbon", "bow", "tie", "belt", "发饰", "裙", "衣", "服", "靴",
        ])
    {
        return MaterialArchetype::Cloth;
    }
    if has_skin_diffusion
        || raw == "体"
        || has_any(&["skin", "body", "nail", "neck", "torso", "nipple", "areola", "肌", "皮", "素体", "身体"])
    {
        return MaterialArchetype::BodySkin;
    }
    MaterialArchetype::Cloth
}

fn preset_toon_and_profile(
    preset: crate::profile::ShaderPreset,
    archetype: MaterialArchetype,
    orig_toon: Option<&Toon>,
    orig_profile: Option<SurfaceProfile>,
) -> (Option<Toon>, Option<SurfaceProfile>) {
    use crate::profile::ShaderPreset;
    if preset == ShaderPreset::Model || archetype == MaterialArchetype::Highlight {
        return (orig_toon.cloned(), orig_profile);
    }
    let mut base = orig_toon.cloned().unwrap_or_default();
    let orig_face_shadow = orig_toon
        .and_then(|t| t.skin.as_ref())
        .map(|s| s.face_shadow.clone())
        .unwrap_or_default();
    let keep_zero_outline = orig_toon.is_some_and(|t| t.outline.width <= 1e-4);
    let outline_for = |w: f32, color: [f32; 3]| {
        if keep_zero_outline {
            Outline { width: 0.0, color: [0.0; 3] }
        } else {
            Outline { width: w, color }
        }
    };
    match preset {
        ShaderPreset::Model => unreachable!(),
        ShaderPreset::SoftRim => match archetype {
            MaterialArchetype::Highlight => (orig_toon.cloned(), orig_profile),
            MaterialArchetype::Eye => {
                base.shadow_color = [1.0, 0.90, 0.90];
                base.threshold = 0.0;
                base.softness = 0.05;
                base.self_shadow_strength = 0.0;
                base.shadow_value = 0.88;
                base.specular_base_mix = Some(1.0);
                base.outline = Outline { width: 0.0, color: [0.0; 3] };
                base.skin = None;
                let prof = SurfaceProfile {
                    shadow_strength: 1.0,
                    saturation: 0.20,
                    rim_width: 0.15,
                    rim_bias: 0.061,
                    rim_spread: 0.10,
                    rim_intensity: 0.0,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_base_mix: 0.50,
                    rim_masked: false,
                };
                (Some(base), Some(prof))
            }
            MaterialArchetype::FaceSkin => {
                base.shadow_color = [1.0, 0.86, 0.81];
                base.threshold = -0.28;
                base.softness = 0.56;
                base.self_shadow_strength = 0.0;
                base.shadow_value = 0.84;
                base.specular_base_mix = Some(1.0);
                base.outline = outline_for(0.30, [0.40, 0.20, 0.20]);
                base.skin = Some(Skin {
                    scatter_color: [1.0, 0.82, 0.72],
                    diffusion: 0.22,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_intensity: 0.25,
                    rim_threshold: 0.70,
                    rim_softness: 0.02,
                    rim_base_mix: 0.50,
                    outline_color: Some([0.40, 0.20, 0.20]),
                    face_shadow: orig_face_shadow,
                });
                let prof = SurfaceProfile {
                    shadow_strength: 1.0,
                    saturation: 0.20,
                    rim_width: 0.50,
                    rim_bias: 0.061,
                    rim_spread: 0.10,
                    rim_intensity: 0.25,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_base_mix: 0.50,
                    rim_masked: false,
                };
                (Some(base), Some(prof))
            }
            MaterialArchetype::BodySkin => {
                base.shadow_color = [1.0, 0.86, 0.81];
                base.threshold = 0.18;
                base.softness = 0.40;
                base.self_shadow_strength = 0.65;
                base.shadow_value = 0.84;
                base.specular_base_mix = Some(1.0);
                base.outline = outline_for(0.38, [0.40, 0.20, 0.20]);
                base.skin = Some(Skin {
                    scatter_color: [1.0, 0.82, 0.72],
                    diffusion: 0.30,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_intensity: 0.25,
                    rim_threshold: 0.70,
                    rim_softness: 0.02,
                    rim_base_mix: 0.50,
                    outline_color: Some([0.40, 0.20, 0.20]),
                    face_shadow: FaceShadow::default(),
                });
                let prof = SurfaceProfile {
                    shadow_strength: 1.0,
                    saturation: 0.20,
                    rim_width: 0.15,
                    rim_bias: 0.0,
                    rim_spread: 0.10,
                    rim_intensity: 0.25,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_base_mix: 0.50,
                    rim_masked: false,
                };
                (Some(base), Some(prof))
            }
            MaterialArchetype::Hair => {
                base.shadow_color = [0.94, 0.94, 0.94];
                base.threshold = 0.05;
                base.softness = 0.24;
                base.self_shadow_strength = 0.72;
                base.shadow_value = 0.78;
                base.specular_base_mix = Some(0.856);
                base.outline = outline_for(0.375, [0.38, 0.40, 0.46]);
                base.skin = Some(Skin {
                    scatter_color: [1.0; 3],
                    diffusion: 0.0,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_intensity: 0.25,
                    rim_threshold: 0.70,
                    rim_softness: 0.02,
                    rim_base_mix: 0.50,
                    outline_color: None,
                    face_shadow: FaceShadow::default(),
                });
                let prof = SurfaceProfile {
                    shadow_strength: 0.672,
                    saturation: 0.20,
                    rim_width: 0.50,
                    rim_bias: 0.0,
                    rim_spread: 0.10,
                    rim_intensity: 0.25,
                    rim_color: [1.0, 1.0, 1.0],
                    rim_base_mix: 0.50,
                    rim_masked: false,
                };
                (Some(base), Some(prof))
            }
            MaterialArchetype::SheerNylon | MaterialArchetype::Cloth => {
                let is_sheer = archetype == MaterialArchetype::SheerNylon;
                base.shadow_color = [0.96, 0.96, 0.99];
                base.threshold = 0.02;
                base.softness = 0.24;
                base.self_shadow_strength = 0.8125;
                base.shadow_value = 0.78;
                base.specular_base_mix = Some(0.50);
                base.outline = outline_for(if is_sheer { 0.36 } else { 0.46 }, [0.36, 0.38, 0.45]);
                base.skin = Some(Skin {
                    scatter_color: [1.0; 3],
                    diffusion: 0.0,
                    rim_color: [0.82, 0.84, 1.0],
                    rim_intensity: 0.30,
                    rim_threshold: 0.70,
                    rim_softness: 0.02,
                    rim_base_mix: 0.34,
                    outline_color: None,
                    face_shadow: FaceShadow::default(),
                });
                let prof = SurfaceProfile {
                    shadow_strength: 1.0,
                    saturation: 0.20,
                    rim_width: 0.195,
                    rim_bias: -0.20,
                    rim_spread: 0.155,
                    rim_intensity: 0.32,
                    rim_color: [0.82, 0.84, 1.0],
                    rim_base_mix: 0.34,
                    rim_masked: false,
                };
                (Some(base), Some(prof))
            }
        },
        ShaderPreset::CrispCel => match archetype {
            MaterialArchetype::Highlight => (orig_toon.cloned(), orig_profile),
            MaterialArchetype::Eye => {
                base.shadow_color = [0.96, 0.94, 0.96];
                base.threshold = 0.0;
                base.softness = 0.04;
                base.self_shadow_strength = 0.0;
                base.shadow_value = 0.92;
                base.specular_base_mix = Some(1.0);
                base.outline = Outline { width: 0.0, color: [0.0; 3] };
                base.skin = None;
                (Some(base), None)
            }
            MaterialArchetype::FaceSkin => {
                base.shadow_color = [1.0, 0.88, 0.84];
                base.threshold = -0.18;
                base.softness = 0.26;
                base.self_shadow_strength = 0.0;
                base.shadow_value = 0.88;
                base.specular_base_mix = Some(1.0);
                base.outline = outline_for(0.24, [0.24, 0.18, 0.20]);
                base.skin = Some(Skin {
                    scatter_color: [1.0, 0.84, 0.76],
                    diffusion: 0.16,
                    rim_color: [1.0, 0.96, 0.94],
                    rim_intensity: 0.16,
                    rim_threshold: 0.76,
                    rim_softness: 0.03,
                    rim_base_mix: 0.35,
                    outline_color: Some([0.24, 0.18, 0.20]),
                    face_shadow: orig_face_shadow,
                });
                (Some(base), None)
            }
            MaterialArchetype::BodySkin => {
                base.shadow_color = [0.98, 0.86, 0.82];
                base.threshold = 0.16;
                base.softness = 0.12;
                base.self_shadow_strength = 0.62;
                base.shadow_value = 0.85;
                base.specular_base_mix = Some(1.0);
                base.outline = outline_for(0.30, [0.24, 0.18, 0.20]);
                base.skin = Some(Skin {
                    scatter_color: [1.0, 0.84, 0.76],
                    diffusion: 0.16,
                    rim_color: [1.0, 0.95, 0.92],
                    rim_intensity: 0.18,
                    rim_threshold: 0.76,
                    rim_softness: 0.03,
                    rim_base_mix: 0.35,
                    outline_color: Some([0.24, 0.18, 0.20]),
                    face_shadow: FaceShadow::default(),
                });
                (Some(base), None)
            }
            MaterialArchetype::Hair => {
                base.shadow_color = [0.90, 0.90, 0.96];
                base.threshold = 0.12;
                base.softness = 0.08;
                base.self_shadow_strength = 0.72;
                base.shadow_value = 0.80;
                base.specular_base_mix = Some(0.75);
                base.outline = outline_for(0.32, [0.18, 0.18, 0.24]);
                base.skin = Some(Skin {
                    scatter_color: [1.0; 3],
                    diffusion: 0.0,
                    rim_color: [0.95, 0.96, 1.0],
                    rim_intensity: 0.18,
                    rim_threshold: 0.76,
                    rim_softness: 0.03,
                    rim_base_mix: 0.45,
                    outline_color: None,
                    face_shadow: FaceShadow::default(),
                });
                (Some(base), None)
            }
            MaterialArchetype::SheerNylon | MaterialArchetype::Cloth => {
                let is_sheer = archetype == MaterialArchetype::SheerNylon;
                base.shadow_color = [0.90, 0.91, 0.97];
                base.threshold = 0.14;
                base.softness = 0.07;
                base.self_shadow_strength = 0.78;
                base.shadow_value = 0.78;
                base.specular_base_mix = Some(0.50);
                base.outline = outline_for(if is_sheer { 0.30 } else { 0.36 }, [0.18, 0.18, 0.24]);
                base.skin = Some(Skin {
                    scatter_color: [1.0; 3],
                    diffusion: 0.0,
                    rim_color: [0.88, 0.90, 1.0],
                    rim_intensity: 0.18,
                    rim_threshold: 0.76,
                    rim_softness: 0.03,
                    rim_base_mix: 0.35,
                    outline_color: None,
                    face_shadow: FaceShadow::default(),
                });
                (Some(base), None)
            }
        },
    }
}

#[derive(Clone,Copy,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct SurfaceProfile {
    shadow_strength:f32, saturation:f32, rim_width:f32, rim_bias:f32, rim_spread:f32,
    rim_intensity:f32, rim_color:[f32;3], rim_base_mix:f32,
    /// The rim light keeps to the mask of the additive MatCap layer.
    #[serde(default)] rim_masked:bool,
}
pub(super) fn surface_profile(dir:&Path)->Result<HashMap<String,SurfaceProfile>,String>{
    let name = if dir.join("surface.json").is_file() {
        "surface.json"
    } else if dir.join("ani-surface.json").is_file() {
        "ani-surface.json"
    } else {
        return Ok(HashMap::new());
    };
    serde_json::from_slice(&super::rig::uri_bytes(dir, name, 1024*1024)?)
        .map_err(|e| format!("Параметры материалов ({name}): {e}"))
}
#[derive(Clone,Copy,Deserialize,Default)]
#[serde(rename_all="lowercase")]
enum LightSpace { #[default] View, World }
#[derive(Clone,Copy,Deserialize)]
struct PointLight{position:[f32;3],color:[f32;3],intensity:f32,range:f32}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShadowLight {
    view_direction: [f32; 3],
    radius: f32,
}
#[derive(Clone,Copy,Deserialize)]
#[serde(default)]
struct Bloom{threshold:f32,intensity:f32,tint:[f32;3],iterations:u8,#[serde(rename="saturationBoost")] saturation_boost:Option<f32>}
impl Default for Bloom{fn default()->Self{Self{threshold:1.,intensity:0.,tint:[1.;3],iterations:3,saturation_boost:None}}}
#[derive(Clone,Copy,Deserialize)]
#[serde(default,rename_all="camelCase")]
struct Style{
    base_gain:f32,additional_gain:f32,additional_tint:[f32;3],shadow_strength:f32,shadow_tint:[f32;3],
    rim_gain:f32,rim_tint:[f32;3],rim_mask:f32,outline_width:f32,bloom:Bloom
}
impl Default for Style{fn default()->Self{Self{base_gain:1.,additional_gain:1.,additional_tint:[1.;3],shadow_strength:1.,shadow_tint:[1.;3],rim_gain:1.,rim_tint:[1.;3],rim_mask:1.,outline_width:1.,bloom:Bloom::default()}}}
#[derive(Clone,Copy,Deserialize)]
#[serde(default,rename_all="camelCase")]
pub(super) struct Light {
    direction:[f32;3],color:[f32;3],intensity:f32,additional_intensity:f32,ambient:[f32;3],space:LightSpace,point:Option<PointLight>,style:Option<Style>,
    self_shadow: Option<ShadowLight>,
    /// True when light direction is already expressed in normalized character space (e.g. synthesized VRM/GLB default).
    #[serde(skip)]
    normalized: bool,
}
impl Default for Light {
    fn default()->Self{Self{direction:[-0.4,0.7,0.8],color:[1.;3],intensity:0.31,additional_intensity:0.,ambient:[0.69;3],space:LightSpace::View,point:None,style:None,self_shadow:None,normalized:false}}
}
impl Light {
    pub fn from_document(doc: &gltf::Document)->Result<Option<Self>,String>{
        let value=super::wardrobe::extras(&doc.as_json().extras)?;
        let Some(data)=value.pointer("/openanimates/lighting") else{
            // Give any VRM (0.x or 1.0) or skinned external GLB without custom scene lighting
            // the same front-top key light, 35°/-15° soft self-shadowing, crisp outlines, and
            // warm bloom profile as Ani (matching AniSoftLighting.cs + ani-01.glb).
            let is_vrm = doc.extension_value("VRM").is_some() || doc.extension_value("VRMC_vrm").is_some();
            if is_vrm || doc.skins().next().is_some() {
                return Ok(Some(Self {
                    direction: [0.413, 0.549, 0.727],
                    color: [1.0, 0.988, 0.973],
                    intensity: 1.0,
                    additional_intensity: 0.0,
                    ambient: [0.180, 0.226, 0.307],
                    space: LightSpace::World,
                    point: None,
                    style: Some(Style {
                        base_gain: 1.04,
                        additional_gain: 0.0,
                        additional_tint: [1.0, 1.0, 1.0],
                        shadow_strength: 1.35,
                        shadow_tint: [0.857, 0.825, 1.0],
                        rim_gain: 1.85,
                        rim_tint: [0.880, 0.816, 1.0],
                        rim_mask: 0.434,
                        outline_width: 1.40,
                        bloom: Bloom {
                            threshold: 0.88,
                            intensity: 0.75,
                            tint: [1.0, 0.86, 0.74],
                            iterations: 5,
                            saturation_boost: Some(1.0),
                        },
                    }),
                    self_shadow: Some(ShadowLight {
                        view_direction: [0.212, 0.574, 0.791],
                        radius: 4.0,
                    }),
                    normalized: true,
                }));
            }
            return Ok(None);
        };
        let mut light:Self=serde_json::from_value(data.clone()).map_err(|_|"Неверные поля освещения сцены")?;
        if Vec3::from(light.direction).try_normalize().is_none() ||
            light.self_shadow.is_some_and(|shadow| {
                Vec3::from(shadow.view_direction).try_normalize().is_none()
                    || !(0.0..=16.0).contains(&shadow.radius)
            }) ||
            !light.color.iter().chain(&light.ambient).chain([&light.intensity,&light.additional_intensity]).all(|v|v.is_finite()&&*v>=0.) ||
            light.point.is_some_and(|p|!Vec3::from(p.position).is_finite()||p.range<=0.||!p.range.is_finite()||!p.color.iter().chain([&p.intensity]).all(|v|v.is_finite()&&*v>=0.)){
            return Err("Неверное направление или интенсивность освещения".into());
        }
        // The Ani export includes the room's original accent even when its runtime disables it.
        if doc.materials().any(|m| super::material::ani_face(m.name())) {
            light.point = None;
            // Ani's URP asset uses per-vertex additional lights. Its recovered character
            // forward pass only has an additional-lights variant for per-pixel lighting.
            light.additional_intensity = 0.;
            if let Some(style) = &mut light.style { style.bloom.saturation_boost.get_or_insert(1.); }
        }
        Ok(Some(light))
    }
    fn with_user(mut self, cfg: crate::profile::LightingSettings) -> Self {
        match cfg.shader_preset {
            crate::profile::ShaderPreset::Model => {}
            crate::profile::ShaderPreset::SoftRim => {
                self.color = [1.0, 0.988, 0.973];
                self.intensity = 1.0;
                self.ambient = [0.180, 0.226, 0.307];
                self.style = Some(Style {
                    base_gain: 1.04,
                    additional_gain: 0.0,
                    additional_tint: [1.0, 1.0, 1.0],
                    shadow_strength: 1.35,
                    shadow_tint: [0.857, 0.825, 1.0],
                    rim_gain: 1.85,
                    rim_tint: [0.880, 0.816, 1.0],
                    rim_mask: 0.434,
                    outline_width: 1.40,
                    bloom: Bloom {
                        threshold: 0.88,
                        intensity: 0.75,
                        tint: [1.0, 0.86, 0.74],
                        iterations: 5,
                        saturation_boost: Some(1.0),
                    },
                });
                if self.self_shadow.is_none() {
                    self.self_shadow = Some(ShadowLight {
                        view_direction: [0.212, 0.574, 0.791],
                        radius: 4.0,
                    });
                }
            }
            crate::profile::ShaderPreset::CrispCel => {
                self.color = [1.0, 0.992, 0.985];
                self.intensity = 0.98;
                self.ambient = [0.20, 0.22, 0.28];
                self.style = Some(Style {
                    base_gain: 1.02,
                    additional_gain: 0.0,
                    additional_tint: [1.0, 1.0, 1.0],
                    shadow_strength: 1.25,
                    shadow_tint: [0.88, 0.89, 0.98],
                    rim_gain: 1.15,
                    rim_tint: [0.94, 0.95, 1.0],
                    rim_mask: 0.40,
                    outline_width: 1.10,
                    bloom: Bloom {
                        threshold: 0.93,
                        intensity: 0.28,
                        tint: [1.0, 0.95, 0.90],
                        iterations: 4,
                        saturation_boost: Some(1.0),
                    },
                });
                if self.self_shadow.is_none() {
                    self.self_shadow = Some(ShadowLight {
                        view_direction: [0.212, 0.574, 0.791],
                        radius: 2.8,
                    });
                }
            }
        }
        if !cfg.custom {
            return self;
        }
        let az = cfg.azimuth.clamp(-180.0, 180.0).to_radians();
        let el = cfg.elevation.clamp(-45.0, 85.0).to_radians();
        let dir = Vec3::new(el.cos() * az.sin(), el.sin(), el.cos() * az.cos())
            .try_normalize()
            .unwrap_or(Vec3::new(0.413, 0.549, 0.727));
        self.direction = dir.to_array();
        self.space = LightSpace::View;
        self.intensity = (self.intensity * cfg.intensity.clamp(0.2, 2.0)).max(0.05);
        let amb = cfg.ambient.clamp(0.2, 2.0);
        self.ambient = [
            (self.ambient[0] * amb).min(1.5),
            (self.ambient[1] * amb).min(1.5),
            (self.ambient[2] * amb).min(1.5),
        ];
        let sh_str = cfg.shadow_strength.clamp(0.0, 2.0);
        let sh_soft = cfg.shadow_softness.clamp(0.25, 2.5);
        let rim = cfg.rim_intensity.clamp(0.0, 2.0);
        if let Some(style) = &mut self.style {
            style.shadow_strength = (style.shadow_strength * sh_str).clamp(0.0, 3.0);
            style.rim_gain = (style.rim_gain * rim).clamp(0.0, 4.0);
        }
        let base_rad = self.self_shadow.map_or(4.0, |s| s.radius);
        self.self_shadow = Some(ShadowLight {
            view_direction: dir.to_array(),
            radius: (base_rad * sh_soft).clamp(0.5, 12.0),
        });
        self
    }
}
#[derive(Default)]
pub(super) struct Material {
    archetype: MaterialArchetype,
    profile:Option<SurfaceProfile>, cheeks:bool,
    maps:[Option<MapRef>;13],
    uv:[Vec<Vec2>;5], // Mesh masks, AO, specular, specular color and tangent-space normal UVs.
    toon:Option<Toon>,spec:[f32;3],power:f32,ao:f32,alpha:f32,cutoff:f32,
    mode:u8,double:bool,unlit:bool,hair:bool,nylon:bool,normal_scale:f32,
    /// True when toon parameters came from authored `/extras/openanimates/toon` (not synthesized VRM MToon).
    authored_toon:bool,
    /// The hair's own colour is gold: a dye is corrected for it.
    gold:bool,
    /// The colour of the material itself (sRGB).
    base:[f32;3],
    emissive:[f32;4],
    outline_mix:f32,
    skin_depth_bias:bool,
    blend_order:i32,
}
impl Material {
    /// Clone this real skin material into an opaque untextured inner-leg skin material
    /// that preserves the model's exact toon/skin shader, shadow color, scatter, and rim light.
    pub fn clone_as_inner_skin(&self, skin_color: [f32; 3], vertex_count: usize) -> Self {
        let mut out = Self {
            archetype: MaterialArchetype::BodySkin,
            profile: self.profile,
            cheeks: false,
            maps: [None; 13],
            uv: std::array::from_fn(|_| Vec::new()),
            toon: self.toon.clone(),
            spec: self.spec,
            power: self.power,
            ao: 0.0,
            alpha: 1.0,
            cutoff: 0.5,
            mode: 0,
            double: false,
            unlit: self.unlit,
            hair: false,
            nylon: false,
            normal_scale: 1.0,
            authored_toon: self.authored_toon,
            gold: false,
            base: skin_color,
            emissive: [0.0; 4],
            outline_mix: self.outline_mix,
            skin_depth_bias: true,
            blend_order: 0,
        };
        let _ = vertex_count;
        out.maps[0] = None;
        out
    }

    /// Sample the median skin albedo (sRGB 0..1) from this material's base texture using its mesh UVs.
    pub fn sample_skin_color(
        &self,
        images: &HashMap<usize, image::RgbaImage>,
        uv: &[egui::Pos2],
        indices: &[u32],
    ) -> Option<[f32; 3]> {
        let img = self.maps[0].and_then(|m| images.get(&m.image));
        let Some(img) = img else {
            let [r, g, b] = self.base;
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            return (luma > 0.20 && luma < 0.97 && r >= b * 0.95).then_some(self.base);
        };
        let (w, h) = (img.width(), img.height());
        if w == 0 || h == 0 || uv.is_empty() || indices.is_empty() {
            return None;
        }
        let step = (indices.len() / 256).max(1);
        let (mut rs, mut gs, mut bs) = (Vec::new(), Vec::new(), Vec::new());
        for &idx in indices.iter().step_by(step) {
            let Some(&p) = uv.get(idx as usize) else { continue };
            if !p.x.is_finite() || !p.y.is_finite() {
                continue;
            }
            let u = p.x.rem_euclid(1.0);
            let v = p.y.rem_euclid(1.0);
            let px = ((u * w as f32).floor() as u32).min(w - 1);
            let py = ((v * h as f32).floor() as u32).min(h - 1);
            let [pr, pg, pb, pa] = img.get_pixel(px, py).0;
            if pa < 200 {
                continue;
            }
            let r = (pr as f32 / 255.0) * self.base[0];
            let g = (pg as f32 / 255.0) * self.base[1];
            let b = (pb as f32 / 255.0) * self.base[2];
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            // Skip dark lines/pupils/clothing shadows and pure-white sclera highlights.
            if luma >= 0.22 && luma <= 0.96 && r >= b * 0.96 {
                rs.push(r);
                gs.push(g);
                bs.push(b);
            }
        }
        if rs.len() < 8 {
            return None;
        }
        rs.sort_by(f32::total_cmp);
        gs.sort_by(f32::total_cmp);
        bs.sort_by(f32::total_cmp);
        let m = rs.len() / 2;
        Some([rs[m], gs[m], bs[m]])
    }
}
pub(super) struct Assets {
    materials:Vec<Material>,
    packed_uv344:std::sync::OnceLock<Vec<Vec<[[f32;2];5]>>>,
    #[cfg(any(test,feature="room-dev"))]
    partpack368:Mutex<HashMap<usize,Arc<PartPlan368>>>,
    images:Mutex<Option<HashMap<usize,image::RgbaImage>>>,
    pub max_side:u32,
    light:Option<Light>,
}
impl Assets {
    pub fn normalize_light(&mut self,basis:Mat4,center:Vec3,scale:f32){
        if let Some(l)=&mut self.light{
            if matches!(l.space,LightSpace::World) && !l.normalized{
                l.direction=basis.transform_vector3(Vec3::from(l.direction)).normalize().to_array();
                if let Some(p)=&mut l.point{
                    p.position=((basis.transform_point3(Vec3::from(p.position))-center)*scale).to_array();
                    p.range*=scale;
                }
            }
        }
    }
    fn packed_uv344(&self)->&Vec<Vec<[[f32;2];5]>> {
        self.packed_uv344.get_or_init(||{
            let lengths:Vec<usize>=self.materials.iter().map(|m|m.uv.iter().map(|u|u.len()).max().unwrap_or(0)).collect();
            let n=lengths.iter().fold(0_usize,|a,&b|a.saturating_add(b));
            if n>1_000_000 {return Vec::new();}
            let cache:Vec<Vec<[[f32;2];5]>>=self.materials.iter().zip(lengths)
                .map(|(m,len)|(0..len).map(|i|m.uv.each_ref().map(|ch|ch.get(i).copied().unwrap_or(Vec2::ZERO).to_array())).collect())
                .collect();
            eprintln!("UVCACHE344 built entries={n} bytes={}",n*std::mem::size_of::<[[f32;2];5]>());
            cache
        })
    }
    pub fn double_sided(&self, part:usize)->bool { self.materials[part].double }
    pub fn skin_bias(&self, part:usize)->bool { self.materials.get(part).is_some_and(|m| m.skin_depth_bias) }
    pub(super) fn skin_uvs(&self, part: usize) -> Option<&[Vec<Vec2>; 5]> {
        self.materials.get(part).filter(|m| m.mode != 2 && !m.nylon).map(|m| &m.uv)
    }
    /// Whether the package carries the scene light its shadow map is cast from.
    pub fn lit(&self)->bool { self.light.is_some() }
    pub(super) fn new(materials:Vec<Material>,images:HashMap<usize,image::RgbaImage>,light:Option<Light>)->Self{
        let max_side=images.values().map(|i|i.width().max(i.height())).max().unwrap_or(0);
        Self{materials,packed_uv344:std::sync::OnceLock::new(),
            #[cfg(any(test,feature="room-dev"))] partpack368:Mutex::default(),
            images:Mutex::new(Some(images)),max_side,light}
    }
}

/// Convert a glTF linear channel (0..1) to sRGB for the fragment shader's sRGB lighting pipeline.
pub(super) fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Reject color/albedo maps mistakenly wired into `normalTexture` (common in MMD->VRM exports).
/// A real tangent-space normal map is strongly blue-dominant (+Z > 0.5 across nearly all texels).
fn looks_like_normal_map(img: &image::RgbaImage) -> bool {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return false;
    }
    let cols = w.min(8);
    let rows = h.min(8);
    let mut count = 0u32;
    let mut b_sum = 0u32;
    let mut b_pos = 0u32;
    for ry in 0..rows {
        let y = ((ry as u64 * 2 + 1) * h as u64 / (rows as u64 * 2)) as u32;
        for rx in 0..cols {
            let x = ((rx as u64 * 2 + 1) * w as u64 / (cols as u64 * 2)) as u32;
            let px = img.get_pixel(x, y).0;
            if px[3] <= 16 {
                continue;
            }
            count += 1;
            b_sum += u32::from(px[2]);
            if px[2] > 128 {
                b_pos += 1;
            }
        }
    }
    if count < 4 {
        return true;
    }
    let mean_b = b_sum as f32 / count as f32;
    let pos_ratio = b_pos as f32 / count as f32;
    mean_b >= 170.0 && pos_ratio >= 0.75
}

struct VrmSynth {
    toon: Option<Toon>,
    profile: Option<SurfaceProfile>,
    spec: [f32; 3],
    emissive: [f32; 4],
    outline_mix: f32,
    blend_order: i32,
    skin_depth_bias: bool,
    unlit: bool,
    skip_normal_map: bool,
    srgb_base: Option<[f32; 3]>,
}

fn vrm_material_toon(
    doc: &gltf::Document,
    mat: &gltf::Material<'_>,
    source: &Value,
    hair: bool,
    nylon: bool,
) -> VrmSynth {
    let empty = VrmSynth {
        toon: None,
        profile: None,
        spec: [0.0; 3],
        emissive: [0.0; 4],
        outline_mix: 1.0,
        blend_order: 0,
        skin_depth_bias: false,
        unlit: false,
        skip_normal_map: false,
        srgb_base: None,
    };
    let is_vrm = doc.extension_value("VRM").is_some() || doc.extension_value("VRMC_vrm").is_some();
    if nylon || (!is_vrm && doc.skins().next().is_none()) {
        return empty;
    }
    let name = mat.name().unwrap_or("");
    let lo = name.to_ascii_lowercase();
    let is_blend = matches!(mat.alpha_mode(), gltf::material::AlphaMode::Blend);

    // Read VRM 0.x MToon (`VRM.materialProperties[idx]`) or VRM 1.0 (`VRMC_materials_mtoon`).
    let v0_mps = doc
        .extension_value("VRM")
        .and_then(|v| v.get("materialProperties"))
        .and_then(|v| v.as_array());
    let v0_mp = v0_mps.and_then(|arr| mat.index().and_then(|i| arr.get(i)));
    let v1_mt = source.pointer("/extensions/VRMC_materials_mtoon");

    // Check whether the model authors selective outlines (if yes, honor explicit 0 widths on
    // linings/shoes/inner meshes; if all materials have outlineMode=0, synthesize anime outlines).
    let doc_has_authored_outlines = if let Some(arr) = v0_mps {
        arr.iter().any(|mp| {
            let fp = mp.get("floatProperties");
            let mode = fp.and_then(|f| f.get("_OutlineWidthMode")).and_then(|v| v.as_f64()).unwrap_or(0.0).round() as i64;
            let w = fp.and_then(|f| f.get("_OutlineWidth")).and_then(|v| v.as_f64()).unwrap_or(0.0);
            mode > 0 && w > 1e-4
        })
    } else {
        doc.as_json().materials.iter().any(|m| {
            serde_json::to_value(m)
                .ok()
                .and_then(|v| v.pointer("/extensions/VRMC_materials_mtoon").cloned())
                .is_some_and(|mt| {
                    let mode = mt.get("outlineWidthMode").and_then(|v| v.as_str()).unwrap_or("none");
                    let w = mt.get("outlineWidthFactor").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    mode != "none" && w > 1e-6
                })
        })
    };

    let mut vrm_outline_mode = 0i64;
    let mut vrm_outline_w = 0.0f32;
    let mut vrm_outline_col_mode = 1i64;
    let mut vrm_outline_col: Option<[f32; 3]> = None;
    let mut vrm_shade_col: Option<[f32; 3]> = None;
    let mut vrm_rim_col: Option<[f32; 3]> = None;
    let mut vrm_matcap_tex: Option<usize> = None;
    let mut vrm_matcap_col: [f32; 3] = [1.0; 3];
    let mut vrm_shift = 0.0f32;
    let mut vrm_toony = 0.85f32;
    let mut blend_order = 0i32;
    let mut skip_normal_map = false;
    let mut srgb_base: Option<[f32; 3]> = None;

    if let Some(mp) = v0_mp {
        if let Some(rq) = mp.get("renderQueue").and_then(|v| v.as_i64()) {
            if is_blend && rq > 0 {
                blend_order = (rq - 3000).clamp(-500, 500) as i32;
            }
        }
        if let Some(kw) = mp.get("keywordMap") {
            if kw.get("_NORMALMAP").and_then(|v| v.as_bool()) == Some(false) {
                skip_normal_map = true;
            }
        }
        if let Some(fp) = mp.get("floatProperties") {
            vrm_outline_mode = fp.get("_OutlineWidthMode").and_then(|v| v.as_f64()).unwrap_or(0.0).round() as i64;
            vrm_outline_w = fp.get("_OutlineWidth").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            vrm_outline_col_mode = fp.get("_OutlineColorMode").and_then(|v| v.as_f64()).unwrap_or(1.0).round() as i64;
            vrm_shift = fp.get("_ShadeShift").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            vrm_toony = fp.get("_ShadeToony").and_then(|v| v.as_f64()).unwrap_or(0.85) as f32;
        }
        if let Some(vp) = mp.get("vectorProperties") {
            let rgb = |k: &str| {
                vp.get(k).and_then(|a| a.as_array()).filter(|a| a.len() >= 3).map(|a| [
                    a[0].as_f64().unwrap_or(0.0) as f32,
                    a[1].as_f64().unwrap_or(0.0) as f32,
                    a[2].as_f64().unwrap_or(0.0) as f32,
                ])
            };
            srgb_base = rgb("_Color");
            vrm_outline_col = rgb("_OutlineColor");
            vrm_shade_col = rgb("_ShadeColor");
            vrm_rim_col = rgb("_RimColor").filter(|c| c[0] + c[1] + c[2] > 0.08);
        }
        if let Some(tp) = mp.get("textureProperties") {
            vrm_matcap_tex = tp.get("_SphereAdd").and_then(|v| v.as_u64()).map(|i| i as usize);
        }
    } else if let Some(mt) = v1_mt {
        if is_blend {
            if let Some(off) = mt.get("renderQueueOffsetNumber").and_then(|v| v.as_i64()) {
                blend_order = off.clamp(-500, 500) as i32;
            }
        }
        let mode_str = mt.get("outlineWidthMode").and_then(|v| v.as_str()).unwrap_or("none");
        vrm_outline_mode = i64::from(mode_str != "none");
        vrm_outline_w = mt.get("outlineWidthFactor").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32 * 100.0;
        vrm_outline_col_mode = 1;
        vrm_shift = mt.get("shadingShiftFactor").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        vrm_toony = mt.get("shadingToonyFactor").and_then(|v| v.as_f64()).unwrap_or(0.85) as f32;
        let rgb_srgb = |k: &str| {
            mt.get(k).and_then(|a| a.as_array()).filter(|a| a.len() >= 3).map(|a| [
                linear_to_srgb(a[0].as_f64().unwrap_or(0.0) as f32),
                linear_to_srgb(a[1].as_f64().unwrap_or(0.0) as f32),
                linear_to_srgb(a[2].as_f64().unwrap_or(0.0) as f32),
            ])
        };
        vrm_outline_col = rgb_srgb("outlineColorFactor");
        vrm_shade_col = rgb_srgb("shadeColorFactor");
        vrm_rim_col = rgb_srgb("parametricRimColorFactor").filter(|c| c[0] + c[1] + c[2] > 0.08);
        vrm_matcap_tex = mt.pointer("/matcapTexture/index").and_then(|v| v.as_u64()).map(|i| i as usize);
        if let Some(mc) = rgb_srgb("matcapFactor") {
            vrm_matcap_col = mc;
        }
    }

    let is_eye_or_mouth = [
        "eye", "iris", "pupil", "sclera", "lash", "brow", "highlight", "tear",
        "mouth", "tongue", "teeth", "tooth", "lip", "blush", "cheek",
        "目", "瞳", "睫", "眉", "口", "舌", "齿", "歯", "白目", "颜2", "顔2",
    ]
    .iter()
    .any(|kw| lo.contains(kw) || name.contains(kw));
    let is_highlight = (!hair && is_blend && !is_eye_or_mouth)
        || ["highlight", "目光", "目影", "shine", "glint", "glass", "lens"]
            .iter()
            .any(|kw| lo.contains(kw) || name.contains(kw));
    if is_highlight {
        // Keep transparent overlays, eye highlights, and eye shadows unlit with no outline.
        return VrmSynth {
            blend_order,
            unlit: true,
            skip_normal_map,
            srgb_base,
            ..empty
        };
    }

    // Separate face from body skin (matching Ani_Face.mat vs Ani_Body.mat + AniSoftLighting.cs).
    let is_face = !hair
        && !is_eye_or_mouth
        && ["face", "head", "颜", "顔"]
            .iter()
            .any(|kw| lo.contains(kw) || name.contains(kw));
    let is_body_skin = !hair
        && !is_eye_or_mouth
        && !is_face
        && (name == "体"
            || ["skin", "body", "肌", "皮", "素体", "身体"]
                .iter()
                .any(|kw| lo.contains(kw) || name.contains(kw)));
    let is_skin = is_face || is_body_skin;

    if is_eye_or_mouth {
        // Match Ani_Eyes_Brows.mat: zero self-shadow, zero rim, zero outline, zero specular,
        // warm tint in profile shadow, and subtle 5.8% albedo emission so sclera/iris stay bright.
        return VrmSynth {
            toon: Some(Toon {
                shadow_color: [1.0, 0.90, 0.90],
                threshold: 0.0,
                softness: 0.05,
                outline: Outline { width: 0.0, color: [0.0; 3] },
                self_shadow_strength: 0.0,
                shadow_value: 0.88,
                specular_base_mix: Some(1.0),
                ..Default::default()
            }),
            profile: Some(SurfaceProfile {
                shadow_strength: 1.0,
                saturation: 0.20,
                rim_width: 0.15,
                rim_bias: 0.061,
                rim_spread: 0.10,
                rim_intensity: 0.0,
                rim_color: [1.0, 1.0, 1.0],
                rim_base_mix: 0.50,
                rim_masked: false,
            }),
            spec: [0.0; 3],
            emissive: [0.0, 0.0, 0.0, 0.058],
            outline_mix: 1.0,
            blend_order,
            skin_depth_bias: false,
            unlit: false,
            skip_normal_map,
            srgb_base,
        };
    }

    // Build crisp anime outline color & width; honor explicit 0 width when the model authors outlines selectively.
    let explicit_zero_outline = doc_has_authored_outlines && (vrm_outline_mode <= 0 || vrm_outline_w <= 1e-4);
    let has_outline_col = vrm_outline_col.is_some_and(|c| c[0] + c[1] + c[2] > 0.12);
    let clean_outline_col = |fallback: [f32; 3]| -> [f32; 3] {
        match vrm_outline_col {
            Some(c) if c[0] + c[1] + c[2] > 0.12 => [
                c[0].clamp(0.24, 0.72),
                c[1].clamp(0.18, 0.72),
                c[2].clamp(0.18, 0.75),
            ],
            _ => fallback,
        }
    };
    let (outline_w, outline_c) = if explicit_zero_outline {
        (0.0, [0.0; 3])
    } else if is_face {
        let w = if vrm_outline_mode > 0 && vrm_outline_w > 0.0 {
            (vrm_outline_w * 2.6).clamp(0.24, 0.36)
        } else {
            0.30
        };
        (w, [0.40, 0.20, 0.20])
    } else if is_body_skin {
        let w = if vrm_outline_mode > 0 && vrm_outline_w > 0.0 {
            (vrm_outline_w * 2.8).clamp(0.30, 0.48)
        } else {
            0.38
        };
        (w, [0.40, 0.20, 0.20])
    } else if hair {
        let w = if vrm_outline_mode > 0 && vrm_outline_w > 0.0 {
            (vrm_outline_w * 1.9).clamp(0.32, 0.46)
        } else {
            0.375
        };
        (w, clean_outline_col([0.38, 0.40, 0.46]))
    } else {
        let w = if vrm_outline_mode > 0 && vrm_outline_w > 0.0 {
            (vrm_outline_w * 2.3).clamp(0.36, 0.54)
        } else {
            0.46
        };
        (w, clean_outline_col([0.36, 0.38, 0.45]))
    };
    let outline_mix = if vrm_outline_col_mode == 0 && has_outline_col && !is_skin {
        0.30
    } else {
        1.0
    };

    // Map MToon shadeShift / shadeToony around AniSoftLighting.cs + Ani material curves.
    let threshold = if is_face {
        (-0.28 - vrm_shift * 0.14).clamp(-0.38, -0.14)
    } else if is_body_skin {
        (0.18 - vrm_shift * 0.20).clamp(0.06, 0.24)
    } else if hair {
        (0.05 - vrm_shift * 0.20).clamp(-0.04, 0.16)
    } else {
        (0.02 - vrm_shift * 0.20).clamp(-0.06, 0.16)
    };
    let softness = if is_face {
        (0.56 + (1.0 - vrm_toony.clamp(0.0, 1.0)) * 0.16).clamp(0.48, 0.72)
    } else if is_skin {
        (0.38 + (1.0 - vrm_toony.clamp(0.0, 1.0)) * 0.16).clamp(0.32, 0.46)
    } else {
        (0.22 + (1.0 - vrm_toony.clamp(0.0, 1.0)) * 0.18).clamp(0.18, 0.34)
    };
    let default_shadow = if is_skin {
        [1.0, 0.86, 0.81]
    } else if hair {
        [0.94, 0.94, 0.94]
    } else {
        [0.96, 0.96, 0.99]
    };
    let shadow_color = match vrm_shade_col {
        Some(c) if (c[0] < 0.95 || c[1] < 0.95 || c[2] < 0.95) && (c[0] + c[1] + c[2] > 0.3) => [
            default_shadow[0] * 0.60 + c[0].clamp(0.4, 1.0) * 0.40,
            default_shadow[1] * 0.60 + c[1].clamp(0.4, 1.0) * 0.40,
            default_shadow[2] * 0.60 + c[2].clamp(0.4, 1.0) * 0.40,
        ],
        _ => default_shadow,
    };

    // Match Ani_Face / Ani_Body skin scattering and ani-surface.json depth-rim profiles.
    let skin = if is_skin {
        Some(Skin {
            scatter_color: [1.0, 0.82, 0.72],
            diffusion: if is_face { 0.20 } else { 0.30 },
            rim_color: [1.0, 1.0, 1.0],
            rim_intensity: 0.25,
            rim_threshold: 0.70,
            rim_softness: 0.02,
            rim_base_mix: 0.50,
            outline_color: Some(outline_c),
            face_shadow: FaceShadow::default(),
        })
    } else {
        Some(Skin {
            scatter_color: [1.0; 3],
            diffusion: 0.0,
            rim_color: vrm_rim_col.unwrap_or(if hair { [1.0, 1.0, 1.0] } else { [0.82, 0.84, 1.0] }),
            rim_intensity: if hair { 0.25 } else { 0.30 },
            rim_threshold: 0.70,
            rim_softness: 0.02,
            rim_base_mix: if hair { 0.50 } else { 0.34 },
            outline_color: None,
            face_shadow: FaceShadow::default(),
        })
    };

    let profile = Some(if is_face {
        SurfaceProfile {
            shadow_strength: 1.0,
            saturation: 0.20,
            rim_width: 0.50,
            rim_bias: 0.061,
            rim_spread: 0.10,
            rim_intensity: 0.25,
            rim_color: [1.0, 1.0, 1.0],
            rim_base_mix: 0.50,
            rim_masked: false,
        }
    } else if is_body_skin {
        SurfaceProfile {
            shadow_strength: 1.0,
            saturation: 0.20,
            rim_width: 0.15,
            rim_bias: 0.0,
            rim_spread: 0.10,
            rim_intensity: 0.25,
            rim_color: [1.0, 1.0, 1.0],
            rim_base_mix: 0.50,
            rim_masked: false,
        }
    } else if hair {
        SurfaceProfile {
            shadow_strength: 0.672,
            saturation: 0.20,
            rim_width: 0.50,
            rim_bias: 0.0,
            rim_spread: 0.10,
            rim_intensity: 0.25,
            rim_color: [1.0, 1.0, 1.0],
            rim_base_mix: 0.50,
            rim_masked: false,
        }
    } else {
        SurfaceProfile {
            shadow_strength: 1.0,
            saturation: 0.20,
            rim_width: 0.195,
            rim_bias: -0.20,
            rim_spread: 0.155,
            rim_intensity: 0.30,
            rim_color: vrm_rim_col.unwrap_or([0.82, 0.84, 1.0]),
            rim_base_mix: 0.34,
            rim_masked: false,
        }
    });

    let mut additive_matcap = Layer::default();
    if let Some(tex_idx) = vrm_matcap_tex {
        additive_matcap.texture = Some(TextureRef { index: tex_idx });
        additive_matcap.intensity = 0.85;
        additive_matcap.tint = vrm_matcap_col;
        additive_matcap.base_mix = 0.0;
    }

    let (spec, spec_base_mix) = if is_face {
        ([0.0; 3], Some(1.0))
    } else if is_body_skin {
        ([0.05, 0.05, 0.05], Some(1.0))
    } else if hair {
        ([0.14, 0.14, 0.14], Some(0.856))
    } else {
        ([0.08, 0.08, 0.08], Some(0.50))
    };

    VrmSynth {
        toon: Some(Toon {
            shadow_color,
            threshold,
            softness,
            additive_matcap,
            outline: Outline { width: outline_w, color: outline_c },
            skin,
            // Match Ani_Face (`_SelfShadowIntensityForFace = 0`) vs Ani_Body (0.65) vs Hair/Cloth (0.8125).
            self_shadow_strength: if is_face { 0.0 } else if is_body_skin { 0.65 } else { 0.8125 },
            shadow_value: if is_skin { 0.84 } else { 0.78 },
            specular_base_mix: spec_base_mix,
            ..Default::default()
        }),
        profile,
        spec,
        emissive: [0.0; 4],
        outline_mix,
        blend_order,
        skin_depth_bias: is_body_skin,
        unlit: false,
        skip_normal_map,
        srgb_base,
    }
}

pub(super) fn load(doc:&gltf::Document,p:&gltf::Primitive,buffers:&[Vec<u8>],dir:&Path,images:&mut HashMap<usize,image::RgbaImage>,budget:&mut usize,hair:bool,nylon:bool,skirt:bool,count:usize,profiles:&HashMap<String,SurfaceProfile>)->Result<Material,String>{
    let mat=p.material();
    let source=mat.index().map(|i|serde_json::to_value(&doc.as_json().materials[i])).transpose().map_err(|e|e.to_string())?.unwrap_or(Value::Null);
    let mut toon:Option<Toon>=source.pointer("/extras/openanimates/toon").cloned().map(serde_json::from_value).transpose().map_err(|_|"Некорректные слои toon-материала")?;
    let authored_toon = toon.is_some();
    let mut force_unlit = false;
    let mut synth_profile: Option<SurfaceProfile> = None;
    let mut synth_spec = [0.0f32; 3];
    let mut synth_emissive = [0.0f32; 4];
    let mut synth_outline_mix = 1.0f32;
    let mut synth_blend_order = 0i32;
    let mut synth_skin_bias = false;
    let mut synth_skip_normal = false;
    let mut synth_srgb_base: Option<[f32; 3]> = None;
    if toon.is_none() {
        let synth = vrm_material_toon(doc, &mat, &source, hair, nylon);
        toon = synth.toon;
        force_unlit = synth.unlit;
        synth_profile = synth.profile;
        synth_spec = synth.spec;
        synth_emissive = synth.emissive;
        synth_outline_mix = synth.outline_mix;
        synth_blend_order = synth.blend_order;
        synth_skin_bias = synth.skin_depth_bias;
        synth_skip_normal = synth.skip_normal_map;
        synth_srgb_base = synth.srgb_base;
    }
    let lace = super::material::ani_lace(mat.name());
    let mut profile = mat.name().and_then(|name| profiles.get(name)).copied().or(synth_profile);
    if let Some(params) = &mut profile {
        if lace { params.rim_color = super::material::gray(params.rim_color); }
    }
    let cheeks = super::material::ani_face(mat.name()) && dir.join("Blush.png").is_file();
    if cheeks {
        if let std::collections::hash_map::Entry::Vacant(slot) = images.entry(usize::MAX) {
            let bytes = super::rig::uri_bytes(dir, "Blush.png", 4 * 1024 * 1024)?;
            slot.insert(super::rig::decode_pixels(&bytes, budget)?);
        }
    }
    use super::material::gray;
    if let Some(t) = &mut toon {
        if lace {
            t.shadow_color = gray(t.shadow_color);
            t.additive_matcap.tint = gray(t.additive_matcap.tint);
            t.alpha_matcap.tint = gray(t.alpha_matcap.tint);
            if let Some(skin) = &mut t.skin {
                skin.rim_color = gray(skin.rim_color);
            }
        }
        if super::material::ani_face(mat.name()) && t.skin.is_some() {
            t.shadow_color = [1., 0.86, 0.81];
        }
    }
    let spec=&source["extensions"]["KHR_materials_specular"];
    let ids=|v:&Value|v["index"].as_u64().map(|i|i as usize);
    let mut idx=[None;13];
    idx[0]=mat.pbr_metallic_roughness().base_color_texture().map(|i|i.texture().index());
    if let Some(t)=&toon{
        if let Some(s)=&t.skin{
            idx[11]=s.face_shadow.texture.map(|v|v.index);
            idx[12]=s.face_shadow.mask.map(|v|v.index);
        }
        if !t.outline.width.is_finite() || t.outline.width<0. || t.outline.color.iter().any(|v|!v.is_finite()||*v<0.) {return Err("Неверная обводка материала".into());}
        for (k,layer) in [&t.additive_matcap,&t.shadow_matcap,&t.alpha_matcap].into_iter().enumerate(){
            idx[1+k*2]=layer.texture.map(|v|v.index);
            idx[2+k*2]=layer.mask.map(|v|v.index);
            if !layer.intensity.is_finite()||layer.intensity<0.||layer.tint.iter().any(|v|!v.is_finite()||*v<0.)||layer.mask_range[0]>layer.mask_range[1]{return Err("Неверные параметры MatCap".into());}
        }
    }
    let aux=[&source["occlusionTexture"],&spec["specularTexture"],&spec["specularColorTexture"],&source["normalTexture"]];
    let mut uv:[Vec<Vec2>;5]=Default::default();
    if [idx[2],idx[4],idx[6],idx[11]].iter().any(Option::is_some){
        uv[0]=p.reader(|b|Some(buffers[b.index()].as_slice())).read_tex_coords(0).ok_or("Для маски MatCap нужен TEXCOORD_0")?.into_f32().map(Vec2::from).collect();
    }
    for (k,v) in aux.into_iter().enumerate(){
        // Skip normalTexture if VRM explicitly disabled _NORMALMAP or wired baseColorTexture into it.
        if k == 3 && (synth_skip_normal || (ids(v).is_some() && ids(v) == idx[0])) {
            continue;
        }
        idx[7+k]=ids(v);
        if let Some(map)=super::material::Map::load(v,doc,p,buffers,dir,images,budget)?{uv[k+1]=map.uv;}
    }
    if uv.iter().any(|v|!v.is_empty()&&(v.len()!=count||v.iter().any(|uv|!uv.is_finite()))){return Err("Недопустимые UV материала".into());}
    let mut maps=[None;13];
    for (slot,id) in idx.into_iter().enumerate(){
        let Some(id)=id else{continue};
        let tex=doc.textures().nth(id).ok_or("Индекс текстуры материала вне диапазона")?;
        let image=tex.source().index();
        if let std::collections::hash_map::Entry::Vacant(e)=images.entry(image){
            e.insert(decode_image(tex.source(),dir,buffers,budget)?);
        }
        let wrap=|w|match w{gltf::texture::WrappingMode::ClampToEdge=>0,gltf::texture::WrappingMode::Repeat=>1,gltf::texture::WrappingMode::MirroredRepeat=>2};
        let s=tex.sampler();
        let sampler=wrap(s.wrap_s())+3*wrap(s.wrap_t())+9*usize::from(s.mag_filter()==Some(gltf::texture::MagFilter::Nearest));
        maps[slot]=Some(MapRef{image,sampler});
    }
    // Reject bogus normal maps (e.g. MMD->VRM converters putting color diffuse textures into _BumpMap).
    let mut normal_scale = mat.normal_texture().map_or(0., |m| m.scale());
    if let Some(nmap) = maps[10] {
        let same_as_base = maps[0].is_some_and(|b| b.image == nmap.image);
        let invalid_pixels = images.get(&nmap.image).is_some_and(|img| !looks_like_normal_map(img));
        if same_as_base || (!authored_toon && invalid_pixels) {
            maps[10] = None;
            uv[4].clear();
            normal_scale = 0.0;
        }
    }
    let pbr=mat.pbr_metallic_roughness();
    let mut specular=mat.specular().map(|s|s.specular_color_factor().map(|v|v*s.specular_factor())).unwrap_or([0.;3]);
    if !authored_toon && specular == [0.; 3] {
        specular = synth_spec;
    }
    if lace {
        specular = gray(specular);
    }
    let raw_base = pbr.base_color_factor();
    let base = if let Some(c) = synth_srgb_base {
        c
    } else if !authored_toon {
        [linear_to_srgb(raw_base[0]), linear_to_srgb(raw_base[1]), linear_to_srgb(raw_base[2])]
    } else {
        [raw_base[0], raw_base[1], raw_base[2]]
    };
    let power = if !authored_toon && mat.specular().is_none() && toon.is_some() {
        if hair { 32.0 } else { 24.0 }
    } else {
        2. + 126. * (1. - pbr.roughness_factor()).powi(2)
    };
    let unlit = force_unlit || (mat.unlit() && toon.is_none());
    let is_blend = !nylon && matches!(mat.alpha_mode(), gltf::material::AlphaMode::Blend);
    let has_skin_diffusion = toon
        .as_ref()
        .and_then(|t| t.skin.as_ref())
        .is_some_and(|s| s.diffusion > 0.01);
    let archetype = if source.pointer("/extras/openanimates/toon/skinLighting").and_then(Value::as_str) == Some("face") {
        MaterialArchetype::FaceSkin
    } else { classify_material_archetype(
        mat.name(),
        hair,
        nylon,
        skirt,
        cheeks,
        unlit,
        is_blend,
        has_skin_diffusion,
    ) };
    Ok(Material{archetype,maps,uv,profile,cheeks,unlit,toon,spec:specular,
        power,ao:mat.occlusion_texture().map_or(0.,|o|o.strength()),
        alpha:raw_base[3],base,emissive:synth_emissive,outline_mix:synth_outline_mix,skin_depth_bias:synth_skin_bias,cutoff:mat.alpha_cutoff().unwrap_or(0.5),double:mat.double_sided()||nylon||skirt,hair,authored_toon,gold:hair&&mat.name().is_some_and(|name|name.to_ascii_lowercase().contains("hair_01")),normal_scale,
        // The lace skirt is drawn over the underlying layers at the fork's explicit queue offset;
        // VRM transparent layers follow their authored renderQueue / renderQueueOffsetNumber.
        blend_order: if mat.name() == Some("Ani_Cloth_outfit_02_sheer") { 10 } else { synth_blend_order },
        nylon,mode:if nylon {2} else {
            let raw_mode = match mat.alpha_mode(){gltf::material::AlphaMode::Opaque=>0,gltf::material::AlphaMode::Mask=>1,gltf::material::AlphaMode::Blend=>2};
            // Never put opaque-textured Hair into the transparent pass (`mode == 2`): doing so skips
            // `cameraDepth`, causing `depthRim` to flood all non-bangs hair with flat white rim light.
            if raw_mode == 2 && archetype == MaterialArchetype::Hair && raw_base[3] >= 0.995 {
                let tex_opaque = maps[0]
                    .and_then(|b| images.get(&b.image))
                    .is_none_or(|img| img.pixels().all(|px| px[3] >= 250));
                if tex_opaque { 0 } else { 1 }
            } else {
                raw_mode
            }
        }})
}
#[derive(Clone,Copy)]
pub(super) struct Face {pub part:usize,pub ids:[usize;3],pub blend:Option<[Vec3;3]>,pub normals:[Vec3;3],pub double_sided:bool,pub skin:bool,pub hair:bool}
// Sub-surface depth bias for a body skin underlay beneath closely fitted garments/skirts.
pub(super) const SKIN_DEPTH_BIAS:f32=0.0012;
#[derive(Debug,PartialEq)]
struct Range {material:usize,start:i32,count:i32,skinned:bool}
/// Opacity of the shadow thrown on the backdrop.
const BACKDROP_SHADE:f32=0.30;
/// The wall stands at least this far behind the hips, metres.
const WALL_DISTANCE:f32=0.50;
/// The wall keeps this clearance from the furthest point of the body, metres.
const WALL_CLEARANCE:f32=0.12;
/// A quad over the view and the two planes the fragment stage shades, in view space.
struct Catcher {start:i32,count:i32,wall:[f32;4],floor:[f32;4],unit:[f32;2],span:f32,metre:f32,contacts:[[f32;4];2]}
#[derive(Clone,PartialEq)]
pub(super) struct RoomView {
    pub projection: Mat4,
    pub world: Mat4,
    pub desk_lamp: Mat4,
    pub slope: [f32;2],
    pub sources: [f32; 4],
    pub strip: [f32; 4],
    pub zones: [f32; 4],
    pub hall_curtain:f32,
    pub sash: f32,
}
pub(super) struct RoomAtlas {
    pub depth: glow::Texture,
    pub views: [Mat4;4],
    pub enabled: [f32;4],
    pub hall_bounds298: Option<glow::Texture>,
}
// Draw the room between the character's existing shadow and colour passes.
// Both maps are valid for this frame, including on the first frame of a new rig.
type RoomPass<'a> = dyn FnMut(Option<(glow::Texture,Mat4)>)->Option<RoomAtlas> + 'a;
#[derive(Clone)]
struct Caster529{packet:Weak<AvatarPacket271>,matrix:[u32;16]}
thread_local!{
    static ACTOR529:std::cell::Cell<Option<(glow::Texture,[u32;16])>>=const{std::cell::Cell::new(None)};
}
struct Actor529Scope(Option<(glow::Texture,[u32;16])>);
impl Actor529Scope{
    fn enter(valid:Option<(glow::Texture,Mat4)>)->Self{
        Self(ACTOR529.with(|v|v.replace(valid.map(|(t,m)|(t,m.to_cols_array().map(f32::to_bits))))))
    }
}
impl Drop for Actor529Scope{fn drop(&mut self){ACTOR529.with(|v|v.set(self.0));}}
pub(super) fn actor529_admitted(actual:Option<(glow::Texture,Mat4)>)->bool{
    super::rig::resident526_enabled()&&actual.is_some_and(|(t,m)|m.is_finite()
        &&ACTOR529.with(|v|v.get()==Some((t,m.to_cols_array().map(f32::to_bits)))))
}
#[derive(Clone, Copy, PartialEq)]
struct VertexAttributes {
    material: usize,
    source: usize,
    normal: Vec3,
    uv: [f32; 2],
    color: egui::Color32,
    skin: bool,
}
pub(super) struct AvatarPacket271 {
    vertices:Vec<f32>, indices:Vec<u32>, solid:Vec<Range>, blend:Vec<Range>,
    rotated_unique:Arc<[Vec3]>,
    // Ordered vertices actually used for light/clip bounds of one immutable pose.
    bounds_points289:Option<Vec<Vec3>>,
    owner:usize,
    sidecar526:Option<Vec<f32>>,
}
pub(super) struct Geometry {
    packet271:Arc<AvatarPacket271>,
    pub room: Option<RoomView>,
    skin: Option<(Arc<gpu_skin::Pose>, Mat4)>,
    blush:f32,metre:f32,shadow_direction:Vec3,
    light: Light,
    shader_preset: crate::profile::ShaderPreset,
    has_light: bool,
    self_shadow_scale: f32,
    outline_scale:f32,
    hair_dye_from:Option<[f32;3]>,
    hair_dye:Option<[f32;3]>,
    hair_dye_mix:f32,
    clip_scale:[f32;3],clip_offset:[f32;3],light_direction:Vec3,
    shadow_matrix:Mat4,head_light:Vec3,point:Vec3,
    nylon_masks:HashMap<usize,Arc<super::nylon::Mask>>,
    catcher:Option<Catcher>,
}
impl std::ops::Deref for Geometry {
    type Target=AvatarPacket271;
    fn deref(&self)->&Self::Target { &self.packet271 }
}
impl Geometry { pub(super) fn floats271(&self) -> usize { self.vertices.len() } }
// Actual emitted packet, including current bounds gather witness. Metrics
// never alter any draw range, packet lifetime, GPU binding or shadow state.
#[cfg(all(not(test),feature="room-dev"))]
impl Geometry {
    pub(super) fn face_stage374_counts(&self,previous:Option<&Self>)->[usize;8]{
        [
            self.vertices.len()/FLOATS_PER_VERTEX,self.indices.len(),
            self.solid.iter().filter(|r|!r.skinned).map(|r|r.count as usize/3).sum(),
            self.blend.iter().filter(|r|!r.skinned).map(|r|r.count as usize/3).sum(),
            self.solid.iter().filter(|r|r.skinned).map(|r|r.count as usize/3).sum(),
            self.bounds_points289.as_ref().map_or(0,|p|p.len()),self.rotated_unique.len(),
            usize::from(previous.is_some_and(|g|Arc::ptr_eq(&self.packet271,&g.packet271))),
        ]
    }
}
const FLOATS_PER_VERTEX:usize=24;

// QA-only per immutable source generation. Assets owns the cached plans;
// generation prevents cross-rig reuse, pointer/shape/color flags further
// invalidate the source. Current posed vertices/normals never enter a cache.
#[cfg(any(test,feature="room-dev"))]
#[derive(Clone,Copy)]
pub(super) struct PackRun368 {
    pub material:usize,pub first:usize,pub triangles:usize,pub base:u32,pub vertices:usize,
    pub generation:u64,pub index_addr:usize,pub uv_addr:usize,pub textured:bool,pub color:egui::Color32,pub skin:bool,
}
#[cfg(any(test,feature="room-dev"))]
impl PackRun368 {
    fn same_source(self,other:Self)->bool{
        self.generation==other.generation && self.material==other.material && self.triangles==other.triangles
            && self.vertices==other.vertices && self.index_addr==other.index_addr
            && self.uv_addr==other.uv_addr && self.textured==other.textured
            && self.color==other.color && self.skin==other.skin
    }
}
#[cfg(any(test,feature="room-dev"))]
struct Slot368 {
    source:usize,face:usize,corner:usize,lanes:[f32;18],
}
#[cfg(any(test,feature="room-dev"))]
struct PartPlan368 {
    cert:PackRun368, slots:Vec<Slot368>, local_indices:Vec<u32>,
}
#[cfg(any(test,feature="room-dev"))]
thread_local! {
    #[cfg(test)]
    static PACK368_ON:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    #[cfg(test)]
    static PACK368_META:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    #[cfg(test)]
    static PACK368_META_NS:std::cell::Cell<u128>=const{std::cell::Cell::new(0)};
    // cache hits, plans built, faces planned, vertices planned
    static PACK368_STATS:std::cell::Cell<[usize;4]>=const{std::cell::Cell::new([0;4])};
    #[cfg(all(not(test),feature="room-dev"))]
    static PARTPACK370_GUARD:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
#[cfg(test)]
pub(super) fn meta368_enabled()->bool{PACK368_META.with(|x|x.get())}
#[cfg(test)]
pub(super) fn meta368_record(t:std::time::Duration){
    PACK368_META_NS.with(|x|x.set(x.get()+t.as_nanos()));
}
#[cfg(all(not(test),feature="room-dev"))]
thread_local!{static PACK494_ACTIVE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(all(not(test),feature="room-dev"))]
static PACK494_FAILED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
#[cfg(all(not(test),feature="room-dev"))]
struct Pack494Scope;
#[cfg(all(not(test),feature="room-dev"))]
impl Drop for Pack494Scope{fn drop(&mut self){PACK494_ACTIVE.with(|x|x.set(false));}}
#[cfg(all(not(test),feature="room-dev"))]
impl Pack494Scope{
    fn begin()->Option<Self>{
        if PACK494_ACTIVE.with(|x|x.replace(true)){return None;}
        PACK368_STATS.with(|x|x.set([0;4]));Some(Self)
    }
}
#[cfg(all(not(test),feature="room-dev"))]
#[derive(Clone,Copy,Default)] struct Pack494Proof{verified:u64,planned:u64,hits:u64,built:u64,fallback:u64}
#[cfg(all(not(test),feature="room-dev"))]
static PACK494_PROOF:std::sync::Mutex<[Pack494Proof;3]>=std::sync::Mutex::new([Pack494Proof{verified:0,planned:0,hits:0,built:0,fallback:0};3]);
#[cfg(all(not(test),feature="room-dev"))]
fn pack494_proof_note(stats:[usize;4],exact:bool){
    let Some(leg)=super::game::pack494_proof_leg().filter(|&x|x<3)else{return;};
    let mut rows=PACK494_PROOF.lock().unwrap();let p=&mut rows[leg];
    if exact&&stats[2]>0{p.verified+=1;p.planned+=stats[2] as u64;p.hits+=stats[0] as u64;p.built+=stats[1] as u64;}else{p.fallback+=1;}
}
#[cfg(feature="room-dev")]
pub(in crate::ui) fn pack494_proof_done()->bool{
    #[cfg(test)] {false}
    #[cfg(not(test))] {
        if super::game::pack494_mode()!=1||PACK494_FAILED.load(std::sync::atomic::Ordering::Relaxed){return false;}
        let rows=PACK494_PROOF.lock().unwrap();
        if rows.iter().any(|r|r.verified<6||r.planned==0||r.hits==0){return false;}
        for (leg,r) in rows.iter().enumerate(){eprintln!("PACK494 PROOF DONE leg={leg} verified={} planned={} hits={} built={} fallback={} exact=true",r.verified,r.planned,r.hits,r.built,r.fallback);}
        true
    }
}
#[cfg(all(not(test),feature="room-dev"))]
fn pack494_exact(a:&Geometry,b:&Geometry)->bool{
    let vec3_bits=|a:&[Vec3],b:&[Vec3]|a.len()==b.len()&&a.iter().zip(b).all(|(x,y)|x.to_array().map(f32::to_bits)==y.to_array().map(f32::to_bits));
    a.vertices.len()==b.vertices.len()&&a.vertices.iter().zip(&b.vertices).all(|(x,y)|x.to_bits()==y.to_bits())&&
        a.indices==b.indices&&a.solid==b.solid&&a.blend==b.blend&&
        vec3_bits(&a.rotated_unique,&b.rotated_unique)&&
        (match (&a.bounds_points289,&b.bounds_points289){(Some(x),Some(y))=>vec3_bits(x,y),(None,None)=>true,_=>false})&&
        a.shadow_matrix.to_cols_array().map(f32::to_bits)==b.shadow_matrix.to_cols_array().map(f32::to_bits)&&
        a.clip_scale.map(f32::to_bits)==b.clip_scale.map(f32::to_bits)&&a.clip_offset.map(f32::to_bits)==b.clip_offset.map(f32::to_bits)&&
        a.shadow_direction.to_array().map(f32::to_bits)==b.shadow_direction.to_array().map(f32::to_bits)&&
        a.light_direction.to_array().map(f32::to_bits)==b.light_direction.to_array().map(f32::to_bits)&&
        a.head_light.to_array().map(f32::to_bits)==b.head_light.to_array().map(f32::to_bits)&&
        a.room==b.room&&a.skin.is_none()&&b.skin.is_none()&&a.catcher.is_none()&&b.catcher.is_none()
}
#[cfg(any(test,feature="room-dev"))]
fn stat368(index:usize,n:usize){
    PACK368_STATS.with(|x|{let mut c=x.get();c[index]+=n;x.set(c);});
}
#[cfg(any(test,feature="room-dev"))]
impl PartPlan368 {
    fn build(run:PackRun368,model:&Model,mat:&Material)->Option<Self>{
        if run.triangles<2 || run.vertices==0 || mat.mode==2 || model.gpu_skin.is_some(){return None;}
        let end=run.first.checked_add(run.triangles)?;
        if end>model.faces.len() || end>model.fragment_faces.len()
            || end>model.indexed.len() || end>model.surfaces.len()
            || (run.base as usize).checked_add(run.vertices)?>model.unique.len(){return None;}
        let mut map=vec![u32::MAX;run.vertices];
        let mut slots=Vec::<Slot368>::new();
        let mut local_indices=Vec::with_capacity(run.triangles.checked_mul(3)?);
        let color=run.color.to_srgba_unmultiplied().map(|v|v as f32*(1./255.));
        for i in run.first..end{
            let f=&model.faces[i];let t=&model.fragment_faces[i];let ids=model.indexed[i];
            let surface=model.surfaces[i];
            if t.part!=run.material || t.skin!=run.skin || t.blend.is_some()
                || f.color!=run.color || model.nylon_faces.contains_key(&i)
                || surface.is_some()!=run.textured {return None;}
            for k in 0..3 {
                let source=t.ids[k];
                if source>=run.vertices || ids[k]!=run.base.checked_add(u32::try_from(source).ok()?)?
                    || !t.normals[k].is_finite() || t.normals[k].length_squared()<=0. {return None;}
                let uv0=surface.map_or([0.;2],|sf|[sf.uv[k].x,sf.uv[k].y]);
                if !uv0.iter().all(|v|v.is_finite()){return None;}
                if map[source]!=u32::MAX {
                    let slot=&slots[map[source] as usize];
                    let old=&model.fragment_faces[run.first+slot.face];
                    // Stock compares floating values, not bits, and preserves
                    // the first emitted slot (including its signed-zero bits).
                    if old.normals[slot.corner]!=t.normals[k] ||
                        slot.lanes[4..6]!=uv0[..] {return None;}
                    local_indices.push(map[source]);continue;
                }
                let uv=mat.uv.each_ref().map(|channel|channel.get(source).copied().unwrap_or(Vec2::ZERO).to_array());
                if !uv.iter().flatten().all(|v|v.is_finite()){return None;}
                let lanes=[
                    color[0],color[1],color[2],color[3],uv0[0],uv0[1],
                    uv[0][0],uv[0][1],uv[1][0],uv[1][1],uv[2][0],uv[2][1],
                    uv[3][0],uv[3][1],uv[4][0],uv[4][1],0.,0.,
                ];
                let dst=u32::try_from(slots.len()).ok()?;
                slots.push(Slot368{source,face:i-run.first,corner:k,lanes});
                map[source]=dst;local_indices.push(dst);
            }
        }
        Some(Self{cert:run,slots,local_indices})
    }
}
#[cfg(any(test,feature="room-dev"))]
impl Assets {
    fn plan368(&self,run:PackRun368,model:&Model)->Option<Arc<PartPlan368>>{
        let mat=self.materials.get(run.material)?;
        if mat.mode==2{return None;}
        let mut cache=self.partpack368.lock().unwrap();
        if let Some(plan)=cache.get(&run.material).filter(|p|p.cert.same_source(run)){
            stat368(0,1);return Some(plan.clone());
        }
        let plan=Arc::new(PartPlan368::build(run,model,mat)?);
        stat368(1,1);cache.insert(run.material,plan.clone());Some(plan)
    }
}

#[cfg(test)]
#[test]
fn indexed_geometry_reuses_equal_corners_and_preserves_a_normal_seam() {
    let mut model = Model {
        unique: vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::ONE],
        indexed: vec![[0, 1, 2], [1, 3, 2]],
        ..Model::default()
    };
    for indices in &model.indexed {
        model.faces.push(super::scene::Face {
            vertices: indices.map(|i| model.unique[i as usize]),
            color: egui::Color32::from_rgb(100, 130, 175),
            target: None,
        });
        model.fragment_faces.push(Face {
            part: 0,
            ids: indices.map(|i| i as usize),
            blend: None,
            normals: [Vec3::Z; 3],
            double_sided: false,
            skin: false,
            hair: false,
        });
    }
    let assets = Assets::new(vec![Material::default()], HashMap::new(), None);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(440., 610.));
    let view = View::new(rect, 1., crate::Pose::Front);
    let pack = |model: &Model| Geometry::new(
        model, &view.project_gl(model), &assets, view, rect, Default::default(),
    );
    let geometry = pack(&model);
    assert_eq!(geometry.indices, [0, 1, 2, 1, 3, 2]);
    assert_eq!(geometry.vertices.len(), 4 * FLOATS_PER_VERTEX);

    model.fragment_faces[1].normals[0] = Vec3::X;
    let geometry = pack(&model);
    assert_eq!(geometry.indices, [0, 1, 2, 3, 4, 2]);
    assert_eq!(geometry.vertices.len(), 5 * FLOATS_PER_VERTEX);
    let corner = |i| &geometry.vertices[i * FLOATS_PER_VERTEX..(i + 1) * FLOATS_PER_VERTEX];
    assert_eq!(corner(1)[..3], corner(3)[..3]);
    assert_ne!(corner(1)[3..6], corner(3)[3..6]);

    let room=|| RoomView{
        projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
        slope:[0.3,0.1],sources:[0.7,0.2,0.1,0.],strip:[0.;4],zones:[0.;4],
        hall_curtain:0.2,sash:0.0,
    };
    // Explicit verify variant (no global env mutation in test). Also forces
    // the procedural/split fallback for one face in the same primitive.
    let result=Geometry::with_pack_variant281(&model,&[],&assets,view,rect,Default::default(),
        Some(room()),None,false,2);
    assert_eq!(result.indices,[0,1,2,3,4,2]);
    model.fragment_faces[1].blend=Some([Vec3::X,Vec3::Y,Vec3::Z]);
    let split=Geometry::with_pack_variant281(&model,&[],&assets,view,rect,Default::default(),
        Some(room()),None,false,2);
    assert_eq!(split.indices,[0,1,2,3,4,5]);
    // Exercise both indexed and split corners, including a changed
    // light (but unchanged immutable pose and projection inputs).
    let cached=Geometry::with_pack_variant281(&model,&[],&assets,view,rect,Default::default(),
        Some(room()),None,true,0);
    assert!(cached.bounds_points289.as_ref().is_some_and(|p|!p.is_empty()));
    let mut moved_light=room();
    moved_light.sources=[0.1,0.7,0.4,0.8];
    moved_light.slope=[0.4,0.6];
    let reused=Geometry::with_pack_variant281(&model,&[],&assets,view,rect,Default::default(),
        Some(moved_light.clone()),Some(&cached),true,0);
    let fresh=Geometry::with_pack_variant281(&model,&[],&assets,view,rect,Default::default(),
        Some(moved_light),None,false,0);
    assert!(Arc::ptr_eq(&cached.packet271,&reused.packet271));
    assert_eq!(reused.indices,fresh.indices);
    assert!(reused.vertices.iter().zip(&fresh.vertices).all(|(a,b)|a.to_bits()==b.to_bits()));
    assert_eq!(reused.vertices.len(),fresh.vertices.len());
    assert_eq!(reused.shadow_matrix.to_cols_array().map(f32::to_bits),
        fresh.shadow_matrix.to_cols_array().map(f32::to_bits));
    assert_eq!(reused.clip_scale.map(f32::to_bits),fresh.clip_scale.map(f32::to_bits));
    assert_eq!(reused.solid,fresh.solid);
    assert_eq!(reused.blend,fresh.blend);
}

#[cfg(test)]
#[test]
#[ignore = "requires an explicit local avatar file; CPU only"]
fn bounds289_miyabi_cpu_bench() {
    use std::{hint::black_box, time::Instant};
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar path");
    let mut rig=super::rig::Rig::open_for_window(std::path::Path::new(&file),true).expect("decode local model");
    rig.headless_texture_ids=true;
    let model=rig.frame_motion(None,&crate::Companion::default(),None,None);
    let assets=rig.fragments.as_ref().expect("native fragment assets").as_ref();
    assert!(!model.faces.is_empty());
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1920.,1080.));
    let view=View::new(rect,1.,crate::Pose::Front);
    let room=|i:usize| RoomView{
        projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
        slope:[0.2+(i%17) as f32*0.01,0.1],sources:[0.7,0.2,0.1,0.],
        strip:[0.;4],zones:[0.;4],hall_curtain:0.2,sash:0.0,
    };
    let pack=|room,previous| Geometry::with_pack_variant281(&model,&[],assets,view,rect,
        Default::default(),Some(room),previous,true,0);
    let cache=pack(room(0),None);
    let mut old=pack(room(0),None);
    let vertices=cache.bounds_points289.as_ref().expect("cached bounds").len();
    assert!(vertices>0);
    Arc::get_mut(&mut old.packet271).expect("unique packet").bounds_points289=None;
    let proof=|i| {
        let a=pack(room(i),Some(&old));
        let b=pack(room(i),Some(&cache));
        assert!(Arc::ptr_eq(&a.packet271,&old.packet271));
        assert!(Arc::ptr_eq(&b.packet271,&cache.packet271));
        assert_eq!(a.shadow_matrix.to_cols_array().map(f32::to_bits),
            b.shadow_matrix.to_cols_array().map(f32::to_bits));
        assert_eq!(a.clip_scale.map(f32::to_bits),b.clip_scale.map(f32::to_bits));
        assert_eq!(a.indices,b.indices);
        assert_eq!(a.vertices.len(),b.vertices.len());
        assert!(a.vertices.iter().zip(&b.vertices).all(|(x,y)|x.to_bits()==y.to_bits()));
        assert_eq!(a.solid,b.solid);
        assert_eq!(a.blend,b.blend);
    };
    for i in [1,9,16]{proof(i);}
    let mut times=[Vec::with_capacity(200),Vec::with_capacity(200)];
    for i in 0..220 {
        for side in [i%2,1-i%2] {
            let previous=if side==0{&old}else{&cache};
            let start=Instant::now();
            let g=black_box(pack(black_box(room(i)),Some(previous)));
            let elapsed=start.elapsed();
            black_box(g.shadow_matrix);
            if i>=20{times[side].push(elapsed.as_secs_f64()*1000.);}
        }
    }
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("BOUNDS289 faces={} cached_points={} samples=200 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6} exact=1",
        model.faces.len(),vertices,times[0][99],times[1][99],times[0][179],times[1][179],
        times[0][197],times[1][197]);
}

#[cfg(test)]
#[test]
#[ignore = "explicit local model, CPU only"]
fn pack302_miyabi_cpu_bench(){
    use std::{hint::black_box,time::Instant};
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar path");
    let mut rig=super::rig::Rig::open_for_window(std::path::Path::new(&file),true).expect("decode local model");
    rig.headless_texture_ids=true;
    let model=rig.frame_motion(None,&crate::Companion::default(),None,None);
    let assets=rig.fragments.as_ref().expect("native fragment assets").as_ref();
    assert!(!model.faces.is_empty());
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1920.,1080.));
    let view=View::new(rect,1.,crate::Pose::Front);
    let room=|i:usize| RoomView{
        projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
        slope:[0.2+(i%17) as f32*0.01,0.1],sources:[0.7,0.2,0.1,0.],
        strip:[0.;4],zones:[0.;4],hall_curtain:0.2,sash:0.0,
    };
    let pack=|i,mode|Geometry::with_pack_variant281(&model,&[],assets,view,rect,
        Default::default(),Some(room(i)),None,true,mode);
    for i in [0,1,9,16] {let _=black_box(pack(i,2));}
    let mut times=[Vec::with_capacity(200),Vec::with_capacity(200)];
    for i in 0..220{
        for side in [i%2,1-i%2]{
            let start=Instant::now();
            let g=black_box(pack(i,side as u8));
            let elapsed=start.elapsed();
            black_box(g.vertices.len()); black_box(g.indices.len());
            if i>=20{times[side].push(elapsed.as_secs_f64()*1000.);}
        }
    }
    for t in &mut times{t.sort_by(f64::total_cmp);}
    eprintln!("PACK302 faces={} samples=200 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6} exact=1",
        model.faces.len(),times[0][99],times[1][99],times[0][179],times[1][179],times[0][197],times[1][197]);
}
#[cfg(test)]
#[test]
#[ignore = "explicit local model, CPU-only UV344 paired benchmark"]
fn pack344_miyabi_cpu_bench() {
    use std::{hint::black_box, time::Instant};
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar path");
    let mut rig=super::rig::Rig::open_for_window(std::path::Path::new(&file),true).expect("decode local model");
    rig.headless_texture_ids=true;
    let model=rig.frame_motion(None,&crate::Companion::default(),None,None);
    assert_eq!(model.faces.len(),35_334);
    let assets=rig.fragments.as_ref().expect("native fragment assets").as_ref();
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1920.,1080.));
    let view=View::new(rect,1.,crate::Pose::Front);
    let pack=|i:usize,mode| Geometry::with_pack_variant281(&model,&[],assets,view,rect,
        Default::default(),Some(RoomView{
            projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
            slope:[0.2+(i%17) as f32*0.01,0.1],sources:[0.7,0.2,0.1,0.],
            strip:[0.;4],zones:[0.;4],hall_curtain:0.2,sash:0.0,
        }),None,true,mode);
    UV344_HITS.with(|hits|hits.set(Some(0)));
    for i in [0,1,9,16] {
        UV344_TEST.with(|flag|flag.set(false));
        let a=pack(i,1);
        assert_eq!(UV344_HITS.with(|hits|hits.replace(Some(0))),Some(0));
        UV344_TEST.with(|flag|flag.set(true));
        let b=pack(i,2);
        assert!(UV344_HITS.with(|hits|hits.replace(Some(0))).is_some_and(|n|n>0));
        assert_eq!(a.vertices.len(),b.vertices.len());
        assert!(a.vertices.iter().zip(&b.vertices).all(|(a,b)|a.to_bits()==b.to_bits()));
        assert_eq!(a.indices,b.indices);
        assert_eq!(a.solid,b.solid);
        assert_eq!(a.blend,b.blend);
        assert_eq!(a.shadow_matrix,b.shadow_matrix);
        assert_eq!(a.clip_scale,b.clip_scale);
    }
    UV344_HITS.with(|hits|hits.set(None));
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(200));
    for i in 0..220 {
        for arm in [i%2,1-i%2] {
            UV344_TEST.with(|flag|flag.set(arm==1));
            let start=Instant::now();
            let geo=black_box(pack(i,1));
            let elapsed=start.elapsed().as_secs_f64()*1000.;
            black_box((geo.vertices.len(),geo.indices.len()));
            if i>=20 { times[arm].push(elapsed); }
        }
    }
    UV344_TEST.with(|flag|flag.set(false));
    for t in &mut times { t.sort_by(f64::total_cmp); assert_eq!(t.len(),200); }
    eprintln!("PACK344 frames=200 faces=35334 hits=verified exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
        times[0][99],times[1][99],times[0][179],times[1][179],times[0][197],times[1][197]);
}

#[cfg(test)]
thread_local! {
    static PACK355_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PACK355_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PACK355_LANES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static UV344_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static UV344_HITS: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
#[test]
#[ignore = "explicit local model, CPU-only deterministic parallel pack prototype"]
fn pack355_miyabi_cpu_bench(){
    use std::{hint::black_box,time::Instant};
    if !std::thread::available_parallelism().is_ok_and(|n|n.get()>=4){
        eprintln!("PACK355 unsupported: fewer than four CPU threads");return;
    }
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit avatar path");
    let mut rig=super::rig::Rig::open_for_window(std::path::Path::new(&file),true).expect("decode local model");
    rig.headless_texture_ids=true;
    let model=rig.frame_motion(None,&crate::Companion::default(),None,None);
    assert_eq!(model.faces.len(),35_334);
    let assets=rig.fragments.as_ref().expect("native fragment assets").as_ref();
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1920.,1080.));
    let pack=|i:usize|{
        let view=View::new(rect,1.,if i%2==0{crate::Pose::Front}else{crate::Pose::Back});
        Geometry::with_pack_variant281(&model,&[],assets,view,rect,Default::default(),Some(RoomView{
            projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
            slope:[0.2+(i%17) as f32*0.01,0.1],sources:[0.7,0.2,0.1,0.],
            strip:[0.;4],zones:[0.;4],hall_curtain:0.2,sash:0.0,
        }),None,true,1)
    };
    let exact=|a:&Geometry,b:&Geometry|{
        assert_eq!(a.vertices.len(),b.vertices.len());
        assert!(a.vertices.iter().zip(&b.vertices).all(|(x,y)|x.to_bits()==y.to_bits()),"PACK355 vertex bytes");
        assert_eq!(a.indices,b.indices,"PACK355 indices");
        assert_eq!(a.solid,b.solid,"PACK355 solid commands");
        assert_eq!(a.blend,b.blend,"PACK355 alpha sorted commands");
        assert_eq!(a.shadow_matrix.to_cols_array().map(f32::to_bits),b.shadow_matrix.to_cols_array().map(f32::to_bits));
        assert_eq!(a.clip_scale.map(f32::to_bits),b.clip_scale.map(f32::to_bits));
        assert_eq!(a.clip_offset.map(f32::to_bits),b.clip_offset.map(f32::to_bits));
        let a_bounds=a.bounds_points289.as_deref().unwrap_or(&[]);
        let b_bounds=b.bounds_points289.as_deref().unwrap_or(&[]);
        assert_eq!(a_bounds.len(),b_bounds.len());
        assert!(a_bounds.iter().zip(b_bounds).all(|(x,y)|x.to_array().map(f32::to_bits)==y.to_array().map(f32::to_bits)));
    };
    PACK355_HITS.with(|h|h.set(0));
    PACK355_LANES.with(|h|h.set(0));
    UV344_HITS.with(|h|h.set(None));
    // Verify both UV cache states and front/back camera changes before timing.
    for cache in [false,true]{
        UV344_TEST.with(|f|f.set(cache));
        for i in [0,1,9,16]{
            PACK355_TEST.with(|f|f.set(false));
            let a=pack(i);
            let before=PACK355_HITS.with(|h|h.get());
            PACK355_TEST.with(|f|f.set(true));
            let b=pack(i);
            assert_eq!(PACK355_HITS.with(|h|h.get()),before+1,"PACK355 no actual parallel runs");
            exact(&a,&b);
        }
    }
    assert!(PACK355_LANES.with(|h|h.get())>=2);
    // Same UV cache for both timing arms; never include dual proof in timed samples.
    UV344_TEST.with(|f|f.set(true));
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(200));
    let before=PACK355_HITS.with(|h|h.get());
    for i in 0..220{
        for arm in [i%2,1-i%2]{
            PACK355_TEST.with(|f|f.set(arm==1));
            let start=Instant::now();
            let geo=black_box(pack(i));
            let elapsed=start.elapsed().as_secs_f64()*1000.;
            black_box((geo.vertices.len(),geo.indices.len(),geo.solid.len(),geo.blend.len()));
            if i>=20{times[arm].push(elapsed);}
        }
    }
    assert_eq!(PACK355_HITS.with(|h|h.get()),before+220);
    let lanes=PACK355_LANES.with(|h|h.get());
    PACK355_TEST.with(|f|f.set(false));UV344_TEST.with(|f|f.set(false));
    for t in &mut times{t.sort_by(f64::total_cmp);assert_eq!(t.len(),200);}
    eprintln!("PACK355 frames=200 faces={} runs_active={} max_lanes={} exact=1 p50_ms={:.6}->{:.6} p90_ms={:.6}->{:.6} p99_ms={:.6}->{:.6}",
        model.faces.len(),220,lanes,times[0][99],times[1][99],times[0][179],times[1][179],times[0][197],times[1][197]);
}
fn packfast_mode281()->u8{
    static FLAG:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    if !cfg!(feature="room-dev"){return 0;}
    *FLAG.get_or_init(||match std::env::var("OPENANI_QA_PACKFAST281").as_deref(){
        Ok("verify")=>2,Ok("1")=>1,_=>0,
    })
}
fn packfast_proof281()->bool{
    static FLAG:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *FLAG.get_or_init(||std::env::var_os("OPENANI_QA_PACKFAST_STATS281").is_some())
}
fn record_avatar_packfast281(c:Vec<[usize;3]>,all:usize){
    use std::sync::{Mutex,OnceLock};
    static LOG:OnceLock<Mutex<(usize,usize,Vec<[usize;3]>)>>=OnceLock::new();
    let mut d=LOG.get_or_init(||Mutex::new((0,0,Vec::new()))).lock().unwrap();
    if d.2.len()!=c.len(){*d=(0,0,vec![[0;3];c.len()]);}
    d.0+=1;d.1+=all;
    for (dst,x) in d.2.iter_mut().zip(c){for i in 0..3{dst[i]+=x[i];}}
    if d.0==120 {
        eprintln!("PACKFAST281 frames={} cpu_faces={} [eligible_faces,reused_corners,unique_emits] by material={:?}",d.0,d.1,d.2);
        *d=(0,0,Vec::new());
    }
}
impl Geometry{
    pub fn new(model:&Model,faces:&[Projected],assets:&Assets,view:View,rect:egui::Rect,lighting:crate::profile::LightingSettings)->Self{
        Self::with_room(model,faces,assets,view,rect,lighting,None)
    }
    pub fn with_room(model:&Model,faces:&[Projected],assets:&Assets,view:View,rect:egui::Rect,
                     lighting:crate::profile::LightingSettings,room:Option<RoomView>)->Self {
        Self::with_room_reuse(model,faces,assets,view,rect,lighting,room,None)
    }
    pub(super) fn with_room_reuse(model:&Model,faces:&[Projected],assets:&Assets,view:View,rect:egui::Rect,
                  lighting:crate::profile::LightingSettings,room:Option<RoomView>,previous:Option<&Geometry>)->Self {
        static ENABLED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let opt = cfg!(feature="room-dev") && *ENABLED.get_or_init(||std::env::var_os("OPENANI_QA_AVATAR_REUSE271").is_some());
        #[cfg(all(not(test),feature="room-dev"))]
        if room.is_some(){
            let arm=super::game::pack494_mode();
            if arm==2{
                let out=Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room,previous,opt,0);
                super::frame::slow376::pack494_record([1,0,0,0,0,0,0,0]);return out;
            }
            if matches!(arm,1|3){
                let certified=matches!((arm,model.partpack370_mode),(1,6)|(3,7))&&model.gpu_skin.is_none()&&!model.pack_runs368.is_empty()&&!PACK494_FAILED.load(std::sync::atomic::Ordering::Relaxed);
                if certified{
                    let stock=if arm==1{Some(Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room.clone(),None,opt,0))}else{None};
                    if let Some(scope)=Pack494Scope::begin(){
                        let out=Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room.clone(),if arm==1{None}else{previous},opt,0);
                        let stats=PACK368_STATS.with(|x|x.get());drop(scope);
                        if let Some(stock)=stock{
                            let exact=pack494_exact(&stock,&out);
                            if !exact{PACK494_FAILED.store(true,std::sync::atomic::Ordering::Relaxed);eprintln!("PACK494 REJECT current packed bytes or semantic state mismatch");pack494_proof_note(stats,false);return stock;}
                            pack494_proof_note(stats,true);return out;
                        }
                        super::frame::slow376::pack494_record([1,1,stats[2] as u64,stats[0] as u64,stats[1] as u64,stats[3] as u64,u64::from(stats[2]==0),0]);return out;
                    }
                }
                if arm==1{pack494_proof_note([0;4],false);}else{super::frame::slow376::pack494_record([1,0,0,0,0,0,1,0]);}
                return Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room,previous,opt,0);
            }
        }
        #[cfg(all(not(test),feature="room-dev"))]
        if room.is_some() && matches!(model.partpack370_mode,4|5){
            // Only the pinned normal actor receives the combined fast path.
            // Verification forces a fresh actual current packet; timing path
            // retains original same-Prepared reuse and full fallback behavior.
            let verify=model.partpack370_mode==4;
            return Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room,
                if verify{None}else{previous},opt && !verify,1);
        }
        Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room,previous,opt,packfast_mode281())
    }
    #[allow(clippy::too_many_arguments)]
    fn with_pack_variant281(model:&Model,faces:&[Projected],assets:&Assets,view:View,rect:egui::Rect,
                  lighting:crate::profile::LightingSettings,room:Option<RoomView>,previous:Option<&Geometry>,opt:bool,fast_mode:u8)->Self {
        #[cfg(all(not(test),feature="room-dev"))]
        let mut pack491=if room.is_some()&&super::game::diagnostic489_mode()!=0{Some((std::time::Instant::now(),[0u64;10]))}else{None};
        #[cfg(all(not(test),feature="room-dev"))]
        let mark491=|t:&mut Option<(std::time::Instant,[u64;10])>,i:usize|{
            if let Some((last,us))=t{let now=std::time::Instant::now();us[i]+=now.duration_since(*last).as_micros() as u64;*last=now;}
        };
        // Only explicitly "verify" runs do double packing, for same current
        // Model byte proof. Fast and control timing never create a witness.
        #[cfg(all(not(test),feature="room-dev"))]
        let witness370=if matches!(model.partpack370_mode,3|4) && room.is_some() && fast_mode==1
            && !PARTPACK370_GUARD.with(|g|g.get()){
            PARTPACK370_GUARD.with(|g|g.set(true));
            let reference=if model.partpack370_mode==4{0}else{1};
            let stock=Self::with_pack_variant281(model,faces,assets,view,rect,lighting,room.clone(),None,false,reference);
            PARTPACK370_GUARD.with(|g|g.set(false));
            Some(stock)
        }else{None};
        let witness=if fast_mode==2 {
            room.clone().map(|r|Self::with_pack_variant281(model,faces,assets,view,rect,lighting,Some(r),None,false,0))
        }else{None};
        let owner=assets as *const Assets as usize;
        let reuse=previous.filter(|g| opt && room.is_some() && g.room.is_some() && g.owner==owner);
        // A surface with no pointer or silhouette query needs no separate
        // projection buffer. Transform its vertices once while packing the draw.
        let direct = room.is_some() || (faces.is_empty() && !model.fragment_faces.is_empty());
        let count=if direct {model.faces.len()} else {faces.len()};
        let mut solid=if reuse.is_some(){Vec::new()}else{Vec::with_capacity(count)};let mut blend=Vec::new();
        let rotation=view.rot();
        let mut light=assets.light.unwrap_or_default().with_user(lighting);
        let has_light = assets.light.is_some()
            || lighting.custom
            || lighting.shader_preset != crate::profile::ShaderPreset::Model;
        let mut self_shadow_scale = if lighting.custom { lighting.shadow_strength.clamp(0.0, 1.5) } else { 1.0 };
        let direction=Vec3::from(light.direction).normalize();
        let mut light_direction=match light.space{LightSpace::View=>direction,LightSpace::World=>rotation*direction};
        let mut shadow_direction = light.self_shadow.map_or(light_direction, |shadow| {
            Vec3::from(shadow.view_direction).normalize()
        });
        if let Some(viewport)=&room {
            // Evaluate the room key before fitting the shadow frustum. Both the
            // face map and the depth map must follow it when the camera turns.
            let [day,lamp,ceiling,curtain]=viewport.sources;
            let gap=((1.15-1.159*(0.22+0.78*curtain))/0.89502).clamp(0.,1.);
            let hips=model.ground.map_or(Vec3::ZERO,|g| g.0);
            let centre=viewport.world.transform_point3(rotation*hips)+Vec3::Y*0.24;
            let top=Vec3::new(0.,2.632,0.)-centre;
            let desk=viewport.desk_lamp.w_axis.truncate()-centre;
            let warm=ceiling/(1.+0.19*top.length_squared());
            let cone=desk.normalize_or_zero().dot(viewport.desk_lamp.y_axis.truncate());
            let amber=lamp*(0.14+0.86*((cone-0.54)/0.33).clamp(0.,1.))/(1.+4.7*desk.length_squared());
            let window=gap*(0.13+day.clamp(0.,1.)*0.81);
            let mut key=Vec3::new(-1.,viewport.slope[0],-viewport.slope[1]).normalize()*window
                + top.normalize_or_zero()*warm + desk.normalize_or_zero()*amber
                + Vec3::new(-0.015,0.055+0.21*viewport.strip[3],0.);
            let mut energy=warm+window+amber;
            if centre.z>=3. {
                let [living,kitchen,entry,bath]=viewport.zones;
                let sky=if centre.x<4. { (0.11+day*0.78)*(1.-viewport.hall_curtain) } else { 0. };
                key=Vec3::new(0.26-viewport.slope[1],viewport.slope[0],1.).normalize()*sky+Vec3::Y*0.055;
                energy=sky;
                if centre.x>4. {
                    let (at,power)=if centre.z>4.59 { (Vec3::new(5.218,2.69,5.84),bath) }
                        else { (Vec3::new(4.468,2.78,3.83),entry) };
                    key+=(at-centre).normalize_or_zero()*power;
                    energy+=power;
                } else {
                    // The open kitchen shares all four fixtures with the lounge.
                    for (at,power) in [
                        (Vec3::new(1.81,2.44,7.44),1.34*living),
                        (Vec3::new(0.09,2.68,4.423),0.81*living),
                        (Vec3::new(-1.568,2.23,6.252),1.08*kitchen),
                        (Vec3::new(-2.51,2.52,9.06),0.76*kitchen),
                    ] {
                        let d=at-centre;
                        let strength=power/(1.+0.32*d.length_squared());
                        key+=d.normalize_or_zero()*strength;
                        energy+=strength;
                    }
                }
            }
            light_direction=viewport.world.inverse().transform_vector3(key).try_normalize().unwrap_or(Vec3::Y);
            shadow_direction=light_direction;
            self_shadow_scale*=(0.12+0.43*energy).min(0.64);
            // The desk lamp already contributes through the spatial room tint.
            light.point=None;
        }
        let light_rotation=Quat::from_rotation_arc(shadow_direction,Vec3::Z);
        let mut lo=Vec3::splat(f32::INFINITY);
        let mut hi=Vec3::splat(f32::NEG_INFINITY);
        let part=|idx:usize|model.fragment_faces.get(idx).map_or(assets.materials.len(),|f|f.part);
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,0);
        let rotated_unique:Arc<[Vec3]>=reuse.map_or_else(
            || model.unique.iter().map(|&p| rotation*p).collect::<Vec<_>>().into(),
            |g| g.rotated_unique.clone());
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,1);
        let face_rotated = |idx: usize| -> [Vec3; 3] {
            match model.indexed.get(idx) {
                Some(ids) if ids[0] != u32::MAX => ids.map(|j| rotated_unique[j as usize]),
                _ => model.faces[idx].vertices.map(|v| rotation * v),
            }
        };
        let catcher_info = model.ground.filter(|_| room.is_none() && has_light && model.metre > 0. && !model.hide_shadow).map(|(hips, floor)| {
            let metre = model.metre;
            let mut away = rotation.inverse() * Vec3::NEG_Z;
            away.y = 0.;
            let away = away.try_normalize().unwrap_or(Vec3::NEG_Z);
            let under = Vec3::new(hips.x, floor, hips.z);
            let rot_away = rotation * away;
            let under_proj = (rotation * under).dot(rot_away);
            (metre, away, under, rot_away, under_proj)
        });
        let base_wall_dist = if lighting.wall_distance.is_finite() {
            lighting.wall_distance.clamp(0.15, 2.50)
        } else {
            WALL_DISTANCE
        };
        let mut wall_distance = catcher_info.map_or(0., |(metre, ..)| base_wall_dist * metre);
        let mut max_z=1f32;
        let mut bounds=|p:Vec3|{
            max_z=max_z.max(p.z.abs());
            if has_light || room.is_some(){
                let q=light_rotation*p;
                lo=lo.min(q);hi=hi.max(q);
            }
            if let Some((metre, _, _, rot_away, under_proj)) = catcher_info {
                wall_distance = wall_distance.max(p.dot(rot_away) - under_proj + WALL_CLEARANCE * metre);
            }
        };
        let skin = model.gpu_skin.as_ref().map(|pose| {
            for &(center, half) in pose.bounds.iter().filter(|_|!pose.full_cpu502) {
                for x in [-half.x, half.x] {
                    for y in [-half.y, half.y] {
                        for z in [-half.z, half.z] {
                            bounds(rotation * (center + Vec3::new(x, y, z)));
                        }
                    }
                }
            }
            (pose.clone(), Mat4::from_quat(rotation) * pose.to_model)
        });
        // Sort face references, not three projected positions per triangle.
        // A room face only needs screen coordinates when packing the GL buffer.
        let cached_bounds289=reuse.and_then(|g|g.bounds_points289.as_deref());
        let mut bounds_points289=(opt && room.is_some() && reuse.is_none()).then(Vec::<Vec3>::new);
        let mut used=if cached_bounds289.is_none(){vec![false;rotated_unique.len()]}else{Vec::new()};
        let mut push=|idx:usize,slot:usize,depth:Option<f32>,omitted:Option<u32>|{
            // Original first-encounter resident points, interleaved at the
            // exact virtual face span. No GPU conservative bounding substitute.
            if let Some(id)=omitted{
                let j=id as usize;
                if !used[j]{used[j]=true;let p=rotated_unique[j];bounds(p);
                    if let Some(points)=&mut bounds_points289{points.push(p);}
                }
                return;
            }
            // Fit the light once per referenced vertex, excluding hidden outfits.
            if let Some(ids)=model.indexed.get(idx).filter(|ids|ids[0]!=u32::MAX) {
                for &id in ids {
                    let j=id as usize;
                    if !used[j] {
                        used[j]=true;
                        let p=rotated_unique[j];
                        bounds(p);
                        if let Some(points)=&mut bounds_points289{points.push(p);}
                    }
                }
            } else {
                for p in face_rotated(idx) {
                    bounds(p);
                    if let Some(points)=&mut bounds_points289{points.push(p);}
                }
            }
            if reuse.is_some() { return; } // keep exact light/depth bounds, skip immutable packing
            let m=part(idx);
            // All CPU faces still contribute exact original bounds above.
            // Skip dynamic pack only after same-current resident coverage proof.
            if model.gpu_skin.as_ref().is_some_and(|p|p.full_cpu502&&p.contains(m)){return;}
            if assets.materials.get(m).map_or(model.faces[idx].color.a()<255,|m|m.mode==2) {
                let z=depth.unwrap_or_else(|| {
                    let [a,b,c]=face_rotated(idx);
                    (a.z+b.z+c.z)*(1./3.)
                });
                blend.push((z,idx,slot));
            } else {solid.push((idx,slot));}
        };
        if let Some(points)=cached_bounds289 {
            // The caller only supplies a previous packet for the same
            // Prepared pose, rect and view. Its vertices and visibility are
            // immutable; recompute the light-space bounds, not topology.
            for &p in points{bounds(p);}
        } else if direct {
            let mut spans=model.resident510.iter().peekable();
            for idx in 0..=count{
                while spans.peek().is_some_and(|s|s.first==idx){
                    let span=spans.next().unwrap();
                    for &i in span.source.first_vertices.iter(){push(0,0,None,Some(span.direct_start+i));}
                }
                if idx<count{push(idx,idx,None,None);}
            }
            assert!(spans.next().is_none(),"RESIDENT510 unvisited exact bounds");
        } else {
            for (slot,&(depth,_,_,_,surface)) in faces.iter().enumerate() {
                let Some(s)=surface else{continue};
                push(s.source,slot,Some(depth),None);
            }
        }
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,2);
        let fast_room=fast_mode!=0 && room.is_some() && direct;
        #[cfg(all(not(test),feature="room-dev"))]
        let pack494_active=PACK494_ACTIVE.with(|x|x.get())&&room.is_some()&&direct&&model.gpu_skin.is_none();
        #[cfg(not(all(not(test),feature="room-dev")))]
        let pack494_active=false;
        #[cfg(not(test))]
        let uv_cache344=if fast_room && cfg!(feature="room-dev")
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            && std::env::var("OPENANI_QA_UVCACHE344").as_deref()==Ok("1")
        {Some(assets.packed_uv344())}else{None};
        #[cfg(test)]
        let uv_cache344=(fast_room && UV344_TEST.with(|flag|flag.get())).then(||assets.packed_uv344());
        let count_fast=fast_room && packfast_proof281();
        #[cfg(test)]
        let partpack370_on=fast_room && fast_mode==1 && !count_fast && uv_cache344.is_none()
            && !PACK355_TEST.with(|x|x.get()) && PACK368_ON.with(|x|x.get()) && model.gpu_skin.is_none();
        #[cfg(all(not(test),feature="room-dev"))]
        let telemetry370=fast_room && fast_mode==1 && model.partpack370_mode!=0
            && !PARTPACK370_GUARD.with(|g|g.get());
        #[cfg(all(not(test),feature="room-dev"))]
        let partpack370_on=(telemetry370||pack494_active) && model.partpack370_mode>=2 && !count_fast && uv_cache344.is_none()
            && model.gpu_skin.is_none();
        #[cfg(all(not(test),feature="room-dev"))]
        if telemetry370{PACK368_STATS.with(|x|x.set([0;4]));}
        let mut fast_counts=if count_fast{vec![[0usize;3];assets.materials.len()]}else{Vec::new()};
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,3);
        let (packet271,catcher) = if let Some(g)=reuse {
            (g.packet271.clone(),None)
        } else {
        if !solid.windows(2).all(|w| part(w[0].0) <= part(w[1].0)) {
            solid.sort_by_key(|(idx,_)|part(*idx));
        }
        let blend_order = |idx: usize| assets.materials.get(part(idx)).map_or(0, |m| m.blend_order);
        blend.sort_by(|a, b| {
            blend_order(a.1)
                .cmp(&blend_order(b.1))
                .then_with(|| a.0.total_cmp(&b.0))
                .then_with(|| a.1.cmp(&b.1))
        });
        let blend:Vec<(usize,usize)>=blend.into_iter().map(|(_,idx,slot)|(idx,slot)).collect();
        let inv_w = 2. / rect.width();
        let inv_h = 2. / rect.height();
        let left = rect.left();
        let top = rect.top();
        let inv_max_z = 1. / (max_z + 0.01);
        // Same exact source points/normals already computed for current pose;
        // static per-vertex material lanes and resident EBO are untouched.
        let sidecar526=if super::rig::resident526_enabled() {
            skin.as_ref().filter(|(pose,_)|pose.full_cpu502).map(|(pose,_)|{
                assert_eq!(pose.draws.len(),model.resident510.len(),"RESIDENT526 checked span coverage");
                let mut out=vec![0f32;pose.bind_vertices*6];
                for (d,s) in pose.draws.iter().zip(&model.resident510){
                    assert_eq!(d.part,s.source.part);assert_eq!(d.bind_count,s.source.first_vertices.len());
                    let bias=if s.skin{SKIN_DEPTH_BIAS}else{0.};
                    for (j,&src) in s.source.first_vertices.iter().enumerate(){
                        let p=rotated_unique[s.direct_start as usize+src as usize];
                        let pix=view.center+egui::vec2(p.x,-p.y)*view.scale;
                        let ns=(rotation*s.normals[src as usize]).to_array();
                        let at=(d.bind_first+j)*6;
                        out[at..at+6].copy_from_slice(&[(pix.x-left)*inv_w-1.,
                            1.-(pix.y-top)*inv_h,(bias-p.z)*inv_max_z,ns[0],ns[1],ns[2]]);
                    }
                }
                static FIRST526:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                FIRST526.get_or_init(||eprintln!("RESIDENT526 PACK bind_vertices={} floats={} active_triangles={} same_current=true original_cpu_clip=true",pose.bind_vertices,out.len(),pose.draws.iter().map(|d|d.count as usize/3).sum::<usize>()));
                out
            })
        }else{None};
        let has_nylon_faces = !model.nylon_faces.is_empty();
        #[cfg(all(not(test),feature="room-dev"))]
        let vertex_capacity=if pack494_active{
            let certified=model.pack_runs368.iter().map(|r|r.triangles).sum::<usize>().min(count);
            model.unique.len().saturating_add(count.saturating_sub(certified).saturating_mul(3)).min(count.saturating_mul(3))
        }else{count*3};
        #[cfg(not(all(not(test),feature="room-dev")))]
        let vertex_capacity=count*3;
        let mut vertices=Vec::with_capacity(vertex_capacity*FLOATS_PER_VERTEX);
        let mut indices = Vec::with_capacity(count * 3);
        let mut shared = vec![None; rotated_unique.len()];
        let mut colors = HashMap::new();
        let mut previous_color = None;
        // Borrow only immutable CPU inputs. No GL state / pose / UI in workers.
        let pack_faces=&model.faces;
        let pack_tags=&model.fragment_faces;
        let pack_materials=&assets.materials;
        let pack_surfaces=&model.surfaces;
        let pack_nylon=&model.nylon_faces;
        let pack_indexed=&model.indexed;
        let pack_unique=rotated_unique.as_ref();
        let pack_part=|idx:usize|pack_tags.get(idx).map_or(pack_materials.len(),|f|f.part);
        let pack_face_rotated=|idx:usize|-> [Vec3;3]{
            match pack_indexed.get(idx){
                Some(ids) if ids[0]!=u32::MAX=>ids.map(|j|pack_unique[j as usize]),
                _=>pack_faces[idx].vertices.map(|v|rotation*v),
            }
        };
        let pack=|list:&[(usize,usize)],vertices:&mut Vec<f32>,indices:&mut Vec<u32>,
            shared:&mut [Option<(VertexAttributes,u32)>],
            colors:&mut HashMap<egui::Color32,[f32;4]>,previous_color:&mut Option<(egui::Color32,[f32;4])>,
            fast_counts:&mut [[usize;3]]|{
            let mut ranges:Vec<Range>=vec![];
            let mut cursor=list.iter();
            while let Some(&(idx,slot))=cursor.next(){
                let f=&pack_faces[idx];let m=pack_part(idx);
                #[cfg(any(test,feature="room-dev"))]
                if partpack370_on && slot==idx && ranges.last().is_none_or(|r|r.material!=m)
                {
                    let run=model.pack_runs368.binary_search_by_key(&m,|r|r.material).ok()
                        .map(|i|model.pack_runs368[i])
                        .filter(|r|r.first==idx && r.triangles>=2
                            && cursor.as_slice().get(r.triangles-2)==Some(&(idx+r.triangles-1,idx+r.triangles-1))
                            && (r.base as usize).checked_add(r.vertices).is_some_and(|end|end<=shared.len()));
                    if let Some((r,plan))=run.and_then(|r|assets.plan368(r,model).map(|p|(r,p))){
                        let base=u32::try_from(vertices.len()/FLOATS_PER_VERTEX).expect("PartPack368 base");
                        let start=indices.len() as i32;
                        let bias=if r.skin {SKIN_DEPTH_BIAS}else{0.};
                        for (j,sl) in plan.slots.iter().enumerate(){
                            let i=r.base as usize+sl.source;
                            let p=pack_unique[i];
                            let normal=pack_tags[r.first+sl.face].normals[sl.corner];
                            // Exactly the stock operations and first-occurrence
                            // per-slot source, but no rechecking duplicate corners.
                            let pix=view.center+egui::vec2(p.x,-p.y)*view.scale;
                            let ns=(rotation*normal).to_array();
                            vertices.extend_from_slice(&[(pix.x-left)*inv_w-1.,1.-(pix.y-top)*inv_h,
                                (bias-p.z)*inv_max_z,ns[0],ns[1],ns[2]]);
                            vertices.extend_from_slice(&sl.lanes);
                            // Preserve state of the original shared table too.
                            shared[i]=Some((VertexAttributes{material:m,source:sl.source,normal,
                                uv:[sl.lanes[4],sl.lanes[5]],color:r.color,skin:r.skin},base+j as u32));
                        }
                        indices.extend(plan.local_indices.iter().map(|&j|base+j));
                        let color=r.color.to_srgba_unmultiplied().map(|v|v as f32*(1./255.));
                        *previous_color=Some((r.color,color));
                        colors.entry(r.color).or_insert(color);
                        ranges.push(Range{material:m,start,count:(r.triangles*3) as i32,skinned:false});
                        // Entire certified same-material run is consumed now.
                        let _=cursor.nth(r.triangles-2);
                        stat368(2,r.triangles);stat368(3,plan.slots.len());
                        continue;
                    }
                }
                if ranges.last().is_none_or(|r|r.material!=m){ranges.push(Range{material:m,start:indices.len() as i32,count:0,skinned:false});}
                ranges.last_mut().unwrap().count+=3;
                let tag=pack_tags.get(idx);
                if fast_room {
                    if let (Some(t),Some(mat),Some(&ids))=(tag,pack_materials.get(m),pack_indexed.get(idx)){
                        // Ordinary native corners only; exact current fallback
                        // for blends, split/damaged/charted or geometric normals.
                        if mat.mode!=2 && t.blend.is_none() && ids.iter().all(|&i|(i as usize)<shared.len())
                            && (!has_nylon_faces || !pack_nylon.contains_key(&idx))
                            && t.normals.iter().all(|n|n.length_squared()>0.)
                        {
                            if count_fast{fast_counts[m][0]+=1;}
                            let surface=pack_surfaces.get(idx).copied().flatten();
                            let bias=if t.skin {SKIN_DEPTH_BIAS}else{0.};
                            for k in 0..3 {
                                let base_uv=surface.map_or([0.;2],|s|[s.uv[k].x,s.uv[k].y]);
                                let i=ids[k] as usize;
                                let key=VertexAttributes{material:m,source:t.ids[k],normal:t.normals[k],
                                    uv:base_uv,color:f.color,skin:t.skin};
                                let entry=&mut shared[i];
                                if let Some((previous, j))=*entry {
                                    if previous==key {
                                        indices.push(j);
                                        if count_fast{fast_counts[m][1]+=1;}
                                        continue;
                                    }
                                }
                                let j=(vertices.len()/FLOATS_PER_VERTEX) as u32;
                                *entry=Some((key,j)); indices.push(j);
                                let color=match *previous_color{
                                    Some((key,value)) if key==f.color=>value,
                                    _=>{
                                        let value=*colors.entry(f.color).or_insert_with(||
                                            f.color.to_srgba_unmultiplied().map(|v|v as f32*(1./255.)));
                                        *previous_color=Some((f.color,value));value
                                    }
                                };
                                let p=pack_unique[i];
                                let pix=view.center+egui::vec2(p.x,-p.y)*view.scale;
                                let ns=(rotation*t.normals[k]).to_array();
                                let uv=if let Some(uv)=uv_cache344.and_then(|c|c.get(m)).and_then(|v|v.get(t.ids[k])){
                                    #[cfg(test)]
                                    UV344_HITS.with(|hits|{if let Some(n)=hits.get(){hits.set(Some(n+1));}});
                                    static HIT344:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                                    HIT344.get_or_init(||eprintln!("UVCACHE344 used immutable UV lanes"));
                                    *uv
                                }else{mat.uv.each_ref().map(|channel|channel.get(t.ids[k]).copied().unwrap_or(Vec2::ZERO).to_array())};
                                vertices.extend_from_slice(&[
                                    (pix.x-left)*inv_w-1.,1.-(pix.y-top)*inv_h,(bias-p.z)*inv_max_z,
                                    ns[0],ns[1],ns[2],color[0],color[1],color[2],color[3],
                                    base_uv[0],base_uv[1],uv[0][0],uv[0][1],uv[1][0],uv[1][1],
                                    uv[2][0],uv[2][1],uv[3][0],uv[3][1],uv[4][0],uv[4][1],0.,0.,
                                ]);
                                if count_fast{fast_counts[m][2]+=1;}
                            }
                            continue;
                        }
                    }
                }
                let geo=if tag.is_none_or(|t|t.normals.iter().any(|n|n.length_squared()==0.)){
                    (f.vertices[1]-f.vertices[0]).cross(f.vertices[2]-f.vertices[0]).normalize_or_zero()
                }else{Vec3::ZERO};
                let surface=pack_surfaces.get(idx).copied().flatten();
                let color = match *previous_color {
                    Some((key, value)) if key == f.color => value,
                    _ => {
                        let value = *colors.entry(f.color).or_insert_with(|| {
                            f.color.to_srgba_unmultiplied().map(|v| v as f32 * (1. / 255.))
                        });
                        *previous_color = Some((f.color, value));
                        value
                    }
                };
                let nface=if has_nylon_faces{pack_nylon.get(&idx)}else{None};
                let mat_info=pack_materials.get(m);
                let bias=if tag.is_some_and(|f|f.skin){SKIN_DEPTH_BIAS}else{0.};
                let rp=pack_face_rotated(idx);
                let ids = pack_indexed.get(idx).copied().unwrap_or([u32::MAX; 3]);
                let points=if direct {rp.map(|p|view.center+egui::vec2(p.x,-p.y)*view.scale)}
                    else {faces[slot].1};
                for k in 0..3 {
                    let base_uv=surface.map_or([0.;2],|s|[s.uv[k].x,s.uv[k].y]);
                    let slot = (vertices.len() / FLOATS_PER_VERTEX) as u32;
                    if let (Some(tag), Some(entry)) = (tag, shared.get_mut(ids[k] as usize)) {
                        // Split fabric, damage UVs and geometric normals vary per face corner.
                        if tag.blend.is_none() && nface.is_none() && tag.normals[k] != Vec3::ZERO {
                            let attributes = VertexAttributes {
                                material: m, source: tag.ids[k], normal: tag.normals[k],
                                uv: base_uv, color: f.color, skin: tag.skin,
                            };
                            if let Some((previous, previous_slot)) = *entry {
                                if previous == attributes {
                                    indices.push(previous_slot);
                                    continue;
                                }
                            }
                            *entry = Some((attributes, slot));
                        }
                    }
                    indices.push(slot);
                    let normal=tag.map_or(geo,|t|t.normals[k]);
                    let normal=rotation*if normal.length_squared()>0.{normal}else{geo};
                    let mut uv5=[[0f32;2];5];
                    for i in 0..5 {
                        let uv = if let (Some(t), Some(mat)) = (tag, mat_info) {
                            let channel = &mat.uv[i];
                            let get = |id| channel.get(id).copied().unwrap_or(Vec2::ZERO);
                            if let Some(blend) = t.blend {
                                let w = blend[k];
                                get(t.ids[0]) * w.x + get(t.ids[1]) * w.y + get(t.ids[2]) * w.z
                            } else {
                                get(t.ids[k])
                            }
                        } else {
                            Vec2::ZERO
                        };
                        uv5[i]=uv.to_array();
                    }
                    // Mirrored legs can share colour UVs. Their damage chart
                    // must not replace the authored toon, AO or normal UVs.
                    let tear_uv=nface.map_or([0.;2],|f| f.mask_uv[k].to_array());
                    let n_arr=normal.to_array();
                    vertices.extend_from_slice(&[
                        (points[k].x-left)*inv_w-1.,
                        1.-(points[k].y-top)*inv_h,
                        (bias-rp[k].z)*inv_max_z,
                        n_arr[0],n_arr[1],n_arr[2],
                        color[0],color[1],color[2],color[3],
                        base_uv[0],base_uv[1],
                        uv5[0][0],uv5[0][1],
                        uv5[1][0],uv5[1][1],
                        uv5[2][0],uv5[2][1],
                        uv5[3][0],uv5[3][1],
                        uv5[4][0],uv5[4][1],
                        tear_uv[0],tear_uv[1],
                    ]);
                }
            }
            ranges
        };
        // Whole material runs only. The dedup key includes material, and solid
        // and blend modes are disjoint for valid IDs, so no corner can be
        // reused across these run boundaries. Invalid/fallback IDs stay serial.
        #[cfg(test)]
        let parallel_ranges355=if fast_room && fast_mode==1 && !count_fast
            && PACK355_TEST.with(|f|f.get())
            && solid.len()>=8192
            && std::thread::available_parallelism().is_ok_and(|n|n.get()>=4)
            && solid.iter().all(|&(idx,_)|pack_materials.get(pack_part(idx)).is_some_and(|m|m.mode!=2))
            && blend.iter().all(|&(idx,_)|pack_materials.get(pack_part(idx)).is_some_and(|m|m.mode==2))
        {
            let workers=std::thread::available_parallelism().map_or(1,|n|n.get().min(4));
            let boundaries:Vec<usize>=(1..solid.len()).filter(|&i|
                pack_part(solid[i-1].0)!=pack_part(solid[i].0)).collect();
            // Nearest complete-run boundaries to balanced cumulative targets.
            let mut cuts=vec![0usize];
            for lane in 1..workers {
                let prev=*cuts.last().unwrap();
                let target=solid.len()*lane/workers;
                if let Some(&cut)=boundaries.iter().filter(|&&b|b>prev).min_by_key(|&&b|b.abs_diff(target)){
                    cuts.push(cut);
                }
            }
            cuts.push(solid.len());
            if cuts.len()<3 {None}
            else{
                let pack_run=|list:&[(usize,usize)]|{
                    let mut v=Vec::with_capacity(list.len()*3*FLOATS_PER_VERTEX);
                    let mut ids=Vec::with_capacity(list.len()*3);
                    let mut local_shared=vec![None;pack_unique.len()];
                    let mut local_colors=HashMap::new();
                    let mut local_previous=None;
                    let mut local_counts=Vec::new();
                    let ranges=pack(list,&mut v,&mut ids,&mut local_shared,&mut local_colors,&mut local_previous,&mut local_counts);
                    (v,ids,ranges)
                };
                let packets=std::thread::scope(|scope|{
                    let mut handles=Vec::with_capacity(cuts.len()-2);
                    for pair in cuts.windows(2).skip(1){
                        let list=&solid[pair[0]..pair[1]];
                        let run=&pack_run;
                        handles.push(scope.spawn(move||run(list)));
                    }
                    // Main thread handles first chunk; join in original order,
                    // never in completion order, before the same-frame result.
                    let mut done=Vec::with_capacity(cuts.len()-1);
                    done.push(pack_run(&solid[cuts[0]..cuts[1]]));
                    for handle in handles {done.push(handle.join().expect("parallel pack worker"));}
                    done
                });
                let lanes=packets.len();
                let mut ranges=Vec::new();
                for (v,ids,local_ranges) in packets{
                    let base_vertex=(vertices.len()/FLOATS_PER_VERTEX) as u32;
                    let base_index=indices.len() as i32;
                    vertices.extend(v);
                    indices.extend(ids.into_iter().map(|id|base_vertex.checked_add(id).expect("parallel pack vertex index")));
                    ranges.extend(local_ranges.into_iter().map(|mut r|{
                        r.start=r.start.checked_add(base_index).expect("parallel pack draw range");r
                    }));
                }
                PACK355_HITS.with(|h|h.set(h.get()+1));
                PACK355_LANES.with(|h|h.set(h.get().max(lanes)));
                Some(ranges)
            }
        }else{None};
        #[cfg(not(test))]
        let parallel_ranges355:Option<Vec<Range>>=None;
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,4);
        let mut solid=match parallel_ranges355 {
            Some(r)=>r,
            None=>pack(&solid,&mut vertices,&mut indices,&mut shared,&mut colors,&mut previous_color,&mut fast_counts),
        };
        // All transparent work stays in the original globally sorted serial
        // order. It never shares a valid material key with the opaque runs.
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,5);
        let blend=pack(&blend,&mut vertices,&mut indices,&mut shared,&mut colors,&mut previous_color,&mut fast_counts);
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,6);
        if let Some((pose, _)) = &skin {
            if pose.full_cpu502{
                static FIRST:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                FIRST.get_or_init(||eprintln!("RESIDENT502 PACK full_cpu_pick=true resident_triangles={} dynamic_solid_triangles={} original_light_bounds=true visual_parity_pending=true",pose.draws.iter().map(|d|d.count as usize/3).sum::<usize>(),solid.iter().map(|r|r.count as usize/3).sum::<usize>()));
            }
            solid.extend(pose.draws.iter().map(|d| Range {
                material: d.part, start: d.first, count: d.count, skinned: true,
            }));
            solid.sort_by_key(|r| r.material);
        }
        let catcher=catcher_info.filter(|_|lo.is_finite()).map(|(metre,away,under,..)|{
            let plane=|normal:Vec3,point:Vec3|{let n=rotation*normal;[n.x,n.y,n.z,n.dot(rotation*point)]};
            let start=(vertices.len()/FLOATS_PER_VERTEX) as i32;
            for [x,y] in [[-1f32,-1.],[1.,-1.],[-1.,1.],[1.,-1.],[1.,1.],[-1.,1.]]{
                vertices.extend([x,y,0.]);
                vertices.extend([0f32;FLOATS_PER_VERTEX-3]);
            }
            let span=(hi-lo)+Vec3::splat(0.04);
            let wall = if !lighting.wall_shadow {
                [0., 0., 0., 1e9]
            } else {
                plane(away, under + away * wall_distance)
            };
            let contacts = [0, 1].map(|i| {
                let (Some((ankle, toes, leg)), Some(sole)) = (model.feet[i], model.soles[i]) else {
                    return [0.; 4];
                };
                let mut center = ankle.lerp(toes, 0.65);
                center.y = under.y;
                let loaded = (1. - (sole - under.y).abs() / (0.04 * leg)).clamp(0., 1.);
                (rotation * center).extend(0.20 * leg * loaded).to_array()
            });
            Catcher{start,count:6,wall,floor:plane(Vec3::Y,under),unit:[1./span.x,1./span.y],span:span.z,metre,contacts}
        });
        (Arc::new(AvatarPacket271{vertices,indices,solid,blend,rotated_unique:if opt && room.is_some(){rotated_unique}else{Arc::default()},bounds_points289,owner,sidecar526}),catcher)
        };
        #[cfg(all(not(test),feature="room-dev"))] mark491(&mut pack491,7);
        if count_fast && !fast_counts.is_empty() && reuse.is_none(){
            record_avatar_packfast281(fast_counts,count);
        }
        let shadow_matrix=if lo.is_finite(){
            let span=(hi-lo)+Vec3::splat(0.04);
            Mat4::from_scale(Vec3::new(2.,2.,-2.)/span)
                *Mat4::from_translation(-(lo+hi)*0.5)*Mat4::from_quat(light_rotation)
        }else{Mat4::IDENTITY};
        let head=rotation*model.head_axes.unwrap_or(Quat::IDENTITY);
        let point=light.point.map_or(Vec3::ZERO,|p|match light.space{LightSpace::World=>rotation*Vec3::from(p.position),LightSpace::View=>Vec3::from(p.position)});
        let out=Self{room,skin,blush:model.blush,metre:model.metre,shadow_direction,light,shader_preset:lighting.shader_preset,has_light,self_shadow_scale,packet271,outline_scale:view.scale/250.,clip_scale:[rect.width()/(2.*view.scale),rect.height()/(2.*view.scale),-(max_z+0.01)],
            clip_offset:[(rect.center().x-view.center.x)/view.scale,(view.center.y-rect.center().y)/view.scale,0.],hair_dye_from:model.hair_dye_from,hair_dye:model.hair_dye,hair_dye_mix:model.hair_dye_mix,shadow_matrix,light_direction,head_light:head.inverse()*light_direction,point,nylon_masks:model.nylon_masks.clone(),catcher};
        #[cfg(all(not(test),feature="room-dev"))]
        if let Some(ref stock)=witness370 {
            assert_eq!(out.vertices.len(),stock.vertices.len(),"PARTPACK370 vertex length");
            assert!(out.vertices.iter().zip(&stock.vertices).all(|(a,b)|a.to_bits()==b.to_bits()),"PARTPACK370 vertex bits");
            assert_eq!(out.indices,stock.indices,"PARTPACK370 IBO");
            assert_eq!(out.solid,stock.solid,"PARTPACK370 solid");
            assert_eq!(out.blend,stock.blend,"PARTPACK370 blend");
            assert_eq!(out.shadow_matrix.to_cols_array().map(f32::to_bits),stock.shadow_matrix.to_cols_array().map(f32::to_bits),"PARTPACK370 shadow fit");
            assert_eq!(out.clip_scale.map(f32::to_bits),stock.clip_scale.map(f32::to_bits),"PARTPACK370 clip scale");
            assert_eq!(out.clip_offset.map(f32::to_bits),stock.clip_offset.map(f32::to_bits),"PARTPACK370 clip offset");
        }
        #[cfg(all(not(test),feature="room-dev"))]
        if telemetry370 {
            let stats=PACK368_STATS.with(|x|x.get());
            let (opaque,blend)=if reuse.is_some(){(0,0)}else{
                (out.solid.iter().filter(|r|!r.skinned).map(|r|r.count as usize/3).sum(),
                 out.blend.iter().filter(|r|!r.skinned).map(|r|r.count as usize/3).sum())
            };
            let certified=if reuse.is_some(){0}else{model.pack_runs368.iter().map(|r|r.triangles).sum()};
            record_partpack370(model.partpack370_mode,reuse.is_some(),witness370.is_some(),opaque,blend,certified,stats);
        }
        if let Some(ref legacy)=witness{
            assert_eq!(out.vertices.len(),legacy.vertices.len(),"PACKFAST vertex count");
            assert!(out.vertices.iter().zip(&legacy.vertices).all(|(a,b)|a.to_bits()==b.to_bits()),"PACKFAST interleaved vertex bytes");
            assert_eq!(out.indices,legacy.indices,"PACKFAST IBO");
            assert_eq!(out.solid,legacy.solid,"PACKFAST solid commands");
            assert_eq!(out.blend,legacy.blend,"PACKFAST blend commands");
            assert_eq!(out.shadow_matrix,legacy.shadow_matrix,"PACKFAST shadow fit");
            assert_eq!(out.clip_scale,legacy.clip_scale,"PACKFAST clip scaling");
        }
        #[cfg(all(not(test),feature="room-dev"))]
        {
            mark491(&mut pack491,8);
            if let Some((_,mut us))=pack491{
                us[9]=us[..9].iter().sum();
                let fresh=reuse.is_none();
                let counts=[1,u64::from(!fresh),u64::from(fresh),out.vertices.len() as u64,out.indices.len() as u64,
                    out.solid.len() as u64,out.blend.len() as u64,
                    if fresh{out.vertices.capacity() as u64*std::mem::size_of::<f32>() as u64}else{0},
                    if fresh{out.indices.capacity() as u64*std::mem::size_of::<u32>() as u64}else{0},
                    out.rotated_unique.len() as u64,out.bounds_points289.as_ref().map_or(0,|v|v.len()) as u64,
                    if fresh{2}else{0}];
                super::frame::slow376::pack491_record(us,counts);
            }
        }
        out
    }
}

struct Resident {
    owner: Arc<Assets>,
    textures: HashMap<usize, glow::Texture>,
    skin: Option<skin::Buffers>,
}

impl Resident {
    unsafe fn destroy(self, gl: &glow::Context) {
        for (_, texture) in self.textures { gl.delete_texture(texture); }
        if let Some(buffers) = self.skin { buffers.destroy(gl); }
    }
}
struct NylonTexture { texture:glow::Texture, source:Weak<super::nylon::Mask> }
const SHADOW_SIZE:i32=1024;
pub(super) struct Shadow {
    pub(super) fbo:glow::Framebuffer,
    pub(super) depth:glow::Texture,
    size:[i32;2],
}
impl Shadow{
    unsafe fn new(gl:&glow::Context)->Result<Self,String>{Self::sized(gl,[SHADOW_SIZE;2])}
    pub(super) unsafe fn sized(gl:&glow::Context,size:[i32;2])->Result<Self,String>{
        let fbo=gl.create_framebuffer()?;
        let depth=gl.create_texture().map_err(|e| { gl.delete_framebuffer(fbo); e })?;
        let previous=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let previous_read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        gl.bind_texture(glow::TEXTURE_2D,Some(depth));
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::DEPTH_COMPONENT24 as i32,size[0],size[1],0,glow::DEPTH_COMPONENT,glow::UNSIGNED_INT,glow::PixelUnpackData::Slice(None));
        for (param,value) in [(glow::TEXTURE_MIN_FILTER,glow::NEAREST),(glow::TEXTURE_MAG_FILTER,glow::NEAREST),(glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE),(glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE)]{
            gl.tex_parameter_i32(glow::TEXTURE_2D,param,value as i32);
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER,Some(fbo));
        gl.framebuffer_texture_2d(glow::DRAW_FRAMEBUFFER,glow::DEPTH_ATTACHMENT,glow::TEXTURE_2D,Some(depth),0);
        gl.draw_buffers(&[glow::NONE]);
        gl.read_buffer(glow::NONE);
        let complete=gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE;
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,previous);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,previous_read);
        if !complete{
            gl.delete_texture(depth);gl.delete_framebuffer(fbo);
            return Err("Не удалось создать карту глубины направленного света".into());
        }
        Ok(Self{fbo,depth,size})
    }
}
pub(super) struct Renderer {
    program:glow::Program,vao:glow::VertexArray,buffer:glow::Buffer,
    index_buffer: glow::Buffer,
    locations:HashMap<&'static str,glow::UniformLocation>,
    white:glow::Texture,samplers:Vec<glow::Sampler>,
    resident:Mutex<Option<Resident>>,
    alternate:Mutex<Option<Resident>>,
    uploaded:Mutex<Weak<AvatarPacket271>>,
    caster529:Mutex<Option<Caster529>>,
    nylon_textures:Mutex<HashMap<usize,NylonTexture>>,
    shadow:Shadow,
    /// Depth of the view, a texel per pixel of it: the rim light is found by it.
    camera_depth:Mutex<Shadow>,
    post:Option<post::Post>,
}
impl Renderer{
    unsafe fn program(gl: &glow::Context, header: &str) -> Result<glow::Program, String> {
        let program = gl.create_program()?;
        for (kind, src) in [
            (glow::VERTEX_SHADER, concat!(include_str!("game/living.glsl"), "\n", include_str!("surface.vert"))),
            (glow::FRAGMENT_SHADER, include_str!("surface.frag")),
        ] {
            let shader = gl.create_shader(kind).map_err(|error| {
                gl.delete_program(program);
                error
            })?;
            gl.shader_source(shader, &format!("{header}{src}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let error = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                return Err(error);
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            let error = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(error);
        }
        Ok(program)
    }

    pub unsafe fn new(gl:&glow::Context)->Result<Self,String>{
        let header=if gl.version().is_embedded{"#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"}else{"#version 330 core\n"};
        let program = if gl.get_parameter_i32(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS) > skin::UNIT as i32
            && gl.get_parameter_i32(glow::MAX_VERTEX_TEXTURE_IMAGE_UNITS) >= 2
            && gl.get_parameter_i32(glow::MAX_VERTEX_ATTRIBS) >= 12
        {
            Self::program(gl, &format!("{header}#define GPU_SKIN 1\n")).or_else(|e| {
                eprintln!("OpenANImates GPU skinning unavailable, using CPU: {e}");
                Self::program(gl, header)
            })?
        } else {
            Self::program(gl, header)?
        };
        let vao=gl.create_vertex_array()?;let buffer=gl.create_buffer()?;
        let index_buffer = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao));gl.bind_buffer(glow::ARRAY_BUFFER,Some(buffer));
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(index_buffer));
        let mut offset=0;
        for (index,size) in [3,3,4,2,4,4,2,2].into_iter().enumerate(){
            gl.enable_vertex_attrib_array(index as u32);gl.vertex_attrib_pointer_f32(index as u32,size,glow::FLOAT,false,(FLOATS_PER_VERTEX*4) as i32,offset);offset+=size*4;
        }
        gl.bind_vertex_array(None);
        let white=Self::texture(gl,1,1,&[255;4])?;
        let wrap=[glow::CLAMP_TO_EDGE,glow::REPEAT,glow::MIRRORED_REPEAT];
        let max_aniso = if gl.supported_extensions().iter().any(|e| e.contains("texture_filter_anisotropic")) {
            gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).clamp(1.0, 8.0)
        } else {
            1.0
        };
        let mut samplers=vec![];
        for filter in [glow::LINEAR,glow::NEAREST]{for t in wrap{for s in wrap{
            let sampler=gl.create_sampler()?;
            let minified=if filter==glow::LINEAR{glow::LINEAR_MIPMAP_LINEAR}else{filter};
            for (param,v) in [(glow::TEXTURE_MAG_FILTER,filter),(glow::TEXTURE_MIN_FILTER,minified),(glow::TEXTURE_WRAP_S,s),(glow::TEXTURE_WRAP_T,t)]{gl.sampler_parameter_i32(sampler,param,v as i32);}
            if filter==glow::LINEAR && max_aniso > 1.0 {
                gl.sampler_parameter_f32(sampler, glow::TEXTURE_MAX_ANISOTROPY_EXT, max_aniso);
            }
            samplers.push(sampler);
        }}}
        // For images that have no smaller copies of themselves: the stocking's damage and the cheeks.
        let plain=gl.create_sampler()?;
        for (param,v) in [(glow::TEXTURE_MAG_FILTER,glow::LINEAR),(glow::TEXTURE_MIN_FILTER,glow::LINEAR),(glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE),(glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE)]{gl.sampler_parameter_i32(plain,param,v as i32);}
        samplers.push(plain);
        gl.use_program(Some(program));
        for (i,name) in ["baseMap","addMap","addMask","shadowMap","shadowMask","alphaMap","alphaMask","aoMap","specMap","specColorMap","normalMap","faceMap","faceMask","casterDepth","detailMap","cameraDepth"].into_iter().enumerate(){
            gl.uniform_1_i32(gl.get_uniform_location(program,name).as_ref(),i as i32);
        }
        let locations=["skinned","skinToView","skinPalette","hallCurtain","zones","roomHall","roomProjection","roomWorld","deskLamp","roomSources","roomStrip","roomSash","roomSlope","roomMask","roomSun","roomPendant","roomTask","inRoom","cameraPass","casterBias","blush","rimDepth","metre","shadowDirection","shadowHSV","outlineStep","alphaMode","lighting","shadowColor","specColor","surface","outlineColor","emissive","outlineMix","addStyle","maskRange","addTint","alphaTint","capStyle","normalInfo","clipScale","clipOffset","lightDir","lightColor","ambient","sceneLight","shadowPass","shadowMatrix","pointPosition","pointRadiance","pointRange","scatterColor","skinShape","rimColor","rimBaseMix","rimMasked","faceParams","faceReplace","headLight","styleParams","styleShadow","hairDye","shadowTuning","specBaseMix","nylon","nylonMask","nylonOrigin","nylonScale","catcher","catcherStyle","wallPlane","floorPlane","catcherSpan","leftContact","rightContact","frameCorner"].into_iter().filter_map(|k|gl.get_uniform_location(program,k).map(|l|(k,l))).collect();
        gl.uniform_1_i32(gl.get_uniform_location(program, "skinPalette").as_ref(), skin::UNIT as i32);
        gl.use_program(None);
        let shadow=Shadow::new(gl)?;
        let camera_depth=Shadow::new(gl)?;
        let post=match post::Post::new(gl,header){
            Ok(post)=>Some(post),
            Err(e)=>{eprintln!("OpenANImates HDR post-processing unavailable: {e}");None}
        };
        Ok(Self{program,vao,buffer,index_buffer,white,samplers,locations,resident:Mutex::default(),alternate:Mutex::default(),uploaded:Mutex::default(),caster529:Mutex::default(),nylon_textures:Mutex::default(),shadow,camera_depth:Mutex::new(camera_depth),post})
    }
    unsafe fn texture(gl:&glow::Context,w:i32,h:i32,bytes:&[u8])->Result<glow::Texture,String>{
        let texture=gl.create_texture()?;gl.bind_texture(glow::TEXTURE_2D,Some(texture));
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,w,h,0,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(bytes)));
        let error=gl.get_error();
        // Smaller copies for a surface drawn smaller than its image: without them fine patterns crawl.
        if error==glow::NO_ERROR {gl.generate_mipmap(glow::TEXTURE_2D);}
        if error!=glow::NO_ERROR {
            gl.delete_texture(texture);
            return Err(format!("Не удалось загрузить текстуру поверхности ({w}×{h}, OpenGL {error:#x})"));
        }
        Ok(texture)
    }
    pub unsafe fn install(&self,gl:&glow::Context,rig:&mut Rig)->Result<(),String>{
        self.install_into(gl,rig,&self.resident)
    }
    #[cfg(feature="desktop")]
    pub unsafe fn install_alternate(&self,gl:&glow::Context,rig:&mut Rig)->Result<(),String>{
        self.install_into(gl,rig,&self.alternate)
    }
    pub unsafe fn clear_alternate(&self,gl:&glow::Context) {
        if let Some(old)=self.alternate.lock().unwrap().take() {
            old.destroy(gl);
        }
    }
    unsafe fn install_into(&self,gl:&glow::Context,rig:&mut Rig,slot:&Mutex<Option<Resident>>)->Result<(),String>{
        let Some(owner) = &rig.fragments else { return Ok(()) };
        let mut resident=slot.lock().unwrap();
        if resident.as_ref().is_some_and(|r|Arc::ptr_eq(&r.owner,owner)){return Ok(());}
        // Startup can precede egui's first input frame. These textures belong to this GL context.
        let limit = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(0) as u32;
        if owner.max_side > limit {
            return Err(format!("Размер текстуры {} превышает лимит OpenGL {limit}", owner.max_side));
        }
        let mut source=owner.images.lock().unwrap();
        let mut textures=HashMap::new();
        for (&id,img) in source.as_ref().ok_or("Данные текстур недоступны")?{
            match Self::texture(gl,img.width() as i32,img.height() as i32,img.as_raw()){
                Ok(texture)=>{textures.insert(id,texture);}
                Err(e)=>{for (_,t) in textures{gl.delete_texture(t);}return Err(e);}
            }
        }
        source.take();
        let layers=owner.materials.iter().filter_map(|m|m.toon.as_ref());
        let caps=layers.clone().map(|t| [&t.additive_matcap,&t.shadow_matcap,&t.alpha_matcap].iter().filter(|l|l.texture.is_some()).count()).sum::<usize>();
        let outlines=layers.filter(|t|t.outline.width>0.).count();
        eprintln!("OpenANImates surface=fragment-gl installed primitives={} images={} matcap_layers={} outlined_primitives={} scene_light={} shadow_resolution={} point_light={} normal_mapped={} skin_shaded={} face_gradients={}",owner.materials.len(),textures.len(),caps,outlines,owner.light.is_some(),if owner.light.is_some(){SHADOW_SIZE}else{0},owner.light.is_some_and(|l|l.point.is_some()),owner.materials.iter().filter(|m|m.maps[10].is_some()).count(),owner.materials.iter().filter(|m|m.toon.as_ref().is_some_and(|t|t.skin.is_some())).count(),owner.materials.iter().filter(|m|m.maps[11].is_some()).count());
        let mut skin = None;
        rig.gpu_skin = None;
        rig.resident526_ready=false;
        if self.locations.contains_key("skinPalette") {
            if let Some((plan, bind)) = gpu_skin::Plan::build(rig, owner, limit as usize) {
                match skin::Buffers::new(gl, &bind) {
                    Ok(buffers) => {
                        eprintln!("OpenANImates GPU skinning: {} static triangles, {} joints",
                            bind.indices.len() / 3, bind.joints);
                        rig.resident526_ready=buffers.vao526().is_some();
                        skin = Some(buffers);
                        rig.gpu_skin = Some(plan);
                    }
                    Err(e) => eprintln!("OpenANImates GPU skin upload failed, using CPU: {e}"),
                }
            }
        }
        if let Some(old)=resident.replace(Resident{owner:owner.clone(),textures,skin}){old.destroy(gl);}
        for (_,map) in self.nylon_textures.lock().unwrap().drain() {gl.delete_texture(map.texture);}
        Ok(())
    }
    pub unsafe fn clear(&self,gl:&glow::Context){
        self.clear_alternate(gl);
        *self.uploaded.lock().unwrap()=Weak::new();
        if let Some(old)=self.resident.lock().unwrap().take(){old.destroy(gl);}
        for (_,map) in self.nylon_textures.lock().unwrap().drain() {gl.delete_texture(map.texture);}
    }
    pub unsafe fn destroy(&self,gl:&glow::Context){
        if let Some(p)=&self.post{p.destroy(gl);}
        gl.delete_framebuffer(self.shadow.fbo);gl.delete_texture(self.shadow.depth);
        {let depth=self.camera_depth.lock().unwrap();gl.delete_framebuffer(depth.fbo);gl.delete_texture(depth.depth);}
        self.clear(gl);for &s in &self.samplers{gl.delete_sampler(s);}
        gl.delete_buffer(self.index_buffer);
        gl.delete_texture(self.white);gl.delete_buffer(self.buffer);gl.delete_vertex_array(self.vao);gl.delete_program(self.program);
    }
    pub fn callback(self:&Arc<Self>,rect:egui::Rect,corner_radius:f32,geo:Arc<Geometry>,assets:Arc<Assets>)->egui::PaintCallback{
        let this=self.clone();
        egui::PaintCallback{rect,callback:Arc::new(eframe::egui_glow::CallbackFn::new(move|_,p| unsafe{this.draw(p.gl(),&geo,&assets,rect,corner_radius,None)}))}
    }
    pub(super) unsafe fn draw(&self,gl:&glow::Context,geo:&Arc<Geometry>,assets:&Arc<Assets>,
                              rect:egui::Rect,corner_radius:f32,mut room_pass:Option<&mut RoomPass<'_>>){
        let mut resident=self.resident.lock().unwrap();
        if resident.as_ref().is_none_or(|r|!Arc::ptr_eq(&r.owner,assets)) {
            drop(resident);
            resident=self.alternate.lock().unwrap();
        }
        let Some(res)=resident.as_ref().filter(|r|Arc::ptr_eq(&r.owner,assets))else{
            if let Some(draw)=room_pass { draw(None); }
            return;
        };
        let mut camera_depth=self.camera_depth.lock().unwrap();
        let mut mask_textures=self.nylon_textures.lock().unwrap();
        mask_textures.retain(|part,map| {
            if geo.nylon_masks.contains_key(part) {true}
            else {gl.delete_texture(map.texture);false}
        });
        gl.active_texture(glow::TEXTURE0+14);
        for (&part,mask) in &geo.nylon_masks {
            if let std::collections::hash_map::Entry::Vacant(entry)=mask_textures.entry(part) {
                let Ok(texture)=gl.create_texture() else {continue};
                entry.insert(NylonTexture {texture,source:Weak::new()});
            }
            let texture=mask_textures.get_mut(&part).unwrap();
            if texture.source.as_ptr()!=Arc::as_ptr(mask) {
                let bytes=std::slice::from_raw_parts(mask.pixels.as_ptr().cast::<u8>(),std::mem::size_of_val(mask.pixels.as_slice()));
                let unpack=gl.get_parameter_i32(glow::UNPACK_ALIGNMENT);
                gl.pixel_store_i32(glow::UNPACK_ALIGNMENT,1);
                gl.bind_texture(glow::TEXTURE_2D,Some(texture.texture));
                gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RG8 as i32,mask.size[0] as i32,mask.size[1] as i32,0,glow::RG,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(bytes)));
                gl.pixel_store_i32(glow::UNPACK_ALIGNMENT,unpack);
                texture.source=Arc::downgrade(mask);
            }
        }
        gl.bind_vertex_array(Some(self.vao));gl.bind_buffer(glow::ARRAY_BUFFER,Some(self.buffer));
        // Contiguous f32 attributes with the exact stride configured on the VAO.
        let mut uploaded=self.uploaded.lock().unwrap();
        let changed=uploaded.as_ptr()!=Arc::as_ptr(&geo.packet271);
        let mut caster529=self.caster529.lock().unwrap();
        let side529=super::rig::resident526_enabled()&&geo.room.is_some()
            &&geo.sidecar526.is_some()&&geo.skin.as_ref().is_some_and(|(p,_)|p.full_cpu502&&p.bind_vertices==21782
                &&p.draws.len()==16&&p.draws.iter().map(|d|d.count as usize).sum::<usize>()==80760)
            &&res.skin.as_ref().and_then(|b|b.vao526()).is_some();
        if changed||!side529{*caster529=None;}
        let mut caster_indices529=0usize;
        let time=(geo.room.is_some() && super::frame::avatar_probe()).then(std::time::Instant::now);
        if changed {
            let data=std::slice::from_raw_parts(geo.vertices.as_ptr().cast::<u8>(),std::mem::size_of_val(geo.vertices.as_slice()));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER,data,glow::STREAM_DRAW);
            let data = std::slice::from_raw_parts(geo.indices.as_ptr().cast::<u8>(), std::mem::size_of_val(geo.indices.as_slice()));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, data, glow::STREAM_DRAW);
            *uploaded=Arc::downgrade(&geo.packet271);
        }
        if let Some(at)=time {
            let bytes=if changed {(geo.vertices.len()+geo.indices.len()+geo.sidecar526.as_ref().map_or(0,Vec::len))*4} else {0};
            super::frame::avatar_metric(3, at.elapsed(), bytes, usize::from(changed));
        }
        gl.use_program(Some(self.program));gl.enable(glow::DEPTH_TEST);gl.depth_func(glow::LEQUAL);
        if let Some(side)=geo.sidecar526.as_deref(){
            let buffers=res.skin.as_ref().expect("RESIDENT526 resident VAO installed");
            buffers.upload526(gl,side,changed);
            // Uniform skinned remains false for CPU-exact sidecar, shared
            // shader consumes the actual original desktop clip coordinates.
        } else if let Some(((pose, to_view), buffers)) = geo.skin.as_ref().zip(res.skin.as_ref()) {
            buffers.bind(gl, pose, changed);
            gl.uniform_matrix_4_f32_slice(self.locations.get("skinToView"), false, &to_view.to_cols_array());
        } else if self.locations.contains_key("skinPalette") {
            gl.active_texture(glow::TEXTURE0 + skin::UNIT);
            gl.bind_sampler(skin::UNIT, None);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.white));
        }
        gl.active_texture(glow::TEXTURE0);
        gl.uniform_1_i32(self.locations.get("skinned"), 0);
        gl.depth_mask(true);
        gl.uniform_1_i32(self.locations.get("inRoom"), i32::from(geo.room.is_some()));
        if let Some(room) = &geo.room {
            gl.uniform_matrix_4_f32_slice(self.locations.get("roomProjection"), false, &room.projection.to_cols_array());
            gl.uniform_matrix_4_f32_slice(self.locations.get("roomWorld"), false, &room.world.to_cols_array());
            gl.uniform_matrix_4_f32_slice(self.locations.get("deskLamp"), false, &room.desk_lamp.to_cols_array());
            gl.uniform_4_f32_slice(self.locations.get("roomSources"), &room.sources);
            gl.uniform_4_f32_slice(self.locations.get("roomStrip"), &room.strip);
            gl.uniform_4_f32_slice(self.locations.get("zones"), &room.zones);
            gl.uniform_1_f32(self.locations.get("hallCurtain"),room.hall_curtain);
            gl.uniform_1_f32(self.locations.get("roomSash"),room.sash);
            gl.uniform_2_f32_slice(self.locations.get("roomSlope"),&room.slope);
            gl.uniform_4_f32(self.locations.get("roomMask"),0.,0.,0.,0.);
        } else {
            gl.clear_depth_f32(1.0);
            gl.clear(glow::DEPTH_BUFFER_BIT);
        }
        let light=geo.light;
        let style=light.style.unwrap_or_default();
        let additional=Vec3::from(style.additional_tint)*style.additional_gain;
        let key=Vec3::from(light.color)*(Vec3::splat(light.intensity)+light.additional_intensity*additional);
        let fill=light.point.map_or(Vec3::ZERO,|p|Vec3::from(p.color)*p.intensity*additional);
        for (name,[x,y,z]) in [("clipScale",geo.clip_scale),("clipOffset",geo.clip_offset),("lightDir",geo.light_direction.to_array()),("ambient",light.ambient),("lightColor",key.to_array()),("headLight",geo.head_light.to_array()),("pointPosition",geo.point.to_array()),("pointRadiance",fill.to_array()),("styleShadow",style.shadow_tint)]{
            gl.uniform_3_f32(self.locations.get(name),x,y,z);
        }
        gl.uniform_1_i32(self.locations.get("sceneLight"),i32::from(geo.has_light));
        gl.uniform_3_f32_slice(self.locations.get("shadowDirection"), &geo.shadow_direction.to_array());
        gl.uniform_1_f32(self.locations.get("metre"), geo.metre.max(0.0001));
        gl.uniform_3_f32(self.locations.get("frameCorner"), rect.width().max(1.), rect.height().max(1.), corner_radius.max(0.));
        gl.uniform_4_f32(self.locations.get("styleParams"),style.base_gain,style.shadow_strength,style.rim_mask,if light.style.is_some(){1.}else{0.});
        gl.uniform_1_f32(self.locations.get("pointRange"),light.point.map_or(0.,|p|p.range));
        gl.uniform_matrix_4_f32_slice(self.locations.get("shadowMatrix"),false,&geo.shadow_matrix.to_cols_array());
        // What throws a shadow is drawn a texel and a half behind itself, so that a cloth seen
        // from both sides does not shade itself in bands. Together with the step of the receiver
        // this is the clearance the scene it comes from keeps.
        let row=|i:usize|Vec3::new(geo.shadow_matrix.x_axis[i],geo.shadow_matrix.y_axis[i],geo.shadow_matrix.z_axis[i]).length();
        gl.uniform_1_f32(self.locations.get("casterBias"),2.6*2.*row(2)/(row(0).max(1e-6)*SHADOW_SIZE as f32));
        let update_shadow=(geo.has_light || geo.room.is_some()) && changed;
        let mut viewport=[0;4];
        let scissor=gl.is_enabled(glow::SCISSOR_TEST);
        let framebuffer=if update_shadow{
            gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
            let current=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(self.shadow.fbo));
            gl.viewport(0,0,SHADOW_SIZE,SHADOW_SIZE);gl.disable(glow::SCISSOR_TEST);
            gl.enable(glow::POLYGON_OFFSET_FILL);gl.polygon_offset(2.2,4.0);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            current
        }else{None};
        let fallback=Material{alpha:1.,double:true,power:2.,outline_mix:1.,..Default::default()};
        let plain=Toon::default();
        let skin_default=Skin::default();
        let mut post_frame=None;
        let mut room_depth=None;
        // Room-only QA pair: defer bindings unread by the opaque caster.
        static CASTER360_MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
        let actor_caster360=if cfg!(feature="room-dev") && geo.room.is_some() {
            *CASTER360_MODE.get_or_init(|| {
                if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
                    || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none(){return 0;}
                match std::env::var("OPENANI_QA_ACTORCAST360").as_deref(){
                    Ok("control")=>1,Ok("fast")=>2,_=>0
                }
            })
        } else {0};
        let (mut candidates360,mut skipped360,mut restored360)=(0usize,0usize,0usize);
        let mut signature360=0xcbf29ce484222325_u64;
        for pass in 0..7 {
            let caster=pass<3;
            let mut pending360=None;
            if caster && !update_shadow{continue;}
            // The portrait rim depth uses an orthographic camera. It is
            // unrelated to the perspective room and would paint a false rim.
            if pass==2 && geo.room.is_some() { continue; }
            if pass==2 && update_shadow{
                // As fine as the picture: a coarser depth shows on the rim as steps.
                let size=[viewport[2].clamp(1,8192),viewport[3].clamp(1,8192)];
                if camera_depth.size!=size {
                    if let Ok(fresh)=Shadow::sized(gl,size) {
                        gl.delete_framebuffer(camera_depth.fbo);gl.delete_texture(camera_depth.depth);
                        *camera_depth=fresh;
                    }
                }
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(camera_depth.fbo));
                gl.viewport(0,0,camera_depth.size[0],camera_depth.size[1]);
                gl.disable(glow::POLYGON_OFFSET_FILL);
                gl.clear(glow::DEPTH_BUFFER_BIT);
            }
            gl.uniform_1_i32(self.locations.get("cameraPass"),i32::from(pass==2));
            if pass==3 && update_shadow{
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,framebuffer);
                gl.viewport(viewport[0],viewport[1],viewport[2],viewport[3]);
                if scissor{gl.enable(glow::SCISSOR_TEST);}
                gl.disable(glow::POLYGON_OFFSET_FILL);
            }
            if pass==3 {
                if let Some(draw)=room_pass.take() {
                    let actor=geo.room.as_ref().map(|view| (self.shadow.depth,geo.shadow_matrix*view.world.inverse()));
                    // Actual caster paid exactly once for this immutable packet.
                    // Cache valid only until packet/actor source or shadow transform changes.
                    let matrix=geo.shadow_matrix.to_cols_array().map(f32::to_bits);
                    if update_shadow&&side529{
                        if caster_indices529==80760&&gl.get_error()==glow::NO_ERROR{
                            *caster529=Some(Caster529{packet:Arc::downgrade(&geo.packet271),matrix});
                        }else{*caster529=None;}
                    }
                    let exact=side529&&caster529.as_ref().is_some_and(|c|
                        c.packet.as_ptr()==Arc::as_ptr(&geo.packet271)&&c.matrix==matrix);
                    if exact{
                        static FIRST529:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                        FIRST529.get_or_init(||eprintln!("RESIDENT529 ACTUAL combined_admission=true caster_indices=80760 six_lanes=true gpu_skin_math=false current_packet=true prior_native_ab_exact=true manual_experiment=true"));
                    }
                    let _actor529=Actor529Scope::enter(if exact{actor}else{None});
                    let atlas=draw(actor);
                    drop(_actor529);
                    gl.use_program(Some(self.program));
                    gl.bind_vertex_array(Some(self.vao));
                    gl.enable(glow::DEPTH_TEST);
                    gl.depth_func(glow::LEQUAL);
                    if let Some(atlas)=atlas {
                        room_depth=Some(atlas.depth);
                        gl.uniform_4_f32_slice(self.locations.get("roomMask"),&atlas.enabled);
                        for (name,view) in ["roomSun","roomPendant","roomTask","roomHall"].into_iter().zip(atlas.views) {
                            gl.uniform_matrix_4_f32_slice(self.locations.get(name),false,&view.to_cols_array());
                        }
                    }
                }
            }
            // Orthographic portrait rim lighting and the room never run together.
            gl.active_texture(glow::TEXTURE0+15);
            gl.bind_sampler(15,None);
            gl.bind_texture(glow::TEXTURE_2D,Some(if caster {self.white} else {room_depth.unwrap_or(camera_depth.depth)}));
            if pass==3 {
                // Under the character: her shadow on the floor and the wall behind her.
                if let Some(catcher)=&geo.catcher {
                    gl.uniform_1_i32(self.locations.get("shadowPass"),0);
                    gl.uniform_1_i32(self.locations.get("catcher"),1);
                    gl.uniform_4_f32(self.locations.get("catcherStyle"),BACKDROP_SHADE,catcher.metre,catcher.unit[0],catcher.unit[1]);
                    gl.uniform_4_f32_slice(self.locations.get("wallPlane"),&catcher.wall);
                    gl.uniform_4_f32_slice(self.locations.get("floorPlane"),&catcher.floor);
                    gl.uniform_4_f32_slice(self.locations.get("leftContact"), &catcher.contacts[0]);
                    gl.uniform_4_f32_slice(self.locations.get("rightContact"), &catcher.contacts[1]);
                    gl.uniform_1_f32(self.locations.get("catcherSpan"),catcher.span);
                    gl.uniform_2_f32(self.locations.get("outlineStep"),0.,0.);
                    gl.active_texture(glow::TEXTURE0+13);
                    gl.bind_sampler(13,None);
                    gl.bind_texture(glow::TEXTURE_2D,Some(self.shadow.depth));
                    gl.disable(glow::DEPTH_TEST);gl.depth_mask(false);gl.disable(glow::CULL_FACE);gl.enable(glow::BLEND);
                    gl.draw_arrays(glow::TRIANGLES,catcher.start,catcher.count);
                    gl.uniform_1_i32(self.locations.get("catcher"),0);
                    gl.enable(glow::DEPTH_TEST);
                }
            }
            if pass==3 && light.style.is_some() && geo.room.is_none(){
                post_frame=self.post.as_ref().and_then(|p|p.begin(gl));
            }
            gl.uniform_1_i32(self.locations.get("shadowPass"),i32::from(caster));
            gl.active_texture(glow::TEXTURE0+13);
            gl.bind_sampler(13,None);
            gl.bind_texture(glow::TEXTURE_2D,if caster{Some(self.white)}else{Some(self.shadow.depth)});
            let outlines=pass==3 || pass==5;
            let transparent=pass==1 || pass>=5;
            gl.depth_mask(caster || !transparent);
            if transparent && !caster{gl.enable(glow::BLEND);}else{gl.disable(glow::BLEND);}
            let mut skinned = false;
            for range in if transparent{&geo.blend}else{&geo.solid}{
                let material=assets.materials.get(range.material);
                let m=material.unwrap_or(&fallback);
                let (override_toon, override_profile) = if geo.shader_preset == crate::profile::ShaderPreset::Model {
                    (None, m.profile)
                } else {
                    preset_toon_and_profile(geo.shader_preset, m.archetype, m.toon.as_ref(), m.profile)
                };
                let effective_toon = override_toon.as_ref().or(m.toon.as_ref());
                let t=effective_toon.unwrap_or(&plain);
                if outlines && (m.nylon || m.unlit || t.outline.width<=0.){continue;}
                if skinned != range.skinned {
                    let vao = if range.skinned {
                        let Some(buffers) = &res.skin else { continue };
                        if geo.sidecar526.is_some(){buffers.vao526().expect("RESIDENT526 preinstalled exact sidecar VAO")}else{buffers.vao}
                    } else { self.vao };
                    gl.bind_vertex_array(Some(vao));
                    skinned = range.skinned;
                    gl.uniform_1_i32(self.locations.get("skinned"),i32::from(skinned&&geo.sidecar526.is_none()));
                }
                // A single-sided surface throws its shadow by its far side: the lit side never shades itself.
                let far_side=outlines || pass<2;
                if outlines||!m.double{gl.enable(glow::CULL_FACE);gl.cull_face(if far_side{glow::FRONT}else{glow::BACK});}else{gl.disable(glow::CULL_FACE);}
                let u=|name:&str|self.locations.get(name);
                let mask=geo.nylon_masks.get(&range.material).zip(mask_textures.get(&range.material));
                let eligible360=actor_caster360!=0 && pass==0 && material.is_some()
                    && m.mode==0 && !m.nylon && mask.is_none();
                if eligible360 {
                    candidates360+=1;
                    for key in [range.material as u64,range.start as u64,range.count as u64,u64::from(range.skinned)] {
                        signature360=(signature360^key).wrapping_mul(0x100000001b3);
                    }
                }
                let skip360=eligible360 && actor_caster360==2;
                if skip360 {
                    // Keep only the last deferred assignment: every non-skipped
                    // material below sets both units before drawing, and the
                    // end-of-pass flush restores state before invoking room draw.
                    let map=m.maps[0];
                    let tex=map.and_then(|v|res.textures.get(&v.image).copied()).unwrap_or(self.white);
                    let detail=m.cheeks.then(||res.textures.get(&usize::MAX).copied()).flatten().unwrap_or(self.white);
                    pending360=Some((tex,self.samplers[map.map_or(0,|v|v.sampler)],detail));
                    skipped360+=1;
                } else {
                    pending360=None;
                    for (i,map) in m.maps.iter().take(if caster{1}else{m.maps.len()}).enumerate(){
                        let texture=map.and_then(|m|res.textures.get(&m.image).copied()).unwrap_or(self.white);
                        gl.active_texture(glow::TEXTURE0+i as u32);gl.bind_texture(glow::TEXTURE_2D,Some(texture));
                        gl.bind_sampler(i as u32,Some(self.samplers[map.map_or(0,|m|m.sampler)]));
                    }
                }
                gl.uniform_1_i32(u("nylon"),i32::from(m.nylon));
                gl.uniform_1_i32(u("nylonMask"),i32::from(mask.is_some()));
                let cheek_texture = m.cheeks.then(|| res.textures.get(&usize::MAX).copied()).flatten();
                if !skip360 {
                    gl.active_texture(glow::TEXTURE0+14);
                    gl.bind_sampler(14,self.samplers.last().copied());
                    gl.bind_texture(glow::TEXTURE_2D,Some(mask.map_or(cheek_texture.unwrap_or(self.white),|(_,texture)|texture.texture)));
                }
                gl.uniform_1_f32(u("blush"),if cheek_texture.is_some(){geo.blush}else{0.});
                if let Some((mask,_))=mask {
                    gl.uniform_2_f32(u("nylonOrigin"),mask.origin.x,mask.origin.y);
                    gl.uniform_2_f32(u("nylonScale"),mask.texels_per_uv.x,mask.texels_per_uv.y);
                }
                let vec3=|name:&str,v:[f32;3]|gl.uniform_3_f32(u(name),v[0],v[1],v[2]);
                let bit=|v|if v{1.}else{0.};
                let width=if outlines{t.outline.width*style.outline_width*geo.outline_scale}else{0.};
                gl.uniform_2_f32(u("outlineStep"),width*2./rect.width(),width*2./rect.height());
                gl.uniform_4_f32(u("alphaMode"),m.alpha,m.cutoff,if material.is_none()&&transparent{2.}else{m.mode as f32},bit(material.is_none()));
                if caster{
                    gl.draw_elements(glow::TRIANGLES, range.count, glow::UNSIGNED_INT, range.start * 4);
                    if side529&&range.skinned{caster_indices529+=range.count as usize;}
                    continue;
                }
                gl.uniform_4_f32(u("lighting"),t.threshold,t.softness,bit(effective_toon.is_some()),bit(m.unlit));
                let hair_mode = if !m.hair { 0. } else if m.authored_toon || m.gold { 1. } else { 2. };
                gl.uniform_4_f32(u("surface"),m.power,m.ao,hair_mode,bit(outlines));
                gl.uniform_4_f32(u("emissive"),m.emissive[0],m.emissive[1],m.emissive[2],m.emissive[3]);
                gl.uniform_1_f32(u("outlineMix"),m.outline_mix);
                gl.uniform_2_f32(u("normalInfo"),bit(m.maps[10].is_some()),m.normal_scale);
                let skin=t.skin.as_ref().unwrap_or(&skin_default);
                let mix=geo.hair_dye_mix.clamp(0.,1.);
                let (dye_blended, dye_strength) = if hair_mode > 1.5 {
                    let from_active = f32::from(geo.hair_dye_from.is_some());
                    let to_active = f32::from(geo.hair_dye.is_some());
                    let strength = from_active + (to_active - from_active) * mix;
                    let rgb = match (geo.hair_dye_from, geo.hair_dye) {
                        (Some(a), Some(b)) => [
                            a[0] + (b[0] - a[0]) * mix,
                            a[1] + (b[1] - a[1]) * mix,
                            a[2] + (b[2] - a[2]) * mix,
                        ],
                        (Some(a), None) => a,
                        (None, Some(b)) => b,
                        (None, None) => m.base,
                    };
                    (rgb, strength)
                } else {
                    let dye_color=|opt:Option<[f32;3]>|opt.map_or(m.base,|dye|if m.gold{[dye[0]*0.84,dye[1]*1.07,dye[2]*1.47]}else{dye});
                    let dye_from=dye_color(geo.hair_dye_from);
                    let dye_to=dye_color(geo.hair_dye);
                    ([
                        dye_from[0]+(dye_to[0]-dye_from[0])*mix,
                        dye_from[1]+(dye_to[1]-dye_from[1])*mix,
                        dye_from[2]+(dye_to[2]-dye_from[2])*mix,
                    ], 1.)
                };
                gl.uniform_4_f32(u("hairDye"),dye_blended[0],dye_blended[1],dye_blended[2],dye_strength);
                vec3("shadowColor",t.shadow_color);vec3("specColor",m.spec);vec3("outlineColor",skin.outline_color.unwrap_or(t.outline.color));
                gl.uniform_3_f32(
                    u("shadowTuning"),
                    light.self_shadow.map_or(1., |shadow| shadow.radius),
                    (t.self_shadow_strength * geo.self_shadow_scale).clamp(0., 1.),
                    t.shadow_value.clamp(0., 1.),
                );
                // Hair has always taken most of its own colour into its shine; other surfaces shine white unless told.
                gl.uniform_1_f32(u("specBaseMix"),t.specular_base_mix.unwrap_or(if m.hair{0.856}else{0.}).clamp(0.,1.));
                let params=override_profile;
                let rim_color=params.map_or(skin.rim_color,|p|p.rim_color);
                vec3("scatterColor",skin.scatter_color);vec3("rimColor",(Vec3::from(rim_color)*Vec3::from(style.rim_tint)).to_array());
                gl.uniform_4_f32(u("skinShape"),skin.diffusion,params.map_or(skin.rim_intensity,|p|p.rim_intensity)*style.rim_gain,skin.rim_threshold,skin.rim_softness);
                gl.uniform_1_f32(u("rimBaseMix"),params.map_or(skin.rim_base_mix,|p|p.rim_base_mix));
                gl.uniform_1_f32(u("rimMasked"),bit(params.is_some_and(|p|p.rim_masked)&&t.additive_matcap.mask.is_some()));
                gl.uniform_3_f32(u("rimDepth"),if geo.room.is_some() { 0. } else { params.map_or(0.,|p|p.rim_width*3.2) },params.map_or(0.,|p|p.rim_bias),params.map_or(0.,|p|p.rim_spread));
                gl.uniform_2_f32(u("shadowHSV"),params.map_or(1.,|p|p.shadow_strength),params.map_or(0.2,|p|p.saturation));
                let face=&skin.face_shadow;
                gl.uniform_4_f32(u("faceParams"),face.offset,face.threshold,face.softness,if face.texture.is_some(){face.strength}else{0.});
                gl.uniform_1_i32(u("faceReplace"),i32::from(face.replace_geometry));
                let a=&t.additive_matcap;let s=&t.shadow_matcap;let c=&t.alpha_matcap;
                let strength=|layer:&Layer|if layer.texture.is_some(){layer.intensity}else{0.};
                gl.uniform_4_f32(u("addStyle"),strength(a),a.base_mix,a.bright_cutoff,bit(a.invert_mask&&a.mask.is_some()));
                gl.uniform_2_f32(u("maskRange"),a.mask_range[0],a.mask_range[1]);
                gl.uniform_4_f32(u("capStyle"),strength(s),bit(s.invert_mask&&s.mask.is_some()),strength(c),bit(c.invert_mask&&c.mask.is_some()));
                vec3("addTint",a.tint);vec3("alphaTint",c.tint);
                gl.draw_elements(glow::TRIANGLES, range.count, glow::UNSIGNED_INT, range.start * 4);
            }
            if let Some((base,sampler,detail))=pending360 {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D,Some(base));
                gl.bind_sampler(0,Some(sampler));
                gl.active_texture(glow::TEXTURE0+14);
                gl.bind_sampler(14,self.samplers.last().copied());
                gl.bind_texture(glow::TEXTURE_2D,Some(detail));
                restored360+=1;
            }
            if skinned {
                gl.bind_vertex_array(Some(self.vao));
                gl.uniform_1_i32(self.locations.get("skinned"), 0);
            }
        }
        if candidates360>0 {
            static LOG360:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            LOG360.get_or_init(||eprintln!("ACTORCAST360 mode={actor_caster360} candidates={candidates360} skipped={skipped360} restored={restored360} signature={signature360:016x}"));
        }
        if self.locations.contains_key("skinPalette") {
            gl.active_texture(glow::TEXTURE0 + skin::UNIT);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
        if room_depth.is_some() {
            gl.active_texture(glow::TEXTURE0+15);
            gl.bind_texture(glow::TEXTURE_2D,None);
        }
        for i in 0..16{gl.bind_sampler(i,None);}
        if let (Some(post),Some(frame))=(&self.post,post_frame){post.finish(gl,frame,style.bloom);}
        gl.active_texture(glow::TEXTURE0);gl.depth_mask(true);gl.disable(glow::DEPTH_TEST);gl.disable(glow::CULL_FACE);
        gl.cull_face(glow::BACK);gl.enable(glow::BLEND);gl.bind_vertex_array(None);gl.use_program(None);
    }
}

#[cfg(test)]
#[test]
#[ignore="explicit pinned Miyabi required; CPU opaque packet census, not optimization"]
fn pack363_opaque_structure_census(){
    use std::{hint::black_box,time::Instant};
    use super::rig::{CarryKind,RoomMotion,grab};
    use crate::{Companion,Target};
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit Miyabi");
    let mut rig=super::rig::Rig::open_for_window(std::path::Path::new(&file),true).expect("open fragments");
    rig.headless_texture_ids=true;
    let assets=rig.fragments.as_ref().expect("real avatar material asset").clone();
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1920.,1080.));
    let view=View::new(rect,1.,crate::Pose::Front);
    type Witness=(Vec<(usize,i32,i32)>,Vec<u32>,usize,Vec<[u32;18]>,Vec<[u32;6]>);
    let p90=|samples:&mut [f64]|{samples.sort_by(f64::total_cmp);samples[(samples.len()*90/100).saturating_sub(1)]};
    let mut all_times=Vec::with_capacity(140);
    let mut totals=[0usize;7];
    for stage in ["idle","walk","touch","carry","seated","speech","cloth"]{
        let mut state=Companion::default();
        state.runtime_hem=rig.has_skirt();
        let mut cloth=super::skirt::Simulation::default();
        let mut nylon=super::nylon::Simulator::default();
        let mut grab=grab::Grab::default();
        rig.room_pose=Some(RoomMotion::default());
        rig.speech=Default::default();
        let hand=rig.frame(None,&state,None).anchor(Target::RightHand).expect("right hand");
        let mut previous:Option<Witness>=None;
        let mut times=Vec::with_capacity(20);
        let mut stat=[0usize;7];
        for i in 0..20 {
            let step=i as f32*0.016;
            let mut room_pose=RoomMotion{idle:step,phase:step,..Default::default()};
            let mut reach=None;
            match stage {
                "walk"=>{room_pose.travel=Vec3::Z*0.5;room_pose.stride=0.65;room_pose.phase=i as f32*0.18;},
                "touch"=>{
                    if i==2{state.press(Target::RightHand).expect("press hand");}
                    if (2..16).contains(&i){reach=Some((Target::RightHand,hand+Vec3::new(0.08,0.07,0.05)*((i-2) as f32/12.)));}
                    if i==16{state.release().expect("release hand");}
                },
                "carry"=>if (2..18).contains(&i){room_pose.carry=Some((CarryKind::Shoulder,((i-2) as f32/7.).min(1.)));},
                "seated"=>{if i==2{state.ledge_seated=true;state.advance(650);}if i==18{state.ledge_seated=false;}},
                "speech"=>{rig.speech=super::SpeechPose{vowels:[0.8*(i%10) as f32/9.,0.1,0.,0.,0.],..Default::default()};},
                "cloth"=>{
                    room_pose.bend=0.25*(step*6.).sin();
                    cloth.blow(super::skirt::Wind{place:Vec3::ZERO,direction:Vec3::X,forward:Vec3::Z,radius:3.,strength:2.5,turbulence:0.},Vec3::ZERO);
                },
                _=>{}
            }
            rig.room_pose=Some(room_pose);
            state.advance(16);
            grab.set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            let model=rig.frame_interactive(None,&state,reach,None,&mut nylon,&mut cloth,&mut grab,false);
            assert!(!model.faces.is_empty(),"Miyabi pose must emit CPU faces");
            if stage=="carry" && i==12{assert!(model.carry_points.is_some());}
            let at=Instant::now();
            let geo=black_box(Geometry::with_pack_variant281(&model,&[],assets.as_ref(),view,rect,
                Default::default(),Some(RoomView{
                    projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
                    slope:[0.2,0.1],sources:[0.7,0.2,0.1,0.],strip:[0.;4],zones:[0.;4],hall_curtain:0.2,sash:0.,
                }),None,true,1));
            let ms=at.elapsed().as_secs_f64()*1000.;
            times.push(ms);all_times.push(ms);
            assert!(!geo.solid.is_empty() && geo.solid.iter().all(|r|!r.skinned));
            let ranges:Vec<_>=geo.solid.iter().map(|r|(r.material,r.start,r.count)).collect();
            let end=geo.solid.iter().map(|r|(r.start+r.count) as usize).max().unwrap();
            assert_eq!(ranges.first().unwrap().1,0);
            assert!(ranges.windows(2).all(|w|w[0].1+w[0].2==w[1].1));
            let indices=geo.indices[..end].to_vec();
            let vertices=indices.iter().copied().max().expect("opaque IBO") as usize+1;
            let lanes=&geo.vertices[..vertices*FLOATS_PER_VERTEX];
            let static_lanes:Vec<[u32;18]>=lanes.chunks_exact(FLOATS_PER_VERTEX)
                .map(|v|std::array::from_fn(|j|v[6+j].to_bits())).collect();
            let posed_lanes:Vec<[u32;6]>=lanes.chunks_exact(FLOATS_PER_VERTEX)
                .map(|v|std::array::from_fn(|j|v[j].to_bits())).collect();
            if let Some((old_ranges,old_ibo,old_extent,old_static,old_pose))=&previous{
                stat[0]+=1;
                if ranges==*old_ranges && indices==*old_ibo && vertices==*old_extent{
                    stat[1]+=1;
                    let steady=static_lanes.iter().zip(old_static).filter(|(a,b)|a==b).count();
                    stat[2]+=usize::from(steady==vertices);
                    stat[3]+=steady*18*std::mem::size_of::<u32>();
                    stat[4]+=vertices*18*std::mem::size_of::<u32>();
                    stat[5]+=usize::from(posed_lanes!=*old_pose);
                    stat[6]+=std::mem::size_of_val(indices.as_slice());
                }
            }
            previous=Some((ranges,indices,vertices,static_lanes,posed_lanes));
        }
        for i in 0..totals.len(){totals[i]+=stat[i];}
        let [pairs,structural,static_exact,static_bytes,eligible_bytes,pose_changed,stable_ibo_bytes]=stat;
        eprintln!("PACK363_STAGE stage={stage} frames=20 pairs={pairs} structural={structural} static_exact={static_exact} static_bytes={static_bytes} eligible_bytes={eligible_bytes} pose_changed={pose_changed} stable_ibo_bytes={stable_ibo_bytes} pack_p90_ms={:.6}",p90(&mut times));
    }
    let [pairs,structural,static_exact,static_bytes,eligible_bytes,pose_changed,stable_ibo_bytes]=totals;
    assert_eq!(pairs,133);assert!(pose_changed>0,"not an evolving pose");
    eprintln!("PACK363_CENSUS frames=140 stages=7 pairs={pairs} structural={structural} static_exact={static_exact} static_bytes={static_bytes} eligible_bytes={eligible_bytes} pose_changed={pose_changed} stable_ibo_bytes={stable_ibo_bytes} pack_p90_ms={:.6}",p90(&mut all_times));
}

#[cfg(all(not(test),feature="room-dev"))]
fn record_partpack370(mode:u8,reused:bool,verified:bool,opaque:usize,blend:usize,cert:usize,stats:[usize;4]){
    static LOG:std::sync::OnceLock<Mutex<[usize;12]>>=std::sync::OnceLock::new();
    let mut x=LOG.get_or_init(||Mutex::new([0;12])).lock().unwrap();
    // Frames here are Geometry calls for the actual current Model only.
    // Reused packets are counted separately, not as new work or false hits.
    let [hits,built,planned,vertices]=stats;
    assert!(planned<=opaque);
    x[0]+=1;x[1]+=usize::from(!reused);x[2]+=usize::from(reused);x[3]+=hits;
    x[4]+=built;x[5]+=opaque;x[6]+=planned;x[7]+=opaque-planned;x[8]+=blend;
    x[9]+=cert;x[10]+=vertices;x[11]+=usize::from(verified);
    if x[0]==1 || x[0]%120==0 {
        eprintln!("PARTPACK370_SUM mode={mode} calls={} packed={} reused={} hits={} built={} opaque={} planned={} fallback={} blend={} certified={} vertices={} verified={}",
            x[0],x[1],x[2],x[3],x[4],x[5],x[6],x[7],x[8],x[9],x[10],x[11]);
    }
}

#[cfg(test)]
#[test]
fn partpack368_rejects_normal_seam_and_split(){
    let mut model=Model{
        unique:vec![Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::ONE],
        indexed:vec![[0,1,2],[1,3,2]],
        ..Model::default()
    };
    let color=egui::Color32::from_rgb(40,90,120);
    for tri in &model.indexed{
        model.faces.push(super::scene::Face{vertices:tri.map(|i|model.unique[i as usize]),color,target:None});
        model.fragment_faces.push(Face{part:0,ids:tri.map(|i|i as usize),blend:None,normals:[Vec3::Z;3],
            double_sided:false,skin:false,hair:false});
        model.surfaces.push(None);
    }
    let run=PackRun368{material:0,first:0,triangles:2,base:0,vertices:4,generation:1,index_addr:1,uv_addr:2,textured:false,color,skin:false};
    let mat=Material::default();
    let p=PartPlan368::build(run,&model,&mat).expect("ordinary run");
    assert_eq!(p.local_indices,[0,1,2,1,3,2]);
    // Same local source, different face normal means different exact stock slots.
    model.fragment_faces[1].normals[0]=Vec3::X;
    assert!(PartPlan368::build(run,&model,&mat).is_none());
    model.fragment_faces[1].normals[0]=Vec3::Z;
    model.fragment_faces[1].blend=Some([Vec3::X,Vec3::Y,Vec3::Z]);
    assert!(PartPlan368::build(run,&model,&mat).is_none());
    model.fragment_faces[1].blend=None;
    model.fragment_faces[1].normals[0]=Vec3::ZERO;
    assert!(PartPlan368::build(run,&model,&mat).is_none());
    model.fragment_faces[1].normals[0]=Vec3::Z;
    model.indexed[1][0]=0;
    assert!(PartPlan368::build(run,&model,&mat).is_none());
    // In a real test a new asset allocation owns a separate plan map;
    // immutable array identity and source shape invalidate a changed plan.
    let variant=PackRun368{index_addr:3,..run};
    assert!(!run.same_source(variant));
    assert!(!run.same_source(PackRun368{generation:2,..run}));
}
#[cfg(test)]
#[test]
#[ignore="pinned Miyabi fixture; actual same-model A/B CPU only, never GPU"]
fn partpack368_miyabi_cpu_bench(){
    use std::{hint::black_box,time::Instant};
    use super::rig::{CarryKind,RoomMotion,grab};
    use crate::{Companion,Target};
    let file=std::env::var_os("OPENANI_QA_BOUNDS289_MODEL").expect("explicit pinned Miyabi");
    let mut rig=super::rig::Rig::open_for_window(std::path::Path::new(&file),true).expect("open fragments");
    rig.headless_texture_ids=true;
    let assets=rig.fragments.as_ref().expect("asset").clone();
    assert!(assets.partpack368.lock().unwrap().is_empty());
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1920.,1080.));
    let view=View::new(rect,1.,crate::Pose::Front);
    let quant=|t:&mut [f64]|{
        t.sort_by(f64::total_cmp);
        [t[(t.len()-1)/2],t[(t.len()*90/100).saturating_sub(1)],t[(t.len()*99/100).saturating_sub(1)]]
    };
    let mut all=[Vec::with_capacity(224),Vec::with_capacity(224)];
    let mut overhead=Vec::with_capacity(224);let mut net=Vec::with_capacity(224);let mut total=[0usize;4];
    let mut changed=0usize;
    UV344_TEST.with(|x|x.set(false));PACK355_TEST.with(|x|x.set(false));
    for stage in ["idle","walk","touch","carry","seated","speech","cloth"]{
        let mut state=Companion::default();
        state.runtime_hem=rig.has_skirt();
        let mut cloth=super::skirt::Simulation::default();
        let mut nylon=super::nylon::Simulator::default();
        let mut grab=grab::Grab::default();
        rig.room_pose=Some(RoomMotion::default());rig.speech=Default::default();
        let hand=rig.frame(None,&state,None).anchor(Target::RightHand).expect("right hand");
        let mut times=[Vec::with_capacity(32),Vec::with_capacity(32)];
        let mut stats=[0usize;4];let mut warm_hits=0usize;
        let mut prior:Option<Vec<[u32;6]>>=None;
        // Eight warmups per state. Measured controls and candidates get the
        // identical immutable current Model, then discard both.
        for i in 0..40{
            let step=i as f32*0.016;let mut reach=None;
            let mut room_pose=RoomMotion{idle:step,phase:step,..Default::default()};
            match stage {
                "walk"=>{room_pose.travel=Vec3::Z*0.5;room_pose.stride=0.65;room_pose.phase=i as f32*0.18;},
                "touch"=>{
                    if i==6{state.press(Target::RightHand).expect("press");}
                    if (6..34).contains(&i){reach=Some((Target::RightHand,hand+Vec3::new(0.08,0.07,0.05)*((i-6) as f32/28.)));}
                    if i==34{state.release().expect("release");}
                },
                "carry"=>if (6..34).contains(&i){room_pose.carry=Some((CarryKind::Shoulder,((i-6) as f32/7.).min(1.)));},
                "seated"=>{if i==6{state.ledge_seated=true;state.advance(650);}if i==34{state.ledge_seated=false;}},
                "speech"=>{rig.speech=super::SpeechPose{vowels:[0.8*(i%10) as f32/9.,0.1,0.,0.,0.],..Default::default()};},
                "cloth"=>{
                    room_pose.bend=0.25*(step*6.).sin();
                    cloth.blow(super::skirt::Wind{place:Vec3::ZERO,direction:Vec3::X,forward:Vec3::Z,radius:3.,strength:2.5,turbulence:0.},Vec3::ZERO);
                },
                _=>{}
            }
            rig.room_pose=Some(room_pose);state.advance(16);
            grab.set(grab::Input{rotation:Quat::IDENTITY,pixels:rig.pixels(360.),now_ms:state.now()});
            PACK368_META_NS.with(|x|x.set(0));PACK368_META.with(|x|x.set(true));
            let model=rig.frame_interactive(None,&state,reach,None,&mut nylon,&mut cloth,&mut grab,false);
            PACK368_META.with(|x|x.set(false));
            let meta=PACK368_META_NS.with(|x|x.get()) as f64/1e6;
            assert!(!model.faces.is_empty());
            if stage=="carry" && i==18 {assert!(model.carry_points.is_some());}
            let room=||RoomView{projection:Mat4::IDENTITY,world:Mat4::IDENTITY,desk_lamp:Mat4::IDENTITY,
                slope:[0.2+step*0.01,0.1],sources:[0.7,0.2,0.1,0.],strip:[0.;4],zones:[0.;4],hall_curtain:0.2,sash:0.};
            let mut pair:[Option<Geometry>;2]=[None,None];
            for arm in [i%2,1-i%2]{
                PACK368_ON.with(|x|x.set(arm==1));
                PACK368_STATS.with(|x|x.set([0;4]));
                let at=Instant::now();
                let g=black_box(Geometry::with_pack_variant281(&model,&[],assets.as_ref(),view,rect,
                    Default::default(),Some(room()),None,true,1));
                let ms=at.elapsed().as_secs_f64()*1000.;
                let n=PACK368_STATS.with(|x|x.get());
                if arm==0{assert_eq!(n,[0;4]);}
                if i<8 && arm==1{warm_hits+=n[0];}
                if i>=8{
                    times[arm].push(ms);
                    all[arm].push(ms);
                    if arm==1{for k in 0..4{stats[k]+=n[k];}
                        overhead.push(meta);net.push(ms+meta);
                    }
                }
                pair[arm]=Some(g);
            }
            let [a,b]=pair.map(|g|g.expect("paired A/B"));
            assert_eq!(a.vertices.len(),b.vertices.len(),"stage={stage} frame={i} vertex length");
            assert!(a.vertices.iter().zip(&b.vertices).all(|(x,y)|x.to_bits()==y.to_bits()),"stage={stage} frame={i} VBO bits");
            assert_eq!(a.indices,b.indices,"IBO");assert_eq!(a.solid,b.solid,"solid");assert_eq!(a.blend,b.blend,"blend");
            assert_eq!(a.shadow_matrix.to_cols_array().map(f32::to_bits),b.shadow_matrix.to_cols_array().map(f32::to_bits));
            assert_eq!(a.clip_scale.map(f32::to_bits),b.clip_scale.map(f32::to_bits));
            assert_eq!(a.clip_offset.map(f32::to_bits),b.clip_offset.map(f32::to_bits));
            let current:Vec<[u32;6]>=a.vertices.chunks_exact(FLOATS_PER_VERTEX)
                .map(|v|std::array::from_fn(|k|v[k].to_bits())).collect();
            changed+=usize::from(prior.as_ref().is_some_and(|p|*p!=current));prior=Some(current);
        }
        for k in 0..4{total[k]+=stats[k];}
        let a=quant(&mut times[0]);let b=quant(&mut times[1]);
        eprintln!("PARTPACK368_STAGE stage={stage} pairs=32 warm_hits={warm_hits} hits={} built={} faces={} vertices={} control={a:?} candidate={b:?} exact=1",
            stats[0],stats[1],stats[2],stats[3]);
    }
    PACK368_ON.with(|x|x.set(false));PACK368_META.with(|x|x.set(false));
    assert_eq!(all[0].len(),224);assert_eq!(all[1].len(),224);assert_eq!(overhead.len(),224);
    // No silent no-op, stale pose, or synthetic-only pass.
    assert!(total[0]>0 && total[2]>0 && total[3]>0 && changed>0,
        "PartPack368 no actual cache-hit workload or pose change");
    let a=quant(&mut all[0]);let b=quant(&mut all[1]);let m=quant(&mut overhead);let n=quant(&mut net);
    eprintln!("PARTPACK368_RESULT pairs=224 stages=7 exact=1 hits={} built={} faces={} vertices={} changed={changed} control={a:?} candidate={b:?} certificate_cost_ms={m:?} candidate_plus_cert={n:?}",
        total[0],total[1],total[2],total[3]);
}
