//! Opt-in actual-model A/B, no visible GUI or system input. Both paths use independent simulations.
use super::{garment_jobs,Rig};
use super::super::{frame::FrameCache,input_mask,nylon::Simulator,scene::{self,Model,Surface,View}};
use crate::{Companion,Target};
use eframe::egui::{self,Pos2,Rect};
use glam::Vec3;
use std::path::Path;

fn v(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
fn p(v:Pos2)->[u32;2]{[v.x.to_bits(),v.y.to_bits()]}
fn surface(a:Option<Surface>,b:Option<Surface>){match(a,b){
    (None,None)=>{},(Some(a),Some(b))=>{assert_eq!(a.gloss,b.gloss);assert_eq!(a.source,b.source);assert_eq!(a.texture,b.texture);assert_eq!(a.uv.map(p),b.uv.map(p));},
    _=>panic!("surface presence changed"),}}
fn vertices(a:&[Vec3],b:&[Vec3]){assert_eq!(a.len(),b.len());for(x,y)in a.iter().zip(b){assert_eq!(v(*x),v(*y));}}
pub(super) fn model(a:&Model,b:&Model){
    vertices(&a.unique,&b.unique);assert_eq!(a.indexed,b.indexed);assert_eq!(a.face_count(),b.face_count());
    for (x,y) in a.faces().iter().zip(b.faces()){assert_eq!(x.vertices.map(v),y.vertices.map(v));assert_eq!(x.color,y.color);assert_eq!(x.target,y.target);}
    assert_eq!(a.surfaces.len(),b.surfaces.len());for(x,y)in a.surfaces.iter().zip(&b.surfaces){surface(*x,*y);}
    assert_eq!(a.draw_faces.len(),b.draw_faces.len());for(x,y)in a.draw_faces.iter().zip(&b.draw_faces){surface(*x,*y);}
    assert_eq!(a.fragment_faces.len(),b.fragment_faces.len());for(x,y)in a.fragment_faces.iter().zip(&b.fragment_faces){
        assert_eq!(x.part,y.part);assert_eq!(x.ids,y.ids);assert_eq!(x.blend.map(|a|a.map(v)),y.blend.map(|a|a.map(v)));assert_eq!(x.normals.map(v),y.normals.map(v));assert_eq!(x.double_sided,y.double_sided);assert_eq!(x.skin,y.skin);
    }
    #[cfg(ani_dx12)]assert!(a.face_runs==b.face_runs,"metadata run identity");
    assert_eq!(a.anchors.len(),b.anchors.len());for(x,y)in a.anchors.iter().zip(&b.anchors){assert_eq!(x.0,y.0);assert_eq!(v(x.1),v(y.1));}
    let foot=|x:Option<(Vec3,Vec3,f32)>|x.map(|(a,b,c)|(v(a),v(b),c.to_bits()));
    assert_eq!(a.feet.map(foot),b.feet.map(foot));assert_eq!(a.feet_ungestured.map(foot),b.feet_ungestured.map(foot));
    assert_eq!(a.soles.map(|x|x.map(f32::to_bits)),b.soles.map(|x|x.map(f32::to_bits)));
    assert_eq!(a.head_axes.map(|q|q.to_array().map(f32::to_bits)),b.head_axes.map(|q|q.to_array().map(f32::to_bits)));
    for i in 0..2{vertices(&a.equip_shell[i],&b.equip_shell[i]);}
    assert_eq!(a.shoe_sides,b.shoe_sides);assert_eq!(a.wearable_faces.len(),b.wearable_faces.len());assert!(a.wearable_faces.iter().all(|(i,k)|b.wearable_faces.get(i)==Some(k)));
    assert_eq!(a.grip_passthrough,b.grip_passthrough);
    assert_eq!(a.nylon_faces.len(),b.nylon_faces.len());for(i,x)in &a.nylon_faces{let y=&b.nylon_faces[i];assert_eq!(x.part,y.part);assert_eq!(x.source,y.source);assert_eq!(x.bary.map(v),y.bary.map(v));assert_eq!(x.mask_uv.map(|x|x.to_array().map(f32::to_bits)),y.mask_uv.map(|x|x.to_array().map(f32::to_bits)));}
    assert_eq!(a.nylon_masks.len(),b.nylon_masks.len());for(i,x)in &a.nylon_masks{let y=&b.nylon_masks[i];assert_eq!(x.size,y.size);assert_eq!(x.origin.to_array().map(f32::to_bits),y.origin.to_array().map(f32::to_bits));assert_eq!(x.texels_per_uv.to_array().map(f32::to_bits),y.texels_per_uv.to_array().map(f32::to_bits));assert_eq!(x.pixels,y.pixels);}
    assert_eq!(a.nylon_pose.len(),b.nylon_pose.len());for(i,x)in &a.nylon_pose{vertices(x,&b.nylon_pose[i]);}
}

#[test]
#[ignore="requires explicit local dense avatar; headless identical fixed-time trace"]
fn actual_dense_garment_parallel_exact_parity(){
    let path=std::env::var_os("ANI_GARMENT_PARITY_ASSET").expect("explicit VRM fixture");
    assert!(std::env::var_os("ANI_NO_GARMENT_CACHE").is_some(),"disable shared memo for independent A/B computations");
    let mut rig=Rig::open_for_window(Path::new(&path),true).unwrap();let ctx=egui::Context::default();rig.upload(&ctx).unwrap();
    let mut state=Companion::default();let target=Target::LeftHand;
    let origin=garment_jobs::with_budget(0,||rig.frame_motion(None,&state,None,None).anchor(target)).unwrap();
    let(mut serial,mut parallel)=(FrameCache::default(),FrameCache::default());let(mut nylon_a,mut nylon_b)=(Simulator::default(),Simulator::default());
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));let start=garment_jobs::batch_count();
    let workers=std::env::var("ANI_GARMENT_PARITY_WORKERS").ok().and_then(|v|v.parse::<usize>().ok()).unwrap_or(3);
    assert!((2..=5).contains(&workers));garment_jobs::take_lanes();
    for k in 0..16{
        if k==4{state.press(target).unwrap();}
        let reach=(k>=4).then(||(target,origin+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)));
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        let before=garment_jobs::batch_count();
        let (a,ha,_)=garment_jobs::with_budget(0,||serial.prepare_nylon(&rig,&state,None,reach,None,view,Some(rect.center()),Some(&mut nylon_a)));
        assert_eq!(before,garment_jobs::batch_count());
        let (b,hb,_)=garment_jobs::with_budget(workers,||parallel.prepare_nylon(&rig,&state,None,reach,None,view,Some(rect.center()),Some(&mut nylon_b)));
        model(&a.model,&b.model);assert_eq!(ha,hb);assert_eq!(a.masks,b.masks);assert_eq!(a.faces().len(),b.faces().len());
        for(x,y) in a.faces().iter().zip(b.faces()){assert_eq!(x.0.to_bits(),y.0.to_bits());assert_eq!(x.1.map(p),y.1.map(p));assert_eq!(x.2,y.2);assert_eq!(x.3,y.3);surface(x.4,y.4);}
        if k==0||k==15{
            assert_eq!(a.input_region(rect,&rig).as_ref(),b.input_region(rect,&rig).as_ref());
            for x in [350.,450.,550.]{for y in [250.,500.,800.]{let at=Pos2::new(x,y);assert_eq!(scene::hit_test(a.faces(),Some(at)),scene::hit_test(b.faces(),Some(at)));assert_eq!(input_mask::shoe_hit(a.faces(),&a.model,&rig,at,view),input_mask::shoe_hit(b.faces(),&b.model,&rig,at,view));}}
        }
        state.advance(16);
    }
    let batches=garment_jobs::batch_count()-start;assert!(batches>0,"fixture must activate real parallel material prep");
    let lanes=garment_jobs::take_lanes();assert!((2..=workers).contains(&lanes),"actual heavy job count must support parallelism");
    println!("actual fixed-time 16-frame geometry/metadata/mask/pick arrays exact, independent prepared batches={batches}; requested total workers={workers}, actual max lanes={lanes}");
}


