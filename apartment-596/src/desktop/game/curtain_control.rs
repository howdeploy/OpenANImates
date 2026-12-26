//! Ordinary curtain action, without the old Shift+E modal.
use super::{Action,Object,Room};

impl Room {
    pub(super) fn curtain_quick_action(&self,object:Object)->Action {
        let closed=match object {
            Object::Curtain=>self.curtain,
            Object::HallCurtain=>self.home.curtain,
            _=>unreachable!("curtain quick action only accepts rails"),
        };
        if closed>=0.5 {Action::Open}else{Action::Close}
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify()->String {
    for object in [Object::Curtain,Object::HallCurtain] {
        let mut room=Room::default();
        assert!(room.available(object)==vec![Action::Close]);
        if object==Object::Curtain {room.curtain=1.;} else {room.home.curtain=1.;}
        assert!(room.available(object)==vec![Action::Open]);
    }
    "CURTAIN155 quick E endpoints retained; separate popup/action removed; LMB tested by the gesture matrix.".into()
}

#[cfg(feature="room-dev")]
pub(super) fn preview(room:&mut Room,value:&str)->bool {
    let Some((wing,closure))=value.split_once(':') else{return false;};
    let Ok(closure)=closure.parse::<f32>() else{return false;};
    if !closure.is_finite(){return false;}
    let closure=closure.clamp(0.,1.);
    match wing {
        "bed"=>{room.curtain=closure;room.closed=closure>=0.5;}
        "hall"=>room.home.curtain=closure,
        _=>return false,
    }
    true
}
