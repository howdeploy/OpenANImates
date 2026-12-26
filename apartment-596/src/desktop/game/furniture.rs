//! A slot owns gameplay. A skin supplies meshes in the same metre-space
//! footprint, with the same moving parts and contact points as the original.
use super::{Object,Room,Vec3,vec3};
use std::collections::{BTreeMap,HashSet};

pub(super) struct Slot {
    pub id:&'static str,
    pub kind:&'static str,
    pub object:Object,
    parts:&'static [&'static str],
    pub centre:Vec3,
    half:Vec3,
}

const fn slot(id:&'static str,kind:&'static str,object:Object,parts:&'static [&'static str],
              centre:Vec3,half:Vec3)->Slot {
    Slot {id,kind,object,parts,centre,half}
}

use Object::*;
pub(super) const TABLE_HALF:Vec3=vec3(0.427,0.238,0.394);
// The same origins drive collision boxes, approaches and support poses.
pub(super) const BED_FRAME:Vec3=vec3(-2.2,0.326,0.53);
pub(super) const SOFA:Vec3=vec3(0.78,0.59,7.45);
pub(super) const BATH:Vec3=vec3(6.052,0.302,5.808);
// The upholstered set moves as a group, preserving its local coordinates.
pub(super) const DINING_DX:f32=0.42;
pub(super) const DINING_DZ:f32=0.68;
pub(super) const FLOOR_PLANT_DX:f32=-0.32;
pub(super) const FLOOR_PLANT_DZ:f32=-0.19;
pub(super) const fn dining_at(x:f32,y:f32,z:f32)->Vec3{vec3(x+DINING_DX,y,z+DINING_DZ)}
pub(super) const DINING:Vec3=dining_at(-1.523,0.389,6.427);
pub(super) const DINING_CHAIRS:[Vec3;2]=[
    vec3(DINING.x,0.45,DINING.z-0.884),vec3(DINING.x,0.45,DINING.z+0.884),
];
const CHAIR_HALF:Vec3=vec3(0.272,0.45,0.268);
pub(super) const SLOTS:&[Slot]=&[
    slot("bed","bed",Bed,&["Bed"],BED_FRAME,vec3(0.67,BED_FRAME.y,1.13)),
    slot("bed_cabinet","cabinet",BedCabinet,&["BedCabinet"],vec3(-2.65,0.659,2.31),vec3(0.247,0.659,0.561)),
    slot("desk","desk",Desk,&["Desk","Drawer0","Drawer1","Drawer2"],super::DESK,vec3(1.23,0.044,0.45)),
    slot("chair","chair",Chair,&["Base","Seat"],vec3(0.,0.68,-1.605),vec3(0.377,0.68,0.43)),
    slot("wardrobe","wardrobe",Closet,&["Wardrobe","Slider"],vec3(2.46,1.14,1.67),vec3(0.465,1.14,1.05)),
    slot("beanbag_corner","beanbag",Beanbag(0),&["Beanbag0"],vec3(2.244,0.28,-2.222),vec3(0.64,0.28,0.61)),
    slot("beanbag","beanbag",Beanbag(1),&["Beanbag1"],vec3(2.210,0.28,-0.045),vec3(0.64,0.28,0.61)),
    slot("coffee_table","table",CoffeeTable,&["LowTable"],vec3(2.225,0.238,-1.105),TABLE_HALF),
    slot("sofa","sofa",Sofa,&["Sofa","ThrowA","ThrowB"],SOFA,vec3(0.66,SOFA.y,1.751)),
    slot("tv","television",Television,&["Television"],vec3(3.807,1.515,7.45),vec3(0.088,0.665,1.16)),
    slot("console","console",Console,&["Console"],vec3(3.587,0.344,7.45),vec3(0.217,0.186,0.449)),
    slot("tv_unit","cabinet",MediaUnit,&["MediaUnit"],vec3(3.656,0.30,7.45),vec3(0.254,0.30,1.322)),
    slot("kitchen","kitchen",Kitchen,&["Kitchen"],
         vec3(-3.566,0.463,(super::kitchen::COUNTER_START+super::kitchen::COUNTER_FAR)*0.5),
         vec3(0.359,0.463,(super::kitchen::COUNTER_FAR-super::kitchen::COUNTER_START)*0.5)),
    slot("dining_table","table",DiningTable,&["DiningTable"],DINING,vec3(0.558,0.389,0.678)),
    slot("dining_chair_0","chair",DiningChair(0),&["DiningChair0"],DINING_CHAIRS[0],CHAIR_HALF),
    slot("dining_chair_1","chair",DiningChair(1),&["DiningChair1"],DINING_CHAIRS[1],CHAIR_HALF),
    slot("workbench","workbench",Workbench,&["Workbench"],vec3(-2.51,0.453,9.292),vec3(0.946,0.453,0.392)),
    slot("bath","bathtub",Bath,&["Bath"],BATH,vec3(0.464,BATH.y,0.982)),
    slot("toilet","toilet",Toilet,&["Toilet"],vec3(5.148,0.419,5.015),vec3(0.226,0.419,0.357)),
    slot("vanity","sink",Solid,&["Vanity"],vec3(4.881,0.472,6.658),vec3(0.481,0.472,0.269)),
];

