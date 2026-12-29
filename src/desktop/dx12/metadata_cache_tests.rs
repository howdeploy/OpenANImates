//! Opt-in exact integrated tests. Local fixtures remain on disk unchanged;
//! no native window, no rendering/export of their appearance.
use super::*;
use super::super::{frame::FrameCache,rig::Rig,nylon::Simulator,scene::{set_face_cache_test_flags,Surface}};
use crate::{Companion,Target};
use std::sync::atomic::Ordering;

struct TestReset { validated:bool }
impl Drop for TestReset {
    fn drop(&mut self){
        set_face_cache_test_flags(None);
        super::super::gpu_skin::VALIDATED.store(self.validated,Ordering::Relaxed);
    }
}
fn vb(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
fn uvb(v:egui::Pos2)->[u32;2]{[v.x.to_bits(),v.y.to_bits()]}
fn exact_floats(a:&[f32],b:&[f32],what:&str){
    assert_eq!(a.len(),b.len(),"{what} length");
    for (i,(a,b)) in a.iter().zip(b).enumerate(){
        assert_eq!(a.to_bits(),b.to_bits(),"{what} at {i}");
    }
}
fn ranges(g:&[Range])->Vec<(usize,i32,i32)>{g.iter().map(|r|(r.material,r.start,r.count)).collect()}
pub(super) fn exact_geometry(a:&Geometry,b:&Geometry){
    assert_eq!(a.indices,b.indices);
    exact_floats(&a.vertices,&b.vertices,"vertex stream");
    exact_floats(&a.camera_bounds,&b.camera_bounds,"camera bounds");
    exact_floats(&a.clip_scale,&b.clip_scale,"clip scale");
    exact_floats(&a.clip_offset,&b.clip_offset,"clip offset");
    exact_floats(&a.shadow_matrix.to_cols_array(),&b.shadow_matrix.to_cols_array(),"shadow matrix");
    assert_eq!(ranges(&a.solid),ranges(&b.solid));
    assert_eq!(ranges(&a.blend),ranges(&b.blend));
    assert_eq!(ranges(&a.shadow_blend),ranges(&b.shadow_blend));
    match (&a.catcher,&b.catcher){
        (Some(a),Some(b))=>{
            assert_eq!((a.start,a.count),(b.start,b.count));
            exact_floats(&a.wall,&b.wall,"wall");
            exact_floats(&a.floor,&b.floor,"floor");
            exact_floats(&a.unit,&b.unit,"unit");
            assert_eq!(a.span.to_bits(),b.span.to_bits());
            assert_eq!(a.metre.to_bits(),b.metre.to_bits());
            for i in 0..2{exact_floats(&a.contacts[i],&b.contacts[i],"contact shadow");}
        }
        (None,None)=>{}
        _=>panic!("catcher availability changed")
    }
}
fn exact_surface(a:Option<Surface>,b:Option<Surface>){
    match(a,b){
        (Some(a),Some(b))=>{
            assert_eq!((a.source,a.texture,a.gloss),(b.source,b.texture,b.gloss));
            assert_eq!(a.uv.map(uvb),b.uv.map(uvb));
        }
        (None,None)=>{}
        _=>panic!("surface availability changed")
    }
}
fn exact_model(a:&Model,b:&Model){
    assert_eq!(a.face_count(),b.face_count());
    for (i,(a,b)) in a.faces().iter().zip(b.faces()).enumerate(){
        assert_eq!(a.vertices.map(vb),b.vertices.map(vb),"face vertices {i}");
        assert_eq!((a.color,a.target),(b.color,b.target),"face hit {i}");
    }
    assert_eq!(a.indexed,b.indexed);
    assert_eq!(a.unique.len(),b.unique.len());
    for (a,b) in a.unique.iter().zip(&b.unique){assert_eq!(vb(*a),vb(*b));}
    assert_eq!(a.surfaces.len(),b.surfaces.len());
    for (&a,&b) in a.surfaces.iter().zip(&b.surfaces){exact_surface(a,b);}
    assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());
    for (a,b) in a.fragment_faces.iter().zip(&b.fragment_faces){
        assert_eq!((a.part,a.ids,a.double_sided,a.skin),(b.part,b.ids,b.double_sided,b.skin));
        assert_eq!(a.blend.map(|v|v.map(vb)),b.blend.map(|v|v.map(vb)));
        assert_eq!(a.normals.map(vb),b.normals.map(vb));
    }
    assert_eq!(a.shoe_sides,b.shoe_sides);
    assert_eq!(a.wearable_faces,b.wearable_faces);
    assert_eq!(a.grip_passthrough,b.grip_passthrough);
    assert_eq!(a.nylon_faces.len(),b.nylon_faces.len());
    for (i,a) in &a.nylon_faces{
        let b=&b.nylon_faces[i];
        assert_eq!((a.part,a.source),(b.part,b.source));
        assert_eq!(a.bary.map(vb),b.bary.map(vb));
        assert_eq!(a.mask_uv.map(|x|x.to_array().map(f32::to_bits)),b.mask_uv.map(|x|x.to_array().map(f32::to_bits)));
        
    }
    assert_eq!(a.nylon_masks.len(),b.nylon_masks.len());
    for (i,a) in &a.nylon_masks{
        let b=&b.nylon_masks[i];
        assert_eq!(a.size,b.size);
        assert_eq!(a.origin.to_array().map(f32::to_bits),b.origin.to_array().map(f32::to_bits));
        assert_eq!(a.texels_per_uv.to_array().map(f32::to_bits),b.texels_per_uv.to_array().map(f32::to_bits));
        assert_eq!(a.pixels,b.pixels);
    }
    assert_eq!(a.anchors.len(),b.anchors.len());
    for (a,b) in a.anchors.iter().zip(&b.anchors){assert_eq!((a.0,vb(a.1)),(b.0,vb(b.1)));}
}
fn exact_projected(a:&[Projected],b:&[Projected]){
    assert_eq!(a.len(),b.len());
    for (a,b) in a.iter().zip(b){
        assert_eq!(a.0.to_bits(),b.0.to_bits());
        assert_eq!(a.1.map(uvb),b.1.map(uvb));
        assert_eq!((a.2,a.3),(b.2,b.3));
        exact_surface(a.4,b.4);
    }
}
#[test]
#[ignore="explicit local fixture; CPU draw/pose/picking/damage A/B without opening any window"]
fn exact_metadata_and_mixed_bounds_probe(){
    let path=std::env::var("OPENANIMATES_METADATA_PROBE_ASSET").expect("explicit local fixture");
    let _reset=TestReset{validated:super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed)};
    set_face_cache_test_flags(Some(("0","0")));
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
    rig.upload(&egui::Context::default()).unwrap();
    let mut state=Companion::default();
    let target=Target::LeftHand;
    let origin=rig.frame_motion(None,&state,None,None).anchor(target).expect("humanoid left hand");
    // All geometry remains actual CPU-produced data. This only selects the
    // validated GPU packing branch so its buffers can be checked without a window.
    super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);
    state.press(target).unwrap();
    let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(900.,940.));
    let mut ca=FrameCache::default();let mut cb=FrameCache::default();
    let mut sa=Simulator::default();let mut sb=Simulator::default();
    let mut options=crate::profile::PhysicsSettings::default();options.stockings_tear=true;
    ca.set_physics(options);cb.set_physics(options);
    let mut ga:Option<Geometry>=None;let mut gb:Option<Geometry>=None;
    let mut reused=0usize;let mut mixed=0usize;let mut shoe_removed=false;
    let mut restored=false;let mut damage_requested=false;let mut damage_observed=false;
    let has_shoe=rig.wearable_status(&state,super::super::wardrobe_interaction::Kind::Footwear).1>0;
    let has_full_cloth=rig.has_nylon();
    for k in 0..12 {
        match k {
            4 if has_shoe=>{shoe_removed=rig.wear.acquire_shoe(0);assert!(shoe_removed);}
            5 if has_shoe=>{assert!(rig.wear.acquire_shoe(1));}
            6 if has_shoe=>{rig.wear.equip_shoe(0);rig.wear.equip_shoe(1);restored=true;}
            8 if has_full_cloth=>{
                let patch=Target::Stocking{left:true,row:3,col:5};
                rig.damage_nylon(&state,&mut sa,patch);
                rig.damage_nylon(&state,&mut sb,patch);
                assert!(sa.damaged() && sb.damaged(),"neutral cloth damage must be exercised");
                state.nylon_torn=true;damage_requested=true;
            }
            11 if has_full_cloth=>{sa.repair();sb.repair();state.nylon_torn=false;}
            _=>{}
        }
        let reach=Some((target,origin+Vec3::new(0.06,0.12+0.02*(k as f32*0.19).sin(),0.07)));
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        let assets=rig.fragments.as_ref().unwrap();
        set_face_cache_test_flags(Some(("0","0")));
        let (a,ha,_)=ca.prepare_nylon(&rig,&state,None,reach,None,view,Some(rect.center()),Some(&mut sa));
        ga=Some(Geometry::with_buffers(&a.model,a.faces(),assets,view,rect,Default::default(),ga.take()));
        set_face_cache_test_flags(Some(("1","1")));
        let (b,hb,_)=cb.prepare_nylon(&rig,&state,None,reach,None,view,Some(rect.center()),Some(&mut sb));
        gb=Some(Geometry::with_buffers(&b.model,b.faces(),assets,view,rect,Default::default(),gb.take()));
        assert_eq!(ha,hb);
        exact_model(&a.model,&b.model);
        exact_projected(a.faces(),b.faces());
        exact_geometry(ga.as_ref().unwrap(),gb.as_ref().unwrap());
        assert_eq!(a.input_region(rect,&rig).as_ref(),b.input_region(rect,&rig).as_ref());
        for j in 0..5{
            let Some(f)=a.faces().get(j*a.faces().len().saturating_sub(1)/4)else{continue;};
            let p=egui::Pos2::new((f.1[0].x+f.1[1].x+f.1[2].x)/3.,(f.1[0].y+f.1[1].y+f.1[2].y)/3.);
            let pick=|fr:&super::super::frame::Prepared|
                super::super::input_mask::pick(fr.faces(),&fr.model,&rig,Some(p),view);
            assert_eq!(pick(a),pick(b));
        }
        reused+=b.model.face_meta_reused;
        mixed+=usize::from(gb.as_ref().unwrap().mixed_bounds_reused);
        if k==4 && has_shoe{assert!(b.model.shoe_sides.values().all(|side|*side!=0));}
        if k==5 && has_shoe{assert!(b.model.shoe_sides.is_empty());}
        if k>=6 && has_shoe{assert!(b.model.shoe_sides.values().any(|side|*side==0));}
        damage_observed|=!b.model.nylon_masks.is_empty();
        state.advance(16);
    }
    assert!(reused>0,"test did not exercise retained authored maps");
    assert!(mixed>0,"test did not exercise reused mixed bound plan");
    if has_shoe{assert!(shoe_removed && restored);}
    if has_full_cloth{assert!(damage_requested && damage_observed,"test did not exercise real damage map");}
    println!("R15 exact metadata A/B 12 frames; retained source faces={reused}; bound-plan frames={mixed}; shoe transitions={shoe_removed}/{restored}; actual damage map={damage_observed}");
}
