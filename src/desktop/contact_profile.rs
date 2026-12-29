//! Opt-in diagnostics for exact garment contact work; no clocks/atomics when off.
use std::sync::{OnceLock,atomic::{AtomicU64,Ordering}};
use std::time::Instant;
const NAMES:[&str;8]=["panel","fit_vertices","shell","hip_guard","nearest","fixed_contact","surface","apply_total"];
pub(super) const PANEL:usize=0;
pub(super) const FIT:usize=1;
pub(super) const SHELL:usize=2;
pub(super) const HIP:usize=3;
pub(super) const NEAREST:usize=4;
pub(super) const FIXED:usize=5;
pub(super) const SURFACE:usize=6;
pub(super) const APPLY:usize=7;
static ACTIVE:OnceLock<bool>=OnceLock::new();
static NS:[AtomicU64;8]=[const{AtomicU64::new(0)};8];
static CALLS:[AtomicU64;8]=[const{AtomicU64::new(0)};8];
static CELLS:AtomicU64=AtomicU64::new(0);
static SCANNED:AtomicU64=AtomicU64::new(0);
static UNIQUE:AtomicU64=AtomicU64::new(0);
static EVAL:AtomicU64=AtomicU64::new(0);
static BODY_TRIANGLES:AtomicU64=AtomicU64::new(0);
static FRAMES:AtomicU64=AtomicU64::new(0);
static BATCH_QUERIES:AtomicU64=AtomicU64::new(0);
static BATCH_LANES:AtomicU64=AtomicU64::new(0);
static BATCH_SINGLE:AtomicU64=AtomicU64::new(0);
static BATCH_GROUPS:AtomicU64=AtomicU64::new(0);
static BATCH_VERIFIED:AtomicU64=AtomicU64::new(0);
pub(super) fn enabled()->bool{*ACTIVE.get_or_init(||std::env::var_os("ANI_CONTACT_PHASES").is_some())}
pub(super) fn start()->Option<Instant>{enabled().then(Instant::now)}
pub(super) fn end(slot:usize,t:Option<Instant>){
    if let Some(t)=t{
        NS[slot].fetch_add(t.elapsed().as_nanos()as u64,Ordering::Relaxed);
        CALLS[slot].fetch_add(1,Ordering::Relaxed);
    }
}
pub(super) fn batch_end(t:Option<Instant>,total:u64,single:u64,lanes:u64,groups:u64,verify:bool){
    if let Some(t)=t{
        NS[NEAREST].fetch_add(t.elapsed().as_nanos()as u64,Ordering::Relaxed);
        CALLS[NEAREST].fetch_add(total,Ordering::Relaxed);
        BATCH_QUERIES.fetch_add(total,Ordering::Relaxed);BATCH_SINGLE.fetch_add(single,Ordering::Relaxed);
        BATCH_LANES.fetch_add(lanes,Ordering::Relaxed);BATCH_GROUPS.fetch_add(groups,Ordering::Relaxed);
        if verify{BATCH_VERIFIED.fetch_add(lanes,Ordering::Relaxed);}
    }else if verify{
        // Explicit verification remains observable even without phase profiling.
        eprintln!("ANI_CONTACT_SIMD verified={lanes} total={total} groups={groups} scalar={single}");
    }
}
pub(super) fn grid(cells:u64,scanned:u64,unique:u64,eval:u64,triangles:usize){
    // Called only in the const PROFILE=true query path.
    CELLS.fetch_add(cells,Ordering::Relaxed);
    SCANNED.fetch_add(scanned,Ordering::Relaxed);
    UNIQUE.fetch_add(unique,Ordering::Relaxed);
    EVAL.fetch_add(eval,Ordering::Relaxed);
    BODY_TRIANGLES.fetch_max(triangles as u64,Ordering::Relaxed);
}
pub(super) fn frame_report(){
    if !enabled(){return;}
    let n=FRAMES.fetch_add(1,Ordering::Relaxed)+1;
    if n%30!=0&&n!=1{return;}
    let frames=if n==1{1}else if n==30{29}else{30};
    let mut line=String::new();
    for (i,name) in NAMES.into_iter().enumerate(){
        use std::fmt::Write;
        let ns=NS[i].swap(0,Ordering::Relaxed);
        let calls=CALLS[i].swap(0,Ordering::Relaxed);
        let _=write!(line," {name}={:.3}ms/{:.1}calls",ns as f64/1e6/frames as f64,calls as f64/frames as f64);
    }
    let cells=CELLS.swap(0,Ordering::Relaxed);let scanned=SCANNED.swap(0,Ordering::Relaxed);
    let unique=UNIQUE.swap(0,Ordering::Relaxed);let eval=EVAL.swap(0,Ordering::Relaxed);let body=BODY_TRIANGLES.swap(0,Ordering::Relaxed);
    let bq=BATCH_QUERIES.swap(0,Ordering::Relaxed);let bl=BATCH_LANES.swap(0,Ordering::Relaxed);
    let bs=BATCH_SINGLE.swap(0,Ordering::Relaxed);let bg=BATCH_GROUPS.swap(0,Ordering::Relaxed);let bv=BATCH_VERIFIED.swap(0,Ordering::Relaxed);
    if bq!=0{eprintln!("ANI_CONTACT_SIMD avg over {frames} frames: total={:.1} shared={:.1} scalar={:.1} groups={:.1} verified={bv}",
        bq as f64/frames as f64,bl as f64/frames as f64,bs as f64/frames as f64,bg as f64/frames as f64);}
    eprintln!("ANI_CONTACT_PHASES avg over {frames} frames:{line}; max_body_tris={body} avg_grid_cells={:.1} avg_scanned={:.1} avg_unique={:.1} avg_exact_closest={:.1}",
        cells as f64/frames as f64,scanned as f64/frames as f64,unique as f64/frames as f64,eval as f64/frames as f64);
}
