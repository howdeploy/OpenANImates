// Passive in-application capture trigger for a deliberately launched QA process.
// Does not load DLLs, enumerate/inject other processes or handle user input.
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) fn observe(){
    use std::{ffi::c_void,sync::{OnceLock,atomic::{AtomicBool,Ordering}},time::Instant};
    static ON:OnceLock<bool>=OnceLock::new();
    if !*ON.get_or_init(||std::env::var("OPENANI_QA_RENDERDOC336").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080")){return;}
    #[link(name="kernel32")]
    unsafe extern "system"{
        fn GetModuleHandleA(name:*const u8)->*mut c_void;
        fn GetProcAddress(module:*mut c_void,name:*const u8)->*const c_void;
    }
    static API:OnceLock<Option<usize>>=OnceLock::new();
    static START:OnceLock<Instant>=OnceLock::new();
    static TRIGGERED:AtomicBool=AtomicBool::new(false);
    static SAVED:AtomicBool=AtomicBool::new(false);
    let api=*API.get_or_init(||unsafe{
        let module=GetModuleHandleA(b"renderdoc.dll\0".as_ptr());
        if module.is_null(){eprintln!("RENDERDOC336 unavailable: target was not launched under RenderDoc");return None;}
        let addr=GetProcAddress(module,b"RENDERDOC_GetAPI\0".as_ptr());
        if addr.is_null(){return None;}
        let get:unsafe extern "C" fn(i32,*mut *const usize)->i32=std::mem::transmute(addr);
        let mut table:*const usize=std::ptr::null();
        if get(10102,&mut table)!=1 || table.is_null(){return None;}
        // Table offsets validated against the shipped, signed v1.47 header.
        // Disable capture/focus hotkeys and HUD in this QA process only.
        for slot in [5usize,6]{
            let p=*table.add(slot);if p!=0{
                let f:unsafe extern "C" fn(*mut i32,i32)=std::mem::transmute(p);
                f(std::ptr::null_mut(),0);
            }
        }
        let p=*table.add(8);if p!=0{
            let f:unsafe extern "C" fn(u32,u32)=std::mem::transmute(p);f(0,0);
        }
        Some(table as usize)
    });
    let Some(api)=api else{return;};
    if SAVED.load(Ordering::Relaxed){return;}
    if START.get_or_init(Instant::now).elapsed().as_secs_f32()<5.{return;}
    let table=api as *const usize;
    unsafe{
        if !TRIGGERED.swap(true,Ordering::Relaxed) {
            let p=*table.add(15);if p==0{return;}
            let trigger:unsafe extern "C" fn()=std::mem::transmute(p);
            trigger();eprintln!("RENDERDOC336 queued one stable fixed-camera capture");
        }else{
            let p=*table.add(13);if p==0{return;}
            let count:unsafe extern "C" fn()->u32=std::mem::transmute(p);
            let n=count();if n>0 && !SAVED.swap(true,Ordering::Relaxed){eprintln!("RENDERDOC336 captured frames={n}");}
        }
    }
}
#[cfg(not(all(target_os="windows",feature="room-dev")))]
pub(super) fn observe(){}
