
// Two independent apertures. Reuse the live hinge and the same receiver pass
// as the wardrobe, rather than a decal, bloom, or a second shadow pass.
float fridgeCross186(vec2 u,vec2 v){return u.x*v.y-u.y*v.x;}
float fridgeSpill186(vec3 p,float open,bool low){
    const float front=-3.205;
    const float hingeZ=3.825+fridgeShiftZ;
    float on=smoothstep(.047,.38,open);
    if(on<=0.) return 0.;
    vec3 source=vec3(low?-3.505:-3.54,low?.635:1.715,hingeZ+.373);
    vec3 delta=p-source;
    float t=(front-source.x)/max(delta.x,.01);
    vec3 through=mix(source,p,t);
    float fromNear=p.x-front;
    float edge=.042+.11*fromNear;
    float lo=low?.105:.809, hi=low?.778:1.975;
    float zgate=smoothstep(hingeZ+.025-edge,hingeZ+.025+edge,through.z)
               *(1.-smoothstep(hingeZ+.711-edge,hingeZ+.711+edge,through.z));
    float ygate=smoothstep(lo-edge,lo+edge,through.y)*(1.-smoothstep(hi-edge,hi+edge,through.y));
    float a=1.78*open;
    vec2 panel=vec2(sin(a),cos(a)), ray=delta.xz;
    vec2 off=vec2(-3.155,hingeZ)-source.xz;
    float det=fridgeCross186(ray,panel);
    float visible=1.;
    if(abs(det)>.003){
        float u=fridgeCross186(off,ray)/det;
        float at=fridgeCross186(off,panel)/det;
        float y=mix(source.y,p.y,at);
        float shadow=smoothstep(.008,.078,at)*(1.-smoothstep(.90,1.,at))*
                     smoothstep(-.018,.052,u)*(1.-smoothstep(.656,.754,u))*
                     smoothstep(lo-.075,lo+.034,y)*(1.-smoothstep(hi-.030,hi+.065,y));
        visible=1.-.90*shadow;
    }
    float fade=(1.-smoothstep(.60,1.57,fromNear))*smoothstep(.0,.061,fromNear)*(1.-smoothstep(.51,.78,abs(p.z-source.z)));
    float spread=1./(1.+1.90*fromNear*fromNear+2.2*(p.z-source.z)*(p.z-source.z));
    return on*zgate*ygate*visible*fade*spread*(low?.44:.62);
}
