use super::{interior, screens, walk, smooth, Model, Mat4, Vec3, vec3, Room};
use super::super::{surface_gl, scene};
use eframe::{egui, glow::{self, HasContext}};
use std::sync::{Arc, Mutex};

mod shadows;

pub(super) type Surface<'a> = (
    &'a Arc<surface_gl::Renderer>, &'a Arc<surface_gl::Assets>,
    scene::View, crate::profile::LightingSettings, &'a super::super::frame::Prepared,
);

#[derive(Clone, Copy)]
pub(super) struct Lighting {
    sources: [f32; 4],
    slope: [f32;2],
    lamp_arm: Mat4,
    desk_lamp: Mat4,
    strip: [f32;4],
    zones: [f32;4],
    hall_curtain:f32,
    ceiling: f32,
    sash: f32,
    feet: [[f32;4];2],
    sole_lengths: [f32;2],
    resident: [f32;4],
}

impl Lighting {
    pub fn new(room: &Room, model: &Model, transform: Mat4) -> Self {
        let hour = room.settings.hour.unwrap_or_else(hour);
        let phase=((hour-6.)/13.).clamp(0.,1.)*std::f32::consts::PI;
        let sun=phase.sin().max(0.).sqrt();
        // Ease the night sky back to the eastern side without a midnight jump.
        let night=((hour-19.).rem_euclid(24.)/11.).min(1.);
        let drift=if (6.0..=19.0).contains(&hour) { phase.cos() } else { 2.*smooth(night)-1. };
        let slope=[0.28+0.65*phase.sin(),0.26+0.53*drift];
        let lamp = if room.lamp { room.settings.lamp_strength } else { 0. };
        let ceiling = if room.ceiling { room.settings.ceiling_strength.unwrap_or(1.) } else { 0. };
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
            let lift = (sole.y-0.018*walk::rug(sole)).max(0.);
            [sole.x,sole.z,dir.x.atan2(dir.z),1.-smooth((lift/0.071).min(1.))]
        });
        Self { sources: [sun*room.settings.daylight, lamp, hour, room.curtain], slope, ceiling, sash:room.sash_offset(),
            lamp_arm:room.task_lamp.arm(), desk_lamp:room.task_lamp.shade(),
            zones:room.home.lights.map(|on| if on { room.settings.ceiling_strength.unwrap_or(1.) } else { 0. }),
            hall_curtain:room.home.curtain,
            feet, sole_lengths, strip:room.remote.emission(), resident:[centre.x,centre.z,room.bed_contact(),0.] }
    }
}

pub(super) fn avatar_transform(m: &Model, r: &walk::Resident, turn: f32, size: f32) -> Mat4 {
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
    let scale = scale * size;
    let facing = Mat4::from_rotation_y(turn)*Mat4::from_scale(Vec3::splat(scale));
    let (base,standing)=if let Some(s)=r.support() {
        let hips=m.ground.map_or(origin+Vec3::Y*(0.89/scale),|g|g.0);
        let rotation=glam::Quat::from_rotation_y(turn-r.yaw)*s.rotation();
        let placed=Mat4::from_scale_rotation_translation(Vec3::splat(scale),rotation,s.pivot)
            *Mat4::from_translation(-hips);
        (placed,1.-smooth((s.time/0.15).min(1.)))
    } else if r.sit>0. {
        let hips=m.ground.map_or(origin+Vec3::Y*(0.89/scale),|g| g.0);
        let drop=r.bag_drop();
        let height=(hips.y-origin.y)*scale;
        let at=r.centre()+Vec3::Y*(height+(r.bag_height()-height)*drop);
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
        Some(0.018*walk::rug(p)-p.y)
    }).reduce(f32::max);
    let base_floor = 0.018*walk::rug(position);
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

// Decoding happens outside the GL context. A shader edit needs no mesh or image upload.
#[derive(Default)]
pub(super) struct Update {
    pub scene: Option<interior::Scene>,
    pub atlases: [Option<image::RgbaImage>;4],
    pub shaders: Option<(String,String)>,
}

