//! Research-only lazy projection of exact hardware source-order faces.
//! No window, native renderer, textures exported, or modified VRM.
//! This intentionally does not change FrameCache, playback or hit behavior.
use super::*;
use super::super::{frame::FrameCache,scene::Surface,nylon::Simulator,surface_gl::Geometry};
use crate::{Companion,Pose};
use glam::{Vec3,Quat};
use std::time::Instant;

#[derive(Clone,Copy)]
struct Corner { xy:Pos2,z:f32 }
struct LazyProjection<'a>{
    model:&'a Model, view:View, rotation:Quat, screen:Vec<Corner>,
    // Conservative on-screen extent. None means no early rejection.
    bounds:Option<Rect>,
}
impl<'a> LazyProjection<'a>{
    fn new(model:&'a Model,view:View,mut screen:Vec<Corner>)->Option<Self>{
        // Only proven unlit fragment source order: project_into emits one
        // face per input including degenerate hardware fragments.
        if model.face_count()==0 || model.fragment_faces.len()!=model.face_count() ||
            model.surfaces.len()!=model.face_count() || model.indexed.len()!=model.face_count() ||
            model.gpu_skin.is_none(){return None;}
        let rotation=view.rot();
        let rotated=model.view_vertices(rotation);
        let point=|p:Vec3|Corner{xy:view.center+egui::vec2(p.x,-p.y)*view.scale,z:p.z};
        screen.clear();
        screen.extend(rotated.iter().copied().map(point));
        let mut bounds=Rect::NOTHING;let mut finite=true;
        let mut include=|c:Corner|{
            if !c.xy.x.is_finite()||!c.xy.y.is_finite(){finite=false;}else{bounds.extend_with(c.xy);}
        };
        // Include all unique source positions (unused points merely make
        // the cheap rejection more conservative). Include direct corners too.
        for &c in &screen{include(c);}
        for (i,ids) in model.indexed.iter().enumerate(){
            if ids[0]==u32::MAX{for v in model.face_vertices_at(i){include(point(rotation*v));}}
        }
        let bounds=finite.then_some(bounds);
        Some(Self{model,view,rotation,screen,bounds})
    }
    fn len(&self)->usize {self.model.face_count()}
    #[inline]
    fn corners(&self,i:usize)->[Corner;3]{
        let ids=self.model.indexed[i];
        if ids[0]!=u32::MAX {ids.map(|j|self.screen[j as usize])}
        else {self.model.face_vertices_at(i).map(|p|{
            let p=self.rotation*p;
            Corner{xy:self.view.center+egui::vec2(p.x,-p.y)*self.view.scale,z:p.z}
        })}
    }
    #[inline]
    fn detail(&self,i:usize,corners:[Corner;3])->Projected{
        let f=&self.model.faces()[i];
        let [a,b,c]=corners;
        (
            (a.z+b.z+c.z)*(1.0/3.0),
            corners.map(|p|p.xy),
            f.color,f.target,
            Some(Surface{source:i,gloss:[0;3],..self.model.surfaces[i].unwrap_or(Surface{
                source:i,gloss:[0;3],texture:None,uv:[egui::epaint::WHITE_UV;3],
            })})
        )
    }
    fn materialize(&self,mut out:Vec<Projected>)->Vec<Projected>{
        out.clear();out.reserve(self.len());
        for i in 0..self.len(){out.push(self.detail(i,self.corners(i)));}
        out
    }
    // Same exact front-face priority as nearest_face; coarse rejection only
    // skips reconstructing tuple/UV/target when XY bounds prove a miss.
    fn pick<'b>(&self,coverage:impl Fn(usize)->Option<&'b Coverage>,p:Pos2,eye:Vec3)
      ->Option<(Projected,f32)> {
        if self.bounds.is_some_and(|b|p.x<b.min.x||p.y<b.min.y||p.x>b.max.x||p.y>b.max.y){return None;}
        let model=self.model;
        let mut best=None;
        let mut hem=None;
        let mut best_solid_depth=f32::NEG_INFINITY;
        for i in (0..self.len()).rev(){
            if model.face_meta_at(i).0.a()==0{continue;}
            let cs=self.corners(i);
            let [a,b,c]=cs.map(|corner|corner.xy);
            if p.x<a.x.min(b.x).min(c.x)||p.y<a.y.min(b.y).min(c.y)||
                p.x>a.x.max(b.x).max(c.x)||p.y>a.y.max(b.y).max(c.y){continue;}
            let face=self.detail(i,cs);
            if culled(&face,model){continue;}
            let cross=|v:egui::Vec2,w:egui::Vec2| v.x*w.y-v.y*w.x;
            let ab=b-a;let ac=c-a;
            let det=cross(ab,ac);
            let s=cross(p-a,ac)/det;
            let t=cross(ab,p-a)/det;
            if !(s>=0.&&t>=0.&&s+t<=1.){continue;}
            if !cutout(&face,model,&coverage).is_none_or(|(map,[p,q,r],original)|
                map.visible(p+(q-p)*s+(r-p)*t,original)){continue;}
            if let Some(surface)=face.4{
                if let Some((nface,mask))=model.nylon_faces.get(&surface.source)
                    .and_then(|nf|model.nylon_masks.get(&nf.part).map(|m|(nf,m))){
                    let [p,q,r]=nface.mask_uv;
                    let uv=p+(q-p)*s+(r-p)*t;
                    if mask.cover(uv)<128{continue;}
                }
            }
            let depth=face.4.and_then(|surface|model.get_face(surface.source)).map_or(face.0,|f|{
                let [a,b,c]=f.vertices;
                eye.dot(a+(b-a)*s+(c-a)*t)
            });
            let skin=face.4.and_then(|s|model.fragment_faces.get(s.source)).is_some_and(|f|f.skin);
            let depth=depth-if skin{super::super::surface_gl::SKIN_DEPTH_BIAS}else{0.};
            if matches!(face.3,Some(crate::Target::Hem(_)))&&hem.is_none_or(|(_,old)|depth>old){
                hem=Some((face,depth));
            }
            let passthrough=face.4.is_some_and(|s|model.grip_passthrough.contains(&s.source));
            if !passthrough&&!matches!(face.3,Some(crate::Target::Hem(_)))&&depth>best_solid_depth{
                best_solid_depth=depth;
            }
            if best.is_none_or(|(_,old)|depth>old){best=Some((face,depth));}
        }
        if let (Some((face,depth)),Some((edge,edge_depth)))=(best,hem){
            if depth-edge_depth<0.05&&best_solid_depth<=edge_depth+1e-4&&
                face.4.is_some_and(|s|model.grip_passthrough.contains(&s.source)){
                return Some((edge,edge_depth));
            }
        }
        best
    }
    fn recycle(self)->Vec<Corner>{self.screen}
}
fn pos_bits(p:Pos2)->[u32;2]{[p.x.to_bits(),p.y.to_bits()]}
fn equal_face(a:&Projected,b:&Projected){
    assert_eq!(a.0.to_bits(),b.0.to_bits());
    assert_eq!(a.1.map(pos_bits),b.1.map(pos_bits));
    assert_eq!((a.2,a.3),(b.2,b.3));
    match(a.4,b.4){
        (Some(a),Some(b))=>{
            assert_eq!((a.source,a.gloss,a.texture),(b.source,b.gloss,b.texture));
            assert_eq!(a.uv.map(pos_bits),b.uv.map(pos_bits));
        }
        (None,None)=>{}
        _=>panic!("surface mismatch"),
    }
}
fn equal_hit(a:Option<(&Projected,f32)>,b:Option<(Projected,f32)>)->bool{
    match(a,b){
        (Some((a,d)),Some((b,e)))=>{
            equal_face(a,&b);assert_eq!(d.to_bits(),e.to_bits());true
        }
        (None,None)=>false,
        _=>panic!("lazy pick availability mismatch"),
    }
}
fn median(mut t:Vec<f64>)->f64{t.sort_by(f64::total_cmp);t[t.len()/2]}

