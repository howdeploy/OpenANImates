//! QA-only overdraw witness. No new draw ordering or scene writes.
//! GL_SAMPLES_PASSED original draw vs same-frame final-depth replay, NOT FS invocations.
use super::{glow,HasContext};
use std::{cell::RefCell,ffi::c_void,collections::{HashMap,BTreeMap}};
use sha2::{Digest,Sha256};

const RANGES:[(i32,i32,&str);2]=[(385428,397836,"tile57"),(7767783,7944387,"bath_dynamic")];
const MAX_PAIRS:usize=8;
const MAX_PENDING:usize=16;
const CAPS:&[u32]=&[glow::DEPTH_TEST,glow::MULTISAMPLE,glow::SAMPLE_ALPHA_TO_COVERAGE,
  glow::SAMPLE_COVERAGE,glow::SAMPLE_MASK,glow::BLEND,glow::CULL_FACE,glow::STENCIL_TEST,
  glow::POLYGON_OFFSET_FILL,glow::RASTERIZER_DISCARD,glow::COLOR_LOGIC_OP,glow::SCISSOR_TEST,glow::DEPTH_CLAMP];
const MUTABLE_INT:&[&str]=&["southStage","pieceBase"]; // exact mutation audit of draw_opaque
const FIXED_INT:&[&str]=&["shadowPass","livingDepthOnly","bathMirrorMode","exactLiquidId127"];
#[link(name="opengl32")]
unsafe extern "system"{fn wglGetProcAddress(name:*const u8)->*const c_void;}
unsafe fn proc(n:&[u8])->Result<*const c_void,String>{
  if n.last()!=Some(&0){return Err("non-terminated native GL symbol".into());}
  let p=wglGetProcAddress(n.as_ptr());
  if p as usize<=3 || p as usize==usize::MAX{Err(format!("missing {}",String::from_utf8_lossy(n)))}else{Ok(p)}
}
fn req(b:bool,s:&str)->Result<(),String>{if b{Ok(())}else{Err(s.into())}}
unsafe fn noerr(gl:&glow::Context,s:&str)->Result<(),String>{
  let e=gl.get_error();if e==glow::NO_ERROR{Ok(())}else{Err(format!("{s} GL error {e:#x}"))}
}
fn enabled()->bool{
  static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
  *ON.get_or_init(||std::env::var("OPENANI_QA_REPLAY371").as_deref()==Ok("1")
    && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
    && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
    && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")
    && super::super::super::small346()
    && ["OPENANI_QA_DRAW306","OPENANI_QA_DRAW_STATS367","OPENANI_QA_LATE_DOMAINS367",
         "OPENANI_PERF_ASYNC_SPECIALISTS357","OPENANI_QA_PROGRAM_CACHE335","OPENANI_QA_PROG_CACHE335",
         "OPENANI_QA_WC_TABLE371","OPENANI_WC_RADIUS_PACKED","OPENANI_QA_LIGHT_SUPPORT369",
         "OPENANI_QA_FAMILY369","OPENANI_QA_LIGHT_FAMILY369","OPENANI_QA_RECEIVER_FAMILY369",
         "OPENANI_QA_TILE_REGION365","OPENANI_QA_BATH_ZONE364","OPENANI_QA_BATH_ASSEMBLY351"]
      .iter().all(|k|std::env::var_os(*k).is_none())
    && super::wc_table371_mode()==0 && super::light_support369_mode()==0 && super::tile_region365_mode()==0)
}
unsafe fn current_queries_clear(gl:&glow::Context)->Result<(),String>{
  let f:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetQueryiv\0")?);
  let mut v=-1;f(glow::SAMPLES_PASSED,glow::CURRENT_QUERY,&mut v);req(v==0,"SAMPLES_PASSED already active")?;
  let mut v=-1;f(glow::ANY_SAMPLES_PASSED,glow::CURRENT_QUERY,&mut v);req(v==0,"ANY_SAMPLES_PASSED already active")?;
  let ver=gl.version();
  if ver.major>4 || ver.major==4 && ver.minor>=3 || gl.supported_extensions().contains("GL_ARB_ES3_compatibility"){
    let mut v=-1;f(glow::ANY_SAMPLES_PASSED_CONSERVATIVE,glow::CURRENT_QUERY,&mut v);req(v==0,"conservative query already active")?;
  }
  let mut bits=0;f(glow::SAMPLES_PASSED,glow::QUERY_COUNTER_BITS,&mut bits);
  req(bits>=32,"insufficient samples query counter bits")?;
  noerr(gl,"query availability/state")?;
  Ok(())
}
unsafe fn qbo_free(gl:&glow::Context)->bool{
  let v=gl.version();
  !(v.major>4 || v.major==4 && v.minor>=4 || gl.supported_extensions().contains("GL_ARB_query_buffer_object"))
      || gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING).is_none()
}
// Actual attached shader sources of the linked program, not an archival GLSL file.
// program_wc_raw attaches the shaders then flags them for deletion, so their
// sources remain accessible until the program is deleted. No cached program
// binaries or async relinking allowed by mode guard; fail if source unavailable.
#[derive(Clone,Debug,PartialEq,Eq)]
struct Cert{vs:String,fs:String}
fn safe_source(src:&str)->bool{
  // Conservative deny-list of shader side effects, depth/coverage export and
  // force-early (the prepassed group must not deposit depth from a discard).
  // Comments can false-positive and cause safe rejection, never allow a write.
  // Ignore GLSL comments only; this is not a semantic validator for arbitrary
  // extensions. Source provenance exact native known renderer is required.
  let bytes=src.as_bytes();let mut clean=Vec::with_capacity(bytes.len());let mut i=0;
  while i<bytes.len(){
    if bytes[i..].starts_with(b"//"){while i<bytes.len() && bytes[i]!=b'\n'{i+=1;}clean.push(b' ');}
    else if bytes[i..].starts_with(b"/*"){
      i+=2;while i+1<bytes.len() && !bytes[i..].starts_with(b"*/"){i+=1;}
      if i+1>=bytes.len(){return false;}i+=2;clean.push(b' ');
    }else{clean.push(bytes[i]);i+=1;}
  }
  let Ok(clean)=std::str::from_utf8(&clean)else{return false;};
  !clean.split(|c:char|!(c.is_ascii_alphanumeric()||c=='_')).any(|t|
    matches!(t,"gl_FragDepth"|"gl_FragDepthEXT"|"gl_SampleMask"|"gl_SampleMaskARB"|
      "imageStore"|"buffer"|"coherent"|"writeonly"|"memoryBarrier"|"barrier"|
      "early_fragment_tests"|"subroutine"|"transform_feedback"|"xfb_buffer") ||
      t.starts_with("atomic") || t.starts_with("imageAtomic") || t.starts_with("memoryBarrier") ||
      t.starts_with("gl_FragDepth") || t.starts_with("gl_SampleMask") && t!="gl_SampleMaskIn")
}
unsafe fn cert(gl:&glow::Context,p:glow::Program)->Result<Cert,String>{
  let attached:unsafe extern "system" fn(u32,i32,*mut i32,*mut u32)=std::mem::transmute(proc(b"glGetAttachedShaders\0")?);
  let param:unsafe extern "system" fn(u32,u32,*mut i32)=std::mem::transmute(proc(b"glGetShaderiv\0")?);
  let source:unsafe extern "system" fn(u32,i32,*mut i32,*mut u8)=std::mem::transmute(proc(b"glGetShaderSource\0")?);
  let mut ids=[0u32;4];let mut n=0;
  attached(p.0.get(),ids.len() as i32,&mut n,ids.as_mut_ptr());req(n==2,"not a linked VS+FS pair with source")?;
  let mut vs=None;let mut fs=None;
  for id in &ids[..2]{
    let mut kind=0;let mut len=0;param(*id,glow::SHADER_TYPE,&mut kind);param(*id,glow::SHADER_SOURCE_LENGTH,&mut len);
    req(len>1 && len<2_000_000,"shader source missing/oversized")?;
    let mut b=vec![0u8;len as usize];let mut written=0;
    source(*id,len,&mut written,b.as_mut_ptr());
    req(written>0 && written<len,"invalid source read length")?;
    b.truncate(written as usize);let text=std::str::from_utf8(&b).map_err(|e|e.to_string())?;
    req(safe_source(text),"attached shader uses/mentions excluded writes or forced coverage")?;
    let hash=format!("{:x}",Sha256::digest(&b));
    match kind as u32{glow::VERTEX_SHADER=>vs=Some(hash),glow::FRAGMENT_SHADER=>fs=Some(hash),_=>return Err("unexpected linked stage".into())}
  }
  noerr(gl,"attached source proof")?;
  Ok(Cert{vs:vs.ok_or("missing VS")?,fs:fs.ok_or("missing FS")?})
}

