//! Exact App-adapter contract, opt-in local fixtures. CPU by default; native
//! proof is a separate ignored test with a private hidden window.
use super::*;
use super::super::surface_gl::Renderer;
use std::sync::atomic::Ordering;
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{CreateWindowExW,DestroyWindow,IsWindowVisible,
        WS_POPUP,WS_EX_NOACTIVATE,WS_EX_NOREDIRECTIONBITMAP,WS_EX_TOOLWINDOW},
};
struct Hidden(HWND);
impl Hidden{
    fn new(w:u32,h:u32)->Self{
        let name:[u16;7]=[83,84,65,84,73,67,0];
        let h=unsafe{CreateWindowExW(WS_EX_NOACTIVATE|WS_EX_NOREDIRECTIONBITMAP|WS_EX_TOOLWINDOW,
            name.as_ptr(),std::ptr::null(),WS_POPUP,0,0,w as i32,h as i32,
            std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null())};
        assert!(!h.is_null());
        assert_eq!(unsafe{IsWindowVisible(h)},0);Self(h)
    }
}
impl Drop for Hidden{fn drop(&mut self){unsafe{DestroyWindow(self.0);}}}
struct Reset(bool);
impl Drop for Reset{fn drop(&mut self){set_deferred_projection_test_flag(None);super::super::gpu_skin::VALIDATED.store(self.0,Ordering::Relaxed);}}
fn bits(p:Pos2)->[u32;2]{[p.x.to_bits(),p.y.to_bits()]}
fn equal_faces(a:&[Projected],b:&[Projected]){
    assert_eq!(a.len(),b.len());
    for (x,y) in a.iter().zip(b){
        assert_eq!(x.0.to_bits(),y.0.to_bits());
        assert_eq!(x.1.map(bits),y.1.map(bits));
        assert_eq!((x.2,x.3),(y.2,y.3));
        match(x.4,y.4){(Some(a),Some(b))=>{
            assert_eq!((a.source,a.gloss,a.texture),(b.source,b.gloss,b.texture));
            assert_eq!(a.uv.map(bits),b.uv.map(bits));
        },(None,None)=>{},_=>panic!("surface mismatch")}
    }
}
#[test]
fn outside_gate_includes_unindexed_and_fails_closed_for_nonfinite(){
    use super::super::scene::Face;
    let view=View::new(Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.)),1.,crate::Pose::Front);
    let mut model=Model::default();
    model.unique=vec![Vec3::new(-1.,0.,0.)];
    model.indexed=vec![[u32::MAX;3]];
    model.eager_faces.push(Face{vertices:[Vec3::new(0.7,0.,0.),Vec3::new(1.,0.,0.),Vec3::new(0.7,0.2,0.)],
        color:egui::Color32::WHITE,target:None});
    let q=view.rot()*Vec3::new(0.7,0.,0.);
    let at=view.center+egui::vec2(q.x,-q.y)*view.scale;
    assert!(outside_bounds(&model,view,at).is_none());
    assert!(outside_bounds(&model,view,egui::pos2(-2000.,-2000.)).is_some());
    model.eager_faces[0].vertices[0].x=f32::NAN;
    assert!(outside_bounds(&model,view,egui::pos2(-2000.,-2000.)).is_none());
}
struct NativeSample{
    rgba:Vec<u8>,
    fingerprint:super::super::surface_gl::TestFrameFingerprint,
    quads:Vec<([i32;4],[i32;4])>,
}
#[derive(Clone,Copy,Debug,Default)]
struct PixelDelta{pixels:usize,channels:usize,alpha:usize,max:u8,sum:u64}
impl PixelDelta {
    fn compare(a:&NativeSample,b:&NativeSample)->Self{
        assert_eq!(a.rgba.len(),b.rgba.len());assert_eq!(a.quads,b.quads);
        // ABI comparison includes complete material/vertex/index/fixed/
        // dynamic/uniform/mask payloads; only layout serial is excluded.
        for (i,(a,b)) in a.fingerprint.payload.iter().zip(&b.fingerprint.payload).enumerate(){
            assert_eq!(a,b,"native FFI payload digest {i} changed");
        }
        Self::pixels(a,b)
    }
    fn pixels(a:&NativeSample,b:&NativeSample)->Self{
        assert_eq!(a.rgba.len(),b.rgba.len());
        assert_eq!(a.quads,b.quads);
        let mut d=Self::default();
        for (a,b) in a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4)){
            let(mut different,mut alpha)=(false,false);
            for j in 0..4{
                let x=a[j].abs_diff(b[j]);
                if x!=0{different=true;d.channels+=1;d.sum+=x as u64;
                    d.max=d.max.max(x);alpha|=j==3;}
            }
            d.pixels+=different as usize;d.alpha+=alpha as usize;
        }
        d
    }
    fn add(&mut self,other:Self){
        self.pixels+=other.pixels;self.channels+=other.channels;self.alpha+=other.alpha;
        self.max=self.max.max(other.max);self.sum+=other.sum;
    }
}
fn draw(ctx:&egui::Context,frame:&Prepared,renderer:&Arc<Renderer>,
    assets:&Arc<super::super::surface_gl::Assets>,window:Option<&Hidden>,
    view:View,rect:Rect,size:[u32;2],time:f64)->Option<NativeSample>{
    let raw=egui::RawInput{screen_rect:Some(rect),time:Some(time),..Default::default()};
    let output=ctx.run(raw,|ctx|{
        let p=ctx.layer_painter(egui::LayerId::background());
        frame.paint_gl(&p,renderer,assets,view,rect,0.,Default::default());
    });
    if let Some(window)=window {
        let ppp=output.pixels_per_point;
        let items=ctx.tessellate(output.shapes,ppp);
        super::super::surface_gl::request_test_frame_fingerprint();
        super::super::surface_gl::direct::request_test_readback();
        super::super::surface_gl::direct::paint(window.0 as isize,false,size,ppp,&items,&output.textures_delta);
        let read=super::super::surface_gl::direct::take_test_readback().expect("native readback");
        let fingerprint=super::super::surface_gl::take_test_frame_fingerprint().expect("native frame SHA-256");
        assert!(read.presented);assert_eq!(read.size,size);
        assert!(read.rgba.chunks_exact(4).any(|p|p[3]>0));
        drop(items);
        Some(NativeSample{rgba:read.rgba,quads:read.avatar_quads,fingerprint})
    }else{drop(output);None}
}
#[test]
#[ignore="explicit local fixture, isolated DX12 process, compare dense and sparse normal rings"]
fn native_normal_ring_parity() {
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let _reset=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let ctx=egui::Context::default();
    let size=[512,512];
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(512.,512.));
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
    rig.upload(&ctx).unwrap();
    let assets=rig.fragments.as_ref().unwrap();
    let renderer=Arc::new(Renderer::new());
    unsafe{renderer.install(assets).unwrap();}
    let window=Hidden::new(size[0],size[1]);
    let mut state=Companion::default();
    let hand=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(hand).expect("humanoid hand");
    let mut caches=[FrameCache::default(),FrameCache::default()];
    let mut sims=[super::super::nylon::Simulator::default(),super::super::nylon::Simulator::default()];
    let mut delta=PixelDelta::default();
    let mut times=[Vec::new(),Vec::new()];
    let mut skipped=0;
    assert!(std::env::var_os("ANI_FORCE_DENSE_CORRECTIONS").is_none());
    struct Dense;
    impl Drop for Dense { fn drop(&mut self){std::env::remove_var("ANI_FORCE_DENSE_CORRECTIONS");} }
    state.press(hand).unwrap();
    for k in 0..28 {
        let mut view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        view.add_yaw(k as f32*0.19);
        let reach=Some((hand,origin+Vec3::new(0.07,0.16+0.005*k as f32,0.09)));
        let sample=|p:&Prepared|draw(&ctx,p,&renderer,assets,Some(&window),view,rect,size,k as f64/60.).unwrap();
        let [ca,cb]=&mut caches;
        // The two arms have deliberately different correction payloads.
        let guard=Dense;
        std::env::set_var("ANI_FORCE_DENSE_CORRECTIONS","1");
        let a=ca.prepare_nylon(&rig,&state,None,reach,None,view,None,Some(&mut sims[0])).0;
        drop(guard);
        let b=cb.prepare_nylon(&rig,&state,None,reach,None,view,None,Some(&mut sims[1])).0;
        if k<4 {sample(a);sample(b);} else {
            let (_,_,dense,sparse)=super::super::gpu_skin::verify_correction_streams(
                a.model.gpu_skin.as_ref().unwrap(),b.model.gpu_skin.as_ref().unwrap());
            skipped+=dense-sparse;
            let mut timed=|i:usize|{
                let start=std::time::Instant::now();
                let result=sample(if i==0 {a} else {b});
                times[i].push(start.elapsed().as_micros());
                result
            };
            let d=PixelDelta::pixels(&timed(k%2),&timed(1-k%2));
            assert_eq!(d.alpha,0);
            assert!(d.max<=1,"{d:?}");
            delta.add(d);
        }
        state.advance(16);
    }
    unsafe{renderer.clear();}
    assert!(skipped>0);
    for arm in &mut times {arm.sort_unstable();}
    println!("RING_PARITY skipped={skipped} delta={delta:?} median_draw_readback_us={:?}",times.map(|t|t[t.len()/2]));
}

