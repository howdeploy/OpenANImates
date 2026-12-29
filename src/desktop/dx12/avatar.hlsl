cbuffer Scene:register(b0){float4 C[48];}
cbuffer Material:register(b1){float4 param,stepUV,unused;uint passIndex;}
StructuredBuffer<float> vertices:register(t0);
StructuredBuffer<float4> rig:register(t1);
StructuredBuffer<float4> pose:register(t2);
RWStructuredBuffer<float4> result:register(u0);
StructuredBuffer<float4> skin:register(t3);

cbuffer Style:register(b2){float4 M[32];}
Texture2D baseMap:register(t4);SamplerState baseMapFilter:register(s0);
Texture2D addMap:register(t5);SamplerState addMapFilter:register(s1);
Texture2D addMask:register(t6);SamplerState addMaskFilter:register(s2);
Texture2D shadowMap:register(t7);SamplerState shadowMapFilter:register(s3);
Texture2D shadowMask:register(t8);SamplerState shadowMaskFilter:register(s4);
Texture2D alphaMap:register(t9);SamplerState alphaMapFilter:register(s5);
Texture2D alphaMask:register(t10);SamplerState alphaMaskFilter:register(s6);
Texture2D aoMap:register(t11);SamplerState aoMapFilter:register(s7);
Texture2D specMap:register(t12);SamplerState specMapFilter:register(s8);
Texture2D specColorMap:register(t13);SamplerState specColorMapFilter:register(s9);
Texture2D normalMap:register(t14);SamplerState normalMapFilter:register(s10);
Texture2D faceMap:register(t15);SamplerState faceMapFilter:register(s11);
Texture2D faceMask:register(t16);SamplerState faceMaskFilter:register(s12);
Texture2D detailMap:register(t17);SamplerState detailMapFilter:register(s13);
Texture2D<float> casterDepth:register(t18);
Texture2D<float> cameraDepth:register(t19);
Texture2D sceneTex:register(t20);
Texture2D bright:register(t21);
SamplerState nearestClamp:register(s14);
SamplerState linearClamp:register(s15);
float3 toLightClip(float3 p){return C[28].xyz*p.x+C[29].xyz*p.y+C[30].xyz*p.z+C[31].xyz;}
float2 flipDepth(float2 p){return float2(p.x,1-p.y);}
float3 V(uint i){return float3(vertices[i],vertices[i+1],vertices[i+2]);}
float4 bone(uint i,float3 p,float w){return pose[i]*p.x+pose[i+1]*p.y+pose[i+2]*p.z+pose[i+3]*w;}
float3 rotate3(float3 p){return C[1].xyz*p.x+C[2].xyz*p.y+C[3].xyz*p.z;}
[numthreads(64,1,1)]
void deform(uint id:SV_DispatchThreadID){
 if(id>=(uint)C[7].w)return;
 uint k=id*30;
 float3 p=V(k)*C[4].xyz+C[5].xyz,n=V(k+3);
 float key=vertices[k+22];
 if(C[27].x>0 && key>=0){
    uint i=(uint)key;
    p=rig[i].xyz;n=rig[i+1].xyz;
    uint start=(uint)rig[i].w,count=(uint)rig[i+1].w,weights=(uint)rig[i+6].x;
    [loop]for(uint m=0;m<count;m++){
        float w=pose[weights+m].x;
        if(abs(w)>.0001){p+=rig[start+2*m].xyz*w;n+=rig[start+2*m+1].xyz*w;}
    }
    float3 sp=0,sn=0;
    [unroll]for(uint group=0;group<2;group++){
        uint4 js=(uint4)rig[i+2+group*2];float4 ws=rig[i+3+group*2];
        [unroll]for(uint j=0;j<4;j++) if(ws[j]>0){
            sp+=bone(js[j],p,1).xyz*ws[j];sn+=bone(js[j]+4,n,0).xyz*ws[j];
        }
    }
    float3 delta=0;
    sn=dot(sn,sn)>0?normalize(sn):0;
    if(C[45].y>0){
        float4 info=pose[(uint)C[45].x+(uint)vertices[k+24]];
        uint base=(uint)info.x;
        if(base){
            float4 correction=pose[base+(uint)info.y*(uint)vertices[k+25]];
            delta=correction.xyz;
            // CPU marks every vertex incident to a changed triangle.
            [branch] if(info.y>1 && correction.w>0){
                float2 ring=rig[(uint)vertices[k+26]].xy;
                float3 before=0,after=0;
                float shift=0;
                [loop]for(uint f=0;f<(uint)ring.y;f++){
                    uint3 v=base+1+3*(uint3)rig[(uint)ring.x+f].xyz;
                    float3 a=pose[v.x].xyz,b=pose[v.y].xyz,c=pose[v.z].xyz;
                    float3 d=pose[v.x+1].xyz,e=pose[v.y+1].xyz,h=pose[v.z+1].xyz;
                    before+=cross(b-a,c-a);after+=cross(e-d,h-d);
                    shift=max(shift,max(dot(a-d,a-d),max(dot(b-e,b-e),dot(c-h,c-h))));
                }
                if(shift>info.z && dot(before,before)>0 && dot(after,after)>0){
                    float3 a=normalize(before),b=normalize(after);
                    float cosine=dot(a,b);
                    if(cosine<0.999999046){
                        float4 rot=normalize(float4(cross(a,b),1+cosine));
                        if(cosine< -0.999999046){
                            float signZ=a.z>=0?1:-1;
                            rot=float4(1-a.x*a.x/(1+abs(a.z)),-a.x*a.y/(1+abs(a.z)),-signZ*a.x,0);
                        }
                        sn+=2*cross(rot.xyz,cross(rot.xyz,sn)+rot.w*sn);
                    }
                }
            }
        }
    }else{delta=V(k+24);sn+=V(k+27);}
    p=rotate3((sp-C[0].xyz)*C[0].w+delta);p.z-=vertices[k+23];
    n=rotate3(sn);
 }
 result[2*id]=float4(p,1);result[2*id+1]=float4(n,0);
}
struct Out {float4 p:SV_Position;float3 n:NORMAL;float4 c:COLOR;float2 uv:TEXCOORD0;float3 camera:TEXCOORD1;float4 masks:TEXCOORD2;float4 specular:TEXCOORD3;float2 normalUV:TEXCOORD4;float2 damageUV:TEXCOORD5;};
Out vs(uint id:SV_VertexID){
 uint k=id*30;
 Out o;o.camera=skin[id*2].xyz;o.n=skin[id*2+1].xyz;
 float3 clipPos=(o.camera-C[5].xyz)/C[4].xyz;
 if(passIndex==2){clipPos=toLightClip(o.camera);clipPos.z+=2.6*2*length(float3(C[28].z,C[29].z,C[30].z))/(1024*max(.000001,length(float3(C[28].x,C[29].x,C[30].x))));}
 if(passIndex==1)clipPos.xy+=o.n.xy*param.w*2/C[7].xy;
 o.p=float4(clipPos.xy,clipPos.z*.5+.5,1);
 o.masks=float4(V(k+12),vertices[k+15]);o.specular=float4(V(k+16),vertices[k+19]);o.normalUV=float2(vertices[k+20],vertices[k+21]);o.damageUV=float2(vertices[k+27],vertices[k+28]);
 o.uv=float2(vertices[k+10],vertices[k+11]);o.c=float4(V(k+6),vertices[k+9]);return o;
}
#define alphaMode float4(M[0].xy,param.x,M[0].w)
#define lighting M[1]
#define surface float4(M[2].xyz,(passIndex==1?1.:0.))
#define emissive M[3]
#define outlineMix M[4].x
#define normalInfo M[4].yz
#define hairDye float4(M[5].xyz,M[4].w)
#define shadowColor M[6].xyz
#define specColor M[7].xyz
#define outlineColor M[8].xyz
#define shadowTuning M[9].xyz
#define specBaseMix M[9].w
#define scatterColor M[10].xyz
#define rimColor M[11].xyz
#define skinShape M[12]
#define rimBaseMix M[13].x
#define rimMasked M[13].y
#define shadowHSV M[13].zw
#define rimDepth M[14].xyz
#define faceReplace (M[14].w>0)
#define faceParams M[15]
#define addStyle M[16]
#define maskRange M[17].xy
#define nylon (M[17].z>0)
#define nylonMask (M[17].w>0)
#define capStyle M[18]
#define addTint M[19].xyz
#define alphaTint M[20].xyz
#define blush M[20].w
#define nylonOrigin M[21].xy
#define nylonScale M[21].zw
#define clipScale C[4].xyz
#define lightDir C[6].xyz
#define frameCorner C[7].xyz
#define ambient C[26].xyz
#define lightColor C[32].xyz
#define sceneLight (C[32].w>0)
#define headLight C[33].xyz
#define pointRange C[33].w
#define pointPosition C[34].xyz
#define metre C[34].w
#define pointRadiance C[35].xyz
#define styleShadow C[36].xyz
#define shadowDirection C[37].xyz
#define styleParams C[38]
#define catcherStyle C[41]
#define wallPlane C[42]
#define floorPlane C[43]
#define catcherSpan C[44].x
float frameMask(float2 frameNDC){
    if(frameCorner.z<=0.)return 1.;
    float2 halfSize=frameCorner.xy*0.5;
    float2 p=frameNDC*halfSize;
    float r=min(frameCorner.z,min(halfSize.x,halfSize.y));
    float2 q=abs(p)-(halfSize-r);
    float d=length(max(q,0.))+min(max(q.x,q.y),0.)-r;
    float aa=max(fwidth(d),0.75);
    return smoothstep(aa,-aa,d);
}
// Colours are lit as they are stored, without decoding to linear light and back: the look was
// authored that way, and every gain, tint and threshold of the package assumes it.
// A colour as it looks out of the light: the same hue, more saturated and `value` times as bright.
float3 shaded(float3 c,float value){
    float high=max(c.r,max(c.g,c.b)),low=min(c.r,min(c.g,c.b)),chroma=high-low;
    if(high<=0.)return c;
    float saturation=chroma/high;
    // Weak colours stay weak; the rest gain saturation.
    saturation=lerp(saturation,pow(saturate(saturation),1./(1.+3.*shadowHSV.x*shadowHSV.y)),smoothstep(0.,0.25,saturation));
    float3 hue=chroma>0.?(high-c)/chroma:(0.); // 0 at the strongest channel, 1 at the weakest
    return high*lerp(1.,value,shadowHSV.x)*(1.-saturation*hue);
}
float transition(float center,float width,float x){
    return width>0.00001?smoothstep(center-width*0.5,center+width*0.5,x):step(center,x);
}
// Orthographic camera depth expressed in metres, as in the character forward pass.
float rimSample(float2 offset, float3 cameraUVZ) {
    float gap=(cameraDepth.SampleLevel(nearestClamp,(flipDepth(cameraUVZ.xy+offset)-C[47].zw)/C[47].xy,0)-cameraUVZ.z)*(-2.*clipScale.z)/metre;
    return clamp((gap-clamp(0.05+rimDepth.y,0.,1.))*10.,0.,1.);
}
float depthRim(float3 light,float3 cameraUVZ) {
    float2 dir=light.xy/max(length(light.xy),0.0001);
    float2 width=(0.0054*0.875*0.707)*rimDepth.x*metre/clipScale.xy;
    float2 offset=dir*width;
    float2 spread=width*rimDepth.z;
    return min(min(rimSample(offset+float2(spread.x,0.),cameraUVZ),rimSample(offset-float2(spread.x,0.),cameraUVZ)),
               min(rimSample(offset+float2(0.,spread.y),cameraUVZ),rimSample(offset-float2(0.,spread.y),cameraUVZ)));
}
// The receiver steps off its surface and towards the light by one texel of the shadow map,
// farther the more it is turned from the light. Casters are drawn by their far side, so this
// small step is enough: a surface in the light is never in front of its own depth.
float visibility(float3 n,float ndl,float3 lightClip){
    float gate=smoothstep(-0.04,0.14,clamp(ndl,-1.,1.));
    float2 size=float2(1024,1024);
    float2 texel=1.0/size;
    float3 across=float3(C[28+0][0],C[28+1][0],C[28+2][0]);
    float3 along=float3(C[28+0][2],C[28+1][2],C[28+2][2]);
    float turned=1.15-clamp(ndl,0.,1.);
    float texelLength=2./(max(length(across),1.e-6)*size.x); // one texel in the units of the scene
    float3 uvz=(lightClip.xyz+(toLightClip(n)-C[31].xyz)*(texelLength*1.75*turned))*0.5+0.5;
    float bias=max(turned*length(along)/(max(length(across),1.e-6)*size.x)*1.8,0.0020);
    if(any(uvz<0) || any(uvz>1))return gate;
    int taps = shadowTuning.x > 0. ? 4 : 2;
    float radius = shadowTuning.x > 0. ? shadowTuning.x : 0.5;
    float visible = 0.;
    for (int y = 0; y < taps; ++y) {
        for (int x = 0; x < taps; ++x) {
            float2 offset = (float2(x,y) / float(taps-1) * 2. - 1.) * texel * radius;
            float2 sampleUV = uvz.xy + offset;
            if (any(sampleUV<0) || any(sampleUV>1)) {
                visible += 1.0;
            } else {
                float depth = casterDepth.SampleLevel(nearestClamp,flipDepth(sampleUV),0);
                visible += step(uvz.z - bias, depth);
            }
        }
    }
    return visible / float(taps*taps) * gate;
}
float3 shadedNormal(float3 n,float3 cameraPosition,float2 normalUV){
    if(normalInfo.x<0.5)return n;
    float3 px=ddx(cameraPosition),py=ddy(cameraPosition);
    float2 ux=ddx(normalUV),uy=ddy(normalUV);
    float det=ux.x*uy.y-ux.y*uy.x;
    if(abs(det)<1.e-12)return n;
    float3 tangent=(px*uy.y-py*ux.y)/det, bitangent=(py*ux.x-px*uy.x)/det;
    tangent-=n*dot(n,tangent);
    if(dot(tangent,tangent)<1.e-12)return n;
    tangent=normalize(tangent);
    float3 b=cross(n,tangent)*sign(dot(cross(n,tangent),bitangent));
    float3 sampleN=normalMap.Sample(normalMapFilter,normalUV).xyz*2.-1.;
    return normalize(tangent*sampleN.x*normalInfo.y+b*sampleN.y*normalInfo.y+n*sampleN.z);
}
// The shadow the character throws on the floor she stands on and on the wall behind her.
// Both surfaces are found per pixel: the view is orthographic, so a pixel sees along -z.
bool backdrop(out float3 place,float3 cameraPosition){place=0;
    float2 xy=cameraPosition.xy;
    if(floorPlane.z>1.e-4){
        float3 onFloor=float3(xy,(floorPlane.w-dot(floorPlane.xy,xy))/floorPlane.z);
        if(dot(wallPlane.xyz,onFloor)<=wallPlane.w){place=onFloor;return true;}
    }
    if(wallPlane.z<-1.e-4){
        float3 onWall=float3(xy,(wallPlane.w-dot(wallPlane.xy,xy))/wallPlane.z);
        if(dot(floorPlane.xyz,onWall)>=floorPlane.w){place=onWall;return true;}
    }
    return false;
}
float contactWeight(float3 place,float4 foot){
    if(foot.w<=0.)return 0.;
    return 1.-smoothstep(0.78,1.4,length(place-foot.xyz)/foot.w);
}
float thrownShadow(float3 place,float2 pixelXY){
    float3 uvz=toLightClip(place)*0.5+0.5;
    if(uvz.z<=0.)return 0.;
    // The wall stands behind everything the map holds: it is still shaded by what is in front.
    float depth=min(uvz.z,1.-1./65535.);
    float turn=6.2831853*frac(52.9829189*frac(dot(pixelXY,float2(0.06711056,0.00583715))));
    float2 unit=catcherStyle.zw*catcherStyle.y; // one metre in shadow-map UV
    float contact=0.;
    if(abs(dot(floorPlane.xyz,place)-floorPlane.w)<0.0001*catcherStyle.y)
        contact=max(contactWeight(place,C[8]),contactWeight(place,C[9]));
    float threshold=depth-lerp(0.002,0.0001,contact);
    // What is between the light and this place, and how far in front of it.
    float blockers=0.,nearest=0.;
    for(int tap=0;tap<8;++tap){
        float angle=turn+float(tap)*2.39996323;
        float2 at=uvz.xy+sqrt((float(tap)+0.5)/8.)*float2(cos(angle),sin(angle))*lerp(0.07,0.003,contact)*unit;
        if(any(at<0) || any(at>1))continue;
        float seen=casterDepth.SampleLevel(nearestClamp,flipDepth(at),0);
        if(seen<threshold){blockers+=1.;nearest+=seen;}
    }
    if(blockers<0.5)return 0.;
    float gap=(depth-nearest/blockers)*catcherSpan/catcherStyle.y; // metres
    // Close to what throws it a shadow is crisp; it softens as the gap grows.
    float radius=lerp(clamp(0.012+0.11*gap,0.012,0.085),0.001,contact);
    float dark=0.;
    for(int sampleId=0;sampleId<16;++sampleId){
        float angle=turn+float(sampleId)*2.39996323;
        float2 at=uvz.xy+sqrt((float(sampleId)+0.5)/16.)*float2(cos(angle),sin(angle))*radius*unit;
        if(any(at<0) || any(at>1))continue;
        dark+=1.-step(threshold,casterDepth.SampleLevel(nearestClamp,flipDepth(at),0));
    }
    float fade = 1.0 / (1.0 + 0.85 * max(gap, 0.0));
    return dark/16.*catcherStyle.x*fade;
}

