//! Menu coordinates and placement are independent of avatar camera/native resize.
use eframe::egui::{self, Pos2, Rect};

#[derive(Clone, Copy)]
pub(super) struct Anchor {
    local: Pos2,
    physical: Option<Pos2>,
}
impl Anchor {
    /// Preserve the user's actual screen click, including negative desktop
    /// coordinates. Other platforms may use a compositor-local anchor only.
    pub(super) fn capture(local:Pos2, screen:Rect, ppp:f32, origin:Option<[i32;2]>)->Self{
        let physical=origin.filter(|_|ppp.is_finite()&&ppp>0.&&local.is_finite()).map(|p|{
            egui::pos2(p[0] as f32,p[1] as f32)+(local-screen.min)*ppp
        });
        Self{local,physical}
    }
    pub(super) fn local(self,screen:Rect,ppp:f32,origin:Option<[i32;2]>)->Pos2{
        self.physical.zip(origin).filter(|_|ppp.is_finite()&&ppp>0.).map_or(self.local,|(p,o)|{
            screen.min+(p-egui::pos2(o[0] as f32,o[1] as f32))/ppp
        })
    }
}

/// menu_ui already places the group/submenu with an explicit bounded content
/// height and horizontal/vertical screen fit. Area's default second constraint
/// uses last frame's (possibly different submenu) size, not the current layout.
/// Keep exact positioning in the native Windows overlay; the rest of the
/// platform behavior is unchanged. Egui still clips the content to screen_rect.
pub(super) fn area(id:egui::Id,pos:Pos2,manual_fit:bool)->egui::Area{
    egui::Area::new(id).fixed_pos(pos).constrain(!manual_fit).order(egui::Order::Foreground)
}

#[cfg(all(feature="desktop",target_os="windows"))]
pub(super) fn opening(input:&egui::RawInput)->bool{
    input.events.iter().any(|e|match e{
        egui::Event::PointerButton{button:egui::PointerButton::Secondary,..}=>true,
        egui::Event::Key{key:egui::Key::F10,pressed:true,..}=>true,
        _=>false,
    })
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn physical_anchor_survives_client_origin_and_monitor_dpi_changes(){
        let screen=Rect::from_min_size(egui::pos2(5.,7.),egui::vec2(900.,940.));
        let click=egui::pos2(250.,350.);
        let a=Anchor::capture(click,screen,2.,Some([-821,-699]));
        let physical=egui::pos2(-821.,-699.)+(click-screen.min)*2.;
        for (origin,ppp) in [([0,0],2.),([-1600,200],1.25),([1840,0],1.),([-821,-699],2.)]{
            let l=a.local(screen,ppp,Some(origin));
            let x=egui::pos2(origin[0] as f32,origin[1] as f32)+(l-screen.min)*ppp;
            assert!((x-physical).length()<0.001);
        }
        assert_eq!(a.local(screen,1.,None),click);
        assert_eq!(Anchor::capture(click,screen,0.,Some([0,0])).local(screen,1.,Some([99,99])),click);
    }
    #[test] fn cached_large_popup_size_used_to_displace_first_reopen_frame(){
        let screen=Rect::from_min_size(Pos2::ZERO,egui::vec2(800.,500.));
        let target=egui::pos2(550.,380.);
        let run=|manual:bool|{
            let ctx=egui::Context::default();
            let id=egui::Id::new("popup with persistent previous size");
            let mut observed=Vec::new();
            for i in 0..5{
                let (bounds,pos,size)=if i<2{
                    (Rect::from_min_size(Pos2::ZERO,egui::vec2(1200.,900.)),
                      egui::pos2(40.,40.),egui::vec2(220.,420.))
                }else{(screen,target,egui::vec2(220.,80.))};
                let _=ctx.run(egui::RawInput{screen_rect:Some(bounds),time:Some(i as f64),..Default::default()},|ctx|{
                    let r=area(id,pos,manual).show(ctx,|ui|{
                        ui.allocate_exact_size(size,egui::Sense::hover());
                    }).response.rect;
                    if i>=2{observed.push(r);}
                });
            }
            observed
        };
        let old=run(false);
        assert!(old[0].min.distance(target)>100.,"test must reproduce old first-layout displacement");
        assert!(old[1].min.distance(target)<1.0,"old cached size settles on subsequent frame");
        println!("old cached popup first {:?}, settled {:?}, requested {:?}",old[0].min,old[1].min,target);
        for r in run(true){
            assert!(r.min.distance(target)<1.0,"anchor moved: {r:?}");
            assert!(screen.contains_rect(r),"current bounded popup fits without old automatic clamp: {r:?}");
        }
    }

    #[cfg(all(feature="desktop",target_os="windows"))]
    #[test] fn menu_opening_edges_only_suspend_optional_resize(){
        use egui::{Event,Modifiers,PointerButton,Key};
        let mut raw=egui::RawInput::default();
        for pressed in [true,false]{
            raw.events=vec![Event::PointerButton{pos:Pos2::ZERO,button:PointerButton::Secondary,pressed,modifiers:Modifiers::NONE}];
            assert!(opening(&raw));
            raw.events=vec![Event::PointerButton{pos:Pos2::ZERO,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE}];
            assert!(!opening(&raw));
        }
        raw.events=vec![Event::Key{key:Key::F10,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers::NONE}];
        assert!(opening(&raw));
        raw.events.clear();assert!(!opening(&raw));
    }
}
