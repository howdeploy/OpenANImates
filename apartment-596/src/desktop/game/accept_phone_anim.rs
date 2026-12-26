use super::*;
use std::{sync::{Mutex,OnceLock},time::Instant};
const N:usize=5;
struct Out{phase:usize,index:usize,pending:bool,start:Instant}
pub(super) fn view(ctx:&egui::Context, aspect:f32, room:&mut Room)->(Vec3,Mat4){
    let output=std::path::PathBuf::from(std::env::var_os("OPENANI_VISUAL_QA_OUT").unwrap());
    let mode=std::env::var("OPENANI_ACCEPT_ANIM").unwrap(); if std::env::var_os("OPENANI_ACCEPT_TVINPUT").is_some(){static CHECK:OnceLock<()>=OnceLock::new();CHECK.get_or_init(super::tv::qa_accept_input147);}
    let side=if std::env::var("OPENANI_ACCEPT_HAND").as_deref()==Ok("right"){HandSide::Right}else{HandSide::Left};
    let subset=std::env::var("OPENANI_QA_PHONE_SWEEP150").unwrap_or_default();
    let moves: &[&str]=match subset.as_str(){
        "bed-a"=>&["raise","return"], "bed-b"=>&["landscape","roll"],
        "standing"=>&["take","place"], "1"=>&["raise","return","landscape","roll","take","place"],
        _=>&[],
    };
    let sweep=!moves.is_empty();
    let identity=|i:usize| if sweep {(moves[(i/N/2).min(moves.len()-1)],if i/N%2==0{HandSide::Left}else{HandSide::Right},i%N)}
                            else {(mode.as_str(),side,i)};
    static RUN:OnceLock<Mutex<Out>>=OnceLock::new();
    let mut out=RUN.get_or_init(||{
       if std::env::var_os("OPENANI_ACCEPT_HUD_NARROW").is_some(){
           ctx.send_viewport_cmd(Cmd::InnerSize(egui::vec2(330.,630.)));
           ctx.set_zoom_factor(1.35);
       }
       Mutex::new(Out{phase:0,index:0,pending:false,start:Instant::now()})
    }).lock().unwrap();
    if out.pending {
        if let Some(img)=ctx.input(|i|i.events.iter().find_map(|ev|if let egui::Event::Screenshot{image,..}=ev{Some(image.clone())}else{None})){
            let px=img.pixels.iter().flat_map(|x|x.to_array()).collect::<Vec<_>>();
            let (move_,hand,i)=identity(out.index);
            let path=if sweep {
                let side=if hand==HandSide::Left{"left"}else{"right"};
                format!("{side}-{move_}-{:03}.png",i*25)
            } else { format!("{:03}-{move_}.png",i*25) };
            image::save_buffer(output.join(path),&px,img.size[0] as u32,img.size[1] as u32,image::ColorType::Rgba8).unwrap();
            out.index+=1;out.pending=false;out.phase=0;
        }
    }
    if out.index>=if sweep {N*2*moves.len()}else{N} {ctx.send_viewport_cmd(Cmd::Close);return (room.eye,Mat4::IDENTITY);}
    let (mode,side,n)=identity(out.index);
    let side_name=if side==HandSide::Left{"left"} else {"right"};
    let mut rig=Room::default();
    rig.seat=Some(Object::Bed);rig.on_bed=true;rig.hips=PILLOW_HIPS;rig.recline=1.;rig.sitting=1.;
    let pose=std::env::var("OPENANI_ACCEPT_POSE").ok().and_then(|s|s.parse::<f32>().ok()).unwrap_or(1.);
    rig.bed_turn=pose;rig.bed_goal=pose;rig.covered=true;rig.duvet=1.;
    rig.yaw=-0.18-1.24*(pose*std::f32::consts::FRAC_PI_2).sin();rig.pitch=-0.31;
    rig.eye=rig.bed_eye();rig.phone.held=true;rig.phone.hand=side;rig.open_phone();
    let precision=32;let dt=0.0025;
    if mode=="take" || mode=="place"{
       rig=Room::default();rig.time=crate::profile::RoomTime::Night;
       rig.phone.held=mode=="place";rig.phone.hand=side;
       let at=phone::SPOTS[0].1+if rig.phone.held{Vec3::Y*(0.087-phone::BASE)}else{Vec3::ZERO};
       let obj=if rig.phone.held{Object::Desk}else{Object::Phone};
       let action=if rig.phone.held{Action::SetPhone}else{Action::TakePhone};
       let mut hit=false;
       for offset in [vec3(0.,0.73,0.68),vec3(-0.25,0.74,0.49),vec3(0.28,0.70,0.44),vec3(-0.18,0.60,0.39)]{
          rig.eye=at+offset;let v=(at-rig.eye).normalize();rig.yaw=(-v.x).atan2(-v.z);rig.pitch=v.y.asin();
          if rig.walkable(rig.eye)&&rig.target()==Some(obj)&&rig.available(obj).contains(&action){hit=true;break;}
       }
       assert!(hit,"desk physical ray / place action unavailable");
       rig.act(obj,actions::Step::plain(action),rig.settings.gesture);
       assert!(rig.motion.as_ref().is_some_and(|m|m.action==action));
       if mode=="take"{rig.phone.hand=side;}
    }
    let seconds=match mode{"raise"|"landscape"=>0.32,"take"|"place"=>rig.motion.as_ref().unwrap().duration,"return"=>0.25,"roll"=>((pose-(-2.)).abs()/1.28_f32).max(0.1),_=>panic!("mode")};
    let desk=mode=="take"||mode=="place";let dur=if mode=="roll"||mode=="return"||desk{seconds}else{precision as f32*dt*4.};
    if mode!="raise"&&!desk{for _ in 0..(precision*4+4){rig.phone.tick(true,false,dt);rig.bed_update(dt);}}
    if mode=="roll"{rig.bed_goal=-2.;rig.covered=false;}
    if mode=="return"{rig.pointer=control::Mode::Look;}
    for _ in 0..(n*precision){
        let step=dur/(precision*4) as f32;
        if desk{rig.tick(step);continue;} rig.bed_update(step);
        rig.phone.tick(mode!="return",mode=="landscape",step);
        rig.clock+=step;
    }
    // Float summation at exact nominal completion is allowed one final epsilon.
    if desk&&n==4{for _ in 0..15{rig.tick(0.0025);}assert_eq!(rig.phone.held,mode=="take","standing transition committed");} if !desk&&n==4{rig.phone.tick(mode!="return",mode=="landscape",1e-5);}
    room.seat=rig.seat;room.on_bed=rig.on_bed;room.hips=rig.hips;room.recline=rig.recline;room.sitting=rig.sitting;
    room.bed_turn=rig.bed_turn;room.bed_goal=rig.bed_goal;room.covered=rig.covered;room.duvet=rig.duvet;
    room.eye=rig.eye;room.yaw=rig.yaw;room.pitch=rig.pitch;room.clock=rig.clock;
    room.motion=rig.motion;room.phone.held=rig.phone.held;room.phone.hand=rig.phone.hand;room.phone.focus=rig.phone.focus;room.phone.turn=rig.phone.turn;
    room.phone.zoom_ease147=rig.phone.zoom_ease147;
    if std::env::var_os("OPENANI_ACCEPT_HUD").is_some(){
  room.show_interaction_hints=std::env::var_os("OPENANI_ACCEPT_HUD_HIDE").is_none();
  room.show_interaction_keys=true;room.show_crosshair=false;room.pitch=0.50;
}
room.pointer=rig.pointer;room.time=crate::profile::RoomTime::Night;room.home.lights=[false;4];room.ceiling=false;
    let z=room.settings.fov_degrees.to_radians();
    let fov=room.phone.fov(z,aspect,room.bed_phone147());
    let model150=room.phone_pose().0;
    let oblique=std::env::var("OPENANI_QA_PHONE_OBLIQUE150").as_deref()==Ok("1");
    let eye150=if oblique {room.eye+model150.x_axis.truncate()*(room.phone.hand.sign()*0.135)-model150.z_axis.truncate()*0.032}else{room.eye};
    let view150=if oblique {Mat4::look_at_rh(eye150,model150.w_axis.truncate(),room.rotation()*Vec3::Y)}else{Mat4::from_rotation_translation(room.rotation(),room.eye).inverse()};
    let matrix=Mat4::perspective_rh_gl(fov,aspect,0.035,96.)*view150;
    let rect=ctx.screen_rect();let (model,grip,lift)=room.phone_pose();
    let project=|x:f32,z:f32|{
        let p=matrix*model.transform_point3(vec3(x,0.0053,z)).extend(1.);
        let q=p.truncate()/p.w;
        [rect.center().x+q.x*0.5*rect.width(),rect.center().y-q.y*0.5*rect.height()]
    };
    let h=0.1344*9./32.;let w=0.1344/2.;
    let true_px=[project(-h,-w),project(-h,w),project(h,-w),project(h,w),project(0.,0.)];
    let panel=room.phone_panel147(rect,room.phone.turn>=1.);
    let uv=true_px.map(|p|{let q=phone::uv(panel,egui::pos2(p[0],p[1]));[q.x,q.y]});
    assert!(true_px.iter().flatten().all(|v|v.is_finite()),"non-finite physical point");
    if !out.pending && out.start.elapsed().as_secs_f32()>3. && out.phase>=2 {
        let n=n*25;
        let mut trace=std::fs::OpenOptions::new().create(true).append(true).open(std::env::var_os("OPENANI_ACCEPT_TRACE").map(std::path::PathBuf::from).unwrap_or_else(||output.join("phone-anim.jsonl"))).unwrap();
        use std::io::Write;
        writeln!(trace,"{}",serde_json::json!({"mode":mode,"hand":side_name,"percent":n,"seconds":dur*n as f32/100.,"viewport":[rect.width(),rect.height()],"focus":room.phone.focus,"turn":room.phone.turn,"bed":room.bed_turn,"duvet":room.duvet,"pose":pose,"phone_center_m":model.w_axis.to_array(),"glass_px":true_px,"actual_uv":uv,"grip":grip,"lift":lift,"held":room.phone.held,"geometry":contact(room,model,grip,lift),"hud_active":room.phone.focus>=1. && !(room.phone.turn>0. && room.phone.turn<1.)})).unwrap();
        if !sweep || (n==0 || n==50 || n==100) {
            ctx.send_viewport_cmd(Cmd::Screenshot(egui::UserData::default()));out.pending=true;
        } else {out.index+=1;out.phase=0;}
    }
    out.phase+=1;ctx.request_repaint();
    (eye150,matrix)
}
type Tri=[Vec3;3];
struct Geo{hand:Vec<(u8,Tri)>,case:Vec<Tri>,glass:Vec<Tri>,bed:Vec<([interior::Vertex;3],bool)>}
fn p(v:interior::Vertex)->Vec3{vec3(v[0],v[1],v[2])}
fn ss(a:f32,b:f32,x:f32)->f32{smooth(((x-a)/(b-a)).clamp(0.,1.))}
fn geom()->&'static Geo{
 static GEO:OnceLock<Geo>=OnceLock::new();GEO.get_or_init(||{
    let path=std::path::PathBuf::from(std::env::var_os("OPENANIMATES_ROOM_DIR").unwrap());
    let scene=interior::Scene::load(&std::fs::read(path.join("assets/studio.glb")).unwrap(),&std::fs::read(path.join("furniture.json")).unwrap()).unwrap();
    let mut g=Geo{hand:vec![],case:vec![],glass:vec![],bed:vec![]};
    let mut from=0;
    for section in &scene.sections{
       let to=section.end as usize;
       if section.variants & furniture::choices(&Room::default().decor_settings())!=0{
          for ids in scene.indices[from..to].chunks_exact(3){
             let a:[interior::Vertex;3]=[scene.vertices[ids[0] as usize],scene.vertices[ids[1] as usize],scene.vertices[ids[2] as usize]];
             let part=a[0][12] as i32;let kind=a[0][11] as i32;
             if part==94{if kind==63{g.glass.push(a.map(p))}else{g.case.push(a.map(p))}}
             if part==92{let cloth=kind==4 || (kind==3 && a[0][10]<0.81)||kind==0;g.bed.push((a,cloth));}
          }
       }
       from=to;
    }
    for ids in scene.indices[scene.body_start as usize..scene.water_start as usize].chunks_exact(3){
       let a=[scene.vertices[ids[0] as usize],scene.vertices[ids[1] as usize],scene.vertices[ids[2] as usize]];
       let i=a[0][12] as u8;if i==53 || i==54 || i==phone_hand150::PART {g.hand.push((i,a.map(p)));}
    }
    assert!(!g.hand.is_empty()&&!g.case.is_empty()&&g.glass.len()==2&&!g.bed.is_empty(),
       "missing contact buffers: hand={} case={} glass={} bed={}",g.hand.len(),g.case.len(),g.glass.len(),g.bed.len());g
 })
}
fn bounds(a:Tri)->(Vec3,Vec3){(a[0].min(a[1]).min(a[2]),a[0].max(a[1]).max(a[2]))}
fn overlaps(a:(Vec3,Vec3),b:(Vec3,Vec3))->bool{a.0.cmple(b.1).all() && b.0.cmple(a.1).all()}
fn edge_hit(o:Vec3,q:Vec3,t:Tri)->bool{
 let d=q-o;let a=t[1]-t[0];let b=t[2]-t[0];
 let h=d.cross(b);let det=a.dot(h);if det.abs()<1e-11{return false;}
 let s=o-t[0];let v=s.cross(a);let u=s.dot(h)/det;let w=d.dot(v)/det;let k=b.dot(v)/det;
 u>=0. && w>=0. && u+w<=1. && k>0.00001 && k<0.99999
}
fn intersects(a:Tri,b:Tri)->bool{
 overlaps(bounds(a),bounds(b))&&(0..3).any(|n|edge_hit(a[n],a[(n+1)%3],b)||edge_hit(b[n],b[(n+1)%3],a))
}
fn textile(mut q:Vec3,angle:f32,cover:f32,bob:f32)->Vec3{
 let x=q.x+2.50-0.052*angle.sin();let across=(-x*x*12.).exp()*ss(-2.87,-2.65,q.x);
 let chest=ss(-0.44,0.40,q.z)*(1.-ss(0.68,1.16,q.z));let knees=0.080*(-13.*(q.z+0.02).powi(2)).exp();
 let folds=0.009*(38.*x+q.z*6.).sin()+0.005*(21.*q.z-17.*x).cos();let hem=1.-ss(0.92,1.22,q.z);
 let height=across*hem*(0.100+0.125*chest+knees+folds+0.004*bob*chest);
 let pull=smooth(cover);let center=1.-ss(0.19,0.52,(q.x+2.50).abs());let neck=ss(0.38,1.12,q.z)*(1.-ss(1.18,1.48,q.z));
 q.z-=pull*center*neck*0.106;q.y+=pull*height+0.030*center*(3.14159*pull).sin()*neck;q
}
fn contact(room:&Room, model:Mat4, grip:f32, lift:f32)->serde_json::Value{
 let g=geom();
 if grip<0.002{return serde_json::json!({"visible_hand":false});} let closeup=smooth(room.phone.focus); let edge=1.-smooth((lift/0.23).min(1.)); let offset=vec3(0.038,0.047,0.003)*edge+vec3(0.082,0.078,0.024)*(1.-grip);
 let deform=|x:Vec3,i:u8|{
    if i==phone_hand150::PART {let mut q=x+offset;q.x*=room.phone.hand.sign();return q;}
    let mut q=x*vec3(1.22,0.71,1.)+Vec3::Z*0.017;
    if i==54{let t=1.-ss(0.012,0.051,x.z);q.x+=(0.011+0.021*closeup)*t;q.z+=0.011*t;}
    else{q.x-=(0.003+0.012*closeup+0.001*(1.-ss(0.008,0.10,closeup))*ss(0.000,0.004,q.y))*ss(0.010,0.022,-x.x);}
    let mut n=q;
    if i==54{
       let hinge=ss(0.033,0.075,q.z);let sx=0.33+0.10*hinge;
       n.x=0.042+(q.x-0.042)*sx;n.y=0.001+(q.y-0.001)*0.48;n.z=q.z+0.007-0.009*hinge;
    }else{
       let tier=ss(0.009,0.065,q.z);let tip=ss(0.023,0.047,-q.x);let pinky=(-((q.z-0.063)/0.010).powi(2)).exp();let reach=0.53-0.29*tier+0.11*pinky;
       n.x+=(-q.x-0.032).max(0.)*(1.-reach);n.y-=tip*(0.011+0.002*tier+0.002*pinky);n.z+=tip*(0.003-0.006*tier);
       let wrist=ss(0.052,0.126,q.z);let web=ss(0.021,0.075,q.z);n.x-=(q.x-0.048).max(0.)*0.42*web;n.x=0.047+(n.x-0.047)*(1.-0.56*wrist);n.x-=0.005*(std::f32::consts::PI*wrist).sin()*ss(0.051,0.074,q.x);n.y=-0.016+(n.y+0.016)*(1.-0.16*wrist);n.z-=0.026*wrist;
    }
    q=q.lerp(n,ss(0.20,0.90,grip));q+=offset;q.x*=room.phone.hand.sign();q
 };
 let has_mesh=g.hand.iter().any(|(i,_)|*i==phone_hand150::PART);let hand:Vec<_>=g.hand.iter().filter(|(i,_)|(*i==phone_hand150::PART)==has_mesh).map(|&(i,a)|(i,a.map(|q|deform(q,i)))).collect();
 let glass_hand=hand.iter().filter(|(_,a)|g.glass.iter().any(|&b|intersects(*a,b))).count();
 let rail_hand=hand.iter().filter(|(_,a)|g.case.iter().any(|&b|intersects(*a,b))).count();
 let aperture_front=hand.iter().flat_map(|(_,tri)|tri).filter(|p|p.x.abs()<0.0378&&p.z.abs()<0.0672&&p.y>0.0053).map(|p|p.y-0.0053).fold(0.0_f32,f32::max);
 let all_world=hand.iter().map(|(_,a)|a.map(|v|model.transform_point3(v))).collect::<Vec<_>>();
 let wrist=hand.iter().enumerate().filter_map(|(i,(_,t))|t.iter().any(|v|v.z>0.085).then_some(all_world[i])).collect::<Vec<_>>();
 let world_case=g.case.iter().map(|a|a.map(|v|model.transform_point3(v))).collect::<Vec<_>>();
 let wbb=all_world.iter().chain(&world_case).fold((Vec3::splat(1e6),Vec3::splat(-1e6)),|(lo,hi), &a|{let (l,h)=bounds(a);(lo.min(l),hi.max(h))});
 let mut counts=[[0usize;3];2];let mut local=0;
 for &(a,iscloth) in &g.bed{
   let b=if iscloth {a.map(|v|textile(p(v),room.bed_turn*std::f32::consts::FRAC_PI_2,room.duvet,room.clock.sin()))}else{a.map(p)};
   if !overlaps(wbb,bounds(b)){continue;}local+=1;
   let slot=if iscloth{0}else{1};
   if all_world.iter().any(|a|intersects(*a,b)){counts[slot][0]+=1;}
   if wrist.iter().any(|a|intersects(*a,b)){counts[slot][1]+=1;}
   if world_case.iter().any(|a|intersects(*a,b)){counts[slot][2]+=1;}
 }
 serde_json::json!({"hand_tri":hand.len(),"case_tri":g.case.len(),"glass_intruding_hand_tri":glass_hand,"case_intersecting_hand_tri":rail_hand,"aperture_hand_front_max_m":aperture_front,"bed_tri":g.bed.len(),"nearby_bed_tri":local,"cloth_surface_intersections_hand_wrist_case":counts[0],"nondeforming_bed_surface_intersections_hand_wrist_case":counts[1]})
}
impl Room {
  pub(super) fn qa_accept_input_seed147(&mut self,hand:HandSide,zoom:bool){
    self.seat=Some(Object::Bed);self.on_bed=true;self.hips=PILLOW_HIPS;self.recline=1.;self.sitting=1.;self.bed_turn=1.;self.bed_goal=1.;self.duvet=1.;self.covered=true;
    self.yaw=-1.42;self.pitch=-0.31;self.eye=self.bed_eye();
    self.phone.held=true;self.phone.hand=hand;self.open_phone();self.phone.video.visible=true;self.phone.zoom=zoom;
    for _ in 0..64{self.phone.tick(true,true,1./60.);}
 }
}