void alphaTest(float2 uv,float2 damageUV,float4 factor,bool smoothCutout,out float4 texel,out float coverage){
    texel=baseMap.Sample(baseMapFilter,uv);
    // Exclude the sliver from the preceding repeat on the identified hair
    // card. Keep sampling the authored tile, including the valid opposite tip.
    if(param.y>0 && uv.x<1.0)discard;
    coverage=texel.a*alphaMode.x;
    if(nylonMask) {
        float2 at=(damageUV-nylonOrigin)*nylonScale;
        uint ww,hh;detailMap.GetDimensions(ww,hh);float2 size=float2(ww,hh);
        if(all(at>=0) && all(at<size)) {
            float2 pixelUV=at-0.5;
            float2 footprint=clamp(fwidth(pixelUV),0.001,1.);
            float2 subpixel=clamp((frac(pixelUV)-0.5)/footprint+0.5,0.,1.);
            float2 damage=detailMap.Sample(detailMapFilter,(floor(pixelUV)+0.5+subpixel)/size).rg;
            texel.rgb*=1.-0.45*damage.g;
            coverage=lerp(coverage,1.,damage.g)*damage.r;
        }
    }
    if(alphaMode.w>0.5)coverage=factor.a;
    if(alphaMode.z<0.5 && !nylonMask)coverage=1.0;
    else if(alphaMode.z<0.5 && nylonMask){if(coverage<0.5)discard;coverage=1.0;}
    else if(alphaMode.z<1.5){
        if(smoothCutout){
            coverage=clamp((coverage-alphaMode.y)/max(fwidth(coverage),0.0001)+0.5,0.,1.);
        }else{if(coverage<alphaMode.y)discard;coverage=1.0;}
    }
    if(coverage<=0.0)discard;

}
void depthOnly(Out i){
 float4 texel;float coverage;
 alphaTest(i.uv,i.damageUV,i.c,false,texel,coverage);
 if(param.x==2){
    static const int bayer[16]={0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5};
    uint2 xy=(uint2)i.p.xy%4;
    if(coverage<(bayer[xy.y*4+xy.x]+.5)/16)discard;
 }
}
float4 ps(Out input,bool front:SV_IsFrontFace,uint covered:SV_Coverage,out uint sampleMask:SV_Coverage):SV_Target{
 float3 cameraPosition=input.camera,N=input.n,lightClip=toLightClip(cameraPosition);
 float3 P=(cameraPosition-C[5].xyz)/clipScale,cameraUVZ=P*.5+.5;
 float2 frameNDC=P.xy,uv=input.uv,normalUV=input.normalUV;
 float4 factor=input.c,maskAndAO=input.masks,specCoords=input.specular;

 float cornerMask=frameMask(frameNDC);if(cornerMask<=0)discard;
 float4 texel;float coverage;
 bool nativeMask = param.z > 0.5 && param.x == 1 && !nylonMask && alphaMode.w < 0.5 && param.y == 0;
 uint msCount = (uint)C[45].z;
 uint full = (1u << msCount) - 1u;
 bool multisampleEdge = nativeMask && ((covered & full) != full);
 if (nativeMask) {
   // Compute derivatives in uniform (per draw) control flow. Helpers outside
   // a partially covered triangle must not decide its visible sample mask.
   float2 du = ddx(input.uv), dv = ddy(input.uv);
   texel = baseMap.SampleGrad(baseMapFilter, uv, du, dv);
   float authoredAlpha = texel.a * alphaMode.x;
   float interior = saturate((authoredAlpha-alphaMode.y) / max(fwidth(authoredAlpha),0.0001) + 0.5);
   sampleMask = covered;
   if (multisampleEdge) {
     texel = baseMap.SampleGrad(baseMapFilter, EvaluateAttributeCentroid(input.uv), du, dv);
     sampleMask = 0u;
     [unroll] for (int j = 0; j < 4; ++j) {
       if ((uint)j < msCount && (covered & (1u << j)) != 0u) {
         float2 sampleUV = EvaluateAttributeAtSample(input.uv, j);
         if (baseMap.SampleGrad(baseMapFilter, sampleUV, du, dv).a * alphaMode.x >= alphaMode.y)
           sampleMask |= 1u << j;
       }
     }
     if (sampleMask == 0) discard;
     coverage = 1;
   } else {
     coverage = interior;
     if (coverage <= 0.0) discard;
   }
 } else {
   alphaTest(uv, input.damageUV, factor, param.x == 1, texel, coverage);
   sampleMask = covered;
 }
 // Alpha-to-coverage and alpha-to-one for cutouts, preserving geometric MSAA coverage.
 if(param.x==1 && !multisampleEdge){
   static const uint masks[5]={0,1,9,13,15};
   uint count=(uint)C[45].z;
   uint n=min(count,(uint)floor(saturate(coverage)*count+.5));
   sampleMask&=(count==4?masks[n]:(1u<<n)-1);
   coverage=1;
 }
    float3 albedo=texel.rgb*factor.rgb;
    if(surface.z>1.5){
        float3 nativeHair=texel.rgb*factor.rgb;
        float luma=dot(texel.rgb,float3(0.2126,0.7152,0.0722));
        float shade=clamp(0.28+0.92*pow(max(luma,0.001),0.55),0.18,1.15);
        albedo=lerp(nativeHair,shade*hairDye.rgb,clamp(hairDye.a,0.,1.));
    }else if(surface.z>0.5){
        albedo=texel.rgb*hairDye.rgb;
    }
    if(alphaMode.w>0.5)albedo=factor.rgb;
    float3 geometricNormal=normalize(front?N:-N);
    float3 n=shadedNormal(geometricNormal,cameraPosition,normalUV);
    float3 light=normalize(lightDir);
    if(nylon && !sceneLight) {
        float3 shadedRGB=albedo*(max(ambient,(0.35))+0.55*lightColor*abs(dot(n,light)));
        return float4(shadedRGB*coverage,coverage);
    }
    float2 cap=float2(0.5+0.5*n.x,0.5-0.5*n.y), maskUV=maskAndAO.xy;
    float3 baseAlbedo=albedo;
    bool authored=sceneLight && styleParams.w>0.5;
    if(authored && addStyle.x>0.){
        float mask=addMask.Sample(addMaskFilter,maskUV).g;
        mask=lerp(mask,1.-mask,addStyle.w);
        float span=maskRange.y-maskRange.x;
        mask=abs(span)>0.00001?clamp((mask-maskRange.x)/span,0.,1.):step(maskRange.x,mask);
        float3 capColor=pow(saturate(addMap.Sample(addMapFilter,cap).rgb),(abs(1.+addStyle.z)));
        albedo+=capColor*addTint*lerp((1.),baseAlbedo,addStyle.y)*addStyle.x*mask;
    }
    float signedLight=dot(n,light), d=max(signedLight,0.0);
    float ao=lerp(1.0,aoMap.Sample(aoMapFilter,maskAndAO.zw).r,surface.y);
    float band=transition(lighting.x,lighting.y,signedLight);
    if(faceParams.w>0.){
        // The face has its shadow drawn on a map. A texel is shadedRGB while its value is above a level
        // that falls as the light comes round to the front of the head.
        float2 faceUV=maskAndAO.xy;
        if(headLight.x<0.)faceUV.x=2.*faceParams.y-faceUV.x;
        float2 around=normalize(float2(headLight.x,headLight.z)+float2(0.,1.e-6));
        float level=0.5-0.5*around.y;
        float feather=max(faceParams.z,0.035);
        float drawn=smoothstep(level-feather,level+feather,faceMap.Sample(faceMapFilter,faceUV).g+faceParams.x);
        float mask=clamp(faceMask.Sample(faceMaskFilter,maskAndAO.xy).g,0.,1.);
        // Where the map rules, the shape of the face itself casts no band.
        band=lerp(1.,drawn,clamp(mask*faceParams.w,0.,1.))*lerp(band,1.,faceReplace?mask:0.);
    }
    float3 planeCross=cross(ddx(cameraPosition),ddy(cameraPosition));
    float3 triNormal=dot(planeCross,planeCross)>1.e-12?normalize(planeCross):geometricNormal;
    if(dot(triNormal,geometricNormal)<0.)triNormal=-triNormal;
    float vis=sceneLight?lerp(1.,visibility(triNormal,dot(triNormal,shadowDirection),lightClip),shadowTuning.y):1.;
    // The face takes no shadow from the hair and the body: only its own drawn one.
    if(faceParams.w>0.)vis=lerp(vis,1.,clamp(faceMask.Sample(faceMaskFilter,maskAndAO.xy).g*faceParams.w,0.,1.));
    float3 shadedRGB=albedo*(lighting.z>0.5?lerp(shadowColor*ao,(0.69*ao+0.31),band):(0.69*ao+0.31*d));
    bool isSkin=skinShape.x>0.;
    float share=1.;
    if(sceneLight){
        if(lighting.z>0.5){
            // The share of the surface in the light; the scene's shadow strength hardens the band,
            // except on unmapped isSkin/faces where over-hardening creates sharp nose-to-mouth artifacts.
            float hardness=(isSkin && faceParams.w<=0.)?min(styleParams.y,1.05):styleParams.y;
            share=clamp(1.+hardness*(band*vis*ao-1.),0.,1.);
            // Skin in shadow is only tinted; everything else keeps its hue and gains saturation.
            float3 shade=(isSkin?albedo:shaded(albedo,shadowTuning.z))*shadowColor;
            shadedRGB=lerp(shade,albedo,share)*lightColor*lerp(styleShadow,(1.),share);
        }else shadedRGB=albedo*(ambient*ao+lightColor*d*vis);
    }
    float highlight=pow(max(dot(n,normalize(light+float3(0.,0.,1.))),0.0),surface.x);
    float3 spec=specColor*specMap.Sample(specMapFilter,specCoords.xy).a*specColorMap.Sample(specColorMapFilter,specCoords.zw).rgb;
    if(sceneLight&&surface.z>0.5){
        // Hair shines in a broad band where its gloss map allows, and only in the light.
        shadedRGB+=spec*lerp((1.),baseAlbedo,specBaseMix)*max(dot(n,normalize(light+float3(0.,0.,1.))),0.)*share;
    }else shadedRGB+=0.26*d*highlight*spec*lerp((1.),baseAlbedo,specBaseMix)*(sceneLight?lightColor:(1.))*vis;
    if(pointRange>0.){
        float3 toLight=pointPosition-cameraPosition;
        float distanceToPoint=length(toLight);
        float3 l=toLight/max(distanceToPoint,0.0001);
        float attenuation=pow(max(1.-pow(distanceToPoint/pointRange,2.),0.),2.);
        float diffuse=max(dot(n,l),0.);
        shadedRGB+=pointRadiance*attenuation*diffuse*(albedo+0.26*spec*pow(max(dot(n,normalize(l+float3(0.,0.,1.))),0.),surface.x));
    }
    if(skinShape.y>0.){
        float rim=transition(skinShape.z,skinShape.w,1.-max(n.z,0.));
        if(sceneLight && rimDepth.x>0.)rim=depthRim(light,cameraUVZ);
        if(rimMasked>0.5)rim*=addMask.Sample(addMaskFilter,maskUV).g;
        float3 strength=sceneLight?skinShape.y*min(lightColor,(2.)):(styleParams.z*skinShape.y);
        shadedRGB+=rim*strength*rimColor*lerp((1.),albedo,clamp(rimBaseMix,0.,1.));
    }
    if(capStyle.x>0.0){
        float mask=shadowMask.Sample(shadowMaskFilter,maskUV).r;
        float w=clamp(capStyle.x*lerp(mask,1.-mask,capStyle.y),0.,1.);
        shadedRGB*=lerp((1.),shadowMap.Sample(shadowMapFilter,cap).rgb,w);
    }
    if(!authored && addStyle.x>0.0){
        float mask=addMask.Sample(addMaskFilter,maskUV).r;
        mask=lerp(mask,1.-mask,addStyle.w);
        mask=maskRange.y>maskRange.x?smoothstep(maskRange.x,maskRange.y,mask):step(maskRange.x,mask);
        float3 c=addMap.Sample(addMapFilter,cap).rgb*addTint;
        float brightness=max(c.r,max(c.g,c.b));
        shadedRGB+=c*lerp((1.),albedo,addStyle.y)*step(addStyle.z,brightness)*addStyle.x*mask;
    }
    if(capStyle.z>0.0){
        float4 layer=alphaMap.Sample(alphaMapFilter,cap);
        float mask=alphaMask.Sample(alphaMaskFilter,maskUV).r;
        float w=clamp(layer.a*capStyle.z*lerp(mask,1.-mask,capStyle.w),0.,1.);
        shadedRGB=lerp(shadedRGB,layer.rgb*alphaTint,w);
    }
    if(lighting.w<0.5)shadedRGB+=emissive.rgb+baseAlbedo*emissive.a;
    if(lighting.w>0.5)shadedRGB=albedo;
    if(surface.w>0.5)shadedRGB=lerp(min(outlineColor,(1.)),baseAlbedo*min(outlineColor,(1.)),clamp(outlineMix,0.,1.)); // the outline is a line of the surface colour or darker, never a glow
    shadedRGB=max(shadedRGB*styleParams.x,(0.));
    if(blush>0. && surface.w<0.5){
        // Unity samples these two textures bottom-up, imported glTF UVs are top-down.
        float2 faceUV=float2(uv.x,1.-uv.y);
        float side=step(0.507,faceUV.x);
        float2 delta=faceUV-lerp(float2(0.3164,0.3781),float2(0.6971,0.3848),side);
        float2 maskUV=float2(0.566,0.514)+delta*float2(lerp(-3.45,3.45,side),6.8);
        float amount=detailMap.Sample(detailMapFilter,clamp(float2(maskUV.x,1.-maskUV.y),0.,1.)).r
            *smoothstep(-0.06,0.,maskUV.x)*(1.-smoothstep(0.014,0.023,delta.y));
        shadedRGB*=lerp((1.),float3(1.,0.16382992,0.14622635),amount*blush*0.56078434);
    }
    if(isSkin && surface.w<0.5 && lighting.w<0.5){
        // Light spreads under the isSkin past the shadow edge, red the farthest.
        float3 reach=float3(0.55,0.28,0.14);
        float ndl=dot(geometricNormal,light);
        float3 spread=max(clamp((ndl+reach)/(1.+reach),0.,1.)-max(ndl,0.),0.);
        float bright=clamp(dot(shadedRGB,float3(0.2126,0.7152,0.0722)),0.,1.);
        shadedRGB+=baseAlbedo*(sceneLight?min(lightColor,(2.)):(1.))*scatterColor*spread*clamp(skinShape.x,0.,1.)*(1.-bright);
    }
    coverage*=cornerMask;
    return float4(shadedRGB*coverage,coverage);
}



