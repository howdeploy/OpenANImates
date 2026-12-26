//! One depth atlas for both windows, pendant and articulated task light.
//! Only the opaque room is cached. Camera motion, fan blades, water, the
//! resident and held props must never invalidate a stationary room.
use super::{surface_gl::{RoomAtlas,Shadow}, Frame, Mat4, Mesh, Vec3, vec3, UniformCache};
use eframe::glow::{self, HasContext};
use std::time::{Duration, Instant};
use super::shadow_rect372 as rect372;


// Private exact static-depth union proof. Never sampled by main renderer.
pub(super) fn door_union381_active()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||{
        if std::env::var("OPENANI_QA_DOOR_UNION381").as_deref()!=Ok("verify"){return false;}
        if !cfg!(all(target_os="windows",feature="room-dev")) || !super::super::super::small346()
            || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none(){return false;}
        const REQUIRED:&[(&str,&str)]=&[
            ("OPENANI_QA_DOOR_FREEZE380","1"),("OPENANI_QA_ROUTE115","1"),("OPENANI_QA_ROUTE_PASSIVE360","1"),
            ("OPENANI_QA_TOOLWINDOW362","1"),("OPENANI_QA_NO_ACTIVATE154","1"),
            ("OPENANI_QA_SMALL346","1"),("OPENANI_REGRESS_FULL_SIZE272","1920x1080"),
            ("OPENANI_LARGE_DEPTH","1"),("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),
            ("OPENANI_ROOM_DEPTH_PREPASS","audited271"),("OPENANIMATES_ROOM_MSAA","2"),
        ];
        const OPTIONAL:&[&str]=&[
            "OPENANI_QA_DOOR_UNION381","OPENANI_QA_DOOR_SHADOW378","OPENANI_QA_DOOR_SLOW380",
            "OPENANI_QA_ROUTE_HEAVY281","OPENANI_QA_ROUTE_HOLD281_SECS","OPENANI_QA_AVATAR_REUSE271",
            "OPENANI_VISUAL_QA_OUT","OPENANI_QA_HOUR101","OPENANI_TEST_MATRIX",
            "OPENANI_QA_COLD_LINK327","OPENANI_QA_PERF","OPENANI_QA_GPU_PHASES277",
            "OPENANI_QA_CAPTURE_SECONDS280","OPENANI_SOFA_CAMERA","OPENANI_QA_HALL_CURTAIN",
            "OPENANI_QA_BEDROOM_CURTAIN","OPENANI_QA_BATHLIGHT192","OPENANI_PERF_CANDIDATE329",
            "OPENANI_QA_COMPACT347","OPENANI_QA_COMPACT349","OPENANIMATES_ROOM_DIR",
            "OPENANIMATES_OPAQUE_ROOM","OPENANIMATES_START_IN_ROOM","OPENANIMATES_PROFILE",
            "OPENANI_ROOM_TEXTURE_QUALITY"
        ];
        for &(k,v) in REQUIRED{if std::env::var(k).as_deref()!=Ok(v){eprintln!("DOOR_UNION381 rejected flag {k}");return false;}}
        for (k,_) in std::env::vars_os(){
            let k=k.to_string_lossy().to_ascii_uppercase();
            if k.starts_with("OPENANI")&&!OPTIONAL.contains(&k.as_str())&&!REQUIRED.iter().any(|&(n,_)|n==k){
                eprintln!("DOOR_UNION381 rejected incompatible {k}");return false;
            }
        }
        eprintln!("DOOR_UNION381 flags exact=true stock_only=true");
        true
    })
}
pub(super) struct DoorPartition381 { ranges:Vec<(i32,i32)>,count:[u32;2] }
impl DoorPartition381{
    pub(super) fn certify(scene:&super::interior::Scene)->Option<Self>{
        if !door_union381_active() || !scene.exact_static280{return None;}
        let n=usize::try_from(scene.opaque).ok()?;
        if n%3!=0 || scene.sections.last().is_none_or(|s|s.end as usize!=n){return None;}
        let mut ranges:Vec<(i32,i32)>=Vec::new();let mut count=[0u32;2];let mut at=0usize;
        for sec in &scene.sections{
            let end=usize::try_from(sec.end).ok()?;
            if end<at || end>n || (end-at)%3!=0{return None;}
            for (j,tri) in scene.indices.get(at..end)?.chunks_exact(3).enumerate(){
                let vv=[scene.vertices.get(tri[0] as usize)?,scene.vertices.get(tri[1] as usize)?,scene.vertices.get(tri[2] as usize)?];
                if vv.iter().any(|v|!v[12].is_finite()||v[12].abs()>65535.){return None;}
                let t=vv.map(|v|(v[12]+0.5) as i32);
                if t.iter().any(|x|matches!(*x,68|69)){
                    if t[0]!=t[1] || t[0]!=t[2] || !matches!(t[0],68|69) ||
                        vv.iter().any(|v|v[12]!=t[0] as f32) || sec.piece.is_some() || sec.panorama{return None;}
                    let lo=i32::try_from(at+j*3).ok()?;let hi=lo+3;
                    if let Some((_,finish))=ranges.last_mut().filter(|(_,finish)|*finish==lo){*finish=hi;}
                    else{ranges.push((lo,hi));}
                    count[(t[0]-68) as usize]+=3;
                }
            }
            at=end;
        }
        if at!=n || count.contains(&0) || ranges.len()>16{return None;}
        eprintln!("DOOR_UNION381 cert ranges={ranges:?} indices={count:?} opaque={n} exact=true");
        Some(Self{ranges,count})
    }
    // Intersect the actual original issued ranges, including any section
    // frustum/variant/cast tests already made by draw_opaque. Never issue a
    // door not actually selected by stock. Stock instancing stays stock.
    pub(super) unsafe fn issue(&self,gl:&glow::Context,lo:i32,hi:i32,count:i32,mode:u8,
                               stats:&std::cell::Cell<(u32,u32,bool)>){
        let overlap=self.ranges.iter().any(|&(a,b)|a<hi&&b>lo);
        if hi<=lo || lo%3!=0 || hi%3!=0 || count<=0 || !matches!(mode,1|2) || overlap&&count!=1{
            let (d,n,_)=stats.get();stats.set((d,n,true));return;
        }
        let draw=|a:i32,b:i32|{
            if b<=a{return;}
            if count==1{gl.draw_elements(glow::TRIANGLES,b-a,glow::UNSIGNED_INT,a*4);}
            else{gl.draw_elements_instanced(glow::TRIANGLES,b-a,glow::UNSIGNED_INT,a*4,count);}
            let(d,n,bad)=stats.get();stats.set((d.saturating_add(1),n.saturating_add((b-a) as u32*(count as u32)),bad));
        };
        let mut cursor=lo;
        for &(a,b) in &self.ranges{
            let x=a.max(lo);let y=b.min(hi);
            if x>=y{continue;}
            if mode==1{draw(cursor,x);}else{draw(x,y);}
            cursor=y;
        }
        if mode==1{draw(cursor,hi);}
    }
}
const BASE_SIZE: i32 = 2048;
// Keep in sync with shadowTile in room.frag.
const TILES: [(i32,i32,i32); 4] = [(1280,0,768),(0,0,1280),(1280,768,768),(0,1280,768)];

