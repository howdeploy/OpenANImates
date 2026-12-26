layout(location=0) in vec3 point;
layout(location=1) in vec3 normal;
layout(location=2) in vec2 uv0;
layout(location=3) in vec3 pigment;
layout(location=4) in vec2 bindingIds;
layout(location=5) in vec2 occlusion;
uniform mat4 vp, cup, hand, body, support, pot;
uniform mat4 games[3], books[2], ashtray, lighter, packBox, cigarette;
uniform mat4 chessBoard, chessLid;
uniform vec4 men[32];
uniform int pieceBase;
uniform vec4 lounge, opponent, liquid, serving, smoking, props;
uniform float roomSash; // signed displacement in metres, lounge.z remains the wind factor
uniform vec3 eye;
uniform vec4 smokeTrail[13];
uniform vec4 home;
uniform vec4 bathLiner204;
uniform float bathBridge203; // 0: stored away; 1: on the actual tub rim
uniform float bathPrivacy203;
uniform vec4 throwMotion; // hood yaw, pitch, loose-edge lag, signed shoulder pressure
uniform vec4 guestRows[21]; // centre, half-width, arch. First w is the pull.
uniform vec4 dining; // signed Z travel and cushion load for each dining chair
uniform vec4 zones; uniform vec4 deskRig141;
uniform float hallCurtain;
uniform float hallCurtainLag;
uniform vec4 curtainDynamics;
uniform vec4 water;
uniform vec2 fridgeDoors;
uniform vec4 microwaveState; // door, disc rotation, seconds, internal lamp
uniform vec4 foodState,foodDrawers,foodUnpack;
uniform vec3 foodLidPivot;
uniform mat4 foodTransform;
const float fridgeShiftZ=-0.350; // matched to the baked fridge case and Rust controls
uniform int fridgeNoteMask;
uniform vec4 kitchenCabinetDoors;
uniform vec4 bathAccess192;
uniform float basinTail49;
uniform float bathMakeup205;
uniform mat4 bathServiceTowel204;
uniform vec4 bathDaily203;
uniform vec4 bathSoap241;
uniform mat4 bathKit204[7];
uniform vec4 bathKitState204;
uniform float bathService229;
uniform vec4 toilet202; // seat, lid, water level, agitation
uniform vec2 toiletPress202; // half, full
uniform vec3 toiletFlow258;
uniform float kitchenCabinetEnd;
uniform mat4 kitchenTray,utensil115;
uniform vec4 mealLanding[16];
uniform mat4 bevMatrix;
uniform vec4 bevState;
uniform vec4 bevSites[15];
uniform vec4 barMix,barFlavor,barMove;
uniform bool cookFx98;
uniform vec4 sourceFill[3];
uniform int exactLiquidId127;
uniform vec4 barInk;
uniform vec3 barStreamInk;
uniform vec4 bevChill[4];
uniform vec2 coldFog;
uniform vec4 surfaceTilt,mixes;
uniform vec4 applianceState[3];
uniform mat4 applianceTransfer;
uniform vec4 fronts,baking,drinks,pantry;
uniform vec4 kitchenVapor,kitchenBowlVapor,kitchenDishVapor;
uniform vec4 fryState;
uniform vec4 teaState, teaSip;
uniform vec4 heldPour120;
uniform mat4 heldSource120;
uniform vec4 teaPrep108,teaCargo108,teaPacket108;
uniform bool brewHandsOnly109;
uniform vec2 prep101;
uniform vec4 prepState;
uniform vec4 kitchenCook;
uniform vec4 cookFlow91; // level, duck visibility, player soaking, companion bathing
uniform bool tubFilling;
uniform float bathPlug258;
uniform mat4 bathDoseSea258,bathDoseYuzu258;
uniform vec4 bathAdditive258;
uniform vec4 bathFoamHand258;
uniform float showerFlow;
uniform vec4 towelLaundry225;
uniform vec4 bathWarmer222;
uniform mat4 handset205;
uniform vec4 bathTube205;
uniform vec4 bathMixer203; // outlet, flow strength, temperature, manual spout
uniform vec4 bathHit258;
uniform vec4 bathGlass258;
uniform vec4 bathWater49; // visible outlet, eased pressure, eased valve, terminal drain
uniform vec3 bathWet204;

uniform mat4 bathToys[2];
uniform vec4 splashes[2];
uniform bool southStage;
uniform float roomTime, packFold;
uniform mat4 remoteModel;
uniform mat4 phoneModel;
uniform vec4 phoneState;
uniform mat4 lampArm, deskLamp;
uniform vec4 computer, buttons;
uniform vec4 lights, joints, contact, freeContact, drawers, seated;
uniform vec4 wardrobeMotion;
uniform vec4 bedMotion;
flat out int finishSlot;
float quiltHeight(vec3 q){
    float x=q.x+2.50-.052*sin(bedMotion.x);
    float across=exp(-x*x*12.)*smoothstep(-2.87,-2.65,q.x);
    float chest=smoothstep(-.44,.40,q.z)*(1.-smoothstep(.68,1.16,q.z));
    float knees=.080*exp(-13.*(q.z+.02)*(q.z+.02));
    float folds=.009*sin(38.*x+q.z*6.)+.005*cos(21.*q.z-17.*x);
    // Weight of the quilt falls away from the neck and pillow.
    float hem=1.-smoothstep(.92,1.22,q.z);
    return across*hem*(.100+.125*chest+knees+folds+.004*bedMotion.z*chest);
}
uniform vec2 overhead; // ceiling output and wall rocker angle
uniform int shadowPass;
uniform vec2 carried;
centroid out vec3 localPoint;
centroid out vec3 world, tint, N;
centroid out vec2 uv;
centroid out vec2 visibility;
flat out int kind;
flat out int foodArtId;
flat out int assembly;
flat out float opacity;
mat2 bend(float a){
    float c=cos(a), s=sin(a);
    return mat2(c,s,-s,c);
}
float throwSpan(){
    return .55+.225*smoothstep(1.,2.,home.z);
}
// In the seated mesh's local frame, -Z runs from the hips to the toes.
// The sides fall past the ribs, leaving the back open against the cushion.
vec3 wrapThrow(vec2 st) {
    const float pi=3.14159265;
    float u=2.*st.x-1., v=st.y, s=v*throwSpan();
    float hips=.72+seated.y;
    float chest=smoothstep(1.,2.,home.z), waist=smoothstep(.34,.55,s);
    float angle=u*mix(1.34,mix(1.89,2.24,chest),waist);
    vec2 radial=vec2(sin(angle),-cos(angle));
    float sides=smoothstep(.46,.93,abs(u))*(1.-waist*chest);
    float lag=throwMotion.z;
    float folds=.0068*sin(5.*pi*u+4.*v+lag)+.0036*sin(9.*pi*u-5.*v)
        +.0019*cos(14.*pi*u+2.*v);
    float binding=.006*sin(pi*smoothstep(.946,1.,v));
    vec3 p;
    if(s<.55){
        // Slippers, shins, kneecaps and thighs. Bridge the space between
        // the legs and let the two free edges fall onto the seat.
        float instep=1.-smoothstep(0.,.079,s);
        vec2 profile;
        if(s<.215){
            float t=s/.215;
            profile=vec2(mix(.066,hips-.149,t),-.506-.165*instep);
        }else if(s<.342){
            float t=(s-.215)/.127;
            vec2 k=vec2(hips-.039,-.482);
            profile=mix(mix(vec2(hips-.149,-.506),k,t),mix(k,vec2(hips+.006,-.351),t),t);
        }else{
            float t=(s-.342)/.208;
            vec2 k=vec2(hips+.111,-.221);
            profile=mix(mix(vec2(hips+.006,-.351),k,t),mix(k,vec2(hips+.125,-.147),t),t);
        }
        float knee=smoothstep(.19,.32,s);
        p.x=radial.x*mix(.278+.060*knee,.244,waist);
        float hollow=(1.-smoothstep(.0,.137,abs(p.x)))*(1.-waist);
        p.yz=profile;
        p.z+=mix(.067,.153,waist)*(1.+radial.y)+.112*instep*sides;
        p.z+=(.019*hollow-folds-.046*lag)*(1.-knee);
        float shin=1.-smoothstep(.045,.098,abs(abs(p.x)-.14));
        p.z=mix(p.z,min(p.z,profile.y+.012),shin*(1.-knee));
        p.y+=knee*(folds+binding-.028*hollow)-sides*(.026+.131*knee);
        // The hands settle under the sheet in the hooded pose.
        vec2 palmOffset=(vec2(abs(p.x),p.z)-vec2(.138,-.248))/vec2(.094,.151);
        float tuck=smoothstep(2.28,2.88,home.z)*(1.-smoothstep(.50,.55,s));
        p.y+=.043*tuck*(1.-smoothstep(.0,1.18,dot(palmOffset,palmOffset)));
        p.y+=.031*lag*(1.-v)*(1.-waist);
        p.y=max(p.y,mix(.036,hips-.035,smoothstep(-.465,-.414,p.z)));
    }else{
        float rise=clamp((s-.55)/.225,0.,1.);
        float chestFold=sin(pi*rise);
        p.x=(.244+.012*chestFold-.011*rise)*radial.x;
        p.z=.006+.153*radial.y;
        p.y=hips+.125+rise*(.276+.093*radial.x*radial.x+.014*u);
        p.y-=sides*.157*(1.-rise);
        p.z-=chestFold*(.026+.004*sin(roomTime*1.67));
        p.xz+=radial*(folds+binding)*rise;
        p.y+=(folds+binding)*(1.-rise);
        float press=max(0.,throwMotion.w*radial.x)*rise;
        p.y-=.036*press;
        p.x-=.019*radial.x*press;
    }
    return p;
}

// Both lapels ride outside the torso sheet. Each one stays on its own
// half of the ellipse, even under pressure or when the head turns.
vec3 shawl(vec2 st){
    float u=2.*st.x-1., v=st.y, side=sign(u);
    float hips=.72+seated.y;
    float q=min(1.,2.*abs(u)), end=max(0.,2.*abs(u)-1.);
    float rise=smoothstep(1.,2.,home.z);
    float spread=smoothstep(.47,1.,rise);
    float hood=clamp(home.z-2.,0.,1.);
    float lift=smoothstep(.02,.81,hood);
    float over=mix(smoothstep(.62,1.,hood),1.,smoothstep(.48,1.,q));
    float a=1.5707963*q, x=sin(a);
    float bow=cos(a)*(1.+.38*x*x);
    float loose=sin(3.141593*end);
    float pressure=max(0.,side*throwMotion.w)*smoothstep(.54,1.,q)*(1.-end);
    float crease=.006*sin(23.*u+4.*v+throwMotion.z)+.003*cos(39.*u-6.*v);
    float angle=mix(2.42,.95,v)-(.799+.021*side)*smoothstep(.01,1.,end);
    vec2 arc=vec2(sin(angle),-cos(angle));
    vec2 rim=vec2(.293-.013*pressure,.220)+crease+.008*loose;
    rim*=arc;
    rim.y-=.014;
    float front=mix(.162-.077*v,.149-.407*v,over);
    vec3 p=vec3(side*rim.x*x,hips+.508+bow*mix(.047,.306-.050*v*v*v*v,lift),
        mix(front,rim.y,x*x));
    p.y-=(.254+.068*v+.016*side)*end-.028*loose*(1.-v)+.037*pressure;
    p.y+=crease+.004*sin(3.141593*smoothstep(.90,1.,v));
    // Shear the free crown, not the anchored skirt of the hood. A rigid
    // yaw with a fading angle turned the inner rows back through the hems.
    float follow=lift*(1.-x*x);
    p.x-=follow*clamp(throwMotion.x*(front+.022),-.074,.074);
    p.y-=follow*throwMotion.y*(front+.022)*.67;
    if(home.z<2.){
        vec3 folded=wrapThrow(vec2(.02+.96*st.x,(.410+.131*v)/throwSpan()));
        folded.y+=.014;
        float liftFront=smoothstep(0.,.56,rise);
        vec3 raised=vec3(.31*sin(1.54*u),hips+.526+.048*v,
            -.235+.176*(1.-cos(1.54*u))-.04*v);
        p=mix(mix(folded,raised,liftFront),p,spread);
        // Keep the loose points outside the chest while passing the collar.
        vec2 radius=vec2(.280,.204);
        vec2 ring=(p.xz+vec2(0.,.014))/radius;
        float d=length(ring);
        float guard=smoothstep(.105,.157,p.y-hips)*(1.-smoothstep(.492,.513,p.y-hips))
            *(1.-smoothstep(.82,1.,spread));
        p.xz+=radius*ring*(max(0.,1.-d)*guard/max(d,.001));
    }
    return p;
}

vec3 sectionPoint(int row,vec2 arc){
    int i=3*clamp(row,0,6);
    return guestRows[i].xyz+arc.x*guestRows[i+1].xyz+arc.y*guestRows[i+2].xyz;
}

vec3 guestThrow(vec2 st,bool fold){
    float u=st.x*2.-1., v=st.y;
    if(fold) v=.792+.202*v-.035*cos(3.5*u+.6)*(1.-v);
    float t=6.*v, a=u*mix(1.65,2.13,smoothstep(.25,.91,v));
    float ripple=.036*sin(15.*u+4.*v)+.017*cos(29.*u-5.*v);
    vec2 arc=vec2(sin(a),cos(a))*(1.+ripple+(fold?.087:0.));
    // Catmull-Rom through the actual IK contacts, including hanging shins.
    int i=min(5,int(t));
    vec3 b=sectionPoint(i,arc), c=sectionPoint(i+1,arc);
    vec3 m=.5*(c-sectionPoint(i-1,arc)), n=.5*(sectionPoint(i+2,arc)-b);
    float f=t-float(i);
    vec3 p=mix(b,c,f*f*(3.-2.*f))+f*(1.-f)*((1.-f)*m-f*n);
    float fall=smoothstep(.54,1.,abs(u));
    p.y-=fall*(.086+.012*sin(13.*v+3.*u));
    p.y=max(p.y,mix(.515,.041,smoothstep(1.376,1.51,p.x)));
    if(fold) p.y+=.007+.005*sin(3.141593*st.y);
    return p;
}

vec3 drapedPoint(vec2 st,bool guest,bool fold){
    if(guest) return guestThrow(st,fold);
    return (body*vec4(fold?shawl(st):wrapThrow(st),1.)).xyz;
}
// Height and both partial derivatives. Water and foam ride the same waves.
vec2 bathFixture192Widths(float h){
    // Measured inner enamel loops from the local Bath mesh. Linear between
    // sculpted cross sections, without the old oversized constant at low fill.
    vec2 w=mix(vec2(.199,.619),vec2(.229,.655),clamp((h-.118)/.006,0.,1.));
    w+=vec2(.034,.035)*clamp((h-.124)/.017,0.,1.);
    w+=vec2(.017,.047)*clamp((h-.141)/.030,0.,1.);
    w+=vec2(.022,.043)*clamp((h-.171)/.054,0.,1.);
    w+=vec2(.025,.050)*clamp((h-.225)/.155,0.,1.);
    w+=vec2(.026,.048)*clamp((h-.380)/.160,0.,1.);
    return w;
}
vec2 bathShower202Footprint(vec2 p);
float bathShower202Landing(vec2 p);
float bathPressure258(){
    return smoothstep(.44,1.,bathWater49.y);
}
vec2 bathSpoutSpot258(){
    vec2 reach=mix(vec2(-.027,.027),vec2(-.070,.067),bathPressure258());
    reach*=mix(1.,.46,smoothstep(.03,.86,water.x));
    return bathShower202Footprint(vec2(6.221,5.22)+reach);
}
vec2 bathHandSpot49(){
    vec3 nozzle=(handset205*vec4(6.376,1.609,5.415,1.)).xyz;
    vec3 jet=normalize(mat3(handset205)*vec3(-1.,0.,0.));
    float reach=clamp((nozzle.x-5.93)/max(.66,-jet.x),.14,.53);
    return bathShower202Footprint(nozzle.xz+jet.xz*reach*mix(.73,1.18,bathPressure258())+vec2(.012,.027));
}
vec3 bathRing49(vec2 q,float amp,float speed,float k,float falloff){
    float r=max(length(q),.004), ph=k*r-roomTime*speed;
    float e=amp*exp(-r*falloff)*smoothstep(.018,.050,r);
    return vec3(e*sin(ph),e*(k*cos(ph)-falloff*sin(ph))*q/r);
}
vec3 tubWave(vec2 p,bool pouring){
    vec2 d=p-vec2(6.052,5.808);
    float a=dot(d,vec2(8.,13.))+roomTime*1.77;
    float b=dot(d,vec2(21.,-7.))-roomTime*2.14;
    vec3 wave=vec3(.0011*sin(a)+.0007*sin(b),vec2(.0088,.0143)*cos(a)+vec2(.0147,-.0049)*cos(b));
    if(pouring){
        vec2 hit=bathSpoutSpot258();
        wave+=bathRing49(p-hit,.0044*max(.20,bathWater49.y),16.2,67.,4.55);
    }
    if(bathWater49.x<1.5 && bathWater49.z>.015){
        bool hand=bathWater49.x>.5;
        float power=bathWater49.z*bathWater49.y;
        if(hand){if(bathHit258.w<1.5)wave+=bathRing49(p-(bathHit258.w>.5?bathHit258.xz:bathHandSpot49()),.00395*power,16.3,72.,5.25);}
        else{
            wave+=bathRing49(p-vec2(6.117,5.22),.0023*power,18.7,90.,5.3);
            wave+=bathRing49(p-vec2(6.029,5.323),.0016*power,14.3,102.,6.8);
        }
    }
    for(int i=0;i<2;++i){
        vec4 hit=splashes[i];
        if(hit.w<=0.)continue;
        vec2 v=p-hit.xy;float r=length(v),u=r-.61*hit.z;
        float fade=hit.w*(1.-smoothstep(.0,1.18,hit.z))*exp(-140.*u*u)*exp(-2.7*r);
        float h=sin(64.*u);
        wave+=.011*fade*vec3(h,(64.*cos(64.*u)-(280.*u+2.7)*h)*v/max(r,.005));
    }
    wave*=smoothstep(.0,.155,water.x);
    if(bathWater49.w>.003){
        vec2 q=p-vec2(6.052,5.289);
        float rr=dot(q,q),sigma=.054;
        float depth=min(.012,max(.0010,.12+.31*water.x-.119));
        float c=depth*bathWater49.w*exp(-rr/(sigma*sigma));
        wave+=vec3(-c,2.*c*q/(sigma*sigma));
    }
    return wave;
}
// Bath202: recover the dry enamel height beneath a falling drop.

vec3 hoseCubic205(vec3 a,vec3 b,vec3 c,vec3 d,float t){
    float s=1.-t;return a*s*s*s+b*3.*s*s*t+c*3.*s*t*t+d*t*t*t;
}
vec3 hoseRest205(float t){
    vec3 a=vec3(6.400,.753,5.282),c=vec3(6.443,.645,5.422),b=vec3(6.441,1.312,5.462);
    if(t<=.39)return hoseCubic205(a,vec3(6.4,.678,5.284),vec3(6.430,.645,5.362),c,t/.39);
    return hoseCubic205(c,vec3(6.478,.645,5.584),vec3(6.477,.975,5.575),b,(t-.39)/.61);
}
vec3 hoseBend205(float t){
    float k=sin(3.14159265359*clamp((t-.15)/.85,0.,1.));
    return hoseRest205(t)+bathTube205.xyz*smoothstep(.28,1.,t)+vec3(0.,0.,bathTube205.w*k*k);
}
vec3 hoseRotate205(vec3 v,vec3 a,vec3 b){
    vec3 r=cross(a,b);
    return v + cross(r,v) + cross(r,cross(r,v))/max(.001,1.+dot(a,b));
}
float bathShower202Dry(vec2 p){
    vec2 d=abs(p-vec2(6.052,5.808));
    float lo=.116,hi=.171;
    for(int k=0;k<7;k++){
        float y=(lo+hi)*.5;
        if(dot(pow(d/bathFixture192Widths(y),vec2(3.125)),vec2(1.))>1.) lo=y;
        else hi=y;
    }
    return hi+.0015;
}
vec2 bathShower202Footprint(vec2 p){
    vec2 c=vec2(6.052,5.808);
    vec2 w=bathFixture192Widths(.158)-vec2(.009);
    vec2 d=p-c;
    return c+d/max(1.,pow(dot(pow(abs(d/w),vec2(3.125)),vec2(1.)),.32));
}
float bathShower202Landing(vec2 p){
    float dry=bathShower202Dry(p);
    if(water.x<.001) return dry;
    float h=mix(.12,.43,water.x);
    vec2 d=(p-vec2(6.052,5.808))/(bathFixture192Widths(h)-vec2(.0025));
    float r=length(pow(abs(d),vec2(1.5625)));
    float wave=tubWave(p,tubFilling && water.x<.999).x*(1.-smoothstep(.81,.98,r));
    return max(dry,h+wave+.00035);
}
float curtainSpan(float v,float closure){
    return mix(.422+.213*v+.064*sin(v*6.283185307),2.508,closure);
}

