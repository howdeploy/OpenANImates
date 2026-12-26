//! Source-only guard for private ordinary MAIN478 trials. No GL calls or writes.
//! Integration: add a Windows/room-dev module in render.rs; call slot_valid()
//! for static prewarm/play eligibility, warm_requested() for coverage registration.
//! Never use this guard to authorize a canonical replacement.
use std::{fs, io::Read, path::{Path,PathBuf}, sync::OnceLock};
use sha2::{Digest,Sha256};

const ROOT:&str=r"X:\OfflineQA\Performance280-Lab\Proof";
const EXE:&str="OpenANImates-dev356.exe";
const SLOT:&str="Preview356";
const PROFILE:&str="openanimates-profile.json";
const PROFILE_PIN:&str="coverage466c-profile-pin.json";
const CACHE:&str="PreviewProgramCache356";
const PROOF:&str="ordinary478-quality.json";
const REPORT:&str="ordinary478-quality-report.json";
const RAW:&str="stderr.log";

#[derive(Debug)]
struct ProofPin{lane:String,regions:u8,scopes:[Option<String>;3],route:String}
#[derive(Debug)]
struct Trial{mode:u8,profile_sha:String,proof:Option<ProofPin>,scripted:bool,timing:u8,pack494:u8,radical501:bool,manual508:bool,domain521:bool,rebase551:bool}
static TRIAL:OnceLock<Option<Trial>>=OnceLock::new();