impl Update {
    pub fn texture(bytes: &[u8]) -> Result<image::RgbaImage,String> {
        image::load_from_memory(bytes).map_err(|e| e.to_string()).map(|img| img.into_rgba8())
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
            ],
            shaders: Some((include_str!("room.vert").into(),include_str!("room.frag").into())),
        })
    }
}

#[derive(Default)]
struct Pipeline {
    #[cfg(all(windows,feature="vr"))]
    mirror: super::vr::Mirror,
    #[cfg(not(feature = "room-dev"))]
    initialized: bool,
    program: Option<glow::Program>,
    #[cfg(all(windows,feature="vr"))]
    locations: std::collections::HashMap<&'static str,Option<glow::UniformLocation>>,
    mesh: Option<Mesh>,
    atlases: [Option<glow::Texture>;4],
    shadows: shadows::Cache,
    monitors: [Option<(glow::Texture, std::sync::Weak<Vec<u8>>, [usize;2])>;4],
}

#[derive(Default)]
struct StereoPass {
    prepared: bool,
    atlas: Option<surface_gl::RoomAtlas>,
}

struct Mesh {
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    index: glow::Buffer,
    fallback: (glow::VertexArray, glow::Buffer),
    #[cfg(windows)]
    phone_start:i32,
    sections: Vec<interior::Section>,
    transparent: Vec<(i32,u16)>,
    opaque: i32,
    body_start: i32,
    water_start: i32,
    mist_start: i32,
    total: i32,
}

struct Frame {
    pose: interior::Pose,
    matrix: Mat4,
    eye: Vec3,
    light: Lighting,
    carried: [bool;2],
    screens: [Option<screens::Snapshot>;4],
    phone: [f32;3],
    system: [bool;2],
    tv_bgra:bool,
    visible_wings:u8,
    avatar: Vec<interior::Vertex>,
}

