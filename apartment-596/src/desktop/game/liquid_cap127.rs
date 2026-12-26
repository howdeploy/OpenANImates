//! Isolated measured-cavity clipping for Schweppes and Bombay.
//! Local coordinates share the beverage's authored pivot; all distances are metres.
use super::{Mat4, Vec3, vec3};
use std::{collections::BTreeMap, sync::OnceLock};

const N_ANGLE: usize = 121;
const N_FRAC: usize = 65;
const MAX_CAVITY_TRIS: usize = 1024;
const MAX_CAP_EDGES: usize = 192;
const MAX_VERTICES: usize = 3 * MAX_CAP_EDGES;
const ACTIVE_IDS: [usize; 2] = [4, 5];
pub(super) const PIVOT127: Vec3 = vec3(-3.53, 1.410, 4.22);

type Edge = (u16, u16);
type PosNorm = [f32; 6];

struct Cavity {
    points: Vec<Vec3>,
    tris: Vec<[u16; 3]>,
    lut: Vec<f32>,
}

impl Cavity {
    fn decode(raw: &[u8]) -> Option<Self> {
        let u16_at = |i: usize| -> u16 { u16::from_le_bytes([raw[i], raw[i + 1]]) };
        let f32_at = |i: usize| -> f32 { f32::from_le_bytes(raw[i..i + 4].try_into().unwrap()) };
        if raw.len() < 8 { return None; }
        let nv = usize::from(u16_at(0));
        let nt = usize::from(u16_at(2));
        let poly = 8 + nv * 12;
        let lut = poly + nt * 6;
        if nv == 0 || nt == 0 || nt > MAX_CAVITY_TRIS || raw.len() != lut + N_ANGLE * N_FRAC * 4 {
            return None;
        }
        let points = (0..nv).map(|i| {
            let j = 8 + 12 * i;
            vec3(f32_at(j), f32_at(j + 4), f32_at(j + 8))
        }).collect::<Vec<_>>();
        let mut tris = (0..nt).map(|i| {
            let j = poly + 6 * i;
            [u16_at(j), u16_at(j + 2), u16_at(j + 4)]
        }).collect::<Vec<_>>();
        if points.iter().any(|p| !p.is_finite()) ||
            tris.iter().flatten().any(|&i| usize::from(i) >= points.len()) { return None; }
        let signed: f32 = tris.iter().map(|t| {
            let [a,b,c] = t.map(|i| points[usize::from(i)]);
            a.dot(b.cross(c))
        }).sum();
        // The source shell is the inside face of the bottle; explicitly
        // change its winding to the exterior of the liquid if necessary.
        if signed < 0. { for t in &mut tris { t.swap(1, 2); } }
        Some(Self { points, tris, lut: (0..N_ANGLE*N_FRAC).map(|i|f32_at(lut+4*i)).collect() })
    }
    fn height(&self, angle: f32, frac: f32) -> f32 {
        let a = (angle.to_degrees() + 120.) * 0.5;
        let f = frac.clamp(0.,1.).sqrt() * (N_FRAC-1) as f32;
        let row = (a as usize).min(N_ANGLE-2);
        let col = (f as usize).min(N_FRAC-2);
        let t = (a-row as f32).clamp(0.,1.);
        let u = (f-col as f32).clamp(0.,1.);
        let i = row*N_FRAC + col;
        let lerp = |x:f32,y:f32,t:f32|x+(y-x)*t;
        lerp(lerp(self.lut[i],self.lut[i+1],u),
             lerp(self.lut[i+N_FRAC],self.lut[i+N_FRAC+1],u),t)
    }
}

fn cavity(id: usize) -> Option<&'static Cavity> {
    static MODELS: [OnceLock<Option<Cavity>>; 2] = [OnceLock::new(), OnceLock::new()];
    let i = ACTIVE_IDS.iter().position(|&a|a==id)?;
    let bytes: &[u8] = match i {
        0 => include_bytes!("liquid4_127.bin"),
        _ => include_bytes!("liquid5_127.bin"),
    };
    MODELS[i].get_or_init(|| Cavity::decode(bytes)).as_ref()
}

fn key(a:u16,b:u16) -> Edge { (a.min(b),a.max(b)) }
fn vtx(p:Vec3,n:Vec3)->PosNorm { [p.x,p.y,p.z,n.x,n.y,n.z] }

