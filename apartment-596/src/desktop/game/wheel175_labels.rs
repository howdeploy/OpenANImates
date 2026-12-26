//! Glyph-safe wheel text. Paint only; never participates in selection.
use super::{direction, egui, vec2, Color, FontId, Pos2, Rect, Vec2};
use egui::{Galley, Id, Painter};
use std::sync::Arc;

#[derive(Clone)]
struct Placed {
    /// Offset from the center of the wheel, not from the window.
    origin: Vec2,
    galley: Arc<Galley>,
}

impl Placed {
    fn ink(&self)->Rect{self.galley.mesh_bounds.translate(self.origin)}
    fn show(&self,p:&Painter,c:Pos2,ink:Color){p.galley(c+self.origin,self.galley.clone(),ink);}
}

#[derive(Clone)]
struct Cached {
    text:String,
    short:String,
    shape:[u32;8],
    value:Option<Placed>,
}

fn cached(p:&Painter,id:Id,text:&str,short:&str,shape:[u32;8],f:impl FnOnce()->Option<Placed>)->Option<Placed>{
    if let Some(entry)=p.ctx().data(|d|d.get_temp::<Cached>(id)){
        if entry.shape==shape && entry.text==text && entry.short==short{return entry.value;}
    }
    let value=f();
    p.ctx().data_mut(|d|d.insert_temp(id,Cached{text:text.into(),short:short.into(),shape,value:value.clone()}));
    value
}

fn rect_valid(r:Rect)->bool{
    r.is_positive() && r.min.x.is_finite() && r.min.y.is_finite() && r.max.x.is_finite() && r.max.y.is_finite()
}

fn corners(r:Rect)->[Vec2;4]{
    [r.left_top(),r.right_top(),r.left_bottom(),r.right_bottom()].map(Pos2::to_vec2)
}

fn circle_contains(r:Rect,radius:f32)->bool{
    rect_valid(r) && radius>0. && corners(r).into_iter().all(|p|p.length_sq()<=radius*radius)
}

#[derive(Clone, Copy)]
struct Slice{
    inner:f32,outer:f32,radial:Vec2,tangent:Vec2,sin_half:f32,cos_half:f32,pad:f32,
}
impl Slice {
    fn new(inner:f32,outer:f32,angle:f32,span:f32,scale:f32)->Self{
        let radial=direction(angle);
        let (sin_half,cos_half)=(span*0.5).sin_cos();
        Self{inner,outer,radial,tangent:vec2(-radial.y,radial.x),sin_half,cos_half,pad:(1.6*scale).max(0.8)}
    }
    fn contains(self,r:Rect)->bool{
        if !rect_valid(r){return false;}
        // The outer disk and the two wedge half-planes are convex. The inner
        // disk is not: inspect the closest point on the entire text rectangle,
        // otherwise a long strip can bridge the hole with all corners outside.
        let r=r.expand(self.pad);
        if !circle_contains(r,self.outer){return false;}
        let nearest=vec2(0.0_f32.clamp(r.min.x,r.max.x),0.0_f32.clamp(r.min.y,r.max.y));
        if nearest.length_sq()<self.inner*self.inner{return false;}
        corners(r).into_iter().all(|p|p.dot(self.radial)*self.sin_half>=p.dot(self.tangent).abs()*self.cos_half)
    }
}

fn layout(p:&Painter,text:&str,size:f32,width:f32,rows:usize)->Arc<Galley>{
    // Placeholder ink makes font measurements stable while the radial fades
    // and focus color changes. Egui caches identical underlying layout jobs too.
    let mut j=egui::text::LayoutJob::simple(text.into(),FontId::proportional(size),Color::PLACEHOLDER,width);
    j.halign=egui::Align::Center;
    j.wrap.max_rows=rows;
    j.wrap.break_anywhere=false;
    p.layout_job(j)
}

fn place(g:&Arc<Galley>,anchor:Vec2)->Placed{
    Placed{origin:anchor-g.mesh_bounds.center().to_vec2(),galley:g.clone()}
}

fn intersect(a:Rect,b:Rect)->bool{rect_valid(a)&&rect_valid(b)&&a.intersects(b)}

