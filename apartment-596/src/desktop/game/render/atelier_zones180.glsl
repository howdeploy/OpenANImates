
    // Exact horizontal receiver planes from Workbench. At y=.959 is a
    // separate shelf; the front skirt, fittings, objects and (real) shadow maps are untouched.
    vec2 q180=world.xz;
    bool workbenchTop180=finishSlot==27 && n.y>.94 && abs(localPoint.y-.851)<.0008 &&
       q180.x>-3.425 && q180.x< -1.595 && q180.y>8.9295 && q180.y<9.6545;
    bool workbenchMat180=n.y>.94 && abs(localPoint.y-.86375)<.0012 &&
       (all(equal(ivec3(tint*255.+.5),ivec3(81,125,118))) ||
        all(equal(ivec3(tint*255.+.5),ivec3(148,185,162)))) &&
       q180.x>-2.8565 && q180.x< -2.0235 && q180.y>8.9875 && q180.y<9.4585;

    float removedCup180=workbenchTop180?1.-smoothstep(.085,.190,length(q180-vec2(-3.238,9.139))):0.;
