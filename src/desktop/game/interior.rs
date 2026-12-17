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
    pub indices: Vec<u32>,
    pub sections: Vec<Section>,
    pub transparent: Vec<(i32,u16)>,
    #[cfg(windows)]
    pub phone_start:i32,
    pub opaque: i32,
    pub body_start: i32,
    pub water_start: i32,
    pub mist_start: i32,
}

// Opaque groups have contiguous indices. Keep a conservative envelope for
// known moving parts and leave hand-held or locally authored pieces unculled.
pub(super) struct Section {
    pub end: i32,
    pub variants: u16,
    pub bounds: Option<(Vec3,Vec3)>,
    pub casts: bool,
    pub wing: u8,
    pub piece: Option<usize>,
    pub panorama: bool,
}

pub(super) const BEDROOM:u8=1;
pub(super) const LIVING:u8=2;
pub(super) const BATH:u8=4;
pub(super) const SUDS:u8=8;
pub(super) const TOYS:u8=16;

impl Section {
    fn new(name:&str,part:usize,lo:Vec3,hi:Vec3,end:i32,variants:u16)->Self {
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
                "Kitchen"|"DiningTable"=>Some(Vec3::ZERO),
                "Sofa"=>Some(vec3(0.04,0.05,0.)),
                "Sash0"|"Sash1"|"Slider"=>Some(vec3(0.,0.,1.1)),
                "Ceiling"|"Strip"|"PowerButton"|"CaseLed"=>Some(Vec3::splat(0.01)),
                _ if part==0 || (88..=93).contains(&part)=>Some(Vec3::ZERO),
                _=>None,
            };
            extra.map(|margin|(centre,extent+margin))
        };
        // Fixed meshes stay in their wing. Hand-held items, partition skins
        // and the shared ceiling can be seen from either side of a doorway.
        let wing=match name {
            "BathShell"|"BathFloor"|"Bath"|"Vanity"|"Toilet"=>BATH,
            "BathJet"|"BathFoam"=>SUDS,
            "DuckA"|"DuckB"=>TOYS,
            "HallFloor"|"HallShell"|"HallRug"|"Kitchen"|"DiningTable"|"DiningChair0"|"DiningChair1"|
            "MediaUnit"|"Console"|"Television"|"Workbench"|"Sofa"|"ThrowA"|"ThrowB"|
            "EntryShell"|"EntryFloor"|"Entrance"|"HallRockers"|"HallCurtains"=>LIVING,
            "BathDoor"|"HallLights"=>LIVING|BATH,
            #[cfg(all(windows,feature="vr"))]
            "Book0"|"Book1"|"Game0"|"Game1"|"Game2"|"ChessLid"|"Ashtray"|"Lighter"|"Lid"|"Pack"|"PackLid"=>BEDROOM|LIVING|BATH,
            "Roof"|"DoorTrim"|"StudioDoor"|"Cup"|"Liquid"|"Remote"|"Pot"|"Stream"|
            "Stick"|"Ember"|"Smoke"|"Phone"|"Tableware"=>BEDROOM|LIVING|BATH,
            _ if hi.z<=3.01 || outside=>BEDROOM,
            _=>BEDROOM|LIVING|BATH,
        };
        let casts=wing & (BEDROOM|LIVING)!=0 && !outside && !matches!(name,"CurtainA"|"CurtainB"|"CaseFans"|"Strip"|"SpeakerRing"
            |"HallCurtains"|"Liquid"|"Pot"|"Stream"|"Stick"|"Ember"|"Stub"|"Phone");
        let piece=(62..68).contains(&part).then(|| part-62);
        Self {end,variants,bounds,casts,wing,piece,panorama:name=="Stage"}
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
    "BedroomFloor","HallFloor","EntryFloor","BathFloor","BedShared","Desk"];
const MATERIALS: &[&str] = &["solid","wood","metal","fabric","flowers","ceramic","drape",
    "left","right","glow","bulb","poster","rug","net","wall","sky","field","paper",
    "flute","pane","sun","shadow","hand","canopy","shade","locator","reflector",
    "liquid","glass","wool","ember","mist","grille","flame","mesh",
    // 35..41 are also selected dynamically by the corresponding rig parts.
    "meter","pour","power","strip","pilot","level","label",
    "print","pages","leaf","key","walnut","plaster","suede","enamel","brew",
    "hall","entry","bath","television","lit","throw","tile","water","foam","mirror","shawl"];

