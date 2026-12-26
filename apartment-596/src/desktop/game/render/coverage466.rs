// Source-only candidate component, not wired or compiled.
// Keep exact final VS; remove only the externally visible color output.
// GLSL compiler can remove dead material/color work while retaining discard.
use super::{glow,HasContext};

pub(super) fn coverage_source466(fs:&str)->Result<String,String>{
    const OUT:&str="out vec4 result;";
    if fs.lines().filter(|l|l.trim()==OUT).count()!=1 || fs.match_indices(OUT).count()!=1{
        return Err("coverage466 unexpected final color declaration".into());
    }
    // Conservative source gate; caller must ALSO require source_ok462.
    // Original discard/returns, branches, texture derivatives untouched.
    for token in ["gl_FragDepth","gl_FragColor","gl_FragData","gl_SampleMask","imageStore","imageAtomic","atomicCounter","atomicAdd","atomicMin","atomicMax","atomicAnd","atomicOr","atomicXor","atomicExchange","atomicCompSwap","memoryBarrier","barrier(","buffer ","subroutine ","coherent ","volatile ","restrict ","layout(location","layout (location"]{
        if fs.contains(token){return Err(format!("coverage466 unsupported source token {token}"));}
    }
    // Reject any other top-level fragment output (function out parameters are
    // legal within a declaration, but a standalone extra output is not).
    for l in fs.lines(){
        let t=l.trim();
        if (t.starts_with("out ")||t.starts_with("flat out ")||t.starts_with("smooth out ")||t.starts_with("noperspective out ")||t.starts_with("centroid out ")||t.starts_with("sample out "))&&t!=OUT{
            return Err(format!("coverage466 unknown output {t}"));
        }
    }
    let result=fs.replacen(OUT,"vec4 result;",1);
    // Strict string round trip: no semantic source edits besides output storage.
    if result.replacen("vec4 result;",OUT,1)!=fs{return Err("coverage466 source round-trip failed".into());}
    Ok(result)
}
#[derive(Clone)]
struct Element466{
    name:String,ty:u32,src:glow::UniformLocation,dst:glow::UniformLocation,
}
pub(super) struct Coverage466{
    pub stock:glow::Program,pub depth:glow::Program,values:Vec<Element466>,
}
impl Coverage466{
    // Exact private QA cache only. Returning an error for a requested but unsafe route
    // prevents an accidental write to an ordinary/user PreviewProgramCache356.
    fn private_cache_mode466c()->Result<Option<&'static str>,String>{
        if super::ordinary478_guard::warm_requested(){return Ok(Some("warm"));}
        let Ok(mode)=std::env::var("OPENANI_PERF_COVERAGE466C_CACHE")else{return Ok(None);};
        let mode=match mode.as_str(){"seed"=>"seed","warm"=>"warm",_=>return Err("coverage466c invalid cache mode".into())};
        if !super::async_cache358_on() ||
            std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()!=Ok("1") ||
            std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()!=Ok("1") ||
            !matches!((mode,std::env::var("OPENANI_PERF_ORACLE462").as_deref()),("seed",Ok("quality"))|("warm",Ok("quality"|"timing"))) ||
            !std::env::args_os().any(|a|a=="--game-room"){
            return Err("coverage466c missing private QA guard".into());
        }
        let exe=std::env::current_exe().and_then(|p|p.canonicalize()).map_err(|e|e.to_string())?;
        let slot=exe.parent().ok_or("coverage466c missing private slot")?;
        let run=slot.parent().ok_or("coverage466c missing private run")?;
        let proof=run.parent().ok_or("coverage466c missing private proof")?;
        let id=run.file_name().and_then(|x|x.to_str()).and_then(|x|x.strip_prefix("StaticPrewarm382-")).ok_or("coverage466c not private StaticPrewarm382")?;
        let root=std::path::Path::new(r"X:\OfflineQA\Performance280-Lab\Proof").canonicalize().map_err(|e|e.to_string())?;
        if proof!=root || slot.file_name().and_then(|x|x.to_str())!=Some("Preview356") || id.len()!=32 || !id.bytes().all(|x|x.is_ascii_hexdigit()){
            return Err("coverage466c wrong private proof root".into());
        }
        // Existing cache module itself verifies exact adjacent canonical cache path
        // and rejects a reparse cache directory. The runner seeds a unique new slot.
        Ok(Some(mode))
    }

    unsafe fn validate_interface466c(gl:&glow::Context,stock:glow::Program,depth:glow::Program)->Result<Vec<Element466>,String>{
        if !gl.get_program_link_status(depth){return Err(gl.get_program_info_log(depth));}
        // Driver active depth uniforms must be an exact subset of stock names
        // and types. Array active lengths may shrink, never expand.
        let mut attrs=std::collections::HashMap::new();
        for i in 0..gl.get_active_attributes(stock){
            let a=gl.get_active_attribute(stock,i).ok_or("coverage466 missing stock attribute")?;
            let loc=gl.get_attrib_location(stock,&a.name); if loc.is_none()&&!matches!(a.name.as_str(),"gl_VertexID"|"gl_InstanceID"){eprintln!("COVERAGE466B stock attribute without location name={} type={} size={}",a.name,a.atype,a.size);}
            if attrs.insert(a.name,(a.atype,a.size,loc)).is_some(){return Err("coverage466 duplicate stock attribute".into());}
        }
        for i in 0..gl.get_active_attributes(depth){
            let a=gl.get_active_attribute(depth,i).ok_or("coverage466 missing depth attribute")?;
            let loc=gl.get_attrib_location(depth,&a.name); if loc.is_none()&&!matches!(a.name.as_str(),"gl_VertexID"|"gl_InstanceID"){return Err(format!("coverage466 missing depth attribute location {}",a.name));}
            if attrs.get(&a.name)!=Some(&(a.atype,a.size,loc)){return Err(format!("coverage466 attribute drift {}",a.name));}
        }
        let mut schema=std::collections::HashMap::new();
        for i in 0..gl.get_active_uniforms(stock){
            let u=gl.get_active_uniform(stock,i).ok_or("coverage466 stock active schema")?;
            let base=u.name.strip_suffix("[0]").unwrap_or(&u.name).to_owned();
            if schema.insert(base,(u.utype,u.size)).is_some(){return Err("coverage466 duplicate stock uniform".into());}
        }
        let mut mapped=Vec::new();let mut names=std::collections::HashSet::new();
        for i in 0..gl.get_active_uniforms(depth){
            let u=gl.get_active_uniform(depth,i).ok_or("coverage466 depth active schema")?;
            let base=u.name.strip_suffix("[0]").unwrap_or(&u.name);
            let (ty,n)=schema.get(base).copied().ok_or_else(||format!("coverage466 depth-only uniform {base} (no guessing)"))?;
            if ty!=u.utype||u.size<1||u.size>n||!names.insert(base.to_owned()){
                return Err(format!("coverage466 active type/size/name mismatch {base}"));
            }
            if !matches!(ty,0x8b5e|0x1404|0x8b56|0x1406|0x8b50|0x8b51|0x8b52|0x8b5c){
                return Err(format!("coverage466 unsupported uniform type {ty} {base}"));
            }
            for j in 0..u.size{
                let key=if n>1||u.name.ends_with("[0]"){format!("{base}[{j}]")}else{base.to_owned()};
                let src=gl.get_uniform_location(stock,&key).ok_or_else(||format!("coverage466 source {key}"))?;
                let dst=gl.get_uniform_location(depth,&key).ok_or_else(||format!("coverage466 destination {key}"))?;
                mapped.push(Element466{name:key,ty,src,dst});
            }
        }
        if mapped.is_empty(){return Err("coverage466 empty VS/coverage uniform interface".into());}
        if gl.get_error()!=glow::NO_ERROR{return Err("coverage466 link/interface GL error".into());}
        Ok(mapped)
    }
    unsafe fn link_source466c(gl:&glow::Context,stock:glow::Program,vs:&str,fs:&str,retrievable:bool)->Result<Self,String>{
        let depth=gl.create_program()?;
        let mut shaders=Vec::new();
        let result=(||->Result<Vec<Element466>,String>{
            if retrievable{gl.program_binary_retrievable_hint(depth,true);}
            for (kind,src) in [(glow::VERTEX_SHADER,vs),(glow::FRAGMENT_SHADER,fs)]{
                let shader=gl.create_shader(kind)?;shaders.push(shader);
                gl.shader_source(shader,src);gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader){return Err(gl.get_shader_info_log(shader));}
                gl.attach_shader(depth,shader);
            }
            gl.link_program(depth);
            Self::validate_interface466c(gl,stock,depth)
        })();
        for shader in shaders{gl.delete_shader(shader);}
        match result{Ok(values)=>Ok(Self{stock,depth,values}),Err(e)=>{gl.delete_program(depth);Err(e)}}
    }
    fn hash466c(src:&str)->String{
        use sha2::{Sha256,Digest};
        Sha256::digest(src.as_bytes()).iter().map(|b|format!("{b:02x}")).collect()
    }
    // All cache attempts begin on clean GL. Only after a failed cache attempt do we
    // retire its attributable errors before source fallback, with a bounded drain.
    unsafe fn clear_cache_errors466c(gl:&glow::Context)->Result<(),String>{
        for _ in 0..16{
            let e=gl.get_error();
            if e==glow::NO_ERROR{return Ok(());}
            eprintln!("COVERAGE466C cache attempt GL error {e:#x}");
        }
        Err("coverage466c cache error queue not clear".into())
    }
    pub(super) unsafe fn create(gl:&glow::Context,stock:glow::Program,vs:&str,fs:&str)->Result<Self,String>{
        let transformed=coverage_source466(fs)?;
        let mode=Self::private_cache_mode466c()?;
        if mode.is_some()&&gl.get_error()!=glow::NO_ERROR{return Err("coverage466c preexisting GL error".into());}
        // Separate namespace; raw stock FS is pinned as well as exact transformed FS
        // and final VS. Existing key() includes driver/VENDOR/RENDERER/GLSL version,
        // context profile/flags, and length-framed stage bytes.
        let profile_hash=if mode.is_some(){
            let supplied=std::env::var("OPENANI_PERF_COVERAGE466C_PROFILE_SHA").map_err(|_|"coverage466c missing profile SHA pin")?;
            let path=std::path::PathBuf::from(std::env::var_os("OPENANIMATES_PROFILE").ok_or("coverage466c missing profile")?);
            let exe=std::env::current_exe().and_then(|p|p.canonicalize()).map_err(|e|e.to_string())?;
            let meta=std::fs::symlink_metadata(&path).map_err(|e|e.to_string())?;
            let path=path.canonicalize().map_err(|e|e.to_string())?;
            if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>1024*1024||
                path.parent()!=exe.parent(){return Err("coverage466c wrong private profile".into());}
            use sha2::{Sha256,Digest};
            // The ordinary application persists its live profile; exact seed/warm
            // identity is the runner's immutable copy of the actual prelaunch bytes.
            // The private live profile path remains validated above.
            if path.file_name().and_then(|x|x.to_str())!=Some("openanimates-profile.json"){return Err("coverage466c unexpected live profile file".into());}
            let pin=path.parent().ok_or("coverage466c missing private profile parent")?.join("coverage466c-profile-pin.json");
            let pin_meta=std::fs::symlink_metadata(&pin).map_err(|e|e.to_string())?;
            #[cfg(target_os="windows")]
            {
                use std::os::windows::fs::MetadataExt;
                if pin_meta.file_attributes()&0x400!=0{return Err("coverage466c profile pin reparse forbidden".into());}
            }
            if !pin_meta.is_file()||pin_meta.file_type().is_symlink()||pin_meta.len()>1024*1024||
                pin.canonicalize().map_err(|e|e.to_string())?!=pin{return Err("coverage466c wrong immutable profile pin".into());}
            let got=Sha256::digest(std::fs::read(&pin).map_err(|e|e.to_string())?).iter().map(|b|format!("{b:02x}")).collect::<String>();
            if !supplied.eq_ignore_ascii_case(&got){return Err("coverage466c private profile SHA drift".into());}
            got
        }else{String::new()};
        let key=mode.and_then(|_|super::program_cache335::key(gl,&["OpenANImates coverage466c exact-depth-schema-v1",&profile_hash,vs,fs,&transformed]));
        if mode.is_some()&&gl.get_error()!=glow::NO_ERROR{return Err("coverage466c cache key GL error".into());}
        if mode==Some("warm") && key.is_none(){eprintln!("COVERAGE466C WARM_REJECT no_source_compile=true reason=cache_key_unavailable");return Err("coverage466c warm cache miss/invalid; no synchronous source compile".into());}
        let mut status="source";
        let start=std::time::Instant::now();
        if let (Some(mode),Some(k))=(mode,key.as_ref()){
            if let Some(depth)=super::program_cache335::load(gl,k){
                // The loaded driver's program must independently satisfy exactly the
                // same active typed schema and attribute locations. Never reuse locations.
                match Self::validate_interface466c(gl,stock,depth){
                    Ok(values)=>{
                        let c=Self{stock,depth,values};
                        eprintln!("COVERAGE466 link stock={stock:?} depth={depth:?} uniforms={} exact_final_vs=true output_private=true",c.values.len());
                        eprintln!("COVERAGE466C cache mode={mode} status=hit stock={stock:?} depth={depth:?} key={} profile={} vs={} fs={} depth_fs={} uniforms={} wall_ms={:.3}",
                            super::program_cache335::digest391(k),profile_hash,Self::hash466c(vs),Self::hash466c(fs),Self::hash466c(&transformed),c.values.len(),start.elapsed().as_secs_f64()*1000.);
                        return Ok(c);
                    }
                    Err(e)=>{gl.delete_program(depth);eprintln!("COVERAGE466C cached schema rejected stock={stock:?} reason={e}");status="fallback";}
                }
            }else if mode=="warm"{status="fallback";}
            Self::clear_cache_errors466c(gl)?;
            if mode=="warm"{eprintln!("COVERAGE466C WARM_REJECT stock={stock:?} no_source_compile=true reason=cache_miss_or_invalid");return Err("coverage466c warm cache miss/invalid; no synchronous source compile".into());}
        }
        let c=Self::link_source466c(gl,stock,vs,&transformed,mode==Some("seed")&&key.is_some())?;
        if let Some(mode)=mode{
            if let Some(k)=key.as_ref(){
                // Never save on warm: an incomplete seed remains an explicit failure.
                // Existing save is private atomic complete file publish with no overwrite.
                if mode=="seed"{
                    super::program_cache335::save(gl,k,c.depth);
                    if gl.get_error()!=glow::NO_ERROR{gl.delete_program(c.depth);return Err("coverage466c save GL error".into());}
                }
                eprintln!("COVERAGE466C cache mode={mode} status={status} stock={stock:?} depth={:?} key={} profile={} vs={} fs={} depth_fs={} uniforms={} wall_ms={:.3}",
                    c.depth,super::program_cache335::digest391(k),profile_hash,Self::hash466c(vs),Self::hash466c(fs),Self::hash466c(&transformed),c.values.len(),start.elapsed().as_secs_f64()*1000.);
            }else{eprintln!("COVERAGE466C cache mode={mode} status=unavailable stock={stock:?}");}
        }
        eprintln!("COVERAGE466 link stock={stock:?} depth={:?} uniforms={} exact_final_vs=true output_private=true",c.depth,c.values.len());
        Ok(c)
    }
    // Must run at most once per participating route per frame for the static
    // subset; per-issue dynamic southStage/pieceBase separately. For initial
    // quality only, all uniforms may be copied before each issue fail-closed.
    pub(super) unsafe fn copy_from_stock(&self,gl:&glow::Context,only_dynamic:bool,quality:bool)->Result<usize,String>{
        let old=gl.get_parameter_program(glow::CURRENT_PROGRAM);
        if old!=Some(self.stock){return Err("coverage466 stock current program mismatch".into());}
        gl.use_program(Some(self.depth));
        let result=(||->Result<usize,String>{
            let mut ncopy=0;
            for e in &self.values{
                if only_dynamic&&!matches!(e.name.as_str(),"southStage"|"pieceBase"){continue;}
                if matches!(e.ty,0x8b5e|0x1404|0x8b56){
                    let mut v=[0i32];gl.get_uniform_i32(self.stock,&e.src,&mut v);
                    gl.uniform_1_i32(Some(&e.dst),v[0]);
                    if quality{let mut r=[-999i32];gl.get_uniform_i32(self.depth,&e.dst,&mut r);if r!=v{return Err(format!("coverage466 integer value drift {}",e.name));}}
                }else{
                    let n=match e.ty{0x1406=>1,0x8b50=>2,0x8b51=>3,0x8b52=>4,0x8b5c=>16,_=>return Err("coverage466 unhandled float type".into())};
                    let mut v=[0f32;16];gl.get_uniform_f32(self.stock,&e.src,&mut v[..n]);
                    match n{1=>gl.uniform_1_f32(Some(&e.dst),v[0]),2=>gl.uniform_2_f32_slice(Some(&e.dst),&v[..n]),3=>gl.uniform_3_f32_slice(Some(&e.dst),&v[..n]),4=>gl.uniform_4_f32_slice(Some(&e.dst),&v[..n]),16=>gl.uniform_matrix_4_f32_slice(Some(&e.dst),false,&v),_=>unreachable!()}
                    if quality{let mut r=[0f32;16];gl.get_uniform_f32(self.depth,&e.dst,&mut r[..n]);if v[..n].iter().zip(&r[..n]).any(|(a,b)|a.to_bits()!=b.to_bits()){return Err(format!("coverage466 float value drift {}",e.name));}}
                }
                ncopy+=1;
            }
            if gl.get_error()!=glow::NO_ERROR{return Err("coverage466 active uniform copy GL error".into());}
            Ok(ncopy)
        })();
        gl.use_program(old);
        if gl.get_error()!=glow::NO_ERROR{return Err("coverage466 stock restore GL error".into());}
        result
    }
}