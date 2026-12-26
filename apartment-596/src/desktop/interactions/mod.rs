//! Declarative motion shared by the apartment, portrait and desktop.
mod library;
mod timeline;

pub(super) use library::Library;
pub(super) use timeline::{Pose, Timeline};
use super::dance::{Motion,UnityMap};
use serde::Deserialize;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Name { pub ru:String, pub en:String }

impl Name {
    pub fn text(&self,ru:bool)->&str { if ru {&self.ru} else {&self.en} }

    fn valid(&self)->bool {
        [&self.en,&self.ru].into_iter().all(|s|!s.trim().is_empty()
            && s.chars().count()<=40 && !s.chars().any(char::is_control))
    }
}

#[derive(Clone,Copy,PartialEq,Eq,Deserialize)]
#[serde(rename_all="snake_case")]
pub(super) enum Anchor { Player, Floor, Bed, Sofa, SofaLap, Bath, Chair, Touch }

#[derive(Clone,Copy,PartialEq,Deserialize)]
#[serde(rename_all="snake_case")]
pub(super) enum Approach { Front, Behind, BackToPlayer }

#[derive(Clone,Copy,PartialEq,Deserialize)]
#[serde(rename_all="snake_case")]
pub(super) enum Stance { Standing, Crouch, Kneel }

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Deserialize)]
#[serde(rename_all="snake_case")]
pub(super) enum Trigger { Hem, Stocking, Head, Hand, Foot }

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Deserialize)]
pub(super) enum Source {
    #[serde(rename="companion.nearHand")] NearHand,
    #[serde(rename="companion.leftHand")] LeftHand,
    #[serde(rename="companion.rightHand")] RightHand,
    #[serde(rename="companion.leftElbow")] LeftElbow,
    #[serde(rename="companion.rightElbow")] RightElbow,
    #[serde(rename="companion.leftFoot")] LeftFoot,
    #[serde(rename="companion.rightFoot")] RightFoot,
    #[serde(rename="companion.head")] Head,
    #[serde(rename="companion.mouth")] Mouth,
    #[serde(rename="companion.hips")] Hips,
    #[serde(rename="player.leftHand")] PlayerLeft,
    #[serde(rename="player.rightHand")] PlayerRight,
}

fn one()->f32 {1.}
fn crossfade()->f32 {0.22}
fn distance()->f32 {0.72}
fn full()->[f32;4] {[0.,0.,1.,1.]}
fn identity()->[f32;4] {[0.,0.,0.,1.]}

#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Contact {
    pub source:Source,
    pub target:String,
    #[serde(default)] pub offset:[f32;3],
    pub stroke:Option<[f32;3]>,
    pub source_offset:Option<[f32;3]>,
    #[serde(default="identity")] pub rotation:[f32;4],
    #[serde(default)] pub pole:Option<[f32;3]>,
    #[serde(default="one")] pub position_weight:f32,
    #[serde(default)] pub rotation_weight:f32,
    #[serde(default="full")] pub envelope:[f32;4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    pub name:Option<Name>,
    pub stance:Option<Stance>,
    pub duration:Option<f32>,
    pub motion:Option<String>,
    pub unity:Option<UnityMap>,
    pub clip:Option<Motion>,
    pub next:Option<String>,
    #[serde(default,rename="loop")] pub repeat:bool,
    #[serde(default)] pub hold:bool,
    #[serde(default)] pub links:Vec<String>,
    #[serde(default="crossfade")] pub blend:f32,
    #[serde(default="one")] pub weight:f32,
    pub gaze:Option<f32>,
    #[serde(default)] pub grip:f32,
    #[serde(default)] pub contacts:Vec<Contact>,
    #[serde(default)] pub sounds:Vec<(f32,String)>,
}

impl State {
    pub fn blend_time(&self)->f32 {
        self.blend.min(self.seconds()*if self.clip.is_none() {1.} else {0.5})
    }

