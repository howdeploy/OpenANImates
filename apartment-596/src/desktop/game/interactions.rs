//! Apartment policy and placement. Motion sampling also runs outside the game.
mod body;
mod menu;
mod intent;

use super::{Action,Object,Room,Vec3,Quat,vec3,russian,navigation::Floor};
use crate::ui::{interactions::{Anchor,Approach,Library,Pose,Source,Stance,Timeline,Trigger},rig::Rig};
use std::sync::Arc;
pub(super) use menu::Command;

struct Active {
    time:Timeline,
    player:body::Player,
    started:bool,
    waiting:f32,
    destination:Vec3,
}

struct Offer {index:usize, from_player:bool, remaining:f32}

#[derive(Default)]
pub(super) struct Controller {
    library:Library,
    model:String,
    generation:u64,
    ready:bool,
    pub(super) recline_rig:bool,
    compatible:Vec<bool>,
    active:Option<Active>,
    offer:Option<Offer>,
    menu:menu::Page,
    reaction:Option<Timeline>,
    last_trigger:Option<Trigger>,
    last_grip:Vec3,
    first_grip:Vec3,
    pull:f32,
    left:bool,
    variation:std::collections::BTreeMap<Trigger,usize>,
    pub frame:Option<Arc<Pose>>,
}

fn flat(p:Vec3)->Vec3 {vec3(p.x,0.,p.z)}

impl Controller {
    pub fn running(&self)->bool {self.active.is_some()}
    pub fn sofa_ready(&self)->bool {self.ready && self.recline_rig}
    pub fn reserved(&self)->bool {self.running() || self.offer.is_some()}
    pub fn settled(&self)->bool {self.active.as_ref().is_some_and(|a|a.started)}
    pub fn upright_bath(&self)->bool {self.active.as_ref().is_some_and(|a|a.time.scene.upright)}
    pub fn player_radius(&self)->f32 {
        self.active.as_ref().filter(|a|a.time.scene.relative_to_player())
            .map_or(0.60,|a|(a.time.scene.distance-0.012).min(0.60))
    }
    pub fn reset_menu(&mut self) {self.menu=menu::Page::default();}

    fn reset_reaction(&mut self) {
        self.reaction=None;
        self.last_trigger=None;
    }
}

impl Room {
    pub(in crate::ui) fn can_reload_interactions(&self)->bool {
        !self.panel_open() && !self.pointer.native() && !self.system_cursor() && !self.displays.choosing()
    }

    pub(in crate::ui) fn refresh_interactions(&mut self,model:&str,rig:Option<&Rig>,force:bool)->Option<String> {
        let c=&mut self.interactions;
        c.recline_rig=rig.is_some_and(Rig::can_recline);
        let loaded=c.library.refresh(force,self.wheel.is_some());
        let id=if rig.is_some() {model} else {""};
        let changed=c.model!=id;
        if changed || c.generation!=c.library.generation {
            c.compatible=c.library.entries.iter().map(|s|{
                let ok=rig.is_some_and(|r|r.supports_scene(s));
                if loaded.is_some() && rig.is_some() && !ok {
                    eprintln!("OpenANImates interactions: {}: incompatible rig, check required bones, contacts and motion paths",s.id);
                }
                ok
            }).collect();
            c.generation=c.library.generation;
            c.model=id.to_owned();
            if c.offer.take().is_some() {self.apartment.suspend();}
            if changed {c.reset_reaction();}
        }
        if changed && self.interactions.running() {self.stop_scene();}
        loaded.map(|(count,errors)|{
            let matched=self.interactions.compatible.iter().filter(|&&ok|ok).count();
            if russian() {format!("Совместимые сцены · {matched}/{count}   Ошибок · {errors}")}
            else {format!("Compatible scenes · {matched}/{count}   Errors · {errors}")}
        })
    }

    pub(super) fn bath_touch(&self)->bool {
        self.together(Anchor::Bath) && (!self.interactions.reserved()
            || self.interactions.active.as_ref().is_some_and(|a|
                a.started && !a.time.closing && a.time.scene.id=="bath_hug"))
    }

    fn together(&self,anchor:Anchor)->bool {
        let settled=self.resident.rest.filter(|s|!s.leaving && s.progress>=1.);
        match anchor {
            Anchor::Bed=>self.seat==Some(Object::Bed) && self.recline>=1. && self.resident.bed>=1.
                && (self.invite || self.resident.resting),
            Anchor::Sofa=>self.seat==Some(Object::Sofa) && self.recline>=1.
                && settled.is_some_and(|s|s.kind==Action::Lie),
            Anchor::Bath=>self.seat==Some(Object::Bath) && self.water.soak>=1.
                && settled.is_some_and(|s|s.tandem() && s.recline>=1.),
            _=>false,
        }
    }

