// GPU-only exact record compaction; canonical CPU Scene never changed.
use super::interior;
use std::{collections::HashMap,sync::atomic::{AtomicBool,AtomicUsize,Ordering}};
const E:&str="OPENANI_QA_WELD377";
static POISON:AtomicBool=AtomicBool::new(false);
static STAGES:AtomicUsize=AtomicUsize::new(0);

pub(super) fn mode()->Result<u8,String>{
    let request=match std::env::var(E){Ok(x)=>x,Err(std::env::VarError::NotPresent)=>return Ok(0),Err(_)=>return Err("WELD377 invalid env".into())};
    let m=match request.as_str(){"control"=>1,"weld"=>2,_=>return Err("WELD377 invalid mode".into())};
    if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        || std::env::var("OPENANI_QA_NO_ACTIVATE154").as_deref()!=Ok("1")
        || std::env::var("OPENANI_QA_TOOLWINDOW362").as_deref()!=Ok("1")
        || !(std::env::var("OPENANI_QA_PASSIVE361").as_deref()==Ok("1") || std::env::var("OPENANI_QA_ROUTE_PASSIVE360").as_deref()==Ok("1")){
        return Err("WELD377 requires isolated passive QA toolwindow".into());
    }
    // All shader cache/async and experimental paths excluded on first proof.
    const ALLOW:&[&str]=&[E,"OPENANI_QA_ROUTE115","OPENANI_QA_ROUTE_PASSIVE360","OPENANI_QA_ROUTE_HEAVY281",
        "OPENANI_QA_ROUTE_HOLD281_SECS","OPENANI_QA_PASSIVE361","OPENANI_QA_TOOLWINDOW362","OPENANI_QA_SMALL346",
        "OPENANI_QA_NO_ACTIVATE154","OPENANI_QA_COLD_LINK327","OPENANI_QA_HOUR101","OPENANI_QA_PERF",
        "OPENANI_QA_GPU_PHASES277","OPENANI_QA_OPAQUE_FRAGS277","OPENANI_QA_CAPTURE_SECONDS280","OPENANI_QA_COMPACT347",
        "OPENANI_QA_COMPACT349","OPENANI_QA_HALL_CURTAIN","OPENANI_QA_BEDROOM_CURTAIN","OPENANI_QA_AVATAR_REUSE271",
        "OPENANI_QA_AVATAR_CPU271","OPENANI_QA_PACKFAST281","OPENANI_QA_FLIGHT329","OPENANI_PERF_CANDIDATE329","OPENANI_PERF_FLIGHT338",
        "OPENANI_VISUAL_QA_OUT","OPENANI_SOFA_CAMERA","OPENANI_TEST_MATRIX","OPENANI_ROOM_DEPTH_PREPASS",
        "OPENANI_REGRESS_FULL_SIZE272","OPENANI_LARGE_DEPTH","OPENANI_SOLID_SHADER","OPENANI_MATERIAL_SHADER"];
    for(k,_) in std::env::vars_os(){
        let Some(k)=k.to_str() else{continue};
        if k.starts_with("OPENANI_") && !ALLOW.contains(&k){
            return Err(format!("WELD377 incompatible selector {k}"));
        }
    }
    Ok(m)
}

pub(super) fn raw_pair_ok(v:&str,f:&str)->bool{
    use sha2::{Digest,Sha256};
    format!("{:x}",Sha256::digest(v.as_bytes()))==super::static_diag280::VERT
        && format!("{:x}",Sha256::digest(f.as_bytes()))==super::static_diag280::FRAG
        && stage_ok(v)&&stage_ok(f)
}
fn stage_ok(s:&str)->bool{
    !["gl_VertexID","gl_VertexIndex","gl_PrimitiveID","gl_BaseVertex"].iter().any(|id|s.contains(*id))
}
pub(super) fn check_final(v:&str,f:&str)->Result<(),String>{
    if mode()?==0{return Ok(())}
    if !stage_ok(v)||!stage_ok(f){POISON.store(true,Ordering::Relaxed);return Err("WELD377 vertex/primitive-identity shader rejected".into())}
    STAGES.fetch_add(2,Ordering::Relaxed);Ok(())
}
pub(super) fn assert_stages()->Result<usize,String>{
    let n=STAGES.load(Ordering::Relaxed);
    if n==0||POISON.load(Ordering::Relaxed){return Err("WELD377 no safe final stage evidence".into())}
    Ok(n)
}

