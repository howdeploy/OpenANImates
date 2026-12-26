//! Capped single planar bathroom reflection. Draws only the bath wing.
use super::{Frame, Mesh, UniformCache, glow, HasContext, Mat4, Vec3, interior, portal_visible, vec3};

const Z:f32=6.859;
const UNIT:u32=14;
const LARGE_PX:[i32;2]=[512,512];
const SMALL_PX:[i32;2]=[160,160];
const ATLAS_PX:[i32;2]=LARGE_PX; // Only the main vanity mirror remains.
const BATCH_INDICES:usize=768;
const MIN_HOLE:i32=1536;
pub(super) struct Batch{first:i32,end:i32,c:Vec3,h:Vec3,behind:bool}

fn mirror_depth332_on()->bool {
    static FLAG:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *FLAG.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_MIRROR_DEPTH332").as_deref()==Ok("1"))
}
fn cull_mode301()->u8{
    if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return 0;}
    match std::env::var("OPENANI_QA_MIRROR_CULL301").as_deref(){Ok("control")=>1,Ok("on")=>2,_=>0}
}
pub(super) fn batches(scene:&interior::Scene)->Vec<Vec<Batch>>{
    let cull301=cull_mode301()==2 && scene.exact_static280;
    if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        || (!cull301 && std::env::var_os("OPENANI_QA_BATH_CULL122").is_none()){return Vec::new();}
    let mut first=0;
    scene.sections.iter().map(|s|{
        let start=first;
        let span=&scene.indices[first..s.end as usize];first=s.end as usize;
        // BATH-only and static vertex assembly IDs. Moving door is
        // LIVING|BATH, ducks are TOYS; retain both on original path.
        if !s.bath_mirror || s.wing!=interior::BATH || span.len()<MIN_HOLE as usize ||
           !span.iter().all(|&i|matches!(scene.vertices[i as usize][12] as u16,0|91)){return Vec::new();}
        // Only verified bathroom-local static vertices; reject any potential
        // wardrobe motion coordinate or non-finite position. Old 122 opt-in untouched.
        if cull301 && !span.iter().all(|&i|{
            let v=scene.vertices[i as usize];
            v[0].is_finite() && v[1].is_finite() && v[2].is_finite() && v[0]>=3.8 && v[2]>=4.0
        }){return Vec::new();}
        span.chunks(BATCH_INDICES).enumerate().map(|(i,range)|{
            let mut lo=Vec3::splat(f32::INFINITY);let mut hi=-lo;let mut finite=true;
            for &idx in range{
                let v=scene.vertices[idx as usize];
                let p=vec3(v[0],v[1],v[2]);
                finite &= p.is_finite();lo=lo.min(p);hi=hi.max(p);
            }
            let first=(start+i*BATCH_INDICES) as i32;
            let (c,h)=if finite{((lo+hi)*0.5,(hi-lo)*0.5+Vec3::splat(0.002))}
                else{(Vec3::ZERO,Vec3::splat(f32::INFINITY))};
            Batch{first,end:first+range.len() as i32,c,h,behind:finite && lo.z>=Z+0.002}
        }).collect()
    }).collect()
}

// Trim empty edges and choose at most two substantial internal gaps.
// Original EBO order, shaders and blend/projection are unchanged.
fn visible_runs(chunks:&[Batch],vp:Mat4,first:i32,end:i32,mut draw:impl FnMut(i32,i32)){
    if chunks.is_empty(){draw(first,end);return;}
    let w=vp.row(3);
    let planes=[w+vp.row(0),w-vp.row(0),w+vp.row(1),w-vp.row(1),w+vp.row(2),w-vp.row(2)];
    let outside=|b:&Batch|b.behind || b.h.is_finite() && planes.iter().any(|p|{
        let n=p.truncate();n.dot(b.c)+p.w+n.abs().dot(b.h)< -0.002
    });
    let Some(a)=chunks.iter().position(|b|!outside(b)) else{return;};
    let z=chunks.iter().rposition(|b|!outside(b)).unwrap_or(a);
    let mut gaps=[(0,0);2];let mut run=None;
    for b in &chunks[a..=z]{
        if outside(b){run.get_or_insert(b.first);}
        else if let Some(s)=run.take(){
            let len=b.first-s;
            if len>=MIN_HOLE{
                if len>gaps[0].1-gaps[0].0{gaps[1]=gaps[0];gaps[0]=(s,b.first);}
                else if len>gaps[1].1-gaps[1].0{gaps[1]=(s,b.first);}
            }
        }
    }
    gaps.sort_unstable();
    let mut low=chunks[a].first;
    for (a,b) in gaps{if b>a{draw(low,a);low=b;}}
    draw(low,chunks[z].end);
}

