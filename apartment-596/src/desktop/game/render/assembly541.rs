// Pending OPTIONAL current-source assembly-only aliases. No ordinary/default
// admission and no cache compilation. Final guard must pin real proof+binary.
use super::{glow,HasContext,interior,coverage467,program_cache335};
use sha2::{Digest,Sha256};
use std::cell::{Cell,RefCell};
const VSH:&str="22cd916506407f256578848c74c1a188fa6936393a31e93413666926923dbb95";
const TARGETS:[(usize,i32,i32,i32,u8,(i32,i32),&str,&str,&str,&str);2]=[
    (71,2750745,3077280,86,2,(9999,-1),"ec2a9a3f64a559bd335a058b0783191b5d62c7817fecadede2bb8a7a8d4374a5","5d6358592b66dfffa5294dfcf4ccec303fb393d7bea60652278916588b07191e","9481b4d41d0c20dbf72e331d2d7d545fcb5a81a248c437ba4bd6c6e07aa3f76f","49c32869f1cb1c9f5ad94b5d1c1bdd260c8654cff2e496cdf0d358afe46c5b0a"),
    (91,3680211,3697239,6,1,(-1,-1),"6cd02f09391ba139dd4794867a0c630d67a90ba89a4d5b116f00052919111902","3f5bce03242892a46fb56570865cba4f54630e56cc888762e54efb5ece0654a1","af680eed2c77a821dadbfbe449dd74f3708cd15c3b91fc82ab52d8ceeaeb54be","4f636256fa3c9930c9f328ad9544cd4f143f8983bb3790945edc85bbf951334f")];
