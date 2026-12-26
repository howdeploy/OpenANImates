// Shared by the room surfaces and the character's toon lighting.
uniform vec4 zones; // living area, kitchen, entry, bathroom
uniform float hallCurtain;

float circuit(vec3 p){
    if(p.x>4.) return p.z>4.59?zones.w:zones.z;
    return p.x<-.45?zones.y:zones.x;
}

const vec3 loungeKey=vec3(1.81,2.44,7.44), loungeDoor=vec3(.09,2.68,4.423);
const vec3 kitchenTable=vec3(-1.568,2.23,6.252), kitchenEnd=vec3(-2.51,2.52,9.06);

float roomPower(vec3 p){
    return p.x>4.?circuit(p):mix(zones.y,zones.x,smoothstep(-2.,.87,p.x));
}

vec3 sunward(vec2 slope){
    return vec3(.26-slope.y,slope.x,1.);
}

float panorama(vec3 p,vec3 ray){
    if(hallCurtain>=.992) return 0.;
    float reach=9.74-p.z;
    vec2 hit=abs(p.xy+ray.xy*reach-vec2(1.23,1.44));
    float edge=max(hit.x-2.18,hit.y-1.19);
    float penumbra=.024+.016*max(reach,0.);
    vec2 cloth=p.xy+ray.xy*(9.54-p.z);
    float v=clamp((2.731-cloth.y)/2.673,0.,1.);
    float gap=2.49-mix(.422+.213*v+.064*sin(v*6.2831853),2.508,hallCurtain);
    float cover=smoothstep(-penumbra,penumbra,abs(cloth.x-1.23)-gap);
    return (1.-cover)*(1.-smoothstep(-penumbra,penumbra,edge))
        *smoothstep(.012,.049+penumbra,abs(hit.x-.75))*smoothstep(.0,.13,reach);
}

float pendant(vec3 d,vec3 n){
    float r2=dot(d,d);
    float nd=dot(n,d)*inversesqrt(max(r2,.0001));
    float band=.16+.62*max(nd,0.)+.22*smoothstep(.15,.43,nd);
    return band*smoothstep(-.36,.32,d.y)/(1.46+.47*r2);
}

// Apparent length of the diffuser under the shelf, including both ends.
float counterLight(vec3 p,vec3 n){
    vec3 d=vec3(-3.563,1.562,clamp(p.z,4.686,8.362))-p;
    float r2=dot(d.xy,d.xy)+.045;
    vec2 ends=vec2(4.686,8.362)-p.z;
    vec2 arc=ends*inversesqrt(r2+ends*ends);
    float edge=smoothstep(4.61-.43*max(p.x+3.02,0.),4.88,p.z);
    float spill=mix(.16,1.,smoothstep(.72,.96,p.y));
    return pendant(d,n)*(.5*(arc.y-arc.x))*edge*spill/(1.+1.35*d.x*d.x);
}

vec3 livingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){
    float opening=1.-hallCurtain;
    bool bath=p.x>4. && p.z>4.59;
    vec3 warm=bath?vec3(.916,.975,1.):vec3(1.,.892,.743);
    float power=roomPower(p);
    float pool=0.;
    vec3 ambient=vec3(.184,.212,.295)*(.94+.092*n.y);
    if(p.x>4.){
        vec3 key=bath?vec3(5.218,2.69,5.84):vec3(4.468,2.78,3.83);
        pool=power*1.28*pendant(key-p,n);
        if(bath) pool+=zones.w*.41*pendant(vec3(4.881,2.07,6.76)-p,n);
        else ambient+=opening*day*vec3(.092,.096,.11);
    }else{
        pool=zones.x*(1.34*pendant(loungeKey-p,n)+.81*pendant(loungeDoor-p,n))
            +zones.y*(1.08*pendant(kitchenTable-p,n)+.76*pendant(kitchenEnd-p,n));
        if(zones.y>0.) pool+=zones.y*.53*counterLight(p,n);
        float nearPane=1.-smoothstep(.1,7.9,length(vec2(p.z-9.74,.65*(p.x-1.23))));
        float nd=dot(n,normalize(ray));
        float dusk=1.-abs(2.*day-1.);
        vec3 sky=mix(vec3(.056,.078,.152),vec3(.548,.592,.652),day);
        sky+=vec3(.135,.037,-.051)*dusk;
        ambient+=sky*opening*(.67+.40*nearPane)*(.89+.17*nd+.08*n.y);
        vec3 directSun=mix(vec3(.62,.535,.373),vec3(.887,.398,.162),dusk);
        ambient+=directSun*day*beam*smoothstep(.02,.58,nd);
    }
    float adapt=p.x>4.?1.:1.-.33*day*opening;
    return ambient+warm*(.184*power+pool*(.53+.47*ao))*adapt;
}