#[derive(Clone,Copy)]
struct SnapshotBath2 {
    vp:Mat4,
    camera:Mat4,
    eye:Vec3,
    angle:f32,
    door:f32,
    size:[i32;2],
}
#[derive(Default)]
pub(super) struct Mirror {
    targets:Option<Target>,
    large:Option<SnapshotBath2>,
    small:Option<SnapshotBath2>,
    serial:u32,
    error:bool,
    #[cfg(feature="room-dev")]
    timer2:BathMirrorTimer2,
    #[cfg(feature="room-dev")]
    probe374:mirror_stats374::Probe,
    packet375_seen:[Option<glow::Program>;2], packet375_last:[i32;2],
    raster581_last:[i32;2],rect581_last:bool,
}
struct Target {
    texture:glow::Texture,
    depth:glow::Renderbuffer,
    fbo:glow::Framebuffer,
}
impl Target {
    unsafe fn destroy(self,gl:&glow::Context){
        gl.delete_texture(self.texture);gl.delete_renderbuffer(self.depth);gl.delete_framebuffer(self.fbo);
    }
    unsafe fn new(gl:&glow::Context,size:[i32;2])->Option<Self>{
        let [w,h]=size;
        let texture=gl.create_texture().ok()?;
        let Ok(depth)=gl.create_renderbuffer() else {gl.delete_texture(texture);return None;};
        let Ok(fbo)=gl.create_framebuffer() else {gl.delete_texture(texture);gl.delete_renderbuffer(depth);return None;};
        let target=Self{texture,depth,fbo};
        gl.bind_texture(glow::TEXTURE_2D,Some(texture));
        gl.tex_image_2d(glow::TEXTURE_2D,0,glow::RGBA8 as i32,w,h,0,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelUnpackData::Slice(None));
        for (p,v) in [(glow::TEXTURE_MIN_FILTER,glow::LINEAR),(glow::TEXTURE_MAG_FILTER,glow::LINEAR),
                      (glow::TEXTURE_WRAP_S,glow::CLAMP_TO_EDGE),(glow::TEXTURE_WRAP_T,glow::CLAMP_TO_EDGE)]{
            gl.tex_parameter_i32(glow::TEXTURE_2D,p,v as i32);
        }
        let old_rb=gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING);
        gl.bind_renderbuffer(glow::RENDERBUFFER,Some(depth));
        gl.renderbuffer_storage(glow::RENDERBUFFER,glow::DEPTH_COMPONENT24,w,h);
        gl.bind_renderbuffer(glow::RENDERBUFFER,old_rb);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(fbo));
        gl.framebuffer_renderbuffer(glow::DRAW_FRAMEBUFFER,glow::DEPTH_ATTACHMENT,glow::RENDERBUFFER,Some(depth));
        gl.framebuffer_texture_2d(glow::DRAW_FRAMEBUFFER,glow::COLOR_ATTACHMENT0,glow::TEXTURE_2D,Some(texture),0);
        if gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)!=glow::FRAMEBUFFER_COMPLETE{
            target.destroy(gl);return None;
        }
        Some(target)
    }
}
fn reflected(eye:Vec3)->Vec3 {vec3(eye.x,eye.y,2.*Z-eye.z)}
fn crop(vp:Mat4,viewport:[i32;4])->Option<(Mat4,[i32;2])>{
    let mut min=glam::Vec2::splat(f32::INFINITY);
    let mut max=glam::Vec2::splat(f32::NEG_INFINITY);
    for x in [4.552,5.210]{
        for y in [1.224,2.019]{
            let p=vp*vec3(x,y,Z).extend(1.);
            if p.w<=0.03 || !p.is_finite(){return None;}
            let q=p.truncate().truncate()/p.w;
            min=min.min(q);max=max.max(q);
        }
    }
    // Clip partially visible mirror to the current screen, with a two-pixel
    // margin to absorb bilinear sampling at the edge of the capture.
    let safe=glam::vec2(4./viewport[2].max(1) as f32,4./viewport[3].max(1) as f32);
    min=(min-safe).max(glam::Vec2::splat(-1.));max=(max+safe).min(glam::Vec2::splat(1.));
    let span=max-min;
    let pixels=span*glam::vec2(viewport[2] as f32,viewport[3] as f32)*0.5;
    if pixels.min_element()<18.{return None;}
    let bucket=|p:f32| ((p/128.).ceil() as i32 *128).clamp(128,512);
    let mid=(min+max)*0.5;
    let sx=2./span.x;let sy=2./span.y;
    let crop=Mat4::from_translation(vec3(-mid.x*sx,-mid.y*sy,0.))*Mat4::from_scale(vec3(sx,sy,1.));
    let reflection=Mat4::from_translation(vec3(0.,0.,2.*Z))*Mat4::from_scale(vec3(1.,1.,-1.));
    Some((crop*vp*reflection,[bucket(pixels.x),bucket(pixels.y)]))
}

// Near-view tiny panel uses the same room pass and replaces (not supplements)
// the larger window's reflection when centered in view. Native scene geometry.
fn crop205(vp:Mat4,viewport:[i32;4],eye:Vec3,angle:f32)->Option<(Mat4,[i32;2],Vec3,[f32;4])> {
    let yaw=super::super::Quat::from_rotation_y(angle);
    let c=super::super::bathmakeup205::PIVOT+
          yaw*(super::super::bathmakeup205::FACE-super::super::bathmakeup205::PIVOT);
    let n=yaw*Vec3::NEG_Z; let d=n.dot(c);
    let depth=n.dot(eye)-d;
    if depth<0.06 || eye.distance(c)>1.55{return None;}
    let center=vp*c.extend(1.);
    if center.w<0.04 || !center.is_finite(){return None;}
    let center_ndc=center.truncate().truncate()/center.w;
    if center_ndc.abs().max_element()>0.34{return None;}
    let mut low=glam::Vec2::splat(f32::INFINITY);
    let mut high=glam::Vec2::splat(f32::NEG_INFINITY);
    for x in [-0.076,0.076] {
      for y in [-0.084,0.084] {
        let q=vp*(c+yaw*vec3(x,y,0.)).extend(1.);
        if q.w<0.035 || !q.is_finite(){return None;}
        let v=q.truncate().truncate()/q.w;low=low.min(v);high=high.max(v);
      }
    }
    let screen=glam::vec2(viewport[2].max(1) as f32,viewport[3].max(1) as f32);
    let margin=glam::Vec2::splat(4.)/screen;
    low=(low-margin).max(glam::Vec2::splat(-1.));high=(high+margin).min(glam::Vec2::splat(1.));
    let span=high-low;let pixels=span*screen*0.5;
    if pixels.min_element()<21.{return None;}
    let middle=(high+low)*0.5;let s=glam::Vec2::splat(2.)/span;
    let crop=Mat4::from_translation(vec3(-middle.x*s.x,-middle.y*s.y,0.))*
             Mat4::from_scale(vec3(s.x,s.y,1.));
    let plane=Mat4::from_cols(
       (Vec3::X-2.*n*n.x).extend(0.),(Vec3::Y-2.*n*n.y).extend(0.),
       (Vec3::Z-2.*n*n.z).extend(0.),(2.*n*d).extend(1.));
    let bucket=|p:f32| ((p/32.).ceil() as i32*32).clamp(64,160);
    Some((crop*vp*plane,[bucket(pixels.x),bucket(pixels.y)],eye-2.*depth*n,[n.x,n.y,n.z,d]))
}

impl Mirror {
    pub(super) unsafe fn destroy(self,gl:&glow::Context){
        #[cfg(feature="room-dev")]
        self.timer2.destroy(gl);
        #[cfg(feature="room-dev")]
        self.probe374.destroy(gl);
        if let Some(t)=self.targets{t.destroy(gl);}
    }

