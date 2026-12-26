    // The worktop's vertex bake includes a 60–100 mm broad band around
    // the induction hob. Retain only a small, physical edge contact here;
    // shadow atlases and light emitted by the hood still run normally.
    // Bounds from Kitchen hob metal: x[-3.8315,-3.3005], z[7.145,7.749].
    if(assembly==86 && finishSlot==31 && kind==5 && n.y>.94 &&
       abs(world.y-.928)<.0025 && world.x>-3.913 && world.x<-3.226 &&
       world.z>7.032 && world.z<7.862){
        vec2 side176=abs(world.xz-vec2(-3.5660,7.4470))-vec2(.2655,.3020)+.003;
        float d176=length(max(side176,vec2(0.)))+min(max(side176.x,side176.y),0.)-.003;
        float spread176=(1.-smoothstep(.073,.112,max(d176,0.)))*
            smoothstep(-3.913,-3.880,world.x);
        float edge176=(1.-smoothstep(.003,.021,max(d176,0.)))*contactStrength158;
        float flat176=.023+.023*(1.-visibility.y);
        cavity=mix(cavity,min(cavity,flat176+.112*edge176),spread176);
    }

    // Sink rim contact rests on the actual flush counter. Remove only the old
    // wide baked skirt on its horizontal receiver, not the basin or tile.
    if(assembly==86 && kind==5 && n.y>.93 && abs(localPoint.y-.928)<.003 &&
        localPoint.x> -3.92 && localPoint.x< -3.24 &&
        localPoint.z>5.18 && localPoint.z<6.05){
        vec2 q176=abs(localPoint.xz-vec2(-3.580,5.614))-vec2(.222,.315)+.048;
        float sinkEdge176=length(max(q176,vec2(0.)))+min(max(q176.x,q176.y),0.)-.048;
        float region176=1.-smoothstep(.045,.096,abs(sinkEdge176));
        float contact176=1.-smoothstep(.0015,.020,max(0.,sinkEdge176));
        float capped176=.034+.093*contact176;
        cavity=mix(cavity,min(cavity,capped176),region176);
    }

    // 176: local receiver repairs following removal of the front duplicate board and
    // decorative shelf stock. Preserve the retained rear board, pantry boundaries,
    // active tea packets, lower bowl stack and the real ceiling / window transport.
    if(assembly==86 && kind==5 && n.y>.96 && abs(world.y-.928)<.002){
        float clear176=smoothstep(-3.838,-3.805,world.x)*(1.-smoothstep(-3.747,-3.713,world.x))
            *smoothstep(6.184,6.231,world.z)*(1.-smoothstep(6.372,6.427,world.z));
        float edge176=.031+.036*(1.-smoothstep(-3.836,-3.805,world.x));
        cavity=mix(cavity,min(cavity,edge176),clear176);
    }
    if(assembly==86 && kind==57 && n.x>.95 && abs(world.x+3.9175)<.002){
        // Retain where tile meets the worktop and the old rear board to the left.
        float tail176=smoothstep(6.264,6.323,world.z)*(1.-smoothstep(6.398,6.480,world.z))
            *smoothstep(.989,1.055,world.y)*(1.-smoothstep(1.251,1.352,world.y));
        float base176=.030+.036*(1.-smoothstep(1.006,1.105,world.y));
        cavity=mix(cavity,min(cavity,base176),tail176);
    }
    if(assembly==86 && kind==1 && n.y>.95){
        bool lower176=abs(world.y-1.6245)<.0010;
        bool upper176=abs(world.y-2.0095)<.0008;
        if(lower176 || upper176){
            float interior176=smoothstep(-3.908,-3.859,world.x);
            interior176*=upper176 ? (1.-smoothstep(-3.659,-3.624,world.x))
                                   : (1.-smoothstep(-3.583,-3.551,world.x));
            interior176*=smoothstep(5.952,6.000,world.z)*(1.-smoothstep(6.576,6.677,world.z));
            float shelf176=.053+.037*(1.-smoothstep(-3.906,-3.846,world.x));
            cavity=mix(cavity,min(cavity,shelf176),interior176);
        }else if(abs(world.y-1.991)<.0007 && world.z>5.046 && world.z<5.198){
            // The two relocated saucers sit on the microwave cabinet shelf.
            float saucer176=min(length(world.xz-vec2(-3.810,5.122)),
                                length(world.xz-vec2(-3.655,5.122)));
            cavity=max(cavity,.083*(1.-smoothstep(.038,.065,saucer176)));
        }
    }

