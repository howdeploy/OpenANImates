//! Automatically selected exact batching of independent garment nearest-point queries.
//! Each query retains legacy first cell/triangle ordering, strict nearest
//! acceptance, scalar closest-point arithmetic, and scalar normal finish.
//! SIMD only shares an ordered candidate list and tests AABB distances for four
//! independent points; no approximate nearest, FP tolerance, or geometry change.
use super::{GarmentFit,PosedTorso,GRID_X,GRID_Y,GRID_Z,closest_point_on_triangle,contact_profile};
use glam::{Vec3,Vec4};
use super::super::garment_jobs;

pub(super) type Hit=Option<(Vec3,Vec3,usize)>;
const BLOCK:usize=16;
// Auto and absent select the measured exact path, subject to all dense,
// finite and bulk-query guards in garment_fit. Explicit 0 is the reference;
// 1 requests the same guarded route. Unknown values stay conservative.
fn parse_mode(mode:Option<&str>,verify:bool)->(bool,bool){
    (verify||matches!(mode,None|Some("auto"|"1")),verify)
}
pub(super) fn requested()->(bool,bool){
    let verify=std::env::var("ANI_VERIFY_CONTACT_SIMD").as_deref()==Ok("1");
    match std::env::var("ANI_CONTACT_SIMD"){
        Ok(mode)=>parse_mode(Some(&mode),verify),
        Err(std::env::VarError::NotPresent)=>parse_mode(None,verify),
        Err(_)=>parse_mode(Some("invalid"),verify),
    }
}
#[derive(Clone,Copy)]
struct Bounds{lo:Vec3,hi:Vec3}
impl Bounds{
    #[inline] fn tri(t:&PosedTorso,i:usize)->Self{Self{lo:t.tri_min[i],hi:t.tri_max[i]}}
    #[inline] fn empty()->Self{Self{lo:Vec3::splat(f32::INFINITY),hi:Vec3::splat(f32::NEG_INFINITY)}}
    #[inline] fn union(self,b:Self)->Self{Self{lo:self.lo.min(b.lo),hi:self.hi.max(b.hi)}}
    #[inline] fn lane_lower(self,px:Vec4,py:Vec4,pz:Vec4)->Vec4{
        // Exactly the same axis expressions/order as the scalar lower bound.
        // SIMD operates only on finite geometry and finite query coordinates.
        let dx=(Vec4::splat(self.lo.x)-px).max(Vec4::ZERO).max(px-Vec4::splat(self.hi.x));
        let dy=(Vec4::splat(self.lo.y)-py).max(Vec4::ZERO).max(py-Vec4::splat(self.hi.y));
        let dz=(Vec4::splat(self.lo.z)-pz).max(Vec4::ZERO).max(pz-Vec4::splat(self.hi.z));
        dx*dx+dy*dy+dz*dz
    }
}
#[derive(Clone,Copy)]
struct Query{key:u64,index:usize,p:Vec3}
#[inline]
fn range(t:&PosedTorso,p:Vec3,r:f32)->Option<u64>{
    // Same whole-pose AABB rejection and exact cell quantization as legacy.
    if p.x<t.aabb_min.x-r||p.x>t.aabb_max.x+r||p.y<t.aabb_min.y-r||p.y>t.aabb_max.y+r||p.z<t.aabb_min.z-r||p.z>t.aabb_max.z+r{return None;}
    let l=(p-Vec3::splat(r)-t.aabb_min)*t.inv_cell;
    let h=(p+Vec3::splat(r)-t.aabb_min)*t.inv_cell;
    let axes=|p:Vec3|[(p.x.floor()as isize).clamp(0,GRID_X as isize-1)as usize,
                      (p.y.floor()as isize).clamp(0,GRID_Y as isize-1)as usize,
                      (p.z.floor()as isize).clamp(0,GRID_Z as isize-1)as usize];
    let lo=axes(l);let hi=axes(h);
    Some(lo.into_iter().chain(hi).enumerate().fold(0,|k,(i,v)|k|((v as u64)<<(6*i))))
}
#[inline]
fn unpack(key:u64)->([usize;3],[usize;3]){
    (std::array::from_fn(|i|((key>>(i*6))&63)as usize),std::array::from_fn(|i|((key>>((i+3)*6))&63)as usize))
}
fn finish(fit:&GarmentFit,t:&PosedTorso,hit:Option<(Vec3,[f32;3],usize)>,hip:bool)->Hit{
    let(q,bary,ti)=hit?;
    let tri=&fit.torso_tris[ti];let welds=tri.welds;
    let n_interp=t.weld_normals[welds[0]as usize]*bary[0]
        +t.weld_normals[welds[1]as usize]*bary[1]
        +t.weld_normals[welds[2]as usize]*bary[2];
    let n_star=n_interp.try_normalize().or_else(||{
        if hip{let[a,b,c]=tri.corners.map(|i|t.verts[i as usize]);(b-a).cross(c-a).try_normalize()}else{None}
    })?;
    Some((q,n_star,ti))
}
fn bits(hit:Hit)->Option<([u32;3],[u32;3],usize)>{
    hit.map(|(q,n,i)|(q.to_array().map(f32::to_bits),n.to_array().map(f32::to_bits),i))
}