impl Scene {
    pub fn load(bytes: &[u8], furniture:&[u8]) -> Result<Self,String> {
        let doc = gltf::Gltf::from_slice(bytes).map_err(|e| e.to_string())?;
        let skins=super::furniture::Skins::load(furniture,&doc)?;
        let data = doc.blob.as_deref().ok_or("missing geometry")?;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut sections = Vec::new();
        let mut transparent = Vec::new();
        let mut glass_ranges:Vec<(i32,u16)> = Vec::new();
        let mut body = Vec::new();
        let mut water = Vec::new();
        let mut mist = Vec::new();
        for mesh in doc.meshes() {
            let Some((name,variants))=skins.binding(mesh.name().unwrap_or_default()) else { continue; };
            let part = PARTS.iter().position(|&s| s==name).unwrap_or(0);
            let first=indices.len();
            let glass_start=transparent.len();
            let mut lo=Vec3::splat(f32::INFINITY);
            let mut hi=-lo;
            for p in mesh.primitives() {
                if p.mode()!=gltf::mesh::Mode::Triangles { return Err(format!("{name}: expected triangles")); }
                let tag = p.material().name().ok_or("missing surface")?;
                let (kind,hex) = tag.split_once('.').ok_or("missing pigment")?;
                // The outdoor stage keeps its printed shadows. Indoor occlusion
                // is evaluated on the receiver, so it never writes decal depth.
                if kind=="shadow" && name!="Stage" { continue; }
                let material = MATERIALS.iter().position(|&s| s==kind).ok_or_else(|| format!("unknown {tag}"))?;
                let [_,r,g,b] = u32::from_str_radix(hex,16).map_err(|e| e.to_string())?.to_be_bytes();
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
                    let [near,wide]=visibility.as_mut().and_then(Iterator::next).unwrap_or([1.;2]);
                    lo=lo.min(vec3(x,y,z));
                    hi=hi.max(vec3(x,y,z));
                    vertices.push([x,y,z,nx,ny,nz,u,v,r as f32/255.,g as f32/255.,b as f32/255.,
                        material as f32,part as f32,near,wide]);
                    #[cfg(all(windows,feature="vr"))]
                    if let Some(key)=super::vr::tableware::binding(name,tag,vec3(x,y,z)){
                        vertices.last_mut().unwrap()[12]=key;
                    }
                }
                let destination = match kind {
                    "water" if name=="BathWater" => &mut water,
                    "mist" | "flame" => &mut mist,
                    "hand" => &mut body, "shadow" | "glass" => &mut transparent,
                    _ => &mut indices,
                };
                let start=destination.len();
                let faces = reader.read_indices().ok_or("missing indices")?.into_u32();
                if faces.len()%3!=0 { return Err(format!("{name}: incomplete triangle")); }
                for i in faces {
                    if i>=count { return Err(format!("{name}: vertex index out of bounds")); }
                    destination.push(id+i);
                }
                #[cfg(all(windows,feature="vr"))]
                super::vr::tableware::bind(name,tag,&mut vertices[id as usize..],&destination[start..],id);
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
            }
            #[cfg(all(windows,feature="vr"))]
            if indices.len()>first {
                let split=super::vr::tableware::separate(&vertices,&mut indices[first..]);
                if split>0 {
                    sections.push(Section::new("Tableware",95,lo,hi,(first+split) as i32,variants));
                }
                if first+split==indices.len(){continue;}
            }
            if indices.len()>first {
                sections.push(Section::new(name,part,lo,hi,indices.len() as i32,variants));
            }
            if transparent.len()>glass_start {
                let end=transparent.len() as i32;
                match glass_ranges.last_mut() {
                    Some((last,mask)) if *mask==variants=>*last=end,
                    _=>glass_ranges.push((end,variants)),
                }
            }
        }
        if indices.is_empty() { return Err("empty room".into()); }
        #[cfg(windows)]
        let phone_start=indices.len() as i32;
        super::phone::append(&mut vertices,&mut indices);
        sections.push(Section::new("Phone",94,Vec3::ZERO,Vec3::ZERO,indices.len() as i32,u16::MAX));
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
        let opaque = indices.len() as i32;
        indices.append(&mut transparent);
        let body_start = indices.len() as i32;
        indices.append(&mut body);
        let water_start = indices.len() as i32;
        indices.append(&mut water);
        let mist_start=indices.len() as i32;
        indices.append(&mut mist);
        Ok(Self { vertices, indices, sections, transparent:glass_ranges,
            #[cfg(windows)]
            phone_start, opaque, body_start, water_start, mist_start })
    }
}

