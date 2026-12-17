in vec3 world, tint, N;
in vec2 uv, visibility;
in vec3 localPoint;
flat in int kind;
flat in int assembly;
flat in float opacity;
uniform sampler2D atlas, finishes, editions, kitchenAtlas, displayA, displayB;
uniform sampler2D television;
uniform sampler2D phoneScreen;
uniform mat4 phoneModel;
uniform vec4 phoneState; // carried, hand side, rotation progress, terminal frame
uniform bool tvBgra;
vec3 appColor(sampler2D surface, vec2 st) {
    vec2 size=vec2(textureSize(surface,0));
    vec2 frame=vec2(1280.,676.);
    vec2 fit=size*min(frame.x/size.x,frame.y/size.y);
    vec2 mapped=(st*vec2(1280.,720.)-.5*(frame-fit))/fit;
    if(any(lessThan(mapped,vec2(0.))) || any(greaterThanEqual(mapped,vec2(1.))))
        return vec3(.035,.048,.067);
    vec2 edge=.5/size;
    return texture(surface,clamp(mapped,edge,1.-edge)).bgr;
}
vec3 tvColor(vec2 at) {
    vec3 pixel=texture(television,at).rgb;
    return tvBgra?pixel.bgr:pixel;
}
uniform bool tvOn;
uniform sampler2D occluders;
uniform sampler2D actorDepth;
uniform mat4 actorView;
uniform bool actorPresent;
uniform mat4 sunView, pendantView, taskView, hallView;
uniform vec4 shadowMask;
uniform bool southStage;
uniform vec2 windowSlope;
uniform int shadowPass;
uniform vec4 cardViewport;
uniform float cardRadius;
uniform vec2 activeScreen,osScreen;
uniform vec3 eye;
uniform mat4 body,cup,ashtray,lighter,packBox,remoteModel;
uniform mat4 deskLamp;
uniform vec4 lounge,liquid,smoking,props,serving;
uniform float roomSash;
uniform vec4 computer,roomStrip,landing[9],buttons;
uniform vec4 papers[4],floors[4],editBounds;
uniform int bedStyle;
uniform vec2 carried;
uniform int chessTargets[8],chessCheck;
uniform vec4 chessMarks;
uniform float roomTime;
uniform vec4 lights, contact, seated, joints;
uniform vec4 home;
uniform vec4 dining;
uniform vec4 water;
uniform mat4 bathToys[2];
uniform vec2 soleLengths;
uniform vec4 footA, footB, resident;
uniform vec2 overhead;
out vec4 result;