vec3 curtainLegacyPanel(float side,float u,float v,float closure){
    float w=curtainSpan(v,closure);
    float fullness=.0675*sqrt(max(0.,1.-pow(w/2.54,1.72)));
    fullness*=mix(.49,1.,smoothstep(0.,.236,v))*mix(1.,.63,smoothstep(.756,1.,v));
    float wave=6.283185307*(10.*u/.985+.12*sin(6.283185307*5.*u/.985)+.044*v*sin(6.*u+5.*v)*sin(3.14159265*u));
    float paired=.88+.12*cos(6.283185307*5.*u/.985+3.*v);
    float top=2.723+.002*cos(wave);
    float bottom=.034+.006*cos(wave)+.0025*sin(13.*u);
    float hem=.0032*exp(-pow(abs((v-.981)/.012),2.));
    float lead=smoothstep(.989,1.,u);
    return vec3(1.23+side*(2.49-u*w),
                mix(top,bottom,v)-.005*pow(abs(sin(wave*.5)),2.)*v*(1.-v),
                9.548-fullness*paired*(1.-cos(wave))-.014*pow(v,1.15)-hem+.013*side*closure*lead);
}

// Supported double pleats: rigid ring attachment points, softer lower cloth.
vec3 curtainPanel(float side,float u,float v,float closure){
    const float tau=6.283185307;
    float w=curtainSpan(v,closure);
    // Fixed-length cloth is gathered into the stack, never ironed flat at close.
    float bodyDepth=mix(.092,.063,closure*closure)+.011*sin(2.35*v);
    float fall=mix(.36,1.,smoothstep(.015,.33,v));
    float hemFall=mix(1.,.82,smoothstep(.73,1.,v));
    float edgeDepth=mix(.77,1.,smoothstep(.0,.057,u))
                   *(1.-smoothstep(.918,.961,u));
    float pair=tau*5.*u/.985;
    // The variation vanishes at the heading so that all eyes stay on the rod.
    float phase=2.*pair+.20*sin(pair)
               +v*(.19*sin(7.2*u+3.6*v+side*.52)+.11*sin(23.6*u-2.3*v));
    float weight=.94+.06*cos(pair+1.7*v+side*.21);
    float fold=max(0.,1.-cos(phase));
    float slack=v*v*(1.-smoothstep(.10,.85,closure));
    float sideLag=.004*slack*sin(8.7*u+side*.68)*sin(3.14159265*u);
    float leading=mix(smoothstep(.985,.997,u),smoothstep(.933,.957,u),smoothstep(.0,.14,v));
    float lap=smoothstep(.91,1.,closure)*leading;
    float top=2.723+.002*cos(2.*pair);
    float bottom=.034+.0042*cos(phase)+.0035*sin(13.*u+side*.62);
    float facing=.0028*exp(-pow(abs((v-.973)/.017),2.));
    return vec3(1.23+side*(2.49-u*w+sideLag),
                mix(top,bottom,v)-.005*fold*v*(1.-v),
                9.548-bodyDepth*weight*fold*fall*hemFall*edgeDepth
                -.014*pow(v,1.15)-facing+.016*side*lap);
}

vec3 curtainLegacyTangent(float side,float u,float v){
    return normalize(curtainLegacyPanel(side,min(1.,u+.001),v,0.)
                   - curtainLegacyPanel(side,max(0.,u-.001),v,0.));
}

vec3 curtainTangent(float side,float u,float v,float closure){
    return normalize(curtainPanel(side,min(1.,u+.001),v,closure)
                   - curtainPanel(side,max(0.,u-.001),v,closure));
}

vec3 hallCurtainPanel(float side,float u,float v,float closure,float lag){
    vec3 current=curtainPanel(side,u,v,closure);
    float stack=1.-smoothstep(.035,.34,closure);
    if(stack<=0.) return current;
    vec3 heading=curtainPanel(side,u,0.,closure);
    // A gathered cloth roll has broad crowns; redistributing X at the
    // crowns avoids the sub-millimetre curvature of a fixed-width sine.
    // Heading, endpoints and the closed panel retain their authored shape.
    float pair=6.283185307*5.*u/.985;
    float pairSin=sin(pair);
    float phase=2.*pair+.20*pairSin+.075*side*pairSin*pairSin;
    float wave=sin(phase);
    float crown=wave*(1.17-.17*wave*wave);
    float amplitude=.052*(.93+.052*cos(pair)+.018*side*pairSin);
    amplitude*=mix(.82,1.,smoothstep(.0,.067,u))*mix(1.,.75,smoothstep(.94,1.,u));
    float roll=9.548-amplitude*crown*(.80+.20*crown);
    float tape=smoothstep(0.,.156,v);
    float edge=smoothstep(0.,.023,u)*(1.-smoothstep(.980,1.,u));
    // Keep the crown radius wide at rest, without adding a backward
    // fold when the original signed inertial state compresses the stack.
    float redistribution=1.-smoothstep(0.,.064,abs(lag));
    float plumb=heading.x+side*.00480*wave*cos(phase)*edge*tape*redistribution;
    float sag=.006*(.5-.5*cos(pair))*(1.-tape);
    float weighted=.034+.0022*pairSin;
    vec3 vertical=vec3(plumb,mix(heading.y,weighted,v)-sag,mix(9.548,roll,tape));
    return mix(current,vertical,stack);
}
// Packed radial coordinates arrive in normal.xy on the new hem strip.
// The extra strip is opaque cloth, not a tube for an unrelated material.
vec3 curtainHem85(vec3 centre,vec3 tangent,float side,vec2 radial,float strength,
                  float lag,float u,bool cap,out vec3 n){
    vec3 face=normalize((-side)*cross(tangent,vec3(0.,-1.,0.)));
    float thin=1.-.982*smoothstep(.012,.045,abs(lag));
    float depth=.0021*strength*thin;
    float height=.0029*strength;
    n=cap?(u<.5?-tangent:tangent):normalize(face*radial.x*.0029+vec3(0.,radial.y*.0021*thin,0.));
    return centre+face*(depth*radial.x)+vec3(0.,.0013*strength+height*radial.y,0.);
}

vec3 hallCurtainTangent(float side,float u,float v,float closure){
    return normalize(hallCurtainPanel(side,min(1.,u+.001),v,closure,0.)
                   - hallCurtainPanel(side,max(0.,u-.001),v,closure,0.));
}

// Signed rail follow-through acts only below the supported heading.
// Return the accepted rest geometry exactly when both passive modes decay.
vec3 curtainRailFollow(vec3 p,float side,float u,float v,float closure,float lag,float roll){
    if(lag==0. && roll==0.) return p;
    float lever=v*v*smoothstep(.0,.095,u)*mix(.36,1.,smoothstep(.11,1.,u));
    // Inward overshoot cannot push the paired leading hems through each
    // other as the bypass edges meet; the far outer hem is anchored as well.
    float shift=lag*lever;
    if(shift>0.) shift*=1.-smoothstep(.84,.978,closure);
    shift=max(shift,-.48*curtainSpan(v,closure)*u);
    p.x-=side*shift;
    p.z-=.104*abs(roll)*lever*(.79+.21*sin(7.4*u-3.0*v));
    return p;
}

// The bedroom's parallel sashes expose one discrete opening; the nearer
// curtain feels the bulk of it. No simulated draft with both shut.
vec2 bedroomCurtainBreeze(float z,float v,float depth){
    float travel=abs(roomSash);
    if(travel<=.011 || curtainDynamics.z<=.0001 || v<=.025) return vec2(0.);
    float openingZ=-1.6-sign(roomSash)*(.965-.50*travel);
    float distance=abs(z-openingZ);
    float aperture=smoothstep(.012,.52,travel);
    float locality=mix(.10,1.,1.-smoothstep(.20,.83,distance));
    float slack=smoothstep(.025,1.,v);
    float phase=roomTime*2.06-z*3.8-2.15*slack;
    float slow=sin(phase);
    float flutter=sin(roomTime*3.46+z*5.15-slack*3.1);
    float air=curtainDynamics.z*aperture*locality*slack*slack;
    float push=air*(.082+.030*slow+.016*flutter);
    // Reserve the walking/near-plane margin. Do not flatten the existing
    // rest folds: this cap applies only to the incremental breeze.
    float space=max(0.,.126-depth);
    float safePush=space*push/max(.0001,space+push);
    float rise=air*(.016+.014*slow)*smoothstep(.35,1.,v);
    return vec2(safePush,rise);
}

vec3 bedroomCurtainPanel(float side,float u,float v,float closure){
    vec3 base=hallCurtainPanel(side,u,v,closure,curtainDynamics.x);
    vec3 q=curtainRailFollow(base,side,u,v,closure,curtainDynamics.x,curtainDynamics.y);
    if(curtainDynamics.y!=0.){
        float budget=max(0.,.126-(9.548-base.z)*.80);
        float push=(base.z-q.z)*.80;
        q.z=base.z-budget*push/max(.0001,budget+push)/.80;
    }
    float z=-1.6+(q.x-1.23)*(1.15/2.49);
    vec2 breeze=bedroomCurtainBreeze(z,v,(9.548-q.z)*.80);
    // Protect the short overlap of the two leading hems at closure.
    q.z-=breeze.x*(1.-.52*smoothstep(.90,1.,closure)*smoothstep(.89,1.,u))/.80;
    q.y+=breeze.y/.72;
    return q;
}
vec3 bedroomCurtainTangent(float side,float u,float v,float closure){
    return normalize(bedroomCurtainPanel(side,min(1.,u+.001),v,closure)
                   -bedroomCurtainPanel(side,max(0.,u-.001),v,closure));
}

vec3 hallPhysicsPanel(float side,float u,float v,float closure){
    return curtainRailFollow(hallCurtainPanel(side,u,v,closure,hallCurtainLag),side,u,v,closure,
                             hallCurtainLag,curtainDynamics.w);
}


vec3 hallPhysicsTangent(float side,float u,float v,float closure){
    return normalize(hallPhysicsPanel(side,min(1.,u+.001),v,closure)
                   -hallPhysicsPanel(side,max(0.,u-.001),v,closure));
}

uniform float microwaveHasDish;
void seatMicrowaveBowl(inout vec3 p,inout vec3 normal){
    // Follows the physical turntable, independently of any other dish
    // currently carried in the shared kitchenTray animation channel.
    p-=vec3(-3.401,.976,7.92);
    float a=microwaveState.y;
    mat2 yaw=mat2(cos(a),-sin(a),sin(a),cos(a));
    p.xz=yaw*p.xz;normal.xz=yaw*normal.xz;
    p+=vec3(-3.659,1.338,4.585);
}
float liquidCurve103(float y,vec2 knots[14]){
    if(y<=knots[0].x)return knots[0].y;
    for(int k=1;k<14;k++){
        if(y<=knots[k].x)return mix(knots[k-1].y,knots[k].y,clamp((y-knots[k-1].x)/max(.000001,knots[k].x-knots[k-1].x),0.,1.));
    }
    return knots[13].y;
}
float liquidRadius103(int id,float y){
    const vec2 tonic[14]=vec2[14](vec2(0.01200,1.0820),vec2(0.02000,1.1740),vec2(0.02400,1.2660),vec2(0.08600,1.2220),vec2(0.10700,0.9510),vec2(0.11300,0.7760),vec2(0.12400,0.5120),vec2(0.13400,0.5120),vec2(0.14400,0.5120),vec2(0.15400,0.5120),vec2(0.16400,0.5120),vec2(0.17400,0.5120),vec2(0.18400,0.5120),vec2(0.19400,0.5120));
    const vec2 gin[14]=vec2[14](vec2(0.01200,0.8400),vec2(0.02500,1.0300),vec2(0.02900,1.1080),vec2(0.08700,1.1080),vec2(0.10500,0.9930),vec2(0.11600,0.7210),vec2(0.12600,0.7210),vec2(0.13600,0.7210),vec2(0.14600,0.7210),vec2(0.15600,0.7210),vec2(0.16600,0.7210),vec2(0.17600,0.7210),vec2(0.18600,0.7210),vec2(0.19600,0.7210));
    const vec2 herbal[14]=vec2[14](vec2(0.01200,1.0360),vec2(0.01800,1.1430),vec2(0.09600,1.1360),vec2(0.10100,1.0980),vec2(0.10450,1.0080),vec2(0.11600,0.5040),vec2(0.12600,0.5040),vec2(0.13600,0.5040),vec2(0.14600,0.5040),vec2(0.15600,0.5040),vec2(0.16600,0.5040),vec2(0.17600,0.5040),vec2(0.18600,0.5040),vec2(0.19600,0.5040));
    const vec2 cola[14]=vec2[14](vec2(0.01200,1.0250),vec2(0.01900,1.1140),vec2(0.02300,1.1980),vec2(0.05100,0.9200),vec2(0.06100,0.8710),vec2(0.06700,0.9050),vec2(0.09900,1.3050),vec2(0.10700,1.2890),vec2(0.12100,1.1540),vec2(0.14700,0.6790),vec2(0.15500,0.5520),vec2(0.16500,0.5520),vec2(0.17500,0.5520),vec2(0.18500,0.5520));
    const vec2 orange[14]=vec2[14](vec2(0.01200,1.0320),vec2(0.01300,1.1240),vec2(0.01800,1.2990),vec2(0.04900,1.0770),vec2(0.05900,1.0490),vec2(0.07400,1.1360),vec2(0.09800,1.3600),vec2(0.11900,1.3570),vec2(0.13900,1.2480),vec2(0.15100,1.0600),vec2(0.15800,0.8470),vec2(0.16800,0.8470),vec2(0.17800,0.8470),vec2(0.18800,0.8470));
    return .985*(id==4?liquidCurve103(y,tonic):id==5?liquidCurve103(y,gin):id==6?liquidCurve103(y,herbal):id==7?liquidCurve103(y,cola):liquidCurve103(y,orange));
}

// Kitchen104 analysis candidate: interior lookup measured from GLB
// e14ed90d25acd79870c6c7476add9a7b7c87af29e3bdc67ddffd5af521bd3551.
// Not yet integrated or GPU tested. Render-space meters. IDs 7 (Coke) and 8 (Fanta) only.
const vec4 CAVITY105_7[25]=vec4[25](vec4(0.0078000,0.0185901,0.0000000,0.0000000),vec4(0.0190000,0.0211400,0.0000000,-0.0000000),vec4(0.0230000,0.0228400,0.0002552,-0.0000000),vec4(0.0310000,0.0217801,0.0003045,0.0000000),vec4(0.0410000,0.0201600,0.0003190,0.0000000),vec4(0.0510000,0.0182700,0.0002552,0.0000000),vec4(0.0610000,0.0173099,0.0001943,0.0000000),vec4(0.0670000,0.0179000,0.0001450,-0.0000000),vec4(0.0740000,0.0192600,0.0000000,0.0000000),vec4(0.0810000,0.0208200,0.0000000,0.0000000),vec4(0.0920000,0.0234900,0.0000000,-0.0000000),vec4(0.0990000,0.0246200,0.0000001,0.0000000),vec4(0.1070000,0.0243200,0.0000000,0.0000000),vec4(0.1130000,0.0233800,0.0000869,0.0000000),vec4(0.1210000,0.0219800,0.0001653,0.0000000),vec4(0.1300000,0.0192200,0.0001944,-0.0000000),vec4(0.1390000,0.0161599,0.0001769,-0.0000000),vec4(0.1470000,0.0133300,0.0001391,0.0000000),vec4(0.1550000,0.0110000,0.0000957,0.0000000),vec4(0.1610000,0.0095800,0.0000406,0.0000000),vec4(0.1669500,0.0092600,0.0000000,0.0000000),vec4(0.1671000,0.0077000,0.0000000,0.0000000),vec4(0.1671500,0.0076900,0.0000000,0.0000000),vec4(0.1772000,0.0078800,0.0000000,-0.0000000),vec4(0.1806000,0.0080300,0.0000000,-0.0000000));
const float CAVITY105_Z7[25]=float[25](0.0000000,-0.0000000,-0.0000000,-0.0000000,0.0000000,-0.0000000,-0.0000000,0.0000000,0.0000000,-0.0000000,-0.0000000,-0.0000000,-0.0000000,0.0000000,0.0000000,-0.0000000,0.0000000,-0.0000000,-0.0000000,-0.0000001,0.0000000,-0.0000000,0.0000000,-0.0000000,-0.0000000);
const vec4 CAVITY105_8[45]=vec4[45](vec4(0.0109000,0.0139000,0.0000000,0.0000000),vec4(0.0114000,0.0193000,0.0000000,0.0000000),vec4(0.0130000,0.0221000,0.0000000,-0.0000000),vec4(0.0160000,0.0240000,0.0000000,0.0000000),vec4(0.0180000,0.0265672,0.0006890,0.0006777),vec4(0.0220000,0.0264700,0.0007826,0.0006676),vec4(0.0260000,0.0262300,0.0009828,0.0006955),vec4(0.0300000,0.0259900,0.0011830,0.0007062),vec4(0.0340000,0.0254809,0.0013319,0.0006881),vec4(0.0380000,0.0249718,0.0014808,0.0006535),vec4(0.0410000,0.0245900,0.0015925,0.0006163),vec4(0.0420000,0.0244088,0.0015743,0.0005851),vec4(0.0460000,0.0236838,0.0015015,0.0004636),vec4(0.0490000,0.0231400,0.0014470,0.0003764),vec4(0.0500000,0.0230700,0.0014432,0.0003481),vec4(0.0540000,0.0227900,0.0014287,0.0002398),vec4(0.0580000,0.0225100,0.0014141,0.0001397),vec4(0.0590000,0.0224400,0.0014105,0.0001160),vec4(0.0620000,0.0226320,0.0014269,0.0000482),vec4(0.0660000,0.0228880,0.0014488,-0.0000324),vec4(0.0690000,0.0230800,0.0014651,-0.0000853),vec4(0.0700000,0.0232178,0.0014428,-0.0001004),vec4(0.0740000,0.0237689,0.0013539,-0.0001498),vec4(0.0780000,0.0243200,0.0012648,-0.0001813),vec4(0.0820000,0.0249067,0.0011112,-0.0001951),vec4(0.0860000,0.0254933,0.0009575,-0.0001915),vec4(0.0870000,0.0256400,0.0009191,-0.0001880),vec4(0.0900000,0.0259213,0.0006700,-0.0001470),vec4(0.0940000,0.0262962,0.0003379,-0.0000708),vec4(0.0950000,0.0263900,0.0002548,-0.0000480),vec4(0.0980000,0.0265400,0.0000000,-0.0000000),vec4(0.1060000,0.0266500,0.0000000,0.0000000),vec4(0.1190000,0.0264900,0.0000000,-0.0000000),vec4(0.1300000,0.0259400,0.0000000,-0.0000000),vec4(0.1340000,0.0254400,0.0000000,-0.0000000),vec4(0.1390000,0.0244200,0.0000000,0.0000000),vec4(0.1450000,0.0228400,0.0000000,0.0000000),vec4(0.1510000,0.0208800,0.0000000,-0.0000000),vec4(0.1570000,0.0176100,0.0000000,0.0000000),vec4(0.1620000,0.0139100,0.0000000,-0.0000000),vec4(0.1650000,0.0124900,0.0000000,0.0000000),vec4(0.1671000,0.0096800,0.0000000,0.0000000),vec4(0.1671900,0.0096500,0.0000000,0.0000000),vec4(0.1772000,0.0098600,0.0000000,-0.0000000),vec4(0.1806000,0.0100100,0.0000000,-0.0000000));
const float CAVITY105_Z8[45]=float[45](-0.0000000,-0.0000001,0.0000000,-0.0000000,0.0004616,0.0005421,0.0006690,0.0008039,0.0009305,0.0010592,0.0011560,0.0011553,0.0011447,0.0011289,0.0011222,0.0010889,0.0010457,0.0010335,0.0009878,0.0009204,0.0008658,0.0008384,0.0007270,0.0006138,0.0005011,0.0003912,0.0003644,0.0002456,0.0000984,0.0000640,0.0000000,-0.0000000,0.0000000,0.0000000,0.0000000,0.0000000,-0.0000000,-0.0000000,-0.0000000,0.0000000,0.0000000,-0.0000000,-0.0000000,-0.0000000,-0.0000000);
int liquid105Count(int id){ return id==7?25:45; }
vec4 liquid105Row(int id,int i){
    if(id==7)return CAVITY105_7[i];
    return CAVITY105_8[i];
}
float liquid105RowZ(int id,int i){
    if(id==7)return CAVITY105_Z7[i];
    return CAVITY105_Z8[i];
}
vec3 liquid105Shape(int id,float y,vec2 dir,float theta,float rho){
    int a=0, b=liquid105Count(id)-1;
    // Six comparisons, enough for either table. Stable frame-independent profile.
    for(int j=0;j<6;j++){
        if(b-a<2)break;
        int m=(a+b)/2;
        if(y<liquid105Row(id,m).x)b=m;else a=m;
    }
    vec4 aa=liquid105Row(id,a),bb=liquid105Row(id,b);
    float v=clamp((y-aa.x)/max(bb.x-aa.x,1e-6),0.,1.);
    vec4 r=mix(aa,bb,v);
    float wave=cos(10.*theta);
    float guard=.00110;
    if(id==7)guard+=.00045*clamp((y-.151)/.011,0.,1.);
    if(id==8){
        float c=cos(3.*theta-.8-(y-.021)*67.);
        wave=.49*c+.43*(2.*c*c-1.)-.08*(4.*c*c*c-3.*c);
        // Steep PET floor and neck in the tested 26-row mesh need a chord margin.
        guard+=.00055*max(clamp((y-.151)/.012,0.,1.),1.-clamp((y-.016)/.009,0.,1.));
        guard+=.00055*clamp((y-.151)/.011,0.,1.);
    }
    vec2 o=vec2(r.w,mix(liquid105RowZ(id,a),liquid105RowZ(id,b),v));
    return vec3(o+dir*(rho*max(.0001,r.y+r.z*wave-guard)),y);
}
vec3 liquid105Place(int id,vec2 sourceXZ,float t,float fraction,vec3 localUp){
    float bottom=id==7?.00835:.016;
    float top=id==7?.155:.158;
    float y0=mix(bottom,top,t*fraction),y=y0;
    float srcLen=length(sourceXZ);
    float rho=srcLen/(id==7?.0181:.0188);
    vec2 heading=srcLen>1e-7?sourceXZ/srcLen:vec2(1.,0.);
    float theta=atan(heading.y,heading.x);
    // For positive upright gravity solve against the deformed XZ itself.
    // Inverse pour needs clipped-cavity rendering, not max(.55,localUp.y).
    // This function keeps liquid within the cavity on inverse fallback but
    // does not claim a physical free surface there.
    if(localUp.y>=.54 && length(localUp.xz)>.003 && t>.00001){
        float k=t/localUp.y;
        float d=k*(abs(dot(localUp.xz,heading))*.029*rho+length(localUp.xz)*.0015)+.0007;
        float lo=clamp(y0-d,bottom,.180),hi=clamp(y0+d,bottom,.180);
        for(int j=0;j<9;j++){
            float m=.5*(lo+hi);
            vec2 q=liquid105Shape(id,m,heading,theta,rho).xy;
            if(m+k*dot(localUp.xz,q)<y0)lo=m;else hi=m;
        }
        y=.5*(lo+hi);
    }
    vec2 q=liquid105Shape(id,y,heading,theta,rho).xy;
    return vec3(q.x,y,q.y);
}