impl Slot {
    pub fn volume(&self,room:&Room) -> (Object,Vec3,Vec3) {
        let p=match self.object {
            Chair=>room.chair_pos()+vec3(0.,0.07,0.045),
            DiningChair(i)=>room.dining_position(i),
            _=>self.centre,
        };
        (self.object,p,self.half)
    }
}

// One bit per mutually exclusive mesh. A shared mesh can serve several
// choices, and the same selection drives the colour pass and shadow atlas.
const BEDROOM_SLOTS: [&str;3] = ["bed","desk","wardrobe"];
const FLOOR_PARTS: [&str;2] = ["BedroomFloor","HallFloor"];
const DADO: u32 = 1<<13;
pub(super) const COMMON_PARTS: [&str;3] = ["MediaUnit","DiningTable","Vanity"];
pub(super) const COMMON_STYLES: [&str;3] = ["","atelier_craft","atelier_modern"];
fn common_bit(slot:usize,style:usize)->u32 {1 << (14+3*slot+style)}

fn furniture_bit(slot:usize,style:usize)->u32 { 1 << (3*slot+style) }
fn floor_bit(room:usize,flat:bool)->u32 { 1 << (9+room*2+usize::from(flat)) }

pub(super) fn choices(d:&crate::profile::DecorSettings)->u32 {
    let mut mask=if d.wall_finishes[0]==0 {DADO} else {0};
    for (slot,style) in d.bedroom_furniture.iter().enumerate() {
        mask |= furniture_bit(slot,*style as usize);
    }
    for room in 0..2 {
        mask |= floor_bit(room,d.floor_finishes[room]!=0);
    }
    for (slot,style) in d.common_furniture.iter().enumerate() {
        mask |= common_bit(slot,usize::from((*style).min(2)));
    }
    mask
}