fn hex_sha(s:&str)->bool{s.len()==64&&s.bytes().all(|x|x.is_ascii_hexdigit())}
fn same_sha(a:&str,b:&str)->bool{hex_sha(a)&&hex_sha(b)&&a.eq_ignore_ascii_case(b)}
fn real(meta:&fs::Metadata)->bool{
    if meta.file_type().is_symlink(){return false;}
    #[cfg(target_os="windows")]{use std::os::windows::fs::MetadataExt;if meta.file_attributes()&0x400!=0{return false;}}
    true
}
fn plain(path:&Path,dir:bool)->bool{
    fs::symlink_metadata(path).ok().is_some_and(|m|real(&m)&&if dir{m.is_dir()}else{m.is_file()})
}
fn plain_root()->Option<PathBuf>{
    let p=Path::new(ROOT);if !plain(p,true){return None;}p.canonicalize().ok()
}
fn owned_slot(slot:&Path)->Option<PathBuf>{
    if !slot.is_absolute()||!plain(slot,true)||slot.file_name()?.to_str()?!=SLOT{return None;}
    let run=slot.parent()?;
    let tag=run.file_name()?.to_str()?.strip_prefix("Ordinary478-")?;
    if tag.len()!=32||!tag.bytes().all(|x|x.is_ascii_hexdigit())||!plain(run,true){return None;}
    let parent=run.parent()?;
    if !plain(parent,true)||parent.canonicalize().ok()?!=plain_root()?{return None;}
    let canonical=slot.canonicalize().ok()?;
    if canonical.parent()?!=run.canonicalize().ok()?{return None;}
    Some(canonical)
}
fn adjacent(raw:&Path,slot:&Path,name:&str,dir:bool)->Option<PathBuf>{
    if !raw.is_absolute()||raw.file_name()?.to_str()?!=name||!plain(raw,dir)||!plain(raw.parent()?,true){return None;}
    if raw.parent()?.canonicalize().ok()?!=slot{return None;}
    let canonical=raw.canonicalize().ok()?;
    (canonical==slot.join(name)).then_some(canonical)
}
fn env_adjacent(key:&str,slot:&Path,name:&str,dir:bool)->Option<PathBuf>{
    adjacent(&PathBuf::from(std::env::var_os(key)?),slot,name,dir)
}
fn bounded_read(path:&Path,max:u64)->Option<Vec<u8>>{
    let meta=fs::symlink_metadata(path).ok()?;
    if !real(&meta)||!meta.is_file()||meta.len()==0||meta.len()>max{return None;}
    let len=meta.len();
    let mut result=Vec::new();
    fs::File::open(path).ok()?.take(max+1).read_to_end(&mut result).ok()?;
    let after=fs::symlink_metadata(path).ok()?;
    if !real(&after)||!after.is_file()||after.len()!=len||result.len() as u64!=len{return None;}
    Some(result)
}
fn file_sha(path:&Path,max:u64)->Option<String>{
    let meta=fs::symlink_metadata(path).ok()?;
    if !real(&meta)||!meta.is_file()||meta.len()==0||meta.len()>max{return None;}
    let len=meta.len();
    let mut reader=fs::File::open(path).ok()?.take(max+1);
    let mut digest=Sha256::new();let mut buffer=[0u8;65536];let mut total=0u64;
    loop{let n=reader.read(&mut buffer).ok()?;if n==0{break;}total+=n as u64;if total>max{return None;}digest.update(&buffer[..n]);}
    let after=fs::symlink_metadata(path).ok()?;
    if total!=len||!real(&after)||!after.is_file()||after.len()!=len{return None;}
    Some(format!("{:x}",digest.finalize()))
}
fn jstr<'a>(v:&'a serde_json::Value,key:&str)->Option<&'a str>{v.get(key)?.as_str()}
fn jtrue(v:&serde_json::Value,key:&str)->bool{v.get(key).and_then(serde_json::Value::as_bool)==Some(true)}
fn allowed_profile(bytes:&[u8])->bool{
    let Ok(v)=serde_json::from_slice::<serde_json::Value>(bytes)else{return false;};
    if jstr(&v,"window_mode")!=Some("game")||v.get("openani_auto_start").and_then(serde_json::Value::as_bool)!=Some(false)||
        !jtrue(&v,"room_fullscreen")||v.get("room_rain").and_then(serde_json::Value::as_bool)!=Some(false)||
        !matches!(jstr(&v,"room_time"),Some("day"|"night"))||
        v.get("room_vsync").and_then(serde_json::Value::as_bool).is_none(){return false;}
    [("room_contact_shadows158",1),("room_render_scale",100),("room_anisotropy",16),("room_shadow_quality",2048),("room_indirect_mode",1),("room_kitchen_effects",2),("room_msaa",2),("room_texture_quality",100)]
        .iter().all(|(k,want)|v.get(*k).and_then(serde_json::Value::as_u64)==Some(*want))
}
fn lane_valid(raw:&str)->bool{
    let fields=raw.split(';').collect::<Vec<_>>();
    if fields.len()!=3||!matches!(fields[2],"0,1"|"1,0"){return false;}
    for f in &fields[..2]{
        let Ok(p)=f.split(',').map(str::parse::<u32>).collect::<Result<Vec<_>,_>>()else{return false;};
        if p.len()!=4||p.iter().any(|&x|{let v=f32::from_bits(x);!v.is_finite()||!(0.0..=1.0).contains(&v)})||
            (p[0]==p[2]&&p[1]==p[3]){return false;}
    }
    true
}
fn receipt(current_slot:&Path,exe:&Path,profile_sha:&str)->Option<ProofPin>{
    let expected=std::env::var("OPENANI_PERF_MAIN478_PROOF_SHA").ok()?;
    if !hex_sha(&expected){return None;}
    let raw=PathBuf::from(std::env::var_os("OPENANI_PERF_MAIN478_PROOF")?);
    let proof_slot=owned_slot(raw.parent()?)?;
    if proof_slot==current_slot{return None;}
    let path=adjacent(&raw,&proof_slot,PROOF,false)?;
    let bytes=bounded_read(&path,1024*1024)?;
    if !same_sha(&expected,&format!("{:x}",Sha256::digest(&bytes))){return None;}
    let v=serde_json::from_slice::<serde_json::Value>(&bytes).ok()?;
    if jstr(&v,"schema")!=Some("ordinary478-quality-v1")||!jtrue(&v,"scripted_native_route")||
        !["passed","foreground_native","native_default","rgba0","d240","rollback_seed_exact","stock_displayed_exact","source_keyset_exact","typed_mirror_exact","no_coverage_fallback"].iter().all(|k|jtrue(&v,k)){return None;}
    let size=v.get("physical_size")?.as_array()?; if size.len()!=2||size[0].as_u64()!=Some(1920)||size[1].as_u64()!=Some(1080)||
        v.get("samples")?.as_u64()!=Some(2)||!same_sha(jstr(&v,"profile_sha256")?,profile_sha){return None;}
    let proof_profile=adjacent(&proof_slot.join(PROFILE_PIN),&proof_slot,PROFILE_PIN,false)?;
    if !same_sha(&file_sha(&proof_profile,1024*1024)?,profile_sha){return None;}
    adjacent(&proof_slot.join(EXE),&proof_slot,EXE,false)?;
    let exe_sha=file_sha(exe,256*1024*1024)?;
    if !same_sha(jstr(&v,"binary_sha256")?,&exe_sha){return None;}
    let report=adjacent(&proof_slot.join(REPORT),&proof_slot,REPORT,false)?;
    let stderr=adjacent(&proof_slot.join(RAW),&proof_slot,RAW,false)?;
    if !same_sha(jstr(&v,"report_sha256")?,&file_sha(&report,8*1024*1024)?)||
        !same_sha(jstr(&v,"stderr_sha256")?,&file_sha(&stderr,64*1024*1024)?){return None;}
    // Exploratory radical/resident proof cannot grant ordinary timing or paid
    // approval. Check pinned raw evidence even if a generic parser was used.
    let experimental_raw=bounded_read(&stderr,64*1024*1024)?;
    let experimental_raw=std::str::from_utf8(&experimental_raw).ok()?;
    if experimental_raw.lines().any(|l|l.starts_with("RADICAL504 guard ")||l.starts_with("RADICAL508 guard ")||l.starts_with("RESIDENT502 SOURCE ")
        ||l.starts_with("RESIDENT502 PACK ")||l.starts_with("RADICAL501 legacy257 exact ")){return None;}
    if let Ok(kind @ ("prefix"|"skirt"))=std::env::var("OPENANI_PERF_GARMENT495").as_deref(){
        let intent=adjacent(&proof_slot.join("launch-intent.json"),&proof_slot,"launch-intent.json",false)?;
        let iv=serde_json::from_slice::<serde_json::Value>(&bounded_read(&intent,1024*1024)?).ok()?;
        if jstr(&iv,"garment495")!=Some("proof")||!same_sha(jstr(&iv,"binary_sha256")?,&exe_sha)
            ||!same_sha(jstr(&iv,"profile_sha256")?,profile_sha){return None;}
        let raw=bounded_read(&stderr,64*1024*1024)?;
        let raw=std::str::from_utf8(&raw).ok()?;
        let witnessed=raw.lines().any(|line|{
            let mut w=line.split_ascii_whitespace();
            w.next()==Some("GARMENT495")&&w.next()==Some("EXACT")
                &&w.next().and_then(|v|v.strip_prefix("kind="))==Some(kind)
                &&w.next().and_then(|v|v.strip_prefix("calls=")).and_then(|v|v.parse::<u64>().ok()).is_some_and(|n|n>=16)
                &&w.next().and_then(|v|v.strip_prefix("points=")).and_then(|v|v.parse::<usize>().ok()).is_some()
                &&w.next().and_then(|v|v.strip_prefix("sha256=")).is_some_and(hex_sha)
                &&w.next()==Some("same_pose=true")&&w.next()==Some("bitwise=true")
        });
        let paid=raw.lines().any(|line|{
            let mut w=line.split_ascii_whitespace();
            if w.next()!=Some("GARMENT495")||w.next()!=Some("PAID"){return false;}
            let branch=w.next();
            if kind=="prefix"{
                branch==Some("prefix")&&w.next().and_then(|v|v.strip_prefix("saved_queries="))
                    .and_then(|v|v.parse::<usize>().ok()).is_some_and(|n|n>0)&&w.next()==Some("same_current_torso=true")
            }else{
                matches!(branch,Some("skirt_vertex"|"skirt_face"))&&w.next().and_then(|v|v.strip_prefix("jobs="))
                    .and_then(|v|v.parse::<usize>().ok()).is_some_and(|n|n>=64)&&w.next()==Some("workers=2")
            }
        });
        if !witnessed||!paid||raw.contains("panicked at"){return None;}
    }
    if std::env::var("OPENANI_PERF_NEAREST496").as_deref()==Ok("on")||matches!(std::env::var("OPENANI_PERF_PACK494").as_deref(),Ok("off"|"on")){
        let intent=adjacent(&proof_slot.join("launch-intent.json"),&proof_slot,"launch-intent.json",false)?;
        let iv=serde_json::from_slice::<serde_json::Value>(&bounded_read(&intent,1024*1024)?).ok()?;
        if jstr(&iv,"nearest496")!=Some("proof")||jstr(&iv,"garment495")!=Some("off")
            ||!same_sha(jstr(&iv,"binary_sha256")?,&exe_sha)||!same_sha(jstr(&iv,"profile_sha256")?,profile_sha){return None;}
        let raw=bounded_read(&stderr,64*1024*1024)?;let raw=std::str::from_utf8(&raw).ok()?;
        let witnessed=raw.lines().any(|line|{
            let mut w=line.split_ascii_whitespace();
            w.next()==Some("MEMO496")&&w.next()==Some("EXACT")
                &&w.next().and_then(|v|v.strip_prefix("poses=")).and_then(|v|v.parse::<u64>().ok()).is_some_and(|n|n>=16)
                &&w.next().and_then(|v|v.strip_prefix("hit_poses=")).and_then(|v|v.parse::<u64>().ok()).is_some_and(|n|n>=16)
                &&{
                    let hits=w.next().and_then(|v|v.strip_prefix("hits=")).and_then(|v|v.parse::<u64>().ok());
                    let queries=w.next().and_then(|v|v.strip_prefix("queries=")).and_then(|v|v.parse::<u64>().ok());
                    matches!((hits,queries),(Some(h),Some(q)) if h>=128&&q>=h&&h.saturating_mul(20)>=q)
                }
                &&w.next()==Some("same_torso_epoch=true")&&w.next()==Some("bitwise=true")
        });
        let part=raw.lines().any(|line|{
            let mut w=line.split_ascii_whitespace();
            w.next()==Some("MEMO496")&&w.next()==Some("PART")
                &&w.next().and_then(|v|v.strip_prefix("part=")).and_then(|v|v.parse::<usize>().ok()).is_some_and(|n|n!=usize::MAX)
                &&w.next().and_then(|v|v.strip_prefix("verified_hits=")).and_then(|v|v.parse::<u64>().ok()).is_some_and(|n|n>0)
        });
        if !witnessed||!part||raw.contains("panicked at"){return None;}
        if matches!(std::env::var("OPENANI_PERF_PACK494").as_deref(),Ok("off"|"on")){
            if jstr(&iv,"pack494_arm")!=Some("proof")||!jtrue(&v,"integrated499_exact")||!jtrue(&v,"pack494_exact")
                ||v.get("pack494_regions_mask").and_then(serde_json::Value::as_u64)!=Some(7){return None;}
            let mut seen=0u8;let mut counts=[0u64;5];
            for line in raw.lines().filter(|l|l.starts_with("PACK494 PROOF DONE ")){
                let mut w=line.split_ascii_whitespace();if w.next()!=Some("PACK494")||w.next()!=Some("PROOF")||w.next()!=Some("DONE"){return None;}
                let leg=w.next()?.strip_prefix("leg=")?.parse::<usize>().ok()?;
                if leg>=3||seen&(1u8<<leg)!=0{return None;}
                let mut row=[0u64;5];
                for (i,k) in ["verified=","planned=","hits=","built=","fallback="].iter().enumerate(){row[i]=w.next()?.strip_prefix(*k)?.parse().ok()?;}
                if row[0]<6||row[1]==0||row[2]==0||w.next()!=Some("exact=true")||w.next().is_some(){return None;}
                seen|=1u8<<leg;for i in 0..5{counts[i]=counts[i].checked_add(row[i])?;}
            }
            if seen!=7||raw.lines().any(|l|l.starts_with("PACK494 REJECT")||l.starts_with("PACK494 actor fallback")||l.starts_with("MEMO496 PAID")||l.starts_with("GARMENT495 ")){return None;}
            for (i,k) in ["pack494_verified","pack494_planned","pack494_hits","pack494_built","pack494_fallback"].iter().enumerate(){
                if v.get(*k).and_then(serde_json::Value::as_u64)!=Some(counts[i]){return None;}
            }
        }
    }
    let mask=v.get("regions_mask")?.as_u64()?;
    if mask!=7{return None;}
    let mut seen=0u64;
    let mut scopes:[Option<String>;3]=[None,None,None];
    for row in v.get("regions")?.as_array()?{
        let leg=row.get("leg")?.as_u64()?;if leg>=3{return None;}
        let bit=1u64<<leg;
        if seen&bit!=0||mask&bit==0{return None;}
        if row.get("proof_samples")?.as_u64()?<6||row.get("distinct_eyes")?.as_u64()?<3||
            !["native_live","rgba0","d240","abc_exact","rollback_seed_exact","displayed_stock_exact","expected_program_write_verified","actual_foreground_motion","zero_fallback"].iter().all(|k|jtrue(row,k)){return None;}
        let scope=jstr(row,"scope_sha256")?;if !hex_sha(scope){return None;}
        scopes[leg as usize]=Some(scope.to_ascii_lowercase());seen|=bit;
    }
    if seen!=mask{return None;}
    let lane=jstr(&v,"lane")?.to_owned();if !lane_valid(&lane){return None;}
    let route=jstr(&v,"route_sha256")?.to_ascii_lowercase();if !hex_sha(&route){return None;}
    if v.get("manual_traversal").and_then(serde_json::Value::as_bool)!=Some(false)||!jtrue(&v,"setup_relocations_unmeasured"){return None;}
    Some(ProofPin{lane,regions:mask as u8,scopes,route})
}
fn domain521_evidence()->bool{
    let root=Path::new(ROOT);
    let proof=root.join("OFFSCREEN521B-PROOF-c8c40273c2ce45a1852ac89b92a35c16");
    let timing=root.join("OFFSCREEN521B-TIMING-0ed904637bfb42f5acdc1b7e090e9a05");
    let read=|folder:&Path,name:&str,sha:&str|->Option<serde_json::Value>{
        if !plain(folder,true)||folder.parent()?.canonicalize().ok()!=plain_root(){return None;}
        let file=folder.join(name);let bytes=bounded_read(&file,1024*1024)?;
        if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),sha){return None;}
        serde_json::from_slice(&bytes).ok()
    };
    let Some(p)=read(&proof,"offscreen521-integrated-diagnostic-receipt.json","dd10a443503b3996a840f395735e87e5024949ad7f59c3dbb5680ce08fcf7733")else{return false;};
    let Some(t)=read(&timing,"offscreen521-integrated-gpu-timing-diagnostic-receipt.json","9904475e3f5c1d6d83a50a665c7e0c0f6cbdd4fe65799633396ce6740cbf596d")else{return false;};
    let identity=|v:&serde_json::Value|{
        jstr(v,"source_manifest_sha256").is_some_and(|s|same_sha(s,"aa4a6f8eb754a8698ab243519aeb8a5d52442a7311f3e6f5f48af88871a57745"))&&
        jstr(v,"test_exe_sha256").is_some_and(|s|same_sha(s,"e87653b971fc8bd6cb2d772e099ea1fe6fbfc216c32015618a40b86a7aafba54"))&&
        jstr(v,"compile_receipt_sha256").is_some_and(|s|same_sha(s,"56d4d387af8732ccad47096bfbedb4dBCB35337f27983986aee74e10c45bcda0"))
    };
    let num=|v:&serde_json::Value,k:&str,want:u64|v.get(k).and_then(serde_json::Value::as_u64)==Some(want);
    let no=|v:&serde_json::Value,k:&str|v.get(k).and_then(serde_json::Value::as_bool)==Some(false);
    if jstr(&p,"schema")!=Some("offscreen521-integrated-raster-diagnostic-v1")||!identity(&p)||!num(&p,"test_exit",101)
        ||!num(&p,"actual_candidate_issues",2)||!num(&p,"actual_candidate_indices",456861)||!num(&p,"steady_shadow_tiles",0)
        ||!["bc_exact","ledger_ab","ledger_ac","cold_warm_ledger","measured_warm_only","fixed_actual_state","no_tolerance","native_context_destroyed","owned_pid_exited","external_owned_hwnds_zero","ordinary_pending","fps_not_measured"].iter().all(|k|jtrue(&p,k))
        ||!["ab_exact","ac_stock_exact","all_exact","quality_promoted"].iter().all(|k|no(&p,k)){return false;}
    if jstr(&t,"schema")!=Some("offscreen521-integrated-gpu-timing-diagnostic-v1")||!identity(&t)||!num(&t,"test_exit",0)
        ||!num(&t,"candidate_issues_per_on_draw",2)||!num(&t,"candidate_indices_per_on_draw",456861)||!num(&t,"warm_shadow_tiles",0)
        ||!["diagnostic_only","actual_gpu_timestamps","query_results_deferred_per_batch","fixed_frame","all_issue_ledgers_equal","seed_exact_per_batch","no_quality_claim","ordinary_default_raster_pending","external_owned_hwnds_zero","owned_pid_exited","promotion_not_claimed"].iter().all(|k|jtrue(&t,k)){return false;}
    // Exact raw evidence remains available; hashes in already pinned receipts
    // bind the actual bytewise B/C control and timestamp samples.
    for (folder,doc) in [(&proof,&p),(&timing,&t)]{
        for (file,key) in [("offscreen521.stdout.log","stdout_sha256"),("offscreen521.stderr.log","stderr_sha256"),("external-exit.json","external_exit_sha256")]{
            let Some(actual)=file_sha(&folder.join(file),64*1024*1024)else{return false;};
            if !jstr(doc,key).is_some_and(|want|same_sha(&actual,want)){return false;}
        }
    }
    ["A0","B","A1"].iter().all(|arm|t.get("stats").and_then(|s|s.get(*arm)).is_some_and(|row|num(row,"samples",24)))
}
fn rear543_proof(slot:&Path,exe:&Path,profile_sha:&str)->Option<()>{
    const CL:&str="AE5A84D8080ED3D15E2E3D78088C1455374E3885CBAD9E5B15A2B03943B0BB83";
    const CR:&str="3E5F656EACFED9CA31FA1C57DF6068EF6C853264D44647C3E968D0663D986AF7";
    const NR:&str="204C1A35040097336C45592B714671B4380B5306C506F8A10315FC12DBEF6682";
    const NM:&str="4E4B6587E0B4C1C004831E931C5E3325B3ADF402DF67ED9BCE948C8529937999";
    const NC:&str="3D18B8453D9D67B8F63CED102A4D534D812A579179C724547A61901997C7CDB9";
    const NX:&str="5525EBFBFC7A664560F40C042AC7F5A8857182675E5324624147D5F72DE20947";
    let intent=adjacent(&slot.join("launch-intent.json"),slot,"launch-intent.json",false)?;
    let iv:serde_json::Value=serde_json::from_slice(&bounded_read(&intent,1024*1024)?).ok()?;
    if jstr(&iv,"schema")!=Some("radical543-bedroom6-rear-manual-intent-v1")||jstr(&iv,"mode")!=Some("manual")
        ||!jtrue(&iv,"rear_standing_requested")||!jtrue(&iv,"assembly542_bedroom6")||iv.get("assembly542_kitchen86")?.as_bool()!=Some(false)
        ||!same_sha(jstr(&iv,"binary_sha256")?,&file_sha(exe,256*1024*1024)?)||!same_sha(jstr(&iv,"profile_sha256")?,profile_sha)
        ||!same_sha(jstr(&iv,"rear_cpu_log_sha256")?,CL)||!same_sha(jstr(&iv,"rear_cpu_receipt_sha256")?,CR)||!same_sha(jstr(&iv,"rear_native_receipt_sha256")?,NR)
        ||iv.get("promotion_allowed")?.as_bool()!=Some(false){return None;}
    let cpu=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\CPUREAR-f5ec2b163f6049b5a6b8e580129e99e7");
    let native=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN541-ACTOR-475e3b051b6c43d8b94ced6b1f8cbf28");
    let root=plain_root()?;
    for dir in [cpu,native]{if !plain(dir,true)||dir.canonicalize().ok()?.parent()!=Some(root.as_path()){return None;}}
    let raw=bounded_read(&cpu.join("cpuRear.log"),64*1024*1024)?;
    if !same_sha(&format!("{:x}",Sha256::digest(&raw)),CL){return None;}
    let raw=std::str::from_utf8(&raw).ok()?;
    if !raw.contains("RESIDENT_REAR_CPU PASS poses=176 front_paid=48 rear_paid=48 bind_tri=26920 rear_deferred_targets=217841 rear_direct=51 rear_legacy=51 active_fallback=26 after_release_paid=45 backside_picks=114 queries=944 hits=944 ties=344 edge_samples=264 crowns=0 brushes=944 expanded_24_lanes=12114000 exact=true actual_runtime_omission=true no_window=true no_gl=true")||!raw.contains("test result: ok. 1 passed; 0 failed;"){return None;}
    let cr=bounded_read(&cpu.join("cpuRear-receipt.json"),1024*1024)?;
    if !same_sha(&format!("{:x}",Sha256::digest(&cr)),CR){return None;}
    let c:serde_json::Value=serde_json::from_slice(&cr).ok()?;
    if jstr(&c,"schema")!=Some("cpuRear-measurement-v1")||!same_sha(jstr(&c,"log_sha256")?,CL)||!same_sha(jstr(&c,"source_manifest_sha256")?,"4A746BD03AED941D088B5B36BD1019620A8E7E6600ACF22DCAE1162E493810BB")
        ||!["exact","current_snapshot_exact","actual_pick_ties","actual_runtime_omission","packet_bounds_exact","raster_parity_pending","no_window","display_fps_not_measured","promotion_not_claimed"].iter().all(|k|jtrue(&c,k)){return None;}
    let nr=bounded_read(&native.join("offscreen541actor-integrated-diagnostic-receipt.json"),1024*1024)?;
    if !same_sha(&format!("{:x}",Sha256::digest(&nr)),NR){return None;}
    let n:serde_json::Value=serde_json::from_slice(&nr).ok()?;
    if jstr(&n,"schema")!=Some("offscreen541actor-actual-integrated-v1")||jstr(&n,"pose")!=Some("bedroom")||n.get("target_part")?.as_u64()!=Some(6)||n.get("target_indices")?.as_u64()!=Some(17028)||n.get("physical_ebo_indices")?.as_u64()!=Some(11318184)||n.get("test_exit")?.as_i64()!=Some(0)
        ||!same_sha(jstr(&n,"source_manifest_sha256")?,NM)||!same_sha(jstr(&n,"compile_receipt_sha256")?,NC)||!same_sha(jstr(&n,"test_exe_sha256")?,NX)||!same_sha(jstr(&n,"rear_cpu_proof_sha256")?,CR)||!same_sha(jstr(&n,"rear_cpu_log_sha256")?,CL)
        ||!["actual_paid_two","actual_actor_present","target_mask_exact","strict_full_raster_exact","whole_frame_exact","actual_pose_rear","rear_approval_candidate_only","diagnostic_only","native_context_destroyed","owned_pid_exited","external_owned_hwnds_zero","ordinary_pending","fps_not_measured","no_tolerance"].iter().all(|k|jtrue(&n,k))||n.get("quality_promoted")?.as_bool()!=Some(false){return None;}
    for (name,key,sha) in [
        ("offscreen540.stdout.log","stdout_sha256","DBFD53D4FD7C41B7FF2B9CB9F03C459DAF088F2E0357B6F3BDB8719405927E3F"),
        ("offscreen540.stderr.log","stderr_sha256","0EBDF7B62EF57C7C5A59FB3E8E27D18DC7C41CFCE3E9E4F6895DD8AF9CE6B837"),
        ("external-exit.json","external_exit_sha256","6C92E04DB87DA5B3A1263CEBEF1F993F2C2DC92267D98EABEA21A7079AF5F9A3"),
        ("intent.json","intent_sha256","9A9B7702DA4CE1CEADE3AA235C1B9B2BAA0216F3B8E91170E118E7354443FC8C")
    ]{if !same_sha(jstr(&n,key)?,sha)||!same_sha(&file_sha(&native.join(name),64*1024*1024)?,sha){return None;}}
    if !same_sha(&file_sha(&native.join("openanimates-offscreen541actor-proof.exe"),256*1024*1024)?,NX){return None;}
    let compiler=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\COMPILE541ACTOR-81ff2b2bd44b43da8d33545d7aff2a28\offscreen541actor-compile-receipt.json");
    if !same_sha(&file_sha(compiler,1024*1024)?,NC){return None;}
    let raw=bounded_read(&native.join("offscreen540.stderr.log"),64*1024*1024)?;let raw=std::str::from_utf8(&raw).ok()?;
    for witness in [
        "ASSEMBLY541F ACTUAL_REAR part=6 at=Vec3(1.696, 0.0, 1.2814) yaw=0.5 rear_dot=-0.8281951 actual_rear=true original_yaw=true natural_pose=true",
        "ASSEMBLY541F REAR_APPROVAL candidate=false actual_room_rear=true","ASSEMBLY541F REAR_APPROVAL candidate=true actual_room_rear=true",
        "ACTOR523 RESIDENT actual_omitted_triangles=26920 stock_faces=35334 candidate_faces=8414 actual_native_skin_uploaded=true",
        "RESIDENT526 PACK bind_vertices=21782 floats=130692 active_triangles=26920 same_current=true original_cpu_clip=true",
        "ACTOR537 DRAW candidate=false resident=true cpu_caster_indices=25242 gpu_caster_indices=80760 cpu_color_indices=42834 gpu_color_indices=156870 actual=true",
        "ACTOR537 DRAW candidate=true resident=true cpu_caster_indices=25242 gpu_caster_indices=80760 cpu_color_indices=42834 gpu_color_indices=156870 actual=true",
        "RESIDENT537 CASTER_CONTROL exact=true legs=6 native_d24=true original_world_matrix=true",
        "OFFSCREEN537 FACTORS room_only_exact=true actor_only_exact=true combined_exact=true stock_repeat_exact=true room_vs_repeat_exact=true ledger_room=true ledger_actor=true ledger_combined=true ledger_stock=true candidate_issues=1 candidate_indices=17028 no_tolerance=true"
    ]{if !raw.contains(witness){return None;}}
    let exit:serde_json::Value=serde_json::from_slice(&bounded_read(&native.join("external-exit.json"),1024*1024)?).ok()?;
    if exit.get("exit_code")?.as_i64()!=Some(0)||exit.get("owned_hwnds")?.as_u64()!=Some(0)||!["wait_for_exit","process_handle_closed","pid_absent_get_process","pid_absent_cim","no_focus_actions"].iter().all(|k|jtrue(&exit,k)){return None;}
    Some(())
}
// Separate no-actor ordinary Both experiment. No old actor, 549, 521 or legacy shader proofs.
// Current sofa A/B/A exact diagnostic is required but is NOT a whole-apartment promotion.
fn trial551()->Option<Trial>{
    const ABA_SHA:&str="57BD271BB4ED403F34E7467750D8E74F0E8A6331578DE969258483E4938FCD79";
    const ABA_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\Materials\AuthorParity545-Draft\current366-bridged-aba-verified.json";
    const B_SHA:&str="E5A78214A1380E71824FCB600AA1C556FA1CAA7769627EB2B1F796CEF5519A98";
    const B_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY545-current_stock-ac3a360dcd384021ac22a027a71891bb\parity545-native-receipt.json";
    if std::env::var("OPENANI_PERF_MAIN478").as_deref()!=Ok("manual")||std::env::var("OPENANI_ROOM_ONLY547").as_deref()!=Ok("1")||std::env::var_os("OPENANIMATES_AVATAR").is_some(){return None;}
    if ["OPENANI_PERF_GARMENT532","OPENANI_PERF_RESIDENT531","OPENANI_PERF_RESIDENT526","OPENANI_PERF_DOMAIN521","OPENANI_PERF_RESIDENT510","OPENANI_PERF_RADICAL501","OPENANI_PERF_GPU_RESIDENT502","OPENANI_PERF_PACK494","OPENANI_PERF_NEAREST496","OPENANI_PERF_GARMENT495","OPENANI_PERF_MAIN478_SCRIPT","OPENANI_PERF_MAIN486_TIMING","OPENANI_PERF_MAIN478_PROOF","OPENANI_PERF_MAIN478_PROOF_SHA"].iter().any(|k|std::env::var_os(k).is_some()){return None;}
    let raw_exe=std::env::current_exe().ok()?;let slot=owned_slot(raw_exe.parent()?)?;let exe=adjacent(&raw_exe,&slot,EXE,false)?;
    env_adjacent("OPENANIMATES_PROFILE",&slot,PROFILE,false)?;env_adjacent("OPENANI_PERF_PREVIEW_CACHE356",&slot,CACHE,true)?;
    env_adjacent("OPENANIMATES_PHONE_DATA_DIR",&slot,"PhoneData",true)?;env_adjacent("TEMP",&slot,"Temp",true)?;env_adjacent("TMP",&slot,"Temp",true)?;
    let pin=adjacent(&slot.join(PROFILE_PIN),&slot,PROFILE_PIN,false)?;let bytes=bounded_read(&pin,1024*1024)?;
    let profile_sha=format!("{:x}",Sha256::digest(&bytes));
    if !same_sha(&profile_sha,"B31DB03791830A37F1F052B4AA45E6E9298B907B984C79C07848BE50BE0C46E1")||!same_sha(&profile_sha,&std::env::var("OPENANI_PERF_COVERAGE466C_PROFILE_SHA").ok()?)||!allowed_profile(&bytes){return None;}
    let room=PathBuf::from(std::env::var_os("OPENANIMATES_ROOM_DIR")?);
    if !plain(&room,true)||room.canonicalize().ok()!=Path::new(r"X:\OfflineQA\Performance280-Lab\Room233").canonicalize().ok(){return None;}
    let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
    let iv:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
    if jstr(&iv,"schema")!=Some("rebase551-native-both-manual-intent-v1")||!jtrue(&iv,"no_miyabi")||!jtrue(&iv,"compact551_both")||!jtrue(&iv,"experimental_only")||
        !same_sha(jstr(&iv,"binary_sha256")?,&file_sha(&exe,256*1024*1024)?)||!same_sha(jstr(&iv,"profile_sha256")?,&profile_sha)||
        !same_sha(jstr(&iv,"compact551_aba_sha256")?,ABA_SHA)||!same_sha(jstr(&iv,"compact551_b_sha256")?,B_SHA){return None;}
    let read=|raw:&str,sha:&str|->Option<serde_json::Value>{let p=Path::new(raw);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),sha){return None;}serde_json::from_slice(&bytes).ok()};
    let a=read(ABA_PATH,ABA_SHA)?;let b=read(B_PATH,B_SHA)?;
    if jstr(&a,"schema")!=Some("parity366-bridged-aba-diagnostic-v1")||a.get("same_binary_controls")?.as_bool()!=Some(false)||
       !["candidate_and_last_control_same_binary","control_source_equivalent","exact_linked_stage_control_identity","exact_quality","chronology_bracket","actual_route_census_exact","historical_route_census_exact","candidate_faster_than_both_controls"].iter().all(|k|jtrue(&a,k))||
       !same_sha(jstr(&a,"a_receipt_sha256")?,"C4DF07A520A816A21BE21CA31AF0E5873AC50C6CAA065F55FFE0D7561E717F6D")||
       !same_sha(jstr(&a,"b_receipt_sha256")?,B_SHA)||!same_sha(jstr(&a,"c_receipt_sha256")?,"817311D03DCC542EC962AA037DE372246653CC0C2FEAF4AE4B3DFDCD820D5700")||
       !same_sha(jstr(&a,"new_manifest_sha256")?,"4AE93EA1293762A1E80BB493F392D6588EB2F6BF5208B326C09375F0B34B1AC2")||
       !same_sha(jstr(&a,"new_exe_sha256")?,"D43C1906FB8A1DC02858057D29591F2A44A47DBFDAC623A7DBE42866F558BC08")||
        a.get("changed_fragment_route_keys")?.as_array()?.iter().filter_map(|x|x.as_str()).ne(["(75, -1)","(88, -1)","(89, -1)","(9999, -1)"])||a.get("ordinary_promotion_claimed")?.as_bool()!=Some(false)||a.get("display_fps_claimed")?.as_bool()!=Some(false){return None;}
    let gpu=a.get("gpu")?;let aa=gpu.get("control_a_p90")?.as_f64()?;let bb=gpu.get("compact_kind_p90")?.as_f64()?;let cc=gpu.get("control_c_p90")?.as_f64()?;
    if !aa.is_finite()||!bb.is_finite()||!cc.is_finite()||bb<=0.||bb>=aa.min(cc){return None;}
    if jstr(&b,"schema")!=Some("parity366-native-diagnostic-v1")||jstr(&b,"mode")!=Some("compact-kind")||
        !same_sha(jstr(&b,"manifest_sha256")?,"4AE93EA1293762A1E80BB493F392D6588EB2F6BF5208B326C09375F0B34B1AC2")||
        b.get("installed_route_count")?.as_u64()!=Some(26)||b.get("installed_masks")?.as_array()?.len()!=3||b.get("quality_samples")?.as_array()?.len()!=2||
        b.get("actual_linked_source_rows")?.as_array()?.is_empty()||b.get("actual_paid_routes")?.as_array()?.is_empty()||b.get("gpu_ms_p90")?.as_f64()!=Some(bb)||
        !same_sha(jstr(&b,"exe_sha256")?,"D43C1906FB8A1DC02858057D29591F2A44A47DBFDAC623A7DBE42866F558BC08")||b.get("manual_aliases_admitted")?.as_bool()!=Some(false)||b.get("ordinary_fps_claim")?.as_bool()!=Some(false)||!jtrue(&b,"no_visible")||!jtrue(&b,"no_present")||!jtrue(&b,"external_pid_absent"){return None;}
    eprintln!("REBASE551 GUARD native_sofa_aba_exact=true no_actor=true actual_both=true separate_arm=true current_p90={bb} ordinary_all_room_pending=true cold_exact_cache_allowed=true");
    Some(Trial{mode:2,profile_sha,proof:None,scripted:false,timing:0,pack494:0,radical501:false,manual508:true,domain521:false,rebase551:true})
}
fn trial()->Option<Trial>{
    // No diagnostics on ordinary users without explicit private-trial opt-in.
    let raw_requested=std::env::var_os("OPENANI_PERF_MAIN478")?;
    macro_rules! reject { ($stage:expr) => {{eprintln!("MAIN478 guard reject stage={}",$stage);return None;}}; }
    macro_rules! require { ($value:expr,$stage:expr) => {match $value {Some(value)=>value,None=>reject!($stage)}}; }
    let requested=require!(raw_requested.into_string().ok(),"mode_encoding");
    if !cfg!(all(target_os="windows",feature="room-dev")){reject!("platform_feature");}
    if !matches!(requested.as_str(),"proof"|"off"|"on"|"manual"){reject!("mode_value");}
    if !std::env::args_os().any(|a|a=="--game-room"){reject!("game_room_argument");}
    // Launcher strips inherited OPENANI environment; refuse any unrecognized
    // diagnostic knob instead of allowing a QA route to masquerade as ordinary.
    let requested551=std::env::var("OPENANI_PERF_REBASE551").as_deref()==Ok("native-both");
    if std::env::var_os("OPENANI_PERF_REBASE551").is_some()&&!requested551{reject!("rebase551_value");}
    const KNOBS:&[(&str,&str)]=&[
        ("OPENANI_PERF_STATIC_PREWARM382","1"),("OPENANI_PERF_STATIC_PREWARM382_PLAY","1"),("OPENANI_PERF_EFRAME_VIEWPORT369","1"),
        ("OPENANI_PERF_NORMAL_WC391","on"),("OPENANI_PERF_ATLAS_RGB8_TRANSPORT384","on"),("OPENANI_PERF_PARALLEL_ASSETS377","3"),
        ("OPENANI_PERF_FACE_EMIT386","fast"),("OPENANI_PERF_FACE_EMIT386_PROMOTE","1"),("OPENANI_LARGE_DEPTH","1"),
        ("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),("OPENANI_PERF_BATH425","on"),("OPENANI_PERF_CANDIDATE329","1"),
        ("OPENANI_PERF_FLIGHT338","1"),("OPENANI_QA_AVATAR_REUSE271","1"),("OPENANI_ROOM_DEPTH_PREPASS","audited271"),
        ("OPENANI_PERF_STARTUP356","1"),("OPENANI_PERF_SCENE_PREP357","1"),("OPENANI_PERF_ASYNC_SPECIALISTS357","1"),
        ("OPENANI_PERF_ASYNC_CACHE358","1"),("OPENANI_PERF_MATERIAL_PREVIEW359","control"),("OPENANI_PERF_DEPTH442","on"),
        ("OPENANIMATES_OPAQUE_ROOM","1"),
        // main.rs inserts these before any renderer/ordinary gate can run.
        ("OPENANIMATES_START_IN_ROOM","1"),("OPENANI_ROOM_TEXTURE_QUALITY","100")
    ];
    const VARS:&[&str]=&["OPENANI_PERF_GARMENT532","OPENANI_PERF_RESIDENT531","OPENANI_PERF_RESIDENT526","OPENANI_PERF_DOMAIN521","OPENANI_PERF_RESIDENT510","OPENANI_PERF_RADICAL501","OPENANI_PERF_GPU_RESIDENT502","OPENANI_PERF_PACK494","OPENANI_PERF_NEAREST496","OPENANI_PERF_GARMENT495","OPENANI_PERF_MAIN478","OPENANI_PERF_MAIN478_SCRIPT","OPENANI_PERF_MAIN486_TIMING","OPENANI_PERF_MAIN478_PROOF","OPENANI_PERF_MAIN478_PROOF_SHA",
        "OPENANI_PERF_COVERAGE466C_PROFILE_SHA","OPENANI_PERF_PREVIEW_CACHE356","OPENANIMATES_PROFILE",
        "OPENANIMATES_ROOM_DIR","OPENANIMATES_AVATAR","OPENANIMATES_ELECTRON","OPENANIMATES_PHONE_DATA_DIR","OPENANI_ROOM_ONLY547","OPENANI_PERF_REBASE551"];
    for &(key,want) in KNOBS{
        let want=if requested551{match key{"OPENANI_PERF_MATERIAL_PREVIEW359"=>"both","OPENANI_PERF_NORMAL_WC391"|"OPENANI_PERF_DEPTH442"=>"off",_=>want}}else{want};
        if std::env::var(key).ok().as_deref()!=Some(want){
            eprintln!("MAIN478 guard reject stage=required_knob key={key}");
            return None;
        }
    }
    if std::env::vars_os().any(|(k,_)|{
        let n=k.to_string_lossy();let name:&str=n.as_ref();let upper=name.to_ascii_uppercase();upper.starts_with("OPENANI")&&
            !KNOBS.iter().any(|(key,_)|*key==name)&&!VARS.contains(&name)
    }){reject!("unexpected_openani_knob");}
    if requested551{return match trial551(){Some(x)=>Some(x),None=>reject!("rebase551_private_aba")};}
    let garment495=match std::env::var("OPENANI_PERF_GARMENT495").as_deref(){
        Err(std::env::VarError::NotPresent)|Ok("off")=>0,
        Ok("proof") if requested=="proof" && std::env::var("OPENANI_PERF_MAIN478_SCRIPT").as_deref()==Ok("1")=>1,
        Ok("prefix") if requested=="on" && std::env::var("OPENANI_PERF_MAIN486_TIMING").as_deref()==Ok("on")=>2,
        Ok("skirt") if requested=="on" && std::env::var("OPENANI_PERF_MAIN486_TIMING").as_deref()==Ok("on")=>3,
        _=>reject!("garment495_mode"),
    };
    let nearest496=match std::env::var("OPENANI_PERF_NEAREST496").as_deref(){
        Err(std::env::VarError::NotPresent)|Ok("off")=>0,
        Ok("proof") if garment495==0&&requested=="proof"&&std::env::var("OPENANI_PERF_MAIN478_SCRIPT").as_deref()==Ok("1")=>1,
        Ok("on") if garment495==0&&requested=="on"&&std::env::var("OPENANI_PERF_MAIN486_TIMING").as_deref()==Ok("on")=>2,
        _=>reject!("nearest496_mode"),
    };
    let timing=match std::env::var_os("OPENANI_PERF_MAIN486_TIMING"){None=>0,Some(v) if requested=="off"&&v=="off"=>1,Some(v) if requested=="on"&&v=="on"=>2,_=>reject!("timing_mode_match")};
    if requested!="on"&&timing==0&&["OPENANI_PERF_MAIN478_PROOF","OPENANI_PERF_MAIN478_PROOF_SHA"].iter().any(|k|std::env::var_os(k).is_some()){reject!("unexpected_proof_receipt");}
    let scripted=match std::env::var_os("OPENANI_PERF_MAIN478_SCRIPT"){None=>false,Some(v) if requested=="proof" && v=="1"=>true,_=>reject!("script_only_exact_proof")}; 
    // Exact integrated test tuple. All local options move together: proof
    // compares both current-state paths; stock baseline is world mode1; paid
    // baseline (separate fallback only) world mode2; optimized world mode2.
    // No mixed arm or normal unmeasured paid activation.
    let pack494=match std::env::var_os("OPENANI_PERF_PACK494"){
        None if nearest496==0=>0,
        Some(v) if v=="proof"&&nearest496==1&&garment495==0&&requested=="proof"&&scripted&&timing==0=>1,
        Some(v) if v=="off"&&nearest496==0&&garment495==0&&((requested=="off"&&timing==1)||(requested=="on"&&timing==2))=>2,
        Some(v) if v=="on"&&nearest496==2&&garment495==0&&requested=="on"&&timing==2=>3,
        _=>reject!("integrated499_pair"),
    };
    let manual508=requested=="manual";
    if manual508 && (scripted||timing!=0||pack494!=0||nearest496!=0||garment495!=0
        ||std::env::var_os("OPENANI_PERF_PACK494").is_some()
        ||std::env::var("OPENANI_PERF_NEAREST496").as_deref()!=Ok("off")
        ||std::env::var("OPENANI_PERF_GARMENT495").as_deref()!=Ok("off")
        ||std::env::var("OPENANI_PERF_GPU_RESIDENT502").as_deref()!=Ok("manual")
        ||std::env::var("OPENANI_PERF_RADICAL501").as_deref()!=Ok("legacy257")){reject!("radical508_manual_tuple");}
    let resident502=match std::env::var("OPENANI_PERF_GPU_RESIDENT502").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("proof") if pack494==0&&nearest496==0&&garment495==0&&requested=="proof"&&scripted&&timing==0=>true,
        Ok("manual") if manual508=>true,
        _=>reject!("resident502_proof_only"),
    };
    let radical501=match std::env::var("OPENANI_PERF_RADICAL501").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("legacy257") if resident502&&manual508=>true,
        Ok("legacy257") if resident502&&requested=="proof"&&scripted&&timing==0
            &&std::env::var_os("OPENANI_PERF_PACK494").is_none()
            &&std::env::var("OPENANI_PERF_NEAREST496").as_deref()==Ok("off")
            &&std::env::var("OPENANI_PERF_GARMENT495").as_deref()==Ok("off")=>true,
        _=>reject!("radical504_combined_proof_only"),
    };
    let resident510=match std::env::var("OPENANI_PERF_RESIDENT510").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("manual") if manual508&&resident502&&radical501=>{
            let proof=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\CPU506-f60e10bcfd974256ae9224629c339cde\cpu506.log");
            let pin=require!(file_sha(proof,64*1024*1024),"resident510_cpu_proof_read");
            if !same_sha(&pin,"A433F25732A529EC8551D01F77EFAF71ED32AD74DD5B9098BB46E638557C2CFE"){reject!("resident510_cpu_proof_pin");}
            let runtime_proof=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\CPU510-4f75b1e0f0cc405b9d6ec62714b710c8\cpu510.log");
            let runtime_pin=require!(file_sha(runtime_proof,64*1024*1024),"resident510_runtime_cpu_proof_read");
            if !same_sha(&runtime_pin,"8D7A0950AFE34431D76817A41E99104F1A27DDE26C56DB99D359A3DCFB3996E7"){reject!("resident510_runtime_cpu_proof_pin");}
            true
        },
        _=>reject!("resident510_manual_only"),
    };
    // Explicit experimental manual-only admission; this is not an accepted
    // ordinary quality receipt. Read only the exact actual integrated receipts.
    let domain521=match std::env::var("OPENANI_PERF_DOMAIN521").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("manual") if manual508&&resident502&&radical501&&timing==0&&pack494==0&&!scripted=>{
            if !domain521_evidence(){reject!("domain521_manual_diagnostic_pins");}
            true
        },
        _=>reject!("domain521_manual_only"),
    };
    if pack494!=0&&std::env::var("OPENANI_PERF_GARMENT495").as_deref()!=Ok("off"){reject!("integrated499_garment_off");}
    if pack494==2&&std::env::var("OPENANI_PERF_NEAREST496").as_deref()!=Ok("off"){reject!("integrated499_nearest_off");}
    let raw_exe=require!(std::env::current_exe().ok(),"current_exe");
    let raw_slot=require!(raw_exe.parent(),"exe_parent");
    let slot=require!(owned_slot(raw_slot),"owned_slot");
    let exe=require!(adjacent(&raw_exe,&slot,EXE,false),"adjacent_exe");
    require!(env_adjacent("OPENANIMATES_PROFILE",&slot,PROFILE,false),"adjacent_profile");
    require!(env_adjacent("OPENANI_PERF_PREVIEW_CACHE356",&slot,CACHE,true),"adjacent_cache");
    require!(env_adjacent("OPENANIMATES_PHONE_DATA_DIR",&slot,"PhoneData",true),"adjacent_phone");
    require!(env_adjacent("TEMP",&slot,"Temp",true),"adjacent_temp");
    require!(env_adjacent("TMP",&slot,"Temp",true),"adjacent_tmp");
    // Live profile may have been persisted by the app. The immutable adjacent
    // prelaunch copy is the identity shared by seed, proof and paid launch.
    let pin=require!(adjacent(&slot.join(PROFILE_PIN),&slot,PROFILE_PIN,false),"adjacent_profile_pin");
    let bytes=require!(bounded_read(&pin,1024*1024),"profile_pin_read");
    let profile_sha=format!("{:x}",Sha256::digest(&bytes));
    let expected=require!(std::env::var("OPENANI_PERF_COVERAGE466C_PROFILE_SHA").ok(),"profile_pin_sha_env");
    if !same_sha(&expected,&profile_sha){reject!("profile_pin_sha_mismatch");}
    if !allowed_profile(&bytes){reject!("profile_pin_settings");}
    let proof=if requested=="on"||timing!=0{receipt(&slot,&exe,&profile_sha)}else{None};
    if timing!=0&&proof.is_none(){reject!("timing_receipt");}
    let mode=match requested.as_str(){"proof"=>1,"off"|"manual"=>2,"on" if proof.is_some()=>3,
        "on"=>{eprintln!("MAIN478 guard reject stage=paid_receipt; ordinary stock fallback");2},_=>reject!("mode_unreachable")};
    let resident526=match std::env::var("OPENANI_PERF_RESIDENT526").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("manual") if manual508&&resident502&&resident510&&radical501&&domain521&&timing==0&&pack494==0&&!scripted=>{
            let prior=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN526-ACTOR-PROOF-9bf9ca6d46054aadb9b984a88bb0ff73\offscreen526-actor-integrated-diagnostic-receipt.json");
            let pin=require!(file_sha(prior,16*1024*1024),"resident526_prior_native_diagnostic_read");
            if !same_sha(&pin,"56C773422F71233B27257EDFD1A10A9DEE5F26DE36CCA4C86BC817C31E4EF571"){
                reject!("resident526_prior_native_diagnostic_pin");
            }
            let combined=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN528-ACTOR-PROOF-fb3fabf6032a4da797e4c69c93331f14\offscreen528-actor-integrated-diagnostic-receipt.json");
            let data=require!(bounded_read(combined,1024*1024),"resident528_combined_diagnostic_read");
            if !same_sha(&format!("{:x}",Sha256::digest(&data)),"D6CF06A1A10D2F36681AACB55A199B1F666F0FFD7DD908494A8F9297BB04D97E"){reject!("resident528_combined_receipt_pin");}
            let v=require!(serde_json::from_slice::<serde_json::Value>(&data).ok(),"resident528_combined_receipt_parse");
            if jstr(&v,"schema")!=Some("offscreen528-actor-integrated-raster-diagnostic-v1")
                ||v.get("ab_exact").and_then(|x|x.as_bool())!=Some(true)
                ||v.get("actual_caster_d24_exact").and_then(|x|x.as_bool())!=Some(true)
                ||v.get("actual_caster_d24_sha").and_then(|x|x.as_str())!=Some("1ee87c6844ff0bf9a3ab68c4b38cce42e78a8b364cbfb54ba527d87a6dae9305")
                ||v.get("expanded_lanes_exact").and_then(|x|x.as_u64())!=Some(24)
                ||v.get("actual_sidecar_caster_indices").and_then(|x|x.as_u64())!=Some(80760)
                ||v.get("actual_sidecar_color_indices").and_then(|x|x.as_u64())!=Some(156870)
                ||v.get("actual_candidate_issues").and_then(|x|x.as_u64())!=Some(2)
                ||v.get("actual_candidate_indices").and_then(|x|x.as_u64())!=Some(456861)
                ||v.get("gpu_skin_math").and_then(|x|x.as_bool())!=Some(false)
                ||v.get("ac_stock_exact").and_then(|x|x.as_bool())!=Some(false)
                ||v.get("quality_promoted").and_then(|x|x.as_bool())!=Some(false)
                ||v.get("native_context_destroyed").and_then(|x|x.as_bool())!=Some(true)
                ||v.get("owned_pid_exited").and_then(|x|x.as_bool())!=Some(true)
                ||v.get("external_owned_hwnds_zero").and_then(|x|x.as_bool())!=Some(true){reject!("resident528_combined_diagnostic_contract");}
            let folder=require!(combined.parent(),"resident528_combined_folder");
            for (name,sha) in [("offscreen528.stdout.log","140DE5AFE922140D5BC3C4BA62531A066B35C8CEE67E3F55568DAF59F9B4CD09"),
                ("offscreen528.stderr.log","A5AA84117977B95FF17EECFAC7D1D486A10BA770057B02E41A6A684E0A1B864A"),
                ("external-exit.json","483CFDD4ACA5ADE64A8B6E09445A58B4D9995124726BF0194721B1A758E510C6")]{
                let got=require!(file_sha(&folder.join(name),64*1024*1024),"resident528_combined_raw_read");
                if !same_sha(&got,sha){reject!("resident528_combined_raw_pin");}
            }
            // A/B full exact; stock A/C one-LSB noise, explicitly manual only.
            // Strict full quality receipt absent. Require actual distinct 528t
            // timing receipt before any private experimental activation.
            let timing_path=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN528T-ACTOR-TIMING-6e00f143d1384db0aa8fd6fab1f78688\offscreen528t-integrated-gpu-timing-diagnostic-receipt.json");
            let bytes=require!(bounded_read(timing_path,1024*1024),"resident529_timing_receipt_read");
            if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),"3BDF132171AC4FE35565F1F6A70B34C661A44E5DFCE476C8FC400BB8C216D5C6"){reject!("resident529_timing_receipt_pin");}
            let t=require!(serde_json::from_slice::<serde_json::Value>(&bytes).ok(),"resident529_timing_receipt_parse");
            if jstr(&t,"schema")!=Some("offscreen528t-integrated-gpu-timing-diagnostic-v1")
                ||jstr(&t,"prior_combined_proof_sha256")!=Some("D6CF06A1A10D2F36681AACB55A199B1F666F0FFD7DD908494A8F9297BB04D97E")
                ||t.get("test_exit").and_then(|x|x.as_u64())!=Some(0)
                ||t.get("actual_resident_caster_indices").and_then(|x|x.as_u64())!=Some(80760)
                ||t.get("actual_resident_color_indices").and_then(|x|x.as_u64())!=Some(156870)
                ||t.get("candidate_indices_per_on_draw").and_then(|x|x.as_u64())!=Some(456861)
                ||t.get("candidate_issues_per_on_draw").and_then(|x|x.as_u64())!=Some(2)
                ||t.get("gameplay_fps_measured").and_then(|x|x.as_bool())!=Some(false){reject!("resident529_timing_contract");}
            for key in ["diagnostic_only","combined_sidecar_domain521","native_warm_actor_six_floats","actual_gpu_timestamps",
                "all_issue_ledgers_equal","seed_exact_per_batch","native_context_destroyed","owned_pid_exited","external_owned_hwnds_zero",
                "no_quality_claim","promotion_not_claimed","finalized_from_existing_pinned_logs"]{
                if t.get(key).and_then(|x|x.as_bool())!=Some(true){reject!("resident529_timing_flags");}
            }
            let stats=require!(t.get("stats"),"resident529_timing_stats");
            for arm in ["A0","B","A1"]{
                if stats.get(arm).and_then(|s|s.get("samples")).and_then(|x|x.as_u64())!=Some(24){reject!("resident529_timing_samples");}
            }
            for k in ["p50_ms","p90_ms","p99_ms"]{
                let metric=|arm:&str|stats.get(arm).and_then(|s|s.get(k)).and_then(|x|x.as_f64()).filter(|v|v.is_finite()&&*v>0.);
                let a=require!(metric("A0"),"resident529_timing_value");let b=require!(metric("B"),"resident529_timing_value");
                let c=require!(metric("A1"),"resident529_timing_value");
                if b>=a.min(c){reject!("resident529_timing_nonpositive");}
            }
            let folder=require!(timing_path.parent(),"resident529_timing_folder");
            for (name,sha) in [("offscreen528t.stdout.log","A8F53837072EA09C46F6C896673FE8001C6BDF9E2061DF2ABC9187CC0EAA562E"),
                ("offscreen528t.stderr.log","DF75D8CC57F498F171984ADD399F8040CB35CD0D209D869D63E4ABD23605AE54"),
                ("external-exit.json","0E63868A799DFF9A5F239D9D7124323D010A3923141E52943263DE07C2BE02AA")]{
                let got=require!(file_sha(&folder.join(name),64*1024*1024),"resident529_timing_raw_read");
                if !same_sha(&got,sha){reject!("resident529_timing_raw_pin");}
            }
            let cpu=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\CPU529-4f6f4ef702ee44028e2ced37b4a43474\cpu529.log");
            let cpu_receipt=cpu.with_file_name("cpu529-receipt.json");
            let raw=require!(bounded_read(cpu,64*1024*1024),"resident529_cpu_log");
            if !same_sha(&format!("{:x}",Sha256::digest(&raw)),"78655BAE530505E570DD1CDA6A8B2DF9546E8394DDF07BFA6DC1F672F3FEE326")
                ||!same_sha(&require!(file_sha(&cpu_receipt,1024*1024),"resident529_cpu_receipt"),"E16DD6AA004EDD7C881CB8BBB2EF5EFD0A85C05A0544BEC1E0CA3D463A038D52"){reject!("resident529_cpu_proof_pin");}
            let text=require!(std::str::from_utf8(&raw).ok(),"resident529_cpu_proof_utf8");
            if !text.contains("RESIDENT529CPU PASS poses=384 covered=358 min_tri=26920 bind_tri=26920 queries=2016 hits=2016 crowns=864 brushes=2016 edge_samples=576 ties=1484 fallback=26 exact=true actual_runtime_omission=true current_snapshot=true packet_bounds_exact=true expanded_24_lanes=28912080 cpu_sidecar_actual=true no_window=true no_gl=true")
                ||!text.contains("test result: ok. 1 passed; 0 failed;"){reject!("resident529_cpu_proof_contract");}
            true
        },
        _=>reject!("resident526_manual_combined_only"),
    };
    let resident531=match std::env::var("OPENANI_PERF_RESIDENT531").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("manual") if resident526&&manual508&&resident510&&domain521=>{
            let cpu=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\CPU531-dec0aa5f2cdc4f1da2b797a1666e5c62\cpu531.log");
            let receipt=cpu.with_file_name("cpu531-receipt.json");
            let raw=require!(bounded_read(cpu,64*1024*1024),"resident531_cpu_log");
            if !same_sha(&format!("{:x}",Sha256::digest(&raw)),"8E51589EC9D1D7356D7B71A18B05DA972B7FADA3AC4217B348CFEAEF69383E80")
                ||!same_sha(&require!(file_sha(&receipt,1024*1024),"resident531_cpu_receipt"),"DA7C6F527AD5BEBC9CCA4C92697A47B966DB1FB6B0AB1EBDC6395C57C291D4A2"){reject!("resident531_cpu_proof_pin");}
            let text=require!(std::str::from_utf8(&raw).ok(),"resident531_cpu_proof_utf8");
            if !text.contains("RESIDENT531CPU PASS poses=384 covered=358 min_tri=26920 bind_tri=26920 queries=2016 hits=2016 crowns=864 brushes=2016 edge_samples=576 ties=1484 fallback=26 exact=true actual_runtime_omission=true current_snapshot=true packet_bounds_exact=true expanded_24_lanes=28912080 cpu_sidecar_actual=true direct_materialize_poses=358 touch_fallback_poses=26 exact_direct_into=true no_window=true no_gl=true") || !text.contains("RESIDENT531 MATERIALIZED direct_into=true")
                ||!text.contains("test result: ok. 1 passed; 0 failed;"){reject!("resident531_cpu_proof_contract");}
            eprintln!("RESIDENT531 MANUAL CPU proof_exact=true direct_materialize_p99_ms=4.1071 prior_p99_ms=7.5848 touch_fallback_p99_ms=18.8483 no_display_fps_claim=true");
            true
        },
        _=>reject!("resident531_manual_sidecar_only"),
    };
    let garment532=match std::env::var("OPENANI_PERF_GARMENT532").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("manual") if resident531&&resident526&&manual508&&resident510&&domain521=>{
            let cpu=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\CPU534B-3774b99e92c44af4af2730f75579e6c6\cpu534.log");
            let receipt=cpu.with_file_name("cpu534-receipt.json");
            let raw=require!(bounded_read(cpu,64*1024*1024),"resident534_cpu_log");
            if !same_sha(&format!("{:x}",Sha256::digest(&raw)),"D825D129EC764973BBE4D83E757B2CA8C6816643FC979B1AEF66256532FD8656")
                ||!same_sha(&require!(file_sha(&receipt,1024*1024),"resident534_cpu_receipt"),"5F43E72BC7E614260756EFB1871F674EF9E532F31FF199BFCA399DAE49C38B97"){reject!("resident534_cpu_proof_pin");}
            let text=require!(std::str::from_utf8(&raw).ok(),"resident534_cpu_proof_utf8");
            if !text.contains("RESIDENT534CPU PASS poses=384 covered=358 min_tri=26920 bind_tri=26920 queries=2016 hits=2016 crowns=864 brushes=2016 edge_samples=576 ties=1484 fallback=26 exact=true actual_runtime_omission=true current_snapshot=true packet_bounds_exact=true expanded_24_lanes=28912080 cpu_sidecar_actual=true direct_materialize_poses=358 touch_fallback_poses=26 exact_direct_into=true paid_overlap=[358, 358, 358, 358, 358, 796456, 1869311, 0] exact_current_input=true no_window=true no_gl=true") || !text.contains("RESIDENT531 MATERIALIZED direct_into=true")
                ||!text.contains("GARMENT532 PAID part=")||!text.contains("test result: ok. 1 passed; 0 failed;"){reject!("resident534_cpu_proof_contract");}
            eprintln!("RESIDENT534 MANUAL CPU combined_exact=true p99_ms=10.0092 prior_p99_ms=12.9182 direct_materialize_p99_ms=3.2893 no_display_fps_claim=true");
            true
        },
        _=>reject!("resident534_manual_combined_only"),
    };
    let room_only547=match std::env::var_os("OPENANI_ROOM_ONLY547"){None=>false,Some(v) if v=="1"&&manual508&&std::env::var_os("OPENANIMATES_AVATAR").is_none()=>true,_=>reject!("room_only547_mode")};
    if room_only547 {
        let path=require!(adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false),"room_only547_intent");
        let bytes=require!(bounded_read(&path,1024*1024),"room_only547_intent_read");
        let intent:serde_json::Value=require!(serde_json::from_slice(&bytes).ok(),"room_only547_intent_json");
        if !jtrue(&intent,"no_miyabi")||!same_sha(&profile_sha,"B31DB03791830A37F1F052B4AA45E6E9298B907B984C79C07848BE50BE0C46E1"){reject!("room_only547_intent_profile");}
        eprintln!("ROOM_ONLY547 private intent approved=true avatar_env=false profile_exact=true");
    }
    let rear_standing=if manual508{
        if !resident502||!resident510||!resident526||!resident531||!garment532||!domain521||timing!=0||scripted{reject!("rear543_prerequisite");}
        require!(rear543_proof(&slot,&exe,&profile_sha),"rear543_cpu_native_intent_pin");
        eprintln!("REAR543 GUARD manual_actor_rear_exact=true native_fixture=bedroom cpu_pose_exact=true ordinary_full_quality_unproven=true no_display_fps_claim=true");
        true
    }else{false};
        let domain521=domain521&&resident526; if domain521{eprintln!("DOMAIN529 MANUAL EXPERIMENT combined_ab_exact=true real_sidecar_caster_exact=true stock_ac_nondeterministic=true ordinary_quality_pending=true explicit_manual=true no_promotion=true");}
    if manual508{eprintln!("RADICAL508 guard manual_only=true no_script=true no_timing=true legacy257_requested=true resident502_requested=true native_actor_parity_pending=true quality_unproven=true");}
    else{eprintln!("MAIN478 private foreground slot mode={mode} warm_only=true profile={profile_sha} regions={}",proof.as_ref().map_or(0,|p|p.regions));}
    if timing!=0{eprintln!("MAIN486 guard validated arm={} proof_route_sha256={}",requested,proof.as_ref().unwrap().route);}
    if pack494!=0{
        let arm=match (pack494,timing){(1,0)=>"proof",(2,1)=>"stock",(2,2)=>"samepaid",(3,2)=>"optimized",_=>reject!("integrated499_unreachable")};
        eprintln!("MAIN499 guard arm={arm} world_mode={timing} pack={} nearest={} garment=off",["none","proof","off","on"][pack494 as usize],["off","proof","on"][nearest496 as usize]);
        eprintln!("PACK494 guard arm={} world_mode={timing} world_stock={}",["none","proof","off","on"][pack494 as usize],timing==1);
    }
    if radical501&&!manual508{eprintln!("RADICAL504 guard combined_proof=true legacy257_requested=true resident502_requested=true timing=false native_actor_parity_pending=true");}
    #[cfg(not(test))]
    {crate::ui::rig::approve_garment495(garment495);crate::ui::rig::approve_nearest496(nearest496);crate::ui::rig::approve_resident502(resident502&&resident526);crate::ui::rig::approve_resident510(resident510&&resident526);crate::ui::rig::approve_resident526(resident526);crate::ui::rig::approve_resident531(resident531);crate::ui::rig::approve_garment532(garment532);crate::ui::rig::approve_rear_standing(rear_standing);}
    Some(Trial{mode,profile_sha,proof,scripted,timing,pack494,radical501,manual508,domain521,rebase551:false})
}
fn get()->Option<&'static Trial>{TRIAL.get_or_init(trial).as_ref()}
/// True only for validated private trial slots. Enables existing ordinary stock path for
/// all arms (including invalid paid receipt fallback); canonical unchanged.
pub(super) fn slot_valid()->bool{get().is_some()}
pub(super) fn room_only547_allowed()->bool{std::env::var("OPENANI_ROOM_ONLY547").as_deref()==Ok("1") && get().is_some()}
pub(super) fn rebase551_allowed()->bool{std::env::var("OPENANI_PERF_REBASE551").as_deref()==Ok("native-both") && get().is_some_and(|x|x.rebase551)}
/// 0 disabled, 1 actual native proof, 2 stock control/fallback, 3 paid native MAIN.
pub(super) fn mode()->u8{get().map_or(0,|x|x.mode)}
/// All validated ordinary arms use the mandatory warm-only coverage cache.
pub(super) fn warm_requested()->bool{get().is_some_and(|x|!x.manual508)}
pub(super) fn profile_pin_sha()->Option<&'static str>{get().map(|x|x.profile_sha.as_str())}
/// Only paid mode yields a lane pin; proof uses live calibration.
pub(super) fn lane_pin()->Option<&'static str>{get().and_then(|x|x.proof.as_ref()).map(|p|p.lane.as_str())}
/// Paid region bitmask, zero in proof/off. Region classifier remains renderer-owned.
pub(super) fn approved_regions()->u8{get().and_then(|x|x.proof.as_ref()).map_or(0,|p|p.regions)}

