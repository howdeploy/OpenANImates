//! QA only. Drafted against glow 0.16.0 native Windows/OpenGL 3.3.
//! Read the actual opaque framebuffer, never change its attachments or resolve it.
use super::{glow,HasContext};
use std::{ffi::c_void,io::Write,num::NonZeroU32,path::PathBuf,sync::atomic::{AtomicBool,Ordering}};

const W:i32=1920;
const H:i32=1080;
const CAPS:&[u32]=&[
    glow::DEPTH_TEST,glow::CULL_FACE,glow::STENCIL_TEST,
    glow::SCISSOR_TEST,glow::DITHER,glow::FRAMEBUFFER_SRGB,glow::COLOR_LOGIC_OP,
    glow::SAMPLE_ALPHA_TO_COVERAGE,glow::SAMPLE_ALPHA_TO_ONE,glow::SAMPLE_COVERAGE,
    glow::SAMPLE_MASK,glow::RASTERIZER_DISCARD,glow::POLYGON_OFFSET_FILL,glow::MULTISAMPLE,
];
const PACK:&[u32]=&[glow::PACK_ALIGNMENT,glow::PACK_ROW_LENGTH,glow::PACK_SKIP_PIXELS,
    glow::PACK_SKIP_ROWS,glow::PACK_IMAGE_HEIGHT,glow::PACK_SKIP_IMAGES,
    glow::PACK_SWAP_BYTES,glow::PACK_LSB_FIRST];

#[link(name="opengl32")]
unsafe extern "system" {
    fn wglGetProcAddress(name:*const u8)->*const c_void;
    fn wglGetCurrentContext()->*const c_void;
    fn glGetTexLevelParameteriv(target:u32,level:i32,pname:u32,out:*mut i32);
    fn glGetIntegerv(pname:u32,out:*mut i32);
}
unsafe fn sample_pos()->Result<[u32;4],String>{
    let ptr=wglGetProcAddress(b"glGetMultisamplefv\0".as_ptr());
    if ptr as usize<=3 || ptr as usize==usize::MAX{return Err("glGetMultisamplefv unavailable".into());}
    let get:unsafe extern "system" fn(u32,u32,*mut f32)=std::mem::transmute(ptr);
    let mut result=[0u32;4];
    for i in 0..2 {
        let mut p=[f32::NAN;2];get(glow::SAMPLE_POSITION,i,p.as_mut_ptr());
        if !p.iter().all(|v|v.is_finite() && (0.0..=1.0).contains(v)){return Err("invalid sample position".into());}
        result[2*i as usize]=p[0].to_bits();result[2*i as usize+1]=p[1].to_bits();
    }
    if result[..2]==result[2..]{return Err("sample positions identical".into());}
    Ok(result)
}
unsafe fn tex_level(p:u32)->i32 {
    let mut n=-1;glGetTexLevelParameteriv(glow::TEXTURE_2D_MULTISAMPLE,0,p,&mut n);n
}
fn require(ok:bool, why:&str)->Result<(),String>{if ok{Ok(())}else{Err(why.into())}}
unsafe fn err(gl:&glow::Context,where_:&str)->Result<(),String>{
    let e=gl.get_error();if e==glow::NO_ERROR{Ok(())}else{Err(format!("{where_}: GL error {e:#x}"))}
}
#[derive(Clone,Copy)]
struct Unit {
    tex2d:Option<glow::Texture>,ms:Option<glow::Texture>,sampler:Option<glow::Sampler>,
}
struct Save {
    fbo:Option<glow::Framebuffer>,read:Option<glow::Framebuffer>,rb:Option<glow::Renderbuffer>,
    program:Option<glow::Program>,vao:Option<glow::VertexArray>,
    viewport:[i32;4],color:[bool;4],depth:bool,blend0:bool,active:u32,units:[Unit;2],
    enabled:Vec<bool>,pack:Vec<i32>,pbo:Option<glow::Buffer>,unpack:Option<glow::Buffer>,
}
impl Save {
    unsafe fn capture(gl:&glow::Context)->Self{
        let active=gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
        let units=std::array::from_fn(|i|{
            gl.active_texture(glow::TEXTURE0+i as u32);
            Unit{tex2d:gl.get_parameter_texture(glow::TEXTURE_BINDING_2D),
                ms:gl.get_parameter_texture(glow::TEXTURE_BINDING_2D_MULTISAMPLE),
                sampler:gl.get_parameter_sampler(glow::SAMPLER_BINDING)}
        });
        gl.active_texture(active);
        let mut viewport=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
        Save{fbo:gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING),
             read:gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING),
             rb:gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING),
             program:gl.get_parameter_program(glow::CURRENT_PROGRAM),
             vao:gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING),
             viewport,color:gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK),
             depth:gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0],blend0:gl.is_enabled(glow::BLEND),
             active,units,enabled:CAPS.iter().map(|&c|gl.is_enabled(c)).collect(),
             pack:PACK.iter().map(|&p|gl.get_parameter_i32(p)).collect(),
             pbo:gl.get_parameter_buffer(glow::PIXEL_PACK_BUFFER_BINDING),
             unpack:gl.get_parameter_buffer(glow::PIXEL_UNPACK_BUFFER_BINDING)}
    }
    unsafe fn restore(&self,gl:&glow::Context){
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,self.fbo);gl.bind_framebuffer(glow::READ_FRAMEBUFFER,self.read);
        gl.bind_renderbuffer(glow::RENDERBUFFER,self.rb);gl.use_program(self.program);gl.bind_vertex_array(self.vao);
        let [x,y,w,h]=self.viewport;gl.viewport(x,y,w,h);
        let [r,g,b,a]=self.color;gl.color_mask_draw_buffer(0,r,g,b,a);gl.depth_mask(self.depth);
        if self.blend0{gl.enable_draw_buffer(glow::BLEND,0)}else{gl.disable_draw_buffer(glow::BLEND,0)}
        for (&cap,&was) in CAPS.iter().zip(&self.enabled){if was{gl.enable(cap)}else{gl.disable(cap)}}
        for (&p,&v) in PACK.iter().zip(&self.pack){gl.pixel_store_i32(p,v);}
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER,self.pbo);gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER,self.unpack);
        for (i,u) in self.units.iter().enumerate(){
            gl.active_texture(glow::TEXTURE0+i as u32);
            gl.bind_texture(glow::TEXTURE_2D,u.tex2d);
            gl.bind_texture(glow::TEXTURE_2D_MULTISAMPLE,u.ms);gl.bind_sampler(i as u32,u.sampler);
        }
        gl.active_texture(self.active);
    }
}
#[derive(Default)]
struct Temps{
    fb:Vec<glow::Framebuffer>,tex:Vec<glow::Texture>,shader:Vec<glow::Shader>,
    program:Option<glow::Program>,vao:Option<glow::VertexArray>,
}
impl Temps{
    unsafe fn new_fb(&mut self,gl:&glow::Context)->Result<glow::Framebuffer,String>{
        let a=gl.create_framebuffer()?;self.fb.push(a);Ok(a)
    }
    unsafe fn new_tex(&mut self,gl:&glow::Context)->Result<glow::Texture,String>{
        let a=gl.create_texture()?;self.tex.push(a);Ok(a)
    }
    unsafe fn new_shader(&mut self,gl:&glow::Context,kind:u32,src:&str)->Result<glow::Shader,String>{
        let a=gl.create_shader(kind)?;self.shader.push(a);gl.shader_source(a,src);gl.compile_shader(a);
        if !gl.get_shader_compile_status(a){return Err(gl.get_shader_info_log(a));} Ok(a)
    }
    unsafe fn free(&self,gl:&glow::Context){
        for &a in &self.fb{gl.delete_framebuffer(a)}
        for &a in &self.tex{gl.delete_texture(a)}
        if let Some(p)=self.program{gl.delete_program(p)}
        for &a in &self.shader{gl.delete_shader(a)}
        if let Some(v)=self.vao{gl.delete_vertex_array(v)}
    }
}
const VS:&str=r#"#version 330 core
void main(){
  vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));
  gl_Position=vec4(p*2.0-1.0,0.0,1.0);
}"#;
const FS:&str=r#"#version 330 core
uniform sampler2DMS srcColor;
uniform sampler2DMS srcDepth;
uniform int sampleIndex;
layout(location=0) out uvec2 oSample;
void main(){
  ivec2 p=ivec2(gl_FragCoord.xy);
  uvec4 c=uvec4(roundEven(texelFetch(srcColor,p,sampleIndex)*255.0));
  uint rgba=c.r|(c.g<<8u)|(c.b<<16u)|(c.a<<24u);
  oSample=uvec2(rgba,floatBitsToUint(texelFetch(srcDepth,p,sampleIndex).r));
}"#;

