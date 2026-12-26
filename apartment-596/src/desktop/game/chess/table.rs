use super::*;
use std::f32::consts::{FRAC_PI_2,PI};

#[derive(Clone,PartialEq)]
pub(in crate::ui::game) struct Pieces {
    pub data:[f32;128],
    pub batches:[(i32,i32);6],
}

pub(in crate::ui::game) struct Layout {
    pub base:Mat4,
    pub lid:Mat4,
    pub pieces:Pieces,
    pub targets:[i32;8],
    pub marks:[f32;4],
    pub check:i32,
}

impl Chess {
    pub(super) fn orientation(&self) -> Quat {
        Quat::from_rotation_y(self.side*smooth(self.open))
    }

    pub(super) fn black_move(&self) -> bool {
        self.history.last().is_some_and(|p| p.side_to_move()==Color::Black)
    }

    pub(super) fn landing(&self) -> f32 { TRAVEL+if self.black_move() { REACH } else { 0. } }

    fn travel_point(&self,from:Square,to:Square,piece:Piece) -> Vec3 {
        let t=smooth((1.+(self.elapsed-self.landing())/TRAVEL).clamp(0.,1.));
        let mut p=square_at(from).lerp(square_at(to),t);
        p.y+=if piece==Piece::Knight { 0.077 } else { 0.029 }*(PI*t).sin();
        p
    }

    // Both scripted replies and DSH use the piece's actual flight path.
    pub(in crate::ui::game) fn hand_target(&self) -> Option<(Vec3,f32,f32)> {
        if !self.black_move() || self.elapsed>=self.landing()+RELEASE { return None; }
        let old=self.history.last()?;
        let m=self.last?;
        let to=destination(old,m);
        let piece=self.board.piece_on(to)?;
        let mut p=self.travel_point(m.from,to,piece);
        let grip_height=[0.031,0.043,0.047,0.035,0.052,0.057][piece as usize];
        let approach=smooth((self.elapsed/REACH).clamp(0.,1.));
        let release=smooth(((self.elapsed-self.landing())/RELEASE).clamp(0.,1.));
        let weight=approach-release;
        let pinch=smooth(((self.elapsed-REACH+0.12)/0.12).clamp(0.,1.))
            *(1.-smooth(((self.elapsed-self.landing())/0.115).clamp(0.,1.)));
        p.y+=grip_height+0.145*(PI*weight).sin();
        Some((centre()+self.orientation()*p,weight,pinch))
    }

    pub fn hit_box(&self,at_table:bool) -> (Vec3,Vec3) {
        if !at_table { return (Room::game_at(2,false),vec3(0.034,0.193,0.1)); }
        if self.open<0.5 { (Room::game_at(2,true),vec3(0.193,0.035,0.098)) }
        else { (centre()+Vec3::Y*0.049,vec3(0.193,0.052,0.193)) }
    }

    pub fn lid(&self) -> Mat4 {
        let angle=PI*(1.-smooth(((self.open-0.09)/0.58).clamp(0.,1.)));
        let pivot=Mat4::from_translation(Vec3::Y*HINGE);
        pivot*Mat4::from_rotation_x(angle)*Mat4::from_translation(-Vec3::Y*HINGE)
    }

    pub fn base(case:Mat4) -> Mat4 {
        case*Mat4::from_rotation_z(FRAC_PI_2)*Mat4::from_translation(vec3(0.,-HINGE,-0.096))
    }

    fn from_for(&self, sq:Square, piece:Piece) -> Option<Square> {
        let previous=self.history.last()?;
        let m=self.last?;
        let to=destination(previous,m);
        if sq==to { return Some(m.from); }
        if to!=m.to && piece==Piece::Rook {
            let file=if m.from<m.to { File::F } else { File::D };
            if sq==Square::new(file,m.from.rank()) { return Some(m.to); }
        }
        None
    }

    pub fn layout(&self,case:Mat4) -> Layout {
        let base=Self::base(case)*Mat4::from_quat(self.orientation());
        let mut layout=Layout { base,lid:base*self.lid(),
            pieces:Pieces { data:[0.;128],batches:[(0,0);6] },
            targets:[0;8],marks:[-1.;4],check:-1 };
        if self.open<0.67 { return layout; }
        let mut i=0;
        for piece in PIECES {
            let first=i;
            for sq in self.board.pieces(piece) {
                let mut p=square_at(sq);
                let mut scale=smooth(((self.open-0.67-0.011*sq.rank() as usize as f32)/0.25).clamp(0.,1.));
                if self.elapsed<self.landing() {
                    if let Some(from)=self.from_for(sq,piece) {
                        p=self.travel_point(from,sq,piece);
                    }
                }
                if Some(sq)==self.picked { p.y+=0.009; }
                if self.board.color_on(sq)==Some(Color::Black) { scale= -scale; }
                layout.pieces.data[i*4..i*4+4].copy_from_slice(&p.extend(scale).to_array());
                i+=1;
            }
            layout.pieces.batches[piece as usize]=(first as i32,(i-first) as i32);
        }
        if let Some(picked)=self.picked {
            layout.marks[0]=picked as usize as f32;
            for &m in &self.legal {
                if m.from==picked {
                    let sq=destination(&self.board,m);
                    layout.targets[sq.rank() as usize]|=1<<(sq.file() as usize);
                }
            }
        }
        if let Some(hover)=self.hover { layout.marks[1]=hover as usize as f32; }
        if let (Some(m),Some(previous))=(self.last,self.history.last()) {
            layout.marks[2]=m.from as usize as f32;
            layout.marks[3]=destination(previous,m) as usize as f32;
        }
        if !self.board.checkers().is_empty() { layout.check=self.board.king(self.board.side_to_move()) as i32; }
        layout
    }
}

impl Room {
    pub(in crate::ui::game) fn fold_board(&mut self,open:bool,prev:f32,time:f32,end:f32) {
        let mark=if open {end*0.67} else {end*0.91};
        if prev<0.16 && time>=0.16 { self.sound("GameBox",centre()); }
        if prev<mark && time>=mark { self.sound("BookSetDownDeskSoft",centre()); }
        self.chess.open=if open { time/end } else { 1.-time/end };
        if time>=end && open { self.start_chess(false); }
    }
}