    fn eligible(&self,index:usize)->bool {
        if self.resident.guest.is_some(){return false;}
        let c=&self.interactions;
        let Some(scene)=c.library.entries.get(index) else {return false;};
        if !c.ready || !c.compatible.get(index).copied().unwrap_or(false)
            || c.running() || self.motion.is_some() || self.holding() || self.chess.viewing()
            || !self.pointer.looking() || self.airtime>0. || self.stand_requested
            || self.panel_open() || self.displays.choosing() || self.task_lamp.dragging {return false;}
        if scene.paired {
            let supported=if scene.anchor==Anchor::Sofa {c.recline_rig} else {self.can_lift};
            return supported && !self.busy_hand() && self.together(scene.anchor);
        }
        if self.invite || !self.resident_available() {return false;}
        match scene.anchor {
            Anchor::Touch=>false,
            Anchor::Player|Anchor::Floor=>self.seat.is_none(),
            Anchor::Chair=>self.seat==Some(Object::Chair),
            Anchor::Bed=>self.can_lift && self.seat==Some(Object::Bed) && self.recline>=0.999,
            Anchor::Sofa|Anchor::SofaLap=>c.recline_rig && self.seat==Some(Object::Sofa) && self.recline==0.,
            Anchor::Bath=>self.can_lift && self.seat.is_none() && self.around_bath(),
        }
    }

    pub(super) fn standing_scene(&self)->bool {
        self.seat.is_none() && self.eye.y>1.47 &&
            flat(self.eye-self.resident.position).length_squared()<1.45*1.45 &&
            self.interactions.library.entries.iter().enumerate()
                .any(|(i,s)|matches!(s.anchor,Anchor::Player|Anchor::Floor) && self.eligible(i))
    }

