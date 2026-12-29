//! Native DX12 frame submission. All FFI calls run on the window thread.
use super::*;
use std::sync::atomic::Ordering;
#[repr(C)]
struct Image {
    pixels: *const u8,
    width: u32,
    height: u32,
    sampler: u32,
}
#[repr(C)]
struct Draw {
    first: u32,
    count: u32,
    image: u32,
    double_sided: u32,
    params: [f32; 12],
}
#[repr(C)]
struct Frame {
    vertices: *const f32,
    indices: *const u32,
    draws: *const Draw,
    fixed: *const [f32; 4],
    dynamic: *const [f32; 4],
    nv: u32,
    ni: u32,
    ns: u32,
    nd: u32,
    nfixed: u32,
    ndynamic: u32,
    width: u32,
    height: u32,
    data: [[f32; 4]; 48],
    materials: *const [[f32; 4]; 32],
    masks: *const Image,
    count: u32,
}
// Armed only by the explicit hidden correctness test. Hash actual FFI
// payloads immediately before ani_frame, never production draws or a
// user's screen. Layout serial is CPU upload identity, not visual input.
#[cfg(test)]
#[derive(Clone,Debug,PartialEq,Eq)]
pub(in super::super) struct TestFrameFingerprint {
    pub payload:[[u8;32];9],
    pub layout_serial:u32,
}
#[cfg(test)]
thread_local!{
    static FRAME_HASH_REQUEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static FRAME_HASH:std::cell::RefCell<Option<TestFrameFingerprint>>=const{std::cell::RefCell::new(None)};
}
#[cfg(test)]
pub(in super::super) fn request_test_frame_fingerprint(){
    FRAME_HASH.with(|v|v.borrow_mut().take());FRAME_HASH_REQUEST.with(|v|v.set(true));
}
#[cfg(test)]
pub(in super::super) fn take_test_frame_fingerprint()->Option<TestFrameFingerprint>{
    FRAME_HASH.with(|v|v.borrow_mut().take())
}
#[cfg(test)]
unsafe fn hash_ffi_pod<T>(data:&[T])->[u8;32]{
    use sha2::Digest;
    // All callers below supply fully initialized, padding-free ABI arrays.
    sha2::Sha256::digest(std::slice::from_raw_parts(data.as_ptr().cast::<u8>(),
        std::mem::size_of_val(data))).into()
}
extern "C" {
    fn ani_setup_fx(images: *const Image, n: u32) -> i32;
    fn ani_frame(frame: *const Frame) -> i32;
    fn ani_capture_prop(frame:*const Frame,pixels:*mut u8,len:usize,reference:u32)->i32;
    fn ani_close();
}
pub(super) unsafe fn close() {
    ani_close();
    super::direct::invalidate();
}
pub(super) unsafe fn install(
    owner: &Assets,
    src: &HashMap<usize, image::RgbaImage>,
) -> Result<(), String> {
    super::direct::invalidate();
    let white = [255u8; 4];
    let empty = || Image {
        pixels: white.as_ptr(),
        width: 1,
        height: 1,
        sampler: 0,
    };
    let mut images = Vec::new();
    for m in &owner.materials {
        for map in m.maps {
            images.push(
                map.and_then(|map| {
                    src.get(&map.image).map(|im| Image {
                        pixels: im.as_raw().as_ptr(),
                        width: im.width(),
                        height: im.height(),
                        sampler: map.sampler as u32,
                    })
                })
                .unwrap_or_else(empty),
            );
        }
        images.push(
            src.get(&usize::MAX)
                .filter(|_| m.cheeks)
                .map(|im| Image {
                    pixels: im.as_raw().as_ptr(),
                    width: im.width(),
                    height: im.height(),
                    sampler: 0,
                })
                .unwrap_or_else(empty),
        );
    }
    for _ in 0..14 {
        images.push(empty());
    }
    if ani_setup_fx(images.as_ptr(), images.len() as u32) == 0 {
        return Err("DX12 init failed. See dx12.log".into());
    }
    super::super::gpu_skin::VALIDATED.store(false, Ordering::Relaxed);
    Ok(())
}
pub(super) unsafe fn draw(g: &Geometry, a: &Assets, w: i32, h: i32, r: egui::Rect, corner: f32) {
    submit(g,a,w,h,r,corner,None);
}
pub(super) unsafe fn capture(g:&Geometry,a:&Assets,w:i32,h:i32,r:egui::Rect,reference:bool)->Option<Vec<u8>>{
    if !(1..=1024).contains(&w)||!(1..=1024).contains(&h)||g.gpu_skin.is_some()||g.vertices.is_empty(){return None;}
    let mut out=vec![0;w as usize*h as usize*4];
    (submit(g,a,w,h,r,0.,Some((&mut out,reference)))==1).then_some(out)
}
unsafe fn submit(g: &Geometry, a: &Assets, w: i32, h: i32, r: egui::Rect, corner: f32, capture:Option<(&mut [u8],bool)>)->i32 {
    if w <= 0 || h <= 0 {
        return 0;
    }
    let plain = Toon::default();
    let fallback = Material {
        alpha: 1.,
        double: true,
        power: 2.,
        outline_mix: 1.,
        ..Default::default()
    };
    let light = g.light;
    let style = light.style.unwrap_or_default();
    let bit = |v: bool| if v { 1. } else { 0. };
    let skin_default = Skin::default();
    let mut masks = Vec::new();
    let materials = a
        .materials
        .iter()
        .chain(std::iter::once(&fallback))
        .enumerate()
        .map(|(index, m)| {
            let mut p = [[0f32; 4]; 32];
            let (override_toon, params) = if g.shader_preset == crate::profile::ShaderPreset::Model
            {
                (None, m.profile)
            } else {
                preset_toon_and_profile(g.shader_preset, m.archetype, m.toon.as_ref(), m.profile)
            };
            let effective_toon = override_toon.as_ref().or(m.toon.as_ref());
            let t = effective_toon.unwrap_or(&plain);
            let skin = t.skin.as_ref().unwrap_or(&skin_default);
            let hair_mode = if !m.hair {
                0.
            } else if m.authored_toon || m.gold {
                1.
            } else {
                2.
            };
            let mix = g.hair_dye_mix.clamp(0., 1.);
            let (dye_blended, dye_strength) = if hair_mode > 1.5 {
                let from_active = f32::from(g.hair_dye_from.is_some());
                let to_active = f32::from(g.hair_dye.is_some());
                let strength = from_active + (to_active - from_active) * mix;
                let rgb = match (g.hair_dye_from, g.hair_dye) {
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
                let dye_color = |opt: Option<[f32; 3]>| {
                    opt.map_or(m.base, |dye| {
                        if m.gold {
                            [dye[0] * 0.84, dye[1] * 1.07, dye[2] * 1.47]
                        } else {
                            dye
                        }
                    })
                };
                let dye_from = dye_color(g.hair_dye_from);
                let dye_to = dye_color(g.hair_dye);
                (
                    [
                        dye_from[0] + (dye_to[0] - dye_from[0]) * mix,
                        dye_from[1] + (dye_to[1] - dye_from[1]) * mix,
                        dye_from[2] + (dye_to[2] - dye_from[2]) * mix,
                    ],
                    1.,
                )
            };

            let a1 = &t.additive_matcap;
            let s = &t.shadow_matcap;
            let c = &t.alpha_matcap;
            let strength = |l: &Layer| if l.texture.is_some() { l.intensity } else { 0. };
            let face = &skin.face_shadow;
            let mask = g.nylon_masks.get(&index);
            let width = if m.nylon || m.unlit {
                0.
            } else {
                t.outline.width * style.outline_width * g.outline_scale
            };
            p[0] = [
                m.alpha,
                m.cutoff,
                m.mode as f32,
                bit(index == a.materials.len()),
            ];
            p[1] = [
                t.threshold,
                t.softness,
                bit(effective_toon.is_some()),
                bit(m.unlit),
            ];
            p[2] = [m.power, m.ao, hair_mode, width];
            p[3] = m.emissive;
            p[4] = [
                m.outline_mix,
                bit(m.maps[10].is_some()),
                m.normal_scale,
                dye_strength,
            ];
            p[5][..3].copy_from_slice(&dye_blended);
            p[6][..3].copy_from_slice(&t.shadow_color);
            p[7][..3].copy_from_slice(&m.spec);
            p[8][..3].copy_from_slice(&skin.outline_color.unwrap_or(t.outline.color));
            p[9] = [
                light.self_shadow.map_or(1., |v| v.radius),
                (t.self_shadow_strength * g.self_shadow_scale).clamp(0., 1.),
                t.shadow_value.clamp(0., 1.),
                t.specular_base_mix
                    .unwrap_or(if m.hair { 0.856 } else { 0. })
                    .clamp(0., 1.),
            ];
            p[10][..3].copy_from_slice(&skin.scatter_color);
            p[11][..3].copy_from_slice(
                &(Vec3::from(params.map_or(skin.rim_color, |p| p.rim_color))
                    * Vec3::from(style.rim_tint))
                .to_array(),
            );
            p[12] = [
                skin.diffusion,
                params.map_or(skin.rim_intensity, |p| p.rim_intensity) * style.rim_gain,
                skin.rim_threshold,
                skin.rim_softness,
            ];
            p[13] = [
                params.map_or(skin.rim_base_mix, |p| p.rim_base_mix),
                bit(params.is_some_and(|p| p.rim_masked) && a1.mask.is_some()),
                params.map_or(1., |p| p.shadow_strength),
                params.map_or(0.2, |p| p.saturation),
            ];
            p[14] = [
                params.map_or(0., |p| p.rim_width * 3.2),
                params.map_or(0., |p| p.rim_bias),
                params.map_or(0., |p| p.rim_spread),
                bit(face.replace_geometry),
            ];
            p[15] = [
                face.offset,
                face.threshold,
                face.softness,
                if face.texture.is_some() {
                    face.strength
                } else {
                    0.
                },
            ];
            p[16] = [
                strength(a1),
                a1.base_mix,
                a1.bright_cutoff,
                bit(a1.invert_mask && a1.mask.is_some()),
            ];
            p[17] = [
                a1.mask_range[0],
                a1.mask_range[1],
                bit(m.nylon),
                bit(mask.is_some()),
            ];
            p[18] = [
                strength(s),
                bit(s.invert_mask && s.mask.is_some()),
                strength(c),
                bit(c.invert_mask && c.mask.is_some()),
            ];
            p[19][..3].copy_from_slice(&a1.tint);
            p[20][..3].copy_from_slice(&c.tint);
            p[20][3] = if m.cheeks { g.blush } else { 0. };
            masks.push(if let Some(mask) = mask {
                p[21] = [
                    mask.origin.x,
                    mask.origin.y,
                    mask.texels_per_uv.x,
                    mask.texels_per_uv.y,
                ];
                Image {
                    pixels: mask.pixels.as_ptr().cast(),
                    width: mask.size[0] as u32,
                    height: mask.size[1] as u32,
                    sampler: 0,
                }
            } else {
                Image {
                    pixels: std::ptr::null(),
                    width: 0,
                    height: 0,
                    sampler: 0,
                }
            });
            p
        })
        .collect::<Vec<_>>();
    let draws = g
        .solid
        .iter()
        .chain(&g.blend)
        .enumerate()
        .map(|(i, range)| {
            let id = range.material.min(a.materials.len());
            let m = a.materials.get(id).unwrap_or(&fallback);
            let mut params = [0f32; 12];
            params[2] = bit(m.maps[0].is_some_and(|map| map.sampler >= 18));
            params[3] = materials[id][2][3];
            params[0] = if id == a.materials.len() && i >= g.solid.len() {
                2.
            } else {
                m.mode as f32
            };
            Draw {
                first: range.start as u32,
                count: range.count as u32,
                image: id as u32,
                double_sided: m.double as u32,
                params,
            }
        })
        .collect::<Vec<_>>();
    let mut data = [[0.; 4]; 48];
    let mut fixed: &[[f32; 4]] = &[];
    let mut dynamic: &[[f32; 4]] = &[];
    if let Some(gpu) = &g.gpu_skin {
        fixed = &gpu.owner.texels;
        dynamic = &gpu.dynamic;
        data[0] = gpu.center;
        data[45][0] = gpu.table as f32;
        data[45][1] = 1.;
        if let Some(l) = &g.layout {
            data[46] = [
                f32::from_bits(l.serial),
                l.solid_count as f32,
                l.first_cpu.min(l.end_cpu) as f32,
                l.end_cpu as f32,
            ];
        }
    }
    for (i, c) in g.gpu_rotation.to_cols_array_2d().iter().enumerate() {
        data[i + 1][..3].copy_from_slice(c);
    }
    data[4][..3].copy_from_slice(&g.clip_scale);
    data[5][..3].copy_from_slice(&g.clip_offset);
    data[6][..3].copy_from_slice(&g.light_direction.to_array());
    data[7] = [
        r.width(),
        r.height(),
        corner,
        (g.vertices.len() / 30) as f32,
    ];
    data[25] = [
        g.light.color[0],
        g.light.color[1],
        g.light.color[2],
        g.light.intensity,
    ];
    data[26][..3].copy_from_slice(&g.light.ambient);
    data[27][0] = if fixed.is_empty() { 0. } else { 1. };
    data[27][1] = if g.has_light { g.self_shadow_scale } else { 0. };
    data[27][2..].copy_from_slice(&[w as f32, h as f32]);
    data[28..32].copy_from_slice(&g.shadow_matrix.to_cols_array_2d());
    let additional = Vec3::from(style.additional_tint) * style.additional_gain;
    let key = Vec3::from(light.color)
        * (Vec3::splat(light.intensity) + light.additional_intensity * additional);
    let fill = light.point.map_or(Vec3::ZERO, |p| {
        Vec3::from(p.color) * p.intensity * additional
    });
    for (i, c) in [
        key.to_array(),
        g.head_light.to_array(),
        g.point.to_array(),
        fill.to_array(),
        style.shadow_tint,
        g.shadow_direction.to_array(),
    ]
    .iter()
    .enumerate()
    {
        data[32 + i][..3].copy_from_slice(c);
    }
    data[32][3] = bit(g.has_light);
    data[33][3] = light.point.map_or(0., |p| p.range);
    data[34][3] = g.metre.max(0.0001);
    data[38] = [
        style.base_gain,
        style.shadow_strength,
        style.rim_mask,
        bit(light.style.is_some()),
    ];
    let b = style.bloom;
    data[39] = [
        b.threshold.max(0.),
        b.saturation_boost.unwrap_or(0.).clamp(0., 1.),
        b.intensity,
        b.iterations.min(8) as f32,
    ];
    data[40][..3].copy_from_slice(&b.tint);
    if let Some(c) = &g.catcher {
        data[8] = c.contacts[0];
        data[9] = c.contacts[1];
        data[41] = [BACKDROP_SHADE, c.metre, c.unit[0], c.unit[1]];
        data[42] = c.wall;
        data[43] = c.floor;
        data[44] = [c.span, 1., c.start as f32, c.count as f32];
    }
    data[47] = g.camera_bounds;
    data[45][2] = if g.quality == 2 { 2. } else { 4. };
    data[45][3] = if g.quality == 0 { 1.5 } else { 1. };
    if g.quality == 2 {
        data[39][2] = 0.;
        data[39][3] = 0.;
        data[44][1] = 0.;
    }
    let f = Frame {
        materials: materials.as_ptr(),
        masks: masks.as_ptr(),
        count: materials.len() as u32,
        vertices: g.vertices.as_ptr(),
        indices: g.indices.as_ptr(),
        draws: draws.as_ptr(),
        fixed: fixed.as_ptr(),
        dynamic: dynamic.as_ptr(),
        nv: (g.vertices.len() / 30) as u32,
        ni: g.indices.len() as u32,
        ns: g.solid.len() as u32,
        nd: draws.len() as u32,
        nfixed: fixed.len() as u32,
        ndynamic: dynamic.len() as u32,
        width: w as u32,
        height: h as u32,
        data,
    };
    if let Some((out,reference))=capture{
        // No skin validation, atlas upload, presentation or global renderer state transitions.
        return ani_capture_prop(&f,out.as_mut_ptr(),out.len(),u32::from(reference));
    }
    #[cfg(test)]
    if FRAME_HASH_REQUEST.with(|v|v.replace(false)){
        use sha2::Digest;
        let mut logical_data=f.data;
        let serial=logical_data[46][0].to_bits();
        logical_data[46][0]=0.;
        let mut mask_hash=sha2::Sha256::new();
        for m in &masks{
            mask_hash.update([u8::from(!m.pixels.is_null())]);
            for v in [m.width,m.height,m.sampler]{mask_hash.update(v.to_le_bytes());}
            if !m.pixels.is_null(){
                // Native mask format is RG8, from a live Vec<[u8;2]>.
                let n=m.width as usize*m.height as usize*2;
                mask_hash.update(std::slice::from_raw_parts(m.pixels,n));
            }
        }
        let dimensions=[f.nv,f.ni,f.ns,f.nd,f.nfixed,f.ndynamic,f.width,f.height,f.count];
        let fingerprint=TestFrameFingerprint{payload:[
            hash_ffi_pod(&g.vertices),hash_ffi_pod(&g.indices),hash_ffi_pod(&draws),
            hash_ffi_pod(fixed),hash_ffi_pod(dynamic),hash_ffi_pod(&logical_data),
            hash_ffi_pod(&materials),mask_hash.finalize().into(),hash_ffi_pod(&dimensions)],
            layout_serial:serial};
        FRAME_HASH.with(|v|*v.borrow_mut()=Some(fingerprint));
    }
    let status = ani_frame(&f);
    if status == 1 && f.ni > 0 {
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| eprintln!("Indexed DX12 stream: {} vertices, {} indices", f.nv, f.ni));
    }
    if status < 0 {
        super::super::gpu_skin::REJECTED.store(true, Ordering::Relaxed);
    }
    if status == 1 {
        super::super::gpu_skin::VALIDATED.store(true, Ordering::Relaxed);
    }
    if status == 0 {
        panic!("DX12 frame failed. See dx12.log");
    }
    status
}

