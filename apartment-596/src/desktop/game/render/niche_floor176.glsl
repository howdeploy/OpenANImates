    // Kitchen176: residual baked fringe ahead of the open niche. Insert AFTER
    // contact158's cavity mix, immediately before float bounceLight.
    // HallFloor only (including the alternate finish). The original toe
    // begins near x=-3.316 and is deliberately outside the correction.
    // Floor contact, direct light/real shadows and other receivers are untouched.
    if(assembly==89 && floorSurface && n.y>.97 && abs(world.y)<.007 &&
       world.x>-3.300 && world.x< -2.950 && world.z>4.250 && world.z<4.650){
        float fringe176=smoothstep(-3.300,-3.225,world.x)*
            (1.-smoothstep(-3.055,-2.950,world.x))*
            smoothstep(4.250,4.355,world.z)*(1.-smoothstep(4.500,4.650,world.z));
        float gap176=max(0.,world.x+3.316);
        float toe176=1.-smoothstep(.029,.151,gap176);
        float allowed176=.028+.107*toe176;
        cavity=mix(cavity,min(cavity,allowed176),.92*fringe176);
    }