pub(super) struct Skins(BTreeMap<String,(&'static str,u32)>);

impl Skins {
    pub fn load(bytes:&[u8],doc:&gltf::Gltf) -> Result<Self,String> {
        let styles:BTreeMap<String,String>=serde_json::from_slice(bytes).map_err(|e|e.to_string())?;
        let names:HashSet<_>=doc.meshes().filter_map(|m|m.name()).collect();
        let mut bindings=BTreeMap::new();
        for (id,style) in &styles {
            let item=SLOTS.iter().find(|f| f.id==id.as_str()).ok_or_else(||format!("Unknown furniture slot: {id}"))?;
            if style.is_empty() || style.contains('@') { return Err(format!("Invalid style for {id}")); }
            for &part in item.parts {
                let mesh=format!("{part}@{style}");
                if !names.contains(mesh.as_str()) { return Err(format!("Missing {id} mesh: {mesh}")); }
                bindings.insert(part.to_owned(),(part,0));
                bindings.insert(mesh,(part,u32::MAX));
            }
        }
        for (slot,id) in BEDROOM_SLOTS.into_iter().enumerate() {
            let item=SLOTS.iter().find(|f| f.id==id).unwrap();
            let default=styles.get(id).map_or("",String::as_str);
            let shared=match id {"bed"=>"BedShared","desk"=>"DeskShared",_=>"WardrobeShared"};
            let mut shared_mask=0;
            for (index,style) in [default,"tech","modern"].into_iter().enumerate() {
                // Older custom rooms may only include the original slot.
                let available=style.is_empty() || item.parts.iter()
                    .all(|part| names.contains(format!("{part}@{style}").as_str()));
                let style=if available {style} else {default};
                let bit=furniture_bit(slot,index);
                if matches!(style,""|"tech"|"modern") { shared_mask |= bit; }
                for &part in item.parts {
                    let mesh=if style.is_empty() {part.to_owned()} else {format!("{part}@{style}")};
                    let entry=bindings.entry(mesh).or_insert((part,0));
                    if index==0 {entry.1=0;}
                    entry.1 |= bit;
                }
            }
            bindings.insert(shared.to_owned(),(shared,shared_mask));
            if id=="wardrobe" && names.contains("WardrobeRight46") {
                // New right runner is optional to legacy wardrobe skins. A
                // matching style leaf uses its bit; otherwise reuse the base.
                let leaf="WardrobeRight46";
                for (index,style) in [default,"tech","modern"].into_iter().enumerate() {
                    let styled=format!("{leaf}@{style}");
                    let mesh=if !style.is_empty() && names.contains(styled.as_str()) &&
                        item.parts.iter().all(|part|names.contains(format!("{part}@{style}").as_str()))
                    {styled} else {leaf.to_owned()};
                    let entry=bindings.entry(mesh).or_insert((leaf,0));
                    entry.1|=furniture_bit(slot,index);
                }
            }
        }
        for (slot,part) in COMMON_PARTS.into_iter().enumerate() {
            // Do not override an explicitly selected external custom mesh.
            if bindings.contains_key(part) {continue;}
            if !names.contains(part) {continue;}
            let mut original=common_bit(slot,0);
            for (style,suffix) in COMMON_STYLES.into_iter().enumerate().skip(1) {
                let name=format!("{part}@{suffix}");
                let bit=common_bit(slot,style);
                if names.contains(name.as_str()) {
                    bindings.insert(name,(part,bit));
                } else { original |= bit; }
            }
            bindings.insert(part.into(),(part,original));
        }
        for part in ["VanityDrawerLow","VanityDrawerHigh"] {
            if !names.contains(part) {continue;}
            let mut original=common_bit(2,0);
            for (style,suffix) in COMMON_STYLES.into_iter().enumerate().skip(1) {
                let name=format!("{part}@{suffix}");
                let bit=common_bit(2,style);
                if names.contains(name.as_str()) {bindings.insert(name,(part,bit));}
                else {original |= bit;}
            }
            bindings.insert(part.into(),(part,original));
        }
        for (room,part) in FLOOR_PARTS.into_iter().enumerate() {
            let flat=format!("{part}@finish");
            if names.contains(flat.as_str()) {
                bindings.insert(part.into(),(part,floor_bit(room,false)));
                bindings.insert(flat,(part,floor_bit(room,true)));
            }
        }
        for part in ["DadoTrim","DadoPanels"] {
            bindings.insert(part.into(),(part,DADO));
        }
        Ok(Self(bindings))
    }

    pub fn binding<'a>(&self,name:&'a str) -> Option<(&'a str,u32)> {
        match self.0.get(name).copied() {
            Some((_,0))=>None,
            Some(binding)=>Some(binding),
            None=>(!name.contains('@')).then_some((name,u32::MAX)),
        }
    }
}