#[derive(Clone,Debug,PartialEq,Eq)]
struct State{
  fbo:Option<glow::Framebuffer>,read:Option<glow::Framebuffer>,vao:Option<glow::VertexArray>,
  ebo:Option<glow::Buffer>,viewport:[i32;4],scissor:[i32;4],range:[u32;2],
  caps:Vec<bool>,samples:i32,depth_func:i32,unit:u32,
  tex:Vec<(Option<glow::Texture>,Option<glow::Texture>,Option<glow::Texture>,Option<glow::Sampler>)>,
}
impl State{
  unsafe fn get(gl:&glow::Context)->Result<Self,String>{
    let mut viewport=[0;4];let mut scissor=[0;4];let mut depth_range=[0f32;2];
    gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
    gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor);
    gl.get_parameter_f32_slice(glow::DEPTH_RANGE,&mut depth_range);
    let caps=CAPS.iter().map(|&c|gl.is_enabled(c)).collect::<Vec<_>>();
    // Require exact current non-blended, unclipped MSAA2 ordinary render state.
    req(gl.is_enabled(glow::DEPTH_TEST) && gl.is_enabled(glow::MULTISAMPLE)
      && ![glow::SAMPLE_ALPHA_TO_COVERAGE,glow::SAMPLE_COVERAGE,glow::SAMPLE_MASK,glow::BLEND,
           glow::CULL_FACE,glow::STENCIL_TEST,glow::POLYGON_OFFSET_FILL,glow::RASTERIZER_DISCARD,glow::COLOR_LOGIC_OP]
         .iter().any(|&c|gl.is_enabled(c)),"unsupported opaque GL state")?;
    let samples=gl.get_parameter_i32(glow::SAMPLES);let depth_func=gl.get_parameter_i32(glow::DEPTH_FUNC);
    req(viewport==[0,0,1920,1080] && samples==2 && depth_func==glow::LEQUAL as i32,"wrong viewport/sample/depth function")?;
    let clip=gl.get_parameter_i32(glow::MAX_CLIP_DISTANCES).max(0);
    req(!(0..clip).any(|i|gl.is_enabled(glow::CLIP_DISTANCE0+i as u32)),"clip distances active")?;
    // Driver 621.47 confirmed core writes only first POLYGON_MODE value.
    let sentinel=i32::MIN+0x345;
    let mut poly=[sentinel;2];gl.get_parameter_i32_slice(glow::POLYGON_MODE,&mut poly);
    let core=gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK)&glow::CONTEXT_CORE_PROFILE_BIT as i32!=0;
    req(poly[0]==glow::FILL as i32 && (poly[1]==glow::FILL as i32 || core && poly[1]==sentinel),"nonfill/ambiguous polygon mode")?;
    let v=gl.version();
    if v.major>=4 || gl.supported_extensions().contains("GL_ARB_transform_feedback2"){
       req(gl.get_parameter_i32(glow::TRANSFORM_FEEDBACK_ACTIVE)==0,"transform feedback active")?;
    }
    req(gl.get_parameter_i32(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS)>=17,"not enough texture units")?;
    let unit=gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
    // Actual render.rs main textures use units 0..16; draw_opaque contains no
    // texture/sampler mutation (apply script verifies that source invariant).
    let tex=(0u32..17).map(|i|{
      gl.active_texture(glow::TEXTURE0+i);
      (gl.get_parameter_texture(glow::TEXTURE_BINDING_2D),
       gl.get_parameter_texture(glow::TEXTURE_BINDING_2D_ARRAY),
       gl.get_parameter_texture(glow::TEXTURE_BINDING_BUFFER),
       gl.get_parameter_sampler(glow::SAMPLER_BINDING))
    }).collect();
    gl.active_texture(unit);
    let result=Self{fbo:gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING),
      read:gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING),vao:gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING),
      ebo:gl.get_parameter_buffer(glow::ELEMENT_ARRAY_BUFFER_BINDING),viewport,scissor,
      range:depth_range.map(f32::to_bits),caps,samples,depth_func,unit,tex};
    req(result.fbo.is_some() && result.vao.is_some() && result.ebo.is_some(),"missing actual draw bindings")?;
    noerr(gl,"opaque state snapshot")?;Ok(result)
  }
}
unsafe fn ui(gl:&glow::Context,p:glow::Program,n:&str)->Option<i32>{
  gl.get_uniform_location(p,n).map(|loc|{let mut x=[0];gl.get_uniform_i32(p,&loc,&mut x);x[0]})
}
unsafe fn uf(gl:&glow::Context,p:glow::Program,n:&str)->Option<u32>{
  gl.get_uniform_location(p,n).map(|loc|{let mut x=[0.0];gl.get_uniform_f32(p,&loc,&mut x);x[0].to_bits()})
}
unsafe fn uiset(gl:&glow::Context,p:glow::Program,n:&str,val:Option<i32>){
  if let Some(v)=val{gl.uniform_1_i32(gl.get_uniform_location(p,n).as_ref(),v)}
}
#[derive(Debug)]
struct Packet{
  lo:i32,hi:i32,name:&'static str,key:(i32,i32),program:glow::Program,
  cert:Cert,state:State,early_mask:bool,early:Option<glow::Query>,
  fixed:Vec<Option<i32>>,mutable:Vec<Option<i32>>,card:Option<u32>,
}
struct Pending{frame:u32,packet:Packet,late:glow::Query}
struct Frame{n:u32,snapshot:bool,packets:Vec<Packet>,invalid:[bool;2]}
#[derive(Default)]
struct Probe{frame:u32,current:Option<Frame>,pending:Vec<Pending>,certs:HashMap<glow::Program,Cert>,
    results:BTreeMap<&'static str,Vec<(u64,u64)>>,attempts:u32,done:bool,snapshot_done:bool,active_query:bool}
thread_local!{static PROBE:RefCell<Probe>=RefCell::new(Probe::default());}
impl Probe{
  unsafe fn poll(&mut self,gl:&glow::Context){
    if !qbo_free(gl){eprintln!("REPLAY371_REJECT query buffer bound; never retrieve results");return;}
    let Ok(p)=proc(b"glGetQueryObjectui64v\0")else{eprintln!("REPLAY371_REJECT no 64-bit result getter");return;};
    let get:unsafe extern "system" fn(u32,u32,*mut u64)=std::mem::transmute(p);
    let mut i=0;
    while i<self.pending.len(){
      let x=&self.pending[i];let early=x.packet.early.unwrap();
      if gl.get_query_parameter_u32(early,glow::QUERY_RESULT_AVAILABLE)==0
         || gl.get_query_parameter_u32(x.late,glow::QUERY_RESULT_AVAILABLE)==0 {i+=1;continue;}
      let x=self.pending.swap_remove(i);
      let(mut a,mut b)=(0u64,0u64);
      get(early.0.get(),glow::QUERY_RESULT,&mut a);get(x.late.0.get(),glow::QUERY_RESULT,&mut b);
      gl.delete_query(early);gl.delete_query(x.late);
      if let Err(e)=noerr(gl,"nonblocking result read"){eprintln!("REPLAY371_REJECT {e}");continue;}
      if b>a {eprintln!("REPLAY371_REJECT late greater than early target={} frame={} early={a} late={b}",x.packet.name,x.frame);continue;}
      let arr=self.results.entry(x.packet.name).or_default();
      if arr.len()<MAX_PAIRS{
        arr.push((a,b));
        eprintln!("REPLAY371_PAIR target={} frame={} lo={} hi={} key={:?} program={} VS={} FS={} original_depth_write={} early={a} late={b} difference={} nonblocking=true",
          x.packet.name,x.frame,x.packet.lo,x.packet.hi,x.packet.key,x.packet.program.0,x.packet.cert.vs,x.packet.cert.fs,x.packet.early_mask,a-b);
      }
    }
    if !self.done && self.pending.is_empty() &&
      (RANGES.iter().all(|&(_,_,n)|self.results.get(n).map_or(0,Vec::len)>=MAX_PAIRS) || self.attempts>=24) {
      self.done=true;
      for &(_,_,n) in &RANGES{
        let rows=self.results.get(n).map(Vec::as_slice).unwrap_or(&[]);
        if rows.is_empty(){eprintln!("REPLAY371_TARGET target={n} pairs=0 unavailable=true");continue;}
        let m=rows.len();
        let mut deltas=rows.iter().map(|(a,b)|a-b).collect::<Vec<_>>();deltas.sort_unstable();
        let (sum_a,sum_b)=rows.iter().fold((0u64,0u64),|(a,b),(x,y)|(a+x,b+y));
        eprintln!("REPLAY371_TARGET target={n} pairs={m} early_sum={sum_a} late_sum={sum_b} median_difference={} available=true",deltas[m/2]);
      }
      eprintln!("REPLAY371_COMPLETE attempts={} dynamic_pairs={} tile_pairs={} timing_invalid=true",
        self.attempts,self.results.get("bath_dynamic").map_or(0,Vec::len),self.results.get("tile57").map_or(0,Vec::len));
    }
  }
  unsafe fn packet(&mut self,gl:&glow::Context,lo:i32,hi:i32,key:(i32,i32),name:&'static str,snapshot:bool)->Result<Packet,String>{
    let state=State::get(gl)?;let p=gl.get_parameter_program(glow::CURRENT_PROGRAM).ok_or("no linked program")?;
    let proof=if let Some(c)=self.certs.get(&p){c.clone()}else{
       let c=cert(gl,p)?;self.certs.insert(p,c.clone());c
    };
    let fixed=FIXED_INT.iter().map(|n|ui(gl,p,n)).collect::<Vec<_>>();
    let mutable=MUTABLE_INT.iter().map(|n|ui(gl,p,n)).collect::<Vec<_>>();
    let card=uf(gl,p,"cardRadius");
    // Stock bath_mirror::draw leaves mode=2 on the BASE main-eye program
    // after rendering its mirror textures (bath_mirror.rs:435).
    // Ordinary specialists are independently uploaded with mode=0.
    // Reflection rendering uses modes 1/3, never accepted here.
    let mirror_ok=if key==(-1,-1) {fixed[2]==Some(2)}
      else {fixed[2].is_none() || fixed[2]==Some(0)};
    if !fixed[..2].iter().all(|v|v.is_none() || *v==Some(0))
      || !mirror_ok || !(fixed[3].is_none() || fixed[3]==Some(-1))
      || !(card.is_none() || card==Some(0.0f32.to_bits())) {
       return Err(format!("nonordinary shader uniform state key={key:?} program={} shadowPass={:?} livingDepthOnly={:?} bathMirrorMode={:?} exactLiquidId127={:?} cardRadius_bits={card:?}",
         p.0.get(),fixed[0],fixed[1],fixed[2],fixed[3]));
    }
    eprintln!("REPLAY371_ORDINARY_STATE target={name} key={key:?} program={} shadowPass={:?} livingDepthOnly={:?} bathMirrorMode={:?} exactLiquidId127={:?} cardRadius_bits={card:?}",
      p.0.get(),fixed[0],fixed[1],fixed[2],fixed[3]);
    let early_mask=gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0];
    req(gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)==[true;4],"ordinary color writes not full")?;
    noerr(gl,"early packet state")?;
    let early=if snapshot {None}else{current_queries_clear(gl)?;Some(gl.create_query()?)};
    Ok(Packet{lo,hi,name,key,program:p,cert:proof,state,early_mask,early,fixed,mutable,card})
  }
}

