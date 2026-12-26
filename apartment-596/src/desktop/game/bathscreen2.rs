use super::{Object,Room,Vec3,vec3};
pub(super) const CENTER:Vec3=Vec3::new(5.674,1.348,5.390);
pub(super) const HALF:Vec3=Vec3::new(0.004,0.740,0.345);
pub(super) fn blocks_hand240(from:Vec3,to:Vec3)->bool {
    let ray=to-from;
    if ray.x.abs()<0.0001{return false;}
    let t=(CENTER.x-from.x)/ray.x;
    if !(0. ..=1.).contains(&t){return false;}
    let p=from+t*ray-CENTER;
    p.y.abs()<=HALF.y+0.015 && p.z.abs()<=HALF.z+0.020
}
impl Room {
    pub(super) fn bath_screen_enabled2(&self)->bool{
        #[cfg(feature="room-dev")]
        {
            static QA:std::sync::OnceLock<Option<bool>>=std::sync::OnceLock::new();
            if let Some(v)=*QA.get_or_init(||{
                std::env::var_os("OPENANI_VISUAL_QA_OUT")?;
                match std::env::var("OPENANI_QA_BATH_SCREEN2").as_deref(){Ok("1")=>Some(true),Ok("0")=>Some(false),_=>None}
            }){return v;}
        }
        self.decor.current().bath_screen2
    }
    pub(super) fn bath_screen_pose2(&self)->[f32;2]{
        if !self.bath_screen_enabled2(){return [0.;2];}
        let (air,_,_)=self.bath_air203.uniforms();
        let mut wet=(air[0]*0.78).max(air[3]);
        #[cfg(feature="room-dev")]
        {
            static QA:std::sync::OnceLock<Option<f32>>=std::sync::OnceLock::new();
            if let Some(v)=*QA.get_or_init(||{
                std::env::var_os("OPENANI_VISUAL_QA_OUT")?;
                std::env::var("OPENANI_QA_BATH_SCREEN2_WET").ok()?.parse::<f32>().ok().filter(|v|(0. ..=1.).contains(v))
            }){wet=v;}
        }
        [1.,wet]
    }
}
#[cfg(feature="room-dev")]
pub(super) fn native_check(out:&std::path::Path){
    let mut r=Room::default();
    let baseline=serde_json::from_str::<crate::profile::DecorSettings>("{}").unwrap();
    assert!(!baseline.bath_screen2);
    let picked=crate::profile::DecorSettings{bath_screen2:true,..baseline};
    let loaded:crate::profile::DecorSettings=serde_json::from_str(&serde_json::to_string(&picked).unwrap()).unwrap();
    assert!(loaded.bath_screen2);
    r.set_decor(loaded);
    assert!(r.bath_screen_enabled2());
    assert!(r.aim_along(vec3(5.29,1.39,5.39),Vec3::X,false,0.52).0==Some(Object::Solid));
    assert!(r.aim_along(vec3(5.29,1.39,5.80),Vec3::X,false,0.52).0!=Some(Object::Solid));
    assert!(r.bath192_choices(Object::BathCurtain192).is_empty());
    std::fs::write(out.join("bath-screen2-native.txt"),
        "Legacy defaults to cloth; glass choice round-trips profile. Pane stops aim on the actual surface; no virtual barrier beyond its free edge; hidden cloth unavailable.\n").unwrap();
}
pub(super) fn inject(v:String,f:String)->Option<(String,String)>{
    let declaration="uniform int shadowPass;";
    let vs_mark="    int part=int(bindingIds.y+0.5);";
    let bridge_mark="    }else if(part==157){\n";
    let fs_mark="    bool editing=editBounds.z>editBounds.x;";
    if v.matches(declaration).count()!=1 || v.matches(vs_mark).count()!=1 || v.matches(bridge_mark).count()!=1 || f.matches(fs_mark).count()!=1 || f.matches("void main(){").count()!=1{return None;}
    let v=v.replacen(declaration,"uniform int shadowPass;\nuniform vec2 bathScreen2;",1)
        .replacen(vs_mark,r#"    int part=int(bindingIds.y+0.5);
    bool screen2=bathScreen2.x>.5;
    if((screen2 && (part==154 || part==183)) || (!screen2 && (part==181 || part==182))){
        gl_Position=vec4(0.,0.,2.,1.);world=vec3(0.);return;
    }
    if(part==183) part=0; // Original rail retains its original material/assembly."#,1)
        .replacen(bridge_mark,&format!("{bridge_mark}        p.z+=bathScreen2.x*{:.6};\n",super::bath_bridge203::SCREEN_TRACK239),1);
    let f=f.replacen("void main(){",&format!("{}\nvoid main(){{",include_str!("bathscreen2.glsl")),1)
      .replacen(fs_mark,r#"    if(assembly==181){
        if(bathScreen2.x<.5 || shadowPass!=0) discard;
        result=bathScreenSurface2(world);return;
    }
    bool editing=editBounds.z>editBounds.x;"#,1);
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some(){eprintln!("BATH_SCREEN2_DRAW_ORDER_GUARDED");}
    Some((v,f))
}
