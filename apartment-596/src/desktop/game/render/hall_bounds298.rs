use eframe::glow::{self,HasContext};
pub(super) fn requested()->bool {
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && matches!(std::env::var("OPENANI_QA_SHADOW_BOUNDS298").as_deref(),Ok("control"|"on"))
}
pub(super) fn enabled()->bool {
    requested() && std::env::var("OPENANI_QA_SHADOW_BOUNDS298").as_deref()==Ok("on")
}
pub(super) unsafe fn supported(gl:&glow::Context)->bool{
    requested() && !gl.version().is_embedded && gl.get_parameter_i32(glow::MAX_TEXTURE_IMAGE_UNITS)>=17
}
pub(super) fn inject(source:&str)->Option<String>{
    let uniform="uniform sampler2D occluders;";
    let start="float hallSunTile(vec3 point, vec3 receiverNormal){";
    let anchor="    float depth=.5+.5*ndc.z-.00038;";
    if [uniform,start,anchor].iter().any(|a|source.matches(*a).count()!=1){return None;}
    let branch=r#"
    if(hallBoundsReady298 && tileSize==768.){
        ivec2 a=clamp(center-ivec2(2),ivec2(0),ivec2(767))/8;
        ivec2 b=clamp(center+ivec2(2),ivec2(0),ivec2(767))/8;
        vec2 q0=texelFetch(hallBounds298,a,0).rg;
        vec2 q1=texelFetch(hallBounds298,ivec2(b.x,a.y),0).rg;
        vec2 q2=texelFetch(hallBounds298,ivec2(a.x,b.y),0).rg;
        vec2 q3=texelFetch(hallBounds298,b,0).rg;
        float lo=min(min(q0.x,q1.x),min(q2.x,q3.x));
        float hi=max(max(q0.y,q1.y),max(q2.y,q3.y));
        float r=2.5*(abs(slope.x)+abs(slope.y));
        if(depth+r+.000002<lo) return 0.;
        if(depth-r-.000002>hi) return 1.-smoothstep(.913,.99,limit);
    }
"#;
    Some(source.replacen(uniform,&format!("{uniform}\nuniform sampler2D hallBounds298;\nuniform bool hallBoundsReady298;"),1)
        .replacen(anchor,&format!("{anchor}{branch}"),1))
}
const VS:&str="#version 330 core\nvoid main(){vec2 p=vec2((gl_VertexID==1)?3.:-1.,(gl_VertexID==2)?3.:-1.);gl_Position=vec4(p,0.,1.);}";
const FS:&str=r#"#version 330 core
uniform sampler2D depthAtlas;
out vec2 bounds;
void main(){
    ivec2 base=8*ivec2(gl_FragCoord.xy)+ivec2(0,1280);
    float lo=1.,hi=0.;
    for(int y=0;y<8;y++)for(int x=0;x<8;x++){
        float d=texelFetch(depthAtlas,base+ivec2(x,y),0).r;
        lo=min(lo,d);hi=max(hi,d);
    }
    bounds=vec2(lo,hi);
}"#;
const CAPS:[u32;8]=[glow::SCISSOR_TEST,glow::DEPTH_TEST,glow::BLEND,glow::CULL_FACE,
    glow::RASTERIZER_DISCARD,glow::COLOR_LOGIC_OP,glow::DITHER,glow::FRAMEBUFFER_SRGB];
