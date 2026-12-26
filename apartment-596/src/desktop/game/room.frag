centroid in vec3 world, tint, N;
centroid in vec2 uv, visibility;
centroid in vec3 localPoint;
flat in int kind;
flat in int assembly;
flat in float opacity;
uniform sampler2D drinkLabels;
uniform sampler2D food107Atlas;
flat in int foodArtId;
uniform sampler2D atlas, finishes, editions, kitchenAtlas, displayA, displayB;
uniform sampler2D television;
uniform sampler2D phoneScreen;
uniform mat4 phoneModel;
uniform vec4 phoneState; // carried, hand side, rotation progress, terminal frame
uniform bool tvBgra; uniform vec4 deskDisplay140;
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
uniform float skyAmount; // diffuse daylight, distinct from direct sun in lights.x
uniform int shadowPass;
uniform vec4 cardViewport;
uniform float cardRadius;
uniform vec2 activeScreen,osScreen; uniform vec4 deskGlow130[4];
uniform vec3 eye;
uniform mat4 body,cup,ashtray,lighter,packBox,remoteModel;
uniform mat4 deskLamp;
uniform float bedsideLevel115;
const vec3 bedsideBulb115=vec3(-2.66678,1.50831,1.85173);
uniform vec4 lounge,liquid,smoking,props,serving;
uniform float roomSash;
uniform vec4 computer,roomStrip,landing[9],buttons;
uniform int extraLandingCount124;
uniform vec4 extraLanding124[36];
uniform vec4 papers[4],floors[4],editBounds;
flat in int finishSlot;
uniform vec4 accents[64];
uniform int bedStyle;
uniform int deskStyle;
uniform vec2 carried;
uniform int chessTargets[8],chessCheck;
uniform vec4 chessMarks;
uniform float roomTime;
uniform vec4 bathAccess192;
uniform float weatherRain;
uniform int indirectMode;
// Two world-space layers, projected onto rain planes outside the aperture.
// No time-dependent random noise at triangle edges.
float rainHash(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float rainLayer(vec2 p,float scale,float speed,float seed){
    vec2 at=vec2((p.x+.082*p.y)*scale,p.y*scale*.37+roomTime*speed);
    vec2 cell=floor(at);
    vec2 f=fract(at);
    float h=rainHash(cell+seed);
    float x=f.x-(.13+.74*h);
    float yy=f.y-(.24+.48*rainHash(cell+seed+12.));
    float aa=max(.013,fwidth(at.x));
    float streak=(1.-smoothstep(.022,.022+aa,abs(x)))*(1.-smoothstep(.13,.28,abs(yy)));
    return streak*smoothstep(.40,.74,h)*(1.-smoothstep(.24,.85,aa));
}
float outsideRain(vec3 p){
    vec3 ray=p-eye;
    float denom=southStage?ray.z:-ray.x;
    if(denom<.001) return 0.;
    float dist=southStage?9.74-eye.z:eye.x+2.94;
    float t0=(dist+.72)/denom,t1=(dist+3.7)/denom;
    vec3 a=eye+ray*t0,b=eye+ray*t1;
    vec2 nearP=vec2(southStage?a.x:a.z,a.y);
    vec2 farP=vec2(southStage?b.x:b.z,b.y);
    return .69*rainLayer(nearP,16.,3.1,13.)*step(t0,1.)+.47*rainLayer(farP,11.,2.3,37.)*step(t1,1.);
}
vec2 paneRain(vec2 p){
    vec2 a=p*vec2(28.,20.);
    vec2 id=floor(a), f=fract(a)-.5;
    float hash=rainHash(id+61.);
    vec2 c=vec2(.58*(hash-.5),.53*(rainHash(id+25.)-.5));
    vec2 d=f-c;
    float aa=max(.012,max(fwidth(a.x),fwidth(a.y)));
    float radius=.048+.044*hash;
    float blob=(1.-smoothstep(radius,radius+aa,length(d*vec2(1.,.69))))*step(.66,hash);
    float sheen=(1.-smoothstep(.03,.03+aa,length((d+vec2(.021,.029))*vec2(1.,.85))))*blob;
    vec2 b=vec2(p.x*14.,p.y*7.+roomTime*.53);
    vec2 k=floor(b), g=fract(b)-.5;
    float h=rainHash(k+81.);
    float dx=g.x-.66*(h-.5);
    float ly=g.y-.3*(rainHash(k+15.)-.5);
    float trail=(1.-smoothstep(.017,.017+max(.013,fwidth(b.x)),abs(dx)))*(1.-smoothstep(.12,.44,abs(ly)))*step(.78,h);
    return vec2(blob+.45*trail,sheen+.24*trail)*(1.-smoothstep(.25,1.25,aa));
}
uniform vec4 lights, contact, seated, joints;
uniform vec4 wardrobeMotion;
uniform vec4 home;
uniform vec4 dining;
uniform vec4 water;
uniform vec4 bathFoamHand258;
uniform vec4 bathAdditive258;
uniform vec4 kitchenCook;
uniform float hoodLamp100;
uniform vec4 cookFlow91;
uniform vec4 fryState;
uniform bool cookFx98;
uniform vec4 barMix;
uniform vec4 pantry,kitchenVapor,kitchenBowlVapor,kitchenDishVapor;
uniform vec4 surfaceTilt; // xy liquid slope, w Latte art design and reveal
uniform vec4 baking;
uniform vec2 fridgeDoors;
uniform vec4 foodState; // stock id, removed bits, freezer and fridge open
uniform vec2 coldFog;
uniform vec4 microwaveState; // door, disc rotation, seconds, internal lamp
const float fridgeShiftZ=-0.350; // matched to the baked fridge case and Rust controls
uniform vec4 bevSites[15];
uniform vec4 bevState;
uniform vec4 sourceFill[3];
uniform int exactLiquidId127;
uniform vec4 exactLiquidPlane127;
uniform mat4 bevMatrix;
// Convert world direction to the authored bottle frame. The stored point
// coordinate is canonical regardless of door/hand movement.
vec3 bottleLocalDirection106(int id,vec3 d){
    bool held=abs(bevState.x-float(id+1))<.1;
    if(held)return transpose(mat3(bevMatrix))*d;
    if(bevSites[id].w==0.){
        float a=3.14159265+1.78*fridgeDoors.y;
        mat2 inv=mat2(cos(a),sin(a),-sin(a),cos(a));
        d.xz=inv*d.xz;
    }
    return d;
}
float liquidPlane106(int id,float frac,vec3 up,bool held){
    const float bottom[5]=float[5](.012,.012,.012,.00835,.016);
    const float top[5]=float[5](.124,.116,.116,.155,.158);
    float y=mix(bottom[id-4],top[id-4],frac);
    if(held&&(id==7||id==8)){
        float deep=1.-smoothstep(.40,.54,up.y);
        float plane=y*max(.54,up.y);
        if(deep>.001){
            float lateral=(id==7?.025:.027)*length(up.xz);
            float lo=min(bottom[id-4]*up.y,.180*up.y)-lateral;
            float hi=max(bottom[id-4]*up.y,.180*up.y)+lateral;
            float clip=mix(hi+.005,mix(lo,hi,frac),deep);
            plane=mix(plane,clip,deep);
        }
        return plane;
    }
    return held&&up.y>=.54?y*up.y:y;
}
float wetRayFraction106(float a,float b){
    if(a<=0.&&b<=0.)return 1.;
    if(a>=0.&&b>=0.)return 0.;
    if(a<0.)return clamp(-a/max(b-a,1e-6),0.,1.);
    return clamp(-b/max(a-b,1e-6),0.,1.);
}

// Light reflected by the actual open chiller cavity spills onto the inner
// door racks, but not on unrelated held or placed objects in the kitchen.
float doorSpill105(vec3 p){
    float opened=smoothstep(.025,.22,fridgeDoors.y);
    if(opened<.001)return 0.;
    float a=1.78*fridgeDoors.y;
    mat2 inv=mat2(cos(a),sin(a),-sin(a),cos(a));
    vec2 hinge=vec2(-3.155,3.825+fridgeShiftZ);
    vec2 q=hinge+inv*(p.xz-hinge);
    float side=smoothstep(-3.34,-3.275,q.x)*(1.-smoothstep(-3.190,-3.15,q.x));
    float span=smoothstep(3.845,3.895,q.y-fridgeShiftZ)*(1.-smoothstep(4.54,4.59,q.y-fridgeShiftZ));
    float vertical=smoothstep(.99,1.035,p.y)*(1.-smoothstep(1.94,1.99,p.y));
    return opened*side*span*vertical;
}
// Only authored horizontal refrigerator shelves and inner door trays receive
// these soft footprint shadows. The vertex shader uses the same live sites;
// held, removed or parked items are deliberately excluded.

// Soft near-field contacts on the actual horizontal food shelf/drawer floors.
// Canonical local position follows the moving tray, unlike world-space decals.
// No extra draw calls, shadow maps or lighting outside the refrigerator.
float foodSoft107(vec2 d,vec2 extent) {
    vec2 edge=max(abs(d)-extent*.77,vec2(0.));
    return 1.-smoothstep(.002,.019,length(edge));
}
float foodFoot107(vec3 local,int id,vec3 site,vec2 extent){
    if(abs(foodState.x-float(id+1))<.1 || (int(foodState.y+.5)&(1<<id))!=0 || abs(local.y-site.y)>.015) return 0.;
    return foodSoft107(local.xz-site.xz,extent);
}
float foodContact107(vec3 at,vec3 local,vec3 normal,int part){
    if(part!=86 || normal.y<.80 || local.x<=-3.83 || local.x>=-3.265) return 0.;
    vec3 q=local; q.z-=fridgeShiftZ;
    if(q.z<3.86 || q.z>4.58) return 0.;
    bool lower=q.y<.80;
    float opened=lower?fridgeDoors.x:fridgeDoors.y;
    if(opened<.005)return 0.;
    float s=0.;
    if(abs(q.y-1.696)<.014){
        s=max(s,foodFoot107(q,0,vec3(-3.451,1.696,4.328),vec2(.043,.0425)));
        s=max(s,foodFoot107(q,1,vec3(-3.382,1.696,4.414),vec2(.051,.0595)));
        s=max(s,foodFoot107(q,2,vec3(-3.415,1.696,4.518),vec2(.0425,.0415)));
    }else if(abs(q.y-1.414)<.014){
        s=max(s,foodFoot107(q,7,vec3(-3.560,1.414,4.505),vec2(.060,.041)));
        s=max(s,foodFoot107(q,8,vec3(-3.416,1.414,3.922),vec2(.022,.035)));
        s=max(s,foodFoot107(q,9,vec3(-3.416,1.414,4.026),vec2(.023,.051)));
    }else if(abs(q.y-1.085)<.014){
        s=max(s,foodFoot107(q,3,vec3(-3.490,1.085,4.430),vec2(.052,.043)));
    }else if(abs(q.y-.154)<.017){
        s=max(s,foodFoot107(q,4,vec3(-3.380,.154,4.150),vec2(.050,.050)));
        s=max(s,foodFoot107(q,5,vec3(-3.385,.154,4.280),vec2(.0575,.062)));
    }else if(abs(q.y-.575)<.017){
        s=max(s,foodFoot107(q,6,vec3(-3.380,.575,4.445),vec2(.0525,.0495)));
    }
        if(abs(q.y-1.696)<.014){
        s=max(s,foodSoft107(q.xz-vec2(-3.620,4.047),vec2(.059,.073)));
        s=max(s,foodSoft107(q.xz-vec2(-3.398,4.177),vec2(.040,.040)));
        s=max(s,foodSoft107(q.xz-vec2(-3.613,4.325),vec2(.058,.058)));
    }else if(abs(q.y-1.414)<.014){
        s=max(s,foodSoft107(q.xz-vec2(-3.415,4.149),vec2(.035,.035)));
        s=max(s,foodSoft107(q.xz-vec2(-3.417,4.234),vec2(.034,.034)));
        s=max(s,foodSoft107(q.xz-vec2(-3.418,4.323),vec2(.024,.024)));
        s=max(s,foodSoft107(q.xz-vec2(-3.420,4.411),vec2(.029,.029)));
    }else if(abs(q.y-1.085)<.014){
        s=max(s,foodSoft107(q.xz-vec2(-3.643,4.304),vec2(.092,.082)));
        s=max(s,foodSoft107(q.xz-vec2(-3.688,4.109),vec2(.058,.058)));
        s=max(s,foodSoft107(q.xz-vec2(-3.416,3.955),vec2(.0275,.041)));
        s=max(s,foodSoft107(q.xz-vec2(-3.424,4.068),vec2(.024,.036)));
    }else if(abs(q.y-.8275)<.012){
        s=max(s,foodSoft107(q.xz-vec2(-3.515,4.045),vec2(.123,.108))*.7);
        s=max(s,foodSoft107(q.xz-vec2(-3.505,4.405),vec2(.143,.100))*.7);
    }
    if(abs(q.y-.140)<.010){
        s=max(s,foodSoft107(q.xz-vec2(-3.432,3.992),vec2(.074,.064)));
        s=max(s,foodSoft107(q.xz-vec2(-3.638,4.105),vec2(.090,.077)));
        s=max(s,foodSoft107(q.xz-vec2(-3.568,4.398),vec2(.038,.038)));
    }else if(abs(q.y-.353)<.010){
        s=max(s,foodSoft107(q.xz-vec2(-3.448,4.010),vec2(.091,.091)));
        s=max(s,foodSoft107(q.xz-vec2(-3.475,4.223),vec2(.098,.097)));
        s=max(s,foodSoft107(q.xz-vec2(-3.670,4.414),vec2(.075,.082)));
    }else if(abs(q.y-.565)<.012){
        s=max(s,foodSoft107(q.xz-vec2(-3.495,4.028),vec2(.115,.113)));
        s=max(s,foodSoft107(q.xz-vec2(-3.440,4.266),vec2(.096,.098)));
        s=max(s,foodSoft107(q.xz-vec2(-3.663,4.425),vec2(.078,.066)));
    }
    return s*smoothstep(.005,.19,opened);
}

float fridgeContact101(vec3 at, vec3 normal, int part, vec3 local) {
    if(abs(normal.y)<.80) return 0.;
    if(part==86)return foodContact107(at,local,normal,part);
    if(fridgeDoors.y<.005)return 0.;
    bool shelf=part==86 && at.x>-3.82 && at.x<-3.27 &&
        at.z>3.859+fridgeShiftZ && at.z<4.578+fridgeShiftZ &&
        (abs(at.y-1.696)<.013 || abs(at.y-1.414)<.013 || abs(at.y-1.085)<.013);
    bool rack=part==99 && local.x<-3.19 && (abs(at.y-1.037)<.025 || abs(at.y-1.404)<.025 || abs(at.y-1.737)<.025);
    if(!rack) return foodContact107(at,local,normal,part);
    const float widths[14]=float[14](.061,.061,.061,.055,.052,.054,.063,.054,.058,.061,.061,.050,.066,.050);
    float shadow=0.;
    for(int i=0;i<14;i++){
        bool door=true;
        vec4 site=bevSites[i];
        if(door!=rack || site.w!=0. || abs(bevState.x-float(i+1))<.1 || abs(at.y-site.y)>.025) continue;
        vec2 delta=at.xz-site.xz;
        float dist=length(delta);
        float radius=widths[i]*.50;
        float soft=1.-smoothstep(radius*.64,radius+.021,dist);
        shadow=max(shadow,soft);
    }
    return shadow*smoothstep(.005,.19,fridgeDoors.y);
}
uniform float showerFlow;
uniform vec4 towelLaundry225;
uniform vec4 bathWarmer222;
uniform int bathTextiles2;
uniform vec3 bathWet204;
uniform vec4 bathMixer203; // outlet, flow strength, temperature, manual spout
uniform vec4 bathHit258;
uniform vec4 bathGlass258;
uniform vec4 bathWater49; // visible outlet, eased pressure, eased valve, terminal drain

uniform mat4 bathToys[2];
uniform vec4 splashes[2];
uniform vec2 soleLengths;
uniform vec4 footA, footB, resident;
uniform vec2 overhead;
out vec4 result;
uniform vec4 toilet202;
uniform vec3 toiletFlow258;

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
float linenGrad(vec2 c,vec2 dx,vec2 dy){
    vec2 st=1.-abs(mod(c,2.)-1.);
    return clamp(valueOf(textureGrad(finishes,.016+.468*st,.468*dx,.468*dy).rgb)/.805,.65,1.31);
}
float morningWarmth(){
    float h=lights.z;
    return smoothstep(5.35,6.25,h)*(1.-smoothstep(6.95,9.30,h));
}
float eveningWarmth(){
    float h=lights.z;
    return smoothstep(15.7,18.25,h)*(1.-smoothstep(19.15,20.35,h));
}
vec3 daylightTint(vec3 noon,vec3 dawn,vec3 sunset){
    return mix(mix(noon,dawn,.66*morningWarmth()),sunset,eveningWarmth());
}
float skyLevel(){return clamp(skyAmount,0.,1.);}
float shadowTile(mat4 matrix,vec3 tileRect,vec3 point,vec3 n,float bias){
    tileRect *= float(textureSize(occluders,0).x)/2048.;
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
    // Project the receiver tangent plane into the perspective or orthographic
    // tile. Each PCF tap then tests the depth on the actual surface, rather
    // than a sloped floor or wall at one constant depth.
    vec3 rx=vec3(matrix[0].x,matrix[1].x,matrix[2].x);
    vec3 ry=vec3(matrix[0].y,matrix[1].y,matrix[2].y);
    vec3 rz=vec3(matrix[0].z,matrix[1].z,matrix[2].z);
    vec3 rw=vec3(matrix[0].w,matrix[1].w,matrix[2].w);
    vec3 gx=rx-ndc.x*rw, gy=ry-ndc.y*rw, gz=rz-ndc.z*rw;
    float denom=dot(cross(gx,gy),n);
    vec2 slope=vec2(0.);
    if(abs(denom)>1.e-7)
        slope=clamp(vec2(dot(cross(gz,gy),n),dot(cross(gx,gz),n))/(denom*tileRect.z),vec2(-.0012),vec2(.0012));
    float blocked=0.;
    ivec2 loTile=ivec2(tileRect.xy), hiTile=loTile+ivec2(int(tileRect.z)-1);
    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){
            ivec2 tap=ivec2(x-1,y-1);
            float depth=texelFetch(occluders,clamp(centre+tap,loTile,hiTile),0).r;
            float gap=z+dot(slope,vec2(tap)-d)-depth;
            blocked+=wx[x]*wy[y]*smoothstep(-.00004,.00005,gap);
        }
    }
    return blocked*(1.-smoothstep(.913,.99,edge));
}
// The living-room window has a finite apparent source. Keep a tight contact
// core, widening only farther from the first blocker. Do not change the
// bedroom window, desk lamp, ceiling light, or actor depth lookups.
float hallSunTile(vec3 point, vec3 receiverNormal){
    float tileSize=768.*float(textureSize(occluders,0).x)/2048.;
    vec3 ndc=(hallView*vec4(point,1.)).xyz; // orthographic hall tile
    float limit=max(abs(ndc.x),abs(ndc.y));
    if(limit>=.99 || abs(ndc.z)>=1.) return 0.;
    vec2 pos=(.5+.5*ndc.xy)*tileSize;
    ivec2 center=ivec2(pos);
    vec2 phase=fract(pos)-.5;

    // For a pitched receiver, compare every tap with the point on its
    // tangent plane instead of sampling a sloping plane at one common depth.
    vec3 rowX=vec3(hallView[0].x,hallView[1].x,hallView[2].x);
    vec3 rowY=vec3(hallView[0].y,hallView[1].y,hallView[2].y);
    float zScale=hallView[2].z;
    float coXz=-rowY.y*receiverNormal.x;
    float coYz=-rowX.x*receiverNormal.y;
    float determinant=rowX.x*(rowY.y*receiverNormal.z-rowY.z*receiverNormal.y)+rowX.z*coXz;
    vec2 slope=vec2(0.);
    if(abs(determinant)>.012){
        slope=(zScale*vec2(coXz,coYz))/(determinant*tileSize);
        slope=clamp(slope,vec2(-.0011),vec2(.0011));
    }
    float depth=.5+.5*ndc.z-.00038;
    float sumDistance=0.;
    float blockerCount=0.;
    uint bits=0u;
    uint bit=1u;
    for(int y=-2;y<=2;++y){
        for(int x=-2;x<=2;++x){
            vec2 offset=vec2(x,y)-phase;
            ivec2 t=clamp(center+ivec2(x,y),ivec2(0),ivec2(int(tileSize)-1));
            float d=texelFetch(occluders,t+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;
            float gap=depth+dot(slope,offset)-d;
            sumDistance+=max(gap,0.);
            blockerCount+=gap>0.?1.:0.;
            bits|=gap>=0.?bit:0u;
            bit<<=1u;
        }
    }
    if(blockerCount<.5) return 0.;
    float fade=1.-smoothstep(.913,.99,limit);
    if(blockerCount>24.5) return fade;
    float span=7.2*sumDistance/blockerCount;
    float sigma=mix(.58,1.54,smoothstep(.045,.64,span));
    // Separable 5x5 kernel; store comparisons in a 25-bit mask.
    float g=-.72134752/(sigma*sigma);
    vec2 first=vec2(-2.)-phase;
    vec2 w0=exp2(g*first*first);
    vec2 ratio=exp2(g*(2.*first+1.));
    float ratioStep=exp2(2.*g);
    vec2 w1=w0*ratio; ratio*=ratioStep;
    vec2 w2=w1*ratio; ratio*=ratioStep;
    vec2 w3=w2*ratio; ratio*=ratioStep;
    vec2 wtail=w3*ratio;
    vec4 wx=vec4(w0.x,w1.x,w2.x,w3.x);
    vec4 wy=vec4(w0.y,w1.y,w2.y,w3.y);
    float blocked=0.;
    for(int y=0;y<5;++y){
        uint row=bits>>uint(5*y);
        vec4 m=vec4((uvec4(row)>>uvec4(0u,1u,2u,3u))&uvec4(1u));
        float rowSum=dot(wx,m)+wtail.x*float((row>>4u)&1u);
        float rowWeight=y<4?wy[min(y,3)]:wtail.y;
        blocked+=rowWeight*rowSum;
    }
    float norm=(dot(wx,vec4(1.))+wtail.x)*(dot(wy,vec4(1.))+wtail.y);
    return fade*blocked/max(norm,.001);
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
    if(pane<=0.) return 0.; // exact zero outside the reflected pane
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

uniform sampler2D bedroomRugArt;
uniform bool rugArtReady;
vec3 bedroomRug(vec2 p){
    // Standalone 2x reconstruction of the exact original illustration.
    // Only this receiver uses the standalone anisotropic texture (legacy scenes fall back below).
    if(rugArtReady && textureSize(bedroomRugArt,0).x>8){
        vec2 st=.008+.984*clamp(p,0.,1.);
        vec3 dye=textureGrad(bedroomRugArt,st,dFdx(st),dFdy(st)).rgb;
        float luma=dot(dye,vec3(.2126,.7152,.0722));
        return clamp(mix(vec3(luma),dye,1.09),0.,1.);
    }
    // Keep the original illustrated panel; recover its curves smoothly
    // at magnification rather than enlarging square bilinear texels.
    vec2 size=vec2(textureSize(finishes,0));
    vec2 uvArt=.504+.492*clamp(p,0.,1.);
    vec2 gx=dFdx(uvArt), gy=dFdy(uvArt);
    float footprint=max(length(gx*size),length(gy*size));
    vec3 dye=textureGrad(finishes,uvArt,gx,gy).rgb;
    if(footprint<1.08){
        vec2 x=uvArt*size;
        vec2 t=floor(x-.5)+.5;
        vec2 f=x-t;
        vec2 w0=f*(-.5+f*(1.-.5*f));
        vec2 w1=1.+f*f*(-2.5+1.5*f);
        vec2 w2=f*(.5+f*(2.-1.5*f));
        vec2 w3=f*f*(-.5+.5*f);
        vec2 w12=w1+w2;
        vec2 a=(t-1.)/size, b=(t+w2/w12)/size, c=(t+2.)/size;
        vec3 rowA=textureLod(finishes,vec2(a.x,a.y),0.).rgb*w0.x
                 +textureLod(finishes,vec2(b.x,a.y),0.).rgb*w12.x
                 +textureLod(finishes,vec2(c.x,a.y),0.).rgb*w3.x;
        vec3 rowB=textureLod(finishes,vec2(a.x,b.y),0.).rgb*w0.x
                 +textureLod(finishes,b,0.).rgb*w12.x
                 +textureLod(finishes,vec2(c.x,b.y),0.).rgb*w3.x;
        vec3 rowC=textureLod(finishes,vec2(a.x,c.y),0.).rgb*w0.x
                 +textureLod(finishes,vec2(b.x,c.y),0.).rgb*w12.x
                 +textureLod(finishes,c,0.).rgb*w3.x;
        vec3 curve=rowA*w0.y+rowB*w12.y+rowC*w3.y;
        dye=mix(dye,clamp(curve,dye-.082,dye+.082),1.-smoothstep(.81,1.08,footprint));
    }
    // The sea stays petrol and the design stays the original one;
    // keep cream, ochre and rust readable instead of washing them together.
    if(footprint<1.8){
        vec3 average=textureLod(finishes,uvArt,1.25).rgb;
        vec3 detail=dye-average;
        float boundary=smoothstep(.020,.115,length(detail));
        dye+=.39*clamp(detail,vec3(-.17),vec3(.17))*boundary*(1.-smoothstep(.91,1.8,footprint));
    }
    float luma=dot(dye,vec3(.2126,.7152,.0722));
    return clamp(mix(vec3(luma),dye,1.09),0.,1.);
}

vec3 floorFinish(vec4 sampleColor,vec2 p,bool livingFloor){
    vec3 base=sampleColor.rgb;
    if(sampleColor.w<1.5){
        // Half-bond planks: the offsets are per-board, but their footprint is not.
        vec2 st=p/vec2(1.34,.173);
        float alongAA=max(fwidth(st.x),.0001);
        float board=floor(st.y);
        st.x+=mod(board,2.)*.5;
        vec2 id=floor(st);
        float boardTone=fract(dot(id,vec2(.618,.377)));
        vec2 grainUV=p*vec2(.81,2.1);
        vec2 sampledUV=grainUV+boardTone*.3;
        vec2 grainST=1.-abs(mod(sampledUV,2.)-1.);
        vec2 dxContinuous=dFdx(grainUV),dyContinuous=dFdy(grainUV);
        vec2 dxOriginal=dFdx(sampledUV),dyOriginal=dFdy(sampledUV);
        float grain=valueOf(textureGrad(atlas,.016+.468*grainST,
            .468*(livingFloor?dxContinuous:dxOriginal),.468*(livingFloor?dyContinuous:dyOriginal)).rgb);
        float along=1.-smoothstep(.0013-alongAA,.0013+alongAA,abs(fract(st.x+.5)-.5));
        along=mix(along,.0026,smoothstep(.21,.76,alongAA));
        float seam=max(livingFloor?along:line(st.x,.0013),line(st.y,.008));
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
    float m=max(d.x,d.y);
    if(m>=blur) return 0.;
    if(m<=-blur) return 1.;
    float sdf=min(d.x,d.y)>0. ? length(d) : m;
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
        vec2 table=p-vec2(-1.523,6.427);
        vec2 legs=abs(table)-vec2(.441,.554);
        shade=max(shade,.21*footprint(legs,vec2(.026),.057));
        if(abs(table.x)<.28){
            table.y-=table.y<0.?-.884+dining.x:.884+dining.y;
            shade=max(shade,.23*footprint(abs(table)-vec2(.208,.209),vec2(.014),.033));
        }
        shade=max(shade,.16*footprint(p-vec2(-3.637,6.3310),vec2(.263,2.0080),.124));
        shade=max(shade,.17*footprint(p-vec2(-3.48,4.217+fridgeShiftZ),vec2(.343,.374),.091));
        shade=max(shade,.18*footprint(p-vec2(6.052,5.808),vec2(.374,.865),.136));
        return shade;
    }
    if(p.y<-.46){
        vec2 post=abs(vec2(abs(p.x)-1.14,abs(p.y+2.48)-.34));
        if(deskStyle==2) shade=.25*footprint(vec2(abs(p.x)-1.135,p.y+2.476),vec2(.028,.303),.024);
        else if(deskStyle==1) shade=.23*footprint(vec2(abs(p.x)-1.135,abs(p.y+2.465)-.305),vec2(.046,.051),.026);
        else shade=.21*footprint(post,vec2(.042),.061);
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
    float facing=dot(normal,lightDir);
    if(facing<=-.03) return 0.;
    vec3 halfVector=viewDir+lightDir;
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));
    return (.24*smoothstep(.952,.965,shine)+.26*smoothstep(.99,.996,shine))*smoothstep(-.03,.12,facing);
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
vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){
    float opening=1.-hallCurtain;
    bool bath=p.x>4. && p.z>4.59;
    vec3 warm=bath?vec3(.916,.975,1.):vec3(1.,.892,.743);
    float power=roomPower(p);
    float pool=0.;
    vec3 ambient=vec3(.184,.212,.295)*(.94+.092*n.y);
    if(p.x>4.){
        vec3 key=bath?vec3(5.218,2.69,5.84):vec3(4.468,2.78,3.83);
        if(power>0.){
            vec3 d=key-p;
            float direct=pendant(d,n);
            float r2=dot(d,d);
            float nd=dot(n,d)*inversesqrt(max(r2,.0001));
            float wallDist=bath?min(min(abs(p.x-4.06),abs(p.x-6.53)),min(abs(p.z-4.66),abs(p.z-6.93)))
                               :min(min(abs(p.x-4.082),abs(p.x-5.20)),min(abs(p.z-3.18),abs(p.z-4.50)));
            float upper=(1.-smoothstep(.015,.055,wallDist))*(1.-smoothstep(.09,.18,abs(n.y)))*smoothstep(2.31,2.68,p.y);
            float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
            float soft=(bath?.63:.55)*band/(1.46+.47*r2);
            pool=power*1.28*mix(direct,soft,upper);
        }
        if(power>0. && p.y>2.48){
            // A small entry has a warm reflected ceiling lobe when its own
            // lamp is on. It does not emit through the sealed wall or with
            // the circuit off. Leave the contact line under the canopy.
            vec2 delta=(p.xz-key.xz)*vec2(.91,.80);
            float canopy=smoothstep(.040,.10,length(delta));
            float bounce=smoothstep(2.48,2.98,p.y)*(.19+.81*max(-n.y,0.));
            ambient+=warm*power*canopy*bounce*(bath?.22:.40)/(1.+(bath?1.12:.72)*dot(delta,delta));
        }
        if(bath){ if(zones.w>0.) pool+=zones.w*.41*pendant(vec3(4.881,2.07,6.76)-p,n); }
    }else{
        if(zones.x>0.) pool+=zones.x*(1.34*pendant(loungeKey-p,n)+.81*pendant(loungeDoor-p,n));
        if(zones.y>0.){
            pool+=zones.y*(1.08*pendant(kitchenTable-p,n)+.76*pendant(kitchenEnd-p,n));
            pool+=zones.y*.53*counterLight(p,n);
        }
        float nearPane=1.-smoothstep(.1,7.9,length(vec2(p.z-9.74,.65*(p.x-1.23))));
        float nd=dot(n,normalize(ray));
        vec3 sky=mix(vec3(.045,.066,.131),
            daylightTint(vec3(.51,.574,.668),vec3(.59,.51,.57),vec3(.674,.46,.365)),skyLevel());
        ambient+=sky*opening*(.70+.43*nearPane)*(.86+.19*nd+.08*n.y);
        vec3 directSun=daylightTint(vec3(.63,.55,.42),vec3(.79,.61,.40),vec3(.90,.48,.22));
        if(day>0. && beam>0.) ambient+=directSun*day*beam*smoothstep(.02,.58,nd);
    }
    float adapt=p.x>4.?1.:1.-.33*day*opening;
    return ambient+warm*(.184*power+pool*(.70+.30*ao))*adapt;
}

// Diffuse transfer is sourced only from actual activity101 emitters.
// Match door travel to Room::home::door and the two animated leaves.
float portalWindow(float depth,float lateral,float y,float centre,float halfWidth){
    if(depth<0. || depth>1.88 || halfWidth<=0. || y>2.52) return 0.;
    float d=abs(lateral-centre);
    float feather=.032+.30*depth;
    float side=1.-smoothstep(max(0.,halfWidth-.022),halfWidth+feather,d);
    float height=1.-smoothstep(2.14,2.23+.16*depth,y);
    return side*height*(1.-smoothstep(.25,1.88,depth))/(1.+1.56*depth+1.28*depth*depth);
}
float pocketWindow(float depth,float lateral,float y,float slide){
    if(slide<=0.) return 0.;
    // Eased Room pose already carries the same slide used by room.vert.
    float fixedRight=.54;
    float left=.5315-.98*slide;
    float amount=smoothstep(.015,.96,slide);
    return amount*portalWindow(depth,lateral,y,.5*(fixedRight+left),.5*(fixedRight-left));
}
float portalSurface(vec3 source,vec3 p,vec3 n,float ao){
    vec3 ray=source-p;
    return (.52+.48*max(0.,dot(n,ray)*inversesqrt(max(.015,dot(ray,ray)))))*(.78+.22*ao);
}
vec3 hallEnergy(float day){
    float sky=skyLevel()*clamp(1.-hallCurtain,0.,1.);
    return vec3(1.,.90,.77)*(.324*zones.x+.135*zones.y)+vec3(.276,.335,.448)*sky;
}
vec3 entryEnergy(){
    return vec3(.326,.234,.150)*zones.z;
}
vec3 bathEnergy(){
    return vec3(.230,.273,.302)*zones.w;
}
vec3 studioEnergy(float day){
    float sky=skyLevel()*clamp(1.-lights.w,0.,1.);
    return vec3(.305,.249,.186)*overhead.x+vec3(.076,.045,.024)*lights.y
          +vec3(.193,.258,.365)*sky+roomStrip.rgb*.091;
}
vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){
    vec3 result=vec3(0.);
    if(p.z<3.){
        if(p.z>1.12 && home.x>0.){
            float t=pocketWindow(3.-p.z,p.x,p.y,home.x);
            if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(.53-.49*home.x,1.28,3.01),p,n,ao);
        }
        return result;
    }
    if(p.x<4.){
        if(p.z<4.88 && home.x>0.){
            float t=pocketWindow(p.z-3.,p.x,p.y,home.x);
            if(t>0.) result+=studioEnergy(day)*t*portalSurface(vec3(.53-.49*home.x,1.28,2.99),p,n,ao);
        }
        if(p.x>2.12 && p.z>4.58 && home.y>0. && zones.w>0.){
            float t=pocketWindow(4.-p.x,5.46-p.z,p.y,home.y);
            if(t>0.) result+=bathEnergy()*t*portalSurface(vec3(4.01,1.28,4.93+.49*home.y),p,n,ao);
        }
        if(p.x>2.12 && p.z<4.59 && zones.z>0.){
            float t=portalWindow(4.-p.x,p.z,p.y,3.83,.71);
            if(t>0.) result+=entryEnergy()*t*portalSurface(vec3(4.01,1.28,3.83),p,n,ao);
        }
        return result;
    }
    if(p.z>=4.60){
        if(home.y>0.){
            float t=pocketWindow(p.x-4.,5.46-p.z,p.y,home.y);
            if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(3.99,1.28,4.93+.49*home.y),p,n,ao);
        }
    }else{
        float t=portalWindow(p.x-4.,p.z,p.y,3.83,.71);
        if(t>0.) result+=hallEnergy(day)*t*portalSurface(vec3(3.99,1.28,3.83),p,n,ao);
    }
    return result;
}

