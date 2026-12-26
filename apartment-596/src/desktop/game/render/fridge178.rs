fn once(mut s:String,from:&str,to:&str)->Option<String>{
    if s.matches(from).count()!=1{return None;}
    let p=s.find(from)?;
    s.replace_range(p..p+from.len(),to);
    Some(s)
}
pub(super) fn inject(v:String,f:String)->Option<(String,String)>{
    let v=once(v,"flat out int foodArtId;","flat out int foodArtId;\nflat out int fridgeRole178;")?;
    let v=once(v,"    assembly=part;","    assembly=part;\n    fridgeRole178=0;")?;
    let v=once(v,"        p.x+=foodDrawers[drawer];\n        uv.y=", "        p.x+=foodDrawers[drawer];\n        fridgeRole178=2;\n        uv.y=")?;
    let v=once(v,"        uv=vec2(0.);\n        float artTag=", "        fridgeRole178=carried?0:drawer>=0?2:1;\n        uv=vec2(0.);\n        float artTag=")?;
    let v=once(v,"        if(tag<=141){p.z+=fridgeShiftZ;}","        if(tag<=141){p.z+=fridgeShiftZ; if(!carried)fridgeRole178=2;}")?;
    let v=once(v,"            if(site.w==0.){\n                float angle=3.14159265+1.78*fridgeDoors.y;","            if(site.w==0.){\n                fridgeRole178=4;\n                float angle=3.14159265+1.78*fridgeDoors.y;")?;
    let v=once(v,"        if(produce)p.z+=fridgeShiftZ; // normalize before applying the relocated carry pivot",
        "        if(produce){p.z+=fridgeShiftZ; if(!carrying)fridgeRole178=1;}")?;
    let f=once(f,"flat in int foodArtId;","flat in int foodArtId;\nflat in int fridgeRole178;")?;
    let mut f=f;
    let start=f.find("    if(abs(q.y-.140)<.010){")?;
    let end=start+f[start..].find("    return s*smoothstep(.005,.19,opened);")?;
    f.replace_range(start..end,r#"    // Match the visible packages, including those moved back on their slides.
    // Only a soft near-contact remains, not a dark package-sized imprint.
    float frozenShade=0.;
    if(abs(q.y-.140)<.010){
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.432,3.992),vec2(.061,.052)));
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.638,4.105),vec2(.070,.060)));
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.568,4.398),vec2(.037,.037)));
    }else if(abs(q.y-.353)<.010){
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.593,4.009),vec2(.064,.067)));
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.600,4.223),vec2(.065,.070)));
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.670,4.414),vec2(.061,.069)));
    }else if(abs(q.y-.565)<.012){
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.495,4.028),vec2(.091,.086)));
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.588,4.247),vec2(.066,.067)));
        frozenShade=max(frozenShade,foodSoft107(q.xz-vec2(-3.663,4.425),vec2(.067,.058)));
    }
    s=max(s,frozenShade*.36);
