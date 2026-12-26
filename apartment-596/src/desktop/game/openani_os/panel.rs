use super::{Desktop,Display,exit,home,launcher,other,point,task,tr,WIDTH};
use eframe::egui::{self, Align2,Color32 as Ink,FontId,Pos2,Rect,Stroke,vec2};

fn terminal_icon(p:&egui::Painter,icon:Rect) {
    let s=icon.width()/62.;
    let at=|x,y|icon.center()+vec2(x,y)*s;
    p.rect_filled(icon,15.*s,Ink::from_rgb(20,36,51));
    let stroke=Stroke::new(4.1*s,Ink::from_rgb(141,236,206));
    p.line_segment([at(-15.,-11.),at(-4.,-1.)],stroke);
    p.line_segment([at(-4.,-1.),at(-15.,9.)],stroke);
    p.line_segment([at(0.,10.),at(15.,10.)],stroke);
}

impl Desktop {
    pub(in crate::ui::game) fn phone_home(&self,ui:&egui::Ui,glass:Rect,hour:f32)->bool {
        let p=ui.painter().with_clip_rect(glass);
        let s=glass.width()/720.;
        let at=|x,y|glass.min+vec2(x,y)*s;
        let font=|size:f32|FontId::proportional(size*s);
        let white=Ink::from_rgb(248,251,255);
        let minutes=(hour*60.).round() as u32%1440;
        let time=format!("{:02}:{:02}",minutes/60,minutes%60);
        p.text(at(360.,95.),Align2::CENTER_CENTER,"OpenANI OS",font(30.),white);
        p.text(at(360.,222.),Align2::CENTER_CENTER,time,font(152.),white);
        let cell=Rect::from_center_size(at(209.,983.),vec2(235.,226.)*s);
        let tap=ui.interact(cell,ui.id().with("phone-canvas"),egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let pressed=tap.is_pointer_button_down_on();
        let size=if pressed {129.} else if tap.hovered() {154.} else {144.};
        let icon=Rect::from_center_size(at(209.,950.),vec2(size,size)*s);
        p.rect_filled(icon.translate(vec2(0.,9.*s)),35.*s,Ink::from_black_alpha(54));
        terminal_icon(&p,icon);
        let rim=if tap.hovered() {Ink::from_rgb(156,255,225)} else {Ink::from_white_alpha(93)};
        p.rect_stroke(icon,35.*s,Stroke::new(if tap.hovered() {4.*s} else {2.*s},rim),egui::StrokeKind::Inside);
        let label=if self.error.is_some() {tr("Повторить","Retry")} else {"CanvasTTY"};
        p.text(at(209.,1063.),Align2::CENTER_CENTER,label,font(34.),white);
        if let Some(message)=&self.error {
            let text=p.layout(message.clone(),font(29.),white,572.*s);
            let bounds=Rect::from_center_size(at(360.,654.),text.size());
            p.rect_filled(bounds.expand(24.*s),29.*s,Ink::from_black_alpha(195));
            p.galley(bounds.min,text,white);
        }
        if pressed {
            if let Some(finger)=tap.interact_pointer_pos() {
                p.circle_filled(finger,29.*s,Ink::from_white_alpha(62));
                p.circle_stroke(finger,29.*s,Stroke::new(2.*s,white));
            }
        }
        p.text(at(360.,1201.),Align2::CENTER_CENTER,tr("Esc   Опустить","Esc   Lower"),font(25.),white);
        p.rect_filled(Rect::from_center_size(at(360.,1253.),vec2(202.,8.)*s),4.*s,white);
        tap.clicked()
    }

    pub(in crate::ui::game) fn paint(&self,p:&egui::Painter,rect:Rect,i:Display,uv:Pos2,can_swap:bool) {
        let scale=rect.width()/WIDTH as f32;
        let pos=|x,y|rect.min+vec2(x,y)*scale;
        let area=|r:Rect| Rect::from_min_size(pos(r.left(),r.top()),r.size()*scale);
        let cursor=point(uv);
        let white=Ink::from_rgb(248,250,255);
        let mint=Ink::from_rgb(141,236,206);
        let low=Ink::from_rgb(178,199,221);
        let ink=Ink::from_rgb(20,36,51);
        let font=|s:f32| FontId::proportional(s*scale);
        let showing=self.picture(i).is_some();
        let launch=self.on(i) && !showing;
        if !showing {
            let display=match i {
                Display::Phone=>tr("СМАРТФОН","PHONE"),
                Display::Monitor(0)=>tr("МОНИТОР  01","DISPLAY  01"),
                Display::Monitor(_)=>tr("МОНИТОР  02","DISPLAY  02"),
            };
            p.circle_filled(pos(88.,142.),5.*scale,mint);
            p.text(pos(107.,142.),Align2::LEFT_CENTER,display,FontId::monospace(17.*scale),mint);
            p.text(pos(78.,204.),Align2::LEFT_CENTER,"OpenANI OS",font(61.),white);

            let card=area(launcher());
            let hot=launcher().contains(cursor);
            p.rect_filled(card.translate(vec2(0.,6.)*scale),20.*scale,Ink::from_black_alpha(32));
            p.rect_filled(card,20.*scale,if hot {white} else {Ink::from_rgb(231,241,247)});
            let icon=Rect::from_center_size(pos(130.,339.),vec2(62.,62.)*scale);
            terminal_icon(p,icon);
            let action=if launch {tr("Открываю…","Opening…")}
                else if self.error.is_some() {tr("Повторить","Retry")}
                else if self.client.is_some() {tr("Развернуть здесь","Resume here")}
                else {tr("Открыть терминал","Open terminal")};
            p.text(pos(182.,322.),Align2::LEFT_CENTER,"CanvasTTY",font(25.),ink);
            p.text(pos(182.,353.),Align2::LEFT_CENTER,action,font(17.),Ink::from_rgb(66,91,111));
            let x=if hot {399.} else {395.};
            for d in [-8.,8.] {
                p.line_segment([pos(x,339.+d),pos(x+8.,339.)],Stroke::new(2.5*scale,ink));
            }
            if launch && self.client.as_ref().is_some_and(|c|c.waiting()) {
                p.text(pos(84.,446.),Align2::LEFT_CENTER,
                    tr("Подтверди подключение в окне CanvasTTY","Approve the connection in CanvasTTY"),font(25.),mint);
            } else if let Some(message)=&self.error {
                let galley=p.layout(message.clone(),font(19.),Ink::from_rgb(255,224,202),525.*scale);
                let at=pos(96.,424.);
                p.rect_filled(Rect::from_min_size(at,galley.size()).expand(15.*scale),
                    12.*scale,Ink::from_rgba_unmultiplied(44,30,39,231));
                p.galley(at,galley,white);
            }
        }

        let button=|bounds:Rect,label:&str,lit:bool|{
            let cell=area(bounds);
            let hover=bounds.contains(cursor);
            if hover || lit {
                p.rect_filled(cell,7.*scale,if hover {Ink::from_rgb(52,70,89)} else {Ink::from_rgb(34,53,68)});
            }
            p.text(cell.center(),Align2::CENTER_CENTER,label,font(17.),if lit || hover {mint} else {white});
        };
        if i==Display::Phone {
            button(home(),tr("На главный","Home"),false);
            p.text(pos(204.,698.),Align2::LEFT_CENTER,"CanvasTTY",font(17.),white);
            if home().contains(cursor) || exit().contains(cursor) {
                p.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        } else {
            button(home(),"OpenANI OS",!showing);
            button(task(),"CanvasTTY",showing);
        }
        if self.client.is_some() {
            p.circle_filled(pos(if i==Display::Phone {190.} else {201.},698.),3.8*scale,mint);
        }
        if showing {
            p.text(pos(630.,698.),Align2::CENTER_CENTER,tr("Shift + Esc   ·   Esc в приложении","Shift + Esc   ·   Send Esc"),
                font(15.),low);
        }
        if can_swap {
            button(other(),if i==Display::Monitor(0) {tr("Монитор 2  →","Display 2  →")} else {tr("←  Монитор 1","←  Display 1")},false);
        }
        button(exit(),if i==Display::Phone {tr("Опустить   Esc","Lower   Esc")} else {tr("В комнату   Esc","Room   Esc")},false);
    }
}