float mainWindowShaft(vec3 p,vec3 ray){
    if(hallCurtain>=.992) return 0.;
    float reach=9.74-p.z;
    if(reach<=0.) return 0.;
    vec2 hit=abs(p.xy+ray.xy*reach-vec2(1.23,1.44));
    float edge=max(hit.x-2.18,hit.y-1.19);
    float penumbra=.024+.016*max(reach,0.);
    float post=abs(hit.x-.75);
    if(edge>=penumbra || post<=.012) return 0.;
    vec2 cloth=p.xy+ray.xy*(9.54-p.z);
    float v=clamp((2.731-cloth.y)/2.673,0.,1.);
    float gap=2.49-mix(.422+.213*v+.064*sin(v*6.2831853),2.508,hallCurtain);
    float cover=smoothstep(-penumbra,penumbra,abs(cloth.x-1.23)-gap);
    return (1.-cover)*(1.-smoothstep(-penumbra,penumbra,edge))
        *smoothstep(.012,.049+penumbra,post)*smoothstep(.0,.13,reach);
}
vec4 bathSurface(vec3 n,vec3 view){
    vec2 p=world.xz-vec2(6.052,5.808);
    vec2 st=abs((localPoint.xz-vec2(6.052,5.808))/vec2(.340,.854));
    float radius=dot(pow(st,vec2(3.125)),vec2(1.));
    float depth=water.x*(1.-smoothstep(.25,1.,radius));
    float side=smoothstep(.76,.965,radius);
    float wall=exp2(-82.*abs(radius-.958))*smoothstep(.68,.92,radius);
    float farDepth=side*smoothstep(-.15,.76,st.y)*smoothstep(.04,.30,water.x);
    vec2 folds=vec2(dot(p,vec2(22.,31.))+roomTime*1.14,dot(p,vec2(41.,-16.))-roomTime*.98);
    n=normalize(n+vec3(.034*sin(folds.x),0.,.026*cos(folds.y)));
    float edge=1.-clamp(dot(n,view),0.,1.);
    float fresnel=.036+.89*edge*edge*edge;
    vec3 ray=reflect(-view,n);
    vec3 key=normalize(vec3(5.218,2.69,5.84)-world);
    float shine=dot(ray,key);
    float lamp=zones.w*(.72*smoothstep(.928,.984,shine)+.28*smoothstep(.976,.998,shine));
    // Broad pastel bands of tile and porcelain, interrupted by ripple crests.
    float band=ray.x+.35*ray.z+.21*sin(folds.y*.29);
    float streak=(1.-smoothstep(.021,.043,abs(band+.48)))*smoothstep(-.42,.09,ray.z);
    float crest=smoothstep(.094,.14,length(n.xz))*(.48+.52*smoothstep(.022,.06,n.z));
    vec3 tintWater=mix(vec3(.595,.876,.886),vec3(.164,.642,.709),depth);
    tintWater=mix(tintWater,vec3(.67,.84,.973),clamp(fresnel+.11*smoothstep(.11,.18,band),0.,1.));
    tintWater*=mix(vec3(1.),vec3(.74,.88,.91),.49*farDepth);
    float foamEdge=.64*wall+streak*.22+crest*.57;
    if(bathAdditive258.w>.5 && bathAdditive258.w<1.5){
        float t=bathAdditive258.z;
        vec2 drift=world.xz-bathAdditive258.xy+vec2(.018*t,-.021*t);
        float r=length(drift/vec2(1.,1.38));
        float fade=1.-smoothstep(.85,3.15,t);
        float plume=fade*(1.-smoothstep(.022+.027*t,.065+.095*t,r));
        vec2 cells=fract(drift*240.+vec2(.0,.82*t))-.5;
        float grain=1.-smoothstep(.048,.17+min(.28,length(fwidth(drift))*125.),length(cells));
        tintWater=mix(tintWater,vec3(.751,.877,.861),.43*plume);
        foamEdge+=.66*grain*plume*(1.-smoothstep(.25,1.25,t));
    }
    if(bathWater49.w>.003){
        vec2 d49=world.xz-vec2(6.052,5.289);
        float r49=length(d49);
        float spiral49=(r49>.00001?atan(d49.y,d49.x):0.)*2.+r49*88.+roomTime*(4.8+4.1*bathWater49.w);
        float spin49=pow(.5+.5*cos(spiral49),8.)*smoothstep(.012,.030,r49)*(1.-smoothstep(.086,.146,r49));
        float eye49=(1.-smoothstep(.008,.035,r49))*bathWater49.w;
        tintWater*=1.-.26*eye49;
        foamEdge+=.26*spin49*bathWater49.w;
    }
    // Actual water contact moves the foam at the impact, not the entire tub.
    for(int i=0;i<2;++i){
        vec4 s=splashes[i];
        if(s.w<=0.) continue;
        float radius=length(world.xz-s.xy);
        float ring=abs(radius-.025-s.z*.46);
        float wave=(1.-smoothstep(.009,.030+.017*s.z,ring))*
            (1.-smoothstep(.46,1.35,s.z))*s.w;
        foamEdge+=(.23+.19*sin(folds.x*1.7+folds.y))*wave;
    }
    if(water.y>.001){
        for(int i=0;i<2;++i){
            vec3 delta=bathToys[i][3].xyz-world;
            float contactWater=1.-smoothstep(.052,.126,abs(delta.y));
            float r=length(delta.xz+n.xz*.024)/(i==0?.076:.054);
            tintWater*=1.-.33*contactWater*(1.-smoothstep(.81,1.32,r));
            foamEdge+=.54*contactWater*(1.-smoothstep(.04,.11,abs(r-1.08)));
        }
    }
    if(bathHit258.w>.5 && bathHit258.w<1.5){
        float hole=1.-smoothstep(.026,.118,length(world.xz-bathHit258.xz));
        foamEdge*=1.-.66*hole*bathWater49.z*bathWater49.y;
    }
    vec3 illum=localLivingLight(world,n,sunward(windowSlope),lights.x,0.,1.);
    vec3 surface=mix(tintWater,vec3(.927,1.,1.),min(foamEdge,.95))*illum;
    surface+=vec3(1.,.98,.89)*lamp*.52;
    float alpha=clamp(.27+.352*depth+.41*fresnel+.29*foamEdge+.52*lamp,0.,.94);
    alpha*=smoothstep(.0,.081,water.x);
    return vec4(surface*alpha,alpha);
}
// Finite recessed luminaire. The shelf shades the cavity below it,
 // while light leaving the front edge spreads into the room.
float closetStrip(vec3 P,vec3 N,float lampY,float shelf,float z0,float z1,float outside){
    vec2 delta=vec2(2.261-P.x,lampY-P.y);
    float r2=dot(delta,delta);
    float spread=.012+.39*r2;
    vec2 ends=vec2(P.z-z0,z1-P.z);
    float lineIntegral=.5*dot(ends,inversesqrt(ends*ends+vec2(spread)));
    vec3 dir=vec3(delta,clamp(P.z,z0+.09,z1-.09)-P.z);
    float cosTerm=max(dot(N,dir)*inversesqrt(dot(dir,dir)+.038),0.);
    float hood=1.-smoothstep(-.12,.052,P.y-lampY);
    float through=mix(smoothstep(shelf-.098,shelf+.027,P.y),.73,outside);
    return lineIntegral*through*hood*(.33+.82*cosTerm)/(1.+1.12*r2);
}
/*
   One-bounce architectural transfer. Proxies are in the same metres as the
   room mesh. This is not SSR or a captured environment map. No texture
   samples, dynamic loops, shadow passes, or readback.
*/
int transportZone(vec3 p){
    return p.z<3.?0:(p.x<4.?1:(p.z<4.59?2:3));
}
void transportBounds(int zone,out vec3 lo,out vec3 hi){
    if(zone==0){lo=vec3(-2.85,0.,-2.94);hi=vec3(2.94,3.,2.98);}
    else if(zone==1){lo=vec3(-3.94,0.,3.02);hi=vec3(3.94,3.,9.74);}
    else if(zone==2){lo=vec3(4.065,0.,3.16);hi=vec3(5.21,3.,4.53);}
    else{lo=vec3(4.06,0.,4.66);hi=vec3(6.53,3.,6.93);}
}
vec3 transportFloor(int zone){
    vec4 selected=floors[zone];
    if(selected.w>0.) return clamp(selected.rgb,vec3(.21),vec3(.88));
    if(zone==3) return vec3(.51,.69,.67);
    if(zone==2) return vec3(.59,.53,.44);
    return zone==0?vec3(.69,.47,.29):vec3(.66,.45,.29);
}
vec3 transportWall(int zone){
    vec4 selected=papers[zone];
    if(selected.w>0.) return clamp(selected.rgb,vec3(.22),vec3(.90));
    if(zone==3) return vec3(.60,.72,.75);
    if(zone==2) return vec3(.73,.65,.55);
    return zone==0?vec3(.70,.73,.80):vec3(.64,.71,.77);
}
vec3 transportSky(){
    vec3 clear=daylightTint(vec3(.74,.85,1.),vec3(.87,.77,.73),vec3(1.,.68,.48));
    return mix(vec3(.10,.16,.31),mix(clear,vec3(.63,.72,.80),weatherRain*.65),skyLevel());
}
vec3 transportIncident(vec3 p,int zone,float ceiling,float lamp){
    if(zone==0){
        float dw=1.-smoothstep(.05,5.7,p.x+2.85);
        float opening=clamp(1.-lights.w,0.,1.);
        return vec3(1.,.88,.72)*(.29*ceiling+.071*lamp)
             +transportSky()*opening*(.09+.31*dw)*(.18+.82*skyLevel())
             +.058*roomStrip.rgb;
    }
    if(zone==1){
        float dw=1.-smoothstep(.05,6.75,9.74-p.z);
        float galleyWeight=1.-smoothstep(-2.7,.60,p.x);
        float power=mix(zones.x,zones.y,galleyWeight);
        return vec3(1.,.885,.74)*(.27*power)
             +transportSky()*clamp(1.-hallCurtain,0.,1.)*(.09+.32*dw)*(.19+.81*skyLevel());
    }
    return (zone==3?vec3(.82,.94,1.):vec3(1.,.85,.66))*(.32*ceiling);
}
vec3 transportBounceLite(vec3 p,vec3 n,int zone,float ceiling,float lamp,float ao,vec3 portal){
    float opening=zone==0?1.-lights.w:(zone==1?1.-hallCurtain:0.);
    float sky=max(0.,opening)*skyLevel();
    vec3 warm=zone==3?vec3(.055,.079,.087):vec3(.080,.052,.028);
    vec3 light=warm*ceiling+vec3(.044,.052,.066)*sky+vec3(.020,.013,.008)*lamp;
    float lobe=.16+.84*max(-n.y,0.);
    return light*lobe*(.72+.28*ao)+portal*.075;
}
vec3 transportBounce(vec3 p,vec3 n,int zone,float ceiling,float lamp,float ao,vec3 portal){
    // Project the closest floor patch into the physical room. A finite
    // broad source avoids a hot blob and loses projected area with height.
    // Upward-facing receivers cannot pick up their own floor contribution.
    vec3 lo,hi;
    transportBounds(zone,lo,hi);
    vec2 near=clamp(p.xz,lo.xz+.09,hi.xz-.09);
    vec2 offset=near-p.xz;
    float y=max(p.y,.06);
    float d2=dot(offset,offset);
    float down=max(-n.y,0.);
    float floorWeight=(.15+.73*down)*(.075+.925*smoothstep(.025,.31,p.y))
        / (1.+.24*y*y+.84*d2);
    // The complementary wall lobe is low and broad: no double direct
    // light on horizontal receivers, no room-independent blue horizon.
    float wallWeight=(.13+.25*max(n.y,0.)+.15*(1.-abs(n.y)))
        *(1.-.44*smoothstep(1.5,2.94,p.y));
    vec3 dir=transportIncident(p,zone,ceiling,lamp);
    vec3 bleed=portal*(.23+.13*down);
    return (dir*(transportFloor(zone)*floorWeight*.53+transportWall(zone)*wallWeight*.15)
           +transportFloor(zone)*bleed)*(.48+.52*ao);
}
float transportRect(vec2 p,vec2 centre,vec2 halfSize,float blur){
    vec2 e=abs(p-centre)-halfSize;
    return 1.-smoothstep(-blur,blur,max(e.x,e.y));
}
float transportHallPane(vec3 p,vec3 ray,float blur){
    float open=clamp(1.-hallCurtain,0.,1.);
    if(ray.z<=.015 || open<=.001 || p.z>=9.735) return 0.;
    float t=(9.74-p.z)/ray.z;
    vec2 hit=p.xy+ray.xy*t;
    float width=max(.001,2.48-mix(.49,2.508,hallCurtain));
    float pane=transportRect(hit,vec2(1.23,1.44),vec2(width,1.18),blur);
    if(pane<=0.) return 0.;
    float frames=abs(abs(hit.x-1.23)-.75);
    return pane*(.42+.58*smoothstep(.018,.060+.28*blur,frames))*smoothstep(.001,.08,open);
}
vec3 transportProbe(vec3 origin,vec3 ray,int zone,float rough,float ceiling,float lamp){
    vec3 lo,hi;
    transportBounds(zone,lo,hi);
    // A ray gives a concrete wall, floor or ceiling; robust at grazing rays.
    vec3 p=clamp(origin,lo+vec3(.009),hi-vec3(.009));
    vec3 rd=1./(mix(vec3(-1.),vec3(1.),step(vec3(0.),ray))*max(abs(ray),vec3(.0007)));
    vec3 travel=max((lo-p)*rd,(hi-p)*rd);
    float t=min(travel.x,min(travel.y,travel.z));
    vec3 hit=p+ray*t;
    float yface=float(travel.y<=min(travel.x,travel.z));
    vec3 wall=transportWall(zone);
    if(zone==3) wall=mix(vec3(.51,.73,.74),wall,smoothstep(1.26-rough,1.39+rough,hit.y));
    vec3 boundary=mix(wall,ray.y<0.?transportFloor(zone):vec3(.81,.82,.85),yface);
    vec3 direct=transportIncident(hit,zone,ceiling,lamp);
    vec3 probe=boundary*(vec3(.105,.123,.157)+direct*vec3(.68,.70,.74));
    if(zone==1){
        float pane=transportHallPane(p,ray,rough);
        probe=mix(probe,transportSky()*(.30+.62*skyLevel()),pane*.81);
    }else if(zone==0){
        float gap=max(1.15-1.159*mix(.22,1.,lights.w),0.);
        float pane=windowImage(p,ray,gap,rough);
        // Bedroom primary pane already contributes a lobe to specular.
        probe=mix(probe,transportSky()*(.28+.55*skyLevel()),pane*.49);
    }else if(zone==3 && ray.x<-.015 && home.y>.015){
        vec2 hitDoor=hit.zy;
        float centre=5.46-(.53-.49*home.y);
        float open=transportRect(hitDoor,vec2(centre,1.10),vec2(.49*home.y,1.10),rough);
        open*=float(travel.x<=min(travel.y,travel.z))*smoothstep(.015,.93,home.y);
        probe=mix(probe,vec3(.12,.14,.19)+hallEnergy(lights.x)*.72,.85*open);
    }
    return probe;
}