pub(super) fn fallback_avatar(m: &Model, transform: Mat4) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(m.faces.len()*3);
    for f in &m.faces {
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
        // The last raised pleat, including the same window gust as room.vert.
        let panel=if eye.z < -1.6 { -1. } else { 1. };
        let z=-1.6+panel*(1.15-1.159*0.99*(0.22+0.78*self.curtain));
        let slack=super::smooth((2.63-1.31)/1.87);
        let gust=self.sash.abs()*slack*slack;
        let wave=(self.clock*2.08+z*4.9+slack*2.8).sin();
        let dx=gust*(0.084+0.044*wave+0.026*(self.clock*3.75-5.3*z).sin());
        vec3(-2.659+dx,1.31+0.029*gust*(1.+wave),z)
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
            Object::Closet=>(vec3(2.011,1.14,0.832+self.slide),ahead(Vec3::X)),
            Object::Curtain=>(self.curtain_grip(self.eye),ahead(-Vec3::X)),
            Object::HallCurtain=>(self.home.curtain_grip(self.eye.x),ahead(Vec3::Z)),
            Object::Window(i)=>(self.window_grip(i),ahead(-Vec3::X)),
            Object::Door(i)=>{
                let at=self.home.handle(i,self.eye);
                let normal=if i==0 {Vec3::Z} else {Vec3::X};
                (at,ahead(normal*(at-self.eye).dot(normal).signum()))
            }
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
    pub joints: [f32;4],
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
    pub filling: bool,
    pub ducks: [Mat4;2],
    pub ripples: [[f32;4];6],
    pub papers: [[f32;4];4],
    pub floors: [[f32;4];4],
    pub variants: u16,
    pub bed_style: u8,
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
    #[cfg(windows)]
    pub companion_phone:Option<Mat4>,
    pub phone: Mat4,
    #[cfg(all(windows,feature="vr"))]
    pub kitchen: [Mat4;super::vr::tableware::COUNT],
    pub buttons: [f32;4],
    pub landing: [[f32;4];super::placement::LANDINGS],
    pub clock: f32,
}

impl Pose {
    // Keep the item and its fingers attached while the other wrist reaches.
    fn reach(&mut self, wrist:Mat4, contact:[f32;4]) {
        if self.contact[0]!=0. && self.contact[3]!=contact[3] {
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
        let cup=room.cup_pose();
        let (phone,phone_grip,phone_lift)=room.phone_pose();
        let (accessories,cigarette,smoking,draw)=room.smoking_pose();
        let bag=room.bag();
        let pressure=|i| if bag==Some(i) { room.sitting } else { 0. };
        let chair=room.dining_seat();
        let load=|i| if chair==Some(i) {room.sitting} else {0.};
        let opponent=room.resident.bag.map_or([0.;4],|i| {
            let at=super::walk::Resident::bag_anchor(i);
            [at.x,at.z,i as f32,super::smooth(((room.resident.sit-0.45)/0.42).clamp(0.,1.))]
        });
        let games=[0,1,2].map(|i| room.game_pose(i));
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
            filling:room.water.filling,
            ducks:[Mat4::IDENTITY;2],ripples:room.water.ripples,
            papers:room.decor.papers(),edit_bounds:room.decor.bounds(),
            floors:room.decor.floors(),variants:super::furniture::choices(room.decor.current()),
            bed_style:room.decor.current().bedroom_furniture[0],
            liquid:room.liquid(cup),
            games,
            books:[0,1].map(|i| room.book_pose(i)),
            accessories, cigarette, smoking, pack_fold:room.pack_fold(),
            mist:room.kit.mist.map(|v|v.to_array()),
            props:[draw,room.kit.stubs as f32,room.speaker.level(),0.],
            computer:room.displays.case_pose(),
            #[cfg(windows)]
            companion_phone:room.room_companion_phone(model,transform),
            remote:room.remote_pose(),phone,buttons:room.remote.buttons(),landing:room.landings(),
            clock:room.clock,
            #[cfg(all(windows,feature="vr"))]
            kitchen:[Mat4::IDENTITY;super::vr::tableware::COUNT],
            body: room.body_pose(),
            drawers: [room.drawers[0],room.drawers[1],room.drawers[2],0.],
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
            contact: [0.,0.,0.,1.],
            free_contact: [0.;4],
            rocker: if room.ceiling { TILT } else { -TILT },
        };
        room.duck_pose(&mut pose);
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
            ShowDucks | HideDucks=>{
                let at=vec3(5.842,0.18+0.32*pose.water[0],5.386);
                pose.hand=grasp(at,Vec3::Y,room.eye-at-Vec3::Y*(room.eye.y-at.y));
                pose.contact=[21.,grip,6.,side];
            }
            Drink | Move | TakeCup | SetCup => {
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
            Open | Close if !room.hands_full() => {
                let p = if let Object::Door(i)=m.object {
                    room.home.handle(i,room.eye)
                } else if let Object::Window(i)=m.object {
                    room.window_grip(i)
                } else if let Object::Drawer(i) = m.object {
                    room.drawer(i)+Vec3::Z*0.058
                } else { vec3(2.011,1.14,0.832+room.slide) };
                let n=match m.object {
                    Object::Drawer(_)=>Vec3::Z,
                    Object::Window(_)=>Vec3::X,
                    Object::Door(0)=>Vec3::Z*(m.start.z-p.z).signum(),
                    Object::Door(_)=>Vec3::X*(m.start.x-p.x).signum(),
                    _=>-Vec3::X,
                };
                let drawer=matches!(m.object,Object::Drawer(_));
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
        pose
    }
}