struct FS {float4 p:SV_Position;float2 uv:TEXCOORD0;};
FS fullVS(uint id:SV_VertexID){
 FS o;o.uv=float2((id<<1)&2,id&2);o.p=float4(o.uv*float2(2,-2)+float2(-1,1),0,1);return o;
}
float4 postPS(FS i):SV_Target{
 float2 uv=i.uv;
 float2 sceneUV=passIndex==1 ? uv : uv*C[46].xy+C[46].zw;
 float4 source;
 // Integrate the 1.5x pixel footprint. At 2x a bilinear sample already
 // averages exactly four resolved texels on the aligned grid.
 [branch] if(passIndex==2 && C[45].w>1.001 && C[45].w<1.999){
   uint tw,th; sceneTex.GetDimensions(tw,th);
   float2 dim=float2(tw,th), pos=sceneUV*dim;
   float2 center=floor(pos)+.5;
   float width=C[45].w;
   float2 left=saturate((.5*width-.5+center-pos)/width);
   float2 right=saturate((.5*width-.5+pos-center)/width);
   float2 first=(center-left/(1-right))/dim;
   float2 last=(center+1)/dim;
   source=lerp(lerp(sceneTex.SampleLevel(linearClamp,first,0),
                    sceneTex.SampleLevel(linearClamp,float2(last.x,first.y),0),right.x),
               lerp(sceneTex.SampleLevel(linearClamp,float2(first.x,last.y),0),
                    sceneTex.SampleLevel(linearClamp,last,0),right.x),right.y);
 }else source=sceneTex.SampleLevel(linearClamp,sceneUV,0);
 if(passIndex==0){
        // Only what the screen can show glows: brighter values are cut to white first.
        float3 rgb=min(source.rgb/max(source.a,0.0001),(1.));
        float peak=max(rgb.r,max(rgb.g,rgb.b));
        float delta=peak-C[39].x;
        float knee=C[39].x*0.5;
        float soft=clamp(delta+knee,0.,2.*knee);
        float excess=max(delta,soft*soft/(4.*knee+0.0001));
        float chroma=peak-min(rgb.r,min(rgb.g,rgb.b));
        float sat=chroma/max(peak,0.0001);
        float boosted=lerp(sat,pow(saturate(sat),1./(1.+3.*C[39].y)),smoothstep(0.,0.25,sat));
        float3 hue=(peak-rgb)/max(chroma,0.0001);

  return float4(max(1.-boosted*hue,0.)*excess*source.a,0.);
 }
 if(passIndex==1){
   float2 delta=stepUV.xy;
   float3 blur=source.rgb*.375;
   blur+=(sceneTex.SampleLevel(linearClamp,uv-delta,0).rgb+sceneTex.SampleLevel(linearClamp,uv+delta,0).rgb)*.25;
   blur+=(sceneTex.SampleLevel(linearClamp,uv-2*delta,0).rgb+sceneTex.SampleLevel(linearClamp,uv+2*delta,0).rgb)*.0625;
   return float4(blur,0);
 }
 float2 ndc=(uv*C[47].xy+C[47].zw)*float2(2,-2)+float2(-1,1);
 float shade=0;
 if(C[44].y>0 && source.a<1){
   float3 place;
   if(backdrop(place,float3(ndc*clipScale.xy+C[5].xy,0)))shade=thrownShadow(place,i.p.xy+round(C[47].zw*C[27].zw))*frameMask(ndc);
 }
 float3 glow=0; [branch] if(C[39].z>0 && C[39].w>=1)glow=bright.SampleLevel(linearClamp,uv,0).rgb*C[40].rgb*max(C[39].z,0)*step(1.,C[39].w);
 return float4(max(source.rgb+source.a*glow,0),source.a+(1-source.a)*shade);
}

struct GuiVertex {float2 xy:POSITION;float2 uv:TEXCOORD0;float4 rgba:COLOR0;};
struct GuiVary {float4 pos:SV_Position;float2 uv:TEXCOORD0;float4 rgba:COLOR0;};
GuiVary guiVS(GuiVertex i){
 GuiVary o;
 o.pos=float4((i.xy-param.zw)*float2(2,-2)/param.xy+float2(-1,1),0,1);
 o.uv=i.uv;o.rgba=i.rgba;return o;
}
float4 guiPS(GuiVary i):SV_Target{
 return i.rgba*sceneTex.SampleLevel(linearClamp,i.uv,0);
}