// Kitchen79 oven lens. Analytic segments remain crisp through the render-scale
// presets; separate status symbols distinguish baking, paused and ready.
float oven79Bar(vec2 p,vec2 a,vec2 b,float width,float aa){
    vec2 ab=b-a;
    float t=clamp(dot(p-a,ab)/dot(ab,ab),0.,1.);
    return 1.-smoothstep(width-aa,width+aa,length(p-a-t*ab));
}
int oven79Mask(int i){
    if(i==0)return 63;
    if(i==1)return 6;
    if(i==2)return 91;
    if(i==3)return 79;
    if(i==4)return 102;
    if(i==5)return 109;
    if(i==6)return 125;
    if(i==7)return 7;
    if(i==8)return 127;
    return 111;
}
float oven79Digit(vec2 p,int v,float aa){
    int m=oven79Mask(v);
    float a=0.;
    if((m&1)!=0)a=max(a,oven79Bar(p,vec2(-.29,.69),vec2(.29,.69),.066,aa));
    if((m&2)!=0)a=max(a,oven79Bar(p,vec2(.35,.57),vec2(.35,.11),.066,aa));
    if((m&4)!=0)a=max(a,oven79Bar(p,vec2(.35,-.11),vec2(.35,-.57),.066,aa));
    if((m&8)!=0)a=max(a,oven79Bar(p,vec2(-.29,-.69),vec2(.29,-.69),.066,aa));
    if((m&16)!=0)a=max(a,oven79Bar(p,vec2(-.35,-.11),vec2(-.35,-.57),.066,aa));
    if((m&32)!=0)a=max(a,oven79Bar(p,vec2(-.35,.57),vec2(-.35,.11),.066,aa));
    if((m&64)!=0)a=max(a,oven79Bar(p,vec2(-.29,0.),vec2(.29,0.),.066,aa));
    return a;
}
vec3 oven79Screen(vec2 st,vec3 view,vec3 n){
    bool run=baking.y>.001;
    bool done=baking.y>=12.;
    bool paused=run && !done && baking.x>.035;
    int rtc=int(floor(mod(lights.z+24.,24.)*60.+.002))%1440;
    float programSeconds=cookFlow91.w>1.5?15.:cookFlow91.w>.5?9.:12.;
    int remain=int(ceil(clamp((12.-baking.y)*programSeconds/12.,0.,programSeconds)));
    int left=run?remain/60:rtc/60;
    int right=run?remain%60:rtc%60;
    vec2 p=vec2((st.x-.5)*5.75,(st.y-.616)*3.40);
    float aa=clamp(max(fwidth(p.x),fwidth(p.y))*.67,.008,.083);
    float digits=0.;
    if(p.x<-.12){
        float dx=p.x< -1.07?-1.61:-.55;
        digits=oven79Digit(vec2(p.x-dx,p.y),p.x< -1.07?left/10:left%10,aa);
    }else if(p.x>.12){
        float dx=p.x<1.07?.55:1.61;
        digits=oven79Digit(vec2(p.x-dx,p.y),p.x<1.07?right/10:right%10,aa);
    }else{
        vec2 col=vec2(p.x,abs(p.y)-.22);
        digits=1.-smoothstep(.069-aa,.069+aa,length(col));
    }
    vec3 led=done?vec3(.52,.91,.69):paused?vec3(1.,.62,.35):run?vec3(1.,.77,.42):vec3(.79,.89,.83);
    vec2 q=(st-vec2(.50,.156))*vec2(8.6,4.65);
    float glyph=0.;
    if(done){
        glyph=max(oven79Bar(q,vec2(-.13,-.017),vec2(-.039,-.101),.023,aa*.41),
                  oven79Bar(q,vec2(-.039,-.101),vec2(.139,.095),.023,aa*.41));
    }else if(paused){
        glyph=max(oven79Bar(q,vec2(-.065,-.093),vec2(-.065,.093),.023,aa*.41),
                  oven79Bar(q,vec2(.065,-.093),vec2(.065,.093),.023,aa*.41));
    }else if(run){
        glyph=max(oven79Bar(q,vec2(-.118,-.058),vec2(.118,-.058),.018,aa*.41),
                  oven79Bar(q,vec2(-.118,.058),vec2(.118,.058),.018,aa*.41));
        glyph=max(glyph,oven79Bar(q,vec2(-.117,-.058),vec2(-.117,.058),.015,aa*.41));
        glyph=max(glyph,oven79Bar(q,vec2(.117,-.058),vec2(.117,.058),.015,aa*.41));
    }else{
        glyph=1.-smoothstep(.016-aa*.41,.016+aa*.41,abs(length(q)-.113));
        glyph=max(glyph,max(oven79Bar(q,vec2(0.),vec2(0.,.065),.017,aa*.41),
                  oven79Bar(q,vec2(0.),vec2(.052,-.027),.017,aa*.41)));
    }
    // Tiny program lamps are visible even in clock/standby mode.
    vec2 modeAt=vec2(.24+clamp(cookFlow91.w,0.,2.)*.26,.155);
    float modePilot=1.-smoothstep(.013,.026,length((st-modeAt)*vec2(1.7,1.)));
    glyph=max(glyph,.64*modePilot);
    float f=1.-max(dot(view,n),0.);
    float gloss=exp(-41.*pow(st.y-.85+st.x*.26+.21*view.z,2.));
    float edge=smoothstep(.017,.064,min(min(st.x,1.-st.x),min(st.y,1.-st.y)));
    vec3 lens=(vec3(.021,.034,.039)+gloss*vec3(.025,.03,.032)+f*.012)*(.54+.46*edge);
    if(paused || done){
        vec2 mark=(st-vec2(.50,.163))*vec2(1.8,1.);
        vec2 d=vec2(abs(abs(mark.x)-.048)-.022,abs(mark.y)-.082);
        if(paused && !done)glyph=max(glyph,1.-smoothstep(-.012,.012,max(d.x,d.y)));
        float track=(1.-smoothstep(.015,.030,abs(st.y-.036)))*(1.-smoothstep(.37,.39,abs(st.x-.5)));
        lens+=led*track*.73;
    }
    return lens+led*(digits*(run?.86:.69)+glyph*.82);
}

// Crema and foam art are on the existing analytical liquid plane, not a
// separate decal mesh. Object-space coords follow the cup at every sip.
float latteInk(float f,float aa){return 1.-smoothstep(-aa,aa,f);}
float latteOval(vec2 p,vec2 radius,float aa){
    return latteInk((length(p/radius)-1.)*min(radius.x,radius.y),aa);
}
float latteHeart(vec2 p,vec2 center,vec2 radius,float aa){
    vec2 q=(p-center)/radius;
    float x2=q.x*q.x, y2=q.y*q.y, a=x2+y2-1.;
    float sdf=a*a*a-x2*q.y*y2;
    vec2 d=vec2(q.x*(6.*a*a-2.*q.y*y2),q.y*(6.*a*a-3.*x2*q.y))/radius;
    return latteInk(sdf/max(.31,length(d)),aa);
}
vec3 latteFoam(vec2 point,vec4 state){
    vec2 p=vec2(-(point.y-4.94),-(point.x+3.405))/.05;
    float aa=clamp(.56*max(length(dFdx(p)),length(dFdy(p))),.010,.11);
    float rr=length(p);
    // A mottled espresso crema ring gives the white microfoam contrast.
    float wrinkles=.028*sin(10.*p.x+13.*p.y)+.016*sin(26.*p.x-19.*p.y);
    float edge=rr+wrinkles;
    vec3 caramel=mix(vec3(.587,.337,.166),vec3(.427,.208,.091),smoothstep(.38,.95,edge));
    caramel*=1.+.075*sin(27.*edge-4.*p.x+1.8*sin(9.*p.y));
    vec3 ivory=vec3(.965,.883,.731)*(1.+.014*sin(24.*p.x+11.*p.y)*sin(18.*p.y));
    int design=int(floor(state.w+.00001));
    float blend=clamp(8.*fract(state.w),0.,1.);
    // Non-animated sampling follows the same x/z position as the crema;
    // only the edge reveal progresses, with a subtle irregular leading line.
    p.x+=.012*sin(7.*p.y+.40)+.008*sin(17.*p.y+10.*p.x);
    p.y+=.014*sin(6.*p.x+.8);
    float milk=0.,fine=0.;
    if(design==1){
        milk=latteHeart(p,vec2(0.,.043),vec2(.568,.548),aa);
        fine=latteOval(vec2(p.x+.11,p.y+.09),vec2(.27,.38),aa)*.075;
    }else if(design==2){
        float u=abs(p.x);
        for(int i=0;i<6;i++){
            float f=float(i)/5.;
            float w=mix(.53,.185,f);
            vec2 q=vec2(u-.49*w,p.y-(-.40+.93*f)-.5*u+1.05*u*u);
            milk=max(milk,latteOval(q,vec2(.58*w,.062-.020*f),aa));
        }
        milk=max(milk,latteOval(p+vec2(0.,.045),vec2(.028,.665),aa));
        milk=max(milk,latteHeart(p,vec2(.004,.612),vec2(.112,.104),aa));
        fine=.035*milk;
    }else if(design==3){
        for(int i=0;i<3;i++){
            float f=float(i)*.50;
            float w=mix(.549,.366,f);
            vec2 q=vec2(p.x,p.y-(-.398+.46*f)-.80*p.x*p.x);
            milk=max(milk,latteOval(q,vec2(w,.073+.021*f),aa));
        }
        milk=max(milk,latteHeart(p,vec2(.005,.355),vec2(.307,.271),aa));
        milk=max(milk,latteOval(p+vec2(0.,.38),vec2(.025,.236),aa));
        fine=.049*milk;
    }else{
        // A plain uncombed pour for a new latte. Pure espresso never
        // reaches this material plane.
        milk=latteInk(rr+wrinkles-.50,aa*2.40)*.88;
    }
    if(design>0){
        float writeEdge=mix(-.80,.87,smoothstep(0.,1.,blend));
        milk*=1.-smoothstep(writeEdge-aa,writeEdge+.07,p.y+.034*sin(11.*p.x));
    }
    float thin=latteInk(abs(edge-.744)-.018,aa);
    caramel=mix(caramel,vec3(.665,.384,.191),thin*.33);
    return mix(caramel,ivory*(1.-fine),milk);
}
bool cameraClose98(vec3 p,vec3 camera){
    vec3 d=p-camera;
    return dot(d,d)<3.81;
}
// Local pressure domes form, glint, and dissipate. Analytic only; a fragment
// touches at most a single grid cell and never reads a texture or copies depth.
vec3 cookBubble98(vec2 p,float density,float time,float seed){
    vec2 grid=p*density;
    vec2 c=floor(grid);
    float h=fract(dot(c,vec2(.14277,.37317))+seed);
    h=fract(7.73*h*h+.3817*h);
    vec2 center=.31*(vec2(h,fract(h*7.331))-.5);
    vec2 q=fract(grid)-.5-center;
    float aaf=clamp(.65*length(fwidth(grid)),.006,.14);
    float stable=1.-smoothstep(.06,.145,aaf);
    float life=fract(time*(.73+.92*h)+h);
    float radius=.015+(.120+.069*h)*smoothstep(.03,.82,life);
    float d=length(q);
    float ring=1.-smoothstep(.014,.030+aaf,abs(d-radius));
    float core=1.-smoothstep(.55*radius,radius+aaf,d);
    float lit=1.-smoothstep(-.20,.78, dot(q,vec2(.10,-.20))/(d*.224+.0001));
    float linger=smoothstep(.07,.28,life)*(1.-smoothstep(.67,.95,life))*stable;
    return vec3(core*.56,ring*(.34+.66*lit),core*lit)*linger;
}
vec2 coldDrops(vec3 p){
    // Deterministic beads on the authored surface, not screen-space pixels.
    // Derivative AA fades sub-pixel beads rather than sparkling at a distance.
    p-=vec3(-3.53,1.410,4.22);
    vec2 uvCold=vec2(p.x+.72*p.z,p.y)*79.;
    vec2 cell=floor(uvCold);
    float h=fract(sin(dot(cell,vec2(124.13,71.81)))*39.37);
    vec2 xy=(fract(uvCold)-.5)-.36*(vec2(h,fract(h*7.371))-.5);
    xy.x*=1.28;
    float d=length(xy),size=.071+.057*h;
    float aa=min(.14,.68*length(fwidth(uvCold)));
    float aaFade=1.-smoothstep(.036,.13,aa);
    float trim=smoothstep(.011,.026,p.y);
    float bead=(1.-smoothstep(size,size+aa,d))*aaFade*trim;
    float glint=bead*(1.-smoothstep(.041,.085,length(xy-vec2(-.032,.037))));
    return vec2(bead,glint);
}
uniform mat4 bathKit204[7];
uniform vec4 bathHands258;

// Radial sections measured from the inner porcelain triangles of RoomFinal.
const float wcHeight258[8]=float[8](0.2680, 0.2900, 0.3130, 0.3330, 0.3520, 0.3740, 0.3950, 0.4120);
const float wcRadius258[256]=float[256](0.070254, 0.071437, 0.074778, 0.080165, 0.087034, 0.094248, 0.099506, 0.101318, 0.101074, 0.101309, 0.099489, 0.094229, 0.087018, 0.080159, 0.074771, 0.071436, 0.070254, 0.071425, 0.074683, 0.079966, 0.086701, 0.093720, 0.098810, 0.100524, 0.100259, 0.100515, 0.098793, 0.093700, 0.086685, 0.079955, 0.074676, 0.071425, 0.088844, 0.090647, 0.095620, 0.103751, 0.114606, 0.126770, 0.136725, 0.140927, 0.141000, 0.140927, 0.136725, 0.126770, 0.114606, 0.103751, 0.095620, 0.090647, 0.088844, 0.089896, 0.093358, 0.098978, 0.105999, 0.113225, 0.118174, 0.119500, 0.119000, 0.119500, 0.118174, 0.113225, 0.105999, 0.098978, 0.093358, 0.089896, 0.104687, 0.106860, 0.112763, 0.122406, 0.135098, 0.149149, 0.160460, 0.164997, 0.165015, 0.165036, 0.160482, 0.149236, 0.135169, 0.122420, 0.112781, 0.106864, 0.104683, 0.105806, 0.109521, 0.115615, 0.123139, 0.130525, 0.135282, 0.136319, 0.135574, 0.136322, 0.135309, 0.130573, 0.123223, 0.115655, 0.109560, 0.105812, 0.118459, 0.120961, 0.127687, 0.138642, 0.152970, 0.168670, 0.181099, 0.185955, 0.185897, 0.185985, 0.181119, 0.168738, 0.153022, 0.138653, 0.127701, 0.120965, 0.118455, 0.119641, 0.123591, 0.130084, 0.138044, 0.145543, 0.150138, 0.150906, 0.149985, 0.150908, 0.150188, 0.145609, 0.138105, 0.130132, 0.123622, 0.119643, 0.131543, 0.134358, 0.141864, 0.154067, 0.169950, 0.187215, 0.200708, 0.205865, 0.205735, 0.205872, 0.200723, 0.187231, 0.169962, 0.154075, 0.141867, 0.134359, 0.131542, 0.132749, 0.136956, 0.143830, 0.152223, 0.159810, 0.164250, 0.164733, 0.163677, 0.164737, 0.164262, 0.159826, 0.152238, 0.143841, 0.136964, 0.132752, 0.141021, 0.144000, 0.152001, 0.164988, 0.182001, 0.200540, 0.215100, 0.220742, 0.220615, 0.220714, 0.215091, 0.200476, 0.181952, 0.164980, 0.151990, 0.143998, 0.141024, 0.142436, 0.147166, 0.154890, 0.164337, 0.173178, 0.178533, 0.179361, 0.178257, 0.179360, 0.178500, 0.173119, 0.164300, 0.154844, 0.147136, 0.142434, 0.148042, 0.151101, 0.159418, 0.172924, 0.190725, 0.210265, 0.225841, 0.231980, 0.231923, 0.231977, 0.225834, 0.210258, 0.190720, 0.172920, 0.159417, 0.151101, 0.148043, 0.149656, 0.154983, 0.163630, 0.174299, 0.184707, 0.191372, 0.192784, 0.191718, 0.192782, 0.191367, 0.184700, 0.174292, 0.163625, 0.154979, 0.149655, 0.161114, 0.164283, 0.173059, 0.187047, 0.205497, 0.225284, 0.240662, 0.246459, 0.246000, 0.246461, 0.240665, 0.225287, 0.205500, 0.187049, 0.173060, 0.164284, 0.161114, 0.163108, 0.169488, 0.179580, 0.191960, 0.204379, 0.212482, 0.214340, 0.213294, 0.214341, 0.212483, 0.204380, 0.191963, 0.179580, 0.169490, 0.163109);
float wcRim258(float y,float a){
    float u=fract(a*.159154943+1.)*32.;
    int i=int(floor(u));int j=(i+1)%32;
    int k=0;
    for(int z=1;z<7;++z) if(y>=wcHeight258[z]) k=z;
    float w=clamp((y-wcHeight258[k])/(wcHeight258[k+1]-wcHeight258[k]),0.,1.);
    return mix(mix(wcRadius258[k*32+i],wcRadius258[k*32+j],fract(u)),
               mix(wcRadius258[(k+1)*32+i],wcRadius258[(k+1)*32+j],fract(u)),w);
}

