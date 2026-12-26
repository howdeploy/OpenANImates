uniform vec4 bathAir203,bathWipeA203,bathWipeB203;
uniform vec4 bathTrace258[12],bathTraceLife258[3],bathTraceLive258;
float fingerMask258(vec2 p,vec4 s){
    vec2 d=s.zw-s.xy;
    float t=clamp(dot(p-s.xy,d)/max(dot(d,d),.000001),0.,1.);
    float dist=length(p-s.xy-t*d);
    return 1.-smoothstep(.010,.017,dist);
}
float wipeMask203(vec3 p,vec4 w){
    vec2 q=p.xy-w.xy;
    q.x-=.28*q.y;
    return w.z*(1.-smoothstep(.63,1.,length(q/vec2(.119,.208))));
}
vec3 fogGlass203(vec3 c,vec3 p){
    if(bathAir203.y<.003) return c;
    float wipe=max(wipeMask203(p,bathWipeA203),wipeMask203(p,bathWipeB203));
    for(int i=0;i<12;i++){
        float life=bathTraceLife258[i/4][i%4];
        if(life>.003)wipe=max(wipe,life*fingerMask258(p.xy,bathTrace258[i]));
    }
    if(bathTraceLive258.x>4.)wipe=max(wipe,fingerMask258(p.xy,bathTraceLive258));
    float cond=bathAir203.y*(1.-.95*wipe);
    vec2 q=(p.xy-vec2(4.881,1.622))*vec2(31.,27.);
    float patch=.87+.09*sin(q.x*.43+sin(q.y*.61))+.04*cos(q.y*1.42-q.x*.3);
    vec3 milk=mix(vec3(.188,.246,.278),vec3(.69,.787,.816),clamp(.13+.44*zones.w+.34*bathAux192.x,0.,1.));
    float edge49=.84+.16*smoothstep(.15,.49,abs(p.x-4.881)+.39*abs(p.y-1.622));
    float micro49=.975+.025*sin(q.x*17.1+q.y*9.4)*sin(q.y*13.8);
    float deposition=mix(.73,.96,smoothstep(.55,.98,bathAir203.y));
    return mix(c,milk,clamp(cond*patch*deposition*edge49*micro49,0.,.77));
}
vec3 steam203(vec3 c,vec3 p){
    if(p.x<4.05 || p.x>6.55 || p.z<4.64 || p.z>6.95) return c;
    vec3 center=vec3(6.057,1.275,5.82);
    vec3 rad=vec3(.59,1.16,1.00);
    vec3 u=(eye-center)/rad, v=(p-eye)/rad;
    float vv=dot(v,v);
    float k=-dot(u,v);
    float disc=k*k-vv*(dot(u,u)-1.);
    if(disc<=0. || vv<.00001) return c;
    float span=sqrt(disc);
    float begin=max(0.,(k-span)/vv);
    float end=min(1.,(k+span)/vv);
    if(end<=begin) return c;
    vec3 q=mix(eye,p,mix(begin,end,.53));
    float rising=q.y*.9-roomTime*.12;
    float plume=.54+.24*sin(q.x*14.7+rising*4.1+sin(q.z*5.2))
                    +.16*sin(q.z*9.2-rising*3.3+sin(q.x*6.2));
    float optical=(end-begin)*length(p-eye)*clamp(plume,.18,.97)*bathAir203.x;
    float haze=1.-exp(-.33*optical);
    float lit=clamp(.14+.54*zones.w+.22*bathAux192.x,0.,1.);
    return mix(c,mix(vec3(.16,.235,.278),vec3(.71,.79,.81),lit),min(haze,.31));
}

vec3 bathWetTile203(vec3 c,vec3 p,vec3 n,vec3 view){
    // Only the shower-side glazed wall receives real droplets. Wall tile
    // elsewhere, and all dry states, keep the authored matte roughness.
    if(bathAir203.w<.003 || abs(p.x-6.530)>.008 || n.x>-.86 ||
       p.y<.43 || p.y>1.95 || abs(p.z-5.27)>.77) return c;
    float span=(1.-smoothstep(.19,.77,abs(p.z-5.27)))*
        smoothstep(.43,.69,p.y)*(1.-smoothstep(1.15,1.95,p.y));
    if(span<.003) return c;
    float y=p.y*.91-roomTime*.016;
    float film=.70+.21*sin(p.z*28.+sin(y*6.5))+.07*cos(p.z*69.+y*15.);
    float wet=bathAir203.w*span*clamp(film,.38,.98);
    vec3 key=normalize(vec3(5.218,2.720,5.84)-p);
    float halfAngle=max(0.,dot(n,normalize(view+key)));
    float broad=pow(halfAngle,23.);
    float tight=pow(halfAngle,74.);
    float room=min(zones.w,1.);
    // Thin water darkens pores at rest, narrower lamp reflection only at its true angle.
    return c*(1.-.108*wet)+vec3(.88,.93,.93)*(.012+.122*broad+.105*tight)*wet*room;
}
