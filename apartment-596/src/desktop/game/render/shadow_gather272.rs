
use super::{glow,HasContext};
pub(super) const EXT:&str="#extension GL_ARB_texture_gather : require\n";
pub(super) fn mode(gl:&glow::Context)->u8{
    #[cfg(feature="room-dev")]
    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() &&
       !gl.version().is_embedded && gl.supported_extensions().contains("GL_ARB_texture_gather"){
        return match std::env::var("OPENANI_QA_SHADOW_GATHER272").as_deref(){
            Ok("hall")=>1,Ok("local")=>2,Ok("both")=>3,_=>0,
        };
    }
    let _=gl;
    0
}
pub(super) fn inject(s:&str,mode:u8)->Option<String>{
    let hall=[(r####"    for(int y=-2;y<=2;++y){
        for(int x=-2;x<=2;++x){"####,r####"    ivec2 low272=ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.));
    ivec2 high272=low272+ivec2(int(tileSize)-1);
    ivec2 center272=center+low272;
    // The edge keeps the exact original clamped sample path.
    ivec2 atlas272=textureSize(occluders,0);
    bool gather272=atlas272.x==atlas272.y &&
        (atlas272.x==1024 || atlas272.x==2048 || atlas272.x==4096) &&
        all(greaterThanEqual(center272-ivec2(2),low272)) &&
        all(lessThanEqual(center272+ivec2(2),high272));
    float taps272[25];
    if(gather272){
        vec2 scale272=1./vec2(atlas272);
        vec4 g00=textureGather(occluders,vec2(center272+ivec2(-1,-1))*scale272);
        vec4 g10=textureGather(occluders,vec2(center272+ivec2(1,-1))*scale272);
        vec4 g20=textureGather(occluders,vec2(center272+ivec2(2,-1))*scale272);
        vec4 g01=textureGather(occluders,vec2(center272+ivec2(-1,1))*scale272);
        vec4 g11=textureGather(occluders,vec2(center272+ivec2(1,1))*scale272);
        vec4 g21=textureGather(occluders,vec2(center272+ivec2(2,1))*scale272);
        vec4 g02=textureGather(occluders,vec2(center272+ivec2(-1,2))*scale272);
        vec4 g12=textureGather(occluders,vec2(center272+ivec2(1,2))*scale272);
        vec4 g22=textureGather(occluders,vec2(center272+ivec2(2,2))*scale272);
        taps272[0]=g00.w;
        taps272[1]=g00.z;
        taps272[2]=g10.w;
        taps272[3]=g10.z;
        taps272[4]=g20.z;
        taps272[5]=g00.x;
        taps272[6]=g00.y;
        taps272[7]=g10.x;
        taps272[8]=g10.y;
        taps272[9]=g20.y;
        taps272[10]=g01.w;
        taps272[11]=g01.z;
        taps272[12]=g11.w;
        taps272[13]=g11.z;
        taps272[14]=g21.z;
        taps272[15]=g01.x;
        taps272[16]=g01.y;
        taps272[17]=g11.x;
        taps272[18]=g11.y;
        taps272[19]=g21.y;
        taps272[20]=g02.x;
        taps272[21]=g02.y;
        taps272[22]=g12.x;
        taps272[23]=g12.y;
        taps272[24]=g22.y;
    }
    for(int y=-2;y<=2;++y){
        for(int x=-2;x<=2;++x){"####),
        (r####"            float d=texelFetch(occluders,t+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;"####,r####"            float d=gather272?taps272[5*(y+2)+x+2]:texelFetch(occluders,t+ivec2(0,int(1280.*float(textureSize(occluders,0).x)/2048.)),0).r;"####)];
    let local=[(r####"    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){"####,r####"
    // The edge keeps the exact original clamped sample path.
    ivec2 atlas272=textureSize(occluders,0);
    bool gather272=atlas272.x==atlas272.y &&
        (atlas272.x==1024 || atlas272.x==2048 || atlas272.x==4096) &&
        all(greaterThanEqual(centre-ivec2(1),loTile)) &&
        all(lessThanEqual(centre+ivec2(1),hiTile));
    float taps272[9];
    if(gather272){
        vec2 scale272=1./vec2(atlas272);
        vec4 g00=textureGather(occluders,vec2(centre+ivec2(0,0))*scale272);
        vec4 g10=textureGather(occluders,vec2(centre+ivec2(1,0))*scale272);
        vec4 g01=textureGather(occluders,vec2(centre+ivec2(0,1))*scale272);
        vec4 g11=textureGather(occluders,vec2(centre+ivec2(1,1))*scale272);
        taps272[0]=g00.w;
        taps272[1]=g00.z;
        taps272[2]=g10.z;
        taps272[3]=g00.x;
        taps272[4]=g00.y;
        taps272[5]=g10.y;
        taps272[6]=g01.x;
        taps272[7]=g01.y;
        taps272[8]=g11.y;
    }
    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){"####),
        (r####"            float depth=texelFetch(occluders,clamp(centre+tap,loTile,hiTile),0).r;"####,r####"            float depth=gather272?taps272[3*y+x]:texelFetch(occluders,clamp(centre+tap,loTile,hiTile),0).r;"####)];
    let mut f=s.to_owned();
    for (bit,patch) in [(1,hall),(2,local)] {
        if mode&bit==0{continue;}
        for (a,b) in patch {
            if f.matches(a).count()!=1{return None;}
            f=f.replacen(a,b,1);
        }
    }
    Some(format!("{EXT}{f}"))
}