pub(super) struct Upload{pub vertices:Vec<interior::Vertex>,pub indices:Vec<u32>}
fn key(v:&interior::Vertex)->[u32;15]{v.map(f32::to_bits)}
fn compact(vertices:&[interior::Vertex],indices:&[u32])->Result<Upload,String>{
    if vertices.is_empty()||vertices.len()>u32::MAX as usize||indices.is_empty()||indices.len()%3!=0{
        return Err("WELD377 invalid scene dimensions".into());
    }
    // Stable old-vertex order. This is welding only: do not reorder triangle slots,
    // remove degenerates, strip unused records, or approximate any float.
    let mut ids=HashMap::<[u32;15],u32>::with_capacity(vertices.len());
    let mut remap=Vec::with_capacity(vertices.len());
    let mut out=Vec::new();
    for v in vertices{
        let id=*ids.entry(key(v)).or_insert_with(||{let i=out.len() as u32;out.push(*v);i});
        remap.push(id);
    }
    drop(ids);
    // Prove every original record (including unused), all signed zeros/NaN payloads.
    for (v,&id) in vertices.iter().zip(&remap){
        if out.get(id as usize).map(key)!=Some(key(v)){return Err("WELD377 raw record witness mismatch".into())}
    }
    let mut new_indices=Vec::with_capacity(indices.len());
    for &i in indices{
        let j=*remap.get(i as usize).ok_or("WELD377 old index out of bounds")?;
        new_indices.push(j);
    }
    // Explicit ordered corner proof, including every appended depth, shadow,
    // transparent, body, water and mist index slot. Same index offsets/ranges.
    for (&old,&new) in indices.iter().zip(&new_indices){
        if vertices.get(old as usize).map(key)!=out.get(new as usize).map(key){
            return Err("WELD377 ordered corner witness mismatch".into());
        }
    }
    if out.len()>=vertices.len(){return Err("WELD377 no positive record saving".into())}
    Ok(Upload{vertices:out,indices:new_indices})
}
fn spans(s:&interior::Scene,total:usize,depth:&[(i32,i32)])->Result<(),String>{
    let n=s.indices.len();
    let monotonic=[0,s.opaque,s.body_start,s.water_start,s.mist_start,total.try_into().map_err(|_|"WELD377 total overflow")?];
    if total>n||n%3!=0||monotonic.windows(2).any(|w|w[0]>w[1])||monotonic.iter().any(|x|*x%3!=0){return Err("WELD377 base range boundary mismatch".into())}
    let mut last=0;
    for sec in &s.sections{
        if sec.end<last||sec.end>s.opaque||sec.end%3!=0{return Err("WELD377 section range mismatch".into())}
        last=sec.end;
    }
    if last!=s.opaque{return Err("WELD377 opaque range mismatch".into())}
    for &(lo,hi) in depth{
        if lo<total as i32||hi<lo||hi as usize>n||lo%3!=0||hi%3!=0{return Err("WELD377 appended range mismatch".into())}
    }
    Ok(())
}
pub(super) fn prepare(scene:&interior::Scene,total:usize,depth:&[(i32,i32)],mode:u8)->Result<Option<Upload>,String>{
    if mode==0{return Ok(None)}
    if !scene.exact_static280{return Err("WELD377 scene asset mismatch".into())}
    let stages=assert_stages()?;spans(scene,total,depth)?;
    if mode==1{
        eprintln!("WELD377 upload mode=control vertices={} indices={} base_indices={} sections={} depth_ranges={} stages={} canonical=true",scene.vertices.len(),scene.indices.len(),total,scene.sections.len(),depth.len(),stages);
        return Ok(None)
    }
    let clock=std::time::Instant::now();
    let packed=compact(&scene.vertices,&scene.indices)?;
    eprintln!("WELD377 upload mode=weld old_vertices={} new_vertices={} indices={} base_indices={} sections={} depth_ranges={} stages={} saved_bytes={} proof_records={} proof_ordered_corners={} canonical=true exact=true preparation_ms={:.3}",
        scene.vertices.len(),packed.vertices.len(),packed.indices.len(),total,scene.sections.len(),depth.len(),stages,(scene.vertices.len()-packed.vertices.len())*std::mem::size_of::<interior::Vertex>(),scene.vertices.len(),scene.indices.len(),clock.elapsed().as_secs_f64()*1000.);
    Ok(Some(packed))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn signed_zero_tags_and_order(){
        let a=[0.;15];let mut b=a;b[11]=0.125;let mut c=a;c[0]=-0.;let mut d=a;d[14]=f32::from_bits(0x7fc00003);
        let vv=[a,b,c,d,a,d];let ii=[4,1,2,5,0,3,2,3,1];let p=compact(&vv,&ii).unwrap();
        assert_eq!(p.vertices.len(),4);assert_eq!(p.indices,[0,1,2,3,0,3,2,3,1]);
        assert!(compact(&vv,&[6,1,2]).is_err());assert!(compact(&vv[..4],&[0,1,2]).is_err());
        assert_eq!(p.vertices[2][0].to_bits(),(-0.0f32).to_bits());
    }
    #[test] #[ignore="pinned full scene native proof, no GPU; run explicitly and serially"]
    fn actual_glb_ordered_corners(){
        use sha2::{Digest,Sha256};
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/desktop/game");
        let bytes=std::fs::read(root.join("assets/studio.glb")).unwrap();let furniture=std::fs::read(root.join("furniture.json")).unwrap();
        assert_eq!(format!("{:x}",Sha256::digest(&bytes)),"f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd");
        assert_eq!(format!("{:x}",Sha256::digest(&furniture)),"e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f");
        let mut scene=interior::Scene::load(&bytes,&furniture).unwrap();assert!(scene.exact_static280);
        let total=scene.indices.len();let depth=super::super::Mesh::append_large_depth(&mut scene);
        spans(&scene,total,&depth).unwrap();assert!(scene.indices.len()>total && !depth.is_empty(),"launch native proof with audited271 and LARGE_DEPTH=1");
        let p=compact(&scene.vertices,&scene.indices).unwrap();
        eprintln!("WELD377 NATIVE old_vertices={} new_vertices={} indices={} base_indices={} sections={} depth_ranges={} saved_bytes={} ordered_corners={} exact=true",scene.vertices.len(),p.vertices.len(),p.indices.len(),total,scene.sections.len(),depth.len(),(scene.vertices.len()-p.vertices.len())*60,scene.indices.len());
    }
}
