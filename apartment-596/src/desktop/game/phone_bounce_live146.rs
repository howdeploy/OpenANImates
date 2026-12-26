use std::sync::atomic::{AtomicU8, Ordering};
static CASE: AtomicU8=AtomicU8::new(u8::MAX);
pub(in crate::ui::game) fn qa_case()->u8{ CASE.load(Ordering::Relaxed) }

pub(in crate::ui::game) fn set_case(i:usize){ CASE.store(i.min(5) as u8,Ordering::Relaxed); }
pub(super) fn controls()->[f32;2] {
    match CASE.load(Ordering::Relaxed) {
        u8::MAX=>[1.,0.], i if i%4==1=>[1.,0.], i if i%4==3=>[1.,1.], _=>[0.,0.]
    }
}
pub(super) fn inject(frag:&str)->Option<String>{
    const DECL:&str="vec3 tvColor(vec2 at) {";
    const SHADE:&str="    vec3 painted=color*fill+reflection*coating*(1.-.72*cavity);";
    if frag.matches(DECL).count()!=1 || frag.matches(SHADE).count()!=1 || frag.contains("phoneBedBlocked146("){return None;}
    let pieces=concat!("uniform highp usampler2D bedHeight152; uniform vec2 phoneBounce146Test;","\n",include_str!("bed_trace146.glsl"),"\n",include_str!("phone_bounce146_indirect.glsl"));
    let frag=frag.replacen(DECL,&format!("{pieces}\n{DECL}"),1);
    Some(frag.replacen(SHADE,&format!(r#"    if(phoneBounce146Test.x>.5 && phoneState.x>.5 && phoneState.w>.5 && phoneState.z>.32) {{
        bool fingers=false;
        bool quilt=assembly==92 && (kind==4 || (kind==3 && tint.b<.81)) && localPoint.y>.51
                   && N.y>.16*length(N) && dot(N,eye-world)>0.;
        if(fingers || quilt) {{
            vec3 bounce=phoneBounce146(world,N*inversesqrt(max(dot(N,N),1.e-10)),fingers);
            if(phoneBounce146Test.y>.5) {{
                // Mask view of actually unoccluded receivers, independent of emissive RGB.
                if(bounce.r>.0005) {{ vec3 mark=fingers?vec3(1.,0.,.63):vec3(0.,1.,.12); result=vec4(mark*alpha,alpha); return; }}
            }} else fill+=bounce;
        }}
    }}
{SHADE}"#),1))
}