//! Optional libmpv 2.x backend. All control/event calls live on one worker.
//! The software render API runs on a separate thread and never owns a window.
use super::{Command,Shared,tr};
use super::super::screens::{WIDTH,HEIGHT};
use libloading::Library;
use std::ffi::{CStr,CString,c_char,c_int,c_void};
use std::ptr::null_mut;
use std::sync::{Arc,mpsc::{self,Receiver,TryRecvError}};
use std::thread;
use std::time::{Duration,Instant};

type Handle=*mut c_void;
type Callback=unsafe extern "C" fn(Handle);

#[repr(C)]
struct Param { kind:c_int, data:Handle }
#[repr(C)]
struct Event { id:c_int, error:c_int, cookie:u64, data:Handle }
#[repr(C)]
struct EndFile { reason:c_int, error:c_int }

struct Api {
    create:unsafe extern "C" fn()->Handle,
    option:unsafe extern "C" fn(Handle,*const c_char,*const c_char)->c_int,
    init:unsafe extern "C" fn(Handle)->c_int,
    terminate:unsafe extern "C" fn(Handle),
    command:unsafe extern "C" fn(Handle,*const *const c_char)->c_int,
    get:unsafe extern "C" fn(Handle,*const c_char,c_int,Handle)->c_int,
    wait:unsafe extern "C" fn(Handle,f64)->*const Event,
    error:unsafe extern "C" fn(c_int)->*const c_char,
    context:unsafe extern "C" fn(*mut Handle,Handle,*mut Param)->c_int,
    callback:unsafe extern "C" fn(Handle,Option<Callback>,Handle),
    update:unsafe extern "C" fn(Handle)->u64,
    render:unsafe extern "C" fn(Handle,*mut Param)->c_int,
    free:unsafe extern "C" fn(Handle),
    _library:Library,
}

impl Api {
    fn load()->Result<Self,String> {
        #[cfg(target_os="windows")]
        let candidates=std::env::current_exe().into_iter().flat_map(|exe|
            ["libmpv-2.dll","mpv-2.dll"].map(|dll|exe.with_file_name(dll)));
        #[cfg(target_os="macos")]
        let candidates=["/opt/homebrew/lib/libmpv.2.dylib","/usr/local/lib/libmpv.2.dylib","libmpv.2.dylib"].into_iter();
        #[cfg(not(any(target_os="macos",target_os="windows")))]
        let candidates=["libmpv.so.2"].into_iter();
        // Keep the library resident through the render callback and the last
        // mpv_terminate_destroy. Signatures match mpv/client.h and mpv/render.h.
        unsafe {
            let lib=candidates.filter_map(|name|Library::new(name).ok()).next()
                .ok_or_else(|| tr("Для просмотра установи libmpv 2","Install libmpv 2 to play videos").to_owned())?;
            macro_rules! function {
                ($name:literal)=>{ *lib.get(concat!("mpv_",$name,"\0").as_bytes()).map_err(|e|e.to_string())? };
            }
            Ok(Self {
                create:function!("create"), option:function!("set_option_string"),
                init:function!("initialize"), terminate:function!("terminate_destroy"),
                command:function!("command"), get:function!("get_property"),wait:function!("wait_event"),
                error:function!("error_string"), context:function!("render_context_create"),
                callback:function!("render_context_set_update_callback"),update:function!("render_context_update"),
                render:function!("render_context_render"), free:function!("render_context_free"),
                _library:lib,
            })
        }
    }

    fn check(&self,value:c_int)->Result<(),String> {
        if value>=0 { return Ok(()); }
        Err(unsafe { CStr::from_ptr((self.error)(value)) }.to_string_lossy().into_owned())
    }
}

struct Player<'a> { api:&'a Api, core:Handle }
impl Drop for Player<'_> {
    fn drop(&mut self) { unsafe { (self.api.terminate)(self.core); } }
}