// Kitchen107 interactive artwork geometry in pre-transform parcel coordinates.
// Discrete tags do not change integer stock ids, roles, drawer, or lid behavior.
const vec3 foodArtOrigin[10]=vec3[10](
    vec3(-3.451,1.696,4.328),vec3(-3.382,1.696,4.414),vec3(-3.415,1.696,4.518),
    vec3(-3.490,1.085,4.430),vec3(-3.380,.154,4.150),vec3(-3.385,.154,4.280),
    vec3(-3.380,.575,4.445),vec3(-3.560,1.414,4.505),vec3(-3.416,1.414,3.922),vec3(-3.416,1.414,4.026));
const vec3 foodArtSize[10]=vec3[10](
    vec3(.086,.173,.085),vec3(.102,.052,.119),vec3(.085,.080,.083),
    vec3(.104,.041,.086),vec3(.100,.080,.100),vec3(.115,.049,.124),
    vec3(.105,.045,.099),vec3(.120,.056,.082),vec3(.044,.108,.070),vec3(.046,.059,.102));
// Front: center Y, span Y, span Z, fractions of each canonical parcel size.
const vec3 foodArtFront[10]=vec3[10](
    vec3(.54,.43,.78),vec3(.269,.23,.47),vec3(.42,.37,.47),vec3(.48,.32,.65),
    vec3(.42,.37,.47),vec3(0.,1.,1.),vec3(0.,1.,1.),vec3(0.,1.,1.),vec3(.409,.31,.78),vec3(0.,1.,1.));
// Top: center Z relative to parcel center, span X and span Z.
const vec3 foodArtTop[10]=vec3[10](
    vec3(0.,1.,1.),vec3(0.,.53,.68),vec3(0.,1.,1.),vec3(0.,1.,1.),
    vec3(0.,.48,.48),vec3(0.,.362,.24),vec3(0.,.362,.24),vec3(.147,.46,.27),
    vec3(0.,1.,1.),vec3(0.,.62,.70));
vec2 foodArtStockUv(int id,vec3 pointOnPack,bool asTop){
    vec3 pp=(pointOnPack-foodArtOrigin[id])/foodArtSize[id];
    if(asTop){
        vec3 f=foodArtTop[id];
        return vec2(.5-(pp.z-f.x)/f.z,.5-pp.x/f.y);
    }
    vec3 f=foodArtFront[id];
    return vec2(.5-pp.z/f.z,.5+(pp.y-f.x)/f.y);
}

