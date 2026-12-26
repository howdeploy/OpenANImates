//! Final bathroom scoped composite and optical corrections. No resource or new pass.
use super::{Frame, Mesh, Vec3, glow, HasContext, interior};

pub(super) fn baseline()->bool{
    #[cfg(feature="room-dev")]
    {
        static OLD:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        return !*OLD.get_or_init(||std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
            std::env::var_os("OPENANI_QA_BATH_FINAL49_OLD").is_some());
    }
    #[cfg(not(feature="room-dev"))]
    true
}
pub(super) fn spray_visible(frame:&Frame)->bool{
    baseline() && frame.visible_wings&interior::BATH!=0 && frame.pose.shower_flow>0.001
}
pub(super) fn fresh(value:f32,start:f32,end:f32)->f32{
    let t=((value-start)/(end-start)).clamp(0.,1.);
    1.-t*t*(3.-2.*t)
}

pub(super) unsafe fn layers(gl:&glow::Context,mesh:&Mesh,eye:Vec3,variants:u32,
                            water:bool,spray:bool,glass:bool,_mirror:bool){
    if glass && eye.x>5.674 {super::draw_bath_screen2(gl,mesh);}
    // Steam is evaluated along the view ray in the same fragment shader for
    // each surface, including spray and water; no depth-writing fog cards.
    if water && mesh.mist_start>mesh.water_start {
        gl.draw_elements(glow::TRIANGLES,mesh.mist_start-mesh.water_start,glow::UNSIGNED_INT,mesh.water_start*4);
    }
    if spray {
        let mut start=0;
        for &(end,mask,wing,item) in &mesh.transparent{
            if wing==interior::BATH_SPRAY202 && mask&variants!=0 && item.is_none(){
                gl.draw_elements(glow::TRIANGLES,end-start,glow::UNSIGNED_INT,(mesh.opaque+start)*4);
            }
            start=end;
        }
    }
    if glass && eye.x<=5.674 {super::draw_bath_screen2(gl,mesh);}
}

