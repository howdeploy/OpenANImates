//! Rest-invariant torso surface guard for upper garments (`GarmentFit`).
//!
//! Eliminates Linear Blend Skinning (LBS) torso skin poke-through on upper garments during
//! forward, backward, and lateral spine/chest leans while guaranteeing identically `0.000 mm`
//! vertex displacement and untouched authored normals in neutral standing / bind rest pose.

use glam::Vec3;
use std::collections::HashMap;

const GRID_X: usize = 20;
const GRID_Y: usize = 32;
const GRID_Z: usize = 12;
const GRID_CELLS: usize = GRID_X * GRID_Y * GRID_Z;

pub(super) struct TorsoFrame {
    pub whole_body: bool,
    pub metre: f32,
    pub hips_x: f32,
    pub hips_y: f32,
    pub neck_y: f32,
    pub shoulder_half: f32,
    /// Piecewise-linear spine centerline `(y, z)` sorted ascending by `y` in normalized space.
    pub spine_yz: Vec<(f32, f32)>,
}

impl TorsoFrame {
    fn spine_z(&self, y: f32) -> f32 {
        match self.spine_yz.as_slice() {
            [] => 0.0,
            [(_, z)] => *z,
            samples => {
                if y <= samples[0].0 {
                    return samples[0].1;
                }
                let last = samples[samples.len() - 1];
                if y >= last.0 {
                    return last.1;
                }
                for pair in samples.windows(2) {
                    let (y0, z0) = pair[0];
                    let (y1, z1) = pair[1];
                    if y <= y1 {
                        let span = (y1 - y0).max(1e-6);
                        let t = ((y - y0) / span).clamp(0.0, 1.0);
                        return z0 + (z1 - z0) * t;
                    }
                }
                last.1
            }
        }
    }
}

pub(super) struct BodyPartDesc<'a> {
    pub part_index: usize,
    pub vertex_group: usize,
    pub rest_points: &'a [Vec3],
    pub alt_rest_points: Option<&'a [Vec3]>,
    pub indices: &'a [u32],
    pub limb_head_weights: &'a [f32],
}

pub(super) struct GarmentPartDesc<'a> {
    pub part_index: usize,
    pub rest_points: &'a [Vec3],
    pub alt_rest_points: Option<&'a [Vec3]>,
    pub rest_normals: Option<&'a [Vec3]>,
    pub indices: &'a [u32],
    pub torso_weights: &'a [f32],
    pub limb_head_weights: &'a [f32],
    pub skirt_weights: &'a [f32],
    pub skirt_movable: &'a [bool],
}

#[derive(Clone, Copy)]
struct BodyCorner {
    group_slot: u16,
    vertex: u32,
    weld: u32,
}

#[derive(Clone, Copy)]
struct TorsoTri {
    /// Indices into `GarmentFit::body_corners` (already oriented outward).
    corners: [u32; 3],
    /// Welded body vertex indices `0..num_body_welds`.
    welds: [u32; 3],
}

#[derive(Clone, Copy)]
struct ActiveWeld {
    rep_vertex: usize,
    c0: f32,
    body_triangle: Option<usize>,
}

struct GarmentPart {
    surface: Option<ContactSurface>,
    /// Active candidate torso welds (`0..active_welds.len()`).
    active_welds: Vec<ActiveWeld>,
    /// Total welded nodes in the local smoothing graph (`ring_0 РІв‚¬Р„ ring_1 РІв‚¬Р„ ring_2`).
    total_smooth_welds: usize,
    /// Garment vertex indices belonging to each smooth weld `w` (UV-seam coherent).
    weld_members: Vec<Box<[usize]>>,
    /// 1-ring neighbor indices within `0..total_smooth_welds` for each smooth weld `w`.
    neighbors: Vec<Box<[usize]>>,
    /// Full non-skirt degree on the garment mesh (including outer neighbors fixed at `0`).
    full_degree: Vec<u16>,
}

struct ContactSurface {
    edges: Vec<(usize, usize, f32)>,
    indices: Vec<[u32; 3]>,
    welds: Vec<u32>,
    count: usize,
}

// Intersect each triangle with the other's plane and compare the intervals on their common line.
fn cut_interval(points: [Vec3; 3], distances: [f32; 3], axis: Vec3) -> Option<(f32, f32)> {
    if distances.iter().all(|&d| d >= 0.) || distances.iter().all(|&d| d <= 0.) { return None; }
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        let (da, db) = (distances[a], distances[b]);
        if (da > 0.) == (db > 0.) { continue; }
        let v = axis.dot(points[a].lerp(points[b], da / (da - db)));
        lo = lo.min(v);
        hi = hi.max(v);
    }
    Some((lo, hi))
}

impl ContactSurface {
    fn resolve(&self, input: &[Vec3], body: &PosedTorso, fit: &GarmentFit) -> Option<Vec<Vec3>> {
        #[cfg(test)] let _tick316=profile316::scope(0);
        let triangles = &fit.torso_tris;
        let metre = fit.metre;
        let mut output: Option<Vec<Vec3>> = None;
        let mut shifts = vec![Vec3::ZERO; self.count];
        let mut visited = vec![usize::MAX; triangles.len()];
        let mut active = vec![true; self.count];
        let cell = |p: Vec3| ((p - body.aabb_min) * body.inv_cell)
            .clamp(Vec3::ZERO, Vec3::new((GRID_X-1) as f32, (GRID_Y-1) as f32, (GRID_Z-1) as f32)).as_uvec3();
        let mut offsets = vec![Vec3::ZERO; self.count];
        let mut nearest = vec![None; self.count];
        for pass in 0..16 {
            let points = output.as_deref().unwrap_or(input);
            shifts.fill(Vec3::ZERO);
            nearest.fill(None);
            let mut changed = false;
            for (ti, &ids) in self.indices.iter().enumerate() {
                let welds = ids.map(|i| self.welds[i as usize] as usize);
                if !welds.iter().any(|&w| active[w]) { continue; }
                let cloth = ids.map(|i| points[i as usize]);
                let lo = cloth[0].min(cloth[1]).min(cloth[2]);
                let hi = cloth[0].max(cloth[1]).max(cloth[2]);
                if lo.cmpgt(body.aabb_max).any() || hi.cmplt(body.aabb_min).any() { continue; }
                let (l, h) = (cell(lo), cell(hi));
                let cn = (cloth[1] - cloth[0]).cross(cloth[2] - cloth[0]);
                let stamp = pass * self.indices.len() + ti;
                for y in l.y..=h.y { for z in l.z..=h.z { for x in l.x..=h.x {
                    let k = (y as usize * GRID_Z + z as usize) * GRID_X + x as usize;
                    for &bi in &body.cell_tris[body.cell_starts[k] as usize..body.cell_starts[k+1] as usize] {
                        let j = bi as usize;
                        if visited[j] == stamp { continue; }
                        visited[j] = stamp;
                        if lo.cmpgt(body.tri_max[j]).any() || hi.cmplt(body.tri_min[j]).any() { continue; }
                        let skin = triangles[j].corners.map(|i| body.verts[i as usize]);
                        let sn = body.cached_cross315.as_ref().map_or_else(||(skin[1] - skin[0]).cross(skin[2] - skin[0]),|v|v[j].0);
                        let axis = sn.cross(cn);
                        let depths = cloth.map(|p| sn.dot(p - skin[0]));
                        let Some((a,b)) = cut_interval(cloth, depths, axis) else { continue; };
                        let Some((c,d)) = cut_interval(skin, skin.map(|p| cn.dot(p - cloth[0])), axis) else { continue; };
                        if a > d || c > b { continue; }
                        let Some(n) = body.cached_cross315.as_ref().map_or_else(||sn.try_normalize(),|v|v[j].1) else { continue; };
                        let mut pushes = [Vec3::ZERO; 3];
                        for v in 0..3 {
                            pushes[v] = *nearest[welds[v]].get_or_insert_with(|| {
                                fit.query_closest_torso(body, cloth[v], 0.075 * metre)
                                    .map_or(Vec3::ZERO, |(q, normal)| normal *
                                        (0.0007 * metre - normal.dot(cloth[v]-q)).clamp(0., 0.014 * metre))
                            });
                        }
                        if pass >= 5 || pushes.iter().all(|p| *p == Vec3::ZERO) {
                            // A long edge can cut through a curved limb with both endpoints outside.
                            for v in 0..3 {
                                pushes[v] = n * (0.0007 * metre - n.dot(cloth[v]-skin[0])).clamp(0., 0.009 * metre);
                            }
                        }
                        for (w, push) in welds.into_iter().zip(pushes) {
                            if push.length_squared() > shifts[w].length_squared() {
                                shifts[w] = push;
                                changed = true;
                            }
                        }
                    }
                }}}
            }
            if !changed { break; }
            let previous = offsets.clone();
            for (offset, shift) in offsets.iter_mut().zip(&shifts) {
                *offset = (*offset + *shift).clamp_length_max(0.06 * metre);
            }
            // Spread contact across connected cloth so an obstructed vertex cannot form a spike.
            for _ in 0..if pass < 9 { 2 } else { 0 } {
                for &(a, b, limit) in &self.edges {
                    let delta = offsets[a] - offsets[b];
                    if delta.length_squared() <= limit * limit { continue; }
                    let excess = delta - delta.normalize() * limit;
                    if offsets[a].length_squared() >= offsets[b].length_squared() {
                        offsets[b] += excess;
                    } else {
                        offsets[a] -= excess;
                    }
                }
            }
            for w in 0..self.count { active[w] = offsets[w].distance_squared(previous[w]) > (0.00001 * metre).powi(2); }
            if !active.iter().any(|&a| a) { break; }
            let out = output.get_or_insert_with(|| input.to_vec());
            for (i, &w) in self.welds.iter().enumerate().filter(|(_, w)| **w != u32::MAX) {
                out[i] = input[i] + offsets[w as usize];
            }
        }
        output
    }
}

#[cfg(test)]
thread_local!{static FIT315_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]
pub(super) fn fit315_test(on:bool){FIT315_TEST.with(|v|v.set(on));}
fn cached_normals315()->bool{
    #[cfg(test)]
    { FIT315_TEST.with(|v|v.get()) }
    #[cfg(not(test))]
    {
        static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        cfg!(feature="room-dev") && *ON.get_or_init(||
            std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FIT_NORMALS315").as_deref()==Ok("1"))
    }
}
#[cfg(test)]
thread_local!{
    static FIT317_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static FIT317_COUNTS:std::cell::Cell<(usize,usize)>=const{std::cell::Cell::new((0,0))};
}
#[cfg(test)]
pub(super) fn fit317_test(on:bool){FIT317_TEST.with(|v|v.set(on));}
#[cfg(test)]
pub(super) fn fit317_counts()->(usize,usize){FIT317_COUNTS.with(|v|v.get())}
fn cached_candidates317()->bool{
    #[cfg(test)] {FIT317_TEST.with(|v|v.get())}
    #[cfg(not(test))] {
       static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
       cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FIT_CANDIDATES317").as_deref()==Ok("1"))
    }
}
#[cfg(test)]
thread_local!{
    static FIT318_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static FIT318_REUSED:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}
#[cfg(test)]
pub(super) fn fit318_test(on:bool){FIT318_TEST.with(|v|v.set(on));}
#[cfg(test)]
pub(super) fn fit318_reused()->usize{FIT318_REUSED.with(|v|v.get())}
// Private 495, one exact actor pose scope. Mode 1 verifies each candidate
// against current immutable reference; 2 caches prefix, 3 parallelizes skirt.
thread_local! { static MODE495:std::cell::Cell<u8>=const{std::cell::Cell::new(0)}; }
pub(super) struct Scope495(u8);
impl Drop for Scope495 {fn drop(&mut self){MODE495.with(|m|m.set(self.0));}}
pub(super) fn scope495(mode:u8)->Scope495 {Scope495(MODE495.with(|m|m.replace(mode)))}
fn mode495()->u8{MODE495.with(|m|m.get())}
static APPROVED495:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
pub(super) fn approve495(mode:u8){APPROVED495.store(mode,std::sync::atomic::Ordering::Release);}
pub(super) fn approved495()->u8{APPROVED495.load(std::sync::atomic::Ordering::Acquire)}
fn same495(a:&[Vec3],b:&[Vec3])->bool{
    a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|a.to_array().map(f32::to_bits)==b.to_array().map(f32::to_bits))
}
fn attest495(kind:&str,points:Option<&[Vec3]>){
    use sha2::{Digest,Sha256};
    static U:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
    static S:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
    let seq=(if kind=="prefix"{&U}else{&S}).fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;
    // Compare every call, emit a sparse per-current-state digest only in proof.
    if seq==1||seq%16==0{
        let mut h=Sha256::new(); h.update([u8::from(points.is_some())]);
        if let Some(p)=points{for x in p{for f in x.to_array(){h.update(f.to_bits().to_le_bytes());}}}
        eprintln!("GARMENT495 EXACT kind={kind} calls={seq} points={} sha256={:x} same_pose=true bitwise=true",points.map_or(0,|p|p.len()),h.finalize());
    }
}
// 496: exact whole-result memo. One immutable current torso epoch, exact
// point/limit/hip bits, no approximate coordinates, no previous-pose reuse.
// Direct-mapped collisions always recalculate original nearest and tie order.
pub(super) mod memo496 {
    use super::Vec3;
    use std::{cell::RefCell,collections::HashMap,sync::atomic::{AtomicU8,AtomicU64,Ordering}};
    type Hit=Option<(Vec3,Vec3,usize)>;
    #[derive(Clone,Copy)] struct Entry{generation:u64,key:[u32;5],hit:Hit}
    const EMPTY:Entry=Entry{generation:0,key:[0;5],hit:None};
    const N:usize=4096;
    static APPROVED:AtomicU8=AtomicU8::new(0);
    static NEXT:AtomicU64=AtomicU64::new(1);
    pub(in crate::ui) fn approve(mode:u8){APPROVED.store(mode,Ordering::Release);}
    pub(in crate::ui) fn approved()->u8{APPROVED.load(Ordering::Acquire)}
    #[derive(Default)] struct State{
        mode:u8,part:usize,table:Vec<Entry>,queries:u64,hits:u64,part_hits:HashMap<usize,u64>,
        batch_poses:u64,batch_hit_poses:u64,batch_hits:u64,batch_queries:u64,batch_parts:HashMap<usize,u64>,
    }
    thread_local!{static ST:RefCell<State>=RefCell::new(State::default());}
    pub(in crate::ui) struct Scope(u8);
    pub(in crate::ui) fn begin(mode:u8)->Scope{
        ST.with(|s|{let mut s=s.borrow_mut();let old=s.mode;
            assert!(old==0||mode==0,"MEMO496 nested active torso scope");
            s.mode=mode;s.part=usize::MAX;
            if mode==1{s.queries=0;s.hits=0;s.part_hits.clear();}
            Scope(old)
        })
    }
    pub(in crate::ui) fn part(part:usize){ST.with(|s|{let mut s=s.borrow_mut();if s.mode!=0{s.part=part;}});}
    pub(super) fn new_torso()->u64{
        if ST.with(|s|s.borrow().mode)==0{return 0;}
        let id=NEXT.fetch_add(1,Ordering::Relaxed);assert_ne!(id,0,"MEMO496 exhausted epoch");id
    }
    fn key(p:Vec3,d:f32,hip:bool)->[u32;5]{
        let [x,y,z]=p.to_array().map(f32::to_bits);[x,y,z,d.to_bits(),u32::from(hip)]
    }
    fn index(k:[u32;5])->usize{
        let h=k[0].wrapping_mul(0x9e3779b1)^k[1].rotate_left(9)^k[2].rotate_left(19)
            ^k[3].wrapping_mul(0x85ebca6b)^k[4];
        let h=(h^(h>>16)).wrapping_mul(0x7feb352d);
        ((h^(h>>15)) as usize)&(N-1)
    }
    fn bits(h:Hit)->Option<([u32;3],[u32;3],usize)>{h.map(|(q,n,id)|(q.to_array().map(f32::to_bits),n.to_array().map(f32::to_bits),id))}
    pub(super) fn query(generation:u64,p:Vec3,d:f32,hip:bool,stock:impl FnOnce()->Hit)->Hit{
        let k=key(p,d,hip);let at=index(k);
        let (mode,hit)=ST.with(|s|{
            let mut s=s.borrow_mut();let mode=s.mode;
            if mode==0{return (0,None);}
            if s.table.is_empty(){s.table=vec![EMPTY;N];}
            let e=s.table[at];let hit=(e.generation==generation&&e.key==k).then_some(e.hit);
            if mode==1{
                s.queries+=1;if hit.is_some(){s.hits+=1;let part=s.part;*s.part_hits.entry(part).or_default()+=1;}
            }else if hit.is_some(){
                static PAID:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                let part=s.part;PAID.get_or_init(||eprintln!("MEMO496 PAID part={part} actual_hit=true same_torso_epoch=true"));
            }
            (mode,hit)
        });
        if mode==0{return stock();}
        if let Some(v)=hit{
            if mode==1{
                let exact=stock();assert_eq!(bits(v),bits(exact),"MEMO496 same-current nearest mismatch");return exact;
            }
            return v;
        }
        let v=stock();
        ST.with(|s|{s.borrow_mut().table[at]=Entry{generation,key:k,hit:v};});
        v
    }
    impl Drop for Scope{
        fn drop(&mut self){ST.with(|s|{
            let mut s=s.borrow_mut();
            if s.mode==1{
                let (hits,queries)=(s.hits,s.queries);
                s.batch_poses+=1;s.batch_hits+=hits;s.batch_queries+=queries;
                s.batch_hit_poses+=u64::from(hits>0);
                let rows=std::mem::take(&mut s.part_hits);
                for (part,hits) in rows{*s.batch_parts.entry(part).or_default()+=hits;}
                if s.batch_poses==1||s.batch_poses%16==0{
                    eprintln!("MEMO496 EXACT poses={} hit_poses={} hits={} queries={} same_torso_epoch=true bitwise=true",
                        s.batch_poses,s.batch_hit_poses,s.batch_hits,s.batch_queries);
                    let mut rows=s.batch_parts.iter().collect::<Vec<_>>();rows.sort_by_key(|(p,_)|**p);
                    for (part,hits) in rows{eprintln!("MEMO496 PART part={part} verified_hits={hits}");}
                }
            }
            s.mode=self.0;
        });}
    }
}
fn cached_contacts318()->bool{
    #[cfg(test)] {FIT318_TEST.with(|v|v.get())}
    #[cfg(not(test))] {
       static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
       cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FIT_CONTACTS318").as_deref()==Ok("1"))
    }
}
#[cfg(test)]
thread_local!{static FIT320_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]
pub(super) fn fit320_test(on:bool){FIT320_TEST.with(|v|v.set(on));}
fn cached_bounds320()->bool{
    #[cfg(test)] {FIT320_TEST.with(|v|v.get())}
    #[cfg(not(test))] {
       static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
       cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FIT_BOUNDS320").as_deref()==Ok("1"))
    }
}
#[cfg(test)]
thread_local!{static FIT322_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]
pub(super) fn fit322_test(on:bool){FIT322_TEST.with(|v|v.set(on));}
#[cfg(test)]
thread_local!{static FIT331_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]
pub(super) fn fit331_test(on:bool){FIT331_TEST.with(|v|v.set(on));}
static FIT331_BATCHES:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
pub(super) fn fit331_batches()->usize{FIT331_BATCHES.load(std::sync::atomic::Ordering::Relaxed)}
fn parallel_contacts331()->bool {
    #[cfg(test)] { FIT331_TEST.with(|v|v.get()) }
    #[cfg(not(test))] {
        static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FIT_PAR331").as_deref()==Ok("1"))
    }
}
fn cached_blocks322()->bool{
    #[cfg(test)] {FIT322_TEST.with(|v|v.get())}
    #[cfg(not(test))] {
       static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
       cfg!(feature="room-dev") && *ON.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_FIT_BLOCKS322").as_deref()==Ok("1"))
    }
}
// Ordered bounding hierarchy leaves over the exact original grid encounter order.
// A block may only be discarded when its enclosing box cannot pass the original
// per-triangle lower bound. Surviving triangles retain order and tie behavior.
struct OrderedCandidates322 { ordered:Vec<u32>, blocks:Vec<(Vec3,Vec3)> }
const FIT322_BLOCK:usize=8;