fn try_caption(p:&Painter,s:Slice,text:&str,short:&str,scale:f32,mid:f32,icon:Rect,key:Rect,regular:bool)->Option<Placed>{
    let pos=s.radial*mid;
    let side=s.tangent;
    // Search near the icon. Prefer the established lower caption, but permit
    // a tiny radial/tangential nudge or an upper caption for tight wedges.
    let positions=[
        pos+vec2(0.,17.*scale),pos+vec2(0.,22.*scale),
        pos+vec2(-8.,19.)*scale,pos+vec2(8.,19.)*scale,
        pos+vec2(0.,26.)*scale,pos+vec2(0.,17.)*scale-s.radial*(8.*scale),
        pos+vec2(0.,17.)*scale+s.radial*(8.*scale),
        pos+vec2(0.,-29.)*scale,pos+vec2(0.,-34.)*scale,
        pos+side*(26.*scale),pos-side*(26.*scale),
        pos+side*(32.*scale),pos-side*(32.*scale),
        pos+s.radial*(26.*scale),pos-s.radial*(26.*scale),
    ];
    for label in [text,short]{
        if label.is_empty(){continue;}
        for point in if regular{[12.,11.,10.]}else{[11.,10.,9.]} {
            // These widths are candidates, not claims about how much fits.
            // Words are preserved; elided galleys don't pass even if narrower.
            for (max_width,n) in [(f32::INFINITY,1),(100.*scale,2),(75.*scale,2),(58.*scale,2)] {
                let g=layout(p,label,point*scale,max_width,n);
                if g.elided || g.rows.len()>2 || !rect_valid(g.mesh_bounds){continue;}
                for at in positions {
                    let q=place(&g,at);
                    let r=q.ink();
                    if s.contains(r) && !intersect(r,icon.expand(1.5*scale)) && !intersect(r,key.expand(scale)){return Some(q);}
                }
            }
        }
        if short==text{break;}
    }
    None
}

pub(super) fn sector(p:&Painter,c:Pos2,i:usize,count:usize,inner:f32,outer:f32,angle:f32,span:f32,scale:f32,
                    regular:bool,base_text:&str,short_text:&str,ink:Color,key_ink:Color){
    let shape=[inner.to_bits(),outer.to_bits(),angle.to_bits(),span.to_bits(),scale.to_bits(),count as u32,
        u32::from(regular),p.ctx().pixels_per_point().to_bits()];
    let s=Slice::new(inner,outer,angle,span,scale);
    let mid=(outer+inner)*0.5;
    let pos=s.radial*mid;
    let icon_side=((if regular{30.}else{33.})*scale).min(mid*span*0.72);
    let icon=Rect::from_center_size((pos-vec2(0.,if regular{11.*scale}else{0.})).to_pos2(),Vec2::splat(icon_side));
    let key=if regular || i<9 && count>1 && span*mid>66.*scale {
        let key_name=(i+1).to_string();
        cached(p,Id::new("wheel175-sector-key").with(i),&key_name,"",shape,||{
            let g=layout(p,&key_name,(if regular{9.5}else{10.5})*scale,f32::INFINITY,1);
            let primary=if regular{vec2(21.,-12.)}else{vec2(0.,24.)};
            for v in [primary,vec2(-21.,-12.),vec2(0.,24.),vec2(0.,-30.),s.tangent*24.,-s.tangent*24.]{
                let q=place(&g,pos+v*scale);
                if s.contains(q.ink()) && !intersect(q.ink(),icon.expand(scale)){return Some(q);}
            }
            None
        })
    }else{None};
    let reserved=key.as_ref().map_or(Rect::NOTHING,Placed::ink);
    if count>1{
        if let Some(q)=cached(p,Id::new("wheel175-sector-label").with(i),base_text,short_text,shape,
            ||try_caption(p,s,base_text,short_text,scale,mid,icon,reserved,regular)){
            q.show(p,c,ink);
        }
    }
    if let Some(q)=key{q.show(p,c,key_ink);}
}

fn centered(p:&Painter,text:&str,radius:f32,y:f32,pt:f32,w:f32,scale:f32,max_rows:usize,limit:f32)->Option<Placed>{
    // Asymmetric outlines (including descenders) still share a visual center.
    // Keep separate vertical lanes for object title, selected action and hint.
    for allow_elision in [false,true] {
        for s in [1.,0.94,0.86,0.78,0.71,0.64]{
            for trim in [1.,0.84,0.69]{
                let g=layout(p,text,pt*s*scale,w*trim*scale,max_rows);
                if (g.elided && !allow_elision) || g.rows.len()>max_rows || !rect_valid(g.mesh_bounds){continue;}
                let q=place(&g,vec2(0.,y*scale));
                let rr=q.ink().expand((1.6*scale).max(0.8));
                if circle_contains(rr,radius) && rr.height()<=2.*limit*scale{return Some(q);}
            }
        }
    }
    None
}

