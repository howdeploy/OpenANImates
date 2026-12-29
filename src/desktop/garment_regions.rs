//! Diagnostic-only connected regions within a mixed material primitive.
//! Do not make a whole primitive interactive on this evidence. In particular,
//! never join components by close positions (UV seams may touch other garments).
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default)]
pub(super) struct Vertex {
    pub y: f32, // normalized in the same humanoid frame as the knees/hips
    pub side_weights: [f32; 2],
}
#[derive(Clone, Copy)]
pub(super) struct Region {
    pub side: usize,
    pub vertices: usize,
    pub triangles: usize,
}
#[derive(Default)]
pub(super) struct Report {
    pub components: usize,
    pub regions: Vec<Region>,
}
struct Stats {
    vertices: usize,
    triangles: usize,
    lo: f32,
    hi: f32,
    sum: [f32; 2],
    strong: [usize; 2],
}
impl Default for Stats {
    fn default() -> Self {
        Self { vertices: 0, triangles: 0, lo: f32::INFINITY, hi: f32::NEG_INFINITY,
            sum: [0.; 2], strong: [0; 2] }
    }
}
fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i { parent[i] = parent[parent[i]]; i = parent[i]; }
    i
}
/// Only a supporting certificate for a pre-existing, unambiguous legwear
/// material hint. Use actual referenced triangles and same-side weights.
/// Geometry alone is not evidence that body-textured fabric is separable.
pub(super) fn analyze(vertices: &[Vertex], indices: &[u32], knees: [f32; 2], hips: f32) -> Report {
    if indices.len() % 3 != 0 || !hips.is_finite() ||
        knees.iter().any(|k| !k.is_finite() || *k <= 0.1 || *k >= hips) {
        return Report::default();
    }
    let mut parent: Vec<_> = (0..vertices.len()).collect();
    let mut used = vec![false; vertices.len()];
    for tri in indices.chunks_exact(3) {
        let [a,b,c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if tri.iter().any(|&v| v as usize >= vertices.len()) {
            return Report::default();
        }
        let ra = root(&mut parent, a);
        let rb = root(&mut parent, b);
        let rc = root(&mut parent, c);
        parent[rb] = ra;
        parent[rc] = ra;
        for v in [a,b,c] { used[v] = true; }
    }
    let mut components = BTreeMap::<usize, Stats>::new();
    for (i,v) in vertices.iter().enumerate().filter(|(i,_)| used[*i]) {
        if !v.y.is_finite() || v.side_weights.iter().any(|w| !w.is_finite() || *w < 0.) ||
            v.side_weights.iter().sum::<f32>() > 1.05 { return Report::default(); }
        let stat = components.entry(root(&mut parent, i)).or_default();
        stat.vertices += 1;
        stat.lo = stat.lo.min(v.y);
        stat.hi = stat.hi.max(v.y);
        for side in 0..2 {
            stat.sum[side] += v.side_weights[side];
            stat.strong[side] += usize::from(v.side_weights[side] >= 0.70);
        }
    }
    for tri in indices.chunks_exact(3) {
        if let Some(stat) = components.get_mut(&root(&mut parent, tri[0] as usize)) {
            stat.triangles += 1;
        }
    }
    let regions = components.values().filter_map(|s| {
        let side = usize::from(s.sum[1] > s.sum[0]);
        let n = s.vertices as f32;
        // A substantial leg-covering island, spanning the knee region.
        // Exclude foot-only, ankle accents, upper garment, mixed-side islands.
        let reasonable_range = s.lo >= -0.16 && s.hi <= hips + 0.04 &&
            s.lo <= knees[side] - 0.035 && s.hi >= knees[side] + 0.015 &&
            s.hi - s.lo >= 0.18;
        (s.vertices >= 48 && s.triangles >= 48 && reasonable_range &&
            s.sum[side] >= n * 0.92 && s.sum[1-side] <= n * 0.02 &&
            s.strong[side] as f32 >= n * 0.90)
            .then_some(Region { side, vertices:s.vertices, triangles:s.triangles })
    }).collect();
    Report { components: components.len(), regions }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip(v: &mut Vec<Vertex>, i: &mut Vec<u32>, lo: f32, hi: f32, w: [f32;2]) {
        let base=v.len() as u32;
        for row in 0..5 {
            for _ in 0..16 { v.push(Vertex{y:lo+(hi-lo)*row as f32/4.,side_weights:w}); }
        }
        for r in 0..4 {
            for j in 0..16 {
                let a=base+r*16+j; let b=base+r*16+(j+1)%16;
                i.extend([a,b,a+16,b,b+16,a+16]);
            }
        }
    }
    #[test]
    fn mixed_material_detects_both_long_leg_regions_but_not_trim_or_upper() {
        let(mut v,mut i)=(vec![],vec![]);
        strip(&mut v,&mut i,0.04,0.56,[1.,0.]);
        strip(&mut v,&mut i,0.04,0.54,[0.,1.]);
        strip(&mut v,&mut i,0.76,0.91,[0.,0.]); // upper garment, same material
        strip(&mut v,&mut i,0.03,0.09,[1.,0.]); // small ankle band
        strip(&mut v,&mut i,0.04,0.56,[0.5,0.5]); // bridging weights
        // Unreferenced positions in a shared glTF accessor must not affect evidence.
        v.extend((0..400).map(|_|Vertex{y:0.9,side_weights:[0.,0.]}));
        let report=analyze(&v,&i,[0.33,0.33],0.68);
        assert_eq!(report.components,5);
        assert_eq!(report.regions.len(),2);
        assert_eq!(report.regions.iter().map(|r| r.vertices).sum::<usize>(),160);
        assert_eq!(report.regions.iter().map(|r| r.triangles).sum::<usize>(),256);
        assert!(report.regions.iter().any(|r|r.side==0) && report.regions.iter().any(|r|r.side==1));
    }
    #[test]
    fn connecting_upper_material_to_leg_disqualifies_entire_component() {
        let(mut v,mut i)=(vec![],vec![]);
        strip(&mut v,&mut i,0.04,0.56,[1.,0.]);
        strip(&mut v,&mut i,0.76,0.91,[0.,0.]);
        i.extend([0,1,80]);
        let report=analyze(&v,&i,[0.33,0.33],0.68);
        assert_eq!(report.components,1);
        assert!(report.regions.is_empty());
    }
    #[test]
    fn invalid_inputs_never_confirm_a_region() {
        let v=[Vertex{y:0.3,side_weights:[1.,0.]}];
        assert!(analyze(&v,&[0,1,2],[0.33,0.33],0.68).regions.is_empty());
        assert!(analyze(&v,&[0,0,0],[f32::NAN,0.33],0.68).regions.is_empty());
    }
}
