//! Targeted optics audit of the authored vanity; no textures or material tags changed.
pub(super) fn fragment(s:&str)->Option<String>{
    let mode=mode2();
    let mut out=s.replacen("float fixtureGlint(vec3 n,vec3 view,vec3 d){",
        &format!("#define BATH_OPTICS_MODE2 {mode}\nfloat fixtureGlint(vec3 n,vec3 view,vec3 d){{"),1);
    let changes=[
        (r##"float fixtureGlint(vec3 n,vec3 view,vec3 d){"##,r##"float bathOpticalDisc2(vec3 n,vec3 view,vec3 d,float polish){
    // Single continuously fading response to the actual 468 mm opal fitting.
    // The apparent light radius, not two hand-cut brightness plateaus, sets the edge.
    float r2=max(dot(d,d),.035);
    vec3 l=d*inversesqrt(r2);
    vec3 h=l+view;
    float nh=max(0.,dot(n,h)*inversesqrt(max(dot(h,h),.0001)));
    float facing=max(dot(n,l),0.);
    float spread=polish*polish+.234*.234/r2;
    float response=exp(-2.05*(1.-nh)/max(.012,spread));
    return .245*response*smoothstep(0.,.26,facing)/(1.+.22*r2);
}
float fixtureGlint(vec3 n,vec3 view,vec3 d){"##),
        (r##"    bool craftNickel204=craftMetal204 && tint.b>tint.r*1.12 && tint.b>.59 && tint.g>.60;"##,r##"    bool craftNickel204=craftMetal204 && tint.b>tint.r*1.12 && tint.b>.59 && tint.g>.60;
    bool opticalTap2=craftBasinTap204 && craftBrass204;
    bool opticalBowl2=bathFixture && kind==49 && tint.r>.95 && tint.g>.92 &&
        abs(world.x-4.881)<.368 && world.z>6.443 && world.z<6.809 && world.y>.894 && world.y<1.115;
#if BATH_OPTICS_MODE2 == 4
    if(opticalTap2 || opticalBowl2){result=vec4(normalize(N)*.5+.5,1.);return;}
#endif"##),
        (r##"        color*=1.+silk*(craftBrass204?.035:craftNickel204?.022:0.);"##,r##"#if BATH_OPTICS_MODE2 == 0 || BATH_OPTICS_MODE2 == 2
    if(!opticalTap2)
#endif
        color*=1.+silk*(craftBrass204?.035:craftNickel204?.022:0.);"##),
        (r##"                shine=ceiling*fixtureGlint(n,view,key-world);"##,r##"                shine=ceiling*fixtureGlint(n,view,key-world);
#if BATH_OPTICS_MODE2 == 0
                if(opticalTap2 || opticalBowl2){
                    float mixEdge=opticalTap2?1.:
                        (smoothstep(4.513,4.532,world.x)*(1.-smoothstep(5.230,5.249,world.x))*
                         smoothstep(6.443,6.464,world.z)*(1.-smoothstep(6.788,6.809,world.z)));
                    vec3 emitter=vec3(5.218,2.717,5.84);
                    float diffused=ceiling*bathOpticalDisc2(n,view,emitter-world,opticalBowl2?.154:.197);
                    shine=mix(shine,diffused,mixEdge);
                }
#elif BATH_OPTICS_MODE2 == 3
                if(opticalTap2 || opticalBowl2) shine=0.;
#endif"##),
    ];
    for (a,b) in changes {
        if out.matches(a).count()!=1{return None;}
        out=out.replacen(a,b,1);
    }
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("BATH_OPTICS2 mode={mode}");}
    Some(out)
}
fn mode2()->u8{
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
        return match std::env::var("OPENANI_QA_BATH_OPTICS2").as_deref(){
            Ok("old")=>1,Ok("no-brush")=>2,Ok("no-direct")=>3,Ok("normals")=>4,_=>0,
        };
    }
    0
}
