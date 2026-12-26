// 521 actual normal LEQUAL generic opaque alias. Private test-only admission
// until exact raster proof; ordinary application remains completely stock.
use super::{glow,HasContext,interior,coverage467};
use sha2::{Digest,Sha256};
use std::cell::{Cell,RefCell};
const A_LO:i32=7231869;const A_HI:i32=7403610;const B_LO:i32=6241893;const B_HI:i32=6527013;
const VSH:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
const FSH:&str="af680eed2c77a821dadbfbe449dd74f3708cd15c3b91fc82ab52d8ceeaeb54be";
const NEW:&str="a660e3530eb80f0bc0c0903b23e27fb08806801bdb32a4c3d8d0a04c06c07a87";
const SOURCE:&str=include_str!("domain521.glsl");
#[derive(Default)]
pub(super) struct Witness {pub ranges:Vec<(i32,i32)>,pub eligible:usize,pub failed:bool}
thread_local!{
 static PAIR:Cell<Option<(usize,glow::Program,glow::Program)>>=const{Cell::new(None)};
 static ACTIVE:Cell<bool>=const{Cell::new(false)};
 static SELECT:Cell<bool>=const{Cell::new(false)};static MANUAL_VERIFIED:Cell<bool>=const{Cell::new(false)};static MANUAL_DISABLED:Cell<bool>=const{Cell::new(false)};
 static WITNESS:RefCell<Witness>=RefCell::new(Witness::default());
}
pub(super) fn manual()->bool{super::ordinary478_guard::domain521_manual_allowed()}
pub(super) fn enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||if cfg!(test)&&std::env::var("OPENANI_OFFSCREEN513_EXPLICIT").as_deref()==Ok("actual-505"){
        matches!(std::env::var("OPENANI_PERF_DOMAIN521").as_deref(),Ok("proof"|"diagnostic-timing"))
    }else{std::env::var("OPENANI_PERF_DOMAIN521").as_deref()==Ok("manual")&&manual()})
}
fn quality()->bool{std::env::var("OPENANI_PERF_DOMAIN521").as_deref()==Ok("proof")}
pub(super) fn test_select(on:bool){SELECT.with(|v|v.set(on));}
pub(super) fn take_witness()->Witness{WITNESS.with(|v|std::mem::take(&mut *v.borrow_mut()))}
pub(super) fn overlaps(lo:i32,hi:i32)->bool{lo<A_HI&&hi>A_LO||lo<B_HI&&hi>B_LO}
fn sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn cert_a(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{
    if !enabled(){return false;}
    let result=(||->Result<(),String>{
        if !scene.exact_static280||fetch||weld!=0||scene.opaque!=8346141||v.len()!=2460392||i.len()!=9710217||spans.iter().any(|s|s.0<A_HI&&s.1>A_LO){return Err("actual loader/overlap guard".into());}
        for (id,a,b,w) in [(154,A_LO,7321428,32),(155,7321428,7355958,2),(156,7355958,7396506,7),(157,7396506,7399890,64),(158,7399890,A_HI,64)] {
            let sec=scene.sections.get(id).ok_or("section missing")?;
            if scene.sections[id-1].end!=a||sec.end!=b||sec.wing!=w||sec.nonbath435!=0||sec.soc361!=0||sec.variants!=u32::MAX{return Err("section guard".into());}
        }
        let ids=i.get(A_LO as usize..A_HI as usize).ok_or("actual EBO extent")?;
        let(mut eh,mut vh)=(Sha256::new(),Sha256::new());
        for tri in ids.chunks_exact(3){
            let mut first=None;
            for &id in tri{
                let x=v.get(id as usize).ok_or("actual VBO extent")?;
                if !x.iter().all(|a|a.is_finite()) || ![86.,103.,105.,108.].contains(&x[12]) || ![0,2,49,64].contains(&((x[11]+0.5) as i32)){return Err("binding domain".into());}
                let pair=(x[12].to_bits(),x[11].to_bits());
                if first.is_some_and(|y|y!=pair){return Err("mixed triangle".into());}first=Some(pair);
                eh.update(id.to_le_bytes());for a in x{vh.update(a.to_bits().to_le_bytes());}
            }
        }
        if format!("{:x}",eh.finalize())!="731f4e04d502e2d9a433a4c9bba0161495edb9cbcf2dd264d048f15f086c1f06"||
           format!("{:x}",vh.finalize())!="72e7d2944587f56d17f0048bbb48ec91fa37d0c2d56c94ff87c120f5c086207d"{return Err("actual ordered GPU arrays SHA drift".into());}
        Ok(())
    })();
    match result{Ok(())=>{eprintln!("DOMAIN521 A MESH PASS lo={A_LO} hi={A_HI} corners=171741 triangles=57247 parts=86,103,105,108 kinds=0,2,49,64 actual_upload_arrays=true");true}
    Err(e)=>{eprintln!("DOMAIN521 A REJECT mesh {e} stock_fallback=true");false}}
}
fn cert_b(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{
    if !enabled(){return false;}
    let result=(||->Result<(),String>{
        if !scene.exact_static280||fetch||weld!=0||scene.opaque!=8346141||v.len()!=2460392||i.len()!=9710217||spans.iter().any(|s|s.0<B_HI&&s.1>B_LO){return Err("actual loader/overlap guard".into());}
        for (id,a,b,w) in [(127,B_LO,6260943,2),(128,6260943,6336291,2),(129,6336291,6341703,2),(130,6341703,6368235,7),(131,6368235,6370827,7),(132,6370827,6391959,7),(133,6391959,6397719,2),(134,6397719,6416592,7),(135,6416592,6434094,2),(136,6434094,6438882,7),(137,6438882,6457599,2),(138,6457599,6459615,7),(139,6459615,6462699,7),(140,6462699,6473199,7),(141,6473199,6479187,2),(142,6479187,6484599,7),(143,6484599,6488619,7),(144,6488619,6492639,7),(145,6492639,6518127,2),(146,6518127,6525735,7),(147,6525735,B_HI,7)] {
            let sec=scene.sections.get(id).ok_or("section missing")?;
            if scene.sections[id-1].end!=a||sec.end!=b||sec.wing!=w||sec.nonbath435!=0||sec.soc361!=0||sec.variants!=u32::MAX{return Err("section guard".into());}
        }
        let ids=i.get(B_LO as usize..B_HI as usize).ok_or("actual EBO extent")?;
        let(mut eh,mut vh)=(Sha256::new(),Sha256::new());
        for tri in ids.chunks_exact(3){
            let mut first=None;
            for &id in tri{
                let x=v.get(id as usize).ok_or("actual VBO extent")?;
                if !x.iter().all(|a|a.is_finite()) || ![98.,99.,100.,102.].contains(&x[12]) || ![0,1,2,11,46,49,64].contains(&((x[11]+0.5) as i32)){return Err("binding domain".into());}
                let pair=(x[12].to_bits(),x[11].to_bits());
                if first.is_some_and(|y|y!=pair){return Err("mixed triangle".into());}first=Some(pair);
                eh.update(id.to_le_bytes());for a in x{vh.update(a.to_bits().to_le_bytes());}
            }
        }
        if format!("{:x}",eh.finalize())!="e36c4744e426f5b9ea8ea5dca37555ad03c165714d8b942aadca3580daa00bb1"||
           format!("{:x}",vh.finalize())!="7d78810175928e084d6834083b891fc83da4e998b51f6fe1ba0bf4b8638c65b0"{return Err("actual ordered GPU arrays SHA drift".into());}
        Ok(())
    })();
    match result{Ok(())=>{eprintln!("DOMAIN521 B MESH PASS lo={B_LO} hi={B_HI} corners=285120 triangles=95040 parts=98,99,100,102 kinds=0,1,2,11,46,49,64 actual_upload_arrays=true");true}
    Err(e)=>{eprintln!("DOMAIN521 B REJECT mesh {e} stock_fallback=true");false}}
}
pub(super) fn mesh_cert(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->bool{
    cert_a(scene,spans,v,i,fetch,weld) && cert_b(scene,spans,v,i,fetch,weld)
}
pub(super) fn eligible(lo:i32,hi:i32,key:(i32,i32),count:i32)->bool{
    key==(-1,-1)&&count==1&&lo%3==0&&hi%3==0&&lo<hi&&
       ((lo>=A_LO&&hi<=A_HI)||(lo>=B_LO&&hi<=B_HI))
}
unsafe fn link(gl:&glow::Context,v:&str,f:&str)->Result<glow::Program,String>{
    let p=gl.create_program()?;
    for(kind,src)in [(glow::VERTEX_SHADER,v),(glow::FRAGMENT_SHADER,f)]{
        let sh=match gl.create_shader(kind){Ok(s)=>s,Err(e)=>{gl.delete_program(p);return Err(e);}};
        gl.shader_source(sh,src);gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh){let e=gl.get_shader_info_log(sh);gl.delete_shader(sh);gl.delete_program(p);return Err(e);}
        gl.attach_shader(p,sh);gl.delete_shader(sh);
    }
    gl.link_program(p);if !gl.get_program_link_status(p){let e=gl.get_program_info_log(p);gl.delete_program(p);return Err(e);}Ok(p)
}
pub(super) unsafe fn install_exact(gl:&glow::Context,stock:glow::Program,v:&str,f:&str)->Option<glow::Program>{
    if !enabled()||sha(v)!=VSH||sha(f)!=FSH||sha(SOURCE)!=NEW{return None;}if manual(){let renderer=gl.get_parameter_string(glow::RENDERER);let vendor=gl.get_parameter_string(glow::VENDOR);if !matches!(renderer.as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||vendor!="NVIDIA Corporation"{eprintln!("DOMAIN522 native GPU mismatch stock fallback");return None;}}
    if PAIR.with(|x|x.get().is_some()){eprintln!("DOMAIN521 fallback already registered exact program");return None;}
    let p=match link(gl,v,SOURCE){Ok(p)=>p,Err(e)=>{eprintln!("DOMAIN521 fallback link {e}");return None;}};
    if let Err(e)=coverage467::register521(gl,stock,p){gl.delete_program(p);eprintln!("DOMAIN521 fallback typed registration {e}");return None;}
    PAIR.with(|x|x.set(Some((gl as *const _ as usize,stock,p))));MANUAL_VERIFIED.with(|v|v.set(false));MANUAL_DISABLED.with(|v|v.set(false));
    eprintln!("DOMAIN521 LINK exact=true stock={stock:?} candidate={p:?} vs={VSH} fs={FSH} candidate_fs={NEW} actual_cpu_mirror=true quality_pending=true");Some(p)
}
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){
    if let Some((ctx,s,p))=PAIR.with(|x|x.get()){
        if ctx==gl as *const _ as usize&&s==stock{PAIR.with(|x|x.set(None));coverage467::unregister521(gl,stock);gl.delete_program(p);}
    }
}
pub(super) struct Arm;
impl Drop for Arm{fn drop(&mut self){ACTIVE.with(|x|x.set(false));}}
pub(super) fn begin(cert:bool,allowed:bool)->Arm{
    if enabled(){WITNESS.with(|w|*w.borrow_mut()=Witness::default());ACTIVE.with(|x|x.set(cert&&allowed&&(manual()&&!MANUAL_DISABLED.with(|v|v.get())||SELECT.with(|s|s.get()))));}Arm
}
pub(super) unsafe fn issue(gl:&glow::Context,cert:bool,lo:i32,hi:i32,key:(i32,i32),count:i32,stock:glow::Program,write:bool)->bool{
    if !enabled()||!ACTIVE.with(|x|x.get())||!eligible(lo,hi,key,count){return false;}
    WITNESS.with(|w|w.borrow_mut().eligible+=1);
    let result=(||->Result<(),String>{
        let (ctx,s,p)=PAIR.with(|x|x.get()).ok_or("521 exact linked candidate missing")?;
        if !cert||ctx!=gl as *const _ as usize||s!=stock||!write||!coverage467::ready521(gl,stock,p)
            ||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock)||gl.get_parameter_i32(glow::DEPTH_FUNC)!=glow::LEQUAL as i32
            ||!gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]||!gl.is_enabled(glow::DEPTH_TEST)||gl.is_enabled(glow::BLEND)
            ||gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)!=[true;4]{return Err("521 actual LEQUAL generic stock state".into());}
        let verify=quality()||manual()&&!MANUAL_VERIFIED.with(|v|v.get());let uploaded=coverage467::flush521(gl,stock,p,verify)?;if verify&&manual(){MANUAL_VERIFIED.with(|v|v.set(true));}
        if gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock){return Err("521 mirror did not restore stock".into());}
        gl.use_program(Some(p));if gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(p){gl.use_program(Some(stock));return Err("521 candidate bind".into());}
        gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);gl.use_program(Some(stock));
        let failed=gl.get_error()!=glow::NO_ERROR||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock);
        WITNESS.with(|w|{let mut w=w.borrow_mut();w.ranges.push((lo,hi));w.failed|=failed;});if failed&&manual(){MANUAL_DISABLED.with(|v|v.set(true));ACTIVE.with(|v|v.set(false));eprintln!("DOMAIN522 candidate disabled after actual draw error; subsequent frames stock");}
        if !manual(){eprintln!("DOMAIN521 ISSUE range={lo}..{hi} dirty_uploaded={uploaded} exact_logical_issue=true LEQUAL=true depth_write=true unblended=true no_double_draw=true");}else{static PAID:std::sync::OnceLock<()>=std::sync::OnceLock::new();PAID.get_or_init(||eprintln!("DOMAIN522 MANUAL actual normal issue range={lo}..{hi} first_typed_verify={verify} raster_quality_pending=true"));}
        Ok(())
    })();
    match result{Ok(())=>true,Err(e)=>{WITNESS.with(|w|w.borrow_mut().failed=true);ACTIVE.with(|v|v.set(false));if !manual(){eprintln!("DOMAIN521 fallback stock {e}");}else{MANUAL_DISABLED.with(|v|v.set(true));static FALLBACK:std::sync::OnceLock<()>=std::sync::OnceLock::new();FALLBACK.get_or_init(||eprintln!("DOMAIN522 manual stock fallback {e}"));}false}}
}