//! QA-only: prove an incremental shadow tile without ever presenting it.
//! Current stock tile remains the only depth atlas used by room rendering.
//! No telemetry from this readback pass is valid performance data.
use super::{glow,HasContext,Mat4,interior, surface_gl::Shadow};
use sha2::{Digest,Sha256};
use std::sync::atomic::{AtomicBool,AtomicU32,Ordering};
const S:i32=1280;
const A:i32=2048;
const FULL:Rect=Rect{x:0,y:0,w:S,h:S};
const PACK:&[u32]=&[glow::PACK_ALIGNMENT,glow::PACK_ROW_LENGTH,glow::PACK_SKIP_PIXELS,
    glow::PACK_SKIP_ROWS,glow::PACK_IMAGE_HEIGHT,glow::PACK_SKIP_IMAGES,
    glow::PACK_SWAP_BYTES,glow::PACK_LSB_FIRST];
static READY:AtomicBool=AtomicBool::new(false);
static PASSES:AtomicU32=AtomicU32::new(0);
static REJECT:AtomicBool=AtomicBool::new(false);

fn timing()->bool{std::env::var("OPENANI_QA_SHADOW_RECT372").as_deref()==Ok("time")}
pub(super) fn active()->bool{
    static ACTIVE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ACTIVE.get_or_init(||{
        if std::env::var_os("OPENANI_QA_SHADOW_RECT372").is_none(){return false;}
        if !cfg!(all(target_os="windows",feature="room-dev")) || !super::super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return false;}
        const REQUIRED:&[(&str,&str)]=&[
            ("OPENANI_QA_SHADOW_RECT372","verify"),("OPENANI_QA_CHAIR_SHADOW","1"),
            ("OPENANI_QA_HOUR101","2"),("OPENANI_TEST_MATRIX","16"),
            ("OPENANI_QA_SMALL346","1"),("OPENANI_QA_PASSIVE361","1"),("OPENANI_QA_TOOLWINDOW362","1"),
            ("OPENANI_QA_NO_ACTIVATE154","1"),("OPENANI_REGRESS_FULL_SIZE272","1920x1080"),
            ("OPENANI_LARGE_DEPTH","1"),("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),
            ("OPENANI_PERF_CANDIDATE329","1"),("OPENANI_QA_COMPACT347","1"),("OPENANI_QA_COMPACT349","1"),
            ("OPENANIMATES_ROOM_MSAA","2"),("OPENANI_ROOM_DEPTH_PREPASS","audited271"),
            ("OPENANI_QA_BATHLIGHT192","0"),
        ];
        const OPTIONAL:&[&str]=&[
            "OPENANI_VISUAL_QA_OUT","OPENANI_QA_COLD_LINK327","OPENANI_QA_PERF",
            "OPENANI_QA_CAPTURE_SECONDS280","OPENANI_SOFA_CAMERA","OPENANI_QA_HALL_CURTAIN",
            "OPENANI_QA_BEDROOM_CURTAIN","OPENANIMATES_ROOM_DIR","OPENANIMATES_OPAQUE_ROOM",
            "OPENANIMATES_START_IN_ROOM","OPENANIMATES_PROFILE","OPENANI_ROOM_TEXTURE_QUALITY",
        ];
        for (k,v) in REQUIRED{
            if std::env::var(k).as_deref()!=Ok(if *k=="OPENANI_QA_SHADOW_RECT372" && timing(){"time"}else{*v}){eprintln!("SHADOW_RECT372 flags valid=false required={k}");return false;}
        }
        for (k,_) in std::env::vars_os(){
            let key=k.to_string_lossy().to_ascii_uppercase();
            if key.starts_with("OPENANI") && !REQUIRED.iter().any(|&(n,_)|n==key)
                && !OPTIONAL.contains(&key.as_str()){
                eprintln!("SHADOW_RECT372 flags valid=false incompatible={key}");return false;
            }
        }
        eprintln!("SHADOW_RECT372 flags valid=true proof_only=true no_timing={} strict_exclusive=true",!timing());
        true
    })
}
pub(super) unsafe fn renderer_ok(gl:&glow::Context)->bool{
    static OK:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *OK.get_or_init(||{
        let device=gl.get_parameter_string(glow::RENDERER);
        let ok=device.contains("RTX 3050") && !gl.version().is_embedded;
        eprintln!("SHADOW_RECT372 renderer={device:?} ok={ok}");
        ok
    })
}
pub(super) fn action_ready()->bool{!active() || READY.load(Ordering::Acquire) || REJECT.load(Ordering::Acquire)}
pub(super) fn invalidate(){if active(){READY.store(false,Ordering::Release);}}
pub(super) unsafe fn witness_ready(gl:&glow::Context,atlas:&Shadow){
    if READY.load(Ordering::Acquire) || REJECT.load(Ordering::Acquire){return;}
    let valid=depth24(gl).and_then(|_|read_depth(gl,atlas.fbo,S))
        .and_then(|z|need(z.iter().any(|&v|v!=u32::MAX),"first stock tile is empty"));
    match valid{
        Ok(())=>{READY.store(true,Ordering::Release);eprintln!("SHADOW_RECT372 old_stock_ready=true tile=1 atlas=2048 nonempty=true");}
        Err(e)=>rejected(&e),
    }
}
pub(super) fn may_probe()->bool{active() && !REJECT.load(Ordering::Acquire) && PASSES.load(Ordering::Relaxed)<8}
pub(super) fn rejected(e:&str){
    REJECT.store(true,Ordering::Release);
    eprintln!("SHADOW_RECT372 reject: {e}; stock_depth_unchanged=true");
}
pub(super) fn source_proof(frag:&str,vert:&str)->bool{
    if !active() && !super::shadows::door_union381_active(){return false;}
    let f=format!("{:x}",Sha256::digest(frag.as_bytes()));
    let v=format!("{:x}",Sha256::digest(vert.as_bytes()));
    let n=vert.replace("\r\n","\n");
    let ok=f=="a89097c9d188ad92674943cc358580f55fcc918873c3e76927e8d7751e19c12a"
        && v=="70dcfee1640730265b5b71fb184fe1a9b47aacabee4243658c21c4c734f6c0ef"
        && (!super::shadows::door_union381_active() ||
            (n.matches("home.x").count()==1 && n.matches("home.y").count()==1
             && n.matches("p.x-=home.x*.98;").count()==1 && n.matches("p.z+=home.y*.98;").count()==1))
        && n.matches("joints.x").count()==1
        && n.matches("if(part==1 || part==2){\n        p.z+=joints.x;\n        if(part==2) p.y-=joints.w;\n    }").count()==1
        && n.matches("gl_Position=vp*vec4(p,1.);").count()>=1;
    eprintln!("SHADOW_RECT372 source_ok={ok} fs={f} vs={v} joints_x_unique=true");
    ok
}
#[derive(Clone,Copy,Debug)]
struct Bounds {lo:[f32;3],hi:[f32;3],indices:u32}
impl Bounds{
    const fn new()->Self{Self{lo:[f32::INFINITY;3],hi:[f32::NEG_INFINITY;3],indices:0}}
    fn add(&mut self,v:&interior::Vertex)->Option<()>{
        if !v[..3].iter().all(|f|f.is_finite() && f.abs()<=32.){return None;}
        for i in 0..3{self.lo[i]=self.lo[i].min(v[i]);self.hi[i]=self.hi[i].max(v[i]);}
        self.indices=self.indices.checked_add(1)?;
        Some(())
    }
}
pub(super) struct Chair{part:[Bounds;2]}
pub(super) fn certify(scene:&interior::Scene)->Option<Chair>{
    if !active() || !scene.exact_static280{return None;}
    let scan=(||{
        let end=usize::try_from(scene.opaque).ok()?;
        if end%3!=0 || scene.sections.last().is_none_or(|s|s.end<0 || s.end as usize!=end){return None;}
        let mut part=[Bounds::new();2];
        let mut checked=0usize;
        for tri in scene.indices.get(..end)?.chunks_exact(3){
            let vv=[scene.vertices.get(tri[0] as usize)?,scene.vertices.get(tri[1] as usize)?,scene.vertices.get(tri[2] as usize)?];
            let mut tag=[0i32;3];
            for (i,v) in vv.iter().enumerate(){
                let raw=v[12]; // bindingIds.y (layout: attrib4, byte44+4)
                if !raw.is_finite() || raw.abs()>65535.{return None;}
                tag[i]=(raw+0.5) as i32;
            }
            if tag.iter().any(|&t|t==1 || t==2) {
                // No mixed triangle or fractional alias is allowed in the
                // certified chair cohort. Include ALL opaque references,
                // even sections that will be culled by stock shadow draws.
                if tag[0]!=tag[1] || tag[1]!=tag[2] || !matches!(tag[0],1|2){return None;}
                let k=(tag[0]-1) as usize;
                for v in vv{
                    if v[12]!=tag[0] as f32{return None;}
                    part[k].add(v)?;
                }
            }
            checked+=3;
        }
        if checked!=end || part.iter().any(|b|b.indices==0 || (0..3).any(|i|b.lo[i]>b.hi[i])){return None;}
        // Raw donor expected to remain the office chair. This is a *looser*
        // sanity envelope only; actual loaded min/max above drive prediction.
        if part.iter().any(|b|b.lo[0]< -0.70 || b.hi[0] > 0.70 || b.lo[1]< -0.10 || b.hi[1]>1.55 ||
            b.lo[2]< -2.30 || b.hi[2] > -0.90){return None;}
        eprintln!("SHADOW_RECT372 mesh exact_static=true indexed={} chair={part:?}",checked);
        Some(Chair{part})
    })();
    if scan.is_none(){rejected("opaque indexed chair certificate failed");}
    scan
}

