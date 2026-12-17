layout(location=0) in vec4 inputPosition;
layout(location=1) in vec3 inputNormal;
layout(location=2) in vec4 color;
layout(location=3) in vec2 baseUV;
layout(location=4) in vec4 maskAO;
layout(location=5) in vec4 specUVs;
layout(location=6) in vec2 normalUVs;
layout(location=7) in vec2 damageUVs;
#ifdef GPU_SKIN
layout(location=8) in vec4 joints0;
layout(location=9) in vec4 weights0;
layout(location=10) in vec4 joints1;
layout(location=11) in vec4 weights1;
uniform sampler2D skinPalette;
uniform mat4 skinToView;
#ifdef VR_SOFT
uniform mat4 vrCenters, vrShifts;
#endif
uniform bool skinned;

void skinJoint(int j, float weight, inout vec3 p, inout vec3 n) {
    if (weight <= 0.) return;
    vec4 point = vec4(inputPosition.xyz, 1.);
    p += weight * vec3(dot(texelFetch(skinPalette, ivec2(0, j), 0), point),
                       dot(texelFetch(skinPalette, ivec2(1, j), 0), point),
                       dot(texelFetch(skinPalette, ivec2(2, j), 0), point));
    n += weight * vec3(dot(texelFetch(skinPalette, ivec2(3, j), 0).xyz, inputNormal),
                       dot(texelFetch(skinPalette, ivec2(4, j), 0).xyz, inputNormal),
                       dot(texelFetch(skinPalette, ivec2(5, j), 0).xyz, inputNormal));
}
#endif
uniform vec2 outlineStep;
uniform vec3 clipScale,clipOffset;
uniform mat4 shadowMatrix;
uniform bool inRoom;
uniform mat4 roomProjection;
uniform mat4 roomWorld;
uniform mat4 deskLamp;
uniform float roomSash;
uniform vec2 roomSlope;
uniform vec4 roomMask;
uniform mat4 roomSun,roomPendant,roomTask,roomHall;
uniform sampler2D cameraDepth;
uniform vec4 roomStrip;
uniform vec4 roomSources; // outdoor level, desk lamp, pendant, curtain travel
uniform bool shadowPass;
uniform bool cameraPass;
uniform float casterBias; // how far a caster is set back from the light, in the depth of the shadow map
uniform bool catcher; // a quad over the whole view; the fragment stage finds the floor and the wall
out vec3 N;
out vec4 factor;
out vec2 uv;
out vec4 maskAndAO;
out vec4 specCoords;
out vec2 normalUV;
out vec2 damageUV;
out vec3 cameraPosition;
out vec3 roomTint;
out vec4 lightClip;
out vec3 cameraUVZ;
out vec2 frameNDC;
// In the room the unused portrait rim sampler carries the cached depth atlas.
// Four taps per lit vertex soften the silhouettes before toon shading.
float roomShadow(mat4 projection,vec3 tile,vec3 p,float bias){
    vec4 clip=projection*vec4(p,1.);
    if(clip.w<=.001) return 0.;
    vec3 ndc=clip.xyz/clip.w;
    float edge=max(abs(ndc.x),abs(ndc.y));
    if(edge>=.99 || abs(ndc.z)>=1.) return 0.;
    ivec2 at=ivec2(tile.xy+(.5+.5*ndc.xy)*tile.z);
    vec4 z=vec4(texelFetch(cameraDepth,at+ivec2(-2,-1),0).r,
                texelFetch(cameraDepth,at+ivec2(1,-2),0).r,
                texelFetch(cameraDepth,at+ivec2(2,1),0).r,
                texelFetch(cameraDepth,at+ivec2(-1,2),0).r);
    float blocked=dot(step(z,vec4(.5+.5*ndc.z-bias)),vec4(.25));
    return blocked*(1.-smoothstep(.913,.99,edge));
}
void main() {
    vec3 position = inputPosition.xyz;
    vec3 normal = inputNormal;
#ifdef GPU_SKIN
    if (skinned) {
        vec3 p = vec3(0.), n = vec3(0.);
        for (int i = 0; i < 4; ++i) skinJoint(int(joints0[i]), weights0[i], p, n);
        for (int i = 0; i < 4; ++i) skinJoint(int(joints1[i]), weights1[i], p, n);
#ifdef VR_SOFT
        vec3 basePoint = p;
        for (int i=0; i<4; ++i) {
            if (vrCenters[i].w <= 0.) continue;
            vec3 delta = basePoint - vrCenters[i].xyz;
            float k = max(0., 1. - dot(delta,delta) * vrCenters[i].w);
            p += vrShifts[i].xyz * (k*k);
        }
#endif
        p = (skinToView * vec4(p, 1.)).xyz;
        p.z -= inputPosition.w;
        position = (p - clipOffset) / clipScale;
        n = mat3(skinToView) * n;
        normal = n * inversesqrt(max(dot(n, n), 1.e-20));
    }
#endif
    N=normal;
    factor=color;
    uv=baseUV;
    maskAndAO=maskAO;
    specCoords=specUVs;
    normalUV=normalUVs;
    damageUV=damageUVs;
    cameraPosition=position*clipScale+clipOffset;
    lightClip=shadowMatrix*vec4(cameraPosition,1.);
    cameraUVZ=position*0.5+0.5;
    vec4 pos=shadowPass?(cameraPass?vec4(position,1.):lightClip+vec4(0.,0.,casterBias,0.)):(catcher?vec4(position.xy,0.,1.):vec4(position.xy+normal.xy*outlineStep, position.z, 1.0));
    roomTint=vec3(1.);
    if (inRoom && !shadowPass) {
        pos=roomProjection*vec4(cameraPosition,1.);
        pos.xy+=normal.xy*outlineStep*pos.w;
        // Keep the material's own toon ramps. Sample the room in world space, even when the head turns.
        vec3 p=(roomWorld*vec4(cameraPosition,1.)).xyz;
        vec3 n=mat3(roomWorld)*normal;
        n*=inversesqrt(max(dot(n,n),1.e-12));
        float gap=max(1.15-1.159*mix(.22,1.,roomSources.w),0.);
        float aperture=gap/.89502;
        float day=clamp(roomSources.x,0.,1.);
        float sun=roomSources.x*aperture;
        float dusk=1.-abs(day*2.-1.);
        float adapt=1.-smoothstep(.08,1.04,sun+.89*roomSources.z+.26*roomSources.y+.21*roomStrip.w);
        vec3 sky=mix(vec3(.158,.21,.328),vec3(.68,.713,.753),day);
        sky+=vec3(.139,.035,-.037)*dusk;
        float reach=p.x+2.73;
        float across=p.z+1.6-roomSlope.y*reach;
        float stripe=abs(across);
        float z=across-roomSash;
        float frame=min(stripe,min(abs(z),abs(z+.968*sign(roomSash))));
        float height=p.y+roomSlope.x*reach;
        float beam=(1.-smoothstep(gap-.065,gap+.065,stripe))*smoothstep(.018,.075,frame);
        beam*=smoothstep(.76,.86,height)*(1.-smoothstep(2.42,2.52,height));
        float opening=smoothstep(.016,.058,-across*sign(roomSash)-(.968-abs(roomSash)));
        beam*=mix(smoothstep(.016,.054,abs(height-2.164)),1.,opening)*smoothstep(.02,.13,reach);
        float facing=dot(n,normalize(vec3(-1.,roomSlope.x,-roomSlope.y)));
        roomTint=mix(vec3(.148,.164,.203),vec3(.237,.264,.344),adapt)*(.98+.08*n.y);
        roomTint+=vec3(.083,.045,.02)*max(-n.y,0.)*min(1.,sun+roomSources.z);
        roomTint+=aperture*sky*(.85+.22*max(facing,0.));
        if(beam>.001 && roomMask.x>.5)
            beam*=1.-.91*roomShadow(roomSun,vec3(1280.,0.,768.),p,.00029);
        roomTint+=sun*beam*mix(vec3(.616,.497,.313),vec3(.89,.432,.147),dusk)*smoothstep(.02,.56,facing);
        vec3 top=vec3(0.,2.632,0.)-p;
        float lit=max(dot(n,top*inversesqrt(max(dot(top,top),.0001))),0.);
        float exposed=1.;
        if(roomMask.y>.5) exposed-=.885*roomShadow(roomPendant,vec3(0.,0.,1280.),p,.000062);
        roomTint+=roomSources.z*vec3(1.,.901,.788)*(.451+exposed*(.372+1.098*lit)/(1.65+.37*dot(top,top)));
        roomTint/=1.+.21*min(roomSources.z,1.)*min(sun,1.);
        vec3 desk=deskLamp[3].xyz-p;
        float r2=dot(desk,desk);
        vec3 l=desk*inversesqrt(max(r2,.0001));
        float cone=smoothstep(.54,.87,dot(l,deskLamp[1].xyz))*smoothstep(.016,.094,dot(desk,deskLamp[1].xyz));
        float wrap=.1+.9*max(dot(n,l),0.);
        if(cone>.001 && roomMask.z>.5)
            cone*=1.-.92*roomShadow(roomTask,vec3(1280.,768.,768.),p,.000115);
        float spot=cone*wrap*.268/(.112+r2);
        float bounce=(.06+.176*wrap)/(1.+3.7*r2);
        roomTint+=roomSources.y*vec3(1.,.689,.332)*(spot+bounce)
            *(1.-smoothstep(.42,2.08,r2))*smoothstep(.68,.82,p.y);
        if(roomStrip.w>.001){
            vec2 band=vec2(2.876-max(abs(p.x),abs(p.z)),2.829-p.y);
            float wash=1./(1.+.97*dot(band,band));
            vec3 bounceColor=mix(roomStrip.rgb,vec3(dot(roomStrip.rgb,vec3(.27,.64,.09))),.32);
            roomTint+=bounceColor*(.211+.456*wash)*(.86+.32*max(n.y,0.));
        }
        if(p.z>2.91){
            vec3 ray=sunward(roomSlope);
            float shaft=panorama(p,ray);
            if(shaft>.001 && roomMask.w>.5)
                shaft*=1.-.91*roomShadow(roomHall,vec3(0.,1280.,768.),p,.00038);
            vec3 living=livingLight(p,n,ray,day,shaft,1.);
            roomTint=mix(roomTint,living,smoothstep(2.91,3.09,p.z));
        }
        vec3 over=max(roomTint-1.,vec3(0.));
        roomTint=min(roomTint,vec3(1.))+over/(1.+4.*over);
    }
    frameNDC=pos.xy;
    gl_Position=pos;
}