fn run(native:bool){
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let _reset=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let ctx=egui::Context::default();
    let scale=2.;
    ctx.set_pixels_per_point(scale);
    let size=if native{[512u32,512u32]}else{[1800,1880]};
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(size[0]as f32/scale,size[1]as f32/scale));
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
    rig.upload(&ctx).unwrap();
    let assets=rig.fragments.as_ref().unwrap();
    let renderer=Arc::new(Renderer::new());
    let window=if native{
        unsafe{renderer.install(assets).unwrap();}
        Some(Hidden::new(size[0],size[1]))
    }else{None};
    let mut state=Companion::default();
    let target=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(target).expect("humanoid hand");
    // Establish the common immutable rig owner independently of either
    // comparison cache. Neither test simulator sees an extra first frame.
    {
        let mut pre=FrameCache::default();
        let mut sim=super::super::nylon::Simulator::default();
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        set_deferred_projection_test_flag(Some(false));
        let (p,_,_)=pre.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        if native{
            // The real GPU validation flag may only come from native draws.
            for k in 0..4{
                draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,k as f64/60.);
            }
            assert!(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed),
                "native GPU eligibility did not validate");
        }else{
            // This CPU-only test proves packing/picking, not GPU validation.
            super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);
        }
    }
    let mut ca=FrameCache::default();let mut cb=FrameCache::default();
    let mut sa=super::super::nylon::Simulator::default();let mut sb=super::super::nylon::Simulator::default();
    let(mut deferred,mut warm,mut inside_eager,mut hover_cross,mut exact_frames,mut exact_rgba,mut mask_frames)=(0usize,0usize,0usize,0usize,0usize,0usize,0usize);
    let mut differences=[PixelDelta::default();7];
    let mut compared_native=0usize;
    for k in 0..28{
        if k==20{state.press(target).unwrap();}
        let reach=(k>=20).then(||(target,origin+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)));
        let zoom=if k<14{1.}else{1.02+0.12*(k as f32*0.23).sin()};
        let mut view=View::for_state(rect,zoom*state.distance_scale(),&state,rig.turn_pivot(&state));
        // A small deterministic camera drift prevents identical idle-key
        // reuse masking the build-path comparison. Hover crosses within
        // the SAME Prepared pose below and exercises cached input separately.
        view.center.x+=0.01*k as f32;
        if k>=14{view.add_yaw(0.3*(k as f32*0.19).sin());}
        let pointer=match k%6{0|5=>None,3=>Some(rect.center()),_=>Some(egui::pos2(-4000.,-4000.))};
        set_deferred_projection_test_flag(Some(false));
        let (a,ha,_)=ca.prepare_nylon(&rig,&state,None,reach,None,view,pointer,Some(&mut sa));
        let paint=|frame:&Prepared|draw(&ctx,frame,&renderer,assets,window.as_ref(),
            view,rect,size,(k+4)as f64/60.);
        let ra=paint(a);
        let repeat_a=if native&&k>=4{paint(a)}else{None};
        set_deferred_projection_test_flag(Some(true));
        let (b,hb,_)=cb.prepare_nylon(&rig,&state,None,reach,None,view,pointer,Some(&mut sb));
        assert_eq!(ha,hb);
        let before=b.deferred_test_state();
        if before.0{deferred+=1;assert!(!before.1);}
        if k%6==3 && !before.0{inside_eager+=1;}
        let rb=paint(b);
        let repeat_b=if native&&k>=4{paint(b)}else{None};
        let return_a=if native&&k>=4{paint(a)}else{None};
        let return_b=if native&&k>=4{paint(b)}else{None};
        let after=b.deferred_test_state();
        if after.2{warm+=1;assert!(after.0&&!after.1);}
        // Native first draws may validate the compute path; compare the
        // certified mature path, not hardware initialization versus cache.
        if k>=4{
            let ga=a.geometry.borrow();let gb=b.geometry.borrow();
            ga.as_ref().unwrap().2.assert_lazy_projection_exact(&gb.as_ref().unwrap().2);
            if let (Some(a1),Some(a2),Some(b1),Some(b2),Some(a3),Some(b3))=
                (ra,repeat_a,rb,repeat_b,return_a,return_b){
                // Same current pose, A1 A2 B1 B2 A3 B3. Consecutive and
                // interrupted baseline/control repetitions distinguish
                // native cache identity effects from actual deferred path.
                let pairs=[(&a1,&a2),(&a1,&a3),(&b1,&b2),(&b1,&b3),
                    (&a1,&b1),(&a2,&b2),(&a3,&b3)];
                let d=pairs.map(|(x,y)|PixelDelta::compare(x,y));
                for (sum,one) in differences.iter_mut().zip(d){sum.add(one);}
                if d[4..].iter().all(|v|v.channels==0){exact_rgba+=1;}
                compared_native+=1;
                // Numeric-only diagnostics, no rendered pixel data in logs.
                println!("R25_RGBA_FRAME {k} layouts={}/{}, aa={:?} bb={:?} ab={:?}",
                    a1.fingerprint.layout_serial,b1.fingerprint.layout_serial,&d[..2],&d[2..4],&d[4..]);
            }
            exact_frames+=1;
        }
        // The same deferred pose must not retain an outside miss when a
        // new cursor enters it. This call runs AFTER the no-array paint.
        if after.0 && k%2==0 {
            assert_eq!(a.pick(&rig,Some(rect.center()),view),b.pick(&rig,Some(rect.center()),view));
            assert!(b.deferred_test_state().1);hover_cross+=1;
        }
        if k%4==0{assert_eq!(a.input_region(rect,&rig),b.input_region(rect,&rig));mask_frames+=1;}
        equal_faces(a.faces(),b.faces());
        state.advance(16);
    }
    assert!(deferred>=8&&warm>=8&&inside_eager>=3&&hover_cross>=3);
    if native{
        assert_eq!(unsafe{IsWindowVisible(window.as_ref().unwrap().0)},0);unsafe{renderer.clear();}
        assert_eq!(compared_native,24);
        println!("R25_RGBA_REPEATS n={compared_native} aa={:?} bb={:?} ab={:?}",&differences[..2],&differences[2..4],&differences[4..]);
    }
    println!("R25_APP_PROJECTION native={native} frames=28 exact={exact_frames} native_rgba={exact_rgba} deferred={deferred} warm_no_array={warm} inside_eager={inside_eager} hover_cross={hover_cross} mask_frames={mask_frames}");
    if native{assert_eq!(exact_rgba,24,"strict native parity remains unproven; inspect repeat statistics");}
}
#[test]
#[ignore="explicit local fixture CPU-only App adapter contract; no native GPU"]
fn exact_deferred_app_cpu(){run(false);}
#[test]
#[ignore="explicit local fixture actual native DX12 RGBA parity; hidden own HWND only"]
fn exact_deferred_app_native_rgba(){run(true);}