// Called once before the ordinary main color draw, after the verified 367 prefix.
// A is replay flag off, B same mode=on plus replay. Query run may have phase277
// timestamps/invocation counters but those timing values are not used.
pub(super) unsafe fn begin_frame(gl:&glow::Context,allowed:bool,actual:(u32,u32),mode:u8,
    eye:[f32;3],vp:[f32;16],access:[f32;4]){
  const EYE:[u32;3]=[1084437300,1070218609,1086261822];
  const VP:[u32;16]=[3209624749,1040341814,1052082756,1052074085,0,1069571779,3194514323,3194503220,
    1050781081,1051126648,1063807882,1063796779,1074743181,3231648559,3235778691,3235621336];
  let exact_hold=eye.map(f32::to_bits)==EYE && vp.map(f32::to_bits)==VP
     && access.iter().all(|v|v.to_bits()==0);
  if !enabled(){return;}
  PROBE.with(|cell|{
    let mut p=cell.borrow_mut();p.poll(gl);p.frame+=1;
    if !allowed || mode!=2 || actual.0==0 || actual.1!=176604 || !exact_hold {
      if p.frame%120==1 {eprintln!("REPLAY371_NOT_READY mode={mode} allowed={allowed} exact_hold={exact_hold} draws={} indices={}",actual.0,actual.1);}
      return;
    }
    let snapshot=super::REQUEST346.load(std::sync::atomic::Ordering::Relaxed) && !p.snapshot_done;
    if !snapshot && (p.done || p.attempts>=24 || p.pending.len()+RANGES.len()>MAX_PENDING || p.frame%6!=0){return;}
    if p.current.is_some() || p.active_query {eprintln!("REPLAY371_REJECT stale active frame");return;}
    if !snapshot{p.attempts+=1;}
    let n=p.frame;p.current=Some(Frame{n,snapshot,packets:Vec::new(),invalid:[false;2]});
  });
}

