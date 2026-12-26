// Isolated QA program binary cache. Source and driver identity are exact;
// cache misses or invalid binaries always fall back to original GLSL link.
use super::{glow,HasContext};
use sha2::{Sha256,Digest};
use std::{path::{Path,PathBuf},io::{Read,Write}};
const MAGIC:&[u8;8]=b"ANIGL335";
const MAX:usize=16*1024*1024;
pub(super) struct Key {path:PathBuf,digest:[u8;32],preview356:bool}
// Read-only proof identifier for the private overview WC cache witness.
pub(super) fn digest391(k:&Key)->String{k.digest.iter().map(|b|format!("{b:02x}")).collect()}
fn real356(m:&std::fs::Metadata)->bool{
    if m.file_type().is_symlink(){return false;}
    #[cfg(target_os="windows")]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0{return false;}
    }
    true
}
fn cache_dir356()->Option<(PathBuf,bool)>{
    if !cfg!(feature="room-dev"){return None;}
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
        if std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none(){return None;}
        let path=PathBuf::from(std::env::var_os("OPENANI_QA_PROGRAM_CACHE335")?);
        return (path.is_absolute() && path.file_name()?.to_str()?=="ProgramCache335").then_some((path,false));
    }
    if !cfg!(target_os="windows") || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
        || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
        || !std::env::args_os().any(|a|a=="--game-room"){return None;}
    let path=PathBuf::from(std::env::var_os("OPENANI_PERF_PREVIEW_CACHE356")?);
    let exe=std::env::current_exe().ok()?.canonicalize().ok()?;
    let expected=exe.parent()?.join("PreviewProgramCache356");
    if !path.is_absolute() || path.file_name()?.to_str()? != "PreviewProgramCache356"{return None;}
    let meta=std::fs::symlink_metadata(&path).ok()?;
    let path=path.canonicalize().ok()?;
    if path!=expected || !meta.is_dir() || !real356(&meta){return None;}
    Some((path,true))
}
pub(super) unsafe fn key(gl:&glow::Context,parts:&[&str])->Option<Key>{
    let (dir,preview356)=cache_dir356()?;
    let meta=std::fs::symlink_metadata(&dir).ok()?;
    if !meta.is_dir() || !real356(&meta){return None;}
    let ver=gl.version();
    if ver.is_embedded || (!(ver.major>=4 && (ver.major>4 || ver.minor>=1))
        && !gl.supported_extensions().contains("GL_ARB_get_program_binary")) {return None;}
    if gl.get_parameter_i32(glow::NUM_PROGRAM_BINARY_FORMATS)<=0{return None;}
    let mut h=Sha256::new();
    if preview356{
        h.update(b"OpenANImates PreviewProgramCache356 v1");
        h.update(gl.get_parameter_i32(glow::CONTEXT_PROFILE_MASK).to_le_bytes());
        h.update(gl.get_parameter_i32(glow::CONTEXT_FLAGS).to_le_bytes());
    }
    for p in [gl.get_parameter_string(glow::VENDOR),gl.get_parameter_string(glow::RENDERER),
        gl.get_parameter_string(glow::VERSION),gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION)]{
        h.update((p.len() as u64).to_le_bytes());h.update(p.as_bytes());
    }
    for p in parts{h.update((p.len() as u64).to_le_bytes());h.update(p.as_bytes());}
    let digest:[u8;32]=h.finalize().into();
    let name=digest.iter().map(|b|format!("{b:02x}")).collect::<String>();
    Some(Key{path:dir.join(format!("{name}.glbin")),digest,preview356})
}
fn valid_file(p:&Path)->Option<()>{
    let m=std::fs::symlink_metadata(p).ok()?;
    (m.is_file()&&real356(&m)&&m.len()>=76&&m.len()<=MAX as u64+76).then_some(())
}
pub(super) unsafe fn load(gl:&glow::Context,k:&Key)->Option<glow::Program>{load_impl541(gl,k,None)}
pub(super) unsafe fn load_pinned541(gl:&glow::Context,k:&Key,sha:&str)->Option<glow::Program>{if sha.len()!=64||!sha.bytes().all(|b|b.is_ascii_hexdigit()){return None;}load_impl541(gl,k,Some(sha))}
unsafe fn load_impl541(gl:&glow::Context,k:&Key,full:Option<&str>)->Option<glow::Program>{
    valid_file(&k.path)?;
    let mut bytes=Vec::new();
    std::fs::File::open(&k.path).ok()?.take(MAX as u64+77).read_to_end(&mut bytes).ok()?;
    if bytes.len()<76||bytes.len()>MAX+76||&bytes[..8]!=MAGIC||bytes[8..40]!=k.digest{return None;} if full.is_some_and(|s|!s.eq_ignore_ascii_case(&format!("{:x}",Sha256::digest(&bytes)))){return None;}
    let fmt=u32::from_le_bytes(bytes[40..44].try_into().ok()?);
    let payload=&bytes[76..];let sum:[u8;32]=Sha256::digest(payload).into();
    if bytes[44..76]!=sum{return None;}
    let pr=gl.create_program().ok()?;
    gl.program_binary(pr,&glow::ProgramBinary{buffer:payload.to_vec(),format:fmt});
    if !gl.get_program_link_status(pr){gl.delete_program(pr);eprintln!("PROGRAM_CACHE335 driver rejected binary; compile GLSL");return None;}
    if k.preview356{eprintln!("PREVIEW_CACHE356 hit bytes={}",payload.len());}
    else{eprintln!("PROGRAM_CACHE335 hit");}
    Some(pr)
}
pub(super) unsafe fn save(gl:&glow::Context,k:&Key,p:glow::Program){
    if k.path.exists(){return;}
    let Some(bin)=gl.get_program_binary(p)else{return;};
    if bin.buffer.is_empty()||bin.buffer.len()>MAX{return;}
    let sum:[u8;32]=Sha256::digest(&bin.buffer).into();
    let mut bytes=Vec::with_capacity(bin.buffer.len()+76);
    bytes.extend_from_slice(MAGIC);bytes.extend_from_slice(&k.digest);bytes.extend_from_slice(&bin.format.to_le_bytes());
    bytes.extend_from_slice(&sum);bytes.extend_from_slice(&bin.buffer);
    if k.preview356{
        let Some(dir)=k.path.parent()else{return};
        if !preview_budget356(dir,bytes.len()){return;}
        if publish356(dir,&k.path,&bytes).is_ok(){eprintln!("PREVIEW_CACHE356 wrote {} bytes",bytes.len());}
        return;
    }
    // create_new: never overwrite existing files. Partial write => hash
    // rejection and regular GLSL compile next time.
    if let Ok(mut f)=std::fs::OpenOptions::new().write(true).create_new(true).open(&k.path){
        if f.write_all(&bytes).is_ok(){eprintln!("PROGRAM_CACHE335 wrote {} bytes",bytes.len());}
    }
}

