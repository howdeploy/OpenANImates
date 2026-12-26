//! Opt-in immutable snapshot diagnostic, never a production shader choice.
pub(super) const FRAG:&str="2d5238fa733c615b2cdb2bc162d110aff459e140d380fc01d76de99a0a2c39c5";
pub(super) const VERT:&str="f1d828293bad04efe80e83e0953126a64a5cee555c8ba4f93ef2c5d96706629f";
pub const SCENE:&str="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd";
pub const FURN:&str="e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f";
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(super) enum Mode{Control,On}
pub(super) fn indirect_target()->u16 {
    static TARGET:std::sync::OnceLock<u16>=std::sync::OnceLock::new();
    *TARGET.get_or_init(|| if std::env::var("OPENANI_QA_STATIC_INDIRECT280").as_deref()==Ok("0"){0}else{1})
}
pub(super) fn flavor()->&'static str {
    static MODE:std::sync::OnceLock<&'static str>=std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("OPENANI_QA_STATIC_FLAVOR280").as_deref(){
        Ok("indirect")=>"indirect", Ok("visibility")=>"visibility", Ok("night")|Err(_)=>"night", _=>"invalid",
    })
}
pub(super) fn eligibility(exact:bool,actor:bool,tv:bool,indirect:u16,hour:f32,sun:f32,sky:f32)->bool{
    exact && indirect==indirect_target() && match flavor(){
        "indirect"=>true,
        "visibility"=>!actor && !tv,
        "night"=>!actor && !tv && hour.to_bits()==2.0_f32.to_bits() && sun.to_bits()==0 && sky.to_bits()==0,
        _=>false,
    }
}
pub(super) fn inject(src:&str, mode:Mode)->Result<String,String>{
    inject_target(src,mode,indirect_target(),flavor())
}
pub(super) fn inject_target(src:&str, mode:Mode, target:u16, selected:&str)->Result<String,String>{
    let required=["uniform bool actorPresent;","uniform bool tvOn;","uniform int indirectMode;",
        "uniform float skyAmount;"];
    if required.iter().any(|id|src.matches(*id).count()!=1){
        return Err("STATIC280 required uniform declaration missing or duplicated".into());
    }
    let anchor="uniform int indirectMode;";
    let pos=src.find(anchor).unwrap()+anchor.len();
    if ["actorPresent","tvOn","skyAmount","indirectMode"].iter().any(|name|{
        let prefix=&src[..pos];
        prefix.matches(*name).count()!=1
    }){return Err("STATIC280 used a uniform before its macro position".into());}
    if mode==Mode::Control{return Ok(src.to_owned());}
    if selected=="circuitzero"{
        if src.contains(CIRCUITZERO_TAG){
            return Err("CIRCUITZERO duplicated marker".into());
        }
        return Ok(format!("\n{CIRCUITZERO_TAG}\n{src}"));
    }
    let constant=format!("#define indirectMode {}\n",target);
    match selected{
        "indirect"=>Ok(format!("{}\n{constant}{}", &src[..pos],&src[pos..])),
        "visibility"=>Ok(format!("{}\n#define actorPresent false\n#define tvOn false\n{constant}{}", &src[..pos],&src[pos..])),
        // Sky/sun are the only zero inputs. Character, screens, time and all other lights stay live.
        "nightlive"=>{
            let suffix=src[pos..].replace("lights.x","(0.0)");
            Ok(format!("{}\n#define skyAmount (0.0)\n{suffix}",&src[..pos]))
        }
        "night"=>{
            let suffix=src[pos..].replace("lights.x","(0.0)");
            Ok(format!("{}\n#define actorPresent false\n#define tvOn false\n{constant}#define skyAmount (0.0)\n{suffix}",&src[..pos]))
        }
        _=>Err("STATIC280 unknown diagnostic flavor".into()),
    }
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn actual_guard_values(){
  let ok=||eligibility(true,false,false,1,2.,0.,0.);
  assert!(ok());
  for bad in [
    eligibility(false,false,false,1,2.,0.,0.), eligibility(true,true,false,1,2.,0.,0.),
    eligibility(true,false,true,1,2.,0.,0.), eligibility(true,false,false,2,2.,0.,0.),
    eligibility(true,false,false,1,14.,0.,0.), eligibility(true,false,false,1,2.,0.0001,0.),
    eligibility(true,false,false,1,2.,0.,0.001), eligibility(true,false,false,1,2.,-0.,0.) ]{
    assert!(!bad);
  }
 }
 #[test] fn shader_contract(){
  let src="uniform bool actorPresent;\nuniform bool tvOn;\nuniform float skyAmount; // lights.x\nuniform int indirectMode;\nvoid main(){if(actorPresent||tvOn||indirectMode>0){vec2 x=vec2(lights.x,skyAmount);}}\n";
  assert_eq!(inject(src,Mode::Control).unwrap(),src);
  let out=inject(src,Mode::On).unwrap();
  for declaration in ["uniform bool actorPresent;","uniform bool tvOn;","uniform int indirectMode;","uniform float skyAmount;"]{
   assert_eq!(out.matches(declaration).count(),1);
  }
  assert!(out.contains("vec2 x=vec2((0.0),skyAmount)"));
  assert!(inject(&src.replace("uniform bool tvOn;",""),Mode::On).is_err());
  assert!(inject(&format!("int q=indirectMode;{src}"),Mode::On).is_err());
 }
}

