//! Exact sewn-panel constraints with an optional sparse, pre-bound layout.
//! The dense witness remains available for A/B. Edges retain direction,
//! insertion order, mobility minima and all 16 Gauss–Seidel sweeps.
use glam::Vec3;
use super::{weld_positions,contact_profile};

pub(crate) struct PanelEdges {
    layout: Layout,
}
enum Layout { Dense(Dense), Sparse(Sparse) }

struct Dense {
    welds: Vec<u32>,
    representatives: Vec<usize>,
    mobility: Vec<f32>,
    edges: Vec<(usize, usize, f32)>,
}
impl Dense {
    fn bind(rest: &[Vec3], indices: &[u32], mobility: &[f32], metre: f32) -> Option<Self> {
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
    // This is the original dense output path, including every off-section seam.
    fn fit(&self, points: &[Vec3]) -> Option<Vec<Vec3>> {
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
fn solve(welded:&mut [Vec3],mobility:&[f32],edges:&[(usize,usize,f32)])->bool{
    let mut changed = false;
    for _ in 0..16 {
        let mut moved = false;
        for &(a,b,limit) in edges {
            let delta = welded[b] - welded[a];
            let length = delta.length();
            if length <= limit * 1.001 { continue; }
            let correction = delta * ((length - limit) / (length * (mobility[a] + mobility[b])));
            welded[a] += correction * mobility[a];
            welded[b] -= correction * mobility[b];
            moved = true;
        }
        if !moved { break; }
        changed = true;
    }
    changed
}

struct Sparse {
    source_len:usize,
    // Source representatives are the original last member of each welded group.
    // Include zero-mobility endpoints too: they are constraints' fixed anchors.
    representatives:Vec<usize>,
    mobility:Vec<f32>,
    edges:Vec<(usize,usize,f32)>,
    // All movable original members of every endpoint, including off-section
    // aliases and the representative. No mobility/normalization change.
    active_writes:Vec<(usize,usize)>,
    // All non-endpoint movable split members. The original solver also snapped
    // these unconditionally when any constraint moved. Preserve this detail.
    seam_writes:Vec<(usize,usize)>,
}
impl Sparse {
    fn from_dense(d:&Dense)->Self{
        let mut remap=vec![usize::MAX;d.representatives.len()];
        for &(a,b,_) in &d.edges {remap[a]=0;remap[b]=0;}
        let mut representatives=Vec::new();
        let mut mobility=Vec::new();
        for (old,id) in remap.iter_mut().enumerate(){
            if *id==usize::MAX{continue}
            *id=representatives.len();
            representatives.push(d.representatives[old]);
            mobility.push(d.mobility[old]);
        }
        let edges=d.edges.iter().map(|&(a,b,l)|(remap[a],remap[b],l)).collect();
        let mut active_writes=Vec::new();
        let mut seam_writes=Vec::new();
        for (i,&w) in d.welds.iter().enumerate(){
            let w=w as usize;
            // Match the exact original >0 test even for unordered floats.
            if !(d.mobility[w]>0.) {continue}
            let compact=remap[w];
            if compact!=usize::MAX{active_writes.push((i,compact));}
            else if i!=d.representatives[w]{seam_writes.push((i,d.representatives[w]));}
        }
        Self{source_len:d.welds.len(),representatives,mobility,edges,active_writes,seam_writes}
    }
    fn fit(&self,points:&[Vec3])->Option<Vec<Vec3>>{
        let mut welded:Vec<_>=self.representatives.iter().map(|&i|points[i]).collect();
        if !solve(&mut welded,&self.mobility,&self.edges){return None}
        // Unaffected singleton groups and fixed members are bitwise copies;
        // every write is from the original read-only input or solved endpoints.
        let mut out=points[..self.source_len].to_vec();
        for &(i,rep)in &self.seam_writes{out[i]=points[rep];}
        for &(i,rep)in &self.active_writes{out[i]=welded[rep];}
        Some(out)
    }
}
impl PanelEdges {
    // Number of existing bound constraints; only a task-ranking heuristic.
    pub(crate) fn work_hint(&self)->usize{match &self.layout{Layout::Dense(d)=>d.edges.len(),Layout::Sparse(s)=>s.edges.len()}}
    pub fn bind(rest:&[Vec3],indices:&[u32],mobility:&[f32],metre:f32)->Option<Self>{
        let dense=Dense::bind(rest,indices,mobility,metre)?;
        let sparse=std::env::var_os("ANI_PANEL_SPARSE").as_deref()==Some(std::ffi::OsStr::new("1"));
        let profile=contact_profile::enabled();
        let layout=if sparse||profile{
            let compact=Sparse::from_dense(&dense);
            if profile {
                eprintln!("ANI_PANEL_LAYOUT rows={} dense_welds={} edge_welds={} edges={} active_writes={} off_section_seams={} mode={}",
                    dense.welds.len(),dense.representatives.len(),compact.representatives.len(),dense.edges.len(),
                    compact.active_writes.len(),compact.seam_writes.len(),if sparse{"sparse"}else{"dense"});
            }
            if sparse{Layout::Sparse(compact)}else{Layout::Dense(dense)}
        }else{Layout::Dense(dense)};
        Some(Self{layout})
    }
    pub fn fit(&self,points:&[Vec3])->Option<Vec<Vec3>>{
        let timer=contact_profile::start();
        let result=match &self.layout{Layout::Dense(d)=>d.fit(points),Layout::Sparse(s)=>s.fit(points)};
        contact_profile::end(contact_profile::PANEL,timer);
        result
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn assert_exact(a:Option<Vec<Vec3>>,b:Option<Vec<Vec3>>){
        match(a,b){
            (None,None)=>{},
            (Some(a),Some(b))=>{
                assert_eq!(a.len(),b.len());
                for(i,(u,v))in a.into_iter().zip(b).enumerate(){
                    assert_eq!(u.to_array().map(f32::to_bits),v.to_array().map(f32::to_bits),"vertex {i}");
                }
            },
            _=>panic!("changed state differs")
        }
    }
    fn fixture(n:usize)->(Vec<Vec3>,Vec<u32>,Vec<f32>){
        assert!(n>100);
        let mut rest:Vec<_>=(0..n).map(|i|Vec3::new(i as f32*0.01,0.2,0.)).collect();
        rest[0]=Vec3::new(0.,0.,0.);
        rest[1]=Vec3::new(0.01,0.,0.);
        rest[2]=Vec3::new(0.02,0.01,0.);
        rest[3]=Vec3::new(0.03,0.,0.01);
        rest[n-1]=rest[0]; // last representative off-section
        rest[n-2]=rest[45]; // entirely off-section movable seam
        rest[n-3]=rest[1]; // immobile duplicate pins the entire weld
        rest[n-4]=rest[3]; // endpoint duplicate
        let mut mob=vec![0.8;n];mob[n-3]=0.;mob[n-1]=0.3;mob[3]=0.05;mob[n-4]=0.4;
        (rest,vec![2,1,0,0,2,3,2,1,3,0,1,2],mob)
    }
    #[test] fn sparse_matches_dense_bitwise_even_off_section_seams(){
        let n=8192;
        let (rest,indices,mob)=fixture(n);
        let dense=Dense::bind(&rest,&indices,&mob,1.).unwrap();
        let sparse=Sparse::from_dense(&dense);
        assert!(sparse.representatives.len()<dense.representatives.len()/100);
        assert_eq!(sparse.edges.len(),dense.edges.len());
        assert_eq!(sparse.seam_writes.len(),1);
        assert_exact(dense.fit(&rest),sparse.fit(&rest));
        let mut input=rest.clone();
        input[n-1]+=Vec3::new(0.25,0.15,0.);
        input[n-2]+=Vec3::new(0.01,0.03,0.);
        input[45]+=Vec3::new(-0.02,0.04,0.01);
        input[n-3]+=Vec3::new(-0.01,-0.05,0.03);
        input[200].z=-0.0;
        let fitted=sparse.fit(&input).expect("stretch witness must move");
        assert_eq!(fitted[45],input[n-2]); // old off-section seam behavior
        assert_eq!(fitted[1],input[1]); // pinned weld's individual positions not snapped
        assert_eq!(fitted[n-3],input[n-3]);
        assert_eq!(fitted[200].z.to_bits(),(-0.0f32).to_bits());
        assert_exact(dense.fit(&input),Some(fitted));
        for seed in 0..40u32{
            let mut rng=seed.wrapping_add(1);
            let mut unit=||{rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);((rng>>8)as f32/(1u32<<24)as f32)-0.5};
            let mut points=rest.clone();
            for(i,p)in points.iter_mut().enumerate(){
                if i<4||i>=n-4||i==45{*p+=Vec3::new(unit(),unit(),unit())*0.12;}
            }
            assert_exact(dense.fit(&points),sparse.fit(&points));
        }
    }
    #[test]
    #[ignore="explicit CPU microbenchmark on synthetic shared accessor; not a frame-rate benchmark"]
    fn sparse_panel_benchmark(){
        use std::{hint::black_box,time::Instant};
        let n=65_536;
        let (rest,mut indices,mob)=fixture(n);
        for i in (100..1600u32).step_by(3){indices.extend([i,i+1,i+2]);}
        let dense=Dense::bind(&rest,&indices,&mob,1.).unwrap();
        let sparse=Sparse::from_dense(&dense);
        let mut stretch=rest.clone();
        stretch[n-1]+=Vec3::new(0.25,0.15,0.);
        for i in (100..1600usize).step_by(3){stretch[i].y+=0.08;}
        assert_exact(dense.fit(&stretch),sparse.fit(&stretch));
        for(label,points)in [("rest",&rest),("stretched",&stretch)]{
            let mut a=Vec::new();let mut b=Vec::new();
            for _ in 0..45{
                let start=Instant::now();black_box(dense.fit(black_box(points)));a.push(start.elapsed().as_nanos());
                let start=Instant::now();black_box(sparse.fit(black_box(points)));b.push(start.elapsed().as_nanos());
            }
            a.sort_unstable();b.sort_unstable();
            println!("panel sparse {label}: rows={n} dense_welds={} sparse_welds={} edges={} median={:.3}/{:.3}ms",
                dense.representatives.len(),sparse.representatives.len(),dense.edges.len(),
                a[a.len()/2]as f64/1e6,b[b.len()/2]as f64/1e6);
        }
    }
}
