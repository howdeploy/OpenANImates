use super::{Offer,Room};
use crate::dsh::apartment::{Action,Command};
use serde_json::{json,Value};

impl Room {
    pub(in crate::ui::game) fn awaiting_agent(&self)->bool {
        self.interactions.offer.as_ref().is_some_and(|o|o.from_player)
    }

    pub(in crate::ui::game) fn scene_snapshot(&self)->Value {
        let c=&self.interactions;
        if let Some(a)=&c.active {
            if !a.time.scene.shared {return json!({"busy":true});}
            let can_switch=a.started && !a.time.closing;
            return json!({"active":a.time.scene.id,
                "phase":if a.started {a.time.key.as_str()} else {"approach"},
                "closing":a.time.closing,
                "transitions":if can_switch {a.time.state().links.as_slice()} else {&[]}});
        }
        if let Some(offer)=&c.offer {
            return json!({"proposal":c.library.entries[offer.index].id,"from_player":offer.from_player});
        }
        let available:Vec<_>=c.library.entries.iter().enumerate()
            .filter(|(i,s)|s.shared && self.eligible(*i)).map(|(_,s)|s.id.as_str()).collect();
        json!({"available":available})
    }

    pub(in crate::ui::game) fn scene_intent(&mut self,cmd:&Command)->Result<Value,String> {
        use Action::*;
        let id=&cmd.target;
        let unavailable="Interaction unavailable. Read apartment_state again.";
        if self.wheel.is_some() || self.panel_open() {return Err(unavailable.into());}
        match cmd.action {
            OfferInteraction=>{
                if self.interactions.reserved() {return Err(unavailable.into());}
                let index=self.interactions.library.entries.iter().position(|s|s.shared && &s.id==id)
                    .filter(|&i|self.eligible(i)).ok_or(unavailable)?;
                self.apartment.suspend();
                self.interactions.offer=Some(Offer {index,from_player:false,remaining:25.});
            }
            AcceptInteraction|DeclineInteraction=>{
                let offer=self.interactions.offer.as_ref().filter(|o|o.from_player).ok_or(unavailable)?;
                let i=offer.index;
                let scene=&self.interactions.library.entries[i];
                if !scene.shared || &scene.id!=id {return Err(unavailable.into());}
                if cmd.action==AcceptInteraction {self.begin_scene(i)?;}
                else {self.stop_scene();}
            }
            TransitionInteraction=>{
                let a=self.interactions.active.as_mut().filter(|a|a.started && a.time.scene.shared)
                    .ok_or(unavailable)?;
                if !a.time.switch(id) {return Err(unavailable.into());}
            }
            EndInteraction=>{
                let a=self.interactions.active.as_mut().filter(|a|a.time.scene.shared && &a.time.scene.id==id)
                    .ok_or(unavailable)?;
                if a.started {a.time.end();} else {self.stop_scene();}
            }
            _=>return Err(unavailable.into()),
        }
        Ok(json!({"accepted":true,"pending":matches!(cmd.action,OfferInteraction|AcceptInteraction|EndInteraction),
            "interactions":self.scene_snapshot()}))
    }
}
