use super::{listening, Vec3};
#[path="bathwater204.rs"] mod bathwater204;
#[path="bathimpact205.rs"] mod bathimpact205;
#[path="foley248.rs"] mod foley248;
use cpal::{traits::{DeviceTrait, HostTrait, StreamTrait}, FromSample, SampleFormat, SizedSample};
use std::{
    collections::HashMap, fs, path::{Path, PathBuf},
    sync::{mpsc::{self, Receiver, SyncSender}, Arc, Mutex},
};

#[derive(Clone, Copy)]
struct Ear {
    eye: Vec3,
    right: Vec3,
    window: &'static str,
    opening: f32,
    street: Vec3,
    cutoff: f32,
    pouring: Option<Vec3>,
    water: &'static str,
    bath_gain: f32,
    bath_quiet2:bool,
    bath_stream204:[f32;2],
    bath_sources223:[Vec3;2],
    bath_draining223:bool,
    bath_impact205:[f32;2], // actual valve load and real water level
    bath_echo227:f32,
    bath_overflow227:f32,
    bath_vent203:bool,
    speaker_doors: [f32;2],
}

impl Default for Ear {
    fn default() -> Self {
        Self { eye:Vec3::ZERO, right:Vec3::X, window:"", opening:0.,
            street:super::WINDOW, cutoff:18_000., pouring:None, water:"", bath_gain:1., bath_quiet2:false, bath_stream204:[0.;2], bath_sources223:[Vec3::ZERO;2], bath_draining223:false, bath_impact205:[0.;2], bath_echo227:0., bath_overflow227:0., bath_vent203:false, speaker_doors:[0.;2] }
    }
}

type Listener = Arc<Mutex<Ear>>;
enum Cue {
    Sound(String, Option<Vec3>),
    Outside(&'static str),
    Pour(Vec3),
    Water(&'static str,Vec3,f32),
    #[cfg(feature = "room-dev")]
    Refresh,
}
pub(in crate::ui) struct Audio {
    events: SyncSender<Cue>,
    listener: Listener,
    requested: &'static str,
    pub(super) music: super::music::Bus,
}

impl Drop for Audio {
    fn drop(&mut self) { self.music.stop(); }
}

impl Audio {
    pub fn open(reference: listening::Reference) -> Self {
        let (events, rx) = mpsc::sync_channel(16);
        let listener = Arc::new(Mutex::new(Ear::default()));
        let music = super::music::Bus::default();
        let receiver = music.clone();
        let position = listener.clone();
        std::thread::spawn(move || {
            if let Err(e) = run(rx, position, reference, receiver.clone()) {
                receiver.output_lost();
                eprintln!("Room audio: {e}");
            }
        });
        #[cfg(feature="room-dev")]
        if std::env::var_os("OPENANI_QA_FOLEY248").is_some() &&
           std::env::var("OPENANI_QA_FOLEY_STIMULUS248").as_deref()==Ok("1"){
            static ONCE248:std::sync::Once=std::sync::Once::new();
            ONCE248.call_once(||{
                let q=events.clone();
                std::thread::spawn(move||{
                    std::thread::sleep(std::time::Duration::from_millis(350));
                    let inside=Vec3::new(5.07,1.44,5.72);
                    let step=Vec3::new(5.07,0.034,5.72);
                    let door=Vec3::new(4.055,0.89,5.08);
                    let sw=super::home::SWITCHES[3].0;
                    for (cue,src) in [("Footstep",step),("WheelOpen",inside),("WheelChoose",inside),
                        ("BathDoorOpen",door),("BathDoorClose",door),("BathLightOn",sw),("BathLightOff",sw), ("RugStep",door), ("Shuffle",door), ("BathTileStep",door), ("BathTileTurn",door)] {
                        let Ok(())=q.send(Cue::Sound(cue.into(),Some(src))) else{return;};
                        eprintln!("FOLEY248_STIMULUS {cue}");
                        std::thread::sleep(std::time::Duration::from_millis(520));
                    }
                });
            });
        }
        Self { events, listener, requested:"", music }
    }

    pub(super) fn start(reference: listening::Reference) -> Self {
        let audio=Self::open(reference);
        for cue in ["Footstep","RugStep","Grip","HumanGrip","HumanTouch","StrokeHair","StrokeSkin","StrokeCloth",
            "ClothGrip","NylonPinch","Slap","ToyHammer","WheelOpen","WheelChoose"] {
            audio.prepare_name(cue);
        }
        audio
    }

    pub(super) fn listener(&self, eye: Vec3, right: Vec3) {
        let mut ear=self.listener.lock().unwrap();
        ear.eye=eye;
        ear.right=right;
    }

    pub(super) fn listener_bath2(&self,eye:Vec3,right:Vec3,quiet:bool){
        let mut ear=self.listener.lock().unwrap();
        ear.eye=eye;ear.right=right;ear.bath_quiet2=quiet;
    }
    pub(super) fn ambience(&mut self, hour:f32, opening:f32, curtain:f32, home:&super::home::Home,
        pouring:Option<Vec3>, _water:&super::bath::Water, _tap204:f32) {
        let scene=if opening<=0. { "" } else if (5.0..9.0).contains(&hour) { "CityMorning" }
            else if (9.0..17.5).contains(&hour) { "CityDay" }
            else if (17.5..21.5).contains(&hour) { "CityDusk" } else { "CityNight" };
        let mut ear=self.listener.lock().unwrap();
        if self.requested!=scene && (scene.is_empty() || self.events.try_send(Cue::Outside(scene)).is_ok()) {
            self.requested=scene;
        }
        let (source,transmission,cutoff)=home.street(ear.eye);
        ear.street=source;
        ear.cutoff=cutoff;
        ear.opening=opening.sqrt()*(1.-0.42*curtain)*transmission;
        ear.window=self.requested;
        ear.bath_gain=home.bath_transmission(ear.eye);
        // Bathroom streams and fan stay at their silent defaults.
        let pose=home.pose();
        ear.speaker_doors=[pose[0],pose[1]];
        let pouring=pouring.filter(|&at|super::home::zone(at)!="bathroom");
        if let Some(at)=pouring {
            if ear.pouring.is_none() && self.events.try_send(Cue::Pour(at)).is_err() { return; }
        }
        ear.pouring=pouring;
    }

    pub fn play(&self, name: &str, source: Vec3) {
        let _ = self.events.try_send(Cue::Sound(name.into(),Some(source)));
    }

    pub fn prepare_name(&self, name: &str) {
        let _ = self.events.try_send(Cue::Sound(name.into(),None));
    }

    #[cfg(feature = "room-dev")]
    pub(super) fn refresh(&mut self, reference: &listening::Reference) {
        self.requested="";
        if matches!(self.events.try_send(Cue::Refresh), Err(mpsc::TrySendError::Disconnected(_))) {
            // A sound folder may have been added after the initial startup.
            *self = Self::start(reference.clone());
        }
    }

    pub(super) fn prepare(&self, object: super::Object) {
        use super::Object::*;
        let cues: &[&'static str] = match object {
            Chair => &["OfficeChairSitDown","OfficeChairStandUp","OfficeChairPull","OfficeChairPush"],
            DiningChair(_) => &["WoodChairSitDown","WoodChairStandUp","WoodChairPull","WoodChairPush"],
            Mug => &["MugPickUpDesk","DrinkGulp","MugSetDownDesk"],
            Bed | Sofa => &["BedSitDown","BedLieDown","BedRollOver","BedRise"],
            Bath => &["BathFill","BathDrain","BathRimSit","BathStepIn","BathEnter","BathLift",
                "BathSplash","BathPlop","BathBob","DuckQuack","DucklingQuack"],
            Toilet => &["BathSeatSit","BathSeatRise"],
            Curtain | HallCurtain => &["CurtainOpen","CurtainClose"],
            Window(_) => &["Latch","WindowSashOpen","WindowSashClose"],
            Game(_) | Book(_) => &["GameBox","BookSetDownDeskSoft"],
            Kit(0) => &["Grip","Ashtray","Snuff"],
            Kit(1) => &["Grip","LighterFlip","Spark","LighterShut"],
            Kit(_) => &["Grip","Pack"],
            Cigarette => &["LighterFlip","Spark","LighterShut","Draw","Snuff"],
            Beanbag(_) => &["BagSit","BagRise"],
            Door(1) => &["BathDoorOpen","BathDoorClose","BathTileStep"],
            Closet | ClosetRight | Door(_) => &["ClosetOpen","ClosetClose"],
            Drawer(_) | WardrobeShoe | WardrobeValet => &["DrawerOpen","DrawerClose"],
            Light(3) => &["BathLightOn","BathLightOff"],
            Lamp | CeilingSwitch | Light(_) => &["LightRemoteSwitchOn"],
            Tower => &["PowerButton"],
            Remote => &["Grip","RemoteButton"],
            Phone => &["Grip","PhoneTap"],
            MediaUnit => &["RemoteSetDown"],
            BedCabinet | Desk | CoffeeTable | Kitchen | DiningTable => &["RemoteSetDown","MugSetDownDesk"],
            _ => &[],
        };
        for &name in cues { self.prepare_name(name); }
    }
}

pub(super) fn silent_fixture252(name:&str,p:Vec3)->bool{
    name.starts_with("Bath") || matches!(name,"DuckQuack"|"DucklingQuack") || super::home::zone(p)=="bathroom"
}
fn root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("OPENANIMATES_AUDIO_DIR") {
        return Some(dir.into());
    }
    let exe = std::env::current_exe().ok();
    let local = Path::new(env!("CARGO_MANIFEST_DIR")).join("../openanimates-local-assets/audio");
    exe.as_deref().and_then(Path::parent).map(|p| p.join("audio"))
        .filter(|p| p.is_dir()).or_else(|| local.is_dir().then_some(local))
}

#[derive(Clone,PartialEq,Eq,Hash)]
struct Take {
    path: PathBuf,
    region_ms: Option<(usize,usize)>,
}

#[derive(Default)]
struct Takes { files: Vec<Take>, next: usize }

fn index(dir: &Path, depth: usize, bank: &mut HashMap<String,Takes>) {
    let Ok(items) = fs::read_dir(dir) else { return };
    for entry in items.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() && depth > 0 { index(&path, depth-1, bank); }
        if !kind.is_file() || !path.extension().is_some_and(|s| s.eq_ignore_ascii_case("wav")) { continue; }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        let name = if stem.contains("_PRP_") {
            stem.split('_').nth(1).unwrap_or(stem)
        } else { stem.split('_').next().unwrap_or(stem) };
        bank.entry(name.to_owned()).or_default().files.push(Take { path,region_ms:None });
    }
}