void main(){
    if(shadowPass!=0){ result=vec4(0.); return; }
    if(cardRadius>0.){
        vec2 halfSize=cardViewport.zw*.5;
        vec2 q=abs(gl_FragCoord.xy-cardViewport.xy-halfSize)-halfSize+cardRadius;
        if(length(max(q,vec2(0.)))>cardRadius) discard;
    }
    if(assembly==153){
        if(uv.x>=9.){
            float r=length((vec2(mod(uv.x-10.,2.),uv.y)-.5)*2.);
            if(r>1.)discard;
            float opacity=clamp(floor((uv.x-10.)*.5)/7.,.08,1.);
            float a=(1.-smoothstep(.30,1.,r))*.38*opacity;
            result=vec4(mix(vec3(.48,.67,.73),vec3(.88,.96,1.),pow(1.-r,2.)),a);
            return;
        }
        float f=abs(dot(normalize(N),normalize(eye-world)));
        float ripple=.5+.5*sin(world.y*364.+roomTime*25.+uv.x*8.);
        float a=bathAccess192.z*(.15+.27*pow(1.-f,2.)+.10*ripple);
        result=vec4(mix(vec3(.30,.57,.66),vec3(.79,.94,1.),.25+.48*ripple),a);
        return;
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
    if(assembly==109){
        float v=clamp(fract(uv.y)/.95,0.,1.),lane=floor(uv.y);
        float fold=.070*sin(v*12.+lane*2.-roomTime*2.2);
        float core=1.-smoothstep(.07,.47,abs(uv.x-.5+fold));
        float cloud=.58+.23*sin(v*21.+lane*1.77-roomTime*2.6);
        float shape=smoothstep(.01,.15,v)*(1.-smoothstep(.45,.99,v));
        float alpha=min(.092,core*cloud*shape*coldFog.x*.145);
        result=vec4(mix(vec3(.49,.60,.69),vec3(.75,.84,.88),clamp(roomPower(world),0.,1.))*alpha,alpha);
        return;
    }
    if(assembly==101){
        float lane=floor(uv.y),v=clamp(fract(uv.y)/.95,0.,1.);
        float heat=lane<3.?kitchenCook.y:lane<4.?kitchenVapor.x:lane<5.?kitchenBowlVapor.w:kitchenDishVapor.w;
        float hood=clamp(pantry.z,0.,1.);
        float age=lane<3.?1.+.36*hood:1.;
        // Soft ribbon with two drifting scales. No extra textures, shadow
        // draw, particles, render passes, or world-space noise.
        float fold=.076*sin(6.4*v-roomTime*.94+lane*1.83)*v;
        float core=1.-smoothstep(.025,.495,abs(uv.x-.5+fold));
        float flow=roomTime*(2.82+.65*age);
        float cloud=.59+.27*sin(v*23.-flow+lane*1.63)+.13*sin(v*11.-flow*.61-lane*.61);
        float shape=smoothstep(.014,.105,v)*(1.-smoothstep(.47,.99,v));
        if(lane<3.)shape*=1.-.33*hood*smoothstep(.46,.96,v);
        // Soft silver-grey vapor reads across the softly lit kitchen and
        // against near-white backsplash without becoming a white ribbon.
        float alpha=clamp((lane<3.? .226:.205)*heat*core*cloud*shape,0.,.165);
        vec3 cool=vec3(.53,.63,.70),warm=vec3(.69,.75,.75);
        result=vec4(mix(cool,warm,clamp(max(skyLevel(),roomPower(world)),0.,1.))*alpha,alpha);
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
    if(assembly==0 && abs(uv.y-236.)<.01 && world.y>.262 && world.y<.318
       && world.x>5.02 && world.x<5.28 && world.z>4.93 && world.z<5.30){
        vec2 d=world.xz-vec2(5.148,5.091);
        float radius=length(d);
        float rfrac=clamp(uv.x,0.,1.);
        float az=atan(d.y,d.x+1.e-6);
        float current=toiletFlow258.y;
        float pulses=radius*112.+1.8*az+roomTime*14.;
        float weak=dot(d,vec2(94.,33.))-roomTime*2.2;
        vec2 slope=vec2(.007,.0025)*cos(weak)
            +current*.105*cos(pulses)*d/max(radius,.018)*(1.-rfrac);
        vec3 surf=normalize(vec3(-slope.x,1.,-slope.y));
        vec3 refView=refract(-view,surf,1./1.333);
        float level=clamp(toilet202.z,0.,1.);
        float depth=(.017+.044*level)*(1.-.77*pow(rfrac,2.6));
        // Optical projection through that water column onto the same ivory porcelain;
        // only the narrow trap throat absorbs appreciable light, never a large dark blob.
        vec2 bottom=d+refView.xz*depth/max(-refView.y,.47);
        float drain=length((bottom-vec2(.001,-.017))/vec2(.021,.027));
        float throat=1.-smoothstep(.48,1.10,drain);
        float slopeLight=clamp(.79+.18*rfrac+dot(bottom,vec2(.43,-.38)),.71,1.);
        vec3 ceramic=vec3(.74,.753,.774)*slopeLight;
        vec3 soaked=mix(ceramic,vec3(.58,.623,.664),depth*1.03);
        soaked*=1.-.33*throat;
        float fres= .0204+.9796*pow(1.-clamp(dot(surf,view),0.,1.),5.);
        vec3 lightDir=normalize(vec3(5.218,2.69,5.84)-world);
        float glossy=pow(max(dot(surf,normalize(view+lightDir)),0.),91.);
        float meniscus=smoothstep(.917,.985,rfrac)*(1.-.23*smoothstep(.998,1.,rfrac));
        float travelling=pow(.5+.5*cos(pulses),5.)*current*(.25+.75*rfrac);
        float light=.17+.20*day+.33*ceiling;
        vec3 roomReflection=mix(vec3(.44,.49,.56),vec3(.86,.87,.81),clamp(.6*day+.45*ceiling,0.,1.));
        vec3 field=mix(soaked,roomReflection,min(.72,fres))*light;
        field+=vec3(.80,.89,.97)*(glossy*(.037*day+.125*ceiling)
            +meniscus*(.016+.026*ceiling)+travelling*(.019+.051*ceiling));
        result=vec4(clamp(field,0.,1.),1.);return;
    }

    float cavityDark105=(assembly==103 || assembly==98 || assembly==99)?1.-clamp(max(day,roomPower(world)),0.,1.):0.;
    float doorLed105=assembly==103?doorSpill105(world)*(.20+.80*cavityDark105):0.;
    if(assembly==86 && kind==0 && abs(localPoint.x+3.210)<.0003 &&
        abs(localPoint.y-.775)<.037 && abs(localPoint.z-7.447)<.086 &&
        all(equal(ivec3(floor(tint*255.+.5)),ivec3(24,43,55)))){
        result=vec4(oven79Screen(uv,view,n),1.);
        return;
    }
    float curtainFacing=dot(n,view);
    // 0 keeps the accepted cloth. Only the actual fabric surface reads the
    // two style IDs; rings, valances and oak rails use their original materials.
    int curtainFabric=0;
    if((kind==3 || kind==6) && (assembly==4 || assembly==5 || assembly==82)){
        vec4 chosen=accents[63];
        curtainFabric=int((assembly==82?chosen.y:chosen.x)+.5);
    }
    if(curtainFacing<0.) n=-n;
    // A thin two-sided cloth ridge has a soft grazing transition, not an abrupt normal flip.
    if(kind==3 && (assembly==4 || assembly==5 || assembly==82))
        n=normalize(mix(view,n,smoothstep(.025,.19,abs(curtainFacing))));
    if(assembly==96){
        const float pi=3.14159265359;
        const float tau=6.28318530718;
        float light=clamp(.18+ceiling*.53+day*.12,0.,1.);
        vec3 spray=mix(vec3(.44,.58,.70),vec3(.85,.93,.98),light);
        spray*=mix(vec3(.91,.97,1.06),vec3(1.035,.982,.925),bathGlass258.w);
        float strength=mix(.54,1.06,bathWater49.y);
        bool hand49=bathWater49.x>.5;
        float pressure258=smoothstep(.44,1.,bathWater49.y);
        float gauge=mix(.53,1.12,pressure258)*(hand49?1.26:.83);
        float a;
        if(uv.y>1.5){
            vec2 c=vec2(uv.x,(uv.y-2.)*2.);
            float r=length(c);
            float aa=clamp(fwidth(r),.015,1.25);
            float cov=1.-smoothstep(.35-aa*.32,.67+aa*.48,r);
            // Keep the small beads understated; their animation is confined to the floor.
            a=(.37+.25*light)*cov*tint.r*min(1.,1./max(aa*aa,1.));
        }else{
            float s=clamp(uv.y,0.,1.);
            float pixel=clamp(.53*fwidth(uv.x),.001,2.);
            float halfLine=mix(.34,.22,smoothstep(.13,.98,s))*gauge;
            // Exact box-filter integral of the current subpixel streak cross section.
            float cov=max(0.,min(uv.x+pixel,halfLine)-max(uv.x-pixel,-halfLine))/(2.*pixel);
            float drop=max(0.,mix(2.182,1.609,step(.5,bathWater49.x))-world.y);
            float fall=(sqrt(1.44+19.62*drop)-1.2)/9.81;
            float seed=fract(sin(dot(localPoint.xz,vec2(178.28,519.42)))*8571.47);
            float phase=(fall-roomTime)*(5.4+2.2*seed)+seed*11.;
            float cycles=clamp(fwidth(phase),.001,1.);
            float filter=sin(pi*cycles)/(pi*cycles);
            // Separate moving clusters. The low-pass integral restores
            // mass at player distance without turning them into white rods.
            float breakup=smoothstep(hand49?.50:.24,hand49?.95:.77,s);
            float group=.5+.5*cos(tau*phase)*filter;
            float coarse=.5+.5*cos(tau*(phase*.41+seed*3.))*filter;
            float beads=mix(.20,1.,smoothstep(.25,.70,group))*(.64+.36*coarse);
            float density=mix(smoothstep(.08,.72,seed),1.,pressure258);
            float shimmer=mix(.86,beads,breakup*(hand49?.63:.98));
            shimmer*=mix(.72,1.10,smoothstep(.08,.94,seed))*mix(.48,1.,density);
            float reach=1.-smoothstep(bathWater49.z,max(bathWater49.z+.072,.073),s);
            float taper=1.-.87*smoothstep(.955,1.001,s);
            a=(.40+.26*light)*cov*shimmer*reach*taper*smoothstep(.001,.23,bathWater49.z);
        }
        a*=strength;
        result=vec4(spray*a,a);return;
    }
    if(assembly==103 && abs(uv.x+15.)<.01){
        float h=clamp(uv.y,0.,1.);
        float r=length(localPoint.xz-vec2(-3.53,4.230));
        float feather=1.-smoothstep(.002,.019,r);
        float shape=smoothstep(0.,.13,h)*(1.-smoothstep(.37,1.,h));
        float swish=.76+.24*sin(h*11.+roomTime*8.);
        float a=opacity*feather*shape*swish*.22;
        result=vec4(vec3(.69,.79,.83)*a,a);return;
    }
    if(assembly==77){result=bathSurface(n,view);return;}
    vec3 color=tint;
    if(foodArtId>=0 && foodArtId<=26){
        vec2 fTile=vec2(float(foodArtId%6),float(foodArtId/6));
        // 24 px extruded edge gutter; source artwork is top-left, GLB visual V is bottom-up.
        vec2 fLocal=clamp(vec2(uv.x,1.-uv.y),0.,1.);
        vec2 fPixel=fTile*512.+24.5+fLocal*463.;
        color=texture(food107Atlas,fPixel/vec2(3072.,2560.)).rgb;
        if(assembly==108 && foodArtId>=4 && foodArtId<=6){
            // Colour-coded folded seam, indexed by package rather than drawer position.
            vec3 trim=foodArtId==4?vec3(.25,.68,.76):foodArtId==5?vec3(.79,.12,.30):vec3(.12,.52,.29);
            float seam=min(fLocal.y,1.-fLocal.y);
            color=mix(color,trim,.90*(1.-smoothstep(.046,.066,seam)));
        }
    }
    if(assembly==103 && uv.x>.5 && uv.x<14.5 && kind!=28){
        int item=int(uv.x+.5)-1;
        vec3 q=localPoint-vec3(-3.53,1.410,4.22);
        bool can=item<4 || item>=9;
        bool flatBottle=item==5 || item==6;
        bool monster102=item==0 || item==1 || item==2 || item==9 || item==10;
        bool can103=can;
        float bottom=can103?(item==3?.0057:(item==11||item==13)?.0071:item==12?.0061:.0077):item==4?.0301:item==5?.0311:item==6?.0191:item==8?.0981:.0761;
        float top=can103?(item==3?.1056:(item==11||item==13)?.1310:item==12?.1124:.1418):item==4?.0819:item==5?.0808:item==6?.0896:item==8?.1339:.1109;
        float u=flatBottle?q.z*sign(q.x)/(item==5?.0408:.0486):atan(q.z,q.x)/6.2831853;
        bool rearFlat=flatBottle && q.x<-.020 && abs(uv.y-.77)<.02;
        bool frontPrint=abs(uv.y-.83)<.02 && (!flatBottle || q.x>.020);
        if(q.y>bottom && q.y<top && (!can103 || kind==49) && abs(u)<.501 && (can || (gl_FrontFacing && (frontPrint || rearFlat)))){
            vec2 tile=vec2(float(item%4),float(item/4));
            vec2 st=clamp(vec2(.5-u*(item==7||item==8||item==4?.89:1.),clamp(.5+((top-q.y)/(top-bottom)-.5)*(item==7||item==8?.37:item==4?.7:1.),.055,.945)),.012,.988);
            if(can103)st.y=mix(.012,.988,clamp((top-q.y)/(top-bottom),0.,1.));
            if(flatBottle)st.x=rearFlat?mix(.758,.990,st.x):mix(.010,.720,st.x);
            vec2 gx=dFdx(st),gy=dFdy(st);
            if(!flatBottle){
                float ux=dFdx(u),uy=dFdy(u);
                ux-=round(ux);uy-=round(uy);
                float wrapScale=(item==7||item==8||item==4)?.89:1.;
                gx.x=-ux*wrapScale;gy.x=-uy*wrapScale;
            }
            color=textureGrad(drinkLabels,(tile+st)/vec2(4.,4.),gx/vec2(4.),gy/vec2(4.)).rgb;
        }
    }
    if(assembly==102 && abs(uv.x-67.115)<.001){
        color=vec3(.96,.91,.79);
    }
    if(assembly==102 && uv.x>89.305 && uv.x<89.375){
        float k=floor((uv.x-89.30)*100.+.5);
        color=k<1.5?vec3(.32,.14,.07):k<3.5?vec3(.75,.49,.31):
            k<5.5?vec3(.79,.43,.50):k<6.5?vec3(.92,.80,.59):vec3(.96,.66,.30);
    }
    if(assembly==102 && abs(uv.x-64.)<.001 && abs(localPoint.y-1.056)<.0002){
        color=latteFoam(localPoint.xz,surfaceTilt);
    }
    // Slip-dipped stoneware, fixed to the cup even while the player tilts it.
    if(assembly==102 && abs(uv.x-62.)<.01 && kind==49){
        float h=localPoint.y-.969;
        float aa=max(.0006,fwidth(h));
        float glaze=1.-smoothstep(.024-aa,.024+aa,h);
        float stripe=1.-smoothstep(.0012,.0012+aa,abs(h-.030));
        float lip=smoothstep(.097-aa,.097+aa,h);
        color=mix(color,vec3(.14,.36,.38),max(glaze,lip*.86));
        color=mix(color,vec3(.74,.46,.19),stripe*.9);
        if(cameraClose98(world,eye)){
            vec2 stone=vec2(localPoint.x+localPoint.z,h)*330.;
            float grain=rainHash(floor(stone));
            color*=1.-.24*step(.94,grain)*(1.-smoothstep(.07,.33,length(fract(stone)-.5)));
        }
    }
    if(assembly==102 && abs(uv.x-44.)<.01 && cameraClose98(world,eye)){
        vec2 q=localPoint.xz-vec2(-3.630,7.30);
        float rim=smoothstep(.067,.088,length(q));
        float done=fryState.w>.5?1.:smoothstep(2.6,7.7,fryState.y);
        float fleck=rainHash(floor(q*145.));
        color*=mix(vec3(1.),vec3(.99,.78,.57),done*clamp(.62*rim+.24*fleck,0.,1.));
    }
    if((assembly==6 || assembly==94) && kind==0 && localPoint.x>1.98 && localPoint.x<2.22 && localPoint.z>.65 && localPoint.z<2.69){
        float grain=sin(localPoint.z*348.+1.2*sin(localPoint.y*13.))+0.6*sin(localPoint.z*589.+localPoint.y*7.);
        color*=1.+.012*grain*(1.-smoothstep(.003,.013,fwidth(localPoint.z)));
    }
    float alpha=1.;
    vec3 reflected=reflect(-view,n);
    float grazing=1.-clamp(dot(n,view),0.,1.);
    float dusk=1.-abs(2.*day-1.);
    float adaptation=1.-smoothstep(.08,1.04,windowLight+.89*ceiling+.26*lamp+.21*roomStrip.w);
    // The two authored diffusers (lit.ffefca) belong to the task switch,
    // not the room circuit. Other cabinet/counter lenses remain unchanged.
    if(assembly==86 && kind==55 && localPoint.x> -3.518 && localPoint.x< -3.482
        && localPoint.y>1.693 && localPoint.y<1.702 && localPoint.z>7.192 && localPoint.z<7.702){
        vec3 glass=vec3(.25,.234,.206)*(.22+.47*roomPower(world)+.31*skyLevel());
        result=vec4(mix(glass,vec3(1.18,1.04,.81),hoodLamp100),1.);
        return;
    }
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
        // Matte TV: traced only at the existing TV material, no reflection
        // texture, render target or extra scene pass. Ray follows real camera.
        float sky=skyLevel();
        float g2=grazing*grazing;
        vec3 ambient=vec3(.014,.019,.029)
            + vec3(.010,.013,.018)*(1.-uv.y);
        vec3 returnLight=vec3(0.);
        // Softer at longer plane hits. Reuse the actual curtain seam/hem
        // equation from mainWindowShaft, separate from the glass plane.
        if(reflected.z>.055 && world.z<9.54){
            float rz=1./reflected.z;
            float tp=(9.74-world.z)*rz;
            float tc=(9.54-world.z)*rz;
            vec2 paneHit=world.xy+reflected.xy*tp;
            vec2 clothHit=world.xy+reflected.xy*tc;
            float blur=clamp(.040+.025*tp,.08,.27);
            float pane=transportRect(paneHit,vec2(1.23,1.44),vec2(2.18,1.19),blur);
            float bars=smoothstep(.017,.07+blur*.28,abs(abs(paneHit.x-1.23)-.75));
            float v=clamp((2.731-clothHit.y)/2.673,0.,1.);
            float gap=2.49-mix(.422+.213*v+.064*sin(v*6.2831853),2.508,hallCurtain);
            float cloth=transportRect(clothHit,vec2(1.23,1.38),vec2(2.49,1.35),blur)
                *smoothstep(-blur,blur,abs(clothHit.x-1.23)-gap);
            vec3 glassSky=mix(vec3(.016,.024,.041),
                daylightTint(vec3(.126,.168,.212),vec3(.153,.164,.191),vec3(.172,.132,.120)),sky);
            vec3 fabric=vec3(.044,.051,.063)*(.30+.52*sky+.20*zones.x);
            returnLight+=glassSky*pane*mix(.54,1.,bars)*(1.-cloth)+fabric*cloth;
        }
        if(zones.x>.001){
            // Existing two living-room pendant positions and circuit.
            returnLight+=zones.x*vec3(.080,.062,.042)*(
                fixtureGlint(n,view,loungeKey-world)+.62*fixtureGlint(n,view,loungeDoor-world));
        }
        if(reflected.x<-.055 && world.x>1.424){
            // Two soft projected lobes from the real Sofa GLB bounds
            // (x .089–1.424; y 0–1.214; z 5.712–9.188): near seat/arm,
            // then the narrower back. Blend as velvet silhouettes, not
            // hard intersecting proxy boxes or reflected player geometry.
            float rx=1./reflected.x;
            vec2 seatHit=world.yz+reflected.yz*((1.35-world.x)*rx);
            vec2 backHit=world.yz+reflected.yz*((.31-world.x)*rx);
            float seat=transportRect(seatHit,vec2(.43,7.45),vec2(.34,1.60),.13);
            float back=transportRect(backHit,vec2(.77,7.45),vec2(.34,1.61),.16);
            float sofa=max(.78*seat,back);
            returnLight=mix(returnLight,vec3(.014,.019,.026)*(.74+.40*sky+.28*zones.x),.68*sofa);
            ambient*=1.-.17*sofa;
        }
        // Restrict reflectance on bright picture areas. A single original
        // video fetch, unchanged channel order/UVs and no contrast overlay.
        if(tvOn){
            vec3 picture=tvColor(clamp(uv,vec2(.0008),vec2(.9992)));
            float luma=dot(picture,vec3(.2126,.7152,.0722));
            float dark=1.-smoothstep(.045,.36,luma);
            result=vec4(picture+min(returnLight*(.11+.19*g2)*dark,vec3(.024)),1.);
        }else{
            result=vec4(ambient+returnLight*(.54+.78*g2),1.);
        }
        return;
    }
    if(kind==7 || kind==8){
        float screenBrightness=kind==7?deskDisplay140.x:deskDisplay140.y;
        float clock=kind==7?deskDisplay140.z:deskDisplay140.w;
        if(clock>.5){
            int minuteOfDay=int(floor(mod(lights.z+24.,24.)*60.))%1440;
            vec2 p=(uv-vec2(.5))*vec2(7.2,-4.);
            float a=clamp(length(fwidth(p)),.007,.12);
            float b=oven79Digit(p-vec2(-1.55,0.),minuteOfDay/600,a);
            b=max(b,oven79Digit(p-vec2(-.58,0.),(minuteOfDay/60)%10,a));
            b=max(b,oven79Digit(p-vec2(.58,0.),(minuteOfDay%60)/10,a));
            b=max(b,oven79Digit(p-vec2(1.55,0.),minuteOfDay%10,a));
            float dots=1.-smoothstep(.063,.063+a,length(vec2(p.x,abs(p.y)-.23)));
            result=vec4((vec3(.021,.051,.062)+vec3(.58,.85,.76)*max(b,dots))*screenBrightness,1.);
            return;
        }
        bool desktop=(kind==7?osScreen.x:osScreen.y)>.5;
        bool pictureOn=(kind==7?activeScreen.x:activeScreen.y)>.5;
        if(desktop && uv.y>=676./720.){
            result=vec4(.067,.093,.132,1.);
            return;
        }
        if(desktop && !pictureOn){
            result=vec4(osWallpaper(uv,kind==7?0.:1.)*screenBrightness,1.);
            return;
        }
        if(pictureOn){
            vec3 picture=desktop?(kind==7?appColor(displayA,uv):appColor(displayB,uv)):
                (kind==7?texture(displayA,uv).rgb:texture(displayB,uv).rgb);
            float sideGlare=smoothstep(.40,.94,grazing);
            float windowGlare=windowImage(world,reflected,gap,.073);
            vec3 activeGlare=vec3(.13,.19,.24)*windowGlare*sideGlare*(.12+.44*day);
            float readable=screenBrightness;
            result=vec4(picture*readable+activeGlare,1.);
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
    }else if(assembly==103 && uv.x<=-23.9 && uv.x>=-28.1){
        // 104: dense colored liquid is a depth-writing internal volume, not
        // several unsorted transparent shells. No rear-face overlay through cola.
        int id=int(-uv.x+.5)-20;
        bool dense=id==6 || id==7 || id==8;
        bool clipped=opacity<-9.;
        float clipY=-opacity-10.;
        if(clipped && world.y>clipY)discard;
        if(dot(n,view)<0.) discard;
        vec3 drink=id==7?vec3(.155,.052,.018):id==8?vec3(.98,.60,.035):id==6?vec3(.17,.090,.033):vec3(.80,.90,.89);
        bool inside=world.x>-3.88 && world.x<-3.20 && world.y>1.30 && world.z>3.81+fridgeShiftZ && world.z<4.62+fridgeShiftZ;
        float led=inside?smoothstep(.025,.22,fridgeDoors.y):doorLed105*.72;
        float illum=clamp(.32+.40*roomPower(world)+.34*skyLevel()+.36*led,.15,1.20);
        float edge=pow(1.-clamp(dot(n,view),0.,1.),2.);
        float diffuse=.77+.23*max(dot(n,normalize(vec3(.57,.47,.64))),0.);
        float surface=smoothstep(.28,.95,n.y);
        vec3 liquid=drink*illum*diffuse*(1.+surface*.11)+vec3(.12,.14,.10)*edge*.12*illum;
        // Approximate side transmission through the shorter optical path,
        // amber at the cola edge, sunlit orange near the thin PET walls.
        if(dense){
            vec3 transmitted=id==7?vec3(.45,.145,.032):id==8?vec3(.98,.76,.12):vec3(.32,.20,.056);
            liquid=mix(liquid,transmitted*illum,pow(edge,.55)*.46);
            float liquidMeniscus=smoothstep(.52,.95,n.y);
            float line=clipped?(1.-smoothstep(.00023,.00115,abs(world.y-clipY))):0.;
            liquid+=transmitted*(liquidMeniscus*.055+line*.09)*illum;
        }
        // Clear tonic and gin retain light transmission via the single visible
        // liquid surface; dense beverages use true opaque depth, not alpha.
        if(!dense && (uv.y<.999 || n.y<.2))discard; // no second hollow-looking clear wall/floor: retain the real free surface only
        float a=dense?1.:(.13+.065*surface+.07*edge);
        result=vec4(liquid*a,a);return;
    }else if(kind==28){
        float stripe=uv.x+.46*uv.y+.1*view.z;
        float highlight=(1.-smoothstep(.012,.036,abs(stripe-.59)))+
            .37*(1.-smoothstep(.034,.12,abs(stripe-.86)));
        alpha=.052+.09*grazing+.164*highlight;
        vec3 glassColor=color*(.28+.58*day+.21*ceiling)+vec3(.19)*highlight;
        // The original microwave door pane carries tag 1, unlike the
        // rotating dish (tag 2). localPoint is before the hinge rotation,
        // so tiny holes stay locked to the pane without any new geometry.
        if(assembly==107 && abs(uv.x-1.)<.01 && abs(localPoint.x+3.497)<.00015){
            vec2 grid=(localPoint.zy-vec2(4.584,1.148))*vec2(216.,216.);
            vec2 deriv=fwidth(grid);
            float footprint=max(deriv.x,deriv.y);
            // Blend to area-average transmission as individual holes
            // approach a pixel. Prevents a crawling/moir├й screen at oblique view.
            float aa=clamp(.56*footprint,.016,.24);
            float open=1.-smoothstep(.414-aa,.414+aa,length(fract(grid+.5)-.5));
            open=mix(open,.538,smoothstep(.36,.84,footprint));
            float gridAlpha=(1.-open)*(.86+.08*grazing);
            float glassAlpha=.118+.105*grazing;
            float a=gridAlpha+(1.-gridAlpha)*glassAlpha;
            vec3 smoked=vec3(.089,.113,.129)*(.55+.34*day+.20*ceiling);
            vec3 lint=vec3(.106,.127,.137)*grazing*grazing*.16;
            vec3 grate=vec3(.039,.052,.061)*(.52+.42*day+.22*ceiling);
            result=vec4(grate*gridAlpha+smoked*glassAlpha*(1.-gridAlpha)+lint,a);
            return;
        }
        // KITCHEN88 BOTTLE GLASS: bottle shells alone mark UV.y in [-2,-1].
        // The generic window-glass branch ignored fridge lamp and used near-zero
        // head-on coverage. Real thick bottle throats should meet the cap visibly.
        if(assembly==103 && uv.x>.5 && uv.x<14.5 && ((uv.y<=-.99 && uv.y>=-2.01)||(uv.y<=-3.99 && uv.y>=-5.01))){
            int id=int(uv.x+.5)-1;
            float h=localPoint.y-1.410;
            bool inner=uv.y<-3.9;
            // Internal vessel surfaces are required for real open mouths, but
            // they are not extra visible panes through the near glass wall.
            if(dot(n,view)<0. || (inner && (h<(id==4?.133:id==5?.127:id==6?.130:.166) || view.y<.24))) discard;
            float face=clamp(dot(n,view),0.,1.);
            float fresnel=.035+.965*pow(1.-face,5.);
            bool chilled=world.x>-3.90 && world.x<-3.24 && world.y>1.31 && world.z>3.82+fridgeShiftZ && world.z<4.63+fridgeShiftZ;
            float led=chilled?smoothstep(.025,.22,fridgeDoors.y):doorLed105*.72;
            float bottlePower=roomPower(world);
            float bottleSky=skyLevel();
            float energy=clamp(.18+.48*bottlePower+.38*bottleSky+.33*led,.12,1.2);
            vec3 r=reflect(-view,n);
            // Long highlight favored by a vertical rounded glass wall, and a
            // second smaller reflection from the actual kitchen light.
            float strip=pow(max(0.,dot(normalize(vec2(r.x,r.z)+vec2(.00001,0.)),normalize(vec2(.77,.64)))),36.)*(.58+.42*max(0.,1.-abs(r.y)));
            float pointLight=pow(max(0.,dot(r,normalize(vec3(-2.30,2.40,6.1)-world))),id==8?29.:62.);
            float heel=1.-smoothstep(.002,id==8?.013:.010,h);
            float shoulder=pow(max(0.,n.y),9.)*.10;
            vec3 cameraAcross=normalize(cross(vec3(0.,1.,0.),view)+vec3(.00001,0.,0.));
            float sideNormal=dot(n,cameraAcross);
            // Broad reflected cabinet/window panel and a narrower secondary
            // highlight: axial glass sheen, not a decal painted on the liquid.
            float panel=.46*exp(-pow((sideNormal-.53)*6.7,2.))+.70*exp(-pow((sideNormal+.70)*12.,2.));
            panel*=smoothstep(.06,.32,face)*(.64+.36*clamp(1.-abs(n.y),0.,1.));
            float spec=clamp((strip*.52+pointLight*.44+panel+shoulder)*energy,0.,.88);
            vec3 body=id==6?vec3(.047,.24,.095):id==5?vec3(.10,.45,.70):id==7?vec3(.35,.53,.43):vec3(.63,.72,.68);
            float transmission=id==6?.22:id==5?.17:id==7?.050:id==8?.075:.048;
            float a=clamp(transmission+fresnel*.30+heel*(id==8?.075:.15)+spec*.70,0.,.85);
            vec3 base=body*(.37+.50*energy);
            vec3 highlight=vec3(.91,.95,.91)*energy;
            vec3 rgb=mix(base,highlight,clamp(spec*2.0+fresnel*.23,0.,.97));
            // 106 optical coupling: treat filled glass/PET as one optical
            // envelope. The wall is not a separate transparent prop wrapped
            // around a visibly smaller solid insert. Use Snell's refraction
            // and absorption across the local liquid path; no scene copy.
            if(!inner){
                float fraction=sourceFill[id/4][id%4];
                if(fraction>.003){
                    bool held=abs(bevState.x-float(id+1))<.1;
                    vec3 q=localPoint-vec3(-3.53,1.410,4.22);
                    vec3 up=held?transpose(mat3(bevMatrix))*vec3(0.,1.,0.):vec3(0.,1.,0.);
                    bool exact=held && id==exactLiquidId127;
                    bool fixedLocalUp=!exact && id<7&&up.y<.54;
                    if(fixedLocalUp)up=vec3(0.,1.,0.);
                    if(exact)up=exactLiquidPlane127.xyz;
                    float plane=exact?exactLiquidPlane127.w:liquidPlane106(id,fraction,up,held);
                    float d=dot(q,up)-plane;
                    float aa=clamp(fwidth(d)*.75,.00035,.0025);
                    float wet=1.-smoothstep(-aa,aa,d);
                    // Rigid rotations commute with refraction. Compute the
                    // optical chord in world space and only transform the ray
                    // for the legacy fixed-local-up high-tilt fallback.
                    float ior=id==8?1.575:1.49;
                    vec3 ray=refract(-view,n,1./ior);
                    float radius=clamp(length(q.xz),.008,.032);
                    float chord=clamp(2.*radius*max(.14,-dot(ray,n)),.005,.064);
                    float rayUp=fixedLocalUp?bottleLocalDirection106(id,ray).y:ray.y;
                    float pathWet=wetRayFraction106(d,d+rayUp*chord);
                    float path=chord*pathWet;
                    float dryFoot=id==8?smoothstep(.0017,.0045,h):smoothstep(.0016,.0065,h);
                    float wallMask=smoothstep(.025,.23,face)*dryFoot;
                    // A ray can cross the liquid beyond the near wall, but
                    // preserve the visible air/liquid boundary on that wall.
                    float wetted=clamp(mix(wet,pathWet,.14)*wallMask,0.,1.);
                    bool dense=id>=6;
                    float illum=clamp(.32+.40*bottlePower+.34*bottleSky+.36*led,.15,1.20);
                    float diffuse=.77+.23*max(dot(n,normalize(vec3(.57,.47,.64))),0.);
                    vec3 liquidBase=id==7?vec3(.155,.052,.018):id==8?vec3(.98,.60,.035):id==6?vec3(.17,.09,.033):vec3(.78,.89,.88);
                    vec3 shortPath=id==7?vec3(.45,.145,.032):id==8?vec3(.98,.76,.12):id==6?vec3(.30,.20,.055):id==5?vec3(.25,.68,.83):vec3(.76,.86,.78);
                    if(dense){
                        vec3 sigma=id==7?vec3(36.,75.,140.):id==8?vec3(8.,24.,95.):vec3(42.,62.,105.);
                        vec3 transmissionBeer=exp(-sigma*path);
                        float opticalAbsorb=1.-dot(transmissionBeer,vec3(.2126,.7152,.0722));
                        float sideThrough=clamp(1.-path/.060,0.,1.);
                        vec3 liquidTone=mix(liquidBase*illum*diffuse,shortPath*illum,sideThrough*.37);
                        if(id==6)liquidTone=mix(liquidTone,vec3(.04,.16,.065)*illum,.28);
                        // Wet surface sits against interior glass; a compact
                        // clear Fresnel silhouette remains, no broad air gap.
                        float wetAlpha=clamp(.87+.085*opticalAbsorb,0.,.96);
                        float reflectedMix=clamp(spec*(id==8?.62:id==6?.66:.81)+fresnel*.14,0.,id==8?.52:id==6?.59:.69);
                        vec3 wetRgb=mix(liquidTone,highlight,reflectedMix);
                        rgb=mix(rgb,wetRgb,wetted);
                        a=mix(a,max(a,wetAlpha),wetted);
                    }else{
                        // Clear beverages: transmission remains high but the
                        // wet glass/dry glass index difference is visible.
                        vec3 throughColor=id==5?vec3(.18,.51,.68):vec3(.56,.67,.64);
                        vec3 wetRgb=mix(throughColor*(.45+.48*illum),highlight,clamp(spec*1.4+fresnel*.2,0.,.91));
                        rgb=mix(rgb,wetRgb,wetted*.72);
                        a=mix(a,max(a,id==5?.27:.19),wetted*.85);
                    }
                    // Meniscus on inner wall: narrow dark refracted lip and
                    // bright upper film, antialiased in real millimeters.
                    // Remains visible for clear tonic/gin at side-view levels.
                    float visibleLine=wallMask*smoothstep(.003,.028,fraction);
                    float darkLine=(1.-smoothstep(.00022,.00068+aa,abs(d+.00042)))*visibleLine;
                    float lightLine=(1.-smoothstep(.00015,.00046+aa,abs(d-.00036)))*visibleLine;
                    vec3 lipDark=dense?liquidBase*illum*.60:vec3(.23,.32,.35)*energy;
                    rgb=mix(rgb,lipDark,darkLine*(dense?.38:.68));
                    rgb=mix(rgb,highlight,lightLine*(dense?.43:.68));
                    a=clamp(max(a,(dense?.32:.54)*darkLine+(dense?.31:.48)*lightLine),0.,.98);
                }
            }
            // Thick stepped throat and the molded neck/tamper finish have
            // real material even in darkness. The refrigerator's scattered
            // LED reflection makes that transparent structure readable so the
            // attached closure never looks like a floating cap.
            const float shoulderStart[5]=float[5](.120,.118,.122,.153,.159);
            if(!inner && doorLed105>.005 && cavityDark105>0. && h>shoulderStart[id-4]-.002){
                float neck=smoothstep(shoulderStart[id-4]-.002,shoulderStart[id-4]+.004,h);
                float lowLight=cavityDark105*doorLed105;
                float clearEdge=pow(1.-face,.62);
                float visibleNeck=neck*lowLight;
                vec3 neckReflection=mix(body*.62,vec3(.62,.73,.70),.67+clearEdge*.22);
                rgb=mix(rgb,neckReflection,visibleNeck*(.58+.22*clearEdge));
                a=max(a,visibleNeck*(.24+.18*clearEdge));
            }
            if(cookFx98 && opacity>.01 && dot(eye-world,eye-world)<.85*.85){
                vec2 bead=coldDrops(localPoint);
                a=clamp(a+bead.x*opacity*.045+bead.y*opacity*.10,0.,.98);
                rgb=mix(rgb,highlight,bead.y*opacity*.38);
            }
            result=vec4(rgb*a,a);return;
        }
        if(assembly==86 && uv.y<=-.99 && uv.y>=-2.01){
            float height=clamp(-uv.y-1.,0.,1.);
            float thick=smoothstep(.62,.95,height);
            float rim=pow(1.-clamp(abs(dot(n,view)),0.,1.),1.5);
            bool chilled=world.x>-3.90 && world.x<-3.24 && world.y>1.31 &&
                         world.z>3.82+fridgeShiftZ && world.z<4.63+fridgeShiftZ;
            float led=chilled?smoothstep(.025,.22,fridgeDoors.y):0.;
            float side=pow(max(0.,dot(n,normalize(vec3(.5,.17,.83)))),13.);
            vec3 body=mix(color,vec3(.27,.40,.43),assembly==103?.15:.28);
            glassColor=body*(.49+.22*day+.37*led)+vec3(.41,.50,.53)*(side*.45+rim*.23);
            alpha=clamp(.114+.216*thick+(.207+.04*led)*rim+.08*side,0.,.67);
        }
        // KITCHEN98 GLASS PARTS: original blender jar and highball shell; a
        // thin glass wall and heavier rim/base read against the pale counter.
        bool blenderJug=assembly==106 && abs(uv.x-8.)<.10;
        bool highballShell=assembly==103 && abs(uv.y+3.)<.08;
        if(blenderJug || highballShell){
            float h=localPoint.y-(blenderJug?1.037:1.410);
            float lip=smoothstep(blenderJug?.150:.108,blenderJug?.158:.120,h);
            float heel=1.-smoothstep(.004,blenderJug?.020:.019,h);
            vec3 eyeNormal=dot(n,view)<0.?-n:n;
            float rim=pow(1.-clamp(dot(eyeNormal,view),0.,1.),1.52);
            float glint=pow(max(0.,dot(eyeNormal,normalize(vec3(.66,.21,.70)))),14.);
            float interior=blenderJug?.102:.086;
            alpha=clamp(interior+.234*rim+.19*lip+.164*heel+.061*glint,0.,.54);
            vec3 body=mix(color,vec3(.25,.44,.43),.40);
            glassColor=body*(.59+.32*day+.17*ceiling)+vec3(.37,.46,.45)*(glint*.56+rim*.18+lip*.15);
        }
        // Highball alone: water-clear wall, distinct lip, no green emissive-looking cylinder.
        // The Blender glass shell uses the original branch above, unchanged.
        if(highballShell && abs(uv.x)<.08){
            float h=localPoint.y-1.410;
            float crown=smoothstep(.108,.123,h);
            float heel=1.-smoothstep(.004,.013,h);
            vec3 outward=dot(n,view)<0.?-n:n;
            float fresnel=pow(1.-clamp(dot(outward,view),0.,1.),2.35);
            float edge=pow(max(0.,dot(outward,normalize(vec3(.66,.21,.70)))),20.);
            float sheen=(.42+.32*day+.26*ceiling);
            glassColor=vec3(.48,.53,.57)*sheen+vec3(.48,.52,.56)*(.33*crown+.36*edge+.25*fresnel);
            alpha=clamp(.049+.246*fresnel+.186*crown+.147*heel+.071*edge,0.,.52);
        }
        if(assembly==103 && abs(uv.x+15.)<.25 && barMix.z>.003){
            float side=1.-clamp(abs(dot(n,view)),0.,1.);
            glassColor*=mix(vec3(1.),vec3(.65,.81,.86),side);
            alpha=min(.91,alpha+side*.19);
        }
        bool exteriorPane=(assembly==26 || assembly==27 || (abs(localPoint.z-9.752)<.012 && localPoint.x>-.99 && localPoint.x<3.45));
        if(weatherRain>.001 && exteriorPane){
            vec2 pane=vec2(assembly==26 || assembly==27?localPoint.z:localPoint.x,localPoint.y);
            vec2 wet=paneRain(pane);
            alpha=clamp(alpha+weatherRain*wet.x*.25,0.,.76);
            glassColor+=weatherRain*wet.y*mix(vec3(.25,.35,.49),vec3(.62,.72,.79),skyLevel());
        }
        if(assembly==103 && opacity>.004){
            vec2 drop=coldDrops(localPoint);
            alpha=min(.58,alpha+opacity*drop.x*.105);
            glassColor+=opacity*drop.y*vec3(.19,.24,.27);
        }else if(assembly==103 && opacity<-.004 && localPoint.y>1.4995){
            // Clinging fizz breaks into expanding rings only on the live free
            // surface; an empty or noncarbonated mix produces no speckles.
            vec2 st=(localPoint.xz-vec2(-3.53,4.22))/.0311;
            float foam=0.;
            for(int j=0;j<3;j++){
                float jn=float(j);
                float life=fract(roomTime*(.95+.14*jn)+.341*jn);
                float beat=floor(roomTime*(.95+.14*jn)+.341*jn)+17.9*jn;
                vec2 at=vec2(fract(sin(beat*31.41)*39.32),fract(sin(beat*53.91)*23.67))-.5;
                float ring=abs(length(st-at*1.17)-mix(.017,.059,life));
                float aa=max(.010,.7*length(fwidth(st)));
                foam+=max(0.,1.-smoothstep(.007,.016+aa,ring))*(1.-smoothstep(.38,1.,life))/max(1.,aa*23.);
            }
            float bubble=clamp(foam,0.,1.)*clamp(-opacity,0.,1.);
            glassColor+=vec3(.42,.39,.29)*bubble*.59;
            alpha=min(.58,alpha+bubble*.14);
            if(cookFx98 && opacity<-.32 && cameraClose98(world,eye)){
                // A thin, broken collar survives only while freshly carbonated.
                // All work stays inside the existing liquid top surface.
                float r=length(st);
                float ring=1.-smoothstep(.022,.067,abs(r-.925));
                float froth=cookBubble98(st,.77*12.,roomTime*.43,.21).y;
                float live=smoothstep(.32,.85,-opacity);
                float lace=ring*live*(.16+.45*froth)*(1.-smoothstep(1.,1.75,length(eye-world)));
                glassColor+=vec3(.38,.35,.26)*lace;
                alpha=min(.59,alpha+lace*.095);
            }
        }
        if(cookFx98 && assembly==103 && uv.x< -10. && cameraClose98(world,eye)){
            if(uv.x> -12.5){
                vec3 a=abs(localPoint-vec3(-3.445,.383,4.438));
                float edge=pow(1.-abs(dot(n,view)),2.);
                float gleam=pow(max(0.,dot(reflect(-view,n),normalize(vec3(.55,.78,.29)))),14.);
                float sparkle=0.;
                if(uv.x< -11.5){
                    vec2 d=(localPoint.zy-vec2(4.453,.389))*105.;
                    float life=fract(roomTime*.49);
                    float flash=smoothstep(.02,.12,life)*(1.-smoothstep(.12,.33,life));
                    d.x+=.18*view.z;
                    sparkle=flash*(exp(-dot(d,d)*22.)+.72*exp(-abs(d.x*d.y)*68.-length(d)*2.6));
                }
                float key=.28+.46*ceiling+.26*day;
                glassColor=mix(glassColor,vec3(.56,.78,.84),.24);
                glassColor+=key*vec3(.74,.93,1.)*(.34*edge+.67*gleam+1.8*sparkle);
                alpha=clamp(alpha+.16+.16*edge+.38*sparkle,.15,.88);
            }else if(barMix.z>.01 && localPoint.y>1.499){
                vec2 st=(localPoint.xz-vec2(-3.529,4.221))/.031; // same point as stream impact in room.vert
                float radius=length(st);
                float wave=pow(.5+.5*cos(radius*30.-roomTime*21.),3.)*exp(-1.7*radius);
                glassColor+=vec3(.44,.59,.64)*barMix.z*wave*(1.-smoothstep(.25,1.,radius));
                alpha+=.067*barMix.z;
            }
        }
        float contact101=fridgeContact101(world,n,assembly,localPoint);
        // Premultiplied alpha darkens the background beneath transparent glass
        // without making the entire shelf opaque.
        if(contact101>.0001){
            glassColor=mix(glassColor,vec3(.22,.26,.30),contact101*.65);
            alpha=clamp(alpha+contact101*.27,0.,.82);
        }
        result=vec4(glassColor*alpha,alpha);
        return;
    }else if(kind==29){
        // Bias the weave off the vertical. Both components wrap by an even
        // number of mirrored tiles around the single-piece seat cover.
        vec2 weave=mat2(8.,2.,-1.,4.)*uv;
        float twill=line((weave.x+weave.y)*84.,.21)*line(weave.y*104.,.29);
        color*=(.986+.032*twill+.046*grazing)*mix(1.,linen(weave),.26);
        if(assembly==24 || assembly==25){
            float side=abs(fract(uv.x+.25)-.5);
            float band=abs(side-(.225+.038*sin(uv.y*3.12)));
            // Same cloth, with a narrow tone-on-tone join; do not paint a second contrasting welt.
            float px=fwidth(band);
            float aa=clamp(px,.0007,.0030);
            float stitch=(1.-smoothstep(.00055,.00110+aa,band))*(1.-smoothstep(.006,.022,px));
            float body=smoothstep(.035,.18,uv.y)*(1.-smoothstep(.89,.995,uv.y));
            color*=1.-.028*body*stitch;
        }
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
    bool galley=assembly==86 || assembly==87 || assembly==98 || assembly==99;
    bool bathFixture=assembly==0 && world.x>4. && world.z>4.59;
    vec4 floorMat=assembly>=88 && assembly<=91?floors[clamp(assembly-88,0,3)]:vec4(0.);
    bool wood=floorMat.w>0.?floorMat.w==1.:kind==1 || kind==46;
    bool blanket=kind==56 || kind==61;
    bool fabric=kind==3 || kind==4 || kind==6 || kind==12 || kind==24 || kind==29 || kind==48;
    if(floorMat.w>0.){
        color=floorFinish(floorMat,world.xz,assembly==89 && world.x>-.65);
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
    }else if(((assembly==4 || assembly==5) || assembly==82) && kind==3){
        // Sheathed heading tape, double-fold side edges and lower weight pocket.
        float topTape=1.-smoothstep(.018,.034,uv.y);
        float sideseam=1.-smoothstep(.0015,.0034,min(uv.x,1.-uv.x));
        float hemWeight=smoothstep(.951,.968,uv.y)*(1.-smoothstep(.987,.999,uv.y));
        color*=1.-.052*topTape-.069*sideseam-.047*hemWeight;
        { 
        float band=abs(uv.y-.939);
        float trim=1.-smoothstep(.0012,.0023,abs(band-.013));
        float thread=line(uv.x*62.,.29);
        color*=1.-.112*(1.-smoothstep(.011,.013,band));
        color=mix(color,vec3(.977,.838,.636),trim*(.48+.34*thread));
        }
    }else if(galley && kind==49){
        color*=.932+.077*valueOf(kitchenTile(vec2(1,0),uv));
    }else if(bathFixture && kind==49){
        vec2 glaze=vec2(localPoint.x+localPoint.z,localPoint.y+.35*localPoint.z);
        color*=.913+.105*valueOf(kitchenTile(vec2(1,0),glaze*2.7));
        // Only upward-facing interior enamel, never the outer apron, rim or tiles.
        if(world.y>.115 && world.y<.213 && n.y>.39){
            vec2 at=world.xz;
            vec2 a=(at-vec2(6.117,5.245))/vec2(.168,.151);
            vec2 b=(at-vec2(5.927,5.455))/vec2(.107,.103);
            vec2 c=(at-vec2(6.178,5.275))/vec2(.062,.082);
            vec3 r=vec3(length(a),length(b),length(c));
            float edge=1.-smoothstep(.72,1.,pow(dot(pow(abs((at-vec2(6.052,5.808))/vec2(.299,.777)),vec2(3.125)),vec2(1.)),.32));
            float dryVisibility=smoothstep(mix(.12,.43,water.x)-.003,mix(.12,.43,water.x)+.006,world.y);
            if(water.x<.001) dryVisibility=1.;
            float wet=dot((vec3(1.)-smoothstep(vec3(.40),vec3(1.),r)),bathWet204);
            wet=clamp(wet,0.,1.)*edge*dryVisibility;
            float glint=pow(max(0.,dot(reflect(-view,n),normalize(vec3(-.22,.88,.41)))),16.);
            float lace=.86+.14*sin(at.x*91.+5.*sin(at.y*67.));
            color=color*(1.-.078*wet*lace)+vec3(.054,.071,.083)*wet*glint;
        }
    }else if(assembly==92 && bedStyle!=0 && (kind==4 || (kind==3 && tint.r-tint.b>.25))){
        vec3 base=bedStyle==1?vec3(.32,.425,.543):vec3(.67,.793,.755);
        if(kind==4){
            float seam=max(line(uv.x*5.,.012),line(uv.y*6.,.013));
            color=base*(1.-.11*seam);
            color+=vec3(.08)*line((uv.x+uv.y)*176.,.09)*seam;
        }else color=mix(base,vec3(.91,.952,.92),.44);
    }else if(kind==4){
        color=tile(vec2(0,1),uv*vec2(2.4,2.86));
        if(assembly==92){
            float y=valueOf(color);
            color=mix(color,mix(vec3(.34,.215,.178),vec3(.99,.890,.746),y),.24);
        }
        vec2 seam=abs(fract(uv*vec2(5.,6.)+.5)-.5);
        float valley=min(seam.x,seam.y);
        color*=.91+.09*smoothstep(0.,.048,valley);
        float thread=1.-smoothstep(.004,.012,valley);
        color=mix(color,vec3(1.,.823,.68),.44*thread*line((uv.x+uv.y)*154.,.32));
    }else if(kind==6){
        float hem=1.-smoothstep(.021,.028,abs(uv.y-.928));
        color=mix(color,tile(vec2(0,1),uv*vec2(2.7,4.7)),.28+.5*hem);
        color*=.956+.066*cos(uv.x*50.2655+uv.y*.64);
        if(assembly==4 || assembly==5){
            // Oat linen with the original weaving and a restrained terracotta
            // border. Preserve the print signal rather than painting it flat.
            float sewn=abs(uv.y-.930);
            float threads=line(uv.x*43.,.16);
            float i=smoothstep(.23,.91,valueOf(color));
            vec3 oat=mix(vec3(.62,.515,.421),vec3(.92,.817,.666),i);
            vec3 border=mix(vec3(.57,.386,.31),vec3(.833,.648,.542),i);
            color=mix(oat,border,.70*hem);
            color*=.967+.055*cos(uv.x*50.26548+uv.y*.64);
            color*=1.-.083*(1.-smoothstep(.008,.013,sewn));
            color=mix(color,vec3(.76,.58,.45),.26*hem*threads);
        }else{
            color=mix(color,vec3(1.,.868,.639),.57*hem*line(uv.x*38.,.07));
        }
    }else if(kind==11){
        color=tile(vec2(1),uv);
    }else if(kind==12 && hall){
        color=loungeRug(localPoint.zx-vec2(7.45,2.196),tint);
    }else if(kind==12){
        vec2 p=(world.xz-vec2(-.2,.42))/vec2(3.2,2.43)+.5;
        color=bedroomRug(p);
        color=mix(color,vec3(.76,.489,.283),.25*(1.-abs(n.y)));
    }else if(kind==13){
        vec2 woven=uv*vec2(92.,120.);
        float threads=max(line(woven.x,.163),line(woven.y,.14));
        if(threads<.2 && max(fwidth(woven.x),fwidth(woven.y))<.8) discard;
        color*=.71+.48*threads+.083*cos(uv.x*25.13);
    }else if(blanket){
        float hood=kind==61 && float(assembly-70)==home.w?smoothstep(2.,3.,home.z):0.;
        vec2 hem=min(uv,1.-uv);
        vec2 scale=vec2(1.,kind==61?.31:1.54);
        vec2 d=hem*scale;
        float band=min(d.x,d.y);
        // Integrate the stitch width over the projected footprint before joining the edges.
        vec2 aa=max(.5*fwidth(uv)*scale,vec2(.00055));
        vec2 stitch=clamp((min(d+aa,vec2(.01445))-max(d-aa,vec2(.01155)))/(2.*aa),0.,1.);
        vec2 bindingAA=max(aa,vec2(.0015));
        vec2 binding=1.-clamp((d-.0195+bindingAA)/(2.*bindingAA),0.,1.);
        // Filter both thread directions before choosing which edge contributes at the corner.
        float join=smoothstep(-aa.x-aa.y,aa.x+aa.y,d.x-d.y);
        float stitches=mix(stitch.x*mix(.54,1.,line(uv.y*32.,.31)),
                           stitch.y*mix(.54,1.,line(uv.x*96.,.31)),join);
        vec2 weave=uv*vec2(4.2,kind==61?1.54:6.1);
        float texelSpan=.468*float(textureSize(finishes,0).x)*
            max(length(dFdx(weave)),length(dFdy(weave)));
        // Keep one weave instead of superimposing two frequencies. Fade the yarn
        // to its tile average when its period is smaller than a pixel footprint.
        color*=.9985+.32*(linen(weave)-.9315)*(1.-smoothstep(4.,14.,texelSpan));
        color*=1.-hood*(.19*smoothstep(.01,.13,hem.y)+.11*(1.-smoothstep(.0,.008,abs(band-.024))));
        color=mix(color,vec3(.99,.88,.68),.61*stitches+.13*max(binding.x,binding.y));
    }else if(kind==58){
        float ribbon=sin(7.*atan(n.z,n.x)+.46*sin(world.y*39.+roomTime*13.));
        color=mix(vec3(.409,.762,.846),color,.47+.51*smoothstep(.64,.79,ribbon));
        color+=vec3(.21)*smoothstep(.51,.68,grazing);
        if(assembly==78){
            float fall49=clamp((.745-world.y)/max(.322,.745-(.12+.31*water.x)),0.,1.);
            float waves49=pow(.5+.5*sin(roomTime*15.7-world.y*79.+3.*atan(n.z,n.x)),5.);
            color*=.98+.045*waves49+.075*smoothstep(.56,.99,fall49);
        }
    }else if(kind==59){
        vec2 d=localPoint.xz-vec2(6.052,5.808);
        float up=dot(n,normalize(vec3(-.44,1.,.28)));
        float crown=smoothstep(.003,.026,localPoint.y-.43);
        float band=.42*smoothstep(.42,.52,up)+.58*smoothstep(.78,.853,up);
        vec3 froth=mix(vec3(.543,.805,.841),vec3(.818,.897,.98),crown);
        color=mix(froth,vec3(1.,.989,.947),band*(.46+.54*crown));
        vec2 warp=.042*vec2(sin(d.y*42.+roomTime*.69),cos(d.x*53.-roomTime*.8));
        vec2 film=soapFilm(d*46.+warp)+.61*soapFilm(vec2(d.x+d.y,d.y-d.x)*72.-warp);
        if(bathAdditive258.w>1.5){
            float t=bathAdditive258.z;
            vec2 offset=world.xz-bathAdditive258.xy;
            float r=length(offset/vec2(.83,1.35))+.017*sin(offset.y*38.);
            float foamDose=smoothstep(.0,.65,t)*(1.-smoothstep(6.,10.,t))
                *(1.-smoothstep(.065+.011*t,.143+.020*t,r));
            color=mix(color,vec3(1.07,1.019,.905),.60*foamDose*(.73+.27*band));
            film+=vec2(0.03,.21)*foamDose;
        }
        if(bathFoamHand258.w>.5){
            vec2 stroke=world.xz-bathFoamHand258.xy;
            vec2 tip=vec2(.087,.018)*smoothstep(0.,.23,bathFoamHand258.z);
            float at=clamp(dot(stroke,tip)/max(dot(tip,tip),.00001),0.,1.);
            float r=length(stroke-tip*at);
            float fresh=1.-smoothstep(.18,.94,bathFoamHand258.z);
            color=mix(color,vec3(.479,.699,.752),.58*fresh*(1.-smoothstep(.018,.051,r)));
            film*=1.-.52*fresh*(1.-smoothstep(.022,.055,r));
        }
        color+=film.y*vec3(.28,.224,.182)-film.x*vec3(.089,.078,.031);
        if(tint.r>.99){
            float gleam=smoothstep(.895,.956,dot(reflected,normalize(vec3(-.6,.89,.26))));
            color=mix(vec3(.694,.846,.972),vec3(.998,.869,.96),grazing);
            color+=vec3(.41)*gleam+vec3(.14)*smoothstep(.49,.67,grazing);
        }
    }else if(kind==60){
        if(indirectMode==0){
        float wallY=world.y+reflected.y*(world.z-4.66)/max(.16,-reflected.z);
        float edge=length(vec2(world.x-4.881,world.y-clamp(world.y,1.553,1.69)));
        float stripe=world.x-4.881+.43*(world.y-1.62)+.092*view.x;
        color=mix(vec3(.46,.694,.727),vec3(.796,.865,.937),smoothstep(1.12,1.57,wallY));
        color+=vec3(.081,.069,.056)*(1.-smoothstep(.025,.132,abs(wallY-1.35)));
        color+=vec3(.122)*(1.-smoothstep(.026,.11,abs(stripe+.13)));
        color+=vec3(.076)*(1.-smoothstep(.011,.026,abs(stripe+.26)));
        color+=vec3(.145)*smoothstep(.318,.327,edge);
        }else{
        // Frosted silver reflects the tile/plaster boundary and actually open
        // hall doorway at view-correct positions, rather than painted stripes.
        float edge=length(vec2(world.x-4.881,world.y-clamp(world.y,1.553,1.69)));
        vec3 roomID=transportProbe(world,reflected,3,.072,ceiling,0.);
        color=clamp(vec3(.345,.471,.506)+roomID*vec3(.89,.93,.96),0.,1.);
        color+=vec3(.11,.12,.13)*smoothstep(.318,.327,edge);
        }
    }else if(kind==57){
        if(assembly==91){
            vec2 p=world.xz-vec2(4.06,4.66);
            vec2 st=p/vec2(.412,.378);
            vec2 ed=min(fract(st),1.-fract(st))*vec2(.412,.378);
            float dd=min(ed.x,ed.y);
            float aa=max(.00042,.48*max(fwidth(p.x),fwidth(p.y)));
            float grout=1.-smoothstep(max(0.,.0012-aa),.0012+aa,dd);
            color*=mix(vec3(1.),kitchenTile(vec2(0),p*1.62),.48);
            color*=.989+.022*fract(dot(floor(st),vec2(.373,.618)));
            color=mix(color,vec3(.725,.74,.698),.76*grout);
            // Only the authentic graded drain run. Do not wet the room or mat.
            vec2 A=vec2(5.584,6.307),B=vec2(5.441,6.493);
            vec2 d=B-A;float q=clamp(dot(world.xz-A,d)/dot(d,d),0.,1.);
            vec2 c=mix(A,B,q)+vec2(.012*sin(q*6.28),-.006*sin(q*8.2));
            float w=mix(.012,.046,smoothstep(.28,.95,q));
            float falloff=1.-smoothstep(w*.28,w,length(world.xz-c));
            float tail=smoothstep(.02,.16,q);
            float amount=clamp(max(.64*bathWet204.x,max(.48*bathWet204.y,.92*bathWet204.z)),0.,1.);
            float flow=falloff*tail*amount;
            float sheen=pow(max(dot(reflect(-view,n),normalize(vec3(-.20,.91,.31))),0.),20.);
            float thread=.65+.35*sin(q*42.+world.x*123.);
            color=color*(1.-flow*(.13+.045*thread))+vec3(.034,.046,.051)*sheen*flow;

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
        vec3 horizon=daylightTint(vec3(.76,.86,.94),vec3(.98,.73,.62),vec3(.99,.62,.42));
        vec3 zenith=daylightTint(vec3(.255,.55,.85),vec3(.38,.48,.70),vec3(.34,.40,.62));
        vec3 sky=mix(horizon,zenith,band);
        vec3 night=mix(vec3(.244,.294,.456),vec3(.057,.096,.23),band);
        color=mix(night,sky,skyLevel());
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
    }else if(kind==48 && assembly==75){
        // Keep a physical fabric scale across curved arms and cushion boxing.
        vec3 p=localPoint*3.1;
        vec3 px=dFdx(p), py=dFdy(p);
        float footprint2=max(dot(px,px),dot(py,py));
        if(footprint2<.105*.105){
            vec3 nn=n*n;
            vec3 weights=nn*nn;
            weights/=max(dot(weights,vec3(1.)),.001);
            float weave=dot(weights,vec3(linenGrad(p.zy,px.zy,py.zy),
                                         linenGrad(p.xz,px.xz,py.xz),
                                         linenGrad(p.xy,px.xy,py.xy)));
            float blend=.34*(1.-smoothstep(.025,.105,sqrt(footprint2)));
            color*=mix(1.,weave,blend);
        }
    }else if(kind==48){
        color*=.952+.068*linen(uv*4.);
    }
    if(fabric && kind!=29 && !(kind==48 && assembly==75)){
        // The weave stays attached to its rest pose when the seat or hem moves.
        vec2 yarn=vec2(localPoint.x+localPoint.z,localPoint.y+.53*localPoint.z);
        if(kind==4 || kind==6) yarn=uv*vec2(1.49,1.86);
        if(kind==12) yarn=world.xz;
        bool foldedLinen=assembly==92 && kind==3 && tint.r>.78 && tint.r<.86 && tint.g>.57 && tint.g<.64;
        if(foldedLinen) yarn=uv*vec2(1.52,.394);
        // The living curtains use stable vertical weave along the window, not along the depth of each pleat.
        if(assembly==82 && kind==3) yarn=uv*vec2(3.70,2.689)*.76;
        if((assembly==4 || assembly==5) && kind==3) yarn=uv*vec2(1.71,1.936)*.76;
        float weave=kind==48?.43:(kind==12 && !hall && !rugArtReady?.21:(foldedLinen?.17:.29));
        // The same mip-aware cloth fetch is reused for all three materials.
        // Coarse unequal yarns read as linen; short velvet nap hides the grid.
        if(curtainFabric==1){yarn*=vec2(.82,1.27);weave=.53;}
        else if(curtainFabric==2){yarn*=vec2(1.06,.67);weave=.11;}
        else if(curtainFabric==3){yarn*=vec2(1.31,1.17);weave=.38;}
        color*=mix(1.,linen(yarn*(kind==12?2.36:4.44)),weave);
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
        float over=skyLevel()*smoothstep(.43,4.7,distanceToGlass);
        vec3 outside=kind==15?color:color*mix(vec3(.26,.39,.69),daylightTint(vec3(.98,1.01,1.02),vec3(.97,.91,.92),vec3(1.06,.86,.74)),skyLevel());
        if(kind==19) outside=mix(color,vec3(.612,.803,.886),day*.86);
        if(kind!=15){
            float haze=smoothstep(9.,29.,-localPoint.x);
            outside=mix(outside,mix(vec3(.279,.319,.526),vec3(.925,.88,.81),day),haze*.22);
        }
        if(weatherRain>.001){
            float luminance=dot(outside,vec3(.2126,.7152,.0722));
            vec3 rainy=mix(outside,vec3(luminance)*vec3(.89,.96,1.08),.44);
            if(kind==15) rainy=mix(rainy,mix(vec3(.11,.15,.23),vec3(.58,.66,.72),skyLevel()),.55);
            outside=mix(outside,rainy,weatherRain*.67);
            outside=mix(outside,mix(vec3(.33,.45,.58),vec3(.82,.87,.90),skyLevel()),weatherRain*outsideRain(world)*.51);
            over*=1.-.7*weatherRain;
        }
        result=vec4(mix(outside,vec3(1.,.985,.954),over*(southStage?.15:.24)),1.);
        return;
    }

    // Lilac bounce in the unlit room preserves local colour in the shadows.
    // Warm bounce comes from the floor. The sky and strip stay directional.
    vec3 fill=mix(vec3(.135,.149,.192),vec3(.204,.238,.323),adaptation);
    fill*=.91+.135*n.y;
    if(indirectMode==0) fill+=vec3(.09,.048,.022)*max(-n.y,0.)*min(1.,windowLight+ceiling);

    // Local finish masks follow actual wet assemblies, not the whole room.
    // Preserve brushing in object space while the handset and flex hose actually move.
    bool movingBathMetal209=assembly==155 || assembly==156;
    vec3 craftPoint209=movingBathMetal209 ? localPoint:world;
    bool craftShower204=(craftPoint209.x>5.957 && craftPoint209.x<6.535 &&
        craftPoint209.z>5.044 && craftPoint209.z<5.570 && craftPoint209.y>.632 && craftPoint209.y<2.355)
        || assembly==156;
    bool craftBasinTap204=abs(world.x-4.881)<.073 && world.z>6.636 && world.z<6.892 && world.y>.885 && world.y<1.224;
    bool craftWaste204=(distance(world.xz,vec2(6.052,5.289))<.049 && world.y>.114 && world.y<.130)
        || (abs(world.x-6.052)<.052 && world.z>4.919 && world.z<4.962 && abs(world.y-.490)<.052)
        || (distance(world.xz,vec2(4.881,6.617))<.037 && world.y>.915 && world.y<.931);
    bool craftMetal204=(bathFixture || assembly==155 || assembly==156) && kind==2 && (craftShower204 || craftBasinTap204 || craftWaste204);
    bool craftGlaze204=bathFixture && kind==49 &&
        ((world.x>5.592 && world.x<6.513 && world.z>4.825 && world.z<6.791 && world.y>.108 && world.y<.613)
        || (abs(world.x-4.881)<.261 && abs(world.z-6.617)<.174 && world.y>.894 && world.y<1.032));
    bool craftBrass204=craftMetal204 && tint.r>tint.b*1.26 && tint.r>.56 && tint.g>.42;
    bool craftNickel204=craftMetal204 && tint.b>tint.r*1.12 && tint.b>.59 && tint.g>.60;
    float craftWear204=0.;
    if(craftMetal204){
        float diverter=1.-smoothstep(.012,.028,length(world-vec3(6.4,.889,5.22)));
        float temp=max(1.-smoothstep(.029,.062,length(world-vec3(6.4,.814,5.054))),
                       1.-smoothstep(.029,.062,length(world-vec3(6.4,.814,5.386))));
        float lever=1.-smoothstep(.016,.043,length(world-vec3(4.936,1.054,6.826)));
        float grip209=assembly==155 ?
            (1.-smoothstep(.017,.046,length(craftPoint209-vec3(6.425,1.458,5.449)))):0.;
        craftWear204=max(max(max(diverter,temp),lever),.66*grip209)*(.72+.28*abs(n.z));
        // Fine, spatially filtered brush pattern; concentrated at metal only.
        float p=craftPoint209.y*913.+craftPoint209.z*171. + .26*sin(craftPoint209.x*183.);
        float rate=min(3.14159,max(.001,.5*fwidth(p)));
        float silk=sin(p)*sin(rate)/rate;
        color*=1.+silk*(craftBrass204?.035:craftNickel204?.022:0.);
        color=mix(color,color*vec3(1.092,1.059,.989),.38*craftWear204);
    }
    // White role depends on fixture geography and material, not generic tint values.
    bool tubWhite209=craftGlaze204 && world.x>5.59 && tint.r>.91 && tint.g>.88;
    bool basinWhite209=craftGlaze204 && world.x<5.2 && tint.r>.91 && tint.g>.88;
    bool toiletWhite209=bathFixture && kind==49 && tint.r>.91 && tint.g>.88 &&
        world.x>4.937 && world.x<5.360 && world.z>4.663 && world.z<5.352 && world.y<.895;
    bool quartzWhite209=bathFixture && kind==5 && world.x>4.395 && world.x<5.365 &&
        world.z>6.387 && world.z<6.935 && world.y>.810 && world.y<.968;
    if(tubWhite209) color*=vec3(.984,.995,1.012);
    else if(basinWhite209) color*=vec3(1.015,1.010,.997);
    else if(toiletWhite209) color*=vec3(.977,.965,.949);
    if(assembly==117){
        // Water lowers the fibre albedo only while the one towel actually holds moisture.
        float pile222=.66+.34*(1.-smoothstep(1.12,1.36,localPoint.y));
        color*=1.-.25*bathWarmer222.y*pile222;
    }
    float end258=min(distance(localPoint,vec3(4.353,.758,6.800)),distance(localPoint,vec3(4.353,1.416,6.800)));
    if(assembly==0 && kind==2 && end258<.029){
        float side222=1.-smoothstep(.015,.029,end258);
        color=mix(color,color*vec3(1.12,1.03,.86),bathWarmer222.x*side222*.42);
    }
    if(assembly==154 && kind==3){
        float facingWet49=smoothstep(.20,.74,normalize(N).x);
        float hem49=1.-smoothstep(.62,1.06,world.y);
        float lane49=(1.-smoothstep(.12,.78,abs(world.z-5.27)));
        float film49=clamp(max(bathWet204.x,bathWet204.y),0.,1.)*hem49*lane49*facingWet49;
        color*=1.-.23*film49;
    }
    if(assembly==169){
        float lower258=1.-smoothstep(6.065,6.182,localPoint.z);
        float wet258=towelLaundry225.x*(.10+.16*lower258*towelLaundry225.y);
        color*=1.-wet258;
    }
    float coating=0.;
    if(floorMat.w>0.) coating=floorMat.w==2.?.47:(wood?.14:.064);
    else if(kind==2){
        bool satinPull=abs(localPoint.y-1.14)<.160 &&
            ((assembly==6 && abs(localPoint.z-.832)<.037 && localPoint.x>2.009 && localPoint.x<2.043) ||
             (assembly==94 && abs(localPoint.z-2.508)<.037 && localPoint.x>2.108 && localPoint.x<2.144));
        coating=satinPull?.37:.84;
    }
    else if(kind==57 && assembly==91) coating=.29;
    else if(kind==5 || kind==49 || kind==57 || (galley && kind==42)) coating=.67;
    else if(kind==27 || kind==36 || kind==50 || kind==58 || kind==60) coating=.96;
    else if(kind==59) coating=.38;
    else if(wood) coating=.121;
    else if(kind==45) coating=.196;
    else if(kind==0) coating=.096;
    else if(kind==64 && foodArtId>=24 && foodArtId<=26) coating=foodArtId==25?.24:.115;
    if(craftMetal204){
        // Authored brass is brushed, nickel bridges/fits brighter, molded seals diffuse.
        coating=craftBrass204 ? mix(.53,.68,craftWear204)
            : (craftNickel204 ? mix(.77,.84,craftWear204) : .24);
    }else if(craftGlaze204){
        // Smooth vitreous inner bowls; convex folded lip slightly more matte.
        coating=mix(.59,.72,smoothstep(.25,.90,n.y));
    }
    if(tubWhite209) coating=mix(.60,.72,smoothstep(.25,.90,n.y));
    else if(basinWhite209) coating=mix(.68,.80,smoothstep(.22,.90,n.y));
    else if(toiletWhite209) coating=mix(.47,.57,smoothstep(.24,.93,n.y));
    else if(quartzWhite209) coating=.40;
    bool polished=coating>0.;
    bool floorSurface=world.y<.039 && n.y>.68;
    // The upper plaster's old coarse baked samples do not describe the repaired wall.
    bool hallFront=kind==51 && abs(world.x-3.94)<.004 && n.x<-.92;
    float hallLintel=hallFront ? smoothstep(3.07,3.23,world.z)*(1.-smoothstep(6.09,6.27,world.z))*
        max(smoothstep(2.43,2.55,world.y),smoothstep(4.67,4.89,world.z)*smoothstep(2.27,2.37,world.y)) : 0.;
    float hallRoofEdge=(kind==47 && hall && n.y<-.95 && world.y>2.985 && world.x>3.66 && world.x<4.001)
        ? smoothstep(3.66,3.87,world.x)*smoothstep(3.04,3.25,world.z)*(1.-smoothstep(9.52,9.70,world.z)) : 0.;
    bool bathInterior=hall && world.x>4.04 && world.x<6.55 && world.z>4.64 && world.z<6.95;
    bool entryInterior=hall && world.x>=4.076 && world.x<=5.206 && world.z>=3.174 && world.z<=4.506;
    float bathCeil=0.,entryCeil=0.,smallJoin=0.;
    if(bathInterior){
        if(kind==47 && world.y>2.985 && n.y<-.92) bathCeil=1.;
        else if(kind==53 && abs(n.y)<.16) bathCeil=smoothstep(2.67,2.97,world.y);
        smallJoin=kind==47 ? max(0.,min(min(world.x-4.06,6.53-world.x),min(world.z-4.66,6.93-world.z))) : max(0.,3.-world.y);
    }else if(entryInterior && (kind==47 || kind==52)){
        if(kind==47 && world.y>2.985 && n.y<-.92) entryCeil=1.;
        else if(kind==52 && abs(n.y)<.16) entryCeil=smoothstep(2.66,2.93,world.y);
        smallJoin=kind==47 ? max(0.,min(min(world.x-4.082,5.20-world.x),min(world.z-3.18,4.50-world.z))) : max(0.,3.-world.y);
    }
    float compactCeil=max(bathCeil,entryCeil);
    // Architectural contact is narrow and continuous; don't multiply a second baked 32cm ceiling vignette.
    bool largeRoom=world.x<4.;
    float roofInset=hall?min(3.94-abs(world.x),min(world.z-3.06,9.74-world.z)):2.94-max(abs(world.x),abs(world.z));
    // Continuous contact on the one-piece bedroom soffit. Its old baked
    // perimeter strip and the analytic strip must not cross-fade at two
    // different distances from the wall.
    bool bedroomCeiling172=!hall && kind==47 && n.y<-.990 &&
        abs(world.y-3.)<.002 && max(abs(world.x),abs(world.z))<=3.0002;
    float bedroomEdge172=(1.-smoothstep(.015,.125,max(0.,roofInset)));
    float upperRoof=(largeRoom && kind==47 && n.y<-.96 && abs(world.y-3.)<.006)
        ? 1.-smoothstep(.235,.365,max(0.,roofInset)) : 0.;
    float wallPlane=hall?min(abs(abs(world.x)-3.94),min(abs(world.z-3.06),abs(world.z-9.74))):min(abs(abs(world.x)-2.94),abs(abs(world.z)-2.94));
    float upperWall=(largeRoom && (hall?kind==51:kind==14) && abs(n.y)<.12 && wallPlane<.006)
        ? smoothstep(2.68,2.81,world.y) : 0.;
    if(hall && world.z>9.70 && world.y<2.82) upperWall*=smoothstep(2.72,2.82,world.y);
    if(!hall && world.x< -2.90 && world.y<2.82) upperWall*=smoothstep(2.72,2.82,world.y);
    float structure=max(upperRoof,upperWall);
    if(hall) structure*=1.-footprint(world.xz-vec2(-3.71,7.447),vec2(.23,.28),.10);
    float contactD=upperRoof>0.?max(0.,roofInset):abs(world.y-(hall?2.847:2.824));
    float structureCavity=.009+.076*(1.-smoothstep(.005,.080,contactD));
    // A vertical wall junction is a narrow geometric contact, not a second
    // painted shadow band across the wall. Match the fixed room boundaries.
    float cornerDistance=10.;
    bool verticalPlaster=abs(n.y)<.16 && (kind==14 || kind==51 || kind==52 || kind==53);
    if(verticalPlaster){
        vec2 boundsX=vec2(-2.94,2.94), boundsZ=vec2(-2.94,2.94);
        if(hall && world.x<4.){boundsX=vec2(-3.94,3.94);boundsZ=vec2(3.06,9.74);}
        else if(bathInterior){boundsX=vec2(4.06,6.53);boundsZ=vec2(4.66,6.93);}
        else if(entryInterior){boundsX=vec2(4.082,5.20);boundsZ=vec2(3.18,4.50);}
        float nearX=min(abs(world.x-boundsX.x),abs(world.x-boundsX.y));
        float nearZ=min(abs(world.z-boundsZ.x),abs(world.z-boundsZ.y));
        if(abs(n.x)>.91 && nearX<.03) cornerDistance=nearZ;
        if(abs(n.z)>.91 && nearZ<.03) cornerDistance=nearX;
    }
    float cornerBlend=(1.-smoothstep(.045,.28,cornerDistance))*.82;
    float cornerCavity=.015+.095*(1.-smoothstep(.006,.075,cornerDistance));
    float bathTileHead=(bathInterior && kind==53 && abs(n.y)<.16)?(1.-smoothstep(1.421,1.522,world.y)):0.;
    float artArea=0.,artContact=0.;
    if(kind==51 && n.z>.96 && abs(world.z-3.060)<.004 && abs(world.x-2.302)<1.02 && abs(world.y-1.620)<.66){
        float centre=2.302+.524*clamp(round((world.x-2.302)/.524),-1.,1.);
        vec2 q=abs(world.xy-vec2(centre,1.620))-vec2(.245,.3995);
        float d=length(max(q,vec2(0.)));
        artArea=1.-smoothstep(.144,.234,d);
        artContact=.105*(1.-smoothstep(.003,.033,d));
    }
    // The baked field was sampled on the floor's coarse triangles under the
    // old thick rug. Reconstruct only the narrow floor contact at a bound end.
    // Keep furniture footprints, real window shadows and the printed rug.
    float band=0.;
    float rugContact=0.;
    if(floorSurface && world.y<.002 && (wood || floorMat.w>0.)){
        vec2 c=hall?vec2(2.196,7.45):vec2(-.20,.42);
        vec2 h=hall?vec2(1.160,1.764):vec2(1.60,1.215);
        vec2 gap=abs(world.xz-c)-h;
        float lateral=1.-smoothstep(-.006,.039,gap.x);
        float endSpan=smoothstep(-.024,-.004,gap.y);
        band=lateral*endSpan*(1.-smoothstep(.145,.32,gap.y));
        rugContact=.138*(1.-smoothstep(.001,.020,max(0.,gap.y)))*lateral;
        if(!hall && world.x>c.x){
            float sideSpan=1.-smoothstep(-.012,.022,gap.y);
            float sideBand=sideSpan*smoothstep(-.022,-.003,gap.x)*(1.-smoothstep(.087,.141,gap.x));
            float sideContact=.12*(1.-smoothstep(.004,.024,max(0.,gap.x)))*sideSpan;
            if(sideBand>band){band=sideBand;rugContact=sideContact;}
        }
    }else if(floorSurface && world.y<.001 && assembly==90 && world.z>3.15 && world.z<4.52){
        // The old raised doormat had a broad baked shadow. A recessed
        // insert only darkens the tile within a few millimetres of its edge.
        vec2 q=abs(world.xz-vec2(4.551,3.84))-vec2(.3375,.483);
        float gap=max(q.x,q.y);
        band=smoothstep(-.007,-.001,gap)*(1.-smoothstep(.119,.284,gap));
        rugContact=.043*(1.-smoothstep(.001,.012,max(0.,gap)));
    }else if(floorSurface && world.y<.001 && kind==57 &&
             world.x>4.55 && world.x<5.59 && world.z>5.34 && world.z<6.41){
        // The bath mat needs contact with the tile, not its old wide halo.
        vec2 d=abs(world.xz-vec2(5.103,5.879))-vec2(.331,.322);
        float gap=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.)-.042;
        band=smoothstep(-.025,-.003,gap)*(1.-smoothstep(.063,.135,gap));
        rugContact=.151*(1.-smoothstep(.001,.021,max(gap,0.)));
    }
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
        float bands=.72+.34*(.5+.5*nd);
        vec3 sky=mix(vec3(.108,.164,.275),
            daylightTint(vec3(.665,.713,.786),vec3(.71,.66,.67),vec3(.82,.60,.50)),skyLevel());
        fill+=sky*bands*aperture*(.88+.12*(1.-smoothstep(.1,5.4,world.x+2.73)));
        float reach=world.x+2.73;
        float side=1.-smoothstep(.0,4.68,reach);
        float pane=1.-smoothstep(gap,gap+.53,abs(world.z+1.6));
        fill+=side*pane*vec3(.17,.21,.28)*(.27*aperture+windowLight);
        // Project the unoccluded part of the window and both mullions onto receivers.
        float across=world.z+1.6-windowSlope.y*reach;
        float stripe=abs(across);
        float height=world.y+windowSlope.x*reach;
        float beam=0.;
        // The original smoothstep product is exactly zero outside this
        // support; keep the kernel and original arithmetic inside it.
        if(stripe<gap+.065 && height>.76 && height<2.52 && reach>.02){
            float frame=sashFrame(across);
            beam=(1.-smoothstep(gap-.065,gap+.065,stripe))*smoothstep(.018,.075,frame);
            beam*=smoothstep(.76,.86,height)*(1.-smoothstep(2.42,2.52,height));
            float opening=sashOpening(across);
            beam*=mix(smoothstep(.016,.054,abs(height-2.164)),1.,opening)*smoothstep(.02,.13,reach);
        }
        if(beam>.001 && shadowMask.x>.5 && kind!=22)
            windowBlock=shadowTile(sunView,vec3(1280.,0.,768.),world+n*.0023,n,.00029);
        beam*=1.-.91*windowBlock;
        daylightBeam=beam*windowLight;
        vec3 directSun=daylightTint(vec3(.667,.56,.40),vec3(.80,.59,.35),vec3(.92,.49,.23));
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
        float shaft=0.;
        if(day>0. && world.x<=4.){
            float facing=dot(n,normalize(ray));
            bool reflectedSun=polished && world.x<4. && facing>-.03;
            bool actorUsesSun=actorPresent && kind!=22 && world.x<4.;
            if(facing>.02 || reflectedSun || actorUsesSun) shaft=mainWindowShaft(world,ray);
        }
        if(shaft>.001 && shadowMask.w>.5 && kind!=22)
            shaft*=1.-.91*hallSunTile(world+n*.0023,n);
        daylightBeam=world.x<4.?day*shaft:0.;
        // Recompute the frontage's short contact instead of amplifying
        // baked light wedges from the redundant vestibule geometry.
        float wallTrimMask=0.;
        if(kind==51 && abs(world.x-3.94)<.004 && n.x<-.92 && world.z>3.04 && world.z<4.72){
            float jamb=1.-smoothstep(.055,.20,min(abs(world.z-3.171),abs(world.z-4.509)));
            float head=smoothstep(2.36,2.49,world.y)*(1.-smoothstep(4.48,4.72,world.z));
            wallTrimMask=max(jamb,head);
        }
        float receiver=max(structure*.90,max(bathTileHead*.92,max(artArea,max(max(band,wallTrimMask),max(hallLintel,max(hallRoofEdge,compactCeil*.90))))));
        receiver=max(receiver,cornerBlend*.78);
        fill=localLivingLight(world,n,ray,day,shaft,mix(visibility.y,1.,receiver));
        // The reveal and the ceiling cross a zone boundary physically.
        // Blend both circuits before incident light is applied, including
        // when one circuit is off. No switch-dependent abrupt bands.
        bool frameSurface=wood && world.y<2.48 &&
             (world.y>2.27 || abs(abs(world.z-3.84)-.661)<.126);
        bool revealPlaster=(kind==51 || kind==52 || kind==47) &&
             world.y<2.48 && abs(n.x)<.85;
        float doorZ=smoothstep(3.125,3.20,world.z)*(1.-smoothstep(4.47,4.57,world.z));
        if((frameSurface || revealPlaster) && abs(world.x-4.)<.14 && doorZ>.001){
            float w=doorZ*(1.-smoothstep(.095,.14,abs(world.x-4.)));
            vec3 l=localLivingLight(vec3(3.965,world.yz),n,ray,day,shaft,.96);
            vec3 r=localLivingLight(vec3(4.065,world.yz),n,ray,day,0.,.96);
            fill=mix(fill,mix(l,r,smoothstep(3.90,4.10,world.x)),w);
        }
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
            if(daylightBeam>0.) reflection+=vec3(.87,.914,1.)*daylightBeam*glint(n,view,normalize(ray));
        }
    }else if(ceiling>0.){
        vec3 delta=vec3(0.,2.632,0.)-world;
        float r2=dot(delta,delta);
        vec3 l=delta*inversesqrt(max(r2,.0001));
        float direct=.175+.645*max(dot(n,l),0.)+.18*smoothstep(.21,.37,dot(n,l));
        float shade=mix(.42,1.,smoothstep(-.12,.18,delta.y));
        float evening=1.-smoothstep(.02,.28,day);
        vec3 warm=mix(vec3(1.,.901,.788),vec3(1.,.875,.759),evening)*ceiling;
        float falloff=shade/(1.65+.37*r2);
        // A broad bounced component keeps the walls readable beyond the pool on the rug.
        if(shadowMask.y>.5 && kind!=22 && delta.y>.105)
            overheadBlock=shadowTile(pendantView,vec3(0.,0.,1280.),world+n*.0046,n,.000062);
        float exposed=1.-.885*overheadBlock;
        // Keep the textile and desk area distinct under the same physical pendant.
        // No extra lights / shadow passes. Preserve the wardrobe receiver field.
        float studio=1.-smoothstep(1.45,1.89,world.x);
        // Furniture receiver balance is not a stripe on the ceiling.
        // Keep the ceiling's own directional falloff and perimeter cavity.
        float overheadReceiver=smoothstep(2.91,2.99,world.y)*smoothstep(.89,.98,-n.y);
        studio=mix(studio,.64,overheadReceiver);
        float localBounce=mix(.451,mix(.373,.317,evening),studio);
        float pool=mix(1.57,mix(1.85,1.92,evening),studio);
        fill+=warm*(localBounce+pool*exposed*falloff*direct);
        if(polished) reflection+=warm*glint(n,view,l)*min(1.,3.*falloff)*exposed;
        fill/=1.+.21*min(ceiling,1.)*min(windowLight,1.);
    }
    vec3 spillThrough=diffusePortals(world,n,day,visibility.y);
    if(hall && wood && abs(world.x-4.)<.125 && world.z>3.13 && world.z<4.56 &&
       world.y<2.48 && (world.y>2.27 || abs(abs(world.z-3.84)-.661)<.126)){
        float blend=1.-smoothstep(.095,.125,abs(world.x-4.));
        vec3 a=diffusePortals(vec3(3.965,world.yz),n,day,.96);
        vec3 b=diffusePortals(vec3(4.065,world.yz),n,day,.96);
        spillThrough=mix(spillThrough,mix(a,b,smoothstep(3.90,4.10,world.x)),blend);
    }
    fill+=spillThrough;
    int transportRoom=transportZone(world);
    // Do not relight outdoor cards, previews or fixtures with proxy transport.
    if(indirectMode>0 && !editing && kind!=22 && world.y<3.04){
        if(indirectMode==2) fill+=transportBounce(world,n,transportRoom,ceiling,lamp,visibility.y,spillThrough);
        else fill+=transportBounceLite(world,n,transportRoom,ceiling,lamp,visibility.y,spillThrough);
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
        if(falloff>0. && shadowMask.z>.5 && kind!=22 && cone>.001)
            blocked=shadowTile(taskView,vec3(1280.,768.,768.),world+n*.0017,n,.000115);
        float spot=cone*wrap*.268*(1.-.92*blocked)/(.112+r2);
        float bounce=(.06+.176*wrap)/(1.+3.7*r2);
        vec3 amber=vec3(1.,.689,.332)*lamp*falloff;
        fill+=amber*(spot+bounce);
        if(polished) reflection+=amber*glint(n,view,l)*(.17+.83*cone)*(1.-blocked);
    }

    // Separate warm bedside source. Short falloff never reaches other rooms.
    if(bedsideLevel115>0. && !hall && !editing && world.x>-2.92 && world.z<3. && world.y<2.35){
        vec3 delta=bedsideBulb115-world;
        float r2=dot(delta,delta);
        if(r2<1.62){
            vec3 l=delta*inversesqrt(max(r2,.0001));
            float cone=smoothstep(.20,.82,dot(-l,vec3(.35647,-.90475,-.23314)));
            float wrap=.24+.76*max(dot(n,l),0.);
            float fade=(1.-smoothstep(.24,1.62,r2))*smoothstep(-2.92,-2.887,world.x);
            fill+=vec3(1.,.665,.36)*bedsideLevel115*fade*wrap*(.095+.16*cone)/(.24+r2);
        }
    }

    // Door travel is mutually exclusive. Use the same aperture on the floor,
    // the extended tray and the cabinet. No fixed clipping plane at the facade.
    if(!hall && max(joints.z,wardrobeMotion.x)>.0 && world.x>-.25 && world.x<2.93 &&
       world.y<2.64 && world.z>-.98 && world.z<4.32){
        bool wardrobeRightBay=wardrobeMotion.x>joints.z;
        float opening=max(joints.z,wardrobeMotion.x);
        float sensor=smoothstep(.012,.52,opening);
        float wardrobeLocalZ=wardrobeRightBay?3.34-localPoint.z:localPoint.z;
        float y=world.y;
        float z0=wardrobeRightBay?1.744:.720, z1=wardrobeRightBay?2.620:1.596;
        float outside=1.-smoothstep(1.83,2.34,world.x);
        float reach=max(2.15-world.x,0.);
        float edge=.115+.77*reach;
        float lower=wardrobeRightBay?2.666-opening:.674;
        float upper=wardrobeRightBay?2.666:.674+opening;
        float gate=smoothstep(lower-edge,lower+edge,world.z)*(1.-smoothstep(upper-edge,upper+edge,world.z));
        float bay=smoothstep(z0-.078,z0-.012,world.z)*(1.-smoothstep(z1+.012,z1+.078,world.z));
        float inside=smoothstep(2.04,2.315,world.x);
        float fade=smoothstep(-.25,.87,world.x)*(1.-smoothstep(2.85,2.93,world.x));
        float passage=mix(gate*opening,bay,inside)*fade*sensor;
        float energy=closetStrip(world.xyz,n,2.196,1.196,z0,z1,outside)
                    +closetStrip(world.xyz,n,1.160,.678,z0,z1,outside)
                    +closetStrip(world.xyz,n,.642,.105,z0,z1,outside);
        float access=clamp(dot(visibility,vec2(.68,.32)),0.,1.);
        float depth=smoothstep(2.20,2.86,world.x);
        float shade=mix(.94,.70,depth)+.12*max(0.,dot(n,vec3(-.76,.52,-.32)));
        fill*=mix(1.,shade*(fabric?.66+.34*access:1.),passage*inside);
        float bounce=(.245+.092*depth)*(1.-smoothstep(2.12,2.62,y))/(1.+2.6*reach*reach);
        float power=mix(.79,.34,day)*(1.-.23*clamp(ceiling,0.,1.));
        float dose=(energy+bounce)*mix(1.,.72,outside)*passage*(.53+.47*access);
        // Warm diffuse return from the shelf and a wide, feathered pool through the door.
        float pool=(1.-smoothstep(.0,.12,y))*max(n.y,0.)*outside*gate*fade*sensor*opening;
        float fabricLift=fabric ? .16*inside*passage*access : 0.;
        float corner=smoothstep(.0,.16,min(abs(world.z-z0),abs(world.z-z1)));
        fill+=vec3(1.,.805,.605)*power*(dose*mix(1.,.86+.14*corner,inside)+fabricLift+.31*pool/(1.+2.2*reach*reach));
        if(wardrobeRightBay && n.y>.85){
            float bag=footprint(world.xz-vec2(2.499,1.963),vec2(.155,.196),.041);
            float boxes=footprint(world.xz-vec2(2.49,2.413),vec2(.169,.17),.032);
            fill*=1.-.41*max(bag,boxes)*(1.-smoothstep(.001,.018,abs(y-.712)));
            float cap=length((world.xz-vec2(2.48,2.21))/vec2(.163,.149));
            fill*=1.-.37*(1.-smoothstep(.70,1.27,cap))*(1.-smoothstep(.001,.017,abs(y-1.23)));
        }
        // Local contact shadows stay on the shelves and travel with the shoe tray.
        if(n.y>.75 && !wardrobeRightBay){
            float shelfY=min(abs(y-.135),min(abs(y-.320),abs(y-.467)));
            float feet=footprint(vec2(world.x-2.50,abs(world.z-1.439)-.087),vec2(.132,.049),.032);
            float basket=footprint(world.xz-vec2(2.48,.957),vec2(.176,.206),.045);
            float shadeFeet=feet*(1.-smoothstep(.001,.012,shelfY));
            fill*=1.-.47*max(shadeFeet,basket*(1.-smoothstep(.001,.018,abs(y-.135))));
        }
        if(assembly==95 && n.y>.85){
            vec3 rest=localPoint;
            float trayY=.289+.22*(rest.x-2.478);
            float shoeZ=min(abs(rest.z-1.983),abs(rest.z-2.397));
            float soles=footprint(vec2(rest.x-2.49,shoeZ-.081),vec2(.13,.051),.026);
            fill*=1.-.45*soles*(1.-smoothstep(.001,.009,abs(rest.y-trayY)));
        }
        // Compressed contact below the four stationary folded piles.
        if(!wardrobeRightBay && n.y>.85 && min(abs(y-.712),abs(y-1.230))<.0006){
            vec2 c=y>.9 ? vec2(2.496,.938) : vec2(2.508,.954);
            vec2 d=y>.9 ? vec2(2.525,1.414) : vec2(2.535,1.423);
            fill*=1.-.38*max(footprint(world.xz-c,vec2(.151,.168),.037),
                            footprint(world.xz-d,vec2(.15,.156),.035));
        }
        // The modeled opal lens itself is dimmable and completely off when
        // both doors are shut; do not emit from wood, frame or metal hardware.
        float opalY=localPoint.y;
        bool diffuser=kind==0 && localPoint.x>2.248 && localPoint.x<2.270 &&
            wardrobeLocalZ>.720 && wardrobeLocalZ<1.596 &&
            (abs(opalY-2.1964)<.004 || abs(opalY-1.1604)<.004 || abs(opalY-.6424)<.004);
        if(diffuser){
            result=vec4(mix(vec3(.36,.35,.33),mix(vec3(.85,.767,.641),vec3(.82,.76,.693),day),sensor),1.);
            return;
        }
    }
    // Small-scale contact under the new shelf pieces, limited to their receivers.
    if(!hall && n.y>.85 && world.x< -2.4 && world.z>.40 && world.z<2.86){
        vec2 at=world.xz;
        float ao=0.;
        if(abs(world.y-.1285)<.001){
            ao=max(footprint(at-vec2(-2.647,2.026),vec2(.18,.18),.033),
                   footprint(at-vec2(-2.647,2.53),vec2(.18,.219),.033));
        }else if(abs(world.y-.5035)<.001){
            ao=max(footprint(at-vec2(-2.62,2.049),vec2(.083,.16),.043),
               max(footprint(at-vec2(-2.654,2.356),vec2(.15,.102),.027),
                   footprint(at-vec2(-2.635,2.671),vec2(.094,.116),.03)));
        }else if(abs(world.y-.9005)<.001){
            ao=max(1.-smoothstep(.05,.108,length(at-vec2(-2.627,1.991))),
               max(1.-smoothstep(.034,.075,length(at-vec2(-2.555,2.168))),
                   footprint(at-vec2(-2.629,2.395),vec2(.094,.117),.03)));
        }else if(abs(world.y-2.4145)<.001){
            ao=max(1.-smoothstep(.047,.093,length(at-vec2(-2.707,1.396))),
               max(1.-smoothstep(.024,.06,length(at-vec2(-2.696,1.253))),
                   footprint(at-vec2(-2.847,1.075),vec2(.015,.163),.026)));
        }else if(abs(world.y-1.8865)<.001){
            ao=footprint(at-vec2(-2.731,.592),vec2(.094,.135),.032);
        }
        fill*=1.-.4*ao;
    }
    // Use the actual walls of the east wing. Previously its entire floor
    // and ceiling were treated as the edge of the living room.
    float wallEdge=hall?min(3.34-abs(world.z-6.4),3.94-abs(world.x)):min(2.94-abs(world.z),2.94-abs(world.x));
    if(hall && world.x>=3.68){
        bool bathZone=world.z>=4.59;
        float jamb=abs(world.x-4.);
        float throat;
        if(bathZone){
            float lateral=5.46-world.z;
            float leaf=.5315-.98*home.y;
            throat=smoothstep(leaf,leaf+.065,lateral)*(1.-smoothstep(.474,.541,lateral))
                  *smoothstep(.02,.23,home.y);
        }else{
            throat=smoothstep(3.19,3.32,world.z)*(1.-smoothstep(4.39,4.52,world.z));
        }
        throat*=bathZone ? (1.-smoothstep(2.12,2.28,world.y)) : (1.-smoothstep(2.18,2.43,world.y));
        float partitionEdge101=jamb+.33*throat;
        if(world.x<4.) wallEdge=min(3.34-abs(world.z-6.4),partitionEdge101);
        else{
            vec2 boundsZ=bathZone?vec2(4.61,6.97):vec2(3.17,4.50);
            float end=bathZone?6.56:5.20;
            wallEdge=min(min(world.z-boundsZ.x,boundsZ.y-world.z),min(end-world.x,partitionEdge101));
        }
    }
    float entryLevel=(hall && world.x>4.031 && world.x<5.27 && world.z>3.17 && world.z<4.51)?-.110:0.; float base=1.-smoothstep(.0,.24,min(world.y-entryLevel,3.-world.y));
    float perimeterShade=.113*base*(1.-smoothstep(.0,.20,wallEdge));
    float compactContact=.028*(1.-smoothstep(.004,.078,smallJoin));
    perimeterShade=mix(perimeterShade,0.,structure);
    if(bedroomCeiling172) perimeterShade=0.;
    perimeterShade=mix(perimeterShade,compactContact,compactCeil);
    perimeterShade=mix(perimeterShade,.036*smoothstep(3.80,3.94,world.x),hallRoofEdge);
    fill*=1.-perimeterShade;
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
    if(phoneModel[3].w>.5 && (assembly!=94 || localPoint.x>1.9) && n.y>.93 && abs(world.y+.005-phoneModel[3].y)<.025){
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
        for(int i=0;i<2;i++){
            float localDisplay=i==0?max(osScreen.x,deskDisplay140.z):max(osScreen.y,deskDisplay140.w);
            float liveDisplay=i==0?activeScreen.x:activeScreen.y;
            float level=i==0?deskDisplay140.x:deskDisplay140.y;
            vec3 soft=vec3(.031,.060,.093)*localDisplay;
            vec3 captured=(deskGlow130[2*i].rgb+deskGlow130[2*i+1].rgb)*.10;
            vec3 emit=mix(soft*level,min(captured,vec3(.12)),liveDisplay*(1.-localDisplay));
            vec3 deltaScreen=world-vec3(i==0?-.42:.42,1.23,-2.63);
            fill+=emit*mix(.49,.74,day)/(.44+dot(deltaScreen,deltaScreen));
        }
    }
    float edge=smoothstep(.69,.94,grazing);
        // Architectural planes already receive direct and bounced light; the old
    // broad bake double-darkens their corners. Retain fine near contact and
    // preserve the object AO on furniture, cloth and decorative trim.
    bool plaster=kind==14 || kind==47 || kind==51 || kind==52 || kind==53;
    float cavity=plaster?(.235*(1.-visibility.x)+.084*(1.-visibility.y)):
        (.29*(1.-visibility.x)+.203*(1.-visibility.y));
    cavity=mix(cavity,cornerCavity,cornerBlend);
    cavity=mix(cavity,rugContact,band);
    cavity=mix(cavity,structureCavity,structure);
    if(bedroomCeiling172){
        // Retain a soft narrow wall contact; the broad ceiling receives real
        // light and unchanged procedural paint (no shared material changes).
        cavity=.010+.032*bedroomEdge172;
    }
    if(deskStyle!=0 && floorSurface && world.y<.002 && world.z<-1.95 && world.z>-2.94){
        vec2 oldPost=vec2(abs(world.x)-1.14,abs(world.z+2.48)-.34);
        float legacy=footprint(oldPost,vec2(.073,.088),.047);
        cavity=mix(cavity,min(cavity,.025+.055*(1.-visibility.y)),legacy);
    }
    // The hall's plaster remains on one plane; do not carry over baked
    // dark wedges from the removed duplicate entry lintel.
    if(kind==51 && abs(world.x-3.94)<.004 && n.x<-.92 && world.z<4.72 && world.z>3.04){
        float jambDist=min(abs(world.z-3.133),abs(world.z-4.547));
        float jamb=1.-smoothstep(.064,.20,min(abs(world.z-3.171),abs(world.z-4.509)));
        float head=smoothstep(2.36,2.49,world.y)*(1.-smoothstep(4.48,4.72,world.z));
        float area=max(jamb,head);
        float close=.105*(1.-smoothstep(.006,.052,min(abs(world.y-2.43),jambDist)));
        float corner=.077*(1.-smoothstep(.014,.085,abs(world.z-3.06)));
        cavity=mix(cavity,.045+max(close,corner),area);
    }
    // Replace broad baked interpolation around the bedroom rocker with
    // the plate's short, rounded contact. Never brighten the plate itself.
    if(kind==14 && !hall && world.z>2.935 && n.z<-.96 && abs(world.x-.835)<.30 && abs(world.y-1.175)<.34){
        vec2 d=abs(world.xy-vec2(.835,1.175))-vec2(.071,.096);
        float dist=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.);
        float area=1.-smoothstep(.11,.21,dist);
        float contact=.136*(1.-smoothstep(.005,.027,dist));
        cavity=mix(cavity,max(.024+.055*(1.-visibility.y),contact),area);
    }
    // Rebuild contact only along physical ceiling/wall and door casing joints.
    if(hallLintel>0.){
        float e=smoothstep(3.096,3.145,world.z)*(1.-smoothstep(4.54,4.595,world.z))*(1.-smoothstep(.008,.068,abs(world.y-2.43)));
        float b=smoothstep(4.82,4.89,world.z)*(1.-smoothstep(6.055,6.105,world.z))*(1.-smoothstep(.008,.064,abs(world.y-2.277)));
        float c=.024+max(.10*max(e,b),.073*(1.-smoothstep(.006,.084,abs(world.y-2.853))));
        cavity=mix(cavity,c,hallLintel);
    }
    cavity=mix(cavity,.017+.082*smoothstep(3.79,3.90,world.x),hallRoofEdge);
    if(compactCeil>0.){
        float narrow=.092*(1.-smoothstep(.005,.073,smallJoin));
        float rim=0.;
        if(kind==47){
            vec2 key=bathCeil>0.?vec2(5.218,5.84):vec2(4.468,3.83);
            rim=.070*(1.-smoothstep(.005,.030,max(0.,length(world.xz-key)-.070)));
        }
        cavity=mix(cavity,.012+max(narrow,rim),compactCeil);
    }
    cavity=mix(cavity,.007+artContact,artArea);
    cavity=mix(cavity,.012+.106*(1.-smoothstep(.003,.027,max(0.,world.y-1.380))),bathTileHead);
    float bounceLight=clamp(valueOf(fill),.15,1.15);
    fill*=1.-vec3(1.,.898,.69)*cavity;
    if(kind==14 && world.z>2.935 && world.z<2.96 && n.z<-.96 && abs(world.x+2.21)<.58 && abs(world.y-1.93)<.38){
        vec2 matEdge=abs(world.xy-vec2(-2.21,1.93))-vec2(.457,.244);
        float matContact=1.-smoothstep(.012,.051,length(max(matEdge,vec2(0.))));
        fill*=1.-.14*matContact;
    }
    // Matte fibres, glossy enamel and polished metal split the key differently.
    if(finishSlot>=0 && finishSlot<64){
        vec4 sampleTone=accents[finishSlot];
        if(sampleTone.a>.5){
            float lum=dot(color,vec3(.26,.61,.13));
            float reference=max(.21,dot(tint,vec3(.26,.61,.13)));
            vec3 dye=sampleTone.rgb*clamp(lum/reference,.34,1.28);
            if(sampleTone.a>1.5){
                float grain=dot(localPoint,vec3(34.,14.,29.));
                float stripe=(1.-smoothstep(.07,.12,abs(fract(grain*.29)-.5)))*(1.-smoothstep(.35,1.65,fwidth(grain)));
                dye=mix(dye,vec3(.98,.89,.72),.51*stripe);
            }
            color=mix(color,dye,.82);
        }
    }
    // Optional matching removable textile set. Signed world transforms,
    // curtain hardware, wetness, dryer, grain and light are all unchanged.
    if(bathTextiles2==1 || bathTextiles2==2){
        ivec3 clothKey2=ivec3(tint*255.+.5);
        bool warmSet2=bathTextiles2==1;
        bool hung2=(assembly==117 || assembly==168) &&
                   (kind==3 || (kind==0 && all(equal(clothKey2,ivec3(239,202,138)))));
        bool folded2=(assembly==167 || assembly==169) && kind==3;
        bool drawerTowel2=kind==3 && ((assembly==151 && all(equal(clothKey2,ivec3(245,233,216)))) ||
                                      (assembly==152 && all(equal(clothKey2,ivec3(231,157,120)))));
        bool stillTowel2=assembly==0 && kind==3 && ((all(greaterThanEqual(localPoint,vec3(4.7250,-0.0040,5.4800))) && all(lessThanEqual(localPoint,vec3(5.4820,0.0290,6.2760)))) || (all(greaterThanEqual(localPoint,vec3(4.4570,0.2470,6.4240))) && all(lessThanEqual(localPoint,vec3(4.9000,0.4110,6.7650)))) || (all(greaterThanEqual(localPoint,vec3(6.4890,1.1050,6.3440))) && all(lessThanEqual(localPoint,vec3(6.5900,1.1610,6.4900)))));
        if(hung2 || folded2 || drawerTowel2 || stillTowel2){
            vec3 dye2=tint;
            if(all(equal(clothKey2,ivec3(56,123,131)))) dye2=warmSet2?vec3(0.3700,0.4950,0.4430):vec3(0.2550,0.3290,0.4270);
            else if(all(equal(clothKey2,ivec3(96,155,152)))) dye2=warmSet2?vec3(0.5300,0.6200,0.5600):vec3(0.3520,0.4320,0.5230);
            else if(all(equal(clothKey2,ivec3(231,157,120)))) dye2=warmSet2?vec3(0.6950,0.7380,0.6600):vec3(0.4550,0.5310,0.6330);
            else if(all(equal(clothKey2,ivec3(245,233,216)))) dye2=warmSet2?vec3(0.8730,0.8300,0.7480):vec3(0.6760,0.7080,0.7440);
            else if(all(equal(clothKey2,ivec3(239,202,138)))) dye2=warmSet2?vec3(0.7540,0.6260,0.4360):vec3(0.5330,0.4580,0.3850);
            // Operate on already textured albedo so woven fibre, creases and
            // warmer/moisture modulation retain their existing contrast.
            color*=dye2/max(tint,vec3(.06));
        }
    }
    if(assembly==121 || assembly==122){
        float cx=assembly==121?4.491:4.555;
        vec2 glyph=vec2(localPoint.x-cx,localPoint.y-1.052);
        float ink=assembly==121?1.-smoothstep(.0027,.0035,length(glyph)):
          1.-smoothstep(.0027,.0035,abs(glyph.x)+.73*abs(glyph.y));
        if(abs(localPoint.z-6.677)<.016) color=mix(color,vec3(.88,.86,.79),ink*.76);
    }
    if(localPoint.y>.891 && localPoint.y<.950 && n.y>.61 &&
       distance(localPoint.xz,vec2(4.881,6.451))<.049){
        vec2 v=localPoint.xz-vec2(4.881,6.451);
        float spots=max(1.-smoothstep(.0030,.0047,length(v*vec2(.79,1.12))),
                    max(1.-smoothstep(.0018,.0030,length(v-vec2(.023,.006))),
                        1.-smoothstep(.0010,.0020,length(v-vec2(-.017,-.008)))));
        color=mix(color,vec3(.66,.84,.78),spots*clamp(bathKit204[5][3].w-1.,0.,1.)*.86);
    }
    // Attached to the original reach-palm mesh in original vertex coordinates.
    // No new blend layer; preserve stock alpha, fingers, nails and silhouettes.
    if((assembly==21 || assembly==23) && (bathHands258.x+bathHands258.y+bathHands258.z)>.005 &&
       world.x>4.06 && world.x<5.50 && world.z>5.45 && world.z<6.87){
        float foam=assembly==21?bathHands258.x:bathHands258.y;
        vec2 palm=vec2(localPoint.x,localPoint.z);
        float spread=max(foam,bathHands258.z);
        float clothEdge=1.-smoothstep(.052,.079,abs(palm.x));
        if(spread>.01 && clothEdge>.001){
            vec2 grid=palm*230.+vec2(6.53,1.79);
            vec2 cell=floor(grid);
            float seed=fract(sin(dot(cell,vec2(27.17,57.91)))*13857.413);
            vec2 c=vec2(.30+.39*seed,.32+.38*fract(seed*7.79));
            vec2 q=(fract(grid)-c)*vec2(1.,1.17);
            float rad=.13+.19*seed;
            float d=length(q);
            float edge=max(.028,max(fwidth(d),.02));
            float bubble=1.-smoothstep(rad-edge,rad+edge,d);
            float body=.27+.21*smoothstep(-.70,.64,sin(palm.x*74.+palm.y*93.)*cos(palm.y*125.));
            float coat=foam*clothEdge*(body+.41*bubble);
            color=mix(color,vec3(.77,.87,.84),clamp(coat,0.,.66));
            float drop=1.-smoothstep(rad*.65-edge,rad*.65+edge,length(q+vec2(-.058,.041)));
            float dryScatter=smoothstep(.74,.84,seed);
            float wet=bathHands258.z*clothEdge*(1.-foam*.81);
            coating+=wet*(.080+.29*drop*dryScatter);
            color=mix(color,color*.95+vec3(.07,.11,.12),wet*drop*dryScatter*.56);
        }
    }
    vec3 painted=color*fill+reflection*coating*(1.-.72*cavity);
    if(cookFx98 && assembly==102 && cameraClose98(world,eye)){
        const vec2 potCenter=vec2(-3.630,7.591);
        const vec2 panCenter=vec2(-3.630,7.300);
        float power=0.;
        vec2 scan=vec2(0.);
        float scale=0.,salt=0.,slick=0.;
        vec3 light98=vec3(.52,.38,.24);
        // The soup's authored cap faces downward; the explicit top Y, radial
        // bounds, and material pigment identify the real visible cap anyway.
        if(kind==49 && localPoint.y>1.04088 && localPoint.y<1.04112
            && all(equal(ivec3(tint*255.+.5),ivec3(207,150,88)))
            && kitchenCook.w>1.5 && kitchenCook.w<3.5 && kitchenCook.z>.13 && kitchenCook.x>.39){
            scan=localPoint.xz-potCenter;
            float r2=dot(scan,scan);
            power=smoothstep(.39,.78,kitchenCook.x)*smoothstep(.13,.64,kitchenCook.z)
                *(1.-smoothstep(.071*.071,.082*.082,r2));
            scale=61.;salt=.17;light98=vec3(.59,.46,.30);
        }
        if(fryState.x>.5 && fryState.w<.5 && fryState.y>.12 && cookFlow91.y>.5 && cookFlow91.x>.22){
            vec2 panScan=localPoint.xz-panCenter;
            float r2=dot(panScan,panScan);
            bool oil=abs(uv.x-40.)<.001 && kind==2 && localPoint.y>.9588 && localPoint.y<.9633
                && n.y>.75 && r2<.111*.111;
            bool egg=abs(uv.x-42.)<.001 && n.y>.74 && r2<.098*.098;
            bool batter=abs(uv.x-44.)<.001 && n.y>.65 && r2<.088*.088 && fryState.z<.5;
            if(oil || egg || batter){
                scan=panScan;
                float warm=smoothstep(.22,.64,cookFlow91.x);
                float activity101=smoothstep(.12,.9,fryState.y);
                power=warm*activity101*(oil?.59:egg?.69:.89);
                if(oil){
                    power*=smoothstep(.052*.052,.076*.076,r2)*(1.-smoothstep(.099*.099,.111*.111,r2));
                    slick=power*(.39+.28*sin(223.*scan.x-193.*scan.y-roomTime*2.3));
                }
                if(batter)power*=smoothstep(.85,2.3,fryState.y);
                scale=oil?88.:egg?110.:77.;
                salt=oil?.49:egg?.76:.28;
                light98=oil?vec3(.74,.55,.28):vec3(.64,.48,.32);
            }
        }
        if(power>.002){
            vec3 bead=cookBubble98(scan,scale,roomTime,salt);
            float localLight=.13+clamp(dot(painted,vec3(.22,.70,.08)),0.,1.);
            float nearFade=1.-smoothstep(1.15,1.95,distance(world,eye));
            painted*=1.-.125*bead.x*power*nearFade;
            painted+=light98*(.26*bead.y+.12*bead.z+.043*slick)*power*nearFade*localLight;
        }
    }
    if(fabric) {
        float rim=curtainFabric==1?.09:curtainFabric==2?.19:.15;
        painted+=mix(color,vec3(1.,.93,.89),.30)*grazing*grazing*bounceLight*rim;
        if(curtainFabric==2){
            // Nap points down the hanging panel; a broad directional sheen
            // follows the view and roll of each fold, never a glossy sharp spec.
            float nap=smoothstep(-.44,.50,n.y-.52*view.y);
            painted*=.89+.16*nap;
            painted+=color*vec3(.90,.96,1.)*grazing*(.04+.17*nap)*bounceLight;
        }else if(curtainFabric==3){
            // Soft daylight lifts the light cloth only. The backing is dense:
            // no alpha, shadow-mask, geometry, or visibility changes.
            painted+=color*vec3(.91,1.0,.98)*day*(.043+.062*grazing);
        }
    }
    if(polished){
        float fresnel=.056+.245*grazing*grazing;
        vec3 env;
        if(indirectMode==0 || (indirectMode==2 && (coating<=.27 || editing || world.y>=3.04))){
            float horizon=smoothstep(-.18,.19,reflected.y);
            env=mix(vec3(.336,.194,.143),vec3(.474,.634,.836),horizon)*bounceLight;
        }else if(indirectMode==2){
            float rough=mix(.21,.077,smoothstep(.35,.96,coating));
            if(craftBrass204) rough=mix(.177,.128,craftWear204);
            else if(craftNickel204) rough=mix(.113,.083,craftWear204);
            else if(tubWhite209) rough=mix(.147,.102,smoothstep(.25,.90,n.y));
            else if(basinWhite209) rough=mix(.120,.077,smoothstep(.22,.90,n.y));
            else if(toiletWhite209) rough=mix(.188,.151,smoothstep(.24,.93,n.y));
            else if(quartzWhite209) rough=.186;
            else if(craftGlaze204) rough=mix(.147,.096,smoothstep(.25,.90,n.y));
            env=transportProbe(world,reflected,transportRoom,rough,ceiling,lamp);
        }else{
            float horizon=smoothstep(-.18,.19,reflected.y);
            vec3 floorTone=transportRoom==3?vec3(.30,.43,.45):vec3(.35,.215,.15);
            vec3 wallTone=transportRoom==2?vec3(.65,.55,.43):vec3(.48,.63,.80);
            env=mix(floorTone,wallTone,horizon)*bounceLight;
        }
        if(kind==2) env*=mix(vec3(1.),tint,.56);
        painted+=env*coating*fresnel*(1.-cavity);
    }
    if(kind==22) painted+=vec3(.135,.251,.29)*(.41+.59*edge);
    // Keep the mint footprint high-contrast over both a dark mat and pale wood.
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
            vec3 decalInk=mix(vec3(.51,1.,.88),vec3(.085,.64,.54),smoothstep(.46,.82,dot(painted,vec3(.2126,.7152,.0722))));
            painted=mix(painted,decalInk,slot.w*pulse*(.76*outline+.20*ghost));
        }
    }
    // Same depth-tested surface effect as the mug; do not repaint frames
    // with no extra placements and do not draw a screen-space approximation.
    if(extraLandingCount124>0 && n.y>.91){
        float weight=0.,border145=0.;
        for(int i=0;i<extraLandingCount124;i++){
            vec4 slot=extraLanding124[i*2];
            if(abs(world.y-slot.y)>.011) continue;
            vec4 dims=extraLanding124[i*2+1];
            vec2 d=abs(world.xz-slot.xz);
            if(any(greaterThan(d,dims.xy+.022))) continue;
            float radius=max(min(dims.x,dims.y),.014);
            vec2 q=d-(dims.xy-vec2(.008));
            float sdf=dims.z>.5?length(max(q,vec2(0.)))+min(max(q.x,q.y),0.)-.008:
                (length(d/dims.xy)-1.)*radius;
            float aa=max(fwidth(sdf),.0014);
            float outline=1.-smoothstep(.001,.003+aa,abs(sdf));
            float ghost=1.-smoothstep(.0,aa,sdf);
            weight=max(weight,slot.w*(.76*outline+.20*ghost));
            float edge145=smoothstep(.001,.004+aa,sdf)*(1.-smoothstep(.007,.011+aa,sdf));
            border145=max(border145,edge145*slot.w);
        }
        float pulse=.91+.09*sin(roomTime*4.3);
        vec3 decalInk=mix(vec3(.51,1.,.88),vec3(.085,.64,.54),smoothstep(.46,.82,dot(painted,vec3(.2126,.7152,.0722))));
        vec3 key145=mix(vec3(.71,.95,.87),vec3(.03,.18,.16),smoothstep(.22,.57,dot(painted,vec3(.21,.72,.07))));
        painted=mix(painted,key145,min(.84,border145*1.2));
        painted=mix(painted,decalInk,weight*pulse);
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
    if(kind==10) painted=mix(painted,vec3(1.12,.934,.626),min(distance(world,bedsideBulb115)<.065?bedsideLevel115:lamp,1.));
    if(kind==26) painted=mix(painted,vec3(1.05,.814,.498),min(lamp,1.));
    if(kind==23){
        // The opal lens lights to the edge, not as a flat blown-out white disc.
        float rim=smoothstep(.14,.249,length(localPoint.xz));
        vec3 opal=mix(vec3(1.10,1.01,.838),vec3(.894,.754,.580),rim*.36);
        painted=mix(painted,opal,min(ceiling,1.));
    }
    if(kind==24){
        float pleat=.94+.06*cos(atan(world.z,world.x)*32.);
        painted=mix(painted,color*vec3(1.2,1.12,1.)*pleat,min(ceiling,1.)*.85);
    }
    if(assembly==86 && localPoint.y>.942 && localPoint.y<.952
        && localPoint.z>7.160 && localPoint.z<7.743 && (kind==49 || kind==2 || kind==0)){
        bool pot=localPoint.z>7.446;
        float z=pot?7.606:7.292;
        float heat=pot?kitchenCook.x:cookFlow91.x;
        float level=pot?cookFlow91.z:cookFlow91.y;
        vec2 ring=localPoint.xz-vec2(-3.630,pot?7.591:7.300);
        float hotBand=1.-smoothstep(.0015,.0045,abs(length(ring)-.108));
        painted+=vec3(.49,.078,.024)*heat*hotBand*.32;
        if(localPoint.x> -3.409 && localPoint.x< -3.373 && abs(localPoint.z-z)<.036){
            vec2 d=localPoint.xz-vec2(-3.392,z);
            float lampIndex=clamp(floor((d.y+.023)/.016),0.,2.);
            vec2 ledPos=vec2(d.x,d.y+.016*(1.-lampIndex));
            float led=1.-smoothstep(.0024,.0052,length(ledPos));
            painted+=step(lampIndex+.5,level)*led*vec3(.79,.31,.10);
            if(level<.5 && heat>.14){
                float legs=abs(abs(d.y)-.009);
                float sd=min(max(legs-.0015,abs(d.x)-.007),
                             max(abs(d.x)-.0015,abs(d.y)-.009));
                painted+=vec3(.72,.17,.046)*(1.-smoothstep(.001,.0025,sd))*smoothstep(.14,.32,heat);
            }
        }
    }
    // Downward bounce from the physical 0.50 m diffuser, concentrated on
    // the stove and adjacent worktop. No adjustment to ambient room lighting.
    if(hoodLamp100>.001 && (assembly==86 || assembly==100 || assembly==102) &&
        world.x> -3.94 && world.x< -3.07 && world.y>.853 && world.y<1.695 &&
        world.z>6.96 && world.z<7.94){
        vec3 lamp=vec3(-3.500,1.696,clamp(world.z,7.212,7.682));
        vec3 delta=lamp-world;
        float sq=dot(delta,delta);
        float facing=max(dot(n,delta)*inversesqrt(max(sq,.0001)),0.);
        float down=delta.y*inversesqrt(max(sq,.0001));
        vec2 spread=(world.xz-vec2(-3.61,7.447))/vec2(.50,.49);
        float influence=(1.-smoothstep(.14,1.,dot(spread,spread)))
            *smoothstep(.26,.71,down)*smoothstep(.015,.12,delta.y)
            *smoothstep(.853,.924,world.y);
        float pool=hoodLamp100*influence*(.22+.64*facing)/(1.+1.8*sq);
        painted+=vec3(1.,.89,.66)*(color*.50+vec3(.065,.060,.051))*pool;
    }
    if(assembly==86 && kind==2 && abs(localPoint.x+3.3975)<.0015 &&
        localPoint.y>1.729 && localPoint.y<1.745 && abs(localPoint.z-7.444)<.012){
        vec2 d=vec2(localPoint.y-1.737,localPoint.z-7.444);
        painted+=vec3(.51,.33,.144)*hoodLamp100*(1.-smoothstep(.0028,.0048,length(d)));
    }
    // Three quiet pilot lights on the hood's existing dark control panel.
    // Vent flow ramps independently of the menu selection.
    if(assembly==86 && localPoint.x> -3.403 && localPoint.x< -3.386
        && localPoint.y>1.728 && localPoint.y<1.746 && localPoint.z>7.48 && localPoint.z<7.55){
        float z=localPoint.z-7.492;
        float index=clamp(floor(z/.018+.50),0.,2.);
        float dotD=length(vec2(localPoint.y-1.737,z-index*.018));
        float spot=1.-smoothstep(.0026,.0041,dotD);
        float stepLight=smoothstep(.02,.28,pantry.z-.32*index);
        painted+=vec3(.186,.278,.112)*spot*stepLight;
    }
    if(assembly==103 && abs(uv.x+14.)<.01 && cookFx98){
        // Flow travels down the existing stream, without a new persistent FX draw.
        float longitudinal=clamp((localPoint.y-1.410)/.125,0.,1.);
        float band=.5+.5*cos(longitudinal*37.+roomTime*25.);
        float thin=pow(band,3.)*smoothstep(.01,.12,longitudinal);
        float glint=pow(max(0.,dot(reflected,normalize(vec3(.58,.32,.75)))),11.);
        painted+=vec3(.64,.78,.84)*barMix.z*(.09*thin+.14*glint);
    }
    if(assembly==103 && opacity>.004 && kind!=28){
        vec2 drop=coldDrops(localPoint);
        float light=clamp(.14+0.57*roomPower(world)+.24*skyLevel(),0.,1.);
        if(cookFx98 && uv.x>.5 && cameraClose98(world,eye)){
            vec3 q=localPoint-vec3(-3.53,1.41,4.22);
            float phase=fract(.115*roomTime+uv.x*.371);
            vec2 delta=vec2(q.z-.012-.00055*sin(phase*25.),q.y-.11+.083*phase*phase);
            float trail=1.-smoothstep(.0005,.0016,length(delta*vec2(1.,.56)));
            float glint=pow(max(0.,dot(reflect(-view,n),normalize(vec3(.61,.29,.74)))),19.);
            painted+=vec3(.77,.88,.93)*opacity*light*(.24*glint+.38*trail*sin(phase*3.14159));
        }
        painted=painted*(1.-drop.x*.036*opacity)+vec3(.40,.52,.57)*drop.y*opacity*light*.14;
    }
    // The refrigerator has two independent, softly switched internal LEDs.
    // Evaluate only inside the cabinet or on an inner door skin. Closed doors
    // never brighten the kitchen, and carried items receive ordinary room light.
    int fridgeLevel=world.y>=.797?1:0;
    float fridgeOpen=smoothstep(.025,.22,fridgeDoors[fridgeLevel]);
    bool insideStock=(assembly==108 && world.x>-3.88 && world.x< (world.y<.80?-2.92:-3.20) && world.z>3.81+fridgeShiftZ && world.z<4.62+fridgeShiftZ && world.y>.09 && world.y<2.00);
    bool fridgeInside=((assembly==86 || assembly==103) && world.x>-3.88 && world.x<-3.20 && world.z>3.81+fridgeShiftZ && world.z<4.62+fridgeShiftZ && world.y>.09 && world.y<2.00)||insideStock;
    bool fridgeInnerDoor=(assembly==98 || assembly==99) && localPoint.x<-3.19;
    bool doorBeverage=doorLed105>.001;
    if(fridgeOpen>.001 && (fridgeInside || fridgeInnerDoor || doorBeverage)) {
        vec3 lightAt=vec3(-3.77,fridgeLevel==1?1.94:.75,4.22+fridgeShiftZ);
        vec3 L=lightAt-world;
        float r2=dot(L,L);
        float localFalloff=.065/(.075+r2);
        float frontGate=fridgeInnerDoor?(assembly==99?.31+.15*cavityDark105:.31):doorBeverage?.63:1.;
        float diffuse=.26+.74*max(dot(n,L*inversesqrt(max(r2,.0001))),0.);
        // White cavity walls repeatedly scatter light. This mild enclosed
        // fill keeps lower shelf labels legible even in a dark apartment.
        float cavityFill=fridgeInnerDoor?(assembly==99?.08+.085*cavityDark105:.08):doorBeverage?.235*doorLed105:.185;
        // Diffuse side bounce from the two liner rails. No light outside the cavity.
        if(fridgeInside){
            float wallDistance=abs(world.z-(4.22+fridgeShiftZ));
            float rail=smoothstep(.14,.37,wallDistance);
            float depth=1.-smoothstep(-3.36,-3.15,world.x);
            cavityFill+=(.033+.075*rail)*depth*(fridgeLevel==0?1.32:1.);
        }
        float support=max(max(exp(-abs(world.y-1.696)*45.),exp(-abs(world.y-1.414)*45.)),exp(-abs(world.y-1.085)*45.));
        float junction=1.-smoothstep(.012,.112,min(world.x+3.81,min(world.z-3.86-fridgeShiftZ,4.58+fridgeShiftZ-world.z)));
        if(fridgeInside)painted*=1.-.15*support-.13*junction;
        painted*=1.-.28*fridgeContact101(world,n,assembly,localPoint);
        cavityFill*=1.-.35*support;
        painted+=color*vec3(.76,.91,1.05)*(diffuse*localFalloff*frontGate+cavityFill)*fridgeOpen;
        vec3 lens=abs(world-lightAt);
        if(fridgeInside && lens.x<.012 && lens.y<.015 && lens.z<.095) {
            painted=mix(painted,vec3(.88,.97,1.08),fridgeOpen*.93);
        }
    }
    if(assembly==106 && abs(uv.x-5.)<.08 && n.y>.58 && cookFx98 && cameraClose98(world,eye)){
        // Small bubbles collect at the edge of the moving fruit purée.
        vec2 q=localPoint.xz-vec2(-3.709,6.165);
        float foam=smoothstep(.030,.051,length(q));
        vec2 cell=fract(q*182.)-.5;
        float bead=1.-smoothstep(.10,.23,length(cell));
        painted=mix(painted,painted*.68+vec3(.32,.29,.22),foam*(.22+.58*bead));
    }
    if(assembly==107){
        int tag=int(uv.x+.5);
        if(tag==3) painted=max(painted,vec3(.34,.80,.66));
        else if(tag==4 && microwaveState.w>.9)painted=mix(painted,vec3(.43,.89,.72),.57);
        else if(tag==5)painted=mix(painted,vec3(.86,.93,.76),microwaveState.w*.92);
    }
    if((assembly==107 || assembly==102) && microwaveState.w>.001 &&
        world.x>-3.798 && world.x<-3.530 && world.y>1.270 && world.y<1.503 &&
        world.z>4.439 && world.z<4.731){
        vec3 l=vec3(-3.652,1.492,4.661)-world;
        float square=dot(l,l);
        float facing=.20+.80*max(dot(n,l*inversesqrt(max(.0001,square))),0.);
        painted+=color*vec3(1.,.94,.78)*microwaveState.w*facing*.016/(.028+square);
    }
    // Printed aluminium rather than plastic: physically motivated roughness and
    // different lacquer finishes, fitted to the room's actual light sources.
    // Keep cheap broad reflection at a distance; microdetails only within reach.
    if(assembly==103 && uv.x>.5 && uv.x<14.5 && uv.y>=13.99 && uv.y<15.30){
        int id=int(uv.x+.5)-1;
        bool monster=id<4 || id>=9;
        if(monster){
            vec3 q=localPoint-vec3(-3.53,1.410,4.22);
            bool printed=kind==49 && q.y>(id==3?.0057:(id==11||id==13)?.0071:id==12?.0061:.0077) && q.y<(id==3?.1056:(id==11||id==13)?.1310:id==12?.1124:.1418);
            float rough=id==2?.42:id==10?.32:id==1?.24:id==9?.27:id==3?.26:(id==11||id==13)?.17:id==12?.20:.18;
            if(!printed)rough=.22;
            float broad=windowImage(world,reflected,gap,rough*.40+.035);
            float power=clamp(.15+roomPower(world)*.67+.22*skyLevel()+.29*fridgeOpen,0.,1.);
            vec3 d=normalize(vec3(-2.30,2.40,6.1)-world);
            float sheen=pow(max(0.,dot(reflected,d)),mix(66.,13.,rough))*power;
            float edge=pow(grazing,2.3)*power;
            if(id==11 || id==12 || id==13){
                float rstrip=pow(max(0.,dot(normalize(reflected.xz+vec2(.00001,0.)),normalize(vec2(.72,.68)))),28.);
                painted+=vec3(.67,.76,.85)*rstrip*(.18+.09*(id==11||id==13?1.:0.))*power;
            }
            painted+=vec3(.54,.63,.70)*(sheen*(printed?.24:.38)+broad*day*(printed?.070:.13)+edge*.046);
            if(distance(eye,world)<.91 && cookFx98){
                float ang=atan(q.z,q.x)*.0305;
                float grainF=sin(ang*7350.+.51*sin(q.y*2810.))*sin(q.y*6390.);
                float aa=1.-smoothstep(.07,.36,max(fwidth(ang)*1100.,fwidth(q.y)*1100.));
                float emboss=printed?(id==2||id==10?.038:.020):.014;
                painted*=1.+grainF*aa*emboss;
                // Subtle satin fingerprints only on glossy lacquer, not a noisy overlay.
                float grip=exp(-pow((q.y-.063)/.023,2.)-pow((ang+.031)/.017,2.));
                float ridges=.5+.5*sin(3700.*sqrt(pow(ang+.031,2.)+pow((q.y-.067)*.66,2.)));
                float fine=(1.-smoothstep(.00016,.0011,fwidth(ang)+fwidth(q.y)))*ridges;
                painted+=vec3(.12,.14,.16)*grip*fine*sheen*(1.-rough)*.08;
                if(opacity>.01){
                    vec2 bead=coldDrops(localPoint);
                    painted+=vec3(.30,.39,.44)*bead.y*opacity*power*.24;
                    painted*=1.-bead.x*opacity*.035;
                }
            }
        }
    }
    // Brushed, rolled metal should read as aluminium rather than white plastic.
    if(assembly==103 && kind==2 && uv.y>=13.99 && uv.y<15.30){
        float brightMetal=smoothstep(.45,.76,valueOf(tint));
        float viewSpec=pow(max(0.,dot(reflected,normalize(vec3(.63,.31,.59)))),23.);
        float light=clamp(.12+.5*roomPower(world)+.26*skyLevel()+.22*fridgeOpen,0.,1.);
        painted*=mix(.96,.77,brightMetal);
        painted+=vec3(.47,.51,.52)*viewSpec*light*.22;
    }
    // Compress only the highlights, so the grain survives overlapping light pools.
    float rawPeak=max(painted.r,max(painted.g,painted.b));
    vec3 reference=painted;
    if(rawPeak>.84){
        vec3 excess=max(painted-vec3(.84),vec3(0.));
        reference=min(painted,vec3(.84))+excess/(1.+6.25*excess);
    }

    // The bedroom's inner west plaster sits exactly on x=-2.94. Float interpolation
    // crosses an exact compare at that plane, so adjacent pixels took different highlight
    // curves when daylight overlapped the pendant. Select that one face as a whole.
    bool westBedroomPlaster172=!hall && kind==14 && abs(world.x+2.94)<.004 && abs(n.x)>.91;
    // x=1.8 is not a physical edge. Crossfade the same tone curves across wall,
    // ceiling and continuous trim, keeping the original far-side values.
    float bedroomToneZone172=(world.x>-2.94 || westBedroomPlaster172)
        ? (1.-smoothstep(1.64,1.96,world.x)) : 0.;
    float toneZone172=hall ? (world.x<4.?1.:0.) : bedroomToneZone172;
    if(toneZone172>0. && !editing && day>.04 && kind!=22){
        // A neutral luminance roll-off keeps daylight weave and warm woods
        // out of the nearly-flat, per-channel highlight shoulder.
        float lum=dot(painted,vec3(.2126,.7152,.0722));
        if(lum>.69 || lum<.00001 || rawPeak>.84){
        float shoulder=max(lum-.69,0.);
        float displayLum=min(lum,.69)+shoulder/(1.+3.39*shoulder);
        vec3 displayRgb=painted*(displayLum/max(lum,.00001));
        // Move only out-of-gamut highlights toward that same luminance.
        float peak=max(displayRgb.r,max(displayRgb.g,displayRgb.b));
        float gamut=min(1.,(.995-displayLum)/max(peak-displayLum,.00001));
        gamut*=1.-.29*smoothstep(.70,.93,displayLum);
        displayRgb=mix(vec3(displayLum),displayRgb,gamut);
        painted=mix(reference,displayRgb,(hall?.68:.58*toneZone172)*smoothstep(.04,.72,day));
        }else painted=reference;
    }else{
        painted=reference;
    }
    if(kind!=14 && kind!=11 && kind!=47 && !(kind>=51 && kind<=53) && !wood)
        painted=mix(painted,painted*vec3(.56,.59,.78),edge*(polished?.28:.49));
    // This only tints the actual inward-facing porcelain, not the outer WC or the seat.
    if(toiletFlow258.x>.001 && assembly==0 && kind==49 && world.y>.269 && world.y<.411
       && world.x>4.97 && world.x<5.326 && world.z>4.845 && world.z<5.341){
        vec2 d=world.xz-vec2(5.148,5.091);
        float r=length(d), angle=atan(d.y,d.x+1.e-6);
        float wall=wcRim258(world.y,angle);
        bool inward=dot(n.xz,d)<-.13*r;
        if(inward && abs(r-wall)<.0068 && world.y>mix(.268,.313,toilet202.z)-.001){
            float arc=angle*.159154943;
            float h=clamp((.412-world.y)/.146,0.,1.);
            float bent=arc+(0.023+toiletFlow258.y*.046)*h*h;
            float band=abs(fract(bent*21.+.18)-.5);
            float stripe=1.-smoothstep(.053,.15,band);
            float adv=fract(h*2.65-roomTime*(2.3+toiletFlow258.x*2.4)+.25);
            float runner=.26+.74*smoothstep(.18,.82,adv);
            float masking=smoothstep(.002,.031,.411-world.y)*(1.-smoothstep(.71,1.,h));
            float wt=toiletFlow258.x*stripe*runner*masking;
            vec3 reflected=painted*vec3(.86,.94,.97)+vec3(.12,.126,.124)*(.36+.64*ceiling);
            painted=mix(painted,reflected,wt*.64);
        }
    }
    result=vec4(painted*alpha,alpha);
}