#[derive(Debug)]
pub(super) struct Cut127 {
    pub id:usize,
    pub stamp:(usize,i16,u16),
    pub plane_local:[f32;4],
    pub vertices:Vec<PosNorm>,
    pub side_count:usize, // triangle vertex count; cap begins at this offset
}

#[derive(Default)]
pub(super) struct CutCache127 {
    data: Option<Cut127>,
    signature: Option<(usize,i16,u16)>,
}

impl CutCache127 {
    pub(super) fn update(&mut self, id:usize, matrix:Mat4, frac:f32, visible:bool) -> Option<&Cut127> {
        if !visible || frac<=0.003 || !frac.is_finite() { return None; }
        let Some(model)=cavity(id) else { return None; };
        let up = matrix.transpose().transform_vector3(Vec3::Y).try_normalize()?;
        // Current beverage pose consists of arbitrary yaw followed by local X
        // pitch. Refuse unknown modified geometry / future roll instead of
        // substituting measurements from a wrong direction.
        if up.x.abs()>0.0004 { return None; }
        let angle=up.z.atan2(up.y);
        if !angle.is_finite() || angle.abs()>120_f32.to_radians() { return None; }
        // No work at rest (nor when the unit is off-screen); ≤.0625 degree
        // tilt error and at most 1/4096 fill from signature quantization.
        let signature=(id,(angle.to_degrees()*8.).round() as i16,(frac.clamp(0.,1.)*2048.).round() as u16);
        if self.signature!=Some(signature) {
            let canonical_angle=(f32::from(signature.1)/8.).to_radians();
            let normal=vec3(0.,canonical_angle.cos(),canonical_angle.sin());
            let cut=model.height(canonical_angle,f32::from(signature.2)/2048.);
            self.data = cut_mesh(model,id,normal,cut).map(|mut c|{c.stamp=signature;c});
            self.signature=Some(signature);
        }
        self.data.as_ref()
    }
}

fn cut_mesh(model:&Cavity,id:usize,normal:Vec3,mut height:f32)->Option<Cut127> {
    let project=model.points.iter().map(|&p|normal.dot(p)).collect::<Vec<_>>();
    // Nudge an exact ring/vertex plane by <=0.5 micron. A vertex exactly on
    // the plane otherwise creates two edge IDs for the same point.
    for _ in 0..8 {
        if !project.iter().any(|&v|(v-height).abs()<0.000000025) { break; }
        height+=0.000000063;
    }
    if project.iter().any(|&v|(v-height).abs()<0.000000025) { return None; }
    let signed=project.iter().map(|p|p-height).collect::<Vec<_>>();
    let at=|j:u16|model.points[usize::from(j)];
    let d=|j:u16|signed[usize::from(j)];
    let edge_at=|(a,b):Edge|at(a).lerp(at(b),d(a)/(d(a)-d(b)));
    let mut vertices=Vec::with_capacity(MAX_VERTICES);
    let mut links:BTreeMap<Edge,[Option<Edge>;2]>=BTreeMap::new();
    let mut edge_count=0;
    for &tri in &model.tris {
        let below=tri.iter().filter(|&&i|d(i)<0.).count();
        if below==0 || below==3 { continue; }
        // Keep the same degeneracy rule for intersected triangles. Submerged
        // side triangles were generated and then discarded by the renderer.
        let [a,b,c]=tri.map(at);
        if (b-a).cross(c-a).try_normalize().is_none(){continue;}
        let mut crossings=[(0,0);2];
        let mut nc=0;
        for j in 0..3 {
            let (a,b)=(tri[j],tri[(j+1)%3]);
            if (d(a)<0.)!=(d(b)<0.) {
                let edge=key(a,b);
                crossings[nc]=edge;nc+=1;
            }
        }
        if nc==2 {
            edge_count+=1;
            if edge_count>MAX_CAP_EDGES { return None; }
            let [a,b]=crossings;
            for (k,v) in [(a,b),(b,a)] {
                let neighbours=links.entry(k).or_insert([None,None]);
                let vacant=neighbours.iter_mut().find(|n|n.is_none())?;
                *vacant=Some(v);
            }
        }
    }
    if links.is_empty() {return None;}
    let side_count=0; // Renderer needs only the cap.
    let mut sections=Vec::new();
    while let Some((&start,&[Some(next),Some(_)]))=links.iter().next() {
        let mut polygon=vec![edge_at(start)];
        links.remove(&start);
        let (mut prev,mut current)=(start,next);
        for _ in 0..MAX_CAP_EDGES {
            if current==start { break; }
            let [Some(a),Some(b)]=links.remove(&current)? else { return None; };
            polygon.push(edge_at(current));
            let n=if a==prev {b} else if b==prev {a} else {return None;};
            (prev,current)=(current,n);
        }
        if current!=start || polygon.len()<3 {return None;}
        sections.push(polygon);
    }
    if !links.is_empty() { return None; }
    let across=normal.cross(Vec3::X);
    let pp=|v:Vec3|[v.x,across.dot(v)];
    let planar=sections.iter().map(|p|p.iter().copied().map(pp).collect::<Vec<_>>()).collect::<Vec<_>>();
    // Disjoint loops are separate caps. Reject nested loops (holes) rather
    // than filling across them; none in the sampled real pour poses.
    for i in 0..planar.len() { for j in 0..planar.len() {
        if i!=j && inside(planar[i][0],&planar[j]) { return None; }
    } }
    for (poly,uv) in sections.iter().zip(&planar) {
        for tri in ears(uv)? {
            vertices.extend(tri.map(|i|vtx(poly[i],normal)));
        }
    }
    if vertices.len()>MAX_VERTICES { return None; }
    Some(Cut127 { id, stamp:(0,0,0), plane_local:[normal.x,normal.y,normal.z,height],vertices,side_count })
}