#[derive(Clone,PartialEq)]
struct Casters {
    variants: u32,
    enabled: [bool;4],
    slope: [f32;2],
    joints: [f32;3],
    desk_rig: [f32;4],
    wardrobe_motion: [f32;4],
    drawers: [f32;4],
    lounge: [f32;4],
    opponent: [f32;4],
    worn_throws: [bool;2],
    dining: [f32;4],
    kitchen:[f32;19],
    cabinets:[f32;5],
    meals:[[f32;4];16],
    door: [f32;2],
    shade: Mat4,
    cup: Option<Mat4>,
    remote: Option<Mat4>,
    accessories: [Mat4;3],
    hinges: [f32;2],
    games: [Mat4;3],
    chess: (Mat4,super::super::chess::Pieces),
    books: [Mat4;2],
}

impl Casters {
    fn new(frame: &Frame) -> Self {
        let p=&frame.pose;
        let l=&frame.light;
        let bedroom=frame.visible_wings & super::interior::BEDROOM!=0;
        let hall=l.sources[0]>0.015 && l.hall_curtain<0.992 && frame.visible_wings & super::interior::LIVING!=0;
        Self {
            variants:p.variants,
            desk_rig:if bedroom {frame.desk_rig141}else{[0.;4]},
            enabled:[bedroom && l.sources[0]>0.015 && l.sources[3]<0.991, bedroom && l.ceiling>0.01, bedroom && l.sources[1]>0.01,hall],
            // The analytic drape aperture changes every frame without re-baking the room.
            slope:l.slope, joints:[p.joints[0],p.joints[2],p.joints[3]], wardrobe_motion:p.wardrobe_motion, drawers:p.drawers, lounge:p.lounge,
            opponent:p.opponent, door:[p.home[0],p.home[1]], shade:l.desk_lamp, cup:(!frame.carried[0]).then_some(p.cup),
            worn_throws:[0.,1.].map(|i|if i==p.home[3] {p.home[2]>0.} else {p.guest_drape[0][3]>0.}),
            dining:if hall {p.dining} else {[0.;4]},
            kitchen:if hall {[p.fridge_doors[0],p.fridge_doors[1],p.kitchen_cook[2],p.kitchen_cook[3],p.galley[1][3],p.galley[5][2],p.fry[3],p.galley[0][0],p.galley[0][1],p.galley[0][2],p.galley[0][3],p.galley[1][0],p.galley[4][3],p.appliance[0][1],(p.appliance[0][2]*4.).floor(),p.appliance[1][0],p.appliance[2][0],p.microwave[0],p.microwave_food]} else {[0.;19]},
            cabinets:if hall {p.cabinet_doors} else {[0.;5]},
            meals:if hall {p.loose_meals}else{[[0.;4];16]},
            remote:(!frame.carried[1]).then_some(p.remote), accessories:p.accessories,
            hinges:[p.pack_fold,p.smoking[2]],
            games:p.games, books:p.books, chess:(p.chess.lid,p.chess.pieces.clone()),
        }
    }