// Exact current-pose lazy source proof: both arms use the existing R25
// projection gate. Only the R35 source flag differs; CPU rows/hits/masks
// demanded AFTER the no-array paint must still match this same pose.
fn run_lazy_source(native:bool){run_lazy_source_sequence(native,false,false);}

#[test]
#[ignore="explicit local fixture with eager fallback only"]
fn exact_eager_fallback_cpu(){run_source_check(false,false,false,false);}
// The existing exact R36 source oracle now also has a ledge-only sequence.
// This compares R36 vs R38 with ordinary lazy source enabled in BOTH arms.
// The native arm moves only its own never-visible test HWND, no system cursor.
fn run_lazy_source_sequence(native:bool,seated_case:bool,full_only_case:bool){
    run_source_check(native,seated_case,full_only_case,true);
}
fn run_source_check(native:bool,seated_case:bool,full_only_case:bool,expect_lazy:bool){
    use super::super::scene::lazy_source as source;
    struct ResetSource;
    impl Drop for ResetSource{fn drop(&mut self){source::test_enable(None);source::test_seated(None);source::test_full_seated(None);}}
    let _reset_source=ResetSource;
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let _reset=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let ctx=egui::Context::default();
    let scale=2.;
    ctx.set_pixels_per_point(scale);
    let size=if native{[512u32,512u32]}else{[1800,1880]};
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(size[0]as f32/scale,size[1]as f32/scale));
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
    rig.upload(&ctx).unwrap();
    let assets=rig.fragments.as_ref().unwrap();
    let renderer=Arc::new(Renderer::new());
    let window=if native{unsafe{renderer.install(assets).unwrap();}Some(Hidden::new(size[0],size[1]))}else{None};
    let mut state=Companion::default();
    let hand=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(hand).expect("humanoid hand");
    {
        let mut pre=FrameCache::default();
        let mut sim=super::super::nylon::Simulator::default();
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        source::test_enable(Some(false));set_deferred_projection_test_flag(Some(false));
        let (p,_,_)=pre.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        if native{
            for k in 0..4{draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,k as f64/60.);}
            assert!(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
        }else{super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);}
    }
    set_deferred_projection_test_flag(Some(true));
    let(mut ca,mut cb)=(FrameCache::default(),FrameCache::default());
    let(mut sa,mut sb)=(super::super::nylon::Simulator::default(),super::super::nylon::Simulator::default());
    let(mut exact,mut lazy,mut warm,mut forced,mut masks,mut copies,mut late_fallback)=(0usize,0usize,0usize,0usize,0usize,0usize,0usize);
    let mut rgba=[PixelDelta::default();7];
    let mut native_compared=0usize;
    let frames=if seated_case{56}else{48};
    let(mut support_frames,mut stationary_warm,mut moving_warm,mut pointer_fallback)=(0usize,0usize,0usize,0usize);
    let(mut entering,mut exiting)=(0usize,0usize);
    let(mut full_seat_frames,mut full_bytes_max,mut ordinary_full_checks,mut ordinary_ref_checks)=(0usize,0usize,0usize,0usize);
    for k in 0..frames{
        if seated_case{
            use crate::ui::ledge::{LedgePose,LedgeStyle};
            if k==4{
                state.ledge_style=Some(LedgeStyle{pose:LedgePose::CrossAnkles,mirrored:false,started_at:state.now()});
                state.ledge_seated=true;
            }
            if k==44{state.ledge_seated=false;}
        }else{
            if k==16{state.press(hand).unwrap();}
            if k==32{state.release().unwrap();state.press(Target::Torso).unwrap();}
        }
        let reach=(!seated_case && k>=16&&k<32).then(||(hand,origin+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)));
        let moving=seated_case && k>=24 && k<44;
        let support_screen=if seated_case && k>=24{
            let phase=(k.min(43)-24) as i32;
            [100+phase*7,120+phase*3]
        }else{[100,120]};
        if seated_case {
            if let Some(window)=window.as_ref(){
                use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos,GetWindowRect,SWP_NOACTIVATE,SWP_NOSIZE,SWP_NOZORDER};
                let mut actual=windows_sys::Win32::Foundation::RECT::default();
                unsafe{
                    assert_ne!(SetWindowPos(window.0,std::ptr::null_mut(),support_screen[0],support_screen[1],0,0,
                        SWP_NOACTIVATE|SWP_NOSIZE|SWP_NOZORDER),0);
                    assert_ne!(GetWindowRect(window.0,&mut actual),0);
                    assert_eq!([actual.left,actual.top],support_screen);
                    assert_eq!(IsWindowVisible(window.0),0);
                }
            }
        }
        let mut view=View::for_state(rect,state.distance_scale()*(1.0+0.02*(k as f32*0.23).sin()),&state,rig.turn_pivot(&state));
        view.center.x+=0.1*k as f32;
        // Exact current camera/zoom changes plus periodic real inside pick
        // force eager fallback independently of source/skin eligibility.
        if k>=32{view.add_yaw(0.25*(k as f32*0.13).sin());}
        let pointer=if k%6==4{Some(rect.center())}else{None};
        if k==24{ca.invalidate();cb.invalidate();}
        source::test_enable(Some(seated_case));source::test_seated(Some(false));source::test_full_seated(Some(false));
        let(a,ha,_)=ca.prepare_nylon(&rig,&state,None,reach,None,view,pointer,Some(&mut sa));
        let paint=|p:&Prepared|draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,(k+4)as f64/60.);
        let ra=paint(a);let aa=if native&&k>=3{paint(a)}else{None};
        source::test_enable(Some(true));source::test_seated(Some(seated_case));source::test_full_seated(Some(full_only_case));
        let(b,hb,_)=cb.prepare_nylon(&rig,&state,None,reach,None,view,pointer,Some(&mut sb));
        assert_eq!(ha,hb);assert_eq!(a.model.face_count(),b.model.face_count());
        let before=b.model.lazy_source.test_state();
        if before.0{lazy+=1;copies=copies.max(before.2);}
        if b.model.lazy_source.test_fallback_rows()>0{late_fallback+=1;}
        if full_only_case && before.0{
            // Fixed CrossAnkles actual humanoid state in this sequence. A
            // successful R38 seat capture must not enter the larger R36
            // slot budget. Standing/transition captures keep their original
            // backing on BOTH arms, even with full-only flag present.
            if state.on_ledge()&&state.ledge_seat_blend>0.55&&state.torso_hold<0.25{
                assert_eq!(b.model.lazy_source.test_mode(),(source::CopyMode::Full,0));
                assert!(before.2<=source::COPY_LIMIT);
                full_seat_frames+=1;full_bytes_max=full_bytes_max.max(before.2);
            }else if a.model.lazy_source.active(){
                let mode=b.model.lazy_source.test_mode();
                assert_eq!(a.model.lazy_source.test_mode(),mode,"standing backing/stage changed");
                // The old isolated R36 arm is always referenced; combined
                // R37 adaptive may instead correctly select the old Full cap.
                match mode.0{
                    source::CopyMode::Full=>{assert!(source::adaptive_enabled());assert_eq!(mode.1,0);ordinary_full_checks+=1;}
                    source::CopyMode::Referenced=>{ordinary_ref_checks+=1;}
                    source::CopyMode::Disabled=>unreachable!("active source"),
                }
            }
        }
        assert_eq!(a.model.ledge_support.map(|p|p.to_array().map(f32::to_bits)),
            b.model.ledge_support.map(|p|p.to_array().map(f32::to_bits)));
        if seated_case{
            if state.ledge_seat_blend>0. && state.ledge_seat_blend<1.{
                if state.ledge_seated{entering+=1;}else{exiting+=1;}
            }
            if pointer.is_some(){assert!(!before.0);pointer_fallback+=1;}
            if a.model.ledge_support.is_some(){
                support_frames+=1;
                // Same current local projected support and App contact-y
                // under stationary/translated host. Host movement itself is
                // a separate full-App scripted QA, not faked by this adapter.
                let projected=view.rot()*rig.scaled(rig.ledge_anchor());
                let output=|m:&Model|{
                    let p=view.rot()*m.ledge_support.unwrap();
                    let t=(state.ledge_seat_blend*2.-1.).clamp(0.,1.);
                    let dy=(projected.y-p.y)*view.scale;
                    let local=view.center+egui::vec2(p.x,-p.y)*view.scale;
                    let global=local+egui::vec2(support_screen[0]as f32/scale,support_screen[1]as f32/scale);
                    [global.x.to_bits(),global.y.to_bits(),((dy-1.)*t*t*(3.-2.*t)).to_bits()]
                };
                assert_eq!(output(&a.model),output(&b.model));
                if before.0{assert!(!a.model.lazy_source.test_state().0);}
            }
        }
        assert_eq!(a.model.soles.map(|x|x.map(f32::to_bits)),b.model.soles.map(|x|x.map(f32::to_bits)));
        assert_eq!(a.model.ground.map(|(p,y)|(p.to_array().map(f32::to_bits),y.to_bits())),
            b.model.ground.map(|(p,y)|(p.to_array().map(f32::to_bits),y.to_bits())));
        let rb=paint(b);let bb=if native&&k>=3{paint(b)}else{None};
        let aa3=if native&&k>=3{paint(a)}else{None};let bb3=if native&&k>=3{paint(b)}else{None};
        let after=b.model.lazy_source.test_state();
        if after.0 && b.deferred_test_state().2{
            assert!(!after.1,"warm GPU geometry secretly materialized source rows");warm+=1;
            if seated_case && b.model.ledge_support.is_some(){
                if moving{moving_warm+=1;}else{stationary_warm+=1;}
            }
        }
        {
            let ga=a.geometry.borrow();let gb=b.geometry.borrow();
            ga.as_ref().unwrap().2.assert_lazy_projection_exact(&gb.as_ref().unwrap().2);
        }
        if let (Some(a1),Some(a2),Some(b1),Some(b2),Some(a3),Some(b3))=(ra,aa,rb,bb,aa3,bb3){
            let pairs=[(&a1,&a2),(&a1,&a3),(&b1,&b2),(&b1,&b3),(&a1,&b1),(&a2,&b2),(&a3,&b3)];
            for (sum,(x,y)) in rgba.iter_mut().zip(pairs){
                let d=PixelDelta::compare(x,y);
                assert_eq!(d.alpha,0);assert!(d.max<=1,"native RGB delta exceeds same-run repeat noise: {d:?}");
                sum.add(d);
            }
            native_compared+=1;
        }
        assert_eq!(a.pick(&rig,Some(rect.center()),view),b.pick(&rig,Some(rect.center()),view));
        if k%4==0{assert_eq!(a.input_region(rect,&rig),b.input_region(rect,&rig));masks+=1;}
        for (x,y) in a.model.faces().iter().zip(b.model.faces()){
            assert_eq!(x.vertices.map(|p|p.to_array().map(f32::to_bits)),y.vertices.map(|p|p.to_array().map(f32::to_bits)));
            assert_eq!((x.color,x.target),(y.color,y.target));
        }
        if after.0{assert!(b.model.lazy_source.test_state().1);forced+=1;}
        equal_faces(a.faces(),b.faces());
        exact+=1;state.advance(if seated_case{80}else{16});
    }
    assert_eq!(exact,frames);assert_eq!(masks,frames/4);assert_eq!(lazy,forced);
    if expect_lazy {
        assert!(lazy>0 && warm>0,"no lazy source skip observed; use an eligible fixture or exact_eager_fallback_cpu");
    } else {
        assert_eq!(lazy,0,"expected an eager-only fixture");
    }
    if std::env::var("ANI_EXPECT_LAZY_SOURCE").as_deref()==Ok("1"){assert!(warm>=8,"expected actual warm source skip");}
    if seated_case{
        assert!(support_frames>8&&entering>0&&exiting>0&&pointer_fallback>0);
        assert!(stationary_warm+moving_warm>0,"no seated lazy frame observed");
        if std::env::var("ANI_EXPECT_LAZY_SEAT").as_deref()==Ok("1"){
            assert!(stationary_warm>=4&&moving_warm>=4,"expected current-pose ledge lazy source skip in stationary and moving phases");
        }
        println!("R38_SEAT_PARITY native={native} support_frames={support_frames} stationary_warm={stationary_warm} moving_warm={moving_warm} entering={entering} exiting={exiting} pointer_fallback={pointer_fallback}");
    }
    if full_only_case{
        assert!(full_seat_frames>0,"no full seated copy observed");
        assert!(ordinary_ref_checks+ordinary_full_checks>0,"test did not exercise unchanged ordinary backing");
        println!("R40_FULL_SEAT_PARITY native={native} full_seat_frames={full_seat_frames} max_full_seat_bytes={full_bytes_max} ordinary_referenced_checks={ordinary_ref_checks} ordinary_full_checks={ordinary_full_checks}");
    }
    if native{
        assert_eq!(unsafe{IsWindowVisible(window.as_ref().unwrap().0)},0);unsafe{renderer.clear();}
        assert_eq!(native_compared,frames-3);
        println!("R35_RGBA_REPEATS n={native_compared} aa={:?} bb={:?} ab={:?}",&rgba[..2],&rgba[2..4],&rgba[4..]);
    }
    println!("R35_SOURCE_PARITY native={native} exact={exact} lazy={lazy} warm_without_source={warm} forced={forced} late_fallback={late_fallback} masks={masks} max_copied_bytes={copies}");
}
#[test]
#[ignore="explicit local fixture CPU-only lazy source parity"]
fn exact_lazy_source_cpu(){run_lazy_source(false);}
#[test]
#[ignore="explicit local fixture actual native tiny hidden lazy source parity"]
fn exact_lazy_source_native(){run_lazy_source(true);}