pub(super) const CIRCUITZERO_TAG:&str="// OPENANI_CIRCUITZERO282";
pub(super) fn circuitzero_ok(zones:[f32;4])->bool{
    zones.into_iter().all(|value|value.to_bits()==0)
}
pub(super) fn circuitzero_prelude(prelude:&str)->Result<String,String>{
    let prelude=prelude.replace("\r\n","\n");
    let edits=[
        ("uniform vec4 zones;", "const vec4 zones=vec4(0.0);"),
        (r#"float circuit(vec3 p){
    if(p.x>4.) return p.z>4.59?zones.w:zones.z;
    return p.x<-.45?zones.y:zones.x;
}"#, "float circuit(vec3 p){return 0.0;}"),
        (r#"float roomPower(vec3 p){
    return p.x>4.?circuit(p):mix(zones.y,zones.x,smoothstep(-2.,.87,p.x));
}"#, "float roomPower(vec3 p){return 0.0;}"),
    ];
    if edits.iter().any(|(old,_)|prelude.matches(*old).count()!=1){
        return Err("CIRCUITZERO prelude anchors changed; legacy only".into())
    }
    Ok(edits.into_iter().fold(prelude.to_owned(),|s,(old,new)|s.replacen(old,new,1)))
}
#[cfg(test)]
mod circuitzero_tests {
    use super::*;
    #[test] fn reject_nonzero_or_invalid(){
        assert!(circuitzero_ok([0.;4]));
        for v in [0.001,-0.,f32::NAN,f32::INFINITY] {
            for i in 0..4 {
                let mut zones=[0.;4];
                zones[i]=v;
                assert!(!circuitzero_ok(zones));
            }
        }
    }
    #[test] fn preserve_fragment_and_only_replace_prelude(){
        let s="uniform bool actorPresent;\nuniform bool tvOn;\nuniform float skyAmount;\nuniform int indirectMode;\nvoid main(){ vec4 c=zones; }\n";
        let prelude=include_str!("living.glsl");
        let p=circuitzero_prelude(prelude).unwrap();
        assert!(!p.contains("uniform vec4 zones;"));
        assert_eq!(p.matches("const vec4 zones=vec4(0.0);").count(),1);
        assert!(p.contains("float panorama(vec3 p,vec3 ray)"));
        assert!(p.contains("vec3 livingLight(vec3 p,vec3 n,vec3 ray,float day,float beam,float ao)"));
        assert!(circuitzero_prelude(&format!("{prelude}{prelude}")).is_err());
        let out=inject_target(s,Mode::On,0,"circuitzero").unwrap();
        assert_eq!(out.strip_prefix("\n// OPENANI_CIRCUITZERO282\n"),Some(s));
        assert_eq!(inject_target(s,Mode::Control,0,"circuitzero").unwrap(),s);
        assert!(inject_target(&out,Mode::On,0,"circuitzero").is_err());
    }
}