#[test]
#[ignore="requires explicit local dense avatar; headless cached idle exact parity"]
fn actual_dense_garment_hot_cache_exact_parity(){
    let path=std::env::var_os("ANI_GARMENT_PARITY_ASSET").expect("explicit VRM fixture");
    assert!(std::env::var_os("ANI_NO_GARMENT_CACHE").is_none(),"hot-cache proof requires enabled memo");
    assert!(garment_jobs::hot_gate(),"enable ANI_GARMENT_HOT_GATE=1");
    let mut rig=Rig::open_for_window(Path::new(&path),true).unwrap();let ctx=egui::Context::default();rig.upload(&ctx).unwrap();
    let mut state=Companion::default();let(mut serial,mut hot)=(FrameCache::default(),FrameCache::default());let(mut nylon_a,mut nylon_b)=(Simulator::default(),Simulator::default());
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));let initial_hot=garment_jobs::hot_batch_count();
    // Same exact model/time/independent simulation histories. Serial intentionally
    // warms the immutable memo before the second evaluator; this is a correctness
    // proof, not an FPS comparison or a claim that every real frame will hit.
    for k in 0..16{
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        let (a,ha,_)=garment_jobs::with_budget(0,||serial.prepare_nylon(&rig,&state,None,None,None,view,Some(rect.center()),Some(&mut nylon_a)));
        let (b,hb,_)=garment_jobs::with_budget(3,||hot.prepare_nylon(&rig,&state,None,None,None,view,Some(rect.center()),Some(&mut nylon_b)));
        model(&a.model,&b.model);assert_eq!(ha,hb);assert_eq!(a.masks,b.masks);assert_eq!(a.faces().len(),b.faces().len());
        for(x,y) in a.faces().iter().zip(b.faces()){assert_eq!(x.0.to_bits(),y.0.to_bits());assert_eq!(x.1.map(p),y.1.map(p));assert_eq!(x.2,y.2);assert_eq!(x.3,y.3);surface(x.4,y.4);}
        if k==0||k==15{assert_eq!(a.input_region(rect,&rig).as_ref(),b.input_region(rect,&rig).as_ref());}
        state.advance(16);
    }
    let hits=garment_jobs::hot_batch_count()-initial_hot;assert!(hits>0,"fixture must activate exact hot shortcut");
    println!("actual fixed-time 16-frame cached geometry/metadata/mask/pick arrays exact, hot batches={hits}");
}


