uniform vec2 bathScreen2;
float dropHashScreen2(float id){return fract(sin(id*97.617+1.431)*27463.137);}
vec4 bathScreenSurface2(vec3 p){
    vec3 n=normalize(N),v=normalize(eye-p);
    float facing=dot(n,v);
    if(facing<=0.) discard;
    float r=pow(1.-facing,3.);
    vec2 q=p.zy;
    if(n.x<-.9) q+=clamp(.008*v.zy/min(-.14,v.x),vec2(-.034),vec2(.034));
    float edgeDist=min(min(q.x-5.045,5.735-q.x),min(q.y-.608,2.088-q.y));
    float inGlass=smoothstep(.003,.020,edgeDist);
    float zrun=1.-smoothstep(.032,.103,abs(q.x-bathGlass258.x));
    float yrun=smoothstep(.585,.625,q.y)*(1.-smoothstep(bathGlass258.y,bathGlass258.y+.065,q.y));
    float strike=bathGlass258.z*zrun*yrun*(.56+.44*sin(q.x*379.+q.y*15.));
    float wet=clamp(bathScreen2.y+strike*.74,0.,1.)*inGlass;
    // Small etched relief is not a refracted scene pass. Higher-angle glass
    // carries a modest tint; the polished 8mm edge stays visually separate.
    float aa=max(.0005,.59*max(fwidth(q.x),fwidth(q.y)));
    float a=.37+.28*r+.025*abs(n.x);
    float li=clamp(.40+.45*zones.w+.13*bathAux192.x,0.,1.);
    float frost=.5+.5*sin(q.x*193.+sin(q.y*169.))*sin(q.y*167.);
    frost=mix(frost,.5,smoothstep(.0012,.006,aa));
    vec3 glass=mix(vec3(.16,.28,.29),vec3(.63,.77,.74),li)+(.016*(frost-.5));
    if(edgeDist<.004 || abs(n.x)<.75){glass=mix(glass,vec3(.32,.52,.47)*li,.73);a=max(a,.68);}
    if(wet>.003 && n.x>.9){
        // Stable narrow gravity lanes + varying per-lane speed and phase.
        // Every highlight is evaluated on this pane, never drawn in world air.
        float ix=floor((q.x-5.045)/.0127);
        float h=dropHashScreen2(ix), speed=.024+.065*h;
        float lane=(q.x-5.045)/.0127 - ix - .5;
        float y=(q.y-.608+(roomTime*speed)+h*.113)/(.035+.027*h);
        float row=floor(y);
        float dy=(fract(y)-.40)*(.035+.027*h);
        float dx=(lane-.18*(dropHashScreen2(ix+row*12.481)-.5))*.0127;
        float run=dropHashScreen2(ix*12.319+row*.517);
        float select=1.-smoothstep(.23+.39*wet,.31+.39*wet,run);
        float size49=mix(.61,1.55,dropHashScreen2(ix*.89+row*2.412));
        float heavy49=smoothstep(.78,.93,dropHashScreen2(ix*1.27+row*8.41));
        vec2 body=vec2(dx/(.0022*size49),dy/(.0041*size49*(1.+.38*heavy49)));
        float d=length(body);
        float width=clamp(aa/.0022,.09,.83);
        float bead=(1.-smoothstep(1.-width,1.+width,d))*select;
        float tail=(1.-smoothstep(.00042,.00042+aa,abs(dx)))*
            smoothstep(.002,.005,dy)*(1.-smoothstep(.009,.035,dy))*select*heavy49;
        float side=1.; // only the sprayed inner face carries lens beads
        float fleck=1.-smoothstep(.28,.63,length(body+vec2(.20,-.31)));
        float g=wet*side*(.32*bead+.17*tail);
        glass=mix(glass,glass*vec3(.73,.82,.87)+vec3(.10,.14,.13)*li,g);
        glass+=vec3(.29,.38,.37)*bead*fleck*wet*li*side;
        a=clamp(a+.075*wet-.04*bead,0.,.8);
    }
    return vec4(glass*a,a);
}
