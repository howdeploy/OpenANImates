//! The native scene keeps existing minimum-cost planar reflection and its external hash.
use super::Room;
pub(super) fn levels(room:&Room)->[f32;2]{
    let mut out=[if room.home.bath_task192 {1.} else {0.},if room.home.bath_night192 {1.} else {0.}];
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
        if let Ok(value)=std::env::var("OPENANI_QA_BATHLIGHT192"){
            if let Ok(mask)=value.parse::<u8>(){out=[f32::from(mask&1),f32::from((mask>>1)&1)];}
        }
    }
    out
}
pub(super) fn fragment(s:&str)->String {
    let changes = [
        (r##"uniform int shadowPass;"##,r##"uniform int shadowPass;
uniform vec2 bathAux192;"##),
        (r##"vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){"##,r##"
vec3 bathAuxBounce192(vec3 p,vec3 n,float ao){
    // Existing mirror bar is 620 mm wide, centered on the basin.
    // A continuous segment broadens the lit area without another shadow pass.
    if(p.x<4.052 || p.x>6.541 || p.z<4.647 || p.z>6.942) return vec3(0.);
    vec3 result192=vec3(0.);
    if(bathAux192.x>.001){
        vec3 d=vec3(clamp(p.x,4.615,5.148),2.087,6.779)-p;
        float r2=dot(d,d);
        float nd=dot(n,d)*inversesqrt(max(r2,.0036));
        float aim=(.30+.70*smoothstep(-.18,.66,d.z*inversesqrt(max(r2,.0036))));
        float lower=1.-smoothstep(1.93,2.34,p.y);
        float direct=(.13+.87*max(nd,0.))*aim*lower/(.81+1.5*r2);
        result192+=vec3(1.,.921,.804)*bathAux192.x*.59*direct*(.67+.33*ao);
    }
    if(bathAux192.y>.001 && p.y<.285 && p.z>5.80){
        // Hidden LED below the lower shelf, facing down. Shape the penumbra on
        // the tile and mat; the source is never drawn as a bare bright strip.
        float dx=p.x-clamp(p.x,4.51,5.236);
        float dz=p.z-6.518;
        float across=(1.-smoothstep(.02,.36,abs(dx)));
        float edge=(1.-smoothstep(.08,.63,abs(dz)));
        float fall=1.-smoothstep(.055,.285,p.y);
        float floor=pow(max(n.y,0.),1.5);
        float soft=across*edge*fall*floor/(1.+5.2*dz*dz+3.9*dx*dx);
        result192+=vec3(1.,.758,.506)*bathAux192.y*.274*soft*(.72+.28*ao);
        // The lowest part of the cabinet may receive a little reflected tile.
        float bounce=across*(1.-smoothstep(.065,.20,abs(dz)))*smoothstep(.02,.20,p.y)
            *(1.-smoothstep(.23,.285,p.y))*max(-n.y,0.);
        result192+=vec3(1.,.748,.495)*bathAux192.y*.040*bounce;
    }
    return result192;
}
vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){"##),
        (r##"vec3 warm=bath?vec3(.916,.975,1.):vec3(1.,.892,.743);"##,r##"vec3 warm=bath?vec3(.995,.961,.901):vec3(1.,.892,.743);"##),
        (r##"pool=power*1.28*mix(direct,soft,upper);"##,r##"pool=power*(bath?1.13:1.28)*mix(direct,soft,upper);"##),
        (r##"        if(bath){ if(zones.w>0.) pool+=zones.w*.41*pendant(vec3(4.881,2.07,6.76)-p,n); }"##,r##""##),
        (r##"return ambient+warm*(.184*power+pool*(.70+.30*ao))*adapt;"##,r##"return ambient+warm*(.184*power+pool*(.70+.30*ao))*adapt+(bath?bathAuxBounce192(p,n,ao):vec3(0.));"##),
        (r##"    if(kind==55 && ceiling>.001) {"##,r##"    if(kind==55 && world.x>4.565 && world.x<5.197 && world.y>2.068 && world.y<2.122
        && world.z>6.761 && world.z<6.819){
        float edge=smoothstep(.249,.314,abs(world.x-4.881));
        vec3 glass=vec3(.248,.231,.202)*(.51+.35*zones.w+.16*skyLevel());
        vec3 opal=mix(vec3(1.04,.987,.865),vec3(.89,.812,.639),edge*.39);
        result=vec4(mix(glass,opal,clamp(bathAux192.x,0.,1.)),1.);
        return;
    }
    if(kind==55 && ceiling>.001) {"##),
    ];
    if changes.iter().any(|(a,_)|!s.contains(*a)){return s.into();}
    changes.into_iter().fold(s.to_owned(),|text,(a,b)|text.replacen(a,b,1))
}
