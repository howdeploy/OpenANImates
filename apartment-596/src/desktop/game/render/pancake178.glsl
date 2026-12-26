    // Thin edge and clustered porous browning: top, underside and bubbles stay in the same mesh/animation.
    if(assembly==102 && uv.x>=43.98 && uv.x<=46.02){
        vec2 q=localPoint.xz-vec2(-3.63,7.30);
        float done=fryState.w>.5?1.:smoothstep(2.5,7.4,fryState.y);
        float radial=length(q);
        vec2 s=q*188.;
        vec2 cell=floor(s);
        float bias=rainHash(floor(q*49.));
        float spot=rainHash(cell);
        float pore=1.-smoothstep(.09,.45,length(fract(s)-vec2(.34+.24*spot,.52)));
        float aa=1.-smoothstep(.17,.72,max(length(dFdx(s)),length(dFdy(s))));
        float toast=clamp(.38*spot+.62*bias,0.,1.);
        float edge=smoothstep(.065,.092,radial);
        color=mix(color,color*vec3(.97,.71,.48),done*(.20+.47*edge+.27*toast));
        color*=1.-.21*aa*pore*(.32+.68*done)*smoothstep(.22,.89,spot);
    }

    if(assembly==102 && abs(uv.x-84.)<.30 && (kind==2 || kind==3 || kind==0)){
        // Unglazed clay: very shallow throwing marks and a slightly darker rim.
        float y=localPoint.y;
        float a=1.-smoothstep(.0018,.0052,fwidth(y));
        float throwing=(.67*sin(y*1460.+.35*sin(localPoint.z*19.))+.33*sin(y*747.))*a;
        float edge=smoothstep(1.034,1.055,y);
        color*=1.+throwing*.012-edge*.066;
    }
    if(assembly==86 && uv.x<=-180.99 && uv.x>=-183.01){
        // Warm pressed-paper surface, quietly accented at the wrapper seams.
        vec2 d=localPoint.yz-vec2(2.109,6.17+.256*floor(-uv.x-180.5));
        float r=length(d);
        float ring=smoothstep(.084,.101,r);
        float grade=1.-smoothstep(.09,.7,length(fwidth(d*191.)));
        color*=1.-.06*ring+.028*grade*(rainHash(floor(d*191.))-.5);
    }

