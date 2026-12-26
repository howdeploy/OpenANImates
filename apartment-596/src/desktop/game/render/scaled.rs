// Render only the 3D callback at a different resolution; egui stays native.
// Keep the default 100% path untouched. Multisample color/depth is resolved
// before a filtered fullscreen triangle is composited into the original viewport.
use super::Pipeline;
use eframe::glow::{self, HasContext};

// Per-link lookup, with a same-binary legacy control for native A/B benchmarks.
#[cfg(feature="room-dev")]
fn legacy_scaled_uniforms()->bool {
    static LEGACY:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *LEGACY.get_or_init(||std::env::var_os("OPENANI_QA_SCALED_LEGACY_UNIFORMS").is_some())
}
#[cfg(not(feature="room-dev"))]
fn legacy_scaled_uniforms()->bool {false}

fn exposure_qa_log()->bool {
    #[cfg(feature="room-dev")]
    {
        static ENABLED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        *ENABLED.get_or_init(||std::env::var_os("OPENANI_QA_EXPOSURE_LOG").is_some())
    }
    #[cfg(not(feature="room-dev"))]
    {false}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Key { width:i32, height:i32, samples:i32 }

#[derive(Default)]
struct Target {
    key: Option<Key>,
    draw: Option<glow::Framebuffer>,
    resolve: Option<glow::Framebuffer>,
    texture: Option<glow::Texture>,
    color: Option<glow::Renderbuffer>,
    depth: Option<glow::Renderbuffer>,
    program: Option<glow::Program>,
    vao: Option<glow::VertexArray>,
    uniforms: [Option<glow::UniformLocation>;3],
    samplers_set: bool,
    eye_bound: bool,
    focus:Option<glow::UniformLocation>,
}
impl Target {
    unsafe fn allocate(gl:&glow::Context,key:Key)->Result<Self,String> {
        let prev_draw=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let prev_read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let prev_rb=gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING);
        let mut t=Self::default();
        let result=(|| {
            let (w,h)=(key.width,key.height);
            t.key=Some(key);
            t.texture=Some(gl.create_texture()?);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D,t.texture);
            gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,w,h,0,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(None));
            for (p,v) in [(glow::TEXTURE_MIN_FILTER,glow::LINEAR),(glow::TEXTURE_MAG_FILTER,glow::LINEAR),
                          (glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE),(glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D,p,v as i32);
            }
            t.draw=Some(gl.create_framebuffer()?);
            gl.bind_framebuffer(glow::FRAMEBUFFER,t.draw);
            t.depth=Some(gl.create_renderbuffer()?);
            gl.bind_renderbuffer(glow::RENDERBUFFER,t.depth);
            if key.samples>0 {
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER,key.samples,glow::DEPTH_COMPONENT24,w,h);
            } else { gl.renderbuffer_storage(glow::RENDERBUFFER,glow::DEPTH_COMPONENT24,w,h); }
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER,glow::DEPTH_ATTACHMENT,glow::RENDERBUFFER,t.depth);
            if key.samples>0 {
                t.color=Some(gl.create_renderbuffer()?);
                gl.bind_renderbuffer(glow::RENDERBUFFER,t.color);
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER,key.samples,glow::RGBA8,w,h);
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::RENDERBUFFER,t.color);
            } else {
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::TEXTURE_2D,t.texture,0);
            }
            if gl.check_framebuffer_status(glow::FRAMEBUFFER)!=glow::FRAMEBUFFER_COMPLETE {return Err("incomplete scaled room target".into());}
            if key.samples>0 {
                t.resolve=Some(gl.create_framebuffer()?);
                gl.bind_framebuffer(glow::FRAMEBUFFER,t.resolve);
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::TEXTURE_2D,t.texture,0);
                if gl.check_framebuffer_status(glow::FRAMEBUFFER)!=glow::FRAMEBUFFER_COMPLETE {return Err("incomplete room resolve target".into());}
            }
            t.program=Some(Pipeline::program(gl,
                "out vec2 st; void main(){ vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2)); st=p; gl_Position=vec4(p*2.-1.,0.,1.); }",
                "in vec2 st; uniform sampler2D imageMap,eyeMap; uniform bool autoEye; uniform vec4 focus130; out vec4 result; void main(){
                result=texture(imageMap,st);
                if(focus130.z>0.){
                    vec2 res=vec2(textureSize(imageMap,0));
                    vec2 r=(st-focus130.xy)*res/res.y;
                    float edge=smoothstep(.24,.70,length(r))*focus130.z*(1.-focus130.w);
                    if(edge>.001){
                        vec2 d=vec2(2.1*edge/res.y)*vec2(res.y/res.x,1.);
                        vec4 b=texture(imageMap,st+d)+texture(imageMap,st-d)+texture(imageMap,st+d*vec2(1.,-1.))+texture(imageMap,st+d*vec2(-1.,1.));
                        b+=texture(imageMap,st+vec2(1.5*d.x,0.))+texture(imageMap,st-vec2(1.5*d.x,0.))+texture(imageMap,st+vec2(0.,1.5*d.y))+texture(imageMap,st-vec2(0.,1.5*d.y));
                        result=mix(result,b*.125,.82*edge);
                        result.rgb*=1.-.055*edge;
                    }
                }
                if(autoEye && result.a>0.001){float gain=texelFetch(eyeMap,ivec2(0),0).r; vec3 c=result.rgb/result.a; float peak=max(c.r,max(c.g,c.b)); result.rgb*=1.+(1.-focus130.w)*(gain-1.)*(1.-smoothstep(.58,.99,peak));} }")?);
            let program=t.program.expect("linked compositor");
            t.focus=gl.get_uniform_location(program,"focus130");
            t.uniforms=["imageMap","autoEye","eyeMap"].map(|name|gl.get_uniform_location(program,name));
            t.vao=Some(gl.create_vertex_array()?);
            Ok(())
        })();
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,prev_draw);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,prev_read);
        gl.bind_renderbuffer(glow::RENDERBUFFER,prev_rb);
        gl.bind_texture(glow::TEXTURE_2D,None);
        if let Err(e)=result { t.destroy(gl); return Err(e); }
        Ok(t)
    }

    unsafe fn destroy(self,gl:&glow::Context) {
        for f in [self.draw,self.resolve].into_iter().flatten(){gl.delete_framebuffer(f);}
        for b in [self.color,self.depth].into_iter().flatten(){gl.delete_renderbuffer(b);}
        if let Some(t)=self.texture{gl.delete_texture(t);}
        if let Some(p)=self.program{gl.delete_program(p);}
        if let Some(v)=self.vao{gl.delete_vertex_array(v);}
    }
}
pub(super) struct Restore {
    draw:Option<glow::Framebuffer>, read:Option<glow::Framebuffer>,
    viewport:[i32;4], scissor:[i32;4], scissor_enabled:bool,
    size:Key,
}
impl Restore {
    pub(super) fn local_viewport(&self)->[i32;4] {[0,0,self.size.width,self.size.height]}
}
const SCREEN_VERTEX:&str="out vec2 st; void main(){ vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2)); st=p; gl_Position=vec4(p*2.-1.,0.,1.); }";
const METER_FRAGMENT:&str=r#"
in vec2 st;
uniform sampler2D sceneMap,previousEye;
uniform float dt;
out vec4 result;
void main(){
    float sum=0.,weight=0.;
    // Meter the scene, not the UI. A log average reduces the effect of an
    // individual bright window. Smooth central weighting avoids hard borders.
    for(int y=0;y<7;y++){for(int x=0;x<7;x++){
        vec2 p=(vec2(float(x),float(y))+.5)/7.;
        vec4 c=texture(sceneMap,p);
        float w=c.a*(1.20-.65*length(p-.5));
        float l=max(.028,dot(c.rgb/max(c.a,.001),vec3(.2126,.7152,.0722)));
        sum+=w*log(l);weight+=w;
    }}
    float mean=exp(sum/max(weight,.001));
    float target=weight>.01?clamp(pow(.34/max(mean,.028),.40),.86,1.27):1.;
    float last=texelFetch(previousEye,ivec2(0),0).r;
    float rate=target<last?3.0:1.05;
    float gain=mix(last,target,1.-exp(-dt*rate));
    result=vec4(gain,mean,target,1.);
}
"#;

