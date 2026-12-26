
    if(assembly==86 && kind==5 && finishSlot==31 && n.y>.95 &&
       abs(world.y-.928)<.0014 && world.x>-3.84 && world.x<-3.29 &&
       world.z>7.955 && world.z<8.468){
        const vec2 oldPlant182=vec2(-3.579,8.133);
        const vec2 newPlant182=vec2(-3.579,8.303);
        const vec2 oldDish182=vec2(-3.694,8.2945);
        const vec2 newDish182=vec2(-3.694,8.1245);
        // The static pot baked a large ring even on empty counter. Fade only
        // these measured old receiver patches; retain adjacent cookbook/hob.
        float oldP182=1.-smoothstep(.100,.169,length(world.xz-oldPlant182));
        float oldD182=1.-smoothstep(.054,.091,length(world.xz-oldDish182));
        float repair182=max(oldP182,.86*oldD182);
        float wall182=1.-smoothstep(-3.81,-3.76,world.x);
        cavity=mix(cavity,min(cavity,.029+.022*wall182),repair182);

        // Real new contact radii, not a broad scene shadow. Glass contact follows
        // its actual rest position only, with no dark spot left when it is held.
        float pot182=.122*(1.-smoothstep(.095,.122,length(world.xz-newPlant182)));
        float dish182=.097*(1.-smoothstep(.051,.074,length(world.xz-newDish182)));
        float glass182=0.;
        vec4 site182=bevSites[14];
        if(barMix.w>.5 && abs(bevState.x-15.)>.5 && site182.w>.5 &&
           distance(site182.xz,vec2(-3.510,8.140))<.008){
            glass182=.067*(1.-smoothstep(.022,.041,length(world.xz-site182.xz)));
        }
        cavity=max(cavity,.022+max(max(pot182,dish182),glass182)*contactStrength158);
    }