vec3 tile(vec2 cell,vec2 coord){
    // Reflected repeats avoid cross-cell seams on long grain and upholstery.
    vec2 st=1.-abs(mod(coord,2.)-1.);
    return textureGrad(atlas,.5*cell+.016+.468*st,.468*dFdx(coord),.468*dFdy(coord)).rgb;
}
vec3 finishTile(vec2 cell,vec2 coord){
    vec2 st=1.-abs(mod(coord,2.)-1.);
    return textureGrad(finishes,.5*cell+.016+.468*st,.468*dFdx(coord),.468*dFdy(coord)).rgb;
}
vec3 kitchenTile(vec2 cell,vec2 coord){
    vec2 st=1.-abs(mod(coord,2.)-1.);
    return textureGrad(kitchenAtlas,.5*cell+.012+.476*st,.476*dFdx(coord),.476*dFdy(coord)).rgb;
}
float valueOf(vec3 c){return dot(c,vec3(.27,.64,.09));}
float linen(vec2 coord){
    return clamp(valueOf(finishTile(vec2(0),coord))/.805,.65,1.31);
}
float shadowTile(mat4 matrix,vec3 tileRect,vec3 point,float bias){
    vec4 projected=matrix*vec4(point,1.);
    if(projected.w<=.001) return 0.;
    vec3 ndc=projected.xyz/projected.w;
    float edge=max(abs(ndc.x),abs(ndc.y));
    if(edge>=.99 || abs(ndc.z)>=1.) return 0.;
    vec2 p=tileRect.xy+(.5+.5*ndc.xy)*tileRect.z;
    ivec2 centre=ivec2(p);
    vec2 d=fract(p)-.5;
    vec2 lo=.5*(.5-d)*(.5-d);
    vec2 hi=.5*(.5+d)*(.5+d);
    vec3 wx=vec3(lo.x,.75-d.x*d.x,hi.x);
    vec3 wy=vec3(lo.y,.75-d.y*d.y,hi.y);
    float z=.5+.5*ndc.z-bias;
    float blocked=0.;
    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){
            float depth=texelFetch(occluders,centre+ivec2(x-1,y-1),0).r;
            blocked+=wx[x]*wy[y]*step(depth,z);
        }
    }
    return blocked*(1.-smoothstep(.913,.99,edge));
}
// The rig fits an orthographic shadow map around the occupied volume.
// Receivers beyond its far plane are legal, the clear depth is not a caster.
float actorShadow(vec3 at,vec3 normal){
    vec3 q=(actorView*vec4(at,1.)).xyz*.5+.5;
    if(q.z<=0. || any(lessThan(q.xy,vec2(0.))) || any(greaterThan(q.xy,vec2(1.)))) return 0.;
    mat3 rows=transpose(mat3(actorView));
    float span=2./max(length(rows[2]),.001);
    float facing=dot(normal,-rows[2])*.5*span;
    if(facing<=.015 || (q.z-1.)*span>3.1) return 0.;
    vec2 spread=vec2(length(rows[0]),length(rows[1]))*(.0017+.0043*smoothstep(.15,1.8,q.z));
    float shadow=0.;
    for(int y=-1;y<=1;++y){
        for(int x=-1;x<=1;++x){
            float d=textureLod(actorDepth,q.xy+vec2(x,y)*spread,0.).r;
            float gap=(q.z-d)*span;
            if(d<.99999) shadow+=smoothstep(.001,.012,gap)*(1.-smoothstep(.38,3.1,gap));
        }
    }
    return shadow*(1./9.)*smoothstep(.015,.315,facing);
}
// Distance to the fixed inner stile and both edges of the sliding pane.
float sashFrame(float across){
    float z=across-roomSash;
    return min(abs(across),min(abs(z),abs(z+.968*sign(roomSash))));
}
float sashOpening(float across){
    return smoothstep(.016,.058,-across*sign(roomSash)-(.968-abs(roomSash)));
}
// Reflect the rectangular light source in the glazing, clear coat and steel.
float windowImage(vec3 origin,vec3 ray,float gap,float blur){
    if(ray.x>-.015 || gap<.001) return 0.;
    vec3 hit=origin+ray*((-2.85-origin.x)/ray.x);
    vec2 offset=abs(hit.zy-vec2(-1.6,1.64));
    vec2 edge=offset-vec2(gap,.84);
    float pane=1.-smoothstep(-blur,blur,max(edge.x,edge.y));
    float frame=sashFrame(hit.z+1.6);
    pane*=.38+.62*smoothstep(.017,.048+blur*.45,frame);
    pane*=mix(.54+.46*smoothstep(.01,.033+blur*.45,abs(hit.y-2.164)),1.,sashOpening(hit.z+1.6));
    return pane*smoothstep(.0,.13,origin.x+2.85);
}
float line(float t,float width){
    float aa=max(fwidth(t),.0001);
    float detail=1.-smoothstep(width-aa,width+aa,abs(fract(t+.5)-.5));
    return mix(detail,min(1.,2.*width),smoothstep(.21,.76,aa));
}
// A woven seascape, sized in metres so the disc stays round on the long rug.
vec3 loungeRug(vec2 p,vec3 ground){
    float aa=max(.001,max(fwidth(p.x),fwidth(p.y)));
    float sun=length(p-vec2(.55,.335));
    float farBank=length(p-vec2(-1.32,-1.92))-2.28;
    float nearBank=length(p-vec2(1.05,-2.14))-2.16;
    vec3 dye=mix(ground,vec3(.864,.554,.408),1.-smoothstep(.323-aa,.323+aa,sun));
    vec3 flax=vec3(.938,.836,.651);
    dye=mix(dye,flax,1.-smoothstep(.008,.009+aa,abs(sun-.37)));
    dye=mix(dye,vec3(.266,.463,.497),1.-smoothstep(-aa,aa,farBank));
    dye=mix(dye,flax,.74*line(farBank*14.,.068)*(1.-smoothstep(.11,.29,abs(farBank+.16))));
    dye=mix(dye,vec3(.188,.365,.404),1.-smoothstep(-aa,aa,nearBank));
    dye=mix(dye,flax,.77*line(nearBank*10.,.082)*(1.-smoothstep(.085,.136,abs(nearBank+.106))));
    float hem=min(1.764-abs(p.x),1.161-abs(p.y));
    return mix(ground,dye,smoothstep(.096,.096+aa,hem));
}
vec3 floorFinish(vec4 sampleColor,vec2 p){
    vec3 base=sampleColor.rgb;
    if(sampleColor.w<1.5){
        // Half-bond planks. Keep derivatives continuous at each end joint.
        vec2 st=p/vec2(1.34,.173);
        float board=floor(st.y);
        st.x+=mod(board,2.)*.5;
        vec2 id=floor(st);
        float boardTone=fract(dot(id,vec2(.618,.377)));
        float grain=valueOf(tile(vec2(0),p*vec2(.81,2.1)+boardTone*.3));
        float seam=max(line(st.x,.0013),line(st.y,.008));
        return base*(.96+.082*boardTone)*clamp(.65+.54*grain,.8,1.19)*(1.-.21*seam);
    }
    float grain=valueOf(finishTile(vec2(1,0),p*.86));
    if(sampleColor.w<2.5){
        vec2 st=p/.56;
        float seam=max(line(st.x,.003),line(st.y,.003));
        float glaze=.981+.038*fract(dot(floor(st),vec2(.273,.618)));
        return mix(base*glaze*(.81+.22*grain),mix(base,vec3(.69,.69,.66),.51),seam);
    }
    float mineral=valueOf(kitchenTile(vec2(0),p*1.16));
    return base*clamp(.49+.38*grain+.19*mineral,.79,1.14);
}
// A two-panel landscape at rest. The dock uses the bottom 44 logical rows.
vec3 osWallpaper(vec2 st,float panel){
    float x=st.x+panel;
    float y=st.y;
    vec2 p=vec2((st.x-.754)*1.7778,st.y-.348);
    float sun=length(p);
    vec3 sky=mix(vec3(.151,.236,.412),vec3(.562,.786,.813),smoothstep(.0,.63,y));
    sky=mix(sky,vec3(.986,.772,.649),.84*smoothstep(.01,.65,y)*smoothstep(.04,.77,st.x));
    float aa=max(.0006,fwidth(y));
    vec3 color=mix(sky,vec3(1.,.924,.799),1.-smoothstep(.125-aa,.125+aa,sun));
    color+=vec3(.081,.046,.023)*(1.-smoothstep(.13,.41,sun));
    float ridge=.596+.047*sin(x*14.)+.062*cos(10.*x)+.015*cos(31.*x)+.011*sin(49.*x);
    color=mix(color,vec3(.357,.47,.618),smoothstep(ridge-aa,ridge+aa,y));
    ridge=.641+.079*cos(10.*x-1.6)+.012*sin(x*38.)+.008*cos(x*54.);
    color=mix(color,vec3(.214,.334,.488),smoothstep(ridge-aa,ridge+aa,y));
    float water=smoothstep(.694-aa,.694+aa,y);
    vec3 lake=mix(vec3(.385,.576,.658),vec3(.169,.362,.456),smoothstep(.69,.90,y));
    float reflection=1.-smoothstep(.01,.108+.028*sin(285.*y),abs(st.x-.754+.021*sin(152.*y)));
    lake+=reflection*vec3(.463,.276,.164)*(.6+.4*sin(538.*y));
    color=mix(color,lake,water);
    ridge=.887+.089*sin(6.6*x-2.69)+.034*sin(16.*x)+.008*cos(82.*x);
    color=mix(color,vec3(.075,.163,.237),smoothstep(ridge-aa,ridge+aa,y));
    return mix(color,vec3(.063,.108,.191),.73*(1.-smoothstep(.04,.64,st.x)));
}
float ellipse(vec2 p,vec2 r){
    vec2 d=p/r;
    return 1.-smoothstep(.25,1.,dot(d,d));
}
float footprint(vec2 delta,vec2 halfSize,float blur){
    vec2 d=abs(delta)-halfSize;
    float sdf=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.);
    return 1.-smoothstep(-blur,blur,sdf);
}
float soleShadow(vec2 floorPoint,vec4 foot,float span){
    if(foot.w<.001) return 0.;
    float c=cos(foot.z),s=sin(foot.z);
    vec2 d=mat2(c,s,-s,c)*(floorPoint-foot.xy);
    // Taper the arch between the heel and toe. Both soles share a single
    // visibility term, even when their penumbrae overlap.
    float extent=span>0.?span:.223;
    float width=extent*(.169+.043*smoothstep(-.046,.028,d.y));
    return foot.w*footprint(d,vec2(width,.47*extent),.032+.046*(1.-foot.w));
}
float furnitureContact(vec2 p){
    float shade=0.;
    if(p.y>3.){
        shade=.19*footprint(p-vec2(.78,7.45),vec2(.51,1.58),.21);
        shade=max(shade,.17*footprint(p-vec2(3.66,7.45),vec2(.182,1.238),.14));
        vec2 table=p-vec2(-1.568,6.252);
        vec2 legs=abs(table)-vec2(.441,.554);
        shade=max(shade,.21*footprint(legs,vec2(.026),.057));
        if(abs(table.x)<.28){
            table.y-=table.y<0.?-.884+dining.x:.884+dining.y;
            shade=max(shade,.23*footprint(abs(table)-vec2(.208,.209),vec2(.014),.033));
        }
        shade=max(shade,.16*footprint(p-vec2(-3.637,6.531),vec2(.263,1.808),.124));
        shade=max(shade,.17*footprint(p-vec2(-3.48,4.217),vec2(.343,.374),.091));
        shade=max(shade,.18*footprint(p-vec2(6.052,5.808),vec2(.374,.865),.136));
        return shade;
    }
    if(p.y<-.46){
        vec2 post=abs(vec2(abs(p.x)-1.14,abs(p.y+2.48)-.34));
        shade=.21*footprint(post,vec2(.042),.061);
        shade=max(shade,.21*footprint(p-vec2(-.503,-2.389),vec2(.124,.244),.062));
        vec2 chair=p-vec2(0.,-1.65+joints.x);
        if(dot(chair,chair)<.21){
            // Fold the five actual spokes and caster contacts into one sector.
            float a=mod(atan(chair.x,chair.y+.00001)-.30+.6283185,1.256637)-.6283185;
            vec2 spoke=vec2(sin(a),cos(a))*length(chair);
            shade=max(shade,.10*footprint(spoke-vec2(0.,.162),vec2(.031,.158),.072));
            shade=max(shade,.165*footprint(spoke-vec2(0.,.334),vec2(.037,.029),.043));
        }
    }
    if(p.x< -1.32){
        shade=max(shade,.18*footprint(p-vec2(-2.2,.53),vec2(.641,1.105),.173));
        vec2 d=p-vec2(-2.073,-2.351);
        shade=max(shade,.16*(1.-smoothstep(.078,.173,length(d))));
    }
    if(p.x< -2.23 && p.y>1.63){
        vec2 post=abs(p-vec2(-2.649,2.31))-vec2(.151,.46);
        shade=max(shade,.15*footprint(post,vec2(.034),.059));
    }
    if(p.x>1.47){
        shade=max(shade,.20*footprint(p-vec2(2.54,1.67),vec2(.411,1.035),.116));
        vec2 post=abs(p-vec2(2.225,-1.105))-vec2(.323,.296);
        shade=max(shade,.195*footprint(post,vec2(.031),.041));
        vec2 seat=p-(p.y< -1.105?vec2(2.244,-2.222):vec2(2.210,-.045));
        shade=max(shade,.224*(1.-smoothstep(.485,.645,length(seat*vec2(.98,1.025)))));
    }
    if(p.y< -2.22) shade=max(shade,.175*(1.-smoothstep(.093,.179,length(p-vec2(.817,-2.526)))));
    return shade;
}
float glint(vec3 normal,vec3 viewDir,vec3 lightDir){
    vec3 halfVector=viewDir+lightDir;
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));
    return (.24*smoothstep(.952,.965,shine)+.26*smoothstep(.99,.996,shine))*smoothstep(-.03,.12,dot(normal,lightDir));
}
float fixtureGlint(vec3 n,vec3 view,vec3 d){
    float r2=dot(d,d);
    return glint(n,view,d*inversesqrt(max(r2,.0001)))/(1.+.22*r2);
}
// Jittered cells at two physical scales. Fade the thin film before it
// becomes a subpixel grid. The bright crescent sits on the lit side.
vec2 soapFilm(vec2 p){
    vec2 cell=floor(p);
    vec3 hash=fract(cell.xyx*vec3(.1031,.11369,.13787));
    hash+=dot(hash,hash.yzx+19.19);
    vec3 rand=fract((hash.xxy+hash.yzz)*hash.zyx);
    vec2 q=fract(p)-.5-(rand.xy-.5)*.29;
    float r=.135+.203*rand.z;
    float aa=max(.012,.62*length(fwidth(p)));
    float ring=1.-smoothstep(.022,.048+aa,abs(length(q)-r));
    float glintSide=smoothstep(.22,.74,dot(q,vec2(-.81,.59))/r);
    return vec2(ring,ring*glintSide)*(1.-smoothstep(.18,.59,aa));
}