// Native QA only: per PHYSICAL CSR grid cell, not per query-box.
// Aligned contiguous blocks of eight, never reorder authored triangles.
#[cfg(test)]
const CELL372_SIZE:usize=8;
#[cfg(test)]
struct CellBlock372{start:usize,end:usize,lo:Vec3,hi:Vec3}
#[cfg(test)]
struct CellBlocks372{
    starts:Vec<usize>,
    blocks:Vec<CellBlock372>,
    dense_cells:usize,
}
#[cfg(test)]
impl CellBlocks372 {
    fn allocate(starts:&[u32;GRID_CELLS+1])->Option<Self>{
        let mut offsets=Vec::with_capacity(GRID_CELLS+1);
        let mut blocks=Vec::new();
        let mut dense_cells=0usize;
        for cell in 0..GRID_CELLS{
            offsets.push(blocks.len());
            let begin=starts[cell] as usize;let end=starts[cell+1] as usize;
            if end-begin<CELL372_SIZE{continue;}
            dense_cells+=1;
            for at in (begin..end).step_by(CELL372_SIZE){
                blocks.push(CellBlock372{start:at,end:(at+CELL372_SIZE).min(end),
                    lo:Vec3::splat(f32::INFINITY),hi:Vec3::splat(f32::NEG_INFINITY)});
            }
        }
        offsets.push(blocks.len());
        (!blocks.is_empty()).then_some(Self{starts:offsets,blocks,dense_cells})
    }
    // Fill bounds in the EXISTING authored-order physical CSR scatter.
    fn include(&mut self,cell:usize,cell_start:usize,pos:usize,lo:Vec3,hi:Vec3){
        let first=self.starts[cell];let end=self.starts[cell+1];
        if first==end{return;}
        let id=first+(pos-cell_start)/CELL372_SIZE;
        debug_assert!(id<end);
        let b=&mut self.blocks[id];b.lo=b.lo.min(lo);b.hi=b.hi.max(hi);
    }
    fn cell(&self,cell:usize)->&[CellBlock372]{
        &self.blocks[self.starts[cell]..self.starts[cell+1]]
    }
}
// Mode 0=off, 1=instrumented stock, 2=timed candidate,
// 3=exact same-current-torso witness (not timed). Separate thread-local
// phase suppresses recursion in the witness and never affects production.
#[cfg(test)]
thread_local!{
    static FIT372_MODE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};
    static FIT372_PHASE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};
    // builds, full build ns, dense cells, blocks, candidate queries,
    // candidate cells, block tests, blocks skipped, CSR refs skipped,
    // fallback cells, verified queries, guard fallbacks
    static FIT372_STATS:std::cell::Cell<[u64;12]>=const{std::cell::Cell::new([0;12])};
}
#[cfg(test)]
pub(super) fn fit372_mode(mode:u8){FIT372_MODE.with(|x|x.set(mode));FIT372_PHASE.with(|x|x.set(0));}
#[cfg(test)]
pub(super) fn fit372_stats()->[u64;12]{FIT372_STATS.with(|x|x.replace([0;12]))}
#[cfg(test)]
fn fit372_add(delta:[u64;12]){
    FIT372_STATS.with(|x|{let mut a=x.get();for i in 0..a.len(){a[i]+=delta[i];}x.set(a);});
}
#[cfg(test)]
fn fit372_bits(hit:Option<(Vec3,Vec3,usize)>)->Option<([u32;3],[u32;3],usize)>{
    hit.map(|(q,n,id)|(q.to_array().map(f32::to_bits),n.to_array().map(f32::to_bits),id))
}

// Native QA only: exact physical-cell occupancy, extracted from the raw
// CSR counts during the existing cumulative prefix pass. GRID_X=20 fits u32.
// No approximated bounding box and no previous pose data.
#[cfg(test)]
struct SparseRows373{
    occupied:[u32;GRID_Y*GRID_Z],
    dense:[u32;GRID_Y*GRID_Z],
}
#[cfg(test)]
impl SparseRows373{
    fn new()->Self{const _:()=assert!(GRID_X<32);Self{occupied:[0;GRID_Y*GRID_Z],dense:[0;GRID_Y*GRID_Z]}}
    fn include(&mut self,cell:usize,count:u32){
        if count==0{return;}
        let row=cell/GRID_X;let bit=1u32<<(cell%GRID_X);
        self.occupied[row]|=bit;
        if count>=CELL372_SIZE as u32{self.dense[row]|=bit;}
    }
    fn range(x0:usize,x1:usize)->u32{(1u32<<(x1+1))- (1u32<<x0)}
}
#[cfg(test)]
thread_local!{
    // 0 off, 1 census (visit all original cells), 2 sparse timing,
    // 3 exact same-current-torso query witness, separate from FIT372.
    static FIT373_MODE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};
    static FIT373_PHASE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};
    // builds, physical empty/short/dense, queries, visited rows,
    // requested cells, empty/short/dense query cells, skipped empty,
    // exact verified queries, guard fallbacks.
    static FIT373_STATS:std::cell::Cell<[u64;13]>=const{std::cell::Cell::new([0;13])};
}
#[cfg(test)]
pub(super) fn fit373_mode(mode:u8){FIT373_MODE.with(|x|x.set(mode));FIT373_PHASE.with(|x|x.set(0));}
#[cfg(test)]
pub(super) fn fit373_stats()->[u64;13]{FIT373_STATS.with(|x|x.replace([0;13]))}
#[cfg(test)]
fn fit373_add(delta:[u64;13]){
    FIT373_STATS.with(|x|{let mut a=x.get();for i in 0..a.len(){a[i]+=delta[i];}x.set(a);});
}
pub(super) struct PosedTorso {
    memo496_generation:u64,
    #[cfg(test)]
    sparse_rows373:Option<SparseRows373>,
    #[cfg(test)]
    cell_blocks372:Option<CellBlocks372>,
    simd_bounds320:Option<Vec<(glam::Vec3A,glam::Vec3A)>>,
    // Exact per-pose unique triangle list by cell-box; original encounter order is retained.
    candidates317:Option<std::sync::Mutex<HashMap<u64,OrderedCandidates322>>>,
    // Per-pose body triangle crosses, identical to the ones already used to build weld normals.
    cached_cross315:Option<Vec<(Vec3,Option<Vec3>)>>,
    verts: Vec<Vec3>,
    tri_min: Vec<Vec3>,
    tri_max: Vec<Vec3>,
    weld_normals: Vec<Vec3>,
    aabb_min: Vec3,
    aabb_max: Vec3,
    hip_aabb_min: Vec3,
    hip_aabb_max: Vec3,
    inv_cell: Vec3,
    cell_starts: [u32; GRID_CELLS + 1],
    cell_tris: Vec<u32>,
}

#[derive(Default)]
pub(super) struct GarmentFit {
    metre: f32,
    /// `(vertex_group, representative_part_index)` for body skin groups needed at runtime.
    body_groups: Vec<(usize, usize)>,
    body_corners: Vec<BodyCorner>,
    num_body_welds: usize,
    weld_fallback_out: Vec<Vec3>,
    torso_tris: Vec<TorsoTri>,
    hip_tris: Vec<bool>,
    garments: HashMap<usize, GarmentPart>,
    shell_guards: HashMap<usize, ShellGuard>,
}

struct ShellGuard {
    pairs: Vec<ShellPair>,
}

struct ShellPair {
    lining: Box<[usize]>,
    shell: [usize; 3],
    orientation: f32,
    min_gap: f32,
}

impl ShellPair {
    fn gap(&self, points: &[Vec3]) -> Option<(Vec3, f32)> {
        let [a, b, c] = self.shell;
        let (a, b, c) = (*points.get(a)?, *points.get(b)?, *points.get(c)?);
        let n = (b - a).cross(c - a).try_normalize()? * self.orientation;
        let max_edge_sq = (b - a)
            .length_squared()
            .max((c - b).length_squared())
            .max((a - c).length_squared());
        let max_tangent_sq = 6.25 * max_edge_sq; // (2.5 * max_edge)^2
        let mut gap = f32::INFINITY;
        for &i in &self.lining {
            let p = *points.get(i)?;
            let d = (a - p).dot(n);
            if !d.is_finite() {
                return None;
            }
            let p_plane = p + n * d;
            let (q, _) = closest_point_on_triangle(p_plane, a, b, c);
            if p_plane.distance_squared(q) > max_tangent_sq {
                return None;
            }
            gap = gap.min(d);
        }
        Some((n, gap))
    }

    fn correction(&self, points: &[Vec3]) -> Option<Vec3> {
        let (n, gap) = self.gap(points)?;
        (gap < self.min_gap).then(|| -n * (self.min_gap - gap))
    }

    fn shift(&self, points: &mut [Vec3], delta: Vec3) {
        for &i in &self.lining {
            points[i] += delta;
        }
    }
}

impl ShellGuard {
    fn bind(
        part: &GarmentPartDesc<'_>,
        metre: f32,
        outward: impl Fn(Vec3) -> Option<Vec3>,
    ) -> Option<Self> {
        let rest = part.rest_points;
        let min_gap = 0.0008 * metre;
        let max_gap = 0.024 * metre;
        let reach = 2.0 * max_gap;
        let cell = |p: Vec3| (p / reach).floor().as_ivec3();
        let mut triangles = Vec::new();
        let mut face_normals = vec![Vec3::ZERO; rest.len()];
        let mut used = vec![false; rest.len()];
        let mut grid = HashMap::<_, Vec<usize>>::new();
        let mut large = Vec::new();
        for tri in part.indices.chunks_exact(3) {
            let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if ids.iter().any(|&i| i >= rest.len()) {
                continue;
            }
            let [a, b, c] = ids.map(|i| rest[i]);
            let cross = (b - a).cross(c - a);
            let Some(mut n) = cross.try_normalize() else { continue; };
            let authored: Vec3 = ids.iter().filter_map(|&i| part.rest_normals?.get(i)?.try_normalize()).sum();
            let orientation = if n.dot(authored) < 0.0 { -1.0 } else { 1.0 };
            n *= orientation;
            for i in ids {
                used[i] = true;
                face_normals[i] += cross * orientation;
            }
            let ti = triangles.len();
            triangles.push((ids, [a, b, c], n, orientation));
            let lo = cell(a.min(b).min(c));
            let hi = cell(a.max(b).max(c));
            // Avoid rasterizing very large triangles into a fine grid.
            if hi.x.saturating_sub(lo.x) > 4 || hi.y.saturating_sub(lo.y) > 4 || hi.z.saturating_sub(lo.z) > 4 {
                large.push(ti);
                continue;
            }
            for x in lo.x..=hi.x {
                for y in lo.y..=hi.y {
                    for z in lo.z..=hi.z {
                        grid.entry((x, y, z)).or_default().push(ti);
                    }
                }
            }
        }
        if triangles.is_empty() {
            return None;
        }

        let (welds, count) = weld_positions(rest, &used, 0.0001 * metre);
        let mut members = vec![Vec::new(); count];
        let mut normals = vec![Vec3::ZERO; count];
        for (i, &w) in welds.iter().enumerate().filter(|(_, w)| **w != u32::MAX) {
            members[w as usize].push(i);
            normals[w as usize] += part.rest_normals.and_then(|ns| ns.get(i))
                .and_then(|n| n.try_normalize()).unwrap_or_else(|| face_normals[i].normalize_or_zero());
        }

        let mut pairs = Vec::new();
        let mut visited = vec![usize::MAX; triangles.len()];
        for (w, (members, n)) in members.into_iter().zip(normals).enumerate() {
            let Some(n_in) = n.try_normalize() else { continue; };
            let p = rest[members[0]];
            let Some(out) = outward(p) else { continue; };
            if n_in.dot(out) >= 0.0 {
                continue;
            }

            let mut best = None;
            let mut best_d2 = reach * reach;
            let mut consider = |ti: usize| {
                if visited[ti] == w {
                    return;
                }
                visited[ti] = w;
                let (ids, [a, b, c], n_out, orientation) = triangles[ti];
                if n_out.dot(out) <= 0.0 || n_in.dot(n_out) >= -0.55
                    || ids.iter().any(|&i| welds[i] as usize == w)
                {
                    return;
                }
                let gap = (a - p).dot(n_out);
                if !(min_gap..=max_gap).contains(&gap) {
                    return;
                }
                let (q, _) = closest_point_on_triangle(p, a, b, c);
                let d2 = p.distance_squared(q);
                // Match across the wall, not along its edge to a neighboring panel.
                if d2 <= 2.0 * gap * gap && d2 < best_d2 {
                    best_d2 = d2;
                    best = Some((ids, orientation));
                }
            };
            let lo = cell(p - Vec3::splat(reach));
            let hi = cell(p + Vec3::splat(reach));
            for x in lo.x..=hi.x {
                for y in lo.y..=hi.y {
                    for z in lo.z..=hi.z {
                        if let Some(list) = grid.get(&(x, y, z)) {
                            for &ti in list {
                                consider(ti);
                            }
                        }
                    }
                }
            }
            for &ti in &large {
                consider(ti);
            }
            if let Some((shell, orientation)) = best {
                let mut pair = ShellPair { lining: members.into_boxed_slice(), shell, orientation, min_gap };
                // Allow the fabric to compress, but preserve a thin separation. Never correct
                // either authored rest pose, including at the most outward member of a seam.
                if let Some((_, gap)) = pair.gap(rest) {
                    pair.min_gap = pair.min_gap.min(gap);
                    if let Some((_, alt_gap)) = part.alt_rest_points.and_then(|pts| pair.gap(pts)) {
                        pair.min_gap = pair.min_gap.min(alt_gap);
                    }
                    pair.min_gap -= 0.00005 * metre;
                    pairs.push(pair);
                }
            }
        }
        (!pairs.is_empty()).then_some(Self { pairs })
    }

    fn collect_clamped_shifts(
        &self,
        points: &[Vec3],
        clamp: impl Fn(Vec3, Vec3) -> f32,
    ) -> Vec<(usize, Vec3)> {
        // Evaluate all pairs against the same shell before moving any lining welds.
        self.pairs
            .iter()
            .enumerate()
            .filter_map(|(idx, pair)| {
                let delta = pair.correction(points)?;
                let mut scale = 1.0f32;
                for &i in &pair.lining {
                    if let Some(&p) = points.get(i) {
                        scale = scale.min(clamp(p, delta));
                        if scale <= 0.0 {
                            return None;
                        }
                    }
                }
                let clamped = delta * scale;
                (clamped.length_squared() > 0.0).then_some((idx, clamped))
            })
            .collect()
    }

    fn apply(&self, points: &mut [Vec3]) -> bool {
        let shifts = self.collect_clamped_shifts(points, |_, _| 1.0);
        for &(idx, delta) in &shifts {
            self.pairs[idx].shift(points, delta);
        }
        !shifts.is_empty()
    }
}

/// Welds coincident 3D positions within `tol` using a 27-neighbor spatial grid so cell boundaries
/// never split coincident UV seams. Returns `(weld_of_item, num_welds)`.
fn weld_positions(points: &[Vec3], active: &[bool], tol: f32) -> (Vec<u32>, usize) {
    let cell_size = tol.max(1e-7);
    let inv = 1.0 / cell_size;
    let tol_sq = tol * tol;
    let mut grid: HashMap<(i32, i32, i32), Vec<(u32, Vec3)>> = HashMap::new();
    let mut weld_ids = vec![u32::MAX; points.len()];
    let mut count = 0u32;

    for (i, &p) in points.iter().enumerate() {
        if !active[i] || !p.is_finite() {
            continue;
        }
        let cx = (p.x * inv).floor() as i32;
        let cy = (p.y * inv).floor() as i32;
        let cz = (p.z * inv).floor() as i32;
        let mut found = None;
        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = grid.get(&(cx + dx, cy + dy, cz + dz)) {
                        for &(wid, q) in list {
                            if p.distance_squared(q) <= tol_sq {
                                found = Some(wid);
                                break 'search;
                            }
                        }
                    }
                }
            }
        }
        let wid = match found {
            Some(w) => w,
            None => {
                let w = count;
                count += 1;
                grid.entry((cx, cy, cz)).or_default().push((w, p));
                w
            }
        };
        weld_ids[i] = wid;
    }
    (weld_ids, count as usize)
}

/// Exact closest point `q` and barycentric coordinates `[b0, b1, b2]` on triangle `(a, b, c)`
/// via Voronoi feature regions (Ericson, *Real-Time Collision Detection*, Р’В§5.1.5).
pub(in crate::ui) fn closest_point_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }

    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let denom = d1 - d3;
        let v = if denom.abs() > 1e-14 { (d1 / denom).clamp(0.0, 1.0) } else { 0.0 };
        return (a + ab * v, [1.0 - v, v, 0.0]);
    }

    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }

    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let denom = d2 - d6;
        let w = if denom.abs() > 1e-14 { (d2 / denom).clamp(0.0, 1.0) } else { 0.0 };
        return (a + ac * w, [1.0 - w, 0.0, w]);
    }

    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let denom = (d4 - d3) + (d5 - d6);
        let w = if denom.abs() > 1e-14 { ((d4 - d3) / denom).clamp(0.0, 1.0) } else { 0.0 };
        return (b + (c - b) * w, [0.0, 1.0 - w, w]);
    }

    let denom = va + vb + vc;
    if denom.abs() > 1e-14 {
        let inv = 1.0 / denom;
        let v = (vb * inv).clamp(0.0, 1.0);
        let w = (vc * inv).clamp(0.0, 1.0);
        let u = (1.0 - v - w).max(0.0);
        let sum = u + v + w;
        let (u, v, w) = if sum > 1e-8 { (u / sum, v / sum, w / sum) } else { (1.0, 0.0, 0.0) };
        (a * u + b * v + c * w, [u, v, w])
    } else {
        // Degenerate collinear triangle fallback: project onto longest edge.
        let bc = c - b;
        let edges = [(a, ab, 0usize, 1usize), (a, ac, 0, 2), (b, bc, 1, 2)];
        let &(origin, seg, i0, i1) = edges
            .iter()
            .max_by(|x, y| x.1.length_squared().total_cmp(&y.1.length_squared()))
            .unwrap();
        let l2 = seg.length_squared();
        let t = if l2 > 1e-14 { ((p - origin).dot(seg) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let mut bary = [0.0f32; 3];
        bary[i0] = 1.0 - t;
        bary[i1] = t;
        (origin + seg * t, bary)
    }
}

/// Keep fabric sewn across moving skinning bones, including shared vertices split for UVs.
pub(super) struct PanelEdges {
    welds: Vec<u32>,
    representatives: Vec<usize>,
    mobility: Vec<f32>,
    edges: Vec<(usize, usize, f32)>,
}
impl PanelEdges {
    pub fn bind(rest: &[Vec3], indices: &[u32], mobility: &[f32], metre: f32) -> Option<Self> {
        if !mobility.iter().any(|&w| w > 0.) { return None; }
        let (welds, count) = weld_positions(rest, &vec![true; rest.len()], 1e-6 * metre);
        if welds.contains(&u32::MAX) { return None; }
        let mut representatives = vec![0; count];
        let mut movable = vec![1.0_f32; count];
        for (i, &id) in welds.iter().enumerate() {
            representatives[id as usize] = i;
            movable[id as usize] = movable[id as usize].min(mobility[i]);
        }
        let mut seen = std::collections::HashSet::new();
        let mut edges = Vec::new();
        for tri in indices.chunks_exact(3) {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let a = welds[tri[a] as usize] as usize;
                let b = welds[tri[b] as usize] as usize;
                if a != b && movable[a] + movable[b] > 0. && seen.insert((a.min(b), a.max(b))) {
                    let length = rest[representatives[a]].distance(rest[representatives[b]]);
                    edges.push((a, b, length * 1.10));
                }
            }
        }
        (!edges.is_empty()).then_some(Self { welds, representatives, mobility: movable, edges })
    }

    pub fn fit(&self, points: &[Vec3]) -> Option<Vec<Vec3>> {
        let mut welded: Vec<_> = self.representatives.iter().map(|&i| points[i]).collect();
        let mut changed = false;
        for _ in 0..16 {
            let mut moved = false;
            for &(a, b, limit) in &self.edges {
                let delta = welded[b] - welded[a];
                let length = delta.length();
                if length <= limit * 1.001 { continue; }
                let correction = delta * ((length - limit) / (length * (self.mobility[a] + self.mobility[b])));
                welded[a] += correction * self.mobility[a];
                welded[b] -= correction * self.mobility[b];
                moved = true;
            }
            if !moved { break; }
            changed = true;
        }
        changed.then(|| self.welds.iter().enumerate().map(|(i, &w)| {
            if self.mobility[w as usize] > 0. { welded[w as usize] } else { points[i] }
        }).collect())
    }
}

