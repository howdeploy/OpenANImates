
    if(workbenchTop180 || workbenchMat180){
        // Replace a broad baked double-darkening with contacts derived from
        // current bottoms. The masks stop at the actual faces, not cast shadows.
        float contact180=0.;
        if(workbenchTop180){
            vec2 m=abs(q180-vec2(-2.44,9.223))-vec2(.413,.234);
            float md=length(max(m,vec2(0.)))+min(max(m.x,m.y),0.);
            contact180=max(contact180,.112*(1.-smoothstep(.001,.017,md)));
            contact180=max(contact180,.153*(1.-smoothstep(.089,.111,length(q180-vec2(-1.776,9.259)))));
            vec2 pa=abs(q180-vec2(-1.949,9.023))-vec2(.053,.068);
            vec2 pb=abs(q180-vec2(-1.827,9.033))-vec2(.053,.068);
            contact180=max(contact180,.080*(1.-smoothstep(.001,.017,min(length(max(pa,vec2(0.))),length(max(pb,vec2(0.)))))));
            vec2 shelfFoot=abs(q180-vec2(-2.510,9.539))-vec2(.811,.073);
            contact180=max(contact180,.087*(1.-smoothstep(.001,.022,length(max(shelfFoot,vec2(0.))))));
            float edge180=min(min(q180.x+3.425,-1.595-q180.x),min(q180.y-8.9295,9.6545-q180.y));
            float taper180=smoothstep(0.,.014,edge180);
            cavity=mix(cavity,min(cavity,.024+.032*(1.-visibility.y)*(1.-removedCup180))+contact180,taper180);
        }else{
            vec2 r=abs(q180-vec2(-2.625,9.063))-vec2(.164,.012);
            contact180=max(contact180,.115*(1.-smoothstep(.001,.010,length(max(r,vec2(0.))))));
            vec2 a=abs(q180-vec2(-2.310,9.185))-vec2(.101,.089);
            contact180=max(contact180,.098*(1.-smoothstep(.001,.017,length(max(a,vec2(0.))))));
            cavity=min(cavity,.034)+contact180;
        }
    }