void main(){
    int part=int(bindingIds.y+0.5);
    if(brewHandsOnly109 && part!=9 && part!=21 && part!=23){
        gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
    }
    assembly=part;
    kind=int(bindingIds.x+0.5);
    foodArtId=kind==64?int(pigment.r*255.+.5):-1;
    finishSlot=int(fract(bindingIds.x)*256.+.5)-1;
    opacity=contact.y;
    visibility=clamp(occlusion,0.,1.);
    localPoint=point;
    bool guest=float(part-70)!=home.w;
    float pull=(part==70 || part==71)?(guest?guestRows[0].w:smoothstep(0.,1.,home.z)):0.;
    if(shadowPass!=0){
        // The curtain aperture is continuous in the colour pass. Do not
        // bake the moving pleats, emissive sources or worn props into depth.
        bool skip=part==10 || part==4 || part==5 || (part>=29 && part<=31)
            || (part>=36 && part<=40) || part==47 || part==51 || part==55
            || (part==3 && carried.x>.5) || (part==52 && carried.y>.5)
            || pull>0.
            || (shadowPass==2 && part==18) || (shadowPass==3 && (part==19 || part==57))
            || kind==13 || kind==34 || kind==15 || kind==16 || kind==17 || kind==18 || kind==19;
        if(skip){ gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return; }
    }
    vec3 p=point;
    N=normal;
    uv=uv0;
    // Exact authored bottle, cap, and label locations; no neighbouring jar moves.
    if(part==0 && bindingIds.y>.10){
        bool sea=abs(bindingIds.y-.125)<.002;
        bool yuzu=abs(bindingIds.y-.25)<.002;
        if(sea || yuzu){
            mat4 d=sea?bathDoseSea258:bathDoseYuzu258;
            p=(d*vec4(point,1.)).xyz;
            N=mat3(d)*normal;
        }
    }
    // The authored Bath has a separate raised cap and centre stud. The
    // stationary flange and black socket are deliberately outside this mask.
    if(part==0 && kind==2 && point.y>.1179 && point.y<.1251){
        float r=length(point.xz-vec2(6.052,5.289));
        if(r<.02612 && (r>.001 || point.y>.1187)) p.y+=.012*bathPlug258;
    }
    // Toilet202: tagged pieces share the original opaque mesh and materials.
    if(part==0 && point.x>4.91 && point.x<5.36 && point.z>4.73 && point.z<5.35){
        if(uv0.y>=220. && uv0.y<=225.001 && point.y>.413 && point.y<.480){
            bool lid=uv0.y>=224.;
            uv.y-=lid?224.:220.;
            float theta=radians(lid?88.5:74.)*(lid?toilet202.y:toilet202.x);
            vec2 hinge=lid?vec2(.459,4.902):vec2(.435,4.934);
            float c=cos(theta),s=sin(theta);
            mat2 spin=mat2(c,-s,s,c);
            p.yz=hinge+spin*(p.yz-hinge);
            N.yz=spin*N.yz;
        }else if(uv0.y>=228. && uv0.y<=233.001 && point.y>.877 && point.y<.885){
            bool full=uv0.y>=232.;
            uv.y-=full?232.:228.;
            p.y-=.0026*(full?toiletPress202.y:toiletPress202.x);
        }else if(uv0.y>=235.999 && uv0.y<236.101 && point.y>.312 && point.y<.314){
            if(shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            vec2 center=vec2(5.148,5.091);
            vec2 delta=point.xz-center;
            float radial=length(delta);
            vec2 middle=center+delta/max(radial,1.e-6)*uv0.x;
            float level=clamp(toilet202.z,0.,1.);
            float station=.488888889;
            p.xz=level<station?mix(occlusion,middle,level/station):mix(middle,point.xz,(level-station)/(1.-station));
            float rfrac=clamp((uv0.y-236.)*10.,0.,1.);
            float t=roomTime;
            float interior=max(0.,1.-rfrac*rfrac);
            float smallPhase=dot(p.xz-center,vec2(94.,33.))-t*2.2;
            float swirl=length(p.xz-center)*115.+atan(p.z-center.y,p.x-center.x+.00001)*1.8+t*15.;
            float wave=.000075*sin(smallPhase)+.00145*toiletFlow258.y*sin(swirl)*interior;
            p.y=mix(.268,.313,level)+wave*interior;
            uv.x=rfrac;
            uv.y=236.;
        }
    }
    if(part==169){
        p=(bathServiceTowel204*vec4(point-vec3(4.164,1.122,6.1515),1.)).xyz;
        N=normalize(mat3(bathServiceTowel204)*N);

        if(towelLaundry225.y>.001){
            float localY=point.z-6.1515;
            float loose=1.-smoothstep(-.075,.069,localY);
            float beam=sin(roomTime*5.4+(point.x-4.164)*29.0);
            float soakedHem258=clamp(towelLaundry225.x,0.,1.)*loose*loose;
            p.x-=.003*towelLaundry225.y*loose*loose*(.64+.36*towelLaundry225.x);
            p.y-=.0048*towelLaundry225.y*soakedHem258;
            p.x+=.0021*towelLaundry225.y*towelLaundry225.z*loose*loose*beam;
        }

    }
    // Dynamic cap vertices are local to the same authored bottle pivot.
    if(part==103 && exactLiquidId127>=4 && abs(uv0.x+20.+float(exactLiquidId127))<.01){
        if(shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        localPoint=point;
        opacity=0.;
        tint=pigment;
        N=mat3(bevMatrix)*normal;
        world=(bevMatrix*vec4(point,1.)).xyz;
        gl_Position=vp*vec4(world,1.);
        return;
    }
    // Three authoring materials, exact disconnected utensil components in
    // Kitchen mesh #75. The original hooks and nearby prop meshes stay put.
    float tool115=utensil115[3].w;
    if(part==86 && tool115>.5 && point.x> -3.824 && point.x< -3.780
        && point.y>1.133 && point.y<1.425){
        bool spatula=tool115>1.5;
        float centre=spatula?6.753:6.602;
        ivec3 pigment115=ivec3(pigment*255.+.5);
        bool wood=all(equal(pigment115,ivec3(238,194,146)));
        bool blade=spatula&&(all(equal(pigment115,ivec3(130,171,160)))||
            all(equal(pigment115,ivec3(171,194,204))));
        if(abs(point.z-centre)<.048 && (wood||blade)){
            p=(utensil115*vec4(point,1.)).xyz;
            N=mat3(utensil115)*N;
            visibility=mix(visibility,vec2(1.),.70);
        }
    }
    // Original drawer world coordinates have already moved with the static
    // refrigerator transform. UV tracks the authored tray, not world Z.
    if(abs(uv0.x+186.5)<.02 && teaPrep108.x==1.){
        float a=-.32*smoothstep(0.,1.,teaPrep108.z);
        mat2 turn=mat2(cos(a),sin(a),-sin(a),cos(a));
        vec2 pivot=vec2(-3.844,1.001);
        p.xy=pivot+turn*(p.xy-pivot);N.xy=turn*N.xy;
    }
    if(uv0.x>=-183.01 && uv0.x<=-180.99 && teaPacket108.w>=1.){
        int tk=int(-uv0.x-181.+.5);
        if(tk==int(floor(teaPacket108.w))-1){
            vec3 src=vec3(-3.586,2.109,6.17+.256*float(tk));
            float f=fract(teaPacket108.w);
            bool packetHeld=f>.25 && f<.31;
            float u=(f>.35 || packetHeld)?0.:clamp(f*5.,0.,1.);
            float a=f>.35?1.5707963:-.92*u;
            mat2 rot=mat2(cos(a),sin(a),-sin(a),cos(a));
            p-=src;p.xy=rot*p.xy;N.xy=rot*N.xy;
            if(packetHeld){
                float cy=cos(teaPrep108.z),sy=sin(teaPrep108.z);
                mat2 turn=mat2(cy,sy,-sy,cy);
                p.xz=turn*p.xz;N.xz=turn*N.xz;
            }
            p+=teaPacket108.xyz+vec3(-.072,.049,-.028)*u;
        }
    }
    if(part==86 && uv0.y<=-119.99 && uv0.y>=-122.99){
        float trayPacked=-uv0.y-120.;
        int drawer=int(floor(trayPacked+.01));
        p.x+=foodDrawers[drawer];
        uv.y=(trayPacked-float(drawer))*4.;
    }
    // Rotate the recessed indicator with the actual oven program, keeping
    // the stationary shell, tick marks and action volumes unchanged.
    if(part==86 && uv0.x < -78.5 && uv0.x > -80.5 && point.y>.725 && point.y<.831 && point.z>7.181 && point.z<7.710){
        bool modeDial=uv0.x> -79.5;
        float amount=step(.001,baking.y);
        float angle=modeDial?-.77*(cookFlow91.w+amount*.28):.91*amount*clamp((12.-baking.y)*.0833333,0.,1.);
        vec2 centre=vec2(.775,modeDial?7.238:7.656);
        mat2 turn=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
        p.yz=centre+turn*(p.yz-centre);
        N.yz=turn*N.yz;
        uv.x=0.;
    }
    if(part==155){
        p=(handset205*vec4(point,1.)).xyz;
        N=mat3(handset205)*normal;
    }
    if(part==156 && dot(abs(bathTube205),vec4(1.))>.00001){
        float t=clamp(uv0.x,0.,1.);
        float u=max(0.,t-.002),v=min(1.,t+.002);
        vec3 ra=normalize(hoseRest205(v)-hoseRest205(u));
        vec3 rb=normalize(hoseBend205(v)-hoseBend205(u));
        p=hoseBend205(t)+hoseRotate205(point-hoseRest205(t),ra,rb);
        N=normalize(hoseRotate205(normal,ra,rb));
    }
    if(part==96){
        if(bathWater49.z<.001 || bathWater49.x>1.5 || shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        bool handShower=bathWater49.x>.5;
        vec3 head205=(handset205*vec4(6.376,1.609,5.415,1.)).xyz;
        vec3 stream205=normalize(mat3(handset205)*vec3(-1.,0.,0.));
        float nozzleTravel=clamp((head205.x-5.93)/max(.66,-stream205.x),.14,.53);
        vec2 handLanding=bathHandSpot49();
        float pressure258=bathPressure258();
        const vec2 origin=vec2(6.117,5.22);
        vec2 spread=point.xz-origin;
        vec2 handRing=vec2(0.);
        if(handShower){
            const float tau=6.28318530718;
            float ring=round(length(spread)/.027);
            float angle=mod(atan(spread.y,spread.x)+tau,tau);
            float index=mod(round(angle/tau*(7.*ring)),7.*ring);
            if(ring>3.1 || index>=6.*ring){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            float phi=tau*index/(6.*ring)+.12*ring;
            handRing=vec2(cos(phi),sin(phi))*.016*ring;
        }
        bool impact=uv.y>1.5;
        if(impact){
            if(handShower && bathHit258.w>2.5){
                gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
            }
            // Independent small ballistic drops, never placed beyond the actual spray footprint.
            float seed=occlusion.x;
            float speed=mix(.52,.67,seed)*mix(.79,1.06,bathWater49.y);
            float clock=fract(roomTime*mix(1.19,1.71,seed)+seed*13.);
            float age=clock*.245;
            vec2 lift=vec2(normal.y,normal.z);
            vec2 home=bathShower202Footprint(handShower ? (bathHit258.w>.5?bathHit258.xz:handLanding)+handRing*mix(1.26,1.51,pressure258) : origin+spread*mix(1.12,1.50,pressure258)+vec2(.016,-.012)*(1.-pressure258));
            vec2 q=bathShower202Footprint(home+lift*age*mix(.105,.205,seed));
            float launch=(handShower && bathHit258.w>1.5 && bathHit258.w<2.5)?max(bathHit258.y,bathShower202Landing(home)):bathShower202Landing(home);
            float floorY=bathShower202Landing(q);
            float y=launch+speed*age-4.905*age*age;
            float inAir=smoothstep(0.,.011,age)*(1.-smoothstep(.072,.130,age))*smoothstep(.0005,.004,y-floorY);
            float actualReach=smoothstep(.91,1.,bathWater49.z);
            vec2 toEye=eye.xz-q;
            vec2 across=vec2(-toEye.y,toEye.x)/max(length(toEye),.001);
            vec2 corner=vec2(uv.x,(uv.y-2.)*2.);
            p=vec3(q.x,max(floorY,y),q.y);
            p.xz+=across*corner.x*(.0044+.0010*seed);
            p.y+=corner.y*.0052;
            tint=vec3(inAir*actualReach*(.5+.5*seed));
            N=vec3(toEye.x,.03,toEye.y);
        }else{
            float s=uv.y;
            float fringe=length(spread)/.136;
            vec2 gust=.0060*vec2(sin(point.x*81.+point.z*29.+roomTime*.63),cos(point.z*59.-point.x*19.-roomTime*.67));
            p.xz=origin+spread*(1.+mix(.12,.50,pressure258)*s*s)+vec2(.016,-.012)*(1.-pressure258)*s*s
                 +gust*(.40+.60*min(fringe,1.))*s*s;
            p.xz=mix(p.xz,bathShower202Footprint(p.xz),smoothstep(.73,1.,s));
            float fallTo=bathShower202Landing(p.xz);
            if(handShower){
                // The fixed handset's actual plate faces -X; streams start in its
                // real nozzle plane, then gravity bends the short spray into the bowl.
                vec3 nozzle205=(handset205*vec4(6.376,1.609+handRing.x,5.415+handRing.y,1.)).xyz;
                vec2 start=nozzle205.xz;
                float fall=s*s;
                p.xz=mix(start,handLanding+handRing*mix(1.26,1.51,pressure258),s*(1.30-.30*s));
                fallTo=bathShower202Landing(p.xz);
                p.y=mix(nozzle205.y,fallTo-.0006,fall);
                if(bathHit258.w>.5){
                    vec3 impact258=bathHit258.xyz;
                    vec3 drift=nozzle205-head205;
                    drift*=1.+.18*s;
                    if(bathHit258.w>2.5&&bathHit258.w<3.5) {
                        drift.x=0.;
                        impact258.x+=.002;
                    }
                    if(bathHit258.w<1.5) drift.y=0.;
                    p=mix(nozzle205,impact258+drift,s);
                    float speed=1.44+.64*clamp((bathWater49.y-.44)/.56,0.,1.);
                    float hitTime=clamp(dot(impact258-head205,vec3(stream205.x,0.,stream205.z))
                             /max(.001,speed*dot(stream205.xz,stream205.xz)),.01,.85);
                    p.y+=4.905*hitTime*hitTime*s*(1.-s);
                }
            }else{
                p.y=mix(2.182,fallTo-.0006,s);
            }
            vec2 toEye=eye.xz-p.xz;
            vec2 across=vec2(-toEye.y,toEye.x)/max(length(toEye),.001);
            // Rasterise a padded ribbon; the fragment integrates the thin core through the pixel.
            float envelope=handShower?(.0042+.0009*s):(.0044+.0020*s);
            p.xz+=uv.x*across*envelope;
            N=vec3(toEye.x,.03,toEye.y);
            tint=pigment;
        }
        world=p; gl_Position=vp*vec4(p,1.);return;
    }
    // Extra U islands tag the two cloth skins and the bound edge. Restore
    // the original UV before draping or reading any of the stripe design.
    int fabricLayer=0;
    if((part==70 || part==71) && uv.x>=2.){
        fabricLayer=int(floor(uv.x*.5));
        uv.x-=float(fabricLayer)*2.;
    }
    tint=pigment;
    if(part==92 && bedMotion.y>0. && (kind==4 || (kind==3 && pigment.b<.81) || kind==0)){
        float pullUp=smoothstep(.0,1.,bedMotion.y);
        float center=1.-smoothstep(.19,.52,abs(point.x+2.50));
        float neck=smoothstep(.38,1.12,point.z)*(1.-smoothstep(1.18,1.48,point.z));
        // Keep the near hem below the shoulders. Deform all fabric layers
        // continuously; the mattress and white pillows are not in this mask.
        p.z-=pullUp*center*neck*.106;
        p.y+=pullUp*quiltHeight(point)+.030*center*sin(3.14159*pullUp)*neck;
        vec3 dx=vec3(.003,0.,0.),dz=dx.zyx;
        vec2 slope=vec2(quiltHeight(point+dx)-quiltHeight(point-dx),quiltHeight(point+dz)-quiltHeight(point-dz))/.006;
        N=normalize(N-vec3(slope.x,0.,slope.y)*N.y*pullUp);
    }
    // Accessory cover concertinas along the basket lip. The last fold stays fixed.
    if(part==0 && uv0.x>=90. && uv0.x<91. && point.y<.42 && point.x>2.2 && point.z<1.21){
        uv.x-=90.;
        float lift=smoothstep(0.,1.,-wardrobeMotion.w);
        float d=2.671-point.x;
        p.x+=.83*lift*d;
        p.y+=lift*.021*(1.-cos(d*101.3417));
        N=normalize(vec3(normal.x+normal.y*lift*2.128*sin(d*101.3417),normal.y,normal.z));
    }
    if(part==0 && point.y>1.36 && point.x>2.15 && point.x<2.82 &&
        point.z>.69 && point.z<1.63 && (point.y<2.111 || (point.x>2.46 && point.x<2.514 && abs(point.z-1.179)<.42))){
        // Rail and shell stay fixed. Tags identify clothes, wooden arms and hooks.
        if(uv0.x>=80. && uv0.x<85.){
            int slot=int(uv0.x)-80;
            uv.x-=float(80+slot);
            float slip=slot==0?-.022:slot==1?-.065:slot==2?.086:slot==3?.045:.016;
            p.z+=slip*smoothstep(0.,1.,wardrobeMotion.w);
        }
    }
    // Tagged moving tray, trim, and accessories share the same independent pose.
    if(part==0 && uv0.x>=64. && uv0.x<68. &&
       point.x>2.30 && point.x<2.75 && point.y>.925 && point.y<1.035 &&
       point.z>1.21 && point.z<1.608){
        uv.x-=64.;
        p.x-=.213*wardrobeMotion.z;
    }
    if(kind==2 && abs(point.y-1.14)<.160 &&
       ((part==6 && abs(point.z-.832)<.037 && point.x>2.009 && point.x<2.043) ||
        (part==94 && abs(point.z-2.508)<.037 && point.x>2.108 && point.x<2.144))){
        tint=mix(tint,vec3(.51,.365,.215),.50);
    }
    if(part==1 || part==2){
        p.z+=joints.x;
        if(part==2) p.y-=joints.w;
    }else if(part==3){
        p=(cup*vec4(point,1.)).xyz;
        N=mat3(cup)*normal;

    }else if((part==4 || part==5) && uv0.x>=127.5){
        // Reuse the hall curtain panel in bedroom window coordinates. The
        // stored vertices span the closed width for reliable frustum culling.
        float side=part==4?-1.:1.;
        float closure=joints.y;
        uv.x-=128.;
        float u=clamp(uv.x,0.,1.);
        bool hardware=kind==46 || uv0.y< -.5;
        float v=kind==3?clamp(uv.y,0.,1.):hardware?0.:(uv0.y>=2.?clamp(uv0.y-2.,0.,1.):.977);
        if(uv0.y>=2.)uv.y=v;
        vec3 from=vec3(1.23+(point.z+1.6)*(2.49/1.15),
                       2.78+(point.y-2.683)/.72,
                       9.548-(point.x+2.725)/.80);
        from.x=1.23+side*(2.49-(2.49-side*(from.x-1.23))*curtainSpan(v,0.)/2.508);
        vec3 q;
        if(hardware){
            float ringU=.985*round((2.49-abs(from.x-1.23))*5./(.422*.985))/5.;
            q=from;
            q.x-=side*ringU*(curtainSpan(0.,closure)-.422);
            // The bedroom's own rod is thicker than the source rod.
            q.y=2.78+(q.y-2.78)*1.42;
            q.z=9.548+(q.z-9.548)*1.28;
            N=normalize(vec3(normal.x/1.28,normal.y/1.42,normal.z));
        }else if(kind==3 && uv0.y>=4.){
            float strength=1.-smoothstep(.055,.32,closure);
            if(strength<=.001){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            vec3 t=bedroomCurtainTangent(side,u,1.,closure);
            vec3 hn;
            q=curtainHem85(bedroomCurtainPanel(side,u,1.,closure),t,side,normal.xy,
                           strength,curtainDynamics.x,u,uv0.y>4.5,hn);
            N=normalize(vec3(-hn.z/.80,hn.y/.72,hn.x*(2.49/1.15)));
            uv.y=1.;
        }else{
            q=bedroomCurtainPanel(side,u,v,closure);
            if(kind==3){
                vec3 uAxis=bedroomCurtainTangent(side,u,v,closure);
                vec3 vAxis=bedroomCurtainPanel(side,u,min(1.,v+.001),closure)
                           -bedroomCurtainPanel(side,u,max(0.,v-.001),closure);
                vec3 hn=normalize((-side)*cross(uAxis,vAxis));
                N=normalize(vec3(-hn.z/.80,hn.y/.72,hn.x*(2.49/1.15)));
            }else{
                vec3 a=curtainLegacyTangent(side,u,v);
                vec3 b=bedroomCurtainTangent(side,u,v,closure);
                vec3 w=cross(a,b);
                float d=max(.001,1.+dot(a,b));
                vec3 off=from-curtainLegacyPanel(side,u,v,0.);
                q+=off+cross(w,off)+cross(w,cross(w,off))/d;
                vec3 hn=normalize(vec3(normal.z*(1.15/2.49),normal.y*.72,-normal.x*.80));
                hn+=cross(w,hn)+cross(w,cross(w,hn))/d;
                N=normalize(vec3(-hn.z/.80,hn.y/.72,hn.x*(2.49/1.15)));
            }
        }
        p=vec3(-2.725+(9.548-q.z)*.80,
               2.683+(q.y-2.78)*.72,
               -1.6+(q.x-1.23)*(1.15/2.49));
        if(!hardware) p.z-=side*.006*mix(smoothstep(.985,1.,u),smoothstep(.88,1.,u),smoothstep(.0,.17,v))*smoothstep(.87,1.,closure);
    }else if(part==4 || part==5){
        float rail=part==4?-2.75:-0.45;
        float spread=mix(.22,1.,joints.y);
        p.z=rail+(point.z-rail)*spread;
        N.z/=spread;
        // The leading hems overlap like bypass panels instead of occupying
        // the same plane at full closure. Clips follow their own cloth edge.
        float leading=smoothstep(.79,.996,abs(point.z-rail)/1.159);
        float pass=smoothstep(.86,1.,joints.y);
        p.x+=(part==4?.011:-.011)*leading*pass;
        // Compatible with older user meshes: keep their rigid hem label and
        // heading as-is, but use the same bounded bedroom air field.
        float drop=clamp((2.63-p.y)/1.90,0.,1.);
        if(kind==3) {
            vec2 air=bedroomCurtainBreeze(p.z,drop,p.x+2.725);
            p.x+=air.x; p.y+=air.y;
            N.z-=.17*air.x*cos(roomTime*2.06-point.z*3.8-2.15*drop);
        }
    }else if(part==82){
        float side=sign(point.x-1.23);
        bool hardware=kind==46 || uv0.y< -.5;
        if(hardware){
            // Each ring/link follows one heading point as a rigid part.
            float ringU=.985*round((2.49-abs(point.x-1.23))*5./(.422*.985))/5.;
            p.x-=side*ringU*(curtainSpan(0.,hallCurtain)-.422);
        }else if(kind==3 && uv0.y>=4.){
            float strength=1.-smoothstep(.055,.32,hallCurtain);
            if(strength<=.001){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            float u=clamp(uv.x,0.,1.);
            vec3 t=hallPhysicsTangent(side,u,1.,hallCurtain);
            p=curtainHem85(hallPhysicsPanel(side,u,1.,hallCurtain),t,side,normal.xy,
                           strength,hallCurtainLag,u,uv0.y>4.5,N);
            uv.y=1.;
        }else{
            float u=clamp(uv.x,0.,1.);
            float v=kind==3?clamp(uv.y,0.,1.):(uv0.y>=2.?clamp(uv0.y-2.,0.,1.):.977);
            if(uv0.y>=2.)uv.y=v;
            vec3 curve=hallPhysicsPanel(side,u,v,hallCurtain);
            if(kind==3){
                p=curve;
                if(shadowPass==0){
                    vec3 uAxis=hallPhysicsTangent(side,u,v,hallCurtain);
                    vec3 vAxis=hallPhysicsPanel(side,u,min(1.,v+.001),hallCurtain)
                             - hallPhysicsPanel(side,u,max(0.,v-.001),hallCurtain);
                    N=normalize((-side)*cross(uAxis,vAxis));
                }
            }else{
                // The fine stitched cord stays round as the cross section
                // opens; rotate its ring from the rest tangent to the new one.
                vec3 a=curtainLegacyTangent(side,u,v);
                vec3 b=hallPhysicsTangent(side,u,v,hallCurtain);
                vec3 w=cross(a,b);
                float d=1.+dot(a,b);
                vec3 off=point-curtainLegacyPanel(side,u,v,0.);
                p=curve+off+cross(w,off)+cross(w,cross(w,off))/max(.001,d);
                N=normal+cross(w,normal)+cross(w,cross(w,normal))/max(.001,d);
            }
        }
    }else if(part==84 || part==85){
        p.z+=part==84?dining.x:dining.y;
        if(kind==48 || kind==3){
            float load=part==84?dining.z:dining.w;
            float seat=1.-smoothstep(.085,.238,abs(point.x+1.523));
            p.y-=.014*load*seat*smoothstep(.413,.471,point.y);
        }
    }else if(part==98 || part==99){
        // Ink marks follow the physical door and never add shadow casters.
        if(part==99 && uv0.x<= -7.9 && uv0.x>= -10.1){
            int index=int(-uv0.x+0.5)-8;
            if(shadowPass!=0 || (fridgeNoteMask & (1<<index))==0){
                gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
            }
        }
        float a=1.78*fridgeDoors[part-98];
        mat2 swing=mat2(cos(a),-sin(a),sin(a),cos(a));
        vec2 hinge=vec2(-3.155,3.825+fridgeShiftZ);
        p.xz=hinge+swing*(p.xz-hinge);
        N.xz=swing*N.xz;
    }else if(part==100){
        // Free casserole lid, not a hinge: unlock the lip, translate over
        // the counter, then sit on the spare worktop beside the pot.
        // Contact bottom .92808 m; raised pass ends before the descent starts.
        float f=clamp(kitchenCook.z,0.,1.);
        float slide=smoothstep(.26,.72,f);
        float up=.036*smoothstep(0.,.24,f);
        float settle=.15882*smoothstep(.76,1.,f);
        p+=vec3(-.105*slide,up-settle,.265*slide);
    }else if(part==151 || part==152){
        p.z-=part==151?bathAccess192.x:bathAccess192.y;
    }else if(part==174 || part==175){
        float status=bathKit204[6][3].w;
        float remaining=2.-floor(status);
        if((part==175 && remaining<2.) || remaining<1.){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        bool moving=fract(status)>.25 && ((remaining>1.5 && part==175) || (remaining<1.5 && part==174));
        if(moving) {
            mat4 at=bathKit204[6];
            p=(at*vec4(point,1.)).xyz;
            N=mat3(at)*N;
        } else { p.z-=bathAccess192.x; }
    }else if(part>=171 && part<=173){
        if((part==172 && bathKitState204.z<.5) || (part==173 && bathKitState204.w<.5)){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        mat4 at=bathKit204[part==171?5:part-170];
        p=(at*vec4(point,1.)).xyz;
        N=mat3(at)*N;
    }else if(part==176){
        p.x-=.022*smoothstep(0.,.18,bathService229);
        p.y-=.231*smoothstep(.16,1.,bathService229);
    }else if(part>=119 && part<=123){
        if(part==120 && bathKitState204.x>.5){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        if(part==121 || part==122){
            float shape=smoothstep(.958,.982,point.y)*(1.-smoothstep(1.078,1.106,point.y));
            float cx=part==121?4.491:4.555;
            p.x=cx+(point.x-cx)*(1.+shape*(part==121?-.19:.24));
            p.z=6.677+(point.z-6.677)*(1.+shape*(part==121?.08:-.14));
        }
        mat4 at=bathKit204[part-119];
        p=(at*vec4(p,1.)).xyz;
        N=mat3(at)*N;
    }else if(part==116){
        p.y-=.0085*bathDaily203.x;
    }else if(part==117){
        float loose=1.-smoothstep(.88,1.40,point.y);
        p.z-=.030*loose*bathDaily203.y;
        p.x+=.008*loose*bathDaily203.y*sin((point.y-.88)*19.);

        // This is the hanging cloth only, not the folded service towel or any tile.
        float edge222=1.-smoothstep(.884,1.162,point.y);
        float clothWave222=sin(roomTime*5.1+point.x*35.+(point.y-.89)*7.0)+.21*sin(roomTime*7.3-point.x*23.);
        float softFan222=bathWarmer222.w*(1.-.24*bathWarmer222.y);
        float weightedHem258=bathWarmer222.y*edge222*edge222;
        p.y-=.0036*weightedHem258;
        p.z-=.0013*weightedHem258;
        p.z-=.0025*softFan222*edge222*edge222*clothWave222;
        p.x+=.0007*softFan222*edge222*sin(roomTime*4.0+point.y*12.+point.x*8.);
        N=normalize(N+vec3(.012*softFan222*edge222*cos(roomTime*5.1+point.x*35.),-.009*softFan222*edge222*clothWave222,0.));

    }else if(part==118){
        if(bathSoap241.w<=0. || shadowPass!=0){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        vec3 f=bathSoap241.w>1.
            ? vec3(1.34,.30,1.23)*(1.-.49*max(0.,bathSoap241.w-1.05))
            : vec3(.94,1.+.21*bathSoap241.w,.94);
        p=bathSoap241.xyz+(point-vec3(5.238,1.082,6.631))*f;
        N=normalize(N/f);
    }else if(part==166){
        float f=clamp(bathLiner204.x,0.,1.);
        if(f>=.994){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        float fold=smoothstep(.67,.94,f);
        vec3 scale=mix(vec3(1.),vec3(.67,.0742,.32),fold);
        vec3 pivot=vec3(4.202,.014,6.203);
        p=pivot+(p-pivot)*scale;
        N=normalize(N/scale);
        p+=vec3(.210*smoothstep(.27,.43,f)*(1.-smoothstep(.75,1.,f))-.037*smoothstep(.78,1.,f),
                .348*smoothstep(0.,.27,f)+.775*smoothstep(.43,.74,f)-.0299*smoothstep(.89,1.,f),
                .076*smoothstep(.77,1.,f));
    }else if(part==167){
        if(bathLiner204.x<.994){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
    }else if(part==168){
        if(kind!=2){
            float w=clamp(bathLiner204.w,0.,1.);
            float hem=clamp((1.580-point.y)/.635,0.,1.);
            p.y-=.013*w*hem*hem;
            p.z+=.007*w*hem*hem;
            p.x=5.445+(p.x-5.445)*(1.-.032*w*hem);
            tint*=mix(vec3(1.),vec3(.859,.884,.920),w*(.41+.59*hem));
        }
    }else if(part==125){
        float c=cos(bathMakeup205),s=sin(bathMakeup205);
        mat3 r=mat3(c,0.,-s,0.,1.,0.,s,0.,c);
        vec3 pivot=vec3(5.430,1.263,6.806);
        p=pivot+r*(p-pivot)+vec3(0.,.525,0.);
        N=r*N;
    }else if(part==126){
        p.y+=.525;
    }else if(part==153){
        float flow=bathAccess192.z;
        float catchWater=max(bathDaily203.w,bathKitState204.y);
        const vec3 spout=vec3(4.881,1.0718,6.659);
        const vec3 impact=vec3(4.881,.9212,6.659);
        if(shadowPass!=0 || (uv0.x<9. && flow<.02)){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        if(uv0.x>=9.){
            float id=floor(uv0.x-10.);
            vec2 corner=vec2(fract(uv0.x-10.)*2.5,uv0.y);
            vec3 drop=impact;
            float radius=.00066;
            float opacity=1.;
            if(id<8.){
                // Spawn at the measured receiver, never in midair or up by the nozzle.
                float phase=fract(roomTime*(5.15+.17*id)+id*.381);
                float t=phase*.092;
                float angle=id*2.399963+floor(roomTime*2.)*.6;
                drop.xz+=vec2(cos(angle),sin(angle))*(.003+.102*t);
                drop.y+=max(0.,.47*t-4.905*t*t);
                if(flow<.17 || catchWater>.34){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
                opacity=flow*(1.-phase);
            }else{
                float branch=id-8.;
                float t=basinTail49-(branch<.5?.14:(branch<1.5?.29:.42));
                if(t<0. || t>.213 || catchWater>.45){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
                float fall=min(.1755,t);
                drop=spout+vec3((branch-1.)*.0014, -4.905*fall*fall,t*.004);
                if(t>.1755){
                    // A small final, bottom-up recoil after the last falling drops.
                    float recoil=t-.1755;
                    drop.y=impact.y+max(0.,.21*recoil-4.905*recoil*recoil);
                    drop.x+=(branch-1.)*.08*recoil;
                }
                opacity=1.-.42*branch/2.;
                radius=(t<.1755?.00115:.00063)*(1.-branch*.13);
            }
            vec3 toEye=normalize(eye-drop);
            vec3 side=normalize(vec3(-toEye.z,0.,toEye.x));
            vec3 up=normalize(cross(toEye,side));
            p=drop+radius*(side*(corner.x*2.-1.)+up*(corner.y*2.-1.)*1.25);
            p.y=max(p.y,impact.y);
            N=toEye;
            uv=vec2(10.+corner.x+2.*floor(clamp(opacity,0.,1.)*7.),corner.y);
        }else{
            p.xz=spout.xz+(p.xz-spout.xz)*(.34+.66*flow);
            p.y=mix(impact.y,spout.y,clamp((p.y-.9203)/.1514,0.,1.));
            p.y=mix(p.y,spout.y+(p.y-spout.y)*.415,bathDaily203.w);
            p.y=mix(p.y,spout.y+(p.y-spout.y)*.144,bathKitState204.y);
        }
    }else if(part==154){
        float u=uv.x;
        float f=clamp(bathAccess192.w,0.,1.); // 0=open, 1=closed
        p.z+=mix(6.405,4.826,f)*(1.-u)+6.805*u-point.z;
        if(uv.y>1.5){
            p.z+=point.z-mix(4.826,6.805,u);
            uv.y-=2.;
        }else{
            float v=uv.y;
            // Uneven internal pleats; untouched 11% grip edge and top hooks.
            float inner258=smoothstep(.11,.25,u)*(1.-smoothstep(.83,.97,u));
            float a=6.283185307*(7.*u+.023*sin(6.283185307*v));
            a+=.16*inner258*v*(sin(19.*u+1.13)+.34*sin(43.*u-.37));
            float g=mix(.042,.021,f)-(.042-.021)*0.; // opened stack has deeper pleats
            float exposed49=(1.-smoothstep(.12,.77,abs(p.z-5.27)));
            float hem49=1.-smoothstep(.57,1.03,point.y);
            float fresh49=bathWater49.z*bathWater49.y*float(bathWater49.x<1.5);
            float soaked49=clamp(max(fresh49,.76*max(bathWet204.x,bathWet204.y)),0.,1.)*exposed49*hem49;
            p.y-=.0075*soaked49;
            p.y-=.0022*inner258*hem49*(.55+.45*sin(32.*u+2.3));
            float diff=g-.021-.0060*soaked49;
            p.x+=diff*sin(a)*(.27+.73*v);
            p.z+=(point.z-mix(4.826,6.805,u))*mix(.27,1.,f);
            float slope=g*cos(a)*(.27+.73*v)*43.9823/max(.4,6.805-mix(6.405,4.826,f));
            N=normalize(vec3(N.x,N.y,-slope*N.x));
        }
    }else if(part==108){
        int id=int(uv0.x+.5);
        int drawer=id>=4 && id<=6?(id<6?0:2):-1;
        bool rack=false; // both live chocolates/butter moved to fixed food shelf in 105
        bool carried=id+1==int(foodState.x+.5);
        if(!carried && (((int(foodState.y+.5)>>id)&1)!=0 ||
           (drawer<0 ? foodState.w : foodState.z)<.001)){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        p.z+=fridgeShiftZ;
        int role=int(uv0.y+.5);
        float opened=carried?foodUnpack.x:0.;
        float used=carried?foodUnpack.y:0.;
        if((carried && (id==10 || id==11) && foodUnpack.z>.64) ||
           (role==2 && ((id!=7 && opened<.49) || used>.98)) || (role==3 && opened<.49) ||
           (role==4 && opened>.49)){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        if(carried){
            if(role==1 && opened>0.){
                if(id==1){
                    float t=1.30*opened;
                    mat2 rot=mat2(cos(t),sin(t),-sin(t),cos(t));
                    p.xy=foodLidPivot.xy+rot*(p.xy-foodLidPivot.xy);N.xy=rot*N.xy;
                }else{
                    float t=opened;
                    float set=smoothstep(.18,1.,t);
                    vec3 delta=id==0?vec3(.028,-.151,-.092):id==2?vec3(-.055,-.070,.100):
                        id==3?vec3(-.046,-.028,.097):id==4?vec3(-.052,-.067,.104):
                        id==7?vec3(-.042,-.044,.109):id==8?vec3(-.050,-.069,.103):
                        id==9?vec3(-.052,-.045,.102):vec3(-.051,-.018,.110);
                    float angle=id==0?0.:id==2?-.50:id==4?.16:-.25;
                    mat2 rz=mat2(cos(angle*set),sin(angle*set),-sin(angle*set),cos(angle*set));
                    p.xy=foodLidPivot.xy+rz*(p.xy-foodLidPivot.xy);N.xy=rz*N.xy;
                    float screw=id==0?6.28318*smoothstep(0.,.53,t):0.;
                    mat2 twist=mat2(cos(screw),sin(screw),-sin(screw),cos(screw));
                    p.xz=foodLidPivot.xz+twist*(p.xz-foodLidPivot.xz);N.xz=twist*N.xz;
                    p+=delta*set+vec3(0.,.052*sin(3.14159*t)+.026*smoothstep(0.,.20,t)*(1.-set),0.);
                }
            }
            if(role==2 && used>0.){
                p=mix(p,vec3(foodLidPivot.x,foodLidPivot.y-.040,foodLidPivot.z),used);
            }
            p=(foodTransform*vec4(p,1.)).xyz;N=normalize(mat3(foodTransform)*N);
        }
        else if(drawer>=0){p.x+=foodDrawers[drawer];}
        else if(rack){
            float swing=1.78*fridgeDoors.y;
            mat2 turn=mat2(cos(swing),-sin(swing),sin(swing),cos(swing));
            vec2 hinge=vec2(-3.155,3.825+fridgeShiftZ);
            p.xz=hinge+turn*(p.xz-hinge);N.xz=turn*N.xz;
        }
        uv=vec2(0.);
        float artTag=uv0.y-float(role);
        bool artFront=abs(artTag-.15)<.017;
        bool artTop=abs(artTag-.30)<.017;
        if(id>=0 && id<10 && (artFront || artTop)) {
            // Keep the cooked parcel's original tag; use coordinates before any lid/item transform.
            uv=foodArtStockUv(id,point,artTop);
            kind=64;
            foodArtId=id;
        }
        localPoint=p;
    }else if(part==105){
        int i=point.z>7.74?(point.y<1.2?3:4):(point.y<1.2?0:(point.z<5.279?1:2));
        vec2 hinge=i==0?vec2(-3.268,5.341):(i==1?vec2(-3.539,4.705):
             (i==2?vec2(-3.539,5.852):(i==3?vec2(-3.251,8.333):vec2(-3.522,8.347))));
        float arc=i==0?1.48:(i==1?1.45:(i==2?-1.45:(i==3?-1.42:-1.39)));
        float a=arc*(i==4?kitchenCabinetEnd:kitchenCabinetDoors[i]);
        mat2 swing=mat2(cos(a),-sin(a),sin(a),cos(a));
        p.xz=hinge+swing*(p.xz-hinge);
        N.xz=swing*N.xz;
    }else if(part==109){
        if(coldFog.x<.005 || shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        float baseV=fract(uv0.y);
        bool crest=baseV<.00001 && point.y>1.20;
        float lane=clamp(floor(uv0.y)-(crest?1.:0.),0.,2.);
        float v=crest?1.:baseV;
        vec2 author=vec2(-3.63,7.67)+.015*vec2(.8*sin(2.4*lane),cos(2.4*lane));
        float extent=smoothstep(.0,1.82,coldFog.y);
        vec2 ribbon=point.xz-author;
        p.x=-3.15+(.10+.37*extent)*v+ribbon.x*.64;
        p.y=.582-.105*lane-(.04+.159*extent)*v*v+ribbon.x*.45+ribbon.y*.72;
        p.z=4.16+fridgeShiftZ+.151*(lane-1.)+.086*v*(1.-lane)
            +ribbon.y*(1.61+1.43*v)+.015*v*sin(7.*v+.7*lane-roomTime*1.7);
        uv=vec2(uv0.x,lane+.95*v);
    }else if(part==101){
        // The authored strips end at exact UV integers. Decode a crest before
        // taking fract, so a strip never teleports to a different emitter.
        float baseV=fract(uv0.y);
        bool crest=baseV<.00001 && point.y>1.20;
        float lane=clamp(floor(uv0.y)-(crest?1.:0.),0.,5.);
        float v=crest?1.:baseV;
        vec4 emission=lane<3.?vec4(-3.63,mix(1.076,1.057,kitchenCook.z),7.665-.031*kitchenCook.z,kitchenCook.y):
            lane<4.?vec4(vec3(-3.405,mix(.997,drinks.z>.5?1.061:1.030,smoothstep(.5,4.85,drinks.y)),4.940)
                        +(teaSip.w==6.?teaSip.xyz:vec3(0.)),kitchenVapor.x):
            lane<5.?kitchenBowlVapor:kitchenDishVapor;
        if(emission.w<.004 || shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        vec3 inlet=vec3(-3.69,1.690,7.447);
        float draw=clamp(pantry.z,0.,1.)*(1.-smoothstep(.25,.80,length(emission.xz-inlet.xz)));
        float rise=lane<3.? .31+.040*lane:lane<4.? .20: .24;
        float buoyant=mix(.24,1.,smoothstep(.01,.57,v));
        float extent=mix(rise,min(.63,inlet.y-emission.y),draw*.93);
        vec2 author=vec2(-3.63,7.67)+.015*vec2(.8*sin(2.4*lane),cos(2.4*lane));
        // Widen the upper plume as it entrains air, not the seam source.
        // The authored crossed strips still share a single transparent draw.
        vec2 ribbon=(point.xz-author)*(lane<3.? .69+.91*buoyant:.49+.61*buoyant);
        vec2 drift=vec2(.018*sin(2.25*roomTime-4.8*v+lane*1.12),
                        .016*cos(1.91*roomTime-4.1*v+lane*1.03))*v;
        float intake=draw*smoothstep(.12,.98,v)*.93;
        vec2 base=emission.xz+(lane<3.? .016*vec2(cos(2.4*lane),sin(2.4*lane)):vec2(0.));
        p.xz=mix(base,inlet.xz,intake)+drift*(1.-.76*intake)+ribbon*(1.-.38*intake);
        p.y=emission.y+extent*v;
        uv=vec2(uv0.x,lane+.95*v);
    }else if(part==107){
        int tag=int(uv0.x+.5);
        if(tag==3){
            int label=int(uv0.y+.5);
            int second=int(clamp(microwaveState.z,0.,59.)+.5);
            int digit=label/8;
            int segment=label-digit*8;
            const int mask[10]=int[10](63,6,91,79,102,109,125,7,127,111);
            int value=digit==0?0:(digit==1?second/10:second%10);
            bool shown=label==24 || (digit<3 && (mask[value] & (1<<segment))!=0);
            if(!shown || shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        }else if((tag==4 || tag==5) && shadowPass!=0){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        if(tag==1 || tag==2){
            vec2 pivot=tag==1?vec2(-3.511,4.752):vec2(-3.659,4.585);
            float a=tag==1?(-1.56*microwaveState.x):microwaveState.y;
            mat2 turn=mat2(cos(a),-sin(a),sin(a),cos(a));
            p.xz=pivot+turn*(p.xz-pivot);N.xz=turn*N.xz;
        }
        p.y+=.24;
    }else if(part==106){
        int tag=int(uv0.x+.5);
        int tool=tag<=2?0:((tag>=3 && tag<=5) || tag==8 || tag==10 || tag==12)?1:2;
        vec4 pose=applianceState[tool];
        int phase=int(pose.y+.5);
        float stepT=pose.z;
        float filled=phase==2?1.-pose.w:smoothstep(0.,.34,stepT);
        bool movingVessel=pose.x>.5 && tool>0;
        if((tag==2 && phase==0) || ((tag==5 || tag==7) && (phase==0 || filled<.004))
            || (shadowPass!=0 && (tag==4 || tag==5 || tag==7 || (movingVessel && tag>=8)))){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        if(tag==1 || tag==2){
            float press=phase==1?smoothstep(0.,.12,stepT):phase==2?1.-smoothstep(0.,.43,stepT):0.;
            float release=smoothstep(.10,.91,stepT);
            float bounce=phase==2?sin(6.283185*release)*(1.-release)*1.26:0.;
            p.y-=.030*press;
            if(tag==2){p.y+=.011*bounce;tint*=mix(vec3(1.),vec3(1.03,.88,.66)-prep101.y*vec3(.15,.20,.19),phase==2?1.:stepT); }
        }
        if(tag==4){
            float a=phase==1?78.*stepT:phase==2?78.:0.;
            mat2 spin=mat2(cos(a),sin(a),-sin(a),cos(a));
            vec2 pin=vec2(-3.709,6.165);
            p.xz=pin+spin*(p.xz-pin);N.xz=spin*N.xz;
        }
        if(tag==12){
            bool inMix=phase==1 && stepT<.67;
            if(!inMix && pose.x> -1.5){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            if(inMix){
                vec2 centre=vec2(-3.709,6.165);
                vec2 r=p.xz-centre;
                float angle=stepT*(5.5+7.0*sin(stepT*2.));
                  // Separate the pieces as they spiral into the jar.
                  float lift=.008*sin(18.*stepT+dot(r,vec2(38.,61.)))*smoothstep(.02,.17,stepT);
                mat2 vortex=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
                float sink=smoothstep(.16,.67,stepT);
                p.xz=centre+vortex*r*mix(1.,.21,sink);
                p.y=mix(p.y+.025+lift,1.041,sink);
                N.xz=vortex*N.xz;
                tint=mix(vec3(.85,.29,.38),vec3(.97,.78,.44),smoothstep(.15,.3,-pose.x));
            }
            if(!inMix && filled>.50)p.y+=.023;
            if(pose.x< -2.5){
                vec3 local=p-vec3(-3.709,1.043,6.165);
                p.y-=.004;
                p.xz-=local.xz*.08;
            }
            if(pose.x< -2.5)tint=pose.x< -3.5?vec3(.98,.61,.14):vec3(.99,.86,.61);
            bool dropping=foodUnpack.z>=.55 && (foodState.x==6. || foodState.x==11. || foodState.x==12.);
            if(dropping){
                float fall=smoothstep(.55,.93,foodUnpack.z);
                p.y+=.186*(1.-fall);
                p.xz-=.016*(1.-fall);
            }
        }
        if(tag==5 || tag==7){
            vec2 centre=vec2(-3.709,6.165);
            float bottom=tag==5?1.043:1.004;
            vec2 r=p.xz-centre;
            float speed=phase==1?1.:0.;
            if(tag==5 && pose.x<-.5){
                tint=pose.x< -3.5?vec3(.98,.68,.32):pose.x< -2.5?vec3(.95,.86,.65):pose.x< -1.5?vec3(.86,.33,.46):vec3(.96,.93,.87);
                if(filled<.5 && pose.x< -1.5)filled=.06;
                else{filled*=.63;tint=vec3(.99,.94,.89);}
            }
            p.xz=centre+r*mix(.82,1.,filled);
            p.y=bottom+(p.y-bottom)*filled+speed*.0018*sin(33.*r.x+24.*roomTime)*cos(41.*r.y-19.*roomTime)*filled;
        }
        if(tag==5 && pose.x>-.5){
            float fruitCode=pose.x>.5?pose.x-1.:-pose.x;
            if(fruitCode>.15)tint=fruitCode>.25?vec3(1.,.68,.27):vec3(.93,.84,.55);
            if(phase==1){
                float mixed=smoothstep(.09,.72,stepT);
                tint=mix(vec3(.98,.91,.77),tint,mixed);
            }
        }
        if(tag==5 && phase==1){
            float h=smoothstep(1.047,1.092,p.y);
            p.y-=.023*h*(1.-smoothstep(.0,.049,length(p.xz-vec2(-3.709,6.165))))*smoothstep(0.,.35,stepT)*(1.-smoothstep(.81,1.,stepT));
        }
        if((tag==10 || tag==11) && phase==2){
            // Lift the lid clear of the rim, slide entirely to the spare
            // rear spot, then lower. The same path reverses without a clip.
            float slide=smoothstep(.15,.68,stepT);
            float lift=.028*smoothstep(0.,.16,stepT);
            float settle=(.936-(tag==10?1.196:1.094)-.028)*smoothstep(.76,1.,stepT);
            p+=vec3(-.005*slide,lift+settle,(tag==10?-.135:.145)*slide);
        }
        if(movingVessel && (tag==4 || tag==5 || tag==7 || tag==8 || tag==9)){
            p=(applianceTransfer*vec4(p,1.)).xyz;
            N=mat3(applianceTransfer)*N;
        }else if(tool==1){p.xz+=vec2(-.008,.305);}
        else if(tool==2){p.xz+=vec2(.308,-1.664);}
    }else if(part==104){
        int state=int(mixes.w+.5);
        int recipe=(state&7)-1;
        int variation=int(uv0.y+.5);
        bool show=recipe>=0 && int(uv0.x+.5)==recipe;
        if(recipe==6){
            bool prep=(state&64)!=0, tossed=(state&128)!=0;
            if(variation==1)show=show && !prep && (state&8)!=0;
            if(variation==2 || variation==3)show=show && !prep && ((state>>4)&3)==variation-1;
            if(variation==4)show=show && (!prep || tossed);
            if(variation==5)show=show && !prep;
            if(variation==6)show=show && prep;
        }else{
            if(variation==1)show=show && (state&8)!=0;
            if(variation>=2)show=show && (state>>4)==variation-1;
        }
        bool carried=surfaceTilt.z==float(recipe+4);
        if(!show || (carried && shadowPass!=0)){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        if(carried){p=(kitchenTray*vec4(p,1.)).xyz;N=mat3(kitchenTray)*N;}
        else if(recipe>=0 && mealLanding[clamp(recipe+4,0,15)].w>.5)p+=mealLanding[clamp(recipe+4,0,15)].xyz;
        else if(baking.w==float(recipe+4))p+=vec3(1.478,-.151,.384);
    }else if(part==103 && abs(uv0.x-180.)<.1){
        int id=int(bevState.x+.5)-1;
        bool can=id>=0 && (id<4 || (id>=9 && id<14));
        float phase=bevState.z;
        float pulse=smoothstep(.24,.43,phase)*(1.-smoothstep(.56,.93,phase));
        if(!cookFx98 || !can || pulse<.003 || shadowPass!=0){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        const vec3 origin=vec3(-3.53,1.555,4.230);
        float v=clamp(uv0.y,0.,1.);
        vec2 radial=p.xz-origin.xz;
        float rs=id==3?.0275/.0305:(id==11||id==13)?.0241/.0271:id==12?.0274/.0271:1.;
        p.xz=origin.xz+vec2(0.,.010*(rs-1.))+radial*rs*(.48+.68*v)*(.58+.42*pulse)
                 +vec2(.003*sin(roomTime*7.+4.*v),.002*cos(roomTime*8.+2.*v))*v;
        p.y=origin.y+(p.y-origin.y)*(.65+.35*pulse)-(id==3?.037:(id==11||id==13)?.011:id==12?.030:0.);
        p=(bevMatrix*vec4(p,1.)).xyz;N=mat3(bevMatrix)*N;
        uv=vec2(-15.,v);opacity=pulse;
    }else if(part==103 && uv0.x>=139.5 && uv0.x<144.5){
        int tag=int(uv0.x+.5);
        int id=tag==141?0:tag==143?1:tag==144?2:-1;
        bool carried=id>=0 && int(barFlavor.x+.5)==id+1;
        if(shadowPass!=0 || barMix.w<.5 ||
           (!carried && ((tag<=141 && fridgeDoors.x<.005) ||
            (id>=0 && (int(barFlavor.w+.5)&(1<<id))!=0)))){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        if(tag<=141){p.z+=fridgeShiftZ;}
        if(carried){p.xyz+=barMove.xyz;}
        else if(tag<=141){p.x+=foodDrawers.y;}
        opacity=0.;
        uv.x=tag==141?(carried?-12.:-11.):0.;
    }else if(part==103 && uv0.x>=129.5 && uv0.x<139.5){
        int tag=int(uv0.x+.5);
        const vec3 canonical=vec3(-3.53,1.410,4.22);
        vec4 site=bevSites[14];
        bool held=bevState.x==15.;
        if(barMix.w<.5 || shadowPass!=0 || (!held && site.w<=0.)){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        opacity=tag==130?bevChill[3].z:tag==131?-barInk.w:0.;
        float fill=clamp(barMix.x,0.,1.);
        // Integrate the tapered glass rather than treating height as volume.
        const float r0=.026,k=.0681818;
        float target=(180.*fill+(barFlavor.y>.5 ? 15.*smoothstep(.0,.53,fill) : 0.))*.000001;
        float h=target/(3.14159265*r0*r0);
        for(int iter=0;iter<3;iter++){
            float vol=3.14159265*(r0*r0*h+r0*k*h*h+k*k*h*h*h/3.);
            h-= (vol-target)/(3.14159265*pow(r0+k*h,2.));
        }
        float level=.012+clamp(h,0.,.097);
        if(tag==134){
            if(barMix.z<.002){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            int src=clamp(int(bevState.x)-1,0,13);
            const float bottleneck[14]=float[14](.145,.145,.145,.108,.154,.148,.151,.188,.188,.145,.145,.134,.115,.134);
            vec3 lip=canonical+vec3(0.,bottleneck[src]-((src<4||src>=9)?.003:.006),(src<4||src>=9)?(src==3?.009016:(src==11||src==13)?.008893:src==12?.010111:.010):0.);
            vec3 nose=(bevMatrix*vec4(lip,1.)).xyz;
            // Put the lower end into the live free surface, never on top of the rim.
            vec3 into=site.xyz+vec3(.001,level-.001,.001);
            float v=clamp((point.y-canonical.y)/.125,0.,1.);
            p=mix(into,nose,v)+vec3(.008,-.026,.004)*v*(1.-v)+vec3(point.x-canonical.x,0.,point.z-canonical.z)*barMix.z;
            tint=mix(barStreamInk,vec3(.88,.94,.99),.25);
        }else{
            if((tag==131 && fill<.004) || (tag==132 && barFlavor.y<.5) || (tag==133 && barFlavor.z<.5)){
                gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
            }
            if(tag==131){
                vec2 rim=(p.xz-canonical.xz)/.0311;
                float v=clamp((point.y-canonical.y-.012)/(.091-.012),0.,1.);
                float y=max(.01205,mix(.01205,level,v)+v*.00038*sin(roomTime*8.+p.x*110.)*cos(p.z*111.-roomTime*5.));
                // Keep the top disk inside the real tapered inner ceramic/glass wall.
                float inner=.026+(.0335-.026)*((y-.012)/.110);
                if(held){
                    // Level remains gravity-aligned in a tilted hand, bounded by the glass rim.
                    vec3 up=transpose(mat3(bevMatrix))*vec3(0.,1.,0.);
                    y=clamp(y-v*dot(up.xz,rim*(inner-.00040))/max(.50,up.y),.012,.116);
                    N=normalize(mix(N,up,v*v));
                }
                inner=.026+(.0335-.026)*((y-.012)/.110);
                p.xz=canonical.xz+rim*(inner-.00040);p.y=canonical.y+y;
                tint=barInk.rgb;
            }
            if(tag==132){
                p.y+=max(.030,level)-.091+fill*.0019*sin(roomTime*3.4+point.z*91.);
                p.x+=fill*.0015*sin(roomTime*3.8+p.z*65.);
                p.z+=fill*.0010*cos(roomTime*4.2+p.x*71.);
                vec2 offset=p.xz-canonical.xz;
                float radius=.026+.0075*clamp((p.y-canonical.y-.012)/.110,0.,1.);
                p.xz=canonical.xz+offset*min(1.,(radius-.0010)/max(length(offset),.001));
            }
            if(tag==133)p.y+=fill*.00085*sin(4.*roomTime);
            if(tag==133 && barFlavor.z>1.5){
                // Same adapted wedge geometry, lemon rind/pith/pulp pigments.
                tint=vec3(min(1.,.32+.74*pigment.r),min(.98,.18+.82*pigment.g),.42*pigment.b);
            }
            if(held){p=(bevMatrix*vec4(p,1.)).xyz;N=mat3(bevMatrix)*N;}
            else {p+=site.xyz-canonical;}
        }
        uv.x=tag==132?-11.:tag==131?-13.:tag==134?-14.:0.;

    }else if(part==103){
        int tag=int(uv0.x+.5);
        bool stockFluid=tag>=145 && tag<=149;
        bool cap=(tag>=120 && tag<130) || tag>=160;
        int id=tag>=150?tag-(cap?151:141):stockFluid?tag-141:tag-(cap?120:110);
        bool held=bevState.x==float(id+1);
        vec4 site=bevSites[clamp(id,0,13)];
        if(id<0 || id>13 || (!held && (site.w<0. || (site.w==0. && bevState.y<.005))) || shadowPass!=0){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        // Monster102 uses two explicitly tagged meshes; only one is rasterized.
        bool monster=id<4 || id>=9; // all seven cans have the new geometry
        bool lodTagged=monster && uv0.y>=13.99 && uv0.y<15.30;
        bool close=held || distance(eye,site.xyz+vec3(0.,.07,0.))<.96;
        bool high=uv0.y>=14.99;
        if(lodTagged && high!=close){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        float movingPart=lodTagged?uv0.y-floor(uv0.y+.001):0.;
        int crushSlot=id==3?5:id==11?6:id==12?7:id==13?8:id<3?id:id-6;
        bool crushed=(monster && (int(bevState.w)&(1<<(14+clamp(crushSlot,0,8))))!=0);
        float crush=monster?(held && bevState.z>1.?clamp(bevState.z-1.,0.,1.):float(crushed)):0.;
        opacity=cap||stockFluid?0.:bevChill[id/4][id%4];
        const float heights[14]=float[14](.145,.145,.145,.108,.154,.148,.151,.188,.188,.145,.145,.134,.115,.134);
        vec3 canonical=vec3(-3.53,1.410,4.22);
        if(stockFluid){
            if(held && id==exactLiquidId127){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            float frac=sourceFill[id/4][id%4];
            if(frac<.003){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            // Fit Coke and Fanta directly to measured interior shape and
            // gravity plane. Only a held, near-horizontal/inverted pour needs
            // a full cavity with world-horizontal fragment clipping.
            vec3 localUp=held?transpose(mat3(bevMatrix))*vec3(0.,1.,0.):vec3(0.,1.,0.);
            if(id==7 || id==8){
                float t=max(uv0.y,0.);
                vec2 source=p.xz-canonical.xz;
                float deep=held?1.-smoothstep(.40,.54,localUp.y):0.;
                vec3 safeUp=vec3(localUp.x,max(.54,localUp.y),localUp.z);
                vec3 local=deep>=.999?vec3(0.,mix(id==7?.00835:.016,.180,t),0.):liquid105Place(id,source,t,frac,safeUp);
                if(deep>.001){
                    float bottom=id==7?.00835:.016;
                    float y=mix(local.y,mix(bottom,.180,t),deep);
                    float len=length(source),rho=len/(id==7?.0181:.0188);
                    vec2 dir=len>1e-7?source/len:vec2(1.,0.);
                    vec3 shaped=liquid105Shape(id,y,dir,atan(dir.y,dir.x),rho);
                    // Never interpolate XZ across a concave mold waist: it
                    // would cut a chord straight through the actual bottle.
                    local=vec3(shaped.x,y,shaped.y);
                    float baseWorldY=(bevMatrix*vec4(canonical,1.)).y;
                    float lateral=(id==7?.025:.027)*length(localUp.xz);
                    float lo=min(bottom*localUp.y,.180*localUp.y)-lateral;
                    float hi=max(bottom*localUp.y,.180*localUp.y)+lateral;
                    float cutoff=baseWorldY+mix(hi+.005,mix(lo,hi,frac),deep);
                    opacity=-(10.+cutoff);
                }
                if(id==8 && uv0.y< -5.5)local=p-canonical;
                p=canonical+local;
                if(held && t>.999 && N.y>.5 && deep<.001 && local.y<.1799
                    && local.y>(id==7?.00845:.01145)) N=normalize(localUp);
            }else{
                const float fillH[5]=float[5](.124,.116,.116,.155,.158);
                float t=uv0.y,level=.012+t*(fillH[id-4]-.012)*frac;
                float y=level;
                vec2 source=p.xz-canonical.xz;
                // Match the final scaled radius, not the unscaled stock mesh.
                if(held && localUp.y>=.54 && length(localUp.xz)>.003 && t>0.00001){
                    float k=t/localUp.y;
                    float d=k*abs(dot(localUp.xz,source))*1.36+.001;
                    float lo=clamp(level-d,.012,fillH[id-4]),hi=clamp(level+d,.012,fillH[id-4]);
                    for(int j=0;j<8;j++){
                        float mid=.5*(lo+hi);
                        float taper=liquidRadius103(id,mid);
                        if(mid+k*taper*dot(localUp.xz,source)<level)lo=mid;else hi=mid;
                    }
                    y=.5*(lo+hi);
                    if(t>.999 && N.y>.5 && y>.0122 && y<fillH[id-4]-.0002)N=normalize(localUp);
                }
                float taper=liquidRadius103(id,y);
                p.xz=canonical.xz+source*taper;
                p.y=canonical.y+y;
            }
        }
        if(cap){
            float opened=held?clamp(bevState.z,0.,1.):float((int(bevState.w)&(1<<id))!=0);
            if(id<4 || id>=9){
                float angle=lodTagged?(movingPart>.15?(0.92*sin(3.14159265*opened)+.10*opened):1.33*smoothstep(.22,.88,opened)):.83*opened;
                mat2 turn=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
                vec2 canScale=id==3?vec2(.108/.145,.0275/.0305):(id==11||id==13)?vec2(.134/.145,.0241/.0271):id==12?vec2(.115/.145,.0274/.0271):vec2(1.);
                vec2 pivot=lodTagged?(movingPart>.15?canonical.yz+vec2(.1413,-.0008)*canScale:canonical.yz+vec2(.14025,.0018)*canScale):vec2(canonical.y+heights[id]-.002,canonical.z);
                p.yz=pivot+turn*(p.yz-pivot);N.yz=turn*N.yz;
            }else{
                if(opened>.998){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
                if(id==4 || id==7){
                    // Crown cap tilts away as it releases rather than unscrewing.
                    float t=smoothstep(.08,.82,opened);
                    float a=.74*t;
                    mat2 pry=mat2(cos(a),sin(a),-sin(a),cos(a));
                    vec2 pivot=canonical.yz+vec2(heights[id]-.007,-.010);
                    p.yz=pivot+pry*(p.yz-pivot);N.yz=pry*N.yz;
                    p+=vec3(.025*t*t,.044*t,.012*t);
                }else{
                    float angle=opened*4.4;
                    mat2 turn=mat2(cos(angle),-sin(angle),sin(angle),cos(angle));
                    p.xz=canonical.xz+turn*(p.xz-canonical.xz);N.xz=turn*N.xz;
                    p+=vec3(.032*opened*opened,.047*opened,.005*opened);
                }
            }
        }
        if(crush>.001){
            vec3 q=p-canonical;
            float h=clamp(q.y/heights[id],0.,1.);
            float theta=atan(q.z,q.x+1e-6);
            float middle=sin(3.14159265*h);
            float fold=sin(h*20.+1.8*cos(theta)+.8*sin(theta*3.));
            float corner=cos(theta*3.2+h*7.8);
            float squeeze=1.-crush*middle*(.17+.15*fold+.12*corner);
            q.xz*=squeeze;
            q.x+=crush*.0055*middle*sin(h*8.);
            q.z+=crush*.004*middle*cos(h*9.);
            q.y=q.y*(1.-.46*crush)+crush*.0048*middle*fold;
            p=canonical+q;N=normalize(vec3(N.x,N.y/(1.-.46*crush),N.z));
        }
        if(held){
            p=(bevMatrix*vec4(p,1.)).xyz;N=mat3(bevMatrix)*N;
        }else{
            if(site.w==0.){
                float angle=3.14159265+1.78*fridgeDoors.y; // every packaged beverage lives on chiller door
                mat2 rot=mat2(cos(angle),-sin(angle),sin(angle),cos(angle));
                p.xz=canonical.xz+rot*(p.xz-canonical.xz);N.xz=rot*N.xz;
            }
            p+=site.xyz-canonical;
        }
        uv.x=stockFluid?float(-20-id):cap?0.:float(id+1);
    }else if(part==102){
        bool board=kitchenCook.w>4.5;
        bool served=abs(kitchenCook.w-4.)<.1;
        bool carryingSoup=surfaceTilt.z==1.;
        bool carryingBreakfast=surfaceTilt.z==2.;
        bool sliced=prepState.x>5.5 && abs(kitchenCook.w-1.)<.1;
        if(uv0.x>=49.5){
            int id=int(uv0.x+.5);
            bool show=true;
            float teaMove=smoothstep(0.,1.,teaPrep108.y);
            bool tap108=teaPrep108.x==1., fill108=teaPrep108.x==2.;
            vec3 kettleOrigin=vec3(-3.525,.952,5.186);
            vec3 kettleSite=kettleOrigin;
            float turn108=0., pitch108=0.;
            if(tap108){
                kettleSite=mix(kettleOrigin,vec3(-3.598,.833,5.614),teaMove);
                kettleSite+=vec3(.18,.14,0.)*sin(3.14159265*teaMove);
                turn108=-2.346*smoothstep(.35,.93,teaMove);
            }else if(fill108){
                vec3 carried=teaCargo108.w==3.?teaCargo108.xyz:kettleOrigin;
                kettleSite=mix(carried,vec3(-3.553362,1.128775,7.228607),teaMove);
                kettleSite+=vec3(.09,.17,0.)*sin(3.14159265*teaMove);
                turn108=-1.48*smoothstep(.30,.90,teaMove);
                pitch108=-.74*smoothstep(.68,1.,teaMove);
            }
            if(teaCargo108.w==1. || teaCargo108.w==2.)kettleSite=teaCargo108.xyz;
            if(teaCargo108.w==2.)turn108=teaPrep108.z;
            mat2 kettleYaw=mat2(cos(turn108),sin(turn108),-sin(turn108),cos(turn108));
            mat2 kettleTilt=mat2(cos(pitch108),sin(pitch108),-sin(pitch108),cos(pitch108));
            if(id==61 && point.z>5.083 && (teaMove>.001 || teaCargo108.w==1. || teaCargo108.w==2.)){
                if(abs(uv0.x-61.2)<.014 && tap108){
                    // Park removable lid beside the dock while the kettle is
                    // lowered into the basin, not inside the faucet neck.
                    p+=vec3(.096,-.2285,-.106)*teaMove;
                }else if(abs(uv0.x-61.25)>.014){
                    p-=kettleOrigin;p.xy=kettleTilt*p.xy;p.xz=kettleYaw*p.xz;p+=kettleSite;
                    N.xy=kettleTilt*N.xy;N.xz=kettleYaw*N.xz;
                }
            }
            if(id==84 && abs(uv0.x-84.15)<.035 && (fill108 || teaPrep108.x==3.)){
                // Clay lid settles beside the mouth while adding leaves or
                // filling. Existing tea service puts it back on the vessel.
                p+=vec3(-.111,-.092,-.115);
            }
            // Only KitchenMeal: beverage tags 150-153 belong to a different
            // assembly. The four tiny carried meshes copy the original toppings.
            if(id>=150 && id<=153){
                bool inHand=contact.x==21. && abs(contact.z-float(id-140))<.01;
                bool inSupport=(freeContact.x==21. || freeContact.x==23.) && abs(freeContact.z-float(id-140))<.01;
                if(shadowPass!=0 || (!inHand && !inSupport)){
                    gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
                }
                mat4 grip=inSupport?support:hand;
                p=(grip*vec4(point+vec3(-.012,-.003,.079),1.)).xyz;
                N=mat3(grip)*N;
            }else if(id==85+(int(teaState.x)+1)%3 && heldPour120.z>.004){
                // At most one of the three authored tea streams is used
                // by the teapot; reuse a different one for the held mug.
                show=shadowPass==0;
                float u=clamp((point.y-.974)/.103,0.,1.);
                float blend=heldPour120.x>=4.?1.:0.;
                vec3 lip=mix(vec3(-3.449,1.061,4.94),vec3(-3.649,1.194,6.165),blend);
                vec3 nozzle=(heldSource120*vec4(lip,1.)).xyz;
                vec3 dest=(cup*vec4(0.,max(-.049,liquid.z),0.,1.)).xyz;
                vec2 rad=point.xz-vec2(-3.394,7.04);
                p=mix(dest,nozzle,u);
                p.xz+=rad*mix(.76,1.20,blend)*(.38+.62*heldPour120.z)*mix(.78,1.,u);
                p.y-=.034*u*(1.-u);
                uv.x=89.30+.01*heldPour120.x;
            }else if(id==84 || id>=85){
                float t=teaState.y;
                float lift=(1.-smoothstep(1.56,1.95,t))*smoothstep(0.,.35,t);
                float cup=mix(7.04,6.927,1.-smoothstep(.86,1.10,t));
                float a=.92*lift;
                mat2 turn=mat2(cos(a),sin(a),-sin(a),cos(a));
                vec3 pivot=vec3(-3.531,1.004,6.983);
                vec3 placed=mix(pivot,vec3(-3.394,1.165,cup-.108),lift);
                if(id==84){
                    p-=pivot;p.yz=turn*p.yz;N.yz=turn*N.yz;p+=placed;
                }else{
                    bool first=t>1.10 && t<1.55;
                    show=id==85+int(teaState.x) && (first || (t>.35 && t<.86));
                    float fill=first?1.-smoothstep(1.10,1.55,t):1.-smoothstep(.35,.86,t);
                    // Join the transformed spout opening and the same rising
                    // surface as the cup. Sink the tip a millimetre into each.
                    vec3 mouth=vec3(-3.531,1.053,7.097)-pivot;
                    mouth.yz=turn*mouth.yz;
                    vec3 nozzle=placed+mouth+vec3(0.,.001,0.);
                    float water=.984-(1.-fill)*.023;
                    float u=clamp((point.y-.974)/.103,0.,1.);
                    float taper=smoothstep(0.,.09,min(fill,1.-fill));
                    vec2 radius=(point.xz-vec2(-3.394,7.04))*mix(.78,1.,u)*mix(.24,1.,taper);
                    p=mix(vec3(-3.394,water-.001,cup),nozzle,u);
                    p.xz+=radius;
                    p.y-=.045*u*(1.-u);
                }
            }
            if(id>=72 && id<=83){
                int slot=(id-72)/4;
                int flags=int(slot==0?mixes.x:mixes.y);
                show=(flags & (1<<((id-72)%4)))!=0;
                if(slot==0){
                    show=show && fryState.x==1.;
                    p.xz=mix(vec2(-3.63,7.30),p.xz,mix(.6,1.,smoothstep(0.,3.,fryState.y)));
                    if(fryState.w>.5)p+=vec3(.17,-.021,-1.10);
                    if(fryState.w>.5 && carryingBreakfast){
                        show=show && shadowPass==0;
                        p=(kitchenTray*vec4(p,1.)).xyz; N=mat3(kitchenTray)*N;
                    }else if(mealLanding[2].w>.5)p+=mealLanding[2].xyz;
                    else if(baking.w==2.)p+=vec3(1.598,-.146,.20);
                }else if(slot==1){
                    show=show && (kitchenCook.w==2.||kitchenCook.w==3.);
                    float angle=.31*prepState.z*sin(prepState.y+float(id)*.77);
                    mat2 stir=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
                    vec2 pan=vec2(-3.63,7.665);
                    p.xz=pan+stir*(p.xz-pan);N.xz=stir*N.xz;
                    p.y+=.002*sin(roomTime*5.+point.x*65.)*kitchenCook.x;
                    tint*=mix(vec3(1.),vec3(.90,.79,.59),prepState.x*.55);
                }else{
                    show=show && served;
                    p.y-=prepState.w*.014;p.y+=dot(p.xz-vec2(-3.401,7.92),surfaceTilt.z>=2.?vec2(0.):surfaceTilt.xy);
                    if(microwaveHasDish>.5){seatMicrowaveBowl(p,N);}
                    else if(carryingSoup){
                        show=show && shadowPass==0;
                        p=(kitchenTray*vec4(p,1.)).xyz; N=mat3(kitchenTray)*N;
                    }else if(mealLanding[1].w>.5)p+=mealLanding[1].xyz;
                    else if(baking.w==1.)p+=vec3(1.539,-.147,-1.52);
                    else if(surfaceTilt.z<.5)p=(kitchenTray*vec4(p,1.)).xyz;
                }
            }
            if(id<=53){
                // Drawer stage stays tied to the active front; only the middle
                // nested rail uses half of its approved 385 mm stroke.
                bool midRail=uv0.y< -3.;
                p.x+=fronts[id-50]*(midRail?.1925:.385);
                if(midRail || uv0.y>3.)uv=vec2((uv0.x-float(id))*4.,abs(uv0.y)-4.);
            }
            if(id==54){
                float angle=-baking.x*1.39;
                mat2 r=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
                vec2 hinge=vec2(-3.27,.134);
                p.xy=hinge+r*(p.xy-hinge);N.xy=r*N.xy;
            }
            if(id>=56 && id<=60){
                bool tray=id==56 && kind==2 && point.y<.326;
                float rails=.164*smoothstep(.73,1.,baking.x);
                // Negative bake time exists only in a rendered manual-topping preview.
                bool prepPizza=baking.y<-.5 && baking.x>.94 && baking.w!=3.;
                show=prepPizza || baking.y>0. || baking.w==3. || tray && baking.x>.18;
                if(id>56)show=show && (int(baking.z)&(1<<(id-57)))!=0;
                if(tray && baking.w==3.){
                    show=baking.x>.18;
                    p.x+=rails;
                }else if(baking.w==3.)p=vec3(-1.862,.784,6.40)+(p-vec3(-3.5,.312,7.447))*.83;
                else {
                    p.x+=rails;
                    if(p.y>.325 && !tray)p.y-=.008*(1.-smoothstep(0.,10.,baking.y));
                    if(!tray){
                        float dry=smoothstep(7.,12.,baking.y)*step(1.5,cookFlow91.w);
                        tint*=mix(vec3(1.),vec3(.93,.82,.68),dry);
                    }
                }
            }
            if(id==63 || id==64){
                show=drinks.y>.5 && (id!=64 || drinks.z>.5 && drinks.y>3.);
                float fill=smoothstep(.5,4.85,drinks.y);
                if(heldPour120.x>0. && heldPour120.x<4.){
                    fill*=1.-heldPour120.y;
                    show=show&&fill>.004;
                }
                // Smooth fill; a continuous wall profile determines radial
                // surface limits even during a sip. Do not rake the foam
                // through the coffee at the point at which it first appears.
                float height=mix(.990,drinks.z>.5?1.054:1.023,fill)+(id==64?.002:0.);
                vec2 centre=vec2(-3.405,4.94);
                vec2 ray=(p.xz-centre)/.05;
                vec2 tilt=teaSip.w==6.?surfaceTilt.xy*smoothstep(.18,.75,fill):vec2(0.);
                // One impact ring around the coffee stream. Fade before the cup moves.
                float impact=smoothstep(.5,1.1,drinks.y)*(1.-smoothstep(4.3,5.,drinks.y));
                float ripple=.00036*sin(roomTime*5.+point.z*78.)+
                    .0016*impact*sin(length(ray)*7.-roomTime*17.);
                height+=ripple;
                float r=.039+.14*(height-.989);
                r=(r-.00026)/(1.-.14*dot(ray,tilt));
                p.xz=centre+ray*r;
                p.y=height+dot(ray*r,tilt);
                N=normalize(vec3(-tilt.x,1.,-tilt.y));
            }
            if(id==62 && point.y<.989){
                // Taper the foot without altering the interior wall or pour contact.
                p.xz=vec2(-3.405,4.94)+(p.xz-vec2(-3.405,4.94))*mix(.88,1.,smoothstep(.969,.988,point.y));
            }
            if(id==62 && teaCargo108.w==4.)p+=teaCargo108.xyz-vec3(-3.405,.969,4.94);
            if(id>=62 && id<=64 && heldPour120.x>0. && heldPour120.x<4.){
                p=(heldSource120*vec4(p,1.)).xyz;
                N=mat3(heldSource120)*N;
            }else if(id>=62 && id<=64 && teaSip.w==6.)p+=teaSip.xyz;
            if(id==65)show=drinks.y>.25 && drinks.y<4.84;
            if(id==66)show=drinks.w>0.;
            if(id>=67 && id<=70){
                int sinkBits=int(mixes.z+.5);
                int job=(sinkBits>>1)&3;
                int dry=sinkBits>>3;
                int stack=min(3,dry+int(pantry.y+.5));
                float t=clamp(1.-drinks.x/1.24,0.,1.);
                bool scrub=drinks.x<0.;
                float motionCode=max(0.,-drinks.x-1.);
                int motion=int(floor(motionCode+.00002));
                float scrubTravel=float(motion/4)/127.;
                float sideScrub=scrub ? 4.*fract(motionCode)-1. : 0.;
                bool tapScrub=scrub && (motion&2)!=0;
                bool plate=job==3 && (drinks.x>0. || scrub) && stack>0;
                float travel=scrub ? scrubTravel : smoothstep(0.,.30,t)*(1.-smoothstep(.70,1.,t));
                if(id==67){
                    bool pourTea=mod(teaPrep108.w,2.)>.5;
                    float yogurtFlow=smoothstep(.50,.59,foodUnpack.z)*(1.-smoothstep(.89,.98,foodUnpack.z));
                    bool yogurt=foodState.x==3. && yogurtFlow>.005;
                    show=(drinks.x>0. || tapScrub || (tap108 || fill108) && pourTea || yogurt) && shadowPass==0;
                    // Same tap nozzle and drain. Shorten the falling stream
                    // when a real plate/produce tray crosses its path.
                    float waterCatch=scrub?smoothstep(.46,.94,travel):plate?smoothstep(.82,.98,travel):job==2?smoothstep(.07,.19,t)*(1.-smoothstep(.82,.98,t)):0.;
                    float toe=mix(.7534,plate?1.015:.986,waterCatch);
                    float waterfall=clamp((p.y-.7534)/(1.088-.7534),0.,1.);
                    p.y=mix(toe,1.088,waterfall);
                    p.x+=.002*sin(roomTime*12.+p.y*69.);
                    if(yogurt){
                        vec2 radial=p.xz-vec2(-3.598,5.614);
                        vec3 lip=(foodTransform*vec4(foodLidPivot,1.)).xyz;
                        vec3 surface=vec3(-3.717,mix(1.057,1.113,1.-applianceState[1].w),6.470);
                        p=mix(surface,lip,waterfall);
                        p.xz+=radial*(.19+.57*yogurtFlow);
                        uv.x=67.115;
                    }else if((tap108 || fill108) && pourTea){
                        vec2 radial=p.xz-vec2(-3.598,5.614);
                        if(tap108){
                            p=vec3(-3.598,mix(1.009,1.088,waterfall),5.614);
                        }else{
                            vec3 lip=vec3(-3.370,1.148,5.186)-kettleOrigin;
                            lip.xy=kettleTilt*lip.xy;lip.xz=kettleYaw*lip.xz;
                            float level=mix(.994,1.033,clamp(teaPrep108.z,0.,1.));
                            p=mix(vec3(-3.531,level,6.983),kettleSite+lip,waterfall);
                        }
                        p.xz+=.62*radial;
                    }
                }else{
                    int j=id-68;
                    show=j<stack && shadowPass==0;
                    if(plate && j==stack-1){
                        float angle=scrub?0.:.25*travel*(.92+.08*sin(t*25.));
                        mat2 rock=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
                        vec3 base=vec3(-3.305,.933+.016*float(j),5.190);
                        vec3 site=mix(base,vec3(-3.598,1.006,5.614),travel);
                        site.y+=.012*sin(3.14159265*travel);site.z+=.035*sideScrub*travel;
                        p-=base;p.xy=rock*p.xy;N.xy=rock*N.xy;
                        p+=site;
                    }
                }
            }
            if(id==71)show=baking.w>0.;
            if(!show){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        }else if(uv0.x>=39.5){
            int tag=int(uv0.x+.5);
            bool plated=fryState.w>.5;
            bool show=tag==40 || (tag==41 && plated) ||
                ((tag==42 || tag==43) && fryState.x==1.) ||
                (tag>=44 && fryState.x==2. && (tag!=46 || fryState.y>2.) && (tag!=47 || plated));
            if(!show){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            bool liftBreakfast=carryingBreakfast && tag>=41 && plated;
            if(liftBreakfast && shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            if(tag>=41 && plated && !liftBreakfast){
                if(mealLanding[2].w>.5)p+=mealLanding[2].xyz;
                else if(baking.w==2.)p+=vec3(1.598,-.146,.20);
            }
            if(tag>=42){
                vec3 centre=vec3(-3.63,.972,7.30);
                p-=centre;
                if(tag==42 || tag==43)p.xz*=mix(.6,1.,smoothstep(0.,3.,fryState.y));
                if(tag>=44 && tag<=46 && fryState.z>.5){
                    float flip=fryState.z-1.;
                    // The pancake rests almost flush with the pan. The
                    // angled spatula raises the near edge around the far edge
                    // first; only then does the centre leave the pan.
                    float lead=smoothstep(.018,.095,flip)*(1.-smoothstep(.18,.36,flip));
                    float tip=.27*lead;
                    mat2 peel=mat2(cos(tip),sin(tip),-sin(tip),cos(tip));
                    vec2 farEdge=vec2(-.085,-.010);
                    p.xy=farEdge+peel*(p.xy-farEdge);N.xy=peel*N.xy;
                    float u=smoothstep(.16,1.,flip);
                    float a=3.14159265*u;
                    mat2 rot=mat2(cos(a),sin(a),-sin(a),cos(a));
                    p.xy=rot*p.xy; N.xy=rot*N.xy;
                    p.y+=.122*sin(a);
                }
                if(!plated){
                    float doneness=smoothstep(fryState.x<1.5?2.3:3.5,fryState.x<1.5?6.:8.,fryState.y);
                    tint*=mix(vec3(1.),fryState.x<1.5?vec3(.99,.91,.82):vec3(1.02,.81,.59),doneness);
                }
                if(plated)centre+=vec3(.17,-.021,-1.10);
                p+=centre;
            }
            if(liftBreakfast){p=(kitchenTray*vec4(p,1.)).xyz;N=mat3(kitchenTray)*N;}
        }else if(point.z>6.85 && point.z<7.13){
            int tag=int(uv0.x+.5);
            int cup=tag%2;
            if(tag>=32 && mod(teaPrep108.w,8.)>=2. && teaState.y<=0.){
                // During manual preparation, reuse one otherwise hidden cup
                // surface inside the teapot instead of spawning a new mesh.
                bool matching=cup==0 && int(teaPrep108.w/8.)==(tag-32)/2;
                bool steep=mod(teaPrep108.w,8.)>=4.;
                float fill=steep?1.:clamp(teaPrep108.z,0.,1.);
                if(!matching || fill<.003 || shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
                float brew=steep?clamp(teaPrep108.z,0.,1.):0.;
                vec2 radial=(p.xz-vec2(-3.394,6.927))/.039;
                p.xz=vec2(-3.531,6.983)+radial*mix(.016,.026,fill);
                p.y=mix(.994,1.033,fill)+.00045*sin(roomTime*14.+42.*p.x);
                tint=mix(vec3(.74,.68,.48),tint*.64,brew);
            }else if(tag>=32){
                tint=mix(tint*1.36+vec3(.09,.064,.011),tint*vec3(.65,.46,.4),prep101.x);
                float fill=teaState[2+cup];
                if(teaState.y>0.)fill=cup==1?1.-smoothstep(1.10,1.55,teaState.y):1.-smoothstep(.35,.86,teaState.y);
                if(fill<.001 || int(teaState.x)!=(tag-32)/2){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
                float height=.984-(1.-fill)*.023+.0008*sin(90.*p.x+roomTime*6.)*sin(72.*p.z+roomTime*4.);
                vec2 centre=vec2(-3.394,cup==0?6.927:7.04);
                vec2 radial=(p.xz-centre)/.039;
                float slope=int(teaSip.w)==cup+4?dot(radial,surfaceTilt.xy):0.;
                // Solve the tilted surface against the two sections of the
                // inner ceramic wall (.959/.022 -> .968/.032 -> .992/.040).
                float narrow=(.022+(height-.959)*(10./9.))/(1.-slope*(10./9.));
                float wide=(.032+(height-.968)/3.)/(1.-slope/3.);
                float radius=max(.001,min(narrow,wide)-.001);
                p.xz=centre+radial*radius;p.y=height+slope*radius;
            }
            if(int(teaSip.w)==cup+4)p+=teaSip.xyz;
        }else if(point.z>6.25 && point.z<6.85){
            bool knife=uv0.x>19.;
            if(!board && (!sliced || knife)){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
            if(knife){
                float angle=.18*prepState.z/.072;
                mat2 rock=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
                vec2 pivot=vec2(-3.550,.955);
                p.xy=pivot+rock*(p.xy-pivot);N.xy=rock*N.xy;
                p.z+=prepState.y;
                p.y+=prepState.z;
            }else{
                float item=floor((uv0.x-10.)/3.);
                float section=mod(uv0.x-10.,3.);
                float contact=board && prepState.w>0.?smoothstep(.92,1.,1.-prepState.w):0.;
                float cuts=clamp(prepState.x+contact-2.*item,0.,2.);
                if(section<.5)p.z+=.012*smoothstep(0.,1.,cuts);
                if(section>1.5)p.z-=.012*smoothstep(1.,2.,cuts);
                if(sliced){
                    p=vec3(-3.38,1.151,4.214+fridgeShiftZ)+(p-vec3(-3.49,.986,6.58))*.69;
                    p=(kitchenTray*vec4(p,1.)).xyz;N=mat3(kitchenTray)*N;
                }
            }
        }else{
        bool produce=point.z<5.;
        bool carrying=produce && abs(kitchenCook.w-1.)<.1;
        bool inPot=point.z>7.43 && point.z<7.75;
        bool visible=produce?((kitchenCook.w<1.5 || served) && (!sliced || uv0.x>8.5)):
            (inPot?kitchenCook.w>1.5 && kitchenCook.w<3.5:served);
        if(!visible || (carrying && shadowPass!=0)){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        if(produce)p.z+=fridgeShiftZ; // normalize before applying the relocated carry pivot
        if(carrying){p=(kitchenTray*vec4(p,1.)).xyz;N=mat3(kitchenTray)*N;}
        if(inPot && !produce){
            vec2 centre=vec2(-3.63,7.665);
            vec2 r=p.xz-centre;
            float j=prepState.z*.003*sin(prepState.y+29.*r.x+43.*r.y);
            p.y+=j*(1.-smoothstep(.045,.093,length(r)));
            tint*=mix(vec3(1.),vec3(.93,.83,.70),prepState.x*.67);
        }
        if(!produce && !inPot && served){
            if(point.y>.977 && point.y<.988 && distance(point.xz,vec2(-3.401,7.92))<.091){
                p.y-=prepState.w*.014;
                p.y+=dot(p.xz-vec2(-3.401,7.92),surfaceTilt.z>=2.?vec2(0.):surfaceTilt.xy);p.xz=mix(p.xz,vec2(-3.401,7.92),prepState.w*.14);
            }
            if(microwaveHasDish>.5){seatMicrowaveBowl(p,N);}
            else if(carryingSoup){
                if(shadowPass!=0){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
                p=(kitchenTray*vec4(p,1.)).xyz;N=mat3(kitchenTray)*N;
            }else if(mealLanding[1].w>.5)p+=mealLanding[1].xyz;
                    else if(baking.w==1.)p+=vec3(1.539,-.147,-1.52);
            else if(surfaceTilt.z<.5)p=(kitchenTray*vec4(p,1.)).xyz;
        }
        }
    }else if(part==6){
        p.z+=joints.z;
    }else if(part==94 && point.x>1.9){
        // Authored wardrobe vertices are in room space; the built-in phone shares this legacy part index but is modeled around its local zero.
        p.z-=wardrobeMotion.x;
    }else if(part==95){
        p.x-=.20*wardrobeMotion.y;
    }else if(part==7){
        if(contact.x==9.) p.y-=contact.z;
        if(freeContact.x==9.) p.y-=freeContact.z;
    }else if(part==83){
        if(contact.x!=83.){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        if(uv0.x>.5){
            vec3 scale=vec3(1.-contact.z,1.+.26*contact.z,1.+.26*contact.z);
            vec3 center=vec3(0.,.145,0.);
            p=center+scale*(p-center);
            N/=scale;
        }
        p=(support*vec4(p,1.)).xyz;
        N=mat3(support)*N;
    }else if(part==8 || part==9 || part==21 || part==22 || part==23 || part==46 || part==53 || part==54 || part==58 || part==59 || part==60){
        bool carrying=contact.x==23. && (part==21 || part==23);
        if(carrying && contact.w==0. && part==23) opacity=contact.z;
        bool reaching=freeContact.x==float(part);
        float gesture=reaching?freeContact.z:contact.z;
        if(gesture>=10. && gesture<14.) gesture=5.; // cooking ingredient grip
        if(reaching) opacity=freeContact.y;
        bool assisting=props.w>.002 && (part==46 || part==59) && contact.z==float(part);
        bool thumb=part==54 && contact.x==53.;
        if(assisting) opacity=props.w;
        bool toyGrip=part==8 && contact.x==83.;
        if(opacity<.002 || (!reaching && !assisting && !carrying && !thumb && !toyGrip && abs(float(part)-contact.x)>.1)){
            gl_Position=vec4(0.,0.,2.,1.);
            world=vec3(0.);
            return;
        }
        // Bend the distal fingers independently of the wrist as they meet
        // the surface. The two support palms keep their authored silhouette.
        if(part==60 || part==8){
            float palm=part==60?.064:.106;
            float fingertips=1.-smoothstep(palm-.052,palm,point.x);
            float open=(1.-smoothstep(.42,.99,opacity))*fingertips;
            p.x+=.028*open;
            p.z+=mix(-.042,.029,smoothstep(.011,.038,point.z))*open;
            p.y+=point.y*.23*open;
        }else if(part==22 && uv0.y>1.5 && (uv0.x==1. || uv0.x==5.)){
            // Opposing hinges keep the two pads together without stretching
            // the fingertips or driving the index knuckle backwards.
            bool indexFinger=uv0.x==1.;
            vec2 pivot=indexFinger?vec2(-.018,.093):vec2(-.034,.093);
            float spread=1.-smoothstep(.24,.96,opacity);
            // A rigid edge supplies its thickness in metres. Fabric can
            // compress between the two pads as tension increases.
            float opening=asin(clamp(-gesture/.176,0.,.44));
            float angle=(indexFinger?1.:-1.)*(opening+.152*spread-.018*max(gesture,0.));
            angle*=1.-smoothstep(pivot.y-.014,pivot.y+.008,point.z);
            if(indexFinger){
                float middle=smoothstep(.004,.036,point.z)*(1.-smoothstep(.036,.061,point.z));
                p.y-=.010*middle;
            }
            p.yz=pivot+bend(angle)*(p.yz-pivot);
            N.yz=bend(angle)*N.yz;
        }else if((part==21 || (part==23 && reaching)) && uv0.y>1.5 && !carrying){
            // The UV tag follows the whole digit, nail included. Rotate the
            // distal phalanx first, then carry it with the proximal hinge.
            float outer=(uv0.x-1.)/3.;
            float close=smoothstep(.43-.14*outer,1.-.08*outer,opacity);
            float curl=gesture==5.?1.:gesture==6.?.65:gesture==7.?1.18:
                       gesture==4.?.045:gesture==3.?.24:gesture==2.?.31:.14;
            if(uv0.x==5.){
                float angle=.49*close*curl*(1.-smoothstep(.062,.103,point.z));
                vec2 pivot=vec2(-.008,.096);
                p.xz=pivot+bend(angle)*(p.xz-pivot);
                N.xz=bend(angle)*N.xz;
                p.y-=.012*close*curl*(1.-smoothstep(.043,.092,point.z));
            }else{
                float joint=uv0.x==4.?.043:uv0.x==2.?.0335:.0365;
                vec2 hinge=vec2(.002,joint);
                vec2 pivot=vec2(0.,.065);
                float tip=-.78*curl*close*(1.-smoothstep(joint-.009,joint+.01,point.z));
                float angle=-curl*close*(.46+.16*outer)*(1.-smoothstep(.055,.073,point.z));
                p.yz=hinge+bend(tip)*(p.yz-hinge);
                p.yz=pivot+bend(angle)*(p.yz-pivot);
                N.yz=bend(angle+tip)*N.yz;
            }
        }
        if((part==53 || thumb) && contact.z<0.){
            // Same palm as the remote, wider and flatter around the phone.
            // In landscape, keep the curled fingertips off the glass.
            float closeup=clamp(-contact.z-1.,0.,1.);
            p.x*=1.22;
            p.y*=.71;
            p.z+=.017;
            if(thumb){
                float tuck=1.-smoothstep(.012,.051,point.z);
                p.x+=(.011+.021*closeup)*tuck;
                p.z+=.011*tuck;
            }else{
                p.x-=(.003+.012*closeup)*smoothstep(.010,.022,-point.x);
            }
            N=normalize(N/vec3(1.22,.71,1.));
        }else if(part==53 || thumb){
            // Pivot at the thumb base. Slide the whole grip along the remote
            // for the part of the button travel the thumb cannot reach.
            vec2 pivot=vec2(.042,.057);
            vec2 rest=vec2(.019,.008)-pivot;
            vec2 delta=vec2(buttons.x*contact.w,buttons.y)-pivot;
            float x=clamp(delta.x,-.047,-.021);
            vec2 aim=vec2(x,-sqrt(max(0.,dot(rest,rest)-x*x)));
            if(thumb){
                float angle=atan(rest.x*aim.y-rest.y*aim.x,dot(rest,aim));
                mat2 turn=bend(mix(.36*contact.z,angle,buttons.z));
                p.xz=pivot+turn*(p.xz-pivot);
                N.xz=turn*N.xz;
                p.y+=(1.-smoothstep(.012,.053,point.z))*mix(.005,-.002,buttons.z);
            }
            p.xz+=(delta-aim)*buttons.z;
        }
        mat4 grip=(part==23 || assisting || reaching)?support:hand;
        p=(grip*vec4(p,1.)).xyz;
        N=mat3(grip)*N;
    }else if(part==10){
        float along=mod(lights.z-6.+24.,24.);
        float arc=3.14159265*(along<13.?along/13.:(along-13.)/11.);
        p+=vec3(-20.,1.4+8.9*sin(arc),-1.6+10.5*cos(arc));
    }else if(part>=11 && part<=13){
        p.z+=drawers[part-11];
    }else if(part==17){
        float c=cos(overhead.y), s=sin(overhead.y);
        mat2 tilt=mat2(c,s,-s,c);
        vec2 pivot=vec2(1.175,2.904);
        p.yz=pivot+tilt*(p.yz-pivot);
        N.yz=tilt*N.yz;
        if(kind==9) kind=25;
    }else if(part==18){
        if(kind==0) kind=23;
        if(kind==3) kind=24;
    }else if(part==19 || part==56 || part==57){
        mat4 link=part==56?lampArm:deskLamp;
        p=(link*vec4(point,1.)).xyz;
        N=mat3(link)*normal;
        if(part==19) kind=26;
    }else if(part==24 || part==25){
        bool agent=opponent.w>0. && int(opponent.z)==part-24;
        float pressure=agent?opponent.w:(part==24?lounge.x:lounge.y);
        if(pressure>0.){
            vec2 origin=agent?opponent.xy:body[3].xz;
            vec2 back=agent?normalize(origin-vec2(2.225,-1.105)):body[2].xz;
            vec2 right=vec2(back.y,-back.x);
            vec2 offset=p.xz-origin;
            float x=dot(offset,right), z=dot(offset,back);
            float seat=1.-smoothstep(.16,.47,length(vec2(x,z*.84)));
            float front=(1.-smoothstep(.13,.33,abs(x)))*(1.-smoothstep(-.31,-.02,z));
            float d=pressure*smoothstep(.025,.31,p.y)*(1.-smoothstep(.48,.86,p.y));
            p.y-=d*(.102*seat+.052*front);
            p.xz+=right*x*d*.027;
            p.xz+=back*pressure*smoothstep(.41,1.12,p.y)*.048;
            N.xz-=pressure*.32*seat*offset;
        }
    }else if(part==26 || part==27 || part==28){
        float side=(part==26 || (part==28 && point.z < -1.6))?1.:-1.;
        if(part==28){
            vec2 pivot=vec2(1.55,-1.6-side*.818);
            mat2 turn=bend(side*max(0.,side*lounge.w)*1.5);
            p.yz=pivot+turn*(p.yz-pivot);
            N.yz=turn*N.yz;
        }
        p.z+=side*max(0.,side*roomSash);
    }else if(part==29){
        if(liquid.w==0.){ gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return; }
        // Keep the plane level in world space. Trim the dry side against
        // the ceramic base as the drinker rotates the rim to their mouth.
        float h=liquid.z+.049*dot(liquid.xy,p.xz);
        float r=.046+.0043*smoothstep(-.044,.05,h);
        r-=.008*(1.-smoothstep(-.052,-.033,h));
        p.xz*=r;
        p.y=liquid.z+dot(liquid.xy,p.xz)+.0012*smoothstep(.95,1.,uv.y);
        uv=p.xz;
        tint=liquid.w<1.5?vec3(.316,.129,.072):
            liquid.w<2.5?vec3(.764,.349,.091):
            liquid.w<3.5?vec3(.75,.49,.31):
            liquid.w<5.5?vec3(.79,.43,.50):
            liquid.w<6.5?vec3(.92,.80,.59):vec3(.96,.66,.30);
        N=mat3(cup)*normalize(vec3(-liquid.x,1.,-liquid.y));
        p=(cup*vec4(p,1.)).xyz;
    }else if(part==30 || part==31){
        if(serving.x<.002 || (part==31 && serving.y<.002)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        if(part==30){
            if(kind==50){
                // Intersect a world-horizontal surface with the glass bore.
                vec3 up=vec3(pot[0].y,pot[1].y,pot[2].y);
                if(point.y>.10){
                    float h=serving.w-dot(up.xz,point.xz)/max(.38,up.y);
                    p.y=clamp(h,.031,.173);
                    if(abs(normal.y)>.6) N=up;
                }
                tint=serving.z>1.5?vec3(.72,.82,.87):serving.z>.5?vec3(.86,.43,.115):vec3(.342,.13,.06);
            }
            p=(pot*vec4(p,1.)).xyz;
            N=mat3(pot)*N;
        }else{
            kind=36;
            float down=-point.y;
            vec3 tip=(pot*vec4(0.,.195,-.114,1.)).xyz;
            // Broth target matches kitchen::POT + vec3(.037,0.,0.) in drink.rs.
            // Regular drinks still follow the ordinary mug.
            vec3 target=serving.z>1.5?vec3(-3.593,1.10,7.591):cup[3].xyz+vec3(0.,max(-.049,liquid.z),0.);
            p=mix(tip,target,down);
            p.y+=.39*down*(1.-down)*(tip.y-target.y);
            p.xz+=point.xz*serving.y*(1.-.36*down);
            tint=serving.z>1.5?vec3(.80,.89,.93):serving.z>.5?vec3(.92,.47,.12):vec3(.411,.184,.076);
            uv=vec2(0.);
        }
    }else if(part==32 || part==47 || part==48 || (part>=33 && part<=35) || part==39){
        if((part==39 && smoking.w<.001) || (part==47 && props.y<uv0.x)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        if(part==48){
            vec2 pivot=vec2(.0176,-.012);
            p.yz=pivot+bend(-packFold)*(p.yz-pivot);
            N.yz=bend(-packFold)*N.yz;
        }
        if(part==34){
            vec2 pivot=vec2(-.019,.015);
            p.xy=pivot+bend(smoking.z)*(p.xy-pivot);
            N.xy=bend(smoking.z)*N.xy;
        }
        if(part==39){
            float h=p.y-.03;
            p.y=.03+h*smoking.w*(.95+.105*sin(roomTime*35.));
            p.x+=h*h*(5.*sin(roomTime*25.)+lounge.z*3.);
        }
        mat4 item=(part==32 || part==47)?ashtray:((part==35 || part==48)?packBox:lighter);
        p=(item*vec4(p,1.)).xyz;
        N=mat3(item)*N;
    }else if(part>=36 && part<=38){
        if(part!=38 && smoking.x<=0.){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        if(part==38){
            float row=clamp(uv.y,0.,1.)*12.;
            int i=min(int(row),11);
            vec4 centre=mix(smokeTrail[i],smokeTrail[i+1],row-float(i));
            vec3 tangent=smokeTrail[min(i+2,12)].xyz-smokeTrail[max(i-1,0)].xyz;
            vec3 across=cross(tangent,eye-centre.xyz);
            across=dot(across,across)>1e-9?normalize(across):vec3(1.,0.,0.);
            p=centre.xyz+across*(uv.x-.5)*(.009+.065*uv.y);
            visibility.x=centre.w;
        }else{
            if(part==36) p.z=-min(-p.z,.021)+min(0.,p.z+.021)*(smoking.x-.021)/.065;
            else p.z+=.086-smoking.x;
            p=(cigarette*vec4(p,1.)).xyz;
            N=mat3(cigarette)*N;
        }
    }else if(part==40){
        kind=35;
    }else if(part==49 || part==50){
        if(part==50) p.z-=computer.y;
        if(kind==9) kind=37;
    }else if(part==51){
        vec2 hub=vec2(-.503,p.y<.264?.168:.359);
        mat2 spin=bend(computer.z);
        p.xy=hub+spin*(p.xy-hub);
        N.xy=spin*N.xy;
    }else if(part==94){
        if(phoneState.x<0.){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
        p=(phoneModel*vec4(p,1.)).xyz;
        N=mat3(phoneModel)*N;
    }else if(part==52){
        if(kind==9) kind=39;
        // Keep the coloured caps and printed symbols legible in a dark room.
        if(kind==0 && ((point.z<-.018 && point.z>-.049 && point.y>.0118) || point.y>.0146)) kind=41;
        if(point.y>.011 && buttons.z>0.){
            vec2 d=abs(point.xz-buttons.xy);
            bool pressed=buttons.y<-.018 ? length(d)<.0063 :
                (buttons.y>.022 ? (d.x<.012 && d.y<.008) : length(d)<.0158);
            if(pressed) p.y-=buttons.z*.0012;
        }
        if(point.z>.049 && point.z<.061 && point.y>.0118 && kind==2 &&
            floor(point.x/.008+2.5)<buttons.w) kind=40;
        p=(remoteModel*vec4(p,1.)).xyz;
        N=mat3(remoteModel)*N;
    }else if(part==55){
        kind=38;
    }else if(part==68){
        p.x-=home.x*.98;
    }else if(part==157){
        if(bathBridge203<.5){gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;}
    }else if(part==69){
        if(abs(uv0.x+204.)<.01){
            float th=1.5707963*bathPrivacy203;
            mat2 spin=mat2(cos(th),sin(th),-sin(th),cos(th));
            p.yz=vec2(.886,5.002)+spin*(p.yz-vec2(.886,5.002));
            N.yz=spin*N.yz;
        }else if(abs(uv0.x+205.)<.01){
            tint=mix(vec3(.17,.36,.30),vec3(.62,.16,.095),bathPrivacy203);
        }
        p.z+=home.y*.98;
    }else if(pull>0.){
        bool fold=kind==61;
        vec3 draped=drapedPoint(uv,guest,fold);
        vec2 stepUV=vec2(uv.x>.999?-.001:.001,uv.y>.999?-.001:.001);
        vec3 du=(drapedPoint(uv+vec2(stepUV.x,0.),guest,fold)-draped)*sign(stepUV.x);
        vec3 dv=(drapedPoint(uv+vec2(0.,stepUV.y),guest,fold)-draped)*sign(stepUV.y);
        vec3 cloth=cross(dv,du);
        cloth*=inversesqrt(max(dot(cloth,cloth),1.e-18));
        vec3 outward=part==70?cloth:-cloth;
        vec3 clothNormal=outward;
        if(fabricLayer>0){
            // The original winding depends on which arm the throw rests
            // on; both covers use the same physical outward side in wear.
            outward=cloth;
            if(guest){
                float t=uv.y;
                if(fold){
                    float u=2.*uv.x-1.;
                    t=.792+.202*t-.035*cos(3.5*u+.6)*(1.-t);
                }
                int row=int(clamp(floor(t*6.+.5),0.,6.));
                vec3 arch=guestRows[3*row+2].xyz;
                if(dot(outward,arch)<0.) outward=-outward;
            }
            bool outer=mod(float(fabricLayer),2.)>.5;
            float boundary=min(min(uv.x,1.-uv.x),min(uv.y,1.-uv.y));
            float binding=1.-smoothstep(0.,1.,27.*boundary);
            float depth=fold?(.0030+.0024*binding):(.0042+.0038*binding);
            if(outer) draped+=outward*depth;
            if(fold) draped+=outward*.0032;
            clothNormal=outer?outward:-outward;
            if(fabricLayer>=3){
                int edge=(fabricLayer-3)/2;
                vec3 tang=(edge==0 || edge==2)?du:dv;
                vec3 trim=(edge==0 || edge==2)?dv:du;
                trim-=tang*dot(trim,tang)/max(dot(tang,tang),1.e-18);
                float side=(edge==0 || edge==3)?-1.:1.;
                vec3 trimNormal=side*trim*inversesqrt(max(dot(trim,trim),1.e-18));
                clothNormal=normalize(trimNormal+.38*clothNormal);
            }
        }
        p=mix(p,draped,pull);
        float lift=sin(3.141593*pull);
        p.y+=lift*(.24+.164*uv.y);
        if(guest) p.x+=.39*lift;
        N=mix(N,clothNormal,pull);
        float gathering=.5+.5*cos(31.41593*uv.x+uv.y*4.);
        visibility=mix(visibility,vec2(.962-.091*gathering,.93),pull);
    }else if(part==74 && southStage){
        // This tagged sky cap belongs to the bedroom window, not the
        // rotated exterior copy shown through the living-room window.
        if(uv0.x>1023.5){
            gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
        }
        p=vec3(point.z+2.7,point.y,6.8-point.x);
        N=vec3(normal.z,normal.y,-normal.x);
    }else if(part==76){
        bool bath=p.z>4.;
        float activeZone=bath?zones.w:(p.x>4.?zones.z:(p.x>0.?zones.x:zones.y));
        mat2 angle=bend(activeZone>.001?-.154:.154);
        if(bath){
            p.xy=vec2(3.912,1.14)+angle*(p.xy-vec2(3.912,1.14));
            N.xy=angle*N.xy;
        }else{
            vec2 hinge=vec2(1.14,p.x>4.?3.208:3.088);
            p.yz=hinge+angle*(p.yz-hinge);
            N.yz=angle*N.yz;
        }
    }else if(part>=77 && part<=81){
        float level=water.x;
        bool pouring=(tubFilling && level<.999) || (bathWater49.x>1.5 && bathWater49.z>.001);
        if(((part==77 || part==79) && level<.001) || (part==78 && !pouring) ||
           (part>=80 && water.y<.001)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        float h=mix(.12,.43,level);
        float t=roomTime;
        vec2 centre=vec2(6.052,5.808);
        vec2 width=bathFixture192Widths(h)-vec2(.0025);
        if(part==78){
            float a=clamp((.748-p.y)/.318,0.,1.);
            const vec2 outlet=vec2(6.221,5.22);
            vec2 target=bathSpoutSpot258();
            vec2 footprint=mix(outlet,target,a*a);
            // Gravity accelerates the continuous core, reducing its section.
            float impact=bathShower202Landing(target);
            p.y=mix(.7444,impact-.001,a);
            float feed=tubFilling?1.:mix(.47,1.12,bathPressure258())*mix(.24,1.,bathWater49.z);
            float neck=mix(1.,.58,smoothstep(.04,.95,a));
            p.xz=footprint+(p.xz-outlet)*neck*feed;
            p.x+=.00052*sin(23.*t-10.*a)*a;
        }else if(part<=79){
            vec2 d=(p.xz-centre)*width/vec2(.340,.854);
            if(part==79){
                d+=.007*level*vec2(sin(t*.69+13.*d.y),cos(t*.81-11.*d.x));
            }
            p.xz=centre+d;
            vec3 wave=tubWave(p.xz,pouring);
            float edge=length(pow(abs(d/width),vec2(1.5625)));
            float waveFade=1.-smoothstep(.81,.98,edge);
            p.y=max(.119,h+wave.x*waveFade);
            if(part==79){
                float foamEdge=pow(dot(pow(abs(d/width),vec2(3.125)),vec2(1.)),.32);
                p.xz=centre+d/max(1.,foamEdge/.978);
                float loft=smoothstep(.04,.47,level);
                float agitation=max(bathWater49.z*float(bathWater49.x<1.5),bathMixer203.w)*bathWater49.y;
                float localRipple=(1.-smoothstep(.045,.19,length(p.xz-mix(vec2(6.117,5.22),bathHandSpot49(),step(.5,bathWater49.x)))));
                p.y+=mix(-.009,point.y-.43,loft)+.0022*agitation*localRipple*sin(roomTime*7.+8.*d.y);
                if(bathAdditive258.w>1.5){
                    float age=bathAdditive258.z;
                    vec2 dose=p.xz-bathAdditive258.xy;
                    float radius=length(dose/vec2(.83,1.35));
                    float m=smoothstep(.0,.65,age)*(1.-smoothstep(6.,10.,age))
                        *(1.-smoothstep(.038+.010*age,.151+.019*age,radius));
                    p.y+=.033*m;
                }
                if(bathFoamHand258.w>.5){
                    vec2 stroke=p.xz-bathFoamHand258.xy;
                    vec2 tip=vec2(.087,.018)*smoothstep(0.,.23,bathFoamHand258.z);
                    float at=clamp(dot(stroke,tip)/max(dot(tip,tip),.00001),0.,1.);
                    float d=length(stroke-tip*at);
                    float fresh=1.-smoothstep(.18,.94,bathFoamHand258.z);
                    p.y-=.037*fresh*(1.-smoothstep(.023,.061,d));
                }
                N=normalize(N-vec3(wave.y,0.,wave.z)*N.y);
            }else{
                N=normalize(vec3(-wave.y,1.,-wave.z));
            }
        }else{
            mat4 toy=bathToys[part-80];
            p=(toy*vec4(p,1.)).xyz;
            N=mat3(toy)*(N/max(vec3(.001),vec3(dot(toy[0].xyz,toy[0].xyz),
                dot(toy[1].xyz,toy[1].xyz),dot(toy[2].xyz,toy[2].xyz))));
        }
    }else if(part==75 && seated.x>0. && body[3].z>5. && body[3].x<2.){
        vec3 off=p-body[3].xyz;
        float weight=seated.x*(1.-smoothstep(.17,.448,abs(off.z)));
        float seat=smoothstep(.32,.51,p.y)*(1.-smoothstep(.55,.65,p.y));
        p.y-=.034*weight*seat*(1.-smoothstep(.16,.42,abs(off.x)));
        p.x-=.024*weight*smoothstep(.49,.69,p.x)*(1.-smoothstep(.22,.41,abs(p.y-.887)));
    }else if(part==43 || part==61){
        mat4 halfBoard=part==43?chessBoard:chessLid;
        p=(halfBoard*vec4(p,1.)).xyz;
        N=mat3(halfBoard)*N;
    }else if(part>=62 && part<=67){
        vec4 piece=men[pieceBase+gl_InstanceID];
        if(piece.w<0.){
            p.xz=-p.xz;
            N.xz=-N.xz;
            if(kind==49) tint=vec3(.113,.145,.218);
        }
        p=(chessBoard*vec4(piece.xyz+p*abs(piece.w),1.)).xyz;
        N=mat3(chessBoard)*N;
    }else if(part>=41 && part<=45){
        mat4 item;
        if(part<=43) item=games[part-41];
        else item=books[part-44];
        p=(item*vec4(p,1.)).xyz;
        N=mat3(item)*N;
    }else if((part>=14 && part<=16) || part==20){
        float occupied=((part==15)==(contact.w<0.))?contact.y:max(props.w,freeContact.y);
        if(contact.x==23. && contact.w==0.) occupied=part==15?contact.z:contact.y;
        opacity=seated.x*((part==15 || part==16)?1.-occupied:1.);
        // The quilt is the visible surface over the resting avatar.
        // Hide only the covered idle limbs, not contact/grip hands (separate parts).
        opacity*=1.-smoothstep(.38,.98,bedMotion.y);
        if(opacity<.002){
            gl_Position=vec4(0.,0.,2.,1.);
            world=vec3(0.);
            return;
        }
        // Keep the same limbs throughout the swing onto the bed. The shin
        // rotates about the moving knee and the upper body about the pelvis.
        bool soaking=water.z>.0;
        float rest=soaking?water.z:seated.z;
        float effort=abs(seated.w);
        const vec2 hip=vec2(.72,0.);
        if(part==14){
            const vec2 knee=vec2(.558,-.406);
            bool trailing=point.x<0.;
            float delay=trailing?(soaking?.225:.093):0.;
            float lift=smoothstep(.015+delay,.27+delay,rest);
            float settle=soaking?(trailing?smoothstep(.70,.96,rest):smoothstep(.55,.83,rest)):
                                   smoothstep(.47+delay,.88+delay,rest);
            float thigh=soaking ? 1.17*lift-.39*settle : .918*lift-.479*settle;
            float shin=soaking ? 1.06*lift+.098*settle : 1.468*lift+.025*settle;
            // In a shared bath the player's shins flank the inside pair.
            float pair=soaking?smoothstep(.22,.62,water.w):0.;
            thigh+=.264*pair*settle;
            shin-=.267*pair*settle;
            p.x+=sign(point.x)*pair*lift*.097*(1.-smoothstep(-.367,-.054,point.z));
            float lower=1.-smoothstep(.491,.63,p.y);
            vec2 high=hip+bend(thigh)*(p.yz-hip);
            vec2 low=hip+bend(thigh)*(knee-hip)+bend(shin)*(p.yz-knee);
            p.yz=mix(high,low,lower);
            N.yz=bend(mix(thigh,shin,lower))*N.yz;
            if(soaking && trailing){
                float plant=(1.-lift)*(1.-smoothstep(-.36,-.04,point.z));
                mat2 turn=bend(-1.570796*smoothstep(.15,.67,rest)*plant);
                p.xz=turn*p.xz;
                N.xz=turn*N.xz;
            }
            p.z+=lower*seated.w*(p.x>0.?.095:-.087);
            p.y+=lower*effort*(p.x>0.?.023:.007);
        }else{
            float tilt=soaking?seated.z:
                1.48*smoothstep(.44,1.,rest)-.115*sin(3.141593*smoothstep(0.,.58,rest))-.104*effort;
            p.yz=hip+bend(tilt)*(p.yz-hip);
            N.yz=bend(tilt)*N.yz;
            if(part!=20){
                float wrist=1.-smoothstep(.795,1.08,point.y);
                p.z-=wrist*.104*effort;
                p.y-=wrist*(.07*effort+.117*rest);
            }
        }
        p.y+=seated.y*smoothstep(.15,.71,p.y);
        if(soaking && (part==15 || part==16)){
            float side=part==15?-1.:1.;
            float release=part==15?smoothstep(.72,.97,rest):smoothstep(.27,.59,rest);
            p+=vec3(.076*side,.143,-.064)*release;
            float brace=smoothstep(.0,.17,rest)*(1.-release);
            if(brace>0.){
                vec3 palm=vec3(.138*side,.772,-.248);
                vec3 flatHand=point-palm;
                flatHand.yz=bend(.48)*flatHand.yz;
                vec3 held=(support*vec4(flatHand+vec3(side*.228,0.,0.),1.)).xyz;
                p=mix(p,held,brace);
                p.y+=.084*sin(3.141593*brace);
                vec3 n=normal;
                n.yz=bend(.48)*n.yz;
                N=normalize(mix(N,mat3(support)*n,brace));
            }
        }
        if((part==15 || part==16) && home.z>0.){
            float side=part==15?-1.:1.;
            float up=smoothstep(0.,1.,home.z);
            // Slide over the collar before lowering the hands inside it.
            float slip=smoothstep(2.,2.46,home.z);
            float hold=smoothstep(1.13,1.96,home.z)*(1.-smoothstep(2.39,2.95,home.z));
            float row=mix(.426,min(.686,throwSpan()-.071),hold);
            float across=mix(.151,.097,hold);
            vec3 grip=wrapThrow(vec2(.5+side*across,row/throwSpan()));
            vec3 palm=vec3(side*.138,.772+seated.y,-.248);
            mat2 curl=bend(2.13*hold);
            mat2 turn=bend(-side*2.71*hold);
            p-=palm;
            p.yz=curl*p.yz;
            p.xz=turn*p.xz;
            N.yz=curl*N.yz;
            N.xz=turn*N.xz;
            grip+=vec3(.018*side*hold,.032*(1.-hold),-.045*hold);
            grip+=vec3(.041*side,.052,-.103)*sin(3.141593*hold)*(1.-slip);
            grip+=vec3(-.024*side*slip,.135*sin(3.141593*slip),.080*slip);
            grip=mix(grip,palm,slip*(1.-hold));
            p+=mix(palm,grip,up);
            p+=vec3((home.w-.5)*.30,.139,.032)*sin(3.141593*up);
        }
        float bag=max(lounge.x,lounge.y);
        if(part==14){
            float knee=1.-smoothstep(.015,.26,abs(point.y-.555));
            p.y+=.151*bag*knee;
            p.x+=bag*sign(point.x)*.063*(1.-smoothstep(-.4,-.08,point.z));
            p.z+=bag*(.044*(1.-smoothstep(.19,.58,point.y))+.007*knee);
        }else{
            p.z+=bag*.139*smoothstep(.709,1.26,point.y);
            if(part!=20) p.y+=bag*.112*(1.-smoothstep(.79,1.07,point.y));
        }
        if(abs(bedMotion.x)>.0001 && rest>.0 && !soaking){
            float r=bedMotion.x*smoothstep(.35,.95,rest);
            mat2 spin=mat2(cos(r),sin(r),-sin(r),cos(r));
            p.xy=vec2(.064*sin(r),.72)+spin*(p.xy-vec2(0.,.72));
            p.y=max(.545,p.y);
            N.xy=spin*N.xy;
        }
        if((part==15 || part==16) && bedMotion.y>0. && bedMotion.y<1. && (part==15?-1.:1.)!=bedMotion.w){
            float bendArm=sin(3.14159*bedMotion.y)*(1.-smoothstep(.77,1.11,point.y));
            p.y+=.15*bendArm;
            p.z+=.135*bendArm;
            p.x*=1.-.33*bendArm;
        }
        p=(body*vec4(p,1.)).xyz;
        N=mat3(body)*N;
    }
    if(part>=240 && part<=243){
        bool right=(part&1)!=0;
        vec2 rig=right?deskRig141.zw:deskRig141.xy;
        if(rig.x!=0. || rig.y!=0.){
            if(part>=242){
                p.y+=rig.x*smoothstep(.817,1.15,point.y);
            }else{
                vec2 q=p.yz-vec2(1.22,-2.68);
                float c=cos(rig.y),s=sin(rig.y);
                mat2 rot=mat2(c,s,-s,c);
                p.yz=vec2(1.22+rig.x,-2.68)+rot*q;
                N.yz=rot*N.yz;
            }
        }
    }
    world=p;
    gl_Position=vp*vec4(p,1.);
}
