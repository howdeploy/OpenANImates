//! Developer-only per-draw timestamp probe. Never use these instrumented
//! timings as normal frame throughput. No blocking query reads or GL finish.
use super::{glow,HasContext};
use std::collections::BTreeMap;
type Key=(i32,i32,i32,i32,i32);
const TARGETS367:[u32;3]=[0x82F4,0x82F0,0x8914]; // FS, VS, samples-passed
const BATH367:[(i32,i32);6]=[(7767783,7944387),(27384,277719),(385428,397836),(8195805,8214975),(8155611,8172963),(401838,416262)];
const RUG367:[(i32,i32);5]=[(2750745,3077280),(2123823,2252343),(4521837,4607733),(3848955,4113795),(6241893,6527013)];
#[derive(Clone,Copy,Default)]
enum Stats367{#[default] Off,Bath,Rug,Rejected}
impl Stats367 {
    fn ranges(self)->&'static [(i32,i32)]{match self{Self::Bath=>&BATH367,Self::Rug=>&RUG367,_=>&[]}}
    fn select(gl:&glow::Context)->Self {
        let Ok(mode)=std::env::var("OPENANI_QA_DRAW_STATS367") else{return Self::Off;};
        let v=gl.version();
        // Never overlap the phase277 opaque query target; inspect on actual context,
        // not globally cached. No room output, no stats; timestamp-only remains stock.
        if !cfg!(all(feature="room-dev",target_os="windows"))
            || !super::super::super::small346()
            || std::env::var("OPENANI_QA_NO_ACTIVATE154").as_deref()!=Ok("1")
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || std::env::var("OPENANI_QA_OPAQUE_FRAGS277").as_deref()==Ok("1")
            || v.is_embedded
            || !(v.major>4 || v.major==4 && v.minor>=6 || gl.supported_extensions().contains("GL_ARB_pipeline_statistics_query"))
            || !(v.major>3 || v.major==3 && v.minor>=3)
        { eprintln!("DRAW_STATS367 rejected: unsupported context or conflicting QA flags");return Self::Rejected; }
        let choice=match mode.as_str(){"bath"=>Self::Bath,"rug"=>Self::Rug,_=>Self::Rejected};
        if choice.ranges().is_empty(){eprintln!("DRAW_STATS367 rejected: unsupported view");}
        else{eprintln!("DRAW_STATS367 supported view={mode} expected_ranges={}",choice.ranges().len());}
        choice
    }
}
struct Stamp{key:Key,a:glow::Query,b:glow::Query,stats:Option<[glow::Query;3]>}
#[derive(Default)]
pub(super) struct Probe{
    frame:u32,completed:usize,overflow:bool,done:bool,
    pending:Vec<Stamp>,current:Vec<Stamp>,
    rows:BTreeMap<Key,Vec<f64>>,
    stats_mode:Option<Stats367>,stats_rows:BTreeMap<Key,Vec<[u64;3]>>,
}
pub(super) fn enabled(gl:&glow::Context)->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(||{
        let v=gl.version();
        std::env::var_os("OPENANI_QA_DRAW306").is_some() &&
        std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && !v.is_embedded &&
        (v.major>3 || v.major==3 && v.minor>=3 || gl.supported_extensions().contains("GL_ARB_timer_query"))
    })
}
impl Probe{
    pub(super) unsafe fn begin(&mut self,gl:&glow::Context)->bool{
        if self.done{return false;}
        let mode=*self.stats_mode.get_or_insert_with(||Stats367::select(gl));
        if matches!(mode,Stats367::Rejected){self.done=true;return false;}
        self.poll(gl);
        if self.done{return false;}
        self.frame=self.frame.wrapping_add(1);
        self.frame>=60 && self.frame%20==0 && self.pending.is_empty()
    }
    pub(super) unsafe fn draw(&mut self,gl:&glow::Context,lo:i32,hi:i32,material:(i32,i32),count:i32){
        let q=if self.current.len()<256 && !self.overflow{
            match gl.create_query(){
                Ok(a)=>match gl.create_query(){
                    Ok(b)=>Some((a,b)),
                    Err(_)=>{gl.delete_query(a);self.overflow=true;None}
                },
                Err(_)=>{self.overflow=true;None}
            }
        }else{self.overflow=true;None};
        let stats=if q.is_some() && self.stats_mode.unwrap_or_default().ranges().contains(&(lo,hi)){
            let mut made=Vec::with_capacity(3);
            for _ in TARGETS367{
                match gl.create_query(){Ok(id)=>made.push(id),Err(_)=>break}
            }
            if made.len()==3{Some([made[0],made[1],made[2]])}
            else{for id in made{gl.delete_query(id);}self.overflow=true;None}
        }else{None};
        if let Some((a,_))=q{gl.query_counter(a,glow::TIMESTAMP);}
        if let Some(ids)=stats{
            for (target,id) in TARGETS367.into_iter().zip(ids){gl.begin_query(target,id);}
        }
        if count==1{gl.draw_elements(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4);}
        else{gl.draw_elements_instanced(glow::TRIANGLES,hi-lo,glow::UNSIGNED_INT,lo*4,count);}
        if stats.is_some(){for target in TARGETS367.into_iter().rev(){gl.end_query(target);}}
        if let Some((a,b))=q{
            gl.query_counter(b,glow::TIMESTAMP);
            self.current.push(Stamp{key:(lo,hi,material.0,material.1,count),a,b,stats});
        }
    }
    pub(super) unsafe fn end(&mut self,gl:&glow::Context){
        if self.overflow{
            for r in self.current.drain(..){gl.delete_query(r.a);gl.delete_query(r.b);if let Some(ids)=r.stats{for id in ids{gl.delete_query(id);}}}
            self.done=true;eprintln!("DRAW306 rejected: query allocation or draw cap");
        }else{self.pending=std::mem::take(&mut self.current);}
    }
    unsafe fn poll(&mut self,gl:&glow::Context){
        let Some(last)=self.pending.last()else{return;};
        if gl.get_query_parameter_u32(last.b,glow::QUERY_RESULT_AVAILABLE)==0{return;}
        if self.pending.iter().filter_map(|r|r.stats).flatten().any(|id|gl.get_query_parameter_u32(id,glow::QUERY_RESULT_AVAILABLE)==0){return;}
        let v=gl.version();
        let qbo=v.major>4 || v.major==4 && v.minor>=4 || gl.supported_extensions().contains("GL_ARB_query_buffer_object");
        let previous=if qbo{gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
        if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
        let mut total=0f64;let mut valid=true;
        let mut frame=BTreeMap::<Key,f64>::new();
        let mut stats_frame=BTreeMap::<Key,[u64;3]>::new();
        for r in self.pending.drain(..){
            let(mut a,mut b)=(0u64,0u64);
            gl.get_query_parameter_u64_with_offset(r.a,glow::QUERY_RESULT,&mut a as *mut u64 as usize);
            gl.get_query_parameter_u64_with_offset(r.b,glow::QUERY_RESULT,&mut b as *mut u64 as usize);
            gl.delete_query(r.a);gl.delete_query(r.b);
            if let Some(ids)=r.stats{
                let mut values=[0_u64;3];
                for (slot,id) in values.iter_mut().zip(ids){
                    gl.get_query_parameter_u64_with_offset(id,glow::QUERY_RESULT,slot as *mut u64 as usize);
                    gl.delete_query(id);
                }
                let sum=stats_frame.entry(r.key).or_default();
                for (x,v) in sum.iter_mut().zip(values){*x=x.saturating_add(v);}
            }
            if a==0 || b<a{valid=false;continue;}
            let ms=(b-a) as f64*1e-6;total+=ms;
            *frame.entry(r.key).or_default()+=ms;
        }
        if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,previous);}
        if !valid || frame.is_empty(){self.done=true;eprintln!("DRAW306 rejected: invalid timestamp");return;}
        self.completed+=1;
        for (key,values) in stats_frame{self.stats_rows.entry(key).or_default().push(values);}
        eprintln!("DRAW306 sample={} ranges={} sum_ms={:.4}",self.completed,frame.len(),total);
        for (k,ms) in frame{self.rows.entry(k).or_default().push(ms);}
        if self.completed>=8{
            let mut rows:Vec<_>=self.rows.iter_mut().map(|(k,v)|{
                v.sort_by(f64::total_cmp);
                (*k,v.len(),v[v.len()/2],v.iter().sum::<f64>()/self.completed as f64)
            }).collect();
            rows.sort_by(|a,b|b.3.total_cmp(&a.3));
            eprintln!("DRAW306 complete samples={} distinct_ranges={} (diagnostic, not throughput)",self.completed,rows.len());
            for ((lo,hi,p,k,count),n,med,mean) in rows{
                eprintln!("DRAW306 range={lo}..{hi} part={p} kind={k} instances={count} n={n} median_ms={med:.5} mean_per_frame_ms={mean:.5}");
            }
            if !self.stats_mode.unwrap_or_default().ranges().is_empty(){
                eprintln!("DRAW_STATS367 complete frames={} witnessed_ranges={} (diagnostic, not throughput)",self.completed,self.stats_rows.len());
                for (&(lo,hi,p,k,count),values) in &self.stats_rows{
                    let mut fs:Vec<_>=values.iter().map(|v|v[0]).collect();
                    let mut vs:Vec<_>=values.iter().map(|v|v[1]).collect();
                    let mut samples:Vec<_>=values.iter().map(|v|v[2]).collect();
                    fs.sort_unstable();vs.sort_unstable();samples.sort_unstable();let n=values.len();
                    eprintln!("DRAW_STATS367 range={lo}..{hi} part={p} kind={k} instances={count} n={n} fs_median={} vs_median={} samples_median={}",fs[n/2],vs[n/2],samples[n/2]);
                }
                for &(lo,hi) in self.stats_mode.unwrap_or_default().ranges(){
                    if !self.stats_rows.keys().any(|key|key.0==lo && key.1==hi){
                        eprintln!("DRAW_STATS367 missing range={lo}..{hi} (not measured)");
                    }
                }
            }
            self.done=true;
        }
    }
    pub(super) unsafe fn destroy(mut self,gl:&glow::Context){
        for r in self.current.drain(..).chain(self.pending.drain(..)){gl.delete_query(r.a);gl.delete_query(r.b);if let Some(ids)=r.stats{for id in ids{gl.delete_query(id);}}}
    }
}
