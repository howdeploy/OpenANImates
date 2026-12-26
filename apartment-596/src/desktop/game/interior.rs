//! The room uses a shared index buffer. Relative motion is applied in room.vert.
use super::{Action, HandSide, Mat4, Model, Object, Quat, Room, Vec3, vec3};
use super::super::hammer;

pub(super) type Vertex = [f32; 15];

// Keep a fixed roll even when reaching almost vertically or from behind.
pub(super) fn wrist_frame(axis:Vec3,up:Vec3)->Quat {
    let z=axis.try_normalize().unwrap_or(Vec3::Z);
    let x=up.cross(z).try_normalize().unwrap_or_else(|| z.any_orthonormal_vector());
    Quat::from_mat3(&glam::Mat3::from_cols(x,z.cross(x),z))
}

// The palm mesh uses +Y for the nails and +Z for the wrist. Lock the pad to
// the surface first, then project the wrist onto it. Mirror only the mesh.
pub(super) fn palm_frame(normal:Vec3,wrist:Vec3)->Quat {
    let y=normal.try_normalize().unwrap_or(Vec3::Y);
    let x=y.cross(wrist).try_normalize()
        .or_else(|| Vec3::Y.cross(y).try_normalize()).unwrap_or(Vec3::X);
    Quat::from_mat3(&glam::Mat3::from_cols(x,y,x.cross(y)))
}

pub(super) struct Scene {
    pub vertices: Vec<Vertex>,
    pub known_liquid_cavity127:bool,
    pub exact_static280:bool,
    pub assembly_main_qa:[Vec<(i32,i32)>;2],
    pub phone_hand_indices150:i32,
    pub indices: Vec<u32>,
    pub sections: Vec<Section>,
    pub transparent: Vec<(i32,u32,u16,Option<usize>)>,
    pub opaque: i32,
    pub body_start: i32,
    pub water_start: i32,
    pub mist_start: i32,
}

// Opaque groups have contiguous indices. Keep a conservative envelope for
// known moving parts and leave hand-held or locally authored pieces unculled.
pub(super) struct Section {
    pub end: i32,
    pub variants: u32,
    pub bounds: Option<(Vec3,Vec3)>,
    pub casts: bool,
    pub wing: u8,
    pub piece: Option<usize>,
    pub panorama: bool,
    pub bath_mirror:bool,
    pub bath_solid309:bool,pub early_generic321:bool,
    pub hall_mirror:bool,
    pub bath_roof265:Option<(i32,i32)>,
    pub stock: bool,
    pub snack_recipe: Option<u8>,
    pub monster_lod: Option<(usize,bool)>,
    pub kitchen_assembly281:bool,
    pub depth_ranges: Vec<(i32,i32)>,
    pub wall_ranges283:Vec<(i32,i32)>,
    pub bath_ranges285:Vec<(i32,i32)>,
    pub entry_wall283:bool,
    pub entry_hidden284:bool,
    pub portal350_wardrobe:bool,
    pub portal350_wall:bool,
    pub roof352_sofa:bool,
    pub roof352_roof:bool,
    pub soc361:u8,
    pub nonbath435:u8,
    pub main_slices269: Vec<(i32,Option<(Vec3,Vec3)>)>,
    pub wardrobe_slices273: Vec<(i32,Vec3,Vec3)>,
    pub wardrobe_primitives362:Vec<(i32,Vec3,Vec3)>,
}

pub(super) const BEDROOM:u8=1;
pub(super) const LIVING:u8=2;
pub(super) const BATH:u8=4;
pub(super) const SUDS:u8=8;
pub(super) const TOYS:u8=16;
pub(super) const FRIDGE_CONTENT:u8=32;
pub(super) const BEVERAGES:u8=64;
pub(super) const SNACKS:u8=128;
pub(super) const KITCHEN_RIBBONS:u16=256;
pub(super) const BATH_SPRAY202:u16=512;
pub(super) const BATH_VANITY_GLASS202:u16=1024;
pub(super) const BATH_SCREEN2:u16=2048;

// Assembly 102 reserves UV0.x for a per-primitive motion tag.
// Whitelist only props whose complete animation stays in the living wing.
// Cups/tea, produce, carried cut tomatoes and served soup are deliberately
// absent. Unknown, fractional or mixed tags retain all-wing visibility.
fn kitchen_fixed_tag(tag:f32)->bool {
    tag.is_finite() && tag.fract()==0. &&
        matches!(tag as i32,20|40|50..=61|65..=71|76..=79|84..=87)
}

/// Analyze the exact production EBO in consecutive runs, never reorder it.
/// A mixed/unknown run stays unconditionally drawable; frustum only skips
/// a provably static run. Shadow and reflection still use the original EBO.
fn static_slices269(name:&str,v:&[Vertex],data:&[u32],first:usize)->Vec<(i32,Option<(Vec3,Vec3)>)>{
    const SIZE:usize=3*768;
    let mut out=Vec::with_capacity(data.len().div_ceil(SIZE));
    let mut end=first;
    for slice in data.chunks(SIZE){
        let mut lo=Vec3::splat(f32::INFINITY);
        let mut hi=-lo;
        let good=slice.iter().all(|&idx|{
            let p=&v[idx as usize];
            let point=Vec3::new(p[0],p[1],p[2]);
            // Negative/special UV tags, non-world parts and the bathroom/
            // bedroom boundaries belong to the original coarse submission.
            let part=if name=="Kitchen"{86.}else if name=="HallFloor"{89.}else{0.};
            if !point.is_finite() || p[12]!=part || p[6].abs()>29. || p[7].abs()>29.
                || p[0]>=3.81 || p[2]<=3.22 {return false;}
            // All movable utensils plus rocker, brew and oven trim retain
            // submission regardless of AABB. Same for wrappers tagged in UV.
            if name=="Kitchen" && ((p[0]< -3.70 && p[1]>0.98) ||
                (p[1]<0.86 && (7.11..7.78).contains(&p[2]))) {return false;}
            lo=lo.min(point);hi=hi.max(point);
            true
        });
        end+=slice.len();
        out.push((end as i32,good.then(||((lo+hi)*0.5,(hi-lo)*0.5+Vec3::splat(0.035)))));
    }
    if !out.iter().any(|s|s.1.is_some()){out.clear();}
    out
}

impl Section {
    fn new(name:&str,part:usize,lo:Vec3,hi:Vec3,end:i32,variants:u32)->Self {
        let outside=matches!(name,"Stage"|"Sun"|"Track");
        let centre=(lo+hi)*0.5;
        let extent=(hi-lo)*0.5;
        let bounds=if outside {
            // From inside the room the whole diorama is clipped by this opening.
            Some((vec3(-2.94,1.64,-1.6),vec3(0.13,0.93,1.12)))
        } else {
            let extra=match name {
                "Seat"|"Base"|"Drawer0"|"Drawer1"|"Drawer2"=>Some(vec3(0.,0.035,0.53)),
                "CurtainA"|"CurtainB"=>Some(vec3(0.18,0.07,0.04)),
                "Beanbag0"|"Beanbag1"=>Some(vec3(0.08,0.18,0.08)),
                "DiningChair0"|"DiningChair1"=>Some(vec3(0.,0.,super::dining::TRAVEL)),
                "FridgeLower"|"FridgeUpper"=>Some(vec3(0.84,0.,0.81)),
                "KitchenLid"=>Some(vec3(0.112,0.126,0.272)),
                "KitchenMicrowave"=>Some(vec3(0.33,0.,0.03)),
                "KitchenCabinetDoors"=>Some(vec3(0.66,0.,0.62)),
                "VanityDrawerLow"|"VanityDrawerHigh"=>Some(vec3(0.,0.,0.27)),
                "Kitchen"|"DiningTable"|"KitchenCookbook"=>Some(Vec3::ZERO),
                // Include the full sweep of the freezer trays when culling the fixed liner.
                "FridgeContents"=>Some(vec3(0.70,0.08,0.38)),
                "Sofa"=>Some(vec3(0.04,0.05,0.)),
                "Sash0"|"Sash1"|"Slider"|"WardrobeRight46"=>Some(vec3(0.,0.,1.1)),
                "WardrobeShoe47"=>Some(vec3(0.20,0.,0.)),
                "Ceiling"|"Strip"|"PowerButton"|"CaseLed"=>Some(Vec3::splat(0.01)),
                _ if part==0 || (88..=93).contains(&part)=>Some(Vec3::ZERO),
                _=>None,
            };
            extra.map(|margin|(centre,extent+margin))
        };
        // Fixed meshes stay in their wing. Hand-held items, partition skins
        // and the shared ceiling can be seen from either side of a doorway.
        let wing=match name {
            "BathHandset204"|"BathHose204"=>BATH,
            "BathServiceTowel204"=>BATH|LIVING,
            "BathHamperFold204"|"BathHamper203"|"BathHamperLiner203"|"BathDryNook203"|"BathWetHook203"|"BathShell"|"BathFloor"|"Bath"|"Vanity"|"Toilet"|"VanityDrawerLow"|"VanityDrawerHigh"|"BathVanityStream"|"BathCurtainRail"|"BathCurtainCloth"|"BathBridge203"|"BathVent203"|"BathSoapPump203"|"BathHandTowel203"|"BathSoapDose203"|"BathCottonLid204"|"BathCottonPad204"|"BathBrushRose204"|"BathBrushTeal204"|"BathRinseCup204"|"BathPasteTube226"|"BathPasteRose226"|"BathPasteTeal226"|"BathCottonReserveLow226"|"BathCottonReserveHigh226"|"BathMakeupHead205"|"BathMakeupArm205"|"BathServiceHatch229"|"BathServiceChase229"=>BATH,
            "BathScreenPane2"|"BathScreenFrame2"=>BATH,
            "BathJet"|"BathFoam"=>SUDS,
            "KitchenDrinks"=>BEVERAGES,
            "KitchenSnacks"=>SNACKS,
            "KitchenAppliances"|"KitchenMicrowave"|"KitchenCookbook"=>LIVING,
            "FridgeContents"=>FRIDGE_CONTENT,
            "DuckA"|"DuckB"=>TOYS,
            "FridgeLower"|"FridgeUpper"|"KitchenSteam"|"KitchenLid"=>LIVING,
            "KitchenCabinetDoors"=>LIVING,
            "KitchenMeal"=>BEDROOM|LIVING|BATH,
            "HallFloor"|"HallShell"|"HallRug"|"Kitchen"|"DiningTable"|"DiningChair0"|"DiningChair1"|
            "MediaUnit"|"Console"|"Television"|"Workbench"|"Sofa"|"ThrowA"|"ThrowB"|
            "EntryShell"|"EntryFloor"|"Entrance"|"HallRockers"|"HallCurtains"=>LIVING,
            "BathDoor"|"HallLights"=>LIVING|BATH,
            "Roof"|"DoorTrim"|"StudioDoor"|"Cup"|"Liquid"|"Remote"|"Pot"|"Stream"|
            "Stick"|"Ember"|"Smoke"|"Phone"|"Book0"=>BEDROOM|LIVING|BATH,
            _ if hi.z<=3.01 || outside=>BEDROOM,
            _=>BEDROOM|LIVING|BATH,
        };
        let casts=(wing & (BEDROOM|LIVING)!=0 || wing==SNACKS) && !outside && !matches!(name,"CurtainA"|"CurtainB"|"CaseFans"|"Strip"|"SpeakerRing"
            |"HallCurtains"|"KitchenSteam"|"Liquid"|"Pot"|"Stream"|"Stick"|"Ember"|"Stub"|"Phone"|"KitchenStockFood");
        let piece=(62..68).contains(&part).then(|| part-62);
        if cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_DRAW306").is_some(){eprintln!("DRAW306_SECTION end={end} part={part} name={name:?}");}
        Self {end,variants,bounds,casts,wing,piece,panorama:name=="Stage",bath_roof265:None,bath_solid309:matches!(name,"BathShell"|"Vanity"),early_generic321:matches!(name,"Kitchen"|"ThrowA"|"ThrowB"|"HallCurtains"|"DiningChair0"|"DiningChair1"|"DiningTable"|"Beanbag0"|"Beanbag1"),
            hall_mirror:matches!(name,"HallShell"|"HallFloor"|"HallRug"|"HallLights"|"Roof"|"DoorTrim"|"Sofa"|"HallCurtains"|"Kitchen"|"DiningTable"|"MediaUnit"|"StudioDoor"|"EntryShell"|"EntryFloor"),
            bath_mirror:matches!(name,"BathServiceHatch229"|"BathServiceChase229"|"BathMakeupHead205"|"BathMakeupArm205"|"BathHandset204"|"BathHose204"|"BathServiceTowel204"|"Book0"|"BathCottonLid204"|"BathCottonPad204"|"BathBrushRose204"|"BathBrushTeal204"|"BathRinseCup204"|"BathPasteTube226"|"BathPasteRose226"|"BathPasteTeal226"|"BathCottonReserveLow226"|"BathCottonReserveHigh226"|"BathHamperFold204"|"BathHamper203"|"BathHamperLiner203"|"BathDryNook203"|"BathWetHook203"|"BathSoapPump203"|"BathHandTowel203"|"BathSoapDose203"|"BathShell"|"BathFloor"|"Vanity"|"Toilet"|"Bath"|"BathDoor"|"BathJet"|"BathFoam"|"DuckA"|"DuckB"|"VanityDrawerLow"|"VanityDrawerHigh"|"BathCurtainRail"|"BathCurtainCloth"|"BathBridge203"|"BathVent203"|"BathScreenFrame2"),stock:name=="KitchenStockFood",snack_recipe:None,monster_lod:None,kitchen_assembly281:false,portal350_wardrobe:false,portal350_wall:false,roof352_sofa:false,roof352_roof:false,nonbath435:match name{
                "HallShell"=>1,"Shell"=>2,"EntryShell"=>4,"Roof"=>5,"WardrobeShared"=>6,"HallRug"=>8,"MediaUnit"=>12,"Workbench"=>13,
                "Library"=>17,"Planters"=>18,"DadoPanels"=>19,"DadoTrim"=>20,_=>0},soc361:match name{
                "HallShell"=>1,"Shell"=>2,"BathShell"=>3,"EntryShell"=>4,"Roof"=>5,
                "WardrobeShared"=>6,"Sofa"=>7,"HallRug"=>8,"BedShared"=>9,"DeskShared"=>10,
                "DiningTable"=>11,"MediaUnit"=>12,"Workbench"=>13,"Kitchen"=>14,"Bath"=>15,"Vanity"=>16,_=>0},depth_ranges:Vec::new(),wall_ranges283:Vec::new(),bath_ranges285:Vec::new(),entry_wall283:false,entry_hidden284:matches!(name,"Bath"|"Toilet"|"Vanity"|"VanityDrawerLow"|"VanityDrawerHigh"),main_slices269:Vec::new(),wardrobe_slices273:Vec::new(),wardrobe_primitives362:Vec::new()}
    }
}

// IDs correspond to the rig and materials in room.vert and room.frag.
const PARTS: &[&str] = &["Room","Base","Seat","Cup","CurtainA","CurtainB","Slider",
    "Switch","Grip","Point","Sun","Drawer0","Drawer1","Drawer2","Lap","LeftArm","RightArm",
    "WallRocker","Ceiling","TaskLiner","LapTorso","Palm","Pinch","Support",
    "Beanbag0","Beanbag1","Sash0","Sash1","Latch","Liquid","Pot","Stream",
    "Ashtray","Lighter","Lid","Pack","Stick","Ember","Smoke","Flame","SpeakerRing",
    "Game0","Game1","Game2","Book0","Book1","LeftGrip","Stub","PackLid",
    "CaseLed","PowerButton","CaseFans","Remote","RemoteGrip","RemoteThumb","Strip",
    "TaskArm","TaskShade","StickGrip","PackGrip","CupGrip","ChessLid",
    "ChessPawn","ChessKnight","ChessBishop","ChessRook","ChessQueen","ChessKing",
    "StudioDoor","BathDoor","ThrowA","ThrowB","Roof","HallLights","Stage","Sofa","HallRockers",
    "BathWater","BathJet","BathFoam","DuckA","DuckB","HallCurtains",
    "Hammer","DiningChair0","DiningChair1","Kitchen","DiningTable",
    "BedroomFloor","HallFloor","EntryFloor","BathFloor","BedShared","Desk","WardrobeRight46","WardrobeShoe47"];
const MATERIALS: &[&str] = &["solid","wood","metal","fabric","flowers","ceramic","drape",
    "left","right","glow","bulb","poster","rug","net","wall","sky","field","paper",
    "flute","pane","sun","shadow","hand","canopy","shade","locator","reflector",
    "liquid","glass","wool","ember","mist","grille","flame","mesh",
    // 35..41 are also selected dynamically by the corresponding rig parts.
    "meter","pour","power","strip","pilot","level","label",
    "print","pages","leaf","key","walnut","plaster","suede","enamel","brew",
    "hall","entry","bath","television","lit","throw","tile","water","foam","mirror","shawl"];

pub(super) fn bath_depth_qa285()->bool{
    static ACTIVE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ACTIVE.get_or_init(||cfg!(feature="room-dev")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_none()
        && std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()==Ok("audited271")
        && std::env::var("OPENANI_QA_BATH_DEPTH285").as_deref()==Ok("on"))
}

pub(super) fn wall_qa283()->u8{
    if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        || std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_some()
        || std::env::var("OPENANI_ROOM_DEPTH_PREPASS").as_deref()!=Ok("audited271"){return 0;}
    match std::env::var("OPENANI_QA_WALL_DEPTH283").as_deref(){
        Ok("bedroom")=>1,Ok("entry")=>2,Ok("both")=>3,_=>0,
    }
}

