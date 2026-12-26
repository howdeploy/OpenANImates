// QA-only experiment: per-frame uniform expression evaluation, never approximate varying geometry.
pub(super) const NAMES:[&str;14]=["pre324_0", "pre324_1", "pre324_2", "pre324_3", "pre324_4", "pre324_5", "pre324_6", "pre324_7", "pre324_8", "pre324_9", "pre324_10", "pre324_11", "pre324_12", "pre324_13"];
const UNIFORMS:&str=r###"uniform vec3 pre324_0;
uniform vec3 pre324_1;
uniform vec3 pre324_2;
uniform vec3 pre324_3;
uniform vec3 pre324_4;
uniform vec3 pre324_5;
uniform vec3 pre324_6;
uniform vec3 pre324_7;
uniform vec3 pre324_8;
uniform vec3 pre324_9;
uniform vec3 pre324_10;
uniform vec3 pre324_11;
uniform vec3 pre324_12;
uniform vec3 pre324_13;
"###;
const PAIRS:&[(&str,&str)]=&[
    (r###"vec3 hallEnergy(float day){
    float sky=skyLevel()*clamp(1.-hallCurtain,0.,1.);
    return vec3(1.,.90,.77)*(.324*zones.x+.135*zones.y)+vec3(.276,.335,.448)*sky;
}"###,r###"vec3 hallEnergy(float day){return pre324_9;}"###),
    (r###"vec3 entryEnergy(){
    return vec3(.326,.234,.150)*zones.z;
}"###,r###"vec3 entryEnergy(){return pre324_10;}"###),
    (r###"vec3 bathEnergy(){
    return vec3(.230,.273,.302)*zones.w;
}"###,r###"vec3 bathEnergy(){return pre324_11;}"###),
    (r###"vec3 studioEnergy(float day){
    float sky=skyLevel()*clamp(1.-lights.w,0.,1.);
    return vec3(.305,.249,.186)*overhead.x+vec3(.076,.045,.024)*lights.y
          +vec3(.193,.258,.365)*sky+roomStrip.rgb*.091;
}"###,r###"vec3 studioEnergy(float day){return pre324_12;}"###),
    (r###"vec3 transportSky(){
    vec3 clear=daylightTint(vec3(.74,.85,1.),vec3(.87,.77,.73),vec3(1.,.68,.48));
    return mix(vec3(.10,.16,.31),mix(clear,vec3(.63,.72,.80),weatherRain*.65),skyLevel());
}"###,r###"vec3 transportSky(){return pre324_13;}"###),
    (r###"daylightTint(vec3(.51,.574,.668),vec3(.59,.51,.57),vec3(.674,.46,.365))"###,r###"pre324_0"###),
    (r###"daylightTint(vec3(.63,.55,.42),vec3(.79,.61,.40),vec3(.90,.48,.22))"###,r###"pre324_1"###),
    (r###"daylightTint(vec3(.126,.168,.212),vec3(.153,.164,.191),vec3(.172,.132,.120))"###,r###"pre324_3"###),
    (r###"daylightTint(vec3(.76,.86,.94),vec3(.98,.73,.62),vec3(.99,.62,.42))"###,r###"pre324_4"###),
    (r###"daylightTint(vec3(.255,.55,.85),vec3(.38,.48,.70),vec3(.34,.40,.62))"###,r###"pre324_5"###),
    (r###"daylightTint(vec3(.98,1.01,1.02),vec3(.97,.91,.92),vec3(1.06,.86,.74))"###,r###"pre324_6"###),
    (r###"daylightTint(vec3(.665,.713,.786),vec3(.71,.66,.67),vec3(.82,.60,.50))"###,r###"pre324_7"###),
    (r###"daylightTint(vec3(.667,.56,.40),vec3(.80,.59,.35),vec3(.92,.49,.23))"###,r###"pre324_8"###)
];
const COLORS:[[[f32;3];3];9]=[
    [[0.51, 0.574, 0.668], [0.59, 0.51, 0.57], [0.674, 0.46, 0.365]],
    [[0.63, 0.55, 0.42], [0.79, 0.61, 0.40], [0.90, 0.48, 0.22]],
    [[0.74, 0.85, 1.0], [0.87, 0.77, 0.73], [1.0, 0.68, 0.48]],
    [[0.126, 0.168, 0.212], [0.153, 0.164, 0.191], [0.172, 0.132, 0.120]],
    [[0.76, 0.86, 0.94], [0.98, 0.73, 0.62], [0.99, 0.62, 0.42]],
    [[0.255, 0.55, 0.85], [0.38, 0.48, 0.70], [0.34, 0.40, 0.62]],
    [[0.98, 1.01, 1.02], [0.97, 0.91, 0.92], [1.06, 0.86, 0.74]],
    [[0.665, 0.713, 0.786], [0.71, 0.66, 0.67], [0.82, 0.60, 0.50]],
    [[0.667, 0.56, 0.40], [0.80, 0.59, 0.35], [0.92, 0.49, 0.23]]
];
pub(super) fn enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    cfg!(feature="room-dev") && *ON.get_or_init(|| std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() && std::env::var("OPENANI_QA_PRESHADER324").as_deref()==Ok("1"))
}
pub(super) fn inject(src:&str)->Option<String>{
    if !enabled() || src.matches("float morningWarmth(){").count()!=1 {return None;}
    let mut out=src.to_owned();let mut applied=0;
    for &(a,b) in PAIRS {
        let count=out.matches(a).count(); if count!=1 {eprintln!("PRE324 skip nonunique anchor {b} count={count}");continue;}
        out=out.replacen(a,b,1);applied+=1;
    }
    if applied==0{return None;} out=out.replacen("float morningWarmth(){",&format!("{UNIFORMS}\nfloat morningWarmth(){{"),1);
    eprintln!("PRE324 injected {applied} exact anchors");
    Some(out)
}
fn ss(a:f32,b:f32,x:f32)->f32{
    let t=((x-a)/(b-a)).clamp(0.,1.); t*t*(3.-2.*t)
}
fn scale(x:[f32;3],s:f32)->[f32;3]{x.map(|v|v*s)}
fn add(a:[f32;3],b:[f32;3])->[f32;3]{std::array::from_fn(|i|a[i]+b[i])}
fn mix(a:[f32;3],b:[f32;3],t:f32)->[f32;3]{std::array::from_fn(|i|a[i]*(1.-t)+b[i]*t)}
pub(super) fn packet(l:[f32;4],sky:f32,curtain:f32,ceiling:f32,z:[f32;4],strip:[f32;4],rain:f32)->[[f32;3];14]{
    let h=l[2];let am=ss(5.35,6.25,h)*(1.-ss(6.95,9.30,h));let pm=ss(15.7,18.25,h)*(1.-ss(19.15,20.35,h));
    let mut p=[[0.;3];14];
    for (i,&[noon,dawn,sunset]) in COLORS.iter().enumerate(){p[i]=mix(mix(noon,dawn,0.66*am),sunset,pm);}
    let sl=sky.clamp(0.,1.);
    let hs=sl*(1.-curtain).clamp(0.,1.);
    p[9]=add(scale([1.,0.90,0.77],0.324*z[0]+0.135*z[1]),scale([0.276,0.335,0.448],hs));
    p[10]=scale([0.326,0.234,0.150],z[2]);
    p[11]=scale([0.230,0.273,0.302],z[3]);
    let bs=sl*(1.-l[3]).clamp(0.,1.);
    p[12]=add(add(add(scale([0.305,0.249,0.186],ceiling),scale([0.076,0.045,0.024],l[1])),scale([0.193,0.258,0.365],bs)),scale([strip[0],strip[1],strip[2]],0.091));
    p[13]=mix([0.10,0.16,0.31],mix(p[2],[0.63,0.72,0.80],rain*0.65),sl);
    p
}
