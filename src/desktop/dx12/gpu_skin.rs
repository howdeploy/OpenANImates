//! GPU morph/skinning transport. CPU collision vertices stay independent of GL.
use glam::{Mat4, Vec3};
use std::sync::Arc;
pub const WIDTH: usize = 1024;
pub static VALIDATED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static REJECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub struct Source<'a> {
    pub indices: &'a [u32],
    pub key: [usize; 4],
    pub positions: &'a [Vec3],
    pub normals: &'a [Vec3],
    pub influences: &'a [([u16; 4], [f32; 4])],
    pub extra: &'a [([u16; 4], [f32; 4])],
    pub morphs: &'a [Arc<[Vec3]>],
    pub normal_morphs: &'a [Arc<[Vec3]>],
    pub bone_base: Option<usize>,
    pub node: usize,
}
pub struct Part {
    pub ids: Vec<u32>,
    pub node: usize,
    pub weight_base: usize,
    pub count: usize,
}
pub struct Static {
    pub sections: Vec<(Arc<Section>, usize)>,
    pub texels: Vec<[f32; 4]>,
    pub parts: Vec<Part>,
    pub bones: usize,
}
// Immutable indices and UVs belong to the same rig as owner. Record which
// complete primitives were emitted, in order, and any varying attributes.
// Shared meshes often have many material sections. Keep corrections only for
// vertices actually referenced by this section, in first-use order.
pub struct Section {
    pub vertices: Vec<usize>,
    pub slot: Vec<u32>,
}
impl Section {
    pub fn new(count: usize, indices: &[u32]) -> Self {
        let mut slot = vec![u32::MAX; count];
        let mut vertices = Vec::new();
        for &idx in indices {
            let i = idx as usize;
            if slot[i] == u32::MAX {
                slot[i] = vertices.len() as u32;
                vertices.push(i);
            }
        }
        Self { vertices, slot }
    }
}
pub struct Frame {
    pub primitives: Vec<(usize, usize, eframe::egui::Color32, bool, bool)>,
    pub owner: Arc<Static>,
    pub dynamic: Vec<[f32; 4]>,
    pub eligible: Vec<bool>,
    pub skip_normals: Vec<bool>,
    pub table: usize,
    pub center: [f32; 4],
}
impl Static {
    pub fn new(sources: &[Source<'_>], bones: usize) -> Self {
        let mut out = Self {
            sections: vec![],
            texels: vec![],
            parts: vec![],
            bones,
        };
        let mut weight_base = bones * 8;
        let mut shared = std::collections::HashMap::<[usize; 4], usize>::new();
        for s in sources {
            if let Some(&old) = shared.get(&s.key) {
                let original = &out.parts[old];
                out.parts.push(Part {
                    ids: original.ids.clone(),
                    node: s.node,
                    weight_base: original.weight_base,
                    count: 0,
                });
                continue;
            }
            shared.insert(s.key, out.parts.len());
            let count = s.morphs.len().max(s.normal_morphs.len());
            let mut part = Part {
                ids: vec![],
                node: s.node,
                weight_base,
                count,
            };
            weight_base += count;
            if let Some(base) = s.bone_base.filter(|_| {
                // Shader offsets encoded in f32 must remain exact. Larger parts stay on the CPU.
                let rows = s.positions.len().saturating_mul(7usize.saturating_add(count.saturating_mul(2)));
                out.texels.len().saturating_add(rows) <= (1 << 24)
                    && s.normals.len() == s.positions.len() && s.influences.len() == s.positions.len()
            }) {
                for (i, &p) in s.positions.iter().enumerate() {
                    let at = out.texels.len();
                    part.ids.push(at as u32);
                    let (j, w) = s.influences[i];
                    let (j1, w1) = s.extra.get(i).copied().unwrap_or(([0; 4], [0.; 4]));
                    out.texels.extend([
                        [p.x, p.y, p.z, (at + 7) as f32],
                        [s.normals[i].x, s.normals[i].y, s.normals[i].z, count as f32],
                        j.map(|v| ((base + v as usize) * 8) as f32),
                        w,
                        j1.map(|v| ((base + v as usize) * 8) as f32),
                        w1,
                        [part.weight_base as f32, 0., 0., 0.],
                    ]);
                    for m in 0..count {
                        let p = s
                            .morphs
                            .get(m)
                            .and_then(|v| v.get(i))
                            .copied()
                            .unwrap_or(Vec3::ZERO);
                        let n = s
                            .normal_morphs
                            .get(m)
                            .and_then(|v| v.get(i))
                            .copied()
                            .unwrap_or(Vec3::ZERO);
                        out.texels.push([p.x, p.y, p.z, 0.]);
                        out.texels.push([n.x, n.y, n.z, 0.]);
                    }
                }
            }
            out.parts.push(part);
        }
        // Preserve triangle order, including the original first corner, so both
        // implementations accumulate the same area-weighted normals.
        for (s, part) in sources.iter().zip(&out.parts) {
            let sec = Arc::new(Section::new(s.positions.len(), s.indices));
            let offset = out.texels.len();
            if !part.ids.is_empty() {
                let mut rings = vec![Vec::new(); sec.vertices.len()];
                for t in s.indices.chunks_exact(3) {
                    let ids = [t[0], t[1], t[2]].map(|i| sec.slot[i as usize] as usize);
                    for i in ids {
                        rings[i].push([ids[0] as f32, ids[1] as f32, ids[2] as f32, 0.]);
                    }
                }
                out.texels.resize(offset + rings.len(), [0.; 4]);
                for (i, ring) in rings.into_iter().enumerate() {
                    out.texels[offset + i] = [out.texels.len() as f32, ring.len() as f32, 0., 0.];
                    out.texels.extend(ring);
                }
            }
            out.sections.push((sec, offset));
        }
        out
    }
}
impl Frame {
    // All indexed positions and their normal rings come from this same section.
    // The correction table is needed only for actually changed positions or
    // normal references. An identity correction cannot affect the shader.
    // delta.w is a conservative flag: at least one incident triangle contains
    // a changed reference position. Never use an approximate displacement here.
    pub fn append_correction(&mut self, part:usize, base:&[Vec3], fitted:&[Vec3],
        reference:Option<&[Vec3]>, indices:&[u32], normal_eps_sq:f32, force_dense:bool)
    {
        let section=&self.owner.sections[part].0;
        let positioned=force_dense || section.vertices.iter().any(|&i| fitted[i]!=base[i]);
        let rotate=reference.is_some_and(|r|force_dense ||
            section.vertices.iter().any(|&i|r[i]!=fitted[i]));
        if !positioned && !rotate {return;}
        let stride=if rotate{3}else{1};
        let mut affected=Vec::new();
        if rotate && !force_dense {
            let r=reference.unwrap();
            let changed:Vec<_>=section.vertices.iter().map(|&i|r[i]!=fitted[i]).collect();
            affected.resize(section.vertices.len(),false);
            for t in indices.chunks_exact(3){
                let a=section.slot[t[0] as usize] as usize;
                let b=section.slot[t[1] as usize] as usize;
                let c=section.slot[t[2] as usize] as usize;
                if changed[a]||changed[b]||changed[c]{
                    affected[a]=true; affected[b]=true; affected[c]=true;
                }
            }
        }
        self.dynamic[self.table+part]=[self.dynamic.len() as f32,stride as f32,normal_eps_sq,0.];
        self.dynamic.reserve(section.vertices.len()*stride);
        for (slot,&i) in section.vertices.iter().enumerate(){
            let ring=rotate && (force_dense||affected[slot]);
            self.dynamic.push((fitted[i]-base[i]).extend(if ring{1.}else{0.}).to_array());
            if rotate{
                self.dynamic.push(reference.unwrap()[i].extend(0.).to_array());
                self.dynamic.push(fitted[i].extend(0.).to_array());
            }
        }
    }
    pub fn new(
        owner: Arc<Static>,
        palettes: &[Vec<Mat4>],
        weights: &[Vec<f32>],
        center: Vec3,
        scale: f32,
    ) -> Self {
        let mut dynamic = Vec::new();
        for palette in palettes {
            for &m in palette {
                dynamic.extend(m.to_cols_array_2d());
                let a = glam::Mat3::from_mat4(m);
                let n = if a.determinant().abs() > 1e-12 {
                    a.inverse().transpose()
                } else {
                    glam::Mat3::ZERO
                };
                dynamic.extend(Mat4::from_mat3(n).to_cols_array_2d());
            }
        }
        debug_assert_eq!(dynamic.len(), owner.bones * 8);
        for part in &owner.parts {
            for i in 0..part.count {
                dynamic.push([
                    weights
                        .get(part.node)
                        .and_then(|v| v.get(i))
                        .copied()
                        .unwrap_or(0.),
                    0.,
                    0.,
                    0.,
                ]);
            }
        }
        let eligible = vec![false; owner.parts.len()];
        let skip_normals = vec![false; owner.parts.len()];
        let table = dynamic.len();
        dynamic.resize(table + owner.parts.len(), [0.; 4]);
        Self {
            primitives: Vec::new(),
            owner,
            dynamic,
            eligible,
            skip_normals,
            table,
            center: [center.x, center.y, center.z, scale],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn section_slots_follow_the_index_buffer() {
        let s = Section::new(6, &[4, 0, 3, 3, 1, 4]);
        assert_eq!(s.vertices, [4, 0, 3, 1]);
        assert_eq!(s.slot, [1, 3, u32::MAX, 2, 0, u32::MAX]);
    }
    #[test]
    fn gpu_skin_shared_materials_reuse_static_morphs_and_dynamic_weights() {
        let positions = [Vec3::X, Vec3::Y];
        let normals = [Vec3::Z; 2];
        let influences = [([0, 1, 0, 0], [0.5, 0.5, 0., 0.]); 2];
        let morphs = vec![Arc::from([Vec3::Y, Vec3::X])];
        let source = || Source {
            indices: &[],
            key: [1, 2, 0, 0],
            positions: &positions,
            normals: &normals,
            influences: &influences,
            extra: &[],
            morphs: &morphs,
            normal_morphs: &[],
            bone_base: Some(0),
            node: 0,
        };
        let owner = Arc::new(Static::new(&[source(), source()], 2));
        assert_eq!(owner.parts[0].ids, owner.parts[1].ids);
        assert_eq!(owner.texels.len(), 18);
        let frame = Frame::new(
            owner.clone(),
            &[vec![Mat4::IDENTITY, Mat4::from_translation(Vec3::X)]],
            &[vec![0.25]],
            Vec3::ZERO,
            1.,
        );
        assert_eq!(frame.table, 17);
        assert_eq!(frame.dynamic.len(), 19);
        assert_eq!(frame.dynamic[owner.parts[0].weight_base][0], 0.25);
        let at = owner.parts[0].ids[0] as usize;
        assert_eq!(owner.texels[at + 2], [0., 8., 0., 0.]);
        assert_eq!(owner.texels[at + 7], [0., 1., 0., 0.]);
    }
}

#[cfg(test)]
pub(super) fn verify_correction_streams(a:&Frame,b:&Frame)->(usize,usize,usize,usize){
    // Compare dense and sparse exactly. Reconstruct the invariant for each
    // skipped ring from its original adjacency, not from the optimized flags.
    assert!(Arc::ptr_eq(&a.owner,&b.owner));
    assert_eq!(a.table,b.table);
    for (i,(x,y)) in a.dynamic[..a.table].iter().zip(&b.dynamic[..b.table]).enumerate(){
        assert_eq!(x,y,"pre-correction bone/morph row {i}");
    }
    let xyz=|v:&[f32;4]|[v[0],v[1],v[2]];
    let (mut dense_rings,mut sparse_rings)=(0,0);
    for part in 0..a.owner.parts.len(){
        let [a_base,a_stride,eps,_]=a.dynamic[a.table+part];
        let [b_base,b_stride,eps2,_]=b.dynamic[b.table+part];
        let (a_base,a_stride,b_base,b_stride)=(a_base as usize,a_stride as usize,b_base as usize,b_stride as usize);
        if a_base==0 {assert_eq!(b_base,0);continue;}
        if b_base!=0 {assert_eq!(eps,eps2);}
        let (section,offset)=&a.owner.sections[part];
        for i in 0..section.vertices.len(){
            let ai=a_base+a_stride*i;
            let ad=xyz(&a.dynamic[ai]);
            let (bd,flag)=if b_base>0{
                (xyz(&b.dynamic[b_base+b_stride*i]),b.dynamic[b_base+b_stride*i][3]>0.)
            }else{([0.;3],false)};
            assert_eq!(ad,bd,"delta mismatch in part {part} slot {i}");
            if a_stride==3{
                dense_rings+=1;
                if b_stride==3 {
                    let bi=b_base+b_stride*i;
                    assert_eq!(&a.dynamic[ai+1..ai+3],&b.dynamic[bi+1..bi+3]);
                }
                if flag {assert_eq!(b_stride,3);sparse_rings+=1;}
                else{
                    let meta=a.owner.texels[offset+i];
                    let (at,count)=(meta[0] as usize,meta[1] as usize);
                    for faces in &a.owner.texels[at..at+count]{
                        for &v in &faces[..3]{
                            let j=a_base+a_stride*v as usize;
                            assert_eq!(&a.dynamic[j+1],&a.dynamic[j+2],
                                "skipped normal ring has moved neighbours");
                        }
                    }
                }
            }else {assert!(!flag);}
        }
    }
    (a.dynamic.len()*16,b.dynamic.len()*16,dense_rings,sparse_rings)
}

#[cfg(test)]
mod correction_tests {
    use super::*;
    #[test]
    fn exact_identity_and_sparse_normal_rings() {
        let base=[Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::Z,Vec3::Z+Vec3::X,Vec3::Z+Vec3::Y];
        let normals=[Vec3::Z;6];let influences=[([0,0,0,0],[1.,0.,0.,0.]);6];
        let indices=[0,1,2,3,4,5];
        let owner=Arc::new(Static::new(&[Source{
            indices:&indices,key:[0;4],positions:&base,normals:&normals,influences:&influences,
            extra:&[],morphs:&[],normal_morphs:&[],bone_base:Some(0),node:0
        }],1));
        let frame=||Frame::new(owner.clone(),&[vec![Mat4::IDENTITY]],&[vec![]],Vec3::ZERO,1.);
        for (movement,reference_follows) in [(0.,false),(0.1,false),(0.1,true)]{
            let mut fitted=base;fitted[0].z+=movement;
            let reference=if reference_follows {fitted}else{base};
            let (mut a,mut b)=(frame(),frame());
            a.append_correction(0,&base,&fitted,Some(&reference),&indices,0.00001,true);
            b.append_correction(0,&base,&fitted,Some(&reference),&indices,0.00001,false);
            let (_,_,dense,sparse)=verify_correction_streams(&a,&b);
            assert_eq!(dense,6);
            assert_eq!(sparse,if movement!=0. && !reference_follows {3}else{0});
            let info=b.dynamic[b.table];
            if movement==0. {assert_eq!(info[0],0.);}
            else if reference_follows{assert_eq!(info[1],1.);}
            else{assert_eq!(info[1],3.);}
        }
    }
    #[test]
    #[ignore="explicit local fixture; no window, compare actual posed corrective buffers; run by itself"]
    fn actual_correction_submission_probe(){
        use super::super::{frame::FrameCache,rig::Rig,nylon::Simulator,scene::View};
        let path=std::env::var("OPENANIMATES_CORRECTION_PROBE_ASSET").expect("explicit local fixture");
        let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
        rig.upload(&eframe::egui::Context::default()).unwrap();
        let mut state=crate::Companion::default();
        let mut cache_a=FrameCache::default();let mut cache_b=FrameCache::default();
        let mut nylon_a=Simulator::default();let mut nylon_b=Simulator::default();
        let rect=eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO,eframe::egui::vec2(900.,940.));
        let view=View::for_state(rect,state.distance_scale(),&state,rig.turn_pivot(&state));
        let (init,_,_)=cache_a.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut nylon_a));
        let origin=init.model.anchor(crate::Target::LeftHand).expect("hand");
        // Priming only reads the initial anchor. Both experimental paths must
        // start a genuinely fresh fixed-step clock (reset_physics alone keeps
        // Simulation.last and its step accumulator).
        cache_a=FrameCache::default();
        cache_b=FrameCache::default();
        nylon_a=Simulator::default();
        nylon_b=Simulator::default();
        let saved=VALIDATED.swap(true,std::sync::atomic::Ordering::Relaxed);
        state.press(crate::Target::LeftHand).unwrap();
        let mut bytes=[0usize;2];let mut rings=[0usize;2];
        for i in 0..6{
            state.advance(16);
            let reach=Some((crate::Target::LeftHand,origin+Vec3::new(0.07,0.16+0.01*i as f32,0.09)));
            // Moving reach guarantees a new frame and keeps previous buffers for recycling.
            std::env::set_var("ANI_FORCE_DENSE_CORRECTIONS","1");
            std::env::set_var("ANI_NO_FACE_CACHE","1");
            std::env::set_var("ANI_NO_CONTACT_CELL_PRUNE","1");
            std::env::set_var("ANI_NO_GARMENT_CACHE","1");
            let a=cache_a.prepare_nylon(&rig,&state,None,reach,None,view,None,Some(&mut nylon_a)).0;
            let ag=a.model.gpu_skin.as_ref().unwrap();
            std::env::remove_var("ANI_FORCE_DENSE_CORRECTIONS");
            std::env::remove_var("ANI_NO_FACE_CACHE");
            std::env::remove_var("ANI_NO_CONTACT_CELL_PRUNE");
            std::env::remove_var("ANI_NO_GARMENT_CACHE");
            let b=cache_b.prepare_nylon(&rig,&state,None,reach,None,view,None,Some(&mut nylon_b)).0;
            let bg=b.model.gpu_skin.as_ref().unwrap();
            let (x,y,p,q)=verify_correction_streams(ag,bg);
            if i>=1{
                assert_eq!(a.model.face_count(),b.model.face_count());
                for (u,v) in a.model.faces().iter().zip(b.model.faces()){
                    assert_eq!(u.vertices,v.vertices);assert_eq!(u.target,v.target);assert_eq!(u.color,v.color);
                }
                assert_eq!(a.model.indexed,b.model.indexed);
                assert_eq!(a.model.surfaces.len(),b.model.surfaces.len());
                for (u,v) in a.model.surfaces.iter().zip(&b.model.surfaces){
                    let fields=|s:super::super::scene::Surface|(s.source,s.texture,s.uv,s.gloss);
                    assert_eq!(u.map(fields),v.map(fields));
                }
                assert_eq!(a.model.fragment_faces.len(),b.model.fragment_faces.len());
                for (u,v) in a.model.fragment_faces.iter().zip(&b.model.fragment_faces){
                    assert_eq!((u.part,u.ids,u.blend,u.normals,u.double_sided,u.skin),
                               (v.part,v.ids,v.blend,v.normals,v.double_sided,v.skin));
                }
                assert_eq!(a.model.nylon_faces.len(),b.model.nylon_faces.len());
                for (idx,u) in &a.model.nylon_faces{
                    let v=&b.model.nylon_faces[idx];
                    assert_eq!((u.part,u.source,u.bary,u.mask_uv ),
                               (v.part,v.source,v.bary,v.mask_uv ));
                }
                assert_eq!(a.model.shoe_sides,b.model.shoe_sides);
                assert_eq!(a.model.grip_passthrough,b.model.grip_passthrough);
                if i==5{
                    for y in [0.2,0.5,0.8]{
                        for x in [0.2,0.5,0.8]{
                            let cursor=Some(eframe::egui::pos2(x*900.,y*940.));
                            let pick=|f:&super::super::frame::Prepared|
                                super::super::input_mask::pick(f.faces(),&f.model,&rig,cursor,view);
                            assert_eq!(pick(a),pick(b));
                        }
                    }
                    println!("face metadata cache: retained prefix {} of {} parts",b.model.face_runs.len(),bg.primitives.len());
                }
                bytes[0]+=x;bytes[1]+=y;rings[0]+=p;rings[1]+=q;
            }
        }

        VALIDATED.store(saved,std::sync::atomic::Ordering::Relaxed);
        println!("actual five posed frames dense→sparse avg correction bytes {}→{}, avg normal ring vertices {}→{}, geometry unchanged",bytes[0]/5,bytes[1]/5,rings[0]/5,rings[1]/5);
    }
}