#[test]
#[ignore="requires explicit dense avatar and expected adaptive worker cap; headless exact cold-generation proof"]
fn actual_dense_garment_adaptive_policy_exact_parity(){
    let path=std::env::var_os("ANI_GARMENT_PARITY_ASSET").expect("explicit VRM fixture");
    let expected=std::env::var("ANI_GARMENT_AUTO_EXPECT").expect("expected cap supplied by fixture runner").parse::<usize>().unwrap();assert!([3,5].contains(&expected));
    assert!(std::env::var("ANI_PARALLEL_GARMENT").map_or(true,|v|v=="auto"));
    assert!(std::env::var_os("ANI_GARMENT_COST_HINT").is_none());assert!(std::env::var_os("ANI_NO_GARMENT_CACHE").is_none());
    assert!(!garment_jobs::hot_gate());
    let mut rig=Rig::open_for_window(Path::new(&path),true).unwrap();let ctx=egui::Context::default();rig.upload(&ctx).unwrap();
    let mut state=Companion::default();let target=Target::LeftHand;
    let origin=garment_jobs::with_budget(0,||rig.frame_motion(None,&state,None,None).anchor(target)).unwrap();
    let(mut auto,mut serial)=(FrameCache::default(),FrameCache::default());let(mut nylon_a,mut nylon_b)=(Simulator::default(),Simulator::default());
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));let(mut max_workers,mut promotions)=(0,0);
    garment_jobs::take_policy_trace();garment_jobs::take_lanes();
    for k in 0..24{
        if k==4{state.press(target).unwrap();}
        let reach=(k>=4).then(||(target,origin+Vec3::new(0.07,0.16+0.04*(k as f32*0.07).sin(),0.09)));
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        // Evaluate auto before the serial reference so only an actual freshly posed
        // current generation can be promoted. Both simulation histories remain independent.
        let (a,ha,_)=auto.prepare_nylon(&rig,&state,None,reach,None,view,Some(rect.center()),Some(&mut nylon_a));
        let (chosen,promoted)=garment_jobs::take_policy_trace();
        if k<4{assert!(chosen<=3&&promoted==0,"idle must remain conservative");}
        else{max_workers=max_workers.max(chosen);promotions+=promoted;}
        let (b,hb,_)=garment_jobs::with_budget(0,||serial.prepare_nylon(&rig,&state,None,reach,None,view,Some(rect.center()),Some(&mut nylon_b)));
        model(&a.model,&b.model);assert_eq!(ha,hb);assert_eq!(a.masks,b.masks);assert_eq!(a.faces().len(),b.faces().len());
        for(x,y) in a.faces().iter().zip(b.faces()){assert_eq!(x.0.to_bits(),y.0.to_bits());assert_eq!(x.1.map(p),y.1.map(p));assert_eq!(x.2,y.2);assert_eq!(x.3,y.3);surface(x.4,y.4);}
        if k==0||k==23{assert_eq!(a.input_region(rect,&rig).as_ref(),b.input_region(rect,&rig).as_ref());}
        state.advance(16);
    }
    let lanes=garment_jobs::take_lanes();assert_eq!(max_workers,expected,"adaptive maximum chosen differs from fixture expectation");
    assert_eq!(promotions>0,expected==5);assert!(lanes<=expected);
    println!("actual fixed-time adaptive idle/hold exact arrays; max workers={max_workers}, actual max lanes={lanes}, cold heavy promotions={promotions}");
}

