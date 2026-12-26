
    // Tower side skin only: do not touch the grey vent geometry or its dark inner insert.
    bool towerSide182=finishSlot==11 && kind==2 && abs(n.x)>.965 &&
        abs(localPoint.x-(n.x>0.?-.374:-.632))<.00045 &&
        all(equal(ivec3(tint*255.+.5),ivec3(227,223,209)));
    if(towerSide182){
        vec2 p182=localPoint.yz;
        float region182=smoothstep(.052,.083,p182.x)*(1.-smoothstep(.180,.220,p182.x))*
            smoothstep(-2.584,-2.552,p182.y)*(1.-smoothstep(-2.234,-2.189,p182.y));
        // Outside the affected band, retain existing soft room-side shade.
        float clean182=.027+.016*(1.-visibility.y);
        cavity=mix(cavity,min(cavity,clean182),region182);
    }