    // Executes only while the same room program, pose, atlas and shadow map
    // are already bound. It never calls the full room renderer recursively.
    pub(super) unsafe fn draw(&mut self,gl:&glow::Context,frame:&Frame,mesh:&Mesh,program:glow::Program,uniforms:&UniformCache,alt364:Option<(glow::Program,&UniformCache)>,allow_rect581:bool,allow589:[bool;3],allow598:Option<bool>)->bool{
        self.packet375_last=[0;2];self.raster581_last=[0;2];self.rect581_last=false; let eye=frame.eye;
        let mode=|s|uniforms.get(gl,program,s);
        let Some(mode_uniform)=mode("bathMirrorMode") else{return false;};
        super::coverage467::uniform_1_i32(gl,program,Some(&mode_uniform),0);
        if !frame.bath_mirror_enabled || frame.visible_wings&interior::BATH==0 ||
            frame.pose.edit_bounds[2]>frame.pose.edit_bounds[0] || eye.x<3.88 || eye.z<4.28{return false;}
        #[cfg(feature="room-dev")]
        {
            static OFF:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
            if *OFF.get_or_init(||std::env::var_os("OPENANI_QA_NO_BATH_MIRROR").is_some()){return false;}
        }
        let mut viewport=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
        let angle=frame.pose.bath_makeup205;
        let door=frame.pose.home[1];
        let smooth=mode("bathMirrorTrust49").is_some();
        let small:Option<(Mat4,[i32;2],Vec3,[f32;4])>=None;
        let large=if eye.z<Z-0.035 && portal_visible(frame.matrix,vec3(4.881,1.622,Z),vec3(0.33,0.398,0.002)){
            crop(frame.matrix,viewport)
        }else{None};
        if self.error || (small.is_none() && large.is_none()){return false;}
        let legacy=legacy_bath2();
        let moved=self.large.is_none_or(|old|
            old.eye.distance_squared(eye)>0.000014 || matrix_changed_bath2(old.camera,frame.matrix)
            || smooth && (old.door-door).abs()>0.012);
        let small_fresh=self.small.is_some_and(|old|
            old.eye.distance_squared(eye)<0.065*0.065 && (old.angle-angle).abs()<0.19 &&
            (!smooth || (old.door-door).abs()<0.016));
        self.serial=self.serial.wrapping_add(1);
        // The main mirror gets every camera move. In a stable shared shot
        // refresh the mini once every four frames, or sooner after it moves.
        let do_small=if legacy {small.is_some()} else {
            choose_small_bath2(large.is_some(),small.is_some(),moved,small_fresh,self.serial)
        };
        let (vp,size,ref_eye,plane,x)=if do_small{
            let Some((vp,size,eye,plane))=small else{return false;};
            (vp,size,eye,Some(plane),LARGE_PX[0])
        }else{
            let Some((vp,size))=large else{return false;};
            (vp,size,reflected(eye),None,0)
        };
        let old_draw=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let old_active=gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
        gl.active_texture(glow::TEXTURE0+UNIT);
        if self.targets.is_none(){self.targets=Target::new(gl,ATLAS_PX);}
        let Some(t)=self.targets.as_ref() else{
            gl.bind_texture(glow::TEXTURE_2D,None);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,old_draw);
            gl.active_texture(old_active);
            self.error=true;
            return false;
        };
        gl.bind_sampler(UNIT,None);
        gl.bind_texture(glow::TEXTURE_2D,None); // no FBO feedback, even speculatively
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(t.fbo));
        let scissor=gl.is_enabled(glow::SCISSOR_TEST);
        let mut scissor_box=[0;4];
        gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor_box);
        gl.enable(glow::SCISSOR_TEST);
        let raster=if legacy {if do_small{SMALL_PX}else{LARGE_PX}}else{size};
        gl.scissor(x,0,raster[0],raster[1]);
        let mut clear=[0.;4];gl.get_parameter_f32_slice(glow::COLOR_CLEAR_VALUE,&mut clear);
        let color=gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
        gl.color_mask(true,true,true,true);
        gl.viewport(x,0,raster[0],raster[1]);
        gl.clear_color(0.,0.,0.,0.);
        #[cfg(feature="room-dev")]
        let timer2=self.timer2.begin(gl,raster,do_small);
        gl.clear(glow::COLOR_BUFFER_BIT|glow::DEPTH_BUFFER_BIT);
        let pack375=super::mirror_pack375_mode();
        let raster581=allow_rect581&&raster==[512,384];
        let raster589=(allow589[0]&&raster==[384,384])||(allow589[1]&&raster==[384,512])||(allow589[2]&&raster==[256,512]);
        let packet375=if pack375!=0 && mesh.mirror_pack375 && plane.is_none() && (raster==[512,512]||raster581||raster589) && gl.is_enabled(glow::DEPTH_TEST) && gl.get_parameter_i32(glow::DEPTH_FUNC) as u32==glow::LEQUAL && gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0] && !gl.is_enabled(glow::BLEND) && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE){alt364}else{None};
        self.raster581_last=raster;self.rect581_last=raster581&&packet375.is_some();
        let chosen364=if pack375==0 && plane.is_none(){alt364}else{None};
        let (draw_program,draw_uniforms)=chosen364.unwrap_or((program,uniforms));
        let draw_mode=|s|draw_uniforms.get(gl,draw_program,s);
        if chosen364.is_some(){
            gl.use_program(Some(draw_program));
            static ACTIVE364:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            ACTIVE364.get_or_init(||eprintln!("MIRROR_PASS364 active raster={raster:?}"));
        }else{super::coverage467::uniform_1_i32(gl,program,Some(&mode_uniform),if plane.is_some(){3}else{1});}
        if let Some(p)=plane{super::coverage467::uniform_4_f32_slice(gl,draw_program,draw_mode("bathMiniPlane205").as_ref(),&p);}
        super::coverage467::uniform_1_i32(gl,draw_program,draw_mode("actorPresent").as_ref(),0);
        super::coverage467::uniform_matrix_4_f32_slice(gl,draw_program,draw_mode("vp").as_ref(),false,&vp.to_cols_array());
        super::coverage467::uniform_3_f32_slice(gl,draw_program,draw_mode("eye").as_ref(),&ref_eye.to_array());
        // Sample actual pose into the same bounded reflection. A separate
        // mesh range is cheaper and more faithful than a new scene pass.
        let wet202=mode("bathAccess192").is_some() && !skip_wet202();
        let wet=wet202 && frame.pose.water[0]>=0.001 &&
            portal_visible(vp,vec3(6.055 ,0.31,5.81),vec3(0.36 ,0.20 ,0.87));
        let suds=wet202 && frame.pose.water[0]>=0.001 &&
            portal_visible(vp,vec3(6.055 ,0.43,5.81),vec3(0.37 ,0.34 ,0.88));
        let spray=wet202 && frame.pose.shower_flow>0.001 &&
            portal_visible(vp,vec3(6.115,1.16,5.22),vec3(0.30,1.10 ,0.30));
        let tap=wet202 && frame.pose.bath_access192[2]>=0.02 &&
            portal_visible(vp,vec3(4.881,1.02,6.659),vec3(0.07 ,0.12 ,0.08));
        // Reflection-only depth prepass of already certified opaque bathroom
        // triangles. The exact mirror plane discard remains in the GLSL.
        // Do not touch hall geometry, wet surfaces, alpha or draw order.
        if mirror_depth332_on() && mesh.exact_static280 && !plane.is_some()
            && !mesh.large_depth.is_empty() && gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]
            && gl.is_enabled(glow::DEPTH_TEST) && gl.get_parameter_i32(glow::DEPTH_FUNC) as u32==glow::LEQUAL
            && !gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE) {
            if let Some(depth332)=mode("mirrorDepth332") {
                let mut count=0_i32;
                gl.color_mask(false,false,false,false);
                super::coverage467::uniform_1_i32(gl,draw_program,Some(&depth332),1);
                for(index,section) in mesh.sections.iter().enumerate(){
                    if section.bath_mirror && section.wing==interior::BATH
                        && mesh.mirror_batches.get(index).is_none_or(Vec::is_empty)
                        && section.variants&frame.pose.variants!=0
                        && section.bounds.is_none_or(|(p,h)|portal_visible(vp,p,h)) {
                        let (a,b)=mesh.large_depth[index];
                        if b>a {gl.draw_elements(glow::TRIANGLES,b-a,glow::UNSIGNED_INT,a*4);count+=b-a;}
                    }
                }
                super::coverage467::uniform_1_i32(gl,draw_program,Some(&depth332),0);
                gl.color_mask(true,true,true,true);
                if count>0 {static LOG:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                    LOG.get_or_init(||eprintln!("MIRROR_DEPTH332 active triangles={}",count/3));}
            }
        }
        #[cfg(feature="room-dev")]
        let sampled374=self.probe374.begin(gl,mesh.exact_static280 && plane.is_none() && raster==[512,512] && chosen364.is_none() && frame.render_scale==100 && frame.anisotropy==16 && frame.indirect_mode==1 && frame.kitchen_effects==2);
        let mut packet_view375=false;let mut packet_drawn375=[0i32;2];
        let mut stats202=0u8; let mut submitted301=0_i32; let mut full301=0_i32; let mut chunks301=0_usize;
        let mut start=0;
        for (index,section) in mesh.sections.iter().enumerate() {
            let bath_suds=section.wing==interior::SUDS;
            if (section.bath_mirror || section.hall_mirror && door>0.001) && (!bath_suds || suds) &&
                section.variants&frame.pose.variants!=0 &&
                section.bounds.is_none_or(|(p,h)|portal_visible(vp,p,h)){
                let chunks=if plane.is_some(){&[][..]}else{mesh.mirror_batches.get(index).map_or(&[][..],Vec::as_slice)};
                full301+=section.end-start; chunks301+=chunks.len(); visible_runs(chunks,vp,start,section.end,|a,b|{ submitted301+=b-a;
                    #[cfg(feature="room-dev")]
                    let stamp374=self.probe374.begin_draw(gl,sampled374,(1,index,section.wing,a,b),&mesh.solid_spans);
                                        let slot375=if chunks.is_empty() && a==start && b==section.end{
                        match (index,section.wing,a,b){(3,6,187623,277719)=>Some(0usize),(7,4,385428,448248)=>Some(1usize),_=>None}
                    }else{None};
                    let mut used375=false;
                    if let Some((slot,(p,u)))=slot375.zip(packet375){
                        gl.use_program(Some(p));
                        if self.packet375_seen[slot]!=Some(p){
                            if gl.get_parameter_program(glow::CURRENT_PROGRAM)==Some(p){
                                self.packet375_seen[slot]=Some(p);
                                eprintln!("MIRROR_PACK375 active mode={pack375} program={p:?} section={index} range={a}..{b} indices={} actual_bound=true",b-a);
                            }else{eprintln!("MIRROR_PACK375 fallback actual program binding");}
                        }
                        used375=self.packet375_seen[slot]==Some(p);
                        if used375{
                            if !packet_view375{
                                super::coverage467::uniform_matrix_4_f32_slice(gl,p,u.get(gl,p,"vp").as_ref(),false,&vp.to_cols_array());
                                super::coverage467::uniform_3_f32_slice(gl,p,u.get(gl,p,"eye").as_ref(),&ref_eye.to_array());
                                packet_view375=true;
                            }
                            packet_drawn375[slot]+=b-a;
                        }else{gl.use_program(Some(draw_program));}
                    }
                    #[cfg(all(target_os="windows",feature="room-dev"))]
                    let used598=allow598.is_some_and(|warm|!used375&&plane.is_none()&&mesh.exact_static280&&mesh.mirror598_cert&&chunks.is_empty()&&a==start&&b==section.end&&draw_program==program&&gl.is_enabled(glow::DEPTH_TEST)&&gl.get_parameter_i32(glow::DEPTH_FUNC)as u32==glow::LEQUAL&&gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]&&!gl.is_enabled(glow::BLEND)&&!gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)&&super::mirror598::issue(gl,draw_program,index,a,b,warm));
                    #[cfg(not(all(target_os="windows",feature="room-dev")))] let used598=false;
                    if !used598{gl.draw_elements(glow::TRIANGLES,b-a,glow::UNSIGNED_INT,a*4);}
                    if used375{gl.use_program(Some(draw_program));}
                    #[cfg(feature="room-dev")]
                    self.probe374.end_draw(gl,stamp374);
                    if bath_suds {stats202|=2;}
                });
            }
            // With the door fully closed, only the hall should disappear;
            // the actual inward-facing bathroom ceiling is still reflected.
            else if door<=0.001 && section.variants&frame.pose.variants!=0
                && portal_visible(vp,vec3(5.30,3.0,5.80),vec3(1.305,0.005,1.205)){
                if let Some((a,b))=section.bath_roof265{
                    #[cfg(feature="room-dev")]
                    let stamp374=self.probe374.begin_draw(gl,sampled374,(2,index,section.wing,a,b),&mesh.solid_spans);
                    gl.draw_elements(glow::TRIANGLES,b-a,glow::UNSIGNED_INT,a*4);
                    #[cfg(feature="room-dev")]
                    self.probe374.end_draw(gl,stamp374);
                }
            }
            start=section.end;
        }
        #[cfg(feature="room-dev")]
        self.probe374.end(gl,sampled374);
        #[cfg(all(target_os="windows",feature="room-dev"))] super::mirror558::paid(packet_drawn375);
        self.packet375_last=packet_drawn375; if packet375.is_some() && packet_drawn375==[90096,62820]{
            if raster==[512,512]{
                static BOTH375:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                BOTH375.get_or_init(||eprintln!("MIRROR_PACK375 draw mode={pack375} packets=2 indices=152916 original_order=true raster=512x512"));
            }else if raster581{
                static RECT581:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
                let seq=RECT581.fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;
                if seq==1||seq%120==0{eprintln!("MIRROR581 PAID rect384 seq={seq} exact_two_packets=true door_indices=90096 shell_indices=62820 original_order=true");}
             }else if raster589{
                static ENTRY589:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
                let seq=ENTRY589.fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;
                if seq==1||seq%120==0{eprintln!("MIRROR589 PAID raster={raster:?} seq={seq} exact_two_packets=true door_indices=90096 shell_indices=62820 original_order=true");}
            }
        }
        if cull_mode301()!=0{
            static ONCE301:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            ONCE301.get_or_init(|| eprintln!("MIRROR_CULL301 mode={} chunks={} full_indices={} submitted_indices={} saved_indices={}",cull_mode301(),chunks301,full301,submitted301,full301-submitted301));
        }
        // Real transparent bath glazing stays in its authored alpha order.
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE,glow::ONE_MINUS_SRC_ALPHA);
        gl.depth_mask(false);
        let mut first=0;
        for &(end,mask,wing,item) in &mesh.transparent {
            let spray_range=spray && wing==interior::BATH_SPRAY202;
            let tap_range=tap && wing==interior::BATH_VANITY_GLASS202;
            if item.is_none() && mask&frame.pose.variants!=0 &&
                (wing&u16::from(interior::BATH)!=0 || (!smooth && spray_range) || tap_range) {
                gl.draw_elements(glow::TRIANGLES,end-first,glow::UNSIGNED_INT,(mesh.opaque+first)*4);
                if spray_range {stats202|=4;}
                if tap_range {stats202|=8;}
            }
            first=end;
        }
        // The live renderer likewise blends bath water after opaque foam,
        // toys, and transparent spray, with depth reads and no depth writes.
        if smooth {
            let pane=frame.pose.bath_screen2[0]>0.5 &&
                portal_visible(vp,super::super::bathscreen2::CENTER,super::super::bathscreen2::HALF);
            super::bath_final49::layers(gl,mesh,ref_eye,frame.pose.variants,wet,spray,pane,true);
            if wet{stats202|=1;}
            if spray{stats202|=4;}
        }
        if !smooth && wet && mesh.mist_start>mesh.water_start {
            gl.draw_elements(glow::TRIANGLES,mesh.mist_start-mesh.water_start,glow::UNSIGNED_INT,mesh.water_start*4);
            stats202|=1;
        }
        if !smooth && frame.pose.bath_screen2[0]>0.5 &&
            portal_visible(vp,super::super::bathscreen2::CENTER,super::super::bathscreen2::HALF){
            super::draw_bath_screen2(gl,mesh);
        }
        #[cfg(feature="room-dev")]
        self.timer2.end(gl,timer2);
        report_wet202(stats202);
        gl.depth_mask(true);
        gl.disable(glow::BLEND);
        if chosen364.is_some(){gl.use_program(Some(program));}
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,old_draw);
        gl.viewport(viewport[0],viewport[1],viewport[2],viewport[3]);
        gl.scissor(scissor_box[0],scissor_box[1],scissor_box[2],scissor_box[3]);
        if !scissor{gl.disable(glow::SCISSOR_TEST);}
        gl.clear_color(clear[0],clear[1],clear[2],clear[3]);
        gl.color_mask(color[0],color[1],color[2],color[3]);
        super::coverage467::uniform_matrix_4_f32_slice(gl,program,mode("vp").as_ref(),false,&frame.matrix.to_cols_array());
        super::coverage467::uniform_3_f32_slice(gl,program,mode("eye").as_ref(),&frame.eye.to_array());
        let snap=SnapshotBath2{vp,camera:frame.matrix,eye,angle,door,size:raster};
        if do_small{self.small=Some(snap);}else{self.large=Some(snap);}
        let use_large=large.is_some() && self.large.is_some() && !(legacy && do_small);
        let use_small=small.is_some() && self.small.is_some_and(|s| smooth ||
            s.eye.distance_squared(eye)<0.10*0.10 && (s.angle-angle).abs()<0.19)
            && !(legacy && !do_small);
        let mut weights=[1.;2];
        if smooth && !legacy{
            let ease=super::bath_final49::fresh;
            if let Some(s)=self.large{
                weights[0]=ease((s.door-door).abs(),0.008,0.063);
            }
            if let Some(s)=self.small{
                weights[1]=ease(s.eye.distance(eye),0.028,0.115)*
                    ease((s.angle-angle).abs(),0.045,0.19)*
                    ease((s.door-door).abs(),0.009,0.075);
            }
        }
        super::coverage467::uniform_2_f32_slice(gl,program,mode("bathMirrorTrust49").as_ref(),&weights);
        let mut flags=0;
        if let Some(s)=self.large.filter(|_|use_large){
            super::coverage467::uniform_matrix_4_f32_slice(gl,program,mode("bathMirrorVp").as_ref(),false,&s.vp.to_cols_array());
            super::coverage467::uniform_4_f32_slice(gl,program,mode("bathLargeRect2").as_ref(),&[0.,0.,s.size[0] as f32,s.size[1] as f32]);
            flags|=1;
        }
        if let Some(s)=self.small.filter(|_|use_small){
            super::coverage467::uniform_matrix_4_f32_slice(gl,program,mode("bathSmallVp2").as_ref(),false,&s.vp.to_cols_array());
            super::coverage467::uniform_4_f32_slice(gl,program,mode("bathSmallRect2").as_ref(),&[LARGE_PX[0] as f32,0.,s.size[0] as f32,s.size[1] as f32]);
            flags|=2;
        }
        report_bath2(flags,raster,do_small);
        super::coverage467::uniform_1_i32(gl,program,mode("bathMirrorUse2").as_ref(),flags);
        super::coverage467::uniform_1_i32(gl,program,mode("bathMirrorColor").as_ref(),UNIT as i32);
        super::coverage467::uniform_1_i32(gl,program,Some(&mode_uniform),2);
        gl.bind_texture(glow::TEXTURE_2D,Some(t.texture));
        gl.active_texture(old_active);
        true
    }
    pub(super) fn packet375_exact(&self)->bool{self.packet375_last==[90096,62820]}
    pub(super) fn snapshot581(&self)->([i32;2],[i32;2],bool){(self.raster581_last,self.packet375_last,self.rect581_last)}
    pub(super) unsafe fn pixels364(&self,gl:&glow::Context)->Option<(Vec<u8>,Vec<u8>)>{
        let t=self.targets.as_ref()?;let [w,h]=self.large?.size;
        if w<=0 || h<=0 || w>512 || h>512 || gl.get_parameter_i32(glow::PIXEL_PACK_BUFFER_BINDING)!=0{return None;}
        let read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let params=[glow::PACK_ALIGNMENT,glow::PACK_ROW_LENGTH,glow::PACK_SKIP_ROWS,glow::PACK_SKIP_PIXELS];
        let values=params.map(|p|gl.get_parameter_i32(p));
        for (p,v) in params.into_iter().zip([1,0,0,0]){gl.pixel_store_i32(p,v);}
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(t.fbo));
        let old_buffer=gl.get_parameter_i32(glow::READ_BUFFER) as u32;
        gl.read_buffer(glow::COLOR_ATTACHMENT0);
        let mut rgba=vec![0u8;(w*h*4) as usize];
        let mut depth=vec![0u8;(w*h*4) as usize];
        gl.read_pixels(0,0,w,h,glow::RGBA,glow::UNSIGNED_BYTE,glow::PixelPackData::Slice(Some(&mut rgba)));
        gl.read_pixels(0,0,w,h,glow::DEPTH_COMPONENT,glow::UNSIGNED_INT,glow::PixelPackData::Slice(Some(&mut depth)));
        gl.read_buffer(old_buffer);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,read);
        for (p,v) in params.into_iter().zip(values){gl.pixel_store_i32(p,v);}
        if !rgba.iter().any(|&x|x!=0) || !depth.iter().any(|&x|x!=0){return None;}
        Some((rgba,depth))
    }
    pub(super) unsafe fn unbind(&self,gl:&glow::Context){
        gl.active_texture(glow::TEXTURE0+UNIT);
        gl.bind_texture(glow::TEXTURE_2D,None);
    }
}