#[test]
fn dx12_frame_layout_matches_native_renderer() {
    assert_eq!(std::mem::size_of::<Image>(), 24);
    assert_eq!(std::mem::size_of::<Draw>(), 64);
    assert_eq!(std::mem::offset_of!(Frame, data), 72);
    assert_eq!(std::mem::size_of::<Frame>(), 72 + 48 * 16 + 24);
    assert_eq!(super::FLOATS_PER_VERTEX, 30);
}

/// Check exact GPU shading and
/// that a private pass cannot corrupt the primary context's subsequent draw.
#[test]
#[ignore="requires physical DX12 device; synthetic material triangles only"]
fn dx12_offscreen_shoe_same_shader(){
    let image=image::RgbaImage::from_fn(8,8,|x,y|image::Rgba([((x+1)*28) as u8,16,((y+1)*28) as u8,255]));
    let sphere=image::RgbaImage::from_fn(8,8,|x,y|image::Rgba([155,(y*20) as u8,(x*29) as u8,255]));
    let mut m=Material{alpha:1.,double:true,normal_scale:1.,power:16.,..Default::default()};
    m.maps[0]=Some(MapRef{image:0,sampler:0});
    m.maps[1]=Some(MapRef{image:1,sampler:0});
    m.toon=Some(Toon{additive_matcap:Layer{texture:Some(TextureRef{index:1}),intensity:0.75,tint:[0.9,0.6,1.],..Default::default()},..Default::default()});
    // Use real UVs and two depth layers to detect orientation/alpha mistakes.
    let mut model=super::super::scene::Model{metre:1.,hide_shadow:true,..Default::default()};
    for (depth,shift) in [(0.01,-0.05),(0.06,0.06)]{
        let vertices=[Vec3::new(-0.2+shift,-0.2,depth),Vec3::new(0.25+shift,-0.15,depth),Vec3::new(shift,0.25,depth)];
        let i=model.face_count();
        model.push_face(super::super::scene::Face{vertices,color:egui::Color32::WHITE,target:None});
        model.fragment_faces.push(super::Face{part:0,ids:[0,1,2],blend:None,normals:[Vec3::Z,Vec3::new(0.4,0.,0.9),Vec3::new(-0.3,0.3,0.9)],double_sided:true,skin:false});
        model.surfaces.push(Some(super::super::scene::Surface{source:0,texture:None,gloss:[0;3],uv:[egui::pos2(0.,0.),egui::pos2(1.,0.),egui::pos2(0.5,1.)]}));
        model.indexed.push([u32::MAX;3]);
        assert_eq!(model.face_count(),i+1);
    }
    let assets=Arc::new(Assets::new(vec![m],[(0,image),(1,sphere)].into(),None));
    let renderer=super::Renderer::new();
    unsafe{renderer.install(&assets).unwrap();}
    let size=[160,192];let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(size[0] as f32,size[1] as f32));
    let mut view=View::new(rect,1.,crate::Pose::Front);view.scale=225.;view.center=rect.center();
    let light=crate::profile::LightingSettings::default();
    let render=|reference|unsafe{renderer.capture_shoe(&model,&assets,view,size,1.,light,reference).unwrap()};
    let a=render(true);
    let start=std::time::Instant::now();let b=render(false);let cold=start.elapsed();
    let start=std::time::Instant::now();let c=render(false);let warm=start.elapsed();
    let d=render(true);
    assert_eq!(a,b,"same scene shader must have exact RGBA readback");
    assert_eq!(a,c);assert_eq!(a,d,"private renderer must not change the main shader resources");
    let visible=a.chunks_exact(4).filter(|p|p[3]>8).count();
    assert!(visible>100 && visible<size[0]*size[1]);
    assert!(a.chunks_exact(4).all(|p|p[0]<=p[3]&&p[1]<=p[3]&&p[2]<=p[3]));
    println!("prop/synthetic visible={} cold_ms={:.2} warm_ms={:.2} rgba_delta=0 main_delta=0",visible,cold.as_secs_f64()*1000.,warm.as_secs_f64()*1000.);
    unsafe{renderer.clear();}
}
