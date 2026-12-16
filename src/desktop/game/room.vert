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
uniform vec4 throwMotion; // hood yaw, pitch, loose-edge lag, signed shoulder pressure
uniform vec4 guestRows[21]; // centre, half-width, arch. First w is the pull.
uniform vec4 dining; // signed Z travel and cushion load for each dining chair
uniform vec4 zones;
uniform float hallCurtain;
uniform vec4 water; // level, duck visibility, player soaking, companion bathing
uniform bool tubFilling;
uniform mat4 bathToys[2];
uniform vec4 splashes[6];
uniform bool southStage;
uniform float roomTime, packFold;
uniform mat4 remoteModel;
uniform mat4 phoneModel;
uniform vec4 loosePose[242]; // quaternion + translation per rigid prop
uniform vec4 phoneState;
uniform mat4 lampArm, deskLamp;
uniform vec4 computer, buttons;
uniform vec4 lights, joints, contact, freeContact, drawers, seated;
uniform vec2 overhead; // ceiling output and wall rocker angle
uniform int shadowPass;
uniform vec2 carried;
out vec3 localPoint;
out vec3 world, tint, N;
out vec2 uv;
out vec2 visibility;
flat out int kind;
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
vec3 tubWave(vec2 p,bool pouring){
    vec2 d=p-vec2(6.052,5.808);
    float a=dot(d,vec2(8.,13.))+roomTime*1.77;
    float b=dot(d,vec2(21.,-7.))-roomTime*2.14;
    vec3 wave=vec3(.0026*sin(a)+.0016*sin(b),vec2(.0208,.0338)*cos(a)+vec2(.0336,-.0112)*cos(b));
    if(pouring){
        vec2 v=p-vec2(6.221,5.22);
        float r=length(v);
        float phase=68.*r-14.*roomTime;
        float fade=.0054/(1.+12.*r*r);
        wave+=fade*vec3(sin(phase),68.*cos(phase)*v/max(r,.003));
    }
    for(int i=0;i<6;++i){
        vec4 hit=splashes[i];
        if(hit.w<=0.) continue;
        vec2 v=p-hit.xy;
        float r=length(v),u=r-.87*hit.z;
        float fade=hit.w*(1.-smoothstep(.0,1.55,hit.z))*exp(-58.*u*u)/(1.+2.*r);
        float h=sin(59.*u);
        wave+=.016*fade*vec3(h,(59.*cos(59.*u)-116.*u*h)*v/max(r,.005));
    }
    return wave*water.x;
}
void main(){
    int part=int(bindingIds.y+0.5);
    assembly=part;
    kind=int(bindingIds.x+0.5);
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
    tint=pigment;
    if(part>=95 && part<216){
        assembly=part<99?87:(part<106?86:int(fract(bindingIds.y)*256.+0.5));
        int slot=2*(part-95);
        vec4 q=loosePose[slot];
        p=point+2.*cross(q.xyz,cross(q.xyz,point)+q.w*point)+loosePose[slot+1].xyz;
        N=normal+2.*cross(q.xyz,cross(q.xyz,normal)+q.w*normal);
    }else if(part==1 || part==2){
        p.z+=joints.x;
        if(part==2) p.y-=joints.w;
    }else if(part==3){
        p=(cup*vec4(point,1.)).xyz;
        N=mat3(cup)*normal;
    }else if(part==4 || part==5){
        float rail=part==4?-2.75:-0.45;
        float spread=mix(.22,1.,joints.y);
        p.z=rail+(point.z-rail)*spread;
        N.z/=spread;
        // The top seam and rail stay fixed. A closed drape still catches air.
        float slack=smoothstep(0.,1.87,2.63-p.y);
        float gust=abs(lounge.z)*slack*slack*smoothstep(-2.946,-2.82,p.x);
        float wave=sin(roomTime*2.08+point.z*4.9+slack*2.8);
        p.x+=gust*(.084+.044*wave+.026*sin(roomTime*3.75-5.3*point.z));
        p.y+=.029*gust*(1.+wave);
        N.z-=.18*gust*cos(roomTime*2.08+point.z*4.9+slack*2.8);
    }else if(part==82){
        // The hem shares U with the cloth. Each hanger follows one fold rigidly.
        float side=sign(point.x-1.23);
        bool hanger=kind==46;
        float u=hanger?round((2.49-abs(point.x-1.23))*5./.422)/5.:uv.x;
        float v=hanger?0.:(kind==3?uv.y:.977);
        float width=.422+.213*v+.064*sin(v*6.2831853);
        float span=mix(width,2.508,hallCurtain);
        p.x-=side*u*(span-width);
        if(!hanger){
            N.x*=width/span;
            p.z+=.012*side*hallCurtain*u;
        }
    }else if(part==84 || part==85){
        p.z+=part==84?dining.x:dining.y;
        if(kind==48 || kind==3){
            float load=part==84?dining.z:dining.w;
            float seat=1.-smoothstep(.085,.238,abs(point.x+1.568));
            p.y-=.014*load*seat*smoothstep(.413,.471,point.y);
        }
    }else if(part==6){
        p.z+=joints.z;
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
        }else if(part==21 && uv0.y>1.5 && !carrying){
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
        tint=liquid.w>1.5?vec3(.764,.349,.091):vec3(.316,.129,.072);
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
                tint=serving.z>.5?vec3(.86,.43,.115):vec3(.342,.13,.06);
            }
            p=(pot*vec4(p,1.)).xyz;
            N=mat3(pot)*N;
        }else{
            kind=36;
            float down=-point.y;
            vec3 tip=(pot*vec4(0.,.195,-.114,1.)).xyz;
            vec3 target=cup[3].xyz+vec3(0.,max(-.049,liquid.z),0.);
            p=mix(tip,target,down);
            p.y+=.39*down*(1.-down)*(tip.y-target.y);
            p.xz+=point.xz*serving.y*(1.-.36*down);
            tint=serving.z>.5?vec3(.92,.47,.12):vec3(.411,.184,.076);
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
    }else if(part==69){
        p.z+=home.y*.98;
    }else if(pull>0.){
        bool fold=kind==61;
        vec3 draped=drapedPoint(uv,guest,fold);
        vec2 stepUV=vec2(uv.x>.999?-.001:.001,uv.y>.999?-.001:.001);
        vec3 du=(drapedPoint(uv+vec2(stepUV.x,0.),guest,fold)-draped)*sign(stepUV.x);
        vec3 dv=(drapedPoint(uv+vec2(0.,stepUV.y),guest,fold)-draped)*sign(stepUV.y);
        vec3 cloth=cross(dv,du);
        cloth*=inversesqrt(max(dot(cloth,cloth),1.e-18));
        p=mix(p,draped,pull);
        float lift=sin(3.141593*pull);
        p.y+=lift*(.24+.164*uv.y);
        if(guest) p.x+=.39*lift;
        N=mix(N,part==70?cloth:-cloth,pull);
        float gathering=.5+.5*cos(31.41593*uv.x+uv.y*4.);
        visibility=mix(visibility,vec2(.962-.091*gathering,.93),pull);
    }else if(part==74 && southStage){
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
        bool pouring=tubFilling && level<.999;
        if((part<=79 && level<.001) || (part==78 && !pouring) ||
           (part>=80 && water.y<.001)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        float h=mix(.12,.43,level);
        float t=roomTime;
        vec2 centre=vec2(6.052,5.808);
        // Follow the three changes in slope of the inner enamel profile.
        vec2 width=mix(vec2(.231,.661),vec2(.285,.744),clamp((h-.12)/.051,0.,1.));
        width+=vec2(.022,.042)*clamp((h-.171)/.054,0.,1.)+vec2(.033,.068)*clamp((h-.225)/.205,0.,1.);
        if(part==78){
            float a=clamp((.748-p.y)/.318,0.,1.);
            p.y=mix(.748,h,a);
            p.xz=vec2(6.221,5.22)+(p.xz-vec2(6.221,5.22))*smoothstep(0.,.09,1.-level);
            p.x+=.0017*sin(28.*t-10.*a)*a;
        }else if(part<=79){
            vec2 d=(p.xz-centre)*width/vec2(.340,.854);
            if(part==79){
                d+=.007*level*vec2(sin(t*.69+13.*d.y),cos(t*.81-11.*d.x));
                // Part the foam near recent wakes, then let the patches close.
                for(int i=0;i<6;++i){
                    vec4 hit=splashes[i];
                    if(hit.w<=0. || hit.z>.85) continue;
                    vec2 offset=centre+d-hit.xy;
                    float pull=hit.w*(1.-smoothstep(.0,.85,hit.z))*exp(-42.*dot(offset,offset));
                    d+=.45*pull*offset*(1.-smoothstep(.68,.99,length(d/width)));
                }
            }
            p.xz=centre+d;
            vec3 wave=tubWave(p.xz,pouring);
            p.y=h+wave.x;
            if(part==79){
                float loft=smoothstep(.04,.47,level);
                p.y+=mix(-.009,point.y-.43,loft);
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
        p=(body*vec4(p,1.)).xyz;
        N=mat3(body)*N;
    }
    world=p;
    gl_Position=vp*vec4(p,1.);
}