// R39 independent exact mask-only visitor. Use one immutable current frame;
// direct mask first, later pick deliberately requests the original source
// and projected arrays. No separate animation state or broader picking path.
fn run_direct_silhouette_fixture(native:bool){
    use super::super::{scene::lazy_source as source,input_mask};
    struct ResetDirect;
    impl Drop for ResetDirect{fn drop(&mut self){source::test_enable(None);source::test_referenced(None);input_mask::set_direct_mask_test_flag(None);}}
    let _reset=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let _direct=ResetDirect;
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let ctx=egui::Context::default();ctx.set_pixels_per_point(2.);
    let size=if native{[512u32,512u32]}else{[1800,1880]};
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(size[0]as f32/2.,size[1]as f32/2.));
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();rig.upload(&ctx).unwrap();
    let assets=rig.fragments.as_ref().unwrap();let renderer=Arc::new(Renderer::new());
    let window=if native{unsafe{renderer.install(assets).unwrap();}Some(Hidden::new(size[0],size[1]))}else{None};
    let mut state=Companion::default();
    {
        let mut pre=FrameCache::default();let mut sim=super::super::nylon::Simulator::default();
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        source::test_enable(Some(false));set_deferred_projection_test_flag(Some(false));
        let (p,_,_)=pre.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        if native{
            for k in 0..4{draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,k as f64/60.);}
            assert!(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
        }else{super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);}
    }
    set_deferred_projection_test_flag(Some(true));source::test_enable(Some(true));source::test_referenced(Some(true));
    input_mask::set_direct_mask_test_flag(Some(true));
    let mut cache=FrameCache::default();let mut sim=super::super::nylon::Simulator::default();
    let(mut direct,mut lazy,mut deferred_after,mut native_compared)=(0usize,0usize,0usize,0usize);
    let mut pixels=[PixelDelta::default();2];
    // Integer rects and exact float rect bit words are both checked.
    let rect_bits=|rs:&[Rect]|rs.iter().map(|r|[r.min.x.to_bits(),r.min.y.to_bits(),r.max.x.to_bits(),r.max.y.to_bits()]).collect::<Vec<_>>();
    for k in 0..24{
        let mut view=View::for_state(rect,state.distance_scale()*(1.+0.025*(k as f32*0.23).sin()),&state,rig.turn_pivot(&state));
        view.center.x+=0.1*k as f32;view.add_yaw(0.13*(k as f32*0.17).sin());
        let (p,_,_)=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        let ra=draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,(k+4)as f64/60.);
        let control=if native&&k>=3{draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,(k+4)as f64/60.)}else{None};
        let before=p.deferred_test_state();let old_source=p.model.lazy_source.test_state();
        let actual=p.input_region(rect,&rig).clone();
        if before.0&&!before.1{
            direct+=1;assert!(!p.deferred_test_state().1,"mask forced deferred Projected array");
            assert_eq!(p.model.lazy_source.test_state(),old_source,"mask altered lazy source state");
            lazy+=usize::from(old_source.0&&!old_source.1);
            deferred_after+=1;
        }
        if let (Some(a),Some(control))=(ra,control){
            let b=draw(&ctx,p,&renderer,assets,window.as_ref(),view,rect,size,(k+4)as f64/60.).unwrap();
            for (sum,(x,y))in pixels.iter_mut().zip([(&a,&control),(&a,&b)]){
                let d=PixelDelta::compare(x,y);assert_eq!(d.alpha,0);assert!(d.max<=1,"native RGB outside same-run repeat noise: {d:?}");sum.add(d);
            }
            native_compared+=1;
        }
        // Force original CPU projected/source materialization only by a real
        // current-frame pick. Existing exact target and mask must still agree.
        let picked=p.pick(&rig,Some(rect.center()),view);
        assert_eq!(picked,input_mask::pick(p.faces(),&p.model,&rig,Some(rect.center()),view));
        assert!(p.deferred_test_state().1);
        if old_source.0{assert!(p.model.lazy_source.test_state().1);}
        let expect=input_mask::silhouette(rect,p.faces(),&p.model,Some(&rig),&p.masks);
        assert_eq!(rect_bits(&actual),rect_bits(&expect),"current-frame exact silhouette bits");
        assert_eq!(input_mask::native_rects(rect,&actual,&[],false,2.),input_mask::native_rects(rect,&expect,&[],false,2.));
        state.advance(16);
    }
    assert!(direct>=8,"expected actual unexpanded deferred mask path");assert_eq!(direct,deferred_after);
    if std::env::var("ANI_EXPECT_LAZY_SOURCE").as_deref()==Ok("1"){assert!(lazy>=8,"expected actual lazy source skip");}
    if native{assert_eq!(unsafe{IsWindowVisible(window.as_ref().unwrap().0)},0);unsafe{renderer.clear();}assert_eq!(native_compared,21);}
    println!("R39_DIRECT_SILHOUETTE native={native} exact_rects=24 direct={direct} lazy={lazy} deferred_after_mask={deferred_after} native_compared={native_compared} rgba_repeat_and_direct={pixels:?}");
}
#[test]
#[ignore="explicit local fixture CPU-only direct silhouette parity"]
fn exact_direct_silhouette_cpu(){run_direct_silhouette_fixture(false);}
#[test]
#[ignore="explicit local fixture actual native tiny hidden direct silhouette parity"]
fn exact_direct_silhouette_native(){run_direct_silhouette_fixture(true);}

