//! Ordered nearest-query range lists: same legacy cell and triangle order.
use super::{GarmentFit,PosedTorso,GRID_X,GRID_Z,closest_point_on_triangle};
use glam::Vec3;
use std::{cell::RefCell,collections::HashMap};

const MAX_LISTS:usize=2048;
const MAX_REFS:usize=524288; // 2 MiB of u32 IDs + bounded block AABB memory
const BLOCK:usize=16;
type Hit=Option<(Vec3,Vec3,usize)>;

#[derive(Clone,Copy)]
struct Bounds {lo:Vec3,hi:Vec3}
impl Bounds{
    #[inline] fn tri(t:&PosedTorso,i:usize)->Self{Self{lo:t.tri_min[i],hi:t.tri_max[i]}}
    #[inline] fn d2(self,p:Vec3)->f32{
        // Intentionally the same arithmetic and order as the legacy predicate.
        let dx=(self.lo.x-p.x).max(0.).max(p.x-self.hi.x);
        let dy=(self.lo.y-p.y).max(0.).max(p.y-self.hi.y);
        let dz=(self.lo.z-p.z).max(0.).max(p.z-self.hi.z);
        dx*dx+dy*dy+dz*dz
    }
}
struct List{ids:Vec<u32>,bounds:Vec<Bounds>}
enum Entry {Warm,Ready(List),Rejected}
struct Cache{
    gen:u64,lists:HashMap<u64,Entry>,seen:Vec<u32>,epoch:u32,refs:usize,
    hit:u64,miss:u64,build:u64,fallback:u64,
}
impl Default for Cache{
    fn default()->Self{Self{gen:0,lists:HashMap::new(),seen:Vec::new(),epoch:0,refs:0,hit:0,miss:0,build:0,fallback:0}}
}
thread_local! {static CACHE:RefCell<Cache>=RefCell::new(Cache::default());}

fn key(lo:[usize;3],hi:[usize;3],hip:bool)->u64{
    // Grid coordinates are bounded (<64); use six 6-bit fields and hip flag.
    [lo[0],lo[1],lo[2],hi[0],hi[1],hi[2]].into_iter().enumerate()
        .fold(u64::from(hip)<<36,|k,(i,v)|k|((v as u64)<<(6*i)))
}
fn finish(fit:&GarmentFit,t:&PosedTorso,hit:Option<(Vec3,[f32;3],usize)>,hip:bool)->Hit{
    let(q,bary,ti)=hit?;
    let tri=&fit.torso_tris[ti];let w=tri.welds;
    let n_interp=t.weld_normals[w[0]as usize]*bary[0]+t.weld_normals[w[1]as usize]*bary[1]+t.weld_normals[w[2]as usize]*bary[2];
    let n=n_interp.try_normalize().or_else(||if hip{
        let [a,b,c]=tri.corners.map(|i|t.verts[i as usize]);(b-a).cross(c-a).try_normalize()
    }else{None})?;
    Some((q,n,ti))
}
fn use_list(list:&List,fit:&GarmentFit,t:&PosedTorso,p:Vec3,r:f32,hip:bool)->Hit{
    let(mut hit,mut best)=(None,r*r);
    for (&bound,ids) in list.bounds.iter().zip(list.ids.chunks(BLOCK)){
        if bound.d2(p)>=best{continue;}
        for &id in ids{
            let ti=id as usize;
            if Bounds::tri(t,ti).d2(p)>=best{continue;}
            let [a,b,c]=fit.torso_tris[ti].corners.map(|ci|t.verts[ci as usize]);
            if hip&&(b-a).cross(c-a).try_normalize().is_none(){continue;}
            let(q,bary)=closest_point_on_triangle(p,a,b,c);
            let d2=p.distance_squared(q);
            if d2<best{best=d2;hit=Some((q,bary,ti));}
        }
    }
    finish(fit,t,hit,hip)
}
impl Cache {
    fn reset_generation(&mut self,t:&PosedTorso){
        if self.gen!=t.generation{
            if self.gen!=0 && t.profile_ranges{
                eprintln!("ANI_CONTACT_RANGE generation={} hits={} misses={} builds={} fallback={} refs={} ranges={}",
                    self.gen,self.hit,self.miss,self.build,self.fallback,self.refs,self.lists.len());
            }
            self.gen=t.generation;self.lists.clear();self.refs=0;self.hit=0;self.miss=0;self.build=0;self.fallback=0;
        }
    }
    fn query(&mut self,fit:&GarmentFit,t:&PosedTorso,p:Vec3,r:f32,lo:[usize;3],hi:[usize;3],hip:bool)->Option<Hit>{
        self.reset_generation(t);
        let k=key(lo,hi,hip);
        if let Some(Entry::Ready(list))=self.lists.get(&k){
            self.hit+=1;
            return Some(use_list(list,fit,t,p,r,hip));
        }
        self.miss+=1;
        if matches!(self.lists.get(&k),Some(Entry::Rejected))
            || self.refs>=MAX_REFS
            || self.lists.len()>=MAX_LISTS&&!self.lists.contains_key(&k){
            self.fallback+=1;return None;
        }
        // Warm first, then build only repeatedly queried ranges. Otherwise a
        // one-off query is cheaper through the original grid.
        if !self.lists.contains_key(&k){
            self.lists.insert(k,Entry::Warm);self.fallback+=1;return None;
        }
        self.seen.resize(fit.torso_tris.len(),0);
        self.epoch=self.epoch.wrapping_add(1);if self.epoch==0 {self.seen.fill(0);self.epoch=1;}
        let mut ids=Vec::new();
        // Keep exact first occurrence: y, z, x, then ascending triangle ID.
        for cy in lo[1]..=hi[1]{
            for cz in lo[2]..=hi[2]{
                for cx in lo[0]..=hi[0]{
                    let cell=(cy*GRID_Z+cz)*GRID_X+cx;
                    let(l,r)=(t.cell_starts[cell]as usize,t.cell_starts[cell+1]as usize);
                    for &id in &t.cell_tris[l..r]{
                        let i=id as usize;
                        if hip&&!fit.hip_tris[i]{continue;}
                        if self.seen[i]==self.epoch{continue;}
                        self.seen[i]=self.epoch;ids.push(id);
                        if ids.len()+self.refs>MAX_REFS{
                            self.lists.insert(k,Entry::Rejected);
                            self.fallback+=1;return None;
                        }
                    }
                }
            }
        }
        let bounds=ids.chunks(BLOCK).map(|ids|{
            ids.iter().fold(Bounds{lo:Vec3::splat(f32::INFINITY),hi:Vec3::splat(f32::NEG_INFINITY)},|b,&i|{
                let tri=Bounds::tri(t,i as usize);Bounds{lo:b.lo.min(tri.lo),hi:b.hi.max(tri.hi)}
            })
        }).collect();
        let list=List{ids,bounds};
        let result=use_list(&list,fit,t,p,r,hip);
        self.refs+=list.ids.len();self.build+=1;self.lists.insert(k,Entry::Ready(list));
        Some(result)
    }
}

/// None means call the original nearest routine, Some(None) means exact no hit.
/// Thread-local scratch is isolated between workers, and a nested future query
/// safely falls back rather than borrowing the same scratch recursively.
pub(super) fn query(fit:&GarmentFit,t:&PosedTorso,p:Vec3,r:f32,lo:[usize;3],hi:[usize;3],hip:bool)->Option<Hit>{
    CACHE.try_with(|cell|cell.try_borrow_mut().ok().and_then(|mut c|c.query(fit,t,p,r,lo,hi,hip))).ok().flatten()
}