impl Renderer {
    pub fn paint(&self, p: &egui::Painter, rect: egui::Rect, room: &Room, view_eye:Vec3, matrix: Mat4,
                 model: &Model, transform: Mat4, visible: bool, surface: Option<Surface<'_>>, portrait:bool,
                 shutter:Option<Mat4>) -> bool {
        let state = self.0.clone();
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
        let player=!portrait && !room.decor.visible && (!room.system_cursor() || room.pointer.phone()) && !room.chess.viewing()
            && !(room.tv.visible && room.tv.lampa()) && (room.interactions.settled() || room.sitting>0.
                || room.motion.is_some() || room.hand.is_some() || room.carry.is_some()
                || room.hammer.is_some() || room.task_lamp.reach>0. || room.busy_hand());
        let player=player || (!portrait && room.vr_active());
        let [left,right]=room.displays.textures();
        let portable=if player && ((room.pointer.phone() && room.phone.turn>=1.) || (room.vr_active() && room.phone.held)) {
            room.displays.os.picture(super::openani_os::Display::Phone)
        } else {None};
        let [door,bath,_,_]=room.home.pose();
        let mut visible_wings=interior::BEDROOM|interior::LIVING|interior::BATH;
        if !room.decor.visible {
            if door==0. && view_eye.z<2.94 { visible_wings=interior::BEDROOM; }
            if door==0. && view_eye.z>3.06 { visible_wings &= !interior::BEDROOM; }
            if bath==0. && view_eye.x>4.06 && view_eye.z>4.6 { visible_wings=interior::BATH; }
            else if bath==0. && view_eye.x<3.94 { visible_wings &= !interior::BATH; }
        }
        let tv=if visible_wings & interior::LIVING!=0 { room.tv.picture() } else { None };
        let pose=interior::Pose::new(room,model,transform);
        #[cfg(all(windows,feature="vr"))]
        let pose={let mut pose=pose; if !portrait {room.vr.props(room,&mut pose);} pose};
        let mist=!portrait && (room.kit.smoking() || pose.smoking[3]>0.);
        let wet=visible_wings & interior::BATH!=0 && pose.water[0]>=0.001;
        if wet {visible_wings|=interior::SUDS;}
        if pose.water[1]>=0.001 && (wet || room.water.held.is_some()) {visible_wings|=interior::TOYS;}
        #[cfg(all(windows,feature="vr"))]
        if (0..2).any(|j|room.vr_duck_position(j).is_some() || room.vr_carries_duck(j)){visible_wings|=interior::TOYS;}
        let frame = Frame {
            pose, matrix, eye: view_eye,
            screens: [left,right,tv.map(screens::Snapshot::from),portable],visible_wings,tv_bgra:room.tv.lampa(),
            phone:[if !room.phone.held {0.} else if player {1.} else {-1.},
                room.phone.hand.sign(),room.phone.turn],
            system:[0,1].map(|i| room.displays.local(i)),
            light, avatar, carried:[room.drink.held,room.remote.held],
        };
        #[cfg(all(windows,feature="vr"))]
        let frame={
            let mut frame=frame;
            if !portrait && room.vr_active() {
                let mut pipe=state.lock().unwrap();
                let mut mirror=std::mem::take(&mut pipe.mirror);
                let mut stereo = StereoPass::default();
                let mut preview=room.vr.take_preview();
                room.vr.render(&mut mirror,|gl,vp,eye|unsafe{
                    if let Some(program)=pipe.program {
                        gl.use_program(Some(program));
                        gl.uniform_1_f32(gl.get_uniform_location(program,"cardRadius").as_ref(),0.);
                        gl.use_program(None);
                    }
                    if let Some(target)=preview.take(){
                        target.paint(gl,|matrix,eye|{
                            frame.matrix=matrix;
                            frame.eye=eye;
                            pipe.draw(gl,&frame,None,None);
                        });
                    }
                    if frame.pose.edit_bounds!=[0.;4] {room.decor.restore_world(&mut frame.pose);}
                    frame.matrix=vp;
                    frame.eye=eye;
                    if let Some((renderer,assets,geometry))=&actor {
                        renderer.draw(gl,geometry,assets,rect,0.,Some(vp),Some(&mut |depth|pipe.draw(gl,&frame,depth,Some(&mut stereo))));
                    } else {pipe.draw(gl,&frame,None,Some(&mut stereo));}
                    pipe.draw_player(gl,player,wet,mist);
                });
                pipe.mirror=mirror;
                if pipe.mirror.ready && !room.pointer.native() {
                    drop(pipe);
                    p.rect_filled(rect,0.,egui::Color32::BLACK);
                    p.add(egui::PaintCallback {
                        rect,
                        callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info,painter| unsafe {
                            let v=info.viewport_in_pixels();
                            state.lock().unwrap().mirror.present(painter.gl(),
                                [v.left_px,v.from_bottom_px,v.width_px,v.height_px]);
                        })),
                    });
                    return true;
                }
                frame.eye=view_eye;
                frame.matrix=matrix;
            }
            frame
        };
        p.add(egui::PaintCallback {
            rect,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| unsafe {
                let gl = painter.gl();
                let mut pipe = state.lock().unwrap();
                #[cfg(not(feature = "room-dev"))]
                if !pipe.initialized {
                    pipe.initialized = true;
                    if let Err(e) = Update::embedded().and_then(|assets| pipe.install(gl,assets)) {
                        eprintln!("Room GL: {e}");
                    }
                }
                if let Some(program)=pipe.program {
                    gl.use_program(Some(program));
                    let v=info.viewport_in_pixels();
                    let radius=if portrait {super::super::backdrop::FRAME_RADIUS as f32*info.pixels_per_point} else {0.};
                    gl.uniform_4_f32(gl.get_uniform_location(program,"cardViewport").as_ref(),
                        v.left_px as f32,v.from_bottom_px as f32,v.width_px as f32,v.height_px as f32);
                    gl.uniform_1_f32(gl.get_uniform_location(program,"cardRadius").as_ref(),radius);
                    gl.use_program(None);
                }
                if let Some((renderer,assets,geometry))=&actor {
                    renderer.draw(gl,geometry,assets,rect,0.,None,Some(&mut |depth| pipe.draw(gl,&frame,depth,None)));
                } else {
                    pipe.draw(gl,&frame,None,None);
                }
                // Preserve one camera depth attachment through the entire room.
                // UI callbacks and the portrait avatar must not intervene here.
                if !portrait && (player || wet || mist) {pipe.draw_player(gl,player,wet,mist);}
            })),
        });
        false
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
    unsafe fn create(gl: &glow::Context, scene: interior::Scene) -> Result<Self,String> {
        let index = gl.create_buffer()?;
        let fallback = layout(gl).map_err(|e| { gl.delete_buffer(index); e })?;
        let (vao,buffer) = layout(gl).map_err(|e| {
            gl.delete_buffer(index);
            gl.delete_buffer(fallback.1);
            gl.delete_vertex_array(fallback.0);
            e
        })?;
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER,Some(index));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER,bytes(&scene.vertices),glow::STATIC_DRAW);
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER,bytes(&scene.indices),glow::STATIC_DRAW);
        gl.bind_vertex_array(None);
        Ok(Self { vao,buffer,index,fallback,sections:scene.sections,transparent:scene.transparent,
                  #[cfg(windows)]
                  phone_start:scene.phone_start,
                  opaque:scene.opaque,body_start:scene.body_start,
                  water_start:scene.water_start,mist_start:scene.mist_start,total:scene.indices.len() as i32 })
    }

    unsafe fn draw_opaque(&self,gl:&glow::Context,vp:Mat4,visible_wings:Option<u8>,
                         program:glow::Program,chess:&super::chess::Layout,variants:u16) {
        let w=vp.row(3);
        let planes=[w+vp.row(0),w-vp.row(0),w+vp.row(1),w-vp.row(1),w+vp.row(2),w-vp.row(2)];
        let mut start=0;
        let mut end=0;
        // Merge neighbouring visible ranges to keep the common view cheap.
        for section in &self.sections {
            // Reuse the printed scenery through the second aperture without a
            // duplicate mesh or another indoor shadow pass.
            if section.panorama && visible_wings.is_some_and(|w|w & interior::LIVING!=0)
                && !planes.iter().any(|plane| {
                    let n=plane.truncate();
                    n.dot(vec3(1.23,1.44,9.74))+plane.w+n.abs().dot(vec3(2.28,1.29,0.12))<0.
                }) {
                let south=gl.get_uniform_location(program,"southStage");
                gl.uniform_1_i32(south.as_ref(),1);
                gl.draw_elements(glow::TRIANGLES,section.end-end,glow::UNSIGNED_INT,end*4);
                gl.uniform_1_i32(south.as_ref(),0);
            }
            let skip=visible_wings.map_or(!section.casts,|wings| section.wing & wings==0);
            let hidden=skip || section.variants & variants==0 || section.bounds.is_some_and(|(centre,extent)|
                planes.iter().any(|plane| {
                    let n=plane.truncate();
                    n.dot(centre)+plane.w+n.abs().dot(extent)< -0.002
                }));
            if hidden || section.piece.is_some() {
                if end>start { gl.draw_elements(glow::TRIANGLES,end-start,glow::UNSIGNED_INT,start*4); }
                if let Some(piece)=section.piece.filter(|_| !hidden) {
                    let (first,count)=chess.pieces.batches[piece];
                    if count>0 {
                        gl.uniform_1_i32(gl.get_uniform_location(program,"pieceBase").as_ref(),first);
                        gl.draw_elements_instanced(glow::TRIANGLES,section.end-end,glow::UNSIGNED_INT,end*4,count);
                    }
                }
                start=section.end;
            }
            end=section.end;
        }
        if end>start { gl.draw_elements(glow::TRIANGLES,end-start,glow::UNSIGNED_INT,start*4); }
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        gl.delete_buffer(self.buffer);
        gl.delete_buffer(self.index);
        gl.delete_vertex_array(self.vao);
        gl.delete_vertex_array(self.fallback.0);
        gl.delete_buffer(self.fallback.1);
    }
}

