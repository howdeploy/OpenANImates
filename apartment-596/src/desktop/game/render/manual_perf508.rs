// Manual experimental callback telemetry only. No input, foreground checks, waits,
// window/process control, or displayed/presented FPS claims. The enclosing renderer
// enables this solely inside a validated private manual RADICAL508 opt-in.
use eframe::glow::{self,HasContext};
use std::{collections::VecDeque,time::Instant};
const RING:usize=8;
const WINDOW:usize=512;
const REPORT_EVERY:u64=240;
const SAMPLE_STRIDE:u64=4;
const NAMES:[&str;4]=["kitchen_hotspot","living_hotspot","corridor_hotspot","other"];
type Pair=(glow::Query,glow::Query);
#[derive(Default)]
struct Series{values:VecDeque<f32>}
impl Series{
    fn put(&mut self,x:f32){if !x.is_finite()||x<0.{return;}if self.values.len()==WINDOW{self.values.pop_front();}self.values.push_back(x);}
    fn summary(&self)->(usize,Option<f32>,Option<f32>,Option<f32>,Option<f32>,Option<f32>){
        let mut v:Vec<_>=self.values.iter().copied().collect();v.sort_by(f32::total_cmp);
        let n=v.len();if n==0{return (0,None,None,None,None,None);}
        let p=|pct:f32|v[((n-1) as f32*pct).round() as usize];
        let mean=v.iter().sum::<f32>()/n as f32;
        let low_count=(n+99)/100;
        let slow=v[n-low_count..].iter().sum::<f32>()/low_count as f32;
        (n,Some(p(0.90)),Some(p(0.99)),Some(v[n-1]),
            (mean>0.).then(||1000./mean),(slow>0.).then(||1000./slow))
    }
}
#[derive(Default)]
struct Region{
    frames:u64,issued:u64,gpu_resolved:u64,gpu_skipped:u64,
    transition_intervals:u64,gaps_ge_1000ms:u64,
    alias_frames:u64,alias_draws:[u64;3],alias_indices:[u64;3],
    kind3_frames:u64,kind3_draws:u64,kind3_indices:u64,
    cpu:Series,gpu:Series,interval:Series,
}
struct Pending{pair:Pair,leg:usize}
pub(super) struct Ticket{at:Instant,leg:usize,pair:Option<Pair>}
#[derive(Default)]
pub(super) struct Probe{
    regions:[Region;4],free:Vec<Pair>,pending:VecDeque<Pending>,allocated:usize,
    total:u64,not_ready:u64,last:Option<(Instant,usize)>,
    frame_alias:Option<(usize,[u64;3],[u64;3],[u64;2])>,
}
impl Probe{
    unsafe fn drain(&mut self,gl:&glow::Context){
        // Only read completed timestamp pairs. Bounded max eight and never wait.
        while let Some(job)=self.pending.front(){
            let (a,b)=job.pair;
            if gl.get_query_parameter_u32(b,glow::QUERY_RESULT_AVAILABLE)==0{break;}
            let v=gl.version();
            let qbo=v.major>4||(v.major==4&&v.minor>=4)||gl.supported_extensions().contains("GL_ARB_query_buffer_object");
            let previous=if qbo{gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
            if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
            let mut start=0u64;let mut end=0u64;
            gl.get_query_parameter_u64_with_offset(a,glow::QUERY_RESULT,&mut start as *mut u64 as usize);
            gl.get_query_parameter_u64_with_offset(b,glow::QUERY_RESULT,&mut end as *mut u64 as usize);
            if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,previous);}
            let leg=job.leg;
            let record=&mut self.regions[leg];
            if start!=0&&end>=start{
                record.gpu.put((end-start) as f32/1_000_000.);
                record.gpu_resolved+=1;
            }else{record.gpu_skipped+=1;}
            self.pending.pop_front();self.free.push((a,b));
        }
    }
    unsafe fn acquire(&mut self,gl:&glow::Context)->Option<Pair>{
        if let Some(pair)=self.free.pop(){return Some(pair);}
        let v=gl.version();
        let timer=!v.is_embedded&&(v.major>3||(v.major==3&&v.minor>=3)||gl.supported_extensions().contains("GL_ARB_timer_query"));
        if !timer||self.allocated>=RING{return None;}
        let a=gl.create_query().ok()?;
        let b=match gl.create_query(){Ok(b)=>b,Err(_)=>{gl.delete_query(a);return None;}};
        self.allocated+=1;Some((a,b))
    }
    pub(super) unsafe fn begin(&mut self,gl:&glow::Context,eligible:bool,leg:usize)->Option<Ticket>{
        self.drain(gl);
        if !eligible{self.not_ready+=1;self.last=None;self.frame_alias=None;return None;}
        let leg=leg.min(3);
        let at=Instant::now();
        if let Some((previous,from))=self.last{
            // Start-to-start interval belongs to the preceding callback. Cross-room
            // intervals and gaps are counted explicitly; do not hide bad tails.
            let ms=at.duration_since(previous).as_secs_f32()*1000.;
            let from=&mut self.regions[from];
            from.interval.put(ms);
            if ms>=1000.{from.gaps_ge_1000ms+=1;}
            if self.last.is_some_and(|(_,old)|old!=leg){from.transition_intervals+=1;}
        }
        self.last=Some((at,leg));
        self.total+=1;
        self.frame_alias=Some((leg,[0;3],[0;3],[0;2]));
        let pair=if self.total%SAMPLE_STRIDE==0{
            let q=self.acquire(gl);
            if let Some((a,_))=q{gl.query_counter(a,glow::TIMESTAMP);self.regions[leg].issued+=1;}
            else{self.regions[leg].gpu_skipped+=1;}
            q
        }else{None};
        Some(Ticket{at,leg,pair})
    }
    pub(super) fn alias(&mut self,draws:[u64;3],indices:[u64;3]){
        if let Some((_,d,i,_))=&mut self.frame_alias{
            for k in 0..3{d[k]=d[k].saturating_add(draws[k]);i[k]=i[k].saturating_add(indices[k]);}
        }
    }
    pub(super) fn alias_kind3(&mut self,draws:u64,indices:u64){
        if let Some((_,_,_,k))=&mut self.frame_alias{k[0]=k[0].saturating_add(draws);k[1]=k[1].saturating_add(indices);}
    }
    pub(super) unsafe fn end(&mut self,gl:&glow::Context,ticket:Ticket){
        if let Some((a,b))=ticket.pair{gl.query_counter(b,glow::TIMESTAMP);self.pending.push_back(Pending{pair:(a,b),leg:ticket.leg});}
        let r=&mut self.regions[ticket.leg];r.frames+=1;
        r.cpu.put(ticket.at.elapsed().as_secs_f32()*1000.);
        if let Some((leg,draws,indices,kind3))=self.frame_alias.take(){if leg==ticket.leg{
            if indices.iter().any(|x|*x>0){r.alias_frames+=1;}
            for k in 0..3{r.alias_draws[k]+=draws[k];r.alias_indices[k]+=indices[k];}
            if kind3[1]>0{r.kind3_frames+=1;}
            r.kind3_draws=r.kind3_draws.saturating_add(kind3[0]);r.kind3_indices=r.kind3_indices.saturating_add(kind3[1]);
        }}
        if self.total%REPORT_EVERY==0{self.report("periodic");}
    }
    fn report(&self,kind:&str){
        for (leg,r) in self.regions.iter().enumerate().filter(|(_,r)|r.frames>0){
            let (cn,c90,c99,cmax,_,_)=r.cpu.summary();
            let (gn,g90,g99,gmax,_,_)=r.gpu.summary();
            let (in_,i90,i99,imax,rate,low)=r.interval.summary();
            eprintln!("RADICAL509 MANUAL_CALLBACK kind={kind} region={} frames_total={} cpu_window={} cpu_render_p90_ms={c90:?} cpu_render_p99_ms={c99:?} cpu_render_max_ms={cmax:?} gpu_window={} gpu_render_p90_ms={g90:?} gpu_render_p99_ms={g99:?} gpu_render_max_ms={gmax:?} gpu_issued={} gpu_resolved={} gpu_skipped={} interval_window={} callback_interval_p90_ms={i90:?} callback_interval_p99_ms={i99:?} callback_interval_max_ms={imax:?} callback_rate={rate:?} callback_1pct_low={low:?} transition_intervals={} gaps_ge_1000ms={} legacy_alias_frames={} legacy_alias_draws_gsl={:?} legacy_alias_indices_gsl={:?} kind3_alias_frames={} kind3_alias_draws={} kind3_alias_indices={} not_ready_total={} pending_total={} sample_stride={} window={} display_fps=false manual=true",NAMES[leg],r.frames,cn,gn,r.issued,r.gpu_resolved,r.gpu_skipped,in_,r.transition_intervals,r.gaps_ge_1000ms,r.alias_frames,r.alias_draws,r.alias_indices,r.kind3_frames,r.kind3_draws,r.kind3_indices,self.not_ready,self.pending.len(),SAMPLE_STRIDE,WINDOW);
        }
    }
    pub(super) unsafe fn destroy(mut self,gl:&glow::Context){
        if self.total>0{self.drain(gl);self.report("destroy");}
        for (a,b) in self.free.drain(..){gl.delete_query(a);gl.delete_query(b);}
        for job in self.pending.drain(..){let (a,b)=job.pair;gl.delete_query(a);gl.delete_query(b);}
    }
}