    fn views(&self) -> [Mat4;4] {
        // Shear the sun's parallel rays onto the actual opening. This keeps
        // the 768 texels on the light shaft instead of the full 6 m shell.
        let [rise,drift]=self.slope;
        let window=Mat4::from_cols_array(&[
            -drift,rise,1./3.,0.,
            0.,1.,0.,0.,
            1.,0.,0.,0.,
            1.6-2.73*drift,2.73*rise-1.64,2.73/3.-1.,1.,
        ]);
        let ceiling=Mat4::perspective_rh_gl(2.*1.72_f32.atan(),1.,0.105,3.8)*
            Mat4::look_at_rh(vec3(0.,2.632,0.),Vec3::ZERO,-Vec3::Z);
        let bulb=self.shade.w_axis.truncate();
        let lamp=Mat4::perspective_rh_gl(2.*1.65_f32.atan(),1.,0.039,1.8)*
            Mat4::look_at_rh(bulb,bulb-self.shade.y_axis.truncate(),-self.shade.z_axis.truncate());
        let dx=0.26-drift;
        let hall=Mat4::from_cols_array(&[
            1./2.3,0.,0.,0.,
            0.,1./1.30,0.,0.,
            -dx/2.3,-rise/1.30,-1./3.6,0.,
            (9.74*dx-1.23)/2.3,(9.74*rise-1.44)/1.30,9.74/3.6-1.,1.,
        ]);
        [window,ceiling,lamp,hall]
    }
}

// Diagnostic only: raw exact GLB metadata, padded 5 cm. Runtime matrices and
// swept old/current door positions; hypothetical mask, not permission to omit geometry.
fn door_shadow378_candidate(old:&Casters,key:&Casters,dirty:[bool;4])->Option<[bool;4]>{
    if old.door==key.door || old.door.into_iter().chain(key.door).any(|v|!v.is_finite() || !(0. ..=1.).contains(&v)){return None;}
    let mut other=key.clone();
    other.door=old.door;
    other.enabled=old.enabled;
    if &other!=old{return None;}
    let now=key.views();let before=old.views();
    let mut proposed=dirty;
    // Both endpoints conservative AABB clips. No midpoint omission: every rendered
    // intermediate frame receives its own old/current proof.
    for i in 0..4{
        if !dirty[i] || !old.enabled[i] || !key.enabled[i] || now[i]!=before[i]{continue;}
        let mut affected=false;
        for door in 0..2{
            if old.door[door]==key.door[door]{continue;}
            let (mut lo,mut hi)=if door==0{
                (vec3(-0.59351,0.01349,2.95499),vec3(0.53151,2.20901,3.04501))
            }else{
                (vec3(3.95499,0.00499,4.92849),vec3(4.05601,2.20901,6.05351))
            };
            let v0=if door==0{vec3(-0.98*old.door[door],0.,0.)}else{vec3(0.,0.,0.98*old.door[door])};
            let v1=if door==0{vec3(-0.98*key.door[door],0.,0.)}else{vec3(0.,0.,0.98*key.door[door])};
            lo+=v0.min(v1)-Vec3::splat(0.05);
            hi+=v0.max(v1)+Vec3::splat(0.05);
            affected|=super::portal_visible(now[i],(lo+hi)*0.5,(hi-lo)*0.5);
        }
        if !affected{proposed[i]=false;}
    }
    Some(proposed)
}
fn door_shadow378_probe()->bool{
    cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_QA_DOOR_SHADOW378").as_deref()==Ok("telemetry")
}