fn corner_angles(a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    let u01 = (b - a).try_normalize();
    let u02 = (c - a).try_normalize();
    let u12 = (c - b).try_normalize();
    let (Some(u01), Some(u02), Some(u12)) = (u01, u02, u12) else {
        return [1.0, 1.0, 1.0];
    };
    let a0 = u01.dot(u02).clamp(-1.0, 1.0).acos();
    let a1 = (-u01).dot(u12).clamp(-1.0, 1.0).acos();
    let a2 = (std::f32::consts::PI - a0 - a1).max(0.0);
    [a0.max(1e-4), a1.max(1e-4), a2.max(1e-4)]
}

impl GarmentFit {
    pub fn build(
        frame: &TorsoFrame,
        body_parts: &[BodyPartDesc<'_>],
        garment_parts: &[GarmentPartDesc<'_>],
    ) -> Self {
        let metre = frame.metre;
        if !metre.is_finite() || metre <= 0.0 {
            return Self::default();
        }
        let body_parts = if frame.neck_y > frame.hips_y + 0.06 * metre { body_parts } else { &[] };
        let body_y_lo = frame.hips_y - 0.16 * metre;
        let body_y_hi = frame.neck_y - 0.015 * metre;
        let body_x_max = frame.shoulder_half * 3.2;

        let mut group_to_slot: HashMap<usize, u16> = HashMap::new();
        let mut body_groups: Vec<(usize, usize)> = Vec::new();
        let mut corner_map: HashMap<(u16, u32), u32> = HashMap::new();
        let mut raw_corner_pos: Vec<Vec3> = Vec::new();
        let mut raw_corner_limb_w: Vec<f32> = Vec::new();
        let mut body_corners: Vec<BodyCorner> = Vec::new();
        let mut raw_tris: Vec<[u32; 3]> = Vec::new();

        for bp in body_parts {
            if bp.rest_points.is_empty() || bp.indices.len() < 3 {
                continue;
            }
            let mut part_tris: Vec<[u32; 3]> = Vec::new();
            let mut orient_vote = 0.0f32;

            for tri in bp.indices.chunks_exact(3) {
                let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                if i0 >= bp.rest_points.len() || i1 >= bp.rest_points.len() || i2 >= bp.rest_points.len() {
                    continue;
                }
                let (p0, p1, p2) = (bp.rest_points[i0], bp.rest_points[i1], bp.rest_points[i2]);
                let cross = (p1 - p0).cross(p2 - p0);
                let area2 = cross.length();
                if area2 <= 1e-10 {
                    continue;
                }
                let c = (p0 + p1 + p2) * (1.0 / 3.0);
                if c.y > frame.neck_y || (!frame.whole_body &&
                    (c.y < body_y_lo || c.y > body_y_hi || (c.x - frame.hips_x).abs() > body_x_max)) {
                    continue;
                }
                let lw0 = bp.limb_head_weights.get(i0).copied().unwrap_or(0.0);
                let lw1 = bp.limb_head_weights.get(i1).copied().unwrap_or(0.0);
                let lw2 = bp.limb_head_weights.get(i2).copied().unwrap_or(0.0);
                let mean_lw = (lw0 + lw1 + lw2) * (1.0 / 3.0);
                if !frame.whole_body && (mean_lw > 0.55 || lw0.max(lw1).max(lw2) > 0.80) {
                    continue;
                }
                let out_vec = c - Vec3::new(frame.hips_x, c.y, frame.spine_z(c.y));
                if let Some(out_dir) = out_vec.try_normalize() {
                    orient_vote += (cross / area2).dot(out_dir) * area2;
                }
                part_tris.push([tri[0], tri[1], tri[2]]);
            }

            if part_tris.is_empty() {
                continue;
            }
            let flip = orient_vote < 0.0;
            let slot = *group_to_slot.entry(bp.vertex_group).or_insert_with(|| {
                let s = body_groups.len() as u16;
                body_groups.push((bp.vertex_group, bp.part_index));
                s
            });

            for mut tri in part_tris {
                if flip {
                    tri.swap(1, 2);
                }
                let mapped = tri.map(|vi| {
                    *corner_map.entry((slot, vi)).or_insert_with(|| {
                        let cid = body_corners.len() as u32;
                        raw_corner_pos.push(bp.rest_points[vi as usize]);
                        raw_corner_limb_w.push(bp.limb_head_weights.get(vi as usize).copied().unwrap_or(0.0));
                        body_corners.push(BodyCorner {
                            group_slot: slot,
                            vertex: vi,
                            weld: 0,
                        });
                        cid
                    })
                });
                raw_tris.push(mapped);
            }
        }

        let weld_tol = 0.0001 * metre;
        let all_active = vec![true; raw_corner_pos.len()];
        let (corner_welds, num_body_welds) = weld_positions(&raw_corner_pos, &all_active, weld_tol);
        let radial_out = |p: Vec3| (p - Vec3::new(frame.hips_x, p.y, frame.spine_z(p.y))).try_normalize();
        let mut weld_fallback_out = vec![Vec3::Z; num_body_welds];
        for (cid, &wid) in corner_welds.iter().enumerate() {
            body_corners[cid].weld = wid;
            if let Some(dir) = radial_out(raw_corner_pos[cid]) {
                weld_fallback_out[wid as usize] = dir;
            }
        }

        // Select the hip patch in rest space so it follows the pelvis in any pose and
        // does not pick up arms/forearms/hands that pass through hip height.
        let hip_x_max = frame.shoulder_half * 1.35;
        let hip_tris = raw_tris.iter().map(|corners| {
            let [a, b, c] = corners.map(|i| raw_corner_pos[i as usize]);
            let p = (a + b + c) / 3.0;
            let lw_max = corners
                .iter()
                .map(|&i| raw_corner_limb_w[i as usize])
                .fold(0.0f32, f32::max);
            p.y >= body_y_lo && p.y <= frame.hips_y + 0.12 * metre
                && (p.x - frame.hips_x).abs() <= hip_x_max
                && [a, b, c].iter().all(|v| (v.x - frame.hips_x).abs() <= hip_x_max)
                && lw_max <= 0.5
        }).collect();
        let torso_tris: Vec<TorsoTri> = raw_tris
            .into_iter()
            .map(|corners| TorsoTri {
                corners,
                welds: corners.map(|c| body_corners[c as usize].weld),
            })
            .collect();

        let mut fit = Self {
            metre,
            body_groups,
            body_corners,
            num_body_welds,
            weld_fallback_out,
            torso_tris,
            hip_tris,
            ..Self::default()
        };

        // Build exact bind-pose torso (and optional alternate standing-rest torso) using the
        // identical query pipeline used at runtime so rest clearance is exact bit-for-bit.
        let mut group_rest_slices: Vec<&[Vec3]> = Vec::with_capacity(fit.body_groups.len());
        let mut has_alt_body = true;
        let mut group_alt_slices: Vec<&[Vec3]> = Vec::with_capacity(fit.body_groups.len());
        for &(vg, _) in &fit.body_groups {
            let bp = body_parts.iter().find(|b| b.vertex_group == vg).unwrap();
            group_rest_slices.push(bp.rest_points);
            if let Some(alt) = bp.alt_rest_points {
                group_alt_slices.push(alt);
            } else {
                has_alt_body = false;
            }
        }
        let has_body = !fit.torso_tris.is_empty();
        let rest_torso = has_body.then(|| fit.build_posed_torso(|slot| group_rest_slices[slot]));
        let alt_torso = (has_body && has_alt_body).then(|| fit.build_posed_torso(|slot| group_alt_slices[slot]));

        let g_y_lo = frame.hips_y + 0.025 * metre;
        let g_y_hi = frame.neck_y - 0.02 * metre;
        let max_bind_dist = 0.038 * metre;
        let min_rest_clr = -0.0010 * metre;

        for gp in garment_parts {
            let n_verts = gp.rest_points.len();
            if n_verts == 0 || gp.indices.len() < 3 {
                continue;
            }
            // Shell-to-lining contact is independent of the body-clearance candidates.
            if let Some(guard) = ShellGuard::bind(gp, metre, |p| {
                rest_torso.as_ref()
                    .and_then(|torso| fit.query_closest_torso(torso, p, 0.05 * metre))
                    .map(|(_, n)| n)
                    .or_else(|| radial_out(p))
            }) {
                fit.shell_guards.insert(gp.part_index, guard);
            }
            let Some(rest_torso) = rest_torso.as_ref() else { continue; };
            let mut non_skirt_used = vec![false; n_verts];
            for &idx in gp.indices {
                let vi = idx as usize;
                if vi < n_verts && (frame.whole_body || !gp.skirt_movable.get(vi).copied().unwrap_or(false)) {
                    non_skirt_used[vi] = true;
                }
            }
            if !non_skirt_used.iter().any(|&u| u) {
                continue;
            }

            let (v_weld, n_welds) = weld_positions(gp.rest_points, &non_skirt_used, weld_tol);
            if n_welds == 0 {
                continue;
            }
            let mut members_per_weld: Vec<Vec<usize>> = vec![Vec::new(); n_welds];
            for (vi, &wid) in v_weld.iter().enumerate() {
                if wid != u32::MAX {
                    members_per_weld[wid as usize].push(vi);
                }
            }

            // Qualify candidate torso welds on the garment primitive.
            let mut weld_candidate: Vec<Option<ActiveWeld>> = vec![None; n_welds];
            for (wid, members) in members_per_weld.iter().enumerate() {
                if members.is_empty() {
                    continue;
                }
                let mut rep_opt = None;
                let mut any_deep_inside = false;
                for &vi in members {
                    let tw = gp.torso_weights.get(vi).copied().unwrap_or(0.0);
                    let lw = gp.limb_head_weights.get(vi).copied().unwrap_or(0.0);
                    let sw = gp.skirt_weights.get(vi).copied().unwrap_or(0.0);
                    if !frame.whole_body && (tw < 0.55 || lw > 0.35 || sw > 0.20) {
                        continue;
                    }
                    let p = gp.rest_points[vi];
                    if !frame.whole_body && (p.y < g_y_lo || p.y > g_y_hi) {
                        // Lateral reach is limited by the nearest eligible skin triangle,
                        // not by chest width, so arm-weighted sleeves can bind.
                        continue;
                    }
                    let Some((q_rest, n_rest, triangle)) = fit.closest_triangle(&rest_torso, p, max_bind_dist) else {
                        continue;
                    };
                    let d_rest = (p - q_rest).dot(n_rest);
                    if d_rest < min_rest_clr {
                        any_deep_inside = true;
                        break;
                    }
                    if let Some(norms) = gp.rest_normals {
                        if let Some(gn) = norms.get(vi).and_then(|v| v.try_normalize()) {
                            if gn.dot(n_rest) < -0.25 {
                                continue;
                            }
                        }
                    }
                    let mut d_eff = d_rest;
                    if let (Some(at), Some(alt_pts)) = (&alt_torso, gp.alt_rest_points) {
                        let pa = alt_pts[vi];
                        if let Some((qa, na)) = fit.query_closest_torso(at, pa, max_bind_dist) {
                            let da = (pa - qa).dot(na);
                            if da < min_rest_clr {
                                any_deep_inside = true;
                                break;
                            }
                            d_eff = d_eff.min(da);
                        }
                    }
                    if rep_opt.is_none() {
                        rep_opt = Some((vi, d_eff, triangle));
                    }
                }
                if !any_deep_inside {
                    if let Some((rep_vertex, d_eff, triangle)) = rep_opt {
                        let c0 = d_eff.min(0.0025 * metre) - 0.00005 * metre;
                        weld_candidate[wid] = Some(ActiveWeld { rep_vertex, c0,
                            body_triangle: frame.whole_body.then_some(triangle) });
                    }
                }
            }

            let active_count = weld_candidate.iter().filter(|c| c.is_some()).count();
            if active_count == 0 {
                continue;
            }

            // Build triangle-edge adjacency across all non-skirt welds of this primitive.
            let mut full_adj: Vec<Vec<usize>> = vec![Vec::new(); n_welds];
            for tri in gp.indices.chunks_exact(3) {
                let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                let [wa, wb, wc] = [v_weld[a], v_weld[b], v_weld[c]];
                for (u, v) in [(wa, wb), (wb, wc), (wc, wa)] {
                    if u != u32::MAX && v != u32::MAX && u != v {
                        let (u, v) = (u as usize, v as usize);
                        full_adj[u].push(v);
                        full_adj[v].push(u);
                    }
                }
            }
            for nbrs in &mut full_adj {
                nbrs.sort_unstable();
                nbrs.dedup();
            }

            // Order smooth welds: `ring_0` (active candidates) first, followed by 2-ring collar
            // (`ring_1` and `ring_2`) of adjacent non-skirt garment welds.
            let mut remap = vec![usize::MAX; n_welds];
            let mut ordered_welds: Vec<usize> = Vec::with_capacity(active_count * 2);
            let mut active_welds: Vec<ActiveWeld> = Vec::with_capacity(active_count);
            for (wid, cand) in weld_candidate.iter().enumerate() {
                if let Some(aw) = *cand {
                    remap[wid] = ordered_welds.len();
                    ordered_welds.push(wid);
                    active_welds.push(aw);
                }
            }
            let mut frontier_start = 0usize;
            let mut frontier_end = ordered_welds.len();
            for _ring in 0..2 {
                for idx in frontier_start..frontier_end {
                    let wid = ordered_welds[idx];
                    for &nb in &full_adj[wid] {
                        if remap[nb] == usize::MAX {
                            remap[nb] = ordered_welds.len();
                            ordered_welds.push(nb);
                        }
                    }
                }
                frontier_start = frontier_end;
                frontier_end = ordered_welds.len();
            }

            let total_smooth_welds = ordered_welds.len();
            let mut weld_members = Vec::with_capacity(total_smooth_welds);
            let mut neighbors = Vec::with_capacity(total_smooth_welds);
            let mut full_degree = Vec::with_capacity(total_smooth_welds);
            for &wid in &ordered_welds {
                weld_members.push(members_per_weld[wid].clone().into_boxed_slice());
                let deg = full_adj[wid].len().min(u16::MAX as usize) as u16;
                full_degree.push(deg);
                let local_nbrs: Vec<usize> = full_adj[wid]
                    .iter()
                    .filter_map(|&nb| (remap[nb] != usize::MAX).then_some(remap[nb]))
                    .collect();
                neighbors.push(local_nbrs.into_boxed_slice());
            }

            fit.garments.insert(
                gp.part_index,
                GarmentPart {
                    surface: frame.whole_body.then(|| ContactSurface {
                        edges: full_adj.iter().enumerate().flat_map(|(a, neighbors)| {
                            let pa = gp.rest_points[members_per_weld[a][0]];
                            let members = &members_per_weld;
                            neighbors.iter().copied().filter(move |&b| b > a).map(move |b| {
                                let pb = gp.rest_points[members[b][0]];
                                (a, b, pa.distance(pb) * 0.30 + 0.00015 * metre)
                            })
                        }).collect(),
                        indices: gp.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
                        welds: v_weld,
                        count: n_welds,
                    }),
                    active_welds,
                    total_smooth_welds,
                    weld_members,
                    neighbors,
                    full_degree,
                },
            );
        }

        fit
    }

    pub fn has_part(&self, part_index: usize) -> bool {
        self.garments.contains_key(&part_index) || self.shell_guards.contains_key(&part_index)
    }

    pub fn has_shell_guard(&self, part_index: usize) -> bool {
        self.shell_guards.contains_key(&part_index)
    }

    pub fn has_hip_tris(&self) -> bool {
        self.hip_tris.iter().any(|&h| h)
    }

    /// High-poly skirts/dresses (e.g. Ani) have dense sub-centimeter triangles already covered by
    /// `skirt::Mesh` capsules; running per-triangle hip skin queries every frame tanks FPS.
    pub fn wants_skirt_skin_guard(indices: &[u32]) -> bool {
        indices.len() / 3 <= 4_000
    }

    pub fn body_groups(&self) -> &[(usize, usize)] {
        &self.body_groups
    }

    pub fn prepare<'a>(&self, mut group_points: impl FnMut(usize) -> &'a [Vec3]) -> Option<PosedTorso> {
        if self.torso_tris.is_empty() {
            return None;
        }
        let slices: Vec<&'a [Vec3]> = self
            .body_groups
            .iter()
            .map(|&(vg, _)| group_points(vg))
            .collect();
        if slices.iter().any(|s| s.is_empty()) {
            return None;
        }
        let torso=self.build_posed_torso(|slot| slices[slot]);
        #[cfg(all(not(test),feature="room-dev"))]
        repeat377::torso(self,&torso.verts);
        Some(torso)
    }

    /// Recompute rest-pose clearances `c0` against morphed rest body/garment geometry
    /// (e.g. when interactive `bodySliders` change).
    pub fn refresh_rest_clearances<'a>(
        &mut self,
        mut body_points: impl FnMut(usize) -> &'a [Vec3],
        mut garment_points: impl FnMut(usize) -> &'a [Vec3],
    ) {
        if self.garments.is_empty() && self.shell_guards.is_empty() {
            return;
        }
        let eps = 0.00005 * self.metre;
        if !self.garments.is_empty() && !self.torso_tris.is_empty() {
            if let Some(rest_torso) = self.prepare(&mut body_points) {
                let max_bind_dist = 0.045 * self.metre;
                let max_c0 = 0.0025 * self.metre;
                let part_indices: Vec<usize> = self.garments.keys().copied().collect();
                for pi in part_indices {
                    let g_pts = garment_points(pi);
                    if g_pts.is_empty() {
                        continue;
                    }
                    let updates: Vec<(usize, f32, Option<usize>)> = self.garments[&pi]
                        .active_welds
                        .iter()
                        .enumerate()
                        .filter_map(|(wi, aw)| {
                            let p = *g_pts.get(aw.rep_vertex)?;
                            let (q, n, tri) = self.closest_triangle(&rest_torso, p, max_bind_dist)?;
                            let d = (p - q).dot(n);
                            let c0 = d.min(max_c0) - eps;
                            Some((wi, c0, aw.body_triangle.map(|_| tri)))
                        })
                        .collect();
                    if let Some(gp) = self.garments.get_mut(&pi) {
                        for (wi, c0, tri) in updates {
                            gp.active_welds[wi].c0 = c0;
                            if let Some(t) = tri {
                                gp.active_welds[wi].body_triangle = Some(t);
                            }
                        }
                    }
                }
            }
        }
        let default_min_gap = 0.0008 * self.metre;
        let guard_parts: Vec<usize> = self.shell_guards.keys().copied().collect();
        for pi in guard_parts {
            let g_pts = garment_points(pi);
            if g_pts.is_empty() {
                continue;
            }
            if let Some(guard) = self.shell_guards.get_mut(&pi) {
                for pair in &mut guard.pairs {
                    if let Some((_, gap)) = pair.gap(g_pts) {
                        pair.min_gap = default_min_gap.min(gap) - eps;
                    }
                }
            }
        }
    }

