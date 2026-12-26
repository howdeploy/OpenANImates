//! One game belongs to the physical case. Leaving the table, folding it and
//! putting it back on the shelf all preserve the position within this room.
use super::{Action, Mat4, Quat, Room, TABLE, Vec3, russian, smooth, vec3};
use cozy_chess::{Board, Color, File, GameStatus, Move, Piece, Square, util};
use std::sync::mpsc;

mod table;
mod view;
pub(super) use table::{Layout,Pieces};

const TRAVEL:f32=0.39;
const REACH:f32=0.54;
const RELEASE:f32=0.48;
const PITCH:f32=0.044;
const HINGE:f32=0.0265;
const PIECES:[Piece;6]=[Piece::Pawn,Piece::Knight,Piece::Bishop,Piece::Rook,Piece::Queen,Piece::King];
const PROMOTIONS:[Piece;4]=[Piece::Queen,Piece::Rook,Piece::Bishop,Piece::Knight];

fn centre() -> Vec3 { TABLE+vec3(0.052,0.,0.) }
fn square_at(sq:Square) -> Vec3 {
    vec3((sq.file() as i32 as f32-3.5)*PITCH,0.0261,(3.5-sq.rank() as i32 as f32)*PITCH)
}

fn moves(board:&Board) -> Vec<Move> {
    let mut list=Vec::with_capacity(36);
    board.generate_moves(|batch| { list.extend(batch); false });
    list
}

// The library internally represents castling as a king move onto its rook.
fn destination(board:&Board,m:Move) -> Square {
    if board.color_on(m.to)==Some(board.side_to_move()) {
        Square::new(if m.from<m.to { File::G } else { File::C },m.from.rank())
    } else { m.to }
}

fn insufficient(board:&Board) -> bool {
    if !(board.pieces(Piece::Pawn)|board.pieces(Piece::Rook)|board.pieces(Piece::Queen)).is_empty() { return false; }
    let knights=board.pieces(Piece::Knight);
    let bishops=board.pieces(Piece::Bishop);
    if knights.len()+bishops.len()<=1 { return true; }
    if !knights.is_empty() { return false; }
    let mut shades=0;
    for s in bishops { shades|=1<<((s.file() as usize+s.rank() as usize)%2); }
    shades!=3
}

pub(super) struct Chess {
    board: Board,
    history: Vec<Board>,
    status: GameStatus,
    legal: Vec<Move>,
    picked: Option<Square>,
    hover: Option<Square>,
    promotion: Option<Square>,
    last: Option<Move>,
    notation: String,
    elapsed: f32,
    answer: Option<mpsc::Receiver<Move>>,
    pub requested:bool,
    pub open: f32,
    pub active: bool,
    pub seated: bool,
    pub suspended: bool,
    zoom: f32,
    side: f32,
    orbit: f32,
    elevation: f32,
    distance: f32,
}

impl Default for Chess {
    fn default() -> Self {
        let board=Board::default();
        Self { legal:moves(&board), board, history:Vec::new(), status:GameStatus::Ongoing,
            picked:None, hover:None, promotion:None, last:None, notation:String::new(), elapsed:TRAVEL, answer:None,
            open:0., active:false, zoom:0., requested:false, seated:false,suspended:false,
            side:0.,orbit:0.,elevation:0.76,distance:0.75 }
    }
}

impl Chess {
    pub fn choices(&self) -> Vec<Action> {
        if self.open<0.5 { return vec![Action::Unfold,Action::StoreGame]; }
        let mut actions=vec![Action::PlayChess,Action::Fold];
        if self.last.is_some() { actions.push(Action::NewChess); }
        actions
    }

    pub fn enter(&mut self, fresh:bool, bag:usize) {
        if fresh { *self=Self { open:1., ..Default::default() }; }
        self.side=bag as f32*std::f32::consts::PI;
        self.active=true;
        self.seated=false;
        self.requested=false;
    }

    pub fn exit(&mut self) {
        self.active=false;
        self.seated=false;
        self.answer=None;
        self.requested=false;
        self.picked=None;
        self.hover=None;
        self.promotion=None;
    }

    pub fn viewing(&self) -> bool { self.active || self.zoom>0. }

    fn playable(&self) -> bool {
        self.active && self.seated && !self.suspended && self.zoom>=1. && self.status==GameStatus::Ongoing
            && self.elapsed>=self.landing()+if self.black_move() { RELEASE } else { 0. }
    }

    pub fn agent_turn(&self) -> bool {
        self.playable() && self.board.side_to_move()==Color::Black
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let legal:Vec<_>=if self.agent_turn() {
            self.legal.iter().map(|&m| util::display_uci_move(&self.board,m).to_string()).collect()
        } else { Vec::new() };
        serde_json::json!({"open": self.open>=1., "playing": self.active,"companion_seated":self.seated,
            "position":self.board.to_string(), "ply": self.history.len(),
            "status":match self.status {
                GameStatus::Won if self.board.side_to_move()==Color::Black=>"white_won",
                GameStatus::Won=>"black_won", GameStatus::Drawn=>"draw", GameStatus::Ongoing=>"ongoing",
            }, "legal_black_moves":legal})
    }

    pub fn reply(&mut self,uci:&str) -> bool {
        if !self.agent_turn() || !(4..=5).contains(&uci.len()) || !uci.is_ascii() { return false; }
        let Ok(m)=util::parse_uci_move(&self.board,uci) else { return false; };
        self.legal.contains(&m) && self.play(m)
    }

