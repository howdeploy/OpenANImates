// Cloth coordinates stay in the rest pose when the rail or shoe tray moves.
if (assembly==0 && kind==3 && localPoint.x>2.21 && localPoint.x<2.81 &&
    localPoint.z>.69 && localPoint.z<2.67 && localPoint.y<2.119) {
    vec3 w=localPoint;
    float row=w.z+.33*(w.x-2.489);
    if(w.y>1.362){
        // Cotton, loopback and washed indigo. Apply a low contrast twill over the Atelier tint.
        float yarn153=line((w.y+.48*w.z)*134.,.24);
        color*=1.+.045*(yarn153-.48);
        float face=1.-smoothstep(2.325,2.358,w.x);
        float badgeFace=1.-smoothstep(2.345,2.376,w.x);
        if(row>.911 && row<1.103 && badgeFace>0.){
            // Rust hoodie: small stitched sunrise and two ridges.
            vec2 q=(w.zy-vec2(1.051,1.893))/.021;
            float r=length(q);
            float disc=1.-smoothstep(.91,1.,r);
            vec3 thread=mix(vec3(.97,.78,.48),vec3(.95,.89,.72),smoothstep(-.2,.74,q.y));
            thread=mix(thread,vec3(.83,.31,.18),1.-smoothstep(.21,.29,length(q-vec2(.26,.33))));
            thread=mix(thread,vec3(.21,.39,.40),1.-smoothstep(.32,.41,q.y+abs(q.x+.32)));
            thread=mix(thread,vec3(.13,.21,.29),1.-smoothstep(.08,.17,q.y+abs(q.x-.3)*.83));
            thread=mix(thread,vec3(.99,.84,.55),smoothstep(.73,.88,r));
            color=mix(color,thread,disc*badgeFace*.94);
        }
        float checkFace=1.-smoothstep(2.355,2.394,w.x);
        if(row>1.275 && row<1.447 && checkFace>0.){
            // Narrow woven check on the longer ivory sleeve.
            vec2 plaid=vec2(w.z-.26*w.y,w.y+.10*w.z)*17.;
            float warp=max(line(plaid.x,.049),line(plaid.y,.049));
            color*=1.-checkFace*(.29*warp+.085*line(plaid.y+.19,.03));
        }
        // Edge roll: fine ribbing on the close-fitting cuffs.
        float rib=1.-smoothstep(.032,.061,abs(w.y-(row<.916?1.49:1.47)));
        color*=1.+face*rib*.21*(line(w.z*167.,.17)-.44);
    }else if(w.y<.34 && w.z<1.21){
        // Basket has a coarse woven wall below the bound rim.
        float band=line((w.y+.18*w.z)*89.,.21)+line((w.y-.18*w.z)*89.,.21);
        color*=.90+.116*band;

    }
}
if(assembly==95 && kind==3 && localPoint.x<2.415){
    float sole=localPoint.y-.289-.22*(localPoint.x-2.478);
    float cord=1.-smoothstep(.0008,.0027,abs(sole-.021));
    color*=1.-.33*cord;
}


// Static objects inside the wardrobe use the existing lighting pass.
// Low-contrast textile and edge separation; no extra shadows, lights or texture fetch.
if(assembly==0 && kind==3 && localPoint.x>2.225 && localPoint.x<2.79){
    vec3 a157=localPoint;
    if(a157.z>2.047 && a157.z<2.354 && a157.y>1.230 && a157.y<1.354){
        float twill157=line((a157.z+a157.x*.42)*168.,.20);
        color*=.991+.026*twill157;
    }
    if(a157.z>1.29 && a157.z<1.594 && a157.y>.14 && a157.y<.628 && a157.x<2.64){
        float shoe157=sin((a157.x*.25+a157.z)*374.)*sin(a157.y*328.);
        color*=1.+.027*shoe157;
    }
    if(a157.z>2.223 && a157.z<2.589 && a157.y>.714 && a157.y<.991){
        float fiber157=line((a157.x+a157.y*.21)*106.,.18);
        color*=.985+.024*fiber157;
    }
    if(a157.z>1.76 && a157.z<2.22 && a157.y>.73 && a157.y<1.10){
        float grain157=sin(a157.z*402.)*sin(a157.y*384.);
        color*=1.+.019*grain157;
    }
}