#[derive(Clone,Copy)]struct Pair{ctx:usize,stock:glow::Program,alias:glow::Program,verified:bool,disabled:bool,issued:u64}
thread_local!{static PAIRS:RefCell<[Option<Pair>;2]>=const{RefCell::new([None;2])};static ACTIVE:Cell<[bool;2]>=const{Cell::new([false;2])};}
// PENDING: replaced only by final verified ordinary guard, never an env alone.
const DAY_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN546-NOACTOR-443073115dc54237af0d1f65f7cb866f\offscreen546noactor-partial-day-diagnostic-receipt.json";
const DAY_SHA:&str="cad560d0606123bb061dd2023cddeda5a3768591c91d2826e03103766fc333b4";
const GLASS_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN544-GLASS-734ca72244f54035adeb2377e1a0d24b\offscreen544glass-stock-diagnostic-receipt.json";
const GLASS_SHA:&str="b73d6cd5387f33c85dc917f979379d754b6ddc1b146a54d5f67af3db7fe03600";
const TIMING_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN540C-ASSEMBLY-a64a26943bfa4da6be7ee49f8bdc9499\offscreen540c-assembly-diagnostic-receipt.json";
const TIMING_SHA:&str="3ce3c5f1fd50d21a746fb629efe711c726e591964cf5d91cd6768d58648a7fe8";
const KITCHEN_MASK:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN540D-MASK-9a6dfaa1cb8c46bdbdffae995e76b285\offscreen540d-assembly-diagnostic-receipt.json";
const MASK_SHA:&str="83d4706fa34687c119b227c34214ad6484b6e14de1c1931d4ed8308b4e413552";
const KITCHEN_KEY:&str="e17fec45992ad9df655e791d6a34ded866cc586b7397fa687de209363e713a38";
const KITCHEN_BINARY_SHA:&str="0224af6291c74810c7c7af83fc49052f30087af8564bceb90e9cc99f25409781";
const FAMILY_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN546-FAMILY545B-ad9650f327a442eabddf5622023bb655\offscreen546family545b-diagnostic-receipt.json";
const FAMILY_SHA:&str="90360015eaa8dc428926d06c83d3d7d2800b1db3d9bc3310d17f557c612da4a7";
const SCHEMAS:[&str;2]=["f74a4b3ede58edb0e23e799d6798923bb12652e1174817daae70bb2bcc159001","77ec5aeca8705559ef59aa3a853c40eba1504a7405df4d7d6b05e3d5e2046608"];
const BED_CACHE_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN541-CACHE-a7f4a9061a8b49f38625eb601a608eb3\offscreen541cache-bedroom-native-binary-receipt.json";
const BED_CACHE_SHA:&str="ce8ce439397c6fb2e2a1821728b9c5c1a390664e48664b7400048358a009b8f6";
const BED_TIMING_PROOF:&str=r"X:\OfflineQA\Performance280-Lab\Proof\OFFSCREEN540C-ASSEMBLY-beefd301199b4b7fa1f5d865377d3347\offscreen540c-assembly-diagnostic-receipt.json";
const BED_TIMING_SHA:&str="4daff8dc762bfc77ea059cb0d1f6fffafa85f5e75113503def389bec66fa6dac";
const BED_KEY:&str="df7e2a7b923a936d21b2a8bfe2f847baaa1b4a3bf68fbafb7c41cb38db234cf2";
const BED_BINARY_SHA:&str="2627a27ff4ea1d1b191f50cd8dd5503d1d79b6b8e1fd0558bb3bd947c6f42ba4";
fn read_pinned(path:&std::path::Path,max:u64)->Option<Vec<u8>>{use std::io::Read;let m=std::fs::symlink_metadata(path).ok()?;if !m.is_file()||m.file_type().is_symlink()||m.len()>max{return None;}#[cfg(target_os="windows")]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return None;}}let mut data=Vec::new();std::fs::File::open(path).ok()?.take(max+1).read_to_end(&mut data).ok()?;if data.len() as u64!=m.len(){return None;}Some(data)}
fn sha_bytes(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn proof(path:&str,sha:&str)->Result<serde_json::Value,&'static str>{let raw=read_pinned(std::path::Path::new(path),1024*1024).ok_or("proof_read")?;if sha_bytes(&raw)!=sha{return Err("proof_sha");}serde_json::from_slice(&raw).map_err(|_|"proof_json")}
fn j(v:&serde_json::Value,k:&str,b:bool)->bool{v.get(k).and_then(|x|x.as_bool())==Some(b)}
fn admitted549()->Result<(),&'static str>{
    if !super::ordinary478_guard::room_only547_allowed()||!super::ordinary478_guard::radical501_manual_allowed(){return Err("room_only_manual_guard");}
    let exe=std::env::current_exe().map_err(|_|"current_exe")?.canonicalize().map_err(|_|"canonical_exe")?;let slot=exe.parent().ok_or("exe_parent")?;
    if exe.file_name().and_then(|x|x.to_str())!=Some("OpenANImates-dev356.exe")||slot.file_name().and_then(|x|x.to_str())!=Some("Preview356"){return Err("private_slot");}
    let bytes=read_pinned(&slot.join("launch-intent.json"),1024*1024).ok_or("intent_read")?;let iv:serde_json::Value=serde_json::from_slice(&bytes).map_err(|_|"intent_json")?;
    if iv.get("schema").and_then(|x|x.as_str())!=Some("radical543-bedroom6-rear-manual-intent-v1")||!j(&iv,"no_miyabi",true)||!j(&iv,"assembly549_kitchen86",true)||!j(&iv,"assembly549_bedroom6",true)||!j(&iv,"promotion_allowed",false){return Err("intent_scope");}
    for (k,sha) in [("assembly549_day_sha256",DAY_SHA),("assembly549_glass_sha256",GLASS_SHA),("assembly549_timing_sha256",TIMING_SHA),("assembly549_mask_sha256",MASK_SHA),("assembly549_binary_sha256",KITCHEN_BINARY_SHA),("assembly549_family_sha256",FAMILY_SHA),("assembly549_bed_cache_sha256",BED_CACHE_SHA),("assembly549_bed_timing_sha256",BED_TIMING_SHA),("assembly549_bed_binary_sha256",BED_BINARY_SHA)]{if !iv.get(k).and_then(|x|x.as_str()).is_some_and(|s|s.eq_ignore_ascii_case(sha)){return Err("intent_proof_pin");}}
    let exe_bytes=read_pinned(&exe,256*1024*1024).ok_or("exe_read")?;if !iv.get("binary_sha256").and_then(|x|x.as_str()).is_some_and(|s|s.eq_ignore_ascii_case(&sha_bytes(&exe_bytes))){return Err("exe_sha");}
    let day=proof(DAY_PROOF,DAY_SHA)?;
    if day.get("schema").and_then(|x|x.as_str())!=Some("offscreen546noactor-partial-day-diagnostic-v1")||day.get("complete_views").and_then(|x|x.as_i64())!=Some(2)||!j(&day,"actor_absent",true)||!j(&day,"quality_promoted",false)||!j(&day,"full_suite_completed",false)||!j(&day,"native_context_destroyed",true)||!j(&day,"no_tolerance",true){return Err("day_proof_contract");}
    let views=day.get("views").and_then(|x|x.as_array()).ok_or("day_views")?;if views.len()!=2{return Err("day_view_count");}
    for (v,label,slide) in [(&views[0],"K-open-day",1065353216),(&views[1],"K-closed-day",0)]{if v.get("label").and_then(|x|x.as_str())!=Some(label)||v.get("part").and_then(|x|x.as_i64())!=Some(86)||v.get("indices").and_then(|x|x.as_i64())!=Some(326535)||v.get("slide_bits").and_then(|x|x.as_i64())!=Some(slide)||v.get("hour_bits").and_then(|x|x.as_i64())!=Some(1094713344)||!["target_exact","opaque_exact","alpha_d24_exact","actual_paid"].iter().all(|k|j(v,k,true))||!j(v,"full_ac_stock_exact",false){return Err("day_view_contract");}}
    let glass=proof(GLASS_PROOF,GLASS_SHA)?;if !["no_candidate","original_fbo_untouched","stock_transparent_repeat_nondeterministic","dither_off_does_not_eliminate_stock_variation","native_context_destroyed","no_tolerance"].iter().all(|k|j(&glass,k,true))||!j(&glass,"quality_promoted",false){return Err("glass_contract");}
    let timing=proof(TIMING_PROOF,TIMING_SHA)?;if !j(&timing,"timing",true)||!j(&timing,"diagnostic_only",true)||!j(&timing,"gameplay_fps_measured",false)||!j(&timing,"quality_promoted",false){return Err("timing_contract");}
    let mask=proof(KITCHEN_MASK,MASK_SHA)?;if !j(&mask,"target_mask_exact",true)||!j(&mask,"quality_promoted",false)||!j(&mask,"full_frame_still_required",true){return Err("mask_contract");}
    let b=mask.get("private_cache_artifact").ok_or("mask_cache")?;if b.get("sha256").and_then(|x|x.as_str()).is_none_or(|s|!s.eq_ignore_ascii_case(KITCHEN_BINARY_SHA))||!j(b,"native_binary_reload",true)||!j(b,"typed_schema_exact",true){return Err("native_cache_contract");}
    let family=proof(FAMILY_PROOF,FAMILY_SHA)?;
    if family.get("schema").and_then(|x|x.as_str())!=Some("offscreen546family545b-actual-diagnostic-v1")||family.get("test_exit").and_then(|x|x.as_i64())!=Some(0)||!["canonical_shared_stock_native","actor_absent","remaining_only","native_context_destroyed","owned_pid_exited","external_owned_hwnds_zero","no_tolerance"].iter().all(|k|j(&family,k,true))||!j(&family,"quality_promoted",false)||!j(&family,"prior_day_canonical",false)||family.get("prior_day_receipt_sha256").and_then(|x|x.as_str()).is_none_or(|s|!s.eq_ignore_ascii_case(DAY_SHA)){return Err("family_receipt_contract");}
    let schemas=family.get("actual_family_schemas").and_then(|x|x.as_array()).ok_or("family_schemas")?;if schemas.len()!=2{return Err("family_schema_count");}
    for (n,part) in [86,6].into_iter().enumerate(){if schemas.iter().filter(|s|s.get("part").and_then(|x|x.as_i64())==Some(part)&&s.get("elements").and_then(|x|x.as_i64())==Some(443)&&s.get("schema_sha256").and_then(|x|x.as_str())==Some(SCHEMAS[n])).count()!=1{return Err("family_schema_pin");}}
    let views=family.get("views").and_then(|x|x.as_array()).ok_or("family_views")?;if views.len()!=4{return Err("family_view_count");}
    // Night kitchen failed full RGB against deterministic stock: never enable it.
    let k=&views[0];if k.get("label").and_then(|x|x.as_str())!=Some("K-partial-night")||!j(k,"opaque_exact",true)||!j(k,"full_ab_exact",false)||!j(k,"full_ac_stock_exact",true){return Err("kitchen_night_rejection");}
    for (v,label,slide,hour) in [(&views[1],"B-open-day",1065353216,1094713344),(&views[2],"B-closed-day",0,1094713344),(&views[3],"B-partial-night",1056964608,1102577664)]{if v.get("label").and_then(|x|x.as_str())!=Some(label)||v.get("part").and_then(|x|x.as_i64())!=Some(6)||v.get("indices").and_then(|x|x.as_i64())!=Some(17028)||v.get("slide_bits").and_then(|x|x.as_i64())!=Some(slide)||v.get("hour_bits").and_then(|x|x.as_i64())!=Some(hour)||!["target_exact","opaque_exact","alpha_d24_exact","actual_paid","full_ab_exact","full_ac_stock_exact","full_bc_exact"].iter().all(|k|j(v,k,true)){return Err("bedroom_native_contract");}}
    let bed=proof(BED_CACHE_PROOF,BED_CACHE_SHA)?;if !j(&bed,"native_binary_reload",true)||!j(&bed,"typed_schema_exact",true)||!j(&bed,"quality_promoted",false)||bed.get("actual_cache_sha256").and_then(|x|x.as_str()).is_none_or(|s|!s.eq_ignore_ascii_case(BED_BINARY_SHA))||bed.get("prior_timing_sha256").and_then(|x|x.as_str()).is_none_or(|s|!s.eq_ignore_ascii_case(BED_TIMING_SHA)){return Err("bedroom_cache_contract");}
    let timing=proof(BED_TIMING_PROOF,BED_TIMING_SHA)?;if !j(&timing,"timing",true)||!j(&timing,"diagnostic_only",true)||!j(&timing,"quality_promoted",false)||!j(&timing,"gameplay_fps_measured",false){return Err("bedroom_timing_contract");}
    eprintln!("ASSEMBLY549 ADMITTED room_only=true kitchen86_day_opaque_exact=true kitchen_night_stock=true bedroom6_three_native_exact=true canonical_ledger=true experimental_manual=true no_global_raster_claim=true no_promotion=true");Ok(())
}
pub(super) fn enabled()->bool{if super::ordinary478_guard::rebase551_allowed(){return false;}static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();*ON.get_or_init(||match admitted549(){Ok(())=>true,Err(stage)=>{eprintln!("ASSEMBLY549 GUARD_REJECT stage={stage} parts=86,6 stock_fallback=true");false}})}
fn cache_pin(part:i32)->Option<(&'static str,&'static str)>{match part{86=>Some((KITCHEN_KEY,KITCHEN_BINARY_SHA)),6=>Some((BED_KEY,BED_BINARY_SHA)),_=>None}}
fn sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
pub(super) fn cert(scene:&interior::Scene,spans:&[(i32,i32,(i32,i32))],v:&[interior::Vertex],i:&[u32],fetch:bool,weld:u8)->[bool;2]{
    if !enabled()||!scene.exact_static280||fetch||weld!=0||scene.opaque!=8346141||v.len()!=2460392||i.len()!=11318184||scene.indices.len()!=i.len()||scene.vertices.len()!=v.len(){return [false;2];}
    std::array::from_fn(|n|{let (section,lo,hi,part,wing,key,eh,vh,_,_)=TARGETS[n];
        let Some(s)=scene.sections.get(section)else{return false;};if scene.sections[section-1].end!=lo||s.end!=hi||s.wing!=wing||s.nonbath435!=0||s.stock{return false;}
        let overlap=spans.iter().filter(|x|x.0<hi&&x.1>lo).copied().collect::<Vec<_>>();
        if (part==86&&overlap.as_slice()!=[(lo,hi,key)])||(part==6&&!overlap.is_empty()){return false;}
        let(mut e,mut h)=(Sha256::new(),Sha256::new());
        for &j in &i[lo as usize..hi as usize]{let Some(x)=v.get(j as usize)else{return false;};if !x.iter().all(|x|x.is_finite())||x[12]!=part as f32{return false;}e.update(j.to_le_bytes());for z in x{h.update(z.to_bits().to_le_bytes());}}
        let exact=format!("{:x}",e.finalize())==eh&&format!("{:x}",h.finalize())==vh;
        eprintln!("ASSEMBLY549 MESH part={part} range={lo}..{hi} exact={exact} actual_upload_arrays=true physical_ebo={} whole_issue_only=true",i.len());exact
    })
}
pub(super) unsafe fn install_cached(gl:&glow::Context,stock:glow::Program,v:&str,f:&str){
    if !enabled(){return;}let vs=sha(v);if vs!=VSH{eprintln!("ASSEMBLY549 SOURCE_REJECT part=unknown stage=vertex actual={vs} expected={VSH} stock_fallback=true no_compile=true");return;}
    let fs=sha(f);let Some(n)=TARGETS.iter().position(|t|t.8==fs)else{eprintln!("ASSEMBLY549 SOURCE_REJECT part=unknown stage=fragment actual={fs} expected_kitchen={} expected_bedroom={} stock_fallback=true no_compile=true",TARGETS[0].8,TARGETS[1].8);return;};let part=TARGETS[n].3;
    if PAIRS.with(|p|p.borrow()[n].is_some()){return;}
    let renderer=gl.get_parameter_string(glow::RENDERER);let vendor=gl.get_parameter_string(glow::VENDOR);
    if !matches!(renderer.as_str(),"NVIDIA GeForce RTX 3050 Laptop GPU"|"NVIDIA GeForce RTX 3050 Laptop GPU/PCIe/SSE2")||vendor!="NVIDIA Corporation"{return;}
    if f.matches("flat in int assembly;").count()!=1{return;}
    let alias_src=f.replacen("flat in int assembly;",&format!("const int assembly={part};"),1);
    if sha(&alias_src)!=TARGETS[n].9{eprintln!("ASSEMBLY549 SOURCE_REJECT part={part} stage=alias_fragment stock_fallback=true no_compile=true");return;}
    let Some((expected_key,expected_file))=cache_pin(part)else{return;};
    let Some(key)=super::cache_key358(gl,v,&alias_src)else{eprintln!("ASSEMBLY549 CACHE_MISS part={part} source_link=false stock_fallback=true");return;};
    if program_cache335::digest391(&key)!=expected_key{eprintln!("ASSEMBLY549 CACHE_KEY_MISMATCH part={part} source_link=false stock_fallback=true");return;}
    let Some(alias)=program_cache335::load_pinned541(gl,&key,expected_file)else{eprintln!("ASSEMBLY549 CACHE_MISS part={part} source_link=false stock_fallback=true");return;};
    if let Err(e)=coverage467::register_family(gl,stock,alias,443,SCHEMAS[n]){gl.delete_program(alias);eprintln!("ASSEMBLY549 REGISTER_FALLBACK part={part} error={e}");return;}
    PAIRS.with(|p|p.borrow_mut()[n]=Some(Pair{ctx:gl as *const _ as usize,stock,alias,verified:false,disabled:false,issued:0}));
    eprintln!("ASSEMBLY549 CACHE_LINK part={part} stock={stock:?} alias={alias:?} exact_source=true pinned_binary=true native_cache_only=true no_glsl_compile=true canonical_elements=443 schema={}",SCHEMAS[n]);
}
pub(super) unsafe fn detach(gl:&glow::Context,stock:glow::Program){
    PAIRS.with(|s|for p in s.borrow_mut().iter_mut(){if p.is_some_and(|x|x.ctx==gl as *const _ as usize&&x.stock==stock){let x=p.take().unwrap();coverage467::unregister_family_alias(gl,stock,x.alias);gl.delete_program(x.alias);}});
}
#[derive(Clone,Copy,Default,PartialEq,Eq)]struct Counters{encountered:u64,eligible:u64,paid:u64,fallback:u64,reasons:u32}
thread_local!{static FRAME549:RefCell<[Counters;2]>=RefCell::new([Counters::default();2]);static TOTAL549:RefCell<[Counters;2]>=RefCell::new([Counters::default();2]);static LAST549:Cell<[Option<Counters>;2]>=const{Cell::new([None;2])};static FRAMES549:Cell<u64>=const{Cell::new(0)};}
fn seen(n:usize){FRAME549.with(|x|x.borrow_mut()[n].encountered+=1);}
fn declined(n:usize,bit:u32)->bool{FRAME549.with(|x|{let mut x=x.borrow_mut();x[n].reasons|=bit;x[n].fallback+=1;});false}
pub(super) struct Arm;
impl Drop for Arm{fn drop(&mut self){ACTIVE.with(|x|x.set([false;2]));if !enabled(){return;}let fs=FRAME549.with(|x|*x.borrow());let seq=FRAMES549.with(|x|{let n=x.get()+1;x.set(n);n});for n in 0..2{let f=fs[n];let t=TOTAL549.with(|x|{let mut ts=x.borrow_mut();let t=&mut ts[n];t.encountered+=f.encountered;t.eligible+=f.eligible;t.paid+=f.paid;t.fallback+=f.fallback;t.reasons|=f.reasons;*t});let changed=LAST549.with(|x|{let mut v=x.get();let changed=v[n]!=Some(f);v[n]=Some(f);x.set(v);changed});if changed||seq%120==0{eprintln!("ASSEMBLY549 FRAME part={} seq={seq} encountered={} eligible={} paid={} fallback={} reason_bits=0x{:x} total_encountered={} total_eligible={} total_paid={} total_fallback={} accumulated_reason_bits=0x{:x}",TARGETS[n].3,f.encountered,f.eligible,f.paid,f.fallback,f.reasons,t.encountered,t.eligible,t.paid,t.fallback,t.reasons);}}}}
pub(super) fn begin(reasons:[u32;2])->Arm{FRAME549.with(|x|*x.borrow_mut()=reasons.map(|reasons|Counters{reasons,..Default::default()}));let enabled=enabled();ACTIVE.with(|x|x.set(reasons.map(|r|enabled&&r==0)));Arm}
thread_local!{static MISMATCH550:RefCell<[Vec<(i32,i32,(i32,i32))>;2]>=RefCell::new([Vec::new(),Vec::new()]);}
fn log_mismatch550(n:usize,lo:i32,hi:i32,key:(i32,i32),stock:glow::Program){
    MISMATCH550.with(|m|{let mut m=m.borrow_mut();let s=&mut m[n];let x=(lo,hi,key);if s.len()<16&&!s.contains(&x){s.push(x);let t=TARGETS[n];eprintln!("ASSEMBLY550 ISSUE_MISMATCH part={} observed_range={lo}..{hi} observed_key={key:?} observed_program={stock:?} expected_range={}..{} expected_key={:?} original_draw_stock=true no_geometry_change=true",t.3,t.1,t.2,t.5);}});
}
pub(super) unsafe fn issue(gl:&glow::Context,cert:[bool;2],lo:i32,hi:i32,key:(i32,i32),count:i32,stock:glow::Program,write:bool)->bool{
    if !enabled(){return false;}
    let Some(n)=TARGETS.iter().position(|t|lo<t.2&&hi>t.1)else{return false;};seen(n);
    if !ACTIVE.with(|x|x.get()[n]){return declined(n,1<<16);}
    if count!=1||!write{return declined(n,1<<17);}
    if (TARGETS[n].1,TARGETS[n].2,TARGETS[n].5)!=(lo,hi,key){log_mismatch550(n,lo,hi,key,stock);return declined(n,1<<18);}
    if !cert[n]{return declined(n,1<<19);}
    // Never intercept active extra coverage, mirror, portrait, depth-only or
    // partial ranges. Exact native 1080p RGBA/D24 MSAA2 proof domain only.
    let mut vp=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut vp);
    if vp!=[0,0,1920,1080]||gl.get_parameter_i32(glow::SAMPLES)!=2||gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock)||gl.get_parameter_i32(glow::DEPTH_FUNC)!=glow::LEQUAL as i32||!gl.is_enabled(glow::DEPTH_TEST)||gl.is_enabled(glow::BLEND)||gl.is_enabled(glow::SAMPLE_ALPHA_TO_COVERAGE)||gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK)!=[true;4]||!gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]{return declined(n,1<<20);}
    PAIRS.with(|s|{let mut slots=s.borrow_mut();let Some(p)=slots[n].as_mut()else{return declined(n,1<<21);};if p.disabled||p.ctx!=gl as *const _ as usize||p.stock!=stock||!coverage467::ready_family(gl,stock,p.alias){return declined(n,1<<22);}FRAME549.with(|x|x.borrow_mut()[n].eligible+=1);
        let first=!p.verified;let writes=match coverage467::flush_family(gl,stock,p.alias,first){Ok(n)=>n,Err(e)=>{p.disabled=true;gl.use_program(Some(stock));eprintln!("ASSEMBLY549 ISSUE_FALLBACK part={} reason={e}",TARGETS[n].3);return declined(n,1<<23);}};
        if first&&writes!=443{p.disabled=true;gl.use_program(Some(stock));eprintln!("ASSEMBLY549 TYPED_REJECT part={} first_uploaded={writes} expected=443 stock_fallback=true",TARGETS[n].3);return declined(n,1<<23);}p.verified=true;gl.use_program(Some(p.alias));gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);gl.use_program(Some(stock));p.issued+=1;FRAME549.with(|x|x.borrow_mut()[n].paid+=1);
        // Once the alias actually drew, never double-draw stock. Disable only
        // future alias issues on any unexpected GL error.
        if gl.get_error()!=glow::NO_ERROR{p.disabled=true;eprintln!("ASSEMBLY549 POSTDRAW_ERROR part={} future_stock_fallback=true",TARGETS[n].3);}
        if first||p.issued%120==0{eprintln!("ASSEMBLY549 PAID part={} range={lo}..{hi} count={} dirty_uploaded={writes} first_typed_exact={first} actual_whole_draw=true native_cache_only=true no_double_draw=true",TARGETS[n].3,p.issued);}true
    })
}