// Model owner/topology and cached-deferred source must not cross a model
// selection. Two explicit authorized local fixtures, CPU-only, no GUI.
#[test]
#[ignore="explicit pair of local CPU-only model switch fixtures"]
fn exact_lazy_source_model_switch(){
    use super::super::scene::lazy_source as source;
    struct ResetSource;
    impl Drop for ResetSource{fn drop(&mut self){source::test_enable(None);}}
    let _reset_source=ResetSource;
    let _reset=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let ctx=egui::Context::default();ctx.set_pixels_per_point(2.);
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));let size=[1800,1880];
    let path_a=std::env::var("ANI_LAZY_PROBE_ASSET").expect("first explicit fixture");
    let path_b=std::env::var("ANI_LAZY_PROBE_ASSET_2").expect("second explicit fixture");
    let mut a=Rig::open_for_window(std::path::Path::new(&path_a),true).unwrap();a.upload(&ctx).unwrap();
    let mut b=Rig::open_for_window(std::path::Path::new(&path_b),true).unwrap();b.upload(&ctx).unwrap();
    let renderer=Arc::new(Renderer::new());
    let mut state=Companion::default();
    let(mut old,mut new)=(FrameCache::default(),FrameCache::default());
    let(mut so,mut sn)=(super::super::nylon::Simulator::default(),super::super::nylon::Simulator::default());
    let(mut exact,mut sizes)=(0,Vec::new());
    set_deferred_projection_test_flag(Some(true));
    for (phase,rig) in [&a,&b,&a].into_iter().enumerate(){
        old.invalidate();new.invalidate();
        so=super::super::nylon::Simulator::default();sn=super::super::nylon::Simulator::default();
        let assets=rig.fragments.as_ref().unwrap();
        // Initialize this rig's own immutable GPU owner without any GPU.
        rig.frame_motion(None,&state,None,None);
        super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);
        for k in 0..6{
            let mut view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
            view.center.x+=0.1*k as f32;
            source::test_enable(Some(false));
            let (x,_,_)=old.prepare_nylon(rig,&state,None,None,None,view,None,Some(&mut so));
            source::test_enable(Some(true));
            let (y,_,_)=new.prepare_nylon(rig,&state,None,None,None,view,None,Some(&mut sn));
            if k==0{assert!(!y.model.lazy_source.test_state().0,"new owner incorrectly reused source");sizes.push(y.model.face_count());}
            let paint=|p:&Prepared|draw(&ctx,p,&renderer,assets,None,view,rect,size,(phase*6+k)as f64/60.);
            paint(x);paint(y);
            {
                let gx=x.geometry.borrow();let gy=y.geometry.borrow();gx.as_ref().unwrap().2.assert_lazy_projection_exact(&gy.as_ref().unwrap().2);
            }
            assert_eq!(x.pick(rig,Some(rect.center()),view),y.pick(rig,Some(rect.center()),view));
            assert_eq!(x.input_region(rect,rig),y.input_region(rect,rig));
            equal_faces(x.faces(),y.faces());exact+=1;state.advance(16);
        }
    }
    assert_eq!(exact,18);assert_ne!(sizes[0],sizes[1]);assert_eq!(sizes[0],sizes[2]);
    println!("R35_MODEL_SWITCH exact={exact} source_counts={sizes:?}");
}