fn preview_budget356(dir:&Path,new:usize)->bool{
    const TOTAL:u64=256*1024*1024;
    let Ok(items)=std::fs::read_dir(dir)else{return false};
    let (mut count,mut used)=(0usize,0u64);
    for item in items{
        let Ok(item)=item else{return false};
        let Ok(m)=std::fs::symlink_metadata(item.path())else{return false};
        count+=1;
        if count>=128 || !m.is_file() || !real356(&m){return false;}
        used=used.saturating_add(m.len());
        if used.saturating_add(new as u64)>TOTAL{return false;}
    }
    true
}
fn publish356(dir:&Path,final_path:&Path,bytes:&[u8])->std::io::Result<()>{
    use std::sync::atomic::{AtomicU64,Ordering};
    static NEXT:AtomicU64=AtomicU64::new(0);
    let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0,|d|d.as_nanos());
    let temp=dir.join(format!(".preview356-{}-{stamp}-{}.tmp",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
    let mut out=std::fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
    let result=(||{
        out.write_all(bytes)?;
        out.sync_all()?;
        drop(out);
        // Publish the complete file atomically and never overwrite an old
        // entry, even if two preview processes race. Unsupported filesystems
        // simply fall back to shader source linking.
        std::fs::hard_link(&temp,final_path)
    })();
    let _=std::fs::remove_file(&temp);
    result
}