fn inside(p:[f32;2],q:&[[f32;2]])->bool {
    let mut result=false;
    for (&a,&b) in q.iter().zip(q.iter().cycle().skip(1)) {
        if (a[1]>p[1])!=(b[1]>p[1]) && p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0] {
            result=!result;
        }
    }
    result
}
fn turn(a:[f32;2],b:[f32;2],c:[f32;2])->f32 {
    (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
}
fn ears(p:&[[f32;2]])->Option<Vec<[usize;3]>> {
    let mut ids=(0..p.len()).collect::<Vec<_>>();
    let area=p.iter().zip(p.iter().cycle().skip(1)).map(|(a,b)|a[0]*b[1]-a[1]*b[0]).sum::<f32>();
    if area<0. {ids.reverse();}
    let mut out=Vec::with_capacity(ids.len()-2);
    let limit=ids.len();
    for _ in 0..limit {
        let n=ids.len();
        if n==3 {out.push([ids[0],ids[1],ids[2]]);return Some(out);}
        let mut changed=false;
        for j in 0..n {
            let (a,b,c)=(ids[(j+n-1)%n],ids[j],ids[(j+1)%n]);
            let t=turn(p[a],p[b],p[c]);
            if t.abs()<1e-11 {ids.remove(j);changed=true;break;}
            if t<0. {continue;}
            if ids.iter().any(|&k|k!=a&&k!=b&&k!=c &&
                turn(p[a],p[b],p[k])>=0. && turn(p[b],p[c],p[k])>=0. &&
                turn(p[c],p[a],p[k])>=0.) {continue;}
            out.push([a,b,c]);ids.remove(j);changed=true;break;
        }
        if !changed {return None;}
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_pour_has_bounded_closed_caps() {
        let mut state=CutCache127::default();
        for id in ACTIVE_IDS { for angle in [0.0_f32,55.743369,58.817860,90.,109.434939,119.,-109.434939] {
            for f in [0.25,0.5,0.75,1.] {
                let m=Mat4::from_rotation_x(angle.to_radians());
                let cut=state.update(id,m,f,true).expect("measured visible liquid polygon");
                assert_eq!(cut.id,id);
                assert!((cut.side_count..cut.vertices.len()).len()>0);
                assert!(cut.vertices.len()<=MAX_VERTICES);
                let [x,y,z,h]=cut.plane_local;
                let n=vec3(x,y,z);
                assert!(m.transform_vector3(n).dot(Vec3::Y)>0.99999);
                for v in &cut.vertices[cut.side_count..] {
                    assert!((n.dot(vec3(v[0],v[1],v[2]))-h).abs()<0.0000006);
                }
            }
        } }
    }
}