#[test]
#[ignore="explicit local fixture CPU-only lazy projection research; no GUI/native GPU"]
fn exact_lazy_opaque_projection_probe(){
    use std::sync::atomic::Ordering;
    let path=std::env::var("ANI_LAZY_PROBE_ASSET").expect("explicit local fixture");
    let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
    rig.upload(&egui::Context::default()).unwrap();
    let mut state=Companion::default();
    let assets=rig.fragments.as_ref().unwrap();
    let rect=Rect::from_min_size(Pos2::ZERO,egui::vec2(900.,940.));
    let mut cache=FrameCache::default();
    let mut sim=Simulator::default();
    // Initialize the actual static GPU skin owner without rendering, then
    // select its previously verified layout branch just as metadata QA does.
    let warm=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
    let _=cache.prepare_nylon(&rig,&state,None,None,None,warm,None,Some(&mut sim));
    let old=super::super::gpu_skin::VALIDATED.swap(true,Ordering::Relaxed);
    struct Reset(bool);impl Drop for Reset{fn drop(&mut self){super::super::gpu_skin::VALIDATED.store(self.0,Ordering::Relaxed);}}
    let _reset=Reset(old);
    let mut eager=Vec::<Projected>::new();
    let mut screen=Vec::<Corner>::new();
    let mut expanded=Vec::<Projected>::new();
    let mut reference_geometry=None::<Geometry>;
    let mut lazy_geometry=None::<Geometry>;
    let mut samples=[Vec::<f64>::new(),Vec::new(),Vec::new(),Vec::new(),Vec::new(),Vec::new()];
    let(mut eligible,mut hit,mut misses,mut queries,mut compared_faces,mut masks)=(0usize,0usize,0usize,0usize,0usize,0usize);
    let mut high_mem=(0usize,0usize);
    let mut no_array_frames=0usize;
    let mut gpu_eligible=0usize;
    let mut layout_info=std::collections::BTreeMap::<[usize;8],usize>::new();
    let(mut ordinary_pack_ms,mut no_array_pack_ms)=(Vec::<f64>::new(),Vec::<f64>::new());
    for k in 0..24{
        let zoom=if k<12{1.}else{1.06+0.12*(k as f32*0.19).sin()};
        let mut view=View::new(rect,state.distance_scale()*zoom,Pose::Front);
        view.turn(&state,rig.turn_pivot(&state));
        if k>=12{view.add_yaw(0.39*(k as f32*0.22).sin());}
        let (fr,_,_)=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        let model=&fr.model;
        let eye=view.rot().inverse()*Vec3::Z;
        let mut lazy=None;
        let mut elapsed=[0.0;6];
        // Real source arrays, repeated warm build, alternating order; this is
        // a projection/pick microbenchmark, not total App or GPU throughput.
        for mode in if k%4==0||k%4==3{[0,1]}else{[1,0]}{
            let at=Instant::now();
            if mode==0{eager=view.project_into(model,false,false,std::mem::take(&mut eager));}
            else{lazy=LazyProjection::new(model,view,std::mem::take(&mut screen));}
            elapsed[mode]=at.elapsed().as_secs_f64()*1000.;
        }
        let lazy=lazy.expect("complete hardware row fixture");
        let p=rect.center()+egui::vec2(0.,-50.);
        let out=egui::pos2(-2000.,-2000.);
        for (index,point) in [p,out].into_iter().enumerate(){
            let at=Instant::now();
            let a=nearest_face(&eager,model,|i|rig.coverage(i),point,eye);
            elapsed[2+index*2]=at.elapsed().as_secs_f64()*1000.;
            let at=Instant::now();
            let b=lazy.pick(|i|rig.coverage(i),point,eye);
            elapsed[3+index*2]=at.elapsed().as_secs_f64()*1000.;
            if equal_hit(a,b){hit+=1;}else{misses+=1;} queries+=1;
        }
        for y in 1..6{for x in 1..6{
            let point=rect.min+egui::vec2(rect.width()*x as f32/6.,rect.height()*y as f32/6.);
            if equal_hit(nearest_face(&eager,model,|i|rig.coverage(i),point,eye),
                lazy.pick(|i|rig.coverage(i),point,eye)){hit+=1;}else{misses+=1;} queries+=1;
        }}
        expanded=lazy.materialize(expanded);
        assert_eq!(eager.len(),expanded.len());
        assert_eq!(eager.len(),fr.faces().len());
        for ((a,b),c) in eager.iter().zip(&expanded).zip(fr.faces()){
            equal_face(a,b);equal_face(a,c);compared_faces+=1;
        }
        let censor=view.censor_rects(model);
        assert_eq!(silhouette(rect,&eager,model,Some(&rig),&censor),
                   silhouette(rect,&expanded,model,Some(&rig),&censor));
        masks+=1;
        // Test the actual reference geometry pack with both streams, including
        // lights, bounds, textures, depth order, UVs and cached previous pack.
        super::super::gpu_skin::VALIDATED.store(true,Ordering::Relaxed);
        let mut pack_elapsed=[0.0;2];
        let mut without=false;
        for mode in if k%4==0||k%4==3{[0,1]}else{[1,0]}{
            let at=Instant::now();
            if mode==0 {
                reference_geometry=Some(Geometry::with_buffers(model,&eager,assets,view,rect,Default::default(),reference_geometry.take()));
            }else{
                lazy_geometry=Some(match Geometry::lazy_projection_probe_warm_gpu(
                    model,assets,view,rect,Default::default(),lazy_geometry.take()){
                    Ok(g)=>{without=true;no_array_frames+=1;g},
                    Err(prior)=>Geometry::with_buffers(model,&expanded,assets,view,rect,Default::default(),prior),
                });
            }
            pack_elapsed[mode]=at.elapsed().as_secs_f64()*1000.;
        }
        if without&&k>=4{ordinary_pack_ms.push(pack_elapsed[0]);no_array_pack_ms.push(pack_elapsed[1]);}
        let ga=reference_geometry.as_ref().unwrap();let gb=lazy_geometry.as_ref().unwrap();
        ga.assert_lazy_projection_exact(gb);
        *layout_info.entry(ga.lazy_projection_probe_layout_info()).or_default()+=1;
        if ga.lazy_projection_probe_eligible()&&gb.lazy_projection_probe_eligible(){eligible+=1;}
        if ga.lazy_projection_probe_gpu_eligible()&&gb.lazy_projection_probe_gpu_eligible(){gpu_eligible+=1;}
        high_mem.0=high_mem.0.max(eager.capacity()*std::mem::size_of::<Projected>());
        high_mem.1=high_mem.1.max(lazy.screen.capacity()*std::mem::size_of::<Corner>());
        screen=lazy.recycle();
        if k>=4{for (dest,time) in samples.iter_mut().zip(elapsed){dest.push(time);}}
        state.advance(16);
    }
    // A conservative miss is a useful outcome, not a parity failure.
    // Keep the exact lazy projection proof separate from no-array eligibility.
    assert!(hit>0&&misses>0);
    println!("R25_LAZY_LAYOUT_COLUMNS [gpu,layout,blend_triangles,layout_blended_faces,dynamic_solid_faces,has_cpu_rows,topology,mixed_bound_items]");
    for (info,frames) in layout_info{println!("R25_LAZY_LAYOUT frames={frames} info={info:?}");}
    println!("R25_GPU_NO_ARRAY qualified={} gpu_eligible={gpu_eligible} opaque_eligible={eligible}",gpu_eligible>=8&&no_array_frames>=8);
    assert!(gpu_eligible>=8&&no_array_frames>=8,"warm GPU-only exact blend depth path not exercised");
    let ms=samples.map(median);
    println!("R25_LAZY_PROJECTION frames=24 eligible={eligible} compared_faces={compared_faces} queries={queries} hit={hit} miss={misses} exact_masks={masks} eager_bytes={} lazy_screen_bytes={} p50_ms eager_build={:.3} lazy_build={:.3} eager_pick_inside={:.3} lazy_pick_inside={:.3} eager_pick_outside={:.3} lazy_pick_outside={:.3} no_array_frames={no_array_frames} ordinary_pack_ms={:.3} no_array_pack_ms={:.3}",
        high_mem.0,high_mem.1,ms[0],ms[1],ms[2],ms[3],ms[4],ms[5],if ordinary_pack_ms.is_empty(){-1.}else{median(ordinary_pack_ms)},if no_array_pack_ms.is_empty(){-1.}else{median(no_array_pack_ms)});
}