#[cfg(feature="room-dev")]
type BathMirrorStamp2=(glow::Query,glow::Query);
#[cfg(feature="room-dev")]
#[derive(Default)]
struct BathMirrorTimer2 {
    pending:std::collections::VecDeque<BathMirrorStamp2>,
    durations:Vec<f64>,
    raster:Option<[i32;2]>,
    warm:u32,
    done:bool,
}
#[cfg(feature="room-dev")]
impl BathMirrorTimer2 {
    unsafe fn destroy(mut self,gl:&glow::Context) {
        while let Some((a,b))=self.pending.pop_front(){gl.delete_query(a);gl.delete_query(b);}
    }
    unsafe fn begin(&mut self,gl:&glow::Context,raster:[i32;2],mini:bool)->Option<BathMirrorStamp2>{
        static RUN:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let on=*RUN.get_or_init(||{
            let v=gl.version();
            std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
            std::env::var_os("OPENANI_QA_BATH_MIRROR_TIMER2").is_some() &&
            !v.is_embedded && (v.major>3 || (v.major==3 && v.minor>=3) ||
                gl.supported_extensions().contains("GL_ARB_timer_query"))
        });
        if !on || self.done || mini {return None;}
        if self.raster!=Some(raster){
            self.raster=Some(raster);self.warm=0;self.durations.clear();
            while let Some((a,b))=self.pending.pop_front(){gl.delete_query(a);gl.delete_query(b);}
        }
        // Warm the selected bucket itself before taking any samples.
        self.warm+=1;
        if self.warm<=40{return None;}
        if !self.pending.is_empty(){
            let v=gl.version();
            // Native glow forwards get_query_parameter_u64_with_offset as
            // GetQueryObjectui64v. With QUERY_BUFFER unbound, its last argument
            // is a live aligned host pointer, not a GPU byte offset.
            let qbo=v.major>4 || (v.major==4 && v.minor>=4) ||
                gl.supported_extensions().contains("GL_ARB_query_buffer_object");
            let prior=if qbo {gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
            if prior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
            while let Some(&(a,b))=self.pending.front(){
                if gl.get_query_parameter_u32(a,glow::QUERY_RESULT_AVAILABLE)==0 ||
                    gl.get_query_parameter_u32(b,glow::QUERY_RESULT_AVAILABLE)==0{break;}
                let mut first:u64=0;let mut last:u64=0;
                gl.get_query_parameter_u64_with_offset(a,glow::QUERY_RESULT,&mut first as *mut u64 as usize);
                gl.get_query_parameter_u64_with_offset(b,glow::QUERY_RESULT,&mut last as *mut u64 as usize);
                self.pending.pop_front();
                gl.delete_query(a);gl.delete_query(b);
                if let Some(ns)=last.checked_sub(first).filter(|&x|x>0){
                    self.durations.push(ns as f64/1_000_000.);
                }
            }
            if prior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,prior);}
        }
        if self.durations.len()>=72{
            self.durations.sort_by(f64::total_cmp);
            let n=self.durations.len();
            let quantile=|p:f64|self.durations[((n-1) as f64*p).round() as usize];
            let label=std::env::var("OPENANI_QA_BATH_MIRROR_TIMER_LABEL2").unwrap_or_else(|_|"main".into());
            let text=format!("BATH_MIRROR_TIMER2 label={label} pane=main scope=reflection_clear_and_draw raster={}x{} samples={n} gpu_p50_ms={:.5} gpu_p90_ms={:.5}",
                 raster[0],raster[1],quantile(0.5),quantile(0.90));
            eprintln!("{text}");
            if let Some(out)=std::env::var_os("OPENANI_VISUAL_QA_OUT"){
                let _=std::fs::write(std::path::PathBuf::from(out).join("bath-mirror-timer2.txt"),format!("{text}\n"));
            }
            self.done=true;
            while let Some((a,b))=self.pending.pop_front(){gl.delete_query(a);gl.delete_query(b);}
            return None;
        }
        if self.pending.len()>=8{return None;}
        let start=gl.create_query().ok()?;
        let Ok(end)=gl.create_query() else{gl.delete_query(start);return None;};
        gl.query_counter(start,glow::TIMESTAMP);
        Some((start,end))
    }
    unsafe fn end(&mut self,gl:&glow::Context,s:Option<BathMirrorStamp2>){
        if let Some((a,b))=s{
            gl.query_counter(b,glow::TIMESTAMP);
            self.pending.push_back((a,b));
        }
    }
}