    fn build_posed_torso<'a>(&self, group_slice: impl Fn(usize) -> &'a [Vec3]) -> PosedTorso {
        #[cfg(test)] let _tick316=profile316::scope(6);
        #[cfg(test)]
        let build372=FIT372_MODE.with(|x|x.get()!=0).then(std::time::Instant::now);
        let mut verts = Vec::with_capacity(self.body_corners.len());
        for c in &self.body_corners {
            let pts = group_slice(c.group_slot as usize);
            verts.push(pts[c.vertex as usize]);
        }

        let mut weld_normals = vec![Vec3::ZERO; self.num_body_welds];
        let mut cached_cross315=cached_normals315().then(||Vec::with_capacity(self.torso_tris.len())); let mut tri_min = Vec::with_capacity(self.torso_tris.len());
        let mut tri_max = Vec::with_capacity(self.torso_tris.len());
        let mut aabb_min = Vec3::splat(f32::INFINITY);
        let mut aabb_max = Vec3::splat(f32::NEG_INFINITY);
        let mut hip_aabb_min = Vec3::splat(f32::INFINITY);
        let mut hip_aabb_max = Vec3::splat(f32::NEG_INFINITY);

        for (ti, tri) in self.torso_tris.iter().enumerate() {
            let [p0, p1, p2] = tri.corners.map(|c| verts[c as usize]);
            let bmin = p0.min(p1).min(p2);
            let bmax = p0.max(p1).max(p2);
            aabb_min = aabb_min.min(bmin);
            aabb_max = aabb_max.max(bmax);
            if self.hip_tris[ti] {
                hip_aabb_min = hip_aabb_min.min(bmin);
                hip_aabb_max = hip_aabb_max.max(bmax);
            }
            tri_min.push(bmin);
            tri_max.push(bmax);

            let cross=(p1-p0).cross(p2-p0);
            let normal=cross.try_normalize();
            if let Some(cache)=cached_cross315.as_mut(){cache.push((cross,normal));}
            if let Some(fn_unit) = normal {
                let angles = corner_angles(p0, p1, p2);
                for k in 0..3 {
                    weld_normals[tri.welds[k] as usize] += fn_unit * angles[k];
                }
            }
        }

        for (u, wn) in weld_normals.iter_mut().enumerate() {
            *wn = wn.try_normalize().unwrap_or(self.weld_fallback_out[u]);
        }

        let pad = Vec3::splat(1e-4 * self.metre);
        let grid_lo = aabb_min - pad;
        let span = (aabb_max + pad - grid_lo).max(Vec3::splat(1e-4));
        let inv_cell = Vec3::new(
            GRID_X as f32 / span.x,
            GRID_Y as f32 / span.y,
            GRID_Z as f32 / span.z,
        );
        let cell_range = |bmin: Vec3, bmax: Vec3| -> ([usize; 3], [usize; 3]) {
            let lo = (bmin - grid_lo) * inv_cell;
            let hi = (bmax - grid_lo) * inv_cell;
            (
                [
                    (lo.x.floor() as isize).clamp(0, GRID_X as isize - 1) as usize,
                    (lo.y.floor() as isize).clamp(0, GRID_Y as isize - 1) as usize,
                    (lo.z.floor() as isize).clamp(0, GRID_Z as isize - 1) as usize,
                ],
                [
                    (hi.x.floor() as isize).clamp(0, GRID_X as isize - 1) as usize,
                    (hi.y.floor() as isize).clamp(0, GRID_Y as isize - 1) as usize,
                    (hi.z.floor() as isize).clamp(0, GRID_Z as isize - 1) as usize,
                ],
            )
        };

        // Same CSR order and contact tie behavior, with optional reuse of exact bounds.
        static QA_GRID_MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
        let qa_grid = *QA_GRID_MODE.get_or_init(|| {
            match std::env::var("OPENANI_QA_FIT_GRID281").as_deref() {
                Ok("on") => 1,
                Ok("verify") => 2,
                _ => 0,
            }
        });
        const _: () = assert!(GRID_X <= 256 && GRID_Y <= 256 && GRID_Z <= 256);
        let mut cached_cells = Vec::<[u8; 6]>::with_capacity(if qa_grid == 0 {
            0
        } else {
            tri_min.len()
        });
        let mut cell_starts = [0u32; GRID_CELLS + 1];
        for (bmin, bmax) in tri_min.iter().zip(&tri_max) {
            let ([x0, y0, z0], [x1, y1, z1]) = cell_range(*bmin, *bmax);
            if qa_grid != 0 {
                cached_cells.push([x0, y0, z0, x1, y1, z1].map(|n| n as u8));
            }
            for cy in y0..=y1 {
                for cz in z0..=z1 {
                    for cx in x0..=x1 {
                        let cell = (cy * GRID_Z + cz) * GRID_X + cx;
                        cell_starts[cell + 1] += 1;
                    }
                }
            }
        }
        #[cfg(test)]
        let mut sparse_rows373=FIT373_MODE.with(|x|x.get()!=0).then(SparseRows373::new);
        for c in 0..GRID_CELLS {
            #[cfg(test)]
            if let Some(rows)=sparse_rows373.as_mut(){
                // cell_starts[c+1] is still the exact raw, not cumulative,
                // count for physical cell c at this point in the prefix.
                rows.include(c,cell_starts[c+1]);
            }
            cell_starts[c + 1] += cell_starts[c];
        }
        #[cfg(test)]
        if let Some(rows)=sparse_rows373.as_ref(){
            let occ=rows.occupied.iter().map(|m|m.count_ones() as u64).sum::<u64>();
            let dense=rows.dense.iter().map(|m|m.count_ones() as u64).sum::<u64>();
            let mut d=[0u64;13];d[0]=1;d[1]=GRID_CELLS as u64-occ;d[2]=occ-dense;d[3]=dense;
            fit373_add(d);
        }
        let mut cell_tris = vec![0u32; cell_starts[GRID_CELLS] as usize];
        #[cfg(test)]
        let mut cell_blocks372=if FIT372_MODE.with(|x|x.get()>=2)
            && !cached_candidates317() && !cached_bounds320()
            && tri_min.iter().chain(&tri_max).all(|v|v.is_finite())
        {CellBlocks372::allocate(&cell_starts)}else{None};
        let mut cursor = cell_starts;
        for (ti, (bmin, bmax)) in tri_min.iter().zip(&tri_max).enumerate() {
            let ([x0, y0, z0], [x1, y1, z1]) = if qa_grid == 0 {
                cell_range(*bmin, *bmax)
            } else {
                let [x0, y0, z0, x1, y1, z1] = cached_cells[ti].map(usize::from);
                let reused = ([x0, y0, z0], [x1, y1, z1]);
                if qa_grid == 2 {
                    assert_eq!(reused, cell_range(*bmin, *bmax), "FITGRID281 bounds");
                }
                reused
            };
            for cy in y0..=y1 {
                for cz in z0..=z1 {
                    for cx in x0..=x1 {
                        let cell = (cy * GRID_Z + cz) * GRID_X + cx;
                        let pos = cursor[cell] as usize;
                        cell_tris[pos] = ti as u32;
                        #[cfg(test)]
                        if let Some(blocks)=cell_blocks372.as_mut(){
                            blocks.include(cell,cell_starts[cell] as usize,pos,*bmin,*bmax);
                        }
                        cursor[cell] += 1;
                    }
                }
            }
        }

        let simd_bounds320=(cached_bounds320() && tri_min.iter().chain(&tri_max).all(|v|v.is_finite()))
            .then(||tri_min.iter().zip(&tri_max).map(|(&lo,&hi)|(glam::Vec3A::from(lo),glam::Vec3A::from(hi))).collect());
        #[cfg(test)]
        if let Some(at)=build372{
            let mut d=[0u64;12];d[0]=1;d[1]=at.elapsed().as_nanos() as u64;
            if let Some(blocks)=cell_blocks372.as_ref(){d[2]=blocks.dense_cells as u64;d[3]=blocks.blocks.len() as u64;}
            fit372_add(d);
        }
        PosedTorso {
            memo496_generation:memo496::new_torso(),
            #[cfg(test)] sparse_rows373,
            #[cfg(test)] cell_blocks372,
            simd_bounds320,
            cached_cross315,candidates317:cached_candidates317().then(||std::sync::Mutex::new(HashMap::new())),
            verts,
            tri_min,
            tri_max,
            weld_normals,
            aabb_min: grid_lo,
            aabb_max: aabb_max + pad,
            hip_aabb_min,
            hip_aabb_max,
            inv_cell,
            cell_starts,
            cell_tris,
        }
    }

    fn query_closest_torso(
        &self,
        torso: &PosedTorso,
        p: Vec3,
        max_dist: f32,
    ) -> Option<(Vec3, Vec3)> {
        self.closest_triangle(torso, p, max_dist).map(|(q, n, _)| (q, n))
    }

    fn closest_triangle(&self, torso: &PosedTorso, p: Vec3, max_dist: f32) -> Option<(Vec3, Vec3, usize)> {
        self.closest_body_triangle(torso, p, max_dist, false)
    }

    fn closest_body_triangle(
        &self,
        torso: &PosedTorso,
        p: Vec3,
        max_dist: f32,
        hip_only: bool,
    ) -> Option<(Vec3, Vec3, usize)> {
        if torso.memo496_generation!=0 && p.is_finite() && max_dist.is_finite() && max_dist>=0.0{
            return memo496::query(torso.memo496_generation,p,max_dist,hip_only,
                ||self.closest_body_triangle_seed361(torso,p,max_dist,hip_only,None));
        }
        self.closest_body_triangle_seed361(torso,p,max_dist,hip_only,None)
    }

    fn closest_body_triangle_seed361(
        &self, torso:&PosedTorso, p:Vec3, max_dist:f32, hip_only:bool, seed:Option<usize>,
    )->Option<(Vec3,Vec3,usize)> {
        // SparseRow373 witness uses the same current torso and identical
        // FIT372 mode on both sides. Never stack two nested witness modes.
        #[cfg(test)]
        if FIT373_MODE.with(|x|x.get()==3) && FIT373_PHASE.with(|x|x.get()==0){
            assert_ne!(FIT372_MODE.with(|x|x.get()),3,"do not nest garment witnesses");
            FIT373_PHASE.with(|x|x.set(1));
            let stock=self.closest_body_triangle_seed361(torso,p,max_dist,hip_only,seed);
            FIT373_PHASE.with(|x|x.set(2));
            let candidate=self.closest_body_triangle_seed361(torso,p,max_dist,hip_only,seed);
            FIT373_PHASE.with(|x|x.set(0));
            assert_eq!(fit372_bits(stock),fit372_bits(candidate),"FIT373 exact query winner p={p:?} d={max_dist} hip={hip_only}");
            let mut d=[0u64;13];d[11]=1;fit373_add(d);
            return candidate;
        }
        // Exact on the SAME current posed torso, including winning original
        // triangle id and interpolated normal. This path is never timed.
        #[cfg(test)]
        if FIT372_MODE.with(|x|x.get()==3) && FIT372_PHASE.with(|x|x.get()==0){
            FIT372_PHASE.with(|x|x.set(1));
            let stock=self.closest_body_triangle_seed361(torso,p,max_dist,hip_only,seed);
            FIT372_PHASE.with(|x|x.set(2));
            let candidate=self.closest_body_triangle_seed361(torso,p,max_dist,hip_only,seed);
            FIT372_PHASE.with(|x|x.set(0));
            assert_eq!(fit372_bits(stock),fit372_bits(candidate),"FIT372 exact query winner p={p:?} d={max_dist} hip={hip_only}");
            let mut d=[0u64;12];d[10]=1;fit372_add(d);
            return candidate;
        }
        #[cfg(test)] let _tick316=profile316::scope(4);
        if p.x < torso.aabb_min.x - max_dist
            || p.x > torso.aabb_max.x + max_dist
            || p.y < torso.aabb_min.y - max_dist
            || p.y > torso.aabb_max.y + max_dist
            || p.z < torso.aabb_min.z - max_dist
            || p.z > torso.aabb_max.z + max_dist
        {
            return None;
        }
        let q_lo = (p - Vec3::splat(max_dist) - torso.aabb_min) * torso.inv_cell;
        let q_hi = (p + Vec3::splat(max_dist) - torso.aabb_min) * torso.inv_cell;
        let x0 = (q_lo.x.floor() as isize).clamp(0, GRID_X as isize - 1) as usize;
        let y0 = (q_lo.y.floor() as isize).clamp(0, GRID_Y as isize - 1) as usize;
        let z0 = (q_lo.z.floor() as isize).clamp(0, GRID_Z as isize - 1) as usize;
        let x1 = (q_hi.x.floor() as isize).clamp(0, GRID_X as isize - 1) as usize;
        let y1 = (q_hi.y.floor() as isize).clamp(0, GRID_Y as isize - 1) as usize;
        let z1 = (q_hi.z.floor() as isize).clamp(0, GRID_Z as isize - 1) as usize;
        let multi_cell = x0 != x1 || y0 != y1 || z0 != z1;
        let seed_ceiling=seed.filter(|_|!hip_only && torso.candidates317.is_none()
            && torso.simd_bounds320.is_none() && p.is_finite() && max_dist.is_finite()
            && p.abs().max_element()<=10.).and_then(|ti|{
            let (&bmin,&bmax)=(torso.tri_min.get(ti)?,torso.tri_max.get(ti)?);
            if !bmin.is_finite() || !bmax.is_finite() || bmin.abs().max_element()>10. || bmax.abs().max_element()>10. {return None;}
            let lo=(bmin-torso.aabb_min)*torso.inv_cell;
            let hi=(bmax-torso.aabb_min)*torso.inv_cell;
            let axis=|a:f32,g:usize| (a.floor() as isize).clamp(0,g as isize-1) as usize;
            if axis(lo.x,GRID_X)>x1 || axis(hi.x,GRID_X)<x0
                || axis(lo.y,GRID_Y)>y1 || axis(hi.y,GRID_Y)<y0
                || axis(lo.z,GRID_Z)>z1 || axis(hi.z,GRID_Z)<z0{return None;}
            let d=(bmin-p).max(Vec3::ZERO).max(p-bmax);
            if d.x*d.x+d.y*d.y+d.z*d.z>=max_dist*max_dist{return None;}
            let tri=self.torso_tris.get(ti)?;
            let [a,b,c]=tri.corners.map(|i|torso.verts[i as usize]);
            let (q,_)=closest_point_on_triangle(p,a,b,c);
            let d2=p.distance_squared(q);
            // Margin is intentionally much larger than routine scalar rounding.
            // Never choose a winner from it, and never prune equal bounds.
            let ceiling=d2+1.0e-5*(1.+d2);
            (d2.is_finite() && ceiling<max_dist*max_dist).then_some(ceiling)
        });
        let skipped=std::cell::Cell::new(0usize);

        let mut best_dist_sq = max_dist * max_dist;
        let mut best_hit: Option<(Vec3, [f32; 3], usize)> = None;

        let simd320=torso.simd_bounds320.as_ref().filter(|_|p.is_finite());
        #[cfg(test)]
        let block_request372=FIT372_MODE.with(|x|x.get()==2 || (x.get()==3 && FIT372_PHASE.with(|y|y.get()==2)));
        #[cfg(test)]
        let cell_blocks372=torso.cell_blocks372.as_ref().filter(|_|block_request372
            && seed.is_none() && torso.candidates317.is_none() && simd320.is_none()
            && p.is_finite() && max_dist.is_finite());
        #[cfg(test)]
        let mut stats372=[0u64;12];
        #[cfg(test)]
        if block_request372{
            if cell_blocks372.is_some(){stats372[4]=1;}else{stats372[11]=1;}
        }
        #[cfg(test)]
        let row_mode373=FIT373_MODE.with(|x|x.get());
        #[cfg(test)]
        let row_request373= row_mode373==1 || row_mode373==2 ||
            (row_mode373==3 && FIT373_PHASE.with(|x|x.get()==2));
        #[cfg(test)]
        let sparse_rows373=torso.sparse_rows373.as_ref().filter(|_|row_request373
            && seed.is_none() && torso.candidates317.is_none() && simd320.is_none()
            && p.is_finite() && max_dist.is_finite() && max_dist>=0.
            && x0<=x1 && y0<=y1 && z0<=z1);
        #[cfg(test)]
        let mut stats373=[0u64;13];
        #[cfg(test)]
        if row_request373{
            if sparse_rows373.is_some(){stats373[4]=1;}else{stats373[12]=1;}
        }
        let point320=glam::Vec3A::from(p);
        let consider=|ti:usize,best_dist_sq:&mut f32,best_hit:&mut Option<(Vec3,[f32;3],usize)>|{
                        let (dx,dy,dz)=if let Some(bounds)=simd320{
                            let (lo,hi)=bounds[ti];
                            let d=(lo-point320).max(glam::Vec3A::ZERO).max(point320-hi);
                            (d.x,d.y,d.z)
                        }else{
                            let bmin=torso.tri_min[ti];let bmax=torso.tri_max[ti];
                            ((bmin.x-p.x).max(0.).max(p.x-bmax.x),
                             (bmin.y-p.y).max(0.).max(p.y-bmax.y),
                             (bmin.z-p.z).max(0.).max(p.z-bmax.z))
                        };
                        // Preserve the original left-to-right scalar square sum and tie test.
                        let bound=dx * dx + dy * dy + dz * dz;
                        if bound >= *best_dist_sq {return;}
                        if seed_ceiling.is_some_and(|ceiling|bound>ceiling) {
                            skipped.set(skipped.get()+1);return;
                        }
                        let tri = &self.torso_tris[ti];
                        let [a, b, c] = tri.corners.map(|ci| torso.verts[ci as usize]);
                        if hip_only && torso.cached_cross315.as_ref().map_or_else(||(b-a).cross(c-a).try_normalize(),|v|v[ti].1).is_none() {
                            return;
                        }
                        let (q, bary) = closest_point_on_triangle(p, a, b, c);
                        let d2 = p.distance_squared(q);
                        if d2 < *best_dist_sq {
                            *best_dist_sq = d2;
                            *best_hit = Some((q, bary, ti));
                        }
        };
        if let Some(cache)=torso.candidates317.as_ref(){
            let key=[x0,y0,z0,x1,y1,z1].into_iter().enumerate()
                .fold(0u64,|key,(i,v)|key|((v as u64)<<(i*8)));
            let mut cache=cache.lock().unwrap_or_else(|p|p.into_inner());
            #[cfg(test)] FIT317_COUNTS.with(|v|{let(h,m)=v.get();v.set(if cache.contains_key(&key){(h+1,m)}else{(h,m+1)});});
            // Avoid unbounded per-frame storage in arbitrary custom rigs.
            if cache.len()<512 || cache.contains_key(&key) {
                let ordered=cache.entry(key).or_insert_with(||{
                    let mut seen=vec![false;self.torso_tris.len()];
                    let mut candidates=Vec::new();
                    for cy in y0..=y1{for cz in z0..=z1{for cx in x0..=x1{
                        let cell=(cy*GRID_Z+cz)*GRID_X+cx;
                        let start=torso.cell_starts[cell] as usize;let end=torso.cell_starts[cell+1] as usize;
                        for &ti in &torso.cell_tris[start..end]{
                            if !seen[ti as usize]{seen[ti as usize]=true;candidates.push(ti);}
                        }
                    }}}
                    let blocks=if cached_blocks322() && candidates.iter().all(|&ti|torso.tri_min[ti as usize].is_finite() && torso.tri_max[ti as usize].is_finite()){
                        candidates.chunks(FIT322_BLOCK).map(|chunk|{
                            let mut lo=Vec3::splat(f32::INFINITY);let mut hi=Vec3::splat(f32::NEG_INFINITY);
                            for &ti in chunk{lo=lo.min(torso.tri_min[ti as usize]);hi=hi.max(torso.tri_max[ti as usize]);}
                            (lo,hi)
                        }).collect()
                    }else{Vec::new()};
                    OrderedCandidates322{ordered:candidates,blocks}
                });
                if ordered.blocks.is_empty() || !p.is_finite() || !best_dist_sq.is_finite(){
                    for &ti in ordered.ordered.iter(){let ti=ti as usize;if !hip_only || self.hip_tris[ti]{consider(ti,&mut best_dist_sq,&mut best_hit);}}
                }else{
                    for (chunk,&(lo,hi)) in ordered.ordered.chunks(FIT322_BLOCK).zip(&ordered.blocks){
                        let dx=(lo.x-p.x).max(0.).max(p.x-hi.x);
                        let dy=(lo.y-p.y).max(0.).max(p.y-hi.y);
                        let dz=(lo.z-p.z).max(0.).max(p.z-hi.z);
                        if dx*dx+dy*dy+dz*dz>=best_dist_sq{continue;}
                        for &ti in chunk{let ti=ti as usize;if !hip_only || self.hip_tris[ti]{consider(ti,&mut best_dist_sq,&mut best_hit);}}
                    }
                }
            }else{
                // Full cache: original order and deduplication, no extra retained data.
                let mut seen=vec![false;self.torso_tris.len()];
                for cy in y0..=y1{for cz in z0..=z1{for cx in x0..=x1{
                    let cell=(cy*GRID_Z+cz)*GRID_X+cx;
                    for &ti in &torso.cell_tris[torso.cell_starts[cell] as usize..torso.cell_starts[cell+1] as usize]{
                        let ti=ti as usize;
                        if (!hip_only || self.hip_tris[ti]) && !seen[ti]{seen[ti]=true;consider(ti,&mut best_dist_sq,&mut best_hit);}
                    }
                }}}
            }
        }else{
        // Zero-allocation stack bitset for up to 32,768 torso triangles; flat bitset fallback above 32,768.
        let mut stack_seen = [0u64; 512];
        let mut heap_seen: Vec<u64> = if multi_cell && self.torso_tris.len() > 32_768 {
            vec![0u64; (self.torso_tris.len() + 63) >> 6]
        } else {
            Vec::new()
        };

        #[cfg(test)]
        let row_done373=if let Some(rows)=sparse_rows373{
        for cy in y0..=y1 {
            for cz in z0..=z1 {
                let row=cy*GRID_Z+cz;
                let requested=SparseRows373::range(x0,x1);
                let occupied=rows.occupied[row]&requested;
                let dense=rows.dense[row]&requested;
                let n_requested=requested.count_ones() as u64;
                let n_occupied=occupied.count_ones() as u64;
                let n_dense=dense.count_ones() as u64;
                let n_empty=n_requested-n_occupied;
                stats373[5]+=1;stats373[6]+=n_requested;stats373[7]+=n_empty;
                stats373[8]+=n_occupied-n_dense;stats373[9]+=n_dense;
                // Census executes the complete original row, never times a
                // win. Timing/witness candidate skips EXACTLY empty cells.
                let mut pending=if row_mode373==1{requested}else{
                    stats373[10]+=n_empty;occupied
                };
                while pending!=0 {
                    let cx=pending.trailing_zeros() as usize;
                    pending&=pending-1; // ascending x, no triangle reordering
                    let cell = (cy * GRID_Z + cz) * GRID_X + cx;
                    let start = torso.cell_starts[cell] as usize;
                    let end = torso.cell_starts[cell + 1] as usize;
                    #[cfg(test)]
                    if let Some(blocks)=cell_blocks372{
                        let cell_blocks=blocks.cell(cell);
                        if !cell_blocks.is_empty(){
                            stats372[5]+=1;
                            for b in cell_blocks{
                                stats372[6]+=1;
                                // Componentwise min/max enclosure of all child
                                // triangle AABBs. Same nonnegative scalar float
                                // operations and order as stock 'consider'.
                                let dx=(b.lo.x-p.x).max(0.).max(p.x-b.hi.x);
                                let dy=(b.lo.y-p.y).max(0.).max(p.y-b.hi.y);
                                let dz=(b.lo.z-p.z).max(0.).max(p.z-b.hi.z);
                                let lower=dx*dx+dy*dy+dz*dz;
                                if lower.is_finite() && best_dist_sq.is_finite() && lower>=best_dist_sq{
                                    // All original child bounds would reject.
                                    // Omitting seen marks is safe: best only
                                    // decreases, so a duplicate in a later cell
                                    // can never win. No new tie rule, no epsilon.
                                    stats372[7]+=1;stats372[8]+=(b.end-b.start) as u64;
                                    continue;
                                }
                                for &ti_u32 in &torso.cell_tris[b.start..b.end]{
                                    let ti=ti_u32 as usize;
                                    if hip_only && !self.hip_tris[ti]{continue;}
                                    if multi_cell{
                                        let word=ti>>6;let mask=1u64<<(ti&63);
                                        let seen=if heap_seen.is_empty(){&mut stack_seen[word]}else{&mut heap_seen[word]};
                                        if (*seen & mask)!=0{continue;}
                                        *seen|=mask;
                                    }
                                    // Exactly the unmodified authored narrow phase.
                                    consider(ti,&mut best_dist_sq,&mut best_hit);
                                }
                            }
                            continue;
                        }
                        stats372[9]+=1;
                    }
                    for &ti_u32 in &torso.cell_tris[start..end] {
                        let ti = ti_u32 as usize;
                        if hip_only && !self.hip_tris[ti] {
                            continue;
                        }
                        if multi_cell {
                            let word = ti >> 6;
                            let mask = 1u64 << (ti & 63);
                            let seen = if heap_seen.is_empty() {
                                &mut stack_seen[word]
                            } else {
                                &mut heap_seen[word]
                            };
                            if (*seen & mask) != 0 {
                                continue;
                            }
                            *seen |= mask;
                        }
                        consider(ti,&mut best_dist_sq,&mut best_hit);
                    }
                }
            }
        }
            true
        }else{false};
        #[cfg(not(test))]
        let row_done373=false;
        if !row_done373{
        for cy in y0..=y1 {
            for cz in z0..=z1 {
                for cx in x0..=x1 {
                    let cell = (cy * GRID_Z + cz) * GRID_X + cx;
                    let start = torso.cell_starts[cell] as usize;
                    let end = torso.cell_starts[cell + 1] as usize;
                    #[cfg(test)]
                    if let Some(blocks)=cell_blocks372{
                        let cell_blocks=blocks.cell(cell);
                        if !cell_blocks.is_empty(){
                            stats372[5]+=1;
                            for b in cell_blocks{
                                stats372[6]+=1;
                                // Componentwise min/max enclosure of all child
                                // triangle AABBs. Same nonnegative scalar float
                                // operations and order as stock 'consider'.
                                let dx=(b.lo.x-p.x).max(0.).max(p.x-b.hi.x);
                                let dy=(b.lo.y-p.y).max(0.).max(p.y-b.hi.y);
                                let dz=(b.lo.z-p.z).max(0.).max(p.z-b.hi.z);
                                let lower=dx*dx+dy*dy+dz*dz;
                                if lower.is_finite() && best_dist_sq.is_finite() && lower>=best_dist_sq{
                                    // All original child bounds would reject.
                                    // Omitting seen marks is safe: best only
                                    // decreases, so a duplicate in a later cell
                                    // can never win. No new tie rule, no epsilon.
                                    stats372[7]+=1;stats372[8]+=(b.end-b.start) as u64;
                                    continue;
                                }
                                for &ti_u32 in &torso.cell_tris[b.start..b.end]{
                                    let ti=ti_u32 as usize;
                                    if hip_only && !self.hip_tris[ti]{continue;}
                                    if multi_cell{
                                        let word=ti>>6;let mask=1u64<<(ti&63);
                                        let seen=if heap_seen.is_empty(){&mut stack_seen[word]}else{&mut heap_seen[word]};
                                        if (*seen & mask)!=0{continue;}
                                        *seen|=mask;
                                    }
                                    // Exactly the unmodified authored narrow phase.
                                    consider(ti,&mut best_dist_sq,&mut best_hit);
                                }
                            }
                            continue;
                        }
                        stats372[9]+=1;
                    }
                    for &ti_u32 in &torso.cell_tris[start..end] {
                        let ti = ti_u32 as usize;
                        if hip_only && !self.hip_tris[ti] {
                            continue;
                        }
                        if multi_cell {
                            let word = ti >> 6;
                            let mask = 1u64 << (ti & 63);
                            let seen = if heap_seen.is_empty() {
                                &mut stack_seen[word]
                            } else {
                                &mut heap_seen[word]
                            };
                            if (*seen & mask) != 0 {
                                continue;
                            }
                            *seen |= mask;
                        }
                        consider(ti,&mut best_dist_sq,&mut best_hit);
                    }
                }
            }
        }
        }


        }

        #[cfg(test)]
        if block_request372{fit372_add(stats372);}
        #[cfg(test)]
        if row_request373{fit373_add(stats373);}
        #[cfg(test)]
        if seed.is_some() {FIT361_COUNTS.with(|v|{
            let mut a=v.get();a[1]+=1;a[2]+=usize::from(seed_ceiling.is_some());a[3]+=skipped.get();v.set(a);
        });}
        let (q_star, bary, ti) = best_hit?;
        let tri = &self.torso_tris[ti];
        let welds = tri.welds;
        let n_interp = torso.weld_normals[welds[0] as usize] * bary[0]
            + torso.weld_normals[welds[1] as usize] * bary[1]
            + torso.weld_normals[welds[2] as usize] * bary[2];
        let n_star = n_interp.try_normalize().or_else(|| {
            if hip_only {
                let [a, b, c] = tri.corners.map(|i| torso.verts[i as usize]);
                torso.cached_cross315.as_ref().map_or_else(||(b-a).cross(c-a).try_normalize(),|v|v[ti].1)
            } else {
                None
            }
        })?;
        Some((q_star, n_star, ti))
    }

    fn contact(&self, torso: &PosedTorso, cand: &ActiveWeld, p: Vec3, limit: f32) -> Option<(Vec3, Vec3)> {
        #[cfg(test)] let _tick316=profile316::scope(5);
        let Some(id) = cand.body_triangle else { return self.query_closest_torso(torso, p, limit); };
        let tri = &self.torso_tris[id];
        let [a, b, c] = tri.corners.map(|i| torso.verts[i as usize]);
        let (q, bary) = closest_point_on_triangle(p, a, b, c);
        let n = tri.welds.iter().zip(bary).map(|(&w, f)| torso.weld_normals[w as usize] * f)
            .sum::<Vec3>().try_normalize()?;
        let delta = p - q;
        // A loose panel can slide off its bind triangle. Its tangent plane ends there.
        (delta.length_squared() <= limit * limit &&
            delta.reject_from_normalized(n).length_squared() < (0.008 * self.metre).powi(2)).then_some((q, n))
    }

    /// Keep a posed lining on the inward side of its own outer shell, without moving the shell.
    pub fn apply_shell_guard(&self, part_index: usize, points: &mut [Vec3]) -> bool {
        #[cfg(test)] let _tick316=profile316::scope(7);
        self.shell_guards.get(&part_index).is_some_and(|guard| guard.apply(points))
    }

    /// Push indexed skirt vertices and sampled face interiors clear of the posed hip/glute skin.
    pub fn apply_skirt_skin_guard(&self, torso: &PosedTorso, points: &mut [Vec3], indices: &[u32], margin: f32) {
        let mode=mode495();
        if mode==1{
            let mut candidate=points.to_vec();
            self.skirt_guard_stock495(torso,points,indices,margin);
            self.skirt_guard495(torso,&mut candidate,indices,margin,true);
            assert!(same495(points,&candidate),"GARMENT495 skirt current-state mismatch");
            attest495("skirt",Some(points));
        }else if mode==3{self.skirt_guard495(torso,points,indices,margin,true);}
        else{self.skirt_guard_stock495(torso,points,indices,margin);}
    }
    fn skirt_guard_stock495(&self, torso: &PosedTorso, points: &mut [Vec3], indices: &[u32], margin: f32) {
        #[cfg(test)] let _tick316=profile316::scope(1);
        if !margin.is_finite() || margin < 0.0 || !torso.hip_aabb_min.x.is_finite() {
            return;
        }
        let reach = (0.035 * self.metre).max(margin);
        let hip_lo = torso.hip_aabb_min - Vec3::splat(reach);
        let hip_hi = torso.hip_aabb_max + Vec3::splat(reach);

        // Zero-allocation fast AABB early-exit when no skirt triangle overlaps the hip bounds.
        let mut overlaps_hip = false;
        for tri in indices.chunks_exact(3) {
            let [Some(&a), Some(&b), Some(&c)] = [
                points.get(tri[0] as usize),
                points.get(tri[1] as usize),
                points.get(tri[2] as usize),
            ] else {
                continue;
            };
            if !a.is_finite() || !b.is_finite() || !c.is_finite() {
                continue;
            }
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            if !lo.cmpgt(hip_hi).any() && !hi.cmplt(hip_lo).any() {
                overlaps_hip = true;
                break;
            }
        }
        if !overlaps_hip {
            return;
        }

        let tangent_limit_sq = (0.012 * self.metre).powi(2);
        let pushout = |pt: Vec3| {
            let (q, n, _) = self.closest_body_triangle(torso, pt, reach, true)?;
            let delta = pt - q;
            let clearance = delta.dot(n);
            let shift = margin - clearance;
            // Do not extend the face plane far past the edge of the hip patch.
            (shift > 0.0 && (delta - clearance * n).length_squared() <= tangent_limit_sq)
                .then_some(n * shift)
        };
        let max_push = |slot: &mut Vec3, delta: Vec3| {
            let len = delta.length();
            if len <= 0.0 {
                return;
            }
            let dir = delta / len;
            let excess = len - slot.dot(dir);
            if excess > 0.0 {
                *slot += dir * excess;
            }
        };

        // Quantize positions to 0.05 mm so coincident UV-seam duplicates share one weld key.
        let inv_q = 1.0 / (0.00005 * self.metre).max(1e-7);
        let key_of = |p: Vec3| -> [i32; 3] {
            [
                (p.x * inv_q).round() as i32,
                (p.y * inv_q).round() as i32,
                (p.z * inv_q).round() as i32,
            ]
        };

        // Pass 1: per-weld vertex clearance (non-mutating).
        let mut pass1_disp: HashMap<[i32; 3], Vec3> = HashMap::new();
        for &idx in indices {
            let Some(&p) = points.get(idx as usize) else { continue; };
            if !p.is_finite() || p.cmplt(hip_lo).any() || p.cmpgt(hip_hi).any() {
                continue;
            }
            let key = key_of(p);
            if pass1_disp.contains_key(&key) {
                continue;
            }
            // Stepping out of one facet may reveal contact with its neighbor.
            let mut cur = p;
            for _ in 0..4 {
                let Some(delta) = pushout(cur) else { break; };
                cur += delta;
            }
            pass1_disp.insert(key, cur - p);
        }

        // Pass 2: coarse face-interior clearance accumulated per weld without compounding.
        // Fine triangles (< 1.8 cm max edge) have sub-millimeter chord sag over hip curvature,
        // so Pass 1 vertex clearance is already sufficient.
        let min_coarse_edge_sq = (0.018 * self.metre).powi(2);
        let mut pass2_disp: HashMap<[i32; 3], Vec3> = HashMap::new();
        for tri in indices.chunks_exact(3) {
            let corners = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let [i, j, k] = corners;
            if i == j || j == k || k == i {
                continue;
            }
            let [Some(&a0), Some(&b0), Some(&c0)] = corners.map(|ci| points.get(ci)) else { continue; };
            if !a0.is_finite() || !b0.is_finite() || !c0.is_finite() {
                continue;
            }
            let max_edge_sq = a0
                .distance_squared(b0)
                .max(b0.distance_squared(c0))
                .max(c0.distance_squared(a0));
            if max_edge_sq < min_coarse_edge_sq {
                continue;
            }
            let lo = a0.min(b0).min(c0);
            let hi = a0.max(b0).max(c0);
            if lo.cmpgt(hip_hi).any() || hi.cmplt(hip_lo).any() {
                continue;
            }
            let ka = key_of(a0);
            let kb = key_of(b0);
            let kc = key_of(c0);
            let a = a0 + pass1_disp.get(&ka).copied().unwrap_or(Vec3::ZERO);
            let b = b0 + pass1_disp.get(&kb).copied().unwrap_or(Vec3::ZERO);
            let c = c0 + pass1_disp.get(&kc).copied().unwrap_or(Vec3::ZERO);
            let samples = [(a + b + c) / 3.0, a.lerp(b, 0.5), b.lerp(c, 0.5), c.lerp(a, 0.5)];
            let mut offset = Vec3::ZERO;
            for sample in samples {
                if let Some(delta) = pushout(sample) {
                    max_push(&mut offset, delta);
                }
            }
            if offset != Vec3::ZERO {
                for key in [ka, kb, kc] {
                    max_push(pass2_disp.entry(key).or_insert(Vec3::ZERO), offset);
                }
            }
        }

        if pass1_disp.values().all(|&d| d == Vec3::ZERO) && pass2_disp.is_empty() {
            return;
        }

        // Pass 3: apply accumulated weld displacements in one clean pass.
        let mut applied = vec![false; points.len()];
        for &idx in indices {
            let i = idx as usize;
            let Some(p) = points.get_mut(i) else { continue; };
            if applied[i] || !p.is_finite() {
                continue;
            }
            applied[i] = true;
            let key = key_of(*p);
            let delta = pass1_disp.get(&key).copied().unwrap_or(Vec3::ZERO)
                + pass2_disp.get(&key).copied().unwrap_or(Vec3::ZERO);
            if delta != Vec3::ZERO {
                *p += delta;
            }
        }
    }

    fn skirt_guard495(&self, torso: &PosedTorso, points: &mut [Vec3], indices: &[u32], margin: f32, parallel:bool) {
        #[cfg(test)] let _tick316=profile316::scope(1);
        if !margin.is_finite() || margin < 0.0 || !torso.hip_aabb_min.x.is_finite() {
            return;
        }
        let reach = (0.035 * self.metre).max(margin);
        let hip_lo = torso.hip_aabb_min - Vec3::splat(reach);
        let hip_hi = torso.hip_aabb_max + Vec3::splat(reach);

        // Zero-allocation fast AABB early-exit when no skirt triangle overlaps the hip bounds.
        let mut overlaps_hip = false;
        for tri in indices.chunks_exact(3) {
            let [Some(&a), Some(&b), Some(&c)] = [
                points.get(tri[0] as usize),
                points.get(tri[1] as usize),
                points.get(tri[2] as usize),
            ] else {
                continue;
            };
            if !a.is_finite() || !b.is_finite() || !c.is_finite() {
                continue;
            }
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            if !lo.cmpgt(hip_hi).any() && !hi.cmplt(hip_lo).any() {
                overlaps_hip = true;
                break;
            }
        }
        if !overlaps_hip {
            return;
        }

        let tangent_limit_sq = (0.012 * self.metre).powi(2);
        let pushout = |pt: Vec3| {
            let (q, n, _) = self.closest_body_triangle(torso, pt, reach, true)?;
            let delta = pt - q;
            let clearance = delta.dot(n);
            let shift = margin - clearance;
            // Do not extend the face plane far past the edge of the hip patch.
            (shift > 0.0 && (delta - clearance * n).length_squared() <= tangent_limit_sq)
                .then_some(n * shift)
        };
        let max_push = |slot: &mut Vec3, delta: Vec3| {
            let len = delta.length();
            if len <= 0.0 {
                return;
            }
            let dir = delta / len;
            let excess = len - slot.dot(dir);
            if excess > 0.0 {
                *slot += dir * excess;
            }
        };

        // Quantize positions to 0.05 mm so coincident UV-seam duplicates share one weld key.
        let inv_q = 1.0 / (0.00005 * self.metre).max(1e-7);
        let key_of = |p: Vec3| -> [i32; 3] {
            [
                (p.x * inv_q).round() as i32,
                (p.y * inv_q).round() as i32,
                (p.z * inv_q).round() as i32,
            ]
        };

        // Pass 1: per-weld vertex clearance (non-mutating).
        let mut pass1_disp: HashMap<[i32; 3], Vec3> = HashMap::new();
        static WORKERS495:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let parallel=parallel && torso.candidates317.is_none()
            && *WORKERS495.get_or_init(||std::thread::available_parallelism().is_ok_and(|n|n.get()>=4));
        if parallel {
            // First-encounter representative is exactly the stock order; no
            // averaging of quantized seam vertices, no change to iteration count.
            let mut jobs=Vec::<([i32;3],Vec3)>::new();
            for &idx in indices{
                let Some(&p)=points.get(idx as usize) else{continue;};
                if !p.is_finite()||p.cmplt(hip_lo).any()||p.cmpgt(hip_hi).any(){continue;}
                let key=key_of(p);
                if let std::collections::hash_map::Entry::Vacant(e)=pass1_disp.entry(key){
                    e.insert(Vec3::ZERO);jobs.push((key,p));
                }
            }
            let solve=|job:&([i32;3],Vec3)| {
                let p=job.1;let mut cur=p;
                for _ in 0..4{let Some(delta)=pushout(cur) else{break;};cur+=delta;}
                (job.0,cur-p)
            };
            if jobs.len()>=64 {
                let at=std::time::Instant::now();
                let mid=jobs.len()/2;let (left,right)=jobs.split_at(mid);
                let (a,b)=std::thread::scope(|scope|{
                    let solve=&solve;
                    let worker=scope.spawn(move||left.iter().map(solve).collect::<Vec<_>>());
                    let b=right.iter().map(solve).collect::<Vec<_>>();
                    (worker.join().expect("GARMENT495 vertex worker"),b)
                });
                for (key,d) in a.into_iter().chain(b){*pass1_disp.get_mut(&key).expect("first encounter")=d;}
                static PAID:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                PAID.get_or_init(||eprintln!("GARMENT495 PAID skirt_vertex jobs={} workers=2 whole_scoped_merge_us={}",jobs.len(),at.elapsed().as_micros()));
            }else{
                for j in &jobs{let (key,d)=solve(j);*pass1_disp.get_mut(&key).expect("first encounter")=d;}
            }
        }else{
        for &idx in indices {
            let Some(&p) = points.get(idx as usize) else { continue; };
            if !p.is_finite() || p.cmplt(hip_lo).any() || p.cmpgt(hip_hi).any() {
                continue;
            }
            let key = key_of(p);
            if pass1_disp.contains_key(&key) {
                continue;
            }
            // Stepping out of one facet may reveal contact with its neighbor.
            let mut cur = p;
            for _ in 0..4 {
                let Some(delta) = pushout(cur) else { break; };
                cur += delta;
            }
            pass1_disp.insert(key, cur - p);
        }

        }

        // Pass 2: coarse face-interior clearance accumulated per weld without compounding.
        // Fine triangles (< 1.8 cm max edge) have sub-millimeter chord sag over hip curvature,
        // so Pass 1 vertex clearance is already sufficient.
        let min_coarse_edge_sq = (0.018 * self.metre).powi(2);
        let mut pass2_disp: HashMap<[i32; 3], Vec3> = HashMap::new();
        let prepare_face=|tri:&[u32]|->Option<([[i32;3];3],[Vec3;4])>{
            let corners = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let [i, j, k] = corners;
            if i == j || j == k || k == i {
                return None;
            }
            let [Some(&a0), Some(&b0), Some(&c0)] = corners.map(|ci| points.get(ci)) else { return None; };
            if !a0.is_finite() || !b0.is_finite() || !c0.is_finite() {
                return None;
            }
            let max_edge_sq = a0
                .distance_squared(b0)
                .max(b0.distance_squared(c0))
                .max(c0.distance_squared(a0));
            if max_edge_sq < min_coarse_edge_sq {
                return None;
            }
            let lo = a0.min(b0).min(c0);
            let hi = a0.max(b0).max(c0);
            if lo.cmpgt(hip_hi).any() || hi.cmplt(hip_lo).any() {
                return None;
            }
            let ka = key_of(a0);
            let kb = key_of(b0);
            let kc = key_of(c0);
            let a = a0 + pass1_disp.get(&ka).copied().unwrap_or(Vec3::ZERO);
            let b = b0 + pass1_disp.get(&kb).copied().unwrap_or(Vec3::ZERO);
            let c = c0 + pass1_disp.get(&kc).copied().unwrap_or(Vec3::ZERO);
            let samples = [(a + b + c) / 3.0, a.lerp(b, 0.5), b.lerp(c, 0.5), c.lerp(a, 0.5)];
            Some(([ka,kb,kc],samples))
        };
        let solve_face=|(keys,samples):([[i32;3];3],[Vec3;4])| {
            let mut offset = Vec3::ZERO;
            for sample in samples {
                if let Some(delta) = pushout(sample) {
                    max_push(&mut offset, delta);
                }
            }
            (offset!=Vec3::ZERO).then_some((keys,offset))
        };
        let mut merge=|(keys,offset):([[i32;3];3],Vec3)|{
            for key in keys{max_push(pass2_disp.entry(key).or_insert(Vec3::ZERO),offset);}
        };
        // Each face query reads immutable posed points and completed pass 1.
        // Merge in original triangle order (including duplicate keys); order
        // of max_push remains identical. Coarse predicate is not changed.
        if parallel {
            let jobs=indices.chunks_exact(3).filter_map(prepare_face).collect::<Vec<_>>();
            // 64 actual coarse faces imply 256 nearest-surface queries.
            // Do not spawn merely for many triangles rejected by cheap tests.
            if jobs.len()>=64 {
                let at=std::time::Instant::now();
                let mid=jobs.len()/2;let (left,right)=jobs.split_at(mid);
                let (a,b)=std::thread::scope(|scope|{
                    let solve_face=&solve_face;
                    let worker=scope.spawn(move||left.iter().copied().filter_map(solve_face).collect::<Vec<_>>());
                    let b=right.iter().copied().filter_map(solve_face).collect::<Vec<_>>();
                    (worker.join().expect("GARMENT495 face worker"),b)
                });
                for x in a.into_iter().chain(b){merge(x);}
                static PAID:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                PAID.get_or_init(||eprintln!("GARMENT495 PAID skirt_face jobs={} workers=2 whole_scoped_merge_us={}",jobs.len(),at.elapsed().as_micros()));
            }else{for x in jobs.into_iter().filter_map(solve_face){merge(x);}}
        }else{for x in indices.chunks_exact(3).filter_map(prepare_face).filter_map(solve_face){merge(x);}}

        if pass1_disp.values().all(|&d| d == Vec3::ZERO) && pass2_disp.is_empty() {
            return;
        }

        // Pass 3: apply accumulated weld displacements in one clean pass.
        let mut applied = vec![false; points.len()];
        for &idx in indices {
            let i = idx as usize;
            let Some(p) = points.get_mut(i) else { continue; };
            if applied[i] || !p.is_finite() {
                continue;
            }
            applied[i] = true;
            let key = key_of(*p);
            let delta = pass1_disp.get(&key).copied().unwrap_or(Vec3::ZERO)
                + pass2_disp.get(&key).copied().unwrap_or(Vec3::ZERO);
            if delta != Vec3::ZERO {
                *p += delta;
            }
        }
    }

    /// Evaluate posed skin clearance, then keep the lining behind the final outer shell
    /// without pushing any lining vertex back through the body skin.
    /// Returns `None` if neither guard changes any vertices.
    pub(super) fn with_contact_worker359<R>(&self, torso:Option<&PosedTorso>, qa_route:bool,
        run:impl FnOnce(Option<&ContactWorker359>)->R)->R {
        #[cfg(test)] let qa_route=qa_route || FIT359_TEST.with(|v|v.get());
        if qa_route && std::thread::available_parallelism().is_ok_and(|n|n.get()>=4) {
            if let Some(torso)=torso.filter(|t|t.candidates317.is_none()) {
                return std::thread::scope(|scope|{
                    let (tx,rx)=std::sync::mpsc::sync_channel::<ContactJob359>(1);
                    let worker=scope.spawn(move||{
                        while let Ok(job)=rx.recv(){
                            let hits=job.points.into_iter().map(|(w,cand,point)|
                                (w,point,self.contact(torso,&cand,point,job.limit))).collect();
                            if job.reply.send(hits).is_err(){break;}
                        }
                    });
                    let tx=ContactWorker359(tx);
                    let out=run(Some(&tx));
                    drop(tx);
                    worker.join().expect("garment contact worker");
                    out
                });
            }
        }
        let _=torso;
        run(None)
    }

    pub fn apply(
        &self,
        part_index: usize,
        torso: &PosedTorso,
        src_points: &[Vec3],
    ) -> Option<Vec<Vec3>> {
        self.apply_with_contact_worker359(part_index,torso,src_points,None)
    }

    pub(super) fn apply_with_contact_worker359(
        &self,
        part_index: usize,
        torso: &PosedTorso,
        src_points: &[Vec3],
        worker:Option<&ContactWorker359>,
    ) -> Option<Vec<Vec3>> {
        #[cfg(test)] let _tick316=profile316::scope(2);
        #[cfg(all(not(test),feature="room-dev"))]
        if self.garments.contains_key(&part_index) || self.shell_guards.contains_key(&part_index){
            repeat377::part(self,part_index,src_points);
        }
        let mut fitted = self.garments.get(&part_index).and_then(|part| {
            let fitted = self.fit_vertices(part, torso, src_points,worker);
            if let Some(surface) = &part.surface {
                let points = fitted.as_deref().unwrap_or(src_points);
                if let Some(corrected) = surface.resolve(points, torso, self) {
                    return Some(corrected);
                }
            }
            fitted
        });
        if let Some(guard) = self.shell_guards.get(&part_index) {
            let min_skin = 0.0005 * self.metre;
            let reach = 0.03 * self.metre;
            let shifts = guard.collect_clamped_shifts(
                fitted.as_deref().unwrap_or(src_points),
                |p, delta| {
                    let p_new = p + delta;
                    let Some((q, sn)) = self.query_closest_torso(torso, p_new, reach) else {
                        return 1.0;
                    };
                    let d1 = (p_new - q).dot(sn);
                    if d1 >= min_skin {
                        return 1.0;
                    }
                    let d0 = (p - q).dot(sn);
                    if d0 <= min_skin {
                        0.0
                    } else {
                        ((d0 - min_skin) / (d0 - d1)).clamp(0.0, 1.0)
                    }
                },
            );
            if !shifts.is_empty() {
                let points = fitted.get_or_insert_with(|| src_points.to_vec());
                for (pair_idx, delta) in shifts {
                    guard.pairs[pair_idx].shift(points, delta);
                }
            }
        }
        fitted
    }

    fn fit_vertices(&self, gpart: &GarmentPart, torso: &PosedTorso, src_points: &[Vec3], worker:Option<&ContactWorker359>) -> Option<Vec<Vec3>> {
        let mode=mode495();
        if mode==1{
            assert!(worker.is_none(),"GARMENT495 requires original contact route");
            let stock=self.fit_vertices495(gpart,torso,src_points,worker,false);
            let candidate=self.fit_vertices495(gpart,torso,src_points,worker,true);
            assert!(match (&stock,&candidate){(None,None)=>true,(Some(a),Some(b))=>same495(a,b),_=>false},"GARMENT495 upper current-state mismatch");
            attest495("prefix",stock.as_deref());
            stock
        }else{self.fit_vertices495(gpart,torso,src_points,worker,mode==2)}
    }
    fn fit_vertices495(&self, gpart: &GarmentPart, torso: &PosedTorso, src_points: &[Vec3], worker:Option<&ContactWorker359>, prefix:bool) -> Option<Vec<Vec3>> {
        #[cfg(test)] let _tick316=profile316::scope(3);
        let cached_prefix=prefix || cached_contacts318();
        let max_query_dist = 0.042 * self.metre;
        let max_shift = 0.025 * self.metre;

        // Contacts for distinct welds query immutable posed triangles. Preserve
        // original weld order and all subsequent smoothing/tie calculations.
        // The optional cell cache is not shared across worker queries.
        let contacts331=if parallel_contacts331() && torso.candidates317.is_none() && gpart.active_welds.len()>=256
            && std::thread::available_parallelism().is_ok_and(|n|n.get()>=4) {
            let mut result=vec![None;gpart.active_welds.len()];
            let mid=result.len()/2;
            let (left,right)=result.split_at_mut(mid);
            let fill=|start:usize,dst:&mut [Option<(Vec3,Vec3)>]|{
                for (i,slot) in dst.iter_mut().enumerate(){
                    let cand=&gpart.active_welds[start+i];
                    *slot=src_points.get(cand.rep_vertex).and_then(|&p|self.contact(torso,cand,p,max_query_dist));
                }
            };
            std::thread::scope(|scope|{let fill_left=&fill;scope.spawn(move || fill_left(0,left));fill(mid,right);});
            FIT331_BATCHES.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            Some(result)
        }else{None};
        let contact331=|idx:usize,cand:&ActiveWeld,p:Vec3| match contacts331.as_ref(){
            Some(values)=>values[idx],
            None=>self.contact(torso,cand,p,max_query_dist),
        };
        #[cfg(test)] let seed_mode361=FIT361_MODE.with(|v|v.get());
        #[cfg(not(test))] let seed_mode361=0;
        let mut initial361=(seed_mode361!=0 && contacts331.is_none() && worker.is_none())
            .then(||vec![None;gpart.active_welds.len()]);
        let mut deltas: Option<Vec<Vec3>> = None;
        let mut weld_bounds: Option<Vec<Option<(Vec3, f32)>>> = None; let mut previous318=cached_prefix.then(||Vec::with_capacity(gpart.active_welds.len()));

        for (w_idx, cand) in gpart.active_welds.iter().enumerate() {
            let Some(&pv) = src_points.get(cand.rep_vertex) else {
                if let Some(cache)=previous318.as_mut(){cache.push(None);}
                continue;
            };
            let initial=if let Some(seeds)=initial361.as_mut().filter(|_|cand.body_triangle.is_none()){
                self.closest_triangle(torso,pv,max_query_dist).map(|(q,n,ti)|{
                    seeds[w_idx]=Some(ti);(q,n)
                })
            } else {contact331(w_idx,cand,pv)};
            let Some((q_star, n_star)) = initial else {
                if let Some(cache)=previous318.as_mut(){cache.push(None);}
                continue;
            };
            let d = (pv - q_star).dot(n_star);
            let req_raw = cand.c0 - d;
            if let Some(cache)=previous318.as_mut(){cache.push(Some((n_star,req_raw)));}
            if req_raw > 0.0 {
                let req = req_raw.min(max_shift);
                if deltas.is_none() {
                    let mut b_buf=if let Some(mut cache)=previous318.take(){
                        debug_assert_eq!(cache.len(),w_idx+1);
                        if prefix&&w_idx>0{
                            static PAID:std::sync::OnceLock<()>=std::sync::OnceLock::new();
                            PAID.get_or_init(||eprintln!("GARMENT495 PAID prefix saved_queries={w_idx} same_current_torso=true"));
                        }
                        #[cfg(test)] FIT318_REUSED.with(|v|v.set(v.get()+w_idx));
                        #[cfg(all(not(test),feature="room-dev"))]
                        if repeat377::active(self) {
                            assert!(worker.is_none() && contacts331.is_none()
                                && initial361.is_none() && torso.candidates317.is_none()
                                && torso.simd_bounds320.is_none(),
                                "Repeat377 witness requires stock query path");
                            let prefix=w_idx;
                            for prev_idx in 0..prefix {
                                let prev_cand=&gpart.active_welds[prev_idx];
                                let stock=src_points.get(prev_cand.rep_vertex).and_then(|&ppv|
                                    contact331(prev_idx,prev_cand,ppv).map(|(pq,pn)|
                                        (pn,prev_cand.c0-(ppv-pq).dot(pn))));
                                assert_eq!(repeat377::contact_bits(cache[prev_idx]),
                                    repeat377::contact_bits(stock),
                                    "Repeat377 same-current prefix result mismatch");
                            }
                            repeat377::prefix(self,prefix);
                        }
                        cache.resize(gpart.active_welds.len(),None);
                        cache
                    }else{vec![None;gpart.active_welds.len()]};
                    if !cached_prefix{for prev_idx in 0..w_idx {
                        let prev_cand = &gpart.active_welds[prev_idx];
                        if let Some(&ppv) = src_points.get(prev_cand.rep_vertex) {
                            if let Some((pq, pn)) = contact331(prev_idx,prev_cand,ppv) {
                                b_buf[prev_idx] = Some((pn, prev_cand.c0 - (ppv - pq).dot(pn)));
                            }
                        }
                    }
                    } weld_bounds = Some(b_buf);
                    deltas = Some(vec![Vec3::ZERO; gpart.total_smooth_welds]);
                }
                deltas.as_mut().unwrap()[w_idx] = n_star * req;
                weld_bounds.as_mut().unwrap()[w_idx] = Some((n_star, req));
            } else if let Some(b_buf) = weld_bounds.as_mut() {
                b_buf[w_idx] = Some((n_star, req_raw));
            }
        }

        let mut deltas = deltas?;
        let weld_bounds = weld_bounds.unwrap();
        let inv_two_r_min = 1.0 / (2.0 * 0.08 * self.metre);

        // 2-pass weld-coherent Jacobi Laplacian smoothing with curved-surface clearance re-enforcement.
        let mut next_deltas = deltas.clone();
        for _ in 0..2 {
            for w in 0..gpart.total_smooth_welds {
                let deg = gpart.full_degree[w];
                if deg == 0 {
                    next_deltas[w] = deltas[w];
                    continue;
                }
                let nbr_sum: Vec3 = gpart.neighbors[w].iter().map(|&nb| deltas[nb]).sum();
                let nbr_avg = nbr_sum / deg as f32;
                let mut d_next = deltas[w] * 0.5 + nbr_avg * 0.5;
                if d_next != Vec3::ZERO {
                    if let Some(Some((n_star, req))) = weld_bounds.get(w) {
                        let proj = d_next.dot(*n_star);
                        let tang_sq = (d_next - *n_star * proj).length_squared();
                        let floor = (*req + tang_sq * inv_two_r_min).min(max_shift);
                        if proj < floor {
                            d_next += *n_star * (floor - proj);
                        }
                    }
                }
                next_deltas[w] = d_next;
            }
            std::mem::swap(&mut deltas, &mut next_deltas);
        }

        // Exact post-smoothing re-projection at `pv + deltas[w]` for shifted candidate welds so
        // 10+ mm pushouts over bent/faceted torso triangles have zero tangent-linearization deficit.
        #[cfg(test)]
        let probe354=FIT354_TEST.with(|v|v.get()) || worker.is_some();
        #[cfg(not(test))]
        let probe354=worker.is_some();
        // One immutable torso and disjoint output ranges. Keep actual case
        // math and final vertex-group scatter in original order.
        let mut grid=[0usize;2];
        let mut actual=0usize;
        let n=gpart.active_welds.len();
        let mid=n/2;
        if probe354 {
            for (w,(cand,&dw)) in gpart.active_welds.iter().zip(&deltas[..n]).enumerate() {
                if dw!=Vec3::ZERO && src_points.get(cand.rep_vertex).is_some() {
                    actual+=1;
                    if cand.body_triangle.is_none(){grid[usize::from(w>=mid)]+=1;}
                }
            }
        }
        let fill354=|base:usize,dst:&mut [Vec3]| {
            for (w, slot) in dst.iter_mut().enumerate() {
                    let cand=&gpart.active_welds[base+w];
                let dw = *slot;
                if dw == Vec3::ZERO {
                    continue;
                }
                let Some(&pv) = src_points.get(cand.rep_vertex) else {
                    continue;
                };
                let p_shifted = pv + dw;
                let seed=initial361.as_ref().and_then(|uv|uv[base+w]);
                let result=if let Some(seed)=seed {
                    let hit=self.closest_body_triangle_seed361(torso,p_shifted,max_query_dist,false,Some(seed));
                    #[cfg(test)]
                    if seed_mode361==2 {
                        let exact=|hit:Option<(Vec3,Vec3,usize)>|hit.map(|(q,n,id)|(q.to_array().map(f32::to_bits),n.to_array().map(f32::to_bits),id));
                        let same=|p:Vec3|assert_eq!(
                            exact(self.closest_body_triangle(torso,p,max_query_dist,false)),
                            exact(self.closest_body_triangle_seed361(torso,p,max_query_dist,false,Some(seed))));
                        same(p_shifted);
                        let active=p_shifted-torso.aabb_min;
                        let edge=torso.aabb_min.x+(active.x*torso.inv_cell.x).round()/torso.inv_cell.x-max_query_dist;
                        let step=torso.inv_cell.x.recip()*1.0e-6;
                        for x in [edge-step,edge,edge+step] {same(Vec3::new(x,p_shifted.y,p_shifted.z));}
                        FIT361_COUNTS.with(|v|{let mut a=v.get();a[0]+=4;v.set(a);});
                    }
                    hit.map(|(q,n,_)|(q,n))
                } else {self.contact(torso,cand,p_shifted,max_query_dist)};
                if let Some((q2, n2)) = result {
                    let clr2 = (p_shifted - q2).dot(n2);
                    if clr2 < cand.c0 {
                        let adjust = n2 * (cand.c0 - clr2);
                        *slot = (dw + adjust).clamp_length_max(max_shift);
                    }
                }
            }
        };
        let parallel354=probe354 && torso.candidates317.is_none()
            && grid.iter().all(|&n|n>=16)
            && std::thread::available_parallelism().is_ok_and(|n|n.get()>=4);
        let affected=&mut deltas[..n];
        let mut worker_used=false;
        if parallel354 {
            let (left,right)=affected.split_at_mut(mid);
            if let Some(worker)=worker {
                let points=left.iter().enumerate().filter_map(|(w,&dw)|{
                    if dw==Vec3::ZERO{return None;}
                    let cand=gpart.active_welds[w];
                    Some((w,cand,*src_points.get(cand.rep_vertex)?+dw))
                }).collect();
                let (reply,rx)=std::sync::mpsc::channel();
                if worker.0.try_send(ContactJob359{points,limit:max_query_dist,reply}).is_ok() {
                    fill354(mid,right);
                    if let Ok(hits)=rx.recv(){
                        for (w,p_shifted,hit) in hits {
                            if let Some((q2,n2))=hit{
                                let cand=&gpart.active_welds[w];
                                let clr2=(p_shifted-q2).dot(n2);
                                if clr2<cand.c0{
                                    let adjust=n2*(cand.c0-clr2);
                                    left[w]=(left[w]+adjust).clamp_length_max(max_shift);
                                }
                            }
                        }
                        worker_used=true;
                    } else {fill354(0,left);}
                } else {fill354(0,left);fill354(mid,right);}
            } else {
                std::thread::scope(|s|{s.spawn(move ||fill354(0,left));fill354(mid,right);});
                worker_used=true;
            }
        } else {
            fill354(0,affected);
        }
        #[cfg(not(test))]
        if worker_used && worker.is_some() {
            static CONTACT359_DRAW:std::sync::OnceLock<()>=std::sync::OnceLock::new();
            CONTACT359_DRAW.get_or_init(|| eprintln!("CONTACT359_ROUTE worker_used=1 queries={actual} grid_left={} grid_right={}",grid[0],grid[1]));
        }
        #[cfg(test)]
        if probe354 {
            FIT354_HALF_GRID.with(|v|{
                let mut h=v.get();
                let (low,high)=(grid[0].min(grid[1]),grid[0].max(grid[1]));
                h[0]=h[0].max(low);h[1]=h[1].max(high);
                let bucket=match low {0=>2,1..=7=>3,8..=15=>4,16..=23=>5,24..=31=>6,_=>7};
                h[bucket]+=1;
                v.set(h);
            });
            FIT354_CENSUS.with(|v|{
                let mut n=v.get();
                n[0]+=actual; n[1]+=grid[0]+grid[1];
                n[2]+=usize::from(worker_used); n[3]+=usize::from(!worker_used);
                v.set(n);
            });
        }

        let mut out = src_points.to_vec();
        for (w, members) in gpart.weld_members.iter().enumerate() {
            let dw = deltas[w];
            if dw != Vec3::ZERO {
                for &vi in members.iter() {
                    if let Some(dst) = out.get_mut(vi) {
                        *dst += dw;
                    }
                }
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    fn make_cylinder(cols: usize, rows: usize, radius: f32, y0: f32, y1: f32, split_seam: bool) -> (Vec<Vec3>, Vec<Vec3>, Vec<u32>, Vec<(usize, usize)>) {
        let mut pts = Vec::new();
        let mut nrms = Vec::new();
        let mut seams = Vec::new();
        let stride = if split_seam { cols + 1 } else { cols };
        for r in 0..rows {
            let t = r as f32 / (rows - 1) as f32;
            let y = y0 + (y1 - y0) * t;
            for c in 0..stride {
                let col_mod = c % cols;
                let ang = (col_mod as f32 / cols as f32) * std::f32::consts::TAU;
                let nx = ang.cos();
                let nz = ang.sin();
                pts.push(Vec3::new(radius * nx, y, radius * nz));
                nrms.push(Vec3::new(nx, 0.0, nz));
            }
            if split_seam {
                seams.push((r * stride, r * stride + cols));
            }
        }
        let mut indices = Vec::new();
        for r in 0..rows - 1 {
            for c in 0..cols {
                let cn = if split_seam { c + 1 } else { (c + 1) % cols };
                let a = (r * stride + c) as u32;
                let b = (r * stride + cn) as u32;
                let d = ((r + 1) * stride + c) as u32;
                let e = ((r + 1) * stride + cn) as u32;
                // Outward-facing counter-clockwise winding around +Y: (a, d, b) -> (d-a)x(b-a) points outward!
                // Wait: d - a = +Y, b - a = +tangent (-sin, 0, cos); (+Y) x (-sin, 0, cos) = (cos, 0, sin)?
                // Check: (0,1,0) x (0,0,1) = (1,0,0) = +X at ang = 0!
                // Here r increases from y0 (bottom) to y1 (top), so d - a = +Y, and at ang = 0, b - a = +Z:
                // (d - a) x (b - a) = (+Y) x (+Z) = +X!
                indices.extend_from_slice(&[a, d, b, b, d, e]);
            }
        }
        (pts, nrms, indices, seams)
    }


    #[test]
    fn sparse_row373_exact_masks_and_intersections(){
        let mut rows=SparseRows373::new();
        let counts=[0u32,1,0,8,0,7,18,0,0,2,0,0,8,1,0,0,1,0,0,7];
        for (x,n) in counts.into_iter().enumerate(){rows.include(x,n);}
        assert_eq!(rows.occupied[0].count_ones(),counts.iter().filter(|&&n|n!=0).count() as u32);
        assert_eq!(rows.dense[0].count_ones(),counts.iter().filter(|&&n|n>=CELL372_SIZE as u32).count() as u32);
        for lo in 0..GRID_X{for hi in lo..GRID_X{
            let mut bits=rows.occupied[0]&SparseRows373::range(lo,hi);
            let mut xs=Vec::<usize>::new();
            while bits!=0{xs.push(bits.trailing_zeros() as usize);bits&=bits-1;}
            let expected:Vec<_>=(lo..=hi).filter(|&x|counts[x]!=0).collect();
            assert_eq!(xs,expected);
        }}
        // Duplicate triangles make ties; stock and sparse current query must
        // return the same original triangle id and exact contact bits.
        let (pts,_,indices,_)=make_cylinder(48,10,0.120,0.,0.42,false);
        let weights=vec![0.;pts.len()];
        let mut fit=GarmentFit::build(&torso_frame(),&[BodyPartDesc{part_index:0,vertex_group:0,
            rest_points:&pts,alt_rest_points:None,indices:&indices,limb_head_weights:&weights}],&[]);
        let original=fit.torso_tris.len();let tri=fit.torso_tris[0];
        let target=tri.corners.map(|i|pts[fit.body_corners[i as usize].vertex as usize]);
        fit.hip_tris[0]=true;
        for i in 0..96{fit.torso_tris.push(tri);fit.hip_tris.push(i%2==0);}
        let center=(target[0]+target[1]+target[2])/3.;
        for block in [false,true]{
            fit372_mode(if block{2}else{1});fit373_mode(3);
            let _=fit372_stats();let _=fit373_stats();
            let torso=fit.build_posed_torso(|_|pts.as_slice());
            let first=fit.closest_body_triangle(&torso,center,0.042,false).expect("tie");
            assert!(first.2<original);
            for i in -6..=6{
                for hip in [false,true]{
                    let p=center+Vec3::new(i as f32*0.007,0.014,-i as f32*0.003);
                    for r in [0.,0.012,0.042,0.080]{let _=fit.closest_body_triangle(&torso,p,r,hip);}
                }
            }
            let c=fit373_stats();
            assert!(c[7]>0 && c[10]>0 && c[11]>100);
            assert_eq!(c[6],c[7]+c[8]+c[9]);
            eprintln!("SPARSEROW373_SYNTH block={block} counts={c:?} exact=1");
        }
        fit372_mode(0);fit373_mode(0);
    }
    #[test]
    fn garment_cell372_duplicate_tie_boundaries(){
        let (pts,_,indices,_)=make_cylinder(48,10,0.120,0.,0.42,false);
        let weights=vec![0.;pts.len()];
        let mut fit=GarmentFit::build(&torso_frame(),&[BodyPartDesc{
            part_index:0,vertex_group:0,rest_points:&pts,alt_rest_points:None,
            indices:&indices,limb_head_weights:&weights,
        }],&[]);
        assert!(!fit.torso_tris.is_empty());
        let original=fit.torso_tris.len();
        let a=fit.torso_tris[0];
        let target=a.corners.map(|i|pts[fit.body_corners[i as usize].vertex as usize]);
        fit.hip_tris[0]=true;
        // Many repeated triangle IDs ensure dense physical cells and exact
        // tie handling, including mixed hip/nonhip candidates.
        for i in 0..96{
            fit.torso_tris.push(a);fit.hip_tris.push(i%2==0);
        }
        fit372_mode(3);let _=fit372_stats();
        let torso=fit.build_posed_torso(|_|pts.as_slice());
        assert!(torso.cell_blocks372.is_some());
        let p=(target[0]+target[1]+target[2])/3.;
        let tie=fit.closest_body_triangle(&torso,p,0.042,false).expect("tie");
        assert!(tie.2<original,"stock first-hit order must not pick appended duplicate");
        // Probe inside/on/outside cells, exact equality, hip-only,
        // miss cases, finite near-boundary and zero radius.
        for i in -6..=6{
            let u=i as f32*0.007;
            for v in [-0.015,0.,0.015]{
                let x=p+Vec3::new(u,v,u*0.5);
                for hip in [false,true]{
                    for r in [0.,0.012,0.042,0.080]{
                        let _=fit.closest_body_triangle(&torso,x,r,hip);
                    }
                }
            }
        }
        let grid=torso.aabb_min+Vec3::new(10.0/torso.inv_cell.x,16.0/torso.inv_cell.y,6.0/torso.inv_cell.z);
        for d in [-1e-6,0.,1e-6]{
            let _=fit.closest_body_triangle(&torso,grid+Vec3::splat(d),0.12,false);
        }
        let _=fit.closest_body_triangle(&torso,Vec3::splat(40.),0.01,false);
        let counts=fit372_stats();fit372_mode(0);
        assert!(counts[2]>0 && counts[3]>0 && counts[10]>250);
        eprintln!("GARMENTCELL372_SYNTH exact=1 counts={counts:?}");
    }

    #[test]
    fn weld_seed361_duplicate_triangle_tie_keeps_earliest_id() {
        let (pts,_,indices,_)=make_cylinder(48,10,0.120,0.,0.42,false);
        let weights=vec![0.;pts.len()];
        let mut fit=GarmentFit::build(&torso_frame(),&[BodyPartDesc{
            part_index:0,vertex_group:0,rest_points:&pts,alt_rest_points:None,
            indices:&indices,limb_head_weights:&weights,
        }],&[]);
        assert!(!fit.torso_tris.is_empty());
        let a=fit.torso_tris[0];
        let target=a.corners.map(|i|pts[fit.body_corners[i as usize].vertex as usize]);
        let seed=fit.torso_tris.len();
        fit.torso_tris.push(a);
        fit.hip_tris.push(false);
        let torso=fit.build_posed_torso(|_|pts.as_slice());
        let p=(target[0]+target[1]+target[2])/3.;
        let exact=|hit:Option<(Vec3,Vec3,usize)>|hit.map(|(q,n,id)|(q.to_array().map(f32::to_bits),n.to_array().map(f32::to_bits),id));
        let base=fit.closest_body_triangle(&torso,p,0.042,false).expect("tie");
        assert_ne!(base.2,seed,"legacy order must not choose appended duplicate");
        let seeded=fit.closest_body_triangle_seed361(&torso,p,0.042,false,Some(seed)).expect("seed tie");
        assert_eq!(exact(Some(base)),exact(Some(seeded)));
    }

    fn torso_frame() -> TorsoFrame {
        TorsoFrame {
            whole_body: false,
            metre: 1.0,
            hips_x: 0.0,
            hips_y: 0.0,
            neck_y: 0.42,
            shoulder_half: 0.16,
            spine_yz: vec![(0.0, 0.0), (0.42, 0.0)],
        }
    }

    fn hip_triangle(z: f32) -> [Vec3; 3] {
        [Vec3::new(-0.06, -0.14, z), Vec3::new(0.06, -0.14, z), Vec3::new(0.0, -0.04, z)]
    }

    #[test]
    fn shell_guard_uses_closest_shell_without_active_body_welds() {
        let body = hip_triangle(0.10);
        let shell = [hip_triangle(0.130), hip_triangle(0.137), hip_triangle(0.126), hip_triangle(0.126)].concat();
        let fit = GarmentFit::build(
            &torso_frame(),
            &[BodyPartDesc {
                part_index: 0,
                vertex_group: 0,
                rest_points: &body,
                alt_rest_points: None,
                indices: &[0, 1, 2],
                limb_head_weights: &[],
            }],
            &[GarmentPartDesc {
                part_index: 1,
                rest_points: &shell,
                alt_rest_points: None,
                rest_normals: None,
                indices: &[0, 1, 2, 3, 4, 5, 6, 8, 7, 9, 11, 10],
                torso_weights: &[],
                limb_head_weights: &[],
                skirt_weights: &[],
                skirt_movable: &[true; 12],
            }],
        );
        assert!(fit.garments.is_empty());
        assert!(fit.has_part(1));
        let torso = fit.prepare(|_| &body).unwrap();
        assert!(fit.apply(1, &torso, &shell).is_none());

        let rot = Quat::from_rotation_y(1.0);
        let normal = rot * Vec3::Z;
        let mut posed: Vec<_> = shell.iter().map(|&p| rot * p).collect();
        for p in &mut posed[6..] {
            *p += normal * 0.006;
        }
        let mut corrected = posed.clone();
        assert!(!fit.apply_shell_guard(2, &mut corrected));
        assert_eq!(corrected, posed);
        assert!(fit.apply_shell_guard(1, &mut corrected));
        assert_eq!(corrected[..6], posed[..6]);
        assert_eq!(corrected[6..9], corrected[9..12]);
        for p in &corrected[6..] {
            assert!((corrected[0] - *p).dot(normal) >= 0.0007);
        }
        assert_eq!(fit.apply(1, &torso, &posed).unwrap(), corrected);
    }

    #[test]
    fn skirt_guard_uses_posed_hips_but_not_arm_triangles() {
        let hip = hip_triangle(0.10);
        let arm = hip.map(|p| p + Vec3::X * 0.34);
        let body = [hip, arm].concat();
        let fit = GarmentFit::build(
            &torso_frame(),
            &[BodyPartDesc {
                part_index: 0,
                vertex_group: 0,
                rest_points: &body,
                alt_rest_points: None,
                indices: &[0, 1, 2, 3, 4, 5],
                limb_head_weights: &[],
            }],
            &[],
        );
        assert_eq!(fit.torso_tris.len(), 2);
        let rot = Quat::from_rotation_y(0.4);
        let pose = |p| rot * p + Vec3::Y * 0.30;
        let posed_body: Vec<_> = body.iter().copied().map(pose).collect();
        let torso = fit.prepare(|_| &posed_body).unwrap();
        let before = [
            pose(Vec3::new(0.0, -0.10, 0.090)), // Inside the hip.
            pose(Vec3::new(0.0, -0.10, 0.104)), // Already outside the margin.
            pose(Vec3::new(0.34, -0.10, 0.090)), // Inside the arm, not the hip.
            pose(Vec3::new(0.0, -0.10, 0.090)), // Not referenced by the skirt.
        ];
        let mut skirt = before;
        fit.apply_skirt_skin_guard(&torso, &mut skirt, &[0, 1, 2], 0.002);
        assert!(skirt[0].distance(pose(Vec3::new(0.0, -0.10, 0.102))) < 1e-6);
        assert_eq!(skirt[1..], before[1..]);

        let normal = rot * Vec3::Z;
        for face in [
            [(-0.18, -0.21), (0.18, -0.21), (0.0, 0.12)], // Only the centroid is over the hip.
            [(-0.15, -0.10), (0.15, -0.10), (0.0, -0.30)], // Only the first edge midpoint is over it.
        ] {
            let plane = face.map(|(x, y)| pose(Vec3::new(x, y, 0.10)));
            let mut skirt = plane.map(|p| p - normal * 0.010);
            fit.apply_skirt_skin_guard(&torso, &mut skirt, &[0, 1, 2], 0.002);
            for (p, q) in skirt.into_iter().zip(plane) {
                assert!(((p - q).dot(normal) - 0.002).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn rest_pose_has_exact_zero_shift_and_excludes_internal_lining() {
        let frame = torso_frame();
        let (body_pts, _, body_idx, _) = make_cylinder(32, 10, 0.120, 0.0, 0.42, false);
        let body_lw = vec![0.0; body_pts.len()];

        // Combine an outer fitted sweater (+1.2 mm clearance) AND an internal shorts/lining shell
        // (-3.0 mm inside the body) in the same garment primitive.
        let (mut g_pts, mut g_nrms, mut g_idx, _) = make_cylinder(32, 10, 0.1212, 0.0, 0.42, true);
        let outer_len = g_pts.len();
        let (inner_pts, inner_nrms, inner_idx, _) = make_cylinder(24, 6, 0.1170, 0.05, 0.25, false);
        let base = g_pts.len() as u32;
        g_pts.extend_from_slice(&inner_pts);
        g_nrms.extend(inner_nrms.into_iter().map(|n| -n));
        g_idx.extend(inner_idx.into_iter().map(|i| base + i));

        let g_tw = vec![1.0; g_pts.len()];
        let g_lw = vec![0.0; g_pts.len()];
        let g_sw = vec![0.0; g_pts.len()];
        let g_mov = vec![false; g_pts.len()];

        let fit = GarmentFit::build(
            &frame,
            &[BodyPartDesc {
                part_index: 0,
                vertex_group: 0,
                rest_points: &body_pts,
                alt_rest_points: None,
                indices: &body_idx,
                limb_head_weights: &body_lw,
            }],
            &[GarmentPartDesc {
                part_index: 1,
                rest_points: &g_pts,
                alt_rest_points: None,
                rest_normals: Some(&g_nrms),
                indices: &g_idx,
                torso_weights: &g_tw,
                limb_head_weights: &g_lw,
                skirt_weights: &g_sw,
                skirt_movable: &g_mov,
            }],
        );
        assert!(fit.has_part(1));
        let torso = fit.prepare(|_| &body_pts).unwrap();
        // Rest pose MUST return None (0.000 mm displacement, untouched normals).
        assert!(fit.apply(1, &torso, &g_pts).is_none());

        // Even when the body expands outward by 2 mm, the excluded internal lining vertices
        // (`>= outer_len`) must remain completely untouched (0.000 mm shift).
        let expanded_body: Vec<Vec3> = body_pts
            .iter()
            .map(|&p| Vec3::new(p.x * 1.02, p.y, p.z * 1.02))
            .collect();
        let expanded_torso = fit.prepare(|_| &expanded_body).unwrap();
        let posed_g = fit.apply(1, &expanded_torso, &g_pts).expect("outer sweater should push out");
        for vi in outer_len..g_pts.len() {
            assert_eq!(posed_g[vi], g_pts[vi], "internal lining vertex {vi} was falsely pushed");
        }
    }

    #[test]
    fn tangential_slide_over_curved_torso_cylinder_causes_zero_false_pushout() {
        let frame = torso_frame();
        // Smooth curved cylinder (48 facets, radius 120 mm) and fitted sweater at 123 mm (3.0 mm clearance).
        let (body_pts, _, body_idx, _) = make_cylinder(48, 10, 0.120, 0.0, 0.42, false);
        let body_lw = vec![0.0; body_pts.len()];
        let (g_pts, g_nrms, g_idx, _) = make_cylinder(48, 10, 0.123, 0.0, 0.42, true);
        let ones = vec![1.0; g_pts.len()];
        let zeros = vec![0.0; g_pts.len()];
        let falses = vec![false; g_pts.len()];

        let fit = GarmentFit::build(
            &frame,
            &[BodyPartDesc {
                part_index: 0,
                vertex_group: 0,
                rest_points: &body_pts,
                alt_rest_points: None,
                indices: &body_idx,
                limb_head_weights: &body_lw,
            }],
            &[GarmentPartDesc {
                part_index: 1,
                rest_points: &g_pts,
                alt_rest_points: None,
                rest_normals: Some(&g_nrms),
                indices: &g_idx,
                torso_weights: &ones,
                limb_head_weights: &zeros,
                skirt_weights: &zeros,
                skirt_movable: &falses,
            }],
        );
        let torso = fit.prepare(|_| &body_pts).unwrap();
        // Slide garment tangentially by 28 degrees (~58 mm arc travel around curved cylinder).
        // Fixed bind-plane extrapolation would diverge by ~14 mm; true closest-surface query gives 0.000 mm!
        let rot = Quat::from_rotation_y(28.0_f32.to_radians());
        let slid_g: Vec<Vec3> = g_pts.iter().map(|&p| rot * p).collect();
        assert!(
            fit.apply(1, &torso, &slid_g).is_none(),
            "tangential slide over curved cylinder triggered false pushout"
        );
    }

    #[test]
    fn uv_seam_coherence_and_torso_lean_penetration_prevention() {
        let frame = torso_frame();
        let (body_pts, _, body_idx, _) = make_cylinder(36, 13, 0.115, 0.0, 0.42, true);
        let body_lw = vec![0.0; body_pts.len()];
        let (g_pts, g_nrms, g_idx, seams) = make_cylinder(36, 13, 0.117, 0.0, 0.42, true);
        assert!(!seams.is_empty());
        let ones = vec![1.0; g_pts.len()];
        let zeros = vec![0.0; g_pts.len()];
        let falses = vec![false; g_pts.len()];

        let fit = GarmentFit::build(
            &frame,
            &[BodyPartDesc {
                part_index: 0,
                vertex_group: 0,
                rest_points: &body_pts,
                alt_rest_points: None,
                indices: &body_idx,
                limb_head_weights: &body_lw,
            }],
            &[GarmentPartDesc {
                part_index: 1,
                rest_points: &g_pts,
                alt_rest_points: None,
                rest_normals: Some(&g_nrms),
                indices: &g_idx,
                torso_weights: &ones,
                limb_head_weights: &zeros,
                skirt_weights: &zeros,
                skirt_movable: &falses,
            }],
        );

        // Simulate a 28-degree spine/chest lean where two-bone LBS chord collapse leaves the
        // mid-torso garment cutting ~8 mm inside the curved posed torso skin, including right on
        // the UV seam at +X (`ang = 0`).
        let pivot = Vec3::new(0.0, 0.06, 0.0);
        let lean_q = Quat::from_rotation_z(-28.0_f32.to_radians());
        let posed_body: Vec<Vec3> = body_pts
            .iter()
            .map(|&p| {
                let w = ((p.y - 0.06) / 0.24).clamp(0.0, 1.0);
                let q = Quat::IDENTITY.slerp(lean_q, w * w * (3.0 - 2.0 * w));
                pivot + q * (p - pivot)
            })
            .collect();
        // Coarser linear LBS blend on garment creates ~12-14 mm chord-collapse poke-through at mid-waist.
        let lbs_garment: Vec<Vec3> = g_pts
            .iter()
            .map(|&p| {
                let w = ((p.y - 0.06) / 0.27).clamp(0.0, 1.0);
                let p0 = p;
                let p1 = pivot + lean_q * (p - pivot);
                let sag = 4.0 * w * (1.0 - w);
                p0.lerp(p1, w) - Vec3::new(0.006 * sag, 0.0, 0.0)
            })
            .collect();

        let torso = fit.prepare(|_| &posed_body).unwrap();
        let corrected = fit.apply(1, &torso, &lbs_garment).expect("lean poke-through must activate fit");

        // 1. UV-seam pairs must have identically 0.000 mm split divergence.
        let max_seam_err = seams
            .iter()
            .map(|&(a, b)| corrected[a].distance(corrected[b]))
            .fold(0.0f32, f32::max);
        assert!(max_seam_err < 1e-6, "UV seam diverged by {:.4} mm", max_seam_err * 1000.0);

        // 2. Active candidate torso garment vertices maintain signed clearance >= c0(v) - 0.2 mm.
        let gpart = &fit.garments[&1];
        for cand in &gpart.active_welds {
            let p_corr = corrected[cand.rep_vertex];
            if let Some((q_star, n_star)) = fit.query_closest_torso(&torso, p_corr, 0.042) {
                let clr = (p_corr - q_star).dot(n_star);
                assert!(
                    clr >= cand.c0 - 0.0002,
                    "candidate vertex {} still penetrates: clr={:.3}mm < c0={:.3}mm",
                    cand.rep_vertex,
                    clr * 1000.0,
                    cand.c0 * 1000.0
                );
            }
        }
    }

    #[test]
    #[ignore = "requires local character assets"]
    fn acceptance_real_mita_and_miyabi_garment_fit() {
        use super::super::super::skirt::{PhysicsKind, Simulation};
        use super::super::{hands, Rig};
        use std::path::Path;

        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../openanimates-local-assets/characters");
        for (rel, label, expect_upper_soft) in [
            ("Mita.vrm", "Mita.vrm", true),
            ("Mita-OpenANI/mita.glb", "Mita-OpenANI", false),
            ("Miyabi.vrm", "Miyabi.vrm", false),
            ("Miyabi-OpenANI/miyabi.glb", "Miyabi-OpenANI", false),
        ] {
            let path = dir.join(rel);
            let rig = Rig::open(&path).unwrap_or_else(|e| panic!("open {label}: {e}"));
            let fit = &rig.garment_fit;
            let mm = 1000.0 / rig.scale;
            let total_cands: usize = fit.garments.values().map(|g| g.active_welds.len()).sum();
            let upper_drape = rig
                .chains
                .iter()
                .filter(|c| c.kind == PhysicsKind::UpperCloth && c.drape)
                .count();
            let upper_soft = rig
                .chains
                .iter()
                .filter(|c| c.kind == PhysicsKind::UpperCloth && !c.drape)
                .count();
            println!(
                "{label}: torso_tris={} body_groups={} garment_parts={} active_welds={} upper_soft={upper_soft} upper_drape={upper_drape}",
                fit.torso_tris.len(),
                fit.body_groups.len(),
                fit.garments.len(),
                total_cands
            );
            assert!(!fit.torso_tris.is_empty(), "{label}: expected non-empty torso triangles");
            if label.starts_with("Mita") {
                assert!(total_cands >= 150, "{label}: expected >= 150 active sweater welds, got {total_cands}");
            }
            if expect_upper_soft {
                assert_eq!(upper_drape, 0, "{label}: stiff sweater chains must not be classified as Drape!");
                assert!(upper_soft >= 1, "{label}: expected Soft upper-cloth chain for sweater");
            }

            // 1. Standing rest pose must have identically 0.000 mm shift across every garment part.
            let mut stand_local = rig.rest.clone();
            let mut stand_world = rig.world(&stand_local);
            if rig.standing {
                let bands = rig.garment(&crate::Companion::default());
                rig.stand_arms(&mut stand_local, &mut stand_world, &bands, None);
                rig.clear_arms(&mut stand_local, &mut stand_world, &bands);
            }
            let make_palettes = |w: &[glam::Mat4]| -> Vec<Vec<glam::Mat4>> {
                rig.skins
                    .iter()
                    .map(|s| s.joints.iter().zip(&s.inverse).map(|(&j, inv)| w[j] * *inv).collect())
                    .collect()
            };
            let stand_pal = make_palettes(&stand_world);
            let mut body_bufs: HashMap<usize, Vec<Vec3>> = HashMap::new();
            for &(bg, rep_p) in fit.body_groups() {
                body_bufs.insert(bg, rig.posed_part(&rig.parts[rep_p], &rig.weights, &stand_pal, &stand_world).0);
            }
            let stand_tp = fit.prepare(|bg| body_bufs.get(&bg).map_or(&[], Vec::as_slice)).unwrap();
            for (&pi, _) in &fit.garments {
                let g_pts = rig.posed_part(&rig.parts[pi], &rig.weights, &stand_pal, &stand_world).0;
                assert!(
                    fit.apply(pi, &stand_tp, &g_pts).is_none(),
                    "{label} part {pi}: GarmentFit modified standing rest pose!"
                );
            }

            // 2. Step 60 frames of SpringBone chains + test 4 torso leans (+28 fwd, -28 back, +-25 roll).
            if label.starts_with("Mita") {
                for (pose_name, pitch_deg, roll_deg) in [
                    ("fwd_28", 28.0f32, 0.0f32),
                    ("back_28", -28.0f32, 0.0f32),
                    ("left_25", 0.0f32, 25.0f32),
                    ("right_25", 0.0f32, -25.0f32),
                ] {
                    let mut local = stand_local.clone();
                    let mut world = rig.world(&local);
                    for (bname, share) in [("spine", 0.55f32), ("chest", 0.45f32)] {
                        if let Some(&b) = rig.bones.get(bname) {
                            let dq = Quat::from_rotation_z((roll_deg * share).to_radians())
                                * Quat::from_rotation_x((pitch_deg * share).to_radians());
                            hands::world_delta(&rig, &mut local, &world, b, dq);
                            world = rig.world(&local);
                        }
                    }
                    let mut sim = Simulation::default();
                    let mut w_sim = world.clone();
                    for step in 1..=60u64 {
                        sim.begin(step * 16);
                        w_sim = world.clone();
                        let posed_bodies = rig.posed_bodies(&w_sim);
                        for (cid, chain) in rig.chains.iter().enumerate() {
                            sim.sway(cid, chain, &mut w_sim, &posed_bodies, &rig.hit_nodes);
                        }
                    }
                    let pal = make_palettes(&w_sim);
                    let mut lean_bodies: HashMap<usize, Vec<Vec3>> = HashMap::new();
                    for &(bg, rep_p) in fit.body_groups() {
                        lean_bodies.insert(bg, rig.posed_part(&rig.parts[rep_p], &rig.weights, &pal, &w_sim).0);
                    }
                    let tp = fit.prepare(|bg| lean_bodies.get(&bg).map_or(&[], Vec::as_slice)).unwrap();
                    for (&pi, gpart) in &fit.garments {
                        let raw_g = rig.posed_part(&rig.parts[pi], &rig.weights, &pal, &w_sim).0;
                        let corr_g = fit.apply(pi, &tp, &raw_g).unwrap_or_else(|| raw_g.clone());
                        let mut worst_raw_ext_mm = f32::INFINITY;
                        let mut worst_corr_ext_mm = f32::INFINITY;
                        let mut worst_deficit_mm = 0.0f32;
                        for cand in &gpart.active_welds {
                            let is_ext = cand.c0 >= 0.0;
                            if is_ext {
                                if let Some((qr, nr)) = fit.query_closest_torso(&tp, raw_g[cand.rep_vertex], 0.042 * rig.scale) {
                                    worst_raw_ext_mm = worst_raw_ext_mm.min((raw_g[cand.rep_vertex] - qr).dot(nr) * mm);
                                }
                            }
                            if let Some((qc, nc)) = fit.query_closest_torso(&tp, corr_g[cand.rep_vertex], 0.042 * rig.scale) {
                                let clr = (corr_g[cand.rep_vertex] - qc).dot(nc);
                                if is_ext {
                                    worst_corr_ext_mm = worst_corr_ext_mm.min(clr * mm);
                                }
                                worst_deficit_mm = worst_deficit_mm.max((cand.c0 - clr) * mm);
                            }
                        }
                        let mut seam_err_mm = 0.0f32;
                        for members in &gpart.weld_members {
                            if members.len() > 1 {
                                let p0 = corr_g[members[0]];
                                for &vi in &members[1..] {
                                    let d_rest = rig.parts[pi].positions[vi].distance(rig.parts[pi].positions[members[0]]) * rig.scale;
                                    if d_rest < 1e-4 * rig.scale {
                                        seam_err_mm = seam_err_mm.max(corr_g[vi].distance(p0) * mm);
                                    }
                                }
                            }
                        }
                        println!(
                            "  {label} {pose_name}: ext_clr_before={worst_raw_ext_mm:+.2}mm -> ext_clr_after={worst_corr_ext_mm:+.2}mm (max_c0_deficit={worst_deficit_mm:.3}mm, seam_split={seam_err_mm:.4}mm)"
                        );
                        assert!(seam_err_mm < 0.01, "{label} {pose_name}: UV seam split {seam_err_mm:.4}mm");
                        assert!(worst_deficit_mm <= 0.25, "{label} {pose_name}: c0 deficit {worst_deficit_mm:.3}mm");
                        assert!(worst_corr_ext_mm >= -0.10, "{label} {pose_name}: exterior sweater poke-through {worst_corr_ext_mm:.2}mm");
                    }
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) mod profile316{
    use std::{cell::RefCell,time::Instant};
    #[derive(Default)]
    struct Stats{ms:[f64;8],calls:[usize;8],samples:[usize;8]}
    thread_local!{static ACTIVE:RefCell<Option<Stats>>=const{RefCell::new(None)};}
    pub(crate) struct Scope{idx:usize,at:Option<Instant>}
    pub(crate) fn begin(){ACTIVE.with(|v|*v.borrow_mut()=Some(Stats::default()));}
    pub(crate) fn finish()->([f64;8],[usize;8]){
        let s=ACTIVE.with(|v|v.borrow_mut().take().unwrap());
        (std::array::from_fn(|i|if s.samples[i]==0{0.}else{s.ms[i]*s.calls[i] as f64/s.samples[i] as f64}),s.calls)
    }
    pub(crate) fn scope(idx:usize)->Scope{
        let sample=ACTIVE.with(|v|v.borrow_mut().as_mut().is_some_and(|s|{
            s.calls[idx]+=1;
            let yes=!matches!(idx,4|5) || s.calls[idx]%16==1;
            if yes{s.samples[idx]+=1;}yes
        }));
        Scope{idx,at:sample.then(Instant::now)}
    }
    impl Drop for Scope{
        fn drop(&mut self){if let Some(at)=self.at{ACTIVE.with(|v|{if let Some(s)=v.borrow_mut().as_mut(){s.ms[self.idx]+=at.elapsed().as_secs_f64()*1000.;}});}}
    }
}
#[cfg(test)]
thread_local! {
    static FIT354_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static FIT354_HALF_GRID:std::cell::Cell<[usize;8]>=const{std::cell::Cell::new([0;8])};
    static FIT354_CENSUS:std::cell::Cell<[usize;4]>=const{std::cell::Cell::new([0;4])};
}
#[cfg(test)]
pub(super) fn fit354_test(on:bool){ FIT354_TEST.with(|v|v.set(on)); }
#[cfg(test)]
pub(super) fn fit354_census()->[usize;4]{
    let h=FIT354_HALF_GRID.with(|v|v.replace([0;8]));
    if h[2..].iter().any(|&n|n>0) {
        eprintln!("FIT354_HALVES threshold=16 threads={} max_min={} max_max={} min_bins_0_1to7_8to15_16to23_24to31_32plus={:?}",
            std::thread::available_parallelism().map(|n|n.get()).unwrap_or(0),h[0],h[1],&h[2..]);
    }
    FIT354_CENSUS.with(|v|v.replace([0;4]))
}

type ContactHit359=(usize,Vec3,Option<(Vec3,Vec3)>);
struct ContactJob359 {
    points:Vec<(usize,ActiveWeld,Vec3)>,
    limit:f32,
    reply:std::sync::mpsc::Sender<Vec<ContactHit359>>,
}
pub(super) struct ContactWorker359(std::sync::mpsc::SyncSender<ContactJob359>);
#[cfg(test)]
thread_local! {static FIT359_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]
pub(super) fn fit359_test(on:bool){FIT359_TEST.with(|v|v.set(on));}

#[cfg(test)]
thread_local!{
    static FIT361_MODE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};
    static FIT361_COUNTS:std::cell::Cell<[usize;4]>=const{std::cell::Cell::new([0;4])};
}
#[cfg(test)]
pub(super) fn fit361_mode(mode:u8){FIT361_MODE.with(|v|v.set(mode));}
#[cfg(test)]
pub(super) fn fit361_counts()->[usize;4]{FIT361_COUNTS.with(|v|v.replace([0;4]))}

// Diagnostic ONLY: no cached torso or fit reused across poses; bitwise
// inputs compared to immediately preceding pose of same rig. Witness repeats
// actual original prefix contact work in the same current torso, untimed.
#[cfg(all(not(test),feature="room-dev"))]
pub(super) mod repeat377 {
    use super::{GarmentFit,Vec3};
    use std::{cell::RefCell,collections::HashMap,sync::OnceLock};
    fn on()->bool {
        static ON:OnceLock<bool>=OnceLock::new();
        *ON.get_or_init(||{
            let active=std::env::var("OPENANI_QA_FIT_REPEAT377").as_deref()==Ok("1")
                && std::env::var("OPENANI_QA_FIT_CONTACTS318").as_deref()==Ok("1")
                && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some();
            if active {
                assert!(!matches!(std::env::var("OPENANI_QA_FACE_EMIT378").as_deref(),
                    Ok("control"|"fast"|"verify")),
                    "ActorBundle379: Repeat377 incompatible with FaceEmit378");
            }
            active
        })
    }
    fn ptr(f:&GarmentFit)->usize{f as *const _ as usize}
    fn same(a:&[Vec3],b:&[Vec3])->bool{
        a.len()==b.len() && a.iter().zip(b).all(|(x,y)|
            x.x.to_bits()==y.x.to_bits() && x.y.to_bits()==y.y.to_bits() && x.z.to_bits()==y.z.to_bits())
    }
    pub(super) fn contact_bits(v:Option<(Vec3,f32)>)->Option<[u32;4]>{
        v.map(|(n,d)|[n.x.to_bits(),n.y.to_bits(),n.z.to_bits(),d.to_bits()])
    }
    #[derive(Default)]
    struct Pose{
        torso:Option<Vec<Vec3>>, parts:HashMap<usize,Vec<Vec3>>,
        repeated:bool, joint:u64, garment:u64, part_points:u64, saved_points:u64,
        prefix_calls:u64,prefix_checks:u64,
    }
    #[derive(Default)]
    struct Batch{
        poses:u64,torso:u64,torso_repeat:u64,parts:u64,garment_repeat:u64,joint_repeat:u64,
        part_points:u64,joint_points:u64,prefix_calls:u64,prefix_checks:u64,
        part:HashMap<usize,[u64;3]>,
    }
    #[derive(Default)]
    struct State{
        owner:usize,class:usize,active:bool,prev:Pose,current:Pose,batch:[Batch;2],
    }
    thread_local!{static ST:RefCell<State>=RefCell::new(State::default());}
    pub(in crate::ui) struct Scope;
    pub(in crate::ui) fn begin(f:&GarmentFit,room:bool,hybrid:bool)->Option<Scope>{
        if !room || !on(){return None;}
        ST.with(|s|{
            let mut s=s.borrow_mut();
            if s.owner!=ptr(f){*s=State::default();s.owner=ptr(f);}
            assert!(!s.active,"nested Repeat377 scope");
            s.class=usize::from(hybrid);s.active=true;s.current=Pose::default();
        });
        Some(Scope)
    }
    pub(super) fn active(f:&GarmentFit)->bool{
        on() && ST.with(|s|{let s=s.borrow();s.active && s.owner==ptr(f)})
    }
    pub(super) fn torso(f:&GarmentFit,points:&[Vec3]){
        if !active(f){return;}
        ST.with(|s|{
            let mut s=s.borrow_mut();
            assert!(s.current.torso.is_none(),"multiple current torso builds");
            s.current.repeated=s.prev.torso.as_ref().is_some_and(|p|same(p,points));
            s.current.torso=Some(points.to_vec());
        });
    }
    pub(super) fn part(f:&GarmentFit,idx:usize,points:&[Vec3]){
        if !active(f){return;}
        ST.with(|s|{
            let mut s=s.borrow_mut();
            assert!(!s.current.parts.contains_key(&idx),"repeat part within same pose");
            let repeat=s.prev.parts.get(&idx).is_some_and(|p|same(p,points));
            let joint=repeat && s.current.repeated;
            let n=points.len() as u64;let class=s.class;
            let p=s.batch[class].part.entry(idx).or_insert([0;3]);
            p[0]+=1;p[1]+=u64::from(repeat);p[2]+=u64::from(joint);
            s.current.garment+=u64::from(repeat);
            s.current.joint+=u64::from(joint);
            s.current.part_points+=n;
            if joint{s.current.saved_points+=n;}
            s.current.parts.insert(idx,points.to_vec());
        });
    }
    pub(super) fn prefix(f:&GarmentFit,n:usize){
        if !active(f){return;}
        ST.with(|s|{let mut s=s.borrow_mut();s.current.prefix_calls+=1;s.current.prefix_checks+=n as u64;});
    }
    impl Drop for Scope {
        fn drop(&mut self){
            ST.with(|s|{
                let mut s=s.borrow_mut();
                let curr=std::mem::take(&mut s.current);let class=s.class;
                let b=&mut s.batch[class];
                b.poses+=1;b.torso+=u64::from(curr.torso.is_some());b.torso_repeat+=u64::from(curr.repeated);
                b.parts+=curr.parts.len() as u64;b.garment_repeat+=curr.garment;b.joint_repeat+=curr.joint;
                b.part_points+=curr.part_points;b.joint_points+=curr.saved_points;
                b.prefix_calls+=curr.prefix_calls;b.prefix_checks+=curr.prefix_checks;
                if b.poses==120{
                    let label=["full","hybrid"][class];
                    eprintln!("REPEAT377 cohort={label} poses={} torso={} torso_repeat={} parts={} garment_repeat={} joint_repeat={} part_points={} joint_points={} prefix_calls={} prefix_verified={}",
                        b.poses,b.torso,b.torso_repeat,b.parts,b.garment_repeat,b.joint_repeat,b.part_points,b.joint_points,b.prefix_calls,b.prefix_checks);
                    let mut rows=b.part.iter().collect::<Vec<_>>();rows.sort_by_key(|(k,_)|**k);
                    for (idx,p) in rows{eprintln!("REPEAT377 part cohort={label} part={idx} calls={} repeat={} joint={}",p[0],p[1],p[2]);}
                    *b=Batch::default();
                }
                s.prev=curr;s.active=false;
            });
        }
    }
}