"#);
    let use_door189=!(cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                    && std::env::var_os("OPENANI_QA_NO_FRIDGE_DOOR189").is_some());
    let door189=if use_door189{"#define FRIDGE189_DOOR_WASH\n"}else{""};
    let f=once(f,"void main(){",&format!("{door189}{}\nvoid main(){{",include_str!("fridge178.glsl")))?;
    let f=if use_door189 {
        if f.matches("doorLed105*.72").count()!=2{return None;}
        f.replace("doorLed105*.72","doorLed105*1.04")
    }else{f};
    if use_door189 && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("FRIDGE189_DOOR_RECEIVERS");}
    let f=once(f,"    if(assembly==102 && abs(uv.x-44.)<.01 && cameraClose98(world,eye)){",include_str!("pancake178.glsl"))?;
    let mut f=f;
    let start=f.find("        vec2 q=localPoint.xz-vec2(-3.630,7.30);")?;
    let end=start+f[start..].find("    if((assembly==6 || assembly==94)")?;
    f.replace_range(start..end,"");
    let f=once(f,"    float doorLed105=assembly==103?doorSpill105(world)*(.20+.80*cavityDark105):0.;","    float doorLed105=fridgeRole178==4?smoothstep(.025,.22,fridgeDoors.y)*(.60+.40*cavityDark105):0.;")?;
    let f=once(f,"        float contact101=contactStrength158*fridgeContact101(world,n,assembly,localPoint);",r#"        if(assembly==86 || assembly==98 || assembly==99 || fridgeRole178!=0){
            vec2 light178=fridgeLight178(world,localPoint,n,view,assembly,fridgeRole178);
            // Preserve glass coverage. Extra light is a reflected highlight, not fog.
            glassColor+=vec3(.78,.89,.98)*(light178.x*.43+light178.y*.85);
        }
        float contact101=contactStrength158*fridgeContact101(world,n,assembly,localPoint);"#)?;
    let mut f=f;
    let start=f.find("    bool insideStock=(assembly==108")?;
    let end=start+f[start..].find("    if(assembly==106 && abs(uv.x-5.)")?;
    f.replace_range(start..end,r#"    if(assembly==86 || assembly==98 || assembly==99 || fridgeRole178!=0) {
        vec2 light178=fridgeLight178(world,localPoint,n,view,assembly,fridgeRole178);
        if(light178.x>.001){
            float contact=fridgeContact101(world,n,assembly,localPoint);
            painted*=1.-.21*contactStrength158*contact;
            vec3 led=vec3(.91,.97,1.02);
            painted+=led*(color*light178.x*(1.-.36*contact)+light178.y*(.3+.35*valueOf(color)));
            vec3 lens=abs(world-vec3(-3.77,fridgeLevel==1?1.94:.75,3.87));
            if(assembly==86 && lens.x<.012 && lens.y<.015 && lens.z<.095)
                painted=mix(painted,vec3(.88,.97,1.08),fridgeOpen*.90);
        }
    }
    if(assembly==102 && uv.x>=31.98 && uv.x<=37.02){
        // Tea surface glazes with a soft lamp reflection and a fine amber meniscus.
        vec2 q=localPoint.xz-vec2(-3.394,mod(floor(uv.x+.5),2.)<.5?6.927:7.04);
        float r=length(q);
        float film=smoothstep(.025,.037,r);
        float sheen=pow(max(0.,dot(reflected,normalize(vec3(.42,.86,.27)))),27.);
        painted*=1.-.125*film;
        painted+=vec3(.82,.59,.31)*sheen*(.045+.11*ceiling+.065*day);
    }
"#);
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("FRIDGE178_RECEIVERS_OK");}
    Some((v,f))
}


// Exact authored slide glass only, after the live receiver is installed.
pub(super) fn day_freezer264(f:String)->Option<String>{
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
       std::env::var_os("OPENANI_QA_FREEZER264_OLD").is_some(){return Some(f);}
    let old="            glassColor+=vec3(.78,.89,.98)*(light178.x*.43+light178.y*.85);";
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){
        eprintln!("FREEZER264_EXACT_DAY_TRAY_GLASS");
    }
    once(f,old,r#"            bool freezerPane264=assembly==86 && fridgeRole178==2;
            float warmDay264=freezerPane264?smoothstep(.12,.72,day):0.;
            if(warmDay264>0.){
                // Preserve real transmittance and cool LEDs. The drawer front
                // sees only low indirect sky from the cavity; it is not a
                // window facing a broad unoccluded outdoor sky.
                glassColor*=1.-warmDay264*.36;
            }
            vec3 carriedLight264=vec3(.78,.89,.98)*(light178.x*.43+light178.y*.85);
            glassColor+=carriedLight264*(1.-.58*warmDay264);
            if(warmDay264>0.){
                // Soft shoulder on the combined day lobe, without changing
                // alpha, pinning a world position, or flattening channel ratios.
                float peak=max(glassColor.r,max(glassColor.g,glassColor.b));
                float shoulder=max(peak-.62,0.);
                glassColor/=1.+warmDay264*.72*shoulder;
            }"#)
}