// Drawn after the resident and the translucent hands. This pass only
// uses uniforms, since the renderer has already released its atlases.
vec4 bathSurface(vec3 n,vec3 view){
    vec2 p=world.xz-vec2(6.052,5.808);
    vec2 st=abs((localPoint.xz-vec2(6.052,5.808))/vec2(.340,.854));
    float radius=dot(pow(st,vec2(3.125)),vec2(1.));
    float depth=water.x*(1.-smoothstep(.25,1.,radius));
    float wall=smoothstep(.884,.969,radius);
    vec2 folds=vec2(dot(p,vec2(22.,31.))+roomTime*1.14,dot(p,vec2(41.,-16.))-roomTime*.98);
    n=normalize(n+vec3(.034*sin(folds.x),0.,.026*cos(folds.y)));
    float edge=1.-clamp(dot(n,view),0.,1.);
    float fresnel=.036+.89*edge*edge*edge;
    vec3 ray=reflect(-view,n);
    vec3 key=normalize(vec3(5.218,2.69,5.84)-world);
    float shine=dot(ray,key);
    float lamp=zones.w*(.42*smoothstep(.957,.969,shine)+.58*smoothstep(.988,.994,shine));
    // Broad pastel bands of tile and porcelain, interrupted by ripple crests.
    float band=ray.x+.35*ray.z+.21*sin(folds.y*.29);
    float streak=(1.-smoothstep(.021,.043,abs(band+.48)))*smoothstep(-.42,.09,ray.z);
    float crest=smoothstep(.094,.14,length(n.xz))*(.48+.52*smoothstep(.022,.06,n.z));
    vec3 tintWater=mix(vec3(.595,.876,.886),vec3(.164,.642,.709),depth);
    tintWater=mix(tintWater,vec3(.67,.84,.973),fresnel+.13*smoothstep(.11,.18,band));
    float foamEdge=.79*wall+streak*.32+crest*.69;
    if(water.y>.001){
        for(int i=0;i<2;++i){
            vec3 delta=bathToys[i][3].xyz-world;
            float contactWater=1.-smoothstep(.052,.126,abs(delta.y));
            float r=length(delta.xz+n.xz*.024)/(i==0?.076:.054);
            tintWater*=1.-.33*contactWater*(1.-smoothstep(.81,1.32,r));
            foamEdge+=.54*contactWater*(1.-smoothstep(.04,.11,abs(r-1.08)));
        }
    }
    vec3 illum=livingLight(world,n,sunward(windowSlope),lights.x,0.,1.);
    vec3 surface=mix(tintWater,vec3(.927,1.,1.),min(foamEdge,.95))*illum;
    surface+=vec3(1.,.98,.89)*lamp*.52;
    float alpha=clamp(.27+.352*depth+.41*fresnel+.29*foamEdge+.52*lamp,0.,.94);
    alpha*=smoothstep(.0,.081,water.x);
    return vec4(surface*alpha,alpha);
}
void main(){
    if(shadowPass!=0){ result=vec4(0.); return; }
    if(cardRadius>0.){
        vec2 halfSize=cardViewport.zw*.5;
        vec2 q=abs(gl_FragCoord.xy-cardViewport.xy-halfSize)-halfSize+cardRadius;
        if(length(max(q,vec2(0.)))>cardRadius) discard;
    }
    bool editing=editBounds.z>editBounds.x;
    if(editing){
        if(assembly==72 || assembly==73 || assembly==18 || assembly==74 || world.y>2.82
            || any(lessThan(world.xz,editBounds.xy)) || any(greaterThan(world.xz,editBounds.zw))) discard;
        if(world.y>.065 && (world.x<editBounds.x+.126 || world.z>editBounds.w-.126)) discard;
    }
    if(kind==62){
        float edge=min(min(uv.x,1.-uv.x),min(uv.y,1.-uv.y));
        result=vec4(tint+vec3(.04)*(1.-smoothstep(.0,.004,edge)),1.);
        return;
    }
    if(assembly==30 && serving.x<.999){
        float grain=fract(52.982*fract(dot(floor(gl_FragCoord.xy),vec2(.06711,.00584))));
        if(grain>smoothstep(.26,.86,serving.x)) discard;
    }
    float day=clamp(lights.x,0.,1.), lamp=lights.y, ceiling=overhead.x;
    bool hall=world.z>=3.;
    if(hall){ lamp=0.; ceiling=kind==55?circuit(world):roomPower(world); }
    // Both drapes extend 1.159 m from rails 1.15 m off centre and overlap at closure.
    float gap=max(1.15-1.159*mix(.22,1.,lights.w),0.);
    float aperture=hall?0.:gap/.89502;
    float windowLight=lights.x*aperture;
    vec3 n=N*inversesqrt(max(dot(N,N),1.e-10));
    vec3 view=normalize(eye-world);
    if(dot(n,view)<0.) n=-n;
    if(assembly==77){result=bathSurface(n,view);return;}
    vec3 color=tint;
    float alpha=1.;
    vec3 reflected=reflect(-view,n);
    float grazing=1.-clamp(dot(n,view),0.,1.);
    float dusk=1.-abs(2.*day-1.);
    float adaptation=1.-smoothstep(.08,1.04,windowLight+.89*ceiling+.26*lamp+.21*roomStrip.w);
    if(kind==55 && ceiling>.001) {
        result=vec4(mix(color,vec3(1.,.992,.929),.62),1.);
        return;
    }
    if(kind==37){
        float power=world.y>.9?computer.x:mix(computer.x,computer.w,.41);
        result=vec4(mix(vec3(.091,.109,.138),color,power),1.);
        return;
    }
    if(kind==38 && roomStrip.w>.001){
        vec3 opal=roomStrip.rgb*(1.16+.44*(1.-roomStrip.w))+vec3(.15*roomStrip.w);
        result=vec4(mix(vec3(.15,.16,.17),opal,smoothstep(.0,.13,roomStrip.w)),1.);
        return;
    }
    if(kind==39 || kind==40){
        vec3 led=kind==39?roomStrip.rgb:vec3(.61,.86,.97)*roomStrip.w;
        result=vec4(vec3(.125,.143,.181)+led*.83+vec3(.31)*buttons.z,1.);
        return;
    }
    if(kind==41){
        result=vec4(color*(.79+.21*max(dot(n,view),0.)),1.);
        return;
    }
    if(kind==63){
        if(phoneState.w<0.){
            // Decorative chat bubbles and keypad only. No desktop texture.
            vec2 p=vec2(1.-uv.y,uv.x);
            vec3 c=vec3(.055,.078,.115);
            if(p.y<.72){
                float row=floor(p.y*9.);
                bool sent=mod(row,2.)>0.;
                vec2 q=vec2(p.x-(sent?.62:.38),fract(p.y*9.)-.5);
                float edge=length(max(abs(q)-vec2(.21,.17),vec2(0.)));
                c=mix(c,sent?vec3(.12,.56,.75):vec3(.22,.28,.36),1.-smoothstep(.059,.09,edge));
            }else{
                vec2 key=abs(fract(p*vec2(9.,14.))-.5);
                c+=vec3(.21,.26,.31)*(1.-smoothstep(.30,.45,max(key.x,key.y)));
            }
            result=vec4(c,1.);
            return;
        }
        // The wrist turns in opposite directions for the two hands.
        vec2 st=phoneState.y<0.?1.-uv:uv;
        if(phoneState.w>.5){
            result=vec4(st.y>=676./720.?vec3(.067,.093,.132):appColor(phoneScreen,st),1.);
            return;
        }
        vec2 upright=vec2(1.-uv.y,uv.x);
        float gloss=1.-smoothstep(.02,.36,abs(upright.x-.7*upright.y+.21*view.x-.21));
        vec3 lockScreen=osWallpaper(vec2(.51+.316*upright.x,upright.y),0.);
        lockScreen*=phoneState.x>.5?.88:.51;
        lockScreen+=vec3(.064,.087,.11)*(gloss+.49*grazing);
        vec3 desk=st.y>=676./720.?vec3(.067,.093,.132):osWallpaper(st,0.);
        result=vec4(mix(lockScreen,desk,smoothstep(.55,1.,phoneState.z)),1.);
        return;
    }
    if(kind==54){
        if(tvOn) {
            result=vec4(tvColor(clamp(uv,vec2(.0008),vec2(.9992))),1.);
        }else{
            vec3 glass=vec3(.026,.037,.059)+vec3(.025,.032,.048)*(1.-uv.y+grazing);
            if(reflected.z>.03){
                vec2 hit=world.xy+reflected.xy*((9.74-world.z)/reflected.z)-vec2(1.23,1.44);
                float pane=1.-smoothstep(-.072,.072,max(abs(hit.x)-2.18,abs(hit.y)-1.19));
                pane*=.44+.56*smoothstep(.016,.09,abs(abs(hit.x)-.75));
                glass+=vec3(.13,.17,.21)*pane*day*(1.-hallCurtain);
            }
            glass+=vec3(.112,.09,.061)*zones.x*fixtureGlint(n,view,loungeKey-world);
            result=vec4(glass,1.);
        }
        return;
    }
    if(kind==7 || kind==8){
        bool desktop=(kind==7?osScreen.x:osScreen.y)>.5;
        bool pictureOn=(kind==7?activeScreen.x:activeScreen.y)>.5;
        if(desktop && uv.y>=676./720.){
            result=vec4(.067,.093,.132,1.);
            return;
        }
        if(desktop && !pictureOn){
            result=vec4(osWallpaper(uv,kind==7?0.:1.),1.);
            return;
        }
        if(pictureOn){
            vec3 picture=desktop?(kind==7?appColor(displayA,uv):appColor(displayB,uv)):
                (kind==7?texture(displayA,uv).rgb:texture(displayB,uv).rgb);
            result=vec4(picture,1.);
            return;
        }
        float gloss=1.-smoothstep(.11,.46,abs(uv.x-.38*uv.y+.18*view.x-.16));
        float pane=windowImage(world,reflected,gap,.073);
        vec3 glass=vec3(.041,.052,.082)+vec3(.029,.039,.061)*(1.-uv.y);
        glass+=vec3(.034,.046,.069)*gloss+vec3(.17,.21,.25)*pane*(.28+day);
        glass+=roomStrip.rgb*(.056+.084*grazing);
        glass+=vec3(.088,.103,.134)*grazing*grazing+vec3(.024,.043,.066)*computer.x;
        result=vec4(glass*(.62+.38*max(day*aperture,ceiling)),1.);
        return;
    }
    if(kind==21){
        if(world.x> -2.985) discard; // old room-dev assets also contain indoor decals
        alpha=.22*ellipse(uv-vec2(.5),vec2(.5));
        result=vec4(vec3(.026,.016,.045)*alpha,alpha);
        return;
    }
    if(kind==22){
        float rim=1.-max(0.,dot(n,view));
        alpha=opacity*(.36+.44*smoothstep(.39,.92,rim));
        if(alpha<.002) discard;
    }
    if(kind==27){
        float h=liquid.z+dot(liquid.xy,uv);
        if(h<-.0515 || h>.059) discard;
        float rim=smoothstep(.042,.049,length(uv));
        float ring=1.-smoothstep(.00045,.00145,abs(length(uv)-.046));
        color+=vec3(.19,.109,.04)*rim+vec3(.24,.179,.116)*ring;
        color+=vec3(.26,.205,.14)*smoothstep(.28,.92,grazing);
        color+=vec3(.096,.061,.033)*sin(67.*length(uv));
    }else if(kind==50){
        float rim=smoothstep(.047,.053,length(localPoint.xz));
        color*=1.14-.24*rim;
        color+=vec3(.17,.089,.021)*pow(grazing,2.);
    }else if(kind==28 && assembly==30){
        float reflection=pow(max(0.,dot(reflected,normalize(vec3(-1.,.26,.19)))),18.);
        float edgeLight=pow(grazing,2.);
        alpha=.061+.27*edgeLight+reflection*(.11+.28*windowLight);
        result=vec4((color*(.34+.48*day+.24*ceiling)+vec3(.48)*reflection+roomStrip.rgb*.13)*alpha,alpha);
        return;
    }else if(kind==28){
        float stripe=uv.x+.46*uv.y+.1*view.z;
        float highlight=(1.-smoothstep(.012,.036,abs(stripe-.59)))+
            .37*(1.-smoothstep(.034,.12,abs(stripe-.86)));
        alpha=.052+.09*grazing+.164*highlight;
        result=vec4((color*(.28+.58*day+.21*ceiling)+vec3(.19)*highlight)*alpha,alpha);
        return;
    }else if(kind==29){
        // Bias the weave off the vertical. Both components wrap by an even
        // number of mirrored tiles around the single-piece seat cover.
        vec2 weave=mat2(8.,2.,-1.,4.)*uv;
        float twill=line((weave.x+weave.y)*84.,.21)*line(weave.y*104.,.29);
        color*=(.986+.032*twill+.046*grazing)*mix(1.,linen(weave),.26);
    }else if(kind==30){
        if(smoking.y>.001){
            result=vec4(mix(vec3(.48,.135,.04),vec3(1.,.59,.131),smoking.y),1.);
            return;
        }
        color=vec3(.39,.247,.179);
    }else if(kind==31){
        float v=uv.y;
        float wisps=.74+.26*sin(20.*v-roomTime*3.4);
        float curl=.102*v*sin(18.*v-roomTime*2.4);
        float falloff=1.-smoothstep(.03,.46,abs(uv.x-.5+curl));
        alpha=.26*visibility.x*(.72+.65*props.x)*wisps*(1.-smoothstep(.13,1.,v))*falloff;
        alpha*=smoothstep(.045,.15,length(eye-world));
        result=vec4(color*alpha*(.54+.34*day+.21*ceiling),alpha);
        return;
    }else if(kind==32){
        bool audio=hall && assembly==0;
        vec2 cell=audio?(abs(n.z)>.8?localPoint.xy:localPoint.zy)*235.:uv*vec2(114.,29.);
        float footprintPx=max(fwidth(cell.x),fwidth(cell.y));
        cell.x+=.5*mod(floor(cell.y),2.);
        float d=length(fract(cell)-.5);
        float aa=min(.19,.5*(audio?footprintPx:fwidth(d)));
        float hole=1.-smoothstep(.28-aa,.32+aa,d);
        if(audio) hole=mix(hole,.283,smoothstep(.4,.96,footprintPx));
        color*=1.143-.573*hole;
    }else if(kind==33){
        alpha=.72*smoking.w;
        result=vec4(color*alpha,alpha);
        return;
    }else if(kind==34){
        vec2 woven=uv*vec2(73.,29.);
        float grille=max(line(woven.x+woven.y,.079),line(woven.x-woven.y,.079));
        if(grille<.22 && max(fwidth(woven.x),fwidth(woven.y))<1.6) discard;
        color*=.5+.69*grille;
    }else if(kind==35){
        result=vec4(color*(.205+.888*props.z),1.);
        return;
    }
    if(kind==25){
        result=vec4(color*(overhead.y > 0. ? .16 : 1.),1.);
        return;
    }
    bool galley=assembly==86 || assembly==87;
    bool bathFixture=assembly==0 && world.x>4. && world.z>4.59;
    vec4 floorMat=assembly>=88 && assembly<=91?floors[clamp(assembly-88,0,3)]:vec4(0.);
    bool wood=floorMat.w>0.?floorMat.w==1.:kind==1 || kind==46;
    bool blanket=kind==56 || kind==61;
    bool fabric=kind==3 || kind==4 || kind==6 || kind==12 || kind==24 || kind==29 || kind==48 || blanket;
    if(floorMat.w>0.){
        color=floorFinish(floorMat,world.xz);
    }else if(kind==1){
        vec3 grain=tile(vec2(0),uv);
        float streak=clamp(valueOf(grain)/.65,.72,1.26);
        color*=mix(vec3(streak),grain/vec3(.85,.61,.364),.31);
        color=mix(color,tint,.24);
    }else if(kind==46){
        vec3 grain=finishTile(vec2(0,1),uv);
        color=mix(color,grain*vec3(1.05,1.19,1.29),.66);
    }else if((galley || bathFixture) && kind==5){
        // Continuous flecks across the sink cutout and the rolled front edge.
        vec2 top=galley?localPoint.zx:localPoint.xz;
        color*=kitchenTile(vec2(0),(top+vec2(0.,localPoint.y))*1.46);
    }else if(galley && kind==3){
        color*=kitchenTile(vec2(0,1),uv*vec2(1.,assembly==87?4.6:1.55));
    }else if(assembly==82 && kind==3){
        float band=abs(uv.y-.939);
        float trim=1.-smoothstep(.0012,.0023,abs(band-.013));
        float thread=line(uv.x*62.,.29);
        color*=1.-.112*(1.-smoothstep(.011,.013,band));
        color=mix(color,vec3(.977,.838,.636),trim*(.48+.34*thread));
    }else if(galley && kind==49){
        color*=.932+.077*valueOf(kitchenTile(vec2(1,0),uv));
    }else if(bathFixture && kind==49){
        vec2 glaze=vec2(localPoint.x+localPoint.z,localPoint.y+.35*localPoint.z);
        color*=.913+.105*valueOf(kitchenTile(vec2(1,0),glaze*2.7));
    }else if(assembly==92 && bedStyle!=0 && (kind==4 || (kind==3 && tint.r-tint.b>.25))){
        vec3 base=bedStyle==1?vec3(.32,.425,.543):vec3(.67,.793,.755);
        if(kind==4){
            float seam=max(line(uv.x*5.,.012),line(uv.y*6.,.013));
            color=base*(1.-.11*seam);
            color+=vec3(.08)*line((uv.x+uv.y)*176.,.09)*seam;
        }else color=mix(base,vec3(.91,.952,.92),.44);
    }else if(kind==4){
        color=tile(vec2(0,1),uv*vec2(2.4,2.86));
        vec2 seam=abs(fract(uv*vec2(5.,6.)+.5)-.5);
        float valley=min(seam.x,seam.y);
        color*=.91+.09*smoothstep(0.,.048,valley);
        float thread=1.-smoothstep(.004,.012,valley);
        color=mix(color,vec3(1.,.823,.68),.44*thread*line((uv.x+uv.y)*154.,.32));
    }else if(kind==6){
        float hem=1.-smoothstep(.021,.028,abs(uv.y-.928));
        color=mix(color,tile(vec2(0,1),uv*vec2(2.7,4.7)),.28+.5*hem);
        color*=.956+.066*cos(uv.x*50.2655+uv.y*.64);
        color=mix(color,vec3(1.,.868,.639),.57*hem*line(uv.x*38.,.07));
    }else if(kind==11){
        color=tile(vec2(1),uv);
    }else if(kind==12 && hall){
        color=loungeRug(localPoint.zx-vec2(7.45,2.196),tint);
    }else if(kind==12){
        vec2 p=(world.xz-vec2(-.2,.42))/vec2(3.2,2.43)+.5;
        color=texture(finishes,.504+.492*clamp(p,0.,1.)).rgb;
        color=mix(color,vec3(.76,.489,.283),.25*(1.-abs(n.y)));
    }else if(kind==13){
        vec2 woven=uv*vec2(92.,120.);
        float threads=max(line(woven.x,.163),line(woven.y,.14));
        if(threads<.2 && max(fwidth(woven.x),fwidth(woven.y))<.8) discard;
        color*=.71+.48*threads+.083*cos(uv.x*25.13);
    }else if(blanket){
        float hood=kind==61 && float(assembly-70)==home.w?smoothstep(2.,3.,home.z):0.;
        vec2 hem=min(uv,1.-uv);
        // Highlight the binding on each free edge of the shawl.
        float band=min(hem.x,hem.y*(kind==61?.31:1.54));
        float aa=clamp(fwidth(band),.0006,.009);
        float stitch=1.-smoothstep(.0009,.002+aa,abs(band-.013));
        float binding=1.-smoothstep(.018-aa,.021+aa,band);
        float thread=line(hem.y<hem.x*3.2?uv.x*96.:uv.y*32.,.31);
        color*=.88+.149*linen(uv*vec2(4.2,kind==61?1.54:6.1));
        color*=1.-hood*(.19*smoothstep(.01,.13,hem.y)+.11*(1.-smoothstep(.0,.008,abs(band-.024))));
        color=mix(color,vec3(.99,.88,.68),.61*stitch*mix(.54,1.,thread)+.13*binding);
    }else if(kind==58){
        float ribbon=sin(7.*atan(n.z,n.x)+.46*sin(world.y*39.+roomTime*13.));
        color=mix(vec3(.409,.762,.846),color,.47+.51*smoothstep(.64,.79,ribbon));
        color+=vec3(.21)*smoothstep(.51,.68,grazing);
    }else if(kind==59){
        vec2 d=localPoint.xz-vec2(6.052,5.808);
        float up=dot(n,normalize(vec3(-.44,1.,.28)));
        float crown=smoothstep(.003,.026,localPoint.y-.43);
        float band=.42*smoothstep(.42,.52,up)+.58*smoothstep(.78,.853,up);
        vec3 froth=mix(vec3(.543,.805,.841),vec3(.818,.897,.98),crown);
        color=mix(froth,vec3(1.,.989,.947),band*(.46+.54*crown));
        vec2 warp=.042*vec2(sin(d.y*42.+roomTime*.69),cos(d.x*53.-roomTime*.8));
        vec2 film=soapFilm(d*46.+warp)+.61*soapFilm(vec2(d.x+d.y,d.y-d.x)*72.-warp);
        color+=film.y*vec3(.28,.224,.182)-film.x*vec3(.089,.078,.031);
        if(tint.r>.99){
            float gleam=smoothstep(.895,.956,dot(reflected,normalize(vec3(-.6,.89,.26))));
            color=mix(vec3(.694,.846,.972),vec3(.998,.869,.96),grazing);
            color+=vec3(.41)*gleam+vec3(.14)*smoothstep(.49,.67,grazing);
        }
    }else if(kind==60){
        // Frosted silver picks up the opposite dado, lamp and curved bevel.
        float wallY=world.y+reflected.y*(world.z-4.66)/max(.16,-reflected.z);
        float edge=length(vec2(world.x-4.881,world.y-clamp(world.y,1.553,1.69)));
        float stripe=world.x-4.881+.43*(world.y-1.62)+.092*view.x;
        color=mix(vec3(.46,.694,.727),vec3(.796,.865,.937),smoothstep(1.12,1.57,wallY));
        color+=vec3(.081,.069,.056)*(1.-smoothstep(.025,.132,abs(wallY-1.35)));
        color+=vec3(.122)*(1.-smoothstep(.026,.11,abs(stripe+.13)));
        color+=vec3(.076)*(1.-smoothstep(.011,.026,abs(stripe+.26)));
        color+=vec3(.145)*smoothstep(.318,.327,edge);
    }else if(kind==57){
        if(assembly==91){
            vec2 p=world.xz-vec2(4.06,4.66);
            vec2 st=p/vec2(.412,.378);
            float grout=max(line(st.x,.004),line(st.y,.004));
            color*=mix(vec3(1.),kitchenTile(vec2(0),p*1.35),.66);
            color=mix(color,vec3(.709,.763,.747),grout);
        }else{
            bool endWall=abs(n.z)>.5;
            vec2 p=galley?localPoint.zy-vec2(4.66,.928):
                vec2(endWall?world.x-4.06:world.z-4.66,world.y-.086);
            vec2 pitch=galley?vec2(.0985,.219):vec2(endWall?.1235:.1135,.20533);
            vec2 st=p/pitch;
            vec2 edge=min(fract(st),1.-fract(st))*pitch;
            float d=min(edge.x,edge.y);
            float aa=max(.0004,.48*max(fwidth(p.x),fwidth(p.y)));
            vec3 glaze=kitchenTile(vec2(1,0),p*2.15);
            float batch=fract(dot(floor(st),vec2(.618,.377)));
            glaze*=.92+.135*batch+.083*(1.-smoothstep(.001,.006,d));
            if(!galley){
                float fade=1.-smoothstep(.003,.012,aa);
                float bevel=(1.-smoothstep(.002,.007,d))*fade;
                glaze*=1.+bevel*(edge.y<edge.x?.12*sign(fract(st.y)-.5):-.09);
            }
            color=mix(vec3(.927,.902,.824),glaze*color,smoothstep(.0012-aa,.0012+aa,d));
        }
    }else if(kind==14 || kind==47 || (kind>=51 && kind<=53)){
        vec2 p=kind==47?world.xz:vec2(abs(n.z)>.5?world.x:world.z,world.y);
        vec4 paper=papers[clamp(kind-50,0,3)];
        float finish=kind==47?0.:(paper.w>0.?paper.w-1.:-paper.w);
        if(kind!=47 && paper.w>.5) color=paper.rgb;
        float plaster=valueOf(finishTile(vec2(1,0),p*.86));
        if(finish==1.){
            color*=.949+.058*plaster;
        }else if(finish==2.){
            color*=.68+.32*linen(p*3.35);
        }else if(finish==3.){
            float join=max(line(p.x/.66,.004),line((p.y-.14)/1.34,.002));
            float bevel=line((p.x+.004)/.66,.004);
            color*=(.9+.114*plaster)*(1.-.24*join+.074*bevel);
        }else color*=clamp(.45+.616*plaster,.9,1.067);
        if(kind==14){
            color*=.945+.066*smoothstep(.15,2.36,world.y);
            // A low-contrast wave print on the sea-glass wall behind the desk.
            if(paper.w==0. && world.z< -2.91 && n.z>.9){
                vec2 scale=p*vec2(4.,8.);
                vec2 a=fract(scale)-.5;
                vec2 b=fract(scale+.5)-.5;
                float radius=min(length(a*vec2(1.,.5)),length(b*vec2(1.,.5)));
                color+=vec3(.032,.025,.02)*line(radius*12.,.065);
            }
        }
    }else if(kind==15){
        float band=smoothstep(-.05,.64,-view.y);
        vec3 sky=mix(vec3(1.,.901,.736),vec3(.265,.715,.954),band);
        vec3 night=mix(vec3(.351,.359,.556),vec3(.075,.118,.282),band);
        color=mix(night,sky,day);
        color+=dusk*vec3(.326,.092,.008)*(1.-band);
        vec2 st=(localPoint.zy+vec2(.21,.6))*.79;
        float seed=fract(sin(dot(floor(st),vec2(113.5,271.9)))*3858.17);
        color+=vec3(.55,.571,.493)*smoothstep(.91,.99,seed)*(1.-day)*band*
            (1.-smoothstep(.013,.054,length(fract(st)-.5)));
    }else if(kind==16){
        float depth=smoothstep(3.,16.,-localPoint.x);
        color=mix(vec3(.69,.75,.49),vec3(.885,.87,.61),depth);
        color*=.83+.18*valueOf(finishTile(vec2(1,0),world.xz*.19));
    }else if(kind==17 || kind==18){
        vec3 paper=tile(vec2(1,0),uv);
        color*=mix(vec3(1.),paper/vec3(.81,.58,.36),.94);
        if(kind==18) color*=.66+.36*cos(uv.y*144.+sin(uv.x*6.28));
    }else if(kind==42){
        color=galley?kitchenTile(vec2(1),uv*vec2(2.,1.)):texture(editions,uv).rgb;
    }else if(kind==43){
        float sheets=line(uv.x+.032*sin(uv.y*8.),.078);
        color*=1.-.118*sheets;
    }else if(kind==44){
        float vein=abs(uv.x-.5);
        float rib=line(uv.y*7.-vein*1.78,.036)*smoothstep(.02,.127,vein);
        float mottling=valueOf(finishTile(vec2(1,0),uv));
        color*=mix(.72,1.14,uv.y)*(.74+.29*mottling+.081*step(.5,uv.x));
        color=mix(color,vec3(.791,.883,.482),.23*rib+.145*smoothstep(.36,.49,vein));
    }else if(kind==45){
        color*=.825+.175*max(n.y,0.);
    }else if(kind==48){
        color*=.952+.068*linen(uv*4.);
    }
    if(fabric && kind!=29){
        // The weave stays attached to its rest pose when the seat or hem moves.
        vec2 yarn=vec2(localPoint.x+localPoint.z,localPoint.y+.53*localPoint.z);
        if(kind==4 || kind==6 || kind==56) yarn=uv*vec2(1.49,1.86);
        if(kind==61) yarn=uv*vec2(1.49,.46);
        if(kind==12) yarn=world.xz;
        color*=mix(1.,linen(yarn*(kind==12?2.36:4.44)),kind==48?.43:.29);
        if(bathFixture && kind==3){
            float pile=line(yarn.x*310.,.22)*line(yarn.y*272.,.29);
            color*=.966+.127*pile;
        }
    }

    // The diorama stays outdoors. Interior switches never change its exposure.
    if(kind==9 || kind==20){
        if(kind==9 && hall && assembly==0 && !tvOn) color*=.15;
        result=vec4(kind==20?mix(vec3(.858,.94,1.),color,day):color,1.);
        return;
    }
    if(assembly==74 || (world.x< -2.985 && world.z<3.)){
        // The bedroom scenery extends past the footprint of the wider hall.
        // Its only visible rays pass through the bedroom's actual window.
        if(assembly==74 && !southStage && world.z>3.){
            float t=(eye.x+2.94)/max(.001,eye.x-world.x);
            if(t<0. || t>1. || abs(mix(eye.z,world.z,t)+1.6)>1.21) discard;
        }
        float distanceToGlass=southStage?9.74-eye.z:eye.x+2.94;
        float over=day*smoothstep(.43,4.7,distanceToGlass);
        vec3 outside=kind==15?color:color*mix(vec3(.26,.39,.69),vec3(1.11,1.09,1.),day);
        if(kind==19) outside=mix(color,vec3(.612,.803,.886),day*.86);
        if(kind!=15){
            float haze=smoothstep(9.,29.,-localPoint.x);
            outside=mix(outside,mix(vec3(.279,.319,.526),vec3(.925,.88,.81),day),haze*.22);
        }
        result=vec4(mix(outside,vec3(1.,.985,.954),over*(southStage?.57:.76)),1.);
        return;
    }

    // Lilac bounce in the unlit room preserves local colour in the shadows.
    // Warm bounce comes from the floor. The sky and strip stay directional.
    vec3 fill=mix(vec3(.135,.149,.192),vec3(.204,.238,.323),adaptation);
    fill*=.91+.135*n.y;
    fill+=vec3(.09,.048,.022)*max(-n.y,0.)*min(1.,windowLight+ceiling);
    float coating=0.;
    if(floorMat.w>0.) coating=floorMat.w==2.?.47:(wood?.14:.064);
    else if(kind==2) coating=.84;
    else if(kind==5 || kind==49 || kind==57 || (galley && kind==42)) coating=.67;
    else if(kind==27 || kind==36 || kind==50 || kind==58 || kind==60) coating=.96;
    else if(kind==59) coating=.38;
    else if(wood) coating=.121;
    else if(kind==45) coating=.196;
    else if(kind==0) coating=.096;
    bool polished=coating>0.;
    bool floorSurface=world.y<.039 && n.y>.68;
    float below=clamp(.758-world.y,0.,.758);
    float overheadBlock=0.;
    float windowBlock=0.;
    bool fallback=(shadowMask.y<.5 && ceiling>0.) || (shadowMask.x<.5 && windowLight>.001);
    if(fallback && below>.006 && world.z< -1.51){
        // Keep the coarse projections on drivers without a depth attachment.
        vec2 toCeiling=world.xz*(1.-below/(2.632-world.y));
        vec2 toPane=world.xz-vec2(1.,windowSlope.y)*(below/max(.1,windowSlope.x));
        vec2 desk=vec2(0.,-2.47);
        overheadBlock=footprint(toCeiling-desk,vec2(1.23,.45),.026+.30*below);
        windowBlock=footprint(toPane-desk,vec2(1.23,.45),.021+.153*below);
    }
    if(fallback && world.x>1.34 && world.y<.465){
        float low=.465-world.y;
        vec2 projected=world.xz*(1.-low/(2.632-world.y));
        overheadBlock=max(overheadBlock,footprint(projected-vec2(2.225,-1.105),vec2(.407,.372),.025+.26*low));
        vec2 projectedSun=world.xz-vec2(1.,windowSlope.y)*(low/max(.1,windowSlope.x));
        windowBlock=max(windowBlock,footprint(projectedSun-vec2(2.225,-1.105),vec2(.403,.37),.02+.18*low));
    }
    if(fallback && floorSurface && world.x< .56 && world.z< -1.72){
        vec2 tower=vec2(-.503,-2.389);
        overheadBlock=max(overheadBlock,footprint(world.xz*.792-tower,vec2(.123,.237),.135));
        windowBlock=max(windowBlock,footprint(world.xz-vec2(1.,windowSlope.y)*(.53/max(.1,windowSlope.x))-tower,vec2(.124,.235),.126));
    }
    vec3 reflection=vec3(0.);
    float daylightBeam=0.;
    if(aperture>0.){
        vec3 key=normalize(vec3(-1.,windowSlope.x,-windowSlope.y));
        float nd=dot(n,key);
        float bands=.744+.131*smoothstep(-.35,-.18,nd)+.176*smoothstep(.31,.52,nd);
        vec3 sky=mix(vec3(.132,.195,.32),vec3(.703,.734,.766),day);
        sky+=vec3(.157,.038,-.049)*dusk;
        fill+=sky*bands*aperture;
        float reach=world.x+2.73;
        float side=1.-smoothstep(.0,4.68,reach);
        float pane=1.-smoothstep(gap,gap+.53,abs(world.z+1.6));
        fill+=side*pane*vec3(.17,.21,.28)*(.27*aperture+windowLight);
        // Project the unoccluded part of the window and both mullions onto receivers.
        float across=world.z+1.6-windowSlope.y*reach;
        float stripe=abs(across);
        float frame=sashFrame(across);
        float height=world.y+windowSlope.x*reach;
        float beam=(1.-smoothstep(gap-.065,gap+.065,stripe))*smoothstep(.018,.075,frame);
        beam*=smoothstep(.76,.86,height)*(1.-smoothstep(2.42,2.52,height));
        float opening=sashOpening(across);
        beam*=mix(smoothstep(.016,.054,abs(height-2.164)),1.,opening)*smoothstep(.02,.13,reach);
        if(beam>.001 && shadowMask.x>.5 && kind!=22)
            windowBlock=shadowTile(sunView,vec3(1280.,0.,768.),world+n*.0023,.00029);
        beam*=1.-.91*windowBlock;
        daylightBeam=beam*windowLight;
        vec3 directSun=mix(vec3(.667,.541,.338),vec3(.929,.451,.151),dusk);
        fill+=windowLight*beam*directSun*smoothstep(.02,.56,nd);
        if(kind==6 || kind==44) fill+=vec3(.21,.132,.066)*windowLight*abs(nd);
        if(polished){
            float paneGloss=windowImage(world,reflected,gap,wood?.204:.062);
            reflection+=windowLight*vec3(1.,.95,.87)*glint(n,view,key)*(.21+.79*beam);
            reflection+=vec3(.324,.398,.495)*paneGloss*(.206+.794*day)*(.36+.64*grazing);
        }
    }
    if(hall){
        vec3 ray=sunward(windowSlope);
        windowLight=world.x<4.?day*(1.-hallCurtain):0.;
        float shaft=panorama(world,ray);
        if(shaft>.001 && shadowMask.w>.5 && kind!=22)
            shaft*=1.-.91*shadowTile(hallView,vec3(0.,1280.,768.),world+n*.0023,.00038);
        daylightBeam=world.x<4.?day*shaft:0.;
        fill=livingLight(world,n,ray,day,shaft,visibility.y);
        if(tvOn && world.x>0. && world.x<3.73 && world.z>5.3){
            vec3 delta=vec3(3.729,1.515,7.45)-world;
            vec2 sampleAt=clamp(vec2(.5)+vec2(-.37*delta.z,.61*delta.y),vec2(.13),vec2(.87));
            vec3 spill=tvColor(sampleAt);
            fill+=spill*.26*max(n.x,0.)/(1.+.87*dot(delta,delta));
        }
        if(polished){
            float shine=0.;
            if(world.x>4.){
                vec3 key=world.z>4.59?vec3(5.218,2.69,5.84):vec3(4.468,2.78,3.83);
                shine=ceiling*fixtureGlint(n,view,key-world);
            }else{
                if(zones.x>0.) shine+=zones.x*(fixtureGlint(n,view,loungeKey-world)
                    +.72*fixtureGlint(n,view,loungeDoor-world));
                if(zones.y>0.) shine+=zones.y*(fixtureGlint(n,view,kitchenTable-world)
                    +.77*fixtureGlint(n,view,kitchenEnd-world));
            }
            reflection=vec3(1.,.94,.84)*shine;
            reflection+=vec3(.87,.914,1.)*daylightBeam*glint(n,view,normalize(ray));
        }
    }else if(ceiling>0.){
        vec3 delta=vec3(0.,2.632,0.)-world;
        float r2=dot(delta,delta);
        vec3 l=delta*inversesqrt(max(r2,.0001));
        float direct=.175+.645*max(dot(n,l),0.)+.18*smoothstep(.21,.37,dot(n,l));
        float shade=mix(.42,1.,smoothstep(-.12,.18,delta.y));
        vec3 warm=vec3(1.,.901,.788)*ceiling;
        float falloff=shade/(1.65+.37*r2);
        // A broad bounced component keeps the walls readable beyond the pool on the rug.
        if(shadowMask.y>.5 && kind!=22 && delta.y>.105)
            overheadBlock=shadowTile(pendantView,vec3(0.,0.,1280.),world+n*.0046,.000062);
        float exposed=1.-.885*overheadBlock;
        fill+=warm*(.451+1.57*exposed*falloff*direct);
        if(polished) reflection+=warm*glint(n,view,l)*min(1.,3.*falloff)*exposed;
        fill/=1.+.21*min(ceiling,1.)*min(windowLight,1.);
    }
    if(lamp>0. && world.y>=.775 && world.z<-.94 && world.x<.61){
        vec3 delta=deskLamp[3].xyz-world;
        float r2=dot(delta,delta);
        vec3 l=delta*inversesqrt(max(r2,.0001));
        float cone=smoothstep(.54,.87,dot(l,deskLamp[1].xyz));
        cone*=smoothstep(.016,.094,dot(delta,deskLamp[1].xyz));
        float falloff=1.-smoothstep(.42,2.08,r2);
        float wrap=.1+.9*max(dot(n,l),0.);
        float blocked=0.;
        if(shadowMask.z>.5 && kind!=22 && cone>.001)
            blocked=shadowTile(taskView,vec3(1280.,768.,768.),world+n*.0017,.000115);
        float spot=cone*wrap*.268*(1.-.92*blocked)/(.112+r2);
        float bounce=(.06+.176*wrap)/(1.+3.7*r2);
        vec3 amber=vec3(1.,.689,.332)*lamp*falloff;
        fill+=amber*(spot+bounce);
        if(polished) reflection+=amber*glint(n,view,l)*(.17+.83*cone)*(1.-blocked);
    }
    float wallEdge=hall?min(3.34-abs(world.z-6.4),3.94-abs(world.x)):min(2.94-abs(world.z),2.94-abs(world.x));
    float base=1.-smoothstep(.0,.24,min(world.y,3.-world.y));
    fill*=1.-.176*base*(1.-smoothstep(.0,.32,wallEdge));
    if(!hall && roomStrip.w>.001){
        // Distance to the nearest run of diffuser, including the ceiling return.
        vec2 band=vec2(wallEdge-.064,world.y-2.829);
        float r2=dot(band,band);
        float wash=1./(1.+.97*r2);
        float bounce=(.196+.456*wash)*(.86+.32*max(n.y,0.));
        vec3 bounced=mix(roomStrip.rgb,vec3(valueOf(roomStrip.rgb)),.23);
        fill+=bounced*bounce+roomStrip.rgb*(1.12/(1.+31.*r2));
        reflection+=roomStrip.rgb*(.18/(1.+64.*r2));
    }
    if(editing){
        fill=mix(fill,vec3(.94,.938,.923)*(.94+.08*n.y),.65);
        reflection*=.32;
    }
    if(actorPresent && kind!=22) {
        float strength=min(.32,.078*aperture+.124*windowLight+.225*daylightBeam+.218*ceiling
            +(hall?0.:.044*roomStrip.w)+.122*lamp/(1.+3.*dot(deskLamp[3].xyz-world,deskLamp[3].xyz-world)));
        if(strength>.001) {
            float silhouette=actorShadow(world,n);
            fill*=1.-vec3(1.,.927,.752)*strength*silhouette;
            reflection*=1.-.65*silhouette;
        }
    }
    if(floorSurface){
        vec2 f=world.xz;
        float contactShade=furnitureContact(f)*mix(.49,1.,visibility.y);
        float shoe=max(soleShadow(f,footA,soleLengths.x),soleShadow(f,footB,soleLengths.y));
        float energy=clamp(.51*ceiling+.47*windowLight+.11*lamp,0.,1.);
        contactShade=max(contactShade,(.094+.097*energy)*shoe);
        if(seated.x>0.){
            vec3 delta=world-body[3].xyz;
            float bag=max(lounge.x,lounge.y);
            vec2 shoes=vec2(abs(dot(delta,body[0].xyz))-.143,dot(delta,body[2].xyz)+.53+.094*bag);
            float planted=seated.x*(1.-smoothstep(.0,.28,seated.z));
            contactShade=max(contactShade,.16*planted*footprint(shoes,vec2(.049,.112),.047));
        }
        fill*=1.-min(contactShade,.25)*vec3(.94,.88,.78);
    }
    if(!hall && world.y>.54 && world.y<.76 && world.x< -1.5){
        float bedding=resident.z*footprint(world.xz-resident.xy,vec2(.205,.802),.165);
        bedding=max(bedding,seated.z*footprint(world.xz-body[3].xz,vec2(.196,.81),.148));
        fill*=1.-.158*bedding;
    }
    if(abs(world.y-.78)<.01){
        float occ=(1.-smoothstep(.031,.084,length(world.xz-cup[3].xz)))*
            (1.-smoothstep(.01,.097,abs(cup[3].y-.842)));
        float stand=footprint(vec2(abs(world.x)-.42,world.z+2.676),vec2(.144,.079),.078);
        float lampBase=1.-smoothstep(.074,.131,length(world.xz-vec2(-.91,-2.39)));
        float desk=max(occ*.24,max(stand*.124,lampBase*.186));
        desk=max(desk,.168*(1.-smoothstep(.073,.124,length(world.xz-vec2(-1.088,-2.747)))));
        if(abs(ashtray[3].y-.78)<.018) desk=max(desk,.18*(1.-smoothstep(.044,.075,length(world.xz-ashtray[3].xz))));
        if(abs(lighter[3].y-.795)<.022) desk=max(desk,.165*footprint(world.xz-lighter[3].xz,vec2(.022,.031),.011));
        if(abs(packBox[3].y-.799)<.024) desk=max(desk,.165*footprint(world.xz-packBox[3].xz,vec2(.03,.046),.014));
        fill*=1.-desk;
    }
    bool counter=galley && kind==5 && n.y>.93;
    if((abs(world.y-.476)<.004 || counter) && abs(world.y+.059-cup[3].y)<.022){
        float weight=1.-smoothstep(.002,.022,abs(world.y+.059-cup[3].y));
        fill*=1.-.185*weight*(1.-smoothstep(.032,.077,length(world.xz-cup[3].xz)));
    }
    if((wood || counter || assembly==93) && n.y>.93 && abs(world.y+.0125-remoteModel[3].y)<.036){
        vec3 local=world-remoteModel[3].xyz;
        vec2 pad=vec2(dot(local,remoteModel[0].xyz),dot(local,remoteModel[2].xyz));
        float weight=1.-smoothstep(.001,.036,abs(local.y+.0125));
        fill*=1.-.235*weight*footprint(pad,vec2(.034,.079),.018);
    }
    if(phoneModel[3].w>.5 && assembly!=94 && n.y>.93 && abs(world.y+.005-phoneModel[3].y)<.025){
        vec3 local=world-phoneModel[3].xyz;
        vec2 pad=vec2(dot(local,phoneModel[0].xyz),dot(local,phoneModel[2].xyz));
        float weight=1.-smoothstep(.001,.025,abs(local.y+.005));
        fill*=1.-.24*weight*footprint(pad,vec2(.041,.0805),.012);
    }
    if(smoking.w>.001){
        vec3 delta=(lighter*vec4(.007,.041,0.,1.)).xyz-world;
        fill+=vec3(.54,.235,.047)*smoking.w/(1.+78.*dot(delta,delta));
    }
    if(world.z < -1.32){
        vec3 deltaScreen=vec3(world.x,world.y-1.23,world.z+2.63);
        fill+=vec3(.033,.081,.146)*max(max(activeScreen.x,activeScreen.y),max(osScreen.x,osScreen.y))
            /(.24+dot(deltaScreen,deltaScreen));
    }
    float edge=smoothstep(.69,.94,grazing);
    float cavity=.29*(1.-visibility.x)+.203*(1.-visibility.y);
    float bounceLight=clamp(valueOf(fill),.15,1.15);
    fill*=1.-vec3(1.,.898,.69)*cavity;
    // Matte fibres, glossy enamel and polished metal split the key differently.
    vec3 painted=color*fill+reflection*coating*(1.-.72*cavity);
    if(fabric) painted+=mix(color,vec3(1.,.93,.89),.30)*grazing*grazing*bounceLight*.15;
    if(polished){
        float horizon=smoothstep(-.18,.19,reflected.y);
        vec3 env=mix(vec3(.336,.194,.143),vec3(.474,.634,.836),horizon);
        float fresnel=.056+.245*grazing*grazing;
        if(kind==2) env*=mix(vec3(1.),tint,.56);
        painted+=env*coating*fresnel*bounceLight*(1.-cavity);
    }
    if(kind==22) painted+=vec3(.135,.251,.29)*(.41+.59*edge);
    if((carried.x>.5 || carried.y>.5 || phoneState.x>.5) && n.y>.91){
        int count=phoneState.x>.5?(carried.x>.5?9:4):5;
        for(int i=0;i<count;i++){
            vec4 slot=landing[i];
            if(slot.w<=0. || abs(world.y-slot.y)>.005) continue;
            vec2 d=abs(world.xz-slot.xz);
            if(i==2) d=d.yx;
            bool phoneSlot=phoneState.x>.5 && i<4;
            vec2 q=d-(phoneSlot?vec2(.029,.069):vec2(.026,.071));
            float sdf=carried.x>.5 && !phoneSlot ? length(d)-.062 : length(max(q,vec2(0.)))+min(max(q.x,q.y),0.)-.012;
            float aa=max(fwidth(sdf),.0014);
            float outline=1.-smoothstep(.001,.003+aa,abs(sdf));
            float ghost=1.-smoothstep(.0,aa,sdf);
            float pulse=.91+.09*sin(roomTime*4.3);
            painted=mix(painted,vec3(.51,1.,.88),slot.w*pulse*(.76*outline+.20*ghost));
        }
    }
    bool boardHalf=assembly==43 || assembly==61;
    if(boardHalf || (assembly>=62 && assembly<=67)){
        // Close overhead view adapts to a dim board without lifting the room.
        float closeView=smoothstep(.12,.48,view.y)*(1.-smoothstep(1.21,1.61,length(eye-world)));
        float dark=1.-smoothstep(.18,.65,bounceLight);
        float ambient=closeView*dark*(1.-cavity);
        painted+=color*vec3(.29,.282,.31)*ambient*(.69+.31*max(n.y,0.));
        if(!boardHalf) painted+=vec3(.106,.14,.196)*ambient*grazing*grazing;
    }
    if(boardHalf && localPoint.y>.0258 && max(abs(localPoint.x),abs(localPoint.z))<.176){
        vec2 st=vec2(localPoint.x,-localPoint.z)/.044+4.;
        ivec2 cell=clamp(ivec2(floor(st)),ivec2(0),ivec2(7));
        float id=float(cell.y*8+cell.x);
        vec2 f=abs(fract(st)-.5);
        float rim=smoothstep(.406,.448,max(f.x,f.y));
        if(chessMarks.z==id || chessMarks.w==id) painted=mix(painted,vec3(.99,.69,.22),.29+.18*rim);
        if(chessMarks.x==id) painted=mix(painted,vec3(.19,.89,.73),.52+.29*rim);
        if(chessMarks.y==id) painted=mix(painted,vec3(1.,.91,.73),.13+.47*rim);
        if(chessCheck==int(id)) painted=mix(painted,vec3(1.,.17,.09),.51+.32*rim);
        if((chessTargets[cell.y] & (1<<cell.x))!=0){
            float dotMask=1.-smoothstep(.107,.137,length(f));
            painted=mix(painted,vec3(.16,.99,.81),.84*max(dotMask,rim));
        }
    }
    if(kind==10) painted=mix(painted,vec3(1.12,.934,.626),min(lamp,1.));
    if(kind==26) painted=mix(painted,vec3(1.05,.814,.498),min(lamp,1.));
    if(kind==23) painted=mix(painted,vec3(1.16,1.07,.864),min(ceiling,1.));
    if(kind==24){
        float pleat=.94+.06*cos(atan(world.z,world.x)*32.);
        painted=mix(painted,color*vec3(1.2,1.12,1.)*pleat,min(ceiling,1.)*.85);
    }
    // Compress only the highlights, so the grain survives overlapping light pools.
    vec3 excess=max(painted-vec3(.84),vec3(0.));
    painted=min(painted,vec3(.84))+excess/(1.+6.25*excess);
    if(kind!=14 && kind!=11 && kind!=47 && !(kind>=51 && kind<=53) && !wood)
        painted=mix(painted,painted*vec3(.56,.59,.78),edge*(polished?.28:.49));
    result=vec4(painted*alpha,alpha);
}