// R36 test-only direct finalized local slice vs authored referenced-slot
// snapshot cost. Every copied corner is checked against existing source.
#[test]
#[ignore="explicit local fixture CPU-only referenced-slot census"]
fn exact_referenced_slot_census_cpu(){
    use super::super::{rig::referenced_slot_census as census,scene::lazy_source as source};
    struct ResetCensus;
    impl Drop for ResetCensus{fn drop(&mut self){census::enable(false);source::test_enable(None);}}
    let _c=ResetCensus;let _reset=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let ctx=egui::Context::default();ctx.set_pixels_per_point(2.);
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));let size=[1800,1880];
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();rig.upload(&ctx).unwrap();
    let assets=rig.fragments.as_ref().unwrap();let renderer=Arc::new(Renderer::new());
    let mut state=Companion::default();let hand=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(hand).expect("humanoid hand");
    super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);
    source::test_enable(Some(false));set_deferred_projection_test_flag(Some(true));
    let mut cache=FrameCache::default();let mut sim=super::super::nylon::Simulator::default();
    let(mut exact,mut full,mut warm,mut corners)=(0usize,0usize,0usize,0usize);
    for k in 0..48{
        if k==16{state.press(hand).unwrap();}
        if k==32{state.release().unwrap();state.press(Target::Torso).unwrap();}
        let phase=if k<16{"rest"}else if k<32{"hold"}else{"torso"};
        let reach=(k>=16&&k<32).then(||(hand,origin+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)));
        let mut view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        view.center.x+=0.1*k as f32;
        let pointer=if k%6==4{Some(rect.center())}else{None};
        census::enable(true);
        let (p,_,_)=cache.prepare_nylon(&rig,&state,None,reach,None,view,pointer,Some(&mut sim));
        let s=census::take().expect("rebuilt current source pose");
        assert_eq!(s.total,p.model.face_count());
        assert_eq!(s.checked_corners,s.unindexed_rows*3);
        draw(&ctx,p,&renderer,assets,None,view,rect,size,(k+4)as f64/60.);
        let warm_now=p.deferred_test_state().2;
        if warm_now{warm+=1;}
        if s.eligible==s.total && s.total>0{full+=1;}
        corners+=s.checked_corners;exact+=1;
        println!("R36_SLOT_FRAME phase={phase} k={k} warm={warm_now} total={} eligible={} unindexed_rows={} runs={} full_points={} slot_points={} full_bytes={} slot_bytes={} full_ns={} slot_ns={} exact_corners={} reasons={:?}",
            s.total,s.eligible,s.unindexed_rows,s.runs,s.full_points,s.slot_points,s.full_points*12,s.slot_points*12,s.full_ns,s.slot_ns,s.checked_corners,s.failures);
        state.advance(16);
    }
    assert_eq!(exact,48);
    println!("R36_SLOT_CENSUS exact={exact} fully_eligible={full} warm={warm} exact_corners={corners}");
}

