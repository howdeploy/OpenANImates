//! Opt-in end-to-end render throughput; real materials, pose, input-region and native renderer.
//! No visible window, global cursor, external service, or user's profile.
use super::super::{frame::FrameCache, input_mask::RegionCache, nylon::Simulator, rig::Rig, scene::View, surface_gl::Renderer};
use crate::{Companion, Target};
use eframe::egui::{self, Pos2, Rect};
use glam::Vec3;
use std::{path::Path, sync::Arc, time::Instant, ffi::c_void};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

struct HiddenWindow(windows_sys::Win32::Foundation::HWND);
impl Drop for HiddenWindow { fn drop(&mut self) { unsafe { DestroyWindow(self.0); } } }
fn utf16(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
fn env_int(key:&str, fallback:u32)->u32{std::env::var(key).ok().and_then(|v|v.parse().ok()).unwrap_or(fallback)}

#[cfg(not(ani_dx12))]
mod wgl {
    use super::*;
    use eframe::glow::{self,HasContext};
    #[repr(C)]
    struct PixelFormat {size:u16,version:u16,flags:u32,pixel_type:u8,color_bits:u8,red:u8,red_shift:u8,green:u8,green_shift:u8,blue:u8,blue_shift:u8,alpha:u8,alpha_shift:u8,accum:u8,accum_r:u8,accum_g:u8,accum_b:u8,accum_a:u8,depth:u8,stencil:u8,aux:u8,layer:u8,reserved:u8,layer_mask:u32,visible_mask:u32,damage_mask:u32}
    #[link(name="gdi32")]
    extern "system"{fn ChoosePixelFormat(dc:*mut c_void,pfd:*const PixelFormat)->i32;fn SetPixelFormat(dc:*mut c_void,i:i32,pfd:*const PixelFormat)->i32;}
    #[link(name="opengl32")]
    extern "system"{fn wglCreateContext(dc:*mut c_void)->*mut c_void;fn wglMakeCurrent(dc:*mut c_void,rc:*mut c_void)->i32;fn wglDeleteContext(rc:*mut c_void)->i32;fn wglGetProcAddress(name:*const i8)->*mut c_void;}
    #[link(name="kernel32")]
    extern "system"{fn GetModuleHandleA(name:*const u8)->*mut c_void;fn GetProcAddress(module:*mut c_void,name:*const u8)->*mut c_void;}
    pub struct NativeGl {pub context:Arc<glow::Context>,window:windows_sys::Win32::Foundation::HWND,dc:*mut c_void,rc:*mut c_void}
    impl NativeGl{
        pub unsafe fn new(window:windows_sys::Win32::Foundation::HWND)->Self{
            use windows_sys::Win32::Graphics::Gdi::GetDC;
            let dc=GetDC(window);assert!(!dc.is_null());
            let mut p:PixelFormat=std::mem::zeroed();p.size=std::mem::size_of::<PixelFormat>() as u16;p.version=1;p.flags=0x4|0x20|1;p.color_bits=32;p.alpha=8;p.depth=24;p.stencil=8;
            let id=ChoosePixelFormat(dc,&p);assert!(id!=0 && SetPixelFormat(dc,id,&p)!=0,"pixel format unavailable");
            let rc=wglCreateContext(dc);assert!(!rc.is_null()&&wglMakeCurrent(dc,rc)!=0);
            let module=GetModuleHandleA(b"opengl32.dll\0".as_ptr());assert!(!module.is_null());
            let gl=glow::Context::from_loader_function(|name| {let s=std::ffi::CString::new(name).unwrap();let p=wglGetProcAddress(s.as_ptr());if p.is_null()||(p as isize)==-1||(p as usize)<=3{GetProcAddress(module,s.as_ptr().cast()).cast_const()}else{p.cast_const()}});
            let device=gl.get_parameter_string(glow::RENDERER);let version=gl.get_parameter_string(glow::VERSION);eprintln!("GL actual renderer={device}, version={version}");assert!(!device.contains("GDI Generic"),"software GL, benchmark invalid");
            Self{context:Arc::new(gl),window,dc,rc}
        }
        pub unsafe fn drain(&self){self.context.finish();}
    }
    impl Drop for NativeGl {fn drop(&mut self){unsafe{use windows_sys::Win32::Graphics::Gdi::ReleaseDC;wglMakeCurrent(std::ptr::null_mut(),std::ptr::null_mut());wglDeleteContext(self.rc);ReleaseDC(self.window,self.dc);}}}
}

#[test]
#[ignore="opt-in real native GPU benchmark, read-only local VRM, hidden HWND, no system input"]
fn real_renderer_frame_bench(){
    let path=std::env::var_os("ANI_BENCH_ASSET").expect("explicit VRM fixture");
    let mode=std::env::var("ANI_BENCH_MODE").unwrap_or("rest".into());assert!(mode=="rest"||mode=="hold");
    let w=env_int("ANI_BENCH_WIDTH",1800);let h=env_int("ANI_BENCH_HEIGHT",1880);let scale=env_int("ANI_BENCH_SCALE",2) as f32;
    let quality=env_int("ANI_BENCH_QUALITY",1) as u8;assert!(quality<3);
    let warmup=env_int("ANI_BENCH_WARMUP",121);let frames=env_int("ANI_BENCH_FRAMES",240);
    // Existing benchmark center-pointer/every-frame mask remains unchanged.
    // These are additional explicit schedules; compare off/on under the
    // same schedule, not against the historical center-pointer stress.
    let cursor=std::env::var("ANI_BENCH_CURSOR").unwrap_or("center".into());
    assert!(matches!(cursor.as_str(),"center"|"none"|"outside"));
    let mask_ms=env_int("ANI_BENCH_MASK_MS",0);assert!(mask_ms<=1000);
    let custom_schedule=cursor!="center" || mask_ms!=0;
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(w as f32/scale,h as f32/scale));
    let ctx=egui::Context::default();ctx.set_pixels_per_point(scale);
    let window=HiddenWindow(unsafe{CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE|WS_EX_NOREDIRECTIONBITMAP,utf16("STATIC").as_ptr(),utf16("ANI hidden renderer benchmark").as_ptr(),WS_POPUP,0,0,w as i32,h as i32,std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null())});
    assert!(!window.0.is_null());assert_eq!(unsafe{IsWindowVisible(window.0)},0);
    let load=Instant::now();let mut rig=Rig::open_for_window(Path::new(&path),true).unwrap();rig.upload(&ctx).unwrap();let assets=rig.fragments.as_ref().expect("must have native fragment renderer").clone();
    #[cfg(ani_dx12)] let renderer=Arc::new(Renderer::new());
    #[cfg(not(ani_dx12))] let backend=unsafe{wgl::NativeGl::new(window.0)};
    #[cfg(not(ani_dx12))] let mut painter=eframe::egui_glow::Painter::new(backend.context.clone(),"",None,false).unwrap();
    #[cfg(not(ani_dx12))] let renderer=Arc::new(unsafe{Renderer::new(&backend.context).unwrap()});
    #[cfg(ani_dx12)] unsafe{renderer.install(&assets).unwrap();}
    #[cfg(not(ani_dx12))] unsafe{renderer.install(&backend.context,&assets).unwrap();}
    let loaded=load.elapsed().as_secs_f64()*1000.;
    let mut lighting=crate::profile::LightingSettings::default();lighting.render_quality=quality;
    let mut state=Companion::default();let target=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(target);if mode=="hold"{state.press(target).unwrap();assert!(origin.is_some());}
    let mut cache=FrameCache::default();let mut sim=Simulator::default();let mut masks=RegionCache::default();let empty=Arc::<[Rect]>::default();
    let pointer=match cursor.as_str(){"center"=>Some(rect.center()),"outside"=>
        Some(rect.min-egui::vec2(rect.width()+100.,rect.height()+100.)),_=>None};
    let mut mask_cache:Option<(Instant,Arc<[Rect]>)>=None;
    let mut mask_refreshes=0usize;
    let mut measures=[const{Vec::<f64>::new()};9];let mut actual=Instant::now();
    for k in 0..warmup+frames{
        if k==warmup{actual=Instant::now();}
        let t=Instant::now();let reach=if mode=="hold"{origin.map(|p|(target,p+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)))}else{None};
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        let (frame,_,stages)=cache.prepare_nylon(&rig,&state,None,reach,None,view,pointer,Some(&mut sim));
        let prepare=t.elapsed();
        let mut refresh_region=||{
            let ta=Instant::now();
            let body=if mode=="hold"{&empty}else if mask_ms==0{
                if k>=warmup{mask_refreshes+=1;} frame.input_region(rect,&rig)
            }else{
                let now=Instant::now();
                if mask_cache.as_ref().is_none_or(|(at,_)|now.saturating_duration_since(*at)>=
                    std::time::Duration::from_millis(mask_ms as u64)){
                    mask_cache=Some((now,frame.input_region(rect,&rig).clone()));
                    if k>=warmup{mask_refreshes+=1;}
                }
                &mask_cache.as_ref().unwrap().1
            };
            std::hint::black_box(masks.changed(rect,body,&[],mode=="hold",scale));ta.elapsed()
        };
        // Stock App paints the avatar callback before refreshing its mask.
        // Preserve the historical order only for the historical schedule.
        let mut input=if !custom_schedule{refresh_region()}else{std::time::Duration::ZERO};
        let tb=Instant::now();let mut raw=egui::RawInput::default();raw.screen_rect=Some(rect);raw.time=Some(k as f64/60.);raw.predicted_dt=1./60.;
        let output=ctx.run(raw,|ctx|{let p=ctx.layer_painter(egui::LayerId::background());frame.paint_gl(&p,&renderer,&assets,view,rect,0.,lighting);});
        let ppp=output.pixels_per_point;let items=ctx.tessellate(output.shapes,ppp);
        assert!(items.iter().any(|i|matches!(i.primitive,egui::epaint::Primitive::Callback(_))),"native avatar draw missing");let command=tb.elapsed();
        if custom_schedule{input=refresh_region();}
        let tc=Instant::now();
        #[cfg(ani_dx12)] super::super::surface_gl::direct::paint(window.0 as isize,false,[w,h],scale,&items,&output.textures_delta);
        #[cfg(not(ani_dx12))] unsafe{painter.clear([w,h],[0.;4]);painter.paint_and_update_textures([w,h],scale,&items,&output.textures_delta);backend.drain();}
        let render=tc.elapsed(); drop(items);
        if k>=warmup{for (dst,d) in measures.iter_mut().zip([stages[0],stages[1],stages[2],stages[3],prepare,input,command,render,t.elapsed()]){dst.push(d.as_secs_f64()*1000.);}}
        state.advance(16);
    }
    let wall=actual.elapsed().as_secs_f64();assert_eq!(unsafe{IsWindowVisible(window.0)},0);
    #[cfg(ani_dx12)] unsafe{renderer.clear();}
    #[cfg(not(ani_dx12))] {painter.destroy();}
    let stats=["pose","shadow","projection","hit","prepare","input_region","egui_geometry","draw_present","total"].iter().zip(measures).map(|(name,mut v)|{v.sort_unstable_by(f64::total_cmp);let q=|x:usize|v[(v.len()*x).div_ceil(100)-1];(name.to_string(),serde_json::json!({"mean":v.iter().sum::<f64>()/v.len()as f64,"p50":q(50),"p95":q(95),"p99":q(99)}))}).collect::<serde_json::Map<_,_>>();
    println!("ANI_BENCH_JSON {}",serde_json::json!({"backend":if cfg!(ani_dx12){"DX12"}else{"OpenGL"},"mode":mode,"pixel_size":[w,h],"scale":scale,"quality":quality,"frames":frames,"warmup":warmup,"load_ms":loaded,"wall_seconds":wall,"throughput_fps":frames as f64/wall,"hidden":true,"cursor":cursor,"mask_interval_ms":mask_ms,"mask_refreshes":mask_refreshes,"stock_mask_after_geometry":custom_schedule,"ms":stats}));
}