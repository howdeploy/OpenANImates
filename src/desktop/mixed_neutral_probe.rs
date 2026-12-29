//! R46 independent current-frame state-owned mixed queue vs exact R44.
//! Same neutral fixed-frame fixture design and exhaustive R43 state proof.
//! Explicit authorized local paths; ignored headless only, no visual output.
use super::*;
use crate::openani::Pose as LivePose;
use super::super::{scene::View,input_mask,skirt::{Simulation,Wind}};
use std::{cell::RefCell,sync::atomic::Ordering};
use super::super::skirt::mixed_neutral;
#[derive(Default,Debug,PartialEq,Eq)]
struct Seen{plan:Option<(usize,Vec<(usize,bool)>)>,original:Vec<usize>,extra:Vec<usize>,late:Vec<usize>}
thread_local!{
    static TRACK:RefCell<Option<Seen>>=const{RefCell::new(None)};
}
pub(super) fn plan(workers:usize,plan:&[(usize,bool,usize,usize)]){
    TRACK.with(|t|if let Some(v)=&mut *t.borrow_mut(){v.plan=Some((workers,plan.iter().map(|x|(x.0,x.1)).collect()));});
}
pub(super) fn group(id:usize,prefill:bool,extra:bool){
    TRACK.with(|t|if let Some(v)=&mut *t.borrow_mut(){if extra{v.extra.push(id)}else if prefill{v.original.push(id)}else{v.late.push(id)}});
}
fn observed<T>(on:bool,f:impl FnOnce()->T)->(T,Seen){
    struct Reset;impl Drop for Reset{fn drop(&mut self){TRACK.with(|t|{t.borrow_mut().take();});}}
    TRACK.with(|t|{assert!(t.borrow_mut().replace(Seen::default()).is_none());});let _reset=Reset;
    let value=mixed_neutral::with_requested(on,f);let events=TRACK.with(|t|t.borrow_mut().take()).unwrap();(value,events)
}
fn v(a:Vec3)->[u32;3]{a.to_array().map(f32::to_bits)}
fn p(a:egui::Pos2)->[u32;2]{[a.x.to_bits(),a.y.to_bits()]}
fn rect(a:egui::Rect)->[[u32;2];2]{[p(a.min),p(a.max)]}
fn compare_model(a:&Model,b:&Model,static_owner:bool){
    super::garment_parallel_probe::model(a,b);
    assert_eq!(v(a.turn_pivot),v(b.turn_pivot));assert_eq!(a.blush.to_bits(),b.blush.to_bits());
    assert_eq!(a.metre.to_bits(),b.metre.to_bits());assert_eq!(a.hide_shadow,b.hide_shadow);assert_eq!(a.dancing,b.dancing);
    assert_eq!(a.hair_dye_from.map(|a|a.map(f32::to_bits)),b.hair_dye_from.map(|a|a.map(f32::to_bits)));
    assert_eq!(a.hair_dye.map(|a|a.map(f32::to_bits)),b.hair_dye.map(|a|a.map(f32::to_bits)));assert_eq!(a.hair_dye_mix.to_bits(),b.hair_dye_mix.to_bits());
    assert_eq!(a.single_page,b.single_page);assert_eq!(a.spray_base.map(v),b.spray_base.map(v));assert_eq!(a.censor.map(|a|a.map(v)),b.censor.map(|a|a.map(v)));
    assert_eq!(a.censor_sizes.map(|a|a.map(|x|x.map(f32::to_bits))),b.censor_sizes.map(|a|a.map(|x|x.map(f32::to_bits))));
    assert!(a.launch_window.is_none()&&b.launch_window.is_none()&&a.notebook.is_none()&&b.notebook.is_none()&&a.can.is_none()&&b.can.is_none(),"fixture must stay neutral");
    let ground=|x:Option<(Vec3,f32)>|x.map(|(p,y)|(v(p),y.to_bits()));
    assert_eq!(ground(a.ground),ground(b.ground));assert_eq!(a.ledge_support.map(v),b.ledge_support.map(v));
    assert_eq!(a.face_topology_epoch.is_some(),b.face_topology_epoch.is_some());assert_eq!(a.face_meta_cached,b.face_meta_cached);assert_eq!(a.face_meta_reused,b.face_meta_reused);
    assert_eq!(a.lighting.len(),b.lighting.len());for (x,y) in a.lighting.iter().zip(&b.lighting){match(x,y){
        (None,None)=>{},(Some(x),Some(y))=>{assert_eq!((x.part,x.triangle),(y.part,y.triangle));assert_eq!(v(x.normal),v(y.normal));assert_eq!(x.blend.map(|a|a.map(v)),y.blend.map(|a|a.map(v)));},_=>panic!("lighting optional mismatch")}}
    match (&a.gpu_skin,&b.gpu_skin){(None,None)=>{},(Some(a),Some(b))=>{
        assert_eq!(a.primitives,b.primitives);assert_eq!(a.eligible,b.eligible);assert_eq!(a.skip_normals,b.skip_normals);assert_eq!(a.table,b.table);assert_eq!(a.center.map(f32::to_bits),b.center.map(f32::to_bits));
        assert!(a.dynamic.len()==b.dynamic.len()&&a.dynamic.iter().zip(&b.dynamic).all(|(a,b)|a.map(f32::to_bits)==b.map(f32::to_bits)),"dynamic GPU correction payload differs");
        assert_eq!(a.owner.bones,b.owner.bones);assert_eq!(a.owner.parts.len(),b.owner.parts.len());assert_eq!(a.owner.sections.len(),b.owner.sections.len());
        if static_owner{
            assert!(a.owner.texels.len()==b.owner.texels.len()&&a.owner.texels.iter().zip(&b.owner.texels).all(|(a,b)|a.map(f32::to_bits)==b.map(f32::to_bits)),"static GPU owner texels differ");
            for(x,y)in a.owner.parts.iter().zip(&b.owner.parts){assert_eq!((&x.ids,x.node,x.weight_base,x.count),(&y.ids,y.node,y.weight_base,y.count));}
            for((x,i),(y,j))in a.owner.sections.iter().zip(&b.owner.sections){assert_eq!(i,j);assert_eq!(x.vertices,y.vertices);assert_eq!(x.slot,y.slot);}
        }
    },_=>panic!("GPU correction optional mismatch")}
}
fn projected_and_mask(a:&Model,b:&Model,ra:&Rig,rb:&Rig,state:&Companion){
    let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(900.,940.));
    let va=View::for_state(screen,state.distance_scale(),state,ra.turn_pivot(state));let vb=View::for_state(screen,state.distance_scale(),state,rb.turn_pivot(state));
    let (a_p,b_p)=(va.project_gl(a),vb.project_gl(b));assert_eq!(a_p.len(),b_p.len());
    for (x,y) in a_p.iter().zip(&b_p){assert_eq!(x.0.to_bits(),y.0.to_bits());assert_eq!(x.1.map(p),y.1.map(p));assert_eq!((x.2,x.3),(y.2,y.3));match(x.4,y.4){(None,None)=>{},(Some(x),Some(y))=>{assert_eq!((x.source,x.gloss,x.texture),(y.source,y.gloss,y.texture));assert_eq!(x.uv.map(p),y.uv.map(p));},_=>panic!("projected optional mismatch")}}
    let x=input_mask::silhouette(screen,&a_p,a,Some(ra),&[]);let y=input_mask::silhouette(screen,&b_p,b,Some(rb),&[]);
    assert_eq!(x.len(),y.len());assert!(x.iter().zip(y.iter()).all(|(a,b)|rect(*a)==rect(*b)),"input mask differs");
}
fn motion(t:u64,k:usize)->Arc<LivePose>{
    let f=k as f32*0.19;let wire=serde_json::json!({"type":"pose","time_ms":t,"rotations":{
        "spine":Quat::from_rotation_z(0.10*f.sin()).to_array(),"chest":Quat::from_rotation_y(0.13*f.cos()).to_array(),
        "head":Quat::from_rotation_y(0.18*(f*0.75).sin()).to_array(),"leftUpperArm":Quat::from_rotation_z(-0.15-0.09*f.sin()).to_array(),
        "rightUpperArm":Quat::from_rotation_z(0.15+0.07*f.cos()).to_array()}});
    Arc::new(LivePose::decode(&serde_json::to_vec(&wire).unwrap(),t).unwrap())
}
#[test]
#[ignore="requires explicit local dense fixture; only symmetric headless neutral R44/R46 A/B"]
fn actual_neutral_mixed_queue_exact(){
    let path=std::env::var_os("ANI_R46_NEUTRAL_ASSET").expect("explicit authorized local fixture");
    let expected=std::env::var("ANI_R46_EXPECT_MIXED").expect("positive (1) or unchanged fallback (0)")=="1";
    assert!(std::env::var("ANI_PARALLEL_GARMENT").map_or(true,|v|v=="auto"));assert!(!garment_jobs::hot_gate());assert!(std::env::var_os("ANI_GARMENT_COST_HINT").is_none());
    // Two independently loaded rigs and caches: no reuse warmed by the reference.
    let mut a=Rig::open_for_window(Path::new(&path),true).unwrap();let mut b=Rig::open_for_window(Path::new(&path),true).unwrap();
    a.headless_texture_ids=true;b.headless_texture_ids=true;assert!(!a.skirts.is_empty()&&!b.skirts.is_empty());
    let mut sa=Simulation::default();let mut sb=Simulation::default();let(mut na,mut nb)=(super::super::nylon::Simulator::default(),super::super::nylon::Simulator::default());
    let mut ma=Model::default();let mut mb=Model::default();let mut state=Companion::default();let mut changed_frames=0;let mut groups=0;let mut fallback=0;let mut original_prefill=0;let mut batch_frames=0;let mut reduced_frames=0;let mut max_lanes=0;let mut memo_parts_max=0;let mut memo_rows_max=0;let mut hot_frames=0;
    let validated=super::super::gpu_skin::VALIDATED.load(Ordering::Relaxed);let rejected=super::super::gpu_skin::REJECTED.load(Ordering::Relaxed);
    struct Restore(bool,bool);impl Drop for Restore{fn drop(&mut self){super::super::gpu_skin::VALIDATED.store(self.0,Ordering::Relaxed);super::super::gpu_skin::REJECTED.store(self.1,Ordering::Relaxed);}}let _restore=Restore(validated,rejected);
    for k in 0..36{
        // Fixed time and identical current immutable live pose; exercise zero
        // tick, normal ticks, hitch/reset, seat/unseat, and no-plan fallback.
        state.advance([16,17,0,33,16,50,16][k%7]);
        if k==9{use crate::ui::ledge::{LedgePose,LedgeStyle};state.ledge_style=Some(LedgeStyle{pose:LedgePose::CrossAnkles,mirrored:false,started_at:state.now()});state.ledge_seated=true;}if k==18{state.ledge_seated=false;}if k==22{sa.reset();sb.reset();}
        if matches!(k,5|23|29){
            // Actual idle FrameCache carries finite forward/radius/place
            // metadata while strength is exactly zero. Snapshot all its bits.
            let wind=Wind{place:Vec3::new(0.1,0.2,0.3),direction:Vec3::X,forward:Vec3::NEG_Z,radius:0.22,strength:0.,turbulence:0.2};
            sa.blow(wind,a.unscaled(Vec3::ZERO));sb.blow(wind,b.unscaled(Vec3::ZERO));
        }
        if k==24{state.advance(240);}if k==27{let wind=Wind{strength:0.1,..Wind::default()};sa.blow(wind,Vec3::ZERO);sb.blow(wind,Vec3::ZERO);}
        if k==30{let mut ph=sa.physics();ph.enabled=false;sa.set_physics(ph);sb.set_physics(ph);}if k==31{let mut ph=sa.physics();ph.enabled=true;sa.set_physics(ph);sb.set_physics(ph);}
        let current=motion(state.now(),k);a.live_pose=Some(current.clone());b.live_pose=Some(current);
        sa.begin(state.now());sb.begin(state.now());
        let prev_a=std::mem::take(&mut ma).recycle();let prev_b=std::mem::take(&mut mb).recycle();
        if k>0{super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);}
        let f_a=||a.evaluate_into(None,&state,None,None,None,false,Some(&mut na),Some(&mut sa),None,prev_a);
        let f_b=||b.evaluate_into(None,&state,None,None,None,false,Some(&mut nb),Some(&mut sb),None,prev_b);
        let no_plan=k==33;let queue=k!=34;let reduced=match k{7=>Some(0),14=>Some(1),20=>Some(2),_=>None};
        garment_jobs::take_lanes();garment_jobs::take_policy_trace();garment_jobs::take_queue_batches();
        let (x,ta)=observed(false,||garment_jobs::with_queue(queue,||if no_plan{garment_jobs::with_budget(0,f_a)}else{f_a()}));
        let old_policy=garment_jobs::take_policy_trace();let old_lanes=garment_jobs::take_lanes();let old_queue=garment_jobs::take_queue_batches();
        let (y,tb)=observed(k>0,||garment_jobs::with_queue(queue,||garment_jobs::with_mixed_spawn_limit(reduced,||if no_plan{garment_jobs::with_budget(0,f_b)}else{f_b()})));
        let new_policy=garment_jobs::take_policy_trace();let new_lanes=garment_jobs::take_lanes();let new_queue=garment_jobs::take_queue_batches();
        assert_eq!(old_policy,new_policy);assert!(old_lanes<=5&&new_lanes<=5);assert_eq!(old_queue,new_queue);max_lanes=max_lanes.max(new_lanes);
        if let Some(limit)=reduced.filter(|_|!tb.extra.is_empty()){assert!(new_lanes<=limit+1,"reduced-spawn inline drain exceeded cap");reduced_frames+=1;}
        let(memo_parts,memo_rows,memo_hot)=a.garment_fit.assert_job_queue_cache_exact(&b.garment_fit);
        memo_parts_max=memo_parts_max.max(memo_parts);memo_rows_max=memo_rows_max.max(memo_rows);hot_frames+=usize::from(memo_hot);
        assert_eq!(ta.plan,tb.plan,"material planner changed");assert_eq!(ta.original,tb.original,"already-required prefill changed");
        if tb.plan.is_some(){batch_frames+=1;}if !ta.original.is_empty(){original_prefill+=1;}
        if !tb.extra.is_empty(){assert!(ta.extra.is_empty());assert_eq!(ta.late,tb.extra,"late group authored order changed");assert!(tb.late.is_empty());changed_frames+=1;groups+=tb.extra.len();}
        else{assert_eq!(ta,tb,"unsupported path must remain original");fallback+=1;}
        if matches!(k,0|27|28|30|33|34){assert!(tb.extra.is_empty(),"explicit fallback unexpectedly moved group");}
        sa.assert_neutral_late_state_exact(&sb);compare_model(&x,&y,k==0);
        if matches!(k,0|15|23|35){projected_and_mask(&x,&y,&a,&b,&state);}
        ma=x;mb=y;
    }
    assert!(batch_frames>=8,"fixture must activate actual material batches");assert!(fallback>=6);
    if expected{assert!(changed_frames>=8&&groups>=8&&reduced_frames>=2,"fixture did not exercise enough actual mixed and reduced-spawn frames");}
    else{assert_eq!(changed_frames,0,"existing dependent fixture must remain R44");assert_eq!(reduced_frames,0);}
    println!("R46_MIXED_EXACT frames=36 batch_frames={batch_frames} mixed_frames={changed_frames} mixed_groups={groups} original_prefill_frames={original_prefill} fallback_frames={fallback} reduced_spawn_frames={reduced_frames} max_lanes={max_lanes} memo_parts_max={memo_parts_max} memo_rows_max={memo_rows_max} memo_hot_frames={hot_frames} simulation=exact geometry=exact projection_mask=exact gpu_inputs=exact cache_state=exact");
}