    pub fn seconds(&self)->f32 {
        self.duration.or_else(||self.clip.as_ref().map(|m|m.duration)).unwrap_or(1.)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scene {
    pub version:u32,
    pub id:String,
    pub name:Name,
    pub anchor:Anchor,
    pub approach:Option<Approach>,
    #[serde(default)] pub paired:bool,
    #[serde(default)] pub upright:bool,
    pub trigger:Option<Trigger>,
    #[serde(default)] pub follow_pull:f32,
    #[serde(default="distance")] pub distance:f32,
    #[serde(default)] pub required_space:Option<[f32;2]>,
    pub start:String,
    pub exit:Option<String>,
    #[serde(default)] pub tempo:bool,
    #[serde(default)] pub adults:bool,
    #[serde(default)] pub requires:Vec<String>,
    pub states:BTreeMap<String,State>,
    #[serde(skip)] pub shared:bool,
}

fn id(s:&str)->bool {
    !s.is_empty() && s.len()<=40 && s.bytes().all(|c|c.is_ascii_lowercase() || c.is_ascii_digit() || c==b'_')
}

impl Contact {
    // Both sets of hands need the same moving landmark, including on a tilted rig.
    pub fn torso(&self,hips:glam::Vec3,head:glam::Vec3,front:glam::Vec3)->glam::Vec3 {
        hips.lerp(head,0.56)+front*if self.target=="companion.back" {-0.121} else {0.124}
    }

    fn valid(&self,anchor:Anchor)->bool {
        use Source::*;
        let player=matches!(self.source,PlayerLeft|PlayerRight);
        let target=match self.target.split_once('.') {
            Some(("touch","grip"))=>anchor==Anchor::Touch && !player,
            Some(("anchor","origin"|"floor"))=>anchor!=Anchor::Touch,
            Some(("player",part))=>!player && anchor!=Anchor::Touch && matches!(part,
                "head"|"neck"|"chest"|"hips"|"leftShoulder"|"rightShoulder"|"leftElbow"|"rightElbow"|
                "leftHand"|"rightHand"|"leftKnee"|"rightKnee"|"leftFoot"|"rightFoot"|"nearKnee"|"nearShoulder"),
            Some(("companion","chest")) if matches!(self.source,LeftHand|RightHand)=>anchor!=Anchor::Touch,
            Some(("companion",part))=>player && anchor!=Anchor::Touch &&
                matches!(part,"head"|"chest"|"back"|"hips"|"leftHand"|"rightHand"|"leftFoot"|"rightFoot"),
            _=>false,
        };
        target && (self.source!=NearHand || anchor==Anchor::Touch) && self.offset.iter().all(|v|v.abs()<=3.)
            && self.stroke.is_none_or(|v|matches!(self.source,LeftHand|RightHand|NearHand|PlayerLeft|PlayerRight)
                && glam::Vec3::from(v).length_squared()<=0.35*0.35)
            && self.source_offset.is_none_or(|v|self.source==Mouth && glam::Vec3::from(v).length_squared()<=0.09)
            && (0.25..=4.).contains(&glam::Quat::from_array(self.rotation).length_squared())
            && self.pole.is_none_or(|p|(0.0001..=100.).contains(&glam::Vec3::from(p).length_squared()))
            && [self.position_weight,self.rotation_weight].iter().all(|v|(0.0..=1.).contains(v))
            && self.envelope.iter().all(|v|(0.0..=1.).contains(v))
            && self.envelope.windows(2).all(|p|p[0]<=p[1])
    }
}

impl Scene {
    pub fn relative_to_player(&self)->bool {
        self.anchor==Anchor::Player || (self.anchor==Anchor::Floor && self.approach.is_some())
    }

    fn validate(&mut self,mut load:impl FnMut(&str,Option<&UnityMap>)->Result<Motion,String>)->Result<(),String> {
        if self.version!=1 || !id(&self.id) || !self.name.valid() || !(1..=64).contains(&self.states.len())
            || !(0.32..=2.5).contains(&self.distance)
            || (self.approach.is_some() && !matches!(self.anchor,Anchor::Player|Anchor::Floor))
            || (self.paired && !matches!(self.anchor,Anchor::Bed|Anchor::Sofa|Anchor::Bath))
            || (self.upright && !(self.paired && self.anchor==Anchor::Bath))
            || !(0.0..=1.).contains(&self.follow_pull) || (self.follow_pull>0. && self.trigger.is_none())
            || self.required_space.is_some_and(|s|s.iter().any(|v|!(0.3..=4.).contains(v)))
            || (self.anchor==Anchor::Touch)!=self.trigger.is_some() || (self.adults && self.trigger.is_some()) {
            return Err("invalid scene v1 header, trigger, distance or space".into());
        }
        let names=super::dance::humanoid::names(true);
        let legacy=super::dance::humanoid::names(false);
        if self.requires.len()>64 || self.requires.iter().any(|n|!names.contains(n) && !legacy.contains(n)
            && !matches!(n.as_str(),"jaw"|"leftEye"|"rightEye")) {
            return Err("invalid required humanoid bones".into());
        }
        let keys:BTreeSet<_>=self.states.keys().cloned().collect();
        if !keys.contains(&self.start) || self.exit.as_ref().is_some_and(|k|!keys.contains(k)) {
            return Err("unknown start or exit state".into());
        }
        let mut animated=false;
        let mut decoded=0usize;
        for (key,s) in &mut self.states {
            if s.stance.is_some() && !matches!(self.anchor,Anchor::Player|Anchor::Floor) {
                return Err(format!("{key}: stances require floor or player"));
            }
            animated |= matches!(s.stance,Some(Stance::Crouch|Stance::Kneel));
            if let Some(path)=s.motion.take() {
                if s.clip.is_some() {return Err(format!("{key}: use clip or motion"));}
                let file=path.strip_prefix("animations/").unwrap_or("");
                let mapping=match file.split_once('.') {
                    Some((stem,"json")) if id(stem) && s.unity.is_none()=>None,
                    Some((stem,"bundle"|"unity3d")) if id(stem)=>Some(s.unity.take().unwrap_or_default()),
                    _=>return Err(format!("{key}: expected animations/<id>.json or a .bundle/.unity3d with optional unity map")),
                };
                s.clip=Some(load(file,mapping.as_ref()).map_err(|e|format!("{key} / {path}: {e}"))?);
            } else if s.unity.is_some() {
                return Err(format!("{key}: unity requires an animation bundle"));
            }
            if let Some(clip)=&s.clip {
                clip.validate_interaction().map_err(|e|format!("{key}: {e}"))?;
                decoded=decoded.saturating_add(clip.retained_size());
                if decoded>16*1024*1024 {return Err(format!("{key}: decoded motion exceeds 16 MiB per scene"));}
                animated=true;
            }
            if !id(key) || s.name.as_ref().is_some_and(|n|!n.valid())
                || !(0.1..=3600.).contains(&s.seconds()) || !(0.0..=5.).contains(&s.blend)
                || [s.weight,s.gaze.unwrap_or(1.),s.grip].iter().any(|n|!(0.0..=1.).contains(n))
                || s.links.len()>16 || s.links.iter().chain(&s.next).any(|k|!keys.contains(k))
                || (s.hold as u8+s.repeat as u8+s.next.is_some() as u8)>1 {
                return Err(format!("{key}: invalid state, duration, layer weight or transition"));
            }
            let mut used=BTreeSet::new();
            for c in &s.contacts {
                if !c.valid(self.anchor) || !used.insert(c.source) {
                    return Err(format!("{key}: invalid or duplicate contact to {:?}",c.target));
                }
                animated=true;
            }
            if used.contains(&Source::Head) && used.contains(&Source::Mouth) {
                return Err(format!("{key}: use one head or mouth contact"));
            }
            if used.contains(&Source::NearHand) && (used.contains(&Source::LeftHand) || used.contains(&Source::RightHand)) {
                return Err(format!("{key}: nearHand cannot share the arm with a fixed hand"));
            }
            if s.sounds.len()>12 || s.sounds.iter().any(|(t,key)|!(0.0..=1.).contains(t)
                || key.is_empty() || key.len()>64 || !key.bytes().all(|c|c.is_ascii_alphanumeric() || c==b'_')) {
                return Err(format!("{key}: invalid sound cue or normalized time"));
            }
            s.sounds.sort_by(|a,b|a.0.total_cmp(&b.0));
        }
        if !animated {return Err("no motion or contacts".into());}
        let mut seen=BTreeSet::new();
        let mut at=self.exit.as_ref();
        while let Some(k)=at {
            let s=&self.states[k];
            if !seen.insert(k) || s.repeat || s.hold {
                return Err("exit path must terminate".into());
            }
            at=s.next.as_ref();
        }
        Ok(())
    }
}