pub(super) fn fragment(s:&str)->Option<String>{
    let changes=[
        ("    if(bathAux192.y>.001 && p.y<.285 && p.z>5.80){",r#"    if(bathAux192.y>.001 && p.y<.125){
        // Soft spill along the walking line from the real jamb, not a second
        // emitter: elongate the same under-cabinet pool along open floor.
        vec2 a=vec2(4.087,5.19), b=vec2(4.91,6.36), dir=b-a, q=p.xz-a;
        float t=clamp(dot(q,dir)/dot(dir,dir),0.,1.);
        float corridor=(1.-smoothstep(.08,.38,length(q-t*dir)))*
            smoothstep(4.063,4.16,p.x)*(1.-smoothstep(.035,.125,p.y));
        result192+=vec3(1.,.72,.45)*bathAux192.y*mix(.047,.118,t)*
            corridor*pow(max(n.y,0.),2.)*(.76+.24*ao);
    }
    if(bathAux192.y>.001){
        // Two small patches of bounce read the real enamel lip and latch
        // without turning on the ceiling or lighting the upper walls.
        float foot=(1.-smoothstep(.12,.55,abs(p.z-6.29)))*
            (1.-smoothstep(.015,.107,abs(p.x-5.673)))*
            (1.-smoothstep(.018,.095,abs(p.y-.608)));
        vec3 latch=p-vec3(4.053,.886,5.002+.98*home.y);
        float handle=(1.-smoothstep(.016,.048,length(latch*vec3(2.,.9,1.))))*max(n.x,0.);
        result192+=vec3(1.,.72,.45)*bathAux192.y*(.043*foot*max(n.y,0.)+.053*handle);
    }
    if(bathAux192.y>.001 && p.y<.285 && p.z>5.80){"#),
        ("uniform int bathMirrorUse2;","uniform int bathMirrorUse2;\nuniform vec2 bathMirrorTrust49;"),
        ("vec3 bathEnergy(){\n    return vec3(.230,.273,.302)*zones.w;",r#"vec3 bathEnergy(){
    // Cool inherited exterior wash biased to the real warm opal overhead.
    // The physically distant mirror bar contributes a tiny soft trace;
    // the lower lamp is a floor wash, not a room-sized source.
    return vec3(.243,.236,.217)*zones.w+vec3(.047,.040,.028)*bathAux192.x+"#),
        (r#"vec3(.047,.040,.028)*bathAux192.x+
}"#,r#"vec3(.047,.040,.028)*bathAux192.x;
}"#),
        ("        if(p.x>2.12 && p.z>4.58 && home.y>0. && zones.w>0.){","        if(p.x>2.12 && p.z>4.58 && home.y>0. && max(max(zones.w,bathAux192.x),bathAux192.y)>0.){"),
        ("if(t>0.) result+=bathEnergy()*t*portalSurface(vec3(4.01,1.28,4.93+.49*home.y),p,n,ao);",r#"if(t>0.) {
                vec3 entrance=vec3(4.01,1.28,4.93+.49*home.y);
                result+=bathEnergy()*t*portalSurface(entrance,p,n,ao);
                float stepLight=(1.-smoothstep(.038,.19,p.y))*pow(max(n.y,0.),2.)*
                   (1.-smoothstep(.15,.61,4.-p.x));
                result+=vec3(.039,.027,.015)*t*stepLight*bathAux192.y;
            }"#),
        ("    if(assembly==96){",r#"    vec3 deriv49x=dFdx(n),deriv49y=dFdy(n);
    float variance49=min(.09,.48*(dot(deriv49x,deriv49x)+dot(deriv49y,deriv49y)));
    if(assembly==96){"#),
        ("    bool polished=coating>0.;",r#"    bool bathCoat49=world.x>4.071 && world.x<6.535 && world.z>4.666 && world.z<6.932;
    bool enamel49=bathCoat49 && kind==49 && tint.r>.82 && tint.g>.81;
    bool tile49=bathCoat49 && kind==57;
    bool brass49=bathCoat49 && kind==2 && tint.r>tint.b*1.30 && tint.g>tint.b*1.08;
    bool grid49=bathCoat49 && kind==2 && (world.y<.054 || length(world-vec3(4.881,1.00,6.653))<.087);
    if(enamel49) coating=.76;
    if(tile49) coating=.43;
    if(brass49) coating=.62;
    if(grid49) coating=.33;
    bool polished=coating>0.;"#),
        ("            reflection=vec3(1.,.94,.84)*shine;",r#"            if(enamel49 || tile49 || brass49 || grid49){
                // Variance broadens the response only when neighboring
                // pixels see different normals; no screen-space grain.
                float variance=variance49;
                float rough=enamel49?.19:tile49?.42:brass49?.33:.49;
                float rr=sqrt(rough*rough+variance);
                float direct49=zones.w*bathOpticalDisc2(n,view,vec3(5.218,2.717,5.84)-world,rr)
                    *mix(.80,1.,smoothstep(0.,.09,variance));
                vec3 strip=vec3(clamp(world.x,4.65,5.111),2.091,6.776)-world;
                float task49=bathAux192.x*bathOpticalDisc2(n,view,strip,rr+.045)*.39;
                shine=direct49+task49;
            }
            reflection=vec3(1.,.94,.84)*shine;"#),
        ("float rim=curtainFabric==1?.09:curtainFabric==2?.19:.15;","float rim=bathCoat49 && kind==3 && assembly!=82 ? .066 : curtainFabric==1?.09:curtainFabric==2?.19:.15;"),
        ("if(tex.a>.92){result=vec4(tex.rgb*vec3(.95,.98,.97)+vec3(.009,.013,.015),1.);return;}",r#"float edge=min(min(st.x,1.-st.x),min(st.y,1.-st.y));
            float a=bathMirrorTrust49.y*smoothstep(.38,.97,tex.a)*smoothstep(0.,.017,edge);
            vec3 tint49=vec3(.185,.212,.225)*(.62+.38*zones.w+.24*bathAux192.x);
            vec3 real49=tex.rgb/max(tex.a,.23)*vec3(.95,.98,.97)+vec3(.009,.013,.015);
            result=vec4(mix(tint49,real49,a),1.);return;"#),
        ("if(reflected.a>.92) {",r#"if(reflected.a>.15) {
                float edge=min(min(st.x,1.-st.x),min(st.y,1.-st.y));
                float a=bathMirrorTrust49.x*smoothstep(.38,.97,reflected.a)*smoothstep(0.,.010,edge);
                vec3 mild=vec3(.185,.212,.225)*(.62+.38*zones.w+.24*bathAux192.x);
                reflected.rgb=mix(mild,reflected.rgb/max(reflected.a,.23),a);"#),
        ("void main(){","void bathScene49(){"),
    ];
    let mut f=s.to_owned();
    for (a,b) in changes{
        if f.matches(a).count()!=1{return None;}
        f=f.replacen(a,b,1);
    }
    f.push_str(r#"
void main(){
    bathScene49();
    if((assembly==77 || assembly==96 || assembly==181) && result.a>.0001 &&
       bathAir203.x>.003 && (bathMirrorMode==1 || bathMirrorMode==3 ||
         (eye.x>3.88 && eye.x<6.55 && eye.z>4.64 && eye.z<6.95))){
        result.rgb=steam203(result.rgb/result.a,world)*result.a;
    }
}
"#);
    Some(f)
}