#[cfg(ani_dx12)]
#[test]
#[ignore="requires explicit real dense avatar; headless same-cap cold material queue and exact cache-state parity"]
fn actual_dense_garment_whole_job_queue_exact_parity(){
    let path=std::env::var_os("ANI_GARMENT_PARITY_ASSET").expect("explicit VRM fixture");
    assert!(std::env::var("ANI_PARALLEL_GARMENT").map_or(true,|v|v=="auto"));
    assert!(std::env::var_os("ANI_GARMENT_COST_HINT").is_none());
    assert!(std::env::var_os("ANI_NO_GARMENT_CACHE").is_none());
    // Permit the real R41 rest memo setting in both arms. Distinct test
    // rigs must compare their admitted keys, budgets, signatures and results.
    assert!(std::env::var_os("ANI_VERIFY_REST_DELTA_MEMO").is_none());
    let memo_enabled=crate::ui::perf_enabled("ANI_GARMENT_REST_DELTA_MEMO");
    assert!(!garment_jobs::hot_gate());
    // Independent identical rig/cache/simulation histories. Separate egui
    // contexts preserve identical fixture-local texture IDs on both arms.
    let mut ra=Rig::open_for_window(Path::new(&path),true).unwrap();
    let mut rb=Rig::open_for_window(Path::new(&path),true).unwrap();
    let ca=egui::Context::default();let cb=egui::Context::default();ra.upload(&ca).unwrap();rb.upload(&cb).unwrap();
    let(mut fa,mut fb)=(FrameCache::default(),FrameCache::default());let(mut sa,mut sb)=(Simulator::default(),Simulator::default());
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));let mut state=Companion::default();
    let(mut selected,mut chosen_max,mut masks)=(0usize,0usize,0usize);
    let(mut memo_parts_max,mut memo_rows_max,mut memo_hot_frames)=(0usize,0usize,0usize);
    garment_jobs::take_queue_batches();garment_jobs::take_lanes();garment_jobs::take_policy_trace();
    for k in 0..32{
        if k==4{
            use crate::ui::ledge::{LedgePose,LedgeStyle};
            state.ledge_style=Some(LedgeStyle{pose:LedgePose::CrossAnkles,mirrored:false,started_at:state.now()});
            state.ledge_seated=true;
        }
        if k==22{state.ledge_seated=false;}
        let mut va=View::for_state(rect,state.distance_scale(),&state,ra.turn_pivot(&state));
        let mut vb=View::for_state(rect,state.distance_scale(),&state,rb.turn_pivot(&state));
        va.center.x+=0.1*k as f32;vb.center.x+=0.1*k as f32;
        assert!(va==vb,"current view differs between independent rigs");
        let(a,ha,_)=garment_jobs::with_queue(false,||fa.prepare_nylon(&ra,&state,None,None,None,va,Some(rect.center()),Some(&mut sa)));
        let old_policy=garment_jobs::take_policy_trace();let old_lanes=garment_jobs::take_lanes();assert_eq!(garment_jobs::take_queue_batches(),0);
        let(b,hb,_)=garment_jobs::with_queue(true,||fb.prepare_nylon(&rb,&state,None,None,None,vb,Some(rect.center()),Some(&mut sb)));
        let new_policy=garment_jobs::take_policy_trace();let new_lanes=garment_jobs::take_lanes();assert_eq!(old_policy,new_policy);
        assert!(old_lanes<=5&&new_lanes<=5);chosen_max=chosen_max.max(new_policy.0);
        selected+=garment_jobs::take_queue_batches();
        model(&a.model,&b.model);assert_eq!(ha,hb);assert_eq!(a.masks,b.masks);assert_eq!(a.faces().len(),b.faces().len());
        assert_eq!(a.model.ledge_support.map(v),b.model.ledge_support.map(v));
        assert_eq!(a.model.ground.map(|(p,y)|(v(p),y.to_bits())),b.model.ground.map(|(p,y)|(v(p),y.to_bits())));
        for(x,y) in a.faces().iter().zip(b.faces()){assert_eq!(x.0.to_bits(),y.0.to_bits());assert_eq!(x.1.map(p),y.1.map(p));assert_eq!(x.2,y.2);assert_eq!(x.3,y.3);surface(x.4,y.4);}
        // Exact per-part memo and torso identity-relative state from both
        // independent rigs, not an accidentally warmed second evaluator.
        let(memo_parts,memo_rows,memo_hot)=ra.garment_fit.assert_job_queue_cache_exact(&rb.garment_fit);
        memo_parts_max=memo_parts_max.max(memo_parts);memo_rows_max=memo_rows_max.max(memo_rows);
        memo_hot_frames+=memo_hot as usize;
        match (&a.model.gpu_skin,&b.model.gpu_skin){
            (None,None)=>{},(Some(x),Some(y))=>{
                assert_eq!(x.primitives,y.primitives);assert_eq!(x.eligible,y.eligible);assert_eq!(x.skip_normals,y.skip_normals);
                assert_eq!(x.table,y.table);assert_eq!(x.center.map(f32::to_bits),y.center.map(f32::to_bits));
                assert_eq!(x.dynamic.len(),y.dynamic.len());assert!(x.dynamic.iter().zip(&y.dynamic).all(|(&u,&v)|u.map(f32::to_bits)==v.map(f32::to_bits)));
                if k==0{
                    assert_eq!(x.owner.bones,y.owner.bones);assert_eq!(x.owner.sections.len(),y.owner.sections.len());
                    for ((u,ui),(v,vi)) in x.owner.sections.iter().zip(&y.owner.sections){assert_eq!(ui,vi);assert_eq!(u.vertices,v.vertices);assert_eq!(u.slot,v.slot);}
                    assert_eq!(x.owner.parts.len(),y.owner.parts.len());for(u,v)in x.owner.parts.iter().zip(&y.owner.parts){assert_eq!((&u.ids,u.node,u.weight_base,u.count),(&v.ids,v.node,v.weight_base,v.count));}
                    assert_eq!(x.owner.texels.len(),y.owner.texels.len());assert!(x.owner.texels.iter().zip(&y.owner.texels).all(|(&u,&v)|u.map(f32::to_bits)==v.map(f32::to_bits)));
                }
            },_=>panic!("GPU correction input presence changed"),
        }
        if k%4==0{
            assert_eq!(a.input_region(rect,&ra).as_ref(),b.input_region(rect,&rb).as_ref());masks+=1;
            for x in [350.,450.,550.]{for y in [250.,500.,800.]{let at=Pos2::new(x,y);assert_eq!(scene::hit_test(a.faces(),Some(at)),scene::hit_test(b.faces(),Some(at)));assert_eq!(input_mask::shoe_hit(a.faces(),&a.model,&ra,at,va),input_mask::shoe_hit(b.faces(),&b.model,&rb,at,vb));}}
        }
        state.advance(80);
    }
    if std::env::var("ANI_EXPECT_GARMENT_JOB_QUEUE").as_deref()==Ok("1"){assert!(selected>=4,"real cold queue did not activate");}
    if std::env::var("ANI_EXPECT_GARMENT_JOB_QUEUE").as_deref()==Ok("0"){assert_eq!(selected,0,"expected real legacy reservation/fallback");}
    println!("R44_QUEUE_EXACT poses=32 masks={masks} queue_batches={selected} max_workers={chosen_max} cache_state=exact gpu_inputs=exact rest_memo_enabled={memo_enabled} rest_memo_parts_max={memo_parts_max} rest_memo_rows_max={memo_rows_max} rest_memo_hot_frames={memo_hot_frames}");
}