impl Player<'_> {
    fn command(&self,args:&[&str])->Result<(),String> {
        let words=args.iter().map(|s|CString::new(*s)).collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;
        let mut argv=words.iter().map(|s|s.as_ptr()).collect::<Vec<_>>();
        argv.push(std::ptr::null());
        self.api.check(unsafe {(self.api.command)(self.core,argv.as_ptr())})
    }

    // Change the named filter in place. Rebuilding the graph on every head
    // movement would cause discontinuities and rebuffering.
    fn apply_pan(&self,previous:Option<i8>,pan:Option<i8>)->Result<(),String>{
        match (previous,pan) {
            (Some(_),None)=>self.command(&["af","remove","@roomtv"]),
            (None,Some(n))=>self.command(&["af","add",&format!(
                "@roomtv:lavfi=[aformat=channel_layouts=stereo,stereotools=balance_out={:.2}]",n as f32/100.)]),
            (Some(_),Some(n))=>self.command(&["af-command","roomtv","balance_out",
                &format!("{:.2}",n as f32/100.),"stereotools"]),
            _=>Ok(()),
        }
    }

    fn seconds(&self,name:&CStr)->f64 {
        let mut value=0f64;
        let result=unsafe { (self.api.get)(self.core,name.as_ptr(),5,(&mut value as *mut f64).cast()) };
        if result<0 || !value.is_finite() {0.} else { value.max(0.) }
    }

    fn play(&self,source:&str,volume:u8,rx:Receiver<Command>,state:&Shared,video:&thread::ScopedJoinHandle<'_,Result<(),String>>)
        ->Result<(),String> {
        self.command(&["set","volume",&volume.to_string()])?;
        #[cfg(all(windows,feature="vr"))]
        let route=||{
            let device=crate::ui::vr_audio::name().map(|n|format!("wasapi/{n}")).unwrap_or_else(||"auto".into());
            if let Err(e)=self.command(&["set","audio-device",&device]){eprintln!("TV audio: {e}");}
        };
        #[cfg(all(windows,feature="vr"))]
        let mut generation=crate::ui::vr_audio::generation();
        #[cfg(all(windows,feature="vr"))]
        if crate::ui::vr_audio::name().is_some(){route();}
        self.command(&["loadfile",source,"replace"])?;
        let mut refresh=Instant::now();
        let mut applied=None;
        let mut spatial_supported=true;
        while !video.is_finished() {
            if spatial_supported {
                let (loaded,pan)={let s=state.lock().unwrap(); (s.loaded,s.pan)};
                if loaded && applied!=pan {
                    match self.apply_pan(applied,pan) {
                        Ok(())=>applied=pan,
                        Err(err)=>{
                            eprintln!("TV stereo fallback: {err}");
                            let _=self.apply_pan(applied,None);
                            spatial_supported=false;
                        }
                    }
                }
            }
            #[cfg(all(windows,feature="vr"))]
            if generation!=crate::ui::vr_audio::generation(){
                generation=crate::ui::vr_audio::generation();
                route();
            }
            loop {
                match rx.try_recv() {
                    Err(TryRecvError::Disconnected)=>return Ok(()),
                    Err(TryRecvError::Empty)=>break,
                    Ok(Command::Pause(paused))=>{
                        self.command(&["set","pause",if paused {"yes"} else {"no"}])?;
                        state.lock().unwrap().paused=paused;
                    }
                    Ok(Command::Seek(delta))=>{
                        if self.command(&["seek",&delta.to_string(),"relative"]).is_err() {
                            state.lock().unwrap().message=Some(tr("Поток без перемотки","Stream is not seekable").into());
                        }
                    }
                    Ok(Command::Volume(n))=>self.command(&["set","volume",&n.to_string()])?,
                    Ok(Command::Remote(_))=>continue,
                }
            }
            // Event and its payload are borrowed only until the next wait.
            let event=unsafe { &*(self.api.wait)(self.core,0.035) };
            match event.id {
                1=>return Ok(()), // SHUTDOWN
                7 if !event.data.is_null()=>{
                    let end=unsafe { &*event.data.cast::<EndFile>() };
                    if end.reason==5 { continue; } // playlist redirected
                    if end.reason==4 { self.api.check(end.error)?; }
                    return Ok(());
                }
                8=>state.lock().unwrap().loaded=true,
                _=>{}
            }
            if refresh.elapsed()>=Duration::from_millis(330) {
                let elapsed=self.seconds(c"time-pos");
                let duration=self.seconds(c"duration");
                let mut out=state.lock().unwrap();
                out.time=elapsed;
                out.duration=duration;
                refresh=Instant::now();
            }
        }
        Ok(())
    }
}

// Only the software context moves, exactly once, from setup to its sole renderer.
// The scope joins it and frees the context before destroying the player.
struct Render<'a> {
    api:&'a Api,
    handle:Handle,
    wake:Option<Box<thread::Thread>>,
}

unsafe impl Send for Render<'_> {}

