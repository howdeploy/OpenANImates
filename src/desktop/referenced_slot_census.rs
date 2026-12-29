//! R36 test-only actual finalized unindexed point/slot census.
//! Does not change the R35 producer, copy budget, or renderer.
use super::*;
use std::cell::{Cell,RefCell};
use std::time::Instant;
thread_local!{
    static ENABLE:Cell<bool>=const{Cell::new(false)};
    static LAST:RefCell<Option<Stats>>=const{RefCell::new(None)};
}
pub(crate) fn enable(v:bool){ENABLE.with(|x|x.set(v));LAST.with(|x|x.replace(None));}
pub(crate) fn take()->Option<Stats>{LAST.with(|x|x.take())}
#[derive(Default,Debug)]
pub(crate) struct Stats{
    pub(crate) total:usize,
    pub(crate) eligible:usize,
    pub(crate) unindexed_rows:usize,
    pub(crate) full_points:usize,
    pub(crate) slot_points:usize,
    pub(crate) full_ns:u128,
    pub(crate) slot_ns:u128,
    pub(crate) runs:usize,
    pub(crate) checked_corners:usize,
    pub(crate) failures:[usize;4],
}
pub(super) struct Census{stats:Stats,common:bool}
pub(super) struct Snapshot{first:usize,n:usize,compact:Vec<Vec3>}
impl Census{
    pub(super) fn begin(common:bool)->Option<Self>{
        ENABLE.with(Cell::get).then_some(Self{stats:Stats::default(),common})
    }
    pub(super) fn capture(&mut self,part:&Primitive,points:&[Vec3],start:Option<u32>,
        section:&super::super::gpu_skin::Section,first:usize,checks:[bool;3])->Option<Snapshot>{
        let n=part.indices.len()/3;
        self.stats.total+=n;
        let mut allowed=true;
        for (i,ok) in std::iter::once(self.common).chain(checks).enumerate(){
            if !ok{self.stats.failures[i]+=n;allowed=false;}
        }
        if !allowed{return None}
        self.stats.eligible+=n;
        if start.is_some()||n==0{return None}
        assert_eq!(section.slot.len(),points.len());
        self.stats.unindexed_rows+=n;
        self.stats.full_points+=points.len();
        self.stats.slot_points+=section.vertices.len();
        self.stats.runs+=1;
        // Exact finalized local slice, direct immutable authored vertex order.
        // Price both alternatives without a per-frame hash or source scan.
        // Alternate ordering across runs to avoid one always warmed by other.
        let full=|points:&[Vec3]|{
            let t=Instant::now();
            let v=std::hint::black_box(points.to_vec());
            let ns=t.elapsed().as_nanos();drop(v);ns
        };
        let compact=||{
            let t=Instant::now();
            let v:Vec<_>=section.vertices.iter().map(|&i|points[i]).collect();
            let v=std::hint::black_box(v);
            (v,t.elapsed().as_nanos())
        };
        let (v,slot_ns,full_ns)=if self.stats.runs%2==0{
            let f=full(points);let (v,s)=compact();(v,s,f)
        }else{let(v,s)=compact();(v,s,full(points))};
        self.stats.full_ns+=full_ns;self.stats.slot_ns+=slot_ns;
        Some(Snapshot{first,n,compact:v})
    }
    pub(super) fn verify(&mut self,s:&Snapshot,part:&Primitive,section:&super::super::gpu_skin::Section,
        points:&[Vec3],model:&Model,part_index:usize){
        assert_eq!(model.face_count(),s.first+s.n);
        let bits=|p:Vec3|p.to_array().map(f32::to_bits);
        // Verify after timing: true inverse, no absent/out-of-range slot,
        // exact source-order corner mapping, no coordinate quantization.
        for (slot,&id) in section.vertices.iter().enumerate(){
            assert_eq!(section.slot[id]as usize,slot);
            assert_eq!(bits(s.compact[slot]),bits(points[id]));
        }
        for (fi,t) in part.indices.chunks_exact(3).enumerate(){
            let idx=s.first+fi;
            let ids=[t[0]as usize,t[1]as usize,t[2]as usize];
            let tag=&model.fragment_faces[idx];
            assert_eq!(tag.part,part_index);assert!(tag.blend.is_none());
            assert_eq!(tag.ids,ids);assert_eq!(model.indexed[idx],[u32::MAX;3]);
            let got=ids.map(|id|{
                let slot=section.slot[id]as usize;
                assert_eq!(section.vertices.get(slot),Some(&id));
                s.compact[slot]
            });
            assert_eq!(got.map(bits),model.face_vertices_at(idx).map(bits));
            self.stats.checked_corners+=3;
        }
    }
    pub(super) fn finish(self){LAST.with(|x|x.replace(Some(self.stats)));}
}