struct Data {
    rgba:[Vec<u8>;2],depth:[Vec<u8>;2],positions:[u32;4],
    sample_difference_pixels:usize, d24_roundtrip_samples:usize,
}
unsafe fn capture(gl:&glow::Context,s:&Save,t:&mut Temps,uniform_seed469b:bool)->Result<Data,String>{
    require(s.fbo.is_some() && s.viewport==[0,0,W,H],"not actual full scaled opaque FBO")?;
    require(gl.get_parameter_i32(glow::SAMPLE_BUFFERS)==1 && gl.get_parameter_i32(glow::SAMPLES)==2
        && gl.is_enabled(glow::MULTISAMPLE),"source is not MSAA2")?;
    require(gl.get_parameter_i32(glow::MAX_COLOR_TEXTURE_SAMPLES)>=2
        && gl.get_parameter_i32(glow::MAX_DEPTH_TEXTURE_SAMPLES)>=2,"MS texture sample limit")?;
    // OpenGL 3.3 core sec 3.6.3: FRONT_AND_BACK is the only legal
    // PolygonMode face. Some native NVIDIA core drivers only store one
    // result for POLYGON_MODE; always allocate room for both and use
    // distinct sentinels to distinguish an unwritten second lane.
    const G_SENT:i32=i32::MIN+0x101;
    const R_SENT:i32=i32::MIN+0x202;
    let mut poly=[G_SENT;2];gl.get_parameter_i32_slice(glow::POLYGON_MODE,&mut poly);
    err(gl,"glow POLYGON_MODE getter")?;
    let mut raw=[R_SENT;2];glGetIntegerv(glow::POLYGON_MODE,raw.as_mut_ptr());
    err(gl,"native POLYGON_MODE getter")?;
    let profile=gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK);
    err(gl,"polygon profile query")?;
    let core=profile & glow::CONTEXT_CORE_PROFILE_BIT as i32 !=0
        && profile & glow::CONTEXT_COMPATIBILITY_PROFILE_BIT as i32==0;
    let fill=glow::FILL as i32;
    let full=poly==[fill;2] && raw==[fill;2];
    let core_one=core && poly[0]==fill && raw[0]==fill
        && (poly[1]==fill || poly[1]==G_SENT)
        && (raw[1]==fill || raw[1]==R_SENT)
        && !full;
    eprintln!("UNIFORM_DEPTH367_SAMPLE_POLYGON profile={profile:#x} core={core} glow={poly:?} raw={raw:?} expected_fill={fill:#x} two={full} core_single={core_one}");
    require(full || core_one,"nonfill or ambiguous polygon getter (see SAMPLE_POLYGON)")?;
    let clip=gl.get_parameter_i32(glow::MAX_CLIP_DISTANCES).max(0);
    require(!(0..clip).any(|i|gl.is_enabled(glow::CLIP_DISTANCE0+i as u32)),"active clip distance")?;
    require(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE,"source incomplete")?;
    require(gl.get_parameter_i32(glow::DRAW_BUFFER0)==glow::COLOR_ATTACHMENT0 as i32,"source color route")?;
    let source_positions=sample_pos()?;
    // Check actual source attachments, not merely requested render settings.
    for (att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
        let q=|p|gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER,att,p);
        require(q(glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE)==glow::RENDERBUFFER as i32,"source is not a renderbuffer")?;
        let rb=NonZeroU32::new(q(glow::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME) as u32).ok_or("missing source attachment")?;
        gl.bind_renderbuffer(glow::RENDERBUFFER,Some(glow::NativeRenderbuffer(rb)));
        let v=|p|gl.get_renderbuffer_parameter_i32(glow::RENDERBUFFER,p);
        require(v(glow::RENDERBUFFER_INTERNAL_FORMAT)==fmt as i32
            && v(glow::RENDERBUFFER_SAMPLES)==2 && v(glow::RENDERBUFFER_WIDTH)==W
            && v(glow::RENDERBUFFER_HEIGHT)==H,"source format/size/samples differ")?;
        let type_ok=q(glow::FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE)==glow::UNSIGNED_NORMALIZED as i32;
        let components=if att==glow::DEPTH_ATTACHMENT{v(glow::RENDERBUFFER_DEPTH_SIZE)==24}else{
            [glow::RENDERBUFFER_RED_SIZE,glow::RENDERBUFFER_GREEN_SIZE,glow::RENDERBUFFER_BLUE_SIZE,glow::RENDERBUFFER_ALPHA_SIZE].into_iter().all(|p|v(p)==8)};
        require(type_ok && components,"source actual component type/width differ")?;
    }
    gl.bind_framebuffer(glow::READ_FRAMEBUFFER,s.fbo);
    require(gl.check_framebuffer_status(glow::READ_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE
        && gl.get_parameter_i32(glow::READ_BUFFER)==glow::COLOR_ATTACHMENT0 as i32,"source read route not color0")?;
    err(gl,"source verify")?;
    // Scratch same-count, same-format blit. Never resolve, never render back to source.
    gl.disable(glow::SCISSOR_TEST);gl.disable(glow::FRAMEBUFFER_SRGB);
    gl.bind_buffer(glow::PIXEL_PACK_BUFFER,None);gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER,None);
    let copy=t.new_fb(gl)?;gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(copy));
    let mut ms=[None;2];
    for (i,(att,fmt)) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)].into_iter().enumerate(){
        let tex=t.new_tex(gl)?;ms[i]=Some(tex);
        gl.active_texture(glow::TEXTURE0+i as u32);gl.bind_texture(glow::TEXTURE_2D_MULTISAMPLE,Some(tex));
        gl.tex_image_2d_multisample(glow::TEXTURE_2D_MULTISAMPLE,2,fmt as i32,W,H,true);
        require(tex_level(glow::TEXTURE_INTERNAL_FORMAT)==fmt as i32
            && tex_level(glow::TEXTURE_WIDTH)==W && tex_level(glow::TEXTURE_HEIGHT)==H
            && tex_level(glow::TEXTURE_SAMPLES)==2 && tex_level(glow::TEXTURE_FIXED_SAMPLE_LOCATIONS)==1,
            "scratch actual texture format/size/samples/fixed locations differ")?;
        let components=if att==glow::DEPTH_ATTACHMENT{tex_level(glow::TEXTURE_DEPTH_SIZE)==24 && tex_level(glow::TEXTURE_DEPTH_TYPE)==glow::UNSIGNED_NORMALIZED as i32}else{
          [glow::TEXTURE_RED_SIZE,glow::TEXTURE_GREEN_SIZE,glow::TEXTURE_BLUE_SIZE,glow::TEXTURE_ALPHA_SIZE].into_iter().all(|p|tex_level(p)==8)
             && [glow::TEXTURE_RED_TYPE,glow::TEXTURE_GREEN_TYPE,glow::TEXTURE_BLUE_TYPE,glow::TEXTURE_ALPHA_TYPE].into_iter().all(|p|tex_level(p)==glow::UNSIGNED_NORMALIZED as i32)};
        require(components,"scratch actual component type/width differ")?;
        gl.framebuffer_texture_2d(glow::DRAW_FRAMEBUFFER,att,glow::TEXTURE_2D_MULTISAMPLE,Some(tex),0);
    }
    gl.draw_buffer(glow::COLOR_ATTACHMENT0);
    require(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE
        && gl.get_parameter_i32(glow::SAMPLE_BUFFERS)==1 && gl.get_parameter_i32(glow::SAMPLES)==2,"scratch MSAA FBO incomplete")?;
    require(source_positions==sample_pos()?,"source/scratch sample position topology differs")?;
    err(gl,"scratch MSAA verify")?;
    gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT,glow::NEAREST);
    err(gl,"same-count color+depth blit")?;
    let out=t.new_fb(gl)?;gl.bind_framebuffer(glow::FRAMEBUFFER,Some(out));
    let packed=t.new_tex(gl)?;gl.active_texture(glow::TEXTURE0);gl.bind_texture(glow::TEXTURE_2D,Some(packed));
    gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RG32UI as i32,W,H,0,glow::RG_INTEGER,glow::UNSIGNED_INT,glow::PixelUnpackData::Slice(None));
    gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MIN_FILTER,glow::NEAREST as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAG_FILTER,glow::NEAREST as i32);
    gl.framebuffer_texture_2d(glow::FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::TEXTURE_2D,Some(packed),0);
    gl.draw_buffer(glow::COLOR_ATTACHMENT0);gl.read_buffer(glow::COLOR_ATTACHMENT0);
    require(gl.check_framebuffer_status(glow::FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE
        && gl.get_parameter_i32(glow::SAMPLE_BUFFERS)==0,"integer pack FBO incomplete or multisampled")?;
    for &cap in CAPS{gl.disable(cap);}
    gl.color_mask_draw_buffer(0,true,true,true,true);gl.disable_draw_buffer(glow::BLEND,0);gl.depth_mask(false);gl.viewport(0,0,W,H);
    for &p in PACK{gl.pixel_store_i32(p,if p==glow::PACK_ALIGNMENT{4}else{0});}
    let vao=gl.create_vertex_array()?;t.vao=Some(vao);gl.bind_vertex_array(Some(vao));
    let v=t.new_shader(gl,glow::VERTEX_SHADER,VS)?;
    let f=t.new_shader(gl,glow::FRAGMENT_SHADER,FS)?;
    let p=gl.create_program()?;t.program=Some(p);gl.attach_shader(p,v);gl.attach_shader(p,f);gl.link_program(p);
    if !gl.get_program_link_status(p){return Err(gl.get_program_info_log(p));}
    gl.use_program(Some(p));
    for i in 0..2 {
        gl.active_texture(glow::TEXTURE0+i as u32);
        gl.bind_texture(glow::TEXTURE_2D_MULTISAMPLE,ms[i]);gl.bind_sampler(i as u32,None);
    }
    let uc=gl.get_uniform_location(p,"srcColor").ok_or("missing srcColor")?;
    let ud=gl.get_uniform_location(p,"srcDepth").ok_or("missing srcDepth")?;
    let us=gl.get_uniform_location(p,"sampleIndex").ok_or("missing sampleIndex")?;
    gl.uniform_1_i32(Some(&uc),0);gl.uniform_1_i32(Some(&ud),1);
    err(gl,"integer sample pack setup")?;
    let size=W as usize*H as usize;
    let mut rgba:[Vec<u8>;2]=std::array::from_fn(|_|Vec::with_capacity(size*4));
    let mut depth:[Vec<u8>;2]=std::array::from_fn(|_|Vec::with_capacity(size*4));
    let mut packed_bytes=vec![0u8;size*8];
    let mut d24_roundtrip_samples=0usize;
    for i in 0..2{
        gl.clear_buffer_u32_slice(glow::COLOR,0,&[0xDEADBEEF,0xFFFFFFFF,0,0]);
        gl.uniform_1_i32(Some(&us),i as i32);gl.draw_arrays(glow::TRIANGLES,0,3);
        gl.read_pixels(0,0,W,H,glow::RG_INTEGER,glow::UNSIGNED_INT,glow::PixelPackData::Slice(Some(&mut packed_bytes)));
        err(gl,"individual MSAA sample read")?;
        for px in packed_bytes.chunks_exact(8){
            let c=u32::from_ne_bytes(px[..4].try_into().unwrap());
            let b=u32::from_ne_bytes(px[4..].try_into().unwrap());
            let d=f32::from_bits(b);
            require(d.is_finite() && (0.0..=1.0).contains(&d),"unwritten/invalid depth sample")?;
            // OpenGL 3.3 sec 2.1.5: normalized D24 c/(2^24-1).
            // Check each observed float is a valid nearest binary32 encoding
            // of a D24 code; do NOT quantize actual comparison to fewer bits.
            let n=(d as f64*16777215.0).round();
            require(((n/16777215.0) as f32).to_bits()==b,"D24 fetch not nearest binary32: refuse depth proof")?;
            d24_roundtrip_samples+=1;
            rgba[i].extend_from_slice(&c.to_le_bytes());depth[i].extend_from_slice(&b.to_le_bytes());
        }
    }
    let sample_difference_pixels=rgba[0].chunks_exact(4).zip(rgba[1].chunks_exact(4))
        .zip(depth[0].chunks_exact(4).zip(depth[1].chunks_exact(4)))
        .filter(|((a,b),(c,d))|a!=b || c!=d).count();
    require((sample_difference_pixels>0||uniform_seed469b) && d24_roundtrip_samples==2*size,"readback looks resolved/replicated or incomplete")?;
    Ok(Data{rgba,depth,positions:source_positions,sample_difference_pixels,d24_roundtrip_samples})
}

fn save_file(dir:&std::path::Path,leaf:&str,data:&[u8])->Result<(),String>{
    let mut f=std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(leaf)).map_err(|e|e.to_string())?;
    f.write_all(data).map_err(|e|e.to_string())?;f.sync_all().map_err(|e|e.to_string())
}
pub(super) unsafe fn observe(gl:&glow::Context,allowed:bool,actual:(u32,u32),mode:u8,eye:[f32;3],vp:[f32;16]){
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if !*ON.get_or_init(||std::env::var("OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && super::super::super::small346()){return;}
    if !super::REQUEST346.load(Ordering::Relaxed){return;}
    static TRIED:AtomicBool=AtomicBool::new(false);
    if TRIED.swap(true,Ordering::Relaxed){return;}
    let result=(||->Result<(),String>{
        require(allowed && ((mode==1 && actual==(0,0)) ||
            (mode==2 && actual.0>0 && actual.1==176604)),"sample hook reached with wrong route/count")?;
        err(gl,"before sample hook")?;
        let state=Save::capture(gl);
        let mut temps=Temps::default();
        let data=capture(gl,&state,&mut temps,false);
        state.restore(gl);temps.free(gl);err(gl,"sample hook restored/deleted")?;
        let data=data?;
        let path=PathBuf::from(std::env::var_os("OPENANI_VISUAL_QA_OUT").ok_or("missing QA path")?);
        require(path.is_dir(),"QA output directory missing")?;
        let meta=serde_json::json!({
          "width":W,"height":H,"samples":2,"fixed_locations":true,
          "depth_internal":"DEPTH_COMPONENT24","depth_encoding":"normalized-d24-nearest-f32-bits",
          "color_internal":"RGBA8","phase":"opaque-final","shot":0,
          "ordered_sample_position_f32_bits":data.positions,
          "sample_difference_pixels":data.sample_difference_pixels,
          "d24_roundtrip_samples":data.d24_roundtrip_samples,
          "eye_f32_bits":eye.map(f32::to_bits),"matrix_f32_bits":vp.map(f32::to_bits),
          "vendor":gl.get_parameter_string(glow::VENDOR),"renderer":gl.get_parameter_string(glow::RENDERER),
          "version":gl.get_parameter_string(glow::VERSION)
        });
        err(gl,"metadata")?;
        for i in 0..2 {
            save_file(&path,&format!("uniform-depth367-s{i}.rgba"),&data.rgba[i])?;
            save_file(&path,&format!("uniform-depth367-s{i}.depthbits"),&data.depth[i])?;
        }
        save_file(&path,"uniform-depth367-msaa.json",&serde_json::to_vec_pretty(&meta).map_err(|e|e.to_string())?)?;
        eprintln!("UNIFORM_DEPTH367_SAMPLE_ROUTE mode={mode} draws={} indices={} same_count_blit=true actual_diff_pixels={} d24_roundtrip={}",
            actual.0,actual.1,data.sample_difference_pixels,data.d24_roundtrip_samples);
        eprintln!("UNIFORM_DEPTH367_SAMPLE_PROOF shot=0 phase=opaque-final width=1920 height=1080 samples=2 fixed_locations=true depth_bits=true rgba8=true");
        Ok(())
    })();
    if let Err(e)=result{eprintln!("UNIFORM_DEPTH367_SAMPLE_REJECT {e}");}
}


pub(super) struct Snap423(Data);
unsafe fn snap423(gl:&glow::Context)->Result<Data,String>{
    let saved=Save::capture(gl);let mut t=Temps::default();let data=capture(gl,&saved,&mut t,false);
    saved.restore(gl);t.free(gl);err(gl,"HALL423 restored sample extraction")?;data
}
// A private MSAA2 renderbuffer twin seeded BEFORE ordinary opaque draw. It is never resolved or displayed.
pub(super) unsafe fn scratch423<T,F:FnOnce()->T>(gl:&glow::Context,draw:F)->Result<(Snap423,T),String>{
    err(gl,"HALL423 seed entry")?;
    let saved=Save::capture(gl);
    let mut fb=None;let mut rbs=Vec::new();
    let result=(||{
        let samples=gl.get_parameter_i32(glow::SAMPLES);
        if !(saved.fbo.is_some() && saved.viewport==[0,0,W,H] && samples==2){
            return Err(format!("not native proof source fbo={:?} viewport={:?} samples={samples}",saved.fbo,saved.viewport));
        }
        let positions=sample_pos()?;
        let dst=gl.create_framebuffer()?;fb=Some(dst);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,saved.fbo);gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(dst));
        for (att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
            let rb=gl.create_renderbuffer()?;rbs.push(rb);gl.bind_renderbuffer(glow::RENDERBUFFER,Some(rb));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER,2,fmt,W,H);
            gl.framebuffer_renderbuffer(glow::DRAW_FRAMEBUFFER,att,glow::RENDERBUFFER,Some(rb));
        }
        gl.draw_buffer(glow::COLOR_ATTACHMENT0);
        require(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE && sample_pos()?==positions,"MSAA scratch topology mismatch")?;
        require(gl.get_parameter_i32(glow::READ_BUFFER)==glow::COLOR_ATTACHMENT0 as i32,"pre-opaque READ_BUFFER is not color 0")?;
        let sc=gl.is_enabled(glow::SCISSOR_TEST);let srgb=gl.is_enabled(glow::FRAMEBUFFER_SRGB);
        gl.disable(glow::SCISSOR_TEST);gl.disable(glow::FRAMEBUFFER_SRGB);
        gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT,glow::NEAREST);
        if sc{gl.enable(glow::SCISSOR_TEST)}if srgb{gl.enable(glow::FRAMEBUFFER_SRGB)}
        err(gl,"HALL423 equal sample pre-opaque seed")?;
        let usage=draw();err(gl,"HALL423 stock scratch draw")?;
        Ok((Snap423(snap423(gl)?),usage))
    })();
    saved.restore(gl);if let Some(f)=fb{gl.delete_framebuffer(f);}for rb in rbs{gl.delete_renderbuffer(rb);}
    err(gl,"HALL423 stock scratch disposal")?;result
}
pub(super) unsafe fn compare423(gl:&glow::Context,reference:Snap423,leg:usize,draws:u64,indices:u64)->Result<(),String>{
    use sha2::{Digest,Sha256};
    let a=reference.0;let b=snap423(gl)?;

    if (a.rgba!=b.rgba || a.depth!=b.depth) && std::env::var_os("OPENANI_PERF_SPIRV458_PROOF").is_some(){
        for lane in 0..2{
            let mut rgb_pixels=0usize;let mut alpha_pixels=0usize;let mut depth_samples=0usize;let mut rgb_max=0u8;let mut alpha_max=0u8;let mut depth_max=0u32;
            for (x,y) in a.rgba[lane].chunks_exact(4).zip(b.rgba[lane].chunks_exact(4)){
                let m=(0..3).map(|i|x[i].abs_diff(y[i])).max().unwrap_or(0);if m!=0{rgb_pixels+=1;rgb_max=rgb_max.max(m);}
                let v=x[3].abs_diff(y[3]);if v!=0{alpha_pixels+=1;alpha_max=alpha_max.max(v);}
            }
            for (x,y) in a.depth[lane].chunks_exact(4).zip(b.depth[lane].chunks_exact(4)){
                if x!=y{depth_samples+=1;let d=|v:&[u8]|(f32::from_bits(u32::from_le_bytes(v.try_into().unwrap())) as f64*16777215.0).round() as u32;
                    depth_max=depth_max.max(d(x).abs_diff(d(y)));}
            }
            eprintln!("SPIRV458 mismatch leg={leg} lane={lane} rgb_pixels={rgb_pixels} rgb_max={rgb_max} alpha_pixels={alpha_pixels} alpha_max={alpha_max} depth_samples={depth_samples} d24_max={depth_max} pixels={}",a.rgba[lane].len()/4);
        }
    }
    require(a.positions==b.positions && a.rgba==b.rgba && a.depth==b.depth && a.sample_difference_pixels==b.sample_difference_pixels && a.d24_roundtrip_samples==b.d24_roundtrip_samples,"actual RGBA8/D24 mismatch")?;
    eprintln!("HALL423 sample leg={leg} native=1920x1080 msaa=2 geometry_exact=true rgba0=true d240=true draws={draws} indices={indices} distinct_pixels={} positions={:?} rgba_sha={:x}/{:x} d24_sha={:x}/{:x}",b.sample_difference_pixels,b.positions,Sha256::digest(&b.rgba[0]),Sha256::digest(&b.rgba[1]),Sha256::digest(&b.depth[0]),Sha256::digest(&b.depth[1]));
    Ok(())
}

