// Diagnostic only: counterfactual function cost, never use this mode as a playable build.
pub(super) fn inject(src:&str)->Option<(String,&'static str)>{
    if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
        || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none(){return None;}
    if super::super::super::small346() && src.contains("result=vec4(painted*alpha,alpha);") {
        let painted="vec3 painted=color*fill+reflection*coating*(1.-.72*cavity);";
        let peak="float rawPeak=max(painted.r,max(painted.g,painted.b));";
        let kitchen="if(assembly==86 && localPoint.y>.942 && localPoint.y<.952";
        if src.matches(painted).count()!=1 || src.matches(peak).count()!=1 {return None;}
        match std::env::var("OPENANI_QA_STAGE348").as_deref(){
            Ok("painted") => {
                let s=src.replacen(painted,&format!("{painted} vec3 stage348=painted;"),1);
                return Some((s.replacen("result=vec4(painted*alpha,alpha);","result=vec4(stage348*alpha,alpha);",1),"painted348"));
            }
            Ok("group") if src.matches(kitchen).count()==1 && src.find(kitchen)<src.find(peak) => {
                // All late appliance blocks require one of these assemblies.
                // doorLed105 is zero outside 103. No other surface consumes fridgeOpen.
                let s=src.replacen(kitchen,&format!("if(assembly==86 || (assembly>=98 && assembly<=108)){{\n{kitchen}"),1);
                return Some((s.replacen(peak,&format!("}}\n{peak}"),1),"group348"));
            }
            Ok("fill") => {
                let line="float bounceLight=clamp(valueOf(fill),.15,1.15);";
                if src.matches(line).count()!=1{return None;}
                let s=src.replacen(line,&format!("fill=vec3(1.); reflection=vec3(0.);\n{line}"),1);
                return Some((s,"fill348"));
            }
            _=>{}
        }
    }
    // QA counterfactuals only. Keep coverage, discard, early returns and alpha.
    let mode = match std::env::var("OPENANI_QA_COST327").as_deref() {
        Ok("generic345") if src.contains("flat in int assembly;") && src.contains("flat in int kind;") => Some(("generic345", "vec3(.5)")),
        Ok("flat345") => Some(("flat345", "vec3(.5)")),
        Ok("albedo345") => Some(("albedo345", "color")),
        _ => None,
    };
    if let Some((name, rgb)) = mode {
        let tail = "result=vec4(painted*alpha,alpha);";
        if src.matches(tail).count() != 1 { return None; }
        return Some((src.replacen(tail, &format!("result=vec4({rgb}*alpha,alpha);"), 1), name));
    }
    let (name,header,neutral)=match std::env::var("OPENANI_QA_COST327").as_deref(){
        Ok("living")=>("living","vec3 localLivingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao){","return vec3(0.);"),
        Ok("bouncelite")=>("bouncelite","vec3 transportBounceLite(vec3 p,vec3 n,int zone,float ceiling,float lamp,float ao,vec3 portal){","return vec3(0.);"),
        Ok("bounce")=>("bounce","vec3 transportBounce(vec3 p,vec3 n,int zone,float ceiling,float lamp,float ao,vec3 portal){","return vec3(0.);"),
        Ok("probe")=>("probe","vec3 transportProbe(vec3 origin,vec3 ray,int zone,float rough,float ceiling,float lamp){","return vec3(0.);"),
        Ok("portal")=>("portal","vec3 diffusePortals(vec3 p,vec3 n,float day,float ao){","return vec3(0.);"),
        Ok("contacts")=>("contacts","float furnitureContact(vec2 p){","return 0.;"),
        _=>return None,
    };
    if src.matches(header).count()!=1 {eprintln!("COST327 skipped uncertain {name}");return None;}
    let a=src.find(header)?+header.len();
    let mut depth=1u32; let mut end=None;
    for (i,ch) in src[a..].char_indices(){
        match ch{'{'=>depth+=1,'}'=>{depth-=1;if depth==0{end=Some(a+i);break;}},_=>()}
    }
    let end=end?;
    let mut out=src.to_owned();
    out.replace_range(a..end,&format!("\n    // COST327 COUNTERFACTUAL ONLY\n    {neutral}\n"));
    Some((out,name))
}
