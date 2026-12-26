// CPU-authored upper bound of BedShared. Existing vertex motion supplies exact controls.
uniform vec4 bedMotion;


float phoneBedRead146(vec2 xz, bool fold) {
    ivec2 k=ivec2(floor((xz-vec2(-2.92,-.68))/vec2(.045,.058)));
    if(any(lessThan(k,ivec2(0))) || any(greaterThanEqual(k,ivec2(32,40)))) return -2.;
    uvec2 heights=texelFetch(bedHeight152,k,0).rg;
    uint q=fold?heights.g:heights.r;
    return q==0u?-2.:.28+.0025*float(q);
}
float phoneFoldOffset146(vec2 xz,float y) {
    float x=xz.x+2.50-.052*sin(bedMotion.x);
    float ch=smoothstep(-.44,.40,xz.y)*(1.-smoothstep(.68,1.16,xz.y));
    float a=exp(-12.*x*x)*smoothstep(-2.87,-2.65,xz.x);
    float kn=.080*exp(-13.*(xz.y+.02)*(xz.y+.02));
    float waves=.009*sin(38.*x+6.*xz.y)+.005*cos(21.*xz.y-17.*x);
    return y+a*(1.-smoothstep(.92,1.22,xz.y))
        *(.100+.125*ch+kn+waves+.004*bedMotion.z*ch)*smoothstep(0.,1.,bedMotion.y);
}
float phoneBedTop146(vec2 xz) {
    float cover=smoothstep(0.,1.,bedMotion.y);
    float center=1.-smoothstep(.19,.52,abs(xz.x+2.50));
    float unshift=xz.y;
    for(int i=0;i<2;i++) unshift=xz.y+.106*cover*center
                                    *smoothstep(.38,1.12,unshift)*(1.-smoothstep(1.18,1.48,unshift));
    vec2 at=vec2(xz.x,unshift);
    float fixedTop=phoneBedRead146(xz,false);
    float coverTop=phoneFoldOffset146(at,phoneBedRead146(at,true));
    return max(fixedTop,coverTop);
}

bool phoneCaseBlocks146(vec3 from,vec3 to) {
    mat3 invert=transpose(mat3(phoneModel)); // same orthonormal rigid transform as the glass
    vec3 a=invert*(from-phoneModel[3].xyz),d=invert*(to-from);
    vec3 lo=vec3(-.041,-.0054,-.081),hi=vec3(.041,.0053,.081);
    float enter=.005,exit=.995;
    for(int k=0;k<3;k++){
        if(abs(d[k])<.000001){if(a[k]<lo[k] || a[k]>hi[k]) return false;}
        else {
            float t0=(lo[k]-a[k])/d[k],t1=(hi[k]-a[k])/d[k];
            enter=max(enter,min(t0,t1));exit=min(exit,max(t0,t1));
            if(enter>exit) return false;
        }
    }
    return true;
}
bool phoneBedBlocked146(vec3 from,vec3 to) {
    if(phoneCaseBlocks146(from,to)) return true;
    float span=length(to-from);
    float start=clamp(.033/max(span,.001),.10,.42); // skip receiver's own quantized cell
    // Bounded conservative bed-only ray: reject segments below quantized mattress,
    // pillow or duvet top. No claim of general mesh/room ray tracing.
    for(int i=0;i<12;i++){
        vec3 q=mix(from,to,mix(start,.94,float(i)/11.));
        if(q.y+.008<phoneBedTop146(q.xz)) return true;
    }
    return false;
}