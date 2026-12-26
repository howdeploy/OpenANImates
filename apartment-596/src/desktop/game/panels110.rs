//! Shared finish for small, explicitly opened apartment control surfaces.
use eframe::egui::{self, Color32 as C, Rect, Stroke, StrokeKind, vec2};

pub(super) const CREAM:C=C::from_rgb(255,249,237);
pub(super) const MUTED:C=C::from_rgb(177,181,164);
pub(super) const BRASS:C=C::from_rgb(218,187,135);
pub(super) const TEAL:C=C::from_rgb(46,68,63);
pub(super) const RAIL:C=C::from_rgb(62,75,66);

pub(super) fn dock(view:Rect,wanted:f32,height:f32)->Option<Rect>{
    if view.width()<220. || view.height()<height+24.{return None;}
    let width=wanted.min(view.width()-24.);
    let margin=(view.width()*0.023).clamp(12.,28.);
    let top=view.right_bottom()-vec2(width+margin,height+margin);
    Some(Rect::from_min_size(top,vec2(width,height)))
}

pub(super) fn shell(p:&egui::Painter,frame:Rect){
    p.rect_filled(frame.translate(vec2(0.,3.)),9.,C::from_black_alpha(72));
    p.rect_filled(frame,9.,C::from_rgba_unmultiplied(20,52,51,246));
    p.rect_stroke(frame,9.,Stroke::new(1.,C::from_rgb(80,88,69)),StrokeKind::Inside);
}

#[cfg(feature="room-dev")]
pub(super) fn verify(){
    use eframe::egui::{pos2,vec2};
    for (w,h) in [(242.,245.),(360.,520.),(1160.,720.),(1920.,1080.)]{
        let v=Rect::from_min_size(pos2(25.,36.),vec2(w,h));
        for (width,height) in [(304.,139.),(210.,72.)]{
            let p=dock(v,width,height).expect("valid compact panel");
            assert!(v.contains(p.min) && v.contains(p.max));
            assert!(p.right()>v.center().x+v.width()*0.35 && p.top()>v.top()+40.);
        }
    }
    eprintln!("PANELS110_OK compact dock fits small/large viewports");
}