// R36 uses the complete R35 source/ground/pick/mask/geometry oracle, but
// now insists on exact referenced-slot backing in the candidate arm.
fn with_referenced_slots(f:impl FnOnce()){
    use super::super::scene::lazy_source as source;
    struct Reset;
    impl Drop for Reset{fn drop(&mut self){source::test_referenced(None);source::test_adaptive(None);source::test_geometry_stage(None);}}
    let _reset=Reset;source::test_referenced(Some(true));source::test_adaptive(Some(false));source::test_geometry_stage(Some(0));f();
}
#[test]
#[ignore="explicit local fixture CPU-only referenced-slot source parity"]
fn exact_referenced_slots_cpu(){with_referenced_slots(||run_lazy_source(false));}
#[test]
#[ignore="explicit local fixture actual native tiny hidden referenced-slot parity"]
fn exact_referenced_slots_native(){with_referenced_slots(||run_lazy_source(true));}
#[test]
#[ignore="explicit pair of local CPU-only referenced-slot model switch fixtures"]
fn exact_referenced_slots_model_switch(){with_referenced_slots(exact_lazy_source_model_switch);}


// R37-only isolated same-pose geometry trial. No eframe/window/GPU paint in
// this test; each arm executes the same actual Geometry warm constructor and
// keeps its own FrameCache and simulator. Rotate arm order each pose to
// bracket scheduling/cache bias. Timings are geometry CPU, NOT FPS.
fn r37_timed_geometry(frame:&Prepared,assets:&Arc<super::super::surface_gl::Assets>,view:View,rect:Rect)->(u64,bool){
    use super::super::surface_gl::Geometry;
    let lighting=crate::profile::LightingSettings::default();
    assert!(frame.geometry.borrow().is_none(),"test requires a fresh pose");
    let previous=frame.reusable.take();
    let t=std::time::Instant::now();
    let (geo,warm)=if matches!(&frame.projection,Projection::Deferred{view:original,..} if *original==view){
        match Geometry::try_warm_gpu_without_projection(&frame.model,assets,view,rect,lighting,previous){
            Ok(g)=>(g,true),
            Err(previous)=>(Geometry::with_buffers(&frame.model,frame.faces(),assets,view,rect,lighting,previous),false),
        }
    }else{(Geometry::with_buffers(&frame.model,frame.faces(),assets,view,rect,lighting,previous),false)};
    let elapsed=t.elapsed().as_nanos()as u64;
    *frame.geometry.borrow_mut()=Some((lighting,rect,Arc::new(geo)));
    (elapsed,warm)
}
struct R37Reset;
impl Drop for R37Reset{fn drop(&mut self){
    use super::super::scene::lazy_source as s;
    s::test_enable(None);s::test_referenced(None);s::test_adaptive(None);s::test_geometry_stage(None);s::test_seated(None);s::test_full_seated(None);
}}
#[test]
#[ignore="explicit local fixture CPU-only R37 staged same-pose geometry microbench"]
fn exact_r37_staged_geometry_cpu(){
    use super::super::scene::lazy_source as source;
    use source::CopyMode;
    let _reset=R37Reset;
    let _gpu=Reset(super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed));
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let ctx=egui::Context::default();ctx.set_pixels_per_point(2.);
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();rig.upload(&ctx).unwrap();
    let assets=rig.fragments.as_ref().unwrap();
    let mut state=Companion::default();let hand=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(hand).expect("ordinary hand anchor");
    super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);
    source::test_enable(Some(true));source::test_referenced(Some(true));
    set_deferred_projection_test_flag(Some(true));
    // Arm0 original R36 always referenced; arm1 adaptive stage0; arms2..4
    // adaptive stages1..3 cumulatively. Only one tag/slot/rotation stage differs.
    let mut caches:[FrameCache;5]=std::array::from_fn(|_|FrameCache::default());
    let mut sims:[super::super::nylon::Simulator;5]=std::array::from_fn(|_|super::super::nylon::Simulator::default());
    let mut samples:[[Vec<u64>;5];3]=std::array::from_fn(|_|std::array::from_fn(|_|Vec::new()));
    let mut full=[0usize;5];let mut refs=[0usize;5];let mut disabled=[0usize;5];
    let mut exact=0;
    for k in 0..48{
        if k==16{state.press(hand).unwrap();}
        if k==32{state.release().unwrap();state.press(Target::Torso).unwrap();}
        let reach=(k>=16&&k<32).then(||(hand,origin+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)));
        let mut view=View::for_state(rect,state.distance_scale()*(1.0+0.02*(k as f32*0.23).sin()),&state,rig.turn_pivot(&state));
        view.center.x+=0.1*k as f32;
        if k>=32{view.add_yaw(0.25*(k as f32*0.13).sin());}
        let ptr=if k%6==4{Some(rect.center())}else{None};
        if k==24{for c in &mut caches{c.invalidate();}}
        let mut times=[0u64;5];let mut modes=[CopyMode::Disabled;5];let mut warm=[false;5];let mut copies=[0usize;5];
        for j in 0..5{
            let arm:usize=(j+k)%5;
            source::test_adaptive(Some(arm>0));source::test_geometry_stage(Some(arm.saturating_sub(1)as u8));
            let(p,_,_)=caches[arm].prepare_nylon(&rig,&state,None,reach,None,view,ptr,Some(&mut sims[arm]));
            let(mode,stage)=p.model.lazy_source.test_mode();modes[arm]=mode;
            let before=p.model.lazy_source.test_state();copies[arm]=before.2;
            match mode{CopyMode::Disabled=>disabled[arm]+=1,CopyMode::Full=>{full[arm]+=1;assert_eq!(stage,0);assert!(copies[arm]<=source::COPY_LIMIT)},CopyMode::Referenced=>{refs[arm]+=1;assert_eq!(stage,arm.saturating_sub(1)as u8);assert!(copies[arm]<=source::REFERENCED_COPY_LIMIT)}}
            (times[arm],warm[arm])=r37_timed_geometry(p,assets,view,rect);
            if warm[arm]&&before.0{assert!(!p.model.lazy_source.test_state().1,"geometry stage materialized source rows");}
        }
        // All adaptive arms must retain identical eligibility and snapshots.
        for j in 2..5{assert_eq!(modes[1],modes[j]);assert_eq!(copies[1],copies[j]);assert_eq!(warm[1],warm[j]);}
        {
            let a=caches[0].prev.as_ref().unwrap();let ga=a.geometry.borrow();let af=a.model.faces();
            for b in caches[1..].iter().map(|c|c.prev.as_ref().unwrap()){
                let gb=b.geometry.borrow();ga.as_ref().unwrap().2.assert_lazy_projection_exact(&gb.as_ref().unwrap().2);
                assert_eq!(a.model.soles.map(|x|x.map(f32::to_bits)),b.model.soles.map(|x|x.map(f32::to_bits)));
                assert_eq!(af.len(),b.model.face_count());
                for(x,y)in af.iter().zip(b.model.faces()){
                    assert_eq!(x.vertices.map(|p|p.to_array().map(f32::to_bits)),y.vertices.map(|p|p.to_array().map(f32::to_bits)));
                    assert_eq!((x.color,x.target),(y.color,y.target));
                }
            }
        }
        // Compare only exact matched actual warm source/no-projection cases;
        // report all frames for independent accounting, never cherry-pick.
        if warm.iter().all(|&x|x)&&modes.iter().all(|&x|x!=CopyMode::Disabled){
            for j in 0..5{samples[k/16][j].push(times[j]);}
        }
        println!("R37_GEOM_FRAME k={k} phase={} mode={modes:?} warm={warm:?} bytes={copies:?} ns={times:?}",["rest","hold","torso"][k/16]);
        exact+=1;state.advance(16);
    }
    assert_eq!(exact,48);
    assert_eq!(full[0],0);assert_eq!(refs[0]+disabled[0],48);
    for j in 2..5{assert_eq!((full[1],refs[1],disabled[1]),(full[j],refs[j],disabled[j]));}
    for (phase,row) in samples.iter_mut().enumerate(){
        let n=row[0].len();assert!(n>0,"no matched warm geometry cases");
        let mut p50=[0;5];let mut p95=[0;5];
        for(j,v) in row.iter_mut().enumerate(){assert_eq!(n,v.len());v.sort_unstable();p50[j]=v[(n-1)/2];p95[j]=v[(95*n).div_ceil(100).saturating_sub(1)];}
        println!("R37_GEOM_PHASE phase={} n={n} p50_ns={p50:?} p95_ns={p95:?}",["rest","hold","torso"][phase]);
    }
    println!("R37_GEOM_EXACT poses={exact} full={full:?} referenced={refs:?} disabled={disabled:?}");
}
fn with_r37(f:impl FnOnce()){
    use super::super::scene::lazy_source as source;
    let _reset=R37Reset;
    source::test_referenced(Some(true));source::test_adaptive(Some(true));
    let stage=std::env::var("ANI_R37_TEST_STAGE").ok().and_then(|v|v.parse::<u8>().ok()).filter(|&v|v<=3).unwrap_or(3);
    source::test_geometry_stage(Some(stage));f();
}
#[test]
#[ignore="explicit fixture R37 adaptive/staged exact source, masks and picks"]
fn exact_r37_cpu(){with_r37(||run_lazy_source(false));}
#[test]
#[ignore="explicit fixture R37 adaptive/staged actual native tiny correctness"]
fn exact_r37_native(){with_r37(||run_lazy_source(true));}
#[test]
#[ignore="explicit pair of local CPU-only R37 model switch fixtures"]
fn exact_r37_model_switch(){with_r37(exact_lazy_source_model_switch);}

