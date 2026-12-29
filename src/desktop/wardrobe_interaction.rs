use eframe::egui::{self, Pos2, Rect};
use glam::Vec3;
use super::{ledge::Surface, scene::{Model, View}};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Kind { Footwear }
pub(super) fn footwear_name(raw: &str) -> bool {
    let n=raw.to_lowercase();
    let heel = n.split(|c:char| !c.is_alphanumeric()).any(|t|
        matches!(t, "heel" | "heels" | "highheel" | "highheels" | "stiletto" | "stilettos"));
    let has=heel || ["shoe","boot","sneaker","loafer","sandal","slipper","обув","ботин","туфл","鞋","靴"]
        .iter().any(|k| n.contains(k));
    has && !["skin","body","sock","stocking","pantyhose","tights","裸足","body"]
        .iter().any(|k| n.contains(k))
}
#[path = "shoe_pose_clock.rs"]
mod shoe_pose_clock;
#[derive(Default, Debug)]
pub(super) struct Runtime {
    pub(super) pose: shoe_pose_clock::Clock,
    off:[bool;2],
    parts: Vec<Option<Kind>>,
    /// Neutral-pose component assignment, indexed by source primitive / triangle.
    shoe_sides: Vec<Vec<u8>>,
}
impl Runtime {
    pub fn bind(&mut self, parts: Vec<Option<Kind>>) { self.parts=parts; }
    pub fn bind_shoe_sides(&mut self, sides:Vec<Vec<u8>>) { self.shoe_sides=sides; }
    pub fn has_shoe_part(&self,part:usize)->bool { self.shoe_sides.get(part).is_some_and(|faces|!faces.is_empty()) }
    pub fn shoe_side(&self,part:usize,face:usize)->Option<usize> {
        self.shoe_sides.get(part)?.get(face).map(|s|*s as usize).filter(|s|*s<2)
    }
    /// Collision and drawing must agree even when both shoes share one mesh.
    /// Keep original face indices for picking, damage maps and shoe ownership.
    pub fn attached_faces<'a>(&'a self, part: usize, indices: &'a [u32])
        -> impl Iterator<Item = (usize, &'a [u32], Option<usize>)> + 'a
    {
        indices.chunks_exact(3).enumerate().filter_map(move |(face, tri)| {
            let side = self.shoe_side(part, face);
            if side.is_some_and(|s| self.shoe_off(s)) {
                None
            } else {
                Some((face, tri, side))
            }
        })
    }

    pub fn kind(&self, part: usize) -> Option<Kind> { self.parts.get(part).copied().flatten() }
    pub fn shoe_off(&self,side:usize)->bool { self.off.get(side).copied().unwrap_or(false) }
    pub fn acquire_shoe(&mut self,side:usize)->bool {
        if side>=2 || self.off[side] ||
            !self.shoe_sides.iter().any(|faces|faces.contains(&(side as u8))) {return false;}
        self.off[side]=true; true
    }
    pub fn equip_shoe(&mut self,side:usize){if let Some(off)=self.off.get_mut(side){*off=false;}}
    pub fn any_off(&self)->bool { self.off.iter().any(|&v|v) }
    pub fn advance(&mut self,seconds:f32){ self.pose.tick(self.off,seconds); }
    pub fn reset(&mut self){ self.off=[false;2]; self.pose=Default::default(); }
    pub fn side_present(&self,i:usize,side:u8)->bool{self.shoe_sides.get(i).is_some_and(|s|s.contains(&side))}
}
pub(super) fn split_shoe(points:&[Vec3],indices:&[u32],feet:[Vec3;2],weights:&[[f32;2]])->Option<Vec<u8>> {
    let line=feet[1]-feet[0]; let length=line.length(); if length<1e-5 || !length.is_finite(){return None;}
    let axis=line/length; let midpoint=(feet[0]+feet[1])*0.5;
    let mut parent=(0..points.len()).collect::<Vec<_>>();
    fn find(p:&mut [usize],mut i:usize)->usize {while p[i]!=i {p[i]=p[p[i]];i=p[i];}i}
    let mut seen=vec![false;points.len()];
    for tri in indices.chunks_exact(3){
        let [a,b,c]=[tri[0] as usize,tri[1] as usize,tri[2] as usize];
        if [a,b,c].into_iter().any(|i|i>=points.len()||!points[i].is_finite()){return None;}
        for i in [a,b,c]{seen[i]=true;}
        let aa=find(&mut parent,a);let bb=find(&mut parent,b);let cc=find(&mut parent,c);
        parent[bb]=aa; parent[cc]=aa;
    }
    let mut stats=std::collections::HashMap::<usize,(f32,usize,usize,usize,[f32;2])>::new();
    for (i,p) in points.iter().enumerate(){if !seen[i]{continue;}
        let q=(*p-midpoint).dot(axis)/length;
        let s=stats.entry(find(&mut parent,i)).or_default();
        s.0+=q;s.1+=1;s.2+=usize::from(q< -0.22);s.3+=usize::from(q>0.22);
        if let Some(w)=weights.get(i){s.4[0]+=w[0];s.4[1]+=w[1];}
    }
    let mut sides=std::collections::HashMap::new();
    for (root,(sum,n,l,r,totals)) in stats {
        let mean=sum/n as f32;
        let w=totals.map(|v|v/n as f32);
        if w[0].min(w[1])>0.12 {return None;} // genuinely cross-weighted garment
        let dominant=usize::from(w[1]>w[0]);
        if w[dominant]>=0.80 && w[1-dominant]<=0.03 {
            sides.insert(root,dominant as u8);continue;
        }
        if mean.abs()<0.07 || l>n/8 && r>n/8 {return None;}
        sides.insert(root,u8::from(mean>0.));
    }
    indices.chunks_exact(3).map(|t|sides.get(&find(&mut parent,t[0] as usize)).copied()).collect()
}
#[cfg(all(feature="desktop",target_os="windows"))]
#[derive(Default)]
pub(super) struct FootwearControls {
    pub pending:bool,
    pub message:Option<&'static str>,
}
#[cfg(all(feature="desktop",target_os="windows"))]
impl FootwearControls {
    pub fn note(&mut self,code:&'static str,text:&'static str){
        self.message=Some(text);
        eprintln!("wardrobe/footwear: {code}");
    }
}
#[cfg(all(feature="desktop",target_os="windows"))]
pub(super) enum PropEvent { Visible, Equipped, CreateFailed, MoveFailed }

/// A bottom taskbar only: side/top panels, minimized/hidden thin reveal
/// handles and panels on other monitors are deliberately ignored.
pub(super) fn floor_y(screen:Rect,docks:&[Surface],x:f32)->f32 {
    docks.iter().filter(|s|s.visible && s.is_dock && s.rect.height()>=4.
        && s.rect.width()>=s.rect.height()*2.
        && s.rect.bottom()>=screen.bottom()-3. && s.rect.top()<screen.bottom()
        && s.rect.left()<=x && x<=s.rect.right()
        && s.rect.top()>=screen.top())
        .map(|s|s.rect.top()).fold(screen.bottom(),f32::min)
}

#[derive(Default)]
pub(super) struct ShoeTextures {
    pub(super) base:std::collections::HashMap<usize,SpriteTexture>,
    pub(super) paint:super::surface_gl::prop_paint::PropPaint,
}
/// CPU fallback for unshaded models that have no GPU material assets.
pub(super) struct SpriteTexture {
    size:[usize;2], pixels:Vec<egui::Color32>,
    u:egui::TextureWrapMode,v:egui::TextureWrapMode,
}
impl SpriteTexture{
    pub fn new(img:&egui::ColorImage,u:egui::TextureWrapMode,v:egui::TextureWrapMode)->Self{
        let [w,h]=img.size;
        let ratio=(512./w.max(h).max(1) as f32).min(1.);
        let size=[(w as f32*ratio).round().max(1.) as usize,(h as f32*ratio).round().max(1.) as usize];
        let pixels=(0..size[1]).flat_map(|y|(0..size[0]).map(move|x|{
            img.pixels[(y*h/size[1])*w+x*w/size[0]]
        })).collect();
        Self{size,pixels,u,v}
    }
    fn sample(&self,uv:Pos2)->[u8;4]{
        let wrap=|v:f32,m| match m {
            egui::TextureWrapMode::Repeat=>v.rem_euclid(1.),
            egui::TextureWrapMode::MirroredRepeat=>1.-(v.rem_euclid(2.)-1.).abs(),
            _=>v.clamp(0.,1.),
        };
        let x=(wrap(uv.x,self.u)*self.size[0] as f32) as usize;
        let y=(wrap(uv.y,self.v)*self.size[1] as f32) as usize;
        self.pixels[y.min(self.size[1]-1)*self.size[0]+x.min(self.size[0]-1)].to_array()
    }
}
/// CPU projection into premultiplied BGRA, matching UpdateLayeredWindow's
/// native per-pixel alpha contract. No shared GPU scene resources.
fn raster(model:&Model, view:View, size:[usize;2], scale:f32,
          textures:&ShoeTextures)->Vec<u8>{
    let [w,h]=size;
    let mut image=vec![0u8;w*h*4];
    let mut depth=vec![f32::NEG_INFINITY;w*h];
    let cross=|a:egui::Vec2,b:egui::Vec2|a.x*b.y-a.y*b.x;
    for (_,pts,color,_,surface) in view.project_lit(model,true){
        let Some(face)=surface.map(|s|s.source) else{continue};
        let [a,b,c]=pts.map(|p|Pos2::ZERO+p.to_vec2()*scale);
        let area=cross(b-a,c-a);if area.abs()<1e-5{continue;}
        let lo=a.min(b).min(c);let hi=a.max(b).max(c);
        let zs=model.face_vertices_at(face).map(|p|(view.rot()*p).z);
        let surface=model.surfaces.get(face).copied().flatten();
        let texture=surface.and_then(|s|textures.base.get(&s.source)).zip(surface);
        let verts=model.face_vertices_at(face).map(|p|view.rot()*p);
        let tag=model.fragment_faces.get(face).copied();
        if tag.is_some_and(|t|textures.paint.culls(t,(verts[1]-verts[0]).cross(verts[2]-verts[0]).z)){continue;}
        let uv=surface.map_or([glam::Vec2::ZERO;3],|s|s.uv.map(|p|glam::Vec2::new(p.x,p.y)));
        let paint=tag.and_then(|t|textures.paint.face(t,verts,t.normals.map(|n|view.rot()*n),uv));
        let vertex=model.face_meta_at(face).0.to_srgba_unmultiplied();
        let col=color.to_array();
        for y in (lo.y.floor().max(0.) as usize)..(hi.y.ceil().max(0.) as usize).min(h){
            for x in (lo.x.floor().max(0.) as usize)..(hi.x.ceil().max(0.) as usize).min(w){
                let p=egui::pos2(x as f32+0.5,y as f32+0.5);
                let u=cross(p-a,c-a)/area;let v=cross(b-a,p-a)/area;
                if u<0.||v<0.||u+v>1.{continue;}
                let z=zs[0]*(1.-u-v)+zs[1]*u+zs[2]*v;
                let id=y*w+x;if z+1e-5<depth[id]{continue;}
                let mul=|a:u8,b:u8|((a as u16*b as u16+127)/255) as u8;
                let source=if let Some(ref mat)=paint {mat.bgra(u,v,vertex)} else {
                let tex=texture.map_or([255;4],|(tex,s)|tex.sample(s.uv[0]+(s.uv[1]-s.uv[0])*u+(s.uv[2]-s.uv[0])*v));
                [mul(tex[2],col[2]),mul(tex[1],col[1]),mul(tex[0],col[0]),mul(tex[3],col[3])]
                };
                if source[3]==0{continue;}
                if source[3]>=250{depth[id]=z;}
                let k=id*4;for j in 0..4{image[k+j]=source[j].saturating_add(mul(image[k+j],255-source[3]));}
            }
        }
    }
    image
}
#[cfg(all(feature="desktop",target_os="windows"))]
#[path="footwear_window.rs"]
mod native;

/// Project live anatomical ankle-to-toe segments, even after the avatar window moves.
#[derive(Clone,Copy,Debug,Default)]
pub(super) struct FootTargets { pub feet:[Option<(Pos2,Pos2,f32)>;2] }
impl FootTargets {
    pub fn from_frame(frame:&Model, view:View, origin:Pos2)->Self{
        let project=|p:Vec3|{let v=view.rot()*p;origin+view.center.to_vec2()+egui::vec2(v.x,-v.y)*view.scale};
        let feet=std::array::from_fn(|i|frame.feet_ungestured[i].or(frame.feet[i])).map(|f|f.map(|(a,t,l)|(project(a),project(t),(l*view.scale*0.085).clamp(7.,42.))));
        Self{feet}
    }
    pub fn only(mut self,side:usize)->Self {for (i,f) in self.feet.iter_mut().enumerate(){if i!=side{*f=None;}} self}
    fn widened(self,factor:f32)->Self{
        Self{feet:self.feet.map(|f|f.map(|(a,b,r)|(a,b,r*factor)))}
    }
    fn near(self,side:usize,pt:Pos2,factor:f32)->bool{
        let targets=self.widened(factor);
        targets.for_release(side,pt).contains(pt)
    }
    fn gap(self,side:usize,pt:Pos2)->Option<f32>{
        self.feet.get(side).copied().flatten().and_then(|(a,b,r)|{
            let d=b-a;let u=if d.length_sq()>1e-4{((pt-a).dot(d)/d.length_sq()).clamp(0.,1.)}else{0.};
            let gap=pt.distance(a+d*u);(gap<=r).then_some(gap)
        })
    }
}
impl FootTargets {
    fn contains(self,pt:Pos2)->bool{(0..2).any(|s|self.gap(s,pt).is_some())}
    fn for_release(self,side:usize,pt:Pos2)->Self{
        if side>=2{return Self::default();}
        match (self.gap(side,pt),self.gap(1-side,pt)){
            (Some(d),Some(other)) if other<=d+0.25=>Self::default(),
            _=>self.only(side),
        }
    }
}
#[path="footwear_motion.rs"]
mod shoe_motion;
use shoe_motion::{Outline,ShoeMotion};
#[path="footwear_rotation.rs"]
mod shoe_rotation;

#[path="shoe_dressing.rs"]
mod dressing;
use dressing::{Dressing,Flight};

// Evaluate just the selected source normals from the live GPU skin palettes.
// This mirrors the shader's inverse-transpose blending and local correction
// without asking the entire avatar to generate CPU normals on every frame.
#[cfg(ani_dx12)]
fn posed_shoe_normal(g:&super::gpu_skin::Frame,part:usize,id:usize)->Option<Vec3>{
    if !*g.eligible.get(part)?{return None;}
    let fixed=&g.owner.texels;let pose=&g.dynamic;
    let i=*g.owner.parts.get(part)?.ids.get(id)? as usize;
    let vec=|r:[f32;4]|Vec3::new(r[0],r[1],r[2]);
    let row=|i:usize|fixed.get(i).copied();
    let at=|i:usize|pose.get(i).copied();
    let mut n=vec(row(i+1)?);
    let start=row(i)?[3] as usize;let count=row(i+1)?[3] as usize;let weights=row(i+6)?[0] as usize;
    for m in 0..count{let w=at(weights+m)?[0];if w.abs()>0.0001{n+=vec(row(start+2*m+1)?)*w;}}
    let mut sn=Vec3::ZERO;
    for group in 0..2{
        let js=row(i+2+group*2)?;let ws=row(i+3+group*2)?;
        for j in 0..4{if ws[j]>0.{
            let k=js[j] as usize+4;
            sn+=(vec(at(k)?)*n.x+vec(at(k+1)?)*n.y+vec(at(k+2)?)*n.z)*ws[j];
        }}
    }
    sn=sn.normalize_or_zero();
    let info=at(g.table+part)?;let base=info[0] as usize;let stride=info[1] as usize;
    if base>0 && stride>1{
        let (section,offset)=g.owner.sections.get(part)?;
        let slot=*section.slot.get(id)? as usize;
        if slot>=section.vertices.len(){return None;}
        if at(base+stride*slot)?[3]>0.{
            let ring=row(offset+slot)?;
            let(mut before,mut after,mut shift)=(Vec3::ZERO,Vec3::ZERO,0.0f32);
            for f in 0..ring[1] as usize{
                let ids=row(ring[0] as usize+f)?;
                let k=[0,1,2].map(|j|base+1+3*(ids[j] as usize));
                let [a,b,c]=[vec(at(k[0])?),vec(at(k[1])?),vec(at(k[2])?)];
                let [d,e,h]=[vec(at(k[0]+1)?),vec(at(k[1]+1)?),vec(at(k[2]+1)?)];
                before+=(b-a).cross(c-a);after+=(e-d).cross(h-d);
                shift=shift.max((a-d).length_squared().max((b-e).length_squared()).max((c-h).length_squared()));
            }
            if shift>info[2] && before.length_squared()>0. && after.length_squared()>0.{
                let a=before.normalize();let b=after.normalize();let cosine=a.dot(b);
                if cosine<0.999999046{
                    let q=if cosine< -0.999999046{
                        let sign=if a.z>=0.{1.}else{-1.};
                        glam::Quat::from_xyzw(1.-a.x*a.x/(1.+a.z.abs()),-a.x*a.y/(1.+a.z.abs()),-sign*a.x,0.)
                    }else{
                        let v=a.cross(b);
                        glam::Quat::from_xyzw(v.x,v.y,v.z,1.+cosine).normalize()
                    };
                    sn=q*sn;
                }
            }
        }
    }
    sn.is_finite().then_some(sn)
}
// Hardware skinning may omit CPU normals even though the worn mesh lights smoothly.
// Reconstruct only missing normals on the extracted shoe, respecting indexed normal
// seams and material boundaries. Never skin the entire avatar on a click.
fn complete_shoe_normals(model:&mut Model,_source:&Model){
    #[cfg(ani_dx12)]
    if let Some(g)=_source.gpu_skin.as_ref(){
        let mut normals=std::collections::HashMap::new();
        for t in &mut model.fragment_faces{for k in 0..3{
            if t.normals[k].length_squared()<1e-8{
                let n=*normals.entry((t.part,t.ids[k])).or_insert_with(||posed_shoe_normal(g,t.part,t.ids[k]).unwrap_or(Vec3::ZERO));
                t.normals[k]=n;
            }
        }}
    }
    if !model.fragment_faces.iter().any(|t|t.normals.iter().any(|n|n.length_squared()<1e-8)){return;}
    let mut sum=std::collections::HashMap::<(usize,usize),Vec3>::new();
    for (f,t) in model.faces().iter().zip(&model.fragment_faces){
        let [a,b,c]=f.vertices;let n=(b-a).cross(c-a);
        if !n.is_finite(){continue;}
        for k in 0..3{*sum.entry((t.part,t.ids[k])).or_default()+=n;}
    }
    for t in &mut model.fragment_faces{for k in 0..3{
        if t.normals[k].length_squared()<1e-8{if let Some(s)=sum.get(&(t.part,t.ids[k])){t.normals[k]=s.normalize_or_zero();}}
    }}
}
/// Borrowed current renderer and lighting; never survives an avatar swap.
pub(super) struct ShoeGpu<'a>{
    #[cfg(ani_dx12)]
    pub renderer:&'a super::surface_gl::Renderer,
    #[cfg(ani_dx12)]
    pub assets:&'a std::sync::Arc<super::surface_gl::Assets>,
    #[cfg(ani_dx12)]
    pub lighting:crate::profile::LightingSettings,
    #[cfg(not(ani_dx12))]
    pub marker:std::marker::PhantomData<&'a ()>,
}
impl ShoeGpu<'_>{
    fn capture(&self,_model:&Model,_view:View,_size:[usize;2],_dpi:f32)->Option<Vec<u8>>{
        #[cfg(ani_dx12)] {unsafe {self.renderer.capture_shoe(_model,self.assets,_view,_size,_dpi,self.lighting,false)}}
        #[cfg(not(ani_dx12))] {None}
    }
}
pub(super) struct DropModel {
    pub side:usize,
    bitmap:Vec<u8>, pixels:[usize;2],
    gpu_captured:bool,
    projected_span:f32, resized:bool,
    #[cfg(all(feature="desktop",target_os="windows"))]
    window:Option<native::Layered>,
    pub size:egui::Vec2,scale:f32,checked_floor:std::time::Instant,
    source_center:Pos2,raster_center:Pos2,raster_ratio:f32,
    dressing:Dressing, shell:Model, capture_view:View, captured:Vec<[Vec3;3]>, captured_normals:Vec<[Vec3;3]>,
    motion:ShoeMotion, tick_at:Option<std::time::Instant>, desktop:Rect,
}
impl DropModel {
    // A detached shoe retains its orientation and desktop position. Its
    // projection still follows the physical pixels per model unit.
    fn rescale(&mut self,view:View,dpi:f32,tex:&ShoeTextures,gpu:Option<&ShoeGpu<'_>>){
        if self.dressing.flight.is_some() || self.dressing.handoff{return;}
        let wanted=view.scale*dpi/self.scale;
        if !wanted.is_finite() || wanted<=0. || self.projected_span<=0.{return;}
        let diameter=(self.projected_span*wanted*self.scale).min(1016.);
        let side=(diameter+8.).round().clamp(12.,1024.) as usize;
        let mut next=self.capture_view;
        next.scale=diameter/(self.projected_span*self.scale);
        let ratio=next.scale/self.capture_view.scale;
        if (ratio-1.).abs()*diameter<0.7{return;}
        let pixels=[side;2];
        let size=egui::Vec2::splat(side as f32/self.scale);
        next.center=Pos2::ZERO+size*0.5+(self.capture_view.center.to_vec2()-self.size*0.5)*ratio;
        let bitmap=if self.gpu_captured{
            let Some(b)=gpu.and_then(|g|g.capture(&self.shell,next,pixels,self.scale)) else{return;};b
        }else{raster(&self.shell,next,pixels,self.scale,tex)};
        let Some(shape)=Outline::from_bgra(pixels,&bitmap,self.scale) else{return;};
        let Some(row)=bitmap.chunks_exact(side*4).rposition(|r|r.chunks_exact(4).any(|p|p[3]>8)) else{return;};
        self.motion.reshape(shape,(row+1) as f32/self.scale,ratio);
        self.capture_view=next;self.size=size;self.bitmap=bitmap;self.pixels=pixels;
        self.raster_center=Pos2::ZERO+size*0.5;self.raster_ratio*=ratio;self.resized=true;
    }
    pub fn from_frame(frame:&Model, view:View, client_origin:Pos2, screen:Rect, docks:&[Surface],scale:f32,
        textures:&ShoeTextures,side:usize)->Option<Self>{
        Self::from_frame_with(frame,view,client_origin,screen,docks,scale,textures,side,None)
    }
    pub(super) fn from_frame_with(frame:&Model, view:View, client_origin:Pos2, screen:Rect, docks:&[Surface],scale:f32,
        textures:&ShoeTextures,side:usize,gpu:Option<&ShoeGpu<'_>>)->Option<Self>{
        let mut model=frame.extract_wearable_side(Kind::Footwear,Some(side))?;
        let bounds=model.faces().iter().flat_map(|f| f.vertices).map(|p|{
            let p=view.rot()*p;view.center+egui::vec2(p.x,-p.y)*view.scale
        }).fold(Rect::NOTHING,|r,p|r.union(Rect::from_min_max(p,p)));
        if !bounds.is_positive() || !screen.is_positive()||scale<=0.{return None;}
        // A rotation-safe square: every original visible raster point remains
        // inside the DIB even halfway through a flip. Do not shift it to the bottom.
        let cap=(640./scale).min(420.);
        let diagonal=bounds.size().length().max(0.001);
        let edge=(diagonal+8.).max(28.).min(cap);
        let side_px=(edge*scale).round().max(2.) as usize;
        let pixels=[side_px;2];
        let size=egui::vec2(side_px as f32/scale,side_px as f32/scale);
        let ratio=((size.x-4./scale)/diagonal).clamp(0.001,1.);
        let center=client_origin+bounds.center().to_vec2();
        let mut preview=view;preview.scale*=ratio;
        preview.center=egui::pos2(size.x*0.5,size.y*0.5)+(view.center-bounds.center())*ratio;
        model.hide_shadow=true;
        complete_shoe_normals(&mut model,frame);
        let captured_gpu=gpu.and_then(|g|g.capture(&model,preview,pixels,scale))
            .filter(|v|v.len()==pixels[0]*pixels[1]*4 && v.chunks_exact(4).any(|p|p[3]>8));
        let gpu_captured=captured_gpu.is_some();
        let bitmap=captured_gpu.unwrap_or_else(||raster(&model,preview,pixels,scale,textures));
        // A layered window contains transparent padding. Land the visible alpha
        // bounds above the taskbar/screen edge, not the transparent window bottom.
        let row=bitmap.chunks_exact(pixels[0]*4).rposition(|r|r.chunks_exact(4).any(|p|p[3]>8))?;
        let sole=(row+1) as f32/scale;
        let outline=Outline::from_bgra(pixels,&bitmap,scale)?;
        let desktop_floor=floor_y(screen,docks,center.x);
        let raster_center=preview.center-(view.center-bounds.center())*ratio;
        let start=center-raster_center.to_vec2();
        Some(Self {side,bitmap,pixels,gpu_captured,projected_span:diagonal/view.scale,resized:false,
            #[cfg(all(feature="desktop",target_os="windows"))] window:None,
            size,scale,checked_floor:std::time::Instant::now(),
            source_center:center,raster_center,raster_ratio:ratio,
            motion:ShoeMotion::new(start,sole,desktop_floor-sole).with_outline(outline),
            dressing:Default::default(),captured:model.faces().iter().map(|f|f.vertices).collect(),
            captured_normals:model.fragment_faces.iter().map(|t|t.normals).collect(),
            shell:model,capture_view:preview,tick_at:None,desktop:screen})
    }
    fn start_carry(&mut self,screen_press:Pos2){
        // Pin precisely the original visible source point, accounting for bitmap padding,
        // render scale, optional thumbnail cap, viewport origin, and native DPI.
        let texel=self.raster_center.to_vec2()+(screen_press-self.source_center)*self.raster_ratio;
        self.motion.carry_from_foot(screen_press,texel);
        self.dressing.leaving=true;
    }
    /// Common presentation-independent transition for a native preflighted pick.
    pub fn acquire_at(&mut self,wear:&mut Runtime,screen_press:Pos2)->bool{
        if !wear.acquire_shoe(self.side){return false;}
        self.start_carry(screen_press);true
    }
    #[cfg(all(feature="desktop",target_os="windows"))]
    #[cfg(test)]
    fn native_event(&mut self,input:native::Input,targets:FootTargets)->(bool,bool){
        self.native_event_at(input,targets,std::time::Instant::now())
    }
    #[cfg(all(feature="desktop",target_os="windows"))]
    fn native_event_at(&mut self,input:native::Input,targets:FootTargets,time:std::time::Instant)->(bool,bool){
        // Native events are physical screen pixels. Body, prop and target are in
        // logical points of the capture display. Preserve order even for quick clicks.
        let at=|[x,y]:[i32;2]|egui::pos2(x as f32/self.scale,y as f32/self.scale);
        if self.dressing.flight.is_some(){return (matches!(input,native::Input::Close),false);}
        match input{
            native::Input::Down(p)=>{self.motion.press_at(at(p),time);self.dressing.track(self.side,at(p),targets);(false,false)}
            native::Input::Move(p)=>{self.motion.drag_at(at(p),time);if self.motion.grip.is_some(){self.dressing.track(self.side,at(p),targets);}(false,false)}
            native::Input::Up(p)=>(self.release_at(at(p),targets,time),true),
            native::Input::Cancel=>{self.dressing.preview=false;(self.motion.cancel(),true)}
            native::Input::Close=>(true,true),
        }
    }
    fn release_at(&mut self,pt:Pos2,targets:FootTargets,now:std::time::Instant)->bool{
        if self.motion.grip.is_none(){return false;}
        self.dressing.track(self.side,pt,targets);
        let target=if self.dressing.preview { targets.widened(1.65).for_release(self.side,pt) } else {FootTargets::default()};
        let moved_to_target=self.motion.intentional_return(pt) && target.contains(pt);
        let equip=self.motion.release_at(pt,target,true,now);
        self.dressing.preview=false;
        if equip && moved_to_target {
            self.dressing.flight=Some(Flight::new(self.motion.pos+self.raster_center.to_vec2(),self.motion.angle));
            false // Until arrival render only the moving prop; do not reveal the avatar mesh yet.
        } else {equip} // Untouched original press/escape: keep previous immediate rollback.
    }
    pub fn preview(&self)->bool { self.dressing.preview || self.dressing.flight.is_some() }
    pub fn awaiting_mesh(&self)->bool {self.dressing.handoff}
    #[cfg(all(feature="desktop",target_os="windows"))]
    pub fn from_window(frame:&eframe::Frame,model:&Model,view:View,dpi:f32,at:Pos2,textures:&ShoeTextures,side:usize,gpu:Option<&ShoeGpu<'_>>)->Result<(Self,Pos2,FootTargets),(&'static str,&'static str)>{
        use super::windows_surfaces as native;
        let overlay=native::Overlay::from_frame(frame,dpi).ok_or(("no_overlay","Не удалось определить окно персонажа. Обувь осталась на месте."))?;
        let cursor=overlay.origin+overlay.client_offset+at.to_vec2();
        let screen=native::monitor_at(cursor,dpi).or_else(||overlay.monitor()).ok_or(("no_monitor","Не удалось определить экран для обуви. Обувь осталась на месте."))?;
        let prop=Self::from_frame_with(model,view,overlay.origin+overlay.client_offset,screen,&native::enumerate(dpi),dpi,textures,side,gpu)
            .ok_or(("empty_prop","Не получился видимый образ обуви. Обувь осталась на месте."))?;
        Ok((prop,cursor,FootTargets::from_frame(model,view,overlay.origin+overlay.client_offset)))
    }
    #[cfg(all(feature="desktop",target_os="windows"))]
    pub fn show(&mut self,ctx:&egui::Context,targets:FootTargets)->PropEvent {
        let now=std::time::Instant::now();
        let dt=self.tick_at.replace(now).map_or(0.,|t|now.saturating_duration_since(t).as_secs_f32());
        let factor=ctx.pixels_per_point()/self.scale;
        let map=|p:Pos2|Pos2::ZERO+p.to_vec2()*factor;
        let targets=FootTargets{feet:targets.feet.map(|f| f.map(|(a,b,r)|(map(a),map(b),r*factor)))};
        let scale=self.scale;
        let px=|p:Pos2|[(p.x*scale).round() as i32,(p.y*scale).round() as i32];
        if self.window.is_none(){
            self.window=native::Layered::new(self.pixels,&self.bitmap,px(self.motion.pos),ctx);
            let Some(w)=&self.window else{return PropEvent::CreateFailed;};
            if self.motion.grip.is_some(){w.inherit_press();}
        }
        let mut refresh=false;
        for (e,time) in self.window.as_ref().unwrap().timed_input(){
            let (equip,changed)=self.native_event_at(e,targets,time);
            if equip{return PropEvent::Equipped;}refresh|=changed;
        }
        // While dressing, no input/gravity/throw may steer this detached shoe. The
        // main scene supplies the exact current skinned triangles, not a bind-pose target.
        if self.dressing.flight.is_some(){
            return self.show_flight(ctx,now);
        }
        let window=self.window.as_mut().unwrap();
        // Non-activating overlay windows can lose mouse messages outside their bounds.
        // Query the physical button only while OUR hit-tested press is in progress.
        if self.motion.grip.is_some(){
            if ctx.input(|i|i.key_pressed(egui::Key::Escape)){
                self.dressing.preview=false;if self.motion.cancel(){return PropEvent::Equipped;}
                window.release_capture();
            }
            if let Some(cursor)=super::windows_surfaces::cursor_at(self.scale) {
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState,VK_LBUTTON};
                if unsafe{GetAsyncKeyState(VK_LBUTTON as i32)}<0 {self.motion.drag(cursor);self.dressing.track(self.side,cursor,targets);}
                else {window.release_capture();if self.release_at(cursor,targets,now){return PropEvent::Equipped;}refresh=true;}
            }
        }
        if self.dressing.flight.is_some(){return self.show_flight(ctx,now);}
        if refresh || now.saturating_duration_since(self.checked_floor).as_secs_f32()>1. {
            self.checked_floor=now;let at=self.motion.pos+self.size*0.5;
            if let Some(screen)=super::windows_surfaces::monitor_at(at,self.scale) {
                self.desktop=screen;
                self.motion.set_floor(floor_y(screen,&super::windows_surfaces::enumerate(self.scale),at.x));
            }
        }
        self.motion.tick(dt);
        if self.motion.grip.is_none(){
            self.motion.constrain_x(self.desktop.left(),self.desktop.right()-self.size.x);
        }
        if self.resized {
            if !self.window.as_mut().unwrap().present_frame(px(self.motion.pos),self.pixels,&self.bitmap){return PropEvent::MoveFailed;}
            self.resized=false;
        }
        if !self.window.as_mut().unwrap().present(px(self.motion.pos),self.motion.angle,&self.bitmap){return PropEvent::MoveFailed;}
        let anim=self.motion.active();
        ctx.request_repaint_after(std::time::Duration::from_millis(if anim{16}else{100}));
        PropEvent::Visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn medial_trim_needs_anatomical_binding_and_overlap_never_equips_wrong_foot(){
        let feet=[Vec3::NEG_X,Vec3::X];let trim=[Vec3::ZERO,Vec3::Y*0.02,Vec3::Z*0.02];let indices=[0,1,2];
        assert_eq!(split_shoe(&trim,&indices,feet,&[[1.,0.];3]),Some(vec![0]));
        assert_eq!(split_shoe(&trim,&indices,feet,&[[0.,1.];3]),Some(vec![1]));
        assert!(split_shoe(&trim,&indices,feet,&[[0.5,0.5];3]).is_none());
        assert!(split_shoe(&trim,&indices,feet,&[]).is_none());
        let targets=FootTargets{feet:[Some((egui::pos2(10.,0.),egui::pos2(10.,5.),8.)),Some((egui::pos2(15.,0.),egui::pos2(15.,5.),8.))]};
        for (x,expected) in [(10.,true),(12.5,false),(15.,false)]{
            let at=egui::pos2(x,2.);assert_eq!(targets.for_release(0,at).contains(at),expected);
        }
    }
    #[test] fn native_bitmap_has_transparent_background_and_premultiplied_color(){
        let mut model=Model::default();
        model.push_face(super::super::scene::Face{
            vertices:[Vec3::new(-0.2,-0.2,0.),Vec3::new(0.2,-0.2,0.),Vec3::new(0.,0.2,0.)],
            color:egui::Color32::from_rgba_unmultiplied(25,220,35,180),target:None
        });
        let mut view=View::new(Rect::from_min_size(Pos2::ZERO,egui::vec2(64.,64.)),1.,crate::Pose::Front);
        view.scale=60.;
        let out=raster(&model,view,[64,64],1.,&Default::default());
        assert_eq!(&out[0..4],&[0,0,0,0]);
        assert!(out.chunks_exact(4).any(|p|p[3]>0 && p[1]>p[0]&&p[1]>p[2]));
        assert!(out.chunks_exact(4).all(|p|p[..3].iter().all(|&v|v<=p[3])));
    }
    #[test] fn menu_removed_pair_falls_directly_to_desktop_without_avatar_support(){
        let p=egui::pos2(61.,267.);let mut m=ShoeMotion::new(p,33.,747.);
        m.tick(1./60.);assert_eq!(m.pos.x,p.x);assert!(m.pos.y>p.y && m.pos.y<p.y+1.);
        for _ in 0..180{m.tick(1./60.);}
        assert_eq!(m.pos,egui::pos2(61.,747.));assert_eq!(m.pos.y+m.sole,780.);
        for _ in 0..90 {m.tick(1./60.);}
        assert_eq!(m.pos,egui::pos2(61.,747.));
    }
    #[test] fn re_equip_requires_actual_drag_to_either_live_foot_not_a_click_or_gap(){
        let p=egui::pos2(90.,260.);
        let t=FootTargets{feet:[Some((egui::pos2(35.,265.),egui::pos2(39.,269.),5.)),Some((egui::pos2(62.,265.),egui::pos2(68.,269.),5.))]};
        for (pt,equips) in [(p,false),(egui::pos2(38.,266.),true),(egui::pos2(64.,266.),true),(egui::pos2(49.,267.),false)] {
            let mut m=ShoeMotion::new(p,12.,800.);
            m.press(p);assert_eq!(m.release(pt,t,true),equips);
            assert_eq!(m.pos,pt);
            if !equips {m.tick(1./60.);assert!(m.pos.y>pt.y&&m.pos.y<pt.y+1.);}
        }
        let mut m=ShoeMotion::new(p,12.,800.);m.press(p);m.drag(egui::pos2(89.,259.));
        assert_eq!(m.pos,egui::pos2(89.,259.),"repick must also move without a dead zone");
        m.drag(egui::pos2(105.,180.));
        assert_eq!(m.pos,egui::pos2(105.,180.));assert!(!m.cancel());
        let y=m.pos.y;m.tick(1./60.);assert!(m.pos.y>y&&m.pos.y<y+1.);
    }
    #[test] fn direct_carry_retains_grab_point_before_first_up_then_falls_to_desktop(){
        let picked=egui::pos2(11.,220.);let texel=egui::vec2(4.,14.);
        let mut m=ShoeMotion::new(egui::pos2(7.,206.),34.,900.);
        let t=FootTargets::default();
        m.carry_from_foot(picked,texel);
        for delta in [egui::vec2(0.,0.),egui::vec2(-1.,1.),egui::vec2(60.,-75.)]{
            let pt=picked+delta;m.drag(pt);m.tick(1./60.);
            assert_eq!(m.pos+texel,pt,"no dead zone, ramp, or nudge while held");
        }
        let pt=picked+egui::vec2(60.,-75.);let release=m.pos;
        assert!(!m.release(pt,t,true));assert_eq!(m.pos,release);
        m.tick(1./60.);assert!(m.pos.y>release.y && m.pos.y<release.y+1.);
        for _ in 0..180{m.tick(1./60.);}
        assert_eq!((m.pos.x,m.pos.y+m.sole),(release.x,934.));
        m.press(m.pos+texel);m.drag(pt);m.release(pt,t,true);
        assert_eq!(m.pos+texel,pt);
        let mut r=Runtime::default();r.bind(vec![Some(Kind::Footwear)]);
        r.bind_shoe_sides(vec![vec![0,1]]);
        assert!(r.acquire_shoe(0) && r.shoe_off(0) && !r.shoe_off(1));assert!(!r.acquire_shoe(0));
        r.equip_shoe(0);assert!(!r.shoe_off(0));
        m.carry_from_foot(picked,texel);assert!(m.cancel());
        m.carry_from_foot(picked,texel);assert!(m.release(picked,t,true));
    }
    #[test]
    fn stocking_collision_tracks_attached_shoe_faces() {
        let mut wear = Runtime::default();
        wear.bind_shoe_sides(vec![vec![0, 1, 255, 0]]);
        let indices = [0,1,2, 3,4,5, 6,7,8, 9,10,11];
        let faces = |w: &Runtime, part| {
            w.attached_faces(part, &indices).map(|(i, tri, _)| {
                assert_eq!(tri[0], 3 * i as u32);
                i
            }).collect::<Vec<_>>()
        };
        assert_eq!(faces(&wear, 0), [0, 1, 2, 3]);
        assert!(wear.acquire_shoe(0));
        assert_eq!(faces(&wear, 0), [1, 2]);
        assert!(wear.acquire_shoe(1));
        assert_eq!(faces(&wear, 0), [2]);
        assert_eq!(faces(&wear, 1), [0, 1, 2, 3]);
        wear.equip_shoe(0);
        assert_eq!(faces(&wear, 0), [0, 2, 3]);
        wear.equip_shoe(1);
        assert_eq!(faces(&wear, 0), [0, 1, 2, 3]);
    }

    #[test] fn floor_uses_only_visible_bottom_dock(){
        let screen=Rect::from_min_max(egui::pos2(-900.,0.),egui::pos2(0.,900.));
        let s=|rect|Surface{id:"dock".into(),rect,z:0,is_self:false,is_dock:true,visible:true,fullscreen:false};
        let docks=[s(Rect::from_min_max(egui::pos2(-900.,860.),egui::pos2(0.,900.))),
          s(Rect::from_min_max(egui::pos2(-900.,0.),egui::pos2(-870.,900.))),
          s(Rect::from_min_max(egui::pos2(0.,850.),egui::pos2(900.,900.)))];
        assert_eq!(floor_y(screen,&docks,-450.),860.);
        assert_eq!(floor_y(screen,&docks[1..],-450.),900.);
    }
}