// All stock non-door caster fields compared bitwise, including signed zero.
// Private full oracle is required even if stock Casters misses some dependency.
fn door_key381(k:&Casters)->Option<Vec<u32>>{
    let mut out=vec![k.variants];
    out.extend(k.enabled.map(u32::from));out.extend(k.worn_throws.map(u32::from));
    fn floats(out:&mut Vec<u32>,v:impl IntoIterator<Item=f32>)->Option<()>{
        for f in v{if !f.is_finite(){return None;}out.push(f.to_bits());}Some(())
    }
    for v in [&k.slope[..],&k.joints,&k.desk_rig,&k.wardrobe_motion,&k.drawers,&k.lounge,&k.opponent,
              &k.dining,&k.kitchen,&k.cabinets,&k.hinges,&k.chess.1.data]{
        floats(&mut out,v.iter().copied())?;
    }
    for row in k.meals{floats(&mut out,row)?;}
    for m in std::iter::once(k.shade).chain(k.accessories).chain(k.games).chain(k.books)
         .chain(std::iter::once(k.chess.0)).chain(k.views()){
        floats(&mut out,m.to_cols_array())?;
    }
    for m in [k.cup,k.remote]{out.push(u32::from(m.is_some()));if let Some(m)=m{floats(&mut out,m.to_cols_array())?;}}
    for (a,b) in k.chess.1.batches{out.push(a as u32);out.push(b as u32);}
    Some(out)
}
struct DoorUnion381{
    base:Shadow,work:Shadow,key:Vec<u32>,valid:[bool;4],static_stats:[(u32,u32);4],samples:[u32;4],
}
impl DoorUnion381{
    unsafe fn new(gl:&glow::Context,key:Vec<u32>)->Result<Self,String>{
        let save=rect372::Save::new(gl);
        let res=(||{
            if gl.get_parameter_buffer(glow::PIXEL_UNPACK_BUFFER_BINDING).is_some(){return Err("unexpected pixel unpack buffer".into());}
            let base=Shadow::sized(gl,[2048;2])?;
            let work=match Shadow::sized(gl,[2048;2]){Ok(w)=>w,Err(e)=>{rect372::release(gl,base);return Err(e);}};
            Ok(Self{base,work,key,valid:[false;4],static_stats:[(0,0);4],samples:[0;4]})
        })();
        save.restore(gl);res
    }
    unsafe fn destroy(self,gl:&glow::Context){rect372::release(gl,self.base);rect372::release(gl,self.work);}
    unsafe fn proof(&mut self,gl:&glow::Context,atlas:&Shadow,mesh:&Mesh,i:usize,key:Vec<u32>,
                    door:[f32;2],mut draw:impl FnMut())->Result<(),String>{
        if self.samples[i]>=6{return Ok(());}
        if self.key!=key{self.key=key;self.valid=[false;4];}
        let (x,y,n)=TILES[i];
        let save=rect372::Save::new(gl);
        let result=(||{
            let need=|ok,why:&str|if ok{Ok(())}else{Err(why.to_string())};
            let mut view=[0;4];let mut scissor=[0;4];
            let expected_program=gl.get_parameter_program(glow::CURRENT_PROGRAM);let expected_vao=gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING);
            let mut depth_range=[0f32;2];gl.get_parameter_f32_slice(glow::DEPTH_RANGE,&mut depth_range);
            gl.get_parameter_i32_slice(glow::VIEWPORT,&mut view);gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut scissor);
            need(depth_range==[0.,1.] && expected_program.is_some() && expected_vao.is_some() && view==[x,y,n,n] && scissor==view && gl.is_enabled(glow::SCISSOR_TEST)&&
                gl.is_enabled(glow::DEPTH_TEST)&&gl.is_enabled(glow::POLYGON_OFFSET_FILL)&&
                gl.get_parameter_bool_array::<1>(glow::DEPTH_WRITEMASK)[0]&&
                gl.get_parameter_i32(glow::DEPTH_FUNC)==glow::LEQUAL as i32&&
                gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING)==Some(atlas.fbo)&&
                gl.get_parameter_f32(glow::POLYGON_OFFSET_FACTOR).to_bits()==1.45f32.to_bits()&&
                gl.get_parameter_f32(glow::POLYGON_OFFSET_UNITS).to_bits()==3.0f32.to_bits()&&
                gl.get_parameter_f32(glow::DEPTH_CLEAR_VALUE).to_bits()==1.0f32.to_bits()&&
                !gl.is_enabled(glow::CULL_FACE)&&!gl.is_enabled(glow::RASTERIZER_DISCARD),
                "stock shadow state mismatch")?;
            rect372::depth24(gl)?;
            let stock=rect372::read_depth_region(gl,atlas.fbo,x,y,n,n)?;
            let reused=self.valid[i];
            if !reused{
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(self.base.fbo));rect372::depth24(gl)?;
                gl.scissor(x,y,n,n);gl.clear(glow::DEPTH_BUFFER_BIT);
                mesh.door_stats381.set((0,0,false));mesh.door_mode381.set(1);
                draw();mesh.door_mode381.set(0);
                let (d,c,bad)=mesh.door_stats381.get();need(!bad&&d>0&&c>0,"static partition invalid")?;
                self.static_stats[i]=(d,c);self.valid[i]=true;
            }
            // Each private work atlas starts entirely at a defined sentinel,
            // then exact D24 blit of only the current cached static tile.
            let static_depth=rect372::read_depth_region(gl,self.base.fbo,x,y,n,n)?;
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(self.work.fbo));rect372::depth24(gl)?;
            gl.scissor(0,0,2048,2048);gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.scissor(x,y,n,n);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER,Some(self.base.fbo));
            gl.blit_framebuffer(x,y,x+n,y+n,x,y,x+n,y+n,glow::DEPTH_BUFFER_BIT,glow::NEAREST);
            let copy=rect372::read_depth_region(gl,self.work.fbo,x,y,n,n)?;
            let copy_bad=copy.iter().zip(&static_depth).filter(|(u,v)|u!=v).count() as u32;
            need(copy_bad==0,"static D24 blit mismatch")?;
            mesh.door_stats381.set((0,0,false));mesh.door_mode381.set(2);
            draw();mesh.door_mode381.set(0);
            let(d,c,bad)=mesh.door_stats381.get();need(!bad,"door partition invalid")?;
            let mut final_view=[0;4];let mut final_scissor=[0;4];gl.get_parameter_i32_slice(glow::VIEWPORT,&mut final_view);gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut final_scissor);
            need(final_view==view&&final_scissor==scissor&&gl.get_parameter_program(glow::CURRENT_PROGRAM)==expected_program&&gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING)==expected_vao&&gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING)==Some(self.work.fbo),"partition replay changed draw state")?;
            let union=rect372::read_depth(gl,self.work.fbo,2048)?;
            let(mut unequal,mut escaped,mut door_changed,mut stock_changed)=(0u32,0u32,0u32,0u32);
            for row in 0..2048{for col in 0..2048{
                let j=(row*2048+col) as usize;
                if col>=x&&col<x+n&&row>=y&&row<y+n{
                    let t=((row-y)*n+col-x) as usize;
                    unequal+=u32::from(union[j]!=stock[t]);
                    door_changed+=u32::from(union[j]!=copy[t]);
                    stock_changed+=u32::from(stock[t]!=static_depth[t]);
                }else{escaped+=u32::from(union[j]!=u32::MAX);}
            }}
            need(gl.get_error()==glow::NO_ERROR,"union GL error")?;
            eprintln!("DOOR_UNION381 oracle map={i} reused={reused} door={door:?} pixels={} static_draws={} static_indices={} door_draws={d} door_indices={c} door_changed={door_changed} stock_changed={stock_changed} copy_unequal={copy_bad} unequal={unequal} outside_write={escaped} stock_only=true",
                n*n,self.static_stats[i].0,self.static_stats[i].1);
            need(unequal==0&&escaped==0&&door_changed==stock_changed,"static+door union differs from stock")?;
            self.samples[i]+=1;Ok(())
        })();
        mesh.door_mode381.set(0);save.restore(gl);
        if let Err(e)=result{self.valid=[false;4];return Err(e);}
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Cache {
    atlas: Option<Shadow>,
    failed: bool,
    requested: u16,
    size: i32,
    last: Option<(Casters,Instant)>,
    pub(super) tiles277:u8,
    hall_bounds298:Option<super::hall_bounds298::HallBounds>,
    hall_valid298:bool,
    door_union381:Option<DoorUnion381>,
    door_union_failed381:bool,
}