struct State {
    active:i32,tex:Option<glow::Texture>,sampler:Option<glow::Sampler>,
    draw:Option<glow::Framebuffer>,program:Option<glow::Program>,vao:Option<glow::VertexArray>,
    viewport:[i32;4],mask:[bool;4],caps:[bool;8],
}
impl State {
    unsafe fn save(gl:&glow::Context)->Self{
        let active=gl.get_parameter_i32(glow::ACTIVE_TEXTURE);
        gl.active_texture(glow::TEXTURE0);
        let mut viewport=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
        Self{active,tex:gl.get_parameter_texture(glow::TEXTURE_BINDING_2D),
            sampler:gl.get_parameter_sampler(glow::SAMPLER_BINDING),
            draw:gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING),
            program:gl.get_parameter_program(glow::CURRENT_PROGRAM),
            vao:gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING),
            viewport,mask:gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK),
            caps:CAPS.map(|cap|gl.is_enabled(cap))}
    }
    unsafe fn restore(self,gl:&glow::Context){
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,self.draw);
        gl.use_program(self.program);gl.bind_vertex_array(self.vao);
        gl.viewport(self.viewport[0],self.viewport[1],self.viewport[2],self.viewport[3]);
        gl.color_mask(self.mask[0],self.mask[1],self.mask[2],self.mask[3]);
        for (cap,on) in CAPS.into_iter().zip(self.caps){if on{gl.enable(cap)}else{gl.disable(cap)}}
        gl.active_texture(glow::TEXTURE0);gl.bind_sampler(0,self.sampler);
        gl.bind_texture(glow::TEXTURE_2D,self.tex);gl.active_texture(self.active as u32);
    }
}
pub(super) struct HallBounds {pub(super) texture:glow::Texture,fbo:glow::Framebuffer,program:glow::Program,vao:glow::VertexArray}
impl HallBounds {
    unsafe fn program(gl:&glow::Context)->Result<glow::Program,String>{
        let p=gl.create_program()?;
        for (kind,source) in [(glow::VERTEX_SHADER,VS),(glow::FRAGMENT_SHADER,FS)]{
            let s=match gl.create_shader(kind){Ok(s)=>s,Err(e)=>{gl.delete_program(p);return Err(e)}};
            gl.shader_source(s,source);gl.compile_shader(s);
            if !gl.get_shader_compile_status(s){
                let e=gl.get_shader_info_log(s);gl.delete_shader(s);gl.delete_program(p);return Err(e)
            }
            gl.attach_shader(p,s);gl.delete_shader(s);
        }
        gl.link_program(p);
        if gl.get_program_link_status(p){Ok(p)}else{let e=gl.get_program_info_log(p);gl.delete_program(p);Err(e)}
    }
    unsafe fn create(gl:&glow::Context)->Result<Self,String>{
        let p=Self::program(gl)?;
        let texture=match gl.create_texture(){Ok(x)=>x,Err(e)=>{gl.delete_program(p);return Err(e)}};
        let fbo=match gl.create_framebuffer(){Ok(x)=>x,Err(e)=>{gl.delete_texture(texture);gl.delete_program(p);return Err(e)}};
        let vao=match gl.create_vertex_array(){Ok(x)=>x,Err(e)=>{gl.delete_framebuffer(fbo);gl.delete_texture(texture);gl.delete_program(p);return Err(e)}};
        let out=Self{texture,fbo,program:p,vao};
        gl.bind_texture(glow::TEXTURE_2D,Some(texture));
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RG32F as i32,96,96,0,glow::RG,glow::FLOAT,glow::PixelUnpackData::Slice(None));
        for (key,value) in [(glow::TEXTURE_MIN_FILTER,glow::NEAREST),(glow::TEXTURE_MAG_FILTER,glow::NEAREST),
            (glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE),(glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE)]{
            gl.tex_parameter_i32(glow::TEXTURE_2D,key,value as i32);
        }
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(fbo));
        gl.framebuffer_texture_2d(glow::DRAW_FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::TEXTURE_2D,Some(texture),0);
        gl.draw_buffers(&[glow::COLOR_ATTACHMENT0]);
        if gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)!=glow::FRAMEBUFFER_COMPLETE{out.destroy(gl);return Err("RG32F FBO unavailable".into())}
        Ok(out)
    }
    pub(super) unsafe fn refresh(slot:&mut Option<Self>,gl:&glow::Context,atlas:glow::Texture)->Result<(),String>{
        let state=State::save(gl);
        let result=(||{
            if slot.is_none(){*slot=Some(Self::create(gl)?);}
            let b=slot.as_ref().unwrap();
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(b.fbo));gl.viewport(0,0,96,96);
            for cap in CAPS{gl.disable(cap);}
            gl.color_mask(true,true,true,true);gl.bind_vertex_array(Some(b.vao));gl.use_program(Some(b.program));
            gl.active_texture(glow::TEXTURE0);gl.bind_sampler(0,None);gl.bind_texture(glow::TEXTURE_2D,Some(atlas));
            gl.uniform_1_i32(gl.get_uniform_location(b.program,"depthAtlas").as_ref(),0);
            gl.draw_arrays(glow::TRIANGLES,0,3);
            if gl.get_error()!=glow::NO_ERROR{return Err("bounds generation GL error".into());}
            Ok(())
        })();
        state.restore(gl);
        result
    }
    pub(super) unsafe fn destroy(self,gl:&glow::Context){
        gl.delete_framebuffer(self.fbo);gl.delete_texture(self.texture);gl.delete_vertex_array(self.vao);gl.delete_program(self.program);
    }
}