pub(super) fn center(p:&Painter,c:Pos2,lane:usize,radius:f32,y:f32,text:&str,pt:f32,w:f32,scale:f32,
                     max_rows:usize,limit:f32,ink:Color){
    let shape=[radius.to_bits(),y.to_bits(),pt.to_bits(),w.to_bits(),scale.to_bits(),max_rows as u32,
        limit.to_bits(),p.ctx().pixels_per_point().to_bits()];
    if let Some(q)=cached(p,Id::new("wheel175-center").with(lane),text,"",shape,
        ||centered(p,text,radius,y,pt,w,scale,max_rows,limit)){
        q.show(p,c,ink);
    }
}

#[cfg(any(feature="room-dev",test))]
pub(super) fn verify175(){
    use super::{angle,gutter,pitch};
    let p0=|min,max|Rect::from_min_max(min,max);
    let raw=Slice::new(90.,174.,0.,2.8,1.);
    // Corners alone all clear the inner radius; the middle of the lower edge does not.
    let bridge=p0(egui::pos2(-65.,-119.),egui::pos2(65.,-71.));
    assert!(corners(bridge).into_iter().all(|p|p.length()>90.) && !raw.contains(bridge));
    assert!(!raw.contains(p0(egui::pos2(-3.,-177.),egui::pos2(3.,-172.))));
    let narrow=Slice::new(91.,174.,0.,0.7,1.);
    assert!(!narrow.contains(p0(egui::pos2(59.,-129.),egui::pos2(71.,-121.))));
    let ctx=egui::Context::default();
    let _=ctx.run(egui::RawInput::default(),|ctx|{
        let painter=ctx.layer_painter(egui::LayerId::background());
        for sc in [0.58,0.84,1.,1.32] {
            let a=angle(2,1);
            let s=Slice::new(91.*sc,174.*sc,a,pitch(2)-gutter(pitch(2)),sc);
            let mid=132.5*sc;let pos=s.radial*mid;
            let icon=Rect::from_center_size((pos-vec2(0.,11.*sc)).to_pos2(),Vec2::splat(30.*sc));
            let key=Rect::from_center_size((pos+vec2(21.,-12.)*sc).to_pos2(),vec2(9.,13.)*sc);
            for (full,short) in [("Поставить пиццу","Печь пиццу"),("Bake pizza","Bake")]{
                let q=try_caption(&painter,s,full,short,sc,mid,icon,key,true).expect("oven sector has a readable caption");
                assert!(s.contains(q.ink()) && q.galley.rows.len()<=2 && !q.galley.elided);
                if sc>=0.84{assert_eq!(q.galley.job.text,full);}
                let q=centered(&painter,full,87.*sc,2.,19.,166.,sc,3,23.).expect("oven center label");
                assert!(circle_contains(q.ink(),87.*sc) && !q.galley.elided && q.galley.job.text==full);
            }
        }
        for count in [2,3,4,5,6,8,10]{
            for i in 0..count{
                let regular=count<=5;
                let (inn,out)=if regular{(91.,174.)}else{(99.,162.)};
                let a=angle(count,i);
                let sl=Slice::new(inn,out,a,pitch(count)-gutter(pitch(count)),1.);
                let mid=(inn+out)*0.5;
                let icon=Rect::from_center_size((sl.radial*mid-vec2(0.,if regular{11.}else{0.})).to_pos2(),Vec2::splat(30.));
                for text in ["Выключить экран","Задвинуть ящик","Stop sharing","Pick up dish","Закрыть холодильник","Tea"]{
                    if let Some(q)=try_caption(&painter,sl,text,"",1.,mid,icon,Rect::NOTHING,regular){
                        assert!(sl.contains(q.ink()) && !intersect(q.ink(),icon) && q.galley.rows.len()<=2);
                    }
                }
                let missing=try_caption(&painter,sl,"НеразрывноеСловоПревышающееРазмерЛюбойЯчейкиКолесаСовершенно","",1.,mid,icon,Rect::NOTHING,regular);
                assert!(missing.is_none(),"an impossible single word must not leak");
            }
        }
    });
    eprintln!("WHEEL175_LABEL_BOUNDS_OK RU/EN oven, center, title and glyph ink; wedge/annulus negatives; counts 2–10");
}

#[cfg(test)]
#[test]
fn wheel175_glyphs_fit_annular_sectors(){verify175();}