fn library(dir: &Path) -> HashMap<String,Takes> {
    let mut bank=HashMap::new();
    index(dir,4,&mut bank);
    // Vary the first take as well as cycling takes within an open stream.
    let seed=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default().as_micros() as usize;
    for (name,takes) in &mut bank {
        takes.files.sort_by(|a,b| a.path.cmp(&b.path));
        if authored_level(name).is_some() { takes.next=seed%takes.files.len(); }
    }
    // HFV1 records several movements per take. Cut the final shoe impacts
    // and isolated cloth movements, in ms. A dedicated WAV always wins.
    let regions: &[(&str,&[(&str,usize,usize)])] = &[
        ("Footstep",&[
            ("ShoesOffAlignStepUpFast_PRP_HFV1_01",8875,9170),
            ("ShoesOffAlignStepUpFast_PRP_HFV1_02",9060,9390),
            ("ShoesOffAlignStepUpFast_PRP_HFV1_03",5505,5825),
            ("EntrywayShoesLineUpStepUp_PRP_HFV1_01",4250,4560),
            ("ShoesOffAlignStepUp_PRP_HFV1_01",14570,14880),
            ("ShoesOffAlignStepUpSlow_PRP_HFV1_01",18195,18500),
        ]),
        ("Grip",&[("BookSetDownDeskSoft_PRP_HFV1_01",770,981),("BookSetDownDeskSoft_PRP_HFV1_01",1896,2122)]),
        ("GripShift",&[("BagRummageFloor_PRP_HFV1_01",2104,2342),("BagRummage_PRP_HFV1_01",7270,7540)]),
        ("SoftTouch",&[("ObjectSetDownPickUpDeskSoft_PRP_HFV1_01",567,739),("PhonePickUpDeskSoft_PRP_HFV1_01",756,961)]),
        ("Draw",&[("BedRollOver_PRP_HFV1_02",486,855),("BedRollOver_PRP_HFV1_02",868,1124),
            ("WoodChairSitDownSlow_PRP_HFV1_01",2704,3100)]),
        ("NylonTear",&[("PlasticZipBagSeal_PRP_HFV1_01",5942,6268),("PlasticZipBagSeal_PRP_HFV1_01",4190,4466)]),
        ("Slap",&[("BookClose_PRP_HFV1_02",904,1214),("BookClose_PRP_HFV1_01",910,1256)]),
        ("BagSit",&[("BedRollOver_PRP_HFV1_03",3200,4350),("BagRummage_PRP_HFV1_02",2094,3102)]),
        ("LighterFlip",&[("KeysPickUpDesk_PRP_HFV1_03",461,707)]),
        ("Spark",&[("GasStoveIgnite_PRP_HFV1_01",543,817)]),
        ("Pack",&[("NewspaperTakeOutMailbox_PRP_HFV1_01",493,917)]),
        ("Latch",&[("CrescentWindowLatchUnlock_PRP_HFV1_01",1828,2226)]),
        ("Pour",&[("TeaPourYunomi_PRP_HFV1_01",1650,3430),("TeaPourYunomi_PRP_HFV1_02",1330,3110)]),
        ("BedRise",&[("BedRollOver_PRP_HFV1_02",525,1390),("BedRollOver_PRP_HFV1_03",3480,4300)]),
    ];
    for &(cue,regions) in regions {
        if bank.contains_key(cue) { continue; }
        let files: Vec<_> = regions.iter().filter_map(|&(id,start,end)| {
            let source = bank.get(id.split('_').next()?)?.files.iter().find(|f|
                f.path.file_stem().and_then(|s| s.to_str()).is_some_and(|s| s.ends_with(id)))?;
            Some(Take { path:source.path.clone(),region_ms:Some((start,end)) })
        }).collect();
        if !files.is_empty() { bank.insert(cue.into(),Takes { files,next:0 }); }
    }
    for (cue,source) in [("RugStep","Footstep"),("Shuffle","Footstep"),("WheelOpen","PhoneTap"),("WheelChoose","PhoneTapFast"),
        ("MonitorSwitch","LightRemoteSwitchOn"),("PowerButton","LightRemoteSwitchOn"),("MonitorCursor","PhoneTap"),
        ("RemoteButton","LightRemoteSwitchOn"),("RemoteSetDown","PhoneSetDownDesk"),
        ("DucklingQuack","DuckQuack"),("DuckQuack","DucklingQuack"),
        ("Jump","Footstep"),("RugLand","Footstep"),("Land","Footstep"),("BagRise","BedRise"),
        ("LighterShut","LighterFlip"),("Ashtray","SmallPlateSetDown"),("Snuff","GripShift"),("GameBox","BookPickUpDesk")] {
        if !bank.contains_key(cue) {
            if let Some(takes)=bank.get(source) {
                let files=takes.files.clone();
                bank.insert(cue.into(),Takes { files,next:0 });
            }
        }
    }
    bank
}


