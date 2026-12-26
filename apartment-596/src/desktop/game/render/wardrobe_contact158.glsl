        if(contactStrength158>0. && n.y>.85 && assembly!=95){
            vec2 a=world.xz;
            float ao=0.;
            if(wardrobeRightBay){
                if(abs(y-.712)<.003){
                    float feet=min(min(length(a-vec2(2.409,1.8504)),length(a-vec2(2.5117,1.8370))),
                                   min(length(a-vec2(2.4408,2.0941)),length(a-vec2(2.5435,2.0806))));
                    float box=softContact158(a-vec2(2.490,2.413),vec2(.115,.142),.023,.022);
                    ao=max(.148*(1.-smoothstep(.005,.023,feet)),.120*box);
                }else if(abs(y-1.230)<.003){
                    // Hat brim is mostly raised; only a gentle footprint follows its low edge.
                    float hat=length((a-vec2(2.485,1.967))/vec2(.137,.127));
                    float cups=min(length((a-vec2(2.4720,2.3271))/vec2(.047,.040)),
                                   length((a-vec2(2.4720,2.4989))/vec2(.047,.040)));
                    ao=max(.090*(1.-smoothstep(.61,1.10,hat)),.176*(1.-smoothstep(.48,1.23,cups)));
                }
            }else{
                bool b0=abs(y-.135)<.003,b1=abs(y-.320)<.003,b2=abs(y-.4675)<.003;
                if(b0||b1||b2){
                    vec2 l=b0?vec2(2.515,1.360):(b1?vec2(2.515,1.350):vec2(2.505,1.348));
                    vec2 r=b0?vec2(2.490,1.517):(b1?vec2(2.476,1.512):vec2(2.516,1.529));
                    float feet=min(length((a-l)/vec2(.095,.041)),length((a-r)/vec2(.095,.041)));
                    ao=.142*(1.-smoothstep(.62,1.16,feet));
                    if(b0){
                        float basket=softContact158(a-vec2(2.508,.956),vec2(.119,.164),.054,.023);
                        ao=max(ao,.125*basket);
                        float rackFeet=length(vec2(min(abs(a.x-2.362),abs(a.x-2.683)),
                                                   min(abs(a.y-1.299),abs(a.y-1.602))));
                        ao=max(ao,.138*(1.-smoothstep(.008,.023,rackFeet)));
                    }
                }else if(abs(y-.712)<.003 || abs(y-1.230)<.003){
                    bool upper=y>.9;
                    vec2 c=upper?vec2(2.496,.938):vec2(2.508,.954);
                    vec2 d=upper?vec2(2.525,1.414):vec2(2.535,1.423);
                    float a0=softContact158(a-c,vec2(.107,.139),.040,.025);
                    float a1=softContact158(a-d,vec2(.103,.124),.039,.025);
                    ao=.139*max(a0,a1);
                    if(!upper){
                        float legs=length(vec2(min(abs(a.x-2.383),abs(a.x-2.735)),
                                               min(abs(a.y-1.206),abs(a.y-1.613))));
                        ao=max(ao,.153*(1.-smoothstep(.006,.025,legs)));
                    }
                }
            }
            fill*=1.-clamp(contactStrength158,0.,1.)*ao;
        }
        if(assembly==95 && n.y>.85 && contactStrength158>0.){
            vec3 rest=localPoint;
            float trayY=.289+.22*(rest.x-2.478);
            if(abs(rest.y-trayY)<.004){
                vec2 a=rest.xz;
                vec2 radius=vec2(.102,.043);
                float f=min(min(length((a-vec2(2.490,1.900))/radius),length((a-vec2(2.507,2.066))/radius)),
                            min(length((a-vec2(2.490,2.316))/radius),length((a-vec2(2.508,2.480))/radius)));
                fill*=1.-clamp(contactStrength158,0.,1.)*.157*(1.-smoothstep(.56,1.19,f));
            }
        }