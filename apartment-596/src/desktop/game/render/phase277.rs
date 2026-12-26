//! Hidden Full-HD developer profiler. Nonblocking timestamp ring, no new pass.
use super::{glow,HasContext};
use std::{collections::{BTreeMap,VecDeque},time::Instant};

const K:usize=15;
const FULL:u16=(1u16<<K)-1;
const NAMES:[&str;12]=["callback","actor_pre","shadow_prepare","bath_mirror","depth",
    "opaque","alpha","actor_post","hands_water","finish","other","room"];
type Durations=[f64;NAMES.len()];
struct Bucket {slot:usize,mask:u16,flags:u8,tiles:u8,frags:Option<glow::Query>}
pub(super) struct Trace {slot:usize,queries:[glow::Query;K],mask:u16,pub flags:u8,pub tiles:u8,frags:Option<glow::Query>,frag_state:u8}
pub(super) unsafe fn mark(gl:&glow::Context,t:&mut Option<Trace>,i:usize){
    if let Some(t)=t{
        if t.mask&(1u16<<i)==0{
            gl.query_counter(t.queries[i],glow::TIMESTAMP);
            t.mask|=1u16<<i;
        }
    }
}
// GL_ARB_pipeline_statistics_query: FRAGMENT_SHADER_INVOCATIONS_ARB.
const FRAGMENT_INVOCATIONS:u32=0x82F4;
pub(super) unsafe fn opaque_begin(gl:&glow::Context,t:&mut Option<Trace>){
    if let Some(t)=t{
        if let Some(q)=t.frags.filter(|_|t.frag_state==0){
            gl.begin_query(FRAGMENT_INVOCATIONS,q);
            t.frag_state=1;
        }
    }
}
pub(super) unsafe fn opaque_end(gl:&glow::Context,t:&mut Option<Trace>){
    if let Some(t)=t{
        if t.frag_state==1{
            gl.end_query(FRAGMENT_INVOCATIONS);
            t.frag_state=2;
        }
    }
}
#[derive(Default)]
pub(super) struct Probe {
    slots:Vec<[glow::Query;K]>, used:[bool;8], queued:VecDeque<Bucket>,
    data:BTreeMap<(u8,u8),Vec<Durations>>, start:Option<Instant>,
    fragment_state:Option<&'static str>,
    fragment_slots:[Option<glow::Query>;8],
    fragment_data:BTreeMap<(u8,u8),Vec<u64>>,
    index:u32, dropped:usize, submitted:usize, rejected:usize, done:bool, dynamic_leg440:Option<usize>,
}
pub(super) fn dynamic440()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||cfg!(all(feature="room-dev",target_os="windows")) && super::super::dynamic418::enabled()
        && std::env::var("OPENANI_PERF_DYNAMIC_PHASE440").as_deref()==Ok("1"))
}
fn enabled(gl:&glow::Context)->bool{
    #[cfg(feature="room-dev")]
    {
        static QA:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        return *QA.get_or_init(||{
            let v=gl.version();
            (std::env::var_os("OPENANI_QA_GPU_PHASES277").is_some() || dynamic440()) && !v.is_embedded &&
            (v.major>3 || (v.major==3 && v.minor>=3) ||
              gl.supported_extensions().contains("GL_ARB_timer_query"))
        });
    }
    #[cfg(not(feature="room-dev"))]
    {let _=gl;false}
}
fn setting(name:&str,min:usize,max:usize,default:usize)->usize{
    std::env::var(name).ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(default).clamp(min,max)
}
fn stride()->usize{
    static S:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
    *S.get_or_init(||setting("OPENANI_QA_PHASE_STRIDE277",1,8,2))
}
fn target()->usize{
    static N:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
    *N.get_or_init(||setting("OPENANI_QA_PHASE_FRAMES277",32,240,96))
}
fn timings(t:[u64;K])->Option<Durations>{
    if t[0]==0 || t.windows(2).any(|p|p[0]>p[1]){return None;}
    let d=|i:usize,j:usize|(t[j]-t[i]) as f64*1e-6;
    let total=d(0,14);
    let mut out=[total,d(1,2),d(3,4),d(5,6),d(6,7),d(8,9),
        d(9,10),d(11,12),d(12,13),d(13,14),0.,d(2,11)];
    out[10]=(total-out[1..10].iter().sum::<f64>()).max(0.);
    Some(out)
}
impl Probe {
    pub(super) unsafe fn begin(&mut self,gl:&glow::Context,exact:bool,leg440:Option<usize>,done440:bool)->Option<Trace>{
        if !enabled(gl) || self.done{return None;}
        let dynamic=dynamic440();
        if dynamic{
            self.poll(gl);
            if done440 && self.dynamic_leg440.is_some(){self.report();return None;}
            let Some(leg)=leg440 else{return None;};
            if !exact || leg>=3 || self.dynamic_leg440.is_some_and(|old|old!=leg){self.rejected+=1;return None;}
            self.dynamic_leg440=Some(leg);
        }else if !exact{
            self.reset();return None;
        }
        let elapsed=self.start.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        if !dynamic && elapsed<11.0{return None;}
        if self.fragment_state.is_none(){
            self.fragment_state=Some(if dynamic || std::env::var("OPENANI_QA_OPAQUE_FRAGS277").as_deref()!=Ok("1"){
                "off"
            }else if gl.supported_extensions().contains("GL_ARB_pipeline_statistics_query"){
                "enabled"
            }else{
                "unsupported_GL_ARB_pipeline_statistics_query"
            });
        }
        self.poll(gl);
        let actual=self.data.values().map(|x|x.len()).sum::<usize>();
        if !dynamic && (actual>=target() || elapsed>26.5){
            self.report();
            return None;
        }
        self.index=self.index.wrapping_add(1);
        if self.index as usize%(if dynamic{4}else{stride()})!=0{return None;}
        let slot=match self.used.iter().position(|x|!*x){
            Some(x)=>x,
            None=>{self.dropped+=1;return None;}
        };
        if slot==self.slots.len(){
            let mut q=Vec::with_capacity(K);
            for _ in 0..K{
                match gl.create_query(){
                    Ok(h)=>q.push(h),
                    Err(_)=>{
                        for x in q{gl.delete_query(x);}
                        self.dropped+=1;return None;
                    }
                }
            }
            self.slots.push(q.try_into().ok()?);
        }
        if self.fragment_state==Some("enabled") && self.fragment_slots[slot].is_none(){
            match gl.create_query(){
                Ok(q)=>self.fragment_slots[slot]=Some(q),
                Err(_)=>self.fragment_state=Some("query_allocation_failed"),
            }
        }
        let frags=if self.fragment_state==Some("enabled"){self.fragment_slots[slot]}else{None};
        self.used[slot]=true;
        self.submitted+=1;
        let mut trace=Some(Trace{slot,queries:self.slots[slot],mask:0,flags:0,tiles:0,frags,frag_state:0});
        mark(gl,&mut trace,0);
        trace
    }
    pub(super) unsafe fn end(&mut self,gl:&glow::Context,mut t:Option<Trace>){
        opaque_end(gl,&mut t);
        mark(gl,&mut t,14);
        if let Some(t)=t{
            self.queued.push_back(Bucket{slot:t.slot,mask:t.mask,flags:t.flags,tiles:t.tiles,frags:t.frags.filter(|_|t.frag_state==2)});
        }
    }
    unsafe fn poll(&mut self,gl:&glow::Context){
        if self.queued.is_empty(){return;}
        let v=gl.version();
        let qbo=v.major>4 || (v.major==4 && v.minor>=4) ||
            gl.supported_extensions().contains("GL_ARB_query_buffer_object");
        let previous=if qbo {gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
        if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
        while let Some(b)=self.queued.front(){
            let q=self.slots[b.slot];
            if gl.get_query_parameter_u32(q[K-1],glow::QUERY_RESULT_AVAILABLE)==0{break;}
            if let Some(id)=b.frags{
                if gl.get_query_parameter_u32(id,glow::QUERY_RESULT_AVAILABLE)==0{break;}
            }
            let b=self.queued.pop_front().unwrap();
            self.used[b.slot]=false;
            if b.mask!=FULL{self.rejected+=1;continue;}
            // All markers are ordered on the same GL stream. The final
            // query's availability proves older timestamps can be read.
            let mut t=[0u64;K];
            for (id,p) in q.into_iter().zip(&mut t){
                gl.get_query_parameter_u64_with_offset(id,glow::QUERY_RESULT,p as *mut u64 as usize);
            }
            match timings(t){
                Some(x)=>{
                    let key=(b.flags,b.tiles);
                    self.data.entry(key).or_default().push(x);
                    if let Some(q)=b.frags{
                        let mut fragments=0u64;
                        gl.get_query_parameter_u64_with_offset(q,glow::QUERY_RESULT,&mut fragments as *mut u64 as usize);
                        self.fragment_data.entry(key).or_default().push(fragments);
                    }
                },
                None=>self.rejected+=1,
            }
        }
        if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,previous);}
    }
    pub(super) unsafe fn destroy(self,gl:&glow::Context){
        for q in self.slots.into_iter().flatten().chain(self.fragment_slots.into_iter().flatten()){gl.delete_query(q);}
    }
    fn reset(&mut self){
        if self.start.take().is_some(){
            self.data.clear();self.fragment_data.clear();self.index=0;
            // Never recycle a timestamp still in flight. The final stamp
            // on each rejected sample must still become available first.
            for b in &mut self.queued{b.mask=0;}
            self.dropped=0;self.submitted=0;self.rejected=0;
        }
    }
    fn report(&mut self){
        self.done=true;
        let completed=self.data.values().map(|x|x.len()).sum::<usize>();
        let mut text=format!("GPU_PHASES277 viewport=1920x1080 render_scale=100 completed={completed} submitted={} skipped_ring_full={} rejected={} pending={} stride={}\n",
            self.submitted,self.dropped,self.rejected,self.queued.len(),if self.dynamic_leg440.is_some(){4}else{stride()});
        if let Some(leg)=self.dynamic_leg440{text.push_str(&format!("PHASE440 leg={leg} completed={completed} submitted={} dropped={} rejected={} pending={} stride=4 diagnostic_not_throughput=true\n",self.submitted,self.dropped,self.rejected,self.queued.len()));}
        text.push_str("flags: actor=1 shadow_tiles=2 mirror=4 depth_prepass=8 transparent=16 hands_water=32 scaled_finish=64\n");
        if let Some(state)=self.fragment_state.filter(|x|*x!="off"){
            text.push_str(&format!("OPAQUE_FRAGS277 status={state} scope=mesh_draw_opaque_only
"));
        }
        for (&(flags,tiles),rows) in &self.data{
            text.push_str(&format!("cohort flags={flags} atlas_tiles={tiles} frames={}\n",rows.len()));
            if let Some(row)=self.fragment_data.get(&(flags,tiles)){
                let mut n=row.clone();
                n.sort_unstable();
                let q=|p:f64|n[((n.len()-1) as f64*p).round() as usize];
                text.push_str(&format!("  opaque_fragment_invocations frames={} p50={} p90={} min={} max={}
",n.len(),q(0.5),q(0.9),n[0],n[n.len()-1]));
            }
            for (i,name) in NAMES.iter().enumerate(){
                let absent=match i {1|7=>flags&1==0,2=>flags&2==0,3=>flags&4==0,6=>flags&16==0,8=>flags&32==0,9=>flags&64==0,_=>false};
                if absent && self.dynamic_leg440.is_none() {
                    // Camera depth always clears, so phase 4 has an explicit
                    // co-group even when the prepass itself is disabled.
                    text.push_str(&format!("  {name} inactive\n"));continue;
                }
                let mut x=rows.iter().map(|r|r[i]).collect::<Vec<_>>();
                x.sort_by(f64::total_cmp);
                let q=|p:f64|x[((x.len()-1) as f64*p).round() as usize];
                if self.dynamic_leg440.is_some() || matches!(std::env::var("OPENANI_QA_ACTOR_LOOP360").as_deref(),Ok("control"|"1")) || matches!(std::env::var("OPENANI_QA_UNIFORM_DEPTH367").as_deref(),Ok("control"|"on")) || matches!(std::env::var("OPENANI_QA_COVERAGE366").as_deref(),Ok("control"|"on")) || matches!(std::env::var("OPENANI_QA_TILE_REGION365").as_deref(),Ok("control"|"family369")) || matches!(std::env::var("OPENANI_QA_WC_TABLE371").as_deref(),Ok("control"|"on")) || matches!(std::env::var("OPENANI_QA_LIGHT_SUPPORT369").as_deref(),Ok("control"|"on")) || matches!(std::env::var("OPENANI_QA_GENERIC_NK373").as_deref(),Ok("control"|"on")) || matches!(std::env::var("OPENANI_QA_MIRROR_PACK375").as_deref(),Ok("control"|"on")) || matches!(std::env::var("OPENANI_QA_HANDS_RANGE377").as_deref(),Ok("control"|"on")){
                    text.push_str(&format!("  {name} p50_ms={:.6} p90_ms={:.6} p99_ms={:.6}\n",q(0.5),q(0.9),q(0.99)));
                }else{
                    text.push_str(&format!("  {name} p50_ms={:.6} p90_ms={:.6}\n",q(0.5),q(0.9)));
                }
            }
        }
        eprint!("{text}");
        if let Some(dir)=std::env::var_os("OPENANI_VISUAL_QA_OUT"){
            let _=std::fs::write(std::path::PathBuf::from(dir).join("gpu-phases277.txt"),text);
        }
    }
}
#[cfg(test)]
mod tests277{
    #[test]
    fn partitions_roundtrip(){
        let x=super::timings(std::array::from_fn(|i|1+i as u64*1_000_000)).unwrap();
        assert_eq!(x,[14.,1.,1.,1.,1.,1.,1.,1.,1.,1.,5.,9.]);
        assert!(super::timings([0;15]).is_none());
    }
}

