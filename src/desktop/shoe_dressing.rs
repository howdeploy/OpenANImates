//! A prop stays independent until a deliberate button-up on its anatomical side.
//! Only the 250-ms docking interval re-renders its real triangles. No persistent
//! offscreen rendering, stand-in foot geometry, or concurrent on-body shoe.
use super::{DropModel,FootTargets,Model,Pos2,Vec3,View,raster,ShoeTextures,ShoeGpu,egui};
use std::time::{Duration,Instant};
use glam::Quat;

#[derive(Default)]
pub(super) struct Dressing{
    pub leaving:bool, pub preview:bool, pub flight:Option<Flight>, pub handoff:bool,
}
impl Dressing{
    pub fn track(&mut self,side:usize,at:Pos2,z:FootTargets){
        // The first extraction already has a lift. Arm approach only after the
        // user really moved the picked shoe away; jitter on the original press
        // must not turn a removal into another dressing gesture.
        if self.leaving{
            if z.feet.get(side).copied().flatten().is_some() && !z.widened(1.70).only(side).contains(at){self.leaving=false;}
            self.preview=false;return;
        }
        self.preview=z.near(side,at,if self.preview{2.25}else{1.7});
    }
}
pub(super) struct Flight{
    start:Pos2, angle:f32, created:Instant, first:Option<Instant>,
    frame:Option<DockRaster>, done:bool,
}
struct DockRaster{pos:Pos2,size:[usize;2],image:Vec<u8>}
#[cfg(test)]
impl Flight{
    pub(super) fn verify_alpha(&self,reference:&[u8])->f32{
        let r=self.frame.as_ref().unwrap();
        assert_eq!(r.image.len(),reference.len());
        let (mut both,mut any)=(0,0);
        for (a,b) in r.image.chunks_exact(4).zip(reference.chunks_exact(4)){
            let (ax,bx)=(a[3]>8,b[3]>8);both+=i32::from(ax&&bx);any+=i32::from(ax||bx);
        }
        both as f32/any.max(1) as f32
    }
    pub(super) fn raster_state(&self)->Option<(Pos2,[usize;2],usize,bool)>{
        let r=self.frame.as_ref()?; Some((r.pos,r.size,r.image.chunks_exact(4).filter(|p|p[3]>8).count(),self.done))
    }
}
impl Flight{
    pub fn new(start:Pos2,angle:f32)->Self{
        Self{start,angle,created:Instant::now(),first:None,frame:None,done:false}
    }
}
const DURATION:f32=0.25;
fn ease(t:f32)->f32{let x=t.clamp(0.,1.); x*x*x*(x*(x*6.-15.)+10.)}
impl DropModel{
    pub fn handoff_expired(&self)->bool{
        self.dressing.flight.as_ref().is_none_or(|f| f.created.elapsed()>Duration::from_secs(2))
    }
    // Geometry is indexed in the same source triangle order as the captured UVs.
    // Rebuild only this small shoe at current viewpoint; do not linearly morph
    // two screen silhouettes (which implodes a shoe rotated by 180 degrees).
    pub fn prepare_dressing(&mut self,frame:&Model,v:View,origin:Pos2,dpi:f32,tex:&ShoeTextures,gpu:Option<&ShoeGpu<'_>>){

        self.rescale(v,dpi,tex,gpu);
        self.prepare_dressing_with(frame,v,origin,dpi,tex,gpu,Instant::now());
    }
    pub(super) fn prepare_dressing_at(&mut self,frame:&Model,v:View,origin:Pos2,dpi:f32,tex:&ShoeTextures,now:Instant){
        self.prepare_dressing_with(frame,v,origin,dpi,tex,None,now);
    }
    pub(super) fn prepare_dressing_with(&mut self,frame:&Model,v:View,origin:Pos2,dpi:f32,tex:&ShoeTextures,gpu:Option<&ShoeGpu<'_>>,now:Instant){
        let Some(f)=self.dressing.flight.as_mut() else{return};
        if self.dressing.handoff{return;}
        let live=&frame.equip_shell[self.side];
        if live.len()!=self.captured.len()*3 || live.is_empty() || dpi<=0. {return;}
        let start=*f.first.get_or_insert(now);
        let t=(now.saturating_duration_since(start).as_secs_f32()/DURATION).min(1.);
        let k=ease(t);
        let src_q=Quat::from_rotation_z(-f.angle)*self.capture_view.rot();
        let dst_q=v.rot();
        let rot=src_q.slerp(dst_q,k);
        let dpi_ratio=dpi/self.scale;
        let target_scale=v.scale*dpi_ratio;
        let render_scale=self.capture_view.scale+(target_scale-self.capture_view.scale)*k;
        let from_render=dst_q.inverse()*rot;
        let mut current=egui::Rect::NOTHING;let mut target=egui::Rect::NOTHING;

        self.shell.force_eager_faces();
        for (i,(face,stored)) in self.shell.eager_faces.iter_mut().zip(&self.captured).enumerate(){
            for j in 0..3{
                let p=live[3*i+j];let q=dst_q*p;
                let dst=Pos2::ZERO+((origin+v.center.to_vec2()).to_vec2()+egui::vec2(q.x,-q.y)*v.scale)*dpi_ratio;
                target.extend_with(dst);
                let world=stored[j].lerp(p,k);face.vertices[j]=from_render*world;
                let q=rot*world;current.extend_with(Pos2::ZERO+egui::vec2(q.x,-q.y)*render_scale);
            }
            // Rotate the stored smooth normals with the actual changing shoe instead
            // of keeping an old highlight glued in screen space during the 250ms fit.
            if let (Some(t),Some(ns))=(self.shell.fragment_faces.get_mut(i),self.captured_normals.get(i)){
                let basis=|p:[Vec3;3]|{
                    let x=(p[1]-p[0]).try_normalize()?;
                    let z=x.cross(p[2]-p[0]).try_normalize()?;
                    Some(glam::Mat3::from_cols(x,z.cross(x),z))
                };
                if let (Some(a),Some(b))=(basis(*stored),basis(face.vertices)){
                    let r=b*a.transpose();t.normals=ns.map(|n|(r*n).normalize_or_zero());
                }
            }
        }
        if !current.is_positive() || !target.is_positive() || !current.is_finite() || !target.is_finite(){return;}
        let mut center=f.start.lerp(target.center(),k);
        // Brief approach from toe towards heel. The arc is bounded by the actual
        // photographed shoe, never a fixed number of pixels at all model sizes.
        if let Some((ank,toe,_))=frame.feet[self.side]{
            let d=dst_q*(toe-ank);let toes=egui::vec2(d.x,-d.y).normalized();
            center+=(toes*0.12+egui::vec2(0.,0.04))*target.size().length().min(160.)*(4.*k*(1.-k));
        }
        // Keep a tight DIB even when avatar orientation/monitor DPI changed
        // after detachment. Reuse its original square whenever it still fits.
        let need=current.size()*self.scale+egui::vec2(4.,4.);
        let size=[self.pixels[0].max(need.x.ceil() as usize).min(1024),self.pixels[1].max(need.y.ceil() as usize).min(1024)];
        let half=egui::vec2(size[0] as f32,size[1] as f32)/(self.scale*2.);
        let mut view=v;view.scale=render_scale;view.center=Pos2::ZERO+half-current.center().to_vec2();
        let pos=center-half;
        let image=if self.gpu_captured{
            // A GPU prop never changes to approximate CPU colours while visible.
            // If capture failed temporarily, retry on the next frame and preserve
            // the existing bounded handoff timeout.
            let Some(image)=gpu.and_then(|g|g.capture(&self.shell,view,size,self.scale))
                .filter(|v|v.chunks_exact(4).any(|p|p[3]>8)) else{return;};image
        }else{raster(&self.shell,view,size,self.scale,tex)};
        f.frame=Some(DockRaster{pos,size,image});
        f.done=t>=1.;
    }
    #[cfg(all(feature="desktop",target_os="windows"))]
    pub(super) fn show_flight(&mut self,ctx:&egui::Context,now:Instant)->super::PropEvent{
        use super::PropEvent;
        let f=self.dressing.flight.as_mut().unwrap();
        if let Some(r)=f.frame.take(){
            let pt=[(r.pos.x*self.scale).round() as i32,(r.pos.y*self.scale).round() as i32];
            if !self.window.as_mut().unwrap().present_frame(pt,r.size,&r.image){return PropEvent::MoveFailed;}
            if f.done {self.dressing.handoff=true;return PropEvent::Equipped;}
        }else if now.saturating_duration_since(f.created)>Duration::from_secs(2){
            // The chosen target disappeared before geometry could be sampled.
            // Never equip a different leg or silently drop a live shoe in another scene.
            return PropEvent::MoveFailed;
        }
        ctx.request_repaint_after(Duration::from_millis(12));
        PropEvent::Visible
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn preview_requires_return_not_original_grab_or_wrong_side_and_has_hysteresis(){
        let t=FootTargets{feet:[Some((egui::pos2(20.,50.),egui::pos2(20.,56.),10.)),Some((egui::pos2(50.,50.),egui::pos2(50.,56.),10.))]};
        let p=|x|egui::pos2(x,50.);
        let mut f=Dressing{leaving:true,..Default::default()};
        f.track(0,p(21.),t);assert!(!f.preview);
        f.track(0,p(-20.),t);assert!(!f.preview && !f.leaving);
        f.track(0,p(49.),t);assert!(!f.preview);
        f.track(0,p(35.),t);assert!(!f.preview,"equidistant overlap is ambiguous");
        f.track(0,p(20.),t);assert!(f.preview);
        f.track(0,p(1.),t);assert!(f.preview,"exit shell prevents flicker");
        f.track(0,p(-5.),t);assert!(!f.preview);
        f.track(0,p(1.),t);assert!(!f.preview,"enter shell is smaller");
        f.track(0,p(30.),t);assert!(f.preview);
        f.track(0,p(42.),t);assert!(!f.preview,"wrong foot must win even inside exit band");
    }
}
