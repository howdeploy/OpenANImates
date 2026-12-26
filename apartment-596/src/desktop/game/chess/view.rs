use super::*;
use eframe::egui::{self, Align2, Color32 as Ink, FontId, Key, Pos2, Rect, vec2};

fn label(ru:&'static str,en:&'static str) -> &'static str { if russian() { ru } else { en } }

impl Chess {
    pub fn orbit_input(&mut self,ctx:&egui::Context,dt:f32) {
        if !self.active || self.promotion.is_some() { return; }
        ctx.input(|i| {
            if i.key_pressed(Key::R) {
                self.orbit=0.;
                self.elevation=0.76;
                self.distance=0.75;
            }
            let axis=|a,b| i.key_down(a) as i32 as f32-i.key_down(b) as i32 as f32;
            let drag=if i.pointer.secondary_down() || i.pointer.middle_down() {
                i.pointer.delta()*0.005
            } else { egui::Vec2::ZERO };
            self.orbit=(self.orbit-drag.x+dt*axis(Key::ArrowLeft,Key::ArrowRight)*1.42).clamp(-1.32,1.32);
            self.elevation=(self.elevation+drag.y+dt*axis(Key::ArrowUp,Key::ArrowDown)).clamp(0.39,1.48);
            self.distance=(self.distance*(-i.smooth_scroll_delta.y*0.0016).exp()).clamp(0.61,1.23);
        });
        if ctx.input(|i| i.pointer.secondary_down() || i.pointer.middle_down()) {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        }
    }

    pub fn camera(&self,eye:Vec3,rotation:Quat,fov:f32,aspect:f32) -> (Vec3,Mat4) {
        let t=smooth((self.zoom*2.).min(1.));
        let close=smooth((self.zoom*2.-1.).max(0.));
        let target=centre()+Vec3::Y*(0.401-0.352*close);
        let establish=if self.side==0. { -0.32 } else { 0.32 };
        let yaw=establish+(self.orbit-establish)*close;
        let elevation=0.276+(self.elevation-0.276)*close;
        let above=self.orientation()*Quat::from_rotation_y(yaw)*Quat::from_rotation_x(-elevation);
        // Keep the eye on this side of the wall even when swinging toward the shelf.
        let ray=above*Vec3::Z;
        let distance=1.095+(self.distance-1.095)*close;
        let radius=distance.min((2.83-target.x)/ray.x.max(0.001));
        let at=eye.lerp(target+ray*radius,t);
        let facing=rotation.slerp(above,t);
        let fit=(0.678-0.228*close)*(1./aspect.min(1.)).max(distance/radius);
        let angle=fov+(2.*fit.atan()-fov)*t;
        let projection=Mat4::perspective_rh_gl(angle,aspect,0.035,96.);
        (at,projection*Mat4::from_rotation_translation(facing,at).inverse())
    }

    fn square_under(&self,rect:Rect,matrix:Mat4,pos:Pos2) -> Option<Square> {
        let p=(pos-rect.center())*2.;
        let ndc=vec3(p.x/rect.width(),-p.y/rect.height(),0.);
        let inv=matrix.inverse();
        let start=inv.project_point3(ndc-Vec3::Z);
        let dir=(inv.project_point3(ndc)-start).normalize_or_zero();
        if dir.y>=-0.00001 { return None; }
        // A crown can project over the next rank. Pick the nearest solid
        // before falling back to the ray through an empty square.
        let mut nearest=f32::INFINITY;
        let mut hit=None;
        for sq in self.board.occupied() {
            let piece=self.board.piece_on(sq)?;
            let height:f32=[0.039,0.058,0.059,0.046,0.065,0.074][piece as usize];
            let base=centre()+self.orientation()*square_at(sq)+Vec3::Y*if self.picked==Some(sq) { 0.009 } else { 0. };
            for (y,radius) in [(0.007,0.014),(height*0.49,0.009),(height-0.01,0.011)] {
                let offset=base+Vec3::Y*y-start;
                let distance=offset.dot(dir);
                let discriminant=radius*radius-(offset-dir*distance).length_squared();
                if discriminant>=0. && distance>0. && distance-discriminant.sqrt()<nearest {
                    nearest=distance-discriminant.sqrt();
                    hit=Some(sq);
                }
            }
        }
        if hit.is_some() { return hit; }
        let point=self.orientation().inverse()*(start+dir*((centre().y+0.026-start.y)/dir.y)-centre());
        let file=point.x/PITCH+4.;
        let rank=4.-point.z/PITCH;
        if !(0.0..8.0).contains(&file) || !(0.0..8.0).contains(&rank) { return None; }
        Some(Square::index(rank as usize*8+file as usize))
    }