    fn begin_scene(&mut self,index:usize)->Result<(),&'static str> {
        if !self.eligible(index) {return Err("Scene unavailable");}
        let scene=self.interactions.library.entries[index].clone();
        let player=body::Player::capture(self);
        let origin=flat(self.eye);
        let mut destination=self.resident.position;
        let kneeling=scene.states.values().any(|s|s.stance==Some(Stance::Kneel));
        let space=|p:Vec3| {
            let [x,z]=scene.required_space.unwrap_or([0.48,0.46]);
            if !self.clear_volume(p+Vec3::Y*0.83,vec3(x*0.5,0.79,z*0.5)) {return false;}
            if !kneeling {return true;}
            let heels=p+(p-origin).normalize_or_zero()*(0.35*self.resident.dimensions[0]);
            self.clear_volume(heels+Vec3::Y*0.20,vec3(0.20,0.18,0.20))
        };
        match scene.anchor {
            _ if scene.paired=>{} // Both participants already own their places.
            Anchor::Sofa|Anchor::SofaLap|Anchor::Bath=>{
                let kind=match scene.anchor {
                    Anchor::Sofa=>Action::OnShoulder,Anchor::Bath=>Action::InviteBath,_=>Action::AtFeet,
                };
                self.invite_rest(kind);
                if self.resident.rest.is_none() {return Err("Seat unavailable");}
            }
            Anchor::Bed=>{
                self.resident.stop_walking();
                self.resident.resting=true;
            }
            Anchor::Floor if !scene.relative_to_player()=>{
                if (scene.required_space.is_some() || kneeling) && !space(destination) {
                    return Err("Not enough floor space");
                }
                self.resident.watch(Some(origin),30.);
            }
            Anchor::Player|Anchor::Floor|Anchor::Chair=>{
                let mut floor=Floor::new(self);
                let targets=match scene.anchor {
                    Anchor::Chair=>[-1.,1.].map(|s|flat(self.chair_pos())+vec3(s*0.92,0.,0.42)).to_vec(),
                    _=>{
                        floor.player_radius((scene.distance-0.012).min(0.60));
                        let side=if scene.approach==Some(Approach::Behind) {Vec3::Z} else {Vec3::NEG_Z};
                        let angles:&[f32]=if scene.approach.is_some() {&[0.]} else {&[0.,0.34,-0.34]};
                        angles.iter().map(|&yaw|origin+Quat::from_rotation_y(self.yaw+yaw)
                            *side*scene.distance).collect()
                    }
                };
                let stops=targets.into_iter().filter(|&p|space(p)).collect::<Vec<_>>();
                let path=floor.route(self.resident.position,&stops).ok_or("Approach blocked")?;
                destination=path.back().copied().unwrap_or(self.resident.position);
                // Face along the player's original view even if they look around during the approach.
                let focus=if scene.approach==Some(Approach::BackToPlayer) {
                    destination+(destination-origin).normalize_or_zero()
                } else {origin};
                if destination.distance(self.resident.position)<0.012 {
                    self.resident.watch(Some(focus),30.);
                } else {
                    self.resident.approach(focus,path,self.settings.agent_stride_m);
                }
            }
            Anchor::Touch=>return Err("Touch reactions require direct input"),
        }
        self.apartment.suspend();
        self.interactions.offer=None;
        self.interactions.reset_reaction();
        if let Some(audio)=&self.audio {
            for (_,key) in &scene.states[&scene.start].sounds {audio.prepare_name(key);}
        }
        self.interactions.active=Some(Active {time:Timeline::new(scene),player,
            started:false,waiting:0.,destination});
        Ok(())
    }

    pub(super) fn stop_scene(&mut self) {
        if self.interactions.reserved() {self.apartment.suspend();}
        self.interactions.offer=None;
        self.interactions.frame=None;
        self.interactions.reset_menu();
        self.wheel=None;
        let Some(a)=self.interactions.active.take() else {return;};
        if a.time.scene.paired {return;}
        match a.time.scene.anchor {
            Anchor::Bed=>{self.resident.resting=false;self.invite=false;}
            Anchor::Sofa|Anchor::SofaLap|Anchor::Bath=>self.release_rest(),
            _=>self.resident.stop_walking(),
        }
    }

    pub(super) fn advance_scene(&mut self,dt:f32,ready:bool) {
        let c=&mut self.interactions;
        c.ready=ready;
        if let Some(offer)=&mut c.offer {
            offer.remaining-=dt;
            if offer.remaining<=0. {c.offer=None; self.wheel=None; self.apartment.suspend();}
        }
        let Some(a)=c.active.as_mut() else {c.frame=None;return;};
        if !ready {self.stop_scene();return;}
        if !a.started {
            a.waiting+=dt;
            let r=&self.resident;
            let aligned=match a.time.scene.anchor {
                Anchor::Sofa|Anchor::SofaLap|Anchor::Bath=>r.rest.is_some_and(|s|!s.leaving && s.progress>=1.
                    && (!a.time.scene.upright || s.recline==0.)),
                Anchor::Bed=>r.bed>=1.,
                _=>r.facing_target() && r.position.distance(a.destination)<0.035,
            };
            if !aligned {
                let lost=match a.time.scene.anchor {
                    Anchor::Sofa|Anchor::SofaLap|Anchor::Bath=>r.rest.is_none_or(|s|s.leaving),
                    Anchor::Bed=>!r.resting,
                    _=>!r.focused(),
                };
                if lost || a.waiting>28. {
                    self.stop_scene();
                    self.notice(if russian() {"Нет прохода к месту сцены"} else {"No route to the scene"}.into());
                }
                return;
            }
            a.started=true;
        }
        let pos=self.resident.centre()+Vec3::Y*0.85;
        let audio=self.audio.as_ref();
        if !a.time.advance(dt,|name|if let Some(bus)=audio {bus.play(name,pos);}) {
            self.stop_scene();
            return;
        }
        let mut pose=a.time.pose();
        a.player.resolve(&self.resident,a.time.scene.anchor,&mut pose);
        self.interactions.frame=Some(Arc::new(pose));
    }

    pub(in crate::ui) fn interaction_pose(&mut self,rig:&Rig,contact:Option<(crate::Target,Vec3)>,
        dt:f32,enabled:bool)->Option<Arc<Pose>> {
        let c=&mut self.interactions;
        if c.running() {return c.frame.clone();}
        if !enabled {c.reset_reaction();return None;}
        let trigger=contact.and_then(|(target,at)|{
            use crate::Target::*;
            let trigger=match target {
                Hem(_)=>Trigger::Hem,Stocking{..}=>Trigger::Stocking,Head=>Trigger::Head,
                LeftHand|RightHand=>Trigger::Hand,LeftFoot|RightFoot=>Trigger::Foot,
                _=>return None,
            };
            if at.is_finite() {c.last_grip=rig.unscaled(at)-rig.middle();}
            Some(trigger)
        });
        if trigger!=c.last_trigger {
            c.last_trigger=trigger;
            if let Some(trigger)=trigger {
                c.first_grip=c.last_grip;
                c.pull=0.;
                c.left=match contact.map(|p|p.0) {
                    Some(crate::Target::Stocking{left,..})=>left,
                    _=>c.first_grip.x>=0.,
                };
                let matching=||c.library.entries.iter().enumerate()
                    .filter(|(i,s)|s.trigger==Some(trigger) && c.compatible.get(*i)==Some(&true));
                let next=c.variation.entry(trigger).or_default();
                let count=matching().count().max(1);
                c.reaction=matching().nth(*next%count).map(|(_,s)|Timeline::new(s.clone()));
                *next=(*next+1)%count;
            } else if let Some(t)=&mut c.reaction {t.end();}
        }
        let t=c.reaction.as_mut()?;
        let audio=self.audio.as_ref().filter(|_| rig.room_pose.is_some());
        let source=self.resident.centre()+Vec3::Y*0.9;
        if !t.advance(dt,|key|if let Some(a)=audio {a.play(key,source);}) {
            c.reaction=None;
            return None;
        }
        if trigger.is_some() {
            let amount=(c.last_grip.distance(c.first_grip)/0.139).clamp(0.,1.);
            c.pull+=(amount-c.pull)*(1.-(-dt*13.).exp());
        }
        let mut pose=t.pose().from_previous(&Pose::default(),1.-t.scene.follow_pull*(1.-c.pull));
        for goal in &mut pose.contacts {
            if goal.source==Source::NearHand {goal.source=if c.left {Source::LeftHand} else {Source::RightHand};}
            goal.offset=(Vec3::from(goal.offset)+c.last_grip).to_array();
        }
        Some(Arc::new(pose))
    }
}