struct Exposure {
    tex:[Option<glow::Texture>;2], fb:[Option<glow::Framebuffer>;2],
    program:Option<glow::Program>, index:usize,
    uniforms:[Option<glow::UniformLocation>;3],
    samplers_set:bool,
    last:std::time::Instant, log_at:std::time::Instant,
}
impl Exposure {
    unsafe fn allocate(gl:&glow::Context)->Result<Self,String>{
        let draw=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let mut clear=[0.;4]; gl.get_parameter_f32_slice(glow::COLOR_CLEAR_VALUE,&mut clear);
        let now=std::time::Instant::now();
        let mut e=Self{tex:[None;2],fb:[None;2],program:None,index:0,uniforms:[None,None,None],samplers_set:false,last:now,log_at:now};
        let result=(||{
            let program=Pipeline::program(gl,SCREEN_VERTEX,METER_FRAGMENT)?;
            e.program=Some(program);
            e.uniforms=["sceneMap","previousEye","dt"].map(|name|gl.get_uniform_location(program,name));
            gl.active_texture(glow::TEXTURE0);
            for i in 0..2{
                e.tex[i]=Some(gl.create_texture()?);
                gl.bind_texture(glow::TEXTURE_2D,e.tex[i]);
                let start=[1.0f32,0.34,1.,1.].map(f32::to_ne_bytes).concat(); gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA32F as i32,1,1,0,glow::RGBA,glow::FLOAT,glow::PixelUnpackData::Slice(Some(&start)));
                gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MIN_FILTER,glow::NEAREST as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D,glow::TEXTURE_MAG_FILTER,glow::NEAREST as i32);
                e.fb[i]=Some(gl.create_framebuffer()?);
                gl.bind_framebuffer(glow::FRAMEBUFFER,e.fb[i]);
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::TEXTURE_2D,e.tex[i],0);
                if gl.check_framebuffer_status(glow::FRAMEBUFFER)!=glow::FRAMEBUFFER_COMPLETE{return Err("exposure meter FBO incomplete".into());}
                
            }
            Ok(())
        })();
        gl.clear_color(clear[0],clear[1],clear[2],clear[3]);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,draw);gl.bind_framebuffer(glow::READ_FRAMEBUFFER,read);
        gl.bind_texture(glow::TEXTURE_2D,None);
        if let Err(err)=result{e.destroy(gl);return Err(err);}
        Ok(e)
    }
    unsafe fn step(&mut self,gl:&glow::Context,scene:Option<glow::Texture>,vao:Option<glow::VertexArray>)->Option<glow::Texture>{
        let next=1-self.index;
        let dt=self.last.elapsed().as_secs_f32().min(0.10);self.last=std::time::Instant::now();
        let program=self.program?;
        gl.bind_framebuffer(glow::FRAMEBUFFER,self.fb[next]);
        gl.viewport(0,0,1,1);gl.disable(glow::SCISSOR_TEST);gl.disable(glow::DEPTH_TEST);gl.disable(glow::BLEND);gl.disable(glow::CULL_FACE);
        gl.color_mask(true,true,true,true);
        gl.use_program(Some(program));gl.bind_vertex_array(vao);
        gl.active_texture(glow::TEXTURE0);gl.bind_sampler(0,None);gl.bind_texture(glow::TEXTURE_2D,scene);
        gl.active_texture(glow::TEXTURE1);gl.bind_sampler(1,None);gl.bind_texture(glow::TEXTURE_2D,self.tex[self.index]);
        if legacy_scaled_uniforms() {
            gl.uniform_1_i32(gl.get_uniform_location(program,"sceneMap").as_ref(),0);
            gl.uniform_1_i32(gl.get_uniform_location(program,"previousEye").as_ref(),1);
            gl.uniform_1_f32(gl.get_uniform_location(program,"dt").as_ref(),dt);
        } else {
            if !self.samplers_set {
                gl.uniform_1_i32(self.uniforms[0].as_ref(),0);
                gl.uniform_1_i32(self.uniforms[1].as_ref(),1);
                self.samplers_set=true;
            }
            gl.uniform_1_f32(self.uniforms[2].as_ref(),dt);
        }
        gl.draw_arrays(glow::TRIANGLES,0,3);
        self.index=next;
        if exposure_qa_log() && self.log_at.elapsed().as_secs_f32()>0.25{
            let mut data=[0u8;16];
            gl.read_pixels(0,0,1,1,glow::RGBA,glow::FLOAT,glow::PixelPackData::Slice(Some(&mut data)));
            let vals=[0,4,8].map(|i|f32::from_ne_bytes(data[i..i+4].try_into().unwrap()));
            eprintln!("QA eye meter gain={:.4} mean={:.4} target={:.4}",vals[0],vals[1],vals[2]);
            self.log_at=std::time::Instant::now();
        }
        gl.active_texture(glow::TEXTURE1);gl.bind_texture(glow::TEXTURE_2D,None);gl.active_texture(glow::TEXTURE0);
        self.tex[next]
    }
    unsafe fn destroy(self,gl:&glow::Context){
        for f in self.fb.into_iter().flatten(){gl.delete_framebuffer(f);}
        for t in self.tex.into_iter().flatten(){gl.delete_texture(t);}
        if let Some(p)=self.program{gl.delete_program(p);}
    }
}
#[derive(Default)]
pub(super) struct Cache {
    target:Option<Target>,
    failed:Option<Key>,
    exposure:Option<Exposure>,
    exposure_failed:bool,
    // Graphics limits are immutable for this GL context; samples are read
    // each frame because the active backing framebuffer can change.
    max_target_size:Option<i32>,
}
impl Cache {
    pub(super) unsafe fn begin(&mut self,gl:&glow::Context,viewport:[i32;4],scale:u16, auto_eye:bool,cinema:bool,overview390:bool)->Option<Restore> {
        if !auto_eye {
            if let Some(e)=self.exposure.take(){e.destroy(gl);}
            self.exposure_failed=false;
        } else if self.exposure.is_none() && !self.exposure_failed {
            match Exposure::allocate(gl){Ok(e)=>self.exposure=Some(e),Err(err)=>{self.exposure_failed=true;eprintln!("Room eye adaptation fallback: {err}");}}
        }
        let small=super::super::super::small346() || overview390;
        if (!small && scale==100 && self.exposure.is_none() && !cinema) || viewport[2]<=0 || viewport[3]<=0 {
            if let Some(t)=self.target.take(){t.destroy(gl);}
            self.failed=None;
            return None;
        }
        let samples=gl.get_parameter_i32(glow::SAMPLES).max(0);
        let query_limit=||gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).min(gl.get_parameter_i32(glow::MAX_RENDERBUFFER_SIZE));
        let limit=if legacy_scaled_uniforms(){query_limit()}else{*self.max_target_size.get_or_insert_with(query_limit)};
        let nominal=f64::from(scale)/100.;
        let (w,h)=if small{(1920_f64,1080_f64)}else{(f64::from(viewport[2]),f64::from(viewport[3]))};
        // Cap allocation to roughly UHD, and use actual GPU limits. Do not
        // compromise the original renderer if a driver refuses the allocation.
        let factor=nominal.min(f64::from(limit)/w.max(h)).min((8_294_400./(w*h)).sqrt());
        let key=Key{width:(w*factor).round().max(1.) as i32,height:(h*factor).round().max(1.) as i32,samples};
        if self.failed==Some(key) {return None;}
        if self.target.as_ref().and_then(|t|t.key)!=Some(key) {
            if let Some(t)=self.target.take(){t.destroy(gl);}
            match Target::allocate(gl,key) {
                Ok(t)=>{self.target=Some(t);self.failed=None;
                    #[cfg(feature="room-dev")]
                    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() {eprintln!("QA render scale {scale}%: {}x{}, samples={samples}",key.width,key.height);}
                },
                Err(e)=>{self.failed=Some(key);eprintln!("Room render scale fallback: {e}");return None;}
            }
        }
        let target=self.target.as_ref()?;
        let mut scissor=[0;4];gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor);
        let state=Restore{draw:gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING),
            read:gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING),
            viewport,scissor,scissor_enabled:gl.is_enabled(glow::SCISSOR_TEST),size:key};
        gl.bind_framebuffer(glow::FRAMEBUFFER,target.draw);
        gl.viewport(0,0,key.width,key.height);
        gl.scissor(0,0,key.width,key.height);
        gl.disable(glow::SCISSOR_TEST);
        let mut clear=[0.;4];gl.get_parameter_f32_slice(glow::COLOR_CLEAR_VALUE,&mut clear);
        gl.color_mask(true,true,true,true);gl.depth_mask(true);
        gl.clear_color(0.,0.,0.,0.);gl.clear_depth_f32(1.);
        gl.clear(glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT);
        gl.clear_color(clear[0],clear[1],clear[2],clear[3]);
        Some(state)
    }
    pub(super) unsafe fn finish(&mut self,gl:&glow::Context,state:Restore,focus:[f32;4],overview390_capture:bool) {
        let Some(t)=self.target.as_mut() else {return};
        gl.disable(glow::SCISSOR_TEST);
        if state.size.samples>0 {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,t.draw);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,t.resolve);
            let (w,h)=(state.size.width,state.size.height);
            gl.blit_framebuffer(0,0,w,h,0,0,w,h,glow::COLOR_BUFFER_BIT,glow::NEAREST);
        }
        if super::super::super::small346() && super::REQUEST346.swap(false,std::sync::atomic::Ordering::Relaxed) {
            assert!(state.size.samples==2 && self.exposure.is_none() && focus[2]<=0.);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,t.resolve);
            let mut rgba=vec![0u8;1920*1080*4];
            gl.read_pixels(0,0,1920,1080,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelPackData::Slice(Some(&mut rgba)));
            let mut image=eframe::egui::ColorImage::from_rgba_premultiplied([1920,1080],&rgba);
            let (top,bottom)=image.pixels.split_at_mut(540*1920);
            for (a,b) in top.chunks_exact_mut(1920).zip(bottom.chunks_exact_mut(1920).rev()){a.swap_with_slice(b);}
            *super::IMAGE346.lock().unwrap()=Some(std::sync::Arc::new(image));
        }
        // Deliberately after the five-second timed window; never read back measured frames.
        if overview390_capture && super::overview390_cutaway(){
            if state.size.width!=1920 || state.size.height!=1080 || state.size.samples!=2 || focus[2]>0. || self.exposure.is_some(){super::overview390_fail("capture native contract");}
            else if let Ok(exe)=std::env::current_exe(){
                let path=exe.parent().unwrap().join("overview390.png");
                if path.exists(){super::overview390_fail("capture already exists");}else{
                    gl.bind_framebuffer(glow::READ_FRAMEBUFFER,t.resolve);
                    let mut rgba=vec![0u8;1920*1080*4];
                    gl.read_pixels(0,0,1920,1080,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelPackData::Slice(Some(&mut rgba)));
                    let (top,bottom)=rgba.split_at_mut(540*1920*4);for (a,b) in top.chunks_exact_mut(1920*4).zip(bottom.chunks_exact_mut(1920*4).rev()){a.swap_with_slice(b);}
                    if image::save_buffer(&path,&rgba,1920,1080,image::ColorType::Rgba8).is_ok(){eprintln!("OVERVIEW390 capture accepted width=1920 height=1080 after_timing=true");super::OVERVIEW390_STATE.store(2,std::sync::atomic::Ordering::SeqCst);}else{super::overview390_fail("capture write failed");}
                }
            }else{super::overview390_fail("capture executable path");}
        }
        let eye=self.exposure.as_mut().and_then(|e|e.step(gl,t.texture,t.vao));
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,state.draw);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,state.read);
        let [x,y,w,h]=state.viewport;gl.viewport(x,y,w,h);
        let [sx,sy,sw,sh]=state.scissor;gl.scissor(sx,sy,sw,sh);
        if state.scissor_enabled{gl.enable(glow::SCISSOR_TEST);}
        gl.disable(glow::DEPTH_TEST);gl.disable(glow::CULL_FACE);
        gl.enable(glow::BLEND);gl.blend_func(glow::ONE,glow::ONE_MINUS_SRC_ALPHA);
        gl.color_mask(true,true,true,true);
        gl.use_program(t.program);gl.bind_vertex_array(t.vao);
        gl.active_texture(glow::TEXTURE0);gl.bind_sampler(0,None);gl.bind_texture(glow::TEXTURE_2D,t.texture);
        if let Some(program)=t.program {
            gl.uniform_4_f32_slice(t.focus.as_ref(),&focus);
            let eye_enabled=eye.is_some();
            if legacy_scaled_uniforms() {
                gl.uniform_1_i32(gl.get_uniform_location(program,"imageMap").as_ref(),0);
                gl.uniform_1_i32(gl.get_uniform_location(program,"autoEye").as_ref(),i32::from(eye_enabled));
                gl.uniform_1_i32(gl.get_uniform_location(program,"eyeMap").as_ref(),1);
            } else {
                if !t.samplers_set {
                    gl.uniform_1_i32(t.uniforms[0].as_ref(),0);
                    gl.uniform_1_i32(t.uniforms[2].as_ref(),1);
                    // Uniforms reset on link; write autoEye explicitly even
                    // on the first disabled frame.
                    gl.uniform_1_i32(t.uniforms[1].as_ref(),i32::from(eye_enabled));
                    t.samplers_set=true;
                } else if t.eye_bound!=eye_enabled {
                    gl.uniform_1_i32(t.uniforms[1].as_ref(),i32::from(eye_enabled));
                }
                t.eye_bound=eye_enabled;
            }
            if eye.is_some(){gl.active_texture(glow::TEXTURE1);gl.bind_sampler(1,None);gl.bind_texture(glow::TEXTURE_2D,eye);gl.active_texture(glow::TEXTURE0);}
        }
        gl.draw_arrays(glow::TRIANGLES,0,3);
        if eye.is_some(){gl.active_texture(glow::TEXTURE1);gl.bind_texture(glow::TEXTURE_2D,None);gl.active_texture(glow::TEXTURE0);}
        gl.bind_texture(glow::TEXTURE_2D,None);gl.bind_vertex_array(None);gl.use_program(None);
    }
    pub(super) unsafe fn destroy(self,gl:&glow::Context){if let Some(t)=self.target{t.destroy(gl);}if let Some(e)=self.exposure{e.destroy(gl);}}
}