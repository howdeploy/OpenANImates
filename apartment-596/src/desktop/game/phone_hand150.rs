//! Dedicated phone grip. Part 250 is rendered only with its audited room assets.
use super::interior::Vertex;
#[cfg(feature="room-dev")]
pub(super) fn enabled() -> bool {
    std::env::var("OPENANI_QA_PHONE_MESH150").as_deref()==Ok("1")
}
#[cfg(not(feature="room-dev"))]
pub(super) fn enabled() -> bool { false }
pub(super) const PART:u8=250;
pub(super) fn append(vertices:&mut Vec<Vertex>, body:&mut Vec<u32>) {
    let data=include_bytes!("phone_hand150.bin");
    let read=|i:usize|u32::from_le_bytes(data[i..i+4].try_into().unwrap());
    let n=read(0) as usize;
    let tris=read(4) as usize;
    assert!(n<1800 && tris<3600 && data.len()==8+n*28+tris*12,"bad phone-hand asset");
    let base=vertices.len() as u32;
    for i in 0..n{
        let f=|k|f32::from_bits(read(8+i*28+k));
        vertices.push([f(0),f(4),f(8),f(12),f(16),f(20),f(24),0.,
                       191./255.,245./255.,253./255.,22.,PART as f32,1.,1.]);
    }
    for i in 0..tris*3{
        let j=read(8+n*28+i*4);
        assert!(j<n as u32,"bad phone-hand index");
        body.push(base+j);
    }
}
pub(super) fn inject(vert:String) -> String {
    let start="}else if(part==8 || part==9 || part==21 || part==22 || part==23 || part==46 || part==53 || part==54 || part==58 || part==59 || part==60){";
    let branch=r#"
    }else if(part==250){
        if(!phoneMesh150 || contact.x!=53. || contact.z>=0. || opacity<.002){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        // Fade is smoothly interpolated in the material, not the flat opacity channel.
        p=(hand*vec4(p,1.)).xyz;
        N=mat3(hand)*N;
    }else if(part==8 || part==9 || part==21 || part==22 || part==23 || part==46 || part==53 || part==54 || part==58 || part==59 || part==60){
        if(phoneMesh150 && (part==53 || part==54) && contact.x==53. && contact.z<0.){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
"#;
    let applied=vert.replacen(start,branch,1);
    assert!(applied!=vert,"wrong room shader for phone-only prototype");
    let applied=applied.replacen("uniform bool brewHandsOnly109;","uniform bool brewHandsOnly109; uniform bool phoneMesh150;",1);
    assert!(applied!=vert,"wrong room shader for phone-only prototype");
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("PHONE150_PROTOTYPE_MESH native hand body path part 250");}
    applied
}

pub(super) fn fragment(frag:String) -> String {
    let old="alpha=opacity*(.36+.44*smoothstep(.39,.92,rim));";
    let patched=frag.replacen(old,"alpha=opacity*(.36+.44*smoothstep(.39,.92,rim))*(assembly==250?clamp(uv.x,0.,1.):1.);",1);
    assert!(patched!=frag,"wrong hand material for phone-only prototype");
    patched
}