fn choose_small_bath2(large:bool,small:bool,move_large:bool,small_fresh:bool,serial:u32)->bool{
    small && (!large || (!move_large && (!small_fresh || serial%4==0)))
}
fn matrix_changed_bath2(a:Mat4,b:Mat4)->bool{
    a.to_cols_array().into_iter().zip(b.to_cols_array()).any(|(a,b)|(a-b).abs()>0.0035)
}
fn legacy_bath2()->bool {
    #[cfg(feature="room-dev")]
    {
        static QA:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        return *QA.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
            std::env::var_os("OPENANI_QA_BATH_MIRROR_LEGACY2").is_some());
    }
    #[cfg(not(feature="room-dev"))]
    {false}
}
fn report_bath2(_flags:i32,_raster:[i32;2],_small:bool){
    #[cfg(feature="room-dev")]
    {
        static QA:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        static STAGES:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
        if *QA.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()){
            let i=(_raster[0]/128).clamp(0,4) + if _small{8}else{0} + if _flags==3{16}else{0};
            let flag=1u32<<i;
            if STAGES.fetch_or(flag,std::sync::atomic::Ordering::Relaxed)&flag==0 {
                eprintln!("BATH_MIRROR_ATLAS2 flags={_flags} pass={}x{} panel={} total_passes=1",_raster[0],_raster[1],if _small{"mini"}else{"main"});
            }
        }
    }
}
fn skip_wet202()->bool {
    #[cfg(feature="room-dev")]
    {
        static SKIP:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        return *SKIP.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
            std::env::var_os("OPENANI_QA_NO_BATH_WET_MIRROR202").is_some());
    }
    #[cfg(not(feature="room-dev"))]
    { false }
}
fn report_wet202(_bits:u8) {
    #[cfg(feature="room-dev")]
    if _bits!=0 {
        static QA:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        static SEEN:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
        if *QA.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()) {
            let before=SEEN.fetch_or(_bits,std::sync::atomic::Ordering::Relaxed);
            if _bits&!before!=0 {
                eprintln!("BATH_MIRROR_WET202 mesh draws water={} suds={} spray={} tap={}", _bits&1!=0,_bits&2!=0,_bits&4!=0,_bits&8!=0);
            }
        }
    }
}