#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum AssemblyMainQa { Sofa, HallFloor, HallZero, SofaSuede, HallWood, HallWall, HallRug }
impl AssemblyMainQa {
    pub(super) fn combined()->bool{
        cfg!(feature="room-dev")
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && matches!(std::env::var("OPENANI_QA_KITCHEN_MAIN").as_deref(),Ok("control"|"on"))
            && std::env::var("OPENANI_QA_ASSEMBLY_GROUP").as_deref()==Ok("combined")
            && std::env::var_os("OPENANI_QA_ASSEMBLY_KIND").is_none()
    }
    pub(super) fn requested()->Option<Self>{
        if !cfg!(feature="room-dev") || std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
            || !matches!(std::env::var("OPENANI_QA_KITCHEN_MAIN").as_deref(),Ok("control"|"on")){
            return None;
        }
        match std::env::var("OPENANI_QA_ASSEMBLY_GROUP").as_deref(){
            Ok("sofa75")=>Some(Self::Sofa),
            Ok("hallfloor89")=>Some(Self::HallFloor),
            Ok("hall0")=>Some(Self::HallZero),
            Ok("sofa-suede")=>Some(Self::SofaSuede),
            Ok("hall-wood")=>Some(Self::HallWood),
            Ok("hall-wall")=>Some(Self::HallWall),
            Ok("hall-rug")=>Some(Self::HallRug),
            _=>None,
        }
    }
    pub(super) fn assembly(self)->usize{match self{
        Self::Sofa|Self::SofaSuede=>75, Self::HallFloor|Self::HallWood=>89, _=>0,
    }}
    pub(super) fn kind(self)->Option<usize>{match self{
        Self::SofaSuede=>Some(48), Self::HallWood=>Some(1), Self::HallWall=>Some(51), Self::HallRug=>Some(12), _=>None,
    }}
    pub(super) fn triangles(self)->i32{match self{
        Self::Sofa=>182784,Self::HallFloor=>29428,Self::HallZero=>47712,
        Self::SofaSuede=>97080,Self::HallWood=>20832,Self::HallWall=>26748,Self::HallRug=>20964,
    }}
    pub(super) fn spans(self)->usize{match self{Self::HallZero=>2,Self::SofaSuede=>3,_=>1}}
    fn raw(self)->usize{match self{
        Self::Sofa=>11,Self::HallFloor=>5,Self::HallZero=>2,Self::SofaSuede=>3,Self::HallWood=>4,_=>1,
    }}
    fn expected(self,mesh:usize,name:&str,p:usize,tag:&str)->usize{
        const SOFA:[(&str,usize);11]=[("solid.282840",360),("walnut.976249",7592),("metal.e6ac5a",360),
            ("wood.eec292",2368),("fabric.b58267",32256),("suede.dcbca1",88280),("metal.c79a61",416),
            ("fabric.f8d7b4",41968),("suede.528a82",4400),("solid.efca8a",384),("suede.c67669",4400)];
        const FLOOR:[(&str,usize);5]=[("walnut.976249",8596),("wood.eabe93",4212),
            ("wood.e6ba95",6140),("wood.e1b187",5004),("wood.edc9a4",5476)];
        let expected=match (self,mesh,name,p){
            (Self::Sofa,110,"Sofa",_)=>SOFA.get(p).copied(),
            (Self::HallFloor,69,"HallFloor",_)=>FLOOR.get(p).copied(),
            (Self::SofaSuede,110,"Sofa",5|8|10)=>SOFA.get(p).copied(),
            (Self::HallWood,69,"HallFloor",1..=4)=>FLOOR.get(p).copied(),
            (Self::HallZero|Self::HallRug,73,"HallRug",0)=>Some(("rug.739995",20964)),
            (Self::HallZero|Self::HallWall,74,"HallShell",0)=>Some(("hall.dbe7dc",26748)),
            _=>None,
        };
        expected.filter(|&(mat,_)|mat==tag).map_or(0,|(_,n)|n)
    }
}

#[cfg(test)]
thread_local!{
    static BORROW_GLB357_TEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static BORROW_GLB357_HITS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}