impl Pipeline {
    unsafe fn program(gl: &glow::Context, vertex: &str, fragment: &str) -> Result<glow::Program,String> {
        let header = if gl.version().is_embedded {
            "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
        } else { "#version 330 core\n" };
        let program = gl.create_program()?;
        for (kind,src) in [
            (glow::VERTEX_SHADER, vertex),
            (glow::FRAGMENT_SHADER, fragment),
        ] {
            let shader = gl.create_shader(kind).map_err(|e| { gl.delete_program(program); e })?;
            let living=if kind==glow::FRAGMENT_SHADER { include_str!("living.glsl") } else { "" };
            gl.shader_source(shader, &format!("{header}{living}\n{src}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let err = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                let file = if kind==glow::VERTEX_SHADER { "room.vert" } else { "room.frag" };
                return Err(format!("{file}: {err}"));
            }
            gl.attach_shader(program,shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            let err = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(err);
        }

        Ok(program)
    }

    unsafe fn texture(gl: &glow::Context, image: image::RgbaImage) -> Result<glow::Texture,String> {
        let limit = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as u32;
        if image.width().max(image.height())>limit { return Err("Room texture exceeds the GPU limit".into()); }
        let atlas = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D,Some(atlas));
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,image.width() as i32,
            image.height() as i32,0,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(Some(image.as_raw())));
        // Avoid averaging neighbouring print panels into the last mip levels.
        let last=image.width().min(image.height()).max(1).ilog2().saturating_sub(6);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAX_LEVEL,last as i32);
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MIN_FILTER,glow::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAG_FILTER,glow::LINEAR as i32);
        if gl.supported_extensions().iter().any(|e| e.contains("texture_filter_anisotropic")) {
            let aniso=gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).clamp(1.,4.);
            gl.tex_parameter_f32(glow::TEXTURE_2D,glow::TEXTURE_MAX_ANISOTROPY_EXT,aniso);
        }
        gl.bind_texture(glow::TEXTURE_2D,None);
        Ok(atlas)
    }

    unsafe fn install(&mut self, gl: &glow::Context, update: Update) -> Result<(),String> {
        // Stage every modified GL object before retiring any of the current frame's resources.
        let mut next = Self::default();
        let result = (|| {
            if let Some((vert,frag)) = update.shaders {
                next.program = Some(Self::program(gl,&vert,&frag)?);
            }
            for (slot,image) in next.atlases.iter_mut().zip(update.atlases) {
                if let Some(image)=image { *slot=Some(Self::texture(gl,image)?); }
            }
            if let Some(scene) = update.scene { next.mesh = Some(Mesh::create(gl,scene)?); }
            Ok(())
        })();
        if result.is_ok() {
            if next.program.is_some() || next.mesh.is_some() { self.shadows.invalidate(); }
            if next.program.is_some() {
                #[cfg(all(windows,feature="vr"))]
                self.locations.clear();
                std::mem::swap(&mut self.program,&mut next.program);
            }
            for (current,replacement) in self.atlases.iter_mut().zip(&mut next.atlases) {
                if replacement.is_some() { std::mem::swap(current,replacement); }
            }
            if next.mesh.is_some() { std::mem::swap(&mut self.mesh,&mut next.mesh); }
        }
        next.destroy(gl);
        result
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        #[cfg(all(windows,feature="vr"))]
        { let mut mirror=self.mirror; mirror.destroy(gl); }
        self.shadows.destroy(gl);
        if let Some(program) = self.program { gl.delete_program(program); }
        for atlas in self.atlases.into_iter().flatten() { gl.delete_texture(atlas); }
        if let Some(mesh) = self.mesh { mesh.destroy(gl); }
        for (id,..) in self.monitors.into_iter().flatten() { gl.delete_texture(id); }
    }

    unsafe fn upload(&mut self, gl: &glow::Context, frame: &Frame) {
        gl.active_texture(glow::TEXTURE0);
        for (slot,source) in self.monitors.iter_mut().zip(&frame.screens) {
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
                *previous = Arc::downgrade(data);
            }
        }
    }

    unsafe fn draw(&mut self, gl: &glow::Context, frame: &Frame,
                   actor: Option<(glow::Texture,Mat4)>,
                   stereo: Option<&mut StereoPass>) -> Option<surface_gl::RoomAtlas> {
        // This cache lives only inside one stereo callback. Even a disabled atlas
        // is a valid result. Camera and actor bindings are always per eye.
        let shared = stereo.as_deref().filter(|s|s.prepared);
        if shared.is_none() { self.upload(gl,frame); }
        let (program,mesh)=(self.program?,self.mesh.as_ref()?);
        let [Some(atlas),Some(finishes),Some(editions),Some(kitchen)]=self.atlases else { return None };
        let screens = self.monitors.each_ref().map(|s| s.as_ref().map(|t| t.0));
        gl.use_program(Some(program));
        #[cfg(not(all(windows,feature="vr")))]
        let uniform = |key| gl.get_uniform_location(program,key);
        #[cfg(all(windows,feature="vr"))]
        let mut uniform = |key: &'static str| *self.locations.entry(key)
            .or_insert_with(||gl.get_uniform_location(program,key));
        gl.uniform_matrix_4_f32_slice(uniform("vp").as_ref(),false,&frame.matrix.to_cols_array());
        let chess=&frame.pose.chess;
        if shared.is_none() {
            for (name,m) in [("cup",frame.pose.cup),("hand",frame.pose.hand),
                            ("support",frame.pose.support),("body",frame.pose.body),("pot",frame.pose.service.0),
                            ("bathToys[0]",frame.pose.ducks[0]),("bathToys[1]",frame.pose.ducks[1]),
                            ("remoteModel",frame.pose.remote),("chessBoard",frame.pose.chess.base),("chessLid",frame.pose.chess.lid),
                            ("phoneModel",frame.pose.phone),
                            ("lampArm",frame.light.lamp_arm),("deskLamp",frame.light.desk_lamp),
                            ("ashtray",frame.pose.accessories[0]),("lighter",frame.pose.accessories[1]),
                            ("packBox",frame.pose.accessories[2]),("cigarette",frame.pose.cigarette),
                            ("games[0]",frame.pose.games[0]),("games[1]",frame.pose.games[1]),("games[2]",frame.pose.games[2]),
                            ("books[0]",frame.pose.books[0]),("books[1]",frame.pose.books[1])] {
                gl.uniform_matrix_4_f32_slice(uniform(name).as_ref(),false,&m.to_cols_array());
            }
            #[cfg(all(windows,feature="vr"))]
            {
                let poses=frame.pose.kitchen.map(|m| {
                    let rotation=if m==Mat4::IDENTITY {glam::Quat::IDENTITY} else {glam::Quat::from_mat4(&m).normalize()};
                    [rotation.to_array(),m.w_axis.to_array()]
                });
                gl.uniform_4_f32_slice(uniform("loosePose[0]").as_ref(),poses.as_flattened().as_flattened());
            }
            gl.uniform_1_f32(uniform("roomTime").as_ref(),frame.pose.clock);
            gl.uniform_1_i32(uniform("tubFilling").as_ref(),i32::from(frame.pose.filling));
            gl.uniform_1_f32(uniform("hallCurtain").as_ref(),frame.light.hall_curtain);
            gl.uniform_1_f32(uniform("roomSash").as_ref(),frame.light.sash);
            if chess.pieces.batches.iter().any(|b| b.1>0) {
                gl.uniform_4_f32_slice(uniform("men[0]").as_ref(),&chess.pieces.data);
            }
            gl.uniform_1_i32_slice(uniform("chessTargets[0]").as_ref(),&chess.targets);
            gl.uniform_4_f32_slice(uniform("chessMarks").as_ref(),&chess.marks);
            gl.uniform_4_f32_slice(uniform("papers[0]").as_ref(),frame.pose.papers.as_flattened());
            gl.uniform_4_f32_slice(uniform("floors[0]").as_ref(),frame.pose.floors.as_flattened());
            gl.uniform_1_i32(uniform("bedStyle").as_ref(),frame.pose.bed_style as i32);
            gl.uniform_4_f32_slice(uniform("landing[0]").as_ref(),frame.pose.landing.as_flattened());
            gl.uniform_4_f32_slice(uniform("splashes[0]").as_ref(),frame.pose.ripples.as_flattened());
            gl.uniform_4_f32_slice(uniform("guestRows[0]").as_ref(),frame.pose.guest_drape.as_flattened());
            gl.uniform_4_f32_slice(uniform("smokeTrail[0]").as_ref(),frame.pose.mist.as_flattened());
            gl.uniform_4_f32_slice(uniform("editBounds").as_ref(),&frame.pose.edit_bounds);
            gl.uniform_1_i32(uniform("chessCheck").as_ref(),chess.check);
            gl.uniform_2_f32(uniform("carried").as_ref(),frame.carried[0] as u8 as f32,frame.carried[1] as u8 as f32);
            gl.uniform_1_f32(uniform("packFold").as_ref(),frame.pose.pack_fold);
            gl.uniform_2_f32(uniform("overhead").as_ref(),frame.light.ceiling,frame.pose.rocker);
            gl.uniform_2_f32_slice(uniform("soleLengths").as_ref(),&frame.light.sole_lengths);
            gl.uniform_2_f32_slice(uniform("windowSlope").as_ref(),&frame.light.slope);
            for (name,v) in [("lights",frame.light.sources),("joints",frame.pose.joints),("contact",frame.pose.contact),
                             ("freeContact",frame.pose.free_contact),
                             ("drawers",frame.pose.drawers),("seated",frame.pose.seated),
                             ("lounge",frame.pose.lounge),("opponent",frame.pose.opponent),("home",frame.pose.home),
                             ("throwMotion",frame.pose.throw_motion),
                             ("dining",frame.pose.dining),
                             ("water",frame.pose.water),
                             ("liquid",frame.pose.liquid),("serving",frame.pose.service.1),
                             ("smoking",frame.pose.smoking),("props",frame.pose.props),
                             ("computer",frame.pose.computer),("roomStrip",frame.light.strip),("zones",frame.light.zones),
                             ("buttons",frame.pose.buttons),
                             ("footA",frame.light.feet[0]),("footB",frame.light.feet[1]),("resident",frame.light.resident)] {
                gl.uniform_4_f32_slice(uniform(name).as_ref(),&v);
            }
        }
        gl.uniform_3_f32_slice(uniform("eye").as_ref(),&frame.eye.to_array());
        gl.uniform_2_f32(uniform("activeScreen").as_ref(),screens[0].is_some() as u8 as f32,
            screens[1].is_some() as u8 as f32);
        gl.uniform_2_f32(uniform("osScreen").as_ref(),frame.system[0] as u8 as f32,frame.system[1] as u8 as f32);
        gl.uniform_1_i32(uniform("tvOn").as_ref(),i32::from(screens[2].is_some()));
        gl.uniform_1_i32(uniform("tvBgra").as_ref(),i32::from(frame.tv_bgra));
        gl.uniform_4_f32(uniform("phoneState").as_ref(),frame.phone[0],frame.phone[1],frame.phone[2],
            screens[3].is_some() as u8 as f32);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_mask(true);
        gl.depth_func(glow::LEQUAL);
        gl.clear_depth_f32(1.);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::BLEND);
        gl.bind_vertex_array(Some(mesh.vao));
        let depth=if let Some(cache)=shared { cache.atlas } else {
            let atlas=self.shadows.prepare(gl,program,mesh,frame);
            if let Some(cache)=stereo { *cache=StereoPass { prepared:true, atlas }; }
            atlas
        };
        gl.uniform_1_i32(uniform("actorPresent").as_ref(),i32::from(actor.is_some()));
        if let Some((_,view))=actor {
            gl.uniform_matrix_4_f32_slice(uniform("actorView").as_ref(),false,&view.to_cols_array());
        }
        let textures=[("atlas",atlas),("finishes",finishes),("editions",editions),("kitchenAtlas",kitchen),
            ("displayA",screens[0].unwrap_or(atlas)),("displayB",screens[1].unwrap_or(atlas)),
            ("television",screens[2].unwrap_or(atlas)),
            ("phoneScreen",screens[3].unwrap_or(atlas)),
            ("occluders",depth.as_ref().map_or(atlas,|d|d.depth)),
            ("actorDepth",actor.map_or(atlas,|a|a.0))];
        for (i,(name,texture)) in textures.into_iter().enumerate() {
            gl.active_texture(glow::TEXTURE0+i as u32);
            gl.bind_sampler(i as u32,None);
            gl.bind_texture(glow::TEXTURE_2D,Some(texture));
            gl.uniform_1_i32(uniform(name).as_ref(),i as i32);
        }
        gl.clear(glow::DEPTH_BUFFER_BIT);
        mesh.draw_opaque(gl,frame.matrix,Some(frame.visible_wings),program,chess,frame.pose.variants);
        #[cfg(windows)]
        if let Some(phone)=frame.pose.companion_phone {
            // Reuse only the phone index range. Never bind a personal screen to the prop.
            let model=uniform("phoneModel");
            let state=uniform("phoneState");
            gl.uniform_matrix_4_f32_slice(model.as_ref(),false,&phone.to_cols_array());
            gl.uniform_4_f32(state.as_ref(),1.,1.,0.,-1.);
            gl.draw_elements(glow::TRIANGLES,mesh.opaque-mesh.phone_start,glow::UNSIGNED_INT,mesh.phone_start*4);
            gl.uniform_matrix_4_f32_slice(model.as_ref(),false,&frame.pose.phone.to_cols_array());
            gl.uniform_4_f32(state.as_ref(),frame.phone[0],frame.phone[1],frame.phone[2],screens[3].is_some() as u8 as f32);
        }
        if !frame.avatar.is_empty() {
            gl.bind_vertex_array(Some(mesh.fallback.0));
            gl.bind_buffer(glow::ARRAY_BUFFER,Some(mesh.fallback.1));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER,bytes(&frame.avatar),glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLES,0,frame.avatar.len() as i32);
            gl.bind_vertex_array(Some(mesh.vao));
        }
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE,glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(false);
        let mut first=0;
        for &(end,mask) in &mesh.transparent {
            if mask & frame.pose.variants!=0 {
                gl.draw_elements(glow::TRIANGLES,end-first,glow::UNSIGNED_INT,(mesh.opaque+first)*4);
            }
            first=end;
        }
        gl.depth_mask(true);
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER,None);
        for i in (0..textures.len() as u32).rev() {
            gl.active_texture(glow::TEXTURE0+i);
            gl.bind_texture(glow::TEXTURE_2D,None);
        }
        gl.use_program(None);
        depth
    }

    unsafe fn draw_player(&self, gl: &glow::Context,player:bool,water:bool,mist:bool) {
        let (Some(program),Some(mesh)) = (self.program,self.mesh.as_ref()) else { return };
        // Uniforms on this program still hold the pose and camera from draw().
        gl.use_program(Some(program));
        gl.bind_vertex_array(Some(mesh.vao));
        gl.disable(glow::CULL_FACE);
        gl.enable(glow::DEPTH_TEST);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE,glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(true);
        gl.depth_func(glow::LEQUAL);
        if player {
            let count=mesh.water_start-mesh.body_start;
            gl.color_mask(false,false,false,false);
            gl.draw_elements(glow::TRIANGLES,count,glow::UNSIGNED_INT,mesh.body_start*4);
            gl.color_mask(true,true,true,true);
            gl.depth_func(glow::EQUAL);
            gl.draw_elements(glow::TRIANGLES,count,glow::UNSIGNED_INT,mesh.body_start*4);
            gl.depth_func(glow::LEQUAL);
        }
        // Blend the surface once, over the submerged portions of both bodies.
        // Foam, exposed skin and toys already own their depth.
        if water || mist {
            gl.depth_mask(false);
            let start=if water {mesh.water_start} else {mesh.mist_start};
            let end=if mist {mesh.total} else {mesh.mist_start};
            gl.draw_elements(glow::TRIANGLES,end-start,glow::UNSIGNED_INT,start*4);
            gl.depth_mask(true);
        }
        gl.disable(glow::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }
}