impl Cache {
    pub(super) fn invalidate(&mut self) { self.last=None; self.hall_valid298=false; rect372::invalidate(); if let Some(c)=self.door_union381.as_mut(){c.valid=[false;4];c.samples=[0;4];c.key.clear();} }

    pub(super) unsafe fn destroy(self, gl:&glow::Context) {
        if let Some(bounds)=self.hall_bounds298 {bounds.destroy(gl);}
        if let Some(c)=self.door_union381{c.destroy(gl);}
        if let Some(atlas)=self.atlas {
            gl.delete_framebuffer(atlas.fbo);
            gl.delete_texture(atlas.depth);
        }
    }

    pub(super) unsafe fn prepare(&mut self, gl:&glow::Context, program:glow::Program,
                                 uniforms:&UniformCache, mesh:&Mesh, frame:&Frame, exact269:bool,
                                 source_ok372:bool, actor_absent372:bool) -> Option<RoomAtlas> {
        let uniform=|name| uniforms.get(gl,program,name);
        self.tiles277=0;
        let key=Casters::new(frame);
        let active=uniform("shadowMask");
        super::coverage467::uniform_4_f32(gl,program,active.as_ref(),0.,0.,0.,0.);
        if self.requested!=frame.shadow_quality {
            self.requested=frame.shadow_quality; self.hall_valid298=false;
            if let Some(c)=self.door_union381.take(){c.destroy(gl);}
            if let Some(atlas)=self.atlas.take() {
                gl.delete_framebuffer(atlas.fbo);
                gl.delete_texture(atlas.depth);
            }
            self.last=None;
            rect372::invalidate();
            self.failed=false;
        }
        if self.failed || !key.enabled.contains(&true) || active.is_none() { return None; }
        if self.atlas.is_none() {
            let limit=gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE);
            self.size=if limit>=i32::from(self.requested) {i32::from(self.requested)} else if limit>=2048 {2048} else {1024};

            match Shadow::sized(gl,[self.size;2]).or_else(|e|{
                if self.size<=1024 {return Err(e);}
                self.size=1024;
                Shadow::sized(gl,[self.size;2])
            }) {
                Ok(atlas)=>{
                    self.atlas=Some(atlas);
                    #[cfg(feature="room-dev")]
                    if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() || super::overview390_enabled() {
                        eprintln!("QA shadow atlas: {}",self.size);
                        eprintln!("ROOM_SHADOW_ATLAS requested={} actual={}",self.requested,self.size);
                    }
                }
                Err(e)=>{
                    self.failed=true;
                    eprintln!("Room shadow atlas: {e}");
                    return None;
                }
            }
        }
        let atlas=self.atlas.as_ref()?;
        // Use the *same* current transforms for geometry and its shadows.
        // A stationary room remains cached; a moving caster must never trail
        // the animation by the old 66 ms timer.
        #[cfg(feature="room-dev")]
        let legacy=std::env::var_os("OPENANI_QA_CHAIR_SHADOW").is_some() &&
            std::env::var_os("OPENANI_QA_LEGACY_SHADOW").is_some();
        #[cfg(not(feature="room-dev"))]
        let legacy=false;
        let refresh=self.last.as_ref().is_none_or(|(old,at)| old.enabled!=key.enabled ||
            (old!=&key && (!legacy || at.elapsed()>=Duration::from_millis(66))));
        #[cfg(feature="room-dev")]
        let motion_sample=std::env::var_os("OPENANI_QA_CHAIR_SHADOW").is_some().then_some(key.joints[0]);
        if refresh {
            // Office chair travel is confined to bedroom; dining chairs are
            // in the living-room window frustum. For all other mutations
            // conservatively rebuild all active maps.
            let mut dirty=key.enabled;
            #[cfg(feature="room-dev")]
            let force_all=std::env::var_os("OPENANI_QA_PERF_LEGACY_TILES").is_some();
            #[cfg(not(feature="room-dev"))]
            let force_all=false;
            #[cfg(feature="room-dev")]
            let reuse269=exact269 && !legacy && !force_all && std::env::var_os("OPENANI_QA_OLD_SHADOW269").is_none();
            #[cfg(not(feature="room-dev"))]
            let reuse269=exact269;
            if reuse269 {
                if let Some((old,_))=&self.last {
                    let mut unknown=key.clone();
                    unknown.enabled=old.enabled;
                    unknown.slope=old.slope;
                    unknown.joints[0]=old.joints[0];unknown.joints[2]=old.joints[2];
                    unknown.dining=old.dining;unknown.kitchen=old.kitchen;
                    if &unknown==old {
                        let sun=key.slope!=old.slope;
                        let bed_chair=key.joints[0]!=old.joints[0] || key.joints[2]!=old.joints[2];
                        let hall_caster=key.dining!=old.dining || key.kitchen!=old.kitchen;
                        dirty=dirty269(old.enabled,key.enabled,sun,bed_chair,hall_caster);
                    }
                }
            } else if !force_all {
                if let Some((old,_))=&self.last {
                    if old.enabled==key.enabled {
                        let mut comparable=key.clone();
                        comparable.joints[0]=old.joints[0];comparable.joints[2]=old.joints[2];
                        comparable.dining=old.dining;comparable.kitchen=old.kitchen;
                        if &comparable==old {
                            let bedroom=key.joints[0]!=old.joints[0] || key.joints[2]!=old.joints[2];
                            let hall=key.dining!=old.dining || key.kitchen!=old.kitchen;
                            for i in 0..3 {dirty[i]&=bedroom;}
                            dirty[3]&=hall;
                        }
                    }
                }
            }
            if door_shadow378_probe() && exact269 && mesh.exact_static280 {
                if let Some((old,_))=&self.last{
                    if old.door!=key.door{
                        let proposed=door_shadow378_candidate(old,&key,dirty);
                        eprintln!("DOOR_SHADOW378 pose_before={:?} pose_now={:?} active={:?} dirty_actual={:?} hypothetical={:?} no_change=true",old.door,key.door,key.enabled,dirty,proposed);
                    }
                }
            }
            #[cfg(feature="room-dev")]
            if std::env::var_os("OPENANI_QA_CHAIR_SHADOW").is_some(){
                eprintln!("QA dirty shadow maps: {:?}",dirty);
            }
            // Proof only: fixed single bedroom ceiling tile and actual linked/source/mesh evidence.
            // Any unrelated pose/light/matrix/atlas state stays stock. Never sample the scratch atlas.
            let fixture372=rect372::active() && source_ok372 && actor_absent372 && reuse269
                && self.requested==2048 && self.size==2048 && mesh.exact_static280
                && mesh.shadow_rect372_chair.is_some() && key.enabled==[false,true,false,false]
                && frame.visible_wings & super::interior::BEDROOM!=0
                && frame.light.sources[2].is_finite() && (frame.light.sources[2]-2.).abs()<0.01
                && rect372::renderer_ok(gl);
            let rect_trial372=if fixture372 && dirty==[false,true,false,false] && rect372::may_probe(){
                self.last.as_ref().and_then(|(old,_)|{
                    let mut comparable=key.clone();
                    comparable.joints[0]=old.joints[0];
                    let old_view=old.views()[1];
                    let current=key.views()[1];
                    if &comparable!=old || old.enabled!=key.enabled ||
                        old_view.to_cols_array().map(f32::to_bits)!=current.to_cols_array().map(f32::to_bits){
                        return None;
                    }
                    mesh.shadow_rect372_chair.as_ref()?.rectangle(current,old.joints,key.joints)
                        .map(|r|(r,old.joints,key.joints))
                })
            }else{None};
            if fixture372 && rect_trial372.is_none() && self.last.as_ref()
                .is_some_and(|(old,_)|old.joints[0].to_bits()!=key.joints[0].to_bits()) {
                eprintln!("SHADOW_RECT372 moving frame not eligible; stock rebuild (all-key, matrix, bounds or proof limit)");
            }

            // Only actual changing door frames; verify mode never alters live atlas.
            let union_key381=if door_union381_active() && source_ok372 && actor_absent372 && reuse269
                && mesh.exact_static280 && mesh.door_partition381.is_some()
                && self.size==2048 && self.requested==2048 && !self.door_union_failed381
                && key.door.iter().all(|f|f.is_finite()&&(0.0..=1.).contains(f))
                && self.last.as_ref().is_some_and(|(old,_)|old.door.map(f32::to_bits)!=key.door.map(f32::to_bits))
                && rect372::renderer_ok(gl){door_key381(&key)}else{None};
            // On an enable-mask-only cull, no depth tile may need updates at all.
            if dirty.contains(&true) {
            self.tiles277=dirty.into_iter().filter(|b|*b).count() as u8;
            #[cfg(all(target_os="windows",feature="room-dev"))] super::super::doortrace565::event("doortrace565-game.tsv","shadow_dirty",[dirty.iter().enumerate().fold(0u64,|m,(i,b)|m|((*b as u64)<<i)),key.door[0].to_bits() as u64,key.door[1].to_bits() as u64,self.tiles277 as u64,0,0,0,0]);
            let previous=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            let scissor=gl.is_enabled(glow::SCISSOR_TEST);
            let mut old_scissor=[0;4]; gl.get_parameter_i32_slice(glow::SCISSOR_BOX,&mut old_scissor);
            let mut viewport=[0;4];
            gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
            gl.bind_texture(glow::TEXTURE_2D,None);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(atlas.fbo));
            gl.enable(glow::SCISSOR_TEST);
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(1.45,3.);
            let pass=uniform("shadowPass");
            let vp=uniform("vp");
            for (i,matrix) in key.views().iter().enumerate() {
                if !dirty[i] { continue; }
                let (x,y,size)=TILES[i];
                let (x,y,size)=(x*self.size/BASE_SIZE,y*self.size/BASE_SIZE,size*self.size/BASE_SIZE);
                let trial372=if i==1 && (x,y,size)==(0,0,1280){
                    rect_trial372.and_then(|(rect,old,new)|{
                        match rect372::Trial::begin(gl,atlas,rect,old,new,*matrix){
                            Ok(t)=>Some(t),
                            Err(e)=>{rect372::rejected(&e);None}
                        }
                    })
                }else{None};
                // Unchanged original full stock rebuild and full viewport.
                gl.scissor(x,y,size,size);
                gl.clear(glow::DEPTH_BUFFER_BIT);
                gl.viewport(x,y,size,size);
                super::coverage467::uniform_1_i32(gl,program,pass.as_ref(),i as i32+1);
                super::coverage467::uniform_matrix_4_f32_slice(gl,program,vp.as_ref(),false,&matrix.to_cols_array());
                super::coverage467::uniform_matrix_4_f32_slice(gl,program,uniform(["sunView","pendantView","taskView","hallView"][i]).as_ref(),
                                              false,&matrix.to_cols_array());
                let mut draw_all372=||{mesh.draw_opaque(gl,*matrix,None,program,uniforms,&frame.pose.chess,frame.pose.variants,false,None,[None;14],&[],None,None,None,None,None);};

                draw_all372();
                if let Some(k)=&union_key381{
                    if self.door_union381.is_none() && !self.door_union_failed381{
                        match DoorUnion381::new(gl,k.clone()){
                            Ok(c)=>self.door_union381=Some(c),Err(e)=>{self.door_union_failed381=true;eprintln!("DOOR_UNION381 rejected allocation {e}");}
                        }
                    }
                    if let Some(c)=self.door_union381.as_mut().filter(|_|!self.door_union_failed381){
                        if let Err(e)=c.proof(gl,atlas,mesh,i,k.clone(),key.door,&mut draw_all372){
                            self.door_union_failed381=true;eprintln!("DOOR_UNION381 rejected {e}; stock atlas unchanged");
                        }
                    }
                }
                if let Some(t)=trial372{
                    if let Err(e)=t.finish(gl,atlas,draw_all372){rect372::rejected(&e);}
                }
                if fixture372 && i==1 && (x,y,size)==(0,0,1280){rect372::witness_ready(gl,atlas);}
            }
            super::coverage467::uniform_1_i32(gl,program,pass.as_ref(),0);
            super::coverage467::uniform_matrix_4_f32_slice(gl,program,vp.as_ref(),false,&frame.matrix.to_cols_array());
            gl.disable(glow::POLYGON_OFFSET_FILL);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,previous);
            gl.viewport(viewport[0],viewport[1],viewport[2],viewport[3]);
            gl.scissor(old_scissor[0],old_scissor[1],old_scissor[2],old_scissor[3]);
            if !scissor {gl.disable(glow::SCISSOR_TEST);}
            if dirty[3] {
                self.hall_valid298=false;
                if self.size==2048 && exact269 && mesh.exact_static280 && super::hall_bounds298::enabled()
                    && super::hall_bounds298::supported(gl) {
                    match super::hall_bounds298::HallBounds::refresh(&mut self.hall_bounds298,gl,atlas.depth){
                        Ok(())=>{self.hall_valid298=true;eprintln!("SHADOW_BOUNDS298 refreshed atlas=2048 tile=3 blocks=96x96");},
                        Err(e)=>eprintln!("SHADOW_BOUNDS298 fallback: {e}"),
                    }
                }
            }
            }
            self.last=Some((key,Instant::now()));
        }
        let cached=&self.last.as_ref()?.0;
        #[cfg(feature="room-dev")]
        if let Some(current)=motion_sample {
            eprintln!("QA chair shadow: pose={current:.6} cached={:.6} refresh={refresh} active={:?}",cached.joints[0],cached.enabled);
        }
        let enabled=cached.enabled.map(|v| v as u8 as f32);
        super::coverage467::uniform_4_f32_slice(gl,program,active.as_ref(),&enabled);
        Some(RoomAtlas {depth:atlas.depth,views:cached.views(),enabled,
            hall_bounds298:if self.hall_valid298 && cached.enabled[3] {self.hall_bounds298.as_ref().map(|b|b.texture)}else{None}})
    }
}


// Analytic sun slope is only used in the window and hall views; the local
// lamp matrices and all included geometry remain unchanged. Do not reuse
// disabled maps when re-enabled, since other poses can change in between.
fn dirty269(previous:[bool;4],active:[bool;4],sun:bool,bed:bool,hall:bool)->[bool;4] {
    let sources=[sun||bed,bed,bed,sun||hall];
    std::array::from_fn(|i|active[i] && (!previous[i] || sources[i]))
}
#[cfg(test)]
mod tests269 {
    use super::dirty269;
    #[test]
    fn exact_cases(){
        assert_eq!(dirty269([true;4],[true;4],true,false,false),[true,false,false,true]);
        assert_eq!(dirty269([true,true,true,false],[true;4],false,false,false),[false,false,false,true]);
        assert_eq!(dirty269([true;4],[true,true,true,false],false,false,false),[false;4]);
        assert_eq!(dirty269([true;4],[true;4],true,true,false),[true;4]);
        assert_eq!(dirty269([true;4],[true;4],false,false,true),[false,false,false,true]);
    }
}
