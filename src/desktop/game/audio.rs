use super::{listening, Vec3};
use cpal::{traits::{DeviceTrait, StreamTrait}, FromSample, SampleFormat, SizedSample};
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
    #[cfg(all(windows,feature="vr"))]
    water_at: Vec3,
    bath_gain: f32,
}

impl Default for Ear {
    fn default() -> Self {
        Self { eye:Vec3::ZERO, right:Vec3::X, window:"", opening:0.,
            street:super::WINDOW, cutoff:18_000., pouring:None, water:"", #[cfg(all(windows,feature="vr"))] water_at:Vec3::ZERO, bath_gain:1. }
    }
}

type Listener = Arc<Mutex<Ear>>;
enum Cue {
    #[cfg(all(windows,feature="vr"))]
    Impact(Vec3,f32,f32),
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
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn impact(&self,at:Vec3,hz:f32,gain:f32){
        let _=self.events.try_send(Cue::Impact(at,hz,gain));
    }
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

    pub(super) fn ambience(&mut self, hour:f32, opening:f32, curtain:f32, home:&super::home::Home,
        pouring:Option<Vec3>, water:&super::bath::Water) {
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
        if let Some((name,at,offset))=water.flow() {
            #[cfg(all(windows,feature="vr"))]
            {ear.water_at=at;}
            if ear.water!=name && self.events.try_send(Cue::Water(name,at,offset)).is_ok() {
                ear.water=name;
            }
        } else { ear.water=""; }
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
            Closet | Door(_) => &["ClosetOpen","ClosetClose"],
            Drawer(_) => &["DrawerOpen","DrawerClose"],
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

fn open_output(listener: Listener, reference: listening::Reference, music: super::music::Bus)
    -> Result<(cpal::Stream,SyncSender<Voice>),String> {
    let device = super::super::audio::output_device().ok_or("no output device")?;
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
    Ok((stream,tx))
}

fn run(rx: Receiver<Cue>, listener: Listener, reference: listening::Reference,
    music: super::music::Bus) -> Result<(),String> {
    // The speaker is independent of the optional external foley library.
    let mut bank = root().map(|dir| library(&dir)).unwrap_or_default();
    if bank.is_empty() { eprintln!("No external room WAVs. Set OPENANIMATES_AUDIO_DIR for foley."); }
    #[cfg(all(windows,feature="vr"))]
    let mut generation=crate::ui::vr_audio::generation();
    let connect=|| open_output(listener.clone(),reference.clone(),music.clone());
    #[allow(unused_mut)]
    let (mut stream,mut tx)=connect()?;
    let _=&stream;
    let mut cache: HashMap<(String,Take),Arc<Clip>> = HashMap::new();
    let mut toy = None;
    let mut samples = 0;
    #[cfg(all(windows,feature="vr"))]
    let mut resume=Vec::new();
    loop {
        #[cfg(not(all(windows,feature="vr")))]
        let Ok(event)=rx.recv() else { break };
        #[cfg(all(windows,feature="vr"))]
        let event={
            let next=crate::ui::vr_audio::generation();
            if generation!=next {
                generation=next;
                match connect() {
                    Ok((new_stream,new_tx))=>{
                        drop(std::mem::replace(&mut stream,new_stream));
                        tx=new_tx;
                        // The music bus retains its decoder and cursor across F9.
                        let ear=*listener.lock().unwrap();
                        resume.clear();
                        if !ear.window.is_empty(){resume.push(Cue::Outside(ear.window));}
                        if let Some(at)=ear.pouring{resume.push(Cue::Pour(at));}
                        if !ear.water.is_empty(){resume.push(Cue::Water(ear.water,ear.water_at,0.));}
                    }
                    Err(e)=>eprintln!("Room audio switch: {e}"),
                }
            }
            if let Some(cue)=resume.pop(){cue}else{
                match rx.recv_timeout(std::time::Duration::from_millis(60)){
                    Ok(cue)=>cue,
                    Err(mpsc::RecvTimeoutError::Disconnected)=>break,
                    Err(mpsc::RecvTimeoutError::Timeout)=>continue,
                }
            }
        };
        let mut water="";
        let mut offset=0.;
        let (mut name,source,outside,pour) = match event {
            #[cfg(all(windows,feature="vr"))]
            Cue::Impact(source,hz,gain)=>{
                let clip=Arc::new(impact_clip(hz,gain));
                let _=tx.try_send(Voice{clip,source,cursor:0.,outside:"",pour:false,water:"",bath:false,low:0.,fade:1.});
                continue;
            }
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
        if !bank.contains_key(&name) {
            let fallback=match name.as_str() {
                "BathDoorOpen"=>"ClosetOpen", "BathDoorClose"=>"ClosetClose",
                "BathLightOn"|"BathLightOff"=>"LightRemoteSwitchOn",
                "BathRimSit"|"BathRimRise"|"BathSeatSit"|"BathSeatRise"=>"SoftTouch",
                "BathWashStart"|"BathEmbrace"=>"HumanTouch",
                "BathEnter"|"BathExit"|"BathPlop"|"BathLift"|"BathDucks"=>"BathSplash",
                _=>"",
            };
            if !fallback.is_empty() {name=fallback.into();}
        }
        let Some(takes) = bank.get_mut(&name) else {
            if name=="ToyHammer" {
                if let Some(source)=source {
                    let clip=Arc::clone(toy.get_or_insert_with(|| Arc::new(toy_fallback())));
                    let _=tx.try_send(Voice { clip, source, cursor:0., outside, pour, water, bath, low:0., fade:1. });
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
            let voice=Voice { clip, source, cursor, outside, pour, water, bath, low:0., fade };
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

#[cfg(all(windows,feature="vr"))]
fn impact_clip(hz:f32,gain:f32)->Clip{
    let rate=24_000;
    let data=(0..rate/5).map(|i|{
        let t=i as f32/rate as f32;
        let a=std::f32::consts::TAU*hz*t;
        let decay=if hz>800.{31.}else{65.};
        gain*0.19*((a.sin()+0.34*(2.71*a).sin())*(-decay*t).exp()+0.54*(a*5.2).sin()*(-240.*t).exp())
    }).collect();
    Clip{rate,data,#[cfg(feature="room-dev")] modified:None}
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

struct Voice {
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

fn output<T: SizedSample + FromSample<f32>>(device: &cpal::Device, cfg: cpal::StreamConfig,
    rx: Receiver<Voice>, listener: Listener, reference: listening::Reference, music: super::music::Bus)
    -> Result<cpal::Stream,cpal::BuildStreamError> where f32: FromSample<T> {
    let channels = cfg.channels as usize;
    let rate = cfg.sample_rate.0;
    let mut active = Vec::with_capacity(16);
    let mut tap = listening::Packetizer::new(rate);
    let mut camera=Ear::default();
    #[cfg(all(windows,feature="vr"))]
    let mirror=crate::ui::vr_audio::Mirror::new(device,rate);
    let error_bus=music.clone();
    let mut scratch = [[0f32;2];512];
    device.build_output_stream(&cfg, move |out: &mut [T], info| {
        while let Ok(voice) = rx.try_recv() {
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
        if active.is_empty() && !music.audible() {
            out.fill(T::from_sample(0f32));
            #[cfg(all(windows,feature="vr"))]
            if let Some(m)=&mirror {m.send(out,channels);}
            return;
        }
        let fresh=if let Ok(p) = listener.try_lock() { camera = *p; true } else { false };
        for block in out.chunks_mut(512*channels) {
            let mix = &mut scratch[..block.len()/channels];
            mix.fill([0.;2]);
            for v in &mut active {
                if v.pour { v.source=camera.pouring.unwrap_or(v.source); }
                let looping=!v.outside.is_empty();
                let d = if looping { camera.street } else { v.source } - camera.eye;
                let wall=if v.bath { camera.bath_gain } else { 1. };
                let cutoff=if looping { camera.cutoff } else { 520.+17_480.*wall*wall*wall };
                let alpha=if looping || wall<1. { 1.-(-std::f32::consts::TAU*cutoff/rate as f32).exp() } else { 1. };
                let pan = d.normalize_or_zero().dot(camera.right).clamp(-1.,1.) * if looping { 0.53 } else { 1. };
                let gain = if looping { 0.78 } else { 0.86*wall / (1. + 0.36*d.length_squared()) };
                let stop=fresh && ((v.pour && camera.pouring.is_none()) || (!v.water.is_empty() && v.water!=camera.water));
                let target=if v.outside==camera.window { camera.opening } else { 0. };
                let left = gain * (0.5-0.45*pan).sqrt();
                let right = gain * (0.5+0.45*pan).sqrt();
                let step = v.clip.rate as f64 / rate as f64;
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
                    if alpha<1. {
                        v.low+=alpha*(sample-v.low);
                        sample=v.low;
                    }
                    pair[0] += left*sample;
                    pair[1] += right*sample;
                    v.cursor += step;
                }
            }
            music.mix(mix,rate,camera.eye,camera.right);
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
        let ts = info.timestamp();
        #[cfg(all(windows,feature="vr"))]
        if let Some(m)=&mirror {m.send(out,channels);}
        reference.render(&mut tap, out, channels, ts.callback, ts.playback);
    }, move |e| {
        error_bus.output_lost();
        eprintln!("Room audio: {e}");
    }, None)
}
