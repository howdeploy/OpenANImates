// Returns (diffuse energy, soft specular) from the five shelf/door receiver families.
vec2 fridgeLight178(vec3 at,vec3 local,vec3 n,vec3 view,int part,int role) {
    bool door=(part==98 || part==99) && local.x<-3.196 && local.z>3.47 && local.z<4.23;
    bool rack=role==4;
    bool frozen=role==2 || part==98 || (role!=4 && local.y<.797);
    bool liner=(part==86 || part==103) && local.x>-3.895 && local.x<-3.19 &&
               local.z>3.485 && local.z<4.265 && local.y>.09 && (local.y<2.001 || (local.y<2.035 && n.y<-.65 && local.x<-3.265));
    if(!(door || rack || liner || role==1 || role==2 || role==3))return vec2(0.);
    float angle=fridgeDoors[frozen?0:1];
    float on=smoothstep(.023,.22,angle);
    if(on<.001)return vec2(0.);
    vec3 source=vec3(-3.535,frozen?.741:1.963,3.870);
    vec3 d=source-at;float r2=dot(d,d);
    vec3 ray=d*inversesqrt(max(.001,r2));
    float face=max(0.,dot(n,ray));
    float gloss=pow(max(0.,dot(reflect(-ray,n),view)),13.);
    float shelves=frozen?0.:max(exp(-abs(at.y-1.696)*48.),max(exp(-abs(at.y-1.414)*48.),exp(-abs(at.y-1.085)*48.)));
    float diffuse;
    if(door || rack){
        // Visible liner/racks and stocked drinks receive soft spill when facing the opening.
        // Parked / carried objects never have the door receiver role.
        float facing=.41+.59*face;
#ifdef FRIDGE189_DOOR_WASH
        // A pale liner behaves like a large secondary emitter. Follow the
        // moving inner face and preserve depth and colour on the lip/racks.
        float openCone=smoothstep(.07,.51,angle);
        float apron=door?local.z-3.475:length(at.xz-vec2(-3.155,3.475));
        float cross=1.-.32*smoothstep(.12,.79,apron);
        float fromLamp=abs(at.y-source.y);
        float bounce=(1.-.38*smoothstep(.12,1.22,fromLamp))*cross;
        // Broad reflection is distinct from the narrow direct LED highlight.
        float soft=(door?.310:.225)*bounce;
        float direct=(door?.54:.265)*facing/(.70+.88*r2);
        float atten=1.-.27*smoothstep(.16,.92,max(skyLevel(),0.));
        diffuse=(door?.105:.169)+facing*.099/(.64+r2)
                    +(soft+direct)*openCone*atten;
#else
        diffuse=(door?.105:.169)+facing*.099/(.64+r2);
#endif
    }else{
        float outside=role==2?smoothstep(-3.225,-2.82,at.x):0.;
        float low=(1.-smoothstep(.87,1.58,at.y));
        // Lower shelves get reflected light from both pale liner walls; extended
        // drawers lose the direct term gradually rather than crossing a world cutoff.
        float fill=frozen?mix(.39,.245,outside):.315+.075*low;
        diffuse=fill*(1.-.13*shelves)+(.22+.78*face)*(.055/(.125+r2))*(1.-.71*outside);
    }
    return vec2(diffuse,gloss*.055/(.55+r2))*on;
}

