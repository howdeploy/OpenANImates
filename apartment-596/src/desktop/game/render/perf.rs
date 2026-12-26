use eframe::glow::{self,HasContext};
use std::{collections::VecDeque,time::Instant,cell::Cell};
thread_local! { static GEOMETRY:Cell<Option<[u32;6]>>=const{Cell::new(None)}; }
pub(super) fn geometry(phase:usize,draws:u32,indices:u32) {
    GEOMETRY.with(|cell| {if let Some(mut v)=cell.get(){
        v[phase*2]+=draws;v[phase*2+1]+=indices/3;cell.set(Some(v));
    }});
}

#[derive(Clone,Copy,Debug)]
pub(in crate::ui) struct Report {
    pub frames:usize,
    pub cpu_p90:f32,
    pub gpu_p90:Option<f32>,
    pub gpu_median:Option<f32>,
    pub interval_p90:f32,
    pub interval_median:f32,
    pub interval_p99:f32,
    pub average_fps:f32,
    pub opaque_triangles_median:f32,
    pub shadow_triangles_p90:f32,
    pub depth_triangles_median:f32,
    pub opaque_draws_median:f32,
}
#[derive(Clone,Copy)]
pub(in crate::ui) enum Status { Idle, Running, Done(Report) }

pub(super) struct Ticket {
    at:Instant,
    query:Option<(glow::Query,Option<glow::Query>)>,
}
#[derive(Default)]
pub(super) struct Probe {
    fixed486:Option<(usize,u8,usize)>,fixed486_drain:Option<Instant>,
    start:Option<Instant>,
    last:Option<Instant>,
    pending:VecDeque<(glow::Query,Option<glow::Query>)>,
    cpu:Vec<f32>,
    poll418:Vec<f32>,
    gpu:Vec<f32>,
    intervals:Vec<f32>,
    geometry:Vec<[u32;6]>,
    report:Option<Report>,
    qa_started:bool,
    live_since:Option<Instant>,
    live_last_new:Option<Instant>,
    live_last:Option<std::sync::Arc<Vec<u8>>>,
    live_updates:u32,
    live_mark:bool,
    live_reject:bool,
}
impl Probe {
    pub(super) unsafe fn reset_bad_size276(&mut self,gl:&glow::Context){
        if self.start.take().is_some(){
            self.qa_started=false;self.last=None;self.fixed486=None;self.fixed486_drain=None;
            self.cpu.clear();self.poll418.clear();self.gpu.clear();self.intervals.clear();self.geometry.clear();
            for (q,end) in self.pending.drain(..){gl.delete_query(q);if let Some(end)=end{gl.delete_query(end);}}
            eprintln!("REGRESS276 discarded timing: physical viewport changed");
        }
    }
    pub(super) fn start(&mut self) {
        if self.start.is_some() {return;}
        self.start=Some(Instant::now());self.fixed486=None;self.fixed486_drain=None;
        self.report=None;self.last=None;
        self.cpu.clear();self.poll418.clear();self.gpu.clear();self.intervals.clear();self.geometry.clear();
    }
    pub(super) fn start486(&mut self,leg:usize,mode:u8,samples:usize)->bool{
        if self.start.is_some()||!self.pending.is_empty()||leg>=3||!matches!(mode,1|2)||samples!=320{return false;}
        self.start();self.fixed486=Some((leg,mode,samples));true
    }
    pub(super) fn status(&self)->Status {
        if self.start.is_some(){Status::Running}
        else if let Some(r)=self.report{Status::Done(r)} else{Status::Idle}
    }
    pub(super) fn active_phone_gate(&mut self,live:Option<&std::sync::Arc<Vec<u8>>>)->bool {
        let now=Instant::now();
        let mut stream=false;
        if let Some(image)=live {
            if self.live_last.as_ref().is_none_or(|last|!std::sync::Arc::ptr_eq(last,image)){
                self.live_last=Some(image.clone());
                self.live_last_new=Some(now);
                self.live_updates+=1;
            }
            stream=self.live_last_new.is_some_and(|time|now.duration_since(time).as_millis()<650);
        }
        if !stream{
            self.live_since=None;
            self.live_updates=0;
            self.live_last=None;
            self.live_last_new=None;
            if self.start.is_some() && self.live_mark && !self.live_reject {
                eprintln!("PHONE_LIVE_GPU_REJECT live decoder or display interrupted during measurements");
                self.live_reject=true;
            }
            return false;
        }
        if self.live_reject {return false;}
        let sustained=now.duration_since(*self.live_since.get_or_insert(now)).as_secs_f32()>=3. && self.live_updates>=12;
        if sustained && !self.live_mark {
            eprintln!("PHONE_LIVE_GPU_READY fresh decoded updates={} continuous>=3s",self.live_updates);
            self.live_mark=true;
        }
        sustained
    }
    fn percentile(values:&[f32],p:f32)->Option<f32> {
        let mut sorted=values.to_vec(); sorted.sort_by(f32::total_cmp);
        if sorted.is_empty(){None}else{Some(sorted[((sorted.len()-1) as f32*p).round() as usize])}
    }
    pub(super) unsafe fn begin(&mut self,gl:&glow::Context,ready:bool,portrait:bool)->Option<Ticket> {
        if self.live_reject{
            self.start=None;
            self.report=None;
            for (q,end) in self.pending.drain(..){gl.delete_query(q);if let Some(end)=end{gl.delete_query(end);}}
            return None;
        }
        if portrait{return None;}
        #[cfg(feature="room-dev")]
        let qa=std::env::var_os("OPENANI_QA_PERF").is_some();
        #[cfg(not(feature="room-dev"))]
        let qa=false;
        static ACCEPT147:std::sync::OnceLock<Instant>=std::sync::OnceLock::new(); let screening341=qa && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some() && matches!(std::env::var("OPENANI_QA_CAPTURE_SECONDS280").as_deref(),Ok("18")|Ok("24")); let warm=ACCEPT147.get_or_init(Instant::now).elapsed().as_secs()>=if screening341{5}else{11}; if qa && ready && warm && !self.qa_started { self.qa_started=true;self.start(); }
        if self.start.is_none() && self.pending.is_empty(){return None;}
        #[cfg(feature="room-dev")]
        let dynamic418=super::super::dynamic418::enabled();
        #[cfg(not(feature="room-dev"))]
        let dynamic418=false;
        let poll418_at=(dynamic418||self.fixed486.is_some()).then(Instant::now);
        // Poll only completed queries. Do not stall the graphics pipeline.
        while let Some(&(q,end))=self.pending.front(){
            if gl.get_query_parameter_u32(end.unwrap_or(q),glow::QUERY_RESULT_AVAILABLE)==0{break;}
            if let Some(end)=end{
                let v=gl.version();let qbo=v.major>4 || (v.major==4 && v.minor>=4) || gl.supported_extensions().contains("GL_ARB_query_buffer_object");
                let previous=if qbo{gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
                if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
                let mut a=0u64;let mut b=0u64;
                gl.get_query_parameter_u64_with_offset(q,glow::QUERY_RESULT,&mut a as *mut u64 as usize);
                gl.get_query_parameter_u64_with_offset(end,glow::QUERY_RESULT,&mut b as *mut u64 as usize);
                if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,previous);}
                if a!=0 && b>=a{self.gpu.push((b-a) as f32/1_000_000.);}
                gl.delete_query(end);
            }else{self.gpu.push(gl.get_query_parameter_u32(q,glow::QUERY_RESULT) as f32/1_000_000.);}
            gl.delete_query(q);self.pending.pop_front();
        }
        if let Some(t)=poll418_at{if self.start.is_some(){self.poll418.push(t.elapsed().as_secs_f32()*1000.);}} let start=self.start?;
        let measure276 = if dynamic418{16.}else if qa && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080"){12.}else{5.};
        let fixed=self.fixed486;
        if fixed.map_or_else(||start.elapsed().as_secs_f32()>=measure276,|(_,_,n)|self.cpu.len()>=n) {
            if !self.pending.is_empty() && fixed.map_or_else(||start.elapsed().as_secs_f32()<measure276+1.,|_|self.fixed486_drain.get_or_insert_with(Instant::now).elapsed().as_secs_f32()<1.) { return None; }
            while let Some((q,end))=self.pending.pop_front(){gl.delete_query(q);if let Some(end)=end{gl.delete_query(end);}}
            let frame_seconds=self.intervals.iter().map(|&ms| f64::from(ms)/1_000.).sum::<f64>();
            let average_fps=if frame_seconds>0. {(self.intervals.len() as f64/frame_seconds) as f32} else {0.};
            let report=Report{frames:self.cpu.len(),cpu_p90:Self::percentile(&self.cpu,0.9).unwrap_or(0.),
                gpu_p90:Self::percentile(&self.gpu,0.9),gpu_median:Self::percentile(&self.gpu,0.5),
                interval_p90:Self::percentile(&self.intervals,0.9).unwrap_or(0.),
                interval_median:Self::percentile(&self.intervals,0.5).unwrap_or(0.),
                interval_p99:Self::percentile(&self.intervals,0.99).unwrap_or(0.),average_fps,
                opaque_triangles_median:Self::percentile(&self.geometry.iter().map(|v|v[1] as f32).collect::<Vec<_>>(),0.5).unwrap_or(0.),
                shadow_triangles_p90:Self::percentile(&self.geometry.iter().map(|v|v[3] as f32).collect::<Vec<_>>(),0.9).unwrap_or(0.),
                depth_triangles_median:Self::percentile(&self.geometry.iter().map(|v|v[5] as f32).collect::<Vec<_>>(),0.5).unwrap_or(0.),
                opaque_draws_median:Self::percentile(&self.geometry.iter().map(|v|v[0] as f32).collect::<Vec<_>>(),0.5).unwrap_or(0.)};
            if super::overview390_cutaway(){eprintln!("OVERVIEW390 timing frames={} gpu_samples={} gpu_p90={:?} gpu_p99={:?} interval_p90={} interval_p99={} opaque_triangles_median={} shadow_triangles_p90={} depth_triangles_median={} opaque_draws_median={}",report.frames,self.gpu.len(),report.gpu_p90,Self::percentile(&self.gpu,0.99),report.interval_p90,report.interval_p99,report.opaque_triangles_median,report.shadow_triangles_p90,report.depth_triangles_median,report.opaque_draws_median);}
            #[cfg(feature="room-dev")]
            if dynamic418{
                let mut slow=self.intervals.clone();slow.sort_by(|a,b|b.total_cmp(a));let n=((slow.len()+99)/100).max(1).min(slow.len());let avg_slow=if n>0{slow[..n].iter().sum::<f32>()/n as f32}else{0.};
                eprintln!("DYNAMIC418 timing leg={} frames={} gpu_samples={} intervals={} fps_avg={} fps_1pct_low={} cpu_p90={} cpu_p99={:?} gpu_p90={:?} gpu_p99={:?} interval_p90={} interval_p99={} interval_max={:?} query_poll_p90={:?} query_poll_p99={:?} opaque_tri_med={} opaque_draw_med={}",super::super::dynamic418::leg(),report.frames,self.gpu.len(),self.intervals.len(),report.average_fps,if avg_slow>0.{1000./avg_slow}else{0.},report.cpu_p90,Self::percentile(&self.cpu,0.99),report.gpu_p90,Self::percentile(&self.gpu,0.99),report.interval_p90,report.interval_p99,Self::percentile(&self.intervals,1.),Self::percentile(&self.poll418,0.9),Self::percentile(&self.poll418,0.99),report.opaque_triangles_median,report.opaque_draws_median);
            }
            if let Some((leg,mode,_))=fixed{
                let mut slow=self.intervals.clone();slow.sort_by(|a,b|b.total_cmp(a));
                let n=((slow.len()+99)/100).max(1).min(slow.len());
                let avg_slow=if n>0{slow[..n].iter().sum::<f32>()/n as f32}else{0.};
                eprintln!("MAIN486 TIMING leg={leg} mode={mode} frames={} gpu_samples={} intervals={} fps_avg={} fps_1pct_low={} cpu_p50={:?} cpu_p90={} cpu_p99={:?} gpu_p50={:?} gpu_p90={:?} gpu_p99={:?} interval_p50={} interval_p90={} interval_p99={} query_poll_p90={:?} opaque_tri_med={} opaque_draw_med={}",
                    report.frames,self.gpu.len(),self.intervals.len(),report.average_fps,if avg_slow>0.{1000./avg_slow}else{0.},
                    Self::percentile(&self.cpu,0.5),report.cpu_p90,Self::percentile(&self.cpu,0.99),report.gpu_median,report.gpu_p90,Self::percentile(&self.gpu,0.99),report.interval_median,report.interval_p90,report.interval_p99,Self::percentile(&self.poll418,0.9),report.opaque_triangles_median,report.opaque_draws_median);
            }
            self.report=Some(report);self.start=None;self.fixed486=None;self.fixed486_drain=None;
            if qa{
                eprintln!("QA performance: {report:?}"); eprintln!("ACCEPT147 samples={} p95_ms={:?}",self.intervals.len(),Self::percentile(&self.intervals,0.95));
                if let Ok(label)=std::env::var("OPENANI_QA_PERF_LABEL") {
                    eprintln!("QA performance label: {label:?}");
                }
            }
            return None;
        }
        if !ready || (fixed.is_none()&&start.elapsed().as_secs_f32()<0.8){return None;}
        let at=Instant::now();
        if let Some(last)=self.last {self.intervals.push(at.duration_since(last).as_secs_f32()*1000.);}
        self.last=Some(at);
        let v=gl.version();
        let has_timer=!v.is_embedded && (v.major>3 || (v.major==3 && v.minor>=3) ||
            gl.supported_extensions().iter().any(|e|e.contains("timer_query")));
        let query=if has_timer && self.pending.len()<8{
            gl.create_query().ok().and_then(|q|{
                if super::phase277::dynamic440(){match gl.create_query(){Ok(end)=>Some((q,Some(end))),Err(_)=>{gl.delete_query(q);None}}}
                else{Some((q,None))}
            })
        }else{None};
        if let Some((q,end))=query{if end.is_some(){gl.query_counter(q,glow::TIMESTAMP);}else{gl.begin_query(glow::TIME_ELAPSED,q);}}
        GEOMETRY.with(|cell|cell.set(Some([0;6]))); Some(Ticket{at,query})
    }
    pub(super) unsafe fn end(&mut self,gl:&glow::Context,ticket:Ticket) {
        if let Some((q,end))=ticket.query{if let Some(end)=end{gl.query_counter(end,glow::TIMESTAMP);}else{gl.end_query(glow::TIME_ELAPSED);}self.pending.push_back((q,end));}
        self.cpu.push(ticket.at.elapsed().as_secs_f32()*1000.); if let Some(v)=GEOMETRY.with(|cell|cell.replace(None)){self.geometry.push(v);}
    }
    pub(super) unsafe fn destroy(self,gl:&glow::Context){
        for (q,end) in self.pending{gl.delete_query(q);if let Some(end)=end{gl.delete_query(end);}}
    }
}