#[test]
#[ignore="explicit local fixture CPU-only current seated-pose source/support parity"]
fn exact_lazy_seated_source_cpu(){with_referenced_slots(||run_lazy_source_sequence(false,true,false));}
#[test]
#[ignore="explicit local fixture actual native hidden current seat-pose source/support parity"]
fn exact_lazy_seated_source_native(){with_referenced_slots(||run_lazy_source_sequence(true,true,false));}

#[test]
#[ignore="explicit local fixture CPU-only exact generic whole-copy budget seated route"]
fn exact_lazy_seated_full_only_cpu(){with_referenced_slots(||run_lazy_source_sequence(false,true,true));}
#[test]
#[ignore="explicit local fixture actual native hidden whole-copy budget seated route"]
fn exact_lazy_seated_full_only_native(){with_referenced_slots(||run_lazy_source_sequence(true,true,true));}

// R41 merge proof: both arms use R37 adaptive geometry stage1 (the only
// candidate stage with independent measured merit), then differ in genuine
// R38 seat permission and optional R40 cap. Old R36 isolated wrappers keep
// explicit adaptive OFF and stage0. No stage2/3 promoted by this wrapper.
fn with_r41_stage1(f:impl FnOnce()){
    use super::super::scene::lazy_source as source;
    let _reset=R37Reset;
    source::test_referenced(Some(true));source::test_adaptive(Some(true));source::test_geometry_stage(Some(1));f();
}
#[test]
#[ignore="explicit real R41 combined adaptive stage1 and exact cheap-only seat CPU parity"]
fn exact_r41_combined_seat_cpu(){with_r41_stage1(||run_lazy_source_sequence(false,true,true));}
#[test]
#[ignore="explicit real R41 combined adaptive stage1 and exact cheap-only seat native hidden parity"]
fn exact_r41_combined_seat_native(){with_r41_stage1(||run_lazy_source_sequence(true,true,true));}
#[test]
#[ignore="explicit real R41 optional broad referenced seated stage1 CPU parity"]
fn exact_r41_adaptive_broad_seat_cpu(){with_r41_stage1(||run_lazy_source_sequence(false,true,false));}
#[test]
#[ignore="explicit real R41 optional broad referenced seated stage1 native hidden parity"]
fn exact_r41_adaptive_broad_seat_native(){with_r41_stage1(||run_lazy_source_sequence(true,true,false));}
