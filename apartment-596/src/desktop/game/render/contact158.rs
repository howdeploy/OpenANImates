// Local shading changes injected only for the already-verified stock shader pair.
pub(super) fn fragment(mut f:String)->String {
    f=f.replacen("uniform vec4 shadowMask;","uniform vec4 shadowMask; uniform float contactStrength158;",1);
    if let (Some(begin),Some(end))=(f.find("float furnitureContact(vec2 p){"),f.find("float glint(")){
        if begin<end {f.replace_range(begin..end,include_str!("floor_contact158.glsl"));}
    }
    f=f.replacen(r#"float contactShade=furnitureContact(f)*mix(.49,1.,visibility.y);"#,r#"float contactShade=contactStrength158>.001 ? contactStrength158*furnitureContact(f)*mix(.50,.86,visibility.y) : 0.;"#,1);
    f=f.replacen(r#"fill*=1.-.4*ao;"#,r#"fill*=1.-.31*contactStrength158*ao;"#,1);
    f=f.replacen(r#"fill*=1.-desk;"#,r#"fill*=1.-contactStrength158*desk;"#,1);
    f=f.replacen(r#"fill*=1.-.185*weight*(1.-smoothstep(.032,.077,length(world.xz-cup[3].xz)));"#,r#"fill*=1.-.185*contactStrength158*weight*(1.-smoothstep(.032,.077,length(world.xz-cup[3].xz)));"#,1);
    f=f.replacen(r#"fill*=1.-.235*weight*footprint(pad,vec2(.034,.079),.018);"#,r#"fill*=1.-.235*contactStrength158*weight*softContact158(pad,vec2(.033,.077),.012,.020);"#,1);
    f=f.replacen(r#"fill*=1.-.24*weight*footprint(pad,vec2(.041,.0805),.012);"#,r#"fill*=1.-.24*contactStrength158*weight*softContact158(pad,vec2(.038,.078),.010,.014);"#,1);
    f=f.replacen(r#"painted*=1.-.28*fridgeContact101(world,n,assembly,localPoint);"#,r#"painted*=1.-.28*contactStrength158*fridgeContact101(world,n,assembly,localPoint);"#,1);
    f=f.replacen(r#"float contact101=fridgeContact101(world,n,assembly,localPoint);"#,r#"float contact101=contactStrength158*fridgeContact101(world,n,assembly,localPoint);"#,1);
    f=f.replacen(r#"    float bounceLight=clamp(valueOf(fill),.15,1.15);"#,r#"    // The old baked kitchen-floor patch survives when both procedural footprints
    // are off. Correct only the exposed floor at the counter/refrigerator seam,
    // softly feathered before the toe-kick and before the living-room floor.
    if(floorSurface && n.y>.82 && world.x>-3.69 && world.x<-2.83 &&
        world.z>3.48 && world.z<4.63) {
        float edge158=smoothstep(-3.69,-3.40,world.x)*(1.-smoothstep(-3.05,-2.83,world.x))*
            smoothstep(3.48,3.73,world.z)*(1.-smoothstep(4.35,4.63,world.z));
        float corrected158=min(cavity,.067+.058*(1.-visibility.x));
        cavity=mix(cavity,corrected158,.83*edge158);
    }
    float bounceLight=clamp(valueOf(fill),.15,1.15);"#,1);
    f=f.replacen(r#"    if(fabric && kind!=29 && !(kind==48 && assembly==75)){"#,r#"
    // Close pile detail only on the entry mat's original brown field.
    // Gold stripes and the inset threshold do not acquire a noise pass.
    if(finishSlot==35 && kind==3 && n.y>.70 &&
       world.x>4.210 && world.x<4.892 && world.z>3.350 && world.z<4.330 &&
       abs(world.y+.11107)<.0027){
        vec2 q=world.xz*213.;
        vec2 dx=dFdx(q), dy=dFdy(q);
        float close166=1.-smoothstep(.28,1.26,max(length(dx),length(dy)));
        if(close166>.001){
            float pile166=linenGrad(q,dx,dy)-.96;
            color*=1.+.145*close166*pile166;
        }
    }
    if(fabric && kind!=29 && !(kind==48 && assembly==75)){"#,1);
    if let Some(begin)=f.find("        if(wardrobeRightBay && n.y>.85){"){
        if let Some(span)=f[begin..].find("        // The modeled opal lens"){
            f.replace_range(begin..begin+span,include_str!("wardrobe_contact158.glsl"));
        }
    }
    let atelier180=!cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() ||
        std::env::var_os("OPENANI_QA_NO_ATELIER_CONTACT180").is_none();
    if atelier180 {
        let tag="    float structureCavity=.009+.076*(1.-smoothstep(.005,.080,contactD));";
        if f.matches(tag).count()==1 {
            f=f.replacen(tag,&format!("{}\n{}",tag,include_str!("atelier_zones180.glsl")),1);
            f=f.replacen("mix(visibility.y,1.,receiver)",
                "mix(workbenchTop180?max(visibility.y,mix(.88,1.,removedCup180)):visibility.y,1.,receiver)",1);
            let point="    // Replace broad baked interpolation around the bedroom rocker with";
            f=f.replacen(point,&format!("{}\n{}",include_str!("atelier_contact180.glsl"),point),1);
            if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("ATELIER180_CONTACT_OK");}
        }
    }
    const KITCHEN_CONTACT_ANCHOR176:&str="    cavity=mix(cavity,.012+.106*(1.-smoothstep(.003,.027,max(0.,world.y-1.380))),bathTileHead);";
    let base176=!cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() ||
        std::env::var_os("OPENANI_QA_NO_KITCHEN_CONTACT176").is_none();
    if base176 && f.matches(KITCHEN_CONTACT_ANCHOR176).count()==1 {
        let code=format!("{KITCHEN_CONTACT_ANCHOR176}\n{}",include_str!("kitchen_contacts176.glsl"));
        f=f.replacen(KITCHEN_CONTACT_ANCHOR176,&code,1);
        let niche_anchor="    float bounceLight=clamp(valueOf(fill),.15,1.15);";
        if f.matches(niche_anchor).count()==1 {
            let niche=format!("{}\n{niche_anchor}",include_str!("niche_floor176.glsl"));
            f=f.replacen(niche_anchor,&niche,1);
        }
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("KITCHEN176_CONTACT_OK");}
    }
    let board178=!cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() ||
        std::env::var_os("OPENANI_QA_BOARD_OLD178").is_none();
    if board178{
        const BEGIN:&str="    if(extraLandingCount124>0 && n.y>.91){";
        const LOOP:&str="            if(abs(world.y-slot.y)>.011) continue;\n            vec4 dims=extraLanding124[i*2+1];";
        const AA:&str="            float outline=1.-smoothstep(.001,.003+aa,abs(sdf));\n            float ghost=1.-smoothstep(.0,aa,sdf);\n            weight=max(weight,slot.w*(.76*outline+.20*ghost));";
        const END:&str="        painted=mix(painted,decalInk,weight*pulse);";
        if [BEGIN,LOOP,AA,END].into_iter().all(|a|f.matches(a).count()==1){
            f=f.replacen(BEGIN,r#"    // Uniform screen derivatives before any varying receiver/shape reject.
    vec2 boardDx178=dFdx(world.xz);
    vec2 boardDy178=dFdy(world.xz);
    float boardAA178=clamp(.70*max(length(boardDx178),length(boardDy178)),.0014,.006);
    if(extraLandingCount124>0 && n.y>.91){
        float boardWeight178=0., boardEdge178=0.;"#,1)
             .replacen(LOOP,r#"            vec4 dims=extraLanding124[i*2+1];
            bool prepBoard178=abs(dims.w-1.)<.25;
            if(prepBoard178){
                // Exactly the authored board top, not the interaction pivot or counters.
                if(assembly!=86 || kind!=1 || abs(localPoint.y-.954)>.0015 ||
                    localPoint.x< -3.575 || localPoint.x> -3.361 ||
                    localPoint.z<6.386 || localPoint.z>6.774) continue;
                // Keep the full rounded edge inside the four planks.
                float roomX=min(slot.x+3.574,-3.362-slot.x)-.010;
                dims.x=min(dims.x,max(.020,roomX));
            }else if(abs(world.y-slot.y)>.011) continue;"#,1)
             .replacen(AA,r#"            if(prepBoard178){
                float outline=1.-smoothstep(.001,.003+boardAA178,abs(sdf));
                float tint=1.-smoothstep(-.001,boardAA178,sdf);
                boardWeight178=max(boardWeight178,slot.w*(.80*outline+.33*tint));
                float edge=smoothstep(.001,.004+boardAA178,sdf)*(1.-smoothstep(.007,.011+boardAA178,sdf));
                boardEdge178=max(boardEdge178,slot.w*edge);
                continue;
            }
            float outline=1.-smoothstep(.001,.003+aa,abs(sdf));
            float ghost=1.-smoothstep(.0,aa,sdf);
            weight=max(weight,slot.w*(.76*outline+.20*ghost));"#,1)
            .replacen(END,r#"        painted=mix(painted,decalInk,weight*pulse);
        // Continuous, fixed ink on wood; finish planks do not modulate the edge color.
        painted=mix(painted,vec3(.041,.245,.211),min(.82,boardEdge178*.82));
        painted=mix(painted,vec3(.37,.96,.80),min(.94,boardWeight178*pulse));"#,1);
            if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("BOARD178_REAL_SURFACE_954");}
        }
    }

    let rack181=!cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() ||
        std::env::var_os("OPENANI_QA_NO_DRINK_RACK181").is_none();
    if rack181{
        const HEAD:&str="    if(extraLandingCount124>0 && n.y>.91){";
        const BODY:&str="            if(any(greaterThan(d,dims.xy+.022))) continue;";
        if f.matches(HEAD).count()==1 && f.matches(BODY).count()==1{
            f=f.replacen(HEAD,&format!("    vec2 rackDx181=dFdx(localPoint.xz), rackDy181=dFdy(localPoint.xz);\n{}",HEAD),1)
               .replacen(BODY,&format!("{}\n{}",include_str!("drink_return181.glsl"),BODY),1);
            if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("DRINK_RACK181_EXACT_RECEIVERS_OK");}
        }
    }

    let tower182=!cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none() ||
        std::env::var_os("OPENANI_QA_NO_TOWER_SHADOW182").is_none();
    if tower182 {
        let anchor="    // Replace broad baked interpolation around the bedroom rocker with";
        if f.matches(anchor).count()==1 {
            f=f.replacen(anchor,&format!("{}\n{}",include_str!("tower_shadow182.glsl"),anchor),1);
            if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("TOWER182_EXACT_SIDE_SKIN_OK");}
        }
    }
    const COUNTER_CONTACT182:&str="    float bounceLight=clamp(valueOf(fill),.15,1.15);";
    if f.matches(COUNTER_CONTACT182).count()==1 {
        let code=format!("{}\n{COUNTER_CONTACT182}",include_str!("counter_contact182.glsl"));
        f=f.replacen(COUNTER_CONTACT182,&code,1);
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("COUNTER182_CONTACT_OK");}
    }
    f
}