    fn play(&mut self,m:Move) -> bool {
        let old=self.board.clone();
        if self.board.try_play(m).is_err() { return false; }
        self.notation=util::display_san_move(&old,m).to_string();
        self.history.push(old);
        self.last=Some(m);
        self.elapsed=0.;
        self.answer=None;
        self.requested=false;
        self.picked=None;
        self.promotion=None;
        self.status=self.board.status();
        if self.status==GameStatus::Ongoing && (insufficient(&self.board) ||
            self.history.iter().rev().take(self.board.halfmove_clock() as usize)
                .filter(|b| b.same_position(&self.board)).take(2).count()>=2) {
            self.status=GameStatus::Drawn;
        }
        self.legal=if self.status==GameStatus::Ongoing { moves(&self.board) } else { Vec::new() };
        true
    }

    fn pick(&mut self,sq:Option<Square>) {
        if !self.playable() || self.board.side_to_move()!=Color::White { return; }
        let Some(sq)=sq else { self.picked=None; return; };
        if let Some(from)=self.picked {
            if let Some(m)=self.legal.iter().copied().find(|&m| m.from==from && destination(&self.board,m)==sq) {
                if m.promotion.is_some() { self.promotion=Some(sq); } else { self.play(m); }
                return;
            }
        }
        self.picked=(self.picked!=Some(sq) && self.board.color_on(sq)==Some(Color::White)).then_some(sq);
    }

    fn promote(&mut self,piece:Piece) {
        if let (Some(from),Some(to))=(self.picked,self.promotion) {
            self.play(Move { from,to,promotion:Some(piece) });
        }
    }

    // Only search once per reply. Dropping the receiver on a reset or an
    // external move makes a late result harmless, even after a new game.
    pub fn tick(&mut self,dt:f32,wait_for_agent:bool) -> Option<Vec3> {
        // Hold the wider two-seat composition until the companion has settled.
        let target=if !self.active {0.} else if !self.seated {0.5} else {1.};
        self.zoom+=(target-self.zoom).clamp(-dt*2.1,dt*1.04);
        // After leaving, finish the committed move so the companion can release the piece.
        if self.open<1. || (self.active && self.suspended) { return None; }
        let before=self.elapsed;
        let landing=self.landing();
        if self.active || self.elapsed<landing+RELEASE { self.elapsed=(self.elapsed+dt).min(60.); }
        if before<landing && self.elapsed>=landing {
            if let (Some(previous),Some(m))=(self.history.last(),self.last) {
                return Some(centre()+self.orientation()*square_at(destination(previous,m)));
            }
        }
        if !self.agent_turn() || (wait_for_agent && self.elapsed<7.5) { return None; }
        if self.answer.is_none() {
            let (tx,rx)=mpsc::sync_channel(1);
            let board=self.board.clone();
            self.answer=Some(rx);
            let _=std::thread::Builder::new().name("room-chess".into()).spawn(move || {
                if let Some(best)=best_move(&board) { let _=tx.send(best); }
            });
        }
        if self.elapsed>=1.05 {
            let mv=match self.answer.as_ref()?.try_recv() {
                Ok(m)=>Some(m),
                Err(mpsc::TryRecvError::Disconnected)=>self.legal.first().copied(),
                Err(mpsc::TryRecvError::Empty)=>None,
            };
            if let Some(m)=mv { self.play(m); }
        }
        None
    }
}

fn value(p:Piece) -> i32 { [100,320,330,500,905,0][p as usize] }

fn evaluate(board:&Board) -> i32 {
    let mut score=0;
    for square in board.occupied() {
        let Some(p)=board.piece_on(square) else { continue; };
        let Some(side)=board.color_on(square) else { continue; };
        let file=square.file() as i32;
        let rank=square.rank().relative_to(side) as i32;
        let centre=7-(2*file-7).abs()/2-(2*rank-7).abs()/2;
        let positional=match p {
            Piece::Pawn=>rank*7+centre*3,
            Piece::Knight|Piece::Bishop=>centre*6,
            Piece::King if board.occupied().len()>10 => -centre*5,
            _=>centre,
        };
        let sign=if board.side_to_move()==side { 1 } else { -1 };
        score+=sign*(value(p)+positional);
    }
    score
}

fn search(board:&Board,depth:i32,mut alpha:i32,beta:i32) -> i32 {
    match board.status() {
        GameStatus::Won=>return -30000-depth,
        GameStatus::Drawn=>return 0,
        _ if insufficient(board)=>return 0,
        _ if depth==0=>return evaluate(board),
        _=>{}
    }
    let mut options=moves(board);
    options.sort_unstable_by_key(|m| -board.piece_on(m.to).map_or(0,value)-m.promotion.map_or(0,value));
    for m in options {
        let mut next=board.clone();
        next.play_unchecked(m);
        alpha=alpha.max(-search(&next,depth-1,-beta,-alpha));
        if alpha>=beta { break; }
    }
    alpha
}

fn best_move(board:&Board) -> Option<Move> {
    let mut best=None;
    let mut score=-32000;
    let mut options=moves(board);
    let count=options.len().max(1);
    options.rotate_left(board.hash() as usize%count);
    for m in options {
        let mut next=board.clone();
        next.play_unchecked(m);
        let s=-search(&next,2,-32000,-score);
        if s>score { score=s; best=Some(m); }
    }
    best
}