// Hook around the unmodified ordinary actual glDrawElements call. No range slicing.
pub(super) unsafe fn before_issue(gl:&glow::Context,lo:i32,hi:i32,key:(i32,i32),count:i32)->bool{
  if !enabled(){return false;}
  PROBE.with(|cell|{
    let mut p=cell.borrow_mut();
    let Some(target)=RANGES.iter().position(|&(a,b,_)|lo<b && hi>a) else{return false;};
    let (a,b,name)=RANGES[target];
    let Some(f)=p.current.as_ref()else{return false;};
    let snapshot=f.snapshot;
    if f.invalid[target]{return false;}
    if (lo,hi)!=(a,b) || count!=1 || key==(-3,-3) || key==(-4,-4) || f.packets.iter().any(|x|x.name==name){
      eprintln!("REPLAY371_SPLIT_OR_NONEXACT target={name} actual={lo}..{hi} instances={count} key={key:?}");
      p.current.as_mut().unwrap().invalid[target]=true;return false;
    }
    if !snapshot && p.results.get(name).map_or(0,Vec::len)+p.pending.iter().filter(|q|q.packet.name==name).count()>=MAX_PAIRS{return false;}
    match p.packet(gl,lo,hi,key,name,snapshot){
      Ok(packet)=>{
        let q=packet.early; p.current.as_mut().unwrap().packets.push(packet);
        if let Some(q)=q {gl.begin_query(glow::SAMPLES_PASSED,q);p.active_query=true;true}else{false}
      }
      Err(e)=>{eprintln!("REPLAY371_REJECT_EARLY target={name} {e}");p.current.as_mut().unwrap().invalid[target]=true;false}
    }
  })
}
pub(super) unsafe fn after_issue(gl:&glow::Context,started:bool){
  if !started{return;}
  gl.end_query(glow::SAMPLES_PASSED);
  PROBE.with(|p|p.borrow_mut().active_query=false);
}