// Private counterfactual only. Each A/B/A arm starts from the identical
// original pre-opaque RGBA8/D24 MSAA2 seed in a single reused scratch target.
// TIMESTAMP brackets opaque submission alone; no readback/wait/finish.
pub(super) unsafe fn triplet460<T,F:FnMut(usize)->T>(gl:&glow::Context,mut draw:F)->Result<(Vec<glow::Query>,Vec<T>),String>{
    err(gl,"SPIRV460 seed entry")?;
    let saved=Save::capture(gl);let mut fb=None;let mut rbs=Vec::new();let mut queries=Vec::new();
    let result=(||{
        require(saved.fbo.is_some() && saved.read==saved.fbo && saved.viewport==[0,0,W,H]
            && gl.get_parameter_i32(glow::SAMPLES)==2 && gl.is_enabled(glow::MULTISAMPLE),"non-native timed scratch source")?;
        let positions=sample_pos()?;
        let dst=gl.create_framebuffer()?;fb=Some(dst);gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(dst));
        for (att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
            let rb=gl.create_renderbuffer()?;rbs.push(rb);gl.bind_renderbuffer(glow::RENDERBUFFER,Some(rb));gl.renderbuffer_storage_multisample(glow::RENDERBUFFER,2,fmt,W,H);
            gl.framebuffer_renderbuffer(glow::DRAW_FRAMEBUFFER,att,glow::RENDERBUFFER,Some(rb));
        }
        gl.draw_buffer(glow::COLOR_ATTACHMENT0);
        require(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE && sample_pos()?==positions,"timed scratch topology mismatch")?;
        for _ in 0..6{queries.push(gl.create_query()?);}
        let mut usage=Vec::with_capacity(3);
        for arm in 0..3{
            saved.restore(gl);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,saved.fbo);gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(dst));
            require(gl.get_parameter_i32(glow::READ_BUFFER)==glow::COLOR_ATTACHMENT0 as i32 && sample_pos()?==positions,"timed scratch seed state")?;
            let sc=gl.is_enabled(glow::SCISSOR_TEST);let srgb=gl.is_enabled(glow::FRAMEBUFFER_SRGB);
            gl.disable(glow::SCISSOR_TEST);gl.disable(glow::FRAMEBUFFER_SRGB);
            gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT,glow::NEAREST);
            if sc{gl.enable(glow::SCISSOR_TEST)}if srgb{gl.enable(glow::FRAMEBUFFER_SRGB)}
            err(gl,"SPIRV460 same seed")?;
            gl.query_counter(queries[arm*2],glow::TIMESTAMP);
            usage.push(draw(arm));
            gl.query_counter(queries[arm*2+1],glow::TIMESTAMP);
            err(gl,"SPIRV460 opaque timestamps")?;
        }
        Ok(usage)
    })();
    saved.restore(gl);if let Some(f)=fb{gl.delete_framebuffer(f);}for rb in rbs{gl.delete_renderbuffer(rb);}
    if let Err(e)=err(gl,"SPIRV460 scratch restore"){for q in queries{gl.delete_query(q);}return Err(e);}
    match result{Ok(usage)=>Ok((queries,usage)),Err(e)=>{for q in queries{gl.delete_query(q);}Err(e)}}
}