#[derive(Clone,Copy,Debug,Default)]
struct GroupCounts{single:u64,lanes:u64,shared:u64}

/// The unchanged ordered kernel. A complete key bin belongs to exactly one
/// invocation; every query observes the original y,z,x/triangle order and
/// strict nearest acceptance, independent of other keys or materials.
fn solve_sorted_groups(fit:&GarmentFit,t:&PosedTorso,groups:&[Query],r:f32,hip:bool,verify:bool,
    mut emit:impl FnMut(usize,Hit))->GroupCounts{
    let(mut single,mut lanes,mut shared_groups)=(0u64,0u64,0u64);
    let mut seen=vec![0u32;fit.torso_tris.len()];let mut epoch=0u32;
    let mut ids=Vec::<u32>::new();let mut blocks=Vec::<Bounds>::new();
    let mut start=0;
    while start<groups.len(){
        let key=groups[start].key;let mut end=start+1;
        while end<groups.len()&&groups[end].key==key{end+=1;}
        // No candidate list build for a singleton; original optimized grid.
        if end-start==1 {
            let q=groups[start];emit(q.index,fit.closest_body_triangle_inner::<false>(t,q.p,r,hip));single+=1;
            start=end;continue;
        }
        shared_groups+=1;lanes+=(end-start)as u64;
        epoch=epoch.wrapping_add(1);if epoch==0{seen.fill(0);epoch=1;}
        ids.clear();blocks.clear();let(lo,hi)=unpack(key);
        // Original traversal y,z,x and authored triangle insertion order. Do
        // not sort triangle IDs by distance. De-dup the first occurrence only.
        // If a legacy query skips an earlier cell via its union bound, every
        // triangle bound in that cell >= current best. Best only decreases;
        // such a triangle can never be accepted in a later overlapping cell.
        for cy in lo[1]..=hi[1]{for cz in lo[2]..=hi[2]{for cx in lo[0]..=hi[0]{
            let cell=(cy*GRID_Z+cz)*GRID_X+cx;
            let(l,h)=(t.cell_starts[cell]as usize,t.cell_starts[cell+1]as usize);
            for &id in &t.cell_tris[l..h]{
                let i=id as usize;
                if hip&&!fit.hip_tris[i]{continue;}if seen[i]==epoch{continue;}
                seen[i]=epoch;ids.push(id);
            }
        }}}
        blocks.extend(ids.chunks(BLOCK).map(|ids|ids.iter().fold(Bounds::empty(),|b,&i|b.union(Bounds::tri(t,i as usize)))));
        for qs in groups[start..end].chunks(4){
            let mut ps=[Vec3::ZERO;4];let mut rs=[-1.;4];
            for(i,q)in qs.iter().enumerate(){ps[i]=q.p;rs[i]=r*r;}
            let px=Vec4::from_array(ps.map(|p|p.x));let py=Vec4::from_array(ps.map(|p|p.y));let pz=Vec4::from_array(ps.map(|p|p.z));
            let mut best=Vec4::from_array(rs);let mut hit=[None;4];let live=(1u32<<qs.len())-1;
            for(&block,ids)in blocks.iter().zip(ids.chunks(BLOCK)){
                if block.lane_lower(px,py,pz).cmplt(best).bitmask()&live==0{continue;}
                for &id in ids{
                    let ti=id as usize;let mut mask=Bounds::tri(t,ti).lane_lower(px,py,pz).cmplt(best).bitmask()&live;
                    if mask==0{continue;}
                    let[a,b,c]=fit.torso_tris[ti].corners.map(|ci|t.verts[ci as usize]);
                    if hip&&(b-a).cross(c-a).try_normalize().is_none(){continue;}
                    // Each lane uses exact original scalar closest point and
                    // strict acceptance; no lane can affect another's best.
                    while mask!=0{
                        let lane=mask.trailing_zeros()as usize;mask&=mask-1;
                        let(q,bary)=closest_point_on_triangle(ps[lane],a,b,c);let d2=ps[lane].distance_squared(q);
                        if d2<best[lane]{best[lane]=d2;hit[lane]=Some((q,bary,ti));}
                    }
                }
            }
            for(i,q)in qs.iter().enumerate(){
                let result=finish(fit,t,hit[i],hip);
                if verify{assert_eq!(bits(result),bits(fit.closest_body_triangle_inner::<false>(t,q.p,r,hip)),"SIMD exact ordered nearest mismatch, weld index {}",q.index);}
                emit(q.index,result);
            }
        }
        start=end;
    }
    GroupCounts{single,lanes,shared:shared_groups}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct SplitJob{start:usize,end:usize,cost:usize}

/// Partition only at complete key-bin boundaries in the existing sorted list.
/// Cost affects scheduling only. No candidate list is duplicated or reordered.
fn partition_bins(bins:&[(usize,usize,usize)],budget:usize)->Vec<SplitJob>{
    let n=budget.clamp(1,3).min(bins.len());
    if n==0{return Vec::new();}
    let mut result=Vec::with_capacity(n);
    let mut start=0usize;
    let mut remaining=bins.iter().fold(0usize,|sum,b|sum.saturating_add(b.2));
    for lane in 0..n{
        let left=n-lane;
        let limit=bins.len()-(left-1); // leave at least one complete bin for every other lane
        let target=remaining.div_ceil(left);
        let mut end=start;
        let mut cost=0usize;
        while end<limit{
            let next=cost.saturating_add(bins[end].2);
            if left>1&&end>start&&cost.abs_diff(target)<=next.abs_diff(target){break;}
            cost=next;end+=1;
        }
        debug_assert!(end>start);
        result.push(SplitJob{start:bins[start].0,end:bins[end-1].1,cost});
        remaining=remaining.saturating_sub(cost);
        start=end;
    }
    debug_assert_eq!(start,bins.len());
    result
}
fn plan_split(groups:&[Query],t:&PosedTorso,budget:usize)->Option<(Vec<SplitJob>,usize)>{
    if budget<2||groups.len()<1024{return None;}
    let mut bins=Vec::new();let mut start=0;
    while start<groups.len(){
        let key=groups[start].key;let mut end=start+1;
        while end<groups.len()&&groups[end].key==key{end+=1;}
        let(lo,hi)=unpack(key);
        let mut refs=0usize;
        // Exact cell-reference count is just a cheap scheduling estimate;
        // no actual list, distance test or de-dup is done here.
        for cy in lo[1]..=hi[1]{for cz in lo[2]..=hi[2]{for cx in lo[0]..=hi[0]{
            let cell=(cy*GRID_Z+cz)*GRID_X+cx;
            refs=refs.saturating_add((t.cell_starts[cell+1]-t.cell_starts[cell])as usize);
        }}}
        let n=end-start;
        bins.push((start,end,n.div_ceil(4).saturating_mul(refs).saturating_add(n)));
        start=end;
    }
    if bins.len()<128{return None;}
    Some((partition_bins(&bins,budget),bins.len()))
}
#[cfg(test)]thread_local!{static SPLIT_PROBES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
#[cfg(test)]fn take_split_probes()->usize{SPLIT_PROBES.with(|n|n.replace(0))}

/// Inputs are independent queries, each with its original unique output index.
/// Missing indices are intentionally unused (fixed triangles/missing/zero-delta
/// vertices); callers keep their original scalar contact path for those cases.
/// No allocations in the per-query or per-candidate inner loops; the packed
/// query array and candidate buffers are reused within this one material batch.
pub(super) fn query(fit:&GarmentFit,t:&PosedTorso,inputs:impl IntoIterator<Item=(usize,Vec3)>,output_len:usize,r:f32,hip:bool,verify:bool)->Vec<Hit>{
    let timer=contact_profile::start();
    let mut out=vec![None;output_len];
    let mut groups=Vec::with_capacity(output_len);
    let(mut total,mut single)=(0u64,0u64);
    // Scalar original path for a nonfinite geometry/point/radius, or reversed
    // range. No speculative arithmetic in the accelerated path.
    let finite=t.simd_finite;
    for (index,p) in inputs{
        total+=1;
        if !finite||!p.is_finite()||!r.is_finite()||r<0. {
            out[index]=fit.closest_body_triangle_inner::<false>(t,p,r,hip);single+=1;continue;
        }
        if let Some(key)=range(t,p,r){groups.push(Query{key,index,p});}
        else if verify {assert_eq!(bits(out[index]),bits(fit.closest_body_triangle_inner::<false>(t,p,r,hip)),"SIMD out-of-bounds query");}
    }
    groups.sort_unstable_by_key(|q|q.key);
    let mut counts=GroupCounts{single,lanes:0,shared:0};
    if let Some((jobs,bins))=plan_split(&groups,t,garment_jobs::contact_split_budget()){
        #[cfg(test)]SPLIT_PROBES.with(|n|n.set(n.get()+1));
        if garment_jobs::verify_contact_split(){
            eprintln!("ANI_CONTACT_SPLIT queries={} bins={bins} planned_lanes={}",groups.len(),jobs.len());
        }
        let costs=jobs.iter().map(|j|j.cost).collect::<Vec<_>>();
        let results=garment_jobs::contact_split_ordered(&jobs,&costs,&|job|{
            let mut hits=Vec::with_capacity(job.end-job.start);
            let stats=solve_sorted_groups(fit,t,&groups[job.start..job.end],r,hip,verify,
                |index,hit|hits.push((index,hit)));
            debug_assert_eq!(hits.len(),job.end-job.start);
            (hits,stats)
        });
        // Only this caller touches output. Bins may complete in any worker
        // order but each original query index has exactly one source.
        for (hits,stats) in results{
            for(index,hit)in hits{out[index]=hit;}
            counts.single+=stats.single;counts.lanes+=stats.lanes;counts.shared+=stats.shared;
        }
    }else{
        let stats=solve_sorted_groups(fit,t,&groups,r,hip,verify,|index,hit|out[index]=hit);
        counts.single+=stats.single;counts.lanes+=stats.lanes;counts.shared+=stats.shared;
    }
    contact_profile::batch_end(timer,total,counts.single,counts.lanes,counts.shared,verify);
    out
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{BodyCorner,TorsoTri};
    fn split_fixture()->(GarmentFit,PosedTorso,Vec<Vec3>){
        let(cols,rows)=(80usize,72usize);let mut pts=Vec::new();
        for i in 0..=rows{for j in 0..=cols{
            let x=j as f32/cols as f32*1.3-0.8;let y=i as f32/rows as f32*1.6-1.;
            pts.push(Vec3::new(x,y,0.07*(x*9.).sin()+0.03*(y*12.).cos()-0.12));
        }}
        let mut tris=Vec::new();for i in 0..rows{for j in 0..cols{
            let a=(i*(cols+1)+j)as u32;let b=a+1;let c=a+(cols+1)as u32;let d=c+1;
            for corners in [[a,b,c],[b,d,c]]{tris.push(TorsoTri{corners,welds:corners});}
        }}
        tris.push(tris[3]);tris.push(TorsoTri{corners:[0,0,1],welds:[0,0,1]});
        let n=pts.len();let tri_count=tris.len();
        let fit=GarmentFit{metre:1.,body_groups:vec![(0,0)],num_body_welds:n,
            body_corners:(0..n).map(|i|BodyCorner{group_slot:0,vertex:i as u32,weld:i as u32}).collect(),
            weld_fallback_out:vec![Vec3::Z;n],torso_tris:tris,hip_tris:(0..tri_count).map(|i|i%3!=0).collect(),..GarmentFit::default()};
        let mut torso=fit.build_posed_torso(|_|&pts);torso.simd_finite=true;
        (fit,torso,pts)
    }
    fn split_inputs(pts:&[Vec3],n:usize,mut seed:u32,sparse:bool)->Vec<(usize,Vec3)>{
        let mut rand=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed as f64/u32::MAX as f64};
        (0..n).map(|i|{
            let p=if i<8{pts[i%4]}else if i%127==0{Vec3::new(9.,0.,0.)}
                else{let k=(rand()*pts.len()as f64).floor()as usize%pts.len();pts[k]+Vec3::new((rand()as f32-0.5)*0.024,(rand()as f32-0.5)*0.024,(rand()as f32-0.5)*0.06)};
            (if sparse{i*2}else{i},p)
        }).collect()
    }
    #[test]
    fn split_partition_covers_whole_bins_exactly_once(){
        for bins in [vec![(0,1,1),(1,5,50),(5,8,2),(8,9,3),(9,20,7)],vec![(0,100,1000),(100,102,1),(102,104,1)]]{
            for budget in 1..=3{
                let jobs=partition_bins(&bins,budget);
                assert_eq!(jobs.len(),budget.min(bins.len()));
                assert_eq!(jobs[0].start,0);
                assert_eq!(jobs.last().unwrap().end,bins.last().unwrap().1);
                assert!(jobs.windows(2).all(|w|w[0].end==w[1].start));
                assert_eq!(jobs.iter().map(|j|j.cost).sum::<usize>(),bins.iter().map(|b|b.2).sum::<usize>());
                for &(lo,hi,_) in &bins{assert_eq!(jobs.iter().filter(|j|j.start<=lo&&j.end>=hi).count(),1);}
            }
        }
    }
    #[test]
    fn exact_split_nearest_all_outputs_and_sparse_indices_match_reference(){
        let(fit,t,pts)=split_fixture();
        let input=split_inputs(&pts,4096,0xc0ad32b1,true);
        for hip in [false,true]{
            let old=query(&fit,&t,input.iter().copied(),8192,0.042,hip,false);
            for lanes in [2,3]{
                take_split_probes();
                let got=garment_jobs::with_contact_split_budget(lanes,||query(&fit,&t,input.iter().copied(),8192,0.042,hip,true));
                assert_eq!(take_split_probes(),1,"fixture must exercise actual split");
                for(i,p)in input.iter().copied(){
                    assert_eq!(bits(got[i]),bits(old[i]));
                    assert_eq!(bits(got[i]),bits(fit.closest_body_triangle_inner::<false>(&t,p,0.042,hip)));
                    assert!(got[i+1].is_none());
                }
            }
        }
        println!("16,384 exact split outputs, ties/None/hip and skipped output indices");
    }
    /// Explicit neutral CPU microbenchmark, not a native renderer/FPS test.
    /// Three outer material-equivalent jobs already active; only largest gets
    /// the two reserved unused global lanes (5 total).
    #[test]
    #[ignore="explicit neutral CPU benchmark, not standard suite"]
    fn neutral_contact_split_outer3_perf(){
        use std::{hint::black_box,time::Instant};
        #[cfg(target_os="windows")]
        fn cycles()->u64{
            #[link(name="kernel32")]
            extern "system" {fn GetCurrentProcess()->isize;fn QueryProcessCycleTime(p:isize,out:*mut u64)->i32;}
            let mut out=0;assert_ne!(unsafe{QueryProcessCycleTime(GetCurrentProcess(),&mut out)},0);out
        }
        #[cfg(not(target_os="windows"))]fn cycles()->u64{0}
        let(fit,t,pts)=split_fixture();
        let jobs=[split_inputs(&pts,8000,0x8213341c,false),split_inputs(&pts,3000,0x289a6c38,false),split_inputs(&pts,1800,0x89e813a3,false)];
        let costs=[96000,36000,21600];
        let run=|split:bool,verify:bool|garment_jobs::contact_outer_schedule_for_test(&jobs,&costs,split.then_some((0,5)),&|job|
            query(&fit,&t,job.iter().copied(),job.len(),0.042,false,verify));
        take_split_probes();
        let a=run(false,false);let b=run(true,true);
        assert!(take_split_probes()>0,"benchmark must actually split selected largest outer job");
        for (x,y) in a.iter().zip(&b){assert_eq!(x.len(),y.len());for(&u,&v) in x.iter().zip(y){assert_eq!(bits(u),bits(v));}}
        let(mut refs,mut cases)=(Vec::new(),Vec::new());let(mut cr,mut cs)=(Vec::new(),Vec::new());
        for i in 0..84{
            let split=matches!(i%4,1|2);let cp=cycles();let now=Instant::now();
            let out=run(split,false);black_box(&out);
            let ns=now.elapsed().as_secs_f64()*1000.;let c=(cycles()-cp)as f64/1e6;
            if i>=4{if split{cases.push(ns);cs.push(c);}else{refs.push(ns);cr.push(c);}}
        }
        let stat=|v:&mut Vec<f64>|{v.sort_by(f64::total_cmp);[v[v.len()/2],v[v.len()*95/100]]};
        let(a,b,ac,bc)=(stat(&mut refs),stat(&mut cases),stat(&mut cr),stat(&mut cs));
        println!("neutral 11,522 triangle, 12,800 nearest over 3 outer jobs; 40 samples per route; exact outputs; reference p50={:.4} p95={:.4} ms cycles p50={:.3}M p95={:.3}M; split p50={:.4} p95={:.4} ms cycles p50={:.3}M p95={:.3}M",a[0],a[1],ac[0],ac[1],b[0],b[1],bc[0],bc[1]);
    }
    #[test]
    fn exact_simd_default_auto_mode_and_explicit_reference(){
        assert_eq!(parse_mode(None,false),(true,false));
        assert_eq!(parse_mode(Some("auto"),false),(true,false));
        assert_eq!(parse_mode(Some("1"),false),(true,false));
        assert_eq!(parse_mode(Some("0"),false),(false,false));
        assert_eq!(parse_mode(Some("invalid"),false),(false,false));
        assert_eq!(parse_mode(Some("0"),true),(true,true));
    }
    #[test]
    fn exact_simd_ordered_queries_across_poses_and_ties(){
        let(cols,rows)=(50usize,56usize);let mut pts=Vec::new();
        for i in 0..=rows{for j in 0..=cols{
            let x=j as f32/cols as f32*1.3-0.8;let y=i as f32/rows as f32*1.6-1.;
            pts.push(Vec3::new(x,y,0.07*(x*9.).sin()+0.03*(y*12.).cos()-0.12));
        }}
        let mut tris=Vec::new();for i in 0..rows{for j in 0..cols{
            let a=(i*(cols+1)+j)as u32;let b=a+1;let c=a+(cols+1)as u32;let d=c+1;
            for corners in [[a,b,c],[b,d,c]]{tris.push(TorsoTri{corners,welds:corners});}
        }}
        // Duplicate equal-distance triangles and degenerate authored face.
        tris.push(tris[3]);tris.push(TorsoTri{corners:[0,0,1],welds:[0,0,1]});
        let n=pts.len();let tri_count=tris.len();
        let fit=GarmentFit{metre:1.,body_groups:vec![(0,0)],num_body_welds:n,
            body_corners:(0..n).map(|i|BodyCorner{group_slot:0,vertex:i as u32,weld:i as u32}).collect(),
            weld_fallback_out:vec![Vec3::Z;n],torso_tris:tris,hip_tris:(0..tri_count).map(|i|i%3!=0).collect(),..GarmentFit::default()};
        let mut seed=0x663491a7u32;let mut random=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed as f64/u32::MAX as f64};
        let mut count=0;
        for pose in 0..5{
            let f=pose as f32;let moved=pts.iter().map(|&v|Vec3::new(v.x-0.2*f,v.y+0.07*f,v.z+0.025*(v.x*3.+v.y+f).sin())).collect::<Vec<_>>();
            let mut t=fit.build_posed_torso(|_|&moved);
            t.simd_finite=true; // the neutral fixture is entirely finite
            for hip in [false,true]{for r in [0.0001,0.038,0.075,0.13]{
                let input=(0..240).map(|i|{
                    let p=if i<8{moved[i%4]}else if i>=236 {Vec3::new(9.,-(i as f32),0.)}else{
                        let k=(i/8)%moved.len();let a=moved[k];a+Vec3::new((random()as f32-0.5)*0.024,(random()as f32-0.5)*0.024,(random()as f32-0.5)*0.06)};
                    (i*2,p)
                }).collect::<Vec<_>>();
                let actual=query(&fit,&t,input.iter().copied(),480,r,hip,true);
                for(i,p)in input{assert_eq!(bits(actual[i]),bits(fit.closest_body_triangle_inner::<false>(&t,p,r,hip)));assert!(actual[i+1].is_none());count+=1;}
            }}
        }
        assert_eq!(count,9600);println!("{count} exact SIMD nearest queries, 5 poses, repeated and skipped output indices, ties, degenerate/negative geometry, mixed hip/radius");
    }
}