#[cfg(test)]
#[test]
#[ignore="exact live room, CPU only; borrowed GLB"]
fn borrow357_scene_cpu_bench(){
    use std::{time::Instant,hint::black_box};
    use sha2::{Digest,Sha256};
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/desktop/game");
    let bytes=std::fs::read(root.join("assets/studio.glb")).expect("pinned live GLB");
    let furniture=std::fs::read(root.join("furniture.json")).expect("pinned furniture");
    assert_eq!(format!("{:x}",Sha256::digest(&bytes)),"f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd");
    assert_eq!(format!("{:x}",Sha256::digest(&furniture)),"e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f");
    fn v3(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn bounds(v:Option<(Vec3,Vec3)>)->Option<([u32;3],[u32;3])>{v.map(|(a,b)|(v3(a),v3(b)))}
    // Exact section and scene witness, all current fields.
    let proof=|a:&Scene,b:&Scene|{
        assert_eq!(a.vertices.len(),b.vertices.len());
        assert!(a.vertices.iter().zip(&b.vertices).all(|(x,y)|x.map(f32::to_bits)==y.map(f32::to_bits)));
        assert_eq!(a.indices,b.indices);assert_eq!(a.transparent,b.transparent);assert_eq!(a.sections.len(),b.sections.len());
        assert_eq!((a.known_liquid_cavity127,a.exact_static280,&a.assembly_main_qa,a.phone_hand_indices150,a.opaque,a.body_start,a.water_start,a.mist_start),
                   (b.known_liquid_cavity127,b.exact_static280,&b.assembly_main_qa,b.phone_hand_indices150,b.opaque,b.body_start,b.water_start,b.mist_start));
        for (x,y) in a.sections.iter().zip(&b.sections){
            assert_eq!((x.end,x.variants,bounds(x.bounds),x.casts,x.wing,x.piece,x.panorama,x.bath_mirror,x.bath_solid309,x.early_generic321,x.hall_mirror,x.bath_roof265),
                       (y.end,y.variants,bounds(y.bounds),y.casts,y.wing,y.piece,y.panorama,y.bath_mirror,y.bath_solid309,y.early_generic321,y.hall_mirror,y.bath_roof265));
            assert_eq!((x.stock,x.snack_recipe,x.monster_lod,x.kitchen_assembly281,&x.depth_ranges,&x.wall_ranges283,&x.bath_ranges285,x.entry_wall283,x.entry_hidden284,x.portal350_wardrobe,x.portal350_wall,x.roof352_sofa),
                       (y.stock,y.snack_recipe,y.monster_lod,y.kitchen_assembly281,&y.depth_ranges,&y.wall_ranges283,&y.bath_ranges285,y.entry_wall283,y.entry_hidden284,y.portal350_wardrobe,y.portal350_wall,y.roof352_sofa));
            assert_eq!(x.roof352_roof,y.roof352_roof);
            assert_eq!(x.soc361,y.soc361);
            assert_eq!(x.nonbath435,y.nonbath435);
            assert_eq!(x.main_slices269.len(),y.main_slices269.len());assert_eq!(x.wardrobe_slices273.len(),y.wardrobe_slices273.len());
            assert!(x.main_slices269.iter().zip(&y.main_slices269).all(|(a,b)|a.0==b.0&&bounds(a.1)==bounds(b.1)));
            assert!(x.wardrobe_slices273.iter().zip(&y.wardrobe_slices273).all(|(a,b)|a.0==b.0&&v3(a.1)==v3(b.1)&&v3(a.2)==v3(b.2)));
            assert_eq!(x.wardrobe_primitives362.len(),y.wardrobe_primitives362.len());
            assert!(x.wardrobe_primitives362.iter().zip(&y.wardrobe_primitives362).all(|(a,b)|a.0==b.0&&v3(a.1)==v3(b.1)&&v3(a.2)==v3(b.2)));
        }
    };
    BORROW_GLB357_TEST.with(|f|f.set(false));BORROW_GLB357_HITS.with(|h|h.set(0));
    let a=Scene::load(&bytes,&furniture).unwrap();
    assert_eq!(BORROW_GLB357_HITS.with(|h|h.get()),0);
    BORROW_GLB357_TEST.with(|f|f.set(true));
    let b=Scene::load(&bytes,&furniture).unwrap();
    assert_eq!(BORROW_GLB357_HITS.with(|h|h.get()),1);
    proof(&a,&b);
    let counts=(a.vertices.len(),a.indices.len(),a.sections.len());
    drop(a);drop(b);
    let mut times:[Vec<f64>;2]=std::array::from_fn(|_|Vec::with_capacity(10));
    let before=BORROW_GLB357_HITS.with(|h|h.get());
    for i in 0..12{
        for arm in [i%2,1-i%2]{
            BORROW_GLB357_TEST.with(|f|f.set(arm==1));
            let start=Instant::now();
            let scene=black_box(Scene::load(black_box(&bytes),black_box(&furniture)).unwrap());
            let elapsed=start.elapsed().as_secs_f64()*1000.;
            assert_eq!((scene.vertices.len(),scene.indices.len(),scene.sections.len()),counts);
            if i>=2{times[arm].push(elapsed);}
        }
    }
    assert_eq!(BORROW_GLB357_HITS.with(|h|h.get())-before,12);
    BORROW_GLB357_TEST.with(|f|f.set(false));
    for t in &mut times{t.sort_by(f64::total_cmp);assert_eq!(t.len(),10);}
    eprintln!("BORROW_GLB357 proof pairs=10 actual=12 bin_bytes=181218604 vertices={} indices={} sections={} exact=1 p50_ms={:.3}->{:.3} p90_ms={:.3}->{:.3}",
        counts.0,counts.1,counts.2,times[0][4],times[1][4],times[0][8],times[1][8]);
}

impl Scene {
    pub fn load(bytes: &[u8], furniture:&[u8]) -> Result<Self,String> {
        use sha2::{Digest,Sha256};
        let scene_hash145=format!("{:x}",Sha256::digest(bytes));
        let furniture_hash357=format!("{:x}",Sha256::digest(furniture));
        // Wardrobe151 and 153 differ only in the two wardrobe meshes; the kitchen geometry is byte-identical.
        let known_wardrobe151=scene_hash145=="31303971e592cf5b8849f49712ce501fd1637b25e6613d541e6e396f4fa1a5ed" || scene_hash145=="9e4fcd4d638ad025a067bf54acdea6bdae0947e08270cd2847d0d4e91aae2cc7" || scene_hash145=="88bbc4b095570cf8dce84e613069a11b9c18e1aff543da579f22864786aa1f7d" || scene_hash145=="37e411066bf24407bd705a8d1329224d952cd838fcff5be6948eceee64f7c0aa" || scene_hash145=="d8d75b4fe64ca15594d490807e764ba787a30a70d14b94e804e74d9323af8d65" || scene_hash145=="63b22bfd8884d8cc9fca6d0c474f750679c3fdf608e453ca5a0d018dc3cfb81c" || scene_hash145=="e29ce06882f0e70a3619bc0d8279d172b8ccc89bdb671c648c4397142a7a93f9" || scene_hash145=="b53c1896e752fdb5bd3afe07956ca1a22d33a07e1d5bf86288b02071ece7db9f" || scene_hash145=="a9a072e97cff94038f076716e52f86704fe3d64adc1e44892a723a08f7e05a0f" || scene_hash145=="0b39221ee023da7b48721554663e7582fee093c0cfda3d91344b307b3440f876" || scene_hash145=="d7761f2312035e5984c31a737a70651e1a0464f16bafa3ca056639df68b61695" || scene_hash145=="c7605ad8615577088c7c39a5008f92b69a51c23447c11257d5b942eb9a28e418" || scene_hash145=="2c62bd8d264e3ccd36d91425cd6f92b288e1a1c33d6eb4a5592b41f99966eedb" || scene_hash145=="e33cb2c432405771205737e48868e6f1eee4f6e5438e8a37a86093271ec72cee" || scene_hash145=="faf62807829b49712879032a3eb0b90fb8eb4fd68cb952d535e64c3e1c9957ac" || scene_hash145=="d366476c80af06d90f86dfb21274c6d52f79f901547347e58903ee6f03cae499" || scene_hash145=="16a7a2de2d7d85b233b2838fbab8ad71e8b4b4f650eb86286360a751d78a14b2" || scene_hash145=="a158ec666a7fc0d460e53781a0357b63f3d4a62d8e4621b00af2b664c8b846a3" || scene_hash145=="4864fee337cb818fbd75eefaf556c0089310e42f6e63b3c371385af16cdc6fac" || scene_hash145=="a79d62f38272aa1f3d119593ac1f2ae954004684042ab134da02d16b771bfa29" || scene_hash145=="4925b600e894b3fc21e70eb8257c82e374c979663c77b66c8bd4b6101306e0d4" || scene_hash145=="861eb402adf5ec15d847185c8a51d968fc7237a327624ba117a5fd2b296ddedb" || scene_hash145=="9a70c84b3669c4f5cdf661bb5b2895bf19e235b435ed381df1cded083b6cb74b" || scene_hash145=="70ee061bdd43dc6528e020206c684c9b3d164405ab625cbebf7830da5696cb55" || scene_hash145=="cabbd46d8d5a3edd7a7acdab38a659e8fcc3d949a7f01b9f7e066a483383c002" || scene_hash145=="6590217d3ea06c4db5dbfaeb116d3a58d522e8c7ac712d33db9d3cc7960803c0" || scene_hash145=="f93a4de63aa066d00b5ea5df3e3c09bec812ad615276d9e875fa6e6e435085c4" || scene_hash145=="024b614f301ffe69e68b15911093f769b5aa11d26d15234272815b07ac377422" || scene_hash145=="362190b638ae454dea280c9971293c4cf05d5e6fc07b24a6685722fe4f607643" || scene_hash145=="c63d7b65272a75bda926b6a67c48c8a263d94bc5e3c3702e56fc562c9ee8ee78" || scene_hash145=="8af752494c8b38b0f053b7f54268aa8fddf1027a75d1275a0786ee5f478f61af" || scene_hash145=="c84652819dac7971c451b044097d76831671ea92459bb35dc2808260f8003657" || scene_hash145=="706b7a43bcc5950c7acfe6c5469cd6d5aff2e8affba1ab917ee231a9e73a4145" || scene_hash145=="037afb6a4419fe71fb72251382c361197275a6ffa839eba94c12c34d4d45795c" || scene_hash145=="991b827dddd60084f6c9c66ac6090b5706cf71664e492533d528d394f2376d7c" || scene_hash145=="2fa8df8f7279ae3a75bc44b5e4693c68cbd26035f0dee2a7d51ced305662c99f" || scene_hash145=="4b25ac0bc29fbe9ab846a66a66759658085a47a520a12f401b310fd781b4a1a0" || scene_hash145=="a561db94a582a903ec23da013b8f9cafff669b993d31423b9216abd97f70f365" || scene_hash145=="07e6fcf9d88fec4a2aeca62e73ee5fb3650d40eafb73cb6e140f0bec00378595" || scene_hash145=="d4c21e23163478f3560e04cdce6c0f0c59f3c6fc64ce6a84d0f033032601e458" || scene_hash145=="55aa3c3a4c8c30a0e71a1d93d4e09294d271ac88887856e61ace35e272c2fa51" || scene_hash145=="18a2f69648fc207508178baab6bea909ff60e5d4f58f9930d3d09eb9b74327be" || scene_hash145=="70adbbe58af3464de9edaa05bdd8ad6ca36df9c0a80d29369721e4384887f3c0" || scene_hash145=="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd";
        let kitchen145=scene_hash145=="c2e869462298aa647d19a26091ca6fbdcaf768f89ba24decf8ad771a55e54204" || known_wardrobe151;
        #[cfg(feature="room-dev")]
        let slice269=std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_SLICE269").as_deref()==Ok("on")
            && scene_hash145=="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd"
            && furniture_hash357=="e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f";
        #[cfg(not(feature="room-dev"))]
        let slice269=false;
        let wardrobe273=cfg!(feature="room-dev") && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_WARDROBE_OCCLUSION273").as_deref()==Ok("on")
            && scene_hash145=="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd"
            && furniture_hash357=="e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f";
        // gltf::Gltf::from_slice clones the BIN Cow to Vec. For the exact
        // pinned binary scene, retain the parser's original borrowed Cow
        // instead. Its JSON wrapper performs the same Document validation.
        #[cfg(feature="room-dev")]
        let request357={
            let visual_qa=std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some();
            let qa=visual_qa
                && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                && std::env::var("OPENANI_QA_BORROW_GLB357").as_deref()==Ok("1");
            // Same isolated Preview356 production gate as async startup;
            // explicit opt-in, not a default and never used by the ordinary EXE.
            let preview=cfg!(target_os="windows") && !visual_qa
                && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
                && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_none()
                && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
                && std::env::var("OPENANI_PERF_STARTUP356").as_deref()==Ok("1")
                && std::env::var("OPENANI_PERF_BORROW_GLB357").as_deref()==Ok("1")
                && std::env::args_os().any(|a|a=="--game-room")
                && std::env::current_exe().ok().is_some_and(|exe|
                    exe.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356"));
            qa||preview
        };
        #[cfg(not(feature="room-dev"))]
        let request357=false;
        #[cfg(test)]
        let request357=request357||BORROW_GLB357_TEST.with(|f|f.get());
        let glb357=if request357
            && scene_hash145=="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd"
            && furniture_hash357=="e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f"
            && bytes.starts_with(b"glTF"){
            Some(gltf::binary::Glb::from_slice(bytes).map_err(|e|e.to_string())?)
        }else{None};
        let borrowed357=glb357.as_ref().is_some_and(|g|matches!(g.bin.as_ref(),Some(std::borrow::Cow::Borrowed(_))));
        let doc=if borrowed357{
            let glb=glb357.as_ref().expect("borrowed GLB witness");
            let json:gltf::json::Root=gltf::json::deserialize::from_slice(glb.json.as_ref()).map_err(|e|e.to_string())?;
            let document=gltf::Document::from_json(json).map_err(|e|e.to_string())?;
            // Skins::load and mesh iteration consume Document only.
            gltf::Gltf{document,blob:None}
        }else{gltf::Gltf::from_slice(bytes).map_err(|e| e.to_string())?};
        let skins=super::furniture::Skins::load(furniture,&doc)?;
        let data=if borrowed357{
            let bin=glb357.as_ref().and_then(|g|g.bin.as_deref()).ok_or("missing borrowed geometry")?;
            #[cfg(test)]
            {
                assert_eq!(bin.len(),181_218_604);
                assert!(bin.as_ptr() as usize>=bytes.as_ptr() as usize);
                assert!((bin.as_ptr() as usize)+bin.len()<=(bytes.as_ptr() as usize)+bytes.len());
                BORROW_GLB357_HITS.with(|n|n.set(n.get()+1));
            }
            #[cfg(not(test))]
            eprintln!("BORROW_GLB357 exact borrowed BIN bytes={}",bin.len());
            bin
        }else{doc.blob.as_deref().ok_or("missing geometry")?};
        let depth_mode = std::env::var("OPENANI_ROOM_DEPTH_PREPASS").unwrap_or_default();
        #[cfg(feature="room-dev")]
        let depth268=std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && matches!(std::env::var("OPENANI_QA_DEPTH268").as_deref(),Ok("control"|"on"))
            && depth_mode=="bedroom" || depth_mode=="audited271";
        #[cfg(not(feature="room-dev"))]
        let depth268=depth_mode=="audited271";
        let depth268_geo=depth268
            && scene_hash145=="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd"
            && furniture_hash357=="e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f";
        #[cfg(feature="room-dev")]
        if depth268{eprintln!("DEPTH268_QA exact scene and furniture={depth268_geo}");}
        // Isolated A/B: preserve the audited set, optionally add one exact
        // opaque body primitive. Border, stitches and fringe remain colour-only.
        let rug_depth280=cfg!(feature="room-dev") && depth_mode=="audited271"
            && depth268_geo && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var("OPENANI_QA_RUG_DEPTH280").as_deref()==Ok("on");
        #[cfg(feature="room-dev")]
        let legacy_kitchen=std::env::var_os("OPENANI_QA_KITCHEN_LEGACY").is_some();
        #[cfg(not(feature="room-dev"))]
        let legacy_kitchen=false;
        // Development-only A/B of both submission improvements without a second EXE.
        #[cfg(feature="room-dev")]
        let legacy_kitchen_visibility=std::env::var_os("OPENANI_QA_KITCHEN_VISIBILITY_LEGACY").is_some();
        #[cfg(not(feature="room-dev"))]
        let legacy_kitchen_visibility=false;
        #[cfg(feature="room-dev")]
        let legacy_monster_lod=std::env::var_os("OPENANI_QA_MONSTER_LOD_LEGACY").is_some();
        #[cfg(not(feature="room-dev"))]
        let legacy_monster_lod=false;
        // Opt-in QA only; runtime also requires the exact external room shader pair.
        // Preserve the published audited271 occluders and their exact shader gate.
        // Add the sofa only by explicit room-dev QA choice; control remains untouched.
        let sofa_requested277 = (depth_mode.is_empty() && std::env::var("OPENANI_QA_SOFA_DEPTH277").as_deref()==Ok("on"))
            || (depth_mode=="audited271" && std::env::var("OPENANI_QA_SOFA_AUDITED278").as_deref()==Ok("on"));
        let sofa_depth277 = cfg!(feature="room-dev") && sofa_requested277
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_none()
            && scene_hash145=="f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd"
            && furniture_hash357=="e3566b3a06430868d71e9287dfd6c6c520a3da027aabea01951d407ee131dc2f";
        // Runtime shader gate remains the stock exact audited271 gate.
        let kitchen_depth280 = cfg!(feature="room-dev") && depth268_geo && depth_mode=="audited271"
            && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_none()
            && !slice269
            && std::env::var("OPENANI_QA_KITCHEN_DEPTH280").as_deref()==Ok("on");
        let wall_flags283=if depth268_geo && !slice269 {wall_qa283()}else{0};
        let assembly_groups=if !depth268_geo{[None,None]}
            else if AssemblyMainQa::combined(){[Some(AssemblyMainQa::Sofa),Some(AssemblyMainQa::HallFloor)]}
            else{[AssemblyMainQa::requested(),None]};
        let mut assembly_main_qa:[Vec<(i32,i32)>;2]=Default::default();
        let mut assembly_main_raw=[0_usize;2];
        let bath_depth285=depth268_geo && !slice269 && bath_depth_qa285();
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut sections = Vec::new();
        let mut transparent = Vec::new();
        let mut glass_ranges:Vec<(i32,u32,u16,Option<usize>)> = Vec::new();
        let mut body = Vec::new();
        let mut water = Vec::new();
        let mut mist = Vec::new();

        for mesh in doc.meshes() {
            let Some((name,variants))=skins.binding(mesh.name().unwrap_or_default()) else { continue; };
            if matches!(name,"BathMakeupHead205"|"BathMakeupArm205"){continue;}
            let part = if name=="ShowerSpray" {96} else {PARTS.iter().position(|&s| s==name).unwrap_or(0)};
            let part=match name {"BathMakeupHead205"=>125,"BathMakeupArm205"=>126,"BathHandset204"=>155,"BathHose204"=>156,"BathServiceTowel204"=>169,"BathServiceHatch229"=>176, "BathCottonLid204"=>119,"BathCottonPad204"=>120,"BathBrushRose204"=>121,"BathBrushTeal204"=>122,"BathRinseCup204"=>123,"BathPasteTube226"=>171,"BathPasteRose226"=>172,"BathPasteTeal226"=>173,"BathCottonReserveLow226"=>174,"BathCottonReserveHigh226"=>175,"BathHamperLiner203"=>166,"BathHamperFold204"=>167,"BathWetHook203"=>168,"BathSoapPump203"=>116,"BathHandTowel203"=>117,"BathSoapDose203"=>118,"FridgeContents"=>86,"FridgeLower"=>98,"FridgeUpper"=>99,"KitchenLid"=>100,"KitchenSteam"=>101,"KitchenMeal"=>102,"KitchenCabinetDoors"=>105,"KitchenDrinks"=>103,"KitchenSnacks"=>104,"KitchenAppliances"=>106,"KitchenMicrowave"=>107,"KitchenStockFood"=>108,"VanityDrawerLow"=>151,"VanityDrawerHigh"=>152,"BathVanityStream"=>153,"BathCurtainCloth"=>154,"BathScreenPane2"=>181,"BathScreenFrame2"=>182,"BathCurtainRail"=>183,"BathBridge203"=>157,_=>part};
            let first=indices.len();
            let glass_start=transparent.len();
            let mut depth_ranges=Vec::<(i32,i32)>::new();
            let mut wall_ranges283=Vec::<(i32,i32)>::new();
            let mut bath_ranges285=Vec::<(i32,i32)>::new();
            let kitchen_split=name=="KitchenMeal" && part==102 && !legacy_kitchen;
            // Coalesce adjacent opaque ranges while keeping exact index order.
            let mut kitchen_runs=Vec::<(usize,bool)>::new();
            let mut kitchen_end=first;
            // Closed, opaque static-world occluders only. Geometry for clipped backgrounds,
            // moving props, throws, masked fabrics and surfaces that do not write opaque
            // depth does not enter the prepass.
            #[cfg(feature="room-dev")]
            let living_depth_test=std::env::var_os("OPENANI_QA_PERF_LIVING_DEPTH").is_some();
            #[cfg(not(feature="room-dev"))]
            let living_depth_test=false;
            // Test only solid receivers. A zip/custom asset with matching
            // shaders but unknown geometry receives no depth submissions.
            let depth_mesh=if depth268{
                depth268_geo && matches!(name,"HallFloor"|"HallShell"|"BedroomFloor"|"BedroomFloor@finish"|"Shell"|"DadoPanels"|"DadoTrim"|"Desk"|"BedCabinet"|"LowTable")
            }else if living_depth_test {matches!(name,"HallFloor"|"HallShell")} else {match depth_mode.as_str() {
                "bedroom" => matches!(name,"BedroomFloor"|"BedroomFloor@finish"|"Shell"|"DadoPanels"|"DadoTrim"|"Desk"|"Bed"|"BedCabinet"|"LowTable"|"HallFloor"|"HallShell"),
                "shell" => matches!(name,"HallFloor"|"HallShell"),
                "1" => matches!(name,"HallFloor"|"HallShell"|"HallRug"|"Kitchen"|"DiningTable"|"MediaUnit"|"Workbench"|"Sofa"),
                _ => false,
            }};
            let mut lo=Vec3::splat(f32::INFINITY);
            let mut hi=-lo;
            let plan362=cfg!(feature="room-dev") && depth268_geo && name=="WardrobeShared" && part==0
                && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
                && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
                && matches!(std::env::var("OPENANI_QA_WARDROBE_PRIMITIVE362").as_deref(),Ok("control"|"on"));
            let mut wardrobe_primitives362=Vec::new();let mut wardrobe_bad362=false;
            for (piece145,p) in mesh.primitives().enumerate() {
                let primitive_first362=indices.len();
                if p.mode()!=gltf::mesh::Mode::Triangles { return Err(format!("{name}: expected triangles")); }
                let tag = p.material().name().ok_or("missing surface")?;
                if name=="BathShell" && super::bathmakeup205::removed_mount269(
                    tag,p.indices().map_or(0,|a|a.count()),p.bounding_box().min,p.bounding_box().max){continue;}
                let (kind,hex) = tag.split_once('.').ok_or("missing pigment")?;
                // The outdoor stage keeps its printed shadows. Indoor occlusion
                // is evaluated on the receiver, so it never writes decal depth.
                if kind=="shadow" && name!="Stage" { continue; }
                // A printed product plate is an opaque non-decor material with a decimal artwork ID.
                let food_print=kind=="food107";
                let (material,[r,g,b])=if food_print {
                    let id=hex.parse::<u8>().map_err(|_| format!("invalid food artwork {tag}"))?;
                    if id<10 || id>26 { return Err(format!("invalid static food artwork {tag}")); }
                    (64,[id,255,255])
                }else{
                    let material=MATERIALS.iter().position(|&s|s==kind).ok_or_else(||format!("unknown {tag}"))?;
                    let [_,r,g,b]=u32::from_str_radix(hex,16).map_err(|e|e.to_string())?.to_be_bytes();
                    (material,[r,g,b])
                };
                // Fraction stays below 0.5 so legacy shaders round to the same material.
                let slot=if food_print {0.}else{super::decor::finish_slot(name,kind,tag)};
                let kitchen_finish=super::decor::KitchenFinish::for_surface(name,tag);
                let id = vertices.len() as u32;
                let reader = p.reader(|b| (b.index()==0).then_some(data));
                let positions = reader.read_positions().ok_or("missing positions")?;
                let normals = reader.read_normals().ok_or("missing normals")?;
                let coords = reader.read_tex_coords(0).ok_or("missing UVs")?.into_f32();
                // Blender bakes cavity and diffuse visibility into a second UV
                // set. Older rooms and user models without a bake remain lit.
                let mut visibility=reader.read_tex_coords(1).map(|uv| uv.into_f32());
                let count = positions.len() as u32;
                if normals.len()!=positions.len() || coords.len()!=positions.len()
                    || visibility.as_ref().is_some_and(|v| v.len()!=positions.len()) {
                    return Err(format!("{name}: mismatched vertex attributes"));
                }
                for (([x,y,z],[nx,ny,nz]),[u,v]) in positions.zip(normals).zip(coords) {
                    let [x,y,z]=if matches!(name,"DiningTable"|"DiningChair0"|"DiningChair1"){
                        super::furniture::dining_at(x,y,z).to_array()
                    }else if name=="Planters" && x<0.{
                        [x+super::furniture::FLOOR_PLANT_DX,y,z+super::furniture::FLOOR_PLANT_DZ]
                    }else{[x,y,z]};
                    let [near,wide]=visibility.as_mut().and_then(Iterator::next).unwrap_or([1.;2]);
                    lo=lo.min(vec3(x,y,z));
                    hi=hi.max(vec3(x,y,z));
                    let slot=kitchen_finish.slot([x,y,z],u).map_or(slot,|i|(i+1) as f32/256.);
                    let screen=(name=="DeskShared" || name=="CaseLed")
                        && (0.971..1.51).contains(&y) && (-2.709..-2.565).contains(&z)
                        && (x.abs()-0.42).abs()<0.411;
                    let neck=name=="DeskShared" && (0.814..1.207).contains(&y)
                        && (-2.753..-2.678).contains(&z) && (x.abs()-0.42).abs()<0.038;
                    let monitor_part=if neck {242+usize::from(x>0.)}
                        else if screen {240+usize::from(x>0.)}else{part};
                    // Fractional rig tag rounds back to original static part 0.
                    // This explicitly excludes the neighbouring BathShell niche receiver.
                    let dose_tag=if name=="Bath" && (6.49..6.592).contains(&x) && (1.11..1.45).contains(&y){
                        if (5.90..6.038).contains(&z){0.125}
                        else if (6.065..6.188).contains(&z){0.25}else{0.}
                    }else{0.};
                    vertices.push([x,y,z,nx,ny,nz,u,v,r as f32/255.,g as f32/255.,b as f32/255.,
                        material as f32+slot,monitor_part as f32+dose_tag,near,wide]);
                }
                let destination = match kind {
                    "water" if name=="BathWater" => &mut water,
                    "mist" | "flame" => &mut mist,
                    "hand" => &mut body, "shadow" | "glass" => &mut transparent,
                    _ => &mut indices,
                };
                let start=destination.len();
                // The bundled scene retains empty index accessors in Shell. Keep
                // the vertices and primitive bookkeeping, but do not invoke the
                // glTF iterator's count-minus-one arithmetic for an empty range.
                let accessor=p.indices().ok_or("missing indices")?;
                if accessor.count()!=0 {
                    let faces = reader.read_indices().ok_or("missing indices")?.into_u32();
                    if faces.len()%3!=0 { return Err(format!("{name}: incomplete triangle")); }
                    for i in faces {
                        if i>=count { return Err(format!("{name}: vertex index out of bounds")); }
                        destination.push(id+i);
                    }
                }
                // Only static storage pieces in the bundled GLB. Pickable food, drawers
                // and all their action volumes keep their authored coordinates.
                if kitchen145 && name=="FridgeContents" {
                    if (33..=37).contains(&piece145) {
                        // Nest a smaller lidded box on the original one. Preserve its print UVs.
                        let base=vertices.len() as u32;
                        for i in id..id+count {
                            let mut v=vertices[i as usize];
                            let pos=vec3(-3.623,1.756,3.697)+(vec3(v[0],v[1],v[2])-vec3(-3.620,1.696,3.697))*0.88;
                            v[..3].copy_from_slice(&pos.to_array());
                            if piece145==33 {v[8..11].copy_from_slice(&[0.81,0.51,0.35]);}
                            if piece145==34 {v[8..11].copy_from_slice(&[0.94,0.76,0.54]);}
                            vertices.push(v);lo=lo.min(pos);hi=hi.max(pos);
                        }
                        let end=destination.len();
                        for i in start..end {let index=destination[i];destination.push(base+(index-id));}
                    }
                    // Group the three back-row sauces by height, with room for the front parcels.
                    let shift=match piece145 {
                        90..=97=>vec3(0.043,0.,0.016),
                        98..=105=>vec3(0.036,0.,-0.093),
                        106..=113=>vec3(0.016,0.,-0.041),
                        _=>Vec3::ZERO,
                    };
                    if shift!=Vec3::ZERO{
                        for v in &mut vertices[id as usize..id as usize+count as usize] {
                            v[0]+=shift.x; v[2]+=shift.z;
                            let pos=vec3(v[0],v[1],v[2]);lo=lo.min(pos);hi=hi.max(pos);
                        }
                    }
                }
                // Keep the same moving door and all seal/hinge geometry. The
                // authored 30 oven-like grille bars (360 triangles) become a
                // filtered perforation on the existing smoked pane. Strict
                // bounds, tag and expected count make unknown models fall back.
                if name=="KitchenMicrowave" && tag=="solid.182b37" && destination.len()-start==1584{
                    let coarse=|tri:&[u32]|tri.iter().all(|&i|{
                        let v=&vertices[i as usize];
                        v[6]==1. && (-3.50036..=-3.49859).contains(&v[0])
                            && (1.0679..=1.2286).contains(&v[1])
                            && (4.4659..=4.7021).contains(&v[2])
                    });
                    let bars=destination[start..].chunks_exact(3).filter(|tri|coarse(tri)).count();
                    if bars==360{
                        let mut out=start;
                        for i in (start..destination.len()).step_by(3){
                            if !coarse(&destination[i..i+3]){
                                destination.copy_within(i..i+3,out);
                                out+=3;
                            }
                        }
                        destination.truncate(out);
                    }
                }
                // Reuse three of the authored steam ribbons in the same glass
                // range. No new asset, section, texture or draw for cold fog.
                if name=="KitchenSteam" && kind=="glass" {
                    let start_vertex=vertices.len() as u32;
                    for j in id..id+count{let mut vertex=vertices[j as usize];vertex[12]=109.;vertices.push(vertex);}
                    let end=destination.len();
                    for face in (start..end).step_by(3){
                        let [a,b,c]=[destination[face],destination[face+1],destination[face+2]];
                        if (vertices[a as usize][7]+vertices[b as usize][7]+vertices[c as usize][7])<9. {
                            destination.extend([a,b,c].map(|t|start_vertex+t-id));
                        }
                    }
                }
                for (ix,group) in assembly_groups.iter().enumerate().filter_map(|(ix,g)|g.map(|g|(ix,g))).filter(|(_,g)|g.assembly()==part){
                    let expected=group.expected(mesh.index(),name,piece145,tag);
                    if expected>0 && p.material().alpha_mode()==gltf::material::AlphaMode::Opaque
                        && matches!(kind,"solid"|"walnut"|"metal"|"wood"|"fabric"|"suede"|"rug"|"hall")
                        && destination.len()-start==expected*3
                        && destination[start..].iter().all(|&j|{
                            let v=&vertices[j as usize];
                            (v[12]+0.5) as usize==part && group.kind().is_none_or(|k|(v[11]+0.5) as usize==k)
                        })
                    {
                        let span=(start as i32,destination.len() as i32);
                        // These exact meshes share no EBO intervals. Coalesce consecutive
                        // primitives in a single mesh, never across distinct sections.
                        match assembly_main_qa[ix].last_mut(){
                            Some((_,end)) if *end==span.0 && start>first=>*end=span.1,
                            _=>assembly_main_qa[ix].push(span),
                        }
                        assembly_main_raw[ix]+=1;
                    }
                }
                if rug_depth280 && name=="HallRug" && part==0 && piece145==0
                    && tag=="rug.739995" && p.material().alpha_mode()==gltf::material::AlphaMode::Opaque
                    && destination.len()-start==20_964*3 && depth_ranges.is_empty()
                    && p.indices().is_some_and(|idx|idx.count()==20_964*3)
                {
                    let bb=p.bounding_box();
                    if bb.min[1]>0.000099 && bb.max[1]<0.016001 &&
                       bb.min[0]>1. && bb.max[0]<3.4 && bb.min[2]>5.6 && bb.max[2]<9.3{
                        depth_ranges.push((start as i32,destination.len() as i32));
                        eprintln!("RUG_DEPTH280 exact raw p0 opaque triangles=20964");
                    }
                }
                // The opaque destination is implied by this strict surface allowlist.
                // Assets tagged BLEND or MASK never enter even if mislabeled by material.
                let sofa_surface277=sofa_depth277 && name=="Sofa" && part==75
                    && matches!(kind,"solid"|"wood"|"metal"|"walnut"|"fabric"|"suede");
                if (sofa_surface277 || (depth_mesh && (!depth268 || matches!(kind,"solid"|"wood"|"metal"|"ceramic"|"walnut"|"hall")))) &&
                    p.material().alpha_mode()==gltf::material::AlphaMode::Opaque &&
                    matches!(kind,"solid"|"wood"|"metal"|"fabric"|"ceramic"|"rug"|"walnut"|"suede"|"enamel"|"hall"|"tile") &&
                    start<destination.len()
                {
                    let range=(start as i32,destination.len() as i32);
                    match depth_ranges.last_mut() {
                        Some((_,end)) if *end==range.0 => *end=range.1,
                        _ => depth_ranges.push(range),
                    }
                }
                if kitchen_depth280 && name=="Kitchen" && part==86 && mesh.index()==75
                    && p.material().alpha_mode()==gltf::material::AlphaMode::Opaque
                {
                    let expected=match (piece145,tag) {
                        (0,"metal.38444d")=>6336, (1,"walnut.976249")=>9368,
                        (5,"ceramic.ffffff")=>3308,
                        (12,"enamel.fff3dc")=>2088,
                        (23,"tile.ffffff")=>1864, (43,"enamel.b5cac5")=>1773,
                        _=>0,
                    };
                    if expected>0 && destination.len()-start==3*expected {
                        depth_ranges.push((start as i32,destination.len() as i32));
                    }
                }
                if wall_flags283!=0 && part==0 && p.material().alpha_mode()==gltf::material::AlphaMode::Opaque {
                    let expected=match (mesh.index(),name,piece145,tag) {
                        (105,"Shell",0,"wall.91bdbc") if wall_flags283&1!=0=>3080,
                        (105,"Shell",3,"wall.f8e4d1") if wall_flags283&1!=0=>4978,
                        (105,"Shell",4,"wall.f9e5d7") if wall_flags283&1!=0=>3080,
                        (105,"Shell",5,"wall.fff1de") if wall_flags283&1!=0=>2832,
                        (61,"EntryShell",0,"entry.f8e4d1") if wall_flags283&2!=0=>4750,
                        _=>0,
                    };
                    if expected>0 && destination.len()-start==3*expected {
                        wall_ranges283.push((start as i32,destination.len() as i32));
                    }
                }
                if bath_depth285 && p.material().alpha_mode()==gltf::material::AlphaMode::Opaque {
                    let expected=match (mesh.index(),name,part,piece145,tag) {
                        (7,"BathShell",0,0,"tile.d9eee7")=>4136,
                        (7,"BathShell",0,2,"bath.e2e1ed")=>4808,
                        (7,"BathShell",0,12,"tile.d9eee7")=>6,
                        (4,"BathFloor",91,0,"tile.ece8d9")=>4053,
                        _=>0,
                    };
                    if expected>0 && destination.len()-start==3*expected {
                        bath_ranges285.push((start as i32,destination.len() as i32));
                    }
                }
                // Bake the small tray layout once. Solid filters use U for
                // their visibility threshold, so the batch never needs rebuilding.
                if name=="Stub" {
                    let end=vertices.len();
                    let indices_end=destination.len();
                    for slot in (0..super::kit::STUB_SLOTS).rev() {
                        let transform=super::kit::stub_slot(slot);
                        let offset=if slot==0 { 0 } else { vertices.len() as u32-id };
                        for i in id as usize..end {
                            let mut v=vertices[i];
                            let point=transform.transform_point3(vec3(v[0],v[1],v[2]));
                            let normal=transform.transform_vector3(vec3(v[3],v[4],v[5]));
                            v[..3].copy_from_slice(&point.to_array());
                            v[3..6].copy_from_slice(&normal.to_array());
                            v[6]=slot as f32+0.5;
                            if slot==0 { vertices[i]=v; } else { vertices.push(v); }
                        }
                        if slot>0 {
                            for index in start..indices_end {
                                destination.push(destination[index]+offset);
                            }
                        }
                    }
                }
                // Mirror the same open hand for the left support without
                // requiring a new room asset or another draw call.
                if name=="Palm" && kind=="hand" {
                    let end=vertices.len();
                    for i in id as usize..end {
                        let mut v=vertices[i];
                        v[12]=23.;
                        vertices.push(v);
                    }
                    for i in start..destination.len() {
                        let index=destination[i]+count;
                        destination.push(index);
                    }
                }
                if kitchen_split && indices.len()>kitchen_end {
                    let verts=&vertices[id as usize..id as usize+count as usize];
                    let fixed=verts.first().is_some_and(|v| {
                        let tag=v[6];
                        kitchen_fixed_tag(tag) && verts.iter().all(|v|v[6]==tag &&
                            (tag!=20. || (v[2]>6.25 && v[2]<6.85)))
                    });
                    kitchen_end=indices.len();
                    match kitchen_runs.last_mut() {
                        Some((end,was_fixed)) if *was_fixed==fixed=>*end=kitchen_end,
                        _=>kitchen_runs.push((kitchen_end,fixed)),
                    }
                }
                // Record actual packed opaque range, after all loader work for
                // this primitive (transparent glass must not enter this list).
                if plan362 && indices.len()>primitive_first362{
                    let end=indices.len();let mut low=Vec3::splat(f32::INFINITY);let mut high=-low;
                    if p.indices().map_or(0,|a|a.count())!=end-primitive_first362
                        || piece145==18 || (end-primitive_first362)%3!=0 {wardrobe_bad362=true;}
                    for &j in &indices[primitive_first362..end]{
                        let v=&vertices[j as usize];let p=vec3(v[0],v[1],v[2]);
                        if !v.iter().all(|x|x.is_finite()) || v[12]!=0. {wardrobe_bad362=true;}
                        low=low.min(p);high=high.max(p);
                    }
                    let c=(low+high)*0.5;let e=(high-low)*0.5+Vec3::splat(0.035);
                    if !c.is_finite() || !e.is_finite() || (c-e).x<2.15 || (c+e).x>2.83
                        || (c-e).y<0.06 || (c+e).y>2.29 || (c-e).z<0.58 || (c+e).z>2.73{wardrobe_bad362=true;}
                    wardrobe_primitives362.push((end as i32,c,e));
                }
            }
            // Adapted Food Kit produce. Join existing ranges so culling and hand transforms stay intact.
            if part==108 || part==106{
                for packed in include_bytes!("assets/produce112.bin").chunks_exact(60){
                    if packed[48..52]!=(part as f32).to_le_bytes(){continue;}
                    let vertex:Vertex=std::array::from_fn(|i|f32::from_le_bytes(packed[4*i..4*i+4].try_into().unwrap()));
                    let at=vec3(vertex[0],vertex[1],vertex[2]);
                    lo=lo.min(at);hi=hi.max(at);
                    indices.push(vertices.len() as u32);
                    vertices.push(vertex);
                }
            }
            // Each visible frame can show exactly one snack recipe. Reorder
            // only mutually exclusive opaque triangles, retaining their exact
            // primitive order within the recipe. If a custom asset contains
            // mixed or unknown tags, keep its original index order and draw.
            if !legacy_kitchen_visibility && part==104 && name=="KitchenSnacks" &&
                indices.len()>first && depth_ranges.is_empty()
            {
                let mut buckets:[Vec<u32>;7]=std::array::from_fn(|_|Vec::new());
                let pure=indices[first..].chunks_exact(3).all(|tri|{
                    let recipe=vertices[tri[0] as usize][6];
                    if recipe.fract()!=0. || !(0.0..=6.0).contains(&recipe) ||
                        tri.iter().any(|&v|vertices[v as usize][6]!=recipe) {return false;}
                    buckets[recipe as usize].extend_from_slice(tri);
                    true
                });
                if pure {
                    indices.truncate(first);
                    for (recipe,bucket) in buckets.into_iter().enumerate() {
                        if bucket.is_empty() {continue;}
                        indices.extend_from_slice(&bucket);
                        let mut section=Section::new(name,part,lo,hi,indices.len() as i32,variants);
                        section.snack_recipe=Some(recipe as u8);
                        sections.push(section);
                    }
                    #[cfg(feature="room-dev")]
                    if std::env::var_os("OPENANI_QA_KITCHEN_VISIBILITY").is_some() {
                        eprintln!("QA kitchen snack triangles {}",(indices.len()-first)/3);
                    }
                } else {
                    sections.push(Section::new(name,part,lo,hi,indices.len() as i32,variants));
                }
            } else if part==103 && indices.len()>first && !legacy_monster_lod {
                // 0=all original opaque drink geometry; remaining buckets
                // are close or shelf meshes for each of the five Monster cans.
                fn monster_bucket(v:&Vertex)->usize {
                    if !(13.99..15.30).contains(&v[7]) {
                        // Non-LOD bottles, labels, caps and colored liquid.
                        // Closed fridge: skip whole invisible opaque sections.
                        return match v[6] as i32 {
                            114|124|145=>19,115|125|146=>20,116|126|147=>21,
                            117|127|148=>22,118|128|149=>23,_=>0,
                        };
                    }
                    let slot=match v[6] as i32 {
                        110|120=>0,111|121=>1,112|122=>2,150|160=>3,151|161=>4,113|123=>5,152|162=>6,153|163=>7,154|164=>8,_=>return 0,
                    };
                    1+slot*2+usize::from(v[7]>=14.99)
                }
                let mut buckets:[Vec<u32>;24]=std::array::from_fn(|_|Vec::new());
                for tri in indices[first..].chunks_exact(3) {
                    let bucket=monster_bucket(&vertices[tri[0] as usize]);
                    let keep=if tri.iter().all(|&i|monster_bucket(&vertices[i as usize])==bucket){bucket}else{0};
                    buckets[keep].extend_from_slice(tri);
                }
                indices.truncate(first);
                for (bucket,values) in buckets.into_iter().enumerate() {
                    if values.is_empty(){continue;}
                    indices.extend_from_slice(&values);
                    let mut section=Section::new(name,part,lo,hi,indices.len() as i32,variants);
                    if bucket>18 {section.monster_lod=Some((9+bucket-19,false));}
                    else if bucket>0 {section.monster_lod=Some(((bucket-1)/2,(bucket-1)%2==1));}
                    sections.push(section);
                }
            } else if !kitchen_runs.is_empty() {
                // Never change the shadow submission or introduce new bounds.
                // Very short ranges stay in the shared batch: avoiding a
                // split draw is more useful there than saving a few triangles.
                let mut start=first;
                for (end,fixed) in kitchen_runs {
                    let mut section=Section::new(name,part,lo,hi,end as i32,variants);
                    if fixed && (end-start)/3>=1536 {section.wing=LIVING;}
                    sections.push(section);
                    start=end;
                }
            } else if indices.len()>first {
                let mut section=Section::new(name,part,lo,hi,indices.len() as i32,variants);
                // Portal350 is certified for the exact pinned opaque wardrobe interval.
                // The 488 transparent triangles are not part of this interval.
                if depth268_geo {
                    section.portal350_wardrobe=name=="WardrobeShared" && part==0 && indices.len()-first==336_015*3;
                    section.portal350_wall=name=="HallShell" && part==0;
                    // Roof top plane is part72 and all 16,132 triangles belong to opaque plaster.
                    // Certify only the two audited concealed meshes and the occluding roof.
                    section.roof352_sofa=name=="Sofa" && part==75 && indices.len()-first==182_784*3;
                    section.roof352_roof=name=="Roof" && part==72 && indices.len()-first==16_132*3;
                    if plan362 && section.portal350_wardrobe && !wardrobe_bad362
                        && wardrobe_primitives362.len()==91 && wardrobe_primitives362.last().is_some_and(|x|x.0==section.end)
                        && wardrobe_primitives362.windows(2).all(|w|w[0].0<w[1].0)
                        && wardrobe_primitives362.first().is_some_and(|x|x.0>first as i32){
                        section.wardrobe_primitives362=wardrobe_primitives362;
                        eprintln!("WARDPRIM362 exact opaque primitives=91 indices=1008045");
                    }else if plan362{eprintln!("WARDPRIM362 geometry rejected; stock");}
                    if cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_ROOF352").is_some()
                        && (section.portal350_wardrobe || section.roof352_sofa || section.roof352_roof) {
                        eprintln!("ROOF352 exact mesh={name} opaque_triangles={}",(indices.len()-first)/3);
                    }
                    if section.portal350_wardrobe && cfg!(feature="room-dev") && std::env::var_os("OPENANI_QA_PORTAL350").is_some(){
                        eprintln!("PORTAL350 exact wardrobe opaque_triangles={}",(indices.len()-first)/3);
                    }
                }
                if sofa_depth277 && name=="Sofa"{
                    // All and only stock, opaque sofa geometry. Reject incomplete
                    // selections or loader changes instead of using a partial range.
                    let exact=[(first as i32,indices.len() as i32)];
                    if depth_ranges.as_slice()==exact.as_slice() && indices.len()-first==182_784*3 {
                        eprintln!("SOFA_DEPTH277 geometry exact sofa_triangles=182784");
                    }else{
                        depth_ranges.clear();
                    }
                }
                section.depth_ranges=depth_ranges;
                let proof285=bath_ranges285.iter().map(|(a,b)|(b-a)/3).sum::<i32>();
                if (name=="BathShell" && bath_ranges285.len()==3 && proof285==8950)
                    || (name=="BathFloor" && bath_ranges285.len()==1 && proof285==4053) {
                    section.bath_ranges285=bath_ranges285;
                    eprintln!("BATH_DEPTH285 geometry mesh={name} triangles={proof285}");
                }
                let proof=wall_ranges283.iter().map(|(a,b)|(b-a)/3).sum::<i32>();
                if (name=="Shell" && wall_ranges283.len()==4 && proof==13970)
                    || (name=="EntryShell" && wall_ranges283.len()==1 && proof==4750)
                {
                    section.entry_wall283=name=="EntryShell";
                    section.wall_ranges283=wall_ranges283;
                    eprintln!("WALL_DEPTH283 exact mesh={name} triangles={proof}");
                }
                if slice269 && matches!(name,"Kitchen"|"HallShell"|"HallFloor"){
                    section.main_slices269=static_slices269(name,&vertices,&indices[first..],first);
                    let mut safe=0;let mut from=first as i32;
                    for &(end,bb) in &section.main_slices269 {
                        if bb.is_some(){safe+=(end-from)/3;}
                        from=end;
                    }
                    eprintln!("SLICE269 mesh={name} slices={} eligible_triangles={safe}",section.main_slices269.len());
                }
                if kitchen_depth280 && name=="Kitchen"{
                    let count=section.depth_ranges.iter().map(|(a,b)|(b-a)/3).sum::<i32>();
                    if count==24_737 && section.depth_ranges.len()==6 {
                        section.kitchen_assembly281=true;
                        eprintln!("KITCHEN_DEPTH280 geometry exact kitchen_triangles={count}");
                    }else{
                        section.depth_ranges.clear();
                    }
                }
                if wardrobe273 && name=="WardrobeShared"{
                    let mut end=first;
                    for bucket in indices[first..].chunks(3*1536){
                        let (mut lo,mut hi)=(Vec3::splat(f32::INFINITY),Vec3::splat(f32::NEG_INFINITY));
                        for &i in bucket{
                            let p=vertices[i as usize];
                            let q=vec3(p[0],p[1],p[2]);lo=lo.min(q);hi=hi.max(q);
                        }
                        end+=bucket.len();
                        section.wardrobe_slices273.push((end as i32,lo-Vec3::splat(0.008),hi+Vec3::splat(0.008)));
                    }
                    eprintln!("WARDROBE273 exact opaque contiguous chunks={}",section.wardrobe_slices273.len());
                }
                if name=="Roof"{
                    // Stock bathroom slab's inward-facing underside. Find a single
                    // contiguous EBO run without touching live draw order.
                    let exact=|tri:&[u32]|tri.iter().all(|&idx|{
                        let v=vertices[idx as usize];
                        (3.999..=6.601).contains(&v[0]) && (2.998..=3.002).contains(&v[1])
                            && (4.599..=7.001).contains(&v[2]) && v[4]< -0.7
                    });
                    let range=&indices[first..];
                    if let Some(begin)=range.chunks_exact(3).position(exact){
                        let count=range[begin*3..].chunks_exact(3).take_while(|tri|exact(tri)).count();
                        if count==480 && !range[(begin+count)*3..].chunks_exact(3).any(exact){
                            section.bath_roof265=Some(((first+begin*3) as i32,(first+(begin+count)*3) as i32));
                        }
                    }
                }
                sections.push(section);
            }
            if transparent.len()>glass_start {
                let end=transparent.len() as i32;
                // The glass in a moving fridge door is not in FridgeContents.
                // This covers only fixed shelf/bin panes, and all carried or
                // put-down drinks continue to use the existing BEVERAGES gate.
                let wing=match name {
                    "KitchenSteam"=>KITCHEN_RIBBONS,
                    "ShowerSpray"=>BATH_SPRAY202,
                    "BathVanityStream"=>BATH_VANITY_GLASS202,
                    "BathScreenPane2"=>BATH_SCREEN2,
                    "FridgeContents" if !legacy_kitchen_visibility=>u16::from(FRIDGE_CONTENT),
                    "KitchenDrinks" if !legacy_kitchen_visibility=>u16::from(BEVERAGES),
                    _=>0,
                };
                // Preserve exact authored order, but partition moving bottle
                // panes by item. Visible adjacent ranges still coalesce.
                if part==103 && !legacy_monster_lod {
                    let glass_item=|idx:u32| -> Option<usize>{
                        match vertices[idx as usize][6] as i32 {
                            t @ 114..=118=>Some((t-110) as usize),
                            t @ 124..=128=>Some((t-120) as usize),
                            t @ 145..=149=>Some((t-141) as usize),
                            _=>None,
                        }
                    };
                    let mut group:Option<Option<usize>>=None;
                    for (j,tri) in transparent[glass_start..].chunks_exact(3).enumerate(){
                        let item=glass_item(tri[0]);
                        let item=if tri.iter().all(|&idx|glass_item(idx)==item){item}else{None};
                        if group!=Some(item){
                            if let Some(prev)=group {
                                glass_ranges.push(((glass_start+j*3) as i32,variants,wing,prev));
                            }
                            group=Some(item);
                        }
                    }
                    if let Some(item)=group {glass_ranges.push((end,variants,wing,item));}
                }else{
                    match glass_ranges.last_mut() {
                        Some((last,mask,w,item)) if *mask==variants && *w==wing && item.is_none()=>*last=end,
                        _=>glass_ranges.push((end,variants,wing,None)),
                    }
                }
            }
        }
        if indices.is_empty() { return Err("empty room".into()); }
        if known_wardrobe151 {


            bedroom152(&mut vertices,&mut indices);
            sections.push(Section::new("BedroomDetails",0,vec3(-2.90,0.36,-2.9),vec3(1.10,1.34,2.42),indices.len() as i32,u32::MAX));
        }
        super::phone::append(&mut vertices,&mut indices);
        sections.push(Section::new("Phone",94,Vec3::ZERO,Vec3::ZERO,indices.len() as i32,u32::MAX));
        for face in hammer::mesh() {
            let first=vertices.len() as u32;
            let [r,g,b]=face.color.map(|c| c as f32/255.);
            let [nx,ny,nz]=face.normal.to_array();
            for p in face.points {
                vertices.push([p.x,p.y,p.z,nx,ny,nz,if face.head {1.} else {0.},0.,
                               r,g,b,0.,83.,1.,1.]);
            }
            body.extend([0u32,1,2,0,2,3].map(|i|first+i));
        }
        let old_body=body.len(); if super::phone_hand150::enabled() && scene_hash145=="c2e869462298aa647d19a26091ca6fbdcaf768f89ba24decf8ad771a55e54204" {super::phone_hand150::append(&mut vertices,&mut body);}
        let phone_hand_indices150=(body.len()-old_body) as i32;
        let opaque = indices.len() as i32;
        for (slot,group) in assembly_groups.into_iter().enumerate().filter_map(|(slot,g)|g.map(|g|(slot,g))){
            let spans=&mut assembly_main_qa[slot];
            let raw=assembly_main_raw[slot];
            let valid=group.raw()==raw && group.spans()==spans.len()
                && spans.iter().map(|(a,b)|b-a).sum::<i32>()==group.triangles()*3
                && spans.iter().all(|&(a,b)|a>=0 && b>a && b<=opaque && a%3==0 && b%3==0)
                && spans.windows(2).all(|w|w[0].1<=w[1].0);
            if valid{
                eprintln!("ASSEMBLY_MAIN_QA proof part={} raw={} spans={} triangles={} kind={:?}",
                    group.assembly(),raw,spans.len(),group.triangles(),group.kind());
            }else{
                eprintln!("ASSEMBLY_MAIN_QA geometry proof failed part={}",group.assembly());
                spans.clear();
            }
        }
        indices.append(&mut transparent);
        let body_start = indices.len() as i32;
        indices.append(&mut body);
        let water_start = indices.len() as i32;
        indices.append(&mut water);
        let mist_start=indices.len() as i32;
        indices.append(&mut mist);
        // Cavity mesh bytes were measured on this exact scene only.

        let known_liquid_cavity127=known_wardrobe151 || matches!(scene_hash145.as_str(),"fb6356775db8abd14c78af0aa614bd05b6926672fae9049acada340f13eb1347" | "c2e869462298aa647d19a26091ca6fbdcaf768f89ba24decf8ad771a55e54204");
        let exact_static280=scene_hash145==super::render::static_diag280::SCENE &&
            furniture_hash357==super::render::static_diag280::FURN;
        // Normal FaceEmit permits only the successfully loaded exact benchmark
        // scene/furniture identities; uses pre-existing SHA256, no new scene I/O.
        #[cfg(all(not(test),feature="room-dev"))]
        super::super::rig::normal_face_scene386(exact_static280);
        Ok(Self { vertices, known_liquid_cavity127, exact_static280, assembly_main_qa, phone_hand_indices150, indices, sections, transparent:glass_ranges, opaque, body_start, water_start, mist_start })
    }
}

pub(super) fn fallback_avatar(m: &Model, transform: Mat4) -> Vec<Vertex> {
    let restored=m.fallback_faces510();
    let faces=restored.as_deref().unwrap_or(m.faces.as_slice());
    let mut out = Vec::with_capacity(faces.len()*3);
    for f in faces {
        let [r,g,b,a] = f.color.to_array();
        if a < 32 { continue; }
        let points = f.vertices.map(|v| transform.transform_point3(v));
        let n = (points[1]-points[0]).cross(points[2]-points[0]).normalize_or_zero();
        for p in points {
            out.push([p.x,p.y,p.z,n.x,n.y,n.z,0.,0.,r as f32/255.,g as f32/255.,b as f32/255.,0.,0.,1.,1.]);
        }
    }
    out
}

// The two faces and four edges use the room's existing dynamic triangle buffer.
pub(super) fn shutter(out:&mut Vec<Vertex>, frame:Mat4) {
    let mid=frame.transform_point3(Vec3::Y*0.5);
    let axes=[frame.x_axis.truncate(),frame.y_axis.truncate()*0.5,frame.z_axis.truncate()];
    for i in 0..3 {
        let u=axes[(i+1)%3];
        let v=axes[(i+2)%3];
        for side in [-1.,1.] {
            let centre=mid+axes[i]*side;
            let n=axes[i].normalize()*side;
            let shade=if i==2 {0.016} else {0.066};
            for (x,y) in [(-1.,-1.),(1.,-1.),(1.,1.),(-1.,-1.),(1.,1.),(-1.,1.)] {
                let p=centre+u*x+v*y;
                out.push([p.x,p.y,p.z,n.x,n.y,n.z,0.5+0.5*x,0.5+0.5*y,
                    shade,shade,shade,62.,0.,1.,1.]);
            }
        }
    }
}

impl Room {
    // Compare the reach from each shoulder in the torso frame. A reticle ray
    // always lies on the camera midline, even when looking sideways in a chair.
    pub(super) fn reach_offset(&self,point:Vec3,facing:Vec3)->f32 {
        let (origin,right)=if self.seat.is_some() {
            let body=self.body_pose();
            (body.w_axis.truncate(),body.x_axis.truncate())
        } else {
            let right=(facing-self.eye).cross(Vec3::Y).try_normalize()
                .unwrap_or(Quat::from_rotation_y(self.yaw)*Vec3::X);
            (self.eye,right)
        };
        (point-origin).dot(right)
    }

    pub(super) fn hand_near(&self,point:Vec3,facing:Vec3)->HandSide {
        if self.reach_offset(point,facing)< -0.012 { HandSide::Left } else { HandSide::Right }
    }

    pub(super) fn curtain_grip(&self,eye:Vec3)->Vec3 {
        // Leading hem in the same fitted hall coordinates as room.vert.
        let side=if eye.z < -1.6 { -1.0_f32 } else { 1.0_f32 };
        let c=self.curtain.clamp(0.,1.);
        let u=0.99_f32;let v=0.70_f32;
        let ss=|a:f32,b:f32,x:f32|super::smooth(((x-a)/(b-a)).clamp(0.,1.));
        let mix=|a:f32,b:f32,x:f32|a+(b-a)*x;
        let tau=std::f32::consts::TAU;
        let span=mix(0.422+0.213*v+0.064*(v*tau).sin(),2.508,c);
        let head=mix(0.422,2.508,c);
        let stack=1.-ss(0.035,0.34,c);
        let side_lag=0.004*v*v*(1.-ss(0.10,0.85,c))*(8.7*u+side*0.68).sin()*(std::f32::consts::PI*u).sin();
        let qx=1.23+side*(2.49-mix(u*span-side_lag,u*head,stack));
        let pair=tau*5.*u/0.985;
        let phase=2.*pair+0.18*pair.sin()+0.06*(2.*pair).sin();
        let amplitude=0.084*(0.93+0.052*pair.cos()+0.018*(pair+side*0.7).sin())*mix(0.82,1.,ss(0.,0.067,u))*mix(1.,0.75,ss(0.94,1.,u));
        let wave=phase.sin();
        let roll=9.548-amplitude*wave*(0.70+0.30*wave);
        let lap=ss(0.91,1.,c)*mix(ss(0.985,0.997,u),ss(0.933,0.957,u),ss(0.,0.14,v));
        let qz=mix(9.548-0.014*v.powf(1.15)+0.016*side*lap,roll,stack);
        let z=-1.6+(qx-1.23)*(1.15/2.49);
        let slack=ss(0.08,1.,v);
        let gust=ss(0.015,0.95,self.sash.abs())*slack*slack;
        let wave=(self.clock*2.08+z*4.9+slack*2.8).sin();
        let dx=gust*(0.084+0.044*wave+0.026*(self.clock*3.75-5.3*z).sin());
        vec3(-2.725+(9.548-qz)*0.80+dx,2.683+(mix(2.723,0.033,v)-2.78)*0.72+0.029*gust*(1.+wave),z)
    }

    pub(super) fn action_hand(&self,obj:Object,action:Action)->HandSide {
        use Action::*;
        if action==SetPhone {return self.phone.hand;}
        if self.drink.held {
            return if matches!(action,Drink|SetCup) {self.drink.hand} else {self.drink.hand.opposite()};
        }
        if self.kit.in_hand() {
            return if matches!(action,Inhale|Ignite|Snuff) {self.kit.hand} else {self.kit.hand.opposite()};
        }
        if self.remote.held {
            return if action==SetRemote {self.remote.hand} else {self.remote.hand.opposite()};
        }
        if self.phone.held {
            return self.phone.hand.opposite();
        }
        if self.water.held.is_some() {
            return if matches!(action,TossDuck(_)) {self.water.hand} else {self.water.hand.opposite()};
        }
        if matches!(obj,Object::StockFood(_)|Object::StockLanding){return HandSide::Left;}
        if (self.kitchen.stock.held.is_some() || matches!(obj,Object::FreezerTray(_)))
            && matches!(obj,Object::Fridge(_)|Object::Door(_)|Object::FreezerTray(_)){return HandSide::Right;}
        if obj==Object::FridgeFood || obj==Object::Stove && self.kitchen.carrying(){return HandSide::Left;}
        if self.meal_hands_busy() && matches!(obj,Object::Door(_)){return HandSide::Right;}
        if self.kitchen.carrying() && matches!(obj,Object::Fridge(_)|Object::Door(_)){return HandSide::Right;}
        if (self.kitchen.beverages.held.is_some() || self.kitchen.beverages.flavor_hand.is_some()) && matches!(obj,Object::Fridge(_)|Object::Door(_)|Object::FreezerTray(_)){return HandSide::Right;}
        let ahead=|direction:Vec3| self.eye+direction;
        // From the front the shoulders are parallel to the drawer faces.
        // Turning the view to the handle must not change which hand is nearer.
        let desk=if self.eye.z>=-2.02 { ahead(-Vec3::Z) } else { super::DESK };
        let (point,facing)=match obj {
            Object::Drawer(i)=>(self.drawer(i),desk),
            Object::Tower=>(super::POWER_BUTTON,desk),
            Object::Lamp=>(super::LAMP,desk),
            Object::Kit(i)=>(self.kit_at(i,self.kit.out[i]),desk),
            Object::Mug=>return self.mug_hand(action,desk),
            Object::Remote=>(self.remote.home(),self.remote.place.facing(self.eye,desk)),
            Object::Phone=>{
                let at=self.phone.hit_box().0;
                let facing=if at.z< -1.9 {desk} else if at.x>3. {ahead(Vec3::X)}
                    else if at.z>3. {super::furniture::DINING} else {super::TABLE};
                (at,facing)
            }
            Object::Game(i)=>(Self::game_at(i,self.game_box==Some(i)),ahead(Vec3::X)),
            Object::Book(i)=>(Self::book_at(i),ahead(-Vec3::X)),
            Object::Chair=>(self.chair_pos(),ahead(-Vec3::Z)),
            Object::DiningChair(i)=>{
                let offset=super::dining::side(i,self.standing.x)*super::dining::back(i).z;
                return if offset>0. {HandSide::Left} else {HandSide::Right};
            }
            Object::Closet|Object::ClosetRight|Object::WardrobeShoe|Object::WardrobeValet=>(self.wardrobe_grip(obj),ahead(Vec3::X)),
            Object::Curtain=>(self.curtain_grip(self.eye),ahead(-Vec3::X)),
            Object::HallCurtain=>(self.home.curtain_grip(self.eye.x),ahead(Vec3::Z)),
            Object::Window(i)=>(self.window_grip(i),ahead(-Vec3::X)),
            Object::Door(i)=>{
                let at=self.home.handle(i,self.eye);
                let normal=if i==0 {Vec3::Z} else {Vec3::X};
                (at,ahead(normal*(at-self.eye).dot(normal).signum()))
            }
            Object::Shower=>(self.shower_grip202(),ahead(Vec3::X)),
            Object::Fridge(i)=>(self.kitchen.grip(i),ahead(-Vec3::X)),
            Object::Microwave(i)=>(self.kitchen.microwave.grip(i),ahead(-self.kitchen.microwave.normal(i))),
            Object::KitchenCabinet(i)=>(self.kitchen.cabinets.grip(i),ahead(-self.kitchen.cabinets.normal(i))),
            Object::FridgeFood=>(super::kitchen::PRODUCE,ahead(-Vec3::X)),
            Object::Tea(i)=>(super::kitchen::tea_point(i),ahead(-Vec3::X)),
            Object::Station(i)=>(self.kitchen.galley.point(i),ahead(-Vec3::X)),Object::Pan=>(super::kitchen::PAN,ahead(-Vec3::X)),Object::Plate=>(super::kitchen::PLATE,ahead(-Vec3::X)),Object::Prep=>(super::kitchen::BOARD,ahead(-Vec3::X)),
            Object::Soup=>(super::kitchen::BOWL,ahead(-Vec3::X)),
            Object::Stove=>(super::kitchen::CONTROL,ahead(-Vec3::X)),
            Object::BedsideLamp=>(Self::BEDSIDE_SWITCH115,ahead(Vec3::Y)),
            Object::CeilingSwitch=>(super::WALL_SWITCH,ahead(Vec3::Z)),
            Object::Light(i)=>{
                let (p,n)=super::home::SWITCHES[i];
                (p,ahead(-n))
            }
            _=>return HandSide::Right,
        };
        self.hand_near(point,facing)
    }
}

pub(super) struct Pose {
    pub chess: super::chess::Layout,
    pub service: (Mat4,[f32;4]),
    pub cup: Mat4,
    pub hand: Mat4,
    pub support: Mat4,
    pub body: Mat4,
    pub drawers: [f32;4],
    pub seated: [f32;4],
    pub bed_motion:[f32;4],
    pub rumpled152:f32,
    pub joints: [f32;4],
    pub wardrobe_motion: [f32;4],
    pub contact: [f32;4],
    pub free_contact: [f32;4],
    pub rocker: f32,
    pub lounge: [f32;4],
    pub opponent: [f32;4],
    pub home: [f32;4],
    pub throw_motion: [f32;4],
    pub guest_drape: [[f32;4];21],
    pub dining: [f32;4],
    pub water: [f32;4],
    pub fridge_doors:[f32;2],
    pub food_state:[f32;4],pub food_drawers:[f32;4],pub food_transform:Mat4,
    pub food_unpack:[f32;4],pub food_lid_pivot:Vec3,
    pub fridge_note:u8,
    pub cabinet_doors:[f32;5],
    pub bath_access192:[f32;4],
    pub basin_tail49:f32,
    pub bath_screen2:[f32;2],
    pub bath_bridge203:f32,
    pub bath_daily203:[f32;4],
    pub bath_hands258:[f32;4],
    pub bath_soap241:[f32;4],
    pub bath_makeup205:f32,
    pub bath_kit204:[Mat4;7],
    pub bath_kit_state204:[f32;4],
    pub bath_service229:f32,
    pub bath_liner204:[f32;4],
    pub toilet202:[f32;4],
    pub toilet_flow258:[f32;3],
    pub bath_towel204:Mat4,
    pub toilet_press202:[f32;2],
    pub kitchen_cook:[f32;4],
    pub hood_lamp:f32,
    pub cook_flow:[f32;4],
    pub kitchen_vapour:[[f32;4];3],
    pub tea_prep108:[f32;4],pub tea_cargo108:[f32;4],pub tea_packet108:[f32;4],pub galley:[[f32;4];6],pub fry:[f32;4],pub prep:[f32;4],pub tea:[f32;4],pub prep101:[f32;2],pub sip:[f32;4],
    pub kitchen_tray:Mat4,
    pub loose_meals:[[f32;4];16],
    pub appliance:[[f32;4];3],pub appliance_transfer:Mat4,
    pub held_pour120:[f32;4],pub held_source120:Mat4,
    pub microwave:[f32;4],pub microwave_food:f32,
    pub beverage:Mat4,pub beverage_state:[f32;4],
    pub beverage_sites:[[f32;4];super::beverages::TOTAL],
    pub bar_mix:[f32;4],pub bar_ink:[f32;4],pub bar_stream_ink:Option<[f32;3]>,
    pub bar_flavor:[f32;4],pub bar_move:[f32;4],pub source_fill:[[f32;4];3],
    pub chill:[[f32;4];4],pub cold_fog:[f32;2],
    pub shower_flow:f32,
    pub handset_205:Mat4,
    pub bath_tube205:[f32;4],
    pub bath_wet204:[f32;3],
    pub bath_mixer203:[f32;4],
    pub bath_water49:[f32;4],
    pub bath_hit258:[f32;4],
    pub bath_glass258:[f32;4],
    pub bath_plug258:f32,
    pub bath_dose258:[Mat4;2],
    pub bath_additive258:[f32;4],
    pub bath_foam_hand258:[f32;4],
    pub filling: bool,
    pub ducks: [Mat4;2],
    pub ripples: [[f32;4];2],
    pub accents:[[f32;4];64],
    pub papers: [[f32;4];4],
    pub floors: [[f32;4];4],
    pub variants: u32,
    pub bed_style: u8,
    pub desk_style: u8,
    pub edit_bounds: [f32;4],
    pub liquid: [f32;4],
    pub games: [Mat4;3],
    pub books: [Mat4;2],
    pub accessories: [Mat4;3],
    pub cigarette: Mat4,
    pub smoking: [f32;4],
    pub mist: [[f32;4];13],
    pub pack_fold: f32,
    pub props: [f32;4],
    pub computer: [f32;4],
    pub remote: Mat4,
    pub phone: Mat4, pub phone_lift154:f32,
    pub buttons: [f32;4],
    pub landing: [[f32;4];super::placement::LANDINGS],
    pub footprints124:super::placement::Footprints124,
    pub clock: f32,
    pub brew_hands109:bool,
    pub utensil115:Mat4,
}

impl Pose {
    // Keep the item and its fingers attached while the other wrist reaches.
    pub(super) fn reach(&mut self, wrist:Mat4, mut contact:[f32;4]) {
        if self.contact[0]!=0. && self.contact[3]!=contact[3] {
            if self.beverage_state[0]>0. && self.contact[0]==21. && contact[0]==21. {contact[0]=23.;}
            self.support=wrist;
            self.free_contact=contact;
        } else {
            self.hand=wrist;
            self.contact=contact;
        }
    }

    pub fn new(room: &Room,model:&Model,transform:Mat4) -> Self {
        use Action::*;
        const TILT: f32 = 0.115;
        let stock=room.stock_draw();
        let cup=room.cup_pose();
        let (phone,phone_grip,phone_lift)=room.phone_pose();
        let (accessories,cigarette,smoking,draw)=room.smoking_pose();
        let bag=room.bag();
        let pressure=|i| if bag==Some(i) { room.sitting } else { 0. };
        let chair=room.dining_seat();
        let load=|i| if chair==Some(i){room.sitting}else{room.resident.guest.filter(|g|g.chair==i).map_or(0.,|g|g.weight())};
        let opponent=room.resident.bag.map_or([0.;4],|i| {
            let at=super::walk::Resident::bag_anchor(i);
            [at.x,at.z,i as f32,super::smooth(((room.resident.sit-0.45)/0.42).clamp(0.,1.))]
        });
        let games=[0,1,2].map(|i| room.game_pose(i));
        let (beverage_state,beverage_sites)=room.beverage_stock_pose();
        let (bar_mix,bar_ink,bar_stream_ink)=room.bar_fill_pose();
        let (bar_flavor,bar_move,_)=room.flavor_pose();
        let (appliance,appliance_transfer)=room.appliance_pose();
        let (held_pour120,held_source120)=room.mug_transfer_pose120();
        let mut pose = Self {
            chess:room.chess.layout(games[2]),
            service:room.pot_pose(model,transform),
            cup, hand:Mat4::IDENTITY, support:Mat4::IDENTITY,
            lounge:[pressure(0),pressure(1),room.sash,room.latch],opponent,
            home:room.home.pose(),
            throw_motion:room.home.throw_motion(room.resident.rest.map_or(0.,super::rest::Rest::blanket_pressure)),
            guest_drape:room.guest_drape(model,transform),
            dining:[-super::dining::TRAVEL*room.dining[0],super::dining::TRAVEL*room.dining[1],load(0),load(1)],
            water:room.water_pose(),
            hood_lamp:room.kitchen.galley.hood_light,
            fridge_doors:room.kitchen.doors,kitchen_cook:room.kitchen.pose(),cook_flow:room.kitchen.cook_flow(),kitchen_vapour:[[0.;4];3],
            food_state:stock.state,food_drawers:stock.drawers,food_transform:stock.transform,
            food_unpack:stock.unpack,food_lid_pivot:stock.lid_pivot,
            fridge_note:room.kitchen.shopping_note,
            cabinet_doors:room.kitchen.cabinets.pose(),
            bath_access192:room.bath_access192.pose(),
            basin_tail49:room.bath_access192.basin_tail49(),
            bath_screen2:room.bath_screen_pose2(),
            bath_bridge203:if room.bath_bridge203{1.}else{0.},
            bath_daily203:[0.;4],bath_soap241:[0.;4],bath_hands258:[0.;4],
            bath_makeup205:room.bath_makeup205.angle(),
            bath_kit204:[Mat4::IDENTITY;7],
            bath_kit_state204:[0.;4],
            bath_service229:room.bath_service229.value(),
            bath_liner204:room.bath_liner204.pose(),
        toilet202:room.toilet202.pose(),toilet_flow258:room.toilet202.flow258(),toilet_press202:[0.;2],bath_towel204:room.towel_model204(),
            tea_prep108:room.prep_drink_pose(),tea_cargo108:room.prep_drink_cargo108(),tea_packet108:room.prep_tea_packet108(),galley:room.cooking108_galley_pose(),fry:room.kitchen.fry_pose115(),prep:room.kitchen.prep_pose115(),sip:[0.;4],
            prep101:[room.kitchen.served_strength,room.kitchen.toast_level as f32],tea:[room.kitchen.blend as f32,room.kitchen.brew,room.kitchen.cups[0] as u8 as f32,room.kitchen.cups[1] as u8 as f32],kitchen_tray:Mat4::IDENTITY,
            loose_meals:room.kitchen.galley.loose_pose(),
            beverage:Mat4::IDENTITY,beverage_state,beverage_sites,bar_mix,bar_ink,bar_stream_ink,
            bar_flavor,bar_move,source_fill:room.source_fill_pose(),
            chill:room.kitchen.beverages.chill_pose(),cold_fog:room.kitchen.cold_fog.pose(),
            appliance,appliance_transfer,held_pour120,held_source120,
            microwave:room.kitchen.microwave.pose(),
            microwave_food:if room.kitchen.microwave.loaded() && !room.motion.as_ref().is_some_and(|m|
                m.object==Object::Microwave(0) && m.action==Action::TakeMeal){1.}else{0.},
            shower_flow:room.water.shower_flow,
            handset_205:room.water.handset205.rig,
            bath_tube205:room.water.handset205.tube,
            bath_wet204:room.water.wet_marks204,
            bath_mixer203:room.water.mix_pose203(),
            bath_water49:room.water.visual_outlet49(),
            bath_hit258:room.water.contact258,bath_glass258:room.water.glass_run258,
            bath_plug258:room.water.plug258(),
            bath_dose258:room.tub_dose_mesh258(),
            bath_additive258:room.water.additive258(),
            bath_foam_hand258:room.water.foam_trace258(),
            filling:room.water.filling,
            ducks:[Mat4::IDENTITY;2],ripples:room.water.ripples,
            accents:room.decor.accents(),papers:room.decor.papers(),edit_bounds:room.decor.bounds(),
            floors:room.decor.floors(),variants:super::furniture::choices(room.decor.current()),
            bed_style:room.decor.current().bedroom_furniture[0],
            desk_style:room.decor.current().bedroom_furniture[1],
            liquid:room.liquid(cup),
            games,
            books:[0,1].map(|i| room.book_pose(i)),
            accessories, cigarette, smoking, pack_fold:room.pack_fold(),
            mist:room.kit.mist.map(|v|v.to_array()),
            props:[draw,room.kit.stubs as f32,room.speaker.level(),0.],
            computer:room.displays.case_pose(),
            remote:room.remote_pose(),phone,phone_lift154:phone_lift,buttons:room.remote.buttons(),landing:room.landings(),
            footprints124:room.footprints124(),
            clock:room.clock,
            body: room.body_pose(),
            drawers: [room.drawers[0],room.drawers[1],room.drawers[2],0.],
            rumpled152:room.rumpled152,
            bed_motion:[room.bed_turn*std::f32::consts::FRAC_PI_2,room.duvet,room.clock.sin(),if room.phone.held {room.phone.hand.sign()} else {0.}],
            seated: [room.sitting,if bag.is_some() { -0.332 } else if room.on_bed { 0. }
                else if chair.is_some() {
                    let hips=super::dining::HIP_HEIGHT;
                    hips-0.72+(room.eye.y-hips-0.622).clamp(0.,0.142)
                }
                else if room.at_fixture(Object::Toilet) { -0.154 }
                else if room.at_fixture(Object::Bath) { -0.008 }
                else if room.on_sofa() { -0.137 } else { -0.112 },
                if room.water.soak>0. {room.tub_tilt()} else {room.recline},0.],
            joints: [room.chair*0.5,room.curtain,room.slide,if room.seat==Some(Object::Chair) { 0.024 } else { 0. }],
            wardrobe_motion: [room.closet_right_slide,room.wardrobe_shoe_slide,room.wardrobe_valet_slide,room.browse_amount],
            contact: [0.,0.,0.,1.],
            free_contact: [0.;4],
            brew_hands109:false,
            utensil115:Mat4::ZERO,
            rocker: if room.ceiling { TILT } else { -TILT },
        };
        room.duck_pose(&mut pose);
        if let Some(tip)=room.bath_air203.finger_contact258(){
            let hand=HandSide::Right;
            let rot=wrist_frame(Vec3::NEG_Z,room.rotation()*Vec3::Y);
            // Same native pointing contact as the electrical switches.
            let p=tip-Vec3::Z*0.003;
            pose.reach(Mat4::from_rotation_translation(rot,p)*hand.mirror(),[9.,1.,0.,hand.sign()]);
            return pose;
        }
        if room.handset_hand205(&mut pose){return pose;}
        #[cfg(target_os="windows")]
        if room.desk_pose(&mut pose){return pose;}
        if let Some(([right,left],[r,l]))=room.scene_hands(model,transform) {
            pose.hand=right;
            pose.support=left;
            pose.contact=[23.,r,l,0.];
            return pose;
        }
        if let Some(([right,left],amount))=room.support_hands(model,transform) {
            pose.hand=right;
            pose.support=left;
            pose.contact=[23.,amount,0.,1.];
            return pose;
        }
        if let Some((hit,reach,squash))=room.hammer.filter(|_|room.motion.is_none() && !room.busy_hand()) {
            let camera=room.rotation();
            let rest=room.eye+camera*vec3(0.194,-0.196,-0.405);
            let rot=camera*Quat::from_rotation_y(-0.74-0.52*reach)
                *Quat::from_rotation_z(-0.24+0.76*reach);
            let tip=hammer::CAP*vec3(1.-squash,1.,1.);
            let grip=rest.lerp(hit-rot*tip,reach);
            pose.support=Mat4::from_rotation_translation(rot,grip);
            let wrist=palm_frame(rot*Vec3::Y,camera*Vec3::Z);
            pose.hand=Mat4::from_rotation_translation(wrist,grip-wrist*vec3(0.092,0.,0.));
            pose.contact=[83.,1.,squash,1.];
            return pose;
        }
        if let Some(hand) = room.hand.as_ref().filter(|_| room.motion.is_none()) {
            (pose.hand,pose.contact)=hand.pose(room);
        }
        if let Some(slot)=room.resident.rest.filter(|s|pose.guest_drape[0][3]>0. && s.blanket<1. && !s.leaving
            && room.motion.is_none() && room.hand.is_none() && !room.busy_hand()) {
            // Catch the turned-back edge only once it comes within reach.
            let rows=&pose.guest_drape;
            let pull=rows[0][3];
            let lift=(std::f32::consts::PI*pull).sin();
            let armrest=vec3(1.076,0.77,super::furniture::SOFA.z+1.423*(1.-2.*pose.home[3]));
            let row=|i:usize|Vec3::from_array([rows[i][0],rows[i][1],rows[i][2]]);
            let out=row(20).try_normalize().unwrap_or(Vec3::Y);
            let hem=armrest.lerp(row(18)+out*0.154,pull)+vec3(0.39,0.411,0.)*lift;
            let hand=if pose.body.inverse().transform_point3(row(18)).x<0. {HandSide::Left} else {HandSide::Right};
            let shoulder=pose.body.transform_point3(Vec3::Y*0.583+
                Quat::from_rotation_x(1.48*room.recline)*vec3(0.191*hand.sign(),0.495,0.));
            let reach=super::smooth(((0.76-shoulder.distance(hem))/0.17).clamp(0.,1.));
            let grip=reach*super::smooth(((1.-slot.blanket)/0.19).min(1.));
            let wrist=palm_frame(out,shoulder-hem);
            let centre=hem+out*(0.092*(1.-grip))-wrist*vec3(0.023*hand.sign(),-0.027,0.049);
            pose.hand=Mat4::from_rotation_translation(wrist,centre)*hand.mirror();
            pose.contact=[21.,grip,2.,hand.sign()];
        }
        // Grip is authored on +X at the handle. CupGrip hugs the wall opposite
        // the handle. Keep the wrist facing the player on either side of the table.
        let handle=room.drink.handle_side;
        let on_handle=room.drink.hand==handle;
        let mug_part=if on_handle { 8. } else { 60. };
        let mug_hand=|amount:f32| {
            cup*Mat4::from_scale(vec3(if on_handle { 1. } else { -1. },1.,handle.sign()))
                *Mat4::from_translation(vec3(0.072,-0.035,0.094)*(1.-amount))
        };
        if room.kit.in_hand() {
            pose.hand=cigarette*room.kit.hand.mirror()*Mat4::from_translation(vec3(0.,0.,-0.014));
            pose.contact=[58.,1.,0.,room.kit.hand.sign()];
        }
        if room.remote.held {
            pose.hand=pose.remote*room.remote.hand.mirror();
            pose.contact=[53.,1.,room.remote.focus,room.remote.hand.sign()];
        }
        if phone_grip>0. {
            let hand=room.phone.hand;
            // Come over the edge first. Tuck the fingers underneath after liftoff.
            let edge=1.-super::smooth((phone_lift/0.23).min(1.));
            let offset=vec3(0.038,0.047,0.003)*edge+vec3(0.082,0.078,0.024)*(1.-phone_grip);
            pose.hand=phone*hand.mirror()*Mat4::from_translation(offset);
            pose.contact=[53.,phone_grip,-1.-super::smooth(room.phone.focus),hand.sign()];
        }
        // The phone's separate thumb follows the main grip. The opposite wrist
        // can hold or animate the cup independently through the support channel.
        if room.drink.held {
            pose.reach(mug_hand(1.),[mug_part,1.,0.,room.drink.hand.sign()]);
        }
        if room.task_lamp.reach>0. && room.motion.is_none() && room.hand.is_none() && !room.hands_full() {
            let amount=super::smooth(room.task_lamp.reach);
            let knob=room.task_lamp.arm().transform_point3(super::lighting::NECK);
            let toward=(room.eye-knob).normalize_or_zero();
            let wrist=wrist_frame(toward,room.rotation()*Vec3::Y);
            let palm=Mat4::from_rotation_translation(wrist,knob+toward*(0.024+0.146*(1.-amount)))
                *room.task_lamp.hand.mirror();
            pose.reach(palm,[22.,amount,0.,room.task_lamp.hand.sign()]);
        }
        if let Some((obj,at,hand,weight))=room.drag109_hand() {
            let n=match obj {
                Object::Door(0)=>Vec3::Z*(room.eye.z-at.z).signum(),
                Object::Door(_)=>Vec3::X*(room.eye.x-at.x).signum(),
                Object::Window(_)|Object::Curtain=>Vec3::X,
                Object::Drawer(_)=>Vec3::Z,
                Object::Station(0..=3)=>Vec3::X,
                Object::HallCurtain=>-Vec3::Z,
                Object::BathCurtain192=>Vec3::X*(room.eye.x-at.x).signum(),
                Object::VanityDrawer192(0..=1)=>Vec3::NEG_Z,
                _=>(room.eye-at).normalize_or_zero(),
            };
            let curtain=matches!(obj,Object::Curtain|Object::HallCurtain|Object::BathCurtain192);
            let drawer=matches!(obj,Object::Drawer(_)|Object::Station(0..=3)|Object::VanityDrawer192(0..=1));
            let axis=if drawer||curtain {Vec3::Y} else {Vec3::Y.cross(n)*hand.sign()-Vec3::Y*0.32};
            let orientation=room.rotation().slerp(palm_frame(n,axis),weight);
            let pad=vec3(0.023*hand.sign(),-0.025,0.049);
            let retracted=at-orientation*pad+n*0.12*(1.-weight);
            pose.reach(Mat4::from_rotation_translation(orientation,retracted)*hand.mirror(),
                       [21.,weight,if drawer {7.}else if curtain {5.}else{6.},hand.sign()]);
            pose.brew_hands109=weight>0.015;
        }
        let prep=room.motion.as_ref().filter(|m|m.object==Object::Stove && m.action==Inspect);
        if let Some(m)=prep.filter(|_|matches!(room.kitchen.phase,super::kitchen::Phase::Carried|super::kitchen::Phase::Loaded)){
            let a=super::smooth((m.time/0.34).clamp(0.,1.))*(1.-super::smooth(((m.time-0.62)/0.35).clamp(0.,1.)));
            pose.kitchen_cook[2]=pose.kitchen_cook[2].max(a);
        }
        if room.kitchen.stroke>0. && room.motion.is_none() && room.kitchen_hands_ready(){
            let hand=HandSide::Right;
            let stroke=room.kitchen.stroke;
            let grip=super::kitchen::BOARD+vec3(0.166,0.017,0.023);
            let pivot=vec3(-3.550,0.955,6.58);
            let rock=0.18*pose.prep[2]/0.072;
            let at=pivot+Quat::from_rotation_z(rock)*(grip-pivot)+vec3(0.,pose.prep[2],pose.prep[1]);
            let close=super::smooth((stroke.min(1.-stroke)/0.12).clamp(0.,1.));
            let reach=1.-super::smooth(((room.eye.distance(at)-0.95)/0.22).clamp(0.,1.));
            let palm=at+vec3(0.034,0.024,0.)*(1.-close*reach);
            let rot=palm_frame(-Vec3::Y,-Vec3::X);
            pose.reach(Mat4::from_rotation_translation(rot,palm)*hand.mirror(),[21.,close*reach,5.,hand.sign()]);
            // Same translucent hand mesh, resting on the safe side of the
            // food. Keep touch behind the cutting line at every blade height.
            let assist=HandSide::Left;
            let support_contact=super::kitchen::BOARD+vec3(-0.019,0.045,pose.prep[1]+0.092);
            let rest=room.eye+room.rotation()*vec3(-0.19,-0.34,-0.31);
            let confidence=close*reach*(1.-super::smooth(((room.eye.distance(support_contact)-0.97)/0.29).clamp(0.,1.)));
            if confidence>0.002{
                let at=rest.lerp(support_contact,super::smooth(confidence));
                let rot=palm_frame(-Vec3::Y,-Vec3::Z);
                pose.brew_hands109=true;
                pose.reach(Mat4::from_rotation_translation(rot,at)*assist.mirror(),[23.,confidence,5.,assist.sign()]);
            }
        }
        if let Some(meal)=room.dinner_pose() {
            pose.kitchen_tray=meal.matrix;
            let tilt=meal.rotation.inverse()*room.kitchen.galley.tilt;
            // Keep a visible margin at the rim even during an abrupt step.
            pose.galley[5]=[0.47*tilt.x,0.47*tilt.z,meal.kind.code() as f32,0.];
            let hand=HandSide::Left;
            let wrist=meal.at+meal.rotation*vec3(-0.061,-0.047,-0.018);
            let palm=meal.rotation*Vec3::Y;
            let forward=Quat::from_rotation_y(room.yaw)*Vec3::Z;
            let relaxed=room.eye+Quat::from_rotation_y(room.yaw)*vec3(-0.26,-0.43,-0.16);
            pose.reach(Mat4::from_rotation_translation(palm_frame(palm,forward),relaxed.lerp(wrist,meal.grip))*hand.mirror(),
                [21.,meal.grip,5.,hand.sign()]);
        }
        if room.kitchen.carrying() {
            let origin=super::kitchen::PRODUCE;
            let carry_rot=Quat::from_rotation_y(room.yaw);
            let carry=room.eye+carry_rot*vec3(-0.22,-0.34,-0.39);
            let mut at=carry;let mut turn=carry_rot;let mut tilt=0.;
            if let Some(m)=room.motion.as_ref().filter(|m|m.action==Inspect) {
                if m.object==Object::Station(5){
                    let f=super::smooth((m.time.min(m.duration-m.time)/0.36).clamp(0.,1.));
                    at=carry.lerp(vec3(-3.595,1.001,5.61),f);
                    turn=carry_rot.slerp(Quat::IDENTITY,f);
                }else if m.object==Object::Prep {
                    let f=super::smooth((if m.time<0.48{m.time/0.48}else{(1.02-m.time)/0.54}).clamp(0.,1.));
                    at=carry.lerp(super::kitchen::BOARD+Vec3::Y*0.10,f);
                    turn=carry_rot.slerp(Quat::IDENTITY,f);
                } else if m.object==Object::FridgeFood && m.time>=0.48{
                    let f=super::smooth(((m.time-0.48)/0.50).clamp(0.,1.));
                    at=origin.lerp(carry,f);turn=Quat::IDENTITY.slerp(carry_rot,f);
                } else if m.object==Object::Stove {
                    let f=super::smooth((m.time/0.48).clamp(0.,1.));
                    at=carry.lerp(super::kitchen::POT+vec3(0.14,0.11,0.),f);
                    turn=carry_rot.slerp(Quat::IDENTITY,f);tilt=0.84*f;
                }
            }else if let Some((u,scrub))=room.rinse_produce_pose109(){
                at=carry.lerp(vec3(-3.595,1.001,5.614+0.035*scrub),u);
                turn=carry_rot.slerp(Quat::IDENTITY,u);
            }
            turn=turn*Quat::from_rotation_z(tilt);
            pose.kitchen_tray=Mat4::from_rotation_translation(turn,at)*Mat4::from_translation(-origin);
            let hand=HandSide::Left;
            let wrist=turn*vec3(-0.086,-0.031,-0.026)+at;
            let rot=palm_frame(turn*Vec3::Y,carry_rot*Vec3::Z);
            pose.reach(Mat4::from_rotation_translation(rot,wrist)*hand.mirror(),[21.,1.,5.,hand.sign()]);
        }
        if room.kitchen.brew>0. && room.kitchen.brew<1.95
            && room.motion.as_ref().is_none_or(|m|m.object==Object::Tea(3))
            && room.kitchen_hands_ready() && !room.kitchen.carrying(){
            let t=room.kitchen.brew;
            let f=super::smooth(((1.95-t)/0.39).clamp(0.,1.))*super::smooth((t/0.35).clamp(0.,1.));
            let z=7.04-0.113*super::smooth(((1.1-t)/0.24).clamp(0.,1.));
            // Same world pivot, easing and rotation as the tag-84 mesh. Keep
            // the pad on the outer rail of its handle, not on a parallel path.
            let pivot=vec3(-3.531,1.004,6.983);
            let tilt=Quat::from_rotation_x(0.92*f);
            let basis=pivot.lerp(vec3(-3.394,1.165,z-0.108),f);
            let anchor=basis+tilt*(vec3(-3.523,1.009,6.868)-pivot);
            let hand=HandSide::Right;
            let rot=tilt*palm_frame(Vec3::Y,Vec3::X);
            let reach=1.-super::smooth(((room.eye.distance(anchor)-0.94)/0.24).clamp(0.,1.));
            let grip=reach*super::smooth(((1.95-t)/0.12).clamp(0.,1.))*super::smooth((t/0.17).clamp(0.,1.));
            let palm=anchor-rot*vec3(0.023,-0.025,0.049)+Vec3::X*(0.064*(1.-grip));
            pose.reach(Mat4::from_rotation_translation(rot,palm)*hand.mirror(),[21.,grip,5.,hand.sign()]);
            let cup=vec3(-3.357,0.972,z+0.016);
            let left=HandSide::Left;
            let cup_reach=1.-super::smooth(((room.eye.distance(cup)-0.98)/0.24).clamp(0.,1.));
            let steady=grip*cup_reach*super::smooth(((f-0.45)/0.36).clamp(0.,1.));
            if steady>0.02 {
                let n=vec3(0.86,0.,0.44);
                let cup_rot=palm_frame(n,Vec3::Y);
                let at=cup-cup_rot*vec3(-0.023,-0.025,0.049)+n*(0.052*(1.-steady));
                pose.reach(Mat4::from_rotation_translation(cup_rot,at)*left.mirror(),[23.,steady,4.,left.sign()]);
            }
            pose.brew_hands109=grip>0.02;
            if room.motion.is_some(){return pose;}
        }
        // Keep supporting and working palms independent. Part 21 routes
        // through hand, the authored mirrored part 23 through support.
        for (at,hand,gain,curl) in room.prep_brew_hands109().into_iter().flatten(){
            let out=(room.eye-at).try_normalize().unwrap_or(Vec3::X);
            let rot=palm_frame(out,Vec3::Y);
            let wrist=at-rot*vec3(0.023*hand.sign(),-0.025,0.049)+out*(0.045*(1.-gain));
            let part=if pose.brew_hands109{23.}else{21.};
            pose.reach(Mat4::from_rotation_translation(rot,wrist)*hand.mirror(),[part,gain,curl,hand.sign()]);
            pose.brew_hands109=true;
        }
        if let Some((at,yaw,grip,hand))=stock.wrist{
            let rot=palm_frame(Vec3::Y,yaw*Vec3::Z);
            pose.reach(Mat4::from_rotation_translation(rot,at)*hand.mirror(),[21.,grip,5.,hand.sign()]);
        }
        if room.motion.as_ref().is_some_and(|m|matches!(m.object,Object::StockFood(_)|Object::StockLanding)){return pose;}
        room.cooking108_hand(&mut pose);
        if let Some((id,mut matrix,grip,rotation,travel))=room.kitchen.utensil_motion115(){
            matrix.w_axis.w=id as f32; // render mode; xyz remains the rigid transform
            pose.utensil115=matrix;
            let distance=room.eye.distance(grip);
            if room.seat.is_none() && room.flight.is_none() && distance<1.48 && pose.contact[0]==0. {
                let normal=rotation*Vec3::X;
                let wrist=rotation*Vec3::Y;
                let right=super::HandSide::Right;
                let hand=Mat4::from_rotation_translation(palm_frame(normal,wrist),grip+normal*0.016);
                let show=super::smooth((travel/0.13).clamp(0.,1.))*(1.-super::smooth(((distance-1.15)/0.33).clamp(0.,1.)));
                pose.brew_hands109=show>0.02;
                pose.reach(hand*right.mirror(),[21.,show,5.,right.sign()]);
            }
        }
        if room.bath_liner204_hands(&mut pose){return pose;}
        let kit=room.bath_kit204_pose(&mut pose);
        if room.bath_daily203_pose(&mut pose)||kit{return pose;}
        room.towel_player_pose204(&mut pose);
    room.hand_water_pose208(&mut pose);
        room.flavor_hand_pose(&mut pose);
        room.beverage_pose(&mut pose);
        if room.motion.as_ref().is_some_and(|m|matches!(m.object,Object::Beverage(_))){return pose;}
        if room.book_held204() && room.motion.is_none() {
            let item=pose.books[0];
            let at=item.transform_point3(vec3(0.071,-0.049,0.));
            let rot=palm_frame(item.x_axis.truncate(),-item.z_axis.truncate());
            let hand=super::HandSide::Right;
            pose.reach(Mat4::from_rotation_translation(rot,at)*hand.mirror(),[22.,1.,-0.062,hand.sign()]);
        }
        let Some(m) = &room.motion else { return pose };
        if matches!(m.action,Soak|SitRim) && room.water.soak>0. {
            // Express the fixed rim in the moving lap's frame for both palms.
            let rim=super::rest::RIM+Vec3::Y*(2.*super::furniture::BATH.y+0.035);
            pose.support=pose.body.inverse()*Mat4::from_rotation_translation(
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),rim);
            return pose;
        }
        let t = m.time;
        let grip=if matches!(m.object,Object::DiningChair(_)) && matches!(m.action,Sit|Stand) {
            super::dining::grip(m)
        } else {super::smooth((t.min(m.duration-t)/0.25).clamp(0.,1.))};
        let side=m.hand.sign();
        let wrist=room.eye+room.rotation()*vec3(0.19*side,-0.24,-0.18);
        let approach=|at:Vec3,dir:Vec3,up:Vec3,amount:f32| {
            let frame=room.rotation();
            let axis=dir.try_normalize().unwrap_or(frame*Vec3::Z);
            let rot=frame.slerp(wrist_frame(axis,up),amount);
            let p=at+((wrist-at).clamp_length_max(0.15)+axis*0.058)*(1.-amount);
            Mat4::from_rotation_translation(rot,p)*m.hand.mirror()
        };
        let point = |pose:&mut Self,p:Vec3,direction:Vec3,press:f32| {
            pose.reach(approach(p,direction,room.rotation()*Vec3::Y,grip),[9.,grip,press,side]);
        };
        let grasp=|at:Vec3,n:Vec3,along:Vec3| {
            let rot=room.rotation().slerp(palm_frame(n,along),grip);
            let pad=vec3(0.023*side,-0.025,0.049);
            let p=at-rot*pad+((wrist-at).clamp_length_max(0.11)+n*0.088)*(1.-grip);
            Mat4::from_rotation_translation(rot,p)*m.hand.mirror()
        };
        match m.action {
            BathDose258(i @ 0..=1)=>{
                let item=pose.bath_dose258[i as usize];
                let c=super::bath::DOSE258[i as usize].0;
                let at=item.transform_point3(c+vec3(-0.018,-0.023,0.));
                let forward=item.transform_vector3(-Vec3::X);
                pose.reach(grasp(at,forward,Vec3::Z),[9.,grip,0.,side]);
            }
            ShowDucks | HideDucks=>{
                let at=vec3(5.842,0.18+0.32*pose.water[0],5.386);
                pose.hand=grasp(at,Vec3::Y,room.eye-at-Vec3::Y*(room.eye.y-at.y));
                pose.contact=[21.,grip,6.,side];
            }
            Drink | Move | TakeCup | SetCup if !matches!(m.object,Object::Microwave(_)) => {
                let grip=match m.action {
                    TakeCup=>super::smooth((t/0.25).min(1.)),
                    SetCup=>super::smooth(((m.duration-t)/0.25).min(1.)),
                    _ if room.drink.held=>1.,
                    _=>grip,
                };
                pose.reach(mug_hand(grip),[mug_part,grip,0.,side]);
            }
            TakeRemote | SetRemote => {
                let u=if m.action==TakeRemote { t } else { m.duration-t };
                let hold=super::smooth((u/0.24).clamp(0.,1.));
                pose.hand=pose.remote*m.hand.mirror()
                    *Mat4::from_translation(vec3(0.09,0.07,0.025)*(1.-hold));
                pose.contact=[53.,hold,0.,side];
            }
            TakeKit | StowKit if matches!(m.object,Object::Kit(1|2)) => {
                // Both fitted meshes are authored for the left hand.
                let (i,part,offset)=if m.object==Object::Kit(1) {
                    (1,46.,vec3(-0.078,0.03,0.081))
                } else {
                    (2,59.,vec3(-0.104,0.01,0.084))
                };
                pose.hand=accessories[i]*m.hand.opposite().mirror()
                    *Mat4::from_translation(offset*(1.-grip));
                pose.contact=[part,grip,0.,side];
            }
            Unfold | Fold => {
                let lid=pose.chess.lid;
                let edge=lid.transform_point3(vec3(0.132*side,0.013,-0.181));
                let weight=grip*super::smooth(((0.51-room.chess.open)/0.18).clamp(0.,1.));
                pose.hand=approach(edge,-lid.z_axis.truncate(),lid.y_axis.truncate(),weight);
                pose.contact=[22.,weight,-0.026,side];
            }
            PlaceGame | StoreGame | ReadBook | TakeKit | StowKit => {
                let (item,p,axis,jaw,width)=match m.object {
                    Object::Game(i)=>{
                        let (edge,width)=if i==2 {(0.075,0.053)} else {(0.112,0.074)};
                        (pose.games[i],Vec3::Z*(side*edge),Vec3::Z*side,Vec3::X,width)
                    }
                    Object::Book(i)=>(pose.books[i],vec3(0.071,-0.049,0.),Vec3::X,-Vec3::Z*side,0.062),
                    Object::Kit(0)=>(pose.accessories[0],vec3(0.052*side,0.022,0.024),
                        Vec3::Y,vec3(side,0.,0.46),0.010),
                    _=>return pose,
                };
                pose.hand=approach(item.transform_point3(p),item.transform_vector3(axis),
                    item.transform_vector3(jaw),grip);
                pose.contact=[22.,grip,-width,side];
            }
            TakeStick | Ignite | Inhale | Snuff => {
                let hold=match m.action {
                    TakeStick=>super::smooth(((t-0.78)/0.39).clamp(0.,1.)),
                    Snuff=>super::smooth(((1.035-t)/0.25).clamp(0.,1.)),
                    _=>1.,
                };
                pose.hand=cigarette*m.hand.mirror()*Mat4::from_translation(vec3(0.131*(1.-hold),0.,-0.014+0.075*(1.-hold)));
                if m.action==Snuff {
                    pose.hand=Mat4::from_translation(Vec3::Y*(0.082*(1.-hold)))*pose.hand;
                }
                pose.contact=[58.,hold,0.,side];
                if m.action==TakeStick {
                    pose.support=accessories[2]*m.hand.mirror()
                        *Mat4::from_translation(vec3(-0.104,0.01,0.084)*(1.-grip));
                    pose.contact[2]=59.;
                    pose.props[3]=grip;
                } else if m.action==Ignite {
                    pose.support=accessories[1]*m.hand.mirror()
                        *Mat4::from_translation(vec3(-0.078,0.03,0.081)*(1.-grip));
                    pose.contact[2]=46.;
                    pose.props[3]=grip;
                }
            }
            Pull | Push => {
                let p = room.chair_pos()+vec3(0.129*side,0.544,0.314);
                pose.reach(grasp(p,Vec3::Z,Vec3::Y),[21.,grip,6.,side]);
            }
            ScootIn | ScootOut => {
                let direction = if m.action==ScootIn { 1. } else { -1. };
                pose.seated[3] = direction*super::lean_pulse(t/m.duration);
            }
            Open | Close if matches!(m.object,Object::Curtain|Object::HallCurtain) => {
                let (p,n)=if m.object==Object::HallCurtain {
                    (room.home.curtain_grip(m.start.x),Vec3::NEG_Z)
                } else {
                    (room.curtain_grip(m.start),Vec3::X)
                };
                // Oppose thumb and index across a vertical fold. The remaining
                // fingers hang below the pinch on either side of the window.
                let outside=Vec3::Y.cross(n)*side;
                let axis=n+outside*0.43-Vec3::Y*0.10;
                let rot=wrist_frame(axis,outside+Vec3::Y*(0.36*(1.-grip)));
                let palm=Mat4::from_rotation_translation(rot,p+axis*(0.16*(1.-grip)))*m.hand.mirror();
                pose.reach(palm,[22.,grip,0.38,side]);
            }
            Open | Close if matches!(m.object,Object::KitchenCabinet(_)) => {
                if let Object::KitchenCabinet(i)=m.object {
                    let p=room.kitchen.cabinets.grip(i);
                    let n=room.kitchen.cabinets.normal(i);
                    pose.reach(grasp(p,n,Vec3::Y),[21.,grip,6.,side]);
                }
            }
            Open | Close if matches!(m.object,Object::FreezerTray(_)) => {
                if let Object::FreezerTray(i)=m.object {
                    let p=room.kitchen.stock.grip(i);
                    pose.reach(grasp(p,Vec3::X,Vec3::Y),[21.,grip,6.,side]);
                }
            }
            Open|Close|On|Off|Move if matches!(m.object,Object::Microwave(_)) => {
                if let Object::Microwave(i)=m.object {
                    let p=room.kitchen.microwave.grip(i);
                    let n=room.kitchen.microwave.normal(i);
                    pose.reach(grasp(p,n,Vec3::Y),[21.,grip,if i==0{6.}else{5.},side]);
                }
            }
            Open | Close if matches!(m.object,Object::Fridge(_)) => {
                if let Object::Fridge(i)=m.object {
                    let p=room.kitchen.grip(i);
                    let angle=1.78*room.kitchen.doors[i];
                    let n=vec3(angle.cos(),0.,-angle.sin());
                    pose.reach(grasp(p,n,Vec3::Y),[21.,grip,6.,side]);
                }
            }
            Inspect|On|Off if matches!(m.object,Object::Station(_)|Object::Soup) && (m.object!=Object::Soup || m.action==On)=>{
                let mut at=if let Object::Station(i)=m.object{room.kitchen.galley.point(i)}else{super::kitchen::BOWL};
                if m.object==Object::Station(super::galley::SINK) {
                    if room.kitchen.carrying(){return pose;}
                    let g=&room.kitchen.galley;
                    if let Some(hand)=g.wash_plate_grip(){at=hand;}
                    else if g.dirty>0 && t<0.48{at=g.rack_grip();}
                }
                if m.object==Object::Station(super::cookflow91::OVEN_MODE){
                    pose.reach(grasp(at,Vec3::X,Vec3::Z*side),[21.,grip,5.,side]);
                    return pose;
                }
                if m.object==Object::Station(6) && room.kitchen.galley.coffee<5. {
                    // Actual front button centers from café model.
                    at=vec3(-3.332,1.271,if m.action==On{4.940}else{4.877});
                    pose.reach(grasp(at,Vec3::X,Vec3::Y),[21.,grip,4.,side]);
                    pose.brew_hands109=grip>0.02;
                    return pose;
                }
                if m.object==Object::Station(6) && room.kitchen.galley.coffee>=5.{
                    let start=vec3(-3.405,1.01,4.94);
                    if pose.held_pour120[0]>0.{
                        // The forearm follows the authored cup grip while
                        // the original other hand holds the receiving mug.
                        at=pose.held_source120.transform_point3(start+vec3(0.046,0.023,0.));
                    }else{
                        let f=super::smooth((t.min(m.duration-t)/0.44).clamp(0.,1.));
                        let delta=(room.eye+room.rotation()*vec3(0.,-0.10,-0.16)-start)*f;
                        pose.sip=[delta.x,delta.y,delta.z,6.];at=start+delta;
                    }
                }
                pose.reach(grasp(at,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
            }
            Inspect|On|Off if matches!(m.object,Object::Appliance(_))=>{
                let Object::Appliance(tool)=m.object else{unreachable!();};
                let at=room.appliance_grip(tool,pose.appliance_transfer);
                pose.reach(grasp(at,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
            }
            Inspect|On if m.object==Object::Snack=>{
                let at=super::snacks::GRIP_POINT;
                pose.reach(grasp(at,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
            }
            Inspect|On if matches!(m.object,Object::Pan|Object::Plate)=>{
                let at=if m.object==Object::Plate{super::kitchen::PLATE}else{super::kitchen::PAN+vec3(0.16,0.034,0.)};
                pose.reach(grasp(at,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
            }
            Inspect if matches!(m.object,Object::Tea(_))=>{
                if let Object::Tea(i)=m.object{
                    let p=super::kitchen::tea_point(i);
                    let at=if i>=4{
                        let f=super::smooth((t.min(m.duration-t)/0.45).clamp(0.,1.));
                        let goal=if room.drink.held {room.cup()+Vec3::Y*0.09} else {room.eye+room.rotation()*vec3(0.,-0.086,-0.153)}; let d=(goal-p)*f;
                        pose.sip=[d.x,d.y,d.z,i as f32];
                        p+d
                    }else{p+if i==3{Vec3::Y*0.057}else{Vec3::X*0.02}};
                    pose.reach(grasp(at,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
                }
            }
            Inspect if m.object==Object::Soup=>{
                let f=super::smooth((t.min(m.duration-t)/0.46).clamp(0.,1.));
                let at=super::kitchen::BOWL.lerp(room.eye+room.rotation()*vec3(0.,-0.125,-0.225),f);
                pose.kitchen_tray=Mat4::from_translation(at-super::kitchen::BOWL);
                pose.reach(grasp(at+Vec3::X*0.09,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
            }
            Inspect if (m.object==Object::FridgeFood || m.object==Object::Stove) && !room.kitchen.carrying() => {
                let p=if m.object==Object::FridgeFood {super::kitchen::PRODUCE} else {super::kitchen::POT};
                pose.reach(grasp(p,Vec3::Y,Vec3::Z*side),[21.,grip,5.,side]);
            }
            On | Off if m.object==Object::Stove => {
                let p=super::kitchen::CONTROL;
                point(&mut pose,p,Vec3::Y+(wrist-p).clamp_length_max(0.52),0.);
            }
            Open | Close if !room.hands_full() => {
                let p = if let Object::Door(i)=m.object {
                    room.home.handle(i,room.eye)
                } else if let Object::Window(i)=m.object {
                    room.window_grip(i)
                } else if let Object::Drawer(i) = m.object {
                    room.drawer(i)+Vec3::Z*0.058
                } else { room.wardrobe_grip(m.object) };
                let n=match m.object {
                    Object::Drawer(_)=>Vec3::Z,
                    Object::Window(_)=>Vec3::X,
                    Object::Door(0)=>Vec3::Z*(m.start.z-p.z).signum(),
                    Object::Door(_)=>Vec3::X*(m.start.x-p.x).signum(),
                    _=>-Vec3::X,
                };
                let drawer=matches!(m.object,Object::Drawer(_)|Object::WardrobeShoe|Object::WardrobeValet);
                let along=if drawer {Vec3::Y} else {Vec3::Y.cross(n)*side-Vec3::Y*0.32};
                pose.reach(grasp(p,n,along),[21.,grip,if drawer { 7. } else { 6. },side]);
            }
            On | Off if m.object == Object::Tower => {
                let press=0.004*super::smooth((1.-(t-0.27).abs()/0.084).clamp(0.,1.));
                pose.computer[1]=press;
                let p=super::POWER_BUTTON-Vec3::Z*press;
                point(&mut pose,p,wrist-p+Vec3::Z*0.39,0.);
            }
            On | Off if matches!(m.object,Object::Light(_)) => {
                if let Object::Light(i)=m.object {
                    let (p,n)=super::home::SWITCHES[i];
                    let at=p+Vec3::Y*if m.action==On { 0.027 } else { -0.027 };
                    let press=super::smooth((1.-(t-0.27).abs()/0.095).clamp(0.,1.));
                    point(&mut pose,at+n*(0.017-0.007*press),n+(wrist-at).clamp_length_max(0.52),0.);
                }
            }
            On | Off if m.object == Object::BedsideLamp => {
                let p=Room::BEDSIDE_SWITCH115;
                point(&mut pose,p,Vec3::Y+(wrist-p).clamp_length_max(0.68),0.);
            }
            On | Off if m.object == Object::Toilet => {
                let full=m.action==On;
                let p=if full{Room::TOILET_FLUSH192}else{super::toilet202::HALF};
                let press=super::smooth(((t-0.165)/0.105).clamp(0.,1.))
                    *(1.-super::smooth(((t-0.315)/0.10).clamp(0.,1.)));
                pose.toilet_press202[usize::from(full)]=press;
                point(&mut pose,p+Vec3::Y*(0.012-0.010*press),Vec3::Y+(wrist-p).clamp_length_max(0.58),0.);
            }
            On | Off | Inspect if m.object == Object::Shower => {
                let p=room.shower_grip202();
                let press=super::smooth((1.-(t-0.27).abs()/0.105).clamp(0.,1.));
                let n=if room.shower_inside202(){-Vec3::X}else{Vec3::Y};
                point(&mut pose,p+n*(0.012-0.008*press),n+(wrist-p).clamp_length_max(0.68),0.);
            }
            On | Off if m.object == Object::CeilingSwitch => {
                let side = if m.action == On { 1. } else { -1. };
                let press = super::smooth(((t-0.22)/0.10).clamp(0.,1.));
                pose.rocker = side*TILT*(2.*press-1.);
                let p = super::WALL_SWITCH + Quat::from_rotation_x(pose.rocker)*vec3(0.,side*0.03,-0.007);
                point(&mut pose,p,room.eye-p-Vec3::Z*0.35,0.);
            }
            On | Off => {
                let press = 0.009*super::smooth((1.-(t-0.27).abs()/0.09).clamp(0.,1.));
                let p = vec3(-0.91,0.823-press,-2.31);
                point(&mut pose,p,room.eye-p,press);
            }
            Sit | Stand if m.object==Object::Chair => {
                let u = (t/m.duration-0.56).clamp(0.,0.44)/0.44;
                pose.joints[3] = 0.024 * if matches!(m.action,Sit) {
                    super::smooth(u)+0.4*(u*std::f32::consts::TAU).sin()
                } else { 1.-super::smooth((t/0.43).min(1.)) };
            }
            Sit | Stand if grip>0. && !room.hands_full() => if let Object::DiningChair(i)=m.object {
                let centre=room.dining_position(i);
                let near=super::dining::side(i,room.standing.x);
                let back=super::dining::back(i);
                // Top of the curved crest, on the side we approach from.
                let target=centre+vec3(near*0.173,0.378,0.)+back*0.183;
                let normal=vec3(near*0.372,0.861,0.)-back*0.346;
                let palm=grasp(target,normal,Vec3::X*near-back*0.55);
                pose.reach(palm,[21.,grip,6.,side]);
            },
            _ => {}
        }
        pose.kitchen_vapour=super::kitchen_heat88::emitters(&room.kitchen,pose.kitchen_tray);
        pose
    }
}

// The three desk variants share this strip beneath the top.
fn bedroom152(vertices:&mut Vec<Vertex>,indices:&mut Vec<u32>){
    use std::f32::consts::TAU;
    let mut tube=|path:&[Vec3],axis:Vec3,width:f32,depth:f32,rgb:u32|{
        let [_,r,g,b]=rgb.to_be_bytes();
        let start=vertices.len() as u32;
        const SEG:u32=12;
        for (i,&p) in path.iter().enumerate(){
            let t=(path[(i+1).min(path.len()-1)]-path[i.saturating_sub(1)]).normalize();
            let side=t.cross(axis).normalize();
            let up=side.cross(t);
            for j in 0..SEG{
                let (s,c)=(TAU*j as f32/SEG as f32).sin_cos();
                let q=p+up*(c*width)+side*(s*depth);
                let n=(up*(c/width)+side*(s/depth)).normalize();
                vertices.push([q.x,q.y,q.z,n.x,n.y,n.z,0.,0.,r as f32/255.,g as f32/255.,b as f32/255.,49.,0.,1.,1.]);
                if i>0 {
                    let a=start+(i as u32-1)*SEG+j;
                    let b=start+(i as u32-1)*SEG+(j+1)%SEG;
                    indices.extend([a,b,a+SEG,b,b+SEG,a+SEG]);
                }
            }
        }
    };
    let ink=0x202938;
    // Same charger outlet as the original, a curved cable lies on the table
    // before rolling over its back edge. Keep the unrelated PC strip untouched.
    let deck=super::phone::PAD_DECK154;
    let mut cable=Vec::new();
    for j in 0..=18 {
        let t=j as f32/18.;
        let h=t*t*(3.-2.*t);
        cable.push(vec3(-2.823-0.077*t,deck+0.0019+0.0026*(1.-h),2.285+0.013*h));
    }
    for j in 1..=8 {
        let a=std::f32::consts::FRAC_PI_2*j as f32/8.;
        cable.push(vec3(-2.900-0.012*a.sin(),deck+0.0019-0.012*(1.-a.cos()),2.298));
    }
    cable.push(vec3(-2.912,0.45,2.298));
    tube(&cable,Vec3::Z,0.0018,0.0018,ink);
    let relief:Vec<_>=cable.iter().take(4).copied().collect();
    tube(&relief,Vec3::Z,0.0027,0.0028,0x3c4649);
    tube(&[vec3(-0.42,0.742,-2.69),vec3(-0.42,0.636,-2.69),vec3(-0.39,0.61,-2.69),vec3(0.41,0.61,-2.69),vec3(0.42,0.65,-2.69),vec3(0.42,0.742,-2.69)],Vec3::Z,0.006,0.006,ink);
    // Closed concentric profiles adapted from the project's induction ring and
    // phone-shell shoulder construction. Soft graphite top, muted titanium rim.
    let top=super::phone::PAD_RISE154;
    let rows:[(f32,f32,f32,f32,u32,f32);10]=[
        (0.0460,0.0001,0.0,-1.0,0x293031,0.0),
        (0.0488,0.0003,0.72,-0.69,0x293031,0.0),
        (0.0509,0.0021,0.96,-0.28,0x49504e,49.0),
        (0.0513,0.0033,1.0,0.0,0x515552,49.0),
        (0.0513,0.0058,1.0,0.0,0x515552,49.0),
        (0.0508,0.0074,0.80,0.60,0x676962,49.0),
        (0.0490,0.0080,0.20,0.98,0x666960,49.0),
        (0.0476,0.0080,0.0,1.0,0x39423f,0.0),
        (0.0468,0.0092,0.65,0.76,0x46504b,0.0),
        (0.0452,top,0.0,1.0,0x48534e,0.0),
    ];
    const SIDES:u32=48;
    let first=vertices.len() as u32;
    for (k,&(rad,y,nr,ny,rgb,mat)) in rows.iter().enumerate() {
        let [_,r,g,b]=rgb.to_be_bytes();
        for j in 0..SIDES {
            let (sn,cs)=(TAU*j as f32/SIDES as f32).sin_cos();
            vertices.push([-2.773+rad*cs,deck+y,2.285+rad*sn,cs*nr,ny,sn*nr,
                0.,0.,r as f32/255.,g as f32/255.,b as f32/255.,mat,0.,1.,1.]);
            if k>0 {
                let a=first+(k as u32-1)*SIDES+j;
                let b=first+(k as u32-1)*SIDES+(j+1)%SIDES;
                indices.extend([a,a+SIDES,b,b,a+SIDES,b+SIDES]);
            }
        }
    }
    // No overlapping coplanar discs: caps share their perimeter rings.
    let last=first+(rows.len() as u32-1)*SIDES;
    for j in 1..SIDES-1 {indices.extend([first,first+j,first+j+1,last,last+j+1,last+j]);}
}