// Oracle462: diagnostic only. Compare actual stock opaque against a replay with
// the same stock programs and original pre-opaque color, but stock final D24.
// Never display an oracle arm. Quality and timing modes are separate runs.
use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize,Ordering as Ord462};
const FS462:u32=0x82f4;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
struct Issue462(i32,i32,(i32,i32),i32,Option<glow::Program>);
#[derive(Default)]
struct Ledger462{arm:u8,quality:bool,reject:bool,issues:Vec<Issue462>,writes:Vec<bool>,fast:Option<Fast472>}
thread_local!{static LEDGER462:RefCell<Ledger462>=RefCell::new(Ledger462::default());}
thread_local!{static PROGRAMS462:RefCell<Vec<(usize,glow::Program)>>=const{RefCell::new(Vec::new())};}
#[derive(Clone)]
struct Fast472{ctx:usize,base:glow::Program,programs:Vec<glow::Program>}
thread_local!{static READY472:RefCell<Option<Fast472>>=const{RefCell::new(None)};}
pub(super) fn source_ok462(stages:&[(u32,String)])->bool{
    if oracle462_mode()==0&&!super::ordinary478_guard::warm_requested(){return false;}
    let [(vk,v),(fk,f)]=stages else{return false;};
    let deny=["gl_FragDepth","gl_SampleMask","imageStore","imageAtomic","atomicCounter","atomicAdd(","atomicMin(","atomicMax(","atomicAnd(","atomicOr(","atomicXor(","atomicExchange(","atomicCompSwap(","memoryBarrier(","barrier(","GL_ARB_shader_storage_buffer_object","GL_NV_shader_buffer_store","GL_NV_shader_buffer_load"];
    *vk==glow::VERTEX_SHADER&&*fk==glow::FRAGMENT_SHADER&&![v,f].into_iter().any(|s|deny.iter().any(|x|s.contains(x)))
}
pub(super) fn certify462(program:glow::Program,safe:bool){
    if oracle462_mode()==0&&!super::ordinary478_guard::warm_requested(){return;}
    let context=unsafe{wglGetCurrentContext()} as usize;
    PROGRAMS462.with(|p|{let mut p=p.borrow_mut();p.retain(|&(c,x)|c==context&&x!=program);if safe&&context!=0{p.push((context,program));}});
    eprintln!("ORACLE462 source program={program:?} no_depth_sample_write_or_side_effect={safe}");
}
pub(super) fn program_ok462(program:glow::Program)->bool{let context=unsafe{wglGetCurrentContext()} as usize;context!=0&&PROGRAMS462.with(|p|p.borrow().contains(&(context,program)))}
pub(super) fn oracle462_mode()->u8{match std::env::var("OPENANI_PERF_ORACLE462").as_deref(){Ok("quality")=>1,Ok("timing")=>2,_=>0}}
pub(super) fn coverage466_enabled()->bool{
    {static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();*ON.get_or_init(||super::ordinary478_guard::warm_requested()||matches!((std::env::var("OPENANI_PERF_COVERAGE466").as_deref(),oracle462_mode()),(Ok("quality"),1)|(Ok("timing"),2)))}
}
thread_local!{
    static COVERAGE466:RefCell<Vec<(usize,super::coverage466::Coverage466)>>=const{RefCell::new(Vec::new())};
    static COVERAGE_ARM466:RefCell<CoverageArm466>=RefCell::new(CoverageArm466::default());
}
#[derive(Default)]
struct CoverageArm466{seen:Vec<glow::Program>,draws:usize,skipped:usize,indices:u64,uniforms:usize,copy_us:u128,fallback:usize,fallback_indices:u64,events:Vec<(i32,i32,(i32,i32),i32,glow::Program,bool,bool)>}
pub(super) unsafe fn certify466(gl:&glow::Context,program:glow::Program,stages:&[(u32,String)]){
    if !coverage466_enabled()||!source_ok462(stages){return;}
    let ctx=wglGetCurrentContext() as usize;
    let [(vk,v),(fk,f)]=stages else{return;};
    if ctx==0||*vk!=glow::VERTEX_SHADER||*fk!=glow::FRAGMENT_SHADER{return;}
    let started=std::time::Instant::now();
    match super::coverage466::Coverage466::create(gl,program,v,f){
        Ok(c)=>COVERAGE466.with(|v|{let mut v=v.borrow_mut();
            if super::coverage467::enabled(){
                if let Err(e)=super::coverage467::register(gl,c.stock,c.depth){eprintln!("COVERAGE467 REJECT stock={program:?} {e}");}
            }
            if let Some(i)=v.iter().position(|(x,p)|*x==ctx&&p.stock==program){let (_,old)=v.remove(i);gl.delete_program(old.depth);}
            v.retain(|(x,_)|*x==ctx);v.push((ctx,c));eprintln!("COVERAGE466 register stock={program:?} pairs={} wall_ms={:.3}",v.len(),started.elapsed().as_secs_f64()*1000.);
        }),
        Err(e)=>{if main469_mode()!=0&&e.contains("warm cache miss/invalid"){MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT warm cache unavailable stock={program:?} no_source_compile=true");}eprintln!("COVERAGE466 unlinked stock={program:?} reason={e}");},
    }
}
pub(super) fn coverage466_depth_arm()->bool{coverage466_enabled()&&LEDGER462.with(|l|l.borrow().arm==4)}
pub(super) unsafe fn coverage466_issue(gl:&glow::Context,lo:i32,hi:i32,key:(i32,i32),count:i32,expected_program:glow::Program,expected_write:bool){
    let fast_ctx=LEDGER462.with(|l|l.borrow().fast.as_ref().map(|f|f.ctx));
    let (stock,write)=if fast_ctx.is_some(){(expected_program,expected_write)}else{
        let write=gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0];
        let Some(stock)=gl.get_parameter_program(glow::CURRENT_PROGRAM)else{oracle462_reject("coverage466 no stock program");return;};
        if stock!=expected_program||write!=expected_write||!program_ok462(stock){oracle462_reject("coverage466 unexpected current program/write or uncertified source");return;}
        (stock,write)
    };
    if !write{
        COVERAGE_ARM466.with(|a|{let mut a=a.borrow_mut();a.skipped+=1;a.events.push((lo,hi,key,count,stock,false,false));});
        return;
    }
    let ctx=fast_ctx.unwrap_or_else(||wglGetCurrentContext() as usize);
    let quality=LEDGER462.with(|l|l.borrow().quality);
    let result=COVERAGE466.with(|m|->Result<(),String>{
        let m=m.borrow();
        COVERAGE_ARM466.with(|a|->Result<(),String>{
            let mut a=a.borrow_mut();
            let linked=m.iter().find(|(x,r)|*x==ctx&&r.stock==stock);
            let fallback=if let Some((_,c))=linked{
                let dynamic=a.seen.contains(&stock);let started=std::time::Instant::now();
                a.uniforms+=if super::coverage467::enabled(){super::coverage467::flush(gl,c.stock,c.depth,dynamic,quality)?}else{c.copy_from_stock(gl,dynamic,quality)?};a.copy_us+=started.elapsed().as_micros();
                if !dynamic{a.seen.push(stock);}
                gl.use_program(Some(c.depth));false
            }else{
                a.fallback+=1;a.fallback_indices+=(hi-lo) as u64*count as u64;true
            };
            if count==1{gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);}else{gl.draw_elements_instanced(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4,count);}
            if !fallback{gl.use_program(Some(stock));}
            if gl.get_error()!=glow::NO_ERROR{return Err("coverage466 depth issue GL error".into());}
            a.draws+=1;a.indices+=(hi-lo) as u64*count as u64;
            a.events.push((lo,hi,key,count,stock,true,fallback));Ok(())
        })
    });
    if let Err(e)=result{eprintln!("COVERAGE466 REJECT issue range={lo}..{hi} key={key:?} stock={stock:?} depth_write={write} {e}");oracle462_reject(&e);}
}
unsafe fn color_mask466b(gl:&glow::Context)->Result<[bool;4],String>{
    let p=wglGetProcAddress(b"glGetBooleani_v\0".as_ptr());
    if p as usize<=3||p as usize==usize::MAX{return Err("coverage466b indexed color mask query unavailable".into());}
    let get:unsafe extern "system" fn(u32,u32,*mut u8)=std::mem::transmute(p);
    let mut mask=[0u8;4];get(glow::COLOR_WRITEMASK,0,mask.as_mut_ptr());
    if gl.get_error()!=glow::NO_ERROR{return Err("coverage466b indexed color mask query error".into());}
    Ok(mask.map(|v|v!=0))
}
pub(super) fn oracle462_active()->bool{LEDGER462.with(|l|l.borrow().arm!=0)}
pub(super) fn oracle462_equal()->bool{LEDGER462.with(|l|l.borrow().arm==2)}
pub(super) fn oracle462_reject(why:&str){LEDGER462.with(|l|{let mut l=l.borrow_mut();if l.arm!=0&&!l.reject{l.reject=true;eprintln!("ORACLE462 REJECT issue {why}");}});}
pub(super) unsafe fn oracle462_issue(gl:&glow::Context,lo:i32,hi:i32,key:(i32,i32),count:i32,expected_program:glow::Program,expected_write:bool)->bool{
    LEDGER462.with(|l|{
        let mut l=l.borrow_mut();if l.arm==0{return true;}
        let quality=l.quality;let arm=l.arm;
        let fast=l.fast.as_ref().map(|f|f.programs.contains(&expected_program));
        let actual_program=if fast.is_some(){Some(expected_program)}else if quality||coverage466_enabled(){gl.get_parameter_program(glow::CURRENT_PROGRAM)}else{None};
        let mut reject=|why:&str|{if !l.reject{eprintln!("COVERAGE466 REJECT logical arm={arm} range={lo}..{hi} key={key:?} count={count} stock={actual_program:?} reason={why}");}l.reject=true;false};
        if lo<0||hi<=lo||lo%3!=0||hi%3!=0||count<1{return reject("invalid range");}
        if let Some(certified)=fast{
            if !certified||!matches!(arm,2|4)||quality||(arm==2&&expected_write){return reject("472 uncertified fast issue program, arm, or write mask");}
            l.writes.push(expected_write);
        }else if quality||coverage466_enabled(){
            if actual_program!=Some(expected_program)||!actual_program.is_some_and(program_ok462){return reject("unexpected or unverified current stock program");}
            let want=if arm==2{glow::EQUAL}else{glow::LEQUAL};
            let depth=gl.get_parameter_i32(glow::DEPTH_FUNC);
            let writes=gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0];
            let mask=match color_mask466b(gl){Ok(x)=>x,Err(e)=>return reject(&e)};
            let test=gl.is_enabled(glow::DEPTH_TEST);let blend=gl.is_enabled(glow::BLEND);let stencil=gl.is_enabled(glow::STENCIL_TEST);
            if depth!=want as i32||writes!=expected_write||(arm==2&&writes)||!test||blend||stencil||mask!=[arm!=4;4]{
                return reject(&format!("state depth={depth} expected={want} depth_write={writes} depth_test={test} blend={blend} stencil={stencil} mask0={mask:?} expected_mask={:?} nonindexed={:?}",[arm!=4;4],gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)));
            }
            l.writes.push(writes);
        }
        l.issues.push(Issue462(lo,hi,key,count,actual_program));true
    })
}
fn start462(arm:u8,quality:bool){LEDGER462.with(|l|*l.borrow_mut()=Ledger462{arm,quality,reject:false,issues:Vec::new(),writes:Vec::new(),fast:None});}
unsafe fn check472(gl:&glow::Context,s:&Save,arm:u8,f:&Fast472)->Result<(),String>{
    require(f.ctx!=0&&wglGetCurrentContext() as usize==f.ctx,"472 context changed")?;
    let mut viewport=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
    let mut scissor=[0;4];gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor);
    require(gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING)==s.fbo&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING)==s.read&&viewport==s.viewport&&(!gl.is_enabled(glow::SCISSOR_TEST)||scissor==[0,0,W,H]),"472 actual batch framebuffer/viewport/scissor changed")?;
    require(gl.get_parameter_program(glow::CURRENT_PROGRAM)==Some(f.base),"472 batch base program not restored")?;
    let depth=if arm==2{glow::EQUAL}else{glow::LEQUAL};
    require(gl.get_parameter_i32(glow::DEPTH_FUNC)==depth as i32&&gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]==(arm!=2)&&color_mask466b(gl)?==[arm!=4;4]&&gl.is_enabled(glow::DEPTH_TEST)&&!gl.is_enabled(glow::BLEND)&&!gl.is_enabled(glow::STENCIL_TEST),"472 actual batch depth/blend/stencil/color state mismatch")?;
    err(gl,"472 actual batch GL error")
}
unsafe fn start472(gl:&glow::Context,s:&Save,arm:u8,proof:bool)->Result<(),String>{
    start462(arm,proof);
    let f=READY472.with(|f|f.borrow().clone()).ok_or("472 missing frozen program certification")?;
    check472(gl,s,arm,&f)?;
    if !proof{LEDGER462.with(|l|l.borrow_mut().fast=Some(f));}
    Ok(())
}
unsafe fn end472(gl:&glow::Context,s:&Save,arm:u8,proof:bool)->Result<(),String>{
    let f=READY472.with(|f|f.borrow().clone()).ok_or("472 missing frozen program certification")?;
    check472(gl,s,arm,&f)?;
    let ok=LEDGER462.with(|l|{let l=l.borrow();l.arm==arm&&!l.reject&&!l.issues.is_empty()&&l.fast.is_some()==!proof});
    require(ok,"472 batch logical issue rejection or empty ledger")
}
fn take462()->Ledger462{LEDGER462.with(|l|std::mem::take(&mut *l.borrow_mut()))}
static FBO462:AtomicBool=AtomicBool::new(false);
pub(super) fn set_fbo462(ok:bool){FBO462.store(ok,Ordering::Relaxed);}
pub(super) fn fbo462()->bool{FBO462.load(Ordering::Relaxed)}
static FRAMES462:AtomicUsize=AtomicUsize::new(0);static ISSUED462:AtomicUsize=AtomicUsize::new(0);
static FAIL462:AtomicBool=AtomicBool::new(false);
struct Pending462{queries:Vec<glow::Query>,fs:bool,seq:usize,leg:usize,issues:usize,created:std::time::Instant,cpu466:f64}
thread_local!{static PENDING462:RefCell<Vec<Pending462>>=const{RefCell::new(Vec::new())};}
pub(super) fn oracle462_due()->bool{
    let mode=oracle462_mode();if mode==0||FAIL462.load(Ordering::Relaxed)||ISSUED462.load(Ord462::Relaxed)>=6{return false;}
    if PENDING462.with(|p|p.borrow().len())>=2{return false;}
    let f=FRAMES462.fetch_add(1,Ord462::Relaxed);f%(if mode==1{40}else{12})==0
}
fn fail462(why:&str){FAIL462.store(true,Ordering::Relaxed);eprintln!("ORACLE462 REJECT {why}");}
fn same462(a:&Data,b:&Data)->bool{a.positions==b.positions&&a.rgba==b.rgba&&a.depth==b.depth&&a.sample_difference_pixels==b.sample_difference_pixels&&a.d24_roundtrip_samples==b.d24_roundtrip_samples}
fn report_mismatch462(a:&Data,b:&Data,which:&str){
    for lane in 0..2{let(mut rgb,mut alpha,mut depth)=(0u64,0u64,0u64);let(mut rm,mut am,mut dm)=(0u8,0u8,0u32);
        for (x,y) in a.rgba[lane].chunks_exact(4).zip(b.rgba[lane].chunks_exact(4)){let m=(0..3).map(|i|x[i].abs_diff(y[i])).max().unwrap_or(0);if m!=0{rgb+=1;rm=rm.max(m);}let m=x[3].abs_diff(y[3]);if m!=0{alpha+=1;am=am.max(m);}}
        for (x,y) in a.depth[lane].chunks_exact(4).zip(b.depth[lane].chunks_exact(4)){if x!=y{depth+=1;let d=|v:&[u8]|(f32::from_bits(u32::from_le_bytes(v.try_into().unwrap())) as f64*16777215.0).round() as u32;dm=dm.max(d(x).abs_diff(d(y)));}}
        eprintln!("ORACLE462 mismatch pair={which} lane={lane} rgb_pixels={rgb} rgb_max={rm} alpha_pixels={alpha} alpha_max={am} depth_samples={depth} d24_max={dm}");
    }
}
// Numeric query is optional; require the actual GL extension and no active
// conflicting FS statistics query (use raw glGetQueryiv to avoid a blocking result).
unsafe fn fs462(gl:&glow::Context)->bool{
    let v=gl.version();if !(v.major>4||v.major==4&&v.minor>=6||gl.supported_extensions().contains("GL_ARB_pipeline_statistics_query")){return false;}
    if std::env::var("OPENANI_QA_OPAQUE_FRAGS277").as_deref()==Ok("1"){return false;}
    let p=wglGetProcAddress(b"glGetQueryiv\0".as_ptr());if p as usize<=3||p as usize==usize::MAX{return false;}
    let get:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(p);let mut current=-1;get(FS462,0x8865,&mut current);current==0
}
pub(super) struct Shot462<T>{usage:T,reference:Option<Snap423>,queries:Vec<glow::Query>,fs:bool,seq:usize,leg:usize,issues:usize,indices:u64,cpu466:f64}
pub(super) unsafe fn oracle462<T:PartialEq,F:FnMut()->T>(gl:&glow::Context,leg:usize,mut draw:F)->Result<Shot462<T>,String>{
    err(gl,"oracle entry")?;let mode=oracle462_mode();require(mode!=0&&leg<3&&fbo462(),"oracle private mode/native guard")?;
    // Timing runner must validate the quality receipt for this exact source and
    // native cohort; runtime requires an explicit receipt token as well.
    if mode==2{require(std::env::var("OPENANI_PERF_ORACLE462_QUALITY_SHA").is_ok_and(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit())),"timing requires quality receipt pin")?;}
    let saved=Save::capture(gl);let depth_func=gl.get_parameter_i32(glow::DEPTH_FUNC) as u32;
    let mut fb=Vec::new();let mut rbs=Vec::new();let mut queries=Vec::new();let mut fs_active466=false;
    let result=(||->Result<Shot462<T>,String>{
        require(saved.fbo.is_some()&&saved.read==saved.fbo&&saved.viewport==[0,0,W,H]&&saved.color==[true;4]&&saved.depth&&depth_func==glow::LEQUAL&&gl.is_enabled(glow::DEPTH_TEST)&&gl.get_parameter_i32(glow::SAMPLES)==2&&gl.is_enabled(glow::MULTISAMPLE),"oracle source state")?;
        for c in [glow::BLEND,glow::STENCIL_TEST,glow::SCISSOR_TEST,glow::COLOR_LOGIC_OP,glow::SAMPLE_ALPHA_TO_COVERAGE,glow::SAMPLE_ALPHA_TO_ONE,glow::SAMPLE_COVERAGE,glow::SAMPLE_MASK,glow::RASTERIZER_DISCARD,glow::POLYGON_OFFSET_FILL]{require(!gl.is_enabled(c),"oracle unsupported render state")?;}
        let mut depth_range=[f32::NAN;2];gl.get_parameter_f32_slice(glow::DEPTH_RANGE,&mut depth_range);
        require(depth_range==[0.,1.]&&!gl.is_enabled(glow::DEPTH_CLAMP),"oracle unsupported depth range/clamp")?;
        let ver=gl.version();let sample_shading_supported=ver.major>=4||gl.supported_extensions().contains("GL_ARB_sample_shading");
        let sample_shading=if sample_shading_supported{gl.is_enabled(glow::SAMPLE_SHADING)}else{false};let mut min_shading=[0f32];
        if sample_shading_supported{gl.get_parameter_f32_slice(glow::MIN_SAMPLE_SHADING_VALUE,&mut min_shading);}
        eprintln!("ORACLE462 raster_state depth_range={depth_range:?} depth_clamp=false sample_shading_supported={sample_shading_supported} sample_shading={sample_shading} min={:?}",min_shading[0]);
        // Verify the original target is RGBA8/D24 renderbuffers, not just same size.
        for (att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
            require(gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER,att,glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE)==glow::RENDERBUFFER as i32,"oracle source attachment type")?;
            let rb=NonZeroU32::new(gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER,att,glow::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME) as u32).ok_or("oracle source attachment missing")?;
            gl.bind_renderbuffer(glow::RENDERBUFFER,Some(glow::NativeRenderbuffer(rb)));
            let p=|x|gl.get_renderbuffer_parameter_i32(glow::RENDERBUFFER,x);require(p(glow::RENDERBUFFER_INTERNAL_FORMAT)==fmt as i32&&p(glow::RENDERBUFFER_SAMPLES)==2&&p(glow::RENDERBUFFER_WIDTH)==W&&p(glow::RENDERBUFFER_HEIGHT)==H,"oracle source actual format")?;
        }
        let positions=sample_pos()?;
        for _ in 0..2{
            let dst=gl.create_framebuffer()?;fb.push(dst);gl.bind_framebuffer(glow::FRAMEBUFFER,Some(dst));
            for (att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
                let rb=gl.create_renderbuffer()?;rbs.push(rb);gl.bind_renderbuffer(glow::RENDERBUFFER,Some(rb));gl.renderbuffer_storage_multisample(glow::RENDERBUFFER,2,fmt,W,H);gl.framebuffer_renderbuffer(glow::DRAW_FRAMEBUFFER,att,glow::RENDERBUFFER,Some(rb));
            }
            gl.draw_buffer(glow::COLOR_ATTACHMENT0);gl.read_buffer(glow::COLOR_ATTACHMENT0);
            require(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE&&sample_pos()?==positions,"oracle scratch sample topology")?;
        }
        let real=coverage466_enabled();let fs=mode==2&&fs462(gl);let extra=if fs{9}else{6};
        if mode==2{for _ in 0..(extra+if real{2}else{0}){queries.push(gl.create_query()?);}}
        let mut cpu466=0f64;
        let mut references:Vec<Data>=Vec::new();let mut usages:Vec<T>=Vec::new();let mut ledgers:Vec<Vec<Issue462>>=Vec::new();let mut write_ledgers:Vec<Vec<bool>>=Vec::new();
        for arm in 0..3{
            saved.restore(gl);gl.depth_func(depth_func);
            let dst=if arm==1{fb[1]}else{fb[0]};gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(dst));gl.bind_framebuffer(glow::READ_FRAMEBUFFER,saved.fbo);
            require(gl.get_parameter_i32(glow::READ_BUFFER)==glow::COLOR_ATTACHMENT0 as i32&&sample_pos()?==positions,"oracle seed routing")?;
            let srgb=gl.is_enabled(glow::FRAMEBUFFER_SRGB);gl.disable(glow::FRAMEBUFFER_SRGB);
            if arm==1&&!real{
                // Original pre-opaque color, separate exact stock FINAL depth.
                gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::COLOR_BUFFER_BIT,glow::NEAREST);
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(fb[0]));gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::DEPTH_BUFFER_BIT,glow::NEAREST);
            }else{gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT,glow::NEAREST);}
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(dst));if srgb{gl.enable(glow::FRAMEBUFFER_SRGB);}else{gl.disable(glow::FRAMEBUFFER_SRGB);}
            if arm==1&&real{
                // Real prepass arm: initial RGBA/D24 were copied from stock pre-opaque seed.
                let seed=if mode==1{Some(snap423(gl)?)}else{None};
                gl.color_mask_draw_buffer(0,false,false,false,false);
                start462(4,mode==1);COVERAGE_ARM466.with(|a|*a.borrow_mut()=CoverageArm466::default());
                let started=std::time::Instant::now();
                if mode==2{if fs{gl.begin_query(FS462,queries[7]);fs_active466=true;}gl.query_counter(queries[2],glow::TIMESTAMP);}
                let use_depth=draw();
                if mode==2{gl.query_counter(queries[extra],glow::TIMESTAMP);}
                cpu466=started.elapsed().as_secs_f64()*1000.;
                let dl=take462();let dstat=COVERAGE_ARM466.with(|a|std::mem::take(&mut *a.borrow_mut()));
                
                let exact_events=dstat.events.len()==dl.issues.len()&&dstat.events.iter().zip(dl.issues.iter()).zip(dl.writes.iter()).all(|((e,i),write)|e.0==i.0&&e.1==i.1&&e.2==i.2&&e.3==i.3&&Some(e.4)==i.4&&e.5==*write);
                if dl.reject||dl.issues!=ledgers[0]||dl.writes!=write_ledgers[0]||use_depth!=usages[0]||dstat.draws==0||dstat.draws+dstat.skipped!=dl.issues.len()||!exact_events{
                    let first=dl.issues.iter().zip(ledgers[0].iter()).position(|(a,b)|a!=b);
                    let first_write=dl.writes.iter().zip(write_ledgers[0].iter()).position(|(a,b)|a!=b);
                    eprintln!("COVERAGE466 REJECT ledger rejected={} actual={} stock={} usage_equal={} draws={} skipped={} fallback={} events={} exact_events={} first_issue={first:?} first_write={first_write:?}",dl.reject,dl.issues.len(),ledgers[0].len(),use_depth==usages[0],dstat.draws,dstat.skipped,dstat.fallback,dstat.events.len(),exact_events);
                    if let Some(i)=first{eprintln!("COVERAGE466 REJECT first_issue depth={:?} stock={:?}",dl.issues[i],ledgers[0][i]);}
                    if mode==2&&fs{gl.end_query(FS462);fs_active466=false;}
                    return Err("coverage466 depth issue/usage mismatch".into());
                }
                gl.color_mask_draw_buffer(0,true,true,true,true);
                eprintln!("COVERAGE466B accounted leg={leg} total={} draws={} skipped_read_only={} fallback_draws={} fallback_indices={} writes_exact=true",dl.issues.len(),dstat.draws,dstat.skipped,dstat.fallback,dstat.fallback_indices);
                if mode==1{for e in &dstat.events{if !e.5||e.6{eprintln!("COVERAGE466B route leg={leg} range={}..{} key={:?} count={} stock={:?} depth_write={} fallback={}",e.0,e.1,e.2,e.3,e.4,e.5,e.6);}}}
                if let Some(seed)=seed{
                    let depth=snap423(gl)?;
                    let original=&references[0];
                    if depth.depth!=original.depth{report_mismatch462(original,&depth,"466D");}
                    require(depth.positions==original.positions&&depth.depth==original.depth&&depth.rgba==seed.rgba,"coverage466 true final D24 or unchanged seed RGBA mismatch")?;
                    eprintln!("COVERAGE466 DEPTH PASS leg={leg} draws={} skipped_read_only={} indices={} uniforms={} copy_us={} d240=true seed_rgba0=true",dstat.draws,dstat.skipped,dstat.indices,dstat.uniforms,dstat.copy_us);
                }else{eprintln!("COVERAGE466 depth leg={leg} draws={} skipped_read_only={} indices={} uniforms={} copy_us={}",dstat.draws,dstat.skipped,dstat.indices,dstat.uniforms,dstat.copy_us);}
                
                if mode==2{gl.query_counter(queries[extra+1],glow::TIMESTAMP);}
            }
            if arm==1{gl.depth_func(glow::EQUAL);gl.depth_mask(false);}
            err(gl,"oracle same-sample seed")?;start462(arm as u8+1,mode==1);
            if mode==2&&!(arm==1&&real){if fs{gl.begin_query(FS462,queries[6+arm]);fs_active466=true;}gl.query_counter(queries[2*arm],glow::TIMESTAMP);}
            usages.push(draw());
            if mode==2{gl.query_counter(queries[2*arm+1],glow::TIMESTAMP);if fs{gl.end_query(FS462);fs_active466=false;}}
            let ledger=take462();require(!ledger.reject&&!ledger.issues.is_empty(),"oracle issue guard failed")?;write_ledgers.push(ledger.writes);ledgers.push(ledger.issues);
            if arm==1{require(gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::EQUAL as i32&&!gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0],"oracle read-only depth changed")?;}
            err(gl,"oracle arm draw")?;
            if mode==1{references.push(snap423(gl)?);}
        }
        require(usages[0]==usages[1]&&usages[0]==usages[2]&&ledgers[0]==ledgers[1]&&ledgers[0]==ledgers[2]&&(!real||write_ledgers[0]==write_ledgers[2]),"oracle A/B/C issue/usage ledger mismatch")?;
        let reference=if mode==1{
                        let ab=same462(&references[0],&references[1]);let ac=same462(&references[0],&references[2]);if !ab{report_mismatch462(&references[0],&references[1],"AB");}if !ac{report_mismatch462(&references[0],&references[2],"AC");}
            require(ab&&ac,"oracle exact RGBA8/D24 quality mismatch")?;
            Some(Snap423(references.swap_remove(0)))
        }else{None};
        let seq=ISSUED462.fetch_add(1,Ord462::Relaxed)+1;
        Ok(Shot462{usage:usages.swap_remove(0),reference,queries:std::mem::take(&mut queries),fs,seq,leg,issues:ledgers[0].len(),indices:ledgers[0].iter().map(|x|(x.1-x.0) as u64*x.3 as u64).sum(),cpu466})
    })();
    if fs_active466{gl.end_query(FS462);}let _=take462();saved.restore(gl);gl.depth_func(depth_func);for f in fb{gl.delete_framebuffer(f);}for b in rbs{gl.delete_renderbuffer(b);}
    if let Err(e)=err(gl,"oracle state restored"){for q in queries{gl.delete_query(q);}if let Ok(s)=result{for q in s.queries{gl.delete_query(q);}}fail462(&e);return Err(e);}
    if let Err(e)=&result{for q in queries{gl.delete_query(q);}fail462(e);}result
}
pub(super) unsafe fn finish462<T:PartialEq>(gl:&glow::Context,s:Shot462<T>,actual:&T){
    if &s.usage!=actual{for q in s.queries{gl.delete_query(q);}fail462("displayed stock usage differs");return;}
    if let Some(ref_a)=s.reference{
        match compare423(gl,ref_a,s.leg,s.issues as u64,s.indices){Ok(())=>{eprintln!("ORACLE462 QUALITY PASS leg={} seq={} issues={} indices={} rgba0=true d240=true abc_exact=true displayed_stock_exact=true scratch_only=true",s.leg,s.seq,s.issues,s.indices);if coverage466_enabled(){eprintln!("COVERAGE466 QUALITY PASS leg={} seq={} actual_prepass=true rgba0=true d240=true displayed_stock_exact=true",s.leg,s.seq);if super::coverage467::enabled(){eprintln!("COVERAGE467 QUALITY PASS leg={} seq={} cpu_uniform_shadow=true actual_prepass=true rgba0=true d240=true displayed_stock_exact=true",s.leg,s.seq);}}},Err(e)=>fail462(&e)}
    }else{PENDING462.with(|p|p.borrow_mut().push(Pending462{queries:s.queries,fs:s.fs,seq:s.seq,leg:s.leg,issues:s.issues,created:std::time::Instant::now(),cpu466:s.cpu466}));}
}
pub(super) unsafe fn poll462(gl:&glow::Context){
    if oracle462_mode()!=2{return;}
    PENDING462.with(|p|{let mut p=p.borrow_mut();let mut i=0;
        while i<p.len(){
            if p[i].created.elapsed()>std::time::Duration::from_secs(5){let t=p.remove(i);for q in t.queries{gl.delete_query(q);}fail462("stale timing query");continue;}
            if !p[i].queries.iter().all(|q|gl.get_query_parameter_u32(*q,glow::QUERY_RESULT_AVAILABLE)!=0){i+=1;continue;}
            let t=p.remove(i);let mut ns=[0u64;11];for (q,v) in t.queries.into_iter().zip(ns.iter_mut()){gl.get_query_parameter_u64_with_offset(q,glow::QUERY_RESULT,v as *mut u64 as usize);gl.delete_query(q);}
            if gl.get_error()!=glow::NO_ERROR||!ns[..6].windows(2).all(|x|x[0]<=x[1]){fail462("invalid oracle timestamps");continue;}
            let a=(ns[1]-ns[0]) as f64*1e-6;let b=(ns[3]-ns[2]) as f64*1e-6;let c=(ns[5]-ns[4]) as f64*1e-6;
            if [a,b,c].into_iter().any(|x|x<=0.||x>=500.)||t.fs&&ns[6..9].iter().any(|x|*x==0){fail462("invalid oracle duration/counter");continue;}
            if coverage466_enabled(){
                let extra=if t.fs{9}else{6};
                if !(ns[2]<=ns[extra]&&ns[extra]<=ns[extra+1]&&ns[extra+1]<=ns[3]){fail462("coverage466 invalid split");continue;}
                let depth=(ns[extra]-ns[2]) as f64*1e-6;let color=(ns[3]-ns[extra+1]) as f64*1e-6;
                eprintln!("COVERAGE466 timing leg={} seq={} warmup={} stock_a_ms={a:.6} real_b_total_ms={b:.6} depth_ms={depth:.6} color_ms={color:.6} stock_c_ms={c:.6} delta_ms={:.6} aa_drift_ms={:.6} fs_supported={} fs_a={} fs_b_total={} fs_c={} depth_cpu_ms={:.6} issues={} same_frame=true prepass_cost_included=true diagnostic_only=true",t.leg,t.seq,t.seq==1,(a+c)*0.5-b,(a-c).abs(),t.fs,if t.fs{ns[6]}else{0},if t.fs{ns[7]}else{0},if t.fs{ns[8]}else{0},t.cpu466,t.issues);
            }else{eprintln!("ORACLE462 timing leg={} seq={} warmup={} stock_a_ms={a:.6} ideal_b_ms={b:.6} stock_c_ms={c:.6} delta_ms={:.6} aa_drift_ms={:.6} fs_supported={} fs_a={} fs_b={} fs_c={} issues={} same_frame=true no_prepass_cost=true diagnostic_only=true",t.leg,t.seq,t.seq==1,(a+c)*0.5-b,(a-c).abs(),t.fs,ns[6],ns[7],ns[8],t.issues);}
        }
    });
}
// Appended inside uniform_depth367_sample.rs; shares native exact helpers.
pub(super) fn main469_mode()->u8{
    let ordinary=super::ordinary478_guard::mode();if ordinary!=0{return ordinary;}static X:std::sync::OnceLock<u8>=std::sync::OnceLock::new();*X.get_or_init(||match std::env::var("OPENANI_PERF_ORACLE469_MAIN").as_deref(){Ok("proof")=>1,Ok("off")=>2,Ok("on")=>3,_=>0})
}
pub(super) fn main469_present_color()->bool{MAIN_COLOR469.load(Ordering::Relaxed)}
static MAIN_COLOR469:AtomicBool=AtomicBool::new(false);
static MAIN_FAIL469:AtomicBool=AtomicBool::new(false);
static MAIN_FRAMES469:AtomicUsize=AtomicUsize::new(0);static MAIN_FORMAT469:AtomicUsize=AtomicUsize::new(0);
static MAIN_PROOFS469:AtomicUsize=AtomicUsize::new(0);
static MAIN_PROOFS478:[AtomicUsize;3]=[const{AtomicUsize::new(0)};3];
pub(super) fn scripted484_count(leg:usize)->usize{MAIN_PROOFS478.get(leg).map_or(0,|x|x.load(Ord462::Relaxed))}
pub(super) fn scripted484_failed()->bool{MAIN_FAIL469.load(Ordering::Relaxed)}
thread_local!{static TIMING486_RESULT:std::cell::Cell<(u8,u32,u32)>=const{std::cell::Cell::new((0,0,0))};}
pub(super) fn timing486_reset(){TIMING486_RESULT.with(|x|x.set((0,0,0)));}
pub(super) fn timing486_result()->(u8,u32,u32){TIMING486_RESULT.with(|x|x.get())}
// CPU diagnostic for explicitly validated 486 timing callbacks only. These
// wall-time spans do not add GL state reads, waits, queries, or per-frame logs.
struct Cpu488{token:[u64;3],last:std::time::Instant,row:[f64;12]}
struct CpuRows488{leg:u64,mode:u64,rows:Vec<[f64;12]>}
thread_local!{static CPU_ROWS488:RefCell<Option<CpuRows488>>=RefCell::new(None);}
fn cpu488_begin(ordinary:bool)->Option<Cpu488>{
    if !ordinary||super::ordinary478_guard::timing_mode()==0{return None;}
    let token=super::super::dynamic418::timing488_request()?;
    Some(Cpu488{token,last:std::time::Instant::now(),row:[0.;12]})
}
fn cpu488_mark(t:&mut Option<Cpu488>,i:usize){
    if let Some(t)=t{let now=std::time::Instant::now();t.row[i]=now.duration_since(t.last).as_secs_f64()*1000.;t.last=now;}
}
fn cpu488_finish(t:Option<Cpu488>){
    let Some(t)=t else{return;};let [leg,seq,mode]=t.token;
    CPU_ROWS488.with(|rows|{
        let mut rows=rows.borrow_mut();
        if seq==0{*rows=Some(CpuRows488{leg,mode,rows:Vec::with_capacity(320)});}
        let Some(batch)=rows.as_mut()else{eprintln!("MAIN488 CPU REJECT missing first token");return;};
        if batch.leg!=leg||batch.mode!=mode||batch.rows.len()!=seq as usize||seq>=320{eprintln!("MAIN488 CPU REJECT sequence");*rows=None;return;}
        batch.rows.push(t.row);
        if seq==319{
            let batch=rows.take().unwrap();
            let percentile=|i:usize,p:f64|{let mut v:Vec<f64>=batch.rows.iter().map(|r|if i==12{r.iter().sum()}else{r[i]}).collect();v.sort_by(f64::total_cmp);v[((v.len()-1) as f64*p).round() as usize]};
            let p50:[f64;13]=std::array::from_fn(|i|percentile(i,0.5));let p90:[f64;13]=std::array::from_fn(|i|percentile(i,0.9));let p99:[f64;13]=std::array::from_fn(|i|percentile(i,0.99));
            eprintln!("MAIN488 CPU leg={leg} mode={mode} samples=320 labels=[entry,save,preflight,lookup,blit_or_prefix,depth_start,depth_or_stock_draw,depth_validate,color_start,color_draw,color_validate,finalize,total] p50={p50:?} p90={p90:?} p99={p99:?}");
        }
    });
}
thread_local!{static PROOF_EYES478:RefCell<[Vec<[f32;3]>;3]>=RefCell::new(std::array::from_fn(|_|Vec::new()));static PROOF_SCOPE478:RefCell<[Option<String>;3]>=RefCell::new(std::array::from_fn(|_|None));}
struct Backup469{context:usize,fb:glow::Framebuffer,rb:Vec<glow::Renderbuffer>,positions:[u32;4],backup_positions:[u32;4]}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
struct Lane469b{src:[u32;4],backup:[u32;4],map:[usize;2]}
thread_local!{
    static BACKUP469:RefCell<Option<Backup469>>=const{RefCell::new(None)};
    static LANE469B:RefCell<Option<Lane469b>>=const{RefCell::new(None)};
}
unsafe fn source469(gl:&glow::Context,s:&Save)->Result<[u32;4],String>{
    require(s.read==s.fbo&&s.viewport==[0,0,W,H]&&gl.get_parameter_i32(glow::SAMPLE_BUFFERS)==1&&gl.get_parameter_i32(glow::SAMPLES)==2&&gl.is_enabled(glow::MULTISAMPLE),"469 actual native viewport/sample topology")?;
    require(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE&&gl.check_framebuffer_status(glow::READ_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE,"469 actual native framebuffer incomplete")?;
    if s.fbo.is_none(){
        let draw=gl.get_parameter_i32(glow::DRAW_BUFFER0) as u32;let read=gl.get_parameter_i32(glow::READ_BUFFER) as u32;
        require(matches!(draw,glow::BACK|glow::BACK_LEFT)&&matches!(read,glow::BACK|glow::BACK_LEFT),"469 actual default backbuffer route")?;
        let q=|a,p|gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER,a,p);
        require(q(glow::BACK_LEFT,glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE)==glow::FRAMEBUFFER_DEFAULT as i32&&q(glow::DEPTH,glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE)==glow::FRAMEBUFFER_DEFAULT as i32,"469 actual default attachments")?;
        let sizes=[glow::FRAMEBUFFER_ATTACHMENT_RED_SIZE,glow::FRAMEBUFFER_ATTACHMENT_GREEN_SIZE,glow::FRAMEBUFFER_ATTACHMENT_BLUE_SIZE,glow::FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE].map(|p|q(glow::BACK_LEFT,p));
        let encoding=q(glow::BACK_LEFT,glow::FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING);
        let depth=q(glow::DEPTH,glow::FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE);
        let stencil=q(glow::STENCIL,glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE);
        let normal=q(glow::BACK_LEFT,glow::FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE);
        if MAIN_FORMAT469.fetch_add(1,Ord462::Relaxed)==0{eprintln!("MAIN469 native_format default=true color={sizes:?} encoding={encoding} component={normal} depth={depth} stencil_object={stencil} draw={draw} read={read} srgb_enabled={}",gl.is_enabled(glow::FRAMEBUFFER_SRGB));}
        require(sizes==[8;4]&&encoding==glow::LINEAR as i32&&normal==glow::UNSIGNED_NORMALIZED as i32&&depth==24&&stencil==glow::NONE as i32,"469 default format not linear RGBA8/D24 without stencil")?;
    }else{
        require(gl.get_parameter_i32(glow::DRAW_BUFFER0)==glow::COLOR_ATTACHMENT0 as i32&&gl.get_parameter_i32(glow::READ_BUFFER)==glow::COLOR_ATTACHMENT0 as i32,"469 actual FBO color route")?;
        for(att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
            let q=|p|gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER,att,p);
            require(q(glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE)==glow::RENDERBUFFER as i32,"469 actual attachment not native renderbuffer")?;
            let id=NonZeroU32::new(q(glow::FRAMEBUFFER_ATTACHMENT_OBJECT_NAME) as u32).ok_or("469 attachment id")?;
            gl.bind_renderbuffer(glow::RENDERBUFFER,Some(glow::NativeRenderbuffer(id)));
            let p=|x|gl.get_renderbuffer_parameter_i32(glow::RENDERBUFFER,x);
            require(p(glow::RENDERBUFFER_INTERNAL_FORMAT)==fmt as i32&&p(glow::RENDERBUFFER_WIDTH)==W&&p(glow::RENDERBUFFER_HEIGHT)==H&&p(glow::RENDERBUFFER_SAMPLES)==2,"469 actual FBO format not RGBA8/D24")?;
        }
        if MAIN_FORMAT469.fetch_add(1,Ord462::Relaxed)==0{eprintln!("MAIN469 native_format default=false color=[8, 8, 8, 8] linear=true depth=24 actual_fbo={:?} srgb_enabled={}",s.fbo,gl.is_enabled(glow::FRAMEBUFFER_SRGB));}
    }
    err(gl,"469 source format")?;sample_pos()
}
unsafe fn backup_new469(gl:&glow::Context,pos:[u32;4])->Result<Backup469,String>{
    let fb=gl.create_framebuffer()?;let mut rb=Vec::new();
    let result=(||->Result<[u32;4],String>{
        gl.bind_framebuffer(glow::FRAMEBUFFER,Some(fb));
        for(att,fmt) in [(glow::COLOR_ATTACHMENT0,glow::RGBA8),(glow::DEPTH_ATTACHMENT,glow::DEPTH_COMPONENT24)]{
            let b=gl.create_renderbuffer()?;rb.push(b);gl.bind_renderbuffer(glow::RENDERBUFFER,Some(b));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER,2,fmt,W,H);gl.framebuffer_renderbuffer(glow::FRAMEBUFFER,att,glow::RENDERBUFFER,Some(b));
        }
        gl.draw_buffer(glow::COLOR_ATTACHMENT0);gl.read_buffer(glow::COLOR_ATTACHMENT0);
        let status=gl.check_framebuffer_status(glow::FRAMEBUFFER);
        let actual=sample_pos()?;let samples=gl.get_parameter_i32(glow::SAMPLES);let buffers=gl.get_parameter_i32(glow::SAMPLE_BUFFERS);
        eprintln!("MAIN469B backup_format status={status} samples={samples} sample_buffers={buffers} native_positions={pos:?} backup_positions={actual:?} ordered_equal={} set_equal={}",actual==pos,actual==pos||actual==[pos[2],pos[3],pos[0],pos[1]]);
        require(status==glow::FRAMEBUFFER_COMPLETE&&samples==2&&buffers==1,"469 backup incomplete or sample count mismatch")?;
        err(gl,"469 backup allocation")?;Ok(actual)
    })();
    let backup_positions=match result{Ok(a)=>a,Err(e)=>{gl.delete_framebuffer(fb);for b in rb{gl.delete_renderbuffer(b);}return Err(e);}};
    Ok(Backup469{context:wglGetCurrentContext() as usize,fb,rb,positions:pos,backup_positions})
}
unsafe fn backup469(gl:&glow::Context,s:&Save,pos:[u32;4])->Result<glow::Framebuffer,String>{
    let context=wglGetCurrentContext() as usize;require(context!=0,"469 no native context")?;
    let ans=BACKUP469.with(|b|->Result<glow::Framebuffer,String>{
        let mut b=b.borrow_mut();if let Some(old)=b.as_ref(){if old.context==context&&old.positions==pos{return Ok(old.fb);}}
        if let Some(old)=b.take(){if old.context==context{gl.delete_framebuffer(old.fb);for x in old.rb{gl.delete_renderbuffer(x);}}}
        let v=backup_new469(gl,pos)?;let fb=v.fb;*b=Some(v);Ok(fb)
    });s.restore(gl);ans
}
pub(super) unsafe fn main469_prepare(gl:&glow::Context){
    let mode=main469_mode();if (!matches!(mode,1|3)&&super::ordinary478_guard::timing_mode()!=1)||MAIN_FAIL469.load(Ordering::Relaxed)||BACKUP469.with(|b|b.borrow().is_some()){return;}
    let saved=Save::capture(gl);let original_depth=gl.get_parameter_i32(glow::DEPTH_FUNC) as u32;
    if super::ordinary478_guard::slot_valid(){
        if saved.fbo.is_some()||saved.read.is_some()||saved.viewport!=[0,0,W,H]||!super::ordinary478_foreground(){return;}
        static DRIVER478:std::sync::OnceLock<()>=std::sync::OnceLock::new();
        DRIVER478.get_or_init(||eprintln!("MAIN478 native_driver renderer={:?} driver={:?} glsl={:?}",gl.get_parameter_string(glow::RENDERER),gl.get_parameter_string(glow::VERSION),gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION)));
    }
    let result=(||->Result<(),String>{
        let pos=source469(gl,&saved)?;let backup=backup469(gl,&saved,pos)?;
        let backup_pos=BACKUP469.with(|b|b.borrow().as_ref().map(|x|x.backup_positions)).ok_or("469b missing backup positions")?;
        let lane=if mode==1{calibrate469b(gl,&saved,pos,backup)?}else{
            let raw=if super::ordinary478_guard::slot_valid(){super::ordinary478_guard::lane_pin().ok_or("478 missing pinned quality lane map")?.to_owned()}else{std::env::var("OPENANI_PERF_MAIN469B_LANE").map_err(|_|"469b missing pinned quality lane map")?};
            let lane=parse_lane469b(&raw).ok_or("469b malformed lane pin")?;
            require(lane.src==pos&&lane.backup==backup_pos,"469b actual native/backup topology differs from quality lane proof")?;
            eprintln!("MAIN469B LANE PIN source={:?} backup={:?} map={:?} actual_match=true",lane.src,lane.backup,lane.map);
            lane
        };
        require(lane.src==pos&&lane.backup==backup_pos,"469b calibrated backup position mismatch")?;
        LANE469B.with(|l|*l.borrow_mut()=Some(lane));Ok(())
    })();gl.depth_func(original_depth);
    saved.restore(gl);
    match result{Ok(())=>eprintln!("MAIN469 BACKUP_READY pre_motion=true"),Err(e)=>{MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT backup prewarm {e}");}}
}
unsafe fn blit469(gl:&glow::Context,s:&Save,from:Option<glow::Framebuffer>,to:Option<glow::Framebuffer>)->Result<(),String>{
    // Source and target already legally matched 2× native formats/positions.
    gl.disable(glow::FRAMEBUFFER_SRGB);gl.disable(glow::SCISSOR_TEST);
    gl.bind_framebuffer(glow::READ_FRAMEBUFFER,from);gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,to);
    gl.blit_framebuffer(0,0,W,H,0,0,W,H,glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT,glow::NEAREST);
    let result=err(gl,"469 exact same-sample backup/restore blit");s.restore(gl);gl.depth_func(glow::LEQUAL);result
}
unsafe fn preflight469(gl:&glow::Context,s:&Save)->Result<[u32;4],String>{
    require(s.color==[true;4]&&s.depth&&gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::LEQUAL as i32&&gl.is_enabled(glow::DEPTH_TEST),"469 original depth/color state")?;
    // Ordinary egui native callback may keep a full-viewport scissor enabled
    // (unlike the forced scaled scratch target). Preserve this exact no-op clip
    // on every real draw; backup blits temporarily disable and restore it.
    let caps469c=[("BLEND",glow::BLEND),("STENCIL_TEST",glow::STENCIL_TEST),("SCISSOR_TEST",glow::SCISSOR_TEST),("COLOR_LOGIC_OP",glow::COLOR_LOGIC_OP),("SAMPLE_ALPHA_TO_COVERAGE",glow::SAMPLE_ALPHA_TO_COVERAGE),("SAMPLE_ALPHA_TO_ONE",glow::SAMPLE_ALPHA_TO_ONE),("SAMPLE_COVERAGE",glow::SAMPLE_COVERAGE),("SAMPLE_MASK",glow::SAMPLE_MASK),("RASTERIZER_DISCARD",glow::RASTERIZER_DISCARD),("POLYGON_OFFSET_FILL",glow::POLYGON_OFFSET_FILL),("DEPTH_CLAMP",glow::DEPTH_CLAMP)];
    let states469c=caps469c.map(|(name,cap)|(name,cap,gl.is_enabled(cap)));
    let mut scissor469c=[i32::MIN;4];gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor469c);
    let scissor_noop469c=scissor469c==[0,0,W,H]&&s.viewport==[0,0,W,H];
    static WITNESS469C:std::sync::OnceLock<()>=std::sync::OnceLock::new();
    WITNESS469C.get_or_init(||eprintln!("MAIN469C live_state caps={states469c:?} scissor={scissor469c:?} viewport={:?} full_native_clip={scissor_noop469c}",s.viewport));
    for (name,cap,on) in states469c{
        if on&&!(cap==glow::SCISSOR_TEST&&scissor_noop469c){
            return Err(format!("469 unsupported live state {name}=true cap=0x{cap:x} scissor={scissor469c:?} viewport={:?}",s.viewport));
        }
    }
    let mut range=[f32::NAN;2];gl.get_parameter_f32_slice(glow::DEPTH_RANGE,&mut range);require(range==[0.,1.],"469 nondefault depth range")?;
    let ver=gl.version();let shading=ver.major>=4||gl.supported_extensions().contains("GL_ARB_sample_shading");
    require(!shading||!gl.is_enabled(glow::SAMPLE_SHADING),"469 sample shading differs from accepted native cohort")?;
    let mut poly=[i32::MIN+0x101;2];gl.get_parameter_i32_slice(glow::POLYGON_MODE,&mut poly);
    let profile=gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK);
    require(poly[0]==glow::FILL as i32&&(poly[1]==glow::FILL as i32||(profile&glow::CONTEXT_CORE_PROFILE_BIT as i32!=0&&poly[1]==i32::MIN+0x101)),"469 nonfill polygon state")?;
    let clip=gl.get_parameter_i32(glow::MAX_CLIP_DISTANCES).max(0);
    require(!(0..clip).any(|i|gl.is_enabled(glow::CLIP_DISTANCE0+i as u32)),"469 active clip distance")?;
    source469(gl,s)
}
unsafe fn restore469(gl:&glow::Context,s:&Save,backup:glow::Framebuffer){
    MAIN_COLOR469.store(false,Ordering::Relaxed);let _=take462();
    // Failure before presenting: restore BOTH original color and depth.
    if let Err(e)=blit469(gl,s,Some(backup),s.fbo){panic!("MAIN469 rollback failed before present: {e}");}
    s.restore(gl);gl.depth_func(glow::LEQUAL);
}
pub(super) unsafe fn main469<T:PartialEq,F:FnMut()->T>(gl:&glow::Context,leg:usize,eye:[f32;3],eligible:bool,draw:F)->T{
    main469_inner(gl,leg,eye,None,None,eligible,||(0,0),draw)
}
pub(super) unsafe fn main478<T:PartialEq,F:FnMut()->T,P:FnMut()->(u32,u32)>(gl:&glow::Context,leg:usize,eye:[f32;3],vp:[f32;16],scope:Option<&str>,eligible:bool,before_stock:P,draw:F)->T{
    main469_inner(gl,leg,eye,Some(vp),scope,eligible,before_stock,draw)
}
unsafe fn main469_inner<T:PartialEq,F:FnMut()->T,P:FnMut()->(u32,u32)>(gl:&glow::Context,leg:usize,eye:[f32;3],ordinary_vp:Option<[f32;16]>,scope:Option<&str>,eligible:bool,mut before_stock:P,mut draw:F)->T{
    let ordinary=ordinary_vp.is_some();let mut cpu488=cpu488_begin(ordinary);
    let mode=main469_mode();if mode==0||leg>=3{before_stock();return draw();}
    let seq=MAIN_FRAMES469.fetch_add(1,Ord462::Relaxed)+1;
    if mode==2{
        if !ordinary&&seq==1{
            let saved=Save::capture(gl);let result=preflight469(gl,&saved);saved.restore(gl);
            let lane=std::env::var("OPENANI_PERF_MAIN469B_LANE").ok().and_then(|x|parse_lane469b(&x));
            if !eligible||result.as_ref().ok().copied()!=lane.map(|x|x.src)||lane.is_none(){eprintln!("MAIN469 REJECT leg={leg} OFF native witness eligible={eligible} result={result:?}");}
            else{eprintln!("MAIN469 OFF_NATIVE leg={leg} actual=true default={} sample_match=true source_certified=true",saved.fbo.is_none());}
        }
        if super::ordinary478_guard::timing_mode()==1&&ordinary{cpu488_mark(&mut cpu488,0);let prefix=before_stock();cpu488_mark(&mut cpu488,4);let result=draw();cpu488_mark(&mut cpu488,6);if eligible&&scope.is_some()&&scope==super::ordinary478_guard::region_scope_sha(leg)&&BACKUP469.with(|b|b.borrow().is_some())&&LANE469B.with(|l|l.borrow().is_some())&&super::ordinary478_foreground(){TIMING486_RESULT.with(|x|x.set((1,prefix.0,prefix.1)));cpu488_mark(&mut cpu488,11);cpu488_finish(cpu488);}return result;}
        if !ordinary||seq<=6||seq%120==0{eprintln!("MAIN469 OFF leg={leg} seq={seq} ordinary_stock=true cpu_recorder=true scratch=false");}
        before_stock();return draw();
    }
    if MAIN_FAIL469.load(Ordering::Relaxed){before_stock();return draw();}
    let count=if ordinary{MAIN_PROOFS478[leg].load(Ord462::Relaxed)}else{MAIN_PROOFS469.load(Ord462::Relaxed)};
    if mode==1&&(seq%40!=1||count>=6){before_stock();return draw();}
    if ordinary&&mode==1&&(!PROOF_EYES478.with(|v|v.borrow()[leg].iter().all(|p|p.iter().zip(eye).map(|(a,b)|(a-b)*(a-b)).sum::<f32>()>=0.0025))||!PROOF_SCOPE478.with(|v|v.borrow()[leg].as_deref().map_or(true,|x|scope==Some(x)))){before_stock();return draw();}
    if ordinary&&mode==3&&(super::ordinary478_guard::approved_regions()&(1u8<<leg)==0||scope.is_none()||scope!=super::ordinary478_guard::region_scope_sha(leg)){before_stock();return draw();}
    if !eligible||!coverage466_enabled()||!super::coverage467::enabled(){
        if !ordinary{MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT leg={leg} preflight route ineligible");}
        before_stock();return draw();
    }
    cpu488_mark(&mut cpu488,0);let s=Save::capture(gl);cpu488_mark(&mut cpu488,1);
    if ordinary&&(s.fbo.is_some()||s.read.is_some()||s.viewport!=[0,0,W,H]){before_stock();return draw();}
    let pos=match preflight469(gl,&s){Ok(p)=>p,Err(e)=>{s.restore(gl);if !ordinary{MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT leg={leg} {e}");}else if seq<=6||seq%120==0{eprintln!("MAIN478 transient stock leg={leg} preflight={e}");}before_stock();return draw();}};
    cpu488_mark(&mut cpu488,2);
    // Ordinary never allocates on a paid gameplay frame. It must have the
    // already-prepared context and exact native positions or fall back.
    let backup=if ordinary{
        let ctx=wglGetCurrentContext() as usize;
        match BACKUP469.with(|b|b.borrow().as_ref().map(|x|(x.context,x.positions,x.fb))){
            Some((old,oldpos,fb)) if old==ctx&&oldpos==pos=>fb,
            None=>{s.restore(gl);before_stock();return draw();},
            _=>{s.restore(gl);MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN478 REJECT context or native samples changed");before_stock();return draw();}
        }
    }else{match backup469(gl,&s,pos){Ok(b)=>b,Err(e)=>{s.restore(gl);MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT leg={leg} {e}");before_stock();return draw();}}};
    let backup_pos=BACKUP469.with(|b|b.borrow().as_ref().map(|x|x.backup_positions));
    if !LANE469B.with(|l|l.borrow().is_some_and(|lane|lane.src==pos&&Some(lane.backup)==backup_pos)){s.restore(gl);MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT leg={leg} 469b actual lane mapping missing or changed");before_stock();return draw();}
    cpu488_mark(&mut cpu488,3);let started=std::time::Instant::now();
    if let Err(e)=blit469(gl,&s,s.fbo,Some(backup)){MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT leg={leg} backup {e}");before_stock();return draw();}
    cpu488_mark(&mut cpu488,4);let proof=mode==1;
    let result=(||->Result<T,String>{
        let mut a_ref=None;let mut seed=None;let mut a_ledger=None;let mut a_usage=None;let mut a_prefix=(0u32,0u32);
        if proof{
            seed=Some(seed_snapshot469b(gl,&s,pos)?);
            a_prefix=before_stock();start462(1,true);let usage=draw();let ledger=take462();require(!ledger.reject&&!ledger.issues.is_empty(),"469 stock proof issue rejected")?;
            a_ref=Some(snapshot469(gl,&s,pos)?);a_ledger=Some(ledger);a_usage=Some(usage);
            restore469(gl,&s,backup);
            require(same462(seed.as_ref().unwrap(),&seed_snapshot469b(gl,&s,pos)?),"469 initial backup round-trip mismatch")?;
        }
        gl.color_mask_draw_buffer(0,false,false,false,false);gl.depth_func(glow::LEQUAL);gl.depth_mask(true);
        start472(gl,&s,4,proof)?;COVERAGE_ARM466.with(|a|*a.borrow_mut()=CoverageArm466::default());
        cpu488_mark(&mut cpu488,5);let depth_usage=draw();cpu488_mark(&mut cpu488,6);end472(gl,&s,4,proof)?;let dl=take462();let stat=COVERAGE_ARM466.with(|a|std::mem::take(&mut *a.borrow_mut()));
        let exact=stat.events.len()==dl.issues.len()&&stat.events.iter().zip(dl.issues.iter()).zip(dl.writes.iter()).all(|((e,i),w)|e.0==i.0&&e.1==i.1&&e.2==i.2&&e.3==i.3&&Some(e.4)==i.4&&e.5==*w);
        require(!dl.reject&&stat.draws>0&&stat.draws+stat.skipped==dl.issues.len()&&exact&&(!ordinary||stat.fallback==0),"469 real depth logical accounting mismatch")?;
        gl.color_mask_draw_buffer(0,true,true,true,true);
        if proof{
            let stock=a_ref.as_ref().unwrap();let d=snapshot469(gl,&s,pos)?;
            require(dl.issues==a_ledger.as_ref().unwrap().issues&&dl.writes==a_ledger.as_ref().unwrap().writes&&&depth_usage==a_usage.as_ref().unwrap()&&d.depth==stock.depth&&d.rgba==seed.as_ref().unwrap().rgba&&d.positions==stock.positions,"469 actual native D24/seed RGBA or stock ledger mismatch")?;
        }
        cpu488_mark(&mut cpu488,7);gl.depth_func(glow::EQUAL);gl.depth_mask(false);
        start472(gl,&s,2,proof)?;MAIN_COLOR469.store(!proof,Ordering::Relaxed);cpu488_mark(&mut cpu488,8);
        let color_usage=draw();cpu488_mark(&mut cpu488,9);MAIN_COLOR469.store(false,Ordering::Relaxed);end472(gl,&s,2,proof)?;let cl=take462();
        require(!cl.reject&&cl.issues==dl.issues&&color_usage==depth_usage,"469 actual color ledger mismatch")?;
        gl.depth_func(glow::LEQUAL);gl.depth_mask(true);gl.color_mask_draw_buffer(0,true,true,true,true);
        err(gl,"469 actual main final state")?;cpu488_mark(&mut cpu488,10);
        if proof{
            let b=snapshot469(gl,&s,pos)?;let a=a_ref.as_ref().unwrap();
            if !same462(a,&b){report_mismatch462(a,&b,"469-live-AB");return Err("469 live color mismatch".into());}
            restore469(gl,&s,backup);let c_prefix=before_stock();require(!ordinary||a_prefix==c_prefix,"478 stock A/C prefix count drift")?;start462(1,true);MAIN_COLOR469.store(true,Ordering::Relaxed);
            let usage=draw();MAIN_COLOR469.store(false,Ordering::Relaxed);let ledger=take462();
            let c=snapshot469(gl,&s,pos)?;
            require(!ledger.reject&&ledger.issues==a_ledger.as_ref().unwrap().issues&&ledger.writes==a_ledger.as_ref().unwrap().writes&&&usage==a_usage.as_ref().unwrap()&&same462(a,&c),"469 live stock C mismatch")?;
            if ordinary{require(scope.is_some()&&super::ordinary478_foreground(),"478 scope or foreground lost during live quality frame")?;PROOF_EYES478.with(|v|v.borrow_mut()[leg].push(eye));PROOF_SCOPE478.with(|v|{let mut v=v.borrow_mut();if v[leg].is_none(){v[leg]=scope.map(str::to_owned);}});}let n=if ordinary{MAIN_PROOFS478[leg].fetch_add(1,Ord462::Relaxed)+1}else{MAIN_PROOFS469.fetch_add(1,Ord462::Relaxed)+1};if ordinary{eprintln!("MAIN478 PREFIX leg={leg} seq={n} a_draws={} a_indices={} c_draws={} c_indices={} exact=true",a_prefix.0,a_prefix.1,c_prefix.0,c_prefix.1);}eprintln!("MAIN472 PROOF leg={leg} seq={n} expected_program_write_verified=true depth_issues={} color_issues={} batch_checks=true",dl.issues.len(),cl.issues.len());
            use sha2::{Digest,Sha256};
            eprintln!("MAIN469 PROOF PASS leg={leg} seq={n} issues={} depth_draws={} skipped={} fallback={} native_live=true rollback_seed_exact=true rgba0=true d240=true abc_exact=true displayed_stock_exact=true eye={eye:?} positions={:?} rgba_sha={:x}/{:x} d24_sha={:x}/{:x}",dl.issues.len(),stat.draws,stat.skipped,stat.fallback,c.positions,Sha256::digest(&c.rgba[0]),Sha256::digest(&c.rgba[1]),Sha256::digest(&c.depth[0]),Sha256::digest(&c.depth[1]));
            if let Some(vp)=ordinary_vp{eprintln!("MAIN478 PROOF leg={leg} seq={n} eye={eye:?} native_default=true foreground_owned=true settled_scope=true same_profile=true zero_fallback=true vp={vp:?} scope_sha256={}",scope.unwrap());if super::ordinary478_guard::scripted(){eprintln!("MAIN484 SCRIPT PROOF leg={leg} seq={n} eye={eye:?} collision_walk=true foreground_owned=true");}}
            Ok(usage)
        }else{
            if ordinary&&super::ordinary478_guard::timing_mode()==2{if super::ordinary478_foreground(){TIMING486_RESULT.with(|x|x.set((2,0,0)));}}else{eprintln!("MAIN472 FAST leg={leg} seq={seq} depth_issues={} color_issues={} batch_checks=true context_certified=true",dl.issues.len(),cl.issues.len());eprintln!("MAIN469 ON leg={leg} seq={seq} issues={} depth_draws={} skipped={} fallback={} copy_us={} cpu_total_ms={:.6} native_live=true rollback_backup_included=true scratch=false",dl.issues.len(),stat.draws,stat.skipped,stat.fallback,stat.copy_us,started.elapsed().as_secs_f64()*1000.);}
            Ok(color_usage)
        }
    })();
    match result{Ok(t)=>{cpu488_mark(&mut cpu488,11);cpu488_finish(cpu488);t},Err(e)=>{
        MAIN_FAIL469.store(true,Ordering::Relaxed);eprintln!("MAIN469 REJECT leg={leg} rollback=true {e}");restore469(gl,&s,backup);before_stock();draw()
    }}
}
pub(super) fn main469_programs_ok<I:Iterator<Item=glow::Program>>(gl:&glow::Context,programs:I)->bool{
    let ctx=unsafe{wglGetCurrentContext()} as usize;
    READY472.with(|f|*f.borrow_mut()=None);
    if ctx==0{return false;}
    let mut programs=programs.collect::<Vec<_>>();
    let Some(&base)=programs.first()else{return false;};
    programs.sort_unstable_by_key(|p|p.0.get());programs.dedup();
    let ok=COVERAGE466.with(|m|{let m=m.borrow();
        programs.iter().copied().all(|stock|program_ok462(stock)&&m.iter().find(|(x,c)|*x==ctx&&c.stock==stock).map_or(!super::ordinary478_guard::slot_valid(),|(_,c)|super::coverage467::ready(gl,stock,c.depth)))
    });
    if ok{READY472.with(|f|*f.borrow_mut()=Some(Fast472{ctx,base,programs}));}
    ok
}
unsafe fn data_from469b(gl:&glow::Context,s:&Save,fb:glow::Framebuffer,uniform_seed:bool)->Result<Data,String>{
    gl.bind_framebuffer(glow::FRAMEBUFFER,Some(fb));let local=Save::capture(gl);let mut temps=Temps::default();
    let data=capture(gl,&local,&mut temps,uniform_seed);
    local.restore(gl);temps.free(gl);s.restore(gl);err(gl,"469b raw sample extraction restored")?;data
}
unsafe fn raw_snapshot469b(gl:&glow::Context,s:&Save,pos:[u32;4],uniform_seed:bool)->Result<Data,String>{
    let b=backup_new469(gl,pos)?;s.restore(gl);
    let result=(||->Result<Data,String>{blit469(gl,s,s.fbo,Some(b.fb))?;data_from469b(gl,s,b.fb,uniform_seed)})();
    s.restore(gl);gl.delete_framebuffer(b.fb);for rb in b.rb{gl.delete_renderbuffer(rb);}
    result
}
unsafe fn snapshot469(gl:&glow::Context,s:&Save,pos:[u32;4])->Result<Data,String>{
    let mut d=raw_snapshot469b(gl,s,pos,false)?;
    let lane=LANE469B.with(|m|*m.borrow()).ok_or("469b missing validated native lane map")?;
    require(lane.src==pos&&lane.backup==d.positions,"469b sample positions changed after calibration")?;
    if lane.map==[1,0]{d.rgba.swap(0,1);d.depth.swap(0,1);}
    d.positions=pos;Ok(d)
}
unsafe fn seed_snapshot469b(gl:&glow::Context,s:&Save,pos:[u32;4])->Result<Data,String>{
    let mut d=raw_snapshot469b(gl,s,pos,true)?;
    let lane=LANE469B.with(|m|*m.borrow()).ok_or("469b missing validated native lane map")?;
    require(lane.src==pos&&lane.backup==d.positions,"469b seed positions changed after calibration")?;
    if lane.map==[1,0]{d.rgba.swap(0,1);d.depth.swap(0,1);}d.positions=pos;Ok(d)
}
unsafe fn lane_pattern469b(gl:&glow::Context,s:&Save,phase:i32)->Result<(),String>{
    let mask_ptr=wglGetProcAddress(b"glSampleMaski\0".as_ptr());
    require(mask_ptr as usize>3&&mask_ptr as usize!=usize::MAX,"469b sample mask API missing")?;
    let set_mask:unsafe extern "system" fn(u32,u32)=std::mem::transmute(mask_ptr);
    let original_mask=gl.get_parameter_indexed_i32(glow::SAMPLE_MASK_VALUE,0) as u32;
    let original_depth=gl.get_parameter_i32(glow::DEPTH_FUNC) as u32;
    let prog=gl.create_program()?;let mut shaders=Vec::new();let mut vao=None;
    let result=(||->Result<(),String>{
        for(kind,src) in [(glow::VERTEX_SHADER,"#version 330 core\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.-1.,0.,1.);}"),
        (glow::FRAGMENT_SHADER,"#version 330 core\nuniform int tag; out vec4 result; void main(){uint v=uint(gl_FragCoord.x)+1920u*uint(gl_FragCoord.y);uint t=uint(tag);result=vec4(float((v+17u+t*101u)&255u),float((v*3u+35u+t*57u)&255u),float((v*5u+91u+t*73u)&255u),float(197u+t*13u))/255.;gl_FragDepth=tag==0?0.125:(tag==1?0.875:(tag==2?0.25:0.75));}") ]{
            let sh=gl.create_shader(kind)?;shaders.push(sh);gl.shader_source(sh,src);gl.compile_shader(sh);
            if !gl.get_shader_compile_status(sh){return Err(gl.get_shader_info_log(sh));}gl.attach_shader(prog,sh);
        }
        gl.link_program(prog);if !gl.get_program_link_status(prog){return Err(gl.get_program_info_log(prog));}
        let tag=gl.get_uniform_location(prog,"tag").ok_or("469b pattern uniform")?;
        let v=gl.create_vertex_array()?;vao=Some(v);gl.bind_vertex_array(Some(v));gl.use_program(Some(prog));
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,s.fbo);gl.viewport(0,0,W,H);
        for &cap in CAPS{gl.disable(cap);}gl.enable(glow::MULTISAMPLE);gl.enable(glow::DEPTH_TEST);gl.enable(glow::SAMPLE_MASK);gl.disable(glow::BLEND);
        gl.color_mask_draw_buffer(0,true,true,true,true);gl.depth_mask(true);gl.depth_func(glow::ALWAYS);
        for lane in 0..2{set_mask(0,1<<lane);gl.uniform_1_i32(Some(&tag),phase*2+lane);gl.draw_arrays(glow::TRIANGLES,0,3);}
        err(gl,"469b full native lane sentinel draw")
    })();
    set_mask(0,original_mask);s.restore(gl);gl.depth_func(original_depth);
    if let Some(v)=vao{gl.delete_vertex_array(v);}for sh in shaders{gl.delete_shader(sh);}gl.delete_program(prog);result
}
fn verify_pattern469b(d:&Data,phase:usize,map:[usize;2])->bool{
    let n=(W*H) as usize;if d.rgba.iter().any(|x|x.len()!=n*4)||d.depth.iter().any(|x|x.len()!=n*4)||d.sample_difference_pixels!=n{return false;}
    for lane in 0..2{
        let tag=phase*2+lane;let dst=map[lane];let expected_d=[2097152u32,14680063,4194304,12582911][tag];
        for i in 0..n{
            let v=i as u32;let t=tag as u32;
            let expected=[(v+17+t*101) as u8,(v*3+35+t*57) as u8,(v*5+91+t*73) as u8,(197+t*13) as u8];
            if d.rgba[dst][i*4..i*4+4]!=expected{return false;}
            let bits=u32::from_le_bytes(d.depth[dst][i*4..i*4+4].try_into().unwrap());
            if (f32::from_bits(bits) as f64*16777215.).round() as u32!=expected_d{return false;}
        }
    }true
}
unsafe fn calibrate469b(gl:&glow::Context,s:&Save,pos:[u32;4],backup:glow::Framebuffer)->Result<Lane469b,String>{
    // Preserve original before any sentinel mutation. No unproven calibration
    // result is ever allowed to present: abort the owned private process on failure.
    let old_depth=gl.get_parameter_i32(glow::DEPTH_FUNC) as u32;
    blit469(gl,s,s.fbo,Some(backup))?;
    let original=data_from469b(gl,s,backup,true)?;
    let probe=backup_new469(gl,pos)?;s.restore(gl);
    let result=(||->Result<Lane469b,String>{
        lane_pattern469b(gl,s,0)?;
        blit469(gl,s,s.fbo,Some(probe.fb))?;
        let first=data_from469b(gl,s,probe.fb,false)?;
        let map=if verify_pattern469b(&first,0,[0,1]){[0,1]}else if verify_pattern469b(&first,0,[1,0]){[1,0]}else{return Err("469b forward copy not bijective exact per-lane RGBA/D24".into());};
        lane_pattern469b(gl,s,1)?;
        let second=raw_snapshot469b(gl,s,pos,false)?;
        require(verify_pattern469b(&second,1,map)&&!same462(&first,&second),"469b native second sentinel mismatch")?;
        blit469(gl,s,Some(probe.fb),s.fbo)?;
        let reverse=raw_snapshot469b(gl,s,pos,false)?;
        require(same462(&first,&reverse),"469b reverse copy or sample mapping mismatch")?;
        blit469(gl,s,Some(backup),s.fbo)?;
        let restored=raw_snapshot469b(gl,s,pos,true)?;
        require(same462(&original,&restored),"469b restored original native seed mismatch")?;
        let lane=Lane469b{src:pos,backup:first.positions,map};
        eprintln!("MAIN469B LANE PASS source={:?} backup={:?} map={:?} pixels={} rgba0=true d240=true forward=true reverse=true restored_original=true",lane.src,lane.backup,lane.map,W*H);
        Ok(lane)
    })();
    s.restore(gl);gl.depth_func(old_depth);gl.delete_framebuffer(probe.fb);for rb in probe.rb{gl.delete_renderbuffer(rb);}
    if let Err(e)=&result{let _=blit469(gl,s,Some(backup),s.fbo);panic!("MAIN469B calibration failed before private present: {e}");}
    result
}
fn parse_lane469b(raw:&str)->Option<Lane469b>{
    let fields=raw.split(';').collect::<Vec<_>>();if fields.len()!=3{return None;}
    let parse=|s:&str|->Option<[u32;4]>{let a=s.split(',').map(str::parse::<u32>).collect::<Result<Vec<_>,_>>().ok()?;a.try_into().ok()};
    let src=parse(fields[0])?;let backup=parse(fields[1])?;let m=fields[2];
    let map=match m{"0,1"=>[0,1],"1,0"=>[1,0],_=>return None};
    Some(Lane469b{src,backup,map})
}
pub(super) mod direct563 {
use super::*;
const SOURCE:[u32;4]=[1061158912,1048576000,1048576000,1061158912];
const BACKUP_POS:[u32;4]=[1061158912,1061158912,1048576000,1048576000];
struct Prepared{ctx:usize,seed:Backup469}
thread_local!{static PREP:RefCell<Option<Prepared>>=const{RefCell::new(None)};static DISABLED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub(crate) fn disable(){DISABLED.with(|x|x.set(true));}
pub(crate) fn disabled()->bool{DISABLED.with(|x|x.get())}
pub(crate) unsafe fn destroy(gl:&glow::Context){PREP.with(|x|if let Some(p)=x.borrow_mut().take(){if p.ctx==wglGetCurrentContext()as usize{gl.delete_framebuffer(p.seed.fb);for r in p.seed.rb{gl.delete_renderbuffer(r);}}});}
pub(crate) unsafe fn prepare(gl:&glow::Context)->bool{
 if disabled(){return false;}let current=wglGetCurrentContext()as usize;if PREP.with(|x|x.borrow().as_ref().is_some_and(|p|p.ctx==current)){return true;}let s=Save::capture(gl);
 let result=(||->Result<(),String>{
  require(s.fbo.is_none()&&s.read.is_none()&&gl.get_parameter_string(glow::VERSION)=="3.3.0 NVIDIA 621.47"&&gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION)=="3.30 NVIDIA via Cg compiler","563 native default driver/target pin")?;
  let ctx=wglGetCurrentContext()as usize;require(ctx!=0,"563 native context missing")?;
  require(preflight469(gl,&s)?==SOURCE,"563 actual native default sample positions changed")?;
  if PREP.with(|x|x.borrow().as_ref().is_some_and(|p|p.ctx==ctx)){return Ok(());}
  require(PREP.with(|x|x.borrow().is_none()),"563 prepared native context changed")?;
  let seed=backup_new469(gl,SOURCE)?;if seed.backup_positions!=BACKUP_POS{gl.delete_framebuffer(seed.fb);for r in seed.rb{gl.delete_renderbuffer(r);}return Err("563 actual prior native backup sample topology differs".into());}
  PREP.with(|x|*x.borrow_mut()=Some(Prepared{ctx,seed}));
  eprintln!("DIRECT563 BACKUP_WARM_READY actual_default=true prior_native_lane_map01=true no_shader_link=true ordinary_quality_pending=true");Ok(())
 })();s.restore(gl);gl.depth_func(glow::LEQUAL);
 if let Err(e)=result{disable();eprintln!("DIRECT563 BACKUP_WARM_REJECT {e} original559=true");false}else{true}
}
#[derive(Debug,PartialEq,Eq)]pub(crate) enum Outcome{Committed,OriginalFallback(&'static str)}
unsafe fn clean(gl:&glow::Context)->Result<(),String>{for _ in 0..16{let e=gl.get_error();if e==glow::NO_ERROR{return Ok(());}if e==0x0507||e==0x0505{return Err("563 actual context lost/OOM".into());}}Err("563 actual GL error queue unclear".into())}
/// mode: 0 original; 1 candidate actual target; 2 immutable no-write plan.
pub(crate) unsafe fn run<T>(gl:&glow::Context,mut execute:impl FnMut(u8)->Result<T,String>)->Result<(T,Outcome),String>{
 let initial=Save::capture(gl);let depth=gl.get_parameter_i32(glow::DEPTH_FUNC)as u32;
 let stock=|execute:&mut dyn FnMut(u8)->Result<T,String>,why:&'static str|->Result<(T,Outcome),String>{initial.restore(gl);gl.depth_func(depth);clean(gl)?;Ok((execute(0)?,Outcome::OriginalFallback(why)))};
 let ctx=wglGetCurrentContext()as usize;let seed=PREP.with(|x|x.borrow().as_ref().filter(|p|p.ctx==ctx).map(|p|p.seed.fb));
 if disabled()||initial.fbo.is_some()||initial.read.is_some()||seed.is_none(){return stock(&mut execute,"not_prepared");}
 let Some(seed)=seed else{return stock(&mut execute,"not_prepared");};
 if preflight469(gl,&initial).ok()!=Some(SOURCE){return stock(&mut execute,"native_preflight");}
 initial.restore(gl);gl.depth_func(depth);
 if let Err(e)=execute(2){let why=match e.as_str(){"563 unprofitable route"=>"unprofitable_route","563 broad empty plan"=>"broad_empty","563 broad low work"=>"broad_low_work","563 broad ownership reject"=>"broad_ownership_reject",_=>{disable();"plan_fault"}};return stock(&mut execute,why);}
 initial.restore(gl);gl.depth_func(depth);
 if preflight469(gl,&initial).ok()!=Some(SOURCE){disable();return stock(&mut execute,"post_plan_state");}
 if {let _trace=super::super::super::doortrace565::scope("doortrace565-game.tsv","backup_begin","backup_end",[0;8]);blit469(gl,&initial,initial.fbo,Some(seed))}.is_err(){disable();return stock(&mut execute,"seed_copy");}
 let v=execute(1);
 let boundary=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING)==initial.fbo&&gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING)==initial.read&&gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::LEQUAL as i32&&gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]&&gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)==[true;4]&&err(gl,"563 actual direct boundary").is_ok();
 if let Ok(v)=v{if boundary{return Ok((v,Outcome::Committed));}}
 disable();initial.restore(gl);gl.depth_func(depth);clean(gl)?;
 if let Err(e)={let _trace=super::super::super::doortrace565::scope("doortrace565-game.tsv","restore_begin","restore_end",[0;8]);blit469(gl,&initial,Some(seed),initial.fbo)}{return Err(format!("563 exact seed restore failed: {e}"));}
 initial.restore(gl);gl.depth_func(depth);stock(&mut execute,"candidate_fault_actual_restore")
}
}