#[derive(Clone,Copy,Debug)]
pub(super) struct Rect{x:i32,y:i32,w:i32,h:i32}
impl Rect{
    fn contains(self,x:i32,y:i32)->bool{x>=self.x && x<self.x+self.w && y>=self.y && y<self.y+self.h}
    unsafe fn scissor(self,gl:&glow::Context){gl.scissor(self.x,self.y,self.w,self.h);}
}
impl Chair{
    pub(super) fn rectangle(&self,matrix:Mat4,old:[f32;3],new:[f32;3])->Option<Rect>{
        if old[0].to_bits()==new[0].to_bits() || old[2].to_bits()!=new[2].to_bits()
            || ![old[0],new[0]].iter().all(|v|v.is_finite() && (0.0..=0.5).contains(v))
            || !old[2].is_finite() || old[2].abs() > 0.5{return None;}
        let m=matrix.to_cols_array().map(f64::from);
        if !m.iter().all(|x|x.is_finite()){return None;}
        let mut lo=[f64::INFINITY;2];let mut hi=[f64::NEG_INFINITY;2];
        for (k,b) in self.part.iter().enumerate(){
            for joint in [old[0],new[0]]{
                for bits in 0..8{
                    let mut p=[0f64;4];p[3]=1.;
                    for j in 0..3 {p[j]=f64::from(if bits&(1<<j)==0{b.lo[j]}else{b.hi[j]});}
                    p[2]+=f64::from(joint);
                    if k==1{p[1]-=f64::from(old[2]);}
                    let q:[f64;4]=std::array::from_fn(|r| (0..4).map(|c|m[c*4+r]*p[c]).sum());
                    // No clipping against near/far, positive well-conditioned w.
                    // With w>=0.5, all input |components|<=4 and stock matrix
                    // coefficients bounded by 16, four f32 multiply/adds and
                    // translation round far below the outward eight-pixel pad.
                    if !q.iter().all(|v|v.is_finite()) || q[3] < 0.5 || q[2]<=-q[3]+0.05 || q[2]>=q[3]-0.05||
                        p.iter().any(|v|v.abs()>4.) || m.iter().any(|v|v.abs()>16.){return None;}
                    for i in 0..2{
                        let xy=(q[i]/q[3]*0.5+0.5)*f64::from(S);
                        lo[i]=lo[i].min(xy);hi[i]=hi[i].max(xy);
                    }
                }
            }
        }
        let lower=lo.map(|v|((v.floor() as i32)-8).clamp(0,S));
        let upper=hi.map(|v|((v.ceil() as i32)+8).clamp(0,S));
        let r=Rect{x:lower[0],y:lower[1],w:upper[0]-lower[0],h:upper[1]-lower[1]};
        if r.w<=0 || r.h<=0 || r.w*r.h>S*S/4{return None;}
        Some(r)
    }
}
fn need(ok:bool,why:&str)->Result<(),String>{if ok{Ok(())}else{Err(why.into())}}
unsafe fn err(gl:&glow::Context,at:&str)->Result<(),String>{
    let e=gl.get_error();if e==glow::NO_ERROR{Ok(())}else{Err(format!("{at}: GL error {e:#x}"))}
}
pub(super) unsafe fn depth24(gl:&glow::Context)->Result<(),String>{
    let q=|p|gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER,glow::DEPTH_ATTACHMENT,p);
    need(gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER)==glow::FRAMEBUFFER_COMPLETE &&
        gl.get_parameter_i32(glow::SAMPLE_BUFFERS)==0 && gl.get_parameter_i32(glow::SAMPLES)==0 &&
        q(glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE)==glow::TEXTURE as i32 &&
        q(glow::FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE)==24 &&
        q(glow::FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE)==glow::UNSIGNED_NORMALIZED as i32,
        "actual FBO is not single-sample normalized D24 texture")?;
    err(gl,"depth attachment proof")
}
pub(super) unsafe fn read_depth(gl:&glow::Context,fbo:glow::Framebuffer,size:i32)->Result<Vec<u32>,String>{
    read_depth_region(gl,fbo,0,0,size,size)
}
pub(super) unsafe fn read_depth_region(gl:&glow::Context,fbo:glow::Framebuffer,x:i32,y:i32,w:i32,h:i32)->Result<Vec<u32>,String>{
    let read=gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
    let pbo=gl.get_parameter_buffer(glow::PIXEL_PACK_BUFFER_BINDING);
    let pack:Vec<_>=PACK.iter().map(|&p|gl.get_parameter_i32(p)).collect();
    let mut vals=vec![0u32;(w*h) as usize];
    gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(fbo));
    gl.bind_buffer(glow::PIXEL_PACK_BUFFER,None);
    for &p in PACK{gl.pixel_store_i32(p,if p==glow::PACK_ALIGNMENT{4}else{0});}
    let bytes=std::slice::from_raw_parts_mut(vals.as_mut_ptr().cast::<u8>(),vals.len()*4);
    gl.read_pixels(x,y,w,h,glow::DEPTH_COMPONENT,glow::UNSIGNED_INT,glow::PixelPackData::Slice(Some(bytes)));
    let result=err(gl,"read D24 as normalized u32");
    for (&p,&v) in PACK.iter().zip(&pack){gl.pixel_store_i32(p,v);}
    gl.bind_buffer(glow::PIXEL_PACK_BUFFER,pbo);
    gl.bind_framebuffer(glow::READ_FRAMEBUFFER,read);
    let restored=err(gl,"restore D24 readback state");
    result?;restored?;
    Ok(vals)
}
#[derive(Clone,Copy)]
pub(super) struct Save{
    draw:Option<glow::Framebuffer>,read:Option<glow::Framebuffer>,texture:Option<glow::Texture>,
    scissor:[i32;4],view:[i32;4],program:Option<glow::Program>,vao:Option<glow::VertexArray>,
    active:u32,scissor_on:bool,offset_on:bool,
}
impl Save{
    pub(super) unsafe fn new(gl:&glow::Context)->Self{
        let(mut scissor,mut view)=([0;4],[0;4]);
        gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor);
        gl.get_parameter_i32_slice(glow::VIEWPORT,&mut view);
        Self{draw:gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING),
             read:gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING),
             texture:gl.get_parameter_texture(glow::TEXTURE_BINDING_2D),scissor,view,
             program:gl.get_parameter_program(glow::CURRENT_PROGRAM),vao:gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING),
             active:gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32,scissor_on:gl.is_enabled(glow::SCISSOR_TEST),offset_on:gl.is_enabled(glow::POLYGON_OFFSET_FILL)}
    }
    pub(super) unsafe fn restore(self,gl:&glow::Context){
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER,self.read);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,self.draw);
        gl.active_texture(self.active);gl.bind_texture(glow::TEXTURE_2D,self.texture);
        gl.use_program(self.program);gl.bind_vertex_array(self.vao);
        if self.scissor_on{gl.enable(glow::SCISSOR_TEST)}else{gl.disable(glow::SCISSOR_TEST)}
        if self.offset_on{gl.enable(glow::POLYGON_OFFSET_FILL)}else{gl.disable(glow::POLYGON_OFFSET_FILL)}
        gl.scissor(self.scissor[0],self.scissor[1],self.scissor[2],self.scissor[3]);
        gl.viewport(self.view[0],self.view[1],self.view[2],self.view[3]);
    }
}
pub(super) unsafe fn release(gl:&glow::Context,s:Shadow){gl.delete_framebuffer(s.fbo);gl.delete_texture(s.depth);}
pub(super) struct Trial{scratch:Shadow,old:Vec<u32>,rect:Rect,joints:[[f32;3];2],matrix:Mat4}
impl Trial{
    // Strictly private, identical prior D24 for each arm. Original scratch
    // remains the immutable old-depth source until the regular oracle runs.
    unsafe fn timed_private(&self,gl:&glow::Context,stock:&[u32],
                            draw_all:&mut impl FnMut())->Result<(),String>{
        let version=gl.version();
        need(!version.is_embedded && (version.major>3 || (version.major==3 && version.minor>=3)
             || gl.supported_extensions().contains("GL_ARB_timer_query")),"timestamp queries unavailable")?;
        let qbo=version.major>4 || (version.major==4 && version.minor>=4)
            || gl.supported_extensions().contains("GL_ARB_query_buffer_object");
        let qprior=if qbo {gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)} else {None};
        if qprior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
        let save=Save::new(gl);
        let created=Shadow::sized(gl,[A;2]);
        save.restore(gl);
        let work=match created {
            Ok(w)=>w,Err(e)=>{if qprior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,qprior);}return Err(e);}
        };
        let result=(||{
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(work.fbo));
            depth24(gl)?;
            gl.scissor(0,0,A,A);gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(self.scratch.fbo));
            // Two warmup cycles + four measured pairs per transition.
            // Reverse order every pair, alternating first arm across poses.
            let mut samples=Vec::new();
            for pair in 0..6 {
                let reverse=(pair+PASSES.load(Ordering::Relaxed))%2!=0;
                let order=if reverse {[true,false]}else{[false,true]};
                let mut ns=[0u64;2];
                for partial in order {
                    FULL.scissor(gl);
                    gl.blit_framebuffer(0,0,S,S,0,0,S,S,glow::DEPTH_BUFFER_BIT,glow::NEAREST);
                    err(gl,"timing restore immutable old D24")?;
                    need(read_depth(gl,work.fbo,S)?==self.old,"timing prior differs")?;
                    let a=gl.create_query()?;
                    let b=match gl.create_query(){Ok(q)=>q,Err(e)=>{gl.delete_query(a);return Err(e);}};
                    gl.query_counter(a,glow::TIMESTAMP);
                    (if partial{self.rect}else{FULL}).scissor(gl);
                    gl.clear(glow::DEPTH_BUFFER_BIT);
                    draw_all();
                    gl.query_counter(b,glow::TIMESTAMP);
                    let arm=(||{
                        let current=Save::new(gl);
                        need(current.draw==Some(work.fbo) && current.view==save.view
                            && current.program==save.program && current.vao==save.vao
                            && current.scissor_on && current.offset_on,"timed arm changed draw state")?;
                        let pixels=read_depth(gl,work.fbo,A)?;
                        let mut unequal=0u32;let mut escaped=0u32;
                        for y in 0..A {for x in 0..A {
                            let v=pixels[(y*A+x) as usize];
                            if x<S && y<S{
                                if v!=stock[(y*S+x) as usize]{unequal+=1;}
                            }else if v!=u32::MAX{escaped+=1;}
                        }}
                        need(unequal==0 && escaped==0,"timed arm differs from stock or escapes")?;
                        // Readback is AFTER the end timestamp; do not benchmark wall/CPU time.
                        let mut begin=0u64;let mut end=0u64;
                        gl.get_query_parameter_u64_with_offset(a,glow::QUERY_RESULT,&mut begin as *mut u64 as usize);
                        gl.get_query_parameter_u64_with_offset(b,glow::QUERY_RESULT,&mut end as *mut u64 as usize);
                        err(gl,"timing timestamp read")?;
                        end.checked_sub(begin).filter(|&x|x>0 && x<1_000_000_000)
                           .ok_or_else(||"invalid timestamp delta".to_string())
                    })();
                    gl.delete_query(a);gl.delete_query(b);
                    ns[partial as usize]=arm?;
                }
                if pair>=2 {samples.push((reverse,ns));}
            }
            for (reverse,ns) in samples{
                eprintln!("SHADOW_RECT372 TIMING_PRIVATE pair stock_first={} full_ns={} rect_ns={} all_casters=true full_tile_D24_exact=true stock_atlas_only=true",
                          !reverse,ns[0],ns[1]);
            }
            Ok(())
        })();
        save.restore(gl);
        release(gl,work);
        if qprior.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,qprior);}
        result.and(err(gl,"restore timing private state"))
    }

    pub(super) unsafe fn begin(gl:&glow::Context,atlas:&Shadow,rect:Rect,old:[f32;3],new:[f32;3],matrix:Mat4)->Result<Self,String>{
        err(gl,"before shadow rectangle proof")?;
        let mut range=[0f32;2];gl.get_parameter_f32_slice(glow::DEPTH_RANGE,&mut range);
        need(range==[0.,1.],"stock depth range not default")?;
        need(gl.is_enabled(glow::SCISSOR_TEST) && gl.is_enabled(glow::DEPTH_TEST)
            && gl.is_enabled(glow::POLYGON_OFFSET_FILL) && gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]
            && gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::LEQUAL as i32
            && !gl.is_enabled(glow::CULL_FACE) && !gl.is_enabled(glow::RASTERIZER_DISCARD)
            && gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING)==Some(atlas.fbo)
            && gl.get_parameter_f32(glow::POLYGON_OFFSET_FACTOR).to_bits()==1.45f32.to_bits()
            && gl.get_parameter_f32(glow::POLYGON_OFFSET_UNITS).to_bits()==3.0f32.to_bits()
            && gl.get_parameter_f32(glow::DEPTH_CLEAR_VALUE).to_bits()==1.0f32.to_bits()
            && gl.get_parameter_buffer(glow::PIXEL_UNPACK_BUFFER_BINDING).is_none(),
            "stock raster/depth state not witnessed")?;
        depth24(gl)?;
        let previous=read_depth(gl,atlas.fbo,S)?;
        let save=Save::new(gl);
        let scratch_result=Shadow::sized(gl,[A;2]);
        save.restore(gl);
        let scratch=scratch_result?;
        let result=(||{
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(scratch.fbo));
            depth24(gl)?;
            // Initialize *outside* tile to a known sentinel; never read
            // undefined data from stock's three currently disabled maps.
            gl.scissor(0,0,A,A);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(atlas.fbo));
            FULL.scissor(gl);
            gl.blit_framebuffer(0,0,S,S,0,0,S,S,glow::DEPTH_BUFFER_BIT,glow::NEAREST);
            err(gl,"copy exact old D24 tile")?;
            let copied=read_depth(gl,scratch.fbo,S)?;
            need(copied==previous,"old depth copy not exact")?;
            Ok(())
        })();
        save.restore(gl);
        let restored=err(gl,"restore old-copy stock state");
        if let Err(e)=result.and(restored){release(gl,scratch);return Err(e);}
        Ok(Self{scratch,old:previous,rect,joints:[old,new],matrix})
    }
    pub(super) unsafe fn finish(self,gl:&glow::Context,atlas:&Shadow,mut draw_all:impl FnMut())->Result<(),String>{
        // Stock full rebuild completed first. Preserve its actual atlas.
        let save=Save::new(gl);
        let result=(||{
            need(save.draw==Some(atlas.fbo) && save.scissor==[0,0,S,S] &&
                save.view==[0,0,S,S],"stock tile viewport/scissor changed")?;
            let stock=read_depth(gl,atlas.fbo,S)?;
            let mut changed=0u32;let mut outside=0u32;
            let(mut lo,mut hi)=([S,S],[-1,-1]);
            for (j,(&a,&b)) in self.old.iter().zip(&stock).enumerate(){
                if a==b{continue;}
                let x=(j as i32)%S;let y=(j as i32)/S;
                changed+=1;lo[0]=lo[0].min(x);lo[1]=lo[1].min(y);hi[0]=hi[0].max(x);hi[1]=hi[1].max(y);
                if !self.rect.contains(x,y){outside+=1;}
            }
            let mut matrix_bytes=Vec::with_capacity(64);
            for c in self.matrix.to_cols_array(){matrix_bytes.extend_from_slice(&c.to_bits().to_le_bytes());}
            let sha=format!("{:x}",Sha256::digest(&matrix_bytes));
            eprintln!("SHADOW_RECT372 oracle old={:?} new={:?} matrix={sha} rect={:?} area={} changed={changed} bbox={lo:?}..{hi:?} outside={outside}",
                self.joints[0],self.joints[1],self.rect,self.rect.w*self.rect.h);
            need(outside==0,"stock D24 difference outside predicted rectangle")?;
            if timing() && changed>0 {
                self.timed_private(gl,&stock,&mut draw_all)?;
            }
            // Nothing is optimized until these complete independent proofs.
            // Crucially this is the same viewport/projection/polygon offset and
            // original ALL caster stream, not just the moved chair.
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(self.scratch.fbo));
            self.rect.scissor(gl);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            draw_all();
            err(gl,"scratch original opaque draw")?;
            need(gl.get_parameter_program(glow::CURRENT_PROGRAM)==save.program &&
                gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING)==save.vao &&
                gl.is_enabled(glow::SCISSOR_TEST) && gl.is_enabled(glow::POLYGON_OFFSET_FILL),
                "stock caster sequence changed program/VAO/raster state")?;
            let scratch=read_depth(gl,self.scratch.fbo,A)?;
            let mut unequal=0u32;let mut escaped=0u32;
            for y in 0..A{
                for x in 0..A{
                    let value=scratch[(y*A+x) as usize];
                    if x<S && y<S{
                        if value!=stock[(y*S+x) as usize]{unequal+=1;}
                    }else if value!=u32::MAX{escaped+=1;}
                }
            }
            eprintln!("SHADOW_RECT372 verify all_casters=true old_copy_exact=true full_tile_pixels={} changed={changed} unequal={unequal} outside_tile_write={escaped} stock_output_only=true",S*S);
            need(unequal==0 && escaped==0,"scratch full-tile differs or write escaped")?;
            if changed>0{
                let n=PASSES.fetch_add(1,Ordering::AcqRel)+1;
                eprintln!("SHADOW_RECT372 positive_verified={n}");
            }
            Ok(())
        })();
        save.restore(gl);
        release(gl,self.scratch);
        let restore=err(gl,"restore shadow proof stock state");
        result.and(restore)
    }
}