// Bounded variants resident in the worker cache (never decoded/generated on a callback).
#[derive(Default)]
struct FoleyCache248{
    clips:HashMap<(foley248::Cue248,u8),Arc<Clip>>,
    next:[u8;21],
}
impl FoleyCache248{
    fn emit(&mut self,key:&str,source:Option<Vec3>,bath:bool,tx:&std::sync::mpsc::SyncSender<Voice>)->bool{
        let Some(src)=source else{return false;};
        let Some(kind)=foley248::choose(key,bath) else{return false;};
        let id=kind as usize;
        let v=self.next[id]&3;self.next[id]=v.wrapping_add(1);
        let clip=self.clips.entry((kind,v)).or_insert_with(||Arc::new(Clip{
            rate:foley248::RATE,data:foley248::synth(kind,v),
            #[cfg(feature="room-dev")]
            modified:None,
        })).clone();
        if tx.try_send(Voice{clip,source:src,cursor:0.,outside:"",pour:false,water:"",bath,
            trace_cloth2:false,foley248:id as u8,low:0.,fade:1.}).is_ok(){
            #[cfg(feature="room-dev")]
            foley248::queued(id);
        }
        true
    }
}

fn run(rx: Receiver<Cue>, listener: Listener, reference: listening::Reference,
    music: super::music::Bus) -> Result<(),String> {
    // The speaker is independent of the optional external foley library.
    let mut bank = root().map(|dir| library(&dir)).unwrap_or_default();
    if bank.is_empty() { eprintln!("No external room WAVs; built-in dry Foley enabled."); }
    #[cfg(feature="room-dev")]
    foley248::trace_start();
    let device = cpal::default_host().default_output_device().ok_or("no output device")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let (tx, voices) = mpsc::sync_channel(16);
    let stream = match config.sample_format() {
        SampleFormat::F32 => output::<f32>(&device, config.config(), voices, listener, reference, music),
        SampleFormat::I16 => output::<i16>(&device, config.config(), voices, listener, reference, music),
        SampleFormat::U16 => output::<u16>(&device, config.config(), voices, listener, reference, music),
        SampleFormat::I32 => output::<i32>(&device, config.config(), voices, listener, reference, music),
        other => return Err(format!("Unsupported output format {other:?}")),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    let mut cache: HashMap<(String,Take),Arc<Clip>> = HashMap::new();
    let mut toy = None;
    let mut dry248=FoleyCache248::default();
    let mut kitchen_cues: HashMap<String,Arc<Clip>> = HashMap::new();
    let mut samples = 0;
    for event in rx {
        let mut water="";
        let mut offset=0.;
        let (mut name,source,outside,pour) = match event {
            Cue::Sound(name,source) if source.is_some_and(|p|silent_fixture252(&name,p))=>continue,
            Cue::Sound(name,source) => (name,source,"",false),
            Cue::Outside(scene) => (scene.into(),Some(super::WINDOW),scene,false),
            Cue::Pour(at) => ("Pour".into(),Some(at),"",true),
            Cue::Water(key,at,progress) => {
                water=key;
                offset=progress;
                (key.into(),Some(at),"",false)
            }
            #[cfg(feature = "room-dev")]
            Cue::Refresh => {
                bank = root().map(|dir| library(&dir)).unwrap_or_default();
                cache.clear();
                samples = 0;
                continue;
            }
        };
        // Footsteps are muted before room/material aliases and before either audio bank.
        if matches!(name.as_str(),"Footstep"|"RugStep"|"Shuffle"|"BathTileStep"|"BathTileTurn") {
            continue;
        }
        let bath=source.is_some_and(|p|super::home::zone(p)=="bathroom")
            && !matches!(name.as_str(),"BathDoorOpen"|"BathDoorClose");
        if bath {
            let tile=match name.as_str() {
                "Footstep"=>"BathTileStep", "Shuffle"=>"BathTileTurn",
                "Jump"=>"BathTileJump", "Land"=>"BathTileLand", _=>"",
            };
            if !tile.is_empty() && bank.contains_key(tile) {name=tile.into();}
        }
        // Older libraries still have the ordinary fixtures. Decode them with
        // their own transient settings, never as a complete bath recording.
        let requested248=name.clone();
        if !bank.contains_key(&name) {
            let fallback=foley248::legacy(&name);
            if !fallback.is_empty() && bank.contains_key(fallback) {name=fallback.into();}
        }
        let Some(takes) = bank.get_mut(&name) else {
            if water.is_empty() && outside.is_empty() && !pour && dry248.emit(&requested248,source,bath,&tx){continue;}
            // Original, bounded kitchen foley keeps the new interactions
            // audible even when the optional field-recording pack is absent.
            if matches!(name.as_str(),"CanOpen"|"CapOpen"|"DrinkSip"|"DrinkSetDown"|"FridgeOpen"|"FridgeClose"|"KitchenChop"|"PlateClink"|"KitchenDone"|"KettleDone"|"CoffeeDone"|"BathToiletFlush192"|"BathToiletHalf202"|"BathLatch203"|"BathKnock203"|"BathClothDrops229"|"BathBasinTail49"|"BathToiletPad49"|"BathToiletRefill49") {
                let clip=Arc::clone(kitchen_cues.entry(name.clone()).or_insert_with(||Arc::new(kitchen_foley(&name))));
                if let Some(source)=source {
                    let _=tx.try_send(Voice { clip, source, cursor:0., outside, pour, water, bath, trace_cloth2:name=="BathClothDrops229", foley248:0, low:0., fade:1. });
                }
                continue;
            }
            if name=="ToyHammer" {
                if let Some(source)=source {
                    let clip=Arc::clone(toy.get_or_insert_with(|| Arc::new(toy_fallback())));
                    let _=tx.try_send(Voice { clip, source, cursor:0., outside, pour, water, bath, trace_cloth2:name=="BathClothDrops229", foley248:0, low:0., fade:1. });
                }
                continue;
            }
            #[cfg(feature = "room-dev")]
            if source.is_none() { eprintln!("Unknown room WAV cue: {name}"); }
            continue;
        };
        let take = &takes.files[takes.next];
        let path = &take.path;
        let key = (name.clone(),take.clone());
        if source.is_some() { takes.next = (takes.next+1) % takes.files.len(); }
        // Check a cached take on preparation, never in the audio device callback.
        let cached = cache.get(&key);
        #[cfg(feature = "room-dev")]
        let cached = cached.filter(|old| source.is_some()
            || old.modified == path.metadata().and_then(|m| m.modified()).ok());
        let clip = if let Some(v) = cached { v.clone() } else {
            let Some(v) = decode(take,&name) else {
                eprintln!("Unsupported room WAV: {}",path.display());
                if water.is_empty() && outside.is_empty() && !pour {dry248.emit(&requested248,source,bath,&tx);}
                continue;
            };
            if let Some(old) = cache.remove(&key) { samples -= old.data.len(); }
            if samples + v.data.len() > 8_000_000 {
                cache.clear();
                samples = 0;
            }
            samples += v.data.len();
            let v = Arc::new(v);
            cache.insert(key, v.clone());
            v
        };
        if let Some(source) = source {
            let cursor=if offset>0.04 { offset as f64*(clip.data.len()-1) as f64 } else { 0. };
            let fade=if outside.is_empty() && cursor==0. { 1. } else { 0. };
            let voice=Voice { clip, source, cursor, outside, pour, water, bath, trace_cloth2:name=="BathClothDrops229", foley248:0, low:0., fade };
            if outside.is_empty() { let _=tx.try_send(voice); }
            else if tx.send(voice).is_err() { break; }
        }
    }
    Ok(())
}

struct Clip {
    rate: u32,
    data: Vec<f32>,
    #[cfg(feature = "room-dev")]
    modified: Option<std::time::SystemTime>,
}

// Keep the toy usable on installs without the optional field recordings.
fn toy_fallback() -> Clip {
    let rate=24_000;
    let data=(0..rate/4).map(|i| {
        let t=i as f32/rate as f32;
        let u=(t-0.013).max(0.);
        let puff=(std::f32::consts::TAU*(194.*t-490.*t*t)).sin()*(-62.*t).exp();
        let phase=std::f32::consts::TAU*(1070.*u+112.*(1.-(-39.*u).exp())*u-1450.*u*u);
        let reed=phase.sin()+0.18*(2.*phase).sin();
        0.13*puff+0.094*reed*(1.-(-210.*u).exp())*(-19.*u).exp()
    }).collect();
    Clip { rate, data, #[cfg(feature="room-dev")] modified:None }
}

fn kitchen_foley(name:&str)->Clip {
    use std::f32::consts::TAU;
    let rate=24_000;
    let duration=match name {"CanOpen"=>0.64,"CapOpen"=>0.39,"DrinkSip"=>0.52,"FridgeOpen"|"FridgeClose"=>0.43,"PlateClink"=>0.35,"KitchenDone"=>0.60,"KettleDone"|"CoffeeDone"=>0.23,"BathToiletFlush192"=>2.24,"BathToiletHalf202"=>1.53,"BathKnock203"=>0.46,"BathLatch203"=>0.17,"BathClothDrops229"=>0.104,"BathBasinTail49"=>0.090,"BathToiletPad49"=>0.078,"BathToiletRefill49"=>1.1,_=>0.23};
    let mut seed=0x514d_e1a7_u32;
    let mut low=0.0_f32;
    let data=(0..(rate as f32*duration) as usize).map(|i|{
        let t=i as f32/rate as f32;
        seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;
        let noise=(seed as f32/u32::MAX as f32)*2.-1.;
        low+=0.14*(noise-low);
        let hp=noise-low;
        let pulse=|at:f32,decay:f32| if t>=at {(-decay*(t-at)).exp()} else {0.};
        let ring=|hz:f32,decay:f32,at:f32| if t>=at {(TAU*hz*(t-at)).sin()*pulse(at,decay)} else {0.};
        let y=match name {
            "CanOpen"=>0.065*hp*pulse(0.015,58.)+0.085*ring(1560.,55.,0.035)+0.045*hp*pulse(0.046,7.)+0.021*ring(2940.,70.,0.035),
            "CapOpen"=>0.052*hp*(pulse(0.012,60.)+pulse(0.072,62.)+pulse(0.14,76.))+0.04*ring(850.,30.,0.17)+0.033*ring(2040.,48.,0.17),
            "DrinkSip"=>0.035*low*(pulse(0.055,9.)+pulse(0.19,16.))+0.035*ring(165.,14.,0.15),
            "FridgeOpen"=>0.063*ring(125.,27.,0.01)+0.040*hp*pulse(0.025,33.)+0.026*low*pulse(0.09,9.),
            "FridgeClose"=>0.09*ring(89.,19.,0.21)+0.05*hp*pulse(0.21,55.)+0.02*low*pulse(0.03,8.),
            "KitchenChop"=>0.087*ring(210.,45.,0.016)+0.065*hp*pulse(0.014,60.),
            "PlateClink"=>0.065*ring(920.,16.,0.015)+0.045*ring(1420.,24.,0.019)+0.025*hp*pulse(0.016,96.),
            "KitchenDone"=>0.075*ring(880.,10.,0.015)+0.035*ring(1320.,15.,0.085),
            "KettleDone"=>0.060*hp*pulse(0.035,53.)+0.058*ring(260.,35.,0.039),
            "CoffeeDone"=>0.038*low*pulse(0.010,11.)+0.039*ring(690.,29.,0.13),
            "BathClothDrops229"=>{
                // Two very soft, damp transients, with no ceramic or pipe ring.
                0.018*low*pulse(0.007,84.)+0.007*hp*pulse(0.008,147.)
                    +0.011*low*pulse(0.029,105.)
            },
            "BathBasinTail49"=>0.026*ring(1360.,77.,0.006)+0.013*hp*pulse(0.007,112.),
            "BathToiletPad49"=>0.028*ring(850.,108.,0.006)+0.023*hp*pulse(0.009,78.),
            "BathToiletRefill49"=>{
                let e=(t/0.13).min(1.)*(1.-(t/1.10).min(1.)).powf(1.7);
                e*(0.047*low*(0.77+0.23*(TAU*22.*t).sin())+0.011*hp)
            },
            "BathLatch203"=>{0.078*ring(1040.,52.,0.01)+0.047*ring(390.,41.,0.043)},
            "BathKnock203"=>{0.14*ring(154.,23.,0.015)+0.09*ring(263.,42.,0.014)
                             +0.13*ring(147.,18.,0.178)+0.075*ring(238.,39.,0.176)},
            "BathToiletFlush192"|"BathToiletHalf202"=>{
                let strength=if name=="BathToiletHalf202"{0.66}else{1.};
                let rush=((t-0.060)/0.28).clamp(0.,1.)*pulse(0.06,0.86)*(1.-((t-1.52)/0.48).clamp(0.,1.));
                let burble=0.55+0.26*(TAU*(7.2*t+1.6*t*t)).sin()+0.16*(TAU*13.4*t).sin();
                strength*(0.054*ring(510.,35.,0.012)+rush*(0.107*low*burble+0.036*hp)
                    +0.024*ring(112.,8.9,1.24)+0.025*ring(83.,8.1,1.40))
            },
            _=>0.075*ring(190.,34.,0.016)+0.045*ring(590.,45.,0.018)+0.036*hp*pulse(0.014,73.),
        };
        (y*(t/0.008).clamp(0.,1.)*((duration-t)/0.065).clamp(0.,1.)).clamp(-0.16,0.16)
    }).collect();
    Clip{rate,data,#[cfg(feature="room-dev")] modified:None}
}
struct Voice {
    trace_cloth2:bool,
    foley248:u8,
    clip: Arc<Clip>, source: Vec3, cursor: f64, outside:&'static str, pour:bool, fade:f32, low:f32,
    water:&'static str, bath:bool,
}

fn authored_level(name:&str) -> Option<f32> {
    Some(match name {
        "HumanGrip"=>0.062, "HumanTouch"=>0.051, "Murmur"=>0.082,
        "StrokeHair"=>0.039, "StrokeSkin"=>0.033, "StrokeCloth"=>0.042,
        "ClothGrip"=>0.056, "ClothPull"=>0.061, "ClothRelease"=>0.043,
        "NylonPinch"=>0.049, "CarryShift"=>0.102,
        "DuckQuack"|"DucklingQuack"|"ToyHammer"=>0.15,
        _ if name.starts_with("Bath")=>0.40,
        _=>return None,
    })
}

// The field recordings use WAVE_FORMAT_EXTENSIBLE with 24-bit PCM and metadata chunks.
fn decode(take: &Take, name: &str) -> Option<Clip> {
    let path=&take.path;
    let metadata = path.metadata().ok()?;
    if metadata.len() > 32*1024*1024 { return None; }
    let b = fs::read(path).ok()?;
    if b.get(..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" { return None; }
    let mut pos = 12;
    let (mut fmt, mut data) = (None,None);
    while pos+8 <= b.len() {
        let len = u32::from_le_bytes(b[pos+4..pos+8].try_into().ok()?) as usize;
        let chunk = b.get(pos+8..(pos+8usize).checked_add(len)?)?;
        match &b[pos..pos+4] {
            b"fmt " => fmt = Some(chunk),
            b"data" => data = Some(chunk),
            _ => {}
        }
        pos += 8 + len + (len & 1);
    }
    let f = fmt?;
    let word = |i: usize| Some(u16::from_le_bytes(f.get(i..i+2)?.try_into().ok()?));
    match word(0)? {
        1 => {}
        0xfffe if f.get(24..40)? == [1,0,0,0,0,0,16,0,128,0,0,170,0,56,155,113] => {}
        _ => return None,
    }
    let channels = word(2)? as usize;
    let rate = u32::from_le_bytes(f.get(4..8)?.try_into().ok()?);
    let bytes = match word(14)? { 16 => 2, 24 => 3, 32 => 4, _ => return None };
    if !(1..=2).contains(&channels) || !(8000..=192000).contains(&rate)
        || word(12)? as usize != channels*bytes { return None; }
    let frames = data?.chunks_exact(bytes*channels);
    let (begin,limit) = take.region_ms.map_or((0,frames.len()),|(a,b)|
        (a*rate as usize/1000,(b-a)*rate as usize/1000));
    let mut data: Vec<f32> = frames.skip(begin).take(limit).map(|frame| {
        frame.chunks_exact(bytes).map(|s| {
            let mut raw = [0;4];
            raw[4-bytes..].copy_from_slice(s);
            i32::from_le_bytes(raw) as f32 / 2147483648.
        }).sum::<f32>() / channels as f32
    }).collect();
    // Authored takes already include the attack, movement and decay.
    let level=authored_level(name);
    if let Some(ceiling)=level {
        let peak=data.iter().fold(0f32,|a,x| a.max(x.abs()));
        let gain=(ceiling/peak.max(0.00001)).min(1.);
        for sample in &mut data { *sample*=gain; }
    }
    if level.is_some() || matches!(name, "CityDay"|"CityNight"|"CityMorning"|"CityDusk") {
        return (data.len()>1).then_some(Clip { rate, data,
            #[cfg(feature = "room-dev")]
            modified: metadata.modified().ok(),
        });
    }
    // Locate the attack in 4 ms windows, retaining 8 ms of pre-roll. Work on
    // in-memory copies so the original location recordings stay intact.
    let window = rate as usize/250;
    let energy: Vec<f32> = data.chunks(window).map(|w|
        (w.iter().map(|x| x*x).sum::<f32>() / w.len() as f32).sqrt()).collect();
    let (peak_at,&peak) = energy.iter().enumerate().max_by(|a,b| a.1.total_cmp(b.1))?;
    if peak < 0.00001 { return None; }
    // For sustained movement include the run-up. For a switch or footfall
    // place the main transient near frame zero, even on a noisy recording.
    let (ms,lead,level) = match name {
        "Footstep" => (254,34,0.38), "RugStep" => (206,26,0.265), "Shuffle" => (168,28,0.173),
        "Jump" => (185,26,0.204), "RugLand" => (271,33,0.325), "Land" => (295,41,0.435),
        "SoftTouch" => (144,18,0.098), "Grip" => (188,24,0.143), "GripShift" => (193,53,0.082),
        "HairTouch" => (192,64,0.048), "HairStroke" => (345,126,0.059),
        "NylonStretch" => (287,119,0.065), "NylonTear" => (264,44,0.234),
        "Slap" => (243,18,0.34),
        "BagSit" | "BagRise" => (852,335,0.328),
        "Latch" => (238,31,0.194), "LighterFlip" | "LighterShut" => (346,64,0.195),
        "Spark" => (206,55,0.169),
        "Pack" => (362,117,0.158), "Ashtray" => (440,24,0.284), "Snuff" => (187,67,0.122),
        "GameBox" => (464,126,0.233), "Draw" => (1120,920,0.078),
        "WindowSashOpen" | "WindowSashClose" => (954,619,0.319),
        "Pour" => (1650,1100,0.225),
        "WheelOpen" => (123,14,0.091), "WheelChoose" => (92,12,0.083),
        "MonitorSwitch" => (235,20,0.32), "PowerButton" => (210,16,0.51), "MonitorCursor" => (145,12,0.178),
        "RemoteButton" => (159,16,0.24), "RemoteSetDown" => (375,24,0.40),
        "MugPickUpDesk" => (475,86,0.26), "DrinkGulp" => (830,278,0.22),
        "MugSetDownDesk" => (521,32,0.38), "LightRemoteSwitchOn" => (315,18,0.38),
        "CurtainOpen" | "CurtainClose" => (1440,840,0.37),
        "ClosetOpen" | "ClosetClose" => (1260,1020,0.44),
        "OfficeChairPull" | "OfficeChairPush" => (915,385,0.37),
        "OfficeChairSitDown" | "OfficeChairStandUp" => (704,131,0.336),
        "WoodChairPull" | "WoodChairPush" => (507,207,0.255),
        "WoodChairSitDown" | "WoodChairStandUp" => (422,103,0.23),
        "DrawerOpen" => (797,380,0.37), "DrawerClose" => (784,568,0.414),
        "BedLieDown" => (1410,886,0.36), "BedSitDown" => (780,102,0.349),
        "BedRollOver" | "BedRise" => (847,295,0.318),
        _ => (980,286,0.30),
    };
    let earliest = peak_at.saturating_sub(lead/4);
    let first = (earliest+energy[earliest..=peak_at].iter().position(|&e| e>peak*0.083)?)
        .saturating_sub(2)*window;
    let last = (energy.iter().rposition(|&e| e>peak*0.023)?+28)*window;
    let end = last.min(first+ms*rate as usize/1000).min(data.len());
    let mut cut = data[first..end].to_vec();
    let count = cut.len();
    let cutoff = match name {
        "RugLand" | "RugStep" => 1150., "Shuffle" | "Jump" => 2150., "Land" => 3200.,
        "Grip" | "SoftTouch" => 1650., "GripShift" => 2850., "Draw" => 6100.,
        "HairTouch" | "HairStroke" => 5400., "NylonStretch" => 6900.,
        "NylonTear" => 7800., "Slap" => 4420., _ => 0.,
    };
    let mix = if cutoff>0. { 1.-(-std::f32::consts::TAU*cutoff/rate as f32).exp() } else { 1. };
    let high_pass = 1.-(-std::f32::consts::TAU * 82. / rate as f32).exp();
    let mut rumble = 0.;
    let mut filtered=0.;
    for (i,s) in cut.iter_mut().enumerate() {
        filtered+=(*s-filtered)*mix;
        let attack = (i as f32/window as f32).min(1.);
        let tail = ((count-i-1) as f32/(window*16) as f32).min(1.);
        rumble += (filtered-rumble)*high_pass;
        *s = (if take.region_ms.is_some() && !matches!(name, "Jump"|"Footstep"|"Land"|"RugLand"|"RugStep") {
            filtered-rumble
        } else { filtered })*attack*tail;
    }
    let maximum = cut.iter().map(|x| x.abs()).fold(0f32,f32::max);
    let gain = (level/maximum.max(0.00001)).min(48.);
    for sample in &mut cut { *sample *= gain; }
    let pitch = match name {
        "Grip" | "Slap" | "Land" | "RugLand" => 0.88, "HairStroke" => 0.92,
        "Draw" => 0.95, "NylonStretch" => 1.17, "NylonTear" => 1.08, "Jump" => 1.1, _ => 1.,
    };
    (count>1).then_some(Clip { rate:(rate as f32*pitch) as u32, data: cut,
        #[cfg(feature = "room-dev")]
        modified: metadata.modified().ok(),
    })
}

// Local QA only: the real device callback feeds bounded numeric diagnostics to a writer.
#[derive(Clone,Copy,Default)]
struct BathTrace2 {
    frame:u64, n:usize, rate:u32, channels:usize, lost:u32, fresh:bool,
    eye:Vec3, basis:Vec3, target:[Vec3;2], pose:[Vec3;2],
    wall:f32, aperture:f32, valve:f32, depth:f32, vent:f32,
    jet:[f64;2], landing:[f64;2], echo:[f64;2], mix:[f64;2], vent_mix49:[f64;2],
    jet_pan:f32, landing_pan:f32, early:f32, vent_pan49:f32,
    voices:u32, hits:u32, cloth:u32,
}
impl BathTrace2 {
    fn from(frame:u64,n:usize,rate:u32,channels:usize,camera:&Ear,fresh:bool)->Self{
        Self{frame,n,rate,channels,fresh,eye:camera.eye,basis:camera.right,
            target:camera.bath_sources223,pose:camera.bath_sources223,wall:camera.bath_gain,
            aperture:camera.speaker_doors[1],valve:camera.bath_stream204[0],
            depth:camera.bath_impact205[1],..Self::default()}
    }
    fn power(dst:&mut [f64;2],l:f32,r:f32) {
        dst[0]+=(l as f64)*(l as f64);
        dst[1]+=(r as f64)*(r as f64);
    }
    fn send(mut self,tx:&std::sync::mpsc::SyncSender<Self>,lost:&mut u32) {
        self.lost=*lost;
        if tx.try_send(self).is_ok(){*lost=0;}else{*lost=lost.saturating_add(1);}
    }
    fn start()->Option<std::sync::mpsc::SyncSender<Self>> {
        use std::{io::{BufWriter,Write},sync::mpsc};
        if !cfg!(feature="room-dev"){return None;}
        let path=std::env::var_os("OPENANI_QA_BATH_AUDIO_TRACE2")?;
        // Refuse to overwrite any existing file; each run needs a fresh destination.
        let file=match std::fs::OpenOptions::new().write(true).create_new(true).open(&path){
            Ok(f)=>f,Err(e)=>{eprintln!("BATH_TRACE2 could not start: {e}");return None;}
        };
        let (tx,rx)=mpsc::sync_channel::<Self>(256);
        std::thread::Builder::new().name("bath-audio-trace2".into()).spawn(move||{
            let mut f=BufWriter::new(file);
            if writeln!(f,"frame,n,rate,channels,lost,fresh,eye_x,eye_y,eye_z,right_x,right_y,right_z,target_nozzle_x,target_nozzle_y,target_nozzle_z,target_landing_x,target_landing_y,target_landing_z,nozzle_x,nozzle_y,nozzle_z,landing_x,landing_y,landing_z,wall,aperture,valve,depth,vent,jet_pan,landing_pan,early,voices,hits,cloth_hits,jet_l_rms,jet_r_rms,landing_l_rms,landing_r_rms,echo_pre_lp_l_rms,echo_pre_lp_r_rms,mix_l_rms,mix_r_rms,vent_l_rms49,vent_r_rms49,vent_pan49").is_err(){return;}
            while let Ok(s)=rx.recv() {
                let a=s.target[0];let b=s.target[1];let c=s.pose[0];let d=s.pose[1];
                let rms=|v:f64|(v/s.n.max(1) as f64).sqrt();
                let row=[s.eye.x,s.eye.y,s.eye.z,s.basis.x,s.basis.y,s.basis.z,
                    a.x,a.y,a.z,b.x,b.y,b.z,c.x,c.y,c.z,d.x,d.y,d.z,
                    s.wall,s.aperture,s.valve,s.depth,s.vent,s.jet_pan,s.landing_pan,s.early];
                if write!(f,"{},{},{},{},{},{}",s.frame,s.n,s.rate,s.channels,s.lost,u8::from(s.fresh)).is_err(){return;}
                for v in row {if write!(f,",{v:.8}").is_err(){return;}}
                if write!(f,",{},{},{}",s.voices,s.hits,s.cloth).is_err(){return;}
                for band in [s.jet,s.landing,s.echo,s.mix] {
                    if write!(f,",{:.10},{:.10}",rms(band[0]),rms(band[1])).is_err(){return;}
                }
                if writeln!(f,",{:.10},{:.10},{:.8}",rms(s.vent_mix49[0]),rms(s.vent_mix49[1]),s.vent_pan49).and_then(|_|f.flush()).is_err(){return;}
            }
        }).ok()?;
        Some(tx)
    }
}
fn output<T: SizedSample + FromSample<f32>>(device: &cpal::Device, cfg: cpal::StreamConfig,
    rx: Receiver<Voice>, listener: Listener, reference: listening::Reference, music: super::music::Bus)
    -> Result<cpal::Stream,cpal::BuildStreamError> where f32: FromSample<T> {
    let channels = cfg.channels as usize;
    let rate = cfg.sample_rate.0;
    let mut active = Vec::with_capacity(16);
    let mut tap = listening::Packetizer::new(rate);
    let mut camera=Ear::default();
    let mut quiet2=0_f32;
    let error_bus=music.clone();
    let mut scratch = [[0f32;2];512];
    let mut streams204=[bathwater204::WaterSound::new(0x509ae1),bathwater204::WaterSound::new(0xa97adf)];
    let mut filter204=[0.0_f32;2];
    let mut impact205=bathimpact205::Impact::default();
    let mut shower_impact223=bathimpact205::Impact::default();
    let mut shower_low223=0.0_f32;
    let mut overflow227=bathwater204::WaterSound::new(0x2771_592d);
    let mut overflow_low227=0.0_f32;
    let mut echo_mix227:Option<f32>=None;
    let mut shower_position223:Option<[Vec3;2]>=None;
    let mut door_low205=0.0_f32;
    let (mut vent_level,mut vent_band,mut vent_slow,mut vent_seed)=(0.0_f32,0.0_f32,0.0_f32,0x439c872du32);
    let trace2=BathTrace2::start();
    let trace_silent2=cfg!(feature="room-dev") && (std::env::var_os("OPENANI_QA_BATH_AUDIO_TRACE2").is_some()
        || (std::env::var_os("OPENANI_QA_FOLEY248").is_some() && std::env::var("OPENANI_QA_FOLEY_STIMULUS248").as_deref()==Ok("1")));
    let (mut trace_frame2,mut trace_lost2)=(0_u64,0_u32);
    device.build_output_stream(&cfg, move |out: &mut [T], info| {
        let (mut trace_hits2,mut trace_cloth2)=(0,0);
        #[cfg(feature="room-dev")]
        let trace_foley248=foley248::enabled();
        while let Ok(voice) = rx.try_recv() {
            #[cfg(feature="room-dev")]
            if trace_foley248 && voice.foley248!=0 {foley248::received(voice.foley248 as usize);}
            if trace2.is_some() && voice.bath {
                trace_hits2+=1;
                if voice.trace_cloth2{trace_cloth2+=1;}
            }
            if voice.pour {
                active.retain(|v:&Voice| !v.pour);
            } else if !voice.water.is_empty() {
                active.retain(|v:&Voice| v.water!=voice.water);
            } else if !voice.outside.is_empty() {
                active.retain(|v:&Voice| v.outside!=voice.outside);
            }
            if active.len() == 16 {
                let index=active.iter().position(|v| v.outside.is_empty() && v.water.is_empty()).unwrap_or(0);
                active.swap_remove(index);
            }
            active.push(voice);
        }
        let fresh=if let Ok(p) = listener.try_lock() { camera = *p; true } else { false };
        if active.is_empty() && !music.audible() && !camera.bath_vent203 && vent_level<=0. && !camera.bath_stream204.iter().any(|&s|s>0.0001) && !streams204.iter().any(|s|s.active())
            && camera.bath_impact205[0]<0.0001 && !impact205.active() && !shower_impact223.active() && camera.bath_overflow227<=0.0001 && !overflow227.active() {
            if let Some(tx)=&trace2 {
                let n=out.len()/channels;
                BathTrace2::from(trace_frame2,n,rate,channels,&camera,fresh).send(tx,&mut trace_lost2);
                trace_frame2+=n as u64;
            }
            out.fill(T::from_sample(0f32)); return;
        }
        for block in out.chunks_mut(512*channels) {
            let mix = &mut scratch[..block.len()/channels];
            let mut diag2=trace2.as_ref().map(|_|BathTrace2::from(trace_frame2,mix.len(),rate,channels,&camera,fresh));
            mix.fill([0.;2]);
            quiet2=super::bathcomfort2::step(quiet2,camera.bath_quiet2,mix.len(),rate);
            let quiet=super::bathcomfort2::levels(quiet2);
            if camera.bath_vent203 || vent_level>0. {
                let d=Vec3::new(4.10,2.54,6.24)-camera.eye;
                let pan=d.normalize_or_zero().dot(camera.right).clamp(-1.,1.);
                let falloff=0.057*camera.bath_gain*quiet.vent/(1.+0.43*d.length_squared());
                let l=falloff*(0.5-0.38*pan).sqrt();
                let r=falloff*(0.5+0.38*pan).sqrt();
                for pair in mix.iter_mut() {
                    vent_level=super::bathprivacy203::fade_vent(vent_level,camera.bath_vent203,rate as f32);
                    vent_seed=vent_seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let noise=(vent_seed>>8) as f32*(1./8_388_608.)-1.;
                    vent_band+=(noise-vent_band)*(900./rate as f32).min(1.);
                    vent_slow+=(vent_band-vent_slow)*(75./rate as f32).min(1.);
                    let air=(vent_band-vent_slow*0.65)*vent_level;
                    if let Some(m)=&mut diag2 {m.vent_pan49=pan;BathTrace2::power(&mut m.vent_mix49,air*l,air*r);}
                    pair[0]+=air*l;
                    pair[1]+=air*r;
                }
            }
            let alpha223=1.-(-(mix.len() as f32)/(0.045*rate as f32)).exp();
            let prev=shower_position223.unwrap_or(camera.bath_sources223);
            let positions=std::array::from_fn::<_,2,_>(|i|prev[i].lerp(camera.bath_sources223[i],alpha223));
            shower_position223=Some(positions);
            if let Some(m)=&mut diag2 {
                m.pose=positions;m.vent=vent_level;
                m.voices=active.iter().filter(|v|v.bath).count() as u32;
                m.hits=std::mem::take(&mut trace_hits2);
                m.cloth=std::mem::take(&mut trace_cloth2);
            }
            for (j,stream) in streams204.iter_mut().enumerate(){
                let level=camera.bath_stream204[j];
                if level<=0.0001 && !stream.active(){filter204[j]=0.;continue;}
                let source=if j==0{positions[0]}else{Vec3::new(4.881,0.9212,6.659)};
                let d=source-camera.eye;
                let pan=d.normalize_or_zero().dot(camera.right).clamp(-1.,1.);
                let wall=camera.bath_gain;
                let gain=(if j==0{0.121}else{0.086})*wall/(1.+0.36*d.length_squared());
                let left=gain*(0.5-0.43*pan).sqrt();let right=gain*(0.5+0.43*pan).sqrt();
                let cutoff=380.+13_200.*wall*wall*wall;
                let alpha=if wall>0.995{1.}else{1.-(-std::f32::consts::TAU*cutoff/rate as f32).exp()};
                for pair in mix.iter_mut(){
                    let raw=stream.tick(level,rate as f32,j==0);
                    filter204[j]+=alpha*(raw-filter204[j]);
                    if j==0 {
                        if let Some(m)=&mut diag2 {
                            m.jet_pan=pan;
                            BathTrace2::power(&mut m.jet,left*filter204[j]*quiet.water,right*filter204[j]*quiet.water);
                        }
                    }
                    pair[0]+=left*filter204[j]*quiet.water;pair[1]+=right*filter204[j]*quiet.water;
                }
            }
            let [spout,depth]=camera.bath_impact205;
            let shower=camera.bath_stream204[0];
            if spout>0.0001 || impact205.active(){
                let y=0.123+0.31*depth;
                let d=Vec3::new(6.220,y,5.221)-camera.eye;
                let pan=d.normalize_or_zero().dot(camera.right).clamp(-1.,1.);
                let wall=camera.bath_gain;
                let gain=(0.14+0.028*spout)*wall/(1.+0.37*d.length_squared());
                let l=gain*(0.5-0.43*pan).sqrt();let r=gain*(0.5+0.43*pan).sqrt();
                let cutoff=470.+13_900.*wall*wall*wall;
                let alpha=if wall>0.995{1.}else{1.-(-std::f32::consts::TAU*cutoff/rate as f32).exp()};
                for pair in mix.iter_mut(){
                    let x=impact205.tick(rate as f32,spout,0.,depth);
                    door_low205+=alpha*(x-door_low205);
                    pair[0]+=door_low205*l*quiet.water;pair[1]+=door_low205*r*quiet.water;
                }
            } else {door_low205=0.;}
            if shower>0.0001 || shower_impact223.active() {
                let d=positions[1]-camera.eye;
                let pan=d.normalize_or_zero().dot(camera.right).clamp(-1.,1.);
                let wall=camera.bath_gain;
                let gain=0.14*wall/(1.+0.37*d.length_squared());
                let l=gain*(0.5-0.43*pan).sqrt();
                let r=gain*(0.5+0.43*pan).sqrt();
                let cutoff=470.+13_900.*wall*wall*wall;
                let alpha=if wall>0.995{1.}else{1.-(-std::f32::consts::TAU*cutoff/rate as f32).exp()};
                for pair in mix.iter_mut(){
                    let x=shower_impact223.tick(rate as f32,0.,shower,depth);
                    shower_low223+=alpha*(x-shower_low223);
                    if let Some(m)=&mut diag2 {
                        m.landing_pan=pan;
                        BathTrace2::power(&mut m.landing,shower_low223*l*quiet.water,shower_low223*r*quiet.water);
                    }
                    pair[0]+=shower_low223*l*quiet.water;pair[1]+=shower_low223*r*quiet.water;
                }
            } else {shower_low223=0.;}
            if camera.bath_overflow227>0.0001 || overflow227.active() {
                let d=Vec3::new(6.052,0.436,4.971)-camera.eye;
                let wall=camera.bath_gain;
                let pan=d.normalize_or_zero().dot(camera.right).clamp(-1.,1.);
                let gain=0.042*wall/(1.+0.45*d.length_squared());
                let l=gain*(0.5-0.39*pan).sqrt();let r=gain*(0.5+0.39*pan).sqrt();
                let alpha=1.-(-std::f32::consts::TAU*(440.+1350.*wall*wall)/rate as f32).exp();
                let level=(camera.bath_overflow227*1.65).clamp(0.,1.);
                for pair in mix.iter_mut(){
                    let raw=overflow227.tick(level,rate as f32,false);
                    overflow_low227+=alpha*(raw-overflow_low227);
                    pair[0]+=overflow_low227*l;pair[1]+=overflow_low227*r;
                }
            } else {overflow_low227=0.;}
            let fade=1.-(-(mix.len() as f32)/(0.040*rate as f32)).exp();
            let was=echo_mix227.unwrap_or(camera.bath_echo227);
            let now=was+(camera.bath_echo227-was)*fade;
            echo_mix227=Some(now);
            for v in &mut active {
                if v.pour { v.source=camera.pouring.unwrap_or(v.source); }
                let looping=!v.outside.is_empty();
                let d = if looping { camera.street } else { v.source } - camera.eye;
                let wall=if v.bath { camera.bath_gain } else { 1. };
                let cutoff=if looping { camera.cutoff } else { 520.+17_480.*wall*wall*wall };
                let alpha=if looping || wall<1. { 1.-(-std::f32::consts::TAU*cutoff/rate as f32).exp() } else { 1. };
                let pan = d.normalize_or_zero().dot(camera.right).clamp(-1.,1.) * if looping { 0.53 } else { 1. };
                let gain = if looping { 0.78 } else { 0.86*wall / (1. + 0.36*d.length_squared()) };
                let stop=fresh && ((v.pour && camera.pouring.is_none()) || (if v.water=="BathDrain"{!camera.bath_draining223}else{!v.water.is_empty() && v.water!=camera.water}));
                let target=if v.outside==camera.window { camera.opening } else { 0. };
                // Keep the original BathFill pipe/room bed underneath distinct landing.
                // Drain and foam retain their original level and timing.
                let gain=if v.water=="BathFill" {gain*0.63}else{gain};
                let gain=gain*if v.bath{if v.water.is_empty(){quiet.cue}else{quiet.water}}else{1.};
                let left = gain * (0.5-0.45*pan).sqrt();
                let right = gain * (0.5+0.45*pan).sqrt();
                let step = v.clip.rate as f64 / rate as f64;
                let early=if v.bath && !looping {super::bathprivacy203::bath_echo(now,wall,!v.water.is_empty())}else{0.};
                let echo_delay=(v.clip.rate as f32*0.019) as usize;
                #[cfg(feature="room-dev")]
                let mut peak_foley248=0.0_f32;
                for pair in mix.iter_mut() {
                    if looping {
                        if v.cursor as usize+1>=v.clip.data.len() { v.cursor-= (v.clip.data.len()-1) as f64; }
                        v.fade += (target-v.fade).clamp(-3.5/rate as f32,1.3/rate as f32);
                    } else if stop {
                        v.fade=(v.fade-18./rate as f32).max(0.);
                        if v.fade==0. { break; }
                    } else if v.fade<1. {
                        v.fade=(v.fade+62./rate as f32).min(1.);
                    }
                    let i = v.cursor as usize;
                    if i+1 >= v.clip.data.len() { break; }
                    let a = v.clip.data[i];
                    let mut sample = (a + (v.clip.data[i+1]-a)*v.cursor.fract() as f32)*v.fade;
                    if early>0. && i>=echo_delay {
                        let echo=early*v.clip.data[i-echo_delay]*v.fade;
                        if let Some(m)=&mut diag2 {
                            m.early=m.early.max(early);
                            BathTrace2::power(&mut m.echo,echo*left,echo*right);
                        }
                        sample+=echo;
                    }
                    if alpha<1. {
                        v.low+=alpha*(sample-v.low);
                        sample=v.low;
                    }
                    #[cfg(feature="room-dev")]
                    if trace_foley248 && v.foley248!=0 {
                        peak_foley248=peak_foley248.max((left*sample).abs()).max((right*sample).abs());
                    }
                    pair[0] += left*sample;
                    pair[1] += right*sample;
                    v.cursor += step;
                }
                #[cfg(feature="room-dev")]
                if trace_foley248 && v.foley248!=0 && peak_foley248>0.0 {
                    foley248::mixed(v.foley248 as usize,peak_foley248);
                }
            }
            music.mix(mix,rate,camera.eye,camera.right,camera.speaker_doors);
            if let (Some(mut m),Some(tx))=(diag2,&trace2) {
                for &[l,r] in mix.iter(){BathTrace2::power(&mut m.mix,l,r);}
                trace_frame2+=m.n as u64;
                m.send(tx,&mut trace_lost2);
            }
            if trace_silent2 {block.fill(T::from_sample(0f32));continue;}
            for (dst,[l,r]) in block.chunks_exact_mut(channels).zip(mix.iter().copied()) {
                dst.fill(T::from_sample(0f32));
                if channels == 1 { dst[0] = T::from_sample(((l+r)*0.5).clamp(-1.,1.)); }
                else {
                    dst[0] = T::from_sample(l.clamp(-1.,1.));
                    dst[1] = T::from_sample(r.clamp(-1.,1.));
                }
            }
        }
        active.retain(|v| if v.outside.is_empty() { v.fade>0. && v.cursor as usize + 1 < v.clip.data.len() }
            else { !fresh || v.fade>0. || v.outside==camera.window });
        if !trace_silent2 {
            let ts = info.timestamp();
            reference.render(&mut tap, out, channels, ts.callback, ts.playback);
        }
    }, move |e| {
        error_bus.output_lost();
        eprintln!("Room audio: {e}");
    }, None)
}
