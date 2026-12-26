// Passive bounded QPC diagnostic; copy this same draft into the game and vendored native dirs.
// No GL/input/window mutations. Raw QPC shares PresentMon's CPU-start counter domain.
use std::{fs::OpenOptions,io::{BufWriter,Write},sync::{OnceLock,mpsc::{sync_channel,SyncSender,TrySendError,RecvTimeoutError},atomic::{AtomicU64,Ordering}},time::Duration};
#[link(name="kernel32")]
extern "system" { fn QueryPerformanceCounter(value:*mut i64)->i32; fn QueryPerformanceFrequency(value:*mut i64)->i32; }
// Win32 QPC APIs only write one i64 through the valid caller-owned pointer.
#[allow(unsafe_code)]
fn qpc()->Option<i64>{let mut x=0; (unsafe{QueryPerformanceCounter(&mut x)}!=0).then_some(x)}
#[allow(unsafe_code)]
fn frequency()->Option<i64>{let mut freq=0; (unsafe{QueryPerformanceFrequency(&mut freq)}!=0 && freq>0).then_some(freq)}
struct Sample{ qpc:i64,seq:u64,event:&'static str,v:[u64;8] }
struct Trace{tx:SyncSender<Sample>,seq:AtomicU64,dropped:AtomicU64,limit_qpc:i64}
static TRACE:OnceLock<Option<Trace>>=OnceLock::new();
static BATH577_TRACE:OnceLock<Option<Trace>>=OnceLock::new();
const BATH577_FILE:&str="bathtrace577-game.tsv";
pub(super) fn bath577_start()->bool{
    BATH577_TRACE.get_or_init(||init(BATH577_FILE)).as_ref().is_some_and(|t|qpc().is_some_and(|q|q<=t.limit_qpc)&&t.seq.load(Ordering::Relaxed)<400_000)
}
pub(super) fn bath577_running()->bool{
    BATH577_TRACE.get().and_then(|t|t.as_ref()).is_some_and(|t|qpc().is_some_and(|q|q<=t.limit_qpc)&&t.seq.load(Ordering::Relaxed)<400_000)
}
fn init(file:&'static str)->Option<Trace>{
    if !std::env::args_os().any(|a|a=="--game-room"){return None;}
    let exe=std::env::current_exe().ok()?;let parent=exe.parent()?;
    if parent.file_name()?.to_str()? != "Preview356"{return None;}
    let intent=std::fs::read_to_string(parent.join("launch-intent.json")).ok()?;
    let pin:String=intent.chars().filter(|c|!c.is_ascii_whitespace()).collect();
    if !pin.contains("\"doortrace565\":true")||!pin.contains("\"mode\":\"manual\""){return None;}
    if file==BATH577_FILE{
        let json:serde_json::Value=serde_json::from_str(&intent).ok()?;
        if json["bath577_telemetry"].as_bool()!=Some(true)||json["bath574_experimental"].as_bool()!=Some(true)||json["mode"].as_str()!=Some("manual")||json["no_miyabi"].as_bool()!=Some(true){return None;}
    }
    let freq=frequency()?;let limit_qpc=qpc()?.saturating_add(freq.saturating_mul(180));
    let mut out=BufWriter::with_capacity(64*1024,OpenOptions::new().write(true).create_new(true).open(parent.join(file)).ok()?);
    let(tx,rx)=sync_channel::<Sample>(8192);
    std::thread::Builder::new().name("doortrace565-writer".into()).spawn(move||{
        let schema=if file==BATH577_FILE{"bathtrace577_v1"}else{"doortrace565_v2"};
        if writeln!(out,"# qpc_frequency={freq} pid={} schema={schema} limit_seconds=180 max_rows=400000",std::process::id()).is_err(){return;}
        let _=writeln!(out,"seq\tqpc\tevent\ta\tb\tc\td\te\tf\tg\th");
        let mut n=0;let mut last_flush=std::time::Instant::now();
        loop { match rx.recv_timeout(Duration::from_millis(100)){
            Ok(s)=>{let [a,b,c,d,e,f,g,h]=s.v;if writeln!(out,"{}\t{}\t{}\t{a}\t{b}\t{c}\t{d}\t{e}\t{f}\t{g}\t{h}",s.seq,s.qpc,s.event).is_err(){break;}n+=1;if n==256||last_flush.elapsed()>=Duration::from_millis(100)||matches!(s.event,"settle"|"target"){if out.flush().is_err(){break;}n=0;last_flush=std::time::Instant::now();}},
            Err(RecvTimeoutError::Timeout)=>{if out.flush().is_err(){break;}n=0;last_flush=std::time::Instant::now();},
            Err(RecvTimeoutError::Disconnected)=>{let _=out.flush();break;}
        }}
    }).ok()?;
    Some(Trace{tx,seq:AtomicU64::new(0),dropped:AtomicU64::new(0),limit_qpc})
}
pub(super) fn event(file:&'static str,event:&'static str,v:[u64;8]){
    let trace=if file==BATH577_FILE{BATH577_TRACE.get()}else{Some(TRACE.get_or_init(||init(file)))};
    let Some(Some(t))=trace else{return;};let Some(qpc)=qpc()else{return;};
    if qpc>t.limit_qpc||t.seq.load(Ordering::Relaxed)>=400_000{return;} let seq=t.seq.fetch_add(1,Ordering::Relaxed)+1;
    if let Err(TrySendError::Full(_))=t.tx.try_send(Sample{qpc,seq,event,v}){t.dropped.fetch_add(1,Ordering::Relaxed);}
}
pub(super) fn tri(v:Option<bool>)->u64{v.map_or(2,|b|b as u64)}
pub(super) fn opt(v:Option<usize>)->u64{v.map_or(u64::MAX,|n|n as u64)}
thread_local!{static PREV:std::cell::Cell<Option<([u32;2],[bool;2],[bool;2])>>=const{std::cell::Cell::new(None)};}
pub(super) fn pose(slide:[f32;2],open:[bool;2],motion:Option<usize>,drag:Option<usize>,pass:u64){
    let bits=slide.map(f32::to_bits);
    PREV.with(|prev| {
        let last=prev.get();let oldbits=last.map_or(bits,|x|x.0);let oldopen=last.map_or(open,|x|x.1);let old_moving=last.map_or([false;2],|x|x.2);
        let mut moving=[false;2];
        for i in 0..2 {
            let changed=oldbits[i]!=bits[i];let settled=if open[i]{slide[i]>=1.0}else{slide[i]<=0.0};
            moving[i]=!settled||drag==Some(i);
            let tag=if last.is_none(){Some("initial")}else if changed&&!old_moving[i]{Some("first_motion")}else if !moving[i]&&old_moving[i]{Some("settle")}else if changed||oldopen[i]!=open[i]{Some("pose")}else{None};
            if let Some(tag)=tag{event("doortrace565-game.tsv",tag,[i as u64,open[i] as u64,bits[i] as u64,pass,opt(motion),opt(drag),oldbits[i] as u64,oldopen[i] as u64]);}
        }
        prev.set(Some((bits,open,moving)));
    });
}

// RAII progress markers: begin remains in independent writer on hard hang.
pub(super) struct Scope{file:&'static str,end:&'static str,v:[u64;8]}
impl Drop for Scope{fn drop(&mut self){event(self.file,self.end,self.v);}}
pub(super) fn scope(file:&'static str,begin:&'static str,end:&'static str,v:[u64;8])->Scope{event(file,begin,v);Scope{file,end,v}}
pub(super) fn shader_scope(job:Option<(i32,i32)>,op:&str)->Option<Scope>{
 let code=match op{"link_submit"=>1,"link_final_status"=>2,"cache_load"=>3,"cache_save"=>4,"shader_final_status"=>5,_=>return None};
 let (part,kind)=job.unwrap_or((-999,-999));Some(scope("doortrace565-game.tsv","shader_begin","shader_end",[part as u32 as u64,kind as u32 as u64,code,0,0,0,0,0]))
}
pub(super) fn outcome(why:&str)->u64{match why{"paid"=>0,"unprofitable_route"=>1,"native_preflight"=>2,"post_plan_state"=>3,"seed_copy"=>4,"candidate_fault_actual_restore"=>5,"plan_fault"=>6,"not_prepared"=>7,"broad_empty"=>8,"broad_low_work"=>9,"broad_ownership_reject"=>10,_=>255}}
