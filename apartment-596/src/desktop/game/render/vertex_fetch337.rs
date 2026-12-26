// QA-only, lossless first-use vertex fetch order, following the remap principle
// documented by meshoptimizer (https://github.com/zeux/meshoptimizer).
// No dependency, no vertex welding, no triangle reorder, no reduction.
use super::interior;
pub(super) fn requested()->bool {
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_VERTEX_FETCH337").as_deref()==Ok("1")
}
pub(super) fn shader_ok(v:&str,f:&str)->bool {
    use sha2::{Digest,Sha256};
    let vh=format!("{:x}",Sha256::digest(v.as_bytes()));
    let fh=format!("{:x}",Sha256::digest(f.as_bytes()));
    let known=(vh.as_str(),fh.as_str())==(
        "7f30e3cf5e00faa470fd61f844ed5d32e009c35bd4877ecbe68cf313c482187c",
        "f197a0210552dcd99b474e95c7a0766df64351b35031f510c259013bf14315ef")
        || (vh.as_str(),fh.as_str())==(super::static_diag280::VERT,super::static_diag280::FRAG);
    known && !v.contains("gl_VertexID") && !v.contains("gl_PrimitiveID")
        && !f.contains("gl_VertexID") && !f.contains("gl_PrimitiveID")
}
pub(super) fn reorder(scene:&mut interior::Scene, original_index_count:usize)->Result<(),String> {
    if !scene.exact_static280 {return Err("VERTEX_FETCH337 unknown scene asset".into());}
    let n=scene.vertices.len();
    if n>u32::MAX as usize || original_index_count>scene.indices.len(){return Err("VERTEX_FETCH337 invalid sizes".into());}
    let mut remap=vec![u32::MAX;n];
    let mut verts=Vec::with_capacity(n);
    for &idx in &scene.indices[..original_index_count] {
        let i=idx as usize;
        if i>=n{return Err("VERTEX_FETCH337 index outside VBO".into());}
        if remap[i]==u32::MAX {
            remap[i]=verts.len() as u32;
            verts.push(scene.vertices[i]);
        }
    }
    for (i,v) in scene.vertices.iter().enumerate() {
        if remap[i]==u32::MAX {
            remap[i]=verts.len() as u32;
            verts.push(*v);
        }
    }
    if verts.len()!=n{return Err("VERTEX_FETCH337 not permutation".into());}
    let mut seen=vec![false;n];
    for (old,&new) in remap.iter().enumerate() {
        let j=new as usize;
        if j>=n || seen[j] || scene.vertices[old].map(f32::to_bits)!=verts[j].map(f32::to_bits) {
            return Err("VERTEX_FETCH337 permuted bytes mismatch".into());
        }
        seen[j]=true;
    }
    let mut indices=Vec::with_capacity(scene.indices.len());
    for &old in &scene.indices {
        let Some(&new)=remap.get(old as usize) else {return Err("VERTEX_FETCH337 depth index out of range".into());};
        // Full record equality above means the indexed primitive remains bit-identical.
        indices.push(new);
    }
    let moved=remap.iter().enumerate().filter(|(i,j)|*i!=**j as usize).count();
    eprintln!("VERTEX_FETCH337 verified permutation vertices={n} moved={moved} indices={} original_indices={original_index_count}",indices.len());
    scene.vertices=verts;scene.indices=indices;
    Ok(())
}