unsafe extern "C" fn wake(p:Handle) {
    // The box remains alive until the callback has been detached.
    (&*p.cast::<thread::Thread>()).unpark();
}

impl Drop for Render<'_> {
    fn drop(&mut self) {
        unsafe {
            (self.api.callback)(self.handle,None,null_mut());
            (self.api.free)(self.handle);
        }
    }
}

impl Render<'_> {
    fn frames(mut self,stop:Receiver<()>,state:&Shared)->Result<(),String> {
        let signal=self.wake.insert(Box::new(thread::current()));
        unsafe { (self.api.callback)(self.handle,Some(wake),(&mut **signal as *mut thread::Thread).cast()) };
        let mut size=[WIDTH as c_int,HEIGHT as c_int];
        let mut stride=WIDTH*4;
        let mut reuse=None;
        while matches!(stop.try_recv(),Err(TryRecvError::Empty)) {
            if unsafe { (self.api.update)(self.handle) } & 1==0 {
                thread::park_timeout(Duration::from_millis(250));
                continue;
            }
            // Advance mpv's clock without a software conversion or upload off camera.
            // Paused seeks still need to publish their one replacement frame.
            let skip={let s=state.lock().unwrap(); s.hidden && !s.paused && s.picture.is_some()};
            if skip {
                let mut yes:c_int=1;
                let mut params=[
                    Param{kind:13,data:(&mut yes as *mut c_int).cast()}, // MPV_RENDER_PARAM_SKIP_RENDERING
                    Param{kind:0,data:null_mut()},
                ];
                self.api.check(unsafe { (self.api.render)(self.handle,params.as_mut_ptr()) })?;
                continue;
            }
            // rgb0 is top-left-first. The shader consumes RGB only. A retired
            // frame may be recycled only after the UI and GL have released it.
            let mut pixels=reuse.take().unwrap_or_else(||vec![0u8;stride*HEIGHT]);
            if pixels.as_ptr().align_offset(4)!=0 { return Err("Unaligned video buffer".into()); }
            let mut params=[
                Param{kind:17,data:size.as_mut_ptr().cast()},
                Param{kind:18,data:c"rgb0".as_ptr().cast_mut().cast()},
                Param{kind:19,data:(&mut stride as *mut usize).cast()},
                Param{kind:20,data:pixels.as_mut_ptr().cast()},
                Param{kind:0,data:null_mut()},
            ];
            self.api.check(unsafe { (self.api.render)(self.handle,params.as_mut_ptr()) })?;
            let old=state.lock().unwrap().picture.replace(Arc::new(pixels));
            reuse=old.and_then(|frame|Arc::try_unwrap(frame).ok());
        }
        Ok(())
    }
}

pub(super) fn play(source:String,volume:u8,rx:Receiver<Command>,state:&Shared)->Result<(),String> {
    let api=Api::load()?;
    let core=unsafe { (api.create)() };
    if core.is_null() { return Err("mpv_create failed".into()); }
    let player=Player{api:&api,core};
    for (name,value) in [
        (c"config",c"no"),(c"terminal",c"no"),(c"load-scripts",c"no"),(c"ytdl",c"no"),
        (c"vo",c"libmpv"),(c"audio-display",c"no"),(c"load-unsafe-playlists",c"no"),
        (c"sub-auto",c"no"),(c"audio-file-auto",c"no"),(c"tls-verify",c"yes"),
        (c"network-timeout",c"12"),(c"osd-level",c"0"),
    ] {
        api.check(unsafe { (api.option)(core,name.as_ptr(),value.as_ptr()) })?;
    }
    api.check(unsafe { (api.init)(core) })?;
    let mut handle=null_mut();
    let mut params=[Param{kind:1,data:c"sw".as_ptr().cast_mut().cast()},Param{kind:0,data:null_mut()}];
    api.check(unsafe { (api.context)(&mut handle,core,params.as_mut_ptr()) })?;
    let render=Render{api:&api,handle,wake:None};
    thread::scope(|scope| {
        let (stop,done)=mpsc::channel();
        let video=thread::Builder::new().name("tv-frames".into())
            .spawn_scoped(scope,move ||render.frames(done,state)).map_err(|e|e.to_string())?;
        let result=player.play(&source,volume,rx,state,&video);
        drop(stop);
        video.thread().unpark();
        video.join().map_err(|_|"TV renderer stopped")??;
        result
    })
}