/// Exact accepted per-region stable scene/light scope from actual same-binary foreground proof.
pub(super) fn region_scope_sha(leg:usize)->Option<&'static str>{get().and_then(|x|x.proof.as_ref()).and_then(|p|p.scopes.get(leg)).and_then(|s|s.as_deref())}

/// Explicit private script only in validated proof mode, never paid/off.
pub(super) fn scripted()->bool{get().is_some_and(|x|x.mode==1&&x.scripted)}

/// 0 none, 1 explicit validated OFF timing, 2 explicit validated ON timing.
/// Normal paid mode (without timing opt-in) never starts the timing script.
pub(super) fn timing_mode()->u8{get().map_or(0,|x|x.timing)}
pub(super) fn route_pin()->Option<&'static str>{get().and_then(|x|x.proof.as_ref()).map(|p|p.route.as_str())}

/// 0 none, 1 current-byte proof, 2 stock pack, 3 candidate pack.
/// Both nearest and pack must be paired in the private 499 integrated route.
pub(super) fn pack494_mode()->u8{get().map_or(0,|x|x.pack494)}

/// Legacy shader experiment only in independently validated resident502 proof.
/// Never bypass the native foreground, source pins, cache or receipt guards.
pub(super) fn radical501_proof_allowed()->bool{get().is_some_and(|x|x.mode==1&&x.scripted&&x.timing==0&&x.pack494==0&&x.radical501)}

