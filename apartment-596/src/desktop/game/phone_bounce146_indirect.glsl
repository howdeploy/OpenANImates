// Experimental V2. Keep in QA only until white/black/red and matched-pose RTX approval.
vec3 phoneBounce146(vec3 pos, vec3 normal, bool handReceiver) {
    vec3 u=phoneModel[0].xyz, f=phoneModel[1].xyz, v=phoneModel[2].xyz;
    vec3 center=phoneModel[3].xyz+.0053*f;
    vec3 p=pos-center;
    if(dot(p,p)>(handReceiver?.247*.247:.667*.667)) return vec3(0.);
    if(!handReceiver && normal.y<=.16) return vec3(0.);

    vec2 offset=clamp(vec2(dot(p,u),dot(p,v)),vec2(-.031,-.058),vec2(.031,.058));
    vec3 toGlass=-p+u*offset.x+v*offset.y;
    float front=dot(p,f);
    float rr=dot(toGlass,toGlass);
    float reach=handReceiver?.18:.60;
    float ndl=dot(normal,toGlass);
    float gain=0.;
    if(front>.00005 && rr<reach*reach && ndl>0. && (handReceiver || center.y>pos.y)){
        float invLen=inversesqrt(max(rr,1.e-8));
        float angular=smoothstep(0.,.45,front*invLen)*smoothstep(0.,.58,ndl*invLen);
        float range=1.-smoothstep(reach*.62,reach,sqrt(rr));
        gain=(handReceiver?.22:.19)*angular*range/(1.+rr*42.);
    }

    // The floor-facing duvet in many normal views sits behind the glass plane:
    // it does not receive primary screen illumination. Approximate one weak
    // secondary scatter around the lower grip, distinct from direct transmission.
    // Same physical +Y cloth side, below the proxy and never through the pillow.
    if(!handReceiver && abs(p.y)<.45 && abs(p.x)<.46 && abs(p.z)<.46){
        vec3 scatter=center+u*clamp(-u.y*.099,-.051,.051)
                             +v*clamp(-v.y*.137,-.091,.091)+f*.026;
        vec3 q=scatter-pos;
        float sq=dot(q,q);
        float topFacing=dot(normal,q);
        if(q.y>.018 && sq<.42*.42 && topFacing>0. && !phoneBedBlocked146(pos,scatter)){
            float invLen=inversesqrt(max(sq,1.e-8));
            float fall=1.-smoothstep(.18,.42,sqrt(sq));
            float diffuse=smoothstep(.04,.78,topFacing*invLen);
            float secondary=.155*fall*diffuse/(1.+30.*sq);
            gain=max(gain,secondary);
        }
    }

    if(gain<.0005) return vec3(0.);
    if(phoneBounce146Test.y>.5) return vec3(gain);

    vec3 light=vec3(0.);
    for(int row=0;row<3;row++) for(int col=0;col<3;col++) {
        vec2 at=vec2(.18+.32*float(col),.22+.27*float(row));
        vec3 encoded=textureLod(phoneScreen,at,0.).bgr;
        light+=encoded*encoded;
    }
    vec2 dim=vec2(textureSize(phoneScreen,0));
    float aspect=dim.x/max(dim.y,1.);
    float coverage=min(aspect/(1280./676.),(1280./676.)/max(aspect,.0001));
    return (light/9.)*(coverage*gain*smoothstep(.32,.96,phoneState.z));
}