unsafe fn late(gl:&glow::Context,packet:&Packet,snapshot:bool)->Result<Option<glow::Query>,String>{
  let current=State::get(gl)?;
  req(current==packet.state,"GL draw bindings/state changed before final depth replay")?;
  let original_program=gl.get_parameter_program(glow::CURRENT_PROGRAM);
  let color=gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
  let depth=gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0];
  let fixed=FIXED_INT.iter().map(|n|ui(gl,packet.program,n)).collect::<Vec<_>>();
  let previous_mut=MUTABLE_INT.iter().map(|n|ui(gl,packet.program,n)).collect::<Vec<_>>();
  req(fixed==packet.fixed && uf(gl,packet.program,"cardRadius")==packet.card,"ordinary fixed uniform changed")?;
  let query=if snapshot {None}else{current_queries_clear(gl)?;Some(gl.create_query()?)};
  // All subsequent state changes are restored before any errors are reported.
  gl.use_program(Some(packet.program));
  for (i,n) in MUTABLE_INT.iter().enumerate(){if previous_mut[i]!=packet.mutable[i]{uiset(gl,packet.program,n,packet.mutable[i]);}}
  gl.color_mask_draw_buffer(0,false,false,false,false);gl.depth_mask(false);
  if let Some(q)=query{gl.begin_query(glow::SAMPLES_PASSED,q);}
  gl.draw_elements(glow::TRIANGLES,packet.hi-packet.lo,glow::UNSIGNED_INT,packet.lo*4);
  if query.is_some(){gl.end_query(glow::SAMPLES_PASSED);}
  for (i,n) in MUTABLE_INT.iter().enumerate(){if previous_mut[i]!=packet.mutable[i]{uiset(gl,packet.program,n,previous_mut[i]);}}
  gl.color_mask_draw_buffer(0,color[0],color[1],color[2],color[3]);gl.depth_mask(depth);gl.use_program(original_program);
  if let Err(e)=noerr(gl,"late read-only draw and restore"){
    if let Some(q)=query{gl.delete_query(q);}return Err(e);
  }
  Ok(query)
}
pub(super) unsafe fn finish_frame(gl:&glow::Context){
  if !enabled(){return;}
  PROBE.with(|cell|{
    let mut p=cell.borrow_mut();
    let Some(f)=p.current.take()else{return;};
    let mut snaps=Vec::new();
    if p.active_query {eprintln!("REPLAY371_REJECT unexpectedly active query");return;}
    for packet in f.packets{
      let ix=RANGES.iter().position(|&(_,_,n)|n==packet.name).unwrap();
      if f.invalid[ix]{if let Some(q)=packet.early{gl.delete_query(q)}continue;}
      match late(gl,&packet,f.snapshot){
        Ok(Some(q))=>p.pending.push(Pending{frame:f.n,packet,late:q}),
        Ok(None)=>{snaps.push(packet.name);eprintln!("REPLAY371_SNAPSHOT target={} lo={} hi={} program={} writes=false",packet.name,packet.lo,packet.hi,packet.program.0);}
        Err(e)=>{eprintln!("REPLAY371_REJECT_LATE target={} {e}",packet.name);if let Some(q)=packet.early{gl.delete_query(q);}}
      }
    }
    if f.snapshot {
      p.snapshot_done=true;
      eprintln!("REPLAY371_SNAPSHOT_COMPLETE targets={snaps:?} writes=false before_sample_proof=true");
    }
  });
}