/// Explicit manual prototype, never a paid or proof route.
pub(super) fn radical501_manual_allowed()->bool{get().is_some_and(|x|x.mode==2&&x.manual508&&!x.scripted&&x.timing==0&&x.pack494==0&&x.radical501)}

pub(super) fn domain521_manual_allowed()->bool{get().is_some_and(|x|x.mode==2&&x.manual508&&x.radical501&&x.domain521&&!x.scripted&&x.timing==0&&x.pack494==0)}
// 553 uses the already admitted 551 private slot; no new environment escape.
pub(super) fn corridor553_allowed()->bool{
    static MODE:OnceLock<bool>=OnceLock::new();
    *MODE.get_or_init(||{
        fn check()->Option<()>{
            const SHA:&str="3C5AB92628C8075086DA7AF82E61E3B11D3C9C75B43C293136495B590EA3BC12";
            const P:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY552-CORRIDOR-aa096d46af2745509907346260bdde80\corridor552-receipt.json";
            if !rebase551_allowed(){return None;}let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
            let path=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;let intent:serde_json::Value=serde_json::from_slice(&bounded_read(&path,1024*1024)?).ok()?;
            if !jtrue(&intent,"corridor553_experimental")||!same_sha(jstr(&intent,"corridor553_receipt_sha256")?,SHA){return None;}
            let p=Path::new(P);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),SHA){return None;}let j:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
            if jstr(&j,"schema")!=Some("current366-corridor552-aa-b-native-diagnostic-v1")||!same_sha(jstr(&j,"manifest_sha256")?,"1973851A584BE9DF0388BBA877C02FA46BBC2D6D3B1BFA4C1B936D09976D53F5")||!same_sha(jstr(&j,"exe_sha256")?,"EE9C69ABAFD6EE52EDB2850B658BF66150A19A701E124193E98F69FC715F5C39")||jstr(&j,"typed_schema")!=Some("47c3b6f615ea3d7926d82545fee893900ebfbe47bc30b56f60263371305f8de3")||j.get("typed_elements")?.as_u64()!=Some(207)||j.get("ordinary_promotion_claimed")?.as_bool()!=Some(false)||j.get("display_fps_claimed")?.as_bool()!=Some(false)||!["external_pid_absent","no_visible","no_focus","no_present"].iter().all(|k|jtrue(&j,k))||j.get("owned_hwnds")?.as_u64()!=Some(0){return None;}
            let views=j.get("views")?.as_object()?;if views.len()!=4{return None;}let compare=j.get("comparison")?;
            for (name,eligible,indices,seen) in [("corridor_open",1440,31060800,"3f"),("flight_overview",1440,31060800,"3f"),("bedroom_open",240,1108800,"10"),("kitchen_open",720,19654560,"2c")]{let v=views.get(name)?;let a=v.get("A")?;let b=v.get("B")?;let c=v.get("C")?;let cmp=compare.get(name)?;
                if !jtrue(cmp,"route_exact")||a.get("routes")?!=b.get("routes")?||b.get("routes")?!=c.get("routes")?||a.get("routes")?.as_object()?.len()!=26||b.get("quality")?!=c.get("quality")?||b.get("quality")?.as_array()?.len()!=2{return None;}
                if name!="kitchen_open"{if !jtrue(cmp,"quality_exact")||a.get("quality")?!=b.get("quality")?{return None;}}else{if cmp.get("quality_exact")?.as_bool()!=Some(false){return None;}for (x,y) in a.get("quality")?.as_array()?.iter().zip(b.get("quality")?.as_array()?){if x.get("depth")?!=y.get("depth")?{return None;}}}
                for (arm,on) in [(a,false),(b,true),(c,false)]{if arm.get("frames")?.as_u64()!=Some(240)||arm.get("eligible")?.as_u64()!=Some(eligible)||arm.get("indices")?.as_u64()!=Some(indices)||jstr(arm,"seen")!=Some(seen)||arm.get("paid")?.as_u64()!=Some(if on{eligible}else{0})||arm.get("paid_indices")?.as_u64()!=Some(if on{indices}else{0}){return None;}}
                if matches!(name,"corridor_open"|"flight_overview")&&(cmp.get("gain90_percent")?.as_f64()?<=0.||cmp.get("gain99_percent")?.as_f64()?<=0.){return None;}
            }
            Some(())
        }
        let ok=check().is_some();if ok{eprintln!("CORRIDOR553 GUARD exact_552_native_receipt=true schema207=true kitchen_B_C_exact=true kitchen_A_C_variance=true no_promotion=true");}else if rebase551_allowed(){eprintln!("CORRIDOR553 GUARD_REJECT original_551_fallback=true");}ok
    })
}
pub(super) fn bath555_allowed()->bool{
    static MODE:OnceLock<bool>=OnceLock::new();
    *MODE.get_or_init(||{
        fn check()->Option<()>{
            const SHA:&str="3A4F2E25320F2EA2EED78D118A746FF7CBEDE7B9FB581BCE0EB7C1461BABF019";
            const P:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY554-BATH-4902ec82029548049020631c0785f104\bath554-recovered-receipt.json";
            if !rebase551_allowed(){return None;}let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
            let intent:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;if !jtrue(&intent,"bath555_experimental")||!same_sha(jstr(&intent,"bath555_receipt_sha256")?,SHA){return None;}
            let p=Path::new(P);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),SHA){return None;}let j:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
            if jstr(&j,"schema")!=Some("current366-bath554-a0-aba-native-diagnostic-v1")||!same_sha(jstr(&j,"manifest_sha256")?,"18BCD79184ACE4C42F95C6EA092E7B0CDC21325665DF4996535E4F6BC2263826")||!same_sha(jstr(&j,"exe_sha256")?,"29B225FEA2AC76706FBA200CBFE781710917EA7F9110ED621C54561E53D23DAF")||jstr(&j,"typed_schema")!=Some("b7d34d31e41db77fff5e57998c0b59f300bf5f63b8c3bcbce018efd502b028c9")||j.get("typed_elements")?.as_u64()!=Some(439)||j.get("actual_af")?.as_u64()!=Some(16)||j.get("ordinary_promotion_claimed")?.as_bool()!=Some(false)||j.get("display_fps_claimed")?.as_bool()!=Some(false)||!["external_pid_absent","no_visible","no_focus","no_present","recovered_after_wrapper_parameter_collision"].iter().all(|k|jtrue(&j,k))||j.get("owned_hwnds")?.as_u64()!=Some(0){return None;}
            let views=j.get("views")?.as_object()?;if views.len()!=3{return None;}let compare=j.get("comparison")?;
            for (name,access) in [("bath_open","[0.26, 0.26, 0.0, 1.0]"),("bath_closed_night","[0.0, 0.0, 0.0, 0.0]"),("flight_overview","[0.13, 0.13, 0.0, 0.5]")]{let v=views.get(name)?;let a0=v.get("A0")?;let a=v.get("A")?;let b=v.get("B")?;let c=v.get("C")?;let cmp=compare.get(name)?;
                if !["quality_exact","split_control_exact","route_exact"].iter().all(|k|jtrue(cmp,k))||cmp.get("splits")?.as_u64()!=Some(0)||cmp.get("paid")?.as_u64()!=Some(240)||a0.get("quality")?.as_array()?.len()!=2||a0.get("routes")?.as_object()?.len()!=26{return None;}
                for (arm,on) in [(a0,false),(a,false),(b,true),(c,false)]{if jstr(arm,"access")!=Some(access)||arm.get("quality")?!=a0.get("quality")?||arm.get("routes")?!=a0.get("routes")?||arm.get("frames")?.as_u64()!=Some(240)||arm.get("eligible")?.as_u64()!=Some(240)||arm.get("indices")?.as_u64()!=Some(42384960)||arm.get("splits")?.as_u64()!=Some(0)||arm.get("paid")?.as_u64()!=Some(if on{240}else{0})||arm.get("paid_indices")?.as_u64()!=Some(if on{42384960}else{0}){return None;}}
                if name.starts_with("bath_")&&(cmp.get("gain90_percent")?.as_f64()?<19.||cmp.get("gain99_percent")?.as_f64()?<19.){return None;}
            }
            Some(())
        }
        let ok=check().is_some();if ok{eprintln!("BATH555 GUARD exact_554_native_AF16_receipt=true schema439=true a0_aba_exact=true split_zero=true no_promotion=true");}else if rebase551_allowed(){eprintln!("BATH555 GUARD_REJECT original_fallback=true");}ok
    })
}
pub(super) fn kitchen556_allowed()->bool{
    static MODE:OnceLock<bool>=OnceLock::new();
    *MODE.get_or_init(||{
        fn check()->Option<()>{
            const SHA:&str="D82A47347915D0DCABE8C2489CC8963244BBDEB48E5EC915D3565B7056B345A9";
            const P:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY553-KITCHEN-91a970f8da5045f3887b8472c07737bb\kitchen553-receipt.json";
            if !rebase551_allowed(){return None;}let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;let intent:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;if !jtrue(&intent,"kitchen556_experimental")||!same_sha(jstr(&intent,"kitchen556_receipt_sha256")?,SHA){return None;}
            let p=Path::new(P);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),SHA){return None;}let j:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
            if jstr(&j,"schema")!=Some("current366-kitchen553-aa-b-native-diagnostic-v1")||!same_sha(jstr(&j,"manifest_sha256")?,"FA02511C76E77EE2578D386AA5232274DED808FF74CAB418248F13BC833EA78D")||!same_sha(jstr(&j,"exe_sha256")?,"8A75E7154A60AF1C7F50BC8994054C239C857FC28CDC515F9C1AEE01309CBC72")||jstr(&j,"typed_schema")!=Some("c22c4036e522fd43eb6d46b00fc915163d2c91bfc36b907ded32c2f94f5c63d4")||j.get("typed_elements")?.as_u64()!=Some(410)||jstr(&j,"actual_vs")!=Some("22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95")||jstr(&j,"actual_stock_fs")!=Some("09ae4e61132be11e20ba57591c7cceff5b5e002fca4add97a10f8eba638077c9")||jstr(&j,"actual_candidate_fs")!=Some("5dba110678a1696e70133e0ac81feee68e8449ac3223556f94d7dec3670a3968")||j.get("raw86_exact_range")?.as_array()?.iter().filter_map(|x|x.as_u64()).ne([2750745,3077280])||j.get("strict_full_frame_exact")?.as_bool()!=Some(false)||j.get("quality_promoted")?.as_bool()!=Some(false)||j.get("ordinary_promotion_claimed")?.as_bool()!=Some(false)||j.get("display_fps_claimed")?.as_bool()!=Some(false)||!["external_pid_absent","no_visible","no_focus","no_present","strict_all_opaque_target_exact","all_routes_shadow_exact","no_tolerance"].iter().all(|k|jtrue(&j,k))||j.get("owned_hwnds")?.as_u64()!=Some(0){return None;}
            let views=j.get("views")?.as_object()?;if views.len()!=3{return None;}let compare=j.get("comparison")?;
            for name in ["kitchen_open","kitchen_closed","kitchen_partial_night"]{let v=views.get(name)?;let a=v.get("A")?;let b=v.get("B")?;let c=v.get("C")?;let cmp=compare.get(name)?;if !["strict_opaque_target_exact","route_exact","shadow_exact"].iter().all(|k|jtrue(cmp,k))||cmp.get("full_frame_exact")?.as_bool()!=Some(false)||cmp.get("gain90_percent")?.as_f64()?<=0.||cmp.get("gain99_percent")?.as_f64()?<=0.||cmp.get("eligible")?.as_u64()!=Some(180)||cmp.get("paid")?.as_u64()!=Some(180)||a.get("routes")?.as_object()?.len()!=26{return None;}
                for (arm,on) in [(a,false),(b,true),(c,false)]{if arm.get("routes")?!=a.get("routes")?||arm.get("shadow")?!=a.get("shadow")?||arm.get("frames")?.as_u64()!=Some(180)||arm.get("eligible")?.as_u64()!=Some(180)||arm.get("indices")?.as_u64()!=Some(58776300)||arm.get("paid")?.as_u64()!=Some(if on{180}else{0})||arm.get("paid_indices")?.as_u64()!=Some(if on{58776300}else{0}){return None;}for stage in ["pre_target","post_target","post_opaque"]{let q=arm.get("quality")?.get(stage)?;if q.as_array()?.len()!=2||q!=a.get("quality")?.get(stage)?||!jtrue(cmp.get("stages")?.get(stage)?,"all_exact"){return None;}}let f=arm.get("quality")?.get("final")?.as_array()?;let aa=a.get("quality")?.get("final")?.as_array()?;if f.len()!=2||aa.len()!=2||f.iter().zip(aa).any(|(x,y)|x.get("depth")!=y.get("depth")||x.get("lane")!=y.get("lane")||x.get("positions")!=y.get("positions")){return None;}}
                if a.get("quality")?.get("final")?==c.get("quality")?.get("final")?{return None;}
            }Some(())
        }
        let ok=check().is_some();if ok{eprintln!("KITCHEN556 GUARD exact_553_opaque_native_receipt=true schema410=true final_D24_exact=true natural_final_RGB_variance=true no_promotion=true");}else if rebase551_allowed(){eprintln!("KITCHEN556 GUARD_REJECT original_fallback=true");}ok
    })
}
// Mirror558 opt-in is strictly private and independent of other accumulated aliases.
// Unknown native export evidence cannot admit this experimental arm.
const MIRROR558_PROOF_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNMIRROR555-current_stock-f1b55603a21e4f2e9e85701a85c8afcc\mirror555-receipt.json";
const MIRROR558_PROOF_SHA:&str="F826998DC21F02E9EC67E28C727D21C3406D42CBCD3C7D6C3BCA8F32DF7B6769";
const MIRROR558_EXPORT_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN555-CACHE-95c12cc9f8884118b4ef50d5c98d19e4\mirror555-cache-export-receipt.json";
const MIRROR558_EXPORT_SHA:&str="D9B12E716158F510996ED423DFF7A88B0440428A326425E4E70C0BA43B1474AE";
const MIRROR558_EXPORT_MANIFEST:&str="1529B9FB06B92CA6B41B158C586D7F450DD56CF4498749E3300FBC1ACF17EF04";
const MIRROR558_EXPORT_EXE:&str="0523288FEEB503C7EB1F3FEE2664A30DE1F14043A16A05F17E8D8C7C8184DB73";
const MIRROR558_EXPORT_COMPILE:&str="61A1E255D125657489882FB235492A80FF80AB35433F7CD1DEE90D4792650E0D";
const MIRROR558_KEY:&str="32b6654920ee2dae784dde010d01ae9707e5b3eeacdc12463ad404705d24c8ae";
const MIRROR558_BIN_SHA:&str="0c2ea876a482b2f95fed9bd7ed50cda62c982d837129ddacf2c366b2cdc0f094";
const MIRROR558_SCHEMA:&str="5ac342206a5cfcbff08d54d2688729cd26afd35a56adbb804ef5886626ca7b6a";
const MIRROR558_UNIFORMS:usize=191;
pub(super) fn mirror558_cache_pin()->Option<(&'static str,&'static str,usize,&'static str)>{mirror558_allowed().then_some((MIRROR558_KEY,MIRROR558_BIN_SHA,MIRROR558_UNIFORMS,MIRROR558_SCHEMA))}
pub(super) fn mirror558_allowed()->bool{
 static MODE:OnceLock<bool>=OnceLock::new();
 *MODE.get_or_init(||{
  fn check()->Option<()>{
   if !rebase551_allowed()||MIRROR558_UNIFORMS==0||[MIRROR558_EXPORT_SHA,MIRROR558_EXPORT_MANIFEST,MIRROR558_EXPORT_EXE,MIRROR558_EXPORT_COMPILE,MIRROR558_KEY,MIRROR558_BIN_SHA,MIRROR558_SCHEMA].iter().any(|s|s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit())){return None;}
   let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
   let intent:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
   if !jtrue(&intent,"mirror558_experimental")||!same_sha(jstr(&intent,"mirror558_receipt_sha256")?,MIRROR558_PROOF_SHA)||!same_sha(jstr(&intent,"mirror558_export_receipt_sha256")?,MIRROR558_EXPORT_SHA)||!same_sha(jstr(&intent,"mirror558_cache_sha256")?,MIRROR558_BIN_SHA)||intent.get("mirror558_cache_seed_count")?.as_u64()!=Some(1){return None;}
   let read=|raw:&str,sha:&str|->Option<serde_json::Value>{let p=Path::new(raw);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),sha){return None;}serde_json::from_slice(&bytes).ok()};
   let j=read(MIRROR558_PROOF_PATH,MIRROR558_PROOF_SHA)?;
   if jstr(&j,"schema")!=Some("current366-mirror555-aba-native-diagnostic-v1")||!same_sha(jstr(&j,"manifest_sha256")?,"EEFC865C0C088D31CB6D7A76A5FBFFE65B284A6050CE25F3D35FDEF1746FC229")||!same_sha(jstr(&j,"exe_sha256")?,"CE0EDE42AE495A5E42A3EC5165837EF86AD31FD23421066C8675DDDFCC45337A")||j.get("quality_promoted")?.as_bool()!=Some(false)||j.get("ordinary_fps_claimed")?.as_bool()!=Some(false)||!["all_atlas_exact","all_final_exact","all_routes_shadow_exact","no_tolerance","diagnostic_not_throughput","external_pid_absent","no_visible","no_focus","no_present"].iter().all(|k|jtrue(&j,k))||j.get("owned_hwnds")?.as_u64()!=Some(0){return None;}
   let views=j.get("views")?.as_object()?;if views.len()!=3{return None;}let compare=j.get("comparison")?;
   for name in ["bath_open","bath_closed_night","flight_overview"]{
    let v=views.get(name)?;let a=v.get("A")?;let b=v.get("B")?;let c=v.get("C")?;let cmp=compare.get(name)?;
    let active=name!="flight_overview";let eligible=if active{[180u64,180]}else{[0,0]};
    for field in ["atlas","quality","actual_routes","actual_shadow"]{if a.get(field)?!=b.get(field)?||a.get(field)?!=c.get(field)?||!jtrue(cmp.get("exact")?.get(field)?,"all_exact"){return None;}}
    for (arm,on) in [(a,false),(b,true),(c,false)]{
      if arm.get("frames")?.as_u64()!=Some(180)||arm.get("rendered")?.as_u64()!=Some(if active{180}else{0})||arm.get("eligible")?.as_array()?.iter().filter_map(|x|x.as_u64()).ne(eligible)||arm.get("paid")?.as_array()?.iter().filter_map(|x|x.as_u64()).ne(if on{eligible}else{[0,0]})||arm.get("actual_routes")?.as_object()?.len()!=26||arm.get("quality")?.as_array()?.len()!=2{return None;}
    }
    if active{if cmp.get("mirror_p90_gain_percent")?.as_f64()?<=0.||cmp.get("callback_p90_gain_percent")?.as_f64()?<=0.{return None;}let q=|x:&serde_json::Value,key:&str|x.get("phase_percentiles")?.get("bath_mirror")?.get(key)?.as_f64();let ca=q(a,"p99")?;let cb=q(b,"p99")?;let cc=q(c,"p99")?;if !ca.is_finite()||!cb.is_finite()||!cc.is_finite()||cb<=0.||cb>=ca.min(cc){return None;}}
   }
   let e=read(MIRROR558_EXPORT_PATH,MIRROR558_EXPORT_SHA)?;
   if jstr(&e,"schema")!=Some("mirror555-one-native-binary-seed-v1")||!same_sha(jstr(&e,"prior_raster_receipt_sha256")?,MIRROR558_PROOF_SHA)||!same_sha(jstr(&e,"manifest_sha256")?,MIRROR558_EXPORT_MANIFEST)||!same_sha(jstr(&e,"exe_sha256")?,MIRROR558_EXPORT_EXE)||!same_sha(jstr(&e,"compile_receipt_sha256")?,MIRROR558_EXPORT_COMPILE)||e.get("context_profile")?.as_u64()!=Some(1)||e.get("context_flags")?.as_u64()!=Some(0)||e.get("owned_hwnds")?.as_u64()!=Some(0)||!["native_readback","typed_schema_exact","native_binary_reload","no_raster","no_mesh_upload","no_specialist_links","original_pipeline_uncommitted","no_display_fps","external_pid_absent","no_visible","no_focus","no_present"].iter().all(|k|jtrue(&e,k)){return None;}
   let entry=e.get("entry")?;if !same_sha(jstr(entry,"key")?,MIRROR558_KEY)||!same_sha(jstr(entry,"sha256")?,MIRROR558_BIN_SHA)||!same_sha(jstr(entry,"schema_sha")?,MIRROR558_SCHEMA)||entry.get("active_uniforms")?.as_u64()!=Some(MIRROR558_UNIFORMS as u64)||jstr(entry,"vs")!=Some("22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95")||jstr(entry,"fs")!=Some("fb11cbd1424883ae8e70d5188bfd5b375d9a1fa51eff3af828e3854e39bb85df"){return None;}
   Some(())
  }
  let ok=check().is_some();if ok{eprintln!("MIRROR558 GUARD exact_raster_aba=true exact_native_binary=true profile_pin=true no_ordinary_promotion=true");}else if rebase551_allowed(){eprintln!("MIRROR558 GUARD_REJECT original_stock_reflection=true");}ok
 })
}
const FAMILY559_EXPORT_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN559-CACHE-8919535a4a9e457cbb0b1ef6e7132db5\families559-cache-export-receipt.json";
const FAMILY559_EXPORT_SHA:&str="EEE0630EB9A2056EB3CCE1B134731A38FE8145FCA3BC1605CA260837EFFADD9F";
const FAMILY559_EXPORT_MANIFEST:&str="DB234C7C24018BE72211F83DD92A71323DF27F8022F20486EC9EF154BB33590E";
const FAMILY559_EXPORT_EXE:&str="3877FED4519B55E784D9A8C68A4760307A719075D4E3A5119BB10791659A3AD8";
const FAMILY559_EXPORT_COMPILE:&str="38CA82A3A18C66827C9253765C3146C803DD8882C42567720269F146401132B6";
#[derive(Clone,Copy)]
struct Family559Pin {name:&'static str,key:&'static str,sha:&'static str,n:usize,schema:&'static str,vs:&'static str,stock:&'static str,fs:&'static str,family_n:u64,family_schema:&'static str,proof:&'static str}
const FAMILY559_PINS:[Family559Pin;3]=[
 Family559Pin{name:"corridor553",key:"c976db249df6cad453edd496a3bb34beb107b5eb7cdd089a0fbc725e440998ec",sha:"cb2fbe5787608edbb0c8be2575e12ab8ade323c3b75843f8864b6082562336ab",n:85,schema:"bd10b568983158cb4762659d70383d50d8abe3b74214b1ac8f4e2ed25afbaefe",vs:"c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30",stock:"4fb968fda23675d5faa40a558dee1cbc9c65608afb0d71b409b7ce5cc43fc807",fs:"05657be45cb11e173e4b9f838be0060bf762a86c9e6a8e93780bfd29580e88c2",family_n:207,family_schema:"47c3b6f615ea3d7926d82545fee893900ebfbe47bc30b56f60263371305f8de3",proof:"3C5AB92628C8075086DA7AF82E61E3B11D3C9C75B43C293136495B590EA3BC12"},
 Family559Pin{name:"bath555",key:"f066e193efc0a759eeb60ddf4e821a438ab3e17ffe0c2bf660bffbbc517a49e3",sha:"3b8d6efa539c0293f02a80ebb11b1d72d78e57b8be45168e07e5f9d77ff45759",n:196,schema:"2fcb21a1c1beefc3f065a8a1dc3abc2379cd004f433279d2823074d1ee304370",vs:"22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95",stock:"dc4a090586024e38688681df3f10209b19d752b104bad58dd0cef1d410416ac0",fs:"59a388a80119bd3e7538b3f529cfb2b474a1973e775066cf578a52a17cdd8eab",family_n:439,family_schema:"b7d34d31e41db77fff5e57998c0b59f300bf5f63b8c3bcbce018efd502b028c9",proof:"3A4F2E25320F2EA2EED78D118A746FF7CBEDE7B9FB581BCE0EB7C1461BABF019"},
 Family559Pin{name:"kitchen556",key:"a653ee06cc8c468537389d7a04612839eb4a9129f7bef9e46138a63094be837c",sha:"f26aa4bdb97b6c65ce220aadcdd740c2a5d9ee615965865549524b2fa28f39f5",n:187,schema:"966a392f85208bcbd3281125b56dddc84640f369a2cd08a2cb420bec6c43b9cc",vs:"22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95",stock:"09ae4e61132be11e20ba57591c7cceff5b5e002fca4add97a10f8eba638077c9",fs:"5dba110678a1696e70133e0ac81feee68e8449ac3223556f94d7dec3670a3968",family_n:410,family_schema:"c22c4036e522fd43eb6d46b00fc915163d2c91bfc36b907ded32c2f94f5c63d4",proof:"D82A47347915D0DCABE8C2489CC8963244BBDEB48E5EC915D3565B7056B345A9"}
];
fn family559_admitted()->bool{
 static OK:OnceLock<bool>=OnceLock::new();
 *OK.get_or_init(||{
 fn check()->Option<()>{
  if !rebase551_allowed()||[FAMILY559_EXPORT_SHA,FAMILY559_EXPORT_MANIFEST,FAMILY559_EXPORT_EXE,FAMILY559_EXPORT_COMPILE].iter().any(|s|s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit()))||FAMILY559_PINS.iter().any(|p|p.n==0||[p.key,p.sha,p.schema].iter().any(|s|s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit()))){return None;}
  let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
  let intent:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
  if !same_sha(jstr(&intent,"family559_export_sha256")?,FAMILY559_EXPORT_SHA)||intent.get("family559_cache_seed_count")?.as_u64()!=Some(3){return None;}
  let p=Path::new(FAMILY559_EXPORT_PATH);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),FAMILY559_EXPORT_SHA){return None;}let e:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
  if jstr(&e,"schema")!=Some("families559-three-native-binary-seed-v1")||jstr(&e,"mode")!=Some("compact-kind")||!same_sha(jstr(&e,"manifest_sha256")?,FAMILY559_EXPORT_MANIFEST)||!same_sha(jstr(&e,"exe_sha256")?,FAMILY559_EXPORT_EXE)||!same_sha(jstr(&e,"compile_receipt_sha256")?,FAMILY559_EXPORT_COMPILE)||e.get("context_profile")?.as_u64()!=Some(1)||e.get("context_flags")?.as_u64()!=Some(0)||e.get("owned_hwnds")?.as_u64()!=Some(0)||!["native_readback","typed_schema_exact","native_binary_reload","prior_family_schema_exact","no_raster","no_mesh_upload","no_specialist_roster","original_pipeline_uncommitted","no_display_fps","external_pid_absent","no_visible","no_focus","no_present"].iter().all(|k|jtrue(&e,k)){return None;}
  let rows=e.get("entries")?.as_array()?;if rows.len()!=3{return None;}
  for p in FAMILY559_PINS{let mut found=rows.iter().filter(|x|jstr(x,"family")==Some(p.name));let x=found.next()?;if found.next().is_some()||!same_sha(jstr(x,"key")?,p.key)||!same_sha(jstr(x,"sha256")?,p.sha)||!same_sha(jstr(x,"schema_sha")?,p.schema)||x.get("active_uniforms")?.as_u64()!=Some(p.n as u64)||jstr(x,"vs")!=Some(p.vs)||jstr(x,"fs_stock")!=Some(p.stock)||jstr(x,"fs")!=Some(p.fs)||x.get("family_elements")?.as_u64()!=Some(p.family_n)||jstr(x,"family_schema")!=Some(p.family_schema)||!same_sha(jstr(x,"prior_raster_receipt_sha256")?,p.proof)||!same_sha(jstr(intent.get("family559_cache_shas")?,p.name)?,p.sha){return None;}}
  Some(())
 }
 let ok=check().is_some();eprintln!("FAMILY559 GUARD exact_native_export={ok} no_cold_link=true stock_fallback={}",!ok);ok
 })
}
pub(super) fn family559_cache_pin(name:&str)->Option<(&'static str,&'static str,usize,&'static str)>{if !family559_admitted(){return None;}let p=FAMILY559_PINS.iter().find(|p|p.name==name)?;Some((p.key,p.sha,p.n,p.schema))}
#[derive(Clone,Copy)]
pub(super) struct Depth561Pin{pub route:(i32,i32),pub name:&'static str,pub stock_key:&'static str,pub stock_sha:&'static str,pub key:&'static str,pub sha:&'static str,pub n:usize,pub schema:&'static str,pub vs:&'static str,pub stock_fs:&'static str,pub depth_fs:&'static str,pub family_n:usize,pub family_schema:&'static str}
pub(super) const DEPTH561_PINS:[Depth561Pin;4]=[
 Depth561Pin{route:(0,-1),name:"depth0m1",stock_key:"ea9f601d52c0acc02929efcf5c3a9af4402706545f34ae40ffb458b81ec02566",stock_sha:"A4DD2DF8B4C65E01AF6F8C8A30871A29D9F5F9FCC2DEDADEF39B72C60C93B18F",key:"e70eb7566fa14b999a73a57cf102d659b9c5c99f201ff4a44ddd992fe9cc1813",sha:"ea5c8d080afdc03e3fefb1bdda5feaf443ab4443d967a466e45c446f8522a8a3",n:96,schema:"9e5fc5ca9a6a16cdba53b796a962e2612a8ba98d90c8c6fc9ec42fbc279b8b85",vs:"c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30",stock_fs:"4fb968fda23675d5faa40a558dee1cbc9c65608afb0d71b409b7ce5cc43fc807",depth_fs:"b573f4694a3573ebe2b213437ed4dd5d9c169897220963fdf5679dcbbe3c667f",family_n:211,family_schema:"c8393010b090b8e0479cf19623f970b53cc55725b3eaf7e75adc3265f256d97a"},
 Depth561Pin{route:(75,-1),name:"depth75m1",stock_key:"9e4cbec7b5f9f48b9600de885e45e7e0334711e9c5c86addd2a31ab6fe3ddfb8",stock_sha:"FE2A712494DC9FCA51822FCAD9FC931A879E830FA395A7E5C8121329DC4CB368",key:"4c318bb2dfac2276b8c212cccac4358849e8c51361a830687f9390de9477a65e",sha:"34da1ef1ca1c81a891eebb35c6e7a1ad4c89f2c35d8474c16fb635d29015a5aa",n:69,schema:"eab4fa71bfdde4deb0d2c9d383fce5e3fcd056efb1076d3a96a5ecadadaf7ab7",vs:"28ffea9ef457134d1aafe8a0bbb819a0c03da88a7936a4ae3510f52d2d461f17",stock_fs:"db92762977994a8a1049eaf94f64f140dd9a6c3277f2149979c56c3f3e1c7c93",depth_fs:"a514234000ef7ca9364f5b4989b5ef78fe8200bbc5e9a21183da7ef0e0eecc2d",family_n:182,family_schema:"4b3c17ac281267c34fcf73019c66a4e60874b94ac0c184df86316058f7c4544a"},
 Depth561Pin{route:(75,48),name:"depth7548",stock_key:"220a0c2e273f2940f55dfe3fde1a371079b883556b28e1c5b91e22c15740f8b1",stock_sha:"03BC15C05C037F1865C70513EFC664B3508980A183CF4DCCFD9A97E601A5B24B",key:"a39ec68d94f4fd026993ce1dc7f240616ff7f1ab3680a0df32b661c6ef7c58eb",sha:"68cd53138247cfd6ee55f446186a9301393b83bbb7413256d34463dd39df7326",n:67,schema:"e0b2fc0ac5d604d8217d862c97c3d1e7babe0ca91e6158d2200c9234169473d6",vs:"28ffea9ef457134d1aafe8a0bbb819a0c03da88a7936a4ae3510f52d2d461f17",stock_fs:"587d1f22c554b6172fdfd9e28587a14babceab4aa76c761e0acaeb755d84dea0",depth_fs:"2eee284050d50f17c3c36948f92e6d9f4da93b6187fc3f60d1840738d0b48db8",family_n:180,family_schema:"ac814e36e21aad9929d35c4266fea327a6755a2eb1757977fd9e53bd70af3ee6"},
 Depth561Pin{route:(9999,-1),name:"depth9999m1",stock_key:"c3b5fcbfbe3bf847ebe15dc8cbe0816b537568603b1677a9802ade703c2098cd",stock_sha:"86BC60EAB474747088C1C6BA1E0112EF9AF61D26EA974A66D61639C6A0B318E8",key:"ef72768efaa4e086d39b657fc180cb09fb8e46e5959bbc287d10294f7a70c25c",sha:"7eb863fd60f22d8c0de23538cb8d161355bc6b38817e8a499341a03385677e09",n:177,schema:"a2a292ee6ca9aae4cfcfe22c42b3d830f700adc583f7baf782f25d1b19ba80aa",vs:"22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95",stock_fs:"09ae4e61132be11e20ba57591c7cceff5b5e002fca4add97a10f8eba638077c9",depth_fs:"8fa0bdc7ba3969d5dfa739e687fd09009be6db668bef939e4a7d96f25b2bf0de",family_n:397,family_schema:"bb69dd455fefc38a56302017ab92510413fc6dcc8d75bff2e66924d9d2d44caf"},
];
const DEPTH561_EXPORT_SHA:&str="D9B35F797F5F3F793F5D8BDBA66BDE3A07B2E22CDEB9868311A085707BC35D38";
const DEPTH561_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN561-CACHE-28920ce6ddc640ff9ab1053dfec40633\depth561-cache-export-receipt.json";
pub(super) fn depth561_seed_admitted()->bool{
 static OK:OnceLock<bool>=OnceLock::new();*OK.get_or_init(||{
 fn check()->Option<()>{
 if !rebase551_allowed(){return None;}let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
 let intent:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
 if !jtrue(&intent,"depth561_seed_only")||!same_sha(jstr(&intent,"depth561_export_sha256")?,DEPTH561_EXPORT_SHA)||intent.get("depth561_cache_seed_count")?.as_u64()!=Some(4)||intent.get("depth561_draw_activation")?.as_bool()!=Some(false){return None;}
 let p=Path::new(DEPTH561_PATH);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),DEPTH561_EXPORT_SHA){return None;}let e:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
 if jstr(&e,"schema")!=Some("depth561-four-native-binary-seed-v1")||jstr(&e,"mode")!=Some("compact-kind")||!same_sha(jstr(&e,"manifest_sha256")?,"AC9F870B0D5242CCAE771C1237EDE5A8085E6ABB8998A1A1C29CC6AFCDAC96E5")||!same_sha(jstr(&e,"exe_sha256")?,"E5E1429EF31992F153D868584CD76B89495A4F445FDA378002CAA281AB41CE3D")||!same_sha(jstr(&e,"compile_receipt_sha256")?,"030F941D4F6A822345278E0AC37F9EA80E338EBB9FD381DC459966717252C17D")||e.get("context_profile")?.as_u64()!=Some(1)||e.get("context_flags")?.as_u64()!=Some(0)||e.get("owned_hwnds")?.as_u64()!=Some(0)||!["native_readback","typed_schema_exact","native_binary_reload","prior_family_schema_exact","no_raster","no_mesh_upload","no_specialist_roster","original_pipeline_uncommitted","no_display_fps","external_pid_absent","no_visible","no_focus","no_present"].iter().all(|k|jtrue(&e,k)){return None;}
 let rows=e.get("entries")?.as_array()?;if rows.len()!=4{return None;}for p in DEPTH561_PINS{let mut it=rows.iter().filter(|x|jstr(x,"family")==Some(p.name));let x=it.next()?;if it.next().is_some()||!same_sha(jstr(x,"key")?,p.key)||!same_sha(jstr(x,"sha256")?,p.sha)||!same_sha(jstr(x,"schema_sha")?,p.schema)||x.get("active_uniforms")?.as_u64()!=Some(p.n as u64)||jstr(x,"vs")!=Some(p.vs)||jstr(x,"fs_stock")!=Some(p.stock_fs)||jstr(x,"fs")!=Some(p.depth_fs)||x.get("family_elements")?.as_u64()!=Some(p.family_n as u64)||jstr(x,"family_schema")!=Some(p.family_schema)||!same_sha(jstr(x,"prior_raster_receipt_sha256")?,"8A7437F066D508F0F845DF2584ED343034D3BDBD2E8839EFB614C6730559EA23")||!same_sha(jstr(intent.get("depth561_cache_shas")?,p.name)?,p.sha){return None;}}
 Some(())
 }
 let ok=check().is_some();eprintln!("DEPTH561 SEED_GUARD exact_native_export={ok} draw_activation=false no_cold_link=true");ok
 })
}
const DIRECT563_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-1487f4a0c0074036b30d459d9b4b12c2\direct562-recovered-receipt.json";
const DIRECT563_SHA:&str="229C2343063324AA3FE64CEA0EC8EB5E45FD330B205297D9AA56ECE028C2C1DD";
const DIRECT563_LANE:&str=r"X:\OfflineQA\Performance280-Lab\Proof\Ordinary478-050a0ccdf1df400089b18abc080aff08\Preview356\stderr.log";
const DIRECT563_LANE_SHA:&str="31179366FD5F76CEB6279C6AAA01AEE9A25109018A503CB6BE6656EDE5BBF57E";
pub(super) fn direct563_allowed()->bool{
 static OK:OnceLock<bool>=OnceLock::new();*OK.get_or_init(||{
 fn check()->Option<()>{
  if !rebase551_allowed()||!depth561_seed_admitted(){return None;}
  let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
  let v:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
  if !jtrue(&v,"direct563_experimental")||!jtrue(&v,"direct563_ordinary_pending")||!jtrue(&v,"direct563_vendor_skip_swap")||!same_sha(jstr(&v,"direct563_receipt_sha256")?,DIRECT563_SHA)||jstr(&v,"direct563_route_gate")!=Some("paid75m1-and-7548-no-flight-v1"){return None;}
  let read=|raw:&str,sha:&str|->Option<Vec<u8>>{let p=Path::new(raw);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let bytes=bounded_read(p,1024*1024)?;same_sha(&format!("{:x}",Sha256::digest(&bytes)),sha).then_some(bytes)};
  let e:serde_json::Value=serde_json::from_slice(&read(DIRECT563_PROOF,DIRECT563_SHA)?).ok()?;
  if jstr(&e,"schema")!=Some("current366-direct562-one-backup-plan-fault-aba-native-diagnostic-v1")||!same_sha(jstr(&e,"manifest_sha256")?,"02480D6F96601FE0526AFBDFF57AAB222F0AD58C14003726E8C6AB0A7C0574D1")||e.get("actual_fault_count")?.as_u64()!=Some(8)||e.get("fault_proofs")?.as_object()?.len()!=17||e.get("actual_af")?.as_u64()!=Some(16)||e.get("owned_hwnds")?.as_u64()!=Some(0)||e.get("ordinary_guard_exercised")?.as_bool()!=Some(false)||e.get("ordinary_promotion_claimed")?.as_bool()!=Some(false)||e.get("display_fps_claimed")?.as_bool()!=Some(false)||!["one_native_backup_per_selected_frame","actual_no_write_plan_census","after_actual_commit_restored","original_reason1_fallback_only","actual_alias_reason_or_included","external_pid_absent","no_visible","no_focus","no_present"].iter().all(|k|jtrue(&e,k)){return None;}
  let views=e.get("comparison")?.as_object()?;if views.len()!=11{return None;}for (_,x) in views{if !jtrue(x,"route_exact")||!jtrue(x,"shadow_exact")||!jtrue(x.get("quality")?.get("post_opaque")?,"all_exact")||!jtrue(x.get("quality")?.get("final")?,"depth_exact"){return None;}}
  for view in ["sofa_day","living_open","corridor_open","corridor_partial"]{let x=views.get(view)?;if !jtrue(x.get("quality")?.get("final")?,"all_exact")||x.get("gpu_gain90_percent")?.as_f64()?<=0.||x.get("gpu_gain99_percent")?.as_f64()?<=0.{return None;}}
  let lane=read(DIRECT563_LANE,DIRECT563_LANE_SHA)?;let lane=std::str::from_utf8(&lane).ok()?;
  if !lane.lines().any(|l|l.contains("MAIN478 native_driver renderer=\"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2\" driver=\"3.3.0 NVIDIA 621.47\" glsl=\"3.30 NVIDIA via Cg compiler\""))||!lane.lines().any(|l|l.contains("MAIN469B LANE PASS source=[1061158912, 1048576000, 1048576000, 1061158912] backup=[1061158912, 1061158912, 1048576000, 1048576000] map=[0, 1] pixels=2073600 rgba0=true d240=true forward=true reverse=true restored_original=true")){return None;}
  Some(())
 }let ok=check().is_some();eprintln!("DIRECT563 GUARD exact_native562={ok} historical_default_lane_pinned={ok} ordinary_quality_pending=true");ok
 })
}
pub(super) fn bath574_allowed()->bool{
 static OK:OnceLock<bool>=OnceLock::new();*OK.get_or_init(||{
 fn check()->Option<()>{
 if !direct563_allowed(){return None;}let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;let v:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
 if !jtrue(&v,"bath574_experimental")||!same_sha(jstr(&v,"bath574_seed_sha256")?,"590F9E32854B4DE85830E9713540F5065A7942336F35A1A16499F0681E3FDA14")||!same_sha(jstr(&v,"bath574_proof_sha256")?,"D924435893E9606BCA48C5A9315B2D4BDC3B9CD3EA3602576EF014FA1E9D0FE6"){return None;}
 let p=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-48987323b36944cab65f41e2342802a5\bath573-receipt.json");
 if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let b=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&b)),"D924435893E9606BCA48C5A9315B2D4BDC3B9CD3EA3602576EF014FA1E9D0FE6"){return None;}
 let e:serde_json::Value=serde_json::from_slice(&b).ok()?;if e.get("mismatches")?.as_u64()!=Some(0)||!jtrue(&e,"native_private_fbo")||!jtrue(&e,"no_present"){return None;}
 for n in ["vanity_dark","vanity_lit"]{let x=e.get("summary")?.get(n)?;let a=x.get("A")?.get("gpu")?.get("p90")?.as_f64()?;let c=x.get("C")?.get("gpu")?.get("p90")?.as_f64()?;let z=x.get("B")?;if z.get("paid")?.as_u64()!=Some(20)||z.get("gpu")?.get("p90")?.as_f64()?>a.min(c)*0.8{return None;}}
 Some(())
 }let ok=check().is_some();eprintln!("BATH574 GUARD exact_573_seed_raster={ok} ordinary_quality_pending=true");ok
 })
}

 // Bath580 is a scope-only extension of the existing five certified 574 ranges.
 // 576c proves private-FBO exact dual lanes; ordinary throughput remains pending.
 static BATH580_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn bath580_prevalidated()->bool{BATH580_OK.get().copied().unwrap_or(false)}
 pub(super) fn bath580_validate_startup()->bool{
     *BATH580_OK.get_or_init(||{
         fn check()->Option<()>{
             if !bath574_allowed(){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             const RECEIPT:&str="CD095FD7CC145782D9C46A5A75EF1A325F61CD834AE6157387963D58CAA3FA7C";
             if !jtrue(&i,"bath580_scope_experimental")||!same_sha(jstr(&i,"bath580_scope_proof_sha256")?,RECEIPT){return None;}
             let p=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-ea353a0295424f498db0a67082db9d0e\bath576-receipt.json");
             if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
             let b=bounded_read(p,1024*1024)?;
             if !same_sha(&format!("{:x}",Sha256::digest(&b)),RECEIPT){return None;}
             let e:serde_json::Value=serde_json::from_slice(&b).ok()?;
             if jstr(&e,"schema")!=Some("bath576-dynamic-native-generic-depth-coverage-v1")
                 || !same_sha(jstr(&e,"manifest_sha256")?,"07B6DD70CB8AC91BDF494D191963A8C2018810A73E1C67FB3D1387C8233163E3")
                 || !same_sha(jstr(&e,"exe_sha256")?,"5560C62E18989E423BFAAB120278CEE536D019EA88CA7837ADBEE07B7BF210A6")
                 || !same_sha(jstr(&e,"compile_receipt_sha256")?,"B2E7304F58DAD3350A3665FB5A500C014EC6E5AE74B8372EE4B62E7A3CB69586")
                 || e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                 || !["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&e,k))
                 || e.get("case_states")?.as_array()?.len()!=12{return None;}
             let summary=e.get("summary")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=12||quality.len()!=24{return None;}
             let cases=[
                 ("vanity_dark",5u64,490728u64,true),("horizontal_dark",2,25020,false),("tub_dark",0,0,false),
                 ("both_dark",0,0,false),("vanity_lit",5,490728,false),("vanity_closed",5,490728,true),
                 ("vanity_partial_a",5,490728,false),("vanity_partial_b",4,315108,false),
                 ("vanity_night",4,315108,true),("horizontal_night",3,287544,false),("tub_closed",0,0,false),("turn_exit",0,0,false)
             ];
             for (name,n,count,anchor) in cases{
                 let x=summary.get(name)?;let a=x.get("A")?;let z=x.get("B")?;
                 let expected=if n>0{12}else{0};
                 if a.get("paid")?.as_u64()!=Some(0)||z.get("paid")?.as_u64()!=Some(expected)
                     || a.get("mirror_active_frames")?.as_u64()!=Some(expected)||z.get("mirror_active_frames")?.as_u64()!=Some(expected)
                     || jstr(z,"coverage")?!=format!("[{n}, {count}, {n}, {count}, {n}, {count}]"){return None;}
                 let ap=a.get("gpu")?.get("p90")?.as_f64()?;let bp=z.get("gpu")?.get("p90")?.as_f64()?;
                 if !(ap>0.&&bp>0.)||n>0&&bp>=ap{return None;}
                 if anchor{
                     let c=x.get("C")?;let cp=c.get("gpu")?.get("p90")?.as_f64()?;
                     if c.get("paid")?.as_u64()!=Some(0)||c.get("mirror_active_frames")?.as_u64()!=Some(12)||bp>=ap.min(cp){return None;}
                 }else if x.get("C").is_some(){return None;}
                 for suffix in [0,1]{
                     let rows=quality.get(&format!("{name}/{suffix}"))?.as_array()?;
                     if rows.len()!=if anchor{6}else{4}{return None;}
                     for sample in ["0","1"]{
                         let av=rows.iter().find(|r|jstr(r,"arm")==Some("A")&&jstr(r,"sample")==Some(sample))?;
                         for arm in if anchor{&["A","B","C"][..]}else{&["A","B"][..]}{
                             let mut matches=rows.iter().filter(|r|jstr(r,"arm")==Some(*arm)&&jstr(r,"sample")==Some(sample));
                             let rv=matches.next()?;if matches.next().is_some(){return None;}
                             if !same_sha(jstr(av,"rgba")?,jstr(rv,"rgba")?)||!same_sha(jstr(av,"depth")?,jstr(rv,"depth")?)
                                 || jstr(rv,"positions")!=Some("[1061158912, 1061158912, 1048576000, 1048576000]"){return None;}
                         }
                     }
                 }
             }
             Some(())
         }
         let ok=check().is_some();
         eprintln!("BATH580 GUARD exact_576c_scope={ok} mirror_required=true ordinary_quality_pending=true");
         ok
     })
 }
 // Mirror581 extends only the existing exact two-packet alias to a 512x384 actual raster.
 static MIRROR581_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn mirror581_prevalidated()->bool{MIRROR581_OK.get().copied().unwrap_or(false)}
 pub(super) fn mirror581_validate_startup()->bool{
     *MIRROR581_OK.get_or_init(||{
         fn check()->Option<()>{
             if !mirror558_allowed()||!bath574_allowed(){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             const RECEIPT:&str="EE3CD8C115B713F888DF6EAADA5E82F32C29273332933C969B512E5B35D2C51F";
             if !jtrue(&i,"mirror581_rect_experimental")||!same_sha(jstr(&i,"mirror581_rect_proof_sha256")?,RECEIPT){return None;}
             let p=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-ee4e64ffd6504870aed5129022d1fef9\bath578-receipt.json");
             if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
             let b=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&b)),RECEIPT){return None;}
             let e:serde_json::Value=serde_json::from_slice(&b).ok()?;
             if jstr(&e,"schema")!=Some("bath578-mirror-raster384-native-aba-v1")
                 || !same_sha(jstr(&e,"manifest_sha256")?,"46BAADF628E62B40B70FB395FAD7FF7999B68A809C6EDCF7802E4618286F34F3")
                 || !same_sha(jstr(&e,"exe_sha256")?,"9CEB8FCC8723070DAE88BB1C68E32FACC362497224C5160D17D95449DE37AB0B")
                 || !same_sha(jstr(&e,"compile_receipt_sha256")?,"2176F0117CA330A181E0E5BAE577E8D15473A93F60F8BD25650749D2E04CBB00")
                 || e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                 || !["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&e,k)){return None;}
             let summary=e.get("summary")?.as_object()?;let atlas=e.get("atlas_quality")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=3||atlas.len()!=3||quality.len()!=6{return None;}
             for (name,rect) in [("horizontal_dark",false),("vanity_dark",true),("vanity_lit",true)]{
                 let raster=if rect{"[512, 384]"}else{"[512, 512]"};
                 let bytes=if rect{786432}else{1048576};
                 let view=summary.get(name)?;
                 for arm in ["A","B","C"]{
                     let x=view.get(arm)?;
                     let packets=if !rect||arm=="B"{"[90096, 62820]"}else{"[0, 0]"};
                     if jstr(x,"raster")!=Some(raster)||jstr(x,"packets")!=Some(packets)||x.get("mirror")?.get("count")?.as_u64()!=Some(16){return None;}
                 }
                 let time=|arm:&str|view.get(arm)?.get("mirror")?.get("p90")?.as_f64();
                 if rect&&time("B")?>=time("A")?.min(time("C")?){return None;}
                 let ar=atlas.get(name)?.as_array()?;
                 if ar.len()!=6{return None;}
                 for sample in ["0","1"]{
                     let a=ar.iter().find(|r|jstr(r,"arm")==Some("A")&&jstr(r,"sample")==Some(sample))?;
                     for arm in ["A","B","C"]{
                         let mut matches=ar.iter().filter(|r|jstr(r,"arm")==Some(arm)&&jstr(r,"sample")==Some(sample));
                         let z=matches.next()?;if matches.next().is_some(){return None;}
                         if jstr(z,"raster")!=Some(raster)||z.get("bytes")?.as_u64()!=Some(bytes)
                             || !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?){return None;}
                     }
                 }
                 for suffix in [0,1]{
                     let rows=quality.get(&format!("{name}/{suffix}"))?.as_array()?;
                     if rows.len()!=6{return None;}
                     for sample in ["0","1"]{
                         let a=rows.iter().find(|r|jstr(r,"arm")==Some("A")&&jstr(r,"sample")==Some(sample))?;
                         for arm in ["A","B","C"]{
                             let mut matches=rows.iter().filter(|r|jstr(r,"arm")==Some(arm)&&jstr(r,"sample")==Some(sample));
                             let z=matches.next()?;if matches.next().is_some(){return None;}
                             if !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)
                                 || jstr(z,"positions")!=Some("[1061158912, 1061158912, 1048576000, 1048576000]"){return None;}
                         }
                     }
                 }
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("MIRROR581 GUARD exact_578_rect={ok} preack_both_packets_required=true ordinary_quality_pending=true");ok
     })
 }
 // New nonmirror tub branch requires the individual 579 proof AND the future combined 582 proof.
 // These placeholders deliberately fail closed; replace them only after actual combined proof review.
 const BATH583_COMBINED_SHA:&str="87E81746A967676AB80605740741A86C0853C07D550263D253A3EDB1ED42B8DC";
 const BATH583_COMBINED_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-2b8416ff16de44c387874bb2071b5306\bath582-receipt.json";
 const BATH583_COMBINED_SCHEMA:&str="bath582-combined-main-depth-mirror384-native-aba-v1";
 static BATH583_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn bath583_prevalidated()->bool{BATH583_OK.get().copied().unwrap_or(false)}
 pub(super) fn bath583_validate_startup()->bool{
     *BATH583_OK.get_or_init(||{
         fn check()->Option<()>{
             if !bath574_allowed()||!hex_sha(BATH583_COMBINED_SHA){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             const RECEIPT:&str="D8274F4844278BAF040BB1B5D81BB955287129898BDCFA08E2F95340475AE622";
             if !jtrue(&i,"bath583_tub_experimental")||!same_sha(jstr(&i,"bath583_tub_proof_sha256")?,RECEIPT)
                 ||!same_sha(jstr(&i,"bath583_combined_proof_sha256")?,BATH583_COMBINED_SHA){return None;}
             let read=|p:&Path,sha:&str|->Option<serde_json::Value>{
                 if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
                 let b=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&b)),sha){return None;}
                 serde_json::from_slice(&b).ok()
             };
             let e=read(Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-7a5d921700ac4df699384a269ec21b01\bath579-receipt.json"),RECEIPT)?;
             let combined=read(Path::new(BATH583_COMBINED_PATH),BATH583_COMBINED_SHA)?;
             if jstr(&combined,"schema")!=Some(BATH583_COMBINED_SCHEMA)||combined.get("mismatches")?.as_u64()!=Some(0)
                 ||combined.get("display_fps_claimed")?.as_bool()!=Some(false)
                 ||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&combined,k)){return None;}
             if jstr(&e,"schema")!=Some("bath579-native-tub-depth-extension-aba-v1")
                 ||!same_sha(jstr(&e,"manifest_sha256")?,"4F55243A91B49FF65CFB07E23D6BA1B47FEE9A8B3BB9C073E3E16B203C3DEBF8")
                 ||!same_sha(jstr(&e,"exe_sha256")?,"A6D86492962BD5EACF04AFF5FCA64F451C86E29D9BDA86905F6AEBC38FF3DD8A")
                 ||!same_sha(jstr(&e,"compile_receipt_sha256")?,"A48652E1A59BFF2F9925C58C349938539AAD24E191FE009D92BDE21B8D78BA97")
                 ||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                 ||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&e,k))
                 ||e.get("case_states")?.as_array()?.len()!=7{return None;}
             let summary=e.get("summary")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=7||quality.len()!=14{return None;}
             for (name,n,count,mirror) in [("tub_dark",4u64,262308u64,false),("both_dark",3,212526,false),
                 ("tub_closed",4,262308,false),("turn_exit",3,160023,false),("tub_night",4,262308,false),
                 ("vanity_dark",5,490728,true),("vanity_night",4,315108,true)]{
                 let x=summary.get(name)?;
                 for arm in ["A","B","C"]{
                     let a=x.get(arm)?;let active=mirror||arm=="B";let expected=if active{12}else{0};
                     let coverage=if active{format!("[{n}, {count}, {n}, {count}, {n}, {count}]")}else{"[0, 0, 0, 0, 0, 0]".into()};
                     if a.get("paid")?.as_u64()!=Some(expected)||a.get("mirror_active_frames")?.as_u64()!=Some(if mirror{12}else{0})
                         ||jstr(a,"coverage")?!=coverage||a.get("gpu")?.get("count")?.as_u64()!=Some(12){return None;}
                 }
                 let time=|arm:&str|x.get(arm)?.get("gpu")?.get("p90")?.as_f64();
                 if !mirror&&time("B")?>=time("A")?.min(time("C")?){return None;}
                 for suffix in [0,1]{
                     let rows=quality.get(&format!("{name}/{suffix}"))?.as_array()?;if rows.len()!=6{return None;}
                     for sample in ["0","1"]{
                         let a=rows.iter().find(|r|jstr(r,"arm")==Some("A")&&jstr(r,"sample")==Some(sample))?;
                         for arm in ["A","B","C"]{
                             let mut matches=rows.iter().filter(|r|jstr(r,"arm")==Some(arm)&&jstr(r,"sample")==Some(sample));
                             let z=matches.next()?;if matches.next().is_some(){return None;}
                             if !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)
                                 ||jstr(z,"positions")!=Some("[1061158912, 1061158912, 1048576000, 1048576000]"){return None;}
                         }
                     }
                 }
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("BATH583 GUARD exact_579_and_582_combined={ok} stage13_optional=true ordinary_quality_pending=true");ok
     })
 }
 // 589: only the two exact ordinary-camera-reflection crops certified in actual 586.
 static MIRROR589_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn mirror589_prevalidated()->bool{MIRROR589_OK.get().copied().unwrap_or(false)}
 pub(super) fn mirror589_validate_startup()->bool{
     *MIRROR589_OK.get_or_init(||{
         fn check()->Option<()>{
             if !mirror558_allowed()||!mirror581_prevalidated()||!bath574_allowed(){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             const RECEIPT:&str="18E2410AB881799F7CAEB88575642C284CF57CDA0A242A31D32363D6813BDABE";
             if !jtrue(&i,"mirror589_rasters_experimental")||!same_sha(jstr(&i,"mirror589_proof_sha256")?,RECEIPT){return None;}
             let p=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-c588207f80f14f30913d2f21b1fba34f\bath586-receipt.json");
             if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
             let b=bounded_read(p,1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&b)),RECEIPT){return None;}
             let e:serde_json::Value=serde_json::from_slice(&b).ok()?;
             if jstr(&e,"schema")!=Some("bath586-real-camera-raster-native-aba-v1")
                 ||!same_sha(jstr(&e,"manifest_sha256")?,"9DB6ACFA46A77EEA4EC27AF8E64A0FC6FDF847FFDD8440638800C0A36E8FB7FC")
                 ||!same_sha(jstr(&e,"exe_sha256")?,"B8C30F3EF718D21F60D3910E303ECC92226A1BE0E30692CC0398D59F4ACBBCC3")
                 ||!same_sha(jstr(&e,"compile_receipt_sha256")?,"420FE8A2572A9EA0ADBF33FB5525F14BA824A6F495162096EBB0F73D33926D3B")
                 ||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                 ||!["native_private_fbo","no_visible","no_focus","no_present","exact_actual_camera_only","main_depth_unchanged"].into_iter().all(|k|jtrue(&e,k)){return None;}
             let summary=e.get("summary")?.as_object()?;let atlas=e.get("atlas_quality")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=7||atlas.len()!=7||quality.len()!=14{return None;}
             for (name,raster,bytes,entry,new_shape) in [
                 ("entry1723","Some([384, 384])",589824,true,true),("entry611","Some([384, 512])",786432,true,true),
                 ("inside1679","Some([384, 512])",786432,false,true),("inside1983","Some([384, 512])",786432,false,true),
                 ("inside1831","Some([384, 384])",589824,false,true),("horizontal_dark","Some([512, 512])",1048576,false,false),("rect_control","Some([512, 384])",786432,false,false)]{
                 let view=summary.get(name)?;
                 for arm in ["A","B","C"]{
                     let x=view.get(arm)?;let a=view.get("A")?;
                     let packets=if !new_shape||arm=="B"{"[90096, 62820]"}else{"[0, 0]"};
                     if jstr(x,"raster")!=Some(raster)||jstr(x,"packets")!=Some(packets)||jstr(x,"slots")!=Some("[90096, 62820]")
                         ||x.get("mirror")?.get("count")?.as_u64()!=Some(12)||x.get("paid")?.as_u64()!=Some(if entry{0}else{12})
                         ||x.get("mirror_active_frames")?.as_u64()!=Some(12)||!["coverage","actual_ranges","shadow_mask","routes"].into_iter().all(|k|jstr(x,k)==jstr(a,k)){return None;}
                 }
                 let time=|arm:&str|view.get(arm)?.get("mirror")?.get("p90")?.as_f64();
                 if new_shape&&time("B")?>=time("A")?.min(time("C")?){return None;}
                 let rows=atlas.get(name)?.as_array()?;if rows.len()!=6{return None;}
                 for sample in ["0","1"]{
                     let a=rows.iter().find(|r|jstr(r,"arm")==Some("A")&&jstr(r,"sample")==Some(sample))?;
                     for arm in ["A","B","C"]{
                         let mut m=rows.iter().filter(|r|jstr(r,"arm")==Some(arm)&&jstr(r,"sample")==Some(sample));let z=m.next()?;
                         if m.next().is_some()||jstr(z,"raster")!=Some(raster)||z.get("bytes")?.as_u64()!=Some(bytes)
                             ||!same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?){return None;}
                     }
                 }
                 for suffix in [0,1]{
                     let rows=quality.get(&format!("{name}/{suffix}"))?.as_array()?;if rows.len()!=6{return None;}
                     for sample in ["0","1"]{
                         let a=rows.iter().find(|r|jstr(r,"arm")==Some("A")&&jstr(r,"sample")==Some(sample))?;
                         for arm in ["A","B","C"]{
                             let mut m=rows.iter().filter(|r|jstr(r,"arm")==Some(arm)&&jstr(r,"sample")==Some(sample));let z=m.next()?;
                             if m.next().is_some()||!same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)
                                 ||jstr(z,"positions")!=Some("[1061158912, 1061158912, 1048576000, 1048576000]"){return None;}
                         }
                     }
                 }
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("MIRROR589 GUARD exact_586_entry_rasters={ok} independent_preack_fences=true ordinary_quality_pending=true");ok
     })
 }

 // Optional entry route requires both independent and actual combined native witnesses.
 const BATH590_COMBINED_SHA:&str="32120733D4CA7C6D9E256B1D860A710FB2B5935B8ECE96CCFBCA54BF63638A9E";
 const BATH590_COMBINED_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-9b1170aef71743b3b441766db0f0e780\bath590-rendered-partial-receipt.json";
 const BATH590_COMBINED_SCHEMA:&str="bath590-joint-doorway-motion-rendered-partial-v1";
 const BATH588_ENTRY_SHA:&str="DACA84866AEFD703C0E25CA5897CC8B3B1AC7C6465F8ABD89F4A455F666379F6";
 static BATH590_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn bath590_entry_prevalidated()->bool{
     // Do not permanently cache a transient false before previous independent startup guards are complete.
     if !mirror589_prevalidated()||!bath583_prevalidated()||!bath574_allowed(){return false;}
     *BATH590_OK.get_or_init(||{
         fn check()->Option<()>{
             if !hex_sha(BATH590_COMBINED_SHA){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             if !jtrue(&i,"bath588_entry_experimental")||!jtrue(&i,"bath590_combined_experimental")
                 ||!same_sha(jstr(&i,"bath588_entry_proof_sha256")?,BATH588_ENTRY_SHA)
                 ||!same_sha(jstr(&i,"bath590_combined_proof_sha256")?,BATH590_COMBINED_SHA){return None;}
             let read=|p:&Path,sha:&str|->Option<serde_json::Value>{
                 if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
                 let b=bounded_read(p,2*1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&b)),sha){return None;}
                 serde_json::from_slice(&b).ok()
             };
             let direct=read(Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-ba41c6e1c0254dd7a52c3f9563a2e306\bath588-receipt.json"),BATH588_ENTRY_SHA)?;
             let joint=read(Path::new(BATH590_COMBINED_PATH),BATH590_COMBINED_SHA)?;
             for (e,schema) in [(&direct,"bath588-recorded-doorway-generic-depth-native-aba-v1"),(&joint,BATH590_COMBINED_SCHEMA)]{
                 if jstr(e,"schema")!=Some(schema)||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                     ||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(e,k)){return None;}
             }
             if !jtrue(&joint,"rendered_checks_complete")||!jtrue(&joint,"process_killed_after_complete")||!jtrue(&joint,"not_full_native_pass")
                 ||joint.get("native_teardown_verified")?.as_bool()!=Some(false)||joint.get("test_exit_pass")?.as_bool()!=Some(false)
                 ||jstr(&joint,"teardown_status")!=Some("self-deadlock renderer MutexGuard retained across destroy; native carrier exit unverified"){return None;}
             let rejected=joint.get("prewrite_plan_reject_rows")?.as_array()?;
             if rejected.len()!=30||rejected.iter().any(|x|x.as_str()!=Some("BATH590 PLAN_REJECT mode=1 actual=[(27384, 289908, -1, -1), (385428, 397836, -1, -1), (1807845, 1835409, -1, -1), (2123823, 2340627, -1, -1), (3193803, 3318543, -1, -1), (4798404, 4811016, -1, -1), (8155611, 8331231, -1, -1)] no_write=true backup=0")){return None;}
             if !same_sha(jstr(&joint,"depth588_receipt_sha256")?,BATH588_ENTRY_SHA)
                 ||!same_sha(jstr(&joint,"mirror586_receipt_sha256")?,"18E2410AB881799F7CAEB88575642C284CF57CDA0A242A31D32363D6813BDABE")
                 ||!same_sha(jstr(&joint,"ordinary_trace_sha256")?,"8E8116079D822503E3EF898D67FB54E02EB40296DAF22A76B4874A63A3FAAD2E"){return None;}
             let summary=joint.get("summary")?.as_object()?;let atlas=joint.get("atlas_quality")?.as_object()?;let quality=joint.get("quality")?.as_object()?;
             if summary.len()!=20||atlas.len()!=20||quality.len()!=40||joint.get("case_states")?.as_array()?.len()!=20{return None;}
             for (name,view) in summary{
                 for arm in ["A","B","C"]{
                     let a=view.get(arm)?;
                     if arm!="B"&&a.get("paid")?.as_u64()!=Some(0){return None;}
                     if a.get("gpu")?.get("count")?.as_u64()!=Some(4){return None;}
                 }
                 let rows=atlas.get(name)?.as_array()?;if rows.len()!=3{return None;}
                 let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                 for arm in ["B","C"]{
                     let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                     if !["raster","rgba","depth"].into_iter().all(|k|jstr(a,k)==jstr(z,k))||a.get("bytes")!=z.get("bytes"){return None;}
                 }
                 for lane in [0,1]{
                     let rows=quality.get(&format!("{name}/{lane}"))?.as_array()?;if rows.len()!=3{return None;}
                     let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                     for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                         if !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)||jstr(a,"positions")!=jstr(z,"positions"){return None;}
                     }
                 }
             }
             for name in ["r1683","r1684","r1691","r1692","r1747"]{let x=summary.get(name)?.get("B")?;
                  if x.get("paid")?.as_u64()!=Some(0)||jstr(x,"outcome")!=Some("plan_mismatch")||jstr(x,"coverage")!=Some("[7, 832272, 0, 0, 0, 0]")||jstr(x,"packets")!=Some("[90096, 62820]"){return None;}}
             for name in ["r607","r608","r613"]{let x=summary.get(name)?.get("B")?;if x.get("paid")?.as_u64()!=Some(0)||jstr(x,"outcome")!=Some("stock"){return None;}}
             for (name,n,indices,raster) in [("r609",4,651645,"Some([384, 512])"),("r610",4,651645,"Some([384, 512])"),("r611",4,651645,"Some([384, 512])"),("r612",4,651645,"Some([384, 512])"),
                 ("r1687",8,1380624,"Some([384, 384])"),("r1723",8,1380624,"Some([384, 384])"),("r1751",8,1380624,"Some([384, 384])"),
                 ("r614",4,315108,"Some([384, 512])"),("r615",4,315108,"Some([512, 512])"),("r1679",5,490728,"Some([384, 512])"),("r1682",5,490728,"Some([384, 384])"),("r1983",3,52584,"Some([384, 512])")]{
                 let v=summary.get(name)?;let x=v.get("B")?;
                 let coverage=format!("[{n}, {indices}, {n}, {indices}, {n}, {indices}]");
                 if x.get("paid")?.as_u64()!=Some(5)||jstr(x,"outcome")!=Some("paid")||jstr(x,"coverage")!=Some(coverage.as_str())
                     ||jstr(x,"raster")!=Some(raster)||jstr(x,"packets")!=Some("[90096, 62820]"){return None;}
                 let time=|arm:&str|v.get(arm)?.get("gpu")?.get("p90")?.as_f64();
                 if time("B")?>=time("A")?.min(time("C")?){return None;}
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("BATH590 GUARD combined_rendered_exact={ok} independent_588_586=true native_teardown_verified=false ordinary_quality_pending=true");ok
     })
 }

 // Independent transition subset + narrow third raster, no admission until exact clean native proof.
 const BATH592_SHA:&str="BD1F3358E2A4C03C32A45EAE0122A9A6C962DF1D6E354643E48C51A8B242171E";
 const BATH592_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-0c6cbaa460ea46a9bf54d1ad73097729\bath592-receipt.json";
 const BATH592_SCHEMA:&str="bath592-exact-transition-subset-native-aba-v1";
 static BATH592_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn bath592_prevalidated()->bool{
     if !bath590_entry_prevalidated(){return false;}
     *BATH592_OK.get_or_init(||{
         fn check()->Option<()>{
             if !hex_sha(BATH592_SHA){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             if !jtrue(&i,"bath592_transition_experimental")||!jtrue(&i,"mirror592_raster_experimental")
                 ||!same_sha(jstr(&i,"bath592_transition_proof_sha256")?,BATH592_SHA)||!same_sha(jstr(&i,"mirror592_proof_sha256")?,BATH592_SHA){return None;}
             let p=Path::new(BATH592_PATH);if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
             let bytes=bounded_read(p,2*1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),BATH592_SHA){return None;}
             let e:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
             if jstr(&e,"schema")!=Some(BATH592_SCHEMA)||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                 ||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&e,k))
                 ||!same_sha(jstr(&e,"depth588_receipt_sha256")?,BATH588_ENTRY_SHA)||!same_sha(jstr(&e,"mirror586_receipt_sha256")?,"18E2410AB881799F7CAEB88575642C284CF57CDA0A242A31D32363D6813BDABE")
                 ||!same_sha(jstr(&e,"ordinary_trace_sha256")?,"8E8116079D822503E3EF898D67FB54E02EB40296DAF22A76B4874A63A3FAAD2E"){return None;}
             // Closure of actual test and carrier verified by the pinned receipt writer, not asserted for 590c.
             let summary=e.get("summary")?.as_object()?;let atlas=e.get("atlas_quality")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=10||atlas.len()!=10||quality.len()!=20||e.get("case_states")?.as_array()?.len()!=10{return None;}
             for (name,n,indices,raster) in [("r607",0,0,"None"),("r611",4,651645,"Some([384, 512])"),("r613",4,315108,"Some([256, 512])"),
                 ("r614",4,315108,"Some([384, 512])"),("r1683",7,832272,"Some([384, 384])"),("r1684",7,832272,"Some([384, 512])"),
                 ("r1691",7,832272,"Some([384, 384])"),("r1692",7,832272,"Some([384, 512])"),("r1723",8,1380624,"Some([384, 384])"),("r1747",7,832272,"Some([384, 512])")]{
                 let v=summary.get(name)?;
                 for arm in ["A","B","C"]{
                     let x=v.get(arm)?;let paid=arm=="B"&&n>0;
                     if x.get("paid")?.as_u64()!=Some(if paid{5}else{0})||x.get("gpu")?.get("count")?.as_u64()!=Some(4)||jstr(x,"raster")!=Some(raster){return None;}
                     if paid{let cov=format!("[{n}, {indices}, {n}, {indices}, {n}, {indices}]");if jstr(x,"coverage")!=Some(cov.as_str())||jstr(x,"outcome")!=Some("paid")||jstr(x,"packets")!=Some("[90096, 62820]"){return None;}}
                 }
                 if n>0{let time=|arm:&str|v.get(arm)?.get("gpu")?.get("p90")?.as_f64();if time("B")?>=time("A")?.min(time("C")?){return None;}}
                 let rows=atlas.get(name)?.as_array()?;if rows.len()!=3{return None;}
                 let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                 for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                     if !["raster","rgba","depth"].into_iter().all(|k|jstr(a,k)==jstr(z,k))||a.get("bytes")!=z.get("bytes"){return None;}}
                 for lane in [0,1]{let rows=quality.get(&format!("{name}/{lane}"))?.as_array()?;if rows.len()!=3{return None;}
                     let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                     for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                         if !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)||jstr(a,"positions")!=jstr(z,"positions"){return None;}}}
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("BATH592 GUARD exact_transition_native={ok} ordinary_quality_pending=true");ok
     })
 }

 // 593 broad per-issue ordinary route. Native image/depth receipt is independent of display performance.
 const BATH593_SHA:&str="B304251A6EEF6AC0AD7AA6AC4A57DF7FF79EB19A2B4D58D53180C5B5ADDCC93F";
 static BATH593_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn bath593_prevalidated()->bool{
     if !bath592_prevalidated()||!bath590_entry_prevalidated()||!bath574_allowed(){return false;}
     *BATH593_OK.get_or_init(||{
         fn check()->Option<()>{
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             if !jtrue(&i,"bath593_broad_experimental")||!same_sha(jstr(&i,"bath593_broad_proof_sha256")?,BATH593_SHA){return None;}
             let p=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-118697b94abc4ca0825bee7a58623772\bath593-receipt.json");
             if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
             let bytes=bounded_read(p,2*1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),BATH593_SHA){return None;}
             let e:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
             if jstr(&e,"schema")!=Some("bath593-generalized-certified-range-native-aba-v1")||e.get("mismatches")?.as_u64()!=Some(0)
                 ||e.get("display_fps_claimed")?.as_bool()!=Some(false)||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&e,k))
                 ||!same_sha(jstr(&e,"cases_manifest_sha256")?,"B8E08D27D1FB19C12E43CE2D25D453933BCAC9F266B008223E97C807F294717E")
                 ||!same_sha(jstr(&e,"manifest_sha256")?,"EDAB9DA67971077553A4F5D8A01E14DC5E21342D77A094DC0562C02211B115C1")
                 ||!same_sha(jstr(&e,"exe_sha256")?,"C7B9E38DB35BEC52AA065DB328BBBD75C2D0E30E3D5CAD4CB78EA102B15F10D4")
                 ||!same_sha(jstr(&e,"compile_receipt_sha256")?,"2F64B489DA339126DE45ED45005F35A50C1B9967F069434F4C94A1AC29364D67")
                 ||!same_sha(jstr(&e,"ordinary_trace_sha256")?,"B3C14FACDA811B0007C0A74038A05E1AF382E5A2D5077D0E89559C7938A0601C"){return None;}
             let summary=e.get("summary")?.as_object()?;let atlas=e.get("atlas_quality")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=29||atlas.len()!=29||quality.len()!=58||e.get("case_states")?.as_array()?.len()!=29
                 ||e.get("paid_cases")?.as_array()?.len()!=26||e.get("issue_counts")?.as_object()?.len()!=87{return None;}
             let mut union=std::collections::BTreeSet::new();
             for (name,v) in summary{
                 let paid=!matches!(name.as_str(),"r3766"|"r8046"|"r9218");
                 for arm in ["A","B","C"]{
                     let a=v.get(arm)?;if a.get("paid")?.as_u64()!=Some(if arm=="B"&&paid{8}else{0})||a.get("gpu")?.get("count")?.as_u64()!=Some(6){return None;}
                 }
                 let a=v.get("A")?;let z=v.get("B")?;let c=v.get("C")?;
                 if paid{
                     if jstr(z,"outcome")!=Some("paid"){return None;}
                     let ranges=jstr(z,"actual_ranges")?.strip_prefix('[')?.strip_suffix(']')?;
                     let mut prior_hi=0;let mut n=0u64;let mut indices=0u64;
                     for q in ranges.split("), ("){
                         let q=q.trim_matches(|c|c=='('||c==')');
                         let row=q.split(", ").map(str::parse::<i32>).collect::<Result<Vec<_>,_>>().ok()?;
                         if row.len()!=4||row[0]<prior_hi||row[1]<=row[0]||row[0]%3!=0||row[1]%3!=0{return None;}
                         let (lo,hi,k0,k1)=(row[0],row[1],row[2],row[3]);if !matches!((k0,k1,lo,hi),
                             (-1,-1,27384,289908)|(-1,-1,385428,397836)|(-1,-1,1807845,1835409)|(-1,-1,2123823,2340627)|(-1,-1,3193803,3318543)|(-1,-1,3720147,4268499)|(-1,-1,4798404,4811016)|(-1,-1,8155611,8331231)
                             |(-1,-1,385428,448248)|(-1,-1,4521837,4743411)|(-1,-1,4798404,4903131)|(-1,-1,187623,289908)|(0,-1,27384,125217)|(0,-1,385428,397836)|(0,-1,4693629,4743411)){return None;}
                         prior_hi=hi;n+=1;indices+=(hi-lo)as u64;union.insert((k0,k1,lo,hi));
                     }
                     let cov=format!("[{n}, {indices}, {n}, {indices}, {n}, {indices}]");if jstr(z,"coverage")!=Some(cov.as_str()){return None;}
                     if !matches!(name.as_str(),"r2014"|"r1870"){let t=|v:&serde_json::Value|v.get("gpu")?.get("p90")?.as_f64();if t(z)?>=t(a)?.min(t(c)?){return None;}}
                 }else if jstr(z,"outcome")!=Some(if name=="r9218"{"plan_empty"}else{"ineligible"}){return None;}
                 let rows=atlas.get(name)?.as_array()?;if rows.len()!=3{return None;}
                 let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                 for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                     if !["raster","rgba","depth"].into_iter().all(|k|jstr(a,k)==jstr(z,k))||a.get("bytes")!=z.get("bytes"){return None;}}
                 for lane in [0,1]{let rows=quality.get(&format!("{name}/{lane}"))?.as_array()?;if rows.len()!=3{return None;}
                     let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                     for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                         if !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)||jstr(a,"positions")!=jstr(z,"positions"){return None;}}}
             }
             if union.len()!=15{return None;}Some(())
         }
         let ok=check().is_some();eprintln!("BATH593 GUARD certified_union_native={ok} ordinary_activation_pending=true");ok
     })
 }

 // Existing (0,53) shader, exact p2 whole static span, nonmirror extension only.
 const BATH595_SHA:&str="FB652CA2EC2D603F02F336BCDC1C9B16BD6A5D8C2EFD79C55402F0601665D144";
 static BATH595_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn bath595_prevalidated()->bool{
     if !bath593_prevalidated(){return false;}
     *BATH595_OK.get_or_init(||{
         fn check()->Option<()>{
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             if !jtrue(&i,"bath595_wall_experimental")||!same_sha(jstr(&i,"bath595_wall_proof_sha256")?,BATH595_SHA){return None;}
             let p=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-1ffd6eb1cf9e4cf78ec5754464cc132c\bath595-receipt.json");
             if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
             let bytes=bounded_read(p,2*1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),BATH595_SHA){return None;}
             let e:serde_json::Value=serde_json::from_slice(&bytes).ok()?;
             if jstr(&e,"schema")!=Some("bath595-wall53-existing-shader-native-aba-v1")||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                 ||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(&e,k))
                 ||!same_sha(jstr(&e,"base593_receipt_sha256")?,BATH593_SHA)
                 ||!same_sha(jstr(&e,"manifest_sha256")?,"6D7AAEAD0111DF3305AF393AB6926EA79CD5039DD245CD32B500555557DED2D2")
                 ||!same_sha(jstr(&e,"exe_sha256")?,"89FE2C3859D004F3CC4C84EA7C8F9FC8A1FB528805010CF41473E8F7244F9E77")
                 ||!same_sha(jstr(&e,"compile_receipt_sha256")?,"BF6BED2F8981CBC4B28EE30679120AF78F4166807F91A714A17C8ED35B490F34"){return None;}
             let summary=e.get("summary")?.as_object()?;let atlas=e.get("atlas_quality")?.as_object()?;let quality=e.get("quality")?.as_object()?;
             if summary.len()!=11||atlas.len()!=11||quality.len()!=22||e.get("case_states")?.as_array()?.len()!=11||e.get("paid_cases")?.as_array()?.len()!=6{return None;}
             for (name,v) in summary{
                 let add=matches!(name.as_str(),"r1474"|"r1566"|"r1774"|"r1886"|"r1894"|"r2014");
                 let old_tile=matches!(name.as_str(),"r1090"|"r1870");
                 for arm in ["A","B","C"]{
                     let x=v.get(arm)?;let a=v.get("A")?;let expected=if old_tile||add&&arm=="B"{[1,14424]}else{[0,0]};
                     if x.get("wall_usage")?.as_array()?.iter().map(|z|z.as_u64()).collect::<Option<Vec<_>>>()?!=expected
                         ||x.get("gpu")?.get("count")?.as_u64()!=Some(6)||!["coverage","actual_ranges","outcome","raster","packets","slots","aliases"].into_iter().all(|k|jstr(x,k)==jstr(a,k)){return None;}
                     if x.get("paid")!=a.get("paid"){return None;}
                 }
                 if add{let t=|arm:&str|v.get(arm)?.get("gpu")?.get("p90")?.as_f64();let p=|arm:&str|v.get(arm)?.get("wall_issue_gpu_ms")?.as_f64();if t("B")?>=t("A")?.min(t("C")?)||p("B")?>=p("A")?.min(p("C")?){return None;}}
                 let rows=atlas.get(name)?.as_array()?;if rows.len()!=3{return None;}
                 let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                 for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                     if !["raster","rgba","depth"].into_iter().all(|k|jstr(a,k)==jstr(z,k))||a.get("bytes")!=z.get("bytes"){return None;}}
                 for lane in [0,1]{let rows=quality.get(&format!("{name}/{lane}"))?.as_array()?;if rows.len()!=3{return None;}
                     let a=rows.iter().find(|r|jstr(r,"arm")==Some("A"))?;
                     for arm in ["B","C"]{let z=rows.iter().find(|r|jstr(r,"arm")==Some(arm))?;
                         if !same_sha(jstr(a,"rgba")?,jstr(z,"rgba")?)||!same_sha(jstr(a,"depth")?,jstr(z,"depth")?)||jstr(a,"positions")!=jstr(z,"positions"){return None;}}}
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("BATH595 GUARD exact_wall53_native={ok} ordinary_activation_pending=true");ok
     })
 }

 const BATH597_SHA:&str="1EF8120C92A8C5C02C162F1E3F44DAB50B0BDE1045F8C231AEC16987A629929B";
 const BATH597_EXPORT_SHA:&str="04D69D6E48DF185222CBC1E5D96C6EF8E8CCB96B0A07FB3CCFD8AEC0A96BC2DA";
 const BATH597_EXPORT_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-cdfda9df5c964f088ffbed6a4c5eb24b\bath597c-cache-export-receipt.json";
 const BATH597_GENERIC_KEY:&str="0952c6d52c03bd854724165a3dccf8c8f2bb899f94e980b93e59a3199f12cd2e";
 const BATH597_GENERIC_BIN:&str="393155f365908041121ccb332fe4c83009cb18dc2dfc5311773a50a40f431428";
 const BATH597_PART0_KEY:&str="957ef036a52bdcb62714d4638bc7377c154ae1a40854fad2436f83397e0d04d9";
 const BATH597_PART0_BIN:&str="9277522e5a1dd67652e0f28244aaa9d3d977904457795021c2762032f81c4210";
 static BATH597_OK:OnceLock<bool>=OnceLock::new();
 // Source capture before old mirror/tub guards may have completed. This does not admit a draw or link.
 pub(super) fn bath597_capture_requested()->bool{
     if !hex_sha(BATH597_EXPORT_SHA){return false;}
     (||->Option<bool>{let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
         let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
         let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
         Some(jtrue(&i,"bath597_tile_experimental")&&same_sha(jstr(&i,"bath597_tile_proof_sha256")?,BATH597_SHA)&&same_sha(jstr(&i,"bath597_cache_proof_sha256")?,BATH597_EXPORT_SHA))
     })().unwrap_or(false)
 }

 pub(super) fn bath597_prevalidated()->bool{
     if !bath595_prevalidated(){return false;}
     *BATH597_OK.get_or_init(||{
         fn check()->Option<()>{
             if ![BATH597_EXPORT_SHA,BATH597_GENERIC_KEY,BATH597_GENERIC_BIN,BATH597_PART0_KEY,BATH597_PART0_BIN].into_iter().all(hex_sha){return None;}
             let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;
             let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
             let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
             if !jtrue(&i,"bath597_tile_experimental")||!same_sha(jstr(&i,"bath597_tile_proof_sha256")?,BATH597_SHA)
                ||!same_sha(jstr(&i,"bath597_cache_proof_sha256")?,BATH597_EXPORT_SHA){return None;}
             let read=|p:&Path,sha:&str|->Option<serde_json::Value>{
                 if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}
                 let bytes=bounded_read(p,2*1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&bytes)),sha){return None;}
                 serde_json::from_slice(&bytes).ok()
             };
             let native=read(Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-74265bb86b4b4cb6a4aa860a71b86cc8\bath597-receipt.json"),BATH597_SHA)?;
             let export=read(Path::new(BATH597_EXPORT_PATH),BATH597_EXPORT_SHA)?;
             for (e,schema) in [(&native,"bath597-dynamic-family369-tile-native-aba-v1"),(&export,"bath597c-tile-cache-export-reload-native-aba-v1")]{
                 if jstr(e,"schema")!=Some(schema)||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)
                      ||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(e,k)){return None;}
             }
             if !same_sha(jstr(&native,"base595_receipt_sha256")?,BATH595_SHA)||!same_sha(jstr(&export,"base597_receipt_sha256")?,BATH597_SHA){return None;}
             let links=native.get("tile_links")?.as_object()?;let exported=export.get("cache_exports")?.as_object()?;
             if links.len()!=2||exported.len()!=2||native.get("paid_cases")?.as_array()?.len()!=10||export.get("paid_cases")?.as_array()?.len()!=3{return None;}
             for (name,key,bin,vs,fs,n,schema) in [
                 ("-1",BATH597_GENERIC_KEY,BATH597_GENERIC_BIN,"22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95","fc954126ec213481fc753f94826b84ddf66de31765aad802634e9c0dabe90ff8",439u64,"b7d34d31e41db77fff5e57998c0b59f300bf5f63b8c3bcbce018efd502b028c9"),
                 ("0",BATH597_PART0_KEY,BATH597_PART0_BIN,"c3612f43e98b44924f6e85beb13a2e570c98efa0b51a0b09379fb1b273b89b30","8a11134d895876497ac1bfa529461ced76257dddd2998fc05485dae8c0d7682d",225,"29b5a223ecdc3626eff1493fc3b8ba3dc09d1ecb949df4e5a60261c573f36ec7")]{
                 let a=links.get(name)?;let z=exported.get(name)?;
                 for q in [a,z]{if jstr(q,"vs")!=Some(vs)||jstr(q,"fs")!=Some(fs)||q.get("elements")?.as_u64()!=Some(n)||jstr(q,"schema")!=Some(schema){return None;}}
                 if !same_sha(jstr(z,"cache_key")?,key)||!same_sha(jstr(z,"binary_sha256")?,bin)||!jtrue(z,"actual_reload_rendered"){return None;}
             }
             let summary=export.get("summary")?.as_object()?;let atlas=export.get("atlas_quality")?.as_object()?;let quality=export.get("quality")?.as_object()?;
             if summary.len()!=4||atlas.len()!=4||quality.len()!=8{return None;}
             for (name,work) in [("r1090",[1,12408,1,0,0]),("r1770",[1,12408,1,0,1]),("r1886",[1,12408,0,1,0]),("r3766",[0;5])]{
                 let x=summary.get(name)?.get("B")?;
                 if x.get("tile_work")?.as_array()?.iter().map(|z|z.as_u64()).collect::<Option<Vec<_>>>()?!=work{return None;}
             }
             Some(())
         }
         let ok=check().is_some();eprintln!("BATH597 GUARD exact_tile_cached_reload={ok} ordinary_warm_pending=true");ok
     })
 }
 pub(super) fn bath597_cache_pin(key:(i32,i32))->Option<(&'static str,&'static str)>{
     if !bath597_prevalidated(){return None;}match key{(-1,-1)=>Some((BATH597_GENERIC_KEY,BATH597_GENERIC_BIN)),(0,-1)=>Some((BATH597_PART0_KEY,BATH597_PART0_BIN)),_=>None}
 }

 const MIRROR598_SHA:&str="80DAE3116582B76E5247C148D88A0CAABAB9D04C9897109ED958924DDE80CC13";
 const MIRROR598_EXPORT_SHA:&str="3CC828920B25B461847885AAF525E760AA9CBDA19AA486BBF5EA8FB1E218E9BD";
 const MIRROR598_EXPORT_PATH:&str=r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-99d6cab1a09c4203a2bcd7c52443bf5a\mirror598c-cache-export-receipt.json";
 const MIRROR598_KEYS:[&str;4]=["a0125a484fc072aaf505b5de7302802660b996944feb931a419766d2f609968b","038e927250281cabfc8f61c2f694c81f937b866ad438f08025f41aced6129657","5669d89339eb2f7c6fd9e41f4504ed76f56fa1df97823b4a9140fa5b31f2ad38","f3ca70b0381450a4901fc6dd5fe5def222b637ea8ec3ca51f4b1207bb6c98844"];
 const MIRROR598_BINS:[&str;4]=["d1f56acebdc6b487e6555cb40f0dd0a9c91e873f8c1bf49d65ecb07142d73e96","333d9a274b6a2d47521ea041e0fef97bb17ca7f27fd35f5968d4a40fce6e2b23","9dd82eb8ec6a5d5a29cca39743de44397b15cffa1af89893c888d25a906b2128","16d732357c2c913d7ff06c4be69460c1f307eb39ca934e9eb2747a962285d028"];
 static MIRROR598_OK:OnceLock<bool>=OnceLock::new();
 pub(super) fn mirror598_capture_requested()->bool{
    if !hex_sha(MIRROR598_EXPORT_SHA)||!MIRROR598_KEYS.into_iter().chain(MIRROR598_BINS).all(hex_sha){return false;}
    (||->Option<bool>{let exe=std::env::current_exe().ok()?;let slot=owned_slot(exe.parent()?)?;let ip=adjacent(&slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
      let i:serde_json::Value=serde_json::from_slice(&bounded_read(&ip,1024*1024)?).ok()?;
      Some(jtrue(&i,"mirror598_experimental")&&same_sha(jstr(&i,"mirror598_proof_sha256")?,MIRROR598_SHA)&&same_sha(jstr(&i,"mirror598_cache_proof_sha256")?,MIRROR598_EXPORT_SHA))})().unwrap_or(false)
 }
 pub(super) fn mirror598_prevalidated()->bool{
    if !mirror598_capture_requested(){return false;}
    *MIRROR598_OK.get_or_init(||{
      let check=||->Option<()>{let read=|p:&Path,sha:&str|->Option<serde_json::Value>{if !plain(p,false)||!p.canonicalize().ok()?.starts_with(plain_root()?){return None;}let b=bounded_read(p,4*1024*1024)?;if !same_sha(&format!("{:x}",Sha256::digest(&b)),sha){return None;}serde_json::from_slice(&b).ok()};
       let native=read(Path::new(r"X:\OfflineQA\Performance280-Lab\Proof\RUNPARITY560-COMBINED-fde13a95ab4c461f96d6ae67de53dd16\mirror598-receipt.json"),MIRROR598_SHA)?;let export=read(Path::new(MIRROR598_EXPORT_PATH),MIRROR598_EXPORT_SHA)?;
       for (e,schema) in [(&native,"mirror598-reflection-domain-family-native-aba-v1"),(&export,"mirror598c-exact-domain-cache-export-reload-v1")]{if jstr(e,"schema")!=Some(schema)||e.get("mismatches")?.as_u64()!=Some(0)||e.get("display_fps_claimed")?.as_bool()!=Some(false)||!["native_private_fbo","no_visible","no_focus","no_present"].into_iter().all(|k|jtrue(e,k)){return None;}}
       if !same_sha(jstr(&export,"prior_598_receipt_sha256")?,MIRROR598_SHA)||native.get("family_domains")?!=export.get("family_domains")?||native.get("family_links")?!=export.get("family_links")?{return None;}
       let exports=export.get("cache_exports")?.as_object()?;if exports.len()!=4||export.get("summary")?.as_object()?.len()!=5||export.get("atlas_quality")?.as_object()?.len()!=5||export.get("quality")?.as_object()?.len()!=10{return None;}
       for (idx,(section,fs,n,schema)) in [("44","abf4f1d95b69976e8261e8b402e0901dd50a3b82f7ef23e2217e5a009ad00e26",403u64,"2e1ac63ff7669f9e4356f30e85c23411bc5fcc5ecfc8683f40efc11ed1ec407e"),("59","8ebf6e2499a423b4c7fdcdb8a863a7487f96a840c69adc20a90e2f5c1a14f198",403u64,"2e1ac63ff7669f9e4356f30e85c23411bc5fcc5ecfc8683f40efc11ed1ec407e"),("70","97c37652d4f2edca9a356c0c13bea72a3f6a2c9df9651642d277b59c53b96bb1",403u64,"2e1ac63ff7669f9e4356f30e85c23411bc5fcc5ecfc8683f40efc11ed1ec407e"),("113","b957f605c7000a2b6aa9dbde325f62fb296c76c356a31fa4b3a6e64be8e40b14",422u64,"ac20b9949860958a3aff1c49f8d5a7ee6c158655e74851b0d72a2b6423d07e32")].into_iter().enumerate(){let z=exports.get(section)?;if !same_sha(jstr(z,"cache_key")?,MIRROR598_KEYS[idx])||!same_sha(jstr(z,"binary_sha256")?,MIRROR598_BINS[idx])||jstr(z,"vs")!=Some("22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95")||jstr(z,"fs")!=Some(fs)||z.get("elements")?.as_u64()!=Some(n)||jstr(z,"schema")!=Some(schema)||!jtrue(z,"actual_reloaded_rendered"){return None;}}
       let work=export.get("family_proof")?.as_object()?;for(name,want)in [("r1098/B",[1,27564,1,100482,1,200724,1,104727]),("r1770/B",[0,0,0,0,1,200724,1,104727]),("r1566/B",[0;8])]{let rows=work.get(name)?.as_array()?;if rows.len()!=8||rows.iter().any(|x|x.get("counts").and_then(|q|q.as_array()).and_then(|a|a.iter().map(|z|z.as_u64()).collect::<Option<Vec<_>>>()).is_none_or(|a|a!=want)){return None;}}
       Some(())};let ok=check().is_some();eprintln!("MIRROR598 GUARD exact_export_reload={ok} ordinary_warm_pending=true no_cold_link=true");ok
    })
 }
 pub(super) fn mirror598_cache_pin(idx:usize)->Option<(&'static str,&'static str)>{if !mirror598_prevalidated(){return None;}Some((*MIRROR598_KEYS.get(idx)?,*MIRROR598_BINS.get(idx)?))}