    fn promotion_box(rect:Rect,index:usize) -> Rect {
        let width=(rect.width()/4.-8.).clamp(54.,104.);
        Rect::from_center_size(rect.center()+vec2((index as f32-1.5)*(width+4.),0.),vec2(width,44.))
    }

    pub fn input(&mut self,ctx:&egui::Context,rect:Rect,matrix:Mat4) {
        self.hover=None;
        if !self.active || self.zoom<1. || !self.seated ||
            ctx.input(|i| i.pointer.secondary_down() || i.pointer.middle_down()) { return; }
        let (pos,click)=ctx.input(|i| (i.pointer.hover_pos(),i.pointer.primary_clicked()));
        if self.status!=GameStatus::Ongoing {
            if ctx.input(|i| i.key_pressed(Key::N)) {
                *self=Self { open:1.,active:true,seated:true,zoom:1.,side:self.side,
                    orbit:self.orbit,elevation:self.elevation,distance:self.distance,..Default::default() };
            }
            return;
        }
        if !self.playable() || self.agent_turn() { return; }
        if self.promotion.is_some() {
            for (i,key) in [Key::Num1,Key::Num2,Key::Num3,Key::Num4].into_iter().enumerate() {
                let over=pos.is_some_and(|p| Self::promotion_box(rect,i).contains(p));
                if over { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                if (over && click) || ctx.input(|input| input.key_pressed(key)) {
                    self.promote(PROMOTIONS[i]);
                    break;
                }
            }
        } else {
            self.hover=pos.and_then(|p| self.square_under(rect,matrix,p));
            if self.hover.is_some() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
            if click { self.pick(self.hover); }
        }
    }

    fn title(&self) -> &'static str {
        if !self.seated { return label("Агент садится за стол","Waiting for your companion"); }
        match self.status {
            GameStatus::Won if self.board.side_to_move()==Color::Black=>label("Мат. Ты выиграл","Checkmate. You won"),
            GameStatus::Won=>label("Мат. Победа агента","Checkmate. Companion wins"),
            GameStatus::Drawn=>label("Ничья","Draw"),
            _ if self.promotion.is_some()=>label("Выбери фигуру","Choose a piece"),
            _ if self.board.side_to_move()==Color::Black=>label("Ход агента","Companion's turn"),
            _ if !self.board.checkers().is_empty()=>label("Шах. Твой ход","Check. Your turn"),
            _=>label("Твой ход","Your turn"),
        }
    }

    pub fn hud(&self,ui:&egui::Ui,rect:Rect) {
        if !self.active || self.zoom<0.45 { return; }
        let p=ui.painter();
        let base=Ink::from_rgba_unmultiplied(19,22,32,231);
        let ivory=Ink::from_rgb(255,244,218);
        let gold=Ink::from_rgb(253,202,122);
        let head=rect.center_top()+vec2(0.,31.);
        let status=if self.notation.is_empty() { self.title().to_owned() }
            else { format!("{}   ·   {}",self.title(),self.notation) };
        let row=|text:&str,at:Pos2,sz:f32,color:Ink| {
            let galley=p.layout_no_wrap(text.into(),FontId::proportional(sz),color);
            let area=Rect::from_center_size(at,galley.size()+vec2(32.,15.));
            p.rect_filled(area,10.,base);
            p.galley(at-galley.size()*0.5,galley,color);
        };
        row(&status,head,17.,ivory);
        let tip=if !self.seated {
            label("Esc   В комнату","Esc   Back to room")
        } else if self.status!=GameStatus::Ongoing {
            label("N   Новая партия       Esc   В комнату","N   New game       Esc   Back to room")
        } else if self.promotion.is_some() {
            label("1–4   Выбрать фигуру       Esc   Назад","1–4   Promote to       Esc   Back")
        } else {
            label("ЛКМ  Ход     ПКМ  Обзор     Колесо  Зум     R  Сброс     Esc  Выход",
                  "Click  Move     RMB  Orbit     Wheel  Zoom     R  Reset     Esc  Leave")
        };
        row(tip,rect.center_bottom()-vec2(0.,29.),14.,ivory);
        if self.promotion.is_some() {
            for (i,title) in [label("Ферзь","Queen"),label("Ладья","Rook"),label("Слон","Bishop"),label("Конь","Knight")].iter().enumerate() {
                let area=Self::promotion_box(rect,i);
                let highlighted=ui.input(|input| input.pointer.hover_pos().is_some_and(|pt| area.contains(pt)));
                p.rect_filled(area,9.,if highlighted { gold } else { base });
                p.text(area.center(),Align2::CENTER_CENTER,format!("{}  {}",i+1,title),
                    FontId::proportional(14.),if highlighted { Ink::BLACK } else { ivory });
            }
        }
    }

    pub fn back(&mut self) {
        if self.promotion.take().is_none() { self.exit(); }
    }
}