// Inject after external shader hash lookup: the existing allowlisted depth
// prepass remains unchanged. Leave unrecognized shaders in legacy mode.
pub(super) fn fragment(s:&str)->String {
    let decl="uniform int shadowPass;";
    let main="    bool editing=editBounds.z>editBounds.x;";
    if !s.contains(decl)||!s.contains(main){return s.into();}
    let out=s.replacen(decl,r#"uniform int shadowPass;
uniform int bathMirrorMode;
uniform sampler2D bathMirrorColor;
uniform mat4 bathMirrorVp,bathSmallVp2;
uniform vec4 bathMiniPlane205,bathLargeRect2,bathSmallRect2;
uniform int bathMirrorUse2;
vec2 bathMirrorUv2(vec2 st,vec4 rect){
    vec2 pixel=rect.xy+clamp(st*rect.zw,vec2(.5),rect.zw-vec2(.5));
    return pixel/vec2(textureSize(bathMirrorColor,0));
}"#,1)
    .replacen(main,r#"    // Z=6.859 is the authored Vanity mirror plane in studio.glb.
    if(bathMirrorMode==1 && (world.z>=6.857 || kind==60)) discard;
    if(bathMirrorMode==3 && (dot(bathMiniPlane205.xyz,world)-bathMiniPlane205.w<.001 || kind==60)) discard;
    if(bathMirrorMode==2 && (bathMirrorUse2&2)!=0 && kind==60 && assembly==125){
        vec4 p=bathSmallVp2*vec4(world,1.);
        vec2 st=p.xy/p.w*.5+.5;
        if(p.w>.02 && all(greaterThanEqual(st,vec2(0.))) && all(lessThanEqual(st,vec2(1.)))){
            vec4 tex=texture(bathMirrorColor,bathMirrorUv2(st,bathSmallRect2));
            if(tex.a>.92){result=vec4(tex.rgb*vec3(.95,.98,.97)+vec3(.009,.013,.015),1.);return;}
        }
    }
    if(bathMirrorMode==2 && (bathMirrorUse2&1)!=0 && kind==60 && abs(world.z-6.859)<.003 &&
        world.x>4.55 && world.x<5.212 && world.y>1.221 && world.y<2.022) {
        vec4 q=bathMirrorVp*vec4(world,1.);
        vec2 st=q.xy/q.w*.5+.5;
        if(q.w>.02 && all(greaterThanEqual(st,vec2(0.))) && all(lessThanEqual(st,vec2(1.)))) {
            vec4 reflected=texture(bathMirrorColor,bathMirrorUv2(st,bathLargeRect2));
            if(reflected.a>.92) {
                result=vec4(reflected.rgb*vec3(.94,.97,.966)+vec3(.009,.013,.015),1.);
                return;
            }
        }
    }
    bool editing=editBounds.z>editBounds.x;"#,1);
    if !mirror_depth332_on(){return out;}
    let decl="uniform int bathMirrorMode;";
    let clip="if(bathMirrorMode==3 && (dot(bathMiniPlane205.xyz,world)-bathMiniPlane205.w<.001 || kind==60)) discard;";
    if out.matches(decl).count()!=1 || out.matches(clip).count()!=1{return out;}
    out.replacen(decl,"uniform int bathMirrorMode;
uniform int mirrorDepth332;",1)
       .replacen(clip,&format!("{clip}
    if(mirrorDepth332!=0){{result=vec4(0.);return;}}"),1)
}


#[cfg(feature="room-dev")]
mod mirror_stats374 {
    use super::{glow,HasContext};
    use std::collections::BTreeMap;
    const TARGETS:[u32;3]=[0x82F4,0x82F0,0x8914]; // FS, VS, samples passed
    const CAP:usize=192;
    pub(super) type Key=(u8,usize,u8,i32,i32); // pass, section, wing, EBO range
    pub(super) struct Stamp { key:Key, q:[glow::Query;5] }
    #[derive(Clone)]
    struct Value { ms:f64, fs:u64, vs:u64, samples:u64 }
    #[derive(Default)]
    pub(super) struct Probe {
        enabled:Option<bool>, warm:u32, completed:u8, done:bool, rejected:bool,
        current:Vec<Stamp>,pending:Vec<Stamp>,rows:BTreeMap<Key,Vec<Value>>,
    }
    fn allowed(gl:&glow::Context)->bool {
        if std::env::var("OPENANI_QA_MIRROR_STATS374").as_deref()!=Ok("1"){return false;}
        let v=gl.version();
        let ok=cfg!(target_os="windows") &&
            std::env::var("OPENANI_QA_NO_ACTIVATE154").as_deref()==Ok("1") &&
            std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
            std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080") &&
            !v.is_embedded && (v.major>3 || v.major==3 && v.minor>=3)
            && (v.major>4 || v.major==4 && v.minor>=6 || gl.supported_extensions().contains("GL_ARB_pipeline_statistics_query"))
            && ["OPENANI_QA_DRAW306","OPENANI_QA_DRAW_STATS367","OPENANI_QA_OPAQUE_FRAGS277",
                "OPENANI_QA_MIRROR_DEPTH332","OPENANI_QA_MIRROR_PASS364","OPENANI_QA_MIRROR_CULL301",
                "OPENANI_QA_REPLAY371","OPENANI_QA_SHADOW_RECT372","OPENANI_QA_GENERIC_NK373","OPENANI_QA_DEPTH_FAMILY374",
                "OPENANI_QA_WC_TABLE371","OPENANI_WC_RADIUS_PACKED","OPENANI_QA_LIGHT_SUPPORT369","OPENANI_QA_FAMILY369",
                "OPENANI_QA_LIGHT_FAMILY369","OPENANI_QA_RECEIVER_FAMILY369","OPENANI_QA_FACE_STAGE374","OPENANI_QA_PARTPACK370",
                "OPENANI_QA_UNIFORM_DEPTH367","OPENANI_QA_UNIFORM_DEPTH367_SAMPLE_PROOF","OPENANI_QA_TILE_REGION365",
                "OPENANI_QA_BATH_ZONE364","OPENANI_QA_BATH_ASSEMBLY351","OPENANI_QA_LATE_DOMAINS367","OPENANI_QA_MIRROR_PACK375"].iter().all(|k|std::env::var_os(k).is_none());
        if ok {eprintln!("MIRROR_STATS374 supported isolated reflection only targets=FS,VS,SAMPLES_PASSED");}
        else {eprintln!("MIRROR_STATS374 rejected unsupported/conflicting query context");}
        ok
    }
    impl Probe {
        pub(super) unsafe fn destroy(mut self,gl:&glow::Context){
            for s in self.current.drain(..).chain(self.pending.drain(..)){for q in s.q{gl.delete_query(q);}}
        }
        fn reject(&mut self,why:&str){
            if !self.rejected{eprintln!("MIRROR_STATS374 rejected {why}");}
            self.rejected=true;
        }
        pub(super) unsafe fn begin(&mut self,gl:&glow::Context,valid:bool)->bool {
            let on=*self.enabled.get_or_insert_with(||allowed(gl));
            if !on || self.done || self.rejected{return false;}
            if !valid{if self.completed==0 && self.pending.is_empty() && self.current.is_empty(){self.warm=0;return false;}self.reject("fixed mirror cohort changed after sampling started");return false;}
            self.poll(gl);
            if self.done || self.rejected{return false;}
            self.warm+=1;
            self.warm>=60 && self.warm%20==0 && self.pending.is_empty() && self.current.is_empty()
        }
        pub(super) unsafe fn begin_draw(&mut self,gl:&glow::Context,active:bool,key:Key,
            spans:&[(i32,i32,(i32,i32))])->Option<Stamp>{
            if !active || self.rejected{return None;}
            if self.current.len()>=CAP || key.3>=key.4{self.reject("range cap/empty span");return None;}
            let mut q=Vec::with_capacity(5);
            for _ in 0..5 {if let Ok(id)=gl.create_query(){q.push(id);}else{break;}}
            if q.len()!=5{for id in q{gl.delete_query(id);}self.reject("query allocation");return None;}
            let q:[glow::Query;5]=q.try_into().ok()?;
            if self.completed==0 && key.0<=2{
                let overlap:Vec<_>=spans.iter().filter_map(|&(a,b,part)|{
                    let lo=a.max(key.3);let hi=b.min(key.4);
                    (hi>lo).then_some((lo,hi,part))
                }).collect();
                let covered:i32=overlap.iter().map(|(lo,hi,_)|hi-lo).sum();
                eprintln!("MIRROR_STATS374 packet pass={} section={} wing={} range={}..{} main_span_covered={} spans={overlap:?}",key.0,key.1,key.2,key.3,key.4,covered);
            }
            gl.query_counter(q[0],glow::TIMESTAMP);
            for (t,id) in TARGETS.into_iter().zip(q[2..].iter().copied()){gl.begin_query(t,id);}
            Some(Stamp{key,q})
        }
        pub(super) unsafe fn end_draw(&mut self,gl:&glow::Context,s:Option<Stamp>){
            if let Some(s)=s{
                for t in TARGETS.into_iter().rev(){gl.end_query(t);}
                gl.query_counter(s.q[1],glow::TIMESTAMP);
                self.current.push(s);
            }
        }
        pub(super) unsafe fn end(&mut self,gl:&glow::Context,active:bool){
            if !active{return;}
            if self.rejected{
                for s in self.current.drain(..){for q in s.q{gl.delete_query(q);}}
                return;
            }
            if self.current.is_empty(){self.reject("no submitted opaque reflection");return;}
            self.pending=std::mem::take(&mut self.current);
        }
        unsafe fn poll(&mut self,gl:&glow::Context){
            if self.pending.is_empty(){return;}
            if self.pending.iter().flat_map(|s|s.q).any(|q|gl.get_query_parameter_u32(q,glow::QUERY_RESULT_AVAILABLE)==0){return;}
            let v=gl.version();
            let qbo=v.major>4 || (v.major==4 && v.minor>=4) ||
                gl.supported_extensions().contains("GL_ARB_query_buffer_object");
            let prior=if qbo{gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
            if prior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
            let mut frame=BTreeMap::<Key,Value>::new();
            let mut valid=true;
            for s in self.pending.drain(..){
                let mut val=[0u64;5];
                for (i,q) in s.q.into_iter().enumerate(){
                    gl.get_query_parameter_u64_with_offset(q,glow::QUERY_RESULT,&mut val[i] as *mut u64 as usize);
                    gl.delete_query(q);
                }
                if val[0]==0 || val[1]<val[0] || frame.contains_key(&s.key){valid=false;continue;}
                frame.insert(s.key,Value{ms:(val[1]-val[0]) as f64*1e-6,
                    fs:val[2],vs:val[3],samples:val[4]});
            }
            if prior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,prior);}
            if !valid || frame.is_empty() || frame.values().map(|v|v.fs).sum::<u64>()==0 ||
                frame.values().map(|v|v.vs).sum::<u64>()==0 || frame.values().map(|v|v.samples).sum::<u64>()==0 ||
                (self.completed!=0 && !self.rows.keys().eq(frame.keys())){
                self.reject("bad query result or changed fixed cohort");return;
            }
            self.completed+=1;
            let sum_ms=frame.values().map(|v|v.ms).sum::<f64>();
            eprintln!("MIRROR_STATS374 sample={} ranges={} fs={} vs={} samples={} sum_ms={sum_ms:.5}",
                self.completed,frame.len(),frame.values().map(|v|v.fs).sum::<u64>(),
                frame.values().map(|v|v.vs).sum::<u64>(),frame.values().map(|v|v.samples).sum::<u64>());
            for (k,value) in frame{self.rows.entry(k).or_default().push(value);}
            if self.completed<8{return;}
            let mut out=Vec::<(Key,f64,u64,u64,u64)>::new();
            for (&k,vals) in &self.rows{
                let mut ms:Vec<_>=vals.iter().map(|v|v.ms).collect();ms.sort_by(f64::total_cmp);
                let med=|f:fn(&Value)->u64|{let mut a:Vec<_>=vals.iter().map(f).collect();a.sort_unstable();a[a.len()/2]};
                out.push((k,ms[ms.len()/2],med(|v|v.fs),med(|v|v.vs),med(|v|v.samples)));
            }
            out.sort_by(|a,b|b.1.total_cmp(&a.1));
            for ((phase,section,wing,lo,hi),ms,fs,vs,samples) in out{
                eprintln!("MIRROR_STATS374 range pass={phase} section={section} wing={wing} lo={lo} hi={hi} n=8 median_ms={ms:.5} fs_median={fs} vs_median={vs} samples_median={samples}");
            }
            eprintln!("MIRROR_STATS374 complete samples=8 ranges={} diagnostic_not_throughput=true",self.rows.len());
            self.done=true;
        }
    }
}
