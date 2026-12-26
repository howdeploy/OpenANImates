
// Local artificial contact, separate from real light depth maps and baked cavity.
float softContact158(vec2 delta, vec2 core, float radius, float falloff) {
    vec2 d=abs(delta)-max(core-vec2(radius),vec2(.002));
    float dist=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.)-radius;
    return 1.-smoothstep(-.007,falloff,dist);
}
float contactFeet158(vec2 p,vec2 center,vec2 span,float tight,float feather) {
    vec2 at=abs(p-center)-span;
    return softContact158(at,vec2(tight),tight*.79,feather);
}
float furnitureContact(vec2 p){
    float shade=0.;
    if(p.y>3.){
        shade=.138*softContact158(p-vec2(.78,7.45),vec2(.48,1.52),.127,.094);
        shade=max(shade,.119*softContact158(p-vec2(3.66,7.45),vec2(.164,1.205),.046,.062));
        vec2 table=p-vec2(-1.523,6.427);
        vec2 legs=abs(table)-vec2(.441,.554);
        shade=max(shade,.21*footprint(legs,vec2(.026),.057));
        if(abs(table.x)<.28){
            table.y-=table.y<0.?-.884+dining.x:.884+dining.y;
            shade=max(shade,.23*footprint(abs(table)-vec2(.208,.209),vec2(.014),.033));
        }
        shade=max(shade,.132*softContact158(p-vec2(-3.662,6.366),vec2(.223,1.961),.034,.041));
        shade=max(shade,.143*softContact158(p-vec2(-3.574,4.217+fridgeShiftZ),vec2(.205,.330),.036,.041));
        shade=max(shade,.139*softContact158(p-vec2(6.052,5.808),vec2(.360,.828),.108,.055));
        return shade;
    }
    if(p.y<-.46){
        vec2 post=abs(vec2(abs(p.x)-1.14,abs(p.y+2.48)-.34));
        if(deskStyle==2) shade=.25*footprint(vec2(abs(p.x)-1.135,p.y+2.476),vec2(.028,.303),.024);
        else if(deskStyle==1) shade=.23*footprint(vec2(abs(p.x)-1.135,abs(p.y+2.465)-.305),vec2(.046,.051),.026);
        else shade=.19*softContact158(post,vec2(.037),.015,.040);
        shade=max(shade,.21*footprint(p-vec2(-.503,-2.389),vec2(.124,.244),.062));
        vec2 chair=p-vec2(0.,-1.65+joints.x);
        if(dot(chair,chair)<.21){
            // Fold the five actual spokes and caster contacts into one sector.
            float a=mod(atan(chair.x,chair.y+.00001)-.30+.6283185,1.256637)-.6283185;
            vec2 spoke=vec2(sin(a),cos(a))*length(chair);
            shade=max(shade,.066*softContact158(spoke-vec2(0.,.162),vec2(.027,.151),.015,.046));
            shade=max(shade,.181*softContact158(spoke-vec2(0.,.334),vec2(.031,.025),.014,.025));
        }
    }
    if(p.x< -1.32){
        shade=max(shade,.143*softContact158(p-vec2(-2.2,.53),vec2(.615,1.073),.097,.083));
        vec2 d=p-vec2(-2.073,-2.351);
        shade=max(shade,.16*(1.-smoothstep(.078,.173,length(d))));
    }
    if(p.x< -2.23 && p.y>1.63){
        vec2 post=abs(p-vec2(-2.649,2.31))-vec2(.151,.46);
        shade=max(shade,.15*footprint(post,vec2(.034),.059));
    }
    if(p.x>1.47){
        shade=max(shade,.152*softContact158(p-vec2(2.57,1.67),vec2(.363,1.008),.047,.052));
        vec2 post=abs(p-vec2(2.225,-1.105))-vec2(.323,.296);
        shade=max(shade,.195*footprint(post,vec2(.031),.041));
        vec2 seat=p-(p.y< -1.105?vec2(2.244,-2.222):vec2(2.210,-.045));
        shade=max(shade,.224*(1.-smoothstep(.485,.645,length(seat*vec2(.98,1.025)))));
    }
    if(p.y< -2.22) shade=max(shade,.175*(1.-smoothstep(.093,.179,length(p-vec2(.817,-2.526)))));
    return shade;
}
